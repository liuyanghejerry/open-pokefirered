//! Physical NPC -> Tutor -> Summary decision-boundary regression courses.
//! Original pokemon_summary_screen.c Task_InputHandler_SelectOrForgetMove:
//! state2 accepted A writes source slot to8005; B writes4; HM refusal does
//! neither. State6 starts the exit fade on the FOLLOWING callback. State7
//! destroys Summary only after that fade. No expected value comes from the
//! production latch getter or from a regenerated product trace.
//!
//! This is a child of field_flow.rs and reuses only its physical fixture,
//! keys, printer-ack and observation helpers. All writes end with initial
//! fixture construction; every later transition is a real Game.update.
use super::*;
use crate::summary_selection::Phase;

fn expect_tutor_var(g: &FireRedGame, expected: u16, context: &str) {
    assert_eq!(
        g.vars.get("VAR_0x8005"),
        expected,
        "{context}: original Summary decision boundary: {}",
        state(g)
    );
}

fn enter_summary_ready_with_unchanged_tutor_var(g: &mut FireRedGame, before: &Value) {
    enter(g, before);
    expect_tutor_var(g, 16, "Cape special selected tutor16");
    question(g, REPLACE);
    expect_tutor_var(g, 16, "replace question has no Summary answer");
    tap(g, GbButton::A);
    // The native WhichMove printer has a real FC09 wait. drive acknowledges
    // it physically, then stops at the FIRST Summary scene, before setup.
    drive(g, "Summary receives actual callback ownership", |g| {
        host(g)["scene"] == "Summary"
    });
    assert!(
        !summary_ready(g),
        "first Summary callback precedes real setup/input"
    );
    for _ in 0..512 {
        expect_tutor_var(g, 16, "Summary setup/fade-in must not answer");
        expect_payload(g, before);
        let menu = g.menu.as_ref().unwrap();
        assert!(menu.summary_selection_return.is_none());
        assert!(menu
            .summary_selection_task
            .as_ref()
            .is_none_or(|t| t.answer.is_none()));
        if summary_ready(g) {
            assert_eq!(menu.summary_cursor_row, 0);
            return;
        }
        idle(g);
    }
    panic!("Summary setup did not reach input: {}", state(g));
}

fn assert_same_callback_latch(g: &FireRedGame, answer: usize) {
    expect_tutor_var(g, answer as u16, "accepted key callback, before fade");
    assert_eq!(host(g)["scene"], "Summary");
    let menu = g.menu.as_ref().unwrap();
    assert!(menu.summary_selection_setup.is_none());
    assert!(
        menu.summary_selection_return.is_none(),
        "not destroyed/returned yet"
    );
    let task = menu.summary_selection_task.as_ref().unwrap();
    assert_eq!(
        task.phase,
        Phase::AnswerLatch,
        "native state6, not fade state7"
    );
    assert_eq!(task.answer, Some(answer));
    assert!(
        !menu
            .summary_palette_fade
            .as_ref()
            .is_some_and(|fade| fade.active()),
        "state2 decision callback must not recursively run state6 fade"
    );
    assert_eq!(g.vars.get("VAR_RESULT"), 0);
    no_flags(g);
}

fn preserve_answer_through_fade_and_return_init(
    g: &mut FireRedGame,
    before: &Value,
    answer: u16,
    expected_party_task: &str,
) {
    // Exactly the next callback starts the original exit fade.
    idle(g);
    expect_tutor_var(g, answer, "next Summary state6 starts fade");
    assert_eq!(host(g)["scene"], "Summary");
    let menu = g.menu.as_ref().unwrap();
    assert_eq!(
        menu.summary_selection_task.as_ref().unwrap().phase,
        Phase::FadeOutWait
    );
    assert!(menu
        .summary_palette_fade
        .as_ref()
        .is_some_and(|fade| fade.active()));
    assert!(menu.summary_selection_return.is_none());
    let mut saw_return_callback = false;
    let mut saw_party_loader = false;
    for _ in 0..1024 {
        expect_tutor_var(
            g,
            answer,
            "fade/Destroy/return initialization retains latched var",
        );
        expect_payload(g, before);
        assert_eq!(g.vars.get("VAR_RESULT"), 0);
        no_flags(g);
        let h = host(g);
        saw_return_callback |= h["scene"] == "SummaryReturn";
        saw_party_loader |= h["scene"] == "Party" && h["owner"]["callback"] != "RunParty";
        if h["scene"] == "Party" && h["task"] == expected_party_task {
            assert!(saw_return_callback, "real saved Summary callback must run");
            assert!(
                saw_party_loader,
                "return must execute actual Party initialization"
            );
            assert_eq!(h["owner"]["callback"], "RunParty");
            expect_tutor_var(g, answer, "first post-loader native Party task");
            return;
        }
        // No setters, fade skipping or auto-A through the stopped printer.
        idle(g);
    }
    panic!(
        "Summary did not return through real initializer: {}",
        state(g)
    );
}

