//! Real normal-runtime entry and callback integration against unchanged C
//! TaskMain/CB2 lifecycles. The C caller supplies independent new/repeat/held
//! channels; native input_frame separately proves actual ReadKeys continuity.
use super::*;
use std::collections::{BTreeMap, HashMap};
use std::io::{BufRead, BufReader};

type Row = HashMap<String, String>;

fn number(row: &Row, key: &str) -> i64 {
    row[key].parse().unwrap()
}

fn directory() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../assets/recreation-storage-group-move/oracle/control")
}

fn source_mon(raw: &[u8]) -> Option<Mon> {
    let species = match raw[8] {
        0 => return None,
        6 => "CHARIZARD",
        20 => "RATICATE",
        43 => "ODDISH",
        species => panic!("undeclared controlled source species {species}"),
    };
    let mut mon = Mon::new(Pokedex::shared(), species, 20, &["TACKLE", "GROWL"]);
    mon.personality = u32::from_le_bytes(raw[..4].try_into().unwrap());
    mon.ot_id = u32::from_le_bytes(raw[4..8].try_into().unwrap());
    mon.nickname = format!("M{}", mon.ot_id);
    mon.ot_name = "SOURCE".into();
    mon.hp = 3; // Group MOVE copies boxed contents, unlike BoxMonToMon.
    mon.markings = 0xe0 | (mon.personality as u8 & 0x1f);
    mon.pokerus = 0x79;
    mon.pp_ups = [3, 2, 1, 0];
    mon.moves[0].1 = 1;
    mon.known_moves = vec!["TACKLE".into(), "GROWL".into(), "LEER".into()];
    mon.ivs = [31, 1, 29, 3, 27, 5];
    mon.evs = [64, 63, 62, 61, 60, 59];
    mon.friendship = 231;
    mon.beauty = 170;
    mon.champion_ribbon = true;
    mon.modern_fateful_encounter = true;
    mon.met_location = Some(255);
    mon.met_game = 4;
    mon.language = 1;
    mon.met_place = "PRIVATE SOURCE".into();
    mon.met_level = 7;
    mon.held_item = Some("ORAN_BERRY".into());
    Some(mon)
}

fn load_owners(id: i64, cache: &mut HashMap<i64, Vec<u8>>) -> &[u8] {
    cache.entry(id).or_insert_with(|| {
        let bytes = std::fs::read(directory().join(format!("owners-{id:06}.bin"))).unwrap();
        assert_eq!(
            bytes.len(),
            450 * 80,
            "420 physical box + 30 carried records"
        );
        bytes
    })
}

fn record<'a>(owners: &'a [u8], position: usize) -> &'a [u8] {
    &owners[position * 80..(position + 1) * 80]
}

fn raw_id(raw: &[u8]) -> Option<u32> {
    (raw[8] != 0).then(|| u32::from_le_bytes(raw[4..8].try_into().unwrap()))
}

fn full_owners(runtime: &StorageRuntime, game: &FireRedGame) -> Vec<String> {
    let mut owners: Vec<String> = game
        .party
        .iter()
        .chain(
            game.pc_boxes
                .iter()
                .flat_map(|b| b.occupied_slots().map(|(_, m)| m)),
        )
        .chain(runtime.held.iter())
        .map(|m| serde_json::to_string(m).unwrap())
        .collect();
    if let Some(group) = &runtime.group {
        if group.owns_payload() {
            owners.extend(
                group
                    .payload()
                    .iter()
                    .flatten()
                    .map(|m| serde_json::to_string(m).unwrap()),
            );
        }
    }
    owners.sort_unstable();
    owners
}

