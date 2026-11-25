// Original behavior regressions: child of firered_data::hidden_items. Expected output is actual
// original C (plain twice + ASan/UBSan twice), never candidate Rust output.
use super::*;
use std::cell::{Cell, RefCell};

#[test]
fn renewable_original_all_420_table_bytes_match_unique_rom_table() {
    let mut bytes = Vec::new();
    for row in RENEWABLE_MAPS {
        bytes.extend_from_slice(&[row.map_group as u8, row.map_num as u8, 0, 0]);
        bytes.extend_from_slice(&row.rare);
        bytes.extend_from_slice(&row.uncommon);
        bytes.extend_from_slice(&row.common);
    }
    assert_eq!(bytes.len(), 420);
    assert_eq!(bytes.as_slice(), include_bytes!("../../../../../assets/recreation-navel-rock/drafts/renewable-hidden-next-001/native-table.bin").as_slice());
}

#[test]
fn renewable_original_replay_all_38_cases_full_flags_rng_and_ordered_ops() {
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../assets/recreation-navel-rock/drafts/renewable-hidden-next-001/cases.json")).unwrap();
    let expected: Vec<serde_json::Value> = include_str!("../../../../../assets/recreation-navel-rock/drafts/renewable-hidden-next-001/original-c/attempt-002/expected.jsonl")
        .lines().map(|line| serde_json::from_str(line).unwrap()).collect();
    assert_eq!(cases.len(), 38);
    assert_eq!(cases.len(), expected.len());
    for (case, expected) in cases.iter().zip(expected) {
        let counter = Cell::new(case["counter"].as_u64().unwrap() as u16);
        let initial = [case["pattern"].as_u64().unwrap() as u8; crate::quest_log::FLAG_BYTES];
        let mut flags = crate::flags::FlagSet::new();
        flags.restore_native_snapshot(&initial);
        let ops: RefCell<Vec<[u32;3]>> = RefCell::new(Vec::new());
        let mut rng = crate::EncounterRng::from_native_state(case["seed"].as_u64().unwrap() as u32);
        let controls = case["controlled"].as_array();
        let mut draws = 0usize;
        let mut write = |flag:u16, set:bool| {
            if set {flags.set_num(flag);} else {flags.clear_num(flag);}
            ops.borrow_mut().push([if set {1} else {2}, u32::from(flag), 0]);
        };
        match case["action"].as_str().unwrap() {
            "set_all" => set_all(&mut write),
            "increment" => for _ in 0..case["steps"].as_u64().unwrap() {
                let next = increment_step_counter(counter.get());
                if next != counter.get() {
                    counter.set(next);
                    ops.borrow_mut().push([0, 0x4023, u32::from(next)]);
                }
            },
            "regenerate" => {
                try_regenerate(case["group"].as_i64().unwrap() as i8,
                    case["number"].as_i64().unwrap() as i8, counter.get(),
                    || {counter.set(0);ops.borrow_mut().push([0,0x4023,0]);},
                    &mut write,
                    || {
                        let value = if let Some(values) = controls {
                            values[draws].as_u64().unwrap() as u16
                        } else {rng.next(0x1_0000) as u16};
                        draws += 1;
                        ops.borrow_mut().push([3,u32::from(value),0]);
                        value
                    });
            },
            other => panic!("unexpected source case action {other}"),
        }
        let flags_hex: String = flags.native_snapshot().iter().map(|byte| format!("{byte:02x}")).collect();
        let actual = serde_json::json!({"name":case["name"],"counter":counter.get(),
            "rng_state":rng.state(),"draws":draws,"flags":flags_hex,"ops":ops.into_inner()});
        assert_eq!(actual, expected, "original C case {}", case["name"]);
    }
}
