//! Original scrcmd.c:1313-1410 and field_control_avatar.c:102-191 contracts.
//! Explicit key-channel fixtures, independent of window/printer integration.
use super::*;

fn keys(held: &[GbButton], new: &[GbButton]) -> InputState {
    let mask = |keys: &[GbButton]| keys.iter().fold(0, |bits, key| bits | key.bit_mask());
    InputState::from_explicit_channels(mask(held), mask(held) & !mask(new), mask(new))
}

#[test]
fn terminal_priority_uses_facing_var_held_directions_and_new_l() {
    use GbButton::*;
    // Expected values follow the original priority, including skipping the
    // facing direction rather than rejecting all simultaneously held keys.
    for (held, new, facing, expected) in [
        (vec![Up, Down, L, Start], vec![L], 2, Some(Down)),
        (vec![Up, Down], vec![], 1, Some(Up)),
        (vec![Left, Right], vec![], 3, Some(Right)),
        (vec![Right], vec![], 4, None),
        (vec![Up], vec![], 2, None),
        (vec![L, R, Start, Select], vec![L], 2, Some(L)),
        (vec![L, R, Start, Select], vec![], 2, Some(R)),
        (vec![L, Start, Select], vec![], 2, Some(Start)),
        (vec![Select], vec![], 2, Some(Select)),
        (vec![L], vec![], 2, None),
        (vec![A, B], vec![], 2, None),
    ] {
        let mut owner = ScriptInput::default();
        assert_eq!(
            owner.poll(&keys(&held, &new), true, facing, 0, false),
            if expected.is_some() {
                WaitResult::Terminal
            } else {
                WaitResult::Waiting
            },
            "held={held:?}, new={new:?}, facing={facing}"
        );
        assert_eq!(owner.registered, expected);
        let field = owner.take_field_keys();
        assert_eq!(
            field.as_ref().map(InputState::raw_current),
            expected.map(GbButton::bit_mask)
        );
        if let (Some(field), Some(key)) = (field, expected) {
            assert!(field.is_just_pressed(key));
        }
        assert!(owner.take_field_keys().is_none(), "one callback only");
    }
}

#[test]
fn nonterminal_waits_require_new_ab_and_ab_precedes_terminal_shortcuts() {
    use GbButton::*;
    let mut owner = ScriptInput::default();
    let shortcuts = [Up, Down, Left, Right, L, R, Start, Select];
    assert_eq!(
        owner.poll(&keys(&shortcuts, &shortcuts), false, 2, 0, false),
        WaitResult::Waiting
    );
    assert!(owner.take_field_keys().is_none());
    for button in [A, B] {
        assert_eq!(
            owner.poll(&keys(&[button], &[]), false, 2, 0, false),
            WaitResult::Waiting
        );
        assert_eq!(
            owner.poll(&keys(&[button, Left, Start], &[button]), true, 2, 0, false),
            WaitResult::Confirmed
        );
        assert!(
            owner.take_field_keys().is_none(),
            "A/B never hand off a field key"
        );
    }
}

#[test]
fn playback_waits_120_polls_but_new_ab_still_confirms() {
    let held_start = keys(&[GbButton::Start], &[]);
    for (state, running) in [(2, false), (0, true)] {
        let mut owner = ScriptInput::default();
        for _ in 0..120 {
            assert_eq!(
                owner.poll(&held_start, state == 2, 2, state, running),
                WaitResult::Waiting
            );
        }
        assert_eq!(
            owner.poll(&held_start, state == 2, 2, state, running),
            WaitResult::Confirmed
        );
        assert!(owner.take_field_keys().is_none());
    }
    let mut owner = ScriptInput::default();
    assert_eq!(
        owner.poll(&keys(&[GbButton::B], &[GbButton::B]), false, 2, 2, true),
        WaitResult::Confirmed
    );
    assert_eq!(owner.wait_timer, 0);
}

#[test]
fn new_primary_script_cancels_handoff_without_clearing_registered_input() {
    let mut owner = ScriptInput::default();
    assert_eq!(
        owner.poll(&keys(&[GbButton::Start], &[]), true, 2, 0, false),
        WaitResult::Terminal
    );
    owner.setup();
    assert_eq!(owner.registered, Some(GbButton::Start));
    assert!(owner.take_field_keys().is_none());
    assert_eq!(
        owner.poll(&InputState::new(), true, 2, 0, false),
        WaitResult::Waiting
    );
    assert_eq!(
        owner.registered, None,
        "terminal polling registers OFF as well"
    );
}

fn cursor_run(frames: Vec<(String, usize)>) -> ScriptRun {
    ScriptRun {
        ram: Default::default(),
        engine: crate::game::ScriptEngine::Native,
        label: "PalletTown_EventScript_FatMan".into(),
        owner: None,
        frames,
        last_trainer: None,
        text_pointer: None,
        wait: crate::game::ScriptWait::None,
        delay: 0,
    }
}

fn standard_cursor(label: &str, command: &str) -> (String, usize) {
    (
        label.into(),
        field_message_game::standard_statements(label)
            .unwrap()
            .iter()
            .position(|stmt| stmt.cmd == command)
            .unwrap(),
    )
}

#[test]
fn continuation_peek_follows_exactly_one_compiled_return() {
    let game = FireRedGame::new("PalletTown").unwrap();
    let release = standard_cursor("Std_MsgboxNPC", "release");
    let ret = standard_cursor("Std_MsgboxDefault", "return");
    for (frames, expected) in [
        (vec![release.clone()], true),
        (vec![standard_cursor("Std_MsgboxSign", "releaseall")], true),
        (vec![release.clone(), ret.clone()], true),
        (vec![release.clone(), ret.clone(), ret.clone()], false),
        (vec![ret], false),
        (
            vec![release, standard_cursor("Std_MsgboxNPC", "message")],
            false,
        ),
    ] {
        let run = cursor_run(frames.clone());
        assert_eq!(
            game.script_wait_followed_by_release(&run),
            expected,
            "{frames:?}"
        );
        assert_eq!(
            run.frames, frames,
            "peeking cannot unwind the actual context"
        );
    }
}

#[test]
fn continuation_peek_reads_the_actual_mixed_ram_and_compiled_stack() {
    let mut game = FireRedGame::new("PalletTown").unwrap();
    let mut bank = firered_data::ram_script_native::RamScript1004::cleared();
    // Initial bytecode fixture: release; return; end. No saved game is edited.
    bank.init_no_object_event(&[0x6c, 3, 2]);
    game.ram_script = Some(bank);
    let mut run = cursor_run(vec![]);
    run.ram.active = true;
    run.ram.pc = Some(0);
    assert!(
        game.script_wait_followed_by_release(&run),
        "direct RAM release"
    );
    run.call_compiled("Std_MsgboxDefault".into()).unwrap();
    run.frames[0] = standard_cursor("Std_MsgboxDefault", "return");
    let before = run.ram_snapshot();
    assert!(
        game.script_wait_followed_by_release(&run),
        "compiled return to RAM release"
    );
    assert_eq!(run.ram_snapshot(), before);

    let mut run = cursor_run(vec![standard_cursor("Std_MsgboxNPC", "release")]);
    run.ram.active = true;
    run.call_compiled("Std_MsgboxDefault".into()).unwrap();
    run.frames.clear();
    run.ram.pc = Some(1);
    assert!(
        game.script_wait_followed_by_release(&run),
        "RAM return to compiled release"
    );
    run.ram.pc = Some(2);
    assert!(
        !game.script_wait_followed_by_release(&run),
        "end does not inspect a caller"
    );
}
