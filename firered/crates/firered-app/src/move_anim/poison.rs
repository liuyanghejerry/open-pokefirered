//! Motion shared by poison-type attacks. Positions use the same fixed-point
//! arithmetic as the sprite callbacks, including signed division on impact.

use firered_data::trig::sin_scaled;

pub(super) fn bubble_offset(age: u32) -> (i32, i32) {
    let tick = age as i32;
    (sin_scaled((11 * tick) as u8, 4), -((48 * tick) >> 8))
}

/// Sludge Bomb splinters lose a constant fraction of their initial velocity
/// each frame. The quotient is truncated towards zero, then position is
/// shifted arithmetically (important for the negative directions).
#[derive(Debug, Clone)]
pub(super) struct Splinter {
    remaining: i32,
    position: [i16; 2],
    velocity: [i16; 2],
    slowdown: [i16; 2],
}

impl Splinter {
    pub(super) fn new(x: i32, y: i32, duration: i32) -> Self {
        let duration = duration.max(1);
        let velocity = [x, y].map(|d| ((d << 8) / duration) as i16);
        let mut particle = Self {
            remaining: duration,
            position: [0; 2],
            velocity,
            slowdown: velocity.map(|v| (i32::from(v) / duration) as i16),
        };
        particle.step();
        particle
    }

    pub(super) fn step(&mut self) -> bool {
        for i in 0..2 {
            self.position[i] = self.position[i].wrapping_add(self.velocity[i]);
            self.velocity[i] = self.velocity[i].wrapping_sub(self.slowdown[i]);
        }
        self.remaining -= 1;
        self.remaining > 0
    }

    pub(super) fn offset(&self) -> (i32, i32) {
        (i32::from(self.position[0] >> 8), i32::from(self.position[1] >> 8))
    }
}

/// Smog and Mist circle a battler. Each pass behind the battler changes OBJ
/// priority, while the downward displacement accumulates independently.
#[derive(Debug, Clone)]
pub(super) struct Cloud {
    pub(super) init: (i16, i16),
    remaining: i32,
    phase: u8,
    drift: i16,
    speed: i16,
    pub(super) front: i32,
}

impl Cloud {
    pub(super) fn new(init: (i16, i16), distance: i32, duration: i32) -> Self {
        // InitAnimLinearTranslation reserves bit zero for direction.
        let speed = super::linear_delta(distance, duration, 8) as i16;
        // The initializer takes the first sample, then AnimateSprites the second.
        Self { init, remaining: (duration - 2).max(0), phase: 67, drift: speed.wrapping_mul(2), speed, front: 1 }
    }

    pub(super) fn step(&mut self) -> bool {
        if self.remaining == 0 { return false; }
        self.phase = self.phase.wrapping_add(3);
        self.drift = self.drift.wrapping_add(self.speed);
        self.remaining -= 1;
        true
    }

    pub(super) fn priority(&self) -> i32 {
        self.front + i32::from(!(64..192).contains(&self.phase))
    }

    pub(super) fn offset(&self) -> (i32, i32) {
        (sin_scaled(self.phase, 32),
         sin_scaled(self.phase.wrapping_sub(64), 6) + i32::from(self.drift >> 8))
    }
}

/// Poison Gas arcs horizontally during approach, swirls around the target
/// while sinking, then leaves from the last sample at three pixels per tick.
#[derive(Clone, Debug)]
pub(super) struct Gas {
    start: (i32, i32),
    center: (i32, i32),
    right: bool,
    flight: super::LinearFlight,
    phase: GasPhase,
    pub(super) priority: i32,
    pub(super) offset: (i32, i32),
}

#[derive(Clone, Copy, Debug)]
enum GasPhase {
    Approach(u8),
    Swirl(u8),
    Exit((i32, i32)),
}

impl Gas {
    pub(super) fn new(start: (i32, i32), center: (i32, i32), dx: i32, duration: i32) -> Self {
        let right = center.0 > start.0;
        let flight = super::LinearFlight::new(duration, start, (center.0 + dx, center.1));
        Self { start, center, right, flight, phase: GasPhase::Approach(0),
            priority: if right { 2 } else { 3 }, offset: (0, 0) }
    }

    pub(super) fn step(&mut self) -> bool {
        let (x, y) = match self.phase {
            GasPhase::Approach(angle) => {
                self.flight.advance();
                if self.flight.left > 0 {
                    let step = if self.right { 8 } else { -8 };
                    self.phase = GasPhase::Approach(angle.wrapping_add_signed(step));
                    (self.start.0 + self.flight.x2 + sin_scaled(angle, 16), self.start.1 + self.flight.y2)
                } else {
                    let angle: u8 = if self.right { 204 } else { 80 };
                    self.flight = super::LinearFlight::new(80, (0, 0), (0, 29));
                    self.phase = GasPhase::Swirl(angle + 2);
                    (self.center.0 + sin_scaled(angle, 32), self.center.1)
                }
            }
            GasPhase::Swirl(angle) => {
                self.flight.advance();
                let x = self.center.0 + sin_scaled(angle, 32);
                let y = self.center.1 + self.flight.y2 + firered_data::trig::cos_scaled(angle, -3);
                let front = if self.right { 1 } else { 2 };
                self.priority = front + i32::from(!(64..192).contains(&angle));
                if self.flight.left == 0 {
                    let exit = if self.right { 256 } else { -16 };
                    let frames = ((exit - x).abs() / 3).max(1);
                    self.flight = super::LinearFlight::new(frames, (x, y), (exit, y + 4));
                    self.phase = GasPhase::Exit((x, y));
                } else {
                    self.phase = GasPhase::Swirl(angle.wrapping_add(4));
                }
                (x, y)
            }
            GasPhase::Exit((x, y)) => {
                if !self.flight.step_direct() { return false; }
                (x + self.flight.x2, y + self.flight.y2)
            }
        };
        self.offset = (x - self.start.0, y - self.start.1);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bubble_and_sludge_displacements_keep_their_different_rounding() {
        assert_eq!(bubble_offset(1), (1, 0));
        assert_eq!(bubble_offset(6), (3, -1));
        assert_eq!(bubble_offset(20), (-4, -3));
        let mut splinter = Splinter::new(-42, -42, 20);
        assert_eq!(splinter.offset(), (-3, -3));
        for _ in 2..20 { assert!(splinter.step()); }
        assert_eq!(splinter.offset(), (-23, -23));
        assert!(!splinter.step());
    }

    #[test]
    fn smog_keeps_the_vertical_direction_bit_out_of_the_drift_speed() {
        let mut cloud = Cloud::new((0, -36), 48, 240);
        assert_eq!(cloud.offset(), (31, 0));
        assert_eq!(cloud.priority(), 1);
        for _ in 0..44 { assert!(cloud.step()); }
        assert_eq!(cloud.priority(), 2);
        assert_eq!(cloud.offset(), (-32, 6));
        for _ in 44..238 { assert!(cloud.step()); }
        assert_eq!(cloud.offset(), (10, 40));
        assert!(!cloud.step());
    }
}
