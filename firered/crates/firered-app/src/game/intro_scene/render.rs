//! Opening sequence compositing and screen drawing.
use super::*;

impl IntroScene {
    pub(in crate::game) fn static_mode3_frame_key(&self) -> Option<u64> {
        // 1. Controls Guide settled pages (7/8 of parked frames identical):
        if self.page < GUIDE_PAGES
            && self.guide_flip.is_none()
            && self.guide_exit.is_none()
            && self.guide_entry == 0
            && self.guide_entry_shown == 0
            && self.guide_entry_prev == 0
            && self.name_entry.is_none()
            && self.naming_transition.is_none()
        {
            let y2 = text_cursor_y2(self.cursor_frames.saturating_sub(TEXT_CURSOR_PORT_LEAD)) as u8;
            return Some(0xA100_0000_0000_0000 | ((self.page as u64) << 8) | u64::from(y2));
        }

        // 2. PikaExit 80-frame black hold & 80-frame Oak portrait welcome hold:
        if let Some(exit) = &self.exit {
            if exit.cleared && !exit.loaded {
                return Some(0xA200_0000_0000_0001);
            }
            if exit.loaded && exit.out.is_none() && exit.fade_in.is_none() {
                return Some(0xA200_0000_0000_0002);
            }
            return None;
        }

        // 3. Settled Oak Speech pages & menus (no active fade/slide/Nidoran animation):
        if self.page >= Self::oak_speech_start()
            && self.name_entry.is_none()
            && self.naming_transition.is_none()
            && self.finale.is_none()
            && self.gender_transition.is_none()
            && self.player_intro_transition.is_none()
            && self.player_rival_transition.is_none()
            && self.rival_player_transition.is_none()
            && self
                .nidoran
                .as_ref()
                .is_none_or(|n| {
                    n.frame > Nidoran::MON_FADE_START + 16
                        && n.recall
                            .as_ref()
                            .is_none_or(|r| r.sprite_timer == 0 && r.frame >= 48)
                })
        {
            let arrow_y2 = text_cursor_y2(self.arrow_frames) as u8;
            let flags = u64::from(self.oak_box)
                | (u64::from(self.gender_menu_open) << 1)
                | (u64::from(self.player_female) << 2)
                | (u64::from(self.name_confirm_open) << 3)
                | ((self.name_confirm_cursor as u64 & 1) << 4)
                | (u64::from(self.nidoran.is_some()) << 5)
                | (u64::from(self.rival_repeat_question) << 6)
                | (u64::from(self.turn_pending) << 7);
            let rival_sel = self.rival_choices.map_or(0xFFu64, |c| c as u64 & 0x7F);
            return Some(
                0xA300_0000_0000_0000
                    | (((self.page as u64) & 0x1F) << 48)
                    | (((self.sub as u64) & 0x0F) << 44)
                    | (((self.revealed.min(0xFFF) as u64) & 0xFFF) << 32)
                    | (flags << 24)
                    | ((rival_sel & 0xFF) << 16)
                    | (u64::from(self.rival_shift) << 8)
                    | u64::from(arrow_y2),
            );
        }

        None
    }

    pub(in crate::game) fn mode3_underlay_key(&self) -> Option<u64> {
        if self.oak_box
            && self.exit.is_none()
            && self.page >= Self::oak_speech_start()
            && self.name_entry.is_none()
            && self.naming_transition.is_none()
            && self.finale.is_none()
            && self.gender_transition.is_none()
            && self.player_intro_transition.is_none()
            && self.player_rival_transition.is_none()
            && self.rival_player_transition.is_none()
            && self.pika_fade == 0
            && self.guide_entry_shown == 0
            && self
                .nidoran
                .as_ref()
                .is_none_or(|n| {
                    n.frame > Nidoran::MON_FADE_START + 16
                        && n.recall
                            .as_ref()
                            .is_none_or(|r| r.sprite_timer == 0 && r.frame >= 48)
                })
        {
            let flags = u64::from(self.gender_menu_open)
                | (u64::from(self.player_female) << 1)
                | (u64::from(self.name_confirm_open) << 2)
                | (u64::from(self.rival_choices.is_some()) << 3)
                | (u64::from(self.nidoran.is_some()) << 4);
            return Some(
                0xA900_0000_0000_0000
                    | (((self.page as u64) & 0x1F) << 24)
                    | (u64::from(self.rival_shift) << 16)
                    | flags,
            );
        }
        None
    }

    pub(in crate::game) fn try_draw_mode3_incremental(
        &self,
        fb: &mut FrameBuffer,
        player_name: &str,
        rival_name: &str,
        prev_underlay_key: Option<u64>,
    ) -> Option<u64> {
        let ukey = self.mode3_underlay_key()?;
        if prev_underlay_key != Some(ukey) {
            return None;
        }
        let texts = Self::page_texts();
        let text = self.current_text(&texts, player_name, rival_name)?;
        let d = Dialogue::new(&text);
        let pages = &d.pages;
        let mut shown = self.sub.min(pages.len() - 1);
        let mut rem = self.revealed;
        if pages.get(shown).map(|p| p.char_len()).unwrap_or(0) == 0 && shown > 0 {
            shown -= 1;
            rem = pages[shown].char_len();
        }
        let last = &pages[shown];
        let last_rem = rem.min(Self::sub_len(last));
        let arrow = Some(text.as_str())
            .filter(|t| {
                let sub_len = pages.get(self.sub).map(|p| p.char_len()).unwrap_or(0);
                Self::intro_parked(t, self.revealed, self.sub, sub_len)
            })
            .and_then(|_| self.arrow_frames.checked_sub(self.arrow_delay));
        let (win_x, win_y) = (16i32, 120i32);
        let fb_w = fb.width as usize;
        for y in 0..32usize {
            let row = (win_y as usize + y) * fb_w + win_x as usize;
            fb.data[row * 4..(row + 208) * 4].fill(255);
        }
        if self.gender_page() && self.gender_menu_open {
            self.draw_gender_window(fb);
        }
        let n = texts.len();
        if (self.page == n || self.page == n + 2) && self.name_confirm_open {
            self.draw_name_menu(fb, &["YES", "NO"], self.name_confirm_cursor, 48, 32, 2);
        } else if let Some(row) = self.rival_choices {
            self.draw_name_menu(
                fb,
                &["NEW NAME", "GREEN", "GARY", "KAZ", "TORU"],
                row,
                96,
                80,
                1,
            );
        }
        let lines = &last.lines;
        let ink = text_window_ink();
        let shadow = text_window_shadow();
        let start = lines.len().saturating_sub(2);
        let mut remaining = last_rem;
        let mut pen = (win_x, win_y + 1);
        for (i, line) in lines.iter().enumerate().skip(start) {
            let take = remaining.min(line.chars().count());
            let shown_str: String = line.chars().take(take).collect();
            let y = win_y + 1 + (i - start) as i32 * FIELD_LINE_PX;
            crate::battle::draw_text_shadow_ls(fb, win_x, y, &shown_str, ink, shadow, 0);
            if take > 0 {
                let mut pen_x = win_x;
                for ch in shown_str.chars() {
                    if let Some(code) = LatinFont::code_char(ch) {
                        pen_x += LatinFont::width(code) as i32;
                    } else {
                        pen_x += 8;
                    }
                }
                pen = (pen_x, y);
            }
            remaining -= take;
        }
        if let Some(frames) = arrow {
            draw_down_arrow(fb, pen.0, pen.1, frames);
        }
        Some(ukey)
    }

