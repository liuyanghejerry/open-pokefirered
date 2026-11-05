//! Original single-layout CHOOSE_MULTIPLE ready-task input.
//!
//! Confirmation validates the selected order in the caller. Cancel requests
//! the text/YES-NO task; it does not clear that order or move to CANCEL yet.
use crate::mailbox_party_input::{Cursor, Error, CANCEL};

pub(crate) const CONFIRM: u8 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Ignored,
    Move { from: u8, to: u8 },
    Choose(u8),
    Validate,
    CancelQuestion,
    // START animates both slots even when it was already on CONFIRM.
    JumpToConfirm { from: u8 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Outcome {
    pub action: Action,
    pub sound: Option<u16>,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Input {
    pub new: u16,
    pub repeated: u16,
    pub lr: u8,
    pub fade_active: bool,
    pub link_wait: bool,
}

impl Cursor {
    /// Task_HandleChooseMonInput + PartyMenuButtonHandler, menu type 4,
    /// action CHOOSE_MON. Priority-one printing and subsequent tasks belong
    /// to the host. In particular this task has no egg/fainted rejection:
    /// their action menus still offer SUMMARY and CANCEL.
    pub(crate) fn step_choose_multiple(
        &mut self,
        party_count: u8,
        input: Input,
    ) -> Result<Outcome, Error> {
        if !(1..=6).contains(&party_count) {
            return Err(Error::PartyCount(party_count));
        }
        if self.slot >= party_count && self.slot != CONFIRM && self.slot != CANCEL {
            return Err(Error::Slot(self.slot));
        }
        if self.last_selected >= party_count {
            return Err(Error::LastSelected(self.last_selected));
        }
        let ignored = Outcome {
            action: Action::Ignored,
            sound: None,
        };
        if input.fade_active || input.link_wait {
            return Ok(ignored);
        }
        if input.new & 8 != 0 {
            let from = self.slot;
            self.slot = CONFIRM;
            return Ok(Outcome {
                action: Action::JumpToConfirm { from },
                sound: Some(5),
            });
        }
        let movement = crate::party_menu::input::direction(input.repeated, input.lr);
        if movement != 0 {
            let from = self.slot;
            match movement {
                -1 => {
                    self.slot = match self.slot {
                        0 => CANCEL,
                        CONFIRM => party_count - 1,
                        CANCEL => CONFIRM,
                        slot => slot - 1,
                    }
                }
                1 => {
                    self.slot = if self.slot == CANCEL {
                        0
                    } else if self.slot == party_count - 1 {
                        CONFIRM
                    } else {
                        self.slot + 1
                    }
                }
                2 if party_count != 1 && self.slot == 0 => {
                    self.slot = if self.last_selected == 0 {
                        1
                    } else {
                        self.last_selected
                    };
                }
                -2 if self.slot != 0 && self.slot != CONFIRM && self.slot != CANCEL => {
                    self.last_selected = self.slot;
                    self.slot = 0;
                }
                _ => {}
            }
            return Ok(if self.slot == from {
                ignored
            } else {
                Outcome {
                    action: Action::Move {
                        from,
                        to: self.slot,
                    },
                    sound: Some(5),
                }
            });
        }
        let button = if input.new & 1 != 0 && self.slot == CANCEL {
            2
        } else {
            input.new & 3
        };
        Ok(match button {
            1 if self.slot == CONFIRM => Outcome {
                action: Action::Validate,
                sound: None,
            },
            1 => Outcome {
                action: Action::Choose(self.slot),
                sound: Some(5),
            },
            2 => Outcome {
                action: Action::CancelQuestion,
                sound: Some(5),
            },
            _ => ignored,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mailbox_party_input::lr_from_repeat;
    use std::io::Read;

    #[test]
    fn all_original_choose_multiple_ready_task_callbacks_match() {
        let compressed = include_bytes!("../../../assets/party_choose_input_native/cases.bin.gz");
        let mut raw = Vec::new();
        flate2::read::GzDecoder::new(&compressed[..])
            .read_to_end(&mut raw)
            .unwrap();
        assert_eq!(&raw[..4], b"PCI1");
        let count = u32::from_le_bytes(raw[4..8].try_into().unwrap()) as usize;
        assert_eq!(count, 383_040);
        assert_eq!(raw.len(), 8 + count * 17);
        for (case, row) in raw[8..].chunks_exact(17).enumerate() {
            let mut cursor = Cursor {
                slot: row[1],
                last_selected: row[2],
            };
            let input = Input {
                new: u16::from_le_bytes([row[3], row[4]]),
                repeated: u16::from_le_bytes([row[5], row[6]]),
                lr: lr_from_repeat(row[7], u16::from_le_bytes([row[5], row[6]])),
                fade_active: row[8] & 1 != 0,
                link_wait: row[8] & 2 != 0,
            };
            let outcome = cursor.step_choose_multiple(row[0], input).unwrap();
            let (action, animations, from, to) = match outcome.action {
                Action::Ignored => (0, 0, 255, 255),
                Action::Move { from, to } => (1, 2, from, to),
                Action::Choose(slot) => {
                    assert_eq!(slot, row[1]);
                    (2, 0, 255, 255)
                }
                Action::Validate => (3, 0, 255, 255),
                Action::CancelQuestion => (4, 0, 255, 255),
                Action::JumpToConfirm { from } => (5, 2, from, CONFIRM),
            };
            assert_eq!(
                (
                    action,
                    cursor.slot,
                    cursor.last_selected,
                    outcome.sound.unwrap_or(65535),
                    animations,
                    from,
                    to
                ),
                (
                    row[9],
                    row[10],
                    row[11],
                    u16::from_le_bytes([row[12], row[13]]),
                    row[14],
                    row[15],
                    row[16]
                ),
                "callback {case}: {row:?}"
            );
        }
    }

    #[test]
    fn cancel_question_keeps_cursor_and_invalid_cursor_changes_nothing() {
        let mut cursor = Cursor {
            slot: 3,
            last_selected: 2,
        };
        let before = cursor;
        assert_eq!(
            cursor
                .step_choose_multiple(
                    6,
                    Input {
                        new: 2,
                        ..Input::default()
                    }
                )
                .unwrap()
                .action,
            Action::CancelQuestion
        );
        assert_eq!(cursor, before);
        assert_eq!(
            cursor.step_choose_multiple(0, Input::default()),
            Err(Error::PartyCount(0))
        );
        assert_eq!(cursor, before);
        assert_eq!(
            cursor.step_choose_multiple(2, Input::default()),
            Err(Error::Slot(3))
        );
        assert_eq!(cursor, before);
    }
}
