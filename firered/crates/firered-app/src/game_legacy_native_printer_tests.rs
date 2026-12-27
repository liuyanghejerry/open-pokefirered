//! Actual shared FieldMessageBox/Task80 with two outer ScriptEngines.
//! Declared initial scripts/messages are command-domain fixtures. All printing,
//! callbacks, physical edges, waits, CPU/VBlank publication and continuations
//! below execute production services; no live printer/ScriptWait is rewritten.
use super::*;
use crate::field_tasks::Function;
use firered_data::{
    field_text_native as text,
    object_scripts::{Script, Stmt},
};
use std::{
    collections::HashMap,
    sync::{Arc, OnceLock},
};

const ENTRY: &str = "FieldPrinterFixture";
fn game() -> FireRedGame {
    let mut g = FireRedGame::new("FuchsiaCity_SafariZone_Entrance").unwrap();
    g.teleport(4, 6);
    g.text_speed = 2;
    for f in ["oak_intro_seen", "pika_intro_seen", "starter_chosen"] {
        g.story_flags.push(f.into());
    }
    g.set_flag("FLAG_SYS_POKEMON_GET");
    g.party = vec![Mon::new(&g.pokedex, "CHARIZARD", 40, &["TACKLE"])];
    let _ = read_keys(&InputState::new()); // declared initial hardware state
    g
}
fn fixture() -> &'static Script {
    static SCRIPT: OnceLock<Script> = OnceLock::new();
    SCRIPT.get_or_init(|| Script {
        runnable: true,
        stmts: HashMap::from([
            ("OakRating",vec![
                Stmt {cmd:"special",args:vec!["GetProfOaksRatingMessage"]},
                Stmt {cmd:"setvar",args:vec!["VAR_TEMP_3","1"]},
                Stmt {cmd:"waitmessage",args:vec![]},
                Stmt {cmd:"playfanfare",args:vec!["MUS_DEX_RATING"]},
                Stmt {cmd:"waitfanfare",args:vec![]},
                Stmt {cmd:"waitbuttonpress",args:vec![]},
                Stmt {cmd:"setvar",args:vec!["VAR_TEMP_4","1"]},
                Stmt {cmd:"releaseall",args:vec![]},
                Stmt {cmd:"end",args:vec![]},
            ]),
            ("SeagallopDestinations",vec![
                Stmt {cmd:"special",args:vec!["DrawSeagallopDestinationMenu"]},
                Stmt {cmd:"setvar",args:vec!["VAR_TEMP_3","1"]},
                Stmt {cmd:"waitstate",args:vec![]},
                Stmt {cmd:"setvar",args:vec!["VAR_TEMP_4","1"]},
                Stmt {cmd:"releaseall",args:vec![]},
                Stmt {cmd:"end",args:vec![]},
            ]),
            ("DeoxysTriangle",vec![
                Stmt {cmd:"special",args:vec!["DoDeoxysTriangleInteraction"]},
                Stmt {cmd:"setvar",args:vec!["VAR_TEMP_3","1"]},
                Stmt {cmd:"waitstate",args:vec![]},
                Stmt {cmd:"setvar",args:vec!["VAR_TEMP_4","1"]},
                Stmt {cmd:"releaseall",args:vec![]},
                Stmt {cmd:"end",args:vec![]},
            ]),
            ("Diploma",vec![
                Stmt {cmd:"special",args:vec!["ShowDiploma"]},
                Stmt {cmd:"waitstate",args:vec![]},
                Stmt {cmd:"setvar",args:vec!["VAR_TEMP_4","1"]},
                Stmt {cmd:"releaseall",args:vec![]},
                Stmt {cmd:"end",args:vec![]},
            ]),
            ("Observe", vec![
                Stmt {cmd:"message",args:vec!["gStringVar4"]},
                Stmt {cmd:"waitmessage",args:vec![]},
                Stmt {cmd:"waitbuttonpress",args:vec![]},
                Stmt {cmd:"delay",args:vec!["5"]},
                Stmt {cmd:"releaseall",args:vec![]},
                Stmt {cmd:"end",args:vec![]},
            ]),
            (
                "Printer",
                vec![
                    Stmt {
                        cmd: "message",
                        args: vec!["gStringVar4"],
                    },
                    Stmt {
                        cmd: "waitmessage",
                        args: vec![],
                    },
                    Stmt {
                        cmd: "setvar",
                        args: vec!["VAR_TEMP_4", "1"],
                    },
                    Stmt {
                        cmd: "end",
                        args: vec![],
                    },
                ],
            ),
            (
                "Cancel",
                vec![
                    Stmt {
                        cmd: "special",
                        args: vec!["SetWalkingIntoSignVars"],
                    },
                    Stmt {
                        cmd: "msgbox",
                        args: vec!["gStringVar4", "MSGBOX_SIGN"],
                    },
                    Stmt {
                        cmd: "setvar",
                        args: vec!["VAR_TEMP_4", "1"],
                    },
                    Stmt {
                        cmd: "end",
                        args: vec![],
                    },
                ],
            ),
            (
                "Release",
                vec![
                    Stmt {
                        cmd: "release",
                        args: vec![],
                    },
                    Stmt {
                        cmd: "setvar",
                        args: vec!["VAR_TEMP_4", "2"],
                    },
                    Stmt {
                        cmd: "end",
                        args: vec![],
                    },
                ],
            ),
            ("DisabledCancel", vec![
                Stmt { cmd: "special", args: vec!["SetWalkingIntoSignVars"] },
                Stmt { cmd: "special", args: vec!["DisableMsgBoxWalkaway"] },
                Stmt { cmd: "msgbox", args: vec!["gStringVar4", "MSGBOX_SIGN"] },
                Stmt { cmd: "setvar", args: vec!["VAR_TEMP_4", "1"] },
                Stmt { cmd: "end", args: vec![] },
            ]),
            ("StoppedCancel", vec![
                Stmt { cmd: "special", args: vec!["SetWalkingIntoSignVars"] },
                Stmt { cmd: "waitstate", args: vec![] },
                Stmt { cmd: "end", args: vec![] },
            ]),
            ("StoppedYesNo", vec![
                Stmt { cmd: "special", args: vec!["SetWalkingIntoSignVars"] },
                Stmt { cmd: "yesnobox", args: vec!["20", "8"] },
                Stmt { cmd: "setvar", args: vec!["VAR_TEMP_4", "1"] },
                Stmt { cmd: "releaseall", args: vec![] },
                Stmt { cmd: "end", args: vec![] },
            ]),
            ("StoppedMultichoice", vec![
                Stmt { cmd: "special", args: vec!["SetWalkingIntoSignVars"] },
                Stmt { cmd: "multichoice", args: vec!["0", "0", "MULTICHOICE_YES_NO", "0"] },
                Stmt { cmd: "setvar", args: vec!["VAR_TEMP_4", "1"] },
                Stmt { cmd: "releaseall", args: vec![] },
                Stmt { cmd: "end", args: vec![] },
            ]),
            ("StoppedGrid", vec![
                Stmt { cmd: "special", args: vec!["SetWalkingIntoSignVars"] },
                Stmt { cmd: "multichoicegrid", args: vec!["0", "0", "MULTICHOICE_YES_NO", "2", "0"] },
                Stmt { cmd: "setvar", args: vec!["VAR_TEMP_4", "1"] },
                Stmt { cmd: "releaseall", args: vec![] },
                Stmt { cmd: "end", args: vec![] },
            ]),
            ("ReleaseThenDelay", vec![
                Stmt { cmd: "releaseall", args: vec![] },
                Stmt { cmd: "delay", args: vec!["5"] },
                Stmt { cmd: "setvar", args: vec!["VAR_TEMP_4", "1"] },
                Stmt { cmd: "end", args: vec![] },
            ]),
            ("StoppedList", vec![
                Stmt { cmd: "special", args: vec!["SetWalkingIntoSignVars"] },
                Stmt { cmd: "setvar", args: vec!["VAR_0x8004", "LISTMENU_SILPHCO_FLOORS"] },
                Stmt { cmd: "special", args: vec!["ListMenu"] },
                Stmt { cmd: "setvar", args: vec!["VAR_TEMP_3", "1"] },
                Stmt { cmd: "waitstate", args: vec![] },
                Stmt { cmd: "setvar", args: vec!["VAR_TEMP_4", "1"] },
                Stmt { cmd: "releaseall", args: vec![] },
                Stmt { cmd: "end", args: vec![] },
            ]),
            ("InlineEasyChat", vec![
                Stmt { cmd: "special", args: vec!["ShowEasyChatScreen"] },
                Stmt { cmd: "setvar", args: vec!["VAR_TEMP_3", "1"] },
                Stmt { cmd: "fadescreen", args: vec!["FADE_FROM_BLACK"] },
                Stmt { cmd: "setvar", args: vec!["VAR_TEMP_4", "1"] },
                Stmt { cmd: "waitbuttonpress", args: vec![] },
                Stmt { cmd: "releaseall", args: vec![] },
                Stmt { cmd: "end", args: vec![] },
            ]),
            ("EasyChatMessage", vec![
                Stmt { cmd: "special", args: vec!["ShowEasyChatMessage"] },
                Stmt { cmd: "waitmessage", args: vec![] },
                Stmt { cmd: "setvar", args: vec!["VAR_TEMP_3", "1"] },
                Stmt { cmd: "releaseall", args: vec![] },
                Stmt { cmd: "end", args: vec![] },
            ]),
            ("StoppedShop", vec![
                Stmt { cmd: "pokemart", args: vec!["CeruleanCity_Mart_Items"] },
                Stmt { cmd: "setvar", args: vec!["VAR_TEMP_3", "1"] },
                Stmt { cmd: "releaseall", args: vec![] },
                Stmt { cmd: "end", args: vec![] },
            ]),
            ("StoppedShip", vec![
                Stmt { cmd: "special", args: vec!["DoSSAnneDepartureCutscene"] },
                Stmt { cmd: "setvar", args: vec!["VAR_TEMP_3", "1"] },
                Stmt { cmd: "waitstate", args: vec![] },
                Stmt { cmd: "setvar", args: vec!["VAR_TEMP_4", "1"] },
                Stmt { cmd: "releaseall", args: vec![] },
                Stmt { cmd: "end", args: vec![] },
            ]),
            ("StoppedElevator", vec![
                Stmt { cmd: "setvar", args: vec!["VAR_0x8005", "4"] },
                Stmt { cmd: "setvar", args: vec!["VAR_0x8006", "5"] },
                Stmt { cmd: "special", args: vec!["AnimateElevator"] },
                Stmt { cmd: "setvar", args: vec!["VAR_TEMP_3", "1"] },
                Stmt { cmd: "waitstate", args: vec![] },
                Stmt { cmd: "setvar", args: vec!["VAR_TEMP_4", "1"] },
                Stmt { cmd: "releaseall", args: vec![] },
                Stmt { cmd: "end", args: vec![] },
            ]),
            ("StoppedShake", vec![
                Stmt { cmd: "setvar", args: vec!["VAR_0x8004", "0"] },
                Stmt { cmd: "setvar", args: vec!["VAR_0x8005", "3"] },
                Stmt { cmd: "setvar", args: vec!["VAR_0x8006", "4"] },
                Stmt { cmd: "setvar", args: vec!["VAR_0x8007", "2"] },
                Stmt { cmd: "special", args: vec!["ShakeScreen"] },
                Stmt { cmd: "setvar", args: vec!["VAR_TEMP_3", "1"] },
                Stmt { cmd: "waitstate", args: vec![] },
                Stmt { cmd: "setvar", args: vec!["VAR_TEMP_4", "1"] },
                Stmt { cmd: "releaseall", args: vec![] },
                Stmt { cmd: "end", args: vec![] },
            ]),
            ("ShakeDuringDelay", vec![
                Stmt { cmd: "setvar", args: vec!["VAR_0x8004", "1"] },
                Stmt { cmd: "setvar", args: vec!["VAR_0x8005", "1"] },
                Stmt { cmd: "setvar", args: vec!["VAR_0x8006", "8"] },
                Stmt { cmd: "setvar", args: vec!["VAR_0x8007", "3"] },
                Stmt { cmd: "special", args: vec!["ShakeScreen"] },
                Stmt { cmd: "delay", args: vec!["60"] },
                Stmt { cmd: "setvar", args: vec!["VAR_TEMP_4", "1"] },
                Stmt { cmd: "releaseall", args: vec![] },
                Stmt { cmd: "end", args: vec![] },
            ]),
            ("ResumeList", vec![
                Stmt { cmd: "setvar", args: vec!["VAR_0x8004", "LISTMENU_BADGES"] },
                Stmt { cmd: "special", args: vec!["ListMenu"] },
                Stmt { cmd: "waitstate", args: vec![] },
                Stmt { cmd: "setvar", args: vec!["VAR_TEMP_3", "1"] },
                Stmt { cmd: "waitbuttonpress", args: vec![] },
                Stmt { cmd: "special", args: vec!["ReturnToListMenu"] },
                Stmt { cmd: "waitstate", args: vec![] },
                Stmt { cmd: "setvar", args: vec!["VAR_TEMP_4", "1"] },
                Stmt { cmd: "releaseall", args: vec![] },
                Stmt { cmd: "end", args: vec![] },
            ]),
            (
                "BusySpecial",
                vec![
                    Stmt {
                        cmd: "message",
                        args: vec!["gDaycareText_GetAlong"],
                    },
                    Stmt {
                        cmd: "special",
                        args: vec!["ShowFieldMessageStringVar4"],
                    },
                    Stmt {
                        cmd: "waitmessage",
                        args: vec![],
                    },
                    Stmt {
                        cmd: "setvar",
                        args: vec!["VAR_TEMP_4", "1"],
                    },
                    Stmt {
                        cmd: "end",
                        args: vec![],
                    },
                ],
            ),
            (
                "BattleReturn",
                vec![
                    Stmt {
                        cmd: "message",
                        args: vec!["gStringVar4"],
                    },
                    Stmt {
                        cmd: "waitmessage",
                        args: vec![],
                    },
                    Stmt {
                        cmd: "waitbuttonpress",
                        args: vec![],
                    },
                    Stmt {
                        cmd: "setwildbattle",
                        args: vec!["SPECIES_RATTATA", "2", "ITEM_NONE"],
                    },
                    Stmt {
                        cmd: "dowildbattle",
                        args: vec![],
                    },
                    Stmt {
                        cmd: "setvar",
                        args: vec!["VAR_TEMP_4", "1"],
                    },
                    Stmt {
                        cmd: "end",
                        args: vec![],
                    },
                ],
            ),
            (
                "EarlyRivalReturn",
                vec![
                    Stmt {
                        cmd: "message",
                        args: vec!["gStringVar4"],
                    },
                    Stmt {
                        cmd: "waitmessage",
                        args: vec![],
                    },
                    Stmt {
                        cmd: "waitbuttonpress",
                        args: vec![],
                    },
                    Stmt {
                        cmd: "trainerbattle_earlyrival",
                        args: vec![
                            "TRAINER_RIVAL_OAKS_LAB_SQUIRTLE",
                            "RIVAL_BATTLE_TUTORIAL",
                            "PalletTown_ProfessorOaksLab_Text_RivalDefeat",
                            "Text_RivalVictory",
                        ],
                    },
                    Stmt {
                        cmd: "setvar",
                        args: vec!["VAR_TEMP_4", "1"],
                    },
                    Stmt {
                        cmd: "end",
                        args: vec![],
                    },
                ],
            ),
            (
                "DoubleEntry",
                vec![
                    Stmt {
                        cmd: "message",
                        args: vec!["gStringVar4"],
                    },
                    Stmt {
                        cmd: "trainerbattle_no_intro",
                        args: vec!["TRAINER_YOUNG_COUPLE_GIA_JES", "gDaycareText_GetAlong"],
                    },
                    Stmt {
                        cmd: "end",
                        args: vec![],
                    },
                ],
            ),
            (
                "YesNo",
                vec![
                    Stmt {
                        cmd: "message",
                        args: vec!["gStringVar4"],
                    },
                    Stmt {
                        cmd: "waitmessage",
                        args: vec![],
                    },
                    Stmt {
                        cmd: "yesnobox",
                        args: vec!["20", "8"],
                    },
                    Stmt {
                        cmd: "setvar",
                        args: vec!["VAR_TEMP_4", "1"],
                    },
                    Stmt {
                        cmd: "end",
                        args: vec![],
                    },
                ],
            ),
        ]),
    })
}
fn declare(g: &mut FireRedGame, engine: ScriptEngine, entry: &str, source: &str, playback: bool) {
    if playback {
        let mut q = crate::quest_log_playback::QuestLogPlayback::new([1, 0, 0, 0]).unwrap();
        let _ = q.take_effects();
        q.install_scene_commands(&[firered_data::quest_log::Command::Action {
            header: 39,
            duration: 0,
            data: [0; 4],
        }])
        .unwrap();
        q.scene_started();
        g.quest_log_playback = Some(Box::new(q));
    }
    g.string_var4 = source.into();
    let script = fixture();
    let branches = script
        .stmts
        .iter()
        .map(|(label, rows)| {
            (
                (*label).to_owned(),
                rows.iter()
                    .map(|row| {
                        (
                            row.cmd.into(),
                            row.args.iter().map(|s| (*s).into()).collect(),
                        )
                    })
                    .collect(),
            )
        })
        .collect();
    g.studio.scene_draft = Some(Arc::new(studio_scene_preview::DraftScene {
        map_movements: Default::default(),
        rematch_overrides: Default::default(),
        rematches: g.rematch_table(),
        interfaces: Default::default(),
        animations: Default::default(),
        moves: vec![],
        trainers: vec![],
        entry: entry.into(),
        branches,
        texts: Default::default(),
        movements: Default::default(),
    }));
    g.native_script.fixture = Some((ENTRY, script));
    g.script_run = Some(ScriptRun {
        ram: Default::default(),
        engine,
        label: if engine == ScriptEngine::Legacy {
            studio_scene_preview::DRAFT_LABEL.into()
        } else {
            ENTRY.into()
        },
        owner: None,
        frames: vec![(entry.into(), 0)],
        last_trainer: None,
        text_pointer: None,
        wait: ScriptWait::None,
        delay: 0,
    });
    g.script_lock = true;
    g.script_lock_all = true;
    if engine == ScriptEngine::Native {
        g.native_script_setup();
    }
}
fn p(g: &FireRedGame) -> serde_json::Value {
    g.native_field_message.debug()
}
fn wait(g: &FireRedGame) -> Option<ScriptWait> {
    g.script_run.as_ref().map(|r| r.wait.clone())
}
fn task(g: &FireRedGame, function: Function) -> Option<&crate::field_tasks::Task<Function>> {
    g.native_field_tasks
        .pool
        .slots
        .iter()
        .find(|t| t.active && t.function == function)
}
fn native_bank(g: &FireRedGame) -> (native_script_game::Mode, native_script_game::Status, u16) {
    (
        g.native_script.primary.mode,
        g.native_script.status,
        g.native_script.pause,
    )
}
fn idle(g: &mut FireRedGame) {
    g.update(&InputState::new());
    assert!(g.dialogue.is_none());
}

