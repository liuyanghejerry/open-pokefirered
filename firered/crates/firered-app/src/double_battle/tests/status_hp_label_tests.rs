use super::*;
#[test]
fn doubles_all_four_status_labels_replace_hp_and_cure_restores_frame() {
    let d=Pokedex::load();let mons:Vec<_>=["CHARIZARD","ODDISH","PIDGEY","RATTATA"].into_iter().map(|s|Mon::new(&d,s,30,&["SPLASH"])).collect();
    let mut b=DoubleBattle::new_trainer(&d,&mons[..2],"YOUNG_COUPLE_GIA_JES","GIA & JES",20,mons[2..].to_vec(),7);
    let chart=TypeChart::load();for _ in 0..3000 {if matches!(b.phase,DPhase::Choose {..}) {break;}let mut i=InputState::new();i.press(GbButton::A);b.update_ui(&d,&chart,&i);}
    assert!(matches!(b.phase,DPhase::Choose {..}));
    fn render(b:&DoubleBattle,name:&str)->FrameBuffer {
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);b.draw(&mut fb);
        if let Ok(dir)=std::env::var("FIRERED_STATUS_LABEL_FRAMES") {let path=std::path::Path::new(&dir);std::fs::create_dir_all(path).unwrap();fb.save_png(&path.join(format!("{name}.png"))).unwrap();}fb
    }
    let clear=render(&b,"double-clear");for s in 0..2 {b.player[s].status=StatusCondition::Poison;b.enemy[s].status=StatusCondition::Poison;}let poisoned=render(&b,"double-poisoned");
    let border=firered_data::battle_bg::element("hp_bar_left_border").unwrap();let tile=border.tile(0);
    for (side,slot) in [(Side::Player,0),(Side::Player,1),(Side::Enemy,0),(Side::Enemy,1)] {
        let center=firered_data::battle_bg::HEALTHBOX_CENTERS_DOUBLES[slot*2+usize::from(side==Side::Enemy)];
        let (ox,oy)=firered_data::battle_bg::healthbox_origin(center);let x=ox+b.box_slide_dx(battler_index(side,slot),side==Side::Enemy)+if side==Side::Player {40}else {32};let y=oy+16+if side==Side::Player && b.bouncing_slot()==Some(slot) {b.bounce_off(false)}else {0};
        for py in 0..8 {for px in 0..8 {let k=(py*8+px)*4;if tile[k+3]!=0 {assert_eq!(poisoned.get_pixel((x+px as i32) as u32,(y+py as i32) as u32),Some(Rgba::new(tile[k],tile[k+1],tile[k+2],tile[k+3])),"four-battler left border {side:?} slot{slot}");}}}
    }
    b.player[0].status=StatusCondition::Sleep(3);b.player[1].status=StatusCondition::Freeze;b.enemy[0].status=StatusCondition::Burn;b.enemy[1].status=StatusCondition::Paralysis;render(&b,"double-mixed");
    for s in 0..2 {b.player[s].status=StatusCondition::None;b.enemy[s].status=StatusCondition::None;}let restored=render(&b,"double-restored");
    for y in 0..160 {for x in 0..240 {assert_eq!(restored.get_pixel(x,y),clear.get_pixel(x,y),"double cure restores frame pixel{x},{y}");}}
}
