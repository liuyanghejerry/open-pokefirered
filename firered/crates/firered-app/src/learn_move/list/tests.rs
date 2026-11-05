use super::*;

#[test]
fn relearner_list_input_matches_original_c_at_every_scroll_and_row() {
    let expected: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/relearner_list/input.json"
    ))
    .unwrap();
    const KEYS: [u16; 25] = [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 32, 64, 128, 256, 512, 192, 768,
        1023,
    ];
    for fixture in expected.as_array().unwrap() {
        let total = fixture["total"].as_u64().unwrap() as u16;
        let max = total.min(VISIBLE_ROWS);
        let (mut hash, mut count) = (2166136261u32, 0u64);
        for scroll in 0..=total - max {
            for row in 0..max {
                for new in KEYS {
                    for repeat in 0..16 {
                        let mut position = BagPosition { scroll, row };
                        let result = input(&mut position, usize::from(total - 1), new, repeat << 4);
                        let absolute = position.scroll + position.row;
                        let index = if absolute == total - 1 { 254 } else { absolute };
                        let (state, text, move_var) = match result.choice {
                            Some(Choice::Move(row)) => (8, 1, row as u16),
                            Some(Choice::GiveUp) => (12, 2, 255),
                            None => (4, 0, 255),
                        };
                        for value in [
                            scroll,
                            row,
                            new,
                            repeat << 4,
                            position.scroll,
                            position.row,
                            index,
                            state,
                            u16::from(result.moved || result.choice.is_some()),
                            u16::from(result.moved),
                            1,
                            u16::from(total <= 6),
                            text,
                            move_var,
                        ] {
                            for byte in value.to_le_bytes() {
                                hash = (hash ^ u32::from(byte)).wrapping_mul(16777619);
                            }
                        }
                        count += 1;
                    }
                }
            }
        }
        assert_eq!(count, fixture["cases"].as_u64().unwrap());
        assert_eq!(
            format!("{hash:08x}"),
            fixture["fnv1a32"].as_str().unwrap(),
            "{total} rows"
        );
    }
}
