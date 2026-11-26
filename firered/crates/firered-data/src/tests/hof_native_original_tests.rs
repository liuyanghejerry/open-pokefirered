// Include inside firered-data/src/lib.rs under #[cfg(test)] in a dedicated module.
// These expected rows were emitted by the complete original native struct
// declaration in oracle/host-003, not reconstructed from this Rust codec.
use crate::hall_of_fame::{HallOfFameMon, HallOfFameTeam, MON_BYTES, TEAM_BYTES};

#[test]
fn hof_pc_original_c_native_record_bitfields_all_2048_rows() {
    let csv = include_str!(concat!(env!("CARGO_MANIFEST_DIR"),
        "/../../../assets/recreation-hof-viewer/oracle/host-003/native.csv"));
    let mut count = 0;
    for line in csv.lines().skip(1) {
        let fields: Vec<_> = line.split(',').collect();
        assert_eq!(fields.len(), 6);
        let species: u16 = fields[0].parse().unwrap();
        let level: u8 = fields[1].parse().unwrap();
        let packed: u16 = fields[2].parse().unwrap();
        let ot_id: u32 = fields[3].parse().unwrap();
        let personality: u32 = fields[4].parse().unwrap();
        let nickname: [u8; 10] = std::array::from_fn(|i|
            u8::from_str_radix(&fields[5][i * 2..i * 2 + 2], 16).unwrap());
        let mut native = [0u8; MON_BYTES];
        native[..4].copy_from_slice(&ot_id.to_le_bytes());
        native[4..8].copy_from_slice(&personality.to_le_bytes());
        native[8..10].copy_from_slice(&packed.to_le_bytes());
        native[10..].copy_from_slice(&nickname);
        let expected = HallOfFameMon { species, ot_id, personality, level, nickname };
        assert_eq!(HallOfFameMon::from_native_bytes(native), expected,
            "original C species={species} level={level}");
        assert_eq!(expected.to_native_bytes(), native,
            "original C species={species} level={level}");
        let team = HallOfFameTeam { mons: [expected; 6] };
        let expected_team: [u8; TEAM_BYTES] = std::array::from_fn(|i| native[i % MON_BYTES]);
        assert_eq!(team.to_native_bytes(), expected_team);
        assert_eq!(HallOfFameTeam::from_native_bytes(expected_team), team);
        count += 1;
    }
    assert_eq!(count, 2048);
}
