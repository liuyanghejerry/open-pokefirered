//! Native FONT_NORMAL message printer shared by the field Mailbox and party.
//! Scheduling/acknowledgement belongs to the caller, not the rasterizer.
use dotzuki_renderer::input::{GbButton, InputState};
use firered_data::TextWindow;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Error {
    MissingTerminator,
    Truncated,
    Unsupported(u8),
    Font(crate::mailbox_render::FontError),
    PrinterStillActive,
    WindowGeometry,
    PrinterAlreadyStarted,
    TrailingData,
    AdmissionBudget,
    Source(String),
}
impl From<crate::mailbox_render::FontError> for Error {
    fn from(error: crate::mailbox_render::FontError) -> Self {
        Self::Font(error)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Glyph,
    Pause,
    Wait,
    WaitSe,
    Clear,
    ScrollStart,
    Scroll,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sound {
    Bgm(u16),
    Se(u16),
    PauseMusic,
    ResumeMusic,
}

/// The inherited gTextFlags bits used by field/menu message printers. Arrow
/// style is set separately by AddTextPrinterParameterized2 and battle helpers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct TextFlags {
    pub can_ab_speed_up: bool,
    pub auto_scroll: bool,
}

pub(crate) struct MailMessage {
    raw: Vec<u8>,
    at: usize,
    /// Diagnostic glyph/control observations, never used to redraw pixels.
    /// The complete original encoded stream remains in raw.
    painted: Vec<u8>,
    buffer: TextWindow,
    pending_copy: bool,
    has_vblanked: bool,
    visible: Option<TextWindow>,
    spare_visible: Option<TextWindow>,
    speed: u8,
    delay: u8,
    sped_up: bool,
    state: State,
    active: bool,
    pen: (u8, u8),
    copies: u64,
    colors: [u8; 3],
    japanese: bool,
    glyph_font:u8,
    minimum: u8,
    sounds: Vec<Sound>,
    arrow_delay: u8,
    arrow_phase: u8,
    scroll_distance: u8,
    scroll_speed: u8,
    // BattlePutTextOnWindow's policy is distinct from the party helper.
    origin: (u8, u8),
    line_height: u8,
    letter_spacing: u8,
    can_ab_speed_up: bool,
    auto_scroll: Option<u8>,
    auto_scroll_delay: u8,
    alternate_arrow: bool,
    quest_log_playback: bool,
}

impl MailMessage {
    pub(crate) fn new(raw: Vec<u8>, font: u8, option: u8) -> Result<Self, Error> {
        Self::with_width(raw, font, option, 208, true)
    }
    /// DisplayMessageAndContinueTask's NPC font over an initialized menu window.
    pub(crate) fn npc_menu(raw: Vec<u8>, font: u8, option: u8) -> Result<Self, Error> {
        // menu_helpers.c supplies DARK_GRAY/WHITE/LIGHT_GRAY explicitly;
        // the NPC font does not inherit field-dialogue gender colors.
        let mut p = Self::field_register(raw,font,option,2,None)?;
        p.field_draw_window();
        Ok(p)
    }
    pub(crate) fn party(raw: Vec<u8>, option: u8) -> Result<Self, Error> {
        Self::with_width(raw, 2, option, 224, false)
    }
    /// learn_move.c PrintTextOnWindow(7): FONT_NORMAL_COPY_2, (0,2),
    /// colors1/2/3 and spacing1/1. Only the list prompt uses speed0; other
    /// texts retain the inherited gTextFlags and their raw paragraph/SE codes.
    pub(crate) fn relearner(raw: Vec<u8>, option: u8, instant: bool,
        flags: TextFlags, previous: Option<&Self>) -> Result<Self, Error> {
        let mut p = Self::with_width(raw, 2, option, 208, false)?;
        p.glyph_font = 3;
        p.origin = (0, 2); p.pen = p.origin;
        p.inherited_flags(flags, false);
        if let Some(previous) = previous { p.reuse_window(previous)?; }
        if instant {
            for _ in 0..1024 {
                if p.run(&InputState::new(), false)? { break; }
            }
            if p.active { return Err(Error::AdmissionBudget); }
            p.copy();
        }
        Ok(p)
    }
    /// PrintWhiteOutRecoveryMessage: a 30x11 window, FONT_NORMAL at (2,8),
    /// spacing 1/0, transparent/white/dark-gray, literal speed 1 (stored 0).
    /// Disabling speed-up does not disable the source's terminal \p prompt.
    pub(crate) fn whiteout(raw: Vec<u8>) -> Result<Self, Error> {
        let mut p = Self::with_width(raw, 2, 2, 240, false)?;
        p.buffer = TextWindow::new(240, 88, 0);
        p.origin = (2, 8);
        p.pen = p.origin;
        p.line_height = 14;
        p.colors = [0, 1, 2];
        p.can_ab_speed_up = false;
        Ok(p)
    }
    /// EggHatchPrintMessage: FONT_NORMAL_COPY_2, 26x4 tiles, spacing1/1,
    /// colors0/5/6, literal speed1 or TEXT_SKIP_DRAW followed by COPYWIN_FULL.
    pub(crate) fn hatch(raw: Vec<u8>, y: u8, instant: bool, flags: TextFlags,
        previous: Option<&Self>) -> Result<Self, Error> {
        let mut p = Self::with_width(raw, 2, 2, 208, false)?;
        p.glyph_font = 3;
        p.buffer.fill(15);
        p.origin = (0, y);
        p.pen = p.origin;
        p.colors = [0, 5, 6];
        p.inherited_flags(flags, false);
        if let Some(previous) = previous { p.reuse_window(previous)?; }
        if instant {
            // AddTextPrinter's TEXT_SKIP_DRAW renders synchronously. These
            // source strings have no user waits; only the caller publishes.
            for _ in 0..1024 {
                if p.run(&InputState::new(), false)? { break; }
            }
            if p.active { return Err(Error::AdmissionBudget); }
            p.copy();
        }
        Ok(p)
    }
    /// PSA's AddTextPrinterParameterized5: FONT_NORMAL, (x,0), spacing0/4.
    /// The counting printers append to the same CPU window; registration
    /// must preserve its pixels as well as its not-yet-published copy.
    pub(crate) fn special_anim(raw: Vec<u8>, option: u8, x: u8,
        previous: Option<&Self>) -> Result<Self, Error> {
        let mut p = Self::with_width(raw, 2, option, 224, false)?;
        p.origin = (x, 0); p.pen = p.origin;
        p.letter_spacing = 0; p.line_height = 18;
        if let Some(previous) = previous {
            if (previous.buffer.width(), previous.buffer.height()) != (224, 32) {
                return Err(Error::WindowGeometry);
            }
            p.buffer = previous.buffer.clone();
            p.has_vblanked = previous.has_vblanked;
            #[cfg(not(target_os = "none"))]
            {
                p.visible = previous.visible.clone();
            }
            p.pending_copy = previous.pending_copy;
        }
        Ok(p)
    }
    /// B_WIN_MSG: the original window is 28x4 tiles at (1,15), with
    /// FONT_NORMAL at (2,2), lineSpacing2 and colors15/1/6.
    pub(crate) fn battle(raw: Vec<u8>, option: u8, link: bool, pokedude: bool,
        quest_log_playback: bool) -> Result<Self, Error> {
        Self::battle_with_pool(raw, option, link, pokedude, quest_log_playback, None, false)
    }

