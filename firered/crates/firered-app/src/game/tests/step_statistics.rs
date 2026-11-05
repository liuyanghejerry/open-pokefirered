#[test]
fn original_step_stat_physical_walk_idle_and_continue_roundtrip() {
    let mut g = game_on("PalletTown",8,9);
    let port_steps = g.total_steps;
    step(&mut g,GbButton::Right,STEP);
    assert_eq!(g.actor.tile(),(9,9));
    assert_eq!(g.total_steps,port_steps+1);
    assert_eq!(g.game_stats.get("GAME_STAT_STEPS"),1);
    idle_frames(&mut g,60);
    assert_eq!(g.game_stats.get("GAME_STAT_STEPS"),1);
    let save = g.to_save();
    let mut restored = game_on("PalletTown",8,9);
    restored.load_save(&save);
    idle_frames(&mut restored,60);
    assert_eq!(restored.game_stats.get("GAME_STAT_STEPS"),1,"Continue is not a step");
    step(&mut restored,GbButton::Right,STEP);
    assert_eq!(restored.actor.tile(),(10,9));
    assert_eq!(restored.game_stats.get("GAME_STAT_STEPS"),2);
}

#[test]
fn original_step_stat_turns_collision_and_idle_are_not_steps() {
    let mut g = game_on("PalletTown",8,9);
    let tile = g.actor.tile();
    field029_tap(&mut g,GbButton::Up);
    idle_frames(&mut g,40);
    assert_eq!(g.actor.tile(),tile,"a released turn must not walk");
    assert_eq!(g.game_stats.get("GAME_STAT_STEPS"),0);
    g.teleport(0,0);
    step(&mut g,GbButton::Left,STEP*2);
    assert_eq!(g.actor.tile(),(0,0),"Pallet's west border has no connection");
    assert_eq!(g.game_stats.get("GAME_STAT_STEPS"),0);
}

#[test]
fn original_step_stat_running_counts_tiles_and_uses_original_stat_cap() {
    let mut g = game_on("PalletTown",8,9);
    g.game_stats.set("GAME_STAT_STEPS",999_999);
    step(&mut g,GbButton::Right,STEP);
    assert_eq!(g.actor.tile(),(9,9));
    assert_eq!(g.game_stats.get("GAME_STAT_STEPS"),1_000_000);
    idle_frames(&mut g,1);
    g.set_flag("FLAG_SYS_B_DASH");
    g.game_stats.set("GAME_STAT_STEPS",0xFFFFFE);
    let mut input = InputState::new();
    input.press(GbButton::B);
    input.press(GbButton::Right);
    for _ in 0..40 {
        g.update(&input);
        input.begin_frame();
        if !g.actor.is_moving() && g.actor.tile()==(10,9) {break;}
    }
    assert_eq!(g.actor.tile(),(10,9));
    assert!(!g.actor.is_moving());
    assert_eq!(g.game_stats.get("GAME_STAT_STEPS"),0xFFFFFF);
    idle_frames(&mut g,1);
    step(&mut g,GbButton::Left,STEP);
    assert_eq!(g.actor.tile(),(9,9));
    assert_eq!(g.game_stats.get("GAME_STAT_STEPS"),0xFFFFFF);
}

#[test]
fn original_step_stat_scripted_player_movement_does_not_count() {
    let mut g = game_on("PalletTown",8,9);
    g.script_lock = true;
    use firered_data::movement::{Dir,Instruction,Speed};
    g.movements.push(MovementTask::new(None,vec![
        Instruction::Walk{dir:Dir::Right,speed:Speed::Normal},Instruction::StepEnd]));
    idle_frames(&mut g,80);
    assert_eq!(g.actor.tile(),(9,9));
    assert_eq!(g.game_stats.get("GAME_STAT_STEPS"),0);
    assert_eq!(g.total_steps,0);
}

#[test]
fn original_step_stat_trainer_priority_owns_the_completed_step() {
    let mut g = game_on("PewterCity_Gym",6,9);
    let mut input = InputState::new();
    input.press(GbButton::Up);
    for _ in 0..40 {g.update(&input);input.begin_frame();}
    idle_frames(&mut g,40);
    assert_eq!(g.actor.tile(),(6,8));
    assert!(g.field_controls_locked(),"Liam's real sight/intro owns the field");
    assert_eq!(g.game_stats.get("GAME_STAT_STEPS"),0,
        "ProcessPlayerFieldInput returns from trainer priority before tookStep counters");
}

