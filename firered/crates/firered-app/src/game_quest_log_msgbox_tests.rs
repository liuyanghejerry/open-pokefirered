//! Regressions for the real compiled standard msgbox call path.
//!
//! Safari and Fan Club cases run actual map/object scripts through Game.update
//! from declared scene admissions. Other cases admit a Legacy msgbox and its
//! Std_* callee, then compose script/object/auto-scroll/printer callbacks.
//! These fixtures do not load/write SAVE or prove an ordinary Continue route.
//! No live dialogue fields, wait timer or ScriptWait are rewritten.
use super::*;
use crate::quest_log_playback::QuestLogPlayback;

// Observe the actual shared window/printer, without a decorative Dialogue.
fn message_open(g:&FireRedGame)->bool {g.script_field_display_present()}
fn printer_done(g:&FireRedGame)->bool {
    g.native_field_message.hidden() && g.native_field_message.debug()["printer"]["active"]==false
}
fn field_contains(g:&FireRedGame,expected:&str)->bool {
    let bytes=firered_data::field_text_native::literal(expected).unwrap();
    let needle=&bytes[..bytes.len()-1];
    let p=g.native_field_message.debug();
    let painted:Vec<u8>=p["printer"]["painted"].as_array().into_iter().flatten()
        .map(|n|n.as_u64().unwrap() as u8).collect();
    painted.windows(needle.len()).any(|w|w==needle)
}
fn yes_no_task(g:&FireRedGame)->Option<&crate::field_tasks::Task<crate::field_tasks::Function>> {
    g.native_field_tasks.pool.slots.iter().find(|t|t.active&&t.function==crate::field_tasks::Function::FieldYesNo)
}


const MAP: &str = "FuchsiaCity_SafariZone_Entrance";
const ROOT: &str = "FuchsiaCity_SafariZone_Entrance_OnFrame";

fn scene_admission(g: &mut FireRedGame) {
    let mut owner = QuestLogPlayback::new([1, 0, 0, 0]).unwrap();
    // Declared already-loaded field boundary, not a fake saved-field reload.
    let _ = owner.take_effects();
    owner
        .install_scene_commands(&[firered_data::quest_log::Command::Action {
            header: 39,
            duration: 0,
            data: [0; 4],
        }])
        .unwrap();
    owner.scene_started();
    g.quest_log_playback = Some(Box::new(owner));
}

fn recording_admission(g: &mut FireRedGame) {
    let scene = firered_data::quest_log::NativeScene::from_bytes(include_bytes!(
        "../../../docs/regression-quest-log-rom/pallet_scene.bin"
    )).unwrap();
    g.quest_log_recording = crate::quest_log::RecordingScene::begin(&mut g.quest_log, scene, 0);
    assert_eq!(g.quest_log_state(), 1);
}

#[test]
fn quest_log_clerk_guard_writes_the_native_result_in_all_three_states() {
    const CLERK: &str = "IndigoPlateau_PokemonCenter_1F_EventScript_Clerk";
    for state in 0..=2 {
        let mut g = field();
        match state {
            1 => recording_admission(&mut g),
            2 => scene_admission(&mut g),
            _ => {}
        }
        g.vars.set("VAR_RESULT", 0xbeef);
        let mut run = ScriptRun {
            ram: Default::default(), engine: ScriptEngine::Legacy, label: CLERK.into(),
            frames: vec![(CLERK.into(), 0)], owner: None, last_trainer: None,
            text_pointer: None, wait: ScriptWait::None, delay: 0,
        };
        assert!(matches!(g.step_script(&mut run), ScriptFlow::Continue));
        assert_eq!(g.vars.get("VAR_RESULT"), state);
        let (label, index) = run.frames.last().unwrap();
        assert_eq!((label.as_str(), *index), if state == 2 {
            ("EventScript_ReleaseEnd", 0)
        } else {
            (CLERK, 1)
        });
    }
}

#[test]
fn seafoam_current_records_the_north_dismount_and_defers_to_replayed_actions() {
    use crate::quest_log::{PlaybackActionKind, PlaybackState};
    let mut g = field();
    g.force_surf_avatar();
    recording_admission(&mut g);
    g.seafoam_current_landing();
    assert!(!g.surfing && g.stop_surf.is_some());
    let actions = g.quest_log_recording.as_mut().unwrap().actions_mut().unwrap();
    let last = actions.actions().last().unwrap();
    assert_eq!((last.kind, last.data, actions.delay()), (PlaybackActionKind::Graphics, [0, 0, 0, 5], 16));

    let mut g = field();
    g.force_surf_avatar();
    scene_admission(&mut g);
    for state in [PlaybackState::Running, PlaybackState::ActionEnd] {
        let q = g.quest_log_playback.as_mut().unwrap();
        q.set_transition_pause(state == PlaybackState::ActionEnd);
        assert_eq!(q.action_state(), state);
        g.seafoam_current_landing();
        assert!(g.surfing && g.stop_surf.is_none());
    }
}

fn field() -> FireRedGame {
    let mut g = FireRedGame::new(MAP).unwrap();
    for flag in ["oak_intro_seen", "pika_intro_seen", "starter_chosen"] {
        g.story_flags.push(flag.into());
    }
    g.set_flag("FLAG_SYS_POKEMON_GET");
    g.party = vec![Mon::new(&g.pokedex, "CHARIZARD", 40, &["TACKLE"])];
    g.text_speed = 2;
    g.teleport(4, 2); // declared initial location; no live warp
    g
}

