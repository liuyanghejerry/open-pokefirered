//! DIG/Escape Rope vertical helpers from field_effect.c. The caller owns held
//! facing movements, task scheduling, map loading, visibility and final unlock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RopeMotion {
    /// movingState, offsetY, saved priority/subpriority/subspriteMode, then
    /// untouched caller storage. This is helper storage, not a task layout.
    pub data: [i16; 16],
    pub y2: i16,
    pub priority: u8,
    pub subpriority: u8,
    pub subsprite: u8,
    pub fixed_priority: bool,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Signals {
    pub moving: bool,
    pub camera_reset_2: bool,
    pub camera_reset_1: bool,
    pub click_sound: bool,
}

impl RopeMotion {
    fn airborne(&mut self) {
        self.fixed_priority = true;
        self.priority = 1;
        self.subpriority = 0;
        self.subsprite = 0;
    }

    pub fn step_out(&mut self) -> Signals {
        let mut out = Signals {
            moving: true,
            ..Signals::default()
        };
        if self.data[0] == 0 {
            out.camera_reset_2 = true;
            self.data[0] = 1;
        }
        match self.data[0] {
            1 => {
                self.y2 = self.y2.wrapping_sub(8);
                self.data[1] = self.data[1].wrapping_sub(8);
                if self.data[1] <= -16 {
                    self.airborne();
                    self.data[0] = 2;
                }
            }
            2 => {
                self.y2 = self.y2.wrapping_sub(8);
                self.data[1] = self.data[1].wrapping_sub(8);
                if self.data[1] <= -88 {
                    self.data[0] = 3;
                    out.moving = false;
                }
            }
            3 => out.moving = false,
            _ => {}
        }
        out
    }

    pub fn step_in(&mut self) -> Signals {
        let mut out = Signals {
            moving: true,
            ..Signals::default()
        };
        if self.data[0] == 0 {
            out.camera_reset_2 = true;
            self.data[1] = -88;
            self.y2 = self.y2.wrapping_sub(88);
            self.data[2] = i16::from(self.priority);
            self.data[3] = i16::from(self.subpriority);
            self.data[4] = i16::from(self.subsprite);
            self.airborne();
            self.data[0] = 1;
        }
        match self.data[0] {
            1 => {
                self.y2 = self.y2.wrapping_add(4);
                self.data[1] = self.data[1].wrapping_add(4);
                if self.data[1] >= -16 {
                    self.priority = (self.data[2] as u8) & 3;
                    self.subpriority = self.data[3] as u8;
                    self.subsprite = (self.data[4] as u8) & 3;
                    self.data[0] = 2;
                }
            }
            2 => {
                self.y2 = self.y2.wrapping_add(4);
                self.data[1] = self.data[1].wrapping_add(4);
                if self.data[1] >= 0 {
                    self.data[0] = 3;
                    out.moving = false;
                    out.camera_reset_1 = true;
                    out.click_sound = true;
                }
            }
            3 => out.moving = false,
            _ => {}
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(fields: &[&str]) -> RopeMotion {
        let bytes = fields[6].as_bytes();
        let mut data = [0; 16];
        for (i, word) in data.iter_mut().enumerate() {
            let lo = u8::from_str_radix(std::str::from_utf8(&bytes[i * 4..i * 4 + 2]).unwrap(), 16)
                .unwrap();
            let hi = u8::from_str_radix(
                std::str::from_utf8(&bytes[i * 4 + 2..i * 4 + 4]).unwrap(),
                16,
            )
            .unwrap();
            *word = i16::from_le_bytes([lo, hi]);
        }
        RopeMotion {
            data,
            y2: fields[0].parse().unwrap(),
            priority: fields[1].parse().unwrap(),
            subpriority: fields[2].parse().unwrap(),
            subsprite: fields[3].parse().unwrap(),
            fixed_priority: fields[4] == "1",
        }
    }

    #[test]
    fn original_cpu_vertical_helpers() {
        let fixture = include_str!("../../../docs/regression-rope-motion-rom/trace.csv");
        let mut count = 0;
        for row in fixture.lines().skip(1) {
            let fields: Vec<_> = row.split(',').collect();
            let mut state = parse(&fields[1..8]);
            let expected = parse(&fields[8..15]);
            let signals = if fields[0] == "0" {
                state.step_out()
            } else {
                state.step_in()
            };
            assert_eq!(state, expected, "record {count}");
            assert_eq!(signals.moving, fields[13] == "1", "record {count}");
            count += 1;
        }
        assert_eq!(count, 7680);
    }

    #[test]
    fn normal_motion_preserves_initial_y2_and_leaves_final_unlock_to_task() {
        let initial = RopeMotion {
            data: [0; 16],
            y2: 37,
            priority: 2,
            subpriority: 127,
            subsprite: 1,
            fixed_priority: false,
        };
        let mut departure = initial;
        for frame in 1..=11 {
            let signals = departure.step_out();
            assert_eq!(signals.camera_reset_2, frame == 1);
            assert_eq!(signals.moving, frame < 11);
        }
        assert_eq!(departure.y2, 37 - 88);
        let mut arrival = initial;
        for frame in 1..=22 {
            let signals = arrival.step_in();
            assert_eq!(signals.camera_reset_2, frame == 1);
            assert_eq!(signals.click_sound, frame == 22);
            assert_eq!(signals.camera_reset_1, frame == 22);
            assert_eq!(signals.moving, frame < 22);
        }
        assert_eq!(arrival.y2, 37);
        assert_eq!(
            (arrival.priority, arrival.subpriority, arrival.subsprite),
            (2, 127, 1)
        );
        assert!(arrival.fixed_priority);
    }
}
