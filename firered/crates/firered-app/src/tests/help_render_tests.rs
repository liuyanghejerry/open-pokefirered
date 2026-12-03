//! Actual unmodified-C raster captures, not expectations derived from Rust.
use super::*;
use std::{collections::BTreeMap, fs, path::PathBuf};

fn oracle_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../assets/recreation-help-system/oracle")
}

fn fixtures() -> PathBuf {
    std::env::var_os("FIRERED_HELP_ORACLE_OUTPUT")
        .map(PathBuf::from)
        .unwrap_or_else(|| oracle_root().join("fixtures"))
}

fn rows(name: &str) -> Vec<BTreeMap<String, String>> {
    let text = fs::read_to_string(fixtures().join(name)).expect("Frozen original HELP oracle CSV");
    let mut lines = text.lines();
    let columns: Vec<_> = lines.next().unwrap().split(',').map(str::to_owned).collect();
    lines.map(|line| {
        // These controlled CSVs contain no quoted values or embedded commas.
        let values: Vec<_> = line.split(',').map(str::to_owned).collect();
        assert_eq!(values.len(), columns.len(), "{name}: malformed original row");
        columns.iter().cloned().zip(values).collect()
    }).collect()
}

fn num(row: &BTreeMap<String, String>, key: &str) -> usize { row[key].parse().unwrap() }
fn hex(value: &str) -> Vec<u8> {
    assert_eq!(value.len() % 2, 0);
    (0..value.len()).step_by(2).map(|i| u8::from_str_radix(&value[i..i + 2], 16).unwrap()).collect()
}
fn fnv64(data: &[u8]) -> u64 {
    data.iter().fold(14_695_981_039_346_656_037, |h, &b| (h ^ u64::from(b)).wrapping_mul(1_099_511_628_211))
}
fn original_texts() -> BTreeMap<String, Vec<u8>> {
    let value: serde_json::Value = serde_json::from_slice(&fs::read(oracle_root().join("text-data.json")).unwrap()).unwrap();
    value.as_object().unwrap().iter().map(|(key, value)| (key.clone(), hex(value["bytes"].as_str().unwrap()))).collect()
}
fn seed(texts: &BTreeMap<String, Vec<u8>>, bill: bool) -> HelpRender {
    let mut renderer = HelpRender::new();
    let vram = renderer.vram_mut();
    for i in 0..BUFFER_SIZE {
        vram.buffer[i] = (i * 13 + 7) as u8;
        vram.committed[i] = (i * 37 + 11) as u8;
    }
    renderer.generate_font_half_row_lookup_table(2, 1, 3);
    renderer.set_vars(&[0xc4, 0xbf, 0xcc, 0xcc, 0xd3, 0xff], bill,
                      &texts["gString_Bill"], &texts["gString_Someone"]);
    renderer
}
fn equal_buffer(row: &BTreeMap<String, String>, actual: &[u8], expected: &[u8]) {
    assert_eq!(actual.len(), BUFFER_SIZE);
    assert_eq!(expected.len(), BUFFER_SIZE);
    if let Some(index) = actual.iter().zip(expected).position(|(a, b)| a != b) {
        panic!("original case {} {:?}, first differing buffer byte {index:#x}: Rust={:02x}, C={:02x}",
               row["case"], row.get("operation").or_else(|| row.get("encoded_hex")), actual[index], expected[index]);
    }
    assert_eq!(format!("{:016x}", fnv64(actual)), row["buffer_fnv64"], "original case {}", row["case"]);
}
fn equal_printer(row: &BTreeMap<String, String>, renderer: &HelpRender, height_column: &str) {
    assert_eq!(renderer.glyph_height() as usize, num(row, height_column), "case {} height", row["case"]);
    assert_eq!(renderer.text_colors(), [num(row, "fg") as u8, num(row, "bg") as u8, num(row, "shadow") as u8], "case {} colors", row["case"]);
    assert_eq!(renderer.commit_count() as usize, num(row, "copy_calls"), "case {} commit boundaries", row["case"]);
}

