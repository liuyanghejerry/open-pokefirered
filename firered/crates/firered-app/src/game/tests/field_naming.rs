fn name_rater_party_game() -> FireRedGame {
    let mut g = game_on("LavenderTown_House2", 3, 4);
    g.party[0].ot_id = g.trainer_id;
    g.party[0].ot_name = g.player_name.clone();
    g.party[0].nickname = "OLD".into();
    g.text_speed = 2;
    let npc = g
        .npcs
        .iter()
        .find(|n| n.script.ends_with("EventScript_NameRater"))
        .unwrap()
        .tile();
    g.teleport(npc.0, npc.1 + 1);
    g.set_player_facing(Direction::Up);
    field082_tap(&mut g, GbButton::A);
    field082_wait_choice(&mut g, "Name Rater permission");
    field082_tap(&mut g, GbButton::A);
    field029_drive_until(&mut g, "Name Rater party", |g| g.menu.is_some());
    pump_menu_entry(&mut g);
    g
}

fn field_naming_state(g: &FireRedGame) -> serde_json::Value {
    g.field_naming
        .as_ref()
        .map(|h| h.debug())
        .unwrap_or(serde_json::Value::Null)
}

fn field_naming_capture(g: &mut FireRedGame, name: &str) {
    let state = field_naming_state(g);
    let strings = g.script_strings.clone();
    script_party_service_capture(g, name);
    assert_eq!(
        field_naming_state(g),
        state,
        "drawing cannot advance naming or return"
    );
    assert_eq!(g.script_strings, strings);
}

fn field_naming_type_ab_spaces(g: &mut FireRedGame, raw: &str) {
    let mut column = 0;
    for ch in raw.chars() {
        let target = match ch {
            ' ' => 6,
            'A' => 0,
            'B' => 1,
            _ => unreachable!(),
        };
        while column != target {
            let key = if column < target {
                column += 1;
                GbButton::Right
            } else {
                column -= 1;
                GbButton::Left
            };
            field082_tap(g, key);
        }
        field082_tap(g, GbButton::A);
    }
}

fn begin_field_naming_fixture(g: &mut FireRedGame, target: NameTarget) {
    match target {
        NameTarget::Party(slot) => g.vars.set("VAR_0x8004", slot as u16),
        NameTarget::Boxed(box_id, slot) => {
            g.vars.set("VAR_MON_BOX_ID", box_id as u16);
            g.vars.set("VAR_MON_BOX_POS", slot as u16);
        }
    }
    g.begin_field_naming(target, ScriptEngine::Legacy);
}

fn name_rater_naming_game() -> FireRedGame {
    let mut g = name_rater_party_game();
    field082_tap(&mut g, GbButton::A);
    field082_wait_choice(&mut g, "Name Rater new nickname");
    assert!(field082_registered_text(&g)
        .unwrap()
        .contains("a nicer name"));
    field082_tap(&mut g, GbButton::A);
    field029_drive_until(&mut g, "Name Rater naming", |g| {
        g.script_overlay_kind() == Some("naming")
    });
    g
}

