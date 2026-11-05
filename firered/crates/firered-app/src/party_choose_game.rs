//! Script-owned Party selection: single, relearner, Day-Care and battle entry.
//! They share the native loader, Summary handoff and local field reconstruction;
//! purpose owns the action rows, selected result and field return callback.
use super::field_party_return::{reset_field_palette_projection, FieldReturn};
use super::party_bag_resources::{Adapter, Resources};
use super::*;
use crate::fade::{FadeColor, PaletteFade};
use crate::mail_message::{MailMessage, Sound};
use crate::mailbox_party_input::{self, Cursor};
use crate::party_bag_parent::{
    Action, Callback, Context, Effect, Owner, Query, Screen, Services, Task,
};
use crate::party_choose_input::{self, Action as InputAction};
use firered_data::party_battle_selection::{EntryError, SelectedPartyOrder};

const CHOOSE: &str = "Choose POKéMON and confirm.";
const YES_NO: &[u8] = include_bytes!("../../../assets/mailbox_native/gText_YesNo.bin");
const SELECTOR: &[u8] = include_bytes!("../../../assets/mailbox_native/gText_SelectorArrow2.bin");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Purpose {
    Multiple,
    Daycare,
    Single,
    Relearner,
}
impl Purpose {
    fn menu_type(self) -> u8 {
        match self {
            Self::Multiple => 4,
            Self::Daycare => 6,
            Self::Single => 3,
            Self::Relearner => 7,
        }
    }
    fn message(self) -> u8 {
        match self {
            Self::Multiple | Self::Single | Self::Relearner => 0,
            Self::Daycare => 15,
        }
    }
    fn prompt(self) -> &'static str {
        match self {
            Self::Multiple => CHOOSE,
            Self::Daycare | Self::Single | Self::Relearner => "Choose a POKéMON.",
        }
    }
    fn action(self) -> u8 {
        match self {
            Self::Single | Self::Relearner => 11, // PARTY_ACTION_CHOOSE_AND_CLOSE
            Self::Daycare | Self::Multiple => 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Scene {
    FieldEntry,
    Party,
    Summary,
    SummaryReturn,
    FieldReturn,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChooseTask {
    Picker,
    Actions,
    RestoreActions,
    CancelText,
    CancelInput,
    ReturnAfterText,
    EmptySelection,
}

struct State {
    purpose: Purpose,
    cursor: Cursor,
    task: ChooseTask,
    actions: Vec<&'static str>,
    action_cursor: usize,
    printer: Option<MailMessage>,
    yesno_cursor: u8,
    yesno_queued: Option<Option<TextWindow>>,
    yesno_visible: Option<TextWindow>,
    summary_requested: bool,
    handoff: Option<u16>,
    error: Option<String>,
}
impl State {
    fn printer_active(&self) -> bool {
        self.printer.as_ref().is_some_and(MailMessage::active)
    }
    fn standard(&mut self, game: &mut FireRedGame, res: &mut Resources) {
        self.printer = None;
        self.actions.clear();
        res.std_message_visible = true;
        if let Some(menu) = &mut game.menu {
            menu.message = self.purpose.prompt().into();
        }
        self.task = ChooseTask::Picker;
    }
    fn message(&mut self, game: &mut FireRedGame, res: &mut Resources, text: &str) {
        game.native_enable_text_speedup(); // PartyMenuPrintText
        let result = firered_data::field_text_native::authored_source(text)
            .and_then(|raw| MailMessage::party(raw, game.text_speed).map_err(|e| format!("{e:?}")));
        match result {
            Ok(mut next) => {
                if let Some(previous) = &self.printer {
                    if let Err(e) = next.reuse_window(previous) {
                        self.error = Some(format!("Choose Party window reuse: {e:?}"));
                        return;
                    }
                }
                self.printer = Some(next);
                res.std_message_visible = false;
            }
            Err(e) => self.error = Some(format!("Choose Party message: {e}")),
        }
    }
    fn create_actions(&mut self, game: &mut FireRedGame) {
        let slot = usize::from(self.cursor.slot);
        let Some(mon) = game.party.get(slot) else {
            self.error = Some(format!("Choose Party absent slot {slot}"));
            return;
        };
        self.actions = if self.purpose == Purpose::Daycare {
            if mon.is_egg || mon.is_bad_egg {
                vec!["SUMMARY", "CANCEL"]
            } else {
                vec!["STORE", "SUMMARY", "CANCEL"]
            }
        } else if !SelectedPartyOrder::eligible(mon) {
            vec!["SUMMARY", "CANCEL"]
        } else if game
            .selected_party_order
            .native_indices()
            .contains(&(slot as u8 + 1))
        {
            vec!["NO ENTRY", "SUMMARY", "CANCEL"]
        } else {
            vec!["ENTER", "SUMMARY", "CANCEL"]
        };
        self.action_cursor = 0;
        self.task = ChooseTask::Actions;
        if let Some(menu) = &mut game.menu {
            menu.message = "Do what with this POKéMON?".into();
        }
    }
    fn yesno(&mut self) {
        let mut window = TextWindow::new(48, 32, 1);
        let result = crate::mailbox_render::paint(&mut window, YES_NO, 8, 2, 1, 0).and_then(|_| {
            crate::mailbox_render::paint(&mut window, SELECTOR, 0, 2 + self.yesno_cursor * 14, 1, 0)
        });
        match result {
            Ok(_) => self.yesno_queued = Some(Some(window)),
            Err(e) => self.error = Some(format!("Choose Party YES/NO: {e:?}")),
        }
    }
    fn task(&mut self, game: &mut FireRedGame, res: &mut Resources, input: &InputState) -> Action {
        if self.error.is_some() {
            return Action::None;
        }
        let new = input.pressed_mask();
        match self.task {
            ChooseTask::Picker if self.purpose != Purpose::Multiple => {
                if res.fade_active() {
                    return Action::None;
                }
                let repeated = super::repeated_keys();
                match self.cursor.step(
                    game.party.len() as u8,
                    new,
                    repeated,
                    mailbox_party_input::lr_from_repeat(game.button_mode, repeated),
                    false,
                ) {
                    Err(error) => self.error = Some(format!("Script Party input: {error:?}")),
                    Ok(outcome) => {
                        if let Some(sound) = outcome.sound {
                            game.sfx.play(sound);
                        }
                        match outcome.action {
                            mailbox_party_input::Action::Choose(slot) => {
                                if self.purpose == Purpose::Daycare {
                                    self.create_actions(game);
                                } else {
                                    // CHOOSE_AND_CLOSE permits eggs; the caller's
                                    // field script decides whether it can use one.
                                    game.vars.set("VAR_0x8004", u16::from(slot));
                                    if self.purpose == Purpose::Relearner {
                                        game.vars.set(
                                            "VAR_0x8005",
                                            game.relearner_count(usize::from(slot)),
                                        );
                                    }
                                    return Action::CloseParty;
                                }
                            }
                            mailbox_party_input::Action::Cancel => {
                                // HandleChooseMonCancel writes SLOT_CANCEL before the fade.
                                game.vars.set("VAR_0x8004", 7);
                                return Action::CloseParty;
                            }
                            _ => {}
                        }
                    }
                }
            }
            ChooseTask::Picker => {
                let repeated = super::repeated_keys();
                let outcome = self.cursor.step_choose_multiple(
                    game.party.len() as u8,
                    party_choose_input::Input {
                        new,
                        repeated,
                        lr: mailbox_party_input::lr_from_repeat(game.button_mode, repeated),
                        fade_active: res.fade_active(),
                        link_wait: false,
                    },
                );
                match outcome {
                    Err(e) => self.error = Some(format!("Choose Party input: {e:?}")),
                    Ok(outcome) => {
                        if let Some(sound) = outcome.sound {
                            game.sfx.play(sound);
                        }
                        match outcome.action {
                            InputAction::Choose(_) => self.create_actions(game),
                            InputAction::Validate => {
                                if game.selected_party_order.can_confirm() {
                                    game.sfx.play(firered_data::sfx::SE_SELECT);
                                    return Action::CloseParty;
                                }
                                game.sfx.play(firered_data::sfx::SE_FAILURE);
                                if let Some(menu) = &mut game.menu {
                                    menu.message = "No battling this way!".into();
                                }
                                res.std_message_visible = true;
                                self.task = ChooseTask::EmptySelection;
                            }
                            InputAction::CancelQuestion => {
                                self.message(game, res, "Cancel the battle?");
                                self.task = ChooseTask::CancelText;
                            }
                            _ => {}
                        }
                    }
                }
            }
            ChooseTask::RestoreActions => self.create_actions(game),
            ChooseTask::Actions if res.fade_active() => {}
            ChooseTask::Actions => {
                // Menu_ProcessInputNoWrapAround_other: A then B, followed by
                // exact repeated DPAD. Its A sound precedes the cursor callback.
                let selected = if new & 1 != 0 {
                    game.sfx.play(firered_data::sfx::SE_SELECT);
                    Some(self.action_cursor)
                } else if new & 2 != 0 {
                    game.sfx.play(firered_data::sfx::SE_SELECT);
                    Some(self.actions.len() - 1)
                } else {
                    let next = match super::repeated_keys() & 0xf0 {
                        0x40 => self.action_cursor.saturating_sub(1),
                        0x80 => (self.action_cursor + 1).min(self.actions.len() - 1),
                        _ => self.action_cursor,
                    };
                    if next != self.action_cursor {
                        game.sfx.play(firered_data::sfx::SE_SELECT);
                    }
                    self.action_cursor = next;
                    None
                };
                if let Some(row) = selected {
                    let action = self.actions[row];
                    self.actions.clear();
                    match action {
                        "STORE" => {
                            game.sfx.play(firered_data::sfx::SE_SELECT);
                            game.vars.set("VAR_0x8004", u16::from(self.cursor.slot));
                            return Action::CloseParty;
                        }
                        "ENTER" => match game
                            .selected_party_order
                            .enter(&game.party, usize::from(self.cursor.slot))
                        {
                            Ok(()) => {
                                game.sfx.play(firered_data::sfx::SE_SELECT);
                                if game.selected_party_order.native_indices()[2] != 0 {
                                    self.cursor.slot = 6;
                                }
                                self.standard(game, res);
                            }
                            Err(EntryError::Full) => {
                                game.sfx.play(firered_data::sfx::SE_FAILURE);
                                self.message(
                                    game,
                                    res,
                                    "No more than three POKéMON\nmay enter.{PAUSE_UNTIL_PRESS}",
                                );
                                self.task = ChooseTask::ReturnAfterText;
                            }
                            Err(e) => self.error = Some(format!("Choose Party ENTER: {e:?}")),
                        },
                        "NO ENTRY" => {
                            game.sfx.play(firered_data::sfx::SE_SELECT);
                            game.selected_party_order
                                .remove(usize::from(self.cursor.slot));
                            self.standard(game, res);
                        }
                        "SUMMARY" => {
                            game.sfx.play(firered_data::sfx::SE_SELECT);
                            self.summary_requested = true;
                            return Action::CloseParty;
                        }
                        "CANCEL" => {
                            game.sfx.play(firered_data::sfx::SE_SELECT);
                            self.standard(game, res);
                        }
                        _ => unreachable!("original Choose Party action table"),
                    }
                }
            }
            ChooseTask::CancelText if !self.printer_active() => {
                self.yesno_cursor = 0;
                self.yesno();
                self.task = ChooseTask::CancelInput;
            }
            ChooseTask::CancelInput => {
                // Native non-repeating YES/NO primitive; B sound is supplied
                // by Task_HandleCancelChooseMonYesNoInput, not the primitive.
                if new & 3 != 0 {
                    game.sfx.play(firered_data::sfx::SE_SELECT);
                    self.yesno_queued = Some(None);
                    if new & 1 != 0 && self.yesno_cursor == 0 {
                        self.cursor.slot = 7;
                        game.selected_party_order.clear();
                        return Action::CloseParty;
                    }
                    if !self.printer_active() {
                        self.standard(game, res);
                    } else {
                        self.task = ChooseTask::ReturnAfterText;
                    }
                } else {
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
                }
            }
            ChooseTask::ReturnAfterText if !self.printer_active() => self.standard(game, res),
            ChooseTask::EmptySelection if new & 3 != 0 => {
                game.sfx.play(firered_data::sfx::SE_SELECT);
                self.standard(game, res);
            }
            _ => {}
        }
        Action::None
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
                    self.error = Some(format!("Choose Party helper: {e:?}"));
                }
            }
            Ok(false) => {}
            Err(e) => self.error = Some(format!("Choose Party printer: {e:?}")),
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

struct ChooseServices<'a> {
    game: &'a mut FireRedGame,
    resources: &'a mut Resources,
    state: &'a mut State,
    input: &'a InputState,
}
impl Services for ChooseServices<'_> {
    fn query(&mut self, query: Query) -> i32 {
        Adapter {
            game: self.game,
            res: self.resources,
            input: self.input,
        }
        .query(query)
    }
    fn should_yield_init(&mut self) -> bool {
        Adapter {
            game: self.game,
            res: self.resources,
            input: self.input,
        }
        .should_yield_init()
    }
    fn effect(&mut self, effect: Effect) {
        match effect {
            Effect::ResetPaletteFade => reset_field_palette_projection(self.game),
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
    }
    fn run_ready_task(&mut self, task: Task) -> Action {
        if !matches!(
            task,
            Task::ChooseMon | Task::TryCreateSelectionWindow | Task::SelectionInput
        ) {
            return Action::None;
        }
        let action = self.state.task(self.game, self.resources, self.input);
        self.resources.context.party.slot = self.state.cursor.slot;
        if let Some(menu) = &mut self.game.menu {
            menu.party_cursor = usize::from(self.state.cursor.slot);
        }
        // Summary returns through Task_TryCreateSelectionWindow, which builds
        // actions during the fade. Only the subsequent SelectionInput callback
        // waits for the fade/link gate. A normal choice calls creation directly.
        match (action, self.state.task, task) {
            (
                Action::None,
                ChooseTask::Actions,
                Task::ChooseMon | Task::TryCreateSelectionWindow,
            ) => Action::SelectionWindowReady,
            (Action::None, ChooseTask::Picker, Task::SelectionInput) => Action::ChildReturnChoose,
            _ => action,
        }
    }
}

struct EntryFade {
    fade: PaletteFade,
    visible: (u8, u8),
}

pub(super) struct PartyChooseHost {
    owner: Owner,
    resources: Resources,
    state: State,
    scene: Scene,
    entering: Option<EntryFade>,
    returning: Option<FieldReturn>,
}
impl PartyChooseHost {
    fn new(purpose: Purpose) -> Self {
        let mut context = Context::default();
        context.party.menu_type = purpose.menu_type();
        Self {
            owner: Owner::new(context, Callback::Host(0)),
            resources: Resources::new(Screen::Party, context),
            scene: Scene::Party,
            entering: None,
            returning: None,
            state: State {
                purpose,
                cursor: Cursor::new(),
                task: ChooseTask::Picker,
                actions: vec![],
                action_cursor: 0,
                printer: None,
                yesno_cursor: 0,
                yesno_queued: None,
                yesno_visible: None,
                summary_requested: false,
                handoff: None,
                error: None,
            },
        }
    }
    fn initialize(&mut self, game: &mut FireRedGame, returning: bool) {
        self.owner.context.party.slot = self.state.cursor.slot;
        self.resources.context = self.owner.context;
        let input = InputState::new();
        if returning {
            // CB2_ReturnToPartyMenuFromSummaryScreen disables transfers before
            // installing InitParty, rather than waiting for its loader state 2.
            Adapter {
                game,
                res: &mut self.resources,
                input: &input,
            }
            .effect(Effect::SetPaletteTransferDisabled(true));
        }
        self.owner.init_party(
            self.state.purpose.menu_type(),
            if returning { None } else { Some(0) },
            self.state.purpose.action(),
            returning,
            if returning {
                22
            } else {
                self.state.purpose.message()
            },
            if returning {
                Task::TryCreateSelectionWindow
            } else {
                Task::ChooseMon
            },
            Callback::Host(0),
            &mut ChooseServices {
                game,
                resources: &mut self.resources,
                state: &mut self.state,
                input: &input,
            },
        );
        self.state.cursor.slot = self.owner.context.party.slot;
        self.state.cursor.last_selected = 0;
        self.resources.context = self.owner.context;
    }
    fn summary(&mut self, game: &mut FireRedGame, input: &InputState) {
        let Some(mut menu) = game.menu.take() else {
            self.state.error = Some("Choose Summary lost retained StartMenu".into());
            return;
        };
        let refs: Vec<_> = game.party.iter().collect();
        let held: Vec<_> = game.party.iter().map(|m| m.held_item.is_some()).collect();
        let _ = menu.update(
            input,
            &game.bag,
            &game.items,
            &game.dex_seen,
            &game.dex_caught,
            game.has_flag("FLAG_SYS_POKEDEX_GET"),
            game.party.len(),
            &held,
            &refs,
            game.registered_item.as_deref(),
            game.got_bike,
            &mut game.sfx,
        );
        if let Some(slot) = menu.take_external_party_summary_return() {
            self.state.cursor.slot = slot as u8;
            self.scene = Scene::SummaryReturn;
        }
        game.menu = Some(menu);
    }
    pub(super) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"purpose":format!("{:?}",self.state.purpose),"scene":format!("{:?}",self.scene),"task":format!("{:?}",self.state.task),
            "slot":self.state.cursor.slot,"actions":self.state.actions,"action_cursor":self.state.action_cursor,
            "ready":self.scene==Scene::Party && self.resources.ready(&self.owner),
            "printer":self.state.printer.as_ref().map(MailMessage::debug_snapshot),
            "yesno_cursor":self.state.yesno_cursor,"yesno_visible":self.state.yesno_visible.is_some(),
            "error":self.state.error,"resources":self.resources.debug()})
    }
}

