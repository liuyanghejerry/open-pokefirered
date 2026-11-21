//! Options for single battles and field menus.

use super::*;

/// One `BLDY` = 2 darkening step of a `BLDCNT` darken, as the oracle's
/// renderer applies it: mGBA's 32-bit path subtracts the product *scaled*
/// inside the packed colour, so the red field (masked to 0xFF) truncates the
/// product first while green and blue (masked to 0xFF00/0xFF0000) keep the
/// fraction and truncate the difference — `r - (r*2)/16` against
/// `g - ceil(g*2/16)`. The GBA itself works in 5-bit and lands a step off a
/// few of these; the OPTION list's own frame is what pins each channel
/// (docs/regression-m636).
pub(super) fn bldy2(c: Rgba) -> Rgba {
    let down = |v: u8, ceil: bool| {
        let p = v as u32 * 2 + if ceil { 15 } else { 0 };
        v - (p / 16) as u8
    };
    Rgba::new(down(c.r, false), down(c.g, true), down(c.b, true), c.a)
}

/// One step of an OPTION row's value (`OptionMenu_ProcessInput`): forward
/// walks to the next value and wraps at `count - 1`, back steps to the
/// previous and wraps at 0.
pub(super) fn option_step(v: u8, count: u8, forward: bool) -> u8 {
    if forward {
        (v + 1) % count
    } else {
        (v + count - 1) % count
    }
}

/// `sButtonTypeOptions` and `OPTIONS_BUTTON_MODE_*` use this save-block order.
pub(super) const OPTION_BUTTON_MODE_LABELS: [&str; 3] = ["HELP", "LR", "L=A"];

/// The final `Task_OptionMenu` load states (3, 4, 5). RunTasks observes the
/// fade before UpdatePaletteFade, and saving occupies the following task tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum OptionCloseStage {
    BeginFade,
    WaitFade,
    Commit,
}

pub(crate) struct CompletedOptions {
    pub(crate) button_mode: u8,
    pub(crate) battle_style_set: bool,
    pub(crate) sound_stereo: bool,
}

impl StartMenu {

    /// Consume the button-mode write from `CloseAndSaveOptionMenu` exactly
    /// once. The owner applies it after this update; ReadKeys has already run
    /// for this frame, so L=A first takes effect on the next ReadKeys.
    pub(crate) fn option_close_state(&self) -> u8 {
        match self.option_close {
            None => 2,
            Some(OptionCloseStage::BeginFade) => 3,
            Some(OptionCloseStage::WaitFade) => 4,
            Some(OptionCloseStage::Commit) => 5,
        }
    }

    pub fn take_completed_button_mode(&mut self) -> Option<u8> {
        self.take_completed_options().map(|options| options.button_mode)
    }

    pub(crate) fn take_completed_options(&mut self) -> Option<CompletedOptions> {
        self.completed_options.take()
    }

    /// `Task_OptionMenu` load states 2-5. Option values remain local while
    /// selecting or fading, and A and B both close and save from every row.
    pub(super) fn update_option(&mut self, input: &InputState) {
        let repeated = [GbButton::Right, GbButton::Left, GbButton::Up, GbButton::Down]
            .map(crate::game::joy_rept);
        self.update_option_task(input, repeated);
    }

