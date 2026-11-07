//! field_specials.c's ListMenu task8, ListMenuDummyTask0 and arrow task0.
//! Specials return inline; waitstate stops the caller until an actual task
//! enables it. A suspended badge list keeps its window and dummy task.
use super::{
    script_list_arrows::ScriptListArrows, FireRedGame, ScriptEngine, ScriptRun, ScriptWait,
};
use crate::{
    field_tasks::{FieldTasks, Function},
    storage_item_bag::BagPosition,
};
use dotzuki_engine::render::FrameBuffer;
use dotzuki_renderer::input::GbButton;
use firered_data::list_menu as lm;

struct Session {
    caller: ScriptEngine,
    id: u16,
    handler: u8,
    list: Option<u8>,
    arrow_task: Option<u8>,
    arrows: Option<ScriptListArrows>,
    position: BagPosition,
    last_scroll: u16,
}

#[derive(Default)]
pub(super) struct Menu {
    session: Option<Session>,
    // A special can be followed by other inline commands before waitstate.
    // Even an unsupported list / missing suspended task cannot turn the
    // later waitstate into a successful return from a nonexistent callback.
    wait_owner: Option<ScriptEngine>,
}

impl Menu {
    pub(super) fn take_wait(&mut self, caller: ScriptEngine) -> bool {
        if self.wait_owner != Some(caller) {
            return false;
        }
        self.wait_owner = None;
        true
    }

    pub(super) fn phase(&self, tasks: &FieldTasks) -> Option<Function> {
        let task = &tasks.pool.slots[usize::from(self.session.as_ref()?.handler)];
        task.active.then_some(task.function)
    }

    pub(super) fn input_active(&self, tasks: &FieldTasks) -> bool {
        self.phase(tasks) == Some(Function::ScriptListInput)
    }

    pub(super) fn position(&self) -> Option<(usize, usize)> {
        let session = self.session.as_ref()?;
        session.list?;
        let top = usize::from(session.position.scroll);
        Some((top + usize::from(session.position.row), top))
    }

    #[cfg(test)]
    pub(super) fn suspended_position(&self, tasks: &FieldTasks) -> Option<(usize, usize)> {
        (self.phase(tasks) == Some(Function::ScriptListSuspend))
            .then(|| self.position())
            .flatten()
    }

    pub(super) fn arrows(&self) -> Option<&ScriptListArrows> {
        self.session.as_ref()?.arrows.as_ref()
    }

    pub(super) fn debug(&self, tasks: &FieldTasks) -> Option<serde_json::Value> {
        let session = self.session.as_ref()?;
        let top = usize::from(session.position.scroll);
        Some(
            serde_json::json!({"id":session.id,"cursor":top+usize::from(session.position.row),
            "top":top,"phase":format!("{:?}",self.phase(tasks)),
            "handler":session.handler,"list_task":session.list,"arrow_task":session.arrow_task}),
        )
    }

    pub(super) fn draw(&self, fb: &mut FrameBuffer) {
        let Some((cursor, top)) = self.position() else {
            return;
        };
        let session = self.session.as_ref().unwrap();
        draw_window(fb, session.id, cursor, top, session.arrows.as_ref());
    }
}

impl FireRedGame {
    pub(super) fn begin_script_list_menu(&mut self, caller: ScriptEngine) {
        self.script_list_menu.wait_owner = Some(caller);
        if self.script_list_menu.session.is_some() {
            self.note_script_gap("ListMenu called while another script list owns its resources");
            return;
        }
        if self
            .native_field_tasks
            .pool
            .slots
            .iter()
            .filter(|t| !t.active)
            .count()
            < 3
        {
            self.note_script_gap("ListMenu task pool exhausted");
            return;
        }
        let handler = self
            .native_field_tasks
            .pool
            .create(Function::ScriptListCreate, 8);
        let id = self.vars.get("VAR_0x8004");
        let Some(spec) = lm::spec(id) else {
            self.vars.set("VAR_RESULT", lm::ANSWER_CANCEL);
            self.native_field_tasks.pool.destroy(handler);
            return;
        };
        self.native_field_tasks.pool.slots[usize::from(handler)].data[6] =
            i16::from(id == lm::LISTMENU_BADGES);
        let (scroll, row) = if id == lm::LISTMENU_SILPHCO_FLOORS {
            self.elevator_list_position
        } else {
            (0, 0)
        };
        debug_assert!(scroll + row < spec.rows.len());
        self.script_list_menu.session = Some(Session {
            caller,
            id,
            handler,
            list: None,
            arrow_task: None,
            arrows: None,
            position: BagPosition {
                scroll: scroll as u16,
                row: row as u16,
            },
            last_scroll: scroll as u16,
        });
    }

    pub(super) fn return_to_script_list_menu(&mut self, run: &mut ScriptRun) {
        self.script_list_menu.wait_owner = Some(run.engine);
        if self.script_list_menu.phase(&self.native_field_tasks)
            == Some(Function::ScriptListSuspend)
        {
            let id = self.script_list_menu.session.as_ref().unwrap().handler;
            let data = &mut self.native_field_tasks.pool.slots[usize::from(id)].data;
            data[6] = data[6].wrapping_add(1);
        } else {
            // Original missing-task branch enables inline, before the caller's
            // subsequent waitstate. It does not manufacture an answered menu.
            self.script_lock = true;
            if run.engine == ScriptEngine::Native {
                self.native_script_enable();
            }
        }
    }

