// BPRE v1.0 regression unit tests for remaining single-player subsystems
// (Whiteout Egg exclusion, Trainer Tower active whiteout respawn, Double Battle
// B-cancel partner action, dynamic IsTradedMon boosted EXP, and empty-party SELECT Key Items).

#[test]
fn whiteout_money_loss_skips_level_5_eggs_in_field_single_and_double() {
    let mut g = FireRedGame::new("Route1").unwrap();
    g.money = 5000;
    g.party.clear();

    // Fainted Lv2 Rattata + Lv5 Egg: GetPlayerPartyHighestLevel (src/pokemon.c:6077-6093)
    // skips Eggs (`!MON_DATA_SANITY_IS_EGG`), so highest level is 2 (loss = 2 * 8 = 16), NOT 5 * 8 = 40.
    let mut mon = Mon::new(&g.pokedex, "RATTATA", 2, &["TACKLE"]);
    mon.hp = 0;
    let mut egg = Mon::new(&g.pokedex, "TOGEPI", 5, &["CHARM"]);
    egg.is_egg = true;
    egg.egg_steps = 10;
    g.party.push(mon);
    g.party.push(egg.clone());

    assert_eq!(g.whiteout_money_loss(), 16, "field whiteout must skip Lv5 Eggs");

    let mut sb = crate::battle::Battle::new(&g.pokedex, g.party.clone(), "PIDGEY", 3, 1);
    sb.player_money = 5000;
    sb.badge_count = 0;
    assert_eq!(sb.loss_amount(), 16, "single battle loss_amount must skip Lv5 Eggs");

    let db_party = vec![
        Mon::new(&g.pokedex, "RATTATA", 2, &["TACKLE"]),
        Mon::new(&g.pokedex, "PIDGEY", 3, &["TACKLE"]),
        egg,
    ];
    let mut db = crate::double_battle::DoubleBattle::new_trainer(
        &g.pokedex,
        &db_party,
        "TRAINER_TWINS_KIRI_JAN",
        "TWINS KIRI & JAN",
        24,
        vec![
            Mon::new(&g.pokedex, "CATERPIE", 3, &["TACKLE"]),
            Mon::new(&g.pokedex, "WEEDLE", 3, &["POISON_STING"]),
        ],
        1,
    );
    db.player_money = 5000;
    db.badge_count = 0;
    // Highest non-Egg level in double party is Lv3 -> 3 * 8 = 24 (not Lv5 Egg -> 40).
    assert_eq!(db.loss_amount(), 24, "double battle loss_amount must skip Lv5 Eggs");
}

#[test]
fn whiteout_during_active_trainer_tower_respawns_in_tower_lobby_and_clears_scene_var() {
    let mut g = FireRedGame::new("TrainerTower_1F").unwrap();
    g.party.clear();
    let mut mon = Mon::new(&g.pokedex, "PIKACHU", 25, &["THUNDERBOLT"]);
    mon.hp = 0;
    g.party.push(mon);
    g.vars.set("VAR_MAP_SCENE_TRAINER_TOWER", 1);

    g.do_whiteout();

    assert_eq!(g.map.name(), "TrainerTower_Lobby");
    assert_eq!(g.actor.tile(), (4, 11));
    assert_eq!(g.vars.get("VAR_MAP_SCENE_TRAINER_TOWER"), 0);
    assert_eq!(g.last_talked_object.as_deref(), Some("LOCALID_TOWER_NURSE"));
}

