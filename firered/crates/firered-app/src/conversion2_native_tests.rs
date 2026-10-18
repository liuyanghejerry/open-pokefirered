//! Independent literal-C outputs. These tests compare the selector and RNG,
//! not unrepresented script registers or an entire original battle loop.
use super::*;
use firered_data::encounters::EncounterRng;
use serde_json::Value;
use std::collections::BTreeSet;

const STRICT: &str =
    include_str!("../../../assets/recreation-battle-pp/action-finished-native/trace-strict.jsonl");
const ADDRESS: &str =
    include_str!("../../../assets/recreation-battle-pp/action-finished-native/trace-address.jsonl");

fn number(row: &Value, key: &str) -> u64 {
    row[key].as_u64().unwrap()
}

fn check(trace: &str, expected_gaps: usize) {
    let (mut count, mut gaps, mut zero_draw) = (0, 0, 0);
    let mut actors = BTreeSet::new();
    let mut fallback = BTreeSet::new();
    for line in trace.lines() {
        let row: Value = serde_json::from_str(line).unwrap();
        let Some(landed) = row["last_move"].as_u64() else {
            continue;
        };
        count += 1;
        if row["domain_gap"] == true {
            gaps += 1;
            continue;
        }
        actors.insert(number(&row, "actor"));
        let input = Input {
            last_landed: match landed {
                0 => LastLanded::None,
                65535 => LastLanded::Unavailable,
                _ => LastLanded::Move {
                    two_turn: row["source_is_two_turns"].as_bool().unwrap(),
                },
            },
            last_hit_by_type: number(&row, "last_type") as u16,
            source_multiple_turns: number(&row, "source_status") & 4096 != 0,
            types: [
                row["owned_before"][0].as_u64().unwrap() as u8,
                row["owned_before"][1].as_u64().unwrap() as u8,
            ],
        };
        let mut rng = EncounterRng::from_native_state(number(&row, "seed") as u32);
        let mut random16 = Vec::new();
        let result = resolve(input, || {
            let v = rng.next(65536) as u16;
            random16.push(v);
            v
        });
        let context = format!(
            "{} actor{} seed{} move{} type{}",
            row["suite"], row["actor"], row["seed"], landed, row["last_type"]
        );
        let after = [
            row["types_after"][0].as_u64().unwrap() as u8,
            row["types_after"][1].as_u64().unwrap() as u8,
        ];
        match row["pc"].as_str().unwrap() {
            "entry+5" => {
                assert_eq!(result, Some(after[0]), "{context}");
                assert_eq!(after[0], after[1], "{context}");
            }
            "failure" => {
                assert_eq!(result, None, "{context}");
                assert_eq!(after, input.types, "{context}");
            }
            other => panic!("incomplete original outcome {other}: {context}"),
        }
        assert_eq!(rng.calls(), number(&row, "rng_calls"), "{context}");
        assert_eq!(rng.state(), number(&row, "rng_state") as u32, "{context}");
        let expected: Vec<u16> = row["random16"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_u64().unwrap() as u16)
            .collect();
        assert_eq!(random16, expected, "{context}");
        if rng.calls() == 0 {
            zero_draw += 1;
        }
        if row["accepted_rows"] == 1000 {
            fallback.insert(row["pc"].as_str().unwrap().to_owned());
        }
    }
    assert_eq!(count, 5276);
    assert_eq!(gaps, expected_gaps);
    assert_eq!(zero_draw, 48);
    assert_eq!(actors, BTreeSet::from([0, 1, 2, 3]));
    assert_eq!(
        fallback,
        BTreeSet::from(["entry+5".to_owned(), "failure".to_owned()])
    );
}

#[test]
fn literal_rom_table_and_adjacent_bytes_are_preserved() {
    assert_eq!(&ROM_TABLE_AND_NEXT[..], include_bytes!("../../../assets/recreation-battle-pp/action-finished-native/type-effectiveness-and-next.bin"));
    assert_eq!(TABLE_BYTES, 336);
    assert_eq!(&ROM_TABLE_AND_NEXT[336..], &[200, 201, 204]);
}

#[test]
fn all_4548_defined_original_c_selections_and_complete_random_streams() {
    check(STRICT, 728);
}

#[test]
fn all_5276_original_c_rom_address_selections_and_complete_random_streams() {
    check(ADDRESS, 0);
}

#[test]
fn two_turn_qualification_matches_all_355_original_move_effects() {
    let dex = firered_data::Pokedex::load();
    let mut moves = BTreeSet::new();
    for line in ADDRESS.lines() {
        let row: Value = serde_json::from_str(line).unwrap();
        if row["suite"] != "eligibility-all-original-move-effects" {
            continue;
        }
        let id = number(&row, "last_move") as u32;
        let actual = dex.move_by_id(id).is_some_and(|m| is_two_turn(&m.effect));
        assert_eq!(
            actual,
            row["source_is_two_turns"].as_bool().unwrap(),
            "native move {id}"
        );
        moves.insert(id);
    }
    assert_eq!(moves, (0..355).collect());
}