fn wait(g: &FireRedGame) -> Option<ScriptWait> {
    g.script_run.as_ref().map(|r| r.wait.clone())
}

fn natural_gate(held_a: bool) {
    fn actual_callback(g: &mut FireRedGame, input: &InputState, tiles: &mut Vec<(i32,i32)>) {
        g.update(input);
        let tile=g.actor.tile();
        if tiles.last()!=Some(&tile) {
            let before=*tiles.last().unwrap();
            assert_eq!((tile.0-before.0).abs()+(tile.1-before.1).abs(),1,
                "a real held movement must not jump from {before:?} to {tile:?}");
            tiles.push(tile);
        }
    }
    let mut g = field();
    let mut actor_tiles=vec![g.actor.tile()];
    g.safari_active = true;
    g.safari_steps = 200;
    g.vars
        .set("VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE", 1);
    let mut input = InputState::new();
    if held_a {
        input.press(GbButton::A);
    }
    // Declared hardware-prefix admission: ReadKeys, not InputState.previous,
    // owns the raw HELD/NEW history consumed by the next actual Game.update.
    // This is not an earlier Quest Log callback or a simulated Continue load.
    let _ = read_keys(&input);
    scene_admission(&mut g);
    let mut saw_real_msgbox = false;
    for _ in 0..2000 {
        if wait(&g) == Some(ScriptWait::Button) {
            break;
        }
        actual_callback(&mut g, &input, &mut actor_tiles);
        saw_real_msgbox |= field_contains(&g,"Did you catch your fair share?");
    }
    assert!(saw_real_msgbox, "the real OnFrame reached its own msgbox");
    assert_eq!(wait(&g), Some(ScriptWait::Button));
    assert!(message_open(&g),"caller has not closed message");
    assert!(field_contains(&g,"Did you catch your fair share?"));
    assert!(printer_done(&g));
    assert!(g.dialogue.is_none(),"no decorative legacy printer");
    assert!(g.script_lock && g.script_lock_all);
    // Literal scrcmd.c WaitForAorBPress: prior0..119 false; prior120 true.
    // Starting this counter during printing or resetting it every poll fails.
    for poll in 1..=120 {
        actual_callback(&mut g, &input, &mut actor_tiles);
        assert_eq!(wait(&g), Some(ScriptWait::Button), "premature poll {poll}");
        assert!(message_open(&g) && g.script_lock_all);
    }
    actual_callback(&mut g, &input, &mut actor_tiles); // prior120: only native wait -> bytecode
    assert_eq!(wait(&g), Some(ScriptWait::None));
    assert!(message_open(&g) && g.script_lock_all);
    actual_callback(&mut g, &input, &mut actor_tiles); // now return -> caller's actual closemessage/movement
    assert!(
        !message_open(&g),
        "actual closemessage follows the returned macro"
    );
    for _ in 0..400 {
        if g.vars
            .get("VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE")
            == 0
            && g.script_run.is_none()
        {
            break;
        }
        actual_callback(&mut g, &input, &mut actor_tiles);
    }
    assert_eq!(
        g.vars
            .get("VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE"),
        0
    );
    // Original ExitWarpIn calls Exit = walk_down, walk_down, step_end.
    assert_eq!(actor_tiles,vec![(4,2),(4,3),(4,4)],"actual object tile transitions");
    assert_eq!(g.actor.tile(),(4,4));
    assert!(!g.safari_active);
    assert!(!g.script_lock && !g.script_lock_all);
    // Stop at this actual return; do not trigger a persisted-slot reload or
    // claim that this declared scene admission proved SAVE/cold Continue.
}

#[test]
fn quest_log_safari_onframe_default_msgbox_returns_naturally_without_ab() {
    natural_gate(false);
}

#[test]
fn quest_log_safari_msgbox_already_held_a_does_not_skip_or_restart_confirm_wait() {
    natural_gate(true);
}

fn command_admission(playback: bool, text: &str, kind: Option<&'static str>) -> FireRedGame {
    let mut g = field();
    g.teleport(4, 6); // declared clear floor below the counter, before admission
    if playback {
        scene_admission(&mut g);
    }
    // Declared caller ownership, before the real msgbox command is admitted.
    g.script_lock = true;
    g.script_lock_all = true;
    let owner = if kind == Some("MSGBOX_NPC") {
        let npc = g.npcs.iter().position(|n| n.active).expect("real gate NPC");
        g.select_object_event(npc);
        g.actor.set_facing(Direction::Down);
        g.npcs[npc].facing = Direction::Left;
        Some(npc)
    } else {
        None
    };
    let mut run = ScriptRun {
        ram: Default::default(),
        engine: ScriptEngine::Legacy,
        label: ROOT.into(),
        owner,
        frames: vec![(ROOT.into(), 0)],
        last_trainer: None,
        text_pointer: None,
        wait: ScriptWait::None,
        delay: 0,
    };
    g.string_var4 = text.into();
    let mut args = vec!["gStringVar4"];
    if let Some(kind) = kind {
        args.push(kind);
    }
    g.stub_stmt = Some(firered_data::object_scripts::Stmt {
        cmd: "msgbox",
        args,
    });
    assert!(
        matches!(g.step_script(&mut run), ScriptFlow::Continue),
        "actual callstd admission"
    );
    let expected = match kind {
        Some("MSGBOX_NPC") => "Std_MsgboxNPC",
        Some("MSGBOX_SIGN") => "Std_MsgboxSign",
        Some("MSGBOX_AUTOCLOSE") => "Std_MsgboxAutoclose",
        Some("MSGBOX_YESNO" | "5") => "Std_MsgboxYesNo",
        None | Some("MSGBOX_DEFAULT") => "Std_MsgboxDefault",
        _ => panic!("undeclared command-boundary macro"),
    };
    assert_eq!(run.engine, ScriptEngine::Legacy, "no engine/printer switch");
    assert_eq!(run.text_pointer.as_deref(), Some("gStringVar4"));
    assert_eq!(run.frames.last().unwrap().0, expected);
    assert_eq!(run.frames.len(), 2, "caller plus original standard callee");
    // Empty caller continuation belongs to this initial admitted fixture,
    // before any standard opcode executes. Never replace a live waiter.
    run.frames.remove(0);
    g.script_run = Some(run);
    g
}