fn fixture(row: &Row, owners: &[u8]) -> (FireRedGame, StorageRuntime, BTreeMap<u32, Mon>) {
    let mut game = FireRedGame::new("PalletTown").unwrap();
    let mut source = BTreeMap::new();
    for box_id in 0..14 {
        let b = &mut game.pc_boxes[box_id];
        let occupied: Vec<_> = b.occupied_slots().map(|(slot, _)| slot).collect();
        for slot in occupied {
            b.remove_slot(slot).unwrap();
        }
        b.name = format!("BOX{}", box_id + 1);
        b.wallpaper = box_id as u8 % 16;
        for slot in 0..30 {
            if let Some(mon) = source_mon(record(owners, box_id * 30 + slot)) {
                assert!(source.insert(mon.ot_id, mon.clone()).is_none());
                assert!(b.insert_slot(slot, mon).unwrap().is_none());
            }
        }
    }
    game.party = (0..6)
        .map(|id| {
            let mut mon = Mon::new(Pokedex::shared(), "HORSEA", 20, &["BUBBLE"]);
            mon.nickname = format!("PARTY{id}");
            mon.ot_id = 90000 + id;
            mon.markings = 0xc0 | id as u8;
            mon
        })
        .collect();
    game.pc_box_cursor = number(row, "current_box") as usize;
    let runtime = StorageRuntime::new(2, game.party.len());
    (game, runtime, source)
}

fn current_species(runtime: &StorageRuntime, game: &FireRedGame) -> i64 {
    match runtime
        .display_mon(&game.party, &game.pc_boxes, game.pc_box_cursor)
        .map(|m| m.species.as_str())
    {
        None => 0,
        Some("CHARIZARD") => 6,
        Some("RATICATE") => 20,
        Some("ODDISH") => 43,
        other => panic!("unexpected source-display species {other:?}"),
    }
}

fn compare_cells(
    runtime: &StorageRuntime,
    game: &FireRedGame,
    owners: &[u8],
    source: &BTreeMap<u32, Mon>,
    group_owned: bool,
    row: &Row,
) {
    for box_id in 0..14 {
        for slot in 0..30 {
            let expected = raw_id(record(owners, box_id * 30 + slot)).map(|id| &source[&id]);
            assert_eq!(
                game.pc_boxes[box_id].get_slot(slot),
                expected,
                "box{box_id}/slot{slot}: {row:?}"
            );
        }
    }
    let actual_owned = runtime.group.as_ref().is_some_and(|g| g.owns_payload());
    assert_eq!(
        actual_owned, group_owned,
        "group's actionable owner gate: {row:?}"
    );
    if group_owned {
        let payload = runtime.group.as_ref().unwrap().payload();
        let size = number(row, "cols") as usize * number(row, "rows") as usize;
        assert_eq!(
            payload.len(),
            size,
            "row-major holes are physical cells: {row:?}"
        );
        for (slot, actual) in payload.iter().enumerate() {
            let expected = raw_id(record(owners, 420 + slot)).map(|id| &source[&id]);
            assert_eq!(
                actual.as_ref(),
                expected,
                "group relative slot{slot}: {row:?}"
            );
        }
    }
    assert!(
        runtime.held.is_none(),
        "no single-Mon owner in a group/source boundary trace"
    );
}

