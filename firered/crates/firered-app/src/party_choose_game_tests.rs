//! Unit fixtures drive the real frame callback; no native-save playthrough
//! claim is made by constructing the party and entering this owner directly.
use super::*;

fn party_fixture() -> FireRedGame {
    let mut game = FireRedGame::new("PalletTown_PlayersHouse_1F").unwrap();
    game.party = [
        "CHARMANDER",
        "SQUIRTLE",
        "BULBASAUR",
        "PIKACHU",
        "PIDGEY",
        "MEOWTH",
    ]
    .into_iter()
    .map(|s| Mon::new(&game.pokedex, s, 50, &["TACKLE"]))
    .collect();
    game.party[0].hp = 1;
    game.party[1].is_egg = true;
    game.party[5].hp = 0;
    game.vars.set("VAR_RESULT", 0xbeef);
    game
}
fn fixture() -> FireRedGame {
    let mut game = party_fixture();
    game.begin_native_party_choose();
    wait(&mut game, |h| {
        h.scene == Scene::Party && h.state.task == ChooseTask::Picker && h.resources.ready(&h.owner)
    });
    game
}
fn frame(game: &mut FireRedGame) {
    game.update(&InputState::new());
}
fn tap(game: &mut FireRedGame, button: GbButton) {
    let mut input = InputState::new();
    input.press(button);
    game.update(&input);
    input.begin_frame();
    input.release(button);
    game.update(&input);
}
fn wait(game: &mut FireRedGame, predicate: impl Fn(&PartyChooseHost) -> bool) {
    for _ in 0..600 {
        if game
            .native_party_choose
            .as_ref()
            .is_some_and(|h| predicate(h))
        {
            return;
        }
        frame(game);
    }
    panic!(
        "Choose task timeout: {:?}",
        game.native_party_choose.as_ref().map(|h| h.debug())
    );
}
fn finish(game: &mut FireRedGame) {
    for _ in 0..600 {
        if game.native_party_choose.is_none() {
            return;
        }
        frame(game);
    }
    panic!(
        "Choose owner did not retire: {:?}",
        game.native_party_choose.as_ref().map(|h| h.debug())
    );
}
fn enter(game: &mut FireRedGame) {
    tap(game, GbButton::A);
    assert_eq!(
        game.native_party_choose.as_ref().unwrap().state.actions[0],
        "ENTER"
    );
    tap(game, GbButton::A);
}

#[test]
fn choose_one_confirms_and_restores_field_without_mutating_party() {
    let mut game = fixture();
    let before = serde_json::to_value(&game.party).unwrap();
    enter(&mut game);
    assert_eq!(game.selected_party_order.native_indices(), [1, 0, 0]);
    assert_eq!(game.vars.get("VAR_RESULT"), 0xbeef);
    tap(&mut game, GbButton::Start);
    assert_eq!(
        game.native_party_choose.as_ref().unwrap().state.cursor.slot,
        6
    );
    tap(&mut game, GbButton::A);
    finish(&mut game);
    assert_eq!(game.vars.get("VAR_RESULT"), 1);
    assert!(game.script_overlay.is_none());
    assert!(game.menu.is_none());
    assert_eq!(serde_json::to_value(&game.party).unwrap(), before);
}

#[test]
fn empty_confirm_requires_ack_and_cancel_requires_yes() {
    let mut game = fixture();
    tap(&mut game, GbButton::Start);
    tap(&mut game, GbButton::A);
    assert_eq!(
        game.native_party_choose.as_ref().unwrap().state.task,
        ChooseTask::EmptySelection
    );
    assert_eq!(game.vars.get("VAR_RESULT"), 0xbeef);
    tap(&mut game, GbButton::B);
    assert_eq!(
        game.native_party_choose.as_ref().unwrap().state.task,
        ChooseTask::Picker
    );
    tap(&mut game, GbButton::B);
    wait(&mut game, |h| {
        h.state.task == ChooseTask::CancelInput && h.state.yesno_visible.is_some()
    });
    tap(&mut game, GbButton::B);
    assert_eq!(
        game.native_party_choose.as_ref().unwrap().state.task,
        ChooseTask::Picker
    );
    assert_eq!(game.vars.get("VAR_RESULT"), 0xbeef);
    tap(&mut game, GbButton::B);
    wait(&mut game, |h| {
        h.state.task == ChooseTask::CancelInput && h.state.yesno_visible.is_some()
    });
    tap(&mut game, GbButton::A);
    finish(&mut game);
    assert_eq!(game.vars.get("VAR_RESULT"), 0);
    assert_eq!(game.selected_party_order.native_indices(), [0; 3]);
}

#[test]
fn three_entries_move_to_confirm_and_cancel_no_keeps_order() {
    let mut game = fixture();
    enter(&mut game);
    tap(&mut game, GbButton::Down); // Egg still has SUMMARY/CANCEL.
    tap(&mut game, GbButton::A);
    assert_eq!(
        game.native_party_choose.as_ref().unwrap().state.actions,
        ["SUMMARY", "CANCEL"]
    );
    tap(&mut game, GbButton::B);
    tap(&mut game, GbButton::Down);
    enter(&mut game);
    tap(&mut game, GbButton::Down);
    enter(&mut game);
    assert_eq!(game.selected_party_order.native_indices(), [1, 3, 4]);
    assert_eq!(
        game.native_party_choose.as_ref().unwrap().state.cursor.slot,
        6
    );
    tap(&mut game, GbButton::B);
    wait(&mut game, |h| {
        h.state.task == ChooseTask::CancelInput && h.state.yesno_visible.is_some()
    });
    tap(&mut game, GbButton::Down);
    tap(&mut game, GbButton::A);
    assert_eq!(
        game.native_party_choose.as_ref().unwrap().state.task,
        ChooseTask::Picker
    );
    assert_eq!(game.selected_party_order.native_indices(), [1, 3, 4]);
    assert_eq!(
        game.native_party_choose.as_ref().unwrap().state.cursor.slot,
        6
    );
    tap(&mut game, GbButton::A);
    finish(&mut game);
    assert_eq!(game.vars.get("VAR_RESULT"), 1);
}