#[test]
fn field_naming_keeps_mon_unchanged_until_exit_callback() {
    let mut g = name_rater_naming_game();
    let before = g.party.clone();
    assert_eq!(
        g.script_strings[1], "OLD",
        "the special copies the destination before loading"
    );
    assert_eq!(
        g.script_strings[2], "OLD",
        "the original name is saved before loading"
    );
    field029_keyboard(&mut g, "Name Rater keyboard input");
    let script = g.script_run.as_ref().unwrap().frames.clone();
    field_naming_capture(&mut g, "rater-naming");
    field082_tap(&mut g, GbButton::A); // A at the initial keyboard cursor.
    field082_tap(&mut g, GbButton::Start); // OK.
    g.update(&InputState::new());
    let mut accept = InputState::new();
    accept.press(GbButton::A);
    g.update(&accept);
    assert_eq!(
        g.party, before,
        "OK only schedules SaveInputText; SetMonData belongs to the later return callback"
    );
    assert_eq!(field_naming_state(&g)["naming"]["phase"], "PressedOk");
    assert_eq!(g.script_strings[1], "OLD");
    g.update(&InputState::new());
    assert_eq!(field_naming_state(&g)["naming"]["phase"], "FadeOut");
    assert_eq!(g.script_strings[1], "A");
    assert_eq!(g.script_strings[2], "OLD");
    let mut saw_exit_fade = false;
    for _ in 0..100 {
        let state = field_naming_state(&g);
        assert_eq!(
            g.party, before,
            "fading and freeing naming cannot write the party"
        );
        assert_eq!(g.script_run.as_ref().unwrap().frames, script);
        if state["scene"] == "Commit" {
            break;
        }
        saw_exit_fade |= state["naming"]["fade_active"] == true;
        g.update(&InputState::new());
    }
    assert!(saw_exit_fade);
    assert_eq!(field_naming_state(&g)["scene"], "Commit");
    field_naming_capture(&mut g, "rater-naming-exit");
    g.update(&InputState::new());
    assert_eq!(field_naming_state(&g)["field_return"]["stage"], 0);
    let mut renamed = before;
    renamed[0].nickname = "A".into();
    assert_eq!(
        g.party, renamed,
        "the saved callback commits exactly the nickname"
    );
    let mut stages = Vec::new();
    let mut saw_return_fade = false;
    for _ in 0..200 {
        let state = field_naming_state(&g);
        assert_eq!(
            g.script_run.as_ref().unwrap().frames,
            script,
            "the enabling task cannot run field bytecode in the same callback"
        );
        if state.is_null() {
            break;
        }
        let r = &state["field_return"];
        stages.push(r["stage"].as_u64().unwrap());
        saw_return_fade |= r["palette_active"] == true;
        assert_eq!(g.native_field_message.debug()["box_type"], 0);
        if r["visible"][0] == 8 {
            field_naming_capture(&mut g, "rater-field-fade");
        }
        g.update(&InputState::new());
    }
    assert!(g.field_naming.is_none());
    assert!(g.script_overlay.is_none());
    assert_eq!(&stages[..5], &[0, 1, 2, 3, 4]);
    assert!(saw_return_fade);
    let text = field082_read_text(&mut g, "Name Rater changed-name epilogue");
    assert!(text.contains("shall be known as A!"), "{text}");
    field029_wait_until(&mut g, "Name Rater epilogue first page", |g| {
        matches!(
            g.native_field_message.debug()["printer"]["state"].as_str(),
            Some("Wait" | "Clear" | "ScrollStart")
        )
    });
    g.update(&InputState::new()); // Publish the last printed tile row.
    field_naming_capture(&mut g, "rater-confirmation");
    field082_finish(&mut g, "Name Rater completed field script");
    assert_eq!(g.party, renamed);
    assert!(g.script_gaps.is_empty());
}

#[test]
fn field_naming_empty_ok_and_b_preserve_the_original_nickname_and_epilogue() {
    let mut g = name_rater_naming_game();
    let before = g.party.clone();
    field029_keyboard(&mut g, "Name Rater empty input");
    field082_tap(&mut g, GbButton::B);
    assert_eq!(field_naming_state(&g)["naming"]["name"], "");
    assert_eq!(
        field_naming_state(&g)["naming"]["ready"],
        true,
        "B deletes; it does not cancel a mon naming screen"
    );
    field082_tap(&mut g, GbButton::A);
    field082_tap(&mut g, GbButton::B);
    assert_eq!(field_naming_state(&g)["naming"]["name"], "");
    field082_tap(&mut g, GbButton::Start);
    field082_tap(&mut g, GbButton::A);
    field029_wait_until(&mut g, "empty nickname returns to field", |g| {
        g.field_naming.is_none()
    });
    assert_eq!(g.party, before);
    let texts = field082_finish(&mut g, "same-name epilogue").join(" ");
    assert!(texts.contains("shall be known as OLD!"), "{texts}");
    assert!(texts.contains("looks no different"), "{texts}");
    assert_eq!(g.vars.get("VAR_RESULT"), 0);
}

