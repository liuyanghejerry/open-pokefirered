fn move_deleter_summary() -> FireRedGame {
    let mut g = game_on("FuchsiaCity_House3", 3, 4);
    g.party[0] = Mon::new(
        &g.pokedex,
        "CHARMANDER",
        20,
        &["CUT", "GROWL", "EMBER", "METAL_CLAW"],
    );
    g.party[0].pp_ups = [1, 2, 3, 1];
    g.text_speed = 2;
    let npc = g
        .npcs
        .iter()
        .find(|n| n.script.ends_with("EventScript_MoveDeleter"))
        .unwrap()
        .tile();
    g.teleport(npc.0, npc.1 + 1);
    g.set_player_facing(Direction::Up);
    field082_tap(&mut g, GbButton::A);
    field082_wait_choice(&mut g, "Move Deleter permission");
    assert_eq!(
        g.script_run.as_ref().unwrap().label,
        "FuchsiaCity_House3_EventScript_MoveDeleter"
    );
    field082_tap(&mut g, GbButton::A);
    field029_drive_until(&mut g, "Move Deleter Party", |g| g.menu.is_some());
    pump_menu_entry(&mut g);
    field082_tap(&mut g, GbButton::A);
    field029_drive_until(&mut g, "Move Deleter Summary", |g| {
        g.menu.as_ref().is_some_and(|m| m.move_select.is_some())
    });
    field029_wait_until(
        &mut g,
        "Move Deleter Summary input",
        relearner_summary_ready,
    );
    g
}

#[test]
fn move_deleter_summary_latches_answer_before_exit_without_forgetting() {
    let mut g = move_deleter_summary();
    let party = g.party.clone();
    for _ in 0..2 {
        field082_tap(&mut g, GbButton::Down);
    }
    g.update(&InputState::new());
    let mut a = InputState::new();
    a.press(GbButton::A);
    g.update(&a);
    assert_eq!(
        g.vars.get("VAR_0x8005"),
        2,
        "Summary writes the chosen slot on acceptance, before its fade or field return"
    );
    assert!(g
        .menu
        .as_ref()
        .unwrap()
        .summary_selection_latched_answer()
        .is_some());
    assert_eq!(
        g.party, party,
        "only the later field confirmation can delete a move"
    );
}

fn move_deleter_state(g: &FireRedGame) -> serde_json::Value {
    g.native_move_deleter
        .as_ref()
        .map(|h| h.debug())
        .unwrap_or(serde_json::Value::Null)
}

fn move_deleter_capture(g: &mut FireRedGame, name: &str) {
    let state = move_deleter_state(g);
    script_party_service_capture(g, name);
    assert_eq!(
        move_deleter_state(g),
        state,
        "drawing cannot advance the saved return callback"
    );
}

