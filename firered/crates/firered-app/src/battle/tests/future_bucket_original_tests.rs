use super::*;
fn board(d:&Pokedex)->Battle {
    let mut b=Battle::new(d,vec![Mon::new(d,"CHARIZARD",30,&["SPLASH"])],"PIDGEY",30,7);b.grants_exp=false;
    b.player.held_item=None;b.enemy.held_item=None;b.player.ability=None;b.enemy.ability=None;
    b.player_took_phys=7;b.enemy_took_phys=7;b.player_took_special=9;b.enemy_took_special=9;b.bide_stored=23;b.enemy_bide_stored=23;b
}
#[test]
fn original_future_datahp_records_actual_body_loss_in_physical_bucket_only() {
    let d=Pokedex::load();let mut count=0;
    for line in include_str!("../../../tests/fixtures/future_buckets_original.csv").lines().skip(1) {
        let v:Vec<u16>=line.split(',').map(|n|n.parse().unwrap()).collect();count+=1;
        for player in [false,true] {
            let mut b=board(&d);
            if player {b.player.hp=v[0];b.party[0].hp=v[0];b.player_sub=v[1];}else {b.enemy.hp=v[0];b.enemy_sub=v[1];}
            let broke=b.write_future_attack_hp(player,v[2]);
            assert_eq!(if player {b.player.hp}else {b.enemy.hp},v[3]);assert_eq!(if player {b.player_sub}else {b.enemy_sub},v[4]);
            assert_eq!(if player {b.bide_stored}else {b.enemy_bide_stored},u32::from(v[5]));assert_eq!(broke,v[8]!=0);
            assert_eq!(if player {b.player_took_phys}else {b.enemy_took_phys},v[10]);assert_eq!(if player {b.player_took_special}else {b.enemy_took_special},v[11]);
            if player {assert_eq!(b.party[0].hp,v[3]);}
        }
    }
    assert_eq!(count,120);
}
#[test]
fn live_future_buckets_wait_for_datahp_for_both_moves_and_substitute_states() {
    let d=Pokedex::load();let c=TypeChart::load();
    for player in [false,true] {for name in ["FUTURE_SIGHT","DOOM_DESIRE"] {for sub in [0,7] {
        let mut b=board(&d);b.player.hp=180;b.player.max_hp=180;b.enemy.hp=180;b.enemy.max_hp=180;b.party[0].hp=180;
        if player {b.player_sub=sub;b.enemy_stages.accuracy=6;b.player_stages.evasion=-6;}else {b.enemy_sub=sub;b.player_stages.accuracy=6;b.enemy_stages.evasion=-6;}
        b.script=vec![Step::ArmSingleFutureAttack(FutureShot {attacker_is_player:!player,turns:0,damage:9,move_name:name.into()})];b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};b.apply_step_text();
        let mut data_written=false;
        for _ in 0..2000 {
            let mut input=InputState::new();input.press(GbButton::A);b.update(&d,&c,&input);
            let p=b.single_future_attack.as_ref().unwrap();assert_eq!((b.bide_stored,b.enemy_bide_stored),(23,23));
            if p.phase==10 {
                data_written=true;let dealt=180-(if player {b.player.hp}else {b.enemy.hp});
                assert_eq!(if player {b.player_took_phys}else {b.enemy_took_phys},if sub==0 {dealt}else {7});
                assert_eq!(if player {b.player_took_special}else {b.enemy_took_special},9);break;
            }
            assert_eq!((b.player_took_phys,b.enemy_took_phys,b.player_took_special,b.enemy_took_special),(7,7,9,9),"movie/blink/bar cannot write damage bucket early");
        }
        assert!(data_written);
    }}}
}
