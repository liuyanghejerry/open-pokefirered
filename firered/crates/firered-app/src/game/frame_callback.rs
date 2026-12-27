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
        self.sfx.vblank_sound_tick();
        self.dispatch_vblank_hardware_transfers();
    }

    /// Read physical keys once, then advance one frame of the current scene.
    pub fn update(&mut self, input: &InputState) {
        if self.soft_reset_requested { return; }
        if self.resume_naming_callback() || self.resume_field_easy_chat_callback() || self.resume_diploma_callback() { return; }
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
            self.authored_credits=Some(Box::new(AuthoredCreditsScreen::new_authored(self.player_female)));
            return;
        }
        self.authored_credits=None;
        let map = crate::credits_roll_map::CreditsMapScene::new(
            self.map.clone(),
            firered_data::platform::round_f32_i32(self.camera.position.x),
            firered_data::platform::round_f32_i32(self.camera.position.y),
        );
        self.credits = Some(Box::new(CreditsScreen::new(self.player_female, map)));
    }

    pub(super) fn begin_hall_of_fame_pc(&mut self) {
        let scripted = self.field_pc.owns(pc_field::Service::HallOfFame);
        if self.hall_of_fame_pc.is_some() || (!scripted && !self.has_flag("FLAG_SYS_GAME_CLEAR")) { return; }
        if !scripted {
            self.vars.set("VAR_0x8004", 31); // HELPCONTEXT_PC_MISC
            self.help.backup_context();
            self.help.set_context_dont_check_battle(31);
        }
        let number = self.game_stats.get("GAME_STAT_ENTERED_HOF") as u16;
        self.hall_of_fame_pc = Some(Box::new(crate::hall_of_fame_pc::HallOfFamePc::new(number)));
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
                Effect::ReadBank => pc.provide_bank(crate::hall_of_fame_pc_bank::read(&self.save_slot)),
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
        self.active_field_transition_coeffs()
    }

    /// CallCallbacks has granted CB1/CB2; HELP and VBlank were handled by
    /// the outer owner. Title delegates here without a second global tick.
    pub(crate) fn update_game_callback(&mut self, input: &InputState) {
        self.sfx.set_cry_sources_ref(self.pokedex.cry_sources_ref());
        self.sfx.set_preview_cries_ref(self.pokedex.preview_cries_ref());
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
        self.tick_field_easy_chat();
    }

    pub(super) fn update_game_callback_inner(&mut self, input: &InputState) {
        self.native_capture_field_message_input(input);
        if self.soft_reset_requested { return; }
        if self.dispatch_pre_quest_log_cb2(input) { return; }
        if self.quest_log_loader_callback() {
            self.tick_play_time();
            self.finish_outer_sound_frame_if_unconsumed();
            return;
        }
        let quest_input = self.quest_log_cb1(input);
        let input = quest_input.as_ref().unwrap_or(input);
        if self.dispatch_post_quest_log_cb2(input) { return; }
        // CB1 flushes recording ahead of OverworldBasic's sprite pass. The
        // latter's arrival event is appended after that pass below.
        if self.battle.is_none() && self.double_battle.is_none() && self.intro.is_none() && self.new_game.is_none() {
            let locked = self.field_controls_locked() || self.menu.is_some() || self.pc_menu.is_some() || self.fishing.is_some();
            if let Some(recording) = self.quest_log_recording.as_mut() {
                recording.callback(&mut self.quest_log, locked);
            }
        }
        let field = self.battle.is_none() && self.double_battle.is_none();
        if field {
            self.prepare_field_sprite_callbacks();
        }
        self.update_frame(input);
        if self.finish_field_easy_chat_entry() { return; }
        self.finish_quest_log_frame();
        self.sfx.finish_frame();
        if field && self.battle.is_none() && self.double_battle.is_none() && self.credits.is_none()
            && self.intro.is_none() && self.new_game.is_none()
        {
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
        self.tick_trade_entry_field_fade();
        self.tick_party_choose_field_fade();
        self.tick_move_relearner_field_fade();
        self.tick_slot_machine_field_fade();
        self.quest_log_tick_palette();
    }

}
