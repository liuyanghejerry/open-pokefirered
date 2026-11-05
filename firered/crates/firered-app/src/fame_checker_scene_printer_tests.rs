use super::*;

fn printer_scene(speed: u8, flags: TextFlags) -> Scene {
    let mut scene = Scene::new(
        Bank::default(),
        Context {
            player: vec![0xcc, 0xbf, 0xbe, 255],
            rival: vec![0xbc, 0xc6, 0xcf, 0xbf, 255],
            female: false,
            strings: [vec![255], vec![255], vec![255]],
        },
        speed,
        true,
        false,
        flags,
    );
    for _ in 0..120 {
        if scene.task == Task::Top {
            break;
        }
        scene
            .frame_with_vblank(&InputState::new(), 0, false)
            .unwrap();
    }
    assert_eq!(scene.task, Task::Top);
    assert_eq!(
        scene.known(),
        0,
        "A must only advance the controlled printer"
    );
    scene.vblank(true);
    scene.take_sounds();
    scene
}

#[test]
fn fame_all_original_messages_match_printer_cpu_and_dma_each_callback() {
    let oracle: serde_json::Value = serde_json::from_str(include_str!(
        "../../../assets/fame_checker_native/printer/printer-cases.json"
    ))
    .unwrap();
    assert_printer_cases(oracle);
}

#[test]
fn fame_inherited_text_flags_match_original_printer_each_callback() {
    let oracle: serde_json::Value = serde_json::from_str(include_str!(
        "../../../assets/fame_checker_native/text-flags/text-flags-cases.json"
    ))
    .unwrap();
    assert_printer_cases(oracle);
}

fn assert_printer_cases(oracle: serde_json::Value) {
    let mut total_frames = 0;
    for case in oracle["cases"].as_array().unwrap() {
        let text = case["text"].as_u64().unwrap() as usize;
        let symbol = oracle["names"][text].as_str().unwrap();
        let speed = case["speed"].as_u64().unwrap() as u8;
        let mode = case["mode"].as_u64().unwrap();
        let flags = TextFlags {
            can_ab_speed_up: case["can_ab"].as_u64().map_or(true, |v| v != 0),
            auto_scroll: case["auto_scroll"].as_u64().is_some_and(|v| v != 0),
        };
        let mut scene = printer_scene(speed, flags);
        // Controlled post-loader Top task; the same Scene printer and video
        // callbacks serve Flavor and PICK. Controller routing has its own oracle.
        scene.print(&ui::data().texts[symbol]).unwrap();
        let mut digest = 14695981039346656037u64;
        let mut waiting = 0;
        let mut sounds = 0;
        let frames = case["frames"].as_u64().unwrap();
        for frame in 0..frames {
            let before = scene.printer.as_ref().unwrap().battle_projection();
            let wait = matches!(before["state"].as_u64().unwrap(), 1..=3);
            waiting = if wait { waiting + 1 } else { 0 };
            let pressed = if mode == 1 {
                frame % 11 == 0
            } else {
                wait && waiting % 23 == 0
            };
            let held = if mode == 1 { frame % 11 < 7 } else { pressed };
            let input = InputState::from_explicit_channels(u16::from(held), 0, u16::from(pressed));
            assert!(scene.frame(&input, 0, false).unwrap());
            assert_eq!(scene.task, Task::Top);
            sounds += scene.take_sounds().len() as u32;
            let p = scene.printer.as_ref().unwrap().battle_projection();
            let active = p["active"].as_bool().unwrap();
            assert_eq!(
                active,
                frame + 1 < frames,
                "{symbol} speed{speed} mode{mode} frame{frame}: EOS"
            );
            let hold = mode == 1 && frame % 7 < 3 && active;
            let callback = !(mode == 1 && frame % 13 < 3);
            let mut record = vec![
                u8::from(pressed),
                u8::from(held),
                u8::from(hold),
                u8::from(callback),
            ];
            record.extend([
                p["state"].as_u64().unwrap() as u8,
                u8::from(active),
                p["delay_counter"].as_u64().unwrap() as u8,
                u8::from(p["sped_up"].as_bool().unwrap()),
                p["pen"][0].as_u64().unwrap() as u8,
                p["pen"][1].as_u64().unwrap() as u8,
                p["arrow_delay"].as_u64().unwrap() as u8,
                p["arrow_y"].as_u64().unwrap() as u8,
                p["scroll_distance"].as_u64().unwrap() as u8,
                p["auto_scroll_delay"].as_u64().unwrap() as u8,
                p["colors"][1].as_u64().unwrap() as u8,
                p["colors"][0].as_u64().unwrap() as u8,
                p["colors"][2].as_u64().unwrap() as u8,
                p["text_speed"].as_u64().unwrap() as u8,
            ]);
            record.extend((p["offset"].as_u64().unwrap() as u16).to_le_bytes());
            record.extend((p["copies"].as_u64().unwrap() as u32).to_le_bytes());
            record.extend(sounds.to_le_bytes());
            let [cpu, visible, pending] = scene.video.message_snapshot();
            for n in [cpu, visible, pending] {
                record.extend(n.to_le_bytes());
            }
            scene.video.hold_dma = hold;
            scene.vblank(callback);
            let [after_cpu, visible, pending] = scene.video.message_snapshot();
            assert_eq!(after_cpu, cpu, "VBlank must not draw CPU glyphs");
            for n in [visible, pending] {
                record.extend(n.to_le_bytes());
            }
            assert_eq!(record.len(), 48);
            if frame < 4 {
                let expected: Vec<u8> = case["first"][frame as usize]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_u64().unwrap() as u8)
                    .collect();
                assert_eq!(
                    record, expected,
                    "{symbol} speed{speed} mode{mode} frame{frame}"
                );
            }
            for byte in record {
                digest = (digest ^ u64::from(byte)).wrapping_mul(1099511628211);
            }
        }
        assert_eq!(
            format!("{digest:016x}"),
            case["digest"].as_str().unwrap(),
            "{symbol} speed{speed} mode{mode}: full callback stream"
        );
        let [cpu, visible, pending] = scene.video.message_snapshot();
        assert_eq!(u64::from(cpu), case["cpu"].as_u64().unwrap());
        assert_eq!(u64::from(visible), case["visible"].as_u64().unwrap());
        assert_eq!(pending, 0);
        total_frames += frames;
    }
    eprintln!(
        "Fame printer: {} cases, {total_frames} callback pairs",
        oracle["cases"].as_array().unwrap().len()
    );
}
