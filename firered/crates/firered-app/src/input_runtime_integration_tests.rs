//! Register as a child of title.rs for the controlled started-callback probe.
//! Physical input always progresses through begin_frame/press/release. No test
//! writes an InputState previous/explicit channel or seeds source held/counter.
//! The original option commit is a separate test; mode fixtures here exercise
//! its runtime configuration boundary. No HELP rendering/platform claim.

use crate::boot::BootScreens;
use crate::game::{
    current_raw_keys, init_keys, input_keys_snapshot, joy_rept, read_keys, repeated_keys,
    set_input_button_mode, set_key_repeat_start_delay, set_watched_keys_mask, FireRedGame,
};
use crate::input_keys::SourceKeys;
use crate::title::TitleScreen;
use dotzuki_renderer::input::{GbButton, InputState};

const PHYSICAL: &str = include_str!(
    "../../../../assets/recreation-input-platform/oracle/fixtures/physical-traces.csv"
);
const HANDOFF: &str =
    include_str!("../../../../assets/recreation-input-platform/oracle/fixtures/mode-handoff.csv");

fn fresh_runtime(f: impl FnOnce() + Send + 'static) {
    // Each original C scenario starts in fresh zero-initialized global
    // storage. InitKeys alone cannot undo another scenario's watched latch.
    std::thread::spawn(f)
        .join()
        .expect("fresh runtime scenario must match original C");
}

fn fields<const N: usize>(line: &str) -> [&str; N] {
    let mut columns = line.split(',');
    let result = std::array::from_fn(|_| columns.next().unwrap());
    assert!(columns.next().is_none());
    result
}

fn numbers<const N: usize>(line: &str) -> [u16; N] {
    fields::<N>(line).map(|value| value.parse().unwrap())
}

fn physical_frame(input: &mut InputState, mask: u16) {
    assert!(mask < 1024);
    input.begin_frame();
    for button in GbButton::ALL {
        let wanted = mask & button.bit_mask() != 0;
        if wanted && !input.is_held(button) {
            input.press(button);
        } else if !wanted && input.is_held(button) {
            input.release(button);
        }
    }
    assert_eq!(input.raw_current(), mask);
}

fn source_channels(state: SourceKeys) -> [u16; 7] {
    [
        state.held_raw,
        state.new_raw,
        state.held,
        state.new_keys,
        state.repeated,
        state.counter,
        u16::from(state.watched_pressed),
    ]
}

fn assert_runtime_frame(processed: &InputState, previous_held: u16, expected: [u16; 7]) {
    assert_eq!(source_channels(input_keys_snapshot()), expected);
    assert_eq!(current_raw_keys(), expected[0]);
    assert_eq!(processed.raw_current(), expected[2]);
    assert_eq!(processed.raw_previous(), previous_held);
    assert_eq!(processed.pressed_mask(), expected[3]);
    assert_eq!(repeated_keys(), expected[4]);
    for button in GbButton::ALL {
        assert_eq!(
            processed.is_held(button),
            expected[2] & button.bit_mask() != 0
        );
        assert_eq!(
            processed.is_just_pressed(button),
            expected[3] & button.bit_mask() != 0
        );
        assert_eq!(joy_rept(button), expected[4] & button.bit_mask() != 0);
    }
}

#[test]
fn runtime_channels_match_all_original_continuous_physical_traces() {
    let mut lines = PHYSICAL.lines();
    assert_eq!(lines.next(), Some("scenario,frame,mode,physical,start_delay,continue_delay,held_raw,new_raw,held,new,repeated,counter,watched"));
    for scenario in 0..72_u16 {
        let rows: Vec<_> = lines.by_ref().take(96).collect();
        assert_eq!(rows.len(), 96);
        fresh_runtime(move || {
            init_keys();
            set_watched_keys_mask(1);
            let first = numbers::<13>(rows[0]);
            set_input_button_mode(first[2] as u8);
            set_key_repeat_start_delay(i32::from(first[4]));
            let mut physical = InputState::new();
            for (frame, line) in rows.into_iter().enumerate() {
                let row = numbers::<13>(line);
                assert_eq!(row[0], scenario);
                assert_eq!(usize::from(row[1]), frame);
                assert_eq!(row[2], scenario / 24);
                assert_eq!(row[4], [40, 20, 16][usize::from((scenario / 8) % 3)]);
                assert_eq!(row[5], 5);
                let before = input_keys_snapshot();
                physical_frame(&mut physical, row[3]);
                let processed = read_keys(&physical);
                assert_runtime_frame(&processed, before.held, row[6..].try_into().unwrap());
                if row[2] == 2 && before.held_raw == 512 && row[3] == 513 {
                    assert_eq!(processed.raw_previous(), processed.raw_current());
                    assert!(physical.is_just_pressed(GbButton::A));
                    assert!(processed.is_just_pressed(GbButton::A));
                    assert_eq!(processed.pressed_mask(), 1);
                }
                if row[2] == 2 && before.held_raw == 1 && row[3] == 513 {
                    assert!(!physical.is_just_pressed(GbButton::A));
                    assert!(physical.is_just_pressed(GbButton::L));
                    assert!(processed.is_just_pressed(GbButton::A));
                    assert_eq!(processed.pressed_mask(), 513);
                    assert_eq!(repeated_keys(), 512);
                }
            }
        });
    }
    assert!(lines.next().is_none());
}

