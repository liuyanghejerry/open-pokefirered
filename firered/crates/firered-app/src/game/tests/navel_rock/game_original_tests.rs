// New unregistered Game::tests child. Frozen002 courses remain literal inputs.
include!("game_original_tests/base002_courses.rs");

#[test]
fn sendout_game_actual_task_owner_handoff_and_legendary_flags_persist_across_callbacks() {
    for legendary in [false,true] {
        let mut g=fixture(4,false);
        if legendary {
            // Controlled pre-update encounter admission, then the real
            // start_wild_battle consumes this setup flag. This is a builder/
            // callback-owner course, not a substitute for the HoOh NPC route.
            g.pending_encounter=Some(("HO_OH".into(),70));g.legendary_battle=true;
        }
        // Before any native Battle owner exists, the actual field RunTasks
        // site must still execute its live Wing callback; don't skip every
        // battle-pending frame to hide a shared-pool routing error.
        g.vars.set("VAR_0x8004",u16::MAX);g.vars.set("VAR_0x8005",1);
        g.native_field_tasks.loop_wing_flap_sound();
        assert!(observe(&g).is_none());update(&mut g,&[]);
        let wing=g.native_field_tasks.pool.slots.iter().find(|t|t.active&&t.function==Function::WingFlapSound).expect("field callback must still own pre-handoff Wing");
        assert_eq!(wing.data[0],1);assert_eq!(wing.data[1],0);
        assert!(g.sfx.fired_on(g.sfx.frame()).iter().any(|s|s.id==150));
        arrive_at_native_handoff(&mut g);
        assert!(!g.legendary_battle,"real builder consumed the setup flag");
        let flags=(if legendary{0x42000}else{0})|4; // real non-link initialization sets IS_MASTER
        assert_eq!(observe(&g).unwrap()["flags"],flags);
        // All field task records were really retired at InitBattle, before
        // the wild slide. The same pool remains owned by BattleMainCB2.
        assert_eq!(g.native_field_tasks.active_count(),0);
        let mut first_task=None;
        for _ in 0..1000 {
            update(&mut g,&[]);let v=observe(&g).unwrap();assert_eq!(v["flags"],flags);
            if let Some((id,t))=g.native_field_tasks.pool.slots.iter().enumerate().find(|(_,t)|t.active&&t.function==Function::Battle(TaskFunction::StartPlayerSendout)) {
                assert_eq!(t.data[1],1);first_task=Some((id,v["task_passes"].as_u64().unwrap()));break;
            }
        }
        let(id,passes)=first_task.expect("actual CB1 command must create the native player task");
        let frame=g.sfx.frame();update(&mut g,&[]);
        // This is the NEXT real update. A leaked early field walk either
        // panics on Battle(_) or advances this task twice; neither is allowed.
        let t=&g.native_field_tasks.pool.slots[id];assert!(t.active);
        assert_eq!(t.function,Function::Battle(TaskFunction::StartPlayerSendout));assert_eq!(t.data[1],2);
        assert_eq!(g.sfx.frame(),frame+1);
        let v=observe(&g).unwrap();assert_eq!(v["flags"],flags);assert_eq!(v["task_passes"].as_u64(),Some(passes+1));
        let mut done=None;
        for _ in 0..3000 {
            update(&mut g,&[]);let v=observe(&g).unwrap();assert_eq!(v["flags"],flags);
            if v["stage"]=="Done"{done=Some(v);break;}
        }
        let done=done.expect("native controller did not complete");
        assert_eq!(done["exec"],0);assert_eq!(done["completed"],3);
        let mut previous=done["task_passes"].as_u64().unwrap();
        // StageDone does not release the shared task scheduler to field while
        // the native Battle callback still owns resource tails. Even an empty
        // pool executes its real BattleMainCB2 RunTasks site once per callback.
        for _ in 0..2 {
            update(&mut g,&[]);let v=observe(&g).unwrap();assert_eq!(v["stage"],"Done");assert_eq!(v["flags"],flags);
            assert_eq!(v["task_passes"].as_u64(),Some(previous+1));previous+=1;
            assert!(!g.native_field_tasks.pool.slots.iter().any(|t|t.active&&t.function==Function::WingFlapSound));
        }
    }
}
