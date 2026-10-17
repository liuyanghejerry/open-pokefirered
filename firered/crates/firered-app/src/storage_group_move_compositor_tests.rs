//! Sole live graphics helper, using full normal input owner callbacks and
//! independent original C BG/OAM/reference pixels. Presentation postpasses
//! have the same explicit boundary as the accepted scroll graphics stage.
use super::*;
use crate::storage_core::StorageRuntime;
use dotzuki_engine::render_config::RenderConfig;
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
    templates: &[firered_data::Mon; 3],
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
                other => panic!("undeclared controlled source species{other}"),
            };
            let mut mon = templates[index].clone();
            mon.personality = u32::from_le_bytes(record[..4].try_into().unwrap());
            mon.ot_id = u32::from_le_bytes(record[4..8].try_into().unwrap());
            assert!(b.insert_slot(slot, mon).unwrap().is_none());
        }
    }
    game.pc_box_cursor = n(row, "current_box");
    let mut runtime = StorageRuntime::new(2, 0);
    runtime.initialize_box_graphics(game.pc_box_cursor, &game.pc_boxes);
    // Original host's fresh CreateBoxScrollArrows seed has slide/idle zero;
    // the normal in-box cursor matches that state rather than Title bounce.
    runtime.fixture_stop_box_arrows();
    runtime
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
fn pc_storage_group_original_c_whole_graphics_every_callback() {
    let source = rows("oracle/control/states.csv");
    let refs: HashMap<_, _> = rows("render-oracle/group-compositor.csv")
        .into_iter()
        .map(|row| ((n(&row, "case"), n(&row, "frame")), row))
        .collect();
    let rle = std::fs::read(stage().join("render-oracle/group-compositor.rgba-rle")).unwrap();
    let mut active = None;
    let mut game = FireRedGame::new("PalletTown").unwrap();
    let templates = ["CHARIZARD", "RATICATE", "ODDISH"].map(|species| {
        firered_data::Mon::new(firered_data::Pokedex::shared(), species, 20, &["TACKLE"])
    });
    let mut runtime = StorageRuntime::new(2, 0);
    let mut callbacks = 0;
    let mut cases = 0;
    for row in source {
        if row["phase"] != "vblank_after" || matches!(n(&row, "case"), 7 | 10) {
            continue;
        }
        let (case, frame) = (n(&row, "case"), n(&row, "frame"));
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
        let (held, new) = (n(&row, "joy_held") as u8, n(&row, "joy_new") as u8);
        let mut input = InputState::new();
        input.set_from_bitmask(u16::from(held & !new));
        input.begin_frame();
        input.set_from_bitmask(u16::from(held));
        assert!(!runtime.tick(&input, n(&row, "joy_rept") as u16, &mut game));
        let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::TRANSPARENT);
        runtime
            .graphics()
            .unwrap()
            .draw_bg3(&mut fb, (frame + 1) as u32);
        runtime.graphics().unwrap().draw_bg2(&mut fb);
        draw_pc_storage_objects_with_interface(
            &mut fb,
            &runtime,
            &game.party,
            &game.pc_boxes,
            game.pc_box_cursor,
            firered_data::IconDb::shared(),
            true,
        );
        let reference = &refs[&(case, frame)];
        let (offset, length) = (n(reference, "rle_offset"), n(reference, "rle_length"));
        let expected = unpack(&rle[offset..offset + length]);
        if let Some(at) = fb
            .data
            .chunks_exact(4)
            .zip(expected.chunks_exact(4))
            .position(|(a, b)| a != b)
        {
            panic!("whole originalgroup case{case}/frame{frame} x{} y{} actual{:?} expected{:?}\nsource{row:?}\nactual{}",
                at%240,at/240,&fb.data[at*4..at*4+4],&expected[at*4..at*4+4],runtime.debug());
        }
        callbacks += 1;
    }
    assert_eq!(cases, 9);
    assert_eq!(callbacks, 873);
}
