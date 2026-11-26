//! Independent complete original-C count4 input/task trace (8192 cases).
//! Additional palette/sDelay source-leaf rows are intentionally not claimed
//! as Rust palette/delay coverage by this pure menu comparison.
use super::*;

fn original_rows() -> Vec<Vec<u32>> {
    include_str!("../../../../../assets/recreation-photo-printer/oracle/multichoice-input-001/trace.csv")
        .lines()
        .skip(1)
        .map(|line| line.split(',').map(|v| v.parse::<u32>().unwrap()).collect())
        .collect()
}
fn source_buttons(mask: u32) -> Vec<GbButton> {
    [
        (1, GbButton::A),
        (2, GbButton::B),
        (4, GbButton::Select),
        (8, GbButton::Start),
        (16, GbButton::Right),
        (32, GbButton::Left),
        (64, GbButton::Up),
        (128, GbButton::Down),
        (256, GbButton::R),
        (512, GbButton::L),
    ]
    .into_iter()
    .filter_map(|(bit, button)| (mask & bit != 0).then_some(button))
    .collect()
}
#[test]
fn photo_multichoice_original_C_all8192_count4_keys_priorities_wrap_cancel_and_select_sounds() {
    let rows = original_rows();
    assert_eq!(rows.len(), 8192);
    let labels = ["NORMAL", "BLACK", "PINK", "SEPIA"].map(str::to_string);
    let (mut sounds, mut selected) = (0u32, 0u32);
    for row in rows {
        assert_eq!(row.len(), 24);
        let mut menu = ScriptMultichoice::new(&labels, 21, 0, row[1] != 0);
        menu.set_cursor(row[0] as u8);
        let result = menu.update(&source_buttons(row[2]));
        let expected = (row[6] == 0).then_some(row[7] as u16);
        assert_eq!(
            result,
            expected,
            "original task result input={:?}",
            &row[..5]
        );
        assert_eq!(
            menu.row_cursor(),
            row[5] as usize,
            "original cursor input={:?}",
            &row[..5]
        );
        let actual_sounds = menu.take_select_sounds();
        assert_eq!(
            u32::from(actual_sounds),
            row[8],
            "original PlaySE count input={:?}",
            &row[..5]
        );
        assert_eq!(
            menu.take_select_sounds(),
            0,
            "already forwarded effects must not repeat"
        );
        // These are independently observed original C task/window/VM columns,
        // not a claim that the pure Rust menu owns windows or ScriptContext.
        assert_eq!(
            row[17], 0,
            "original bytecode never re-enters after RunTasks same callback"
        );
        assert_eq!(
            row[20],
            u32::from(result.is_some()),
            "original nextcallback bytecode eligibility"
        );
        assert_eq!(row[9], row[6]);
        for col in [10, 11, 12, 14] {
            assert_eq!(row[col], u32::from(result.is_some()));
        }
        if result.is_none() {
            assert_eq!(menu.update(&[]), None);
            assert_eq!(menu.row_cursor(), row[5] as usize);
            assert_eq!(u32::from(menu.take_select_sounds()), row[23] - row[8]);
        }
        sounds += u32::from(actual_sounds);
        selected += u32::from(result.is_some());
    }
    assert_eq!(sounds, 6656);
    assert_eq!(selected, 5120);
}

fn empty_callback(game: &mut FireRedGame) {
    game.update_processed(&InputState::new());
}
fn physical_edge(game: &mut FireRedGame, buttons: &[GbButton]) {
    let mut input = InputState::new();
    for &button in buttons {
        input.press(button);
    }
    game.update_processed(&input);
}

// Original bare message->waitmessage does not ask the player for a final
// EOS acknowledgement. A fresh A on the later multichoice creation callback
// legitimately selects NORMAL in its same RunTasks pass, so do not invent it.
fn photo_text_acknowledgement_due(g: &FireRedGame) -> bool {
    if g.multichoice.is_some() { return false; }
    crate::game::tests::field029_text_ack_due(g)
}

