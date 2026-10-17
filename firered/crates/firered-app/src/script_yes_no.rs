//! ScriptMenu_YesNo's priority-80 task and native non-wrapping JOY_NEW leaf.
use dotzuki_renderer::input::{GbButton, InputState};

#[derive(Clone, Debug)]
pub(crate) struct ScriptYesNo {
    timer: u8,
    cursor: usize,
    active: bool,
    result: Option<bool>,
    select_sounds: u8,
}

impl ScriptYesNo {
    pub(crate) fn new() -> Self {
        Self { timer: 0, cursor: 0, active: true, result: None, select_sounds: 0 }
    }

    /// A task created in ScriptContext_RunScript is first run by that same
    /// callback's RunTasks. The first five task calls only increment tTimer.
    pub(crate) fn tick_task(&mut self, input: &InputState) -> Option<bool> {
        if !self.active { return None; }
        if self.timer < 5 {
            self.timer += 1;
            return None;
        }
        let choice = if input.is_just_pressed(GbButton::A) {
            // Menu_ProcessInputNoWrapAround's A sound is separate from the
            // script task's extra NO/cancel sound below.
            self.select_sounds = self.select_sounds.saturating_add(1);
            Some(self.cursor == 0)
        } else if input.is_just_pressed(GbButton::B) {
            Some(false)
        } else {
            let next = if input.is_just_pressed(GbButton::Up) { 0 }
                       else if input.is_just_pressed(GbButton::Down) { 1 }
                       else { self.cursor };
            if next != self.cursor {
                self.cursor = next;
                self.select_sounds = self.select_sounds.saturating_add(1);
            }
            None
        };
        if let Some(yes) = choice {
            if !yes { self.select_sounds = self.select_sounds.saturating_add(1); }
            self.active = false;
            self.result = Some(yes);
        }
        choice
    }

    pub(crate) fn cursor(&self) -> usize { self.cursor }
    pub(crate) fn visible(&self) -> bool { self.active }
    pub(crate) fn input_ready(&self) -> bool { self.active && self.timer >= 5 }
    pub(crate) fn take_select_sounds(&mut self) -> u8 {
        std::mem::take(&mut self.select_sounds)
    }
    pub(crate) fn debug_state(&self) -> serde_json::Value {
        serde_json::json!({"timer":self.timer,"cursor":self.cursor,
                          "visible":self.visible(),"input_ready":self.input_ready(),
                          "result":self.result,"task_priority":80})
    }
}

#[cfg(test)]
#[path = "../../../../assets/recreation-photo-printer/tests/script_yes_no_tests.rs"]
mod tests;
