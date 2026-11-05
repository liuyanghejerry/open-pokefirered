use super::*;
use firered_data::object_scripts::{Script, Stmt};
use std::{collections::HashMap, sync::OnceLock};

fn fixture(relearner: bool, engine: ScriptEngine) -> FireRedGame {
    static SINGLE: OnceLock<Script> = OnceLock::new();
    static RELEARNER: OnceLock<Script> = OnceLock::new();
    let script = if relearner { &RELEARNER } else { &SINGLE }.get_or_init(|| Script {
        runnable: true,
        stmts: HashMap::from([(
            "ScriptPartyFixture",
            vec![
                Stmt {
                    cmd: "special",
                    args: vec![if relearner {
                        "ChooseMonForMoveRelearner"
                    } else {
                        "ChoosePartyMon"
                    }],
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
    let mut g = FireRedGame::new("FuchsiaCity_House3").unwrap();
    g.party = vec![
        Mon::new(&g.pokedex, "CHARMANDER", 20, &["SCRATCH", "GROWL"]),
        Mon::new(&g.pokedex, "PIDGEY", 10, &["TACKLE"]),
    ];
    g.vars.set("VAR_0x8004", 0xbeef);
    g.vars.set("VAR_0x8005", 0xcafe);
    g.vars.set("VAR_RESULT", 77);
    g.native_script.fixture = Some(("ScriptPartyFixture", script));
    g.script_run = Some(ScriptRun {
        ram: Default::default(),
        engine,
        label: "ScriptPartyFixture".into(),
        owner: None,
        frames: vec![("ScriptPartyFixture".into(), 0)],
        last_trainer: None,
        text_pointer: None,
        wait: ScriptWait::None,
        delay: 0,
    });
    g.script_lock = true;
    if engine == ScriptEngine::Native {
        g.native_script_setup();
    }
    let _ = super::super::read_keys(&InputState::new());
    g
}

fn press(g: &mut FireRedGame, button: GbButton) {
    g.update(&InputState::new());
    let mut input = InputState::new();
    input.press(button);
    g.update(&input);
}

fn wait_ready(g: &mut FireRedGame) {
    for _ in 0..1000 {
        if g.native_party_choose
            .as_ref()
            .is_some_and(|h| h.resources.ready(&h.owner))
        {
            return;
        }
        g.update(&InputState::new());
    }
    panic!("script Party loader did not finish");
}

fn capture(g: &mut FireRedGame, name: &str) {
    let mut fb = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::BLACK,
    );
    let snapshot = |g: &FireRedGame| {
        let h = g.native_party_choose.as_ref().unwrap();
        (
            h.debug(),
            h.entering.as_ref().map(|e| {
                (
                    e.fade.active(),
                    e.fade.bg_coeff(),
                    e.fade.obj_coeff(),
                    e.visible,
                )
            }),
            g.rng.state(),
            g.rng.calls(),
        )
    };
    let before = snapshot(g);
    g.draw(&mut fb);
    let pixels = fb.data.clone();
    g.draw(&mut fb);
    assert_eq!(fb.data, pixels);
    assert_eq!(
        snapshot(g),
        before,
        "drawing cannot run Party callbacks or palette updates"
    );
    if let Ok(dir) = std::env::var("FIRERED_SCRIPT_PARTY_CAPTURE") {
        fb.save_png(&std::path::Path::new(&dir).join(format!("{name}.png")))
            .unwrap();
    }
}

#[test]
fn script_party_entry_keeps_field_tasks_and_publishes_palette_before_party_callback() {
    use crate::field_tasks::Function;
    for relearner in [false, true] {
        let mut g = fixture(relearner, ScriptEngine::Native);
        let wing = g.native_field_tasks.pool.create(Function::WingFlapSound, 8);
        let mut a = InputState::new();
        a.press(GbButton::A);
        g.update(&a);
        let task = g
            .native_field_tasks
            .pool
            .slots
            .iter()
            .position(|t| t.active && t.function == Function::ChoosePartyMon)
            .unwrap();
        assert_eq!(g.native_field_tasks.pool.slots[task].priority, 10);
        assert_eq!(
            g.native_field_tasks.pool.slots[task].data[0],
            if relearner { 7 } else { 3 }
        );
        let mut frames = 0;
        let mut split_banks = false;
        while !g.native_party_choose_owns_callback() {
            assert!(
                g.menu.is_none(),
                "the field fade precedes menu initialization"
            );
            let entry = g
                .native_party_choose
                .as_ref()
                .unwrap()
                .entering
                .as_ref()
                .unwrap();
            let active = entry.fade.active();
            let cpu = (entry.fade.bg_coeff(), entry.fade.obj_coeff());
            split_banks |= cpu.0 != cpu.1;
            let tasks = g.native_field_tasks.pool.slots[usize::from(wing)].data[1];
            if frames == 6 {
                capture(&mut g, &format!("field-fade-{relearner}"));
            }
            g.update(&a);
            assert_eq!(
                g.native_field_tasks.pool.slots[usize::from(wing)].data[1],
                tasks + 1
            );
            if active {
                let h = g.native_party_choose.as_ref().unwrap();
                assert_eq!(
                    h.scene,
                    Scene::FieldEntry,
                    "RunTasks observes the preceding palette state"
                );
                assert_eq!(
                    h.entering.as_ref().unwrap().visible,
                    cpu,
                    "VBlank publishes before the field callback"
                );
            }
            frames += 1;
            assert!(frames < 100);
        }
        assert!(split_banks);
        assert!(!g.native_field_tasks.pool.slots[task].active);
        let h = g.native_party_choose.as_ref().unwrap();
        assert_eq!(h.owner.callback, Callback::InitParty);
        assert!(h.resources.debug()["palette_transfer_disabled"] == true);
        assert!(
            !h.resources.initialized,
            "new main callback waits for the next invocation"
        );
        for _ in 0..200 {
            g.update(&a);
        }
        let h = g.native_party_choose.as_ref().unwrap();
        assert!(h.resources.ready(&h.owner));
        assert_eq!(h.state.cursor.slot, 0);
        assert_eq!(h.state.task, ChooseTask::Picker);
        assert_eq!(
            g.vars.get("VAR_0x8004"),
            0xbeef,
            "opening A cannot select a mon"
        );
        assert!(g
            .sfx
            .recent()
            .iter()
            .all(|e| e.id != firered_data::sfx::SE_SELECT));
        capture(&mut g, &format!("picker-{relearner}"));
        press(&mut g, GbButton::Start);
        g.update(&InputState::new());
        let mut both = InputState::new();
        both.press(GbButton::A);
        both.press(GbButton::B);
        g.update(&both);
        assert_eq!(
            g.vars.get("VAR_0x8004"),
            0xbeef,
            "START and simultaneous A+B are ignored by this picker"
        );
        assert_eq!(g.native_party_choose.as_ref().unwrap().state.cursor.slot, 0);
    }
}

#[test]
fn script_party_callbacks_match_original_c_for_both_types_all_slots_and_eggs() {
    use crate::field_tasks::Function;
    let rows: serde_json::Value = serde_json::from_str(include_str!(
        "../tests/fixtures/script_party/callbacks.json"
    ))
    .unwrap();
    for row in rows.as_array().unwrap() {
        let relearner = row["type"] == 7;
        let op = row["operation"].as_str().unwrap();
        let slot = row["slot"].as_u64().unwrap() as usize;
        let mut g = fixture(relearner, ScriptEngine::Native);
        if matches!(op, "begin" | "wait" | "ready") {
            g.update(&InputState::new());
            if op == "wait" {
                g.update(&InputState::new());
            }
            if op == "ready" {
                for _ in 0..100 {
                    if g.native_party_choose_owns_callback() {
                        break;
                    }
                    g.update(&InputState::new());
                }
            }
            let h = g.native_party_choose.as_ref().unwrap();
            assert_eq!(g.script_lock, row["locked"] == 1);
            assert_eq!(
                h.resources.debug()["palette_transfer_disabled"],
                row["transfer_disabled"] == 1
            );
            let task = g
                .native_field_tasks
                .pool
                .slots
                .iter()
                .find(|t| t.active && t.function == Function::ChoosePartyMon);
            assert_eq!(task.is_some(), row["task"][0] == 1);
            if let Some(t) = task {
                assert_eq!(t.priority, row["task"][2].as_u64().unwrap() as u8);
                assert_eq!(t.data[0], row["task"][3].as_i64().unwrap() as i16);
            } else {
                assert_eq!(h.owner.callback, Callback::InitParty);
                assert_eq!(
                    serde_json::json!([
                        1,
                        h.owner.context.party.menu_type,
                        h.owner.context.party.layout,
                        h.owner.context.party.action,
                        0,
                        h.owner.party_message,
                        u8::from(h.owner.task == Task::ChooseMon),
                        u8::from(h.owner.context.party.exit_callback == Callback::Host(0))
                    ]),
                    row["init"]
                );
            }
            continue;
        }
        let count = row["count"].as_u64().unwrap() as usize;
        let mut mon = g.party[0].clone();
        if count == 0 {
            mon.is_egg = true;
        } else {
            // Make a real learnset with the requested count; the oracle's count
            // service is a stub, so this comparison covers when/whether it is used.
            let growth = g.pokedex.growth();
            for level in 1..=100 {
                let all = growth.relearner_moves(&mon.species, level, &[]);
                if all.len() >= count && all.len() <= count + 4 {
                    mon.level = level;
                    mon.moves = all[..all.len() - count]
                        .iter()
                        .map(|m| (m.to_string(), 1))
                        .collect();
                    break;
                }
            }
        }
        g.party = vec![mon; 6];
        assert_eq!(g.relearner_count(slot), count as u16);
        let before = g.party.clone();
        wait_ready(&mut g);
        g.native_party_choose.as_mut().unwrap().state.cursor.slot = slot as u8;
        let sounds = g.sfx.total();
        press(
            &mut g,
            if op == "choose" {
                GbButton::A
            } else {
                GbButton::B
            },
        );
        let h = g.native_party_choose.as_ref().unwrap();
        assert_eq!(
            serde_json::json!([g.vars.get("VAR_0x8004"), g.vars.get("VAR_0x8005")]),
            row["result"],
            "{row}"
        );
        assert_eq!(
            g.sfx.total() - sounds,
            row["sounds"].as_u64().unwrap() as u32
        );
        assert_eq!(h.owner.task == Task::CloseParty, row["close"] == 1);
        assert!(
            h.state.actions.is_empty(),
            "CHOOSE_AND_CLOSE never opens an action menu"
        );
        assert_eq!(h.resources.fade_active(), row["fade"][0] == 1);
        assert_eq!(g.vars.get("VAR_TEMP_4"), 0);
        assert_eq!(g.vars.get("VAR_RESULT"), 77);
        assert_eq!(g.party, before);
    }
}

#[test]
fn script_party_cancel_writes_native_slot_before_restoring_field_and_resuming_script() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        for relearner in [false, true] {
            let mut g = fixture(relearner, engine);
            let before = g.party.clone();
            for _ in 0..200 {
                g.update(&InputState::new());
            }
            assert_eq!(g.vars.get("VAR_0x8004"), 0xbeef);
            press(&mut g, GbButton::B);
            assert_eq!(
                g.vars.get("VAR_0x8004"),
                7,
                "HandleChooseMonCancel writes SLOT_CANCEL"
            );
            assert_eq!(g.vars.get("VAR_0x8005"), 0xcafe);
            assert_eq!(g.vars.get("VAR_TEMP_4"), 0);
            assert!(
                g.native_party_choose.is_some(),
                "exit fade and field reconstruction still own the callback"
            );
            for _ in 0..1000 {
                if g.native_party_choose.is_none() {
                    break;
                }
                assert_eq!(g.vars.get("VAR_TEMP_4"), 0);
                g.update(&InputState::new());
            }
            assert!(g.native_party_choose.is_none());
            assert_eq!(g.vars.get("VAR_TEMP_4"), 0);
            g.update(&InputState::new());
            assert_eq!(g.vars.get("VAR_TEMP_4"), 1);
            assert_eq!(g.vars.get("VAR_RESULT"), 77);
            assert_eq!(g.party, before);
        }
    }
}
