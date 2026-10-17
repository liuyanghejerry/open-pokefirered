//! Independent complete original C output, not expectations exported by Rust.
use super::*;

fn input(keys: usize) -> InputState {
    let mut input = InputState::new();
    for button in GbButton::ALL {
        if keys & button.bit_mask() as usize != 0 {
            input.press(button);
        }
    }
    input
}

fn mode(value: usize) -> Mode {
    match value {
        2 => Mode::SelectMove,
        3 => Mode::ForgetMove,
        _ => panic!("unexpected original mode {value}"),
    }
}

fn phase(value: usize) -> Phase {
    match value {
        0 => Phase::FadeInStart,
        1 => Phase::FadeInWait,
        2 => Phase::Input,
        3 => Phase::Buffer,
        4 => Phase::Upload,
        5 => Phase::HmWarning,
        6 => Phase::AnswerLatch,
        7 => Phase::FadeOutWait,
        255 => Phase::Done,
        _ => panic!("unexpected original task state {value}"),
    }
}

fn moves(mask: usize, incoming: bool) -> [bool; 5] {
    [
        mask & 1 != 0,
        mask & 2 != 0,
        mask & 4 != 0,
        mask & 8 != 0,
        incoming,
    ]
}

fn col<'a>(headers: &[&str], values: &[&'a str], name: &str) -> &'a str {
    values[headers.iter().position(|&h| h == name).unwrap()]
}

fn n(headers: &[&str], values: &[&str], name: &str) -> usize {
    col(headers, values, name).parse().unwrap()
}

fn original_event(requests: &str) -> SelectionEvent {
    if requests.contains("Free:sMonSummaryScreen") {
        SelectionEvent::Destroy
    } else if requests.contains("Fade:16:0") {
        SelectionEvent::BeginFadeIn
    } else if requests.contains("Fade:0:16") {
        SelectionEvent::BeginFadeOut
    } else if requests.contains("CrySpy") {
        SelectionEvent::PlayCry
    } else if requests.contains("HmWarning") {
        SelectionEvent::HmWarning
    } else if requests.contains("PrintRightSpy") {
        SelectionEvent::Buffer
    } else if requests.contains("RequestWindow") {
        SelectionEvent::Upload
    } else {
        SelectionEvent::None
    }
}

#[test]
fn select_and_forget_decisions_match_all_original_slots_keys_and_hm_rules() {
    let mut lines = include_str!("../tests/fixtures/summary_selection_mode_original.csv").lines();
    let headers: Vec<_> = lines.next().unwrap().split(',').collect();
    let mut count = 0;
    for line in lines {
        let c: Vec<_> = line.split(',').collect();
        let mode = mode(n(&headers, &c, "mode"));
        let mask = n(&headers, &c, "mask");
        let mut task = SelectionTask::new(mode);
        task.phase = Phase::Input;
        task.cursor = n(&headers, &c, "cursor_before");
        let result = task.tick(
            &input(n(&headers, &c, "new_keys")),
            moves(mask, false),
            [false, mask & 2 != 0, false, false],
            false,
            false,
        );
        assert_eq!(
            task.source_state(),
            Some(n(&headers, &c, "state_after") as u8),
            "{line}"
        );
        assert_eq!(task.cursor, n(&headers, &c, "cursor_after"), "{line}");
        let answer = n(&headers, &c, "result_slot");
        let answer = (answer != 65535).then_some(answer);
        assert_eq!(task.answer, answer, "{line}");
        assert_eq!(task.picked, answer.unwrap_or(0), "{line}");
        assert_eq!(
            result.select_sounds as usize,
            n(&headers, &c, "se_select"),
            "{line}"
        );
        assert_eq!(
            usize::from(result.failure_sound),
            n(&headers, &c, "se_failure"),
            "{line}"
        );
        assert_eq!(
            result.event,
            SelectionEvent::None,
            "the decision only latches internal ownership: {line}"
        );
        assert!(
            result.answer.is_none(),
            "deliver only after the original fade/cleanup: {line}"
        );
        count += 1;
    }
    assert_eq!(count, 2400);
}

