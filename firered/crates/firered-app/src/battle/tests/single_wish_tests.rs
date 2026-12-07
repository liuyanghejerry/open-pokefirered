use super::*;
fn board(d:&Pokedex)->Battle {
    let mut b=Battle::new(d,vec![Mon::new(d,"JIRACHI",63,&["WISH"]),Mon::new(d,"ODDISH",18,&["ABSORB"])],"PIDGEY",3,7);
    b.player.ability=None;b.enemy.ability=None;b.player.held_item=None;b.enemy.held_item=None;b.player.speed=999;b.enemy.speed=1;b
}
#[test]
fn wish_bar_then_recipient_caption_matches_original_c_and_waits_for_both_pages() {
    let d=Pokedex::load();let c=TypeChart::load();let idle=InputState::new();let mut press=InputState::new();press.press(GbButton::A);
    let rows:Vec<Vec<i32>>=include_str!("../../../tests/fixtures/wish_bar_original.csv").lines().map(|l|l.split(',').map(|v|v.parse().unwrap()).collect()).collect();
    for player in [true,false] {for sub in [false,true] {for speed in [0,2] {for case in 0..10 {
        let sample:Vec<_>=rows.iter().filter(|v|v[0]==case).collect();let max=sample[0][1] as u16;let start=sample[0][2] as u16;let target=sample[0][3] as u16;
        let mut b=board(&d);b.set_text_speed(speed);b.wish_names[usize::from(!player)]=Some("STAR".into());
        if player {b.player.hp=start;b.player.max_hp=max;b.player_sub=if sub {31}else {0};b.bide_phase=1;b.bide_stored=23;}
        else {b.enemy.hp=start;b.enemy.max_hp=max;b.enemy_sub=if sub {31}else {0};b.enemy_bide_phase=1;b.enemy_bide_stored=23;}
        b.script=vec![Step::ArmSingleEndTurnHeal {player,start,target,kind:3},Step::ShowText("next effect".into())];b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};b.apply_step_text();let mut movie=0;let mut wait=0;
        for _ in 0..2000 {let p=b.single_endturn_heal.unwrap();if p.phase==5 {break;}assert_eq!(if player {b.player.hp}else {b.enemy.hp},start);assert!(!b.message_waits_for_a());if p.phase==0 {movie+=1;}if p.phase==3 {wait+=1;assert_eq!(b.message,vec!["STAR's WISH".to_string(),"came true!".into()]);}b.update(&d,&c,&press);}
        assert_eq!(movie>0,!sub);assert_eq!(wait,63);
        for v in sample {b.update(&d,&c,&idle);assert_eq!(if player {b.player.hp}else {b.enemy.hp},start);if v[5]==-1 {assert_eq!(b.single_endturn_heal.unwrap().phase,6);assert_eq!(b.hp_show[usize::from(!player)],Some(target));}else {let bar=&b.hp_native.as_ref().unwrap().1;assert_eq!((bar.current,i32::from(bar.shown),i32::from(bar.pixels())),(v[6],v[7],v[8]));}}
        b.update(&d,&c,&idle);assert_eq!(b.single_endturn_heal.unwrap().phase,7);assert_eq!(if player {b.player.hp}else {b.enemy.hp},target);
        b.update(&d,&c,&idle);assert_eq!(b.single_endturn_heal.unwrap().phase,8);assert_eq!(b.message,b.wish_result_caption(player,false));let mut result_wait=0;
        for _ in 0..1000 {let Some(p)=b.single_endturn_heal else {break;};assert_eq!(if player {b.player.hp}else {b.enemy.hp},target);if p.phase==9 {result_wait+=1;}assert!(!b.message_waits_for_a());b.update(&d,&c,&press);}
        assert!(b.single_endturn_heal.is_none());assert_eq!(result_wait,63);assert_eq!(b.script_pos,1);
        assert_eq!(if player {b.player_sub}else {b.enemy_sub},if sub {31}else {0});assert_eq!(if player {b.bide_stored}else {b.enemy_bide_stored},23);
    }}}}
}
#[test]
fn wish_full_hp_prints_both_pages_with_short_pause_and_never_revives_dead_mon() {
    let d=Pokedex::load();let c=TypeChart::load();let mut press=InputState::new();press.press(GbButton::A);
    for player in [true,false] {for max in [1,47,180] {
        let mut b=board(&d);if player {b.player.hp=max;b.player.max_hp=max;b.player_wish=1;}else {b.enemy.hp=max;b.enemy.max_hp=max;b.enemy_wish=1;}
        let mut steps=Vec::new();b.live_endturn_execution=true;b.ent_wish(player,&mut steps);b.live_endturn_execution=false;
        b.script=steps;b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};b.apply_step_text();let mut short=0;let mut first=0;let mut last=0;let mut result=false;
        for _ in 0..1000 {let Some(p)=b.single_endturn_heal else {break;};assert!(b.hp_anim.is_none() && b.move_anim.is_none());if p.phase==3 {first+=1;}if p.phase==10 {short+=1;}if p.phase==9 {last+=1;}if p.phase==8 {result=true;assert_eq!(b.message,b.wish_result_caption(player,true));}assert_eq!(if player {b.player.hp}else {b.enemy.hp},max);b.update(&d,&c,&press);}
        assert!(result);assert_eq!((first,short,last),(63,32,63));assert!(b.single_endturn_heal.is_none());
        let mut b=board(&d);if player {b.player.hp=0;b.player_wish=1;}else {b.enemy.hp=0;b.enemy_wish=1;}
        let mut steps=Vec::new();b.ent_wish(player,&mut steps);assert!(steps.is_empty());assert_eq!(if player {b.player.hp}else {b.enemy.hp},0);assert_eq!(if player {b.player_wish}else {b.enemy_wish},0);
    }}
}
#[test]
fn wish_remembers_original_caster_across_switch_and_uses_recipient_max_hp() {
    let d=Pokedex::load();let c=TypeChart::load();let mut b=board(&d);b.party[0].nickname="STAR".into();b.player.nickname="STAR".into();
    b.enemy.hp=500;b.enemy.max_hp=500;b.enemy_status=StatusCondition::Sleep(5);
    let steps=b.plan_turn(&d,&c,"WISH");assert_eq!(b.player_wish,1);assert_eq!(b.wish_names[0].as_deref(),Some("STAR"));assert!(!steps.iter().any(|s|matches!(s,Step::ShowText(t) if t.contains("made a wish"))));
    b.try_switch_with(1,false).unwrap();b.player.hp=10;b.player.max_hp=47;b.player_sub=13;
    let mut steps=Vec::new();b.ent_wish(true,&mut steps);assert_eq!(b.player.hp,33);assert_eq!(b.player_sub,13);assert!(matches!(steps.first(),Some(Step::ShowText(t)) if t=="STAR's WISH\ncame true!"));
    assert!(matches!(steps.last(),Some(Step::ShowText(t)) if t=="ODDISH regained\nhealth!"));
    let mut b=board(&d);b.party[0].nickname="DITTO OWNER".into();b.player.species="JIRACHI".into();assert_eq!(b.original_wish_caster_name(true),"DITTO OWNER");b.player_transformed=true;
    assert_eq!(b.wish_result_caption(true,false),vec!["DITTO OWNER regained".to_string(),"health!".into()]);
    b.enemy_transform_original=Some(Box::new(b.enemy.clone()));b.enemy_transform_original.as_mut().unwrap().nickname="FOE OWNER".into();b.enemy.species="JIRACHI".into();b.enemy_transformed=true;
    assert_eq!(b.wish_result_caption(false,true),vec!["Wild FOE OWNER's".to_string(),"HP is full!".into()]);
}
