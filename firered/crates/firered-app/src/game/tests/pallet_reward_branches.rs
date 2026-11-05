// Original Pallet quest branches, using actual field printer/input owners.
#[test]
fn oak_parcel_dex_scene_all_four_facing_branches_commit_the_original_unlocks() {
    for (x, y, facing) in [
        (6, 4, GbButton::Up),
        (6, 2, GbButton::Down),
        (5, 3, GbButton::Right),
        (7, 3, GbButton::Left),
    ] {
        let mut g = game_on("PalletTown", 12, 8);
        g.vars.set("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB", 5);
        g.vars.set("VAR_MAP_SCENE_VIRIDIAN_CITY_MART", 1);
        assert!(g.bag.add("OAKS_PARCEL", 1));
        g.enter_map("PalletTown_ProfessorOaksLab", x, y);
        let balls = g.bag.count("POKE_BALL");
        let money = g.money;
        let party = g.to_save().party;
        assert!(!g.has_flag("FLAG_SYS_POKEDEX_GET"));
        field029_tap(&mut g, facing);
        field029_tap(&mut g, GbButton::A);
        let text = field082_finish(&mut g, "Oak original facing-specific receive Dex scene").join(" ");
        assert!(text.contains("POKéDEX"), "facing {facing:?}: {text}");
        assert!(text.contains("POKé BALL"), "{text}");
        assert_eq!(g.bag.count("OAKS_PARCEL"), 0);
        assert_eq!(g.bag.count("POKE_BALL"), balls + 5);
        assert!(g.has_flag("FLAG_SYS_POKEDEX_GET"));
        for (name, value) in [
            ("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB", 6),
            ("VAR_MAP_SCENE_VIRIDIAN_CITY_MART", 2),
            ("VAR_MAP_SCENE_PALLET_TOWN_RIVALS_HOUSE", 1),
            ("VAR_MAP_SCENE_VIRIDIAN_CITY_OLD_MAN", 1),
            ("VAR_MAP_SCENE_ROUTE22", 1),
            ("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 1),
        ] {
            assert_eq!(g.vars.get(name), value, "{name}, facing {facing:?}");
        }
        assert_eq!(g.money, money);
        assert_eq!(g.to_save().party, party);
        let save = g.to_save();
        let mut loaded = FireRedGame::new("PalletTown").unwrap();
        loaded.load_save(&save);
        assert!(loaded.has_flag("FLAG_SYS_POKEDEX_GET"));
        assert_eq!(loaded.bag.count("OAKS_PARCEL"), 0);
        assert_eq!(loaded.bag.count("POKE_BALL"), balls + 5);
        assert_eq!(loaded.vars.get("VAR_MAP_SCENE_PALLET_TOWN_RIVALS_HOUSE"), 1);
    }
}

#[test]
fn daisy_full_key_pocket_preserves_table_map_until_successful_retry() {
    let mut g = game_on("PalletTown", 12, 8);
    g.vars.set("VAR_MAP_SCENE_PALLET_TOWN_RIVALS_HOUSE", 1);
    let keys: Vec<String> = firered_data::ItemDb::shared().iter()
        .filter(|item| item.pocket.as_deref() == Some("KEY_ITEMS") && item.name != "TOWN_MAP")
        .take(firered_data::items::BAG_KEYITEMS_COUNT)
        .map(|item| item.name.clone()).collect();
    assert_eq!(keys.len(), firered_data::items::BAG_KEYITEMS_COUNT);
    for key in &keys { assert!(g.bag.add(key, 1)); }
    assert!(!g.bag.can_add("TOWN_MAP", 1));
    g.enter_map("PalletTown_RivalsHouse", 4, 4);
    field029_tap(&mut g, GbButton::Right);
    field029_tap(&mut g, GbButton::A);
    let refused = field082_finish(&mut g, "Daisy no-room original branch").join(" ");
    assert!(refused.contains("space"), "{refused}");
    assert_eq!(g.bag.count("TOWN_MAP"), 0);
    assert_eq!(g.vars.get("VAR_MAP_SCENE_PALLET_TOWN_RIVALS_HOUSE"), 1);
    assert!(!g.has_flag("FLAG_HIDE_TOWN_MAP"));
    g.bag.take(&keys[0]);
    field029_tap(&mut g, GbButton::A);
    field082_finish(&mut g, "Daisy retry receives the still-present map");
    assert_eq!(g.bag.count("TOWN_MAP"), 1);
    assert_eq!(g.vars.get("VAR_MAP_SCENE_PALLET_TOWN_RIVALS_HOUSE"), 2);
    assert!(g.has_flag("FLAG_HIDE_TOWN_MAP"));
    let save = g.to_save();
    let mut loaded = FireRedGame::new("PalletTown").unwrap();
    loaded.load_save(&save);
    assert_eq!(loaded.bag.count("TOWN_MAP"), 1);
    assert!(loaded.has_flag("FLAG_HIDE_TOWN_MAP"));
}

#[test]
fn daisy_massage_matches_original_c_for_all_friendship_balls_bell_origin_and_egg_cases() {
    let expected = include_bytes!("../../../../../assets/field_message_native/massage-friendship-native/friendship.bin");
    let mut g = game_on("PalletTown_RivalsHouse", 10, 7);
    let section = firered_data::quest_log::native_map_section(g.map.name()).unwrap() as u8;
    let label = firered_data::region_map::native_section_name(g.map.name()).unwrap().to_string();
    let mut row = 0;
    for friendship in 0..=255u8 { for ball in 1..=12u8 { for bell in [false, true] {
        for same in [false, true] { for egg in [false, true] {
            for raw_location in [true, false] {
                let mon = &mut g.party[0];
                mon.friendship = friendship;
                mon.pokeball = ball;
                mon.capture_ball = "POKE_BALL".into(); // original numeric ball is authoritative
                mon.held_item = bell.then(|| "SOOTHE_BELL".into());
                mon.is_egg = egg;
                mon.met_location = raw_location.then_some(if same { section } else { section + 1 });
                // Deliberately contradict the raw ID. Legacy readable labels
                // are consulted only when that original ID is absent.
                mon.met_place = if same != raw_location { label.clone() } else { "elsewhere".into() };
                g.adjust_friendship(0, FriendshipEvent::Massage);
                assert_eq!(g.party[0].friendship, expected[row],
                    "row {row}: friendship={friendship} ball={ball} bell={bell} same={same} egg={egg} raw={raw_location}");
            }
            row += 1;
        }}
    }}}
    assert_eq!(row, expected.len());
}
