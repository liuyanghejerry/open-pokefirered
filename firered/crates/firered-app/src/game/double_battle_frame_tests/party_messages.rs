//! Real Game input: choose an active/fainted member, watch the native printer,
//! acknowledge its control byte, then regain the unchanged party selection.
use super::party_icons::{fixture, tap};
use super::*;

fn menu(g: &FireRedGame) -> serde_json::Value {
    g.double_battle
        .as_ref()
        .unwrap()
        .required_party_debug()
        .unwrap()
}

fn capture(g: &mut FireRedGame, name: &str) {
    let before = menu(g);
    let rng = (g.rng.state(), g.rng.calls());
    let pixels = raster(g);
    assert_eq!(pixels, raster(g));
    assert_eq!(before, menu(g));
    assert_eq!(rng, (g.rng.state(), g.rng.calls()));
    if let Ok(path) = std::env::var("FIRERED_PARTY_MESSAGES_CAPTURE") {
        let path = std::path::Path::new(&path);
        std::fs::create_dir_all(path).unwrap();
        let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
        g.draw(&mut fb);
        fb.save_png(&path.join(format!("{name}.png"))).unwrap();
    }
}

#[test]
fn game_required_party_refusals_print_then_wait_for_fresh_ab_before_returning() {
    for speed in 0..3 {
        let mut g = fixture();
        g.text_speed = speed;
        for _ in 0..400 {
            if menu(&g)["phase"] == "Picking" {
                break;
            }
            g.update(&InputState::new());
        }
        assert_eq!(menu(&g)["phase"], "Picking");
        let turn = g.double_battle.as_ref().unwrap().turn;
        for (slot, label) in [(0, "active"), (5, "fainted")] {
            if slot != 0 {
                for _ in 0..5 {
                    tap(&mut g, GbButton::Down);
                }
            }
            assert_eq!(g.double_battle.as_ref().unwrap().cursor, slot);
            tap(&mut g, GbButton::A);
            assert_eq!(
                menu(&g)["backgrounds"]["menus"]["action"],
                serde_json::json!([0, 0])
            );
            if speed == 2 {
                capture(&mut g, &format!("{label}-actions"));
            }
            tap(&mut g, GbButton::A);
            assert_eq!(menu(&g)["refusal"], true);
            assert_eq!(
                menu(&g)["backgrounds"]["menus"]["printer"]["speed"],
                [7, 3, 0][usize::from(speed)]
            );
            let mut input = InputState::new();
            input.press(GbButton::A);
            let mut waiting = false;
            for _ in 0..1500 {
                let before = menu(&g)["backgrounds"].clone();
                g.update(&input);
                input.begin_frame();
                let after = menu(&g)["backgrounds"].clone();
                assert_eq!(after["menus"]["map"][1], before["menus"]["map"][0]);
                assert_eq!(
                    after["menus"]["message_pixels"][1],
                    before["menus"]["message_pixels"][0]
                );
                assert_eq!(menu(&g)["refusal"], true);
                assert_eq!(g.double_battle.as_ref().unwrap().cursor, slot);
                if after["menus"]["printer"]["waiting_new_ab"] == true {
                    waiting = true;
                    break;
                }
            }
            assert!(waiting, "original PAUSE_UNTIL_PRESS must run");
            for _ in 0..24 {
                g.update(&input);
                input.begin_frame();
                assert_eq!(menu(&g)["refusal"], true);
                assert_eq!(
                    menu(&g)["backgrounds"]["menus"]["printer"]["waiting_new_ab"],
                    true
                );
            }
            if speed == 2 {
                capture(&mut g, &format!("{label}-refusal"));
            }
            input.release(GbButton::A);
            g.update(&input);
            input.begin_frame();
            input.press(GbButton::B);
            g.update(&input);
            assert_eq!(
                menu(&g)["refusal"],
                true,
                "acknowledgement does not run EOS recursively"
            );
            for _ in 0..20 {
                input.begin_frame();
                g.update(&input);
                if menu(&g)["backgrounds"]["menus"]["printer"]["active"] == false {
                    break;
                }
            }
            assert_eq!(menu(&g)["backgrounds"]["menus"]["printer"]["active"], false);
            assert_eq!(
                menu(&g)["refusal"],
                true,
                "priority-0 parent has not observed priority-1 EOS yet"
            );
            input.begin_frame();
            g.update(&input);
            assert_eq!(menu(&g)["refusal"], false);
            assert!(menu(&g)["action_cursor"].is_null());
            assert_eq!(menu(&g)["backgrounds"]["menus"]["prompt"], "Choose");
            input.begin_frame();
            g.update(&input); // publish the restored Choose window
            assert_eq!(g.double_battle.as_ref().unwrap().cursor, slot);
            assert_eq!(g.double_battle.as_ref().unwrap().turn, turn);
            if speed == 2 {
                capture(&mut g, &format!("{label}-returned"));
            }
        }
    }
}

