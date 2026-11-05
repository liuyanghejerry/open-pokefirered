use super::super::{input_dispatch, native_script_game, ScriptRun};
use super::*;
use dotzuki_renderer::input::InputState;
use firered_data::{
    object_scripts::{Script, Stmt},
    Mon,
};
use std::{collections::HashMap, sync::OnceLock};

fn game() -> FireRedGame {
    let mut g = FireRedGame::new("FourIsland_PokemonDayCare").unwrap();
    for flag in ["oak_intro_seen", "pika_intro_seen", "starter_chosen"] {
        g.story_flags.push(flag.into());
    }
    g.set_flag("FLAG_SYS_POKEMON_GET");
    for (second, nickname, personality) in [(false, "FIRST", 255), (true, "SECOND", 0)] {
        let mut mon = Mon::new(&g.pokedex, "RATTATA", 20, &["TACKLE"]);
        mon.nickname = nickname.into();
        mon.personality = personality;
        let slot = DaycareSlot::store(mon, &g.pokedex);
        if second {
            g.daycare2 = Some(slot);
        } else {
            g.daycare_four_island = Some(slot);
        }
    }
    g
}

fn run(engine: ScriptEngine) -> ScriptRun {
    ScriptRun {
        ram: Default::default(),
        engine,
        label: "DaycareMenuFixture".into(),
        owner: None,
        frames: vec![("DaycareMenuFixture".into(), 0)],
        last_trainer: None,
        text_pointer: None,
        wait: ScriptWait::None,
        delay: 0,
    }
}

