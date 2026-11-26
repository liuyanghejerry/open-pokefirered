//! Frozen original C service conformance. Scanner/global seeds are explicit
//! controlled caller states; these tests do not prove a native GPU or runtime
//! callback route. Whole task/text/ownership tests are separate domains.
use super::*;
use std::fs::File;
use std::io::{BufRead, BufReader, Lines};
use std::path::PathBuf;

struct Csv {
    header: Vec<String>,
    lines: Lines<BufReader<File>>,
}
impl Csv {
    fn open(name: &str) -> Self {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../assets/recreation-storage-release/oracle/fixtures")
            .join(name);
        let mut lines = BufReader::new(
            File::open(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display())),
        )
        .lines();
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
}
fn text<'a>(header: &[String], row: &'a [&str], key: &str) -> &'a str {
    row[header.iter().position(|column| column == key).unwrap()]
}
fn n(header: &[String], row: &[&str], key: &str) -> i64 {
    text(header, row, key).parse().unwrap()
}
fn origin(owner: i64) -> ReleaseOrigin {
    match owner {
        -1 => ReleaseOrigin::Held,
        0..=5 => ReleaseOrigin::Party(owner as u8),
        6..=425 => ReleaseOrigin::Box(((owner - 6) / 30) as u8, ((owner - 6) % 30) as u8),
        _ => panic!("original owner outside physical domain: {owner}"),
    }
}
fn compare_check(check: &ReleaseCheck, header: &[String], row: &[&str]) {
    let (box_id, pos) = check.origin.coordinates();
    let actual = [
        ("release_box", i64::from(box_id)),
        ("release_pos", i64::from(pos)),
        ("surf", i64::from(check.is_surf)),
        ("dive", i64::from(check.is_dive)),
        ("resolved", i64::from(check.resolved)),
        ("status", i64::from(check.status)),
        ("scan_state", i64::from(check.state)),
        ("scan_box", i64::from(check.box_id)),
        ("scan_pos", i64::from(check.pos)),
    ];
    for (name, value) in actual {
        assert_eq!(value, n(header, row, name), "{name}, original row {row:?}");
    }
    assert_eq!(
        check.debug()["restricted_moves"],
        serde_json::json!([
            n(header, row, "restricted0"),
            n(header, row, "restricted1"),
            n(header, row, "restricted2")
        ])
    );
}

