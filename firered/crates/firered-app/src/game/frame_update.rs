use super::*;

struct PostBattleFrameCtx {
    input: InputState,
    field_input: InputState,
    field_actions_were_locked: bool,
    field_movement_owned_input: bool,
    boulder_owned_input: bool,
    shop_owned_input: bool,
    vs_seeker_owned_field: bool,
    quest_log_no_arrow_returned: bool,
}

impl FireRedGame {
    pub(super) fn update_frame(&mut self, orig_input: &InputState) {
        let mut post_ctx = None;
        self.update_frame_pre_battle(orig_input, &mut post_ctx);
        let Some(ctx) = post_ctx else {
            return;
        };
        if self.update_double_battle_frame(&ctx.input) {
            return;
        }
        // ShowDiploma installs a new CB2; finish this old field callback.
        if self.diploma.is_some() {
            return;
        }
        if self.update_battle_frame(&ctx.input) {
            return;
        }
        self.update_frame_post_battle(ctx);
    }

    #[inline(never)]
    fn update_frame_pre_battle(
        &mut self,
        input: &InputState,
        out_ctx: &mut Option<PostBattleFrameCtx>,
    ) {
        if (self.new_game.is_some() || self.intro.is_some())
            && !self.rope_item_pending
            && self.teleport_task.is_none()
            && self.rope_task.is_none()
            && self.encounter_flute_message.is_none()
            && self.script_overlay.is_none()
            && self.studio_interface.is_none()
        {
            if !self.help_outer_sound_frame_started {
                self.sfx.begin_frame();
            }
            self.help_outer_sound_frame_started = false;
            self.apply_pending_help_effects();
            let idle = InputState::new();
            let input = if self.dialogue_pointer_input_current() {
                input
            } else {
                read_keys(&idle);
                self.frame_button_pressed = false;
                self.frame_buttons.clear();
                &idle
            };
            self.tick_play_time();
            let handed = self.new_game.as_ref().map(|n| n.handed_over).unwrap_or(false);
            if handed {
                self.begin_oak_intro_scene();
            } else if let Some(ng) = &mut self.new_game {
                ng.tick(&mut self.sfx);
                return;
            }
            if let Some(mut intro) = self.intro.take() {
                let finished = intro.update(
                    input,
                    self.text_speed,
                    &mut self.sfx,
                    &mut self.player_name,
                    &mut self.rival_name,
                    &mut self.rng,
                );
                match intro.timer_event.take() {
                    Some(IntroTimerEvent::StartPlayerNaming) => self.start_startup_timer(),
                    Some(IntroTimerEvent::EndPlayerNaming) => self.seed_rng_and_set_trainer_id_lower(),
                    None => {}
                }
                if let Some((player, rival, female)) = finished {
                    drop(intro);
                    self.player_name = player;
                    self.rival_name = rival;
                    self.player_female = female;
                    self.finish_new_game_world();
                    return;
                }
                self.intro = Some(intro);
                return;
            }
        }

        // A completed step is a single CB1 input, not a deferred task that may
        // replay after a script/UI releases the field many callbacks later.
        let connection_arrival = self.pending_connection_arrival.take();
        // DoCB1_Overworld admits ordinary field actions before ScriptContext
        // and RunTasks. A later unlock cannot reuse this callback's pad.
        // Keep the actual input for existing UI owners and global printers.
        let field_actions_were_locked = self.field_controls_locked();
        let field_movement_owned_input = self.has_active_movements();
        let field_owner_at_entry = self.input_owner_mode(false) == "overworld";
        let shop_owned_input = self.shop.is_some();
        // A terminal wait registers one local FieldInput for the first CB1
        // with ScriptContext disabled (shutdown or a task-stopped wait). Keep the
        // global/physical input intact, including during an unlocked waitstate.
        let field_override = if field_owner_at_entry && !self.script_input_context_enabled()
            && self.quest_log_state() != 2 {
            self.native_script.input.take_field_keys()
        } else { None };
        // FieldInput_HandleCancelSignpost is CB1 input work, before the real
        // ScriptContext and Task80 passes, not a late Dialogue advance.
        self.process_signpost_cancel(field_override.as_ref().unwrap_or(input));
        {
            let cb1_pad = Self::held_direction(field_override.as_ref().unwrap_or(input));
            let mut starts_slice = false;
            if self.native_field_tasks.deferred_slice_countdown > 0 {
                self.native_field_tasks.deferred_slice_countdown -= 1;
                if self.native_field_tasks.deferred_slice_countdown == 0 {
                    starts_slice = true;
                    self.native_field_tasks.next_vblank_bg_dma_lines = 12;
                }
            }
            if field_owner_at_entry
                && !field_actions_were_locked
                && !field_movement_owned_input
                && !self.field_controls_locked()
                && !self.actor.is_moving()
                && self.turn_beat == 0
                && self.bump_frames == 0
            {
                if let Some(d) = cb1_pad.filter(|&d| !self.pad_wants_turn(d)) {
                    let (tx, ty) = self.actor.tile();
                    let (nx, ny) = match d {
                        Direction::Up => (tx, ty - 1),
                        Direction::Down => (tx, ty + 1),
                        Direction::Left => (tx - 1, ty),
                        Direction::Right => (tx + 1, ty),
                    };
                    let in_bounds = nx >= 0
                        && ny >= 0
                        && nx < self.map.map_width() as i32
                        && ny < self.map.map_height() as i32;
                    if in_bounds && !self.map.is_blocked(nx, ny) {
                        if self.native_field_tasks.connection_slice_lag > 0 {
                            self.native_field_tasks.deferred_slice_countdown =
                                std::mem::take(&mut self.native_field_tasks.connection_slice_lag);
                        } else {
                            starts_slice = true;
                            self.native_field_tasks.next_vblank_bg_dma_lines = 12;
                        }
                    }
                } else if cb1_pad.is_none() {
                    self.native_field_tasks.connection_slice_lag = 0;
                }
            }
            self.native_field_tasks.cb1_camera_slice = starts_slice;
            self.native_field_tasks.cb1_walking = self.actor.is_moving() || starts_slice;
        }
        // Sound events are stamped with this frame — the same clock the debug
        // protocol's traces number their records with (M510).
        if !self.help_outer_sound_frame_started { self.sfx.begin_frame(); }
        self.help_outer_sound_frame_started = false;
        self.apply_pending_help_effects();
        if self.rope_item_pending {
            let mut keep=true;
            if let Some(d)=self.dialogue.as_mut() {
                if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {keep=d.advance();}
                else {d.tick(text_speed_per_char(self.text_speed) as usize);}
            }
            if keep {return;}
            self.dialogue=None;self.rope_item_pending=false;self.start_rope_task();
        }
        let teleport_owned_field=self.teleport_task.is_some() || self.rope_task.is_some();
        self.tick_teleport_task();self.tick_rope_task();
        let teleport_idle=InputState::new();
        let input=if teleport_owned_field {&teleport_idle}else{input};
        let vs_seeker_owned_field = self.vs_seeker_task.is_some() || self.vs_seeker_reset_pending;
        self.tick_vs_seeker_reset();
        // Task_UsedBlackWhiteFlute owns eight frames, then the bag's own
        // printer and its acknowledgements. Pads cannot leave/use the bag
        // underneath the pending task.
        if let Some((mut elapsed, mut dialogue)) = self.encounter_flute_message.take() {
            let printing = elapsed >= 8;
            if !printing {
                elapsed += 1;
                if elapsed == 8 { self.sfx.play(firered_data::sfx::SE_GLASS_FLUTE); }
            }
            let mut keep = true;
            if printing && (input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B)) {
                self.sfx.play(firered_data::sfx::SE_SELECT);
                keep = dialogue.advance();
            } else if elapsed >= 8 {
                dialogue.tick(text_speed_per_char(self.text_speed) as usize);
            }
            if keep { self.encounter_flute_message = Some((elapsed, dialogue)); }
            return;
        }
        // The turn beat's own clock (M994) ticks here, top of the frame: its
        // frames are a *held movement*'s, so a box or a script does not pause
        // them (`AnimateSprites` runs the object events' movement every frame,
        // src/overworld.c:1460) — and the field's own input layer reads the pad
        // again on the frame the eighth has played out.
        self.tick_turn_beat();
        self.tick_selected_faces();
        // M560: a running `applymovement` advances one frame per frame and
        // takes the buttons away — the ROM's `waitmovement` blocks the script
        // and `lock`/`lockall` freeze the field. The forced player walk is the
        // one direction the task itself feeds (`player_script_dir`).
        let idle = InputState::new();
        // CB1 reads input before ScriptContext/RunTasks. A task that unlocks
        // later in this callback cannot return that already swallowed pad.
        let boulder_owned_input = self.boulder_push.is_some();
        self.try_strength_field_input(field_override.as_ref().unwrap_or(input));
        // Script predicates read gMain.newKeys even while held movement owns
        // field controls. Freeze tasks leave an enforced-look held action.
        let script_input = input;
        let input = if boulder_owned_input || self.boulder_push.is_some() { &idle } else { input };
        // Existing overlays consume edges here. Script button predicates read
        // the separately captured global NEW/HELD channels in script_input.
        self.frame_button_pressed = [GbButton::A, GbButton::B, GbButton::Start]
            .iter()
            .any(|b| script_input.is_just_pressed(*b));
        self.frame_buttons.clear();
        for b in [
            GbButton::A,
            GbButton::B,
            GbButton::Up,
            GbButton::Down,
            GbButton::Left,
            GbButton::Right,
            GbButton::Start,
        ] {
            if script_input.is_just_pressed(b) {
                self.frame_buttons.push(b);
            }
        }
        self.tick_cutscene();
        let input = if self.dialogue_pointer_input_current() { input } else {
            read_keys(&idle);
            self.frame_button_pressed = false;
            self.frame_buttons.clear();
            &idle
        };
        // The blob's own clock (M849) runs with the ride, once the effect is
        // through: its animation is a sprite the ROM keeps on the field
        // (`FLDEFF_SURF_BLOB` stays in the active list while the player is on
        // the water).
        if self.surf_blob.is_some() && self.script_overlay.is_none() {
            self.tick_surf_blob();
        }
        // Remaining legacy overlays still own this early callback return.
        // Task-backed field lists run below, after ScriptContext; their answer
        // callback enables bytecode for the next real script pass.
        if self.script_overlay.is_some() && self.tick_script_overlay(input) {
            return;
        }
        self.tick_ice_step();
        self.tick_deoxys_rock();
        self.tick_deoxys_shatter();
        let interface_was_open = self.studio_interface.is_some();
        if let Some(mut menu) = self.studio_interface.take() {
            // Poll an already-open authored interface before ScriptContext.
            // Its opening press cannot also choose a row, and its dismissal
            // edge belongs to this interface even if the script resumes now.
            if let Some(result) = menu.update(&self.frame_buttons) {
                self.vars.set("VAR_RESULT", result);
            } else {
                self.studio_interface = Some(menu);
            }
            self.frame_button_pressed = false;
            self.frame_buttons.clear();
        }
        // A waitbuttonpress edge belongs to that wait. Releasing the script
        // must not feed the same edge back into the sign/object interaction.
        let script_button_consumed = (self.frame_button_pressed
            && self.script_run.as_ref().is_some_and(|r| r.wait == ScriptWait::Button))
            || (self.multichoice.is_some()
                && self.script_run.as_ref().is_some_and(|r| r.wait == ScriptWait::Multichoice));
        // This is the first actual Double callback after its field transition,
        // including Tower's existing direct callback path. Retire field-only
        // tasks/windows once; never reset them when merely constructing a DB.
        let double_callback=self.double_battle.is_some()&&self.trainer_intro.is_none();
        if double_callback {self.native_enter_double_field_message_callback();}
        #[cfg(target_os = "none")]
        if self.battle.is_some() && self.encounter_intro.is_none() && self.trainer_intro.is_none() {
            if self.native_field_message.has_allocated_buffers() {
                self.native_free_field_message_windows();
            }
            self.dialogue = None;
            if !self.field_pictures.has_visible_sprite() && !self.field_pictures.has_visible_window() {
                self.reset_field_picture_windows();
            }
            self.registry.prune_except(&[]);
            if self.map.can_suspend_during_battle() {
                self.map.suspend_for_battle();
            }
        }
        // DoCB1_Overworld selects a field context before CB2's ScriptContext
        // pass. Sample ownership at entry so closing a UI cannot reuse its A.
        let cb1_available = field_owner_at_entry && !field_actions_were_locked
            && self.input_owner_mode(false) == "overworld" && !self.field_controls_locked()
            && !teleport_owned_field && self.teleport_task.is_none() && self.rope_task.is_none()
            && self.quest_log_state()!=2;
        let mut cb1_admitted = false;

