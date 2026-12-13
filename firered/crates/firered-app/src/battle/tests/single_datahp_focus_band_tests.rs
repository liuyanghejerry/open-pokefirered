use super::*;
#[test]
fn single_datahp_focus_band_draw_precedes_animation_and_hp_commit_uses_same_survival_roll() {
    let d=Pokedex::load();let c=TypeChart::load();let mut saved=false;
    for player in [true,false] {for doll in [false,true] {for seed in 0..32 {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"RATTATA",40,&[if player {"TACKLE"}else{"SPLASH"}])],"RATTATA",40,seed);
        b.enemy.moves=vec![(if player {"SPLASH"}else{"TACKLE"}.into(),35)];
        for m in [&mut b.player,&mut b.enemy] {m.hp=1;m.max_hp=300;m.ability=Some("SHELL_ARMOR".into());}
        b.obedience.exempt=true;b.player.speed=if player {999}else{1};b.enemy.speed=if player {1}else{999};b.player_stages.accuracy=6;b.enemy_stages.accuracy=6;
        if player {b.enemy.held_item=Some("FOCUS_BAND".into());b.enemy_sub=if doll {1000}else{0};}else{b.player.held_item=Some("FOCUS_BAND".into());b.player_sub=if doll {1000}else{0};}
        b.script=b.begin_live_turn(&d,&c,if player {"TACKLE"}else{"SPLASH"},true);b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};
        let mut expected=b.rng.clone();expected.next(100);expected.next(16);let band=expected.next(100)<10;
        assert!(b.execute_deferred_single_step(&d,&c));
        single_test_tick_until(&mut b,&d,&c,|b|b.pending_single_damage.is_some());
        let prepared=b.pending_single_damage.as_ref().unwrap();assert_eq!(prepared.flinch_focus_band,Some(band));
        assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()));assert_eq!(if player {b.enemy.hp}else{b.player.hp},1);
        let predicted=if doll||band {1}else{0};assert_eq!(prepared.preview_hp,predicted);saved|=band&&!doll;
        assert!(b.commit_single_damage(&d));assert_eq!(if player {b.enemy.hp}else{b.player.hp},predicted);assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()));
        assert_eq!(if player {b.enemy.held_item.as_deref()}else{b.player.held_item.as_deref()},Some("FOCUS_BAND"));
    }}}
    assert!(saved,"survival and failure both exercised");
}
