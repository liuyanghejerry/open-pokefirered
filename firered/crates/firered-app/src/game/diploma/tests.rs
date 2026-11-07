use super::*;
use dotzuki_renderer::input::InputState;

fn fixture(national: bool) -> FireRedGame {
    let mut g = FireRedGame::new("CeladonCity_Condominiums_3F").unwrap();
    g.player_name = if national { "LEAF" } else { "RED" }.into();
    if national {
        g.dex_caught = g.pokedex.species_names();
    }
    g.open_diploma();
    g.update(&InputState::new());
    g
}
fn ready(g: &mut FireRedGame, input: &InputState) {
    for _ in 0..700 {
        if g.diploma.as_ref().unwrap().ready() {
            return;
        }
        g.update(input);
    }
    panic!(
        "diploma never ready: {}",
        g.diploma.as_ref().unwrap().debug()
    );
}

#[test]
fn diploma_held_a_through_loading_and_fanfare_needs_release_then_new_a() {
    let mut g = fixture(false);
    let start = (g.actor.tile(), g.total_steps);
    let mut a = InputState::new();
    a.press(GbButton::A);
    ready(&mut g, &a);
    for _ in 0..25 {
        g.update(&a);
    }
    assert!(g.diploma.as_ref().unwrap().ready());
    assert_eq!(
        (g.actor.tile(), g.total_steps),
        start,
        "field movement is suspended"
    );
    assert_eq!(
        g.sfx
            .recent()
            .iter()
            .filter(|e| e.name == "MUS_OBTAIN_BADGE")
            .count(),
        1
    );
    g.update(&InputState::new());
    g.update(&a);
    assert_eq!(g.diploma.as_ref().unwrap().data.as_ref().unwrap().main, 2);
    assert!(g.script_lock);
    for _ in 0..150 {
        if g.diploma.is_none() {
            break;
        }
        g.update(&InputState::new());
    }
    assert!(g.diploma.is_none());
    assert!(!g.script_lock);
}

#[test]
fn diploma_dma_wait_is_owned_by_real_transfer_and_draw_is_read_only() {
    let mut g = fixture(false);
    for _ in 0..20 {
        if g.diploma.as_ref().unwrap().data.as_ref().unwrap().gfx == 2 {
            break;
        }
        g.update(&InputState::new());
    }
    let host = g.diploma.as_mut().unwrap();
    assert!(host.video.as_ref().unwrap().graphics_pending);
    // Declared DMA service stall; ordinary saves never use this control.
    host.video.as_mut().unwrap().hold_dma = true;
    let before = host.debug();
    let mut fb = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::BLACK,
    );
    for _ in 0..12 {
        g.draw(&mut fb);
    }
    assert_eq!(g.diploma.as_ref().unwrap().debug(), before);
    for _ in 0..40 {
        g.update(&InputState::new());
    }
    assert_eq!(g.diploma.as_ref().unwrap().data.as_ref().unwrap().init, 2);
    assert_eq!(g.diploma.as_ref().unwrap().data.as_ref().unwrap().gfx, 2);
    g.diploma.as_mut().unwrap().video.as_mut().unwrap().hold_dma = false;
    ready(&mut g, &InputState::new());
}

#[test]
fn diploma_missing_task_cannot_close_or_unlock_field() {
    for during_return in [false, true] {
        let mut g = fixture(false);
        ready(&mut g, &InputState::new());
        if during_return {
            let mut a = InputState::new();
            a.press(GbButton::A);
            g.update(&a);
            for _ in 0..100 {
                if g.native_field_tasks
                    .pool
                    .slots
                    .iter()
                    .any(|t| t.active && t.function == Function::ExitNonDoor)
                {
                    break;
                }
                g.update(&InputState::new());
            }
        }
        let kind = if during_return {
            Function::ExitNonDoor
        } else {
            Function::DiplomaInput
        };
        let id = g
            .native_field_tasks
            .pool
            .slots
            .iter()
            .position(|t| t.active && t.function == kind)
            .unwrap();
        // Declared resource-loss fault. Absence must not imply completion.
        g.native_field_tasks.pool.destroy(id as u8);
        for _ in 0..100 {
            g.update(&InputState::new());
        }
        assert!(g.diploma.is_some());
        assert!(g.script_lock);
    }
}