// Physical crossings use the production actor, connection map loader and CB1.
// Positions are original, passable map borders; no direct on_arrive calls.
#[test]
fn connection_arrival_counts_all_four_directions_once_and_preserves_continue() {
    for (map, from, button, dest, to) in [
        ("PewterCity", (47,21), GbButton::Right, "Route3", (0,11)),
        ("Route3", (0,11), GbButton::Left, "PewterCity", (47,21)),
        ("Route2", (9,0), GbButton::Up, "PewterCity", (21,39)),
        ("PewterCity", (21,39), GbButton::Down, "Route2", (9,0)),
    ] {
        let mut g = game_on(map,from.0,from.1);
        g.vars.set("VAR_MASSAGE_COOLDOWN_STEP_COUNTER",100);
        g.repel_steps = 10;
        let mut input = InputState::new();
        input.press(button);
        for _ in 0..48 {
            g.update(&input);input.begin_frame();
            if g.map.name()==dest {break;}
        }
        assert_eq!((g.map.name(),g.actor.tile()),(dest,to),"{map}");
        assert!(g.pending_connection_arrival.is_some(),"{map}");
        assert_eq!(g.game_stats.get("GAME_STAT_STEPS"),0,
            "destination trainer/OnFrame must get first refusal");
        idle_frames(&mut g,1);
        assert!(g.pending_connection_arrival.is_none());
        assert_eq!(g.game_stats.get("GAME_STAT_STEPS"),1,"{map}");
        assert_eq!(g.total_steps,1,"{map}");
        assert_eq!(g.vars.get("VAR_MASSAGE_COOLDOWN_STEP_COUNTER"),101,"{map}");
        assert_eq!(g.repel_steps,9,"{map}");
        idle_frames(&mut g,40);
        let save=g.to_save();
        g.load_save(&save);
        idle_frames(&mut g,40);
        assert_eq!(g.game_stats.get("GAME_STAT_STEPS"),1,"Continue {map}");
        assert_eq!(g.repel_steps,9,"Continue {map}");
    }
}

#[test]
fn connection_arrival_trainer_priority_discards_step_without_delayed_replay() {
    let mut g=game_on("PewterCity_Gym",6,8);
    g.pending_connection_arrival=Some((g.map_entry_epoch,6,8));
    idle_frames(&mut g,1);
    assert!(g.field_controls_locked(),"Liam's original sight owns CB1");
    assert!(g.pending_connection_arrival.is_none());
    assert_eq!(g.game_stats.get("GAME_STAT_STEPS"),0);
    idle_frames(&mut g,40);
    assert_eq!(g.game_stats.get("GAME_STAT_STEPS"),0);
}

#[test]
fn connection_arrival_on_frame_priority_precedes_step_counters() {
    use firered_data::trainer_tower as tt;
    let mut g=game_on("Route1",12,6);
    let mut tw=tt::TowerChallenge::start(tt::CHALLENGE_SINGLE);
    tw.has_lost=true;g.tower=Some(tw);
    g.vars.set("VAR_MAP_SCENE_TRAINER_TOWER",1);
    g.enter_map("TrainerTower_Lobby",9,7);
    g.pending_connection_arrival=Some((g.map_entry_epoch,9,7));
    idle_frames(&mut g,3);
    assert_eq!(g.script_run.as_ref().unwrap().label,"TrainerTower_Lobby_OnFrame");
    assert!(g.pending_connection_arrival.is_none());
    assert_eq!(g.game_stats.get("GAME_STAT_STEPS"),0);
}

#[test]
fn connection_arrival_locked_stale_warp_and_load_cannot_replay_step() {
    for cause in ["lock","epoch","position","warp","load"] {
        let mut g=game_on("PalletTown",8,9);
        let save=g.to_save();
        g.pending_connection_arrival=Some((g.map_entry_epoch,8,9));
        match cause {
            "lock"=>g.script_lock=true,
            "epoch"=>g.map_entry_epoch=g.map_entry_epoch.wrapping_add(1),
            "position"=>g.teleport(9,9),
            "warp"=>g.enter_map("Route3",0,11),
            "load"=>g.load_save(&save),
            _=>unreachable!(),
        }
        idle_frames(&mut g,1);
        assert!(g.pending_connection_arrival.is_none(),"{cause}");
        g.script_lock=false;
        idle_frames(&mut g,20);
        assert_eq!(g.game_stats.get("GAME_STAT_STEPS"),0,"{cause}");
    }
}

#[test]
fn connection_arrival_repel_event_owns_same_frame_a() {
    let mut g=game_on("Route3",0,11);
    g.repel_steps=1;
    g.pending_connection_arrival=Some((g.map_entry_epoch,0,11));
    let mut input=InputState::new();input.press(GbButton::A);
    g.update(&input);
    assert_eq!(g.game_stats.get("GAME_STAT_STEPS"),1);
    assert_eq!(g.repel_steps,0);
    assert!(g.script_run.is_some(),"Repel expiry starts before A interaction");
    assert!(g.pending_connection_arrival.is_none());
}