#[test]
fn field_naming_callback_preserves_unsampled_keys_and_frozen_field_script() {
    let mut g = name_rater_naming_game();
    field029_keyboard(&mut g, "Name Rater keyboard");
    let script = g.script_run.as_ref().unwrap().frames.clone();
    field082_tap(&mut g, GbButton::Select);
    field029_wait_until(&mut g, "field naming keyboard redraw", |g| {
        g.field_naming
            .as_ref()
            .and_then(|h| h.naming())
            .is_some_and(|n| n.callback_in_progress())
    });
    let keys = input_keys_snapshot();
    let play_time = g.play_frames;
    let mut held = InputState::new();
    held.press(GbButton::A);
    let mut complete = false;
    for _ in 0..3 {
        let rng = g.rng.calls();
        let sound = g.sfx.frame();
        g.update(&held);
        assert_eq!(input_keys_snapshot(), keys);
        assert_eq!(g.rng.calls(), rng + 1);
        assert_eq!(g.sfx.frame(), sound + 1);
        assert_eq!(field_naming_state(&g)["naming"]["name"], "");
        assert_eq!(g.script_run.as_ref().unwrap().frames, script);
        if field_naming_state(&g)["naming"]["ready"] == true {
            complete = true;
            break;
        }
        assert_eq!(g.play_frames, play_time);
    }
    assert!(complete);
    assert_eq!(g.play_frames, play_time + 1);
    g.update(&held);
    assert_eq!(field_naming_state(&g)["naming"]["name"], "a");
    g.update(&held);
    assert_eq!(field_naming_state(&g)["naming"]["name"], "a");
    field082_tap(&mut g, GbButton::Start);
    field082_tap(&mut g, GbButton::A);
    field029_wait_until(&mut g, "lowercase naming field return", |g| {
        g.field_naming.is_none()
    });
    assert_eq!(g.party[0].nickname, "a");
    field082_finish(&mut g, "lowercase renamed mon");
}

