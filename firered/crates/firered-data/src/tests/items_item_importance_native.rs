//! Catalogue import regression, independent of the quantity renderer.
//!
//! The frozen draft was captured before the production import. Its 375
//! importance bytes were checked against all 375 retail 44-byte Item records
//! and the original source table. The candidate catalogue retains every old
//! field, so removing only `importance` exposes the complete pre-import data.
//! No ROM file, temporary reference checkout, or production getter supplies
//! expected importance values to these tests.

use super::{ItemData, ItemDb, ITEMS_JSON};
use serde_json::{json, Value};

const IMPORTANCE: &[u8] = include_bytes!("../../../../../assets/recreation-mailbox/drafts/bag-quantity-001/importance.bin");
const RETAIL_RECORDS: &[u8] =
    include_bytes!("../../../../../assets/recreation-mailbox/drafts/bag-quantity-001/gitems-retail-records.bin");
const IDENTITIES: &str = include_str!("../../../../../assets/recreation-mailbox/drafts/bag-quantity-001/items-importance.json");
const PRE_IMPORT_METADATA: &str =
    include_str!("../../../../../assets/recreation-mailbox/drafts/bag-quantity-001/items.with-importance.json");
const CAPTURE_MANIFEST: &str = include_str!("../../../../../assets/recreation-mailbox/drafts/bag-quantity-001/manifest.json");
const SOURCE_PROOF: &str = include_str!("../../../../../assets/recreation-mailbox/drafts/bag-quantity-001/source-proof.json");

fn rows(text: &str) -> Vec<Value> {
    serde_json::from_str(text).expect("frozen catalogue/provenance JSON")
}

fn native_pocket(pocket: u8) -> &'static str {
    match pocket {
        1 => "ITEMS",
        2 => "KEY_ITEMS",
        3 => "POKE_BALLS",
        4 => "TM_CASE",
        5 => "BERRY_POUCH",
        _ => panic!("unexpected pocket in frozen original Item record: {pocket}"),
    }
}

/// Compare every deserialized field, including optional effects and descriptions.
/// The separate whole-JSON check also covers fields ItemData does not consume.
fn loaded_metadata(item: &ItemData) -> Value {
    json!({
        "name": item.name,
        "display": item.display,
        "price": item.price,
        "battle_usage": item.battle_usage,
        "item_type": item.item_type,
        "field_use_func": item.field_use_func,
        "heal": item.heal,
        "ball_bonus": item.ball_bonus,
        "cures": item.cures,
        "teach": item.teach,
        "pocket": item.pocket,
        "description": item.description,
    })
}

fn expected_metadata(row: &Value) -> Value {
    json!({
        "name": row["name"],
        "display": row.get("display").cloned().unwrap_or(json!("")),
        "price": row.get("price").cloned().unwrap_or(json!(0)),
        "battle_usage": row.get("battle_usage").cloned().unwrap_or(json!(0)),
        "item_type": row.get("item_type").cloned().unwrap_or(Value::Null),
        "field_use_func": row.get("field_use_func").cloned().unwrap_or(Value::Null),
        "heal": row.get("heal").cloned().unwrap_or(Value::Null),
        "ball_bonus": row.get("ball_bonus").cloned().unwrap_or(Value::Null),
        "cures": row.get("cures").cloned().unwrap_or(Value::Null),
        "teach": row.get("teach").cloned().unwrap_or(Value::Null),
        "pocket": row.get("pocket").cloned().unwrap_or(Value::Null),
        "description": row.get("description").cloned().unwrap_or(json!("")),
    })
}

