//! Read only the independently persisted Hall of Fame bank, never the party
//! or the in-memory SaveBlock projection. Legacy entries lack PID/OT/name
//! bytes, so only the newest uninterrupted run of complete records is shown.
use firered_data::hall_of_fame::{HallOfFameTeam, MAX_TEAMS};

pub(crate) fn read(slot: &crate::storage::SaveSlot) -> Result<Vec<Option<HallOfFameTeam>>, String> {
    #[cfg(target_os = "none")]
    {
        return validate_records(slot.read_hall_of_fame_state()?.hall_of_fame_records);
    }
    #[cfg(not(target_os = "none"))]
    {
        parse(&slot.read_hall_of_fame()?)
    }
}

#[cfg(not(target_os = "none"))]
fn parse(raw: &str) -> Result<Vec<Option<HallOfFameTeam>>, String> {
    let value: serde_json::Value = serde_json::from_str(raw).map_err(|e| e.to_string())?;
    let raw_bank = value
        .get("hall_of_fame_records")
        .ok_or("Hall of Fame identities unavailable")?;
    let records: Vec<Option<HallOfFameTeam>> =
        serde_json::from_value(raw_bank.clone()).map_err(|e| e.to_string())?;
    validate_records(records)
}

fn validate_records(records: Vec<Option<HallOfFameTeam>>) -> Result<Vec<Option<HallOfFameTeam>>, String> {
    let start = records
        .iter()
        .rposition(Option::is_none)
        .map_or(0, |i| i + 1)
        .max(records.len().saturating_sub(MAX_TEAMS));
    let mut bank = Vec::new();
    let dex = firered_data::Pokedex::shared();
    for record in records.into_iter().skip(start) {
        let team = record.ok_or("Hall of Fame identities unavailable")?;
        // The native scan stops at the first empty team, including slot zero.
        if team.mons[0].is_empty() {
            break;
        }
        let mut empty = false;
        for mon in &team.mons {
            if mon.is_empty() {
                empty = true;
                continue;
            }
            if empty || mon.level > 127 || mon.species_name(dex).is_none() {
                return Err("Invalid Hall of Fame member".into());
            }
        }
        bank.push(Some(team));
    }
    if bank.is_empty() {
        return Err("Hall of Fame bank is empty".into());
    }
    Ok(bank)
}

#[cfg(test)]
mod tests {
    use super::*;
    use firered_data::hall_of_fame::HallOfFameMon;
    fn team(id: u32) -> HallOfFameTeam {
        let mut team = HallOfFameTeam::default();
        team.mons[0] = HallOfFameMon {
            species: 410,
            personality: id,
            ot_id: 0x12345678,
            level: 100,
            nickname: [0xff; 10],
        };
        team
    }
    fn raw(records: &[Option<HallOfFameTeam>]) -> String {
        serde_json::json!({"party":"deliberately invalid normal bank", "hall_of_fame_records":records}).to_string()
    }
    #[test]
    fn hof_pc_bank_reads_identity_without_loading_normal_save_or_current_party() {
        let source = vec![Some(team(1)), Some(team(2))];
        assert_eq!(parse(&raw(&source)).unwrap(), source);
        for bad in [
            "{}",
            "null",
            r#"{"hall_of_fame_records":"bad"}"#,
            r#"{"hall_of_fame":[[["DEOXYS",100]]]}"#,
            "{broken",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }
    #[test]
    fn hof_pc_bank_legacy_unknown_records_are_not_fabricated_and_disk_is_unchanged() {
        let original = raw(&[Some(team(0)), None, Some(team(1)), Some(team(2))]);
        let before = original.clone();
        assert_eq!(
            parse(&original).unwrap(),
            vec![Some(team(1)), Some(team(2))]
        );
        assert_eq!(original, before);
        assert!(parse(&raw(&[Some(team(1)), None])).is_err());
        assert!(parse(&raw(&[None, None])).is_err());
    }
    #[test]
    fn hof_pc_bank_native_sentinel_caps_and_unsafe_member_boundaries() {
        let many: Vec<_> = (0..61).map(|i| Some(team(i))).collect();
        let bank = parse(&raw(&many)).unwrap();
        assert_eq!(bank.len(), 50);
        assert_eq!(bank[0], Some(team(11)));
        assert_eq!(
            parse(&raw(&[
                Some(team(3)),
                Some(HallOfFameTeam::default()),
                Some(team(5))
            ]))
            .unwrap(),
            vec![Some(team(3))]
        );
        assert!(parse(&raw(&[Some(HallOfFameTeam::default())])).is_err());
        for (species, level) in [(252, 2), (511, 2), (1, 128)] {
            let mut bad = team(1);
            bad.mons[0].species = species;
            bad.mons[0].level = level;
            assert!(parse(&raw(&[Some(bad)])).is_err());
        }
        let mut hole = team(1);
        hole.mons[2] = hole.mons[0];
        assert!(parse(&raw(&[Some(hole)])).is_err());
        let mut egg = team(2);
        egg.mons[0].species = 412;
        assert_eq!(parse(&raw(&[Some(egg)])).unwrap(), vec![Some(egg)]);
    }
}
