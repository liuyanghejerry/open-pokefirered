use super::*;

#[test]
fn evolution_stone_targets_and_descriptions_match_original_c_all_native_species() {
    let rows: Vec<[u16; 9]> = serde_json::from_str(include_str!(
        "../../../assets/evolution_stone_native/targets/cases.json")).unwrap();
    assert_eq!(rows.len(), 18528);
    let mut game = FireRedGame::new("PalletTown").unwrap();
    let mut previous = 0;
    for (id, row) in rows.into_iter().enumerate() {
        let [species, item, everstone, egg, national, use_target, check_target, allowed, description] = row;
        if species != previous {
            let name = game.pokedex.native_species_name(species).unwrap();
            game.party = vec![firered_data::Mon::new(&game.pokedex, name, 25, &["TACKLE"])];
            previous = species;
        }
        game.party[0].held_item = (everstone != 0).then(|| "EVERSTONE".into());
        game.party[0].is_egg = egg != 0;
        // IsNationalPokedexEnabled checks all three original save fields.
        game.national_dex_magic = if national == 0 { 0 } else { 0xb9 };
        game.vars.set("VAR_NATIONAL_DEX", if national == 0 { 0 } else { 0x6258 });
        if national == 0 { game.clear_flag("FLAG_SYS_NATIONAL_DEX"); }
        else { game.set_flag("FLAG_SYS_NATIONAL_DEX"); }
        let name = game.items.iter().nth(item as usize).unwrap().name.clone();
        let actual = Stone::target(&game, 0, &name, false);
        let actual_check = Stone::target(&game, 0, &name, true);
        let number = |target: &Option<String>| target.as_ref()
            .and_then(|s| game.pokedex.native_species_id(s)).unwrap_or(0);
        if egg == 0 {
            assert_eq!(number(&actual), use_target, "use case {id}: {row:?}");
            assert_eq!(number(&actual_check), check_target, "display case {id}: {row:?}");
            assert_eq!(!actual.as_ref().is_some_and(|s| Stone::national_blocked(&game, s)),
                allowed != 0, "National Dex case {id}: {row:?}");
        } else {
            // The actual chooser rejects eggs before the item callback.
            assert!(actual.is_none() && actual_check.is_none());
        }
        assert_eq!(Stone::description(&game, 0, &name).is_some(), description != 0,
            "Party description case {id}: {row:?}");
    }
}
