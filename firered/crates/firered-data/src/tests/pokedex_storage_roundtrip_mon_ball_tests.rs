use super::*;

#[test]
fn roundtrip_mon_capture_ball_serialization_preserves_all_twelve_and_legacy_default() {
    let original = Mon::new(Pokedex::shared(), "CHARMANDER", 5, &["SCRATCH"]);
    let legacy = serde_json::to_value(&original).unwrap();
    assert!(legacy.get("pokeball").is_none(), "default ball preserves legacy output shape");
    let restored: Mon = serde_json::from_value(legacy).unwrap();
    assert_eq!(restored.pokeball, 4);
    for ball in 1..=12 {
        let mut current = original.clone(); current.pokeball = ball;
        let bytes = serde_json::to_vec(&current).unwrap();
        let loaded: Mon = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(loaded, current, "ball {ball} round trips without losing other fields");
    }
}
