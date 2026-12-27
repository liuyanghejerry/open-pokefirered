//! Frozen original task/entry services; raw GBA secure-memory hashes and window
//! device counters are not Rust Mon/framebuffer representations. Real payload,
//! UI drawing and callback routes are proved by the separate flow/render/runtime
//! domains. This child compares the controller's actual observable semantics.
use super::*;
use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::path::PathBuf;

struct Csv {
    header: Vec<String>,
    lines: std::io::Lines<BufReader<Box<dyn Read>>>,
}
impl Csv {
    fn open(name: &str) -> Self {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../assets/recreation-storage-release/oracle/fixtures")
            .join(name);
        let source: Box<dyn Read> = if name == "task-lifecycle.csv" {
            let compressed = path.with_extension("csv.gz");
            Box::new(flate2::read::GzDecoder::new(File::open(compressed).unwrap()))
        } else {
            Box::new(File::open(path).unwrap())
        };
        let mut lines = BufReader::new(source).lines();
        let header = lines
            .next()
            .unwrap()
            .unwrap()
            .split(',')
            .map(str::to_owned)
            .collect();
        Self { header, lines }
    }
    fn next(&mut self) -> Option<String> {
        self.lines.next().map(Result::unwrap)
    }
    fn at<'a>(&self, row: &'a [&str], name: &str) -> &'a str {
        row[self.header.iter().position(|key| key == name).unwrap()]
    }
    fn n(&self, row: &[&str], name: &str) -> i64 {
        self.at(row, name).parse().unwrap()
    }
}
fn bounded(f: impl FnOnce() + Send + 'static) {
    let result = std::thread::Builder::new()
        .stack_size(16 * 1024 * 1024)
        .name("release-original-controller".into())
        .spawn(f)
        .unwrap()
        .join();
    if let Err(error) = result {
        std::panic::resume_unwind(error);
    }
}
fn uncached_fixture_mon(mask: u8, species: &str) -> Mon {
    let names: &[&str] = match mask {
        1 => &["SURF"],
        2 => &["DIVE"],
        3 => &["SURF", "DIVE"],
        _ => &["TACKLE"],
    };
    let mut mon = Mon::new(Pokedex::shared(), species, 10, names);
    mon.nickname = "AB".into();
    mon.hp = 100;
    mon.max_hp = 100;
    mon
}
fn fixture_mon(mask: u8, species: &str) -> Mon {
    // Mon::new parses the complete growth/learnset dataset. These five caller
    // seeds are deterministic; each controlled source row receives a fresh
    // full clone, including independent move/name/metadata containers.
    static TEMPLATES: std::sync::OnceLock<[Mon; 5]> = std::sync::OnceLock::new();
    let templates = TEMPLATES.get_or_init(|| {
        [
            uncached_fixture_mon(0, "PIKACHU"),
            uncached_fixture_mon(1, "PIKACHU"),
            uncached_fixture_mon(2, "PIKACHU"),
            uncached_fixture_mon(3, "PIKACHU"),
            uncached_fixture_mon(0, "RATTATA"),
        ]
    });
    let index = match species {
        "PIKACHU" => {
            assert!(mask < 4);
            usize::from(mask)
        }
        "RATTATA" => {
            assert_eq!(mask, 0);
            4
        }
        _ => panic!("unknown original controller seed {species}/{mask}"),
    };
    templates[index].clone()
}

