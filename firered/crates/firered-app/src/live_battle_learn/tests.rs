use super::*;
use dotzuki_engine::render::Rgba;

fn prompt() -> Prompt {
    Prompt::new(
        "FLAME".into(),
        "SMOKESCREEN".into(),
        Policy {
            text_speed: 2,
            ..Default::default()
        },
        None,
    )
}

fn keys(buttons: &[GbButton]) -> InputState {
    let mut input = InputState::new();
    for &button in buttons {
        input.press(button);
    }
    input
}

fn frame(prompt: &mut Prompt, input: &InputState) -> Effects {
    frame_with_audio(prompt, input, false)
}

fn frame_with_audio(prompt: &mut Prompt, input: &InputState, se_playing: bool) -> Effects {
    prompt.vblank();
    let effects = prompt.cb1(input, false);
    prompt.printer(input, se_playing);
    assert!(prompt.projection()["text"]["error"].is_null());
    effects
}

fn result_prompt(old: Option<&str>) -> Prompt {
    let mut p = prompt();
    reach(&mut p, Phase::DeleteInput);
    frame(&mut p, &keys(&[GbButton::A]));
    frame(&mut p, &InputState::new());
    p.release_window_for_summary();
    p.begin_result(old.map(str::to_owned));
    p
}

fn wait_for_result_confirmation(p: &mut Prompt, id: u16) {
    for _ in 0..1200 {
        if p.projection()["text"]["waiting_new_ab"] == true {
            assert_eq!(p.projection()["text"]["string_id"], id);
            return;
        }
        assert!(frame(p, &InputState::new()).request.is_none());
    }
    panic!(
        "result printer {id} did not reach its original paragraph: {}",
        p.projection()
    );
}

#[test]
fn accepted_result_uses_original_paragraphs_se_wait_and_64_callback_delay() {
    let mut p = result_prompt(Some("SCRATCH"));
    frame(&mut p, &InputState::new());
    assert_eq!(p.projection()["text"]["string_id"], 219);
    assert_eq!(p.projection()["text"]["delay_counter"], 31);
    for _ in 0..31 {
        frame(&mut p, &keys(&[GbButton::A]));
        assert_eq!(p.projection()["text"]["pen"], serde_json::json!([2, 2]));
    }
    for (id, next) in [
        (219, Phase::Forgot),
        (19, Phase::And),
        (220, Phase::BufferLearned),
    ] {
        wait_for_result_confirmation(&mut p, id);
        assert_eq!(p.phase, next);
        let mut held = keys(&[GbButton::A]);
        held.begin_frame();
        for _ in 0..20 {
            frame(&mut p, &held);
        }
        assert_eq!(p.projection()["text"]["waiting_new_ab"], true);
        frame(&mut p, &keys(&[GbButton::B]));
        // CompleteOnInactiveTextPrinter still owns the exec flag here.
        assert_eq!(p.phase, next);
        if id != 220 {
            for _ in 0..20 {
                if p.projection()["text"]["string_id"] != id {
                    break;
                }
                assert!(frame(&mut p, &InputState::new()).request.is_none());
            }
            assert_ne!(p.projection()["text"]["string_id"], id);
        }
    }
    reach(&mut p, Phase::Fanfare);
    assert_eq!(
        frame(&mut p, &InputState::new()).request,
        Some(Request::Fanfare)
    );
    assert_eq!(
        p.projection()["text"]["string_id"],
        220,
        "fanfare precedes the next print command"
    );
    frame_with_audio(&mut p, &InputState::new(), true);
    for _ in 0..300 {
        frame_with_audio(&mut p, &InputState::new(), true);
    }
    assert_eq!(p.projection()["text"]["string_id"], 15);
    assert_eq!(
        p.projection()["text"]["state"],
        5,
        "WAIT_SE observes the real SE service"
    );
    assert_eq!(p.wait, 0);
    wait_for_result_confirmation(&mut p, 15);
    frame(&mut p, &keys(&[GbButton::A]));
    for _ in 0..20 {
        if p.wait == 1 {
            break;
        }
        frame(&mut p, &InputState::new());
    }
    assert_eq!(p.wait, 1);
    for expected in 2..64 {
        assert!(frame(&mut p, &keys(&[GbButton::A])).request.is_none());
        assert_eq!(p.wait, expected, "fresh keys cannot skip waitmessage");
    }
    frame(&mut p, &InputState::new());
    assert_eq!(p.phase, Phase::UpdateChoice);
    assert_eq!(
        frame(&mut p, &InputState::new()).request,
        Some(Request::UpdateChoice)
    );
    assert!(
        frame(&mut p, &InputState::new()).request.is_none(),
        "goto is its own callback"
    );
    assert_eq!(
        frame(&mut p, &InputState::new()).request,
        Some(Request::Complete)
    );
}

