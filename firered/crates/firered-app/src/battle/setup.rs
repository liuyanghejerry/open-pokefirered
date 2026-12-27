//! Setup for single battles and field menus.

use super::*;

impl Battle {
    #[allow(unused)]
    pub fn new(pokedex: &Pokedex, party: Vec<Mon>, species: &str, level: u8, seed: u32) -> Self {
        Self::new_with_ivs(pokedex, party, species, level, seed, [0; 6])
    }

    /// Trainer battle: the enemy is a full party run one at a time; RUN is
    /// never allowed and balls are unusable. Trainer mons are created with
    /// OT_ID_RANDOM_NO_SHINY (battle_main.c:1577) — they are NEVER shiny,
    /// unlike wild/roamer/gift mons whose shiny check is live.
    pub fn new_trainer(
        pokedex: &Pokedex,
        party: Vec<Mon>,
        trainer_mons: Vec<Mon>,
        trainer_name: String,
        seed: u32,
    ) -> Self {
        *Self::new_trainer_boxed(pokedex, party, trainer_mons, trainer_name, seed)
    }

    #[inline(never)]
    pub(crate) fn new_trainer_boxed(
        pokedex: &Pokedex,
        party: Vec<Mon>,
        trainer_mons: Vec<Mon>,
        trainer_name: String,
        seed: u32,
    ) -> Box<Self> {
        let mut iter = trainer_mons.into_iter();
        let first = iter.next().unwrap_or_else(|| Mon::new(pokedex, "GEODUDE", 5, &["TACKLE"]));
        let last_level = iter.clone().last().map(|m| m.level).unwrap_or(first.level);
        let mut b = Self::new_with_ivs_boxed(pokedex, party, &first.species, first.level, seed, [0; 6]);
        b.enemy = first;
        b.reset_single_form(false);
        b.enemy.shiny = false;
        b.enemy_queue = iter.collect();
        assert!(b.enemy_queue.len() < 6, "native trainer party size");
        b.enemy_queue_slots = (1..=b.enemy_queue.len() as u8).collect();
        b.is_trainer = true;
        b.trainer_name = trainer_name.clone();
        b.trainer_last_level = last_level;
        // Trainer battles open on the party tray (single battles only — the
        // ROM draws it for BATTLE_TYPE_TRAINER in BattleIntroDrawPartySummaryScreens),
        // but not before the intro's lead-in has played (INTRO_LEAD_FRAMES).
        let mut enemy_party = vec![b.enemy.clone()];
        enemy_party.extend(b.enemy_queue.iter().cloned());
        let enemy_balls = tray_balls(&enemy_party);
        b.tray_pending = Some((tray_balls(&b.party), enemy_balls));
        // The ROM's sText_Trainer1WantsToBattle: "{class} {name}\nwould like
        // to battle!" (battle_message.c:388) — our trainer_name already carries
        // "class name". Printed strings type out character by character.
        b.message = vec![trainer_name.to_string(), "would like to battle!".into()];
        b.typing = true;
        b
    }

    /// Safari Zone encounter: THROW BALL / RUN (the player's mons stay out).
    pub fn new_safari(
        pokedex: &Pokedex,
        party: Vec<Mon>,
        species: &str,
        level: u8,
        seed: u32,
        ivs: [u8; 6],
    ) -> Self {
        *Self::new_safari_boxed(pokedex, party, species, level, seed, ivs)
    }

    #[inline(never)]
    pub(crate) fn new_safari_boxed(
        pokedex: &Pokedex,
        party: Vec<Mon>,
        species: &str,
        level: u8,
        seed: u32,
        ivs: [u8; 6],
    ) -> Box<Self> {
        let mut b = Self::new_with_ivs_boxed(pokedex, party, species, level, seed, ivs);
        b.safari = true;
        let flee_rate = pokedex.species(species).map(|s| s.flee_rate).unwrap_or(0);
        // safariEscapeFactor = safariZoneFleeRate * 100 / 1275, floored at 2
        // (src/battle_main.c:2285-2287).
        let factor = (flee_rate as u32 * 100 / 1275).max(2);
        b.safari_escape_factor = factor;
        b.safari_flee_pct = (factor * 5) as u8;
        // safariCatchFactor = catchRate * 100 / 1275 (battle_main.c:2284).
        let catch_rate = pokedex.species(species).map(|s| s.catch_rate).unwrap_or(45);
        b.safari_catch_factor = catch_rate as u32 * 100 / 1275;
        b.safari_catch_base = b.safari_catch_factor;
        b.message = vec![format!("A wild {} appeared!", pokedex.species_label(species))];
        b
    }

