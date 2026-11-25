//! Geometry from original CreateYesNoMenu/GetFontAttribute/Menu cursor calls;
//! pixels from the independently executed original Normal glyph oracle.
use super::*;

fn decode(hex: &str) -> Vec<u8> {
    hex.as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}
fn call<'a>(events: &'a str, name: &str) -> Vec<Vec<&'a str>> {
    events
        .split(';')
        .filter_map(|event| {
            event
                .strip_prefix(name)
                .and_then(|s| s.strip_prefix('('))
                .and_then(|s| s.strip_suffix(')'))
        })
        .map(|args| args.split(',').collect())
        .collect()
}
struct GlyphReference {
    width: usize,
    height: usize,
    raw: [u8; 128],
}
fn font_reference() -> std::collections::BTreeMap<u16, GlyphReference> {
    let bytes = include_bytes!("../../../../../assets/recreation-mailbox/audits/mailbox-render-font-original-001/run-1.bin");
    assert_eq!(&bytes[..8], b"MBXFONT1");
    let mut glyphs = std::collections::BTreeMap::new();
    for row in bytes[12..].chunks_exact(265) {
        // The independent C LUT palette1 is bg1/fg2/shadow3. Position0/0,
        // pristine glyph output; copy/clipping samples are separate rows.
        if row[2] == 0 && row[3] == 1 && row[6] == 0 && row[7] == 0 && row[8] == 0 {
            glyphs.insert(
                u16::from_le_bytes([row[0], row[1]]),
                GlyphReference {
                    width: row[4] as usize,
                    height: row[5] as usize,
                    raw: row[9..137].try_into().unwrap(),
                },
            );
        }
    }
    assert_eq!(glyphs.len(), 512);
    glyphs
}
fn draw_glyph(pixels: &mut [u8], glyph: &GlyphReference, x: usize, y: usize) {
    for gy in 0..glyph.height {
        for gx in 0..glyph.width {
            if x + gx >= 48 || y + gy >= 32 {
                continue;
            }
            let from = gy / 8 * 64 + gx / 8 * 32 + gy % 8 * 4 + gx % 8 / 2;
            let color = (glyph.raw[from] >> ((gx & 1) * 4)) & 15;
            if color != 0 {
                pixels[(y + gy) * 48 + x + gx] = color;
            }
        }
    }
}
fn expected(
    glyphs: &std::collections::BTreeMap<u16, GlyphReference>,
    text: &[u8],
    selector: &[u8],
    row: usize,
    line: usize,
) -> Vec<u8> {
    let mut pixels = vec![1; 48 * 32];
    let (mut x, mut y) = (8, 2);
    for code in text.iter().copied() {
        match code {
            255 => break,
            254 => {
                x = 8;
                y += line;
            }
            _ => {
                let glyph = &glyphs[&u16::from(code)];
                draw_glyph(&mut pixels, glyph, x, y);
                x += glyph.width;
            }
        }
    }
    let (mut x, y) = (0, 2 + row * line);
    for code in selector.iter().copied().take_while(|c| *c != 255) {
        let glyph = &glyphs[&u16::from(code)];
        draw_glyph(&mut pixels, glyph, x, y);
        x += glyph.width;
    }
    pixels
}
fn window_pixels(window: &TextWindow) -> Vec<u8> {
    (0..32)
        .flat_map(|y| (0..48).map(move |x| window.at(x, y)))
        .collect()
}

#[test]
fn yesno_all1024_original_c_geometries_use_font_normal_row14_and_original_c_glyphs() {
    let raw = include_str!("../../../../../assets/recreation-mailbox/oracle/yesno-normal-original-003/run-1.jsonl");
    let glyphs = font_reference();
    let bank = NativeMailBank::cleared();
    let mut count = 0;
    for line in raw.lines() {
        let row: serde_json::Value = serde_json::from_str(line).unwrap();
        if row.get("case").is_none() {
            continue;
        }
        let events = row["events"].as_str().unwrap();
        let printer = call(events, "Printer");
        let printer = &printer[0];
        assert_eq!(&printer[1..6], &["2", "8", "2", "1", "0"]);
        let label = decode(printer[11]);
        let params = call(events, "Param");
        let selector = decode(params[0][5]);
        let height = row["row_height"].as_u64().unwrap() as usize;
        assert_eq!(height, 14);
        for erase in call(events, "Erase") {
            assert_eq!(&erase[4..6], &["8", "14"]);
        }
        let initial = row["initial"].as_u64().unwrap() as u8;
        let cursor = row["cursor"].as_u64().unwrap() as u8;
        let result = row["result"].as_i64().unwrap() as i8;
        let mut graphics = MailboxGraphics::new(0);
        graphics.apply(&Request::YesNoDefault, &bank);
        graphics.set_menu_cursor(initial);
        graphics.vblank();
        let window = graphics
            .visible
            .windows
            .iter()
            .find(|w| w.role == Role::YesNo)
            .unwrap();
        assert_eq!(
            (
                window.left,
                window.top,
                window.pixels.width(),
                window.pixels.height()
            ),
            (168, 72, 48, 32)
        );
        assert_eq!(
            window_pixels(&window.pixels),
            expected(&glyphs, &label, &selector, initial as usize, height),
            "case {} initial",
            row["case"]
        );
        graphics.set_menu_cursor(cursor);
        graphics.apply(&Request::YesNoInput(result), &bank);
        graphics.vblank();
        if result == -2 {
            let window = graphics
                .visible
                .windows
                .iter()
                .find(|w| w.role == Role::YesNo)
                .unwrap();
            assert_eq!(
                window_pixels(&window.pixels),
                expected(&glyphs, &label, &selector, cursor as usize, height),
                "case {} cursor redraw",
                row["case"]
            );
            assert_eq!(graphics.menu, Some((254, 2, cursor, 14)));
        } else {
            assert!(graphics
                .visible
                .windows
                .iter()
                .all(|w| w.role != Role::YesNo));
        }
        count += 1;
    }
    assert_eq!(count, 1024);
}
