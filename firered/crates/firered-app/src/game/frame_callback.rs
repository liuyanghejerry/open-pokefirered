use super::*;

impl FireRedGame {
    /// Shared Random() call from main.c's VBlankIntr. The scene owning the
    /// frame invokes this once, before its callback, matching the snapshot
    /// boundary used by the original naming-return captures. Title delegates
    /// to game.update after handoff rather than advancing both clocks.
    /// The frame adapter supplies 280896 CPU cycles. ROM callback offsets,
    /// read/stop latency and sub-frame CPU jitter remain separate fidelity
    /// work; do not treat this cadence as a cycle-exact ROM phase model.
    pub(crate) fn advance_vblank_rng(&mut self) {
        self.startup_timer.advance_cycles(280896);
        self.rng.next(0x1_0000);
        // HBlank consumes the array copied by the interrupt BEFORE this
        // frame's CB2 updates WIN0/BLDY and the next CPU scanline buffer.
        // HELP saves/nulls this callback until its state8 restoration.
        // Fame's global DMA/register tail continues even with a null callback.
        self.native_fame_checker_vblank();
        if self.help.video_state == 0 {
            self.flash_screen.vblank();
            self.flash_move_vblank();
            self.fly_vblank();
            self.native_mail_vblank();
            self.native_mailbox_vblank();
            self.native_party_mail_take_vblank();
            self.native_party_item_give_vblank();
            if !self.native_fame_checker_owns_video() { self.native_party_bag_vblank(); }
            self.shop_inventory_vblank();
            self.native_field_tutor_vblank();
            self.native_party_choose_vblank();
            self.move_relearner_vblank();
            self.move_deleter_vblank();
            self.field_naming_vblank();
            self.egg_hatch_vblank();
            self.native_field_message_vblank();
            self.field_pictures.vblank();
            self.daycare_level_menu.vblank();
            if let Some(text) = &mut self.whiteout_text { text.vblank(); }
            // The last restored-field callback can retire its Tutor owner.
            // Its final queued tile bytes still belong to the next field VB.
            if self.native_field_tutor.is_none() && !self.native_party_choose_owns_callback() && !self.move_relearner_owns_callback() && self.native_move_deleter.is_none() && self.field_naming.is_none() { self.publish_return_field_tileset_copies(); }
            if let Some(write) = &mut self.easy_chat { write.screen.vblank(); }
            if let Some(chat) = &mut self.profile_chat { chat.vblank(); }
            self.teachy_tv_vblank();
            self.quest_log_playback_vblank();
            self.pokedex_vblank();
            let battle_vblank_allowed=self.native_learning_battle_vblank_allowed() && self.caught_naming.is_none();
            if let Some(battle) = &mut self.battle {
                battle.single_party_vblank();
                if battle_vblank_allowed && battle.single_party_battle_vblank(){battle.native_sendout_vblank();}else{battle.native_reshow_global_dma();}
                battle.dex_registration_vblank();
            }
            if battle_vblank_allowed {
                if let Some(prompt) = &mut self.native_battle_learn { prompt.vblank(); }
                if let Some(battle) = &mut self.double_battle {
                    battle.native_opening_vblank();
                    battle.native_replacement_vblank();
                }
            } else if let Some(battle) = &mut self.double_battle {
                battle.learning_reshow_global_dma();
            }
            self.trainer_card_vblank();
            self.slot_machine_vblank();
            if let Some(flash) = &mut self.photo_flash { flash.vblank(); }
        }
    }

    /// Read physical keys once, then advance one frame of the current scene.
    pub fn update(&mut self, input: &InputState) {
        if self.soft_reset_requested { return; }
        if self.resume_naming_callback() { return; }
        let pointer_input=self.prepare_pointer_input(input);
        let input=pointer_input.as_ref().unwrap_or(input);
        set_input_button_mode(self.button_mode);
        let processed = read_keys(input);
        self.update_processed(&processed);
    }

