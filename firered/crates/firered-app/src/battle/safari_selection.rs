//! Safari's two controller lanes, selected actions and script returns.
//!
//! 037335f4: HandleTurnActionSelectionState, OpponentHandleChooseMove,
//! BattleAI_SetupAIData/AI_Safari; scripts_2.s:211-227. Selection and action
//! execution are deliberately different owners. A full-box selection script
//! restores only player0; it never replaces opponent1's existing reply.
use super::*;
use crate::battle_sendout::Controller as SharedController;

#[cfg(test)]
#[path = "safari_selection_tests.rs"]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(super) enum Action {
    UseMove = 0,
    Flee = 3,
    Watch = 4,
    Ball = 5,
    Bait = 6,
    Rock = 7,
    Run = 8,
    None = 255,
}
impl Action {
    fn player(cursor: usize) -> Self {
        [Self::Ball, Self::Bait, Self::Rock, Self::Run][cursor]
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SelectController {
    Idle,
    ChooseAction,
    WaitWindow,
    Input,
    ChooseMove,
    Standby,
    PrintFull,
    Printer,
}

/// These are the original STATE_* numeric identities, including the
/// WAIT_ACTION_CASE intermediary that consumes the opponent's Safari reply.
#[derive(Debug)]
struct Selection {
    state: [u8; 2],
    chosen: [Action; 2],
    reply: [Action; 2],
    controllers: [SelectController; 2],
    exec: u32,
    simulated: Option<[u8; 4]>,
    selection_finished: bool,
    selection_printed: bool,
    ordered: bool,
    capacity_checks: u32,
    refusals: u32,
}
impl Default for Selection {
    fn default() -> Self {
        Self {
            state: [0; 2],
            chosen: [Action::None; 2],
            reply: [Action::UseMove; 2],
            controllers: [SelectController::Idle; 2],
            exec: 0,
            simulated: None,
            selection_finished: false,
            selection_printed: false,
            ordered: false,
            capacity_checks: 0,
            refusals: 0,
        }
    }
}
trait SelectServices {
    fn full(&self) -> bool;
    fn random(&mut self, n: u32) -> u32;
    fn flee_percent(&self) -> u8;
    fn assign_actor(&mut self, id: usize);
    fn open_menu(&mut self);
    fn window_ready(&self) -> bool;
    fn input(&mut self) -> Option<Action>;
    fn print_full(&mut self);
    fn printer_done(&mut self) -> bool;
    fn end_selection_script(&mut self);
}
impl Selection {
    fn request(&mut self, id: usize, c: SelectController) {
        self.controllers[id] = c;
        self.exec |= 1 << id;
    }
    fn ack(&mut self, id: usize) {
        self.controllers[id] = SelectController::Idle;
        self.exec &= !(1 << id);
    }
    fn main(&mut self, h: &mut impl SelectServices) {
        let mut confirmed = 0;
        for id in 0..2 {
            match self.state[id] {
                0 => {
                    self.request(id, SelectController::ChooseAction);
                    self.state[id] = 1;
                }
                1 if self.exec & (1 << id) == 0 => {
                    self.chosen[id] = self.reply[id];
                    if self.chosen[id] == Action::UseMove {
                        self.request(id, SelectController::ChooseMove);
                    }
                    if self.chosen[id] == Action::Ball {
                        self.capacity_checks += 1;
                        if h.full() {
                            self.state[id] = 5;
                            self.selection_finished = false;
                            self.selection_printed = false;
                            self.refusals += 1;
                            // The original returns immediately here; bank1
                            // continues in subsequent callbacks, not in A.
                            return;
                        }
                    }
                    self.state[id] = 2;
                }
                2 if self.exec & (1 << id) == 0 => {
                    if self.chosen[id] == Action::UseMove {
                        self.chosen[id] = self.reply[id];
                        return;
                    }
                    self.state[id] = 3;
                }
                3 if self.exec & (1 << id) == 0 => {
                    self.request(id, SelectController::Standby);
                    self.state[id] = 4;
                }
                4 if self.exec & (1 << id) == 0 => {
                    confirmed += 1;
                }
                5 => {
                    if self.selection_finished {
                        self.state[id] = 0;
                        h.end_selection_script();
                    } else {
                        h.assign_actor(id);
                        if self.exec & (1 << id) == 0 {
                            if self.selection_printed {
                                self.selection_finished = true;
                            } else {
                                self.selection_printed = true;
                                self.request(id, SelectController::PrintFull);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        if confirmed == 2 {
            self.ordered = true;
        }
    }
    fn controllers(&mut self, h: &mut impl SelectServices) {
        for id in 0..2 {
            match self.controllers[id] {
                SelectController::ChooseAction if id == 0 => {
                    h.open_menu();
                    self.controllers[0] = SelectController::WaitWindow;
                }
                SelectController::ChooseAction => {
                    self.reply[id] = Action::UseMove;
                    self.ack(id);
                }
                SelectController::WaitWindow => {
                    if h.window_ready() {
                        self.controllers[id] = SelectController::Input;
                    }
                }
                SelectController::Input => {
                    if let Some(a) = h.input() {
                        self.reply[id] = a;
                        self.ack(id);
                    }
                }
                SelectController::ChooseMove => {
                    let mut simulated = [0; 4];
                    for value in &mut simulated {
                        *value = 100 - h.random(16) as u8;
                    }
                    self.simulated = Some(simulated);
                    // The full original SetupAIData writes the attacker only
                    // AFTER these four draws, before Safari's own decision.
                    h.assign_actor(id);
                    self.reply[id] = if h.random(100) < u32::from(h.flee_percent()) {
                        Action::Flee
                    } else {
                        Action::Watch
                    };
                    self.ack(id);
                }
                SelectController::Standby => self.ack(id),
                SelectController::PrintFull => {
                    h.print_full();
                    self.controllers[id] = SelectController::Printer;
                }
                SelectController::Printer => {
                    if h.printer_done() {
                        self.ack(id);
                    }
                }
                _ => {}
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pc {
    Print,
    Wait,
    Animate,
    PauseNoAnimation,
    ReturnNoAnimation,
    End2,
    TryFinish,
    Finish,
    StatusIcon,
    HandleBall,
    BallFinish,
    Announcer,
    Outcome,
    Return,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Controller {
    Idle,
    Print(u16),
    Printer,
    Icon,
    Animation,
    General,
    SharedGeneral,
}
#[derive(Debug)]
struct Script {
    action: Action,
    actor: usize,
    pc: Pc,
    controller: Controller,
    counter: u16,
    exec: u32,
    movie: bool,
    reaction: u8,
    text: String,
    print_id: u16,
    outcome: Option<BattleOutcome>,
    outro: bool,
    se_timer: u8,
}
#[derive(Debug)]
enum Mode {
    Selecting,
    Order,
    CheckFocusPunch,
    Execute,
    EndTurn,
    Script(Script),
    Processing,
    LegacyBall,
    LegacyCapture,
    Outcome,
    End,
}
#[derive(Debug)]
pub(super) struct Owner {
    generation: u64,
    selection: Selection,
    mode: Mode,
    cursor: usize,
    outcome: Option<BattleOutcome>,
    shown_balls: u32,
    rng_before: (u32, u64),
    rng_after: Option<(u32, u64)>,
}
impl Owner {
    fn new(generation: u64, rng_before: (u32, u64), shown_balls: u32) -> Self {
        Self {
            generation,
            selection: Selection::default(),
            mode: Mode::Selecting,
            cursor: 0,
            outcome: None,
            shown_balls,
            rng_before,
            rng_after: None,
        }
    }
}

struct Host<'a> {
    battle: &'a mut Battle,
    input: &'a InputState,
}
impl SelectServices for Host<'_> {
    fn full(&self) -> bool {
        self.battle.capture_storage_full
    }
    fn random(&mut self, n: u32) -> u32 {
        self.battle.rng.next(n)
    }
    fn flee_percent(&self) -> u8 {
        self.battle.safari_flee_pct_now() as u8
    }
    fn assign_actor(&mut self, id: usize) {
        self.battle.native_single_action_actor(id);
    }
    fn open_menu(&mut self) {
        self.battle.clear_native_text();
        self.battle.prompt();
        self.battle.phase = BattlePhase::Menu;
    }
    // The portable framebuffer's menu window writes synchronously. This is
    // the actual host leaf, not a fabricated 14-frame native DMA delay.
    fn window_ready(&self) -> bool {
        true
    }
    fn input(&mut self) -> Option<Action> {
        let b = &mut self.battle;
        if self.input.is_just_pressed(GbButton::A) {
            b.pending_sfx
                .push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));
            return Some(Action::player(b.cursor));
        }
        let cursor = b.cursor;
        let next = if self.input.is_just_pressed(GbButton::Left) {
            (cursor & 1 != 0).then_some(cursor ^ 1)
        } else if self.input.is_just_pressed(GbButton::Right) {
            (cursor & 1 == 0).then_some(cursor ^ 1)
        } else if self.input.is_just_pressed(GbButton::Up) {
            (cursor & 2 != 0).then_some(cursor ^ 2)
        } else if self.input.is_just_pressed(GbButton::Down) {
            (cursor & 2 == 0).then_some(cursor ^ 2)
        } else {
            None
        };
        if let Some(next) = next {
            b.cursor = next;
            b.pending_sfx
                .push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));
        }
        None
    }
    fn print_full(&mut self) {
        self.battle.put_native_message(
            344,
            "The BOX is full!\nYou can't catch any more!".into(),
            &[0xfb],
        );
        self.battle.phase = BattlePhase::Resolving { t: 0 };
    }
    fn printer_done(&mut self) -> bool {
        self.battle
            .native_text
            .as_ref()
            .is_some_and(|t| t.complete())
    }
    fn end_selection_script(&mut self) {
        self.battle.clear_native_text();
    }
}

impl Battle {
    pub(super) fn begin_safari_selection(&mut self) {
        let generation = self
            .safari_selection
            .as_ref()
            .map_or(1, |p| p.generation + 1);
        // BattleIntroGetMonsSwitchInAbility/BattleTurnPassed, before the
        // selection runner. No QuickClaw or ordinary wild AI is dispatched.
        self.random_turn_number = self.rng.next(65536) as u16;
        let reply = self.safari_selection.as_ref().map(|p| p.selection.reply);
        let mut owner = Owner::new(
            generation,
            (self.rng.state(), self.rng.calls()),
            self.bag.count("SAFARI_BALL") as u32,
        );
        // BattleTurnPassed clears chosen[] only. The last physical return
        // buffer survives until its controller actually replies again.
        if let Some(reply) = reply {
            owner.selection.reply = reply;
        }
        self.safari_selection = Some(Box::new(owner));
        self.prompt();
        self.phase = BattlePhase::Menu;
    }
    fn safari_exec(&self, local: u32) -> u32 {
        self.native_sendout
            .as_ref()
            .map_or(local, |n| n.owner.state.exec_mask)
    }
    fn safari_shared(&mut self, exec: u32, controllers: [SharedController; 2]) {
        if let Some(n) = &mut self.native_sendout {
            n.owner.state.exec_mask = (n.owner.state.exec_mask & !3) | exec;
            for (id, c) in controllers.into_iter().enumerate() {
                n.owner.state.controllers[id] = c;
            }
        }
    }
    fn safari_script_request(&mut self, s: &mut Script, c: Controller) {
        s.controller = c;
        s.exec |= 1 << s.actor;
    }
    fn safari_script_ack(&mut self, s: &mut Script) {
        s.controller = Controller::Idle;
        s.exec &= !(1 << s.actor);
    }
    fn start_safari_script(&mut self, p: &mut Owner, action: Action) {
        let actor = p.cursor;
        if action == Action::Run
            || action == Action::Flee && !(self.enemy_trapped > 0 || self.enemy_locked)
        {
            self.native_single_action_actor(actor);
            if action == Action::Run {
                self.pending_sfx.push(crate::sfx::SfxRequest::se(
                    firered_data::sfx::id_of("SE_FLEE").expect("native flee SE"),
                ));
            }
            p.cursor = 2;
            p.outcome = Some(if action == Action::Run {
                BattleOutcome::Ran
            } else {
                BattleOutcome::Fled
            });
            p.mode = Mode::End;
            return;
        }
        let kind = match action {
            Action::Ball => action_finished::Kind::SafariBall,
            Action::Bait => action_finished::Kind::SafariBait,
            Action::Rock => action_finished::Kind::SafariRock,
            Action::Watch => action_finished::Kind::SafariWatch,
            _ => action_finished::Kind::Run,
        };
        self.begin_single_action(actor, kind);
        self.native_single_action_actor(actor);
        let mut s = Script {
            action,
            actor,
            pc: Pc::Print,
            controller: Controller::Idle,
            counter: 0,
            exec: 0,
            movie: false,
            reaction: 0,
            text: String::new(),
            print_id: 0,
            outcome: None,
            outro: false,
            se_timer: 0,
        };
        match action {
            Action::Bait => {
                self.safari_bait = (self.safari_bait + self.rng.next(5) + 2).min(6);
                self.safari_rock = 0;
                self.safari_catch_factor = (self.safari_catch_factor / 2).max(3);
                s.print_id = 284;
                s.text = format!(
                    "{} threw some BAIT\nat the {}!",
                    self.player_name,
                    self.enemy.display_name()
                );
            }
            Action::Rock => {
                self.safari_rock = (self.safari_rock + self.rng.next(5) + 2).min(6);
                self.safari_bait = 0;
                self.safari_catch_factor = (self.safari_catch_factor * 2).min(20);
                s.print_id = 283;
                s.text = format!(
                    "{} threw a ROCK\nat the {}!",
                    self.player_name,
                    self.enemy.display_name()
                );
            }
            Action::Watch => {
                s.text = self.safari_watch_tick();
                s.reaction = if self.safari_rock > 0 {
                    1
                } else if self.safari_bait > 0 {
                    2
                } else {
                    0
                };
                s.print_id = 285 + u16::from(s.reaction);
            }
            Action::Ball => {
                assert!(
                    self.bag.take("SAFARI_BALL"),
                    "native Safari menu cannot follow an exhausted visit"
                );
                self.pending_ball_safari_generation = Some(p.generation);
                s.print_id = 257;
                s.text = format!("{} used\nSAFARI BALL!", self.player_name);
            }
            Action::Flee => {
                s.print_id = 357;
                s.text = format!("Wild {} can't escape!", self.enemy.display_name());
            }
            _ => unreachable!("Safari controller only returns Safari actions"),
        }
        self.clear_native_text();
        self.phase = BattlePhase::Resolving { t: 0 };
        p.mode = Mode::Script(s);
    }

    fn safari_script_main(&mut self, p: &mut Owner, s: &mut Script) {
        if self.safari_exec(s.exec) != 0 {
            return;
        }
        match s.pc {
            Pc::Print => {
                let id = s.print_id;
                self.safari_script_request(s, Controller::Print(id));
                s.pc = if s.action == Action::Ball && s.print_id == 257 {
                    Pc::StatusIcon
                } else {
                    Pc::Wait
                };
            }
            Pc::Wait => {
                s.counter += 1;
                if s.counter >= 64 {
                    s.counter = 0;
                    s.pc = if s.outro {
                        Pc::Return
                    } else if s.outcome.is_some() {
                        Pc::Outcome
                    } else if s.action == Action::Ball && self.bag.count("SAFARI_BALL") == 0 {
                        Pc::Announcer
                    } else if s.action == Action::Ball {
                        Pc::BallFinish
                    } else if s.action == Action::Flee {
                        Pc::End2
                    } else {
                        Pc::Animate
                    };
                }
            }
            Pc::Animate => {
                if self.anim_on {
                    self.safari_script_request(s, Controller::Animation);
                    s.pc = Pc::End2;
                } else {
                    // Cmd_playanimation calls the actual Pausex20 subscript
                    // for these three non-forced table animations.
                    s.counter = 0;
                    s.pc = Pc::PauseNoAnimation;
                }
            }
            Pc::PauseNoAnimation => {
                s.counter += 1;
                if s.counter == 32 {
                    s.counter = 0;
                    s.pc = Pc::ReturnNoAnimation;
                }
            }
            Pc::ReturnNoAnimation => {
                s.pc = Pc::End2;
            }
            Pc::End2 => {
                self.single_action_owner
                    .script_end(action_finished::Terminal::End2);
                s.pc = Pc::TryFinish;
            }
            Pc::TryFinish => {
                // Full original HandleFaintedMonActions begins with this
                // Safari return; ordinary item/EXP/replacement children do
                // not run for these Safari actions.
                self.single_try_finish_returned = true;
                s.pc = Pc::Finish;
            }
            Pc::Finish => {
                if self.poll_single_action_finished() {
                    p.cursor += 1;
                    p.mode = Mode::Execute;
                }
            }
            Pc::StatusIcon => {
                self.safari_script_request(s, Controller::Icon);
                s.pc = Pc::HandleBall;
            }
            Pc::HandleBall => {
                p.mode = Mode::LegacyBall;
                self.launch_safari_ball_movie(p.selection.chosen[1] == Action::Flee);
            }
            Pc::BallFinish => {
                self.single_action_owner
                    .script_end(action_finished::Terminal::FinishAction);
                s.pc = Pc::Finish;
            }
            Pc::Announcer => {
                self.safari_no_balls = true;
                s.print_id = 290;
                s.text = "ANNOUNCER: You're out of\nSAFARI BALLS! Game over!".into();
                s.outcome = Some(BattleOutcome::Ran);
                s.pc = Pc::Print;
            }
            Pc::Outcome => {
                p.outcome = s.outcome;
                p.mode = Mode::Outcome;
            }
            Pc::Return => {
                p.mode = Mode::LegacyCapture;
                self.play_steps(vec![Step::End(s.outcome.expect("native outcome outro"))]);
            }
        }
    }
    fn safari_script_controller(&mut self, p: &mut Owner, s: &mut Script) {
        match s.controller {
            Controller::Print(id) => {
                let suffix = if id == 223 || id == 290 {
                    &[0xfb][..]
                } else {
                    &[][..]
                };
                self.put_native_message(id, s.text.clone(), suffix);
                if id == 223 || id == 224 {
                    self.pending_sfx.push(crate::sfx::SfxRequest::se(
                        firered_data::sfx::id_of("SE_FLEE").expect("native flee SE"),
                    ));
                }
                if id == 290 {
                    self.pending_sfx
                        .push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_DING_DONG));
                }
                s.controller = Controller::Printer;
            }
            Controller::Printer => {
                if self.native_text.as_ref().is_some_and(|t| t.complete()) {
                    self.safari_script_ack(s);
                }
            }
            Controller::Icon => {
                // SafariHandleStatusIconUpdate writes HEALTHBOX_SAFARI_BALLS_TEXT
                // and ACKs; it does not run ordinary status-icon animation.
                p.shown_balls = self.bag.count("SAFARI_BALL") as u32;
                self.publish_native_safari_count(p.shown_balls as u8);
                self.safari_script_ack(s);
            }
            Controller::Animation => {
                // OpponentHandleBattleAnimation calls IsBattleSEPlaying;
                // SafariHandleBattleAnimation does not. The counter counts
                // actual busy audio callbacks and stops the two SE players
                // at30, never sleeps an invented animation duration.
                if s.actor == 1 && self.native_se_playing {
                    s.se_timer += 1;
                    if s.se_timer < 30 {
                        return;
                    }
                    self.pending_sfx
                        .push(crate::sfx::SfxRequest::stop_se_players());
                }
                s.se_timer = 0;
                let label = match s.action {
                    Action::Bait => "General_BaitThrow",
                    Action::Rock => "General_SafariRockThrow",
                    Action::Watch => "General_SafariReaction",
                    _ => unreachable!(),
                };
                if self.queue_native_safari_general(label,s.reaction) {
                    s.controller=Controller::SharedGeneral;
                    return;
                }
                let mut anim = crate::move_anim::MoveAnim::from_label(
                    firered_data::move_anims::MoveAnimsDb::shared(),
                    label,
                    s.actor == 0,
                    s.actor == 0,
                    0,
                )
                .expect("original Safari general animation");
                anim.preview_icons = self.studio_icons.clone();anim.bind_picture_forms(self.animation_forms());
                anim.species = [self.player.species.clone(), self.enemy.species.clone()];
                anim.bind_safari(s.reaction);
                self.move_anim = Some(Box::new(anim));
                s.movie = true;
                s.controller = Controller::General;
            }
            Controller::General => {
                if !s.movie {
                    self.safari_script_ack(s);
                }
            }
            Controller::SharedGeneral=>{
                if self.native_safari_general_done(){self.safari_script_ack(s);}
            }
            Controller::Idle => {}
        }
        if s.movie {
            let mut anim = self.move_anim.take().expect("actual Safari general VM");
            let old = anim.sfx_log.len();
            let alive = anim.native_special_cb2_shared(&mut self.rng);
            for cue in &anim.sfx_log[old..] {
                self.pending_sfx.push(crate::sfx::SfxRequest::panned(
                    cue.song as u16,
                    cue.pan as i8,
                    crate::sfx::SfxSource::MoveAnim,
                ));
            }
            if alive {
                self.move_anim = Some(anim);
            } else {
                s.movie = false;
            }
        }
    }
    /// These existing scene sprite clocks are CB2 work, independent of the
    /// current selection/script controller. The legacy battle path normally
    /// ticks them below its early native directors; Safari must not freeze
    /// them while it owns those callbacks. No General VM is ticked here.
    fn safari_scene_visual_tail(&mut self) {
        self.scene_party_tray_tail();
        self.scene_healthbox_tail();
        self.scene_bounce_tail();
    }
    pub(super) fn scene_party_tray_tail(&mut self) {
        if let Some(tray) = &mut self.party_tray {
            tray.t += 1;
            if tray.finished() {
                self.party_tray = None;
            }
        }
    }
    pub(super) fn scene_healthbox_tail(&mut self) {
        if let Some(t) = &mut self.box_entry {
            *t = (*t + 1).min(24);
        }
        if let Some(t) = &mut self.foe_box_entry {
            *t = (*t + 1).min(24);
        }
    }
    pub(super) fn scene_bounce_tail(&mut self) {
        if self.bounce_t.is_some()
            && !matches!(
                self.phase,
                BattlePhase::Menu
                    | BattlePhase::MoveSelect
                    | BattlePhase::BagMenu
                    | BattlePhase::SwitchMenu
            )
        {
            self.bounce_t = None;
        }
        if let Some(t) = &mut self.bounce_t {
            *t += 1;
        }
    }
    pub(super) fn tick_safari(&mut self, input: &InputState) -> bool {
        let Some(mut p) = self.safari_selection.take() else {
            return false;
        };
        if matches!(p.mode, Mode::LegacyBall | Mode::LegacyCapture) {
            // Legacy ball movie returns before the generic scene tail. The
            // subsequent capture/naming pages instead use that generic tail.
            if self.ball_anim.is_some() {
                self.safari_scene_visual_tail();
            }
            self.safari_selection = Some(p);
            return false;
        }
        self.frame += 1;
        let mode = std::mem::replace(&mut p.mode, Mode::Execute);
        match mode {
            Mode::Selecting => {
                let mut host = Host {
                    battle: self,
                    input,
                };
                p.selection.main(&mut host);
                p.selection.controllers(&mut host);
                if p.rng_after.is_none() && p.selection.simulated.is_some() {
                    p.rng_after = Some((self.rng.state(), self.rng.calls()));
                }
                self.safari_shared(
                    p.selection.exec,
                    p.selection.controllers.map(|c| {
                        if c == SelectController::Idle {
                            SharedController::RunCommand
                        } else if matches!(
                            c,
                            SelectController::PrintFull | SelectController::Printer
                        ) {
                            SharedController::WaitTextPrinter
                        } else {
                            SharedController::Dummy
                        }
                    }),
                );
                p.mode = if p.selection.ordered {
                    Mode::Order
                } else {
                    Mode::Selecting
                };
            }
            Mode::Order => {
                self.turn_actions.select(std::array::from_fn::<_, 2, _>(|id| {
                    use turn_actions::Action as NativeAction;
                    (id, match p.selection.chosen[id] {
                        Action::UseMove => NativeAction::Move,
                        Action::Flee => NativeAction::Run,
                        Action::Watch => NativeAction::Watch,
                        Action::Ball => NativeAction::Ball,
                        Action::Bait => NativeAction::Bait,
                        Action::Rock => NativeAction::Rock,
                        Action::Run => NativeAction::SafariRun,
                        Action::None => unreachable!("both Safari controllers selected actions"),
                    })
                }));
                p.mode = Mode::CheckFocusPunch;
                self.phase = BattlePhase::Resolving { t: 0 };
            }
            Mode::CheckFocusPunch => {
                // Full CheckFocusPunch_ClearVarsBeforeTurnStarts still runs
                // in Safari. Its chosen moves are NONE, so no setup child
                // can launch. Unless HITMARKER_RUN skips the scan, it assigns
                // the native attacker for both scanned banks in order.
                if !p
                    .selection
                    .chosen
                    .iter()
                    .any(|a| matches!(a, Action::Run | Action::Flee))
                {
                    for id in 0..2 {
                        self.native_single_action_actor(id);
                    }
                }
                // TryClearRageStatuses sees those same NONE chosen moves.
                self.player_rage = false;
                self.enemy_rage = false;
                p.cursor = 0;
                // Dynamic power/type and script stack are empty in this
                // typed Safari context; no move context is fabricated.
                p.mode = Mode::Execute;
            }
            Mode::Execute => {
                if p.cursor < 2 {
                    let action = p.selection.chosen[p.cursor];
                    self.start_safari_script(&mut p, action);
                } else {
                    // HandleEndTurn_ContinueBattle owns this callback;
                    // BattleTurnPassed's turn-number comes on the next one.
                    p.mode = Mode::EndTurn;
                }
            }
            Mode::EndTurn => {
                self.battle_turn += 1;
                self.safari_selection = Some(p);
                self.begin_safari_selection();
                self.safari_scene_visual_tail();
                return true;
            }
            Mode::Script(mut s) => {
                // Preserve the mode while the command/controller pair runs;
                // an actual terminal can replace it with its continuation.
                p.mode = Mode::Processing;
                self.safari_script_main(&mut p, &mut s);
                if matches!(p.mode, Mode::Processing) {
                    self.safari_script_controller(&mut p, &mut s);
                    self.safari_shared(
                        s.exec,
                        [
                            if s.actor == 0 && s.exec != 0 {
                                if s.movie || s.controller==Controller::SharedGeneral {
                                    SharedController::MoveAnimation
                                } else {
                                    SharedController::WaitTextPrinter
                                }
                            } else {
                                SharedController::RunCommand
                            },
                            if s.actor == 1 && s.exec != 0 {
                                if s.movie || s.controller==Controller::SharedGeneral {
                                    SharedController::MoveAnimation
                                } else {
                                    SharedController::WaitTextPrinter
                                }
                            } else {
                                SharedController::RunCommand
                            },
                        ],
                    );
                    p.mode = Mode::Script(s);
                }
            }
            Mode::Outcome => {
                // One actual outer-runner AF per callback. Even the unused
                // scheduled enemy slot retains the preceding actual actor.
                self.finish_single_outcome_action(p.cursor);
                p.cursor += 1;
                p.mode = if p.cursor == 2 {
                    Mode::End
                } else {
                    Mode::Outcome
                };
            }
            Mode::End => {
                let outcome = p.outcome.expect("actual Safari terminal outcome");
                self.safari_shared(0, [SharedController::RunCommand; 2]);
                self.safari_selection = Some(p);
                if matches!(outcome, BattleOutcome::Fled | BattleOutcome::Ran)
                    && !self.safari_no_balls
                {
                    let p = self.safari_selection.as_mut().unwrap();
                    p.mode = Mode::Script(Script {
                        action: if outcome == BattleOutcome::Ran {
                            Action::Run
                        } else {
                            Action::Flee
                        },
                        actor: if outcome == BattleOutcome::Ran { 0 } else { 1 },
                        pc: Pc::Print,
                        controller: Controller::Idle,
                        counter: 0,
                        exec: 0,
                        movie: false,
                        reaction: 0,
                        text: if outcome == BattleOutcome::Ran {
                            "Got away safely!".into()
                        } else {
                            format!("Wild {} fled!", self.enemy.display_name())
                        },
                        print_id: if outcome == BattleOutcome::Ran {
                            223
                        } else {
                            224
                        },
                        outcome: Some(outcome),
                        outro: true,
                        se_timer: 0,
                    });
                } else {
                    self.play_steps(vec![Step::End(outcome)]);
                    if let Some(p) = &mut self.safari_selection {
                        p.mode = Mode::LegacyCapture;
                    }
                }
                self.safari_scene_visual_tail();
                return true;
            }
            Mode::Processing | Mode::LegacyBall | Mode::LegacyCapture => unreachable!(),
        }
        self.safari_selection = Some(p);
        self.safari_scene_visual_tail();
        true
    }
    pub(super) fn safari_ball_landed(&mut self, shakes: u8) -> bool {
        let Some(p) = &mut self.safari_selection else {
            return false;
        };
        if !matches!(p.mode, Mode::LegacyBall) {
            return false;
        }
        assert_eq!(
            self.pending_ball_safari_generation.take(),
            Some(p.generation),
            "ball keeps actual selection generation"
        );
        let line = match shakes {
            0 => "Oh, no!\nThe POKéMON broke free!",
            1 => "Aww!\nIt appeared to be caught!",
            2 => "Aargh!\nAlmost had it!",
            _ => "Shoot!\nIt was so close, too!",
        };
        p.mode = Mode::Script(Script {
            action: Action::Ball,
            actor: 0,
            pc: Pc::Print,
            controller: Controller::Idle,
            counter: 0,
            exec: 0,
            movie: false,
            reaction: 0,
            text: line.into(),
            print_id: 263 + u16::from(shakes),
            outcome: None,
            outro: false,
            se_timer: 0,
        });
        true
    }
    pub(super) fn safari_caught_outcome(&mut self) {
        let Some(p) = self.safari_selection.as_mut() else { return; };
        assert_eq!(
            self.pending_ball_safari_generation.take(),
            Some(p.generation)
        );
        p.outcome = Some(BattleOutcome::Caught);
        // The shared capture ending owns both ActionFinished callbacks and
        // HandleEndTurn_FinishBattle; Safari's watch/flee choice never runs.
    }
    pub(super) fn safari_caught_action_finished(&mut self, slot: usize) {
        if let Some(p) = &mut self.safari_selection {
            assert_eq!(p.outcome, Some(BattleOutcome::Caught));
            assert_eq!(p.cursor, slot);
            p.cursor += 1;
        }
    }
    pub(super) fn safari_shown_balls(&self) -> u32 {
        self.safari_selection
            .as_ref()
            .map_or(self.bag.count("SAFARI_BALL") as u32, |p| p.shown_balls)
    }
    pub(super) fn safari_projection(&self) -> Option<serde_json::Value> {
        self.safari_selection.as_ref().map(|p| {
            let (phase,action,exec)=match &p.mode {
                Mode::Selecting=>("Selecting",None,p.selection.exec),
                Mode::Order=>("Order",None,0),Mode::CheckFocusPunch=>("CheckFocusPunch",None,0),Mode::Execute=>("Execute",None,0),Mode::EndTurn=>("EndTurn",None,0),
                Mode::Script(s)=>("Script",Some(serde_json::json!({"kind":format!("{:?}",s.action),"actor":s.actor,
                    "pc":format!("{:?}",s.pc),"controller":format!("{:?}",s.controller),"counter":s.counter,
                    "exec":s.exec,"movie":s.movie,"reaction":s.reaction,"string_id":s.print_id,"outro":s.outro})),s.exec),
                Mode::LegacyBall=>("LegacyBall",None,0),Mode::LegacyCapture=>("LegacyCapture",None,0),
                Mode::Outcome=>("Outcome",None,0),Mode::End=>("End",None,0),Mode::Processing=>unreachable!(),
            };
            serde_json::json!({"generation":p.generation,"phase":phase,"action":action,"native_attacker":self.single_action_owner.native_attacker(),
                "selection_state":p.selection.state,"chosen":p.selection.chosen.map(|a|a as u8),"reply":p.selection.reply.map(|a|a as u8),
                "controllers":p.selection.controllers.map(|c|format!("{c:?}")),"exec":self.safari_exec(exec),
                "simulated_rng":p.selection.simulated,"enemy_action":p.selection.simulated.map(|_|format!("{:?}",p.selection.reply[1])),
                "cursor":p.cursor,"ordered":p.selection.ordered,"capacity_checks":p.selection.capacity_checks,"refusals":p.selection.refusals,
                "rng_before":p.rng_before,"rng_after":p.rng_after,"turn_random":self.random_turn_number,
                "rock":self.safari_rock,"bait":self.safari_bait,"catch_factor":self.safari_catch_factor,"escape_factor":self.safari_escape_factor,
                "shown_balls":p.shown_balls,"pending_ball_generation":self.pending_ball_safari_generation,
                "native_outcome":p.outcome.map(|o|if self.safari_no_balls {8}else{o.code()}),
                "animation":self.move_anim.as_ref().and_then(|a|a.safari_animation_projection()),"native_text":self.native_text_debug()})
        })
    }
}
