fn daycare_counter() -> FireRedGame {
    let mut g = game_on("Route5_PokemonDayCare", 4, 5);
    g.text_speed = 2;
    g.party.push(Mon::new(&g.pokedex, "PIDGEY", 8, &["TACKLE"]));
    step(&mut g, GbButton::Up, STEP);
    g
}

fn daycare_open_picker(g: &mut FireRedGame) {
    field082_tap(g, GbButton::A);
    field082_wait_choice(g, "Day-Care deposit offer");
    assert!(field082_text_now(g)
        .unwrap()
        .contains("Would you like me to raise"));
    field082_tap(g, GbButton::A);
    daycare_wait_picker(g, "Which POKéMON should I raise");
}

fn daycare_wait_picker(g: &mut FireRedGame, question: &str) {
    let mut saw_which = false;
    for _ in 0..4000 {
        saw_which |= field082_text_now(g).is_some_and(|s| s.contains(question));
        if g.menu.is_some() {
            break;
        }
        field082_text_step(g);
    }
    assert!(
        saw_which,
        "the original pick line must precede the party page"
    );
    assert!(
        g.menu.is_some(),
        "ChooseSendDaycareMon opens the party page"
    );
    for _ in 0..1000 {
        if g.native_party_choose.as_ref().is_some_and(|h| h.debug()["ready"] == true) { return; }
        g.update(&InputState::new());
    }
    panic!("Day-Care native party loader did not finish");
}

#[test]
fn daycare_store_answers_on_selection_before_closing_party() {
    let mut g = daycare_counter();
    daycare_open_picker(&mut g);
    field082_tap(&mut g, GbButton::A);
    g.vars.set("VAR_0x8004", 0xbeef);
    let party = g.party.clone();
    field082_tap(&mut g, GbButton::A);
    assert_eq!(g.vars.get("VAR_0x8004"), 0, "CursorCB_Store writes the slot before its fade");
    assert_eq!(g.party, party, "StorePokemonInDaycare still belongs to the later field script");
    assert!(g.daycare.is_none());
    assert!(g.menu.is_some());
}

#[test]
fn route5_daycare_runs_from_the_corpus() {
    let mut g = daycare_counter();
    let lead = g.party[0].clone();
    daycare_open_picker(&mut g);
    field082_tap(&mut g, GbButton::A);
    assert_eq!(g.native_party_choose.as_ref().unwrap().debug()["actions"], serde_json::json!(["STORE", "SUMMARY", "CANCEL"]));
    assert!(g.daycare.is_none());
    daycare_capture(&mut g, "store-menu");
    field082_tap(&mut g, GbButton::A);
    assert!(
        g.menu.is_some() && g.daycare.is_none(),
        "STORE waits for the actual exit fade"
    );
    field082_finish(&mut g, "Day-Care selected mon deposit");
    assert_eq!(g.party.len(), 1);
    let slot = g.daycare.as_ref().expect("the selected mon was boarded");
    assert_eq!(
        (slot.mon.species.as_str(), slot.mon.nickname.as_str()),
        (lead.species.as_str(), lead.nickname.as_str())
    );
    assert_eq!(slot.steps, 0);
    assert_eq!(g.game_stats.get("GAME_STAT_USED_DAYCARE"), 1);
    assert!(g.daycare_four_island.is_none());
    assert_eq!(
        g.fade_level, 0.0,
        "the script's FADE_TO_BLACK must not survive the party return"
    );

    // Load a later visit checkpoint: no party stats or outcomes change during
    // the interaction. Physical step accumulation has an independent test.
    let mut saved = g.to_save();
    saved.daycare.as_mut().unwrap().steps = 5000;
    g.load_save(&SaveState::from_json(&saved.to_json()).unwrap());
    let levels = g.daycare_levels_gained(g.daycare.as_ref().unwrap());
    let fee = 100 + 100 * levels;
    assert!(levels > 0);
    let money = g.money;
    field082_tap(&mut g, GbButton::A);
    let mut texts = Vec::new();
    for _ in 0..4000 {
        if let Some(text) = field082_text_now(&g) {
            texts.push(text);
        }
        if field082_choice_ready(&g) {
            break;
        }
        field082_text_step(&mut g);
    }
    assert!(field082_choice_ready(&g));
    assert!(
        texts
            .iter()
            .any(|t| t.contains(&format!("grown by {levels}"))),
        "{texts:?}"
    );
    assert!(
        texts
            .iter()
            .any(|t| t.contains(&format!("You owe me ¥{fee}"))),
        "{texts:?}"
    );
    daycare_capture(&mut g, "pickup-fee");
    field082_tap(&mut g, GbButton::A);
    field082_finish(&mut g, "Day-Care paid pickup");
    assert!(g.daycare.is_none());
    assert_eq!(g.party.len(), 2);
    assert_eq!(g.party.last().unwrap().level, lead.level + levels as u8);
    assert_eq!(g.money, money - fee);
    assert!(g.money_box.is_none());
    daycare_capture(&mut g, "pickup-complete");
}

