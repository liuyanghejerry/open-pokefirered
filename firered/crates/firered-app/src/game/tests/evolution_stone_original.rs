// Controlled fixtures drive the ordinary native Bag/Party entry with real keys.
fn stone_fixture(species: &str, item: &str, national: bool) -> FireRedGame {
    let mut g = field_bag_fixture();
    // Keep Quest Log admission independent from the three-field National Dex gate.
    g.set_flag("FLAG_SYS_CAN_LINK_WITH_RS");
    g.party[0] = Mon::new(&g.pokedex, species, 25, &["TACKLE"]);
    g.party[0].nickname = "LEAF".into();
    g.national_dex_magic = if national { 0xb9 } else { 0 };
    g.vars.set("VAR_NATIONAL_DEX", if national { 0x6258 } else { 0 });
    if national { g.set_flag("FLAG_SYS_NATIONAL_DEX"); }
    else { g.clear_flag("FLAG_SYS_NATIONAL_DEX"); }
    assert!(g.bag.add(item, 2));
    g
}

fn stone_movie(g: &mut FireRedGame, item: &str) {
    medicine_open(g, item); press(g, GbButton::A);
    tm_field_wait(g, "stone PSA", |g| medicine_state(g)["stage"] == "Movie");
}

fn stone_finish(g: &mut FireRedGame) {
    let mut attempted_cancel = false;
    for frame in 0..5000 {
        if medicine_state(g).is_null() { break; }
        let mut input = InputState::new();
        assert_ne!(medicine_state(g)["stage"], "ReturnParty", "stone callback must not reopen Party");
        if let Some(e) = &g.evolution_scene {
            assert!(e.force && !e.cancelled);
            if e.phase == EVO_WAIT_CYCLE_MON {
                input.press(GbButton::B); attempted_cancel = true;
            } else if frame % 2 == 0 { input.press(GbButton::A); }
        }
        g.update(&input);
    }
    assert!(attempted_cancel, "must exercise the actual cancellation window");
    assert!(g.evolution_scene.is_none(), "stone evolution stuck: {:?}",
        g.evolution_scene.as_ref().map(|e| (e.phase, e.t)));
    field_bag_ready(g);
}

#[test]
fn evolution_stone_incompatible_everstone_egg_and_cancel_preserve_transaction() {
    for mode in 0..5 {
        let mut g = stone_fixture(if mode == 0 { "CHARMANDER" } else { "PIKACHU" }, "THUNDER_STONE", true);
        if mode == 1 { g.party[0].held_item = Some("EVERSTONE".into()); }
        if mode == 2 { g.party[0].is_egg = true; }
        let before = g.party.clone();
        medicine_open(&mut g, "THUNDER_STONE");
        if mode == 4 {
            let mut combined = InputState::new(); combined.press(GbButton::A); combined.press(GbButton::B);
            g.update(&combined); g.update(&InputState::new());
            assert_eq!(medicine_state(&g)["task"], "Choose");
        }
        press(&mut g, if mode >= 3 { GbButton::B } else { GbButton::A });
        if mode < 2 {
            assert_eq!(medicine_state(&g)["message"], "It won't have any effect.");
            assert!(medicine_state(&g)["movie"].is_null());
            medicine_ack(&mut g);
        } else {
            if mode == 2 {
                assert_eq!(medicine_state(&g)["task"], "Choose");
                press(&mut g, GbButton::B);
            }
            field_bag_ready(&mut g);
        }
        assert_eq!(g.party, before);
        assert_eq!(g.bag.count("THUNDER_STONE"), 2);
        assert!(field_bag_used_item_events(&g).is_empty());
        assert!(g.evolution_scene.is_none());
    }
}

