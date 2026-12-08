use super::*;

impl FireRedGame {
    pub(super) fn draw_active_menu(&mut self,fb:&mut FrameBuffer)->bool {
        if let Some(menu) = &self.menu {
            let card_bg_fade = if cfg!(target_os = "none") {
                None
            } else {
                self.pokedex_field_coeffs()
                    .or_else(|| self.trainer_card_field_coeffs())
                    .map(|(bg, _)| bg)
            };
            let mut card_overlay = card_bg_fade.map(|_| FrameBuffer::new(
                dotzuki_engine::render_config::RenderConfig::new(240,160), Rgba::new(0,0,0,0)));
            let party = std::mem::take(&mut self.party);
            // The habitat page's markers (`firered_data::dex_area`): the wild
            // tables walked through each map's own section. Only that page
            // needs them, so the walk runs while it is up.
            let dex_area_markers: Vec<firered_data::dex_area::AreaMarker> =
                match menu.state {
                    crate::battle::MenuState::DexArea => menu
                        .detail_species
                        .as_deref()
                        .map(|sp| firered_data::dex_area::markers_for_set(
                            sp, &self.encounters, self.vars.get("VAR_ALTERING_CAVE_WILD_SET")))
                        .unwrap_or_default(),
                    _ => Vec::new(),
                };
            // A live box prints over the menu's own window 7 (the learn-move
            // screen's message line).
            let overlay: Option<String> = self
                .dialogue
                .as_ref()
                .map(|d| d.current().join("\n"));
            let overlay_choice: Option<(Vec<String>, usize)> = self
                .dialogue
                .as_ref()
                .and_then(|d| d.choice.clone().map(|c| (c, d.cursor)));
            let displayed_party = match &self.native_party_mail_take {
                Some(host) => host.displayed_party(&party),
                None => match &self.native_party_item_give {
                    Some(host) => host.displayed_party(&party),
                    None => self.native_mailbox_party_for_drawing(&party),
                },
            };
            let custom_card = matches!(menu.state,crate::battle::MenuState::Player)
                && (self.studio_card_assets.is_some() || self.studio_card_layout.is_some());
            let card_underlay = custom_card.then(||card_overlay.as_ref().map_or_else(||fb.data.clone(),|f|f.data.clone()));
            menu.draw_with_catalog(
                &self.pokedex,
                card_overlay.as_mut().unwrap_or(&mut *fb),
                &displayed_party,
                self.money,
                &self.bag,
                &self.items,
                &self.dex_seen,
                &self.dex_caught,
                self.dex_personalities,
                self.pokedex.preview_dex_entries().as_deref().unwrap_or(&self.dex_entries),
                &self.footprints,
                &dex_area_markers,
                self.pokedex.preview_icons_ref().unwrap_or(&self.icons),
                &self.player_name,
                self.trainer_id,
                self.play_hours(),
                self.play_minutes(),
                self.player_female,
                &self.defeated_trainers,
                firered_data::region_map::section_of_map(self.map.name()),
                &self.story_flags,
                overlay.as_deref(),
                overlay_choice.as_ref(),
            );
            if custom_card {
                let target=card_overlay.as_mut().unwrap_or(&mut *fb);
                if let Some(underlay)=card_underlay { target.data=underlay; }
                let card_name=if self.player_name.is_empty() {"RED"} else {&self.player_name};
                crate::battle::draw_trainer_card_with_layout(target,card_name,self.trainer_id,self.money,
                    self.play_hours(),self.play_minutes(),self.dex_caught.len(),self.has_flag("FLAG_SYS_POKEDEX_GET"),
                    self.player_female,0,&self.defeated_trainers,menu.frame,self.studio_card_assets.as_deref(),self.studio_card_layout.as_deref());
                if menu.trainer_card_back {
                    crate::battle::draw_trainer_card_back_with_layout(target,&self.player_name,self.player_female,
                        ["VAR_HOF_BRAG_STATE","VAR_EGG_BRAG_STATE","VAR_LINK_WIN_BRAG_STATE"].map(|id|self.vars.get(id)),
                        &self.game_stats,self.studio_card_assets.as_deref(),self.studio_card_layout.as_deref());
                    if let Some(photo)=&self.trainer_card_photo {
                        crate::battle::draw_trainer_card_photo(target,photo,self.vars.get("VAR_TRAINER_CARD_MON_ICON_TINT_IDX"),
                            self.pokedex.preview_icons_ref().unwrap_or(&self.icons));
                    }
                }
            }
            drop(displayed_party);
            self.party = party;
            self.draw_native_mailbox_party_message(fb);
            if let Some(host) = &self.native_party_mail_take { host.draw(self, fb); }
            if let Some(host) = &self.native_party_item_give { host.draw(self, fb); }
            if let Some(overlay) = card_overlay {
                let bg = card_bg_fade.unwrap();
                for y in 0..160 { for x in 0..240 {
                    let color = overlay.get_pixel(x,y).unwrap();
                    if color.a != 0 { fb.set_pixel(x,y,crate::fade::blend_rgb(color,crate::fade::FadeColor::Black,bg)); }
                }}
                return true;
            }
            if let Some((elapsed, dialogue)) = &self.encounter_flute_message {
                if *elapsed >= 8 {
                    // DisplayItemMessageInBag opens sWindowTemplates[5]:
                    // (2,15), 26x4, its standard message frame.
                    crate::battle::draw_std_window(fb,10,114,229,157);
                    let mut budget = dialogue.revealed;
                    for (row,line) in dialogue.current().lines.iter().take(2).enumerate() {
                        let shown: String = line.chars().take(budget).collect();
                        crate::battle::draw_text_shadow_ls(fb,16,122+row as i32*16,&shown,
                            Rgba::rgb(99,99,99),Rgba::rgb(214,214,206),0);
                        budget = budget.saturating_sub(line.chars().count());
                    }
                    if dialogue.printer_waits_with_arrow() && !dialogue.cursor_hidden {
                        let lines = &dialogue.current().lines;
                        let row = lines.len().saturating_sub(1).min(1);
                        let width: i32 = lines.get(row).map(|line| line.chars().map(|ch|
                            firered_data::LatinFont::code_char(ch).map(|c|
                                firered_data::LatinFont::width(c) as i32).unwrap_or(8)).sum()).unwrap_or(0);
                        draw_text_cursor(fb,16+width,122+row as i32*16,text_cursor_y2(dialogue.wait_frames),0,[0,0,0],0);
                    }
                }
            }
            return true;
        }
        false
    }

