use super::*;

impl FireRedGame {
    pub(super) fn new_start_menu(&self) -> crate::battle::StartMenu {
        let mut menu = crate::battle::StartMenu::new(self.text_speed, self.battle_anim);
        menu.set_button_mode(self.button_mode);
        menu.frame_type = self.frame_type;
        menu.battle_style_set = self.battle_style_set;
        menu.sound_stereo = self.sfx.sound_stereo();
        // Every field return rebuilds START from the current save flags,
        // including the native Bag callback, not only a fresh START press.
        menu.safari_menu = self.safari_active;
        menu.has_pokedex = self.has_flag("FLAG_SYS_POKEDEX_GET");
        menu.has_pokemon = self.has_flag("FLAG_SYS_POKEMON_GET");
        if self.safari_active {
            menu.safari_stats = Some((self.safari_steps, self.bag.count("SAFARI_BALL")));
        }
        menu
    }

    pub fn new(map_name: &str) -> Result<Self, String> { Self::new_internal(map_name,true) }

    #[inline(never)]
    pub fn new_boxed(map_name: &str) -> Result<Box<Self>, String> {
        Self::new_with_slot_boxed(map_name, true, crate::storage::SaveSlot::Platform)
    }

    pub(super) fn new_internal(map_name: &str, run_entry_hooks:bool) -> Result<Self, String> {
        Self::new_with_slot(map_name, run_entry_hooks, crate::storage::SaveSlot::Platform)
    }

    pub(crate) fn new_with_slot(
        map_name: &str,
        run_entry_hooks: bool,
        save_slot: crate::storage::SaveSlot,
    ) -> Result<Self, String> {
        Self::new_with_slot_boxed(map_name, run_entry_hooks, save_slot).map(|b| *b)
    }

    #[inline(never)]
    #[allow(clippy::type_complexity)]
    fn prepare_initial_map_spawn(
        map_name: &str,
    ) -> Result<
        (
            MapRegistry,
            GameMap,
            MapEvents,
            (i32, i32),
            firered_data::flags::FlagSet,
            Box<firered_data::object_templates::ObjectTemplates>,
            Vec<(String, SpriteSheet)>,
            Vec<Npc>,
        ),
        String,
    > {
        let registry = MapRegistry::load_all();
        let mut map = registry
            .find(map_name)
            .ok_or_else(|| format!("not in asset table"))?
            .clone();
        // OnLoad tile edits at fresh-game state (no story flags yet):
        // Silph doors locked, poster stairwell hidden, VR barriers closed.
        apply_map_onload(
            &mut map,
            0,
            &[],
            &firered_data::flags::FlagSet::new(),
            &firered_data::vars::VarStore::new(),
        );
        let events = MapEvents::parse(map.events_json()).map_err(|e| e.to_string())?;

        // Spawn on a walkable tile near the map centre (each map has its own
        // size; scan outward from the middle for the first non-blocked tile).
        let (mw, mh) = (map.map_width() as i32, map.map_height() as i32);
        let (cx, cy) = (mw / 2, mh / 2);
        let mut spawn = (cx, cy);
        'outer: for r in 0..mw.max(mh) {
            for y in (cy - r).max(0)..=(cy + r).min(mh - 1) {
                for x in (cx - r).max(0)..=(cx + r).min(mw - 1) {
                    if !map.is_blocked(x, y) {
                        spawn = (x, y);
                        break 'outer;
                    }
                }
            }
        }

