//! Owner integration against the complete C task + AnimateSprites trace.
//! The native route tests separately exercise the public menus. DMA-delay
//! profiles belong to graphics/control tests; this backend predecodes assets.
use super::*;
use std::collections::HashMap;
use std::io::{BufRead, BufReader};

type Row = HashMap<String, String>;
fn n(row: &Row, key: &str) -> i64 {
    row[key].parse().unwrap()
}
fn directory() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../assets/recreation-storage-scroll/oracle/scroll")
}
fn parsed(headers: &[String], line: &str) -> Row {
    headers
        .iter()
        .cloned()
        .zip(line.split(',').map(String::from))
        .collect()
}
fn cases() -> HashMap<(i64, i64), Row> {
    let csv = std::fs::read_to_string(directory().join("cases.csv")).unwrap();
    let mut lines = csv.lines();
    let headers: Vec<_> = lines.next().unwrap().split(',').map(String::from).collect();
    lines
        .map(|line| {
            let row = parsed(&headers, line);
            ((n(&row, "case"), n(&row, "transition")), row)
        })
        .collect()
}
fn mon(boxid: usize, slot: usize) -> Mon {
    static TEMPLATES: std::sync::OnceLock<[Mon; 3]> = std::sync::OnceLock::new();
    let mut mon = TEMPLATES.get_or_init(|| {
        ["CHARIZARD", "RATICATE", "ODDISH"]
            .map(|species| Mon::new(Pokedex::shared(), species, 20, &["TACKLE"]))
    })[slot % 3]
        .clone();
    mon.personality = (boxid * 100 + slot) as u32;
    mon.ot_id = 0x12340000 + mon.personality;
    mon.markings = slot as u8;
    mon.pokerus = 0x79;
    mon.pp_ups = [1, 2, 3, 0];
    mon.nickname = format!("B{boxid}S{slot}");
    mon
}
fn fixture(game: &mut FireRedGame, case: &Row, held: bool) -> StorageRuntime {
    let from = n(case, "from_box") as usize;
    let target = n(case, "target") as usize;
    let sparse = matches!(n(case, "seed_kind"), 2 | 6);
    for id in 0..14 {
        let b = &mut game.pc_boxes[id];
        b.name = format!("BOX{}", id + 1);
        b.wallpaper = id as u8;
        b.mons.clear();
        b.slot_positions.clear();
        let occupancy = if id == from {
            n(case, "from_occupancy")
        } else if id == target {
            n(case, "target_occupancy")
        } else if sparse {
            (1 << 0) | (1 << 7) | (1 << 29)
        } else {
            (1 << 30) - 1
        };
        for slot in 0..30 {
            if occupancy & (1 << slot) != 0 {
                b.insert_slot(slot, mon(id, slot)).unwrap();
            }
        }
    }
    game.pc_boxes[from].wallpaper = n(case, "from_wallpaper") as u8;
    game.pc_boxes[target].wallpaper = n(case, "target_wallpaper") as u8;
    game.party = vec![mon(20, 0), mon(20, 1), mon(20, 2)];
    game.pc_box_cursor = from;
    game.pc_deposit_box = 11;
    let mut runtime = StorageRuntime::new(2, game.party.len());
    if held {
        runtime.held = Some(mon(21, 29));
    }
    runtime.cursor.restore_position(Area::Title, 0, held);
    runtime.initialize_box_graphics(from, &game.pc_boxes);
    // The original fixture starts with CreateBoxScrollArrows' state0;
    // public JUMP stops the arrows before entering this task, too.
    runtime.animate_box_arrows(false);
    runtime
}