    pub(crate) fn battle_with_pool(
        raw: Vec<u8>,
        option: u8,
        link: bool,
        pokedude: bool,
        quest_log_playback: bool,
        pool: Option<(TextWindow, Option<TextWindow>, bool)>,
        live_replace: bool,
    ) -> Result<Self, Error> {
        let (mut printer, prev_vis, prev_pending) = match pool {
            Some((mut buf, vis, prev_pending))
                if (buf.width(), buf.height()) == (224, 32) =>
            {
                buf.fill(15);
                let p = Self::with_window_buffer(raw, 2, option, buf, false)?;
                (p, vis, prev_pending)
            }
            _ => {
                let mut p = Self::with_width(raw, 2, option, 224, false)?;
                p.buffer.fill(15);
                (p, None, false)
            }
        };
        printer.origin = (2, 2);
        printer.pen = printer.origin;
        printer.line_height = 16;
        printer.letter_spacing = 0;
        printer.colors = [15, 1, 6];
        printer.alternate_arrow = true;
        printer.auto_scroll =
            (link || pokedude).then_some(if quest_log_playback { 50 } else { 120 });
        printer.quest_log_playback = quest_log_playback;
        if link {
            printer.speed = 0;
        }
        if live_replace {
            printer.pending_copy = prev_pending;
            printer.has_vblanked = true;
            #[cfg(not(target_os = "none"))]
            {
                printer.visible = prev_vis;
            }
        } else {
            #[cfg(not(target_os = "none"))]
            {
                printer.spare_visible = prev_vis;
            }
            #[cfg(target_os = "none")]
            let _ = prev_vis;
        }
        printer.copy();
        Ok(printer)
    }

