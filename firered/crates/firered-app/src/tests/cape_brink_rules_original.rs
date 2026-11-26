//! Actual original C eligibility/stamp output drives the production pure rules.
//! Source: oracle/eligibility-original-001, 1531 cases /1657 function calls.
//! The original includes CalculatePlayerPartyCount in GetLeadMonIndex. These
//! comparisons cover its lead-selection consequences; the pure API does not
//! expose the global count or original GetMonData/FlagSet call ordering.
//!
//! STR_VAR2 compares only its EOS-delimited value. The Game represents text
//! without the native32-byte stale tail. No whole-buffer/Mon/PP/UI/timing claim.
use super::*;
use std::collections::BTreeSet;

const ORIGINAL: &str = include_str!("../../../../../assets/recreation-cape-brink/oracle/eligibility-original-001/trace.jsonl");

#[derive(serde::Deserialize)]
struct NativeMon {
    species: u16,
    egg: u8,
    friendship: u8,
    hp: u16,
    moves: [u16; 4],
}
#[derive(serde::Deserialize)]
struct Row {
    case: String,
    operation: String,
    #[serde(rename = "return")]
    returned: u16,
    party_count: u8,
    vars_before: [u16; 4],
    vars_after: [u16; 4],
    family_flags_before: u8,
    family_flags_after: u8,
    native_all_flag_before: u8,
    native_all_flag_after: u8,
    #[serde(rename = "FlagSet_calls")]
    flag_set_calls: u8,
    new_family_stamps: u8,
    #[serde(rename = "STR_VAR2_before")]
    string_before: Vec<u8>,
    #[serde(rename = "STR_VAR2_after")]
    string_after: Vec<u8>,
    party_unchanged: bool,
    party: Vec<NativeMon>,
    ordered_leaf_calls: Vec<String>,
}

#[derive(Debug)]
struct Context {
    // Original array order is [8005,8006,8007,RESULT]. This is only the
    // documented pure-result-to-field-service adapter, not another rule model.
    vars: [u16; 4],
    learned: [bool; 3],
    native_all_flag: u8,
    string_prefix: Vec<u8>,
}
fn mask(flags: [bool; 3]) -> u8 {
    flags.iter().enumerate().fold(0, |bits, (i, &value)| bits | (u8::from(value) << i))
}
fn prefix(bytes: &[u8]) -> Vec<u8> {
    bytes.iter().copied().take_while(|&byte| byte != 255).collect()
}
fn context(row: &Row) -> Context {
    Context {
        vars: row.vars_before,
        learned: std::array::from_fn(|bit| row.family_flags_before & (1 << bit) != 0),
        native_all_flag: row.native_all_flag_before,
        string_prefix: prefix(&row.string_before),
    }
}
fn native_move_name(name: &str) -> Vec<u8> {
    // Frozen original charmap.txt: space00 and A..Z BB..D4. The pure
    // function uses canonical move names; its underscores name native spaces.
    name.bytes().map(|byte| match byte {
        b'_' => 0,
        b'A'..=b'Z' => 0xBB + (byte - b'A'),
        _ => panic!("unexpected move-name character {byte}"),
    }).collect()
}
fn native_family_flag(name: &str) -> u16 {
    // Original include/constants/flags.h, also frozen in constants.inc.
    match name {
        "FLAG_TUTOR_FRENZY_PLANT" => 734,
        "FLAG_TUTOR_BLAST_BURN" => 735,
        "FLAG_TUTOR_HYDRO_CANNON" => 736,
        _ => panic!("unknown family flag {name}"),
    }
}

