use super::*;
fn board(d:&Pokedex)->Battle {
    let mut b=Battle::new(d,vec![Mon::new(d,"DRATINI",7,&["WRAP"])],"PIDGEY",3,7);
    b.player.hp=180;b.player.max_hp=180;b.enemy.hp=180;b.enemy.max_hp=180;b.player.ability=None;b.enemy.ability=None;b.player.held_item=None;b.enemy.held_item=None;b.player.speed=999;b.enemy.speed=1;b
}
#[test]
fn every_trap_animation_caption_bar_and_datahp_obeys_original_controller_order() {
    let d=Pokedex::load();let c=TypeChart::load();let idle=InputState::new();let mut press=InputState::new();press.press(GbButton::A);
    let rows:Vec<Vec<i32>>=include_str!("../../../tests/fixtures/wrap_bar_original.csv").lines().map(|l|l.split(',').map(|v|v.parse().unwrap()).collect()).collect();
    for player in [true,false] {for mv in ["BIND","WRAP","FIRE_SPIN","WHIRLPOOL","CLAMP","SAND_TOMB"] {for sub in [false,true] {for case in 0..10 {
        let sample:Vec<_>=rows.iter().filter(|v|v[0]==case).collect();let max=sample[0][1] as u16;let start=sample[0][2] as u16;let target=sample[0][3] as u16;let mut b=board(&d);
        if player {b.player.hp=start;b.player.max_hp=max;b.player_sub=if sub {31}else {0};b.player_trapped=2;b.player_wrap_move=Some(mv.into());b.bide_phase=1;b.bide_stored=23;}
        else {b.enemy.hp=start;b.enemy.max_hp=max;b.enemy_sub=if sub {31}else {0};b.enemy_trapped=2;b.enemy_wrap_move=Some(mv.into());b.enemy_bide_phase=1;b.enemy_bide_stored=23;}
        b.message=vec!["prior effect".into()];b.typing=true;b.typed_frames=b.typed_cost();b.phase=BattlePhase::Resolving {t:0};b.live_endturn_execution=true;let mut steps=Vec::new();b.ent_wrap(player,&mut steps);b.live_endturn_execution=false;b.script=steps;b.script_pos=0;b.apply_step_text();
        assert_eq!(if player {b.player_trapped}else {b.enemy_trapped},1);let mut movie=0;let mut wait=0;
        for _ in 0..4000 {
            let p=b.single_residual.unwrap();if p.phase==4 {break;}assert_eq!(if player {b.player.hp}else {b.enemy.hp},start);assert!(!b.message_waits_for_a());
            if p.phase==7 {movie+=1;assert_eq!(b.message,vec!["prior effect".to_string()]);}
            if p.phase==1 {wait+=1;assert_eq!(b.message,b.wrap_caption(player,mv,false));}
            b.update(&d,&c,&press);
        }
        assert_eq!(movie>0,!sub);assert_eq!(wait,63);assert_eq!(b.single_residual.unwrap().phase,4);
        for v in sample {b.update(&d,&c,&idle);assert_eq!(if player {b.player.hp}else {b.enemy.hp},start);if v[5]==-1 {assert_eq!(b.single_residual.unwrap().phase,5);assert_eq!(b.hp_show[usize::from(!player)],Some(target));}else {let bar=&b.hp_native.as_ref().unwrap().1;assert_eq!((bar.current,i32::from(bar.shown),i32::from(bar.pixels())),(v[6],v[7],v[8]));}}
        b.update(&d,&c,&idle);assert_eq!(if player {b.player.hp}else {b.enemy.hp},target);assert_eq!(if player {b.bide_stored}else {b.enemy_bide_stored},23);assert_eq!(if player {b.player_sub}else {b.enemy_sub},if sub {31}else {0});
        if player {assert_eq!(b.party[0].hp,target);}
        b.update(&d,&c,&idle);assert!(matches!(b.script.get(b.script_pos),Some(Step::TrySingleResidualFaint {..})));b.update(&d,&c,&idle);assert_eq!(b.single_faint.is_some(),target==0);
    }}}}
}
#[test]
fn final_trap_tick_frees_without_damage_animation_or_clearing_other_traps() {
    let d=Pokedex::load();let c=TypeChart::load();let mut press=InputState::new();press.press(GbButton::A);
    for player in [true,false] {for mv in ["WRAP","FIRE_SPIN","WHIRLPOOL","CLAMP","SAND_TOMB"] {
        let mut b=board(&d);b.player_locked=true;b.enemy_locked=true;b.player_ingrain=true;b.enemy_ingrain=true;
        if player {b.player_trapped=1;b.player_wrap_move=Some(mv.into());}else {b.enemy_trapped=1;b.enemy_wrap_move=Some(mv.into());}
        b.live_endturn_execution=true;let mut steps=Vec::new();b.ent_wrap(player,&mut steps);b.live_endturn_execution=false;b.script=steps;b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};b.apply_step_text();let rng=(b.rng.state(),b.rng.calls());let mut wait=0;
        for _ in 0..500 {let Some(p)=b.single_residual else {break;};assert_eq!(p.kind,4);if p.phase==1 {wait+=1;}assert!(b.move_anim.is_none() && b.hp_anim.is_none());assert_eq!(b.message,b.wrap_caption(player,mv,true));b.update(&d,&c,&press);}
        assert!(b.single_residual.is_none());assert_eq!(wait,63);assert_eq!((b.player.hp,b.enemy.hp),(180,180));assert!(b.player_locked && b.enemy_locked && b.player_ingrain && b.enemy_ingrain);assert_eq!((b.rng.state(),b.rng.calls()),rng);assert_eq!(if player {b.player_trapped}else {b.enemy_trapped},0);
    }}
    let mut b=board(&d);b.player.hp=0;b.player_trapped=3;b.player_wrap_move=Some("WRAP".into());let mut steps=Vec::new();b.ent_wrap(true,&mut steps);assert!(steps.is_empty());assert_eq!(b.player_trapped,3);assert_eq!(b.player_wrap_move.as_deref(),Some("WRAP"));
}