#[test]
fn double_battle_b_on_right_action_menu_cancels_left_move_but_not_used_medicine() {
    let g = FireRedGame::new("Route14").unwrap();
    let db_party = vec![
        Mon::new(&g.pokedex, "PIKACHU", 30, &["THUNDERBOLT", "QUICK_ATTACK"]),
        Mon::new(&g.pokedex, "SQUIRTLE", 30, &["SURF", "TACKLE"]),
    ];
    let mut db = crate::double_battle::DoubleBattle::new_trainer(
        &g.pokedex,
        &db_party,
        "TRAINER_TWINS_KIRI_JAN",
        "TWINS KIRI & JAN",
        24,
        vec![
            Mon::new(&g.pokedex, "PIDGEY", 20, &["TACKLE"]),
            Mon::new(&g.pokedex, "RATTATA", 20, &["TACKLE"]),
        ],
        1,
    );
    db.phase = crate::double_battle::DPhase::Choose { slot: 0 };
    db.action_list = true;
    db.cursor = 0;

    db.choose_action(&g.pokedex, &g.chart, 0, "QUICK_ATTACK", 0);
    assert_eq!(db.phase, crate::double_battle::DPhase::Choose { slot: 1 });
    assert!(db.action_list);

    // Press B on slot 1's top-level action menu -> cancels slot 0 and returns to Choose { slot: 0 }!
    let mut b_press = InputState::new();
    b_press.press(GbButton::B);
    db.update_ui(&g.pokedex, &g.chart, &b_press);
    assert_eq!(db.phase, crate::double_battle::DPhase::Choose { slot: 0 });
    assert!(db.action_list);

    // Commit an item action for slot 0 -> pressing B on slot 1 must NOT cancel an already-used item!
    db.commit_item_action(&g.pokedex, &g.chart, 0, "POTION");
    assert_eq!(db.phase, crate::double_battle::DPhase::Choose { slot: 1 });
    db.update_ui(&g.pokedex, &g.chart, &b_press);
    assert_eq!(
        db.phase,
        crate::double_battle::DPhase::Choose { slot: 1 },
        "already-used Bag medicine on slot 0 cannot be undone with B"
    );
}

#[test]
fn select_registered_key_items_do_not_require_nonempty_party() {
    let mut g = FireRedGame::new("Route1").unwrap();
    g.party.clear();
    g.bag.add("BICYCLE", 1);
    g.got_bike = true;

    let idx = g.bag.slots.iter().position(|(n, _)| n == "BICYCLE").unwrap();
    let msg = g.use_bag_item_on(idx, 0);
    assert_eq!(msg, "", "BICYCLE must mount on outdoor route even with empty party");
    assert!(g.bike_riding);
}

#[test]
fn boot_intro_skips_on_a_start_select_not_b_and_copyright_never_skips() {
    for (btn, should_skip) in [
        (GbButton::B, false),
        (GbButton::A, true),
        (GbButton::Start, true),
        (GbButton::Select, true),
    ] {
        let mut root = crate::boot::Root::for_map("PalletTown", false).unwrap();
        let idle = InputState::new();
        let mut press = InputState::new();
        press.press(btn);

        // During Copyright (frame 50), NO button can skip!
        for _ in 0..50 {
            root.tick(&idle);
        }
        root.tick(&press);
        root.tick(&idle);
        let snap_copy: serde_json::Value = serde_json::from_str(&root.runtime_debug_snapshot_json()).unwrap();
        assert_eq!(snap_copy["scene"], "boot");
        assert_eq!(snap_copy["phase"], "copyright");

        // Advance into GameFreak scene (past Bootup 11 + Copyright 170 + Setup 24 = 206 frames)
        for _ in 0..170 {
            root.tick(&idle);
        }
        let snap_gf: serde_json::Value = serde_json::from_str(&root.runtime_debug_snapshot_json()).unwrap();
        assert_eq!(snap_gf["scene"], "boot");
        assert_eq!(snap_gf["phase"], "game_freak");

        // Press `btn`: B stays in `game_freak`; A/Start/Select enters `exit_to_title` then `title`!
        root.tick(&press);
        let snap_after1: serde_json::Value = serde_json::from_str(&root.runtime_debug_snapshot_json()).unwrap();
        if should_skip {
            assert_eq!(snap_after1["phase"], "exit_to_title", "{btn:?} must enter 1-frame black exit");
            root.tick(&idle);
            let snap_after2: serde_json::Value = serde_json::from_str(&root.runtime_debug_snapshot_json()).unwrap();
            assert_eq!(snap_after2["scene"], "title", "{btn:?} must hand over to TitleScreen on next frame");
        } else {
            assert_eq!(snap_after1["phase"], "game_freak", "B must NOT skip Game Freak intro in BPRE v1.0");
        }
    }
}

