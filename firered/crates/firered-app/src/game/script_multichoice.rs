//! script_menu.c's priority-80 multichoice callbacks. ScriptContext stops
//! after creating the menu and resumes only on the next real script pass.
use super::{FireRedGame, GbButton, ScriptEngine, ScriptRun, ScriptWait};
use crate::field_tasks::Function;

impl FireRedGame {
    pub(super) fn script_multichoice_task_active(&self, grid: bool) -> bool {
        let function = if grid {
            Function::FieldMultichoiceGrid
        } else {
            Function::FieldMultichoice
        };
        self.native_field_tasks
            .pool
            .slots
            .iter()
            .any(|task| task.active && task.function == function)
    }

    pub(super) fn create_script_multichoice_task(
        &mut self,
        run: &mut ScriptRun,
        menu: &str,
        grid: bool,
    ) {
        let function = if grid {
            Function::FieldMultichoiceGrid
        } else {
            Function::FieldMultichoice
        };
        let id = self.native_field_tasks.pool.create(function, 80);
        // Only one vertical callback may exist. Its original sDelay is 12
        // for the three link-room lists, zero for every ordinary field list.
        let menu_id = firered_data::multichoice::id_of(menu).or_else(|| menu.parse().ok());
        let delayed = !grid
            && [
                "MULTICHOICE_TRADE_CENTER_COLOSSEUM",
                "MULTICHOICE_TRADE_COLOSSEUM_CRUSH",
                "MULTICHOICE_TRADE_COLOSSEUM_2",
            ]
            .iter()
            .any(|name| {
                firered_data::multichoice::id_of(name).is_some_and(|id| Some(id) == menu_id)
            });
        let task = &mut self.native_field_tasks.pool.slots[usize::from(id)];
        task.data[2] = if delayed { 12 } else { 0 };
        task.data[8] = i16::from(run.engine == ScriptEngine::Native);
        run.wait = ScriptWait::Multichoice;
        if run.engine == ScriptEngine::Native {
            self.native_script_stop();
        }
    }

    pub(super) fn run_script_multichoice_task(&mut self, id: u8) {
        let task = &mut self.native_field_tasks.pool.slots[usize::from(id)];
        // The grid callback has neither the vertical palette gate nor sDelay.
        if task.function == Function::FieldMultichoice {
            if self.screen_fade.is_some() {
                return;
            }
            if task.data[2] != 0 {
                task.data[2] -= 1;
                return;
            }
        }
        let engine = if task.data[8] == 0 {
            ScriptEngine::Legacy
        } else {
            ScriptEngine::Native
        };
        let keys = self.native_field_message_keys();
        let pressed: Vec<_> = [
            GbButton::A,
            GbButton::B,
            GbButton::Up,
            GbButton::Down,
            GbButton::Left,
            GbButton::Right,
        ]
        .into_iter()
        .filter(|key| keys.is_just_pressed(*key))
        .collect();
        let Some(menu) = &mut self.multichoice else {
            self.note_script_gap("multichoice input task lost its menu owner");
            return;
        };
        let answer = menu.update(&pressed);
        let sounds = menu.take_select_sounds();
        for _ in 0..sounds {
            self.sfx.play(firered_data::sfx::SE_SELECT);
        }
        let Some(answer) = answer else {
            return;
        };
        self.vars.set("VAR_RESULT", answer);
        self.multichoice = None;
        self.native_field_tasks.pool.destroy(id);
        let Some(run) = self.script_run.as_mut().filter(|run| run.engine == engine) else {
            self.note_script_gap("multichoice input task lost its script caller");
            return;
        };
        run.wait = ScriptWait::MultichoiceAnswer;
        self.script_lock = true;
        if engine == ScriptEngine::Native {
            self.native_script_enable();
        }
    }
}
