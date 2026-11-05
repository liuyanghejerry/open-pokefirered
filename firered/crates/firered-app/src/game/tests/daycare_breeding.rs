fn daycare_production_checkpoint() -> FireRedGame {
    let mut g = game_on("FourIsland", 16, 15);
    g.vars.set("VAR_MAP_SCENE_FOUR_ISLAND", 1);
    g.set_flag("FLAG_HIDE_FOUR_ISLAND_RIVAL");
    g.text_speed = 2;
    let mut a = Mon::new(&g.pokedex, "RATTATA", 20, &["TACKLE"]);
    a.apply_personality(0, &g.pokedex);
    a.ot_id = 1;
    let mut b = a.clone();
    b.apply_personality(255, &g.pokedex);
    b.ot_id = 2;
    g.daycare_four_island = Some(firered_data::DaycareSlot::store(a, &g.pokedex));
    let mut second = firered_data::DaycareSlot::store(b, &g.pokedex);
    second.steps = 254;
    g.daycare2 = Some(second);
    g.daycare_breeding.step_counter = 173;
    g.rng = firered_data::encounters::EncounterRng::from_native_state(0);
    assert!(!g.daycare_step_tick());
    assert_eq!(
        g.rng.calls(),
        2,
        "production rolls chance and the low PID only"
    );
    assert!(
        g.daycare_egg.is_none(),
        "no complete individual is created yet"
    );
    assert!(g.daycare_breeding.has_pending_egg());
    assert!(g.has_flag("FLAG_PENDING_DAYCARE_EGG"));
    assert_eq!(g.daycare_breeding.step_counter, 174);
    g
}

#[test]
fn daycare_pending_egg_survives_continue_and_actual_offer_branches() {
    for outcome in ["accept", "full", "reject"] {
        let mut g = daycare_production_checkpoint();
        if outcome == "full" {
            g.party.resize(6, g.party[0].clone());
        }
        let state = g.daycare_breeding;
        let checkpoint = SaveState::from_json(&g.to_save().to_json()).unwrap();
        g.load_save(&checkpoint);
        assert_eq!(g.daycare_breeding, state);
        assert_eq!(g.value_special("GetDaycareState"), Some(1));
        assert!(g.daycare_egg.is_none());
        step(&mut g, GbButton::Up, STEP);
        field082_tap(&mut g, GbButton::A);
        field082_wait_choice(&mut g, "saved pending egg offer");
        assert!(field082_text_now(&g).unwrap().contains("had an EGG"));
        let before = g.daycare_breeding;
        let party_len = g.party.len();
        if outcome == "reject" {
            field082_tap(&mut g, GbButton::Down);
            field082_tap(&mut g, GbButton::A);
            field082_wait_choice(&mut g, "confirm declining the pending egg");
            field082_tap(&mut g, GbButton::Down);
        }
        field082_tap(&mut g, GbButton::A);
        let seen = field082_finish(&mut g, outcome);
        if outcome == "full" {
            assert!(seen.join(" ").contains("room"), "{seen:?}");
            assert_eq!(g.daycare_breeding, before);
            assert!(g.has_flag("FLAG_PENDING_DAYCARE_EGG"));
            assert_eq!(g.party.len(), party_len);
        } else {
            assert_eq!(g.daycare_breeding, Default::default());
            assert!(!g.has_flag("FLAG_PENDING_DAYCARE_EGG"));
            assert!(!g.daycare_has_pending_egg());
            assert_eq!(g.party.len(), party_len + usize::from(outcome == "accept"));
            if outcome == "accept" {
                let egg = g.party.last().unwrap();
                assert!(egg.is_egg);
                assert_eq!(egg.personality as u16, state.offspring_personality);
                assert_eq!(egg.species, "RATTATA");
                assert_eq!(
                    (egg.ot_id, egg.ot_name.as_str()),
                    (g.trainer_id, g.player_name.as_str())
                );
                assert_eq!(egg.ot_female, Some(g.player_female));
                assert_eq!(egg.shiny, egg.shiny_value() < 8);
                assert_eq!(egg.met_level, 0);
                assert_eq!(
                    egg.met_location,
                    firered_data::quest_log::native_map_section("FourIsland").map(|n| n as u8)
                );
            }
        }
    }
}