// Full registered CPU source, as the old Dialogue::text assertions read it.
// This does not assert the new glyphs have reached VRAM on that callback.
fn registered_photo_text(g:&FireRedGame)->String {
 let p=g.native_field_message.debug();
 let raw=p["printer"]["raw"].as_array().expect("actual registered printer")
  .iter().map(|b|b.as_u64().unwrap() as u8).collect::<Vec<_>>();
 crate::game::tests::field082_decode(&raw)
}
fn wait_natural(game: &mut FireRedGame, ready: impl Fn(&FireRedGame) -> bool) {
    for _ in 0..4000 {
        if ready(game) {
            return;
        }
        if photo_text_acknowledgement_due(game)
        {
            physical_edge(game, &[GbButton::A]);
            empty_callback(game);
        } else {
            empty_callback(game);
        }
    }
    panic!(
        "Photo natural source callback boundary: {}",
        game.debug_server_state()
    );
}
#[test]
fn photo_multichoice_original_C_next_callback_resumes_real_BG_printer_bytecode() {
    let oracle = original_rows()
        .into_iter()
        .find(|r| r[0] == 1 && r[1] == 1 && r[2] == 3)
        .unwrap();
    assert_eq!(
        (oracle[7], oracle[17], oracle[20]),
        (1, 0, 1),
        "source A+B selects BLACK; callback0marker0 callback1marker1"
    );
    let mut game = FireRedGame::new("CeladonCity_GameCorner").unwrap();
    game.player_name = "RED".into();
    game.story_flags.extend([
        "oak_intro_seen".into(),
        "pika_intro_seen".into(),
        "starter_chosen".into(),
    ]);
    game.set_flag("FLAG_SYS_POKEMON_GET");
    game.party = vec![firered_data::Mon::new(
        &game.pokedex,
        "CHARIZARD",
        5,
        &["TACKLE"],
    )];
    game.money = 200;
    game.text_speed = 2;
    game.teleport(16, 13);
    game.actor.set_facing(Direction::Right);
    game.script_run = None;
    game.cutscene = None;
    game.dialogue = None;
    game.reset_map_name_popup();
    game.script_lock = false;
    game.script_lock_all = false;
    for _ in 0..8 {
        empty_callback(&mut game);
    }
    physical_edge(&mut game, &[GbButton::A]);
    empty_callback(&mut game);
    wait_natural(&mut game, |g| {
        crate::game::tests::field082_choice_ready(g)
    });
    physical_edge(&mut game, &[GbButton::A]);
    empty_callback(&mut game);
    wait_natural(&mut game, |g| g.multichoice.is_some());
    assert_eq!(game.money, 150);
    physical_edge(&mut game, &[GbButton::Down]);
    empty_callback(&mut game);
    assert_eq!(game.multichoice.as_ref().unwrap().row_cursor(), 1);
    assert!(registered_photo_text(&game)
        .contains("choose the print type"));
    game.vars.set("VAR_0x8004", 3); // distinguish old scratch value from BLACK.
    physical_edge(&mut game, &[GbButton::A, GbButton::B]);
    assert!(
        game.multichoice.is_none(),
        "source RunTasks removes selected window"
    );
    assert_eq!(game.vars.get("VAR_RESULT"), oracle[7] as u16);
    assert_eq!(
        game.vars.get("VAR_0x8004"),
        3,
        "source callback0 has not run selected PrintTypeBlack bytecode"
    );
    assert!(
        registered_photo_text(&game)
            .contains("choose the print type"),
        "source callback0 still shows previous message, not BigSmile"
    );
    assert_eq!(game.photo_flash_starts, 0);
    empty_callback(&mut game);
    assert_eq!(
        game.vars.get("VAR_0x8004"),
        1,
        "source callback1 executes real PrintTypeBlack"
    );
    assert!(
        registered_photo_text(&game).contains("big smile"),
        "source callback1 registered BigSmile CPU source; visible upload is separate"
    );
    assert_eq!(
        game.photo_flash_starts, 0,
        "Flash still waits for real BigSmile/Flash printer"
    );
}

