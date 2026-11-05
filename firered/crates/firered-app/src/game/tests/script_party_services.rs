fn script_party_service_capture(g: &mut FireRedGame, name: &str) {
    let mut fb = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::BLACK,
    );
    let before = (
        g.party.clone(),
        g.rng.state(),
        g.rng.calls(),
        relearner_state(g),
    );
    g.draw(&mut fb);
    let pixels = fb.data.clone();
    g.draw(&mut fb);
    assert_eq!(fb.data, pixels);
    assert_eq!(
        (
            g.party.clone(),
            g.rng.state(),
            g.rng.calls(),
            relearner_state(g)
        ),
        before
    );
    if let Ok(dir) = std::env::var("FIRERED_SCRIPT_PARTY_CAPTURE") {
        fb.save_png(&std::path::Path::new(&dir).join(format!("{name}.png")))
            .unwrap();
    }
}

fn script_relearner_counter(level: u8, egg: bool) -> FireRedGame {
    let mut g = game_on("TwoIsland_House", 7, 6);
    g.party[0] = Mon::new(&g.pokedex, "CHARMANDER", level, &["SCRATCH", "GROWL"]);
    g.party[0].is_egg = egg;
    g.bag.add("BIG_MUSHROOM", 1);
    g.text_speed = 2;
    let npc = g
        .npcs
        .iter()
        .find(|n| n.script.ends_with("EventScript_MoveManiac"))
        .unwrap()
        .tile();
    g.actor.place(npc.0, npc.1 + 1, Direction::Up);
    field082_tap(&mut g, GbButton::A);
    field082_wait_choice(&mut g, "Move Maniac original-script permission");
    assert_eq!(
        g.script_run.as_ref().unwrap().label,
        "TwoIsland_House_EventScript_MoveManiac"
    );
    field082_tap(&mut g, GbButton::A);
    field029_drive_until(&mut g, "Move Maniac Party entry", |g| g.menu.is_some());
    pump_menu_entry(&mut g);
    assert_eq!(
        g.native_party_choose.as_ref().unwrap().debug()["purpose"],
        "Relearner"
    );
    g
}

fn relearner_state(g: &FireRedGame) -> serde_json::Value {
    g.native_move_relearner
        .as_ref()
        .map(|h| h.debug())
        .unwrap_or(serde_json::Value::Null)
}

fn relearner_until(g: &mut FireRedGame, label: &str, ready: impl Fn(&FireRedGame) -> bool) {
    for _ in 0..6000 {
        if ready(g) {
            return;
        }
        let state = relearner_state(g);
        assert!(
            state["error"].is_null()
                && g.legacy_field_text.fault.is_none()
                && g.native_script.error.is_none(),
            "{label}: {state}"
        );
        if state.is_null() {
            field029_text_step(g);
        } else if state["printer"]["waiting_new_ab"] == true
            || (state["scene"] == "Menu" && state["stage"] == 33)
        {
            field082_tap(g, GbButton::A);
        } else {
            g.update(&InputState::new());
        }
    }
    panic!("{label}: {}", relearner_state(g));
}

fn relearner_wait(g: &mut FireRedGame, stage: u8) {
    relearner_until(g, "Move Relearner original stage", |g| {
        let s = relearner_state(g);
        s["scene"] == "Menu" && s["stage"] == stage && s["ready"] == true
    });
}

fn relearner_prompt(g: &FireRedGame) -> String {
    let state = relearner_state(g);
    let raw = state["printer"]["raw"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b.as_u64().unwrap() as u8)
        .collect::<Vec<_>>();
    field082_decode(&raw).replace('\n', " ")
}

fn relearner_summary_ready(g: &FireRedGame) -> bool {
    g.menu.as_ref().is_some_and(|m| {
        m.summary_selection_setup.is_none()
            && m.summary_selection_return.is_none()
            && m.summary_selection_task
                .as_ref()
                .is_some_and(|t| t.input_ready())
            && !m.summary_palette_fade.as_ref().is_some_and(|f| f.active())
    })
}

