//! Scalar state of BPRE FallWarpEffect_3 through _6.
//! The caller owns map loading, weather, Sprite callbacks and task scheduling.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhaseState {
    pub data: [i16; 16],
    pub y: i16,
    pub y2: i16,
    pub object_flags: u32,
    pub priority_byte: u8,
    /// Sprite byte 0x42: low six bits are the cached table, high two the mode.
    pub packed_subsprites: u8,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Signals {
    /// TRUE from the native callback: dispatch the next phase this same frame.
    pub continue_dispatch: bool,
    pub sound: Option<u16>,
    pub clear_pan_callback: bool,
    /// Requested camera offset, before SetCameraPanning's vertical baseline.
    pub camera_pan: Option<(i16, i16)>,
}

impl PhaseState {
    /// Execute one callback, with task.data[0] retaining the native zero-based
    /// phase index. No ground callback runs here or consumes its trigger flags.
    pub fn step(&mut self, corner_y: i8, camera_offset_y: i16) -> Signals {
        let mut out = Signals::default();
        match self.data[0] {
            2 => {
                self.y2 = self
                    .y
                    .wrapping_neg()
                    .wrapping_add(i16::from(corner_y))
                    .wrapping_sub(camera_offset_y);
                self.data[1] = 1;
                self.data[2] = 0;
                self.object_flags &= !(1 << 13);
                out.sound = Some(37); // SE_FALL
                self.data[0] = self.data[0].wrapping_add(1);
            }
            3 => {
                self.y2 = self.y2.wrapping_add(self.data[1]);
                if self.data[1] < 8 {
                    self.data[2] = self.data[2].wrapping_add(self.data[1]);
                    if self.data[2] & 15 != 0 {
                        self.data[1] = self.data[1].wrapping_mul(2);
                    }
                }
                if self.data[3] == 0 && self.y2 >= -16 {
                    self.data[3] = self.data[3].wrapping_add(1);
                    self.object_flags &= !(1 << 26);
                    self.packed_subsprites =
                        (self.packed_subsprites & 63) | (((self.data[4] as u16) << 6) as u8);
                    self.object_flags |= 1 << 2;
                }
                if self.y2 >= 0 {
                    out.sound = Some(207); // SE_M_STRENGTH
                    self.object_flags |= (1 << 3) | (1 << 5);
                    self.y2 = 0;
                    self.data[0] = self.data[0].wrapping_add(1);
                }
            }
            4 => {
                self.data[0] = self.data[0].wrapping_add(1);
                self.data[1] = 4;
                self.data[2] = 0;
                out.clear_pan_callback = true;
                out.continue_dispatch = true;
            }
            5 => {
                out.camera_pan = Some((0, self.data[1]));
                self.data[1] = self.data[1].wrapping_neg();
                self.data[2] = self.data[2].wrapping_add(1);
                if self.data[2] & 3 == 0 {
                    self.data[1] >>= 1;
                }
                if self.data[1] == 0 {
                    self.data[0] = self.data[0].wrapping_add(1);
                }
            }
            phase => panic!("FallWarp scalar callback not implemented: {phase}"),
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(hex: &str) -> [i16; 16] {
        std::array::from_fn(|i| {
            let lo = u8::from_str_radix(&hex[i * 4..i * 4 + 2], 16).unwrap();
            let hi = u8::from_str_radix(&hex[i * 4 + 2..i * 4 + 4], 16).unwrap();
            i16::from_le_bytes([lo, hi])
        })
    }

    #[test]
    fn every_controlled_original_rom_callback_matches() {
        let mut counts = [0; 4];
        for line in include_str!("../../../docs/regression-fall-phase-rom/trace.csv")
            .lines()
            .skip(1)
        {
            let r: Vec<_> = line.split(',').collect();
            let n = |i: usize| r[i].parse::<i64>().unwrap();
            let mut state = PhaseState {
                data: words(r[9]),
                y: n(2) as i16,
                y2: n(5) as i16,
                object_flags: n(6) as u32,
                priority_byte: n(7) as u8,
                packed_subsprites: n(8) as u8,
            };
            let out = state.step(n(3) as i8, n(4) as i16);
            assert_eq!(state.data, words(r[18]), "case {}", r[0]);
            assert_eq!(state.y2, n(11) as i16, "case {}", r[0]);
            assert_eq!(state.object_flags, n(12) as u32, "case {}", r[0]);
            assert_eq!(state.priority_byte, n(13) as u8);
            assert_eq!(state.packed_subsprites, n(14) as u8);
            assert_eq!(out.continue_dispatch, n(10) != 0);
            let (pan_x, pan_y) = out
                .camera_pan
                .map(|(x, y)| (x as u16, y.wrapping_add(32) as u16))
                .unwrap_or((0x5555, 0xaaaa));
            assert_eq!((pan_x, pan_y), (n(15) as u16, n(16) as u16));
            assert_eq!(
                if out.clear_pan_callback {
                    0
                } else {
                    0x08000001
                },
                n(17)
            );
            // Sound calls are bound by the original callback source; this CPU
            // fixture samples state, not the audio backend's output.
            assert_eq!(
                out.sound,
                match n(1) {
                    3 => Some(37),
                    4 if (n(5) as i16).wrapping_add(words(r[9])[1]) >= 0 => Some(207),
                    _ => None,
                }
            );
            counts[n(1) as usize - 3] += 1;
        }
        assert_eq!(counts, [576, 7680, 4, 45]);
    }
}