#[test]
fn pikachu_intro_page1_b_does_not_advance_and_finish_new_game_resets_sav1_and_play_frames() {
    let mut g = FireRedGame::new("ViridianCity").unwrap();
    g.money = 99_999;
    g.play_frames = 12_345;
    g.bag.add("MASTER_BALL", 5);
    g.party.push(Mon::new(&g.pokedex, "MEWTWO", 70, &["PSYCHIC"]));
    g.set_flag("FLAG_SYS_POKEDEX_GET");

    let mut intro = IntroScene::new();
    intro.page = 3; // Pikachu Intro Page 1
    intro.revealed = usize::MAX;
    let mut b_press = InputState::new();
    b_press.press(GbButton::B);
    let mut pname = String::new();
    let mut rname = String::new();
    intro.update(&b_press, 1, &mut g.sfx, &mut pname, &mut rname, &mut g.rng);
    assert_eq!(intro.page, 3, "pressing B on Pikachu Intro Page 1 must NOT advance to Page 2");
    assert!(intro.flip.is_none());

    g.player_name = "RED".into();
    g.rival_name = "GREEN".into();
    g.finish_new_game_world();
    assert_eq!(g.map.name(), "PalletTown_PlayersHouse_2F");
    assert_eq!(g.actor.tile(), (6, 6));
    assert_eq!(g.play_frames, 0, "NewGameInitData PlayTimeCounter_Reset must zero play_frames");
    assert_eq!(g.money, 3000);
    assert!(g.party.is_empty());
    assert!(g.bag.slots.is_empty());
    assert_eq!(g.pc_items.slots, vec![("POTION".to_string(), 1)]);
    assert!(!g.has_flag("FLAG_SYS_POKEDEX_GET"));
}

#[test]
fn female_and_male_fishing_switch_to_fish_avatar_and_restore_on_finish() {
    for (female, expected_normal, expected_fish) in [(false, 0u8, 4u8), (true, 7u8, 11u8)] {
        let mut g = FireRedGame::new("PalletTown").unwrap();
        g.story_flags.extend(["oak_intro_seen".into(), "pika_intro_seen".into(), "starter_chosen".into()]);
        g.player_female = female;
        g.recreate_player_sprite_on_return();
        g.actor.place(7, 13, Direction::Down);
        g.face_player_animation();
        assert_eq!(g.player_graphics_id(), expected_normal);

        g.start_fishing("OLD_ROD");
        let idle = InputState::new();
        // Step 0 -> 1 -> 2 (`Fishing2` activates `OBJ_EVENT_GFX_{RED,GREEN}_FISH`)
        g.update(&idle);
        g.update(&idle);
        assert_eq!(g.player_graphics_id(), expected_fish);
        assert_eq!(g.player_fishing_graphics, Some(expected_fish));

        // Advance through cast frames so `AlignFishingAnimationFrames` applies vertical rod offset (+8 on South 10/11)
        let mut saw_offset = false;
        for _ in 0..40 {
            g.update(&idle);
            if g.player_fishing_offset != (0, 0) {
                saw_offset = true;
            }
        }
        assert!(saw_offset, "AlignFishingAnimationFrames must apply non-zero rod offset for female={female}");

        // Force put-away finish (`step = 11` -> `sAnim_PutAwayRod*` -> `Fishing15` -> `Fishing16`)
        if let Some(f) = g.fishing.as_mut() {
            f.step = 11;
        }
        for _ in 0..80 {
            g.update(&idle);
        }
        assert_eq!(g.player_fishing_graphics, None, "Fishing15 must restore normal avatar once put-away anim ends");
        assert_eq!(g.player_fishing_offset, (0, 0));
        assert_eq!(g.player_graphics_id(), expected_normal);
    }
}