    /// The task's JOY_REPT view is separate from its JOY_NEW view. Keeping
    /// the projection explicit also admits unchanged-C task traces whose
    /// palette/input service adapters are controlled independently.
    pub(super) fn update_option_task(&mut self, input: &InputState, repeated: [bool; 4]) {
        match self.option_close {
            Some(OptionCloseStage::BeginFade) => {
                self.fade = crate::game::PaletteFade::begin(0, 16);
                self.option_close = Some(OptionCloseStage::WaitFade);
            }
            Some(OptionCloseStage::WaitFade) => {
                if !self.fade.active {
                    self.option_close = Some(OptionCloseStage::Commit);
                }
            }
            Some(OptionCloseStage::Commit) => {
                self.completed_options = Some(CompletedOptions {
                    button_mode: self.button_mode,
                    battle_style_set: self.battle_style_set,
                    sound_stereo: self.sound_stereo,
                });
                self.option_close = None;
                self.fade_closing = false;
                self.return_to_root("OPTION");
                return;
            }
            None if !self.fade.active => {
                // Source priority is RIGHT, LEFT, UP, DOWN, then new A/B.
                // A simultaneous direction owns the frame and cannot close.
                let [right, left, up, down] = repeated;
                if right || left {
                    let forward = right;
                    match self.opt_cursor {
                        0 => self.text_speed = option_step(self.text_speed, 3, forward),
                        1 => self.battle_anim = !self.battle_anim,
                        2 => self.battle_style_set = !self.battle_style_set,
                        3 => self.sound_stereo = !self.sound_stereo,
                        4 => self.button_mode = option_step(self.button_mode, 3, forward),
                        5 => self.frame_type = option_step(self.frame_type, 10, forward),
                        _ => {} // CANCEL has no displayed value.
                    }
                } else if up {
                    self.opt_cursor = if self.opt_cursor == 0 { 6 } else { self.opt_cursor - 1 };
                } else if down {
                    self.opt_cursor = if self.opt_cursor == 6 { 0 } else { self.opt_cursor + 1 };
                } else if input.is_just_pressed(GbButton::B) || input.is_just_pressed(GbButton::A) {
                    // State 2 schedules state 3; it does not begin its fade
                    // or save until those later task ticks.
                    self.option_close = Some(OptionCloseStage::BeginFade);
                    self.fade_closing = true;
                }
            }
            None => {} // Fade-in owns input until the task observes it idle.
        }
        // CB2_InitOptionMenu: RunTasks first, UpdatePaletteFade afterward.
        self.fade.tick();
    }

    /// The OPTION screen's FRAME row value — `BufferOptionMenuString`'s own
    /// string: "TYPE" + the number in a *right-aligned two-character field*
    /// (`ConvertIntToDecimalStringN(..., STR_CONV_MODE_RIGHT_ALIGN, 2)`,
    /// src/option_menu.c:487), so "TYPE 1" keeps its leading space while
    /// "TYPE10" has none (both states are on the ROM's own frames).
    /// The OPTION page's row cursor (`sOptionMenuPtr->cursorPos`), for the
    /// repeat tests.
    pub(crate) fn option_row(&self) -> usize {
        self.opt_cursor
    }

    pub(crate) fn option_frame_label(&self) -> String {
        format!("TYPE{:>2}", self.frame_type % 10 + 1)
    }