#[test]
fn storage_group_complete_c_task_lifecycles_preserve_every_physical_owner_and_payload() {
    let mut lines =
        BufReader::new(std::fs::File::open(directory().join("states.csv")).unwrap()).lines();
    let headers: Vec<String> = lines
        .next()
        .unwrap()
        .unwrap()
        .split(',')
        .map(String::from)
        .collect();
    let mut cache = HashMap::new();
    let mut windows = HashMap::new();
    let mut active = None;
    let mut game = FireRedGame::new("PalletTown").unwrap();
    let mut runtime = StorageRuntime::new(2, 0);
    let mut source = BTreeMap::new();
    let mut baseline = Vec::new();
    let mut party = Vec::new();
    let mut bag = serde_json::Value::Null;
    let mut metadata = Vec::new();
    let mut group_owned = false;
    let mut compared = 0;
    let mut cases = 0;
    for line in lines {
        let line = line.unwrap();
        let row: Row = headers
            .iter()
            .cloned()
            .zip(line.split(',').map(String::from))
            .collect();
        if row["phase"] != "animate_after" {
            continue;
        }
        // Standard renderer input has eight buttons. The independent module
        // matrix covers LR (case7); source DMA3 waits (case10) are likewise
        // module readiness tests. Production's software copies are synchronous.
        // Actual edge-scroll routes prove wrapping without a new hotkey.
        if matches!(number(&row, "case"), 7 | 10) {
            continue;
        }
        let owners = load_owners(number(&row, "owner_snapshot"), &mut cache);
        if active != Some(number(&row, "case")) {
            (game, runtime, source) = fixture(&row, owners);
            baseline = full_owners(&runtime, &game);
            party = game.party.clone();
            bag = serde_json::to_value(&game.bag.slots).unwrap();
            metadata = game
                .pc_boxes
                .iter()
                .map(|b| (b.name.clone(), b.wallpaper))
                .collect::<Vec<_>>();
            active = Some(number(&row, "case"));
            group_owned = false;
            cases += 1;
        }
        let held = number(&row, "joy_held") as u8;
        let new = number(&row, "joy_new") as u8;
        assert_eq!(
            new & !held,
            0,
            "the controlled source NEW mask must be held"
        );
        let mut input = InputState::new();
        input.set_from_bitmask(u16::from(held & !new));
        input.begin_frame();
        input.set_from_bitmask(u16::from(held));
        game.sfx.begin_frame();
        let before = game.sfx.total();
        assert!(
            !runtime.tick(&input, number(&row, "joy_rept") as u16, &mut game),
            "{row:?}"
        );
        game.sfx.finish_frame();
        let actual_sounds: Vec<_> = game
            .sfx
            .recent()
            .iter()
            .rev()
            .take((game.sfx.total() - before) as usize)
            .map(|event| event.id)
            .collect();
        let mut expected_sounds = Vec::new();
        if row["events"].contains("se-select") {
            expected_sounds.push(firered_data::sfx::SE_SELECT);
        }
        if row["events"].contains("se-failure") {
            expected_sounds.push(firered_data::sfx::SE_FAILURE);
        }
        assert_eq!(
            actual_sounds, expected_sounds,
            "source TaskMain caller SE: {row:?}"
        );

        if row["events"].contains("zero-source-80bytes") {
            group_owned = true;
        }
        if row["events"].contains("set-target-80bytes") {
            group_owned = false;
        }
        compare_cells(&runtime, &game, owners, &source, group_owned, &row);
        assert_eq!(
            full_owners(&runtime, &game),
            baseline,
            "no lost, duplicated, converted or altered complete Mon payload: {row:?}"
        );
        assert_eq!(game.party, party, "party outside group box route: {row:?}");
        assert_eq!(serde_json::to_value(&game.bag.slots).unwrap(), bag);
        assert_eq!(
            game.pc_boxes
                .iter()
                .map(|b| (b.name.clone(), b.wallpaper))
                .collect::<Vec<_>>(),
            metadata
        );
        assert_eq!(
            game.pc_box_cursor as i64,
            number(&row, "current_box"),
            "box commit gate: {row:?}"
        );
        assert_eq!(
            runtime.cursor.area(),
            Area::Box,
            "group never reaches title/party/buttons"
        );
        assert_eq!(
            runtime.cursor.slot() as i64,
            number(&row, "cursor_pos"),
            "{row:?}"
        );
        assert_eq!(
            runtime.cursor.steps() as i64,
            number(&row, "cursor_steps"),
            "{row:?}"
        );
        assert_eq!(
            runtime.cursor.coords(),
            (number(&row, "hand_x") as i16, number(&row, "hand_y") as i16),
            "{row:?}"
        );
        assert_eq!(runtime.hand_y2 as i64, number(&row, "hand_y2"), "{row:?}");
        assert_eq!(
            runtime.cursor.animation() as i64,
            number(&row, "hand_anim"),
            "{row:?}"
        );
        assert_eq!(
            runtime.cursor.priority() as i64,
            number(&row, "hand_priority"),
            "{row:?}"
        );
        assert_eq!(
            runtime.cursor.shadow_hidden(),
            number(&row, "shadow_hidden") != 0,
            "{row:?}"
        );
        assert_eq!(
            runtime.cursor.shadow_priority() as i64,
            number(&row, "shadow_priority"),
            "{row:?}"
        );
        assert_eq!(
            current_species(&runtime, &game),
            number(&row, "display_species"),
            "{row:?}"
        );
        if let Some(group) = &runtime.group {
            assert_eq!(group.mode() as i64, number(&row, "mode"), "{row:?}");
            assert_eq!(
                group.is_mon_being_moved(),
                number(&row, "is_moved") != 0,
                "{row:?}"
            );
            assert_eq!(
                group.source_box() as i64,
                number(&row, "original_box"),
                "{row:?}"
            );
            assert_eq!(group.function() as i64, number(&row, "func_id"), "{row:?}");
            let debug = group.debug();
            for (actual, column) in [
                ("state", "func_state"),
                ("bg0_x", "bg0_x"),
                ("bg0_y", "bg0_y"),
                ("bg_steps", "bg_steps"),
            ] {
                assert_eq!(
                    debug[actual].as_i64().unwrap(),
                    number(&row, column),
                    "group {actual}: {row:?}"
                );
            }
            for (actual, columns) in [
                ("from", ["from_col", "from_row"]),
                ("to", ["to_col", "to_row"]),
                ("min", ["min_col", "min_row"]),
                ("size", ["cols", "rows"]),
            ] {
                assert_eq!(
                    debug[actual],
                    serde_json::json!(columns.map(|c| number(&row, c))),
                    "group {actual}: {row:?}"
                );
            }
            assert_eq!(
                debug["bg0_visible"].as_bool().unwrap(),
                number(&row, "bg0_visible") != 0,
                "{row:?}"
            );
            assert_eq!(
                debug["bg0_8bpp"].as_bool().unwrap(),
                number(&row, "bg0_8bpp") != 0,
                "{row:?}"
            );
            let window = windows
                .entry(number(&row, "window_snapshot"))
                .or_insert_with(|| {
                    let bytes = std::fs::read(
                        directory()
                            .join(format!("window-{:06}.bin", number(&row, "window_snapshot"))),
                    )
                    .unwrap();
                    assert_eq!(
                        bytes.len(),
                        52224,
                        "source CPU/VRAM window, maps and both palette buffers"
                    );
                    bytes[..23040].to_vec()
                });
            assert_eq!(
                group.window_pixels(),
                window.as_slice(),
                "exact original tiled8bpp overlaps/clears on actual task callbacks: {row:?}"
            );
        } else {
            assert_eq!(number(&row, "mode"), 0);
            assert_eq!(number(&row, "is_moved"), 0);
        }
        if number(&row, "task_boundary") == 0 {
            let state = match runtime.task {
                Task::Main => 0,
                Task::Movement => 1,
                Task::Scroll(..) => 2,
                Task::Group(state) => i64::from(state),
                other => panic!("unexpected group TaskMain owner {other:?}: {row:?}"),
            };
            assert_eq!(state, number(&row, "task_state"), "{row:?}");
        } else {
            assert!(
                matches!(runtime.task, Task::Carry(Action::Move, _)),
                "SINGLE delegates to genuine ordinary Task_MoveMon: {row:?}"
            );
        }
        compared += 1;
    }
    assert_eq!(
        cases, 9,
        "all eight-key source lifecycles; LR declared separately"
    );
    assert_eq!(
        compared, 873,
        "complete callbacks, not only settled endpoints"
    );
}