#[test]
fn pokecenter_wall_town_map_opens_region_map_with_player_gender_icon() {
    for female in [false, true] {
        let mut g = game_on("ViridianCity_PokemonCenter_1F", 12, 2);
        g.player_female = female;
        g.text_speed = 2;
        g.set_player_facing(Direction::Up);
        g.face_player_animation();

        let idle = InputState::new();
        for _ in 0..30 {
            g.update(&idle);
        }
        let mut a = InputState::new();
        a.press(GbButton::A);
        g.update(&a);
        assert!(g.pending_wall_town_map);
        assert!(g.dialogue.as_ref().is_some_and(|d| d.current().join(" ").contains("TOWN MAP") || !d.current().is_empty()));

        for _ in 0..40 {
            g.update(&idle);
        }
        g.update(&a);
        assert!(!g.pending_wall_town_map);
        let map = g.menu.as_ref().and_then(|m| m.native_fly_map.as_ref()).expect("Wall Town Map must open native FlyMap");
        assert_eq!(map.is_female(), female);
    }
}

#[test]
fn quest_log_text_empty_rival_and_kun_expand_by_player_gender() {
    use firered_data::quest_log::text::{encode_name, expand_placeholders, TextContext, EOS};
    let boxes = std::array::from_fn(|i| format!("BOX{}", i + 1));
    let mut ctx_f = TextContext::from_names("LEAF", "", &boxes, [false; 8]);
    ctx_f.female = true;
    let mut ctx_m = TextContext::from_names("RED", "", &boxes, [false; 8]);
    ctx_m.female = false;

    // `{RIVAL}` (`0xFD 0x06`) with empty `rival_name` expands to `"RED"` for female vs `"GREEN"` for male (`src/string_util.c:395-407`).
    let tf = expand_placeholders(&[0xFD, 0x06, EOS], &ctx_f).unwrap();
    let tm = expand_placeholders(&[0xFD, 0x06, EOS], &ctx_m).unwrap();
    assert_eq!(tf.bytes, encode_name("RED"));
    assert_eq!(tm.bytes, encode_name("GREEN"));
    // `{KUN}` (`0xFD 0x05`) expands cleanly in English (`""` -> `[EOS]`) for both genders without error.
    assert_eq!(expand_placeholders(&[0xFD, 0x05, EOS], &ctx_f).unwrap().bytes, vec![EOS]);
    assert_eq!(expand_placeholders(&[0xFD, 0x05, EOS], &ctx_m).unwrap().bytes, vec![EOS]);
}

#[test]
fn authored_credits_screen_selects_female_player_sprite_when_female() {
    let mut male = AuthoredCreditsScreen::new_authored(false);
    male.timeline = None;
    male.page = 16;
    let mut female = AuthoredCreditsScreen::new_authored(true);
    female.timeline = None;
    female.page = 16;
    let cfg = dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32);
    let mut fb_m = FrameBuffer::new(cfg.clone(), Rgba::BLACK);
    let mut fb_f = FrameBuffer::new(cfg, Rgba::BLACK);
    male.draw(&mut fb_m);
    female.draw(&mut fb_f);
    assert_ne!(fb_m.data, fb_f.data, "AuthoredCreditsScreen page 0 must draw female Leaf vs male Red sprite");
}

