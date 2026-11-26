//! Expected selections are actual dual-run original C output, never product output.
use super::{sanitize_selection, update_scroll_offset};

const VECTORS: &str =
    include_str!("../../../../../assets/recreation-mailbox/oracle/party-bag-parent-original-001/selection-vectors-001/run-1.jsonl");

#[test]
fn party_bag_parent_original_all21296_return_selection_vectors_keep_native_dynamic_loops() {
    let mut cases = 0;
    let mut bag = 0;
    let mut pouch = 0;
    for line in VECTORS.lines() {
        let v: serde_json::Value = serde_json::from_str(line).unwrap();
        let value = |key: &str| u16::try_from(v[key].as_u64().unwrap()).unwrap();
        let count = value("count");
        let is_bag = v["screen"] == "bag";
        let (maximum, threshold) = if is_bag { (6, 3) } else { (7, 4) };
        let total = count + 1; // These vectors cover ordinary/FromPartyGive, both have CLOSE.
        let max = total.min(maximum);
        assert_eq!(max, value("max_showed"), "original count/max case={cases}");
        let mut row = value("row_in");
        let mut scroll = value("scroll_in");
        sanitize_selection(&mut row, &mut scroll, total, max);
        update_scroll_offset(&mut row, &mut scroll, total, max, threshold);
        assert_eq!(row, value("row"), "original row case={cases}: {line}");
        assert_eq!(
            scroll,
            value("scroll"),
            "original scroll case={cases}: {line}"
        );
        if is_bag {
            bag += 1;
        } else {
            pouch += 1;
        }
        cases += 1;
    }
    assert_eq!(cases, 21296);
    assert!(bag > 0 && pouch > 0);
}