fn live_frame(
    runtime: &mut StorageRuntime,
    game: &mut FireRedGame,
    input: &mut InputState,
    raw: u8,
    baseline: &[String],
) -> Vec<u16> {
    input.begin_frame();
    input.set_from_bitmask(u16::from(raw));
    crate::game::read_keys(input);
    let repeated = GbButton::ALL
        .into_iter()
        .filter(|b| crate::game::joy_rept(*b))
        .fold(0, |bits, b| bits | b.bit_mask());
    game.sfx.begin_frame();
    let before = game.sfx.total();
    assert!(!runtime.tick(input, repeated, game));
    game.sfx.finish_frame();
    assert_eq!(
        full_owners(runtime, game),
        baseline,
        "{:?}",
        runtime.debug()
    );
    game.sfx
        .recent()
        .iter()
        .rev()
        .take((game.sfx.total() - before) as usize)
        .map(|event| event.id)
        .collect()
}

fn live_settle(
    runtime: &mut StorageRuntime,
    game: &mut FireRedGame,
    input: &mut InputState,
    held: u8,
    baseline: &[String],
) {
    for _ in 0..256 {
        if runtime.task == Task::Main {
            return;
        }
        assert!(
            live_frame(runtime, game, input, held, baseline).is_empty(),
            "busy task does not consume the retained A input"
        );
    }
    panic!(
        "actual continuous-input route did not settle: {:?}",
        runtime.debug()
    );
}