#[test]
fn move_deleter_returns_through_field_before_confirming_and_can_delete_hms() {
    for confirm in [false, true] {
        let mut g = move_deleter_summary();
        let before = g.party.clone();
        move_deleter_capture(&mut g, "deleter-hm-summary");
        field082_tap(&mut g, GbButton::A); // CUT is legal in ForgetMove mode.
        assert_eq!(g.vars.get("VAR_0x8005"), 0);
        field029_wait_until(&mut g, "Move Deleter saved callback", |g| {
            move_deleter_state(g)["scene"] == "FieldReturn"
        });
        assert_eq!(
            move_deleter_state(&g)["field_return"]["stage"],
            0,
            "CB2_ReturnToField only installs the local callback"
        );
        assert!(g.menu.is_none());
        let mut stages = Vec::new();
        let mut saw_fade = false;
        for _ in 0..200 {
            let state = move_deleter_state(&g);
            if state.is_null() {
                break;
            }
            let r = &state["field_return"];
            stages.push(r["stage"].as_u64().unwrap());
            assert_eq!(g.party, before, "Summary never deletes a move");
            if r["palette_active"] == true {
                saw_fade = true;
                assert_eq!(
                    g.native_field_message.debug()["box_type"],
                    0,
                    "the pending fadescreen cannot print confirmation during return fade"
                );
            }
            if r["visible"][0] == 8 {
                move_deleter_capture(&mut g, "deleter-field-fade");
            }
            g.update(&InputState::new());
        }
        assert!(g.native_move_deleter.is_none());
        assert!(saw_fade);
        assert_eq!(&stages[..5], &[0, 1, 2, 3, 4]);
        assert_eq!(g.party, before);
        field082_wait_choice(&mut g, "Move Deleter original confirmation");
        assert!(field082_registered_text(&g).unwrap().contains("CUT"));
        assert!(!g.sfx.recent().iter().any(|e| e.name == "MUS_MOVE_DELETED"));
        move_deleter_capture(&mut g, "deleter-field-confirm");
        field082_tap(&mut g, if confirm { GbButton::A } else { GbButton::B });
        field082_finish(&mut g, "Move Deleter original result script");
        if confirm {
            assert_eq!(g.party[0].moves, before[0].moves[1..]);
            assert_eq!(g.party[0].pp_ups, [2, 3, 1, 0]);
            assert_eq!(
                g.sfx
                    .recent()
                    .iter()
                    .filter(|e| e.name == "MUS_MOVE_DELETED")
                    .count(),
                1
            );
        } else {
            assert_eq!(g.party, before);
            assert!(!g.sfx.recent().iter().any(|e| e.name == "MUS_MOVE_DELETED"));
        }
        assert!(!g.script_lock);
        assert!(g.script_overlay.is_none());
        assert!(g.script_gaps.is_empty());
    }
}

#[test]
fn move_deleter_cancel_latches_four_and_reopens_original_party_after_field_return() {
    for cancel_row in [false, true] {
        let mut g = move_deleter_summary();
        let before = g.party.clone();
        if cancel_row {
            for _ in 0..4 {
                field082_tap(&mut g, GbButton::Down);
            }
        }
        g.update(&InputState::new());
        let mut input = InputState::new();
        input.press(if cancel_row { GbButton::A } else { GbButton::B });
        g.update(&input);
        assert_eq!(g.vars.get("VAR_0x8005"), 4);
        assert_eq!(move_deleter_state(&g)["scene"], "Summary");
        field029_wait_until(&mut g, "cancelled Summary return", |g| {
            move_deleter_state(g)["scene"] == "FieldReturn"
        });
        assert!(g.native_party_choose.is_none());
        field029_wait_until(&mut g, "cancelled Summary field ready", |g| {
            g.native_move_deleter.is_none()
        });
        assert!(
            g.native_party_choose.is_none(),
            "the return callback cannot choose another mon itself"
        );
        let text = field029_drive_until(&mut g, "cancel returns to original Party question", |g| {
            g.native_party_choose.is_some()
        });
        assert!(text.join(" ").contains("Which POKéMON should forget"));
        assert_eq!(g.party, before);
        pump_menu_entry(&mut g);
        field082_tap(&mut g, GbButton::B);
        field082_finish(&mut g, "cancel Move Deleter Party");
        assert_eq!(g.party, before);
    }
}