#[test]
fn both_engines_release_wait_then_execute_real_eos_then_native_poll_then_bytecode() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        for option in [0, 1, 2] {
            // actual saved options map to native speed7/3/0
            let mut g = game();
            g.text_speed = option;
            declare(&mut g, engine, "Printer", "A{PAUSE_UNTIL_PRESS}", true);
            let mut release = None;
            let mut eos = None;
            let mut poll = None;
            let mut opcode = None;
            let mut previous = serde_json::Value::Null;
            for frame in 1..250 {
                let before = p(&g);
                let before_wait = wait(&g);
                let old_runs = before["printer_runs"].as_u64().unwrap();
                let old_reg = before["registrations"].as_u64().unwrap();
                idle(&mut g);
                let after = p(&g);
                if after["registrations"].as_u64().unwrap() == old_reg {
                    assert!(
                        after["printer_runs"].as_u64().unwrap() - old_runs <= 1,
                        "one actual Task80 RunTextPrinters per callback"
                    );
                }
                if before["printer"]["state"] == "Wait" && after["printer"]["state"] == "Glyph" {
                    release = Some(frame);
                    assert_eq!(after["printer"]["auto_scroll_delay"], 50);
                    assert_eq!(after["printer"]["offset"], before["printer"]["offset"]);
                    assert_eq!(after["printer"]["active"], true);
                    assert!(!g.native_field_message.hidden());
                    assert_eq!(g.vars.get("VAR_TEMP_4"), 0);
                }
                if before["printer"]["active"] == true && after["printer"]["active"] == false {
                    eos = Some(frame);
                    assert!(g.native_field_message.hidden());
                    assert!(task(&g, Function::DrawFieldMessage).is_none());
                    assert!(
                        after["frame_visible"].is_string(),
                        "EOS retains the actual window"
                    );
                    assert_eq!(g.vars.get("VAR_TEMP_4"), 0);
                    assert_eq!(
                        wait(&g),
                        if engine == ScriptEngine::Legacy {
                            Some(ScriptWait::FieldPrinter)
                        } else {
                            Some(ScriptWait::None)
                        }
                    );
                }
                if let Some(eos_frame) = eos {
                    if frame == eos_frame + 1 {
                        poll = Some(frame);
                        assert_eq!(
                            g.vars.get("VAR_TEMP_4"),
                            0,
                            "native TRUE only restores bytecode"
                        );
                        assert_eq!(wait(&g), Some(ScriptWait::None));
                        if engine == ScriptEngine::Native {
                            assert_eq!(
                                g.native_script.primary.mode,
                                native_script_game::Mode::Bytecode
                            );
                        }
                    }
                }
                if g.vars.get("VAR_TEMP_4") == 1 {
                    opcode = Some(frame);
                    break;
                }
                previous = after;
                let _ = before_wait;
            }
            let release = release.expect("actual WAIT auto50 succeeded");
            let eos = eos.expect("actual EOS finished");
            assert_eq!(
                eos - release,
                if option == 2 { 1 } else { 2 },
                "retained RenderText delay, option{option}: {previous}"
            );
            assert_eq!(poll, Some(eos + 1));
            assert_eq!(opcode, Some(eos + 2));
        }
    }
}