#[test]
fn all_five_storage_release_cached_caller_templates_equal_complete_original_mon_constructor_payloads(
) {
    bounded(|| {
        for (species, mask) in [
            ("PIKACHU", 0),
            ("PIKACHU", 1),
            ("PIKACHU", 2),
            ("PIKACHU", 3),
            ("RATTATA", 0),
        ] {
            let cached = fixture_mon(mask, species);
            let uncached = uncached_fixture_mon(mask, species);
            assert_eq!(
                serde_json::to_value(&cached).unwrap(),
                serde_json::to_value(&uncached).unwrap(),
                "every Mon field in cached caller seed {species}/{mask}"
            );
            let mut mutated = cached;
            mutated.nickname = "PRIVATE".into();
            mutated.moves.clear();
            mutated.is_egg = true;
            assert_eq!(
                serde_json::to_value(fixture_mon(mask, species)).unwrap(),
                serde_json::to_value(uncached).unwrap(),
                "caller mutation cannot alter another row"
            );
        }
    });
}
fn origin(owner: i64) -> ReleaseOrigin {
    match owner {
        -1 => ReleaseOrigin::Held,
        0..=5 => ReleaseOrigin::Party(owner as u8),
        6..=425 => ReleaseOrigin::Box(((owner - 6) / 30) as u8, ((owner - 6) % 30) as u8),
        _ => panic!("invalid original physical owner {owner}"),
    }
}
fn clear_game(game: &mut FireRedGame) {
    game.party.clear();
    game.pc_box_cursor = 0;
    for b in &mut game.pc_boxes {
        b.mons.clear();
        b.slot_positions.clear();
    }
    *game.sfx = crate::sfx::SfxBus::new();
}
fn party(game: &mut FireRedGame, pc: &mut StorageRuntime, mut cells: Vec<(u8, Mon)>) {
    cells.sort_by_key(|cell| cell.0);
    pc.party_positions = cells.iter().map(|cell| cell.0).collect();
    game.party = cells.into_iter().map(|cell| cell.1).collect();
    pc.update_party_colors();
}
fn seed(game: &mut FireRedGame, owner: i64, mask: u8, other_alive: bool) -> StorageRuntime {
    clear_game(game);
    let mut pc = StorageRuntime::new(2, 0);
    let target = fixture_mon(mask, "PIKACHU");
    let mut cells = Vec::new();
    match origin(owner) {
        ReleaseOrigin::Held => {
            pc.held = Some(target);
            pc.cursor.set_held(true);
            pc.cursor.set_animation(3);
        }
        ReleaseOrigin::Party(slot) => {
            cells.push((slot, target));
            pc.party_steps = 20;
            pc.fixture_cursor(Area::Party, slot);
        }
        ReleaseOrigin::Box(box_id, slot) => {
            game.pc_box_cursor = box_id as usize;
            game.pc_boxes[box_id as usize]
                .insert_slot(slot as usize, target)
                .unwrap();
            pc.fixture_cursor(Area::Box, slot);
        }
    }
    if other_alive {
        cells.push((if owner == 5 { 0 } else { 5 }, fixture_mon(0, "RATTATA")));
    }
    party(game, &mut pc, cells);
    // The original controlled seed deliberately initializes stale globals.
    pc.release_check.status = 7;
    pc.release_check.box_id = 5;
    pc.release_check.pos = 17;
    pc.task = Task::Release(0);
    pc
}
fn sounds(game: &FireRedGame, csv: &Csv, row: &[&str]) {
    let expected: Vec<_> = csv
        .at(row, "se_ids")
        .split('|')
        .filter(|v| !v.is_empty())
        .map(|id| match id {
            "5" => "SE_SELECT",
            "26" => "SE_FAILURE",
            _ => panic!("unexpected original RELEASE sound {id}"),
        })
        .collect();
    let actual = game.sfx.json();
    let actual: Vec<_> = actual
        .as_array()
        .unwrap()
        .iter()
        .map(|event| event["name"].as_str().unwrap())
        .collect();
    assert_eq!(actual, expected, "original sound row {row:?}");
}
fn task(pc: &StorageRuntime, csv: &Csv, row: &[&str], suffix: &str) {
    let source_task = csv.n(row, &format!("task{suffix}"));
    let state = csv.n(row, &format!("state{suffix}"));
    assert_eq!(
        pc.task,
        if source_task == 1 {
            Task::Release(state as u8)
        } else {
            Task::Main
        },
        "original task row {row:?}"
    );
}
fn message(id: i64) -> &'static str {
    match id {
        9 => "Release this POKéMON?",
        10 => "AB was released.",
        11 => "Bye-bye, AB!",
        13 => "That's your last POKéMON!",
        17 => "You can't release an EGG.",
        19 => "AB came back!",
        20 => "Was it worried about you?",
        21 => "‥ ‥ ‥ ‥ ‥!",
        22 => "Please remove the MAIL.",
        _ => panic!("unsupported message id {id}"),
    }
}
fn check(pc: &StorageRuntime, csv: &Csv, row: &[&str]) {
    let c = &pc.release_check;
    let (box_id, pos) = c.origin.coordinates();
    for (name, value) in [
        ("release_box", i64::from(box_id)),
        ("release_pos", i64::from(pos)),
        ("status", i64::from(c.status)),
        ("resolved", i64::from(c.resolved)),
        ("surf", i64::from(c.is_surf)),
        ("dive", i64::from(c.is_dive)),
        ("scan_state", i64::from(c.state)),
        ("scan_box", i64::from(c.box_id)),
        ("scan_pos", i64::from(c.pos)),
    ] {
        assert_eq!(value, csv.n(row, name), "{name}, original row {row:?}");
    }
}
fn affine(pc: &StorageRuntime, csv: &Csv, row: &[&str]) {
    let a = pc
        .release
        .as_ref()
        .map(|session| session.affine.debug())
        .or_else(|| {
            pc.release_last_affine
                .as_ref()
                .map(|last| last["affine"].clone())
        });
    if let Some(a) = a {
        for (source, port) in [
            ("pointer_set", "pointer_set"),
            ("invisible", "invisible"),
            ("beginning", "beginning"),
            ("ended", "ended"),
            ("scale_x", "x_scale"),
            ("scale_y", "y_scale"),
            ("pa", "pa"),
            ("pd", "pd"),
            ("anim", "anim"),
            ("cmd_index", "cmd"),
            ("delay", "delay"),
            ("allocation_bitmap", "allocation_bitmap"),
        ] {
            let value = a[port]
                .as_i64()
                .unwrap_or_else(|| i64::from(a[port].as_bool().unwrap()));
            assert_eq!(value, csv.n(row, source), "{source}, original row {row:?}");
        }
        let mut pointee =
            a["sprite_present"].as_bool().unwrap() && a["pointer_set"].as_bool().unwrap();
        // The C observer dereferences the retained physical sprite pointer.
        // Party compaction can refill its old physical slot with a new sprite;
        // the destroyed actor and its old affine matrix never become live again.
        // Every controlled Core fixture starts from the empty matrix pool
        // and InitRelease reserves its bit0. Only actual destroy clears it;
        // a NULL pointee keeps the detached actor's allocation bit set.
        let matrix_freed = a["allocation_bitmap"].as_u64().unwrap() == 0;
        if !a["sprite_present"].as_bool().unwrap()
            && a["pointer_set"].as_bool().unwrap()
            && matrix_freed
        {
            let owner = pc
                .release
                .as_ref()
                .map(|session| session.origin)
                .or_else(|| {
                    pc.release_last_affine.as_ref().and_then(|last| {
                        (last["origin"]["area"] == "party").then(|| {
                            ReleaseOrigin::Party(last["origin"]["slot"].as_u64().unwrap() as u8)
                        })
                    })
                });
            if let Some(ReleaseOrigin::Party(slot)) = owner {
                pointee = pc
                    .party_positions
                    .iter()
                    .position(|s| *s == slot)
                    .is_some_and(|index| {
                        pc.party_compaction
                            .as_ref()
                            .is_none_or(|(old, _)| old[index] == slot)
                    });
            }
        }
        assert_eq!(
            i64::from(pointee),
            csv.n(row, "pointee_present"),
            "original pointee row {row:?}"
        );
    } else {
        assert_eq!(csv.n(row, "pointer_set"), 0);
    }
}
fn lifecycle_state(pc: &StorageRuntime, game: &FireRedGame, csv: &Csv, row: &[&str]) {
    task(pc, csv, row, "");
    check(pc, csv, row);
    affine(pc, csv, row);
    assert_eq!(pc.choice as i64, csv.n(row, "menu_cursor"));
    assert_eq!(i64::from(pc.held.is_some()), csv.n(row, "is_moving"));
    assert_eq!(pc.cursor.area() as i64, csv.n(row, "cursor_area"));
    assert_eq!(pc.cursor.slot() as i64, csv.n(row, "cursor_slot"));
    assert_eq!(i64::from(pc.party_steps != 0), csv.n(row, "in_party_menu"));
    assert_eq!(pc.cursor.animation() as i64, csv.n(row, "hand_anim"));
    let compacting = pc.party_compaction.as_ref().map_or(0, |(old, _)| {
        old.iter()
            .zip(&pc.party_positions)
            .filter(|(a, b)| a != b)
            .count() as i64
    });
    assert_eq!(compacting, csv.n(row, "party_compacting"));
    if csv.n(row, "message_visible") != 0 {
        assert_eq!(pc.message, message(csv.n(row, "message")));
    } else {
        assert!(
            pc.message.is_empty(),
            "unremoved message, original row {row:?}"
        );
    }
    assert_eq!(
        i64::from(matches!(pc.task, Task::Release(1))),
        csv.n(row, "yesno_visible")
    );
    assert_eq!(
        csv.n(row, "questlog_requests"),
        0,
        "no invented release event"
    );
    sounds(game, csv, row);
}