        if cb1_available {
            // ProcessPlayerFieldInput begins with ResetFacingNpcOrSignpostVars.
            self.vars.set("VAR_TEXT_COLOR",255);self.text_color=None;
            self.msg_signpost=false;
            self.cb1_script_setup_only = true;
            // Original sight reads PlayerGetDestCoords even during a step.

            if let Some((npc, tid, remaining)) = self.check_sight_trainer() {
                cb1_admitted = self.begin_trainer_sight(npc, tid, remaining);
            }
            if !cb1_admitted { cb1_admitted = self.try_run_on_frame_map_script(); }
            if !cb1_admitted {
                if let Some((epoch, x, y)) = connection_arrival {
                    if epoch == self.map_entry_epoch && self.actor.tile() == (x, y)
                        && !self.actor.is_moving()
                    {
                        cb1_admitted = self.process_arrival_events(x, y);
                    }
                }
            }
            if !cb1_admitted && !self.actor.is_moving() && !field_movement_owned_input {
                let field_input = field_override.as_ref().unwrap_or(input);
                cb1_admitted = self.process_walk_into_sign(field_input, input, false);
                if !cb1_admitted { cb1_admitted = self.process_a_field_interaction(field_input); }
                if !cb1_admitted { cb1_admitted = self.process_unregistered_select(field_input); }
            }
            let keys = field_override.as_ref().unwrap_or(input);
            if cb1_admitted || (!field_movement_owned_input && (keys.is_just_pressed(GbButton::Start)
                || keys.is_just_pressed(GbButton::Select) && self.registered_item.is_some())) {
                self.dismiss_map_name_popup();
            }
            self.cb1_script_setup_only = false;
        }
        self.native_trace_field_message_phase("Before");
        self.tick_script_run();
        self.native_trace_script_phase("ScriptContext");
        self.native_trace_field_message_phase("ScriptContext");
        // OverworldBasic: ScriptContext precedes RunTasks. A Wing task created
        // by this script runs now, reading live8004/8005 before the sprite pass.
        // The same native pool belongs to the currently installed callback.
        // Once this real Battle owner exists, only BattleMainCB2's tail may
        // walk it. Keep ordinary pre-handoff field dispatch intact.
        // Task_BattleStart has priority 1 and observes the poison task before
        // its priority-80 callback (including the callback that destroys it).
        let poison_before_tasks = self.native_field_tasks.poison_active();
        if !double_callback && (!self.battle.as_ref().is_some_and(|b| b.has_native_sendout())
            || self.trainer_intro.is_some() && poison_before_tasks) {
            self.tick_vs_seeker_task();
            self.tick_itemfinder();
            self.tick_poke_flute();
            self.tick_whiteout_recovery(script_input);
            self.tick_native_field_tasks();
            self.tick_link_handshake(script_input);
            if self.field_easy_chat_opening() { return; }
            self.tick_healing_task();
            self.native_trace_script_phase("RunTasks");
        self.native_trace_field_message_phase("RunTasks");
        }
        // Held movement belongs to AnimateSprites, after ScriptContext and
        // RunTasks. waitmovement above observes the preceding sprite pass.
        // Shadow sampling remains inside the shared helper before objects.
        self.tick_field_movement_sprite_callbacks();
        self.tick_healing_sprites();
        self.animate_itemfinder();
        if shop_owned_input || self.shop.is_some() { self.finish_shop_field_callback(); }
        self.native_trace_script_phase("AnimateSprites");
        self.quest_log_run_tasks();
        self.quest_log_sprite_pass();
        let quest_log_no_arrow_returned = self.quest_log_auto_scroll();
        let script_button_consumed = script_button_consumed
            || self.script_run.as_ref().is_some_and(|r| matches!(r.wait,
                ScriptWait::Button | ScriptWait::Multichoice | ScriptWait::MultichoiceAnswer));
        // Newly issued held face actions belong to this frame's sprite pass,
        // including when a message below returns from the field loop early.
        self.tick_selected_faces();
        self.field_pictures.build_oam();
        if interface_was_open || self.studio_interface.is_some() { return; }
        if cb1_admitted && self.dialogue.is_some() { return; }
        let input = if script_button_consumed || cb1_admitted { &idle } else { input };
        let field_input = if script_button_consumed || cb1_admitted { &idle }
            else { field_override.as_ref().unwrap_or(input) };
        // `SetCB2WhiteOut` (M710): the field-poison script handed the screen
        // to `CB2_WhiteOut`, which resets the script context (src/overworld.c:
        // 1552-1556) — the run goes with it and the whiteout follows.
        if self.pending_cb2_whiteout {
            self.pending_cb2_whiteout = false;
            self.script_run = None;
            self.whiteout();
        }
        // Tileset animations tick with the field whatever else is up
        // (`UpdateTilesetAnimations` runs from the overworld's own callback,
        // so the flowers and water keep moving behind a message box or a menu
        // — the field oracle's sign scene measures exactly that).
        self.tick_tileset_anims();
        // A scene's own door (`opendoor`/`closedoor`, no warp): 16 frames.
        if let Some(mut d) = self.scene_door.take() {
            d.frame += 1;
            // An *opened* door stays at its final frame until the script's
            // `closedoor` (M578); a closing one is done once its 16 frames are
            // up — its last frame is the plain closed tile, and a state left
            // behind used to hold every later cutscene on the map forever
            // (`tick_cutscene`'s own guard, M720: the Pallet Town door the
            // grass intercept closes before its warp).
            if d.frame < SCENE_DOOR_FRAMES || (d.hold && d.opening) {
                self.scene_door = Some(d);
            }
        }
        // The cutscene queue's `delay N` clock.
        self.cutscene_delay = self.cutscene_delay.saturating_sub(1);
        // The emote bubble's own clock (`MovementAction_Emote*`: the field
        // effect's 4/4/52 animation, `src/trainer_see.c:604-638`).
        self.tick_emote();
        // The save's play clock (play_time.c): whole hours are what the fan
        // club's decay reads.
        self.tick_play_time();

