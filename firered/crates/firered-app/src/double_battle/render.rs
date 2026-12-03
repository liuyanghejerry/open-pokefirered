//! Render for double battles.

use super::*;

/// UpdateHpTextInHealthboxInDoubles copies the bold lower glyph tiles to
/// bar tiles 1..3 (current), 4 (slash) and 5..7 (maximum); tile 0 is clear.
pub(super) fn draw_double_hp_numbers(fb:&mut FrameBuffer,x:i32,y:i32,hp:u16,max:u16) {
    draw_double_hp_numbers_faded(fb,x,y,hp,max,|c|c);
}
fn draw_double_hp_numbers_faded(fb:&mut FrameBuffer,x:i32,y:i32,hp:u16,max:u16,mix:impl Fn(Rgba)->Rgba) {
    let mask=include_bytes!("../../../../assets/font/battle_bold_hp.bin");
    let ink=firered_data::battle_bg::healthbox_color(1);let shadow=firered_data::battle_bg::healthbox_color(3);
    for (slot,ch) in format!("{hp:>3}/{max:>3}").chars().enumerate() {
        let glyph=if ch==' ' {0}else if ch=='/' {11}else {ch.to_digit(10).unwrap_or(0) as usize+1};
        for py in 0..8 {for px in 0..8 {
            let index=mask[glyph*64+py*8+px];if index==0 {continue;}
            let color=if index==1 {ink}else {shadow};let dx=x+8+slot as i32*8+px as i32;let dy=y+py as i32;
            if (0..240).contains(&dx) && (0..160).contains(&dy) {fb.set_pixel(dx as u32,dy as u32,mix(Rgba::new(color[0],color[1],color[2],255)));}
        }}
    }
}

/// Blit an RGBA sprite's opaque pixels at (ox, oy). `size` is the source's
/// row width in pixels (the mon art is square; the healthboxes are 128 wide).
pub(super) fn blit_mon(fb: &mut FrameBuffer, art: &[u8], size: i32, ox: i32, oy: i32) {
    blit_sprite(fb, art, size, art.len() as i32 / 4 / size, ox, oy)
}

/// A send-out blit with the emergence applied (`SpriteCB_ReleaseMonFromBall`'s
/// `BATTLER_AFFINE_EMERGE`, the same curve a single battle's send-out uses):
/// `scale` grows the mon about its centre and `rise` sits it that many pixels
/// low, both from `crate::battle::sendout_emergence`. The art is resampled
/// nearest-neighbour like the single battle's, and `blend` mixes the pink
/// silhouette in when the mon has not got its colours back yet.
pub(super) fn blit_mon_emerging(
    fb: &mut FrameBuffer,
    art: &[u8],
    size: i32,
    scale: f32,
    rise: i32,
    ox: i32,
    oy: i32,
    blend: Option<u32>,
    mix: impl Fn(Rgba) -> Rgba,
) {
    let scaled = ((size as f32 * scale) as i32).max(1);
    let x0 = ox + (size - scaled) / 2;
    let y0 = oy + (size - scaled) / 2 + rise;
    for y in 0..scaled {
        let sy = (y as f32 / scale) as usize;
        for x in 0..scaled {
            let sx = (x as f32 / scale) as usize;
            let i = (sy * size as usize + sx) * 4;
            let px = &art[i..i + 4];
            if px[3] == 0 {
                continue;
            }
            let (dx, dy) = (x0 + x, y0 + y);
            if !(0..SCREEN_W).contains(&dx) || !(0..SCREEN_H).contains(&dy) {
                continue;
            }
            let c = match blend {
                Some(a) => crate::battle::mix_silhouette(px, a),
                None => Rgba::new(px[0], px[1], px[2], 255),
            };
            fb.set_pixel(dx as u32, dy as u32, mix(c));
        }
    }
}

/// The same blit with the send-out's silhouette mix: `blend` 16 is the art's
/// own colours, below that it is mixed toward the pink a mon materialises
/// out of (the single battle's `mix_silhouette`).
pub(super) fn blit_mon_blend(fb: &mut FrameBuffer, art: &[u8], size: i32, ox: i32, oy: i32, blend: u32) {
    for y in 0..size {
        for x in 0..size {
            let i = ((y * size + x) as usize) * 4;
            let px = &art[i..i + 4];
            if px[3] == 0 {
                continue;
            }
            let (dx, dy) = (ox + x, oy + y);
            if !(0..SCREEN_W).contains(&dx) || !(0..SCREEN_H).contains(&dy) {
                continue;
            }
            fb.set_pixel(
                dx as u32,
                dy as u32,
                crate::battle::mix_silhouette(px, blend),
            );
        }
    }
}

/// The send-out frame one mon (left = 0, right = 1) of a side is on.
pub(super) fn mon_shift(right: bool) -> u32 {
    if right {
        RELEASE2_DELAY
    } else {
        0
    }
}

/// The status the healthbox's badge shows. The ROM reads the party mon's own
/// record (`UpdateStatusIconInHealthbox`'s
/// `GetMonData(&gPlayerParty[…], MON_DATA_STATUS)`, battle_interface.c:1607):
/// here that is the engine's live condition, and — for a mon that walked into
/// the battle already poisoned or burned — the party copy it came in with.
pub(super) fn box_status(b: &DoubleBattler) -> Option<StatusCondition> {
    if matches!(b.status, StatusCondition::None) {
        b.mon.status.clone()
    } else {
        Some(b.status.clone())
    }
}

pub(super) fn blit_sprite(fb: &mut FrameBuffer, art: &[u8], w: i32, h: i32, ox: i32, oy: i32) {
    for y in 0..h {
        for x in 0..w {
            let i = ((y * w + x) as usize) * 4;
            let px = &art[i..i + 4];
            if px[3] == 0 {
                continue;
            }
            let (dx, dy) = (ox + x, oy + y);
            if (0..SCREEN_W).contains(&dx) && (0..SCREEN_H).contains(&dy) {
                fb.set_pixel(dx as u32, dy as u32, Rgba::new(px[0], px[1], px[2], 255));
            }
        }
    }
}

impl DoubleBattle {