#[test]
fn all_258048_original_task_input_channels_keep_fourteen_states_new_keys_sounds_and_owners() {
    bounded(|| {
        let mut game = FireRedGame::new("PalletTown").unwrap();
        let mut csv = Csv::open("task-input.csv");
        let mut rows = 0;
        while let Some(line) = csv.next() {
            let row: Vec<_> = line.split(',').collect();
            let owner = csv.n(&row, "owner");
            let state = csv.n(&row, "state_before") as u8;
            let mut pc = seed(&mut game, owner, 0, true);
            pc.initialize_release(&game);
            if state >= 8 {
                pc.release.as_mut().unwrap().affine.come_back();
            }
            pc.task = Task::Release(state);
            pc.choice = csv.n(&row, "choice_before") as usize;
            let input = InputState::from_explicit_channels(0, 0, csv.n(&row, "new_keys") as u16);
            pc.release_tick(state, &input, &mut game);
            task(&pc, &csv, &row, "_after");
            assert_eq!(pc.choice as i64, csv.n(&row, "choice_after"));
            assert_eq!(i64::from(pc.held.is_some()), csv.n(&row, "is_moving"));
            if csv.n(&row, "message_visible") != 0 {
                assert_eq!(pc.message, message(csv.n(&row, "message")));
            }
            let a = pc
                .release
                .as_ref()
                .map(|s| s.affine.debug())
                .or_else(|| {
                    pc.release_last_affine
                        .as_ref()
                        .map(|last| last["affine"].clone())
                })
                .unwrap();
            assert_eq!(
                i64::from(a["pointer_set"].as_bool().unwrap()),
                csv.n(&row, "pointer_set")
            );
            assert_eq!(
                i64::from(
                    a["sprite_present"].as_bool().unwrap() && a["pointer_set"].as_bool().unwrap()
                ),
                csv.n(&row, "pointee_present")
            );
            assert_eq!(
                i64::from(a["invisible"].as_bool().unwrap()),
                csv.n(&row, "invisible")
            );
            assert_eq!(a["x_scale"].as_i64().unwrap(), csv.n(&row, "scale_x"));
            assert_eq!(a["pa"].as_i64().unwrap(), csv.n(&row, "pa"));
            sounds(&game, &csv, &row);
            rows += 1;
        }
        assert_eq!(rows, 258048);
    });
}