    /// The title has already read the physical keys for this callback.
    pub(crate) fn update_processed(&mut self, input: &InputState) {
        self.advance_vblank_rng();
        if self.process_help_callback(input) { return; }
        self.update_game_callback(input);
        self.finish_pointer_frame();
        self.refresh_help_context();
    }

    pub(super) fn start_credits_roll(&mut self) {
        if credits_timeline::config()["enabled"].as_bool().unwrap_or(false) {
            self.credits=None;
            self.authored_credits=Some(AuthoredCreditsScreen::new_authored(self.player_female));
            return;
        }
        self.authored_credits=None;
        let map = crate::credits_roll_map::CreditsMapScene::new(
            self.map.clone(),
            self.camera.position.x.round() as i32,
            self.camera.position.y.round() as i32,
        );
        self.credits = Some(CreditsScreen::new(self.player_female, map));
    }

    pub(super) fn begin_hall_of_fame_pc(&mut self) {
        if self.hall_of_fame_pc.is_some() || !self.has_flag("FLAG_SYS_GAME_CLEAR") { return; }
        self.vars.set("VAR_0x8004", 31); // HELPCONTEXT_PC_MISC
        self.help.backup_context();
        self.help.set_context_dont_check_battle(31);
        let number = self.game_stats.get("GAME_STAT_ENTERED_HOF") as u16;
        self.hall_of_fame_pc = Some(crate::hall_of_fame_pc::HallOfFamePc::new(number));
        self.hall_of_fame_pc_return = None;
    }

    pub(super) fn tick_hall_of_fame_pc_owner(&mut self, input: &InputState) {
        use crate::hall_of_fame_pc::{Effect, Owner};
        if self.hall_of_fame_pc.as_ref().is_some_and(|pc| pc.owner() == Owner::ReturnField) {
            self.tick_hall_of_fame_pc_return();
            return;
        }
        let Some(mut pc) = self.hall_of_fame_pc.take() else { return; };
        pc.tick(input);
        for effect in pc.take_effects() {
            match effect {
                Effect::ReadBank => pc.provide_bank(crate::hall_of_fame_pc_bank::read()),
                Effect::StopCryAndClear => { self.sfx.request(crate::sfx::SfxRequest::stop_cry_and_clear(false)); }
                Effect::PlayCry(species) => { self.sfx.cry(&species, firered_data::cries::CryMode::Normal, 0); }
                Effect::ExitCryCleanup => {
                    if self.sfx.request(crate::sfx::SfxRequest::stop_cry_and_clear(true)).started {
                        self.sfx.set_bgm_volume(256);
                    }
                }
                Effect::ReturnToField => { self.hall_of_fame_pc_return = Some((-1, None)); }
            }
        }
        self.hall_of_fame_pc = Some(pc);
    }

    /// ReturnFromHallOfFamePC changes CB2; the following callback only
    /// dispatches CB2_ReturnToField, then Local0..4 run one per callback.
    pub(super) fn tick_hall_of_fame_pc_return(&mut self) {
        let Some((state, mut fade)) = self.hall_of_fame_pc_return.take() else { return; };
        match state {
            0 => {
                let map = self.map.name().to_string();
                self.reset_field_sprites();
                self.run_map_script_now(&map, "on_resume");
                self.recreate_field_object_sprites();
                self.run_map_script_now(&map, "on_return_to_field");
                self.init_field_camera_helper();
                self.seed_return_ground_effects();
                self.camera_locked = false;
                self.center_camera();
                self.camera.update(0.0);
            }
            2 => {
                self.tileset_anim_counters.clear();
                self.set_help_context_for_map();
            }
            3 => {
                self.play_special_map_music();
                let mut menu = PcMenu::new(PcKind::Field);
                menu.hof_return_wait = true;
                self.vars.set("VAR_RESULT", 255);
                self.pc_menu = Some(menu);
                fade = Some(crate::fade::PaletteFade::begin(0, 16, 0, crate::fade::FadeColor::Black, false));
            }
            4 => {
                if let Some(pc) = self.hall_of_fame_pc.as_mut() { pc.complete_return(); }
                self.hall_of_fame_pc = None;
            }
            _ => {}
        }
        self.hall_of_fame_pc_return = Some((state + 1, fade));
    }