fn move_deleter_callback_fixture(engine: ScriptEngine) -> FireRedGame {
    use firered_data::object_scripts::{Script, Stmt};
    use std::{collections::HashMap, sync::OnceLock};
    static SCRIPT: OnceLock<Script> = OnceLock::new();
    let script = SCRIPT.get_or_init(|| Script {
        runnable: true,
        stmts: HashMap::from([(
            "MoveDeleterCallbackFixture",
            vec![
                Stmt {
                    cmd: "special",
                    args: vec!["SelectMoveDeleterMove"],
                },
                Stmt {
                    cmd: "setvar",
                    args: vec!["VAR_TEMP_3", "1"],
                },
                Stmt {
                    cmd: "fadescreen",
                    args: vec!["FADE_FROM_BLACK"],
                },
                Stmt {
                    cmd: "setvar",
                    args: vec!["VAR_TEMP_4", "1"],
                },
                Stmt {
                    cmd: "waitbuttonpress",
                    args: vec![],
                },
                Stmt {
                    cmd: "releaseall",
                    args: vec![],
                },
                Stmt {
                    cmd: "end",
                    args: vec![],
                },
            ],
        )]),
    });
    let mut g = game_on("FuchsiaCity_House3", 3, 4);
    g.party = vec![Mon::new(
        &g.pokedex,
        "CHARMANDER",
        20,
        &["SCRATCH", "GROWL"],
    )];
    g.native_script.fixture = Some(("MoveDeleterCallbackFixture", script));
    g.vars.set("VAR_0x8004", 0);
    g.vars.set("VAR_0x8005", 0xcafe);
    g.script_run = Some(ScriptRun {
        ram: Default::default(),
        engine,
        label: "MoveDeleterCallbackFixture".into(),
        owner: None,
        frames: vec![("MoveDeleterCallbackFixture".into(), 0)],
        last_trainer: None,
        text_pointer: None,
        wait: ScriptWait::None,
        delay: 0,
    });
    g.script_lock = true;
    if engine == ScriptEngine::Native {
        g.native_script_setup();
    }
    g
}

#[test]
fn move_deleter_special_continues_bytecode_then_polls_return_palette_for_both_engines() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        let mut g = move_deleter_callback_fixture(engine);
        let party = g.party.clone();
        let mut held = InputState::new();
        held.press(GbButton::A);
        g.update(&held);
        assert_eq!(move_deleter_state(&g)["scene"], "Entry");
        assert_eq!(
            g.vars.get("VAR_TEMP_3"),
            1,
            "SelectMoveDeleterMove is void: source ScrCmd_special keeps running"
        );
        assert_eq!(g.vars.get("VAR_TEMP_4"), 0);
        let pc = g.script_run.as_ref().unwrap().frames.clone();
        for _ in 0..150 {
            g.update(&held);
            assert_eq!(g.vars.get("VAR_TEMP_4"), 0);
            assert_eq!(g.script_run.as_ref().unwrap().frames, pc);
        }
        assert!(relearner_summary_ready(&g));
        assert_eq!(
            g.vars.get("VAR_0x8005"),
            0xcafe,
            "held entry A cannot accept Summary"
        );
        field082_tap(&mut g, GbButton::B);
        assert_eq!(g.vars.get("VAR_0x8005"), 4);
        field029_wait_until(&mut g, "fixture Summary saved callback", |g| {
            move_deleter_state(g)["scene"] == "FieldReturn"
        });
        let mut saw_poll_success = false;
        let mut saw_vm_before_task = false;
        for _ in 0..200 {
            let state = move_deleter_state(&g);
            if state.is_null() {
                break;
            }
            let r = &state["field_return"];
            let first_inactive =
                r["stage"] == 5 && r["palette_active"] == false && g.vars.get("VAR_TEMP_4") == 0;
            if r["stage"].as_u64().unwrap() < 5 || r["palette_active"] == true {
                assert_eq!(g.vars.get("VAR_TEMP_4"), 0);
            }
            g.update(&InputState::new());
            if first_inactive && !saw_poll_success {
                assert_eq!(
                    g.vars.get("VAR_TEMP_4"),
                    0,
                    "native success does not run bytecode"
                );
                saw_poll_success = true;
            } else if saw_poll_success && g.vars.get("VAR_TEMP_4") == 1 {
                saw_vm_before_task = true;
            }
        }
        assert!(saw_poll_success && saw_vm_before_task);
        assert!(g.native_move_deleter.is_none());
        assert_eq!(
            g.vars.get("VAR_TEMP_4"),
            1,
            "the running script resumed before the final ContinueScript task"
        );
        assert_eq!(g.party, party);
        field082_tap(&mut g, GbButton::A);
        field082_finish(&mut g, "fixture button and release");
        assert!(g.script_gaps.is_empty(), "{:?}", g.script_gaps);
        assert!(!g.script_lock);
    }
}
