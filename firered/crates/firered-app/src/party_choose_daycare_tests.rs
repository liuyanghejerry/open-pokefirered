use super::*;
use firered_data::object_scripts::{Script, Stmt};
use std::{collections::HashMap, sync::OnceLock};

fn game() -> FireRedGame {
    let mut g = FireRedGame::new("Route5_PokemonDayCare").unwrap();
    g.party = [
        "CHARMANDER",
        "SQUIRTLE",
        "BULBASAUR",
        "PIDGEY",
        "RATTATA",
        "MEOWTH",
    ]
    .map(|name| Mon::new(&g.pokedex, name, 20, &["TACKLE"]))
    .to_vec();
    g.vars.set("VAR_0x8004", 0xbeef);
    g.vars.set("VAR_RESULT", 77);
    g.selected_party_order.enter(&g.party, 2).unwrap();
    let _ = super::super::read_keys(&InputState::new());
    g
}

fn script(g: &mut FireRedGame, engine: ScriptEngine) {
    static FIXTURE: OnceLock<Script> = OnceLock::new();
    let fixture = FIXTURE.get_or_init(|| Script {
        runnable: true,
        stmts: HashMap::from([(
            "DaycarePartyFixture",
            vec![
                Stmt {
                    cmd: "special",
                    args: vec!["ChooseSendDaycareMon"],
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
    g.native_script.fixture = Some(("DaycarePartyFixture", fixture));
    g.script_run = Some(ScriptRun {
        ram: Default::default(),
        engine,
        label: "DaycarePartyFixture".into(),
        owner: None,
        frames: vec![("DaycarePartyFixture".into(), 0)],
        last_trainer: None,
        text_pointer: None,
        wait: ScriptWait::None,
        delay: 0,
    });
    g.script_lock = true;
    if engine == ScriptEngine::Native {
        g.native_script_setup();
    }
}

fn wait(g: &mut FireRedGame, test: impl Fn(&PartyChooseHost) -> bool) {
    for _ in 0..1000 {
        if g.native_party_choose.as_deref().is_some_and(&test) {
            return;
        }
        g.update(&InputState::new());
    }
    panic!(
        "Day-Care owner timeout: {:?}",
        g.native_party_choose.as_deref().map(PartyChooseHost::debug)
    );
}

fn press(g: &mut FireRedGame, button: GbButton) {
    g.update(&InputState::new());
    let mut input = InputState::new();
    input.press(button);
    g.update(&input);
}

fn capture(g: &mut FireRedGame, name: &str) {
    let mut fb = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::BLACK,
    );
    let state = g.native_party_choose.as_deref().map(PartyChooseHost::debug);
    let rng = (g.rng.state(), g.rng.calls());
    g.draw(&mut fb);
    let pixels = fb.data.clone();
    g.draw(&mut fb);
    assert_eq!(fb.data, pixels);
    assert_eq!(
        g.native_party_choose.as_deref().map(PartyChooseHost::debug),
        state
    );
    assert_eq!((g.rng.state(), g.rng.calls()), rng);
    if let Ok(dir) = std::env::var("FIRERED_DAYCARE_PARTY_CAPTURE") {
        fb.save_png(&std::path::Path::new(&dir).join(format!("{name}.png")))
            .unwrap();
    }
}

fn original_task_id(task: Task) -> u8 {
    match task {
        Task::ChooseMon => 1,
        Task::TryCreateSelectionWindow => 2,
        Task::CloseParty => 3,
        _ => panic!("unexpected Day-Care callback: {task:?}"),
    }
}

#[test]
fn daycare_party_admission_selection_and_return_callbacks_match_original_c() {
    let cases: serde_json::Value = serde_json::from_str(include_str!(
        "../tests/fixtures/daycare_party/callbacks.json"
    ))
    .unwrap();
    for row in cases.as_array().unwrap() {
        let mut g = game();
        script(&mut g, ScriptEngine::Native);
        g.update(&InputState::new());
        let slot = row["input_slot"].as_u64().unwrap() as u8;
        let op = row["operation"].as_str().unwrap();
        if op == "choose" {
            let h = g.native_party_choose.as_ref().unwrap();
            assert_eq!(
                serde_json::json!([
                    1,
                    h.owner.context.party.menu_type,
                    h.owner.context.party.layout,
                    h.owner.context.party.action,
                    0,
                    h.owner.party_message,
                    original_task_id(h.owner.task),
                    1
                ]),
                row["init"]
            );
            assert_eq!(h.owner.callback, Callback::InitParty);
            assert_eq!(h.owner.context.party.slot, 0);
            assert_eq!(
                h.resources.debug()["palette_transfer_disabled"],
                row["transfer_disabled"] == 1
            );
            continue;
        }
        wait(&mut g, |h| h.resources.ready(&h.owner));
        {
            let h = g.native_party_choose.as_mut().unwrap();
            h.state.cursor.slot = slot;
        }
        if op == "summary_return" {
            let h = g.native_party_choose.as_mut().unwrap();
            h.scene = Scene::SummaryReturn;
            g.update(&InputState::new());
            let h = g.native_party_choose.as_ref().unwrap();
            assert_eq!(
                serde_json::json!([
                    1,
                    h.owner.context.party.menu_type,
                    255,
                    h.owner.context.party.action,
                    1,
                    h.owner.party_message,
                    original_task_id(h.owner.task),
                    1
                ]),
                row["init"]
            );
            assert_eq!(h.state.task, ChooseTask::RestoreActions);
            assert_eq!(
                h.resources.debug()["palette_transfer_disabled"],
                row["transfer_disabled"] == 1
            );
            assert_eq!(
                h.owner.context.party.slot,
                row["slot"].as_u64().unwrap() as u8
            );
            continue;
        }
        if op.starts_with("field_") {
            let mut returning = FieldReturn::new();
            returning.state = if op == "field_fade" { 3 } else { 5 };
            returning.weather_fading_in = op == "field_wait";
            let h = g.native_party_choose.as_mut().unwrap();
            h.returning = Some(returning);
            h.scene = Scene::FieldReturn;
            g.update(&InputState::new());
            let resumed = row["field"][3] == 1;
            assert_eq!(g.native_party_choose.is_none(), resumed, "{op}");
            assert_eq!(
                g.native_script.status == native_script_game::Status::Running,
                resumed,
                "{op}"
            );
            assert_eq!(
                g.vars.get("VAR_TEMP_4"),
                0,
                "only the callback enables; it never runs bytecode"
            );
            if op == "field_fade" {
                let r = g
                    .native_party_choose
                    .as_ref()
                    .unwrap()
                    .returning
                    .as_ref()
                    .unwrap();
                assert!(r.weather_fading_in);
                assert_eq!(
                    r.fade.as_ref().unwrap().bg_coeff(),
                    row["fade"][2].as_u64().unwrap() as u8
                );
            }
            continue;
        }
        let extra = if op == "cancel" { 0 } else { 1 }; // action-list A primitive precedes the C cursor callback
        if op != "cancel" {
            press(&mut g, GbButton::A);
            let cursor = match op {
                "store" => 0,
                "summary" => 1,
                "cancel_actions" => 2,
                _ => unreachable!(),
            };
            for _ in 0..cursor {
                press(&mut g, GbButton::Down);
            }
        }
        let sounds = g.sfx.total();
        press(
            &mut g,
            if op == "cancel" {
                GbButton::B
            } else {
                GbButton::A
            },
        );
        let h = g.native_party_choose.as_ref().unwrap();
        assert_eq!(
            g.vars.get("VAR_0x8004"),
            row["result"].as_u64().unwrap() as u16,
            "{op}, {slot}"
        );
        assert_eq!(
            h.state.cursor.slot,
            row["slot"].as_u64().unwrap() as u8,
            "{op}, {slot}"
        );
        assert_eq!(
            g.sfx.total() - sounds,
            row["sounds"].as_u64().unwrap() as u32 + extra,
            "{op}, {slot}"
        );
        assert_eq!(
            original_task_id(h.owner.task),
            row["task"].as_u64().unwrap() as u8,
            "{op}, {slot}"
        );
        assert_eq!(h.state.summary_requested, row["summary"] == 1);
        assert_eq!(h.resources.fade_active(), row["fade"][0] == 1);
        assert_eq!(g.vars.get("VAR_RESULT"), 77);
        assert_eq!(g.selected_party_order.native_indices(), [3, 0, 0]);
        assert!(g.daycare.is_none());
    }
}

#[test]
fn daycare_party_loader_ignores_held_opening_input_and_cancel_waits_for_field_return() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        let mut g = game();
        script(&mut g, engine);
        let before = g.party.clone();
        let mut a = InputState::new();
        a.press(GbButton::A);
        for _ in 0..150 {
            g.update(&a);
        }
        let h = g.native_party_choose.as_ref().unwrap();
        assert!(h.resources.ready(&h.owner));
        assert_eq!(h.state.task, ChooseTask::Picker);
        assert_eq!(h.resources.context.party.menu_type, 6);
        assert_eq!(g.menu.as_ref().unwrap().message, "Choose a POKéMON.");
        assert_eq!(g.vars.get("VAR_0x8004"), 0xbeef);
        assert!(
            g.sfx
                .recent()
                .iter()
                .all(|e| e.id != firered_data::sfx::SE_SELECT),
            "opening input must not reach the retired StartMenu picker"
        );
        capture(&mut g, &format!("ready-{engine:?}"));
        press(&mut g, GbButton::B);
        assert_eq!(g.vars.get("VAR_0x8004"), 7);
        assert_eq!(g.vars.get("VAR_TEMP_4"), 0);
        assert!(g.native_party_choose.is_some());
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
        assert_eq!(g.party, before);
        assert_eq!(g.selected_party_order.native_indices(), [3, 0, 0]);
        assert!(g.script_run.is_none());
    }
}

#[test]
fn daycare_party_summary_changes_the_selected_mon_without_accepting_fade_input() {
    let mut g = game();
    g.party[0].hp = 0; // Day-Care permits selecting fainted mons; the field script checks the remaining party.
    g.party[1].is_egg = true;
    g.begin_native_daycare_choose();
    wait(&mut g, |h| h.resources.ready(&h.owner));
    press(&mut g, GbButton::A);
    assert_eq!(
        g.native_party_choose.as_ref().unwrap().state.actions,
        ["STORE", "SUMMARY", "CANCEL"]
    );
    g.update(&InputState::new());
    capture(&mut g, "store-menu");
    press(&mut g, GbButton::Down);
    press(&mut g, GbButton::A);
    wait(&mut g, |h| h.scene == Scene::Summary);
    for _ in 0..240 {
        g.update(&InputState::new());
    }
    capture(&mut g, "summary");
    press(&mut g, GbButton::Down);
    for _ in 0..120 {
        g.update(&InputState::new());
    }
    capture(&mut g, "egg-summary");
    press(&mut g, GbButton::B);
    wait(&mut g, |h| {
        h.scene == Scene::Party && h.state.task == ChooseTask::Actions
    });
    let h = g.native_party_choose.as_ref().unwrap();
    assert_eq!(h.state.cursor.slot, 1);
    assert_eq!(h.state.actions, ["SUMMARY", "CANCEL"]);
    assert_eq!(h.owner.task, Task::SelectionInput);
    assert!(h.resources.fade_active());
    let mut a = InputState::new();
    a.press(GbButton::A);
    for _ in 0..80 {
        g.update(&a);
    }
    let h = g.native_party_choose.as_ref().unwrap();
    assert_eq!(h.scene, Scene::Party);
    assert_eq!(h.state.task, ChooseTask::Actions);
    assert!(!h.state.summary_requested);
    assert_eq!(g.vars.get("VAR_0x8004"), 0xbeef);
    capture(&mut g, "summary-return-egg");
    press(&mut g, GbButton::B);
    assert_eq!(g.menu.as_ref().unwrap().message, "Choose a POKéMON.");
}