        // The Pokémon League lighting task (M587) steps every frame it is
        // armed, like `Task_RunPokemonLeagueLightingEffect`.
        self.tick_league_lighting();
        // The Sea Cottage's teleporter task runs on the field's own frames
        // (`CreateTask` at priority 0, `Task_DrawTeleporterHousing` /
        // `…Cable`) while the script that started it walks on.
        self.tick_teleporter_anim();
        // `fadescreen`'s palette blend steps here too (M761).
        // SUNNY's weather task runs after the priority-zero TELEPORT task,
        // before UpdatePaletteFade. It observes the preceding palette state.
        let default_exit_fading = self.warp_anim.as_ref().is_some_and(|w|
            matches!(w.kind, WarpKind::DefaultExit { fade, .. } if w.weather_fade.as_ref().map_or(fade.active(),crate::fade::WeatherFadeIn::active)));
        if let Some(fog)=&mut self.weather_gamma.fog {
            fog.update(
                firered_data::platform::round_f32_i32(self.camera.position.x),
                firered_data::platform::round_f32_i32(self.camera.position.y),
            );
        }
        if self.teleport_weather_palette_state!=1 { self.weather_gamma.tick(); }
        if self.teleport_weather_palette_state==1 && self.screen_fade.is_none() && !default_exit_fading {
            self.teleport_weather_palette_state=0;
        }
        self.tick_screen_fade();
        if teleport_owned_field || self.teleport_task.is_some() || self.rope_task.is_some() {
            self.tick_npcs();
            return;
        }
        // The PC's own turn-on flicker (`Task_AnimatePcTurnOn`, M763).
        self.tick_pc_anim();
        // VBlank counter is a volatile binding, counting battle/menu frames
        // too. Only the native timer specials change that binding.
        if self.tower_timer_running {
            if let Some(tw) = &mut self.tower {
                tw.tick(1);
            }
        }

        // `Task_NewGameScene`（src/oak_speech.c:708-795）：菜单交棒之后那 11 格。
        // 每帧一格（case 6 等背景图解压），case 10 把屏幕交给 Controls Guide。
        {
            let handed = self.new_game.as_ref().map(|n| n.handed_over).unwrap_or(false);
            if handed {
                self.begin_oak_intro_scene();
            } else if let Some(ng) = &mut self.new_game {
                ng.tick(&mut self.sfx);
                return; // 这一帧还是那 11 格自己的屏幕
            }
        }

        // New-game cut-scene owns the screen until it finishes; the world
        // only loads afterwards (decomp: scene → CB2_NewGame → bedroom).
        if let Some(mut intro) = self.intro.take() {
            let finished = intro.update(
                    input,
                    self.text_speed,
                    &mut self.sfx,
                    &mut self.player_name,
                    &mut self.rival_name,
                    &mut self.rng,
                );
            match intro.timer_event.take() {
                Some(IntroTimerEvent::StartPlayerNaming) => self.start_startup_timer(),
                Some(IntroTimerEvent::EndPlayerNaming) => self.seed_rng_and_set_trainer_id_lower(),
                None => {}
            }
            if let Some((player, rival, female)) = finished {
                drop(intro);
                self.player_name = player;
                self.rival_name = rival;
                self.player_female = female; // `gSaveBlock2Ptr->playerGender`
                self.finish_new_game_world();
                return; // CB2_NewGame loads under black before field control resumes.
            }
            self.intro = Some(intro);
            return;
        }

        if let Some(mut arrival) = self.new_game_arrival.take() {
            // Locking the field pad does not pause ScriptContext1. The
            // bedroom's FirstWarpIn turns north while its palettes fade.
            self.tick_script_run();
            self.face_player_animation(); // the locked PLAYER callback still selects its facing pose
            if !arrival.tick() { self.new_game_arrival = Some(arrival); }
            return; // Task_ExitNonDoor locks the pad until the fade is complete.
        }

        if self.native_battle_reshow.is_some(){self.tick_native_battle_reshow(input);return;}