#[test]
fn original_all_427_service_and_encoded_content_rasters_match_every_buffer_byte() {
    let texts = original_texts();
    let expected = fs::read(fixtures().join("renderer-buffer.bin")).unwrap();
    let cases = rows("renderer.csv");
    assert_eq!(cases.len(), 427);
    assert_eq!(expected.len(), cases.len() * BUFFER_SIZE);
    let mut actual_calls = 0;
    let mut invalid_mode_noops = 0;
    for row in &cases {
        let mut renderer = seed(&texts, num(row, "bill") != 0);
        let arg = num(row, "arg");
        let operation = row["operation"].as_str();
        if operation.starts_with("HS_ShowOrHide") || operation == "HS_SetMainWindowBgBrightness" {
            // C's switch has only 0/1 cases; the bool production contract
            // intentionally has no invalid-mode conversion. Verify source
            // captures for mode2 unchanged, without crediting a Rust call.
            let mode = if operation == "HS_ShowOrHideScrollArrows" { arg % 10 } else { arg };
            if mode < 2 {
                let show = mode == 1;
                match operation {
                    "HS_ShowOrHideWordHELPinTopLeft" => renderer.show_word_help(show),
                    "HS_ShowOrHideControlsGuideInTopRight" => renderer.show_controls(show),
                    "HS_ShowOrHideMainWindowText" => renderer.show_main(show),
                    "HS_SetMainWindowBgBrightness" => renderer.main_brightness(show),
                    "HS_ShowOrHideToplevelTooltipWindow" => renderer.show_tooltip(show),
                    "HS_ShowOrHideHeaderAndFooterLines_Lighter" => renderer.show_header_footer_lines_lighter(show),
                    "HS_ShowOrHideHeaderAndFooterLines_Darker" => renderer.show_header_footer_lines_darker(show),
                    "HS_ShowOrHideVerticalBlackBarsAlongSides" => renderer.show_vertical_black_bars(show),
                    "HS_ShowOrHideHeaderLine_Darker_FooterStyle" => renderer.show_header_line_darker_footer_style(show),
                    "HS_ShowOrHideScrollArrows" => renderer.show_arrows((arg / 10) as u8, show),
                    _ => panic!("Unmapped original service {operation}"),
                }
                actual_calls += 1;
            } else {
                assert_eq!(mode, 2);
                invalid_mode_noops += 1;
            }
        } else {
            match operation {
                "HS_BufferFillMapWithTile1FF" => renderer.buffer_fill_map_with_tile1ff(),
                "HelpSystem_FillPanel1" => renderer.fill_panel1(),
                "HelpSystem_FillPanel2" => renderer.fill_panel2(),
                "HelpSystem_FillPanel3" => renderer.fill_panel3(),
                "HelpSystemRenderText" => {
                    renderer.generate_font_half_row_lookup_table(1, 15, 2);
                    renderer.render_text(num(row, "font") as u8, num(row, "dest"), &texts[&row["text"]],
                                         num(row, "x") as u8, num(row, "y") as u8,
                                         num(row, "width") as u8, num(row, "height") as u8);
                }
                "HelpSystem_PrintTextInTopLeftCorner" => renderer.print_top_left(&texts[&row["text"]]),
                "HelpSystem_PrintTextRightAlign_Row52" => renderer.print_right_control(&texts[&row["text"]]),
                _ => panic!("Unmapped original service {operation}"),
            }
            actual_calls += 1;
        }
        let offset = num(row, "buffer_offset");
        equal_buffer(row, renderer.buffer(), &expected[offset..offset + BUFFER_SIZE]);
        equal_printer(row, &renderer, "glyph_height");
        assert_eq!(format!("{:016x}", fnv64(renderer.committed_buffer())), row["vram_fnv64"], "case {} committed snapshot", row["case"]);
    }
    assert_eq!(actual_calls, 416);
    assert_eq!(invalid_mode_noops, 11);
}

#[test]
fn original_all_459_control_placeholder_icon_extra_symbol_and_clipping_probes_match() {
    let texts = original_texts();
    let expected = fs::read(fixtures().join("text-probes-buffer.bin")).unwrap();
    let cases = rows("text-probes.csv");
    assert_eq!(cases.len(), 459);
    assert_eq!(expected.len(), cases.len() * BUFFER_SIZE);
    for row in &cases {
        let mut renderer = seed(&texts, num(row, "bill") != 0);
        renderer.generate_font_half_row_lookup_table(1, 15, 2);
        renderer.set_glyph_height(num(row, "glyph_height_before") as u8);
        renderer.render_text(num(row, "font") as u8, num(row, "dest"), &hex(&row["encoded_hex"]),
                             num(row, "x") as u8, num(row, "y") as u8,
                             num(row, "width") as u8, num(row, "height") as u8);
        let offset = num(row, "buffer_offset");
        equal_buffer(row, renderer.buffer(), &expected[offset..offset + BUFFER_SIZE]);
        equal_printer(row, &renderer, "glyph_height_after");
    }
}