#[test]
fn all_7337_original_scanner_cases_and_453220_calls_preserve_exact_tail_and_physical_ownership() {
    let mut seeds = Csv::open("scanner-cases.csv");
    let mut samples = Csv::open("scanner.csv");
    let mut pending = samples.next();
    let mut cases = 0usize;
    let mut rows = 0usize;
    let mut owners = [false; 427];
    let mut providers = [false; 426];
    let mut required_masks = [false; 5];
    let mut resolved_tail = 0usize;
    let mut last_cell_allowed = 0usize;
    let mut denied = 0usize;
    while let Some(seed_line) = seeds.next() {
        let seed: Vec<_> = seed_line.split(',').collect();
        let case = n(&seeds.header, &seed, "case");
        assert_eq!(case as usize, cases);
        let owner = n(&seeds.header, &seed, "owner");
        let required = n(&seeds.header, &seed, "required") as u8;
        owners[(owner + 1) as usize] = true;
        required_masks[usize::from(required)] = true;
        // Input masks are fixture service facts, not an expected scanner
        // algorithm. Their species/raw-egg meaning is separately C-tested.
        let mut flags = [0u8; 426];
        if owner >= 0 {
            flags[owner as usize] = required & 3;
        }
        for (provider_key, mask_key) in [("provider1", "mask1"), ("provider2", "mask2")] {
            let provider = n(&seeds.header, &seed, provider_key);
            if provider >= 0 {
                providers[provider as usize] = true;
                let kind = if provider_key == "provider1" {
                    n(&seeds.header, &seed, "provider_kind")
                } else {
                    0
                };
                flags[provider as usize] = if kind == 1 || kind == 2 {
                    0
                } else {
                    n(&seeds.header, &seed, mask_key) as u8
                };
            }
        }
        let actual_required = if owner >= 0 {
            flags[owner as usize]
        } else {
            required & 3
        };
        let mut check = ReleaseCheck::new(0, origin(owner));
        check.status = n(&seeds.header, &seed, "seed_status") as i8;
        check.box_id = n(&seeds.header, &seed, "seed_scan_box") as u8;
        check.pos = n(&seeds.header, &seed, "seed_scan_pos") as u8;
        check.initialize(actual_required, origin(owner));
        let party: [u8; 6] = flags[..6].try_into().unwrap();
        let mut expected_call = 0;
        while let Some(line) = pending.take() {
            let row: Vec<_> = line.split(',').collect();
            if n(&samples.header, &row, "case") != case {
                pending = Some(line);
                break;
            }
            let call = n(&samples.header, &row, "call");
            assert_eq!(call, expected_call);
            expected_call += 1;
            if call == 0 {
                assert_eq!(n(&samples.header, &row, "result"), 99);
            } else {
                let prior_resolved = check.resolved;
                let prior_state = check.state;
                let mut box_reads = 0;
                let result = check.run(party, |box_id, pos| {
                    assert!(box_id < 14 && pos < 30);
                    box_reads += 1;
                    flags[6 + usize::from(box_id) * 30 + usize::from(pos)]
                });
                assert_eq!(
                    i64::from(result),
                    n(&samples.header, &row, "result"),
                    "{row:?}"
                );
                assert_eq!(
                    box_reads,
                    if !prior_resolved && prior_state == 1 {
                        5
                    } else {
                        0
                    }
                );
                if result == UNDETERMINED && check.resolved {
                    resolved_tail += 1;
                    if check.box_id == 14 && check.status == ALLOWED {
                        last_cell_allowed += 1;
                    }
                }
                if result == NOT_ALLOWED {
                    denied += 1;
                }
            }
            compare_check(&check, &samples.header, &row);
            rows += 1;
            pending = samples.next();
        }
        assert!(expected_call >= 2);
        cases += 1;
    }
    assert!(pending.is_none() && samples.next().is_none());
    assert_eq!((cases, rows), (7337, 453220));
    assert!(owners.into_iter().all(|seen| seen));
    assert!(providers.into_iter().all(|seen| seen));
    assert!(required_masks.into_iter().all(|seen| seen));
    assert!(resolved_tail > 1000 && denied > 1000 && last_cell_allowed >= 3);
}

fn compare_affine(affine: &ReleaseAffine, header: &[String], row: &[&str]) {
    let actual = [
        ("pointer_set", i64::from(affine.pointer_set)),
        // Original observer follows the outer release pointer; Reset leaves the live
        // sprite and its animation/matrix state allocated after clearing that pointer.
        (
            "pointee_present",
            i64::from(affine.present && affine.pointer_set),
        ),
        ("invisible", i64::from(affine.invisible)),
        ("beginning", i64::from(affine.beginning)),
        ("ended", i64::from(affine.ended)),
        ("anim", i64::from(affine.anim)),
        ("cmd_index", i64::from(affine.cmd)),
        ("delay", i64::from(affine.delay)),
        ("scale_x", i64::from(affine.x_scale)),
        ("scale_y", i64::from(affine.y_scale)),
        ("pa", i64::from(affine.pa)),
        ("pd", i64::from(affine.pd)),
        ("matrix", i64::from(affine.matrix)),
        ("allocation_bitmap", i64::from(affine.allocation_bitmap)),
    ];
    for (name, value) in actual {
        assert_eq!(value, n(header, row, name), "{name}: {row:?}");
    }
    // Zero-rotation BIOS service facts and the separate cold hand owner are
    // recorded without inventing new fields on the pure affine component.
    assert_eq!((n(header, row, "pb"), n(header, row, "pc")), (0, 0));
    assert_eq!(n(header, row, "hand_anim"), 0);
    assert_eq!(
        affine.view(),
        (affine.pa, affine.pd, affine.invisible, affine.pointer_set)
    );
}

