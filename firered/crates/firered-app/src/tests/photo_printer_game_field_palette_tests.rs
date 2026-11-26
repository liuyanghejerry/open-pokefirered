//! Actual field compositor/foreground windows and global HELP callback grants.
use super::*;
const WHITE: &[u8] = include_bytes!("../../../../../assets/recreation-photo-printer/oracle/host-001/rgb.bin");

fn source_white(c: Rgba, coefficient: u8) -> Rgba {
    // Index a complete original-C output table; do not repeat the port's mix.
    if coefficient == 0 { return c; }
    let native = usize::from(c.r >> 3) | (usize::from(c.g >> 3) << 5) | (usize::from(c.b >> 3) << 10);
    let at = (usize::from(coefficient) * 32768 + native) * 2;
    let word = u16::from_le_bytes([WHITE[at], WHITE[at + 1]]);
    let channel = |shift: u32| { let v = ((word >> shift) & 31u16) as u8; (v << 3) | (v >> 2) };
    Rgba::new(channel(0), channel(5), channel(10), c.a)
}
fn buffer() -> FrameBuffer {
    FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240, 160), Rgba::new(0,0,0,0))
}
fn fixture() -> FireRedGame {
    let mut g = FireRedGame::new("CeladonCity_GameCorner").unwrap();
    g.story_flags.extend(["oak_intro_seen".into(), "pika_intro_seen".into(), "starter_chosen".into()]);
    g.set_flag("FLAG_SYS_POKEMON_GET"); g.set_flag("FLAG_SYS_SAW_HELP_SYSTEM_INTRO");
    g.teleport(16, 13); g.actor.set_facing(Direction::Right);
    g.script_run = None; g.cutscene = None; g.dialogue = None; g.reset_map_name_popup();
    g.money = 150; g.money_box = Some((0,0));
    g.help.save_status = 1; g.help.enable(false);
    g
}
fn idle(g: &mut FireRedGame) { g.update_processed(&InputState::new()); }
fn key(g: &mut FireRedGame, key: GbButton) {
    let mut input = InputState::new(); input.press(key); g.update_processed(&input);
}

#[test]
fn photo_field_original_white_bank_latches_cover_objects_money_and_dialogue_without_double_blending() {
    let mut g = fixture();
    let mut dialogue = Dialogue::new("A big smile, now!");
    dialogue.box_age = FIELD_BOX_DRAW_FRAMES; dialogue.printer_started = true; dialogue.revealed = dialogue.page_len;
    g.dialogue = Some(dialogue);
    let mut baseline = buffer(); g.draw_game_frame(&mut baseline);
    let mut player = buffer();
    g.draw_player(&mut player, g.camera.position.x.round() as i32, g.camera.position.y.round() as i32);
    let object = (0..160u32).flat_map(|y| (0..240u32).map(move |x| (x,y))).find(|&(x,y)| {
        let c = player.get_pixel(x,y).unwrap();
        c.a != 0 && (c.r < 200 || c.g < 200 || c.b < 200) && baseline.get_pixel(x,y) == Some(c)
    }).expect("visible original player pixel outside the windows");
    let dark = |rect: (u32,u32,u32,u32)| {
        (rect.1..rect.3).flat_map(|y| (rect.0..rect.2).map(move |x| (x,y))).find(|&(x,y)| {
            let c = baseline.get_pixel(x,y).unwrap(); c.a != 0 && c.r < 160 && c.g < 160 && c.b < 160
        }).expect("native BG window has dark frame/text pixels")
    };
    let money = dark((8,8,72,32)); let text = dark((0,112,240,160));
    let mut objects = buffer();
    g.draw_field_sprites(&mut objects, g.camera.position.x.round() as i32, g.camera.position.y.round() as i32);
    let background = (0..40u32).flat_map(|y| (82..120u32).map(move |x| (x,y)))
        .find(|&(x,y)| objects.get_pixel(x,y).unwrap().a == 0).expect("uncovered map BG pixel");
    g.start_photo_flash(); g.tick_photo_flash_field();
    let mut mismatched_banks = 0; let mut zero_frame = false;
    for frame in 0..40 {
        let Some(flash) = &g.photo_flash else { break; };
        let (bg,obj) = flash.visual_coeffs(); mismatched_banks += usize::from(bg != obj);
        let mut actual = buffer(); g.draw_game_frame(&mut actual);
        for (point, coefficient) in [(object,obj),(money,bg),(text,bg),(background,bg)] {
            let source = baseline.get_pixel(point.0,point.1).unwrap();
            assert_eq!(actual.get_pixel(point.0,point.1), Some(source_white(source,coefficient)), "frame{frame} BG{bg}/OBJ{obj} pixel{point:?}");
        }
        if bg == 0 && obj == 0 { assert_eq!(actual.data, baseline.data); zero_frame = true; }
        g.photo_flash.as_mut().unwrap().vblank(); g.tick_photo_flash_field();
    }
    assert!(g.photo_flash.is_none()); assert!(mismatched_banks > 1); assert!(zero_frame);
    let mut restored = buffer(); g.draw_game_frame(&mut restored); assert_eq!(restored.data, baseline.data);
}

#[test]
fn photo_field_help_suspends_actual_script_delay_task_and_vblank_then_resumes_once() {
    let mut g = fixture();
    // Establish an actual script owner, then isolate its native delay leaf.
    assert!(g.start_script("CeladonCity_GameCorner_EventScript_PhotoPrinter", None));
    g.script_run.as_mut().unwrap().delay = 60;
    g.start_photo_flash(); g.tick_photo_flash_field();
    let before = g.photo_flash.as_ref().unwrap().debug_state(); let clock = g.play_frames;
    key(&mut g, GbButton::L);
    let frozen = g.photo_flash.as_ref().unwrap().debug_state();
    assert_eq!(frozen["vblanks"].as_u64(), Some(before["vblanks"].as_u64().unwrap()+1));
    assert_eq!(frozen["task_callbacks"], before["task_callbacks"]);
    assert_eq!(frozen["palette_calls"], before["palette_calls"]);
    for _ in 0..40 {
        idle(&mut g); assert_ne!(g.help.video_state, 0);
        assert_eq!(g.photo_flash.as_ref().unwrap().debug_state(), frozen);
        assert_eq!(g.script_run.as_ref().unwrap().delay, 60);
    }
    assert!(g.play_frames > clock);
    key(&mut g, GbButton::L);
    for _ in 0..30 { if g.help.video_state == 0 { break; } idle(&mut g); }
    assert_eq!(g.help.video_state, 0);
    let resumed = g.photo_flash.as_ref().unwrap().debug_state();
    assert_eq!(resumed["vblanks"], frozen["vblanks"], "restore CB has no prior field VBlank");
    assert_eq!(resumed["task_callbacks"].as_u64(), Some(frozen["task_callbacks"].as_u64().unwrap()+1));
    assert_eq!(resumed["palette_calls"].as_u64(), Some(frozen["palette_calls"].as_u64().unwrap()+1));
    assert_eq!(g.script_run.as_ref().unwrap().delay, 59);
}
