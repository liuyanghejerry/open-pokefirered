use super::*;
use dotzuki_engine::render_config::RenderConfig;

const COPYRIGHT:&[u8]=include_bytes!("../../../../assets/recreation-story-coverage/effects/credits_end/oracle-001/copyright.rgba");
const THE_END:&[u8]=include_bytes!("../../../../assets/recreation-story-coverage/effects/credits_end/oracle-001/the_end.rgba");

#[test]
fn credits_end_native_tilemap_pixels_match_rom_verified_original_pages() {
    for(page,original)in [(0,COPYRIGHT),(1,THE_END)] {
        let mut screen=CreditsEndScreen::new();screen.page=Some(page);screen.visible=true;
        let mut fb=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);screen.draw(&mut fb);
        assert_eq!(fb.data,original,"full240x160 original BG4bpp page{page}");
        let nonblack=fb.data.chunks_exact(4).enumerate().filter(|(_,p)|p[..3]!=[0,0,0]).map(|(i,_)|(i%240,i/240)).collect::<Vec<_>>();
        if page==0 {assert!(nonblack.is_empty(),"BPRE rev0 copyright tilemap is intentionally all black");}else{
            assert_eq!(nonblack.len(),1386);
            assert_eq!((nonblack.iter().map(|p|p.0).min(),nonblack.iter().map(|p|p.1).min(),nonblack.iter().map(|p|p.0).max(),nonblack.iter().map(|p|p.1).max()),(Some(42),Some(66),Some(197),Some(85)));
        }
    }
}

#[test]
fn credits_end_a_and_b_do_not_skip_fixed_pages_and_waitbutton_resets_next_callback() {
    let mut screen=CreditsEndScreen::new();let mut input=InputState::new();let mut guard=0;
    while !screen.at_the_end() {
        input.begin_frame();
        if guard%2==0 {input.press(GbButton::A);input.press(GbButton::B);}else{input.release(GbButton::A);input.release(GbButton::B);}
        assert!(screen.tick(&input));guard+=1;assert!(guard<1500);
    }
    assert_eq!(screen.timer,600);assert_eq!(screen.command,3);assert_eq!(screen.page,Some(1));
    input.begin_frame();input.release(GbButton::A);input.release(GbButton::B);screen.tick(&input);
    let mut fb=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);screen.draw(&mut fb);assert_eq!(fb.data,THE_END);
    input.begin_frame();input.press(GbButton::B);assert!(screen.tick(&input));assert!(screen.at_the_end());
    input.begin_frame();input.release(GbButton::B);input.press(GbButton::A);assert!(screen.tick(&input));assert_eq!(screen.phase,Phase::Terminate);
    assert!(screen.fade.as_ref().unwrap().active(),"source initiates white fade");
    assert!(!screen.tick(&InputState::new()),"source TERMINATE returns2 even while fade is active");
}

#[test]
fn credits_end_timeout_has_original_zero_timer_callback_before_terminate() {
    let mut screen=CreditsEndScreen::new();screen.phase=Phase::WaitButton;screen.timer=600;
    let input=InputState::new();
    for remaining in (0..600).rev() {assert!(screen.tick(&input));assert_eq!(screen.timer,remaining);assert!(screen.at_the_end());}
    assert!(screen.tick(&input));assert_eq!(screen.phase,Phase::Terminate);assert!(!screen.at_the_end());
    assert!(!screen.tick(&input));
}

#[test]
fn credits_end_initial_fade_uses_owned_snapshot_until_original_load0() {
    let mut previous=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);previous.data.copy_from_slice(THE_END);
    let mut screen=CreditsEndScreen::new();screen.set_previous_frame(&previous);
    let mut fb=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);screen.draw(&mut fb);assert_eq!(fb.data,THE_END);
    let input=InputState::new();let mut guard=0;
    while screen.phase!=Phase::Show {assert!(screen.tick(&input));guard+=1;assert!(guard<150);}
    assert!(screen.previous_frame.is_some());assert_eq!(screen.subsequence,0);
    screen.tick(&input);assert!(screen.previous_frame.is_none());assert!(!screen.visible);assert_eq!(screen.page,Some(0));
    screen.draw(&mut fb);assert!(fb.data.chunks_exact(4).all(|p|p==[0,0,0,255]));
}

#[test]
fn credits_end_all_controlled_original_c_roll_load_wait_terminate_rows_match() {
    // Independent auditor executes complete original RollCredits,
    // DoCopyrightOrTheEndGfxScene and CB2_Credits bodies. Its palette-active
    // leaf is explicitly controlled: this checks task/input boundaries, not
    // the duration of actual palette fading (covered by the shared fade model).
    const TRACE:&str=include_str!("../../../../assets/recreation-story-coverage/oracle/hof/closing-attempt-001/trace.csv");
    fn native(p:Phase)->i32 {match p {Phase::Exec=>6,Phase::Destroy=>15,Phase::Show=>16,Phase::WaitButton=>17,Phase::Terminate|Phase::Done=>18}}
    fn phase(p:i32)->Phase {match p {6=>Phase::Exec,15=>Phase::Destroy,16=>Phase::Show,17=>Phase::WaitButton,18=>Phase::Terminate,_=>panic!("unexpected original phase{p}")}}
    let mut current=None;let mut screen=CreditsEndScreen::new();let mut rows=0;
    for line in TRACE.lines().skip(1) {
        let v=line.split(',').map(|s|s.parse::<i32>().unwrap()).collect::<Vec<_>>();
        if current!=Some((v[0],v[1])) {
            current=Some((v[0],v[1]));screen=CreditsEndScreen::new();
            screen.phase=phase(v[3]);screen.timer=v[4]as u16;screen.subsequence=v[5]as u8;screen.command=v[6]as u8;
        }
        assert_eq!((native(screen.phase),i32::from(screen.timer),i32::from(screen.subsequence),i32::from(screen.command)),(v[3],v[4],v[5],v[6]),"before {line}");
        screen.fade=if v[8]==0 {None}else{Some(PaletteFade::begin(0,0,16,FadeColor::Black,false))};
        let mut input=InputState::new();if v[7]&1!=0 {input.press(GbButton::A);}if v[7]&2!=0 {input.press(GbButton::B);}
        let active=screen.tick(&input);
        assert_eq!((native(screen.phase),i32::from(screen.timer),i32::from(screen.subsequence),i32::from(screen.command)),(v[9],v[10],v[11],v[12]),"after {line}");
        assert_eq!(!active,v[13]!=0,"original CB2 SoftReset {line}");rows+=1;
    }
    assert_eq!(rows,2735);
}
