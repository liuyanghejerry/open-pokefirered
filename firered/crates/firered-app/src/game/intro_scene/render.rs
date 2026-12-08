//! Opening sequence compositing and screen drawing.
use super::*;

#[cfg_attr(all(target_os = "none", target_arch = "arm"), instruction_set(arm::a32))]
#[cfg_attr(target_os = "none", link_section = ".iwram")]
#[cfg_attr(target_os = "none", optimize(size))]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
unsafe fn blend_pika_text_4bpp_iwram(
    base_ptr: *mut u32,
    src4: *const u8,
    pal_u32: *const u32,
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
    ink_w: u32,
    shadow_w: u32,
    eva: u32,
) {
    let inv_eva = 16 - eva;
    let mut y = y0;
    while y < y1 {
        let row_off = y * (SCREEN_W as usize);
        let row_ptr = unsafe { base_ptr.add(row_off) };
        let mut x = x0;
        while x < x1 {
            let pw = unsafe { *row_ptr.add(x) };
            if pw == ink_w || pw == shadow_w {
                let px_idx = row_off + x;
                let b4 = unsafe { *src4.add(px_idx >> 1) };
                let idx = if (px_idx & 1) == 0 {
                    (b4 >> 4) as usize
                } else {
                    (b4 & 0xF) as usize
                };
                let aw = unsafe { *pal_u32.add(idx) };
                if pw != aw {
                    let r = (((pw & 0xFF) * eva + (aw & 0xFF) * inv_eva) >> 4) as u8;
                    let g = ((((pw >> 8) & 0xFF) * eva + ((aw >> 8) & 0xFF) * inv_eva) >> 4) as u8;
                    let b =
                        ((((pw >> 16) & 0xFF) * eva + ((aw >> 16) & 0xFF) * inv_eva) >> 4) as u8;
                    unsafe {
                        *row_ptr.add(x) = u32::from_le_bytes([r, g, b, 255]);
                    }
                }
            }
            x += 1;
        }
        y += 1;
    }
}

#[cfg_attr(all(target_os = "none", target_arch = "arm"), instruction_set(arm::a32))]
#[cfg_attr(target_os = "none", link_section = ".iwram")]
#[cfg_attr(target_os = "none", optimize(size))]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
unsafe fn remap_two_colors_rect_iwram(
    base_ptr: *mut u32,
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
    old_a: u32,
    new_a: u32,
    old_b: u32,
    new_b: u32,
) {
    const GUIDE_BLUE_W: u32 = u32::from_le_bytes([0, 123, 198, 255]);
    let can_skip_blue = old_a != GUIDE_BLUE_W && old_b != GUIDE_BLUE_W;
    let mut y = y0;
    while y < y1 {
        let row_ptr = unsafe { base_ptr.add(y * (SCREEN_W as usize)) };
        let mut x = x0;
        if can_skip_blue {
            while x + 4 <= x1 {
                unsafe {
                    let p0 = *row_ptr.add(x);
                    let p1 = *row_ptr.add(x + 1);
                    let p2 = *row_ptr.add(x + 2);
                    let p3 = *row_ptr.add(x + 3);
                    if ((p0 ^ GUIDE_BLUE_W)
                        | (p1 ^ GUIDE_BLUE_W)
                        | (p2 ^ GUIDE_BLUE_W)
                        | (p3 ^ GUIDE_BLUE_W))
                        != 0
                    {
                        if p0 != GUIDE_BLUE_W {
                            if p0 == old_a {
                                *row_ptr.add(x) = new_a;
                            } else if p0 == old_b {
                                *row_ptr.add(x) = new_b;
                            }
                        }
                        if p1 != GUIDE_BLUE_W {
                            if p1 == old_a {
                                *row_ptr.add(x + 1) = new_a;
                            } else if p1 == old_b {
                                *row_ptr.add(x + 1) = new_b;
                            }
                        }
                        if p2 != GUIDE_BLUE_W {
                            if p2 == old_a {
                                *row_ptr.add(x + 2) = new_a;
                            } else if p2 == old_b {
                                *row_ptr.add(x + 2) = new_b;
                            }
                        }
                        if p3 != GUIDE_BLUE_W {
                            if p3 == old_a {
                                *row_ptr.add(x + 3) = new_a;
                            } else if p3 == old_b {
                                *row_ptr.add(x + 3) = new_b;
                            }
                        }
                    }
                }
                x += 4;
            }
        }
        while x < x1 {
            unsafe {
                let p = *row_ptr.add(x);
                if p == old_a {
                    *row_ptr.add(x) = new_a;
                } else if p == old_b {
                    *row_ptr.add(x) = new_b;
                }
            }
            x += 1;
        }
        y += 1;
    }
}

impl IntroScene {
    pub(in crate::game) fn gba_mode3_hw_fade(&self) -> Option<(u64, bool, u8)> {
        if self.rival_player_transition.is_some()
            || self.player_rival_transition.filter(|f| *f >= 1).is_some()
            || self.gender_transition.is_some()
            || self.player_intro_transition.filter(|f| *f >= 2).is_some()
        {
            return None;
        }
        match self.naming_transition.as_ref() {
            Some(IntroNamingTransition::Load { .. } | IntroNamingTransition::ReturnLoad { .. }) => {
                return Some((0, false, 16));
            }
            Some(IntroNamingTransition::In { fade }) => {
                let entry = self.name_entry.as_ref()?;
                let base_key = entry.fade_stable_mode3_key()?;
                let evy = ((u16::from(fade.bg_coeff()) + u16::from(fade.obj_coeff())) / 2)
                    .min(16) as u8;
                return Some((base_key, false, evy));
            }
            Some(IntroNamingTransition::ReturnOut { fade }) => {
                let evy = ((u16::from(fade.bg_coeff()) + u16::from(fade.obj_coeff())) / 2)
                    .min(16) as u8;
                return Some((0, false, evy));
            }
            Some(IntroNamingTransition::ReturnIn { fade }) => {
                let n = Self::page_texts_len();
                let who: u64 = if self.page == n + 2 {
                    2
                } else if self.player_female {
                    1
                } else {
                    0
                };
                let evy = ((u16::from(fade.bg_coeff()) + u16::from(fade.obj_coeff())) / 2)
                    .min(16) as u8;
                return Some((0xA455_0000_0000_0000 | (who << 16), false, evy));
            }
            Some(IntroNamingTransition::Out { fade, .. }) => {
                let evy = ((u16::from(fade.bg_coeff()) + u16::from(fade.obj_coeff())) / 2)
                    .min(16) as u8;
                return Some((0, false, evy));
            }
            Some(
                IntroNamingTransition::Pending { .. } | IntroNamingTransition::ReturnPending { .. },
            )
            | None => {}
        }
        if self.name_entry.is_some() {
            return None;
        }
        if self.page < GUIDE_PAGES && self.guide_flip.is_none() {
            let (gex_bg, gex_obj) = self.guide_exit_fade().unwrap_or((0, 0));
            let gex = ((u16::from(gex_bg) + u16::from(gex_obj)) / 2) as u8;
            let ge = ((u16::from(self.guide_entry_shown) + u16::from(self.guide_entry_prev)) / 2) as u8;
            let pf = ((u16::from(self.pika_fade) + u16::from(self.pika_fade_prev)) / 2) as u8;
            let evy = ge.max(pf).max(gex).min(16);
            if evy > 0 {
                let base_key = if gex > 0 && ge == 0 && pf == 0 {
                    0
                } else {
                    0xA105_0000_0000_0000 | (self.page as u64)
                };
                return Some((base_key, false, evy));
            }
        }
        if let Some(exit) = &self.exit {
            if !exit.cleared && !exit.loaded {
                let (bg, obj) = self.exit_fade();
                let ex = ((u16::from(bg) + u16::from(obj)) / 2) as u8;
                let pf = ((u16::from(self.pika_fade) + u16::from(self.pika_fade_prev)) / 2) as u8;
                let evy = pf.max(ex).min(16);
                if evy > 0 {
                    return Some((0, false, evy));
                }
            }
            if exit.cleared && !exit.loaded {
                return Some((0, false, 16));
            }
            if exit.loaded {
                let (bg, obj) = self.exit_fade();
                let evy = ((u16::from(bg) + u16::from(obj)) / 2).min(16) as u8;
                return Some((0xA205_0000_0000_0000, false, evy));
            }
        }
        if self.page < Self::oak_speech_start() && self.flip.is_none() && self.exit.is_none() {
            let (gex_bg, gex_obj) = self.guide_exit_fade().unwrap_or((0, 0));
            let gex = ((u16::from(gex_bg) + u16::from(gex_obj)) / 2) as u8;
            let (ex_bg, ex_obj) = self.exit_fade();
            let ex = ((u16::from(ex_bg) + u16::from(ex_obj)) / 2) as u8;
            let pf = ((u16::from(self.pika_fade) + u16::from(self.pika_fade_prev)) / 2) as u8;
            let evy = pf.max(gex).max(ex).min(16);
            if evy > 0 {
                return Some((
                    0xA285_0000_0000_0000
                        | (((self.page as u64) & 0xF) << 32)
                        | (self.revealed.min(0xFFFF) as u64),
                    false,
                    evy,
                ));
            }
        }
        if let Some(fin) = &self.finale {
            let bd_bg = fin.backdrop.bg_coeff();
            let win_bg = fin.window.as_ref().map_or(0, |f| f.bg_coeff());
            let pb_bg = fin.portrait_black.as_ref().map_or(0, |f| f.bg_coeff());
            if bd_bg >= 16 && win_bg >= 16 && pb_bg >= 16 {
                return Some((0, false, 16));
            }
        }
        None
    }

    pub(in crate::game) fn gba_mode3_hw_fade_underlay_key(&self) -> Option<u64> {
        match self.naming_transition.as_ref() {
            Some(IntroNamingTransition::In { .. } | IntroNamingTransition::ReturnOut { .. }) => {
                return self.name_entry.as_ref()?.mode3_underlay_key();
            }
            Some(_) => return None,
            None => {}
        }
        if self.name_entry.is_some() {
            return None;
        }
        if self.page < GUIDE_PAGES && self.guide_flip.is_none() {
            return Some(0xAA11_0000_0000_8EA0 | ((self.page as u64 & 7) << 16));
        }
        if self.exit.as_ref().is_some_and(|e| e.loaded) {
            return Some(0xA900_7F00_1F00_0400);
        }
        if (GUIDE_PAGES..Self::oak_speech_start()).contains(&self.page)
            && self.flip.is_none()
            && self.exit.is_none()
        {
            return Some(self.pika_steady_underlay_key());
        }
        None
    }

    #[inline]
    fn pika_steady_underlay_key(&self) -> u64 {
        let ride = (self.pika_body.cmd_index().max(0) as u64) & 7;
        let body = self
            .pika_body
            .image(firered_data::sprite_anims::PIKACHU_BODY_ANIM)
            .unwrap_or(0) as u64
            & 7;
        let ears = self
            .pika_ears
            .image(firered_data::sprite_anims::PIKACHU_EARS_ANIM)
            .unwrap_or(0) as u64
            & 7;
        let eyes = self
            .pika_eyes
            .image(firered_data::sprite_anims::PIKACHU_EYES_ANIM)
            .unwrap_or(0) as u64
            & 7;
        let pose12 = (ride << 9) | (body << 6) | (ears << 3) | eyes;
        let cur_code: u64 = match self.text_cursor() {
            Some((_, _, y2)) => (1 + ((y2 + 3).clamp(0, 5))) as u64 & 7,
            None => 0,
        };
        0xAA12_0000_0000_00A0
            | (pose12 << 36)
            | (((self.page as u64) & 0xF) << 32)
            | (cur_code << 28)
            | ((self.revealed.min(0x7FF) as u64) << 16)
    }

    pub(in crate::game) fn draw_gba_mode3_hw_fade_base(
        &self,
        fb: &mut FrameBuffer,
        player_name: &str,
        rival_name: &str,
    ) {
        match self.naming_transition.as_ref() {
            Some(IntroNamingTransition::In { .. } | IntroNamingTransition::ReturnOut { .. }) => {
                if let Some(entry) = &self.name_entry {
                    entry.draw(fb);
                    return;
                }
            }
            Some(IntroNamingTransition::ReturnIn { .. }) => {
                let n = Self::page_texts_len();
                let pic = if self.page == n + 2 {
                    firered_data::intro_gen::RIVAL_PIC
                } else if self.player_female {
                    firered_data::intro_gen::LEAF_PIC
                } else {
                    firered_data::intro_gen::RED_PIC
                };
                self.draw_intro_alpha_at(fb, pic, 16, true, 60);
                return;
            }
            _ => {}
        }
        if self.page < GUIDE_PAGES && self.guide_flip.is_none() {
            self.draw_intro_guide(fb);
            if let Some((x, y, y2)) = self.text_cursor() {
                draw_text_cursor(fb, x, y, y2, 0, [0, 0, 0], 0);
            }
            return;
        }
        if self.exit.as_ref().is_some_and(|e| e.loaded) {
            self.draw_intro_standard_box(
                fb,
                &[],
                0,
                None,
                (0, 0),
                false,
                crate::fade::FadeColor::Black,
            );
            return;
        }
        if (GUIDE_PAGES..Self::oak_speech_start()).contains(&self.page)
            && self.flip.is_none()
            && self.exit.is_none()
        {
            self.with_current_dialogue(player_name, rival_name, |_text, pages| {
                let mut shown = self.sub.min(pages.len() - 1);
                let mut rem = self.revealed;
                if pages.get(shown).map(|p| p.char_len()).unwrap_or(0) == 0 && shown > 0 {
                    shown -= 1;
                    rem = pages[shown].char_len();
                }
                let last = &pages[shown];
                let last_rem = rem.min(Self::sub_len(last));
                self.draw_intro_pikachu(fb, &last.lines, last_rem, (0, 0));
            });
            if let Some((x, y, y2)) = self.text_cursor() {
                draw_text_cursor(fb, x, y, y2, 0, [0, 0, 0], 0);
            }
            return;
        }
        self.draw(fb, player_name, rival_name);
    }

