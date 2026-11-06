use super::*;

#[test]
fn selection_and_draw_count_match_original_c_including_preexisting_items() {
    let mut rows = 0;
    for line in include_str!("../../../tests/fixtures/wild_held_item/expected.csv").lines().skip(1) {
        let row: Vec<u32> = line.split(',').map(|v| v.parse().unwrap()).collect();
        let [flags, common, rare, initial, draw, expected, draws] = row[..] else { panic!("bad fixture") };
        let mut calls = 0;
        let result = select_slot(flags, common == rare, || { calls += 1; draw as u16 })
            .map(|slot| [common, rare][slot]).unwrap_or(initial);
        assert_eq!((result, calls), (expected, draws), "{line}");
        rows += 1;
    }
    assert_eq!(rows, 1430);
}

#[test]
fn imported_species_keep_both_slots_and_legacy_species_default_to_none() {
    let dex = crate::Pokedex::load();
    for (species, expected) in [
        ("PARAS", [Some("TINY_MUSHROOM"), Some("BIG_MUSHROOM")]),
        ("CHANSEY", [None, Some("LUCKY_EGG")]),
        ("SNORLAX", [Some("CHESTO_BERRY"), Some("CHESTO_BERRY")]),
        ("PIDGEY", [None, None]),
    ] {
        assert_eq!(dex.species(species).unwrap().wild_held_items.each_ref().map(|s| s.as_deref()), expected);
    }
    let mut legacy: serde_json::Value = serde_json::from_str(include_str!("../../../../../assets/pokedex.json")).unwrap();
    let row = legacy["species"].as_array_mut().unwrap().iter_mut().find(|s| s["name"] == "PARAS").unwrap();
    row.as_object_mut().unwrap().remove("wild_held_items");
    let species: crate::pokedex::SpeciesData = serde_json::from_value(row.clone()).unwrap();
    assert_eq!(species.wild_held_items, [None, None]);
}
