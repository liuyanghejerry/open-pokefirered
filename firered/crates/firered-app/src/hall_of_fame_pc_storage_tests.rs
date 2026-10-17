use super::*;
use serde_json::{json, Value};

#[test]
fn hof_pc_normal_save_preserves_only_persisted_bank_including_corruption_and_absence() {
    let incoming =
        json!({"map":"new", "money":9, "hall_of_fame":["RAM"], "hall_of_fame_records":["RAM"]})
            .to_string();
    for old in [
        json!({"map":"old"}),
        json!({"hall_of_fame":null}),
        json!({"hall_of_fame":"corrupt", "hall_of_fame_records":{"bad":true}}),
        json!({"hall_of_fame":[[["PIKACHU",12]]], "hall_of_fame_records":[null]}),
    ] {
        let saved: Value = serde_json::from_str(
            &regular_save_payload(&incoming, Some(Ok(old.to_string())), false).unwrap(),
        )
        .unwrap();
        assert_eq!(saved["map"], "new");
        assert_eq!(saved["money"], 9);
        for key in ["hall_of_fame", "hall_of_fame_records"] {
            assert_eq!(saved.get(key), old.get(key));
        }
    }
    let fresh: Value =
        serde_json::from_str(&regular_save_payload(&incoming, None, false).unwrap()).unwrap();
    assert!(fresh.get("hall_of_fame").is_none());
    assert!(fresh.get("hall_of_fame_records").is_none());
}

#[test]
fn hof_pc_overwrite_different_file_erases_bank_and_normal_read_failure_is_not_overwritten() {
    let incoming =
        json!({"map":"new", "hall_of_fame":["RAM"], "hall_of_fame_records":["RAM"]}).to_string();
    assert!(regular_save_payload(&incoming, Some(Err("denied".into())), false).is_err());
    assert!(regular_save_payload(&incoming, Some(Ok("broken".into())), false).is_err());
    assert!(regular_save_payload(&incoming, Some(Ok("[]".into())), false).is_err());
    let overwritten: Value = serde_json::from_str(
        &regular_save_payload(&incoming, Some(Err("denied".into())), true).unwrap(),
    )
    .unwrap();
    assert_eq!(overwritten, json!({"map":"new"}));
}

#[test]
fn hof_pc_normal_save_path_core_keeps_bank_and_atomic_failure_keeps_old_bytes() {
    let dir = std::env::temp_dir().join(format!("hof-pc-regular-save-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("save.json");
    let before = r#"{"map":"old","hall_of_fame_records":[null],"hall_of_fame":"bad"}"#;
    write_save_at(&path, before).unwrap();
    write_regular_save_at(&path, r#"{"map":"new","hall_of_fame_records":[]}"#, false).unwrap();
    let after = read_save_at(&path).unwrap().unwrap();
    let value: Value = serde_json::from_str(&after).unwrap();
    assert_eq!(
        value,
        json!({"map":"new", "hall_of_fame_records":[null], "hall_of_fame":"bad"})
    );
    let tmp = dir.join("save.json.tmp");
    std::fs::create_dir(&tmp).unwrap();
    assert!(write_regular_save_at(&path, r#"{"map":"failed"}"#, false).is_err());
    assert_eq!(read_save_at(&path).unwrap().unwrap(), after);
    std::fs::remove_dir_all(dir).unwrap();
}