#[test]
fn game_required_party_keeps_summary_action_through_fade_and_rebuilds_it_after_return() {
    let mut g = fixture();
    for _ in 0..400 {
        if menu(&g)["phase"] == "Picking" {
            break;
        }
        g.update(&InputState::new());
    }
    assert_eq!(menu(&g)["phase"], "Picking");
    for key in [GbButton::Down, GbButton::Down, GbButton::A, GbButton::Down] {
        tap(&mut g, key);
    }
    assert_eq!(g.double_battle.as_ref().unwrap().cursor, 2);
    assert_eq!(
        menu(&g)["backgrounds"]["menus"]["action"],
        serde_json::json!([0, 1])
    );
    let mut input = InputState::new();
    input.press(GbButton::A);
    g.update(&input);
    assert_eq!(
        menu(&g)["visible_summary_fade"],
        serde_json::json!([0, 0]),
        "BeginNormalPaletteFade publishes its first pass immediately"
    );
    let mut saw_unpublished_pass = false;
    for _ in 0..80 {
        let before = menu(&g);
        assert_eq!(
            before["backgrounds"]["menus"]["action"],
            serde_json::json!([0, 1]),
            "SUMMARY does not remove the original action window before fading"
        );
        g.update(&InputState::new());
        let after = menu(&g);
        assert_eq!(
            after["visible_summary_fade"], before["summary_fade"],
            "ordinary fade passes become visible at the next VBlank"
        );
        if after["backgrounds"].is_null() {
            break;
        }
        saw_unpublished_pass |= after["visible_summary_fade"] != after["summary_fade"];
    }
    assert!(saw_unpublished_pass);
    assert!(menu(&g)["backgrounds"].is_null());
    for _ in 0..400 {
        if g.double_battle.as_ref().unwrap().debug_phase() == "summary" {
            break;
        }
        g.update(&InputState::new());
    }
    assert_eq!(g.double_battle.as_ref().unwrap().debug_phase(), "summary");
    tap(&mut g, GbButton::B);
    for _ in 0..400 {
        if !menu(&g)["backgrounds"].is_null() {
            break;
        }
        g.update(&InputState::new());
    }
    let loaded = menu(&g);
    assert!(loaded["backgrounds"]["menus"]["action"].is_null());
    assert_eq!(loaded["backgrounds"]["menus"]["prepare_actions"], false);
    assert_eq!(loaded["backgrounds"]["menus"]["prompt"], "DoWhat");
    assert_eq!(loaded["visible_summary_fade"], serde_json::json!([16, 16]));
    g.update(&InputState::new());
    let first_callback = menu(&g);
    assert_eq!(
        first_callback["backgrounds"]["menus"]["action"],
        serde_json::json!([0, 0]),
        "Task_TryCreateSelectionWindow runs on the next CB2, during fade-in"
    );
    assert_eq!(
        first_callback["backgrounds"]["menus"]["map"][1],
        loaded["backgrounds"]["menus"]["map"][0]
    );
    assert_ne!(
        first_callback["backgrounds"]["menus"]["map"][0],
        first_callback["backgrounds"]["menus"]["map"][1],
        "the action window's map has not passed through DMA yet"
    );
    for _ in 0..80 {
        let before = menu(&g);
        g.update(&InputState::new());
        let after = menu(&g);
        assert_eq!(after["visible_summary_fade"], before["summary_fade"]);
        assert_eq!(
            after["backgrounds"]["menus"]["map"][1],
            before["backgrounds"]["menus"]["map"][0]
        );
        if after["summary_fade"].is_null() {
            break;
        }
    }
    assert!(menu(&g)["summary_fade"].is_null());
    assert_eq!(menu(&g)["action_cursor"], 0);
    assert_eq!(g.double_battle.as_ref().unwrap().cursor, 2);
    capture(&mut g, "summary-returned");
}
