//! Fire animation callbacks. The orbit and its base translation run on
//! the sprite clock. A retired sprite can still be in the uploaded OAM.

use super::LinearFlight;
use firered_data::trig::{cos_scaled, sin_scaled};

#[derive(Clone, Debug)]
pub(super) enum Motion {
    Outward { delay: i32 },
    Spin { speed: i32, delta: i32, width: i32 },
    Ring { angle: i32, flight: LinearFlight, destination: (i32, i32) },
}

#[derive(Clone, Debug)]
pub(super) struct Flame {
    pub init: (i16, i16),
    pub motion: Motion,
    pub age: i32,
    pub duration: i32,
}

impl Flame {
    pub(super) fn step(&mut self) -> bool {
        self.age += 1;
        if let Motion::Ring { flight, .. } = &mut self.motion {
            if (18..43).contains(&self.age) {
                flight.step();
            }
        }
        self.age < self.duration
    }

    pub(super) fn hidden(&self) -> bool {
        matches!(self.motion, Motion::Outward { delay } if self.age <= delay)
    }

    pub(super) fn offset(&self) -> (i32, i32) {
        let circle = |angle: i32, radius: i32| {
            (sin_scaled(angle as u8, radius), cos_scaled(angle as u8, radius))
        };
        match &self.motion {
            Motion::Outward { delay } => {
                let t = (self.age - delay - 1).max(0);
                circle(10 * t, t * 208 >> 8)
            }
            Motion::Spin { speed, delta, width } => {
                let x = sin_scaled((self.age * delta) as u8, *width);
                (x, -(((self.age + 1) * speed) >> 8))
            }
            Motion::Ring { angle, flight, destination } => {
                let (x, y) = if self.age >= 43 { *destination } else { (flight.x2, flight.y2) };
                let (dx, dy) = circle(angle + self.age * 20, 28);
                (x + dx, y + dy)
            }
        }
    }
}
