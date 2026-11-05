use super::*;
#[test]
fn substitute_set_and_body_cost_match_original_commands_for_both_sides() {
    let d=Pokedex::load();let rows=include_str!("../../../tests/fixtures/substitute_cost_original.csv");let mut cases=0;
    for line in rows.lines().skip(1) {
        let r:Vec<u32>=line.split(',').map(|s|s.parse().unwrap()).collect();let player=r[0]==0;
        let mut b=Battle::new(&d,vec![Mon::new(&d,"PORYGON",40,&["SUBSTITUTE"])],"PORYGON",40,3);
        if player {b.player.max_hp=r[1] as u16;b.player.hp=r[2] as u16;b.player_sub=if r[4]!=0 {9}else{0};b.player_trapped=if r[3]!=0 {3}else{0};b.player_wrap_move=(r[3]!=0).then(||"WRAP".into());b.bide_phase=1;b.bide_stored=9;b.player_took_phys=17;b.player_took_special=23;b.player_focus=true;b.player_locked=true;}
        else {b.enemy.max_hp=r[1] as u16;b.enemy.hp=r[2] as u16;b.enemy_sub=if r[4]!=0 {9}else{0};b.enemy_trapped=if r[3]!=0 {3}else{0};b.enemy_wrap_move=(r[3]!=0).then(||"WRAP".into());b.enemy_bide_phase=1;b.enemy_bide_stored=9;b.enemy_took_phys=17;b.enemy_took_special=23;b.enemy_focus=true;b.enemy_locked=true;}
        let rng=(b.rng.state(),b.rng.calls());let result=b.set_single_substitute(player);
        if r[6]!=0 {assert_eq!(result,Ok((r[2] as u16,r[5] as u16)));}else{assert_eq!(result,Err(if r[4]!=0 {SubstituteRefusal::Already}else{SubstituteRefusal::TooWeak}));}
        assert_eq!(if player {b.player.hp}else{b.enemy.hp},r[7] as u16);assert_eq!(if player {b.player_sub}else{b.enemy_sub},r[8] as u16);assert_eq!(u32::from(if player {b.player_trapped>0}else{b.enemy_trapped>0}),r[9]);
        assert_eq!(if player {b.bide_stored}else{b.enemy_bide_stored},9,"setsubstitute does not update damage buckets");
        if let Ok((start,cost))=result {b.commit_single_substitute_cost(player,start,cost);}
        assert_eq!(if player {b.player.hp}else{b.enemy.hp},r[10] as u16);assert_eq!(if player {b.bide_stored}else{b.enemy_bide_stored},r[11]);
        assert_eq!(if player {b.player_took_phys}else{b.enemy_took_phys},r[12] as u16);assert_eq!(if player {b.player_took_special}else{b.enemy_took_special},r[13] as u16);
        assert_eq!(if player {b.player_sub}else{b.enemy_sub},r[8] as u16,"ignore-substitute writes body, not doll HP");
        assert!(if player {b.player_focus && b.player_locked}else{b.enemy_focus && b.enemy_locked});assert_eq!((b.rng.state(),b.rng.calls()),rng);cases+=1;
    }
    assert_eq!(cases,440);
}
#[test]
fn substitute_live_animation_then_actor_bar_then_datahp_then_named_caption() {
    let d=Pokedex::load();let c=TypeChart::load();let mut press=InputState::new();press.press(GbButton::A);
    let oracle:Vec<Vec<i32>>=include_str!("../../../tests/fixtures/substitute_cost_bar_original.csv").lines().map(|line|line.split(',').map(|v|v.parse().unwrap()).collect()).collect();
    for player in [true,false] {for max in [2,3,7,47,48,180,714] {for speed in [0,2] {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"PORYGON",40,&[if player {"SUBSTITUTE"}else{"SPLASH"}])],"PORYGON",40,3);b.enemy.moves=vec![(if player {"SPLASH"}else{"SUBSTITUTE"}.into(),10)];b.obedience.exempt=true;b.set_text_speed(speed);
        b.player.speed=if player {999}else{1};b.enemy.speed=if player {1}else{999};
        if player {b.player.hp=max;b.player.max_hp=max;b.party[0].hp=max;b.player_trapped=3;b.player_wrap_move=Some("WRAP".into());}
        else {b.enemy.hp=max;b.enemy.max_hp=max;b.enemy_trapped=3;b.enemy_wrap_move=Some("WRAP".into());}
        b.script=b.begin_live_turn(&d,&c,if player {"SUBSTITUTE"}else{"SPLASH"},true);b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};b.execute_deferred_single_step(&d,&c);
        single_test_tick_until(&mut b,&d,&c,|b|b.single_substitute_cost.is_some());let cost=(max/4).max(1);
        assert_eq!(if player {b.player.hp}else{b.enemy.hp},max);assert_eq!(if player {b.player_sub}else{b.enemy_sub},cost);assert_eq!(if player {b.player_trapped}else{b.enemy_trapped},0);
        if player {b.bide_phase=1;b.bide_stored=9;b.player_took_phys=17;b.player_took_special=23;}else{b.enemy_bide_phase=1;b.enemy_bide_stored=9;b.enemy_took_phys=17;b.enemy_took_special=23;}
        let rng=(b.rng.state(),b.rng.calls());let mut saw_movie=false;
        while b.single_substitute_cost.as_ref().unwrap().phase==0 {
            saw_movie|=b.move_anim.is_some();assert_eq!(if player {b.player.hp}else{b.enemy.hp},max);assert!(b.hp_anim.is_none());assert_eq!(if player {b.bide_stored}else{b.enemy_bide_stored},9);
            b.update(&d,&c,&press);
        }
        assert!(saw_movie && b.move_anim.is_none());assert!(b.shown_substitute(player));assert_eq!(b.single_substitute_cost.as_ref().unwrap().phase,1);
        let mut callbacks=0;
        for r in oracle.iter().filter(|r|r[1]==i32::from(max) && r[2]==i32::from(max)) {
            b.update(&d,&c,&press);callbacks+=1;assert_eq!(if player {b.player.hp}else{b.enemy.hp},max);
            assert!(!b.message.join(" ").contains("made"));
            if r[5]==-1 {assert!(b.hp_anim.is_none());assert_eq!(b.hp_show[usize::from(!player)],Some(max-cost));}
            else {assert_eq!(b.hp_anim,Some((!player,r[7],max-cost)));assert_eq!(b.hp_native.as_ref().unwrap().1.current,r[6]);assert_eq!(b.native_bar_pixels(!player),Some(r[8] as u16));}
        }
        assert!(callbacks>1);assert_eq!(b.single_substitute_cost.as_ref().unwrap().phase,2);assert_eq!(if player {b.player_took_phys}else{b.enemy_took_phys},17);
        b.update(&d,&c,&press);assert_eq!(if player {b.player.hp}else{b.enemy.hp},max-cost);assert_eq!(if player {b.player_sub}else{b.enemy_sub},cost);
        assert_eq!(if player {b.bide_stored}else{b.enemy_bide_stored},9+u32::from(cost));assert_eq!(if player {b.player_took_phys}else{b.enemy_took_phys},cost);assert_eq!(if player {b.player_took_special}else{b.enemy_took_special},23);
        assert!(!b.message.join(" ").contains("made"));
        b.update(&d,&c,&press);assert!(b.single_substitute_cost.is_none());assert_eq!(b.message,if player {vec!["PORYGON made","a SUBSTITUTE!"]}else{vec!["Wild PORYGON made","a SUBSTITUTE!"]});
        assert_eq!((b.rng.state(),b.rng.calls()),rng);if player {assert_eq!(b.party[0].hp,max-cost);}
    }}}
}
#[test]
fn substitute_refusal_waits_32_after_attack_string_without_animation_or_cost() {
    let d=Pokedex::load();let c=TypeChart::load();let mut press=InputState::new();press.press(GbButton::A);
    for player in [true,false] {for already in [true,false] {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"PORYGON",40,&[if player {"SUBSTITUTE"}else{"SPLASH"}])],"PORYGON",40,3);b.enemy.moves=vec![(if player {"SPLASH"}else{"SUBSTITUTE"}.into(),10)];b.obedience.exempt=true;
        b.player.speed=if player {999}else{1};b.enemy.speed=if player {1}else{999};
        if player {b.player.hp=25;b.player.max_hp=100;b.player_sub=if already {9}else{0};b.player_trapped=3;}else{b.enemy.hp=25;b.enemy.max_hp=100;b.enemy_sub=if already {9}else{0};b.enemy_trapped=3;}
        b.script=b.begin_live_turn(&d,&c,if player {"SUBSTITUTE"}else{"SPLASH"},true);b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};b.execute_deferred_single_step(&d,&c);
        single_test_tick_until(&mut b,&d,&c,|b|b.single_substitute_cost.is_some());let rng=(b.rng.state(),b.rng.calls());let pp=if player {b.player.moves[0].1}else{b.enemy.moves[0].1};assert_eq!(pp,9);
        while !b.message_typed() {b.update(&d,&c,&press);assert!(b.move_anim.is_none() && b.hp_anim.is_none());}
        b.update(&d,&c,&press);assert_eq!(b.single_substitute_cost.as_ref().unwrap().pause,1);
        for n in 2..=32 {b.update(&d,&c,&press);assert_eq!(b.single_substitute_cost.is_none(),n==32);assert!(b.move_anim.is_none() && b.hp_anim.is_none());}
        assert_eq!(b.message,if already {if player {vec!["PORYGON already","has a SUBSTITUTE!"]}else{vec!["Wild PORYGON already","has a SUBSTITUTE!"]}}else{vec!["It was too weak to make","a SUBSTITUTE!"]});
        assert_eq!(if player {b.player.hp}else{b.enemy.hp},25);assert_eq!(if player {b.player_trapped}else{b.enemy_trapped},3);assert_eq!(if player {b.player_sub}else{b.enemy_sub},if already {9}else{0});assert_eq!((b.rng.state(),b.rng.calls()),rng);
    }}
}
#[test]
fn substitute_cost_defers_move_end_and_battle_item_checks_until_after_datahp() {
    let d=Pokedex::load();let c=TypeChart::load();let input=InputState::new();
    let mut b=Battle::new(&d,vec![Mon::new(&d,"PORYGON",40,&["SUBSTITUTE"])],"PORYGON",40,3);b.obedience.exempt=true;b.player.speed=999;b.enemy.speed=1;b.enemy.moves=vec![("SPLASH".into(),40)];b.player.hp=65;b.player.max_hp=100;b.party[0].hp=65;b.player.held_item=Some("ORAN_BERRY".into());
    b.script=b.begin_live_turn(&d,&c,"SUBSTITUTE",true);b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};b.execute_deferred_single_step(&d,&c);
    single_test_tick_until(&mut b,&d,&c,|b|matches!(b.script.get(b.script_pos),Some(Step::FinishSubstituteMove(_))));
    assert_eq!(b.player.hp,40);assert_eq!(b.player.held_item.as_deref(),Some("ORAN_BERRY"));assert_eq!(b.player_sub,25);
    b.update(&d,&c,&input);single_test_tick_until(&mut b,&d,&c,|b|matches!(b.phase,BattlePhase::Menu));
    assert!(b.player.held_item.is_none());assert_eq!(b.player.hp,50);assert_eq!(b.player_sub,25);
}
