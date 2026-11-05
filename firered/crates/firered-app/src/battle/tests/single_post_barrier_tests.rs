use super::*;
#[test]
fn single_post_barrier_secondary_pages_precede_contact_and_broken_substitute_blocks_both() {
    let d=Pokedex::load();let c=TypeChart::load();let mut status_cases=0;
    for player in [true,false] {for doll in [false,true] {for seed in 0..16 {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"RATTATA",40,&[if player {"POISON_FANG"}else{"SPLASH"}])],"RATTATA",40,seed);
        b.enemy.moves=vec![(if player {"SPLASH"}else{"POISON_FANG"}.into(),20)];b.obedience.exempt=true;
        for m in [&mut b.player,&mut b.enemy] {m.hp=300;m.max_hp=300;m.held_item=None;}
        b.player.speed=if player {999}else{1};b.enemy.speed=if player {1}else{999};
        if player {b.player.ability=Some("SHELL_ARMOR".into());b.enemy.ability=Some("ROUGH_SKIN".into());b.enemy_sub=u16::from(doll);}
        else {b.enemy.ability=Some("SHELL_ARMOR".into());b.player.ability=Some("ROUGH_SKIN".into());b.player_sub=u16::from(doll);}
        b.script=b.begin_live_turn(&d,&c,if player {"POISON_FANG"}else{"SPLASH"},true);b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};
        assert!(b.execute_deferred_single_step(&d,&c));assert!(b.pending_single_damage.is_some());
        assert_eq!((b.player.hp,b.enemy.hp),(300,300));assert_eq!((b.player_status,b.enemy_status),(StatusCondition::None,StatusCondition::None));
        single_test_tick_until(&mut b,&d,&c,|b|matches!(b.script.get(b.script_pos),Some(Step::ApplySinglePostHit)));
        let actor_hp=if player {b.player.hp}else{b.enemy.hp};assert_eq!(actor_hp,300);
        assert_eq!((b.player_status,b.enemy_status),(StatusCondition::None,StatusCondition::None));
        if doll {assert_eq!((b.player.hp,b.enemy.hp),(300,300));assert_eq!(if player {b.enemy_sub}else{b.player_sub},0);}
        else {assert!((if player {b.enemy.hp}else{b.player.hp})<300);}
        let percent=d.move_("POISON_FANG").unwrap().secondary_effect_chance as u32;
        let mut expected=b.rng.clone();let passed=expected.next(100)<=percent;
        let input=InputState::new();b.update(&d,&c,&input);
        assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()),"one chance roll at secondary opcode");
        let status=if player {b.enemy_status}else{b.player_status};
        assert_eq!(!matches!(status,StatusCondition::None),passed&&!doll);
        if passed&&!doll {status_cases+=1;assert!(!matches!(b.script.get(b.script_pos),Some(Step::ApplySingleMoveEnd)),"secondary status must have its page before contact");}
        assert_eq!(if player {b.player.hp}else{b.enemy.hp},300);
        single_test_tick_until(&mut b,&d,&c,|b|matches!(b.script.get(b.script_pos),Some(Step::ApplySingleMoveEnd)));
        assert_eq!(if player {b.player.hp}else{b.enemy.hp},300,"contact waits throughout secondary message");
        assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()));
        b.update(&d,&c,&input);
        assert_eq!(if player {b.player.hp}else{b.enemy.hp},300,"contact admission precedes its HP controller");
        if !doll {single_test_tick_until(&mut b,&d,&c,|b| b.single_replacement_debug().is_some_and(|r|r["contact"]["phase"]=="Caption"));}
        assert_eq!(if player {b.player.hp}else{b.enemy.hp},if doll {300}else{282});
    }}}
    assert!(status_cases>0);
}
