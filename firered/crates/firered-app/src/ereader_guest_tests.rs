//! Declared visiting-trainer records drive production specials and the real
//! field printer. These fixtures do not claim a genuine eReader SAVE battle.
use super::*;
use firered_data::{
    ereader_trainer::{EReaderTrainer, Speech},
    native_easy_chat as ec,
};

fn word_of_length(length: usize) -> u16 {
    (0..u16::MAX)
        .find(|&word| !ec::is_invalid(word) && ec::copy_word(word).len() == length + 1)
        .unwrap()
}
fn record(words: [u16; 6]) -> EReaderTrainer {
    // Deliberately unsealed: these readers may not validate/clear the bank.
    let mut raw = [0x93; 188];
    for (i, word) in words.into_iter().enumerate() {
        raw[0x10 + i * 2..0x12 + i * 2].copy_from_slice(&word.to_le_bytes());
    }
    EReaderTrainer::from_bytes(raw)
}
fn special(game: &mut FireRedGame, name: &str) {
    let mut run = ScriptRun {
        ram: Default::default(),
        engine: ScriptEngine::Legacy,
        label: "SevenIsland_House_Room2_OnTransition".into(),
        owner: None,
        frames: vec![],
        last_trainer: None,
        text_pointer: None,
        wait: ScriptWait::None,
        delay: 0,
    };
    assert!(matches!(
        game.execute_script_statement(&mut run, "special", &[name], None, &|_| false),
        ScriptFlow::Continue
    ));
}

#[test]
fn native_greeting_special_keeps_record_registers_and_exact_raw_source() {
    for words in [
        [ec::NONE; 6],
        [word_of_length(9); 6],
        [ec::UNDEFINED; 6],
        [0x1ff, 0xffff, 0xfefe, 0x142f, 0, 0xffff],
    ] {
        let mut game = FireRedGame::new("PalletTown").unwrap();
        let trainer = record(words);
        let before = trainer.clone();
        let raw = trainer.speech(Speech::Greeting);
        game.ereader_trainer = Some(trainer);
        game.vars.set("VAR_RESULT", 0xbeef);
        game.vars.set("VAR_0x8004", 17);
        game.vars.set("VAR_0x8005", 23);
        game.script_strings[0] = "FIRST".into();
        game.script_strings[1] = "SECOND".into();
        game.script_strings[2] = "THIRD".into();
        let strings = game.script_strings.clone();
        special(&mut game, "BufferEReaderTrainerGreeting");
        assert_eq!(game.legacy_field_text_source_buffer4().unwrap(), raw);
        assert_eq!(game.vars.get("VAR_RESULT"), 0xbeef);
        assert_eq!(game.vars.get("VAR_0x8004"), 17);
        assert_eq!(game.vars.get("VAR_0x8005"), 23);
        assert_eq!(game.script_strings, strings);
        assert_eq!(game.ereader_trainer, Some(before));
        // A subsequent textual producer owns a fresh buffer, even if its
        // display spelling happens to equal a previous native projection.
        game.legacy_set_buffer4_authored("REPLACED".into()).unwrap();
        assert_eq!(
            game.legacy_field_text_source_buffer4().unwrap(),
            firered_data::field_text_native::literal_buffer("REPLACED").unwrap()
        );
    }
}

#[test]
fn missing_legacy_record_reads_zero_words_without_creating_or_validating_save_data() {
    let mut game = FireRedGame::new("PalletTown").unwrap();
    game.ereader_trainer = None;
    game.vars.set("VAR_RESULT", 0xbeef);
    special(&mut game, "BufferEReaderTrainerGreeting");
    assert_eq!(
        game.legacy_field_text_source_buffer4().unwrap(),
        firered_data::ereader_trainer::trainer_message(&[0; 6])
    );
    assert!(game.ereader_trainer.is_none());
    assert_eq!(game.vars.get("VAR_RESULT"), 0xbeef);
}

#[test]
fn original_guest_graphics_is_youngster_and_updates_the_dynamic_room_object() {
    let mut game = FireRedGame::new("SevenIsland_House_Room2").unwrap();
    game.vars.set("VAR_RESULT", 0xbeef);
    let party = game.party.clone();
    special(&mut game, "SetEReaderTrainerGfxId");
    assert_eq!(game.vars.get("VAR_OBJ_GFX_ID_0"), 18);
    assert_eq!(game.vars.get("VAR_RESULT"), 0xbeef);
    assert!(game.npcs.iter().any(|npc| npc.sprite_name == "youngster"));
    assert_eq!(game.party, party);
}

#[test]
fn native_greeting_prints_raw_scroll_then_resumes_its_actual_waiting_script() {
    use firered_data::object_scripts::{Script, Stmt};
    use std::{collections::HashMap, sync::OnceLock};
    static SCRIPT: OnceLock<Script> = OnceLock::new();
    let script = SCRIPT.get_or_init(|| Script {
        runnable: true,
        stmts: HashMap::from([(
            "GuestGreeting",
            vec![
                Stmt {
                    cmd: "special",
                    args: vec!["BufferEReaderTrainerGreeting"],
                },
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
                    cmd: "closemessage",
                    args: vec![],
                },
                Stmt {
                    cmd: "setvar",
                    args: vec!["VAR_TEMP_4", "321"],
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
    for long in [false, true] {
        let mut game = FireRedGame::new("PalletTown_PlayersHouse_1F").unwrap();
        game.text_speed = 2;
        let trainer = record(if long {
            [word_of_length(9); 6]
        } else {
            [ec::NONE; 6]
        });
        let expected = trainer.speech(Speech::Greeting);
        game.ereader_trainer = Some(trainer.clone());
        game.native_script.fixture = Some(("GuestGreeting", script));
        game.script_run = Some(ScriptRun {
            ram: Default::default(),
            engine: ScriptEngine::Native,
            label: "GuestGreeting".into(),
            owner: None,
            frames: vec![("GuestGreeting".into(), 0)],
            last_trainer: None,
            text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        });
        game.native_script_setup();
        let (mut raw_seen, mut scrolls, mut terminal) = (false, 0, 0);
        for _ in 0..1000 {
            let snapshot = game.native_field_message.debug();
            if let Some(raw) = snapshot["printer"]["raw"].as_array() {
                let raw: Vec<u8> = raw
                    .iter()
                    .map(|value| value.as_u64().unwrap() as u8)
                    .collect();
                assert_eq!(raw, expected);
                raw_seen = true;
            }
            let button = game.debug_field_interaction()["terminal_button"] == true;
            let scroll = snapshot["printer"]["waiting_new_ab"] == true;
            if scroll || button {
                assert_eq!(game.vars.get("VAR_TEMP_4"), 0);
                if scroll {
                    scrolls += 1;
                } else {
                    terminal += 1;
                }
                let mut input = InputState::new();
                input.press(GbButton::A);
                game.update(&input);
                input.begin_frame();
                input.release(GbButton::A);
                game.update(&input);
            } else {
                game.update(&InputState::new());
            }
            assert!(
                game.dialogue.is_none(),
                "native field window owns every frame"
            );
            if game.script_run.is_none() {
                break;
            }
        }
        assert!(
            game.native_script.error.is_none(),
            "{:?}",
            game.native_script.error
        );
        assert!(
            game.script_run.is_none(),
            "{:?}",
            game.debug_field_interaction()
        );
        assert!(raw_seen);
        assert_eq!(scrolls, usize::from(long));
        assert_eq!(terminal, 1);
        assert_eq!(game.vars.get("VAR_TEMP_4"), 321);
        assert!(!game.script_lock);
        assert_eq!(game.ereader_trainer, Some(trainer));
    }
}