    pub(super) fn shown_substitute(&self,side:Side,slot:usize,anim:Option<&crate::move_anim::MoveAnim<'static>>)->bool {
        let id=battler_index(side,slot);
        if let Some(picture)=anim.and_then(|a|a.drawn_substitute_picture(id)) {return picture;}
        self.battler(side,slot).sub_hp>0 && !self.live_strike.as_ref().and_then(|p|p.faint_visual.as_ref()).is_some_and(|v|v.battler==id && v.converted)
    }
    pub(super) fn substitute_art(player:bool)->&'static [u8] {
        if player {include_bytes!("../../../../assets/battle_substitute/back.rgba")} else {include_bytes!("../../../../assets/battle_substitute/front.rgba")}
    }
    pub(super) fn substitute_origin(side:Side,slot:usize)->(i32,i32) {
        let (x,y)=[(32,80),(200,40),(90,88),(152,32)][battler_index(side,slot)];
        (x-32,y+if side==Side::Player {17} else {16}-32)
    }

    pub(super) fn faint_art<'a>(&self,id:usize,art:&'a [u8])->(std::borrow::Cow<'a,[u8]>,i32) {
        let Some(visual)=self.live_strike.as_ref().and_then(|p|p.faint_visual.as_ref()).filter(|v|v.battler==id) else {return (std::borrow::Cow::Borrowed(art),0);};
        if visual.player || visual.offset==0 {return (std::borrow::Cow::Borrowed(art),visual.offset);}
        let mut cropped=art.to_vec();let keep=(visual.rows.max(0)*8).min(64) as usize;
        for px in cropped[keep*64*4..].chunks_exact_mut(4) {px[3]=0;}
        (std::borrow::Cow::Owned(cropped),visual.offset)
    }

    pub(super) fn shown_box_status(&self,side:Side,slot:usize)->Option<StatusCondition> {
        self.live_strike.as_ref().and_then(|page|page.icon_holds[battler_index(side,slot)])
            .unwrap_or_else(||box_status(self.battler(side,slot)))
    }


    /// A healthbox's entry offset (StartHealthboxSlideIn): the player's boxes
    /// start 115 px to the right and the foe's 115 px to the left, closing at
    /// 5 px a frame; the player's RIGHT box waits 20 frames
    /// (SpriteCB_HealthboxSlideInDelayed). Slots follow
    /// HEALTHBOX_CENTERS_DOUBLES' order: player left, opponent left, player
    /// right, opponent right.
    pub fn box_slide_dx(&self, slot: usize, is_opponent: bool) -> i32 {
        if self.opening.complete {return 0;}
        let delay = if slot == 2 { 20 } else { 0 };
        let t = self.box_entry_t.saturating_sub(delay);
        if let Some(dx)=crate::studio_ui::hud_slide(crate::studio_ui::HUD_DOUBLES[slot],Some(t),is_opponent){return dx;}
        let remaining = (115 - 5 * t.min(23) as i32).max(0);
        if is_opponent {
            -remaining
        } else {
            remaining
        }
    }

    /// The player slot whose action is being chosen — the ROM's
    /// `gActiveBattler` while `HandleInputChooseAction` runs, i.e. whose box
    /// and mon ride the bounce. `None` while no menu is up.
    pub(super) fn bouncing_slot(&self) -> Option<usize> {
        match self.phase {
            DPhase::Choose { slot } if self.bounce_t.is_some() => Some(slot),
            _ => None,
        }
    }

    /// The bouncing sprite's own offset (DoBounceEffect: delta 7, amplitude 1;
    /// the box starts at sin index 128, the mon at 192, so they are half a
    /// cycle apart). Both ride `y2 = Sin(index, 1) + 1`, and the double
    /// battle's sheets are calibrated at the `y2 = 1` phase — the same
    /// convention the single battle's art uses (docs/regression-m403), and the
    /// one that reproduces the ROM frame: `y2 - 1`, i.e. the bare sine, 0 at
    /// rest and ±1 around it. With no menu up the sprite never draws through
    /// here at all (the boxes sit at `y2 = 0`, their own idle art).
    pub(super) fn bounce_off(&self, is_mon: bool) -> i32 {
        match self.bounce_t {
            None => 0,
            Some(t) => crate::battle::sin_scaled(crate::battle::bounce_index(t, is_mon) as u8, 1),
        }
    }

    /// What the message box carries this frame:
    /// - choosing: the ROM's action prompt `gText_WhatWillPkmnDo`
    ///   ("What will\n{name} do?", battle_message.c:1278, printed on
    ///   B_WIN_ACTION_PROMPT for the active battler) — until then the
    ///   send-out's own line still sits in the box (this engine's intro runs
    ///   unpaged, pending a paged double send-out);
    /// - resolving: the current page of the turn's messages (page() pops the
    ///   front one);
    /// - done: the battle's last line, as the ROM leaves it up.
    pub fn box_text(&self) -> Option<String> {
        if let Some(text)=self.native_opening_text() {return Some(text);}
        if let Some(text)=self.moveend_item_caption() {return Some(text);}
        if let Some(page)=&self.move_selection_page {return Some(page.text.clone());}
        if self.live_strike.as_ref().is_some_and(|p|p.position==0 && (p.held_item.is_some() || p.weather_effect.is_some() || p.phase==DoubleStrikePhase::MoveEndReturn)) {return self.messages.first().cloned();}
        match self.phase {
            DPhase::Intro => self.messages.get(self.intro_page).cloned(),
            DPhase::Entry => self.initial_entry_page.as_ref().map(|p|p.text.clone()).or_else(||self.intro_last.clone()),
            DPhase::Choose { .. } if !self.entry_done() => self.intro_last.clone(),
            DPhase::Choose { .. } if self.menu_msg.is_some() => self.menu_msg.clone(),
            DPhase::Choose { slot } if self.entry_done() => {
                Some(format!("What will\n{} do?", self.player[slot].mon.display_name()))
            }
            DPhase::Resolve => self.messages.first().cloned(),
            _ => self.messages.last().cloned(),
        }
    }

    /// The double battle's field: the same terrain art as a single battle and
    /// the four battlers at `sBattlerCoords[IS_DOUBLE_BATTLE]` — player left
    /// (32,80), opponent left (200,40), player right (90,88), opponent right
    /// (152,32), each a 64x64 canvas centred there (battle_anim_mons.c).
    pub(super) fn draw_component_field(&self, fb: &mut FrameBuffer) {
        let (player, enemy) = self.presentation_battlers();
        let script_fade = self.active_animation.as_ref().and_then(|a| a.anim.script_fade());
        let field_mix = |c| script_fade.map_or(c, |f|
            crate::fade::blend_rgb_target(c, f.target5(), f.field_coeff()));
        let plates_mix = |c| script_fade.map_or(c, |f|
            crate::fade::blend_rgb_target(c, f.target5(), f.plates_coeff()));
        let mon_mix = |c, position| script_fade.map_or(c, |f|
            crate::fade::blend_rgb_target(c, f.target5(), f.battler_coeff(position)));
        let terrain = firered_data::BattleTerrain::from_id(self.terrain);
        if let Some(img) = terrain.image() {
            // The asset's margins (M881 sideways, M1034 vertically): the view
            // starts `margin` pixels in and `vmargin` rows down, the same way
            // `battle.rs`'s `blit_bg` reads them.
            let margin = img.margin();
            let vmargin = img.vmargin();
            let (dx,dy) = self.active_animation.as_ref()
                .map(|a| (a.anim.terrain_x(),a.anim.terrain_y())).unwrap_or((0,0));
            for y in 0..img.height.min(SCREEN_H as usize) {
                for x in 0..SCREEN_W as usize {
                    // Sample the asset's real border pixels, matching singles;
                    // clamp extreme offsets instead of wrapping to the other edge.
                    let row = (vmargin as i32 + y as i32 + dy).clamp(0,img.height as i32-1) as usize;
                    let column = (margin as i32 + x as i32 + dx).clamp(0,img.width as i32-1) as usize;
                    let i = (row * img.width + column) * 4;
                    if img.pixels[i + 3] == 0 {
                        continue;
                    }
                    fb.set_pixel(
                        x as u32,
                        y as u32,
                        field_mix(Rgba::new(img.pixels[i], img.pixels[i + 1], img.pixels[i + 2], 255)),
                    );
                }
            }
        }
        // The burst: ten frames of white wash per mon (the player's from t=81,
        // the foe's from t=33 of its own side's clock, either right-hand mon
        // 25 frames later). Like the single battle's it is a *background*
        // fade — the sprites keep their own colours through it — so it lands
        // here, under the battlers (docs/regression-m449/450).
        let burst = [0usize, 1].iter().any(|&side| {
            let Some(t) = self.sendout[side] else {
                return false;
            };
            let path = SendOutPath::for_side(side);
            [false, true].iter().any(|&right| {
                let flash = path.flash() + mon_shift(right);
                (flash..flash + crate::battle::SEND_OUT_FLASH_LEN).contains(&t)
            })
        });
        if burst {
            let key = terrain
                .image()
                .map(|img| (img.view_pixel(0, 0)[0], img.view_pixel(0, 0)[1], img.view_pixel(0, 0)[2]));
            for y in 0..112u32 {
                for x in 0..SCREEN_W as u32 {
                    let is_frame = key.is_some_and(|(r, g, b)| {
                        fb.get_pixel(x, y).is_some_and(|c| c.r == r && c.g == g && c.b == b)
                    });
                    if !is_frame {
                        fb.set_pixel(x, y, Rgba::new(255, 255, 255, 255));
                    }
                }
            }
        }
        if let Some(active) = &self.active_animation {
            let (background,fade) = active.anim.bg_state();
            if let Some(bg) = background.filter(|id| *id != 0).and_then(firered_data::battle_bg::move_anim_bg) {
                for y in 0..bg.height.min(112) { for x in 0..bg.width.min(240) {
                    let i = (y*bg.width+x)*4;
                    if bg.pixels[i+3] != 0 { fb.set_pixel(x as u32,y as u32,
                        plates_mix(Rgba::new(bg.pixels[i],bg.pixels[i+1],bg.pixels[i+2],255))); }
                }}
            }
            if fade > 0 { for y in 0..112 { for x in 0..240 {
                if let Some(c) = fb.get_pixel(x,y) {
                    let darken = |v:u8| (u32::from(v)*(16-fade)/16) as u8;
                    fb.set_pixel(x,y,Rgba::new(darken(c.r),darken(c.g),darken(c.b),255));
                }
            }}}
        }
        let icons = self.studio_icons.as_deref().unwrap_or_else(||firered_data::icons::IconDb::shared());
        // Foes' fronts behind the player backs, with animation bands between them.
        // The send-out: each side's two balls fly together and their mons
        // stay inside until the burst (`sendout_blend`).
        self.draw_move_particles(fb,crate::move_anim::AnimBand::BehindBoth);
        let mut foe_origins = [(0, 0); 2];
        for (i, b) in enemy.iter().enumerate() {
            // The target cursor blinks the chosen battler off (the ROM hides
            // the sprite every other 8 frames while a target is picked).
            if self.target_blink_off(Side::Enemy, i) || self.active_animation.as_ref().is_some_and(|a| a.anim.battler_hidden(i*2+1)) {
                continue;
            }
            let right = i == 1;
            let (ox, oy) = self.picture_origin(Side::Enemy,i,b);
            let (dx,dy) = self.active_animation.as_ref().map(|a| a.anim.drawn_battler_offset(i*2+1)).unwrap_or((0,0));
            let (ox,oy) = (ox+dx,oy+dy);
            foe_origins[i] = (ox, oy);
            let Some(blend) = self.sendout_blend(1, right) else { continue };
            if let Some(art) = b.front_picture(icons,self.castform_picture_form(i*2+1,b)) {
                let shiny = (b.mon.shiny && b.mon.species!="CASTFORM" && b.transform_picture.is_none()).then(|| firered_data::battle_bg::tint_shiny(&b.mon.species, &art)).flatten();
                let art = shiny.as_deref().unwrap_or(&art);
                let release = SendOutPath::Static.release() + mon_shift(right);
                let (scale, rise) = self
                    .sendout[1]
                    .and_then(|t| crate::battle::sendout_emergence(t, release))
                    .unwrap_or((1.0, 0));
                if let Some(rotation) = self.active_animation.as_ref().and_then(|a| a.anim.drawn_battler_rotation(i*2+1)) {
                    crate::battle::blit_affine_mon(fb,ox+32,oy+32,256,Some(rotation),&art,
                        |r,g,b| mon_mix(Rgba::new(r,g,b,255),i*2+1));
                } else {
                    blit_mon_emerging(fb, &art, 64, scale, rise, ox, oy, Some(blend).filter(|b| *b < 16),
                        |c| mon_mix(c,i*2+1));
                }
            }
        }
        self.draw_sendout_balls(fb, 1, foe_origins);
        self.draw_move_particles(fb,crate::move_anim::AnimBand::Between);
        let mut player_origins = [(0, 0); 2];
        for (i, b) in player.iter().enumerate() {
            let right = i == 1;
            let (ox, oy) =
                self.picture_origin(Side::Player,i,b);
            let (dx,dy) = self.active_animation.as_ref().map(|a| a.anim.drawn_battler_offset(i*2)).unwrap_or((0,0));
            let (ox,oy) = (ox+dx,oy+dy);
            player_origins[i] = (ox, oy);
            // The commanded battler's own sprite rides the same bounce as its
            // box (`DoBounceEffect(gActiveBattler, BOUNCE_MON, …)`), half a
            // cycle behind it — index 192 against the box's 128. With nothing
            // bouncing the ROM pins `y2 = 0`, one pixel above the art's
            // calibrated (y2 = 1) place: the partner's sprite, which no menu
            // ever bounces, carries that lift permanently — the same rule the
            // single battle's `bounce_off` implements.
            let oy = oy
                + if self.bouncing_slot() == Some(i) {
                    self.bounce_off(true)
                } else {
                    -1
                };
            // The picker hides the chosen battler every other 8 frames, and
            // its own side's back is on screen too.
            if self.target_blink_off(Side::Player, i) || self.active_animation.as_ref().is_some_and(|a| a.anim.battler_hidden(i*2)) {
                continue;
            }
            let art = b.back_picture(icons,self.castform_picture_form(i*2,b));
            let Some(blend) = self.sendout_blend(0, right) else { continue };
            if let Some(art) = art {
                let shiny = (b.mon.shiny && b.mon.species!="CASTFORM" && b.transform_picture.is_none()).then(|| firered_data::battle_bg::tint_shiny(&b.mon.species, &art)).flatten();
                let art = shiny.as_deref().unwrap_or(art);
                let release = SendOutPath::Throw.release() + mon_shift(right);
                let (scale, rise) = self
                    .sendout[0]
                    .and_then(|t| crate::battle::sendout_emergence(t, release))
                    .unwrap_or((1.0, 0));
                if let Some(rotation) = self.active_animation.as_ref().and_then(|a| a.anim.drawn_battler_rotation(i*2)) {
                    crate::battle::blit_affine_mon(fb,ox+32,oy+32,256,Some(rotation),&art,
                        |r,g,b| mon_mix(Rgba::new(r,g,b,255),i*2));
                } else {
                    blit_mon_emerging(fb, &art, 64, scale, rise, ox, oy, Some(blend).filter(|b| *b < 16),
                        |c| mon_mix(c,i*2));
                }
            } else if let Some(icon) = icons.icon_for(&b.mon.species, b.mon.personality) {
                blit_mon(fb, icon, 32, ox + 8, oy);
            }
        }
        self.draw_sendout_balls(fb, 0, player_origins);
        self.draw_move_particles(fb,crate::move_anim::AnimBand::InFront);
        // Both sides' party trays sit under the battlers and behind the boxes
        // (OAM priority: balls 9 / bar 10 against the boxes' 1), each six
        // balls sliding on from ±120 px — `CreatePartyStatusSummarySprites`
        // gives a double battle the same geometry as a single one.
        if let Some(tray) = &self.party_tray {
            // No background snapshot here (see `Battle::draw`'s `tray_under`):
            // the doubles' own frames are the only ones that would tell whether
            // one of these balls crosses a mon during the hide, and no scene
            // covers them yet — so this keeps the old mix target.
            crate::battle::draw_party_tray(fb, tray, false, None);
            crate::battle::draw_party_tray(fb, tray, true, None);
        }
        // The four healthboxes: both sides use the doubles sheet (two 64x32
        // sprites side by side, i.e. 128x32 at the box's corner).
        // InitBattlerHealthboxCoords' doubles centres, less the 64x32 corner
        // vector (32, 16).
        let centers = firered_data::battle_bg::HEALTHBOX_CENTERS_DOUBLES;
        // Slots: player left, opponent left, player right, opponent right.
        // The box's text wears the *healthbox* palette, not the menu's:
        // AddTextPrinterAndCreateWindowOnHealthbox passes color[] = {2, 1, 3}
        // against healthbox.pal, i.e. the same dark ink and tan shadow a
        // single battle's box uses (battle.rs draws its healthboxes with
        // these too — the doubles sheet's palette has no other ink).
        let hb_ink = firered_data::battle_bg::healthbox_color(
            firered_data::battle_bg::HEALTHBOX_INK,
        );
        let hb_shadow = firered_data::battle_bg::healthbox_color(
            firered_data::battle_bg::HEALTHBOX_INK_SHADOW,
        );
        let mix=|c|crate::studio_ui::hud_color(c,None);
        let ink = mix(Rgba::new(hb_ink[0], hb_ink[1], hb_ink[2], 255));
        let shadow = mix(Rgba::new(hb_shadow[0], hb_shadow[1], hb_shadow[2], 255));
        for (slot, (art, center, is_foe, mon, status)) in [
            (
                firered_data::battle_bg::healthbox_doubles_player(),
                centers[0],
                false,
                &player[0].mon,
                box_status(&player[0]),
            ),
            (
                firered_data::battle_bg::healthbox_doubles_opponent(),
                centers[1],
                true,
                &enemy[0].mon,
                box_status(&enemy[0]),
            ),
            (
                firered_data::battle_bg::healthbox_doubles_player(),
                centers[2],
                false,
                &player[1].mon,
                box_status(&player[1]),
            ),
            (
                firered_data::battle_bg::healthbox_doubles_opponent(),
                centers[3],
                true,
                &enemy[1].mon,
                box_status(&enemy[1]),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let (ox0, oy) = firered_data::battle_bg::healthbox_origin(center);
            let (dx,dy)=crate::studio_ui::hud_offset(crate::studio_ui::HUD_DOUBLES[slot]);
            let ox = ox0 + self.box_slide_dx(slot, is_foe)+dx;
            // The action menu's bounce carries the commanded battler's box —
            // and everything pasted into it, text and bar included — by 0..2 px
            // (`DoBounceEffect` rides the healthbox sprite's own y2). The
            // target picker does the same to the battler it has settled on,
            // whichever side that is (:326-338).
            // The array walks player left, opponent left, player right,
            // opponent right: halves are the slots, parity is the side.
            let box_side = if is_foe { Side::Enemy } else { Side::Player };
            let box_slot = slot / 2;
            let oy = oy+dy
                + if !is_foe && self.bouncing_slot() == Some(slot / 2) {
                    self.bounce_off(false)
                } else if self.picking_target && self.target_pick() == (box_side, box_slot) {
                    self.target_bounce_off()
                } else {
                    0
                };
            crate::battle::blit_rgba_faded(
                fb,
                art,
                firered_data::battle_bg::HEALTHBOX_W as i32,
                firered_data::battle_bg::HEALTHBOX_DOUBLES_H as i32,
                ox,
                oy,
                mix,
            );
            // The box's own content: the two sheets' slots differ by the 8 px
            // the player's side is inset with. `UpdateNickInHealthbox` pastes
            // the nickname at the main sprite's tile 2 for a player (art x 16)
            // and tile 1 for a foe (x 8, battle_interface.c:1536/1546);
            // `UpdateLvlInHealthbox` puts the 24-px level field on the *second*
            // tile of the box's right-hand OAM sprite for a player (0x420 >> 5
            // = 33 -> x 72 with the double battle's tile base) and on its first
            // for a foe (0x400 >> 5 = 32 -> x 64, :773-785);
            // `UpdateStatusIconInHealthbox`'s 24x8 badge is at tile 0x12 = 18
            // (x 16, y 16) for a player and 0x11 = 17 (x 8, y 16) for a foe
            // (:1605-1617); and `SpriteCB_HealthBar` hangs the bar sprite off
            // box.x + 16 for a player — its 16-px "HP" run then starts at art
            // x 32 and the 48-px strip at 48 — against box.x + 8 for a foe
            // (label 24, strip 40, :641-654).
            let (nick_x, lv_field_x, stat_x, hp_label_x, bar_x) = if is_foe {
                (8, 64, 8, 24, 40)
            } else {
                (16, 72, 16, 32, 48)
            };
            let label: std::borrow::Cow<'_, str> = if is_foe {
                match firered_data::unown::display_suffix(&mon.species, mon.personality) {
                    Some(suffix) => std::borrow::Cow::Owned(format!("{}{suffix}", mon.display_name())),
                    None => std::borrow::Cow::Borrowed(mon.display_name()),
                }
            } else {
                std::borrow::Cow::Borrowed(mon.display_name())
            };
            crate::battle::draw_text_small(fb, ox + nick_x, oy + 3, &label, ink, shadow);
            if let Some(code) = crate::battle::gender_symbol(mon) {
                let w = firered_data::SmallFont::text_width(&label);
                crate::battle::draw_glyph_small(
                    fb,
                    ox + nick_x + w,
                    oy + 3,
                    code,
                    mix(crate::battle::gender_ink(code)),
                    shadow,
                );
            }
            let mut lv_buf = [0u8; 8];
            let lv_len = {
                let mut c = std::io::Cursor::new(&mut lv_buf[..]);
                let _ = std::io::Write::write_fmt(&mut c, format_args!("{}", mon.level));
                c.position() as usize
            };
            let lv = std::str::from_utf8(&lv_buf[..lv_len]).unwrap_or("");
            let lv_x = ox + lv_field_x + 5 * (3 - lv.len() as i32);
            crate::battle::draw_glyph_small(
                fb,
                lv_x,
                oy + 3,
                crate::battle::CHAR_LV_2,
                ink,
                shadow,
            );
            crate::battle::draw_text_small(fb, lv_x + 8, oy + 3, lv, ink, shadow);
            if let Some(status) = &status {
                crate::battle::draw_status_badge_faded(fb, ox + stat_x, oy + 16, status,mix);
            }
            crate::battle::draw_hp_bar(fb, ox + bar_x, oy + 16, 48, mon.hp, mon.max_hp, None, mix);
            crate::battle::draw_healthbar_label(fb, ox + hp_label_x, oy + 16,
                status.as_ref().is_some_and(crate::battle::healthbox_has_major_status), None, mix);
        }
    }

    pub(super) fn draw_field(&self, fb: &mut FrameBuffer) {
        self.draw_field_with_fade(fb, None);
    }

    pub(crate) fn draw_learning_fade(&self, fb: &mut FrameBuffer, fade: crate::fade::PaletteFade) {
        self.draw_field_with_fade(fb, Some(fade));
    }

    fn draw_field_with_fade(&self, fb: &mut FrameBuffer, fade: Option<crate::fade::PaletteFade>) {
        if fade.is_none() && self.draw_native_replacement(fb) {return;}
        if fade.is_none() && !self.live_action_callbacks && self.focus_page.is_none()
            && self.live_strike.is_none() && self.initial_entry_page.is_none() {
            self.draw_component_field(fb); return;
        }
        let (player, enemy) = self.presentation_battlers();
        let script_fade = self.active_animation.as_ref().and_then(|a| a.anim.script_fade());
        let bg_mix = |c| fade.map_or(c, |f| crate::fade::blend_rgb(c, f.color(), f.bg_coeff()));
        let obj_mix = |c| fade.map_or(c, |f| crate::fade::blend_rgb(c, f.color(), f.obj_coeff()));
        let field_mix = |c| bg_mix(script_fade.map_or(c, |f|
            crate::fade::blend_rgb_target(c, f.target5(), f.field_coeff())));
        let plates_mix = |c| bg_mix(script_fade.map_or(c, |f|
            crate::fade::blend_rgb_target(c, f.target5(), f.plates_coeff())));
        let mon_mix = |c, position| obj_mix(script_fade.map_or(c, |f|
            crate::fade::blend_rgb_target(c, f.target5(), f.battler_coeff(position))));
        let terrain = firered_data::BattleTerrain::from_id(self.terrain);
        if let Some(img) = terrain.image() {
            // The asset's margins (M881 sideways, M1034 vertically): the view
            // starts `margin` pixels in and `vmargin` rows down, the same way
            // `battle.rs`'s `blit_bg` reads them.
            let margin = img.margin();
            let vmargin = img.vmargin();
            let (dx,dy) = self.active_animation.as_ref()
                .map(|a| (a.anim.terrain_x(),a.anim.terrain_y())).unwrap_or((0,0));
            for y in 0..img.height.min(SCREEN_H as usize) {
                for x in 0..SCREEN_W as usize {
                    // Sample the asset's real border pixels, matching singles;
                    // clamp extreme offsets instead of wrapping to the other edge.
                    let row = (vmargin as i32 + y as i32 + dy).clamp(0,img.height as i32-1) as usize;
                    let column = (margin as i32 + x as i32 + dx).clamp(0,img.width as i32-1) as usize;
                    let i = (row * img.width + column) * 4;
                    if img.pixels[i + 3] == 0 {
                        continue;
                    }
                    fb.set_pixel(
                        x as u32,
                        y as u32,
                        field_mix(Rgba::new(img.pixels[i], img.pixels[i + 1], img.pixels[i + 2], 255)),
                    );
                }
            }
        }
        // The burst: ten frames of white wash per mon (the player's from t=81,
        // the foe's from t=33 of its own side's clock, either right-hand mon
        // 25 frames later). Like the single battle's it is a *background*
        // fade — the sprites keep their own colours through it — so it lands
        // here, under the battlers (docs/regression-m449/450).
        let burst = [0usize, 1].iter().any(|&side| {
            let Some(t) = self.sendout[side] else {
                return false;
            };
            let path = SendOutPath::for_side(side);
            [false, true].iter().any(|&right| {
                let flash = path.flash() + mon_shift(right);
                (flash..flash + crate::battle::SEND_OUT_FLASH_LEN).contains(&t)
            })
        });
        if burst {
            let key = terrain
                .image()
                .map(|img| (img.view_pixel(0, 0)[0], img.view_pixel(0, 0)[1], img.view_pixel(0, 0)[2]));
            for y in 0..112u32 {
                for x in 0..SCREEN_W as u32 {
                    let is_frame = key.is_some_and(|(r, g, b)| {
                        fb.get_pixel(x, y).is_some_and(|c| c.r == r && c.g == g && c.b == b)
                    });
                    if !is_frame {
                        fb.set_pixel(x, y, Rgba::new(255, 255, 255, 255));
                    }
                }
            }
        }
        if let Some((id,anim))=self.live_roar_animation().or_else(||self.live_baton_pass_animation()) {
            let (side,slot)=battler_at(id);self.draw_entry_battlers(fb,side,slot,anim);
        } else if let Some((id,anim))=self.live_entry_animation().or_else(||self.live_held_animation()).or_else(||self.live_weather_animation()).or_else(||self.live_transform_animation()) {
            let (side,slot)=battler_at(id);self.draw_entry_battlers(fb,side,slot,anim);
        } else if let Some((id,anim))=self.native_present_animation().or_else(||self.pursuit_animation()) {
            let (side,slot)=battler_at(id);self.draw_entry_battlers(fb,side,slot,anim);
        } else if let Some(page)=self.initial_entry_page.as_ref().filter(|p|matches!(p.phase,InitialEntryPagePhase::AnimationBefore|InitialEntryPagePhase::AnimationAfter)) {
            self.draw_entry_battlers(fb,page.side,page.slot,page.anim.as_ref().unwrap());
        } else if let Some(page)=self.live_strike.as_ref().filter(|p|p.position==0 && p.anim.is_some() && matches!(p.phase,DoubleStrikePhase::Animation|DoubleStrikePhase::AnimationController|DoubleStrikePhase::UtilityAnimation|DoubleStrikePhase::UtilityAnimationController|DoubleStrikePhase::BoostGraphical|DoubleStrikePhase::BoostGraphicalController)) {
            if let Some(anim)=&page.anim {
                let (action,_,_)=page.roles().unwrap();
                self.draw_entry_battlers(fb,action.side,action.slot,anim);
            }
        } else if let Some(page)=self.live_strike.as_ref().filter(|p|matches!(p.phase,DoubleStrikePhase::AttackSubstituteOut|DoubleStrikePhase::AttackSubstituteOutController|DoubleStrikePhase::AttackSubstituteBack|DoubleStrikePhase::AttackSubstituteBackController|DoubleStrikePhase::SubstituteFadeAnimation|DoubleStrikePhase::SubstituteFadeController)) {
            if let Some(anim)=&page.swap_anim {let (side,slot)=if page.utility_move.is_some() || page.stat_boost.is_some() || page.prepared.is_some() {let (action,_,_)=page.roles().unwrap();(action.side,action.slot)} else {let h=&page.committed.as_ref().unwrap().prepared;(h.foe_side,h.target_slot)};self.draw_entry_battlers(fb,side,slot,anim);}
        } else if let Some(page)=self.live_strike.as_ref().filter(|p|matches!(p.phase,DoubleStrikePhase::FaintSwap|DoubleStrikePhase::FaintSwapController)) {
            if let Some(anim)=&page.faint_anim {let (side,slot)=battler_at(page.faint_visual.as_ref().unwrap().battler);self.draw_entry_battlers(fb,side,slot,anim);}
        } else if let Some(page)=self.live_strike.as_ref().filter(|p|matches!(p.phase,DoubleStrikePhase::PostHpAnimation|DoubleStrikePhase::PostHpAnimationController)) {
            if let Some(anim)=&page.hp_anim {let (side,slot)=battler_at(page.hp_effect.as_ref().unwrap().actor);self.draw_entry_battlers(fb,side,slot,anim);}
        } else if let Some((id,anim))=self.live_status_anim() {
            let (side,slot)=battler_at(id);self.draw_entry_battlers(fb,side,slot,anim);
        } else if let Some((page, anim)) = self.focus_anim() {
            self.draw_entry_battlers(fb,page.side,page.slot,anim);
        } else {
            let icons = self.studio_icons.as_deref().unwrap_or_else(||firered_data::icons::IconDb::shared());
            // Player's two backs (bottom-left pair), then the foes' two fronts.
            // The send-out: each side's two balls fly together and their mons
            // stay inside until the burst (`sendout_blend`).
            let mut player_origins = [(0, 0); 2];
            for (i, b) in self.player.iter().enumerate() {
                let right = i == 1;
                let (ox, oy) =
                    self.picture_origin(Side::Player,i,b);
                player_origins[i] = (ox, oy);
                // The commanded battler's own sprite rides the same bounce as its
                // box (`DoBounceEffect(gActiveBattler, BOUNCE_MON, …)`), half a
                // cycle behind it — index 192 against the box's 128. With nothing
                // bouncing the ROM pins `y2 = 0`, one pixel above the art's
                // calibrated (y2 = 1) place: the partner's sprite, which no menu
                // ever bounces, carries that lift permanently — the same rule the
                // single battle's `bounce_off` implements.
                let oy = oy
                    + if self.bouncing_slot() == Some(i) {
                        self.bounce_off(true)
                    } else {
                        -1
                    };
                // The picker hides the chosen battler every other 8 frames, and
                // its own side's back is on screen too.
                if self.faint_hidden[i*2] || b.semi_move().is_some() || self.present_blink_off(Side::Player,i) || self.pursuit_blink_off(Side::Player,i) || self.target_blink_off(Side::Player, i) {
                    continue;
                }
                let substitute=self.shown_substitute(Side::Player,i,None);
                let (ox,oy)=if substitute {Self::substitute_origin(Side::Player,i)} else {(ox,oy)};
                let art = if substitute {Some(Self::substitute_art(true))} else {b.back_picture(icons,self.castform_picture_form(i*2,b))};
                let Some(blend) = self.sendout_blend(0, right) else { continue };
                if let Some(art) = art {
                    let shiny = if b.mon.shiny && b.mon.species!="CASTFORM" && b.transform_picture.is_none() && !substitute { firered_data::battle_bg::tint_shiny(&b.mon.species, &art) } else { None };
                    let art = shiny.as_deref().unwrap_or(&art);
                    let (faint_art,drop)=self.faint_art(i*2,art);let art=faint_art.as_ref();
                    let release = SendOutPath::Throw.release() + mon_shift(right);
                    let (scale, rise) = self
                        .sendout[0]
                        .and_then(|t| crate::battle::sendout_emergence(t, release))
                        .unwrap_or((1.0, 0));
                    blit_mon_emerging(fb, art, 64, scale, rise, ox, oy+drop, Some(blend).filter(|b| *b < 16), |color|mon_mix(color, i*2));
                } else if let Some(icon) = icons.icon_for(&b.mon.species, b.picture_personality()) {
                    blit_mon_emerging(fb, icon, 32, 1.0, 0, ox + 8, oy, None, |color|mon_mix(color, i*2));
                }
            }
            self.draw_sendout_balls(fb, 0, player_origins);
            let mut foe_origins = [(0, 0); 2];
            for (i, b) in self.enemy.iter().enumerate() {
                // The target cursor blinks the chosen battler off (the ROM hides
                // the sprite every other 8 frames while a target is picked).
                if self.faint_hidden[i*2+1] || b.semi_move().is_some() || self.present_blink_off(Side::Enemy,i) || self.pursuit_blink_off(Side::Enemy,i) || self.target_blink_off(Side::Enemy, i) {
                    continue;
                }
                let right = i == 1;
                let (ox, oy) = self.picture_origin(Side::Enemy,i,b);
                foe_origins[i] = (ox, oy);
                let Some(blend) = self.sendout_blend(1, right) else { continue };
                let substitute=self.shown_substitute(Side::Enemy,i,None);
                let (ox,oy)=if substitute {Self::substitute_origin(Side::Enemy,i)} else {(ox,oy)};
                let art=if substitute {Some(std::borrow::Cow::Borrowed(Self::substitute_art(false)))} else {b.front_picture(icons,self.castform_picture_form(i*2+1,b))};
                if let Some(art) = art {
                    let shiny = if b.mon.shiny && b.mon.species!="CASTFORM" && b.transform_picture.is_none() && !substitute { firered_data::battle_bg::tint_shiny(&b.mon.species, &art) } else { None };
                    let art = shiny.as_deref().unwrap_or(&art);
                    let (faint_art,drop)=self.faint_art(i*2+1,art);let art=faint_art.as_ref();
                    let release = SendOutPath::Static.release() + mon_shift(right);
                    let (scale, rise) = self
                        .sendout[1]
                        .and_then(|t| crate::battle::sendout_emergence(t, release))
                        .unwrap_or((1.0, 0));
                    blit_mon_emerging(fb, art, 64, scale, rise, ox, oy+drop, Some(blend).filter(|b| *b < 16), |color|mon_mix(color, i*2+1));
                }
            }
            self.draw_sendout_balls(fb, 1, foe_origins);
        }
        // Both sides' party trays sit under the battlers and behind the boxes
        // (OAM priority: balls 9 / bar 10 against the boxes' 1), each six
        // balls sliding on from ±120 px — `CreatePartyStatusSummarySprites`
        // gives a double battle the same geometry as a single one.
        if let Some(tray) = &self.party_tray {
            // No background snapshot here (see `Battle::draw`'s `tray_under`):
            // the doubles' own frames are the only ones that would tell whether
            // one of these balls crosses a mon during the hide, and no scene
            // covers them yet — so this keeps the old mix target.
            crate::battle::draw_party_tray(fb, tray, false, None);
            crate::battle::draw_party_tray(fb, tray, true, None);
        }
        // The four healthboxes: both sides use the doubles sheet (two 64x32
        // sprites side by side, i.e. 128x32 at the box's corner).
        // InitBattlerHealthboxCoords' doubles centres, less the 64x32 corner
        // vector (32, 16).
        let centers = firered_data::battle_bg::HEALTHBOX_CENTERS_DOUBLES;
        // Slots: player left, opponent left, player right, opponent right.
        // The box's text wears the *healthbox* palette, not the menu's:
        // AddTextPrinterAndCreateWindowOnHealthbox passes color[] = {2, 1, 3}
        // against healthbox.pal, i.e. the same dark ink and tan shadow a
        // single battle's box uses (battle.rs draws its healthboxes with
        // these too — the doubles sheet's palette has no other ink).
        let hb_ink = firered_data::battle_bg::healthbox_color(
            firered_data::battle_bg::HEALTHBOX_INK,
        );
        let hb_shadow = firered_data::battle_bg::healthbox_color(
            firered_data::battle_bg::HEALTHBOX_INK_SHADOW,
        );
        let mix=|c|obj_mix(crate::studio_ui::hud_color(c,None));
        let ink = mix(Rgba::new(hb_ink[0], hb_ink[1], hb_ink[2], 255));
        let shadow = mix(Rgba::new(hb_shadow[0], hb_shadow[1], hb_shadow[2], 255));
        for (slot, (art, center, is_foe, mon, status)) in [
            (
                firered_data::battle_bg::healthbox_doubles_player(),
                centers[0],
                false,
                &self.player[0].mon,
                self.shown_box_status(Side::Player,0),
            ),
            (
                firered_data::battle_bg::healthbox_doubles_opponent(),
                centers[1],
                true,
                &self.enemy[0].mon,
                self.shown_box_status(Side::Enemy,0),
            ),
            (
                firered_data::battle_bg::healthbox_doubles_player(),
                centers[2],
                false,
                &self.player[1].mon,
                self.shown_box_status(Side::Player,1),
            ),
            (
                firered_data::battle_bg::healthbox_doubles_opponent(),
                centers[3],
                true,
                &self.enemy[1].mon,
                self.shown_box_status(Side::Enemy,1),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            if self.faint_hidden[slot] {continue;}
            let (ox0, oy) = firered_data::battle_bg::healthbox_origin(center);
            let (dx,dy)=crate::studio_ui::hud_offset(crate::studio_ui::HUD_DOUBLES[slot]);
            let ox = ox0 + self.box_slide_dx(slot, is_foe)+dx;
            // The action menu's bounce carries the commanded battler's box —
            // and everything pasted into it, text and bar included — by 0..2 px
            // (`DoBounceEffect` rides the healthbox sprite's own y2). The
            // target picker does the same to the battler it has settled on,
            // whichever side that is (:326-338).
            // The array walks player left, opponent left, player right,
            // opponent right: halves are the slots, parity is the side.
            let box_side = if is_foe { Side::Enemy } else { Side::Player };
            let box_slot = slot / 2;
            let oy = oy+dy+self.present_healthbox_offset(slot)+self.pursuit_healthbox_offset(slot)
                + if !is_foe && self.bouncing_slot() == Some(slot / 2) {
                    self.bounce_off(false)
                } else if self.picking_target && self.target_pick() == (box_side, box_slot) {
                    self.target_bounce_off()
                } else {
                    0
                };
            crate::battle::blit_rgba_faded(
                fb,
                art,
                firered_data::battle_bg::HEALTHBOX_W as i32,
                firered_data::battle_bg::HEALTHBOX_DOUBLES_H as i32,
                ox,
                oy,
                mix,
            );
            // The box's own content: the two sheets' slots differ by the 8 px
            // the player's side is inset with. `UpdateNickInHealthbox` pastes
            // the nickname at the main sprite's tile 2 for a player (art x 16)
            // and tile 1 for a foe (x 8, battle_interface.c:1536/1546);
            // `UpdateLvlInHealthbox` puts the 24-px level field on the *second*
            // tile of the box's right-hand OAM sprite for a player (0x420 >> 5
            // = 33 -> x 72 with the double battle's tile base) and on its first
            // for a foe (0x400 >> 5 = 32 -> x 64, :773-785);
            // `UpdateStatusIconInHealthbox`'s 24x8 badge is at tile 0x12 = 18
            // (x 16, y 16) for a player and 0x11 = 17 (x 8, y 16) for a foe
            // (:1605-1617); and `SpriteCB_HealthBar` hangs the bar sprite off
            // box.x + 16 for a player — its 16-px "HP" run then starts at art
            // x 32 and the 48-px strip at 48 — against box.x + 8 for a foe
            // (label 24, strip 40, :641-654).
            let (nick_x, lv_field_x, stat_x, hp_label_x, bar_x) = if is_foe {
                (8, 64, 8, 24, 40)
            } else {
                (16, 72, 16, 32, 48)
            };
            let label = mon.display_name().to_string();
            crate::battle::draw_text_small(fb, ox + nick_x, oy + 3, &label, ink, shadow);
            if let Some(code) = crate::battle::gender_symbol(self.battler(box_side, box_slot).healthbox_mon()) {
                // `UpdateNickInHealthbox` appends the gender character to the
                // nickname run before pasting it (battle_interface.c:1518-1529
                // for the CHAR_MALE/CHAR_FEMALE branch, drawn by both the
                // player's :1536 and the foe's :1546 call), so the symbol sits
                // one small-font advance past the name.
                let w = firered_data::SmallFont::text_width(&label);
                crate::battle::draw_glyph_small(
                    fb,
                    ox + nick_x + w,
                    oy + 3,
                    code,
                    mix(crate::battle::gender_ink(code)),
                    shadow,
                );
            }
            let lv = mon.level.to_string();
            let lv_x = ox + lv_field_x + 5 * (3 - lv.len() as i32);
            crate::battle::draw_glyph_small(
                fb,
                lv_x,
                oy + 3,
                crate::battle::CHAR_LV_2,
                ink,
                shadow,
            );
            crate::battle::draw_text_small(fb, lv_x + 8, oy + 3, &lv, ink, shadow);
            if let Some(status) = &status {
                crate::battle::draw_status_badge_faded(fb, ox + stat_x, oy + 16, status,mix);
            }
            let active_bar=self.live_strike.as_ref().filter(|p|p.position==0).and_then(|p| {
                if let Some(bar) = self.live_held_hp_bar(slot) { return Some(bar); }
                if let Some(plan)=&p.hp_effect {if plan.actor==slot {return p.post_hp_bar.as_ref();}}
                if let Some(v)=&p.native_present {if battler_index(v.target.0,v.target.1)==slot {return v.bar.as_ref();}}
                let hit=p.prepared.as_ref()?;
                (battler_index(hit.foe_side,hit.target_slot)==slot).then(||p.hp_bar.as_ref()).flatten()
            });
            if !is_foe && self.hp_numbers_no_bars[box_slot] {
                draw_double_hp_numbers_faded(fb,ox+hp_label_x,oy+16,active_bar.map_or(mon.hp,|bar|bar.shown),mon.max_hp,mix);
                crate::battle::blit_rgba_faded(fb,include_bytes!("../../../../assets/battle_interface/hp_text_corner.bin"),8,8,ox+96,oy+16,mix);
            } else {
                let (hp,max)=active_bar.map_or((mon.hp,mon.max_hp),|bar|(bar.pixels(),48));
                crate::battle::draw_hp_bar(fb, ox + bar_x, oy + 16, 48, hp, max, None, mix);
                crate::battle::draw_healthbar_label(fb,ox + hp_label_x,oy + 16,status.as_ref().is_some_and(crate::battle::healthbox_has_major_status),None,mix);
            }
        }
    }

    pub(super) fn draw_message_border(&self, fb: &mut FrameBuffer) {
        // The ROM's message box (BG0's frame graphic) replaces the ad-hoc
        // black panel: the boxes already carry name/level/HP, so the text
        // panel only needs the battle's own line. Its text prints at (10,122)
        // like a single battle's (sBattleTextColors[B_WIN_MSG]).
        let frame = firered_data::battle_bg::textbox_frame();
        if fb.width >= SCREEN_W as u32 && fb.height >= SCREEN_H as u32 {
            let stride = fb.width as usize * 4;
            for py in 112..SCREEN_H as usize {
                let src_row = &frame[py * SCREEN_W as usize * 4..(py + 1) * SCREEN_W as usize * 4];
                let dst_row = &mut fb.data[py * stride..py * stride + SCREEN_W as usize * 4];
                for (src, dst) in src_row.chunks_exact(4).zip(dst_row.chunks_exact_mut(4)) {
                    if src[3] == 0 {
                        continue;
                    }
                    dst.copy_from_slice(&[src[0], src[1], src[2], 255]);
                }
            }
            return;
        }
        for py in 0..SCREEN_H as usize {
            for px in 0..SCREEN_W as usize {
                let i = (py * SCREEN_W as usize + px) * 4;
                if frame[i + 3] == 0 {
                    continue;
                }
                fb.set_pixel(
                    px as u32,
                    py as u32,
                    Rgba::new(frame[i], frame[i + 1], frame[i + 2], 255),
                );
            }
        }
    }

    pub(super) fn draw_message_frame(&self, fb: &mut FrameBuffer) {
        self.draw_message_border(fb);
        let msg_ink_c = firered_data::battle_bg::textbox_color(firered_data::battle_bg::TEXTBOX_INK);
        let msg_shadow_c =
            firered_data::battle_bg::textbox_color(firered_data::battle_bg::TEXTBOX_INK_SHADOW);
        let msg_ink = Rgba::new(msg_ink_c[0], msg_ink_c[1], msg_ink_c[2], 255);
        let msg_shadow = Rgba::new(msg_shadow_c[0], msg_shadow_c[1], msg_shadow_c[2], 255);
        if let Some(page)=&self.initial_entry_page {
            if !matches!(page.phase,InitialEntryPagePhase::Pause|InitialEntryPagePhase::AnimationBefore) {page.printer.draw_message(fb);}
        } else if let Some(page)=self.live_strike.as_ref().filter(|p|p.position==0) {
            if let Some(text)=page.native_present.as_ref().filter(|p|p.text_current).and_then(|p|p.text.as_ref()) {text.draw(fb,|c|c);} else {page.printer.draw_message(fb);}
        } else if let Some(page) = &self.focus_page {
            if matches!(page.phase, FocusSetupPhase::Text | FocusSetupPhase::CallbackPop | FocusSetupPhase::Scan | FocusSetupPhase::Actions) {
                page.printer.draw_message(fb);
            }
        } else if self.phase == DPhase::Resolve && self.focus_events.iter().any(|(position, _, _)| *position == 0) {
            // Do not flash the full queued caption before its EMPTYSTRING3
            // registration or between two battlers' preparation scripts.
        } else if let Some(flute) = &self.flute_script {
            flute.draw(fb);
        } else if let Some(page)=&self.move_selection_page {
            page.printer.draw_message(fb);
        } else if let Some(page)=&self.learn_page {
            page.draw_message(fb);
        } else if let Some(text) = self.box_text() {
            let mut lines = text.split('\n');
            let head = lines.next().unwrap_or("");
            let tail = lines.next().unwrap_or("");
            let scroll_pending = lines.next().is_some();
            crate::battle::draw_text_shadow_ls(fb, 10, 122, head, msg_ink, msg_shadow, 0);
            crate::battle::draw_text_shadow_ls(fb, 10, 138, tail, msg_ink, msg_shadow, 0);
            if scroll_pending { crate::battle::draw_battle_wait_arrow(fb, tail, 1, 0); }
        }
    }

    pub fn draw(&self, fb: &mut FrameBuffer) {
        if self.draw_native_opening(fb) {return;}
        if self.draw_required_party_transition(fb) {return;}
        if let Some(RequiredSummaryFlow::Member {old,target,task})=self.required_summary_flow {
            let party:Vec<_>=self.bench_order().iter().map(|&i|self.player_party[i].clone()).collect();self.required_summary.as_ref().unwrap().draw_summary_member_switch(fb,&party,old,target,task.step,&self.player_name,self.player_trainer_id);return;
        }
        if matches!(self.required_summary_flow,Some(RequiredSummaryFlow::Setup(_)|RequiredSummaryFlow::PartyLoad)) {fb.clear(Rgba::BLACK);return;}
        if !matches!(self.required_summary_flow,Some(RequiredSummaryFlow::PartyOut)) {
            if let Some(menu)=&self.required_summary {let party:Vec<_>=self.bench_order().iter().map(|&i|self.player_party[i].clone()).collect();menu.draw_summary(fb,&party,&self.player_name,self.player_trainer_id);return;}
        }
        // The party screen (the bench picker, or the bag item's target) rides
        // on top of everything: the ROM swaps it in over the bag and returns
        // to the bag afterwards (`EnterPartyFromItemMenuInBattle` →
        // `CB2_BagMenuFromBattle`, party_menu.c:5896-5900). A double battle
        // uses PARTY_LAYOUT_DOUBLE.
        if self.bench_picking || self.item_picking.is_some() {
            if let Some(video) = self.required_party_video() {
                video.draw(fb, self.required_party_fade());
                return;
            }
            let order = self.bench_order();
            let party: Vec<&firered_data::pokedex::Mon> =
                order.iter().filter_map(|&i| self.player_party.get(i)).collect();
            let usable = party.iter().filter(|m| m.hp > 0).count();
            // The PP item's move chooser swaps the page's line for its own
            // (`PARTY_MSG_RESTORE_WHICH_MOVE` / `PARTY_MSG_BOOST_PP_WHICH_MOVE`,
            // party_menu.c:4612 / 4721) and prints the mon's moves beside it.
            let moves: Vec<&str> = self
                .pp_move
                .as_ref()
                .and_then(|(_, idx, _)| self.player_party.get(*idx))
                .map(|m| m.moves.iter().map(|(n, _)| n.as_str()).collect())
                .unwrap_or_default();
            let msg = self.bench_msg.clone().unwrap_or_else(|| {
                if let Some((item, _, _)) = &self.pp_move {
                    if crate::bag_use::pp_up_kind_with_effect(item,match self.studio_item_effects.get(item){Some(rule)=>rule.as_ref(),None=>firered_data::studio_items::effect(item)}).is_some() {
                        firered_data::party_menu::BOOST_PP_WHICH_MOVE.to_string()
                    } else {
                        firered_data::party_menu::RESTORE_WHICH_MOVE.to_string()
                    }
                } else if self.item_picking.is_some() {
                    // PARTY_MSG_USE_ON_WHICH_MON (party_menu.c:4232 /
                    // strings.c:312).
                    firered_data::party_menu::USE_ON_WHICH_MON.to_string()
                } else {
                    firered_data::party_menu::choose_mon_message(usable, self.forced_replacement_slot.is_some()).to_string()
                }
            });
            let screen=crate::party_menu::PartyScreen {
                    party: &party,
                    age: if self.item_picking.is_some() {
                        self.item_t
                    } else {
                        self.bench_t
                    },
                    slot_id: if self.cursor == BENCH_CANCEL {
                        None
                    } else {
                        Some(self.cursor)
                    },
                    on_field: &[0, 1],
                    message: &msg,
                    action_menu: if matches!(self.required_summary_flow,Some(RequiredSummaryFlow::PartyOut)) {Some(crate::party_menu::ActionMenu::rows(&[],0))} else {self.required_action_cursor.map(|cursor|crate::party_menu::ActionMenu::rows(self.required_action_rows(),cursor))},
                    move_window: self.pp_move.as_ref().map(|(_, _, cursor)| {
                        crate::party_menu::MoveWindow {
                            moves: &moves,
                            cursor: *cursor,
                        }
                    }),
                    field_move_desc: None,
                };
            if let Some(snapshot) = self.required_party_sprites() {
                crate::party_menu::draw_with_sprites(self.studio_icons.as_deref().unwrap_or_else(||firered_data::IconDb::shared()),fb,firered_data::party_menu::Layout::Double,&screen,self.required_summary_fade.as_ref().or_else(||self.required_party_fade()),snapshot);
            }
            else if let Some(fade)=self.required_summary_fade.as_ref().or_else(||self.required_party_fade()) {crate::party_menu::draw_palette_faded_with_icons(self.studio_icons.as_deref().unwrap_or_else(||firered_data::IconDb::shared()),fb,firered_data::party_menu::Layout::Double,&screen,fade);}
            else {crate::party_menu::draw_with_icons(self.studio_icons.as_deref().unwrap_or_else(||firered_data::IconDb::shared()),fb,firered_data::party_menu::Layout::Double,&screen);}
            return;
        }
        // The battle bag swaps the whole screen in (`CB2_BagMenuFromBattle`,
        // item_menu.c:350-353) — the same page a single battle and the field
        // show.
        if let Some(state) = &self.bag_state {
            crate::battle::draw_battle_bag_with_catalog(fb, &self.bag, state, self.player_female, self.studio_items.as_deref().unwrap_or_else(||firered_data::ItemDb::shared()));
            return;
        }
        fb.clear(Rgba::BLACK);
        self.draw_field(fb);
        self.draw_message_frame(fb);
        match self.phase {
            DPhase::Choose { slot } if self.entry_done() && self.move_selection_page.is_none() => {
                // Target picking draws no window: its cursor is the chosen
                // battler's blinking sprite (draw_field), and the box keeps
                // the action prompt up.
                if self.action_list {
                    // The ROM's action-menu window (B_WIN_ACTION_MENU), the
                    // same 2x2 window a single battle opens over the message
                    // box; the four actions sit at the frame's columns
                    // (x 136/192) and rows (y 122/138), and the cursor — a ▶
                    // pasted into the window's BG at tile
                    // `(16 + 7*(cursor&1), 35 + (cursor&2))`
                    // (ActionSelectionCreateCursorAt battle_controller_player.c
                    // :1448) — rides the item's own cell.
                    crate::battle::draw_battle_actions(fb,self.cursor,&["FIGHT","BAG","POKéMON","RUN"],false);
                } else {
                    let display_moves=(!self.studio_moves.is_empty()).then(||self.player[slot].mon.moves.iter().map(|(name,pp)|(self.move_label(name).to_string(),*pp)).collect::<Vec<_>>());
                    crate::battle::draw_move_list(
                        fb,
                        display_moves.as_deref().unwrap_or(&self.player[slot].mon.moves),
                        &self.move_info[slot],
                        self.cursor,
                    );
                }
            }
            // The send-out and the boxes' slide-in draw no windows: the box
            // carries the intro's own line, then the prompt.
            DPhase::Intro | DPhase::Entry | DPhase::Choose { .. } => {}
            DPhase::Resolve | DPhase::Done => {}
        }
        if let Some(up_box)=self.level_box {crate::battle::draw_level_up_box(fb,up_box);}
    }
}