#[test]
fn all_185_original_affine_cases_and_53468_rows_keep_task_sprite_phase_and_defined_null_guards() {
    let mut csv = Csv::open("affine.csv");
    let mut current = -1;
    let mut affine = None;
    let mut cases = 0usize;
    let mut rows = 0usize;
    let mut null_rows = 0usize;
    let mut variants = [0usize; 5];
    let mut owner_seen = [false; 37];
    let mut pointer_clear_busy = 0usize;
    let mut hidden_busy = 0usize;
    while let Some(line) = csv.next() {
        let row: Vec<_> = line.split(',').collect();
        let case = n(&csv.header, &row, "case");
        let variant = n(&csv.header, &row, "variant");
        let frame = n(&csv.header, &row, "frame");
        let phase = text(&csv.header, &row, "phase");
        if variant == 5 {
            let value = affine.get_or_insert_with(|| ReleaseAffine::new(false));
            // These rows explicitly replace the C external global seed;
            // they are not a sprite-present production lifecycle.
            if null_rows == 0 {
                *value = ReleaseAffine::new(false);
            }
            match phase {
                "null_pointee_hide" => {
                    assert_eq!(i64::from(value.try_hide()), n(&csv.header, &row, "busy"))
                }
                "null_pointee_destroy" => value.destroy(),
                "null_outer_reset" => {
                    value.pointer_set = false;
                    assert_eq!(
                        i64::from(value.reset_pointer()),
                        n(&csv.header, &row, "busy")
                    );
                }
                _ => panic!("unsupported original null probe {phase}"),
            }
            compare_affine(value, &csv.header, &row);
            null_rows += 1;
            rows += 1;
            continue;
        }
        if case != current {
            assert_eq!(case as usize, cases);
            assert_eq!(phase, "after_init");
            assert_eq!(frame, -1);
            current = case;
            cases += 1;
            variants[variant as usize] += 1;
            owner_seen[(n(&csv.header, &row, "owner") + 1) as usize] = true;
            affine = Some(ReleaseAffine::with_environment(
                true,
                variant == 1,
                if variant == 2 { 3 } else { 0 },
            ));
        }
        let value = affine.as_mut().unwrap();
        match phase {
            "after_init" => {}
            "after_comeback" => value.come_back(),
            "task" => {
                let busy = if frame < 126 {
                    value.try_hide()
                } else {
                    value.reset_pointer()
                };
                assert_eq!(i64::from(busy), n(&csv.header, &row, "busy"), "{row:?}");
                if busy && value.invisible && frame < 126 {
                    hidden_busy += 1;
                }
                if busy && !value.pointer_set {
                    pointer_clear_busy += 1;
                }
            }
            "animate" => value.animate_with_gates(
                variant == 3 && frame < 3,
                variant == 4 && (8..13).contains(&frame),
            ),
            _ => panic!("unknown original affine phase {phase}"),
        }
        compare_affine(value, &csv.header, &row);
        rows += 1;
    }
    assert_eq!((cases, rows, null_rows), (185, 53468, 3));
    assert_eq!(variants, [37; 5]);
    assert!(owner_seen.into_iter().all(|seen| seen));
    assert!(hidden_busy > 100 && pointer_clear_busy > 100);
}

#[test]
fn all_3840_original_known_move_getters_use_raw_egg_species_and_only_four_current_moves() {
    let mut csv = Csv::open("known-moves.csv");
    let template = Mon::new(firered_data::Pokedex::shared(), "PIKACHU", 10, &[]);
    let mut rows = 0usize;
    let mut layouts = [false; 24];
    let mut slots = [false; 4];
    let mut masks = [false; 5];
    let mut bad_header_providers = 0usize;
    let mut ignored_fifth_move_probes = 0usize;
    while let Some(line) = csv.next() {
        let row: Vec<_> = line.split(',').collect();
        let mut mon = template.clone();
        mon.species = if n(&csv.header, &row, "species") == 0 {
            "NONE"
        } else {
            "PIKACHU"
        }
        .to_owned();
        mon.is_egg = n(&csv.header, &row, "egg") != 0;
        mon.is_bad_egg = n(&csv.header, &row, "bad_header") != 0;
        mon.personality = n(&csv.header, &row, "layout") as u32;
        mon.moves = (0..4)
            .map(|slot| {
                let id = n(&csv.header, &row, &format!("move{slot}"));
                let name = match id {
                    0 => "NONE",
                    57 => "SURF",
                    291 => "DIVE",
                    70 => "STRENGTH",
                    _ => panic!("original fixture move {id}"),
                };
                (name.to_owned(), 0)
            })
            .collect();
        // HP and remaining PP are independent of the original secure move
        // slots. The host C row uses valid checksums for all 24 layouts.
        mon.hp = 0;
        let expected = n(&csv.header, &row, "result") as u8;
        assert_eq!(known_move_flags(&mon), expected, "original row {row:?}");
        assert_eq!(
            text(&csv.header, &row, "before_hash"),
            text(&csv.header, &row, "after_hash"),
            "original getter mutates valid payload: {row:?}"
        );
        if mon.is_bad_egg && !mon.is_egg && expected != 0 {
            bad_header_providers += 1;
        }
        if n(&csv.header, &row, "mask") == 0 {
            // Mon's extensible fifth entry/history have no counterpart in the
            // source's four secure move slots; retain the C four-slot golden.
            mon.moves.push(("SURF".to_owned(), 1));
            mon.known_moves = vec!["SURF".to_owned(), "DIVE".to_owned()];
            assert_eq!(known_move_flags(&mon), expected, "fifth/history: {row:?}");
            ignored_fifth_move_probes += 1;
        }
        layouts[n(&csv.header, &row, "layout") as usize] = true;
        slots[n(&csv.header, &row, "move_slot") as usize] = true;
        masks[n(&csv.header, &row, "mask") as usize] = true;
        rows += 1;
    }
    assert_eq!(
        (rows, ignored_fifth_move_probes, bad_header_providers),
        (3840, 768, 288)
    );
    assert!(layouts.into_iter().all(|seen| seen));
    assert!(slots.into_iter().all(|seen| seen));
    assert!(masks.into_iter().all(|seen| seen));
}