    /// The OPTION screen (`CB2_OptionsMenuFromStartMenu`, src/option_menu.c):
    /// three windows on three BG layers — the std-framed title (`[0]`, bg1
    /// (2,3) 26x2, "OPTION" at the window's (8,1)), the list window (`[1]`,
    /// bg0 (2,7) 26x12, framed by `DrawOptionMenuBg` with the *player's own*
    /// frame graphics, `GetUserWindowGraphics(option[MENUITEM_FRAMETYPE])`) and
    /// the 30x2 control bar (`[2]`, bg2 (0,0), `FillWindowPixelBuffer`
    /// PIXEL_FILL(15) = the bar's blue with `gText_PickSwitchCancel` right
    /// aligned at DISPLAY_WIDTH - 4).
    ///
    /// The seven rows are `sOptionMenuItemCounts`' own; their names print at
    /// x = 8 of the window and their values at x = 0x82 (:463) in
    /// `sOptionMenuTextColor` — LIGHT_RED ink over a RED drop shadow (:163),
    /// read straight off the ROM's frame. The *selected* row is the one the
    /// hardware window leaves out of `BLDCNT`'s darkening:
    /// `UpdateSettingSelectionDisplay` (:593) sets WIN0 over the row's
    /// `13 * selection + 0x3A` band while `InitOptionMenuBg` (:253) leaves
    /// `BLDCNT` at `TGT1_BG0 | BLEND | LIGHTEN` (0xC0 — the ROM's own OR of
    /// the two effect bits is the *darken* value 3) with `BLDY` = 2, so the
    /// rest of the list window's BG0 content reads one step darker while the
    /// frame (bg1), the title (bg1) and the bar (bg2) do not.
    /// `fade_y` is the screen's own palette fade (`gPaletteFade.y`): the ROM
    /// fades the *palettes* and only then does the renderer darken the list
    /// window's BG0 (`BLDCNT`+`BLDY`), so the port fades the drawn colours
    /// here and darkens after — the other order is off by a 5-bit step
    /// (docs/regression-m640).
    pub(super) fn draw_option_screen(&self, fb: &mut FrameBuffer, fade_y: i32) {
        let pal = firered_data::text_codes::WINDOW_PALETTE;
        let rgba = |i: usize| Rgba::rgb(pal[i][0], pal[i][1], pal[i][2]);
        // The field is off under the screen: anything the three windows do
        // not cover is the backdrop (black on the ROM's frame).
        for py in 0..SCREEN_H {
            for px in 0..SCREEN_W {
                fb.set_pixel(px as u32, py as u32, Rgba::rgb(0, 0, 0));
            }
        }
        // bg2: the control bar (30x2 tiles) — PIXEL_FILL(15) of the window's
        // own palette, the blue the naming screen's bar shares.
        for py in 0..16i32 {
            for px in 0..SCREEN_W {
                fb.set_pixel(px as u32, py as u32, Rgba::rgb(0, 123, 198));
            }
        }
        let bar = "{DPAD_UPDOWN}PICK {DPAD_LEFTRIGHT}SWITCH {A_BUTTON}{B_BUTTON}CANCEL";
        // The bar's string is right-aligned at 0xE4 (`OptionMenu_PickSwitchCancel`,
        // src/option_menu.c:322) — not the DISPLAY_WIDTH - 4 the naming screen's
        // bar uses.
        let bar_x = 0xE4 - crate::game::small_icon_text_width(bar);
        crate::game::draw_small_icon_text(fb, bar_x, 0, bar, rgba(1), rgba(2));
        // bg1: the title window, std frame + its own white field.
        crate::game::draw_std_tiles_window(fb, 16, 24, 208, 16);
        crate::battle::draw_text_shadow_ls(fb, 24, 25, "OPTION", rgba(2), rgba(3), 0);
        // bg0 + the frame bg1 carries: `draw_user_window` paints the frame and
        // the window's white field, exactly the tiles `DrawOptionMenuBg` lays
        // down (`docs/regression-m636`'s ring-by-ring match).
        crate::battle::draw_user_window(fb, 16, 56, 208, 96);
        let speed = ["SLOW", "MID", "FAST"][(self.text_speed as usize).min(2)];
        let scene = if self.battle_anim { "ON" } else { "OFF" };
        let style = if self.battle_style_set { "SET" } else { "SHIFT" };
        let sound = if self.sound_stereo { "STEREO" } else { "MONO" };
        let buttons = OPTION_BUTTON_MODE_LABELS[(self.button_mode as usize).min(2)];
        let frame = self.option_frame_label();
        let rows: [(&str, Option<&str>); 7] = [
            ("TEXT SPEED", Some(speed)),
            ("BATTLE SCENE", Some(scene)),
            ("BATTLE STYLE", Some(style)),
            ("SOUND", Some(sound)),
            ("BUTTON MODE", Some(buttons)),
            ("FRAME", Some(&frame)),
            ("CANCEL", None),
        ];
        for (i, (label, value)) in rows.iter().enumerate() {
            // The names sit at `(i * MAX_LETTER_HEIGHT + 2) - i` (:560) and the
            // values at `(MAX_LETTER_HEIGHT - 1) * i + 2` (:463) — the same
            // rows, 13 apart.
            let y = 58 + 13 * i as i32;
            crate::battle::draw_text_shadow_ls(fb, 24, y, label, rgba(2), rgba(3), 0);
            if let Some(v) = value {
                crate::battle::draw_text_shadow_ls(fb, 146, y, v, rgba(5), rgba(4), 0);
            }
        }
        // `BlendPalette(_, 16, y, RGB_BLACK)` over every palette on screen,
        // ahead of the darken below.
        crate::game::apply_black_fade(fb, fade_y);
        // WIN0's band: everything else in the list window is BG0 and carries
        // the darken.
        let band = 58 + 13 * self.opt_cursor as i32;
        for py in 56..152i32 {
            if (band..band + 14).contains(&py) {
                continue;
            }
            for px in 16..224i32 {
                if let Some(c) = fb.get_pixel(px as u32, py as u32) {
                    fb.set_pixel(px as u32, py as u32, bldy2(c));
                }
            }
        }
    }
}