fn daycare_capture(g: &mut FireRedGame, name: &str) {
    let mut fb = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::BLACK,
    );
    let before = (
        g.rng.state(),
        g.rng.calls(),
        g.money,
        g.party.clone(),
        g.daycare.clone(),
    );
    g.draw(&mut fb);
    let pixels = fb.data.clone();
    g.draw(&mut fb);
    assert!(fb.data == pixels, "drawing cannot advance Day-Care");
    assert_eq!(
        before,
        (
            g.rng.state(),
            g.rng.calls(),
            g.money,
            g.party.clone(),
            g.daycare.clone()
        )
    );
    if let Ok(dir) = std::env::var("FIRERED_DAYCARE_CAPTURE") {
        fb.save_png(&std::path::Path::new(&dir).join(format!("{name}.png")))
            .unwrap();
    }
}

#[test]
fn daycare_egg_has_summary_only_and_cancel_returns_to_the_counter() {
    let mut g = daycare_counter();
    let mut egg = Mon::new(&g.pokedex, "RATTATA", 5, &["TACKLE"]);
    egg.is_egg = true;
    g.party.insert(0, egg);
    let party = g.party.clone();
    daycare_open_picker(&mut g);
    field082_tap(&mut g, GbButton::A);
    assert_eq!(g.native_party_choose.as_ref().unwrap().debug()["actions"], serde_json::json!(["SUMMARY", "CANCEL"]));
    daycare_capture(&mut g, "egg-menu");
    field082_tap(&mut g, GbButton::A);
    for _ in 0..4000 {
        if g.menu.as_ref().is_some_and(|m| {
            m.state == crate::battle::MenuState::Summary && m.field_summary_flow.is_none()
        }) {
            break;
        }
        g.update(&InputState::new());
    }
    assert_eq!(
        g.menu.as_ref().unwrap().state,
        crate::battle::MenuState::Summary
    );
    field082_tap(&mut g, GbButton::B);
    for _ in 0..4000 {
        if g.native_party_choose.as_ref().is_some_and(|h| {
            let state = h.debug(); state["scene"] == "Party" && state["task"] == "Actions" && state["ready"] == true
        }) {
            break;
        }
        g.update(&InputState::new());
    }
    let chooser = g.native_party_choose.as_ref().unwrap().debug();
    assert_eq!(chooser["purpose"], "Daycare");
    assert_eq!(chooser["actions"], serde_json::json!(["SUMMARY", "CANCEL"]));
    field082_tap(&mut g, GbButton::B);
    assert_eq!(
        g.menu.as_ref().unwrap().state,
        crate::battle::MenuState::Party
    );
    // START is ignored in DAYCARE. UP from the lead reaches CANCEL.
    field082_tap(&mut g, GbButton::Start);
    assert_eq!(g.menu.as_ref().unwrap().party_cursor, 0);
    field082_tap(&mut g, GbButton::Up);
    assert_eq!(g.menu.as_ref().unwrap().party_cursor, 7);
    field082_tap(&mut g, GbButton::A);
    let text = field082_finish(&mut g, "cancel Day-Care party selection").join(" ");
    assert!(text.contains("anytime"), "{text}");
    assert_eq!(g.party, party);
    assert!(g.daycare.is_none());
    assert_eq!(g.game_stats.get("GAME_STAT_USED_DAYCARE"), 0);
    assert_eq!(g.vars.get("VAR_0x8004"), 7, "original SLOT_CANCEL");
    assert_eq!(g.fade_level, 0.0);
}

