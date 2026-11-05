use super::*;
fn tick(b:&mut DoubleBattle,d:&Pokedex,c:&TypeChart) {let mut i=InputState::new();i.press(GbButton::A);b.update_ui(d,c,&i);}
fn until(b:&mut DoubleBattle,d:&Pokedex,c:&TypeChart,phase:DoubleStrikePhase) {
    for _ in 0..3000 {if b.live_strike.as_ref().is_some_and(|p|p.phase==phase) {return;}tick(b,d,c);}
    panic!("numeric live phase {phase:?} not reached");
}
fn board(d:&Pokedex,c:&TypeChart)->DoubleBattle {
    let mut mons:Vec<_>=[400,200,300,100].into_iter().map(|speed|{let mut m=Mon::new(d,"PORYGON",30,&["SPLASH"]);m.speed=speed;m.ability=None;m}).collect();mons[0].moves=vec![("SEISMIC_TOSS".into(),20)];
    let mut rng=EncounterRng::from_native_state(1);let mut b=DoubleBattle::new_trainer_shared(d,&mons[..2],"TEST","TEST",0,mons[2..].to_vec(),&mut rng);
    for _ in 0..3000 {if matches!(b.phase,DPhase::Choose {..}) {break;}tick(&mut b,d,c);}
    assert!(matches!(b.phase,DPhase::Choose {..}));let mut input=InputState::new();input.press(GbButton::Start);b.update_ui(d,c,&input);assert_eq!(b.hp_numbers_no_bars,[true;2]);b
}
fn render(b:&DoubleBattle)->FrameBuffer {let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);b.draw(&mut fb);fb}
fn check_numbers(b:&mut DoubleBattle,slot:usize,shown:u16,name:Option<&str>) {
    let actual=render(b);let hp=b.player[slot].mon.hp;let page=b.live_strike.take();b.player[slot].mon.hp=shown;let expected=render(b);b.player[slot].mon.hp=hp;b.live_strike=page;
    let (x,y)=firered_data::battle_bg::healthbox_origin(firered_data::battle_bg::HEALTHBOX_CENTERS_DOUBLES[slot*2]);
    for py in 0..8 {for px in 0..56 {assert_eq!(actual.get_pixel((x+40+px) as u32,(y+16+py) as u32),expected.get_pixel((x+40+px) as u32,(y+16+py) as u32),"actual numeric controller x{px} y{py} shown{shown}");}}
    if let (Some(name),Ok(dir))=(name,std::env::var("FIRERED_NUMERIC_LIVE_FRAMES")) {let p=std::path::Path::new(&dir);std::fs::create_dir_all(p).unwrap();actual.save_png(&p.join(format!("{name}.png"))).unwrap();}
}
fn oracle(case:i32)->Vec<Vec<i32>> {include_str!("../../../tests/fixtures/double_hp_numeric_live_original.csv").lines().map(|l|l.split(',').map(|n|n.parse().unwrap()).collect::<Vec<_>>()).filter(|v|v[0]==case).collect()}
#[test]
fn player_numeric_damage_tracks_original_callbacks_while_true_hp_waits_for_datahp() {
    let d=Pokedex::load();let c=TypeChart::load();
    for (case,max) in [(0,47),(1,180)] {
        let mut b=board(&d,&c);b.player[1].mon.max_hp=max;b.player[1].mon.hp=max;
        b.choose_action_at(&d,&c,0,"SEISMIC_TOSS",Side::Player,1);b.choose_action_at(&d,&c,1,"SPLASH",Side::Enemy,0);
        until(&mut b,&d,&c,DoubleStrikePhase::Healthbar);assert_eq!(b.player[1].mon.hp,max);
        for v in oracle(case) {
            tick(&mut b,&d,&c);let bar=b.live_strike.as_ref().unwrap().hp_bar.as_ref().unwrap();
            assert_eq!(bar.current,v[6]);assert_eq!(i32::from(bar.shown),v[7]);assert_eq!(bar.pixels(),v[8] as u16);assert_eq!(b.player[1].mon.hp,max,"datahp is not early");
            let capture=if case==1 && v[4]==15 {Some("damage-mid-old-model")}else if case==1 && v[5]==-1 {Some("damage-terminal-before-write")}else {None};check_numbers(&mut b,1,v[7] as u16,capture);
        }
        assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::DataHp);tick(&mut b,&d,&c);assert_eq!(b.player[1].mon.hp,max-30);
        check_numbers(&mut b,1,max-30,if case==1 {Some("damage-after-datahp")}else {None});
    }
}
#[test]
fn player_numeric_shell_bell_heal_tracks_original_callbacks_and_held_model_endpoint() {
    let d=Pokedex::load();let c=TypeChart::load();
    for (case,max,hp) in [(2,47,20),(3,180,100)] {
        let mut b=board(&d,&c);b.player[0].mon.max_hp=max;b.player[0].mon.hp=hp;b.player[0].mon.held_item=Some("SHELL_BELL".into());b.enemy[0].mon.hp=500;b.enemy[0].mon.max_hp=500;
        b.choose_action_at(&d,&c,0,"SEISMIC_TOSS",Side::Enemy,0);b.choose_action_at(&d,&c,1,"SPLASH",Side::Enemy,1);
        until(&mut b,&d,&c,DoubleStrikePhase::PostHpBar);let plan=b.live_strike.as_ref().unwrap().hp_effect.as_ref().unwrap();assert_eq!(plan.actor,0);assert_eq!((plan.start,plan.target),(hp,hp+3));
        for v in oracle(case) {
            tick(&mut b,&d,&c);let bar=b.live_strike.as_ref().unwrap().post_hp_bar.as_ref().unwrap();
            assert_eq!(bar.current,v[6]);assert_eq!(i32::from(bar.shown),v[7]);assert_eq!(b.player[0].mon.hp,hp);
            let capture=if case==3 && v[4]==1 {Some("heal-mid-old-model")}else if case==3 && v[5]==-1 {Some("heal-terminal-before-write")}else {None};check_numbers(&mut b,0,v[7] as u16,capture);
        }
        assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::PostHpData);tick(&mut b,&d,&c);assert_eq!(b.player[0].mon.hp,hp+3);
        check_numbers(&mut b,0,hp+3,if case==3 {Some("heal-after-datahp")}else {None});
    }
}
