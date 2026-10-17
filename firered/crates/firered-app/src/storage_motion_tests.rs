//! Compare the actual storage task owner with the frozen original C host.
//! The reference executes complete Task_ShiftMon/ShiftMons/CB2/sprite functions;
//! positions, identities and callback boundaries are read from its CSV.
use super::*;
use std::collections::BTreeMap;

const ORIGINAL_SHIFT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../assets/recreation-storage-motion/oracle/shift/shift-trace.csv"
));

struct SourceRow(Vec<&'static str>);

fn value<'a>(columns: &BTreeMap<&str, usize>, row: &'a SourceRow, key: &str) -> &'a str {
    row.0[*columns.get(key).unwrap()]
}

fn number(columns: &BTreeMap<&str, usize>, row: &SourceRow, key: &str) -> i32 {
    value(columns, row, key).parse().unwrap()
}

fn identity(mon: &Mon) -> i32 {
    mon.nickname
        .strip_prefix("SOURCE")
        .unwrap()
        .parse()
        .unwrap()
}

fn payload(id: i32, markings: u8) -> Mon {
    // Natural EXP/stats, full HP/PP and no mail keep BoxMonAtToMon's derived
    // fields equal. Every other Mon field still participates in PartialEq.
    let mut mon = Mon::new(Pokedex::shared(), "HORSEA", 20, &["BUBBLE", "SMOKESCREEN"]);
    mon.nickname = format!("SOURCE{id}");
    mon.markings = markings;
    mon.pokerus = (id % 256) as u8;
    mon.ot_id = 0x1234_0000 + id as u32;
    mon.ot_name = format!("OWNER{id}");
    mon.met_level = 17;
    mon.met_location = Some(88);
    mon.met_place = "MOTION FIXTURE".into();
    mon.champion_ribbon = true;
    mon.held_item = Some("ORAN_BERRY".into());
    mon.friendship = 91;
    mon.traded = true;
    mon.beauty = 7;
    mon
}

fn assert_icon(
    columns: &BTreeMap<&str, usize>,
    row: &SourceRow,
    actual: &IconView<'_>,
    context: &str,
) {
    assert_eq!(
        actual.center,
        (
            number(columns, row, "center_x"),
            number(columns, row, "center_y")
        ),
        "{context}: original post-AnimateSprites center"
    );
    assert_eq!(
        i32::from(actual.priority),
        number(columns, row, "priority"),
        "{context}"
    );
    assert_eq!(
        i32::from(actual.subpriority),
        number(columns, row, "subpriority"),
        "{context}"
    );
    assert_eq!(
        identity(actual.mon),
        number(columns, row, "sprite_species"),
        "{context}: sprite tile identity"
    );
}