        let mut flags = firered_data::flags::FlagSet::new();
        // NewGameInitData (new_game.c147) marks all renewable spots spent.
        firered_data::hidden_items::set_all(|flag, _| flags.set_num(flag));
        for flag in firered_data::flags::Flags::shared().new_game_set() {
            flags.set(flag);
        }
        for flag in Self::revealed_on_entry(map_name) {
            flags.clear(flag);
        }
        if map_name == "ThreeIsland" && flags.get("FLAG_HIDE_THREE_ISLAND_BIKERS") != Some(true)
        {
            flags.clear("FLAG_HIDE_THREE_ISLAND_LONE_BIKER");
        }
        let mut object_templates = Box::new(firered_data::object_templates::ObjectTemplates::default());
        object_templates.load_header(map_name);
        let empty_vars = firered_data::vars::VarStore::new();
        let state = SpawnState {
            defeated: &[],
            picked: &[],
            flags: &flags,
            story_flags: &[],
            vars: &empty_vars,
            national_dex_magic: 0,
            boulders: &[],
            hof_clears: 0,
            entry: spawn,
            from_connection: false,
            map_size: (mw, mh),
            outdoor: Self::map_type_is_outdoor(map.instance_map_type()),
            template_writes: &[],
            native_templates: Some((map_name, &object_templates)),
            registry: Some(&registry),
        };
        let (sprites, npcs, parked) = Self::spawn_npcs(map_name, &events, &state, None);
        for flag in parked {
            flags.set(&flag);
        }
        Ok((registry, map, events, spawn, flags, object_templates, sprites, npcs))
    }

    #[inline(never)]
    pub(crate) fn new_with_slot_boxed(
        map_name: &str,
        run_entry_hooks: bool,
        save_slot: crate::storage::SaveSlot,
    ) -> Result<Box<Self>, String> {
        let (registry, map, events, spawn, flags, object_templates, sprites, npcs) =
            Self::prepare_initial_map_spawn(map_name)?;
        let player = SpriteSheet::player();
        let mut actor = OverworldActor::new(spawn.0, spawn.1, MT);
        // FireRed cadence: 16 frames walking, 8 running per 16px tile.
        actor.set_movement_speeds(1.0, 2.0);

        let mut camera = Camera::new(GBA_SCREEN_WIDTH as f32, GBA_SCREEN_HEIGHT as f32);
        camera.smooth_factor = 0.0; // locked to the player, like the GBA camera

        let initial_weather = map.instance_weather();
        let pokedex = Pokedex::load();
        let icons = firered_data::IconDb::load(&pokedex);
        let mut game = Box::new(Self {
            link: Default::default(),
            pending_learns: Vec::new(),
            battle_learn_hm_retry: false,
            battle_move_learning: false,
            native_battle_reshow:None,
            native_battle_learn: None,
            registry,
            map, location_warp_id: -1,
            events,
            player,
            female_player: SpriteSheet::player_for_gender(true),
            camera,
            actor,
            player_facing_locked: false,
            player_inanimate: false,
            player_elevation: Some(firered_data::field_objects::FieldElevationSnapshot::from_template(0, spawn)),
            npcs,
            sprites,
            dialogue: None,
            encounters: EncounterTables::load(),
            pokedex,
            icons,
            // random.c's gRngValue starts at zero. Explicit test/harness seeds
            // and restored snapshots may replace it; boot must not mix a seed.
            rng: EncounterRng::from_native_state(0),
            startup_timer: Default::default(),
            wild_encounter: Default::default(),
            encounter_flute_message: None,
            itemfinder: None,
            poke_flute: None,
            different_save_file: false,
            // Legacy direct-field fixture identity. Normal NEW GAME replaces
            // it with the shared-stream/timer identity at NewGameInitData.
            trainer_id: {
                let mut t = firered_data::EncounterRng::new(0x3D4C_1F2E);
                t.next(256) as u32
                    | (t.next(256) as u32) << 8
                    | (t.next(256) as u32) << 16
                    | (t.next(256) as u32) << 24
            },
            last_behavior: 0,
            #[cfg(target_os = "none")]
            party: Vec::new(),
            #[cfg(not(target_os = "none"))]
            party: Vec::with_capacity(6), // empty until Oak's starter (decomp ZeroPlayerPartyMons)
            #[cfg(target_os = "none")]
            saved_player_party: Vec::new(),
            #[cfg(not(target_os = "none"))]
            saved_player_party: Vec::with_capacity(6),
            selected_party_order: Default::default(),
            bag: firered_data::Bag::default(), // ClearBag — no items at NEW GAME
            #[cfg(target_os = "none")]
            defeated_trainers: Vec::new(),
            #[cfg(not(target_os = "none"))]
            defeated_trainers: Vec::with_capacity(16),
            #[cfg(target_os = "none")]
            picked_items: Vec::new(),
            #[cfg(not(target_os = "none"))]
            picked_items: Vec::with_capacity(16),
            berry_powder: 0,
            berry_speeds: [0; 4],
            berry_picking_best: 0,
            pokemon_jump_best: 0,
            game_corner_scores: Default::default(),
            game_corner_window: Default::default(),
            berry_rankings: false,
            powder_window: false,
money: 3000,
            safari_active: false,
            safari_steps: 0,
            wing_flaps: Vec::new(),
            coins: 0, // NewGameInitData's ClearSav1 clears the coin counter.
            blocked_gates: Vec::new(),
            daycare: None,
            daycare_four_island: None,
            daycare2: None,
            daycare_egg: None,
            daycare_breeding: Default::default(),
            last_heal_id: None,
            last_heal: Some(("PalletTown_PlayersHouse_1F".into(), 4, 6)),
            last_heal_warp: Default::default(),
            continue_game_warp: None,
            continue_game_warp_status: false,
            total_steps: 0,
            play_frames: 0,
            hall_of_fame: Vec::new(),
            trainer_card_photo: None,
            hall_of_fame_records: Vec::new(),
            dex_seen: Vec::new(),
            dex_caught: Vec::new(),
            dex_personalities: firered_data::save::DexPersonalities::default(),
            national_dex_magic: 0,
            story_flags: Vec::new(),
            script_strings: Default::default(),
            game_stats: firered_data::game_stats::GameStats::new(),
            field_effect_args: Default::default(),
            frame_button_pressed: false,
            frame_buttons: Vec::new(),
            multichoice: None,
            studio_interface: None,
            field_pictures: Default::default(),
            daycare_level_menu: Default::default(),
            pending_defeat_text: None,
            trainer_common: None,
            pending_victory_text: None,
            money_box: None,
            coins_box: None,
            battle_outcome: 0,
            battle_loss_keeps_script: false,
            script_overlay: None,
            trade_mon: None,
            tower_board: false,
            string_var4: String::new(),
            braille_window: None,
            dynamic_warp_dest: None, dynamic_warp_dest_id: None,
            field_shake: Default::default(),
            elevator_floor_window: None,
            saved_bgm: None,
            studio_map_music: Default::default(),
            studio_npc_assets: None,
            deoxys_shatter: None,
            studio_card_layout: None,
            studio_card_assets: None,
            studio_map_events: Default::default(),
            saved_weather: Some(initial_weather),
            field_weather: initial_weather,
            weather_gamma: crate::field_weather::GammaClock::settled(initial_weather),
            object_template_writes: Vec::new(),
            object_templates,
            early_rival_battle: None,
            rematch_battle_callback: false,
            #[cfg(test)]
            stub_stmt: None,
            native_fame_checker: None,
            fame_checker_bank: Default::default(),
            fame_pick_state: [("OAK".to_owned(), 2)].into_iter().collect(),
            pending_tutor_learn: false,
            flags,
            vars: {
                let mut vars = firered_data::vars::VarStore::new();
                vars.set("VAR_TEXT_COLOR", 255);
                vars
            },
            repel_steps: 0,
            running_shoes: false,
            start_menu_opened: false,
            flash_active: false,
            flash_screen: crate::field_flash::FlashScreen::default(),
            flash_menu: None,
            fly_flow: None,
            flash_banner: None,
            flash_player_pose: false,
            surfing: false,
            surf_effect: None,
            player_riding: false,
            surf_blob: None,
            stop_surf: None,
            waterfall: None,
            text_speed: 1,
            frame_type: 0,
            button_mode: 0,
            help: Box::new(crate::help_system::HelpSystem::default()),
            help_owner_key: None,
            pending_help_effects: Vec::new(),
            help_outer_sound_frame_started: false,
            help_startup_save: None,
            help_save_globals_loaded: false,
            speaker_color: firered_data::SpeakerColor::Neutral,
            text_color: None,
            msg_signpost: false,
            msgbox_cancelable: false,
            walkaway_inhibit: 0,
            msgbox_walkaway_disabled: false,
            last_se_frames: 0,
            battle_anim: true,
            battle_style_set: false,
            current_push: None,
            slope_roll: false,
            bike_state: BikeState::Normal,
            spin_push: false,
            dynamic_warp_origin: None, dynamic_warp_origin_id: None,
            boulder_moves: Vec::new(),
            dex_entry_open: false,
            pending_catch_box: None,
            boulder_push: None,
            dust: Vec::new(),
            grass_rustles: Vec::new(),
            field_shadows: Vec::new(),
            ground_sprites: Default::default(),
            object_has_shadow: [false; 16],
            object_movement_coords: [None; 16],
            field_shadow_callbacks: [false; 64],
            field_dust_callbacks: [false; 64],
            field_grass_callbacks: [false; 64],
            field_callback_cursor: None,
            player_in_place: None,
            show_mon: None,
            sweet_scent: None,
            quest_log: Default::default(),
            quest_log_recording: None,
            quest_log_event_policy: Default::default(),
            quest_log_arrival_pending: false,
            quest_log_playback: None,
            quest_log_field: Default::default(),
            teachy_tv: None,
            // Placeholder pair: the gym rolls its own on entry
            // (SetVermilionTrashCans never runs outside the gym).
            vermilion_switches: (1, 2),
            pending_choice: None,
            pending_delete: None,
            pending_trainer_after_dialogue: None,
            script_list_menu: Default::default(),
            multichoice_special_wait: Default::default(),
            elevator_list_position: (0, 0),
            pending_party_pick: None,
            pending_deleter_move: None,
            maniac_pick: None,
            maniac_list: Vec::new(),
            pending_maniac: None,
            pending_maniac_summary: false,
            pending_wall_town_map: false,
            maniac_learned: None,
            pending_snorlax_aftermath: false,
            tileset_anims: firered_data::tileset_anims::Anims::load(),
            tileset_anim_counters: std::collections::HashMap::new(),
            return_field_tileset_copies: Vec::new(),
            save_slot,
            pc_boxes: {
                // InitPokemonStorage: 14 empty boxes, default names
                // "BOX1".."BOX14", wallpaper cycling boxId % 4.
                (0..firered_data::save::TOTAL_PC_BOXES)
                    .map(firered_data::save::PcBox::new_default)
                    .collect()
            },
            pc_box_cursor: 0,
            pc_deposit_box: 0,
            bag_menu_memory: crate::storage_item_bag::BagMemory::default(),
            // `NewGameInitPCItems` (src/player_pc.c:129-137): a new game's own
            // PC carries one POTION — the item the withdraw screen lists.
            pc_items: {
                let mut pc = firered_data::Bag::pc();
                pc.add("POTION", 1);
                pc
            },
            evolution_scene: None,
            pending_evolutions:Vec::new(),
            battle_evolution_return:None,
            egg_hatch: None,
            pc_menu: None,
            field_pc: Default::default(),
            native_mailbox: None,
            native_mail_manager: crate::mailbox::controller::Manager([0; 16]),
            native_party_mail_take: None,
            native_party_item_give: None,
            native_party_bag_parent: None,
            native_field_tutor: None,
            native_party_choose: None,
            native_move_relearner: None,
            native_move_deleter: None,
            field_naming: None,
            caught_naming: None,
            #[cfg(test)]
            field_tutor_task_trace: Vec::new(),
            native_party_bag_memory: crate::party_bag_parent::Context::default(),
            native_party_give_origin: None,
            poke_heal: None,
            ss_anne: Default::default(),
            ss_anne_sprites: Vec::new(),
            prize_menu: None,
            coin_counter: None,
            vending: None,
            movements: Vec::new(),
            last_movement_local_id: 0,
            object_slots: [None; 16],
            field_sprite_slots: [None; 64],
            object_sprite_ids: [None; 16],
            object_subsprite_tables: [0;16],
            object_subsprite_modes: [0;16],
            fixed_sprite_priorities: [None;16],
            object_priority_ground_pending: [false;16],
            camera_helper_sprite: None,
            camera_followed_sprite: None,
            teachy_camera: Default::default(),
            warp_arrow_sprite: None,
            object_slot_generation: [0; 16],
            object_held: [None; 16],
            native_script: Default::default(),
            native_field_message:Default::default(),
            legacy_field_text:Default::default(),
            native_movement_programs: Default::default(),
            native_held_actions: Box::new(std::array::from_fn(|_|None)),
            native_inactive_object_frozen: [false;16],
            object_copyable_movements: [0; 16],
            quest_log_object_components: Box::new([Some(Default::default());16]),
            object_animation_pause_backups: [Default::default();16],
            object_affine_paused: [false;16],
            object_jump_landing_disabled: [false;16],
            object_offscreen: [false;16],
            object_invisible: [false;16],
            object_sprite_invisible: [false;16],
            object_invisible_type_started: [false;16],
            object_ground: [Default::default();16],
            object_coordinates: [Default::default();16],
            object_animation_control: [Default::default();16],
            object_animation_callback_started: [false;16],
            player_forced_movement_active: false,
            object_ground_spawn_pending: [false;16],
            object_ground_jump_finished: [false;16],
            object_sprite_offscreen: [false;16],
            object_visibility_callbacks: [false;16],
            #[cfg(test)]
            script_movement_slots: [None; 16],
            object_pool_epoch: 0,
            selected_object_slot: 0,
            script_lock: false,
            cb1_script_setup_only: false,
            script_lock_owner: None,
            immediate_script_context: false,
            transition_player_coords: None,
            tileset_anim_gen: 0,
            script_lock_all: false,
            cutscene: None,
            player_script_dir: None,
            player_script_run: false,
            ledge_hop: None,
            scene_door: None,
            camera_locked: false,
            camera_object: None,
            camera_object_map: None,
            camera_object_home: (0, 0),
            camera_object_facing: Direction::Down,
            camera_events: Vec::new(),
            camera_event: None,
            teleporter_anim: None,
            cutscene_delay: 0,
            keep_music_on_map_load: false,
            ledges_hopped: 0,
            script_run: None,
            studio_scene_draft: None,
            studio_scene_error: None,
            script_trace: None,
            script_trace_watch: Vec::new(),
            script_trace_sequence: 0,
            script_trace_branch: None,
            script_debug_paused: false,
            script_debug_step: false,
            script_debug_advance: None,
            script_debug_skip_breakpoint: false,
            script_breakpoints: Vec::new(),
            player_jump_z: 0,
            npc_emote: None,
            vs_seeker_emotes: Vec::new(),
            emote_object: None,
            thirsty_girl: None,
            pending_fan_club_meet: false,
            slots: None,
            slot_machine_callback_started: false,
            slot_machine_callbacks: 0,
            slot_machine_return: None,
            pouch: None,
            mail_view: None,
            native_mail_view: None,
            easy_chat: None,
            pending_mail_give: None,
            profile_chat: None,
            profile_count: 4,
            credits: None,
            authored_credits: None,
            hall_of_fame_screen: None,
            hall_of_fame_pc: None,
            hall_of_fame_pc_pending: false,
            hall_of_fame_pc_resume_choice: None,
            hall_of_fame_pc_return: None,
            pokedex_screen: None,
            pokedex_entry: None,
            pokedex_entry_visible: (0, 0),
            pokedex_return: None,
            trainer_card: None,
            trainer_card_entry: None,
            trainer_card_return: None,
            restored_field_coeffs: None,
            soft_reset_requested: false,
            #[cfg(test)]
            hof_test_saves: Vec::new(),
            #[cfg(test)]
            hof_test_save_outcomes: Default::default(),
            double_battle: None,
            tower: None,
            tower_timer_running: false,
            tower_records: Vec::new(),
            tower_prize_modes: Vec::new(),
            link_battle_records: Default::default(),
            union_room_registered_texts: Box::new(
                firered_data::save::default_union_room_registered_texts(),
            ),
            diploma: None,
            elevator_menu: None,
            save_dialog: None,
            player_name: String::new(),
            easy_chat_profile: Vec::new(),
            easy_chat_profile_native_hints: Some([Some(0xffff);4]),
            script_gaps: Vec::new(),
            player_female: false,
            rival_name: String::new(),
            got_bike: false,
            bike_riding: false,
            name_entry: None,
            nickname_target: None,
            notice: None,
            warp_anim: None,
            fall_arrival: None,
            fall_camera_pan: 0,
            teleport_task: None,
            rope_task: None,
            rope_item_pending: false,
            rope_sprite_state: None,
            player_sprite_y_offset: 0,
            teleport_sprite_priority: None,
            teleport_weather_palette_state: 0,
            warp_destination: firered_data::heal_locations::LastHealWarp([0;8]),
            ice_step: None,
            player_script_hidden: false,
            walk_parity: false,
            player_animation: Default::default(), player_animation_graphics: 0,
            player_animation_advanced: false,
            player_animation_pause_before_freeze: None, player_animation_error: None,
            bump_frames: 0,
            turn_beat: 0,
            walk_moving: false,
            fade_level: 0.0,
            fade_color: (0.0, 0.0, 0.0),
            screen_fade: None,
            fishing: None,
            vs_seeker_task: None,
            vs_seeker_reset_pending: false,
            player_vs_seeker_graphics: None,
            player_fishing_graphics: None,
            player_fishing_offset: (0, 0),
            pc_anim: None,
            encounter_intro: None,
            trainer_intro: None,
            trainer_party_ot_pending: false,
            new_game: None,
            sight_anim: None,
            legendary_battle: false,
            pending_marowak: false,
            pending_encounter: None,
            pending_encounter_slot: None,
            scripted_wild: None,
            field_callback_continuation: None,
            map_callback_active: false,
            pending_map_callbacks: std::collections::VecDeque::new(),
            pending_map_spawn: None,
            script_execution_depth: 0,
            map_entry_epoch: 0,
            pending_connection_arrival: None,
            map_warp_continuations: Vec::new(),
            prepared_enemy_mon: None,
            deoxys_triangle: Default::default(),
            deoxys_rock_burst: None,
            photo_flash: None,
            photo_flash_starts: 0,
            photo_flash_last: None,
            native_field_tasks: Default::default(),
            pending_roamer: false,
            roamer_battle: false,
            roamer_via_connection: false,
            roamer: None,
            diploma_shown: false,
            vs_seeker_steps: 0,
            rematch_wins: Vec::new(),
            rematch_ready: Vec::new(),
            active_rematch_base: None,
            trainer_rematches: Default::default(),
            vs_seeker_ready_steps: 0,
            escape_warp: None,
            escape_warp_data: Default::default(),
            pending_cerulean_rival: None,
            pending_cerulean_grunt: false,
            tutorial_battle: false,
            whiteouts: 0,
            whiteout_text: None,
            whiteout_recovery_fade: None,
            whiteout_blackout: None,
            battle_exit_fade: None,
            field_fade_in: None,
            pending_cb2_whiteout: false,
            last_talked_object: None,
            battle_end_script: None,
            sight_battle_end: None,
            league_lighting: None,
            league_lighting_bank7: None,
            battle: None,
            battle_actions: Default::default(),
            menu: None,
            sfx: crate::sfx::SfxBus::new(),
            shop: None,
            chart: firered_data::TypeChart::load(),
            dex_entries: firered_data::DexEntries::load(),
            footprints: firered_data::Footprints::load(),
            items: firered_data::ItemDb::load(),
            prizes: firered_data::PrizeTables::load(),
            navigation: Default::default(),
            touch_ui: Default::default(),
            show_debug: false,
            registered_item: None,
            native_mail: Some(firered_data::native_mail::NativeMailBank::cleared()),
            mystery_gift: Some(firered_data::mystery_gift_native::MysteryGiftSave876::cleared()),
            ereader_trainer: Some(firered_data::ereader_trainer::EReaderTrainer::default()),
            ereader_trainer_tower: None,
            tower_unk9: [0; 4],
            enigma_berry: None,
            ram_script: Some(firered_data::ram_script_native::RamScript1004::cleared()),
            overlay_top: true,
            intro: None,
            new_game_arrival: None,
            debug_inputs: Vec::new(),
            debug_last_input: 0,
            debug_pressing: false,
            #[cfg(feature = "std")]
            debug_save_path: None,
            field_render_scratch: std::sync::Mutex::new(None),
        });
        game.center_camera();
        game.camera.update(0.0);
        // A fresh game boots *on* the map, the way a warp lands there: the
        // map's own OnLoad / OnResume / warp-into-map scripts run (M586) —
        // `InitMapFromSavedGame` (src/fieldmap.c:97-101) runs the OnLoad one
        // for a loaded save, and everything else follows the field callback.
        game.reset_object_slots(true);
        game.update_player_ground_elevation(spawn, Some(spawn));
        game.reset_default_flash_level();
        if run_entry_hooks {
        let initial = game.map.name().to_string();
        let initial_epoch=game.map_entry_epoch;
        game.run_map_script_now(&initial, "on_load");
        if game.map_entry_epoch==initial_epoch {game.run_map_script_now(&initial, "on_resume");}
        if game.map_entry_epoch==initial_epoch {game.run_map_warp_into_table(&initial);}
        }
        game.help.enable(false);
        game.refresh_help_context();
        game.prune_map_registry_working_set();
        // The objects' own first docks, drawn where the ROM draws them: on the
        // frame each one's movement callback first runs (after the map's entry
        // scripts, before anything has ticked).
        Ok(game)
    }

    pub(crate) fn start_startup_timer(&mut self) { self.startup_timer.start(); }

    pub(crate) fn seed_rng_and_set_trainer_id_lower(&mut self) {
        self.startup_timer.seed_rng(&mut self.rng);
        self.startup_timer.stop();
    }

    /// ResetMenuAndMonGlobals calls this after title reseeding and before
    /// LoadGameSave. NewGameInitData must not reseed the ISO stream later.
    pub(crate) fn seed_wild_encounter_rng(&mut self) {
        self.wild_encounter.seed_native(self.rng.next(65536) as u16);
    }

    /// Start the new-game cut-scene (decomp StartNewGameScene): controls
    /// guide → Pikachu intro pages → Oak speech → naming. Runs on its own
    /// screen; the world only appears afterwards (CB2_NewGame warps to the
    /// player's bedroom).
    pub fn start_intro(&mut self) {
        // New-game setup runs EventScript_ResetAllMapFlags (event_scripts.s:1013):
        // the story's initial hide flags, which `new()` already put into the
        // flag store — mirror them into the readable list too, so the debug
        // dump shows them.
        #[cfg(not(target_os = "none"))]
        for flag in firered_data::flags::Flags::shared().new_game_set() {
            if !self.story_flags.iter().any(|f| f == *flag) {
                self.story_flags.push((*flag).to_string());
            }
        }
        // The four fan-club members the Hall of Fame puts on the map start
        // set (data/event_scripts.s:1033-1036) and
        // `Script_UpdateTrainerFanClubGameClear` clears them.
        for flag in Self::FAN_CLUB_HIDE_FLAGS {
            self.set_flag(flag);
        }
        self.start_intro_with_backdrop(RGB_BLACK);
    }

    /// 与 `start_intro` 一样，只是把"上一屏留在 PAL RAM 里的 `PLTT[0]`"喂进来
    /// —— `Task_NewGameScene` 的前 9 格画的就是它。主菜单知道自己是哪一种：
    /// 无存档那条路菜单自己的 VBlank 回调没装上，PAL RAM 里还是 CRY 留下的陈旧
    /// 白（`RGB_WHITE`）；带存档那条路回调装好了，`StartNewGameScene` 写的黑
    /// 已经搬进去了（`RGB_BLACK`）。
    pub(crate) fn start_intro_with_backdrop(&mut self, backdrop: u16) {
        self.bag_menu_memory = crate::storage_item_bag::BagMemory::default();
        self.native_party_bag_memory = crate::party_bag_parent::Context::default();
        #[cfg(not(target_os = "none"))]
        for flag in firered_data::flags::Flags::shared().new_game_set() {
            if !self.story_flags.iter().any(|f| f == *flag) {
                self.story_flags.push((*flag).to_string());
            }
        }
        // The four fan-club members the Hall of Fame puts on the map start
        // set (data/event_scripts.s:1033-1036) and
        // `Script_UpdateTrainerFanClubGameClear` clears them.
        for flag in Self::FAN_CLUB_HIDE_FLAGS {
            self.set_flag(flag);
        }
        // `StartNewGameScene`（:686-692）：`CreateTask(Task_NewGameScene, 0)` +
        // `SetMainCallback2(CB2_NewGameScene)` —— 屏幕从下一帧起是那 11 格。
        let config=firered_data::new_game::settings();
        if config.enabled && config.intro=="skip" {
            self.player_name=config.identity.name.clone(); self.rival_name=config.identity.rival.clone(); self.player_female=config.identity.female;
            self.new_game=None; self.intro=None; self.finish_new_game_world(); return;
        }
        self.new_game = Some(NewGameScene::new(backdrop));
    }

    /// Apply authored defaults only at NEW GAME handoff, after player identity is known.
    pub(super) fn finish_new_game_world(&mut self) {
        self.different_save_file = true; // NewGameInitData
        // `PlayTimeCounter_Reset` + `ClearSav1` (`src/new_game.c:117-152`):
        // reset play time, inventory, party, PC boxes/items, Pokedex, flags,
        // vars, and stats even when starting NEW GAME over a loaded/used state.
        self.play_frames = 0;
        self.total_steps = 0;
        self.whiteouts = 0;
        self.money = 3000;
        self.coins = 0;
        self.berry_powder = 0;
        self.party.clear();
        self.saved_player_party.clear();
        self.selected_party_order = Default::default();
        self.link_battle_records = Default::default();
        *self.union_room_registered_texts =
            firered_data::save::default_union_room_registered_texts();
        self.bag = firered_data::Bag::default();
        self.bag_menu_memory = crate::storage_item_bag::BagMemory::default();
        self.native_party_bag_memory = crate::party_bag_parent::Context::default();
        self.pc_boxes = (0..firered_data::save::TOTAL_PC_BOXES)
            .map(firered_data::save::PcBox::new_default)
            .collect();
        self.pc_box_cursor = 0;
        self.pc_deposit_box = 0;
        self.pc_items = {
            let mut pc = firered_data::Bag::pc();
            pc.add("POTION", 1);
            pc
        };
        self.dex_seen.clear();
        self.dex_caught.clear();
        self.dex_personalities = firered_data::save::DexPersonalities::default();
        self.national_dex_magic = 0;
        self.defeated_trainers.clear();
        self.picked_items.clear();
        self.game_stats = firered_data::game_stats::GameStats::new();
        self.registered_item = None;
        self.running_shoes = false;
        self.got_bike = false;
        self.player_riding = false;
        self.bike_state = BikeState::Normal;
        self.repel_steps = 0;
        self.start_menu_opened = false;
        self.safari_active = false;
        self.safari_steps = 0;
        self.daycare = None;
        self.daycare_four_island = None;
        self.daycare2 = None;
        self.daycare_egg = None;
        self.daycare_breeding = Default::default();
        self.native_mail = Some(firered_data::native_mail::NativeMailBank::cleared());
        self.fame_checker_bank = Default::default();
        self.fame_pick_state = [("OAK".to_owned(), 2)].into_iter().collect();
        self.easy_chat_profile = Default::default();
        self.easy_chat_profile_native_hints = Default::default();
        self.hall_of_fame.clear();
        self.hall_of_fame_records.clear();
        self.boulder_moves.clear();
        self.object_template_writes.clear();
        self.flags = {
            let mut flags = firered_data::flags::FlagSet::new();
            firered_data::hidden_items::set_all(|flag, _| flags.set_num(flag));
            for flag in firered_data::flags::Flags::shared().new_game_set() {
                flags.set(flag);
            }
            for flag in Self::FAN_CLUB_HIDE_FLAGS {
                flags.set(flag);
            }
            flags
        };
        self.vars = {
            let mut vars = firered_data::vars::VarStore::new();
            vars.set("VAR_TEXT_COLOR", 255);
            vars
        };
        self.story_flags.clear();
        #[cfg(target_os = "none")]
        self.story_flags.shrink_to_fit();
        #[cfg(not(target_os = "none"))]
        {
            self.story_flags = firered_data::flags::Flags::shared()
                .new_game_set()
                .iter()
                .map(|f| (*f).to_string())
                .collect();
        }
        // ClearSav1 resets this saved flag; the EWRAM session byte
        // in HELP deliberately survives a new adventure.
        self.clear_flag("FLAG_SYS_SAW_HELP_SYSTEM_INTRO");
        self.trainer_id = firered_data::startup::init_player_trainer_id(
            &mut self.rng,
            self.startup_timer.generated_lower(),
        );
        // ResetMenuAndMonGlobals discards the previous game's history.
        self.quest_log = Default::default();
        self.quest_log_recording = None;
        self.quest_log_event_policy = Default::default();
        self.quest_log_arrival_pending = false;
        self.last_heal_id = None;
        self.last_heal = Some(("PalletTown_PlayersHouse_1F".into(), 4, 6));
        self.last_heal_warp = Default::default();
        self.vs_seeker_task = None;
        self.vs_seeker_reset_pending = false;
        self.player_vs_seeker_graphics = None;
        self.player_fishing_graphics = None;
        self.player_fishing_offset = (0, 0);
        self.pending_wall_town_map = false;
        self.vs_seeker_emotes.clear();
        self.vs_seeker_steps = 0;
        self.reset_trainer_rematches();
        self.rematch_wins.clear();
        self.dynamic_warp_origin = None;
        self.dynamic_warp_origin_id = None;
        self.dynamic_warp_dest = None;
        self.dynamic_warp_dest_id = None;
        // NewGameInitData ClearSav1 clears the full template bank
        // before the bedroom header is loaded.
        for n in &mut self.npcs {
            if matches!(n.movement, NpcMovement::RaiseHand(_)) {
                n.movement = NpcMovement::Fixed;
                n.trainer_idle = None;
                n.trainer_face_pending = None;
                n.sprite_x2 = 0;
                n.jump_z = 0;
            }
        }
        self.object_templates = Default::default();
        self.story_flags.push("oak_intro_seen".into());
        self.story_flags.push("pika_intro_seen".into());
        let config = firered_data::new_game::settings();
        if !config.enabled {
            if !self.apply_start_point("firered") {
                self.enter_map("PalletTown_PlayersHouse_2F", 6, 6);
                self.new_game_arrival = Some(NewGameArrival::new());
            }
            return;
        }
        self.money=config.money; self.coins=config.coins;
        // Only NEW GAME uses these defaults; loading/previewing keeps its own boxes.
        for (target,source) in self.pc_boxes.iter_mut().zip(&config.storage_boxes) {
            target.name=source.name.clone();target.wallpaper=source.wallpaper;
        }
        self.bag=firered_data::Bag::default(); self.pc_items=firered_data::Bag::pc();
        // Explicit cases go first so automatic TM/berry cases never inflate a configured stack.
        for key_items in [true,false] {
            for row in &config.bag {
                if (self.items.get(&row.item).and_then(|i|i.pocket.as_deref())==Some("KEY_ITEMS"))==key_items {
                    assert!(self.add_bag_item(&row.item,row.quantity),"validated startup bag capacity");
                }
            }
        }
        for row in &config.pc_items { assert!(self.pc_items.add(&row.item,row.quantity),"validated startup PC capacity"); }
        self.party.clear(); self.dex_seen.clear(); self.dex_caught.clear();
        let growth=self.pokedex.growth();
        for row in &config.party {
            let names:Vec<String>=if row.moves.is_empty() { growth.initial_moveset_at_level(&row.species,row.level).into_iter().map(String::from).collect() } else { row.moves.clone() };
            let refs:Vec<&str>=names.iter().map(String::as_str).collect();
            let mut mon=Mon::new(&self.pokedex,&row.species,row.level,&refs); self.roll_gift_personality(&mut mon); mon.ot_female=Some(self.player_female);
            mon.met_place=firered_data::region_map::section_of_map(&config.spawn.map).map(|s|s.name.to_string()).unwrap_or_default();
            if row.held_item!="NONE" { mon.held_item=Some(row.held_item.clone()); if self.items.get(&row.held_item).and_then(|i|i.item_type.as_deref())==Some("MAIL") { mon.mail=Some(Default::default()); } }
            self.dex_catch(&row.species); self.party.push(mon);
        }
        for row in &config.story.vars { self.set_var(&row.name,row.value); }
        for row in &config.story.flags { self.set_flag_value(&row.name,row.value); }
        self.last_heal=Some((config.spawn.map.clone(),config.spawn.x,config.spawn.y));
        let facing=match config.spawn.facing.as_str(){"up"=>Direction::Up,"left"=>Direction::Left,"right"=>Direction::Right,_=>Direction::Down};
        let (x,y)=self.actor.tile(); self.actor.place(x,y,facing);
        // Entry scripts run after the configured facing and may deliberately override it.
        self.enter_map(&config.spawn.map,config.spawn.x,config.spawn.y);
    }

    /// Apply an authored fresh-game entry; never called by save restoration.
    pub(crate) fn apply_start_point(&mut self, profile: &str) -> bool {
        let Some(point) = firered_data::start_points::get(profile) else { return false; };
        let Some(map) = firered_data::maps::GameMap::load(&point.map) else { return false; };
        if point.x < 0 || point.y < 0 || point.x >= map.map_width() as i32 || point.y >= map.map_height() as i32 || map.is_blocked(point.x, point.y) {
            return false;
        }
        // Prepare fresh-game inventory before map scripts inspect it.
        if let Some(stock) = &point.bag {
            let mut bag = firered_data::items::Bag::default();
            // Explicit cases first: automatic case insertion must not add to their configured quantity.
            let is_case = |row: &&firered_data::start_points::StartItem| matches!(row.item.as_str(), "TM_CASE" | "BERRY_POUCH");
            for row in stock.iter().filter(is_case).chain(stock.iter().filter(|row| !is_case(row))) {
                if !bag.add(&row.item, row.quantity) { return false; }
            }
            self.bag = bag;
        }
        if let Some(money) = point.money { self.money = money; }
        if let Some(party) = &point.party {
            let growth = self.pokedex.growth();
            let mut mons = Vec::new();
            for entry in party {
                let moves = entry.moves.clone().unwrap_or_else(|| growth.initial_moveset_at_level(&entry.species, entry.level).into_iter().map(str::to_owned).collect());
                let names: Vec<&str> = moves.iter().map(String::as_str).collect();
                let mut mon = firered_data::Mon::new(&self.pokedex, &entry.species, entry.level, &names);
                self.roll_gift_personality(&mut mon);
                mon.met_place = firered_data::region_map::section_of_map(&point.map).map(|s| s.name.to_string()).unwrap_or_default();
                mon.held_item = entry.held_item.clone();
                self.dex_catch(&entry.species);
                mons.push(mon);
            }
            self.party = mons;
        }
        self.enter_map(&point.map, point.x, point.y);
        self.actor.set_facing(match point.facing.as_str() {
            "up" => Direction::Up, "left" => Direction::Left,
            "right" => Direction::Right, _ => Direction::Down,
        });
        if let Some(id) = &point.heal_location {
            if let Some(position) = self.heal_location_spawn(id) {
                self.last_heal = Some(position);
                self.last_heal_id = Some(id.clone());
            }
        }
        true
    }

    /// Place the player on a metatile (debug/testing helper).
    pub fn teleport(&mut self, tx: i32, ty: i32) {
        let facing = self.actor.facing();
        self.actor.place(tx, ty, facing);
        self.teachy_camera.reset_ground();
        self.teachy_camera.new_helper();
        if let Some(slot)=self.object_slot_for(ObjectSlotOwner::Player) {self.object_coordinates[slot]=firered_data::object_coordinates::ObjectCoordinates::from_port((tx,ty),(tx,ty),(tx,ty));}
        self.player_inanimate = false;
        self.player_facing_locked = false;
        self.actor.set_facing_locked(false);
        self.player_elevation = Some(firered_data::field_objects::FieldElevationSnapshot::from_template(0, (tx, ty)));
        self.update_player_ground_elevation((tx, ty), Some((tx, ty)));
        // Placed by hand: the bump's beat belongs to where the player was —
        // and so does the turn beat, with the walk dispatcher's own state
        // (a teleport stands in for a warp: `PlayerAvatar_Init` starts
        // `runningState` at NOT_MOVING, src/field_player_avatar.c:1310).
        self.bump_frames = 0;
        self.turn_beat = 0;
        self.walk_moving = false;
        self.walk_parity = false; // a warp re-seats the sprite (see `enter_map`)
        self.reset_player_animation();
        self.respawn_objects_for_camera(false); // debug placement keeps existing fixture instances
        self.center_camera();
        self.camera.update(0.0);
    }

}