    fn add_script_list_arrows(&mut self) {
        let session = self.script_list_menu.session.as_mut().unwrap();
        let spec = lm::spec(session.id).unwrap();
        if spec.shown != spec.rows.len() {
            session.arrow_task = Some(
                self.native_field_tasks
                    .pool
                    .create(Function::ScriptListArrows, 0),
            );
            session.arrows = Some(ScriptListArrows::new());
        }
    }

    pub(super) fn run_script_list_task(&mut self, task_id: u8) {
        let function = self.native_field_tasks.pool.slots[usize::from(task_id)].function;
        let Some(session) = self.script_list_menu.session.as_mut() else {
            self.note_script_gap("script-list task lost its menu owner");
            return;
        };
        if function == Function::ScriptListArrows {
            if session.arrow_task == Some(task_id) {
                let spec = lm::spec(session.id).unwrap();
                session
                    .arrows
                    .as_mut()
                    .unwrap()
                    .callback(session.last_scroll, (spec.rows.len() - spec.shown) as u16);
            }
            return;
        }
        if session.handler != task_id {
            return;
        }
        match function {
            Function::ScriptListCreate => {
                self.script_lock = true;
                self.add_script_list_arrows();
                let list = self
                    .native_field_tasks
                    .pool
                    .create(Function::ListMenuDummy, 0);
                self.script_list_menu.session.as_mut().unwrap().list = Some(list);
                // ListMenuInit invokes its moveCursorFunc even for the first row.
                self.sfx.play(firered_data::sfx::SE_SELECT);
                self.native_field_tasks.pool.slots[usize::from(task_id)].function =
                    Function::ScriptListInput;
            }
            Function::ScriptListSuspend => {
                let task = &mut self.native_field_tasks.pool.slots[usize::from(task_id)];
                if task.data[6] == 2 {
                    task.data[6] = 1;
                    task.function = Function::ScriptListRedraw;
                }
            }
            Function::ScriptListRedraw => {
                self.script_lock = true;
                self.add_script_list_arrows();
                self.native_field_tasks.pool.slots[usize::from(task_id)].function =
                    Function::ScriptListInput;
            }
            Function::ScriptListInput => self.run_script_list_input(task_id),
            _ => unreachable!("non-list function dispatched to script list"),
        }
    }

    fn run_script_list_input(&mut self, task_id: u8) {
        let keys = self.native_field_message_keys();
        let new = u16::from(keys.is_just_pressed(GbButton::A))
            | (u16::from(keys.is_just_pressed(GbButton::B)) << 1);
        let repeated = self.native_field_message_repeated_keys();
        let session = self.script_list_menu.session.as_mut().unwrap();
        let spec = lm::spec(session.id).unwrap();
        let (answer, changed) = session.position.process(
            new,
            repeated,
            spec.rows.len() as u16,
            spec.shown as u16,
            false,
        );
        if changed {
            session.last_scroll = session.position.scroll;
            self.sfx.play(firered_data::sfx::SE_SELECT);
        }
        if answer == -1 {
            return;
        }
        let caller = session.caller;
        self.vars.set(
            "VAR_RESULT",
            if answer == -2 {
                lm::ANSWER_CANCEL
            } else {
                answer as u16
            },
        );
        self.sfx.play(firered_data::sfx::SE_SELECT);
        if let Some(id) = session.arrow_task.take() {
            self.native_field_tasks.pool.destroy(id);
        }
        session.arrows = None;
        if session.id == lm::LISTMENU_BADGES
            && answer >= 0
            && answer as usize != spec.rows.len() - 1
        {
            self.native_field_tasks.pool.slots[usize::from(task_id)].function =
                Function::ScriptListSuspend;
        } else {
            self.native_field_tasks.pool.destroy(session.list.unwrap());
            self.native_field_tasks.pool.destroy(task_id);
            self.script_list_menu.session = None;
        }
        let Some(run) = self.script_run.as_mut().filter(|r| r.engine == caller) else {
            self.note_script_gap("script-list answer task lost its caller");
            return;
        };
        run.wait = ScriptWait::None;
        self.script_lock = true;
        if caller == ScriptEngine::Native {
            self.native_script_enable();
        }
    }
}

/// Task_CreateScriptListMenu computes width from original encoded labels.
fn draw_window(
    fb: &mut FrameBuffer,
    id: u16,
    cursor: usize,
    top: usize,
    arrows: Option<&ScriptListArrows>,
) {
    let spec = lm::spec(id).expect("admitted script list");
    let widest = spec
        .rows
        .iter()
        .map(|label| {
            crate::help_render::string_width(
                2,
                &firered_data::field_text_native::source(label).unwrap(),
            )
        })
        .max()
        .unwrap_or(0);
    let tiles_w = (widest + 9) / 8 + 1;
    let (wx, wy) = (spec.x.min(29 - tiles_w) * 8, spec.y * 8);
    let (ww, wh) = (tiles_w * 8, spec.h * 8);
    let visible: Vec<&[u8]> = spec
        .rows
        .iter()
        .skip(top)
        .take(spec.shown)
        .map(|label| firered_data::field_text_native::source(label).unwrap())
        .collect();
    crate::script_menu_render::draw_script_list(fb, wx, wy, ww, wh, &visible, cursor - top);
    if let Some(arrows) = arrows {
        arrows.draw(fb, wx + ww / 2, 8, wh + 10);
    }
}
