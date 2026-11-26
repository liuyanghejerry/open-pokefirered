use crate::mail_read_render::*;
use firered_data::TextWindow;

#[test]
fn mail_copy1_all_native_glyphs_and_clipped_window_copies_match_original_c() {
    let raw = include_bytes!("../../../../../assets/recreation-mailbox/tests/font-copy1-original-002-replay.bin");
    assert_eq!(&raw[..8], b"FCP1C002");
    assert_eq!(u32::from_le_bytes(raw[8..12].try_into().unwrap()), 10496);
    assert_eq!(u32::from_le_bytes(raw[12..16].try_into().unwrap()), 267);
    for (row, r) in raw[16..].chunks_exact(267).enumerate() {
        let code = u16::from_le_bytes([r[0], r[1]]);
        let jp = r[2] != 0;
        let seed = r[6];
        let glyph = decompress_glyph(
            code,
            jp,
            [r[4], r[3], r[5]],
            if seed == 0 { 0 } else { 0xa5 },
        )
        .unwrap();
        assert_eq!(
            (glyph.width, glyph.height),
            (r[7], r[8]),
            "row{row} glyph{code} jp{jp}"
        );
        assert_eq!(
            glyph.pixels,
            r[11..139],
            "row{row} full original glyph bytes including unused Japanese tiles"
        );
        let mut window = TextWindow::new(16, 16, 2);
        if seed != 0 {
            for y in 0..16 {
                for x in 0..16 {
                    window.set(x, y, if x % 2 == 0 { 5 } else { 10 });
                }
            }
        }
        copy_glyph(&mut window, &glyph, i32::from(r[9]), i32::from(r[10]));
        let mut tiles = [0u8; 128];
        for y in 0..16 {
            for x in 0..16 {
                let at = (y / 8) * 64 + (x / 8) * 32 + (y % 8) * 4 + (x % 8) / 2;
                tiles[at] |= window.at(x, y) << ((x & 1) * 4);
            }
        }
        assert_eq!(
            tiles,
            r[139..267],
            "row{row} original transparent/cropped window bytes"
        );
    }
}
#[test]
fn mail_copy1_native_string_width_controls_and_From_match_original_c() {
    let rows: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("../../../../../assets/recreation-mailbox/tests/font-copy1-original-002-widths.json")).unwrap();
    assert_eq!(rows.len(), 13);
    for row in rows {
        let h = row["text_hex"].as_str().unwrap();
        let bytes: Vec<_> = h
            .as_bytes()
            .chunks_exact(2)
            .map(|c| u8::from_str_radix(std::str::from_utf8(c).unwrap(), 16).unwrap())
            .collect();
        assert_eq!(
            string_width(&bytes, row["spacing"].as_i64().unwrap() as i16).unwrap(),
            row["original_GetStringWidth"].as_i64().unwrap() as i32,
            "{}",
            row["name"]
        );
    }
    assert_eq!(string_width(FROM, 0).unwrap(), 29);
    assert_eq!(
        decompress_glyph(512, false, [0, 10, 11], 0),
        Err(FontError::GlyphOutOfRange(512))
    );
    assert_eq!(
        decompress_glyph(65535, true, [0, 10, 11], 0),
        Err(FontError::GlyphOutOfRange(65535))
    );
}

#[test]
fn mail_copy1_original_RenderText_controls_pixels_and_pen() {
    let output = include_str!("../../../../../assets/recreation-mailbox/oracle/font-render-control-original-002/run-1.jsonl");
    let decode = |h: &str| -> Vec<u8> {
        h.as_bytes()
            .chunks_exact(2)
            .map(|b| u8::from_str_radix(std::str::from_utf8(b).unwrap(), 16).unwrap())
            .collect()
    };
    let mut samples = 0;
    for line in output.lines() {
        let row: serde_json::Value = serde_json::from_str(line).unwrap();
        let text = decode(row["text_hex"].as_str().unwrap());
        if row["kind"] == "width_default_spacing" {
            assert_eq!(string_width(&text, -1).unwrap(), 16);
            assert_eq!(row["width"], 16);
            continue;
        }
        samples += 1;
        let mut window = TextWindow::new(64, 48, 2);
        if row["seed"] == 1 {
            for y in 0..48 {
                for x in 0..64 {
                    window.set(x, y, if x & 1 == 0 { 5 } else { 10 });
                }
            }
        }
        let color = |i: usize| row["colors"][i].as_u64().unwrap() as u8;
        let pen = print(
            &mut window,
            &text,
            row["x"].as_u64().unwrap() as u8,
            row["y"].as_u64().unwrap() as u8,
            [color(1), color(0), color(2)],
        )
        .unwrap();
        assert_eq!(
            pen,
            (
                row["final_pen"][0].as_u64().unwrap() as u8,
                row["final_pen"][1].as_u64().unwrap() as u8,
            ),
            "{} sample {samples} final original u8 pen",
            row["name"]
        );
        assert_eq!(
            string_width(&text, 0).unwrap(),
            row["string_width"].as_i64().unwrap() as i32,
            "{} sample {samples} independent original GetStringWidth",
            row["name"]
        );
        let mut packed = vec![0u8; 64 * 48 / 2];
        for y in 0..48 {
            for x in 0..64 {
                let at = (y / 8) * 256 + (x / 8) * 32 + (y % 8) * 4 + (x % 8) / 2;
                packed[at] |= window.at(x, y) << ((x & 1) * 4);
            }
        }
        assert_eq!(
            packed,
            decode(row["window_tiles_hex"].as_str().unwrap()),
            "{} sample {samples} complete dirty 64x48 original window",
            row["name"]
        );
    }
    assert_eq!(samples, 1134);
    assert_eq!(
        print(
            &mut TextWindow::new(8, 8, 0),
            &[0xfc, 0x0c, 0],
            0,
            0,
            [0, 1, 2]
        ),
        Err(FontError::TruncatedText)
    );
}
