//! scrcmd.c's button wait and script.c's registered field input. Both script
//! engines use the same owner; its deferred pad never replaces gMain keys.
use super::{
    field_message_game, mystery_gift_game, studio_scene_preview, trainer_common_game, Direction,
    FireRedGame, GbButton, InputState, ScriptRun,
};

#[derive(Default)]
pub(super) struct ScriptInput {
    registered: Option<GbButton>,
    handoff: bool,
    wait_timer: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WaitResult {
    Waiting,
    Confirmed,
    Terminal,
}

impl ScriptInput {
    #[cfg(test)]
    pub(super) fn has_field_handoff(&self) -> bool {
        self.handoff
    }

    /// ScriptContext_SetupScript clears the handoff flag, not the registered
    /// value. Immediate scripts do not perform this global-context reset.
    pub(super) fn setup(&mut self) {
        self.handoff = false;
    }

    pub(super) fn register_walkaway(&mut self, direction: Direction) {
        self.registered = Some(match direction {
            Direction::Up => GbButton::Up,
            Direction::Down => GbButton::Down,
            Direction::Left => GbButton::Left,
            Direction::Right => GbButton::Right,
        });
    }

    fn quest_input(keys: &InputState, facing: u16) -> Option<GbButton> {
        // This is gSpecialVar_Facing, not the actor's current animation facing.
        for (key, direction) in [
            (GbButton::Up, 2),
            (GbButton::Down, 1),
            (GbButton::Left, 3),
            (GbButton::Right, 4),
        ] {
            if keys.is_held(key) && facing != direction {
                return Some(key);
            }
        }
        if keys.is_just_pressed(GbButton::L) {
            return Some(GbButton::L);
        }
        [GbButton::R, GbButton::Start, GbButton::Select]
            .into_iter()
            .find(|key| keys.is_held(*key))
    }

    fn poll(
        &mut self,
        keys: &InputState,
        terminal: bool,
        facing: u16,
        quest_state: u8,
        playback_running: bool,
    ) -> WaitResult {
        if keys.is_just_pressed(GbButton::A) || keys.is_just_pressed(GbButton::B) {
            return WaitResult::Confirmed;
        }
        if terminal {
            // Register OFF too, including during playback. A/B returned above.
            self.registered = Self::quest_input(keys, facing);
            if self.registered.is_some() && quest_state != 2 {
                self.handoff = true;
                return WaitResult::Terminal;
            }
        }
        if playback_running || quest_state == 2 {
            if self.wait_timer == 120 {
                return WaitResult::Confirmed;
            }
            self.wait_timer = self.wait_timer.wrapping_add(1);
        }
        WaitResult::Waiting
    }

    /// FieldGetPlayerInput / QuestLogOverrideJoyVars consumes this exactly
    /// once, when the primary script context is no longer enabled. Only local
    /// NEW/HELD channels change; printers, HELP and player_step's B stay raw.
    pub(super) fn take_field_keys(&mut self) -> Option<InputState> {
        if !self.handoff {
            return None;
        }
        self.handoff = false;
        self.registered.take().map(|key| {
            let mask = key.bit_mask();
            InputState::from_explicit_channels(mask, 0, mask)
        })
    }
}

impl FireRedGame {
    pub(super) fn script_input_context_enabled(&self) -> bool {
        self.script_run.as_ref().is_some_and(|run| {
            if run.engine == super::ScriptEngine::Native {
                self.native_script.status == super::native_script_game::Status::Running
            } else {
                !run.wait.context_stopped()
            }
        })
    }

    fn script_button_playback_running(&self) -> bool {
        self.quest_log_playback
            .as_ref()
            .is_some_and(|q| q.action_state() == crate::quest_log::PlaybackState::Running)
    }

    pub(super) fn reset_script_button_wait(&mut self) {
        if self.quest_log_state() == 2 || self.script_button_playback_running() {
            self.native_script.input.wait_timer = 0;
        }
    }

    pub(super) fn script_button_wait_ready(&mut self, terminal: bool) -> bool {
        let keys = self.native_field_message_keys().clone();
        let quest_state = self.quest_log_state();
        let playback_running = self.script_button_playback_running();
        let result = self.native_script.input.poll(
            &keys,
            terminal,
            self.vars.get("VAR_FACING"),
            quest_state,
            playback_running,
        );
        if result == WaitResult::Terminal {
            self.msgbox_cancelable = false;
        }
        result != WaitResult::Waiting
    }

    /// ScriptContext_NextCommandEndsScript peeks exactly one return, including
    /// mixed RAM/compiled callers. It neither runs nor skips any instruction.
    pub(super) fn script_wait_followed_by_release(&self, run: &ScriptRun) -> bool {
        use mystery_gift_game::ScriptCursor;
        let opcode = |cursor| match cursor {
            ScriptCursor::Ram(pc) => self
                .ram_script
                .as_ref()
                .and_then(|bank| bank.program().bytes().get(pc))
                .copied(),
            ScriptCursor::Compiled(label, pc) => {
                let command = self
                    .studio_scene_draft
                    .as_ref()
                    .filter(|_| run.label == studio_scene_preview::DRAFT_LABEL)
                    .and_then(|draft| draft.branches.get(label))
                    .and_then(|rows| rows.get(pc))
                    .map(|row| row.0.as_str())
                    .or_else(|| {
                        self.native_script_source(&run.label)
                            .and_then(|script| script.stmts.get(label))
                            .map(Vec::as_slice)
                            .or_else(|| {
                                field_message_game::standard_statements(label).map(Vec::as_slice)
                            })
                            .or_else(|| trainer_common_game::statements(label).map(Vec::as_slice))
                            .or_else(|| {
                                (run.ram.active
                                    || firered_data::object_scripts::is_authored(&run.label))
                                .then(|| {
                                    firered_data::object_scripts::statements(&run.label, label)
                                })
                                .flatten()
                            })
                            .and_then(|rows| rows.get(pc))
                            .map(|row| row.cmd)
                    });
                command.map(|cmd| match cmd {
                    "return" => 3,
                    "releaseall" => 0x6b,
                    "release" => 0x6c,
                    _ => 0xff,
                })
            }
        };
        let next = match run.script_cursor(false).and_then(opcode) {
            Some(3) => run.script_cursor(true).and_then(opcode),
            next => next,
        };
        matches!(next, Some(0x6b | 0x6c))
    }
}

#[cfg(test)]
mod tests;