#[test]
fn photo_multichoice_original_C_controlled_creation_callback_polls_once_and_owns_its_edge() {
    // Controlled entry boundary, not another natural BG/paid-printer run:
    // enter the real Photo bytecode exactly at MULTICHOICE, after its real
    // ChoosePrintType message has finished. The C rows independently supply
    // the first task result/cursor and callback0/1 script-resume boundary.
    const ROOT: &str = "CeladonCity_GameCorner_EventScript_PhotoPrinter";
    let script = firered_data::object_scripts::get_trigger(ROOT).unwrap();
    let menu_pc = script.stmts[ROOT]
        .iter()
        .position(|s| s.cmd == "multichoice")
        .unwrap();
    let rows = original_rows();
    for keys in [0, 1, 1 | 2 | 128, 2, 64, 128] {
        let source = rows
            .iter()
            .find(|r| r[0] == 0 && r[1] == 1 && r[2] == keys)
            .unwrap();
        assert_eq!(source[17], 0, "RunTasks cannot re-enter bytecode in callback0");
        let mut game = FireRedGame::new("CeladonCity_GameCorner").unwrap();
        game.player_name = "RED".into();
        game.story_flags.extend([
            "oak_intro_seen".into(),
            "pika_intro_seen".into(),
            "starter_chosen".into(),
        ]);
        game.teleport(16, 13);
        game.actor.set_facing(Direction::Right);
        game.cutscene = None;
        game.reset_map_name_popup();
        game.multichoice = None;
        game.script_lock = true;
        game.script_lock_all = true;
        // Declared controlled prelude: register qualified source, then let
        // real Game callbacks finish its Task80 before the measured VM entry.
        // No synthetic completed Dialogue or direct task/printer tick.
        game.text_speed=2;
        let label="CeladonCity_GameCorner_Text_ChoosePrintType";
        let raw=firered_data::field_text_native::line(label,&game.script_field_text_context().unwrap()).unwrap();
        assert!(game.show_script_field_message(raw,false,ScriptEngine::Legacy,Some(label.into())).unwrap());
        wait_natural(&mut game,|g|g.native_field_message.hidden()
            &&g.native_field_message.debug()["frame_visible"].is_string());
        assert!(game.dialogue.is_none());
        game.vars.set("VAR_RESULT", 93);
        game.vars.set("VAR_0x8004", 3);
        game.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: ROOT.into(),
            owner: None,
            frames: vec![(ROOT.into(), menu_pc)],
            last_trainer: None,
            text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        });

        physical_edge(&mut game, &source_buttons(keys));
        assert_eq!(game.vars.get("VAR_RESULT"), source[7] as u16, "keys={keys}");
        assert_eq!(game.vars.get("VAR_0x8004"), 3, "birth callback may not run the selected branch");
        assert_eq!(game.photo_flash_starts, 0);
        assert!(registered_photo_text(&game).contains("choose the print type"),
            "the task's birth-frame A must not dismiss the existing message: keys={keys}");
        let run = game.script_run.as_ref().unwrap();
        assert_eq!(run.frames.last().unwrap(), &(ROOT.to_string(), menu_pc + 1));
        if source[6] == 0 {
            assert!(game.multichoice.is_none(), "birth-frame A must select immediately");
            assert_eq!(run.wait, ScriptWait::MultichoiceAnswer);
            assert_eq!(source[20], 1, "C callback1 resumes only after selection");
            empty_callback(&mut game);
            assert_eq!(game.vars.get("VAR_0x8004"), 0);
            assert!(registered_photo_text(&game).contains("big smile"));
        } else {
            assert_eq!(run.wait, ScriptWait::Multichoice);
            assert_eq!(game.multichoice.as_ref().unwrap().row_cursor(), source[5] as usize,
                "birth-frame Up/Down must run exactly once: keys={keys}");
            assert_eq!(game.vars.get("VAR_RESULT"), 255, "creation publishes SCR_MENU_UNSET");
            empty_callback(&mut game);
            assert_eq!(game.multichoice.as_ref().unwrap().row_cursor(), source[5] as usize);
            assert_eq!(game.vars.get("VAR_0x8004"), 3);
        }
    }
}
