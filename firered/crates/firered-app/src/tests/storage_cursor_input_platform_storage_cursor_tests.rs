use super::*;

#[test]
fn input_platform_cursor_preserves_extra_new_a_while_a_is_already_held() {
    let input = InputState::from_explicit_channels(A | L, A, A | L);
    assert_eq!(input.raw_current() & !input.raw_previous(), L);
    let mut cursor = Cursor::new(2);
    assert_eq!(cursor.input(&input, L, Context {
        first_menu_text: Some(3), ..Context::default()
    }), Intent::Select);
}

#[test]
fn input_platform_cursor_reads_held_shoulders_only_in_lr_mode() {
    for area in [Area::Box, Area::Title] {
        for (key, expected) in [(L, Intent::ScrollLeft), (R, Intent::ScrollRight)] {
            for lr_mode in [false, true] {
                let input = InputState::from_explicit_channels(key, key, 0);
                let mut cursor = Cursor::new(2);
                cursor.restore_position(area, 0, false);
                assert_eq!(cursor.input(&input, key, Context {
                    lr_mode, ..Context::default()
                }), if lr_mode { expected } else { Intent::None });
            }
        }
    }
}