#[test]
fn item_importance_all_375_loaded_rows_match_independent_native_records() {
    let manifest: Value = serde_json::from_str(CAPTURE_MANIFEST).unwrap();
    assert_eq!(manifest["candidate_count"], 1);
    assert_eq!(manifest["item_count"], 375);
    assert_eq!(manifest["item_record_size"], 44);
    assert_eq!(manifest["importance_offset"], 24);
    assert_eq!(manifest["gitems_rom_offset"], 0x003d_b028);
    assert_eq!(
        manifest["importance_histogram"],
        json!({"0": 312, "1": 58, "2": 5})
    );
    let proof: Value = serde_json::from_str(SOURCE_PROOF).unwrap();
    assert!(proof["snippets"].as_array().unwrap().iter().any(|s| {
        s["kind"] == "original"
            && s["path"] == "include/item.h"
            && s["source"].as_str().unwrap().contains("u8 importance;")
    }));

    assert_eq!(IMPORTANCE.len(), 375);
    assert_eq!(RETAIL_RECORDS.len(), 375 * 44);
    let identities = rows(IDENTITIES);
    let original = rows(PRE_IMPORT_METADATA);
    let db = ItemDb::load();
    let loaded: Vec<_> = db.iter().collect();
    assert_eq!(
        (identities.len(), original.len(), loaded.len()),
        (375, 375, 375)
    );
    let mut histogram = [0usize; 3];
    let mut important_non_key = Vec::new();

    for (index, item) in loaded.into_iter().enumerate() {
        let source = &identities[index];
        let record = &RETAIL_RECORDS[index * 44..(index + 1) * 44];
        let importance = IMPORTANCE[index];
        assert_eq!(source["table_index"], json!(index), "source row {index}");
        assert_eq!(source["rom_record_offset"], json!(0x003d_b028 + index * 44));
        assert_eq!(source["importance_offset_in_record"], 24);
        assert_eq!(
            source["importance"],
            json!(importance),
            "source row {index}"
        );
        assert_eq!(record[24], importance, "retail record {index}");
        assert_eq!(
            source["native_pocket"],
            json!(record[26]),
            "retail pocket {index}"
        );
        assert_eq!(
            source["registrability"],
            json!(record[25]),
            "retail registration {index}"
        );
        assert_eq!(
            item.name,
            source["canonical_name"].as_str().unwrap(),
            "table order {index}"
        );
        assert_eq!(
            item.display,
            source["display"].as_str().unwrap(),
            "display {index}"
        );
        assert_eq!(
            item.pocket.as_deref(),
            Some(native_pocket(record[26])),
            "pocket {index}"
        );
        assert_eq!(
            item.importance, importance,
            "loaded raw importance {index}: {}",
            item.name
        );
        assert_eq!(
            loaded_metadata(item),
            expected_metadata(&original[index]),
            "loaded metadata {index}"
        );
        assert!(
            importance < 3,
            "original table contains only raw values0/1/2"
        );
        histogram[usize::from(importance)] += 1;
        if importance != 0 && record[26] != 2 {
            important_non_key.push(item.name.as_str());
        }
    }

    assert_eq!(histogram, [312, 58, 5]);
    assert_eq!(
        important_non_key,
        ["HM01", "HM02", "HM03", "HM04", "HM05", "HM06", "HM07", "HM08"]
    );
    // These raw2 entries must not become boolean1 during import/deserialization.
    for name in [
        "DEVON_GOODS",
        "LETTER",
        "RED_ORB",
        "BLUE_ORB",
        "OAKS_PARCEL",
    ] {
        assert_eq!(db.get(name).unwrap().importance, 2, "raw2 item {name}");
    }
}

#[test]
fn item_importance_import_preserves_every_preexisting_catalogue_field() {
    let current = rows(ITEMS_JSON);
    let previous = rows(PRE_IMPORT_METADATA);
    assert_eq!((current.len(), previous.len()), (375, 375));
    for (index, (mut current, mut previous)) in current.into_iter().zip(previous).enumerate() {
        let importance = current.as_object_mut().unwrap().remove("importance");
        assert_eq!(
            importance,
            Some(json!(IMPORTANCE[index])),
            "explicit catalogue importance {index}"
        );
        assert_eq!(
            previous.as_object_mut().unwrap().remove("importance"),
            importance
        );
        assert_eq!(
            current, previous,
            "only importance may change at catalogue row {index}"
        );
    }
}

#[test]
fn item_importance_absent_in_old_hand_authored_json_defaults_without_native_identity_guess() {
    // Compatibility for isolated old authored JSON, not evidence of metadata for
    // an unrecognized runtime name. Native catalogue rows above must be explicit.
    let old = json!({
        "name": "PRIVATE_OLD_TEST_ITEM", "display": "Old fixture",
        "price": 123, "battle_usage": 2, "item_type": "FIELD",
        "field_use_func": "PrivateFixtureUse", "heal": 7, "ball_bonus": 15,
        "cures": "POISON", "teach": "SURF", "pocket": "ITEMS",
        "description": "First line\nSecond line"
    });
    let loaded: ItemData = serde_json::from_value(old.clone()).unwrap();
    assert_eq!(loaded.importance, 0);
    assert_eq!(loaded_metadata(&loaded), old);
    for raw in [1u8, 2, 255] {
        let mut explicit = old.clone();
        explicit["importance"] = json!(raw);
        let loaded: ItemData = serde_json::from_value(explicit).unwrap();
        assert_eq!(loaded.importance, raw);
        assert_eq!(loaded_metadata(&loaded), old);
    }
    let mut overflowing = old;
    overflowing["importance"] = json!(256);
    assert!(serde_json::from_value::<ItemData>(overflowing).is_err());
}
