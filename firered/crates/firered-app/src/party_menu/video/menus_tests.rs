use super::tests::fixture;
use super::*;
use dotzuki_engine::{render::Rgba, render_config::RenderConfig};
use dotzuki_renderer::input::{GbButton, InputState};

fn pixels(video: &Video) -> Vec<u8> {
    let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
    video.draw(&mut fb, None);
    fb.data
}

#[test]
fn action_frames_cursor_and_removal_use_native_windows_and_queued_dma() {
    for egg in [false, true] {
        let mut video = fixture(Some(0));
        video.vblank();
        let choose = pixels(&video);
        video.open_actions(egg);
        assert_eq!(pixels(&video), choose, "CPU action window is still queued");
        assert_eq!(
            video.menu_debug()["action"],
            serde_json::json!([usize::from(egg), 0])
        );
        assert_eq!(
            video.backgrounds.windows[9].template,
            [
                2,
                19,
                if egg { 15 } else { 13 },
                10,
                if egg { 4 } else { 6 },
                14,
                0x2bf
            ]
        );
        video.vblank();
        let first = pixels(&video);
        assert_ne!(first, choose);
        video.move_action_cursor(1);
        assert_eq!(pixels(&video), first, "cursor glyph waits for the same DMA");
        video.vblank();
        let second = pixels(&video);
        assert_ne!(first, second);
        video.cancel_actions();
        assert_eq!(pixels(&video), second);
        video.vblank();
        assert_eq!(
            pixels(&video),
            choose,
            "clear frame and restore wider Choose window"
        );
    }
}

#[test]
fn summary_return_creates_action_window_only_in_the_first_later_callback() {
    let mut mon = Mon::new(firered_data::Pokedex::shared(), "SQUIRTLE", 20, &["TACKLE"]);
    let backup = mon.clone();
    for (egg,count) in [(false,1),(false,2),(true,1),(true,2)] {
        mon.is_egg = egg;
        let mut video = Video::summary_return(
            pm::Layout::Double,
            &[&mon,&backup][..count],
            Some(0),
            IconDb::shared(),
            ItemDb::shared(),
        );
        assert!(video.menu_debug()["action"].is_null());
        assert_eq!(video.menu_debug()["prompt"], "DoWhat");
        video.vblank();
        let prompt_only = pixels(&video);
        assert!(video.run_text_tasks(&InputState::new(), false).is_empty());
        assert_eq!(pixels(&video), prompt_only);
        assert_eq!(
            video.menu_debug()["action"],
            serde_json::json!([usize::from(egg || count == 1), 0])
        );
        video.vblank();
        assert_ne!(pixels(&video), prompt_only);
    }
}

#[test]
fn menu_resources_use_the_saved_user_frame_and_original_standard_palette() {
    let original: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/party_windows/provenance.json"
    ))
    .unwrap();
    let hash = |bytes: &[u8]| {
        bytes.iter().fold(2166136261u32, |h, &b| {
            (h ^ u32::from(b)).wrapping_mul(16777619)
        })
    };
    for frame in 0..10 {
        crate::battle::set_user_frame_type(frame);
        let mut video = fixture(Some(0));
        video.vblank();
        assert_eq!(
            hash(&video.backgrounds.vram[0x4f * 32..0x58 * 32]),
            original["window_frames"][format!("type{}", frame + 1)]["fnv1a32"]
                .as_u64()
                .unwrap() as u32
        );
        assert_eq!(
            hash(&video.backgrounds.vram[0x58 * 32..0x61 * 32]),
            original["window_frames"]["std"]["fnv1a32"]
                .as_u64()
                .unwrap() as u32
        );
        // Battle action/level-up windows load the same hardware tile order.
        let mut battle = crate::battle_sendout::backgrounds::Backgrounds::default();
        battle
            .adopt_post_intro_bg0(frame, video.sprites.palettes())
            .unwrap();
        battle.global_dma_tail();
        for base in [0x12, 0x22] {
            assert_eq!(
                &battle.vram[base * 32..(base + 9) * 32],
                &video.backgrounds.vram[0x4f * 32..0x58 * 32]
            );
        }
        let colors = firered_data::text_window_gen::USER_FRAME_PALETTES[usize::from(frame)];
        for (index, [r, g, b]) in colors.into_iter().enumerate() {
            assert_eq!(
                video.sprites.palettes().published[13 * 16 + index],
                u16::from(r >> 3) | u16::from(g >> 3) << 5 | u16::from(b >> 3) << 10
            );
        }
    }
    crate::battle::set_user_frame_type(0);
}

#[test]
fn refusal_prints_encoded_wait_and_keeps_its_window_until_parent_callback() {
    for speed in 0..3 {
        for reason in [Refusal::AlreadyInBattle, Refusal::NoEnergy] {
            let mon = Mon::new(firered_data::Pokedex::shared(), "SQUIRTLE", 20, &["TACKLE"]);
            let mut video = fixture(Some(0));
            video.vblank();
            let choose = pixels(&video);
            video.open_actions(false);
            video.vblank();
            video.refuse(&mon, reason, speed);
            let mut input = InputState::new();
            input.press(GbButton::A);
            assert!(video.run_text_tasks(&input, false).is_empty());
            let printer = video.menu_debug()["printer"].clone();
            assert_eq!(printer["painted"].as_array().unwrap().len(), 1);
            assert!(printer["raw"].as_array().unwrap().ends_with(&[
                serde_json::json!(252),
                serde_json::json!(9),
                serde_json::json!(255)
            ]));
            let mut waiting = false;
            for _ in 0..1500 {
                input.begin_frame();
                video.vblank();
                video.run_text_tasks(&input, false);
                if video.menu_debug()["printer"]["waiting_new_ab"] == true {
                    waiting = true;
                    break;
                }
            }
            assert!(waiting);
            for _ in 0..20 {
                input.begin_frame();
                video.vblank();
                assert!(video.run_text_tasks(&input, false).is_empty());
                assert!(
                    !video.refusal_finished(),
                    "held A must not acknowledge WAIT"
                );
            }
            input.begin_frame();
            input.press(GbButton::B);
            assert_eq!(
                video.run_text_tasks(&input, false),
                vec![crate::mail_message::Sound::Se(5)]
            );
            assert!(!video.refusal_finished(), "acknowledgement is not EOS");
            for _ in 0..12 {
                input.begin_frame();
                video.vblank();
                video.run_text_tasks(&input, false);
                if video.refusal_finished() {
                    break;
                }
            }
            assert!(video.refusal_finished());
            let message = pixels(&video);
            video.return_after_refusal();
            assert_eq!(pixels(&video), message, "parent writes do not bypass DMA");
            video.vblank();
            assert_eq!(pixels(&video), choose);
        }
    }
}