#[test]
fn struggle_increments_game_stat_used_struggle_and_uproar_respects_hit_and_pp() {
    let mut g = game_on("Route1", 10, 10);
    let chart = firered_data::TypeChart::load();

    // 1. Single-battle STRUGGLE increments `struggle_uses` (`GAME_STAT_USED_STRUGGLE`)
    let mut p_mon = Mon::new(&g.pokedex, "PRIMEAPE", 35, &["KARATE_CHOP"]);
    p_mon.moves[0].1 = 0;
    let mut b = crate::battle::Battle::new(&g.pokedex, vec![p_mon], "GASTLY", 20, 1);
    b.plan_turn(&g.pokedex, &chart, "STRUGGLE");
    assert_eq!(b.struggle_uses, 1, "player STRUGGLE must record GAME_STAT_USED_STRUGGLE");

    // 2. UPROAR against Ghost (`GASTLY`) is type-immune -> does NOT lock user for 2..5 turns!
    let u_mon = Mon::new(&g.pokedex, "DODRIO", 40, &["UPROAR", "PECK"]);
    let mut b_ghost = crate::battle::Battle::new(&g.pokedex, vec![u_mon.clone()], "GASTLY", 20, 1);
    b_ghost.enemy.hp = 500;
    b_ghost.enemy.max_hp = 500;
    let steps_ghost = b_ghost.plan_turn(&g.pokedex, &chart, "UPROAR");
    assert!(!steps_ghost.iter().any(|s| matches!(s, crate::battle::Step::ShowText(t) if t.contains("caused an UPROAR"))));
    let steps_next = b_ghost.plan_turn(&g.pokedex, &chart, "PECK");
    assert!(steps_next.iter().any(|s| matches!(s, crate::battle::Step::Attack { attacker_is_player: true, move_name, .. } if move_name == "PECK")),
            "Ghost-immune UPROAR must NOT lock user on next turn");

    // 3. UPROAR that hits (`PIDGEY`) locks user AND continuation turns spend 0 extra PP!
    let mut b_hit = crate::battle::Battle::new(&g.pokedex, vec![u_mon], "PIDGEY", 50, 1);
    b_hit.enemy.hp = 500;
    b_hit.enemy.max_hp = 500;
    b_hit.player.speed = 250;
    let pp0 = b_hit.player.moves[0].1;
    b_hit.plan_turn(&g.pokedex, &chart, "UPROAR");
    assert_eq!(b_hit.player.moves[0].1, pp0 - 1, "Turn 1 UPROAR spends 1 PP");
    let steps_locked = b_hit.plan_turn(&g.pokedex, &chart, "PECK");
    assert!(steps_locked.iter().any(|s| matches!(s, crate::battle::Step::Attack { attacker_is_player: true, move_name, .. } if move_name == "UPROAR")),
            "Landed UPROAR must force UPROAR on continuation turn");
    assert_eq!(b_hit.player.moves[0].1, pp0 - 1, "Continuation UPROAR turn must NOT spend a second PP");
    let _ = &mut g;
}

#[test]
fn enigma_berry_summary_display_and_ereader_speed_badge_suppression() {
    let g = game_on("PalletTown", 6, 8);
    let chart = firered_data::TypeChart::load();
    let mut berry: firered_data::enigma_berry::EnigmaBerry = serde_json::from_value(serde_json::json!({
        "name": "NUTPEA",
        "firmness": 1,
        "size": 155,
        "max_yield": 2,
        "min_yield": 1,
        "stage_duration": 24,
        "spicy": 10,
        "dry": 10,
        "sweet": 10,
        "bitter": 10,
        "sour": 10,
        "smoothness": 40,
        "item_effect": [0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],
        "hold_effect": 7,
        "hold_effect_param": 99,
        "checksum": 0
    })).unwrap();
    berry.checksum = berry.compute_checksum();
    assert!(berry.is_valid());

    let mut mon = Mon::new(&g.pokedex, "PIKACHU", 30, &["THUNDER", "SPLASH"]); // THUNDER base PP = 10
    mon.held_item = Some("ENIGMA_BERRY".into());
    mon.bind_enigma_berry(Some(std::sync::Arc::new(berry.clone())));

    let menu = g.new_start_menu();
    assert_eq!(menu.summary_text(Some(&mon), "RED", 1).item, "NUTPEA BERRY");

    // Corrupt CRC falls back to `"ENIGMA BERRY"`
    let mut bad = berry.clone();
    bad.checksum ^= 0xFFFF;
    mon.bind_enigma_berry(Some(std::sync::Arc::new(bad)));
    assert_eq!(menu.summary_text(Some(&mon), "RED", 1).item, "ENIGMA BERRY");

    // Clamped Leppa `hold_effect_param=99` caps restored PP at `THUNDER`'s max_pp (10)
    mon.bind_enigma_berry(Some(std::sync::Arc::new(berry)));
    mon.moves[0].1 = 0;
    let mut b = crate::battle::Battle::new(&g.pokedex, vec![mon], "PIDGEY", 20, 1);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.speed_badge = true;
    let spd_normal = b.debug_eff_speed(true);
    b.enable_native_single_sendout(firered_data::battle_seen::EREADER_TRAINER);
    let spd_ereader = b.debug_eff_speed(true);
    assert!(spd_ereader < spd_normal, "EREADER_TRAINER must suppress ThunderBadge 1.1x Speed boost");

    b.plan_turn(&g.pokedex, &chart, "SPLASH");
    assert_eq!(b.player.moves[0].1, 10, "Enigma Leppa PP restore must clamp to move max_pp (10), not 99");
}

