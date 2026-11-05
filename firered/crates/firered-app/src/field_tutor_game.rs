//! Field move tutors: original Party tasks, native text, Summary and field return.
//! The Party resource leaves are shared with the item parent. This host owns
//! its task and priority-one printer; neither the legacy tutor writer nor the
//! generic pending-learns writer participates in the transaction.
use super::party_bag_resources::{Adapter, Resources};
use super::*;
use super::field_party_return::{FieldReturn, reset_field_palette_projection};
use crate::fade::{FadeColor, PaletteFade, WeatherFadeIn};
use crate::mail_message::{MailMessage, Sound};
use crate::mailbox_party_input::{self, Cursor};
use crate::party_bag_parent::{
    Action, Callback, Context, Effect, Owner, Query, Screen, Services, Task,
};
use firered_data::TextWindow;
#[path="tm_learning_animation.rs"]
pub(in crate::game) mod tm_animation;

#[cfg(test)]
#[path = "field_tutor_observation.rs"]
mod observation;

#[cfg(test)]
#[path = "../../../../assets/recreation-cape-brink/tests/field_return_sprites_002.rs"]
mod field_return_sprites_001;

const CANT: &[u8] = include_bytes!("../../../assets/field_tutor_native/cant_learn.bin");
const KNOWN: &[u8] = include_bytes!("../../../assets/field_tutor_native/already_knows.bin");
const LEARNED: &[u8] = include_bytes!("../../../assets/field_tutor_native/learned_move.bin");
const REPLACE: &[u8] = include_bytes!("../../../assets/field_tutor_native/needs_replace.bin");
const WHICH: &[u8] = include_bytes!("../../../assets/field_tutor_native/which_move.bin");
const FORGOT: &[u8] = include_bytes!("../../../assets/field_tutor_native/poof_forgot.bin");
const STOP: &[u8] = include_bytes!("../../../assets/field_tutor_native/stop_learning.bin");
const NOT_LEARNED: &[u8] = include_bytes!("../../../assets/field_tutor_native/not_learned.bin");
const ABLE: &[u8] = include_bytes!("../../../assets/field_tutor_native/labels/able.bin");
const NOT_ABLE: &[u8] = include_bytes!("../../../assets/field_tutor_native/labels/not_able.bin");
const LEARNED_LABEL: &[u8] =
    include_bytes!("../../../assets/field_tutor_native/labels/learned_label.bin");
const YES_NO: &[u8] = include_bytes!("../../../assets/mailbox_native/gText_YesNo.bin");
const SELECTOR: &[u8] = include_bytes!("../../../assets/mailbox_native/gText_SelectorArrow2.bin");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Scene {
    Party,
    Summary,
    SummaryReturn,
    MachineStart,
    Machine,
    MachineReturn,
    FieldReturn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TutorTask {
    Picker,
    TryTutor,
    ReplaceYesNo,
    ReplaceInput,
    ShowSummary,
    ReturnSummary,
    ReplaceAfterText,
    StopYesNo,
    StopInput,
    FanfareAfterText,
    LearnedKey,
    CloseAfterText,
    MachineEnter,
    MachineSkipped,
}
impl TutorTask {
    fn name(self) -> &'static str {
        match self {
            Self::Picker => "Task_HandleChooseMonInput",
            Self::TryTutor => "TryTutorSelectedMon",
            Self::ReplaceYesNo => "Task_ReplaceMoveYesNo",
            Self::ReplaceInput => "Task_HandleReplaceMoveYesNoInput",
            Self::ShowSummary => "Task_ShowSummaryScreenToForgetMove",
            Self::ReturnSummary => "Task_ReturnToPartyMenuWhileLearningMove",
            Self::ReplaceAfterText => "Task_PartyMenuReplaceMove",
            Self::StopYesNo => "Task_StopLearningMoveYesNo",
            Self::StopInput => "Task_HandleStopLearningMoveYesNoInput",
            Self::FanfareAfterText => "Task_DoLearnedMoveFanfareAfterText",
            Self::LearnedKey => "Task_LearnNextMoveOrClosePartyMenu",
            Self::CloseAfterText => "Task_ClosePartyMenuAfterText",
            Self::MachineEnter => "Task_DoUseItemAnim",
            Self::MachineSkipped => "Task_SetSacredAshCB",
        }
    }
}