#[test]
fn evolution_stone_all_six_charge_after_psa_before_swap_and_cannot_cancel() {
    for (index, (item, from, to)) in [
        ("SUN_STONE", "GLOOM", "BELLOSSOM"),
        ("MOON_STONE", "NIDORINO", "NIDOKING"),
        ("FIRE_STONE", "EEVEE", "FLAREON"),
        ("THUNDER_STONE", "PIKACHU", "RAICHU"),
        ("WATER_STONE", "POLIWHIRL", "POLIWRATH"),
        ("LEAF_STONE", "WEEPINBELL", "VICTREEBEL"),
    ].into_iter().enumerate() {
        let mut g = stone_fixture(from, item, true);
        g.party[0].hp = 0;
        g.party[0].status = Some(firered_data::StatusCondition::Poison);
        g.party[0].friendship = 201;
        g.party.push(Mon::new(&g.pokedex, "SQUIRTLE", 12, &["TACKLE"]));
        let before = g.party.clone();
        let count = g.game_stats.get("GAME_STAT_EVOLVED_POKEMON");
        stone_movie(&mut g, item);
        assert_eq!(g.party, before); assert_eq!(g.bag.count(item), 2);
        assert!(field_bag_used_item_events(&g).is_empty());
        press(&mut g, if index % 2 == 0 { GbButton::A } else { GbButton::B });
        tm_field_wait(&mut g, "stone callback enters evolution", |g| medicine_state(g)["stage"] == "Evolution");
        assert_eq!(g.party, before, "PSA callback must not perform the species swap");
        assert_eq!(g.bag.count(item), 1, "CB2_UseEvolutionStone charges before the swap");
        assert_eq!(g.game_stats.get("GAME_STAT_EVOLVED_POKEMON"), count);
        assert!(g.evolution_scene.as_ref().unwrap().consume_item.is_none());
        assert_ne!(g.evolution_scene.as_ref().unwrap().phase, EVO_PRE_TEXT);
        let expected = vec![firered_data::quest_log::UsedItem {
            item: g.items.index_of(item).unwrap() as u16,
            species: g.pokedex.native_species_id(from).unwrap(), param: 0xffff,
        }];
        assert_eq!(field_bag_used_item_events(&g), expected);
        stone_finish(&mut g);
        assert_eq!(g.party[0].species, to); assert_eq!(g.party[0].nickname, "LEAF");
        assert_eq!(g.party[0].level, before[0].level); assert_eq!(g.party[0].exp, before[0].exp);
        assert_eq!(g.party[0].friendship, before[0].friendship);
        assert_eq!(g.party[0].status, before[0].status); assert_eq!(g.party[0].hp, 0);
        assert_eq!(g.party[1], before[1]); assert_eq!(g.bag.count(item), 1);
        assert_eq!(field_bag_used_item_events(&g), expected);
        assert_eq!(g.game_stats.get("GAME_STAT_EVOLVED_POKEMON"), count + 1);
    }
}

#[test]
fn evolution_stone_normal_movie_waits_for_acknowledgement_without_early_charge() {
    let mut g = stone_fixture("GLOOM", "LEAF_STONE", false);
    g.party[0].friendship = 255;
    let before = g.party.clone();
    stone_movie(&mut g, "LEAF_STONE");
    tm_field_wait(&mut g, "stone normal movie message", |g| medicine_state(g)["movie"]["normal"]["state"] == 12);
    let raw: Vec<u8> = serde_json::from_value(medicine_state(&g)["movie"]["printer"]["raw"].clone()).unwrap();
    assert_eq!(raw, firered_data::quest_log::text::encode_name("LEAF STONE was used on\nLEAF."));
    for _ in 0..30 { g.update(&InputState::new()); }
    assert_eq!(g.party, before); assert_eq!(g.bag.count("LEAF_STONE"), 2);
    assert!(field_bag_used_item_events(&g).is_empty());
    press(&mut g, GbButton::A);
    tm_field_wait(&mut g, "normal stone evolution", |g| medicine_state(g)["stage"] == "Evolution");
    stone_finish(&mut g);
    assert_eq!(g.party[0].species, "VILEPLUME"); assert_eq!(g.bag.count("LEAF_STONE"), 1);
}

#[test]
fn evolution_stone_national_gate_uses_huh_psa_and_never_charges() {
    for (friendship, skip) in [(0, false), (101, false), (151, false), (255, false), (255, true)] {
        let mut g = stone_fixture("GLOOM", "SUN_STONE", false);
        g.party[0].friendship = friendship;
        let before = g.party.clone();
        stone_movie(&mut g, "SUN_STONE");
        assert_eq!(medicine_state(&g)["stone"]["national_dex_blocked"], true);
        assert_eq!(medicine_state(&g)["movie"]["normal"]["cant_evolve"], true);
        if skip { press(&mut g, GbButton::B); }
        else {
            press(&mut g, GbButton::A); // A cannot skip this PSA parent.
            assert_eq!(medicine_state(&g)["stage"], "Movie");
            tm_field_wait(&mut g, "can't evolve message", |g| medicine_state(g)["movie"]["normal"]["state"] == 8);
            let raw: Vec<u8> = serde_json::from_value(medicine_state(&g)["movie"]["printer"]["raw"].clone()).unwrap();
            assert_eq!(raw, include_bytes!("../../../../../assets/evolution_stone_native/Huh.bin"));
            for _ in 0..30 { g.update(&InputState::new()); }
            assert_eq!(medicine_state(&g)["movie"]["normal"]["state"], 8);
            press(&mut g, GbButton::A);
        }
        field_bag_ready(&mut g);
        assert_eq!(g.party, before); assert_eq!(g.bag.count("SUN_STONE"), 2);
        assert!(field_bag_used_item_events(&g).is_empty());
        assert!(g.evolution_scene.is_none());
        assert_eq!(g.game_stats.get("GAME_STAT_EVOLVED_POKEMON"), 0);
    }
}