#[test]
fn daycare_receipt_draws_identity_at_pickup_and_specials_leave_flags_to_the_script() {
    let mut g = daycare_production_checkpoint();
    let low = g.daycare_breeding.offspring_personality;
    let before = g.rng.clone();
    for _ in 0..512 {
        assert!(!g.daycare_step_tick());
    }
    assert_eq!(
        (g.rng.state(), g.rng.calls()),
        (before.state(), before.calls()),
        "waiting does not generate another egg"
    );
    g.rng.next(65536); // Time/other game actions before the player returns.
    let mut expected = g.rng.clone();
    let high = expected.next(65536);
    for _ in 0..8 {
        expected.next(65536);
    }
    g.value_special("GiveEggFromDaycare");
    assert_eq!(
        (g.rng.state(), g.rng.calls()),
        (expected.state(), expected.calls())
    );
    assert_eq!(
        g.party.last().unwrap().personality,
        high << 16 | u32::from(low)
    );
    assert_eq!(g.daycare_breeding, Default::default());
    assert!(
        g.has_flag("FLAG_PENDING_DAYCARE_EGG"),
        "the script clears its flag after this special"
    );

    g.daycare_breeding.offspring_personality = 77;
    g.daycare_breeding.step_counter = 254;
    let rng = (g.rng.state(), g.rng.calls());
    g.value_special("RejectEggFromDayCare");
    assert_eq!(g.daycare_breeding, Default::default());
    assert_eq!((g.rng.state(), g.rng.calls()), rng);
    assert!(g.has_flag("FLAG_PENDING_DAYCARE_EGG"));
}

#[test]
fn daycare_full_party_preserves_pending_and_legacy_egg_identity_without_rng() {
    let mut g = daycare_production_checkpoint();
    g.party.resize(6, g.party[0].clone());
    let pending = g.daycare_breeding;
    let rng = (g.rng.state(), g.rng.calls());
    g.value_special("GiveEggFromDaycare");
    assert_eq!(g.daycare_breeding, pending);
    assert_eq!((g.rng.state(), g.rng.calls()), rng);

    let mut egg = Mon::new(&g.pokedex, "PICHU", 5, &["BIDE"]);
    egg.is_egg = true;
    egg.apply_personality(0x12345678, &g.pokedex);
    egg.ivs = [1, 2, 3, 4, 5, 6];
    g.daycare_breeding.offspring_personality = 0;
    g.daycare_egg = Some(egg.clone());
    g.value_special("GiveEggFromDaycare");
    assert_eq!(g.daycare_egg, Some(egg.clone()));
    g.party.pop();
    g.value_special("GiveEggFromDaycare");
    let received = g.party.last().unwrap();
    assert_eq!(
        (received.personality, received.ivs, &received.moves),
        (egg.personality, egg.ivs, &egg.moves)
    );
    assert_eq!((g.rng.state(), g.rng.calls()), rng);
    assert!(g.daycare_egg.is_none());
    assert_eq!(g.daycare_breeding, Default::default());
}

#[test]
fn daycare_continue_retains_next_hatch_tick_and_skips_bad_eggs() {
    let mut g = daycare_production_checkpoint();
    let mut bad = g.party[0].clone();
    bad.is_egg = true;
    bad.is_bad_egg = true;
    bad.egg_steps = 0;
    let mut egg = bad.clone();
    egg.is_bad_egg = false;
    egg.egg_steps = 1;
    egg.friendship = 1;
    g.party = vec![bad.clone(), egg];
    g.daycare_breeding.step_counter = 254;
    g.load_save(&SaveState::from_json(&g.to_save().to_json()).unwrap());
    assert!(!g.daycare_step_tick());
    assert_eq!(g.daycare_breeding.step_counter, 255);
    assert_eq!(g.party[0], bad);
    assert_eq!((g.party[1].egg_steps, g.party[1].friendship), (0, 0));
    assert!(g.party[1].is_egg);
    for _ in 0..255 {
        assert!(!g.daycare_step_tick());
    }
    assert_eq!(g.daycare_breeding.step_counter, 254);
    assert!(g.daycare_step_tick());
    hatch_until_animation(&mut g);
    assert!(g.party[0].is_bad_egg && g.party[0].is_egg);
    assert!(!g.party[1].is_egg);
    assert_eq!(g.vars.get("VAR_0x8004"), 1);
}