fn prefix_callback(g: &mut FireRedGame) {
    g.native_field_message_vblank();
    let processed=read_keys(&InputState::new());
    g.native_capture_field_message_input(&processed);
    g.frame_button_pressed = false;
    // One actual opcode per observation exposes release BEFORE return. Real
    // printer/confirmation waits still consume every callback they require.
    g.tick_script_run_budget(1);
    g.tick_native_field_tasks();
    g.tick_field_movement_sprite_callbacks();
    g.tick_selected_faces();
    g.quest_log_auto_scroll(); // generic UI only; no second printer here
    assert!(g.dialogue.is_none(),"Std uses just the real field printer");
}

fn run_prefix_to_button(g: &mut FireRedGame) -> (bool, bool) {
    let mut second_page = false;
    let mut scroll = false;
    for _ in 0..2000 {
        if message_open(g) {
            let p=g.native_field_message.debug();
            second_page |= p["printer"]["state"]=="Clear";
            scroll |= matches!(p["printer"]["state"].as_str(),Some("ScrollStart"|"Scroll"));
            if !printer_done(g) {
                assert_ne!(
                    wait(g),
                    Some(ScriptWait::Button),
                    "printer precedes confirm"
                );
            }
        }
        if wait(g) == Some(ScriptWait::Button) {
            break;
        }
        prefix_callback(g);
    }
    assert_eq!(wait(g), Some(ScriptWait::Button));
    assert!(printer_done(&g));
    (second_page, scroll)
}

fn next_standard_command(g: &FireRedGame) -> &'static str {
    let (label, pc) = g.script_run.as_ref().unwrap().frames.last().unwrap();
    super::field_message_game::standard_statements(label).unwrap()[*pc].cmd
}

fn assert_120_then_native_return(g: &mut FireRedGame) {
    for poll in 1..=120 {
        prefix_callback(g);
        assert_eq!(wait(g), Some(ScriptWait::Button), "poll={poll}");
        assert!(message_open(&g) && g.script_lock);
    }
    // ScriptContext_RunScript native TRUE restores bytecode and returns now;
    // no suffix command may execute in this same callback.
    prefix_callback(g);
    assert_eq!(wait(g), Some(ScriptWait::None));
    assert!(message_open(&g) && g.script_lock);
}

#[test]
fn quest_log_default_std_runs_real_pages_scroll_and_one_confirm_wait() {
    let mut g = command_admission(true, r"ONE\pTWO\lTHREE", None);
    let (second_page, scroll) = run_prefix_to_button(&mut g);
    assert!(second_page && scroll, "both actual printer waits ran");
    assert_120_then_native_return(&mut g);
    assert_eq!(next_standard_command(&g), "return");
    prefix_callback(&mut g);
    assert!(
        g.script_run.is_none(),
        "actual Std_MsgboxDefault return ran"
    );
    assert!(
        message_open(&g),
        "Default leaves its window to the caller"
    );
}

#[test]
fn already_idle_printer_still_arms_waitmessage_and_yields_at_native_success() {
    let mut g = command_admission(true, "", None);
    prefix_callback(&mut g); // register printer; Task80 load state0 only
    assert!(g.dialogue.is_none());
    assert!(!printer_done(&g));
    assert_eq!(next_standard_command(&g), "waitmessage");
    // Task-only callbacks run draw1 and real EOS2, admitting an idle printer
    // before waitmessage. No script opcode or live waiter is rewritten.
    g.tick_native_field_tasks();
    g.tick_native_field_tasks();
    assert!(printer_done(&g));
    prefix_callback(&mut g);
    assert_eq!(
        wait(&g),
        Some(ScriptWait::FieldPrinter),
        "SetupNativeScript yields even when idle"
    );
    prefix_callback(&mut g);
    assert_eq!(
        wait(&g),
        Some(ScriptWait::None),
        "predicate returned, no next opcode yet"
    );
    assert_eq!(next_standard_command(&g), "waitbuttonpress");
    prefix_callback(&mut g);
    assert_eq!(wait(&g), Some(ScriptWait::Button));
}