    pub(super) fn hall_of_fame_field_coeffs(&self) -> Option<(u8, u8)> {
        if let Some(coeffs)=self.fly_field_coeffs() {return Some(coeffs);}
        if let Some(coeffs)=self.flash_move_field_coeffs() {return Some(coeffs);}
        if let Some(coeffs) = self.fame_checker_field_coeffs() { return Some(coeffs); }
        if let Some(coeffs) = self.native_mailbox_field_coeffs() { return Some(coeffs); }
        if let Some(coeffs)=self.teachy_field_coeffs() {return Some(coeffs);}
        if let Some(coeffs) = self.pokedex_field_coeffs() { return Some(coeffs); }
        if let Some(coeffs) = self.slot_machine_field_coeffs() { return Some(coeffs); }
        if let Some(coeffs) = self.trainer_card_field_coeffs() { return Some(coeffs); }
        if let Some(pc) = self.hall_of_fame_pc.as_ref().filter(|pc| pc.owner() == crate::hall_of_fame_pc::Owner::FieldPrefix) {
            return Some(pc.field_fade_coeffs());
        }
        self.hall_of_fame_pc_return.as_ref().and_then(|(_, fade)| fade.as_ref())
            .map(|fade| (fade.bg_coeff(), fade.obj_coeff()))
    }

    /// CallCallbacks has granted CB1/CB2; HELP and VBlank were handled by
    /// the outer owner. Title delegates here without a second global tick.
    pub(crate) fn update_game_callback(&mut self, input: &InputState) {
        self.sfx.set_cry_sources(self.pokedex.cry_sources());
        self.sfx.set_preview_cries(self.pokedex.preview_cries());
        let before = self.teachy_camera_sample();
        self.teachy_camera.begin_callback(before);
        self.update_game_callback_inner(input);
        let after = self.teachy_camera_sample();
        self.teachy_camera.finish_callback(after);
    }

    pub(super) fn teachy_camera_sample(&self) -> Option<crate::teachy_camera::CameraSample> {
        let helper_id = self.camera_helper_sprite?;
        let followed_id = self.camera_followed_sprite?;
        if self.field_sprite_slots.get(usize::from(helper_id))
            != Some(&Some(FieldSpriteOwner::CameraHelper)) { return None; }
        let slot = match self.field_sprite_slots.get(usize::from(followed_id))? {
            Some(FieldSpriteOwner::Object(slot)) => *slot,
            _ => return None,
        };
        let owner = self.object_slots[slot]?;
        let (x, y) = self.object_pixel_position(owner);
        Some(crate::teachy_camera::CameraSample {
            helper_id, followed_id, position: (x as i16, y as i16),
        })
    }