#[test]
fn script_relearner_counter_returns_from_party_and_teaches_before_charging_a_mushroom() {
    let mut g = script_relearner_counter(20, false);
    let count = g.relearner_count(0);
    script_party_service_capture(&mut g, "relearner-picker");
    field082_tap(&mut g, GbButton::A);
    assert_eq!(g.vars.get("VAR_0x8004"), 0);
    assert_eq!(g.vars.get("VAR_0x8005"), count);
    assert_eq!(g.bag.count("BIG_MUSHROOM"), 1);
    let texts = field029_drive_until(&mut g, "Move Maniac scene entry", |g| {
        g.native_move_relearner.is_some()
    });
    assert!(texts.join(" ").contains("Which move"), "{texts:?}");
    relearner_wait(&mut g, 4);
    assert!(
        g.native_party_choose.is_none(),
        "the Party callback releases to the field script first"
    );
    let row = relearner_state(&g)["moves"]
        .as_array()
        .unwrap()
        .iter()
        .position(|m| m == "EMBER")
        .unwrap();
    for _ in 0..row {
        field082_tap(&mut g, GbButton::Down);
    }
    field082_tap(&mut g, GbButton::A);
    relearner_wait(&mut g, 9);
    assert_eq!(g.bag.count("BIG_MUSHROOM"), 1);
    script_party_service_capture(&mut g, "relearner-confirm");
    field082_tap(&mut g, GbButton::A);
    assert_eq!(
        g.vars.get("VAR_0x8004"),
        1,
        "GiveMoveToMon writes success now"
    );
    assert!(g.party[0].moves.iter().any(|m| m.0 == "EMBER"));
    relearner_wait(&mut g, 33);
    assert_eq!(
        g.bag.count("BIG_MUSHROOM"),
        1,
        "the field script is still stopped"
    );
    assert!(!g.sfx.fanfare_task_active());
    field082_tap(&mut g, GbButton::B);
    assert_eq!(
        relearner_state(&g)["stage"],
        33,
        "completion accepts only new A"
    );
    relearner_until(&mut g, "Move Maniac field return", |g| {
        g.native_move_relearner.is_none()
    });
    assert_eq!(
        g.bag.count("BIG_MUSHROOM"),
        1,
        "the return callback does not run bytecode immediately"
    );
    field082_finish(&mut g, "Move Maniac teaches and returns to mushroom script");
    assert!(g.party[0].moves.iter().any(|m| m.0 == "EMBER"));
    assert_eq!(g.bag.count("BIG_MUSHROOM"), 0);
    assert_eq!(g.fade_level, 0.0);
    script_party_service_capture(&mut g, "relearner-complete");
}

#[test]
fn script_relearner_counter_refuses_egg_and_no_moves_then_allows_cancelling_without_payment() {
    for (egg, expected) in [(true, "EGG"), (false, "move I can teach that POKéMON.")] {
        let mut g = script_relearner_counter(5, egg);
        let before = g.party.clone();
        field082_tap(&mut g, GbButton::A);
        assert_eq!(g.vars.get("VAR_0x8005"), 0);
        field029_wait_until(&mut g, "Move Maniac chosen mon field return", |g| {
            g.native_party_choose.is_none()
        });
        let texts = field029_drive_until(&mut g, "Move Maniac refusal reopens Party", |g| {
            g.menu.is_some()
        });
        let text = texts.join(" ");
        assert!(text.contains(expected), "{text}");
        pump_menu_entry(&mut g);
        field082_tap(&mut g, GbButton::B);
        assert_eq!(g.vars.get("VAR_0x8004"), 7);
        field082_finish(&mut g, "Move Maniac cancelled selection releases field");
        assert_eq!(g.bag.count("BIG_MUSHROOM"), 1);
        assert_eq!(g.party, before);
    }
}

