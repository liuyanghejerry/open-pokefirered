//! The letter held separately from a boarded BoxPokemon (daycare.c).
use crate::native_mail::{self, MailError, MailMon, MailOwner, NativeMail, NativeMailBank};

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct DaycareMail {
    pub message: NativeMail,
    pub ot_name: [u8; 8],
    pub mon_name: [u8; 11],
    /// FRLG leaves these two language nibbles untouched.
    pub languages: u8,
}

impl DaycareMail {
    /// StorePokemonInDaycare copies the complete letter before
    /// TakeMailFromMon clears only the bank's item and the mon's references.
    pub fn take(
        mon: &mut MailMon,
        bank: &mut NativeMailBank,
        owner: &MailOwner,
        nickname: [u8; 10],
    ) -> Result<Option<Self>, MailError> {
        let mut trace = Vec::new();
        if !native_mail::mon_has_mail(mon, &mut trace) {
            return Ok(None);
        }
        let mut stored = Self {
            message: *bank.slot(mon.mail_id)?,
            ot_name: [0; 8],
            mon_name: [0; 11],
            languages: 0,
        };
        for (target, byte) in stored.ot_name.iter_mut().zip(owner.name) {
            *target = byte;
            if byte == 0xff {
                break;
            }
        }
        for (target, byte) in stored
            .mon_name
            .iter_mut()
            .zip(nickname.into_iter().chain([0xff]))
        {
            *target = byte;
            if byte == 0xff {
                break;
            }
        }
        bank.take_erase(mon, &mut trace)?;
        Ok(Some(stored))
    }

    /// TakeSelectedPokemonFromDaycare calls GiveMailToMon2, then clears the
    /// separate letter. Allocation copies the original sender/words verbatim.
    pub fn restore(
        &mut self,
        mon: &mut MailMon,
        bank: &mut NativeMailBank,
        owner: &MailOwner,
    ) -> u8 {
        if self.message.item() == 0 {
            return native_mail::NO_MAIL;
        }
        let id = bank.give_foreign(mon, owner, self.message, &mut Vec::new());
        self.ot_name.fill(0);
        self.mon_name.fill(0);
        self.message.clear();
        id
    }
}

#[cfg(test)]
mod tests;
