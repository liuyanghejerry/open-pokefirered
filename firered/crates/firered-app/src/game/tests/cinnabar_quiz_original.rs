const ORIGINAL_QUIZZES: [(i32, i32, bool, &str); 6] = [
    (22,10,true,"BURGLAR_QUINN"), (15,2,false,"SUPER_NERD_AVERY"),
    (13,10,false,"BURGLAR_RAMON"), (13,17,false,"SUPER_NERD_DEREK"),
    (1,18,true,"BURGLAR_DUSTY"), (1,10,false,"SUPER_NERD_ZAC"),
];
fn original_quiz_start(n: usize, side: i32, defeated: bool) -> FireRedGame {
    let (x,y,_,tid)=ORIGINAL_QUIZZES[n];
    let mut g=game_on("CinnabarIsland_Gym",x+side,y+1);
    g.party=vec![Mon::new(&g.pokedex,"CHARIZARD",80,&["STRENGTH"])];
    if defeated {g.defeated_trainers.push(tid.into());}
    field082_tap(&mut g,GbButton::Up);idle_frames(&mut g,10);
    field082_tap(&mut g,GbButton::A);
    assert!(g.pending_choice.is_none(),"quiz is owned by its original script");
    assert!(g.script_run.is_some(),"original quiz script owns the field");
    assert!(g.dialogue.is_none(),"rules are a raw original field message");
    let rules=field082_read_text(&mut g,"original quiz rules");
    assert!(rules.contains("POKéMON Quiz!"),"{rules}");
    field082_wait_choice(&mut g,"original quiz question");
    assert_eq!(g.vars.get("VAR_TEMP_1"),side as u16);
    assert_eq!(g.native_field_message.debug()["source"],format!("CinnabarIsland_Gym_Text_QuizQuestion{}",n+1));
    g
}
fn original_quiz_answer(g:&mut FireRedGame,yes:bool) {
    if !yes {field082_tap(g,GbButton::Down);}
    field082_tap(g,GbButton::A);
}
fn original_quiz_edits(n:usize)->Vec<(i32,i32,u16)> {
    // Original OpenDoor1..6 in CinnabarIsland_Gym/scripts.inc:656-718.
    if n==3 {return vec![(11,21,721|0xc00),(11,22,649),(11,23,641)];}
    let (x,y)=match n {0=>(26,8),1=>(17,8),2=>(17,15),4=>(5,16),5=>(5,8),_=>unreachable!()};
    vec![(x,y,711),(x+1,y,710),(x,y+1,719),(x+1,y+1,718),
         (x,y+2,649),(x+1,y+2,641),(x+2,y+2,642)]
}
#[test]
fn original_cinnabar_all_twelve_correct_answers_wait_for_fanfare_and_result_and_repeat_question() {
    for n in 0..6 {for side in 0..2 {
        let mut g=original_quiz_start(n,side,false);
        let flag=format!("FLAG_CINNABAR_GYM_QUIZ_{}",n+1);
        let edits=original_quiz_edits(n);
        let before:Vec<_>=edits.iter().map(|&(x,y,_)|g.map.block_at(x,y)).collect();
        assert_eq!(g.flags.get(&flag),Some(false));
        original_quiz_answer(&mut g,ORIGINAL_QUIZZES[n].2);
        field029_wait_until(&mut g,"original correct result",|g|
            g.native_field_message.debug()["source"]=="CinnabarIsland_Gym_Text_CorrectGoOnThrough");
        assert_eq!(g.flags.get(&flag),Some(false),"result page precedes door/flag");
        assert_eq!(edits.iter().map(|&(x,y,_)|g.map.block_at(x,y)).collect::<Vec<_>>(),before);
        field082_finish(&mut g,"original correct result acknowledged");
        assert_eq!(g.flags.get(&flag),Some(true));
        for (i,&(x,y,expected)) in edits.iter().enumerate() {
            assert_eq!(g.map.block_at(x,y), (before[i]&0xf000)|expected,"quiz {} ({x},{y})",n+1);
        }
        let count=|g:&FireRedGame,name:&str| g.sfx.recent().iter().filter(|e|e.name==name).count();
        assert_eq!(count(&g,"MUS_LEVEL_UP"),1);
        assert_eq!(count(&g,"SE_UNLOCK"),1);
        // Open doors still ask the original rules/question on a repeat.
        field082_tap(&mut g,GbButton::A);field082_wait_choice(&mut g,"repeat original quiz");
        original_quiz_answer(&mut g,ORIGINAL_QUIZZES[n].2);
        field082_finish(&mut g,"repeat correct result");
        assert_eq!(count(&g,"MUS_LEVEL_UP"),2);
        assert_eq!(count(&g,"SE_UNLOCK"),1,"already open skips unlock");
        assert!(g.battle.is_none());
        g.enter_map("CinnabarIsland_Gym",24,23);
        for &(x,y,expected) in &edits {assert_eq!(g.map.block_at(x,y)&0xfff,expected);}
    }}
}
#[test]
fn original_cinnabar_wrong_answers_keep_closed_doors_and_skip_defeated_trainers() {
    for n in 0..6 {for side in 0..2 {
        let mut g=original_quiz_start(n,side,true);let edits=original_quiz_edits(n);
        let before:Vec<_>=edits.iter().map(|&(x,y,_)|g.map.block_at(x,y)).collect();
        original_quiz_answer(&mut g,!ORIGINAL_QUIZZES[n].2);
        let said=field082_finish(&mut g,"wrong answer against defeated trainer").join(" ");
        assert!(said.contains("Bad call!"),"{said}");assert!(g.battle.is_none());
        assert_eq!(g.flags.get(&format!("FLAG_CINNABAR_GYM_QUIZ_{}",n+1)),Some(false));
        assert_eq!(edits.iter().map(|&(x,y,_)|g.map.block_at(x,y)).collect::<Vec<_>>(),before);
        assert_eq!(g.sfx.recent().iter().filter(|e|e.name=="SE_BOO").count(),1);
    }}
}
#[test]
fn original_cinnabar_wrong_answers_move_each_trainer_from_both_sides_before_battle() {
    for n in 0..6 {for side in 0..2 {
        let mut g=original_quiz_start(n,side,false);
        let (x,y,_,tid)=ORIGINAL_QUIZZES[n];
        original_quiz_answer(&mut g,!ORIGINAL_QUIZZES[n].2);
        field029_drive_until(&mut g,"original wrong-answer approach and intro",|g|g.battle.is_some());
        assert_eq!(g.battle.as_ref().unwrap().trainer_id.as_deref(),Some(tid));
        assert_eq!(g.actor.facing(),Direction::Right);
        let npc=g.npcs.iter().find(|npc|npc.trainer_id.as_deref()==Some(tid)).unwrap();
        assert_eq!(npc.tile(),(x+side+1,y+1),"quiz {} side {side}",n+1);
        assert_eq!(g.flags.get(&format!("FLAG_CINNABAR_GYM_QUIZ_{}",n+1)),Some(false));
    }}
}

#[test]
fn original_cinnabar_b_means_no_and_open_door_still_allows_undefeated_quiz_trainer() {
    let mut g=original_quiz_start(0,1,false);
    original_quiz_answer(&mut g,true);
    field082_finish(&mut g,"first correct answer");
    assert_eq!(g.flags.get("FLAG_CINNABAR_GYM_QUIZ_1"),Some(true));
    field082_tap(&mut g,GbButton::A);
    field082_wait_choice(&mut g,"open door still asks quiz");
    field082_tap(&mut g,GbButton::B); // original YES/NO task assigns NO
    field029_drive_until(&mut g,"wrong repeat still challenges",|g|g.battle.is_some());
    assert_eq!(g.battle.as_ref().unwrap().trainer_id.as_deref(),Some("BURGLAR_QUINN"));
    assert_eq!(g.flags.get("FLAG_CINNABAR_GYM_QUIZ_1"),Some(true));
    assert!(!g.map.is_blocked(26,9));
    assert_eq!(g.sfx.recent().iter().filter(|e|e.name=="SE_UNLOCK").count(),1);
    assert_eq!(g.sfx.recent().iter().filter(|e|e.name=="SE_BOO").count(),1);
}
