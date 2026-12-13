use super::*;
fn board(d:&Pokedex,player:bool)->Battle {
    let mut b=Battle::new(d,vec![Mon::new(d,"RATTATA",40,&[if player {"TACKLE"}else{"SPLASH"}])],"RATTATA",40,19);
    b.enemy.moves=vec![(if player {"SPLASH"}else{"TACKLE"}.into(),35)];
    for m in [&mut b.player,&mut b.enemy] {m.hp=300;m.max_hp=300;m.attack=100;m.defense=100;m.ability=Some("SHELL_ARMOR".into());}
    b.player.speed=if player {999}else{1};b.enemy.speed=if player {1}else{999};b.obedience.exempt=true;b
}
#[test]
fn single_datahp_actual_hp_waits_for_animation_hit_controller_and_complete_bar_both_sides() {
    let d=Pokedex::load();let c=TypeChart::load();
    for player in [true,false] {
        let mut b=board(&d,player);b.script=b.begin_live_turn(&d,&c,if player {"TACKLE"}else{"SPLASH"},true);b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};
        assert!(b.execute_deferred_single_step(&d,&c));
        single_test_tick_until(&mut b,&d,&c,|b|b.pending_single_damage.is_some());
        let preview=b.pending_single_damage.as_ref().unwrap().preview_hp;assert!(preview<300);
        let calls=b.rng.calls();let mut animated=false;let mut bar=false;let mut intermediate=false;
        for _ in 0..1600 {
            let old=if player {b.enemy.hp}else{b.player.hp};
            if b.pending_single_damage.is_none() {assert_eq!(old,preview);break;}
            assert_eq!(old,300,"actual HP stays old while the controller owns healthbar");
            animated|=b.move_anim.is_some();
            if let Some((side,shown,target))=b.hp_anim {assert_eq!(side,player);assert_eq!(target,preview);bar=true;intermediate|=shown<300 && shown>preview as i32;}
            let bar_was_busy=b.hp_anim.is_some();
            b.update(&d,&c,&InputState::new());
            if bar_was_busy && b.hp_anim.is_none() {
                assert!(b.pending_single_damage.is_some(),"controller closing frame still blocks script");
                assert_eq!(if player {b.enemy.hp}else{b.player.hp},300);
            }
        }
        assert!(b.pending_single_damage.is_none() && animated && bar && intermediate);
        assert_eq!(b.rng.calls(),calls,"HP commit and bars do not draw Random");
    }
}
#[test]
fn single_datahp_substitute_bide_and_survival_preview_do_not_mutate_before_commit() {
    let d=Pokedex::load();let c=TypeChart::load();
    for player in [true,false] {for gate in 0..4 {
        let mut b=board(&d,player);
        if player {b.enemy.hp=if gate==0 {300}else{1};b.enemy_sub=if gate==0 {1}else{0};b.enemy_endure=gate==1;if gate==2 {b.player.moves[0].0="FALSE_SWIPE".into();}if gate==3 {b.enemy.held_item=Some("FOCUS_BAND".into());}}
        else {b.player.hp=if gate==0 {300}else{1};b.player_sub=if gate==0 {1}else{0};b.player_endure=gate==1;if gate==2 {b.enemy.moves[0].0="FALSE_SWIPE".into();}if gate==3 {b.player.held_item=Some("FOCUS_BAND".into());}}
        let before=if player {b.enemy.hp}else{b.player.hp};let name=if player {b.player.moves[0].0.clone()}else{"SPLASH".into()};
        b.script=b.begin_live_turn(&d,&c,&name,true);b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};
        // Previous action's ENDURE is installed after turn-start clears.
        if gate==1 {if player {b.enemy_endure=true;}else{b.player_endure=true;}}
        if player {b.enemy_bide_phase=1;}else{b.bide_phase=1;}
        assert!(b.execute_deferred_single_step(&d,&c));
        single_test_tick_until(&mut b,&d,&c,|b|b.pending_single_damage.is_some());
        let preview=b.pending_single_damage.as_ref().unwrap().preview_hp;
        assert_eq!(if player {b.enemy.hp}else{b.player.hp},before);assert_eq!(if player {b.enemy_sub}else{b.player_sub},if gate==0 {1}else{0});assert_eq!(if player {b.enemy_bide_stored}else{b.bide_stored},0);
        single_test_tick_until(&mut b,&d,&c,|b|b.pending_single_damage.is_none());
        assert_eq!(if player {b.enemy.hp}else{b.player.hp},preview);
        if gate==0 {assert_eq!(if player {b.enemy_sub}else{b.player_sub},0);assert_eq!(if player {b.enemy_bide_stored}else{b.bide_stored},0);}
        if matches!(gate,1|2) {assert_eq!(preview,1);}
    }}
}