fn standard_release_lifecycle(kind: &'static str, all: bool) {
    let mut g = command_admission(true, "STANDARD MESSAGE", Some(kind));
    run_prefix_to_button(&mut g);
    assert!(g.script_lock);
    if kind == "MSGBOX_NPC" {
        assert!(!g.script_lock_all, "actual lock chose selected-object mode");
        let ObjectSlotOwner::Npc(npc) = g.selected_object_event().unwrap() else {
            panic!("selected NPC");
        };
        assert_eq!(
            g.npcs[npc].facing,
            Direction::Up,
            "actual faceplayer sprite callback ran"
        );
    } else if all {
        assert!(g.script_lock_all, "actual lockall prefix ran");
    }
    assert_120_then_native_return(&mut g);
    assert_eq!(
        next_standard_command(&g),
        if all { "releaseall" } else { "release" }
    );
    // This callback executes only the real release opcode; script return has
    // NOT executed, so terminal cleanup cannot mask a missing release/window.
    prefix_callback(&mut g);
    assert_eq!(wait(&g), Some(ScriptWait::None));
    assert_eq!(next_standard_command(&g), "return");
    assert!(!message_open(&g), "{kind} real release hid the window");
    // scrcmd.c release* unfreezes objects; script.c keeps player controls
    // locked while the primary context still has its return to execute.
    assert!(g.script_lock && !g.script_lock_all);
    assert!(g.script_input_context_enabled());
    assert!(g.script_lock_owner.is_none());
    prefix_callback(&mut g);
    assert!(g.script_run.is_none(), "actual standard return completed");
    assert!(!g.script_lock, "ScriptContext shutdown releases player controls");
}

#[test]
fn quest_log_npc_std_releases_window_and_selected_lock_before_return() {
    standard_release_lifecycle("MSGBOX_NPC", false);
}
#[test]
fn quest_log_sign_std_releases_window_and_lockall_before_return() {
    standard_release_lifecycle("MSGBOX_SIGN", true);
}
#[test]
fn quest_log_autoclose_std_releases_window_but_keeps_controls_locked_until_return() {
    standard_release_lifecycle("MSGBOX_AUTOCLOSE", false);
}

#[test]
fn ordinary_default_confirmation_needs_new_physical_ab_and_keeps_caller_window() {
    for key in [GbButton::A, GbButton::B] {
        let mut g = command_admission(false, "ORDINARY", None);
        run_prefix_to_button(&mut g);
        for _ in 0..300 {
            prefix_callback(&mut g);
        }
        assert_eq!(
            wait(&g),
            Some(ScriptWait::Button),
            "ordinary mode never auto-confirms"
        );
        let mut input = InputState::new();
        input.press(key);
        g.update(&input);
        assert_eq!(wait(&g), Some(ScriptWait::None), "real {key:?} confirmed");
        assert_eq!(next_standard_command(&g), "return");
        assert!(
            message_open(&g),
            "confirm edge does not close a Default window"
        );
        input.begin_frame();
        g.update(&input);
        assert!(g.script_run.is_none());
        assert!(message_open(&g), "caller must use closemessage/release");
    }
}

#[test]
fn ordinary_npc_confirmation_runs_actual_release_after_physical_a_or_b() {
    for key in [GbButton::A, GbButton::B] {
        let mut g = command_admission(false, "ORDINARY NPC", Some("MSGBOX_NPC"));
        run_prefix_to_button(&mut g);
        let mut input = InputState::new();
        input.press(key);
        g.update(&input);
        assert_eq!(wait(&g), Some(ScriptWait::None));
        assert!(
            message_open(&g) && g.script_lock,
            "native return still owns this callback"
        );
        input.begin_frame();
        g.update(&input);
        assert!(g.script_run.is_none());
        assert!(
            !message_open(&g),
            "actual macro release closed its window"
        );
        assert!(!g.script_lock && !g.script_lock_all);
    }
}

#[test]
fn fan_club_welcome_requires_ab_before_the_fan_approaches() {
    // Declared postgame scene admission. Run the actual map OnFrame, standard
    // msgbox and movement commands; never rewrite a live waiter or printer.
    let mut g = field();
    g.fan_club_game_clear();
    g.enter_map("SaffronCity_PokemonTrainerFanClub", 5, 15);
    g.actor.set_facing(Direction::Up);
    for _ in 0..2000 {
        if wait(&g) == Some(ScriptWait::Button) { break; }
        g.update(&InputState::new());
    }
    assert_eq!(wait(&g), Some(ScriptWait::Button));
    assert!(field_contains(&g, "Huh?"));
    let frames = g.script_run.as_ref().unwrap().frames.clone();
    for _ in 0..240 { g.update(&InputState::new()); }
    for key in [GbButton::Left, GbButton::Start, GbButton::Select] {
        let mut input = InputState::new();
        input.press(key);
        g.update(&input);
        for _ in 0..8 { g.update(&InputState::new()); }
        assert_eq!(wait(&g), Some(ScriptWait::Button), "{key:?} is not A/B");
        assert_eq!(g.script_run.as_ref().unwrap().frames, frames);
        assert_eq!(g.actor.tile(), (5, 15));
        assert!(g.script_lock_all && g.menu.is_none());
    }
    let mut input = InputState::new();
    input.press(GbButton::A);
    g.update(&input);
    assert_eq!(wait(&g), Some(ScriptWait::None), "native success yields first");
    for _ in 0..600 {
        g.update(&InputState::new());
        if field_contains(&g, "Are you maybe") { break; }
    }
    assert!(field_contains(&g, "Are you maybe"));
    let girl = g.npcs.iter().find(|npc| npc.script.ends_with("_CrushGirl")).unwrap();
    assert_eq!(girl.tile(), (6, 15));
    assert_eq!(g.actor.tile(), (5, 15));
    assert_eq!(g.actor.facing(), Direction::Right);
    assert_eq!(g.vars.get("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB"), 1);
    assert!(g.script_lock_all);
}

