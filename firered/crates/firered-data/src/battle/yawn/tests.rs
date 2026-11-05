use super::*;
use crate::EncounterRng;

#[test]
fn original_expiry_preserves_timer_guards_sleep_duration_and_rng() {
    let mut count = 0;
    for line in include_str!("../../../tests/fixtures/yawn/trace.csv").lines() {
        let r: Vec<u32> = line.split(',').map(|s| s.parse().unwrap()).collect();
        let mut ticks = r[1] as u8;
        let profile = r[2];
        let ability = match profile {
            2 => Some("VITAL_SPIRIT"),
            3 => Some("INSOMNIA"),
            6 => Some("SOUNDPROOF"),
            _ => None,
        };
        let old_status = match profile {
            1 => 8,
            8 => 3,
            9 => 128,
            10 => 32,
            _ => 0,
        };
        let fires = expires(
            &mut ticks,
            old_status != 0,
            ability,
            matches!(profile, 4..=6),
        );
        let mut rng = EncounterRng::from_native_state(r[3]);
        let status = if fires { rng.next(4) + 2 } else { old_status };
        assert_eq!(u32::from(fires), r[4], "{line}");
        assert_eq!(u32::from(ticks), r[5], "{line}");
        assert_eq!(status, r[6], "{line}");
        assert_eq!(rng.calls() as u32, r[12], "{line}");
        assert_eq!(rng.state(), r[13], "{line}");
        assert_eq!(
            r[7],
            if fires { r[0] + 1 } else { 0 },
            "cancel request: {line}"
        );
        assert_eq!(r[8], r[7], "status data request: {line}");
        assert_eq!(
            r[9],
            if fires { 1 << r[0] } else { 0 },
            "exec request: {line}"
        );
        assert_eq!(r[10], u32::from(fires), "script request: {line}");
        assert_eq!(
            r[14],
            if fires { r[0] } else { 255 },
            "effect battler: {line}"
        );
        count += 1;
    }
    assert_eq!(count, 1408);
}
