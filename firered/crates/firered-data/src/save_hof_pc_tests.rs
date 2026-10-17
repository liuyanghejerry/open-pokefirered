fn complete_hof_save() -> SaveState {
    use crate::hall_of_fame::{HallOfFameMon, HallOfFameTeam};
    let mut state = sample_state();
    let mut team = HallOfFameTeam::default();
    team.mons[0] = HallOfFameMon {
        species: 6,
        ot_id: 0xfedc_ba98,
        personality: 0x7654_3210,
        level: 100,
        // Exact source bytes, including controls and bytes after an EOS.
        nickname: [0xfc, 0x15, 0x01, 0x02, 0xff, 0x00, 0x80, 0xfe, 0xfc, 0x16],
    };
    team.mons[1] = HallOfFameMon {
        species: 412,
        ot_id: 0x1234_5678,
        personality: 0x89ab_cdef,
        level: 5,
        nickname: [0xbf, 0xc1, 0xc1, 0xff, 0, 0, 0, 0, 0, 0],
    };
    state.hall_of_fame = vec![
        vec![("BULBASAUR".into(), 25)],
        vec![("CHARIZARD".into(), 100), ("EGG".into(), 5)],
    ];
    state.hall_of_fame_records = vec![None, Some(team)];
    state.game_stats = vec![("GAME_STAT_ENTERED_HOF".into(), 73)];
    state
}

#[test]
fn hof_pc_save_keeps_every_valid_identity_byte_and_legacy_unknown_slot() {
    let state = complete_hof_save();
    let json = state.to_json();
    assert_eq!(SaveState::from_json(&json).unwrap(), state);
    let direct: SaveState = serde_json::from_str(&json).unwrap();
    assert_eq!(direct, state, "the serde entry point has the same boundary");
    assert_eq!(
        direct.hall_of_fame_records[1].unwrap().to_native_bytes(),
        state.hall_of_fame_records[1].unwrap().to_native_bytes()
    );
}

#[test]
fn hof_pc_bad_typed_components_do_not_invalidate_normal_continue_fields() {
    let state = complete_hof_save();
    let valid = serde_json::to_value(&state).unwrap();
    let bad_values = [
        serde_json::json!(null),
        serde_json::json!(true),
        serde_json::json!(17),
        serde_json::json!("damaged bank"),
        serde_json::json!({"unexpected": "object"}),
        serde_json::json!([17]),
        serde_json::json!([{}]),
    ];
    for field in ["hall_of_fame", "hall_of_fame_records"] {
        for bad in &bad_values {
            let mut value = valid.clone();
            value[field] = bad.clone();
            let mut expected = state.clone();
            if field == "hall_of_fame" {
                expected.hall_of_fame.clear();
            } else {
                expected.hall_of_fame_records.clear();
            }
            assert_eq!(
                SaveState::from_json(&value.to_string()).unwrap(),
                expected,
                "only the malformed {field} is unavailable: {bad}"
            );
            assert_eq!(
                serde_json::from_value::<SaveState>(value.clone()).unwrap(),
                expected
            );
            assert_eq!(
                value[field], *bad,
                "parsing does not mutate the persisted input"
            );
        }
    }
    let mut value = valid;
    value["hall_of_fame"] = serde_json::json!([[["CHARIZARD", 256]]]);
    value["hall_of_fame_records"][1]["mons"][0]["ot_id"] = serde_json::json!(-1);
    let mut expected = state;
    expected.hall_of_fame.clear();
    expected.hall_of_fame_records.clear();
    assert_eq!(SaveState::from_json(&value.to_string()).unwrap(), expected);
}

#[test]
fn hof_pc_bank_fallback_does_not_relax_other_save_components_or_json_syntax() {
    let mut value = serde_json::to_value(complete_hof_save()).unwrap();
    value["hall_of_fame"] = serde_json::json!(false);
    value["hall_of_fame_records"] = serde_json::json!({"bad": true});
    assert!(SaveState::from_json(&value.to_string()).is_ok());
    for (field, bad) in [
        ("money", serde_json::json!("3000")),
        ("player_name", serde_json::json!(7)),
        ("party", serde_json::json!({})),
        ("continue_game_warp_status", serde_json::json!(1)),
        ("pc_current_box", serde_json::json!(14)),
        ("last_heal_warp", serde_json::json!([3, 0, 255])),
    ] {
        let mut bad_save = value.clone();
        bad_save[field] = bad;
        assert!(
            SaveState::from_json(&bad_save.to_string()).is_err(),
            "non-HOF field {field} remains strict"
        );
    }
    let mut missing_map = value.clone();
    missing_map.as_object_mut().unwrap().remove("map");
    assert!(SaveState::from_json(&missing_map.to_string()).is_err());
    let truncated = value.to_string();
    assert!(SaveState::from_json(&truncated[..truncated.len() - 1]).is_err());
    assert!(SaveState::from_json("null").is_err());
}

#[test]
fn hof_pc_missing_components_keep_legacy_defaults_and_unbounded_history() {
    let state = complete_hof_save();
    let mut value = serde_json::to_value(&state).unwrap();
    value.as_object_mut().unwrap().remove("hall_of_fame");
    value
        .as_object_mut()
        .unwrap()
        .remove("hall_of_fame_records");
    let loaded = SaveState::from_json(&value.to_string()).unwrap();
    let mut expected = state;
    expected.hall_of_fame.clear();
    expected.hall_of_fame_records.clear();
    assert_eq!(loaded, expected);
    let history: Vec<Vec<(String, u8)>> = (0..61).map(|i| vec![("CHARMANDER".into(), i)]).collect();
    value["hall_of_fame"] = serde_json::to_value(&history).unwrap();
    let loaded = SaveState::from_json(&value.to_string()).unwrap();
    expected.hall_of_fame = history;
    assert_eq!(
        loaded, expected,
        "Continue neither truncates nor invents full identities"
    );
    assert!(serde_json::to_value(&loaded)
        .unwrap()
        .get("hall_of_fame_records")
        .is_none());
}
