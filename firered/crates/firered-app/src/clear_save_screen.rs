//! Title-screen `Up + Select + B` Clear All Save Data screen (`src/clear_save_data_screen.c`).
//!
//! Entered from `TITLESCREENSCENE_RUN` when `(heldKeys & (DPAD_UP | SELECT | B)) == (DPAD_UP | SELECT | B)`.
//! Displays `"Clear all save data areas?"` with a `YES / NO` box initialized on **`NO` (`cursor = 1`)**.
//! - Selecting `NO` (`1`) or pressing `B` plays `SE_SELECT`, fades out to black, and triggers `DoSoftReset()`
//!   without modifying persisted save or Hall of Fame sectors.
//! - Selecting `YES` (`0`) plays `SE_SELECT`, replaces the prompt with `"Clearing data‥\nPlease wait."`,
//!   calls `ClearSaveData()` (erasing both main save and Hall of Fame records), fades out to black, and
//!   triggers `DoSoftReset()`.

use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::{GbButton, InputState};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// `Task_DrawClearSaveDataScreen` states `0..=6` + 8-step fade-in (`y: 16 -> 0`).
    Init { step: u8, fade_y: u8 },
    /// `Task_HandleYesNoMenu` (`unk0 == 0`): waiting for `UP`/`DOWN`/`A`/`B`.
    YesNo,
    /// `Task_CleanUpAndSoftReset` (`unk0 == 1`): 8-step fade-out (`y: 0 -> 16`) -> `DoSoftReset()`.
    FadeOut { fade_y: u8 },
    Done,
}

pub struct ClearSaveScreen {
    phase: Phase,
    /// `0` = `YES`, `1` = `NO` (`CreateYesNoMenu(..., initialCursorPos = 1)`).
    cursor: u8,
    cleared: bool,
    sounds: Vec<u16>,
}

impl Default for ClearSaveScreen {
    fn default() -> Self {
        Self::new()
    }
}

impl ClearSaveScreen {
    pub fn new() -> Self {
        Self {
            phase: Phase::Init { step: 0, fade_y: 16 },
            cursor: 1,
            cleared: false,
            sounds: Vec::new(),
        }
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn ready(&self) -> bool {
        self.phase == Phase::YesNo
    }

    pub fn cursor(&self) -> u8 {
        self.cursor
    }

    pub fn cleared(&self) -> bool {
        self.cleared
    }

    pub fn message(&self) -> &'static str {
        if self.cleared {
            "Clearing data‥\nPlease wait."
        } else {
            "Clear all save data areas?"
        }
    }

    pub fn take_sounds(&mut self) -> Vec<u16> {
        std::mem::take(&mut self.sounds)
    }

    /// Advance one frame. Calls `clear_save_data` immediately if `YES` (`cursor == 0`) is chosen.
    /// Returns `true` on the frame `DoSoftReset()` fires.
    pub fn tick(&mut self, input: &InputState, clear_save_data: impl FnOnce()) -> bool {
        match self.phase {
            Phase::Init { step, fade_y } => {
                if step < 6 {
                    self.phase = Phase::Init {
                        step: step + 1,
                        fade_y: 16,
                    };
                } else if fade_y > 0 {
                    self.phase = Phase::Init {
                        step,
                        fade_y: fade_y.saturating_sub(2),
                    };
                } else {
                    self.phase = Phase::YesNo;
                }
                false
            }
            Phase::YesNo => {
                // `Menu_ProcessInputNoWrapClearOnChoose` (`src/menu.c`): non-wrapping Up/Down.
                if input.is_just_pressed(GbButton::Up) {
                    if self.cursor > 0 {
                        self.cursor = 0;
                        self.sounds.push(firered_data::sfx::SE_SELECT);
                    }
                    return false;
                }
                if input.is_just_pressed(GbButton::Down) {
                    if self.cursor < 1 {
                        self.cursor = 1;
                        self.sounds.push(firered_data::sfx::SE_SELECT);
                    }
                    return false;
                }
                if input.is_just_pressed(GbButton::B) {
                    self.sounds.push(firered_data::sfx::SE_SELECT);
                    self.phase = Phase::FadeOut { fade_y: 0 };
                    return false;
                }
                if input.is_just_pressed(GbButton::A) {
                    self.sounds.push(firered_data::sfx::SE_SELECT);
                    if self.cursor == 0 {
                        self.cleared = true;
                        clear_save_data();
                    }
                    self.phase = Phase::FadeOut { fade_y: 0 };
                    return false;
                }
                false
            }
            Phase::FadeOut { fade_y } => {
                if fade_y < 16 {
                    self.phase = Phase::FadeOut {
                        fade_y: (fade_y + 2).min(16),
                    };
                    false
                } else {
                    self.phase = Phase::Done;
                    true
                }
            }
            Phase::Done => true,
        }
    }

