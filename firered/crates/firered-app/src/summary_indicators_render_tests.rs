use super::*;
use super::tests::page_text;
use dotzuki_engine::render_config::RenderConfig;

const STATUS:&[u8]=include_bytes!("../tests/fixtures/summary_indicators_status_original_rgba.bin");
const MARKS:&[u8]=include_bytes!("../tests/fixtures/summary_indicators_markings_original_rgba.bin");
const CURED:&[u8]=include_bytes!("../tests/fixtures/summary_indicators_cured_original_rgba.bin");

fn blank() -> FrameBuffer {FrameBuffer::new(RenderConfig::new(240,160),Rgba::new(0,0,0,0))}
fn frame(sheet:&[u8],n:usize) -> &[u8] {&sheet[n*1024..(n+1)*1024]}
fn assert_opaque(fb:&FrameBuffer,art:&[u8],width:usize,x0:i32,y0:i32,win1:bool) {
    for (i,pixel) in art.chunks_exact(4).enumerate() {
        let x=x0+(i%width)as i32;let y=y0+(i/width)as i32;
        if pixel[3]!=0 && (!win1||(x>=2&&(32..135).contains(&y))) {
            let j=((y as usize)*240+x as usize)*4;
            assert_eq!(&fb.data[j..j+4],pixel,"source OBJ {x},{y}");
        }
    }
}

#[test]
fn ordinary_pages_draw_original_status_all_sixteen_marks_and_cured_obj() {
    for page in [Page::Info,Page::Skills,Page::Moves] {
        for ailment in 1..=7u8 {
            let mut text=page_text();text.status_ailment=ailment;
            let mut fb=blank();draw(&mut fb,"NONE",0,&text,page);
            assert_opaque(&fb,frame(STATUS,usize::from(ailment-1)),32,0,34,true);
        }
        for mark in 1..=15u8 {
            let mut text=page_text();text.markings=mark;text.pokerus=0x10;
            let mut fb=blank();draw(&mut fb,"NONE",0,&text,page);
            assert_opaque(&fb,frame(MARKS,usize::from(mark)),32,4,87,true);
            assert_opaque(&fb,CURED,8,110,88,true);
        }
    }
}

#[test]
fn effective_egg_hides_only_status_and_all_raw_bytes_render_without_panics() {
    for raw in 0..=255u8 {
        let mut text=page_text();text.status_ailment=raw;text.markings=raw;text.pokerus=raw;
        let mut fb=blank();IndicatorView::new(Page::Info,&text).draw(&mut fb,true);
    }
    let mut text=page_text();text.is_egg=true;text.status_ailment=7;text.markings=15;text.pokerus=0xf0;
    let view=IndicatorView::new(Page::Info,&text);let mut fb=blank();view.draw(&mut fb,true);
    assert!(view.snapshot().status.invisible);
    assert!(fb.data[(34*240)*4..(42*240)*4].iter().all(|byte|*byte==0));
    assert_opaque(&fb,frame(MARKS,15),32,4,87,true);
    assert_opaque(&fb,CURED,8,110,88,true);
    let mut high=text.clone();high.markings=0x10;
    let view=IndicatorView::new(Page::Info,&high);
    assert!(!view.snapshot().markings.invisible,"source nonzero raw-byte gate");
    assert_eq!(view.snapshot().markings.animation,0x10,"metadata retains reserved bits");
}

#[test]
fn generic_flips_keep_source_indicator_pixels_and_committed_raw_fields() {
    let mut text=page_text();text.status_ailment=2;text.markings=5;text.pokerus=0x10;
    for (from,to,back) in [(Page::Info,Page::Skills,false),(Page::Skills,Page::Moves,false),(Page::Moves,Page::Skills,true),(Page::Skills,Page::Info,true)] {
        let mut view=GenericPageView::new_generic(from,to,back,&text);
        let mut live=text.clone();live.status_ailment=7;live.markings=8;live.pokerus=0;
        for step in 0..=10u8 {
            view.apply_generic_step(step,&live);view.set_generic_slide(if back{180}else{60},0);view.commit_vblank();
            let mut fb=blank();view.draw(&mut fb,"NONE",0,&live);
            assert_opaque(&fb,frame(STATUS,1),32,0,34,true);
            assert_opaque(&fb,frame(MARKS,5),32,4,87,true);
            assert_opaque(&fb,CURED,8,110,88,true);
        }
    }
}

#[test]
fn normal_details_and_direct_selection_follow_their_distinct_source_obj_paths() {
    let mut text=page_text();text.status_ailment=1;text.markings=3;text.pokerus=0x10;
    let mut normal=DetailsView::new(true,&text);
    normal.apply_transition_step(true,2,&text);normal.commit_vblank();
    assert!(normal.indicator_snapshot().status.invisible);
    assert!(normal.indicator_snapshot().markings.invisible);
    assert!(normal.indicator_snapshot().cured.invisible);
    normal.apply_transition_step(true,10,&text);normal.commit_vblank();
    assert!(normal.indicator_snapshot().status.invisible);
    assert!(normal.indicator_snapshot().markings.invisible);
    assert!(!normal.indicator_snapshot().cured.invisible);
    let mut fb=blank();normal.draw(&mut fb,"NONE",0,&text);assert_opaque(&fb,CURED,8,110,88,false);
    normal.apply_transition_step(false,6,&text);normal.commit_vblank();
    assert!(normal.indicator_snapshot().cured.invisible);
    normal.apply_transition_step(false,10,&text);normal.commit_vblank();
    let mut fb=blank();normal.draw(&mut fb,"NONE",0,&text);
    assert_opaque(&fb,frame(STATUS,0),32,0,34,true);assert_opaque(&fb,frame(MARKS,3),32,4,87,true);
    for mode in [crate::summary_move_details::Mode::SelectMove,crate::summary_move_details::Mode::ForgetMove] {
        text.mode=mode;let view=DetailsView::new(false,&text);let mut fb=blank();view.draw(&mut fb,"NONE",0,&text);
        assert_opaque(&fb,frame(STATUS,0),32,0,41,false);
        assert!(view.indicator_snapshot().markings.invisible);
        assert_opaque(&fb,CURED,8,110,88,false);
    }
}

#[test]
fn summary_indicator_objects_use_obj_palette_pass_during_fade() {
    let mut text=page_text();text.status_ailment=1;text.markings=5;text.pokerus=0x10;
    let mut fade=crate::fade::PaletteFade::begin(0,0,16,crate::fade::FadeColor::Black,false);
    fade.tick();fade.tick();assert_eq!(fade.obj_coeff(),0);assert!(fade.bg_coeff()>0);
    let mut fb=blank();draw_palette_faded(&mut fb,"NONE",0,&text,Page::Info,&fade);
    // Source white and gray222 expand identically in the project's RGB555
    // fade projection; an incorrect BG-bank pass would darken both samples.
    let status_white=frame(STATUS,0).chunks_exact(4).enumerate().find(|(i,p)|i%32>=2&&*p==[255,255,255,255]).unwrap().0;
    let marks_gray=frame(MARKS,5).chunks_exact(4).enumerate().find(|(_,p)|*p==[222,222,222,255]).unwrap().0;
    assert_eq!(fb.get_pixel((status_white%32)as u32,(34+status_white/32)as u32),Some(Rgba::new(255,255,255,255)));
    assert_eq!(fb.get_pixel((4+marks_gray%32)as u32,(87+marks_gray/32)as u32),Some(Rgba::new(222,222,222,255)));
}
