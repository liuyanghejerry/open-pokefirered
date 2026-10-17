use super::*;
fn fb()->FrameBuffer {FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(82,156,231))}

#[test]
fn teachy_transition_preserves32_native_blink_callbacks_then_handover() {
    let mut transition=TeachyTransition::new(BattleTransition::Slice);
    for frame in 1..=33 {
        assert!(!transition.tick());assert!(transition.bg_hofs().is_none());
        let phase=frame%16;let expected=if frame==33 {0}else if phase<=8 {phase*2}else{(16-phase)*2};
        assert_eq!(u32::from(transition.blink_coefficient()),expected);
    }
    transition.tick();transition.vblank();let offsets=transition.bg_hofs().unwrap();
    assert_eq!([offsets[0],offsets[1],offsets[2]],[239,-1,1]);
    let mut screen=fb();transition.draw(&mut screen);
    assert_eq!(screen.get_pixel(0,1),Some(Rgba::BLACK));
    assert_ne!(screen.get_pixel(1,1),Some(Rgba::BLACK));
    assert_eq!(screen.get_pixel(239,2),Some(Rgba::BLACK));
}

#[test]
fn teachy_transition_waits_for_shared_native_body_completion() {
    for (kind,body_frames) in [(BattleTransition::Slice,40),(BattleTransition::WhiteBarsFade,51)] {
        let mut transition=TeachyTransition::new(kind);let mut frame=0;
        loop {frame+=1;if transition.tick(){break;}assert!(frame<200);}
        assert_eq!(frame,33+body_frames);assert!(transition.is_done());
        transition.vblank();let mut screen=fb();transition.draw(&mut screen);assert!(screen.data.chunks_exact(4).all(|p|p==[0,0,0,255]));
    }
}

#[test]
fn teachy_slice_keeps_absolute_camera_register_and_masks_obj_without_scrolling_it() {
    let mut transition=TeachyTransition::with_camera_x(BattleTransition::Slice,37);
    for _ in 0..34 {transition.tick();}transition.vblank();
    let offsets=transition.bg_hofs().unwrap();assert_eq!([offsets[0],offsets[1],offsets[2]],[276,36,38]);
    let mut screen=fb();let sprite=Rgba::rgb(255,0,0);screen.set_pixel(120,80,sprite);
    transition.draw(&mut screen);assert_eq!(screen.get_pixel(120,80),Some(sprite));
    // This postpass never resamples an object's x coordinate.
    assert_ne!(screen.get_pixel(121,80),Some(sprite));
}

#[test]
fn teachy_transition_cpu_writes_wait_for_actual_vblank() {
    let mut transition=TeachyTransition::new(BattleTransition::Slice);
    for _ in 0..34 {transition.tick();}
    assert!(transition.bg_hofs().is_none(),"untransferred CPU writes cannot scroll the current screen");
    let mut screen=fb();transition.draw(&mut screen);assert_ne!(screen.get_pixel(0,1),Some(Rgba::BLACK));
    transition.vblank();assert!(transition.bg_hofs().is_some());transition.draw(&mut screen);
    assert_eq!(screen.get_pixel(0,1),Some(Rgba::BLACK));
}

#[test]
fn teachy_pokedude_reshow_runs_native_loader_states_then_hardware_fade() {
    let mut reshow=PokedudeReshow::new();
    for callback in 1..=27 {
        reshow.vblank();assert!(!reshow.tick());
        assert_eq!(reshow.battle_callback_active(),callback==27,"callback{callback}");
        let mut screen=fb();reshow.draw(&mut screen);assert!(screen.data.chunks_exact(4).all(|p|p==[0,0,0,255]));
    }
    for callback in 1..=18 {
        reshow.vblank();let done=reshow.tick();assert_eq!(done,callback==18);
    }
    reshow.vblank();let mut screen=fb();let initial=screen.data.clone();reshow.draw(&mut screen);
    assert_eq!(screen.data,initial);assert!(reshow.is_done());
}