    /// BG2 and semitransparent platform OBJ each blend against their raw
    /// second target; keep overlapping shoes out of a double blend.
    pub(in crate::game) fn draw_intro_alpha(&self, fb: &mut FrameBuffer, pic: &[u8], alpha: u32, platform_visible: bool) {
        self.draw_intro_alpha_at(fb, pic, alpha, platform_visible, 0);
    }

    pub(in crate::game) fn draw_intro_alpha_at(&self, fb: &mut FrameBuffer, pic: &[u8], alpha: u32, platform_visible: bool, offset: u32) {
        blit_intro_screen(fb, firered_data::intro_gen::OAK_BG);
        if platform_visible {
            for y in 0..32 { for x in 0..96 {
                let cell = x / 32;
                let i = (cell * 32 * 32 + y * 32 + x % 32) * 4;
                let pic = firered_data::intro_gen::PLATFORM;
                if pic[i + 3] == 0 { continue; }
                let dest = fb.get_pixel(x as u32 + 72 + offset, y as u32 + 96).unwrap();
                let rgb = [dest.r, dest.g, dest.b];
                let c = |ch: usize| ((pic[i + ch] as u32 * alpha + rgb[ch] as u32 * (16 - alpha)) >> 4) as u8;
                fb.set_pixel(x as u32 + 72 + offset, y as u32 + 96, Rgba::rgb(c(0), c(1), c(2)));
            }}
        }
        for y in 0..96 { for x in 0..64 {
            let i = (y * 64 + x) * 4;
            if pic[i + 3] == 0 { continue; }
            let mut dest = fb.get_pixel(x as u32 + 88 + offset, y as u32 + 16).unwrap();
            // BG2 blends against the raw second-target OBJ, not the
            // platform's already blended on-screen result. Otherwise
            // the overlapping shoes receive the alpha operation twice.
            if platform_visible && y + 16 >= 96 {
                let px = x + 16;
                let py = y + 16 - 96;
                let pi = ((px / 32) * 32 * 32 + py * 32 + px % 32) * 4;
                let platform = firered_data::intro_gen::PLATFORM;
                if platform[pi + 3] != 0 {
                    dest = Rgba::rgb(platform[pi], platform[pi + 1], platform[pi + 2]);
                }
            }
            let bg = [dest.r, dest.g, dest.b];
            let mut rgb = [0u8; 3];
            for c in 0..3 {
                // mGBA's renderer expands RGB5 before BLDALPHA; match
                // the same oracle arithmetic used by the other intro blends.
                rgb[c] = ((pic[i + c] as u32 * alpha + bg[c] as u32 * (16 - alpha)) >> 4) as u8;
            }
            fb.set_pixel(x as u32 + 88 + offset, y as u32 + 16, Rgba::rgb(rgb[0], rgb[1], rgb[2]));
        }}
    }

