//! Safari general-animation callbacks from battle_anim_special.c:2199-2280,
//! battle_main.c:2172-2189 and battle_anim_mon_movement.c:680-730.
//! The trainer image runner, rather than a delay, releases the projectile.

use super::{ball_throw, BattlerAnchor};
use firered_data::object_animation::ObjectAnimation;
use serde_json::{json, Value};

const THROW: [[i16; 2]; 6] = [[1, 20], [2, 6], [3, 6], [4, 24], [0, 1], [-1, 0]];
const IDLE: [[i16; 2]; 2] = [[0, 1], [-1, 0]];
const CORNERS: [i16; 8] = [-32, -16, -16, -32, -32, 0, 0, 0];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PlayerCallback {
    Idle,
    Init,
    Update,
}

#[derive(Debug)]
pub(super) struct State {
    pub reaction: u8,
    pub bait_loaded: bool,
    pub bait_loads: u32,
    pub bait_frees: u32,
    player_callback: PlayerCallback,
    pub player_image: ObjectAnimation,
    corner_x: i16,
    pub drawn_player: (usize, i32),
    pub last_projectile: Option<Value>,
    pub last_sway: Option<Value>,
}

impl State {
    pub fn new(reaction: u8) -> Self {
        let mut image = ObjectAnimation::default();
        image.advance(&IDLE, false).unwrap();
        image.advance(&IDLE, false).unwrap();
        Self {
            reaction: if reaction < 3 { reaction } else { 0 },
            bait_loaded: false,
            bait_loads: 0,
            bait_frees: 0,
            player_callback: PlayerCallback::Idle,
            player_image: image,
            corner_x: -32,
            drawn_player: (0, 0),
            last_projectile: None,
            last_sway: None,
        }
    }

    /// The trainer has the lower sprite id: callback, image clock, then the
    /// thrown object's callback. StartSpriteAnim does not clear command/delay.
    pub fn animate_player(&mut self) {
        self.drawn_player = (
            usize::from(self.player_image.image),
            i32::from(self.corner_x) + 32,
        );
        match self.player_callback {
            PlayerCallback::Init => {
                self.player_image.start(1);
                self.player_callback = PlayerCallback::Update;
            }
            PlayerCallback::Update => {
                if self.player_image.delay == 0 {
                    self.corner_x = CORNERS[usize::from(self.player_image.command)];
                }
                if self.player_image.ended {
                    self.player_callback = PlayerCallback::Idle;
                }
            }
            PlayerCallback::Idle => {}
        }
        self.player_image
            .advance(
                if self.player_image.number == 1 {
                    &THROW
                } else {
                    &IDLE
                },
                false,
            )
            .expect("original finite RED/LEAF back-image animation");
    }

