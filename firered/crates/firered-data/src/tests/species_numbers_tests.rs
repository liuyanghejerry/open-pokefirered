use super::*;
use crate::Pokedex;

const TRACE: &str = include_str!("../../../../../assets/recreation-slot-machine/effects/species-numbers/oracle/original-001/trace.csv");

#[test]
fn species_numbers_match_every_original_c_forward_inverse_and_constant() {
    let mut counts = [0; 3];
    for row in TRACE.lines().skip(1) {
        let fields: Vec<_> = row.split(',').collect();
        let input: u16 = fields[1].parse().unwrap();
        match fields[0] {
            "forward" => {
                counts[0] += 1;
                assert_eq!(native_to_national(input), Some(fields[2].parse().unwrap()), "native {input}");
            }
            "inverse" => {
                counts[1] += 1;
                let c_result: u16 = fields[2].parse().unwrap();
                let expected = if input > 411 { None } else { Some(c_result) };
                assert_eq!(national_to_native(input), expected, "national {input}");
            }
            "name" => {
                counts[2] += 1;
                assert_eq!(native_species_name(input), Some(fields[2]));
                assert_eq!(native_species_id(fields[2]), Some(input));
            }
            other => panic!("unexpected C row {other}"),
        }
    }
    assert_eq!(counts, [412, 414, 440]);
    // Egg, alternate graphics, mail species and invalid inputs are outside the
    // original forward C table. This safety boundary is not C differential data.
    for species in [412, 413, 439, 440, 30000, 30027, 65535] {
        assert_eq!(native_to_national(species), None);
    }
    assert_eq!(native_species_name(440), None);
    assert_eq!(native_species_id("UNOWN_A"), None);
    assert_eq!(native_species_id("SPECIES_DEOXYS"), None);
}

#[test]
fn species_numbers_keep_stats_order_but_correct_all_386_national_numbers() {
    let dex = Pokedex::load();
    let names = dex.species_names();
    assert_eq!(names.len(), 387);
    let mut seen = std::collections::BTreeSet::new();
    let mut wrong_compact = 0;
    for (compact, name) in names.iter().enumerate() {
        let native = dex.native_species_id(name).unwrap();
        let no = dex.national_no(name).unwrap();
        assert_eq!(Some(no), native_to_national(native));
        assert_eq!(dex.national_species_name(no), Some(name.as_str()));
        assert_eq!(dex.native_species_name(native), Some(name.as_str()));
        assert!(seen.insert(no), "duplicate National No. {no}");
        wrong_compact += usize::from(compact != usize::from(no));
    }
    assert_eq!(seen, (0..=386).collect());
    assert_eq!(wrong_compact, 109);
    for (name, compact, native, national) in [
        ("NINCADA", 276, 301, 290), ("TAILLOW", 279, 304, 276),
        ("SPINDA", 283, 308, 327), ("KECLEON", 292, 317, 352),
        ("JIRACHI", 384, 409, 385), ("DEOXYS", 385, 410, 386),
        ("CHIMECHO", 386, 411, 358),
    ] {
        assert_eq!(names[compact], name);
        assert_eq!(dex.native_species_id(name), Some(native));
        assert_eq!(dex.national_no(name), Some(national));
    }
}

#[test]
fn species_numbers_distinguish_raw_old_unown_egg_and_imported_mon_domains() {
    let dex = Pokedex::load();
    assert_eq!(native_to_national(252), Some(387));
    assert_eq!(native_to_national(276), Some(411));
    assert_eq!(national_species_name(387), Some("OLD_UNOWN_B"));
    assert_eq!(national_species_name(411), Some("OLD_UNOWN_Z"));
    for (name, native) in [("OLD_UNOWN_B",252),("OLD_UNOWN_Z",276),("EGG",412),("UNOWN_B",413),("UNOWN_QMARK",439)] {
        assert_eq!(dex.native_species_id(name), Some(native));
        assert_eq!(dex.native_species_name(native), Some(name));
        assert_eq!(dex.species(name).is_some(), false);
        assert_eq!(dex.national_no(name), None);
    }
    for no in [387,411,412,65535] { assert_eq!(dex.national_species_name(no), None); }
    assert_eq!(dex.national_no("NONE"), Some(0));
    assert_eq!(dex.national_no("MISSING"), None);
    assert_eq!(dex.national_species_name(0), Some("NONE"));
}

#[test]
fn species_numbers_keep_original_species_and_species_or_egg_separate() {
    let dex = Pokedex::load();
    let mut mon = crate::Mon::new(&dex, "DEOXYS", 50, &[]);
    assert_eq!(dex.native_species_id(mon.species_data()), Some(410));
    mon.is_egg = true;
    assert_eq!(dex.native_species_id(mon.species_data()), Some(410));
    assert_eq!(dex.native_species_id(mon.species_or_egg()), Some(412));
    mon.is_egg = false;
    mon.is_bad_egg = true;
    assert_eq!(dex.native_species_id(mon.species_data()), Some(412));
    assert_eq!(dex.native_species_id(mon.species_or_egg()), Some(412));
    mon.species = "NONE".into();
    assert_eq!(dex.native_species_id(mon.species_data()), Some(412));
    assert_eq!(dex.native_species_id(mon.species_or_egg()), Some(0));
}