#[test]
fn storage_shift_complete_original_cb2_orbit_and_owner_timeline_all_cells() {
    let mut lines = ORIGINAL_SHIFT.lines();
    let columns: BTreeMap<_, _> = lines
        .next()
        .unwrap()
        .split(',')
        .enumerate()
        .map(|(i, name)| (name, i))
        .collect();
    let mut cases: BTreeMap<i32, BTreeMap<i32, Vec<SourceRow>>> = BTreeMap::new();
    for line in lines {
        let row = SourceRow(line.split(',').collect());
        if number(&columns, &row, "seed_kind") != 3
            || value(&columns, &row, "phase") != "animate_after"
            || !matches!(value(&columns, &row, "role"), "held" | "selected")
        {
            continue;
        }
        cases
            .entry(number(&columns, &row, "case"))
            .or_default()
            .entry(number(&columns, &row, "frame"))
            .or_default()
            .push(row);
    }
    assert_eq!(
        cases.len(),
        288,
        "36 cells x old held priority 1/2 x two Sprite ID orders x input 0/255"
    );

    let mut game = FireRedGame::new("PalletTown").unwrap();
    let original_party: Vec<_> = (0..6).map(|i| payload(200 + i, 0xb0 + i as u8)).collect();
    for box_index in 0..14 {
        let mon = payload(5000 + box_index as i32, 0x81);
        game.pc_boxes[box_index].insert_slot(17, mon).unwrap();
    }
    for slot in 0..30 {
        game.pc_boxes[3]
            .insert_slot(slot, payload(300 + slot as i32, 0xc0 + slot as u8))
            .unwrap();
    }
    let original_boxes = game.pc_boxes.clone();
    let original_held = payload(100, 0xe5);
    let mut callbacks = 0;
    let mut icon_comparisons = 0;

    for (case_id, frames) in cases {
        assert_eq!(frames.len(), 23);
        game.party = original_party.clone();
        game.pc_boxes = original_boxes.clone();
        game.pc_box_cursor = 3;
        let first = &frames[&0][0];
        let area = if number(&columns, first, "area") == 0 {
            Area::Box
        } else {
            Area::Party
        };
        let slot = number(&columns, first, "slot") as u8;
        let mut runtime = StorageRuntime::new(2, 6);
        runtime.held = Some(original_held.clone());
        runtime.cursor.restore_position(area, slot, true);
        runtime.cursor.set_animation(3);
        runtime.party_steps = if area == Area::Party { 20 } else { 0 };
        runtime.task = Task::Carry(Action::Shift, 0);
        let initial_held_row = frames[&0]
            .iter()
            .find(|r| value(&columns, r, "role") == "held")
            .unwrap();
        runtime.held_priority = number(&columns, initial_held_row, "priority") as u8;
        let original_target = runtime
            .selected(&game.party, &game.pc_boxes, 3)
            .unwrap()
            .clone();
        let mut expected_party = original_party.clone();
        let mut expected_boxes = original_boxes.clone();

        for (frame, rows) in frames {
            assert_eq!(rows.len(), 2);
            let held_row = rows
                .iter()
                .find(|r| value(&columns, r, "role") == "held")
                .unwrap();
            let placed_row = rows
                .iter()
                .find(|r| value(&columns, r, "role") == "selected")
                .unwrap();
            let raw = number(&columns, held_row, "joy_new") as u8;
            let input = crate::mon_markings::test_support::input(u16::from(raw));
            let context = format!(
                "source case {case_id} area {area:?} cell {slot} callback {frame} input {raw}"
            );
            assert!(
                !runtime.tick(&input, u16::from(raw), &mut game),
                "{context}: busy input must not exit"
            );
            assert_eq!(
                runtime.cursor.area(),
                area,
                "{context}: busy input must not move cursor"
            );
            assert_eq!(
                runtime.cursor.slot(),
                slot,
                "{context}: busy input must not move cursor"
            );
            assert!(
                runtime.popup.is_none() && runtime.marks.is_none(),
                "{context}: busy input must not open another owner"
            );
            assert_eq!(
                i32::from(runtime.cursor.animation()),
                number(&columns, held_row, "hand_pose"),
                "{context}"
            );

            if let Some(icons) = runtime.shift_icons(&game.party, &game.pc_boxes, 3) {
                assert_eq!(icons.area, area);
                assert_eq!(icons.slot, slot);
                assert_icon(&columns, held_row, &icons.held, &context);
                assert_icon(&columns, placed_row, &icons.placed, &context);
                assert_eq!(
                    i32::from(runtime.shift_motion.unwrap().timer),
                    number(&columns, held_row, "timer"),
                    "{context}"
                );
                icon_comparisons += 2;
            } else {
                assert!(
                    frame == 0 || frame >= 18,
                    "{context}: missing in-flight source sprites"
                );
                let held = IconView {
                    mon: runtime.held().unwrap(),
                    center: runtime.held_icon_center(),
                    priority: runtime.held_priority(),
                    subpriority: runtime.held_subpriority(),
                };
                assert_icon(&columns, held_row, &held, &context);
            }

            let target_now = runtime.selected(&game.party, &game.pc_boxes, 3).unwrap();
            assert_eq!(
                identity(runtime.held().unwrap()),
                number(&columns, held_row, "moving_species"),
                "{context}: data held owner"
            );
            assert_eq!(
                identity(target_now),
                number(&columns, held_row, "selected_species"),
                "{context}: data physical owner"
            );
            assert_eq!(
                i32::from(runtime.held().unwrap().markings),
                number(&columns, held_row, "moving_marks"),
                "{context}"
            );
            assert_eq!(
                i32::from(target_now.markings),
                number(&columns, held_row, "selected_marks"),
                "{context}"
            );
            // The source data-owner columns decide when the entire payload must
            // transfer; the sprite identity columns deliberately switch earlier.
            let committed =
                number(&columns, held_row, "moving_species") == identity(&original_target);
            if committed {
                if area == Area::Party {
                    expected_party[usize::from(slot)] = original_held.clone();
                } else {
                    expected_boxes[3]
                        .insert_slot(usize::from(slot), original_held.clone())
                        .unwrap();
                }
            }
            assert_eq!(
                runtime.held().unwrap(),
                if committed {
                    &original_target
                } else {
                    &original_held
                },
                "{context}: full held Mon"
            );
            assert_eq!(
                game.party, expected_party,
                "{context}: full party and unrelated owners"
            );
            assert_eq!(
                serde_json::to_value(&game.pc_boxes).unwrap(),
                serde_json::to_value(&expected_boxes).unwrap(),
                "{context}: all 14 boxes and physical cells"
            );
            assert_eq!(
                runtime.party_positions,
                vec![0, 1, 2, 3, 4, 5],
                "{context}: SHIFT does not compact party"
            );
            let unique_held = game
                .party
                .iter()
                .chain(game.pc_boxes.iter().flat_map(|b| b.mons.iter()))
                .chain(runtime.held.iter())
                .filter(|m| identity(m) == 100)
                .count();
            let unique_target = game
                .party
                .iter()
                .chain(game.pc_boxes.iter().flat_map(|b| b.mons.iter()))
                .chain(runtime.held.iter())
                .filter(|m| identity(m) == identity(&original_target))
                .count();
            assert_eq!(
                (unique_held, unique_target),
                (1, 1),
                "{context}: no duplication or loss"
            );
            assert_eq!(
                runtime.task == Task::Main,
                value(&columns, held_row, "task") == "main",
                "{context}: original completion callback"
            );
            callbacks += 1;
        }
    }
    assert_eq!(callbacks, 288 * 23);
    assert_eq!(icon_comparisons, 288 * 17 * 2);
}