fn start_script(g: &mut FireRedGame, engine: ScriptEngine) {
    static SCRIPT: OnceLock<Script> = OnceLock::new();
    let script = SCRIPT.get_or_init(|| Script {
        runnable: true,
        stmts: HashMap::from([(
            "DaycareMenuFixture",
            vec![
                Stmt {
                    cmd: "special",
                    args: vec!["ShowDaycareLevelMenu"],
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
    g.native_script.fixture = Some(("DaycareMenuFixture", script));
    g.script_run = Some(run(engine));
    g.script_lock = true;
    if engine == ScriptEngine::Native {
        g.native_script_setup();
    }
    let _ = input_dispatch::read_keys(&InputState::new());
}

fn pixels(w: &TextWindow) -> Vec<u8> {
    (0..w.height())
        .flat_map(|y| (0..w.width()).map(move |x| w.at(x, y)))
        .collect()
}

#[test]
fn daycare_list_text_matches_original_c_printers_and_font_pixels() {
    let cases: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/daycare_menu/render.json"
    ))
    .unwrap();
    let expected = include_bytes!("../../../tests/fixtures/daycare_menu/windows.bin");
    let dex = Pokedex::shared();
    for (i, case) in cases.as_array().unwrap().iter().enumerate() {
        let slots: Vec<_> = case["mons"]
            .as_array()
            .unwrap()
            .iter()
            .map(|spec| {
                let sex = spec["gender"].as_u64().unwrap();
                let mut mon = Mon::new(
                    dex,
                    if sex == 255 { "PORYGON2" } else { "RATTATA" },
                    spec["level"].as_u64().unwrap() as u8,
                    &["TACKLE"],
                );
                mon.nickname = spec["nickname"].as_str().unwrap().into();
                mon.personality = if sex == 254 { 0 } else { 255 };
                DaycareSlot::store(mon, dex)
            })
            .collect();
        for (row, slot) in slots.iter().enumerate() {
            let raw: Vec<_> = case["prints"][row * 2]["raw"]
                .as_array()
                .unwrap()
                .iter()
                .map(|b| b.as_u64().unwrap() as u8)
                .collect();
            assert_eq!(nickname(slot, dex), raw, "case {i} row {row}");
        }
        let window = text_window([&slots[0], &slots[1]], dex).unwrap();
        let actual = pixels(&window);
        let target = &expected[i * 136 * 40..(i + 1) * 136 * 40];
        assert_eq!(
            actual.iter().zip(target).position(|(a, b)| a != b),
            None,
            "case {i}"
        );
    }
}

#[test]
fn daycare_list_shared_tasks_match_all_original_c_input_and_close_cases() {
    let oracle = include_bytes!("../../../tests/fixtures/daycare_menu/input.bin");
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        let mut g = game();
        for (case, expected) in oracle.chunks_exact(6).enumerate() {
            let row = (case / (1024 * 4)) as u16;
            let new = ((case / 4) % 1024) as u16;
            let repeat = [0, 64, 128, 192][case % 4];
            g.native_field_tasks.reset();
            // Unrelated tasks on either side of priority3 must survive.
            let before = g.native_field_tasks.pool.create(Function::Dummy, 2);
            let after = g.native_field_tasks.pool.create(Function::Dummy, 8);
            g.daycare_level_menu = Default::default();
            g.show_daycare_level_menu(engine);
            let session = g.daycare_level_menu.session.as_mut().unwrap();
            session.position.row = row;
            let (list, handler) = (session.list_task, session.handler_task);
            assert_eq!(g.native_field_tasks.pool.slots[list as usize].priority, 0);
            assert_eq!(
                g.native_field_tasks.pool.slots[handler as usize].priority,
                3
            );
            g.vars.set("VAR_RESULT", 77);
            g.native_script.status = native_script_game::Status::Waiting;
            let mut caller = run(engine);
            if engine == ScriptEngine::Legacy {
                caller.wait = ScriptWait::DaycareLevelMenu;
            }
            g.script_run = Some(caller);
            g.script_lock = false;
            input_dispatch::SOURCE_KEYS.with(|v| {
                let mut keys = v.get();
                keys.repeated = repeat;
                v.set(keys);
            });
            g.native_capture_field_message_input(&InputState::from_explicit_channels(new, 0, new));
            let sounds = g.sfx.total();
            let rng = (g.rng.state(), g.rng.calls());
            g.tick_native_field_tasks();
            let actual_row = g
                .daycare_level_menu
                .session
                .as_ref()
                .map_or(row, |s| s.position.row);
            let bits = u8::from(g.native_field_tasks.pool.slots[list as usize].active)
                | (u8::from(g.native_field_tasks.pool.slots[handler as usize].active) << 1)
                | (u8::from(g.daycare_level_menu.cpu.is_some()) << 2)
                | (u8::from(g.script_lock) << 3);
            let mut lifecycle = 0u16;
            for event in &g.daycare_level_menu.events {
                lifecycle = lifecycle * 10
                    + match *event {
                        "destroy_list" => 1,
                        "clear_window" => 2,
                        "remove_window" => 3,
                        "destroy_handler" => 4,
                        "enable" => 5,
                        _ => panic!("{event}"),
                    };
            }
            let bytes = lifecycle.to_le_bytes();
            assert_eq!(
                [
                    actual_row as u8,
                    g.vars.get("VAR_RESULT") as u8,
                    bits,
                    (g.sfx.total() - sounds) as u8,
                    bytes[0],
                    bytes[1]
                ],
                expected,
                "{engine:?}, row={row}, new={new:#x}, repeat={repeat:#x}"
            );
            assert_eq!((g.rng.state(), g.rng.calls()), rng);
            assert!(g.native_field_tasks.pool.slots[before as usize].active);
            assert!(g.native_field_tasks.pool.slots[after as usize].active);
            if engine == ScriptEngine::Native {
                assert_eq!(
                    g.native_script.status == native_script_game::Status::Running,
                    bits & 8 != 0
                );
            } else {
                assert_eq!(g.native_script.status, native_script_game::Status::Waiting);
                assert_eq!(
                    g.script_run.as_ref().unwrap().wait == ScriptWait::None,
                    bits & 8 != 0
                );
            }
        }
    }
}

#[test]
fn daycare_list_game_callback_publishes_then_resumes_on_the_next_callback() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        let mut g = game();
        start_script(&mut g, engine);
        g.update(&InputState::new());
        assert!(g.daycare_level_menu.active());
        assert!(g.daycare_level_menu.cpu.is_some());
        assert!(g.daycare_level_menu.visible.is_none());
        assert_eq!(g.vars.get("VAR_TEMP_4"), 0);
        g.update(&InputState::new());
        let first = pixels(&g.daycare_level_menu.visible.as_ref().unwrap().text);
        let mut down = InputState::new();
        down.press(GbButton::Down);
        g.update(&down);
        assert_eq!(
            g.daycare_level_menu.session.as_ref().unwrap().position.row,
            1
        );
        assert_eq!(
            pixels(&g.daycare_level_menu.visible.as_ref().unwrap().text),
            first
        );
        g.update(&InputState::new());
        let selected = pixels(&g.daycare_level_menu.visible.as_ref().unwrap().text);
        assert_ne!(first, selected);
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(240, 160),
            Rgba::BLACK,
        );
        let rng = (g.rng.state(), g.rng.calls());
        g.draw(&mut fb);
        let displayed = fb.data.clone();
        g.draw(&mut fb);
        assert_eq!(fb.data, displayed);
        assert_eq!((g.rng.state(), g.rng.calls()), rng);
        if let Ok(dir) = std::env::var("FIRERED_DAYCARE_MENU_CAPTURE") {
            fb.save_png(&std::path::Path::new(&dir).join(format!("{engine:?}.png")))
                .unwrap();
        }
        let sounds = g.sfx.total();
        let mut both = InputState::new();
        both.press(GbButton::A);
        both.press(GbButton::B);
        g.update(&both);
        assert_eq!(g.vars.get("VAR_RESULT"), 1, "A wins over B");
        assert_eq!(
            g.sfx.total(),
            sounds,
            "closing this original list is silent"
        );
        assert!(!g.daycare_level_menu.active());
        assert!(g.daycare_level_menu.cpu.is_none());
        assert_eq!(
            pixels(&g.daycare_level_menu.visible.as_ref().unwrap().text),
            selected
        );
        assert_eq!(
            g.vars.get("VAR_TEMP_4"),
            0,
            "RunTasks cannot execute script bytecode"
        );
        g.update(&InputState::new());
        assert!(g.daycare_level_menu.visible.is_none());
        assert_eq!(g.vars.get("VAR_TEMP_4"), 1);
        assert!(g.script_run.is_none());
        assert!(!g.script_lock);
    }
}

#[test]
fn daycare_list_repeats_held_directions_and_stops_at_the_edges() {
    let mut g = game();
    start_script(&mut g, ScriptEngine::Native);
    input_dispatch::set_key_repeat_start_delay(16);
    g.update(&InputState::new());
    let sounds = g.sfx.total();
    let mut up = InputState::new();
    up.press(GbButton::Up);
    for _ in 0..40 {
        g.update(&up);
    }
    assert_eq!(
        g.daycare_level_menu.session.as_ref().unwrap().position.row,
        0
    );
    assert_eq!(g.sfx.total(), sounds, "top edge is silent");
    let mut down = InputState::new();
    down.press(GbButton::Down);
    for _ in 0..40 {
        g.update(&down);
    }
    assert_eq!(
        g.daycare_level_menu.session.as_ref().unwrap().position.row,
        2
    );
    assert_eq!(g.sfx.total() - sounds, 2, "only actual moves sound");
    g.update(&InputState::new());
    let mut a = InputState::new();
    a.press(GbButton::A);
    g.update(&a);
    assert_eq!(g.vars.get("VAR_RESULT"), 2);
    assert!(!g.daycare_level_menu.active());
}

#[test]
fn daycare_list_field_resource_reset_does_not_answer_or_resume_a_stopped_script() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        let mut g = game();
        start_script(&mut g, engine);
        g.vars.set("VAR_RESULT", 77);
        g.update(&InputState::new());
        g.update(&InputState::new());
        assert!(g.daycare_level_menu.visible.is_some());
        // InitOverworldBgs/InitFieldMessageBox and ResetTasks are resource
        // boundaries. They cannot impersonate Task_HandleDaycareLevelMenuInput.
        g.native_init_field_message_box();
        g.native_field_tasks.reset();
        for _ in 0..3 {
            g.update(&InputState::new());
        }
        assert!(g.daycare_level_menu.visible.is_none());
        assert_eq!(g.vars.get("VAR_RESULT"), 77);
        assert_eq!(g.vars.get("VAR_TEMP_4"), 0);
        assert!(g.script_run.is_some());
        assert!(g.script_lock);
        if engine == ScriptEngine::Native {
            assert_eq!(g.native_script.status, native_script_game::Status::Waiting);
        } else {
            assert_eq!(
                g.script_run.as_ref().unwrap().wait,
                ScriptWait::DaycareLevelMenu
            );
        }
    }
}