    pub(crate) fn into_window_pool(self) -> Option<(TextWindow, Option<TextWindow>, bool)> {
        if (self.buffer.width(), self.buffer.height()) != (224, 32) {
            return None;
        }
        let vis = self.visible.or(self.spare_visible);
        Some((self.buffer, vis, self.pending_copy))
    }

    /// B_WIN_OAK_OLD_MAN: FONT_MALE, (0,1), lineSpacing1, normal down arrow.
    pub(crate) fn oak(raw: Vec<u8>, option: u8) -> Result<Self, Error> {
        let mut printer = Self::with_width(raw, 2, option, 208, false)?;
        printer.glyph_font = 4;
        printer.letter_spacing = 0;
        printer.buffer.fill(1);
        printer.copy();
        Ok(printer)
    }

    /// Register a field printer without drawing/clearing window0. The actual
    /// Task_DrawFieldMessageBox state1 performs that later. Pending requests
    /// still read this SAME CPU window, including replacement before VBlank.
    pub(crate) fn field_register(raw:Vec<u8>,font:u8,option:u8,fg:u8,
        previous:Option<&Self>)->Result<Self,Error> {
        if !matches!(font,2|4|5) {return Err(Error::Unsupported(font));}
        let mut p=Self::with_width(raw,2,option,208,false)?;
        p.glyph_font=font;p.colors=[1,fg,3];
        if let Some(previous)=previous {
            if (previous.buffer.width(),previous.buffer.height())!=(208,32) {return Err(Error::WindowGeometry);}
            p.buffer.copy_from(&previous.buffer);p.pending_copy=previous.pending_copy;
            p.has_vblanked = previous.has_vblanked;
            #[cfg(not(target_os = "none"))]
            {
                p.visible=previous.visible.clone();
            }
        } else {p.buffer.fill(0);}
        Ok(p)
    }

    /// Like `field_register`, but consumes `previous` in-place so replacing window0
    /// transfers ownership of `buffer` and `visible` with `0 B` new `TextWindow` allocation!
    pub(crate) fn field_register_reuse(
        raw: Vec<u8>,
        font: u8,
        option: u8,
        fg: u8,
        previous: Option<Self>,
    ) -> Result<Self, Error> {
        if !matches!(font, 2 | 4 | 5) {
            return Err(Error::Unsupported(font));
        }
        let Some(prev) = previous else {
            return Self::field_register(raw, font, option, fg, None);
        };
        if (prev.buffer.width(), prev.buffer.height()) != (208, 32) {
            return Err(Error::WindowGeometry);
        }
        let mut p = Self::with_window_buffer(raw, 2, option, prev.buffer, false)?;
        p.glyph_font = font;
        p.colors = [1, fg, 3];
        p.pending_copy = prev.pending_copy;
        p.has_vblanked = prev.has_vblanked;
        p.visible = prev.visible;
        Ok(p)
    }
    pub(crate) fn field_auto_scroll(&mut self,enabled:bool,quest_log:bool) {
        self.auto_scroll=enabled.then_some(if quest_log {50}else {120});
        self.quest_log_playback=quest_log;
    }
    pub(crate) fn inherited_flags(&mut self, flags: TextFlags, quest_log: bool) {
        self.can_ab_speed_up = flags.can_ab_speed_up;
        self.field_auto_scroll(flags.auto_scroll, quest_log);
    }
    pub(crate) fn field_draw_window(&mut self) {self.buffer.fill(1);self.copy();}
    pub(crate) fn field_clear_window(&mut self) {self.buffer.fill(1);self.copy();}
    pub(crate) fn field_copy_window(&mut self) {self.copy();}

    /// Reuse the SAME engine window when replacing its text printer. Drawing
    /// the new frame already filled the new CPU buffer. A field TRUE copy has
    /// also replaced its queue; a party FALSE draw must retain the old queue.
    /// Neither operation replaces already visible pixels before VBlank.
    /// Tilemap visibility/copy scheduling remains the caller's window service.
    pub(crate) fn reuse_window(&mut self, previous: &Self) -> Result<(), Error> {
        if self.at != 0 || !self.active || self.state != State::Glyph {
            return Err(Error::PrinterAlreadyStarted);
        }
        if (self.buffer.width(), self.buffer.height())
            != (previous.buffer.width(), previous.buffer.height())
        {
            return Err(Error::WindowGeometry);
        }
        self.pending_copy |= previous.pending_copy;
        self.has_vblanked = previous.has_vblanked;
        #[cfg(not(target_os = "none"))]
        {
            self.visible = previous.visible.clone();
        }
        Ok(())
    }
    fn with_width(
        raw: Vec<u8>,
        font: u8,
        option: u8,
        width: usize,
        initial_copy: bool,
    ) -> Result<Self, Error> {
        if font != 2 {
            return Err(Error::Unsupported(font));
        }
        if !raw.contains(&255) {
            return Err(Error::MissingTerminator);
        }
        let buffer = TextWindow::new(width, 32, 1);
        Self::with_window_buffer(raw, font, option, buffer, initial_copy)
    }