#[test]
fn daycare_original_deposit_guards_keep_a_battler_and_allow_declining() {
    for case in ["decline", "one", "last_alive"] {
        let mut g = daycare_counter();
        if case == "one" {
            g.party.pop();
        }
        if case == "last_alive" {
            g.party[1].hp = 0;
        }
        let party = g.party.clone();
        if case == "last_alive" {
            daycare_open_picker(&mut g);
            field082_tap(&mut g, GbButton::A);
            field082_tap(&mut g, GbButton::A);
        } else {
            field082_tap(&mut g, GbButton::A);
            field082_wait_choice(&mut g, "Day-Care deposit guard offer");
            field082_tap(
                &mut g,
                if case == "decline" {
                    GbButton::B
                } else {
                    GbButton::A
                },
            );
        }
        let text = field082_finish(&mut g, case).join(" ");
        let expected = match case {
            "one" => "only have one",
            "last_alive" => "what will you battle with",
            _ => "Come again",
        };
        assert!(text.contains(expected), "{case}: {text}");
        assert_eq!(g.party, party, "{case}");
        assert!(g.daycare.is_none());
        assert_eq!(g.game_stats.get("GAME_STAT_USED_DAYCARE"), 0);
        assert!(g.money_box.is_none());
    }
}

#[test]
fn daycare_original_pickup_guards_do_not_charge_or_lose_the_boarded_mon() {
    for case in ["decline", "full", "poor"] {
        let mut g = daycare_counter();
        g.daycare = Some(firered_data::DaycareSlot::store(
            Mon::new(&g.pokedex, "ODDISH", 12, &["ABSORB"]),
            &g.pokedex,
        ));
        if case == "full" {
            while g.party.len() < 6 {
                g.party.push(g.party[0].clone());
            }
        }
        if case == "poor" {
            g.money = 99;
        }
        let before = (g.party.clone(), g.daycare.clone(), g.money);
        field082_tap(&mut g, GbButton::A);
        field082_wait_choice(&mut g, "Day-Care pickup guard offer");
        assert!(field082_text_now(&g).unwrap().contains("¥100"));
        field082_tap(
            &mut g,
            if case == "decline" {
                GbButton::B
            } else {
                GbButton::A
            },
        );
        let text = field082_finish(&mut g, case).join(" ");
        let expected = match case {
            "full" => "no room",
            "poor" => "enough money",
            _ => "anytime",
        };
        assert!(text.contains(expected), "{case}: {text}");
        assert_eq!((g.party.clone(), g.daycare.clone(), g.money), before);
        assert!(g.money_box.is_none());
    }
}

#[test]
fn daycare_locations_and_all_three_step_counters_stay_independent_after_continue() {
    let mut g = daycare_counter();
    g.vars.set("VAR_0x8004", 0);
    g.value_special("PutMonInRoute5Daycare");
    let route5 = g.daycare.clone().unwrap();
    assert_eq!(g.value_special("GetDaycareState"), Some(0));
    g.party
        .push(Mon::new(&g.pokedex, "ODDISH", 12, &["ABSORB"]));
    g.vars.set("VAR_0x8004", 1);
    g.value_special("StoreSelectedPokemonInDaycare");
    g.party
        .push(Mon::new(&g.pokedex, "PARAS", 15, &["SCRATCH"]));
    g.value_special("StoreSelectedPokemonInDaycare");
    assert_eq!(g.value_special("GetDaycareState"), Some(3));
    assert_eq!(g.value_special("IsThereMonInRoute5Daycare"), Some(1));
    assert_eq!(g.daycare, Some(route5));

    let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
    g.load_save(&saved);
    step(&mut g, GbButton::Down, STEP);
    assert_eq!(g.actor.tile(), (4, 6));
    for slot in [&g.daycare, &g.daycare_four_island, &g.daycare2] {
        assert_eq!(slot.as_ref().unwrap().steps, 1);
    }
    let route5 = g.daycare.clone();
    g.vars.set("VAR_0x8004", 0);
    let species = g.value_special("TakePokemonFromDaycare").unwrap();
    assert_eq!(Some(species), g.pokedex.native_species_id("ODDISH"));
    assert_eq!(g.daycare, route5);
    assert_eq!(g.daycare_four_island.as_ref().unwrap().mon.species, "PARAS");
    assert!(g.daycare2.is_none());
    g.value_special("TakePokemonFromRoute5Daycare");
    assert!(g.daycare.is_none());
    assert_eq!(g.daycare_four_island.as_ref().unwrap().mon.species, "PARAS");
}

