// Original object scripts must own A before metadata or flat-text fallbacks.
fn script_priority_fixture(map: &str, script: &str) -> FireRedGame {
    let mut g = game_on(map, 1, 1);
    g.text_speed = 2;
    let n = g.npcs.iter().find(|n| n.script == script && !n.hidden).expect(script);
    let (x, y) = n.tile();
    g.teleport(x, y + 1);
    g.set_player_facing(Direction::Up);
    g
}
#[test]
fn script_priority_original_aides_and_club_worker_use_game_clear_not_legacy_marker() {
    let cases = [
        ("PalletTown_ProfessorOaksLab", "PalletTown_ProfessorOaksLab_EventScript_Aide1", "PalletTown_ProfessorOaksLab_Text_StudyAsOaksAide", "PalletTown_ProfessorOaksLab_Text_OakIsGoingToHaveRadioShow", "fame_OAK_5"),
        ("PalletTown_ProfessorOaksLab", "PalletTown_ProfessorOaksLab_EventScript_Aide2", "PalletTown_ProfessorOaksLab_Text_StudyAsOaksAide", "PalletTown_ProfessorOaksLab_Text_DaisyWillGroomMons", "fame_DAISY_0"),
        ("VermilionCity_PokemonFanClub", "VermilionCity_PokemonFanClub_EventScript_WorkerF", "VermilionCity_PokemonFanClub_Text_ChairmanVeryVocalAboutPokemon", "VermilionCity_PokemonFanClub_Text_ChairmanReallyAdoresHisMons", "fame_DAISY_1"),
    ];
    for (map, script, before, after, fame) in cases {
        for cleared in [false, true] { for legacy in [false, true] {
            let mut g = script_priority_fixture(map, script);
            if cleared { g.set_flag("FLAG_SYS_GAME_CLEAR"); } else { g.clear_flag("FLAG_SYS_GAME_CLEAR"); }
            g.story_flags.retain(|f| f != "national_dex_ready" && f != fame);
            if legacy { g.story_flags.push("national_dex_ready".into()); }
            field082_tap(&mut g, GbButton::A);
            assert!(g.script_run.is_some(), "{script}: original script must own interaction");
            assert!(g.dialogue.is_none(), "{script}: no flattened branch dialogue");
            field082_read_text(&mut g, script);
            assert_eq!(g.native_field_message.debug()["source"], if cleared { after } else { before });
            assert_eq!(g.story_flags.iter().any(|f| f == fame), cleared, "conditional original fame grant");
            field082_finish(&mut g, script);
            assert!(!g.script_lock && !g.script_lock_all);
        }}
    }
}
#[test]
fn script_priority_original_tea_does_not_grant_postgame_daisy_page_early() {
    let script = "CeladonCity_Condominiums_1F_EventScript_TeaWoman";
    let mut g = script_priority_fixture("CeladonCity_Condominiums_1F", script);
    g.clear_flag("FLAG_SYS_GAME_CLEAR");
    g.story_flags.retain(|f| f != "fame_DAISY_4");
    field082_tap(&mut g, GbButton::A);
    field082_read_text(&mut g, "original tea offer");
    assert_eq!(g.native_field_message.debug()["source"], "CeladonCity_Condominiums_1F_Text_TryThisDrinkInstead");
    assert!(!g.story_flags.iter().any(|f| f == "fame_DAISY_4"), "Daisy page belongs to the postgame branch only");
    idle_frames(&mut g, 600);
    assert_eq!(g.bag.count("TEA"), 0, "offer must be acknowledged before original gift command");
    field082_finish(&mut g, "original tea award");
    assert_eq!(g.bag.count("TEA"), 1);
    assert!(g.has_flag("FLAG_GOT_TEA"));
    field082_tap(&mut g, GbButton::A);
    field082_read_text(&mut g, "repeat tea");
    assert_eq!(g.native_field_message.debug()["source"], "CeladonCity_Condominiums_1F_Text_MyDearMonsKeepMeCompany");
    field082_finish(&mut g, "repeat tea release");
    assert_eq!(g.bag.count("TEA"), 1);
    assert!(!g.story_flags.iter().any(|f| f == "fame_DAISY_4"));
}

#[test]
fn script_priority_original_all_five_prize_mons_use_only_firered_price_level_and_single_gift() {
    // data/maps/CeladonCity_GameCorner_PrizeRoom/scripts.inc, FIRERED branches.
    for (row,species,price,level) in [(0,"ABRA",180,9),(1,"CLEFAIRY",500,8),(2,"DRATINI",2800,18),(3,"SCYTHER",5500,25),(4,"PORYGON",9999,26)] {
        let mut g=game_on("CeladonCity_GameCorner_PrizeRoom",4,4);g.text_speed=2;g.actor.set_facing(Direction::Up);
        assert_eq!(g.map.behavior_at(4,3),MB_COUNTER,"approach from walkable floor across the counter");
        assert!(g.bag.add("COIN_CASE",1));g.set_flag("FLAG_GOT_COIN_CASE");g.coins=9999;let count=g.party.len();
        field082_tap(&mut g,GbButton::A);field029_multichoice(&mut g,"original FireRed prize list");assert_eq!(g.multichoice.as_ref().unwrap().row_count(),6);
        for _ in 0..row {field082_tap(&mut g,GbButton::Down);}field082_tap(&mut g,GbButton::A);field082_wait_choice(&mut g,"original prize confirmation");
        assert_eq!(g.coins,9999);assert_eq!(g.party.len(),count,"confirmation precedes the gift");
        field082_tap(&mut g,GbButton::A);field082_wait_choice(&mut g,"original prize nickname question");
        assert_eq!(g.coins,9999-price,"FireRed price for {species}");assert_eq!(g.party.len(),count+1,"one givemon for {species}");
        assert_eq!((g.party.last().unwrap().species.as_str(),g.party.last().unwrap().level),(species,level));
        field082_tap(&mut g,GbButton::Down);field082_tap(&mut g,GbButton::A);field082_finish(&mut g,"original prize release");assert_eq!(g.party.len(),count+1);
    }
}