#[test]
fn original_destroy_frees_identity_matrix_but_keeps_outer_pointer_and_scale_history() {
    let mut csv = Csv::open("affine-destroy.csv");
    let mut affine = ReleaseAffine::new(true);
    let mut rows = 0usize;
    let mut owners = [false; 3];
    while let Some(line) = csv.next() {
        let row: Vec<_> = line.split(',').collect();
        let phase = text(&csv.header, &row, "phase");
        match phase {
            "before_destroy" => {
                affine = ReleaseAffine::new(true);
                for _ in 0..122 {
                    affine.try_hide();
                    affine.animate();
                }
            }
            "after_destroy" => affine.destroy(),
            _ => panic!("unknown original destroy phase {phase}"),
        }
        for (name, actual) in [
            ("pointer_set", i64::from(affine.pointer_set)),
            (
                "pointee_present",
                i64::from(affine.pointer_set && affine.present),
            ),
            ("invisible", i64::from(affine.invisible)),
            ("ended", i64::from(affine.ended)),
            ("scale_x", i64::from(affine.x_scale)),
            ("pa", i64::from(affine.pa)),
            ("pd", i64::from(affine.pd)),
            ("matrix", i64::from(affine.matrix)),
            ("allocation_bitmap", i64::from(affine.allocation_bitmap)),
        ] {
            assert_eq!(actual, n(&csv.header, &row, name), "{name}: {row:?}");
        }
        owners[match n(&csv.header, &row, "owner") {
            -1 => 0,
            0 => 1,
            6 => 2,
            owner => panic!("owner {owner}"),
        }] = true;
        rows += 1;
    }
    assert_eq!(rows, 6);
    assert!(owners.into_iter().all(|seen| seen));
}

fn compare_retained_check(check: &ReleaseCheck, header: &[String], row: &[&str]) {
    let (box_id, pos) = check.origin.coordinates();
    for (name, actual) in [
        ("release_box", i64::from(box_id)),
        ("release_pos", i64::from(pos)),
        ("surf", i64::from(check.is_surf)),
        ("dive", i64::from(check.is_dive)),
        ("resolved", i64::from(check.resolved)),
        ("status", i64::from(check.status)),
        ("scan_state", i64::from(check.state)),
        ("scan_box", i64::from(check.box_id)),
        ("scan_pos", i64::from(check.pos)),
    ] {
        assert_eq!(actual, n(header, row, name), "{name}: {row:?}");
    }
}

