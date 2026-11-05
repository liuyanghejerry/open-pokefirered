use super::*;
fn board(d:&Pokedex)->Battle {
    let mut b=Battle::new(d,vec![Mon::new(d,"TANGELA",63,&["INGRAIN"])],"PIDGEY",5,7);
    b.player.ability=None;b.enemy.ability=None;b.player.held_item=None;b.enemy.held_item=None;
    b.player.hp=180;b.player.max_hp=180;b.enemy.hp=180;b.enemy.max_hp=180;
    b.player.speed=999;b.enemy.speed=1;b
}
#[test]
fn three_heal_scripts_match_original_bar_before_datahp_and_controller_ack() {
    let d=Pokedex::load();let c=TypeChart::load();let idle=InputState::new();let mut press=InputState::new();press.press(GbButton::A);
    let rows:Vec<Vec<i32>>=include_str!("../../../tests/fixtures/endturn_heal_bar_original.csv").lines().map(|l|l.split(',').map(|v|v.parse().unwrap()).collect()).collect();
    for player in [true,false] {for kind in 0..3 {for sub in [false,true] {for speed in [0,2] {for case in 0..10 {
        let sample:Vec<_>=rows.iter().filter(|v|v[0]==case).collect();let max=sample[0][1] as u16;let start=sample[0][2] as u16;let target=sample[0][3] as u16;
        let mut b=board(&d);b.set_text_speed(speed);
        if player {b.player.hp=start;b.player.max_hp=max;b.player_sub=if sub {31}else {0};b.player.held_item=Some("LEFTOVERS".into());b.bide_stored=23;b.player_took_phys=7;b.player_took_special=9;}
        else {b.enemy.hp=start;b.enemy.max_hp=max;b.enemy_sub=if sub {31}else {0};b.enemy.held_item=Some("LEFTOVERS".into());b.enemy_bide_stored=23;b.enemy_took_phys=7;b.enemy_took_special=9;}
        b.message=vec!["prior effect".into()];b.typed_frames=b.typed_cost();b.typing=true;
        b.script=vec![Step::ArmSingleEndTurnHeal {player,start,target,kind},Step::ShowText("next slot".into())];b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};b.apply_step_text();
        b.sync_low_hp_sound();let mut movie=0;let mut wait=0;
        for _ in 0..2000 {
            let p=b.single_endturn_heal.unwrap();if p.phase==5 {break;}
            assert_eq!(if player {b.player.hp}else {b.enemy.hp},start);assert!(!b.message_waits_for_a());
            if p.phase==0 {movie+=1;assert_eq!(b.message,vec!["prior effect".to_string()]);let a=b.move_anim.as_ref().unwrap();if a.frame==0 {assert_eq!(a.script_label(),if kind==0 {"General_IngrainHeal"}else {"General_HeldItemEffect"});}}
            if p.phase==3 {wait+=1;assert_eq!(b.message,b.endturn_heal_caption(player,kind));}
            b.update(&d,&c,&press);
        }
        assert_eq!(movie>0,kind!=1 && !sub);assert_eq!(wait,B_WAIT_TIME_LONG-1);assert_eq!(b.single_endturn_heal.unwrap().phase,5);
        for v in sample {
            assert_eq!(if player {b.player.hp}else {b.enemy.hp},start);b.update(&d,&c,&idle);
            if v[5]==-1 {assert!(b.hp_anim.is_none());assert_eq!(b.single_endturn_heal.unwrap().phase,6);assert_eq!(b.hp_show[usize::from(!player)],Some(target));}
            else {let bar=&b.hp_native.as_ref().unwrap().1;assert_eq!((bar.current,i32::from(bar.shown),i32::from(bar.pixels())),(v[6],v[7],v[8]));}
            assert_eq!(if player {b.player.hp}else {b.enemy.hp},start,"bar endpoint cannot write HP");
        }
        b.update(&d,&c,&idle);assert_eq!(b.single_endturn_heal.unwrap().phase,7);assert_eq!(if player {b.player.hp}else {b.enemy.hp},target);
        if player {assert_eq!(b.party[0].hp,target);assert_eq!(b.low_hp_song,firered_data::battle::hp_bar_level(target,max)==firered_data::battle::HpBarLevel::Red);assert_eq!((b.bide_stored,b.player_took_phys,b.player_took_special),(23,7,9));}
        else {assert_eq!((b.enemy_bide_stored,b.enemy_took_phys,b.enemy_took_special),(23,7,9));}
        assert_eq!(if player {b.player_sub}else {b.enemy_sub},if sub {31}else {0});assert_eq!(if player {b.player.held_item.as_deref()}else {b.enemy.held_item.as_deref()},Some("LEFTOVERS"));
        b.update(&d,&c,&idle);assert!(b.single_endturn_heal.is_none());assert_eq!(b.script_pos,1);
    }}}}}
}
#[test]
fn live_ingrain_rain_dish_leftovers_then_poison_are_not_planned_ahead() {
    let d=Pokedex::load();let c=TypeChart::load();let idle=InputState::new();let mut b=board(&d);
    b.player.hp=100;b.player_ingrain=true;b.player.ability=Some("RAIN_DISH".into());b.player.held_item=Some("LEFTOVERS".into());b.player_status=StatusCondition::Poison;
    b.weather=1;b.weather_permanent=true;b.player_taunted=3;
    b.script=vec![Step::FinishSingleTurn];b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};let mut kinds=Vec::new();let mut last=None;let mut poison=false;
    for _ in 0..4000 {
        if let Some(p)=b.single_endturn_heal {
            if last!=Some(p.kind) {kinds.push(p.kind);last=Some(p.kind);}
            assert_eq!(p.start,100+11*u16::from(p.kind));assert_eq!(p.target,p.start+11);
            assert_eq!(b.player.hp,if p.phase<7 {p.start}else {p.target});assert_eq!(b.player_taunted,3);
            assert!(b.single_residual.is_none());
        }
        if let Some(p)=b.single_residual {assert_eq!(p.start,133);assert_eq!(b.player.hp,133);poison=true;break;}
        b.update(&d,&c,&idle);
    }
    assert_eq!(kinds,vec![0,1,2]);assert!(poison);
}
#[test]
fn full_or_fainted_battlers_and_suppressed_rain_do_not_heal() {
    let d=Pokedex::load();
    for player in [true,false] {for hp in [0,180] {
        let mut b=board(&d);b.player.hp=hp;b.enemy.hp=hp;b.player_ingrain=true;b.enemy_ingrain=true;b.player.held_item=Some("LEFTOVERS".into());b.enemy.held_item=Some("LEFTOVERS".into());b.player.ability=Some("RAIN_DISH".into());b.enemy.ability=Some("RAIN_DISH".into());b.weather=1;
        let mut steps=Vec::new();b.ent_ingrain(player,&mut steps);b.ent_leftovers(player,&mut steps);b.ent_rain_dish(player,&mut steps);assert!(steps.is_empty());assert_eq!((b.player.hp,b.enemy.hp),(hp,hp));
    }}
    for blocker in ["AIR_LOCK","CLOUD_NINE"] {let mut b=board(&d);b.player.hp=100;b.player.ability=Some("RAIN_DISH".into());b.enemy.ability=Some(blocker.into());b.weather=1;let mut steps=Vec::new();b.ent_rain_dish(true,&mut steps);assert!(steps.is_empty());assert_eq!(b.player.hp,100);}
}
