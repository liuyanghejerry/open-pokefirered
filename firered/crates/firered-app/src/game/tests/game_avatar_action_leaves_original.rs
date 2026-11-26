//! Actual four RunSlow native Step0 entries plus water-current pixel leaves.
//! The old provided-direction-only trace remains immutable historical evidence.
//! Only initial fixtures set state. Thereafter each row is one real Game.update.
use super::*;

fn fixture()->FireRedGame {
    init_keys();let mut g=FireRedGame::new("Route1").unwrap();
    g.story_flags.extend(["oak_intro_seen".into(),"pika_intro_seen".into(),"starter_chosen".into()]);
    g.script_run=None;g.cutscene=None;g.dialogue=None;g.menu=None;g.movements.clear();
    g.native_field_tasks.reset();g.native_init_field_message_box();
    for n in 0..g.npcs.len() {g.freeze_npc(n);}
    g.teleport(4,4);g.script_lock=true;g.script_lock_all=false;g
}
#[test]
fn actual_game_raw_slow_run_entries_and_current_pixel_leaves_match_all76_rows() {
    let rows=include_str!("../../../../../../assets/recreation-navel-rock/drafts/raw-slow-run-entry-next-001/combined-native-entries-and-current.jsonl").lines()
        .map(|s|serde_json::from_str::<serde_json::Value>(s).unwrap()).collect::<Vec<_>>();
    assert_eq!(rows.len(),76);let mut compared=0;
    for kind in ["run_slow","water_current"] {for direction in 1u8..=4 {
        let mut g=fixture();let slot=g.object_slot_for(ObjectSlotOwner::Player).unwrap();
        let raw=if kind=="run_slow" {0x40+direction}else {0x30+direction};
        // Controlled original PlayerSetAnimId registration before first callback.
        // No scripted Task50 pointer, duplicate task or synthetic input clock.
        assert!(!g.native_set_held_action(slot,firered_data::movement_native::Action::from_id(raw).unwrap()));
        let course=rows.iter().filter(|r|r["kind"]==kind&&r["direction"]==u64::from(direction)).collect::<Vec<_>>();
        assert_eq!(course.len(),if kind=="run_slow" {12}else {7});
        for (frame,row) in course.iter().enumerate() {
            if frame!=0 {g.update(&InputState::new());}
            let actual=g.native_player_action_snapshot().expect("canonical raw player owner");
            assert_eq!((g.actor.px(),g.actor.py()),(row["x"].as_f64().unwrap() as f32,row["y"].as_f64().unwrap() as f32),"{kind} direction{direction} frame{frame}: {row}");
            assert_eq!(actual.action,raw,"do not reconstruct raw run_slow/current from a generic instruction");
            assert!(actual.held_active);assert!(!actual.single_active);
            assert_eq!(actual.held_finished,row["done"]==1,"{kind} direction{direction} frame{frame}");
            assert_eq!(g.native_script.error,None);compared+=1;
        }
        // Finished still belongs to the real held owner until player_step or
        // another original caller clears it. The fixture's field lock is kept;
        // this leaf course does not claim the separate CB1 migration is done.
        assert_eq!(g.held_state(ObjectSlotOwner::Player),Some(HeldMovement::Finished));
        let before=(g.actor.px(),g.actor.py());g.update(&InputState::new());
        assert_eq!((g.actor.px(),g.actor.py()),before);
        assert!(g.native_player_action_snapshot().unwrap().held_finished);
    }}assert_eq!(compared,76);
}
#[test]
fn native_player_raw_getter_rejects_unowned_held_or_parallel_legacy_single_components() {
    let mut missing=fixture();let slot=missing.object_slot_for(ObjectSlotOwner::Player).unwrap();
    missing.object_held[slot]=Some(HeldMovement::Running); // immutable malformed initial owner
    assert!(missing.native_player_action_snapshot().unwrap_err().contains("no raw HeldAction"));
    let mut legacy=fixture();legacy.script_lock=false;
    legacy.actor.update(Some(Direction::Right),&ScriptedMove); // actual old single component fixture
    assert!(legacy.actor.is_moving());
    assert!(legacy.native_player_action_snapshot().unwrap_err().contains("single-motion component"));
}
