use super::*;
#[test]
fn future_accuracy_original_c_gates_ratios_modifiers_and_rolls_for_both_sides() {
    let d=Pokedex::load();let mut b=Battle::new(&d,vec![Mon::new(&d,"CHARIZARD",30,&["SPLASH"])],"PIDGEY",30,7);let mut rows=0;
    for l in include_str!("../../../tests/fixtures/future_accuracy_original.csv").lines().skip(1) {
        let v:Vec<i16>=l.split(',').map(|n|n.parse().unwrap()).collect();rows+=1;
        for attacker in [false,true] {
            b.player.ability=None;b.enemy.ability=None;b.player.held_item=None;b.enemy.held_item=None;
            b.player_lock_enemy=if attacker {v[8] as u8}else {0};b.enemy_lock_player=if attacker {0}else {v[8] as u8};
            b.player_foresight=!attacker && v[3]!=0;b.enemy_foresight=attacker && v[3]!=0;
            b.invuln_lock=None;b.invuln_phase=2;b.enemy_chargeup=None;
            let semi=match v[9] {1=>Some("FLY"),2=>Some("DIG"),3=>Some("DIVE"),4=>Some("BOUNCE"),_=>None};
            if attacker {b.enemy_chargeup=semi.map(str::to_string);b.player_stages.accuracy=v[1] as i8;b.enemy_stages.evasion=v[2] as i8;}
            else {b.invuln_lock=semi.map(str::to_string);b.invuln_phase=0;b.enemy_stages.accuracy=v[1] as i8;b.player_stages.evasion=v[2] as i8;}
            let (a,t)=if attacker {(&mut b.player,&mut b.enemy)}else {(&mut b.enemy,&mut b.player)};
            a.ability=match v[4] {1=>Some("COMPOUND_EYES".into()),2=>Some("HUSTLE".into()),_=>None};t.ability=if v[5]!=0 {Some("SAND_VEIL".into())}else {None};
            t.held_item=match v[7] {1=>Some("BRIGHT_POWDER".into()),2=>Some("LAX_INCENSE".into()),_=>None};b.weather=if v[6]==1 {3}else {0};
            let name=if v[0]==0 {"FUTURE_SIGHT"}else {"DOOM_DESIRE"};
            let gate=b.future_accuracy_gate(&d,attacker,name);
            let hit=match gate {FutureAccuracyGate::Hit=>true,FutureAccuracyGate::Miss=>false,FutureAccuracyGate::Roll(calc)=>v[10] as u32+1<=calc};
            assert_eq!(hit,v[11]!=0,"{v:?} attacker {attacker} gate {gate:?}");assert_eq!(matches!(gate,FutureAccuracyGate::Roll(_)),v[12]!=0,"RNG bypass {v:?}");
        }
    }
    assert_eq!(rows,51840);
}
#[test]
fn future_accuracy_uses_actual_rng_once_or_bypasses_it_and_cloud_nine_suppresses_sand_veil() {
    let d=Pokedex::load();let mut b=Battle::new(&d,vec![Mon::new(&d,"CHARIZARD",30,&["SPLASH"])],"PIDGEY",30,7);
    b.player.ability=Some("CLOUD_NINE".into());b.enemy.ability=Some("SAND_VEIL".into());b.weather=3;
    assert_eq!(b.future_accuracy_gate(&d,true,"FUTURE_SIGHT"),FutureAccuracyGate::Roll(90));
    b.player.ability=None;assert_eq!(b.future_accuracy_gate(&d,true,"FUTURE_SIGHT"),FutureAccuracyGate::Roll(72));
    b.enemy_chargeup=Some("FLY".into());let before=(b.rng.state(),b.rng.calls());assert!(!b.future_accuracy_hits(&d,true,"FUTURE_SIGHT"));assert_eq!((b.rng.state(),b.rng.calls()),before);
    b.player_lock_enemy=1;assert!(b.future_accuracy_hits(&d,true,"FUTURE_SIGHT"));assert_eq!((b.rng.state(),b.rng.calls()),before);assert_eq!(b.player_lock_enemy,1,"does not consume mark");
    b.enemy_chargeup=None;b.player_lock_enemy=0;let mut expected=b.rng.clone();let roll=expected.next(100)+1;
    assert_eq!(b.future_accuracy_hits(&d,true,"FUTURE_SIGHT"),roll<=72);assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()));
}
#[test]
fn actual_endturn_clears_protect_and_endure_before_delayed_attack() {
    let d=Pokedex::load();let c=TypeChart::load();
    for player in [false,true] {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"CHARIZARD",30,&["SPLASH"])],"PIDGEY",30,7);b.grants_exp=false;b.player.ability=None;b.enemy.ability=None;
        b.player_protect=true;b.enemy_protect=true;b.player_endure=true;b.enemy_endure=true;
        if player {b.player.hp=1;b.party[0].hp=1;b.enemy_stages.accuracy=6;b.player_stages.evasion=-6;}else {b.enemy.hp=1;b.player_stages.accuracy=6;b.enemy_stages.evasion=-6;}
        b.future_shot=Some(FutureShot {attacker_is_player:!player,turns:1,damage:9,move_name:"FUTURE_SIGHT".into()});
        b.script=vec![Step::FinishSingleTurn];b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};
        let mut i=InputState::new();i.press(GbButton::A);b.update(&d,&c,&i);
        assert!(!b.player_protect && !b.enemy_protect && !b.player_endure && !b.enemy_endure);
        let mut landed=false;
        for _ in 0..2400 {
            b.update(&d,&c,&i);
            assert!(!b.message.iter().any(|s|s.ends_with("ENDURED")),"action-only shield cannot save from end-turn blast");
            if b.single_future_attack.as_ref().is_some_and(|p|p.phase==10) {landed=true;assert_eq!(if player {b.player.hp}else {b.enemy.hp},0);break;}
        }
        assert!(landed);
    }
}
