use super::*;
use dotzuki_engine::render_config::RenderConfig;

fn event(value: &serde_json::Value) -> GraphicsEvent {
    match value["kind"].as_str().unwrap() {
        "Header" => GraphicsEvent::Header {
            scene_num: value["scene_num"].as_u64().unwrap() as u8,
        },
        "Description" => GraphicsEvent::Description {
            native_bytes: value["native_bytes"]
                .as_array()
                .unwrap()
                .iter()
                .map(|n| n.as_u64().unwrap() as u8)
                .collect(),
        },
        "CloseDescription" => GraphicsEvent::CloseDescription,
        "CommitBottomBar" => GraphicsEvent::CommitBottomBar,
        "FillTopBar" => GraphicsEvent::FillTopBar,
        "RestoreRow" => GraphicsEvent::RestoreRow {
            row: value["row"].as_u64().unwrap() as u8,
        },
        "RemoveWindows" => GraphicsEvent::RemoveWindows,
        other => panic!("unknown source graphic event: {other}"),
    }
}
fn test_palette() -> [u16; 512] {
    let mut p = [0; 512];
    p[240..256].copy_from_slice(&palette());
    p
}
fn frame() -> FrameBuffer {
    FrameBuffer::new(RenderConfig::new(240, 160), Rgba::rgb(51, 102, 153))
}

#[test]
fn quest_log_graphics_twentyseven_complete_original_c_indexed_window_frames() {
    let cases: serde_json::Value =
        serde_json::from_str(include_str!("../../../../../assets/recreation-quest-log-playback/oracle/graphics-001/cases.json")).unwrap();
    let cases = cases.as_array().unwrap();
    assert_eq!(cases.len(), 27);
    let expected = include_bytes!("../../../../../assets/recreation-quest-log-playback/oracle/graphics-001/indices-a.bin");
    assert_eq!(expected.len(), 27 * 240 * 160);
    let pal = test_palette();
    for (index, case) in cases.iter().enumerate() {
        let mut graphics = QuestLogGraphics::new();
        for value in case["events"].as_array().unwrap() {
            graphics.apply(&event(value));
            graphics.vblank();
        }
        let mut actual = frame();
        graphics.draw(&mut actual, &pal);
        let mut mismatches = Vec::new();
        let mut count = 0;
        for (i, &color) in expected[index * 38400..(index + 1) * 38400]
            .iter()
            .enumerate()
        {
            let rgba = if color == 0 {
                [51, 102, 153, 255]
            } else {
                let raw = pal[240 + usize::from(color)];
                let c = |q: u16| ((q << 3) | (q >> 2)) as u8;
                [c(raw & 31), c((raw >> 5) & 31), c((raw >> 10) & 31), 255]
            };
            if actual.data[i * 4..i * 4 + 4] != rgba {
                count += 1;
                if mismatches.len() < 8 {
                    mismatches.push((
                        i % 240,
                        i / 240,
                        actual.data[i * 4..i * 4 + 4].to_vec(),
                        rgba,
                    ));
                }
            }
        }
        assert_eq!(count, 0, "{}: {mismatches:?}", case["label"]);
    }
}

#[test]
fn quest_log_graphics_cpu_fills_map_only_copies_and_vblank_remain_separate() {
    let pal = test_palette();
    let mut graphics = QuestLogGraphics::new();
    let empty = frame().data;
    graphics.apply(&GraphicsEvent::Header { scene_num: 4 });
    let mut actual = frame();
    graphics.draw(&mut actual, &pal);
    assert_eq!(actual.data, empty, "no invented VBlank");
    graphics.vblank();
    let mut original = frame();
    graphics.draw(&mut original, &pal);
    assert_ne!(original.data, empty);
    graphics.apply(&GraphicsEvent::FillTopBar);
    graphics.vblank();
    let mut filled = frame();
    graphics.draw(&mut filled, &pal);
    assert_eq!(
        filled.data, original.data,
        "source state0 does not copy filled top glyph pixels"
    );
    graphics.apply(&GraphicsEvent::CommitBottomBar);
    graphics.vblank();
    let mut map_only = frame();
    graphics.draw(&mut map_only, &pal);
    assert_eq!(
        map_only.data, original.data,
        "map-only copy cannot publish CPU window pixels"
    );
    graphics.apply(&GraphicsEvent::RestoreRow { row: 0 });
    let mut pending = frame();
    graphics.draw(&mut pending, &pal);
    assert_eq!(pending.data, original.data);
    graphics.vblank();
    let mut wiped = frame();
    graphics.draw(&mut wiped, &pal);
    assert_ne!(wiped.data, original.data);
    assert_eq!(
        &wiped.data[(15 * 240) * 4..(16 * 240) * 4],
        &empty[(15 * 240) * 4..(16 * 240) * 4]
    );
    assert_eq!(
        &wiped.data[(144 * 240) * 4..(145 * 240) * 4],
        &empty[(144 * 240) * 4..(145 * 240) * 4]
    );
    let before = wiped.data.clone();
    graphics.draw(&mut wiped, &pal);
    assert_eq!(
        wiped.data, before,
        "draw does not advance a source row or clock"
    );
}