#[test]
fn all_original_task_states_match_palette_link_gates_and_request_events() {
    let mut lines = include_str!("../tests/fixtures/summary_selection_busy_original.csv").lines();
    let headers: Vec<_> = lines.next().unwrap().split(',').collect();
    let mut count = 0;
    for line in lines {
        let c: Vec<_> = line.split(',').collect();
        let mode = mode(n(&headers, &c, "mode"));
        let mut task = SelectionTask::new(mode);
        task.phase = phase(n(&headers, &c, "state_before"));
        task.cursor = n(&headers, &c, "cursor_before");
        task.picked = n(&headers, &c, "picked_before");
        let before = n(&headers, &c, "answer_before");
        task.answer = (before != 65535).then_some(before);
        let result = task.tick(
            &input(n(&headers, &c, "new_keys")),
            moves(3, mode == Mode::SelectMove),
            [false, true, false, false],
            n(&headers, &c, "palette_active") != 0,
            n(&headers, &c, "busy_link") != 0 || n(&headers, &c, "busy_max") != 0,
        );
        let expected = phase(n(&headers, &c, "state_after"));
        assert_eq!(task.phase, expected, "{line}");
        assert_eq!(
            task.source_state().is_some(),
            n(&headers, &c, "screen_live") != 0,
            "{line}"
        );
        assert_eq!(task.cursor, n(&headers, &c, "cursor_after"), "{line}");
        assert_eq!(task.picked, n(&headers, &c, "picked_after"), "{line}");
        let answer = n(&headers, &c, "answer_after");
        assert_eq!(task.answer, (answer != 65535).then_some(answer), "{line}");
        assert_eq!(
            result.select_sounds as usize,
            n(&headers, &c, "se_select"),
            "{line}"
        );
        assert_eq!(
            usize::from(result.failure_sound),
            n(&headers, &c, "se_failure"),
            "{line}"
        );
        assert_eq!(
            result.event,
            original_event(col(&headers, &c, "events")),
            "{line}"
        );
        assert_eq!(
            result.answer,
            if expected == Phase::Done {
                task.answer
            } else {
                None
            },
            "{line}"
        );
        count += 1;
    }
    assert_eq!(
        count, 4096,
        "all 0..7 source states × two modes × link/max/DMA × palette active × key combinations"
    );
}

#[test]
fn full_original_select_forget_flows_latch_then_fade_and_deliver_after_cleanup() {
    let mut lines =
        include_str!("../tests/fixtures/summary_selection_mode_flow_original.csv").lines();
    let headers: Vec<_> = lines.next().unwrap().split(',').collect();
    let mut current = None;
    let mut task = SelectionTask::new(Mode::SelectMove);
    let mut callbacks = 0;
    let mut cases = 0;
    for line in lines {
        let c: Vec<_> = line.split(',').collect();
        if col(&headers, &c, "phase") != "callback_end" {
            continue;
        }
        let name = col(&headers, &c, "case");
        if current != Some(name) {
            current = Some(name);
            cases += 1;
            task = SelectionTask::new(if name.starts_with("forget_") {
                Mode::ForgetMove
            } else {
                Mode::SelectMove
            });
        }
        assert_eq!(
            task.source_state(),
            Some(n(&headers, &c, "select_before") as u8),
            "before {line}"
        );
        assert_eq!(
            task.cursor,
            n(&headers, &c, "cursor_before"),
            "before {line}"
        );
        assert_eq!(task.picked, n(&headers, &c, "pick_before"), "before {line}");
        let result = task.tick(
            &input(n(&headers, &c, "new_keys")),
            moves(3, task.mode == Mode::SelectMove),
            [false, true, false, false],
            n(&headers, &c, "palette_active") != 0,
            n(&headers, &c, "busy_link") != 0 || n(&headers, &c, "busy_max") != 0,
        );
        let live = n(&headers, &c, "screen_live") != 0;
        assert_eq!(
            task.source_state(),
            live.then_some(n(&headers, &c, "select_after") as u8),
            "after {line}"
        );
        assert_eq!(task.cursor, n(&headers, &c, "cursor_after"), "{line}");
        assert_eq!(task.picked, n(&headers, &c, "pick_after"), "{line}");
        let slot = n(&headers, &c, "result_slot");
        assert_eq!(task.answer, (slot != 65535).then_some(slot), "{line}");
        assert_eq!(
            result.event,
            original_event(col(&headers, &c, "events")),
            "{line}"
        );
        assert_eq!(
            result.select_sounds as usize,
            n(&headers, &c, "se_select"),
            "{line}"
        );
        assert_eq!(
            usize::from(result.failure_sound),
            n(&headers, &c, "se_failure"),
            "{line}"
        );
        assert_eq!(
            result.answer,
            if live { None } else { Some(slot) },
            "answers leave only with Destroy: {line}"
        );
        callbacks += 1;
    }
    assert_eq!(
        (cases, callbacks),
        (5, 66),
        "all 132 original callback/VBlank rows, 66 actual task callbacks"
    );
}

