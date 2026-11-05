use super::*;
#[test]
fn new_substitute_animation_does_not_wrap_from_a_retained_old_move_body_flag() {
    let d=Pokedex::load();let c=TypeChart::load();
    for player in [true,false] {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"PORYGON",40,&[if player {"SUBSTITUTE"}else{"SPLASH"}])],"PORYGON",40,3);b.obedience.exempt=true;b.enemy.moves=vec![(if player {"SPLASH"}else{"SUBSTITUTE"}.into(),10)];b.player.speed=if player {999}else{1};b.enemy.speed=if player {1}else{999};
        b.substitute_move_body[usize::from(!player)]=true;b.substitute_picture[usize::from(!player)]=Some(false);
        b.script=b.begin_live_turn(&d,&c,if player {"SUBSTITUTE"}else{"SPLASH"},true);b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};b.execute_deferred_single_step(&d,&c);
        single_test_tick_until(&mut b,&d,&c,|b|b.move_anim.is_some());
        assert_eq!(b.move_anim.as_ref().unwrap().script_label(),"Move_SUBSTITUTE");assert!(b.single_move_controller.is_none());
        assert!(!b.shown_substitute(player));assert_eq!(b.single_substitute_cost.as_ref().unwrap().phase,0);
    }
}
