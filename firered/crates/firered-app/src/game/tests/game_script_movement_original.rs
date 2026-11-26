//! Initial immutable command/program inputs are controlled, matching the two
//! original C command-table leaves. All post-start progress is actual Game.update.
//! This is the Game ScriptContext→canonical Task50→actual object sprite path,
//! not a second Rust movement model or a replayed expected poststate.
use super::*;
use super::native_script_game::{Context,Mode,Predicate,Status};
use firered_data::movement_native::Action;

fn stmts(rows:&[(&'static str,&[&'static str])])->Vec<firered_data::object_scripts::Stmt> {
    rows.iter().map(|(cmd,args)|firered_data::object_scripts::Stmt{cmd,args:args.to_vec()}).collect()
}
fn program(rows:Vec<firered_data::object_scripts::Stmt>)->&'static firered_data::object_scripts::Script {
    Box::leak(Box::new(firered_data::object_scripts::Script{runnable:true,
        stmts:std::collections::HashMap::from([("NativeVerticalEntry",rows)])}))
}
fn fixture(action:&str)->(FireRedGame,f64) {
    let mut g=FireRedGame::new("Route1").unwrap();
    for flag in ["oak_intro_seen","pika_intro_seen","starter_chosen"] {g.story_flags.push(flag.into());}
    // Controlled lookup leaf: native object1 is the active NPC with localId1.
    // Field sprite allocation/order, raw motion, held flags, task pool and PC
    // progression are the actual Game owners, not simulated leaves.
    let Some(ObjectSlotOwner::Npc(npc))=g.object_slots[1] else {panic!("fixture requires actual object1 NPC");};
    g.npcs[npc].local_id_num=1;
    g.npcs[npc].walking_to=None;g.npcs[npc].walk_in_place=false;g.npcs[npc].cooldown=0;
    g.movements.clear();g.script_run=None;g.dialogue=None;g.cutscene=None;
    for i in 0..g.npcs.len() {g.freeze_npc(i);}
    g.native_field_tasks.reset();g.vars.set("VAR_TEMP_4",0);
    g.native_movement_programs.named.insert((g.map.name().into(),"NativeOneStep".into()),
        vec![Action::parse(action).unwrap(),Action::parse("step_end").unwrap()]);
    g.native_script.fixture=Some(("NativeVerticalRoot",program(stmts(&[
        ("applymovement",&["1","NativeOneStep"]),("waitmovement",&["1"]),
        ("__oracle_emit_message",&[]),
    ]))));
    // Real Game SetupScript uses this immutable PC and does not decode in the
    // initializer. The first real main callback runs its actual command loop.
    assert!(g.start_native_script_at("NativeVerticalRoot","NativeVerticalEntry",None));
    g.native_script.trace_object=Some(1);
    let origin=f64::from(g.npcs[npc].px);
    (g,origin)
}

#[test]
fn actual_game_native_vm_task50_matches_228_original_callback_state_boundaries() {
    let expected:Vec<serde_json::Value>=include_str!("../../../../../../assets/recreation-navel-rock/oracle/movement-task-order-original-001/attempt-002/plain-run-1.stdout")
        .lines().map(|s|serde_json::from_str(s).unwrap()).collect();
    let mut compared=0;
    for (case,action,is_native_pixels) in [
        ("script_fast8_completion_leaf","walk_fast_right",false),
        ("script_slower31_original_steps","walk_slower_right",true),
    ] {
        let (mut g,origin)=fixture(action);
        for _ in 0..38 {g.update(&InputState::new());}
        assert_eq!(g.native_script.error,None,"{case}");
        let rows:Vec<_>=expected.iter().filter(|r|r["case"]==case && r["event"]=="state"
            && matches!(r["phase"].as_str(),Some("ScriptContext"|"RunTasks"|"AnimateSprites"))).collect();
        assert_eq!(rows.len(),114);
        assert_eq!(g.native_script.observations.len(),rows.len(),"one snapshot per actual phase, no extra call");
        for (actual,expected) in g.native_script.observations.iter().zip(rows) {
            for key in ["phase","locked","scriptMode","scriptFinished","playerHeld","playerDone",
                "boulderHeld","boulderDone","printed"] {
                assert_eq!(actual[key],expected[key],"{case} frame={} phase={} key={key}; actual={actual}",expected["frame"],expected["phase"]);
            }
            if is_native_pixels {
                assert_eq!(actual["object_px"].as_f64().unwrap()-origin,
                    expected["slowerPixels"].as_f64().unwrap(),"original slow31 pixel frame={} phase={}",expected["frame"],expected["phase"]);
            }
            compared+=1;
        }
        let first= g.native_script.observations.iter().position(|r|r["printed"]==1).unwrap()/3+1;
        assert_eq!(first,if is_native_pixels {34}else{11});
        assert!(g.native_field_tasks.pool.slots.iter().any(|t|t.active&&t.function==crate::field_tasks::Function::ScriptMovement),
            "finished Task50 remains allocated until release/reset");
        assert!(g.script_run.is_none());
    }
    assert_eq!(compared,228);
}

