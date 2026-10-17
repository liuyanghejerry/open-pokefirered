//! Independent original-C component contracts. Main/scroll/display/ReadKeys
//! are explicit caller services here; the separate core tests exercise the
//! real normal owner. All ten raw GBA keys and DMA3 waits remain covered.
use super::*;
use crate::storage_cursor::{Area, Context, Intent};
use dotzuki_engine::render_config::RenderConfig;
use firered_data::Pokedex;
use std::collections::{BTreeMap, HashMap};
use std::io::{BufRead, BufReader};
use std::path::PathBuf;

type Row = HashMap<String, String>;
fn stage() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../assets/recreation-storage-group-move")
}
fn rows(name: &str) -> Vec<Row> {
    stream_rows(name).collect()
}
fn stream_rows(name: &str) -> impl Iterator<Item = Row> {
    let mut lines = BufReader::new(std::fs::File::open(stage().join(name)).unwrap()).lines();
    let keys: Vec<_> = lines
        .next()
        .unwrap()
        .unwrap()
        .split(',')
        .map(str::to_owned)
        .collect();
    lines.map(move |line| {
        let line = line.unwrap();
        let values: Vec<_> = line.split(',').collect();
        assert_eq!(values.len(), keys.len());
        keys.iter()
            .cloned()
            .zip(values.into_iter().map(str::to_owned))
            .collect()
    })
}
fn n(row: &Row, key: &str) -> i64 {
    row[key].parse().unwrap()
}
fn source_id(input: GroupInput) -> i64 {
    match input {
        GroupInput::None => 0,
        GroupInput::ChangeSelection => 21,
        GroupInput::Single => 22,
        GroupInput::Grab => 23,
        GroupInput::Unable => 24,
        GroupInput::Move => 25,
        GroupInput::Place => 26,
        GroupInput::Scroll(-1) => 10,
        GroupInput::Scroll(1) => 9,
        other => panic!("unexpected source intent {other:?}"),
    }
}
fn mon(raw: &[u8]) -> Option<Mon> {
    let species = match raw[8] {
        0 => return None,
        6 => "CHARIZARD",
        20 => "RATICATE",
        43 => "ODDISH",
        x => panic!("undeclared source species{x}"),
    };
    let mut m = Mon::new(Pokedex::shared(), species, 20, &["TACKLE", "GROWL"]);
    m.personality = u32::from_le_bytes(raw[..4].try_into().unwrap());
    m.ot_id = u32::from_le_bytes(raw[4..8].try_into().unwrap());
    m.nickname = format!("SOURCE{}", m.ot_id);
    m.ot_name = "OPAQUE80".into();
    m.hp = 3;
    m.markings = 0xe0 | (m.personality as u8 & 15);
    m.moves[0].1 = 1;
    m.pp_ups = [3, 2, 1, 0];
    m.ivs = [31, 1, 29, 3, 27, 5];
    m.evs = [64, 63, 62, 61, 60, 59];
    m.pokerus = 0x79;
    m.friendship = 231;
    m.beauty = 170;
    m.champion_ribbon = true;
    m.modern_fateful_encounter = true;
    m.held_item = Some("ORAN_BERRY".into());
    Some(m)
}
fn raw_id(raw: &[u8]) -> Option<u32> {
    (raw[8] != 0).then(|| u32::from_le_bytes(raw[4..8].try_into().unwrap()))
}
fn bytes<'a>(name: &str, id: i64, cache: &'a mut HashMap<(String, i64), Vec<u8>>) -> &'a [u8] {
    cache.entry((name.into(), id)).or_insert_with(|| {
        std::fs::read(stage().join(format!("oracle/control/{name}-{id:06}.bin"))).unwrap()
    })
}
fn boxes_from(raw: &[u8]) -> (Vec<PcBox>, BTreeMap<u32, Mon>) {
    assert_eq!(raw.len(), 450 * 80);
    let mut source = BTreeMap::new();
    let mut boxes: Vec<_> = (0..14).map(PcBox::new_default).collect();
    for b in 0..14 {
        boxes[b].wallpaper = b as u8 % 16;
        for slot in 0..30 {
            if let Some(m) = mon(&raw[(b * 30 + slot) * 80..(b * 30 + slot + 1) * 80]) {
                assert!(source.insert(m.ot_id, m.clone()).is_none());
                assert!(boxes[b].insert_slot(slot, m).unwrap().is_none());
            }
        }
    }
    (boxes, source)
}
fn complete_owners(group: &GroupMove, boxes: &[PcBox]) -> Vec<String> {
    let mut result: Vec<_> = boxes
        .iter()
        .flat_map(|b| b.occupied_slots().map(|(_, m)| m))
        .chain(
            group
                .payload
                .iter()
                .flatten()
                .filter(|_| group.owns_payload),
        )
        .map(|m| serde_json::to_string(m).unwrap())
        .collect();
    result.sort_unstable();
    result
}