    fn with_window_buffer(
        raw: Vec<u8>,
        font: u8,
        option: u8,
        buffer: TextWindow,
        initial_copy: bool,
    ) -> Result<Self, Error> {
        if font != 2 {
            return Err(Error::Unsupported(font));
        }
        if !raw.contains(&255) {
            return Err(Error::MissingTerminator);
        }
        Ok(Self {
            raw,
            at: 0,
            painted: Vec::new(),
            pending_copy: initial_copy,
            has_vblanked: false,
            buffer,
            visible: None,
            spare_visible: None,
            speed: match option {
                0 => 7,
                2 => 0,
                _ => 3,
            },
            delay: 0,
            sped_up: false,
            state: State::Glyph,
            active: true,
            pen: (0, 1),
            copies: u64::from(initial_copy),
            sounds: Vec::new(),
            colors: [1, 2, 3],
            japanese: false,
            glyph_font:2,
            minimum: 0,
            arrow_delay: 0,
            arrow_phase: 0,
            scroll_distance: 0,
            origin: (0,1), line_height:15, letter_spacing:1, can_ab_speed_up:true,
            auto_scroll:None, auto_scroll_delay:0, alternate_arrow:false,
            quest_log_playback:false,
            scroll_speed: match option {
                0 => 1,
                2 => 4,
                _ => 2,
            },
        })
    }
    fn byte(&mut self) -> Result<u8, Error> {
        let value = *self.raw.get(self.at).ok_or(Error::Truncated)?;
        self.at += 1;
        Ok(value)
    }
    fn copy(&mut self) {
        self.pending_copy = true;
        self.copies += 1;
    }