    /// The native Easy Chat CB2 owns tasks while the field is suspended.
    pub(super) fn tick_easy_chat_owner(&mut self, input: &InputState) {
        // The EASY CHAT write screen takes input while it is up: its own
        // task walks `EasyChatScreen_HandleJoypad` and hands the mail back.
        if self.easy_chat.is_some() {
            let mut write = self.easy_chat.take().unwrap();
            let keep = write.screen.main_callback_with_repeated_keys(input,repeated_keys());
            for sound in write.screen.take_sounds() { self.sfx.play(sound); }
            if write.screen.has_copied_words() && !write.copy_applied {
                let copied=write.native_id.is_none_or(|id|self.write_native_mail_words(write.mon,id,write.screen.committed_native_words()));
                if copied {
                    if let Some(mon)=self.party.get_mut(write.mon) {
                        let mut mail=firered_data::pokedex::MonMail::new(write.screen.committed());
                        mail.native_word_hints=Some(write.screen.committed_native_hints());
                        mon.mail=Some(mail);
                    }
                    write.copy_applied=true;
                }
            }
            if keep {
                self.easy_chat = Some(write);
            } else {
                self.finish_mail_write(write);
            }
            return;
        }
        // The profile's Easy Chat screen takes input while it is up (M742):
        // the same picker as the mail's, and the script waits on it.
        if self.profile_chat.is_some() {
            let mut chat = self.profile_chat.take().unwrap();
            let keep = chat.main_callback_with_repeated_keys(input,repeated_keys());
            for sound in chat.take_sounds() { self.sfx.play(sound); }
            if chat.native_type() == 14 {
                self.questionnaire_chat_callback(chat, keep);
                return;
            }
            if chat.has_copied_words() {
                self.easy_chat_profile=chat.committed();
                let hints=chat.committed_native_hints();
                self.easy_chat_profile_native_hints=Some(std::array::from_fn(|i|hints[i]));
            }
            if keep {
                self.profile_chat = Some(chat);
            } else {
                // The fields as they stood when the screen closed — what the
                // ROM's own teardown reads (`sEasyChatScreen->ecWordBuffer`),
                // saved or not.
                let wrote = chat.wrote;
                if wrote {
                    self.easy_chat_profile = chat.committed();
                    let hints=chat.committed_native_hints();
                    self.easy_chat_profile_native_hints=Some(std::array::from_fn(|i|hints[i]));
                }
                // `ShowEasyChatScreen` hands the answer back through
                // `gSpecialVar_Result` (`WasEasyChatSaved`).
                self.vars.set("VAR_RESULT", if wrote { 1 } else { 0 });
                // `Task_RunEasyChat`'s last state (src/easy_chat_2.c:191-198):
                // the profile screen's teardown sets the trainer-card flag and
                // answers the Mystery Event passphrase in `VAR_0x8004` — a 0
                // there means the player *typed* the passphrase, which the
                // woman's script jokes about (`EventScript_GaveSpecialProfile`).
                self.set_flag("FLAG_SYS_SET_TRAINER_CARD_PROFILE");
                self.vars.set(
                    "VAR_0x8004",
                    if profile_matches_passphrase(&chat.edited_native_words()) { 0 } else { 1 },
                );
            }
            return;
        }
    }