#[test]
fn native_yesno_ignored_five_callbacks_then_resumes_only_its_actual_engine() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        let mut g = game();
        declare(&mut g, engine, "YesNo", "QUESTION?", false);
        // A non-running native bank is deliberate Legacy initial state. Task80
        // must neither Enable it nor mutate its native-predicate scratch.
        if engine == ScriptEngine::Legacy {
            g.native_script.pause = 73;
        }
        let initial_native = native_bank(&g);
        for _ in 0..300 {
            if task(&g, Function::FieldYesNo).is_some() {
                break;
            }
            idle(&mut g);
        }
        assert!(task(&g, Function::FieldYesNo).is_some());
        assert_eq!(g.debug_field_interaction()["yes_no"]["input_ready"],false);
        while task(&g, Function::FieldYesNo).unwrap().data[2] < 5 {
            let old = task(&g, Function::FieldYesNo).unwrap().data[2];
            let mut a = InputState::new();
            a.press(GbButton::A);
            g.update(&a);
            assert_eq!(g.vars.get("VAR_RESULT"), 255, "ignored timer{old}");
            g.update(&InputState::new());
            if task(&g, Function::FieldYesNo).is_none() {
                panic!("early ignored A answered");
            }
        }
        let mut b = InputState::new();
        assert_eq!(g.debug_field_interaction()["yes_no"]["input_ready"],true);
        b.press(GbButton::B);
        g.update(&b);
        assert_eq!(g.vars.get("VAR_RESULT"), 0);
        assert!(task(&g, Function::FieldYesNo).is_none());
        assert_eq!(
            g.vars.get("VAR_TEMP_4"),
            0,
            "answer task occurs after ScriptContext"
        );
        assert!(g.script_lock);
        assert!(g.script_field_display_present());
        if engine == ScriptEngine::Legacy {
            assert_eq!(native_bank(&g), initial_native);
        }
        idle(&mut g);
        assert_eq!(
            g.vars.get("VAR_TEMP_4"),
            1,
            "next callback executes actual continuation"
        );
        if engine == ScriptEngine::Legacy {
            assert_eq!(native_bank(&g), initial_native);
        }
    }
}

#[test]
fn field_interaction_snapshot_never_polls_or_spends_a_real_script_wait() {
    for engine in [ScriptEngine::Native,ScriptEngine::Legacy] {
        let mut g=game();
        declare(&mut g,engine,"Observe","ACTUAL RAW TEXT!",false);
        for _ in 0..500 {
            if g.debug_field_interaction()["terminal_button"]==true {break;}
            idle(&mut g);
        }
        assert_eq!(g.debug_field_interaction()["terminal_button"],true);
        let before=g.debug_server_state();
        for _ in 0..100 {assert_eq!(g.debug_server_state(),before);}
        let mut a=InputState::new();a.press(GbButton::A);g.update(&a);
        assert_eq!(g.debug_field_interaction()["terminal_button"],false);
        g.update(&InputState::new());
        let before=g.debug_server_state();
        for _ in 0..100 {assert_eq!(g.debug_server_state(),before);}
        for _ in 0..30 {idle(&mut g);}
        assert!(g.script_run.is_none() && !g.script_lock);
    }
}

#[test]
fn completed_printer_is_hidden_but_window_and_pixels_wait_for_actual_close_and_vblank() {
    let mut g = game();
    declare(
        &mut g,
        ScriptEngine::Legacy,
        "Printer",
        "VISIBLE WINDOW",
        false,
    );
    for _ in 0..200 {
        if g.script_run.is_none() {
            break;
        }
        idle(&mut g);
    }
    assert!(g.native_field_message.hidden());
    assert!(g.script_field_display_present());
    let before = p(&g);
    assert!(before["frame_visible"].is_string());
    let hashes = g.native_field_window_hashes();
    g.native_hide_field_message();
    let cpu = p(&g);
    assert!(cpu["frame_cpu"].is_null());
    assert_eq!(cpu["map_pending"], true);
    assert!(
        !g.script_field_display_present(),
        "logical source ownership retired, not PPU visibility"
    );
    assert_eq!(
        cpu["frame_visible"], before["frame_visible"],
        "CPU clear has not reached PPU copy"
    );
    assert_eq!(g.native_field_window_hashes().1, hashes.1);
    g.native_field_message_vblank();
    assert!(p(&g)["frame_visible"].is_null());
    assert!(!g.script_field_display_present());
    assert!(g.dialogue.is_none());
}

#[test]
fn invalid_owned_override_and_late_control_fail_before_replacing_existing_window() {
    const ORIGINAL: &str = "PalletTown_RivalsHouse_Text_ThereYouGoAllDone";
    let mut g = game();
    declare(&mut g, ScriptEngine::Legacy, "Printer", "FIRST", false);
    for _ in 0..200 {
        if g.script_run.is_none() {
            break;
        }
        idle(&mut g);
    }
    let original = p(&g);
    let hashes = g.native_field_window_hashes();
    let tasks = g.native_field_tasks.pool.slots.clone();
    let draft = Arc::get_mut(g.studio.scene_draft.as_mut().unwrap()).unwrap();
    draft
        .texts
        .insert(ORIGINAL.into(), "OWNED {UNKNOWN_MACRO}".into());
    let run = ScriptRun {
        ram: Default::default(),
        engine: ScriptEngine::Legacy,
        label: ENTRY.into(),
        owner: None,
        frames: vec![("Printer".into(), 0)],
        last_trainer: None,
        text_pointer: Some(ORIGINAL.into()),
        wait: ScriptWait::None,
        delay: 0,
    };
    let error = g.prepare_script_field_message(&run, "0").unwrap_err();
    assert!(
        error.contains(ORIGINAL) && error.contains("UNKNOWN_MACRO"),
        "{error}"
    );
    assert_eq!(p(&g), original);
    assert_eq!(g.native_field_window_hashes(), hashes);
    for (actual, before) in g.native_field_tasks.pool.slots.iter().zip(tasks.iter()) {
        assert_eq!(
            (
                actual.active,
                actual.function,
                actual.prev,
                actual.next,
                actual.priority,
                actual.data
            ),
            (
                before.active,
                before.function,
                before.prev,
                before.next,
                before.priority,
                before.data
            )
        );
    }
    assert!(g
        .show_script_field_message(
            vec![0xbb, 255, 0xbb],
            false,
            ScriptEngine::Legacy,
            Some("Trailing".into())
        )
        .is_err());
    assert_eq!(p(&g), original);
    assert!(g
        .show_script_field_message(
            vec![0xbb, 0xfc, 6, 254, 255],
            false,
            ScriptEngine::Legacy,
            None
        )
        .is_err());
    assert_eq!(p(&g), original);
    assert_eq!(g.native_field_window_hashes(), hashes);
}

#[test]
fn raw_original_override_and_dynamic_buffers_are_strict_and_never_reencoded_as_each_other() {
    const ORIGINAL: &str = "PalletTown_RivalsHouse_Text_ThereYouGoAllDone";
    let mut g = game();
    declare(&mut g, ScriptEngine::Legacy, "Printer", "DECLARED", false);
    let mut run = g.script_run.take().unwrap();
    let (_, raw) = g.prepare_script_field_message(&run, ORIGINAL).unwrap();
    assert_eq!(
        raw,
        text::line(ORIGINAL, &g.script_field_text_context().unwrap()).unwrap()
    );
    assert_eq!(&raw[..3], &[252, 6, 2]);
    Arc::get_mut(g.studio.scene_draft.as_mut().unwrap())
        .unwrap()
        .texts
        .insert(ORIGINAL.into(), "OVERRIDE {PLAYER}!$".into());
    let (_, owned) = g.prepare_script_field_message(&run, ORIGINAL).unwrap();
    let ctx = g.script_field_text_context().unwrap();
    assert_eq!(
        owned,
        text::expand(&text::authored_source("OVERRIDE {PLAYER}!$").unwrap(), &ctx).unwrap()
    );
    assert_ne!(owned, raw);
    g.legacy_set_buffer4_original("gDaycareText_GetAlong")
        .unwrap();
    run.text_pointer = Some("gStringVar4".into());
    assert_eq!(
        g.prepare_script_field_message(&run, "0").unwrap().1,
        text::line(
            "gDaycareText_GetAlong",
            &g.script_field_text_context().unwrap()
        )
        .unwrap()
    );
    let old = g.string_var4.clone();
    assert!(g
        .legacy_set_buffer4_authored("BAD {NO_SUCH_TOKEN}".into())
        .is_err());
    assert_eq!(g.string_var4, old);
    g.script_strings[0] = "{PLAYER}".into();
    assert!(
        g.prepare_script_field_message(&run, "gStringVar4").is_err(),
        "literal producer cannot smuggle source syntax"
    );
}

#[test]
fn missing_message_zero_names_resolved_label_and_preserves_legacy_caller_as_fault() {
    let mut g = game();
    declare(&mut g, ScriptEngine::Legacy, "Printer", "A", false);
    let mut run = g.script_run.take().unwrap();
    run.text_pointer = Some("Text_NotInTheCorpus".into());
    let before = p(&g);
    let native = native_bank(&g);
    assert!(matches!(
        g.legacy_field_message_command(&mut run, "message", &["0"]),
        Some(ScriptFlow::Wait)
    ));
    assert_eq!(run.wait, ScriptWait::FieldTextFault);
    assert!(g.script_debugger.paused);
    assert!(g
        .legacy_field_text
        .fault
        .as_ref()
        .unwrap()
        .contains("Text_NotInTheCorpus"));
    assert!(!g.script_gaps.iter().any(|gap| gap == "0"));
    assert_eq!(p(&g), before);
    assert_eq!(native_bank(&g), native);
    assert_eq!(run.engine, ScriptEngine::Legacy);
    assert_eq!(run.text_pointer.as_deref(), Some("Text_NotInTheCorpus"));
}

#[test]
fn serialized_menu_retirement_rejects_active_task_and_never_enables_another_engine() {
    let mut g = game();
    declare(
        &mut g,
        ScriptEngine::Legacy,
        "Printer",
        "A{PAUSE_UNTIL_PRESS}",
        false,
    );
    idle(&mut g);
    let before = p(&g);
    let native = native_bank(&g);
    assert!(g.native_retire_inactive_field_message_window().is_err());
    assert_eq!(p(&g), before);
    // Real physical edge only once the actual printer is waiting.
    for _ in 0..100 {
        if p(&g)["printer"]["waiting_new_ab"] == true {
            break;
        }
        idle(&mut g);
    }
    let mut a = InputState::new();
    a.press(GbButton::A);
    g.update(&a);
    for _ in 0..100 {
        if g.script_run.is_none() {
            break;
        }
        idle(&mut g);
    }
    assert!(g.native_field_message.hidden());
    assert_eq!(native_bank(&g), native);
    g.native_retire_inactive_field_message_window().unwrap();
    assert!(p(&g)["printer"].is_null());
    assert!(p(&g)["frame_visible"].is_null());
    assert_eq!(native_bank(&g), native);
}

