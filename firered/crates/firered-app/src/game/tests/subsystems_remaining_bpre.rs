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