fn live_direction(
    runtime: &mut StorageRuntime,
    game: &mut FireRedGame,
    input: &mut InputState,
    direction: u8,
    selecting: bool,
    baseline: &[String],
) {
    let held = u8::from(selecting);
    assert_eq!(
        live_frame(runtime, game, input, held | direction, baseline),
        [firered_data::sfx::SE_SELECT]
    );
    live_settle(runtime, game, input, held, baseline);
}

#[test]
fn storage_group_actual_readkeys_held_a_empty_endpoint_collision_and_hole_preservation() {
    crate::game::init_keys();
    let mut game = FireRedGame::new("PalletTown").unwrap();
    let mut population = Vec::new();
    for slot in [0, 6, 7, 15, 16] {
        let mut bytes = [0; 80];
        bytes[..4].copy_from_slice(&(slot as u32).to_le_bytes());
        bytes[4..8].copy_from_slice(&(10000 + slot as u32).to_le_bytes());
        bytes[8] = 6;
        let mon = source_mon(&bytes).unwrap();
        game.pc_boxes[0].insert_slot(slot, mon.clone()).unwrap();
        population.push((slot, mon));
    }
    let metadata: Vec<_> = game
        .pc_boxes
        .iter()
        .map(|b| (b.name.clone(), b.wallpaper))
        .collect();
    let party = game.party.clone();
    let bag = serde_json::to_value(&game.bag.slots).unwrap();
    let mut runtime = StorageRuntime::new(2, game.party.len());
    let baseline = full_owners(&runtime, &game);
    let mut input = InputState::new();
    assert!(live_frame(&mut runtime, &mut game, &mut input, 4, &baseline).is_empty());
    assert!(runtime.quick_mode());
    live_frame(&mut runtime, &mut game, &mut input, 0, &baseline);
    assert_eq!(
        live_frame(&mut runtime, &mut game, &mut input, 1, &baseline),
        [firered_data::sfx::SE_SELECT]
    );
    live_settle(&mut runtime, &mut game, &mut input, 1, &baseline);
    assert_eq!(runtime.group.as_ref().unwrap().mode(), 1);
    assert_eq!(
        input.raw_current(),
        1,
        "A held across all startup callbacks"
    );
    // A stays held: B/START/SELECT cannot cancel, reopen a menu or toggle it.
    assert!(live_frame(&mut runtime, &mut game, &mut input, 15, &baseline).is_empty());
    assert_eq!(runtime.task, Task::Main);
    assert_eq!(runtime.cursor.slot(), 0);
    assert!(runtime.quick_mode());
    live_frame(&mut runtime, &mut game, &mut input, 1, &baseline);
    for direction in [16, 16, 128] {
        live_direction(
            &mut runtime,
            &mut game,
            &mut input,
            direction,
            true,
            &baseline,
        );
    }
    assert_eq!(runtime.cursor.slot(), 8);
    assert!(runtime
        .display_mon(&game.party, &game.pc_boxes, 0)
        .is_none());
    assert!(live_frame(&mut runtime, &mut game, &mut input, 0, &baseline).is_empty());
    assert!(
        game.pc_boxes[0].get_slot(0).is_some(),
        "release schedules; it does not remove"
    );
    assert!(
        !runtime.group.as_ref().unwrap().is_mon_being_moved(),
        "empty endpoint's source flag differs from occupied group payload"
    );
    live_frame(&mut runtime, &mut game, &mut input, 0, &baseline);
    assert!(
        game.pc_boxes[0].get_slot(0).is_none(),
        "Grab state0 is the owner gate"
    );
    assert_eq!(
        runtime.group.as_ref().unwrap().payload(),
        [
            Some(population[0].1.clone()),
            None,
            None,
            Some(population[1].1.clone()),
            Some(population[2].1.clone()),
            None,
        ]
    );
    live_settle(&mut runtime, &mut game, &mut input, 0, &baseline);
    assert_eq!(
        live_frame(&mut runtime, &mut game, &mut input, 2, &baseline),
        [firered_data::sfx::SE_FAILURE]
    );
    assert_eq!(runtime.task, Task::Main, "B cannot abandon a group");
    live_frame(&mut runtime, &mut game, &mut input, 0, &baseline);
    for direction in [16, 16, 16, 128, 128] {
        live_direction(
            &mut runtime,
            &mut game,
            &mut input,
            direction,
            false,
            &baseline,
        );
    }
    assert_eq!(runtime.cursor.slot(), 23);
    assert_eq!(
        live_frame(&mut runtime, &mut game, &mut input, 1, &baseline),
        [firered_data::sfx::SE_FAILURE]
    );
    assert!(
        runtime.group.as_ref().unwrap().owns_payload(),
        "occupied destination rejects atomically"
    );
    assert!(game.pc_boxes[0].get_slot(21).is_none());
    live_frame(&mut runtime, &mut game, &mut input, 0, &baseline);
    live_direction(&mut runtime, &mut game, &mut input, 32, false, &baseline);
    assert_eq!(runtime.cursor.slot(), 22);
    assert_eq!(
        live_frame(&mut runtime, &mut game, &mut input, 1, &baseline),
        [firered_data::sfx::SE_SELECT]
    );
    assert!(
        runtime.group.as_ref().unwrap().owns_payload(),
        "A schedules; payload remains owned"
    );
    assert!(game.pc_boxes[0].get_slot(14).is_none());
    live_frame(&mut runtime, &mut game, &mut input, 0, &baseline);
    assert!(
        !runtime.group.as_ref().unwrap().owns_payload(),
        "Place state0 transfers once"
    );
    assert!(runtime
        .group
        .as_ref()
        .unwrap()
        .payload()
        .iter()
        .all(Option::is_none));
    for (from, to) in [(0, 14), (6, 20), (7, 21)] {
        assert_eq!(
            game.pc_boxes[0].get_slot(to),
            Some(&population.iter().find(|(slot, _)| *slot == from).unwrap().1)
        );
    }
    for slot in [15, 16] {
        assert_eq!(
            game.pc_boxes[0].get_slot(slot),
            Some(
                &population
                    .iter()
                    .find(|(position, _)| *position == slot)
                    .unwrap()
                    .1
            ),
            "existing target under an empty carried cell survives"
        );
    }
    live_settle(&mut runtime, &mut game, &mut input, 0, &baseline);
    assert_eq!(runtime.cursor.priority(), 1);
    assert!(
        runtime.cursor.shadow_hidden(),
        "original place does not show the shadow"
    );
    live_direction(&mut runtime, &mut game, &mut input, 16, false, &baseline);
    assert!(
        !runtime.cursor.shadow_hidden(),
        "next normal move restores the box shadow"
    );
    assert_eq!(game.party, party);
    assert_eq!(serde_json::to_value(&game.bag.slots).unwrap(), bag);
    assert_eq!(
        game.pc_boxes
            .iter()
            .map(|b| (b.name.clone(), b.wallpaper))
            .collect::<Vec<_>>(),
        metadata
    );
}
