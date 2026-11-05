//! SelectMoveDeleterMove's Summary callback and FieldCB_ContinueScriptHandleMusic.
//! The original field script, not this owner, confirms and deletes the move.
use super::field_party_return::{reset_field_palette_projection, FieldReturn};
use super::{FireRedGame, ScriptEngine, ScriptOverlay, ScriptWait};
use crate::battle::MenuAction;
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::InputState;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Scene {
    Entry,
    Summary,
    FieldReturn,
}

pub(super) struct MoveDeleter {
    scene: Scene,
    mon: usize,
    caller: ScriptEngine,
    returning: Option<FieldReturn>,
}
impl MoveDeleter {
    pub(super) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"scene":format!("{:?}", self.scene),"mon":self.mon,
            "field_return":self.returning.as_ref().map(|r|serde_json::json!({
                "stage":r.state,"weather_active":r.weather_fading_in,
                "palette_active":r.fade.as_ref().is_some_and(|f|f.active()),
                "visible":r.visible}))})
    }
}

impl FireRedGame {
    pub(super) fn begin_move_deleter(&mut self, caller: ScriptEngine) {
        let mon = usize::from(self.vars.get("VAR_0x8004"));
        if self.native_move_deleter.is_some() || mon >= self.party.len() {
            self.script_field_engine_fault(
                Some(caller),
                "Invalid Move Deleter Summary entry".into(),
            );
            return;
        }
        self.native_move_deleter = Some(Box::new(MoveDeleter {
            scene: Scene::Entry,
            mon,
            caller,
            returning: None,
        }));
        self.script_overlay = Some(ScriptOverlay::DeleterSummary);
        // The special doesn't stop ScriptContext. Its following fadescreen
        // executes in this field callback; Summary setup starts next callback.
    }

    /// IsPaletteNotActive reads the live return palette, which replaced the
    /// script's former gPaletteFade when ResumeMap reset the display.
    pub(super) fn move_deleter_return_palette_active(&self) -> Option<bool> {
        self.native_move_deleter
            .as_ref()?
            .returning
            .as_ref()
            .map(|r| r.fade.as_ref().is_some_and(|fade| fade.active()))
    }

    pub(super) fn tick_move_deleter(&mut self, input: &InputState) {
        // Unlike ChoosePartyMon's waitstate, the original Deleter script is
        // still running in IsPaletteNotActive. CB2_Overworld polls it BEFORE
        // Task_ContinueScript/weather/sprites, including the enabling frame.
        if self
            .native_move_deleter
            .as_ref()
            .is_some_and(|h| h.returning.as_ref().is_some_and(|r| r.state >= 5))
        {
            let legacy_palette = self.script_run.as_ref().is_some_and(|r| {
                r.engine == ScriptEngine::Legacy && matches!(r.wait, ScriptWait::Fade)
            });
            if legacy_palette {
                if self.move_deleter_return_palette_active() == Some(false) {
                    self.script_run.as_mut().unwrap().wait = ScriptWait::None;
                }
                // Native-success changes mode, then returns without bytecode.
            } else {
                self.tick_script_run();
            }
        }
        let Some(mut host) = self.native_move_deleter.take() else {
            return;
        };
        if host.scene == Scene::Entry {
            self.open_deleter_summary(host.mon);
            host.scene = Scene::Summary;
        }
        match host.scene {
            Scene::Entry => unreachable!(),
            Scene::Summary => {
                let Some(mut menu) = self.menu.take() else {
                    self.script_field_engine_fault(
                        Some(host.caller),
                        "Move Deleter lost Summary".into(),
                    );
                    return;
                };
                let setup = menu.summary_selection_setup.as_ref().map(|s| s.step);
                if setup == Some(2) {
                    reset_field_palette_projection(self);
                }
                let previous = menu.summary_selection_latched_answer();
                let refs = self.party.iter().collect::<Vec<_>>();
                let held = self
                    .party
                    .iter()
                    .map(|m| m.held_item.is_some())
                    .collect::<Vec<_>>();
                menu.update(
                    input,
                    &self.bag,
                    &self.items,
                    &self.dex_seen,
                    &self.dex_caught,
                    self.has_flag("FLAG_SYS_POKEDEX_GET"),
                    self.party.len(),
                    &held,
                    &refs,
                    self.registered_item.as_deref(),
                    self.got_bike,
                    &mut self.sfx,
                );
                if let Some(answer) = menu
                    .summary_selection_latched_answer()
                    .filter(|a| Some(*a) != previous)
                {
                    self.vars.set("VAR_0x8005", answer as u16);
                }
                match menu.request.take() {
                    Some(MenuAction::DeleteMovePick(_)) => {
                        // The shared Summary deferred this saved callback
                        // until after destruction. This invocation is
                        // CB2_ReturnToField: only install ReturnToFieldLocal.
                        host.scene = Scene::FieldReturn;
                        host.returning = Some(FieldReturn::new());
                    }
                    Some(other) => {
                        self.script_field_engine_fault(
                            Some(host.caller),
                            format!("Unexpected Move Deleter Summary result: {other:?}"),
                        );
                        return;
                    }
                    None => {
                        self.menu = Some(menu);
                        if setup.is_none() {
                            self.tick_native_field_tasks();
                        }
                    }
                }
            }
            Scene::FieldReturn => {
                if host.returning.as_mut().unwrap().step_running_script(self) {
                    return;
                }
            }
        }
        self.native_move_deleter = Some(host);
    }

    pub(super) fn move_deleter_vblank(&mut self) {
        let Some(mut host) = self.native_move_deleter.take() else {
            return;
        };
        if let Some(returning) = &mut host.returning {
            returning.vblank(self);
        }
        self.native_move_deleter = Some(host);
    }

    pub(super) fn draw_move_deleter(&mut self, fb: &mut FrameBuffer) -> bool {
        let Some(host) = self.native_move_deleter.take() else {
            return false;
        };
        match host.scene {
            Scene::Entry | Scene::Summary => self.draw(fb),
            Scene::FieldReturn => {
                let r = host.returning.as_ref().unwrap();
                if r.state < 5 {
                    fb.clear(Rgba::BLACK);
                } else {
                    self.draw(fb);
                    super::field_tutor_game::blend_field(fb, r.visible);
                }
            }
        }
        self.native_move_deleter = Some(host);
        true
    }
}