#[test]
fn terminal_npc_msgbox_preserves_start_confirmation() {
    let mut g = command_admission(false, "TERMINAL NPC", Some("MSGBOX_NPC"));
    run_prefix_to_button(&mut g);
    assert_eq!(next_standard_command(&g), "release");
    let mut input = InputState::new();
    input.press(GbButton::Start);
    g.update(&input);
    assert_eq!(wait(&g), Some(ScriptWait::None));
    assert!(message_open(&g) && g.script_lock);
    g.update(&InputState::new());
    assert!(g.script_run.is_none());
    assert!(!message_open(&g) && !g.script_lock);
    assert!(g.menu.is_none(), "release callback still owns the frame");
    g.update(&InputState::new());
    assert!(g.menu.is_some(), "registered START opens the menu on the next CB1");
}

fn terminal_original_npc(engine: ScriptEngine) -> FireRedGame {
    terminal_original_npc_options(engine, None, None)
}

fn terminal_original_npc_options(engine: ScriptEngine, held: Option<GbButton>,
    registration: Option<(&str, bool)>) -> FireRedGame {
    // Declared field/engine fixture. Execute the original object, Std msgbox,
    // freeze, faceplayer and printer; never replace a running wait or cursor.
    let mut g = field();
    g.enter_map("PalletTown", 8, 8);
    // Original HELP intercepts shoulders before field callbacks in mode 0.
    // The shoulder-channel fixture uses the real OPTIONS L/R mode instead.
    if matches!(held, Some(GbButton::L | GbButton::R)) { g.button_mode = 1; }
    if let Some((item, present)) = registration {
        g.registered_item = Some(item.into());
        if present { g.bag.add(item, 1); }
    }
    g.actor.set_facing(Direction::Up);
    g.vars.set("VAR_FACING", 2);
    let owner = g.npcs.iter().position(|npc| npc.script == "PalletTown_EventScript_FatMan").unwrap();
    g.select_object_event(owner);
    assert!(match engine {
        ScriptEngine::Native => g.start_native_script("PalletTown_EventScript_FatMan", Some(owner)),
        ScriptEngine::Legacy => g.start_script("PalletTown_EventScript_FatMan", Some(owner)),
    });
    for _ in 0..2000 {
        if terminal_button_wait(&g) { break; }
        let mut input = InputState::new();
        if let Some(key) = held { input.press(key); }
        if g.native_field_message.debug()["printer"]["waiting_new_ab"] == true {
            input.press(GbButton::A);
        }
        g.update(&input);
    }
    assert!(terminal_button_wait(&g), "{}", g.debug_field_interaction());
    assert!(g.script_wait_followed_by_release(g.script_run.as_ref().unwrap()));
    assert!(printer_done(&g));
    g
}

fn terminal_button_wait(g: &FireRedGame) -> bool {
    g.script_run.as_ref().is_some_and(|run| match run.engine {
        ScriptEngine::Legacy => run.wait == ScriptWait::Button,
        ScriptEngine::Native => g.native_script.primary.mode == native_script_game::Mode::Native
            && g.native_script.primary.native == Some(native_script_game::Predicate::Button),
    })
}

#[test]
fn both_script_engines_defer_start_until_the_callback_after_release() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        let mut g = terminal_original_npc(engine);
        let tile = g.actor.tile();
        let mut input = InputState::new();
        input.press(GbButton::Start);
        g.update(&input);
        assert!(!terminal_button_wait(&g));
        assert!(message_open(&g) && g.script_run.is_some() && g.menu.is_none());
        g.update(&InputState::new());
        assert!(g.script_run.is_none() && !message_open(&g) && g.menu.is_none());
        g.update(&InputState::new());
        assert!(g.menu.is_some(), "{engine:?} retained the released START");
        assert_eq!(g.actor.tile(), tile);
    }
}

#[test]
fn native_waitstate_consumes_registered_input_while_field_controls_stay_locked() {
    use firered_data::object_scripts::{Script, Stmt};
    use std::sync::OnceLock;
    static SOURCE: OnceLock<Script> = OnceLock::new();
    // Declared bytecode fixture for script.c::ScriptContext_IsEnabled:
    // Waiting is disabled too. Run actual opcodes, without editing a live wait.
    const LABEL: &str = "ReleasedWaitstateFixture";
    let source = SOURCE.get_or_init(|| Script { runnable: true, stmts: [(LABEL,
        ["waitbuttonpress", "release", "waitstate", "end"].into_iter()
            .map(|cmd| Stmt { cmd, args: vec![] }).collect())].into_iter().collect() });
    let mut g = field();
    g.native_script.fixture = Some((LABEL, source));
    assert!(g.start_native_script(LABEL, None));
    g.update(&InputState::new());
    assert!(terminal_button_wait(&g));
    let mut input = InputState::new();
    input.press(GbButton::Start);
    g.update(&input);
    assert!(g.script_run.is_some() && g.menu.is_none());
    g.update(&InputState::new());
    assert_eq!(g.native_script.status, native_script_game::Status::Waiting);
    // release unfreezes objects, not script.c's separate control lock. CB1
    // still consumes its local override before checking that lock.
    assert!(g.field_controls_locked() && g.menu.is_none());
    assert!(g.native_script.input.has_field_handoff());
    g.update(&InputState::new());
    assert!(!g.native_script.input.has_field_handoff(), "Waiting counts as disabled too");
    assert!(g.menu.is_none() && g.field_controls_locked(), "the swallowed pad cannot open a menu");
    assert!(g.script_run.is_some(), "waitstate's caller remains retained");
    assert_eq!(g.native_script.status, native_script_game::Status::Waiting);
}