#[test]
fn storage_group_original_c_all_selecting_moving_input_channels_including_lr() {
    let mut template = Mon::new(Pokedex::shared(), "CHARIZARD", 20, &["TACKLE"]);
    template.ot_id = 10007;
    let mut count = 0;
    let mut source_count = 0;
    let mut shoulder_rows = 0;
    for row in stream_rows("oracle/control/inputs.csv") {
        source_count += 1;
        if n(&row, "mode") == 0 {
            continue; // Mode0 belongs to normal Cursor/core tests.
        }
        let row = &row;
        let position = n(row, "position") as u8;
        let mut group = GroupMove::new();
        group.mode = n(row, "mode") as u8;
        group.from_column = 1;
        group.from_row = 1;
        group.to_column = position % 6;
        group.to_row = position / 6;
        let mut boxes: Vec<_> = (0..14).map(PcBox::new_default).collect();
        boxes[0].insert_slot(7, template.clone()).unwrap();
        if position % 2 != 0 {
            boxes[0]
                .insert_slot(position as usize, template.clone())
                .unwrap();
        }
        if group.mode == 2 {
            group.min_column = position % 6;
            group.min_row = position / 6;
            group.columns = if position % 6 == 5 { 1 } else { 2 };
            group.rows = if position / 6 == 4 { 1 } else { 2 };
            group.payload = vec![None; usize::from(group.columns * group.rows)];
            group.payload[0] = Some(template.clone());
            group.occupied_payload = vec![false; group.payload.len()];
            group.occupied_payload[0] = true;
        }
        let mut cursor = Cursor::new(2);
        cursor.restore_position(Area::Box, position, false);
        cursor.set_group_mode(group.mode);
        let input = group.input_raw(
            n(row, "joy_new") as u16,
            n(row, "joy_rept") as u16,
            n(row, "joy_held") as u16,
            n(row, "button_LR") != 0,
            &mut cursor,
            0,
            n(row, "display_species") != 0,
            &boxes,
        );
        assert_eq!(source_id(input), n(row, "input"), "{row:?}");
        for (key, value) in [
            ("mode_after", i64::from(group.mode)),
            ("is_moved", i64::from(group.is_moved)),
            ("orig_box", i64::from(group.source_box)),
            ("min_col", i64::from(group.min_column)),
            ("min_row", i64::from(group.min_row)),
            ("cols", i64::from(group.columns)),
            ("rows", i64::from(group.rows)),
            ("new_pos", i64::from(cursor.target().1)),
            ("cursor_steps", i64::from(cursor.steps())),
            ("hand_priority", i64::from(cursor.priority())),
            ("shadow_hidden", i64::from(cursor.shadow_hidden())),
            ("bg_steps", i64::from(group.bg_steps)),
            ("bg_dx", i64::from(group.bg_x)),
            ("bg_dy", i64::from(group.bg_y)),
        ] {
            assert_eq!(value, n(row, key), "{key}: {row:?}");
        }
        count += 1;
        shoulder_rows += usize::from(n(row, "joy_held") & 0x300 != 0);
    }
    assert_eq!(source_count, 138240);
    assert_eq!(count, 92160);
    assert_eq!(shoulder_rows, 69120);
}

