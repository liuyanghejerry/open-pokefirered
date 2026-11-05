use super::*;
fn board()->(Pokedex,TypeChart,DoubleBattle) {
    let d=Pokedex::load();let c=TypeChart::load();let mons:Vec<_>=["CHARIZARD","ODDISH","PIDGEY","RATTATA"].into_iter().map(|s|Mon::new(&d,s,30,&["SPLASH"])).collect();
    let mut b=DoubleBattle::new_trainer(&d,&mons[..2],"YOUNG_COUPLE_GIA_JES","GIA & JES",20,mons[2..].to_vec(),7);
    for _ in 0..3000 {if matches!(b.phase,DPhase::Choose {..}) {break;}let mut i=InputState::new();i.press(GbButton::A);b.update_ui(&d,&c,&i);}
    assert!(matches!(b.phase,DPhase::Choose {..}));(d,c,b)
}
fn start(b:&mut DoubleBattle,d:&Pokedex,c:&TypeChart) {let mut i=InputState::new();i.press(GbButton::Start);b.update_ui(d,c,&i);}
#[test]
fn start_action_menu_toggle_matches_original_and_does_not_spend_a_turn() {
    let (d,c,mut b)=board();let hp=[b.player[0].mon.hp,b.player[1].mon.hp,b.enemy[0].mon.hp,b.enemy[1].mon.hp];
    for line in include_str!("../../../tests/fixtures/double_hp_toggle_original.csv").lines().skip(1) {
        let v:Vec<u8>=line.split(',').map(|n|n.parse().unwrap()).collect();if v[0]==0 || v[1]==2 {continue;}
        b.hp_numbers_no_bars=[v[2]&1!=0,v[2]&2!=0];b.box_entry_t=match v[1] {1=>22,3=>BOX_ENTRY_FRAMES,_=>0};b.action_list=true;b.pending_sfx.clear();let rng=(b.rng.state(),b.rng.calls());start(&mut b,&d,&c);
        assert_eq!(u8::from(b.hp_numbers_no_bars[0])|(u8::from(b.hp_numbers_no_bars[1])<<1),v[3]);
        assert!(matches!(b.phase,DPhase::Choose {slot:0}));assert!(b.pending.iter().all(Option::is_none));assert!(b.pending_sfx.is_empty());assert_eq!((b.rng.state(),b.rng.calls()),rng);
        assert_eq!([b.player[0].mon.hp,b.player[1].mon.hp,b.enemy[0].mon.hp,b.enemy[1].mon.hp],hp);
    }
    b.box_entry_t=BOX_ENTRY_FRAMES;b.hp_numbers_no_bars=[false;2];b.action_list=false;start(&mut b,&d,&c);assert_eq!(b.hp_numbers_no_bars,[false;2],"move menu START does not toggle");
    b.action_list=true;let mut i=InputState::new();i.press(GbButton::A);i.press(GbButton::Start);b.update_ui(&d,&c,&i);assert!(!b.action_list);assert_eq!(b.hp_numbers_no_bars,[false;2],"A precedes START");
}
#[test]
fn numeric_mode_uses_original_bold_digits_preserves_status_and_restores_whole_frame() {
    let (_,_,mut b)=board();b.player[0].status=StatusCondition::Poison;b.player[1].status=StatusCondition::Freeze;
    fn render(b:&DoubleBattle,name:&str)->FrameBuffer {
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);b.draw(&mut fb);
        if let Ok(dir)=std::env::var("FIRERED_DOUBLE_HP_FRAMES") {let p=std::path::Path::new(&dir);std::fs::create_dir_all(p).unwrap();fb.save_png(&p.join(format!("{name}.png"))).unwrap();}fb
    }
    let bars=render(&b,"bars-with-status");b.hp_numbers_no_bars=[true;2];assert_eq!(b.hp_numbers_no_bars,[true;2]);let numbers=render(&b,"numbers-with-status");
    // Enemy panels are excluded by the native swap's side guard.
    for y in 0..60 {for x in 0..128 {assert_eq!(numbers.get_pixel(x,y),bars.get_pixel(x,y),"enemy boxes retain bars");}}
    // Status tile rows stay to the left of numeric tiles 1..7.
    for center in [firered_data::battle_bg::HEALTHBOX_CENTERS_DOUBLES[0],firered_data::battle_bg::HEALTHBOX_CENTERS_DOUBLES[2]] {
        let (x,y)=firered_data::battle_bg::healthbox_origin(center);
        for py in 0..8 {for px in 0..24 {assert_eq!(numbers.get_pixel((x+16+px) as u32,(y+16+py) as u32),bars.get_pixel((x+16+px) as u32,(y+16+py) as u32));}}
    }
    b.hp_numbers_no_bars=[false;2];assert_eq!(b.hp_numbers_no_bars,[false;2]);let restored=render(&b,"bars-restored");
    for y in 0..160 {for x in 0..240 {assert_eq!(restored.get_pixel(x,y),bars.get_pixel(x,y),"original frame restored after toggle");}}
}