#[test]
fn both_script_engines_handoff_one_direction_without_replacing_global_keys() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        let mut g = terminal_original_npc(engine);
        let tile = g.actor.tile();
        let mut input = InputState::new();
        input.press(GbButton::Left);
        g.update(&input);
        assert!(!terminal_button_wait(&g));
        assert_eq!(g.actor.facing(), Direction::Up);
        g.update(&InputState::new());
        assert!(g.script_run.is_none() && !message_open(&g));
        assert_eq!(g.actor.facing(), Direction::Up, "release must not turn early");
        let mut competing = InputState::new();
        competing.press(GbButton::Start);
        g.update(&competing);
        assert_eq!(g.actor.facing(), Direction::Left);
        assert!(g.native_field_message_keys().is_just_pressed(GbButton::Start), "global keys unchanged");
        assert!(g.menu.is_none(), "FieldInput used the saved direction, not the new START");
        for _ in 0..32 { g.update(&InputState::new()); }
        assert_eq!(g.actor.tile(), tile, "a released direction turns once, without an extra step");
        assert!(!g.actor.is_moving() && g.menu.is_none());
    }
}

#[test]
fn both_script_engines_reject_facing_direction_and_do_not_handoff_ab() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        let mut g = terminal_original_npc(engine);
        let up = InputState::from_explicit_channels(GbButton::Up.bit_mask(), 0, 0);
        for _ in 0..12 { g.update(&up); }
        assert!(terminal_button_wait(&g), "same VAR_FACING cannot dismiss");
        // A/B still confirm both engines and do not create a deferred action.
        let mut input = InputState::new();
        input.press(GbButton::B);
        g.update(&input);
        assert!(!terminal_button_wait(&g));
        for _ in 0..32 { g.update(&InputState::new()); }
        assert!(g.script_run.is_none() && g.menu.is_none());
        assert_eq!(g.actor.facing(), Direction::Up);
    }
}

#[test]
fn both_script_engines_accept_held_start_and_r_but_require_new_l() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        for key in [GbButton::Start, GbButton::R, GbButton::L] {
            let mut g = terminal_original_npc_options(engine, Some(key), None);
            let mut input = InputState::new();
            input.press(key);
            g.update(&input);
            if key == GbButton::L {
                assert!(terminal_button_wait(&g), "L held through printing cannot confirm");
                g.update(&InputState::new());
                g.update(&input);
            }
            assert!(!terminal_button_wait(&g), "{engine:?} {key:?}");
            g.update(&InputState::new());
            assert!(g.script_run.is_none() && !message_open(&g));
            g.update(&InputState::new());
            assert_eq!(g.menu.is_some(), key == GbButton::Start);
            assert!(g.native_field_message_keys().raw_current() == 0, "no synthetic global shoulder keys");
        }
    }
}

#[test]
fn default_help_mode_keeps_shoulder_priority_over_a_terminal_wait() {
    let mut g = terminal_original_npc(ScriptEngine::Native);
    assert_eq!(g.button_mode, 0);
    let mut input = InputState::new();
    input.press(GbButton::L);
    g.update(&input);
    assert_ne!(g.help.video_state, 0);
    assert!(terminal_button_wait(&g));
    for _ in 0..120 { g.update(&InputState::new()); }
    // First HELP use has its own welcome page, confirmed only with A.
    let mut confirm = InputState::new();
    confirm.press(GbButton::A);
    g.update(&confirm);
    for _ in 0..8 { g.update(&InputState::new()); }
    assert!(terminal_button_wait(&g), "HELP's A cannot also confirm dialogue");
    g.update(&input);
    for _ in 0..120 { g.update(&InputState::new()); }
    assert_eq!(g.help.video_state, 0);
    assert!(terminal_button_wait(&g), "HELP suspension must not consume the wait");
}

#[test]
fn select_after_terminal_dialogue_uses_the_original_empty_registration_script() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        for registration in [None, Some(("BICYCLE", false))] {
        let mut g = terminal_original_npc_options(engine, None, registration);
        let mut input = InputState::new();
        input.press(GbButton::Select);
        g.update(&input);
        assert!(!terminal_button_wait(&g));
        g.update(&InputState::new());
        assert!(g.script_run.is_none() && !message_open(&g));
        g.update(&InputState::new());
        assert_eq!(g.script_run.as_ref().unwrap().label, "EventScript_BagItemCanBeRegistered");
        for _ in 0..1000 {
            if terminal_button_wait(&g) { break; }
            g.update(&InputState::new());
        }
        assert!(terminal_button_wait(&g));
        assert!(field_contains(&g, "registered to SELECT for easy use."));
        assert!(g.registered_item.is_none());
        assert!(!g.show_debug);
        }
    }
}

#[test]
fn select_handoff_uses_the_registered_item_once_after_release() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        let mut g = terminal_original_npc_options(engine, None, Some(("BICYCLE", true)));
        let mut input = InputState::new();
        input.press(GbButton::Select);
        g.update(&input);
        assert!(!terminal_button_wait(&g));
        assert!(!g.bike_riding);
        g.update(&InputState::new());
        assert!(g.script_run.is_none() && !g.bike_riding);
        g.update(&InputState::new());
        assert!(g.bike_riding);
        for _ in 0..32 { g.update(&InputState::new()); }
        assert!(g.bike_riding, "saved SELECT must not repeat and dismount");
        assert_eq!(g.bag.count("BICYCLE"), 1);
        assert_eq!(g.registered_item.as_deref(), Some("BICYCLE"));
    }
}