    pub(in crate::game) fn draw(&self, fb: &mut FrameBuffer, player_name: &str, rival_name: &str) {
        if let Some(frame) = self.rival_player_transition {
            if frame < 88 {
                let alpha = if frame < 1 { 16 } else { 16u32.saturating_sub((frame - 1) / 3 + 1) };
                self.draw_intro_alpha_at(fb, firered_data::intro_gen::RIVAL_PIC, alpha, frame < 23, 60);
            } else {
                let alpha = if frame < 90 { 0 } else { (((frame - 90) / 3 + 1) * 2).min(16) };
                let pic = if self.player_female { firered_data::intro_gen::LEAF_PIC } else { firered_data::intro_gen::RED_PIC };
                self.draw_intro_alpha(fb, pic, alpha, frame >= 100);
            }
            return;
        }
        if let Some(frame) = self.player_rival_transition.filter(|f| *f >= 1) {
            if frame < 90 {
                let alpha = if frame < 2 { 16 } else { 16u32.saturating_sub((frame - 2) / 3 + 1) };
                let pic = if self.player_female { firered_data::intro_gen::LEAF_PIC } else { firered_data::intro_gen::RED_PIC };
                self.draw_intro_alpha_at(fb, pic, alpha, frame < 24, 60);
            } else {
                let alpha = if frame < 92 { 0 } else { (((frame - 92) / 3 + 1) * 2).min(16) };
                self.draw_intro_alpha(fb, firered_data::intro_gen::RIVAL_PIC, alpha, frame >= 102);
            }
            return;
        }
        if let Some(frame) = self.gender_transition {
            let alpha = if frame == 0 { 16 } else { 16u32.saturating_sub((frame - 1) / 3 + 1) };
            self.draw_intro_alpha(fb, firered_data::intro_gen::OAK_PIC, alpha, frame < 23);
            return;
        }
        if let Some(frame) = self.player_intro_transition.filter(|f| *f >= 2) {
            let alpha = if frame < 4 { 0 } else { (((frame - 4) / 3 + 1) * 2).min(16) };
            let pic = if self.player_female { firered_data::intro_gen::LEAF_PIC } else { firered_data::intro_gen::RED_PIC };
            self.draw_intro_alpha(fb, pic, alpha, frame >= 14);
            return;
        }
        match self.naming_transition.as_ref() {
            Some(IntroNamingTransition::ReturnOut { fade }) => {
                let entry = self.name_entry.as_ref().expect("return fade keyboard");
                entry.draw(fb); entry.apply_naming_fade(fb, fade, false); return;
            }
            Some(IntroNamingTransition::ReturnIn { fade }) => {
                let n = Self::page_texts().len();
                let pic = if self.page == n + 2 { firered_data::intro_gen::RIVAL_PIC }
                    else if self.player_female { firered_data::intro_gen::LEAF_PIC } else { firered_data::intro_gen::RED_PIC };
                self.draw_intro_alpha_at(fb, pic, 16, true, 60);
                self.apply_intro_naming_fade(fb, fade); return;
            }
            Some(IntroNamingTransition::Load { .. } | IntroNamingTransition::ReturnLoad { .. }) => {
                fb.clear(Rgba::rgb(0, 0, 0)); return;
            }
            Some(IntroNamingTransition::In { fade }) => {
                let entry = self.name_entry.as_ref().expect("naming fade entry");
                entry.draw(fb); entry.apply_naming_fade(fb, fade, false); return;
            }
            _ => {}
        }
        // Naming screen overlays the scene.
        if let Some(entry) = &self.name_entry {
            entry.draw(fb);
            return;
        }
        // Scene background: only fill when not immediately overwritten by a full-screen
        // Controls Guide, Pikachu Intro, or Oak Speech backdrop (`blit_intro_screen`).
        if self.page >= GUIDE_PAGES && self.page + 3 < Self::oak_speech_start() {
            fb.clear(Rgba::rgb(0x18, 0x20, 0x28));
        }
        let texts = Self::page_texts();
        let Some(text) = self.current_text(&texts, player_name, rival_name) else { return };
        let d = Dialogue::new(&text);
        let pages = &d.pages;
        // The paragraph the printer is on — and, when that is the empty tail a
        // trailing `\p` leaves (`"…\p$"`), the one it was just printing: the
        // parked box keeps the last paragraph up with the cursor over it.
        let mut shown = self.sub.min(pages.len() - 1);
        let mut rem = self.revealed;
        if pages.get(shown).map(|p| p.char_len()).unwrap_or(0) == 0 && shown > 0 {
            // The parked tail: the paragraph just read stays fully printed
            // under the cursor (`revealed` counts the tail's own zero).
            shown -= 1;
            rem = pages[shown].char_len();
        }
        let last = &pages[shown];
        let last_rem = rem.min(Self::sub_len(last));
        let text_for_park = self.current_text(&texts, player_name, rival_name);
        let arrow = text_for_park
            .as_deref()
            .filter(|t| {
                let sub_len = pages.get(self.sub).map(|p| p.char_len()).unwrap_or(0);
                Self::intro_parked(t, self.revealed, self.sub, sub_len)
            })
            .and_then(|_| self.arrow_frames.checked_sub(self.arrow_delay));
        self.draw_intro_box(fb, last, last_rem, arrow, self.exit_fade());
        // 操作说明那一屏自己的翻页（M903）：那条淡的底色是 **`GetTextWindowPalette
        // (2)[15]`**（那一屏的蓝），不是黑 —— 所以不能借 `pika_fade` 那一遍。
        // 混的是 **BG 调色板 0-11 那一层**：原作选的调色板是 `PALETTES_OBJECTS |
        // 0xDFFF`，`0xDFFF` 里唯一清掉的是 bit 13 —— 顶条与那两条分隔线用的正是
        // 调色板 13（`CreateTopBarWindowLoadPalette(0, 30, 0, 13, …)` 与 case 7 那
        // 三行 `0xD00F`/`0xD002`/`0xD00E`），所以它们整条翻页都不跟着淡（真机
        // 逐帧读数：混的那一段 bbox 永远从 y=24 起、到 y=151 止，见 notes §1）。
        if let Some((bg, _obj)) = self.guide_flip_fade() {
            if bg > 0 {
                // 顶条那两行 + 上下各一条 8px 的分隔线行：调色板 13 的地盘。
                let start = 24 * SCREEN_W as usize * 4;
                let end = 152 * SCREEN_W as usize * 4;
                for px in fb.data[start..end].chunks_exact_mut(4) {
                    for c in 0..3 {
                        px[c] = crate::fade::blend5(px[c], GuideFlip::BLEND5[c], bg);
                    }
                }
            }
        }
        // The section's entry fade (`BeginNormalPaletteFade(PALETTES_ALL, 2,
        // 16, 0, 0)`, src/oak_speech.c:972): every palette — sprites included
        // — starts at black, and `BlendColors` steps it back in 5-bit space
        // (`((c * (16 - coeff)) >> 4)`, src/palette.c).
        if self.pika_fade > 0 {
            let keep = (16 - self.pika_fade) as u32;
            let lut: [u8; 32] = std::array::from_fn(|v5| {
                let n5 = ((v5 as u32) * keep) >> 4;
                ((n5 << 3) | (n5 >> 2)) as u8
            });
            crate::game::apply_rgb5_lut_to_fb(fb, &lut, 0xFF00_0000);
        }
        // 入场淡入：`BlendPalette(slot, RGB_BLACK, coeff)` —— 5bit 域里往黑里
        // 混 `coeff` 个十六分之一。`guide_entry_shown` = 16 时整屏黑。
        if self.guide_entry_shown > 0 {
            let coeff = self.guide_entry_shown as i32;
            let lut: [u8; 32] = std::array::from_fn(|v5| {
                let n5 = blend_entry(v5 as u16, 0, coeff) as u32;
                ((n5 << 3) | (n5 >> 2)) as u8
            });
            crate::game::apply_rgb5_lut_to_fb(fb, &lut, 0xFF00_0000);
        }
        // 那颗文字光标精灵最后画：它的调色板是 OBJ 那一半，两层 fade 都比背景慢
        // 一帧（`pika_fade_prev` / `guide_entry_prev`），所以它不在上面两遍里。
        if let Some((x, y, y2)) = self.text_cursor() {
            // 光标是 OBJ：`pika_fade_prev` 就是「背景的上一帧」那一半；两条过场
            // 链在手上时它自己给（同一条 OBJ 慢一帧的规矩），翻页那条链的底色是
            // 那一屏的蓝（[`GuideFlip::BLEND5`]）而不是黑。
            let (cursor_fade, cursor_target) = match self.guide_exit_fade() {
                Some((_bg, obj)) => (obj, [0, 0, 0]),
                None => match self.guide_flip_fade() {
                    Some((_bg, obj)) => (obj, GuideFlip::BLEND5),
                    None => (self.pika_fade_prev, [0, 0, 0]),
                },
            };
            draw_text_cursor(
                fb,
                x,
                y,
                y2,
                cursor_fade,
                cursor_target,
                self.guide_entry_prev,
            );
        }
        if let Some(IntroNamingTransition::Out { fade, .. }) = self.naming_transition.as_ref() {
            self.apply_intro_naming_fade(fb, fade);
        }
    }

