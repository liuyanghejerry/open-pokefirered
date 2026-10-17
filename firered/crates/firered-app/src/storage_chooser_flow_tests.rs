//! Direct owner-callback comparisons against complete original C task bodies.
//! Root's native routes separately prove legitimate UI reachability. These C
//! fixtures seed the same task/cell to compare each subsequent real callback.
use super::*;
use std::collections::HashMap;

fn rows() -> Vec<HashMap<String, String>> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../assets/recreation-storage-motion/oracle/choose/tasks.csv");
    let csv = std::fs::read_to_string(path).unwrap();
    let mut lines = csv.lines();
    let headers: Vec<_> = lines.next().unwrap().split(',').collect();
    lines
        .map(|line| {
            headers
                .iter()
                .zip(line.split(','))
                .map(|(key, value)| ((*key).into(), value.into()))
                .collect()
        })
        .collect()
}
fn n(row: &HashMap<String, String>, key: &str) -> i64 {
    row[key].parse().unwrap()
}
fn mon(raw: u8) -> Mon {
    let mut mon = Mon::new(Pokedex::shared(), "HORSEA", 20, &["BUBBLE", "SMOKESCREEN"]);
    mon.markings = raw;
    mon.pokerus = 0x49;
    mon.pp_ups = [1, 2, 3, 0];
    mon.nickname = format!("OWNER{raw}");
    mon
}
fn fixture(row: &HashMap<String, String>) -> (StorageRuntime, FireRedGame) {
    let scenario = row["scenario"].as_str();
    let deposit = scenario.starts_with("deposit");
    let mut game = FireRedGame::new("PalletTown").unwrap();
    game.party = vec![mon(0x91), mon(0x62), mon(0x34)];
    for id in 0..14 {
        for slot in 0..id % 4 {
            game.pc_boxes[id].insert_slot(slot, mon(0xf1)).unwrap();
        }
    }
    game.pc_box_cursor = n(row, "current_box") as usize;
    game.pc_deposit_box = n(row, "last_deposit") as u8;
    if scenario == "deposit-full" {
        for slot in 0..30 {
            game.pc_boxes[2].insert_slot(slot, mon(0xc1)).unwrap();
        }
    }
    let mut runtime = StorageRuntime::new(if deposit { 1 } else { 2 }, 3);
    runtime.cursor.restore_position(
        if deposit { Area::Party } else { Area::Title },
        if deposit { 1 } else { 0 },
        false,
    );
    runtime.task = if deposit {
        Task::Deposit(0)
    } else if scenario == "box-options-jump-entry" {
        Task::BoxMenu(0)
    } else {
        Task::Jump(0)
    };
    (runtime, game)
}
fn task_name(task: Task) -> (&'static str, u8) {
    match task {
        Task::Deposit(phase) => ("Deposit", phase),
        Task::Jump(phase) => ("Jump", phase),
        Task::BoxMenu(phase) => ("BoxOptions", phase),
        Task::Main => ("Main", 0),
        other => panic!("chooser callback unexpectedly entered {other:?}"),
    }
}