        // Non-live/evolution lessons still have their own legacy return.
        // Live battle HM refusals are owned by native_battle_learn.
        if self.battle_learn_hm_retry {
            let done=self.dialogue.as_ref().is_none_or(|d|d.finished_page());
            if done {
                self.battle_learn_hm_retry=false;self.dialogue=None;
                if let Some((who,name))=self.pending_learns.first().cloned() {
                    self.announce_learn_ask(who,name);
                }
            } else if let Some(d)=self.dialogue.as_mut() {
                d.tick(text_speed_per_char(self.text_speed) as usize);
            }
            self.run_learning_battle_cb2(input);
            return;
        }

        if self.battle_move_learning {
            self.tick_live_battle_learn(input);
            self.run_learning_battle_cb2(input);
            return;
        }

        // An evolution returns CB2 to BattleMainCB2. The next CB1 observes
        // that return, the following one tries the next party bit, and only
        // a later ReturnFromBattle callback publishes the field result.
        if self.evolution_scene.is_none() && self.battle_evolution_return.is_some() {
            let resume=self.battle_evolution_return.as_ref().unwrap().resume;
            match resume {
                BattleEvolutionResume::Learn=> {
                    // Existing full-moveset asks must finish before selecting
                    // an evolution; their menu handles input below.
                    if self.pending_learns.is_empty() {
                        self.battle_evolution_return.as_mut().unwrap().resume=BattleEvolutionResume::TryNext;
                        self.fade_level=1.0;
                        return;
                    }
                }
                BattleEvolutionResume::Wait=> {
                    self.battle_evolution_return.as_mut().unwrap().resume=BattleEvolutionResume::TryNext;
                    return;
                }
                BattleEvolutionResume::TryNext=> {
                    let started=self.start_next_pending_evolution();
                    self.battle_evolution_return.as_mut().unwrap().resume=if started {
                        BattleEvolutionResume::Wait
                    } else {BattleEvolutionResume::Return};
                    return;
                }
                BattleEvolutionResume::Return=> {
                    self.battle=Some(self.battle_evolution_return.take().unwrap().battle);
                }
            }
        }
        if self.evolution_scene.is_none()
            && self.battle.is_none() && self.double_battle.is_none()
            && self.pending_learns.is_empty() && !self.pending_evolutions.is_empty()
        {self.start_next_pending_evolution();}

        // Evolution owns the frame; its ending callback still belongs to
        // CB2_EvolutionSceneUpdate, not to field scripts or map music.
        if self.evolution_scene.is_some() {
            if self.tick_evolution(input) { return; }
            if self.link.pending_trade_return_slot.is_some() {
                self.complete_link_trade_after_evolution();
                return;
            }
        }
        if let Some(saved)=self.battle_evolution_return.as_ref() {
            if saved.resume!=BattleEvolutionResume::Learn || (self.menu.is_none() && self.dialogue.is_none()) {return;}
        }

        // Door-warp cutscene owns the frame (input locked, M268).
        if let Some(mut w) = self.warp_anim.take() {
            self.advance_warp(&mut w);
            if w.stage != 5 {
                self.warp_anim = Some(w);
            }
            return;
        }

        // Trainer sight ritual owns the frame (M273): "!" -> approach ->
        // face -> battle. Player input is locked throughout.
        if self.sight_anim.as_ref().is_some_and(|s|s.task.is_none()) {
            let mut sa = self.sight_anim.take().unwrap();
            if !self.advance_sight(&mut sa) { self.sight_anim=Some(sa); }
            return;
        }
        // Retail Task80 must not return here: an in-flight player step still
        // reaches its real actor/sprite update while field controls are locked.

        // `FieldCB_ContinueScriptHandleMusic`'s `FadeInFromBlack`
        // (src/field_fadetransition.c:155-161): the map comes back over 16
        // frames after a battle handed it over (M715).
        if let Some(f) = self.field_fade_in {
            let next = f + 1;
            if next >= FIELD_FADE_IN_FRAMES {
                self.field_fade_in = None;
                self.fade_level = 0.0;
            } else {
                self.field_fade_in = Some(next);
                self.fade_level = 1.0 - next as f32 / FIELD_FADE_IN_FRAMES as f32;
            }
        }

        // The save dialog's own clock (`Task_SaveDialog`'s stages).
        if self.save_dialog.as_ref().is_some_and(|d| !matches!(d.stage, SaveStage::Ask | SaveStage::Overwrite)) {
            self.tick_save_dialog(input);
            return;
        }

        // `CB2_WhiteOut`'s black hold (src/overworld.c:1545-1568): the field
        // callback is switched away for those 120 frames, so nothing else on
        // the field runs — no encounter can begin, no script ticks — and
        // `DoWhiteOut` only happens when the count runs out.
        if let Some(f) = self.whiteout_blackout {
            let left = f.saturating_sub(1);
            self.whiteout_blackout = (left > 0).then_some(left);
            if left == 0 {
                self.do_whiteout();
            }
            return;
        }