fn fnv(bytes: &[u8]) -> u32 {
    bytes.iter().fold(2166136261u32, |h, byte| {
        (h ^ u32::from(*byte)).wrapping_mul(16777619)
    })
}
#[test]
fn storage_group_original_c_all_900_rectangle_orders_copy_full_payload_and_return_owners() {
    let lifecycle = rows("oracle/control/states.csv");
    let first = lifecycle.iter().find(|r| n(r, "case") == 6).unwrap();
    let mut cache = HashMap::new();
    let raw = bytes("owners", n(first, "owner_snapshot"), &mut cache).to_vec();
    let (baseline, source) = boxes_from(&raw);
    let raw_by_id: BTreeMap<_, _> = raw[..420 * 80]
        .chunks_exact(80)
        .filter_map(|r| raw_id(r).map(|id| (id, r.to_vec())))
        .collect();
    let references = rows("oracle/control/rectangles.csv");
    assert_eq!(references.len(), 900);
    for row in references {
        let mut group = GroupMove::new();
        let mut boxes = baseline.clone();
        let origin = n(&row, "origin") as u8;
        let end = n(&row, "end") as u8;
        group.from_column = origin % 6;
        group.from_row = origin / 6;
        group.to_column = end % 6;
        group.to_row = end / 6;
        let owners = complete_owners(&group, &boxes);
        group.grab(0, &mut boxes);
        for (key, value) in [
            ("min_col", group.min_column),
            ("min_row", group.min_row),
            ("cols", group.columns),
            ("rows", group.rows),
        ] {
            assert_eq!(i64::from(value), n(&row, key), "{row:?}");
        }
        assert!(group.owns_payload);
        assert_eq!(complete_owners(&group, &boxes), owners, "{row:?}");
        let mut carried = vec![0u8; 30 * 80];
        let mut mask = 0u32;
        for (i, m) in group.payload.iter().enumerate() {
            if let Some(m) = m {
                assert_eq!(m, &source[&m.ot_id]);
                carried[i * 80..(i + 1) * 80].copy_from_slice(&raw_by_id[&m.ot_id]);
                mask |= 1 << i;
            }
        }
        assert_eq!(mask, n(&row, "carried_mask") as u32, "{row:?}");
        assert_eq!(fnv(&carried), n(&row, "raw_carried_hash") as u32, "{row:?}");
        let zero_mask = (0..30).fold(0u32, |mask, i| {
            if boxes[0].get_slot(i).is_none() {
                mask | (1 << i)
            } else {
                mask
            }
        });
        assert_eq!(zero_mask, n(&row, "source_zero_mask") as u32, "{row:?}");
        // The original predicate before Remove sees occupied source cells.
        // Baseline here is read-only expected data, not another action owner.
        assert_eq!(
            group.can_place(0, &baseline),
            n(&row, "can_place_before") != 0
        );
        assert_eq!(
            group.can_place(0, &boxes),
            n(&row, "can_place_hole_occupied") != 0
        );
        group.place(0, &mut boxes);
        assert!(!group.owns_payload);
        assert!(group.payload.iter().all(Option::is_none));
        assert_eq!(
            boxes, baseline,
            "all420 physical cells/fullMon/metadata: {row:?}"
        );
        assert_eq!(
            complete_owners(&group, &boxes),
            owners,
            "stale C buffer is not a second owner"
        );
        let mut owner_bytes = vec![0u8; 420 * 80];
        for (b, box_) in boxes.iter().enumerate() {
            for (slot, m) in box_.occupied_slots() {
                owner_bytes[(b * 30 + slot) * 80..(b * 30 + slot + 1) * 80]
                    .copy_from_slice(&raw_by_id[&m.ot_id]);
            }
        }
        assert_eq!(
            fnv(&owner_bytes),
            n(&row, "raw_owner_hash") as u32,
            "{row:?}"
        );
    }
}