    pub(in crate::game) fn apply_intro_naming_fade(&self, fb: &mut FrameBuffer, fade: &crate::fade::PaletteFade) {
        let offset = self.intro_portrait_offset();
        let n = Self::page_texts().len();
        let portrait = if (n + 1..=n + 3).contains(&self.page) { firered_data::intro_gen::RIVAL_PIC }
            else if self.player_female { firered_data::intro_gen::LEAF_PIC } else { firered_data::intro_gen::RED_PIC };
        for y in 0..160i32 { for x in 0..240i32 {
            let mut obj = false;
            // BG0's dialogue frame covers lower platform pixels; BG2's
            // opaque portrait covers its feet. All text arrows are BG0.
            if (96..if self.oak_box { 115 } else { 128 }).contains(&y) && (72 + offset..168 + offset).contains(&x) {
                let px = (x - 72 - offset) as usize;
                let py = (y - 96) as usize;
                let i = (px / 32 * 1024 + py * 32 + px % 32) * 4;
                obj = firered_data::intro_gen::PLATFORM[i + 3] != 0;
                let (sx, sy) = (x - 88 - offset, y - 16);
                if (0..64).contains(&sx) && (0..96).contains(&sy)
                    && portrait[(sy as usize * 64 + sx as usize) * 4 + 3] != 0 { obj = false; }
            }
            let c = fb.get_pixel(x as u32, y as u32).unwrap();
            let coeff = if obj { fade.obj_coeff() } else { fade.bg_coeff() };
            fb.set_pixel(x as u32, y as u32, crate::fade::blend_rgb(c, crate::fade::FadeColor::Black, coeff));
        }}
    }

    pub(in crate::game) fn sub_len(page: &[String]) -> usize {
        page.iter().map(|l| l.chars().count()).sum()
    }

    /// Dialogue box for the cut-scene: bottom panel, 2 lines at a time,
    /// typewriter by `revealed` chars within this sub-page.
    ///
    /// `fade` is the离场链's own two coefficients — `(BG, OBJ)` — for the pages
    /// the chain draws (see [`Self::exit_fade`]); it is `(0, 0)` everywhere else.
    pub(in crate::game) fn draw_intro_box(
        &self,
        fb: &mut FrameBuffer,
        lines: &[String],
        revealed: usize,
        arrow: Option<u32>,
        fade: (u8, u8),
    ) {
        if self.page < GUIDE_PAGES {
            self.draw_intro_guide(fb);
            return;
        }
        if self.page >= Self::oak_speech_start() {
            // 这一屏那一趟淡的底色：离场链（M901）往黑、NidoranF 那一段（M910）
            // 的白闪往白 —— 两条链不会同时在手上（白闪起于盒子印好之后，
            // 离场链那时早就走完了）。
            let color = if self.finale.is_none() && self.nidoran.is_some() {
                crate::fade::FadeColor::White
            } else {
                crate::fade::FadeColor::Black
            };
            self.draw_intro_standard_box(fb, lines, revealed, arrow, fade, self.oak_box, color);
            if let Some(finale) = self.finale.as_ref() {
                let mix = finale.window.as_ref().map(|f| f.bg_coeff()).unwrap_or(0);
                for y in 112..SCREEN_H { for x in 0..SCREEN_W {
                    let c = fb.get_pixel(x as u32, y as u32).unwrap();
                    fb.set_pixel(x as u32, y as u32, crate::fade::blend_rgb(c, crate::fade::FadeColor::Black, mix));
                }}
            }
            // M910：NidoranF 那一段的 OBJ 画在盒子**上面**（原作里它们的 OAM
            // priority / subpriority 都在盒子那一层前面 —— 盒子是 BG）。
            self.draw_nidoran(fb);
            return;
        }
        if self.page + 3 >= Self::oak_speech_start() {
            self.draw_intro_pikachu(fb, lines, revealed, fade);
            return;
        }
        let box_y = SCREEN_H - 2 * 16 - 12;
        let bg = Rgba::rgb(0xF8, 0xF8, 0xF8);
        let border = Rgba::rgb(0x60, 0x60, 0x60);
        for y in box_y..SCREEN_H {
            for x in 0..SCREEN_W {
                let edge = y == box_y || y == SCREEN_H - 1 || x == 0 || x == SCREEN_W - 1;
                fb.set_pixel(x as u32, y as u32, if edge { border } else { bg });
            }
        }
        let ink = Rgba::rgb(0x58, 0x58, 0x58);
        // Show at most the last 2 lines of this sub-page window (the box is
        // 2 lines tall; earlier lines scroll off like the original's box).
        let start = lines.len().saturating_sub(2);
        let mut remaining = revealed;
        for (i, line) in lines.iter().enumerate().skip(start) {
            let take = remaining.min(line.chars().count());
            let shown: String = line.chars().take(take).collect();
            crate::battle::draw_text(fb, 12, box_y + 8 + (i - start) as i32 * 16, &shown, ink);
            remaining -= take;
        }
    }

    /// The controls guide's pages (`ControlsGuide_LoadPage1` /
    /// `Task_ControlsGuide_LoadPage`, src/oak_speech.c:797-837): the shared
    /// background art (flat stdpal_2 index 15 blue with the guide's own tileset
    /// art at (1,3) 5x16), the top bar, and one 30x4 window (page 1) or three
    /// windows (pages 2 and 3) of white text — `sTextColor_White` = {0, 1, 2},
    /// at pen (2, 0) / (6, 0) with line spacing 1, so the line pitch is 15.
    /// The page's own OBJ cursor blinks at (225, 145), the same sprite the
    /// Pikachu pages put at (221, 141).
    pub(in crate::game) fn draw_intro_guide(&self, fb: &mut FrameBuffer) {
        blit_intro_screen(
            fb,
            match self.page {
                0 => firered_data::intro_gen::CONTROLS_GUIDE_1,
                1 => firered_data::intro_gen::CONTROLS_GUIDE_2,
                _ => firered_data::intro_gen::CONTROLS_GUIDE_3,
            },
        );
        // Page 1 prints two strings into the bar (`TopBarWindowPrintTwoStrings`):
        // "CONTROLS" on the left in FONT_NORMAL at pen (4, 1) and the button
        // hint on the right; pages 2 and 3 print the hint alone
        // (`TopBarWindowPrintString`). Both use `sTopBarWindowTextColors`-style
        // {15, 1, 2} — white ink, grey shadow.
        let white = Rgba::rgb(255, 255, 255);
        // `sTextColor_White` = {0, 1, 2}: white ink over the *dark* grey
        // (stdpal_0 index 2), unlike the field box's index-3 shadow.
        let grey = text_window_ink();
        // 翻页那条链上，顶条比这一屏**早 8 帧**换成新页的（`LoadPage` 那一帧；
        // `self.page` 要到链的第 28 帧才换）—— 第 1↔2 两条方向上看得见，2↔3
        // 两条的顶条本来就是同一串字。
        let bar_page = self
            .guide_flip
            .map(|f| f.bar_page(self.page))
            .unwrap_or(self.page);
        if bar_page == 0 {
            crate::battle::draw_text_shadow_ls(fb, 4, 1, "CONTROLS", white, grey, 0);
            self.draw_intro_top_bar_right(fb, "\u{24B6}NEXT");
        } else {
            self.draw_intro_top_bar_right(fb, "\u{24B6}NEXT \u{24B7}BACK");
        }
        // The windows' texts (`FillWindowPixelBuffer(PIXEL_FILL(0))`: the fill
        // is transparent, so only the glyphs are drawn).
        let texts = guide_texts(self.page);
        for ((x, y, w, h, pen_x, pen_y), text) in guide_windows(self.page).iter().zip(texts) {
            let _ = (w, h);
            let mut pen = (*x * 8 + pen_x, *y * 8 + pen_y);
            for line in GameText::new(text).pages().iter().flatten() {
                crate::battle::draw_text_shadow_ls(fb, pen.0, pen.1, line, white, grey, 0);
                pen.1 += 15; // maxLetterHeight 14 + lineSpacing 1
            }
        }
        // The page's own cursor sprite (`CreateTextCursorSprite(0, 230, 149,
        // 0, 0)`, src/oak_speech.c:779): centre (233,153), cell (225,145) — an
        // OBJ, so it is drawn after the fades (`IntroScene::draw`), not here.
    }

