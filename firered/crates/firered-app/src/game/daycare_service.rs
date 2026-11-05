//! Day-Care boarding owns the transfer between party, boxed mon and mail bank.
use super::{FireRedGame, ObjectSlotOwner};
use firered_data::{daycare::DaycareMail, native_mail::NO_MAIL, DaycareSlot, Mon};

impl FireRedGame {
    pub(super) fn store_daycare_party_mon(&mut self, index: usize) -> Result<DaycareSlot, String> {
        let mut mon = self
            .party
            .get(index)
            .cloned()
            .ok_or("Day-Care party slot is absent")?;
        let mut mail = None;
        // Unknown legacy identities remain inline; never invent a sender,
        // Easy Chat IDs or a native bank from their display strings.
        if mon.mail_id.is_some_and(|id| id != NO_MAIL)
            && mon
                .held_item
                .as_deref()
                .is_some_and(|item| firered_data::mail::index_of(item).is_some())
        {
            let mut snapshot = self
                .mail_mon_snapshot_for(&mon)
                .ok_or("Day-Care mail species is unavailable")?;
            let owner = self.native_mail_owner();
            let nickname = firered_data::hall_of_fame::encode_nickname(&mon);
            let bank = self
                .native_mail
                .as_mut()
                .ok_or("Day-Care mail bank is absent")?;
            mail = DaycareMail::take(&mut snapshot, bank, &owner, nickname)
                .map_err(|error| format!("Day-Care mail: {error:?}"))?;
            if mail.is_some() {
                mon.held_item = None;
                mon.mail_id = Some(NO_MAIL);
            }
        }
        let mut boarded = DaycareSlot::store(mon, &self.pokedex);
        boarded.mail = mail;
        self.party.remove(index);
        Ok(boarded)
    }

    pub(super) fn withdraw_daycare_mon(&mut self, slot: &DaycareSlot) -> Result<Mon, String> {
        let mut mon = slot.withdraw(&self.pokedex);
        if let Some(mut mail) = slot.mail.clone().filter(|mail| mail.message.item() != 0) {
            let item = self
                .items
                .iter()
                .nth(usize::from(mail.message.item()))
                .ok_or("Day-Care mail item is unavailable")?
                .name
                .clone();
            let mut snapshot = self
                .mail_mon_snapshot_for(&mon)
                .ok_or("Day-Care mail species is unavailable")?;
            // BoxMonToMon sets MON_DATA_MAIL to NO_MAIL before GiveMailToMon2.
            snapshot.mail_id = NO_MAIL;
            let owner = self.native_mail_owner();
            let bank = self
                .native_mail
                .as_mut()
                .ok_or("Day-Care mail bank is absent")?;
            if bank.0[..6].iter().all(|record| record.item() != 0) {
                // Impossible for a valid party with room. Keep imported bad
                // state intact and stop the caller before its fee special.
                return Err("Day-Care party mail bank has no free slot".into());
            }
            let id = mail.restore(&mut snapshot, bank, &owner);
            mon.mail_id = Some(id);
            mon.held_item = Some(item);
        }
        Ok(mon)
    }

    pub(super) fn daycare_service_failure(&mut self, error: String) -> Option<u16> {
        self.note_script_gap(&error);
        // Malformed imported state cannot continue to the script's fee or
        // success lines. Retire this counter interaction and its field locks.
        if let Some(owner) = self.selected_object_event() {
            self.clear_finished_held_owner(owner);
        }
        self.clear_finished_held_owner(ObjectSlotOwner::Player);
        self.release_script_movements();
        self.unfreeze_npcs();
        self.native_hide_field_message();
        self.dialogue = None;
        self.money_box = None;
        self.script_lock = false;
        self.script_lock_all = false;
        self.script_lock_owner = None;
        self.notice = Some("The MAIL couldn't be transferred.".into());
        None // special dispatch stops before subsequent party/fee writes.
    }
}
