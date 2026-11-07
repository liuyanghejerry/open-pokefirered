//! field_specials.c camera tasks. The shared task array owns signed counters;
//! this component owns camera panning and the script caller of each task.
use super::{FireRedGame, ScriptEngine, ScriptWait};
use crate::field_tasks::{FieldTasks, Function, CAPACITY};

const ELEVATOR_SHAKES: [i16; 9] = [8, 16, 24, 32, 38, 46, 53, 56, 57];
const ELEVATOR_WINDOWS: [i16; 9] = [3, 6, 9, 12, 15, 18, 21, 24, 27];
const WINDOW_ROWS: [[u16; 3]; 3] = [
    [0x2e8, 0x2e9, 0x2ea],
    [0x2f0, 0x2f1, 0x2f2],
    [0x2f8, 0x2f9, 0x2fa],
];

#[derive(Default)]
pub(crate) struct Screen {
    pan: (i32, i32),
    callers: [Option<ScriptEngine>; CAPACITY],
    pending_wait: Option<(u8, ScriptEngine)>,
}

enum Effect {
    Complete { caller: ScriptEngine, elevator: bool },
    Window([u16; 3]),
}

impl Screen {
    pub(crate) fn pan(&self) -> (i32, i32) { self.pan }

    pub(super) fn active(&self, tasks: &FieldTasks) -> bool {
        tasks.pool.slots.iter().any(|t| t.active &&
            matches!(t.function, Function::ScreenShake | Function::ElevatorShake))
    }

    pub(super) fn take_wait(&mut self, caller: ScriptEngine) -> bool {
        if self.pending_wait.is_some_and(|(_, owner)| owner == caller) {
            self.pending_wait = None;
            true
        } else { false }
    }

    fn own(&mut self, id: u8, caller: ScriptEngine) {
        self.callers[usize::from(id)] = Some(caller);
        self.pending_wait = Some((id, caller));
    }

    fn shake(&mut self, tasks: &mut FieldTasks, caller: ScriptEngine, vars: [u16; 4]) {
        let id = tasks.pool.create(Function::ScreenShake, 9);
        let data = &mut tasks.pool.slots[usize::from(id)].data;
        data[0] = vars[1] as i16;
        data[1] = 0;
        data[2] = vars[2] as i16;
        data[3] = vars[3] as i16;
        data[4] = vars[0] as i16;
        self.own(id, caller);
        // SetCameraPanningCallback(NULL) does not reset the current pan.
    }

    fn elevator(&mut self, tasks: &mut FieldTasks, caller: ScriptEngine, from: u16, to: u16) {
        let floors = usize::from(from.abs_diff(to).min(8));
        let direction = i16::from(from > to);
        let id = tasks.pool.create(Function::ElevatorShake, 9);
        let data = &mut tasks.pool.slots[usize::from(id)].data;
        data[1] = 0;
        data[2] = 0;
        data[4] = 1;
        data[5] = ELEVATOR_SHAKES[floors];
        data[6] = direction;
        self.own(id, caller);
        if !tasks.pool.slots.iter().any(|t| t.active && t.function == Function::ElevatorWindow) {
            let id = tasks.pool.create(Function::ElevatorWindow, 8);
            let data = &mut tasks.pool.slots[usize::from(id)].data;
            data[0] = 0;
            data[1] = 0;
            data[2] = direction;
            data[3] = ELEVATOR_WINDOWS[floors];
        }
    }