    /// The Pikachu pages' screen (`Task_PikachuIntro_LoadPage1`,
    /// src/oak_speech.c:940-990): BG1's `pikachu_intro` tilemap at (0,2), the
    /// 28x15 window at (1,4) whose fill is transparent (palette 15's index 0 —
    /// the page's art shows through it) and, above them all, the animated
    /// Pikachu (three sprites, body then ears then eyes — equal OBJ priority,
    /// so creation order decides). The text prints at pen (3,5) with
    /// `sTextColor_DarkGray` = {bg 0, fg 2, shadow 3} (oak_speech.c:332).
    ///
    /// `fade` is the exit chain's own `(BG, OBJ)` pair: the art, the bar and the
    /// text are BG (mixes while the chain fades the section out) and the three
    /// pieces are OBJ (their half of the same fade runs a frame behind, M862).
    pub(in crate::game) fn draw_intro_pikachu(
        &self,
        fb: &mut FrameBuffer,
        lines: &[String],
        revealed: usize,
        fade: (u8, u8),
    ) {
        // BG1: the page's own art. The 28x15 window is *filled* with
        // `PIXEL_FILL(0)` (src/oak_speech.c:962) — palette index 0, which a BG
        // layer renders as transparent — so the art is what shows inside the
        // box, frame and all; only the text sits over it (M604, measured
        // against the ROM's settled page).
        blit_intro_screen(fb, firered_data::intro_gen::PIKA_BG);
        // The page's own cursor (`CreateTextCursorSprite(0, 226, 145, 0, 0)`,
        // src/oak_speech.c:968): a 16x16 OBJ at centre (229,149) — its cell's
        // top-left is (221,141) — which only bobs (`text_cursor_y2`), from the
        // same page clock the pieces run on. Drawn after the fades, like the
        // guide's (`IntroScene::draw`).
        // BG0: the top bar. Page 1 prints `gText_ABUTTONNext` alone; pages 2
        // and 3 add the B ("ⒷBACK") — `TopBarWindowPrintString`
        // (src/oak_speech.c:954, :1035).
        let first = self.page == Self::oak_speech_start() - 3;
        self.draw_intro_top_bar(
            fb,
            if first { "\u{24B6}NEXT" } else { "\u{24B6}NEXT \u{24B7}BACK" },
        );
        // …then the box's text, `sTextColor_DarkGray` = {bg 0, fg 2, shadow 3}
        // (oak_speech.c:332) at pen (3,5).
        let (win_x, win_y) = (8i32, 32i32);
        let ink = text_window_ink(); // index 2 DARK_GRAY
        let shadow = text_window_shadow(); // index 3 LIGHT_GRAY
        // The page's own line pitch: `AddTextPrinterParameterized4(…,
        // FONT_NORMAL, 3, 5, 1, 0, …)` (src/oak_speech.c:967) — FONT_NORMAL's
        // 14-px letters with no line spacing, one less than the field box's
        // own 15 (measured off the ROM's rows: 40, 54, 68, … 138).
        const LINE_PX: i32 = 14;
        let mut remaining = revealed;
        let mut pen = (win_x + 3, win_y + 5);
        for line in lines.iter() {
            // A blank line is a real line here (the pika pages separate their
            // paragraphs with `\n\n`): it takes no characters from the reveal
            // but still moves the pen.
            let take = remaining.min(line.chars().count());
            if take > 0 {
                let shown: String = line.chars().take(take).collect();
                crate::battle::draw_text_shadow_ls(fb, pen.0, pen.1, &shown, ink, shadow, 0);
            }
            remaining -= take;
            pen = (win_x + 3, pen.1 + LINE_PX);
        }
        // `BLDALPHA` while a flip is in flight: BG0 (the window, i.e. the
        // text) mixes into the BG1 art at `eva` sixteenths, so each pixel the
        // text owns is pulled back toward the art behind it. The bar's own
        // region blends too, but BG1 there is the guide's leftover bar — the
        // same blue — so it reads unchanged. OBJ is not a blend target, so the
        // pieces and the cursor stay at full strength.
        let eva = self.flip.map(|f| f.eva()).unwrap_or(16);
        if eva < 16 {
            let art = firered_data::intro_gen::PIKA_BG;
            for y in win_y..win_y + 120 {
                for x in win_x..win_x + 224 {
                    let o = (y as usize * SCREEN_W as usize + x as usize) * 4;
                    let Some(p) = fb.get_pixel(x as u32, y as u32) else { continue };
                    let (ar, ag, ab) = (art[o], art[o + 1], art[o + 2]);
                    if (p.r, p.g, p.b) == (ar, ag, ab) {
                        continue; // art pixels are BG1's own: the mix is a no-op
                    }
                    let mix = |c: u8, a: u8| ((c as u32 * eva + a as u32 * (16 - eva)) / 16) as u8;
                    fb.set_pixel(
                        x as u32,
                        y as u32,
                        Rgba::new(mix(p.r, ar), mix(p.g, ag), mix(p.b, ab), 255),
                    );
                }
            }
        }
        // OBJ: the three pieces at their own top-lefts (the ROM's centres are
        // (16,17), (16,9) and (24,13)), drawn on the frame their `AnimCmd`
        // tables have reached — and *last*, because their OAM priority equals
        // the bar's BG0 priority and the GBA draws the OBJ on top of a tie
        // (the ears sit over the blue bar). `SpriteCB_Pikachu`
        // (src/oak_speech.c:1899) copies the body's `animCmdIndex` into the
        // ears' and eyes' `y2`, and `y2` is whole pixels in the OAM
        // (src/sprite.c:346) — so they ride the body's 1px bob.
        //
        // 离场链那一段的 BG 那一半混色：`BlendPalette` 在 5 位域里把**已经画好的
        // 那一屏**（BG1 的画 + BG0 的顶条与文字）往黑里拉 `fade.0` 个十六分之一
        // ——sprite 还没画，所以这一遍不会连它们一起混（OBJ 走自己的那一半）。
        if fade.0 > 0 {
            apply_black_fade(fb, fade.0 as i32);
        }
        let ride = self.pika_body.cmd_index().max(0) as i32;
        let body = self.pika_body.image(firered_data::sprite_anims::PIKACHU_BODY_ANIM).unwrap_or(0);
        let ears = self.pika_ears.image(firered_data::sprite_anims::PIKACHU_EARS_ANIM).unwrap_or(0);
        let eyes = self.pika_eyes.image(firered_data::sprite_anims::PIKACHU_EYES_ANIM).unwrap_or(0);
        blit_intro_sprite_frame(
            fb,
            firered_data::intro_gen::PIKACHU_BODY,
            32,
            32,
            32,
            body,
            0,
            1,
            fade.1,
        );
        blit_intro_sprite_frame(
            fb,
            firered_data::intro_gen::PIKACHU_EARS,
            32,
            32,
            16,
            ears,
            0,
            1 + ride,
            fade.1,
        );
        blit_intro_sprite_frame(
            fb,
            firered_data::intro_gen::PIKACHU_EYES,
            32,
            16,
            8,
            eyes,
            16,
            9 + ride,
            fade.1,
        );
    }

