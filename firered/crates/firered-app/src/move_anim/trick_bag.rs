//! AnimTrickBag and its three sprite callbacks from battle_anim_effects_1.c.
use firered_data::trig::{cos_scaled, sin_scaled};

// Signed angle increment and duration from gTrickBagCoordinates.
const ORBIT: [(i8, u8); 10] = [
    (5, 24), (0, 4), (-8, 16), (0, 2), (8, 16),
    (0, 2), (8, 16), (0, 2), (8, 16), (0, 16),
];

#[derive(Debug, Clone)]
enum Motion {
    Falling { speed: i16 },
    Landing,
    Circling { leg: usize, elapsed: u8 },
    Blinking { count: u8 },
}

#[derive(Debug, Clone)]
pub(super) struct Bag {
    pub init: (i16, i16),
    pub start_squash: bool,
    pub invisible: bool,
    start_y: i16,
    y: i16,
    angle: u8,
    motion: Motion,
}

impl Bag {
    pub fn new(anchor_x: i32, anchor_y: i32, y: i16, angle: u8) -> Self {
        Self { init: ((120 - anchor_x) as i16, y - anchor_y as i16), start_squash: false,
            invisible: false, start_y: y, y, angle, motion: Motion::Falling { speed: 20 } }
    }

    pub fn offset(&self) -> (i32, i32) {
        (cos_scaled(self.angle, 60), i32::from(self.y - self.start_y) + sin_scaled(self.angle, 20))
    }

    pub fn subpriority(&self) -> i32 {
        if (1..192).contains(&self.angle) { 31 } else { 29 }
    }

    pub fn step(&mut self, affine_ended: bool) -> bool {
        self.start_squash = false;
        match &mut self.motion {
            Motion::Falling { speed } => {
                if self.y > 78 {
                    self.start_squash = true;
                    self.motion = Motion::Landing;
                } else {
                    self.y += *speed / 10;
                    *speed += 3;
                }
            }
            Motion::Landing => {
                if affine_ended {
                    self.motion = Motion::Circling { leg: 0, elapsed: 0 };
                }
            }
            Motion::Circling { leg, elapsed } => {
                if let Some(&(delta, duration)) = ORBIT.get(*leg) {
                    if *elapsed == duration {
                        *elapsed = 0;
                        *leg += 1;
                    } else {
                        *elapsed += 1;
                        self.angle = self.angle.wrapping_add_signed(delta);
                    }
                } else {
                    // The terminator increments data[0] after installing Step3.
                    self.motion = Motion::Blinking { count: 1 };
                }
            }
            Motion::Blinking { count } => {
                if *count > 20 {
                    return false;
                }
                self.invisible = *count % 2 != 0;
                *count += 1;
            }
        }
        true
    }
}