        // Wild-battle intro blink (battle_transition.c Task_Intro,
        // CreateIntroTask(0,0,2,2,2)): two gray blinks — blend +2/frame to
        // 16 then -2/frame back, 8 frames each way, 32 frames total — then
        // FadeScreenBlack (full black) and the battle builds. The per-map
        // swirl/shuffle body is an approximation gap (scanline effects).
        if poison_before_tasks && (self.pending_encounter.is_some()
            || self.trainer_intro.as_ref().is_some_and(|intro| intro.frame == 0)) { return; }
        if self.encounter_intro.is_none() {
            if let Some(pair) = self.pending_encounter.take() {
                self.begin_wild_encounter_intro(pair);
            }
        }
        if let Some(intro) = &mut self.encounter_intro {
            intro.frame += 1;
            // `Task_Intro` first (M727): `Transition_StartIntro` creates it
            // with `CreateIntroTask(0, 0, 2, 2, 2)` and `Transition_WaitForIntro`
            // holds the body back until `IsIntroTaskDone` — every transition
            // starts with the same two gray blinks (8 frames up to
            // `RGB(11,11,11)` and 8 back, twice), 32 frames of them, and then
            // the task chain's own hand-over frame before the body's `Init`.
            if intro.frame <= INTRO_BLINK_FRAMES {
                let gray = 11.0 / 31.0; // RGB(11,11,11) 5-bit
                let phase = intro.frame % 16; // 1..=8 rising, 9..=16 falling
                let tri =
                    if phase <= 8 { phase as f32 / 8.0 } else { (16.0 - phase as f32) / 8.0 };
                self.fade_level = tri;
                self.fade_color = (gray, gray, gray);
                return;
            }
            if intro.frame <= INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES {
                // The chain's quiet frame (see `INTRO_HANDOVER_FRAMES`): the
                // blend is already back at zero, so this frame draws exactly
                // what the last blink frame did.
                return;
            }
            let done = match intro.transition {
                // `Slice_Main` + `Slice_End` (src/battle_transition.c:2318-
                // 2360): the push runs to the screen's width, then
                // `FadeScreenBlack` hands the frame to the battle.
                firered_data::battle_transition::Transition::Slice => {
                    let reached = intro.slice.step(SCREEN_W as i32);
                    if reached {
                        self.fade_level = 1.0;
                        self.fade_color = (0.0, 0.0, 0.0);
                    }
                    reached
                }
                // `Task_ClockwiseWipe` (M727, src/battle_transition.c:1207-
                // 1405): the cave wild encounter's own body. Its sweeps turn
                // the black wedge clockwise around the field (37 frames), then
                // `ClockwiseWipe_End`'s `FadeScreenBlack` drops the screen to
                // black for the battle.
                firered_data::battle_transition::Transition::ClockwiseWipe => {
                    let done = intro.wipe.as_mut().map(|w| w.step()).unwrap_or(true);
                    if done {
                        self.fade_level = 1.0;
                        self.fade_color = (0.0, 0.0, 0.0);
                    }
                    done
                }
                // `Task_WhiteBarsFade` (M731): six bars light their own rows
                // toward white in a staggered sweep, then the palette blend
                // darkens the screen for the battle.
                firered_data::battle_transition::Transition::WhiteBarsFade => {
                    let done = intro.bars.as_mut().map(|b| b.step()).unwrap_or(true);
                    if done {
                        self.fade_level = 1.0;
                        self.fade_color = (0.0, 0.0, 0.0);
                    }
                    done
                }
                // `Task_GridSquares` (M732): one tile fills the screen and
                // its own art shrinks away stage by stage, then the end's
                // fade to black.
                firered_data::battle_transition::Transition::GridSquares => {
                    let done = intro.grid.as_mut().map(|g| g.step()).unwrap_or(true);
                    if done {
                        self.fade_level = 1.0;
                        self.fade_color = (0.0, 0.0, 0.0);
                    }
                    done
                }
                // `Task_Wave` (M733): every scanline's window sweeps right
                // along a sine, eating the field from the left.
                firered_data::battle_transition::Transition::Wave => {
                    let done = intro.wave.as_mut().map(|w| w.step()).unwrap_or(true);
                    if done {
                        self.fade_level = 1.0;
                        self.fade_color = (0.0, 0.0, 0.0);
                    }
                    done
                }
                // `Task_Ripple` (M733): the rows wobble vertically and the
                // palette then fades to black — the fade is the game's own
                // `fade_level`, so the field draw applies it.
                firered_data::battle_transition::Transition::Ripple => {
                    let done = intro.ripple.as_mut().map(|r| r.step()).unwrap_or(true);
                    if let Some(r) = &intro.ripple {
                        self.fade_level = r.fade() as f32 / 16.0;
                        self.fade_color = (0.0, 0.0, 0.0);
                    }
                    done
                }
                // `Task_Blur` (M735): the mosaic blocks grow over the field
                // while the palette fades to black.
                firered_data::battle_transition::Transition::Blur => {
                    let done = intro.blur.as_mut().map(|b| b.step()).unwrap_or(true);
                    if let Some(b) = &intro.blur {
                        self.fade_level = b.fade() as f32 / 16.0;
                        self.fade_color = (0.0, 0.0, 0.0);
                    }
                    done
                }
                // The rest are still the recorded gap (the wild rows' own
                // ANGLED_WIPES has no body of its own on this side).
                _ => true,
            };
            if done {
                let pair = intro.pair.clone();
                self.encounter_intro = None;
                self.enable_help_for_current_playback();
                if self.pending_roamer {
                    self.pending_roamer = false;
                    self.start_roamer_battle();
                } else {
                    self.start_wild_battle(&pair.0, pair.1);
                }
            }
            return;
        }

        // A trainer battle's own opening owns the frame (M728): the battle is
        // already built, but `CreateBattleStartTask` plays `Task_Intro`'s two
        // gray blinks and the row's body first, and the player's input is dead
        // until `FadeScreenBlack` hands the frame over.
        if let Some(intro) = &mut self.trainer_intro {
            if intro.frame == 0 { self.help.disable(); }
            intro.frame += 1;
            if intro.frame <= INTRO_BLINK_FRAMES {
                let gray = 11.0 / 31.0; // RGB(11,11,11) 5-bit
                let phase = intro.frame % 16; // 1..=8 rising, 9..=16 falling
                let tri =
                    if phase <= 8 { phase as f32 / 8.0 } else { (16.0 - phase as f32) / 8.0 };
                self.fade_level = tri;
                self.fade_color = (gray, gray, gray);
                return;
            }
            if intro.frame <= INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES {
                // The chain's quiet frame (see `INTRO_HANDOVER_FRAMES`): the
                // blend is already back at zero and the body's `Init` runs one
                // frame later, so this frame draws exactly what the last blink
                // frame did. The ROM measures the same frame here — the
                // trainer intro's window starts one frame later than the old
                // model's (docs/regression-m1007 §2).
                return;
            }
            // The body (`PokeballsTrail_End` waits for its own last ball to
            // leave the screen); the row's other picks are still the recorded
            // gap and are over at once, so only their `FadeScreenBlack` shows.
            let done = if let Some(trail) = &mut intro.trail {
                trail.step_shared(&mut self.rng)
            } else if let Some(angled) = &mut intro.angled {
                angled.step()
            } else if let Some(shuffle) = &mut intro.shuffle {
                // `Task_Shuffle` / `Task_Swirl` / `Task_Ripple` all end with
                // their own palette fade, which the game's own `fade_level`
                // carries.
                let done = shuffle.step();
                self.fade_level = shuffle.fade() as f32 / 16.0;
                self.fade_color = (0.0, 0.0, 0.0);
                done
            } else if let Some(swirl) = &mut intro.swirl {
                let done = swirl.step();
                self.fade_level = swirl.fade() as f32 / 16.0;
                self.fade_color = (0.0, 0.0, 0.0);
                done
            } else if let Some(ripple) = &mut intro.ripple {
                let done = ripple.step();
                self.fade_level = ripple.fade() as f32 / 16.0;
                self.fade_color = (0.0, 0.0, 0.0);
                done
            } else if let Some(grid) = &mut intro.grid {
                grid.step()
            } else if let Some(blur) = &mut intro.blur {
                let done = blur.step();
                self.fade_level = blur.fade() as f32 / 16.0;
                self.fade_color = (0.0, 0.0, 0.0);
                done
            } else if let Some(big) = &mut intro.big {
                big.step()
            } else {
                true
            };
            if !done {
                return; // the body still owns the frame
            }
            if !intro.faded {
                intro.faded = true;
                self.fade_level = 1.0;
                self.fade_color = (0.0, 0.0, 0.0);
                return;
            }
            self.fade_level = 0.0;
            self.trainer_intro = None;
            self.enable_help_for_current_playback();
            return;
        }

        // CB2_InitBattle creates the ordinary trainer party before entry
        // effects, after the field transition has released this callback.
        if self.trainer_party_ot_pending {
            self.trainer_party_ot_pending=false;
            if let Some(b)=&mut self.battle {
                // CB2_InitBattleInternal resets tasks for FIRST_BATTLE too.
                // Its separate Oak opening does not enter the ordinary
                // native opening's InitVideo callback. Retire field movement
                // tasks at this one initialization boundary, not when a
                // later battle controller happens to need the resource pool.
                if b.has_first_battle_tutorial() { self.native_field_tasks.reset(); }
                firered_data::trainers::assign_nonshiny_ot(&mut b.enemy,&mut self.rng);
                for mon in &mut b.enemy_queue {firered_data::trainers::assign_nonshiny_ot(mon,&mut self.rng);}
            } else if let Some(b)=&mut self.double_battle {
                for actor in &mut b.enemy {firered_data::trainers::assign_nonshiny_ot(&mut actor.mon,&mut self.rng);}
                for mon in &mut b.enemy_bench {firered_data::trainers::assign_nonshiny_ot(mon,&mut self.rng);}
            }
        }

