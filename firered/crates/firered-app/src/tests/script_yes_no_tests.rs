use super::*;

fn keys(mask: u16) -> InputState {
    InputState::from_explicit_channels(mask, 0, mask)
}

#[test]
fn script_yes_no_matches_original_c_all_keys_timers_cursors_and_sound_cleanup_results() {
    let mut count = 0;
    for line in include_str!("../../../../../assets/recreation-photo-printer/oracle/yes-no-001/trace.csv").lines().skip(1) {
        let row: Vec<u16> = line.split(',').map(|s| s.parse().unwrap()).collect();
        assert_eq!(row.len(), 14);
        let mut menu = ScriptYesNo::new();
        // Independent finite task-leaf state injection; the source fixture
        // explicitly includes synthetic warmup/cursor1 RAM combinations.
        menu.timer = row[0] as u8;
        menu.cursor = usize::from(row[1]);
        let result = menu.tick_task(&keys(row[2]));
        assert_eq!(menu.timer, row[3] as u8, "{line}");
        assert_eq!(menu.cursor(), usize::from(row[4]), "{line}");
        assert_eq!(menu.active, row[5] != 0, "{line}");
        assert_eq!(result, match row[6] { 255 => None, 0 => Some(false), 1 => Some(true), _ => panic!("{line}") });
        assert_eq!(menu.take_select_sounds(), row[7] as u8, "{line}");
        assert_eq!(menu.take_select_sounds(), 0, "effects drain exactly once");
        assert_eq!(menu.visible(), row[8] != 0, "{line}");
        assert_eq!(u16::from(result.is_some()), row[9], "native ScriptContext_Enable {line}");
        assert_eq!(u16::from(!menu.visible()), row[10], "native clear window {line}");
        assert_eq!(u16::from(!menu.visible()), row[11], "native RemoveWindow {line}");
        assert_eq!(menu.input_ready(), row[5] != 0 && row[3] >= 5, "{line}");
        assert_eq!(row[13], 80, "native task priority");
        count += 1;
    }
    assert_eq!(count, 12288);
}

#[test]
fn script_yes_no_is_visible_during_five_task_waits_without_queuing_pressed_edges() {
    let mut menu = ScriptYesNo::new();
    assert!(menu.visible());
    assert!(!menu.input_ready());
    for index in 0..5 {
        assert_eq!(menu.tick_task(&keys(1)), None, "wait callback {index}");
        assert_eq!(menu.take_select_sounds(), 0);
        assert!(menu.visible());
    }
    assert!(menu.input_ready());
    let held_without_new_edge = InputState::from_explicit_channels(1, 1, 0);
    assert_eq!(menu.tick_task(&held_without_new_edge), None);
    assert_eq!(menu.tick_task(&keys(128)), None);
    assert_eq!(menu.cursor(), 1);
    assert_eq!(menu.take_select_sounds(), 1);
    // Up has priority over simultaneous Down; A then wins over B and D-pad.
    assert_eq!(menu.tick_task(&keys(64 | 128)), None);
    assert_eq!(menu.cursor(), 0);
    assert_eq!(menu.take_select_sounds(), 1);
    assert_eq!(menu.tick_task(&keys(1 | 2 | 128)), Some(true));
    assert_eq!(menu.take_select_sounds(), 1);
    assert!(!menu.visible());
    assert!(!menu.input_ready());
    assert_eq!(menu.tick_task(&keys(2)), None, "destroyed task cannot resolve twice");
    assert_eq!(menu.take_select_sounds(), 0);
}

#[test]
fn script_yes_no_cancel_no_and_clamped_movement_preserve_original_select_sound_counts() {
    for cancel in [false, true] {
        let mut menu = ScriptYesNo::new();
        for _ in 0..5 { menu.tick_task(&keys(0)); }
        assert_eq!(menu.tick_task(&keys(64)), None);
        assert_eq!(menu.take_select_sounds(), 0, "Up at top cannot wrap or play sound");
        assert_eq!(menu.tick_task(&keys(16 | 32)), None);
        assert_eq!(menu.cursor(), 0, "Left/Right ignored");
        assert_eq!(menu.take_select_sounds(), 0);
        if !cancel {
            menu.tick_task(&keys(128));
            assert_eq!(menu.take_select_sounds(), 1);
            menu.tick_task(&keys(128));
            assert_eq!(menu.take_select_sounds(), 0, "Down at bottom cannot wrap");
        }
        assert_eq!(menu.tick_task(&keys(if cancel { 2 } else { 1 })), Some(false));
        assert_eq!(menu.take_select_sounds(), if cancel { 1 } else { 2 },
                   "NO-A plays menu A sound plus task NO sound; B plays task sound only");
    }
}