#[test]
fn runtime_mode_handoffs_leave_current_frame_intact_until_next_physical_read() {
    let mut lines = HANDOFF.lines();
    assert_eq!(lines.next(), Some("scenario,frame,phase,read_mode,saved_mode,physical,start_delay,continue_delay,held_raw,new_raw,held,new,repeated,counter,watched"));
    for scenario in 0..108_u16 {
        let rows: Vec<_> = lines.by_ref().take(97).collect();
        assert_eq!(rows.len(), 97);
        fresh_runtime(move || {
            init_keys();
            set_watched_keys_mask(1);
            set_input_button_mode((scenario / 36) as u8);
            set_key_repeat_start_delay([40, 20, 16][usize::from((scenario / 4) % 3)]);
            let mut physical = InputState::new();
            let mut frame_count = 0;
            let mut commits = 0;
            let mut current_processed = InputState::new();
            for line in rows {
                let row = fields::<15>(line);
                assert_eq!(row[0].parse::<u16>().unwrap(), scenario);
                let frame_number: usize = row[1].parse().unwrap();
                let values: [u16; 12] = std::array::from_fn(|i| row[i + 3].parse().unwrap());
                let expected = values[5..].try_into().unwrap();
                match row[2] {
                    "read" => {
                        assert_eq!(frame_number, frame_count);
                        let before = input_keys_snapshot();
                        physical_frame(&mut physical, values[2]);
                        current_processed = read_keys(&physical);
                        assert_runtime_frame(&current_processed, before.held, expected);
                        frame_count += 1;
                    }
                    "commit" => {
                        assert_eq!(frame_number, 24);
                        assert_eq!(frame_count, 25);
                        assert_eq!(commits, 0);
                        assert_eq!(values[1], (scenario / 12) % 3);
                        let before = input_keys_snapshot();
                        let held = current_processed.raw_current();
                        let previous = current_processed.raw_previous();
                        let new = current_processed.pressed_mask();
                        set_input_button_mode(values[1] as u8);
                        assert_eq!(input_keys_snapshot(), before);
                        assert_eq!(source_channels(before), expected);
                        assert_eq!(current_processed.raw_current(), held);
                        assert_eq!(current_processed.raw_previous(), previous);
                        assert_eq!(current_processed.pressed_mask(), new);
                        commits += 1;
                    }
                    phase => panic!("unknown original handoff phase {phase}"),
                }
            }
            assert_eq!(frame_count, 96);
            assert_eq!(commits, 1);
        });
    }
    assert!(lines.next().is_none());
}

#[test]
fn physical_l_maps_to_a_without_hiding_a_fresh_physical_a_press() {
    fresh_runtime(|| {
        init_keys();
        set_input_button_mode(2);
        let mut physical = InputState::new();
        physical_frame(&mut physical, 0);
        read_keys(&physical);
        physical_frame(&mut physical, 512);
        let l = read_keys(&physical);
        assert!(!physical.is_held(GbButton::A));
        assert!(l.is_held(GbButton::A) && l.is_held(GbButton::L));
        assert!(l.is_just_pressed(GbButton::A));
        assert_eq!(current_raw_keys(), 512);
        assert_eq!(repeated_keys(), 512);
        assert!(!joy_rept(GbButton::A));
        physical_frame(&mut physical, 512);
        let held = read_keys(&physical);
        assert_eq!(held.pressed_mask(), 0);
        physical_frame(&mut physical, 513);
        let fresh_a = read_keys(&physical);
        assert_eq!(fresh_a.raw_current(), held.raw_current());
        assert_eq!(fresh_a.raw_previous(), fresh_a.raw_current());
        assert!(physical.is_just_pressed(GbButton::A));
        assert!(fresh_a.is_just_pressed(GbButton::A));
        assert_eq!(fresh_a.pressed_mask(), 1);
        physical_frame(&mut physical, 1);
        read_keys(&physical);
        physical_frame(&mut physical, 513);
        let fresh_l = read_keys(&physical);
        assert!(physical.is_just_pressed(GbButton::L));
        assert!(!physical.is_just_pressed(GbButton::A));
        assert!(fresh_l.is_just_pressed(GbButton::A));
        assert_eq!(fresh_l.pressed_mask(), 513);
        assert_eq!(repeated_keys(), 512);
        physical_frame(&mut physical, 0);
        let released = read_keys(&physical);
        assert!(!released.any_held());
        assert!(released.is_just_released(GbButton::A));
        assert!(released.is_just_released(GbButton::L));
    });
}