fn compare_entry(pc: &mut StorageRuntime, game: &mut FireRedGame, csv: &Csv, row: &[&str]) {
    let popup = ActionPopup::new(
        2,
        pc.cursor.area() as u8,
        pc.held.is_some(),
        pc.selected(&game.party, &game.pc_boxes, game.pc_box_cursor)
            .is_some(),
    )
    .unwrap();
    assert_eq!(
        popup
            .rows()
            .iter()
            .position(|action| *action == Action::Release)
            .unwrap(),
        4
    );
    let before = serde_json::to_value((&game.party, &game.pc_boxes)).unwrap();
    let held = pc.held.clone();
    pc.action(Action::Release, game);
    if csv.n(row, "task_after") == 1 {
        assert_eq!(pc.task, Task::Release(0));
    } else {
        let kind = match csv.n(row, "state_after") {
            3 => 0,
            4 => 2,
            5 => 1,
            other => panic!("source error state {other}"),
        };
        assert_eq!(pc.task, Task::Error(kind));
        let input = InputState::new();
        pc.tick(&input, 0, game);
        assert_eq!(pc.task, Task::Error(6));
        assert_eq!(pc.message, message(csv.n(row, "error_message")));
    }
    sounds(game, csv, row);
    assert_eq!(
        serde_json::to_value((&game.party, &game.pc_boxes)).unwrap(),
        before
    );
    assert_eq!(
        serde_json::to_value(&pc.held).unwrap(),
        serde_json::to_value(&held).unwrap()
    );
}

