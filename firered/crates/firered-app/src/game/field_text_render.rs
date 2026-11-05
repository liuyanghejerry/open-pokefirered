use super::*;

impl FireRedGame {
    /// The result banner (level-up / learn / evolve, the item use that lands
    /// back in the pouch). The ROM prints these in its own windows; the banner
    /// is the port's shortcut, so it grows to fit the lines a message carries
    /// instead of clipping them.
    pub(super) fn draw_notice(&self, fb: &mut FrameBuffer) {
        if let Some(note) = &self.notice {
            let panel = Rgba::rgb(0x28, 0x28, 0x38);
            let lines: Vec<&str> = note.split('\n').collect();
            for y in 0..(14 * lines.len().min(4)) as u32 {
                for x in 0..SCREEN_W {
                    fb.set_pixel(x as u32, y as u32, panel);
                }
            }
            for (i, line) in lines.iter().enumerate() {
                crate::battle::draw_text(fb, 6, 1 + i as i32 * 14, line, Rgba::rgb(0xF8, 0xF8, 0xF8));
            }
        }
    }

    /// The terminal's screen and its own two overlays (M654): the page
    /// `PcMenu::draw` builds, then the turn-on's fade / black / CRT sweep and
    /// the turn-off's reverse, then `Task_OnBPressed`'s 「Continue BOX?」.
    /// The field terminal's root menu is the one page that is drawn *over*
    /// the world instead (`PcMenu::over_the_field`), at the end of the field
    /// frame — while its own turn-on or turn-off runs it takes the frame
    /// like every other page, so the fade and the sweep cover the field.
    pub(super) fn draw_pc_overlay(&self, fb: &mut FrameBuffer) {
        let Some(pc) = &self.pc_menu else { return };
        if self.hall_of_fame_pc_pending || self.hall_of_fame_pc_resume_choice.is_some() {
            draw_pc_field_box(fb, PC_SELECT_PROMPT);
            return;
        }
        if let Some((bg, _)) = self.hall_of_fame_field_coeffs() {
            let mut overlay = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160), Rgba::new(0,0,0,0));
            if self.hall_of_fame_pc.as_ref().is_some_and(|pc| pc.owner() == crate::hall_of_fame_pc::Owner::FieldPrefix) {
                // DestroyScriptMenuWindow removes rows, retaining window0.
                draw_pc_field_box(&mut overlay, PC_SELECT_PROMPT);
            } else {
                pc.draw(&mut overlay, &self.party, &self.bag, &self.pc_boxes,
                    self.pc_box_cursor, &self.pc_items, &self.icons, &pc_selector(self));
            }
            for y in 0..160 { for x in 0..240 {
                let color = overlay.get_pixel(x,y).unwrap();
                if color.a != 0 { fb.set_pixel(x,y,crate::fade::blend_rgb(color,crate::fade::FadeColor::Black,bg)); }
            }}
            return;
        }
        pc.draw(
            fb,
            &self.party,
            &self.bag,
            &self.pc_boxes,
            self.pc_box_cursor,
            &self.pc_items,
            self.pokedex.preview_icons_ref().unwrap_or(&self.icons),
            &pc_selector(self),
        );
        // Its own turn-on sits over what it drew (M654): the fade dims the
        // root menu, the loaders hold black and the CRT sweep opens a
        // window over the storage page. `y` steps two every other frame
        // from the fourth, the ROM's own ladder (docs/regression-m653).
        match pc.enter {
            None => {}
            Some(PcEnter::FadeOut(n)) => {
                crate::game::apply_black_fade(fb, (2 * (n / 2)).min(16) as i32)
            }
            Some(PcEnter::Load(_)) => fb.clear(Rgba::BLACK),
            Some(PcEnter::Crt(k)) => pc_crt_window(fb, k),
        }
        // …and the turn-off reverses it (M654): the window closes by rows,
        // then the beam by columns, then the black the reload holds.
        match pc.exit {
            None => {}
            Some(PcExit::TurnOffV(n)) => {
                let half = 60 - 20 * n as i32;
                pc_black_outside_rows(fb, half);
            }
            Some(PcExit::TurnOffH(n)) => pc_crt_beam(fb, 100 - 20 * n as i32),
            Some(PcExit::Load(_)) => fb.clear(Rgba::BLACK),
            Some(PcExit::Fade(n)) => {
                crate::game::apply_black_fade(fb, 16 - (2 * (n / 2)).min(16) as i32)
            }
        }
        if let Some(row) = pc.leaving {
            // `DisplayYesNoMenuDefaultYes` over the page (the field's own
            // box at (168, 72) rides the same 48x32 window).
            crate::battle::draw_yes_no_at(fb, 168, 72, &["YES", "NO"], row);
        }
    }

    /// FRLG-style dialogue box: white rounded panel at the bottom, two text
    /// lines, typewriter reveal, down-arrow when more pages remain.
    ///
    /// The text is not painted straight onto the screen: it goes through the
    /// window's own pixel buffer first, the way the ROM's printer writes into
    /// `gWindows[id].tileData` and only then copies it to VRAM (M552). That is
    /// what makes `CLEAR`/`CLEAR_TO`/`SHIFT_RIGHT`/`SHIFT_DOWN`/`SKIP`/`MIN_
    /// LETTER_SPACING`/`HIGHLIGHT` observable at all, and it is why a glyph
    /// cell's 0/3-shade pixels carry the *background* colour
    /// (`sFontHalfRowLookupTable`, src/text_printer.c:156-173).
    pub(super) fn draw_dialogue(&self, fb: &mut FrameBuffer, d: &Dialogue) {
        self.draw_dialogue_styled(fb, d, self.msg_signpost, self.speaker_color.color());
    }

    pub(super) fn draw_dialogue_styled(&self, fb: &mut FrameBuffer, d: &Dialogue, signpost: bool, ink: u8) {
        // The field message box: `sStandardTextBox_WindowTemplates[0]`
        // (src/new_menu_helpers.c:34) puts a 26x4-tile text window at tilemap
        // (2,15) — 208x32 px at (16,120) — and `DrawDialogueFrame` builds the
        // 6-tile-tall frame around it (`draw_field_message_frame`), as a grey
        // signpost plaque when the message came off a sign.
        let style=crate::studio_ui::dialogue(signpost);
        let palette=style.map(|s|s.palette()).unwrap_or(firered_data::text_codes::WINDOW_PALETTE);
        let origin_y=style.map_or(112,|s|s.y);
        if !style.is_some_and(|s|s.draw_frame(fb)) {
            draw_field_message_frame_at(fb,signpost,origin_y,style.map(|_|&palette));
        }

        // The colours an NPC line opens with (`AddTextPrinterDiffStyle`,
        // new_menu_helpers.c:422-437): the speaker's colour, a WHITE
        // background and a LIGHT_GRAY shadow.
        let (base_ink, base_bg, base_shadow) = (
            ink,
            firered_data::text_codes::color::WHITE,
            firered_data::text_codes::color::LIGHT_GRAY,
        );
        let (win_x, win_y) = (16i32, origin_y+8);
        let win_w = 26 * 8;
        let win_h = 4 * 8;
        let mut win = TextWindow::new(win_w, win_h, base_bg);
        let page = d.current();
        let top = d.top_line();
        let mut fg = base_ink;
        let mut bgc = base_bg;
        let mut shadow = base_shadow;
        let mut events = page.events.iter().peekable();
        // The pen has run to the page's end only once it has been revealed;
        // the printer replays everything up to there every frame, which is
        // what a real window buffer makes cheap and idempotent.
        let mut pen_y = 1 - d.scroll_px;
        let mut min_spacing = 0i32;
        // `{ESCAPE n}`: the *next* glyph is 0x100 + n rather than a character
        // (src/text.c:736-739).
        let mut escaped: Option<u16> = None;
        // `{FONT id}` switches the glyph set mid-text (`subStruct->glyphId`,
        // src/text.c:702-705). The printer opens on the window's own font —
        // the dialogue box's is FONT_NORMAL — and the small font is the one
        // set that really differs here: 8x16 cells, harsher advance, no letter
        // spacing (`gFonts[FONT_SMALL]`, new_menu_helpers.c:63-71).
        let mut small_font = false;
        // Where the printer's pen sits once the row is printed — the waiting
        // cursor is blitted there (`TextPrinterDrawDownArrow`).
        let mut arrow_pen: Option<(i32, i32)> = None;
        for row in 0..2usize {
            let Some(line) = page.lines.get(top + row) else { continue };
            let before = page.chars_before(top + row);
            let shown = d.revealed.saturating_sub(before).min(line.chars().count());
            // Rows are `maxLetterHeight + lineSpacing` apart — 15 px for
            // FONT_NORMAL on the ROM (measured off the field oracle: the
            // `\l` scroll lifts the window by exactly this much).
            pen_y = 1 - d.scroll_px + row as i32 * if d.braille { 18 } else { FIELD_LINE_PX };
            let mut pen_x = 0i32;
            for (i, ch) in line.chars().take(shown).enumerate() {
                // Every control the printer has passed by now (src/text.c:638-800).
                while let Some((at, control)) = events.peek() {
                    if *at > before + i {
                        break;
                    }
                    let control = *control;
                    events.next();
                    match control {
                        Control::Color(c) => fg = c,
                        Control::Highlight(c) => bgc = c,
                        Control::Shadow(c) => shadow = c,
                        Control::ColorHighlightShadow(c, b, s) => {
                            fg = c;
                            bgc = b;
                            shadow = s;
                        }
                        Control::FillWindow => win.fill(bgc),
                        Control::Clear(width) => {
                            win.fill_rect(pen_x, pen_y, width as i32, 16, bgc);
                            pen_x += width as i32;
                        }
                        Control::ClearTo(x) => {
                            let width = x as i32 - pen_x;
                            if width > 0 {
                                win.fill_rect(pen_x, pen_y, width, 16, bgc);
                                pen_x = x as i32;
                            }
                        }
                        Control::ShiftRight(x) | Control::Skip(x) => pen_x = x as i32,
                        Control::ShiftDown(y) => pen_y = y as i32 - d.scroll_px,
                        Control::MinLetterSpacing(n) => min_spacing = n as i32,
                        Control::Escape(n) => escaped = Some(0x100 | n as u16),
                        Control::Font(id) => small_font = id == FONT_SMALL,
                        Control::ResetFont => small_font = false,
                        _ => {}
                    }
                }
                let code = match escaped.take() {
                    Some(code) => code,
                    None => {
                        let found = if d.braille {
                            firered_data::font::BrailleFont::code(ch)
                        } else if small_font {
                            SmallFont::code_char(ch)
                        } else {
                            LatinFont::code_char(ch)
                        };
                        match found {
                            Some(code) => code,
                            None => {
                                pen_x += if small_font { 6 } else { 8 };
                                continue;
                            }
                        }
                    }
                };
                if d.braille {
                    let code = firered_data::font::BrailleFont::code(ch).unwrap_or(0);
                    win.put_glyph(pen_x, pen_y, 16, 16, fg, bgc, shadow,
                        |gx, gy| firered_data::font::BrailleFont::shade(code, gx, gy));
                } else if small_font {
                    win.put_glyph(
                        pen_x,
                        pen_y,
                        firered_data::font::SMALL_GLYPH_W,
                        firered_data::font::SMALL_GLYPH_H,
                        fg,
                        bgc,
                        shadow,
                        |gx, gy| SmallFont::shade(code, gx, gy),
                    );
                } else {
                    win.put_glyph(
                        pen_x,
                        pen_y,
                        firered_data::font::GLYPH_W,
                        firered_data::font::GLYPH_H,
                        fg,
                        bgc,
                        shadow,
                        |gx, gy| LatinFont::shade(code, gx, gy),
                    );
                }
                // The advance is the glyph's own width: `RenderText` adds the
                // font's letterSpacing only for Japanese text
                // (src/text.c:840-856), so an English box moves by `width`
                // alone — the ROM's own pen says so (the TV's 33-character
                // second line ends on window x 184, exactly the widths' sum).
                let advance = if d.braille {
                    16
                } else if small_font {
                    SmallFont::width(code) as i32
                } else {
                    LatinFont::width(code) as i32
                };
                if min_spacing > 0 {
                    // `EXT_CTRL_CODE_MIN_LETTER_SPACING` (`src/text.c:841-850`):
                    // the glyph takes `minSpacing` pixels, the padding wiped.
                    pen_x += advance;
                    let pad = min_spacing - advance;
                    if pad > 0 {
                        win.fill_rect(pen_x, pen_y, pad, 16, bgc);
                        pen_x += pad;
                    }
                } else {
                    pen_x += advance;
                }
            }
            if shown > 0 {
                arrow_pen = Some((pen_x, pen_y));
            }
        }

        // `CopyWindowToVram`: the buffer goes to the screen through the
        // window's own palette (`stdpal_0.pal`, `WINDOW_PALETTE`).
        for wy in 0..win_h {
            for wx in 0..win_w {
                let v = palette[(win.at(wx, wy)&15) as usize];
                fb.set_pixel(
                    (wx as i32 + win_x) as u32,
                    (wy as i32 + win_y) as u32,
                    Rgba::rgb(v[0], v[1], v[2]),
                );
            }
        }

        // Blinking continue arrow while the printer waits for a press — a
        // finished page or a `\l` parked on its line — blitted at the pen it
        // stopped on.
        if d.printer_waits_with_arrow() && !d.cursor_hidden
            && !self.multichoice.as_ref().is_some_and(|m| m.nurse_heal_id.is_some()) {
            let (px, py) = arrow_pen.unwrap_or((0, 1));
            draw_down_arrow_palette(fb, px + win_x, py + win_y, d.wait_frames,&palette);
        }

        // YES/NO prompt (decomp DisplayYesNoMenuDefaultYes): the option row
        // lives in the 6x4-tile window at tilemap (21,9).
        if let Some(choice) = &d.choice {
            if d.choice_window_visible() {
                let labels: Vec<&str> = choice.iter().map(|s| s.as_str()).collect();
                draw_yes_no_window_at(fb, &labels, d.cursor,style.map_or(72,|s|s.choice_y()));
            }
        }
    }

    /// The rod's own window (`LoadMessageBoxAndFrameGfx(0, TRUE)`,
    /// src/field_player_avatar.c:1733): the standard field frame, holding
    /// either the round's dots or one of the three lines.
    ///
    /// The dots are not text here — the ROM prints each one on its own at
    /// `x = tNumDots * 12, y = 1` (`AddTextPrinterParameterized(0,
    /// FONT_NORMAL, dot, …, 0, NULL)`, :1761), a 12-px pitch no glyph advance
    /// would give — so they are blitted from `num_dots` at that pitch in the
    /// window's own colours (`gFonts[FONT_NORMAL]`: 2 on 1, shadow 3,
    /// src/new_menu_helpers.c:75-83).
    pub(super) fn draw_fishing_box(&self, fb: &mut FrameBuffer, f: &Fishing) {
        if !f.msgbox {
            return;
        }
        if let Some(d) = &f.text {
            // A line of the rod's (`AddTextPrinterParameterized2`, :1820):
            // dark gray on white with a light gray shadow — the same colours
            // the field's own box prints in, so the ordinary renderer draws it
            // (the waiting cursor stays off: none of the three lines parks on
            // a `\l` or a page break).
            self.draw_dialogue(fb, d);
            return;
        }
        draw_field_message_frame(fb, false);
        let (win_x, win_y) = (16i32, 120i32);
        let (win_w, win_h) = (26usize * 8, 4usize * 8);
        let mut win = TextWindow::new(win_w, win_h, firered_data::text_codes::color::WHITE);
        if let Some(code) = LatinFont::code_char('·') {
            for i in 0..f.num_dots.min((win_w / 12) as u32) {
                win.put_glyph(
                    i as i32 * 12,
                    1,
                    firered_data::font::GLYPH_W,
                    firered_data::font::GLYPH_H,
                    firered_data::text_codes::color::DARK_GRAY,
                    firered_data::text_codes::color::WHITE,
                    firered_data::text_codes::color::LIGHT_GRAY,
                    |gx, gy| LatinFont::shade(code, gx, gy),
                );
            }
        }
        for wy in 0..win_h {
            for wx in 0..win_w {
                let v = firered_data::text_codes::text_color_rgb(win.at(wx, wy));
                fb.set_pixel(
                    (wx as i32 + win_x) as u32,
                    (wy as i32 + win_y) as u32,
                    Rgba::rgb(v[0], v[1], v[2]),
                );
            }
        }
    }

}