    pub(crate) fn gba_static_render_key(&self) -> Option<u64> {
        if self.pending_copy {
            return None;
        }
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        for &b in self.raw.iter().take(64) {
            h = (h ^ u64::from(b)).wrapping_mul(0x1000_0000_01b3);
        }
        Some(
            h ^ (self.copies.wrapping_mul(0x9E37_79B9_7F4A_7C15))
                ^ ((self.at as u64) << 32)
                ^ ((self.raw.len() as u64) << 16)
                ^ ((u64::from(self.arrow_phase)) << 48),
        )
    }
    fn clear_arrow(&mut self) {
        for y in 0..12 {
            for x in 0..10 {
                self.buffer.set(
                    i32::from(self.pen.0) + x,
                    i32::from(self.pen.1) + y,
                    self.colors[0],
                );
            }
        }
        self.copy();
    }
    fn draw_arrow(&mut self) {
        if self.arrow_delay != 0 {
            self.arrow_delay -= 1;
            return;
        }
        const ARROWS: &[u8] = include_bytes!("../../../assets/teachy_tv_native/down_arrows.shades");
        let left = [0, 16, 32, 16][usize::from(self.arrow_phase)] + if self.alternate_arrow {64} else {0};
        for y in 0..12 {
            for x in 0..10 {
                // Original BlitBitmapRectToWindow color-keys zero after clearing
                // this rectangle to the current printer's background.
                let value = ARROWS[y * 128 + left + x];
                self.buffer.set(
                    i32::from(self.pen.0) + x as i32,
                    i32::from(self.pen.1) + y as i32,
                    if value == 0 { self.colors[0] } else { value },
                );
            }
        }
        self.copy();
        self.arrow_delay = 8;
        self.arrow_phase = (self.arrow_phase + 1) & 3;
    }
    /// CopyGlyphToWindow with FONT_NORMAL's original transparent-zero OR copy.
    /// The glyph byte is literal here, so FC0C can draw FE/FC/FF before that
    /// same raw byte is interpreted normally by the following printer call.
    fn glyph(&mut self, code: u16) -> Result<(), Error> {
        let glyph = crate::native_field_text::glyph(self.glyph_font,code,self.japanese,self.colors)?;
        for y in 0..usize::from(glyph.height) {
            for x in 0..usize::from(glyph.width) {
                let at = y / 8 * 64 + x / 8 * 32 + y % 8 * 4 + x % 8 / 2;
                let value = (glyph.pixels[at] >> ((x & 1) * 4)) & 15;
                if value != 0 {
                    self.buffer.set(
                        i32::from(self.pen.0) + x as i32,
                        i32::from(self.pen.1) + y as i32,
                        value,
                    );
                }
            }
        }
        self.pen.0 = self.pen.0.wrapping_add(if self.minimum != 0 {
            glyph.width.max(self.minimum)
        } else {
            glyph.width.wrapping_add(if self.japanese {self.letter_spacing} else {0})
        });
        self.copy();
        Ok(())
    }
    /// RenderText CHAR_KEYPAD_ICON -> DrawKeypadIcon / BlitBitmapRectToWindow.
    /// The encoded id selects a raw indexed bitmap. Palette indices are not
    /// remapped through text colors; zero is the original blit's color key.
    fn keypad_icon(&mut self, id: u8) -> Result<(), Error> {
        let (_, width, height) = *firered_data::font::KEYPAD_ICON_SIZES
            .get(usize::from(id)).ok_or(Error::Unsupported(id))?;
        for y in 0..usize::from(height) {
            for x in 0..usize::from(width) {
                let pixel = firered_data::font::keypad_icon_pixel(usize::from(id), x, y)
                    .expect("validated original keypad icon rectangle");
                if pixel != 0 {
                    self.buffer.set(i32::from(self.pen.0) + x as i32,
                        i32::from(self.pen.1) + y as i32, pixel);
                }
            }
        }
        // Unlike CopyGlyphToWindow, keypad width ignores minLetterSpacing
        // and always adds printerTemplate.letterSpacing, including English.
        self.pen.0 = self.pen.0.wrapping_add(width).wrapping_add(self.letter_spacing);
        self.copy();
        Ok(())
    }
    /// Original priority-one Task_PrintAndWaitForText leaf after EOS. The
    /// caller separately owns the helper's lifetime and next-frame owner gate.
    /// Clearing CPU pixels here does not queue a copy, exactly as FALSE does.
    pub(crate) fn finish_party_helper(&mut self, keep_open: bool) -> Result<(), Error> {
        if self.active {
            return Err(Error::PrinterStillActive);
        }
        if !keep_open {
            self.buffer.fill(0);
        }
        Ok(())
    }
    fn prompt_released(&mut self, fresh_ab:bool)->bool {
        if let Some(delay)=self.auto_scroll {
            if self.auto_scroll_delay==delay {true}
            else {self.auto_scroll_delay=self.auto_scroll_delay.wrapping_add(1);false}
        } else if fresh_ab {self.sounds.push(Sound::Se(5));true} else {false}
    }

    /// Complete resource/syntax admission on a private printer. This never
    /// publishes a window, emits game sounds or advances a live callback.
    /// Wait conditions are satisfied only on this disposable local probe so
    /// every later raw glyph/control is checked before registration. The real
    /// owner retains its unmodified original WAIT/delay/EOS execution.
    pub(crate) fn admit_field_raw(raw:&[u8],font:u8,_fg:u8)->Result<(),Error> {
        firered_data::field_text_native::validate_expanded_source(raw).map_err(Error::Source)?;
        if !matches!(font, 2 | 4 | 5) {
            return Err(Error::Unsupported(font));
        }
        let mut glyph_font = font;
        let mut japanese = false;
        let mut at = 0usize;
        while at < raw.len() {
            let code = *raw.get(at).ok_or(Error::Truncated)?;
            at += 1;
            match code {
                255 => {
                    return if at == raw.len() {
                        Ok(())
                    } else {
                        Err(Error::TrailingData)
                    };
                }
                254 | 0xfa | 0xfb => {}
                0xfd => {
                    let _ = *raw.get(at).ok_or(Error::Truncated)?;
                    at += 1;
                }
                0xf9 => {
                    let g = *raw.get(at).ok_or(Error::Truncated)?;
                    at += 1;
                    crate::native_field_text::check_glyph(glyph_font, u16::from(g) | 0x100, japanese)?;
                }
                0xf8 => {
                    let id = *raw.get(at).ok_or(Error::Truncated)?;
                    at += 1;
                    if usize::from(id) >= firered_data::font::KEYPAD_ICON_SIZES.len() {
                        return Err(Error::Unsupported(id));
                    }
                }
                0xfc => {
                    let control = *raw.get(at).ok_or(Error::Truncated)?;
                    at += 1;
                    match control {
                        1 | 2 | 3 | 5 | 8 | 13 | 14 | 17 | 18 | 19 | 20 => {
                            let _ = *raw.get(at).ok_or(Error::Truncated)?;
                            at += 1;
                        }
                        4 => {
                            if at + 3 > raw.len() {
                                return Err(Error::Truncated);
                            }
                            at += 3;
                        }
                        6 => {
                            let f = *raw.get(at).ok_or(Error::Truncated)?;
                            at += 1;
                            if f > 5 {
                                return Err(Error::Unsupported(f));
                            }
                            glyph_font = f;
                        }
                        7 | 9 | 10 | 15 | 23 | 24 => {}
                        11 | 16 => {
                            if at + 2 > raw.len() {
                                return Err(Error::Truncated);
                            }
                            at += 2;
                        }
                        12 => {
                            let _skipped = *raw.get(at).ok_or(Error::Truncated)?;
                            at += 1;
                            let glyph = *raw.get(at).ok_or(Error::Truncated)?;
                            crate::native_field_text::check_glyph(
                                glyph_font,
                                u16::from(glyph),
                                japanese,
                            )?;
                        }
                        21 => japanese = true,
                        22 => japanese = false,
                        _ => return Err(Error::Unsupported(control)),
                    }
                }
                _ => {
                    crate::native_field_text::check_glyph(glyph_font, u16::from(code), japanese)?;
                }
            }
        }
        Err(Error::Truncated)
    }

