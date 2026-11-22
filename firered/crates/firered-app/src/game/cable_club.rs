//! The Cable Club connection task runs at priority 80 while its field
//! script waits. Without a partner it keeps waiting until a new B press.
use super::{FireRedGame, GbButton, ScriptEngine, ScriptWait};
use crate::field_tasks::Function;

// Task_LinkupStart changes callback when its counter is greater than nine.
const AWAIT_CONNECTION: i16 = 11;
const CANCELED: i16 = 12;

impl FireRedGame {
    pub(super) fn start_cable_linkup(&mut self, caller: ScriptEngine) {
        let pool = &mut self.native_field_tasks.pool;
        if pool
            .slots
            .iter()
            .any(|task| task.active && task.function == Function::CableLinkup)
        {
            return;
        }
        let id = pool.create(Function::CableLinkup, 80);
        let task = &mut pool.slots[usize::from(id)];
        if task.function != Function::CableLinkup {
            self.vars.set("VAR_RESULT", 5);
            return;
        }
        task.data[1] = i16::from(caller == ScriptEngine::Native);
        task.data[2] = 1; // The following waitstate belongs to this special.
    }

    pub(super) fn take_cable_linkup_wait(&mut self, caller: ScriptEngine) -> bool {
        let native = i16::from(caller == ScriptEngine::Native);
        let Some(task) = self.native_field_tasks.pool.slots.iter_mut().find(|task| {
            task.active
                && task.function == Function::CableLinkup
                && task.data[1] == native
                && task.data[2] != 0
        }) else {
            return false;
        };
        task.data[2] = 0;
        true
    }

    pub(super) fn run_cable_linkup_task(&mut self, id: u8) {
        let cancel = self
            .native_field_message_keys()
            .is_just_pressed(GbButton::B);
        let task = &mut self.native_field_tasks.pool.slots[usize::from(id)];
        match task.data[0] {
            AWAIT_CONNECTION => {
                if cancel {
                    task.data[0] = CANCELED;
                }
            }
            CANCELED => {
                let native = task.data[1] != 0;
                self.native_field_tasks.pool.destroy(id);
                self.vars.set("VAR_RESULT", 5); // LINKUP_FAILED
                self.native_hide_field_message();
                if let Some(run) = self.script_run.as_mut() {
                    if run.wait == ScriptWait::CableLinkup
                        && (run.engine == ScriptEngine::Native) == native
                    {
                        run.wait = ScriptWait::None;
                        if native {
                            self.native_script_enable();
                        }
                    }
                }
            }
            _ => task.data[0] += 1,
        }
    }
}