#[test]
fn script_relearner_list_keeps_selection_and_obeys_original_button_priority() {
    let mut g = script_relearner_counter(50, false);
    field082_tap(&mut g, GbButton::A);
    relearner_wait(&mut g, 4);
    let rows = relearner_state(&g)["moves"].as_array().unwrap().len();
    assert!(rows > 7, "fixture must exercise scrolling");
    let party = g.party.clone();
    for _ in 0..6 {
        field082_tap(&mut g, GbButton::Down);
    }
    assert_eq!(relearner_state(&g)["selected"], 6);
    field082_tap(&mut g, GbButton::Start);
    assert_eq!(
        relearner_state(&g)["stage"],
        4,
        "START does not cancel the original list"
    );
    assert_eq!(relearner_state(&g)["selected"], 6);

    // ListMenu_ProcessInput and the caller both give A priority over B and
    // repeated directions: confirm the current row, without first moving.
    g.update(&InputState::new());
    let mut keys = InputState::new();
    for key in [GbButton::A, GbButton::B, GbButton::Down] {
        keys.press(key);
    }
    g.update(&keys);
    g.update(&InputState::new());
    relearner_wait(&mut g, 9);
    let state = relearner_state(&g);
    let expected = crate::battle::move_label(state["moves"][6].as_str().unwrap());
    assert_eq!(relearner_prompt(&g), format!("Teach {expected}?"));
    field082_tap(&mut g, GbButton::B);
    relearner_wait(&mut g, 4);
    assert_eq!(
        relearner_state(&g)["selected"],
        6,
        "NO keeps the list position"
    );
    script_party_service_capture(&mut g, "relearner-scrolled");

    field082_tap(&mut g, GbButton::B);
    relearner_wait(&mut g, 13);
    let name = g.party[0].display_name();
    assert_eq!(
        relearner_prompt(&g),
        format!("Give up trying to teach a new move to {name}?")
    );
    field082_tap(&mut g, GbButton::B);
    relearner_wait(&mut g, 4);
    assert_eq!(relearner_state(&g)["selected"], 6);
    assert_eq!(g.party, party);
    assert_eq!(g.bag.count("BIG_MUSHROOM"), 1);

    // ReadKeys repeats a held direction. ListMenu consumes that channel,
    // while START and the left/right shoulder buttons do not page the list.
    let mut held = InputState::new();
    held.press(GbButton::Down);
    for _ in 0..160 {
        g.update(&held);
    }
    assert_eq!(relearner_state(&g)["selected"], rows);
    g.update(&InputState::new());
    let position = (
        relearner_state(&g)["scroll"].clone(),
        relearner_state(&g)["row"].clone(),
    );
    for key in [GbButton::Left, GbButton::Right, GbButton::Start] {
        field082_tap(&mut g, key);
        assert_eq!(
            (
                relearner_state(&g)["scroll"].clone(),
                relearner_state(&g)["row"].clone()
            ),
            position
        );
        assert_eq!(relearner_state(&g)["stage"], 4);
    }
    script_party_service_capture(&mut g, "relearner-cancel-row");
}

#[test]
fn script_relearner_summary_cancel_restores_scrolled_list_without_teaching_or_payment() {
    let mut g = script_relearner_counter(100, false);
    g.party[0] = Mon::new(
        &g.pokedex,
        "CHARIZARD",
        100,
        &["SCRATCH", "GROWL", "EMBER", "METAL_CLAW"],
    );
    let before = g.party.clone();
    field082_tap(&mut g, GbButton::A);
    relearner_wait(&mut g, 4);
    let rows = relearner_state(&g)["moves"].as_array().unwrap().len();
    assert!(rows > 7);
    for _ in 0..6 {
        field082_tap(&mut g, GbButton::Down);
    }
    let position = (
        relearner_state(&g)["scroll"].clone(),
        relearner_state(&g)["row"].clone(),
    );
    assert!(position.0.as_u64().unwrap() > 0);
    field082_tap(&mut g, GbButton::A);
    relearner_wait(&mut g, 9);
    field082_tap(&mut g, GbButton::A);
    relearner_wait(&mut g, 18);
    assert!(relearner_prompt(&g).contains("can't learn more than four moves"));
    field082_tap(&mut g, GbButton::A);
    relearner_until(&mut g, "Move Maniac Summary entry", |g| {
        relearner_state(g)["scene"] == "Summary"
    });
    assert_eq!(
        g.menu.as_ref().unwrap().state,
        crate::battle::MenuState::Summary
    );
    field029_wait_until(&mut g, "Move Maniac Summary input", relearner_summary_ready);
    script_party_service_capture(&mut g, "relearner-summary");
    field082_tap(&mut g, GbButton::B);
    relearner_wait(&mut g, 26);
    assert!(relearner_prompt(&g).starts_with("Stop learning "));
    assert!(g.menu.is_none(), "Summary has released its retained menu");
    assert_eq!(
        (
            relearner_state(&g)["scroll"].clone(),
            relearner_state(&g)["row"].clone()
        ),
        position
    );
    script_party_service_capture(&mut g, "relearner-stop");
    field082_tap(&mut g, GbButton::A);
    relearner_wait(&mut g, 4);
    assert_eq!(relearner_state(&g)["selected"], 6);
    assert_eq!(
        (
            relearner_state(&g)["scroll"].clone(),
            relearner_state(&g)["row"].clone()
        ),
        position
    );
    assert_eq!(g.party, before);
    assert_eq!(g.bag.count("BIG_MUSHROOM"), 1);
    field082_tap(&mut g, GbButton::B);
    relearner_wait(&mut g, 13);
    field082_tap(&mut g, GbButton::A);
    relearner_until(&mut g, "Move Maniac selects another mon", |g| {
        g.native_party_choose.is_some()
    });
    assert_eq!(g.party, before);
    assert_eq!(g.bag.count("BIG_MUSHROOM"), 1);
}

