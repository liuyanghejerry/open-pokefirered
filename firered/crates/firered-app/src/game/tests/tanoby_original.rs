const TANOBY_ORIGINAL_MAP: &str = "SevenIsland_SevaultCanyon_TanobyKey";
const TANOBY_ORIGINAL_FLAG: &str = "FLAG_SYS_UNLOCKED_TANOBY_RUINS";
fn tanoby_original_fixture()->FireRedGame {
    let mut g=game_on(TANOBY_ORIGINAL_MAP,7,13);g.text_speed=2;
    g.party=vec![Mon::new(&g.pokedex,"CHARIZARD",50,&["STRENGTH"])];
    g.set_flag("FLAG_BADGE04_GET");g
}
fn tanoby_original_delta(button:GbButton)->(i32,i32) {
    match button {GbButton::Up=>(0,-1),GbButton::Down=>(0,1),GbButton::Left=>(-1,0),GbButton::Right=>(1,0),_=>panic!("direction")}
}
fn tanoby_original_walk(g:&mut FireRedGame,goal:(i32,i32)) {
    use std::collections::{HashMap,VecDeque};
    let start=g.actor.tile();if start==goal{return;}
    let mut parents=HashMap::new();let mut queue=VecDeque::from([start]);parents.insert(start,(start,GbButton::Up));
    while let Some(pos)=queue.pop_front() {
        if pos==goal{break;}
        for button in [GbButton::Up,GbButton::Down,GbButton::Left,GbButton::Right] {
            let (dx,dy)=tanoby_original_delta(button);let next=(pos.0+dx,pos.1+dy);
            if parents.contains_key(&next)||g.map.is_blocked(next.0,next.1)
                ||g.npcs.iter().any(|n|!n.hidden&&n.tile()==next){continue;}
            parents.insert(next,(pos,button));queue.push_back(next);
        }
    }
    assert!(parents.contains_key(&goal),"no walk from {start:?} to {goal:?}");
    let mut at=goal;let mut path=Vec::new();while at!=start{let (prev,button)=parents[&at];path.push(button);at=prev;}
    for button in path.into_iter().rev() {
        let from=g.actor.tile();let (dx,dy)=tanoby_original_delta(button);let next=(from.0+dx,from.1+dy);
        let mut input=InputState::new();input.press(button);
        for _ in 0..80 {g.update(&input);if g.actor.tile()==next{break;}}
        g.update(&InputState::new());
        for _ in 0..80 {if !g.actor.is_moving(){break;}idle_frames(g,1);}
        assert_eq!(g.map.name(),TANOBY_ORIGINAL_MAP);assert_eq!(g.actor.tile(),next);
        assert!(g.boulder_push.is_none(),"walking cannot push a rock on the planned empty route");
    }
}
fn tanoby_original_strength(g:&mut FireRedGame) {
    tanoby_original_walk(g,(7,10));g.actor.set_facing(Direction::Left);
    field082_tap(g,GbButton::A);assert!(g.script_run.is_some(),"ordinary Strength object script owns A");
    field082_wait_choice(g,"original Strength confirmation");
    assert_eq!(g.native_field_message.debug()["source"],"Text_UseStrength");
    assert_eq!(g.vars.get("VAR_TEMP_8"),0);assert!(!g.has_flag(TANOBY_ORIGINAL_FLAG));
    let expected=g.party.iter().find(|m|m.moves.iter().any(|(name,_)|name=="STRENGTH")).unwrap().display_name().to_string();
    let text=field082_answer(g,true,"use Strength in Tanoby Key");
    assert!(text.contains(&format!("{expected} used STRENGTH!")),"the effect must buffer its selected mon's nickname: {text}");
    field082_finish(g,"Strength use explanation");
    assert!(g.has_flag("FLAG_SYS_USE_STRENGTH"));
}
fn tanoby_original_push(g:&mut FireRedGame,button:GbButton,from:(i32,i32),to:(i32,i32)) {
    let standing=g.actor.tile();let initial=g.npcs.iter().find(|n|n.sprite_name=="pushable_boulder"&&n.tile()==from).unwrap().home;
    let mut input=InputState::new();input.press(button);
    for _ in 0..80 {g.update(&input);if g.boulder_push.is_some(){break;}}
    assert!(g.boulder_push.is_some(),"real directional Strength push {from:?}->{to:?}");
    g.update(&InputState::new());wait_for_the_push(g);
    assert_eq!(g.actor.tile(),standing,"the player walks in place during Strength");
    let rock=g.npcs.iter().find(|n|n.sprite_name=="pushable_boulder"&&n.tile()==to).unwrap();
    assert_eq!(rock.home,initial,"Strength must not rewrite native initialCoords");
}
fn tanoby_original_solve(g:&mut FireRedGame) {
    tanoby_original_strength(g);let mut count=0;
    for (stand,button,from,to) in TANOBY_ORIGINAL_PLAN {
        tanoby_original_walk(g,stand);tanoby_original_push(g,button,from,to);
        if g.map.behavior_at(to.0,to.1)==MB_STRENGTH_BUTTON {
            // DoBoulderFinish schedules the original coordinate script in
            // RunTasks; the next callback, not this one, executes lockall/addvar.
            let expected=g.events.coord_events.iter().find(|e|(e.x,e.y)==to).unwrap().script.as_ref().unwrap();
            assert_eq!(g.script_run.as_ref().map(|r|r.label.as_str()),Some(expected.as_str()));
            assert_eq!(g.vars.get("VAR_TEMP_8"),count);
            count+=1;
            if count==7 {
                field029_drive_until(g,"original final Tanoby rumble",|g|g.native_field_message.debug()["source"]=="SevenIsland_SevaultCanyon_TanobyKey_Text_MysteriousRumbleFarAway");
                idle_frames(g,600);assert!(!g.has_flag(TANOBY_ORIGINAL_FLAG),"rumble needs actual acknowledgement");
            }
            field082_finish(g,"original Tanoby switch shake/delay/message");
            assert_eq!(g.vars.get("VAR_TEMP_8"),count);
            assert_eq!(g.has_flag(TANOBY_ORIGINAL_FLAG),count==7);
        }else{assert_eq!(g.vars.get("VAR_TEMP_8"),count);}
    }
    assert_eq!(count,7);assert!(!g.story_flags.iter().any(|f|f.starts_with("tanoby_switch_")||f=="tanoby_unlocked"));
}
#[test]
fn tanoby_original_a_uses_strength_instead_of_counting_stones() {
    let mut g=tanoby_original_fixture();tanoby_original_strength(&mut g);
    assert_eq!(g.vars.get("VAR_TEMP_8"),0);
    assert!(g.story_flags.iter().all(|f|!f.starts_with("tanoby_switch_")));
}
#[test]
fn tanoby_original_thirty_real_pushes_fill_seven_floor_buttons_and_wait_before_unlocking() {
    let mut g=tanoby_original_fixture();tanoby_original_solve(&mut g);
    let save=g.to_save();let mut loaded=FireRedGame::new(TANOBY_ORIGINAL_MAP).unwrap();loaded.load_save(&save);
    assert_continue_preserves_field_objects(&loaded,&save);assert!(loaded.has_flag(TANOBY_ORIGINAL_FLAG));
    loaded.enter_map(TANOBY_ORIGINAL_MAP,7,12);
    for (id,tile) in [(1,(7,2)),(2,(4,4)),(3,(10,4)),(4,(5,6)),(5,(9,6)),(6,(5,8)),(7,(9,8))] {
        assert_eq!(loaded.npcs.iter().find(|n|n.local_id_num==id).unwrap().tile(),tile);
    }
}
#[test]
fn tanoby_original_partial_save_keeps_switch_counter_but_a_new_visit_resets_the_puzzle() {
    let mut g=tanoby_original_fixture();tanoby_original_strength(&mut g);
    for (stand,button,from,to) in TANOBY_ORIGINAL_PLAN.into_iter().take(3) {
        tanoby_original_walk(&mut g,stand);tanoby_original_push(&mut g,button,from,to);field082_finish(&mut g,"first real floor button");
    }
    assert_eq!(g.vars.get("VAR_TEMP_6"),100);assert_eq!(g.vars.get("VAR_TEMP_8"),1);
    let save=g.to_save();let mut loaded=FireRedGame::new(TANOBY_ORIGINAL_MAP).unwrap();loaded.load_save(&save);
    assert_continue_preserves_field_objects(&loaded,&save);assert_eq!(loaded.vars.get("VAR_TEMP_8"),1);
    loaded.enter_map("SevenIsland_SevaultCanyon",7,18);loaded.enter_map(TANOBY_ORIGINAL_MAP,7,12);
    for i in 1..=8 {assert_eq!(loaded.vars.get(&format!("VAR_TEMP_{i}")),0);}
    assert!(!loaded.has_flag(TANOBY_ORIGINAL_FLAG));assert!(loaded.boulder_moves.iter().all(|b|b.map!=TANOBY_ORIGINAL_MAP));
}
#[test]
fn tanoby_original_legacy_completion_migrates_but_old_touch_counts_do_not_solve_the_puzzle() {
    for completed in [false,true] {
        let g=tanoby_original_fixture();let mut save=g.to_save();
        for i in 0..7{save.story_flags.push(format!("tanoby_switch_{i}"));}
        if completed{save.story_flags.push("tanoby_unlocked".into());}
        let before=serde_json::to_value(&save).unwrap();let mut loaded=FireRedGame::new(TANOBY_ORIGINAL_MAP).unwrap();loaded.load_save(&save);
        assert_eq!(loaded.flags.get(TANOBY_ORIGINAL_FLAG),Some(completed));
        assert_eq!(loaded.vars.get("VAR_TEMP_8"),0);assert_eq!(serde_json::to_value(&save).unwrap(),before);
        assert!(!loaded.story_flags.iter().any(|f|f.starts_with("tanoby_switch_")||f=="tanoby_unlocked"));
    }
}
#[test]
fn tanoby_original_numeric_unlock_flag_allows_ordinary_unown_encounters() {
    let mut g=game_on("SevenIsland_TanobyRuins_MoneanChamber",10,3);
    g.flags.set(TANOBY_ORIGINAL_FLAG);assert!(!g.story_flags.iter().any(|f|f=="tanoby_unlocked"));
    for i in 0..400 {
        step(&mut g,if i%2==0{GbButton::Right}else{GbButton::Left},STEP);pump_encounter(&mut g);
        if let Some(b)=&g.battle {assert_eq!(b.enemy.species,"UNOWN");return;}
    }
    panic!("the original numeric unlock flag never admitted a chamber encounter");
}

