//! Entry regression tests.

use super::*;

#[test]
fn double_fake_out_entry_window_expires_even_without_moving() {
    let d=dex();let c=chart();let mut b=setup();
    for x in b.player.iter_mut().chain(b.enemy.iter_mut()) {x.mon.moves=vec![("SPLASH".into(),20)];x.mon.ability=None;}
    b.player[0].status=StatusCondition::Sleep(4);
    for remaining in [1,0] {
        b.phase=DPhase::Choose {slot:0};b.messages.clear();
        b.choose_action(&d,&c,0,"SPLASH",0);b.choose_action(&d,&c,1,"SPLASH",0);
        for x in b.player.iter().chain(b.enemy.iter()) {assert_eq!(x.first_turn,remaining);}
    }
    let mon=b.player[0].mon.clone();b.player[0]=DoubleBattler::switch_in(mon);
    assert_eq!(b.player[0].first_turn,2);
    b.phase=DPhase::Choose {slot:0};b.messages.clear();
    b.choose_action(&d,&c,0,"SPLASH",0);b.choose_action(&d,&c,1,"SPLASH",0);
    assert_eq!(b.player[0].first_turn,1);assert_eq!(b.player[1].first_turn,0);
    // Exercise the actual manual-switch turn, then its first move turn.
    let mut reserve=b.player[0].mon.clone();reserve.status=None;
    reserve.moves=vec![("FAKE_OUT".into(),10)];b.player_party.push(reserve);
    for x in b.player.iter_mut().chain(b.enemy.iter_mut()) {x.mon.hp=5000;x.mon.max_hp=5000;}
    b.phase=DPhase::Choose {slot:0};b.messages.clear();
    b.choose_switch(&d,&c,0,2);b.choose_action(&d,&c,1,"SPLASH",0);
    assert_eq!(b.slot_party_index[0],2);assert_eq!(b.player[0].first_turn,2);
    for remaining in [1,0] {
        b.phase=DPhase::Choose {slot:0};b.messages.clear();let hp=b.enemy[0].mon.hp;
        b.choose_action(&d,&c,0,"FAKE_OUT",0);b.choose_action(&d,&c,1,"SPLASH",0);
        assert_eq!(b.player[0].first_turn,remaining);
        assert_eq!(b.messages.iter().any(|m|m=="But it failed!"),remaining==0);
        if remaining==1 {assert!(b.enemy[0].mon.hp<hp);} else {assert_eq!(b.enemy[0].mon.hp,hp);}
    }
}

/// DRIZZLE / SAND_STREAM / DROUGHT fill the field for all four battlers
/// (battle_util.c:1748-1774) and never time out.
#[test]
fn map_weather_precedes_double_entry_abilities() {
    let d=dex();
    let mut player=vec![Mon::new(&d,"SQUIRTLE",30,&["TACKLE"]);2];
    let mut enemy=vec![Mon::new(&d,"MEOWTH",30,&["TACKLE"]);2];
    for m in player.iter_mut().chain(enemy.iter_mut()) {m.ability=None;}
    let make=|p:&[Mon]| DoubleBattle::new_trainer_with_weather(&d,p,"MAP_TEST","Test",0,enemy.clone(),42,1);
    let b=make(&player);
    assert_eq!(b.weather,1);assert_eq!(b.weather_turns,0);assert!(b.weather_permanent);
    assert!(b.messages.iter().any(|m|m=="Rain continues to fall."));
    player[0].ability=Some("DROUGHT".into());
    assert_eq!(make(&player).weather,2);
    player[1].ability=Some("CLOUD_NINE".into());
    assert_eq!(make(&player).eff_weather(),0);
}

#[test]
fn entry_weather_reaches_doubles() {
    let d = dex();
    let c = chart();
    let weather = |ability: Option<&str>| -> (u8, bool, bool) {
        let mut p0 = battler(&d, "POLIWAG", 30, &["TACKLE"], 100);
        p0.ability = ability.map(String::from);
        let player = vec![p0, battler(&d, "SQUIRTLE", 30, &["TACKLE"], 90)];
        let enemy = vec![
            battler(&d, "MEOWTH", 24, &["TACKLE"], 10),
            battler(&d, "RATTATA", 24, &["TACKLE"], 20),
        ];
        let mut b=DoubleBattle::new_trainer(&d,&player,"TEST","TEST",0,enemy,42);
        let announced = b.messages.iter().any(|m| {
            m.contains("made it rain")
                || m.contains("intensified the sun")
                || m.contains("whipped up a sandstorm")
        });
        settle_intro(&mut b,&d,&c);assert!(b.messages.is_empty());
        (b.weather, b.weather_permanent, announced)
    };
    assert_eq!(weather(None), (0, false, false), "control: clear sky");
    assert_eq!(weather(Some("DRIZZLE")), (1, true, true), "DRIZZLE rains");
    assert_eq!(weather(Some("SAND_STREAM")), (3, true, true), "SAND STREAM");
    assert_eq!(weather(Some("DROUGHT")), (2, true, true), "DROUGHT");
}
