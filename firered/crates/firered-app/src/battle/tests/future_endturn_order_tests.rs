use super::*;
fn board(d:&Pokedex,player:bool,name:&str,seed:u32)->Battle {
    let mut b=Battle::new(d,vec![Mon::new(d,"CHARIZARD",30,&["SPLASH"])],"PIDGEY",30,seed);
    b.player.ability=None;b.enemy.ability=None;b.player.held_item=None;b.enemy.held_item=None;
    b.player.speed=999;b.enemy.speed=1;
    b.player.max_hp=160;b.enemy.max_hp=160;b.player.hp=160;b.enemy.hp=160;
    b.future_shot=Some(FutureShot {attacker_is_player:!player,turns:1,damage:9,move_name:name.into()});
    b
}
fn arm(b:&mut Battle) {b.script=vec![Step::FinishSingleTurn];b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};}
fn tick(b:&mut Battle,d:&Pokedex,c:&TypeChart) {
    let mut input=InputState::new();input.press(GbButton::A);b.update(d,c,&input);
}
#[test]
fn future_attack_waits_for_ingrain_before_testing_hp_or_rolling_damage() {
    let d=Pokedex::load();let c=TypeChart::load();
    for player in [false,true] {for name in ["FUTURE_SIGHT","DOOM_DESIRE"] {for seed in 1..=8 {
        let mut b=board(&d,player,name,seed);
        if player {b.player.hp=1;b.player_ingrain=true;b.party[0].hp=1;}else {b.enemy.hp=1;b.enemy_ingrain=true;}
        arm(&mut b);let mut heal_seen=false;let mut landing_seen=false;let mut missed=false;
        for _ in 0..2400 {
            tick(&mut b,&d,&c);
            if b.single_endturn_heal.is_some() {
                heal_seen=true;
                assert_eq!(b.future_shot.as_ref().unwrap().turns,1,"future pass cannot overtake healing controller");
            }
            if b.message.first().is_some_and(|s|s.contains("took the")) {
                assert!(heal_seen,"Ingrain must finish before delayed-attack caption");landing_seen=true;
            }
            missed |= b.message.iter().any(|s|s=="attack missed!" || s=="But it failed!");
            if matches!(b.phase,BattlePhase::Menu) {break;}
        }
        assert!(matches!(b.phase,BattlePhase::Menu),"bounded turn");assert!(landing_seen);
        let hp=if player {b.player.hp}else {b.enemy.hp};
        if missed {assert_eq!(hp,11,"miss retains completed root heal");}
        else {assert!((2..=4).contains(&hp),"1 + 10 root heal - 7..9 future damage: {hp}");}
        assert!(b.future_shot.is_none());assert!(!b.script.iter().any(|s|matches!(s,Step::Faint {..})));
    }}}
}
#[test]
fn residual_team_exhaustion_ends_before_future_attack_pass() {
    let d=Pokedex::load();let c=TypeChart::load();
    for player in [false,true] {
        let mut b=board(&d,player,"FUTURE_SIGHT",7);
        if player {b.player.hp=1;b.player_status=StatusCondition::Poison;b.party[0].hp=1;}else {b.enemy.hp=1;b.enemy_status=StatusCondition::Poison;}
        arm(&mut b);let mut ended=false;
        for _ in 0..2400 {
            tick(&mut b,&d,&c);
            assert!(!b.message.first().is_some_and(|s|s.contains("took the")),"no blast after battle-ending poison");
            if b.script.iter().any(|s|matches!(s,Step::End(_))) {ended=true;break;}
        }
        assert!(ended);assert_eq!(b.future_shot.as_ref().unwrap().turns,1);
        assert!(b.script.iter().any(|s|matches!(s,Step::End(o) if *o==if player {BattleOutcome::Lost}else {BattleOutcome::Won})));
    }
}
#[test]
fn future_attack_pass_precedes_perish_song_countdown() {
    let d=Pokedex::load();let c=TypeChart::load();
    let mut b=board(&d,true,"FUTURE_SIGHT",7);
    b.player_perish=2;b.enemy_perish=2;arm(&mut b);let mut landing_seen=false;
    for _ in 0..2400 {
        tick(&mut b,&d,&c);
        if b.message.first().is_some_and(|s|s.contains("took the")) {
            landing_seen=true;assert_eq!((b.player_perish,b.enemy_perish),(2,2));
        }
        if matches!(b.phase,BattlePhase::Menu) {break;}
    }
    assert!(landing_seen);assert!(matches!(b.phase,BattlePhase::Menu));
    assert_eq!((b.player_perish,b.enemy_perish),(1,1));
}