#[test]
fn daycare_unpaid_fallback_does_not_commit_gained_exp() {
    let mut g = daycare_counter();
    g.daycare = Some(firered_data::DaycareSlot {
        mail: None,
        mon: g.party.remove(0),
        steps: 5000,
    });
    let boarded = g.daycare.clone();
    g.money = 0;
    for _ in 0..2 {
        g.daycare_interact();
        assert_eq!(g.daycare, boarded);
        assert_eq!(g.money, 0);
        assert_eq!(g.party.len(), 1);
    }
}

#[test]
fn four_island_daycare_boards_two_selected_mons_through_the_original_script() {
    let mut g = game_on("FourIsland_PokemonDayCare", 2, 3);
    g.text_speed = 2;
    g.party
        .push(Mon::new(&g.pokedex, "RATTATA", 20, &["TACKLE"]));
    g.party.push(Mon::new(&g.pokedex, "PIDGEY", 8, &["TACKLE"]));
    g.daycare = Some(firered_data::DaycareSlot {
        mail: None,
        mon: Mon::new(&g.pokedex, "ODDISH", 12, &["ABSORB"]),
        steps: 1234,
    });
    step(&mut g, GbButton::Up, STEP);
    let route5 = g.daycare.clone();
    let first = g.party[1].clone();
    let second = g.party[0].clone();
    let remaining = g.party[2].clone();
    field082_tap(&mut g, GbButton::A);
    field082_wait_choice(&mut g, "Four Island first deposit offer");
    assert!(field082_text_now(&g)
        .unwrap()
        .contains("Would you like us to raise"));
    field082_tap(&mut g, GbButton::A);
    daycare_wait_picker(&mut g, "Which POKéMON should we raise");
    field082_tap(&mut g, GbButton::Down);
    field082_tap(&mut g, GbButton::A);
    field082_tap(&mut g, GbButton::A);
    field082_wait_choice(&mut g, "Four Island offers a second deposit");
    let offer = field082_text_now(&g).unwrap();
    assert!(
        offer
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .contains("Would you like us to raise one more POKéMON for you?"),
        "{offer}"
    );
    assert_eq!(g.daycare_four_island.as_ref().unwrap().mon, first);
    assert!(g.daycare2.is_none());
    assert_eq!(g.daycare, route5);
    assert_eq!(g.party.len(), 2);
    assert_eq!(g.game_stats.get("GAME_STAT_USED_DAYCARE"), 1);
    assert_eq!(g.fade_level, 0.0);

    field082_tap(&mut g, GbButton::A);
    daycare_wait_picker(&mut g, "Which POKéMON should we raise");
    field082_tap(&mut g, GbButton::A);
    field082_tap(&mut g, GbButton::A);
    field082_finish(&mut g, "Four Island completes the second deposit");
    assert_eq!(g.daycare_four_island.as_ref().unwrap().mon, first);
    assert_eq!(g.daycare2.as_ref().unwrap().mon, second);
    assert_eq!(g.daycare, route5);
    assert_eq!(g.party, vec![remaining]);
    assert_eq!(g.game_stats.get("GAME_STAT_USED_DAYCARE"), 2);
    assert_eq!(g.fade_level, 0.0);
}