    /// Draw the current screen into the framebuffer.
    pub fn draw(&mut self, fb: &mut FrameBuffer) {
        self.clear_dialogue_pointer_frame();
        if self.draw_native_fame_checker_help(fb) { return; }
        if self.help.draw_if_owned(fb) { return; }
        let rewind_help_tick = self.help.video_state == 1 && self.play_frames > 0;
        if rewind_help_tick {
            self.play_frames -= 1;
        }
        self.draw_game_frame(fb);
        self.draw_quest_log_playback(fb);
        if rewind_help_tick {
            self.play_frames += 1;
        }
    }

    pub(super) fn draw_game_frame(&mut self, fb: &mut FrameBuffer) {
        if let Some(menu)=&self.studio_interface{menu.draw(fb);return;}
        if self.fly_loading() {fb.clear(Rgba::BLACK);return;}
        if self.flash_move_loading() {fb.clear(Rgba::BLACK);return;}
        if self.escalator_loading() {fb.clear(Rgba::BLACK);return;}

        if self.soft_reset_requested {
            fb.clear(Rgba::BLACK);
            return;
        }
        if self.draw_native_battle_reshow(fb){return;}
        if self.draw_native_mail_read(fb) { return; }
        if self.draw_teachy_tv(fb) { return; }
        if self.slot_machine_callback_started && self.slot_machine_callbacks >= 2 {
            if let Some(machine) = &self.slots { machine.draw(fb, self.coins); return; }
        }
        if self.slot_machine_return.as_ref().is_some_and(|r| r.state < 4) {
            fb.clear(Rgba::BLACK);
            return;
        }
        if let Some(screen) = &self.pokedex_screen { screen.draw(fb); return; }
        if self.pokedex_return.as_ref().is_some_and(|r| r.state < 4) {
            fb.clear(Rgba::BLACK); return;
        }
        if let Some(card) = &self.trainer_card { card.draw_with_custom(fb,self.studio_card_assets.as_deref(),self.studio_card_layout.as_deref()); return; }
        if self.trainer_card_return.as_ref().is_some_and(|returning| returning.state < 4) {
            fb.clear(Rgba::BLACK);
            return;
        }
        if let Some(screen) = &self.hall_of_fame_screen {
            screen.draw(fb);
            return;
        }
        if let Some(screen) = &self.hall_of_fame_pc {
            match screen.owner() {
                crate::hall_of_fame_pc::Owner::Hof => { screen.draw(fb); return; }
                crate::hall_of_fame_pc::Owner::ReturnField if self.hall_of_fame_pc_return.as_ref().is_none_or(|(state,_)| *state < 4) => {
                    fb.clear(Rgba::BLACK); return;
                }
                _ => {}
            }
        }
        if let Some(WarpAnim {kind:WarpKind::FlashExit {task},..})=&self.warp_anim {
            task.draw(fb);return;
        }
        if let Some(WarpAnim {kind:WarpKind::FlashEnter {task},..})=&self.warp_anim {
            task.draw(fb);return;
        }
        if let Some(WarpAnim {kind:WarpKind::CavePreview {task},..})=&self.warp_anim {
            task.draw(fb);return;
        }
        // Egg-hatch cutscene replaces the world screen.
        if let Some(ScriptOverlay::TowerRecords(screen)) = &self.script_overlay {
            if !screen.draws_field() { screen.draw(fb); return; }
        }
        if self.draw_egg_hatch_owner(fb) { return; }
        if self.draw_trade_return(fb) { return; }
        if self.script_overlay.is_none() && self.evolution_scene.is_none() && self.draw_link_owner(fb) { return; }
        if self.draw_field_naming(fb) { return; }
        if self.draw_field_easy_chat(fb) { return; }
        if self.draw_diploma(fb) { return; }
        if self.draw_caught_naming(fb) { return; }
        if self.battle_move_learning {
            if self.draw_active_menu(fb) {return;}
            let fade = self.native_battle_learn.as_ref().filter(|p|p.fading_to_summary()).and_then(|_| {
                self.battle.as_ref().and_then(|b|b.learning_summary_published_fade())
                    .or_else(||self.double_battle.as_ref().and_then(|b|b.learning_summary_published_fade()))
            });
            if let Some(b)=self.battle.as_mut() {if let Some(fade)=fade {b.draw_learning_fade(fb,fade);}else{b.draw(fb);}}
            if let Some(b)=self.double_battle.as_ref() {if let Some(fade)=fade {b.draw_learning_fade(fb,fade);}else{b.draw(fb);}}
            if let Some(prompt)=self.native_battle_learn.as_ref() {prompt.draw(fb,fade);}
            return;
        }
        // Evolution's select-move summary returns to its own callback.
        if self.evolution_scene.as_ref().is_some_and(|ev|ev.phase==EVO_LEARN_MOVES)
            && self.draw_active_menu(fb) {return;}
        // Evolution cutscene replaces the world screen.
        if let Some(ev) = &self.evolution_scene {
            self.draw_evolution(fb, ev);
            return;
        }
        // `Task_NewGameScene` 的那一屏：整屏只有底色（VRAM 空着）。
        if let Some(ng) = &self.new_game {
            ng.draw(fb);
            return;
        }
        // New-game cut-scene replaces the world screen.
        if let Some(intro) = &self.intro {
            intro.draw(fb, &self.player_name, &self.rival_name);
            return;
        }
        // Doubles replace the overworld screen.
        if let Some(d) = &self.double_battle {
            d.draw(fb);
            return;
        }
        // Credits roll replaces the overworld screen.
        if let Some(c)=&self.authored_credits {c.draw(fb);return;}
        if let Some(c) = &self.credits {
            c.draw(fb);
            return;
        }
        // Battle replaces the overworld screen — its own exit fade included
        // (`BeginFastPaletteFade(3)`, M715). While a trainer battle's own
        // opening plays the battle is already built but must not draw yet: the
        // field keeps the frame (M728).
        if self.trainer_intro.is_none() && self.battle.is_some() {
            if let Some(b) = self.battle.as_mut() {
                b.draw_with_fast_fade(fb,self.battle_exit_fade.as_ref().map(|exit|&exit.fade));
            }
            // `Cmd_displaydexinfo`'s registration page rides *over* the battle
            // (M861): the battle has not ended while it is up, and the screen
            // the close rebuilds is this same battle. The page's own beats,
            // white-out blend and clear are the overlay's (battle.rs).
            if let Some(info) = self.battle.as_ref().and_then(|b| b.dex_info.as_ref()) {
                crate::battle::draw_dex_info_overlay_with_catalog(
                    &self.pokedex,
                    fb,
                    info,
                    &self.dex_seen,
                    &self.dex_caught,
                    {
                        let mut personalities = self.dex_personalities;
                        if let Some(b) = self.battle.as_ref() {
                            if b.caught_new_dex {
                                if let Some(caught) = b.caught.as_ref() { personalities.set(&caught.species,caught.personality); }
                            }
                        }
                        personalities
                    },
                    self.pokedex.preview_dex_entries().as_deref().unwrap_or(&self.dex_entries),
                    &self.footprints,
                    self.pokedex.preview_icons_ref().unwrap_or(&self.icons),
                );
            }
            self.apply_palette_fade(fb);
            return;
        }
        // Name-entry overlay covers the screen.
        if let Some(entry) = &self.name_entry {
            entry.draw(fb);
            return;
        }
        // Pokémon Center PC overlays the world.
        if self.berry_rankings {
            self.draw_berry_rankings(fb);
            return;
        }
        // The field terminal's root menu is drawn *over the field* (M889): the
        // ROM's `Task_PCMainMenu` opens it on the running map, so this one
        // waits for the world to be drawn (it is handled at the end of the
        // field frame, where the start menu is).  Every other PC screen takes
        // the whole frame — the bedroom's menu and the storage pages all draw
        // over the black the turn-on leaves — and so does this one while the
        // turn-on or the turn-off is in flight.
        if self
            .pc_menu
            .as_ref()
            .is_some_and(|p| !p.over_the_field()) && (self.native_mailbox.is_none() || self.native_mailbox_items_active())
        {
            self.draw_pc_overlay(fb);
            return;
        }
        // Elevator floor-select overlays the world.
        if let Some(em) = &self.elevator_menu {
            em.draw(fb);
            return;
        }
        // Full-screen menus/subscreens own the entire 240x160 frame; skip
        // rebuilding hidden field BG layers underneath them when no higher-priority
        // child screen or field fade owns the frame.
        if self.whiteout_blackout.is_none()
            && self.whiteout_text.is_none()
            && self.photo_flash.is_none()
            && self.quest_log_playback.is_none()
            && self.encounter_intro.is_none()
            && self.trainer_intro.is_none()
            && self.easy_chat.is_none()
            && self.mail_view.is_none()
            && self.native_party_choose.is_none()
            && self.native_move_relearner.is_none()
            && self.native_move_deleter.is_none()
            && self.native_field_tutor.is_none()
            && self.native_fame_checker.is_none()
        {
            if self.draw_native_party_bag(fb) {
                return;
            }
            if self.pouch.is_none()
                && self.shop.is_none()
                && self.pc_menu.is_none()
                && self.native_mailbox.is_none()
                && self.pokedex_field_coeffs().is_none()
                && self.trainer_card_field_coeffs().is_none()
                && self.restored_field_coeffs.is_none()
                && self.escalator_field_fade().is_none()
                && self.party_choose_field_coeffs().is_none()
                && self.move_relearner_field_coeffs().is_none()
                && self.menu.as_ref().is_some_and(|menu| {
                    matches!(
                        menu.state,
                        crate::battle::MenuState::Summary
                            | crate::battle::MenuState::Option
                            | crate::battle::MenuState::Bag
                            | crate::battle::MenuState::Party
                            | crate::battle::MenuState::MonMenu
                            | crate::battle::MenuState::MailMenu { .. }
                            | crate::battle::MenuState::ItemMenu { .. }
                            | crate::battle::MenuState::Dex
                            | crate::battle::MenuState::DexCategory
                            | crate::battle::MenuState::TownMap
                            | crate::battle::MenuState::Fame
                    ) || (matches!(
                        menu.state,
                        crate::battle::MenuState::DexDetail | crate::battle::MenuState::DexArea
                    ) && menu.detail_species.is_some())
                        || (menu.state == crate::battle::MenuState::MoveChoice
                            && !menu.move_choice_list.is_empty())
                })
            {
                self.draw_active_menu(fb);
                return;
            }
        }
        if self.whiteout_blackout.is_some() {
            fb.clear(self.sweet_scent_colour(Rgba::BLACK, false));
            return;
        }
        if let Some(text) = &self.whiteout_text {
            fb.clear(self.sweet_scent_colour(Rgba::BLACK, false));
            text.draw(fb);
            return;
        }
        // The shake task's pan rides the camera (`SetCameraPanning`,
        // src/field_specials.c:483-492, :1073-1081): M580.
        let (shake_x, mut shake_y) = self.field_shake.pan();
        if let Some(b) = self.deoxys_rock_burst.as_ref() {
            let strength = if b.frame < 122 { 4 } else { 4 - ((b.frame - 122) / 21).min(4) as i32 };
            if b.frame >= 2 { shake_y += if (b.frame / 2) % 2 == 1 { -strength } else { strength }; }
        }
        let cam_x = firered_data::platform::round_f32_i32(self.camera.position.x) + shake_x;
        let cam_y = firered_data::platform::round_f32_i32(self.camera.position.y) + shake_y + i32::from(self.fall_camera_pan) + self.deoxys_shatter.as_ref().map_or(0,|s|s.shake());

        // Door-warp overlay: (tile, image, sheet) while an open-door frame is
        // showing. Doors whose metatile has no anim sheet (cave doors, e.g.)
        // keep their static tile — the decomp's door anim declines them too.
        let door_anim = self
            .warp_anim
            .as_ref()
            .and_then(|w| door_anim_frame(Some(w)))
            .or_else(|| self.scene_door.as_ref().and_then(scene_door_frame))
            .and_then(|(dx, dy, img)| {
                let block = self.map.block_at(dx, dy);
                let metatile = GameMap::block_metatile_id(block);
                self.map.door_anim(metatile).map(|sheet| (dx, dy, img, sheet))
            });
        // The overlay replaces both layers of the door tile (and the tile
        // above for 1x2 doors): suppress them in the over-pass too.
        let mut door_buf = [(0i32, 0i32); 2];
        let door_tiles: &[(i32, i32)] = match &door_anim {
            Some((dx, dy, _, sheet)) if sheet.double => {
                door_buf = [(*dx, *dy - 1), (*dx, *dy)];
                &door_buf
            }
            Some((dx, dy, _, _)) => {
                door_buf[0] = (*dx, *dy);
                &door_buf[..1]
            }
            None => &[],
        };

        // Visible metatile range, padded by one for partial edges / tall sprites.
        let mx0 = cam_x.div_euclid(MT) - 1;
        let my0 = cam_y.div_euclid(MT) - 1;
        let mx1 = (cam_x + SCREEN_W).div_euclid(MT) + 1;
        let my1 = (cam_y + SCREEN_H).div_euclid(MT) + 1;

        let mut shop_return_banks = (cfg!(not(target_os = "none"))).then(|| {
            self.shop
                .as_ref()
                .filter(|s| s.returning.is_some() || s.phase == shop_menu::ShopPhase::EntryFade)
                .map(|_| vec![false; (SCREEN_W * SCREEN_H) as usize])
        }).flatten();
        let slice_x=self.slice_shift();
        if slice_x.is_none() && (self.overlay_top || self.weather_gamma.fog.is_some() || self.restored_field_coeffs.is_some() || self.escalator_field_fade().is_some() || self.hall_of_fame_field_coeffs().is_some() || self.photo_flash.is_some() || self.party_choose_field_coeffs().is_some() || self.move_relearner_field_coeffs().is_some() || shop_return_banks.is_some()) {
            if fb.width != SCREEN_W as u32 || fb.height != SCREEN_H as u32 {
                fb.clear(self.sweet_scent_colour(Rgba::BLACK, false));
            }
            self.draw_native_field_banked(fb,cam_x,cam_y,(mx0,my0,mx1,my1),door_tiles,
                door_anim.as_ref().map(|(x,y,img,sheet)|(*x,*y,*img,*sheet)),shop_return_banks.as_deref_mut());
            self.draw_deoxys_fragments(fb,cam_x,cam_y);
        } else {
            fb.clear(self.sweet_scent_colour(Rgba::BLACK, false));
        // Pass 1: everything behind the player.
        for my in my0..=my1 {
            for mx in mx0..=mx1 {
                if door_tiles.contains(&(mx, my)) {
                    continue;
                }
                self.draw_metatile(fb, mx, my, cam_x, cam_y, false);
            }
        }

        // Door open/close frames (field_door.c Task_AnimateDoor): the anim
        // sheet paints over the door tile, under the sprites.
        if let Some((dx, dy, img, sheet)) = &door_anim {
            self.draw_door_anim(fb, cam_x, cam_y, *dx, *dy, *img, sheet);
        }
        // Pass 3: top layers that occlude the player (tree canopies, roofs).
        // M1012: when `Slice` is running the two metatile passes are painted
        // back to back *before* the sprites, so the per-row scroll below sees
        // the whole map (the ROM's metatile is one BG — the "over" pass is
        // draw order, not a layer of its own) and the OBJ layer, which the ROM
        // never scrolls, is drawn after it. The one thing that costs: while the
        // push is on, the top halves no longer occlude the sprites (the tall
        // grass in front of the player's feet — docs/regression-m1012 §5.2).
        if slice_x.is_some() {
            if self.overlay_top {
                for my in my0..=my1 {
                    for mx in mx0..=mx1 {
                        if door_tiles.contains(&(mx, my)) {
                            continue;
                        }
                        self.draw_metatile(fb, mx, my, cam_x, cam_y, true);
                    }
                }
            }
            if let Some(x) = slice_x {
                slice_shift_rows(fb, x, 1..SCREEN_H);
            }
        }
        // Pass 2: every sprite of the objects' own pass — the NPCs, the
        // player, the tall grass rustles and the push's dust — in the ROM's
        // `SortSprites` order (M1004; see [`FireRedGame::field_sprite_order`]).
        // The port used to draw the whole NPC block and then the player on top
        // of it, which put the player in front of an NPC he is standing
        // *above*: the ROM ranks by `(oam.priority, subpriority)`, and the
        // walker lower on the screen has the smaller subpriority, so the NPC
        // wins that pair (`docs/regression-m1004`).
        self.draw_field_sprites(fb, cam_x, cam_y);
        self.draw_deoxys_fragments(fb, cam_x, cam_y);
        if slice_x.is_none() && self.overlay_top {
            for my in my0..=my1 {
                for mx in mx0..=mx1 {
                    if door_tiles.contains(&(mx, my)) {
                        continue;
                    }
                    self.draw_metatile(fb, mx, my, cam_x, cam_y, true);
                }
            }
        }

        }
        self.draw_studio_deoxys_fragments(fb,cam_x,cam_y);
        self.draw_itemfinder(fb);
        crate::field_weather::draw(fb, self.field_weather, self.play_frames);

        self.flash_screen.draw(fb);
        self.draw_flash_banner(fb,cam_x,cam_y);

        // The field move's "show mon" beat (M814): the streak wipe inside the
        // window and the mon sliding over it, taken here (above the field and
        // the cave mask — the ROM's BG0 carries its own palette bank 15).
        self.draw_show_mon(fb);

        // The wild encounter's own transition body (M723/M727): `Slice` slides
        // the field's rows apart (`Slice_Main` + `HBlankCB_Slice`,
        // src/battle_transition.c:2318-2387) and `ClockwiseWipe` blacks it out
        // from the centre outward (`Task_ClockwiseWipe`, :1207-1405). The port
        // has no scanline hardware, so both are post-passes over the field's
        // own pixels, taken before the overlays and the dialogue.
        if let Some(intro) = &self.encounter_intro {
            match intro.transition {
                firered_data::battle_transition::Transition::Slice => {
                    // M1012: the map layers were already scrolled inside the
                    // field's own passes (the OBJ layer must not move), so what
                    // is left here is row 0 — whose content scroll and window
                    // are its own two registers — and the bands the window
                    // blacks over the finished frame.
                    if intro.slice.effect_x > 0 {
                        self.slice_row0(fb, cam_y, intro.slice.row0_scroll(SCREEN_W));
                    }
                    slice_window(fb, intro.slice.effect_x,
                                 intro.slice.row0_window(SCREEN_W));
                }
                firered_data::battle_transition::Transition::ClockwiseWipe => {
                    if let Some(wipe) = &intro.wipe {
                        clockwise_wipe(fb, wipe);
                    }
                }
                firered_data::battle_transition::Transition::WhiteBarsFade => {
                    if let Some(bars) = &intro.bars {
                        white_bars_fade(fb, bars);
                    }
                }
                firered_data::battle_transition::Transition::GridSquares => {
                    if let Some(grid) = &intro.grid {
                        grid_squares(fb, grid);
                    }
                }
                firered_data::battle_transition::Transition::Wave => {
                    if let Some(wave) = &intro.wave {
                        wave_transition(fb, wave);
                    }
                }
                firered_data::battle_transition::Transition::Ripple => {
                    if let Some(ripple) = &intro.ripple {
                        row_offsets(fb, ripple.as_ref());
                    }
                }
                firered_data::battle_transition::Transition::Blur => {
                    if let Some(blur) = &intro.blur {
                        blur_transition(fb, blur);
                    }
                }
                _ => {}
            }
        }

        // The trainer battle's own body (M729): `B_TRANSITION_POKEBALLS_TRAIL`
        // sends five Poké Balls across the field, each leaving a four-tile-high
        // black bar behind it (the ROM writes those into its own BG0 layer, so
        // the field stays visible around them).
        if let Some(intro) = &self.trainer_intro {
            if let Some(trail) = &intro.trail {
                pokeballs_trail(fb, trail);
            }
            if let Some(angled) = &intro.angled {
                angled_wipes(fb, angled);
            }
            if let Some(shuffle) = &intro.shuffle {
                row_offsets(fb, shuffle.as_ref());
            }
            if let Some(swirl) = &intro.swirl {
                swirl_transition(fb, swirl);
            }
            if let Some(ripple) = &intro.ripple {
                row_offsets(fb, ripple.as_ref());
            }
            if let Some(grid) = &intro.grid {
                grid_squares(fb, grid);
            }
            if let Some(blur) = &intro.blur {
                blur_transition(fb, blur);
            }
            if let Some(big) = &intro.big {
                big_pokeball(fb, big);
            }
        }

        // The EASY CHAT write screen takes the whole screen (`DoEasyChatScreen`).
        if let Some(write) = &self.easy_chat {
            crate::easy_chat::draw(fb, &write.screen);
            return;
        }
        // The MAIL view takes the screen (`ReadMail`): the stationery, the
        // words and the sender line draw over the page that opened them (the
        // bag's own read or the party page's READ), which the ROM's fade
        // hides until the screen is up.
        if let Some(view) = &self.mail_view {
            crate::mail_view::draw(fb, &view.screen(), view.fade());
            return;
        }

        // The BERRY POUCH's own screen takes the bag's place: opened from the
        // KEY ITEMS pocket (`FieldUseFunc_BerryPouch` → `InitBerryPouchFromBag`),
        // it draws over everything and, since the ROM hands the close back to
        // `CB2_BagMenuFromStartMenu`, stepping aside reveals the bag again.
        if self.draw_native_party_choose(fb) { return; }
        if self.draw_move_relearner(fb) { return; }
        if self.draw_move_deleter(fb) { return; }
        if self.draw_native_field_tutor(fb) { return; }
        if let Some(scene)=&self.native_fame_checker {scene.draw(fb);return;}
        if self.draw_native_party_bag(fb) { return; }
        if let Some(pouch) = &self.pouch {
            pouch.draw(fb, self);
            return;
        }

        // Repaint the world before each shop frame so closing quantity and
        // confirmation windows cannot leave pixels from the previous frame.
        if let Some(shop) = &self.shop {
            let entry_fade=shop.phase==shop_menu::ShopPhase::EntryFade;
            if entry_fade {
                if let Some(banks)=&shop_return_banks {shop_video::fade_field(fb,banks,shop.video.visible);}
            }
            if matches!(shop.phase,shop_menu::ShopPhase::Entry|shop_menu::ShopPhase::EntryFade|shop_menu::ShopPhase::ReturnMessage)
                && shop.returning.is_none() {
                shop_video::draw_layer(fb,if entry_fade {shop.video.visible.0}else{0},|fb| {
                    self.draw_native_field_message(fb);
                    if !shop.return_message_started {
                        if let Some(d) = self.dialogue.as_ref().filter(|d|d.box_landed()) {
                            self.draw_dialogue(fb,d);
                        }
                    }
                });
            }
            shop_video::draw_layer(fb,if entry_fade {shop.video.visible.0}else{0},|fb|shop.draw(fb,self));
            if let Some(returning)=&shop.returning {
                if returning.state<5 {fb.clear(Rgba::BLACK);}
                else if let Some(banks)=&shop_return_banks {
                    shop_video::fade_field(fb,banks,returning.visible);
                }
            }
            return;
        }

        // The storage system's root menu over the field (M889): the ROM's
        // `Task_PCMainMenu` opens its two windows on the running map (and
        // locks the field's own controls), so like the start menu below it
        // draws here — after the world — instead of taking the screen.
        if self
            .pc_menu
            .as_ref()
            .is_some_and(|p| p.over_the_field()) && (self.native_mailbox.is_none() || self.native_mailbox_items_active())
        {
            self.draw_pc_overlay(fb);
            return;
        }

        if self.draw_native_mailbox(fb) { return; }

        // Start menu: a window over the world (the ROM draws the field
        // first and the menu window on top, so this must not return early).
        // Photo's live money/message windows belong to BG, independently of
        // the OBJ pixels underneath. Keep this layer transparent until it is
        // blended, rather than fading the already composited field again.
        let palette_field = (cfg!(not(target_os = "none")) && (self.photo_flash.is_some() || self.quest_log_playback.is_some() || self.restored_field_coeffs.is_some() || self.escalator_field_fade().is_some() || self.party_choose_field_coeffs().is_some() || self.move_relearner_field_coeffs().is_some())).then(|| {
            let field = fb.data.clone();
            fb.clear(Rgba::new(0, 0, 0, 0));
            field
        });
        if let Some(popup) = self.native_field_tasks.map_name_popup.as_ref().filter(|p| p.visible) {
            draw_map_name_banner(fb, BANNER_WINDOW_X, popup.screen_y(), &popup.text, popup.width, popup.text_area);
        }
        if self.draw_active_menu(fb) {
            self.finish_field_palette_windows(fb, palette_field);
            return;
        }
        // Growth banner after battles (level-up / learn / evolve).
        self.draw_notice(fb);

        // The save dialog's stats window (`PrintSaveStats`, src/start_menu.c:966):
        // `sSaveStatsWindowTemplate` = bg 0, (1, 1) 14x9, palette 13 — the std
        // frame around (8, 8) 112x72. The location line centres in FONT_NORMAL
        // with colour 8/9 (`sTextColor_LocationHeader`'s pair is overridden by
        // the string's own codes), and the four rows print FONT_SMALL at pen
        // y = 14, 28, 42, 56 with the labels at x = 2 and the values at x = 60
        // (`Menu_PrintFormatIntlPlayerName` for the name).
        if let Some(dlg) = self.save_dialog.as_ref().filter(|_| !self.pointer_controls_enabled()) {
            let (wx, wy) = (8i32, 8i32);
            draw_std_tiles_window(fb, wx, wy, 112, 72);
            let head_ink = Rgba::new(49, 82, 206, 255);
            let head_shadow = Rgba::new(165, 198, 247, 255);
            let (ink, shadow) = (text_window_ink(), text_window_shadow());
            let location = firered_data::region_map::section_of_map(self.map.name())
                .map(|s| s.name.to_string())
                .unwrap_or_default();
            let width: i32 = firered_data::font::LatinFont::expand_codes(&location)
                .iter()
                .map(|c| firered_data::font::LatinFont::width(*c) as i32)
                .sum();
            crate::battle::draw_text_shadow_ls(
                fb,
                wx + (112 - width) / 2,
                wy,
                &location,
                head_ink,
                head_shadow,
                0,
            );
            let small = |fb: &mut FrameBuffer, x: i32, y: i32, s: &str| {
                crate::battle::draw_text_small(fb, x, y, s, ink, shadow);
            };
            small(fb, wx + 2, wy + 14, "PLAYER");
            // The name is the one value in FONT_NORMAL
            // (`Menu_PrintFormatIntlPlayerName`, src/menu2.c:495-511).
            crate::battle::draw_text_shadow_ls(
                fb,
                wx + 60,
                wy + 14,
                &self.player_name.clone(),
                ink,
                shadow,
                0,
            );
            small(fb, wx + 2, wy + 28, "BADGES");
            small(fb, wx + 60, wy + 28, &format!("{}", self.badge_count()));
            let mut y = 42;
            if self.story_flags.iter().any(|f| f == "got_pokedex") {
                small(fb, wx + 2, wy + 42, "POKéDEX");
                small(fb, wx + 60, wy + 42, &format!("{}", self.dex_caught.len()));
                y = 56;
            }
            small(fb, wx + 2, wy + y, "TIME");
            small(
                fb,
                wx + 60,
                wy + y,
                &format!("{}:{:02}", self.play_hours(), self.play_minutes()),
            );
            let _ = dlg;
        }

        // Trainer sight: the exclamation hangs over the trainer while the
        // ritual runs — it is the same `npc_emote` bubble the movement
        // actions raise (`FieldEffectStart(FLDEFF_EXCLAMATION_MARK_ICON)`,
        // src/trainer_see.c:298-299), drawn further down this function.

        // The heal/record effect's balls and monitor (M647/M649, M790):
        // `FldEff_PokecenterHeal` places them at (93, 36) / (128, 24) and
        // `FldEff_HallOfFameRecord` at (117, 60) / (120, 25), all with
        // `coordOffsetEnabled` left FALSE, so `UpdateOamCoords` draws them in
        // *screen* space — they do not ride the camera (src/sprite.c:339-355),
        // and the anchors are the sprites' centres, half a sprite in from their
        // top-left corners (`centerToCornerVec`, :141-161 — (-4, -4) for 8x8,
        // (-16, -8) for 32x16, (-8, -8) for 16x16). The ROM's own frames put
        // the ball's first pixel at (92, 33) and the Center monitor's at
        // (115, 20), with the camera wherever the player left it
        // (docs/regression-m649).
        if let Some(h) = &self.poke_heal {
            let ball_art = firered_data::field_art::heal_ball();
            let center_art = firered_data::field_art::heal_monitor();
            let hof_art = firered_data::field_art::hof_monitor();
            let pal = ball_art.palette;
            let blit = |fb: &mut FrameBuffer,
                        gfx: &[u8],
                        pal: &[[u8; 3]; 16],
                        base: usize,
                        w: usize,
                        hh: usize,
                        x: i32,
                        y: i32,
                        glowing: bool| {
                for gy in 0..hh as i32 {
                    for gx in 0..w as i32 {
                        let o = base + (gy as usize * w + gx as usize) / 2;
                        let b = gfx[o];
                        let v = if gx % 2 == 0 { b >> 4 } else { b & 0xF };
                        if v == 0 {
                            continue;
                        }
                        let c = pal[v as usize];
                        let rgb = if glowing { h.palette_color(v, c) }
                            else { Rgba::rgb(c[0], c[1], c[2]) };
                        let (px, py) = (x + gx, y + gy);
                        if (0..SCREEN_W as i32).contains(&px) && (0..SCREEN_H as i32).contains(&py) {
                            fb.set_pixel(px as u32, py as u32, rgb);
                        }
                    }
                }
            };
            if h.balls_visible() {
                // The ball sprites share one palette (tag 4103) and one 8x8
                // picture, at offset 0 of the Pokécenter file, for both kinds.
                let ball_gfx = ball_art.pixels;
                let (bx, by) = h.ball_origin();
                for i in 0..h.placed {
                    let (ox, oy) = PokeHeal::BALL_OFFSETS[i % 6];
                    blit(fb, ball_gfx, pal, 0, 8, 8, bx + ox - 4, by + oy - 4, true);
                }
            }
            // The monitor: on the task pass after the 32-frame beat, the
            // Center's starts `sAnim_Flicker` (four 32-frame passes) and the
            // record's is created (`CreateHofMonitorSprite`) and plays
            // `sAnim_HofMonitor` — its own 16x16 pictures and its own palette
            // (tag 4112). ANIMCMD_END retains the final image until the next
            // sprite callback frees it.
            if let Some(frame) = h.monitor_art() {
                match h.kind {
                    HealEffect::Pokecenter => blit(
                        fb,
                        center_art.pixels,
                        center_art.palette,
                        frame * 0x100,
                        32,
                        16,
                        PokeHeal::MONITOR_AT.0 - 16,
                        PokeHeal::MONITOR_AT.1 - 8,
                        true, // same OBJ palette tag 0x1007 as the balls
                    ),
                    HealEffect::HallOfFame => blit(
                        fb,
                        hof_art.pixels,
                        hof_art.palette,
                        frame * 0x80,
                        16,
                        16,
                        PokeHeal::HOF_MONITOR_AT.0 - 8,
                        PokeHeal::HOF_MONITOR_AT.1 - 8,
                        false,
                    ),
                }
            }
        }

        // An emote bubble (`MovementAction_Emote*` → `FLDEFF_*_ICON`): the
        // ROM's own 16x16 icon over the object, following its 4/4/52
        // animation (`src/trainer_see.c:604-638`). The field effect hovers
        // 16 px above the object's tile (`SpriteCB_TrainerIcons`), and the
        // trainer sight ritual's "!" is the same bubble.
        let vs_icons = self.vs_seeker_emotes.iter().filter_map(|(identity, emote, t)|
            self.field_effect_owner(*identity).map(|who| (who, *emote, *t)));
        for (who, emote, t) in self.npc_emote.iter().copied().chain(vs_icons) {
            let owner = match who {
                Some(i) => self.npcs.get(i).filter(|n| n.active).map(|n| (n.px + f32::from(n.sprite_x2), n.py + n.jump_z as f32)),
                None => Some((self.actor.px(), self.actor.py() + self.player_jump_z as f32)),
            };
            if let Some((px, py)) = owner {
                if let Some(art) = firered_data::emotes::EmoteSheet::shared().frame(emote.frame_at(t)) {
                    let sx = px as i32 - cam_x + MT as i32 / 2 - 8;
                    let sy = py as i32 - cam_y - 16 + firered_data::emotes::Emote::bounce_y_at(t);
                    for gy in 0..16i32 {
                        for gx in 0..16i32 {
                            let o = ((gy * 16 + gx) * 4) as usize;
                            if art[o + 3] == 0 {
                                continue;
                            }
                            let (x, y) = (sx + gx, sy + gy);
                            if (0..SCREEN_W).contains(&x) && (0..SCREEN_H).contains(&y) {
                                fb.set_pixel(
                                    x as u32,
                                    y as u32,
                                    Rgba::rgb(art[o], art[o + 1], art[o + 2]),
                                );
                            }
                        }
                    }
                }
            }
        }

        // The Game Corner prize counter: the coins box and, while a pick is
        // being made, its own list — under the field dialogue that names it.
        if let Some(pm) = &self.prize_menu {
            pm.draw(fb, self.coins);
        }
        if let Some(cc) = &self.coin_counter {
            cc.draw(fb, self.money, self.coins);
        }
        // The vending machine: the money box rides the whole visit and the
        // can list paints over it (`showmoneybox 0, 0`).
        if let Some(vm) = &self.vending {
            vm.draw(fb, self.money);
        }
        // The thirsty girl's drink list (`multichoice 0, 0`).
        if let Some(tg) = &self.thirsty_girl {
            tg.draw(fb);
        }

        // The script's `multichoice` window (M575): over the field, under the
        // dialogue — the reference's window layer.
        if let Some(mc) = self.multichoice.as_ref().filter(|m| m.nurse_heal_id.is_none()) {
            mc.draw(fb);
        }

        if let Some(floor) = self.elevator_floor_window {
            crate::script_menu_render::draw_elevator_current_floor(fb,floor);
        }

        // `ShowResultsBoard` (M579): the TIME BOARD window
        // (`sTimeBoardWindowTemplate`, src/trainer_tower.c:314-325: BG0,
        // 27x18 tiles at (3, 1), palette 15). One row per challenge type with
        // that mode's best clear time, the way the ROM prints the board.
        if self.tower_board {
            let panel = Rgba::rgb(0xF8, 0xF8, 0xF8);
            let border = Rgba::rgb(0x40, 0x40, 0x40);
            let ink = Rgba::rgb(0x58, 0x58, 0x58);
            let (px, py) = (3 * 8, 1 * 8);
            crate::battle::draw_panel(fb, px, py, 27 * 8, 18 * 8, panel, border);
            crate::battle::draw_text(fb, px + 74, py, "TIME BOARD", ink);
            let names = ["SINGLE", "DOUBLE", "KNOCKOUT", "MIXED"];
            for (i, name) in names.iter().enumerate() {
                let frames = self
                    .tower_records
                    .iter()
                    .find(|(m, _)| *m == i)
                    .map(|&(_, t)| t);
                let time = match frames {
                    Some(f) => {
                        let (m, s, c) = firered_data::trainer_tower::tower_time(f);
                        format!("{m}MIN. {s}.{c:02}SEC.")
                    }
                    None => "--MIN. --.--SEC.".to_string(),
                };
                let y = py + 36 + 20 * i as i32;
                crate::battle::draw_text(fb, px + 24, y, name, ink);
                crate::battle::draw_text(fb, px + 96, y + 10, &time, ink);
            }
        }

        // `showmoneybox`/`showcoinsbox` (M578): the 8x3-tile windows the
        // hand-written shops draw, at the script's own (x, y)
        // (`DrawMoneyBox`/`ShowCoinsWindow` both sit the window at (x+1, y+1)).
        if let Some((x, y)) = self.money_box {
            crate::money_box::draw(fb, x, y, self.money);
        }
        if let Some((x, y)) = self.coins_box {
            draw_coins_box(fb, x, y, self.coins);
        }

        self.field_pictures.draw_bg(fb);
        if palette_field.is_none() {
            self.field_pictures.draw_obj(fb);
        }

        // A `special`'s own screen (M576): the destination list sits over the
        // field like the multichoice windows, while the crossing and the
        // trade scene own the whole screen (both are new main callbacks in
        // the ROM).
        // The powder vendor's own window (M726) outlives the list beside it.
        if self.powder_window {
            self.draw_powder_window(fb);
        }
        match &self.script_overlay {
            Some(ScriptOverlay::StudioFerry { cursor, top }) => { self.draw_studio_ferry_menu(fb,*cursor,*top); }
            Some(ScriptOverlay::Ferry { frame }) => self.draw_seagallop_scene(fb, *frame),
            Some(ScriptOverlay::Trade(scene)) => {
                self.draw_trade_scene(fb, scene);
            }
            _ => {}
        }

        // Suspended badge lists keep their window, without scroll arrows.
        self.script_list_menu.draw(fb);
        self.daycare_level_menu.draw(fb);
        self.game_corner_window.draw(fb);
        self.draw_native_field_message(fb);
        // Dialogue box on top of everything — once it has actually reached
        // the screen. The box's state exists from the frame its `msgbox` ran,
        // but `Task_DrawFieldMessageBox` spends two frames drawing it and the
        // window only lands on screen on the frame after those
        // (`FIELD_BOX_DRAW_FRAMES`, docs/regression-m896); until then the
        // field shows through.
        if let Some(d) = self.dialogue.as_ref().filter(|_| !(self.pointer_controls_enabled() && self.save_dialog.is_some())) {
            if d.box_landed() {
                if self.rope_item_pending {
                    self.draw_dialogue_styled(fb,d,false,firered_data::text_codes::color::DARK_GRAY);
                } else {self.draw_dialogue(fb, d);}
                self.record_dialogue_pointer_frame();
            }
        }
        // The rod's own window (M766): the same frame, holding either the
        // round's dots or one of the three lines.
        if let Some(f) = &self.fishing {
            self.draw_fishing_box(fb, f);
        }

        if self.show_debug {
            self.draw_debug(fb, cam_x, cam_y, mx0, my0, mx1, my1);
        }

        self.draw_navigation_marker(fb,cam_x,cam_y);
        self.draw_touch_dialogue_card(fb);
        if let Some(arrival) = self.new_game_arrival.as_ref() {
            let (bg, obj) = arrival.coefficients();
            #[cfg(target_os = "none")]
            {
                let _ = obj;
                apply_fade(fb, bg as i32, crate::fade::FadeColor::Black);
            }
            #[cfg(not(target_os = "none"))]
            {
                let mut sprites = FrameBuffer::new(
                    dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                    Rgba::new(0, 0, 0, 0));
                self.draw_field_sprites(&mut sprites, cam_x, cam_y);
                apply_fade(fb, bg as i32, crate::fade::FadeColor::Black);
                for (dst, src) in fb.data.chunks_exact_mut(4).zip(sprites.data.chunks_exact(4)) {
                    if src[3] == 0 { continue; }
                    for c in 0..3 { dst[c] = crate::fade::blend5(src[c], 0, obj); }
                    dst[3] = src[3];
                }
            }
        }
        self.apply_palette_fade(fb);
        if let Some(forest)=self.warp_anim.as_ref().and_then(|w|w.forest.as_ref()) {
            forest.draw(fb, firered_data::platform::round_f32_i32(self.fade_level.clamp(0.0, 1.0) * 16.0) as u8);
        }
        if let Some(WarpAnim { kind: WarpKind::DefaultExit { door: true, wipe_frame, .. }, .. }) = &self.warp_anim {
            if let Some((left, right)) = barn_door_wipe_edges(*wipe_frame) {
                let backdrop = self.map.palette(0)[0];
                let coeff = firered_data::platform::round_f32_i32(self.fade_level.clamp(0.0, 1.0) * 16.0) as u8;
                let target = if self.fade_color.0 == 1.0 { crate::fade::FadeColor::White } else { crate::fade::FadeColor::Black };
                let color = crate::fade::blend_rgb(backdrop, target, coeff);
                for y in 0..SCREEN_H as u32 { for x in 0..SCREEN_W as u32 {
                    if x < left || x >= right { fb.set_pixel(x, y, color); }
                }}
            }
        }
        let had_palette_field = palette_field.is_some();
        self.finish_field_palette_windows(fb, palette_field);
        if had_palette_field {
            let (target, _, obj) = self.field_palette_fade();
            self.field_pictures.draw_obj_faded(fb, |source| {
                self.quest_log_fade_color(source, true)
                    .unwrap_or_else(|| crate::fade::blend_rgb(source, target, obj))
            });
        }
    }

