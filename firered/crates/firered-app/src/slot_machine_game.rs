//! PlaySlotMachine callback ownership and its original field/script return.
use super::*;
use crate::fade::{FadeColor, PaletteFade};
use serde_json::json;

#[cfg(test)]
#[path = "../../../../assets/recreation-slot-machine/tests/game_owner.rs"]
mod tests;

pub(super) struct SlotsFieldReturn {
    /// -1: saved callback dispatch;0..4:ReturnToFieldLocal;5:field fade/task10.
    pub state: i8,
    pub fade: Option<PaletteFade>,
    pub visible: (u8, u8),
    /// Priority80 weather observes fade completion after priority10's gate.
    pub weather_ready: bool,
}

impl FireRedGame {
    pub(super) fn begin_slot_machine(&mut self, index: u8) {
        // PlaySlotMachine changes CB2; the calling field callback finishes
        // without running the new CB2. Its existing field window is retained
        // until GraphicsInit resets it on the second Init callback.
        self.slots = Some(crate::slot_machine::SlotMachine::new(index));
        self.slot_machine_callback_started = false;
        self.slot_machine_return = None;
        self.slot_machine_callbacks = 0;
        self.script_overlay = Some(ScriptOverlay::Slots);
    }

    pub(super) fn slot_machine_callback_owned(&self) -> bool {
        self.slots.is_some() || self.slot_machine_return.as_ref().is_some_and(|r| r.state < 5)
    }

    pub(super) fn slot_machine_script_suspended(&self) -> bool {
        self.slots.is_some() || self.slot_machine_return.is_some()
    }

    pub(super) fn tick_slot_machine_owner(&mut self, input: &InputState) {
        if self.slot_machine_return.is_some() {
            self.tick_slot_machine_return();
            return;
        }
        let Some(mut machine) = self.slots.take() else { return; };
        if !self.slot_machine_callback_started {
            self.slot_machine_callback_started = true;
        }
        if self.slot_machine_callbacks == 1 {
            // FreeAllWindowBuffers/InitWindows replace the previous field
            // printers in GraphicsInit state1, on the second Init callback.
            // State0 only writes the CPU palette; the first displayed frame
            // still contains the old field/window until the following VBlank.
            self.dialogue = None;
            self.multichoice = None;
        }
        self.slot_machine_callbacks += 1;
        let keep = machine.update(input, &mut crate::slot_machine::SlotsHost {
            coins: &mut self.coins, rng: &mut self.rng, sfx: &mut self.sfx,
        });
        let effects = machine.take_effects();
        if effects.played_slots { self.quest_log_event_policy.played_slots(); }
        for _ in 0..effects.jackpots {
            self.game_stats.increment("GAME_STAT_SLOT_JACKPOTS");
        }
        if keep {
            self.slots = Some(machine);
        } else {
            // MainTask_ExitSlots sets the saved callback after cleaning its
            // graphics. That callback runs next frame and dispatches Local.
            self.slot_machine_return = Some(SlotsFieldReturn {
                state: -1, fade: None, visible: (16, 16), weather_ready: false,
            });
        }
    }

    fn tick_slot_machine_return(&mut self) {
        let Some(mut returning) = self.slot_machine_return.take() else { return; };
        match returning.state {
            0 => {
                let map = self.map.name().to_string();
                self.reset_field_sprites();
                self.run_map_script_now(&map, "on_resume");
                self.recreate_field_object_sprites();
                self.run_map_script_now(&map, "on_return_to_field");
                self.init_field_camera_helper();
                self.seed_return_ground_effects();
                self.camera_locked = false;
                self.center_camera();
                self.camera.update(0.0);
            }
            2 => {
                self.tileset_anim_counters.clear();
                self.set_help_context_for_map();
            }
            3 => {
                // FieldCB_ContinueScriptHandleMusic locks controls, plays
                // the map music and creates priority10 Task_ContinueScript.
                self.play_special_map_music();
                returning.fade = Some(PaletteFade::begin(0, 16, 0, FadeColor::Black, false));
                returning.visible = (16, 16);
            }
            _ => {}
        }
        returning.state += 1;
        self.slot_machine_return = Some(returning);
    }

    /// The field's Task_ContinueScript observes completion before its palette
    /// update. ScriptContext already ran this frame, so its bytecode resumes
    /// on the following callback, with the same field input lock in between.
    pub(super) fn tick_slot_machine_field_fade(&mut self) {
        let Some(returning) = self.slot_machine_return.as_mut().filter(|r| r.state == 5) else { return; };
        if returning.fade.as_ref().is_none_or(|fade| !fade.active()) {
            // Task_ContinueScript(10) sees the weather state from before
            // Task_WeatherMain(80). Even indoors, that weather task observes
            // the completed palette fade one callback before script enable.
            if returning.weather_ready { self.slot_machine_return = None; }
            else { returning.weather_ready = true; }
        } else if let Some(fade) = returning.fade.as_mut() {
            fade.tick();
        }
    }

    pub(super) fn slot_machine_vblank(&mut self) {
        if let Some(machine) = self.slots.as_mut() { machine.vblank(); }
        if let Some(returning) = self.slot_machine_return.as_mut().filter(|r| r.state >= 4) {
            if let Some(fade) = returning.fade.as_ref() {
                returning.visible = (fade.bg_coeff(), fade.obj_coeff());
            }
        }
    }

    pub(super) fn slot_machine_field_coeffs(&self) -> Option<(u8, u8)> {
        self.slot_machine_return.as_ref().map(|r| r.visible)
    }

    pub(super) fn debug_slot_machine(&self) -> serde_json::Value {
        json!({"callback_started": self.slot_machine_callback_started,
            "callbacks": self.slot_machine_callbacks,
            "machine": self.slots.as_ref().map(|machine| machine.debug_state()),
            "return": self.slot_machine_return.as_ref().map(|r| json!({
                "state": r.state, "visible_bg": r.visible.0, "visible_obj": r.visible.1,
                "weather_ready": r.weather_ready,
                "fade": r.fade.as_ref().map(|f| json!({"bg": f.bg_coeff(), "obj": f.obj_coeff(), "active": f.active()})),
            }))})
    }
}