#[test]
fn four_island_counter_level_menu_picks_and_charges() {
    let mut g = game_on("FourIsland_PokemonDayCare", 2, 3);
    g.text_speed = 2;
    g.daycare = Some(firered_data::DaycareSlot::store(
        Mon::new(&g.pokedex, "ODDISH", 12, &["ABSORB"]),
        &g.pokedex,
    ));
    let route5 = g.daycare.clone();
    let mut first = Mon::new(&g.pokedex, "RATTATA", 20, &["TACKLE"]);
    first.nickname = "FIRST".into();
    let mut second = first.clone();
    second.nickname = "SECOND".into();
    g.daycare_four_island = Some(firered_data::DaycareSlot {
        mail: None,
        mon: first,
        steps: 3000,
    });
    g.daycare2 = Some(firered_data::DaycareSlot {
        mail: None,
        mon: second,
        steps: 0,
    });
    let levels = g
        .daycare_four_island
        .as_ref()
        .unwrap()
        .levels_gained(&g.pokedex);
    let fee = g.daycare_four_island.as_ref().unwrap().cost(&g.pokedex);
    let money = g.money;
    step(&mut g, GbButton::Up, STEP);
    field082_tap(&mut g, GbButton::A);
    field082_wait_choice(&mut g, "Four Island retrieve offer");
    assert!(field082_text_now(&g)
        .unwrap()
        .contains("take your POKéMON back"));
    field082_tap(&mut g, GbButton::A);
    for _ in 0..4000 {
        if g.script_overlay_kind() == Some("daycare_level") {
            break;
        }
        field082_text_step(&mut g);
    }
    assert_eq!(g.script_overlay_kind(), Some("daycare_level"));
    field082_tap(&mut g, GbButton::A);
    field082_wait_choice(&mut g, "Four Island cost prompt");
    assert!(field082_text_now(&g)
        .unwrap()
        .contains(&format!("cost ¥{fee}")));
    field082_tap(&mut g, GbButton::A);
    field082_wait_choice(&mut g, "Four Island offers the other mon");
    assert!(field082_text_now(&g)
        .unwrap()
        .contains("take back the other one"));
    assert!(g.daycare2.is_none());
    assert_eq!(
        g.daycare_four_island.as_ref().unwrap().mon.nickname,
        "SECOND"
    );
    assert_eq!(g.party.len(), 2);
    assert_eq!(g.party.last().unwrap().nickname, "FIRST");
    assert_eq!(g.party.last().unwrap().level, 20 + levels);
    assert_eq!(g.money, money - fee);
    assert_eq!(g.daycare, route5);
    field082_tap(&mut g, GbButton::B);
    field082_finish(&mut g, "Four Island declines other pickup");
}

#[test]
fn daycare_level_menu_start_does_not_cancel_the_original_list() {
    let mut g = game_on("FourIsland_PokemonDayCare", 2, 3);
    let mon = Mon::new(&g.pokedex, "RATTATA", 20, &["TACKLE"]);
    g.daycare_four_island = Some(firered_data::DaycareSlot::store(mon.clone(), &g.pokedex));
    g.daycare2 = Some(firered_data::DaycareSlot::store(mon, &g.pokedex));
    let mut run = ScriptRun {
        ram: Default::default(), engine: ScriptEngine::Legacy,
        label: String::new(), owner: None, frames: Vec::new(),
        last_trainer: None, text_pointer: None, wait: ScriptWait::None, delay: 0,
    };
    g.execute_special_command(&mut run, &["ShowDaycareLevelMenu"]);
    field082_tap(&mut g, GbButton::Start);
    assert_eq!(g.script_overlay_kind(), Some("daycare_level"), "ListMenu_ProcessInput ignores START");
}

#[test]
fn four_island_daycare_second_pick_and_cancellations_follow_the_real_script() {
    for action in ["second", "cancel", "exit", "decline_fee", "short_money"] {
        let mut g = game_on("FourIsland_PokemonDayCare", 2, 3);
        g.text_speed = 2;
        for (index, name) in ["FIRST", "SECOND"].into_iter().enumerate() {
            let mut mon = Mon::new(&g.pokedex, "RATTATA", 20, &["TACKLE"]);
            mon.nickname = name.into();
            mon.personality = if index == 0 { 255 } else { 0 };
            let mut slot = firered_data::DaycareSlot::store(mon, &g.pokedex);
            slot.steps = if index == 0 { 0 } else { 3000 };
            if index == 0 { g.daycare_four_island = Some(slot); } else { g.daycare2 = Some(slot); }
        }
        g.money = if action == "short_money" { 0 } else { 10_000 };
        step(&mut g, GbButton::Up, STEP);
        field082_tap(&mut g, GbButton::A);
        field082_wait_choice(&mut g, "Four Island retrieve offer");
        field082_tap(&mut g, GbButton::A);
        for _ in 0..4000 {
            if g.script_overlay_kind() == Some("daycare_level") { break; }
            field082_text_step(&mut g);
        }
        assert_eq!(g.script_overlay_kind(), Some("daycare_level"), "{action}");
        let before = (g.party.clone(), g.money, g.daycare_four_island.clone(), g.daycare2.clone());
        let slot = g.daycare2.as_ref().unwrap();
        let (fee, level) = (slot.cost(&g.pokedex), slot.level_after_steps(&g.pokedex));
        if action == "cancel" {
            field082_tap(&mut g, GbButton::B);
        } else {
            field082_tap(&mut g, GbButton::Down);
            if action == "exit" { field082_tap(&mut g, GbButton::Down); }
            if action == "second" {
                if let Ok(dir) = std::env::var("FIRERED_DAYCARE_MENU_CAPTURE") {
                    let mut fb = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160), Rgba::BLACK);
                    g.draw(&mut fb);
                    fb.save_png(&std::path::Path::new(&dir).join("counter-second.png")).unwrap();
                }
            }
            field082_tap(&mut g, GbButton::A);
        }
        if !matches!(action, "cancel" | "exit") {
            field082_wait_choice(&mut g, "Four Island selected mon's fee");
            assert!(field082_text_now(&g).unwrap().contains(&format!("cost ¥{fee}")), "{action}");
            assert_eq!((g.party.clone(), g.money, g.daycare_four_island.clone(), g.daycare2.clone()), before,
                "selection only quotes a fee");
            field082_tap(&mut g, if action == "decline_fee" { GbButton::B } else { GbButton::A });
        }
        if action == "second" {
            field082_wait_choice(&mut g, "Four Island offers the first mon");
            assert_eq!(g.party.last().unwrap().nickname, "SECOND");
            assert_eq!(g.party.last().unwrap().level, level);
            assert_eq!(g.party.len(), before.0.len() + 1);
            assert_eq!(g.money, before.1 - fee);
            assert_eq!(g.daycare_four_island, before.2);
            assert!(g.daycare2.is_none());
            field082_tap(&mut g, GbButton::B);
        }
        let texts = field082_finish(&mut g, action);
        if action != "second" {
            assert_eq!((g.party.clone(), g.money, g.daycare_four_island.clone(), g.daycare2.clone()), before, "{action}");
        }
        if action == "short_money" {
            assert!(texts.iter().any(|t| t.contains("money")));
        }
        assert_eq!(g.script_overlay_kind(), None);
    }
}

