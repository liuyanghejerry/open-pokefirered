//! Full normal owner route, with independent original CPU/device BG0 buffers
//! and every pixel of the isolated group plane. Source controlled LR/DMA3
//! cases have a separate component caller; the live eight-key caller here
//! executes all873 normal instant-copy callbacks, without state injection.
use super::*;
use dotzuki_engine::render_config::RenderConfig;
use dotzuki_renderer::{FrameBuffer, Rgba};
use std::{collections::HashMap, path::PathBuf};

type Row = HashMap<String, String>;

fn stage() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../assets/recreation-storage-group-move")
}
fn rows(path: &str) -> Vec<Row> {
    let text = std::fs::read_to_string(stage().join(path)).unwrap();
    let mut lines = text.lines();
    let header: Vec<_> = lines
        .next()
        .unwrap()
        .split(',')
        .map(str::to_owned)
        .collect();
    lines
        .map(|line| {
            header
                .iter()
                .cloned()
                .zip(line.split(',').map(str::to_owned))
                .collect()
        })
        .collect()
}
fn n(row: &Row, key: &str) -> usize {
    row[key].parse().unwrap()
}
fn fixture(
    game: &mut FireRedGame,
    owners: &[u8],
    row: &Row,
    templates: &[Mon; 3],
) -> StorageRuntime {
    game.party.clear();
    for box_id in 0..14 {
        let b = &mut game.pc_boxes[box_id];
        let occupied: Vec<_> = b.occupied_slots().map(|(slot, _)| slot).collect();
        for slot in occupied {
            b.remove_slot(slot);
        }
        b.name = format!("BOX{}", box_id + 1);
        b.wallpaper = box_id as u8 % 16;
        for slot in 0..30 {
            let record = &owners[(box_id * 30 + slot) * 80..(box_id * 30 + slot + 1) * 80];
            let index = match record[8] {
                0 => continue,
                6 => 0,
                20 => 1,
                43 => 2,
                other => panic!("undeclared controlled icon species{other}"),
            };
            let mut mon = templates[index].clone();
            mon.personality = u32::from_le_bytes(record[..4].try_into().unwrap());
            mon.ot_id = u32::from_le_bytes(record[4..8].try_into().unwrap());
            assert!(b.insert_slot(slot, mon).unwrap().is_none());
        }
    }
    game.pc_box_cursor = n(row, "current_box");
    StorageRuntime::new(2, 0)
}
fn unpack(bytes: &[u8]) -> Vec<u8> {
    assert_eq!(bytes.len() % 8, 0);
    let mut result = Vec::with_capacity(240 * 160 * 4);
    for run in bytes.chunks_exact(8) {
        let count = u32::from_le_bytes(run[..4].try_into().unwrap());
        for _ in 0..count {
            result.extend_from_slice(&run[4..]);
        }
    }
    assert_eq!(result.len(), 240 * 160 * 4);
    result
}

#[test]
fn storage_group_normal_runtime_original_cpu_copied_bg0_and_every_pixel() {
    let source = rows("oracle/control/states.csv");
    let refs: HashMap<_, _> = rows("render-oracle/bg0-frames.csv")
        .into_iter()
        .map(|r| ((n(&r, "case"), n(&r, "frame")), r))
        .collect();
    let rle = std::fs::read(stage().join("render-oracle/bg0-frames.rgba-rle")).unwrap();
    let mut windows: HashMap<usize, Vec<u8>> = HashMap::new();
    let mut active = None;
    let mut game = FireRedGame::new("PalletTown").unwrap();
    let templates = ["CHARIZARD", "RATICATE", "ODDISH"]
        .map(|species| Mon::new(Pokedex::shared(), species, 20, &["TACKLE"]));
    let mut runtime = StorageRuntime::new(2, 0);
    let mut count = 0;
    let mut cases = 0;
    for row in source {
        if row["phase"] != "vblank_after" || matches!(n(&row, "case"), 7 | 10) {
            continue;
        }
        let case = n(&row, "case");
        let frame = n(&row, "frame");
        if active != Some(case) {
            let owners = std::fs::read(stage().join(format!(
                "oracle/control/owners-{:06}.bin",
                n(&row, "owner_snapshot")
            )))
            .unwrap();
            assert_eq!(owners.len(), 450 * 80);
            runtime = fixture(&mut game, &owners, &row, &templates);
            active = Some(case);
            cases += 1;
        }
        let held = n(&row, "joy_held") as u8;
        let new = n(&row, "joy_new") as u8;
        let mut input = InputState::new();
        input.set_from_bitmask(u16::from(held & !new));
        input.begin_frame();
        input.set_from_bitmask(u16::from(held));
        assert!(!runtime.tick(&input, n(&row, "joy_rept") as u16, &mut game));
        let window_id = n(&row, "window_snapshot");
        let window = windows.entry(window_id).or_insert_with(|| {
            std::fs::read(stage().join(format!("oracle/control/window-{window_id:06}.bin")))
                .unwrap()
        });
        assert_eq!(window.len(), 52224);
        let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::TRANSPARENT);
        if let Some(group) = &runtime.group {
            assert_eq!(
                group.window_pixels(),
                &window[..23040],
                "CPU case{case}/frame{frame} {row:?}"
            );
            assert_eq!(
                group.copied_window_pixels(),
                &window[23040..46080],
                "copied case{case}/frame{frame} {row:?}"
            );
            for (actual, offset, label) in [
                (group.window_tilemap(), 46080, "CPUmap"),
                (group.copied_window_tilemap(), 48128, "copiedmap"),
            ] {
                let expected: Vec<_> = window[offset..offset + 2048]
                    .chunks_exact(2)
                    .map(|b| u16::from_le_bytes(b.try_into().unwrap()))
                    .collect();
                assert_eq!(actual, expected, "{label} case{case}/frame{frame} {row:?}");
            }
            let debug = group.debug();
            for key in ["bg0_x", "bg0_y", "bg_steps", "state"] {
                let source_key = if key == "state" { "func_state" } else { key };
                assert_eq!(
                    debug[key].as_u64().unwrap() as usize,
                    n(&row, source_key),
                    "{key} case{case}/frame{frame} {row:?}"
                );
            }
            assert_eq!(
                debug["bg0_visible"].as_bool().unwrap(),
                row["bg0_visible"] == "1"
            );
            assert_eq!(debug["bg0_8bpp"].as_bool().unwrap(), row["bg0_8bpp"] == "1");
            group.draw_bg0(&mut fb);
        }
        let reference = &refs[&(case, frame)];
        let offset = n(reference, "rle_offset");
        let length = n(reference, "rle_length");
        let expected = unpack(&rle[offset..offset + length]);
        if let Some(at) = fb
            .data
            .chunks_exact(4)
            .zip(expected.chunks_exact(4))
            .position(|(a, b)| a != b)
        {
            panic!(
                "originalBG0 case{case}/frame{frame} x{} y{} actual{:?} expected{:?} {row:?}",
                at % 240,
                at / 240,
                &fb.data[at * 4..at * 4 + 4],
                &expected[at * 4..at * 4 + 4]
            );
        }
        count += 1;
    }
    assert_eq!(cases, 9);
    assert_eq!(count, 873);
}
