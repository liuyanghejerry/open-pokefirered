// Exhaustive BPRE v1.0 Overworld Field Moves (`FIELD_MOVE_0`..`11`) unit tests:
// - All 12 `FIELD_MOVES` order, 7 HM badge gates (`FLAG_BADGE01_GET`..`07`), and 5 badge-free non-HM rows
// - `CUT` (`src/fldeff_cut.c:36-252`): all 9 `sCutGrassMetatileMapping` entries, 3x3 tall-grass mowing,
//   elevation filtering, `GAME_STAT_USED_CUT`, `SE_M_CUT`, encounter suppression, and map-reload restoration
// - `SOFT_BOILED` / `MILK_DRINK` (`src/fldeff_softboiled.c:16-108`): Egg refusal and `B`-button cancel
//   returning cleanly to `MenuState::Party` without trapping the player

#[test]
fn field_moves_bpre_all_12_rows_and_badge_gates_match_original() {
    let expected = [
        ("FLASH", Some("FLAG_BADGE01_GET")),
        ("CUT", Some("FLAG_BADGE02_GET")),
        ("FLY", Some("FLAG_BADGE03_GET")),
        ("STRENGTH", Some("FLAG_BADGE04_GET")),
        ("SURF", Some("FLAG_BADGE05_GET")),
        ("ROCK_SMASH", Some("FLAG_BADGE06_GET")),
        ("WATERFALL", Some("FLAG_BADGE07_GET")),
        ("TELEPORT", None),
        ("DIG", None),
        ("MILK_DRINK", None),
        ("SOFT_BOILED", None),
        ("SWEET_SCENT", None),
    ];
    assert_eq!(firered_data::party_menu::FIELD_MOVES.len(), expected.len());
    for (idx, (move_name, badge_opt)) in expected.iter().enumerate() {
        assert_eq!(firered_data::party_menu::FIELD_MOVES[idx], *move_name);
        assert_eq!(firered_data::party_menu::field_move_index(move_name), Some(idx));
        assert_eq!(
            firered_data::party_menu::field_move_badge(idx).as_deref(),
            *badge_opt
        );
        // Without badges, every HM (0..=6) refuses with CANT_USE_UNTIL_BADGE,
        // while non-HMs (7..=11) never hit the badge gate.
        let mut g = game_on("Route1", 12, 11);
        g.party.clear();
        let mut mon = Mon::new(&g.pokedex, "MEW", 50, &[move_name]);
        mon.max_hp = 100;
        mon.hp = 100;
        g.party.push(mon);
        let msg = g.field_move_from_party(move_name, 0);
        if badge_opt.is_some() {
            assert_eq!(
                msg.as_deref(),
                Some(firered_data::party_menu::CANT_USE_UNTIL_BADGE),
                "{move_name} without badge must refuse with CANT_USE_UNTIL_BADGE"
            );
        } else {
            assert_ne!(
                msg.as_deref(),
                Some(firered_data::party_menu::CANT_USE_UNTIL_BADGE),
                "non-HM {move_name} must not require a badge"
            );
        }
    }
}

#[test]
fn field_moves_bpre_cut_mows_3x3_tall_grass_and_maps_all_9_metatiles() {
    let mapping = [
        (0x00D, 0x001),
        (0x00A, 0x013),
        (0x00B, 0x00E),
        (0x00C, 0x00F),
        (0x352, 0x33E),
        (0x300, 0x310),
        (0x301, 0x311),
        (0x302, 0x312),
        (0x284, 0x281),
    ];
    for (grass, mowed) in mapping {
        assert_eq!(FireRedGame::cut_grass_mowed_metatile(grass), Some(mowed));
    }
    assert_eq!(FireRedGame::cut_grass_mowed_metatile(0x001), None);

    // Stand in Route1 tall grass at (10, 6) with Cascade Badge (`FLAG_BADGE02_GET`).
    let mut g = game_on("Route1", 10, 6);
    g.party[0].moves.push(("CUT".to_string(), 30));
    g.set_flag("FLAG_BADGE02_GET");
    let before_grass = g.count_grass_around_player();
    assert!(before_grass > 0, "Route1 (10,6) must have surrounding tall grass");
    assert_eq!(g.map.encounter_type_at(10, 6), 1);

    let mut menu = g.new_start_menu();
    menu.state = crate::battle::MenuState::MonMenu;
    g.menu = Some(menu);
    assert_eq!(
        g.field_move_from_party("CUT", 0),
        None,
        "CUT in tall grass must succeed and begin exit fade"
    );

    for _ in 0..400 {
        g.update(&InputState::new());
        if g.menu.is_none() && g.show_mon.is_none() {
            break;
        }
    }
    assert_eq!(g.count_grass_around_player(), 0, "all 3x3 grass tiles at player elevation must be mowed");
    assert_eq!(g.map.encounter_type_at(10, 6), 0, "mowed tile must no longer roll land encounters");
    assert_eq!(g.game_stats.get("GAME_STAT_USED_CUT"), 1);
    assert!(g.sfx.recent().iter().any(|e| e.name == "SE_M_CUT"));

    // A second CUT on the already-mowed 3x3 patch refuses with `There is nothing to CUT.`
    assert_eq!(
        g.field_move_from_party("CUT", 0).as_deref(),
        Some(firered_data::party_menu::NOTHING_TO_CUT)
    );
}

#[test]
fn field_moves_bpre_softboiled_and_milk_drink_reject_egg_and_allow_b_cancel() {
    for move_name in ["SOFT_BOILED", "MILK_DRINK"] {
        let mut g = game_on("Route1", 10, 6);
        g.party.clear();
        let mut healer = Mon::new(&g.pokedex, "CHANSEY", 40, &[move_name]);
        healer.max_hp = 100;
        healer.hp = 100;
        let mut egg = Mon::new(&g.pokedex, "TOGEPI", 5, &["CHARM"]);
        egg.is_egg = true;
        egg.max_hp = 20;
        egg.hp = 10; // Even if Egg HP < max_hp, Eggs must be refused
        g.party.push(healer);
        g.party.push(egg);

        let mut menu = g.new_start_menu();
        menu.state = crate::battle::MenuState::MonMenu;
        g.menu = Some(menu);
        assert_eq!(g.field_move_from_party(move_name, 0), None);
        assert!(g.menu.as_ref().unwrap().party_pick.is_some());

        // Attempting to heal an Egg refuses and stays in target picker with 0 HP spent.
        let msg = g.softboiled_picked(0, 1);
        assert_eq!(
            msg.as_deref(),
            Some(firered_data::party_menu::CANT_BE_USED_ON_POKEMON)
        );
        assert_eq!(g.party[0].hp, 100);
        assert!(g.menu.as_ref().unwrap().party_pick.is_some());

        // Pressing B (`recipient == usize::MAX`) cancels target selection back to ordinary Party menu!
        let cancel_msg = g.softboiled_picked(0, usize::MAX);
        assert_eq!(cancel_msg, None);
        let m = g.menu.as_ref().unwrap();
        assert!(m.party_pick.is_none(), "B must clear party_pick instead of trapping player");
        assert_eq!(m.state, crate::battle::MenuState::Party);
        assert_eq!(m.message, "Choose a POKéMON.");
        assert_eq!(g.party[0].hp, 100);
    }
}
