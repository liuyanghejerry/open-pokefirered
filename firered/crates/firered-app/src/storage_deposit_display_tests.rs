//! Deposit's operational data commit and display-cache refresh are separate.
//! The reference executes the complete original Task_DepositMenu, display-data
//! functions and party-icon compaction callbacks; its CSV supplies both gates.
use super::*;
use std::collections::BTreeMap;

const ORIGINAL: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../assets/recreation-storage-motion/oracle/deposit-display/display.csv"
));

struct Row(Vec<&'static str>);
fn text<'a>(columns: &BTreeMap<&str, usize>, row: &'a Row, key: &str) -> &'a str {
    row.0[columns[key]]
}
fn number(columns: &BTreeMap<&str, usize>, row: &Row, key: &str) -> i32 {
    text(columns, row, key).parse().unwrap()
}
fn identity(mon: &Mon) -> i32 {
    mon.nickname
        .strip_prefix("SOURCE")
        .unwrap()
        .parse()
        .unwrap()
}
fn payload(id: i32) -> Mon {
    let level = if id == 100 { 45 } else { (20 + id - 10) as u8 };
    let mut mon = Mon::new(
        Pokedex::shared(),
        "HORSEA",
        level,
        &["BUBBLE", "SMOKESCREEN"],
    );
    mon.nickname = format!("SOURCE{id}");
    mon.markings = if id == 100 {
        0xe5
    } else {
        (0xa5 + id - 10) as u8
    };
    mon.personality = 0x334400 + id as u32;
    mon.held_item = Some("ORAN_BERRY".into());
    mon.ot_id = 0x45670000 + id as u32;
    mon.ot_name = format!("OWNER{id}");
    mon.pokerus = id as u8;
    mon.champion_ribbon = true;
    mon.met_level = 17;
    mon.met_location = Some(88);
    mon.met_place = "DISPLAY FIXTURE".into();
    mon.beauty = 7;
    mon
}

