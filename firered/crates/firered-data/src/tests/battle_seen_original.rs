use super::*;

#[test]
fn original_complete_intro_function_matches_all_flag_classes_sides_counts_and_busy_gates() {
    // Expected rows are actual unchanged original C, not this predicate's output.
    // Every other ordered original operation remains in JSONL for full-host QA.
    let raw = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../assets/recreation-navel-rock/drafts/opening-seen-correction-next-001/opening-seen-original-003/expected.jsonl"
    ));
    let mut rows = 0;
    let mut classes = std::collections::BTreeSet::new();
    for line in raw.lines() {
        let row: serde_json::Value = serde_json::from_str(line).unwrap();
        let flags = u32::try_from(row["flags"].as_u64().unwrap()).unwrap();
        let busy = u32::try_from(row["busy_in"].as_u64().unwrap()).unwrap();
        let count = u8::try_from(row["count"].as_u64().unwrap()).unwrap();
        let expected: Vec<u8> = row["ops"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|op| op[0] == "set-seen")
            .map(|op| u8::try_from(op[1].as_u64().unwrap()).unwrap())
            .collect();
        let actual: Vec<u8> = (0..count)
            .filter(|battler| intro_draw_sets_seen(flags, battler & 1, busy))
            .collect();
        assert_eq!(actual, expected, "original row{} flags{flags:#010x} busy{busy}", row["case"]);
        assert_eq!(actual.len() as u64, row["seen_count"].as_u64().unwrap());
        classes.insert(row["combination"].as_u64().unwrap());
        rows += 1;
    }
    assert_eq!(rows, 14848);
    assert_eq!(classes.len(), 128);
}
