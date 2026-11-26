// Included within save.rs's existing tests, preserving its sample fixture.
#[test]
fn selphy_species_migration_is_targeted_and_marker_round_trips() {
    for (value, marked, expected) in [
        (0,false,Some(0)), (65535,false,Some(65535)), (25,false,Some(25)),
        (251,false,Some(251)), (252,false,Some(277)), (283,false,Some(308)),
        (385,false,Some(410)), (386,false,Some(411)), (387,false,Some(387)),
        (411,false,Some(411)), (277,true,Some(277)), (308,true,Some(308)),
        (410,true,Some(410)), (411,true,Some(411)), (252,true,None),
        (276,true,None), (412,false,None), (412,true,None),
        (65534,false,None), (65534,true,None),
    ] {
        assert_eq!(super::selphy_request_native(value, marked), expected, "value {value}, marked {marked}");
    }
    let mut old = sample_state();
    old.vars = vec![("VAR_RESORT_GORGEOUS_REQUESTED_MON".into(),385),
                    ("VAR_TRAINER_CARD_MON_ICON_1".into(),385),
                    ("VAR_SOME_OTHER_SPECIES_VALUE".into(),385)];
    let original_other_vars = old.vars[1..].to_vec();
    let old_json = old.to_json();
    assert!(!old_json.contains("selphy_request_is_native"));
    let mut decoded = SaveState::from_json(&old_json).unwrap();
    decoded.vars[0].1 = super::selphy_request_native(decoded.vars[0].1, decoded.selphy_request_is_native).unwrap();
    decoded.selphy_request_is_native = (277..=411).contains(&decoded.vars[0].1);
    let native_json = decoded.to_json();
    assert!(native_json.contains("\"selphy_request_is_native\": true"));
    let again = SaveState::from_json(&native_json).unwrap();
    assert_eq!(super::selphy_request_native(again.vars[0].1, again.selphy_request_is_native), Some(410));
    assert_eq!(again.vars[1..], original_other_vars);
    assert_eq!(again.party, old.party);
    assert_eq!(again.bag, old.bag);
    // Marker is strict JSON bool; this is not a global save schema version.
    let mut bad = serde_json::to_value(&decoded).unwrap();
    bad["selphy_request_is_native"] = serde_json::json!(1);
    assert!(SaveState::from_json(&bad.to_string()).is_err());
}

#[test]
fn selphy_legacy_full_compact_range_persists_native_idempotently() {
    for compact in 252..=386 {
        let native = super::selphy_request_native(compact, false).unwrap();
        assert_eq!(native, compact + 25);
        assert_eq!(super::selphy_request_native(native, true), Some(native));
    }
    // An external hand-authored raw 308 needs its marker, since old compact
    // 308 denotes a different species. No party/name heuristic guesses it.
    assert_eq!(super::selphy_request_native(308, false), Some(333));
    assert_eq!(super::selphy_request_native(308, true), Some(308));
}