#[test]
fn both_engines_start_cancels_a_sign_while_printing_and_runs_the_menu_task() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        let mut g = game();
        declare(&mut g, engine, "Cancel", "A LONG SIGN MESSAGE THAT IS STILL PRINTING", false);
        g.text_speed = 0;
        g.actor.set_facing(Direction::Down);
        idle(&mut g);
        assert!(g.msgbox_cancelable);
        while g.walkaway_inhibit > 0 { idle(&mut g); }
        assert!(!g.has_flag("FLAG_OPENED_START_MENU"));
        let tile = g.actor.tile();
        let mut start = InputState::new();
        start.press(GbButton::Start);
        g.update(&start);
        assert!(g.script_run.is_none(), "cancel context replaced {engine:?} caller");
        assert_eq!(g.vars.get("VAR_TEMP_4"), 0, "caller continuation must not run");
        assert!(g.native_field_message.hidden());
        assert!(g.menu.is_some(), "priority8 task runs after the cancel script unlocks");
        assert!(!g.has_flag("FLAG_OPENED_START_MENU"), "this task does not run ProcessPlayerFieldInput's flag write");
        assert_eq!(g.actor.tile(), tile);
    }
}

#[test]
fn physical_walkaway_runs_the_original_cancel_context_instead_of_faking_button_success() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
    let mut g = game();
    declare(
        &mut g,
        engine,
        "Cancel",
        "SIGN MESSAGE",
        false,
    );
    g.actor.set_facing(Direction::Down); // initial orientation before any callback
    let tile = g.actor.tile();
    for _ in 0..100 {
        if g.script_field_display_present() {
            break;
        }
        idle(&mut g);
    }
    assert!(g.script_field_display_present() && g.msgbox_cancelable);
    assert!(g.walkaway_inhibit > 0);
    let mut right = InputState::new();
    right.press(GbButton::Right);
    while g.walkaway_inhibit > 0 {
        g.update(&right);
        right.begin_frame();
        assert!(g.script_run.is_some(), "original inhibit did not cancel");
        assert_eq!(g.vars.get("VAR_TEMP_4"), 0);
    }
    g.update(&right);
    assert!(
        g.script_run.is_none(),
        "real three-command CancelMessageBox terminated"
    );
    assert_eq!(
        g.vars.get("VAR_TEMP_4"),
        0,
        "the suspended caller was replaced, not its Button satisfied"
    );
    assert!(g.native_field_message.hidden());
    assert!(p(&g)["frame_cpu"].is_null());
    assert!(task(&g, Function::DrawFieldMessage).is_none());
    assert!(!g.script_lock);
    assert_eq!(
        g.actor.tile(),
        tile,
        "the canceling direction is spent in CB1"
    );
    for _ in 0..32 { idle(&mut g); }
    assert_eq!(g.actor.facing(), Direction::Down, "walkaway does not hand off a released direction");
    assert_eq!(g.actor.tile(), tile);
    assert!(!g.native_script.input.has_field_handoff());
    }
}

#[test]
fn sign_cancel_disable_blocks_direction_before_start_but_not_start_alone() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        let mut g = game();
        declare(&mut g, engine, "DisabledCancel", "A LONG SIGN MESSAGE THAT IS STILL PRINTING", false);
        g.text_speed = 0;
        g.actor.set_facing(Direction::Down);
        idle(&mut g);
        while g.walkaway_inhibit > 0 { idle(&mut g); }
        let mut both = InputState::new();
        both.press(GbButton::Right);
        both.press(GbButton::Start);
        g.update(&both);
        assert!(g.script_run.is_some() && g.menu.is_none(), "disabled direction returns before START");
        assert!(g.msgbox_cancelable && g.msgbox_walkaway_disabled);
        idle(&mut g);
        let mut start = InputState::new();
        start.press(GbButton::Start);
        g.update(&start);
        assert!(g.script_run.is_none() && g.menu.is_some(), "disable only applies to direction cancellation");
        assert_eq!(g.vars.get("VAR_TEMP_4"), 0);
    }
}

#[test]
fn stopped_native_context_does_not_tick_sign_inhibit_or_cancel_its_caller() {
    let mut g = game();
    declare(&mut g, ScriptEngine::Native, "StoppedCancel", "UNUSED", false);
    idle(&mut g);
    assert_eq!(g.native_script.status, native_script_game::Status::Waiting);
    let mut input = InputState::new();
    input.press(GbButton::Start);
    input.press(GbButton::Right);
    for _ in 0..12 { g.update(&input); input.begin_frame(); }
    assert_eq!(g.walkaway_inhibit, 6);
    assert!(g.script_run.is_some() && g.msgbox_cancelable && g.menu.is_none());
}

#[test]
fn stopped_script_menus_do_not_consume_sign_cancel_input_and_resume_from_their_task() {
    for entry in ["StoppedYesNo", "StoppedMultichoice", "StoppedGrid"] {
        for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
            let mut g = game();
            declare(&mut g, engine, entry, "UNUSED", false);
            let native = native_bank(&g);
            idle(&mut g);
            assert!(!g.script_input_context_enabled(), "{entry} {engine:?} must stop the primary context");
            assert!(g.field_controls_locked());
            let cursor = g.script_run.as_ref().unwrap().frames.clone();
            let inhibit = g.walkaway_inhibit;
            let tile = g.actor.tile();
            let mut away = InputState::new();
            away.press(GbButton::Start);
            away.press(GbButton::Right);
            for _ in 0..12 { g.update(&away); away.begin_frame(); }
            assert_eq!(g.walkaway_inhibit, inhibit, "stopped context never polls sign cancellation");
            assert_eq!(g.script_run.as_ref().unwrap().frames, cursor);
            assert!(g.menu.is_none());
            assert_eq!(g.actor.tile(), tile);
            let mut b = InputState::new();
            b.press(GbButton::B);
            g.update(&b);
            assert!(g.script_input_context_enabled(), "answer task explicitly enables its caller");
            assert!(g.field_controls_locked());
            assert_eq!(g.vars.get("VAR_TEMP_4"), 0, "task cannot recursively execute bytecode");
            idle(&mut g);
            assert_eq!(g.vars.get("VAR_TEMP_4"), 1);
            assert!(g.script_run.is_none() && !g.field_controls_locked());
            if engine == ScriptEngine::Legacy { assert_eq!(native_bank(&g), native); }
        }
    }
}

#[test]
fn script_list_waitstate_stops_until_its_task_enables_the_next_script_pass() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        let mut g = game();
        declare(&mut g, engine, "StoppedList", "UNUSED", false);
        let native = native_bank(&g);
        let mut a = InputState::new();
        a.press(GbButton::A);
        g.update(&a);
        assert_eq!(g.vars.get("VAR_TEMP_3"), 1, "ListMenu special returns inline before waitstate");
        assert!(!g.script_input_context_enabled(), "{engine:?}: waitstate stops the caller");
        assert!(g.field_controls_locked());
        assert_eq!(g.script_overlay_kind(), Some("list_menu"), "creation task does not sample A");
        let pc = g.script_run.as_ref().unwrap().frames.clone();
        let inhibit = g.walkaway_inhibit;
        let tile = g.actor.tile();
        let mut away = InputState::new();
        away.press(GbButton::Start);
        away.press(GbButton::Right);
        for _ in 0..12 { g.update(&away); away.begin_frame(); }
        assert_eq!(g.script_run.as_ref().unwrap().frames, pc);
        assert_eq!(g.walkaway_inhibit, inhibit);
        assert_eq!(g.actor.tile(), tile);
        assert!(g.menu.is_none());
        let mut b = InputState::new();
        b.press(GbButton::B);
        g.update(&b);
        assert_eq!(g.vars.get("VAR_RESULT"), 127);
        assert!(g.script_input_context_enabled(), "answer task explicitly enables its caller");
        assert!(g.field_controls_locked());
        assert_eq!(g.script_run.as_ref().unwrap().frames, pc, "RunTasks does not execute bytecode");
        assert_eq!(g.vars.get("VAR_TEMP_4"), 0);
        idle(&mut g);
        assert_eq!(g.vars.get("VAR_TEMP_4"), 1);
        assert!(g.script_run.is_none() && !g.field_controls_locked());
        if engine == ScriptEngine::Legacy { assert_eq!(native_bank(&g), native); }
    }
}

#[test]
fn easy_chat_initialization_starts_in_the_opening_field_task_pass() {
    fn original_row(g: &FireRedGame, row: &serde_json::Value, clock: u64) {
        let chat = g.profile_chat.as_ref().unwrap().debug_snapshot();
        let id = chat["field_task"].as_u64().unwrap();
        let task = &g.native_field_tasks.pool.slots[id as usize];
        let actual = [u64::from(chat["owner"]["task"] == "Run"),
            chat["owner"]["state"].as_u64().unwrap(), id,
            g.native_field_tasks.total_active_count() as u64, u64::from(task.priority),
            g.play_frames - clock, u64::from(chat["graphics"]["fade"]["active"] == true)];
        let expected = [1, 2, 3, 4, 5, 12, 13].map(|i| row[i].as_u64().unwrap());
        assert_eq!(actual, expected, "original entry milestone: {row}");
        assert_eq!(task.function, if actual[0] == 0 {Function::InitEasyChat} else {Function::RunEasyChat});
        let effects = chat["effects"].as_array().unwrap();
        for effect in ["AnimateSprites", "BuildOamBuffer", "UpdatePaletteFade"] {
            assert_eq!(effects.iter().filter(|e| **e == effect).count(),
                usize::from(row[0] != 0), "only a completed callback has a tail: {effect}");
        }
    }
    let oracle: serde_json::Value = serde_json::from_str(include_str!(
        "../../../assets/easy_chat_entry_native.json")).unwrap();
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        for kind in [0, 14] {
            let rows = oracle["cases"].as_array().unwrap().iter()
                .find(|case| case["type"] == kind).unwrap()["rows"].as_array().unwrap();
            let mut g = FireRedGame::new("PewterCity_PokemonCenter_1F").unwrap();
            declare(&mut g, engine, "InlineEasyChat", "UNUSED", false);
            g.vars.set("VAR_0x8004", kind);
            let clock = g.play_frames;
            idle(&mut g);
            let chat = g.profile_chat.as_ref().unwrap().debug_snapshot();
            assert_eq!(chat["owner"]["task"], "Init", "the opening RunTasks already owns Easy Chat: {engine:?}/{kind}");
            assert_eq!(chat["owner"]["state"], 4, "initialization is waiting for real graphics DMA");
            assert_eq!(chat["graphics"]["dma_pending"], true);
            assert!(g.screen_fade.is_none(), "Init reset the script's just-started global palette fade");
            assert_eq!(g.play_frames, clock, "the old field callback has not returned during DMA");
            assert_eq!(g.vars.get("VAR_TEMP_3"), 1);
            assert_eq!(g.vars.get("VAR_TEMP_4"), 0);
            original_row(&g, &rows[0], clock);
            let mut fb = dotzuki_engine::render::FrameBuffer::new(
                dotzuki_engine::render_config::RenderConfig::new(240, 160),
                dotzuki_engine::render::Rgba::BLACK);
            g.draw(&mut fb);
            g.draw(&mut fb);
            assert_eq!(g.profile_chat.as_ref().unwrap().debug_snapshot(), chat,
                "drawing does not drain DMA or continue the task");
            let keys = input_keys_snapshot();
            let pc = g.script_run.as_ref().unwrap().frames.clone();
            let clocks = (g.rng.calls(), g.sfx.frame());
            let mut interrupted_input = InputState::new();
            interrupted_input.press(GbButton::Start);
            interrupted_input.press(GbButton::A);
            g.update(&interrupted_input);
            assert_eq!(input_keys_snapshot(), keys, "DMA continuation must not ReadKeys again");
            assert_eq!(g.script_run.as_ref().unwrap().frames, pc);
            assert_eq!(g.play_frames, clock + 1);
            assert_eq!((g.rng.calls(), g.sfx.frame()), (clocks.0 + 1, clocks.1 + 1));
            original_row(&g, &rows[1], clock);
            let chat = g.profile_chat.as_ref().unwrap().debug_snapshot();
            assert_eq!(chat["owner"]["task"], "Run");
            assert_eq!(chat["owner"]["state"], 0, "changing task callbacks does not run the new callback inline");
            assert!(chat["graphics"]["fade"].is_null());
            idle(&mut g);
            let chat = g.profile_chat.as_ref().unwrap().debug_snapshot();
            assert_eq!(chat["owner"]["state"], 1);
            assert_eq!(chat["graphics"]["fade"]["active"], true);
            assert_eq!(g.play_frames, clock + 2);
            original_row(&g, &rows[2], clock);
        }
    }
}