fn unpack(data: &[u8]) -> Vec<u8> {
    let mut result = Vec::with_capacity(240 * 160 * 4);
    assert_eq!(data.len() % 8, 0);
    for run in data.chunks_exact(8) {
        for _ in 0..u32::from_le_bytes(run[..4].try_into().unwrap()) {
            result.extend_from_slice(&run[4..]);
        }
    }
    assert_eq!(result.len(), 240 * 160 * 4);
    result
}
#[test]
fn storage_group_original_c_all_11_lifecycles_lr_dma3_owners_and_copied_planes() {
    let source = rows("oracle/control/states.csv");
    let refs: HashMap<_, _> = rows("render-oracle/bg0-frames.csv")
        .into_iter()
        .map(|r| ((n(&r, "case"), n(&r, "frame")), r))
        .collect();
    let rle = std::fs::read(stage().join("render-oracle/bg0-frames.rgba-rle")).unwrap();
    let mut cache = HashMap::new();
    let mut active = None;
    let mut previous: Option<Row> = None;
    let mut group = GroupMove::new();
    let mut cursor = Cursor::new(2);
    let mut hand = 0i16;
    let mut boxes = Vec::new();
    let mut expected_mons = BTreeMap::new();
    let mut baseline = Vec::new();
    let mut metadata = Vec::new();
    let mut quick = false;
    let mut current_box = 0usize;
    let mut count = 0;
    let mut cases = 0;
    let mut lr_actions = 0;
    let mut dma_busy_checks = 0;
    for row in source.into_iter().filter(|r| r["phase"] == "vblank_after") {
        let case = n(&row, "case");
        if active != Some(case) {
            let raw = bytes("owners", n(&row, "owner_snapshot"), &mut cache);
            (boxes, expected_mons) = boxes_from(raw);
            group = GroupMove::new();
            cursor = Cursor::new(2);
            hand = 0;
            quick = false;
            current_box = n(&row, "current_box") as usize;
            previous = None;
            baseline = complete_owners(&group, &boxes);
            metadata = boxes
                .iter()
                .map(|b| (b.name.clone(), b.wallpaper))
                .collect::<Vec<_>>();
            active = Some(case);
            cases += 1;
        }
        let before_state = previous.as_ref().map_or(0, |r| n(r, "task_state"));
        let before_boundary = previous
            .as_ref()
            .is_some_and(|r| n(r, "task_boundary") != 0);
        if !before_boundary {
            if before_state == 0 {
                let new = n(&row, "joy_new") as u16;
                let repeated = n(&row, "joy_rept") as u16;
                let held = n(&row, "joy_held") as u16;
                let input = if group.mode == 0 {
                    let menu = boxes[current_box]
                        .get_slot(cursor.slot() as usize)
                        .map(|_| 3);
                    match cursor.input_raw(
                        new,
                        repeated,
                        held,
                        Context {
                            quick,
                            first_menu_text: menu,
                            ..Context::default()
                        },
                    ) {
                        Intent::ToggleQuick => {
                            quick = !quick;
                            0
                        }
                        Intent::MultiMoveStart => {
                            group.begin_selection();
                            cursor.set_group_mode(1);
                            20
                        }
                        other => i64::from(other.source_id()),
                    }
                } else {
                    let display = previous
                        .as_ref()
                        .is_some_and(|r| n(r, "display_species") != 0);
                    source_id(group.input_raw(
                        new,
                        repeated,
                        held,
                        case == 7,
                        &mut cursor,
                        current_box,
                        display,
                        &boxes,
                    ))
                };
                assert_eq!(input, n(&row, "input"), "component caller/input {row:?}");
                match input {
                    21 => group.set_function(2),
                    22 => group.set_function(1),
                    23 => group.set_function(3),
                    25 => group.set_function(4),
                    26 => group.set_function(5),
                    _ => {}
                }
                if case == 7 && held & 0x300 != 0 {
                    lr_actions += 1;
                    assert_eq!(input, 10);
                }
            } else if before_state == 1 {
                cursor.tick_movement();
            } else if matches!(before_state, 7 | 8 | 9) {
                // Readiness is an independent device input from the original
                // caller's observed return gate, not an invented Rust timer.
                let waiting =
                    matches!((group.func, group.state), (0, 2) | (1, 2) | (2, 1) | (5, 3));
                let dma = waiting
                    && n(&row, "dma_profile") != 0
                    && n(&row, "task_state") != 0
                    && n(&row, "task_boundary") == 0;
                dma_busy_checks += usize::from(dma);
                let busy = group.run_function(&mut cursor, &mut hand, current_box, &mut boxes, dma);
                assert_eq!(
                    busy,
                    n(&row, "task_state") != 0 && n(&row, "task_boundary") == 0,
                    "source task return {row:?}"
                );
            }
            // Source Main's box-scroll owner is external to this component.
            current_box = n(&row, "current_box") as usize;
        }
        group.end_callback(true); // Frozen C copies immediately even DMA3 waits.
        for (key, value) in [
            ("mode", i64::from(group.mode)),
            ("is_moved", i64::from(group.is_moved)),
            ("original_box", i64::from(group.source_box)),
            ("func_id", i64::from(group.func)),
            ("func_state", i64::from(group.state)),
            ("from_col", i64::from(group.from_column)),
            ("from_row", i64::from(group.from_row)),
            ("to_col", i64::from(group.to_column)),
            ("to_row", i64::from(group.to_row)),
            ("min_col", i64::from(group.min_column)),
            ("min_row", i64::from(group.min_row)),
            ("cols", i64::from(group.columns)),
            ("rows", i64::from(group.rows)),
            ("bg0_x", i64::from(group.bg0_x)),
            ("bg0_y", i64::from(group.bg0_y)),
            ("bg_steps", i64::from(group.bg_steps)),
            ("bg0_visible", i64::from(group.bg0_visible)),
            ("bg0_8bpp", i64::from(group.bg0_8bpp)),
            ("cursor_pos", i64::from(cursor.slot())),
            ("cursor_steps", i64::from(cursor.steps())),
            ("hand_x", i64::from(cursor.coords().0)),
            ("hand_y", i64::from(cursor.coords().1)),
            ("hand_y2", i64::from(hand)),
            ("hand_anim", i64::from(cursor.animation())),
            ("hand_priority", i64::from(cursor.priority())),
            ("shadow_hidden", i64::from(cursor.shadow_hidden())),
        ] {
            assert_eq!(value, n(&row, key), "{key}: {row:?}");
        }
        let raw = bytes("owners", n(&row, "owner_snapshot"), &mut cache);
        for b in 0..14 {
            for slot in 0..30 {
                let at = (b * 30 + slot) * 80;
                let expected = raw_id(&raw[at..at + 80]).map(|id| &expected_mons[&id]);
                assert_eq!(boxes[b].get_slot(slot), expected, "box{b}:{slot} {row:?}");
            }
        }
        if group.owns_payload {
            for (i, actual) in group.payload.iter().enumerate() {
                let at = (420 + i) * 80;
                let expected = raw_id(&raw[at..at + 80]).map(|id| &expected_mons[&id]);
                assert_eq!(actual.as_ref(), expected, "row-major carried{i} {row:?}");
            }
        }
        assert_eq!(
            complete_owners(&group, &boxes),
            baseline,
            "full unique operational owners {row:?}"
        );
        assert_eq!(
            boxes
                .iter()
                .map(|b| (b.name.clone(), b.wallpaper))
                .collect::<Vec<_>>(),
            metadata
        );
        let window = bytes("window", n(&row, "window_snapshot"), &mut cache);
        assert_eq!(window.len(), 52224);
        assert_eq!(group.window_pixels(), &window[..23040], "CPU {row:?}");
        assert_eq!(
            group.copied_window_pixels(),
            &window[23040..46080],
            "copied {row:?}"
        );
        for (actual, at) in [
            (group.window_tilemap(), 46080),
            (group.copied_window_tilemap(), 48128),
        ] {
            let expected: Vec<_> = window[at..at + 2048]
                .chunks_exact(2)
                .map(|b| u16::from_le_bytes(b.try_into().unwrap()))
                .collect();
            assert_eq!(actual, expected, "map{at} {row:?}");
        }
        let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::TRANSPARENT);
        group.draw_bg0(&mut fb);
        let reference = &refs[&(case, n(&row, "frame"))];
        let offset = n(reference, "rle_offset") as usize;
        let length = n(reference, "rle_length") as usize;
        let expected = unpack(&rle[offset..offset + length]);
        if let Some(at) = fb
            .data
            .chunks_exact(4)
            .zip(expected.chunks_exact(4))
            .position(|(a, b)| a != b)
        {
            panic!(
                "entire originalBG0 case{case}/frame{} x{} y{} actual{:?} expected{:?} {row:?}",
                n(&row, "frame"),
                at % 240,
                at / 240,
                &fb.data[at * 4..at * 4 + 4],
                &expected[at * 4..at * 4 + 4]
            );
        }
        previous = Some(row);
        count += 1;
    }
    assert_eq!(cases, 11);
    assert_eq!(count, 1206);
    assert_eq!(lr_actions, 1);
    assert_eq!(dma_busy_checks, 12);
}
