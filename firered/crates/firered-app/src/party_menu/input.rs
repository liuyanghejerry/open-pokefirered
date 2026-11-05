//! Original PartyMenuButtonHandler and non-chooseMultiple double layout.
//! The caller owns the selected slot; this visit owns lastSelectedSlot.
pub(crate) const CANCEL: u8 = 7;

/// The switch uses the whole newAndRepeatedKeys word, not a DPAD bit mask.
/// An unrecognised combination falls through to the configured L/R keys.
pub(crate) fn direction(repeated: u16, lr: u8) -> i8 {
    match repeated {
        0x40 => -1,
        0x80 => 1,
        0x20 => -2,
        0x10 => 2,
        _ => match lr {
            1 => -1,
            2 => 1,
            _ => 0,
        },
    }
}

/// Ordinary single layout (battle, field and mailbox). The caller owns the
/// task's A/B response; navigation returns the unmodified button word.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct SingleNavigation {
    pub(crate) last_selected: u8,
}

impl SingleNavigation {
    pub(crate) fn buttons(&mut self, slot: &mut u8, count: u8, new: u16, repeated: u16, lr: u8) -> u16 {
        debug_assert!((1..=6).contains(&count));
        debug_assert!(*slot < count || *slot == CANCEL);
        if new & 8 != 0 { return 8; }
        let movement = direction(repeated, lr);
        if movement != 0 {
            match movement {
                -1 => *slot = if *slot == 0 { CANCEL } else if *slot == CANCEL { count - 1 } else { *slot - 1 },
                1 => *slot = if *slot == CANCEL { 0 } else if *slot == count - 1 { CANCEL } else { *slot + 1 },
                2 if count != 1 && *slot == 0 => *slot = if self.last_selected == 0 { 1 } else { self.last_selected },
                -2 if *slot != 0 && *slot != CANCEL => { self.last_selected = *slot; *slot = 0; }
                _ => {}
            }
            return 0;
        }
        if new & 1 != 0 && *slot == CANCEL { 2 } else { new & 3 }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct DoubleNavigation {
    last_selected: u8,
}

impl DoubleNavigation {
    /// Returns the original A/B/START result. A movement attempt consumes
    /// the button even if its destination is absent. Callers play SELECT
    /// and animate both slots only when the actual slot changed.
    pub(crate) fn buttons(
        &mut self,
        slot: &mut u8,
        present: u8,
        new: u16,
        repeated: u16,
        lr: u8,
    ) -> u16 {
        debug_assert!(*slot < 6 || *slot == CANCEL);
        let movement = direction(repeated, lr);
        if new & 8 != 0 {
            return 8;
        }
        if movement != 0 {
            self.move_slot(slot, present, movement);
            return 0;
        }
        if new & 1 != 0 && *slot == CANCEL {
            2
        } else {
            new & 3
        }
    }

    fn move_slot(&mut self, slot: &mut u8, present: u8, movement: i8) {
        let occupied = |index: u8| present & (1 << index) != 0;
        match movement {
            -1 if *slot == 0 => *slot = CANCEL,
            -1 => {
                let start = if *slot == CANCEL { 6 } else { *slot };
                if let Some(next) = (0..start).rev().find(|&i| occupied(i)) {
                    *slot = next;
                } else if *slot == CANCEL {
                    *slot = 6;
                } // original pre-decrement, empty party only
            }
            1 if *slot == CANCEL => *slot = 0,
            1 => *slot = (*slot + 1..6).find(|&i| occupied(i)).unwrap_or(CANCEL),
            2 if *slot == 0 => {
                let next = if self.last_selected == 3 { 3 } else { 2 };
                if occupied(next) {
                    *slot = next;
                }
            }
            2 if *slot == 1 => {
                let next = if self.last_selected == 5 { 5 } else { 4 };
                if occupied(next) {
                    *slot = next;
                }
            }
            -2 if matches!(*slot, 2 | 3) => {
                self.last_selected = *slot;
                *slot = 0;
            }
            -2 if matches!(*slot, 4 | 5) => {
                self.last_selected = *slot;
                *slot = 1;
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests;