impl FireRedGame {
    /// party_menu_specials.c: a priority10 field task waits for the normal
    /// palette fade before installing the Party callback. The field retains
    /// its scripts, task list and sprite tail throughout that fade.
    pub(super) fn begin_native_script_party_choose(
        &mut self,
        relearner: bool,
        caller: ScriptEngine,
    ) {
        use crate::field_tasks::Function;
        if self.native_party_choose.is_some() {
            self.script_field_engine_fault(Some(caller), "Party chooser already active".into());
            return;
        }
        let id = self
            .native_field_tasks
            .pool
            .create(Function::ChoosePartyMon, 10);
        if usize::from(id) >= crate::native_tasks::CAPACITY {
            self.script_field_engine_fault(
                Some(caller),
                "Party chooser task pool exhausted".into(),
            );
            return;
        }
        let purpose = if relearner {
            Purpose::Relearner
        } else {
            Purpose::Single
        };
        self.native_field_tasks.pool.slots[usize::from(id)].data[0] =
            i16::from(purpose.menu_type());
        self.script_lock = true;
        self.script_overlay = Some(ScriptOverlay::PartyPick);
        let mut host = Box::new(PartyChooseHost::new(purpose));
        host.scene = Scene::FieldEntry;
        host.entering = Some(EntryFade {
            fade: PaletteFade::begin(0, 0, 16, FadeColor::Black, false),
            visible: (0, 0),
        });
        self.native_party_choose = Some(host);
    }
    pub(super) fn run_party_choose_field_task(&mut self, id: u8) {
        let ready = self
            .native_party_choose
            .as_ref()
            .is_some_and(|h| h.entering.as_ref().is_some_and(|e| !e.fade.active()));
        if !ready {
            return;
        }
        if !self.retire_field_message_for_menu("script Party initialization") {
            return;
        }
        let mut host = self
            .native_party_choose
            .take()
            .expect("Party entry task owner");
        host.state.purpose = match self.native_field_tasks.pool.slots[usize::from(id)].data[0] {
            3 => Purpose::Single,
            7 => Purpose::Relearner,
            _ => unreachable!("ChoosePartyMon task's native menu type"),
        };
        self.menu = Some(self.new_start_menu());
        let input = InputState::new();
        Adapter {
            game: self,
            res: &mut host.resources,
            input: &input,
        }
        .effect(Effect::SetPaletteTransferDisabled(true));
        host.initialize(self, false);
        host.entering = None;
        host.scene = Scene::Party;
        self.native_field_tasks.pool.destroy(id);
        self.native_party_choose = Some(host);
    }
    pub(super) fn tick_party_choose_field_fade(&mut self) {
        if let Some(entry) = self
            .native_party_choose
            .as_mut()
            .and_then(|h| h.entering.as_mut())
        {
            entry.fade.tick();
        }
    }
    pub(super) fn party_choose_field_coeffs(&self) -> Option<(u8, u8)> {
        self.native_party_choose
            .as_ref()?
            .entering
            .as_ref()
            .map(|e| e.visible)
    }
    pub(super) fn native_party_choose_owns_callback(&self) -> bool {
        self.native_party_choose
            .as_ref()
            .is_some_and(|h| h.scene != Scene::FieldEntry)
    }
    pub(super) fn begin_native_party_choose(&mut self) {
        self.selected_party_order.clear();
        self.begin_party_chooser(Purpose::Multiple);
    }
    pub(super) fn begin_native_daycare_choose(&mut self) {
        if !self.retire_field_message_for_menu("Day-Care party initialization") {
            return;
        }
        self.begin_party_chooser(Purpose::Daycare);
    }
    fn begin_party_chooser(&mut self, purpose: Purpose) {
        self.script_overlay = Some(ScriptOverlay::PartyPick);
        self.dialogue = None;
        self.multichoice = None;
        if self.menu.is_none() {
            self.menu = Some(self.new_start_menu());
        }
        let mut host = Box::new(PartyChooseHost::new(purpose));
        host.initialize(self, false);
        self.native_party_choose = Some(host);
    }
    pub(super) fn tick_native_party_choose(&mut self, input: &InputState) {
        let Some(mut host) = self.native_party_choose.take() else {
            return;
        };
        match host.scene {
            Scene::FieldEntry => unreachable!("the field owns its entry task and palette tail"),
            Scene::Party => {
                host.resources.context = host.owner.context;
                host.owner.main_callback(&mut ChooseServices {
                    game: self,
                    resources: &mut host.resources,
                    state: &mut host.state,
                    input,
                });
                host.owner.context.party.slot = host.state.cursor.slot;
                if host.state.summary_requested {
                    host.owner.exit_override = Some(Callback::Host(1));
                }
                if let Some(target) = host.state.handoff.take() {
                    host.owner.vblank = None;
                    host.state.printer = None;
                    host.state.yesno_queued = None;
                    host.state.yesno_visible = None;
                    if target == 1 {
                        self.menu
                            .as_mut()
                            .expect("retained Choose Summary menu")
                            .begin_external_party_summary(usize::from(host.state.cursor.slot));
                        host.scene = Scene::Summary;
                    } else {
                        // CB2_ReturnFromChooseHalfParty writes this before the
                        // local field callback re-enables the waiting script.
                        if host.state.purpose == Purpose::Multiple {
                            self.vars.set(
                                "VAR_RESULT",
                                u16::from(self.selected_party_order.can_confirm()),
                            );
                        }
                        self.menu = None;
                        host.returning = Some(FieldReturn::new());
                        host.scene = Scene::FieldReturn;
                    }
                }
            }
            Scene::Summary => host.summary(self, input),
            Scene::SummaryReturn => {
                host.state.summary_requested = false;
                host.state.task = ChooseTask::RestoreActions;
                host.initialize(self, true);
                host.scene = Scene::Party;
            }
            Scene::FieldReturn => {
                let returning = host.returning.as_mut().expect("Choose field return");
                let done = if host.state.purpose == Purpose::Multiple {
                    returning.step(self)
                } else {
                    returning.step_party(self)
                };
                if done {
                    self.script_overlay = None;
                    return;
                }
            }
        }
        self.native_party_choose = Some(host);
    }
    pub(super) fn native_party_choose_vblank(&mut self) {
        let Some(mut host) = self.native_party_choose.take() else {
            return;
        };
        if let Some(entry) = &mut host.entering {
            entry.visible = (entry.fade.bg_coeff(), entry.fade.obj_coeff());
        } else if host.scene == Scene::Party {
            let input = InputState::new();
            host.owner.vblank_callback(&mut ChooseServices {
                game: self,
                resources: &mut host.resources,
                state: &mut host.state,
                input: &input,
            });
        } else if let Some(returning) = &mut host.returning {
            returning.vblank(self);
        }
        host.resources.vblank_dma();
        self.native_party_choose = Some(host);
    }
    pub(super) fn draw_native_party_choose(&mut self, fb: &mut FrameBuffer) -> bool {
        if !self.native_party_choose_owns_callback() {
            return false;
        }
        let Some(host) = self.native_party_choose.take() else {
            return false;
        };
        if host.scene == Scene::Party {
            if !host.resources.initialized {
                fb.clear(Rgba::BLACK);
            } else if let Some(menu) = &self.menu {
                let fallback = PaletteFade::begin(0, 16, 16, FadeColor::Black, false);
                let fade = host.resources.visible_fade.as_ref().unwrap_or(&fallback);
                let refs: Vec<_> = self.party.iter().collect();
                let actions = (!host.state.actions.is_empty()).then(|| {
                    crate::party_menu::ActionMenu::rows(
                        &host.state.actions,
                        host.state.action_cursor,
                    )
                });
                if host.state.purpose != Purpose::Multiple {
                    let screen = crate::party_menu::PartyScreen {
                        party: &refs,
                        slot_id: (host.state.cursor.slot < self.party.len() as u8)
                            .then_some(usize::from(host.state.cursor.slot)),
                        on_field: &[],
                        age: menu.party_age,
                        message: &menu.message,
                        action_menu: actions,
                        move_window: None,
                        field_move_desc: None,
                    };
                    crate::party_menu::draw_palette_faded_with_std_message(
                        fb,
                        firered_data::party_menu::Layout::Single,
                        &screen,
                        fade,
                        host.resources.std_message_visible,
                    );
                } else {
                    crate::party_menu::draw_choose_multiple(
                        fb,
                        &refs,
                        host.state.cursor.slot,
                        self.selected_party_order,
                        menu.party_age,
                        &menu.message,
                        actions,
                        host.resources.std_message_visible,
                        fade,
                    );
                }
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
                super::field_tutor_game::blend_layer(fb, &layer, fade.bg_coeff());
            }
        } else {
            self.draw(fb);
            if let Some(returning) = &host.returning {
                super::field_tutor_game::blend_field(fb, returning.visible);
            }
        }
        self.native_party_choose = Some(host);
        true
    }
}

#[cfg(test)]
#[path = "party_choose_game_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "party_choose_daycare_tests.rs"]
mod daycare_tests;

#[cfg(test)]
#[path = "party_choose_script_tests.rs"]
mod script_tests;