#[test]
fn external_lifecycle_uses_original_decision_then_returns_without_an_internal_fade() {
    let mut lines = include_str!("../tests/fixtures/summary_selection_mode_original.csv").lines();
    let headers: Vec<_> = lines.next().unwrap().split(',').collect();
    let mut checked = 0;
    for line in lines {
        let c: Vec<_> = line.split(',').collect();
        if n(&headers, &c, "state_after") != 6 {
            continue;
        }
        let mode = mode(n(&headers, &c, "mode"));
        let mask = n(&headers, &c, "mask");
        let mut task = SelectionTask::external(mode, n(&headers, &c, "cursor_before"), 0);
        let result = task.tick(
            &input(n(&headers, &c, "new_keys")),
            moves(mask, false),
            [false, mask & 2 != 0, false, false],
            false,
            false,
        );
        let slot = n(&headers, &c, "result_slot");
        assert_eq!(result.event, SelectionEvent::Answer, "{line}");
        assert_eq!(result.answer, Some(slot), "{line}");
        assert_eq!(task.answer, Some(slot), "{line}");
        assert_eq!(
            task.source_state(),
            None,
            "the external owner has received its continuation: {line}"
        );
        let next = task.tick(&input(0), moves(mask, false), [false; 4], false, false);
        assert_eq!(
            next,
            SelectionTick::default(),
            "never begin a second fade: {line}"
        );
        checked += 1;
    }
    assert_eq!(checked, 434, "every original accepted/CANCEL decision");
}

#[test]
fn warning_text_matches_the_original_glyph_bytes_and_line_break() {
    let line = include_str!("../tests/fixtures/summary_selection_glyphs_original.csv")
        .lines()
        .find(|line| line.starts_with("gText_PokeSum_HmMovesCantBeForgotten,"))
        .unwrap();
    let c: Vec<_> = line.split(',').collect();
    let mut decoded = String::new();
    for pair in c[1].as_bytes().chunks_exact(2) {
        let byte = u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap();
        decoded.push(match byte {
            0 => ' ',
            0xad => '.',
            0xb4 => '\'',
            0xfe => '\n',
            0xff => break,
            0xbb..=0xd4 => (b'A' + (byte - 0xbb)) as char,
            0xd5..=0xee => (b'a' + (byte - 0xd5)) as char,
            _ => panic!("unexpected original warning glyph {byte:x}"),
        });
    }
    assert_eq!(HM_WARNING_TEXT, decoded);
    assert_eq!(HM_WARNING_TEXT, c[2].replace("\\n", "\n"));
}
