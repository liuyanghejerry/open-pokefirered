//! Original photo-printer field task and BG/OBJ palette ownership.
use super::*;

impl FireRedGame {
    pub(super) fn start_photo_flash(&mut self) {
        // The normal field fade has completed before the printer can accept
        // input. Its final OBJ pass leaves the next normal pass on BG.
        self.photo_flash = Some(crate::photo_flash::PhotoFlash::new(false));
        self.photo_flash_starts += 1;
        self.photo_flash_last = None;
    }

    pub(super) fn tick_photo_flash_field(&mut self) {
        let Some(mut flash) = self.photo_flash.take() else { return; };
        // ScriptContext's dofieldeffect/delay already ran. RunTasks' priority90
        // observer precedes CB2's UpdatePaletteFade, including the birth frame.
        if flash.callback_task() {
            flash.end_callback_palette_update();
            self.photo_flash = Some(flash);
        } else {
            self.photo_flash_last = Some(flash.debug_state());
        }
    }

    pub(super) fn field_palette_color(&self, color: Rgba, is_obj: bool) -> Rgba {
        if let Some(color)=self.quest_log_fade_color(color,is_obj) {return color;}
        if let Some(flash) = &self.photo_flash {
            let (bg, obj) = flash.visual_coeffs();
            return crate::fade::blend_rgb(color, crate::fade::FadeColor::White, if is_obj { obj } else { bg });
        }
        self.hall_of_fame_field_coeffs().map_or(color, |(bg, obj)|
            crate::fade::blend_rgb(color, crate::fade::FadeColor::Black, if is_obj { obj } else { bg }))
    }

    /// Photo's field objects were already blended by their own OBJ bank in
    /// draw_native_field. Its money/dialogue/menu/banner windows use BG
    /// palettes. Preserve their transparency until this final composition so
    /// an opaque window over an object does not inherit that object's bank.
    pub(super) fn finish_photo_flash_windows(&self, fb: &mut FrameBuffer, field: Option<Vec<u8>>) {
        let Some(field) = field else { return; };
        let bg = self.photo_flash.as_ref().map_or(0, |flash| flash.visual_coeffs().0);
        for (pixel, underlay) in fb.data.chunks_exact_mut(4).zip(field.chunks_exact(4)) {
            if pixel[3] == 0 {
                pixel.copy_from_slice(underlay);
            } else {
                let source=Rgba::new(pixel[0], pixel[1], pixel[2], pixel[3]);
                let color = self.quest_log_fade_color(source,false).unwrap_or_else(||crate::fade::blend_rgb(source, crate::fade::FadeColor::White, bg));
                pixel.copy_from_slice(&[color.r, color.g, color.b, color.a]);
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../assets/recreation-photo-printer/tests/photo_script_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "../../../../assets/recreation-photo-printer/tests/field_palette_tests.rs"]
mod field_palette_tests;

#[cfg(test)]
#[path = "../../../../assets/recreation-navel-rock/drafts/field-root-compile-fix-001/menu_input_tests.rs"]
mod menu_input_tests;
