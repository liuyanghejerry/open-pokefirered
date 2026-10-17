//! Native RaiseHand movement types. The movement callback precedes sprite
//! animation; freeze/held arbitration and physical object scheduling are owned
//! by Game. Coordinates stay on their tile; x2/y2 are sprite offsets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind { Stop, Jump, Swim }
impl Kind {
    pub fn movement_type(self) -> &'static str {
        match self { Self::Stop => "MOVEMENT_TYPE_RAISE_HAND_AND_STOP",
            Self::Jump => "MOVEMENT_TYPE_RAISE_HAND_AND_JUMP", Self::Swim => "MOVEMENT_TYPE_RAISE_HAND_AND_SWIM" }
    }
    pub fn from_movement_type(name: &str) -> Option<Self> {
        match name { "MOVEMENT_TYPE_RAISE_HAND_AND_STOP" => Some(Self::Stop),
            "MOVEMENT_TYPE_RAISE_HAND_AND_JUMP" => Some(Self::Jump),
            "MOVEMENT_TYPE_RAISE_HAND_AND_SWIM" => Some(Self::Swim), _ => None }
    }
    /// vs_seeker.c uses the raw template graphics ID, without variable resolution.
    pub fn for_graphics(id: u8) -> Self {
        let graphics = crate::object_graphics::ObjectGraphics::shared();
        for token in ["OBJ_EVENT_GFX_TUBER_M_WATER", "OBJ_EVENT_GFX_SWIMMER_M_WATER", "OBJ_EVENT_GFX_SWIMMER_F_WATER"] {
            if graphics.num(token) == Some(id) { return Self::Swim; }
        }
        for token in ["OBJ_EVENT_GFX_LITTLE_GIRL", "OBJ_EVENT_GFX_YOUNGSTER", "OBJ_EVENT_GFX_BOY",
            "OBJ_EVENT_GFX_BUG_CATCHER", "OBJ_EVENT_GFX_LASS", "OBJ_EVENT_GFX_WOMAN_1", "OBJ_EVENT_GFX_CRUSH_GIRL",
            "OBJ_EVENT_GFX_MAN", "OBJ_EVENT_GFX_ROCKER", "OBJ_EVENT_GFX_WOMAN_2", "OBJ_EVENT_GFX_BEAUTY",
            "OBJ_EVENT_GFX_BALDING_MAN", "OBJ_EVENT_GFX_TUBER_F", "OBJ_EVENT_GFX_CAMPER", "OBJ_EVENT_GFX_PICNICKER",
            "OBJ_EVENT_GFX_COOLTRAINER_M", "OBJ_EVENT_GFX_COOLTRAINER_F", "OBJ_EVENT_GFX_SWIMMER_M_LAND",
            "OBJ_EVENT_GFX_SWIMMER_F_LAND", "OBJ_EVENT_GFX_BLACK_BELT", "OBJ_EVENT_GFX_HIKER", "OBJ_EVENT_GFX_SAILOR"] {
            if graphics.num(token) == Some(id) { return Self::Jump; }
        }
        Self::Stop
    }
    fn action(self) -> u8 { match self { Self::Stop=>0x98, Self::Jump=>0x99, Self::Swim=>0x9a } }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Idle {
    pub kind: Kind,
    pub movement_step: u8,
    pub action_step: u8,
    pub action: u8,
    pub timer: i16,
    pub jumps: i16,
    pub angle: i16,
    pub phase: i16,
    pub x2: i16,
    pub y2: i16,
    pub single_active: bool,
    pub disable_anim: bool,
}
impl Idle {
    pub fn new(kind: Kind) -> Self {
        Self { kind, movement_step:0, action_step:0, action:255, timer:0, jumps:0,
            angle:0, phase:0, x2:0, y2:0, single_active:false, disable_anim:true }
    }
    /// One native movement-type callback chain. A returned animation number
    /// means StartSpriteAnim + animPaused=FALSE; do AnimateSprite afterwards.
    pub fn tick(&mut self, animation_ended: bool) -> Option<u8> {
        if self.movement_step == 0 {
            self.single_active=false;
            self.action=self.kind.action(); self.action_step=0; self.movement_step=1;
            if self.kind != Kind::Stop { return None; }
        }
        if self.movement_step == 2 { self.single_active=false; return None; }
        if self.action_step == 0 {
            self.action_step=1; self.timer=0; self.jumps=0; self.angle=0; self.phase=0;
            self.disable_anim=false;
            return Some(20);
        }
        let mut animation=None;
        let done=match self.kind {
            Kind::Stop => animation_ended,
            Kind::Swim => {
                self.phase=(self.phase+4)&255;
                self.x2=crate::trig::sine_table()[self.phase as usize] >> 7;
                self.phase==0
            }
            Kind::Jump => match self.phase {
                0 => {
                    self.angle+=10;
                    if self.angle>127 {
                        self.angle=0; self.jumps+=1; self.phase=self.jumps;
                        self.disable_anim=false; animation=Some(0);
                    }
                    self.y2=-(3*crate::trig::sine_table()[self.angle as usize] >> 7);
                    self.single_active=self.y2!=0;
                    false
                }
                1 => {
                    self.timer+=1;
                    if self.timer>16 {
                        self.timer=0; self.phase=0; self.disable_anim=false; animation=Some(20);
                    } else { self.single_active=false; }
                    false
                }
                2 => {
                    self.single_active=false; self.timer+=1;
                    if self.timer>80 {self.timer=0;true} else {false}
                }
                _ => unreachable!("native jump phase"),
            }
        };
        if done {
            self.action=255; self.action_step=0;
            self.movement_step=if self.kind==Kind::Stop {2} else {0};
        }
        animation
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_movement_action_and_sprite_field_matches_original_cpu() {
        let rows:Vec<_>=include_str!("../../../docs/regression-trainer-idle-rom/trace.csv")
            .lines().skip(1).map(|l|l.split(',').map(|v|v.parse::<i16>().unwrap()).collect::<Vec<_>>()).collect();
        assert_eq!(rows.len(),903);
        let tables=crate::object_animation::ObjectAnimations::shared();
        let vars=crate::vars::VarStore::new();
        let table=tables.table_for_graphics(18,&vars);
        for (kind,style) in [Kind::Stop,Kind::Jump,Kind::Swim].into_iter().enumerate() {
            let mut idle=Idle::new(style);
            let mut a=crate::object_animation::ObjectAnimation::default();
            for (frame,row) in rows.iter().filter(|r|r[0]==kind as i16).enumerate() {
                if frame!=0 {
                    if let Some(number)=idle.tick(a.ended) {a.start(number);a.paused=false;}
                    a.advance(tables.program(table,a.number).unwrap(),false).unwrap();
                }
                let actual=[kind as i16,frame as i16,idle.movement_step as i16,idle.action_step as i16,idle.action as i16,
                    idle.timer,idle.jumps,idle.angle,idle.phase,idle.x2,idle.y2,idle.single_active as i16,
                    idle.disable_anim as i16,a.number as i16,a.command as i16,a.delay as i16,a.loop_counter as i16,
                    a.beginning as i16,a.ended as i16,a.paused as i16,a.image as i16];
                assert_eq!(actual.as_slice(),row.as_slice(),"{style:?} frame {frame}");
            }
        }
    }
    #[test]
    fn graphics_selection_preserves_raw_variable_ids_and_native_movement_types() {
        let graphics=crate::object_graphics::ObjectGraphics::shared();
        assert_eq!(Kind::for_graphics(graphics.num("OBJ_EVENT_GFX_YOUNGSTER").unwrap()),Kind::Jump);
        assert_eq!(Kind::for_graphics(graphics.num("OBJ_EVENT_GFX_SWIMMER_M_WATER").unwrap()),Kind::Swim);
        assert_eq!(Kind::for_graphics(graphics.num("OBJ_EVENT_GFX_PROF_OAK").unwrap()),Kind::Stop);
        assert_eq!(Kind::for_graphics(0xf0),Kind::Stop);
        for kind in [Kind::Stop,Kind::Jump,Kind::Swim] {
            assert_eq!(Kind::from_movement_type(kind.movement_type()),Some(kind));
        }
    }
}
