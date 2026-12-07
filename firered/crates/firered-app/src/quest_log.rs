//! Quest Log action recording and playback, following ResetActions,
//! QL_TryRunActions and the native field-input/movement capture functions.
//! The scene owner must restore snapshots, run event descriptions, route these
//! pending commands to field objects and restore the final save after playback.

use firered_data::quest_log::{
    ActionKind, Command, ScriptWriter, SceneBank, NativeScene, MAX_COMMANDS, OBJECT_TEMPLATE_COUNT,
};

// sMovementScripts uses OBJECT_EVENT_TEMPLATES_COUNT, independently of the
// 32-entry scene action buffer and the 16 active field objects.
const OBJECT_SLOTS: usize = OBJECT_TEMPLATE_COUNT;
const NONE: u8 = 0xff;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordingState {
    Stopped,
    Recording,
    NoDelay,
}
impl RecordingState {
    /// gQuestLogPlaybackState; this is not the separate gQuestLogState used
    /// by script GetQuestLogState (whose RECORDING value is one).
    pub fn native_code(self) -> u8 {
        match self {
            Self::Stopped => 0,
            Self::Recording => 2,
            Self::NoDelay => 4,
        }
    }
}

/// Quest Log action recording. Narrative events and scene snapshots remain
/// the scene owner's responsibility; this recorder preserves native delays,
/// filtering, initial actions and flushing into the shared 256-byte script.
#[derive(Debug, Clone)]
pub struct ActionRecorder {
    actions: Vec<PlaybackAction>,
    delay: u16,
    last_player: usize,
    flushed: usize,
    state: RecordingState,
    closed: bool,
}
impl ActionRecorder {
    pub fn new(face_action: u8) -> Option<Self> {
        if face_action > 3 {
            return None;
        }
        Some(Self {
            actions: vec![
                PlaybackAction {
                    kind: PlaybackActionKind::Movement,
                    duration: 0,
                    data: [0, 0, 0, face_action],
                },
                PlaybackAction {
                    kind: PlaybackActionKind::Input,
                    duration: 0,
                    data: [0; 4],
                },
            ],
            delay: 0,
            last_player: 0,
            flushed: 0,
            state: RecordingState::Recording,
            closed: false,
        })
    }
    pub fn state(&self) -> RecordingState {
        self.state
    }
    pub fn delay(&self) -> u16 {
        self.delay
    }
    pub fn actions(&self) -> &[PlaybackAction] {
        &self.actions
    }
    pub fn tick(&mut self, locked: bool) {
        if self.state == RecordingState::Recording && !locked {
            self.delay = self.delay.wrapping_add(1);
            if self.actions.len() >= MAX_COMMANDS {
                self.state = RecordingState::Stopped;
            }
        }
    }
    pub fn after_successful_fishing(&mut self) {
        self.delay = self.delay.wrapping_add(1);
    }
    fn append(&mut self, kind: PlaybackActionKind, data: [u8; 4], next_delay: u16) -> bool {
        if self.state == RecordingState::Stopped || self.actions.len() >= MAX_COMMANDS {
            return false;
        }
        self.actions.push(PlaybackAction {
            kind,
            duration: self.delay,
            data,
        });
        self.delay = next_delay;
        true
    }
    pub fn record_input(&mut self, field_input: u32, locked: bool) -> bool {
        self.append(
            PlaybackActionKind::Input,
            (field_input & 0x00ff00f3).to_le_bytes(),
            u16::from(locked),
        )
    }
    pub fn record_player_step(&mut self, movement: u8, locked: bool) -> bool {
        if locked || (movement <= 3 && self.actions[self.last_player].data[3] == movement) {
            return false;
        }
        self.record_player_step_with_duration(movement, 0)
    }
    /// Duration variants bypass the ordinary field-lock and face-dedup gates.
    pub fn record_player_step_with_duration(&mut self, movement: u8, next_delay: u8) -> bool {
        let index = self.actions.len();
        if !self.append(
            PlaybackActionKind::Movement,
            [0, 0, 0, movement],
            u16::from(next_delay),
        ) {
            return false;
        }
        self.last_player = index;
        true
    }
    pub fn record_npc_step(
        &mut self,
        local_id: u8,
        map_num: u8,
        map_group: u8,
        movement: u8,
        locked: bool,
    ) -> bool {
        if locked {
            return false;
        }
        self.record_npc_step_with_duration(local_id, map_num, map_group, movement, 0)
    }
    pub fn record_npc_step_with_duration(
        &mut self,
        local_id: u8,
        map_num: u8,
        map_group: u8,
        movement: u8,
        next_delay: u8,
    ) -> bool {
        if usize::from(local_id) >= OBJECT_SLOTS {
            return false;
        }
        self.append(
            PlaybackActionKind::Movement,
            [local_id, map_num, map_group, movement],
            u16::from(next_delay),
        )
    }
    pub fn record_graphics(&mut self, gfx: u8, next_delay: u8) -> bool {
        self.append(
            PlaybackActionKind::Graphics,
            [0, 0, 0, gfx],
            u16::from(next_delay),
        )
    }
    pub fn escalator_out(&mut self) {
        if self.state == RecordingState::Recording
            && self.append(PlaybackActionKind::Empty, [0; 4], 0)
        {
            self.state = RecordingState::NoDelay;
        }
    }
    pub fn escalator_in(&mut self) {
        if self.state == RecordingState::NoDelay {
            self.state = RecordingState::Recording;
        }
    }
    pub fn flush(&mut self, writer: &mut ScriptWriter) -> bool {
        if self.closed {
            return !writer.failed();
        }
        // Native sRecordSequenceStartIdx changes only after the whole pass.
        // A partial write followed by NULL leaves its original start index.
        for index in self.flushed..self.actions.len() {
            let action = self.actions[index];
            // TryRecordActionSequence's default includes Empty, serialized as
            // an Input record. SceneEnd/Wait are written separately below.
            let header = match action.kind {
                PlaybackActionKind::Movement => 2,
                PlaybackActionKind::Graphics => 1,
                _ => 0,
            };
            if !writer.append(&Command::Action {
                header,
                duration: action.duration,
                data: action.data,
            }) {
                self.state = RecordingState::Stopped;
                return false;
            }
        }
        if self.state == RecordingState::Stopped {
            writer.append(&Command::Action {
                header: 39,
                duration: 0,
                data: [0; 4],
            });
            return false;
        }
        self.flushed = self.actions.len();
        true
    }
    pub fn finish(&mut self, writer: &mut ScriptWriter) -> bool {
        if self.closed {
            return !writer.failed();
        }
        // Native Finish calls RecordSceneEnd even when TryRecordActionSequence
        // stopped. A failed action write has a null pointer, while a stopped
        // action buffer can have already emitted its first SceneEnd.
        let flushed = self.flush(writer);
        let ended = writer.append(&Command::Action {header:39,duration:0,data:[0;4]});
        let ok = flushed && ended;
        self.state = RecordingState::Stopped;
        self.closed = true;
        ok
    }
    pub fn cut(&mut self, writer: &mut ScriptWriter) -> bool {
        if self.state == RecordingState::Stopped {
            self.closed = true;
            return !writer.failed();
        }
        let flushed = self.flush(writer);
        let waited = writer.append(&Command::Action {header:41,duration:1,data:[0;4]});
        let ended = writer.append(&Command::Action {header:39,duration:0,data:[0;4]});
        let ok = flushed && waited && ended;
        self.state = RecordingState::Stopped;
        self.closed = true;
        ok
    }
}

/// SetQuestLogEvent's field state, separate from the scene's saved snapshot.
#[derive(Debug, Clone, Copy)]
pub struct EventContext<'a> {
    pub map: &'a str,
    pub playback: bool,
    pub actions_stopped: bool,
    pub game_clear: bool,
    pub can_link_with_rs: bool,
    pub link_active: bool,
    pub union_room: bool,
    pub wild_record_present: bool,
}

