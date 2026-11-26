use super::*;

fn private_seed() -> SaveState {
    SaveState::from_json(include_str!("../../../../../assets/recreation-storage-items/runtime/native-002/workflow/actual-start-save.json"))
    .unwrap()
}

#[test]
fn current_box_all_fourteen_ids_preserve_complete_save_json() {
    let mut save = private_seed();
    let before = serde_json::to_value(&save).unwrap();
    for box_id in 0..TOTAL_PC_BOXES as u8 {
        save.pc_current_box = box_id;
        let serialized = save.to_json();
        let loaded = SaveState::from_json(&serialized).unwrap();
        assert_eq!(loaded, save, "whole SaveState including every Mon field");
        let mut expected = before.clone();
        expected["pc_current_box"] = serde_json::json!(box_id);
        assert_eq!(serde_json::to_value(&loaded).unwrap(), expected);
    }
}

#[test]
fn current_box_legacy_schema_defaults_to_first_without_changing_other_fields() {
    let mut value = serde_json::to_value(private_seed()).unwrap();
    value.as_object_mut().unwrap().remove("pc_current_box");
    let loaded = SaveState::from_json(&value.to_string()).unwrap();
    assert_eq!(loaded.pc_current_box, 0);
    let mut upgraded = serde_json::to_value(loaded).unwrap();
    assert_eq!(upgraded.as_object_mut().unwrap().remove("pc_current_box"), Some(serde_json::json!(0)));
    assert_eq!(upgraded, value);
}

#[test]
fn current_box_typed_json_rejects_all_non_native_byte_ids_and_wrong_types() {
    let mut value = serde_json::to_value(private_seed()).unwrap();
    for box_id in 14u16..=255 {
        value["pc_current_box"] = serde_json::json!(box_id);
        assert!(SaveState::from_json(&value.to_string()).is_err(), "{box_id}");
    }
    for invalid in [
        serde_json::json!(-1), serde_json::json!(256), serde_json::json!(3.5),
        serde_json::json!(true), serde_json::json!("3"), serde_json::json!(null),
        serde_json::json!([]), serde_json::json!({}),
    ] {
        value["pc_current_box"] = invalid.clone();
        assert!(SaveState::from_json(&value.to_string()).is_err(), "{invalid}");
    }
}