struct TutorState {
    tutor: u8,
    tm_item: Option<u16>,
    move_name: String,
    task: TutorTask,
    slot: u8,
    cursor: Cursor,
    replace_slot: Option<u8>,
    printer: Option<MailMessage>,
    yesno_cursor: u8,
    yesno_queued: Option<Option<TextWindow>>,
    yesno_visible: Option<TextWindow>,
    descriptions: [Option<&'static [u8]>; 6],
    close_for_summary: bool,
    close_for_machine: bool,
    handoff: Option<u16>,
    result: u16,
    fanfare_active: bool,
    error: Option<String>,
    #[cfg(test)]
    task_observation: Option<serde_json::Value>,
}
impl TutorState {
    fn compatible(&self, game: &FireRedGame, mon: &Mon) -> bool {
        if let Some(item) = self.tm_item {
            let Some(item) = game.items.iter().nth(usize::from(item)) else {return false;};
            crate::bag_use::machine_no(&item.name).is_some_and(|number|
                game.pokedex.growth().can_learn_machine(mon.species_data(), number))
        } else {
            firered_data::tutor_learnsets::TutorDb::load().can_learn(mon.species_data(), self.tutor)
        }
    }
    fn record_tm_use(&self, game: &mut FireRedGame, old_move: u16) {
        let Some(item)=self.tm_item else {return;};
        let Some(mon)=game.party.get(usize::from(self.slot)) else {return;};
        let species=game.pokedex.native_species_id(mon.species_data()).unwrap_or(0);
        let payload=firered_data::quest_log::UsedItem {item,species,param:old_move}.payload();
        game.record_quest_log_event(firered_data::quest_log::USED_ITEM_EVENT,&payload);
    }
    fn printer_active(&self) -> bool {
        self.printer.as_ref().is_some_and(MailMessage::active)
    }
    fn named_message(
        &mut self,
        game: &mut FireRedGame,
        res: &mut Resources,
        template: &[u8],
        move_name: &str,
    ) {
        let nickname = game
            .party
            .get(usize::from(self.slot))
            .map(|m| m.display_name())
            .unwrap_or("")
            .to_string();
        let label = crate::battle::move_label(move_name);
        game.script_strings[0] = nickname.clone();
        game.script_strings[1] = label.to_string();
        let raw = expand(template, &encode(&nickname), &encode(&label));
        game.native_enable_text_speedup(); // PartyMenuPrintText
        match MailMessage::party(raw, game.text_speed) {
            Ok(mut next) => {
                if let Some(previous) = &self.printer {
                    if let Err(e) = next.reuse_window(previous) {
                        self.error = Some(format!("Tutor party window reuse: {e:?}"));
                        return;
                    }
                }
                self.printer = Some(next);
                res.std_message_visible = false;
                if let Some(menu) = &mut game.menu {
                    menu.message.clear();
                    menu.party_pick = None;
                }
            }
            Err(e) => self.error = Some(format!("Tutor party printer: {e:?}")),
        }
    }
    fn finish_tm_transaction(&self, game: &mut FireRedGame) {
        if let Some(item)=self.tm_item {
            game.adjust_friendship(usize::from(self.slot),FriendshipEvent::LearnTmHm);
            if item<339 {
                if let Some(name)=game.items.iter().nth(usize::from(item)).map(|i|i.name.clone()) {
                    game.bag.take(&name);
                }
            }
        }
    }
    fn learned(&mut self, game: &mut FireRedGame, res: &mut Resources) {
        self.finish_tm_transaction(game);
        let name = self.move_name.clone();
        self.named_message(game, res, LEARNED, &name);
        self.task = TutorTask::FanfareAfterText;
    }
    fn stop_prompt(&mut self, game: &mut FireRedGame, res: &mut Resources) {
        let name = self.move_name.clone();
        self.named_message(game, res, STOP, &name);
        self.task = TutorTask::StopYesNo;
    }
    fn needs_replace(&mut self, game: &mut FireRedGame, res: &mut Resources) {
        let name = self.move_name.clone();
        self.named_message(game, res, REPLACE, &name);
        self.task = TutorTask::ReplaceYesNo;
    }
    fn yesno(&mut self) {
        let mut window = TextWindow::new(48, 32, 1);
        let drawn = crate::mailbox_render::paint(&mut window, YES_NO, 8, 2, 1, 0).and_then(|_| {
            crate::mailbox_render::paint(&mut window, SELECTOR, 0, 2 + self.yesno_cursor * 14, 1, 0)
        });
        match drawn {
            Ok(_) => self.yesno_queued = Some(Some(window)),
            Err(e) => self.error = Some(format!("Tutor YES/NO: {e:?}")),
        }
    }
    fn yesno_input(&mut self, game: &mut FireRedGame, input: &InputState) -> Option<bool> {
        // Menu_ProcessInputNoWrapClearOnChoose: A precedes B, then UP/DOWN.
        let new = input.pressed_mask();
        if new & 1 != 0 || new & 2 != 0 {
            game.sfx.play(firered_data::sfx::SE_SELECT);
            self.yesno_queued = Some(None);
            return Some(new & 1 != 0 && self.yesno_cursor == 0);
        }
        let next = if new & 0x40 != 0 {
            0
        } else if new & 0x80 != 0 {
            1
        } else {
            self.yesno_cursor
        };
        if next != self.yesno_cursor {
            game.sfx.play(firered_data::sfx::SE_SELECT);
            self.yesno_cursor = next;
            self.yesno();
        }
        None
    }
    fn try_tutor(&mut self, game: &mut FireRedGame, res: &mut Resources) {
        let Some(mon) = game.party.get(usize::from(self.slot)) else {
            self.error = Some(format!(
                "Tutor selected absent physical party slot {}",
                self.slot
            ));
            return;
        };
        let known = mon
            .moves
            .iter()
            .take(4)
            .any(|(name, _)| *name == self.move_name);
        let compatible = self.compatible(game,mon);
        // Normal selection has already rejected Eggs, exactly like
        // IsSelectedMonNotEgg. Cape's original script supplies its non-Egg lead.
        if !compatible {
            let name = self.move_name.clone();
            self.named_message(game, res, CANT, &name);
            self.task = TutorTask::CloseAfterText;
        } else if known {
            let name = self.move_name.clone();
            self.named_message(game, res, KNOWN, &name);
            self.task = TutorTask::CloseAfterText;
        } else if let Some(slot) = (0..4).find(|&i| {
            mon.moves
                .get(i)
                .is_none_or(|(name, _)| name.is_empty() || name == "NONE")
        }) {
            let pp = game.pokedex.move_(&self.move_name).map_or(0, |m| m.pp);
            let mon = &mut game.party[usize::from(self.slot)];
            while mon.moves.len() <= slot {
                mon.moves.push(("NONE".into(), 0));
            }
            mon.moves[slot] = (self.move_name.clone(), pp);
            self.record_tm_use(game,0xffff);
            // GiveMoveToBoxMon writes MOVE/PP only. A stale free-slot PP bonus,
            // known_moves and every other metadata field remain untouched.
            if self.tm_item.is_some() {
                self.replace_slot=None;self.close_for_machine=true;self.task=TutorTask::MachineEnter;
            } else {self.learned(game,res);}
        } else {
            self.needs_replace(game, res);
        }
    }
    fn task(&mut self, game: &mut FireRedGame, res: &mut Resources, input: &InputState) -> Action {
        if self.error.is_some() {
            return Action::None;
        }
        self.fanfare_active = game.sfx.fanfare_task_active();
        match self.task {
            TutorTask::Picker => {
                let count = game.party.len().min(6) as u8;
                let egg = game
                    .party
                    .get(usize::from(self.cursor.slot))
                    .is_some_and(|m| m.is_egg);
                let repeated = super::repeated_keys();
                match self.cursor.step(
                    count,
                    input.pressed_mask(),
                    repeated,
                    mailbox_party_input::lr_from_repeat(game.button_mode, repeated),
                    egg,
                ) {
                    Ok(outcome) => {
                        if let Some(sound) = outcome.sound {
                            game.sfx.play(sound);
                        }
                        self.slot = self.cursor.slot;
                        res.context.party.slot = self.slot;
                        if let Some(menu) = &mut game.menu {
                            menu.party_cursor = usize::from(self.slot);
                            menu.party_pick = if self.tm_item.is_none() {
                                Some(crate::battle::PartyPick::ScriptTutor(self.tutor))
                            } else {None};
                        }
                        match outcome.action {
                            mailbox_party_input::Action::Choose(_) => {
                                self.task = TutorTask::TryTutor;
                                self.try_tutor(game, res); // native direct call in HandleChooseMonSelection
                            }
                            mailbox_party_input::Action::Cancel => return Action::CloseParty,
                            _ => {}
                        }
                    }
                    Err(e) => self.error = Some(format!("Tutor Party cursor: {e:?}")),
                }
            }
            TutorTask::TryTutor => self.try_tutor(game, res),
            TutorTask::ReplaceYesNo | TutorTask::StopYesNo if !self.printer_active() => {
                self.yesno_cursor = 0;
                self.yesno();
                self.task = if self.task == TutorTask::ReplaceYesNo {
                    TutorTask::ReplaceInput
                } else {
                    TutorTask::StopInput
                };
            }
            TutorTask::ReplaceInput => {
                if let Some(yes) = self.yesno_input(game, input) {
                    if yes {
                        let name = self.move_name.clone();
                        self.named_message(game, res, WHICH, &name);
                        self.task = TutorTask::ShowSummary;
                    } else {
                        self.stop_prompt(game, res);
                    }
                }
            }
            TutorTask::ShowSummary if !self.printer_active() => {
                self.close_for_summary = true;
                return Action::CloseParty;
            }
            TutorTask::ReturnSummary => {
                if let Some(slot) = self.replace_slot.filter(|slot| *slot < 4) {
                    let old = game
                        .party
                        .get(usize::from(self.slot))
                        .and_then(|m| m.moves.get(usize::from(slot)))
                        .map(|m| m.0.clone())
                        .unwrap_or_else(|| "NONE".into());
                    self.named_message(game, res, FORGOT, &old);
                    self.task = TutorTask::ReplaceAfterText;
                } else {
                    self.stop_prompt(game, res);
                }
            }
            TutorTask::ReplaceAfterText if !self.printer_active() => {
                let slot = usize::from(self.replace_slot.expect("native Summary replacement slot"));
                let pp = game.pokedex.move_(&self.move_name).map_or(0, |m| m.pp);
                let old_move=game.party.get(usize::from(self.slot)).and_then(|m|m.moves.get(slot))
                    .and_then(|m|game.pokedex.all_moves().position(|entry|entry.name==m.0)).unwrap_or(0) as u16;
                self.record_tm_use(game,old_move);
                if let Some(mon) = game.party.get_mut(usize::from(self.slot)) {
                    if slot >= mon.moves.len() || slot >= 4 {
                        self.error = Some("Tutor Summary returned a nonphysical move slot".into());
                    } else {
                        mon.pp_ups[slot] = 0;
                        mon.moves[slot] = (self.move_name.clone(), pp);
                        self.learned(game, res);
                    }
                }
            }
            TutorTask::StopInput => {
                if let Some(stop) = self.yesno_input(game, input) {
                    if stop {
                        let name = self.move_name.clone();
                        self.named_message(game, res, NOT_LEARNED, &name);
                        self.result = 0;
                        if self.tm_item.is_none() {game.vars.set("VAR_RESULT", 0);}
                        self.task = TutorTask::CloseAfterText;
                    } else {
                        self.needs_replace(game, res);
                    }
                }
            }
            TutorTask::FanfareAfterText if !self.printer_active() => {
                game.sfx.fanfare(firered_data::sfx::MUS_LEVEL_UP);
                self.fanfare_active = true;
                self.task = TutorTask::LearnedKey;
            }
            TutorTask::LearnedKey
                if !game.sfx.fanfare_task_active()
                    && (input.is_just_pressed(GbButton::A)
                        || input.is_just_pressed(GbButton::B)) =>
            {
                self.result = 1;
                if self.tm_item.is_none() {game.vars.set("VAR_RESULT", 1);}
                return Action::CloseParty;
            }
            TutorTask::MachineSkipped if !res.fade_active() => {
                if let Some(slot)=self.replace_slot {
                    let old=self.replace_machine_slot(game,slot);self.record_tm_use(game,old);
                }
                self.learned(game,res);
            }
            TutorTask::CloseAfterText if !self.printer_active() => return Action::CloseParty,
            _ => {}
        }
        if self.close_for_machine {Action::CloseParty} else {Action::None}
    }
    fn replace_machine_slot(&self, game:&mut FireRedGame, slot:u8)->u16 {
        let slot=usize::from(slot);
        let old=game.party.get(usize::from(self.slot)).and_then(|m|m.moves.get(slot))
            .and_then(|m|game.pokedex.all_moves().position(|entry|entry.name==m.0)).unwrap_or(0)as u16;
        let pp=game.pokedex.move_(&self.move_name).map_or(0,|m|m.pp);
        let mon=&mut game.party[usize::from(self.slot)];
        mon.pp_ups[slot]=0;mon.moves[slot]=(self.move_name.clone(),pp);old
    }
    fn printer_task(&mut self, game: &mut FireRedGame, input: &InputState) {
        let Some(printer) = &mut self.printer else {
            return;
        };
        if !printer.active() {
            return;
        }
        match printer.run(input, game.sfx.se_playing_after(0)) {
            Ok(true) => {
                if let Err(e) = printer.finish_party_helper(true) {
                    self.error = Some(format!("Tutor helper EOS: {e:?}"));
                }
            }
            Ok(false) => {}
            Err(e) => self.error = Some(format!("Tutor printer task: {e:?}")),
        }
        for sound in printer.take_sounds() {
            match sound {
                Sound::Se(id) => {
                    game.sfx.play(id);
                }
                Sound::Bgm(id) => {
                    game.sfx.bgm(id);
                }
                Sound::PauseMusic => {
                    game.sfx.pause_bgm();
                }
                Sound::ResumeMusic => {
                    game.sfx.resume_bgm();
                }
            }
        }
    }
}

struct TutorServices<'a> {
    game: &'a mut FireRedGame,
    resources: &'a mut Resources,
    state: &'a mut TutorState,
    input: &'a InputState,
}
impl Services for TutorServices<'_> {
    fn query(&mut self, query: Query) -> i32 {
        Adapter {
            game: self.game,
            res: self.resources,
            input: self.input,
        }
        .query(query)
    }
    fn effect(&mut self, effect: Effect) {
        match effect {
            Effect::ResetPaletteFade => reset_field_palette_projection(self.game),
            Effect::RenderPartyBox(slot) if self.resources.context.party.action == 12
                || (self.resources.context.party.action == 1 && self.state.tm_item.is_some()) => {
                if let Some(mon) = self.game.party.get(usize::from(slot)) {
                    // This write precedes the >=TUTOR_MOVE_COUNT early return.
                    if self.state.tm_item.is_none() {self.game.vars.set("VAR_RESULT", 0);}
                    self.state.result = 0;
                    self.state.descriptions[usize::from(slot)] = if self.state.tm_item.is_none() && self.state.tutor >= 15 {
                        None
                    } else if mon.is_egg
                        || !self.state.compatible(self.game,mon)
                    {
                        Some(NOT_ABLE)
                    } else if mon
                        .moves
                        .iter()
                        .take(4)
                        .any(|m| m.0 == self.state.move_name)
                    {
                        Some(LEARNED_LABEL)
                    } else {
                        Some(ABLE)
                    };
                    if self.state.descriptions[usize::from(slot)].is_some() {
                        self.resources.queue_party_description_box(slot);
                        return;
                    }
                }
            }
            Effect::AnimateSprites => self.state.printer_task(self.game, self.input),
            Effect::ProcessSpriteCopyRequests => {
                if let Some(printer) = &mut self.state.printer {
                    printer.vblank();
                }
                if let Some(next) = self.state.yesno_queued.take() {
                    self.state.yesno_visible = next;
                }
            }
            Effect::CallHost(target) => self.state.handoff = Some(target),
            _ => {}
        }
        Adapter {
            game: self.game,
            res: self.resources,
            input: self.input,
        }
        .effect(effect);
        if effect == Effect::DisplayPartyMessage(4) {
            if let Some(menu) = &mut self.game.menu {
                menu.message = "Teach which POKéMON?".into();
            }
        }
    }
    fn run_ready_task(&mut self, task: Task) -> Action {
        if task == Task::ChooseMon {
            #[cfg(test)]
            let before =
                observation::task_before(self.game, self.state, self.resources, self.input);
            let action = self.state.task(self.game, self.resources, self.input);
            #[cfg(test)]
            {
                self.state.task_observation = Some(observation::task_after(
                    self.game, self.state, before, &action,
                ));
            }
            action
        } else {
            Action::None
        }
    }
    fn should_yield_init(&mut self) -> bool {
        Adapter {
            game: self.game,
            res: self.resources,
            input: self.input,
        }
        .should_yield_init()
    }
}