#[test]
fn cape_summary_latch_01_slot_two_a_writes8005_before_fade_and_survives_return_init() {
    let mut g = full_fixture();
    let before = payload(&g);
    enter_summary_ready_with_unchanged_tutor_var(&mut g, &before);
    for _ in 0..2 {
        summary_down(&mut g);
        expect_tutor_var(&g, 16, "cursor movement has not accepted a slot");
    }
    assert_eq!(g.menu.as_ref().unwrap().summary_cursor_row, 2);
    // Split release and A deliberately. No settling update follows A before
    // checking8005, so a late Destroy-time bridge cannot satisfy this test.
    idle(&mut g);
    assert!(summary_ready(&g));
    expect_tutor_var(&g, 16, "last callback before accepted slot2 A");
    step(&mut g, &[GbButton::A]);
    assert_same_callback_latch(&g, 2);
    expect_payload(&g, &before);
    preserve_answer_through_fade_and_return_init(&mut g, &before, 2, FORGOT);
    assert_eq!(host(&g)["replace_slot"], 2);
}

#[test]
fn cape_summary_latch_02_b_writes_cancel4_on_key_callback_and_survives_return_init() {
    let mut g = full_fixture();
    let before = payload(&g);
    enter_summary_ready_with_unchanged_tutor_var(&mut g, &before);
    summary_down(&mut g);
    summary_down(&mut g);
    assert_eq!(g.menu.as_ref().unwrap().summary_cursor_row, 2);
    idle(&mut g);
    assert!(summary_ready(&g));
    expect_tutor_var(&g, 16, "last callback before B from source slot2");
    step(&mut g, &[GbButton::B]);
    assert_same_callback_latch(&g, 4);
    expect_payload(&g, &before);
    preserve_answer_through_fade_and_return_init(&mut g, &before, 4, "Task_StopLearningMoveYesNo");
    assert!(host(&g)["replace_slot"].is_null());
}

#[test]
fn cape_summary_latch_03_hm_rejection_a_retains_tutor16_without_answer_or_fade() {
    let mut g = fixture(vec![mon(
        "CHARIZARD",
        255,
        &["SURF", "SLASH", "SMOKESCREEN", "SCARY_FACE"],
    )]);
    let before = payload(&g);
    enter_summary_ready_with_unchanged_tutor_var(&mut g, &before);
    idle(&mut g);
    assert!(summary_ready(&g));
    expect_tutor_var(&g, 16, "last callback before HM A");
    step(&mut g, &[GbButton::A]);
    expect_tutor_var(&g, 16, "native state2 refuses HM instead of latching");
    assert_eq!(host(&g)["scene"], "Summary");
    let menu = g.menu.as_ref().unwrap();
    let task = menu.summary_selection_task.as_ref().unwrap();
    assert_eq!(
        task.phase,
        Phase::HmWarning,
        "native state5 warning pending"
    );
    assert_eq!(task.answer, None);
    assert!(menu.summary_selection_return.is_none());
    assert!(!menu
        .summary_palette_fade
        .as_ref()
        .is_some_and(|fade| fade.active()));
    expect_payload(&g, &before);
    // State5 prints/copies the original warning and returns to state2, still
    // retaining tutor16. It cannot silently manufacture a cancellation answer.
    idle(&mut g);
    expect_tutor_var(&g, 16, "HM warning callback retains tutor variable");
    let menu = g.menu.as_ref().unwrap();
    assert_eq!(menu.summary_hm_warning, 2);
    let task = menu.summary_selection_task.as_ref().unwrap();
    assert_eq!(task.phase, Phase::Input);
    assert_eq!(task.answer, None);
    assert!(summary_ready(&g));
    expect_payload(&g, &before);
    no_flags(&g);
    // A later genuine B must nevertheless latch4 and survive the same return.
    step(&mut g, &[GbButton::B]);
    assert_same_callback_latch(&g, 4);
    preserve_answer_through_fade_and_return_init(&mut g, &before, 4, "Task_StopLearningMoveYesNo");
}