#[test]
fn all_218624_original_entry_guards_keep_physical_ownership_last_mon_egg_mail_precedence() {
    bounded(|| {
        let mut game = FireRedGame::new("PalletTown").unwrap();
        let mut csv = Csv::open("entry.csv");
        let mut rows = 0;
        while let Some(line) = csv.next() {
            let row: Vec<_> = line.split(',').collect();
            let owner = csv.n(&row, "owner");
            let mut pc = seed(&mut game, owner, 0, false);
            let mut target = fixture_mon(0, "PIKACHU");
            target.is_egg = csv.n(&row, "egg") != 0;
            target.is_bad_egg = csv.n(&row, "bad_header") != 0;
            target.held_item = (csv.n(&row, "item") != 0).then(|| "ORANGE_MAIL".into());
            let mut cells = Vec::new();
            for slot in 0..6 {
                if slot != owner && csv.n(&row, "alive_mask") & (1 << slot) != 0 {
                    cells.push((slot as u8, fixture_mon(0, "RATTATA")));
                }
            }
            match origin(owner) {
                ReleaseOrigin::Held => pc.held = Some(target),
                ReleaseOrigin::Party(slot) => cells.push((slot, target)),
                ReleaseOrigin::Box(b, s) => {
                    *game.pc_boxes[b as usize].get_slot_mut(s as usize).unwrap() = target;
                }
            }
            party(&mut game, &mut pc, cells);
            compare_entry(&mut pc, &mut game, &csv, &row);
            rows += 1;
        }
        assert_eq!(rows, 218624);
    });
}

#[test]
fn all_2400_original_entry_hp_cases_count_raw_egg_and_fainted_providers_without_header_bad_egg_leakage(
) {
    bounded(|| {
        let mut game = FireRedGame::new("PalletTown").unwrap();
        let mut csv = Csv::open("entry-hp.csv");
        let mut rows = 0;
        while let Some(line) = csv.next() {
            let row: Vec<_> = line.split(',').collect();
            let owner = csv.n(&row, "owner");
            let mut pc = seed(&mut game, owner, 0, false);
            let mut target = fixture_mon(0, "PIKACHU");
            target.hp = csv.n(&row, "target_hp") as u16;
            target.is_egg = csv.n(&row, "target_egg") != 0;
            target.is_bad_egg = csv.n(&row, "target_bad_header") != 0;
            target.held_item = (csv.n(&row, "target_mail") != 0).then(|| "ORANGE_MAIL".into());
            let kind = csv.n(&row, "provider_kind");
            let mut provider = fixture_mon(0, "RATTATA");
            if kind == 1 {
                provider.hp = 0;
            }
            if kind == 2 {
                provider.is_egg = true;
            }
            if kind == 3 {
                provider.is_bad_egg = true;
            }
            if kind == 4 {
                provider.species = "NONE".into();
            }
            party(
                &mut game,
                &mut pc,
                vec![
                    (owner as u8, target),
                    (csv.n(&row, "provider_slot") as u8, provider),
                ],
            );
            assert_eq!(
                pc.other_alive(&game.party) as i64,
                csv.n(&row, "alive_count")
            );
            compare_entry(&mut pc, &mut game, &csv, &row);
            rows += 1;
        }
        assert_eq!(rows, 2400);
    });
}

#[test]
fn all_1708_original_physical_owner_lifecycles_keep_500536_seed_task_sprite_phase_receipts() {
    bounded(|| {
        let mut game = FireRedGame::new("PalletTown").unwrap();
        let mut csv = Csv::open("task-lifecycle.csv");
        let mut current = -1;
        let mut pc = StorageRuntime::new(2, 0);
        let mut input = InputState::new();
        let mut cases = 0;
        let mut rows = 0;
        let mut compared = 0;
        while let Some(line) = csv.next() {
            let row: Vec<_> = line.split(',').collect();
            let case = csv.n(&row, "case");
            if case != current {
                assert_eq!(csv.at(&row, "phase"), "seed");
                pc = seed(
                    &mut game,
                    csv.n(&row, "owner"),
                    csv.n(&row, "scenario") as u8,
                    true,
                );
                crate::game::init_keys();
                crate::game::set_key_repeat_start_delay(40);
                input = InputState::new();
                current = case;
                cases += 1;
            } else if csv.at(&row, "phase") == "animate_after" {
                input.begin_frame();
                input.set_from_bitmask(csv.n(&row, "raw") as u16);
                let processed = crate::game::read_keys(&input);
                let repeated = crate::game::repeated_keys();
                game.sfx.begin_frame();
                pc.tick(&processed, repeated, &mut game);
                game.sfx.finish_frame();
                assert_eq!(processed.pressed_mask() as i64, csv.n(&row, "new"));
                assert_eq!(repeated as i64, csv.n(&row, "repeated"));
                lifecycle_state(&pc, &game, &csv, &row);
                compared += 1;
            } else {
                assert_eq!(csv.at(&row, "phase"), "task_after");
            }
            rows += 1;
        }
        assert_eq!(cases, 1708);
        assert_eq!(rows, 500536);
        assert_eq!(compared, (500536 - 1708) / 2);
    });
}