#[test]
fn declined_result_waits_for_native_paragraph_without_fanfare_or_learn_delay() {
    let mut p = result_prompt(None);
    wait_for_result_confirmation(&mut p, 21);
    let mut expected = crate::battle_text::expanded("FLAME did not learn\nSMOKESCREEN.");
    expected.extend([0xfb, 0xff]);
    assert_eq!(
        p.text
            .as_ref()
            .unwrap()
            .debug_original_bytes_for_name_test(),
        expected
    );
    frame(&mut p, &keys(&[GbButton::A]));
    let mut completed = false;
    for _ in 0..10 {
        assert_eq!(p.wait, 0);
        if let Some(request) = frame(&mut p, &InputState::new()).request {
            assert_eq!(request, Request::Complete);
            completed = true;
            break;
        }
    }
    assert!(completed);
}

fn reach(prompt: &mut Prompt, phase: Phase) {
    for _ in 0..2000 {
        if prompt.phase == phase {
            return;
        }
        let input = if prompt.projection()["text"]["waiting_new_ab"] == true {
            keys(&[GbButton::A])
        } else {
            InputState::new()
        };
        assert!(frame(prompt, &input).request.is_none());
    }
    panic!(
        "learning phase {phase:?} not reached: {}",
        prompt.projection()
    );
}

#[test]
fn original_learning_strings_retain_paragraphs_pause_and_native_names() {
    let policy = Policy::default();
    for (id, display, suffix) in [
        (
            16,
            "ÉVE♀ is trying to\nlearn SMOKESCREEN.",
            &[0xfb, 0xff][..],
        ),
        (
            17,
            "But, ÉVE♀ can't learn\nmore than four moves.",
            &[0xfb, 0xff][..],
        ),
        (
            18,
            "Delete a move to make\nroom for SMOKESCREEN?",
            &[0xff][..],
        ),
        (319, "HM moves can't be\nforgotten now.", &[0xfb, 0xff][..]),
    ] {
        let mut expected = crate::battle_text::expanded(display);
        expected.extend(suffix);
        assert_eq!(
            learning::message(id, "ÉVE♀", "SMOKESCREEN", policy)
                .debug_original_bytes_for_name_test(),
            expected
        );
    }
    let mut expected = vec![0xfc, 8, 32];
    expected.extend(crate::battle_text::expanded("Stop learning\nSMOKESCREEN?"));
    expected.push(0xff);
    assert_eq!(
        learning::message(20, "FLAME", "SMOKESCREEN", policy).debug_original_bytes_for_name_test(),
        expected
    );
}

#[test]
fn native_intro_needs_fresh_confirmation_and_eos_controller_before_choice() {
    let mut p = prompt();
    for id in [16, 17] {
        for _ in 0..400 {
            frame(&mut p, &InputState::new());
        }
        assert_eq!(p.projection()["text"]["string_id"], id);
        assert_eq!(p.projection()["text"]["waiting_new_ab"], true);
        assert_eq!(p.choice, None);
        let mut held = keys(&[GbButton::A]);
        held.begin_frame();
        for _ in 0..20 {
            frame(&mut p, &held);
        }
        assert_eq!(
            p.projection()["text"]["string_id"],
            id,
            "held A cannot confirm a paragraph"
        );
        frame(&mut p, &keys(&[GbButton::A]));
        assert_eq!(
            p.projection()["text"]["string_id"],
            id,
            "same CB1 cannot see this CB2's clear"
        );
        for _ in 0..4 {
            frame(&mut p, &InputState::new());
        }
    }
    // At native EOS, the pending controller remains busy until next CB1.
    for _ in 0..500 {
        if p.projection()["text"]["active"] == false {
            break;
        }
        frame(&mut p, &InputState::new());
    }
    assert_eq!(p.projection()["text"]["string_id"], 18);
    assert_eq!(p.projection()["text"]["controller_pending"], true);
    assert_eq!(p.phase, Phase::WaitDelete);
    for phase in [
        Phase::WaitDelete,
        Phase::ResetDelete,
        Phase::CreateDelete,
        Phase::DeleteInput,
    ] {
        assert!(frame(&mut p, &keys(&[GbButton::A])).request.is_none());
        assert_eq!(
            p.phase, phase,
            "ACK, waitstate, setbyte, then create; none consumes A"
        );
    }
    assert_eq!(
        frame(&mut p, &keys(&[GbButton::A, GbButton::B])).request,
        Some(Request::BeginSummaryFade),
        "learning uses A before B, unlike the capture nickname command"
    );
}

