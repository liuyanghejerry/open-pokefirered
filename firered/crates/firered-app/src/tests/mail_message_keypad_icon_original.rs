// Original CHAR_KEYPAD_ICON / DrawKeypadIcon semantics. Expected pixels are
// independently copied from the original indexed keypad_icons.png cells,
// never generated through keypad_icon_pixel or the printer under test.
use super::*;

#[test]
fn keypad_icon_raw_blit_preserves_zero_and_uses_icon_width_plus_letter_spacing() {
    let fixtures: serde_json::Value = serde_json::from_str(include_str!("../../../../../assets/recreation-navel-rock/drafts/region-map-printer-fix-next-001/original-pixels.json")).unwrap();
    for expected in fixtures.as_array().unwrap() {
        let id = expected["id"].as_u64().unwrap() as u8;
        let width = expected["width"].as_u64().unwrap() as usize;
        let height = expected["height"].as_u64().unwrap() as usize;
        let art = expected["pixels"].as_array().unwrap();
        let mut printer = MailMessage::party(vec![0xf8, id, 0xff], 2).unwrap();
        printer.buffer.fill(9);
        printer.pen = (3, 2);
        printer.colors = [4, 5, 6]; // Raw keypad palette indices ignore font lookup colors.
        printer.minimum = 31; // Icon width does not use minLetterSpacing.
        printer.letter_spacing = 3; // English icon rendering still adds this.
        assert!(!printer.run(&InputState::new(), false).unwrap());
        assert_eq!(printer.at, 2, "one actual RENDER_PRINT consumes opcode and id");
        assert_eq!(printer.pen, ((3 + width + 3) as u8, 2));
        assert_eq!(printer.painted, [0xf8, id]);
        assert_eq!(printer.copies, 1);
        assert!(printer.pending_copy);
        assert!(printer.visible.is_none(), "CPU write precedes the queued publication");
        for y in 0..printer.buffer.height() {
            for x in 0..printer.buffer.width() {
                let pixel = if (3..3 + width).contains(&x) && (2..2 + height).contains(&y) {
                    art[(y - 2) * width + x - 3].as_u64().unwrap() as u8
                } else { 0 };
                assert_eq!(printer.buffer.at(x, y), if pixel == 0 { 9 } else { pixel },
                    "original raw icon {id} pixel {x},{y}");
            }
        }
        printer.vblank();
        assert_eq!(printer.battle_window_hashes().0, printer.battle_window_hashes().1);
        assert!(printer.run(&InputState::new(), false).unwrap());
        assert_eq!(printer.copies, 1, "EOS creates no additional window copy");
        assert!(!printer.pending_copy);
    }
}

#[test]
fn keypad_icon_keeps_encoded_bounds_errors_explicit() {
    let mut truncated = MailMessage::party(vec![0xff, 0xf8], 2).unwrap();
    truncated.at = 1; // A malformed stream whose earlier data includes a terminator.
    assert_eq!(truncated.run(&InputState::new(), false), Err(Error::Truncated));
    assert_eq!(truncated.copies, 0);
    let mut invalid = MailMessage::party(vec![0xf8, 13, 0xff], 2).unwrap();
    assert_eq!(invalid.run(&InputState::new(), false), Err(Error::Unsupported(13)));
    assert_eq!(invalid.copies, 0, "invalid id cannot manufacture a blank glyph copy");
}
