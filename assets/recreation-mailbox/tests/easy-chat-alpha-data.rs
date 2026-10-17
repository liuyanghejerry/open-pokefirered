#[test]
fn alphabetical_lists_all216_and27_raw_tables_replay_original_c() {
    use std::io::BufRead;
    let db = WordDb::shared();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../assets/recreation-mailbox/oracle/easy-chat-alpha-original-001/run-1.jsonl");
    let file = std::fs::File::open(path).unwrap();
    let mut counts = [0, 0];
    for line in std::io::BufReader::new(file).lines() {
        let line = line.unwrap();
        if !line.starts_with("{\"kind\":\"raw_letter_table\"")
            && !line.starts_with("{\"kind\":\"alpha_list\"")
        {
            continue;
        }
        let row: serde_json::Value = serde_json::from_str(&line).unwrap();
        let letter = row["letter"].as_u64().unwrap() as usize;
        let ids: Vec<u16> = serde_json::from_value(row["ids"].clone()).unwrap();
        if row["kind"] == "raw_letter_table" {
            assert_eq!(db.alphabet[letter], ids, "letter{letter}");
            counts[0] += 1;
        } else {
            let config = row["config"].as_u64().unwrap();
            let groups = db.display_groups(config & 1 != 0, config & 2 != 0, config & 4 != 0);
            assert_eq!(
                db.alphabetical_words(letter, &groups, |_| config & 1 != 0),
                ids,
                "config{config} letter{letter}"
            );
            counts[1] += 1;
        }
    }
    assert_eq!(counts, [27, 216]);
    assert_eq!(alphabet_keyboard().max_column_by_row, [6, 5, 6, 6]);
    assert_eq!(mode_window().len(), 64 * 128 * 4);
    assert_eq!(button_window().len(), 64 * 64 * 4);
}