fn field_naming_script_fixture(engine: ScriptEngine, boxed: bool) -> FireRedGame {
    use firered_data::object_scripts::{Script, Stmt};
    use std::{collections::HashMap, sync::OnceLock};
    static SCRIPT: OnceLock<Script> = OnceLock::new();
    let script = SCRIPT.get_or_init(|| Script {
        runnable: true,
        stmts: [
            ("FieldPartyNicknameFixture", "ChangePokemonNickname"),
            ("FieldBoxNicknameFixture", "ChangeBoxPokemonNickname"),
        ]
        .into_iter()
        .map(|(label, special)| {
            (
                label,
                vec![
                    Stmt {
                        cmd: "special",
                        args: vec![special],
                    },
                    Stmt {
                        cmd: "setvar",
                        args: vec!["VAR_TEMP_3", "1"],
                    },
                    Stmt {
                        cmd: "waitstate",
                        args: vec![],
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
            )
        })
        .collect::<HashMap<_, _>>(),
    });
    let mut g = game_on("LavenderTown_House2", 3, 4);
    let mut mon = Mon::new(&g.pokedex, "UNOWN", 5, &["HIDDEN_POWER"]);
    mon.nickname = "OLD".into();
    mon.personality = 2;
    g.party.push(mon.clone());
    g.pc_boxes[1].insert_slot(3, mon).unwrap();
    g.vars.set("VAR_0x8004", 1);
    g.vars.set("VAR_MON_BOX_ID", 1);
    g.vars.set("VAR_MON_BOX_POS", 3);
    let label = if boxed {
        "FieldBoxNicknameFixture"
    } else {
        "FieldPartyNicknameFixture"
    };
    g.native_script.fixture = Some((label, script));
    g.script_run = Some(ScriptRun {
        ram: Default::default(),
        engine,
        label: label.into(),
        owner: None,
        frames: vec![(label.into(), 0)],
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
fn field_naming_special_only_installs_cb2_and_returns_to_both_script_engines() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        for boxed in [false, true] {
            let mut g = field_naming_script_fixture(engine, boxed);
            let party = g.party.clone();
            let box_mon = g.pc_boxes[1].get_slot(3).unwrap().clone();
            let mut held = InputState::new();
            held.press(GbButton::A);
            g.update(&held);
            assert_eq!(field_naming_state(&g)["naming"]["phase"], "Load(0)");
            assert_eq!(
                g.vars.get("VAR_TEMP_3"),
                1,
                "DoNamingScreen does not stop the invoking field callback's script"
            );
            assert_eq!(g.vars.get("VAR_TEMP_4"), 0);
            assert_eq!(g.script_strings[1], "OLD");
            assert_eq!(g.script_strings[2], "OLD");
            let pc = g.script_run.as_ref().unwrap().frames.clone();
            for _ in 0..150 {
                g.update(&held);
                assert_eq!(g.script_run.as_ref().unwrap().frames, pc);
                assert_eq!(g.vars.get("VAR_TEMP_4"), 0);
            }
            assert_eq!(field_naming_state(&g)["naming"]["ready"], true);
            assert_eq!(
                field_naming_state(&g)["naming"]["name"],
                "",
                "held A through load/fade does not type on the first ready frame"
            );
            field_naming_type_ab_spaces(&mut g, "B");
            field082_tap(&mut g, GbButton::Start);
            field082_tap(&mut g, GbButton::A);
            assert_eq!(g.party, party);
            assert_eq!(g.pc_boxes[1].get_slot(3), Some(&box_mon));
            for _ in 0..200 {
                if g.field_naming.is_none() {
                    break;
                }
                g.update(&held);
                assert_eq!(g.script_run.as_ref().unwrap().frames, pc);
                assert_eq!(g.vars.get("VAR_TEMP_4"), 0);
            }
            assert!(g.field_naming.is_none());
            let mut renamed = box_mon.clone();
            renamed.nickname = "B".into();
            if boxed {
                assert_eq!(g.party, party);
                assert_eq!(g.pc_boxes[1].get_slot(3), Some(&renamed));
            } else {
                let mut expected = party;
                expected[1] = renamed;
                assert_eq!(g.party, expected);
                assert_eq!(g.pc_boxes[1].get_slot(3), Some(&box_mon));
            }
            g.update(&held);
            assert_eq!(
                g.vars.get("VAR_TEMP_4"),
                1,
                "the callback following ContinueScript resumes original bytecode"
            );
            for _ in 0..20 {
                g.update(&held);
            }
            assert!(
                g.script_run.is_some(),
                "held A cannot clear the next waitbuttonpress"
            );
            field082_tap(&mut g, GbButton::B);
            field082_finish(&mut g, "field nickname callback fixture");
            assert!(g.script_gaps.is_empty());
        }
    }
}

#[test]
fn field_naming_rater_uses_full_ot_id_and_name_instead_of_trade_or_gender_flags() {
    for (foreign_id, foreign_name, refused) in [
        (true, false, true),
        (false, true, true),
        (false, false, false),
    ] {
        let mut g = name_rater_party_game();
        // The trainer number shown on Summary is unchanged in this case.
        if foreign_id {
            g.party[0].ot_id ^= 0x1_0000;
        }
        if foreign_name {
            g.party[0].ot_name = "GREEN".into();
        }
        g.party[0].traded = true;
        g.party[0].ot_female = Some(!g.player_female);
        let party = g.party.clone();
        field082_tap(&mut g, GbButton::A);
        if refused {
            let texts = field082_finish(&mut g, "Name Rater original OT refusal").join(" ");
            assert!(texts.contains("truly impeccable name"), "{texts}");
        } else {
            field082_wait_choice(&mut g, "own-OT traded mon can be renamed");
            assert!(field082_registered_text(&g)
                .unwrap()
                .contains("a nicer name"));
            field082_tap(&mut g, GbButton::B);
            field082_finish(&mut g, "decline own-OT new nickname");
        }
        assert!(g.field_naming.is_none());
        assert_eq!(g.party, party);
    }
}
