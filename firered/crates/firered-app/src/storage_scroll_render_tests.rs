//! Every pixel of the live common storage graphics compositor against frozen
//! original-C VRAM/OAM. Display/window/wave/closeFlash postpasses are outside
//! this layer. The full production owner is advanced, with no expected-state
//! injection during a transition.
use super::*;
use crate::{storage_core::StorageRuntime, storage_cursor::Area};
use dotzuki_engine::render_config::RenderConfig;
use std::collections::HashMap;

type Row = HashMap<String, String>;
fn n(row: &Row, key: &str) -> usize {
    row[key].parse().unwrap()
}
fn directory() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../assets/recreation-storage-scroll/render-oracle")
}
fn csv(name: &str) -> Vec<Row> {
    let text = std::fs::read_to_string(directory().join(name)).unwrap();
    let mut lines = text.lines();
    let headers: Vec<_> = lines.next().unwrap().split(',').map(String::from).collect();
    lines
        .map(|line| {
            headers
                .iter()
                .cloned()
                .zip(line.split(',').map(String::from))
                .collect()
        })
        .collect()
}
fn metadata() -> HashMap<(usize, usize), Row> {
    let rows: Vec<Row> = serde_json::from_slice(
        &std::fs::read(directory().join("scroll-case-metadata.json")).unwrap(),
    )
    .unwrap();
    rows.into_iter()
        .map(|r| ((n(&r, "case"), n(&r, "transition")), r))
        .collect()
}
fn fixture(case: &Row, game: &mut FireRedGame, templates: &[Mon; 3]) -> StorageRuntime {
    let from = n(case, "from_box");
    let target = n(case, "target");
    // These identities and cells are declared original C GetBoxMonData leaves
    // in oracle/scroll/schema.json, rather than geometry inferred from output.
    let sparse = matches!(n(case, "seed_kind"), 2 | 6 | 7);
    for boxid in 0..14 {
        let b = &mut game.pc_boxes[boxid];
        b.name = format!("BOX{}", boxid + 1);
        b.wallpaper = boxid as u8;
        b.mons.clear();
        b.slot_positions.clear();
        let occupancy = if boxid == from {
            n(case, "from_occupancy")
        } else if boxid == target {
            n(case, "target_occupancy")
        } else if sparse {
            (1 << 0) | (1 << 7) | (1 << 29)
        } else {
            (1 << 30) - 1
        };
        for slot in 0..30 {
            if occupancy & (1 << slot) != 0 {
                let mut mon = templates[slot % 3].clone();
                mon.personality = (boxid * 100 + slot) as u32;
                b.insert_slot(slot, mon).unwrap();
            }
        }
    }
    game.pc_boxes[from].wallpaper = n(case, "from_wallpaper") as u8;
    game.pc_boxes[target].wallpaper = n(case, "target_wallpaper") as u8;
    match n(case, "case") {
        617 => game.pc_boxes[target].name = "A".into(),
        618 => game.pc_boxes[target].name = "AAAAAAAA".into(),
        619 => game.pc_boxes[target].name = "W1I2ABCD".into(),
        _ => {}
    }
    game.party.clear();
    game.pc_box_cursor = from;
    let mut runtime = StorageRuntime::new(2, 0);
    runtime.fixture_cursor(Area::Title, 0);
    runtime.initialize_box_graphics(from, &game.pc_boxes);
    runtime.fixture_stop_box_arrows();
    runtime
}
fn unpack_rle(data: &[u8]) -> Vec<u8> {
    assert_eq!(data.len() % 8, 0);
    let mut result = Vec::with_capacity(240 * 160 * 4);
    for run in data.chunks_exact(8) {
        let count = u32::from_le_bytes(run[..4].try_into().unwrap()) as usize;
        for _ in 0..count {
            result.extend_from_slice(&run[4..]);
        }
    }
    assert_eq!(result.len(), 240 * 160 * 4);
    result
}
#[test]
fn pc_storage_scroll_original_c_whole_layer_each_callback() {
    let cases = metadata();
    let references = csv("scroll-layers.csv");
    let mut data = Vec::new();
    std::io::Read::read_to_end(
        &mut flate2::read::GzDecoder::new(
            std::fs::File::open(directory().join("scroll-layers.rgba-rle.gz")).unwrap(),
        ),
        &mut data,
    ).unwrap();
    let mut active_case = None;
    let mut active_transition = None;
    let mut runtime = StorageRuntime::new(2, 0);
    let mut game = FireRedGame::new("PalletTown").unwrap();
    let mut callback = 0u32;
    let mut compared = 0usize;
    let mut owners = game.pc_boxes.clone();
    let templates = ["CHARIZARD", "RATICATE", "ODDISH"]
        .map(|species| Mon::new(Pokedex::shared(), species, 20, &["TACKLE"]));
    for row in references {
        let case = n(&row, "case");
        let transition = n(&row, "transition");
        let seed = &cases[&(case, transition)];
        if active_case != Some(case) {
            runtime = fixture(seed, &mut game, &templates);
            owners = game.pc_boxes.clone();
            callback = 0;
            active_case = Some(case);
            active_transition = None;
        }
        if active_transition != Some(transition) {
            assert_eq!(game.pc_box_cursor, n(seed, "from_box"));
            runtime.fixture_jump(n(seed, "target") as u8);
            active_transition = Some(transition);
        }
        assert!(!runtime.tick(&InputState::new(), 0, &mut game));
        callback += 1;
        let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::TRANSPARENT);
        // The sole live PcMenu path uses this same drifting BG3 and graphics
        // owner before the shared true-interface OBJ/BG1 compositor.
        runtime.graphics().unwrap().draw_bg3(&mut fb, callback);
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
        let offset = n(&row, "rle_offset");
        let length = n(&row, "rle_length");
        let expected = unpack_rle(&data[offset..offset + length]);
        if let Some(at) = fb
            .data
            .chunks_exact(4)
            .zip(expected.chunks_exact(4))
            .position(|(a, b)| a != b)
        {
            panic!("source case {case} transition {transition} frame {} x{} y{} actual {:?} expected {:?}",n(&row,"frame"),at%240,at/240,&fb.data[at*4..at*4+4],&expected[at*4..at*4+4]);
        }
        assert_eq!(game.pc_boxes, owners, "scroll changed operational Mon data");
        assert!(game.party.is_empty());
        assert!(runtime.held().is_none());
        compared += 1;
    }
    assert_eq!(cases.len(), 45);
    assert_eq!(compared, 2175);
}