#[test]
fn sweet_scent_encounter_respects_tanoby_ruins_lock() {
    let mut g = FireRedGame::new("SevenIsland_TanobyRuins_MoneanChamber").unwrap();
    g.party = vec![Mon::new(&g.pokedex, "VENUSAUR", 50, &["SWEET_SCENT", "SOLAR_BEAM"])];
    g.actor.place(10, 8, Direction::Down);
    assert_eq!(g.map.encounter_type_at(10, 8), 1);

    // Without FLAG_SYS_UNLOCKED_TANOBY_RUINS, SweetScentWildEncounter must fail
    // (`UnlockedTanobyOrAreNotInTanoby`, src/wild_encounter.c:847).
    assert!(!g.sweet_scent_encounter());
    assert!(g.battle.is_none() && g.prepared_enemy_mon.is_none());

    // Once Tanoby Key unlocks Tanoby Ruins, Sweet Scent spawns Unown immediately.
    g.set_flag("FLAG_SYS_UNLOCKED_TANOBY_RUINS");
    assert!(g.sweet_scent_encounter());
    let mon = g.prepared_enemy_mon.as_ref().expect("prepared Unown");
    assert_eq!(mon.species, "UNOWN");
}

#[test]
fn help_system_welcome_end_resets_level_after_lr_close_from_detail() {
    let mut g = game_on("PalletTown", 6, 8);
    g.help.save_status = 1;
    g.set_flag("FLAG_SYS_SAW_HELP_SYSTEM_INTRO");
    let tap = |g: &mut FireRedGame, btn: Option<GbButton>| {
        let mut inp = InputState::new();
        inp.begin_frame();
        if let Some(b) = btn {
            inp.press(b);
        }
        g.update(&inp);
    };
    tap(&mut g, Some(GbButton::L));
    for _ in 0..5 {
        tap(&mut g, None);
    }
    assert_eq!(g.help.debug_state()["in_help"], 1);
    assert_eq!(g.help.debug_state()["level"], 0);
    // Enter submenu (level 1), then Q&A detail (level 2).
    tap(&mut g, Some(GbButton::A));
    for _ in 0..4 {
        tap(&mut g, None);
    }
    assert_eq!(g.help.debug_state()["level"], 1);
    tap(&mut g, Some(GbButton::A));
    for _ in 0..4 {
        tap(&mut g, None);
    }
    assert_eq!(g.help.debug_state()["level"], 2);
    // Close directly with R without backing out via B, then reopen with L.
    tap(&mut g, Some(GbButton::R));
    for _ in 0..6 {
        tap(&mut g, None);
    }
    assert_eq!(g.help.debug_state()["in_help"], 0);
    tap(&mut g, Some(GbButton::L));
    for _ in 0..5 {
        tap(&mut g, None);
    }
    assert_eq!(g.help.debug_state()["in_help"], 1);
    assert_eq!(g.help.debug_state()["menu_state"], 0);
    assert_eq!(g.help.debug_state()["level"], 0, "WelcomeEndGotoMenu must reset gHelpSystemState.level to 0");
}