impl FireRedGame {
    /// Explicit unit fixture at the original field callback's DMA boundary.
    pub(crate) fn easy_chat_opening_fixture(kind: u16) -> Self {
        let mut game = Self::new("PewterCity_PokemonCenter_1F").unwrap();
        declare(&mut game, ScriptEngine::Legacy, "InlineEasyChat", "UNUSED", false);
        game.vars.set("VAR_0x8004", kind);
        idle(&mut game);
        game
    }
}

#[test]
fn easy_chat_special_returns_inline_and_retains_the_following_palette_predicate() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        for kind in [0, 14] {
            let mut g = FireRedGame::new("PewterCity_PokemonCenter_1F").unwrap();
            declare(&mut g, engine, "InlineEasyChat", "UNUSED", false);
            g.vars.set("VAR_0x8004", kind);
            idle(&mut g);
            assert_eq!(g.vars.get("VAR_TEMP_3"), 1, "ShowEasyChatScreen is inline: {engine:?}/{kind}");
            assert_eq!(g.vars.get("VAR_TEMP_4"), 0);
            assert!(g.script_input_context_enabled(), "there is no waitstate in Common_ShowEasyChatScreen");
            assert_eq!(g.script_run.as_ref().unwrap().frames.last().unwrap().1, 3);
            assert!(g.profile_chat.is_some());
            for _ in 0..120 { idle(&mut g); }
            assert_eq!(g.vars.get("VAR_TEMP_4"), 0, "Easy Chat CB2 must not poll the suspended field palette");
        }
    }
}

#[test]
fn easy_chat_return_rebuilds_field_then_polls_palette_before_continue_script_task() {
    fn key(g:&mut FireRedGame,b:GbButton) {
        assert!(g.profile_chat.as_ref().unwrap().ready_for_input());
        let mut input=InputState::new();input.press(b);g.update(&input);
        for frame in 0..4096 {
            idle(g);
            if g.profile_chat.as_ref().unwrap().ready_for_input() {return;}
            assert!(frame<4095,"editor command must finish");
        }
    }
    for engine in [ScriptEngine::Legacy,ScriptEngine::Native] {
        for kind in [0,14] {
            let mut g=FireRedGame::new("PewterCity_PokemonCenter_1F").unwrap();
            declare(&mut g,engine,"InlineEasyChat","UNUSED",false);
            g.vars.set("VAR_0x8004",kind);
            for frame in 0..4096 {
                idle(&mut g);
                if g.profile_chat.as_ref().is_some_and(|c|c.ready_for_input()) {break;}
                assert!(frame<4095);
            }
            let position=g.actor.tile();
            let pc=g.script_run.as_ref().unwrap().frames.clone();
            key(&mut g,GbButton::B);key(&mut g,GbButton::Up);
            let mut input=InputState::new();input.press(GbButton::A);g.update(&input);
            let (mut dispatch,mut loading,mut fading,mut poll_success,mut before_task)=(false,false,false,false,false);
            for frame in 0..4096 {
                let Some(chat)=g.profile_chat.as_ref() else {break;};
                let debug=chat.debug_snapshot();
                let r=&debug["field_return"];
                if debug["field_scene"]=="ReturnCallback" {dispatch=true;}
                if r["stage"].as_u64().is_some_and(|n|n<5) {
                    loading=true;assert_eq!(g.script_run.as_ref().unwrap().frames,pc);
                }
                if r["palette_active"]==true {fading=true;assert_eq!(g.vars.get("VAR_TEMP_4"),0);}
                let inactive=r["stage"]==5 && r["palette_active"]==false;
                if let Some(id)=r["continue_task"].as_u64() {
                    let t=&g.native_field_tasks.pool.slots[id as usize];
                    assert!(t.active&&t.function==Function::ContinueScript);assert_eq!(t.priority,10);
                }
                // Keep START/right down through reconstruction; scene input
                // must not move the actor or open another field menu.
                let mut held=InputState::new();held.press(GbButton::Start);held.press(GbButton::Right);
                g.update(&held);
                if inactive&&!poll_success {
                    assert_eq!(g.vars.get("VAR_TEMP_4"),0,"native-success yields before bytecode");
                    poll_success=true;
                } else if poll_success&&g.vars.get("VAR_TEMP_4")==1 {before_task=true;}
                assert_eq!(g.actor.tile(),position);assert!(g.menu.is_none());
                assert!(frame<4095,"actual task must return");
            }
            assert!(dispatch&&loading&&fading&&poll_success&&before_task);
            assert!(g.profile_chat.is_none());assert_eq!(g.vars.get("VAR_RESULT"),0);
            assert!(g.script_input_context_enabled()&&g.field_controls_locked());
            idle(&mut g);
            let mut b=InputState::new();b.press(GbButton::B);g.update(&b);
            for _ in 0..5 {idle(&mut g);}
            assert!(g.script_run.is_none()&&!g.field_controls_locked());
            assert!(g.script_gaps.is_empty(),"{:?}",g.script_gaps);
        }
    }
}

#[test]
fn easy_chat_profile_readback_uses_the_native_autoscroll_field_message() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        let mut g = FireRedGame::new("PewterCity_PokemonCenter_1F").unwrap();
        declare(&mut g, engine, "EasyChatMessage", "UNUSED", false);
        g.vars.set("VAR_0x8004", 0);
        g.easy_chat_profile = vec!["LINK".into(); 4];
        g.easy_chat_profile_native_hints = Some([Some(0x0209); 4]);
        g.update(&InputState::new());
        assert!(g.dialogue.is_none(), "ShowEasyChatMessage uses the shared raw field printer");
        assert_eq!(g.native_field_message.box_type, field_message_game::BoxType::AutoScroll);
        assert_eq!(g.native_field_message.debug()["registrations"], 1);
        assert_eq!(g.vars.get("VAR_TEMP_3"), 0, "waitmessage observes the real printer");
        for _ in 0..600 {
            idle(&mut g);
            if g.script_run.is_none() { break; }
        }
        assert_eq!(g.vars.get("VAR_TEMP_3"), 1);
        assert!(g.script_run.is_none());
    }
}

#[test]
fn shop_quit_task_enables_stopped_caller_without_executing_the_next_opcode() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        for quit_row in [false, true] {
            let mut g = FireRedGame::new("CeruleanCity_Mart").unwrap();
            g.teleport(2, 4);
            declare(&mut g, engine, "StoppedShop", "UNUSED", false);
            let native = native_bank(&g);
            idle(&mut g);
            assert!(!g.script_input_context_enabled(), "pokemart stops {engine:?}");
            let task = &g.native_field_tasks.pool.slots[usize::from(g.shop.as_ref().unwrap().field_task.unwrap())];
            assert!(task.active && task.function == Function::ShopMenu);
            assert_eq!(task.priority, 8);
            let pc = g.script_run.as_ref().unwrap().frames.clone();
            if quit_row {
                for _ in 0..2 {
                    let mut down = InputState::new(); down.press(GbButton::Down);
                    g.update(&down); idle(&mut g);
                }
            }
            let mut quit = InputState::new();
            quit.press(if quit_row {GbButton::A} else {GbButton::B});
            quit.press(GbButton::Start);
            g.update(&quit);
            assert!(g.shop.is_none() && g.menu.is_none());
            assert!(g.script_input_context_enabled() && g.field_controls_locked());
            assert_eq!(g.script_run.as_ref().unwrap().frames, pc);
            assert_eq!(g.vars.get("VAR_TEMP_3"), 0);
            idle(&mut g);
            assert_eq!(g.vars.get("VAR_TEMP_3"), 1);
            assert!(g.script_run.is_none() && !g.field_controls_locked());
            if engine == ScriptEngine::Legacy { assert_eq!(native_bank(&g), native); }
        }
    }
}

#[test]
fn shop_buy_and_sell_return_keep_both_script_engines_stopped_until_quit() {
    use shop_menu::ShopPhase;
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        for sell in [false, true] {
            let mut g = FireRedGame::new("CeruleanCity_Mart").unwrap();
            g.teleport(2, 4);
            declare(&mut g, engine, "StoppedShop", "UNUSED", false);
            idle(&mut g);
            let pc = g.script_run.as_ref().unwrap().frames.clone();
            if sell {
                let mut down = InputState::new(); down.press(GbButton::Down);
                g.update(&down); idle(&mut g);
            }
            let mut a = InputState::new(); a.press(GbButton::A);g.update(&a);
            for frame in 0..1000 {
                idle(&mut g);
                assert!(!g.script_input_context_enabled() && g.field_controls_locked());
                assert_eq!(g.script_run.as_ref().unwrap().frames,pc);
                let shop=g.shop.as_ref().unwrap();
                let ready=if sell {shop.inventory.as_ref().is_some_and(|i|i.ready())} else {shop.buy_ready()};
                if ready {break;}
                assert!(frame<999,"shop loader must finish");
            }
            let mut b = InputState::new(); b.press(GbButton::B);g.update(&b);
            for frame in 0..2000 {
                idle(&mut g);
                assert!(!g.script_input_context_enabled() && g.field_controls_locked());
                assert_eq!(g.script_run.as_ref().unwrap().frames,pc);
                if g.shop.as_ref().unwrap().phase==ShopPhase::Entry {break;}
                assert!(frame<1999,"return loader and actual printer must finish");
            }
            g.update(&b);
            assert!(g.shop.is_none() && g.script_input_context_enabled());
            assert_eq!(g.vars.get("VAR_TEMP_3"),0);
            idle(&mut g);
            assert_eq!(g.vars.get("VAR_TEMP_3"),1);
            assert!(g.script_run.is_none());
        }
    }
}

