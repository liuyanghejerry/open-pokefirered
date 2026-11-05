use super::*;
#[test]
fn single_tryfaint_target_animation_and_grudge_finish_before_ko_rough_skin() {
    let d=Pokedex::load();let c=TypeChart::load();
    for player in [true,false] {for grudge in [false,true] {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"RATTATA",40,&[if player {"TACKLE"}else{"SPLASH"}])],"RATTATA",40,3);
        b.enemy.moves=vec![(if player {"SPLASH"}else{"TACKLE"}.into(),35)];b.obedience.exempt=true;
        for m in [&mut b.player,&mut b.enemy] {m.hp=300;m.max_hp=300;m.held_item=None;}
        b.player.speed=if player {999}else{1};b.enemy.speed=if player {1}else{999};
        if player {b.enemy.hp=1;b.enemy.ability=Some("ROUGH_SKIN".into());b.player.ability=Some("SHELL_ARMOR".into());b.enemy_grudge=grudge;}
        else {b.player.hp=1;b.player.ability=Some("ROUGH_SKIN".into());b.enemy.ability=Some("SHELL_ARMOR".into());b.player_grudge=grudge;}
        let exp=b.debug_party_exp(0);
        b.script=b.begin_live_turn(&d,&c,if player {"TACKLE"}else{"SPLASH"},true);b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};assert!(b.execute_deferred_single_step(&d,&c));
        single_test_tick_until(&mut b,&d,&c,|b|matches!(b.script.get(b.script_pos),Some(Step::ApplySinglePreFaint)));
        assert_eq!(if player {b.enemy.hp}else{b.player.hp},0);assert_eq!(if player {b.player.hp}else{b.enemy.hp},300);
        assert_eq!(if player {b.enemy_grudge}else{b.player_grudge},grudge);
        assert_eq!(if player {b.player.moves[0].1}else{b.enemy.moves[0].1},34);
        let rng=(b.rng.state(),b.rng.calls());let input=InputState::new();b.update(&d,&c,&input);
        assert_eq!(if player {b.player.hp}else{b.enemy.hp},300);
        assert_eq!(if player {b.player.moves[0].1}else{b.enemy.moves[0].1},if grudge {0}else{34});
        assert!(b.pending_single_post.as_ref().unwrap().target_faint_announced);
        assert_eq!(b.script[b.script_pos..].iter().filter(|s|matches!(s,Step::Faint {enemy_fainted} if *enemy_fainted==player)).count(),1);
        single_test_tick_until(&mut b,&d,&c,|b|b.single_faint.is_some());
        assert!(!b.faint_hidden[usize::from(player)]);
        for _ in 0..64 {b.update(&d,&c,&input);assert_eq!(if player {b.player.hp}else{b.enemy.hp},300);}
        assert_eq!(b.single_faint.as_ref().unwrap().phase,1);
        assert_eq!(b.single_faint.as_ref().unwrap().visual.offset,0);
        let mut callbacks=0;
        while b.single_faint.as_ref().unwrap().phase==1 {
            b.update(&d,&c,&input);callbacks+=1;
            assert_eq!(if player {b.player.hp}else{b.enemy.hp},300);
        }
        assert!(callbacks>1);assert_eq!(b.single_faint.as_ref().unwrap().phase,2);
        assert!(b.faint_picture_hidden(player));assert!(!b.faint_hidden[usize::from(player)],"healthbox controller follows sprite destruction");
        b.update(&d,&c,&input);assert!(b.faint_hidden[usize::from(player)]);
        single_test_tick_until(&mut b,&d,&c,|b|matches!(b.script.get(b.script_pos),Some(Step::ApplySingleMoveEnd)));
        assert!(b.single_faint.is_none());
        assert_eq!(if player {b.player.hp}else{b.enemy.hp},300,"rough skin cannot run while target faints");
        assert!(matches!(b.script.get(b.script_pos-1),Some(Step::Faint {enemy_fainted}) if *enemy_fainted==player));assert_eq!(b.debug_party_exp(0),exp);
        assert_eq!((b.rng.state(),b.rng.calls()),rng);
        b.update(&d,&c,&input);
        assert_eq!(if player {b.player.hp}else{b.enemy.hp},300,"Rough Skin waits for its healthbar response");
        single_test_tick_until(&mut b,&d,&c,|b| b.single_replacement_debug().is_some_and(|r|r["contact"]["phase"]=="Caption"));
        assert_eq!(if player {b.player.hp}else{b.enemy.hp},282);
        assert!(!b.script[b.script_pos..].iter().any(|s|matches!(s,Step::Faint {enemy_fainted} if *enemy_fainted==player)),"no duplicate target faint in tail");
    }}
}
#[test]
fn single_tryfaint_drain_page_precedes_target_grudge_and_faint() {
    let d=Pokedex::load();let c=TypeChart::load();
    let mut b=Battle::new(&d,vec![Mon::new(&d,"ODDISH",40,&["ABSORB"])],"RATTATA",40,3);
    b.player.hp=200;b.player.max_hp=300;b.player.speed=999;b.enemy.hp=1;b.enemy.max_hp=300;b.enemy.speed=1;
    b.player.ability=Some("SHELL_ARMOR".into());b.enemy.ability=Some("SHELL_ARMOR".into());b.enemy.moves=vec![("SPLASH".into(),40)];b.enemy_grudge=true;b.obedience.exempt=true;
    b.script=b.begin_live_turn(&d,&c,"ABSORB",true);b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};assert!(b.execute_deferred_single_step(&d,&c));
    single_test_tick_until(&mut b,&d,&c,|b|matches!(b.script.get(b.script_pos),Some(Step::ApplySinglePreFaint)));
    assert_eq!((b.player.hp,b.enemy.hp),(200,0));let pp=b.player.moves[0].1;let input=InputState::new();b.update(&d,&c,&input);
    assert_eq!(b.player.hp,201);assert_eq!(b.player.moves[0].1,pp);assert!(b.enemy_grudge);
    single_test_tick_until(&mut b,&d,&c,|b|matches!(b.script.get(b.script_pos),Some(Step::ApplySingleTryFaint)));
    assert!(b.enemy_grudge);assert_eq!(b.player.moves[0].1,pp);
    b.update(&d,&c,&input);assert_eq!(b.player.moves[0].1,0);assert!(!b.enemy_grudge);
    single_test_tick_until(&mut b,&d,&c,|b|matches!(b.script.get(b.script_pos),Some(Step::ApplySingleMoveEnd)));
    b.update(&d,&c,&input);assert_eq!(b.player.hp,201,"drain must not execute twice");
}