#[test]
fn fan_club_member_default_msgbox_returns_to_release_on_start() {
    let mut g = field();
    g.fan_club_game_clear();
    g.vars.set("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", 2);
    g.enter_map("SaffronCity_PokemonTrainerFanClub", 6, 13);
    g.actor.set_facing(Direction::Right);
    let mut input = InputState::new();
    input.press(GbButton::A);
    g.update(&input);
    for _ in 0..2000 {
        if wait(&g) == Some(ScriptWait::Button) { break; }
        let mut input = InputState::new();
        if g.native_field_message.debug()["printer"]["waiting_new_ab"] == true {
            input.press(GbButton::A);
        }
        g.update(&input);
    }
    assert_eq!(wait(&g), Some(ScriptWait::Button));
    assert_eq!(next_standard_command(&g), "return");
    assert!(g.script_run.as_ref().unwrap().frames.iter()
        .any(|(label, _)| label.ends_with("_CrushGirlPlayersFan")));
    let mut input = InputState::new();
    input.press(GbButton::Start);
    g.update(&input);
    assert_eq!(wait(&g), Some(ScriptWait::None));
    assert!(message_open(&g) && g.script_lock);
    g.update(&InputState::new());
    assert!(g.script_run.is_none());
    assert!(!message_open(&g) && !g.script_lock);
    assert_eq!(g.actor.tile(), (6, 13));
    assert_eq!(g.fan_counter(), 1920);
}

#[test]
fn physical_a_on_waitbuttonpress_arming_callback_does_not_advance_the_dialogue() {
    let mut g = command_admission(false, "ARMING EDGE", None);
    for _ in 0..1000 {
        if wait(&g) == Some(ScriptWait::FieldPrinter)
            && printer_done(&g)
        {
            break;
        }
        prefix_callback(&mut g);
    }
    assert_eq!(wait(&g), Some(ScriptWait::FieldPrinter));
    prefix_callback(&mut g); // native printer return only
    assert_eq!(wait(&g), Some(ScriptWait::None));
    assert_eq!(next_standard_command(&g), "waitbuttonpress");
    let mut input = InputState::new();
    input.press(GbButton::A);
    g.update(&input); // actual opcode arms; no native predicate call yet
    assert_eq!(wait(&g), Some(ScriptWait::Button));
    assert!(
        message_open(&g),
        "this fresh edge cannot leak into Dialogue.advance"
    );
    input.begin_frame();
    g.update(&input); // held A, no new edge
    assert_eq!(wait(&g), Some(ScriptWait::Button));
    g.update(&InputState::new());
    let mut fresh = InputState::new();
    fresh.press(GbButton::B);
    g.update(&fresh);
    assert_eq!(wait(&g), Some(ScriptWait::None));
    assert!(message_open(&g));
}

#[test]
fn ordinary_yesno_std_creates_actual_task80_and_preserves_message_after_answer() {
    for (kind, key, expected) in [("MSGBOX_YESNO", GbButton::A, 1), ("5", GbButton::B, 0)] {
        let mut g = command_admission(false, "QUESTION?", Some(kind));
        for _ in 0..1000 {
            if yes_no_task(&g).is_some_and(|task|task.data[2]>=5) {
                break;
            }
            g.update(&InputState::new());
        }
        assert!(printer_done(&g));
        assert!(yes_no_task(&g).is_some_and(|task|task.data[2]>=5));
        assert!(g.legacy_field_yes_no_pending());
        assert!(g.dialogue.is_none());
        assert_eq!(g.vars.get("VAR_RESULT"), 255, "not answered by admission");
        assert_eq!(wait(&g), Some(ScriptWait::FieldYesNo));
        assert!(!g.script_input_context_enabled(), "YESNO stops the primary context");
        let mut input = InputState::new();
        input.press(key);
        g.update(&input);
        assert_eq!(g.vars.get("VAR_RESULT"), expected);
        assert_eq!(wait(&g), Some(ScriptWait::None));
        assert!(g.script_input_context_enabled(), "Task80 explicitly enabled the caller");
        assert!(g.script_lock, "Enable keeps the independent field-control lock");
        assert!(yes_no_task(&g).is_none());
        assert!(!g.legacy_field_yes_no_pending());
        assert!(
            message_open(&g),
            "task80 removes its own menu, not the message"
        );
        input.begin_frame();
        g.update(&input);
        assert!(
            g.script_run.is_none(),
            "real standard return followed the answer"
        );
        assert!(
            message_open(&g),
            "caller retains field window ownership"
        );
    }
}

#[test]
fn playback_yesno_std_uses_real_avoid_display_instead_of_a_fake_answer_or_button_timer() {
    let mut g = command_admission(true, "QUESTION?", Some("MSGBOX_YESNO"));
    for _ in 0..1000 {
        if g.quest_log_field.aborted_display {
            break;
        }
        assert_ne!(wait(&g), Some(ScriptWait::Button));
        prefix_callback(&mut g);
    }
    assert!(
        g.quest_log_field.aborted_display,
        "yesnobox executed its original QL_AvoidDisplay gate"
    );
    assert!(
        g.pending_choice.is_none(),
        "aborted display never created an answer owner"
    );
    assert!(yes_no_task(&g).is_none());
    assert!(g.dialogue.is_none());
    assert_ne!(wait(&g), Some(ScriptWait::Button));
    // Bounded at the real avoidance admission: not a claim that this prefix
    // fixture executed task80 fade, full scene restoration or SAVE cold read.
}