#[test]
fn losing_shop_resources_never_counts_as_a_script_completion() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        let mut g = FireRedGame::new("CeruleanCity_Mart").unwrap();
        g.teleport(2, 4);
        declare(&mut g, engine, "StoppedShop", "UNUSED", false);
        idle(&mut g);
        let pc = g.script_run.as_ref().unwrap().frames.clone();
        // Explicit resource-loss fault, not a successful shop exit.
        g.shop = None;
        g.native_field_tasks.reset();
        for _ in 0..20 { idle(&mut g); }
        assert!(!g.script_input_context_enabled() && g.field_controls_locked());
        assert_eq!(g.script_run.as_ref().unwrap().frames, pc);
        assert_eq!(g.vars.get("VAR_TEMP_3"), 0);
    }
}

#[test]
fn ship_departure_special_returns_inline_and_finish_task_resumes_next_script_callback() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        let mut g = FireRedGame::new("SSAnne_Exterior").unwrap();
        g.teleport(32, 13);
        declare(&mut g, engine, "StoppedShip", "UNUSED", false);
        let native = native_bank(&g);
        idle(&mut g);
        assert_eq!(g.vars.get("VAR_TEMP_3"), 1, "departure special returns inline");
        assert!(!g.script_input_context_enabled(), "waitstate stops {engine:?}");
        let pc = g.script_run.as_ref().unwrap().frames.clone();
        let tile = g.actor.tile();
        let mut keys = InputState::new();
        keys.press(GbButton::Start);
        keys.press(GbButton::Right);
        for frame in 1..3000 {
            g.update(&keys);
            keys.begin_frame();
            assert_eq!(g.script_run.as_ref().unwrap().frames, pc, "task does not run bytecode");
            assert_eq!(g.actor.tile(), tile);
            assert!(g.menu.is_none() && g.field_controls_locked());
            if g.script_input_context_enabled() { break; }
            assert!(frame < 2999, "actual departure task must finish");
        }
        assert_eq!(g.vars.get("VAR_TEMP_4"), 0);
        assert_eq!(g.sfx.recent().iter().filter(|s|s.name=="SE_SS_ANNE_HORN").count(),2);
        idle(&mut g);
        assert_eq!(g.vars.get("VAR_TEMP_4"), 1);
        assert!(g.script_run.is_none() && !g.field_controls_locked());
        if engine == ScriptEngine::Legacy { assert_eq!(native_bank(&g), native); }
    }
}

#[test]
fn losing_ship_tasks_never_counts_as_a_script_completion() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        let mut g = FireRedGame::new("SSAnne_Exterior").unwrap();
        g.teleport(32, 13);
        declare(&mut g, engine, "StoppedShip", "UNUSED", false);
        idle(&mut g);
        let pc = g.script_run.as_ref().unwrap().frames.clone();
        // Explicit resource-loss fault, not a successful scene or playthrough.
        g.native_field_tasks.reset();
        g.native_init_field_message_box();
        for _ in 0..200 { idle(&mut g); }
        assert!(!g.script_input_context_enabled());
        assert!(g.field_controls_locked());
        assert_eq!(g.script_run.as_ref().unwrap().frames, pc);
        assert_eq!(g.vars.get("VAR_TEMP_4"), 0);
    }
}

#[test]
fn shake_and_elevator_waitstate_resume_only_from_the_completion_task() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        for (entry, callbacks) in [("StoppedElevator", 48), ("StoppedShake", 8)] {
            let mut g = game();
            declare(&mut g, engine, entry, "UNUSED", false);
            let native = native_bank(&g);
            idle(&mut g);
            assert_eq!(g.vars.get("VAR_TEMP_3"), 1, "{entry}: special returns inline");
            assert!(!g.script_input_context_enabled(), "{engine:?} {entry}: waitstate stops");
            let pc = g.script_run.as_ref().unwrap().frames.clone();
            let tile = g.actor.tile();
            let mut keys = InputState::new();
            keys.press(GbButton::Start);
            keys.press(GbButton::Right);
            for _ in 1..callbacks - 1 {
                g.update(&keys);
                keys.begin_frame();
                assert!(!g.script_input_context_enabled());
                assert_eq!(g.script_run.as_ref().unwrap().frames, pc);
                assert_eq!(g.actor.tile(), tile);
                assert!(g.menu.is_none());
            }
            idle(&mut g);
            assert!(g.script_input_context_enabled(), "completion task explicitly enables");
            assert!(g.field_controls_locked());
            assert_eq!(g.script_run.as_ref().unwrap().frames, pc, "RunTasks cannot execute bytecode");
            assert_eq!(g.vars.get("VAR_TEMP_4"), 0);
            idle(&mut g);
            assert_eq!(g.vars.get("VAR_TEMP_4"), 1);
            assert!(g.script_run.is_none() && !g.field_controls_locked());
            if engine == ScriptEngine::Legacy { assert_eq!(native_bank(&g), native); }
        }
    }
}

#[test]
fn losing_camera_tasks_never_counts_as_a_script_completion() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        let mut g = game();
        declare(&mut g, engine, "StoppedElevator", "UNUSED", false);
        idle(&mut g);
        let pc = g.script_run.as_ref().unwrap().frames.clone();
        // Explicit resource-loss fault, not a successful scene or playthrough.
        g.native_field_tasks.reset();
        for _ in 0..200 { idle(&mut g); }
        assert!(!g.script_input_context_enabled());
        assert!(g.field_controls_locked());
        assert_eq!(g.script_run.as_ref().unwrap().frames, pc);
        assert_eq!(g.vars.get("VAR_TEMP_4"), 0);
    }
}

#[test]
fn shake_completion_does_not_consume_the_callers_concurrent_delay() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        let mut g = game();
        declare(&mut g, engine, "ShakeDuringDelay", "UNUSED", false);
        let native = native_bank(&g);
        for callback in 1..=61 {
            idle(&mut g);
            assert_eq!(g.vars.get("VAR_TEMP_4"), 0, "{engine:?} callback {callback}");
            assert!(g.script_input_context_enabled());
            let remaining = if engine == ScriptEngine::Native { u32::from(g.native_script.pause) }
                else { g.script_run.as_ref().unwrap().delay };
            assert_eq!(remaining, 61 - callback);
        }
        idle(&mut g);
        assert_eq!(g.vars.get("VAR_TEMP_4"), 1);
        assert!(g.script_run.is_none() && !g.field_controls_locked());
        if engine == ScriptEngine::Legacy { assert_eq!(native_bank(&g), native); }
    }
}

#[test]
fn script_list_suspend_redraw_and_input_are_separate_task_callbacks() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        let mut g = game();
        declare(&mut g, engine, "ResumeList", "UNUSED", false);
        idle(&mut g);
        let created = g.script_list_menu.debug(&g.native_field_tasks).unwrap();
        let list = created["list_task"].as_u64().unwrap() as usize;
        let handler = created["handler"].as_u64().unwrap() as usize;
        assert_eq!(g.native_field_tasks.pool.slots[list].priority, 0);
        assert_eq!(g.native_field_tasks.pool.slots[handler].priority, 8);
        let mut a = InputState::new(); a.press(GbButton::A);
        g.update(&a);
        assert_eq!(g.script_list_menu.phase(&g.native_field_tasks), Some(Function::ScriptListSuspend));
        assert_eq!(g.script_list_menu.position(), Some((0,0)), "suspend retains window and cursor");
        assert!(g.native_field_tasks.pool.slots[list].active, "suspend retains ListMenuDummyTask0");
        assert!(g.script_list_menu.arrows().is_none());
        assert!(g.script_input_context_enabled());
        assert_eq!(g.vars.get("VAR_TEMP_3"), 0);
        idle(&mut g);
        assert_eq!(g.vars.get("VAR_TEMP_3"), 1);
        let mut b = InputState::new(); b.press(GbButton::B);
        g.update(&b); // acknowledges the caller's ordinary button predicate
        for _ in 0..4 {
            if g.script_list_menu.phase(&g.native_field_tasks) == Some(Function::ScriptListRedraw) { break; }
            idle(&mut g);
        }
        assert_eq!(g.script_list_menu.phase(&g.native_field_tasks), Some(Function::ScriptListRedraw));
        assert!(!g.script_input_context_enabled());
        assert!(g.script_list_menu.arrows().is_none());
        // Task_RedrawScrollArrowsAndWaitInput only recreates the arrows and
        // changes its function. A fresh B in this callback is not an answer.
        g.update(&b);
        assert_eq!(g.script_list_menu.phase(&g.native_field_tasks), Some(Function::ScriptListInput));
        assert_eq!(g.script_list_menu.arrows().unwrap().debug()["up_phase"], 0);
        assert_eq!(g.vars.get("VAR_RESULT"), 0);
        assert_eq!(g.vars.get("VAR_TEMP_4"), 0);
        assert!(!g.script_input_context_enabled());
        g.update(&b); // held B is not replayed when input becomes active
        assert!(g.script_list_menu.position().is_some());
        assert_eq!(g.script_list_menu.arrows().unwrap().debug()["up_phase"], 8);
        idle(&mut g);
        g.update(&b);
        assert_eq!(g.vars.get("VAR_RESULT"), 127);
        assert!(g.script_input_context_enabled());
        assert!(g.script_list_menu.position().is_none());
        assert!(!g.native_field_tasks.pool.slots[list].active);
        assert!(!g.native_field_tasks.pool.slots[handler].active);
        assert_eq!(g.vars.get("VAR_TEMP_4"), 0);
        idle(&mut g);
        assert_eq!(g.vars.get("VAR_TEMP_4"), 1);
        assert!(g.script_run.is_none() && !g.field_controls_locked());
    }
}

#[test]
fn release_unfreezes_objects_without_unlocking_the_running_context() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        let mut g = game();
        declare(&mut g, engine, "ReleaseThenDelay", "UNUSED", false);
        let tile = g.actor.tile();
        idle(&mut g);
        assert!(g.script_input_context_enabled());
        assert!(g.field_controls_locked(), "releaseall does not call UnlockPlayerFieldControls");
        while g.script_run.is_some() {
            let mut right = InputState::new();
            right.press(GbButton::Right);
            g.update(&right);
            assert_eq!(g.actor.tile(), tile);
        }
        assert!(!g.field_controls_locked(), "ScriptContext shutdown unlocks the field");
        assert_eq!(g.vars.get("VAR_TEMP_4"), 1);
    }
}

#[test]
fn vertical_multichoice_waits_for_palette_but_grid_samples_its_creation_callback() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        for (entry, grid) in [("StoppedMultichoice", false), ("StoppedGrid", true)] {
            let mut g = game();
            declare(&mut g, engine, entry, "UNUSED", false);
            g.start_screen_fade("FADE_TO_BLACK", 2); // declared concurrent palette task
            let mut a = InputState::new();
            a.press(GbButton::A);
            g.update(&a);
            assert_eq!(g.multichoice.is_none(), grid, "{entry} {engine:?}");
            assert_eq!(g.vars.get("VAR_TEMP_4"), 0, "even a birth-frame selection cannot run its continuation");
            if grid {
                assert!(g.script_input_context_enabled());
                idle(&mut g);
                assert_eq!(g.vars.get("VAR_TEMP_4"), 1);
            } else {
                assert!(!g.script_input_context_enabled());
                for _ in 0..100 {
                    if g.screen_fade.is_none() { break; }
                    idle(&mut g);
                }
                assert!(g.screen_fade.is_none());
                assert!(g.multichoice.is_some(), "birth-frame A was not queued through the fade");
                let mut b = InputState::new();
                b.press(GbButton::B);
                g.update(&b);
                assert!(g.multichoice.is_none());
                assert_eq!(g.vars.get("VAR_RESULT"), 127);
                assert_eq!(g.vars.get("VAR_TEMP_4"), 0);
                idle(&mut g);
                assert_eq!(g.vars.get("VAR_TEMP_4"), 1);
            }
        }
    }
}