#[test]
fn diploma_original_art_and_text_have_distinct_kanto_and_national_layouts() {
    let mut frames = Vec::new();
    for national in [false, true] {
        let mut g = fixture(national);
        ready(&mut g, &InputState::new());
        assert_eq!(g.diploma.as_ref().unwrap().national, national);
        assert_eq!(
            g.diploma.as_ref().unwrap().video.as_ref().unwrap().scroll,
            if national { 256 } else { 0 }
        );
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(240, 160),
            Rgba::BLACK,
        );
        g.draw(&mut fb);
        if let Some(dir) = std::env::var_os("DIPLOMA_SCREENSHOTS") {
            let path = std::path::PathBuf::from(dir);
            std::fs::create_dir_all(&path).unwrap();
            fb.save_png(&path.join(if national {
                "national.png"
            } else {
                "kanto.png"
            }))
            .unwrap();
        }
        frames.push(fb.data);
    }
    assert_ne!(frames[0], frames[1]);
}

#[test]
fn diploma_matches_retail_rom_scene_trace_and_all_ready_pixels() {
    use std::io::Read;
    fn unpack(raw: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        flate2::read::GzDecoder::new(raw)
            .read_to_end(&mut out)
            .unwrap();
        out
    }
    let cases: [(bool, &[u8], &[u8]); 2] = [
        (
            false,
            include_bytes!("../../../../../assets/diploma_native/oracle/kanto.csv.gz"),
            include_bytes!("../../../../../assets/diploma_native/oracle/kanto.rgb555.gz"),
        ),
        (
            true,
            include_bytes!("../../../../../assets/diploma_native/oracle/national.csv.gz"),
            include_bytes!("../../../../../assets/diploma_native/oracle/national.rgb555.gz"),
        ),
    ];
    for (national, trace, pixels) in cases {
        let mut g = fixture(national);
        let trace = String::from_utf8(unpack(trace)).unwrap();
        let mut rows = 0;
        for line in trace.lines().skip(1) {
            let row: Vec<u32> = line.split(',').map(|v| v.parse().unwrap()).collect();
            let frame = row[0];
            if frame > 0 {
                let mut input = InputState::new();
                if frame <= 420 || frame == 431 {
                    input.press(GbButton::A);
                }
                if frame == 423 {
                    input.press(GbButton::B);
                }
                if frame == 425 {
                    input.press(GbButton::Start);
                }
                g.update(&input);
            }
            let host = g.diploma.as_ref().unwrap();
            let data = host.data.as_ref().expect("retail scene is still live");
            assert_eq!(
                [data.main as u32, data.gfx as u32, data.init as u32],
                row[2..5],
                "national={national}, frame={frame}"
            );
            if frame >= 2 {
                // Initial PLTT belongs to the source field, before InitScreen
                // clears it. Compare only this scene's subsequent publication.
                let video = host.video.as_ref().unwrap();
                assert_eq!(
                    [video.pal.hardware[0] as u32, video.pal.hardware[242] as u32],
                    row[5..7],
                    "PLTT national={national}, frame={frame}"
                );
            }
            if frame == 430 {
                let mut fb = FrameBuffer::new(
                    dotzuki_engine::render_config::RenderConfig::new(240, 160),
                    Rgba::BLACK,
                );
                g.draw(&mut fb);
                let actual: Vec<u8> = fb
                    .data
                    .chunks_exact(4)
                    .flat_map(|p| {
                        (u16::from(p[0] >> 3)
                            | u16::from(p[1] >> 3) << 5
                            | u16::from(p[2] >> 3) << 10)
                            .to_le_bytes()
                    })
                    .collect();
                assert_eq!(actual, unpack(pixels), "retail RGB555 national={national}");
            }
            rows += 1;
        }
        assert_eq!(rows, 453);
        g.update(&InputState::new());
        assert!(
            g.diploma.as_ref().unwrap().data.is_none(),
            "retail teardown callback"
        );
    }
}

#[test]
fn diploma_printing_resumes_before_input_and_main_loop_clocks() {
    let mut g = FireRedGame::diploma_printing_fixture();
    let keys = super::super::input_keys_snapshot();
    let clocks = (g.play_frames, g.rng.calls(), g.sfx.frame());
    let mut pulse = InputState::new();
    pulse.press(GbButton::A);
    pulse.press(GbButton::Start);
    for interrupt in 1..=7 {
        g.update(&pulse);
        assert_eq!(super::super::input_keys_snapshot(), keys);
        assert_eq!(g.play_frames, clocks.0 + u64::from(interrupt == 7));
        assert_eq!(g.rng.calls(), clocks.1 + interrupt);
        assert_eq!(g.sfx.frame(), clocks.2 + interrupt as u32);
        assert_eq!(g.diploma_callback_in_progress(), interrupt != 7);
    }
    ready(&mut g, &InputState::new());
    assert!(
        g.diploma.as_ref().unwrap().ready(),
        "unsampled pulses cannot dismiss"
    );
}