#[test]
fn studio_draft_msgbox_preserves_owned_text_caller_and_real_standard_return() {
    let request = serde_json::json!({
        "map":"PalletTown","script":"Entry","x":8,"y":8,
        "party":[{"species":"CHARIZARD","level":40,"moves":["TACKLE"]}],
        "inputs":[{"frame":200,"button":"A"}],
        "draft":{"entry":"Entry","texts":{"OwnedGreeting":"UNSAVED OWNED MESSAGE!$"},
            "branches":{"Entry":[["msgbox",["OwnedGreeting"]],["closemessage",[]],
                ["setflag",["FLAG_STUDIO_MSGBOX_RETURNED"]],["end",[]]]}}
    });
    let mut scene = studio_scene_preview::ScenePreview::new(&request.to_string()).unwrap();
    let read = |bytes: Vec<u8>| -> serde_json::Value {
        serde_json::from_slice(&bytes[240 * 160 * 4..]).unwrap()
    };
    let before = read(scene.render(120).unwrap());
    assert_eq!(before["source"], "draft");
    assert_eq!(
        before["dialogue"], true,
        "actual draft text opened through message0"
    );
    assert_eq!(before["watch"]["FLAG_STUDIO_MSGBOX_RETURNED"], false);
    let after = read(scene.render(400).unwrap());
    assert_eq!(
        after["watch"]["FLAG_STUDIO_MSGBOX_RETURNED"], true,
        "real standard return reached its owned caller continuation"
    );
    assert_eq!(
        after["dialogue"], false,
        "actual caller closemessage removed window"
    );
    assert_eq!(after["script_locked"], false);
    assert_eq!(after["finished"], true);
}

#[test]
fn default_caller_delay_keeps_script_message_until_its_real_closemessage() {
    let request = serde_json::json!({
        "map":"PalletTown","script":"Entry","x":8,"y":8,
        "party":[{"species":"CHARIZARD","level":40,"moves":["TACKLE"]}],
        "inputs":[{"frame":200,"button":"A"},{"frame":250,"button":"B"}],
        "draft":{"entry":"Entry","texts":{"OwnedGreeting":"SCRIPT OWNED WINDOW!$"},
            "branches":{"Entry":[["msgbox",["OwnedGreeting"]],["delay",["300"]],
                ["closemessage",[]],["setflag",["FLAG_STUDIO_MSGBOX_CLOSED"]],["end",[]]]}}
    });
    let mut scene = studio_scene_preview::ScenePreview::new(&request.to_string()).unwrap();
    let read = |bytes: Vec<u8>| -> serde_json::Value {
        serde_json::from_slice(&bytes[240 * 160 * 4..]).unwrap()
    };
    let after_confirm = read(scene.render(220).unwrap());
    assert_eq!(
        after_confirm["dialogue"], true,
        "real Default return leaves the field window"
    );
    let after_extra_b = read(scene.render(270).unwrap());
    assert_eq!(
        after_extra_b["dialogue"], true,
        "a later unrelated B during actual caller delay cannot remove an inactive script printer"
    );
    assert_eq!(after_extra_b["watch"]["FLAG_STUDIO_MSGBOX_CLOSED"], false);
    let after_close = read(scene.render(600).unwrap());
    assert_eq!(after_close["dialogue"], false);
    assert_eq!(
        after_close["watch"]["FLAG_STUDIO_MSGBOX_CLOSED"], true,
        "only the actual subsequent closemessage/marker completed"
    );
    assert_eq!(after_close["finished"], true);
}

#[test]
fn generic_non_script_box_still_closes_on_a_real_new_a_or_b() {
    for key in [GbButton::A, GbButton::B] {
        let mut g = field();
        // Declared ordinary non-script box. This is not an injected live
        // printer/wait transition or a converted script-message owner.
        g.dialogue = Some(Dialogue::new("GENERIC BOX"));
        for _ in 0..300 {
            g.update(&InputState::new());
        }
        assert!(g.dialogue.as_ref().unwrap().printer_done());
        let mut input = InputState::new();
        input.press(key);
        g.update(&input);
        assert!(
            g.dialogue.is_none(),
            "unmarked generic {key:?} still closes"
        );
    }
}

#[test]
fn completed_default_display_does_not_replace_the_real_field_control_lock() {
    let mut g = command_admission(false, "KEPT FIELD DISPLAY", None);
    run_prefix_to_button(&mut g);
    let mut a = InputState::new();
    a.press(GbButton::A);
    g.update(&a);
    a.begin_frame();
    g.update(&a); // actual Std return, no caller close admitted
    assert!(g.script_run.is_none() && message_open(&g));
    assert!(
        !g.field_controls_locked(),
        "the real script owner released field controls"
    );
    let before = g.actor.tile();
    let mut right = InputState::new();
    right.press(GbButton::Right);
    for _ in 0..60 {
        g.update(&right);
        right.begin_frame();
        assert!(message_open(&g), "walking does not fake a closemessage");
        if g.actor.tile() != before {
            break;
        }
    }
    assert_ne!(
        g.actor.tile(),
        before,
        "actual direction input can move on declared clear floor while inactive display remains"
    );
    assert!(!g.field_controls_locked());
}
