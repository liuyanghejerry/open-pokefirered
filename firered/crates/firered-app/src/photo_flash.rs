//! `FldEff_PhotoFlash` / priority-90 `Task_PhotoFlash` (field_effect.c).
//!
//! The field callback owns tasks and the palette update separately. VBlank
//! transfers the previous callback's RAM palettes before the next callback.
//! HELP suspends both owners; it must not advance this controller itself.

use crate::fade::{FadeBank, FadeColor, PaletteFade};

#[derive(Clone, Debug)]
pub(crate) struct PhotoFlash {
    fade: PaletteFade,
    cpu: [u8; 2],
    visible: [u8; 2],
    transfer_pending: bool,
    task_active: bool,
    task_callbacks: u64,
    palette_calls: u64,
    vblanks: u64,
}

impl PhotoFlash {
    /// Native pre-blend writes 16 to both halves. Begin then updates just one
    /// half with 15 and immediately copies both halves to hardware PLTT.
    pub(crate) fn new(obj_first: bool) -> Self {
        let fade = PaletteFade::begin(-1, 15, 0, FadeColor::White, obj_first);
        let mut cpu = [16; 2];
        cpu[usize::from(obj_first)] = 15;
        Self {
            fade,
            cpu,
            visible: cpu,
            // Begin clears the pending flag after its immediate CpuCopy32.
            transfer_pending: false,
            task_active: true,
            task_callbacks: 0,
            palette_calls: 1,
            vblanks: 0,
        }
    }

    /// RunTasks' priority-90 observer. A task created in the script phase runs
    /// in that same field callback. Completion is observed before its tail
    /// palette update, so the effect survives the callback that ends fading.
    pub(crate) fn callback_task(&mut self) -> bool {
        if self.task_active {
            self.task_callbacks += 1;
            if !self.fade.active() {
                self.task_active = false;
            }
        }
        self.task_active
    }

    /// `OverworldBasic`'s one UpdatePaletteFade. Its transfer-pending gate is
    /// independent of the fade walk, including when HELP restores callbacks.
    pub(crate) fn end_callback_palette_update(&mut self) {
        self.palette_calls += 1;
        if self.transfer_pending {
            return;
        }
        if let Some((bank, coefficient)) = self.fade.tick() {
            self.cpu[match bank { FadeBank::Bg => 0, FadeBank::Obj => 1 }] = coefficient;
        }
        // Native selectedPalettes becomes zero on the target OBJ pass.
        self.transfer_pending = self.fade.active() && !self.fade.finishing();
    }

    /// Field VBlank's TransferPlttBuffer; call only while its saved callback is
    /// installed. No task or fade update belongs to this event.
    pub(crate) fn vblank(&mut self) {
        self.vblanks += 1;
        self.visible = self.cpu;
        self.transfer_pending = false;
    }

    pub(crate) fn visual_coeffs(&self) -> (u8, u8) {
        (self.visible[0], self.visible[1])
    }

    pub(crate) fn debug_state(&self) -> serde_json::Value {
        serde_json::json!({
            "active": self.task_active,
            "task_active": self.task_active,
            "task_priority": 90,
            "palette_active": self.fade.active(),
            "cpu_bg": self.cpu[0], "cpu_obj": self.cpu[1],
            "visible_bg": self.visible[0], "visible_obj": self.visible[1],
            "palette_y": self.fade.y(),
            "next_is_bg": self.fade.next_is_bg(),
            "finishing": self.fade.finishing(),
            "transfer_pending": self.transfer_pending,
            "task_callbacks": self.task_callbacks,
            "palette_calls": self.palette_calls,
            "vblanks": self.vblanks,
        })
    }
}

#[cfg(test)]
#[path = "../../../../assets/recreation-photo-printer/tests/flash_controller.rs"]
mod tests;
