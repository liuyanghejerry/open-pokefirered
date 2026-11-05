use super::*;
use std::io::Read;

fn context() -> Context<'static> {
    Context {
        player_name: "PLAYER",
        player_female: true,
        language: 2,
        game_version: 4,
        map_section: 190,
        map_name: "SevenIsland_House_Room2",
    }
}

#[test]
fn all_96750_original_c_party_stats_levels_and_base_pp_match_actual_mon_binding() {
    let compressed = include_bytes!("../../../assets/battle_tower_stats_native/cases.bin.gz");
    let mut raw = Vec::new();
    flate2::read::GzDecoder::new(&compressed[..])
        .read_to_end(&mut raw)
        .unwrap();
    assert_eq!(&raw[..4], b"BTS1");
    assert_eq!(u32::from_le_bytes(raw[4..8].try_into().unwrap()), 96750);
    assert_eq!(raw.len(), 8 + 96750 * 103);
    let dex = Pokedex::shared();
    let items = ItemDb::shared();
    let context = context();
    let mut deoxys = 0;
    for (case, row) in raw[8..].chunks_exact(103).enumerate() {
        let source = BattleTowerPokemon::from_bytes(row[..44].try_into().unwrap());
        let created = source
            .build_mon(dex, items, &context)
            .unwrap_or_else(|error| panic!("case{case} source{source:?}: {error:?}"));
        let mon = created.mon();
        let read16 = |offset| u16::from_le_bytes([row[offset], row[offset + 1]]);
        assert_eq!(mon.level, row[44], "level case{case}");
        assert_eq!(
            mon.exp,
            u32::from_le_bytes(row[45..49].try_into().unwrap()),
            "exp case{case}"
        );
        let stored = std::array::from_fn(|i| read16(49 + i * 2));
        assert_eq!(created.stored_stats(), stored, "stored case{case}");
        assert_eq!(mon.hp, read16(61), "HP case{case}");
        let effective: [u16; 6] = std::array::from_fn(|i| read16(63 + i * 2));
        assert_eq!(
            [
                mon.max_hp,
                mon.attack,
                mon.defense,
                mon.speed,
                mon.sp_atk,
                mon.sp_def
            ],
            effective,
            "getter case{case}"
        );
        assert_eq!(
            mon.moves.iter().map(|(_, pp)| *pp).collect::<Vec<_>>(),
            &row[75..79],
            "PP case{case}"
        );
        assert_eq!(created.ability_num(), row[79]);
        assert_eq!(mon.friendship, row[80]);
        assert_eq!(mon.ivs.as_slice(), &row[81..87]);
        assert_eq!(mon.evs.as_slice(), &row[87..93]);
        assert_eq!(created.native_nickname().as_slice(), &row[93..103]);
        assert_eq!(created.source(), &source);
        assert_eq!(
            mon.pp_ups,
            std::array::from_fn(|i| (source.pp_bonuses() >> (i * 2)) & 3)
        );
        if mon.species == "DEOXYS" && mon.level == 100 {
            assert_ne!(stored, effective);
            deoxys += 1;
        }
    }
    assert_eq!(deoxys, 50);
}

#[test]
fn all_original_808_experience_table_entries_match_shared_growth_api() {
    let raw = include_bytes!("../../../assets/battle_tower_stats_native/experience.bin");
    assert_eq!(raw.len(), 8 * 101 * 4);
    let names = [
        "GROWTH_MEDIUM_FAST",
        "GROWTH_ERRATIC",
        "GROWTH_FLUCTUATING",
        "GROWTH_MEDIUM_SLOW",
        "GROWTH_FAST",
        "GROWTH_SLOW",
        "GROWTH_MEDIUM_FAST",
        "GROWTH_MEDIUM_FAST",
    ];
    for (curve, name) in names.into_iter().enumerate() {
        for level in 0..=100 {
            let offset = (curve * 101 + level) * 4;
            let expected = u32::from_le_bytes(raw[offset..offset + 4].try_into().unwrap());
            assert_eq!(
                crate::growth::Growth::exp_for_growth(name, level as u8),
                expected,
                "{name} level{level}"
            );
        }
    }
}