    /// The intro pages' top bar (`CreateTopBarWindowLoadPalette(0, 30, 0, 13,
    /// 0x1C4)`): 30x2 tiles at the screen's top, filled with stdpal_2 index 15
    /// — measured (0,123,198) — carrying a right-aligned string in FONT_SMALL,
    /// its button glyphs blitted from the keypad sheet (`DrawKeypadIcon`).
    pub(in crate::game) fn draw_intro_top_bar(&self, fb: &mut FrameBuffer, bar: &str) {
        self.fill_intro_top_bar(fb);
        self.draw_intro_top_bar_right(fb, bar);
    }

    /// The bar's own two tile rows (`FillWindowPixelBuffer` with palette 15 =
    /// stdpal_2's (0,123,198)) without any string.
    pub(in crate::game) fn fill_intro_top_bar(&self, fb: &mut FrameBuffer) {
        for y in 0..16i32 {
            for x in 0..SCREEN_W {
                fb.set_pixel(x as u32, y as u32, Rgba::rgb(0, 123, 198));
            }
        }
    }

    /// A bar string right-aligned in FONT_SMALL, its button glyphs blitted from
    /// the keypad sheet (`DrawKeypadIcon`) — the {15, 1, 2} colours the ROM's
    /// bar prints with.
    pub(in crate::game) fn draw_intro_top_bar_right(&self, fb: &mut FrameBuffer, bar: &str) {
        let bar_w: i32 = bar
            .chars()
            .map(|c| match c {
                '\u{24B6}' => 8,
                '\u{24B7}' => 8,
                _ => LatinFont::code_char(c).map(|k| SmallFont::width(k) as i32).unwrap_or(5),
            })
            .sum();
        let mut bx = SCREEN_W - bar_w - 4;
        for ch in bar.chars() {
            match ch {
                '\u{24B6}' | '\u{24B7}' => {
                    // The A/B cells sit at the sheet's (0,1) and (8,1): the
                    // `sKeypadIcons` tile offsets (0x0 / 0x1) land elsewhere in
                    // a 128-px-wide bitmap reading, so the offset here is
                    // measured off the ROM's own bar (matched patch by patch).
                    // Their indices are the standard palette's — 1 body
                    // (white), 2 outline — which is what the ROM's bar shows.
                    let (ox, oy) = if ch == '\u{24B6}' { (0usize, 1usize) } else { (8, 1) };
                    for y in 0..12usize {
                        for x in 0..8usize {
                            let (sx, sy) = (ox + x, oy + y);
                            let b = firered_data::font::KEYPAD_ICONS[sy * 64 + sx / 2];
                            let v = if sx % 2 == 0 { b >> 4 } else { b & 0xF };
                            if v != 0 {
                                let c = firered_data::text_codes::WINDOW_PALETTE[v as usize];
                                fb.set_pixel(
                                    (bx + x as i32) as u32,
                                    (2 + y as i32) as u32,
                                    Rgba::rgb(c[0], c[1], c[2]),
                                );
                            }
                        }
                    }
                    bx += 8;
                }
                _ => {
                    if let Some(code) = SmallFont::code_char(ch) {
                        // The letters sit one row above the button glyphs'
                        // own cell (measured: the ROM's "NEXT" ink is rows
                        // 5..11 with its shadow on 12, the icons' 5..12).
                        crate::battle::draw_glyph_small(
                            fb,
                            bx,
                            1,
                            code,
                            Rgba::rgb(255, 255, 255),
                            Rgba::rgb(99, 99, 99),
                        );
                        bx += SmallFont::width(code) as i32;
                    } else {
                        bx += 5;
                    }
                }
            }
        }
    }