#[test]
fn legacy_release_closes_native_previous_window_as_the_same_global_hide_primitive() {
    let mut g = game();
    declare(
        &mut g,
        ScriptEngine::Native,
        "Printer",
        "PREVIOUS NATIVE",
        false,
    );
    for _ in 0..200 {
        if g.script_run.is_none() {
            break;
        }
        idle(&mut g);
    }
    assert_eq!(p(&g)["script_owner"], "Native");
    assert!(g.script_field_display_present());
    declare(&mut g, ScriptEngine::Legacy, "Release", "UNUSED", false);
    idle(&mut g);
    assert_eq!(g.vars.get("VAR_TEMP_4"), 2);
    assert!(p(&g)["frame_cpu"].is_null());
    assert!(p(&g)["script_owner"].is_null());
    assert!(g.native_field_message.hidden());
    assert!(!g.script_lock);
}

#[test]
fn busy_show_string_var4_ignores_invalid_unused_source_before_any_expansion() {
    let mut g = game();
    declare(
        &mut g,
        ScriptEngine::Legacy,
        "BusySpecial",
        "BAD{UNKNOWN_UNUSED}",
        false,
    );
    idle(&mut g);
    assert_eq!(p(&g)["source"], "gDaycareText_GetAlong");
    assert!(g.legacy_field_text.fault.is_none() && !g.script_debugger.paused);
    assert_eq!(
        p(&g)["registrations"],
        1,
        "ignored ShowStringVar4 did not register or retry"
    );
    assert_eq!(wait(&g), Some(ScriptWait::FieldPrinter));
    for _ in 0..400 {
        if g.script_run.is_none() {
            break;
        }
        idle(&mut g);
    }
    assert_eq!(g.vars.get("VAR_TEMP_4"), 1);
    assert!(g.legacy_field_text.fault.is_none());
    assert_eq!(p(&g)["registrations"], 1);
}

#[test]
fn actual_scripted_wild_battle_return_initializes_old_field_window_before_caller_resumes() {
    let mut g = game();
    let mut mon = Mon::new(&g.pokedex, "CHARIZARD", 100, &["FLAMETHROWER"]);
    mon.ot_id = g.trainer_id;
    g.party = vec![mon]; // declared owned initial party
    declare(
        &mut g,
        ScriptEngine::Legacy,
        "BattleReturn",
        "BEFORE BATTLE",
        false,
    );
    for _ in 0..400 {
        if wait(&g) == Some(ScriptWait::Button) {
            break;
        }
        idle(&mut g);
    }
    assert_eq!(wait(&g), Some(ScriptWait::Button));
    assert!(p(&g)["frame_visible"].is_string());
    assert!(g.native_field_message.hidden());
    let mut saw_battle = false;
    let mut returned = false;
    for callback in 0..12000 {
        let mut input = InputState::new();
        if callback % 2 == 0 {
            input.press(GbButton::A);
        }
        g.update(&input);
        saw_battle |= g.battle.is_some();
        if saw_battle
            && g.battle.is_none()
            && g.pending_encounter.is_none()
            && g.encounter_intro.is_none()
        {
            returned = true;
            break;
        }
    }
    assert!(
        saw_battle && returned,
        "real battle/return required, not a synthetic resource reset"
    );
    assert_eq!(g.battle_outcome, 1, "actual ordinary victory");
    let after = p(&g);
    assert_eq!(after["box_type"], 0);
    assert!(
        after["printer"].is_null()
            && after["frame_visible"].is_null()
            && after["frame_cpu"].is_null(),
        "{after}"
    );
    assert!(task(&g, Function::DrawFieldMessage).is_none());
    for _ in 0..50 {
        if g.vars.get("VAR_TEMP_4") == 1 {
            break;
        }
        idle(&mut g);
    }
    assert_eq!(
        g.vars.get("VAR_TEMP_4"),
        1,
        "same actual waiting caller resumed"
    );
}

#[test]
fn actual_double_transition_retires_active_field_task_only_at_callback_handoff() {
    let mut g = game();
    g.party = vec![
        Mon::new(&g.pokedex, "CHARIZARD", 100, &["FLAMETHROWER"]),
        Mon::new(&g.pokedex, "BLASTOISE", 100, &["SURF"]),
    ];
    for mon in &mut g.party {
        mon.ot_id = g.trainer_id;
    }
    declare(
        &mut g,
        ScriptEngine::Legacy,
        "DoubleEntry",
        "A{PAUSE_UNTIL_PRESS}",
        false,
    );
    // The original no-intro common script still executes reveal_trainer and
    // waitmovement. Even a missing selected object yields through the native
    // success callback before bytecode can start the transition.
    let mut saw_movement_wait=false;
    for _ in 0..120 {
        if g.trainer_intro.is_some() {break;}
        idle(&mut g);
        saw_movement_wait|=g.script_run.as_ref().is_some_and(|r|
            matches!(r.wait,ScriptWait::Movement {..}));
        if saw_movement_wait && g.trainer_intro.is_none() {
            assert_eq!(p(&g)["callback_scope"],"Overworld");
            assert!(task(&g,Function::DrawFieldMessage).is_some());
        }
    }
    assert!(saw_movement_wait,"real original waitmovement was observed");
    assert!(g.double_battle.is_some() && g.trainer_intro.is_some());
    assert_eq!(p(&g)["callback_scope"], "Overworld");
    assert!(
        task(&g, Function::DrawFieldMessage).is_some(),
        "constructor did not eat field transition tasks"
    );
    for _ in 0..2000 {
        if g.trainer_intro.is_none() {
            break;
        }
        idle(&mut g);
    }
    assert!(g.trainer_intro.is_none() && g.double_battle.is_some());
    idle(&mut g); // actual first DB callback
    let after = p(&g);
    assert_eq!(after["callback_scope"], "DoubleBattle");
    assert!(after["printer"].is_null() && after["frame_visible"].is_null());
    assert!(task(&g, Function::DrawFieldMessage).is_none());
    for _ in 0..5 {
        idle(&mut g);
        assert_eq!(
            p(&g),
            after,
            "no per-frame reset or old field printer tick inside DB"
        );
    }
}

#[test]
fn actual_early_rival_return_initializes_old_field_window_before_waiting_caller() {
    let mut g = game();
    let mut mon = Mon::new(&g.pokedex, "CHARIZARD", 100, &["FLAMETHROWER"]);
    mon.ot_id = g.trainer_id;
    g.party = vec![mon]; // declared owned party, before starting any script/battle
    declare(
        &mut g,
        ScriptEngine::Legacy,
        "EarlyRivalReturn",
        "BEFORE RIVAL",
        false,
    );
    for _ in 0..400 {
        if wait(&g) == Some(ScriptWait::Button) {
            break;
        }
        idle(&mut g);
    }
    assert_eq!(wait(&g), Some(ScriptWait::Button));
    assert!(p(&g)["frame_visible"].is_string());
    assert!(g.native_field_message.hidden());
    let mut saw_battle = false;
    let mut returned = false;
    for callback in 0..12000 {
        let mut input = InputState::new();
        if callback % 2 == 0 {
            input.press(GbButton::A);
        }
        g.update(&input);
        saw_battle |= g
            .battle
            .as_ref()
            .is_some_and(|battle| battle.trainer_id.as_deref() == Some("RIVAL_OAKS_LAB_SQUIRTLE"));
        if saw_battle && g.battle.is_none() && g.trainer_intro.is_none() {
            returned = true;
            break;
        }
    }
    assert!(
        saw_battle && returned,
        "actual early-rival fight/return required"
    );
    assert_eq!(g.battle_outcome, 1);
    assert_eq!(
        g.vars.get("VAR_RESULT"),
        0,
        "real early-rival win, not beaten"
    );
    assert!(g
        .defeated_trainers
        .iter()
        .any(|id| id == "RIVAL_OAKS_LAB_SQUIRTLE"));
    assert!(g.whiteout_blackout.is_none());
    assert!(g.early_rival_battle.is_none());
    let after = p(&g);
    assert_eq!(after["box_type"], 0);
    assert!(
        after["printer"].is_null()
            && after["frame_visible"].is_null()
            && after["frame_cpu"].is_null(),
        "early-rival returns before the normal-single return block: {after}"
    );
    assert!(task(&g, Function::DrawFieldMessage).is_none());
    for _ in 0..50 {
        if g.vars.get("VAR_TEMP_4") == 1 {
            break;
        }
        idle(&mut g);
    }
    assert_eq!(g.vars.get("VAR_TEMP_4"), 1, "same waiting caller resumed");
}

#[test]
fn diploma_both_script_engines_stop_and_warp_exit_unlocks_without_resuming_bytecode() {
    for engine in [ScriptEngine::Legacy,ScriptEngine::Native] {
        let mut g=FireRedGame::new("CeladonCity_Condominiums_3F").unwrap();
        g.teleport(3,9);g.text_speed=2;
        declare(&mut g,engine,"Diploma","",false);
        let native=native_bank(&g);
        g.update(&InputState::new());
        assert!(g.diploma.is_some());assert!(!g.script_input_context_enabled());
        let frames=g.script_run.as_ref().unwrap().frames.clone();
        for _ in 0..700 {
            if g.diploma.as_ref().unwrap().ready() {break;}
            g.update(&InputState::new());
            assert_eq!(g.script_run.as_ref().unwrap().frames,frames);
        }
        assert!(g.diploma.as_ref().unwrap().ready());
        let mut a=InputState::new();a.press(GbButton::A);g.update(&a);
        for _ in 0..150 {if g.diploma.is_none(){break;}g.update(&InputState::new());}
        assert!(g.diploma.is_none());assert!(!g.field_controls_locked());
        assert!(!g.script_input_context_enabled());assert_eq!(g.vars.get("VAR_TEMP_4"),0);
        if engine==ScriptEngine::Native {assert_eq!(g.native_script.status,native_script_game::Status::Waiting);}
        else {assert_eq!(native_bank(&g),native);}
        // New physical input must reach the next interaction after unlock.
        g.update(&InputState::new());
        let mut start=InputState::new();start.press(GbButton::Start);g.update(&start);
        for _ in 0..20 {if g.menu.is_some(){break;}g.update(&InputState::new());}
        assert!(g.menu.is_some(),"returned field accepts START");
        assert!(g.script_gaps.is_empty(),"{:?}",g.script_gaps);
    }
}