#[test]
fn script_relearner_replacement_waits_for_summary_fade_and_raw_text_before_field_payment() {
    for slot in [0, 3] {
        let mut g = script_relearner_counter(20, false);
        g.party[0] = Mon::new(
            &g.pokedex,
            "CHARMANDER",
            20,
            &["GROWL", "EMBER", "SMOKESCREEN", "METAL_CLAW"],
        );
        g.party[0].pp_ups = [1, 2, 3, 1];
        for (i, mv) in g.party[0].moves.iter_mut().enumerate() {
            mv.1 = i as u8 + 1;
        }
        let before = g.party.clone();
        field082_tap(&mut g, GbButton::A);
        relearner_wait(&mut g, 4);
        assert_eq!(relearner_state(&g)["moves"][0], "SCRATCH");
        field082_tap(&mut g, GbButton::A);
        relearner_wait(&mut g, 9);
        field082_tap(&mut g, GbButton::A);
        relearner_wait(&mut g, 18);
        field082_tap(&mut g, GbButton::A);
        relearner_until(&mut g, "replacement Summary", relearner_summary_ready);
        for _ in 0..slot {
            field082_tap(&mut g, GbButton::Down);
        }
        g.update(&InputState::new());
        let mut a = InputState::new();
        a.press(GbButton::A);
        g.update(&a);
        assert_eq!(
            g.vars.get("VAR_0x8005"),
            slot as u16,
            "selection writes the answer immediately"
        );
        assert_eq!(
            relearner_state(&g)["scene"],
            "Summary",
            "selection does not retire Summary immediately"
        );
        assert_eq!(g.party, before);
        relearner_until(&mut g, "Summary return fade before overwrite", |g| {
            assert_eq!(
                g.party, before,
                "Summary and the resume fade cannot write moves"
            );
            assert_eq!(g.vars.get("VAR_0x8004"), 0);
            let s = relearner_state(g);
            s["scene"] == "Menu" && s["stage"] == 29 && s["fade_active"] == false
        });
        assert!(g.menu.is_none());
        g.update(&InputState::new());
        assert_eq!(relearner_state(&g)["stage"], 30);
        assert_eq!(g.vars.get("VAR_0x8004"), 1);
        let mut expected = before.clone();
        expected[0].moves[slot] = ("SCRATCH".into(), g.pokedex.move_("SCRATCH").unwrap().pp);
        expected[0].pp_ups[slot] = 0;
        assert_eq!(
            g.party, expected,
            "only the selected slot and its PP bonus change"
        );
        assert_eq!(relearner_state(&g)["text"], "gText_1_2_and_Poof");

        // Raw PAUSE/SE/paragraph controls run in the menu's printer. The
        // state machine is blocked until it completes, not a fixed timer.
        let fanfares = |g: &FireRedGame| {
            g.sfx
                .recent()
                .iter()
                .filter(|e| e.id == firered_data::sfx::MUS_LEVEL_UP)
                .count()
        };
        let prior = fanfares(&g);
        let mut saw_pause = false;
        for _ in 0..1000 {
            let s = relearner_state(&g);
            saw_pause |= s["printer"]["state"] == "Pause";
            if s["printer"]["waiting_new_ab"] == true {
                break;
            }
            assert_eq!(s["stage"], 30);
            g.update(&InputState::new());
        }
        assert!(saw_pause);
        assert_eq!(relearner_state(&g)["printer"]["waiting_new_ab"], true);
        assert_eq!(relearner_state(&g)["printer"]["glyph_font"], 3);
        assert_eq!(
            g.sfx
                .recent()
                .iter()
                .filter(|e| e.name == "SE_BALL_BOUNCE_1")
                .count(),
            1
        );
        for _ in 0..40 {
            g.update(&InputState::new());
        }
        assert_eq!(relearner_state(&g)["stage"], 30);
        assert_eq!(fanfares(&g), prior);
        script_party_service_capture(&mut g, &format!("relearner-poof-slot-{slot}"));
        field082_tap(&mut g, GbButton::A);
        relearner_until(&mut g, "forgotten and learned message", |g| {
            relearner_state(g)["stage"] == 31
        });
        assert_eq!(fanfares(&g), prior + 1, "state30 starts the source fanfare");
        relearner_wait(&mut g, 33);
        assert_eq!(
            fanfares(&g),
            prior + 2,
            "state31 starts it again after the printed message"
        );
        assert!(!g.sfx.fanfare_task_active());
        assert_eq!(g.party, expected);
        assert_eq!(g.bag.count("BIG_MUSHROOM"), 1);
        script_party_service_capture(&mut g, &format!("relearner-learned-slot-{slot}"));
        relearner_until(&mut g, "replacement field return", |g| {
            g.native_move_relearner.is_none()
        });
        assert_eq!(g.bag.count("BIG_MUSHROOM"), 1);
        field082_finish(&mut g, "replacement original payment script");
        assert_eq!(g.party, expected);
        assert_eq!(g.bag.count("BIG_MUSHROOM"), 0);
    }
}

