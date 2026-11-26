//! Initial fixtures only; subsequent driving is physical held channels passed
//! through Game.update. No dialogue-presence surrogate for the native lock.
use super::native_script_game::{Mode, Predicate, Status};
use super::*;
use crate::field_tasks::Function;

fn fixture(map: &str) -> FireRedGame {
    init_keys();
    let mut g = FireRedGame::new(map).unwrap();
    g.story_flags.extend([
        "oak_intro_seen".into(),
        "pika_intro_seen".into(),
        "starter_chosen".into(),
    ]);
    g.script_run = None;
    g.cutscene = None;
    g.dialogue = None;
    g.menu = None;
    g.script_overlay = None;
    g.script_lock = false;
    g.script_lock_all = false;
    g.script_lock_owner = None;
    g.movements.clear();
    g.native_field_tasks.reset();
    g.native_init_field_message_box();
    for i in 0..g.npcs.len() {
        g.freeze_npc(i);
    }
    g.text_speed = 2;
    g.vars.set("VAR_TEXT_COLOR", 255);
    g.set_flag("FLAG_SYS_POKEMON_GET");
    g.party = vec![Mon::new(&g.pokedex, "CHARMANDER", 5, &["SCRATCH", "GROWL"])];
    assert!(g.bag.add("BICYCLE", 1));
    g.registered_item = Some("BICYCLE".into());
    assert!(!g.bike_riding);
    g
}
fn key(g: &mut FireRedGame, buttons: &[GbButton]) {
    let mut input = InputState::new();
    input.begin_frame();
    for &button in buttons {
        input.press(button);
    }
    g.update(&input);
}
fn idle(g: &mut FireRedGame) {
    key(g, &[]);
}
fn wait(g: &mut FireRedGame, label: &str, ready: impl Fn(&FireRedGame) -> bool) {
    for _ in 0..2400 {
        if ready(g) {
            return;
        }
        idle(g);
    }
    panic!("{label}: actual field={} script={:?}/{:?}, run={:?}, lock={}, menu={}, bike={}, error={:?}",
        g.native_field_message.debug(),g.native_script.primary.mode,g.native_script.status,
        g.script_run.as_ref().map(|r|(&r.label,r.engine)),g.field_controls_locked(),g.menu.is_some(),g.bike_riding,g.native_script.error);
}
fn no_field_shortcuts(g: &FireRedGame) {
    assert!(g.menu.is_none(), "locked callback must not admit StartMenu");
    assert!(
        !g.bike_riding,
        "locked callback must not use SELECT's actual registered Bicycle"
    );
    assert_eq!(g.registered_item.as_deref(), Some("BICYCLE"));
    assert_eq!(g.bag.count("BICYCLE"), 1);
    assert_eq!(g.native_script.error, None);
}
fn source(g: &FireRedGame, label: &str) {
    assert_eq!(
        g.native_field_message.debug()["printer"]["raw"],
        serde_json::json!(firered_data::field_text_native::source(label).unwrap())
    );
}
fn face_bg(g: &mut FireRedGame, label: &str) {
    let b = g
        .events
        .bg_events
        .iter()
        .find(|b| b.script == label)
        .unwrap();
    let pos = (b.x, b.y);
    g.teleport(pos.0, pos.1 + 1);
    g.set_player_facing(Direction::Up);
    assert!(g.native_field_interaction_plan(label).native());
}
fn enter_bg(g: &mut FireRedGame) {
    key(g, &[GbButton::A]);
    assert_eq!(
        g.script_run.as_ref().map(|r| r.engine),
        Some(ScriptEngine::Native)
    );
    idle(g); // release the actual admission A before later printer/YESNO keys
}