/// The Four Island man's own script (M769): the breeding roll's egg waits
/// at the counter (`TriggerPendingDaycareEgg`) and he hands it over on YES
/// (`GiveEggFromDaycare`); the pair boarded, his next line is the
/// compatibility the score picks (`SetDaycareCompatibilityString` +
/// `ShowFieldMessageStringVar4`).
#[test]
fn four_island_daycare_man_hands_over_the_egg() {
    let mut g = game_on("FourIsland", 16, 14);
    // This counter visit follows the harbor's first-arrival rival scene.
    g.vars.set("VAR_MAP_SCENE_FOUR_ISLAND", 1);
    g.set_flag("FLAG_HIDE_FOUR_ISLAND_RIVAL");
    let mut a = firered_data::Mon::new(&g.pokedex, "RATTATA", 20, &["TACKLE"]);
    a.apply_personality(0, &g.pokedex);
    let mut b = firered_data::Mon::new(&g.pokedex, "RATTATA", 20, &["TACKLE"]);
    b.apply_personality(255, &g.pokedex);
    b.ot_id = 2; // another trainer's mon → the best score (70)
    g.daycare_four_island = Some(firered_data::DaycareSlot {
        mail: None,
        mon: a,
        steps: 0,
    });
    g.daycare2 = Some(firered_data::DaycareSlot {
        mail: None,
        mon: b,
        steps: 0,
    });
    // A pre-generated pending egg from an older save remains receivable.
    let mut held = firered_data::Mon::new(&g.pokedex, "RATTATA", 5, &["TACKLE"]);
    held.is_egg = true;
    held.egg_steps = 20;
    g.daycare_egg = Some(held);
    g.set_flag("FLAG_PENDING_DAYCARE_EGG");
    assert_eq!(g.value_special("GetDaycareState"), Some(1), "EGG_WAITING");

    step(&mut g, GbButton::Up, STEP);
    field082_tap(&mut g, GbButton::A);
    field082_wait_choice(&mut g, "Four Island egg offer");
    assert!(field082_text_now(&g).unwrap().contains("had an EGG"));
    field082_tap(&mut g, GbButton::A);
    let seen = field082_finish(&mut g, "Four Island receives egg");
    assert!(g.daycare_egg.is_none(), "handed over: {seen:?}");
    assert!(!g.has_flag("FLAG_PENDING_DAYCARE_EGG"));
    assert!(g.party.iter().any(|m| m.is_egg));
    field082_tap(&mut g, GbButton::A);
    let text = field082_finish(&mut g, "Four Island pair compatibility").join(" ");
    assert!(text.contains("are doing fine"), "{text}");
    assert!(
        text.split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .contains("get along very well"),
        "{text}"
    );
}