#[test]
fn actual_game_task50_full_pool_preserves_alias0_defined_prefix_and_reports_native_ub_boundary() {
    use crate::field_tasks::Function;
    let (mut g,_)=fixture("walk_fast_right");
    g.script_run=None;g.native_field_tasks.reset();
    for _ in 0..16 {g.native_field_tasks.pool.create(Function::Dummy,20);}
    g.native_field_tasks.pool.slots[0].data[0]=123;
    let before=g.native_field_tasks.pool.slots[0];
    let error=g.native_start_movement_slot(Some(1),vec![Action::parse("step_end").unwrap()]).unwrap_err();
    let after=g.native_field_tasks.pool.slots[0];
    assert_eq!((after.function,after.active,after.prev,after.next,after.priority,after.data[0]),
        (before.function,before.active,before.prev,before.next,before.priority,before.data[0]));
    assert_eq!(after.data[1..],[-1;15]);
    assert!(error.contains("task255") && error.contains("alias0"));
    assert_eq!(g.native_movement_programs.pointers,[None;16]);
    // Native C's full StartObjectMovement then indexes255; only this legal
    // prefix is compared to source. This test does not claim defined C UB.
}

#[test]
fn actual_game_reset_tasks_retires_driver_but_keeps_issued_held_action_and_ewram_pointer() {
    use crate::field_tasks::Function;
    let (mut g,_)=fixture("walk_fast_right");
    g.update(&InputState::new());
    let pointer=g.native_movement_programs.pointers;
    assert_eq!(g.object_held[1],Some(HeldMovement::Running));
    assert!(pointer[0].is_some());
    g.native_field_tasks.reset(); // actual original service, no fake task model
    assert!(!g.native_field_tasks.pool.slots.iter().any(|t|t.active&&t.function==Function::ScriptMovement));
    assert_eq!(g.native_movement_programs.pointers,pointer);
    assert_eq!(g.object_held[1],Some(HeldMovement::Running));
    assert!(g.native_held_actions[1].is_some());
    assert!(g.native_object_movement_finished(Some(1)).unwrap_err().contains("task255"),
        "do not invent native completion after its task was reset");
}

#[test]
fn actual_immediate_native_delay_zero_wraps_in_one_host_call_and_preserves_primary_pc() {
    let mut g=FireRedGame::new("Route1").unwrap();
    let main=ScriptRun{ram: Default::default(), engine:ScriptEngine::Native,label:"PrimaryWaitOwner".into(),owner:None,frames:vec![("UntouchedPC".into(),7)],
        last_trainer:None,text_pointer:None,wait:ScriptWait::None,delay:0};
    g.script_run=Some(main);
    g.native_script.primary=Context{mode:Mode::Native,native:Some(Predicate::Pause)};
    g.native_script.status=Status::Running;g.native_script.pause=42;g.script_lock=true;
    g.native_script.fixture=Some(("NativeImmediateRoot",program(stmts(&[
        ("delay",&["0"]),("setvar",&["VAR_TEMP_4","7"]),("end",&[]),
    ]))));
    // The immutable fixture's entry label matches the real root lookup.
    let original=g.native_script.fixture.unwrap().1;
    let immediate=Box::leak(Box::new(firered_data::object_scripts::Script{runnable:true,
        stmts:std::collections::HashMap::from([("NativeImmediateRoot",original.stmts["NativeVerticalEntry"].clone())])}));
    g.native_script.fixture=Some(("NativeImmediateRoot",immediate));
    let clock=g.sfx.frame();
    assert!(g.run_native_script_now("NativeImmediateRoot"));
    assert_eq!(g.sfx.frame(),clock,"no invented update/audio/VBlank while RunScriptImmediately loops");
    assert_eq!(g.vars.get("VAR_TEMP_4"),7);
    assert_eq!(g.native_script.pause,0,"the pause counter is shared, not a per-context deadline snapshot");
    assert_eq!(g.native_script.primary.mode,Mode::Native);
    assert_eq!(g.native_script.primary.native,Some(Predicate::Pause));
    assert_eq!(g.native_script.status,Status::Running);
    assert_eq!(g.script_run.as_ref().unwrap().frames,vec![("UntouchedPC".into(),7)]);
    assert!(g.script_lock);
    assert_eq!(g.native_script.error,None);
}
