//! Exercise the production QL loader with live owners left by the old field.
//! NORMAL and WARP are controlled inputs; the scene is the original recorded
//! Pallet fixture. No persistent save slot is read or written by these courses.
use super::*;

fn pending_scene(start_type: u8) -> FireRedGame {
    use firered_data::quest_log::{NativeScene, SceneBank};
    let mut game = FireRedGame::new("PalletTown_PlayersHouse_2F").unwrap();
    let scene = NativeScene::from_bytes(include_bytes!(
        "../../../firered/docs/regression-quest-log-rom/pallet_scene.bin"
    )).unwrap();
    let mut bank = SceneBank::default();
    bank.begin(scene);
    bank.end_scene();
    game.quest_log = bank;
    game.quest_log_playback = QuestLogPlayback::new([start_type, 0, 0, 0]);
    game.quest_log_field.pending = Some(Load::Scene(0, start_type));
    game
}

fn load(game: &mut FireRedGame) {
    assert!(game.quest_log_loader_callback());
    assert!(game.quest_log_field.error.is_none(), "{:?}", game.quest_log_field.error);
    assert_eq!(game.quest_log_field.loads, 1);
    assert_eq!(game.map.name(), "PalletTown");
}

#[test]
fn quest_log_scene_resume_retires_live_task50_but_preserves_ewram_pointers() {
    use crate::field_tasks::Function;
    use firered_data::movement_native::Action;
    for start_type in [1, 2] {
        let mut game = pending_scene(start_type);
        let player = game.object_slot_for(ObjectSlotOwner::Player).unwrap();
        assert!(!game.native_start_movement_slot(Some(player), vec![
            Action::parse("walk_down").unwrap(), Action::parse("step_end").unwrap(),
        ]).unwrap());
        game.tick_native_field_tasks();
        assert_eq!(game.object_held[player], Some(HeldMovement::Running));
        assert!(game.native_field_tasks.pool.slots.iter().any(|t|
            t.active && t.function == Function::ScriptMovement));
        let pointers = game.native_movement_programs.pointers;
        assert!(pointers.iter().any(Option::is_some));
        load(&mut game);
        assert!(!game.native_field_tasks.pool.slots.iter().any(|t|
            t.active && t.function == Function::ScriptMovement),
            "ResumeMap must reset the actual shared Task50, start_type={start_type}");
        assert_eq!(game.native_movement_programs.pointers, pointers,
            "ResetTasks does not erase the independent EWRAM script pointers");
        assert!(game.native_held_actions.iter().all(Option::is_none));
        assert!(game.object_held.iter().all(Option::is_none));
        assert!(game.script_movement_slots.iter().all(Option::is_none));
    }
}

#[test]
fn quest_log_scene_setup_retires_waiting_native_script_context() {
    use crate::game::native_script_game::Status;
    for start_type in [1, 2] {
        let mut game = pending_scene(start_type);
        game.native_script_setup();
        game.native_script_stop();
        assert_eq!(game.native_script.status, Status::Waiting);
        load(&mut game);
        assert_eq!(game.native_script.status, Status::Shutdown,
            "both QL setup callbacks call ScriptContext_Init, start_type={start_type}");
        assert!(game.native_script.error.is_none());
        assert!(game.script_lock && game.warp_anim.is_some(),
            "the fresh QL field-exit fade owns controls after setup, start_type={start_type}");
    }
}

#[test]
fn quest_log_scene_init_overworld_retires_old_field_printer_and_task() {
    use crate::field_tasks::Function;
    for start_type in [1, 2] {
        let mut game = pending_scene(start_type);
        assert!(game.native_show_field_message(vec![0xbb, 0xff], false).unwrap());
        assert!(!game.native_field_message.hidden());
        assert!(game.native_field_tasks.pool.slots.iter().any(|t|
            t.active && t.function == Function::DrawFieldMessage));
        load(&mut game);
        assert!(game.native_field_message.hidden(),
            "InitOverworldBgs must initialize the real message resource, start_type={start_type}");
        assert!(game.native_field_message.debug()["printer"].is_null());
        assert!(!game.native_field_tasks.pool.slots.iter().any(|t|
            t.active && t.function == Function::DrawFieldMessage));
    }
}