    /// One RunTextPrinters call. RenderFont loops only on RENDER_REPEAT;
    /// fresh A/B during a delay clears it but still returns RENDER_UPDATE.
    /// EOS deactivates without an additional CopyWindowToVram.
    pub(crate) fn run(&mut self, input: &InputState, se_playing: bool) -> Result<bool, Error> {
        if !self.active {
            return Ok(true);
        }
        let fresh_ab = input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B);
        let held_ab = input.is_held(GbButton::A) || input.is_held(GbButton::B);
        loop {
            match self.state {
                State::Clear | State::ScrollStart => {
                    if self.auto_scroll.is_none() {self.draw_arrow();}
                    if self.prompt_released(fresh_ab) {
                        if self.state == State::Clear {
                            // DrawDownArrow queued its old page before this
                            // CPU-only clear. The next glyph queues the new page.
                            self.buffer.fill(self.colors[0]);
                            self.pen = self.origin;
                            self.state = State::Glyph;
                        } else {
                            self.clear_arrow();
                            self.scroll_distance = self.line_height;
                            self.pen.0 = self.origin.0;
                            self.state = State::Scroll;
                        }
                    }
                    return Ok(false);
                }
                State::Scroll => {
                    if self.scroll_distance != 0 {
                        let amount = self.scroll_distance.min(self.scroll_speed);
                        let h = self.buffer.height();
                        let w = self.buffer.width();
                        for y in 0..h {
                            let from = y + usize::from(amount);
                            for x in 0..w {
                                let value = if from < h {
                                    self.buffer.at(x, from)
                                } else {
                                    self.colors[0]
                                };
                                self.buffer.set(x as i32, y as i32, value);
                            }
                        }
                        self.scroll_distance -= amount;
                        self.copy();
                    } else {
                        self.state = State::Glyph;
                    }
                    return Ok(false);
                }
                State::Wait => {
                    if self.prompt_released(fresh_ab) {
                        self.state = State::Glyph;
                    }
                    return Ok(false);
                }
                State::WaitSe => {
                    if !se_playing {
                        self.state = State::Glyph;
                    }
                    return Ok(false);
                }
                State::Pause => {
                    if self.delay != 0 {
                        self.delay -= 1;
                    } else {
                        self.state = State::Glyph;
                    }
                    return Ok(false);
                }
                State::Glyph => {}
            }
            if held_ab && self.sped_up {
                self.delay = 0;
            }
            if self.delay != 0 && self.speed != 0 {
                self.delay -= 1;
                if self.can_ab_speed_up && fresh_ab {
                    self.sped_up = true;
                    self.delay = 0;
                }
                return Ok(false);
            }
            self.delay = if self.auto_scroll.is_some() {1} else {self.speed};
            let code = self.byte()?;
            match code {
                255 => {
                    self.active = false;
                    return Ok(true);
                }
                254 => {
                    #[cfg(not(target_os = "none"))]
                    self.painted.push(code);
                    self.pen = (self.origin.0, self.pen.1.wrapping_add(self.line_height));
                }
                0xfd => {
                    self.byte()?;
                } // unexpanded placeholder is skipped by RenderText
                0xf9 => {
                    let glyph = self.byte()?;
                    #[cfg(not(target_os = "none"))]
                    self.painted.extend([code, glyph]);
                    self.glyph(u16::from(glyph) | 0x100)?;
                    return Ok(false);
                }
                0xfc => {
                    let control = self.byte()?;
                    match control {
                        8 => {
                            self.delay = self.byte()?;
                            self.state = State::Pause;
                        }
                        9 => {
                            self.state = State::Wait;
                            self.auto_scroll_delay=0;
                            return Ok(false);
                        }
                        10 => {
                            self.state = State::WaitSe;
                            return Ok(false);
                        }
                        11 | 16 => {
                            let lo = self.byte()?;
                            let hi = self.byte()?;
                            let song = u16::from_le_bytes([lo, hi]);
                            if control!=11 || !self.quest_log_playback {
                                self.sounds.push(if control==11 {Sound::Bgm(song)} else {Sound::Se(song)});
                            }
                        }
                        12 => {
                            let skipped = self.byte()?; // original escape skips its parameter
                            let glyph = *self.raw.get(self.at).ok_or(Error::Truncated)?;
                            // It reads the following byte without consuming it.
                            // Render exactly this glyph now; the next call reads
                            // that same byte again from the original raw stream.
                            #[cfg(not(target_os = "none"))]
                            self.painted.extend([0xfc, control, skipped]);
                            self.glyph(u16::from(glyph))?;
                            return Ok(false);
                        }
                        23 => self.sounds.push(Sound::PauseMusic),
                        24 => self.sounds.push(Sound::ResumeMusic),
                        1 => self.colors[1] = self.byte()? & 15,
                        2 => self.colors[0] = self.byte()? & 15,
                        3 => self.colors[2] = self.byte()? & 15,
                        4 => {
                            let fg = self.byte()? & 15;
                            let bg = self.byte()? & 15;
                            let shadow = self.byte()? & 15;
                            self.colors = [bg, fg, shadow];
                        }
                        5 => {
                            self.byte()?;
                        }
                        6 => {
                            let font = self.byte()?;
                            if font>5 {return Err(Error::Unsupported(font));}
                            self.glyph_font=font;
                        }
                        7 => {}
                        13 => self.pen.0 = self.origin.0.wrapping_add(self.byte()?),
                        18 => self.pen.0 = self.byte()?,
                        14 => self.pen.1 = self.origin.1.wrapping_add(self.byte()?),
                        15 => self.buffer.fill(self.colors[0]),
                        17 => {
                            let width = self.byte()?;
                            if width != 0 {
                                // Original ClearTextSpan is empty; only pen/copy change.
                                self.pen.0 = self.pen.0.wrapping_add(width);
                                self.copy();
                                return Ok(false);
                            }
                        }
                        19 => {
                            let target = self.byte()?;
                            if target > self.pen.0 {
                                self.pen.0 = target;
                                self.copy();
                                return Ok(false);
                            }
                        }
                        20 => self.minimum = self.byte()?,
                        21 => self.japanese = true,
                        22 => self.japanese = false,
                        _ => return Err(Error::Unsupported(control)),
                    }
                }
                0xfa | 0xfb => {
                    self.state = if code == 0xfb {
                        State::Clear
                    } else {
                        State::ScrollStart
                    };
                    self.arrow_delay = 0;
                    self.arrow_phase = 0;
                    self.auto_scroll_delay = 0;
                    return Ok(false);
                }
                0xf8 => {
                    let id = self.byte()?;
                    #[cfg(not(target_os = "none"))]
                    self.painted.extend([code, id]);
                    self.keypad_icon(id)?;
                    return Ok(false);
                }
                _ => {
                    #[cfg(not(target_os = "none"))]
                    self.painted.push(code);
                    self.glyph(u16::from(code))?;
                    return Ok(false);
                }
            }
        }
    }
    pub(crate) fn active(&self) -> bool {
        self.active
    }
    pub(crate) fn take_sounds(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.sounds)
    }
    pub(crate) fn vblank(&mut self) {
        let _ = self.vblank_changed();
    }
    pub(crate) fn vblank_changed(&mut self) -> bool {
        // All native CopyWindowToVram requests retain a live CPU source.
        // FALSE draw/reuse carries the request without adding a new copy.
        if std::mem::take(&mut self.pending_copy) {
            self.has_vblanked = true;
            #[cfg(not(target_os = "none"))]
            {
                if let Some(vis) = &mut self.visible {
                    vis.copy_from(&self.buffer);
                } else if let Some(mut spare) = self.spare_visible.take().filter(|s| {
                    (s.width(), s.height()) == (self.buffer.width(), self.buffer.height())
                }) {
                    spare.copy_from(&self.buffer);
                    self.visible = Some(spare);
                } else {
                    self.visible = Some(self.buffer.clone());
                }
            }
            return true;
        }
        false
    }
    /// CPU pixels may change without a new transfer (e.g. clearing a page).
    /// Owners with their own DMA queue must synchronize this source in main,
    /// then enqueue only the requests added by that RunTextPrinters callback.
    pub(crate) fn cpu_window(&self) -> &TextWindow { &self.buffer }
    /// FreeAllWindowBuffers releases tileData, not the pixels already in
    /// VRAM or the printer's control state. The retiring owner calls this
    /// after its final text and transfer have completed.
    pub(crate) fn free_window_buffer(&mut self) {
        self.buffer = TextWindow::new(0, 0, 0);
    }
    pub(crate) fn copy_count(&self) -> u64 { self.copies }
    #[cfg(test)]
    pub(crate) fn battle_window_hashes(&self)->(u32,u32) {
        let hash=|window:Option<&TextWindow>| {let mut h=2166136261u32;
            for y in 0..self.buffer.height() {for x in 0..self.buffer.width() {
                h=(h^u32::from(window.map_or(0,|w|w.at(x,y)))).wrapping_mul(16777619);
            }}h};
        (hash(Some(&self.buffer)),hash(self.visible.as_ref()))
    }
    pub(crate) fn battle_projection(&self)->serde_json::Value {
        let state=match self.state {State::Glyph=>0,State::Wait=>1,State::Clear=>2,
            State::ScrollStart=>3,State::Scroll=>4,State::WaitSe=>5,State::Pause=>6};
        serde_json::json!({"state":state,"offset":self.at,"active":self.active,
            "window_allocated":self.buffer.width()!=0,
            "waiting_new_ab":self.active && self.auto_scroll.is_none()
                && matches!(self.state,State::Wait|State::Clear|State::ScrollStart),
            "delay_counter":self.delay,"sped_up":self.sped_up,"pen":[self.pen.0,self.pen.1],
            "auto_scroll_delay":self.auto_scroll_delay,"scroll_distance":self.scroll_distance,
            "copies":self.copies,"queued":self.pending_copy,
            "text_speed":self.speed,"origin":[self.origin.0,self.origin.1],"colors":self.colors,
            "line_spacing":self.line_height-14,"font":2,"can_ab":self.can_ab_speed_up,
            "auto_scroll":self.auto_scroll.is_some(),"alternate_arrow":self.alternate_arrow,
            "arrow_delay":self.arrow_delay,"arrow_y":self.arrow_phase})
    }
    pub(crate) fn visible(&self) -> Option<&TextWindow> {
        #[cfg(target_os = "none")]
        {
            return (self.has_vblanked && self.buffer.width() != 0).then_some(&self.buffer);
        }
        #[cfg(not(target_os = "none"))]
        {
            self.visible.as_ref()
        }
    }
    pub(crate) fn debug_snapshot(&self) -> serde_json::Value {
        serde_json::json!({"active":self.active,"offset":self.at,"speed":self.speed,
            "delay":self.delay,"sped_up":self.sped_up,"state":format!("{:?}",self.state),
            "pen":[self.pen.0,self.pen.1],"copies":self.copies,"visible":self.visible.is_some(),
            "raw":self.raw,"painted":self.painted,"glyph_font":self.glyph_font,
            "arrow_delay":self.arrow_delay,"arrow_phase":self.arrow_phase,"scroll_distance":self.scroll_distance,
            "auto_scroll":self.auto_scroll,"auto_scroll_delay":self.auto_scroll_delay,
            "waiting_new_ab":self.active&&self.auto_scroll.is_none()&&matches!(self.state,State::Wait|State::Clear|State::ScrollStart),
            "pending_copy":self.pending_copy})
    }
}

#[cfg(test)]
#[path = "tests/mail_message_original_replay.rs"]
mod original_replay;

#[cfg(test)]
#[path = "tests/mail_message_replacement_original_replay.rs"]
mod replacement_original_replay;

#[cfg(test)]
#[path = "tests/mail_message_paragraph_original_replay.rs"]
mod paragraph_original_replay;

#[cfg(test)]
#[path = "tests/mail_message_live_window_original.rs"]
mod live_window_original;

#[cfg(test)]
#[path = "tests/mail_message_keypad_icon_original.rs"]
mod keypad_icon_original;

#[cfg(test)]
#[path="mail_message_terminal_eos_tests.rs"]
mod field_terminal_eos_original;
