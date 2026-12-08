use super::*;
use crate::gba_ppu::{
    GbaBattleView, GbaFieldView, GbaHwSprite, GbaMode0ScanlineFx, GbaOamSlotMeta, GbaRuntimeStatus,
    GbaSpriteDim, MODE0_BG0_MAX_TILES, bgr555_to_rgba, pack_tile_4bpp_u16, rgba_to_bgr555,
};

impl FireRedGame {
    /// Returns `Some(GbaBattleView)` when the current frame is owned by a single `Battle`
    /// that can render directly on the GBA Hardware `Mode 0` PPU (`0` full-screen redraws).
    pub fn gba_battle_view(&self) -> Option<GbaBattleView<'_>> {
        if self.help.in_help != 0
            || self.help.video_state != 0
            || self.native_fame_checker.is_some()
            || self.quest_log_playback.is_some()
            || self.studio_interface.is_some()
            || self.fly_loading()
            || self.flash_move_loading()
            || self.escalator_loading()
            || self.soft_reset_requested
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
            || self.warp_anim.is_some()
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
            || self.double_battle.is_some()
            || self.authored_credits.is_some()
            || self.credits.is_some()
            || self.trainer_intro.is_some()
        {
            return None;
        }
        let battle = self.battle.as_ref()?;
        if !battle.can_use_gba_mode0() {
            return None;
        }
        let global_fade = if self.fade_level <= 0.0 {
            None
        } else {
            let coeff =
                firered_data::platform::round_f32_i32(self.fade_level.clamp(0.0, 1.0) * 16.0) as u8;
            if coeff == 0 {
                None
            } else {
                let (fr, fg, fbv) = self.fade_color;
                Some((
                    [
                        firered_data::platform::round_f32_i32(fr * 31.0),
                        firered_data::platform::round_f32_i32(fg * 31.0),
                        firered_data::platform::round_f32_i32(fbv * 31.0),
                    ],
                    coeff,
                ))
            }
        };
        Some(GbaBattleView {
            battle,
            exit_fade: self.battle_exit_fade.as_ref().map(|e| &e.fade),
            global_fade,
        })
    }
    pub(crate) fn gba_mode3_hw_fade(&self) -> Option<(u64, bool, u8)> {
        if self.help.in_help != 0
            || self.help.video_state != 0
            || self.studio_interface.is_some()
            || self.quest_log_playback.is_some()
        {
            return None;
        }
        if self.fly_loading()
            || self.flash_move_loading()
            || self.escalator_loading()
            || self.soft_reset_requested
            || self.slot_machine_return.as_ref().is_some_and(|r| r.state < 4)
            || self.pokedex_return.as_ref().is_some_and(|r| r.state < 4)
            || self.trainer_card_return.as_ref().is_some_and(|r| r.state < 4)
        {
            return Some((0, false, 16));
        }
        if let Some(intro) = &self.intro {
            return intro.gba_mode3_hw_fade();
        }
        if let Some(fade) = &self.battle_exit_fade {
            if self.battle.is_some()
                && self.trainer_intro.is_none()
                && !self.battle_move_learning
                && self.evolution_scene.is_none()
                && self.caught_naming.is_none()
                && self.native_battle_reshow.is_none()
                && self.double_battle.is_none()
            {
                let red = u16::from(fade.fade.bg_reduction()) + u16::from(fade.fade.obj_reduction());
                let evy = if fade.fade.bg_reduction() >= 31 && fade.fade.obj_reduction() >= 31 {
                    16
                } else {
                    ((red + 2) / 4).min(15) as u8
                };
                return Some((0, false, evy));
            }
        }
        None
    }

    pub(crate) fn gba_mode3_hw_fade_underlay_key(&self) -> Option<u64> {
        if let Some(intro) = &self.intro {
            return intro.gba_mode3_hw_fade_underlay_key();
        }
        None
    }

    pub(crate) fn draw_gba_mode3_hw_fade_base(&mut self, fb: &mut FrameBuffer) {
        if let Some(intro) = &self.intro {
            intro.draw_gba_mode3_hw_fade_base(fb, &self.player_name, &self.rival_name);
            return;
        }
        if self.trainer_intro.is_none() {
            if let Some(b) = self.battle.as_mut() {
                b.draw(fb);
                return;
            }
        }
        self.draw(fb);
    }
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
            dialogue_open: self.dialogue.is_some()
                || self.script_field_display_present()
                || !self.native_field_message.hidden(),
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
        if let Some(entry) = &self.name_entry {
            return entry.static_mode3_frame_key(None);
        }
        if let Some(fade) = &self.battle_exit_fade {
            if self.battle.is_some()
                && fade.fade.bg_reduction() >= 31
                && fade.fade.obj_reduction() >= 31
            {
                return Some(0xBFF0_0000_0000_0000);
            }
        }
        if self.trainer_intro.is_none()
            && self.battle_exit_fade.is_none()
            && !self.battle_move_learning
            && self.evolution_scene.is_none()
            && self.caught_naming.is_none()
            && self.native_battle_reshow.is_none()
            && self.screen_fade.is_none()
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
        if let Some(entry) = &self.name_entry {
            return entry.mode3_underlay_key();
        }
        #[cfg(target_os = "none")]
        {
            if let Some(intro) = &self.encounter_intro {
                if intro.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES
                    && matches!(
                        intro.transition,
                        firered_data::battle_transition::Transition::ClockwiseWipe
                            | firered_data::battle_transition::Transition::GridSquares
                            | firered_data::battle_transition::Transition::Wave
                    )
                {
                    return Some(0xE700_0000_0000_0001);
                }
            }
            if let Some(intro) = &self.trainer_intro {
                if intro.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES
                    && (intro.trail.is_some()
                        || intro.angled.is_some()
                        || intro.grid.is_some()
                        || intro.big.is_some())
                {
                    return Some(0xE700_0000_0000_0002);
                }
            }
        }
        if self.trainer_intro.is_none()
            && self.battle_exit_fade.is_none()
            && !self.battle_move_learning
            && self.evolution_scene.is_none()
            && self.caught_naming.is_none()
            && self.native_battle_reshow.is_none()
            && self.screen_fade.is_none()
            && self.fade_level == 0.0
            && self.double_battle.is_none()
        {
            if let Some(b) = &self.battle {
                return b.mode3_underlay_key();
            }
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
        if let Some(entry) = &self.name_entry {
            return entry.try_draw_mode3_incremental(fb, prev_underlay_key);
        }
        #[cfg(target_os = "none")]
        {
            if prev_underlay_key == Some(0xE700_0000_0000_0001) {
                if let Some(intro) = &self.encounter_intro {
                    if intro.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES {
                        let handled = match intro.transition {
                            firered_data::battle_transition::Transition::ClockwiseWipe => {
                                if let Some(wipe) = &intro.wipe {
                                    clockwise_wipe(fb, wipe);
                                }
                                true
                            }
                            firered_data::battle_transition::Transition::GridSquares => {
                                if let Some(grid) = &intro.grid {
                                    grid_squares(fb, grid);
                                }
                                true
                            }
                            firered_data::battle_transition::Transition::Wave => {
                                if let Some(wave) = &intro.wave {
                                    wave_transition(fb, wave);
                                }
                                true
                            }
                            _ => false,
                        };
                        if handled {
                            self.apply_palette_fade(fb);
                            return Some(0xE700_0000_0000_0001);
                        }
                    }
                }
            }
            if prev_underlay_key == Some(0xE700_0000_0000_0002) {
                if let Some(intro) = &self.trainer_intro {
                    if intro.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES {
                        let mut handled = false;
                        if let Some(trail) = &intro.trail {
                            pokeballs_trail(fb, trail);
                            handled = true;
                        }
                        if let Some(angled) = &intro.angled {
                            angled_wipes(fb, angled);
                            handled = true;
                        }
                        if let Some(grid) = &intro.grid {
                            grid_squares(fb, grid);
                            handled = true;
                        }
                        if let Some(big) = &intro.big {
                            big_pokeball(fb, big);
                            handled = true;
                        }
                        if handled {
                            self.apply_palette_fade(fb);
                            return Some(0xE700_0000_0000_0002);
                        }
                    }
                }
            }
        }
        if self.trainer_intro.is_none()
            && self.battle_exit_fade.is_none()
            && !self.battle_move_learning
            && self.evolution_scene.is_none()
            && self.caught_naming.is_none()
            && self.native_battle_reshow.is_none()
            && self.screen_fade.is_none()
            && self.fade_level == 0.0
            && self.double_battle.is_none()
        {
            if let Some(b) = self.battle.as_mut() {
                return b.try_draw_mode3_incremental(fb, prev_underlay_key);
            }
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

    fn gba_start_menu_root_overlay_active(&self) -> bool {
        self.encounter_flute_message.is_none()
            && crate::studio_ui::start_menu().is_none()
            && self.menu.as_ref().is_some_and(|m| {
                matches!(m.state, crate::battle::MenuState::Root)
                    && m.menu_entry.is_none()
                    && m.field_summary_flow.is_none()
                    && m.fade_y() == 0
                    && !m.trainer_card_requested
                    && !m.pokedex_requested
            })
    }

    fn gba_save_dialog_overlay_active(&self) -> bool {
        self.save_dialog.is_some() && !self.pointer_controls_enabled()
    }

    fn gba_npc_uses_shared_gfx_cache(&self, npc: &Npc) -> bool {
        npc.graphics_id.is_some()
            && self.custom_npc_sheet(npc).is_none()
            && npc.script != "BirthIsland_Exterior_EventScript_Triangle"
    }

    pub fn can_use_gba_field_mode0(&self) -> bool {
        !(self.studio_interface.is_some()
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
            || (self.battle.is_some() && self.trainer_intro.is_none())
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
            || (self.menu.is_some() && !self.gba_start_menu_root_overlay_active())
            || (self.save_dialog.is_some() && !self.gba_save_dialog_overlay_active())
            || self.field_pictures.has_studio_fallback()
            || self.script_list_menu.input_active(&self.native_field_tasks)
            || self.dialogue.as_ref().is_some_and(|d| {
                d.box_landed()
                    && (crate::studio_ui::dialogue(self.msg_signpost).is_some()
                        || d.choice.as_ref().is_some_and(|c| c.len() > 2))
            })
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
                    )
            }))
    }

    pub fn gba_field_map(&self) -> Option<&GameMap> {
        self.can_use_gba_field_mode0().then_some(&self.map)
    }

    /// Returns `Some(GbaFieldView)` when the current frame is pure Overworld Field
    /// suitable for zero-framebuffer GBA Mode 0 hardware PPU presentation.
    pub fn gba_field_view(&self) -> Option<GbaFieldView<'_>> {
        if !self.can_use_gba_field_mode0() {
            return None;
        }

        let mut win0_x = match &self.warp_anim {
            Some(WarpAnim {
                kind: WarpKind::DefaultExit {
                    door: true,
                    wipe_frame,
                    ..
                },
                ..
            }) => barn_door_wipe_edges(*wipe_frame)
                .map(|(l, r)| (l.min(SCREEN_W as u32) as u8, r.min(SCREEN_W as u32) as u8)),
            _ => None,
        };
        if self.trainer_intro.as_ref().is_some_and(|i| i.faded) {
            win0_x = Some((0, 0));
        }

        let mut mosaic = 0u8;
        let mut bld: Option<(u16, u16, u16)> = None;
        let mut has_scanline_fx = false;
        let mut white_bars_white_pal = false;

        if let Some(intro) = self
            .encounter_intro
            .as_ref()
            .filter(|i| i.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES)
        {
            use firered_data::battle_transition::Transition as T;
            match intro.transition {
                T::Slice | T::ClockwiseWipe | T::Wave | T::Ripple => {
                    has_scanline_fx = true;
                }
                T::WhiteBarsFade => {
                    if let Some(bars) = &intro.bars {
                        if bars.phase() < 3 {
                            bld = Some((0x00BF, 0, 0));
                            has_scanline_fx = true;
                        } else {
                            white_bars_white_pal = true;
                            bld = Some((0x00FF, 0, u16::from(bars.darkness())));
                        }
                    }
                }
                T::Blur => {
                    if let Some(blur) = &intro.blur {
                        mosaic = blur.mosaic().saturating_sub(1).clamp(0, 15) as u8;
                    }
                }
                _ => {}
            }
        } else if let Some(intro) = self
            .trainer_intro
            .as_ref()
            .filter(|i| i.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES && !i.faded)
        {
            if intro.angled.is_some()
                || intro.shuffle.is_some()
                || intro.swirl.is_some()
                || intro.ripple.is_some()
            {
                has_scanline_fx = true;
            }
            if let Some(blur) = &intro.blur {
                mosaic = blur.mosaic().saturating_sub(1).clamp(0, 15) as u8;
            }
            if let Some(big) = &intro.big {
                let (eva, evb) = big.alpha();
                let alpha = (eva.clamp(0, 16) as u16) | ((evb.clamp(0, 16) as u16) << 8);
                bld = Some((0x3F41, alpha, 0));
                has_scanline_fx = true;
            }
        }

        let popup_sole_bg0 = self.gba_popup_owns_bg0_exclusively();
        let bg0_vofs = if popup_sole_bg0 {
            let sy = self
                .native_field_tasks
                .map_name_popup
                .as_ref()
                .map_or(0, |p| p.screen_y());
            ((-sy) & 0xFF) as u16
        } else {
            0
        };

        let door_salt: u32 = match self.active_gba_door_anim() {
            Some((dx, dy, img, _)) => {
                0x8000_0000
                    ^ (((dx as u32) & 0x3FF) << 16)
                    ^ (((dy as u32) & 0x3FF) << 6)
                    ^ ((img as u32) & 0x3F)
            }
            None => 0,
        };

        let (shake_x, shake_y) = self.field_shake.pan();
        let cam_x = firered_data::platform::round_f32_i32(self.camera.position.x) + shake_x;
        let cam_y = firered_data::platform::round_f32_i32(self.camera.position.y)
            + shake_y
            + i32::from(self.fall_camera_pan);

        let (fade_target, bg_fade, obj_fade) = if white_bars_white_pal {
            (crate::fade::FadeColor::White, 16, 16)
        } else if let Some(arr) = &self.new_game_arrival {
            let (bg, obj) = arr.coefficients();
            (crate::fade::FadeColor::Black, bg, obj)
        } else {
            self.field_palette_fade()
        };
        let (global_coeff, global_target5) = if self.fade_level <= 0.0 {
            (0u8, [0u8, 0u8, 0u8])
        } else {
            let gc =
                firered_data::platform::round_f32_i32(self.fade_level.clamp(0.0, 1.0) * 16.0) as u8;
            let (fr, fg, fbv) = self.fade_color;
            (
                gc,
                [
                    firered_data::platform::round_f32_i32(fr * 31.0) as u8,
                    firered_data::platform::round_f32_i32(fg * 31.0) as u8,
                    firered_data::platform::round_f32_i32(fbv * 31.0) as u8,
                ],
            )
        };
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
        let uses_ql_pal = self.quest_log_playback.is_some() || self.gba_native_field_message_uses_ql_pal();
        let unfaded_pal_cache_key = ((map_identity as u64).wrapping_mul(0x517C_C1B7_2722_0A95)
            ^ ql_salt
            ^ (u64::from(uses_ql_pal) << 51)
            ^ (u64::from(self.field_weather) << 48)
            ^ (u64::from(self.field_gamma_index()) << 40))
            .max(1);
        let pal_cache_key = unfaded_pal_cache_key
            ^ (u64::from(target_tag) << 36)
            ^ (u64::from(bg_fade) << 28)
            ^ (u64::from(global_coeff) << 20)
            ^ (u64::from(global_target5[0]) << 12)
            ^ (u64::from(global_target5[1]) << 6)
            ^ u64::from(global_target5[2]);

        let sprites_geom_key =
            self.compute_gba_mode0_sprites_geom_key(cam_x, cam_y, ql_salt) ^ (u64::from(door_salt) << 19);
        let obj_fade_salt = (u64::from(target_tag) << 24)
            ^ (u64::from(obj_fade) << 16)
            ^ (u64::from(global_coeff) << 8)
            ^ u64::from(
                global_target5[0]
                    ^ global_target5[1].rotate_left(2)
                    ^ global_target5[2].rotate_left(4),
            );
        let sprites_cache_key = sprites_geom_key ^ obj_fade_salt.wrapping_mul(0x9E37_79B9_7F4A_7C15);

        Some(GbaFieldView {
            map: &self.map,
            map_identity,
            block_epoch: self.map.block_epoch() ^ door_salt,
            cam_x,
            cam_y,
            bg0_vofs,
            mosaic,
            bld,
            has_scanline_fx,
            unfaded_pal_cache_key,
            pal_cache_key,
            ql_salt,
            door_salt,
            sprites_geom_key,
            sprites_cache_key,
            win0_x,
            game: self,
        })
    }

    fn gba_popup_owns_bg0_exclusively(&self) -> bool {
        self.native_field_tasks
            .map_name_popup
            .as_ref()
            .is_some_and(|p| p.visible)
            && self.quest_log_playback.is_none()
            && !self.dialogue.as_ref().is_some_and(|d| d.box_landed())
            && !self.gba_native_field_message_visible()
            && !self.field_pictures.has_visible_window()
            && !self
                .encounter_intro
                .as_ref()
                .is_some_and(|i| i.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES && i.grid.is_some())
            && !self.trainer_intro.as_ref().is_some_and(|i| {
                i.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES
                    && (i.trail.is_some() || i.grid.is_some() || i.big.is_some())
            })
    }

    pub(crate) fn fill_gba_mode0_scanline_fx(
        &self,
        cam_x: i32,
        cam_y: i32,
        fx: &mut GbaMode0ScanlineFx,
    ) {
        fx.dma0_mode = 0;
        fx.dma3_mode = 0;
        let base_h = (cam_x & 0xFF) as u16;
        let base_v = (cam_y & 0xFF) as u16;

        if let Some(intro) = self
            .encounter_intro
            .as_ref()
            .filter(|i| i.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES)
        {
            use firered_data::battle_transition::Transition as T;
            match intro.transition {
                T::Slice => {
                    let x = intro.slice.effect_x.clamp(0, SCREEN_W as i32);
                    let r0 = intro.slice.row0_window(SCREEN_W as i32).clamp(0, SCREEN_W as i32) as u16;
                    fx.dma0_mode = 1;
                    fx.dma3_mode = 1;
                    fx.dma0_table[0] = r0;
                    let h0 = ((cam_x + x) & 0xFF) as u16;
                    fx.bg_ofs[0] = [h0, base_v, h0, base_v, h0, base_v];
                    let odd_win = ((x as u16) << 8) | (SCREEN_W as u16);
                    let even_win = (SCREEN_W as i32 - x).max(0) as u16;
                    let odd_h = ((cam_x - x) & 0xFF) as u16;
                    let even_h = ((cam_x + x) & 0xFF) as u16;
                    for y in 1..SCREEN_H as usize {
                        if (y & 1) != 0 {
                            fx.dma0_table[y] = odd_win;
                            fx.bg_ofs[y] = [odd_h, base_v, odd_h, base_v, odd_h, base_v];
                        } else {
                            fx.dma0_table[y] = even_win;
                            fx.bg_ofs[y] = [even_h, base_v, even_h, base_v, even_h, base_v];
                        }
                    }
                }
                T::ClockwiseWipe => {
                    if let Some(wipe) = &intro.wipe {
                        fx.dma0_mode = 2; // Inverted: hide inside WIN0 (`black_span`), show outside!
                        for y in 0..SCREEN_H as usize {
                            fx.dma0_table[y] = match wipe.black_span(y) {
                                Some((x1, x2)) => {
                                    let a = x1.clamp(0, SCREEN_W as i32) as u16;
                                    let b = x2.clamp(0, SCREEN_W as i32) as u16;
                                    (a << 8) | b
                                }
                                None => 0,
                            };
                        }
                    }
                }
                T::Wave => {
                    if let Some(wave) = &intro.wave {
                        fx.dma0_mode = 1;
                        for y in 0..SCREEN_H as usize {
                            fx.dma0_table[y] = match wave.visible(y) {
                                Some((x1, x2)) => {
                                    let a = x1.clamp(0, SCREEN_W as i32) as u16;
                                    let b = x2.clamp(0, SCREEN_W as i32) as u16;
                                    (a << 8) | b
                                }
                                None => 0,
                            };
                        }
                    }
                }
                T::WhiteBarsFade => {
                    if let Some(bars) = &intro.bars {
                        if bars.phase() < 3 {
                            fx.dma0_mode = 3; // `REG_BLDY`
                            for y in 0..SCREEN_H as usize {
                                fx.dma0_table[y] = u16::from(bars.lighten(y));
                            }
                        }
                    }
                }
                T::Ripple => {
                    if let Some(ripple) = &intro.ripple {
                        fx.dma3_mode = 1;
                        for y in 0..SCREEN_H as usize {
                            let v = ((cam_y + ripple.offset(y)) & 0xFF) as u16;
                            fx.bg_ofs[y] = [base_h, v, base_h, v, base_h, v];
                        }
                    }
                }
                _ => {}
            }
        } else if let Some(intro) = self
            .trainer_intro
            .as_ref()
            .filter(|i| i.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES && !i.faded)
        {
            if let Some(wipes) = &intro.angled {
                fx.dma0_mode = 1;
                for y in 0..SCREEN_H as usize {
                    fx.dma0_table[y] = match wipes.visible(y) {
                        Some((x1, x2)) => {
                            let a = x1.clamp(0, SCREEN_W as i32) as u16;
                            let b = x2.clamp(0, SCREEN_W as i32) as u16;
                            (a << 8) | b
                        }
                        None => 0,
                    };
                }
            } else if let Some(swirl) = &intro.swirl {
                fx.dma0_mode = 1;
                fx.dma3_mode = 1;
                for y in 0..SCREEN_H as usize {
                    let s = swirl.offset(y);
                    let h = ((cam_x - s) & 0xFF) as u16;
                    let a = s.clamp(0, SCREEN_W as i32) as u16;
                    let b = (SCREEN_W as i32 + s).clamp(0, SCREEN_W as i32) as u16;
                    fx.dma0_table[y] = if a < b { (a << 8) | b } else { 0 };
                    fx.bg_ofs[y] = [h, base_v, h, base_v, h, base_v];
                }
            } else if let Some(ripple) = &intro.ripple {
                fx.dma3_mode = 1;
                for y in 0..SCREEN_H as usize {
                    let v = ((cam_y + ripple.offset(y)) & 0xFF) as u16;
                    fx.bg_ofs[y] = [base_h, v, base_h, v, base_h, v];
                }
            } else if let Some(shuffle) = &intro.shuffle {
                fx.dma3_mode = 1;
                for y in 0..SCREEN_H as usize {
                    let v = ((cam_y + shuffle.offset(y)) & 0xFF) as u16;
                    fx.bg_ofs[y] = [base_h, v, base_h, v, base_h, v];
                }
            } else if let Some(big) = &intro.big {
                fx.dma3_mode = 2; // `REG_BG0HOFS`
                for y in 0..SCREEN_H as usize {
                    fx.bg0_hofs[y] = ((-big.weave_shift(y)) & 0xFF) as u16;
                }
                fx.bg0_hofs[160] = fx.bg0_hofs[159];
                if big.masking() {
                    fx.dma0_mode = 1;
                    for y in 0..SCREEN_H as usize {
                        fx.dma0_table[y] = match big.circle_visible(y) {
                            Some((x1, x2)) => {
                                let a = x1.clamp(0, SCREEN_W as i32) as u16;
                                let b = x2.clamp(0, SCREEN_W as i32) as u16;
                                (a << 8) | b
                            }
                            None => 0,
                        };
                    }
                }
            }
        }
        fx.dma0_table[160] = fx.dma0_table[159];
        fx.bg_ofs[160] = fx.bg_ofs[159];
    }

    fn active_gba_door_anim(&self) -> Option<(i32, i32, usize, &firered_data::DoorAnim)> {
        self.warp_anim
            .as_ref()
            .and_then(|w| door_anim_frame(Some(w)))
            .or_else(|| self.scene_door.as_ref().and_then(scene_door_frame))
            .and_then(|(dx, dy, img)| {
                let block = self.map.block_at(dx, dy);
                let metatile = GameMap::block_metatile_id(block);
                self.map.door_anim(metatile).map(|sheet| (dx, dy, img, sheet))
            })
    }

    #[cfg_attr(
        all(target_os = "none", target_arch = "arm"),
        instruction_set(arm::a32)
    )]
    pub(crate) fn compute_gba_mode0_sprites_gfx_key(
        &self,
        cam_x: i32,
        cam_y: i32,
        ql_salt: u64,
        door_salt: u32,
    ) -> u64 {
        if door_salt != 0
            || self.player_riding
            || !self.vs_seeker_emotes.is_empty()
            || self.grass_rustles.len() > 32
            || self.field_shadows.len() > 32
            || !self.dust.is_empty()
            || !self.ground_sprites.sprites.is_empty()
            || !self.ss_anne_sprites.is_empty()
            || self.surf_blob.is_some()
            || self.fly_flow.is_some()
            || self.show_mon.is_some()
            || self
                .trainer_intro
                .as_ref()
                .is_some_and(|i| i.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES && !i.faded && i.trail.is_some())
        {
            return 0;
        }
        let mut h = 0x5A17_F000_0000_0001u64
            ^ ql_salt
            ^ (u64::from(self.overlay_top) << 62);
        for (ri, r) in self.grass_rustles.iter().enumerate() {
            let sx = r.tx * MT - cam_x;
            let sy = r.ty * MT - cam_y;
            if sx + 16 > 0 && sx < SCREEN_W && sy + 16 > 0 && sy < SCREEN_H {
                h = h.rotate_left(5)
                    ^ 0x3333_0000_0000_0000
                    ^ ((ri as u64) << 16)
                    ^ (Self::grass_rustle_picture(r) as u64);
            }
        }
        for (si, s) in self.field_shadows.iter().enumerate() {
            let (sw, sh, _) = firered_data::field_shadows::mask(s.info.size);
            let sx = s.position.0 - sw as i32 / 2 - cam_x;
            let sy = s.position.1 - sh as i32 / 2 - cam_y;
            if sx + sw as i32 > 0 && sx < SCREEN_W && sy + sh as i32 > 0 && sy < SCREEN_H {
                h = h.rotate_left(5)
                    ^ 0x4444_0000_0000_0000
                    ^ ((si as u64) << 16)
                    ^ ((u64::from(s.info.size)) << 4)
                    ^ u64::from(s.priority & 3);
            }
        }
        if self.field_pictures.has_visible_sprite() {
            h ^= self.field_pictures.gba_static_key().rotate_left(19);
        }
        if let Some((who, emote, t)) = self.npc_emote {
            let owner_vis = match who {
                Some(i) => self
                    .npcs
                    .get(i)
                    .filter(|n| n.active)
                    .map(|n| (n.px + f32::from(n.sprite_x2), n.py + n.jump_z as f32)),
                None => Some((self.actor.px(), self.actor.py() + self.player_jump_z as f32)),
            };
            if let Some((px, py)) = owner_vis {
                let sx = px as i32 - cam_x + MT / 2 - 8;
                let sy = py as i32 - cam_y - 16 + firered_data::emotes::Emote::bounce_y_at(t);
                if sx + 16 > 0 && sx < SCREEN_W && sy + 16 > 0 && sy < SCREEN_H {
                    h ^= 0xE107_0000_0000_0000
                        ^ ((who.unwrap_or(0xFF) as u64) << 16)
                        ^ (emote.frame_at(t) as u64);
                }
            }
        }
        let player_hidden =
            self.player_script_hidden || self.warp_anim.as_ref().is_some_and(|w| w.player_hidden());
        if !player_hidden {
            let (ux, uy, uw, uh) = self.field_sprite_unclamped_rect(FieldSprite::Player, cam_x, cam_y);
            if uw > 0 && uh > 0 && ux + uw > 0 && ux < SCREEN_W && uy + uh > 0 && uy < SCREEN_H {
                if uw > 64 || uh > 64 {
                    return 0;
                }
                let (p_pic, p_flip) = self.player_frame();
                h = h.rotate_left(11)
                    ^ 0x1111_0000_0000_0000
                    ^ ((u64::from(self.player_graphics_id())) << 18)
                    ^ ((p_pic as u64) << 8)
                    ^ (u64::from(p_flip) << 7)
                    ^ (u64::from(self.player_animation.v_flip) << 6)
                    ^ (u64::from(self.object_priority(ObjectSlotOwner::Player) & 3) << 2);
            }
        }
        let mut npc_slot_idx = [u8::MAX; 64];
        for (slot, owner) in self.object_slots.iter().enumerate() {
            if let Some(ObjectSlotOwner::Npc(i)) = *owner {
                if i < 64 && npc_slot_idx[i] == u8::MAX {
                    npc_slot_idx[i] = slot as u8;
                }
            }
        }
        for (i, n) in self.npcs.iter().enumerate() {
            if !n.active || n.hidden || n.sprite_invisible {
                continue;
            }
            let (ux, uy, uw, uh) = self.field_sprite_unclamped_rect(FieldSprite::Npc(i), cam_x, cam_y);
            if uw <= 0 || uh <= 0 || ux + uw <= 0 || ux >= SCREEN_W || uy + uh <= 0 || uy >= SCREEN_H {
                continue;
            }
            if uw > 64 || uh > 64 {
                return 0;
            }
            let (sub_mode, prio) = if i < 64 && (npc_slot_idx[i] as usize) < self.object_slots.len()
            {
                let s = npc_slot_idx[i] as usize;
                let sm = self.object_subsprite_modes[s];
                let pr = self.fixed_sprite_priorities[s]
                    .map_or_else(|| Self::render_priority(n.elevation.as_ref()), |f| f.priority);
                (sm, pr)
            } else {
                (
                    self.object_subsprite_mode(ObjectSlotOwner::Npc(i)),
                    self.object_priority(ObjectSlotOwner::Npc(i)),
                )
            };
            let extra_bits = if self.gba_npc_uses_shared_gfx_cache(n) {
                0u64
            } else {
                ((n.facing as u64 & 3) << 7)
                    | (u64::from(n.walking_to.is_some()) << 6)
                    | (u64::from(n.walk_parity) << 5)
                    | ((n.bow.unwrap_or(0xFFFF) as u64) << 48)
            };
            h = h.rotate_left(7)
                ^ ((i as u64 + 1).wrapping_mul(0x9E37_79B9))
                ^ ((uw as u64 & 0x7F) << 33)
                ^ ((uh as u64 & 0x7F) << 26)
                ^ ((u64::from(n.graphics_id.unwrap_or(0xFF))) << 18)
                ^ ((u64::from(n.animation.image)) << 11)
                ^ (u64::from(n.animation.h_flip) << 10)
                ^ (u64::from(n.animation.v_flip) << 9)
                ^ extra_bits
                ^ (u64::from(prio & 3) << 3)
                ^ u64::from(sub_mode & 0x7);
        }
        h.max(1)
    }

    #[inline]
    fn gba_oam_neg_y(top: i32) -> i32 {
        let y = top & 255;
        -(if y >= 160 { y - 256 } else { y })
    }

    #[inline]
    fn gba_is_contiguous_vertical_subsprites(
        parts: &[firered_data::object_subsprites::Part],
        dw: usize,
        dh: usize,
    ) -> bool {
        if parts.is_empty() || dw == 0 || dh == 0 || (dw & 7) != 0 || (dh & 7) != 0 {
            return false;
        }
        let exp_x = -((dw as i32) / 2);
        let mut cur_y = -((dh as i32) / 2);
        let mut cur_tile = 0u16;
        for p in parts {
            if i32::from(p.x) != exp_x
                || i32::from(p.y) != cur_y
                || usize::from(p.width) != dw
                || (p.height & 7) != 0
                || p.tile_offset != cur_tile
            {
                return false;
            }
            cur_y += i32::from(p.height);
            cur_tile = cur_tile.saturating_add((p.width / 8) * (p.height / 8));
        }
        cur_y == (dh as i32) / 2
    }

    #[cfg_attr(
        all(target_os = "none", target_arch = "arm"),
        instruction_set(arm::a32)
    )]
    pub(crate) fn try_update_gba_mode0_oam_positions(
        &self,
        cam_x: i32,
        cam_y: i32,
        slots: &mut [GbaOamSlotMeta],
        staged_oam: &mut [u16; 512],
        perm_out: &mut Option<[u8; 64]>,
    ) -> bool {
        *perm_out = None;
        let n_slots = slots.len();
        if n_slots == 0 || n_slots > 64 {
            return false;
        }
        let mut npc_slot_idx = [u8::MAX; 64];
        let mut player_slot_idx = u8::MAX;
        for (slot, owner) in self.object_slots.iter().enumerate() {
            match *owner {
                Some(ObjectSlotOwner::Player) if player_slot_idx == u8::MAX => {
                    player_slot_idx = slot as u8;
                }
                Some(ObjectSlotOwner::Npc(i)) if i < 64 && npc_slot_idx[i] == u8::MAX => {
                    npc_slot_idx[i] = slot as u8;
                }
                _ => {}
            }
        }
        let mut coords = [(0i32, 0i32); 64];
        let mut ranks = [((0u8, 0i32, 0i32, 0usize), 0usize); 64];
        let mut need_reorder = false;

        for (slot_idx, meta) in slots.iter().enumerate() {
            let Some(expected_dim) = meta.dim else {
                return false;
            };
            let (dw, dh) = expected_dim.size_px();
            let (sx, sy, eff_prio, rank) = if meta.owner_id == u16::MAX {
                let player_hidden = self.player_script_hidden
                    || self.warp_anim.as_ref().is_some_and(|w| w.player_hidden());
                if player_hidden {
                    return false;
                }
                let id = self.player_graphics_id();
                let (pic, _) = self.player_frame();
                let Some(sheet) = firered_data::object_pictures::ObjectPictures::shared()
                    .get(id, &self.vars, pic as u16)
                else {
                    return false;
                };
                let (fw, fh) = sheet.frame_size();
                if GbaSpriteDim::pick(fw as u32, fh as u32) != expected_dim {
                    return false;
                }
                let dx = (MT - fw as i32) / 2
                    + i32::from(
                        self.quest_log_field.sprite_offset.0 + self.player_fishing_offset.0,
                    );
                let dy = self.player_jump_z
                    + i32::from(self.player_sprite_y_offset)
                    + i32::from(
                        self.quest_log_field.sprite_offset.1 + self.player_fishing_offset.1,
                    );
                let sx = firered_data::platform::round_f32_i32(self.actor.px()) + dx - cam_x;
                let sy = firered_data::platform::round_f32_i32(self.actor.py()) + dy - cam_y - sheet.lift();
                let raw_prio = if (player_slot_idx as usize) < self.object_slots.len() {
                    self.fixed_sprite_priorities[player_slot_idx as usize].map_or_else(
                        || Self::render_priority(self.player_elevation.as_ref()),
                        |f| f.priority,
                    )
                } else {
                    self.object_priority(ObjectSlotOwner::Player)
                };
                let sp_id = if (player_slot_idx as usize) < self.object_slots.len() {
                    self.object_sprite_ids[player_slot_idx as usize].map_or(64, usize::from)
                } else {
                    64
                };
                let py = firered_data::platform::round_f32_i32(self.actor.py())
                    + i32::from(self.player_sprite_y_offset);
                let rank = (
                    raw_prio,
                    self.object_subpriority(ObjectSlotOwner::Player, py, cam_y) & 255,
                    Self::gba_oam_neg_y(py + self.player_jump_z - MT - cam_y),
                    sp_id,
                );
                let eff_prio = (if !self.overlay_top { 1 } else { raw_prio }).min(3);
                (sx, sy, eff_prio, rank)
            } else if meta.owner_id == 0xFFF0 || meta.owner_id == 0xFFF1 {
                if expected_dim != GbaSpriteDim::S64x64 {
                    return false;
                }
                let Some((sx, sy)) = self
                    .field_pictures
                    .visible_sprite_screen_pos((meta.owner_id & 1) as usize)
                else {
                    return false;
                };
                (sx, sy, 0, (0, i32::MIN, i32::MIN, slot_idx))
            } else if meta.owner_id == 0xFFFD {
                if expected_dim != GbaSpriteDim::S16x16 || !self.vs_seeker_emotes.is_empty() {
                    return false;
                }
                let Some((who, _, t)) = self.npc_emote else {
                    return false;
                };
                let owner_pos = match who {
                    Some(i) => self
                        .npcs
                        .get(i)
                        .filter(|n| n.active)
                        .map(|n| (n.px + f32::from(n.sprite_x2), n.py + n.jump_z as f32)),
                    None => Some((self.actor.px(), self.actor.py() + self.player_jump_z as f32)),
                };
                let Some((px, py)) = owner_pos else {
                    return false;
                };
                let sx = px as i32 - cam_x + MT / 2 - 8;
                let sy = py as i32 - cam_y - 16 + firered_data::emotes::Emote::bounce_y_at(t);
                (sx, sy, 1, (0, i32::MIN + 1, i32::MIN + 1, slot_idx))
            } else if (meta.owner_id & 0xFF00) == 0xFE00 {
                let ri = (meta.owner_id & 0x00FF) as usize;
                let Some(r) = self.grass_rustles.get(ri) else {
                    return false;
                };
                if expected_dim != GbaSpriteDim::S16x16 {
                    return false;
                }
                let sx = r.tx * MT - cam_x;
                let sy = r.ty * MT - cam_y;
                let eff_prio = if !self.overlay_top { 1 } else { 2 };
                let rank = (
                    2u8,
                    self.field_rustle_rank(r, cam_y) & 255,
                    Self::gba_oam_neg_y(sy),
                    usize::from(r.sprite_id),
                );
                (sx, sy, eff_prio, rank)
            } else if (meta.owner_id & 0xFF00) == 0xFD00 {
                let si = (meta.owner_id & 0x00FF) as usize;
                let Some(s) = self.field_shadows.get(si) else {
                    return false;
                };
                let (sw, sh, _) = firered_data::field_shadows::mask(s.info.size);
                if GbaSpriteDim::pick(sw as u32, sh as u32) != expected_dim {
                    return false;
                }
                let sx = s.position.0 - sw as i32 / 2 - cam_x;
                let sy = s.position.1 - sh as i32 / 2 - cam_y;
                let raw_prio = s.priority.min(3);
                let eff_prio = if !self.overlay_top { 1 } else { raw_prio };
                let rank = (
                    raw_prio,
                    0x94i32,
                    Self::gba_oam_neg_y(sy),
                    usize::from(s.sprite_id),
                );
                (sx, sy, eff_prio, rank)
            } else if meta.owner_id < 0xFD00 {
                let i = meta.owner_id as usize;
                let Some(npc) = self.npcs.get(i) else {
                    return false;
                };
                if !npc.active || npc.hidden || npc.sprite_invisible {
                    return false;
                }
                let (ux, uy, uw, uh) =
                    self.field_sprite_unclamped_rect(FieldSprite::Npc(i), cam_x, cam_y);
                if uw <= 0
                    || uh <= 0
                    || uw > 64
                    || uh > 64
                    || ux + uw <= 0
                    || ux >= SCREEN_W
                    || uy + uh <= 0
                    || uy >= SCREEN_H
                    || GbaSpriteDim::pick(uw as u32, uh as u32) != expected_dim
                {
                    return false;
                }
                let owner = ObjectSlotOwner::Npc(i);
                let (raw_prio, sp_id) =
                    if i < 64 && (npc_slot_idx[i] as usize) < self.object_slots.len() {
                        let s = npc_slot_idx[i] as usize;
                        let pr = self.fixed_sprite_priorities[s].map_or_else(
                            || Self::render_priority(npc.elevation.as_ref()),
                            |f| f.priority,
                        );
                        let sid = self.object_sprite_ids[s].map_or(64, usize::from);
                        (pr, sid)
                    } else {
                        (
                            self.object_priority(owner),
                            self.object_sprite_id(owner).map_or(64, usize::from),
                        )
                    };
                let ny = firered_data::platform::round_f32_i32(npc.py);
                let h = i32::from(self.shadow_graphics_info(owner).height);
                let rank = (
                    raw_prio,
                    self.object_subpriority(owner, ny, cam_y) & 255,
                    Self::gba_oam_neg_y(ny + 16 - h + npc.jump_z - cam_y),
                    sp_id,
                );
                let eff_prio = (if !self.overlay_top { 1 } else { raw_prio }).min(3);
                (ux, uy, eff_prio, rank)
            } else {
                return false;
            };

            if sx + (dw as i32) <= 0 || sx >= SCREEN_W || sy + (dh as i32) <= 0 || sy >= SCREEN_H {
                return false;
            }
            if eff_prio != meta.priority {
                return false;
            }
            if slot_idx > 0 && rank < ranks[slot_idx - 1].0 {
                need_reorder = true;
            }
            ranks[slot_idx] = (rank, slot_idx);
            coords[slot_idx] = (sx, sy);
        }

        if !need_reorder {
            for (slot_idx, &(sx, sy)) in coords[..n_slots].iter().enumerate() {
                staged_oam[slot_idx * 4] =
                    (staged_oam[slot_idx * 4] & !0x00FF) | ((sy & 0xFF) as u16);
                staged_oam[slot_idx * 4 + 1] =
                    (staged_oam[slot_idx * 4 + 1] & !0x01FF) | ((sx & 0x1FF) as u16);
            }
            return true;
        }

        // Bail out if any OAM entry uses affine mode (`attr0 & 0x0100 != 0`) so affine param words stay pinned:
        for slot_idx in 0..n_slots {
            if (staged_oam[slot_idx * 4] & 0x0100) != 0 {
                return false;
            }
        }
        // Stable insertion sort over `ranks[..n_slots]`:
        for k in 1..n_slots {
            let cur = ranks[k];
            let mut j = k;
            while j > 0 && cur.0 < ranks[j - 1].0 {
                ranks[j] = ranks[j - 1];
                j -= 1;
            }
            ranks[j] = cur;
        }
        let mut old_slots = [GbaOamSlotMeta::default(); 64];
        old_slots[..n_slots].copy_from_slice(slots);
        let mut old_oam = [[0u16; 3]; 64];
        for i in 0..n_slots {
            old_oam[i] = [
                staged_oam[i * 4],
                staged_oam[i * 4 + 1],
                staged_oam[i * 4 + 2],
            ];
        }
        let mut perm = [0u8; 64];
        for new_i in 0..n_slots {
            let orig_i = ranks[new_i].1;
            perm[new_i] = orig_i as u8;
            slots[new_i] = old_slots[orig_i];
            let (sx, sy) = coords[orig_i];
            staged_oam[new_i * 4] = (old_oam[orig_i][0] & !0x00FF) | ((sy & 0xFF) as u16);
            staged_oam[new_i * 4 + 1] = (old_oam[orig_i][1] & !0x01FF) | ((sx & 0x1FF) as u16);
            staged_oam[new_i * 4 + 2] = old_oam[orig_i][2];
        }
        *perm_out = Some(perm);
        true
    }

    #[cfg_attr(
        all(target_os = "none", target_arch = "arm"),
        instruction_set(arm::a32)
    )]
    fn compute_gba_mode0_sprites_geom_key(
        &self,
        cam_x: i32,
        cam_y: i32,
        ql_salt: u64,
    ) -> u64 {
        let mut h = 0x5A17_E000_0000_0001u64
            ^ ql_salt
            ^ ((cam_x as u32 as u64) << 32)
            ^ (cam_y as u32 as u64)
            ^ (u64::from(self.overlay_top) << 62);

        let player_hidden =
            self.player_script_hidden || self.warp_anim.as_ref().is_some_and(|w| w.player_hidden());
        let (p_pic, p_flip) = self.player_frame();
        h = h.rotate_left(11)
            ^ ((self.actor.px().to_bits() as u64) << 32)
            ^ (self.actor.py().to_bits() as u64)
            ^ ((u64::from(self.player_graphics_id())) << 18)
            ^ ((p_pic as u64) << 8)
            ^ (u64::from(p_flip) << 7)
            ^ (u64::from(self.player_animation.v_flip) << 6)
            ^ (u64::from(player_hidden) << 5)
            ^ (u64::from(self.player_riding) << 4)
            ^ (u64::from(self.object_priority(ObjectSlotOwner::Player) & 3) << 2)
            ^ ((self.player_jump_z as u64 & 0xFF) << 40)
            ^ ((self.player_sprite_y_offset as u8 as u64) << 48)
            ^ ((self.quest_log_field.sprite_offset.0 as u8 as u64) << 56)
            ^ ((self.quest_log_field.sprite_offset.1 as u8 as u64).rotate_left(3));

        let mut npc_slot_idx = [u8::MAX; 64];
        for (slot, owner) in self.object_slots.iter().enumerate() {
            if let Some(ObjectSlotOwner::Npc(i)) = *owner {
                if i < 64 && npc_slot_idx[i] == u8::MAX {
                    npc_slot_idx[i] = slot as u8;
                }
            }
        }
        for (i, n) in self.npcs.iter().enumerate() {
            if !n.active || n.hidden || n.sprite_invisible {
                continue;
            }
            let (sub_mode, prio) = if i < 64 {
                let s = npc_slot_idx[i];
                if (s as usize) < self.object_slots.len() {
                    let sm = self.object_subsprite_modes[s as usize];
                    let pr = self.fixed_sprite_priorities[s as usize]
                        .map_or_else(|| Self::render_priority(n.elevation.as_ref()), |f| f.priority);
                    (sm, pr)
                } else {
                    (0, Self::render_priority(n.elevation.as_ref()))
                }
            } else {
                (
                    self.object_subsprite_mode(ObjectSlotOwner::Npc(i)),
                    self.object_priority(ObjectSlotOwner::Npc(i)),
                )
            };
            h = h.rotate_left(7)
                ^ ((i as u64).wrapping_mul(0x9E37_79B9))
                ^ ((n.px.to_bits() as u64) << 32)
                ^ (n.py.to_bits() as u64)
                ^ ((u64::from(n.graphics_id.unwrap_or(0xFF))) << 20)
                ^ ((u64::from(n.animation.image)) << 12)
                ^ (u64::from(n.animation.h_flip) << 11)
                ^ (u64::from(n.animation.v_flip) << 10)
                ^ ((n.facing as u64) << 8)
                ^ (u64::from(n.walking_to.is_some()) << 7)
                ^ (u64::from(n.walk_parity) << 6)
                ^ (u64::from(prio & 3) << 4)
                ^ u64::from(sub_mode & 0xF)
                ^ ((n.jump_z as u64 & 0xFF) << 40)
                ^ ((n.sprite_x2 as u8 as u64) << 48)
                ^ ((n.bow.unwrap_or(0xFFFF) as u64) << 52);
        }

        if let Some((who, emote, t)) = self.npc_emote {
            h ^= 0xE107_0000_0000_0000
                ^ ((who.unwrap_or(0xFF) as u64) << 24)
                ^ ((emote as u64) << 16)
                ^ u64::from(t);
        }
        for &(id, emote, t) in &self.vs_seeker_emotes {
            h = h.rotate_left(5) ^ ((u64::from(id.0)) << 24) ^ ((emote as u64) << 16) ^ u64::from(t);
        }
        for r in &self.grass_rustles {
            h = h.rotate_left(5)
                ^ ((r.tx as u64 & 0xFFFF) << 24)
                ^ ((r.ty as u64 & 0xFFFF) << 8)
                ^ (Self::grass_rustle_picture(r) as u64);
        }
        for s in &self.field_shadows {
            h = h.rotate_left(5)
                ^ ((s.position.0 as u64 & 0xFFFF) << 24)
                ^ ((s.position.1 as u64 & 0xFFFF) << 8)
                ^ u64::from(s.info.size);
        }
        if !self.dust.is_empty()
            || !self.ground_sprites.sprites.is_empty()
            || !self.ss_anne_sprites.is_empty()
            || self.surf_blob.is_some()
            || self.fly_flow.is_some()
            || self.show_mon.is_some()
        {
            // Transient multi-frame particle/surf effects: force fresh OAM evaluation via sfx frame clock.
            h ^= (u64::from(self.sfx.frame()) + 1).wrapping_mul(0xD6E8_FEB8_6659_FD93);
        }
        if self.field_pictures.has_visible_sprite() {
            h ^= self.field_pictures.gba_static_key().rotate_left(17);
        }
        if let Some(trail) = self
            .trainer_intro
            .as_ref()
            .filter(|i| i.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES && !i.faded)
            .and_then(|i| i.trail.as_ref())
        {
            for (bi, ball) in trail.balls().iter().enumerate() {
                if ball.active {
                    h = h.rotate_left(9)
                        ^ ((bi as u64 + 1) << 48)
                        ^ ((ball.x as u32 as u64) << 24)
                        ^ ((ball.y as u32 as u64) << 12)
                        ^ u64::from((ball.rot >> 8) & 0xFF);
                }
            }
        }
        h
    }

    pub(crate) fn current_map_ref(&self) -> &GameMap {
        &self.map
    }

    fn gba_mode0_fade_params(&self) -> (crate::fade::FadeColor, u8, u8, u8, [u8; 3]) {
        let white_bars_white = self
            .encounter_intro
            .as_ref()
            .filter(|i| i.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES)
            .and_then(|i| i.bars.as_ref())
            .is_some_and(|b| b.phase() >= 3);
        let (fade_target, bg_fade, obj_fade) = if white_bars_white {
            (crate::fade::FadeColor::White, 16, 16)
        } else if let Some(arr) = &self.new_game_arrival {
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
        (fade_target, bg_fade, obj_fade, global_coeff, global_target5)
    }

    #[inline]
    fn blend_bgr555_5bit(
        bgr: u16,
        fade_target: crate::fade::FadeColor,
        coeff: u8,
        global_coeff: u8,
        global_target5: [u8; 3],
    ) -> u16 {
        if coeff == 0 && global_coeff == 0 {
            return bgr;
        }
        let mut r5 = (bgr & 31) as u32;
        let mut g5 = ((bgr >> 5) & 31) as u32;
        let mut b5 = ((bgr >> 10) & 31) as u32;
        if coeff != 0 {
            let [tr, tg, tb] = fade_target.target5();
            let c = u32::from(coeff.min(16));
            r5 = r5.wrapping_add(((i32::from(tr) - r5 as i32) * c as i32 / 16) as u32) & 31;
            g5 = g5.wrapping_add(((i32::from(tg) - g5 as i32) * c as i32 / 16) as u32) & 31;
            b5 = b5.wrapping_add(((i32::from(tb) - b5 as i32) * c as i32 / 16) as u32) & 31;
        }
        if global_coeff != 0 {
            let gc = u32::from(global_coeff.min(16));
            r5 = r5.wrapping_add(((i32::from(global_target5[0]) - r5 as i32) * gc as i32 / 16) as u32) & 31;
            g5 = g5.wrapping_add(((i32::from(global_target5[1]) - g5 as i32) * gc as i32 / 16) as u32) & 31;
            b5 = b5.wrapping_add(((i32::from(global_target5[2]) - b5 as i32) * gc as i32 / 16) as u32) & 31;
        }
        (r5 as u16) | ((g5 as u16) << 5) | ((b5 as u16) << 10)
    }

    pub(crate) fn fill_gba_mode0_bg_palettes_with_unfaded(
        &self,
        unfaded_out: &mut [[u16; 16]; 16],
        bg_palettes: &mut [[u16; 16]; 16],
    ) {
        for bank in 0..firered_data::NUM_PALETTES {
            let rgba_pal = self.field_tile_palette(&self.map, bank as u8);
            for idx in 0..16 {
                unfaded_out[bank][idx] = rgba_to_bgr555(rgba_pal[idx]);
            }
        }
        unfaded_out[14][0] = 0;
        for idx in 1..16 {
            let rgb = firered_data::text_codes::SIGNPOST_PALETTE[idx];
            unfaded_out[14][idx] = rgba_to_bgr555(Rgba::rgb(rgb[0], rgb[1], rgb[2]));
        }
        if self.quest_log_playback.is_some() || self.gba_native_field_message_uses_ql_pal() {
            let ql_pal = crate::quest_log_playback_render::palette();
            for (idx, raw) in ql_pal.into_iter().enumerate() {
                unfaded_out[15][idx] = raw & 0x7FFF;
            }
        } else {
            unfaded_out[15][0] = 0;
            for idx in 1..16 {
                let rgb = firered_data::text_codes::WINDOW_PALETTE[idx];
                unfaded_out[15][idx] = rgba_to_bgr555(Rgba::rgb(rgb[0], rgb[1], rgb[2]));
            }
        }
        self.reblend_gba_mode0_bg_palettes(unfaded_out, bg_palettes);
    }

    pub(crate) fn reblend_gba_mode0_bg_palettes(
        &self,
        unfaded: &[[u16; 16]; 16],
        bg_palettes: &mut [[u16; 16]; 16],
    ) {
        let (fade_target, bg_fade, _, global_coeff, global_target5) = self.gba_mode0_fade_params();
        for bank in 0..firered_data::NUM_PALETTES {
            for idx in 0..16 {
                bg_palettes[bank][idx] = Self::blend_bgr555_5bit(
                    unfaded[bank][idx],
                    fade_target,
                    bg_fade,
                    global_coeff,
                    global_target5,
                );
            }
        }
        bg_palettes[14][0] = 0;
        for idx in 1..16 {
            bg_palettes[14][idx] = Self::blend_bgr555_5bit(
                unfaded[14][idx],
                fade_target,
                bg_fade,
                global_coeff,
                global_target5,
            );
        }
        let start15 = usize::from(
            !(self.quest_log_playback.is_some() || self.gba_native_field_message_uses_ql_pal()),
        );
        if start15 == 1 {
            bg_palettes[15][0] = 0;
        }
        for idx in start15..16 {
            bg_palettes[15][idx] = Self::blend_bgr555_5bit(
                unfaded[15][idx],
                fade_target,
                bg_fade,
                global_coeff,
                global_target5,
            );
        }
    }

    pub(crate) fn reblend_gba_mode0_obj_palettes(
        &self,
        unfaded: &[[u16; 16]],
        out: &mut [[u16; 16]],
    ) {
        let (fade_target, _, obj_fade, global_coeff, global_target5) = self.gba_mode0_fade_params();
        let n = unfaded.len().min(out.len());
        for b in 0..n {
            if obj_fade == 0 && global_coeff == 0 {
                out[b] = unfaded[b];
            } else {
                out[b][0] = 0;
                for idx in 1..16 {
                    out[b][idx] = Self::blend_bgr555_5bit(
                        unfaded[b][idx],
                        fade_target,
                        obj_fade,
                        global_coeff,
                        global_target5,
                    );
                }
            }
        }
    }

    pub(crate) fn fill_gba_mode0_bg_palettes(&self, bg_palettes: &mut [[u16; 16]; 16]) {
        let mut unfaded = [[0u16; 16]; 16];
        self.fill_gba_mode0_bg_palettes_with_unfaded(&mut unfaded, bg_palettes);
    }

    pub(crate) fn gba_mode0_bg0_generation(&self, pal_cache_key: u64) -> u64 {
        let ql_gen = if self.quest_log_playback.is_some() {
            self.quest_log_field.graphics.visible_generation()
        } else {
            0
        };
        let has_dlg = self.dialogue.as_ref().is_some_and(|d| d.box_landed());
        let nfm_gen = if !has_dlg && self.gba_native_field_message_visible() {
            self.native_field_message
                .gba_static_render_key()
                .unwrap_or(1)
                ^ ((u64::from(self.frame_type) + 1) << 24)
        } else {
            0
        };
        let dlg_gen = if has_dlg {
            let d = self.dialogue.as_ref().unwrap();
            let wait_arrow = d.printer_waits_with_arrow()
                && !d.cursor_hidden
                && !self.multichoice.as_ref().is_some_and(|m| m.nurse_heal_id.is_some());
            let arrow_step = if wait_arrow {
                u64::from((d.wait_frames / 9) % 4)
            } else {
                0
            };
            let yn = u64::from(d.choice_window_visible()) | ((d.cursor as u64 & 0x7) << 1);
            0xD160_0000_0000_0001u64
                ^ d.pointer_id.wrapping_mul(0x9E37_79B9_7F4A_7C15)
                ^ ((d.page as u64) << 48)
                ^ ((d.scrolls_done as u64) << 40)
                ^ ((d.revealed as u64) << 24)
                ^ (((d.scroll_px as i64 as u64) & 0xFF) << 16)
                ^ (arrow_step << 10)
                ^ (u64::from(wait_arrow) << 9)
                ^ (yn << 5)
                ^ ((u64::from(self.frame_type) & 0x1F) << 32)
                ^ (u64::from(self.msg_signpost) << 3)
                ^ u64::from(self.speaker_color.color() & 0x7)
        } else {
            0
        };
        let popup_sole_bg0 = self.gba_popup_owns_bg0_exclusively();
        let pop_gen = self
            .native_field_tasks
            .map_name_popup
            .as_ref()
            .filter(|p| p.visible)
            .map_or(0, |p| {
                let mut th = 0xCBF2_9CE4_8422_2325u64;
                for &b in p.text.as_bytes() {
                    th ^= u64::from(b);
                    th = th.wrapping_mul(0x0100_0000_01B3);
                }
                let sy_bits = if popup_sole_bg0 {
                    0
                } else {
                    ((p.screen_y() as i64 as u64) & 0xFF) << 16
                };
                0xB411_0000_0000_0001u64
                    ^ th
                    ^ sy_bits
                    ^ ((p.width as u64 & 0x1FF) << 24)
                    ^ ((p.text_area as u64 & 0x1FF) << 36)
            });
        let pic_win_gen = if self.field_pictures.has_visible_window() {
            self.field_pictures.gba_static_key() ^ 0x71C0_0000_0000_0001
        } else {
            0
        };
        let start_menu_gen = if self.gba_start_menu_root_overlay_active() {
            let m = self.menu.as_ref().unwrap();
            let shown_stage = if m.age < 3 {
                0u64
            } else if m.age < 4 {
                1
            } else if m.age < m.root_draw_frames() {
                2 + ((m.age - 4) as u64).min(8)
            } else {
                16
            };
            let safari_bits = m
                .safari_stats
                .map_or(0u64, |(steps, balls)| ((steps as u64 & 0x3FF) << 8) | (balls as u64 & 0xFF));
            let mut mh = 0x57A8_7000_0000_0001u64
                ^ ((m.cursor as u64 & 0xF) << 40)
                ^ ((m.root_first as u64 & 0xF) << 36)
                ^ (shown_stage << 30)
                ^ (u64::from(m.safari_menu) << 29)
                ^ (u64::from(m.has_pokedex) << 28)
                ^ (u64::from(m.has_pokemon) << 27)
                ^ (safari_bits << 8);
            for &b in self.player_name.as_bytes() {
                mh = (mh ^ u64::from(b)).wrapping_mul(0x0100_0000_01B3);
            }
            for &b in m.message.as_bytes() {
                mh = (mh ^ u64::from(b)).wrapping_mul(0x0100_0000_01B3);
            }
            mh | 1
        } else {
            0
        };
        let save_dlg_gen = if self.gba_save_dialog_overlay_active() {
            let has_dex = self.story_flags.iter().any(|f| f == "got_pokedex");
            let mut sh = 0x5A7E_0000_0000_0001u64
                ^ ((u64::from(self.play_hours())) << 32)
                ^ ((u64::from(self.play_minutes() & 0xFF)) << 24)
                ^ ((self.badge_count() as u64 & 0xF) << 20)
                ^ (u64::from(has_dex) << 19)
                ^ (((self.dex_caught.len() as u64) & 0x3FF) << 8);
            for &b in self.map.name().as_bytes() {
                sh = (sh ^ u64::from(b)).wrapping_mul(0x0100_0000_01B3);
            }
            for &b in self.player_name.as_bytes() {
                sh = (sh ^ u64::from(b)).wrapping_mul(0x0100_0000_01B3);
            }
            sh | 1
        } else {
            0
        };
        let mut trans_bg0_gen = 0u64;
        if let Some(grid) = self
            .encounter_intro
            .as_ref()
            .filter(|i| i.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES)
            .and_then(|i| i.grid.as_ref())
            .or_else(|| {
                self.trainer_intro
                    .as_ref()
                    .filter(|i| i.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES && !i.faded)
                    .and_then(|i| i.grid.as_ref())
            })
        {
            trans_bg0_gen = 0x671D_0000_0000_0001 ^ (grid.tile().as_ptr() as usize as u64);
        } else if let Some(trail) = self
            .trainer_intro
            .as_ref()
            .filter(|i| i.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES && !i.faded)
            .and_then(|i| i.trail.as_ref())
        {
            let mut th = 0x77A1_0000_0000_0001u64;
            for (bi, ball) in trail.balls().iter().enumerate() {
                if let Some((x0, x1)) = ball.black.filter(|_| ball.active) {
                    th = th.rotate_left(11)
                        ^ ((bi as u64 + 1) << 32)
                        ^ (((x0.clamp(0, 240) as u64) & 0x1FF) << 12)
                        ^ ((x1.clamp(0, 240) as u64) & 0x1FF);
                }
            }
            trans_bg0_gen = th;
        } else if self
            .trainer_intro
            .as_ref()
            .filter(|i| i.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES && !i.faded)
            .is_some_and(|i| i.big.is_some())
        {
            trans_bg0_gen = 0xB16B_0000_0000_0001;
        }

        if ql_gen == 0
            && nfm_gen == 0
            && dlg_gen == 0
            && pop_gen == 0
            && pic_win_gen == 0
            && start_menu_gen == 0
            && save_dlg_gen == 0
            && trans_bg0_gen == 0
        {
            return 0;
        }
        let uses_custom_bank = pop_gen != 0
            || pic_win_gen != 0
            || start_menu_gen != 0
            || save_dlg_gen != 0
            || trans_bg0_gen == 0xB16B_0000_0000_0001
            || self
                .dialogue
                .as_ref()
                .is_some_and(|d| d.box_landed() && d.choice_window_visible())
            || (!has_dlg && self.gba_native_field_message_yes_no_visible());
        let pal_salt = if uses_custom_bank {
            pal_cache_key.rotate_left(7)
        } else {
            0
        };
        (ql_gen.rotate_left(3)
            ^ nfm_gen.rotate_left(17)
            ^ dlg_gen.rotate_left(29)
            ^ pop_gen.rotate_left(43)
            ^ pic_win_gen.rotate_left(51)
            ^ start_menu_gen.rotate_left(13)
            ^ save_dlg_gen.rotate_left(23)
            ^ trans_bg0_gen.rotate_left(37)
            ^ pal_salt)
        .max(1)
    }

    pub(crate) fn fill_gba_mode0_bg0_overlay_cached(
        &self,
        bg0_sb: &mut [u16; 1024],
        bg0_tiles_cb2: &mut [u16; MODE0_BG0_MAX_TILES * 16],
        scratch_fb: &mut FrameBuffer,
        bg_palettes: &mut [[u16; 16]; 16],
        pal_cache_key: u64,
        save_cache: &mut crate::gba_ppu::GbaSaveStatsBg0Cache,
    ) -> (usize, bool) {
        bg0_sb.fill(0);
        bg0_tiles_cb2[..16].fill(0);
        let mut next_tile = 1usize;
        let mut touched_pal = false;

        let (fade_target, bg_fade, _) = if let Some(arr) = &self.new_game_arrival {
            let (bg, obj) = arr.coefficients();
            (crate::fade::FadeColor::Black, bg, obj)
        } else {
            self.field_palette_fade()
        };
        let (global_coeff, global_target5) = if self.fade_level <= 0.0 {
            (0u8, [0i32, 0i32, 0i32])
        } else {
            let gc =
                firered_data::platform::round_f32_i32(self.fade_level.clamp(0.0, 1.0) * 16.0) as u8;
            let (fr, fg, fbv) = self.fade_color;
            (
                gc,
                [
                    firered_data::platform::round_f32_i32(fr * 31.0),
                    firered_data::platform::round_f32_i32(fg * 31.0),
                    firered_data::platform::round_f32_i32(fbv * 31.0),
                ],
            )
        };
        let fade_bgr555 = |mut c: Rgba| -> u16 {
            if bg_fade != 0 {
                c = crate::fade::blend_rgb(c, fade_target, bg_fade);
            }
            if global_coeff != 0 {
                c.r = crate::fade::blend5(c.r, global_target5[0], global_coeff);
                c.g = crate::fade::blend5(c.g, global_target5[1], global_coeff);
                c.b = crate::fade::blend5(c.b, global_target5[2], global_coeff);
            }
            rgba_to_bgr555(c)
        };

        let start_menu_on = self.gba_start_menu_root_overlay_active();
        let save_dlg_on = self.gba_save_dialog_overlay_active();
        if !start_menu_on && !save_dlg_on {
            // Ensure bank 14 holds `SIGNPOST_PALETTE` in case Start Menu or Save Dialog previously used bank 14:
            let mut want14 = [0u16; 16];
            for idx in 1..16 {
                let rgb = firered_data::text_codes::SIGNPOST_PALETTE[idx];
                want14[idx] = fade_bgr555(Rgba::rgb(rgb[0], rgb[1], rgb[2]));
            }
            if bg_palettes[14] != want14 {
                bg_palettes[14] = want14;
                touched_pal = true;
            }
        }

        if self.quest_log_playback.is_some() {
            let n = self.quest_log_field.graphics.fill_mode0_bg0(bg0_sb, bg0_tiles_cb2);
            if n > 1 {
                next_tile = n;
            }
        }

        if start_menu_on {
            let menu = self.menu.as_ref().unwrap();
            if menu.age >= 3 {
                // 1) Draw Start Menu right-hand list (`x = 169..=238` shifted by `-168` into `1..=70`, `9×15` tiles)
                // using temporary `scratch_fb.width = 128` so writes stay strictly within `bytes 0..61,440 < 65,536`!
                let orig_w = scratch_fb.width;
                scratch_fb.width = 128;
                let items = menu.root_items();
                let by1 = items.len() as i32 * 16 + 6;
                let tiles_h = (((by1 + 1 + 7) / 8).clamp(1, 20)) as usize;
                let clear_bytes = (tiles_h * 8 * 128 * 4).min(65_536);
                scratch_fb.data[..clear_bytes].fill(0);
                let bx0 = 1i32; // corresponds to screen x = 169 (`21 * 8 + 1`)
                let by0 = 1i32;
                let bx1 = 70i32; // corresponds to screen x = 238 (`168 + 70`)
                crate::battle::draw_field_window(scratch_fb, bx0, by0, bx1, by1);
                let first = menu.root_first;
                if menu.age >= 4 {
                    let shown = ((menu.age - 4) as usize * 2).min(items.len());
                    for (row, i) in (first..items.len())
                        .take(crate::battle::StartMenu::ROOT_ROWS)
                        .enumerate()
                    {
                        if i >= shown {
                            break;
                        }
                        let item = items[i];
                        let label = if item == "PLAYER" && !self.player_name.is_empty() {
                            self.player_name.as_str()
                        } else {
                            item
                        };
                        crate::battle::draw_text_shadow_ls(
                            scratch_fb,
                            bx0 + 15,
                            by0 + 7 + row as i32 * 15,
                            label,
                            crate::battle::ROOT_INK,
                            crate::battle::MENU_INK_SHADOW,
                            0,
                        );
                    }
                }
                if menu.age >= menu.root_draw_frames() {
                    let row = menu.cursor.saturating_sub(first);
                    crate::battle::draw_field_menu_cursor(
                        scratch_fb,
                        bx0 + 8,
                        by0 + 9 + row as i32 * 15,
                        crate::battle::ROOT_INK,
                        crate::battle::MENU_INK_SHADOW,
                    );
                    if !menu.message.is_empty() {
                        crate::battle::draw_text_shadow_ls(
                            scratch_fb,
                            bx0 + 10,
                            by1 - 14,
                            &menu.message,
                            crate::battle::ROOT_INK,
                            crate::battle::MENU_INK_SHADOW,
                            0,
                        );
                    }
                }
                super::field_message_game::quantize_scratch_rect_to_bg0(
                    scratch_fb,
                    0,
                    0,
                    9,
                    tiles_h,
                    21,
                    0,
                    14,
                    &mut bg_palettes[14],
                    bg0_sb,
                    bg0_tiles_cb2,
                    &mut next_tile,
                    &fade_bgr555,
                );
                // Optional Safari stats window (`(1, 1)..=(94, 46)`, `12×6` tiles, same palette colors as Start Menu!):
                if menu.age >= 4 && menu.safari_menu {
                    if let Some((steps, balls)) = menu.safari_stats {
                        scratch_fb.data[..48 * 128 * 4].fill(0);
                        crate::battle::draw_field_window(scratch_fb, 1, 1, 94, 46);
                        crate::battle::draw_text_shadow_ls(
                            scratch_fb,
                            12,
                            11,
                            &format!("{:>3}/600", steps),
                            crate::battle::ROOT_INK,
                            crate::battle::MENU_INK_SHADOW,
                            0,
                        );
                        crate::battle::draw_text_shadow_ls(
                            scratch_fb,
                            12,
                            27,
                            &format!("BALLS  {:>2}", balls),
                            crate::battle::ROOT_INK,
                            crate::battle::MENU_INK_SHADOW,
                            0,
                        );
                        // Reuse bank 14's exact palette entries already built above (`9` colors <= 15)!
                        let pal_bits = 14u16 << 12;
                        let start_t = next_tile;
                        for ty in 0..6usize {
                            for tx in 0..12usize {
                                let mut indexed = [0u8; 64];
                                let mut any_op = false;
                                for py in 0..8usize {
                                    for px in 0..8usize {
                                        let o = ((ty * 8 + py) * 128 + (tx * 8 + px)) * 4;
                                        if scratch_fb.data[o + 3] == 0 {
                                            continue;
                                        }
                                        any_op = true;
                                        let bgr = fade_bgr555(Rgba::new(
                                            scratch_fb.data[o],
                                            scratch_fb.data[o + 1],
                                            scratch_fb.data[o + 2],
                                            255,
                                        ));
                                        let slot = bg_palettes[14][1..]
                                            .iter()
                                            .position(|&p| p == bgr)
                                            .map_or(1, |pos| pos + 1);
                                        indexed[py * 8 + px] = slot as u8;
                                    }
                                }
                                if any_op {
                                    let mut packed = [0u16; 16];
                                    pack_tile_4bpp_u16(&indexed, &mut packed);
                                    let reused = (start_t..next_tile).find(|&c| {
                                        bg0_tiles_cb2[c * 16..(c + 1) * 16] == packed
                                    });
                                    if let Some(tid) = reused {
                                        bg0_sb[ty * 32 + tx] = pal_bits | (tid as u16);
                                    } else if next_tile < MODE0_BG0_MAX_TILES {
                                        let t = next_tile;
                                        bg0_tiles_cb2[t * 16..(t + 1) * 16].copy_from_slice(&packed);
                                        next_tile += 1;
                                        bg0_sb[ty * 32 + tx] = pal_bits | (t as u16);
                                    }
                                }
                            }
                        }
                    }
                }
                scratch_fb.width = orig_w;

                // 2) Draw Bottom Help Bar (`240×40` placed at `row 15..20`):
                let dark = Rgba::new(0, 82, 115, 255);
                let light = Rgba::new(16, 173, 222, 255);
                let fill = Rgba::new(0, 123, 198, 255);
                let shade = Rgba::new(0, 115, 140, 255);
                if menu.age < menu.root_draw_frames() && next_tile + 3 <= MODE0_BG0_MAX_TILES {
                    // Before description text lands (`age = 3..7`), the 30×5 bar has only 3 unique 8×8 tiles!
                    bg_palettes[13] = [0; 16];
                    bg_palettes[13][1] = fade_bgr555(dark);
                    bg_palettes[13][2] = fade_bgr555(light);
                    bg_palettes[13][3] = fade_bgr555(fill);
                    bg_palettes[13][4] = fade_bgr555(shade);
                    let t_top = next_tile;
                    let t_mid = next_tile + 1;
                    let t_bot = next_tile + 2;
                    next_tile += 3;
                    bg0_tiles_cb2[t_top * 16..t_top * 16 + 4].fill(0x1111); // rows 0..1 dark
                    bg0_tiles_cb2[t_top * 16 + 4..t_top * 16 + 6].fill(0x2222); // row 2 light
                    bg0_tiles_cb2[t_top * 16 + 6..t_top * 16 + 16].fill(0x3333); // rows 3..7 fill
                    bg0_tiles_cb2[t_mid * 16..t_mid * 16 + 16].fill(0x3333); // rows 0..7 fill
                    bg0_tiles_cb2[t_bot * 16..t_bot * 16 + 10].fill(0x3333); // rows 0..4 fill
                    bg0_tiles_cb2[t_bot * 16 + 10..t_bot * 16 + 12].fill(0x4444); // row 5 shade
                    bg0_tiles_cb2[t_bot * 16 + 12..t_bot * 16 + 16].fill(0x1111); // rows 6..7 dark
                    let p13 = 13u16 << 12;
                    bg0_sb[15 * 32..15 * 32 + 30].fill(p13 | (t_top as u16));
                    for r in 16..19usize {
                        bg0_sb[r * 32..r * 32 + 30].fill(p13 | (t_mid as u16));
                    }
                    bg0_sb[19 * 32..19 * 32 + 30].fill(p13 | (t_bot as u16));
                } else {
                    let w = SCREEN_W as u32;
                    scratch_fb.fill_rect(0, 0, w, 2, dark);
                    scratch_fb.fill_rect(0, 2, w, 1, light);
                    scratch_fb.fill_rect(0, 3, w, 34, fill);
                    scratch_fb.fill_rect(0, 37, w, 1, shade);
                    scratch_fb.fill_rect(0, 38, w, 2, dark);
                    if menu.age >= menu.root_draw_frames() {
                        let descs = firered_data::battle_bg::menu_descs();
                        let desc = if menu.safari_menu && menu.cursor == 0 {
                            Some("Retire from the SAFARI GAME and return to\nthe registration counter.")
                        } else {
                            descs.get(menu.root_action_index()).map(|s| s.as_str())
                        };
                        if let Some(desc) = desc {
                            for (i, line) in desc.split('\n').take(2).enumerate() {
                                crate::battle::draw_text_shadow_ls(
                                    scratch_fb,
                                    2,
                                    5 + i as i32 * 15,
                                    line,
                                    Rgba::new(255, 255, 255, 255),
                                    Rgba::new(99, 99, 99, 255),
                                    0,
                                );
                            }
                        }
                    }
                    super::field_message_game::quantize_scratch_rect_to_bg0(
                        scratch_fb,
                        0,
                        0,
                        30,
                        5,
                        0,
                        15,
                        13,
                        &mut bg_palettes[13],
                        bg0_sb,
                        bg0_tiles_cb2,
                        &mut next_tile,
                        &fade_bgr555,
                    );
                }
                touched_pal = true;
            }
            return (if next_tile > 1 { next_tile } else { 0 }, touched_pal);
        }

        if save_dlg_on {
            let has_dex = self.story_flags.iter().any(|f| f == "got_pokedex");
            let save_key = {
                let mut h = 0x5A7E_57A7_0000_0001u64 ^ pal_cache_key;
                for &b in self.map.name().as_bytes() {
                    h = (h ^ u64::from(b)).wrapping_mul(0x1000_0000_01b3);
                }
                for &b in self.player_name.as_bytes() {
                    h = (h ^ u64::from(b)).wrapping_mul(0x1000_0000_01b3);
                }
                h ^= ((self.badge_count() as u64 & 0xF) << 48)
                    ^ (u64::from(has_dex) << 47)
                    ^ ((self.dex_caught.len() as u64 & 0x3FF) << 36)
                    ^ ((self.play_hours() as u64 & 0xFFFF) << 16)
                    ^ ((self.play_minutes() as u64 & 0xFF) << 8)
                    ^ (self.frame_type as u64);
                h | 1
            };
            if save_cache.key == save_key
                && usize::from(save_cache.next_tile) <= MODE0_BG0_MAX_TILES
            {
                for ty in 0..11usize {
                    bg0_sb[ty * 32..ty * 32 + 16].copy_from_slice(&save_cache.sb_rows[ty]);
                }
                bg_palettes[14] = save_cache.pal14;
                next_tile = usize::from(save_cache.next_tile);
                touched_pal = true;
            } else {
                let orig_w = scratch_fb.width;
                scratch_fb.width = 128;
                scratch_fb.data[..88 * 128 * 4].fill(0);
                let (wx, wy) = (8i32, 8i32);
                draw_std_tiles_window(scratch_fb, wx, wy, 112, 72);
            let head_ink = Rgba::new(49, 82, 206, 255);
            let head_shadow = Rgba::new(165, 198, 247, 255);
            let (ink, shadow) = (text_window_ink(), text_window_shadow());
            let location = firered_data::region_map::section_of_map(self.map.name())
                .map(|s| s.name)
                .unwrap_or("");
            let width: i32 = firered_data::font::LatinFont::expand_codes(location)
                .iter()
                .map(|c| firered_data::font::LatinFont::width(*c) as i32)
                .sum();
            crate::battle::draw_text_shadow_ls(
                scratch_fb,
                wx + (112 - width) / 2,
                wy,
                location,
                head_ink,
                head_shadow,
                0,
            );
            crate::battle::draw_text_small(scratch_fb, wx + 2, wy + 14, "PLAYER", ink, shadow);
            crate::battle::draw_text_shadow_ls(
                scratch_fb,
                wx + 60,
                wy + 14,
                &self.player_name,
                ink,
                shadow,
                0,
            );
            crate::battle::draw_text_small(scratch_fb, wx + 2, wy + 28, "BADGES", ink, shadow);
            crate::battle::draw_text_small(
                scratch_fb,
                wx + 60,
                wy + 28,
                &format!("{}", self.badge_count()),
                ink,
                shadow,
            );
            let mut y = 42;
            if self.story_flags.iter().any(|f| f == "got_pokedex") {
                crate::battle::draw_text_small(scratch_fb, wx + 2, wy + 42, "POKéDEX", ink, shadow);
                crate::battle::draw_text_small(
                    scratch_fb,
                    wx + 60,
                    wy + 42,
                    &format!("{}", self.dex_caught.len()),
                    ink,
                    shadow,
                );
                y = 56;
            }
            crate::battle::draw_text_small(scratch_fb, wx + 2, wy + y, "TIME", ink, shadow);
            crate::battle::draw_text_small(
                scratch_fb,
                wx + 60,
                wy + y,
                &format!("{}:{:02}", self.play_hours(), self.play_minutes()),
                ink,
                shadow,
            );
            super::field_message_game::quantize_scratch_rect_to_bg0(
                scratch_fb,
                0,
                0,
                16,
                11,
                0,
                0,
                14,
                &mut bg_palettes[14],
                bg0_sb,
                bg0_tiles_cb2,
                &mut next_tile,
                &fade_bgr555,
            );
            scratch_fb.width = orig_w;
            for ty in 0..11usize {
                save_cache.sb_rows[ty].copy_from_slice(&bg0_sb[ty * 32..ty * 32 + 16]);
            }
            save_cache.pal14 = bg_palettes[14];
            save_cache.next_tile = next_tile as u16;
            save_cache.key = save_key;
            touched_pal = true;
            }
        } else {
            save_cache.key = 0;
        }

        if let Some(popup) = self
            .native_field_tasks
            .map_name_popup
            .as_ref()
            .filter(|p| p.visible)
        {
            let draw_y = if self.gba_popup_owns_bg0_exclusively() {
                0
            } else {
                popup.screen_y()
            };
            let clear_bytes = 24 * (scratch_fb.width as usize) * 4;
            scratch_fb.data[..clear_bytes].fill(0);
            draw_map_name_banner(
                scratch_fb,
                BANNER_WINDOW_X,
                draw_y,
                &popup.text,
                popup.width,
                popup.text_area,
            );
            let tiles_w = (((BANNER_WINDOW_X + popup.width + 15).max(8) as usize) / 8).min(30);
            super::field_message_game::quantize_scratch_rect_to_bg0(
                scratch_fb,
                0,
                0,
                tiles_w,
                3,
                0,
                0,
                13,
                &mut bg_palettes[13],
                bg0_sb,
                bg0_tiles_cb2,
                &mut next_tile,
                &fade_bgr555,
            );
            touched_pal = true;
        }

        if self.field_pictures.has_visible_window() {
            if self.field_pictures.pack_mode0_bg0(
                bg0_sb,
                bg0_tiles_cb2,
                &mut next_tile,
                &mut bg_palettes[12],
                &fade_bgr555,
            ) {
                touched_pal = true;
            }
        }

        if let Some(grid) = self
            .encounter_intro
            .as_ref()
            .filter(|i| i.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES)
            .and_then(|i| i.grid.as_ref())
            .or_else(|| {
                self.trainer_intro
                    .as_ref()
                    .filter(|i| i.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES && !i.faded)
                    .and_then(|i| i.grid.as_ref())
            })
        {
            if next_tile < MODE0_BG0_MAX_TILES {
                bg_palettes[13][0] = 0;
                bg_palettes[13][1] = 0;
                touched_pal = true;
                let tile = grid.tile();
                let mut indexed = [0u8; 64];
                let mut any_opaque = false;
                for i in 0..64 {
                    if tile[i * 4 + 3] != 0 {
                        indexed[i] = 1;
                        any_opaque = true;
                    }
                }
                if any_opaque {
                    let t = next_tile;
                    pack_tile_4bpp_u16(
                        &indexed,
                        (&mut bg0_tiles_cb2[t * 16..(t + 1) * 16])
                            .try_into()
                            .unwrap(),
                    );
                    next_tile += 1;
                    let entry = (13u16 << 12) | (t as u16);
                    for r in 0..20usize {
                        for c in 0..30usize {
                            bg0_sb[r * 32 + c] = entry;
                        }
                    }
                }
            }
        } else if let Some(trail) = self
            .trainer_intro
            .as_ref()
            .filter(|i| i.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES && !i.faded)
            .and_then(|i| i.trail.as_ref())
        {
            if next_tile + 8 < MODE0_BG0_MAX_TILES {
                bg_palettes[13][0] = 0;
                bg_palettes[13][1] = 0;
                touched_pal = true;
                let full_tid = next_tile;
                bg0_tiles_cb2[full_tid * 16..(full_tid + 1) * 16].fill(0x1111);
                next_tile += 1;
                let pal_bits = 13u16 << 12;
                for ball in trail.balls() {
                    if !ball.active {
                        continue;
                    }
                    let Some((raw_x0, raw_x1)) = ball.black else {
                        continue;
                    };
                    let x0 = raw_x0.clamp(0, SCREEN_W) as usize;
                    let x1 = raw_x1.clamp(0, SCREEN_W) as usize;
                    if x0 >= x1 {
                        continue;
                    }
                    let (raw_y0, raw_y1) = ball.band();
                    let ty0 = (raw_y0.clamp(0, SCREEN_H) as usize) / 8;
                    let ty1 = ((raw_y1.clamp(0, SCREEN_H) as usize) / 8).min(20);
                    let tx0 = x0 / 8;
                    let tx1 = ((x1 + 7) / 8).min(30);
                    for tx in tx0..tx1 {
                        let col_px0 = tx * 8;
                        let col_px1 = col_px0 + 8;
                        let entry = if x0 <= col_px0 && x1 >= col_px1 {
                            pal_bits | (full_tid as u16)
                        } else if next_tile < MODE0_BG0_MAX_TILES {
                            let mut row_idx = [0u8; 64];
                            let sub0 = x0.saturating_sub(col_px0).min(8);
                            let sub1 = x1.saturating_sub(col_px0).min(8);
                            for py in 0..8 {
                                for px in sub0..sub1 {
                                    row_idx[py * 8 + px] = 1;
                                }
                            }
                            let pt = next_tile;
                            pack_tile_4bpp_u16(
                                &row_idx,
                                (&mut bg0_tiles_cb2[pt * 16..(pt + 1) * 16])
                                    .try_into()
                                    .unwrap(),
                            );
                            next_tile += 1;
                            pal_bits | (pt as u16)
                        } else {
                            pal_bits | (full_tid as u16)
                        };
                        for ty in ty0..ty1 {
                            bg0_sb[ty * 32 + tx] = entry;
                        }
                    }
                }
            }
        } else if self
            .trainer_intro
            .as_ref()
            .filter(|i| i.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES && !i.faded)
            .is_some_and(|i| i.big.is_some())
        {
            use firered_data::battle_transition as bt;
            let num_src = bt::BIG_POKEBALL_TILES.len() / bt::BIG_POKEBALL_TILE;
            if next_tile + num_src < MODE0_BG0_MAX_TILES {
                let bank_pal = &mut bg_palettes[13];
                bank_pal[0] = 0;
                let mut pal_len = 1usize;
                touched_pal = true;
                let base_tid = next_tile;
                for ti in 0..num_src {
                    let src = bt::big_pokeball_tile(ti);
                    let mut indexed = [0u8; 64];
                    for px in 0..64 {
                        let o = px * 4;
                        if src[o + 3] == 0 {
                            continue;
                        }
                        let bgr = fade_bgr555(Rgba::new(src[o], src[o + 1], src[o + 2], 255));
                        let slot = if let Some(pos) =
                            bank_pal[1..pal_len].iter().position(|&p| p == bgr)
                        {
                            pos + 1
                        } else if pal_len < 16 {
                            let idx = pal_len;
                            bank_pal[idx] = bgr;
                            pal_len += 1;
                            idx
                        } else {
                            1
                        };
                        indexed[px] = slot as u8;
                    }
                    let dst_t = base_tid + ti;
                    pack_tile_4bpp_u16(
                        &indexed,
                        (&mut bg0_tiles_cb2[dst_t * 16..(dst_t + 1) * 16])
                            .try_into()
                            .unwrap(),
                    );
                }
                next_tile += num_src;
                let pal_bits = 13u16 << 12;
                for r in 0..20usize {
                    for c in 0..30usize {
                        let cell = bt::big_pokeball_cell(c, r);
                        if cell != 0 && cell < num_src {
                            bg0_sb[r * 32 + c] = pal_bits | ((base_tid + cell) as u16);
                        }
                    }
                }
            }
        }

        let has_dlg = self.dialogue.as_ref().is_some_and(|d| d.box_landed());
        if !has_dlg && self.gba_native_field_message_visible() {
            let before_p13 = bg_palettes[13];
            self.pack_native_field_message_mode0_bg0(
                bg0_sb,
                bg0_tiles_cb2,
                &mut next_tile,
                scratch_fb,
                &mut bg_palettes[13],
                fade_bgr555,
            );
            if bg_palettes[13] != before_p13 {
                touched_pal = true;
            }
        } else if let Some(d) = self.dialogue.as_ref().filter(|d| d.box_landed()) {
            let signpost = self.msg_signpost;
            super::field_message_game::pack_dialogue_frame_4bpp_to_bg0(
                signpost,
                u8::from(signpost),
                if signpost { 14 } else { 15 },
                bg0_sb,
                bg0_tiles_cb2,
                &mut next_tile,
            );
            let (mut win, arrow_pen) =
                self.render_dialogue_text_window(d, self.speaker_color.color());
            if d.printer_waits_with_arrow()
                && !d.cursor_hidden
                && !self.multichoice.as_ref().is_some_and(|m| m.nurse_heal_id.is_some())
            {
                let (px, py) = arrow_pen.unwrap_or((0, 1));
                let src_x = [0usize, 16, 32, 16][((d.wait_frames / 9) % 4) as usize];
                for dy in 0..12usize {
                    for dx in 0..10usize {
                        let v = sheet_pixel(
                            firered_data::text_window_gen::DOWN_ARROW_TILES,
                            128,
                            src_x + dx,
                            dy,
                        );
                        if v != 0 {
                            win.set(px + dx as i32, py + dy as i32, v);
                        }
                    }
                }
            }
            super::field_message_game::pack_text_window_26x4_to_bg0(
                &win,
                15,
                bg0_sb,
                bg0_tiles_cb2,
                &mut next_tile,
            );
            if let Some(choice) = &d.choice {
                if d.choice_window_visible() {
                    let mut yn_key = 0x5E50_0000_0000_0001u64
                        ^ pal_cache_key.rotate_left(13)
                        ^ ((u64::from(self.frame_type) & 0x1F) << 24)
                        ^ ((d.cursor as u64 & 0xFF) << 8);
                    for s in choice {
                        for &b in s.as_bytes() {
                            yn_key = (yn_key ^ u64::from(b)).wrapping_mul(0x1000_0000_01b3);
                        }
                        yn_key ^= 0xFF;
                    }
                    yn_key |= 1;
                    let cached_n = usize::from(save_cache.yes_no_tile_count);
                    if save_cache.yes_no_key == yn_key
                        && cached_n > 0
                        && next_tile + cached_n <= MODE0_BG0_MAX_TILES
                    {
                        let base_t = next_tile;
                        for ti in 0..cached_n {
                            bg0_tiles_cb2[(base_t + ti) * 16..(base_t + ti + 1) * 16]
                                .copy_from_slice(&save_cache.yes_no_tiles[ti]);
                        }
                        for ty in 0..6usize {
                            for tx in 0..8usize {
                                let rel = save_cache.yes_no_sb[ty][tx];
                                bg0_sb[(8 + ty) * 32 + (20 + tx)] = if rel == 0 {
                                    0
                                } else {
                                    (13u16 << 12) | ((base_t as u16) + (rel - 1))
                                };
                            }
                        }
                        bg_palettes[13] = save_cache.yes_no_pal13;
                        next_tile += cached_n;
                        touched_pal = true;
                    } else {
                        let base_t = next_tile;
                        let c_stride = scratch_fb.width as usize;
                        for y in 0..48usize {
                            let row_start = (y * c_stride + 160) * 4;
                            scratch_fb.data[row_start..row_start + 64 * 4].fill(0);
                        }
                        crate::battle::set_user_frame_type(self.frame_type);
                        let labels: Vec<&str> = choice.iter().map(|s| s.as_str()).collect();
                        draw_yes_no_window_at(scratch_fb, &labels, d.cursor, 8);
                        super::field_message_game::quantize_scratch_rect_to_bg0(
                            scratch_fb,
                            160,
                            0,
                            8,
                            6,
                            20,
                            8,
                            13,
                            &mut bg_palettes[13],
                            bg0_sb,
                            bg0_tiles_cb2,
                            &mut next_tile,
                            &fade_bgr555,
                        );
                        let used = next_tile.saturating_sub(base_t);
                        if used > 0 && used <= save_cache.yes_no_tiles.len() {
                            for ti in 0..used {
                                save_cache.yes_no_tiles[ti].copy_from_slice(
                                    &bg0_tiles_cb2[(base_t + ti) * 16..(base_t + ti + 1) * 16],
                                );
                            }
                            for ty in 0..6usize {
                                for tx in 0..8usize {
                                    let entry = bg0_sb[(8 + ty) * 32 + (20 + tx)];
                                    let tid = usize::from(entry & 0x03FF);
                                    save_cache.yes_no_sb[ty][tx] = if entry == 0 || tid < base_t {
                                        0
                                    } else {
                                        ((tid - base_t) + 1) as u16
                                    };
                                }
                            }
                            save_cache.yes_no_pal13 = bg_palettes[13];
                            save_cache.yes_no_tile_count = used as u8;
                            save_cache.yes_no_key = yn_key;
                        }
                        touched_pal = true;
                    }
                }
            }
        }

        (if next_tile > 1 { next_tile } else { 0 }, touched_pal)
    }

    pub(crate) fn gba_mode0_door_anim_key(&self) -> u32 {
        match self.active_gba_door_anim() {
            Some((dx, dy, _, sheet)) => {
                0x8000_0000
                    | (((dx as u32) & 0x3FFF) << 16)
                    | (((dy as u32) & 0x3FFF) << 1)
                    | u32::from(sheet.double)
            }
            None => 0,
        }
    }

    #[allow(clippy::too_many_arguments)]
    #[cfg_attr(all(target_os = "none", target_arch = "arm"), instruction_set(arm::a32))]
    pub(crate) fn fill_gba_mode0_screenblocks_rect(
        &self,
        mx0: i32,
        mx1: i32,
        my0: i32,
        my1: i32,
        bg1_sb: &mut [u16; 1024],
        bg2_sb: &mut [u16; 1024],
        bg3_sb: &mut [u16; 1024],
    ) {
        let mut door_buf = [(0i32, 0i32); 2];
        let door_tiles: &[(i32, i32)] = match self.active_gba_door_anim() {
            Some((dx, dy, _, sheet)) if sheet.double => {
                door_buf = [(dx, dy - 1), (dx, dy)];
                &door_buf
            }
            Some((dx, dy, _, _)) => {
                door_buf[0] = (dx, dy);
                &door_buf[..1]
            }
            None => &[],
        };

        let (_, cur_sec) = self.map.tileset_key_strs();
        for my in my0..=my1 {
            for mx in mx0..=mx1 {
                let mut is_door = false;
                for &(dx, dy) in door_tiles {
                    if dx == mx && dy == my {
                        is_door = true;
                        break;
                    }
                }
                let mut planes = if is_door {
                    [[0; 4]; 3]
                } else {
                    let (src_map, lx, ly) = self.tile_source(mx, my);
                    let diff_sec = !core::ptr::eq(src_map, &self.map)
                        && src_map.tileset_key_strs().1 != cur_sec;
                    let block = src_map.block_at(lx, ly);
                    let id = GameMap::block_metatile_id(block);
                    let mut p = if let Some(mt) = src_map.metatile(id) {
                        mt.layer.bg_entries(&mt.entries)
                    } else {
                        [[0; 4]; 3]
                    };
                    if diff_sec {
                        for plane in &mut p {
                            for entry in plane {
                                if (*entry & 0x03FF) >= firered_data::NUM_TILES_IN_PRIMARY {
                                    *entry = 0;
                                }
                            }
                        }
                    }
                    p
                };
                let _ = &mut planes;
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
        mut lookup_cached: impl FnMut(u16, u64) -> Option<[u16; 16]>,
    ) {
        out.clear();
        let mut next_obj_tile = 0u16;
        let white_bars_white = self
            .encounter_intro
            .as_ref()
            .filter(|i| i.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES)
            .and_then(|i| i.bars.as_ref())
            .is_some_and(|b| b.phase() >= 3);
        let (fade_target, bg_fade, obj_fade) = if white_bars_white {
            (crate::fade::FadeColor::White, 16, 16)
        } else if let Some(arr) = &self.new_game_arrival {
            let (bg, obj) = arr.coefficients();
            (crate::fade::FadeColor::Black, bg, obj)
        } else {
            self.field_palette_fade()
        };
        let (global_coeff, global_target5) = if self.fade_level <= 0.0 {
            (0u8, [0i32, 0i32, 0i32])
        } else {
            let gc =
                firered_data::platform::round_f32_i32(self.fade_level.clamp(0.0, 1.0) * 16.0) as u8;
            let (fr, fg, fbv) = self.fade_color;
            (
                gc,
                [
                    firered_data::platform::round_f32_i32(fr * 31.0),
                    firered_data::platform::round_f32_i32(fg * 31.0),
                    firered_data::platform::round_f32_i32(fbv * 31.0),
                ],
            )
        };

        let fade_pal_with = |unfaded: &[u16; 16], coeff: u8| -> [u16; 16] {
            if coeff == 0 && global_coeff == 0 {
                return *unfaded;
            }
            let mut out_pal = [0u16; 16];
            for idx in 1..16 {
                let mut c = bgr555_to_rgba(unfaded[idx]);
                if coeff != 0 {
                    c = crate::fade::blend_rgb(c, fade_target, coeff);
                }
                if global_coeff != 0 {
                    c.r = crate::fade::blend5(c.r, global_target5[0], global_coeff);
                    c.g = crate::fade::blend5(c.g, global_target5[1], global_coeff);
                    c.b = crate::fade::blend5(c.b, global_target5[2], global_coeff);
                }
                out_pal[idx] = rgba_to_bgr555(c);
            }
            out_pal
        };

        let ql_salt = if self.quest_log_playback.is_some() {
            (1u64 << 63)
                ^ (u64::from(self.quest_log_field.tint) << 58)
                ^ (u64::from(self.quest_log_field.tone) << 53)
                ^ (u64::from(self.quest_log_field.weather_darken) << 52)
        } else {
            0
        };

        // 0A. `PokeballsTrail` spinning `32×32` hardware Affine Double-Size OAM Pokéballs (prio 0):
        if let Some(trail) = self
            .trainer_intro
            .as_ref()
            .filter(|i| i.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES && !i.faded)
            .and_then(|i| i.trail.as_ref())
        {
            let table = firered_data::trig::sine_table();
            let key = 0x6800_0000_0000_0001u64 ^ ql_salt;
            let need_tiles = GbaSpriteDim::S32x32.tile_count_4bpp() as u16;
            for ball in trail.balls() {
                if !ball.active || out.len() >= 60 || next_obj_tile + need_tiles > 1024 {
                    continue;
                }
                let sx = ball.x - 32;
                let sy = ball.y - 32;
                if sx + 64 <= 0 || sx >= SCREEN_W || sy + 64 <= 0 || sy >= SCREEN_H {
                    continue;
                }
                let idx = ((ball.rot >> 8) & 0xFF) as usize;
                let sin_q8 = table[idx];
                let cos_q8 = table[(idx + 64) & 0xFF];
                let affine = Some([cos_q8, sin_q8, -sin_q8, cos_q8]);
                if let Some(unfaded_palette) = lookup_cached(need_tiles, key) {
                    out.push(GbaHwSprite {
                        x: sx as i16,
                        y: sy as i16,
                        priority: 0,
                        dim: GbaSpriteDim::S32x32,
                        cache_key: key,
                        owner_id: 0xFFFE,
                        palette: fade_pal_with(&unfaded_palette, obj_fade),
                        unfaded_palette,
                        tiles_4bpp: Vec::new(),
                        affine,
                    });
                    next_obj_tile += need_tiles;
                    continue;
                }
                let art = firered_data::battle_transition::SLIDING_POKEBALL;
                if let Some(mut sp) = quantize_rgba_sprite(
                    sx,
                    sy,
                    0,
                    GbaSpriteDim::S32x32,
                    key,
                    32,
                    32,
                    |x, y| {
                        let o = (y * 32 + x) * 4;
                        Rgba::new(art[o], art[o + 1], art[o + 2], art[o + 3])
                    },
                ) {
                    sp.palette = fade_pal_with(&sp.unfaded_palette, obj_fade);
                    sp.affine = affine;
                    out.push(sp);
                    next_obj_tile += need_tiles;
                }
            }
        }

        // 0B. `showmonpic` / `OpenMuseumFossilPic` `64×64` priority-0 OAM sprite(s):
        if self.field_pictures.has_visible_sprite() {
            let fade_obj = |mut c: Rgba| -> u16 {
                if obj_fade != 0 {
                    c = crate::fade::blend_rgb(c, fade_target, obj_fade);
                }
                if global_coeff != 0 {
                    c.r = crate::fade::blend5(c.r, global_target5[0], global_coeff);
                    c.g = crate::fade::blend5(c.g, global_target5[1], global_coeff);
                    c.b = crate::fade::blend5(c.b, global_target5[2], global_coeff);
                }
                rgba_to_bgr555(c)
            };
            self.field_pictures.collect_mode0_sprites(
                out,
                &mut next_obj_tile,
                &mut lookup_cached,
                fade_obj,
                ql_salt,
            );
        }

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
                        let key = 0xE000_0000_0000_0000u64 | ((frame_idx as u64) << 16);
                        let emote_owner_id = if self.vs_seeker_emotes.is_empty() {
                            0xFFFD
                        } else {
                            0xFFFE
                        };
                        let need_tiles = GbaSpriteDim::S16x16.tile_count_4bpp() as u16;
                        if next_obj_tile + need_tiles <= 1024 {
                            if let Some(unfaded_palette) = lookup_cached(need_tiles, key) {
                                out.push(GbaHwSprite {
                                    x: sx as i16,
                                    y: sy as i16,
                                    priority: 1,
                                    dim: GbaSpriteDim::S16x16,
                                    cache_key: key,
                                    owner_id: emote_owner_id,
                                    palette: fade_pal_with(&unfaded_palette, obj_fade),
                                    unfaded_palette,
                                    tiles_4bpp: Vec::new(),
                                    affine: None,
                                });
                                next_obj_tile += need_tiles;
                                continue;
                            }
                            if let Some(mut sp) = quantize_rgba_sprite(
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
                            ) {
                                sp.owner_id = emote_owner_id;
                                sp.palette = fade_pal_with(&sp.unfaded_palette, obj_fade);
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
        let mut npc_slot_idx = [u8::MAX; 64];
        let mut player_slot_idx = u8::MAX;
        for (slot, owner) in self.object_slots.iter().enumerate() {
            match *owner {
                Some(ObjectSlotOwner::Player) if player_slot_idx == u8::MAX => {
                    player_slot_idx = slot as u8;
                }
                Some(ObjectSlotOwner::Npc(i)) if i < 64 && npc_slot_idx[i] == u8::MAX => {
                    npc_slot_idx[i] = slot as u8;
                }
                _ => {}
            }
        }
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
            let (ux, uy, uw, uh) = self.field_sprite_unclamped_rect(sprite, cam_x, cam_y);
            if uw <= 0
                || uh <= 0
                || ux + uw <= 0
                || ux >= SCREEN_W
                || uy + uh <= 0
                || uy >= SCREEN_H
            {
                continue;
            }
            let priority = if !self.overlay_top {
                1
            } else {
                match sprite {
                    FieldSprite::Player => {
                        if (player_slot_idx as usize) < self.object_slots.len() {
                            self.fixed_sprite_priorities[player_slot_idx as usize].map_or_else(
                                || Self::render_priority(self.player_elevation.as_ref()),
                                |f| f.priority,
                            )
                        } else {
                            self.object_priority(ObjectSlotOwner::Player)
                        }
                    }
                    FieldSprite::Npc(i) => {
                        if i < 64 && (npc_slot_idx[i] as usize) < self.object_slots.len() {
                            let s = npc_slot_idx[i] as usize;
                            self.fixed_sprite_priorities[s].map_or_else(
                                || Self::render_priority(self.npcs[i].elevation.as_ref()),
                                |f| f.priority,
                            )
                        } else {
                            self.object_priority(ObjectSlotOwner::Npc(i))
                        }
                    }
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
                        && self.show_mon.is_none()
                        && uw <= 64
                        && uh <= 64 =>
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
                        | ((u64::from(self.player_animation.v_flip)) << 14);
                    (sx, sy, dim, key)
                }
                FieldSprite::Npc(i) if uw <= 64 && uh <= 64 => {
                    let npc = &self.npcs[i];
                    if !npc.active || npc.sprite_invisible {
                        continue;
                    }
                    let dim = GbaSpriteDim::pick(uw as u32, uh as u32);
                    let (frame_id, hflip) = (npc.animation.image, npc.animation.h_flip);
                    let sub_mode = if i < 64 && (npc_slot_idx[i] as usize) < self.object_slots.len()
                    {
                        self.object_subsprite_modes[npc_slot_idx[i] as usize]
                    } else {
                        self.object_subsprite_mode(ObjectSlotOwner::Npc(i))
                    };
                    let key = if self.gba_npc_uses_shared_gfx_cache(npc) {
                        let resolved_id = firered_data::object_graphics::ObjectGraphics::shared()
                            .resolve(npc.graphics_id.unwrap(), &self.vars);
                        0x2800_0000_0000_0000u64
                            | ((u64::from(sub_mode & 0xF)) << 36)
                            | ((u64::from(resolved_id)) << 20)
                            | ((u64::from(frame_id)) << 12)
                            | ((u64::from(hflip)) << 11)
                            | ((u64::from(npc.animation.v_flip)) << 10)
                    } else {
                        0x2000_0000_0000_0000u64
                            | ((i as u64) << 40)
                            | ((u64::from(sub_mode & 0xF)) << 36)
                            | ((u64::from(npc.bow.unwrap_or(0xFF) as u8)) << 28)
                            | ((u64::from(npc.graphics_id.unwrap_or(0xFF))) << 20)
                            | ((u64::from(frame_id)) << 12)
                            | ((u64::from(hflip)) << 11)
                            | ((u64::from(npc.animation.v_flip)) << 10)
                            | ((npc.facing as u64 & 3) << 8)
                            | ((u64::from(npc.walking_to.is_some())) << 7)
                            | ((u64::from(npc.walk_parity)) << 6)
                    };
                    (ux, uy, dim, key)
                }
                FieldSprite::Rustle(i) => {
                    let Some(r) = self.grass_rustles.get(i) else { continue };
                    let sx = r.tx * MT - cam_x;
                    let sy = r.ty * MT - cam_y;
                    let pic = Self::grass_rustle_picture(r);
                    let key = 0x3000_0000_0000_0000u64 | ((pic as u64) << 16);
                    (sx, sy, GbaSpriteDim::S16x16, key)
                }
                FieldSprite::Shadow(i) => {
                    let Some(s) = self.field_shadows.get(i) else { continue };
                    let (sw, sh, _) = firered_data::field_shadows::mask(s.info.size);
                    let sx = s.position.0 - sw as i32 / 2 - cam_x;
                    let sy = s.position.1 - sh as i32 / 2 - cam_y;
                    let dim = GbaSpriteDim::pick(sw as u32, sh as u32);
                    let key = 0x4000_0000_0000_0000u64 | ((u64::from(s.info.size)) << 16);
                    (sx, sy, dim, key)
                }
                _ => {
                    let bx0 = ux.clamp(0, SCREEN_W);
                    let by0 = uy.clamp(0, SCREEN_H);
                    let bx1 = (ux + uw).clamp(0, SCREEN_W);
                    let by1 = (uy + uh).clamp(0, SCREEN_H);
                    if bx0 >= bx1 || by0 >= by1 {
                        continue;
                    }
                    let w = (bx1 - bx0).min(64) as u32;
                    let h = (by1 - by0).min(64) as u32;
                    let dim = GbaSpriteDim::pick(w, h);
                    (bx0, by0, dim, 0)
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
            let owner_id = match sprite {
                FieldSprite::Player => u16::MAX,
                FieldSprite::Npc(i) => i.min(0xFCFF) as u16,
                FieldSprite::Rustle(i) if i < 256 => 0xFE00 | (i as u16),
                FieldSprite::Shadow(i) if i < 256 => 0xFD00 | (i as u16),
                _ => 0xFFFE,
            };
            if key != 0 {
                key ^= ql_salt;
                if let Some(unfaded_palette) = lookup_cached(need_tiles, key) {
                    out.push(GbaHwSprite {
                        x: sx as i16,
                        y: sy as i16,
                        priority,
                        dim,
                        cache_key: key,
                        owner_id,
                        palette: fade_pal_with(&unfaded_palette, obj_fade),
                        unfaded_palette,
                        tiles_4bpp: Vec::new(),
                        affine: None,
                    });
                    next_obj_tile += need_tiles;
                    continue;
                }
            }
            if self.quest_log_playback.is_none() {
                let fast_native = match sprite {
                    FieldSprite::Player
                        if !self.player_riding
                            && self.surf_blob.is_none()
                            && self.fly_flow.is_none()
                            && self.show_mon.is_none() =>
                    {
                        let id = self.player_graphics_id();
                        let (pic, hflip) = self.player_frame();
                        Some((id, pic as u16, hflip, self.player_animation.v_flip))
                    }
                    FieldSprite::Npc(i)
                        if uw == dw as i32
                            && uh == dh as i32
                            && self.gba_npc_uses_shared_gfx_cache(&self.npcs[i])
                            && self.npcs[i].bow.is_none()
                            && match self.npc_subsprite_geometry(i) {
                                None => true,
                                Some((parts, _, _)) => {
                                    Self::gba_is_contiguous_vertical_subsprites(parts, dw, dh)
                                }
                            } =>
                    {
                        let npc = &self.npcs[i];
                        npc.graphics_id.map(|id| {
                            (
                                id,
                                u16::from(npc.animation.image),
                                npc.animation.h_flip,
                                npc.animation.v_flip,
                            )
                        })
                    }
                    _ => None,
                };
                if let Some((gfx_id, pic_idx, hflip, vflip)) = fast_native {
                    if let Some(indexed) = firered_data::object_pictures::ObjectPictures::shared()
                        .get_indexed(gfx_id, &self.vars, pic_idx)
                    {
                        let tw = indexed.width / 8;
                        let th = indexed.height / 8;
                        let total_tiles = tw * th;
                        if indexed.width == dw as usize
                            && indexed.height == dh as usize
                            && indexed.raw_4bpp.len() >= total_tiles * 32
                        {
                            let tag = firered_data::object_graphics::ObjectGraphics::shared()
                                .palette_tag(gfx_id, &self.vars);
                            if let Some(mut unfaded_palette) =
                                firered_data::object_palettes::raw_palette(tag)
                            {
                                unfaded_palette[0] = 0;
                                for c in &mut unfaded_palette[1..] {
                                    *c &= 0x7FFF;
                                }
                                let mut tiles_4bpp = vec![0u16; total_tiles * 16];
                                if !hflip && !vflip {
                                    for k in 0..(total_tiles * 16) {
                                        tiles_4bpp[k] = u16::from_le_bytes([
                                            indexed.raw_4bpp[k * 2],
                                            indexed.raw_4bpp[k * 2 + 1],
                                        ]);
                                    }
                                } else {
                                    let sw = |b: u8| (b << 4) | (b >> 4);
                                    for ty in 0..th {
                                        let sty = if vflip { th - 1 - ty } else { ty };
                                        for tx in 0..tw {
                                            let stx = if hflip { tw - 1 - tx } else { tx };
                                            let src_t = &indexed.raw_4bpp
                                                [(sty * tw + stx) * 32..(sty * tw + stx + 1) * 32];
                                            let dst_t = &mut tiles_4bpp
                                                [(ty * tw + tx) * 16..(ty * tw + tx + 1) * 16];
                                            for py in 0..8usize {
                                                let spy = if vflip { 7 - py } else { py };
                                                let r = spy * 4;
                                                if hflip {
                                                    dst_t[py * 2] = u16::from_le_bytes([
                                                        sw(src_t[r + 3]),
                                                        sw(src_t[r + 2]),
                                                    ]);
                                                    dst_t[py * 2 + 1] = u16::from_le_bytes([
                                                        sw(src_t[r + 1]),
                                                        sw(src_t[r]),
                                                    ]);
                                                } else {
                                                    dst_t[py * 2] = u16::from_le_bytes([
                                                        src_t[r],
                                                        src_t[r + 1],
                                                    ]);
                                                    dst_t[py * 2 + 1] = u16::from_le_bytes([
                                                        src_t[r + 2],
                                                        src_t[r + 3],
                                                    ]);
                                                }
                                            }
                                        }
                                    }
                                }
                                let palette = fade_pal_with(&unfaded_palette, obj_fade);
                                out.push(GbaHwSprite {
                                    x: sx as i16,
                                    y: sy as i16,
                                    priority,
                                    dim,
                                    cache_key: key,
                                    owner_id,
                                    palette,
                                    unfaded_palette,
                                    tiles_4bpp,
                                    affine: None,
                                });
                                next_obj_tile += need_tiles;
                                continue;
                            }
                        }
                    }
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

            if let Some(mut sp) = quantize_rgba_sprite(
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
            ) {
                sp.owner_id = owner_id;
                sp.palette = fade_pal_with(&sp.unfaded_palette, obj_fade);
                out.push(sp);
                next_obj_tile += need_tiles;
            }
        }

        // 3. Open/close door animation (`16×16` or `16×32` hardware OAM sprite behind actors):
        if out.len() < 63 {
            if let Some((dx, dy, img, sheet)) = self.active_gba_door_anim() {
                let dim = if sheet.double {
                    GbaSpriteDim::S16x32
                } else {
                    GbaSpriteDim::S16x16
                };
                let (dw, dh) = dim.size_px();
                let sx = dx * MT - cam_x;
                let top = if sheet.double { dy * MT - MT } else { dy * MT };
                let sy = top - cam_y;
                let need_tiles = dim.tile_count_4bpp() as u16;
                if sx + (dw as i32) > 0
                    && sx < SCREEN_W
                    && sy + (dh as i32) > 0
                    && sy < SCREEN_H
                    && next_obj_tile + need_tiles <= 1024
                {
                    let key = 0x5000_0000_0000_0000u64
                        ^ ((sheet.pixels.as_ptr() as usize as u64) << 16)
                        ^ ((img as u64 & 0xF) << 12)
                        ^ ql_salt;
                    if let Some(unfaded_palette) = lookup_cached(need_tiles, key) {
                        out.push(GbaHwSprite {
                            x: sx as i16,
                            y: sy as i16,
                            priority: 2,
                            dim,
                            cache_key: key,
                            owner_id: 0xFFFE,
                            palette: fade_pal_with(&unfaded_palette, bg_fade),
                            unfaded_palette,
                            tiles_4bpp: Vec::new(),
                            affine: None,
                        });
                    } else {
                        canvas.fill_rect(0, 0, dw as u32, dh as u32, Rgba::new(0, 0, 0, 0));
                        self.draw_door_anim(canvas, cam_x + sx, cam_y + sy, dx, dy, img, sheet);
                        if let Some(mut sp) = quantize_rgba_sprite(
                            sx,
                            sy,
                            2,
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
                        ) {
                            sp.palette = fade_pal_with(&sp.unfaded_palette, bg_fade);
                            out.push(sp);
                        }
                    }
                }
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
) -> Option<GbaHwSprite> {
    let mut unfaded_palette = [0u16; 16];
    let mut pal_len = 1usize; // slot 0 = transparent
    let mut any_opaque = false;
    let tiles_x = w / 8;
    let tiles_y = h / 8;
    let mut tiles_4bpp = vec![0u16; tiles_x * tiles_y * 16];
    let mut mru0_bgr = 0xFFFFu16;
    let mut mru0_slot = 0u8;
    let mut mru1_bgr = 0xFFFFu16;
    let mut mru1_slot = 0u8;

    for ty in 0..tiles_y {
        for tx in 0..tiles_x {
            let mut indexed = [0u8; 64];
            for py in 0..8 {
                for px in 0..8 {
                    let c = pixel_at(tx * 8 + px, ty * 8 + py);
                    if c.a == 0 {
                        continue;
                    }
                    any_opaque = true;
                    let bgr = rgba_to_bgr555(c);
                    let slot = if bgr == mru0_bgr {
                        mru0_slot
                    } else if bgr == mru1_bgr {
                        let s = mru1_slot;
                        mru1_bgr = mru0_bgr;
                        mru1_slot = mru0_slot;
                        mru0_bgr = bgr;
                        mru0_slot = s;
                        s
                    } else {
                        let s = if let Some(pos) =
                            unfaded_palette[1..pal_len].iter().position(|&p| p == bgr)
                        {
                            (pos + 1) as u8
                        } else if pal_len < 16 {
                            let idx = pal_len;
                            unfaded_palette[idx] = bgr;
                            pal_len += 1;
                            idx as u8
                        } else {
                            // Nearest BGR555 fallback if >15 colors:
                            let mut best = 1usize;
                            let mut best_d = u32::MAX;
                            for cand in 1..16 {
                                let p = unfaded_palette[cand];
                                let dr = i32::from(bgr & 31) - i32::from(p & 31);
                                let dg = i32::from((bgr >> 5) & 31) - i32::from((p >> 5) & 31);
                                let db = i32::from((bgr >> 10) & 31) - i32::from((p >> 10) & 31);
                                let d = (dr * dr + dg * dg + db * db) as u32;
                                if d < best_d {
                                    best_d = d;
                                    best = cand;
                                }
                            }
                            best as u8
                        };
                        mru1_bgr = mru0_bgr;
                        mru1_slot = mru0_slot;
                        mru0_bgr = bgr;
                        mru0_slot = s;
                        s
                    };
                    indexed[py * 8 + px] = slot;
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
        owner_id: 0xFFFE,
        palette: unfaded_palette,
        unfaded_palette,
        tiles_4bpp,
        affine: None,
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

        let mut lab_mode0 = 0u32;
        let mut lab_bg0_overlays = 0u32;
        let mut lab_bg0_rebuilds = 0u32;
        let mut last_bg0_gen = 0u64;
        let mut bg0_sb = [0u16; 1024];
        let mut bg0_tiles = Box::new([0u16; MODE0_BG0_MAX_TILES * 16]);
        let mut bg_pals = [[0u16; 16]; 16];
        let mut scratch_fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(240, 160),
            Rgba::BLACK,
        );

        for frame in 0..4000u32 {
            let mut input = InputState::new();
            if frame < 48 {
                input.press(GbButton::Up);
            } else if frame % 6 == 2 {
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

            let in_lab = g.map.name() == "PalletTown_ProfessorOaksLab";
            let in_pallet = g.map.name() == "PalletTown";

            if let Some(view) = g.gba_field_view() {
                if in_lab {
                    lab_mode0 += 1;
                    let bg0_gen = view.bg0_overlay_generation();
                    if bg0_gen != 0 {
                        lab_bg0_overlays += 1;
                        if bg0_gen != last_bg0_gen {
                            let (n_tiles, _) = view.fill_bg0_overlay(
                                &mut bg0_sb,
                                &mut bg0_tiles,
                                &mut scratch_fb,
                                &mut bg_pals,
                            );
                            assert!(n_tiles > 14, "expected Mode 0 BG0 dialogue tiles at f={frame}");
                            lab_bg0_rebuilds += 1;
                        }
                    }
                    last_bg0_gen = bg0_gen;
                }
                was_mode3 = false;
                last_static = None;
                last_underlay = None;
                continue;
            }
            if !was_mode3 {
                last_static = None;
                last_underlay = None;
            }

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
            "[DIAG] pallet_mode3={pallet_mode3} pallet_fast={pallet_fast} lab_mode0={lab_mode0} lab_bg0_overlays={lab_bg0_overlays} lab_bg0_rebuilds={lab_bg0_rebuilds} lab_mode3={lab_mode3} lab_static={lab_static} lab_inc={lab_inc} lab_full={lab_full} misses={miss_reasons:?}"
        );
        assert!(
            lab_mode0 > 300 && lab_bg0_overlays > 100 && lab_bg0_rebuilds * 2 < lab_bg0_overlays,
            "expected Oak Lab dialogue to run in Hardware Mode 0 BG0 with cached generations: lab_mode0={lab_mode0} lab_bg0_overlays={lab_bg0_overlays} lab_bg0_rebuilds={lab_bg0_rebuilds} lab_mode3={lab_mode3}"
        );
    }
}