#[test]
fn all_63_original_task_gate_cases_keep_189_seed_task_animate_receipts() {
    bounded(|| {
        let mut game = FireRedGame::new("PalletTown").unwrap();
        let mut csv = Csv::open("task-gates.csv");
        let mut pc = StorageRuntime::new(2, 0);
        let mut rows = 0;
        let mut cases = 0;
        while let Some(line) = csv.next() {
            let row: Vec<_> = line.split(',').collect();
            match csv.at(&row, "phase") {
                "controlled_seed" => {
                    let owner = csv.n(&row, "owner");
                    let gate = csv.n(&row, "scenario");
                    let mask = if gate >= 20 {
                        0
                    } else {
                        ((csv.n(&row, "surf") != 0) as u8)
                            | (((csv.n(&row, "dive") != 0) as u8) << 1)
                    };
                    pc = seed(&mut game, owner, mask, true);
                    if gate < 20 {
                        pc.initialize_release(&game);
                    }
                    pc.task = Task::Release(csv.n(&row, "state") as u8);
                    if gate < 4 {
                        if gate == 1 || gate == 2 {
                            for _ in 0..121 {
                                pc.release.as_mut().unwrap().affine.animate();
                            }
                        }
                        if gate == 2 {
                            assert!(pc.release.as_mut().unwrap().affine.try_hide());
                        }
                        if gate == 3 {
                            pc.release.as_mut().unwrap().affine.present = false;
                        }
                    } else if gate < 20 {
                        pc.release.as_mut().unwrap().affine.come_back();
                        if gate == 11 {
                            for _ in 0..17 {
                                pc.release.as_mut().unwrap().affine.animate();
                            }
                        }
                        if gate == 12 {
                            pc.release.as_mut().unwrap().affine.pointer_set = false;
                        }
                    } else if gate == 21 {
                        // This fixture explicitly forces the source global
                        // compacting counter independent of actual sprites.
                        pc.party_compaction = Some((vec![5], 0));
                    }
                    cases += 1;
                }
                "task_after" => {
                    let state = match pc.task {
                        Task::Release(state) => state,
                        _ => panic!("gate owner"),
                    };
                    pc.release_tick(state, &InputState::new(), &mut game);
                    task(&pc, &csv, &row, "");
                    check(&pc, &csv, &row);
                    affine(&pc, &csv, &row);
                    assert_eq!(pc.cursor.animation() as i64, csv.n(&row, "hand_anim"));
                    if csv.n(&row, "message_visible") != 0 {
                        assert_eq!(pc.message, message(csv.n(&row, "message")));
                    }
                }
                "animate_after" => {
                    if let Some(release) = &mut pc.release {
                        release.affine.animate();
                    }
                    task(&pc, &csv, &row, "");
                    check(&pc, &csv, &row);
                    // Controlled null-pointee gate3 keeps the detached original
                    // gSprites[0] actor animating although *releasePtr is NULL.
                    // That external detached actor is not the port's sole live
                    // target. Compare the actual task/hide/scanner decision and
                    // null pointer observation; do not resurrect its matrix.
                    if csv.n(&row, "scenario") == 3 {
                        let a = pc.release.as_ref().unwrap().affine.debug();
                        assert!(a["pointer_set"] == true && a["sprite_present"] == false);
                        assert_eq!(csv.n(&row, "pointer_set"), 1);
                        assert_eq!(csv.n(&row, "pointee_present"), 0);
                    } else {
                        affine(&pc, &csv, &row);
                    }
                }
                phase => panic!("unexpected gate phase {phase}"),
            }
            rows += 1;
        }
        assert_eq!(rows, 189);
        assert_eq!(cases, 63);
    });
}