#[test]
fn lead_mon_friendship_skips_bad_egg_and_enigma_soothe_bell_boosts_massage() {
    let mut g = game_on("Route1", 12, 18);
    let mut bad_egg = Mon::new(&g.pokedex, "PIKACHU", 10, &["TACKLE"]);
    bad_egg.is_bad_egg = true;
    bad_egg.friendship = 255;
    let mut lead = Mon::new(&g.pokedex, "EEVEE", 25, &["TACKLE"]);
    lead.friendship = 120;
    lead.met_place = "ROUTE 2".into();
    lead.held_item = Some("ENIGMA_BERRY".into());
    g.party = vec![bad_egg, lead];

    assert_eq!(g.value_special("GetLeadMonFriendship"), Some(3), "Bad Egg in slot 0 must be skipped for EEVEE (120 -> tier 3)");

    let mut berry: firered_data::enigma_berry::EnigmaBerry = serde_json::from_value(serde_json::json!({
        "name": "SOOTHE",
        "firmness": 1,
        "size": 100,
        "max_yield": 2,
        "min_yield": 1,
        "stage_duration": 24,
        "spicy": 10, "dry": 10, "sweet": 10, "bitter": 10, "sour": 10,
        "smoothness": 40,
        "item_effect": [0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],
        "hold_effect": 46, // HOLD_EFFECT_FRIENDSHIP_UP
        "hold_effect_param": 0,
        "checksum": 0
    })).unwrap();
    berry.checksum = berry.compute_checksum();
    g.enigma_berry = Some(berry);
    g.adjust_friendship(1, FriendshipEvent::Massage);
    // Base massage delta = 3 -> Soothe/Enigma (150 * 3 / 100) = +4 -> 124.
    assert_eq!(g.party[1].friendship, 124);
}