#[test]
fn summary_uses_normal_pages_and_restores_actions_and_selected_order() {
    let mut game = fixture();
    enter(&mut game);
    tap(&mut game, GbButton::A); // selected slot: NO ENTRY / SUMMARY / CANCEL.
    tap(&mut game, GbButton::Down);
    tap(&mut game, GbButton::A);
    wait(&mut game, |h| h.scene == Scene::Summary);
    // Allow the real Summary Show/Run loader to finish before B.
    for _ in 0..240 {
        frame(&mut game);
    }
    tap(&mut game, GbButton::B);
    wait(&mut game, |h| {
        h.scene == Scene::Party
            && h.state.task == ChooseTask::Actions
            && h.resources.ready(&h.owner)
    });
    assert_eq!(game.selected_party_order.native_indices(), [1, 0, 0]);
    let h = game.native_party_choose.as_ref().unwrap();
    assert_eq!(h.state.actions, ["NO ENTRY", "SUMMARY", "CANCEL"]);
    assert_eq!(h.state.cursor.slot, 0);
    assert_eq!(game.vars.get("VAR_RESULT"), 0xbeef);
    // Actual NO ENTRY compacts the EWRAM selection without touching mons.
    tap(&mut game, GbButton::A);
    assert_eq!(game.selected_party_order.native_indices(), [0; 3]);
}

#[test]
fn fourth_entry_waits_for_message_ack_and_cancel_yes_discards_all_entries() {
    let mut game = fixture();
    enter(&mut game);
    tap(&mut game, GbButton::Down);
    tap(&mut game, GbButton::Down);
    enter(&mut game);
    tap(&mut game, GbButton::Down);
    enter(&mut game);
    // CONFIRM -> final (fainted) mon -> unselected living slot 4.
    tap(&mut game, GbButton::Up);
    tap(&mut game, GbButton::Up);
    enter(&mut game);
    assert_eq!(
        game.native_party_choose.as_ref().unwrap().state.task,
        ChooseTask::ReturnAfterText
    );
    for _ in 0..240 {
        frame(&mut game);
    }
    assert_eq!(
        game.native_party_choose.as_ref().unwrap().state.task,
        ChooseTask::ReturnAfterText
    );
    assert_eq!(game.selected_party_order.native_indices(), [1, 3, 4]);
    tap(&mut game, GbButton::A);
    wait(&mut game, |h| h.state.task == ChooseTask::Picker);
    assert_eq!(game.selected_party_order.native_indices(), [1, 3, 4]);
    tap(&mut game, GbButton::B);
    wait(&mut game, |h| {
        h.state.task == ChooseTask::CancelInput && h.state.yesno_visible.is_some()
    });
    tap(&mut game, GbButton::A);
    finish(&mut game);
    assert_eq!(game.selected_party_order.native_indices(), [0; 3]);
    assert_eq!(game.vars.get("VAR_RESULT"), 0);
}

#[test]
fn native_waitstate_resumes_only_after_party_close_and_field_return() {
    use firered_data::object_scripts::{Script, Stmt};
    use std::{collections::HashMap, sync::OnceLock};
    static SCRIPT: OnceLock<Script> = OnceLock::new();
    let script = SCRIPT.get_or_init(|| Script {
        runnable: true,
        stmts: HashMap::from([(
            "ChooseFixture",
            vec![
                Stmt {
                    cmd: "special",
                    args: vec!["ChooseHalfPartyForBattle"],
                },
                Stmt {
                    cmd: "waitstate",
                    args: vec![],
                },
                Stmt {
                    cmd: "setvar",
                    args: vec!["VAR_TEMP_4", "123"],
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
    let mut game = party_fixture();
    game.native_script.fixture = Some(("ChooseFixture", script));
    game.script_run = Some(ScriptRun {
        ram: Default::default(),
        engine: ScriptEngine::Native,
        label: "ChooseFixture".into(),
        owner: None,
        frames: vec![("ChooseFixture".into(), 0)],
        last_trainer: None,
        text_pointer: None,
        wait: ScriptWait::None,
        delay: 0,
    });
    game.native_script_setup();
    wait(&mut game, |h| {
        h.scene == Scene::Party && h.resources.ready(&h.owner)
    });
    assert_eq!(game.vars.get("VAR_TEMP_4"), 0);
    enter(&mut game);
    tap(&mut game, GbButton::Start);
    tap(&mut game, GbButton::A);
    // Closing the screen cannot execute the next script statement.
    assert_eq!(game.vars.get("VAR_TEMP_4"), 0);
    finish(&mut game);
    assert_eq!(game.vars.get("VAR_RESULT"), 1);
    assert_eq!(game.vars.get("VAR_TEMP_4"), 0);
    for _ in 0..120 {
        frame(&mut game);
        if game.script_run.is_none() {
            break;
        }
    }
    assert!(
        game.native_script.error.is_none(),
        "{:?}",
        game.native_script.error
    );
    assert!(game.script_run.is_none());
    assert_eq!(game.vars.get("VAR_TEMP_4"), 123);
    assert!(!game.script_lock);
}