    pub fn draw(&self, fb: &mut FrameBuffer) {
        // Backdrop (`sBgTemplates` BG0 on cleared PLTT[0] = dark slate/black)
        fb.clear(Rgba::rgb(0, 0, 0));
        if matches!(self.phase, Phase::Init { step, .. } if step < 5) || self.phase == Phase::Done {
            return;
        }

        let draw_box = |fb: &mut FrameBuffer, left_t: i32, top_t: i32, w_t: i32, h_t: i32| {
            let x0 = left_t * 8 - 4;
            let y0 = top_t * 8 - 4;
            let w = w_t * 8 + 8;
            let h = h_t * 8 + 8;
            let border = Rgba::rgb(72, 88, 112);
            let inner = Rgba::rgb(248, 248, 248);
            for y in y0..(y0 + h) {
                for x in x0..(x0 + w) {
                    let edge = x < x0 + 3 || x >= x0 + w - 3 || y < y0 + 3 || y >= y0 + h - 3;
                    fb.set_pixel(x as u32, y as u32, if edge { border } else { inner });
                }
            }
        };

        let ink = Rgba::rgb(64, 64, 64);

        // Window 1 (`left=3, top=15, width=23, height=4`): message prompt / clearing notice
        draw_box(fb, 3, 15, 23, 4);
        for (idx, line) in self.message().lines().enumerate() {
            let clean = line.replace('‥', "..");
            crate::battle::draw_text(fb, 26, 123 + idx as i32 * 14, &clean, ink);
        }

        // Window 0 (`left=3, top=5, width=6, height=4`): YES / NO box (hidden once `YES` clears it)
        if !self.cleared {
            draw_box(fb, 3, 5, 6, 4);
            crate::battle::draw_text(fb, 34, 43, "YES", ink);
            crate::battle::draw_text(fb, 34, 57, "NO", ink);
            let cy = if self.cursor == 0 { 43 } else { 57 };
            crate::battle::draw_text(fb, 26, cy, ">", ink);
        }

        // Apply fade blend (`y` sixteenths toward black)
        let fade_y = match self.phase {
            Phase::Init { fade_y, .. } | Phase::FadeOut { fade_y } => fade_y as u32,
            Phase::YesNo => 0,
            Phase::Done => 16,
        };
        if fade_y > 0 {
            let keep = 16u32.saturating_sub(fade_y);
            for px in fb.data.chunks_exact_mut(4) {
                px[0] = ((px[0] as u32 * keep) / 16) as u8;
                px[1] = ((px[1] as u32 * keep) / 16) as u8;
                px[2] = ((px[2] as u32 * keep) / 16) as u8;
            }
        }
    }

    pub fn debug_snapshot(&self) -> serde_json::Value {
        serde_json::json!({
            "phase": format!("{:?}", self.phase),
            "ready": self.ready(),
            "cursor": self.cursor,
            "yes": self.cursor == 0,
            "cleared": self.cleared,
            "message": self.message(),
        })
    }
}
