//! The ordinary single-layout mailbox GIVE party input callbacks.
//! Native cursor 7 is CANCEL; it is deliberately not a party-vector index.

pub(crate) use crate::party_menu::input::CANCEL;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Cursor {
    pub slot: u8,
    pub last_selected: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Ignored,
    Move { from: u8, to: u8 },
    Choose(u8),
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Outcome {
    pub action: Action,
    pub sound: Option<u16>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Error {
    PartyCount(u8),
    Slot(u8),
    LastSelected(u8),
}

/// Original GetLRKeysPressedAndHeld: LR mode is 1, and L wins over R.
pub(crate) fn lr_from_repeat(button_mode: u8, repeated: u16) -> u8 {
    if button_mode == 1 {
        if repeated & 0x200 != 0 {
            return 1;
        }
        if repeated & 0x100 != 0 {
            return 2;
        }
    }
    0
}

impl Cursor {
    pub(crate) const fn new() -> Self {
        Self { slot: 0, last_selected: 0 }
    }

    /// One ready Task_HandleChooseMonInput callback for GIVE_MAILBOX_MAIL.
    /// `repeated` is the entire native newAndRepeatedKeys mask, not just DPAD.
    /// `lr` is the original GetLRKeysPressedAndHeld result (0, L=1, R=2).
    /// Palette/link gates and the resulting GIVE or close task are caller-owned.
    pub(crate) fn step(
        &mut self,
        party_count: u8,
        new: u16,
        repeated: u16,
        lr: u8,
        selected_is_egg: bool,
    ) -> Result<Outcome, Error> {
        if !(1..=6).contains(&party_count) {
            return Err(Error::PartyCount(party_count));
        }
        if self.slot >= party_count && self.slot != CANCEL {
            return Err(Error::Slot(self.slot));
        }
        if self.last_selected >= party_count {
            return Err(Error::LastSelected(self.last_selected));
        }
        let ignored = Outcome { action: Action::Ignored, sound: None };
        let from = self.slot;
        let mut navigation = crate::party_menu::input::SingleNavigation { last_selected: self.last_selected };
        let button = navigation.buttons(&mut self.slot, party_count, new, repeated, lr);
        self.last_selected = navigation.last_selected;
        if self.slot != from {
            return Ok(Outcome { action: Action::Move { from, to: self.slot }, sound: Some(5) });
        }
        Ok(match button {
            1 if selected_is_egg => Outcome { action: Action::Ignored, sound: Some(26) },
            1 => Outcome { action: Action::Choose(self.slot), sound: Some(5) },
            2 => {
                self.slot = CANCEL;
                Outcome { action: Action::Cancel, sound: Some(5) }
            }
            // A|B is 3, so the original task's switch has no matching arm.
            _ => ignored,
        })
    }
}

#[cfg(test)]
#[path = "../../../../assets/recreation-mailbox/tests/mailbox_party_input_original.rs"]
mod tests;