#[test]
fn native_paragraph_and_button_ack_keep_real_ab_but_reject_simultaneous_start_select() {
    let mut g = fixture("PalletTown");
    face_bg(&mut g, "PalletTown_EventScript_TrainerTips");
    enter_bg(&mut g);
    wait(&mut g, "actual native paragraph CLEAR", |g| {
        g.native_field_message.debug()["printer"]["state"] == "Clear"
    });
    source(&g, "PalletTown_Text_PressStartToOpenMenu");
    assert!(g.script_lock);
    assert!(g.dialogue.is_none());
    let before = g.native_field_message.debug()["printer"]["offset"].clone();
    key(&mut g, &[GbButton::B, GbButton::Start, GbButton::Select]);
    no_field_shortcuts(&g);
    assert_ne!(
        g.native_field_message.debug()["printer"]["state"],
        "Clear",
        "real fresh B reaches RenderText CLEAR despite the field lock"
    );
    assert_eq!(
        g.native_field_message.debug()["printer"]["offset"],
        before,
        "CLEAR acknowledges without reading another source byte in this callback"
    );
    idle(&mut g);
    wait(&mut g, "standard waitbuttonpress after EOS", |g| {
        g.native_script.primary.native == Some(Predicate::Button)
    });
    key(&mut g, &[GbButton::A, GbButton::Start, GbButton::Select]);
    no_field_shortcuts(&g);
    assert_eq!(
        g.native_script.primary.mode,
        Mode::Bytecode,
        "real fresh A releases the native predicate"
    );
    assert!(
        g.script_run.is_some(),
        "native success must not decode release/end in the same callback"
    );
    idle(&mut g);
    assert!(g.script_run.is_none());
    assert!(!g.field_controls_locked());
    assert_eq!(g.vars.get("VAR_MAP_SCENE_PALLET_TOWN_SIGN_LADY"), 1);
    no_field_shortcuts(&g);
}

#[test]
fn native_yes_no_both_answers_receive_ab_while_field_start_select_stay_locked() {
    for (button, result, reply) in [
        (GbButton::A, 1, "PewterCity_Text_ThatsRightItsHardWork"),
        (
            GbButton::B,
            0,
            "PewterCity_Text_SprayingRepelToKeepWildMonsOut",
        ),
    ] {
        let mut g = fixture("PewterCity");
        let label = "PewterCity_EventScript_BugCatcher";
        let i = g.npcs.iter().position(|n| n.script == label).unwrap();
        let p = g.npcs[i].tile();
        g.teleport(p.0, p.1 + 1);
        g.set_player_facing(Direction::Up);
        assert!(g.native_field_interaction_plan(label).native());
        enter_bg(&mut g);
        wait(&mut g, "actual Task80 timer5 and published YESNO", |g| {
            g.native_field_tasks
                .pool
                .slots
                .iter()
                .any(|t| t.active && t.function == Function::FieldYesNo && t.data[2] == 5)
                && g.native_field_message.debug()["yes_no"]["visible_shown"] == true
        });
        source(&g, "PewterCity_Text_DoYouKnowWhatImDoing");
        assert_eq!(g.native_script.status, Status::Waiting);
        assert_eq!(g.vars.get("VAR_RESULT"), 255);
        assert!(g.script_lock);
        assert!(g.dialogue.is_none());
        key(&mut g, &[button, GbButton::Start, GbButton::Select]);
        no_field_shortcuts(&g);
        assert_eq!(g.vars.get("VAR_RESULT"), result);
        assert_eq!(
            g.native_script.status,
            Status::Running,
            "actual Task80 callback calls Enable"
        );
        assert!(!g
            .native_field_tasks
            .pool
            .slots
            .iter()
            .any(|t| t.active && t.function == Function::FieldYesNo));
        assert_eq!(
            g.native_field_message.debug()["registrations"],
            1,
            "Task cannot retroactively run this callback's ScriptContext"
        );
        idle(&mut g);
        wait(&mut g, "exact native answer branch", |g| {
            g.native_field_message.debug()["registrations"] == 2
        });
        source(&g, reply);
        no_field_shortcuts(&g);
        wait(&mut g, "answer standard button predicate", |g| {
            g.native_script.primary.native == Some(Predicate::Button)
        });
        key(&mut g, &[GbButton::B]);
        idle(&mut g);
        assert!(g.script_run.is_none());
        assert!(!g.field_controls_locked());
        assert_eq!(g.vars.get("VAR_RESULT"), result);
        no_field_shortcuts(&g);
    }
}