    pub(super) fn update_game_callback_inner(&mut self, input: &InputState) {
        self.native_capture_field_message_input(input);
        if self.soft_reset_requested { return; }
        if self.caught_naming.is_some() {
            if !self.help_outer_sound_frame_started { self.sfx.begin_frame(); }
            self.help_outer_sound_frame_started = false;
            self.tick_caught_naming(input);
            self.finish_naming_callback_frame();
            return;
        }
        if self.field_naming.is_some() {
            if !self.help_outer_sound_frame_started { self.sfx.begin_frame(); }
            self.help_outer_sound_frame_started = false;
            self.tick_field_naming(input);
            self.finish_naming_callback_frame();
            return;
        }
        if self.pc_naming_owns_callback() {
            if !self.help_outer_sound_frame_started { self.sfx.begin_frame(); }
            self.help_outer_sound_frame_started = false;
            self.tick_pc_naming_owner(input);
            self.finish_naming_callback_frame();
            return;
        }
        if self.egg_hatch_owns_callback() {
            if !self.help_outer_sound_frame_started { self.sfx.begin_frame(); }
            self.help_outer_sound_frame_started = false;
            self.tick_egg_hatch_owner(input);
            self.finish_naming_callback_frame();
            return;
        }
        if self.shop_owns_scene_callback() {
            if !self.help_outer_sound_frame_started { self.sfx.begin_frame(); }
            self.help_outer_sound_frame_started = false;
            self.tick_shop_scene(input);
            self.tick_play_time();
            self.sfx.finish_frame();
            return;
        }
        if self.fly_flow.is_some() {
            if !self.help_outer_sound_frame_started {self.sfx.begin_frame();}
            self.help_outer_sound_frame_started=false;
            self.tick_fly();self.tick_play_time();self.sfx.finish_frame();return;
        }
        if self.flash_menu.is_some() {
            if !self.help_outer_sound_frame_started {self.sfx.begin_frame();}
            self.help_outer_sound_frame_started=false;
            self.tick_flash_menu();self.tick_play_time();self.sfx.finish_frame();return;
        }
        if self.native_mail_view.is_some() {
            if !self.help_outer_sound_frame_started { self.sfx.begin_frame(); }
            self.help_outer_sound_frame_started = false;
            self.tick_native_mail_read(input);
            self.tick_play_time();
            self.sfx.finish_frame();
            return;
        }
        if self.easy_chat.is_some() || self.profile_chat.is_some() {
            if !self.help_outer_sound_frame_started { self.sfx.begin_frame(); }
            self.help_outer_sound_frame_started = false;
            self.tick_easy_chat_owner(input);
            self.tick_play_time();
            self.sfx.finish_frame();
            return;
        }
        if self.native_party_choose_owns_callback() {
            if !self.help_outer_sound_frame_started { self.sfx.begin_frame(); }
            self.help_outer_sound_frame_started = false;
            self.tick_native_party_choose(input);
            self.tick_play_time();
            self.sfx.finish_frame();
            return;
        }
        if self.native_field_tutor.is_some() {
            if !self.help_outer_sound_frame_started { self.sfx.begin_frame(); }
            self.help_outer_sound_frame_started = false;
            self.tick_native_field_tutor(input);
            self.tick_play_time();
            self.sfx.finish_frame();
            return;
        }
        if self.native_move_deleter.is_some() {
            if !self.help_outer_sound_frame_started { self.sfx.begin_frame(); }
            self.help_outer_sound_frame_started = false;
            self.tick_move_deleter(input);
            self.tick_play_time();
            self.sfx.finish_frame();
            return;
        }
        if self.move_relearner_owns_callback() {
            if !self.help_outer_sound_frame_started { self.sfx.begin_frame(); }
            self.help_outer_sound_frame_started = false;
            self.tick_move_relearner(input);
            self.tick_play_time();
            self.sfx.finish_frame();
            return;
        }
        if self.native_fame_checker.is_some() {
            if !self.help_outer_sound_frame_started { self.sfx.begin_frame(); }
            self.help_outer_sound_frame_started = false;
            self.tick_native_fame_checker(input);
            self.tick_play_time();
            self.sfx.finish_frame();
            return;
        }
        if self.native_party_bag_parent.is_some() && !self.native_field_bag_yields() {
            if !self.help_outer_sound_frame_started { self.sfx.begin_frame(); }
            self.help_outer_sound_frame_started = false;
            self.tick_native_party_bag(input);
            self.tick_play_time();
            self.sfx.finish_frame();
            return;
        }
        if self.native_party_item_give.is_some() {
            if !self.help_outer_sound_frame_started { self.sfx.begin_frame(); }
            self.help_outer_sound_frame_started = false;
            self.tick_native_party_item_give(input);
            self.tick_play_time();
            self.sfx.finish_frame();
            return;
        }
        if self.native_party_mail_take.is_some() {
            if !self.help_outer_sound_frame_started { self.sfx.begin_frame(); }
            self.help_outer_sound_frame_started = false;
            self.tick_native_party_mail_take(input);
            self.tick_play_time();
            self.sfx.finish_frame();
            return;
        }
        if self.native_mailbox_loading() {
            if !self.help_outer_sound_frame_started { self.sfx.begin_frame(); }
            self.help_outer_sound_frame_started = false;
            self.tick_native_mailbox(input);
            self.tick_play_time();
            self.sfx.finish_frame();
            return;
        }
        if self.quest_log_loader_callback() {
            self.tick_play_time();
            self.finish_outer_sound_frame_if_unconsumed();
            return;
        }
        let quest_input = self.quest_log_cb1(input);
        let input = quest_input.as_ref().unwrap_or(input);
        if self.teachy_tv.is_some() {
            if !self.help_outer_sound_frame_started { self.sfx.begin_frame(); }
            self.help_outer_sound_frame_started=false;
            self.tick_teachy_tv(input);
            self.tick_play_time();
            self.sfx.finish_frame();
            return;
        }
        if self.pokedex_callback_owned() {
            if !self.help_outer_sound_frame_started { self.sfx.begin_frame(); }
            self.help_outer_sound_frame_started = false;
            self.tick_pokedex_owner(input);
            self.tick_play_time();
            self.sfx.finish_frame();
            return;
        }
        if self.slot_machine_callback_owned() {
            if !self.help_outer_sound_frame_started { self.sfx.begin_frame(); }
            self.help_outer_sound_frame_started = false;
            self.tick_slot_machine_owner(input);
            self.tick_play_time();
            self.sfx.finish_frame();
            return;
        }
        if self.trainer_card_callback_owned() {
            if !self.help_outer_sound_frame_started { self.sfx.begin_frame(); }
            self.help_outer_sound_frame_started = false;
            self.tick_trainer_card_owner(input);
            self.tick_play_time();
            self.sfx.finish_frame();
            return;
        }
        if let Some(choice) = self.hall_of_fame_pc_resume_choice.take() {
            if !self.help_outer_sound_frame_started { self.sfx.begin_frame(); }
            self.help_outer_sound_frame_started = true;
            self.help.restore_context();
            if let Some(mut pc) = self.pc_menu.take() {
                pc.hof_return_wait = false;
                let logoff = choice == u16::MAX || usize::from(choice) + 1 == pc_selector_rows(self).len();
                if logoff {
                    self.sfx.play(firered_data::sfx::SE_PC_OFF);
                    self.vars.set("VAR_0x8004", 0);
                    self.animate_pc_turn_off();
                    self.set_help_context_for_map();
                } else {
                    match choice {
                        0 => {
                            self.sfx.play(firered_data::sfx::SE_PC_LOGIN);
                            pc.msgs.push(if self.has_flag("FLAG_SYS_NOT_SOMEONES_PC") { "Accessed BILL's PC.".into() } else { "Accessed Someone's PC.".into() });
                            pc.msgs.push("POKéMON Storage System opened.".into());
                            pc.msg_after = PcAfter::StorageMenu;
                        }
                        1 => {
                            self.sfx.play(firered_data::sfx::SE_PC_LOGIN);
                            pc.msgs.push(format!("Accessed {}'s PC.", self.player_name));
                            pc.msg_after = PcAfter::PlayerPc;
                        }
                        3 if self.has_flag("FLAG_SYS_GAME_CLEAR") => { self.hall_of_fame_pc_pending = true; }
                        _ => {}
                    }
                    self.pc_menu = Some(pc);
                }
            }
        }
        if self.hall_of_fame_pc_pending {
            if !self.help_outer_sound_frame_started { self.sfx.begin_frame(); }
            self.help_outer_sound_frame_started = true;
            self.hall_of_fame_pc_pending = false;
            self.sfx.play(firered_data::sfx::SE_PC_LOGIN);
            self.begin_hall_of_fame_pc();
        }
        if self.hall_of_fame_pc.as_ref().is_some_and(|pc| pc.owner() != crate::hall_of_fame_pc::Owner::FieldPrefix) {
            if !self.help_outer_sound_frame_started { self.sfx.begin_frame(); }
            self.help_outer_sound_frame_started = false;
            self.tick_hall_of_fame_pc_owner(input);
            self.tick_play_time();
            self.sfx.finish_frame();
            return;
        }
        if self.hall_of_fame_screen.is_some() {
            // CB2_HofIdle owns RunTasks/AnimateSprites. Field objects and
            // recording callbacks must not keep advancing underneath it.
            if !self.help_outer_sound_frame_started { self.sfx.begin_frame(); }
            self.help_outer_sound_frame_started = false;
            self.tick_hall_of_fame_screen(input);
            // main.c updates the running play clock after CallCallbacks,
            // including the backup-check overlay and the induction screen.
            self.tick_play_time();
            self.sfx.finish_frame();
            return;
        }
        if let Some(credits)=self.authored_credits.as_mut() {
            if !self.help_outer_sound_frame_started {self.sfx.begin_frame();}
            self.help_outer_sound_frame_started=false;
            if let Some(timeline)=&credits.timeline {timeline.play_cues(&mut self.sfx);}
            if !credits.update(input) {
                self.authored_credits=None;
                self.clear_flag("FLAG_DONT_SHOW_MAP_NAME_POPUP");
                self.soft_reset_requested=true;
            }
            self.tick_play_time();self.sfx.finish_frame();return;
        }
        if let Some(credits) = self.credits.as_mut() {
            // CB2_Credits replaces the field callback. Only the credits map
            // receives half-rate camera/tileset ticks; old objects, scripts
            // and quest-log recording remain suspended.
            if !self.help_outer_sound_frame_started { self.sfx.begin_frame(); }
            self.help_outer_sound_frame_started = false;
            let active = credits.tick(input);
            for species in credits.take_cries() {
                let name = match species {
                    6 => "CHARIZARD", 3 => "VENUSAUR", 9 => "BLASTOISE", 25 => "PIKACHU",
                    _ => unreachable!("credits species from original scene table"),
                };
                self.sfx.cry_no_ducking_rs(name, 0);
            }
            if !active {
                self.credits = None;
                self.clear_flag("FLAG_DONT_SHOW_MAP_NAME_POPUP");
                self.soft_reset_requested = true;
            }
            self.tick_play_time();
            self.sfx.finish_frame();
            return;
        }
        // CB1 flushes recording ahead of OverworldBasic's sprite pass. The
        // latter's arrival event is appended after that pass below.
        if self.battle.is_none() && self.double_battle.is_none() && self.intro.is_none() && self.new_game.is_none() {
            let locked = self.field_controls_locked() || self.menu.is_some() || self.pc_menu.is_some() || self.fishing.is_some();
            if let Some(recording) = self.quest_log_recording.as_mut() {
                recording.callback(&mut self.quest_log, locked);
            }
        }
        self.prepare_field_sprite_callbacks();
        let field = self.battle.is_none() && self.double_battle.is_none();
        self.update_frame(input);
        self.finish_quest_log_frame();
        self.sfx.finish_frame();
        if field && self.battle.is_none() && self.double_battle.is_none() && self.credits.is_none() {
            self.finish_field_sprite_callbacks();
            self.record_field_arrival();
        }
        if let Some(pc) = self.hall_of_fame_pc.as_mut() { pc.field_callback(); }
        if let Some((5, fade)) = self.hall_of_fame_pc_return.as_mut() {
            if let Some(fade) = fade { fade.tick(); }
            if fade.as_ref().is_none_or(|fade| !fade.active()) { self.hall_of_fame_pc_return = None; }
        }
        self.tick_pokedex_field_fade();
        self.tick_trainer_card_field_fade();
        self.tick_photo_flash_field();
        self.tick_egg_hatch_field_fade();
        self.tick_party_choose_field_fade();
        self.tick_move_relearner_field_fade();
        self.tick_slot_machine_field_fade();
        self.quest_log_tick_palette();
    }

}