#[test]
fn storage_deposit_original_cache_refresh_after_owner_commit_and_compaction() {
    let mut lines = ORIGINAL.lines();
    let columns: BTreeMap<_, _> = lines
        .next()
        .unwrap()
        .split(',')
        .enumerate()
        .map(|(i, name)| (name, i))
        .collect();
    let mut cases: BTreeMap<i32, Vec<Row>> = BTreeMap::new();
    for line in lines {
        let row = Row(line.split(',').collect());
        cases
            .entry(number(&columns, &row, "case"))
            .or_default()
            .push(row);
    }
    assert_eq!(
        cases.len(),
        36,
        "six physical slots x party/held x success/retry/cancel"
    );
    let mut game = FireRedGame::new("PalletTown").unwrap();
    let party: Vec<_> = (10..16).map(payload).collect();
    let held = payload(100);
    for b in &mut game.pc_boxes {
        b.mons.clear();
        b.slot_positions.clear();
    }
    let empty_boxes = game.pc_boxes.clone();
    let mut callbacks = 0;
    let mut reset_callbacks = 0;
    let mut committed_cache_callbacks = 0;

    for (case, rows) in cases {
        assert_eq!(rows.len(), 25);
        let first = &rows[0];
        let slot = number(&columns, first, "slot") as usize;
        let initially_held = number(&columns, first, "initial_held") != 0;
        let outcome = number(&columns, first, "outcome");
        game.party = party.clone();
        game.pc_boxes = empty_boxes.clone();
        game.pc_box_cursor = 0;
        game.pc_deposit_box = 0;
        if outcome == 1 {
            for cell in 0..30 {
                game.pc_boxes[0].insert_slot(cell, payload(33)).unwrap();
            }
        }
        let original_boxes = game.pc_boxes.clone();
        let original_display = if initially_held {
            held.clone()
        } else {
            party[slot].clone()
        };
        let deposited_id = identity(&original_display);
        let mut runtime = StorageRuntime::new(if initially_held { 2 } else { 1 }, 6);
        runtime.held = initially_held.then(|| held.clone());
        runtime.fixture_cursor(Area::Party, slot as u8);
        runtime.party_steps = 20;
        runtime
            .cursor
            .set_animation(if initially_held { 3 } else { 0 });
        runtime.task = Task::Deposit(0);
        let mut refreshed = false;

        for row in rows {
            let frame = number(&columns, &row, "frame");
            let context = format!("source deposit case {case} slot {slot} held {initially_held} outcome {outcome} callback {frame}");
            let raw = number(&columns, &row, "new") as u8;
            let input = crate::mon_markings::test_support::input(u16::from(raw));
            assert!(!runtime.tick(&input, u16::from(raw), &mut game), "{context}");
            let expected_task = match text(&columns, &row, "after_task") {
                "Deposit" => Task::Deposit(number(&columns, &row, "after_state") as u8),
                "Main" => Task::Main,
                other => panic!("unexpected source task {other}"),
            };
            assert_eq!(runtime.task, expected_task, "{context}: task gate");
            assert_eq!(
                runtime.chooser.is_some(),
                number(&columns, &row, "chooser_open") != 0,
                "{context}: chooser lifetime"
            );
            assert_eq!(
                runtime.held.is_some(),
                number(&columns, &row, "held_flag") != 0,
                "{context}: operational held owner"
            );
            assert_eq!(
                i32::from(runtime.cursor.animation()),
                number(&columns, &row, "pose"),
                "{context}: hand pose"
            );
            assert_eq!(
                i32::from(game.pc_deposit_box),
                number(&columns, &row, "last_deposit"),
                "{context}"
            );

            let committed_box = if number(&columns, &row, "box0slot0") == deposited_id {
                Some(0)
            } else if number(&columns, &row, "box1slot0") == deposited_id {
                Some(1)
            } else {
                None
            };
            let mut expected_party = party.clone();
            let mut expected_boxes = original_boxes.clone();
            if let Some(box_id) = committed_box {
                expected_boxes[box_id]
                    .insert_slot(0, original_display.clone())
                    .unwrap();
                if !initially_held {
                    expected_party.remove(slot);
                }
            }
            assert_eq!(game.party, expected_party, "{context}: complete party data");
            assert_eq!(
                game.pc_boxes, expected_boxes,
                "{context}: all fourteen boxes, names, wallpapers and physical cells"
            );
            assert_eq!(
                runtime.held.as_ref(),
                if initially_held && committed_box.is_none() {
                    Some(&held)
                } else {
                    None
                },
                "{context}: complete held data"
            );
            for physical in 0..6 {
                let expected_id = number(&columns, &row, &format!("party{physical}"));
                let actual = runtime.party_mon(&game.party, physical);
                assert_eq!(
                    actual.map(identity).unwrap_or(0),
                    expected_id,
                    "{context}: physical party slot {physical}"
                );
                if let Some(mon) = actual {
                    assert_eq!(
                        mon,
                        &party[(expected_id - 10) as usize],
                        "{context}: full physical payload"
                    );
                }
            }

            let display_id = number(&columns, &row, "display_species");
            let display = runtime.display_mon(&game.party, &game.pc_boxes, 0);
            assert_eq!(
                display.map(identity).unwrap_or(0),
                display_id,
                "{context}: original cached display identity"
            );
            if let Some(display) = display {
                let expected = if display_id == 100 {
                    &held
                } else {
                    &party[(display_id - 10) as usize]
                };
                assert_eq!(
                    display, expected,
                    "{context}: read-only presentation retains full payload"
                );
                assert_eq!(
                    i32::from(display.markings),
                    number(&columns, &row, "display_marks"),
                    "{context}"
                );
                assert_eq!(
                    i32::from(display.level),
                    number(&columns, &row, "display_level"),
                    "{context}"
                );
                assert_eq!(
                    display.personality as i32,
                    number(&columns, &row, "display_personality"),
                    "{context}"
                );
                assert_eq!(
                    number(&columns, &row, "display_item"),
                    139,
                    "{context}: original ORAN_BERRY item id"
                );
            }
            if number(&columns, &row, "reset_selection") != 0 {
                assert!(!refreshed, "{context}: single original refresh");
                assert_eq!(
                    runtime.task,
                    Task::Main,
                    "{context}: exact original ResetSelectionAfterDeposit gate"
                );
                refreshed = true;
                reset_callbacks += 1;
            } else if committed_box.is_some() && !refreshed {
                assert_eq!(
                    display,
                    Some(&original_display),
                    "{context}: data commit cannot refresh presentation early"
                );
                committed_cache_callbacks += 1;
            }

            // Count only operational owners. A read-only display snapshot is
            // deliberately outside party/box/held mutation and save traversal.
            let owner_count = game
                .party
                .iter()
                .chain(game.pc_boxes.iter().flat_map(|b| b.mons.iter()))
                .chain(runtime.held.iter())
                .filter(|m| identity(m) == deposited_id)
                .count();
            assert_eq!(owner_count, 1, "{context}: one operational owner");
            callbacks += 1;
        }
        assert_eq!(refreshed, outcome != 2, "source case {case}");
    }
    assert_eq!(callbacks, 900);
    assert_eq!(reset_callbacks, 24);
    assert!(
        committed_cache_callbacks > 100,
        "material pre-refresh intervals must be exercised"
    );
}