    fn callback(&mut self, tasks: &mut FieldTasks, id: u8) -> Option<Effect> {
        let task = &mut tasks.pool.slots[usize::from(id)];
        let data = &mut task.data;
        let elevator = match task.function {
            Function::ScreenShake => {
                data[1] = data[1].wrapping_add(1);
                // C promotes s16 operands to int. agbcc lib1thumb.asm's
                // __modsi3/Ldiv0 returns zero for a zero divisor.
                if data[3] != 0 && i32::from(data[1]) % i32::from(data[3]) != 0 { return None; }
                data[1] = 0;
                data[2] = data[2].wrapping_sub(1);
                data[0] = data[0].wrapping_neg();
                data[4] = data[4].wrapping_neg();
                self.pan = (i32::from(data[0]), i32::from(data[4]));
                if data[2] != 0 { return None; }
                false
            }
            Function::ElevatorShake => {
                data[1] = data[1].wrapping_add(1);
                if data[1] % 3 != 0 { return None; }
                data[1] = 0;
                data[2] = data[2].wrapping_add(1);
                data[4] = data[4].wrapping_neg();
                self.pan = (0, i32::from(data[4]));
                if data[2] != data[5] { return None; }
                true
            }
            Function::ElevatorWindow => {
                let mut rows = None;
                let mut finished = false;
                if data[1] == 6 {
                    data[0] = data[0].wrapping_add(1);
                    let frame = data[0] as usize % 3;
                    let frame = if data[2] == 0 { frame } else { [0, 2, 1][frame] };
                    rows = Some(WINDOW_ROWS.map(|row| row[frame] | 0xc00));
                    data[1] = 0;
                    finished = data[0] == data[3];
                }
                // DestroyTask preserves data; the original callback increments
                // data[1] even on its final invocation.
                data[1] = data[1].wrapping_add(1);
                if finished { tasks.pool.destroy(id); }
                return rows.map(Effect::Window);
            }
            _ => unreachable!("non-camera task passed to field shake owner"),
        };
        tasks.pool.destroy(id);
        // InstallCameraPanAheadCallback resets the relative camera offset.
        self.pan = (0, 0);
        if self.pending_wait.is_some_and(|(waiting, _)| waiting == id) { self.pending_wait = None; }
        self.callers[usize::from(id)].take().map(|caller| Effect::Complete { caller, elevator })
    }

    pub(crate) fn debug(&self, tasks: &FieldTasks) -> serde_json::Value {
        let tasks: Vec<_> = tasks.pool.slots.iter().enumerate().filter(|(_, t)| t.active &&
            matches!(t.function, Function::ScreenShake | Function::ElevatorShake | Function::ElevatorWindow))
            .map(|(id, t)| serde_json::json!({"id":id,"function":format!("{:?}",t.function),
                "priority":t.priority,"data":&t.data[..7]})).collect();
        serde_json::json!({"pan":self.pan,"tasks":tasks})
    }
}

impl FireRedGame {
    pub(super) fn begin_field_shake(&mut self, caller: ScriptEngine, elevator: bool) {
        if elevator {
            self.field_shake.elevator(&mut self.native_field_tasks, caller,
                self.vars.get("VAR_0x8005"), self.vars.get("VAR_0x8006"));
            self.sfx.play(firered_data::sfx::SE_ELEVATOR);
        } else {
            let vars = ["VAR_0x8004", "VAR_0x8005", "VAR_0x8006", "VAR_0x8007"].map(|v| self.vars.get(v));
            self.field_shake.shake(&mut self.native_field_tasks, caller, vars);
            self.sfx.play(firered_data::sfx::SE_M_STRENGTH);
        }
    }

    pub(super) fn run_field_shake_task(&mut self, id: u8) {
        match self.field_shake.callback(&mut self.native_field_tasks, id) {
            Some(Effect::Window(rows)) => {
                for (y, row) in rows.into_iter().enumerate() {
                    for x in 1..=3 {
                        let elevation = self.map.block_at(x, y as i32) & 0xf000;
                        self.map.set_block(x, y as i32, elevation | row);
                    }
                }
                // The shared map renderer reads the updated grid directly.
            }
            Some(Effect::Complete { caller, elevator }) => {
                if elevator { self.sfx.play(firered_data::sfx::SE_DING_DONG); }
                if let Some(run) = self.script_run.as_mut().filter(|r| r.engine == caller) {
                    // Enable changes context status, not an in-progress delay
                    // or native predicate (Tanoby/Lugia/Sapphire all use delay).
                    if run.wait.context_stopped() { run.wait = ScriptWait::None; }
                    self.script_lock = true;
                    if caller == ScriptEngine::Native { self.native_script_enable(); }
                }
            }
            None => {}
        }
    }
}

#[cfg(test)]
mod tests;
