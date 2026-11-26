//! Real Game.update after initial fixture registration, compared to actual C
//! Step0/Step1 bodies. No mid-course state, position, fade or task injections.
use super::*;
fn fixture()->FireRedGame {
    init_keys();let mut game=FireRedGame::new("Route1").unwrap();
    game.story_flags.extend(["oak_intro_seen".into(),"pika_intro_seen".into(),"starter_chosen".into()]);
    game.script_run=None;game.cutscene=None;game.dialogue=None;game.menu=None;game.movements.clear();
    game.native_field_tasks.reset();game.native_init_field_message_box();
    for npc in 0..game.npcs.len() {game.freeze_npc(npc);}
    game.teleport(4,4);game.actor.set_facing(Direction::Right);game.face_player_animation();
    game.script_lock=true;game.script_lock_all=false;game
}
#[test]
fn actual_game_all_four_run_slow_step0_entries_match_original48_callbacks_and_typed_raw44() {
    let rows=include_str!("../../../../../../assets/recreation-navel-rock/drafts/raw-slow-run-entry-next-001/actual-original-002/plain-run-1.jsonl").lines()
        .map(|line|serde_json::from_str::<serde_json::Value>(line).unwrap()).collect::<Vec<_>>();
    assert_eq!(rows.len(),48);let mut compared=0;
    for direction in 1u8..=4 {
        for typed in [false,true] {
            let mut game=fixture();let slot=game.object_slot_for(ObjectSlotOwner::Player).unwrap();
            let raw=0x40+direction;
            let action=if typed {
                let dir=match direction {1=>firered_data::movement::Dir::Down,2=>firered_data::movement::Dir::Up,
                    3=>firered_data::movement::Dir::Left,_=>firered_data::movement::Dir::Right};
                firered_data::movement_native::Action::from_instruction(firered_data::movement::Instruction::PlayerRunSlow(dir)).unwrap()
            }else {firered_data::movement_native::Action::from_id(raw).unwrap()};
            assert_eq!(action.id,raw);assert!(!game.native_set_held_action(slot,action));
            for row in rows.iter().filter(|row|row["direction"]==u64::from(direction)) {
                let frame=row["frame"].as_u64().unwrap();if frame!=0 {game.update(&InputState::new());}
                let actual=game.native_player_action_snapshot().unwrap();
                assert_eq!(actual.action,raw,"direction{direction} typed{typed} frame{frame}");
                assert!(actual.held_active);assert!(!actual.single_active);
                assert_eq!(actual.held_finished,row["done"]==1,"row={row}");
                assert_eq!((game.actor.px(),game.actor.py()),
                    (row["x"].as_f64().unwrap() as f32,row["y"].as_f64().unwrap() as f32),"direction{direction} typed{typed}: {row}");
                if frame!=0 {
                    assert_eq!(FireRedGame::saved_direction(game.actor.facing())+1,row["facing"].as_u64().unwrap() as u8,"row={row}");
                    assert_eq!(FireRedGame::saved_direction(game.actor.movement_direction())+1,row["movement"].as_u64().unwrap() as u8,"row={row}");
                    let point=|name:&str|(row[name][0].as_i64().unwrap() as i32,row[name][1].as_i64().unwrap() as i32);
                    assert_eq!(game.object_ground_coords(ObjectSlotOwner::Player),(point("current"),point("previous")),"row={row}");
                    assert_eq!(game.player_animation.number,row["requested_anim"].as_u64().unwrap() as u8,"row={row}");
                    assert_eq!(game.player_animation.paused,row["paused"]==1,"row={row}");
                }
                assert_eq!(game.native_script.error,None);compared+=1;
            }
            assert_eq!(game.held_state(ObjectSlotOwner::Player),Some(HeldMovement::Finished));
            let before=(game.actor.px(),game.actor.py());game.update(&InputState::new());
            assert_eq!((game.actor.px(),game.actor.py()),before);
            assert!(game.native_player_action_snapshot().unwrap().held_finished);
        }
    }
    assert_eq!(compared,96,"48 independent source rows, both raw and typed registration routes");
}