    /// The intro's own pages on the *standard* field box: the same frame, the
    /// same window and the same pen as the overworld's messages
    /// (`OakSpeechPrintMessage`, src/oak_speech.c:1124-1136: `DrawDialogueFrame`
    /// + `AddTextPrinterParameterized2(… FONT_MALE … TEXT_COLOR_DARK_GRAY,
    /// TEXT_COLOR_WHITE, TEXT_COLOR_LIGHT_GRAY)`).
    ///
    /// `fade` is the exit chain's `(BG, OBJ)` pair (the backdrop and the
    /// portrait are BG2/BG1, the platform's three pieces OBJ) and `box` is
    /// whether the message's own box has been printed yet — the chain reaches
    /// this screen at its 146th frame and prints on its 289th.
    pub(in crate::game) fn draw_intro_standard_box(
        &self,
        fb: &mut FrameBuffer,
        lines: &[String],
        revealed: usize,
        arrow: Option<u32>,
        fade: (u8, u8),
        box_up: bool,
        color: crate::fade::FadeColor,
    ) {
        // The Oak speech's screen: the shared backdrop on BG1, then Oak's
        // portrait — BG2 tiles in palette 6, loaded by `LoadTrainerPic(OAK_PIC,
        // 0)` at the position the ROM puts it (measured off the scene: the
        // portrait's own (5,7) lands on screen (93,23), so the 64x96 cell's
        // origin is (88,16)).
        //
        // 底图、立绘、盒子都是 **BG** 调色板，所以它们画完之后由**一遍**整屏淡
        // （`apply_fade`，`fade.0`）一起混：`UpdateNormalPaletteFade` 一帧只走
        // 一半，BG 那一半就是这个数。平台/精灵/球/粒子是 OBJ（`fade.1`），画在
        // 这一遍**之后**、各自混自己那一半 —— 平台那三块的 ink 到 y=114 为止、
        // 盒子的框从 y=115 起（量出来的），两者不重叠，所以先后不影响结果
        // （原作里盒子是 BG0、平台是 OBJ priority 2）。
        blit_intro_screen(fb, firered_data::intro_gen::OAK_BG);
        // 整屏那一遍淡（BG 调色板 0..15）就盖在底色上 —— 这一趟的 `fade.0`。
        // 立绘（BG2）与盒子（BG0）各自带着同一个系数画（`blit_intro_sprite` 与
        // `draw_field_message_frame_mixed`），平台/精灵/球/粒子是 OBJ，按 `fade.1`。
        apply_fade(fb, self.finale.as_ref().map(|f| f.backdrop.bg_coeff()).unwrap_or(fade.0) as i32, color);
        // The platform is OBJ (three `gOamData_AffineOff_ObjBlend_32x32` pieces)
        // and sits *behind* the portrait: `CreatePikachuOrPlatformSprites` puts
        // the pieces at `i * 32 + 88`, y 112 = the *centre* of a 32x32 OAM (so
        // their top-left is (72 + 32i, 96)), and the OAM priority (2) is behind
        // BG2's (1) — measured: the portrait's feet cover it.
        self.draw_intro_platform(fb, self.finale.as_ref().map(|f| f.backdrop.obj_coeff()).unwrap_or(fade.1), color);
        // The portrait cell is (88, 16) for all three. The gender question
        // shows *nobody*: `Task_OakSpeech_AskPlayerGender` calls
        // `ClearTrainerPic()` before printing it (src/oak_speech.c:1052). The
        // player's own portrait comes up only afterwards, on the naming page
        // (`Task_OakSpeech_LoadPlayerPic`, `LoadTrainerPic(RED / LEAF, 0)`).
        let portrait = if self.gender_page() {
            None
        } else if matches!(self.page, p if (Self::page_texts().len() + 1..=Self::page_texts().len() + 3).contains(&p)) {
            Some(firered_data::intro_gen::RIVAL_PIC)
        } else if self.page > Self::gender_page_index() {
            Some(if self.player_female {
                firered_data::studio_intro_art::portrait("leaf")
            } else {
                firered_data::studio_intro_art::portrait("red")
            })
        } else {
            Some(firered_data::studio_intro_art::portrait("oak"))
        };
        if let Some(portrait) = portrait {
            if let Some(finale) = self.finale.as_ref() { finale.draw_portrait(fb, portrait); }
            else { blit_intro_sprite(fb, portrait, 64, 96, 88 + self.intro_portrait_offset(), 16, fade.0, color); }
        }
        if !box_up {
            // 盒子要等 `OakSpeechPrintMessage`（离场链的第 289 帧）才画：在那之前
            // Oak 那一屏只有底图、立绘与平台。到盒子落地时那条淡入早走完了
            // （链的第 202 帧），`fade` 是 `(0, 0)`。
            return;
        }
        // **盒子不挨那一遍淡**：量出来的（docs/regression-m910 §1）—— M910 的白闪
        // 走到最白那几帧里，真机盒子那一块（框的 (74,115,165)/(165,214,231) 与
        // 文字的 (99,99,99)）与闪之前**逐字节相同**，而底图/立绘/平台/精灵都跟着
        // 走。原作那条淡的掩码是 `0xFFFF1FFF`，理论上 BG 全部都在里面 —— 但没有
        // 第三条证据能说清窗口调色板为什么躲开了它，所以门控怎么量就怎么画：
        // 盒子（含文字与等待光标）按本色画，不混。
        draw_field_message_frame(fb, false);
        let (win_x, win_y) = (16i32, 120i32);
        for y in 0..32i32 {
            for x in 0..208i32 {
                fb.set_pixel((win_x + x) as u32, (win_y + y) as u32, Rgba::rgb(255, 255, 255));
            }
        }
        if self.gender_page() && self.gender_menu_open {
            self.draw_gender_window(fb);
        }
        let n = Self::page_texts().len();
        if (self.page == n || self.page == n + 2) && self.name_confirm_open {
            self.draw_name_menu(fb, &["YES", "NO"], self.name_confirm_cursor, 48, 32, 2);
        } else if let Some(row) = self.rival_choices {
            self.draw_name_menu(fb, &["NEW NAME", "GREEN", "GARY", "KAZ", "TORU"], row, 96, 80, 1);
        }
        let ink = text_window_ink(); // TEXT_COLOR_DARK_GRAY (stdpal_0 index 2)
        let shadow = text_window_shadow(); // TEXT_COLOR_LIGHT_GRAY (index 3)
        let start = lines.len().saturating_sub(2);
        let mut remaining = revealed;
        let mut pen = (win_x, win_y + 1);
        for (i, line) in lines.iter().enumerate().skip(start) {
            let take = remaining.min(line.chars().count());
            let shown: String = line.chars().take(take).collect();
            let y = win_y + 1 + (i - start) as i32 * FIELD_LINE_PX;
            // No letter spacing: `RenderText` adds it only for Japanese
            // (src/text.c:840-856), and the ROM's own line says so — "People
            // affectionately refer to me" ends on x 200 there, 216 with the
            // battle printer's +1 (measured against the Oak page).
            crate::battle::draw_text_shadow_ls(fb, win_x, y, &shown, ink, shadow, 0);
            if take > 0 {
                let mut pen_x = win_x;
                for ch in shown.chars() {
                    if let Some(code) = LatinFont::code_char(ch) {
                        pen_x += LatinFont::width(code) as i32;
                    } else {
                        pen_x += 8;
                    }
                }
                pen = (pen_x, y);
            }
            remaining -= take;
        }
        if let Some(frames) = arrow {
            // 等待光标只在停等的页上；M910 那个窗口里它不在（消息还在打字），
            // 而它出现的那几页（页面 8/9 的停等）`fade` 已经是 `(0, 0)`。
            draw_down_arrow(fb, pen.0, pen.1, frames);
        }
    }