#[test]
fn complete_original_c_deposit_box_options_and_jump_lifecycle_match_each_owner_callback() {
    let mut previous = String::new();
    let mut runtime = StorageRuntime::new(1, 3);
    let mut game = FireRedGame::new("PalletTown").unwrap();
    let mut source_chosen_box = 0u8;
    let mut compared = 0;
    let mut scenario_count = 0;
    for row in rows() {
        let scenario = &row["scenario"];
        // This older oracle declares immediately-ready icon service leaves.
        // Keep its chooser prefix; storage_scroll_flow_tests compares the
        // real column scheduler through completion against the full C trace.
        if scenario.starts_with("jump-full-source-scroll-wallpaper-delay-")
            && (!scenario.ends_with("-0") || n(&row, "before_state") >= 3)
        {
            continue;
        }
        if scenario.starts_with("jump-different-scroll-spy-") && n(&row, "before_state") >= 3 {
            continue;
        }
        // Original host Main is an explicit outside-scope leaf, not the full
        // input dispatcher. Compare the callback that returns Main, then stop.
        if row["before_task"] == "Main" {
            continue;
        }
        if scenario != &previous {
            (runtime, game) = fixture(&row);
            previous = scenario.clone();
            source_chosen_box = 0;
            scenario_count += 1;
        }
        let before = task_name(runtime.task);
        assert_eq!(before.0, row["before_task"], "{row:?}");
        assert_eq!(i64::from(before.1), n(&row, "before_state"), "{row:?}");
        let sound_before = game
            .sfx
            .names_on(game.sfx.frame())
            .iter()
            .filter(|name| **name == "SE_SELECT")
            .count();
        let input = crate::mon_markings::test_support::input(n(&row, "new") as u16);
        assert!(!runtime.tick(&input, (n(&row, "rept") & 255) as u16, &mut game));
        let after = task_name(runtime.task);
        assert_eq!(after.0, row["after_task"], "{row:?}");
        assert_eq!(i64::from(after.1), n(&row, "after_state"), "{row:?}");
        assert_eq!(
            game.pc_box_cursor as i64,
            n(&row, "current_box"),
            "box index commits only on completed original scroll: {row:?}"
        );
        assert_eq!(
            i64::from(game.pc_deposit_box),
            n(&row, "last_deposit"),
            "only successful STORE updates remembered box: {row:?}"
        );
        let sound_after = game
            .sfx
            .names_on(game.sfx.frame())
            .iter()
            .filter(|name| **name == "SE_SELECT")
            .count();
        assert_eq!(
            (sound_after - sound_before) as i64,
            n(&row, "se_count"),
            "{row:?}"
        );
        assert_eq!(
            runtime.chooser.is_some(),
            n(&row, "alive_sprites") != 0,
            "chooser lifetime: {row:?}"
        );
        if let Some(chooser) = &runtime.chooser {
            source_chosen_box = chooser.selected_box();
            let state = chooser.debug();
            assert_eq!(
                state["arrow_timer"].as_i64(),
                Some(n(&row, "timer")),
                "{row:?}"
            );
            assert_eq!(
                state["arrow_step"].as_i64(),
                Some(n(&row, "step")),
                "{row:?}"
            );
            assert_eq!(
                i64::from(chooser.arrow_offsets()[0]),
                n(&row, "left_x2"),
                "{row:?}"
            );
            assert_eq!(
                i64::from(chooser.arrow_offsets()[1]),
                n(&row, "right_x2"),
                "{row:?}"
            );
        }
        if n(&row, "chosen_box") >= 0 {
            assert_eq!(
                i64::from(source_chosen_box),
                n(&row, "chosen_box"),
                "current choice survives destroy for its owner callback: {row:?}"
            );
        }
        if scenario == "deposit-success" && n(&row, "box_placements") != 0 {
            assert_eq!(game.party.len(), 2);
            assert_eq!(game.pc_boxes[0].get_slot(0).unwrap().markings, 0x62);
            assert_eq!(game.pc_boxes[0].get_slot(0).unwrap().pokerus, 0x49);
            assert_eq!(
                runtime.cursor.animation(),
                if after.0 == "Main" { 0 } else { 1 },
                "deposit's STILL/reset boundary: {row:?}"
            );
            if after.0 == "Main" {
                assert_eq!(
                    runtime.display_mosaic, 9,
                    "original StartDisplayMonMosaic then same-callback sprite decrement"
                );
            }
        }
        if scenario == "deposit-full" {
            assert_eq!(game.party.len(), 3);
            assert_eq!(game.pc_boxes[2].mons.len(), 30);
            assert_eq!(game.pc_deposit_box, 2);
        }
        compared += 1;
    }
    assert_eq!(scenario_count, 10);
    assert_eq!(
        compared, 73,
        "all selected original owner callbacks are compared"
    );
}

#[test]
fn successful_deposit_choice_is_remembered_within_one_session_after_cancelled_temporary_selection()
{
    let mut game = FireRedGame::new("PalletTown").unwrap();
    game.party = vec![mon(0x91), mon(0x62), mon(0x34)];
    // A successful earlier STORE in this same session may have chosen BOX14.
    // Fresh PC entry separately calls original InitStartingPosData/reset0.
    game.pc_deposit_box = 13;
    let mut runtime = StorageRuntime::new(1, 3);
    let tick = |runtime: &mut StorageRuntime, game: &mut FireRedGame, keys: u16| {
        runtime.tick(&crate::mon_markings::test_support::input(keys), 0, game);
    };
    runtime.task = Task::Deposit(0);
    tick(&mut runtime, &mut game, 1); // creation does not read A
    assert_eq!(runtime.chooser.as_ref().unwrap().selected_box(), 13);
    tick(&mut runtime, &mut game, 1); // STORE in BOX14 succeeds
    assert_eq!(game.pc_deposit_box, 13);
    assert!(runtime.chooser.is_none());
    for _ in 0..20 {
        if runtime.task == Task::Main {
            break;
        }
        tick(&mut runtime, &mut game, 0);
    }
    assert_eq!(
        runtime.task,
        Task::Main,
        "deposit finishes before the next same-session action"
    );
    assert_eq!(game.party.len(), 2);
    runtime.task = Task::Deposit(0); // next original Deposit task, same controller
    tick(&mut runtime, &mut game, 0);
    assert_eq!(runtime.chooser.as_ref().unwrap().selected_box(), 13);
    assert_eq!(runtime.chooser.as_ref().unwrap().debug()["arrow_timer"], 1);
    tick(&mut runtime, &mut game, 16); // temporarily choose BOX1
    assert_eq!(runtime.chooser.as_ref().unwrap().selected_box(), 0);
    tick(&mut runtime, &mut game, 3); // B wins over A: no second owner transfer
    assert_eq!(runtime.task, Task::Main);
    assert_eq!(game.pc_deposit_box, 13);
    assert_eq!(game.party.len(), 2);
    assert_eq!(game.pc_boxes[13].mons.len(), 1);
    runtime.task = Task::Deposit(0); // another original Deposit in this session
    tick(&mut runtime, &mut game, 0);
    assert_eq!(
        runtime.chooser.as_ref().unwrap().selected_box(),
        13,
        "cancelled choice does not overwrite successful selection"
    );
    assert_eq!(
        runtime.chooser.as_ref().unwrap().debug()["arrow_timer"],
        1,
        "each newly created chooser has its own reset clock"
    );
}