    pub(in crate::game) fn static_mode3_frame_key(&self) -> Option<u64> {
        // 0. Portrait alpha transitions (step once every 3 frames + 30..48-frame still hold):
        if let Some(frame) = self.rival_player_transition {
            let key_bits = if frame < 88 {
                let alpha = if frame < 1 { 16 } else { 16u32.saturating_sub((frame - 1) / 3 + 1) };
                (alpha as u64) | (u64::from(frame < 23) << 8)
            } else {
                let alpha = if frame < 90 { 0 } else { (((frame - 90) / 3 + 1) * 2).min(16) };
                0x1000 | (alpha as u64) | (u64::from(frame >= 100) << 8) | (u64::from(self.player_female) << 9)
            };
            return Some(0xA400_0000_0000_0000 | key_bits);
        }
        if let Some(frame) = self.player_rival_transition.filter(|f| *f >= 1) {
            let key_bits = if frame < 90 {
                let alpha = if frame < 2 { 16 } else { 16u32.saturating_sub((frame - 2) / 3 + 1) };
                (alpha as u64) | (u64::from(frame < 24) << 8) | (u64::from(self.player_female) << 9)
            } else {
                let alpha = if frame < 92 { 0 } else { (((frame - 92) / 3 + 1) * 2).min(16) };
                0x1000 | (alpha as u64) | (u64::from(frame >= 102) << 8)
            };
            return Some(0xA410_0000_0000_0000 | key_bits);
        }
        if let Some(frame) = self.gender_transition {
            let alpha = if frame == 0 { 16 } else { 16u32.saturating_sub((frame - 1) / 3 + 1) };
            return Some(0xA420_0000_0000_0000 | (alpha as u64) | (u64::from(frame < 23) << 8));
        }
        if let Some(frame) = self.player_intro_transition.filter(|f| *f >= 2) {
            let alpha = if frame < 4 { 0 } else { (((frame - 4) / 3 + 1) * 2).min(16) };
            return Some(
                0xA430_0000_0000_0000
                    | (alpha as u64)
                    | (u64::from(frame >= 14) << 8)
                    | (u64::from(self.player_female) << 9),
            );
        }

        // 0b. Naming transitions & Naming Screen:
        match self.naming_transition.as_ref() {
            Some(IntroNamingTransition::Load { .. } | IntroNamingTransition::ReturnLoad { .. }) => {
                return Some(0xA440_0000_0000_0001);
            }
            Some(IntroNamingTransition::In { fade } | IntroNamingTransition::ReturnOut { fade }) => {
                let entry = self.name_entry.as_ref()?;
                return entry.static_mode3_frame_key(Some((fade.bg_coeff(), fade.obj_coeff())));
            }
            Some(IntroNamingTransition::ReturnIn { fade }) => {
                let n = Self::page_texts_len();
                let who: u64 = if self.page == n + 2 {
                    2
                } else if self.player_female {
                    1
                } else {
                    0
                };
                return Some(
                    0xA450_0000_0000_0000
                        | (who << 16)
                        | (u64::from(fade.bg_coeff()) << 8)
                        | u64::from(fade.obj_coeff()),
                );
            }
            Some(IntroNamingTransition::Out { fade, .. }) => {
                return Some(
                    0xA460_0000_0000_0000
                        | ((self.page as u64 & 0x1F) << 24)
                        | (u64::from(self.player_female) << 17)
                        | (u64::from(self.oak_box) << 16)
                        | (u64::from(fade.bg_coeff()) << 8)
                        | u64::from(fade.obj_coeff()),
                );
            }
            Some(IntroNamingTransition::Pending { .. } | IntroNamingTransition::ReturnPending { .. }) => {}
            None => {}
        }
        if let Some(entry) = &self.name_entry {
            return entry.static_mode3_frame_key(None);
        }

        // 1. Controls Guide pages (settled + entry/flip/exit fades):
        if self.page < GUIDE_PAGES {
            let bar_page = self.guide_flip.map_or(self.page, |f| f.bar_page(self.page));
            let (flip_bg, flip_obj) = self.guide_flip_fade().unwrap_or((0, 0));
            let (gex_bg, gex_obj) = self.guide_exit_fade().unwrap_or((0, 0));
            let cur_code: u64 = match self.text_cursor() {
                Some((_, _, y2)) => 1 + ((y2 + 4) as u64 & 0xF),
                None => 0,
            };
            let eff_flip_obj = if cur_code == 0 { 0 } else { flip_obj };
            return Some(
                0xA100_0000_0000_0000
                    | ((self.page as u64 & 7) << 48)
                    | ((bar_page as u64 & 7) << 45)
                    | (u64::from(self.guide_entry_shown) << 36)
                    | (u64::from(self.guide_entry_prev) << 30)
                    | (u64::from(self.pika_fade) << 24)
                    | (u64::from(self.pika_fade_prev) << 18)
                    | (u64::from(flip_bg) << 13)
                    | (u64::from(eff_flip_obj) << 8)
                    | (u64::from(gex_bg ^ gex_obj.rotate_left(2)) << 4)
                    | cur_code,
            );
        }

        // 2. PikaExit black hold / Oak portrait welcome fade & hold:
        if let Some(exit) = &self.exit {
            if exit.cleared && !exit.loaded {
                return Some(0xA200_0000_0000_0001);
            }
            if exit.loaded {
                let (bg, obj) = self.exit_fade();
                return Some(0xA200_0000_0001_0000 | (u64::from(bg) << 8) | u64::from(obj));
            }
        }

        // 2b. Pikachu Intro pages (`3..6`, settled + flip + entry/exit fades):
        if self.page < Self::oak_speech_start() {
            let eva = self.flip.map_or(16, |f| f.eva()) as u64;
            let (ex_bg, ex_obj) = self.exit_fade();
            let ride = (self.pika_body.cmd_index().max(0) as u64) & 0xF;
            let body = self
                .pika_body
                .image(firered_data::sprite_anims::PIKACHU_BODY_ANIM)
                .unwrap_or(0) as u64;
            let ears = self
                .pika_ears
                .image(firered_data::sprite_anims::PIKACHU_EARS_ANIM)
                .unwrap_or(0) as u64;
            let eyes = self
                .pika_eyes
                .image(firered_data::sprite_anims::PIKACHU_EYES_ANIM)
                .unwrap_or(0) as u64;
            let cur_code: u64 = match self.text_cursor() {
                Some((_, _, y2)) => 1 + ((y2 + 4) as u64 & 0xF),
                None => 0,
            };
            return Some(
                0xA280_0000_0000_0000
                    | (((self.page as u64) & 0xF) << 52)
                    | ((eva & 0x1F) << 47)
                    | (u64::from(self.pika_fade & 0x1F) << 42)
                    | (u64::from(self.pika_fade_prev & 0x1F) << 37)
                    | (u64::from(ex_bg & 0x1F) << 32)
                    | (u64::from(ex_obj & 0x1F) << 27)
                    | (ride << 23)
                    | ((body & 0xF) << 19)
                    | ((ears & 0xF) << 15)
                    | ((eyes & 0xF) << 11)
                    | cur_code,
            );
        }

        // 2c. OakFinale shrink & fade (steps affine only once every 20 frames!):
        if let Some(fin) = &self.finale {
            let step = (fin.frame / 20).min(5) as u64;
            let bd_bg = fin.backdrop.bg_coeff();
            let bd_obj = fin.backdrop.obj_coeff();
            let win_bg = fin.window.as_ref().map_or(0, |f| f.bg_coeff());
            let pb_bg = fin.portrait_black.as_ref().map_or(0, |f| f.bg_coeff());
            return Some(
                0xA2F0_0000_0000_0000
                    | (u64::from(self.player_female) << 40)
                    | (step << 36)
                    | (u64::from(bd_bg) << 28)
                    | (u64::from(bd_obj) << 22)
                    | (u64::from(win_bg) << 16)
                    | (u64::from(pb_bg) << 8)
                    | u64::from(fin.white_shown),
            );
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
        {
            if let Some(n) = self.nidoran.as_ref() {
                if n.frame < Nidoran::OPEN && n.recall.is_none() && n.fade() == (0, 0) {
                    let arrow_y2 = text_cursor_y2(self.arrow_frames) as u8;
                    return Some(
                        0xA310_0000_0000_0000
                            | (((self.page as u64) & 0x1F) << 48)
                            | (((self.sub as u64) & 0x0F) << 44)
                            | (((self.revealed.min(0xFFF) as u64) & 0xFFF) << 32)
                            | (u64::from(self.oak_box) << 16)
                            | u64::from(arrow_y2),
                    );
                }
                if n.frame > Nidoran::MON_FADE_START + 18
                    && n.fade() == (0, 0)
                    && n.recall
                        .as_ref()
                        .is_some_and(|r| r.sprite_timer != 0 || r.frame <= 64)
                {
                    let arrow_y2 = text_cursor_y2(self.arrow_frames) as u8;
                    let ball_state = n
                        .ball_frame()
                        .or_else(|| n.recall_ball_frame())
                        .map_or(7u64, |f| (f as u64) & 7);
                    let mon_shown = u64::from(n.mon().is_some());
                    return Some(
                        0xA320_0000_0000_0000
                            | (((self.page as u64) & 0x1F) << 48)
                            | (((self.sub as u64) & 0x0F) << 44)
                            | (((self.revealed.min(0xFFF) as u64) & 0xFFF) << 32)
                            | (ball_state << 20)
                            | (mon_shown << 17)
                            | (u64::from(self.oak_box) << 16)
                            | u64::from(arrow_y2),
                    );
                }
            }
            if self.nidoran.as_ref().is_none_or(|n| {
                n.frame > Nidoran::MON_FADE_START + 18
                    && n.fade() == (0, 0)
                    && n.recall
                        .as_ref()
                        .is_none_or(|r| r.sprite_timer == 0 && r.frame > 64)
            }) {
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
        }

        None
    }

    fn active_alpha_transition(&self) -> Option<(&'static [u8], u32, bool, u32)> {
        if let Some(frame) = self.rival_player_transition {
            if frame < 88 {
                let alpha = if frame < 1 { 16 } else { 16u32.saturating_sub((frame - 1) / 3 + 1) };
                return Some((firered_data::intro_gen::RIVAL_PIC, alpha, frame < 23, 60));
            }
            let alpha = if frame < 90 { 0 } else { (((frame - 90) / 3 + 1) * 2).min(16) };
            let pic = if self.player_female {
                firered_data::intro_gen::LEAF_PIC
            } else {
                firered_data::intro_gen::RED_PIC
            };
            return Some((pic, alpha, frame >= 100, 0));
        }
        if let Some(frame) = self.player_rival_transition.filter(|f| *f >= 1) {
            if frame < 90 {
                let alpha = if frame < 2 { 16 } else { 16u32.saturating_sub((frame - 2) / 3 + 1) };
                let pic = if self.player_female {
                    firered_data::intro_gen::LEAF_PIC
                } else {
                    firered_data::intro_gen::RED_PIC
                };
                return Some((pic, alpha, frame < 24, 60));
            }
            let alpha = if frame < 92 { 0 } else { (((frame - 92) / 3 + 1) * 2).min(16) };
            return Some((firered_data::intro_gen::RIVAL_PIC, alpha, frame >= 102, 0));
        }
        if let Some(frame) = self.gender_transition {
            let alpha = if frame == 0 { 16 } else { 16u32.saturating_sub((frame - 1) / 3 + 1) };
            return Some((firered_data::intro_gen::OAK_PIC, alpha, frame < 23, 0));
        }
        if let Some(frame) = self.player_intro_transition.filter(|f| *f >= 2) {
            let alpha = if frame < 4 { 0 } else { (((frame - 4) / 3 + 1) * 2).min(16) };
            let pic = if self.player_female {
                firered_data::intro_gen::LEAF_PIC
            } else {
                firered_data::intro_gen::RED_PIC
            };
            return Some((pic, alpha, frame >= 14, 0));
        }
        None
    }

    pub(in crate::game) fn mode3_underlay_key(&self) -> Option<u64> {
        if let Some((_, _, _, off)) = self.active_alpha_transition() {
            let ob = (off as u64) & 0xFF;
            return Some(0xAA16_0000_0000_1080 | (ob << 32) | (ob << 24) | (ob << 16));
        }
        if matches!(
            self.naming_transition,
            None | Some(
                IntroNamingTransition::Pending { .. }
                    | IntroNamingTransition::ReturnPending { .. }
            )
        ) {
            if let Some(entry) = &self.name_entry {
                return entry.mode3_underlay_key();
            }
        }
        if let Some(fin) = &self.finale {
            let bd_bg = fin.backdrop.bg_coeff();
            let bd_obj = fin.backdrop.obj_coeff();
            let win_bg = fin.window.as_ref().map_or(0, |f| f.bg_coeff());
            let step = ((fin.frame / 20).min(5) as u64) & 0xF;
            let pbits = ((u64::from(win_bg) & 0x1F) << 37)
                | ((u64::from(bd_bg) & 0x1F) << 32)
                | (step << 28)
                | ((u64::from(fin.white_shown) & 0x1F) << 20);
            if bd_bg >= 16 && bd_obj >= 16 && win_bg >= 16 {
                return Some(0xAA14_0000_0000_1070 | pbits);
            }
            if bd_bg >= 16 && bd_obj >= 16 && win_bg < 16 {
                return Some(0xAA14_0000_0002_70A0 | pbits);
            }
            if win_bg == 0 {
                return Some(0xAA14_0000_0001_0073 | pbits);
            }
            return Some(0xAA14_0000_0003_00A0 | pbits);
        }
        if self.page < GUIDE_PAGES
            && self.naming_transition.is_none()
            && self.name_entry.is_none()
            && self.guide_exit.as_ref().is_none_or(|e| {
                !e.cleared && !e.loaded && self.guide_exit_fade().unwrap_or((0, 0)) == (0, 0)
            })
            && self.guide_entry_shown == 0
            && self.pika_fade == 0
        {
            if self.guide_flip.is_none() {
                let cur_fade = if self.text_cursor().is_some() {
                    ((u64::from(self.guide_entry_prev) & 0x1F) << 5)
                        | (u64::from(self.pika_fade_prev) & 0x1F)
                } else {
                    0
                };
                return Some(
                    0xAA11_0000_0000_8EA0
                        | (cur_fade << 24)
                        | ((self.page as u64 & 7) << 16),
                );
            }
            if self.guide_entry_prev != 0 || self.pika_fade_prev != 0 {
                return None;
            }
            let bar_page = self.guide_flip.map_or(self.page, |f| f.bar_page(self.page));
            let (flip_bg, flip_obj) = self.guide_flip_fade().unwrap_or((0, 0));
            let cur_code: u64 = match self.text_cursor() {
                Some((_, _, y2)) => (1 + ((y2 + 3).clamp(0, 5))) as u64 & 7,
                None => 0,
            };
            let eff_flip_obj = if cur_code == 0 { 0 } else { flip_obj };
            return Some(
                0xAA15_0000_0000_8CA0
                    | ((self.page as u64 & 7) << 40)
                    | ((bar_page as u64 & 7) << 36)
                    | ((u64::from(flip_bg)) << 24)
                    | ((u64::from(eff_flip_obj) & 0x1F) << 19)
                    | (cur_code << 16),
            );
        }
        if (GUIDE_PAGES..Self::oak_speech_start()).contains(&self.page)
            && self.naming_transition.is_none()
            && self.name_entry.is_none()
            && self
                .exit
                .as_ref()
                .is_none_or(|e| !e.cleared && !e.loaded && self.exit_fade() == (0, 0))
            && self.guide_exit_fade().unwrap_or((0, 0)) == (0, 0)
            && self.pika_fade == 0
            && (self.pika_fade_prev == 0 || self.text_cursor().is_none())
        {
            if self.flip.is_none() {
                return Some(self.pika_steady_underlay_key());
            }
            let ride = (self.pika_body.cmd_index().max(0) as u64) & 0xF;
            let body = self
                .pika_body
                .image(firered_data::sprite_anims::PIKACHU_BODY_ANIM)
                .unwrap_or(0) as u64
                & 0xF;
            let ears = self
                .pika_ears
                .image(firered_data::sprite_anims::PIKACHU_EARS_ANIM)
                .unwrap_or(0) as u64
                & 0xF;
            let eyes = self
                .pika_eyes
                .image(firered_data::sprite_anims::PIKACHU_EYES_ANIM)
                .unwrap_or(0) as u64
                & 0xF;
            let pose = (ride << 12) | (body << 8) | (ears << 4) | eyes;
            let eva = (self.flip.map_or(16, |f| f.eva()) as u64) & 0x1F;
            let cur_code: u64 = match self.text_cursor() {
                Some((_, _, y2)) => (1 + ((y2 + 3).clamp(0, 5))) as u64 & 7,
                None => 0,
            };
            return Some(
                0xAA18_0000_0000_009E
                    | (eva << 40)
                    | (cur_code << 36)
                    | (((self.page as u64) & 0xF) << 32)
                    | (pose << 16),
            );
        }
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
            && !self.gender_menu_open
            && !self.name_confirm_open
            && self.rival_choices.is_none()
            && self.nidoran.as_ref().is_some_and(|n| {
                n.frame <= Nidoran::MON_FADE_START + 18
                    || n.fade() != (0, 0)
                    || n.recall
                        .as_ref()
                        .is_some_and(|r| r.sprite_timer != 0 || r.frame <= 64)
            })
        {
            return Some(
                0xAA17_0000_0000_0073
                    | (u64::from(self.exit_fade().1 >= 16) << 45)
                    | (((self.page as u64) & 0x1F) << 40)
                    | (((self.sub as u64) & 0x0F) << 36)
                    | ((u64::from(self.exit_fade().0) & 0x1F) << 31)
                    | (((self.revealed.min(0x7FF) as u64) & 0x7FF) << 20),
            );
        }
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
                    n.frame > Nidoran::MON_FADE_START + 18
                        && n.fade() == (0, 0)
                        && n.recall
                            .as_ref()
                            .is_none_or(|r| r.sprite_timer == 0 && r.frame > 64)
                })
        {
            let menu_flags = u64::from(self.gender_menu_open)
                | (u64::from(self.name_confirm_open) << 1)
                | (u64::from(self.rival_choices.is_some()) << 2);
            let menu_cursor = ((self.name_confirm_cursor as u64 & 1) << 7)
                | (self.rival_choices.map_or(0x7Fu64, |c| c as u64 & 0x7F));
            let n_pages = Self::page_texts_len();
            let portrait_kind: u64 = if self.gender_page() {
                0
            } else if (n_pages + 1..=n_pages + 3).contains(&self.page) {
                3
            } else if self.page > Self::gender_page_index() {
                2
            } else {
                1
            };
            let portrait_flags = u64::from(self.player_female)
                | (u64::from(self.nidoran.is_some()) << 1)
                | (portrait_kind << 2);
            let portrait_off = (self.intro_portrait_offset() as u8) as u64;
            return Some(
                0xA900_0000_0000_0000
                    | (menu_cursor << 40)
                    | (portrait_off << 32)
                    | (((self.page as u64) & 0x1F) << 24)
                    | (portrait_flags << 8)
                    | menu_flags,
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
        if let Some((pic, alpha, plat, off)) = self.active_alpha_transition() {
            let ob = (off as u64) & 0xFF;
            if let Some(pk) = prev_underlay_key {
                if (pk >> 48) == 0xAA16 {
                    let prev_off = ((pk >> 24) & 0xFF) as u32;
                    let min_off = prev_off.min(off).min(SCREEN_W as u32) as usize;
                    let max_off = prev_off.max(off).min(SCREEN_W as u32) as usize;
                    let x0 = (72 + min_off).min(SCREEN_W as usize);
                    let x1 = (168 + max_off).min(SCREEN_W as usize);
                    self.draw_intro_alpha_at_rows(fb, pic, alpha, plat, off, true, Some((x0, x1)));
                    return Some(
                        0xAA16_0000_0000_1080
                            | (((min_off as u64) & 0xFF) << 32)
                            | (ob << 24)
                            | (((max_off as u64) & 0xFF) << 16),
                    );
                }
                if (pk >> 48) == 0xA900
                    && (pk & 7) == 0
                    && ((pk >> 9) & 1) == 0
                    && fb.width == SCREEN_W as u32
                    && fb.height == SCREEN_H as u32
                    && firered_data::packed_rgba::INTRO_OAK_BG_RGBA
                        .blit_opaque_rows_to_fb(&mut fb.data, 128, 160)
                {
                    self.draw_intro_alpha_at_rows(fb, pic, alpha, plat, off, true, None);
                    return Some(
                        0xAA16_0000_0000_10A0 | (ob << 32) | (ob << 24) | (ob << 16),
                    );
                }
            }
            return None;
        }
        if matches!(
            self.naming_transition,
            None | Some(
                IntroNamingTransition::Pending { .. }
                    | IntroNamingTransition::ReturnPending { .. }
            )
        ) {
            if let Some(entry) = &self.name_entry {
                return entry.try_draw_mode3_incremental(fb, prev_underlay_key);
            }
        }
        let ukey = self.mode3_underlay_key()?;
        let prev_k = prev_underlay_key?;
        let fb_w = fb.width as usize;
        if (ukey >> 48) == 0xAA14 {
            let finale = self.finale.as_ref()?;
            let portrait = if self.player_female {
                firered_data::studio_intro_art::portrait("leaf")
            } else {
                firered_data::studio_intro_art::portrait("red")
            };
            let phase = (ukey >> 16) & 0xF;
            let aligned =
                (fb.data.as_ptr() as usize & 3) == 0 && fb.data.len() >= SCREEN_H as usize * fb_w * 4;
            if phase == 1 || phase == 3 {
                if ((prev_k >> 48) != 0xAA14 && (prev_k >> 48) != 0xA900)
                    || fb_w != SCREEN_W as usize
                    || fb.height != SCREEN_H as u32
                {
                    return None;
                }
                let prev_bd_bg = if (prev_k >> 48) == 0xAA14 {
                    ((prev_k >> 32) & 0x1F) as u8
                } else if (prev_k >> 48) == 0xA900 {
                    0
                } else {
                    0xFF
                };
                let bd_bg = finale.backdrop.bg_coeff();
                let bd_obj = finale.backdrop.obj_coeff();
                let mut top_y0 = 0u64;
                if bd_bg >= 16 {
                    if prev_bd_bg >= 16 && aligned {
                        for y in 16..115usize {
                            let row_off = y * fb_w;
                            let dst = unsafe { (fb.data.as_mut_ptr() as *mut u32).add(row_off) };
                            for x in 72..168usize {
                                unsafe {
                                    *dst.add(x) = 0xFF00_0000;
                                }
                            }
                        }
                        top_y0 = 16;
                    } else if aligned {
                        let words = unsafe {
                            core::slice::from_raw_parts_mut(
                                fb.data.as_mut_ptr() as *mut u32,
                                115 * SCREEN_W as usize,
                            )
                        };
                        words.fill(0xFF00_0000);
                    } else {
                        for px in fb.data[..115 * SCREEN_W as usize * 4].chunks_exact_mut(4) {
                            px.copy_from_slice(&[0, 0, 0, 255]);
                        }
                    }
                } else if bd_bg == prev_bd_bg && aligned {
                    top_y0 = 16;
                    if bd_bg > 0 {
                        let lut: [u8; 32] = std::array::from_fn(|v5| {
                            crate::fade::blend5((v5 as u8) << 3, 0, bd_bg)
                        });
                        firered_data::packed_rgba::INTRO_OAK_BG_RGBA.blit_band_with_pal_lut(
                            &mut fb.data,
                            fb_w,
                            SCREEN_W as usize,
                            SCREEN_H as usize,
                            0,
                            0,
                            16,
                            115,
                            72,
                            168,
                            false,
                            false,
                            false,
                            |c| {
                                u32::from_le_bytes([
                                    lut[(c[0] >> 3) as usize],
                                    lut[(c[1] >> 3) as usize],
                                    lut[(c[2] >> 3) as usize],
                                    255,
                                ])
                            },
                        );
                    } else {
                        firered_data::packed_rgba::INTRO_OAK_BG_RGBA.blit_band_with_pal_lut(
                            &mut fb.data,
                            fb_w,
                            SCREEN_W as usize,
                            SCREEN_H as usize,
                            0,
                            0,
                            16,
                            115,
                            72,
                            168,
                            false,
                            false,
                            false,
                            |c| u32::from_le_bytes([c[0], c[1], c[2], 255]),
                        );
                    }
                } else if bd_bg > 0 {
                    let lut: [u8; 32] =
                        std::array::from_fn(|v5| crate::fade::blend5((v5 as u8) << 3, 0, bd_bg));
                    if !firered_data::packed_rgba::INTRO_OAK_BG_RGBA.blit_opaque_rows_with_map(
                        &mut fb.data,
                        0,
                        115,
                        |r, g, b| {
                            u32::from_le_bytes([
                                lut[(r >> 3) as usize],
                                lut[(g >> 3) as usize],
                                lut[(b >> 3) as usize],
                                255,
                            ])
                        },
                    ) {
                        return None;
                    }
                } else if !firered_data::packed_rgba::INTRO_OAK_BG_RGBA
                    .blit_opaque_rows_to_fb(&mut fb.data, 0, 115)
                {
                    return None;
                }
                if !(bd_bg >= 16 && bd_obj >= 16) {
                    self.draw_intro_platform(fb, bd_obj, crate::fade::FadeColor::Black);
                }
                finale.draw_portrait(fb, portrait);
                if phase == 1 {
                    return Some((ukey & !0xFFFF) | (top_y0 << 8) | 0x73);
                }
                let win_bg = finale.window.as_ref().map_or(0, |f| f.bg_coeff());
                let prev_same_win = (prev_k >> 48) == 0xAA14
                    && ((prev_k >> 16) & 0xF) == 3
                    && ((prev_k >> 37) & 0x1F) == (u64::from(win_bg) & 0x1F);
                if prev_same_win {
                    return Some((ukey & !0xFFFF) | (top_y0 << 8) | 0x73);
                }
                draw_field_message_frame(fb, false);
                let (win_x, win_y) = (16i32, 120i32);
                for y in 0..32usize {
                    let row = (win_y as usize + y) * fb_w + win_x as usize;
                    fb.data[row * 4..(row + 208) * 4].fill(255);
                }
                self.with_current_dialogue(player_name, rival_name, |_text, pages| {
                    let mut shown = self.sub.min(pages.len() - 1);
                    let mut rem = self.revealed;
                    if pages.get(shown).map(|p| p.char_len()).unwrap_or(0) == 0 && shown > 0 {
                        shown -= 1;
                        rem = pages[shown].char_len();
                    }
                    let last = &pages[shown];
                    let last_rem = rem.min(Self::sub_len(last));
                    let sub_len = pages.get(self.sub).map(|p| p.char_len()).unwrap_or(0);
                    let arrow = Self::intro_parked_pages(pages, self.revealed, self.sub, sub_len)
                        .then(|| self.arrow_frames.checked_sub(self.arrow_delay))
                        .flatten();
                    let ink = text_window_ink();
                    let shadow = text_window_shadow();
                    let start = last.lines.len().saturating_sub(2);
                    let mut remaining = last_rem;
                    let mut pen = (win_x, win_y + 1);
                    for (i, line) in last.lines.iter().enumerate().skip(start) {
                        let take = remaining.min(line.chars().count());
                        let end = line
                            .char_indices()
                            .nth(take)
                            .map_or(line.len(), |(idx, _)| idx);
                        let shown_str = &line[..end];
                        let y = win_y + 1 + (i - start) as i32 * FIELD_LINE_PX;
                        crate::battle::draw_text_shadow_ls(fb, win_x, y, shown_str, ink, shadow, 0);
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
                });
                if win_bg > 0 && win_bg < 16 {
                    crate::game::apply_black_fade_rows(fb, 112, SCREEN_H as usize, win_bg as i32);
                }
                return Some((ukey & !0xFFFF) | (top_y0 << 8) | 0xA0);
            }
            if phase == 2 {
                if (prev_k >> 48) != 0xAA14 || fb_w != SCREEN_W as usize || fb.height != SCREEN_H as u32 {
                    return None;
                }
                let entered_p2 = ((prev_k >> 16) & 0xF) != 2;
                let portrait_changed =
                    entered_p2 || ((prev_k >> 20) & 0xFFF) != ((ukey >> 20) & 0xFFF);
                let dirty_y0: u64 = if entered_p2 {
                    if aligned {
                        let words = unsafe {
                            core::slice::from_raw_parts_mut(
                                fb.data.as_mut_ptr() as *mut u32,
                                115 * SCREEN_W as usize,
                            )
                        };
                        words.fill(0xFF00_0000);
                    } else {
                        for px in fb.data[..115 * SCREEN_W as usize * 4].chunks_exact_mut(4) {
                            px.copy_from_slice(&[0, 0, 0, 255]);
                        }
                    }
                    finale.draw_portrait(fb, portrait);
                    0
                } else if portrait_changed {
                    for y in 16..112usize {
                        let row_off = y * fb_w;
                        if aligned {
                            let dst = unsafe { (fb.data.as_mut_ptr() as *mut u32).add(row_off) };
                            for x in 86..154usize {
                                unsafe {
                                    *dst.add(x) = 0xFF00_0000;
                                }
                            }
                        } else {
                            for x in 86..154usize {
                                fb.set_pixel(x as u32, y as u32, Rgba::rgb(0, 0, 0));
                            }
                        }
                    }
                    finale.draw_portrait(fb, portrait);
                    16
                } else {
                    112
                };
                let win_bg = finale.window.as_ref().map_or(0, |f| f.bg_coeff());
                let prev_same_win = !entered_p2
                    && ((prev_k >> 37) & 0x1F) == (u64::from(win_bg) & 0x1F);
                if prev_same_win {
                    if dirty_y0 >= 112 {
                        return Some(ukey & !0xFFFF);
                    }
                    return Some((ukey & !0xFFFF) | (dirty_y0 << 8) | 0x70);
                }
                draw_field_message_frame(fb, false);
                let (win_x, win_y) = (16i32, 120i32);
                for y in 0..32usize {
                    let row = (win_y as usize + y) * fb_w + win_x as usize;
                    fb.data[row * 4..(row + 208) * 4].fill(255);
                }
                self.with_current_dialogue(player_name, rival_name, |_text, pages| {
                    let mut shown = self.sub.min(pages.len() - 1);
                    let mut rem = self.revealed;
                    if pages.get(shown).map(|p| p.char_len()).unwrap_or(0) == 0 && shown > 0 {
                        shown -= 1;
                        rem = pages[shown].char_len();
                    }
                    let last = &pages[shown];
                    let last_rem = rem.min(Self::sub_len(last));
                    let sub_len = pages.get(self.sub).map(|p| p.char_len()).unwrap_or(0);
                    let arrow = Self::intro_parked_pages(pages, self.revealed, self.sub, sub_len)
                        .then(|| self.arrow_frames.checked_sub(self.arrow_delay))
                        .flatten();
                    let ink = text_window_ink();
                    let shadow = text_window_shadow();
                    let start = last.lines.len().saturating_sub(2);
                    let mut remaining = last_rem;
                    let mut pen = (win_x, win_y + 1);
                    for (i, line) in last.lines.iter().enumerate().skip(start) {
                        let take = remaining.min(line.chars().count());
                        let end = line
                            .char_indices()
                            .nth(take)
                            .map_or(line.len(), |(idx, _)| idx);
                        let shown_str = &line[..end];
                        let y = win_y + 1 + (i - start) as i32 * FIELD_LINE_PX;
                        crate::battle::draw_text_shadow_ls(fb, win_x, y, shown_str, ink, shadow, 0);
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
                });
                if win_bg > 0 && win_bg < 16 {
                    crate::game::apply_black_fade_rows(fb, 112, SCREEN_H as usize, win_bg as i32);
                }
                return Some((ukey & !0xFFFF) | (dirty_y0 << 8) | 0xA0);
            }
            if (prev_k >> 48) != 0xAA14 || fb_w != SCREEN_W as usize || fb.height != SCREEN_H as u32 {
                return None;
            }
            let entered_phase0 = ((prev_k >> 16) & 0xF) != 0;
            if entered_phase0 {
                let s = 112 * SCREEN_W as usize;
                let e = SCREEN_H as usize * SCREEN_W as usize;
                if aligned {
                    let words = unsafe {
                        core::slice::from_raw_parts_mut(
                            (fb.data.as_mut_ptr() as *mut u32).add(s),
                            e - s,
                        )
                    };
                    words.fill(0xFF00_0000);
                } else {
                    for px in fb.data[s * 4..e * 4].chunks_exact_mut(4) {
                        px.copy_from_slice(&[0, 0, 0, 255]);
                    }
                }
            }
            for y in 16..112usize {
                let row_off = y * fb_w;
                if aligned {
                    let dst = unsafe { (fb.data.as_mut_ptr() as *mut u32).add(row_off) };
                    for x in 86..154usize {
                        unsafe {
                            *dst.add(x) = 0xFF00_0000;
                        }
                    }
                } else {
                    for x in 86..154usize {
                        fb.set_pixel(x as u32, y as u32, Rgba::rgb(0, 0, 0));
                    }
                }
            }
            finale.draw_portrait(fb, portrait);
            if entered_phase0 {
                return Some((ukey & !0xFFFF) | 0x10A0);
            }
            return Some(ukey);
        }
        if (ukey >> 48) == 0xAA15 {
            let prev_tag = prev_k >> 48;
            if (prev_tag != 0xAA15 && prev_tag != 0xAA11)
                || fb_w != SCREEN_W as usize
                || fb.height != SCREEN_H as u32
            {
                return None;
            }
            let bg = match self.page {
                0 => &firered_data::packed_rgba::INTRO_CONTROLS_GUIDE_1_RGBA,
                1 => &firered_data::packed_rgba::INTRO_CONTROLS_GUIDE_2_RGBA,
                _ => &firered_data::packed_rgba::INTRO_CONTROLS_GUIDE_3_RGBA,
            };
            let entered_from_steady = prev_tag == 0xAA11;
            let prev_page = if entered_from_steady {
                (prev_k >> 16) & 7
            } else {
                (prev_k >> 40) & 7
            };
            let page_changed = prev_page != ((ukey >> 40) & 7);
            let prev_bar = if entered_from_steady {
                prev_page
            } else {
                (prev_k >> 36) & 7
            };
            let cur_bar = (ukey >> 36) & 7;
            let raw_prev_fbg = if entered_from_steady {
                0
            } else {
                ((prev_k >> 24) & 0xFF) as u8
            };
            let prev_fbg = if page_changed { 0xFF } else { raw_prev_fbg };
            let (flip_bg, flip_obj) = self.guide_flip_fade().unwrap_or((0, 0));
            let lut_r: [u8; 32] = std::array::from_fn(|v5| {
                crate::fade::blend5((v5 as u8) << 3, GuideFlip::BLEND5[0], flip_bg)
            });
            let lut_g: [u8; 32] = std::array::from_fn(|v5| {
                crate::fade::blend5((v5 as u8) << 3, GuideFlip::BLEND5[1], flip_bg)
            });
            let lut_b: [u8; 32] = std::array::from_fn(|v5| {
                crate::fade::blend5((v5 as u8) << 3, GuideFlip::BLEND5[2], flip_bg)
            });
            let white = Rgba::rgb(255, 255, 255);
            let grey = text_window_ink();
            let mut dirty_y0: u64 = 140;
            let mut page_change_already_solid = false;

            if page_changed {
                if !entered_from_steady && prev_page > 0 && raw_prev_fbg >= 16 && flip_bg >= 16 {
                    // `fb[16..24]` & `fb[152..160]` divider bands are identical across all 3 guide pages
                    // and `fb[24..152]` is already 100% solid `GuideFlip::BLEND5` from `raw_prev_fbg == 16`!
                    page_change_already_solid = true;
                } else {
                    dirty_y0 = 16;
                    let _ = bg.blit_opaque_rows_to_fb(&mut fb.data, 16, 24);
                    let _ = bg.blit_opaque_rows_to_fb(&mut fb.data, 152, 160);
                }
            }
            if prev_bar != cur_bar || (page_changed && prev_bar == cur_bar) {
                dirty_y0 = 0;
                let _ = bg.blit_opaque_rows_to_fb(&mut fb.data, 0, 16);
                let bar_page = cur_bar as usize;
                if bar_page == 0 {
                    crate::battle::draw_text_shadow_ls(fb, 4, 1, "CONTROLS", white, grey, 0);
                    self.draw_intro_top_bar_right(fb, "\u{24B6}NEXT");
                } else {
                    self.draw_intro_top_bar_right(fb, "\u{24B6}NEXT \u{24B7}BACK");
                }
            }

            let aligned =
                (fb.data.as_ptr() as usize & 3) == 0 && fb.data.len() >= SCREEN_H as usize * fb_w * 4;
            if prev_fbg != flip_bg && !page_change_already_solid {
                if flip_bg >= 16 && aligned {
                    let solid = u32::from_le_bytes([lut_r[0], lut_g[0], lut_b[0], 255]);
                    if page_changed && !entered_from_steady && prev_page == 0 && raw_prev_fbg >= 16 {
                        // `fb[56..88]` is already solid blue from Page 0's fade-out; only fill `24..56` & `88..152`!
                        dirty_y0 = dirty_y0.min(24);
                        let (_, w0, _) =
                            unsafe { fb.data[24 * fb_w * 4..56 * fb_w * 4].align_to_mut::<u32>() };
                        w0.fill(solid);
                        let (_, w1, _) =
                            unsafe { fb.data[88 * fb_w * 4..152 * fb_w * 4].align_to_mut::<u32>() };
                        w1.fill(solid);
                    } else {
                        dirty_y0 = dirty_y0.min(if self.page == 0 && !page_changed { 56 } else { 24 });
                        let fill_y0 = if self.page == 0 && !page_changed { 56usize } else { 24usize };
                        let fill_y1 = if self.page == 0 && !page_changed {
                            88usize
                        } else if self.page == 1 && !page_changed {
                            143usize
                        } else {
                            152usize
                        };
                        let (_, words, _) = unsafe {
                            fb.data[fill_y0 * fb_w * 4..fill_y1 * fb_w * 4].align_to_mut::<u32>()
                        };
                        words.fill(solid);
                    }
                } else {
                    let (bg_y0, bg_y1) = if self.page == 0 && !page_changed {
                        (56usize, 88usize)
                    } else {
                        (24usize, 152usize)
                    };
                    dirty_y0 = dirty_y0.min(bg_y0 as u64);
                    let (win_white, win_grey) = if flip_bg > 0 {
                        (
                            Rgba::rgb(
                                lut_r[(white.r >> 3) as usize],
                                lut_g[(white.g >> 3) as usize],
                                lut_b[(white.b >> 3) as usize],
                            ),
                            Rgba::rgb(
                                lut_r[(grey.r >> 3) as usize],
                                lut_g[(grey.g >> 3) as usize],
                                lut_b[(grey.b >> 3) as usize],
                            ),
                        )
                    } else {
                        (white, grey)
                    };

                    let blit_guide_icons_fast = |fb_data: &mut [u8], bands: &[(usize, usize)]| {
                        if let Some((src4, pal64)) = bg.mode_4bpp_raw() {
                            if src4.len() >= (SCREEN_W as usize * SCREEN_H as usize) / 2 {
                                let pal_u32: [u32; 16] = std::array::from_fn(|ci| {
                                    let po = ci * 4;
                                    if flip_bg > 0 {
                                        u32::from_le_bytes([
                                            lut_r[(pal64[po] >> 3) as usize],
                                            lut_g[(pal64[po + 1] >> 3) as usize],
                                            lut_b[(pal64[po + 2] >> 3) as usize],
                                            255,
                                        ])
                                    } else {
                                        u32::from_le_bytes([pal64[po], pal64[po + 1], pal64[po + 2], 255])
                                    }
                                });
                                let dst_base = fb_data.as_mut_ptr() as *mut u32;
                                let src_aligned = (src4.as_ptr() as usize & 3) == 0;
                                for &(iy0, iy1) in bands {
                                    for y in iy0..iy1 {
                                        let src_off = y * 120 + 4; // x = 8..48 -> bytes 4..24 (`% 4 == 0`)
                                        let dst_row = unsafe { dst_base.add(y * fb_w + 8) };
                                        if src_aligned {
                                            let sp32 =
                                                unsafe { src4.as_ptr().add(src_off) as *const u32 };
                                            for wi in 0..5usize {
                                                let w = unsafe { *sp32.add(wi) };
                                                let b0 = (w & 0xFF) as usize;
                                                let b1 = ((w >> 8) & 0xFF) as usize;
                                                let b2 = ((w >> 16) & 0xFF) as usize;
                                                let b3 = (w >> 24) as usize;
                                                let dp = unsafe { dst_row.add(wi * 8) };
                                                unsafe {
                                                    *dp = pal_u32[b0 >> 4];
                                                    *dp.add(1) = pal_u32[b0 & 0x0F];
                                                    *dp.add(2) = pal_u32[b1 >> 4];
                                                    *dp.add(3) = pal_u32[b1 & 0x0F];
                                                    *dp.add(4) = pal_u32[b2 >> 4];
                                                    *dp.add(5) = pal_u32[b2 & 0x0F];
                                                    *dp.add(6) = pal_u32[b3 >> 4];
                                                    *dp.add(7) = pal_u32[b3 & 0x0F];
                                                }
                                            }
                                        } else {
                                            for bi in 0..20usize {
                                                let b = src4[src_off + bi];
                                                unsafe {
                                                    *dst_row.add(bi * 2) =
                                                        pal_u32[(b >> 4) as usize];
                                                    *dst_row.add(bi * 2 + 1) =
                                                        pal_u32[(b & 0x0F) as usize];
                                                }
                                            }
                                        }
                                    }
                                }
                                return;
                            }
                        }
                        for &(iy0, iy1) in bands {
                            if flip_bg > 0 {
                                bg.blit_band_with_pal_lut(
                                    fb_data,
                                    fb_w,
                                    SCREEN_W as usize,
                                    SCREEN_H as usize,
                                    0,
                                    0,
                                    iy0,
                                    iy1,
                                    8,
                                    48,
                                    false,
                                    false,
                                    false,
                                    |c| {
                                        u32::from_le_bytes([
                                            lut_r[(c[0] >> 3) as usize],
                                            lut_g[(c[1] >> 3) as usize],
                                            lut_b[(c[2] >> 3) as usize],
                                            255,
                                        ])
                                    },
                                );
                            } else {
                                bg.blit_band_with_pal_lut(
                                    fb_data,
                                    fb_w,
                                    SCREEN_W as usize,
                                    SCREEN_H as usize,
                                    0,
                                    0,
                                    iy0,
                                    iy1,
                                    8,
                                    48,
                                    false,
                                    false,
                                    false,
                                    |c| u32::from_le_bytes([c[0], c[1], c[2], 255]),
                                );
                            }
                        }
                    };

                    if aligned && !page_changed && prev_fbg < 16 {
                        // Fast incremental 2-color text remap + tight button-icon band blits:
                        if self.page > 0 {
                            let icon_bands: &[(usize, usize)] = if self.page == 1 {
                                &[(24, 56), (72, 96), (112, 136)]
                            } else {
                                &[(24, 40), (72, 88), (112, 136)]
                            };
                            blit_guide_icons_fast(&mut fb.data, icon_bands);
                        }
                        let (old_white, old_grey) = if prev_fbg > 0 {
                            (
                                Rgba::rgb(
                                    crate::fade::blend5(white.r, GuideFlip::BLEND5[0], prev_fbg),
                                    crate::fade::blend5(white.g, GuideFlip::BLEND5[1], prev_fbg),
                                    crate::fade::blend5(white.b, GuideFlip::BLEND5[2], prev_fbg),
                                ),
                                Rgba::rgb(
                                    crate::fade::blend5(grey.r, GuideFlip::BLEND5[0], prev_fbg),
                                    crate::fade::blend5(grey.g, GuideFlip::BLEND5[1], prev_fbg),
                                    crate::fade::blend5(grey.b, GuideFlip::BLEND5[2], prev_fbg),
                                ),
                            )
                        } else {
                            (white, grey)
                        };
                        let tx0 = if self.page == 0 { 12usize } else { 48usize };
                        let tx1 = if self.page == 0 { 220usize } else { 224usize };
                        let text_bands: &[(usize, usize)] = match self.page {
                            0 => &[(56, 87)],
                            1 => &[(24, 69), (72, 103), (112, 143)],
                            _ => &[(24, 55), (72, 103), (112, 152)],
                        };
                        for &(ty0, ty1) in text_bands {
                            unsafe {
                                remap_two_colors_rect_iwram(
                                    fb.data.as_mut_ptr() as *mut u32,
                                    tx0,
                                    tx1,
                                    ty0,
                                    ty1,
                                    u32::from_le_bytes([old_white.r, old_white.g, old_white.b, 255]),
                                    u32::from_le_bytes([win_white.r, win_white.g, win_white.b, 255]),
                                    u32::from_le_bytes([old_grey.r, old_grey.g, old_grey.b, 255]),
                                    u32::from_le_bytes([win_grey.r, win_grey.g, win_grey.b, 255]),
                                );
                            }
                        }
                    } else {
                        if aligned && !page_changed && prev_fbg == 16 && self.page > 0 {
                            // `fb[24..152]` is already solid blue from `flip_bg == 16`; only unpack the 3 icon bands!
                            let icon_bands: &[(usize, usize)] = if self.page == 1 {
                                &[(24, 56), (72, 96), (112, 136)]
                            } else {
                                &[(24, 40), (72, 88), (112, 136)]
                            };
                            blit_guide_icons_fast(&mut fb.data, icon_bands);
                        } else if flip_bg > 0 {
                            let _ =
                                bg.blit_opaque_rows_with_map(&mut fb.data, bg_y0, bg_y1, |r, g, b| {
                                    u32::from_le_bytes([
                                        lut_r[(r >> 3) as usize],
                                        lut_g[(g >> 3) as usize],
                                        lut_b[(b >> 3) as usize],
                                        255,
                                    ])
                                });
                        } else {
                            let _ = bg.blit_opaque_rows_to_fb(&mut fb.data, bg_y0, bg_y1);
                        }
                        let texts = guide_texts(self.page);
                        for ((x, y, _, _, pen_x, pen_y), text) in
                            guide_windows(self.page).iter().zip(texts)
                        {
                            let mut pen = (*x * 8 + pen_x, *y * 8 + pen_y);
                            if !text.contains('{') && !text.contains("\\p") {
                                for seg in text.split("\\n") {
                                    for line in seg.split('\n') {
                                        crate::battle::draw_text_shadow_ls(
                                            fb, pen.0, pen.1, line, win_white, win_grey, 0,
                                        );
                                        pen.1 += 15;
                                    }
                                }
                            } else {
                                for line in GameText::new(text).pages().iter().flatten() {
                                    crate::battle::draw_text_shadow_ls(
                                        fb, pen.0, pen.1, line, win_white, win_grey, 0,
                                    );
                                    pen.1 += 15;
                                }
                            }
                        }
                    }
                }
            }

            let prev_cur_state = if entered_from_steady || page_changed {
                u64::MAX
            } else {
                (prev_k >> 16) & 0xFF
            };
            let cur_state = (ukey >> 16) & 0xFF;
            let cursor_changed = prev_cur_state != cur_state;
            let mut has_cursor = false;
            if cursor_changed {
                let cur_y_start = if prev_fbg != flip_bg
                    && (page_changed || flip_bg >= 16 || prev_fbg >= 16)
                    && !(self.page == 0 && !page_changed)
                {
                    152usize
                } else {
                    140usize
                };
                for y in cur_y_start..160usize {
                    let row_off = y * fb_w;
                    let blend_row = y < 152 && flip_bg > 0;
                    if aligned {
                        let dst = unsafe { (fb.data.as_mut_ptr() as *mut u32).add(row_off) };
                        for x in 224..240usize {
                            let raw = bg.pixel_rgba_u32(y * SCREEN_W as usize + x);
                            let out = if blend_row {
                                let r = lut_r[((raw & 0xFF) >> 3) as usize];
                                let g = lut_g[(((raw >> 8) & 0xFF) >> 3) as usize];
                                let b = lut_b[(((raw >> 16) & 0xFF) >> 3) as usize];
                                u32::from_le_bytes([r, g, b, 255])
                            } else {
                                raw | 0xFF00_0000
                            };
                            unsafe {
                                *dst.add(x) = out;
                            }
                        }
                    } else {
                        for x in 224..240usize {
                            let [mut r, mut g, mut b, _] = bg.rgba_at(y * SCREEN_W as usize + x);
                            if blend_row {
                                r = lut_r[(r >> 3) as usize];
                                g = lut_g[(g >> 3) as usize];
                                b = lut_b[(b >> 3) as usize];
                            }
                            fb.set_pixel(x as u32, y as u32, Rgba::rgb(r, g, b));
                        }
                    }
                }
                if let Some((x, y, y2)) = self.text_cursor() {
                    draw_text_cursor(fb, x, y, y2, flip_obj, GuideFlip::BLEND5, 0);
                    has_cursor = true;
                }
            }
            let bar_touched = prev_bar != cur_bar || (page_changed && prev_bar == cur_bar);
            let fbg_changed = prev_fbg != flip_bg && !page_change_already_solid;
            let eff_page_changed = page_changed && !page_change_already_solid;
            let (out_y0, out_y1, x_flags): (u64, u64, u64) =
                if !bar_touched && !eff_page_changed && !fbg_changed {
                    if cursor_changed {
                        (140, 160, 1u64 << 45)
                    } else if bar_touched {
                        (0, 16, 0)
                    } else {
                        (0, 0, 0)
                    }
                } else {
                    let dy1: u64 = if (cursor_changed && has_cursor) || entered_from_steady || eff_page_changed {
                        160
                    } else if !fbg_changed && bar_touched && !cursor_changed {
                        16
                    } else if self.page == 0 && dirty_y0 >= 56 {
                        88
                    } else if self.page == 1 && !cursor_changed {
                        143
                    } else {
                        152
                    };
                    let xf = if !bar_touched && !eff_page_changed && !entered_from_steady && !cursor_changed {
                        1u64 << 46
                    } else {
                        0
                    };
                    (dirty_y0.min(dy1), dy1, xf)
                };
            return Some(((ukey & !0xFFFF) & !(3u64 << 45)) | x_flags | (out_y0 << 8) | out_y1);
        }
        if (ukey >> 48) == 0xAA18 {
            let prev_tag = prev_k >> 48;
            if (prev_tag != 0xAA18 && prev_tag != 0xAA12)
                || fb_w != SCREEN_W as usize
                || fb.height != SCREEN_H as u32
                || (fb.data.as_ptr() as usize & 3) != 0
            {
                return None;
            }
            let entered = prev_tag != 0xAA18;
            let prev_page = (prev_k >> 32) & 0xF;
            let cur_page = (ukey >> 32) & 0xF;
            let page_changed = prev_page != cur_page;
            let first_pika_page = ((Self::oak_speech_start() - 3) as u64) & 0xF;
            let bar_changed =
                page_changed && ((prev_page == first_pika_page) != (cur_page == first_pika_page));
            if bar_changed {
                self.draw_intro_top_bar(
                    fb,
                    if cur_page == first_pika_page {
                        "\u{24B6}NEXT"
                    } else {
                        "\u{24B6}NEXT \u{24B7}BACK"
                    },
                );
            }
            let pose_changed =
                entered || bar_changed || (((prev_k >> 16) & 0xFFFF) != ((ukey >> 16) & 0xFFFF));
            let eva_changed =
                entered || page_changed || (((prev_k >> 40) & 0x1F) != ((ukey >> 40) & 0x1F));
            if pose_changed {
                let fill_word = u32::from_le_bytes([0, 123, 198, 255]);
                let base_ptr = fb.data.as_mut_ptr() as *mut u32;
                for y in 0..16usize {
                    let row_ptr = unsafe { base_ptr.add(y * fb_w) };
                    for x in 0..32usize {
                        unsafe {
                            *row_ptr.add(x) = fill_word;
                        }
                    }
                }
                if !firered_data::packed_rgba::INTRO_PIKA_BG_RGBA
                    .blit_opaque_rows_to_fb(&mut fb.data, 16, 35)
                {
                    return None;
                }
                let ride = self.pika_body.cmd_index().max(0) as i32;
                let body = self
                    .pika_body
                    .image(firered_data::sprite_anims::PIKACHU_BODY_ANIM)
                    .unwrap_or(0);
                let ears = self
                    .pika_ears
                    .image(firered_data::sprite_anims::PIKACHU_EARS_ANIM)
                    .unwrap_or(0);
                let eyes = self
                    .pika_eyes
                    .image(firered_data::sprite_anims::PIKACHU_EYES_ANIM)
                    .unwrap_or(0);
                blit_intro_sprite_frame(
                    fb,
                    firered_data::intro_gen::PIKACHU_BODY,
                    32,
                    32,
                    32,
                    body,
                    0,
                    1,
                    0,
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
                    0,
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
                    0,
                );
            }
            let cur_changed =
                entered || page_changed || (((prev_k >> 36) & 7) != ((ukey >> 36) & 7));
            let mut actual_text_y1: usize = 126;
            if eva_changed {
                let eva = self.flip.map(|f| f.eva()).unwrap_or(16);
                actual_text_y1 = self.with_current_dialogue(player_name, rival_name, |_text, pages| {
                    let mut shown = self.sub.min(pages.len() - 1);
                    let mut rem = self.revealed;
                    if pages.get(shown).map(|p| p.char_len()).unwrap_or(0) == 0 && shown > 0 {
                        shown -= 1;
                        rem = pages[shown].char_len();
                    }
                    let last = &pages[shown];
                    let last_rem = rem.min(Self::sub_len(last));
                    let mut remaining = last_rem;
                    let mut active_lines = 0usize;
                    for (idx, line) in last.lines.iter().enumerate() {
                        let take = remaining.min(line.chars().count());
                        if take > 0 {
                            active_lines = idx + 1;
                        }
                        remaining -= take;
                    }
                    (37 + active_lines * 14 + 2).clamp(39, 126)
                });
                if entered {
                    if !firered_data::packed_rgba::INTRO_PIKA_BG_RGBA
                        .blit_opaque_rows_to_fb(&mut fb.data, 35, 159)
                    {
                        return None;
                    }
                } else {
                    firered_data::packed_rgba::INTRO_PIKA_BG_RGBA.blit_band_with_pal_lut(
                        &mut fb.data,
                        fb_w,
                        SCREEN_W as usize,
                        SCREEN_H as usize,
                        0,
                        0,
                        37,
                        actual_text_y1,
                        11,
                        228,
                        false,
                        false,
                        false,
                        |c| u32::from_le_bytes([c[0], c[1], c[2], 255]),
                    );
                }
                self.with_current_dialogue(player_name, rival_name, |_text, pages| {
                    let mut shown = self.sub.min(pages.len() - 1);
                    let mut rem = self.revealed;
                    if pages.get(shown).map(|p| p.char_len()).unwrap_or(0) == 0 && shown > 0 {
                        shown -= 1;
                        rem = pages[shown].char_len();
                    }
                    let last = &pages[shown];
                    let last_rem = rem.min(Self::sub_len(last));
                    let (win_x, win_y) = (8i32, 32i32);
                    let ink = text_window_ink();
                    let shadow = text_window_shadow();
                    let mut max_text_y = win_y;
                    let mut max_pen_x = win_x + 3;
                    if eva > 0 {
                        let mut remaining = last_rem;
                        let mut pen = (win_x + 3, win_y + 5);
                        for line in last.lines.iter() {
                            let take = remaining.min(line.chars().count());
                            if take > 0 {
                                let end = if take >= line.len() {
                                    line.len()
                                } else {
                                    line.char_indices()
                                        .nth(take)
                                        .map_or(line.len(), |(idx, _)| idx)
                                };
                                let s_line = &line[..end];
                                crate::battle::draw_text_shadow_ls(
                                    fb, pen.0, pen.1, s_line, ink, shadow, 0,
                                );
                                max_pen_x = win_x + 220;
                                max_text_y = (pen.1 + 15).min(win_y + 120);
                            }
                            remaining -= take;
                            pen = (win_x + 3, pen.1 + 14);
                        }
                    }
                    if eva > 0 && eva < 16 && max_text_y > win_y + 5 && max_pen_x > win_x + 3 {
                        let art = &firered_data::packed_rgba::INTRO_PIKA_BG_RGBA;
                        let ink_w = u32::from_le_bytes([ink.r, ink.g, ink.b, 255]);
                        let shadow_w = u32::from_le_bytes([shadow.r, shadow.g, shadow.b, 255]);
                        let base_ptr = fb.data.as_mut_ptr() as *mut u32;
                        if (base_ptr as usize & 3) == 0 && fb_w == SCREEN_W as usize {
                            if let Some((src4, pal64)) = art.mode_4bpp_raw() {
                                let pal_u32: [u32; 16] = std::array::from_fn(|i| {
                                    let o = i * 4;
                                    u32::from_le_bytes([pal64[o], pal64[o + 1], pal64[o + 2], 255])
                                });
                                unsafe {
                                    blend_pika_text_4bpp_iwram(
                                        base_ptr,
                                        src4.as_ptr(),
                                        pal_u32.as_ptr(),
                                        win_x as usize + 3,
                                        max_pen_x as usize,
                                        win_y as usize + 5,
                                        max_text_y as usize,
                                        ink_w,
                                        shadow_w,
                                        eva,
                                    );
                                }
                            } else {
                                let inv_eva = 16 - eva;
                                for y in (win_y as usize + 5)..max_text_y as usize {
                                    let row_off = y * fb_w;
                                    let row_ptr = unsafe { base_ptr.add(row_off) };
                                    for x in (win_x as usize + 3)..max_pen_x as usize {
                                        let pw = unsafe { *row_ptr.add(x) };
                                        if pw != ink_w && pw != shadow_w {
                                            continue;
                                        }
                                        let aw = art.pixel_rgba_u32(row_off + x) | 0xFF00_0000;
                                        if pw == aw {
                                            continue;
                                        }
                                        let r =
                                            (((pw & 0xFF) * eva + (aw & 0xFF) * inv_eva) >> 4)
                                                as u8;
                                        let g = ((((pw >> 8) & 0xFF) * eva
                                            + ((aw >> 8) & 0xFF) * inv_eva)
                                            >> 4)
                                            as u8;
                                        let b = ((((pw >> 16) & 0xFF) * eva
                                            + ((aw >> 16) & 0xFF) * inv_eva)
                                            >> 4)
                                            as u8;
                                        unsafe {
                                            *row_ptr.add(x) = u32::from_le_bytes([r, g, b, 255]);
                                        }
                                    }
                                }
                            }
                        } else {
                            let inv_eva = 16 - eva;
                            for y in (win_y as usize + 5)..max_text_y as usize {
                                let row_off = y * fb_w;
                                let row_ptr = unsafe { base_ptr.add(row_off) };
                                for x in (win_x as usize + 3)..max_pen_x as usize {
                                    let pw = unsafe { *row_ptr.add(x) };
                                    if pw != ink_w && pw != shadow_w {
                                        continue;
                                    }
                                    let aw = art.pixel_rgba_u32(row_off + x) | 0xFF00_0000;
                                    if pw == aw {
                                        continue;
                                    }
                                    let r =
                                        (((pw & 0xFF) * eva + (aw & 0xFF) * inv_eva) >> 4) as u8;
                                    let g = ((((pw >> 8) & 0xFF) * eva
                                        + ((aw >> 8) & 0xFF) * inv_eva)
                                        >> 4) as u8;
                                    let b = ((((pw >> 16) & 0xFF) * eva
                                        + ((aw >> 16) & 0xFF) * inv_eva)
                                        >> 4) as u8;
                                    unsafe {
                                        *row_ptr.add(x) = u32::from_le_bytes([r, g, b, 255]);
                                    }
                                }
                            }
                        }
                    }
                });
            }
            if cur_changed {
                if !entered {
                    let art = &firered_data::packed_rgba::INTRO_PIKA_BG_RGBA;
                    let base_ptr = fb.data.as_mut_ptr() as *mut u32;
                    for y in 140..159usize {
                        let row_off = y * fb_w;
                        let row_ptr = unsafe { base_ptr.add(row_off) };
                        for x in 220..240usize {
                            let aw = art.pixel_rgba_u32(row_off + x) | 0xFF00_0000;
                            unsafe {
                                *row_ptr.add(x) = aw;
                            }
                        }
                    }
                }
                if let Some((x, y, y2)) = self.text_cursor() {
                    draw_text_cursor(fb, x, y, y2, 0, [0, 0, 0], 0);
                }
            }
            let top_y0: u64 = if bar_changed { 0 } else { 1 };
            let ty1 = actual_text_y1 as u64;
            let (y0, y1, x_flags): (u64, u64, u64) =
                match (pose_changed || bar_changed, eva_changed, cur_changed) {
                    (false, false, false) => (0, 0, 0),
                    (false, false, true) => (140, 0x9F, 1u64 << 47),
                    (true, false, false) => (top_y0, 35, if bar_changed { 0 } else { 1u64 << 46 }),
                    (false, true, false) if !entered => (37, ty1, 1u64 << 45),
                    (true, true, false) if !entered => (top_y0, ty1, 0),
                    (false, true, _) => (35, 0x9F, 0),
                    (true, _, _) => (top_y0, 0x9F, 0),
                };
            return Some(((ukey & !0xFFFF) & !(7u64 << 45)) | x_flags | (y0 << 8) | y1);
        }
        if (ukey >> 48) == 0xAA17 {
            let from_aa17 = (prev_k >> 48) == 0xAA17;
            let from_a900 = (prev_k >> 48) == 0xA900 && (prev_k & 7) == 0;
            if (!from_aa17 && !from_a900)
                || fb_w != SCREEN_W as usize
                || fb.height != SCREEN_H as u32
            {
                return None;
            }
            let page_or_sub_changed = !from_aa17
                || ((prev_k >> 40) & 0x1F) != ((ukey >> 40) & 0x1F)
                || ((prev_k >> 36) & 0xF) != ((ukey >> 36) & 0xF);
            let prev_fade_bg = if from_aa17 {
                ((prev_k >> 31) & 0x1F) as u8
            } else {
                0
            };
            let prev_rev = if page_or_sub_changed {
                0
            } else {
                ((prev_k >> 20) & 0x7FF) as usize
            };
            let cur_rev = ((ukey >> 20) & 0x7FF) as usize;
            let rebuild_box = page_or_sub_changed || cur_rev < prev_rev;
            let fade = self.exit_fade();
            let prev_peak_white =
                from_aa17 && prev_fade_bg >= 16 && ((prev_k >> 45) & 1) != 0;
            let cur_peak_white = fade.0 >= 16
                && fade.1 >= 16
                && self
                    .nidoran
                    .as_ref()
                    .is_some_and(|n| n.frame < Nidoran::MON_FADE_START);
            let aligned_top =
                (fb.data.as_ptr() as usize & 3) == 0 && fb.data.len() >= 115 * fb_w * 4;
            let mut narrow_nidoran_x = false;
            let y0_top: usize = if cur_peak_white && aligned_top {
                if prev_peak_white {
                    if rebuild_box {
                        112
                    } else if cur_rev > prev_rev {
                        120
                    } else {
                        115
                    }
                } else {
                    // Peak white flash (`fade == (16, 16)`): backdrop (`0..115`), platform, Oak
                    // portrait, and Nidoran/particles all blend to 100% solid white `(255,255,255)`!
                    let (_, words, _) =
                        unsafe { fb.data[..115 * fb_w * 4].align_to_mut::<u32>() };
                    words.fill(0xFFFF_FFFF);
                    0
                }
            } else {
                let top = if !rebuild_box
                    && !prev_peak_white
                    && fade.0 < 16
                    && fade.0 == prev_fade_bg
                    && self.intro_portrait_offset() == 0
                    && aligned_top
                {
                    let y_bg0 = if fade == (0, 0)
                        && self.nidoran.as_ref().is_some_and(|n| {
                            n.frame < Nidoran::OPEN || n.frame >= Nidoran::MON_FADE_START + 20
                        })
                    {
                        50usize
                    } else if self
                        .nidoran
                        .as_ref()
                        .is_some_and(|n| n.frame <= Nidoran::OPEN + 5)
                    {
                        32usize
                    } else {
                        11usize
                    };
                    if fade.0 > 0 {
                        let lut: [u8; 32] = std::array::from_fn(|v5| {
                            crate::fade::blend5((v5 as u8) << 3, 31, fade.0)
                        });
                        firered_data::packed_rgba::INTRO_OAK_BG_RGBA.blit_band_with_pal_lut(
                            &mut fb.data,
                            fb_w,
                            SCREEN_W as usize,
                            SCREEN_H as usize,
                            0,
                            0,
                            y_bg0,
                            115,
                            32,
                            168,
                            false,
                            false,
                            false,
                            |c| {
                                u32::from_le_bytes([
                                    lut[(c[0] >> 3) as usize],
                                    lut[(c[1] >> 3) as usize],
                                    lut[(c[2] >> 3) as usize],
                                    255,
                                ])
                            },
                        );
                    } else {
                        firered_data::packed_rgba::INTRO_OAK_BG_RGBA.blit_band_with_pal_lut(
                            &mut fb.data,
                            fb_w,
                            SCREEN_W as usize,
                            SCREEN_H as usize,
                            0,
                            0,
                            y_bg0,
                            115,
                            32,
                            168,
                            false,
                            false,
                            false,
                            |c| u32::from_le_bytes([c[0], c[1], c[2], 255]),
                        );
                    }
                    narrow_nidoran_x = true;
                    y_bg0
                } else {
                    if fade.0 > 0 {
                        let lut: [u8; 32] = std::array::from_fn(|v5| {
                            crate::fade::blend5((v5 as u8) << 3, 31, fade.0)
                        });
                        if !firered_data::packed_rgba::INTRO_OAK_BG_RGBA.blit_opaque_rows_with_map(
                            &mut fb.data,
                            0,
                            115,
                            |r, g, b| {
                                u32::from_le_bytes([
                                    lut[(r >> 3) as usize],
                                    lut[(g >> 3) as usize],
                                    lut[(b >> 3) as usize],
                                    255,
                                ])
                            },
                        ) {
                            return None;
                        }
                    } else if !firered_data::packed_rgba::INTRO_OAK_BG_RGBA
                        .blit_opaque_rows_to_fb(&mut fb.data, 0, 115)
                    {
                        return None;
                    }
                    0
                };
                self.draw_intro_platform(fb, fade.1, crate::fade::FadeColor::White);
                let portrait = firered_data::studio_intro_art::portrait("oak");
                let p_skip = top.saturating_sub(16).min(96);
                if p_skip < 96 {
                    blit_intro_sprite(
                        fb,
                        &portrait[p_skip * 64 * 4..],
                        64,
                        (96 - p_skip) as i32,
                        88 + self.intro_portrait_offset(),
                        16 + p_skip as i32,
                        fade.0,
                        crate::fade::FadeColor::White,
                    );
                }
                top
            };
            if rebuild_box {
                draw_field_message_frame(fb, false);
                for y in 0..32usize {
                    let row = (120 + y) * fb_w + 16;
                    fb.data[row * 4..(row + 208) * 4].fill(255);
                }
            }
            if rebuild_box || cur_rev > prev_rev {
                self.with_current_dialogue(player_name, rival_name, |_text, pages| {
                    let mut shown = self.sub.min(pages.len() - 1);
                    let mut rem = self.revealed;
                    if pages.get(shown).map(|p| p.char_len()).unwrap_or(0) == 0 && shown > 0 {
                        shown -= 1;
                        rem = pages[shown].char_len();
                    }
                    let last = &pages[shown];
                    let last_rem = rem.min(Self::sub_len(last));
                    let ink = text_window_ink();
                    let shadow = text_window_shadow();
                    let start = last.lines.len().saturating_sub(2);
                    let mut remaining = last_rem;
                    let mut char_base = last
                        .lines
                        .iter()
                        .take(start)
                        .map(|l| l.chars().count())
                        .sum::<usize>();
                    for (i, line) in last.lines.iter().enumerate().skip(start) {
                        let line_chars = line.chars().count();
                        let take = remaining.min(line_chars);
                        if take > 0 && (rebuild_box || char_base + take > prev_rev) {
                            let y = 121 + (i - start) as i32 * FIELD_LINE_PX;
                            let skip_chars = if rebuild_box {
                                0
                            } else {
                                prev_rev.saturating_sub(char_base).min(take)
                            };
                            let mut pen_x = 16i32;
                            let mut start_byte = 0usize;
                            let mut end = line.len();
                            for (ci, (b_idx, ch)) in line.char_indices().enumerate() {
                                if ci == skip_chars {
                                    start_byte = b_idx;
                                }
                                if ci < skip_chars {
                                    if let Some(code) = LatinFont::code_char(ch) {
                                        pen_x += LatinFont::width(code) as i32;
                                    } else {
                                        pen_x += 8;
                                    }
                                }
                                if ci == take {
                                    end = b_idx;
                                    break;
                                }
                            }
                            if skip_chars < take {
                                crate::battle::draw_text_shadow_ls(
                                    fb,
                                    pen_x,
                                    y,
                                    &line[start_byte..end],
                                    ink,
                                    shadow,
                                    0,
                                );
                            }
                        }
                        remaining -= take;
                        char_base += line_chars;
                    }
                });
            }
            if !(cur_peak_white && aligned_top) {
                self.draw_nidoran(fb);
            }
            let y1: u64 = if rebuild_box {
                0xA0
            } else if cur_rev > prev_rev {
                0x99
            } else {
                0x73
            };
            let x_flag: u64 = if !narrow_nidoran_x {
                0
            } else if cur_rev == prev_rev {
                0x1_0000
            } else {
                0x2_0000
            };
            return Some(
                (ukey & !0x3_FFFF) | x_flag | ((y0_top.min(y1 as usize) as u64) << 8) | y1,
            );
        }
        if (ukey >> 48) == 0xAA12 {
            let from_aa18 = (prev_k >> 48) == 0xAA18
                && ((prev_k >> 32) & 0xF) == ((ukey >> 32) & 0xF)
                && ((prev_k >> 40) & 0x1F) == 16;
            if !from_aa18
                && ((prev_k >> 48) != 0xAA12 || ((prev_k >> 32) & 0xF) != ((ukey >> 32) & 0xF))
            {
                return None;
            }
            let cur_rev = ((ukey >> 16) & 0x7FF) as usize;
            let prev_rev = if from_aa18 {
                cur_rev
            } else {
                ((prev_k >> 16) & 0x7FF) as usize
            };
            if cur_rev < prev_rev {
                return None;
            }
            if cur_rev > prev_rev {
                self.with_current_dialogue(player_name, rival_name, |_text, pages| {
                    let mut shown = self.sub.min(pages.len() - 1);
                    let mut rem = self.revealed;
                    if pages.get(shown).map(|p| p.char_len()).unwrap_or(0) == 0 && shown > 0 {
                        shown -= 1;
                        rem = pages[shown].char_len();
                    }
                    let last = &pages[shown];
                    let last_rem = rem.min(Self::sub_len(last));
                    let ink = text_window_ink();
                    let shadow = text_window_shadow();
                    let mut remaining = last_rem;
                    let mut char_base = 0usize;
                    let mut pen_y = 37i32;
                    for line in last.lines.iter() {
                        let line_chars = line.chars().count();
                        let take = remaining.min(line_chars);
                        if take > 0 && char_base + take > prev_rev {
                            let end = line
                                .char_indices()
                                .nth(take)
                                .map_or(line.len(), |(idx, _)| idx);
                            crate::battle::draw_text_shadow_ls(
                                fb,
                                11,
                                pen_y,
                                &line[..end],
                                ink,
                                shadow,
                                0,
                            );
                        }
                        remaining -= take;
                        char_base += line_chars;
                        pen_y += 14;
                    }
                });
            }
            let pose_changed =
                from_aa18 || (((prev_k >> 36) & 0xFFF) != ((ukey >> 36) & 0xFFF));
            let cur_changed =
                from_aa18 || (((prev_k >> 28) & 7) != ((ukey >> 28) & 7));
            let rev_changed = cur_rev > prev_rev;
            let bg = &firered_data::packed_rgba::INTRO_PIKA_BG_RGBA;
            let aligned =
                (fb.data.as_ptr() as usize & 3) == 0 && fb.data.len() >= SCREEN_H as usize * fb_w * 4;
            if pose_changed {
                let bar_w = u32::from_le_bytes([0, 123, 198, 255]);
                for y in 0..16usize {
                    let row_off = y * fb_w;
                    if aligned {
                        let dst = unsafe { (fb.data.as_mut_ptr() as *mut u32).add(row_off) };
                        for x in 0..36usize {
                            unsafe {
                                *dst.add(x) = bar_w;
                            }
                        }
                    } else {
                        for x in 0..36usize {
                            fb.set_pixel(x as u32, y as u32, Rgba::rgb(0, 123, 198));
                        }
                    }
                }
                for y in 16..34usize {
                    let row_off = y * fb_w;
                    if aligned {
                        let dst = unsafe { (fb.data.as_mut_ptr() as *mut u32).add(row_off) };
                        for x in 0..36usize {
                            unsafe {
                                *dst.add(x) =
                                    bg.pixel_rgba_u32(y * SCREEN_W as usize + x) | 0xFF00_0000;
                            }
                        }
                    } else {
                        for x in 0..36usize {
                            let [r, g, b, _] = bg.rgba_at(y * SCREEN_W as usize + x);
                            fb.set_pixel(x as u32, y as u32, Rgba::rgb(r, g, b));
                        }
                    }
                }
                let ride = self.pika_body.cmd_index().max(0) as i32;
                let body = self
                    .pika_body
                    .image(firered_data::sprite_anims::PIKACHU_BODY_ANIM)
                    .unwrap_or(0);
                let ears = self
                    .pika_ears
                    .image(firered_data::sprite_anims::PIKACHU_EARS_ANIM)
                    .unwrap_or(0);
                let eyes = self
                    .pika_eyes
                    .image(firered_data::sprite_anims::PIKACHU_EYES_ANIM)
                    .unwrap_or(0);
                blit_intro_sprite_frame(
                    fb,
                    firered_data::intro_gen::PIKACHU_BODY,
                    32,
                    32,
                    32,
                    body,
                    0,
                    1,
                    0,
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
                    0,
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
                    0,
                );
            }
            if cur_changed {
                for y in 138..159usize {
                    let row_off = y * fb_w;
                    if aligned {
                        let dst = unsafe { (fb.data.as_mut_ptr() as *mut u32).add(row_off) };
                        for x in 220..238usize {
                            unsafe {
                                *dst.add(x) =
                                    bg.pixel_rgba_u32(y * SCREEN_W as usize + x) | 0xFF00_0000;
                            }
                        }
                    } else {
                        for x in 220..238usize {
                            let [r, g, b, _] = bg.rgba_at(y * SCREEN_W as usize + x);
                            fb.set_pixel(x as u32, y as u32, Rgba::rgb(r, g, b));
                        }
                    }
                }
                if let Some((x, y, y2)) = self.text_cursor() {
                    draw_text_cursor(fb, x, y, y2, 0, [0, 0, 0], 0);
                }
            }
            let (y0, y1, x_flags): (u64, u64, u64) = match (pose_changed, cur_changed, rev_changed)
            {
                (false, false, false) => (0, 0, 0),
                (true, false, false) => (0, 34, 1u64 << 31),
                (false, true, false) => (138, 159, 1u64 << 27),
                _ => (
                    if pose_changed { 0 } else { 35 },
                    if cur_changed { 159 } else { 138 },
                    0,
                ),
            };
            let clean = (ukey & !0xFFFF) & !((1u64 << 31) | (1u64 << 27));
            return Some(clean | x_flags | (y0 << 8) | y1);
        }
        if (ukey >> 48) == 0xA900 {
            if (prev_k >> 48) == 0xAA17 {
                let prev_fade = (prev_k >> 31) & 0x1F;
                if prev_fade != 0
                    || (ukey & 7) != 0
                    || self.intro_portrait_offset() != 0
                    || self.gender_page()
                {
                    return None;
                }
            } else {
                const SHIFT_OR_CURSOR_MASK: u64 = 0x0000_FFFF_0000_0008;
                let gender_cursor_mask = if self.gender_page() && self.gender_menu_open {
                    0x0000_0000_0000_0100
                } else {
                    0
                };
                let page_mask = if (prev_k & 7) == 0 && (ukey & 7) == 0 {
                    0x0000_0000_1F00_0000
                } else {
                    0
                };
                let mask = SHIFT_OR_CURSOR_MASK | gender_cursor_mask | page_mask;
                if (prev_k & !mask) != (ukey & !mask) {
                    return None;
                }
            }
        } else if (ukey >> 48) == 0xAA11 && (prev_k >> 48) == 0xAA11 {
            const CUR_FADE_MASK: u64 = 0x3FF << 24;
            if (prev_k & !CUR_FADE_MASK) != (ukey & !CUR_FADE_MASK) {
                return None;
            }
        } else if (ukey >> 48) == 0xAA11 && (prev_k >> 48) == 0xAA15 {
            let cur_page = (ukey >> 16) & 7;
            if ((prev_k >> 40) & 7) != cur_page
                || ((prev_k >> 36) & 7) != cur_page
                || ((prev_k >> 24) & 0xFF) != 0
            {
                return None;
            }
        } else if prev_k != ukey {
            return None;
        }
        if (ukey >> 48) == 0xAA11 {
            let bg = match self.page {
                0 => &firered_data::packed_rgba::INTRO_CONTROLS_GUIDE_1_RGBA,
                1 => &firered_data::packed_rgba::INTRO_CONTROLS_GUIDE_2_RGBA,
                _ => &firered_data::packed_rgba::INTRO_CONTROLS_GUIDE_3_RGBA,
            };
            let aligned =
                (fb.data.as_ptr() as usize & 3) == 0 && fb.data.len() >= SCREEN_H as usize * fb_w * 4;
            for y in 142..160usize {
                let row_off = y * fb_w;
                if aligned {
                    let dst = unsafe { (fb.data.as_mut_ptr() as *mut u32).add(row_off) };
                    for x in 224..240usize {
                        unsafe {
                            *dst.add(x) = bg.pixel_rgba_u32(y * SCREEN_W as usize + x) | 0xFF00_0000;
                        }
                    }
                } else {
                    for x in 224..240usize {
                        let [r, g, b, _] = bg.rgba_at(y * SCREEN_W as usize + x);
                        fb.set_pixel(x as u32, y as u32, Rgba::rgb(r, g, b));
                    }
                }
            }
            if let Some((x, y, y2)) = self.text_cursor() {
                draw_text_cursor(
                    fb,
                    x,
                    y,
                    y2,
                    self.pika_fade_prev,
                    [0, 0, 0],
                    self.guide_entry_prev,
                );
            }
            return Some(ukey);
        }
        let from_aa17 = (prev_k >> 48) == 0xAA17;
        let cur_portrait_off = self.intro_portrait_offset() as u8;
        let prev_shift = if from_aa17 {
            0
        } else {
            ((prev_k >> 32) & 0xFF) as u8
        };
        let shift_changed = prev_shift != cur_portrait_off;
        let page_changed = from_aa17 || ((prev_k >> 24) & 0x1F) != ((ukey >> 24) & 0x1F);
        let gender_cursor_bit = if self.gender_page() && self.gender_menu_open {
            0x0000_0000_0000_0100u64
        } else {
            0
        };
        let menu_mask = 0x0000_FF00_0000_0000u64 | gender_cursor_bit;
        let menu_changed = !from_aa17 && (prev_k & menu_mask) != (ukey & menu_mask);
        let narrow_shift_slide = shift_changed
            && !from_aa17
            && !page_changed
            && !menu_changed
            && (ukey & 7) == 0
            && (prev_k & 7) == 0
            && self.nidoran.is_none()
            && fb_w == SCREEN_W as usize
            && fb.height == SCREEN_H as u32
            && (fb.data.as_ptr() as usize & 3) == 0;
        if shift_changed {
            if narrow_shift_slide {
                let x0 = (72 + usize::from(prev_shift.min(cur_portrait_off))).min(SCREEN_W as usize);
                let x1 = (168 + usize::from(prev_shift.max(cur_portrait_off))).min(SCREEN_W as usize);
                firered_data::packed_rgba::INTRO_OAK_BG_RGBA.blit_band_with_pal_lut(
                    &mut fb.data,
                    fb_w,
                    SCREEN_W as usize,
                    SCREEN_H as usize,
                    0,
                    0,
                    16,
                    115,
                    x0,
                    x1,
                    false,
                    false,
                    false,
                    |c| u32::from_le_bytes([c[0], c[1], c[2], 255]),
                );
            } else {
                let _ = firered_data::packed_rgba::INTRO_OAK_BG_RGBA.blit_opaque_rows_to_fb(
                    &mut fb.data,
                    16,
                    115,
                );
            }
            self.draw_intro_platform(fb, 0, crate::fade::FadeColor::Black);
            let n_pages = Self::page_texts_len();
            let portrait = if self.gender_page() {
                None
            } else if (n_pages + 1..=n_pages + 3).contains(&self.page) {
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
                blit_intro_sprite(
                    fb,
                    portrait,
                    64,
                    96,
                    88 + self.intro_portrait_offset(),
                    16,
                    0,
                    crate::fade::FadeColor::Black,
                );
            }
            self.draw_nidoran(fb);
        }
        if page_changed {
            draw_field_message_frame(fb, false);
        }
        let (win_x, win_y) = (16i32, 120i32);
        for y in 0..32usize {
            let row = (win_y as usize + y) * fb_w + win_x as usize;
            fb.data[row * 4..(row + 208) * 4].fill(255);
        }
        if shift_changed || menu_changed {
            if self.gender_page() && self.gender_menu_open {
                self.draw_gender_window(fb);
            }
            let n = Self::page_texts_len();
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
        }
        self.with_current_dialogue(player_name, rival_name, |_text, pages| {
            let mut shown = self.sub.min(pages.len() - 1);
            let mut rem = self.revealed;
            if pages.get(shown).map(|p| p.char_len()).unwrap_or(0) == 0 && shown > 0 {
                shown -= 1;
                rem = pages[shown].char_len();
            }
            let last = &pages[shown];
            let last_rem = rem.min(Self::sub_len(last));
            let sub_len = pages.get(self.sub).map(|p| p.char_len()).unwrap_or(0);
            let arrow = Self::intro_parked_pages(pages, self.revealed, self.sub, sub_len)
                .then(|| self.arrow_frames.checked_sub(self.arrow_delay))
                .flatten();
            let lines = &last.lines;
            let ink = text_window_ink();
            let shadow = text_window_shadow();
            let start = lines.len().saturating_sub(2);
            let mut remaining = last_rem;
            let mut pen = (win_x, win_y + 1);
            for (i, line) in lines.iter().enumerate().skip(start) {
                let take = remaining.min(line.chars().count());
                let end = line
                    .char_indices()
                    .nth(take)
                    .map_or(line.len(), |(idx, _)| idx);
                let shown_str = &line[..end];
                let y = win_y + 1 + (i - start) as i32 * FIELD_LINE_PX;
                crate::battle::draw_text_shadow_ls(fb, win_x, y, shown_str, ink, shadow, 0);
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
            Some(if shift_changed || menu_changed {
                ukey | 8
            } else {
                ukey
            })
        })
    }

    /// BG2 and semitransparent platform OBJ each blend against their raw
    /// second target; keep overlapping shoes out of a double blend.
    pub(in crate::game) fn draw_intro_alpha(&self, fb: &mut FrameBuffer, pic: &[u8], alpha: u32, platform_visible: bool) {
        self.draw_intro_alpha_at(fb, pic, alpha, platform_visible, 0);
    }

    pub(in crate::game) fn draw_intro_alpha_at(&self, fb: &mut FrameBuffer, pic: &[u8], alpha: u32, platform_visible: bool, offset: u32) {
        self.draw_intro_alpha_at_rows(fb, pic, alpha, platform_visible, offset, false, None);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_intro_alpha_at_rows(
        &self,
        fb: &mut FrameBuffer,
        pic: &[u8],
        alpha: u32,
        platform_visible: bool,
        offset: u32,
        partial_rows: bool,
        narrow_x: Option<(usize, usize)>,
    ) {
        let fb_w = fb.width as usize;
        if let Some((x0, x1)) = narrow_x.filter(|&(x0, x1)| {
            partial_rows
                && x0 < x1
                && fb_w == SCREEN_W as usize
                && fb.height == SCREEN_H as u32
                && (fb.data.as_ptr() as usize & 3) == 0
        }) {
            firered_data::packed_rgba::INTRO_OAK_BG_RGBA.blit_band_with_pal_lut(
                &mut fb.data,
                fb_w,
                SCREEN_W as usize,
                SCREEN_H as usize,
                0,
                0,
                16,
                128,
                x0,
                x1,
                false,
                false,
                false,
                |c| u32::from_le_bytes([c[0], c[1], c[2], 255]),
            );
        } else if partial_rows
            && firered_data::packed_rgba::INTRO_OAK_BG_RGBA
                .blit_opaque_rows_to_fb(&mut fb.data, 16, 128)
        {
            // Rows 0..16 and 128..160 already hold `INTRO_OAK_BG_RGBA`.
        } else {
            blit_intro_packed_screen(fb, &firered_data::packed_rgba::INTRO_OAK_BG_RGBA);
        }
        if alpha == 0 {
            return;
        }
        if alpha >= 16 && fb.height == SCREEN_H as u32 {
            if platform_visible {
                for cell in 0..3 {
                    let piece = &firered_data::intro_gen::PLATFORM[cell * 32 * 32 * 4..];
                    crate::battle::blit_rgba(
                        fb,
                        piece,
                        32,
                        32,
                        72 + cell as i32 * 32 + offset as i32,
                        96,
                    );
                }
            }
            crate::battle::blit_rgba(fb, pic, 64, 96, 88 + offset as i32, 16);
            return;
        }
        let fb_w = fb.width as usize;
        let off = offset as usize;
        let inv_alpha = 16 - alpha;
        let aligned = (fb.data.as_ptr() as usize & 3) == 0
            && fb.data.len() >= SCREEN_H as usize * fb_w * 4;
        let platform = firered_data::intro_gen::PLATFORM;
        #[cfg_attr(
            all(target_os = "none", target_arch = "arm"),
            instruction_set(arm::a32)
        )]
        #[cfg_attr(target_os = "none", optimize(size))]
        #[inline(never)]
        unsafe fn blend_intro_alpha_iwram(
            fb_u32: *mut u32,
            fb_w: usize,
            plat_u8: *const u8,
            pic_u8: *const u8,
            off: usize,
            alpha: u32,
            platform_visible: bool,
        ) {
            let inv_alpha = 16 - alpha;
            if platform_visible {
                let mut y = 0usize;
                while y < 32 {
                    let dst_row = (y + 96) * fb_w + 72 + off;
                    let mut x = 0usize;
                    while x < 96 && dst_row + x < (y + 97) * fb_w {
                        let cell = x >> 5;
                        let si = (cell * 1024 + y * 32 + (x & 31)) << 2;
                        let sa = unsafe { *plat_u8.add(si + 3) };
                        if sa != 0 {
                            let sr = unsafe { *plat_u8.add(si) } as u32;
                            let sg = unsafe { *plat_u8.add(si + 1) } as u32;
                            let sb = unsafe { *plat_u8.add(si + 2) } as u32;
                            let p = unsafe { fb_u32.add(dst_row + x) };
                            let cur = unsafe { *p };
                            let r = ((sr * alpha + (cur & 0xFF) * inv_alpha) >> 4) as u8;
                            let g = ((sg * alpha + ((cur >> 8) & 0xFF) * inv_alpha) >> 4) as u8;
                            let b = ((sb * alpha + ((cur >> 16) & 0xFF) * inv_alpha) >> 4) as u8;
                            unsafe {
                                *p = u32::from_le_bytes([r, g, b, 255]);
                            }
                        }
                        x += 1;
                    }
                    y += 1;
                }
            }
            let mut y = 0usize;
            while y < 96 {
                let dst_row = (y + 16) * fb_w + 88 + off;
                let mut x = 0usize;
                while x < 64 && dst_row + x < (y + 17) * fb_w {
                    let si = (y * 64 + x) << 2;
                    let sa = unsafe { *pic_u8.add(si + 3) };
                    if sa != 0 {
                        let sr = unsafe { *pic_u8.add(si) } as u32;
                        let sg = unsafe { *pic_u8.add(si + 1) } as u32;
                        let sb = unsafe { *pic_u8.add(si + 2) } as u32;
                        let mut bg_w = unsafe { *fb_u32.add(dst_row + x) };
                        if platform_visible && y >= 80 {
                            let px = x + 16;
                            let py = y - 80;
                            let pi = ((px >> 5) * 1024 + py * 32 + (px & 31)) << 2;
                            if unsafe { *plat_u8.add(pi + 3) } != 0 {
                                bg_w = u32::from_le_bytes([
                                    unsafe { *plat_u8.add(pi) },
                                    unsafe { *plat_u8.add(pi + 1) },
                                    unsafe { *plat_u8.add(pi + 2) },
                                    255,
                                ]);
                            }
                        }
                        let r = ((sr * alpha + (bg_w & 0xFF) * inv_alpha) >> 4) as u8;
                        let g = ((sg * alpha + ((bg_w >> 8) & 0xFF) * inv_alpha) >> 4) as u8;
                        let b = ((sb * alpha + ((bg_w >> 16) & 0xFF) * inv_alpha) >> 4) as u8;
                        unsafe {
                            *fb_u32.add(dst_row + x) = u32::from_le_bytes([r, g, b, 255]);
                        }
                    }
                    x += 1;
                }
                y += 1;
            }
        }

        if aligned && pic.len() >= 64 * 96 * 4 && platform.len() >= 3 * 32 * 32 * 4 {
            unsafe {
                blend_intro_alpha_iwram(
                    fb.data.as_mut_ptr() as *mut u32,
                    fb_w,
                    platform.as_ptr(),
                    pic.as_ptr(),
                    off,
                    alpha,
                    platform_visible,
                );
            }
            return;
        }
        if platform_visible {
            for y in 0..32usize {
                let dst_row = (y + 96) * fb_w + 72 + off;
                for x in 0..96usize {
                    let cell = x / 32;
                    let i = (cell * 32 * 32 + y * 32 + x % 32) * 4;
                    if platform[i + 3] == 0 {
                        continue;
                    }
                    let di = (dst_row + x) * 4;
                    fb.data[di] =
                        ((platform[i] as u32 * alpha + fb.data[di] as u32 * inv_alpha) >> 4) as u8;
                    fb.data[di + 1] = ((platform[i + 1] as u32 * alpha
                        + fb.data[di + 1] as u32 * inv_alpha)
                        >> 4) as u8;
                    fb.data[di + 2] = ((platform[i + 2] as u32 * alpha
                        + fb.data[di + 2] as u32 * inv_alpha)
                        >> 4) as u8;
                    fb.data[di + 3] = 255;
                }
            }
        }
        for y in 0..96usize {
            let dst_row = (y + 16) * fb_w + 88 + off;
            for x in 0..64usize {
                let i = (y * 64 + x) * 4;
                if pic[i + 3] == 0 {
                    continue;
                }
                let di = (dst_row + x) * 4;
                let mut bg = [fb.data[di], fb.data[di + 1], fb.data[di + 2]];
                if platform_visible && y + 16 >= 96 {
                    let px = x + 16;
                    let py = y + 16 - 96;
                    let pi = ((px / 32) * 32 * 32 + py * 32 + px % 32) * 4;
                    if platform[pi + 3] != 0 {
                        bg = [platform[pi], platform[pi + 1], platform[pi + 2]];
                    }
                }
                fb.data[di] = ((pic[i] as u32 * alpha + bg[0] as u32 * inv_alpha) >> 4) as u8;
                fb.data[di + 1] = ((pic[i + 1] as u32 * alpha + bg[1] as u32 * inv_alpha) >> 4) as u8;
                fb.data[di + 2] = ((pic[i + 2] as u32 * alpha + bg[2] as u32 * inv_alpha) >> 4) as u8;
                fb.data[di + 3] = 255;
            }
        }
    }

    pub(in crate::game) fn draw(&self, fb: &mut FrameBuffer, player_name: &str, rival_name: &str) {
        if let Some((pic, alpha, plat, off)) = self.active_alpha_transition() {
            self.draw_intro_alpha_at(fb, pic, alpha, plat, off);
            return;
        }
        match self.naming_transition.as_ref() {
            Some(IntroNamingTransition::ReturnOut { fade }) => {
                let entry = self.name_entry.as_ref().expect("return fade keyboard");
                entry.draw_faded_no_message(fb, fade);
                return;
            }
            Some(IntroNamingTransition::ReturnIn { fade }) => {
                let n = Self::page_texts_len();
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
                entry.draw_faded_no_message(fb, fade);
                return;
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
        self.with_current_dialogue(player_name, rival_name, |_text, pages| {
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
            let sub_len = pages.get(self.sub).map(|p| p.char_len()).unwrap_or(0);
            let arrow = Self::intro_parked_pages(pages, self.revealed, self.sub, sub_len)
                .then(|| self.arrow_frames.checked_sub(self.arrow_delay))
                .flatten();
            self.draw_intro_box(fb, last, last_rem, arrow, self.exit_fade());
        });
        // 操作说明那一屏自己的翻页（M903）：那条淡的底色是 **`GetTextWindowPalette
        // (2)[15]`**（那一屏的蓝），不是黑 —— 所以不能借 `pika_fade` 那一遍。
        // 混的是 **BG 调色板 0-11 那一层**：原作选的调色板是 `PALETTES_OBJECTS |
        // 0xDFFF`，`0xDFFF` 里唯一清掉的是 bit 13 —— 顶条与那两条分隔线用的正是
        // 调色板 13（`CreateTopBarWindowLoadPalette(0, 30, 0, 13, …)` 与 case 7 那
        // 三行 `0xD00F`/`0xD002`/`0xD00E`），所以它们整条翻页都不跟着淡（真机
        // 逐帧读数：混的那一段 bbox 永远从 y=24 起、到 y=151 止，见 notes §1）。
        if let Some((bg, _obj)) = self.guide_flip_fade() {
            let already_preblended = self.page < GUIDE_PAGES
                && fb.width == SCREEN_W as u32
                && fb.height == SCREEN_H as u32
                && (fb.data.as_ptr() as usize & 3) == 0
                && fb.data.len() >= SCREEN_W as usize * SCREEN_H as usize * 4;
            if bg > 0 && !already_preblended {
                // 顶条那两行 + 上下各一条 8px 的分隔线行：调色板 13 的地盘。
                let lut_r: [u8; 32] =
                    std::array::from_fn(|v5| crate::fade::blend5((v5 as u8) << 3, GuideFlip::BLEND5[0], bg));
                let lut_g: [u8; 32] =
                    std::array::from_fn(|v5| crate::fade::blend5((v5 as u8) << 3, GuideFlip::BLEND5[1], bg));
                let lut_b: [u8; 32] =
                    std::array::from_fn(|v5| crate::fade::blend5((v5 as u8) << 3, GuideFlip::BLEND5[2], bg));
                crate::game::apply_rgb5_3lut_range_to_fb(
                    fb,
                    24 * SCREEN_W as usize,
                    152 * SCREEN_W as usize,
                    &lut_r,
                    &lut_g,
                    &lut_b,
                );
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
        let bg_c = fade.bg_coeff();
        let obj_c = fade.obj_coeff();
        if bg_c == 0 && obj_c == 0 {
            return;
        }
        if bg_c == obj_c {
            crate::game::apply_black_fade(fb, bg_c as i32);
            return;
        }
        let y_end = if self.oak_box { 115usize } else { 128usize };
        crate::game::apply_black_fade_rows(fb, 0, 96, bg_c as i32);
        crate::game::apply_black_fade_rows(fb, y_end, SCREEN_H as usize, bg_c as i32);

        let bg_lut: [u8; 32] = std::array::from_fn(|v5| crate::fade::blend5((v5 as u8) << 3, 0, bg_c));
        let obj_lut: [u8; 32] = std::array::from_fn(|v5| crate::fade::blend5((v5 as u8) << 3, 0, obj_c));
        let offset = self.intro_portrait_offset();
        let n = Self::page_texts_len();
        let portrait = if (n + 1..=n + 3).contains(&self.page) {
            firered_data::intro_gen::RIVAL_PIC
        } else if self.player_female {
            firered_data::intro_gen::LEAF_PIC
        } else {
            firered_data::intro_gen::RED_PIC
        };
        let platform = firered_data::intro_gen::PLATFORM;
        let fb_w = fb.width as usize;
        for y in 96..y_end {
            let yi = y as i32;
            let row_off = y * fb_w;
            for x in 0..SCREEN_W {
                let mut obj = false;
                if (72 + offset..168 + offset).contains(&x) {
                    let px = (x - 72 - offset) as usize;
                    let py = y - 96;
                    let i = (px / 32 * 1024 + py * 32 + px % 32) * 4;
                    obj = platform[i + 3] != 0;
                    if obj {
                        let (sx, sy) = (x - 88 - offset, yi - 16);
                        if (0..64).contains(&sx)
                            && (0..96).contains(&sy)
                            && portrait[(sy as usize * 64 + sx as usize) * 4 + 3] != 0
                        {
                            obj = false;
                        }
                    }
                }
                let lut = if obj { &obj_lut } else { &bg_lut };
                let di = (row_off + x as usize) * 4;
                fb.data[di] = lut[(fb.data[di] >> 3) as usize];
                fb.data[di + 1] = lut[(fb.data[di + 1] >> 3) as usize];
                fb.data[di + 2] = lut[(fb.data[di + 2] >> 3) as usize];
            }
        }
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
                if mix > 0 && mix < 16 {
                    crate::game::apply_black_fade_rows(fb, 112, SCREEN_H as usize, mix as i32);
                }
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
        let bg_desc = match self.page {
            0 => &firered_data::packed_rgba::INTRO_CONTROLS_GUIDE_1_RGBA,
            1 => &firered_data::packed_rgba::INTRO_CONTROLS_GUIDE_2_RGBA,
            _ => &firered_data::packed_rgba::INTRO_CONTROLS_GUIDE_3_RGBA,
        };
        let flip_bg = self.guide_flip_fade().map_or(0, |(bg, _)| bg);
        let white = Rgba::rgb(255, 255, 255);
        let grey = text_window_ink();
        let can_preblend = flip_bg > 0
            && fb.width == SCREEN_W as u32
            && fb.height == SCREEN_H as u32
            && (fb.data.as_ptr() as usize & 3) == 0
            && fb.data.len() >= SCREEN_W as usize * SCREEN_H as usize * 4;
        let (win_white, win_grey) = if can_preblend {
            let lut_r: [u8; 32] = std::array::from_fn(|v5| {
                crate::fade::blend5((v5 as u8) << 3, GuideFlip::BLEND5[0], flip_bg)
            });
            let lut_g: [u8; 32] = std::array::from_fn(|v5| {
                crate::fade::blend5((v5 as u8) << 3, GuideFlip::BLEND5[1], flip_bg)
            });
            let lut_b: [u8; 32] = std::array::from_fn(|v5| {
                crate::fade::blend5((v5 as u8) << 3, GuideFlip::BLEND5[2], flip_bg)
            });
            let _ = bg_desc.blit_opaque_rows_to_fb(&mut fb.data, 0, 24);
            let _ = bg_desc.blit_opaque_rows_with_map(&mut fb.data, 24, 152, |r, g, b| {
                u32::from_le_bytes([
                    lut_r[(r >> 3) as usize],
                    lut_g[(g >> 3) as usize],
                    lut_b[(b >> 3) as usize],
                    255,
                ])
            });
            let _ = bg_desc.blit_opaque_rows_to_fb(&mut fb.data, 152, 160);
            (
                Rgba::rgb(
                    lut_r[(white.r >> 3) as usize],
                    lut_g[(white.g >> 3) as usize],
                    lut_b[(white.b >> 3) as usize],
                ),
                Rgba::rgb(
                    lut_r[(grey.r >> 3) as usize],
                    lut_g[(grey.g >> 3) as usize],
                    lut_b[(grey.b >> 3) as usize],
                ),
            )
        } else {
            blit_intro_packed_screen(fb, bg_desc);
            (white, grey)
        };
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
        let texts = guide_texts(self.page);
        for ((x, y, w, h, pen_x, pen_y), text) in guide_windows(self.page).iter().zip(texts) {
            let _ = (w, h);
            let mut pen = (*x * 8 + pen_x, *y * 8 + pen_y);
            if !text.contains('{') && !text.contains("\\p") {
                for seg in text.split("\\n") {
                    for line in seg.split('\n') {
                        crate::battle::draw_text_shadow_ls(
                            fb, pen.0, pen.1, line, win_white, win_grey, 0,
                        );
                        pen.1 += 15;
                    }
                }
            } else {
                for line in GameText::new(text).pages().iter().flatten() {
                    crate::battle::draw_text_shadow_ls(fb, pen.0, pen.1, line, win_white, win_grey, 0);
                    pen.1 += 15; // maxLetterHeight 14 + lineSpacing 1
                }
            }
        }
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
        blit_intro_packed_screen(fb, &firered_data::packed_rgba::INTRO_PIKA_BG_RGBA);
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
        let eva = self.flip.map(|f| f.eva()).unwrap_or(16);
        let mut max_text_y = win_y;
        if eva > 0 {
            let mut remaining = revealed;
            let mut pen = (win_x + 3, win_y + 5);
            for line in lines.iter() {
                let take = remaining.min(line.chars().count());
                if take > 0 {
                    let end = line
                        .char_indices()
                        .nth(take)
                        .map_or(line.len(), |(idx, _)| idx);
                    crate::battle::draw_text_shadow_ls(fb, pen.0, pen.1, &line[..end], ink, shadow, 0);
                    max_text_y = (pen.1 + 15).min(win_y + 120);
                }
                remaining -= take;
                pen = (win_x + 3, pen.1 + LINE_PX);
            }
        }
        if eva > 0 && eva < 16 && max_text_y > win_y {
            let art = &firered_data::packed_rgba::INTRO_PIKA_BG_RGBA;
            let ink_w = u32::from_le_bytes([ink.r, ink.g, ink.b, 255]);
            let shadow_w = u32::from_le_bytes([shadow.r, shadow.g, shadow.b, 255]);
            let fb_w = fb.width as usize;
            let inv_eva = 16 - eva;
            let aligned = (fb.data.as_ptr() as usize & 3) == 0
                && fb.data.len() >= (win_y as usize + 120) * fb_w * 4;
            if aligned {
                let base_ptr = fb.data.as_mut_ptr() as *mut u32;
                for y in win_y as usize..max_text_y as usize {
                    let row_off = y * fb_w;
                    let row_ptr = unsafe { base_ptr.add(row_off) };
                    for x in win_x as usize..(win_x + 224) as usize {
                        let pw = unsafe { *row_ptr.add(x) };
                        if pw != ink_w && pw != shadow_w {
                            continue;
                        }
                        let aw = art.pixel_rgba_u32(row_off + x) | 0xFF00_0000;
                        if pw == aw {
                            continue;
                        }
                        let r = (((pw & 0xFF) * eva + (aw & 0xFF) * inv_eva) >> 4) as u8;
                        let g = ((((pw >> 8) & 0xFF) * eva + ((aw >> 8) & 0xFF) * inv_eva) >> 4) as u8;
                        let b = ((((pw >> 16) & 0xFF) * eva + ((aw >> 16) & 0xFF) * inv_eva) >> 4) as u8;
                        unsafe {
                            *row_ptr.add(x) = u32::from_le_bytes([r, g, b, 255]);
                        }
                    }
                }
            } else {
                let ink_rgb = (ink.r, ink.g, ink.b);
                let shadow_rgb = (shadow.r, shadow.g, shadow.b);
                for y in win_y as usize..max_text_y as usize {
                    let row_off = y * fb_w;
                    for x in win_x as usize..(win_x + 224) as usize {
                        let di = (row_off + x) * 4;
                        let prgb = (fb.data[di], fb.data[di + 1], fb.data[di + 2]);
                        if prgb != ink_rgb && prgb != shadow_rgb {
                            continue;
                        }
                        let [ar, ag, ab, _] = art.rgba_at(row_off + x);
                        if prgb == (ar, ag, ab) {
                            continue;
                        }
                        fb.data[di] = ((prgb.0 as u32 * eva + ar as u32 * inv_eva) / 16) as u8;
                        fb.data[di + 1] = ((prgb.1 as u32 * eva + ag as u32 * inv_eva) / 16) as u8;
                        fb.data[di + 2] = ((prgb.2 as u32 * eva + ab as u32 * inv_eva) / 16) as u8;
                        fb.data[di + 3] = 255;
                    }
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
        let count = 16 * fb.width as usize;
        let fill_word = u32::from_le_bytes([0, 123, 198, 255]);
        let byte_end = (count * 4).min(fb.data.len());
        let (prefix, words, suffix) = unsafe { fb.data[..byte_end].align_to_mut::<u32>() };
        if prefix.is_empty() && suffix.is_empty() {
            words.fill(fill_word);
        } else {
            for px in fb.data[..byte_end].chunks_exact_mut(4) {
                px.copy_from_slice(&[0, 123, 198, 255]);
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
        let bg_mix = self
            .finale
            .as_ref()
            .map(|f| f.backdrop.bg_coeff())
            .unwrap_or(fade.0);
        blit_intro_packed_screen_faded(
            fb,
            &firered_data::packed_rgba::INTRO_OAK_BG_RGBA,
            bg_mix as i32,
            color,
        );
        // The platform is OBJ (three `gOamData_AffineOff_ObjBlend_32x32` pieces)
        // and sits *behind* the portrait: `CreatePikachuOrPlatformSprites` puts
        // the pieces at `i * 32 + 88`, y 112 = the *centre* of a 32x32 OAM (so
        // their top-left is (72 + 32i, 96)), and the OAM priority (2) is behind
        // BG2's (1) — measured: the portrait's feet cover it.
        let obj_mix = self
            .finale
            .as_ref()
            .map(|f| f.backdrop.obj_coeff())
            .unwrap_or(fade.1);
        if !(color == crate::fade::FadeColor::Black && bg_mix >= 16 && obj_mix >= 16) {
            self.draw_intro_platform(fb, obj_mix, color);
        }
        // The portrait cell is (88, 16) for all three. The gender question
        // shows *nobody*: `Task_OakSpeech_AskPlayerGender` calls
        // `ClearTrainerPic()` before printing it (src/oak_speech.c:1052). The
        // player's own portrait comes up only afterwards, on the naming page
        // (`Task_OakSpeech_LoadPlayerPic`, `LoadTrainerPic(RED / LEAF, 0)`).
        let portrait = if self.gender_page() {
            None
        } else if matches!(self.page, p if (Self::page_texts_len() + 1..=Self::page_texts_len() + 3).contains(&p)) {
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
        if self
            .finale
            .as_ref()
            .and_then(|f| f.window.as_ref())
            .is_some_and(|w| w.bg_coeff() >= 16)
        {
            let fb_w = fb.width as usize;
            let s = (112 * fb_w * 4).min(fb.data.len());
            let e = (SCREEN_H as usize * fb_w * 4).min(fb.data.len());
            if s < e {
                let (pre, words, post) = unsafe { fb.data[s..e].align_to_mut::<u32>() };
                if pre.is_empty() && post.is_empty() {
                    words.fill(0xFF00_0000);
                } else {
                    for px in fb.data[s..e].chunks_exact_mut(4) {
                        px.copy_from_slice(&[0, 0, 0, 255]);
                    }
                }
            }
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
        let fb_w = fb.width as usize;
        for y in 0..32usize {
            let row = (win_y as usize + y) * fb_w + win_x as usize;
            fb.data[row * 4..(row + 208) * 4].fill(255);
        }
        if self.gender_page() && self.gender_menu_open {
            self.draw_gender_window(fb);
        }
        let n = Self::page_texts_len();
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
        let n = Self::page_texts_len();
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
        #[derive(Clone, Copy)]
        enum Layer {
            Ball(usize),
            Particle(u32),
        }
        let mut layers = [(0i32, 0u32, Layer::Particle(0)); 18];
        let mut len = 0usize;
        if let Some(frame) = n.ball_frame().or_else(|| n.recall_ball_frame()) {
            // 球是 16x16 的 **affine-double**（`sBallOamData` 的
            // `affineMode = ST_OAM_AFFINE_DOUBLE`）——显示框是 32x32，所以
            // `centerToCornerVec` 是 ±16（`CalcCenterToCornerVec` 把 double 的
            // 那对翻倍，src/sprite.c:683-696），`oam.y = 66 - 16`。建序最靠前。
            layers[len] = (Nidoran::BALL_Y - 16, 0, Layer::Ball(frame));
            len += 1;
        }
        let mut p_buf = [(0i32, 0u32); 16];
        let p_len = crate::ball_anim::ball_open_particle_layers(
            Nidoran::BALL_X,
            Nidoran::BALL_Y - 5,
            n.frame,
            n.particles_release(),
            &mut p_buf,
        );
        for &(y, i) in &p_buf[..p_len] {
            if len < layers.len() {
                layers[len] = (y, i + 1, Layer::Particle(i));
                len += 1;
            }
        }
        layers[..len].sort_unstable_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)));
        for &(_, _, layer) in &layers[..len] {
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