#[test]
fn original_all_1536_latin_glyphs_match_visible_pixels_width_and_height() {
    let expected = fs::read(fixtures().join("glyphs.bin")).unwrap();
    let cases = rows("glyphs.csv");
    assert_eq!(cases.len(), 1536);
    assert_eq!(expected.len(), cases.len() * 128);
    for row in &cases {
        let mut renderer = HelpRender::new();
        renderer.generate_font_half_row_lookup_table(1, 15, 2);
        let font = num(row, "font") as u8;
        let glyph = num(row, "glyph") as u16;
        let width = renderer.blit_glyph(font, glyph, 0, 0, 0, 2, 2);
        assert_eq!(width as usize, num(row, "width"), "font {font} glyph {glyph} width");
        assert_eq!(renderer.glyph_height() as usize, num(row, "height"), "font {font} glyph {glyph} height");
        let offset = num(row, "offset");
        let original = &expected[offset..offset + 128];
        assert_eq!(format!("{:016x}", fnv64(original)), row["fnv64"]);
        // C retains unused scratch pixels outside its glyph width/height.
        // Only this exact rectangle is blitted by the original HELP service;
        // those invisible scratch cells are not claimed as renderer coverage.
        for y in 0..num(row, "height") {
            for x in 0..num(row, "width") {
                assert_eq!(tile_index(renderer.buffer(), 0, 2, x, y), tile_index(original, 0, 2, x, y),
                           "font {font} glyph {glyph} at {x},{y}");
            }
        }
    }
}

#[test]
fn original_seven_visible_bg0_frames_match_exact_palette_pixels_and_commit_boundaries() {
    // Welcome, main, submenu, question/answer, middle scroll arrows, and
    // bottom scroll arrow plus seven-row cursor are distinct source states.
    let points = [("lifecycle", 0, 4), ("lifecycle", 0, 10),
                  ("navigation", 0, 7), ("navigation", 0, 11),
                  ("navigation", 1, 65), ("navigation", 2, 65),
                  ("navigation", 3, 145)];
    let capture_dir = std::env::var_os("FIRERED_HELP_RENDER_CAPTURE_DIR").map(PathBuf::from);
    if let Some(dir) = &capture_dir { fs::create_dir_all(dir).unwrap(); }
    for (suite, scenario, tick) in points {
        let cases = rows(&format!("{suite}.csv"));
        let row = cases.iter().find(|row| num(row, "scenario") == scenario && num(row, "tick") == tick).unwrap();
        assert_eq!(num(row, "video_after"), 5);
        assert_eq!(num(row, "disp"), 0x100);
        let vram = fs::read(fixtures().join(format!("{suite}-vram.bin"))).unwrap();
        let offset = num(row, "vram_offset");
        let bytes = &vram[offset..offset + BUFFER_SIZE];
        assert_eq!(format!("{:016x}", fnv64(bytes)), row["vram_fnv64"]);
        let pals = fs::read(fixtures().join(format!("{suite}-palette.bin"))).unwrap();
        let offset = num(row, "palette_offset");
        let pal = &pals[offset..offset + 1024];
        assert_eq!(&pal[..32], HelpRender::palette_bytes());
        let mut renderer = HelpRender::new();
        let vram = renderer.vram_mut();
        vram.committed.copy_from_slice(bytes);
        vram.buffer.fill(0xaa); // Not committed: must not affect the draw.
        let mut framebuffer = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(240, 160), Rgba::BLACK);
        renderer.draw_exact(&mut framebuffer);
        // Independently interpret original VRAM/map bytes and captured palette,
        // without the port's tile_index/palette_color helpers.
        for y in 0..160usize {
            for x in 0..240usize {
                let map = 0x3800 + 2 * ((y >> 3) * 32 + (x >> 3));
                let entry = u16::from_le_bytes([bytes[map], bytes[map + 1]]);
                assert_eq!(entry >> 12, 0, "Original HELP only palette bank0");
                let px = if entry & 0x0400 == 0 { x & 7 } else { 7 - (x & 7) };
                let py = if entry & 0x0800 == 0 { y & 7 } else { 7 - (y & 7) };
                let at = usize::from(entry & 0x03ff) * 32 + py * 4 + px / 2;
                let index = usize::from(if px & 1 == 0 { bytes[at] & 15 } else { bytes[at] >> 4 });
                let color = u16::from_le_bytes([pal[index * 2], pal[index * 2 + 1]]);
                let rgb = [0, 5, 10].map(|shift| {
                    let v = ((color >> shift) & 31) as u8;
                    (v << 3) | (v >> 2)
                });
                assert_eq!(framebuffer.get_pixel(x as u32, y as u32), Some(Rgba::new(rgb[0], rgb[1], rgb[2], 255)),
                           "{suite} scenario{scenario} tick{tick} pixel{x},{y}");
            }
        }
        assert_eq!(renderer.commit_count(), 0);
        assert!(renderer.buffer().iter().all(|&byte| byte == 0xaa));
        if let Some(dir) = &capture_dir {
            let path = dir.join(format!("{suite}-{scenario}-{tick}.rgba"));
            // Test output must preserve any earlier receipt/capture.
            let mut out = fs::OpenOptions::new().write(true).create_new(true).open(path).unwrap();
            std::io::Write::write_all(&mut out, &framebuffer.data).unwrap();
        }
    }
}
