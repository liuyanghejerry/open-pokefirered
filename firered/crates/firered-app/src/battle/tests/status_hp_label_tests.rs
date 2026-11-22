use super::*;
fn state(raw:i32)->StatusCondition {match raw {3=>StatusCondition::Sleep(3),8|128=>StatusCondition::Poison,16=>StatusCondition::Burn,32=>StatusCondition::Freeze,64=>StatusCondition::Paralysis,_=>StatusCondition::None}}
#[test]
fn status_hp_label_pixels_match_original_vram_copy_selection() {
    let mut count=0;
    for line in include_str!("../../../tests/fixtures/status_hp_label_original.csv").lines().skip(1) {
        let v:Vec<i32>=line.split(',').map(|s|s.parse().unwrap()).collect();let status=state(v[2]);let bg=Rgba::rgb(19,37,53);
        let mut actual=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(48,16),bg);
        let mut expected=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(48,16),bg);
        if healthbox_has_major_status(&status) {draw_status_badge(&mut actual,0,4,&status);draw_status_badge(&mut expected,0,4,&status);}
        draw_healthbar_label(&mut actual,16,4,(v[0]!=0 || v[1]!=0) && healthbox_has_major_status(&status),None,|c|c);
        for n in 0..2 {
            let (id,ordinal)=(v[3+n*2],v[4+n*2]);if id==0 {continue;}
            let element=firered_data::battle_bg::element(if id==1 {"hp_bar_hp_text"}else {assert_eq!(id,65);"hp_bar_left_border"}).unwrap();let tile=element.tile(ordinal as usize);
            for y in 0..8 {for x in 0..8 {let k=(y*8+x)*4;if tile[k+3]!=0 {expected.set_pixel((16+n*8+x) as u32,(4+y) as u32,Rgba::new(tile[k],tile[k+1],tile[k+2],tile[k+3]));}}}
        }
        for y in 0..16 {for x in 0..48 {assert_eq!(actual.get_pixel(x,y),expected.get_pixel(x,y),"native tile selection {v:?} pixel{x},{y}");}}
        count+=1;
    }
    assert_eq!(count,28);assert!(!healthbox_has_major_status(&StatusCondition::Confusion(3)),"volatile confusion has no major-status badge");
}
#[test]
fn single_foe_status_replaces_hp_label_and_cure_restores_complete_frame() {
    let d=Pokedex::load();let c=TypeChart::load();let mut b=Battle::new(&d,vec![Mon::new(&d,"CHARIZARD",30,&["SPLASH"])],"PIDGEY",30,7);
    for _ in 0..2000 {if matches!(b.phase,BattlePhase::Menu) {break;}let mut i=InputState::new();i.press(GbButton::A);b.update(&d,&c,&i);}
    assert!(matches!(b.phase,BattlePhase::Menu));b.phase=BattlePhase::Resolving {t:0};
    fn render(b:&mut Battle,name:&str)->FrameBuffer {
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);b.draw(&mut fb);
        if let Ok(dir)=std::env::var("FIRERED_STATUS_LABEL_FRAMES") {let path=std::path::Path::new(&dir);std::fs::create_dir_all(path).unwrap();fb.save_png(&path.join(format!("{name}.png"))).unwrap();}fb
    }
    let clear=render(&mut b,"single-clear");b.player_status=StatusCondition::Poison;b.enemy_status=StatusCondition::Poison;let poisoned=render(&mut b,"single-poisoned");
    let hp_text=firered_data::battle_bg::element("hp_bar_hp_text").unwrap();
    for n in 0..2 {let tile=hp_text.tile(n);for y in 0..8 {for x in 0..8 {if tile[(y*8+x)*4+3]!=0 {assert_eq!(poisoned.get_pixel((158+n*8+x) as u32,(89+y) as u32),clear.get_pixel((158+n*8+x) as u32,(89+y) as u32),"single player's opaque HP label pixels are retained");}}}}
    let border=firered_data::battle_bg::element("hp_bar_left_border").unwrap();let tile=border.tile(0);
    for y in 0..8 {for x in 0..8 {let k=(y*8+x)*4;if tile[k+3]!=0 {assert_eq!(poisoned.get_pixel((44+x) as u32,(30+y) as u32),Some(Rgba::new(tile[k],tile[k+1],tile[k+2],tile[k+3])));}}}
    b.player_status=StatusCondition::None;b.enemy_status=StatusCondition::None;let restored=render(&mut b,"single-restored");
    for y in 0..160 {for x in 0..240 {assert_eq!(restored.get_pixel(x,y),clear.get_pixel(x,y),"cure restores original frame pixel{x},{y}");}}

    // BPRE rival battle, first active frame of SNORE and REFRESH. The original
    // still displays PSN throughout the REFRESH animation. Hash the 24x8 OBJ
    // strip at its screen coordinates, including its transparent corners.
    b.bounce_t = None;
    for (status, expected) in [
        (StatusCondition::Sleep(4), 0x193f4321fd9b7de1),
        (StatusCondition::Poison, 0xb4379aa4b660ef55),
    ] {
        b.player_status = status;
        let frame = render(&mut b, "single-status-position");
        let mut hash = 0xcbf29ce484222325_u64;
        for y in 96..104 {
            for x in 142..166 {
                let c = frame.get_pixel(x, y).unwrap();
                let rgb555 = u16::from(c.r >> 3) | (u16::from(c.g >> 3) << 5) | (u16::from(c.b >> 3) << 10);
                for byte in rgb555.to_le_bytes() {
                    hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
                }
            }
        }
        assert_eq!(hash, expected, "{status:?} healthbox position and palette");
    }
}