#[test]
fn storage_scroll_full_c_owner_commit_busy_input_and_persistent_background() {
    let metadata = cases();
    let reader = BufReader::new(std::fs::File::open(directory().join("states.csv")).unwrap());
    let mut lines = reader.lines();
    let headers: Vec<_> = lines
        .next()
        .unwrap()
        .unwrap()
        .split(',')
        .map(String::from)
        .collect();
    let mut active_case = None;
    let mut active_transition = None;
    let mut runtime = StorageRuntime::new(2, 0);
    let mut game = FireRedGame::new("PalletTown").unwrap();
    let mut ownership = (
        game.party.clone(),
        game.pc_boxes.clone(),
        runtime.held.clone(),
    );
    let mut compared = 0;
    let mut transitions = 0;
    for line in lines {
        let line = line.unwrap();
        let row = parsed(&headers, &line);
        if row["phase"] != "animate_after" {
            continue;
        }
        let id = n(&row, "case");
        let transition = n(&row, "transition");
        let case = &metadata[&(id, transition)];
        // Same-target direct ScrollToBox is a diagnostic UI bypass, and
        // seed7 uses custom names covered by the complete renderer fixture.
        if n(case, "dma_delay") != 0 || matches!(n(case, "seed_kind"), 1 | 7) {
            continue;
        }
        if active_case != Some(id) {
            runtime = fixture(&mut game, case, id % 2 == 0);
            ownership = (
                game.party.clone(),
                game.pc_boxes.clone(),
                runtime.held.clone(),
            );
            active_case = Some(id);
            active_transition = None;
        }
        if active_transition != Some(transition) {
            assert_eq!(game.pc_box_cursor as i64, n(case, "from_box"));
            assert_eq!(
                runtime.graphics().unwrap().bg2_x() as i64,
                n(case, "seed_bg2_x")
            );
            runtime.deposit_box = n(case, "target") as usize;
            runtime.task = Task::Jump(2);
            active_transition = Some(transition);
            transitions += 1;
        }
        let raw = if runtime.task != Task::Main && id % 2 == 0 {
            255
        } else {
            0
        };
        let input = crate::mon_markings::test_support::input(raw.into());
        assert!(!runtime.tick(&input, raw, &mut game), "{row:?}");
        assert_eq!(
            game.pc_box_cursor as i64,
            n(&row, "current_box"),
            "commit: {row:?}"
        );
        assert_eq!(
            runtime.task == Task::Main,
            n(&row, "busy") == 0,
            "task: {row:?}"
        );
        let graphics = runtime.graphics().unwrap().debug();
        for (key, source) in [
            ("bg2_x", "bg2_x"),
            ("wallpaper_offset", "paper_bank"),
            ("icon_state", "icon_state"),
            ("icon_distance", "icon_distance"),
            ("icon_incoming", "icon_incoming"),
            ("icon_pos", "icon_pos"),
            ("icon_column", "icon_column"),
            ("icon_speed", "icon_speed"),
            ("title_bank", "title_cycle"),
        ] {
            assert_eq!(
                graphics[key].as_i64(),
                Some(n(&row, source)),
                "{key}: {row:?}"
            );
        }
        assert_eq!(
            (&game.party, &game.pc_boxes, &runtime.held),
            (&ownership.0, &ownership.1, &ownership.2),
            "full payload/physical ownership: {row:?}"
        );
        assert_eq!(game.pc_deposit_box, 11, "JUMP cannot write STORE memory");
        compared += 1;
    }
    assert_eq!(transitions, 217); //182 different pairs +16 route legs +3 occupancy +16 wallpapers
    assert_eq!(compared, 12_540, "all selected callback rows are exercised");
}

#[test]
fn storage_scroll_source_fresh_hand_clock_loading_and_animation_restart() {
    let reader = BufReader::new(flate2::read::GzDecoder::new(
        std::fs::File::open(directory().join("sprites.csv.gz")).unwrap(),
    ));
    let mut lines = reader.lines();
    let headers: Vec<_> = lines
        .next()
        .unwrap()
        .unwrap()
        .split(',')
        .map(String::from)
        .collect();
    let mut source = Vec::new();
    for line in lines {
        let row = parsed(&headers, &line.unwrap());
        if n(&row, "case") > 3 {
            break;
        }
        if n(&row, "case") == 3 && row["phase"] == "animate_after" && n(&row, "kind") == 3 {
            source.push(row);
        }
    }
    assert_eq!(source.len(), 60);
    for loading in [false, true] {
        let mut runtime = StorageRuntime::new(2, 0);
        let mut game = FireRedGame::new("PalletTown").unwrap();
        runtime.fixture_cursor(Area::Title, 0);
        for row in &source {
            if loading {
                runtime.animate_loading();
            } else {
                runtime.tick(&InputState::new(), 0, &mut game);
            }
            assert_eq!(
                runtime.hand_frame() as i64 * 16,
                n(row, "image_value"),
                "fresh/loading={loading}: {row:?}"
            );
        }
        // A task-started animation consumes BeginAnim in the same callback.
        runtime.cursor.restore_position(Area::Title, 0, true);
        runtime.tick(&InputState::new(), 0, &mut game);
        runtime.cursor.restore_position(Area::Title, 0, false);
        runtime.tick(&InputState::new(), 0, &mut game);
        for (i, row) in source.iter().enumerate() {
            if i != 0 {
                runtime.tick(&InputState::new(), 0, &mut game);
            }
            assert_eq!(
                runtime.hand_frame() as i64 * 16,
                n(row, "image_value"),
                "same-callback restart: {row:?}"
            );
        }
    }
}