    /// The platform's three OBJ pieces (`CreatePikachuOrPlatformSprites`,
    /// src/oak_speech.c:1932-1943: `CreateSprite(..., i * 32 + 88, 112, 1)`,
    /// 32x32 OAMs whose top-left is (72 + 32i, 96)), drawn with the OBJ half of
    /// whatever fade is running.
    ///
    /// `Task_OakSpeech_FadeOutOak` leaves BG2-over-(BG1|OBJ) alpha with the OBJ
    /// weight at zero (`CreateFadeInTask`'s `BLDALPHA_BLEND(16, 0)`,
    /// src/oak_speech.c:1620) — measured off the gender page's own frame: its
    /// platform spot shows the *backdrop* (66,140,132), not the platform's pale
    /// green. It comes back with the player's portrait on the next page
    /// (`Task_OakSpeech_LoadPlayerPic`).
    pub(in crate::game) fn intro_portrait_offset(&self) -> i32 {
        let n = Self::page_texts().len();
        // CB2_ReturnFromNamingScreen case 6 restores both player and rival
        // at BG2 x=-60, with matching OBJ platform offset +60.
        if self.page == n { 60 }
        else if (n + 1..=n + 3).contains(&self.page) { self.rival_shift as i32 }
        else { 0 }
    }

    pub(in crate::game) fn draw_intro_platform(&self, fb: &mut FrameBuffer, mix: u8, color: crate::fade::FadeColor) {
        if self.gender_page() {
            return;
        }
        for cell in 0..3 {
            let piece = &firered_data::intro_gen::PLATFORM[cell * 32 * 32 * 4..];
            blit_intro_sprite(fb, piece, 32, 32, 72 + cell as i32 * 32 + self.intro_portrait_offset(), 96, mix, color);
        }
    }

    /// M910：NidoranF 那一段的 OBJ（精灵、开球粒子、球）。原作的画序是 OAM 的
    /// `priority` 先、`subpriority` 再、同码时 `y` 小的在前（`SortSprites`，
    /// src/sprite.c:368-430）：
    ///
    /// | sprite | priority | subpriority | 键 |
    /// |---|---|---|---|
    /// | 平台三块 | 2 | 1 | 0x201 |
    /// | **精灵** | 1 | 1 | 0x101 |
    /// | 粒子 | 0 | 0 | 0x000 |
    /// | **球** | 0 | 0 | 0x000 |
    ///
    /// 粒子与球同码，按 `y` 排：球的 OAM y 是 66-16 = 50（`gOamData` 的
    /// `AFFINE_DOUBLE`，中心在 sprite 的 x/y 上）、粒子是 61-4 = 57 —— 所以球在
    /// 粒子前面。画的时候从后往前刷：平台（在 `draw_intro_standard_box` 里）→
    /// 精灵 → 粒子 → 球。
    ///
    /// 白闪那一趟（`Nidoran::fade`）的 OBJ 系数混在每一块上：原作那条淡的
    /// `selectedPalettes` 是 `0xFFFF1FFF`（BG 全部 + OBJ 0..12），精灵身上那条
    /// 自己那条 `BlendPalette` 每帧都被它重写，量出来的精灵读数就是这一半
    /// （docs/regression-m910 §1.3）。
    pub(in crate::game) fn draw_nidoran(&self, fb: &mut FrameBuffer) {
        let Some(n) = self.nidoran.as_ref() else { return };
        let obj = n.fade().1;
        let (pink, mon_coeff) = n.mon_tint();
        // 精灵（`DecompressPicFromTable(&gMonFrontPicTable[INTRO_SPECIES], …)`）：
        // `BATTLER_AFFINE_EMERGE` 按中心缩放（与对战送出那一套**同一个**渲染，
        // `crate::battle::blit_affine_mon`）。
        if let Some((x, y, x2, y2, scale)) = n.mon() {
            let target = if pink {
                Nidoran::BALL_OPEN_PINK
            } else {
                crate::fade::FadeColor::White.target5()
            };
            let packed_nidoran = if cfg!(target_os = "none") {
                firered_data::icons::IconDb::shared().front_packed("NIDORAN_F", 0)
            } else {
                None
            };
            if let Some(packed) = packed_nidoran {
                crate::battle::blit_affine_mon_src(
                    fb,
                    x + x2,
                    y + y2,
                    scale,
                    None,
                    crate::battle::MonArt::Packed(packed),
                    |r, g, b| {
                        crate::fade::blend_rgb_target(Rgba::new(r, g, b, 255), target, mon_coeff)
                    },
                );
            } else if let Some(art) = firered_data::icons::IconDb::shared().front("NIDORAN_F") {
                crate::battle::blit_affine_mon(
                    fb,
                    x + x2,
                    y + y2,
                    scale,
                    None,
                    art,
                    |r, g, b| {
                        crate::fade::blend_rgb_target(Rgba::new(r, g, b, 255), target, mon_coeff)
                    },
                );
            }
        }
        // 开球那一下的 16 个粒子（`AnimateBallOpenParticlesForPokeball(sprite->x,
        // sprite->y - 5, sprite->oam.priority, subpriority)`，src/pokeball.c:1064）
        // 与球本身**同一趟排**：粒子拿的是球的 `oam.priority`（开场 = 0，精灵是
        // 1），所以球 / 粒子 / 精灵三层里球与粒子同层，谁在前由引擎的
        // `SortSprites` 定 —— 同一层按 `oam.y` **大的在前**、并列时保持建序
        // （先建的在前，插入排序是稳定的，src/sprite.c:368-412）。按
        // （`oam.y` 升序、建序降序）画就是这个顺序。
        enum Layer {
            Ball(usize),
            Particle(u32),
        }
        let mut layers: Vec<(i32, u32, Layer)> = Vec::new();
        if let Some(frame) = n.ball_frame().or_else(|| n.recall_ball_frame()) {
            // 球是 16x16 的 **affine-double**（`sBallOamData` 的
            // `affineMode = ST_OAM_AFFINE_DOUBLE`）——显示框是 32x32，所以
            // `centerToCornerVec` 是 ±16（`CalcCenterToCornerVec` 把 double 的
            // 那对翻倍，src/sprite.c:683-696），`oam.y = 66 - 16`。建序最靠前。
            layers.push((Nidoran::BALL_Y - 16, 0, Layer::Ball(frame)));
        }
        for (y, i) in crate::ball_anim::ball_open_particle_order(
            Nidoran::BALL_X,
            Nidoran::BALL_Y - 5,
            n.frame,
            n.particles_release(),
        ) {
            layers.push((y, i + 1, Layer::Particle(i)));
        }
        layers.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)));
        for (_, _, layer) in layers {
            match layer {
                Layer::Ball(frame) => crate::ball_anim::draw_ball_frame_mixed(
                    fb,
                    Nidoran::BALL_X,
                    Nidoran::BALL_Y,
                    crate::ball_anim::BallKind::Poke,
                    frame,
                    obj,
                ),
                Layer::Particle(i) => crate::ball_anim::draw_ball_open_particle_mixed(
                    fb,
                    Nidoran::BALL_X,
                    Nidoran::BALL_Y - 5,
                    crate::ball_anim::BallKind::Poke,
                    i,
                    n.frame,
                    n.particles_release(),
                    obj,
                ),
            }
        }
    }
}
