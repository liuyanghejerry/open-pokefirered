//! Original walk-into-sign admission and cancel-message input.
use super::{Direction, FireRedGame, GbButton, InputState};
use crate::field_tasks::Function;

impl FireRedGame {
    /// GetFacingSignpostType's four engine-owned scripts. Scripted boards
    /// use their actual background event, not the first extracted text line.
    pub(super) fn metatile_sign_script(&self) -> Option<&'static str> {
        let (x, y) = self.facing_tile();
        match self.map.behavior_at(x, y) {
            0x87 if self.actor.facing() == Direction::Up => Some("EventScript_PokecenterSign"),
            0x88 if self.actor.facing() == Direction::Up => Some("EventScript_PokemartSign"),
            0x91 => Some("EventScript_Indigo_UltimateGoal"),
            0x92 => Some("EventScript_Indigo_HighestAuthority"),
            _ => None,
        }
    }

    /// ProcessPlayerFieldInput calls this before A interaction or a door.
    /// The arrival path also checks a board with no direction held. JOY_HELD
    /// LEFT/RIGHT remains physical even when FieldInput has a registered pad.
    pub(super) fn process_walk_into_sign(
        &mut self,
        field: &InputState,
        physical: &InputState,
        arrived: bool,
    ) -> bool {
        let facing = self.actor.facing();
        let direction = Self::held_direction(field);
        if self.script_run.is_some()
            || self.field_controls_locked()
            || self.actor.is_moving()
            || self.player_forced_movement_active
            || matches!(facing, Direction::Left | Direction::Right)
            || physical.is_held(GbButton::Left)
            || physical.is_held(GbButton::Right)
            || (direction != Some(facing) && !(arrived && direction.is_none()))
        {
            return false;
        }
        let (x, y) = self.facing_tile();
        let script = self.metatile_sign_script().map(str::to_owned).or_else(|| {
            (self.map.behavior_at(x, y) == 0x84)
                .then(|| {
                    self.events
                        .bg_events
                        .iter()
                        .find(|event| {
                            event.x == x
                                && event.y == y
                                && self.coord_elevation_matches(event.elevation)
                        })
                        .map(|event| {
                            if matches!(event.script.as_str(), "" | "0" | "0x0" | "NULL") {
                                "EventScript_TestSignpostMsg".to_owned()
                            } else {
                                event.script.clone()
                            }
                        })
                })
                .flatten()
        });
        let Some(script) = script else {
            return false;
        };
        // A late arrival queues bytecode for the next real ScriptContext pass;
        // never execute a second script/task pass inside AnimateSprites.
        let setup_only = self.cb1_script_setup_only;
        self.cb1_script_setup_only = true;
        let admitted = self.try_native_field_interaction(&script, None)
            || (firered_data::object_scripts::is_trigger_runnable(&script)
                && self.start_script(&script, None))
            || self.start_object_script(&script, None);
        self.cb1_script_setup_only = setup_only;
        if !admitted {
            return false;
        }
        self.script_lock = true;
        self.vars
            .set("VAR_FACING", u16::from(Self::saved_direction(facing)) + 1);
        self.walkaway_inhibit = 6;
        self.msgbox_cancelable = true;
        self.msg_signpost = true;
        self.record_quest_log_field_trigger(if arrived { 0x02 } else { 0x10 }, direction, true);
        true
    }

    /// FieldInput_HandleCancelSignpost runs before ScriptContext, including
    /// before its window exists. Direction cancellation records a key but does
    /// not set the terminal-wait handoff flag. START instead creates task8.
    pub(super) fn process_signpost_cancel(&mut self, input: &InputState) {
        if self.battle.is_some()
            || self.double_battle.is_some()
            || self.trainer_intro.is_some()
            || self.encounter_intro.is_some()
            || !self.script_input_context_enabled()
        {
            return;
        }
        if self.walkaway_inhibit != 0 {
            self.walkaway_inhibit -= 1;
            return;
        }
        if !self.msgbox_cancelable
            || self.legacy_field_text.fault.is_some()
            || self.native_script.error.is_some()
        {
            return;
        }
        let away = Self::held_direction(input).filter(|d| *d != self.actor.facing());
        let open_menu = if let Some(direction) = away {
            // A disabled direction wins over simultaneous START as in the C
            // early return; the disable flag alone does not block START.
            if self.msgbox_walkaway_disabled {
                return;
            }
            self.native_script.input.register_walkaway(direction);
            false
        } else if input.is_just_pressed(GbButton::Start)
            && !self.actor.is_moving()
            && !self.player_forced_movement_active
        {
            true
        } else {
            return;
        };
        // This C callback explicitly replaces either engine's caller with a
        // complete admitted native closure, never retries a failed script.
        self.script_run = None;
        if !self.start_native_script("EventScript_CancelMessageBox", None) {
            self.native_script_fault("missing EventScript_CancelMessageBox".into());
            return;
        }
        if open_menu
            && !self
                .native_field_tasks
                .pool
                .slots
                .iter()
                .any(|task| task.active && task.function == Function::QuestLogOpenStartMenu)
        {
            self.native_field_tasks
                .pool
                .create(Function::QuestLogOpenStartMenu, 8);
        }
    }

    pub(super) fn run_signpost_start_menu_task(&mut self, id: u8) {
        if !self.field_controls_locked() {
            self.sfx.play(firered_data::sfx::SE_WIN_OPEN);
            self.menu = Some(self.new_start_menu());
            // The original task does not set FLAG_OPENED_START_MENU or record
            // a fresh ordinary START event. Its cancellation already owned CB1.
            self.native_field_tasks.pool.destroy(id);
        }
    }
}

#[cfg(test)]
mod tests;