#[test]
fn cape_rules_match_all_1657_original_C_calls_and_partial_field_writes() {
    let rows: Vec<Row> = ORIGINAL.lines().filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).expect("frozen original C JSONL"))
        .collect();
    assert_eq!(rows.len(), 1657);
    let mut cases = BTreeSet::new();
    let mut previous_case = "";
    let mut state = context(&rows[0]);
    let (mut eligible, mut lead_calls, mut stamp_calls) = (0, 0, 0);
    let (mut family_writes, mut successes, mut fainted_selected) = (0, 0, 0);
    for row in &rows {
        let label = format!("{} / {}", row.case, row.operation);
        cases.insert(row.case.as_str());
        if row.case != previous_case {
            state = context(row);
            previous_case = &row.case;
        }
        assert_eq!(state.vars, row.vars_before, "{label}: retained vars before");
        assert_eq!(mask(state.learned), row.family_flags_before, "{label}: retained family flags before");
        assert_eq!(state.native_all_flag, row.native_all_flag_before, "{label}: native737 before");
        assert_eq!(state.string_prefix, prefix(&row.string_before), "{label}: retained STR_VAR2 prefix before");
        let party: Vec<Candidate> = row.party.iter().map(|mon| Candidate {
            species: mon.species, is_egg: mon.egg != 0,
            friendship: mon.friendship, moves: mon.moves,
        }).collect();
        assert_eq!(party.len(), 6);
        let original_party = party.clone();
        let before_mask = mask(state.learned);
        let got_return = match row.operation.as_str() {
            "lead" => {
                lead_calls += 1;
                // Count is observable only in C. The native lead profiles,
                // including a leadingNONE and a first non-Egg in slot5,
                // exercise count-stop consequences without inventing a count.
                assert!(row.party_count <= 6, "{label}: native count");
                assert_eq!(row.flag_set_calls, 0);
                u16::from(lead_index(&party))
            }
            "eligible" => {
                eligible += 1;
                assert!(row.party_count <= 6, "{label}: native count");
                let answer = eligibility(&party, state.learned);
                assert_eq!(u16::from(lead_index(&party)), row.vars_after[2], "{label}: native lead function");
                state.vars[2] = u16::from(answer.lead);
                let copied = row.ordered_leaf_calls.iter().any(|call| call.starts_with("StringCopyNativeMoveName:"));
                assert_eq!(answer.family.is_some(), copied, "{label}: family write presence, even if value was already equal");
                assert_eq!(answer.moves_known.is_some(), row.returned != 0, "{label}: 8006 write presence");
                if let Some(family) = answer.family {
                    family_writes += 1;
                    let flag = native_family_flag(family.flag());
                    let native_flag = row.ordered_leaf_calls.iter()
                        .find_map(|call| call.strip_prefix("FlagGet:"))
                        .map(|call| call.split(':').next().unwrap().parse::<u16>().unwrap());
                    assert_eq!(native_flag, Some(flag), "{label}: family flag symbol");
                    assert_eq!(family.index(), usize::from(flag - 734), "{label}: original family order");
                    assert_eq!(family.tutor(), row.vars_after[0], "{label}: tutor index");
                    state.vars[0] = family.tutor();
                    state.string_prefix = native_move_name(family.move_name());
                }
                if let Some(count) = answer.moves_known {
                    state.vars[1] = u16::from(count);
                    successes += 1;
                    if row.party[usize::from(answer.lead)].hp == 0 { fainted_selected += 1; }
                }
                assert_eq!(row.flag_set_calls, 0, "{label}: original eligibility never stamps");
                u16::from(answer.accepted())
            }
            "stamp-first" | "stamp-repeat" | "explicit-controlled-lesson-success-stamp" => {
                stamp_calls += 1;
                // Native repeats call FlagSet again; the pure API exposes
                // resulting flag state, not that leaf call count. Do not
                // infer UI lesson success from this explicitly controlled call.
                assert_eq!(row.flag_set_calls, 1, "{label}: frozen C stamp trace");
                u16::from(stamp(state.vars[0], &mut state.learned))
            }
            operation => panic!("unknown original operation {operation}"),
        };
        assert_eq!(got_return, row.returned, "{label}: actual C return");
        assert_eq!(state.vars, row.vars_after, "{label}: all8005/6/7/RESULT writes and preservation");
        assert_eq!(mask(state.learned), row.family_flags_after, "{label}: all family flag side effects");
        assert_eq!((mask(state.learned) & !before_mask).count_ones(), u32::from(row.new_family_stamps), "{label}: newly set family flags");
        assert_eq!(state.native_all_flag, row.native_all_flag_after, "{label}: script-owned737 not stamped here");
        assert_eq!(state.string_prefix, prefix(&row.string_after), "{label}: EOS-delimited native move name/preserved value");
        assert_eq!(party, original_party, "{label}: pure candidate input immutable");
        assert!(row.party_unchanged, "{label}: frozen original party witness");
    }
    assert_eq!(cases.len(), 1531);
    assert_eq!((eligible, lead_calls, stamp_calls), (1422, 8, 227));
    assert_eq!((family_writes, successes), (396, 201));
    assert!(fainted_selected > 0, "native fainted first non-Egg remains eligible");
}
