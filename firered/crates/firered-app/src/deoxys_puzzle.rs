//! Birth Island's original triangle route and step-limit state machine.
//! Coordinates and limits follow FRLG `field_specials.c`, not interaction count.

pub const POSITIONS: [(i32, i32); 11] = [
    (15, 12), (11, 14), (15, 8), (19, 14), (12, 11), (18, 11),
    (15, 14), (11, 14), (19, 14), (15, 15), (15, 10),
];
pub const STEP_CAPS: [u16; 10] = [4, 8, 8, 8, 4, 4, 4, 6, 3, 3];

pub fn sheet(stage: u16) -> &'static firered_data::SpriteSheet {
    static SHEETS: std::sync::OnceLock<Vec<firered_data::SpriteSheet>> = std::sync::OnceLock::new();
    &SHEETS.get_or_init(|| include_bytes!("../../../assets/deoxys_rock/stages.bin")
        .chunks_exact(32*32*4).map(|raw|firered_data::SpriteSheet::from_rgba(raw,32,32,32,32)).collect())[usize::from(stage.min(10))]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Reset,
    Move(u16),
    Awaken,
    AlreadyAwake,
}

impl Outcome {
    pub fn result(self) -> u16 {
        match self { Self::Reset => 0, Self::Move(_) => 1, Self::Awaken => 2, Self::AlreadyAwake => 3 }
    }
    pub fn movement(self) -> Option<((i32, i32), u16)> {
        match self {
            Self::Reset => Some((POSITIONS[0], 60)),
            Self::Move(stage) => POSITIONS.get(stage as usize).copied().map(|p| (p, 5)),
            _ => None,
        }
    }
}

pub fn interact(stage: u16, steps: u16, awakened: bool) -> Outcome {
    if awakened { return Outcome::AlreadyAwake; }
    // Corrupt/out-of-range persisted stages recover at the starting point.
    if stage > 10 || (stage > 0 && steps > STEP_CAPS[stage as usize - 1]) {
        return Outcome::Reset;
    }
    if stage == 10 { Outcome::Awaken } else { Outcome::Move(stage + 1) }
}

pub fn completed_step(steps: u16) -> u16 {
    if steps >= 99 { 0 } else { steps + 1 }
}

/// The original effect accumulates truncated 1/16-pixel deltas, then snaps on
/// one final frame. Keeping this separate avoids floating-point drift.
pub struct Slide {
    position: (i32, i32),
    delta: (i32, i32),
    target: (i32, i32),
    remaining: u16,
}

pub struct Shatter {
    pub frame: u16,
    pub object: usize,
    pub origin: (i32, i32),
}
impl Shatter {
    pub const BURST: u16 = 122;
    pub const END: u16 = 206;
    pub fn tick(&mut self) { self.frame=self.frame.saturating_add(1); }
    pub fn shake(&self) -> i32 {
        if self.frame==0 || self.frame>=Self::END { return 0; }
        let ending=self.frame.saturating_sub(Self::BURST-1);
        let amplitude=4-i32::from((ending/21).min(4));
        if self.frame/2%2==1 {-amplitude} else if self.frame<2 {0} else {amplitude}
    }
    pub fn fragment_positions(&self) -> Option<[(i32,i32);4]> {
        if self.frame<Self::BURST || self.frame>=Self::END {return None;}
        let age=i32::from(self.frame-Self::BURST+1);
        Some([(-16,-12),(16,-12),(-16,12),(16,12)].map(|(dx,dy)|
            (self.origin.0+8+dx*age,self.origin.1-4+dy*age)))
    }
}
impl Slide {
    pub fn new(from: (i32, i32), target: (i32, i32), frames: u16) -> Self {
        assert!(frames > 0);
        Self { position:(from.0*16,from.1*16),
            delta:((target.0-from.0)*16/i32::from(frames),(target.1-from.1)*16/i32::from(frames)),target,remaining:frames }
    }
    pub fn tick(&mut self) -> ((i32, i32), bool) {
        if self.remaining == 0 { return (self.target,true); }
        self.remaining-=1;self.position.0+=self.delta.0;self.position.1+=self.delta.1;
        ((self.position.0>>4,self.position.1>>4),false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shatter_waits_121_frames_then_fragments_and_damps_shake() {
        let mut effect=Shatter{frame:0,object:0,origin:(240,160)};
        assert_eq!(effect.shake(),0);
        for frame in 1..Shatter::BURST {
            effect.tick();assert_eq!(effect.frame,frame);assert!(effect.fragment_positions().is_none());
            assert!(effect.shake().abs()<=4);
        }
        effect.tick();assert_eq!(effect.fragment_positions(),Some([(232,144),(264,144),(232,168),(264,168)]));
        for (frame,amplitude) in [(141,4),(142,3),(163,2),(184,1),(205,0),(206,0)] {
            effect.frame=frame;assert_eq!(effect.shake().abs(),amplitude);
        }
        assert!(effect.fragment_positions().is_none());
    }
    #[test]
    fn slide_uses_fixed_point_and_final_snap() {
        for frames in [5,60] {
            let mut slide=Slide::new((240,192),(176,224),frames);
            for n in 1..=frames {
                let (position,done)=slide.tick();assert!(!done);
                assert_eq!(position,((240*16+(-64*16/i32::from(frames))*i32::from(n))>>4,(192*16+(32*16/i32::from(frames))*i32::from(n))>>4));
            }
            assert_eq!(slide.tick(),((176,224),true));
        }
    }

    #[test]
    fn original_route_accepts_exact_caps_and_requires_final_interaction() {
        assert_eq!(interact(0, 99, false), Outcome::Move(1));
        for stage in 1..=10 {
            let outcome=interact(stage, STEP_CAPS[stage as usize-1], false);
            if stage==10 { assert_eq!(outcome,Outcome::Awaken); }
            else {
                assert_eq!(outcome,Outcome::Move(stage+1));
                assert_eq!(outcome.movement(),Some((POSITIONS[stage as usize+1],5)));
            }
        }
        assert_eq!(Outcome::Awaken.result(),2);
        assert_eq!(Outcome::Awaken.movement(),None);
    }

    #[test]
    fn every_stage_resets_when_one_step_over_budget() {
        for stage in 1..=10 {
            let outcome=interact(stage,STEP_CAPS[stage as usize-1]+1,false);
            assert_eq!(outcome,Outcome::Reset);
            assert_eq!(outcome.result(),0);
            assert_eq!(outcome.movement(),Some(((15,12),60)));
        }
        assert_eq!(interact(u16::MAX,0,false),Outcome::Reset);
        assert_eq!(interact(u16::MAX,u16::MAX,true),Outcome::AlreadyAwake);
        assert_eq!(Outcome::AlreadyAwake.result(),3);
        assert_eq!(Outcome::AlreadyAwake.movement(),None);
    }

    #[test]
    fn step_counter_rolls_over_at_one_hundred() {
        for steps in 0..99 { assert_eq!(completed_step(steps),steps+1); }
        assert_eq!(completed_step(99),0);
        assert_eq!(completed_step(u16::MAX),0);
    }
}