#[test]
fn deoxys_triangle_waitstate_is_stopped_until_the_actual_wait_task_enables_it() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        for reset in [false, true] {
            let mut g = FireRedGame::new("BirthIsland_Exterior").unwrap();
            g.teleport(15, 13);
            if reset {
                g.vars.set("VAR_DEOXYS_INTERACTION_NUM", 1);
                g.vars.set("VAR_DEOXYS_INTERACTION_STEP_COUNTER", 5);
            }
            declare(&mut g, engine, "DeoxysTriangle", "", false);
            let native = native_bank(&g);
            idle(&mut g);
            assert_eq!(g.vars.get("VAR_TEMP_3"), 1, "special returns inline");
            assert!(!g.script_input_context_enabled(), "waitstate must stop {engine:?}");
            let pc = g.script_run.as_ref().unwrap().frames.clone();
            let tile = g.actor.tile();
            for frame in 1..100 {
                let mut input = InputState::new();
                input.press(GbButton::Start);
                input.press(GbButton::Right);
                g.update(&input);
                assert_eq!(g.script_run.as_ref().unwrap().frames, pc);
                assert_eq!(g.actor.tile(), tile);
                assert!(g.menu.is_none() && g.field_controls_locked());
                if g.script_input_context_enabled() { break; }
                assert!(frame < 99, "triangle wait task must finish");
            }
            assert_eq!(g.vars.get("VAR_TEMP_4"), 0);
            idle(&mut g);
            assert_eq!(g.vars.get("VAR_TEMP_4"), 1);
            assert!(g.script_run.is_none() && !g.field_controls_locked());
            if engine == ScriptEngine::Legacy { assert_eq!(native_bank(&g), native); }
        }
    }
}

#[test]
fn deoxys_triangle_awakened_and_final_touch_resume_after_the_interaction_task() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        for awakened in [false, true] {
            let mut g = FireRedGame::new("BirthIsland_Exterior").unwrap();
            g.vars.set("VAR_DEOXYS_INTERACTION_NUM", 10);
            if awakened { g.set_flag("FLAG_SYS_DEOXYS_AWAKENED"); }
            declare(&mut g, engine, "DeoxysTriangle", "", false);
            idle(&mut g);
            assert!(g.has_flag("FLAG_SYS_DEOXYS_AWAKENED"));
            assert_eq!(g.vars.get("VAR_RESULT"), if awakened { 3 } else { 2 });
            assert_eq!(g.vars.get("VAR_TEMP_4"), 0, "no bytecode inside task callback");
            assert!(g.script_input_context_enabled());
            idle(&mut g);
            assert_eq!(g.vars.get("VAR_TEMP_4"), 1);
            assert!(g.script_run.is_none() && !g.field_controls_locked());
        }
    }
}

#[test]
fn seagallop_destinations_use_the_stopped_multichoice_task_and_next_script_pass() {
    for engine in [ScriptEngine::Legacy,ScriptEngine::Native] {
        let mut g=game();
        g.vars.set("VAR_0x8004",3);
        declare(&mut g,engine,"SeagallopDestinations","",false);
        let native=native_bank(&g);
        idle(&mut g);
        assert_eq!(g.vars.get("VAR_TEMP_3"),1,"the special returns inline");
        assert!(!g.script_input_context_enabled(),"the following waitstate stops {engine:?}");
        assert!(task(&g,Function::FieldMultichoice).is_some());
        let pc=g.script_run.as_ref().unwrap().frames.clone();
        let mut input=InputState::new();input.press(GbButton::B);g.update(&input);
        assert_eq!(g.vars.get("VAR_RESULT"),127);
        assert_eq!(g.script_run.as_ref().unwrap().frames,pc);
        assert_eq!(g.vars.get("VAR_TEMP_4"),0);
        assert!(g.script_input_context_enabled());
        idle(&mut g);
        assert_eq!(g.vars.get("VAR_TEMP_4"),1);
        assert!(g.script_run.is_none()&&!g.field_controls_locked());
        if engine==ScriptEngine::Legacy {assert_eq!(native_bank(&g),native);}
    }
}

#[test]
fn seagallop_destinations_wait_for_palette_and_use_original_a_b_priority() {
    for engine in [ScriptEngine::Legacy,ScriptEngine::Native] {
        let mut g=game();
        g.vars.set("VAR_0x8004",3);
        g.start_screen_fade("FADE_FROM_BLACK",2);
        declare(&mut g,engine,"SeagallopDestinations","",false);
        idle(&mut g);
        let mut input=InputState::new();input.press(GbButton::A);input.press(GbButton::B);
        g.update(&input);
        assert_eq!(g.vars.get("VAR_RESULT"),firered_data::multichoice::SCR_MENU_UNSET,"palette fade blocks selection");
        for _ in 0..200 {if g.screen_fade.is_none(){break;}idle(&mut g);}
        assert!(g.screen_fade.is_none());
        let sounds=g.sfx.recent().len();
        g.update(&input);
        assert_eq!(g.vars.get("VAR_RESULT"),0,"A wins over B in Menu_ProcessInput");
        assert_eq!(g.sfx.recent().len(),sounds+1,"confirmation plays SE_SELECT");
        assert_eq!(g.sfx.recent().back().unwrap().name,"SE_SELECT");
    }
}

#[test]
fn seagallop_destinations_match_original_c_all_ports_pages_windows_and_answers() {
    let oracle:serde_json::Value=serde_json::from_str(include_str!("../../../assets/seagallop/menu.original.json")).unwrap();
    let cases=oracle["cases"].as_array().unwrap();assert_eq!(cases.len(),16);
    let mut answers=0;
    for case in cases {
        let origin=case["origin"].as_u64().unwrap() as u16;
        let page=case["page"].as_u64().unwrap() as u16;
        let mut g=game();g.vars.set("VAR_0x8004",origin);g.vars.set("VAR_0x8005",page);
        declare(&mut g,ScriptEngine::Legacy,"SeagallopDestinations","",false);idle(&mut g);
        let menu=g.multichoice.as_ref().unwrap();
        let (x,y,w,h)=menu.window();assert_eq!(serde_json::json!([x,y,w,h]),case["window"]);
        let expected:Vec<_>=case["rows"].as_array().unwrap().iter().map(|row|match row[0].as_u64().unwrap(){
            8=>firered_data::seagallop::other_label(),9=>firered_data::seagallop::exit_label(),
            id=>firered_data::seagallop::destination_name(id as u16).unwrap(),
        }).collect();
        assert_eq!(menu.rows(),expected);
        assert_eq!(menu.row_cursor(),0);assert_eq!(menu.row_count() as u64,case["cursor"][1].as_u64().unwrap());
        assert_eq!(g.vars.get("VAR_RESULT") as u64,case["unset"].as_u64().unwrap());
        let task=task(&g,Function::FieldMultichoice).unwrap();
        assert_eq!(serde_json::json!([task.priority,task.data[2],u8::from(menu.ignore_b),u8::from(menu.wrap)]),
            serde_json::json!(&case["task"].as_array().unwrap()[..4]));
        for (index,answer) in case["destinations"].as_array().unwrap().iter().enumerate(){
            let result=if index==menu.row_count(){127}else{index as u16};
            assert_eq!(firered_data::seagallop::selected_destination(page as u8,origin,result) as u64,answer.as_u64().unwrap());
            answers+=1;
        }
    }
    assert_eq!(answers,104);
}

#[test]
fn seagallop_destinations_missing_task_or_window_cannot_resume_script() {
    for engine in [ScriptEngine::Legacy,ScriptEngine::Native] {
        for lose_task in [false,true] {
            let mut g=game();declare(&mut g,engine,"SeagallopDestinations","",false);idle(&mut g);
            // Declared resource-loss fault, not an ordinary playthrough.
            if lose_task {
                let id=g.native_field_tasks.pool.slots.iter().position(|t|t.active&&t.function==Function::FieldMultichoice).unwrap();
                g.native_field_tasks.pool.destroy(id as u8);
            }else{g.multichoice=None;}
            let mut b=InputState::new();b.press(GbButton::B);
            for _ in 0..8 {g.update(&b);idle(&mut g);}
            assert!(!g.script_input_context_enabled());
            assert_eq!(g.vars.get("VAR_TEMP_4"),0);
            assert_eq!(g.vars.get("VAR_RESULT"),firered_data::multichoice::SCR_MENU_UNSET);
        }
    }
}

#[test]
fn seagallop_destinations_quest_recap_skips_the_window_after_clearing_result() {
    for engine in [ScriptEngine::Legacy,ScriptEngine::Native] {
        let mut g=game();g.vars.set("VAR_RESULT",42);
        declare(&mut g,engine,"SeagallopDestinations","",true);idle(&mut g);
        assert_eq!(g.vars.get("VAR_RESULT"),firered_data::multichoice::SCR_MENU_UNSET);
        assert!(g.multichoice.is_none());
        assert!(task(&g,Function::FieldMultichoice).is_none());
        assert_eq!(g.vars.get("VAR_TEMP_3"),0,"avoid-display owns the aborted script");
    }
}

#[test]
fn both_engines_oak_rating_prints_before_fanfare_and_waits_for_a_new_button() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        let mut g = game();
        g.vars.set("VAR_0x8004", 1);
        declare(&mut g, engine, "OakRating", "", false);
        idle(&mut g);
        assert_eq!(g.vars.get("VAR_TEMP_3"), 1, "the special returned inline");
        assert_eq!(g.vars.get("VAR_RESULT"), 0);
        assert_eq!(p(&g)["source"], "PokedexRating_Text_LessThan10");
        assert!(!g.sfx.fanfare_task_active());
        for frame in 0..2000 {
            if g.sfx.fanfare_task_active() { break; }
            let mut input = InputState::new();
            if p(&g)["printer"]["waiting_new_ab"] == true && frame % 2 == 0 { input.press(GbButton::A); }
            g.update(&input);
            assert!(g.dialogue.is_none());
        }
        assert!(g.sfx.fanfare_task_active(), "EOS must lead directly to the fanfare");
        assert_eq!(p(&g)["printer"]["active"], false);
        assert_eq!(g.vars.get("VAR_TEMP_4"), 0);
        for _ in 0..600 { idle(&mut g); }
        assert!(!g.sfx.fanfare_task_active());
        assert_eq!(g.vars.get("VAR_TEMP_4"), 0, "EOS and music completion are not button presses");
        let mut key = InputState::new(); key.press(GbButton::B); g.update(&key);
        for _ in 0..4 { idle(&mut g); }
        assert_eq!(g.vars.get("VAR_TEMP_4"), 1);
        assert!(g.script_run.is_none());
    }
}

#[test]
fn both_engines_oak_rating_busy_message_keeps_existing_printer_but_sets_result() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        let mut g = game();
        g.vars.set("VAR_0x8004", 151);
        g.show_script_field_message(text::authored_source("BUSY{PAUSE_UNTIL_PRESS}").unwrap(), false, engine, Some("BusyFixture".into())).unwrap();
        declare(&mut g, engine, "OakRating", "", false);
        idle(&mut g);
        assert_eq!(g.vars.get("VAR_RESULT"), 1);
        assert_eq!(g.vars.get("VAR_TEMP_3"), 1);
        assert_eq!(p(&g)["source"], "BusyFixture");
        assert_eq!(p(&g)["registrations"], 1);
        assert!(g.dialogue.is_none());
    }
}