pub(super) struct FieldTutorHost {
    owner: Owner,
    resources: Resources,
    state: TutorState,
    scene: Scene,
    returning: Option<FieldReturn>,
    machine: Option<tm_animation::Animation>,
    machine_outcome: Option<bool>,
    callbacks: u64,
    vblanks: u64,
    #[cfg(test)]
    summary_return_event: Option<u8>,
}
impl FieldTutorHost {
    fn initialize_party(&mut self, game: &mut FireRedGame, returning: bool) {
        let slot = self.state.slot;
        self.resources.context = self.owner.context;
        let input = InputState::new();
        let mut services = TutorServices {
            game,
            resources: &mut self.resources,
            state: &mut self.state,
            input: &input,
        };
        self.owner.init_party(
            0,
            Some(0),
            if returning { 0 } else if services.state.tm_item.is_some() {1} else { 12 },
            returning || services.state.tm_item.is_some(),
            if returning || (services.state.tm_item.is_none() && services.state.tutor >= 15) {
                127
            } else {
                4
            },
            Task::ChooseMon,
            Callback::Host(0),
            &mut services,
        );
        // ChooseMonForMoveTutor assigns 8007 AFTER InitPartyMenu resets cursor.
        self.owner.context.party.slot = slot;
        self.state.cursor.slot = slot;
        self.resources.context = self.owner.context;
    }
    fn summary(&mut self, game: &mut FireRedGame, input: &InputState) {
        let Some(mut menu) = game.menu.take() else {
            self.state.error = Some("Tutor Summary lost its retained StartMenu".into());
            return;
        };
        let refs: Vec<_> = game.party.iter().collect();
        let held: Vec<_> = game.party.iter().map(|m| m.held_item.is_some()).collect();
        let got_dex = game.has_flag("FLAG_SYS_POKEDEX_GET");
        let previous_answer = menu.summary_selection_latched_answer();
        let _ = menu.update(
            input,
            &game.bag,
            &game.items,
            &game.dex_seen,
            &game.dex_caught,
            got_dex,
            game.party.len(),
            &held,
            &refs,
            game.registered_item.as_deref(),
            game.got_bike,
            &mut game.sfx,
        );
        if let Some(answer) = menu
            .summary_selection_latched_answer()
            .filter(|answer| Some(*answer) != previous_answer)
        {
            // Task_InputHandler_SelectOrForgetMove writes this on accepted
            // A/B, while the original Summary is still visible and unfaded.
            game.vars.set("VAR_0x8005", answer as u16);
        }
        let request = menu.request.take();
        game.menu = Some(menu);
        match request {
            Some(crate::battle::MenuAction::LearnMove(mon, slot))
                if mon == usize::from(self.state.slot) =>
            {
                self.state.replace_slot = Some(slot as u8);
                #[cfg(test)]
                {
                    self.summary_return_event = Some(slot as u8);
                }
                self.scene = Scene::SummaryReturn;
            }
            Some(crate::battle::MenuAction::SkipLearn(mon))
                if mon == usize::from(self.state.slot) =>
            {
                self.state.replace_slot = None;
                #[cfg(test)]
                {
                    self.summary_return_event = Some(4);
                }
                self.scene = Scene::SummaryReturn;
            }
            Some(other) => {
                self.state.error = Some(format!("Unexpected Tutor Summary answer: {other:?}"))
            }
            None => {}
        }
    }
    fn begin_field_return(&mut self, game: &mut FireRedGame) {
        // CB2_ReturnToFieldContinueScriptPlayMapMusic -> CB2_ReturnToField:
        // clear scene callbacks now; ReturnToFieldLocal begins NEXT callback.
        self.owner.vblank = None;
        self.scene = Scene::FieldReturn;
        self.state.printer = None;
        self.state.yesno_queued = None;
        self.state.yesno_visible = None;
        game.menu = None;
        self.returning = Some(FieldReturn {
            state: 0,
            fade: None,
            weather: None,
            weather_main_ready: false,
            weather_fading_in: false,
            weather_coefficient: 16,
            visible: (16, 16),
        });
    }
    fn field_return(&mut self, game: &mut FireRedGame) -> bool {
        self.returning.as_mut().expect("Tutor field-return owner").step(game)
    }
    pub(super) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"scene":format!("{:?}",self.scene),"task":self.state.task.name(),
            "tutor":self.state.tutor,"tm_item":self.state.tm_item,"move":self.state.move_name,"party_slot":self.state.slot,
            "replace_slot":self.state.replace_slot,"result":self.state.result,
            "ready":self.scene==Scene::Party && !self.resources.fade_active() && self.state.error.is_none()
                && match self.state.task {
                    TutorTask::Picker=>self.resources.ready(&self.owner),
                    TutorTask::ReplaceInput|TutorTask::StopInput=>self.state.yesno_visible.is_some() && self.state.yesno_queued.is_none(),
                    TutorTask::LearnedKey=>!self.state.fanfare_active,
                    _=>false,
                },
            "printer":self.state.printer.as_ref().map(MailMessage::debug_snapshot),
            "yes_no":{"cursor":self.state.yesno_cursor,"visible":self.state.yesno_visible.is_some(),"pending":self.state.yesno_queued.is_some()},
            "fanfare_active":self.state.fanfare_active,"callbacks":self.callbacks,"vblanks":self.vblanks,
            "owner":{"callback":format!("{:?}",self.owner.callback),"task":format!("{:?}",self.owner.task),"main_state":self.owner.main_state,"sub_state":self.owner.sub_state},
            "resources":self.resources.debug(),"error":self.state.error,
            "machine":self.machine.as_ref().map(tm_animation::Animation::debug),
            "return":self.returning.as_ref().map(|r|serde_json::json!({"state":r.state,"visible":[r.visible.0,r.visible.1],
                "fade_active":r.fade.as_ref().is_some_and(PaletteFade::active),"weather_active":r.weather.as_ref().is_some_and(WeatherFadeIn::active),
                "weather_task":if r.weather_main_ready {"Task_WeatherMain"} else {"Task_WeatherInit"},
                "weather_fading_in":r.weather_fading_in}))})
    }
}

