use super::*;
use crate::slot_machine::ReelIconVisual;

fn original_case(value: &serde_json::Value) -> SlotsVisual {
    let v = &value["view"];
    let n = |key: &str| v[key].as_u64().unwrap() as u8;
    let mut view = SlotsVisual::default();
    view.graphics_loaded = v["graphics_loaded"].as_bool().unwrap();
    view.hblank_enabled = v["hblank_enabled"].as_bool().unwrap();
    view.bg_visible = std::array::from_fn(|i| v["bg_visible"][i].as_bool().unwrap());
    view.reel_icons = std::array::from_fn(|r| {
        std::array::from_fn(|j| ReelIconVisual {
            icon: v["reel_icons"][r][j]["icon"].as_u64().unwrap() as u8,
            y2: v["reel_icons"][r][j]["y2"].as_i64().unwrap() as i16,
        })
    });
    view.digits_credit = std::array::from_fn(|i| v["digits_credit"][i].as_u64().unwrap() as u8);
    view.digits_payout = std::array::from_fn(|i| v["digits_payout"][i].as_u64().unwrap() as u8);
    view.clefairy_frame = n("clefairy_frame");
    view.pressed = std::array::from_fn(|i| v["pressed"][i].as_bool().unwrap());
    view.line_palettes = std::array::from_fn(|i| v["line_palettes"][i].as_u64().unwrap() as u8);
    view.line_black_coeff = n("line_black_coeff");
    view.line_preserve_entries = v["line_preserve_entries"].as_bool().unwrap();
    view.payout_light_palette = v["payout_light_palette"].as_u64().map(|n| n as u8);
    view.payout_light_coeff = n("payout_light_coeff");
    view.help_x = v["help_x"].as_i64().unwrap() as i32;
    view.win0_enabled = v["win0_enabled"].as_bool().unwrap();
    view.message = match v["message"].as_str() {
        Some("Quit") => Some(SlotMessage::Quit),
        Some("OutOfCoins") => Some(SlotMessage::OutOfCoins),
        None => None,
        other => panic!("unknown source message {other:?}"),
    };
    view.yes_no = v["yes_no"].as_u64().map(|n| n as u8);
    view.fade_bg = n("fade_bg");
    view.fade_obj = n("fade_obj");
    view
}
fn frame() -> FrameBuffer {
    FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::rgb(17, 33, 51),
    )
}

#[test]
fn slots_renderer_matches_ten_original_rom_whole_rgba_frames() {
    let cases: Vec<serde_json::Value> =
        serde_json::from_slice(include_bytes!("../../../../../assets/recreation-slot-machine/oracle/rom-render-001/cases.json")).unwrap();
    let pixels = include_bytes!("../../../../../assets/recreation-slot-machine/oracle/rom-render-001/frames.rgba");
    let prior = crate::battle::user_frame_type();
    crate::battle::set_user_frame_type(0);
    assert_eq!(cases.len(), 10);
    assert_eq!(pixels.len(), 10 * 240 * 160 * 4);
    for case in &cases {
        let view = original_case(case);
        let mut actual = frame();
        draw(&mut actual, &view);
        let begin = case["frame_offset"].as_u64().unwrap() as usize;
        let expected = &pixels[begin..begin + 240 * 160 * 4];
        let different = actual
            .data
            .chunks_exact(4)
            .zip(expected.chunks_exact(4))
            .filter(|(a, b)| a != b)
            .count();
        let first = actual
            .data
            .chunks_exact(4)
            .zip(expected.chunks_exact(4))
            .position(|(a, b)| a != b)
            .map(|i| {
                (
                    i % 240,
                    i / 240,
                    actual.data[i * 4..i * 4 + 4].to_vec(),
                    expected[i * 4..i * 4 + 4].to_vec(),
                )
            });
        assert_eq!(
            different, 0,
            "{}: exact whole original-ROM RGBA, first {first:?}",
            case["name"]
        );
    }
    crate::battle::set_user_frame_type(prior);
}

#[test]
fn slots_renderer_uses_original_rgb555_palette_then_rgb8_hblank_darkening() {
    // The values are observed original-ROM backdrop samples (probe003), not
    // a second call to the tested blend helper. The final source CPU palette
    // remains RGB555; only the RGB8 video effect uses mGBA's packed rounding.
    let mut view = SlotsVisual::default();
    view.graphics_loaded = true;
    view.hblank_enabled = true;
    let mut fb = frame();
    draw(&mut fb, &view);
    for (y, expected) in [
        (56, [109, 108, 111, 255]),
        (57, [124, 123, 127, 255]),
        (60, [155, 154, 159, 255]),
        (65, [217, 216, 223, 255]),
        (66, [232, 231, 239, 255]),
        (68, [247, 247, 255, 255]),
        (124, [139, 138, 143, 255]),
    ] {
        let p = (y * 240 + 60) * 4;
        assert_eq!(&fb.data[p..p + 4], &expected, "original HBlank row {y}");
    }
    // The normal fade executes before brightness and is bank-independent.
    view.hblank_enabled = false;
    view.fade_bg = 16;
    draw(&mut fb, &view);
    assert_eq!(
        &fb.data[(80 * 240 + 120) * 4..(80 * 240 + 120) * 4 + 4],
        &[0, 0, 0, 255]
    );
}
