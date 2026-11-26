#[test]
fn trainer_card_minigame_records_preserve_native_u16_and_skip_legacy_zero_fields() {
    let mut state = sample_state();
    let legacy = serde_json::to_value(&state).unwrap();
    assert!(legacy.get("berry_picking_best").is_none());
    assert!(legacy.get("pokemon_jump_best").is_none());
    let restored = SaveState::from_json(&legacy.to_string()).unwrap();
    assert_eq!(restored.berry_picking_best, 0);
    assert_eq!(restored.pokemon_jump_best, 0);
    for (picking, jumps) in [(1, 199), (199, 200), (200, 200), (65_535, 65_535)] {
        state.berry_picking_best = picking;
        state.pokemon_jump_best = jumps;
        let restored = SaveState::from_json(&state.to_json()).unwrap();
        assert_eq!(
            (restored.berry_picking_best, restored.pokemon_jump_best),
            (picking, jumps)
        );
        let mut original = legacy.clone();
        original["berry_picking_best"] = serde_json::json!(picking);
        original["pokemon_jump_best"] = serde_json::json!(jumps);
        assert_eq!(serde_json::to_value(restored).unwrap(), original);
    }
}

#[test]
fn trainer_card_minigame_records_reject_present_invalid_values_without_weakening_other_save_fields()
{
    let original = serde_json::to_value(sample_state()).unwrap();
    for key in ["berry_picking_best", "pokemon_jump_best"] {
        for invalid in [
            serde_json::json!(-1),
            serde_json::json!(65_536),
            serde_json::json!(null),
            serde_json::json!("200"),
            serde_json::json!([]),
        ] {
            let mut value = original.clone();
            value[key] = invalid;
            assert!(SaveState::from_json(&value.to_string()).is_err(), "{key}");
        }
    }
    let mut value = original;
    value["berry_picking_best"] = serde_json::json!(200);
    value["pokemon_jump_best"] = serde_json::json!(200);
    value["trainer_id"] = serde_json::json!("bad");
    assert!(SaveState::from_json(&value.to_string()).is_err());
}