#[test]
fn decline_clear_stop_pause_and_retry_follow_separate_source_callbacks() {
    let mut p = prompt();
    reach(&mut p, Phase::DeleteInput);
    let effects = frame(&mut p, &keys(&[GbButton::Up, GbButton::Down, GbButton::A]));
    assert_eq!(effects.selections, 2);
    assert!(effects.request.is_none());
    assert_eq!(p.phase, Phase::Decline);
    assert_eq!(p.choice, Some(1), "NO keeps the window until state4");
    frame(&mut p, &InputState::new());
    assert_eq!(p.choice, None);
    assert_eq!(p.projection()["text"]["string_id"], 18);
    frame(&mut p, &InputState::new());
    assert_eq!(p.projection()["text"]["string_id"], 20);
    assert_eq!(p.projection()["text"]["state"], 6);
    assert_eq!(
        p.projection()["text"]["delay_counter"],
        31,
        "RenderFont repeats after FC08 and consumes the first pause tick in this CB2"
    );
    for _ in 0..31 {
        frame(&mut p, &keys(&[GbButton::A]));
        assert_eq!(
            p.projection()["text"]["pen"],
            serde_json::json!([2, 2]),
            "A cannot skip PAUSE 32"
        );
        assert_eq!(p.choice, None);
    }
    reach(&mut p, Phase::StopInput);
    assert!(frame(&mut p, &keys(&[GbButton::B])).request.is_none());
    assert_eq!(p.phase, Phase::BufferMove);
    reach(&mut p, Phase::DeleteInput);
    frame(&mut p, &keys(&[GbButton::B]));
    reach(&mut p, Phase::StopInput);
    assert!(frame(&mut p, &keys(&[GbButton::A, GbButton::B]))
        .request
        .is_none());
    assert_eq!(
        frame(&mut p, &InputState::new()).request,
        Some(Request::Stop)
    );
}

#[test]
fn hm_refusal_keeps_controller_busy_until_new_ab_and_later_reopens_summary() {
    let mut p = prompt();
    reach(&mut p, Phase::DeleteInput);
    assert_eq!(
        frame(&mut p, &keys(&[GbButton::A])).request,
        Some(Request::BeginSummaryFade)
    );
    assert_eq!(
        frame(&mut p, &InputState::new()).request,
        Some(Request::Summary)
    );
    p.release_window_for_summary();
    assert!(
        p.projection()["text"].is_null(),
        "Summary frees the old text window"
    );
    p.summary_rejected_hm(); // service boundary after actual Summary return
    for _ in 0..600 {
        assert!(frame(&mut p, &InputState::new()).request.is_none());
    }
    assert_eq!(p.projection()["text"]["waiting_new_ab"], true);
    assert_eq!(p.phase, Phase::WaitHm);
    frame(&mut p, &keys(&[GbButton::B]));
    assert_eq!(p.phase, Phase::WaitHm);
    let mut opened = false;
    for _ in 0..12 {
        if frame(&mut p, &InputState::new()).request == Some(Request::Summary) {
            opened = true;
            break;
        }
    }
    assert!(opened);
    p.summary_cancelled();
    assert_eq!(p.phase, Phase::Decline);
    reach(&mut p, Phase::StopInput);
}

#[test]
fn summary_handoff_polls_the_real_palette_owner_and_ignores_keys_during_fade() {
    let mut p = prompt();
    reach(&mut p, Phase::DeleteInput);
    assert_eq!(
        frame(&mut p, &keys(&[GbButton::A])).request,
        Some(Request::BeginSummaryFade)
    );
    for _ in 0..100 {
        assert!(p
            .cb1(&keys(&[GbButton::A, GbButton::B]), true)
            .request
            .is_none());
        assert!(p.fading_to_summary());
        assert!(p.projection()["text"]["window_allocated"] == true);
    }
    assert_eq!(
        p.cb1(&InputState::new(), false).request,
        Some(Request::Summary)
    );
    p.release_window_for_summary();
    assert!(p.projection()["text"].is_null());
}

#[test]
fn learning_window_uses_published_pixels_and_native_choice_coordinates() {
    let mut p = prompt();
    let bg = Rgba::rgb(255, 0, 255);
    let make_fb = || {
        FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(240, 160),
            bg,
        )
    };
    p.cb1(&InputState::new(), false); // buffer move
    p.cb1(&InputState::new(), false); // printstring
    let mut before = make_fb();
    p.draw(&mut before, None);
    p.printer(&InputState::new(), false);
    let mut queued = make_fb();
    p.draw(&mut queued, None);
    assert_eq!(
        queued.data, before.data,
        "draw cannot publish queued glyphs"
    );
    p.vblank();
    p.draw(&mut queued, None);
    assert_ne!(queued.data, before.data);
    let snapshot = p.projection();
    let pixels = queued.data.clone();
    p.draw(&mut queued, None);
    assert_eq!(queued.data, pixels);
    assert_eq!(p.projection(), snapshot, "render is read-only");
    let fill = firered_data::battle_bg::textbox_color(15);
    assert_eq!(
        queued.get_pixel(170, 145),
        Some(Rgba::rgb(fill[0], fill[1], fill[2]))
    );
    reach(&mut p, Phase::DeleteInput);
    p.vblank();
    let mut yes = make_fb();
    p.draw(&mut yes, None);
    assert!((184..192).any(|x| (64..72).any(|y| yes.get_pixel(x, y) != Some(bg))));
    assert_eq!(yes.get_pixel(162, 65), Some(bg));
    frame(&mut p, &keys(&[GbButton::Down]));
    let mut no = make_fb();
    p.draw(&mut no, None);
    assert_eq!(no.data, yes.data, "cursor transfer also waits for VBlank");
    p.vblank();
    p.draw(&mut no, None);
    assert!((192..200).any(|x| (72..104).any(|y| no.get_pixel(x, y) != yes.get_pixel(x, y))));
}