impl FireRedGame {
    pub(super) fn begin_native_field_tutor(&mut self, tutor: u8) {
        self.begin_native_learning(tutor,None);
    }
    pub(super) fn begin_native_tm_learning(&mut self, item: u16) {
        self.begin_native_learning(0,Some(item));
    }
    fn begin_native_learning(&mut self, tutor: u8, tm_item: Option<u16>) {
        if self.native_field_tutor.is_some() {
            return;
        }
        let name = if let Some(item)=tm_item {
            self.items.iter().nth(usize::from(item)).and_then(|i|i.teach.clone())
        } else {firered_data::tutor_learnsets::TutorDb::load()
            .move_for(tutor)
            .map(str::to_string)};
        let slot = if tm_item.is_some() {
            self.menu.as_ref().map_or(0,|menu|menu.party_cursor.min(self.party.len().saturating_sub(1)) as u8)
        } else if tutor >= 15 {
            self.vars.get("VAR_0x8007") as u8
        } else {
            0
        };
        let result = self.vars.get("VAR_RESULT");
        if tm_item.is_none() {
            self.script_overlay = Some(ScriptOverlay::PartyPick);
            self.dialogue = None;
            self.multichoice = None;
        }
        if self.menu.is_none() {
            self.menu = Some(self.new_start_menu());
        }
        let mut context = Context::default();
        context.party.slot = slot;
        context.party.action = if tm_item.is_some() {1} else {12};
        let mut host = Box::new(FieldTutorHost {
            owner: Owner::new(context, Callback::Host(0)),
            resources: Resources::new(Screen::Party, context),
            scene: Scene::Party,
            returning: None,
            machine: None,
            machine_outcome: None,
            callbacks: 0,
            vblanks: 0,
            #[cfg(test)]
            summary_return_event: None,
            state: TutorState {
                tutor,
                tm_item,
                move_name: name.clone().unwrap_or_default(),
                task: if tutor >= 15 {
                    TutorTask::TryTutor
                } else {
                    TutorTask::Picker
                },
                slot,
                cursor: Cursor::new(),
                replace_slot: None,
                printer: None,
                yesno_cursor: 0,
                yesno_queued: None,
                yesno_visible: None,
                descriptions: [None; 6],
                close_for_summary: false,
                close_for_machine: false,
                handoff: None,
                result,
                fanfare_active: false,
                #[cfg(test)]
                task_observation: None,
                error: name
                    .is_none()
                    .then(|| format!("Unknown original tutor ID {tutor}")),
            },
        });
        host.initialize_party(self, false);
        self.native_field_tutor = Some(host);
    }
    pub(super) fn tick_native_field_tutor(&mut self, input: &InputState) {
        let Some(mut host) = self.native_field_tutor.take() else {
            return;
        };
        host.callbacks += 1;
        host.state.fanfare_active = self.sfx.fanfare_task_active();
        #[cfg(test)]
        let observation_before = observation::callback_before(self, &mut host, input);
        let mut retired = false;
        match host.scene {
            Scene::Party => {
                host.resources.context = host.owner.context;
                let mut services = TutorServices {
                    game: self,
                    resources: &mut host.resources,
                    state: &mut host.state,
                    input,
                };
                host.owner.main_callback(&mut services);
                host.owner.context.party.slot = host.state.slot;
                if host.state.close_for_summary {
                    host.owner.exit_override = Some(Callback::Host(1));
                } else if host.state.close_for_machine {
                    host.owner.exit_override=Some(Callback::Host(2));
                }
                if let Some(target) = host.state.handoff.take() {
                    if target == 1 {
                        host.state.printer = None;
                        host.state.yesno_visible = None;
                        host.state.yesno_queued = None;
                        // FreePartyPointers already ran. Preserve Some(menu)
                        // for the real Summary loader and its Destroy/request.
                        self.open_select_move_summary(
                            usize::from(host.state.slot),
                            host.state.move_name.clone(),
                        );
                        host.owner.vblank = None;
                        host.scene = Scene::Summary;
                    } else if target==2 {
                        host.state.printer=None;host.state.yesno_visible=None;host.state.yesno_queued=None;
                        host.owner.vblank=None;host.scene=Scene::MachineStart;
                    } else if host.state.tm_item.is_some() {
                        self.resume_native_field_tm();
                        retired=true;
                    } else {
                        host.begin_field_return(self);
                    }
                }
            }
            Scene::Summary => host.summary(self, input),
            Scene::SummaryReturn if host.state.tm_item.is_some() && host.state.replace_slot.is_some() => {
                host.scene=Scene::MachineStart;
            }
            Scene::MachineStart => {
                let old=host.state.replace_slot.and_then(|slot|self.party.get(usize::from(host.state.slot))
                    .and_then(|m|m.moves.get(usize::from(slot))).map(|m|m.0.clone()));
                host.machine=Some(tm_animation::Animation::new(self,host.state.slot,
                    host.state.tm_item.expect("TM animation item"),&host.state.move_name,old.as_deref()));
                host.state.close_for_machine=false;host.state.close_for_summary=false;host.scene=Scene::Machine;
            }
            Scene::Machine => {
                if let Some(done)=host.machine.as_mut().expect("TM animation owner").tick(self,input) {
                    host.machine_outcome=Some(done);host.scene=Scene::MachineReturn;
                }
            }
            Scene::MachineReturn => {
                host.machine=None;
                if host.machine_outcome.take().expect("PSA callback result") {
                    if let Some(slot)=host.state.replace_slot {
                        let old=host.state.replace_machine_slot(self,slot);
                        self.adjust_friendship(usize::from(host.state.slot),FriendshipEvent::LearnTmHm);
                        host.state.record_tm_use(self,old);
                        if let Some(item)=host.state.tm_item.filter(|id|*id<339) {
                            if let Some(name)=self.items.iter().nth(usize::from(item)).map(|i|i.name.clone()){self.bag.take(&name);}
                        }
                    } else {host.state.finish_tm_transaction(self);}
                    host.state.result=1;self.resume_native_field_tm();retired=true;
                } else {
                    host.state.task=TutorTask::MachineSkipped;host.state.descriptions=[None;6];
                    host.initialize_party(self,true);host.scene=Scene::Party;
                }
            }
            Scene::SummaryReturn => {
                host.state.task = TutorTask::ReturnSummary;
                host.state.close_for_summary = false;
                host.state.descriptions = [None; 6];
                host.initialize_party(self, true);
                host.scene = Scene::Party;
            }
            Scene::FieldReturn => {
                retired = host.field_return(self);
            }
        }
        #[cfg(test)]
        {
            let row = observation::callback_after(self, &host, observation_before, retired);
            self.field_tutor_task_trace.push(row);
        }
        if retired {
            return;
        }
        self.native_field_tutor = Some(host);
    }
    pub(super) fn native_field_tutor_vblank(&mut self) {
        let Some(mut host) = self.native_field_tutor.take() else {
            return;
        };
        host.vblanks += 1;
        if host.scene == Scene::Party {
            let input = InputState::new();
            let mut services = TutorServices {
                game: self,
                resources: &mut host.resources,
                state: &mut host.state,
                input: &input,
            };
            host.owner.vblank_callback(&mut services);
        } else if matches!(host.scene,Scene::Machine|Scene::MachineReturn) {
            if let Some(machine)=&mut host.machine {machine.vblank();}
        } else if let Some(returning) = &mut host.returning {
            if returning.state >= 5 {
                self.publish_return_field_tileset_copies();
                let weather = returning.weather_coefficient;
                returning.visible = returning.fade.as_ref().map_or((weather, weather), |f| {
                    (f.bg_coeff().max(weather), f.obj_coeff().max(weather))
                });
            }
        }
        // VBlankIntr's global DMA manager follows the scene callback.
        host.resources.vblank_dma();
        self.native_field_tutor = Some(host);
    }
    pub(super) fn draw_native_field_tutor(&mut self, fb: &mut FrameBuffer) -> bool {
        let Some(host) = self.native_field_tutor.take() else {
            return false;
        };
        if matches!(host.scene,Scene::Machine|Scene::MachineReturn) {
            if let Some(machine)=&host.machine{machine.draw(self,fb);}
        } else if host.scene==Scene::MachineStart {fb.clear(Rgba::BLACK);
        } else if host.scene == Scene::Party {
            if !host.resources.initialized {
                fb.clear(Rgba::BLACK);
            } else if let Some(menu) = &self.menu {
                let fallback = PaletteFade::begin(0, 16, 16, FadeColor::Black, false);
                let fade = host.resources.visible_fade.as_ref().unwrap_or(&fallback);
                let refs: Vec<_> = self.party.iter().collect();
                let screen = crate::party_menu::PartyScreen {
                    party: &refs,
                    slot_id: (usize::from(host.state.slot) < refs.len())
                        .then_some(usize::from(host.state.slot)),
                    on_field: &[],
                    age: menu.party_age,
                    message: &menu.message,
                    action_menu: None,
                    move_window: None,
                    field_move_desc: None,
                };
                crate::party_menu::draw_palette_faded_with_descriptions(
                    fb,
                    firered_data::party_menu::Layout::Single,
                    &screen,
                    fade,
                    host.resources.std_message_visible,
                    &host.state.descriptions,
                );
                let mut layer = FrameBuffer::new(
                    dotzuki_engine::render_config::RenderConfig::new(240, 160),
                    Rgba::new(0, 0, 0, 0),
                );
                crate::battle::set_user_frame_type(self.frame_type);
                if let Some(window) = host.state.printer.as_ref().and_then(MailMessage::visible) {
                    super::party_mail_game::draw_window(&mut layer, window, 8, 120);
                }
                if let Some(window) = &host.state.yesno_visible {
                    super::party_mail_game::draw_window(&mut layer, window, 168, 72);
                }
                blend_layer(fb, &layer, fade.bg_coeff());
            }
        } else {
            // Drawing is pure. Temporarily removing this host lets the normal
            // Game renderer draw its real Summary or reconstructed field once.
            self.draw(fb);
            if let Some(returning) = &host.returning {
                blend_field(fb, returning.visible);
            }
        }
        self.native_field_tutor = Some(host);
        true
    }
}