        *out_ctx = Some(PostBattleFrameCtx {
            input: input.clone(),
            field_input: field_input.clone(),
            field_actions_were_locked,
            field_movement_owned_input,
            boulder_owned_input,
            shop_owned_input,
            vs_seeker_owned_field,
            quest_log_no_arrow_returned,
        });
    }

    #[inline(never)]
    fn update_frame_post_battle(&mut self, ctx: PostBattleFrameCtx) {
        let input = &ctx.input;
        let field_input = &ctx.field_input;
        let field_actions_were_locked = ctx.field_actions_were_locked;
        let field_movement_owned_input = ctx.field_movement_owned_input;
        let boulder_owned_input = ctx.boulder_owned_input;
        let shop_owned_input = ctx.shop_owned_input;
        let vs_seeker_owned_field = ctx.vs_seeker_owned_field;
        let quest_log_no_arrow_returned = ctx.quest_log_no_arrow_returned;

        // The shared shop task already consumed this callback's pad. Closing
        // it cannot recycle A/B/START into another field interaction.
        if shop_owned_input || self.shop.is_some() {
            return;
        }

        // Pokémon Center PC terminal takes input while open.
        if self.native_mailbox_intercepts() {
            self.tick_native_mailbox(input);
            return;
        }
        if self.pc_menu.is_some() && (self.native_mailbox.is_none() || self.native_mailbox_items_active()) {
            let mut pc = self.pc_menu.take().unwrap();
            let fade_active = self.hall_of_fame_pc_return.as_ref().and_then(|(_, fade)| fade.as_ref()).is_some_and(|fade| fade.active());
            let idle = InputState::new();
            let mut keep = pc.update(if fade_active { &idle } else { input }, self);
            let scripted_storage_exit = self.field_pc.owns(pc_field::Service::Storage) && pc.selecting;
            if scripted_storage_exit {
                keep = false;
                self.finish_script_pc_service(pc_field::Service::Storage);
            }
            if !keep {
                // LOG OFF / B on the field terminal's selector ends
                // `EventScript_PC`: `EventScript_TurnOffPC`'s `playse
                // SE_PC_OFF` + `special AnimatePcTurnOff` (data/scripts/pc.inc:
                // 78-85, src/field_specials.c:281-330) darken the machine
                // again.  The bedroom's own PC is a script's business (its
                // `…_EventScript_PC` runs the same pair, M763).
                if pc.kind == PcKind::Field && !scripted_storage_exit {
                    self.sfx.play(firered_data::sfx::SE_PC_OFF);
                    self.vars.set("VAR_0x8004", 0);
                    self.animate_pc_turn_off();
                }
            }
            self.pc_menu = if keep { Some(pc) } else { None };
            if self.native_mailbox_items_active()
                && self.pc_menu.as_ref().is_some_and(|pc| pc.page == 0) {
                self.native_mailbox_items_finished();
            }
            return;
        }

        // The Berry Crush rankings screen (`Task_ShowBerryCrushRankings`): A or
        // B takes it down and the script's `waitstate` picks the scene back up
        // (src/berry_crush.c:3163-3168, M764).
        if self.berry_rankings {
            if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
                self.berry_rankings = false;
            }
            return;
        }

        // The rod's task owns the field while it runs (M766): the window's
        // printer, the press that releases it and the state machine all step
        // on this frame, and the pad does nothing else — the player's own
        // field controls are locked from `Fishing1` on
        // (`LockPlayerFieldControls` + `preventStep`, src/field_player_avatar.c:
        // 1695-1701).
        if self.fishing.is_some() {
            self.tick_fishing(input);
            return;
        }
        if vs_seeker_owned_field {
            if self.vs_seeker_reset_pending { self.tick_npcs(); }
            return;
        }

        // The Game Corner prize counter's list owns input while it is up
        // (`multichoice`); the greeting, the confirm and the receipt ride the
        // ordinary field dialogue below.
        if self
            .prize_menu
            .as_ref()
            .is_some_and(|p| p.stage == CounterStage::Choose)
        {
            let mut pm = self.prize_menu.take().unwrap();
            pm.choose_input(input, self);
            // A pick hands the screen to the yes/no dialogue; NO THANKS (or B)
            // ends the exchange right here (`…_EndPrizeExchange`).
            if pm.stage != CounterStage::Result || self.dialogue.is_some() {
                self.prize_menu = Some(pm);
            }
            return;
        }
        // The MAIL read view takes input while it is up (`ShowMailCB_WaitButton
        // → ShowMailCB_Teardown` hands the screen to its saved callback).
        if self.mail_view.is_some() {
            let mut view = self.mail_view.take().unwrap();
            let keep = view.update(input);
            self.mail_view = if keep { Some(view) } else { None };
            return;
        }
        // The BERRY POUCH screen takes input while it is up.
        if self.pouch.is_some() {
            let mut pouch = self.pouch.take().unwrap();
            let keep = pouch.update(input, self);
            self.pouch = if keep { Some(pouch) } else { None };
            return;
        }
        if self
            .coin_counter
            .as_ref()
            .is_some_and(|c| c.stage == CounterStage::Choose)
        {
            let mut cc = self.coin_counter.take().unwrap();
            cc.choose_input(input, self);
            self.coin_counter = Some(cc);
            return;
        }
        // The thirsty girl's "give her which drink?" list owns input while it
        // is up (its pick prints the reward, and EXIT is the script's silent
        // `…_DontGiveDrink`).
        if self
            .thirsty_girl
            .as_ref()
            .is_some_and(|t| t.stage == CounterStage::Choose)
        {
            let mut tg = self.thirsty_girl.take().unwrap();
            tg.choose_input(input, self);
            if tg.stage != CounterStage::Result || self.dialogue.is_some() {
                self.thirsty_girl = Some(tg);
            }
            return;
        }
        // The vending machine's list owns input while it is up; its message
        // windows (the machine's own line, the can line) ride the field
        // dialogue below.
        if self
            .vending
            .as_ref()
            .is_some_and(|v| v.stage == CounterStage::Choose)
        {
            let mut vm = self.vending.take().unwrap();
            vm.choose_input(input, self);
            self.vending = Some(vm);
            return;
        }

        // Elevator floor-select takes input while open.
        if self.elevator_menu.is_some() {
            let mut em = self.elevator_menu.take().unwrap();
            let picked = em.update(input, &mut self.sfx);
            match picked {
                Some((dest, _, _)) if dest.is_empty() => {
                    // B: close
                }
                Some((dest, px, py)) => {
                    // Warp to the chosen floor's lift pad.
                    self.enter_map(&dest, px, py);
                }
                None => {
                    self.elevator_menu = Some(em);
                }
            }
            return;
        }

        // ProcessPlayerFieldInput checks trainer sight before START,
        // SELECT, interaction or movement (field_control_avatar.c:209).
        // Existing screens and messages retain their own input callback.

        if !field_actions_were_locked && !field_movement_owned_input && self.menu.is_none()
            && !field_input.is_just_pressed(GbButton::Start) && field_input.is_just_pressed(GbButton::Select) {
            match self.registered_item.clone() {
                // The ROM's SELECT uses the registered item
                // (`UseRegisteredItem` → the item's own field use).
                Some(name) => {
                    if let Some(slot) = self.bag.slots.iter().position(|(n, _)| *n == name) {
                        if self.items.get(&name).and_then(|item|item.field_use_func.as_deref()) == Some("FieldUseFunc_TownMap") {
                            self.open_item_town_map();
                            return;
                        }
                        if self.items.get(&name).and_then(|item|item.field_use_func.as_deref())==Some("FieldUseFunc_TeachyTv") {
                            self.begin_teachy_tv(crate::teachy_tv::ReturnTo::Field);
                            return;
                        }
                        if self.items.get(&name).and_then(|item|item.field_use_func.as_deref())==Some("FieldUseFunc_FameChecker") {
                            self.begin_native_fame_checker();
                            // The registered item's task runs in this field
                            // callback; its SELECT must not reach movement.
                            self.tick_native_fame_checker(input);
                            return;
                        }
                        let needs_target = crate::battle::StartMenu::item_needs_target(
                            &self.items,
                            &name,
                        );
                        if needs_target {
                            self.open_party_pick(
                                crate::battle::PartyPick::RegisteredUse(name, slot),
                                "Use on which POKéMON?",
                            );
                        } else {
                            let msg = self.use_bag_item_on(slot, 0);
                            if !msg.is_empty() {
                                self.notice = Some(msg);
                            }
                        }
                    } else {
                        // The item left the bag: the registration goes with it.
                        self.registered_item = None;
                    }
                }
                // Empty/stale registration was admitted through the real
                // EventScript_BagItemCanBeRegistered at CB1 above.
                None => {},
            }
        }

        if self.update_start_menu_frame(field_input, field_actions_were_locked, field_movement_owned_input) {
            return;
        }

        // New-game intro: a NEW GAME enters the world with the Oak speech
        // immediately (decomp CB2_NewGame → oak speech intro), so it fires
        // wherever the player spawns — the lab fallback covers old saves and
        // screenshot spawns that start inside the lab directly.
        // (The new-game intro — controls guide, Pikachu pages, Oak speech,
        // and both naming screens — runs as the dedicated cut-scene started
        // by NEW GAME; see IntroScene. It no longer triggers from a map.)

        // Name-entry overlay takes over input while open (the in-game
        // renaming contexts reuse this screen): the NAME RATER's rename
        // writes through `ChangePokemonNickname_CB`'s SetMonData, while the
        // intro's own screens take the player/rival names.
        if let Some(entry) = self.name_entry.as_mut() {
            if entry.update_with_sound(input,&mut self.sfx).is_some() {
                if let Some((mon, old)) = self.nickname_target.take() {
                    let name = entry.confirmed_name(&old);
                    if let Some(m) = self.party.get_mut(mon) {
                        m.nickname = name.clone();
                    }
                    // The script's two epilogues: the name changed or it did
                    // not (NameRaterWasNicknameChanged).
                    let text = if name == old {
                        format!(
                            "Done! From now on, this POKéMON\nshall be known as {name}!\\pIt looks no different from before,\nand yet, this is vastly superior!\\pHow fortunate for you!"
                        )
                    } else {
                        format!(
                            "Done! From now on, this POKéMON\nshall be known as {name}!\\pIt is a better name than before!\nHow fortunate for you!"
                        )
                    };
                    self.dialogue = Some(Dialogue::new(&text));
                    self.name_entry = None;
                    return;
                }
                let final_name = entry.confirmed_name(entry.default_name());
                if entry.is_rival() {
                    self.rival_name = final_name.clone();
                } else {
                    self.player_name = final_name.clone();
                }
                self.name_entry = None;
                return;
            }
            return;
        }

        // A real script-owned message stops being modal when its printer
        // ends. Keep its window visible until closemessage/release, and let
        // actual ScriptContext locks (not window presence) gate field input.
        // Generic boxes, unfinished text and active task80 retain this path.
        if self.dialogue.as_ref().is_some_and(|d| !d.inactive_script_message()) {
            // A box owns the frame — the walk below never runs, so where the
            // ROM's bump action would count its remaining frames out the port's
            // clock would freeze. End the beat instead: the box (a board read
            // among them) is what the player is doing now.
            self.bump_frames = 0;
            // A `\l` scroll runs every frame, input or not
            // (`RENDER_STATE_SCROLL` never reads the pad, src/text.c:881-899).
            let scroll_speed = match self.text_speed { 0 => 1, 1 => 2, _ => 4 };
            if let Some(d) = self.dialogue.as_mut() {
                d.tick_scroll(scroll_speed);
            }
            // A live YES/NO row takes the directions and A/B instead of
            // page-advance. Script questions below use task80 and the original
            // no-wrap input leaf; legacy hand-written questions follow it.
            let choosing = self
                .dialogue
                .as_ref()
                .is_some_and(|d| d.awaiting_choice());
            let script_question = self.dialogue.as_ref().is_some_and(|d| d.script_question
                && (d.script_yes_no.is_some() || d.printer_done()));
            if script_question {
                let (picked, sounds) = if let Some(task) = self.dialogue.as_mut().and_then(|d| d.script_yes_no.as_mut()) {
                    let picked = task.tick_task(input);
                    (picked, task.take_select_sounds())
                } else { (None, 0) };
                if let Some(d) = self.dialogue.as_mut() {
                    if let Some(task) = d.script_yes_no.as_ref() { d.cursor = task.cursor(); }
                }
                for _ in 0..sounds { self.sfx.play(firered_data::sfx::SE_SELECT); }
                if let Some(yes) = picked { self.resolve_choice(Some(usize::from(!yes))); }
            } else if choosing {
                let mut picked: Option<Option<usize>> = None;
                let mut moved = false;
                if let Some(d) = self.dialogue.as_mut() {
                    let row = d.choice.as_ref().map(|c| c.len()).unwrap_or(2).max(1);
                    if input.is_just_pressed(GbButton::Up) || input.is_just_pressed(GbButton::Left) {
                        d.cursor = (d.cursor + row - 1) % row;
                        moved = row > 1;
                    } else if input.is_just_pressed(GbButton::Down)
                        || input.is_just_pressed(GbButton::Right)
                    {
                        d.cursor = (d.cursor + 1) % row;
                        moved = row > 1;
                    } else if input.is_just_pressed(GbButton::A) {
                        picked = Some(Some(d.cursor));
                    } else if input.is_just_pressed(GbButton::B) {
                        picked = Some(None);
                    }
                }
                if moved {
                    // `Menu_ProcessInputNoWrapAround`: SE_SELECT on a move.
                    self.sfx.play(firered_data::sfx::SE_SELECT);
                }
                if let Some(pick) = picked {
                    self.resolve_choice(pick);
                }
            } else if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
                // A running `\l` scroll owns the printer and reads no input
                // (src/text.c:881-899): presses are swallowed without a SE.
                let scrolling = self.dialogue.as_ref().is_some_and(|d| d.scroll_running);
                // `TextPrinterWaitWithDownArrow` / `TextPrinterWait`: the page
                // turn, the `\l` scroll (and the box's own close) is a
                // SE_SELECT (src/text.c:563, 581).
                let mut keep = true;
                let script_printer_inactive = self.dialogue.as_ref()
                    .is_some_and(|d| d.script_message && d.printer_done());
                if !scrolling && !script_printer_inactive {
                    self.sfx.play(firered_data::sfx::SE_SELECT);
                    if let Some(d) = self.dialogue.as_mut() {
                        keep = d.advance();
                    }
                }
                if !keep {
                    self.dialogue = None;
                    // The fan club's first-fans scene ends by moving the
                    // club's scene var to 2.
                    if self.pending_fan_club_meet {
                        self.pending_fan_club_meet = false;
                        self.vars.set(
                            "VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB",
                            2,
                        );
                    }
                    // The Cerulean rival's intro ends by starting his battle.
                    else if let Some(tid) = self.pending_cerulean_rival.take() {
                        self.start_trainer_battle(&tid);
                    }
                    // The robbed-yard grunt's intro likewise.
                    else if self.pending_cerulean_grunt {
                        self.pending_cerulean_grunt = false;
                        self.start_trainer_battle("TEAM_ROCKET_GRUNT_5");
                    }
                    // A wrong Cinnabar quiz answer hands the room's trainer
                    // the battle (decomp QuizNIncorrect → Battle<Name>).
                    else if let Some(tid) = self.pending_trainer_after_dialogue.take() {
                        self.start_trainer_battle(&tid);
                    }
                    // The MOVE MANIAC's own "Which move should be forgotten?"
                    // box closes onto the summary's forget page.
                    else if self.pending_maniac_summary {
                        self.pending_maniac_summary = false;
                        self.open_maniac_summary();
                    }
                    else if self.pending_wall_town_map {
                        self.pending_wall_town_map = false;
                        self.open_item_town_map();
                    }
                    // The MOVE DELETER's "Which move should be forgotten?"
                    // box closes onto the summary's forget page.
                    else if let Some(mon) = self.pending_deleter_move.take() {
                        self.open_deleter_summary(mon);
                    }
                    // A `msgbox` that runs `special ChoosePartyMon` next
                    // (the NAME RATER's "which POKéMON?" step and friends).
                    else if let Some(kind) = self.pending_party_pick.take() {
                        let message = match kind {
                            crate::battle::PartyPick::NameRater => {
                                "Which POKéMON's nickname should\nI critique?"
                            }
                            crate::battle::PartyPick::MoveManiac => {
                                "Which POKéMON needs tutoring?"
                            }
                            crate::battle::PartyPick::MoveDeleter => {
                                "Which POKéMON should forget a\nmove?"
                            }
                            _ => "",
                        };
                        self.open_party_pick(kind, message);
                    }
                }
            } else if let Some(d) = self.dialogue.as_mut() {
                // The box's own draw clock first: the printer does not run
                // until the box is on screen (`Task_DrawFieldMessageBox`'s two
                // frames + the copy that lands them on screen).
                if d.tick_box() && !quest_log_no_arrow_returned {
                    // decomp sTextSpeedFrameDelays: SLOW 8 / MID 4 / FAST 1
                    // frames per character (M267).
                    d.tick(text_speed_per_char(self.text_speed) as usize);
                }
            }
            // `{PLAY_BGM}` / `{PLAY_SE}` / `{PAUSE_MUSIC}` / `{RESUME_MUSIC}`
            // (src/text.c:721-756) run on the game's own sound bus, the moment
            // the printer reached them — the same frame, after the input ran.
            let codes: Vec<Control> = self
                .dialogue
                .as_mut()
                .map(|d| d.take_audio())
                .unwrap_or_default();
            for code in codes {
                match code {
                    Control::PlayBgm(id) => {
                        self.sfx.bgm(id);
                    }
                    Control::PlaySe(id) => {
                        self.sfx.play(id);
                        // How long that SE sounds (gSongTable's own frame
                        // count) — what `{WAIT_SE}` then waits out.
                        self.last_se_frames =
                            firered_data::sfx::lookup(id).map(|s| s.frames).unwrap_or(0);
                    }
                    Control::WaitSe => {
                        if let Some(d) = self.dialogue.as_mut() {
                            d.se_wait = self.last_se_frames;
                        }
                    }
                    // `m4aMPlayStop` / `m4aMPlayContinue` on the BGM player
                    // (src/text.c:751-756).
                    Control::PauseMusic => {
                        self.sfx.pause_bgm();
                    }
                    Control::ResumeMusic => {
                        self.sfx.resume_bgm();
                    }
                    _ => {}
                }
            }
            // The prize counter watches its own lines: the greeting hands over
            // to the list ("Which prize would you like?"), and the last line
            // ends the exchange (`hidecoinsbox 0, 0`).
            self.counter_stage_transitions();
            return;
        }

        // Existing Dialogue/menu handlers above retain their real buttons.
        // Only the ordinary field admission and keypad path use CB1's lock
        // sample; Task80/255 may already have unlocked during this callback.
        let field_action_idle = InputState::new();
        let input = if field_actions_were_locked || field_movement_owned_input { &field_action_idle } else { input };
        let field_input = if field_actions_were_locked || field_movement_owned_input { &field_action_idle } else { field_input };
        self.update_field_movement(field_input, input, boulder_owned_input);
    }

    #[inline(never)]
    fn begin_oak_intro_scene(&mut self) {
        self.new_game = None;
        let mut intro = IntroScene::new();
        intro.guide_frames = NEW_GAME_GUIDE_HEAD_START;
        intro.guide_entry = 16;
        intro.guide_entry_shown = 16;
        intro.guide_entry_prev = 16;
        intro.cursor_frames = NEW_GAME_CURSOR_HEAD_START;
        self.intro = Some(Box::new(intro));
    }

    #[inline(never)]
    fn begin_wild_encounter_intro(&mut self, pair: (String, u8)) {
        let (px, py) = self.actor.tile();
        #[cfg(target_os = "none")]
        {
            let cam_x = firered_data::platform::round_f32_i32(self.camera.position.x);
            let cam_y = firered_data::platform::round_f32_i32(self.camera.position.y);
            let mw = self.map.map_width() as i32;
            let mh = self.map.map_height() as i32;
            let need_north = cam_y.div_euclid(MT) - 1 < 0;
            let need_south = (cam_y + SCREEN_H).div_euclid(MT) + 1 >= mh;
            let need_west = (cam_x - SCREEN_W).div_euclid(MT) - 1 < 0;
            let need_east = (cam_x + SCREEN_W * 2).div_euclid(MT) + 1 >= mw;
            let mut keep: Vec<&str> = Vec::new();
            for c in &self.events.connections {
                let needed = match c.direction {
                    firered_data::events::ConnectDir::Up => need_north,
                    firered_data::events::ConnectDir::Down => need_south,
                    firered_data::events::ConnectDir::Left => need_west,
                    firered_data::events::ConnectDir::Right => need_east,
                };
                if needed {
                    if let Some(name) = c.map_name.as_deref() {
                        keep.push(name);
                    }
                }
            }
            self.registry.prune_except(&keep);
            if self.native_field_message.idle_and_unmapped() {
                let _ = self.native_retire_inactive_field_message_window();
            }
        }
        let kind = firered_data::battle_transition::kind_for_map(
            self.map.instance_map_type(),
            self.flash_active as u8,
            firered_data::battle_bg::is_surfable(self.map.behavior_at(px, py)),
        );
        let lead_level: u32 = self
            .party
            .iter()
            .find(|m| m.hp > 0)
            .map(|m| m.level as u32)
            .unwrap_or(0);
        let transition = if self.tutorial_battle {
            firered_data::battle_transition::Transition::Slice
        } else if self.legendary_battle {
            firered_data::battle_transition::Transition::Blur
        } else {
            firered_data::battle_transition::wild_transition(kind, pair.1, lead_level)
        };
        self.help.disable();
        self.encounter_intro = Some(Box::new(BattleIntro {
            pair,
            transition,
            frame: 0,
            slice: firered_data::battle_transition::SliceState::new(),
            wipe: (transition == firered_data::battle_transition::Transition::ClockwiseWipe)
                .then(|| Box::new(firered_data::battle_transition::ClockwiseWipeState::new())),
            bars: (transition == firered_data::battle_transition::Transition::WhiteBarsFade)
                .then(|| Box::new(firered_data::battle_transition::WhiteBarsFadeState::new())),
            grid: (transition == firered_data::battle_transition::Transition::GridSquares)
                .then(|| Box::new(firered_data::battle_transition::GridSquaresState::new())),
            wave: (transition == firered_data::battle_transition::Transition::Wave)
                .then(|| Box::new(firered_data::battle_transition::WaveState::new())),
            ripple: (transition == firered_data::battle_transition::Transition::Ripple)
                .then(|| Box::new(firered_data::battle_transition::RippleState::new())),
            blur: (transition == firered_data::battle_transition::Transition::Blur)
                .then(|| Box::new(firered_data::battle_transition::BlurState::new())),
        }));
    }

}
