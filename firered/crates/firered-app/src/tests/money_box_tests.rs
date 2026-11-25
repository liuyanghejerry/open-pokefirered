use super::*;

const CASES: &str = include_str!("../../../../../assets/recreation-photo-printer/oracle/money-002/cases.json");
const FRAMES: &[u8] = include_bytes!("../../../../../assets/recreation-photo-printer/oracle/money-002/frames.rgba");

#[test]
fn money_box_matches_original_c_commands_and_source_pixels_for_boundaries_positions_and_frames() {
    let cases: Vec<serde_json::Value> = serde_json::from_str(CASES).unwrap();
    assert_eq!(cases.len(), 32);
    assert_eq!(FRAMES.len(), cases.len() * 240 * 160 * 4);
    for (index, case) in cases.iter().enumerate() {
        let mut fb = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240, 160),
                                     Rgba::rgb(17, 33, 51));
        draw(&mut fb, case["x"].as_i64().unwrap() as i32,
             case["y"].as_i64().unwrap() as i32,
             case["amount"].as_u64().unwrap() as u32);
        let expected = &FRAMES[index * 240 * 160 * 4..(index + 1) * 240 * 160 * 4];
        let differences = fb.data.iter().zip(expected).filter(|(a, b)| a != b).count();
        assert_eq!(differences, 0, "native case {index}, amount {}, xy({},{}) frame {}",
                   case["amount"], case["x"], case["y"], case["frame_type"]);
        let equivalent = index % 16;
        assert_eq!(expected, &FRAMES[equivalent * 240 * 160 * 4..(equivalent + 1) * 240 * 160 * 4],
                   "DrawMoneyBox uses std frame, independent of old user frame_type");
    }
}

#[test]
fn money_box_amount_padding_currency_font_and_right_alignment_match_native_print_spies() {
    let cases: Vec<serde_json::Value> = serde_json::from_str(CASES).unwrap();
    for case in &cases {
        let text = amount_text(case["amount"].as_u64().unwrap() as u32);
        let amount = &case["prints"][1];
        let codes: Vec<u16> = text.chars().map(|ch| SmallFont::code_char(ch).unwrap()).collect();
        let expected: Vec<u16> = amount["codes"].as_array().unwrap().iter()
            .map(|c| c.as_u64().unwrap() as u16).collect();
        assert_eq!(codes, expected);
        assert_eq!(64 - SmallFont::text_width(&text), amount["x"].as_i64().unwrap() as i32);
        assert_eq!((amount["font"].as_u64().unwrap(), amount["y"].as_u64().unwrap()), (0, 12));
        let header = &case["prints"][0];
        assert_eq!((header["font"].as_u64().unwrap(), header["x"].as_u64().unwrap(),
                    header["y"].as_u64().unwrap()), (2, 0, 0));
        assert_eq!((case["window"]["width"].as_u64().unwrap(),
                    case["window"]["height"].as_u64().unwrap(),
                    case["window"]["palette"].as_u64().unwrap()), (8, 3, 15));
    }
}
