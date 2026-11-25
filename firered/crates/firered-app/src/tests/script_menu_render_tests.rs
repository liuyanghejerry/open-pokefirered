use super::*;

const MENU_C: &[u8] = include_bytes!("../../../../../assets/recreation-photo-printer/oracle/menu-003/frames.rgba");
const MONEY_C: &[u8] = include_bytes!("../../../../../assets/recreation-photo-printer/oracle/money-002/frames.rgba");

fn frame() -> FrameBuffer {
    FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240, 160), Rgba::rgb(17, 33, 51))
}

#[test]
fn vertical_script_menu_matches_original_c_full_frames_for_all_four_photo_cursors() {
    let old_frame = crate::battle::user_frame_type();
    crate::battle::set_user_frame_type(0);
    let rows: Vec<_> = ["NORMAL", "BLACK", "PINK", "SEPIA"].iter().map(|label|
        Row { label, small_label: false, clear_to: 0, tail: "" }).collect();
    assert_eq!(MENU_C.len(), 4 * 240 * 160 * 4);
    for cursor in 0..4 {
        let mut actual = frame();
        draw_vertical(&mut actual, 176, 8, 48, 56, &rows, cursor);
        let expected = &MENU_C[cursor * 240 * 160 * 4..(cursor + 1) * 240 * 160 * 4];
        let differences = actual.data.iter().zip(expected).filter(|(a, b)| a != b).count();
        assert_eq!(differences, 0, "original menu/cursor{cursor}: full RGBA including user frame, shadow, EF glyph and bottom clipping");
    }
    crate::battle::set_user_frame_type(old_frame);
}

#[test]
fn vertical_script_menu_small_tail_clear_to_and_window_clipping_match_original_money_printer_pixels() {
    let mut actual = frame();
    let rows = [Row { label: "", small_label: false, clear_to: 18, tail: "     ¥0" }];
    // CLEAR_TO starts at printer x8, so tail x=26. The source money oracle
    // independently prints exactly these SMALL glyphs at (26,12). Compare
    // its twelve visible glyph rows; no Rust font/blend builds expectations.
    draw_vertical(&mut actual, 8, 8, 64, 24, &rows, usize::MAX);
    for y in 0..12usize {
        for x in 26..64usize {
            let a = ((8 + 2 + y) * 240 + 8 + x) * 4;
            let e = ((8 + 12 + y) * 240 + 8 + x) * 4;
            assert_eq!(&actual.data[a..a + 4], &MONEY_C[e..e + 4], "native SMALL tail x{x}, y{y}");
        }
    }
    let mut clipped = TextWindow::new(64, 24, 1);
    put_codes(&mut clipped, 0, 0, &LatinFont::expand_codes("MONEY"), false);
    put_codes(&mut clipped, 26, 12, &LatinFont::expand_codes("     ¥0"), true);
    for y in 0..24usize {
        for x in 0..64usize {
            let color = firered_data::text_codes::WINDOW_PALETTE[clipped.at(x, y) as usize];
            let e = ((8 + y) * 240 + 8 + x) * 4;
            assert_eq!(color, [MONEY_C[e], MONEY_C[e + 1], MONEY_C[e + 2]], "native clipped printer x{x}, y{y}");
        }
    }
}