#[test]
fn all_208_original_continuous_scans_keep_27560_rows_of_history_across_cancel_and_reinitialize() {
    let mut csv = Csv::open("continuity.csv");
    let mut current_sequence = -1;
    let mut check = ReleaseCheck::new(0, ReleaseOrigin::Held);
    let mut required = 0u8;
    let mut sequences = 0usize;
    let mut rows = 0usize;
    let mut cancels = 0usize;
    let mut transitions = [[false; 4]; 4];
    let mut first_required = 0usize;
    while let Some(line) = csv.next() {
        let row: Vec<_> = line.split(',').collect();
        let sequence = n(&csv.header, &row, "sequence");
        let selected = origin(n(&csv.header, &row, "owner"));
        let phase = text(&csv.header, &row, "phase");
        if sequence != current_sequence {
            assert_eq!(sequence as usize, sequences);
            assert_eq!(phase, "first_init");
            check = ReleaseCheck::new(0, selected);
            check.status = 7;
            check.box_id = 5;
            check.pos = 17;
            current_sequence = sequence;
            sequences += 1;
        }
        match phase {
            "first_init" | "next_init" => {
                required = n(&csv.header, &row, "required") as u8;
                check.initialize(required, selected);
                if phase == "first_init" {
                    first_required = required as usize;
                } else {
                    transitions[first_required][required as usize] = true;
                }
                assert_eq!(n(&csv.header, &row, "result"), 99);
            }
            "first_call" | "next_call" => {
                let mut party = [0u8; 6];
                if let ReleaseOrigin::Party(slot) = selected {
                    party[slot as usize] = required;
                }
                let result = check.run(party, |box_id, pos| {
                    if selected == ReleaseOrigin::Box(box_id, pos) {
                        required
                    } else {
                        0
                    }
                });
                assert_eq!(i64::from(result), n(&csv.header, &row, "result"), "{row:?}");
            }
            "cancel" => {
                // This row executes the unchanged C task's silent B branch.
                // ReleaseCheck receives no initialize/run operation on cancel;
                // whole-task routing is verified separately by its owner.
                assert_eq!(n(&csv.header, &row, "release_task"), 0);
                assert_eq!(n(&csv.header, &row, "result"), 99);
                cancels += 1;
            }
            _ => panic!("unknown original continuous phase {phase}"),
        }
        compare_retained_check(&check, &csv.header, &row);
        rows += 1;
    }
    assert_eq!((sequences, rows, cancels), (208, 27560, 208));
    assert!(transitions.into_iter().flatten().all(|seen| seen));
}

#[test]
fn all_2556_original_hp_provider_scans_keep_fainted_providers_valid_at_all_426_physical_slots() {
    let mut csv = Csv::open("provider-hp.csv");
    let mut seen = [0usize; 426];
    let mut rows = 0usize;
    let mut fainted_party = 0usize;
    while let Some(line) = csv.next() {
        let row: Vec<_> = line.split(',').collect();
        let provider = n(&csv.header, &row, "provider") as usize;
        let required = n(&csv.header, &row, "required") as u8;
        let mut check = ReleaseCheck::new(0, ReleaseOrigin::Held);
        check.status = 7;
        check.box_id = 5;
        check.pos = 17;
        check.initialize(required, ReleaseOrigin::Held);
        let mut party = [0u8; 6];
        if provider < 6 {
            party[provider] = required;
        }
        let mut calls = 0usize;
        let result = loop {
            let result = check.run(party, |box_id, pos| {
                if 6 + usize::from(box_id) * 30 + usize::from(pos) == provider {
                    required
                } else {
                    0
                }
            });
            calls += 1;
            assert!(calls < 100);
            if result != UNDETERMINED {
                break result;
            }
        };
        assert_eq!(calls as i64, n(&csv.header, &row, "calls"), "{row:?}");
        assert_eq!(i64::from(result), n(&csv.header, &row, "result"), "{row:?}");
        for (name, actual) in [
            ("status", i64::from(check.status)),
            ("resolved", i64::from(check.resolved)),
            ("scan_state", i64::from(check.state)),
            ("scan_box", i64::from(check.box_id)),
            ("scan_pos", i64::from(check.pos)),
            ("surf", i64::from(check.is_surf)),
            ("dive", i64::from(check.is_dive)),
        ] {
            assert_eq!(actual, n(&csv.header, &row, name), "{name}: {row:?}");
        }
        if provider < 6 && n(&csv.header, &row, "hp") == 0 {
            fainted_party += 1;
        }
        seen[provider] += 1;
        rows += 1;
    }
    assert_eq!((rows, fainted_party), (2556, 18));
    assert_eq!(seen, [6; 426]);
}
