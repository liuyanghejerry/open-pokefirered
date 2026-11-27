//! The original `quest_log.c` Continue-recap control owner.
//!
//! This module does not load a world, draw a cached screenshot, or advance a
//! palette. The caller preserves the original CB1 / RunTasks / palette order:
//! actions and physical A/B before recorded field input, the QLog callback at
//! its original conditional site, then task priorities 80 / 255 in CB2. World
//! loads requested by effects replace the callback; they are not extra field
//! ticks. The existing action runner remains the native action leaf.

use crate::quest_log::{ActionError, ActionPlayer, PlaybackState};
use dotzuki_renderer::input::{GbButton, InputState};
use firered_data::quest_log::{Command, MAX_COMMANDS, SCENE_COUNT};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum GraphicsEvent {
    Header { scene_num: u8 },
    Description { native_bytes: Vec<u8> },
    CloseDescription,
    CommitBottomBar,
    FillTopBar,
    RestoreRow { row: u8 },
    RemoveWindows,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Effect {
    SetHelpEnabled(bool),
    SetWildEncountersDisabled(bool),
    SetMapMusicChangesDisabled(bool),
    LoadScene { index: u8, start_type: u8 },
    /// `ReadQuestLogScriptFromSav1` on B's skipped scenes has the first-event
    /// last-departed-location side effect even though their actions are skipped.
    ReadSkippedScene { index: u8 },
    /// ResetSpecialVars / Save_ResetSaveCounters / actual LoadGameSave, then
    /// CB2_EnterFieldFromQuestLog on the next main callback.
    LoadSavedField,
    /// `FadeScreen(FADE_TO_BLACK, delay)` retains weather-specific behavior.
    FadeToBlack { delay: i8 },
    /// AvoidDisplay uses BeginNormalPaletteFade directly, not FadeScreen.
    BeginNormalFadeToBlack,
    LockFieldControls,
    FreezeObjects,
    StopPlayerAndEnforceLookDirection,
    ClearPlayerHeldMovementAndUnfreezeObjects,
    UnlockFieldControls,
    RestoreMapMusic,
    ShowMapNamePopup,
    SetAutoScroll(bool),
    SetTintMode(u8),
    Graphics(GraphicsEvent),
    SlightlyDarkenSomePals,
    RestorePaletteTint { tone: u8 },
    RestoreUnfadedPaletteBackup,
    DestroyAbortedDisplay,
    /// Portable corrupt-input safety only. The raw saved scenes are retained.
    /// No fabricated text is displayed and no persistent slot is written.
    UnreadableEvent { scene: u8, cursor: u8, reason: String },
}

/// The source event-formatting leaf. The controller owns the original repeat
/// tracker and pointer cursor, so a formatter cannot advance either clock.
pub(crate) trait EventSource {
    fn format(&mut self, event: &Command, repeat_index: u8) -> Result<Vec<u8>, String>;
}
impl<F> EventSource for F
where
    F: FnMut(&Command, u8) -> Result<Vec<u8>, String>,
{
    fn format(&mut self, event: &Command, repeat_index: u8) -> Result<Vec<u8>, String> {
        self(event, repeat_index)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum EndMode {
    #[default]
    None = 0,
    Finish = 1,
    Scene = 2,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct PlaybackControl {
    state: u8,
    playing_event: bool,
    end_mode: EndMode,
    cursor: u8,
    timer: u8,
    overlap_timer: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct RepeatTracker {
    id: u8,
    num_repeats: u8,
    counter: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Phase {
    LoadingScene,
    Scene,
    LoadingSavedField,
    FinalScene,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Callback {
    None,
    Playing,
    AdvancePlayhead,
    WaitFadeAndCancel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FinalTask {
    WaitFieldUnlock,
    SavedGame,
    WaitAtEnd { timer: u16 },
    End { state: u16, timer: u16 },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct AvoidTask {
    timer: u16,
    state: u8,
    has_cleanup: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct QuestLogPlayback {
    start_types: [u8; SCENE_COUNT],
    current_scene: u8,
    num_scenes: u8,
    quest_state: u8,
    phase: Phase,
    callback: Callback,
    control: PlaybackControl,
    repeat: RepeatTracker,
    actions: Option<ActionPlayer>,
    events: Vec<Command>,
    avoid_tasks: Vec<AvoidTask>,
    final_task: Option<FinalTask>,
    saved_location_text: Vec<u8>,
    effects: Vec<Effect>,
    cb1_calls: u64,
    qlog_calls: u64,
    task_calls: u64,
}

impl QuestLogPlayback {
    /// `TryStartQuestLogPlayback`: count every occupied raw slot but do not
    /// compact holes. Advance follows only the contiguous source sequence.
    /// A zero-scene bank follows CB2_ContinueSavedGame without taking ownership.
    pub(crate) fn new(start_types: [u8; SCENE_COUNT]) -> Option<Self> {
        let num_scenes = start_types.iter().filter(|&&s| s != 0).count() as u8;
        if num_scenes == 0 {
            return None;
        }
        let mut this = Self {
            start_types,
            current_scene: 0,
            num_scenes,
            quest_state: 2,
            phase: Phase::LoadingScene,
            callback: Callback::None,
            control: PlaybackControl::default(),
            repeat: RepeatTracker::default(),
            actions: None,
            events: Vec::new(),
            avoid_tasks: Vec::new(),
            final_task: None,
            saved_location_text: Vec::new(),
            effects: vec![
                Effect::SetHelpEnabled(false),
                Effect::SetMapMusicChangesDisabled(true),
                Effect::SetWildEncountersDisabled(true),
            ],
            cb1_calls: 0,
            qlog_calls: 0,
            task_calls: 0,
        };
        this.request_scene();
        Some(this)
    }

    fn request_scene(&mut self) {
        self.quest_state = 2;
        self.phase = Phase::LoadingScene;
        self.effects.push(Effect::LoadScene {
            index: self.current_scene,
            start_type: self.start_types[usize::from(self.current_scene)],
        });
    }

    /// Loader state1: original ReadScript + ResetRepeatTracker + ResetActions.
    /// The caller has already restored the scene flags/vars/object records.
    /// Invalid actions are rejected without changing the persisted scene bank.
    pub(crate) fn install_scene_commands(&mut self, commands: &[Command]) -> Result<(), ActionError> {
        let actions = ActionPlayer::from_commands(commands)?;
        self.actions = Some(actions);
        self.events = commands.iter().take(MAX_COMMANDS).filter(|c| matches!(c, Command::Event { .. })).cloned().collect();
        self.repeat = RepeatTracker::default();
        self.avoid_tasks.clear();
        self.final_task = None;
        Ok(())
    }

    /// Original scene FieldCB2 sets QL_STATE_PLAYBACK and state2. It does not
    /// run QLogCB_Playback or a field frame inside the loader callback.
    pub(crate) fn scene_started(&mut self) {
        self.quest_state = 2;
        self.phase = Phase::Scene;
        self.callback = Callback::Playing;
        self.control = PlaybackControl { state: 2, ..Default::default() };
    }

    /// All native warp-exit callbacks call this after their normal music leaf.
    pub(crate) fn draw_header_if_playback(&mut self) {
        if self.quest_state == 2 {
            self.effects.push(Effect::Graphics(GraphicsEvent::Header { scene_num: self.num_scenes }));
        }
    }

    pub(crate) fn commit_bottom_window(&mut self) {
        if matches!(self.quest_state, 2 | 3) {
            self.effects.push(Effect::Graphics(GraphicsEvent::CommitBottomBar));
        }
    }

    /// CB1: QL_TryRunActions, then QL_HandleInput. Recorded field input and
    /// player/NPC sprite movement queues remain separate from physical keys.
    pub(crate) fn actions_before_field_input(&mut self, keys: &InputState, field_locked: bool) {
        if self.phase != Phase::Scene { return; }
        self.cb1_calls += 1;
        if let Some(actions) = self.actions.as_mut() { actions.tick(field_locked); }
        if self.control.end_mode != EndMode::None { return; }
        if keys.is_just_pressed(GbButton::A) {
            self.control.end_mode = EndMode::Scene;
            self.stop_actions();
            self.effects.push(Effect::FadeToBlack { delay: -3 });
            self.callback = Callback::AdvancePlayhead;
        } else if keys.is_just_pressed(GbButton::B) {
            self.control.end_mode = EndMode::Finish;
            self.stop_actions();
            self.effects.push(Effect::FadeToBlack { delay: -3 });
            self.callback = Callback::WaitFadeAndCancel;
        }
    }

    pub(crate) fn field_input(&self) -> [u8; 4] {
        self.actions.as_ref().map_or([0; 4], ActionPlayer::field_input)
    }
    pub(crate) fn clear_field_input(&mut self) {
        if let Some(actions) = self.actions.as_mut() { actions.clear_field_input(); }
    }
    pub(crate) fn take_movement(&mut self, local_id: u8) -> Option<u8> {
        self.actions.as_mut()?.take_movement(local_id)
    }
    pub(crate) fn take_graphics(&mut self, local_id: u8) -> Option<u8> {
        self.actions.as_mut()?.take_graphics(local_id)
    }
    pub(crate) fn set_transition_pause(&mut self, paused: bool) {
        if let Some(actions) = self.actions.as_mut() { actions.set_transition_pause(paused); }
    }
    fn stop_actions(&mut self) {
        if let Some(actions) = self.actions.as_mut() { actions.stop(); }
    }
    pub(crate) fn action_state(&self) -> PlaybackState {
        self.actions.as_ref().map_or(PlaybackState::Stopped, ActionPlayer::state)
    }
    pub(crate) fn action_cursor(&self) -> u16 {
        self.actions.as_ref().map_or(0, |a| a.cursor() as u16)
    }

    /// Call exactly at RunQuestLogCB's conditional position in the playback
    /// CB1, not unconditionally at the end of every game update.
    pub(crate) fn run_quest_log_callback(&mut self, palette_active: bool, events: &mut impl EventSource) {
        if self.phase != Phase::Scene { return; }
        self.qlog_calls += 1;
        match self.callback {
            Callback::None => {}
            Callback::AdvancePlayhead => self.advance_playhead(palette_active),
            Callback::WaitFadeAndCancel => {
                if !palette_active {
                    self.effects.push(Effect::LockFieldControls);
                    while usize::from(self.current_scene) < SCENE_COUNT {
                        if self.start_types[usize::from(self.current_scene)] == 0 { break; }
                        self.effects.push(Effect::ReadSkippedScene { index: self.current_scene });
                        self.current_scene += 1;
                    }
                    self.stop_actions();
                    self.start_final_scene();
                }
            }
            Callback::Playing => {
                if self.control.state == 2 { self.control.state = 0; }
                if self.control.end_mode != EndMode::None { return; }
                if self.action_state() != PlaybackState::Stopped || self.control.state == 1
                    || self.events.get(usize::from(self.control.cursor)).is_some() {
                    self.play_current_event(events);
                } else {
                    self.control.end_mode = EndMode::Scene;
                    self.effects.push(Effect::LockFieldControls);
                    self.effects.push(Effect::FadeToBlack { delay: 0 });
                    self.callback = Callback::AdvancePlayhead;
                }
            }
        }
    }

    fn play_current_event(&mut self, source: &mut impl EventSource) {
        if self.control.state == 1 {
            self.control.timer = self.control.timer.wrapping_sub(1);
            if self.control.timer != 0 { return; }
            self.control.state = 0;
            self.control.playing_event = true;
            self.set_transition_pause(false);
        }
        if self.control.playing_event {
            self.control.overlap_timer = self.control.overlap_timer.wrapping_add(1);
            if self.control.overlap_timer > 15 {
                self.effects.push(Effect::Graphics(GraphicsEvent::CloseDescription));
                self.control.playing_event = false;
                self.control.overlap_timer = 0;
            }
        }
        let Some(event) = self.events.get(usize::from(self.control.cursor)).cloned() else { return; };
        let Command::Event { header, action_index, .. } = &event else { return; };
        let repeat_index;
        if self.repeat.counter != 0 {
            repeat_index = self.repeat.counter as u8;
        } else if *action_index <= self.action_cursor() {
            repeat_index = 0;
        } else { return; }
        let text = match source.format(&event, repeat_index) {
            Ok(text) => text,
            Err(reason) => {
                self.effects.push(Effect::UnreadableEvent { scene: self.current_scene, cursor: self.control.cursor, reason });
                self.control.end_mode = EndMode::Scene;
                self.stop_actions();
                self.effects.push(Effect::LockFieldControls);
                self.effects.push(Effect::FadeToBlack { delay: 0 });
                self.callback = Callback::AdvancePlayhead;
                return;
            }
        };
        if self.repeat.counter != 0 {
            self.repeat.counter = self.repeat.counter.wrapping_add(1);
            if self.repeat.counter > u16::from(self.repeat.num_repeats) { self.repeat = RepeatTracker::default(); }
        } else {
            self.repeat.id = *header as u8;
            self.repeat.num_repeats = ((*header & 0xf000) >> 12) as u8;
            if self.repeat.num_repeats != 0 { self.repeat.counter = 1; }
        }
        if self.control.state == 0 {
            self.control.state = 1;
            self.control.playing_event = false;
            self.control.overlap_timer = 0;
            self.control.timer = text_display_duration(&text);
            if self.repeat.counter == 0 { self.control.cursor = self.control.cursor.wrapping_add(1); }
            if usize::from(self.control.cursor) > MAX_COMMANDS { return; }
            self.effects.push(Effect::Graphics(GraphicsEvent::Description { native_bytes: text }));
        }
        self.set_transition_pause(true);
    }

    fn advance_playhead(&mut self, palette_active: bool) {
        if palette_active { return; }
        self.effects.push(Effect::LockFieldControls);
        self.current_scene = self.current_scene.wrapping_add(1);
        if usize::from(self.current_scene) < SCENE_COUNT && self.start_types[usize::from(self.current_scene)] != 0 {
            self.num_scenes = self.num_scenes.wrapping_sub(1);
            self.request_scene();
        } else {
            self.stop_actions();
            self.start_final_scene();
        }
    }

    /// Original disabled-location map transition calls AdvancePlayhead
    /// directly, without synthesizing a skip key or a second fade.
    pub(crate) fn on_disabled_map_change(&mut self, palette_active: bool) {
        if self.quest_state == 2 { self.advance_playhead(palette_active); }
    }

    fn start_final_scene(&mut self) {
        self.effects.push(Effect::LoadSavedField);
        self.phase = Phase::LoadingSavedField;
        self.quest_state = 3;
        self.callback = Callback::None;
    }

    pub(crate) fn set_saved_location_text(&mut self, native_bytes: Vec<u8>) {
        self.saved_location_text = native_bytes;
    }

    /// FieldCB2_FinalScene draws header0, starts the ordinary warp-exit fade
    /// in the world owner, then creates its priority255 task.
    pub(crate) fn saved_field_started(&mut self) {
        self.phase = Phase::FinalScene;
        self.avoid_tasks.clear();
        self.effects.push(Effect::Graphics(GraphicsEvent::Header { scene_num: 0 }));
        self.final_task = Some(FinalTask::WaitFieldUnlock);
    }

    /// QL_AvoidDisplay's playback branch. Recording's cut is a separate owner.
    pub(crate) fn avoid_display(&mut self, has_cleanup: bool) -> bool {
        if self.quest_state != 2 { return false; }
        // The native leaf is unconditional; the exact bridge is separate from
        // message/escalator TogglePlaybackStateForOverworldLock's guarded form.
        if let Some(actions) = self.actions.as_mut() { actions.pause_for_aborted_display(); }
        self.avoid_tasks.push(AvoidTask { has_cleanup, ..Default::default() });
        true
    }

    pub(crate) fn set_escalator_pause(&mut self, paused: bool) {
        if self.quest_state != 2 { return; }
        if let Some(actions) = self.actions.as_mut() { actions.set_transition_pause(paused); }
    }

    /// A convenience only: a Game with priorities between80 and255 should
    /// call the two priority leaves at their respective native task positions.
    pub(crate) fn run_tasks(&mut self, keys: &InputState, palette_active: bool, field_locked: bool) {
        self.run_task_priority(80, keys, palette_active, field_locked);
        self.run_task_priority(255, keys, palette_active, field_locked);
    }

    pub(crate) fn run_task_priority(&mut self, priority: u8, keys: &InputState, palette_active: bool, field_locked: bool) {
        if !matches!(self.phase, Phase::Scene | Phase::FinalScene) { return; }
        if priority == 80 {
            self.task_calls += 1;
            let mut survivors = Vec::new();
            for mut task in std::mem::take(&mut self.avoid_tasks) {
                match task.state {
                    0 => {
                        task.timer = task.timer.wrapping_add(1);
                        if task.timer == 127 {
                            self.effects.push(Effect::BeginNormalFadeToBlack);
                            self.control.end_mode = EndMode::Scene;
                            task.state = 1;
                        }
                        survivors.push(task);
                    }
                    _ => {
                        if palette_active { survivors.push(task); }
                        else {
                            self.stop_actions();
                            if task.has_cleanup { self.effects.push(Effect::DestroyAbortedDisplay); }
                            self.callback = Callback::AdvancePlayhead;
                        }
                    }
                }
            }
            self.avoid_tasks = survivors;
        }
        if priority != 255 { return; }
        let Some(task) = self.final_task.take() else { return; };
        self.task_calls += 1;
        self.final_task = match task {
            FinalTask::WaitFieldUnlock => {
                if field_locked { Some(task) }
                else {
                    self.effects.push(Effect::FreezeObjects);
                    self.effects.push(Effect::StopPlayerAndEnforceLookDirection);
                    self.effects.push(Effect::LockFieldControls);
                    Some(FinalTask::SavedGame)
                }
            }
            FinalTask::SavedGame => {
                if palette_active { Some(task) }
                else {
                    if self.control.end_mode != EndMode::Finish {
                        self.effects.push(Effect::Graphics(GraphicsEvent::Description { native_bytes: self.saved_location_text.clone() }));
                    }
                    self.effects.push(Effect::FreezeObjects);
                    self.effects.push(Effect::LockFieldControls);
                    Some(FinalTask::WaitAtEnd { timer: 0 })
                }
            }
            FinalTask::WaitAtEnd { timer } => {
                if keys.is_just_pressed(GbButton::A) || keys.is_just_pressed(GbButton::B)
                    || timer >= 127 || self.control.end_mode == EndMode::Finish {
                    self.effects.push(Effect::Graphics(GraphicsEvent::CloseDescription));
                    self.quest_state = 0;
                    Some(FinalTask::End { state: 0, timer: 0 })
                } else { Some(FinalTask::WaitAtEnd { timer: timer.wrapping_add(1) }) }
            }
            FinalTask::End { state, timer } => match state {
                0 => {
                    self.effects.push(Effect::SetMapMusicChangesDisabled(false));
                    self.effects.push(Effect::RestoreMapMusic);
                    self.effects.push(Effect::SlightlyDarkenSomePals);
                    self.effects.push(Effect::Graphics(GraphicsEvent::FillTopBar));
                    Some(FinalTask::End { state: 1, timer })
                }
                1 => {
                    if timer > 15 {
                        self.effects.push(Effect::Graphics(GraphicsEvent::RemoveWindows));
                        Some(FinalTask::End { state: 2, timer: 0 })
                    } else {
                        self.effects.push(Effect::RestorePaletteTint { tone: 15 - timer as u8 });
                        self.effects.push(Effect::Graphics(GraphicsEvent::RestoreRow { row: timer as u8 }));
                        Some(FinalTask::End { state, timer: timer + 1 })
                    }
                }
                2 => {
                    if timer < 32 { Some(FinalTask::End { state, timer: timer + 1 }) }
                    else { Some(FinalTask::End { state: 3, timer }) }
                }
                _ => {
                    if self.control.end_mode == EndMode::Finish { self.effects.push(Effect::ShowMapNamePopup); }
                    self.effects.push(Effect::RestoreUnfadedPaletteBackup);
                    self.control = PlaybackControl::default();
                    self.effects.push(Effect::ClearPlayerHeldMovementAndUnfreezeObjects);
                    self.effects.push(Effect::UnlockFieldControls);
                    self.effects.push(Effect::SetAutoScroll(false));
                    self.effects.push(Effect::SetTintMode(0));
                    self.effects.push(Effect::SetWildEncountersDisabled(false));
                    self.effects.push(Effect::SetHelpEnabled(true));
                    self.phase = Phase::Done;
                    None
                }
            },
        };
    }

    pub(crate) fn quest_state(&self) -> u8 { self.quest_state }
    pub(crate) fn phase(&self) -> Phase { self.phase }
    pub(crate) fn is_done(&self) -> bool { self.phase == Phase::Done }
    pub(crate) fn is_ending(&self) -> bool { self.control.end_mode != EndMode::None }
    pub(crate) fn is_playback(&self) -> bool { matches!(self.quest_state, 2 | 3) }
    pub(crate) fn trainer_sight_disabled(&self) -> bool {
        self.quest_state == 2 && (self.action_state() == PlaybackState::Stopped || matches!(self.control.state, 1 | 2))
    }
    pub(crate) fn scene_index(&self) -> u8 { self.current_scene }
    pub(crate) fn take_effects(&mut self) -> Vec<Effect> { std::mem::take(&mut self.effects) }

    pub(crate) fn debug_state(&self) -> serde_json::Value {
        let final_task = self.final_task.map(|task| match task {
            FinalTask::WaitFieldUnlock => serde_json::json!({"kind":"WaitFieldUnlock"}),
            FinalTask::SavedGame => serde_json::json!({"kind":"SavedGame"}),
            FinalTask::WaitAtEnd { timer } => serde_json::json!({"kind":"WaitAtEnd","timer":timer}),
            FinalTask::End { state, timer } => serde_json::json!({"kind":"End","state":state,"timer":timer}),
        });
        serde_json::json!({
            "phase":format!("{:?}",self.phase),"callback":format!("{:?}",self.callback),
            "quest_state":self.quest_state,"scene_index":self.current_scene,"num_scenes":self.num_scenes,
            "state":self.control.state,"playing_event":self.control.playing_event,"end_mode":self.control.end_mode as u8,
            "event_cursor":self.control.cursor,"timer":self.control.timer,"overlap_timer":self.control.overlap_timer,
            "repeat_id":self.repeat.id,"repeat_count":self.repeat.num_repeats,"repeat_counter":self.repeat.counter,
            "action_state":self.action_state().native_code(),"action_cursor":self.action_cursor(),
            "action_delay":self.actions.as_ref().map_or(0,ActionPlayer::delay),"field_input":self.field_input(),
            "avoid_tasks":self.avoid_tasks.iter().map(|t|serde_json::json!({"timer":t.timer,"state":t.state,"has_cleanup":t.has_cleanup})).collect::<Vec<_>>(),
            "final_task":final_task,"cb1_calls":self.cb1_calls,"qlog_calls":self.qlog_calls,"task_calls":self.task_calls,
        })
    }
}

/// `GetQuestLogTextDisplayDuration` counts native encoded bytes, excludes only
/// NEWLINE, stops at EOS, and caps its scan at0x400. Control-code bytes count.
pub(crate) fn text_display_duration(native_text: &[u8]) -> u8 {
    let count = native_text.iter().copied().take(0x400).take_while(|&b| b != 0xff).filter(|&b| b != 0xfe).count();
    match count { 0..=19 => 0x5f, 20..=35 => 0x7f, 36..=45 => 0xbf, _ => 0xff }
}

#[cfg(test)]
#[path = "tests/quest_log_playback_tests.rs"]
mod tests;
