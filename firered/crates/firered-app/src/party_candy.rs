//! Rare Candy's Party callbacks. Learning starts only after both stat pages.
use super::*;
use firered_data::{Mon, TextWindow};

#[path = "party_candy_windows.rs"]
mod windows;

const LEARNED: &[u8] = include_bytes!("../../../assets/field_tutor_native/learned_move.bin");
const REPLACE: &[u8] = include_bytes!("../../../assets/field_tutor_native/needs_replace.bin");
const WHICH: &[u8] = include_bytes!("../../../assets/field_tutor_native/which_move.bin");
const FORGOT: &[u8] = include_bytes!("../../../assets/field_tutor_native/poof_forgot.bin");
const STOP: &[u8] = include_bytes!("../../../assets/field_tutor_native/stop_learning.bin");
const NOT_LEARNED: &[u8] = include_bytes!("../../../assets/field_tutor_native/not_learned.bin");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CandyTask {
    Stats1, Stats2, TryFirst, TryNext,
    ReplaceWait, ReplaceInput, ShowSummary, ReturnSummary, ReplaceAfterText,
    StopWait, StopInput, Skipped, FanfareAfterText, LearnedKey, Close,
}
pub(super) struct Candy {
    task: CandyTask,
    before: [u16; 6],
    after: [u16; 6],
    moves: Vec<String>,
    next_move: usize,
    pub(super) move_name: String,
    pub(super) replace_slot: Option<u8>,
    pub(super) close_for_summary: bool,
    pub(super) evolution: Option<String>,
    page: u8,
    queued: Option<Option<TextWindow>>,
    visible: Option<TextWindow>,
    yesno_cursor: u8,
    yesno_queued: Option<Option<TextWindow>>,
    yesno_visible: Option<TextWindow>,
}
impl Candy {
    pub(super) fn new() -> Self {
        Self { task: CandyTask::Stats1, before: [0; 6], after: [0; 6], moves: Vec::new(),
            next_move: 0, move_name: String::new(), replace_slot: None,
            close_for_summary: false, evolution: None, page: 0,
            queued: None, visible: None, yesno_cursor: 0, yesno_queued: None, yesno_visible: None }
    }
    pub(super) fn return_summary(&mut self) {
        self.close_for_summary = false;
        self.task = CandyTask::ReturnSummary;
    }
    pub(super) fn clear_windows(&mut self) {
        self.queued = None; self.visible = None;
        self.yesno_queued = None; self.yesno_visible = None;
    }
    pub(super) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"task":format!("{:?}",self.task),"before":self.before,"after":self.after,
            "page":self.page,"visible":self.visible.is_some(),"pending":self.queued.is_some(),
            "moves":self.moves,"next_move":self.next_move,"move":self.move_name,"replace_slot":self.replace_slot,
            "yes_no":{"cursor":self.yesno_cursor,"visible":self.yesno_visible.is_some(),"pending":self.yesno_queued.is_some()}})
    }
    fn stats(mon: &Mon) -> [u16; 6] {
        [mon.max_hp, mon.attack, mon.defense, mon.speed, mon.sp_atk, mon.sp_def]
    }
    fn named(&self, m: &mut Medicine, game: &mut FireRedGame, res: &mut Resources, template: &[u8], value: &str) {
        let name = game.party[m.cursor.slot as usize].display_name().to_string();
        game.script_strings[0] = name.clone(); game.script_strings[1] = value.to_string();
        let args = [firered_data::quest_log::text::encode_name(&name), firered_data::quest_log::text::encode_name(value)];
        let mut raw = Vec::new(); let mut i = 0;
        while i < template.len() {
            if template[i] == 0xfd && i + 1 < template.len() && (2..=3).contains(&template[i + 1]) {
                raw.extend(args[(template[i + 1] - 2) as usize].iter().copied().take_while(|b| *b != 255)); i += 2;
            } else { raw.push(template[i]); i += 1; }
        }
        // The original strings carry their own pauses. Adding a generic
        // PAUSE_UNTIL_PRESS here would eat the key meant for the stat callback.
        m.print_raw(game, res, raw, format!("{name}: {value}"), true);
    }
    fn named_move(&self, m: &mut Medicine, game: &mut FireRedGame, res: &mut Resources, template: &[u8]) {
        self.named(m, game, res, template, &crate::battle::move_label(&self.move_name));
    }
    fn replace(&mut self, m: &mut Medicine, game: &mut FireRedGame, res: &mut Resources) {
        self.named_move(m, game, res, REPLACE); self.task = CandyTask::ReplaceWait;
    }
    fn stop(&mut self, m: &mut Medicine, game: &mut FireRedGame, res: &mut Resources) {
        self.named_move(m, game, res, STOP); self.task = CandyTask::StopWait;
    }
    fn learned(&mut self, m: &mut Medicine, game: &mut FireRedGame, res: &mut Resources) {
        self.named_move(m, game, res, LEARNED); self.task = CandyTask::FanfareAfterText;
    }
    fn next(&mut self, m: &mut Medicine, game: &mut FireRedGame, res: &mut Resources) {
        let slot = m.cursor.slot as usize;
        let Some(name) = self.moves.get(self.next_move).cloned() else {
            self.evolution = game.pokedex.growth().evolve_normal_target(&game.party[slot]);
            self.task = CandyTask::Close;
            return;
        };
        self.next_move += 1;
        self.move_name = name.clone();
        let mon = &mut game.party[slot];
        if mon.moves.iter().take(4).any(|mv| mv.0 == name) { return; }
        if let Some(i) = (0..4).find(|&i| mon.moves.get(i).is_none_or(|mv| mv.0.is_empty() || mv.0 == "NONE")) {
            while mon.moves.len() <= i { mon.moves.push(("NONE".into(), 0)); }
            mon.moves[i] = (name.clone(), game.pokedex.move_(&name).map_or(0, |mv| mv.pp));
            // GiveMoveToMon changes MOVE/PP only, preserving stale empty-slot
            // bonus bits and the port's non-native known_moves metadata.
            self.learned(m, game, res);
        } else { self.replace(m, game, res); }
    }
    fn step(&mut self, m: &mut Medicine, game: &mut FireRedGame, res: &mut Resources, input: &InputState) -> Action {
        let ab = input.pressed_mask() & 3 != 0;
        use CandyTask::*;
        match self.task {
            Stats1 if game.sfx.wait_polled_fanfare() && !m.printer_task && ab => {
                game.sfx.play(firered_data::sfx::SE_SELECT);
                if let Err(e) = self.stats_window(1) { m.error = Some(e); }
                self.task = Stats2;
            }
            Stats2 if ab => {
                game.sfx.play(firered_data::sfx::SE_SELECT);
                if let Err(e) = self.stats_window(2) { m.error = Some(e); }
                self.task = TryFirst;
            }
            TryFirst if game.sfx.wait_polled_fanfare() && ab => {
                self.queued = Some(None); self.page = 0;
                let mon = &game.party[m.cursor.slot as usize];
                self.moves = game.pokedex.growth().moves_at_exact_level(&mon.species, mon.level);
                self.task = TryNext;
                self.next(m, game, res);
            }
            TryNext => self.next(m, game, res),
            ReplaceWait | StopWait if !m.printer_task => {
                self.yesno_cursor = 0;
                if let Err(e) = self.yesno() { m.error = Some(e); }
                self.task = if self.task == ReplaceWait { ReplaceInput } else { StopInput };
            }
            ReplaceInput => {
                if let Some(yes) = self.yesno_input(game, input, &mut m.error) {
                    if yes { self.named_move(m, game, res, WHICH); self.task = ShowSummary; }
                    else { self.stop(m, game, res); }
                }
            }
            ShowSummary if !m.printer_task => {
                self.close_for_summary = true;
                return Action::CloseParty;
            }
            ReturnSummary => {
                if let Some(slot) = self.replace_slot.filter(|slot| *slot < 4) {
                    let old = crate::battle::move_label(&game.party[m.cursor.slot as usize].moves[slot as usize].0).to_string();
                    self.named(m, game, res, FORGOT, &old); self.task = ReplaceAfterText;
                } else { self.stop(m, game, res); }
            }
            ReplaceAfterText if !m.printer_task => {
                let mon = &mut game.party[m.cursor.slot as usize];
                let slot = self.replace_slot.expect("Rare Candy Summary physical move slot") as usize;
                mon.pp_ups[slot] = 0;
                mon.moves[slot] = (self.move_name.clone(), game.pokedex.move_(&self.move_name).map_or(0, |mv| mv.pp));
                self.learned(m, game, res);
            }
            StopInput => {
                if let Some(stop) = self.yesno_input(game, input, &mut m.error) {
                    if stop { self.named_move(m, game, res, NOT_LEARNED); self.task = Skipped; }
                    else { self.replace(m, game, res); }
                }
            }
            Skipped if !m.printer_task => self.next(m, game, res),
            FanfareAfterText if !m.printer_task => {
                game.sfx.fanfare(firered_data::sfx::MUS_LEVEL_UP); self.task = LearnedKey;
            }
            LearnedKey if !game.sfx.fanfare_task_active() && ab => self.next(m, game, res),
            Close if !m.printer_task => return Action::CloseParty,
            _ => {}
        }
        Action::None
    }
}
impl Medicine {
    pub(super) fn candy_apply(&mut self, game: &mut FireRedGame, res: &mut Resources) {
        let mut c = self.candy.take().unwrap();
        let slot = self.cursor.slot as usize;
        let mon = &mut game.party[slot];
        c.before = Candy::stats(mon);
        let old_hp = mon.hp;
        mon.level += 1;
        let growth = game.pokedex.growth();
        mon.exp = growth.exp_for_level(&mon.species, mon.level);
        growth.recalc_stats(mon, &game.pokedex);
        // CalculateMonStats leaves a fainted mon at zero; the Candy's REVIVE
        // branch then applies levelUpHP (one when Shedinja's max stays one).
        if old_hp == 0 { mon.hp = mon.max_hp.wrapping_sub(c.before[0]).max(1).min(mon.max_hp); }
        c.after = Candy::stats(mon);
        game.adjust_friendship(slot, super::super::super::FriendshipEvent::Vitamin);
        let species = game.pokedex.native_species_id(game.party[slot].species_data()).unwrap_or(0);
        let payload = firered_data::quest_log::UsedItem { item: self.item, species, param: 0xffff }.payload();
        game.record_quest_log_event(firered_data::quest_log::USED_ITEM_EVENT, &payload);
        game.sfx.play_polled_fanfare(0);
        game.bag.take(&self.name);
        c.named(self, game, res, include_bytes!("../../../assets/rare_candy_native/elevated.bin"), &game.party[slot].level.to_string());
        self.message = format!("{} was elevated to\nLv. {}.", game.party[slot].display_name(), game.party[slot].level);
        self.task = MedicineTask::Candy;
        self.candy = Some(c);
    }
    pub(super) fn candy_step(&mut self, game: &mut FireRedGame, res: &mut Resources, input: &InputState) -> Action {
        let mut c = self.candy.take().unwrap();
        let action = c.step(self, game, res, input);
        self.candy = Some(c);
        action
    }
}

#[cfg(test)]
#[path = "party_candy_tests.rs"]
mod tests;