fn source(dex: &Pokedex) -> BattleTowerPokemon {
    let mut raw = [0; 44];
    raw[..2].copy_from_slice(&dex.native_species_id("RATTATA").unwrap().to_le_bytes());
    raw[4..6].copy_from_slice(&33u16.to_le_bytes());
    raw[12] = 50;
    raw[13] = 255;
    raw[20..24].copy_from_slice(&0x12345678u32.to_le_bytes());
    raw[24..28].copy_from_slice(&0x80000000u32.to_le_bytes());
    raw[28..32].copy_from_slice(&0x24681356u32.to_le_bytes()); // personality chooses ability0; source explicitly chooses1.
    raw[32..42].copy_from_slice(&[0xbb, 255, 0xbc, 0xfc, 0x15, 0, 0xfd, 0xfe, 0xfa, 0xff]);
    raw[43] = 217;
    BattleTowerPokemon::from_bytes(raw)
}

#[test]
fn actual_created_mon_keeps_metadata_raw_name_and_independent_ability_slot() {
    let dex = Pokedex::shared();
    let items = ItemDb::shared();
    let source = source(dex);
    let context = context();
    let created = source.build_mon(dex, items, &context).unwrap();
    let mon = created.mon();
    assert_eq!(mon.personality, source.personality());
    assert_eq!(mon.ot_id, source.ot_id());
    assert_eq!(mon.ot_name, "PLAYER");
    assert_eq!(mon.ot_female, Some(true));
    assert_eq!(mon.language, 2);
    assert_eq!(
        (mon.met_game, mon.met_location, mon.met_level),
        (4, Some(190), 50)
    );
    assert_eq!(mon.met_place, "SevenIsland_House_Room2");
    assert_eq!(mon.mail_id, Some(255));
    assert!(mon.mail.is_none());
    assert_eq!(mon.pokeball, 4);
    assert_eq!(mon.capture_ball, "POKE_BALL");
    assert_eq!(created.ability_num(), 1);
    assert_eq!(mon.ability.as_deref(), Some("GUTS"));
    assert_eq!(created.display_name(), "A");
    assert_eq!(created.native_nickname(), &source.saved_nickname()[..10]);
    assert_eq!(mon.moves[0].1, 35);
    assert_eq!(mon.pp_ups, [3; 4]);
    assert!(mon.known_moves.is_empty());
    assert!(mon.status.is_none());
}

#[test]
fn party_binding_keeps_empty_middle_slot_and_does_not_repair_or_mutate_record() {
    let dex = Pokedex::shared();
    let mut raw = [0; 188];
    let source = source(dex);
    raw[0x34..0x34 + 44].copy_from_slice(source.as_bytes());
    raw[0x34 + 88..184].copy_from_slice(source.as_bytes());
    let record = crate::ereader_trainer::EReaderTrainer::from_bytes(raw);
    let created = record
        .build_party(dex, ItemDb::shared(), &context())
        .unwrap();
    assert_eq!(created[0].mon().species, "RATTATA");
    assert_eq!(created[1].mon().species, "NONE");
    assert_eq!(created[2].mon().species, "RATTATA");
    assert_eq!(record.as_bytes(), &raw);
}

#[test]
fn unsupported_native_ids_are_explicit_errors_without_placeholder_mon_or_item() {
    let dex = Pokedex::shared();
    let source = source(dex);
    let mut raw = *source.as_bytes();
    raw[..2].copy_from_slice(&65535u16.to_le_bytes());
    assert!(matches!(
        BattleTowerPokemon::from_bytes(raw).build_mon(dex, ItemDb::shared(), &context()),
        Err(Error::Species(65535))
    ));
    raw = *source.as_bytes();
    raw[4..6].copy_from_slice(&65535u16.to_le_bytes());
    assert!(matches!(
        BattleTowerPokemon::from_bytes(raw).build_mon(dex, ItemDb::shared(), &context()),
        Err(Error::Move(65535))
    ));
    raw = *source.as_bytes();
    raw[2..4].copy_from_slice(&65535u16.to_le_bytes());
    assert!(matches!(
        BattleTowerPokemon::from_bytes(raw).build_mon(dex, ItemDb::shared(), &context()),
        Err(Error::Item(65535))
    ));
    raw = *source.as_bytes();
    raw[12] = 255;
    assert!(matches!(
        BattleTowerPokemon::from_bytes(raw).build_mon(dex, ItemDb::shared(), &context()),
        Err(Error::Level(255))
    ));
}