const TANOBY_ORIGINAL_PLAN: [((i32,i32),GbButton,(i32,i32),(i32,i32));30] = [
    ((7,10),GbButton::Left,(6,10),(5,10)),
    ((5,11),GbButton::Up,(5,10),(5,9)),
    ((5,10),GbButton::Up,(5,9),(5,8)),
    ((6,10),GbButton::Up,(6,9),(6,8)),
    ((6,9),GbButton::Up,(6,8),(6,7)),
    ((7,7),GbButton::Up,(7,6),(7,5)),
    ((7,6),GbButton::Up,(7,5),(7,4)),
    ((7,5),GbButton::Up,(7,4),(7,3)),
    ((7,4),GbButton::Up,(7,3),(7,2)),
    ((9,6),GbButton::Left,(8,6),(7,6)),
    ((7,7),GbButton::Up,(7,6),(7,5)),
    ((7,6),GbButton::Up,(7,5),(7,4)),
    ((5,6),GbButton::Right,(6,6),(7,6)),
    ((6,8),GbButton::Up,(6,7),(6,6)),
    ((8,4),GbButton::Left,(7,4),(6,4)),
    ((7,4),GbButton::Left,(6,4),(5,4)),
    ((6,4),GbButton::Left,(5,4),(4,4)),
    ((7,7),GbButton::Up,(7,6),(7,5)),
    ((7,6),GbButton::Left,(6,6),(5,6)),
    ((7,6),GbButton::Up,(7,5),(7,4)),
    ((6,4),GbButton::Right,(7,4),(8,4)),
    ((7,4),GbButton::Right,(8,4),(9,4)),
    ((7,10),GbButton::Right,(8,10),(9,10)),
    ((8,10),GbButton::Up,(8,9),(8,8)),
    ((8,9),GbButton::Up,(8,8),(8,7)),
    ((8,8),GbButton::Up,(8,7),(8,6)),
    ((7,6),GbButton::Right,(8,6),(9,6)),
    ((8,4),GbButton::Right,(9,4),(10,4)),
    ((9,11),GbButton::Up,(9,10),(9,9)),
    ((9,10),GbButton::Up,(9,9),(9,8)),
];

