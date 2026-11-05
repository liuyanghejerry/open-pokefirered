//! FieldUseFunc_PokeFlute and its message/fanfare callbacks. Bag and SELECT
//! share the same task; their existing windows and return callbacks stay owners.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Phase { Played, Fanfare, Final, Done }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Message { Catchy, Played, Awakened }
impl Message {
    pub(super) fn raw(self) -> &'static [u8] {
        match self {
            Self::Catchy => include_bytes!("../../../../assets/poke_flute_native/Catchy.bin"),
            Self::Played => include_bytes!("../../../../assets/poke_flute_native/Played.bin"),
            Self::Awakened => include_bytes!("../../../../assets/poke_flute_native/Awakened.bin"),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Action { None, PlayFanfare, PrintAwakened, Finish }
#[derive(Clone, Copy, Debug)]
pub(super) struct Task { pub phase: Phase }
impl Task {
    pub(super) fn new(woke: bool) -> (Self, Message) {
        if woke { (Self { phase: Phase::Played }, Message::Played) }
        else { (Self { phase: Phase::Final }, Message::Catchy) }
    }
    pub(super) fn printing(self) -> bool { matches!(self.phase, Phase::Played | Phase::Final) }
    pub(super) fn step(&mut self, printer_active: bool, fanfare_ready: bool) -> Action {
        match self.phase {
            Phase::Played if !printer_active => { self.phase = Phase::Fanfare; Action::PlayFanfare }
            Phase::Fanfare if fanfare_ready => { self.phase = Phase::Final; Action::PrintAwakened }
            Phase::Final if !printer_active => { self.phase = Phase::Done; Action::Finish }
            _ => Action::None,
        }
    }
}

/// The only nonzero effect byte of ITEM_AWAKENING is ITEM3_SLEEP. The field
/// effect has no HP, egg or Soundproof guard (the battle flute does).
pub(super) fn awaken_status(status: u32) -> (u32, bool) { (status & !7, status & 7 != 0) }

impl FireRedGame {
    pub(super) fn start_poke_flute(&mut self, item: u16) -> (Task, Message) {
        let mut woke = false;
        for member in self.party.iter_mut().take(6)
            .take_while(|m| !m.species.is_empty() && m.species != "NONE") {
            if let Some(firered_data::StatusCondition::Sleep(turns)) = member.status {
                if awaken_status(u32::from(turns)).1 { member.status = None; woke = true; }
            }
        }
        if woke {
            let payload = firered_data::quest_log::UsedItem { item, species: 0xffff, param: 0xffff }.payload();
            self.record_quest_log_event(firered_data::quest_log::USED_ITEM_EVENT, &payload);
        }
        Task::new(woke)
    }
    pub(super) fn play_poke_flute_fanfare(&mut self) {
        self.sfx.play_polled_fanfare_context(11, self.quest_log_state() == 2);
    }
    pub(super) fn begin_poke_flute(&mut self, item: u16) {
        if self.poke_flute.is_some() { return; }
        self.freeze_field_item_objects();
        self.script_lock = true;
        let (task, message) = self.start_poke_flute(item);
        self.poke_flute = Some(task);
        self.poke_flute_field_message(message);
    }
    fn poke_flute_field_message(&mut self, message: Message) {
        self.native_item_message_load_std_frame();
        self.native_item_message_draw_and_print(message.raw().to_vec(), 2).expect("original Poke Flute text");
        self.native_item_message_copy_window().expect("Poke Flute COPYWIN_FULL");
    }
    pub(super) fn tick_poke_flute(&mut self) {
        let Some(mut task) = self.poke_flute.take() else { return; };
        let active = task.printing() && self.native_item_message_run_printer(0).expect("Poke Flute printer");
        let ready = task.phase == Phase::Fanfare && self.sfx.wait_polled_fanfare();
        match task.step(active, ready) {
            Action::PlayFanfare => self.play_poke_flute_fanfare(),
            Action::PrintAwakened => self.poke_flute_field_message(Message::Awakened),
            Action::Finish => {
                self.native_item_message_clear_window();
                self.clear_finished_held_owner(ObjectSlotOwner::Player);
                self.unfreeze_npcs(); self.script_lock = false;
                return;
            }
            Action::None => {},
        }
        self.poke_flute = Some(task);
    }
}

#[cfg(test)]
mod tests;
