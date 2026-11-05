use super::*;

#[test]
fn all_66_original_c_script_list_windows_keep_raw_fonts_clear_to_cursor_and_clipping() {
    let fixture = include_bytes!("../../../assets/field_message_native/script-list-window-native/windows.bin");
    let mut at = 0;
    let mut cases = 0;
    while at < fixture.len() {
        let h = &fixture[at..at+8]; at += 8;
        let width = usize::from(u16::from_le_bytes([h[0],h[1]]));
        let height = usize::from(u16::from_le_bytes([h[2],h[3]]));
        let (id,top,cursor,shown) = (u16::from(h[4]),usize::from(h[5]),usize::from(h[6]),usize::from(h[7]));
        let spec = firered_data::list_menu::spec(id).unwrap();
        assert_eq!(spec.shown,shown);
        assert_eq!(spec.h as usize*8,height);
        let widest = spec.rows.iter().map(|label| crate::help_render::string_width(2,
            firered_data::field_text_native::source(label).unwrap())).max().unwrap();
        assert_eq!(((widest+9)/8+1)as usize*8,width,"source window width");
        let rows: Vec<_> = spec.rows.iter().skip(top).take(shown).map(|label|
            firered_data::field_text_native::source(label).unwrap()).collect();
        let actual = script_list_window(width,height,&rows,cursor);
        let expected = &fixture[at..at+width*height]; at += expected.len();
        for y in 0..height {for x in 0..width {
            assert_eq!(actual.at(x,y),expected[y*width+x],"original C list{id}/scroll{top}/row{cursor} pixel{x},{y}");
        }}
        cases += 1;
    }
    assert_eq!(cases,66);
}

#[test]
fn all_four_scroll_arrow_frames_match_original_obj_tiles_and_rgb5_palette() {
    let tiles = include_bytes!("../../../../assets/recreation-storage-items/effects/baggraphics/assets/scroll_arrow_tiles.4bpp");
    let palette = include_bytes!("../../../../assets/recreation-storage-items/effects/baggraphics/assets/scroll_arrow_palette.gbapal");
    for anim in 0..4 {
        let actual = firered_data::battle_bg::scroll_arrow(anim);
        for y in 0..16 {for x in 0..16 {
            let sx = if anim==1 {15-x}else{x};
            let sy = if anim==3 {15-y}else{y};
            let base = if anim>=2 {128}else{0};
            let at = base+(sy/8*2+sx/8)*32+sy%8*4+sx%8/2;
            let index = usize::from((tiles[at]>>((sx&1)*4))&15);
            let expected = if index==0 {[0;4]}else {
                let word = u16::from_le_bytes([palette[index*2],palette[index*2+1]]);
                let rgb = |shift: u32| {let v=((word>>shift)&31u16)as u8;(v<<3)|(v>>2)};
                [rgb(0),rgb(5),rgb(10),255]
            };
            let pos = (y*16+x)*4;
            assert_eq!(&actual[pos..pos+4],expected.as_slice(),"original arrow{anim} pixel{x},{y}");
        }}
    }
}

#[test]
fn elevator_current_floor_window_matches_original_c_all_16_names_and_fixed_frame() {
    let windows=include_bytes!("../../../assets/field_message_native/elevator-window-native/windows.bin");
    let money=include_bytes!("../../../../assets/recreation-photo-printer/oracle/money-002/frames.rgba");
    assert_eq!(windows.len(),16*56*32);
    let old=crate::battle::user_frame_type();
    for style in 0..10 {
        crate::battle::set_user_frame_type(style);
        for floor in 0..16 {
            let expected=&windows[floor*56*32..(floor+1)*56*32];
            let indexed=elevator_floor_window(floor as u16);
            for y in 0..32 {for x in 0..56 {
                assert_eq!(indexed.at(x,y),expected[y*56+x],"original floor{floor} pixel{x},{y}");
            }}
            let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(17,33,51));
            draw_elevator_current_floor(&mut fb,floor as u16);
            let mut rgba=[17u8,33,51,255].repeat(240*160);
            // Retile the native C standard-frame witness's eight edge tiles.
            // Its content is8,8/64x24; our original template is176,8/56x32.
            for y in -8i32..40 {for x in -8i32..64 {
                let color=if (0..56).contains(&x)&&(0..32).contains(&y) {
                    match expected[y as usize*56+x as usize] {
                        1=>[255,255,255,255],2=>[99,99,99,255],3=>[214,214,206,255],q=>panic!("unexpected source palette{q}"),
                    }
                }else {
                    let sx=if x<0{x+8}else if x>=56{72+x-56}else{8+x%8};
                    let sy=if y<0{y+8}else if y>=32{32+y-32}else{8+y%8};
                    let at=(sy as usize*240+sx as usize)*4;
                    money[at..at+4].try_into().unwrap()
                };
                let at=(((8+y)*240+176+x) as usize)*4;
                rgba[at..at+4].copy_from_slice(&color);
            }}
            assert_eq!(fb.data,rgba,"original full screen floor{floor} with user style{style}");
        }
    }
    crate::battle::set_user_frame_type(old);
}