    pub fn new_with_ivs(
        pokedex: &Pokedex,
        party: Vec<Mon>,
        species: &str,
        level: u8,
        seed: u32,
        ivs: [u8; 6],
    ) -> Self {
        *Self::new_with_ivs_boxed(pokedex, party, species, level, seed, ivs)
    }

    #[inline(never)]
    pub(crate) fn new_with_ivs_boxed(
        pokedex: &Pokedex,
        party: Vec<Mon>,
        species: &str,
        level: u8,
        seed: u32,
        ivs: [u8; 6],
    ) -> Box<Self> {
        let enemy = Mon::new_with_ivs(pokedex, species, level, &["TACKLE"], ivs);
        // The shiny check stays false here: wild callers install the real
        // rolled personality + the trainer id and evaluate GET_SHINY_VALUE
        // (start_wild_battle); trainer mons are never shiny.
        let player = party.get(0).cloned().unwrap_or_else(|| Mon::new(pokedex, "CHARMANDER", 5, &["SCRATCH"]));
        let player_status = primary_status(player.status);
        let mut b = Box::new(Self {
            studio_habitats:pokedex.habitat_snapshot(),
            studio_cry_sources:pokedex.cry_sources(),
            studio_cries:pokedex.preview_cries(),
            studio_icons:pokedex.preview_icons(),
            studio_items:pokedex.preview_items(),
            studio_item_effects:pokedex.preview_item_effects(),
            growth:pokedex.growth(),
            party: party.into_iter().collect::<Vec<_>>(),
            enemy_queue: Vec::new(),
            enemy_slot: 0,
            enemy_queue_slots: Vec::new(),
            enemy_retired: Vec::new(),
            sketched: None,
            forced_move_power: None,
            is_trainer: false,
            grants_exp: true,
            trick_allowed: true,
            trainer_name: String::new(),
            trainer_name_only: String::new(),
            trainer_win_text: None,
            trainer_id: None,
            trainer_last_level: 0,
            trainer_money_mult: 0,
            trainer_defeat_text: None,
            player_name: String::new(),
            player_female: false,
            victory_shown: false,
            victory_music_started: false,
            loss_shown: false,
            player_money: 0,
            prize_doubled: false,
            battle_money: Default::default(),
            struggle_uses: 0,
            badge_count: 0,
            loss_multistring: 0,
            first_battle_tutorial: false,
            battle_style_set: false,
            ai_flags: 0,
            badges: firered_data::BadgeBoosts::default(),
            speed_badge: false,
            obedience: firered_data::obedience::TrainerContext::default(),
            trainer_items: TrainerItems::default(),
            ghost_battle: false,
            ghost_concealed: false,
            marowak_event: false,
            safari: false,
            roamer: false,
            safari_flee_pct: 20,
            safari_escape_factor: 2,
            safari_no_balls: false,
            safari_steps_left: 0,
            safari_rock: 0,
            safari_bait: 0,
            safari_catch_factor: 0,
            safari_catch_base: 0,
            ball_anim: None,
            pending_ball: None,
            pending_ball_enemy_action: None,
            preselected_turn: None,
            turn_handoff: 0,
            trainer_ball: None,
            capture_prefix: None,
            native_capture_results: firered_data::capture_native::Results::default(),
            capture_storage_full: false,
            capture_capacity_refusal: false,
            safari_selection: None,
            pending_ball_safari_generation: None,
            hp_anim: None,
            hp_native:None,
            hp_show: [None, None],
            strike_hp_target: [None, None],
            hp_hold_recoil: [false, false],
            legacy_strike_hp_target: None,
            hp_timeline_active: false,
            enemy_display: None,
            strike_show_side: None,
            pending_hit: None,
            strike: None,
            strike_result: None,
            pending_magnitude: None,
            pending_anim: None,
            oak_page: None,
            oak_pages_shown: 0,
            strike_bar_enemy: None,
            last_attack_is_player: true,
            exp_bar: None,
            level_flash: None,
            level_box: None,
            pp_choice: None,
            move_selection_page: None,
            sfx_log: Vec::new(),
            pending_sfx: Vec::new(),
            flute_script: None,
            party_tray: None,
            tray_pending: None,
            intro_frame: 0,
            wild_intro_cry: false,
            low_hp_song: false,
            box_entry: None,
            foe_box_entry: None,
            bounce_t: None,
            sendout_t: None,
            foe_sendout_t: None,
            foe_sendout_pending: false,
            sendout_pending: false,
            native_sendout_enabled: false,
            native_sendout_flags: 0,
            native_sendout: None,
            frame: 0,
            hit_anim: None,
            dash_anim: None,
            move_anim: None,
            studio_animations:Default::default(),
            studio_moves:Default::default(),
            anim_on: true,
            last_eff: 10,
            next_attack_result_sound: None,
            bag: firered_data::Bag::starter(),
            bag_state: Box::new(BattleBag::new()),
            old_man: false,
            old_man_clock: 0,
            old_man_throw_pending: false,
            old_man_caught: false,
            old_man_caught_ball: None,
            old_man_saved_bag: None,
            pokedude: None,
            pokedude_caught_ball: None,
            item_party: None,
            item_party_input: crate::mailbox_party_input::Cursor::new(),
            item_move: None,
            item_party_hp: None,
            item_party_line: None,
            item_party_used: false,
            switch_cursor: 0,
            single_party: None,
            single_replacement: Default::default(),
            switch_last_slot: 0,
            switch_msg: None,
            switch_t: 0,
            caught: None,
            caught_to_pc: false,
            caught_delivery_requested: false,
            caught_delivered: false,
            caught_skip_pc_message: false,
            caught_naming_enter_fade: None,
            caught_naming_ready: false,
            caught_naming_return: Default::default(),
            caught_ending: Default::default(),
            caught_in_safari: false,
            capture_stat_requested: false,
            caught_new_dex: false,
            national_dex_enabled: false,
            transfer_line: None,
            nicknaming: false,
            dex_info: None,
            dex_registration_request: None,
            caught_backdrop: false,
            steel_type_id: pokedex.type_id("TYPE_STEEL").unwrap_or(255),
            flying_type_id: pokedex.type_id("TYPE_FLYING").unwrap_or(255),
            weather_forms: Box::new(weather::Runtime::new(&player, &enemy)),
            transform: Box::new(transform::Runtime::default()),
            player,
            enemy,
            player_stages: StatStages::default(),
            enemy_stages: StatStages::default(),
            player_status,
            player_confusion: 0,
            enemy_confusion: 0,
            enemy_status: StatusCondition::None,
            player_focus: false,
            enemy_focus: false,
            player_truant: false,
            enemy_truant: false,
            enemy_truant_late_entry: false,
            player_seeded: false,
            enemy_seeded: false,
            player_protect: false,
            enemy_protect: false,
            player_protect_uses: 0,
            enemy_protect_uses: 0,
            player_endure: false,
            enemy_endure: false,
            player_flinched: false,
            enemy_flinched: false,
            move_end_faints: [false; 2],
            move_end_turn_stopped: false,
            player_first_turn: 2,
            enemy_first_turn: 2,
            enemy_action_spent: false,
            last_player_first: true,
            turn_player_move: None,
            turn_enemy_move: None,
            random_turn_number: 0,
            player_quick_claw: false,
            enemy_quick_claw: false,
            player_recharging: false,
            enemy_recharging: false,
            player_recharge_move: None,
            enemy_recharge_move: None,
            native_chosen_move_positions: [Some(0);2],
            enemy_selected_move_slot: None,
            player_trapped: 0,
            enemy_trapped: 0,
            player_wrap_move: None,
            enemy_wrap_move: None,
            player_love: 0,
            enemy_love: 0,
            rollout_count: 0,
            enemy_rollout_count: 0,
            player_defense_curl: false,
            enemy_defense_curl: false,
            player_minimized: false,
            enemy_minimized: false,
            current_move_obeyed: true,
            player_locked: false,
            enemy_locked: false,
            player_lock_enemy: 0,
            enemy_lock_player: 0,
            player_mist: 0,
            enemy_mist: 0,
            player_safeguard: 0,
            enemy_safeguard: 0,
            player_taunted: 0,
            enemy_taunted: 0,
            player_yawn: 0,
            enemy_yawn: 0,
            player_stockpile: 0,
            enemy_stockpile: 0,
            player_grudge: false,
            enemy_grudge: false,
            player_destiny: false,
            enemy_destiny: false,
            player_last_consumed: None,
            enemy_last_consumed: None,
            player_toxic_turns: 0,
            enemy_toxic_turns: 0,
            player_nightmare: false,
            enemy_nightmare: false,
            player_reflect: 0,
            enemy_reflect: 0,
            player_light_screen: 0,
            enemy_light_screen: 0,
            player_disabled: None,
            enemy_disabled: None,
            player_encore: None,
            enemy_encore: None,
            player_encore_pos: 0,
            enemy_encore_pos: 0,
            player_encore_timer_start: 0,
            enemy_encore_timer_start: 0,
            player_tormented: false,
            enemy_tormented: false,
            player_last_move: None,
            enemy_last_move: None,
            player_last_printed_move: None,
            enemy_last_printed_move: None,
            player_choiced: None,
            enemy_choiced: None,
            player_used_moves: Vec::new(),
            player_cursed: false,
            enemy_cursed: false,
            player_wish: 0,
            enemy_wish: 0,
            wish_names:[None,None],
            player_charged: 0,
            enemy_charged: 0,
            battle_turn: 1,
            caught_species: Vec::new(),
            weaken_to: None,
            player_ingrain: false,
            enemy_ingrain: false,
            player_perish: 0,
            enemy_perish: 0,
            player_uproar: 0,
            enemy_uproar: 0,
            follow_me: [false; 2],
            player_rage: false,
            enemy_rage: false,
            player_spikes: 0,
            enemy_spikes: 0,
            player_magic_coat: false,
            enemy_magic_coat: false,
            player_snatch: false,
            enemy_snatch: false,
            player_chargeup: None,
            enemy_chargeup: None,
            pending_switch: None,
            enemy_pending_switch: None,
            player_imprison: false,
            enemy_imprison: false,
            player_transformed: false,
            player_fainted_transform: false,
            enemy_transformed: false,
            player_picture_personality: None,
            enemy_picture_personality: None,
            enemy_transform_original: None,
            terrain: firered_data::battle::TERRAIN_GRASS,
            trainer_pic: None,
            win_slide: None,
            enemy_shiny: None,
            player_shiny: None,
            player_last_hit_type: None,
            enemy_last_hit_type: None,
            single_history: Box::new(move_end::History::default()),
            single_move_registers: Box::new(move_end::Registers::default()),
            single_items: Box::new(move_end::ItemState::default()),
            single_move_end: None,
            native_current_move: None,
            native_move_marker: 0,
            single_action_owner: action_finished::Owner::default(),
            turn_actions: Default::default(),
            single_pending_faints: [false; 2],
            single_exp_due: false,
            single_required_switch: false,
            single_replacement_entry: false,
            single_pursuit_subscript: false,
            single_try_finish_returned: false,
            single_pending_outcome: None,
            single_absent: [false; 2],
            single_selected_absent: [false; 2],
            player_mud_sport: 0,
            enemy_mud_sport: 0,
            player_water_sport: 0,
            enemy_water_sport: 0,
            fury_count: [0; 2],
            player_foresight: false,
            enemy_foresight: false,
            future_shot: None,
            future_shot_other: None,
            player_took_phys: 0,
            enemy_took_phys: 0,
            player_took_special: 0,
            enemy_took_special: 0,
            bide_phase: 0,
            bide_stored: 0,
            bide_lock: None,
            enemy_bide_phase: 0,
            enemy_bide_stored: 0,
            enemy_bide_lock: None,
            player_sub: 0,
            enemy_sub: 0,
            origin: Vec::new(),
            faint_friendship_settled: [false; 6],
            sent_in: Vec::new(),
            fainted_enemies: Vec::new(),
            exp_learns: Vec::new(),
            move_learn: None,
            exp_evolutions: Vec::new(),
            weather: 0,
            weather_turns: 0,
            weather_permanent: false,
            map_weather_line: None,
            player_flash_fire: false,
            enemy_flash_fire: false,
            forced_move: None,
            enemy_forced_move: None,
            player_rampage: 0,
            enemy_rampage: 0,
            player_couldnt_move: false,
            enemy_couldnt_move: false,
            invuln_lock: None,
            invuln_phase: 2,
            phase: BattlePhase::Intro,
            cursor: 0,
            move_cursor: 0,
            native_last_used_ability: 0,
            message: vec![format!("Wild {} appeared!", pokedex.species_label(species))],
            typing: false,
            // MID until the game's option says otherwise (`set_text_speed`).
            text_speed: 1,
            intro_ability_lines: Vec::new(),
            abilities_pending: false,
            typed_frames: 0,
            pp_restored_note: None,
            step_beat: B_WAIT_TIME_LONG,
            learn_page: None,
            learn_se_left: 0,
            native_text:None,native_text_pool:None,native_text_epoch_seed:0,native_message_wait:None,native_text_audio:Vec::new(),native_se_playing:false,
            nickname_prompt_ready:false,native_nickname_command:crate::battle_text::NicknameCommand::WaitState,native_text_link:false,native_text_quest_log_playback:false,
            pending_exp_grant: None,
            exp_sound_pending: false,
            planned_exp_records: Vec::new(),
            live_strike_execution: false,
            pending_single_damage:None,
            pending_single_post:None,
            pending_defrost_icon:None,
            single_faint:None,
            single_destiny_bond:None,
            single_residual:None,
            single_future_attack:None,
            wrap_residual_caption:None,
            single_shed_skin:None,
            single_endturn_heal:None,
            single_endturn_weather:None,
            single_move_heal:None,
            single_present:None,
            single_multi_hit:None,
            present_trace:None,
            next_attack_printed:false,
            next_animation_damage:None,
            last_calculated_power: 0,
            move_heal_main_tail:None,
            present_main_tail:None,
            live_endturn_execution:false,
            faint_hidden:[false;2],
            substitute_picture:[None;2],
            single_move_controller:None,
            single_substitute_cost:None,
            substitute_move_body:[false;2],
            defer_action_execution: false,
            live_switch_cancelled: false,
            script: Vec::new(),
            script_pos: 0,
            run_tries: 0,
            outcome: None,
            rng: EncounterRng::new(seed),
        });
        // Slot bookkeeping for the exp economy: origin tracks which game
        // party slot each battle slot came from (switches permute the
        // battle copy), sent_in marks the mons that entered battle
        // (Cmd_getexp splits exp over them). The lead is out first.
        b.origin = (0..b.party.len()).collect();
        for (i, m) in b.party.iter().enumerate().take(6) {
            if m.hp == 0 {
                b.faint_friendship_settled[i] = true;
            }
        }
        b.sent_in = vec![false; b.party.len()];
        if !b.sent_in.is_empty() {
            b.sent_in[0] = true;
        }
        b
    }

    pub(super) fn apply_player_faint_friendship(&mut self, opposing_level: u8) {
        let orig = self.origin.first().copied().unwrap_or(0);
        if orig < 6 && self.faint_friendship_settled[orig] {
            return;
        }
        let loss = firered_data::growth::battle_faint_friendship_loss(
            self.player.friendship,
            self.player.level,
            opposing_level,
        );
        self.player.friendship = self.player.friendship.saturating_sub(loss);
        if let Some(m) = self.party.first_mut() {
            m.friendship = self.player.friendship;
        }
        if orig < 6 {
            self.faint_friendship_settled[orig] = true;
        }
    }
}