fn encode(text: &str) -> Vec<u8> {
    firered_data::quest_log::text::encode_name(text)
}
fn expand(template: &[u8], name: &[u8], move_name: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < template.len() {
        if template[i] == 0xfd && i + 1 < template.len() {
            match template[i + 1] {
                2 => out.extend(name.iter().copied().take_while(|b| *b != 0xff)),
                3 => out.extend(move_name.iter().copied().take_while(|b| *b != 0xff)),
                _ => out.extend_from_slice(&template[i..i + 2]),
            };
            i += 2;
        } else {
            out.push(template[i]);
            i += 1;
        }
    }
    out
}
pub(super) fn blend_layer(fb: &mut FrameBuffer, layer: &FrameBuffer, coefficient: u8) {
    for (to, from) in fb.data.chunks_exact_mut(4).zip(layer.data.chunks_exact(4)) {
        if from[3] != 0 {
            let color = crate::fade::blend_rgb(
                Rgba::new(from[0], from[1], from[2], from[3]),
                FadeColor::Black,
                coefficient,
            );
            to.copy_from_slice(&[color.r, color.g, color.b, color.a]);
        }
    }
}
pub(super) fn blend_field(fb: &mut FrameBuffer, coefficients: (u8, u8)) {
    // Field renderer currently supplies one composited host surface. The
    // native fade and weather gates are real, but separate GBA BG/OBJ field
    // planes and cycle-exact VRAM/scanline effects are outside this adapter.
    for pixel in fb.data.chunks_exact_mut(4) {
        let color = crate::fade::blend_rgb(
            Rgba::new(pixel[0], pixel[1], pixel[2], pixel[3]),
            FadeColor::Black,
            coefficients.0,
        );
        pixel[..3].copy_from_slice(&[color.r, color.g, color.b]);
    }
}
