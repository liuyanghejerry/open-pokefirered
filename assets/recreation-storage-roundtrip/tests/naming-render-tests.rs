use super::*;

fn screen() -> FrameBuffer {
    FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK)
}

#[test]
fn box_naming_source_pc_icon_both_frames_geometry_and_independent_obj_palette() {
    for callbacks in [1,2,3,4,5,6,7,8,33,34,35,36] {
        let mut entry=NameEntry::new_box("BOX1");
        entry.frames=callbacks;
        let mut frame=screen();entry.draw(&mut frame);
        let art=box_naming_icon::frame(callbacks);
        let background=firered_data::naming_gen::BACKGROUND;
        // No leftover player head above the shorter PC icon.
        for y in 21..29 {for x in 48..64 {
            let i=(y*240+x)*4;
            assert_eq!(&frame.data[i..i+4],&background[i..i+4]);
        }}
        for y in 0..24 {for x in 0..16 {
            let a=(y*16+x)*4;let i=((29+y)*240+48+x)*4;
            let expected=if art[a+3]!=0 {&art[a..a+4]} else {&background[i..i+4]};
            assert_eq!(&frame.data[i..i+4],expected,"PC pixel {x},{y}, callback{callbacks}");
        }}
        let mut fade=crate::fade::PaletteFade::begin(0,0,16,crate::fade::FadeColor::Black,false);
        for _ in 0..64 {
            if fade.bg_coeff()!=fade.obj_coeff() {break;}
            fade.tick();
        }
        assert_ne!(fade.bg_coeff(),fade.obj_coeff());
        entry.apply_naming_fade(&mut frame,&fade,false);
        for y in 0..24 {for x in 0..16 {
            let a=(y*16+x)*4;let i=((29+y)*240+48+x)*4;
            let (p,c)=if art[a+3]!=0 {(&art[a..a+4],fade.obj_coeff())}
                else {(&background[i..i+4],fade.bg_coeff())};
            let expected=crate::fade::blend_rgb(Rgba::new(p[0],p[1],p[2],p[3]),crate::fade::FadeColor::Black,c);
            assert_eq!(&frame.data[i..i+4],&[expected.r,expected.g,expected.b,expected.a],
                "PC independent palette pixel{x},{y}, callback{callbacks}");
        }}
    }
}

#[test]
fn box_naming_pressed_ok_restores_button_palette_before_fade() {
    let mut entry=NameEntry::new_box("BOX1");
    entry.x=entry.column_count();entry.y=BUTTON_OK;
    entry.try_start_button_flash(BUTTON_OK,true,false);
    for _ in 0..7 {entry.tick_locked();}
    assert_eq!(entry.flash_button,BUTTON_OK);
    assert_ne!(entry.flash_shown,0);
    entry.finish_input();
    assert_eq!(entry.flash_button,BUTTON_COUNT);
    assert!(!entry.flash_keep);
    assert_eq!(entry.flash_shown,0);
    for _ in 0..24 {entry.tick_locked();assert_eq!(entry.flash_shown,0);}
}
