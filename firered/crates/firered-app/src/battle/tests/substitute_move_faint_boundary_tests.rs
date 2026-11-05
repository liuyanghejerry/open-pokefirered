use super::*;
#[test]
fn substitute_retained_body_after_multihit_still_runs_original_faint_conversion() {
    let d=Pokedex::load();let c=TypeChart::load();let input=InputState::new();
    for player in [true,false] {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"PORYGON",40,&["SPLASH"])],"PORYGON",40,3);let id=usize::from(!player);
        if player {b.player.hp=0;b.player_sub=20;}else{b.enemy.hp=0;b.enemy_sub=20;}
        b.substitute_picture[id]=Some(false);b.substitute_move_body[id]=true;
        b.script=vec![Step::Faint {enemy_fainted:!player},Step::ShowText("after".into())];b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};b.apply_step_text();
        assert!(!b.shown_substitute(player));assert!(!b.single_faint.as_ref().unwrap().visual.converted);
        let rng=(b.rng.state(),b.rng.calls());b.take_sfx_requests();
        for _ in 0..64 {b.update(&d,&c,&input);}
        assert_eq!(b.single_faint.as_ref().unwrap().phase,4);
        while b.single_faint.as_ref().unwrap().phase==4 {b.update(&d,&c,&input);assert_eq!(b.single_faint.as_ref().unwrap().visual.offset,0);}
        assert_eq!(b.single_faint.as_ref().unwrap().phase,5);assert!(!b.take_sfx_requests().iter().any(|s|s.id==firered_data::sfx::SE_FAINT));
        b.update(&d,&c,&input);assert_eq!(b.single_faint.as_ref().unwrap().phase,1);assert!(b.take_sfx_requests().iter().any(|s|s.id==firered_data::sfx::SE_FAINT));
        assert_eq!((b.rng.state(),b.rng.calls()),rng);assert_eq!(if player {b.player_sub}else{b.enemy_sub},20);
    }
}
