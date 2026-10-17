//! SpinObjectEvent scalar decision (BPRE 0x0808576c). It requests a held
//! face action; it never turns the object or runs a Sprite callback itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spin {
    pub delay: i16,
    pub turns: i16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decision {
    pub direction: u8,
    pub clear_finished: bool,
    pub face: Option<u8>,
    pub accepted: bool,
}

impl Spin {
    /// Ordinary field operation, outside Quest Log playback. A single movement
    /// with no held action yields native status 16 (truthy), so it can advance
    /// the spin counters even though SetHeldMovement then rejects the request.
    pub fn step(&mut self, facing: u8, single: bool, held: bool, finished: bool) -> Decision {
        assert!(facing <= 4);
        let mut out = Decision {
            direction: facing,
            clear_finished: false,
            face: None,
            accepted: false,
        };
        if held && !finished {
            return out;
        }
        out.clear_finished = held && finished;
        if self.delay != 0 {
            self.delay = self.delay.wrapping_sub(1);
            if self.delay != 0 {
                return out;
            }
        }
        let next = [1, 3, 4, 2, 1][usize::from(facing)];
        out.direction = next;
        out.face = Some(next);
        out.accepted = !single;
        if self.turns < 12 {
            self.turns = self.turns.wrapping_add(1);
        }
        // Thumb ASR register uses the low eight bits of the shift count.
        let shift = (self.turns as u16 & 255) as u32;
        self.delay = if shift >= 32 {
            0
        } else {
            (12_i32 >> shift) as i16
        };
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn controlled_original_spin_calls() {
        let fixture = include_str!("../../../docs/regression-rope-spin-rom/trace.csv");
        let mut count = 0;
        for row in fixture.lines().skip(1) {
            let v: Vec<i32> = row.split(',').map(|s| s.parse().unwrap()).collect();
            let mut spin = Spin {
                delay: v[1] as i16,
                turns: v[2] as i16,
            };
            let decision = spin.step(v[0] as u8, v[3] != 0, v[4] != 0, v[5] != 0);
            assert_eq!(
                (spin.delay, spin.turns, decision.direction),
                (v[6] as i16, v[7] as i16, v[8] as u8),
                "row {count}"
            );
            let held = if decision.accepted {
                true
            } else if decision.clear_finished {
                false
            } else {
                v[4] != 0
            };
            let finished = if decision.accepted || decision.clear_finished {
                false
            } else {
                v[5] != 0
            };
            let action = if decision.accepted {
                decision.face.unwrap() - 1
            } else if decision.clear_finished {
                255
            } else {
                29
            };
            assert_eq!(
                (held, finished, action),
                (v[9] != 0, v[10] != 0, v[11] as u8),
                "row {count}"
            );
            assert_eq!(v[12], v[0], "request must not turn the object");
            assert_eq!(v[13], if decision.clear_finished { 0 } else { 123 });
            assert_eq!(
                v[14],
                if decision.clear_finished || decision.accepted {
                    0
                } else {
                    456
                }
            );
            count += 1;
        }
        assert_eq!(count, 2880);
    }
}