#[test]
fn runtime_init_keys_keeps_counter_and_latched_watch_from_real_input_history() {
    fresh_runtime(|| {
        init_keys();
        set_input_button_mode(1);
        set_watched_keys_mask(1);
        set_key_repeat_start_delay(16);
        let mut physical = InputState::new();
        physical_frame(&mut physical, 128);
        read_keys(&physical);
        physical_frame(&mut physical, 129);
        read_keys(&physical);
        for _ in 0..5 {
            physical_frame(&mut physical, 129);
            read_keys(&physical);
        }
        let before = input_keys_snapshot();
        assert!(before.counter > 0);
        assert_eq!(before.start_delay, 16);
        assert_eq!(before.watched_mask, 1);
        assert!(before.watched_pressed);
        init_keys();
        let after = input_keys_snapshot();
        assert_eq!(source_channels(after), [0, 0, 0, 0, 0, before.counter, 1]);
        assert_eq!(after.watched_mask, before.watched_mask);
        assert_eq!((after.start_delay, after.continue_delay), (40, 5));
        physical_frame(&mut physical, 129);
        assert_eq!(
            physical.pressed_mask(),
            0,
            "physical buttons never released"
        );
        let after_init = read_keys(&physical);
        assert_eq!(after_init.raw_previous(), 0);
        assert_eq!(
            after_init.pressed_mask(),
            129,
            "original source held state was cleared"
        );
    });
}

fn lr_game() -> FireRedGame {
    let mut game = FireRedGame::new("PalletTown").unwrap();
    game.button_mode = 1;
    game
}

#[test]
fn boot_public_updates_read_once_and_after_title_preserves_global_history() {
    fresh_runtime(|| {
        let mut boot = BootScreens::new(lr_game());
        let mut physical = InputState::new();
        physical_frame(&mut physical, 16);
        assert!(boot.update(&physical).is_none());
        assert_eq!(input_keys_snapshot().counter, 40);
        physical_frame(&mut physical, 16);
        assert!(boot.update(&physical).is_none());
        assert_eq!(input_keys_snapshot().counter, 39);
        let before = input_keys_snapshot();
        // Constructor ownership probe: the game object is replaced, while
        // the runtime's actual global physical history remains continuous.
        let mut restarted = BootScreens::after_title(lr_game());
        assert_eq!(input_keys_snapshot(), before);
        physical_frame(&mut physical, 16);
        assert!(restarted.update(&physical).is_none());
        assert_eq!(input_keys_snapshot().counter, 38);
        assert_eq!(current_raw_keys(), 16);
        assert_eq!(repeated_keys(), 0);
    });
}

#[test]
fn title_public_update_and_controlled_game_delegation_read_once_each() {
    fresh_runtime(|| {
        init_keys();
        let mut title = TitleScreen::new(lr_game());
        let mut physical = InputState::new();
        physical_frame(&mut physical, 16);
        title.update(&physical);
        assert_eq!(input_keys_snapshot().counter, 40);
        let before = input_keys_snapshot();
        // Controlled callback ownership, not a claim that the real title
        // menu flow was exercised. Physical input/source history is intact.
        title.started = true;
        assert_eq!(input_keys_snapshot(), before);
        physical_frame(&mut physical, 16);
        title.update(&physical);
        assert_eq!(input_keys_snapshot().counter, 39);
        physical_frame(&mut physical, 16);
        title.update(&physical);
        assert_eq!(input_keys_snapshot().counter, 38);
        physical_frame(&mut physical, 16);
        title.game.update(&physical);
        assert_eq!(
            input_keys_snapshot().counter,
            37,
            "direct Game public callback reads once"
        );
        assert_eq!(current_raw_keys(), 16);
        assert_eq!(repeated_keys(), 0);
    });
}

#[test]
fn internal_game_callback_uses_processed_input_without_a_second_physical_read() {
    fresh_runtime(|| {
        init_keys();
        set_input_button_mode(1);
        let mut game = lr_game();
        let mut physical = InputState::new();
        physical_frame(&mut physical, 16);
        let processed = read_keys(&physical);
        let before = input_keys_snapshot();
        assert_eq!(before.counter, 40);
        game.update_processed(&processed);
        assert_eq!(input_keys_snapshot(), before);
    });
}