    pub fn projection(&self) -> Value {
        let p = &self.player_image;
        json!({"reaction":self.reaction,"bait_loaded":self.bait_loaded,
            "bait_loads":self.bait_loads,"bait_frees":self.bait_frees,
            "player":{"callback":format!("{:?}",self.player_callback),
                "number":p.number,"command":p.command,"delay":p.delay,"image":p.image,
                "beginning":p.beginning,"ended":p.ended,"corner_x":self.corner_x,
                "drawn":self.drawn_player},
            "projectile":self.last_projectile,"sway":self.last_sway})
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ProjectileCallback {
    WaitPlayerThrow,
    ArcFlight,
    Finish,
}

#[derive(Clone, Debug)]
pub(super) struct Projectile {
    pub raw: ball_throw::Sprite,
    callback: ProjectileCallback,
    pub invisible: bool,
    pub init: (i16, i16),
}

impl Projectile {
    pub fn new(start: [i16; 2], target: [i16; 2], init: (i16, i16), state: &mut State) -> Self {
        let mut raw = ball_throw::Sprite::new([0, 0]);
        raw.x = start[0];
        raw.y = start[1];
        raw.x2 = 0;
        raw.y2 = 0;
        raw.data = [30, start[0], target[0], start[1], target[1], -32, 0, 0];
        raw.init_linear();
        raw.data[6] = (0x8000 / i32::from(raw.data[0])) as i16;
        state.player_callback = PlayerCallback::Init;
        let projectile = Self {
            raw,
            callback: ProjectileCallback::WaitPlayerThrow,
            invisible: false,
            init,
        };
        state.last_projectile = Some(projectile.projection());
        projectile
    }

    pub fn step(&mut self, state: &mut State) -> bool {
        match self.callback {
            ProjectileCallback::WaitPlayerThrow => {
                if state.player_image.command == 1 {
                    self.callback = ProjectileCallback::ArcFlight;
                }
            }
            ProjectileCallback::ArcFlight => {
                if self.raw.translate_linear() {
                    self.raw.data[0] = 0;
                    self.invisible = true;
                    self.callback = ProjectileCallback::Finish;
                } else {
                    self.raw.data[7] = self.raw.data[7].wrapping_add(self.raw.data[6]);
                    let angle = (self.raw.data[7] >> 8) as u8;
                    let sine = (i32::from(firered_data::trig::sine_table()[usize::from(angle)])
                        * i32::from(self.raw.data[5]))
                        >> 8;
                    self.raw.y2 = self.raw.y2.wrapping_add(sine as i16);
                }
            }
            ProjectileCallback::Finish => {
                if state.player_image.ended {
                    self.raw.data[0] = self.raw.data[0].wrapping_add(1);
                    if self.raw.data[0] > 0 {
                        state.player_image.start(0);
                        self.raw.in_use = false;
                    }
                }
            }
        }
        state.last_projectile = Some(self.projection());
        self.raw.in_use
    }

    pub fn projection(&self) -> Value {
        json!({"x":self.raw.x,"y":self.raw.y,"x2":self.raw.x2,"y2":self.raw.y2,
            "data":self.raw.data,"callback":format!("{:?}",self.callback),
            "invisible":self.invisible,"in_use":self.raw.in_use})
    }
}

/// Native-width SwayMon task. Sprite ids are the existing portable battler
/// channels; neither elapsed time nor an estimated lifetime ends this task.
#[derive(Debug)]
pub(super) struct Sway {
    pub data: [i16; 16],
    pub slot: usize,
}
impl Sway {
    pub fn new(args: &[i32], slot: usize, attacker: usize, target: usize) -> Self {
        let arg = |i: usize| args.get(i).copied().unwrap_or(0) as i16;
        let mut data = [0; 16];
        data[0] = arg(0);
        data[1] = if attacker & 1 == 0 {
            arg(1)
        } else {
            arg(1).wrapping_neg()
        };
        data[2] = arg(2);
        data[3] = arg(3);
        data[4] = slot as i16;
        data[5] = if arg(4) == 0 { attacker } else { target } as i16;
        data[12] = 1;
        Self { data, slot }
    }
    pub fn step(&mut self, mon: &mut BattlerAnchor) -> bool {
        let sine_index = (self.data[10] as u16).wrapping_add(self.data[2] as u16);
        self.data[10] = sine_index as i16;
        let wave = sine_index >> 8;
        let sine = ((i32::from(firered_data::trig::sine_table()[usize::from(wave)])
            * i32::from(self.data[1]))
            >> 8) as i16;
        if self.data[0] == 0 {
            mon.x2 = i32::from(sine);
        } else {
            mon.y2 = i32::from(if self.data[5] & 1 == 0 {
                sine.wrapping_abs()
            } else {
                sine.wrapping_abs().wrapping_neg()
            });
        }
        if (wave > 0x7f && self.data[11] == 0 && self.data[12] == 1)
            || (wave < 0x7f && self.data[11] == 1 && self.data[12] == 0)
        {
            self.data[11] ^= 1;
            self.data[12] ^= 1;
            self.data[3] = self.data[3].wrapping_sub(1);
            if self.data[3] == 0 {
                mon.x2 = 0;
                mon.y2 = 0;
                return false;
            }
        }
        true
    }
    pub fn projection(&self, mon: &BattlerAnchor, alive: bool) -> Value {
        json!({"data":self.data,"bank":self.slot,"x2":mon.x2,"y2":mon.y2,"alive":alive})
    }
}