#[test]
fn tanoby_original_strength_names_the_selected_nonlead_nicknamed_mon() {
    let mut g=tanoby_original_fixture();g.party[0].nickname="ROCKY".into();
    g.party.insert(0,Mon::new(&g.pokedex,"PIDGEY",20,&["SAND_ATTACK"]));
    tanoby_original_strength(&mut g);assert_eq!(g.script_strings[0],"ROCKY");
}
#[test]
fn tanoby_original_shake_starts_with_the_script_delay_instead_of_blocking_it() {
    let mut g=tanoby_original_fixture();g.set_flag("FLAG_SYS_USE_STRENGTH");
    for (index,(stand,button,from,to)) in TANOBY_ORIGINAL_PLAN.into_iter().take(3).enumerate() {
        tanoby_original_walk(&mut g,stand);tanoby_original_push(&mut g,button,from,to);
        if index<2{field082_finish(&mut g,"ordinary off-button Strength step");}
    }
    assert_eq!(g.vars.get("VAR_TEMP_8"),0);
    // lockall first waits for native object freezes; observe actual task creation.
    for _ in 0..80 {if g.field_shake.active(&g.native_field_tasks){break;}idle_frames(&mut g,1);}
    assert_eq!(g.vars.get("VAR_TEMP_8"),1);assert!(g.field_shake.active(&g.native_field_tasks));
    assert_eq!(g.script_run.as_ref().unwrap().delay,60,"ShakeScreen creates a task and returns inline to delay60");
    idle_frames(&mut g,24);assert!(!g.field_shake.active(&g.native_field_tasks));
    assert_eq!(g.script_run.as_ref().unwrap().delay,36,"the original delay runs concurrently with the shake");
    assert_eq!(g.vars.get("VAR_TEMP_6"),0);field082_finish(&mut g,"remaining floor-button delay");
    assert_eq!(g.vars.get("VAR_TEMP_6"),100);
}