#[test]
fn script_relearner_entry_retains_field_tasks_until_fade_and_does_not_reuse_held_a() {
    use crate::field_tasks::Function;
    let mut g = script_relearner_counter(20, false);
    field082_tap(&mut g, GbButton::A);
    field029_drive_until(&mut g, "Move Relearner field entry", |g| {
        g.native_move_relearner.is_some()
    });
    assert_eq!(relearner_state(&g)["scene"], "FieldEntry");
    let task = g
        .native_field_tasks
        .pool
        .slots
        .iter()
        .position(|t| t.active && t.function == Function::InitMoveRelearner)
        .unwrap();
    assert_eq!(g.native_field_tasks.pool.slots[task].priority, 10);
    let wing = usize::from(g.native_field_tasks.pool.create(Function::WingFlapSound, 8));
    // The observer task reads VAR8005 as its repeat interval. Keep it outside
    // this fade's duration; the relearner only uses this var after Summary.
    g.vars.set("VAR_0x8005", 0x7fff);
    let party = g.party.clone();
    let mut split_banks = false;
    let mut held = InputState::new();
    held.press(GbButton::A);
    for _ in 0..100 {
        let s = relearner_state(&g);
        if s["scene"] != "FieldEntry" {
            break;
        }
        assert!(g.menu.is_none());
        let ticks = g.native_field_tasks.pool.slots[wing].data[1];
        split_banks |= s["cpu_fade"][0] != s["cpu_fade"][1];
        if s["visible_fade"][0] == 8 {
            script_party_service_capture(&mut g, "relearner-field-entry");
        }
        g.update(&held);
        assert_eq!(
            g.native_field_tasks.pool.slots[wing].data[1],
            ticks + 1,
            "changing the next callback does not skip this field tail"
        );
        if s["fade_active"] == true {
            assert_eq!(relearner_state(&g)["scene"], "FieldEntry");
            assert_eq!(
                relearner_state(&g)["visible_fade"],
                s["cpu_fade"],
                "VBlank publishes the preceding callback's palette"
            );
        }
    }
    assert!(split_banks);
    assert_eq!(relearner_state(&g)["scene"], "Init");
    assert_eq!(
        relearner_state(&g)["sprite_counter"],
        0,
        "the new main callback has not run yet"
    );
    assert!(!g.native_field_tasks.pool.slots[task].active);
    for _ in 0..200 {
        g.update(&held);
    }
    assert_eq!(
        relearner_state(&g)["stage"],
        4,
        "held entry A cannot choose a move"
    );
    assert_eq!(relearner_state(&g)["ready"], true);
    assert_eq!(g.party, party);
    assert_eq!(g.bag.count("BIG_MUSHROOM"), 1);
    assert!(
        !g.native_field_tasks.pool.slots[wing].active,
        "Init resets the departed field tasks"
    );
    script_party_service_capture(&mut g, "relearner-list-held-entry");
}
