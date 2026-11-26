//! Initial fixture setup only; every later service tick is one real Game.update.
//! Delay expectations are independently executed original C Task50 and original
//! movement-delay Sprite functions. The comparator observes end-CB Sprite phase
//! only; it does not claim every original Sprite RAM field is projected here.
use super::*;
use firered_data::movement::{Dir,Instruction as I,Speed};
use crate::field_tasks::Function;
fn fixture()->FireRedGame {
    init_keys();let mut g=FireRedGame::new("PalletTown").unwrap();
    g.story_flags.extend(["oak_intro_seen".into(),"pika_intro_seen".into(),"starter_chosen".into()]);
    g.script_run=None;g.dialogue=None;g.cutscene=None;g.menu=None;g.script_overlay=None;
    g.movements.clear();g.native_field_tasks.reset();g.native_init_field_message_box();
    g.script_lock=true;g.script_lock_all=true;g.teleport(8,9);
    for i in 0..g.npcs.len() {g.freeze_npc(i);}g
}
fn idle(g:&mut FireRedGame) {g.update(&InputState::new());}
#[test]
fn typed_delay20_and60_compile_to_legal_original_actions_and_all_u8_durations_preserve_their_sum() {
    use firered_data::movement_native::{compile_instructions,Action};
    for (frames,expected) in [(20,vec![0x1c,0x1a,0xfe]),(60,vec![0x1c,0x1c,0x1c,0x1b,0x1a,0xfe])] {
        let actions=compile_instructions(&[I::Delay(frames),I::StepEnd]).unwrap();
        assert_eq!(actions.iter().map(|a|a.id).collect::<Vec<_>>(),expected);
    }
    for frames in 1..=u8::MAX {
        let actions=compile_instructions(&[I::Delay(frames),I::StepEnd]).unwrap();
        let mut total=0u16;
        for action in &actions[..actions.len()-1] {
            let I::Delay(duration)=action.instruction else {panic!("unexpected non-delay action {action:?}");};
            assert!(matches!(duration,1|2|4|8|16));total+=u16::from(duration);
            assert_eq!(*action,Action::from_instruction(I::Delay(duration)).unwrap());
        }
        assert_eq!(total,u16::from(frames));assert_eq!(actions.last().unwrap().id,0xfe);
    }
    assert!(compile_instructions(&[I::Delay(0),I::StepEnd]).is_err(),"no original delay0 byte is invented");
    assert!(Action::from_instruction(I::Delay(20)).is_err(),"single raw action identity is not changed into a synthetic duration");
    assert_eq!(firered_data::movement_native::sequence("NavelRock_Summit","Movement_CameraPanDown").unwrap().unwrap()[..2]
        .iter().map(|a|a.id).collect::<Vec<_>>(),vec![0x1c,0x1c],"real original raw label bytes remain unchanged");
}
#[test]
fn actual_game_typed_delay_task_and_sprite_tail_match_367_original_c_callbacks() {
    let expected=include_str!("../../../../../../assets/recreation-navel-rock/oracle/typed-delay-original-001/attempt-002/plain-run1.stdout")
        .lines().map(|s|serde_json::from_str::<serde_json::Value>(s).unwrap())
        .filter(|r|r["phase"]=="AnimateSprites"&&r["requested"].is_number()).collect::<Vec<_>>();
    assert_eq!(expected.len(),367);let mut compared=0;
    for (name,frames) in [("delay1",1),("delay16",16),("delay20",20),("delay60",60),("delay255",255)] {
        let mut g=fixture();let object=g.object_slot_for(ObjectSlotOwner::Player).unwrap();
        assert!(g.queue_script_movement(MovementTask::new(None,vec![I::Delay(frames),I::StepEnd])));
        assert_eq!(g.native_field_tasks.pool.slots.iter().filter(|t|t.active&&t.function==Function::ScriptMovement).count(),1);
        let source=expected.iter().filter(|r|r["case"]==name).collect::<Vec<_>>();
        for row in source {
            idle(&mut g);let actual=g.native_movement_delay_probe(object);
            for key in ["held","done","action","counter","offset","finished"] {
                assert_eq!(actual[key],row[key],"{name} frame={} key={key} actual={actual}",row["frame"]);
            }
            assert_eq!(g.native_script.error,None);assert_eq!(g.actor.tile(),(8,9));compared+=1;
        }
        assert!(!g.object_movement_pending("PalletTown",255));
    }
    assert_eq!(compared,367);
}
#[test]
fn actual_game_implicit_camera_request_resolves_the_current_active_logical_identity_after_recreation() {
    let mut g=fixture();g.spawn_camera_object();let old=g.camera_on_map("PalletTown").unwrap();
    g.remove_camera_object();g.spawn_camera_object();let current=g.camera_on_map("PalletTown").unwrap();
    assert_ne!(old,current);let old_position=g.camera_events[old].position;let origin=g.camera_events[current].position;
    assert!(g.queue_script_movement(MovementTask::camera(vec![I::Walk{dir:Dir::Right,speed:Speed::Normal},I::StepEnd])));
    idle(&mut g);
    assert_eq!(g.camera_events[current].position,(origin.0+1.0,origin.1),"Task50 starts the resolved camera's real Sprite callback in the same field callback");
    assert_eq!(g.camera_events[old].position,old_position);
    for _ in 0..20 {idle(&mut g);}
    assert_eq!(g.camera_events[current].position,(origin.0+16.0,origin.1));
    assert_eq!(g.camera_events[old].position,old_position);assert!(!g.object_movement_pending("PalletTown",127));
    assert_eq!(g.native_script.error,None);
}
#[test]
fn inactive_explicit_camera_and_missing_implicit_camera_do_not_create_task50_or_retarget_the_request() {
    let mut absent=fixture();assert!(!absent.queue_script_movement(MovementTask::camera(vec![I::Delay(20),I::StepEnd])));
    assert!(!absent.native_field_tasks.pool.slots.iter().any(|t|t.active&&t.function==Function::ScriptMovement));
    let mut g=fixture();g.spawn_camera_object();let old=g.camera_on_map("PalletTown").unwrap();
    g.remove_camera_object();g.spawn_camera_object();let current=g.camera_on_map("PalletTown").unwrap();
    assert_ne!(old,current);let before=g.camera_events[current].position;
    let mut request=MovementTask::camera(vec![I::Walk{dir:Dir::Right,speed:Speed::Normal},I::StepEnd]);request.camera_event=Some(old);
    assert!(!g.queue_script_movement(request));
    assert!(!g.native_field_tasks.pool.slots.iter().any(|t|t.active&&t.function==Function::ScriptMovement));
    for _ in 0..3 {idle(&mut g);}assert_eq!(g.camera_events[current].position,before);
    assert_eq!(g.native_script.error,None);
}