#[test]
fn script_release_cannot_reuse_its_callback_a_but_next_callback_start_is_admitted() {
    let mut g = fixture("PalletTown");
    face_bg(&mut g, "PalletTown_EventScript_TownSign");
    enter_bg(&mut g);
    wait(&mut g, "actual town-sign button predicate", |g| {
        g.native_script.primary.native == Some(Predicate::Button)
    });
    key(&mut g, &[GbButton::B]);
    assert_eq!(g.native_script.primary.mode, Mode::Bytecode);
    assert!(g.script_lock);
    let registrations = g.native_field_message.debug()["registrations"].clone();
    // A is fresh relative to B. ScriptContext releases this callback, after
    // the original CB1 lock gate. Reusing A would reopen the same sign.
    key(&mut g, &[GbButton::A]);
    assert!(
        g.script_run.is_none(),
        "the callback's already locked A cannot start a new sign after release/end"
    );
    assert!(!g.field_controls_locked());
    assert!(g.native_field_message.hidden());
    assert_eq!(
        g.native_field_message.debug()["registrations"],
        registrations
    );
    no_field_shortcuts(&g);
    // START is fresh on the immediately following callback; no guessed delay.
    key(&mut g, &[GbButton::Start]);
    assert!(
        g.menu.is_some(),
        "the next initially unlocked callback can admit the real StartMenu"
    );
    assert!(g.start_menu_opened);
    assert!(!g.bike_riding);
}

#[test]
fn original_strength_task_unlock_does_not_reuse_select_and_next_callback_accepts_start() {
    let mut g = fixture("VictoryRoad_3F");
    g.teleport(34, 18);
    g.set_player_facing(Direction::Left);
    g.set_flag("FLAG_SYS_USE_STRENGTH");
    let original:serde_json::Value=serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"),
        "/../../../assets/recreation-navel-rock/oracle/movement-task-order-original-001/attempt-002/result.json"))).unwrap();
    let finish = original["summary"]["strength_CB1_original"]["sprite_finished"]["frame"]
        .as_u64()
        .unwrap();
    let unlock = original["summary"]["strength_CB1_original"]["unlock_after_start"]["frame"]
        .as_u64()
        .unwrap();
    assert_eq!(unlock, finish + 1);
    key(&mut g, &[GbButton::Left]);
    assert!(g.boulder_push.as_ref().is_some_and(|b| b.started));
    for _ in 2..=finish {
        idle(&mut g);
        assert!(g.boulder_push.is_some());
    }
    assert!(g.field_controls_locked());
    key(&mut g, &[GbButton::Select]); // the actual Task255 Finish callback
    assert!(g.boulder_push.is_none());
    assert!(!g.field_controls_locked());
    no_field_shortcuts(&g);
    assert!(g
        .boulder_moves
        .iter()
        .any(|p| (p.x, p.y, p.nx, p.ny) == (33, 18, 32, 18)));
    key(&mut g, &[GbButton::Start]);
    assert!(g.menu.is_some(), "next CB1 observes Task255's prior unlock");
    assert!(!g.bike_riding);
}

#[test]
fn existing_legacy_dialogue_receives_its_actual_ack_while_field_controls_are_locked() {
    let mut g = fixture("Route1");
    g.script_lock = true;
    g.dialogue = Some(Dialogue::new(
        "An existing legacy dialogue still owns these buttons.",
    ));
    for _ in 0..8 {
        idle(&mut g);
    }
    let before = g.dialogue.as_ref().unwrap().revealed;
    key(&mut g, &[GbButton::A, GbButton::Start, GbButton::Select]);
    assert!(
        g.dialogue.as_ref().is_some_and(|d| d.revealed > before),
        "field admission masking must not replace the existing Dialogue's real A"
    );
    no_field_shortcuts(&g);
}
