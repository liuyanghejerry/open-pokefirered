use super::*;
use dotzuki_engine::render_config::RenderConfig;

fn callback(b: &mut Battle, input: &InputState) {
    b.update(Pokedex::shared(), &TypeChart::load(), input);
    b.dex_registration_vblank();
}
fn tap(b: &mut Battle, key: GbButton) {
    callback(b, &InputState::new());
    let mut edge = InputState::new();
    edge.press(key);
    callback(b, &edge);
    callback(b, &InputState::new());
}
fn wait(b: &mut Battle, done: impl Fn(&Battle) -> bool) {
    for _ in 0..1200 {
        if done(b) {
            return;
        }
        callback(b, &InputState::new());
    }
    panic!(
        "native capture readiness: phase={} printer={:?}",
        b.debug_phase(),
        b.native_text_debug()
    );
}
fn pixels(b: &mut Battle) -> Vec<u8> {
    let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
    b.draw(&mut fb);
    (120..152)
        .flat_map(|y| fb.data[(y * 240 + 8) * 4..(y * 240 + 232) * 4].to_vec())
        .collect()
}
fn fixture(full: bool) -> Battle {
    let dex = Pokedex::shared();
    let mut party = vec![Mon::new(dex, "BLASTOISE", 70, &["SPLASH"])];
    if full {
        while party.len() < 6 {
            party.push(party[0].clone());
        }
    }
    let mut b = Battle::new(dex, party, "RATTATA", 7, 3);
    b.text_speed = 2;
    b.caught_new_dex = false;
    if full {
        b.transfer_line = Some("host PC selection pending".into());
    }
    b.start_ball_anim(
        "MASTER_BALL".into(),
        firered_data::CatchOutcome::Caught,
        false,
        false,
    );
    b.finish_ball_throw(dex);
    b
}
fn nickname_ready(b: &mut Battle) {
    wait(b, |b| {
        b.native_text_debug()
            .is_some_and(|p| p["string_id"] == 267 && p["waiting_new_ab"] == true)
    });
    tap(b, GbButton::B);
    wait(b, |b| {
        b.native_text_debug()
            .is_some_and(|p| p["string_id"] == 269 && p["input_ready"] == true)
    });
}
#[test]
fn no_nickname_give_and_end_retain_the_actual_published_window() {
    let mut b = fixture(false);
    nickname_ready(&mut b);
    let previous = pixels(&mut b);
    let snapshot = b.caught.clone().unwrap();
    tap(&mut b, GbButton::B);
    assert!(!b.caught_delivery_pending()); // case4 has only branched.
    callback(&mut b, &InputState::new()); // givecaughtmon.
    assert!(b.caught_delivery_pending());
    assert_eq!(b.outcome, None);
    assert!(!b.is_over());
    assert_eq!(b.native_text_debug().unwrap()["string_id"], 269);
    assert_eq!(
        pixels(&mut b),
        previous,
        "NO/GiveCaughtMon/End cannot free or redraw B_WIN_MSG"
    );
    assert_eq!(b.take_caught_delivery_request(), Some(snapshot));
    assert!(
        b.take_caught_delivery_request().is_none(),
        "award exactly once"
    );
    for _ in 0..5 {
        callback(&mut b, &InputState::new());
        assert_eq!(pixels(&mut b), previous);
    }
    assert_eq!(b.outcome, Some(BattleOutcome::Caught));
    assert!(b.is_over());
}
#[test]
fn all_four_pc_strings_keep_one_raw_window_and_waitmessage_counts_only_after_controller_done() {
    for bill in [false, true] {
        for full in [false, true] {
            let mut b = fixture(true);
            nickname_ready(&mut b);
            let prior = pixels(&mut b);
            let caught = b.caught.clone().unwrap();
            callback(&mut b, &InputState::new());
            let mut no = InputState::new();
            no.press(GbButton::B);
            callback(&mut b, &no); // case1 records NO.
            assert!(!b.caught_delivery_pending());
            callback(&mut b, &InputState::new()); // case4 branches.
            assert!(!b.caught_delivery_pending());
            callback(&mut b, &InputState::new()); // givecaughtmon.
            assert_eq!(pixels(&mut b), prior, "host handoff must retain269");
            assert!(b.caught_delivery_pending());
            assert!(!b.is_over());
            let pc = crate::battle_text::pc_transfer_text("NEW", "RATTATA", "OLD", bill, full);
            let id = 367 + u16::from(bill) + 2 * u16::from(full);
            assert_eq!(pc.string_id, id);
            let original:serde_json::Value=serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"),
                "/../../../assets/recreation-navel-rock/drafts/capture-tail-window-next-001/pc-template-original-proof.json"))).unwrap();
            let hex = original["entries"][usize::from(id - 367)]["qa_expanded_raw_hex"]
                .as_str()
                .unwrap();
            let expected_raw: Vec<u8> = (0..hex.len())
                .step_by(2)
                .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap())
                .collect();
            assert_eq!(
                pc.raw, expected_raw,
                "complete original ROM-matched template and native STR_VAR bytes"
            );
            assert_eq!(pc.raw.iter().filter(|b| **b == 0xfb).count(), 1);
            assert_eq!(pc.raw.last(), Some(&0xff));
            b.set_caught_pc_transfer_message(pc);
            assert_eq!(
                pixels(&mut b),
                prior,
                "table selection is not VRAM publication"
            );
            assert_eq!(b.take_caught_delivery_request(), Some(caught));
            assert!(b.take_caught_delivery_request().is_none());
            // This is the next actual CB1 printfromtable, with its own CB2 glyph.
            b.update_main_callback(Pokedex::shared(), &TypeChart::load(), &InputState::new());
            b.native_text_printer(&InputState::new(), false);
            assert_eq!(
                pixels(&mut b),
                prior,
                "registration/glyph stays CPU until VBlank"
            );
            b.dex_registration_vblank();
            assert_ne!(pixels(&mut b), prior);
            assert_eq!(b.native_text_debug().unwrap()["string_id"], id);
            wait(&mut b, |b| b.caught_pc_page_waits_for_input());
            for _ in 0..5 {
                callback(&mut b, &InputState::new());
                assert!(b.caught_pc_page_waits_for_input());
                assert_eq!(b.native_message_wait, Some(0));
                assert!(!b.is_over());
            }
            tap(&mut b, GbButton::B);
            let mut increments = 0;
            for _ in 0..1200 {
                let complete = b.native_text.as_ref().unwrap().complete();
                let before = b.native_message_wait.unwrap();
                let mut edge = InputState::new();
                if before == 1 || before == 5 {
                    edge.press(GbButton::A);
                }
                callback(&mut b, &edge);
                if complete {
                    increments += 1;
                    assert_eq!(
                        b.native_message_wait,
                        Some(if before + 1 >= 64 { 0 } else { before + 1 })
                    );
                } else {
                    assert_eq!(
                        b.native_message_wait,
                        Some(0),
                        "no waitmessage count while controller owns printer"
                    );
                }
                if increments < 64 {
                    assert!(!b.is_over(), "freshAB cannot shortcut original waitmessage");
                }
                if increments == 64 {
                    break;
                }
            }
            assert_eq!(
                increments, 64,
                "original ++counter>=64 grants exactly64 callbacks"
            );
            assert_eq!(
                b.native_message_wait,
                Some(0),
                "original Cmd_waitmessage resets counter on completion"
            );
            assert_eq!(b.native_text_debug().unwrap()["string_id"], id);
            let last = pixels(&mut b);
            for _ in 0..6 { // goto, setbyte, two AFs, finishturn, finish-battle.
                assert!(!b.is_over());
                callback(&mut b, &InputState::new());
                assert_eq!(pixels(&mut b), last, "ending retains last published PC window");
            }
            assert!(b.is_over());
            assert_eq!(b.outcome, Some(BattleOutcome::Caught));
        }
    }
}
