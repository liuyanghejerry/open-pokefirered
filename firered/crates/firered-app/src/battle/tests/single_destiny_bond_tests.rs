use super::*;
#[test]
fn single_destiny_bond_wait_bar_datahp_and_nested_faints_follow_original() {
    let d=Pokedex::load();let c=TypeChart::load();let idle=InputState::new();let mut press=InputState::new();press.press(GbButton::A);
    let oracle:Vec<Vec<i32>>=include_str!("../../../tests/fixtures/hp_bar_original.csv").lines().map(|line|line.split(',').map(|v|v.parse().unwrap()).collect()).collect();
    for player in [true,false] {for max in [7,47,48,180] {for doll in [false,true] {for grudge in [false,true] {for speed in [0,2] {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"RATTATA",40,&[if player {"SCRATCH"}else{"SPLASH"}])],"RATTATA",40,3);
        b.enemy.moves=vec![(if player {"SPLASH"}else{"SCRATCH"}.into(),35)];b.obedience.exempt=true;b.set_text_speed(speed);
        b.player.ability=Some("SHELL_ARMOR".into());b.enemy.ability=Some("ROUGH_SKIN".into());
        b.player.speed=if player {999}else{1};b.enemy.speed=if player {1}else{999};
        if player {b.player.hp=max;b.player.max_hp=max;b.enemy.hp=1;b.enemy_destiny=true;b.enemy_grudge=grudge;b.player_sub=if doll {20}else{0};}
        else {b.enemy.hp=max;b.enemy.max_hp=max;b.player.hp=1;b.player_destiny=true;b.player_grudge=grudge;b.enemy_sub=if doll {20}else{0};b.player.ability=Some("ROUGH_SKIN".into());b.enemy.ability=Some("SHELL_ARMOR".into());}
        let exp=b.debug_party_exp(0);
        b.script=b.begin_live_turn(&d,&c,if player {"SCRATCH"}else{"SPLASH"},true);b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};assert!(b.execute_deferred_single_step(&d,&c));
        single_test_tick_until(&mut b,&d,&c,|b|matches!(b.script.get(b.script_pos),Some(Step::ApplySinglePreFaint)));
        assert_eq!(if player {b.player.hp}else{b.enemy.hp},max);assert_eq!(if player {b.enemy.hp}else{b.player.hp},0);
        if player {b.bide_phase=1;b.bide_stored=9;b.player_took_phys=17;b.player_took_special=23;}else{b.enemy_bide_phase=1;b.enemy_bide_stored=9;b.enemy_took_phys=17;b.enemy_took_special=23;}
        let rng=(b.rng.state(),b.rng.calls());b.update(&d,&c,&idle);
        assert_eq!(if player {b.player.hp}else{b.enemy.hp},max,"tryfaint only schedules the bond; it cannot write HP");
        if grudge {
            assert!(b.message.join(" ").contains("GRUDGE"));assert!(b.single_destiny_bond.is_none());
            assert_eq!(if player {b.player.moves[0].1}else{b.enemy.moves[0].1},0);
        }
        single_test_tick_until(&mut b,&d,&c,|b|b.single_destiny_bond.is_some());
        assert_eq!(b.message,if player {vec!["Wild RATTATA took","RATTATA with it!"]}else{vec!["RATTATA took","Wild RATTATA with it!"]});
        while !b.message_typed() {
            assert_eq!(if player {b.player.hp}else{b.enemy.hp},max);assert!(b.hp_anim.is_none() && b.single_faint.is_none());
            b.update(&d,&c,&idle);
        }
        b.update(&d,&c,&press);assert_eq!(b.single_destiny_bond.as_ref().unwrap().wait,1);assert!(!b.message_waits_for_a());
        for callback in 2..=64 {
            b.update(&d,&c,&press);assert_eq!(if player {b.player.hp}else{b.enemy.hp},max);
            assert_eq!(b.hp_anim.is_some(),callback==64,"keys cannot skip fixed wait");
        }
        assert_eq!(b.single_destiny_bond.as_ref().unwrap().phase,2);
        for r in oracle.iter().filter(|r|r[1]==i32::from(max) && r[2]==i32::from(max) && r[3]==0) {
            b.update(&d,&c,&press);assert_eq!(if player {b.player.hp}else{b.enemy.hp},max,"model HP waits for bar controller return");
            if r[5]==-1 {assert!(b.hp_anim.is_none());assert_eq!(b.hp_show[usize::from(!player)],Some(0));}
            else {assert_eq!(b.hp_anim,Some((!player,r[7],0)));assert_eq!(b.hp_native.as_ref().unwrap().1.current,r[6]);assert_eq!(b.native_bar_pixels(!player),Some(r[8] as u16));}
            assert!(b.single_faint.is_none());
        }
        assert_eq!(b.single_destiny_bond.as_ref().unwrap().phase,3);
        assert_eq!(if player {b.bide_stored}else{b.enemy_bide_stored},9);
        b.update(&d,&c,&press);assert_eq!((b.player.hp,b.enemy.hp),(0,0));assert_eq!(b.single_destiny_bond.as_ref().unwrap().phase,4);
        assert_eq!(if player {b.bide_stored}else{b.enemy_bide_stored},9+u32::from(max));
        assert_eq!(if player {(b.player_took_phys,b.player_took_special)}else{(b.enemy_took_phys,b.enemy_took_special)},(17,23),"PASSIVE_DAMAGE preserves reflection buckets");
        assert_eq!(if player {b.player_sub}else{b.enemy_sub},if doll {20}else{0},"IGNORE_SUBSTITUTE damages body");
        b.update(&d,&c,&press);assert!(b.single_destiny_bond.is_none());assert_eq!(b.single_faint.as_ref().unwrap().enemy,!player);
        single_test_tick_until(&mut b,&d,&c,|b|b.single_faint.as_ref().is_some_and(|f|f.enemy==player));
        assert!(b.faint_hidden[usize::from(!player)],"attacker faint finishes before target faint");
        single_test_tick_until(&mut b,&d,&c,|b|matches!(b.script.get(b.script_pos),Some(Step::ApplySingleMoveEnd)));
        assert_eq!(b.faint_hidden,[true,true]);assert_eq!(b.debug_party_exp(0),exp);assert_eq!((b.rng.state(),b.rng.calls()),rng);
        b.update(&d,&c,&idle);assert_eq!((b.player.hp,b.enemy.hp),(0,0));assert_eq!(b.debug_party_exp(0),exp,"fainted recipient gets no EXP");
    }}}}}
}
