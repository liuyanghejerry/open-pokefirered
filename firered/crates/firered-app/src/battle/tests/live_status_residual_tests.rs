use super::*;
fn board(d:&Pokedex)->Battle {
    let mut b=Battle::new(d,vec![Mon::new(d,"CHARIZARD",63,&["SPLASH"])],"PIDGEY",5,7);
    b.player.hp=180;b.player.max_hp=180;b.enemy.hp=180;b.enemy.max_hp=180;
    b.player.speed=999;b.enemy.speed=1;b.player.ability=None;b.enemy.ability=None;
    b.player.held_item=None;b.enemy.held_item=None;b.box_entry=Some(23);b.foe_box_entry=Some(23);
    b.script=vec![Step::FinishSingleTurn];b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};b
}
#[test]
fn live_residual_print_wait_status_bar_datahp_ack_matches_raw_c_bar() {
    let d=Pokedex::load();let c=TypeChart::load();let idle=InputState::new();let mut press=InputState::new();press.press(GbButton::A);
    let rows:Vec<Vec<i32>>=include_str!("../../../tests/fixtures/status_residual_bar_original.csv").lines().map(|l|l.split(',').map(|v|v.parse().unwrap()).collect()).collect();
    for player in [true,false] {for status in [StatusCondition::Poison,StatusCondition::Burn] {for guard in 0..3 {for speed in [0,2] {for case in 0..10 {
        let sample:Vec<_>=rows.iter().filter(|v|v[0]==case).collect();let max=sample[0][1] as u16;let start=sample[0][2] as u16;let target=sample[0][3] as u16;
        let mut b=board(&d);b.set_text_speed(speed);
        if player {b.player.hp=start;b.player.max_hp=max;b.player_status=status;b.player_taunted=3;b.bide_phase=1;b.bide_stored=23;b.player_took_phys=7;b.player_took_special=9;}
        else {b.enemy.hp=start;b.enemy.max_hp=max;b.enemy_status=status;b.enemy_taunted=3;b.enemy_bide_phase=1;b.enemy_bide_stored=23;b.enemy_took_phys=7;b.enemy_took_special=9;}
        if guard==1 {if player {b.player_sub=31;}else {b.enemy_sub=31;}}
        if guard==2 {if player {b.invuln_lock=Some("FLY".into());b.invuln_phase=0;}else {b.enemy_chargeup=Some("FLY".into());}}
        let turn=b.battle_turn;let exp=b.debug_party_exp(0);
        for _ in 0..300 {if b.single_residual.is_some() {break;}b.update(&d,&c,&idle);}
        assert!(b.single_residual.is_some());let mut phases=[false;7];let mut status_frames=0;let mut wait_frames=0;
        while b.single_residual.unwrap().phase<4 {
            let p=b.single_residual.unwrap();phases[p.phase as usize]=true;
            assert_eq!(if player {b.player.hp}else {b.enemy.hp},start);
            assert_eq!(if player {b.player_taunted}else {b.enemy_taunted},3,"later table timer not evaluated");
            assert_eq!(b.battle_turn,turn);assert_eq!(b.debug_party_exp(0),exp);assert!(b.single_faint.is_none());assert!(!b.message_waits_for_a());
            if p.phase==1 {wait_frames+=1;}
            if p.phase==2 {status_frames+=1;let anim=b.move_anim.as_ref().unwrap();if anim.frame==0 {assert_eq!(anim.script_label(),if status==StatusCondition::Burn {"Status_Burn"}else {"Status_Poison"});}}
            b.update(&d,&c,&press);
        }
        assert_eq!(wait_frames,B_WAIT_TIME_LONG-1,"A cannot skip waitmessage");assert_eq!(status_frames>0,guard==0);
        assert!(b.hp_anim.is_some());
        for v in sample {
            assert_eq!(if player {b.player.hp}else {b.enemy.hp},start);b.update(&d,&c,&idle);
            if v[5]==-1 {assert!(b.hp_anim.is_none());assert_eq!(b.single_residual.unwrap().phase,5);assert_eq!(b.hp_show[usize::from(!player)],Some(target));}
            else {let bar=&b.hp_native.as_ref().unwrap().1;assert_eq!(bar.current,v[6]);assert_eq!(i32::from(bar.shown),v[7]);assert_eq!(i32::from(bar.pixels()),v[8]);assert_eq!(b.single_residual.unwrap().phase,4);}
            assert_eq!(if player {b.player.hp}else {b.enemy.hp},start,"terminal callback still holds model HP");
        }
        if player {assert_eq!(b.low_hp_song,firered_data::battle::hp_bar_level(start,max)==firered_data::battle::HpBarLevel::Red,"bar terminal still uses old party HP for audio");}
        b.update(&d,&c,&idle);assert_eq!(b.single_residual.unwrap().phase,6);assert_eq!(if player {b.player.hp}else {b.enemy.hp},target);
        if player {assert_eq!(b.low_hp_song,firered_data::battle::hp_bar_level(target,max)==firered_data::battle::HpBarLevel::Red,"datahp callback must refresh audio before acknowledgement");assert_eq!(b.party[0].hp,target);assert_eq!((b.bide_stored,b.player_took_phys,b.player_took_special),(23,7,9));}
        else {assert_eq!((b.enemy_bide_stored,b.enemy_took_phys,b.enemy_took_special),(23,7,9));}
        assert_eq!(if player {b.player_sub}else {b.enemy_sub},if guard==1 {31}else {0});assert!(b.single_faint.is_none());
        b.update(&d,&c,&idle);assert!(b.single_residual.is_none());assert!(matches!(b.script.get(b.script_pos),Some(Step::TrySingleResidualFaint {..})));
        b.update(&d,&c,&idle);assert_eq!(b.single_faint.is_some(),target==0);
    }}}}}
}
#[test]
fn terminal_poison_faint_stops_opponents_residual_and_future_timers() {
    let d=Pokedex::load();let c=TypeChart::load();let idle=InputState::new();let mut b=board(&d);
    b.player.hp=1;b.player_status=StatusCondition::Poison;b.enemy_status=StatusCondition::Poison;b.enemy_toxic_turns=3;b.enemy_taunted=3;
    let exp=b.debug_party_exp(0);
    for _ in 0..2500 {if b.outcome.is_some() {break;}b.update(&d,&c,&idle);}
    assert!(b.outcome==Some(BattleOutcome::Lost));
    assert_eq!(b.enemy.hp,180);assert_eq!(b.enemy_toxic_turns,3);assert_eq!(b.enemy_taunted,3);assert_eq!(b.debug_party_exp(0),exp);
    assert!(!b.script.iter().any(|s|matches!(s,Step::ArmSingleResidual {is_player:false,..})));
}