#[test]
fn open_mail_write_unlocks_game_clear_groups_and_get_pc_box_to_send_mon_keeps_full_box() {
    let mut g = game_on("SilphCo_7F", 1, 7);
    g.party = (0..6).map(|_| Mon::new(&g.pokedex, "PIDGEY", 10, &["TACKLE"])).collect();
    g.dex_seen = vec!["PIKACHU".into()];
    g.set_flag("FLAG_SYS_GAME_CLEAR");
    g.open_mail_write(0, "ORANGE_MAIL", true);
    let snap = g.easy_chat.as_ref().unwrap().screen.debug_snapshot();
    let groups: Vec<u64> = snap["groups"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect();
    assert!(groups.contains(&17) && groups.contains(&18) && groups.contains(&19),
        "FLAG_SYS_GAME_CLEAR must unlock EVENTS (17), MOVE 1 (18), and MOVE 2 (19) in Mail Easy Chat: {groups:?}");
    g.easy_chat = None;

    // Fill BOX1 (0) completely (30/30), leave BOX2 (1) empty; pc_box_cursor = 0, VAR_PC_BOX_TO_SEND_MON = 0.
    for slot in 0..30 {
        let m = Mon::new(&g.pokedex, "RATTATA", 5, &["TACKLE"]);
        g.pc_boxes[0].insert_slot(slot, m).unwrap();
    }
    g.pc_box_cursor = 0;
    g.vars.set("VAR_PC_BOX_TO_SEND_MON", 0);
    g.run_givemon(&["SPECIES_LAPRAS", "25", "ITEM_NONE"]);
    assert_eq!(g.vars.get("VAR_RESULT"), 1);
    assert_eq!(g.vars.get("VAR_PC_BOX_TO_SEND_MON"), 1, "destination box updated to BOX2 (1)");
    assert_eq!(g.value_special("GetPCBoxToSendMon"), Some(0), "sPCBoxToSendMon must retain full BOX1 (0)");
    assert_eq!(g.value_special("ShouldShowBoxWasFullMessage"), Some(1));
}

#[test]
fn single_battle_player_pursuit_intercepts_enemy_voluntary_switch_at_double_power() {
    let g = game_on("PewterCity_Gym", 4, 5);
    let chart = firered_data::TypeChart::load();
    let mut attacker = Mon::new(&g.pokedex, "TYRANITAR", 50, &["PURSUIT", "SPLASH"]);
    attacker.sp_atk = 120;
    let mut foe_lead = Mon::new(&g.pokedex, "ABRA", 30, &["TELEPORT"]);
    foe_lead.hp = 90;
    foe_lead.max_hp = 90;
    foe_lead.defense = 60;
    foe_lead.sp_def = 110;
    let mut foe_bench = Mon::new(&g.pokedex, "SNORLAX", 50, &["TACKLE"]);
    foe_bench.hp = 250;
    foe_bench.max_hp = 250;

    // Control: normal 1x PURSUIT (single-mon enemy party cannot switch)
    let mut b1 = crate::battle::Battle::new_trainer(
        &g.pokedex, vec![attacker.clone()], vec![foe_lead.clone()], "TESTER".into(), 5,
    );
    b1.rng = firered_data::EncounterRng::new(7);
    b1.ai_flags = 7;
    b1.plan_turn(&g.pokedex, &chart, "PURSUIT");
    let dmg_1x = 90 - b1.enemy.hp;
    assert!(dmg_1x > 0 && b1.enemy.hp > 0, "1x Pursuit leaves Abra alive: dmg={dmg_1x}");

    // Enemy Perish Song == 1 forces 100% deterministic voluntary switch; player's PURSUIT hits outgoing ABRA at 2x!
    let mut b2 = crate::battle::Battle::new_trainer(
        &g.pokedex, vec![attacker], vec![foe_lead, foe_bench], "TESTER".into(), 5,
    );
    b2.rng = firered_data::EncounterRng::new(7);
    b2.ai_flags = 7;
    b2.enemy_perish = 1;
    b2.plan_turn(&g.pokedex, &chart, "PURSUIT");
    // Outgoing ABRA took 2x Pursuit (KOing & retiring ABRA, sending out SNORLAX unhurt at 250 HP without recalling ABRA!)
    assert_eq!(b2.enemy.species, "SNORLAX");
    assert_eq!(b2.enemy.hp, 250, "incoming SNORLAX must not absorb outgoing Pursuit");
    assert!(b2.enemy_queue.is_empty(), "KO'd outgoing ABRA must be retired, not recalled onto queue");
}

#[test]
fn quest_log_records_story_item_wild_aggregate_and_suppresses_playback_previews() {
    let mut g = game_on("PalletTown_RivalsHouse", 4, 4);
    g.party = vec![Mon::new(&g.pokedex, "CHARIZARD", 50, &["FLAMETHROWER", "FLY"])];
    // Event 40: obtaining story item TOWN_MAP inside Rival's House starts a scene.
    g.record_obtained_story_item_quest_log("TOWN_MAP");
    assert!(g.quest_log_recording.as_ref().is_some_and(|r| r.state() == 1));

    // Event 31: wild defeat + wild catch aggregate in-place inside that active scene.
    g.enter_map("Route2", 8, 45);
    g.record_quest_log_wild_battle(Some("PIDGEY"), None);
    g.record_quest_log_wild_battle(None, Some("CATERPIE"));
    let st = g.debug_server_state();
    let events = st["quest_log"]["scenes"][0]["events"].as_array().unwrap();
    assert_eq!(events.len(), 2, "story item (40) + single aggregated wild record (31): {events:?}");
    assert_eq!(events[0]["id"], 40);
    assert_eq!(events[1]["id"], 31);
    let wild_text = events[1]["text"].as_str().unwrap().to_uppercase();
    assert!(wild_text.contains("PIDGEY") && wild_text.contains("CATERPIE"), "wild text: {wild_text}");

    // Event 36: using Field Move finishes the scene immediately.
    g.record_quest_log_field_move(0, "FLY", Some("PalletTown"));
    assert!(!g.debug_server_state()["quest_log"]["recording"].as_bool().unwrap());
    assert_eq!(g.quest_log.next_scene(), 1);
}