    /// Palette fade (hardware `BlendPalettes`: warps fade to black, the battle
    /// intro blinks to gray, the battle's own exit fades out): every palette
    /// entry blends toward `fade_color` by `fade_level`.
    ///
    /// The blend is the ROM's own `BlendPalette` (`src/blend_palette.c:5-24`,
    /// the arithmetic [`crate::fade::blend5`] spells out): `c + (((target - c)
    /// * coeff) >> 4)` **in 5-bit**, with the arithmetic shift's floor toward
    /// −∞. `fade_level` is the fractional coefficient the ROM keeps as an
    /// integer y (0..16), so the step it means is `round(level * 16)` and the
    /// colour's 5-bit target is `round(colour * 31)`.
    ///
    /// Doing this in 8-bit instead leaves every pixel a unit or two off —
    /// invisible on a fade to black or white from white (the values the warp
    /// fades' own frames were pinned to), but eight whole units off on the
    /// battle intro's gray blink, whose 5-bit arithmetic the transition's
    /// frames measure directly (docs/regression-m1006).
    pub(super) fn apply_palette_fade(&self, fb: &mut FrameBuffer) {
        if self.quest_log_playback.is_some() { return; }
        let coeff = firered_data::platform::round_f32_i32(self.fade_level.clamp(0.0, 1.0) * 16.0) as u8;
        if coeff == 0 {
            return;
        }
        let (fr, fg, fbv) = self.fade_color;
        let target5 = [
            firered_data::platform::round_f32_i32(fr * 31.0),
            firered_data::platform::round_f32_i32(fg * 31.0),
            firered_data::platform::round_f32_i32(fbv * 31.0),
        ];
        let lut_r: [u8; 32] =
            std::array::from_fn(|v5| crate::fade::blend5(((v5 << 3) | (v5 >> 2)) as u8, target5[0], coeff));
        let lut_g: [u8; 32] =
            std::array::from_fn(|v5| crate::fade::blend5(((v5 << 3) | (v5 >> 2)) as u8, target5[1], coeff));
        let lut_b: [u8; 32] =
            std::array::from_fn(|v5| crate::fade::blend5(((v5 << 3) | (v5 >> 2)) as u8, target5[2], coeff));
        let total_px = fb.data.len() / 4;
        super::palette_fade::apply_rgb5_3lut_range_to_fb(fb, 0, total_px, &lut_r, &lut_g, &lut_b);
    }
}