/// Metadata from the native event input (not its encoded script payload).
#[derive(Debug, Clone, Copy, Default)]
pub struct EventRequest {
    pub id: u16,
    pub trainer_class: u8,
    pub wild_species: [u16; 2],
    pub departure_location: u8,
}
impl EventRequest {
    fn ordinary_trainer(self) -> bool {
        self.id == 34 && !matches!(self.trainer_class, 81 | 83 | 89 | 90)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventAdmission {
    Ignore,
    /// Clear the deferred slot, then copy this link event into it.
    DeferLink,
    /// Clear the deferred slot, then copy this trainer event into it.
    DeferTrainer,
    /// Clear the deferred slot without copying this trainer event.
    DiscardDeferredTrainer,
    Record,
    Start { start_type: u8 },
}

/// Persistent eligibility state from quest_log_events.c. Deferred payloads
/// remain the caller's responsibility; admission never fabricates event data.
#[derive(Debug, Clone, Default)]
pub struct EventPolicy {
    last_departed: u8,
    played_slots: bool,
    disabled_until_depart: bool,
    pub(crate) deferred_trainer: DeferredTrainerEvent,
}
impl EventPolicy {
    pub fn played_slots(&mut self) { self.played_slots = true; }
    pub fn disable_until_depart(&mut self) { self.disabled_until_depart = true; }
    pub fn reset_departure(&mut self) { self.last_departed = 0; }
    /// ReadQuestLogScriptFromSav1 updates only from the first normal event.
    /// This also runs while B scans skipped scenes before reloading the slot.
    pub(crate) fn update_last_departed_from_commands(&mut self, commands: &[Command]) {
        let first = commands.iter().find(|c| matches!(c, Command::Event { .. }));
        // No normal event means the native read never calls the update leaf.
        if first.is_none() { return; }
        self.last_departed = match first {
            Some(Command::Event { header, payloads, .. }) if header & firered_data::quest_log::EVENT_MASK == 35 => {
                payloads.first().and_then(|p| p.get(1)).copied().map_or(0, |v| v.wrapping_add(1))
            }
            _ => 0,
        };
    }
    pub fn location_disabled(map: &str) -> bool {
        matches!(map,
            "TrainerTower_1F" | "TrainerTower_2F" | "TrainerTower_3F" |
            "TrainerTower_4F" | "TrainerTower_5F" | "TrainerTower_6F" |
            "TrainerTower_7F" | "TrainerTower_8F" | "TrainerTower_Roof" |
            "TrainerTower_Lobby" | "TrainerTower_Elevator" |
            "SaffronCity_PokemonTrainerFanClub" | "SevenIsland_House_Room1" |
            "SevenIsland_House_Room2" | "RocketHideout_Elevator" |
            "SilphCo_Elevator" | "CeladonCity_DepartmentStore_Elevator")
    }
    pub fn admit(&mut self, context: EventContext<'_>, event: EventRequest) -> EventAdmission {
        // This side effect precedes even playback/invalid-event rejection.
        let skip_depart = event.id == 35 && self.disabled_until_depart;
        self.disabled_until_depart = false;
        if skip_depart || context.playback || !(3..=42).contains(&event.id)
            || Self::location_disabled(context.map) { return EventAdmission::Ignore; }
        if (12..=19).contains(&event.id) { return EventAdmission::DeferLink; }
        if context.link_active || context.union_room { return EventAdmission::Ignore; }
        if matches!(event.id, 30 | 32 | 33 | 34) {
            // TryDeferTrainerBattleEvent consumes even a pre-clear ordinary
            // trainer event that is ineligible for a deferred record.
            return if !context.actions_stopped || context.game_clear || !event.ordinary_trainer() {
                EventAdmission::DeferTrainer
            } else { EventAdmission::DiscardDeferredTrainer };
        }
        // These are native species IDs (Deoxys is 410, not national dex 386).
        if event.id == 31 && event.wild_species.iter().any(|s|
            matches!(s, 143 | 144 | 145 | 146 | 150 | 249 | 250 | 410)) {
            return EventAdmission::Ignore;
        }
        if event.id == 35 {
            if event.departure_location == 32 && !self.played_slots { return EventAdmission::Ignore; }
            self.played_slots = false;
        }
        if context.actions_stopped {
            if firered_data::quest_log::party_action_blocks_scene_start(
                event.id, context.game_clear, context.can_link_with_rs, event.ordinary_trainer()) {
                return EventAdmission::Ignore;
            }
            if event.id != 31 || !context.wild_record_present {
                if event.id == 35 {
                    // Comparison is promoted before assignment to the u8 tracker.
                    if u16::from(self.last_departed) == u16::from(event.departure_location) + 1 {
                        return EventAdmission::Ignore;
                    }
                    self.last_departed = event.departure_location.wrapping_add(1);
                } else { self.last_departed = 0; }
                return EventAdmission::Start { start_type: if event.id == 35 { 2 } else { 1 } };
            }
        } else if event.id == 40 { return EventAdmission::Ignore; }
        EventAdmission::Record
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrainerEventKind { GymLeader, EliteFour, Champion, Trainer }
impl TrainerEventKind {
    pub fn id(self) -> u16 {
        match self { Self::GymLeader => 30, Self::EliteFour => 32,
            Self::Champion => 33, Self::Trainer => 34 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeferredBattleResult { Empty, NeedsSnapshot, Recorded, Overflow }

/// The trainer-battle portion of the native shared deferred-event slot.
/// A future link owner must clear this slot when replacing it with a link event.
#[derive(Debug, Clone, Default)]
pub struct DeferredTrainerEvent {
    pending: Option<(TrainerEventKind, firered_data::quest_log::TrainerBattle)>,
}
impl DeferredTrainerEvent {
    pub fn clear(&mut self) { self.pending = None; }
    pub fn pending(&self) -> Option<(TrainerEventKind, firered_data::quest_log::TrainerBattle)> { self.pending }
    pub fn defer(&mut self, policy: &mut EventPolicy, context: EventContext<'_>,
        kind: TrainerEventKind, trainer_class: u8, battle: firered_data::quest_log::TrainerBattle) -> EventAdmission {
        let admission = policy.admit(context, EventRequest { id: kind.id(), trainer_class, ..Default::default() });
        match admission {
            EventAdmission::DeferTrainer => self.pending = Some((kind, battle)),
            EventAdmission::DiscardDeferredTrainer => self.clear(),
            _ => {} // Earlier playback/location/link rejection does not clear it.
        }
        admission
    }
    /// QuestLogEvents_HandleEndTrainerBattle. The snapshot closure is called
    /// only when action recording is stopped, at the actual battle-end point.
    /// Missing exact state leaves the event pending instead of inventing a scene.
    pub fn end_battle(&mut self, bank: &mut SceneBank, active: &mut Option<RecordingScene>,
        policy: &mut EventPolicy, snapshot: impl FnOnce() -> Option<(NativeScene, u8)>) -> DeferredBattleResult {
        let Some((kind, battle)) = self.pending else { return DeferredBattleResult::Empty; };
        let stopped = active.as_ref().is_none_or(|r| r.closed || r.actions.state() == RecordingState::Stopped);
        if stopped {
            let Some((scene, face)) = snapshot() else { return DeferredBattleResult::NeedsSnapshot; };
            let Some(recording) = RecordingScene::begin_admitted(bank, scene, face,
                EventAdmission::Start { start_type: 1 }) else { return DeferredBattleResult::NeedsSnapshot; };
            policy.reset_departure();
            *active = Some(recording);
        }
        let ok = active.as_mut().unwrap().finish_deferred_trainer(bank, kind, battle, self);
        if ok { DeferredBattleResult::Recorded } else { DeferredBattleResult::Overflow }
    }
}

/// One active native recording pointer and action buffer. The field owner
/// supplies an exact snapshot and eligibility/deferred-event decisions; this
/// layer never fabricates snapshots or starts a scene merely because of input.
/// Call callback after recording this frame's field actions and events.
pub struct RecordingScene {
    actions: Box<ActionRecorder>,
    writer: Box<ScriptWriter>,
    closed: bool,
}
impl RecordingScene {
    /// Only starts an admitted event with the native start type. The owner
    /// supplies the complete snapshot after admission; input cannot start it.
    pub fn begin_admitted(bank: &mut SceneBank, scene: NativeScene, face: u8,
        admission: EventAdmission) -> Option<Self> {
        let EventAdmission::Start { start_type } = admission else { return None; };
        if scene.start_type() != start_type { return None; }
        Self::begin(bank, scene, face)
    }
    pub fn begin(bank:&mut SceneBank,scene:NativeScene,face:u8)->Option<Self> {
        if !matches!(scene.start_type(),1|2) {return None;}
        let mut actions=Box::new(ActionRecorder::new(face)?);
        let mut writer=Box::new(ScriptWriter::default());
        actions.flush(&mut writer);
        bank.begin(scene);bank.update_script(writer.bytes());
        Some(Self {actions,writer,closed:false})
    }
    pub fn state(&self)->u8 {if self.closed {0}else{1}}
    pub fn has_wild_record(&self)->bool {!self.closed && self.writer.has_wild_record()}
    pub fn clear_wild_record(&mut self) {self.writer.clear_wild_record();}
    pub fn actions_mut(&mut self)->Option<&mut ActionRecorder> {(!self.closed).then_some(&mut self.actions)}
    pub fn record_wild_battle(&mut self,bank:&mut SceneBank,defeated_species:u16,caught_species:u16,map_section:u8)->bool {
        if self.closed {return false;}
        if !self.writer.has_wild_record() && self.actions.state()==RecordingState::Stopped {return false;}
        let ok=self.writer.record_wild_battle(self.actions.actions().len() as u16,defeated_species,caught_species,map_section);
        bank.update_script(self.writer.bytes());
        ok
    }
    pub fn record_event(&mut self,bank:&mut SceneBank,id:u16,payload:&[u8])->bool {
        // SetQuestLogEvent must reconsider scene-start eligibility once action
        // playback stops; the field owner needs a fresh snapshot for that.
        if self.closed || self.actions.state()==RecordingState::Stopped {return false;}
        // Events use the current action index before the recording callback
        // flushes pending actions. Do not reorder them into an action-only log.
        let ok=self.writer.record_event(id,self.actions.actions().len() as u16,payload);
        bank.update_script(self.writer.bytes());
        // Leaving Safari (35 loc=36), using a field move (36), or using an
        // Escape Rope (4 item=85) disables step recording and immediately
        // finishes this scene (SetQuestLogEvent, quest_log_events.c:546,2048,2067).
        let is_escape_rope = id == firered_data::quest_log::USED_ITEM_EVENT
            && payload.len() >= 2
            && u16::from_le_bytes([payload[0], payload[1]]) == 85;
        if ok && ((id==firered_data::quest_log::DEPARTED_EVENT && payload.get(1)==Some(&36))
            || id == 36
            || is_escape_rope)
        {
            self.finish(bank);
        }
        ok
    }
    fn finish_deferred_trainer(&mut self, bank: &mut SceneBank, kind: TrainerEventKind,
        battle: firered_data::quest_log::TrainerBattle, deferred: &mut DeferredTrainerEvent) -> bool {
        let recorded = self.writer.record_trainer_battle(kind.id(), self.actions.actions.len() as u16, battle);
        // This path assigns RecordEvent's result directly to the native pointer.
        if !recorded { self.writer.clear_recording_pointer(); }
        let waited = self.writer.append(&Command::Action { header: 41, duration: 1, data: [0; 4] });
        // QL_RecordWait increments CurActionIdx without initializing that slot.
        // ResetActions prefilled it with duration FFFF/type SCENE_END/data zero;
        // TryRecordActionSequence's default serializes that sentinel as Input.
        // At 32 actions the script runs out before reading this extra slot.
        self.actions.actions.push(PlaybackAction { kind: PlaybackActionKind::Empty,
            duration: 0xffff, data: [0; 4] });
        deferred.clear(); // ResetDeferredLinkEvent precedes QL_FinishRecordingScene.
        let finished = self.actions.finish(&mut self.writer);
        bank.update_script(self.writer.bytes()); bank.end_scene(); self.closed = true;
        recorded && waited && finished
    }
    pub fn callback(&mut self,bank:&mut SceneBank,locked:bool) {
        if self.closed {return;}
        self.actions.tick(locked);
        if !self.actions.flush(&mut self.writer) {
            // QLogCB_Recording always calls RecordSceneEnd and advances the
            // scene cursor after TryRecordActionSequence returns false.
            self.writer.append(&Command::Action {header:39,duration:0,data:[0;4]});
            self.closed=true;
            bank.update_script(self.writer.bytes());bank.end_scene();
        } else {bank.update_script(self.writer.bytes());}
    }
    pub fn finish(&mut self,bank:&mut SceneBank) {
        if self.closed {return;}
        self.actions.finish(&mut self.writer);
        bank.update_script(self.writer.bytes());bank.end_scene();self.closed=true;
    }
    pub fn cut(&mut self,bank:&mut SceneBank) {
        if self.closed {return;}
        let running=self.actions.state()!=RecordingState::Stopped;
        self.actions.cut(&mut self.writer);bank.update_script(self.writer.bytes());
        // Native Cut does not RecordSceneEnd when playback state was already
        // stopped, even if the recording callback has not run yet.
        if running {bank.end_scene();}
        self.closed=true;
    }
    /// QuestLog_ShouldEndSceneOnMapChange cuts recording in disabled maps.
    /// Playback's separate end-scene decision belongs to the playback owner.
    pub fn cut_on_map_change(&mut self, bank: &mut SceneBank, map: &str) {
        if EventPolicy::location_disabled(map) { self.cut(bank); }
    }
    pub fn save(&mut self,bank:&mut SceneBank) {self.cut(bank);bank.sort_for_save();}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackState {
    Stopped,
    Running,
    ActionEnd,
}
impl PlaybackState {
    pub fn native_code(self) -> u8 {
        match self {
            Self::Stopped => 0,
            Self::Running => 1,
            Self::ActionEnd => 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackActionKind {
    Movement,
    Graphics,
    Input,
    Empty,
    Wait,
    SceneEnd,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaybackAction {
    pub kind: PlaybackActionKind,
    pub duration: u16,
    pub data: [u8; 4],
}
impl Default for PlaybackAction {
    fn default() -> Self {
        // ReadQuestLogScriptFromSav1 zeroes all 32 actions before loading.
        Self {
            kind: PlaybackActionKind::Movement,
            duration: 0,
            data: [0; 4],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionError {
    TooManyActions,
    InvalidHeader,
    InvalidLocalId(u8),
}

#[derive(Debug, Clone)]
pub struct ActionPlayer {
    actions: [PlaybackAction; MAX_COMMANDS],
    cursor: usize,
    delay: u16,
    state: PlaybackState,
    field_input: [u8; 4],
    movement: [u8; OBJECT_SLOTS],
    graphics: [u8; OBJECT_SLOTS],
}
impl ActionPlayer {
    pub fn from_commands(commands: &[Command]) -> Result<Self, ActionError> {
        let mut actions = Vec::new();
        for command in commands {
            let Command::Action { duration, data, .. } = command else {
                continue;
            };
            let kind = match command.action_kind().ok_or(ActionError::InvalidHeader)? {
                ActionKind::Movement => PlaybackActionKind::Movement,
                ActionKind::Graphics => PlaybackActionKind::Graphics,
                ActionKind::Input => PlaybackActionKind::Input,
                ActionKind::Wait => PlaybackActionKind::Wait,
                ActionKind::SceneEnd => PlaybackActionKind::SceneEnd,
            };
            actions.push(PlaybackAction {
                kind,
                duration: *duration,
                data: *data,
            });
        }
        Self::new(&actions)
    }

    pub fn new(actions: &[PlaybackAction]) -> Result<Self, ActionError> {
        if actions.len() > MAX_COMMANDS {
            return Err(ActionError::TooManyActions);
        }
        for action in actions {
            if matches!(
                action.kind,
                PlaybackActionKind::Movement | PlaybackActionKind::Graphics
            ) && usize::from(action.data[0]) >= OBJECT_SLOTS
            {
                return Err(ActionError::InvalidLocalId(action.data[0]));
            }
        }
        let mut buffer = [PlaybackAction::default(); MAX_COMMANDS];
        buffer[..actions.len()].copy_from_slice(actions);
        let mut movement = [NONE; OBJECT_SLOTS];
        // ResetActions queues the first action's raw movement byte for player
        // slot zero, before the first runner tick. It does not advance cursor.
        movement[0] = buffer[0].data[3];
        Ok(Self {
            actions: buffer,
            cursor: 0,
            delay: buffer[0].duration,
            state: PlaybackState::Running,
            field_input: [0; 4],
            movement,
            graphics: [NONE; OBJECT_SLOTS],
        })
    }
    pub fn state(&self) -> PlaybackState {
        self.state
    }
    pub fn cursor(&self) -> usize {
        self.cursor
    }
    pub fn delay(&self) -> u16 {
        self.delay
    }
    pub fn field_input(&self) -> [u8; 4] {
        self.field_input
    }
    /// `FieldClearPlayerInput(&gQuestLogFieldInput)` at the playback CB1 tail.
    pub(crate) fn clear_field_input(&mut self) {
        self.field_input = [0; 4];
    }
    /// Scene skipping and the playback owner stop the action runner directly.
    pub(crate) fn stop(&mut self) {
        self.state = PlaybackState::Stopped;
    }
    /// QL_AvoidDisplay assigns ACTION_END even if actions already stopped.
    pub(crate) fn pause_for_aborted_display(&mut self) {
        self.state = PlaybackState::ActionEnd;
    }
    pub fn take_movement(&mut self, local_id: u8) -> Option<u8> {
        let value = self.movement.get_mut(usize::from(local_id))?;
        let old = std::mem::replace(value, NONE);
        (old != NONE).then_some(old)
    }
    pub fn take_graphics(&mut self, local_id: u8) -> Option<u8> {
        let value = self.graphics.get_mut(usize::from(local_id))?;
        let old = std::mem::replace(value, NONE);
        (old != NONE).then_some(old)
    }
    /// TogglePlaybackStateForOverworldLock / escalator transition gating.
    pub fn set_transition_pause(&mut self, paused: bool) {
        match (paused, self.state) {
            (true, PlaybackState::Running) => self.state = PlaybackState::ActionEnd,
            (false, PlaybackState::ActionEnd) => self.state = PlaybackState::Running,
            _ => {}
        }
    }
    pub fn tick(&mut self, field_controls_locked: bool) {
        if self.state != PlaybackState::Running {
            return;
        }
        if self.cursor >= MAX_COMMANDS {
            self.state = PlaybackState::Stopped;
            return;
        }
        if field_controls_locked {
            return;
        }
        if self.delay != 0 {
            self.delay -= 1;
            return;
        }
        loop {
            let action = self.actions[self.cursor];
            match action.kind {
                PlaybackActionKind::Movement => {
                    self.movement[usize::from(action.data[0])] = action.data[3]
                }
                PlaybackActionKind::Graphics => {
                    self.graphics[usize::from(action.data[0])] = action.data[3]
                }
                PlaybackActionKind::Input => self.field_input = action.data,
                PlaybackActionKind::Empty => self.state = PlaybackState::ActionEnd,
                PlaybackActionKind::Wait => {}
                PlaybackActionKind::SceneEnd => self.state = PlaybackState::Stopped,
            }
            if self.state == PlaybackState::Stopped {
                break;
            }
            self.cursor += 1;
            if self.cursor >= MAX_COMMANDS {
                self.state = PlaybackState::Stopped;
                break;
            }
            self.delay = self.actions[self.cursor].duration;
            // The 0xffff exception applies only within this same-frame chain;
            // if it is the initial delay, native code counts it down normally.
            if self.state == PlaybackState::ActionEnd || !matches!(self.delay, 0 | 0xffff) {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use firered_data::quest_log::{decode_script, NativeScene};
    #[test]
    fn recorder_matches_original_cpu_action_buffer_and_phase_state() {
        let csv = include_str!("../../../docs/regression-quest-log-actions-rom/phases.csv");
        let fixtures: [&[u8];15] = [
            include_bytes!("../../../docs/regression-quest-log-actions-rom/00-actions.bin"),
            include_bytes!("../../../docs/regression-quest-log-actions-rom/01-actions.bin"),
            include_bytes!("../../../docs/regression-quest-log-actions-rom/02-actions.bin"),
            include_bytes!("../../../docs/regression-quest-log-actions-rom/03-actions.bin"),
            include_bytes!("../../../docs/regression-quest-log-actions-rom/04-actions.bin"),
            include_bytes!("../../../docs/regression-quest-log-actions-rom/05-actions.bin"),
            include_bytes!("../../../docs/regression-quest-log-actions-rom/06-actions.bin"),
            include_bytes!("../../../docs/regression-quest-log-actions-rom/07-actions.bin"),
            include_bytes!("../../../docs/regression-quest-log-actions-rom/08-actions.bin"),
            include_bytes!("../../../docs/regression-quest-log-actions-rom/09-actions.bin"),
            include_bytes!("../../../docs/regression-quest-log-actions-rom/10-actions.bin"),
            include_bytes!("../../../docs/regression-quest-log-actions-rom/11-actions.bin"),
            include_bytes!("../../../docs/regression-quest-log-actions-rom/12-actions.bin"),
            include_bytes!("../../../docs/regression-quest-log-actions-rom/13-actions.bin"),
            include_bytes!("../../../docs/regression-quest-log-actions-rom/14-actions.bin"),
        ];
        let mut recorder=ActionRecorder::new(0).unwrap();
        let mut phase=0;
        let mut check=|r:&ActionRecorder| {
            let fields:Vec<_>=csv.lines().nth(phase+1).unwrap().split(',').collect();
            assert_eq!(r.actions().len(),fields[2].parse::<usize>().unwrap(),"{}",fields[1]);
            assert_eq!(r.delay(),fields[3].parse::<u16>().unwrap(),"{}",fields[1]);
            assert_eq!(r.state().native_code(),fields[4].parse::<u8>().unwrap(),"{}",fields[1]);
            for (index,action) in r.actions().iter().enumerate() {
                let native=&fixtures[phase][index*8..index*8+8];
                assert_eq!(action.data,&native[..4],"{} action {}",fields[1],index);
                assert_eq!(action.duration,u16::from_le_bytes([native[4],native[5]]),"{} action {}",fields[1],index);
                let kind=match action.kind {PlaybackActionKind::Movement=>0,PlaybackActionKind::Graphics=>1,
                    PlaybackActionKind::Input=>2,PlaybackActionKind::Empty=>3,PlaybackActionKind::Wait=>254,PlaybackActionKind::SceneEnd=>255};
                assert_eq!(kind,native[6],"{} action {}",fields[1],index);
            }
            phase+=1;
        };
        check(&recorder);
        for _ in 0..3 {recorder.tick(false);} check(&recorder);
        recorder.record_player_step(0,false);check(&recorder);
        recorder.record_player_step(2,false);check(&recorder);
        recorder.tick(true);check(&recorder);
        recorder.record_player_step(3,true);check(&recorder);
        recorder.record_npc_step(1,0,3,16,true);check(&recorder);
        recorder.record_input(u32::MAX,true);check(&recorder);
        recorder.record_player_step_with_duration(0,7);check(&recorder);
        recorder.record_graphics(2,0);check(&recorder);
        recorder.tick(false);check(&recorder);
        recorder.record_npc_step(1,0,3,16,false);check(&recorder);
        recorder.record_player_step(16,false);recorder.record_player_step(16,false);check(&recorder);
        while recorder.actions().len()<32 {recorder.record_input(u32::MAX,false);}check(&recorder);
        recorder.tick(false);check(&recorder);
        assert_eq!(phase,15);
    }

    #[test]
    fn recorder_reconstructs_native_pallet_script_bytes() {
        let scene = NativeScene::from_bytes(include_bytes!(
            "../../../docs/regression-quest-log-rom/pallet_scene.bin"
        ))
        .unwrap();
        let mut recorder = ActionRecorder::new(0).unwrap();
        let mut writer = ScriptWriter::default();
        assert!(recorder.flush(&mut writer));
        assert!(writer.append(&Command::Event {
            header: 35,
            action_index: 2,
            payloads: vec![vec![88, 0]]
        }));
        assert!(recorder.record_npc_step(1, 0, 3, 1, false));
        for (delay, movement) in [
            (13, 2),
            (127, 16),
            (16, 0),
            (31, 18),
            (16, 2),
            (127, 2),
            (31, 16),
            (16, 0),
            (63, 0),
            (31, 0),
            (63, 2),
        ] {
            for _ in 0..delay {
                recorder.tick(false);
            }
            assert!(recorder.record_npc_step(2, 0, 3, movement, false));
        }
        assert!(recorder.flush(&mut writer));
        assert_eq!(writer.cursor(), 118);
        assert_eq!(writer.bytes().as_slice(), scene.script());
        // Flushing the same prefix twice cannot duplicate it.
        assert!(recorder.flush(&mut writer));
        assert_eq!(writer.cursor(), 118);
    }
    #[test]
    fn recording_filters_input_and_keeps_native_lock_delay_rules() {
        let mut r = ActionRecorder::new(1).unwrap();
        for _ in 0..5 {
            r.tick(false);
        }
        for _ in 0..5 {
            r.tick(true);
        }
        assert_eq!(r.delay(), 5);
        assert!(r.record_input(0xffffffff, true));
        assert_eq!(
            r.actions()[2],
            action(PlaybackActionKind::Input, 5, [0xf3, 0, 0xff, 0])
        );
        assert_eq!(r.delay(), 1);
        assert!(!r.record_player_step(16, true));
        assert!(r.record_player_step_with_duration(16, 7));
        assert_eq!(r.actions()[3].duration, 1);
        assert_eq!(r.delay(), 7);
        assert!(r.record_graphics(2, 0));
        assert_eq!(r.actions()[4].duration, 7);
    }
    #[test]
    fn faces_deduplicate_but_repeated_walking_and_explicit_durations_do_not() {
        let mut r = ActionRecorder::new(0).unwrap();
        assert!(!r.record_player_step(0, false));
        assert!(r.record_player_step(1, false));
        assert!(!r.record_player_step(1, false));
        assert!(r.record_player_step_with_duration(1, 0));
        assert!(r.record_player_step(16, false));
        assert!(r.record_player_step(16, false));
        assert_eq!(r.actions().len(), 6);
    }
    #[test]
    fn escalator_no_delay_and_cut_vs_finish_match_native_stream_shape() {
        let mut r = ActionRecorder::new(3).unwrap();
        r.tick(false);
        r.escalator_out();
        assert_eq!(r.state().native_code(), 4);
        for _ in 0..20 {
            r.tick(false);
        }
        assert_eq!(r.delay(), 0);
        r.escalator_in();
        r.tick(false);
        let mut writer = ScriptWriter::default();
        assert!(r.cut(&mut writer));
        let parsed = decode_script(&writer.bytes()[..writer.cursor()]);
        assert_eq!(
            parsed.commands[2],
            Command::Action {
                header: 0,
                duration: 1,
                data: [0; 4]
            },
            "Empty is serialized as Input"
        );
        assert_eq!(
            parsed.commands[3],
            Command::Action {
                header: 41,
                duration: 1,
                data: [0; 4]
            }
        );
        assert_eq!(parsed.commands[4].action_kind(), Some(ActionKind::SceneEnd));
        let saved = writer.cursor();
        assert!(r.cut(&mut writer));
        assert_eq!(writer.cursor(), saved);
        let mut plain = ActionRecorder::new(0).unwrap();
        let mut out = ScriptWriter::default();
        assert!(plain.finish(&mut out));
        assert_eq!(out.cursor(), 18);
        assert!(plain.finish(&mut out));
        assert_eq!(out.cursor(), 18);
    }
    #[test]
    fn record_capacity_stop_and_u16_idle_delay_wrap_follow_native_counter() {
        let mut r = ActionRecorder::new(0).unwrap();
        r.delay = 0xffff;
        r.tick(false);
        assert_eq!(r.delay(), 0);
        for _ in 0..30 {
            assert!(r.record_input(0, false));
        }
        assert!(!r.record_input(0, false));
        assert_eq!(r.state(), RecordingState::Recording);
        r.tick(true);
        assert_eq!(r.state(), RecordingState::Recording);
        r.tick(false);
        assert_eq!(r.state(), RecordingState::Stopped);
        let mut writer = ScriptWriter::default();
        assert!(!r.flush(&mut writer));
        assert_eq!(writer.cursor(), 256);
        assert!(writer.failed(), "no room for auto SceneEnd");
    }
    fn event_context() -> EventContext<'static> {
        EventContext { map: "PalletTown", playback: false, actions_stopped: true,
            game_clear: false, can_link_with_rs: false, link_active: false,
            union_room: false, wild_record_present: false }
    }
    fn event(id: u16) -> EventRequest { EventRequest { id, ..Default::default() } }

    #[test]
    fn event_policy_native_progression_applies_only_when_starting_a_scene() {
        for id in [3, 4, 5, 6, 7, 8, 9, 10, 11, 22, 25, 26, 31, 36] {
            let mut policy = EventPolicy::default();
            assert_eq!(policy.admit(event_context(), event(id)), EventAdmission::Ignore, "id {id}");
            let mut running = event_context(); running.actions_stopped = false;
            assert_eq!(policy.admit(running, event(id)), EventAdmission::Record, "running id {id}");
        }
        let mut postgame = event_context(); postgame.game_clear = true;
        assert_eq!(EventPolicy::default().admit(postgame, event(31)), EventAdmission::Start { start_type: 1 });
        assert_eq!(EventPolicy::default().admit(postgame, event(4)), EventAdmission::Ignore,
            "Hall of Fame alone does not enable RS-gated item events");
        postgame.can_link_with_rs = true;
        assert_eq!(EventPolicy::default().admit(postgame, event(4)), EventAdmission::Start { start_type: 1 });
        postgame.actions_stopped = false;
        assert_eq!(EventPolicy::default().admit(postgame, event(40)), EventAdmission::Ignore);
        postgame.actions_stopped = true;
        assert_eq!(EventPolicy::default().admit(postgame, event(40)), EventAdmission::Start { start_type: 1 });
    }

    #[test]
    fn event_policy_native_trainer_defer_precedes_party_start_filter() {
        assert_eq!(EventPolicy::default().admit(event_context(), event(34)), EventAdmission::DiscardDeferredTrainer,
            "ordinary pre-clear battle clears the old deferred slot without queuing a new one");
        for class in [81, 83, 89, 90] {
            let request = EventRequest { trainer_class: class, ..event(34) };
            assert_eq!(EventPolicy::default().admit(event_context(), request), EventAdmission::DeferTrainer);
        }
        for id in [30, 32, 33] {
            assert_eq!(EventPolicy::default().admit(event_context(), event(id)), EventAdmission::DeferTrainer);
        }
        let mut running = event_context(); running.actions_stopped = false;
        assert_eq!(EventPolicy::default().admit(running, event(34)), EventAdmission::DeferTrainer);
        let mut cleared = event_context(); cleared.game_clear = true;
        assert_eq!(EventPolicy::default().admit(cleared, event(34)), EventAdmission::DeferTrainer);
    }

    #[test]
    fn event_policy_native_location_link_and_species_order() {
        for map in ["TrainerTower_1F", "TrainerTower_8F", "TrainerTower_Roof", "TrainerTower_Lobby",
            "TrainerTower_Elevator", "SaffronCity_PokemonTrainerFanClub", "SevenIsland_House_Room1",
            "SevenIsland_House_Room2", "RocketHideout_Elevator", "SilphCo_Elevator", "CeladonCity_DepartmentStore_Elevator"] {
            let mut context = event_context(); context.map = map;
            assert_eq!(EventPolicy::default().admit(context, event(12)), EventAdmission::Ignore, "{map}");
        }
        assert!(!EventPolicy::location_disabled("SevenIsland_TrainerTower"));
        assert!(!EventPolicy::location_disabled("VermilionCity_PokemonFanClub"));
        let mut context = event_context(); context.link_active = true;
        assert_eq!(EventPolicy::default().admit(context, event(12)), EventAdmission::DeferLink);
        assert_eq!(EventPolicy::default().admit(context, event(30)), EventAdmission::Ignore);
        context.link_active = false; context.union_room = true;
        assert_eq!(EventPolicy::default().admit(context, event(19)), EventAdmission::DeferLink);
        assert_eq!(EventPolicy::default().admit(context, event(40)), EventAdmission::Ignore);
        context.union_room = false; context.game_clear = true;
        for species in [143, 144, 145, 146, 150, 249, 250, 410] {
            for wild_species in [[species, 0], [0, species]] {
                assert_eq!(EventPolicy::default().admit(context, EventRequest { wild_species, ..event(31) }), EventAdmission::Ignore);
            }
        }
        assert_eq!(EventPolicy::default().admit(context, EventRequest { wild_species: [243, 0], ..event(31) }),
            EventAdmission::Start { start_type: 1 }, "roaming legendary species are not in the static exclusion list");
    }

    #[test]
    fn event_policy_native_departure_history_and_enable_steps_order() {
        let mut p = EventPolicy::default(); let c = event_context();
        let corner = EventRequest { departure_location: 32, ..event(35) };
        assert_eq!(p.admit(c, corner), EventAdmission::Ignore);
        p.played_slots();
        assert_eq!(p.admit(c, corner), EventAdmission::Start { start_type: 2 });
        p.played_slots();
        assert_eq!(p.admit(c, corner), EventAdmission::Ignore, "duplicate departure still consumes slots flag");
        assert_eq!(p.admit(c, event(40)), EventAdmission::Start { start_type: 1 });
        assert_eq!(p.admit(c, corner), EventAdmission::Ignore, "slots flag was consumed before duplicate check");
        let home = EventRequest { departure_location: 0, ..event(35) };
        assert_eq!(p.admit(c, home), EventAdmission::Start { start_type: 2 });
        p.disable_until_depart();
        assert_eq!(p.admit(c, home), EventAdmission::Ignore);
        assert_eq!(p.admit(c, home), EventAdmission::Ignore, "skipped depart does not alter last location");
        p.disable_until_depart(); let mut playback = c; playback.playback = true;
        assert_eq!(p.admit(playback, event(40)), EventAdmission::Ignore);
        p.reset_departure();
        assert_eq!(p.admit(c, home), EventAdmission::Start { start_type: 2 }, "playback rejection still enables recording steps");
        let mut running = c; running.actions_stopped = false;
        p.admit(running, event(37));
        assert_eq!(p.admit(c, home), EventAdmission::Ignore, "running events do not reset departure-start history");
    }

    #[test]
    fn event_policy_admitted_owner_requires_native_start_type_and_keeps_rejected_bank() {
        let mut bank = SceneBank::default(); let original = bank.clone();
        let normal = NativeScene::from_bytes({
            let mut bytes = recording_fixture().bytes().to_vec(); bytes[0] = 1; bytes
        }.as_slice()).unwrap();
        for admission in [EventAdmission::Ignore, EventAdmission::Record, EventAdmission::DeferLink,
            EventAdmission::DeferTrainer, EventAdmission::DiscardDeferredTrainer, EventAdmission::Start { start_type: 2 }] {
            assert!(RecordingScene::begin_admitted(&mut bank, normal.clone(), 0, admission).is_none());
            assert_eq!(bank, original);
        }
        let admission = EventPolicy::default().admit(event_context(), event(40));
        let mut recording = RecordingScene::begin_admitted(&mut bank, normal, 0, admission).unwrap();
        assert!(recording.record_event(&mut bank, 40, &[1, 0, 2, 0]));
        recording.save(&mut bank);
        assert_eq!(bank.scenes()[0].start_type(), 1);
        assert_eq!(bank.next_scene(), 1);
    }

    #[test]
    fn event_policy_warp_scene_and_disabled_map_cut_use_recording_owner() {
        let mut bank = SceneBank::default(); let mut policy = EventPolicy::default();
        let admission = policy.admit(event_context(), EventRequest { departure_location: 19, ..event(35) });
        let mut snapshot = recording_fixture().snapshot(); snapshot.start_type = 2;
        let scene = NativeScene::capture(&snapshot);
        let mut recording = RecordingScene::begin_admitted(&mut bank, scene.clone(), 0, admission).unwrap();
        assert!(recording.record_event(&mut bank, 35, &[9, 19]));
        recording.cut_on_map_change(&mut bank, "SevenIsland_TrainerTower");
        assert_eq!(recording.state(), 1); assert_eq!(bank.next_scene(), 0);
        recording.cut_on_map_change(&mut bank, "TrainerTower_Lobby");
        assert_eq!(recording.state(), 0); assert_eq!(bank.next_scene(), 1);
        recording.cut_on_map_change(&mut bank, "TrainerTower_1F");
        assert_eq!(bank.next_scene(), 1);
        assert_eq!(bank.scenes()[0].start_type(), 2);
        assert_eq!(&bank.scenes()[0].bytes()[..0x568], &scene.bytes()[..0x568]);
        let commands = firered_data::quest_log::decode_script(&bank.scenes()[0].script()[..recording.writer.cursor()]).commands;
        assert!(matches!(commands.last(), Some(Command::Action { header: 39, .. })),
            "disabled-map cut finishes the actual native action script");
    }

    fn trainer_event_fixture() -> firered_data::quest_log::TrainerBattle {
        firered_data::quest_log::TrainerBattle { trainer_id: 0x1234, species_opponent: 150,
            species_player: 6, hp_fraction: 2, map_section: 88 }
    }
    fn normal_recording_fixture() -> NativeScene {
        let mut snapshot = recording_fixture().snapshot(); snapshot.start_type = 1;
        NativeScene::capture(&snapshot)
    }

    #[test]
    fn deferred_trainer_native_copy_replacement_discard_and_early_rejection() {
        let mut policy = EventPolicy::default(); let mut pending = DeferredTrainerEvent::default();
        let mut battle = trainer_event_fixture();
        assert_eq!(pending.defer(&mut policy, event_context(), TrainerEventKind::Trainer, 83, battle), EventAdmission::DeferTrainer);
        battle.species_opponent = 25;
        assert_eq!(pending.pending().unwrap().1.species_opponent, 150, "native memcpy owns event data");
        let mut blocked = event_context(); blocked.map = "TrainerTower_1F";
        assert_eq!(pending.defer(&mut policy, blocked, TrainerEventKind::Champion, 90, battle), EventAdmission::Ignore);
        assert_eq!(pending.pending().unwrap().0, TrainerEventKind::Trainer);
        assert_eq!(pending.defer(&mut policy, event_context(), TrainerEventKind::GymLeader, 0, battle), EventAdmission::DeferTrainer);
        assert_eq!(pending.pending(), Some((TrainerEventKind::GymLeader, battle)));
        assert_eq!(pending.defer(&mut policy, event_context(), TrainerEventKind::Trainer, 0, battle), EventAdmission::DiscardDeferredTrainer);
        assert!(pending.pending().is_none());
    }

    #[test]
    fn deferred_trainer_battle_end_starts_fresh_snapshot_and_writes_native_sequence() {
        for kind in [TrainerEventKind::GymLeader, TrainerEventKind::EliteFour,
            TrainerEventKind::Champion, TrainerEventKind::Trainer] {
            let mut policy = EventPolicy::default(); let mut pending = DeferredTrainerEvent::default();
            pending.defer(&mut policy, event_context(), kind, 83, trainer_event_fixture());
            let mut bank = SceneBank::default(); let original = bank.clone(); let mut active = None;
            assert_eq!(pending.end_battle(&mut bank, &mut active, &mut policy, || None), DeferredBattleResult::NeedsSnapshot);
            assert_eq!(bank, original); assert!(pending.pending().is_some());
            let scene = normal_recording_fixture();
            assert_eq!(pending.end_battle(&mut bank, &mut active, &mut policy, || Some((scene.clone(), 0))), DeferredBattleResult::Recorded);
            assert!(pending.pending().is_none()); assert_eq!(active.as_ref().unwrap().state(), 0);
            assert_eq!(bank.next_scene(), 1);
            assert_eq!(&bank.scenes()[0].bytes()[..0x568], &scene.bytes()[..0x568]);
            let script = bank.scenes()[0].script();
            let mut expected = vec![2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
            if kind == TrainerEventKind::Champion {
                expected.extend([33, 32, 2, 0, 150, 0, 6, 0, 2, 0]);
            } else {
                expected.extend([kind.id() as u8, 0, 2, 0, 150, 0, 6, 0, 0x34, 0x12, 88, 2]);
            }
            expected.extend([41, 0, 1, 0, 0, 0, 255, 255, 0, 0, 0, 0, 39, 0]);
            assert_eq!(&script[..expected.len()], expected, "event/Wait1/uninitialized sentinel/SceneEnd source order for {kind:?}");
            assert_eq!(pending.end_battle(&mut bank, &mut active, &mut policy, || panic!("no event")), DeferredBattleResult::Empty);
        }
    }

    #[test]
    fn deferred_trainer_existing_scene_writes_wait_before_pending_actions_without_snapshot() {
        let mut policy = EventPolicy::default(); let mut pending = DeferredTrainerEvent::default();
        let mut context = event_context(); context.actions_stopped = false;
        pending.defer(&mut policy, context, TrainerEventKind::Trainer, 0, trainer_event_fixture());
        let scene = normal_recording_fixture(); let mut bank = SceneBank::default();
        let mut active = Some(RecordingScene::begin(&mut bank, scene.clone(), 0).unwrap());
        assert!(active.as_mut().unwrap().actions_mut().unwrap().record_input(0x41, false));
        assert_eq!(pending.end_battle(&mut bank, &mut active, &mut policy, || panic!("running recording must use original snapshot")), DeferredBattleResult::Recorded);
        let commands = firered_data::quest_log::decode_script(&bank.scenes()[0].script()[..active.as_ref().unwrap().writer.cursor()]).commands;
        assert!(matches!(&commands[2], Command::Event { header: 34, action_index: 3, .. }));
        assert_eq!(commands[3], Command::Action { header: 41, duration: 1, data: [0; 4] });
        assert_eq!(commands[4], Command::Action { header: 0, duration: 0, data: [0x41, 0, 0, 0] });
        assert_eq!(commands[5], Command::Action { header: 0, duration: 0xffff, data: [0; 4] });
        assert!(matches!(commands[6], Command::Action { header: 39, .. }));
        assert_eq!(&bank.scenes()[0].bytes()[..0x568], &scene.bytes()[..0x568]);
        assert_eq!(bank.next_scene(), 1);
    }

    #[test]
    fn deferred_trainer_overflow_nulls_pointer_but_advances_and_consumes_event() {
        let mut bank = SceneBank::default(); let mut policy = EventPolicy::default();
        let mut pending = DeferredTrainerEvent::default(); let mut context = event_context(); context.actions_stopped = false;
        pending.defer(&mut policy, context, TrainerEventKind::Trainer, 0, trainer_event_fixture());
        let mut active = Some(RecordingScene::begin(&mut bank, normal_recording_fixture(), 0).unwrap());
        let r = active.as_mut().unwrap();
        for _ in 0..117 { assert!(r.writer.append(&Command::Action { header: 39, duration: 0, data: [0; 4] })); }
        assert_eq!(r.writer.cursor(), 250); let before = *r.writer.bytes();
        assert_eq!(pending.end_battle(&mut bank, &mut active, &mut policy, || panic!("running")), DeferredBattleResult::Overflow);
        assert_eq!(bank.scenes()[0].script(), &before);
        assert_eq!(active.as_ref().unwrap().writer.cursor(), 250);
        assert!(active.as_ref().unwrap().writer.failed());
        assert_eq!(bank.next_scene(), 1); assert!(pending.pending().is_none());
        assert_eq!(pending.end_battle(&mut bank, &mut active, &mut policy, || panic!("already consumed")), DeferredBattleResult::Empty);
        assert_eq!(bank.next_scene(), 1);
    }

    #[test]
    fn deferred_trainer_full_action_buffer_runs_out_before_extra_wait_cursor_slot() {
        let mut bank = SceneBank::default(); let mut policy = EventPolicy::default();
        let mut pending = DeferredTrainerEvent::default(); let mut context = event_context(); context.actions_stopped = false;
        pending.defer(&mut policy, context, TrainerEventKind::Trainer, 0, trainer_event_fixture());
        let mut active = Some(RecordingScene::begin(&mut bank, normal_recording_fixture(), 0).unwrap());
        for _ in 0..30 { assert!(active.as_mut().unwrap().actions_mut().unwrap().record_input(0x41, false)); }
        assert_eq!(active.as_ref().unwrap().actions.actions.len(), 32);
        assert_eq!(pending.end_battle(&mut bank, &mut active, &mut policy, || panic!("running")), DeferredBattleResult::Overflow);
        let r = active.as_ref().unwrap();
        assert_eq!(r.writer.cursor(), 256);
        assert_eq!(r.actions.flushed, 2, "native failed flush retains sRecordSequenceStartIdx, as verified in ROM CPU trace");
        assert_eq!(bank.next_scene(), 1);
        let commands = firered_data::quest_log::decode_script(bank.scenes()[0].script()).commands;
        assert_eq!(commands.len(), 32);
        assert!(matches!(&commands[2], Command::Event { header: 34, action_index: 32, .. }));
        assert_eq!(commands[3], Command::Action { header: 41, duration: 1, data: [0; 4] });
        assert!(!commands.iter().any(|c| matches!(c, Command::Action { header: 39, .. })),
            "NULL after pending-action overflow prevents SceneEnd");
    }

    #[test]
    fn deferred_trainer_closed_recording_captures_battle_end_snapshot_in_next_slot() {
        let mut bank = SceneBank::default(); let mut policy = EventPolicy::default();
        let mut active = Some(RecordingScene::begin(&mut bank, normal_recording_fixture(), 0).unwrap());
        active.as_mut().unwrap().finish(&mut bank);
        let previous = bank.scenes()[0].clone();
        let mut pending = DeferredTrainerEvent::default();
        pending.defer(&mut policy, event_context(), TrainerEventKind::Champion, 90, trainer_event_fixture());
        let mut fresh = normal_recording_fixture().snapshot(); fresh.vars[17] = 0x1234;
        let fresh = NativeScene::capture(&fresh);
        assert_eq!(pending.end_battle(&mut bank, &mut active, &mut policy, || Some((fresh.clone(), 2))), DeferredBattleResult::Recorded);
        assert_eq!(bank.next_scene(), 2); assert_eq!(bank.scenes()[0], previous);
        assert_eq!(&bank.scenes()[1].bytes()[..0x568], &fresh.bytes()[..0x568]);
        assert_eq!(&bank.scenes()[1].script()[..8], &[2, 0, 0, 0, 0, 0, 0, 2],
            "new face comes from battle-end state rather than the old scene");
    }

    #[test]
    fn deferred_trainer_scripts_and_flush_starts_match_retail_cpu_fixtures() {
        let cases: &[(&str, TrainerEventKind, &[u8])] = &[
            ("gym", TrainerEventKind::GymLeader, include_bytes!("../../../docs/regression-quest-log-deferred-rom/gym-script.bin")),
            ("elite_four", TrainerEventKind::EliteFour, include_bytes!("../../../docs/regression-quest-log-deferred-rom/elite_four-script.bin")),
            ("champion", TrainerEventKind::Champion, include_bytes!("../../../docs/regression-quest-log-deferred-rom/champion-script.bin")),
            ("trainer", TrainerEventKind::Trainer, include_bytes!("../../../docs/regression-quest-log-deferred-rom/trainer-script.bin")),
            ("pending_input", TrainerEventKind::Trainer, include_bytes!("../../../docs/regression-quest-log-deferred-rom/pending_input-script.bin")),
            ("stopped", TrainerEventKind::Trainer, include_bytes!("../../../docs/regression-quest-log-deferred-rom/stopped-script.bin")),
            ("overflow", TrainerEventKind::Trainer, include_bytes!("../../../docs/regression-quest-log-deferred-rom/overflow-script.bin")),
            ("full_actions", TrainerEventKind::Trainer, include_bytes!("../../../docs/regression-quest-log-deferred-rom/full_actions-script.bin")),
        ];
        for &(name, kind, native) in cases {
            let mut bank = SceneBank::default(); let mut policy = EventPolicy::default();
            let mut active = Some(RecordingScene::begin(&mut bank, normal_recording_fixture(), 0).unwrap());
            let mut context = event_context(); context.actions_stopped = false;
            let mut pending = DeferredTrainerEvent::default();
            pending.defer(&mut policy, context, kind, 0, trainer_event_fixture());
            let r = active.as_mut().unwrap();
            let input_count = if name == "pending_input" { 1 } else if name == "full_actions" { 30 } else { 0 };
            for _ in 0..input_count { assert!(r.actions.record_input(0x41, false)); }
            if name == "overflow" {
                for _ in 0..117 { assert!(r.writer.append(&Command::Action { header: 39, duration: 0, data: [0; 4] })); }
            }
            if name == "stopped" { r.actions.state = RecordingState::Stopped; }
            let mut fresh = normal_recording_fixture().snapshot(); fresh.vars[17] = 0x1234;
            let result = pending.end_battle(&mut bank, &mut active, &mut policy, || Some((NativeScene::capture(&fresh), 0)));
            let overflow = matches!(name, "overflow" | "full_actions");
            assert_eq!(result, if overflow { DeferredBattleResult::Overflow } else { DeferredBattleResult::Recorded });
            let r = active.as_ref().unwrap();
            assert_eq!(bank.scenes()[0].script(), native, "full 256B script: {name}");
            assert_eq!(r.actions.flushed, if overflow { 2 } else if name == "pending_input" { 4 } else { 3 },
                "native flush_start after failed/successful pass: {name}");
            assert_eq!(r.actions.actions.len(), if name == "full_actions" { 33 } else if name == "pending_input" { 4 } else { 3 });
            assert_eq!(r.writer.failed(), overflow); assert_eq!(r.state(), 0);
            assert_eq!(bank.next_scene(), 1); assert!(pending.pending().is_none());
            if name == "stopped" { assert_eq!(bank.scenes()[0].snapshot().vars[17], 0x1234); }
        }
    }

    fn recording_fixture() -> NativeScene {
        NativeScene::from_bytes(include_bytes!("../../../docs/regression-quest-log-rom/pallet_scene.bin")).unwrap()
    }
    #[test]
    fn scene_owner_preserves_snapshot_and_native_event_before_action_flush_order() {
        let snapshot=recording_fixture();let mut bank=SceneBank::default();
        let mut r=RecordingScene::begin(&mut bank,snapshot.clone(),0).unwrap();
        assert_eq!(r.state(),1);
        assert!(r.record_event(&mut bank,4,&[43,0,255,255,255,255]));
        r.actions_mut().unwrap().tick(false);
        assert!(r.actions_mut().unwrap().record_input(0x41,false));
        assert!(r.record_event(&mut bank,firered_data::quest_log::USED_CENTER_EVENT,&[]));
        r.callback(&mut bank,false);
        assert!(r.record_event(&mut bank,firered_data::quest_log::USED_CENTER_EVENT,&[]),"center repeat is suppressed even after callback");
        r.save(&mut bank);r.save(&mut bank);
        assert_eq!(r.state(),0);assert_eq!(bank.next_scene(),1);
        assert!(r.actions_mut().is_none());
        assert!(!r.record_event(&mut bank,4,&[43,0,255,255,255,255]));
        let scene=&bank.scenes()[0];
        assert_eq!(&scene.bytes()[..0x568],&snapshot.bytes()[..0x568],"recording only writes script; real fixture objects/flags/vars/templates remain byte-identical");
        let commands=decode_script(&scene.script()[..r.writer.cursor()]).commands;
        assert_eq!(commands.len(),7);
        assert!(matches!(&commands[2],Command::Event {header:4,action_index:2,..}));
        assert!(matches!(&commands[3],Command::Event {header:11,action_index:3,..}));
        assert_eq!(commands[4],Command::Action {header:0,duration:1,data:[0x41,0,0,0]});
        assert_eq!(commands[5],Command::Action {header:41,duration:1,data:[0;4]});
        assert_eq!(commands[6].action_kind(),Some(ActionKind::SceneEnd));
    }
    #[test]
    fn scene_owner_event_overflow_can_end_old_scene_and_restart_without_losing_snapshot() {
        let mut bank=SceneBank::default();let mut r=RecordingScene::begin(&mut bank,recording_fixture(),0).unwrap();
        for _ in 0..13 {
            assert!(r.record_event(&mut bank,4,&[43,0,255,255,255,255]));
            assert!(r.record_event(&mut bank,5,&[1,0,25,0]));
        }
        assert_eq!(r.writer.cursor(),250);
        assert!(!r.record_event(&mut bank,4,&[42,0,255,255,255,255]));
        assert!(!r.writer.failed(),"native event function leaves original recording pointer available");
        r.finish(&mut bank);r.finish(&mut bank);
        assert_eq!(r.writer.cursor(),252);assert_eq!(&bank.scenes()[0].script()[250..252],&[39,0]);
        assert_eq!(bank.next_scene(),1);
        let mut next=RecordingScene::begin(&mut bank,recording_fixture(),3).unwrap();
        assert!(next.record_event(&mut bank,4,&[42,0,255,255,255,255]));
        next.save(&mut bank);assert_eq!(bank.next_scene(),2);
        assert_eq!(bank.scenes()[0].script()[250],39);assert_eq!(bank.scenes()[1].script()[16],4);
    }
    #[test]
    fn scene_owner_callback_overflow_advances_once_and_save_keeps_four_latest() {
        let mut bank=SceneBank::default();
        let mut r=RecordingScene::begin(&mut bank,recording_fixture(),0).unwrap();
        for _ in 0..30 {assert!(r.actions_mut().unwrap().record_input(0,false));}
        r.callback(&mut bank,false);assert_eq!(r.state(),0);assert_eq!(bank.next_scene(),1);
        r.callback(&mut bank,false);r.finish(&mut bank);r.cut(&mut bank);
        assert_eq!(bank.next_scene(),1,"terminal callback/Finish/Cut cannot end scene again");
        for map in 1..=4 {
            let mut raw=*recording_fixture().bytes();raw[2]=map;
            let mut next=RecordingScene::begin(&mut bank,NativeScene::from_bytes(&raw).unwrap(),0).unwrap();
            next.finish(&mut bank);
        }
        bank.sort_for_save();
        assert_eq!(bank.scenes().each_ref().map(|s|s.map().1),[1,2,3,4]);assert_eq!(bank.next_scene(),0);
        let mut stopped_bank=SceneBank::default();
        let mut stopped=RecordingScene::begin(&mut stopped_bank,recording_fixture(),0).unwrap();
        for _ in 0..30 {stopped.actions_mut().unwrap().record_input(0,false);}
        stopped.actions_mut().unwrap().tick(false);
        assert!(!stopped.record_event(&mut stopped_bank,11,&[]),"stopped action state must re-enter the scene-start eligibility path");
        stopped.cut(&mut stopped_bank);
        assert_eq!(stopped_bank.next_scene(),0,"Cut guard skips advance when playback is already stopped");
        assert_eq!(stopped.writer.cursor(),16,"Cut must not flush pending actions behind its native stopped guard");
    }
    fn action(kind: PlaybackActionKind, duration: u16, data: [u8; 4]) -> PlaybackAction {
        PlaybackAction {
            kind,
            duration,
            data,
        }
    }
    #[test]
    fn retail_scene_actions_follow_source_derived_frame_boundaries() {
        let scene = NativeScene::from_bytes(include_bytes!(
            "../../../docs/regression-quest-log-rom/pallet_scene.bin"
        ))
        .unwrap();
        let mut player =
            ActionPlayer::from_commands(&decode_script(scene.script()).commands).unwrap();
        assert_eq!(player.take_movement(0), Some(0));
        assert_eq!(player.take_movement(0), None);
        let expected = [
            (15, 2),
            (143, 16),
            (160, 0),
            (192, 18),
            (209, 2),
            (337, 2),
            (369, 16),
            (386, 0),
            (450, 0),
            (482, 0),
            (546, 2),
        ];
        let mut observed = Vec::new();
        for frame in 1..=546 {
            player.tick(false);
            if frame == 1 {
                assert_eq!(player.take_movement(1), Some(1));
            }
            if let Some(movement) = player.take_movement(2) {
                observed.push((frame, movement));
            }
        }
        assert_eq!(observed, expected);
        // One event was filtered out, leaving 31 decoded actions. The native
        // cleared buffer's last Movement slot still executes, then stops at 32.
        assert_eq!(player.cursor(), 32);
        assert_eq!(player.state(), PlaybackState::Stopped);
        assert_eq!(player.take_movement(0), Some(0));
    }
    #[test]
    fn positive_delay_needs_next_tick_and_zero_actions_share_one_tick() {
        use PlaybackActionKind::*;
        let mut p = ActionPlayer::new(&[
            action(Movement, 2, [1, 0, 3, 16]),
            action(Input, 0, [0xf3, 0, 4, 0]),
            action(Graphics, 0, [0, 0, 3, 2]),
            action(SceneEnd, 0, [0; 4]),
        ])
        .unwrap();
        p.take_movement(0);
        p.tick(false);
        p.tick(false);
        assert_eq!(p.delay(), 0);
        assert_eq!(p.cursor(), 0);
        assert_eq!(p.take_movement(1), None);
        p.tick(false);
        assert_eq!(p.take_movement(1), Some(16));
        assert_eq!(p.take_graphics(0), Some(2));
        assert_eq!(p.field_input(), [0xf3, 0, 4, 0]);
        assert_eq!(p.cursor(), 3);
        assert_eq!(p.state().native_code(), 0);
    }
    #[test]
    fn locked_field_and_transition_pause_preserve_delay_and_input() {
        use PlaybackActionKind::*;
        let mut p = ActionPlayer::new(&[
            action(Input, 0, [0x81, 0, 2, 0]),
            action(Wait, 3, [0; 4]),
            action(SceneEnd, 0, [0; 4]),
        ])
        .unwrap();
        p.tick(false);
        assert_eq!(p.delay(), 3);
        for _ in 0..20 {
            p.tick(true);
        }
        p.set_transition_pause(true);
        for _ in 0..20 {
            p.tick(false);
        }
        assert_eq!(p.state().native_code(), 3);
        assert_eq!(p.cursor(), 1);
        assert_eq!(p.delay(), 3);
        assert_eq!(p.field_input(), [0x81, 0, 2, 0]);
        p.set_transition_pause(false);
        for _ in 0..3 {
            p.tick(false);
        }
        assert_eq!(p.state(), PlaybackState::Running);
        p.tick(false);
        assert_eq!(p.state(), PlaybackState::Stopped);
    }
    #[test]
    fn sentinel_delay_only_skips_inside_an_action_chain_and_empty_can_resume() {
        use PlaybackActionKind::*;
        let mut p = ActionPlayer::new(&[
            action(Input, 0, [1, 0, 0, 0]),
            action(Empty, 0xffff, [0; 4]),
            action(Input, 0, [2, 0, 0, 0]),
            action(SceneEnd, 0, [0; 4]),
        ])
        .unwrap();
        p.tick(false);
        assert_eq!(p.state(), PlaybackState::ActionEnd);
        assert_eq!(p.cursor(), 2);
        assert_eq!(p.field_input(), [1, 0, 0, 0]);
        p.set_transition_pause(false);
        p.tick(false);
        assert_eq!(p.field_input(), [2, 0, 0, 0]);
        assert_eq!(p.state(), PlaybackState::Stopped);
        let mut first = ActionPlayer::new(&[action(Wait, 0xffff, [0; 4])]).unwrap();
        first.tick(false);
        assert_eq!(first.delay(), 0xfffe);
        assert_eq!(first.cursor(), 0);
    }
    #[test]
    fn pending_slots_coalesce_and_invalid_local_ids_are_rejected() {
        use PlaybackActionKind::*;
        let mut p = ActionPlayer::new(&[
            action(Movement, 0, [2, 0, 3, 1]),
            action(Movement, 0, [2, 0, 3, 2]),
            action(SceneEnd, 0, [0; 4]),
        ])
        .unwrap();
        p.tick(false);
        assert_eq!(p.take_movement(2), Some(2));
        assert_eq!(p.take_movement(2), None);
        assert!(matches!(
            ActionPlayer::new(&[action(Movement, 0, [64, 0, 3, 1])]),
            Err(ActionError::InvalidLocalId(64))
        ));
        assert!(matches!(
            ActionPlayer::new(&[PlaybackAction::default(); 33]),
            Err(ActionError::TooManyActions)
        ));
    }

    #[test]
    fn high_template_ids_survive_recording_serialization_and_playback() {
        let mut recorder = ActionRecorder::new(0).unwrap();
        assert!(recorder.record_npc_step(32, 7, 3, 16, false));
        assert!(recorder.record_npc_step_with_duration(63, 7, 3, 18, 0));
        assert!(recorder.record_npc_step(63, 7, 3, 2, false));
        let recorded = recorder.actions().len();
        for id in [64, 255] {
            assert!(!recorder.record_npc_step(id, 7, 3, 1, false));
            assert!(!recorder.record_npc_step_with_duration(id, 7, 3, 1, 0));
        }
        assert_eq!(recorder.actions().len(), recorded);
        let mut writer = ScriptWriter::default();
        assert!(recorder.finish(&mut writer));
        let decoded = decode_script(writer.bytes());
        let mut player = ActionPlayer::from_commands(&decoded.commands).unwrap();
        player.tick(false);
        assert_eq!(player.take_movement(32), Some(16));
        assert_eq!(player.take_movement(63), Some(2));
        assert_eq!(player.take_movement(63), None);
        assert_eq!(player.take_movement(64), None);
        assert_eq!(player.state(), PlaybackState::Stopped);
    }

    #[test]
    fn high_template_graphics_slots_coalesce_independently_of_movement() {
        use PlaybackActionKind::*;
        let mut player = ActionPlayer::new(&[
            action(Graphics, 0, [32, 7, 3, 1]),
            action(Graphics, 0, [63, 7, 3, 2]),
            action(Movement, 0, [63, 7, 3, 16]),
            action(Graphics, 0, [63, 7, 3, 3]),
            action(SceneEnd, 0, [0; 4]),
        ])
        .unwrap();
        player.tick(false);
        assert_eq!(player.take_graphics(32), Some(1));
        assert_eq!(player.take_graphics(63), Some(3));
        assert_eq!(player.take_graphics(63), None);
        assert_eq!(player.take_movement(63), Some(16));
        assert_eq!(player.take_graphics(64), None);
        for id in [64, 255] {
            assert!(matches!(
                ActionPlayer::new(&[action(Graphics, 0, [id, 7, 3, 1])]),
                Err(ActionError::InvalidLocalId(bad)) if bad == id
            ));
        }
    }
}
