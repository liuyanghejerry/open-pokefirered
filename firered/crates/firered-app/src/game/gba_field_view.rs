use super::*;
use crate::gba_ppu::{
    GbaFieldView, GbaHwSprite, GbaRuntimeStatus, GbaSpriteDim, pack_tile_4bpp_u16, rgba_to_bgr555,
};

impl FireRedGame {
    pub fn gba_runtime_status(&self) -> GbaRuntimeStatus<'_> {
        let phase = if self.new_game.is_some() || self.intro.is_some() {
            "oak_intro"
        } else if self.battle.is_some() || self.double_battle.is_some() {
            "battle"
        } else if self.evolution_scene.is_some() {
            "evolution"
        } else if self.pokedex_screen.is_some() {
            "pokedex"
        } else if self.trainer_card.is_some() {
            "trainer_card"
        } else if self.shop.is_some() {
            "shop"
        } else if self.pc_menu.is_some() {
            "pc"
        } else if self.credits.is_some() || self.hall_of_fame_screen.is_some() {
            "ending"
        } else if self.quest_log_playback.is_some() {
            "quest_log"
        } else if self.menu.is_some() {
            "menu"
        } else {
            "overworld"
        };
        let (px, py) = self.actor.tile();
        GbaRuntimeStatus {
            phase,
            map_name: self.map.name(),
            player_x: px,
            player_y: py,
            party_len: self.party.len(),
            trainer_id: self.trainer_id,
            in_battle: self.battle.is_some() || self.double_battle.is_some(),
            menu_open: self.menu.is_some() || self.save_dialog.is_some(),
            dialogue_open: self.dialogue.is_some(),
        }
    }

    /// Returns `Some(key)` when consecutive Mode 3 frames with the same `key` produce
    /// byte-identical `240×160` output, skipping full-screen software redraws on GBA.
    pub(crate) fn static_mode3_frame_key(&self) -> Option<u64> {
        if self.help.in_help != 0
            || self.help.video_state != 0
            || self.studio_interface.is_some()
            || self.soft_reset_requested
        {
            return None;
        }
        if let Some(ng) = &self.new_game {
            return Some(
                0xA000_0000_0000_0000
                    | (u64::from(ng.backdrop_shown) << 8)
                    | u64::from(ng.darken_shown),
            );
        }
        if let Some(intro) = &self.intro {
            return intro.static_mode3_frame_key();
        }
        if self.trainer_intro.is_none()
            && self.battle_exit_fade.is_none()
            && !self.battle_move_learning
            && self.evolution_scene.is_none()
            && self.fade_level == 0.0
        {
            if let Some(b) = &self.battle {
                return b.static_mode3_frame_key();
            }
        }
        let has_native_box =
            self.script_field_display_present() || !self.native_field_message.hidden();
        if (has_native_box || self.dialogue.is_some())
            && self.battle.is_none()
            && self.double_battle.is_none()
            && self.menu.is_none()
            && self.save_dialog.is_none()
            && self.multichoice.is_none()
            && !self.script_list_menu.input_active(&self.native_field_tasks)
            && self.player_jump_z == 0
            && self.npc_emote.is_none()
            && self.vs_seeker_emotes.is_empty()
            && self.warp_anim.is_none()
            && self.scene_door.is_none()
            && self.ledge_hop.is_none()
            && self.screen_fade.is_none()
            && self.fade_level == 0.0
            && self.field_fade_in.is_none()
            && self.battle_exit_fade.is_none()
            && self.encounter_intro.is_none()
            && self.trainer_intro.is_none()
            && self.sight_anim.is_none()
            && self.pokedex_screen.is_none()
            && self.trainer_card.is_none()
            && self.shop.is_none()
            && self.pc_menu.is_none()
            && self.name_entry.is_none()
            && self.field_naming.is_none()
            && self.caught_naming.is_none()
            && self.evolution_scene.is_none()
            && self.egg_hatch.is_none()
            && self.native_party_choose.is_none()
            && self.native_party_bag_parent.is_none()
            && self.native_field_tasks.map_name_popup.as_ref().is_none_or(|p| !p.visible)
        {
            let text_key: Option<u64> = if has_native_box && self.dialogue.is_none() {
                self.native_field_message.gba_static_render_key()
            } else if !has_native_box {
                self.dialogue.as_ref().filter(|d| d.box_landed()).map(|d| {
                    let wait_arrow = d.printer_waits_with_arrow() && !d.cursor_hidden;
                    let arrow_tick = if wait_arrow { u64::from(d.wait_frames / 8) } else { 0 };
                    let yn = u64::from(d.choice_window_visible())
                        | ((d.cursor as u64 & 0x7) << 1);
                    d.pointer_id
                        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
                        ^ ((d.page as u64) << 48)
                        ^ ((d.scrolls_done as u64) << 40)
                        ^ ((d.revealed as u64) << 24)
                        ^ (((d.scroll_px as i64 as u64) & 0xFF) << 16)
                        ^ ((arrow_tick & 0xFF) << 8)
                        ^ (u64::from(wait_arrow) << 7)
                        ^ (yn << 4)
                        ^ (u64::from(self.msg_signpost) << 3)
                        ^ u64::from(self.speaker_color.color() & 0x7)
                })
            } else {
                None
            };
            if let Some(msg_key) = text_key {
                let anim_phase = u64::from(self.tileset_anim_gen);
                let (p_pic, p_flip) = self.player_frame();
                let player_bits = ((self.actor.px().to_bits() as u64) << 32)
                    ^ (self.actor.py().to_bits() as u64)
                    ^ ((p_pic as u64) << 8)
                    ^ (u64::from(p_flip) << 7)
                    ^ (self.actor.facing() as u64);
                let pic_key = self.field_pictures.gba_static_key();
                let npc_hash = self.npcs.iter().enumerate().fold(0u64, |acc, (i, n)| {
                    if !n.active || n.hidden {
                        acc
                    } else {
                        acc.rotate_left(7)
                            ^ ((i as u64) << 24)
                            ^ ((u64::from(n.animation.image)) << 16)
                            ^ (u64::from(n.animation.h_flip) << 15)
                            ^ (u64::from(n.animation.v_flip) << 14)
                            ^ ((n.facing as u64) << 10)
                            ^ (((n.jump_z as u64) & 0xFF) << 2)
                            ^ (((n.sprite_x2 as u8 as u64) & 0xFF) << 32)
                            ^ ((n.px.to_bits() as u64) ^ (n.py.to_bits() as u64).rotate_left(13))
                    }
                });
                let ql_key = if self.quest_log_playback.is_some() {
                    (1u64 << 62)
                        ^ (u64::from(self.quest_log_field.tint) << 56)
                        ^ (u64::from(self.quest_log_field.tone) << 50)
                        ^ (u64::from(self.quest_log_field.visible_fade) << 44)
                        ^ (u64::from(self.quest_log_field.visible_obj_fade) << 38)
                        ^ self
                            .quest_log_field
                            .graphics
                            .visible_generation()
                            .wrapping_mul(0x9E37_79B9_7F4A_7C15)
                } else {
                    0
                };
                return Some(
                    0xD1A1_0000_0000_0000
                        ^ ql_key
                        ^ msg_key
                        ^ pic_key.rotate_left(19)
                        ^ npc_hash.rotate_left(31)
                        ^ anim_phase.rotate_left(43)
                        ^ player_bits.rotate_left(11),
                );
            }
        }
        None
    }

    pub(crate) fn mode3_underlay_key(&self) -> Option<u64> {
        if self.help.in_help != 0
            || self.help.video_state != 0
            || self.quest_log_playback.is_some()
            || self.studio_interface.is_some()
            || self.soft_reset_requested
        {
            return None;
        }
        if let Some(intro) = &self.intro {
            return intro.mode3_underlay_key();
        }
        let has_native_box =
            self.script_field_display_present() || !self.native_field_message.hidden();
        if !(has_native_box || self.dialogue.is_some())
            || self.battle.is_some()
            || self.double_battle.is_some()
            || self.menu.is_some()
            || self.save_dialog.is_some()
            || self.multichoice.is_some()
            || self.script_list_menu.input_active(&self.native_field_tasks)
            || self.player_jump_z != 0
            || self.npc_emote.is_some()
            || !self.vs_seeker_emotes.is_empty()
            || self.warp_anim.is_some()
            || self.scene_door.is_some()
            || self.ledge_hop.is_some()
            || self.screen_fade.is_some()
            || self.fade_level != 0.0
            || self.field_fade_in.is_some()
            || self.new_game_arrival.is_some()
            || self.battle_exit_fade.is_some()
            || self.encounter_intro.is_some()
            || self.trainer_intro.is_some()
            || self.sight_anim.is_some()
            || self.pokedex_screen.is_some()
            || self.trainer_card.is_some()
            || self.shop.is_some()
            || self.pc_menu.is_some()
            || self.name_entry.is_some()
            || self.field_naming.is_some()
            || self.caught_naming.is_some()
            || self.evolution_scene.is_some()
            || self.egg_hatch.is_some()
            || self.native_party_choose.is_some()
            || self.native_party_bag_parent.is_some()
            || self.native_field_tasks.map_name_popup.as_ref().is_some_and(|p| p.visible)
            || (self.field_weather != 0 && self.field_weather != 2)
            || self.flash_active
            || self.flash_screen.level != 0
            || self.show_mon.is_some()
            || self.poke_heal.is_some()
            || self.fishing.is_some()
            || self.notice.is_some()
            || self.rope_item_pending
            || self.deoxys_rock_burst.is_some()
            || self.deoxys_shatter.is_some()
        {
            return None;
        }
        let overlay_shape: u64 = if has_native_box && self.dialogue.is_none() {
            self.native_field_message.gba_overlay_shape()?
        } else if !has_native_box {
            let d = self.dialogue.as_ref().filter(|d| d.box_landed())?;
            0x200 | (u64::from(self.msg_signpost) << 1) | u64::from(d.choice_window_visible())
        } else {
            return None;
        };
        let (shake_x, shake_y) = self.field_shake.pan();
        let cam_x = firered_data::platform::round_f32_i32(self.camera.position.x) + shake_x;
        let cam_y = firered_data::platform::round_f32_i32(self.camera.position.y)
            + shake_y
            + i32::from(self.fall_camera_pan);
        let map_id = (&self.map as *const GameMap as usize) as u64;
        let anim_gen = u64::from(self.tileset_anim_gen);
        let (p_pic, p_flip) = self.player_frame();
        let player_bits = ((self.actor.px().to_bits() as u64) << 32)
            ^ (self.actor.py().to_bits() as u64)
            ^ ((p_pic as u64) << 8)
            ^ (u64::from(p_flip) << 7)
            ^ (u64::from(self.player_script_hidden) << 6)
            ^ (self.actor.facing() as u64);
        let pic_key = self.field_pictures.gba_static_key();
        let npc_hash = self.npcs.iter().enumerate().fold(0u64, |acc, (i, n)| {
            if !n.active || n.hidden {
                acc
            } else {
                acc.rotate_left(7)
                    ^ ((i as u64) << 24)
                    ^ ((u64::from(n.animation.image)) << 16)
                    ^ (u64::from(n.animation.h_flip) << 15)
                    ^ (u64::from(n.animation.v_flip) << 14)
                    ^ ((n.facing as u64) << 10)
                    ^ (((n.jump_z as u64) & 0xFF) << 2)
                    ^ (((n.sprite_x2 as u8 as u64) & 0xFF) << 32)
                    ^ ((n.px.to_bits() as u64) ^ (n.py.to_bits() as u64).rotate_left(13))
            }
        });
        let cam_bits = ((cam_x as u32 as u64) << 32) | (cam_y as u32 as u64);
        Some(
            0xD9F0_0000_0000_0000
                ^ map_id.wrapping_mul(0x9E37_79B9_7F4A_7C15)
                ^ cam_bits.rotate_left(17)
                ^ anim_gen.rotate_left(41)
                ^ player_bits.rotate_left(11)
                ^ npc_hash.rotate_left(29)
                ^ pic_key.rotate_left(23)
                ^ overlay_shape,
        )
    }

    pub(crate) fn try_draw_mode3_incremental(
        &mut self,
        fb: &mut FrameBuffer,
        prev_underlay_key: Option<u64>,
    ) -> Option<u64> {
        if let Some(intro) = &self.intro {
            return intro.try_draw_mode3_incremental(
                fb,
                &self.player_name,
                &self.rival_name,
                prev_underlay_key,
            );
        }
        let ukey = self.mode3_underlay_key()?;
        if prev_underlay_key != Some(ukey) {
            return None;
        }
        let has_native_box =
            self.script_field_display_present() || !self.native_field_message.hidden();
        if has_native_box && self.dialogue.is_none() {
            self.draw_native_field_message(fb);
            return Some(ukey);
        }
        if !has_native_box {
            if let Some(d) = self.dialogue.as_ref().filter(|d| d.box_landed()) {
                self.draw_dialogue(fb, d);
                return Some(ukey);
            }
        }
        None
    }

    /// Returns `Some(GbaFieldView)` when the current frame is pure Overworld Field
    /// suitable for zero-framebuffer GBA Mode 0 hardware PPU presentation.
    pub fn gba_field_view(&self) -> Option<GbaFieldView<'_>> {
        if self.studio_interface.is_some()
            || self.fly_loading()
            || self.flash_move_loading()
            || self.escalator_loading()
            || self.soft_reset_requested
            || self.help.video_state != 0
            || self.native_battle_reshow.is_some()
            || self.native_mail_view.is_some()
            || self.teachy_tv.is_some()
            || self.slots.is_some()
            || self.slot_machine_return.is_some()
            || self.pokedex_screen.is_some()
            || self.pokedex_return.is_some()
            || self.trainer_card.is_some()
            || self.trainer_card_return.is_some()
            || self.hall_of_fame_screen.is_some()
            || self.hall_of_fame_pc.is_some()
            || self.hall_of_fame_pc_return.is_some()
            || self.script_overlay.is_some()
            || self.egg_hatch.is_some()
            || self.trade_entry_owns_callback()
            || self.link.screen.is_some()
            || self.field_naming.is_some()
            || self.profile_chat.is_some()
            || self.diploma.is_some()
            || self.caught_naming.is_some()
            || self.battle_move_learning
            || self.evolution_scene.is_some()
            || self.new_game.is_some()
            || self.intro.is_some()
            || self.battle.is_some()
            || self.double_battle.is_some()
            || self.authored_credits.is_some()
            || self.credits.is_some()
            || self.name_entry.is_some()
            || self.berry_rankings
            || self.pc_menu.is_some()
            || self.native_mailbox.is_some()
            || self.elevator_menu.is_some()
            || self.whiteout_blackout.is_some()
            || self.whiteout_text.is_some()
            || self.photo_flash.is_some()
            || self.encounter_intro.is_some()
            || self.trainer_intro.is_some()
            || self.easy_chat.is_some()
            || self.mail_view.is_some()
            || self.native_party_choose.is_some()
            || self.native_move_relearner.is_some()
            || self.native_move_deleter.is_some()
            || self.native_field_tutor.is_some()
            || self.native_fame_checker.is_some()
            || self.native_party_bag_parent.is_some()
            || self.pouch.is_some()
            || self.shop.is_some()
            || self.menu.is_some()
            || self.save_dialog.is_some()
            || self.dialogue.as_ref().is_some_and(|d| d.box_landed())
            || self.script_field_display_present()
            || !self.native_field_message.hidden()
            || self.native_field_tasks.map_name_popup.as_ref().is_some_and(|p| p.visible)
            || self.notice.is_some()
            || self.poke_heal.is_some()
            || self.prize_menu.is_some()
            || self.coin_counter.is_some()
            || self.vending.is_some()
            || self.thirsty_girl.is_some()
            || self.multichoice.is_some()
            || self.elevator_floor_window.is_some()
            || self.tower_board
            || self.braille_window.is_some()
            || self.money_box.is_some()
            || self.coins_box.is_some()
            || self.powder_window
            || self.fishing.is_some()
            || (self.field_weather != 0 && self.field_weather != 2)
            || self.flash_active
            || self.flash_screen.level != 0
            || self.show_mon.is_some()
            || self.warp_anim.as_ref().is_some_and(|w| {
                w.forest.is_some()
                    || matches!(
                        w.kind,
                        WarpKind::FlashExit { .. }
                            | WarpKind::FlashEnter { .. }
                            | WarpKind::CavePreview { .. }
                            | WarpKind::DefaultExit { door: true, .. }
                    )
                    || door_anim_frame(Some(w)).is_some()
            })
            || self.scene_door.as_ref().and_then(scene_door_frame).is_some()
        {
            return None;
        }

        let (shake_x, shake_y) = self.field_shake.pan();
        let cam_x = firered_data::platform::round_f32_i32(self.camera.position.x) + shake_x;
        let cam_y = firered_data::platform::round_f32_i32(self.camera.position.y)
            + shake_y
            + i32::from(self.fall_camera_pan);

        let (fade_target, bg_fade, _) = if let Some(arr) = &self.new_game_arrival {
            let (bg, obj) = arr.coefficients();
            (crate::fade::FadeColor::Black, bg, obj)
        } else {
            self.field_palette_fade()
        };
        let global_coeff =
            firered_data::platform::round_f32_i32(self.fade_level.clamp(0.0, 1.0) * 16.0) as u8;
        let (fr, fg, fbv) = self.fade_color;
        let global_target5 = [
            firered_data::platform::round_f32_i32(fr * 31.0) as u8,
            firered_data::platform::round_f32_i32(fg * 31.0) as u8,
            firered_data::platform::round_f32_i32(fbv * 31.0) as u8,
        ];
        let target_tag: u32 = match fade_target {
            crate::fade::FadeColor::Black => 1,
            crate::fade::FadeColor::White => 2,
            crate::fade::FadeColor::WhiteAlpha => 3,
            crate::fade::FadeColor::Rgb555(w) => 0x1_0000 | u32::from(w),
        };

        let (pri_k, sec_k) = self.map.tileset_key_strs();
        let map_identity = (self.map_entry_epoch as usize)
            .wrapping_mul(0x9E37_79B9)
            ^ (pri_k.as_ptr() as usize).rotate_left(7)
            ^ (sec_k.as_ptr() as usize).rotate_left(19);
        let ql_salt = if self.quest_log_playback.is_some() {
            (1u64 << 63)
                ^ (u64::from(self.quest_log_field.tint) << 58)
                ^ (u64::from(self.quest_log_field.tone) << 53)
                ^ (u64::from(self.quest_log_field.weather_darken) << 52)
        } else {
            0
        };
        let pal_cache_key = (map_identity as u64).wrapping_mul(0x517C_C1B7_2722_0A95)
            ^ ql_salt
            ^ (u64::from(self.field_weather) << 48)
            ^ (u64::from(self.field_gamma_index()) << 40)
            ^ (u64::from(target_tag) << 36)
            ^ (u64::from(bg_fade) << 28)
            ^ (u64::from(global_coeff) << 20)
            ^ (u64::from(global_target5[0]) << 12)
            ^ (u64::from(global_target5[1]) << 6)
            ^ u64::from(global_target5[2]);

        Some(GbaFieldView {
            map: &self.map,
            map_identity,
            cam_x,
            cam_y,
            pal_cache_key,
            game: self,
        })
    }

    pub(crate) fn current_map_ref(&self) -> &GameMap {
        &self.map
    }

    pub(crate) fn fill_gba_mode0_bg_palettes(&self, bg_palettes: &mut [[u16; 16]; 16]) {
        let (fade_target, bg_fade, _) = if let Some(arr) = &self.new_game_arrival {
            let (bg, obj) = arr.coefficients();
            (crate::fade::FadeColor::Black, bg, obj)
        } else {
            self.field_palette_fade()
        };
        let global_coeff =
            firered_data::platform::round_f32_i32(self.fade_level.clamp(0.0, 1.0) * 16.0) as u8;
        let (fr, fg, fbv) = self.fade_color;
        let global_target5 = [
            firered_data::platform::round_f32_i32(fr * 31.0),
            firered_data::platform::round_f32_i32(fg * 31.0),
            firered_data::platform::round_f32_i32(fbv * 31.0),
        ];
        for bank in 0..firered_data::NUM_PALETTES {
            let rgba_pal = self.field_tile_palette(&self.map, bank as u8);
            for idx in 0..16 {
                let mut c = rgba_pal[idx];
                if bg_fade != 0 {
                    c = crate::fade::blend_rgb(c, fade_target, bg_fade);
                }
                if global_coeff != 0 {
                    c.r = crate::fade::blend5(c.r, global_target5[0], global_coeff);
                    c.g = crate::fade::blend5(c.g, global_target5[1], global_coeff);
                    c.b = crate::fade::blend5(c.b, global_target5[2], global_coeff);
                }
                bg_palettes[bank][idx] = rgba_to_bgr555(c);
            }
        }
        if self.quest_log_playback.is_some() {
            let ql_pal = crate::quest_log_playback_render::palette();
            let expand = |q: u16| ((q << 3) | (q >> 2)) as u8;
            for (idx, raw) in ql_pal.into_iter().enumerate() {
                let mut c = Rgba::rgb(
                    expand(raw & 31),
                    expand((raw >> 5) & 31),
                    expand((raw >> 10) & 31),
                );
                if bg_fade != 0 {
                    c = crate::fade::blend_rgb(c, fade_target, bg_fade);
                }
                if global_coeff != 0 {
                    c.r = crate::fade::blend5(c.r, global_target5[0], global_coeff);
                    c.g = crate::fade::blend5(c.g, global_target5[1], global_coeff);
                    c.b = crate::fade::blend5(c.b, global_target5[2], global_coeff);
                }
                bg_palettes[15][idx] = rgba_to_bgr555(c);
            }
        }
    }

    pub(crate) fn gba_mode0_bg0_generation(&self) -> u64 {
        if self.quest_log_playback.is_some() {
            self.quest_log_field.graphics.visible_generation()
        } else {
            0
        }
    }

    pub(crate) fn fill_gba_mode0_bg0_overlay(
        &self,
        bg0_sb: &mut [u16; 1024],
        bg0_tiles_cb2: &mut [u16; 241 * 16],
    ) -> usize {
        if self.quest_log_playback.is_some() {
            self.quest_log_field.graphics.fill_mode0_bg0(bg0_sb, bg0_tiles_cb2)
        } else {
            0
        }
    }

    pub(crate) fn fill_gba_mode0_screenblocks(
        &self,
        cam_x: i32,
        cam_y: i32,
        bg1_sb: &mut [u16; 1024],
        bg2_sb: &mut [u16; 1024],
        bg3_sb: &mut [u16; 1024],
    ) {
        let tx0 = cam_x.div_euclid(8) - 2;
        let ty0 = cam_y.div_euclid(8) - 2;
        // Align to metatile (even 8x8 tile) coordinates:
        let mx0 = tx0.div_euclid(2);
        let my0 = ty0.div_euclid(2);
        let mx1 = (cam_x + SCREEN_W).div_euclid(16) + 1;
        let my1 = (cam_y + SCREEN_H).div_euclid(16) + 1;

        let (_, cur_sec) = self.map.tileset_key_strs();
        for my in my0..=my1 {
            for mx in mx0..=mx1 {
                let (src_map, lx, ly) = self.tile_source(mx, my);
                let diff_sec =
                    !core::ptr::eq(src_map, &self.map) && src_map.tileset_key_strs().1 != cur_sec;
                let block = src_map.block_at(lx, ly);
                let id = GameMap::block_metatile_id(block);
                let mut planes = if let Some(mt) = src_map.metatile(id) {
                    mt.layer.bg_entries(&mt.entries)
                } else {
                    [[0; 4]; 3]
                };
                if diff_sec {
                    for plane in &mut planes {
                        for entry in plane {
                            if (*entry & 0x03FF) >= firered_data::NUM_TILES_IN_PRIMARY {
                                *entry = 0;
                            }
                        }
                    }
                }
                for q in 0..4usize {
                    let tx = (mx * 2 + (q as i32 & 1)).rem_euclid(32) as usize;
                    let ty = (my * 2 + (q as i32 >> 1)).rem_euclid(32) as usize;
                    let sb_idx = ty * 32 + tx;
                    bg1_sb[sb_idx] = planes[0][q];
                    bg2_sb[sb_idx] = planes[1][q];
                    bg3_sb[sb_idx] = planes[2][q];
                }
            }
        }
    }

    pub(crate) fn collect_gba_mode0_sprites(
        &self,
        cam_x: i32,
        cam_y: i32,
        out: &mut Vec<GbaHwSprite>,
        canvas: &mut FrameBuffer,
        mut lookup_cached: impl FnMut(usize, u16, u16, u64) -> Option<[u16; 16]>,
    ) {
        out.clear();
        let mut next_obj_tile = 0u16;
        let (fade_target, _, obj_fade) = if let Some(arr) = &self.new_game_arrival {
            let (bg, obj) = arr.coefficients();
            (crate::fade::FadeColor::Black, bg, obj)
        } else {
            self.field_palette_fade()
        };
        let global_coeff =
            firered_data::platform::round_f32_i32(self.fade_level.clamp(0.0, 1.0) * 16.0) as u8;
        let (fr, fg, fbv) = self.fade_color;
        let global_target5 = [
            firered_data::platform::round_f32_i32(fr * 31.0),
            firered_data::platform::round_f32_i32(fg * 31.0),
            firered_data::platform::round_f32_i32(fbv * 31.0),
        ];

        let ql_salt = if self.quest_log_playback.is_some() {
            (1u64 << 63)
                ^ (u64::from(self.quest_log_field.tint) << 58)
                ^ (u64::from(self.quest_log_field.tone) << 53)
                ^ (u64::from(self.quest_log_field.weather_darken) << 52)
        } else {
            0
        };

        // 1. Emote bubbles (`FLDEFF_*_ICON` over Player/NPCs, priority 1):
        let vs_icons = self
            .vs_seeker_emotes
            .iter()
            .filter_map(|(identity, emote, t)| {
                self.field_effect_owner(*identity)
                    .map(|who| (who, *emote, *t))
            });
        for (who, emote, t) in self.npc_emote.iter().copied().chain(vs_icons) {
            let owner = match who {
                Some(i) => self
                    .npcs
                    .get(i)
                    .filter(|n| n.active)
                    .map(|n| (n.px + f32::from(n.sprite_x2), n.py + n.jump_z as f32)),
                None => Some((self.actor.px(), self.actor.py() + self.player_jump_z as f32)),
            };
            if let Some((px, py)) = owner {
                let frame_idx = emote.frame_at(t);
                if let Some(art) = firered_data::emotes::EmoteSheet::shared().frame(frame_idx) {
                    let sx = px as i32 - cam_x + MT / 2 - 8;
                    let sy = py as i32 - cam_y - 16 + firered_data::emotes::Emote::bounce_y_at(t);
                    if sx + 16 > 0 && sx < SCREEN_W && sy + 16 > 0 && sy < SCREEN_H {
                        let key = 0xE000_0000_0000_0000u64
                            | ((frame_idx as u64) << 16)
                            | (u64::from(obj_fade) << 8)
                            | u64::from(global_coeff);
                        let need_tiles = GbaSpriteDim::S16x16.tile_count_4bpp() as u16;
                        if next_obj_tile + need_tiles <= 1024 {
                            if let Some(palette) = lookup_cached(out.len(), next_obj_tile, need_tiles, key) {
                                out.push(GbaHwSprite {
                                    x: sx as i16,
                                    y: sy as i16,
                                    priority: 1,
                                    dim: GbaSpriteDim::S16x16,
                                    cache_key: key,
                                    palette,
                                    tiles_4bpp: Vec::new(),
                                });
                                next_obj_tile += need_tiles;
                                continue;
                            }
                            if let Some(sp) = quantize_rgba_sprite(
                                sx,
                                sy,
                                1,
                                GbaSpriteDim::S16x16,
                                key,
                                16,
                                16,
                                |x, y| {
                                    let o = (y * 16 + x) * 4;
                                    Rgba::new(art[o], art[o + 1], art[o + 2], art[o + 3])
                                },
                                fade_target,
                                obj_fade,
                                global_target5,
                                global_coeff,
                            ) {
                                out.push(sp);
                                next_obj_tile += need_tiles;
                            }
                        }
                    }
                }
            }
        }

        // 2. Field sprites in exact BPRE front-to-back OAM sort order:
        let player_hidden =
            self.player_script_hidden || self.warp_anim.as_ref().is_some_and(|w| w.player_hidden());
        let mut order = Vec::with_capacity(24);
        self.fill_field_sprite_order(cam_y, &mut order);
        let c_stride = canvas.width as usize;

        for &(_, _, _, _, sprite) in &order {
            if out.len() >= 60 {
                break;
            }
            if matches!(sprite, FieldSprite::Player) && player_hidden {
                continue;
            }
            let (bx0, by0, bx1, by1) = self.field_sprite_draw_bounds(sprite, cam_x, cam_y);
            if bx0 >= bx1 || by0 >= by1 {
                continue;
            }
            let priority = if !self.overlay_top {
                1
            } else {
                match sprite {
                    FieldSprite::Player => self.object_priority(ObjectSlotOwner::Player),
                    FieldSprite::Npc(i) => self.object_priority(ObjectSlotOwner::Npc(i)),
                    FieldSprite::Rustle(_) => 2,
                    FieldSprite::FlyBird => 1,
                    FieldSprite::Dust(i) => self.dust[i].priority,
                    FieldSprite::Shadow(i) => self.field_shadows[i].priority,
                    FieldSprite::Ground(i) => self.ground_sprites.sprites[i].priority,
                    FieldSprite::SsAnne(i) => self.ss_anne_sprites[i].priority(),
                }
            }
            .min(3);

            // Compute tight origin & dimensions for Player / NPC / Rustle / Dust / Shadow:
            let (sx, sy, dim, mut key) = match sprite {
                FieldSprite::Player
                    if !self.player_riding
                        && self.surf_blob.is_none()
                        && self.fly_flow.is_none()
                        && self.show_mon.is_none() =>
                {
                    let id = self.player_graphics_id();
                    let (pic, hflip) = self.player_frame();
                    let Some(sheet) = firered_data::object_pictures::ObjectPictures::shared()
                        .get(id, &self.vars, pic as u16)
                    else {
                        continue;
                    };
                    let (fw, fh) = sheet.frame_size();
                    let wx = self.actor.px()
                        + (MT as f32 - fw as f32) / 2.0
                        + f32::from(
                            self.quest_log_field.sprite_offset.0 + self.player_fishing_offset.0,
                        );
                    let wy = self.actor.py()
                        + (self.player_jump_z
                            + i32::from(self.player_sprite_y_offset)
                            + i32::from(
                                self.quest_log_field.sprite_offset.1 + self.player_fishing_offset.1,
                            )) as f32;
                    let sx = firered_data::platform::round_f32_i32(wx) - cam_x;
                    let sy = firered_data::platform::round_f32_i32(wy) - cam_y - sheet.lift();
                    let dim = GbaSpriteDim::pick(fw as u32, fh as u32);
                    let key = 0x1000_0000_0000_0000u64
                        | ((u64::from(id)) << 32)
                        | ((pic as u64) << 16)
                        | ((u64::from(hflip)) << 15)
                        | ((u64::from(self.player_animation.v_flip)) << 14)
                        | (u64::from(obj_fade) << 6)
                        | u64::from(global_coeff);
                    (sx, sy, dim, key)
                }
                FieldSprite::Npc(i) => {
                    let npc = &self.npcs[i];
                    if !npc.active || npc.sprite_invisible {
                        continue;
                    }
                    let w = (bx1 - bx0).min(64);
                    let h = (by1 - by0).min(64);
                    let dim = GbaSpriteDim::pick(w as u32, h as u32);
                    let edge_clipped =
                        bx0 == 0 || by0 == 0 || bx1 >= SCREEN_W as u32 || by1 >= SCREEN_H as u32;
                    // Render in sprite-local space around `(bx0, by0)`:
                    let (frame_id, hflip) = (npc.animation.image, npc.animation.h_flip);
                    let key = if edge_clipped {
                        0
                    } else {
                        0x2000_0000_0000_0000u64
                            | ((i as u64) << 36)
                            | ((u64::from(npc.graphics_id.unwrap_or(0xFF))) << 20)
                            | ((u64::from(frame_id)) << 12)
                            | ((u64::from(hflip)) << 11)
                            | ((npc.facing as u64) << 8)
                            | ((u64::from(npc.walking_to.is_some())) << 7)
                            | ((u64::from(npc.walk_parity)) << 6)
                            | ((u64::from(global_coeff ^ obj_fade)) & 0x3F)
                    };
                    (bx0 as i32, by0 as i32, dim, key)
                }
                FieldSprite::Rustle(i) => {
                    let Some(r) = self.grass_rustles.get(i) else { continue };
                    let sx = r.tx * MT - cam_x;
                    let sy = r.ty * MT - cam_y;
                    let pic = Self::grass_rustle_picture(r);
                    let key = 0x3000_0000_0000_0000u64
                        | ((pic as u64) << 16)
                        | (u64::from(obj_fade) << 8)
                        | u64::from(global_coeff);
                    (sx, sy, GbaSpriteDim::S16x16, key)
                }
                FieldSprite::Shadow(i) => {
                    let Some(s) = self.field_shadows.get(i) else { continue };
                    let (sw, sh, _) = firered_data::field_shadows::mask(s.info.size);
                    let sx = s.position.0 - sw as i32 / 2 - cam_x;
                    let sy = s.position.1 - sh as i32 / 2 - cam_y;
                    let dim = GbaSpriteDim::pick(sw as u32, sh as u32);
                    let key = 0x4000_0000_0000_0000u64
                        | ((u64::from(s.info.size)) << 16)
                        | (u64::from(obj_fade) << 8)
                        | u64::from(global_coeff);
                    (sx, sy, dim, key)
                }
                _ => {
                    let w = (bx1 - bx0).min(64);
                    let h = (by1 - by0).min(64);
                    let dim = GbaSpriteDim::pick(w, h);
                    // Dynamic/transient sprite (`cache_key = 0` forces fresh tile upload):
                    (bx0 as i32, by0 as i32, dim, 0)
                }
            };

            let (dw, dh) = dim.size_px();
            if sx + (dw as i32) <= 0 || sx >= SCREEN_W || sy + (dh as i32) <= 0 || sy >= SCREEN_H {
                continue;
            }
            let need_tiles = dim.tile_count_4bpp() as u16;
            if next_obj_tile + need_tiles > 1024 {
                break;
            }
            if key != 0 {
                key ^= ql_salt;
                if let Some(palette) = lookup_cached(out.len(), next_obj_tile, need_tiles, key) {
                    out.push(GbaHwSprite {
                        x: sx as i16,
                        y: sy as i16,
                        priority,
                        dim,
                        cache_key: key,
                        palette,
                        tiles_4bpp: Vec::new(),
                    });
                    next_obj_tile += need_tiles;
                    continue;
                }
            }
            canvas.fill_rect(0, 0, dw as u32, dh as u32, Rgba::new(0, 0, 0, 0));
            let local_cam_x = cam_x + sx;
            let local_cam_y = cam_y + sy;
            match sprite {
                FieldSprite::Player => self.draw_player(canvas, local_cam_x, local_cam_y),
                FieldSprite::Npc(i) => self.draw_npc(canvas, i, local_cam_x, local_cam_y),
                FieldSprite::Rustle(i) => {
                    if let Some(r) = self.grass_rustles.get(i) {
                        self.draw_rustle(canvas, r, local_cam_x, local_cam_y);
                    }
                }
                FieldSprite::Dust(i) => {
                    if let Some(d) = self.dust.get(i) {
                        self.draw_dust(canvas, d, local_cam_x, local_cam_y);
                    }
                }
                FieldSprite::Ground(i) => self.draw_ground_sprite(
                    canvas,
                    self.ground_sprites.sprites[i],
                    local_cam_x,
                    local_cam_y,
                ),
                FieldSprite::Shadow(i) => {
                    self.draw_field_shadow(canvas, &self.field_shadows[i], local_cam_x, local_cam_y)
                }
                FieldSprite::SsAnne(_) | FieldSprite::FlyBird => continue,
            }

            if let Some(sp) = quantize_rgba_sprite(
                sx,
                sy,
                priority,
                dim,
                key,
                dw,
                dh,
                |x, y| {
                    let o = (y * c_stride + x) * 4;
                    Rgba::new(
                        canvas.data[o],
                        canvas.data[o + 1],
                        canvas.data[o + 2],
                        canvas.data[o + 3],
                    )
                },
                fade_target,
                obj_fade,
                global_target5,
                global_coeff,
            ) {
                out.push(sp);
                next_obj_tile += need_tiles;
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn quantize_rgba_sprite(
    sx: i32,
    sy: i32,
    priority: u8,
    dim: GbaSpriteDim,
    cache_key: u64,
    w: usize,
    h: usize,
    pixel_at: impl Fn(usize, usize) -> Rgba,
    fade_target: crate::fade::FadeColor,
    obj_fade: u8,
    global_target5: [i32; 3],
    global_coeff: u8,
) -> Option<GbaHwSprite> {
    let mut palette = [0u16; 16];
    let mut pal_len = 1usize; // slot 0 = transparent
    let mut any_opaque = false;
    let tiles_x = w / 8;
    let tiles_y = h / 8;
    let mut tiles_4bpp = vec![0u16; tiles_x * tiles_y * 16];

    for ty in 0..tiles_y {
        for tx in 0..tiles_x {
            let mut indexed = [0u8; 64];
            for py in 0..8 {
                for px in 0..8 {
                    let mut c = pixel_at(tx * 8 + px, ty * 8 + py);
                    if c.a == 0 {
                        continue;
                    }
                    any_opaque = true;
                    if obj_fade != 0 {
                        c = crate::fade::blend_rgb(c, fade_target, obj_fade);
                    }
                    if global_coeff != 0 {
                        c.r = crate::fade::blend5(c.r, global_target5[0], global_coeff);
                        c.g = crate::fade::blend5(c.g, global_target5[1], global_coeff);
                        c.b = crate::fade::blend5(c.b, global_target5[2], global_coeff);
                    }
                    let bgr = rgba_to_bgr555(c);
                    let slot = if let Some(pos) = palette[1..pal_len].iter().position(|&p| p == bgr)
                    {
                        pos + 1
                    } else if pal_len < 16 {
                        let idx = pal_len;
                        palette[idx] = bgr;
                        pal_len += 1;
                        idx
                    } else {
                        // Nearest BGR555 fallback if >15 colors:
                        let mut best = 1usize;
                        let mut best_d = u32::MAX;
                        for cand in 1..16 {
                            let p = palette[cand];
                            let dr = i32::from(bgr & 31) - i32::from(p & 31);
                            let dg = i32::from((bgr >> 5) & 31) - i32::from((p >> 5) & 31);
                            let db = i32::from((bgr >> 10) & 31) - i32::from((p >> 10) & 31);
                            let d = (dr * dr + dg * dg + db * db) as u32;
                            if d < best_d {
                                best_d = d;
                                best = cand;
                            }
                        }
                        best
                    };
                    indexed[py * 8 + px] = slot as u8;
                }
            }
            let tile_idx = ty * tiles_x + tx;
            let dst: &mut [u16; 16] = (&mut tiles_4bpp[tile_idx * 16..(tile_idx + 1) * 16])
                .try_into()
                .unwrap();
            pack_tile_4bpp_u16(&indexed, dst);
        }
    }

    if !any_opaque {
        return None;
    }
    Some(GbaHwSprite {
        x: sx as i16,
        y: sy as i16,
        priority,
        dim,
        cache_key,
        palette,
        tiles_4bpp,
    })
}

#[cfg(test)]
mod gba_mode3_dialogue_tests {
    use super::*;

    #[test]
    fn gba_mode3_dialogue_keys_hit_and_match_full_render_in_oak_lab_scene() {
        let mut g = FireRedGame::new("PalletTown").unwrap();
        g.player_name = "RED".into();
        g.rival_name = "BLUE".into();
        g.story_flags.push("oak_intro_seen".into());
        g.story_flags.push("pika_intro_seen".into());
        g.teleport(12, 3);
        g.script_run = None;
        g.cutscene = None;
        g.dialogue = None;
        g.reset_map_name_popup();

        let mut fb_inc = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(240, 160),
            Rgba::BLACK,
        );
        let mut fb_ref = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(240, 160),
            Rgba::BLACK,
        );
        let mut last_static: Option<u64> = None;
        let mut last_underlay: Option<u64> = None;
        let mut was_mode3 = false;
        let mut pallet_mode3 = 0u32;
        let mut pallet_fast = 0u32;
        let mut lab_mode3 = 0u32;
        let mut lab_static = 0u32;
        let mut lab_inc = 0u32;
        let mut lab_full = 0u32;
        let mut miss_reasons: Vec<String> = Vec::new();

        for frame in 0..4000u32 {
            let mut input = InputState::new();
            if frame < 48 {
                input.press(GbButton::Up);
            } else if g.gba_field_view().is_none() && frame % 6 == 2 {
                input.press(GbButton::A);
            }
            g.update(&input);

            if g.map.name() == "PalletTown_ProfessorOaksLab"
                && g.actor.tile() == (6, 4)
                && g.script_run.is_none()
                && g.vars.get("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB") == 2
            {
                break;
            }

            if g.gba_field_view().is_some() {
                was_mode3 = false;
                last_static = None;
                last_underlay = None;
                continue;
            }
            if !was_mode3 {
                last_static = None;
                last_underlay = None;
            }
            let in_lab = g.map.name() == "PalletTown_ProfessorOaksLab";
            let in_pallet = g.map.name() == "PalletTown";

            let skey = g.static_mode3_frame_key();
            if was_mode3 && skey.is_some() && skey == last_static {
                if in_pallet {
                    pallet_mode3 += 1;
                    pallet_fast += 1;
                }
                if in_lab {
                    lab_mode3 += 1;
                    lab_static += 1;
                }
                g.draw(&mut fb_ref);
                assert_eq!(fb_inc.data, fb_ref.data, "static key pixel mismatch at f={frame} map={}", g.map.name());
                was_mode3 = true;
                continue;
            }
            let ukey = if was_mode3 {
                g.try_draw_mode3_incremental(&mut fb_inc, last_underlay)
            } else {
                None
            };
            if let Some(uk) = ukey {
                last_underlay = Some(uk);
                if in_pallet {
                    pallet_mode3 += 1;
                    pallet_fast += 1;
                }
                if in_lab {
                    lab_mode3 += 1;
                    lab_inc += 1;
                }
                g.draw(&mut fb_ref);
                assert_eq!(fb_inc.data, fb_ref.data, "incremental draw pixel mismatch at f={frame} map={}", g.map.name());
            } else {
                g.draw(&mut fb_inc);
                last_underlay = g.mode3_underlay_key();
                if in_pallet {
                    pallet_mode3 += 1;
                }
                if in_lab {
                    lab_mode3 += 1;
                    lab_full += 1;
                    if miss_reasons.len() < 8 {
                        miss_reasons.push(format!(
                            "f={frame} was_m3={was_mode3} skey={skey:?} ukey={last_underlay:?} help=({},{}) native_hid={} script_pres={} dlg={} warp={} sdoor={} fade={} ffade={:?} sf={:?} emote={:?} pic_pend={}",
                            g.help.in_help,
                            g.help.video_state,
                            g.native_field_message.hidden(),
                            g.script_field_display_present(),
                            g.dialogue.is_some(),
                            g.warp_anim.is_some(),
                            g.scene_door.is_some(),
                            g.fade_level,
                            g.field_fade_in,
                            g.screen_fade.is_some(),
                            g.npc_emote.is_some(),
                            g.field_pictures.has_pending_publication(),
                        ));
                    }
                }
            }
            last_static = skey;
            was_mode3 = true;
        }

        eprintln!(
            "[DIAG] pallet_mode3={pallet_mode3} pallet_fast={pallet_fast} lab_mode3={lab_mode3} lab_static={lab_static} lab_inc={lab_inc} lab_full={lab_full} misses={miss_reasons:?}"
        );
        assert!(
            lab_mode3 > 100 && (lab_static + lab_inc) * 10 >= lab_mode3 * 8,
            "expected >=80% fast Mode 3 frames in Oak Lab: pallet={pallet_fast}/{pallet_mode3} lab_static={lab_static} lab_inc={lab_inc} lab_full={lab_full} misses={miss_reasons:?}"
        );
    }
}
