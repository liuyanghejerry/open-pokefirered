//! Root includes this as a child of game.rs; these are controlled original
//! script-command boundary tests, not natural runtime or screenshot evidence.
use super::*;

fn species_stmt(g: &mut FireRedGame, cmd: &'static str, args: Vec<&'static str>) {
    let label = "Route22_NorthEntrance_EventScript_BoulderBadgeGuard";
    let mut run = ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
        label: label.into(), owner: None, frames: vec![(label.into(), 0)],
        last_trainer: None, text_pointer: None, wait: ScriptWait::None, delay: 0,
    };
    g.stub_stmt = Some(firered_data::object_scripts::Stmt { cmd, args });
    assert!(matches!(g.step_script(&mut run), ScriptFlow::Continue));
}

#[test]
fn species_numbers_script_tokens_and_buffers_use_all_native_constants() {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    // Constants come from the independent original-C trace; no compact vector
    // is used as an expected numeric result at the script boundary.
    for row in include_str!("../../../../../../assets/recreation-slot-machine/effects/species-numbers/oracle/original-001/trace.csv").lines().skip(1) {
        let fields: Vec<_> = row.split(',').collect();
        if fields[0] != "name" { continue; }
        let id: u16 = fields[1].parse().unwrap();
        let name = fields[2];
        assert_eq!(g.token_value(&format!("SPECIES_{name}")), id);
        assert_eq!(g.species_token(&id.to_string()), name);
        g.vars.set("VAR_0x8004", id);
        assert_eq!(g.species_token("VAR_0x8004"), name);
        // Tokens retain constant labels; BufferSpeciesName copies the native
        // display spelling (including NIDORAN's gender glyph). Only playable
        // names exercise this buffer path; Egg/forms exceed gSpeciesNames.
        if id != 0 && g.pokedex.species(name).is_some() {
            g.run_buffer_command("bufferspeciesname", &["STR_VAR_1", "VAR_0x8004"]);
            assert_eq!(g.script_strings[0], firered_data::pokedex::species_display_name(name));
        }
    }
    assert_eq!(g.token_value("SPECIES_EGG"), 412);
    assert_eq!(g.species_token("65535"), "");
}

#[test]
fn species_numbers_party_specials_preserve_original_species_vs_egg_reads() {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    let mut mon = firered_data::Mon::new(&g.pokedex, "DEOXYS", 50, &["SURF"]);
    mon.ot_id = g.trainer_id;
    g.party = vec![mon];
    g.vars.set("VAR_0x8004", 0);
    species_stmt(&mut g, "specialvar", vec!["VAR_RESULT", "GetPartyMonSpecies"]);
    assert_eq!(g.vars.get("VAR_RESULT"), 410);
    g.vars.set("VAR_0x8005", 0);
    assert_eq!(g.value_special("GetTradeSpecies"), Some(410));
    assert_eq!(g.value_special("GetSelectedMonNicknameAndSpecies"), Some(410));
    g.party[0].is_egg = true;
    species_stmt(&mut g, "specialvar", vec!["VAR_RESULT", "GetPartyMonSpecies"]);
    assert_eq!(g.vars.get("VAR_RESULT"), 412);
    assert_eq!(g.value_special("GetTradeSpecies"), Some(0));
    assert_eq!(g.value_special("GetSelectedMonNicknameAndSpecies"), Some(410));
    g.vars.set("VAR_0x8004", 412);
    assert_eq!(g.value_special("DoesPlayerPartyContainSpecies"), Some(1));
    species_stmt(&mut g, "specialvar", vec!["VAR_RESULT", "PlayerPartyContainsSpeciesWithPlayerID"]);
    assert_eq!(g.vars.get("VAR_RESULT"), 1);
    g.party[0].is_egg = false;
    g.party[0].is_bad_egg = true;
    g.vars.set("VAR_0x8004", 0);
    species_stmt(&mut g, "specialvar", vec!["VAR_RESULT", "GetPartyMonSpecies"]);
    assert_eq!(g.vars.get("VAR_RESULT"), 412);
    assert_eq!(g.value_special("GetTradeSpecies"), Some(412));
    assert_eq!(g.value_special("GetSelectedMonNicknameAndSpecies"), Some(412));
}

#[test]
fn species_numbers_checkpartymove_native_and_no_match_retains_scratch() {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    let mut mon = firered_data::Mon::new(&g.pokedex, "SPINDA", 20, &["SURF"]);
    g.party = vec![mon.clone()];
    g.vars.set("VAR_0x8004", 12345);
    species_stmt(&mut g, "checkpartymove", vec!["MOVE_SURF"]);
    assert_eq!(g.vars.get("VAR_RESULT"), 0);
    assert_eq!(g.vars.get("VAR_0x8004"), 308);
    mon.is_egg = true;
    g.party = vec![mon];
    g.vars.set("VAR_0x8004", 12345);
    species_stmt(&mut g, "checkpartymove", vec!["MOVE_SURF"]);
    assert_eq!(g.vars.get("VAR_RESULT"), 6);
    assert_eq!(g.vars.get("VAR_0x8004"), 12345);
    g.party.clear();
    species_stmt(&mut g, "checkpartymove", vec!["MOVE_SURF"]);
    assert_eq!(g.vars.get("VAR_RESULT"), 6);
    assert_eq!(g.vars.get("VAR_0x8004"), 12345);
}

#[test]
fn species_numbers_national_seen_and_diploma_require_chimecho_not_jirachi() {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    g.dex_seen.clear();
    for native in [411, 409, 410] {
        g.vars.set("VAR_0x8004", native);
        species_stmt(&mut g, "special", vec!["SetSeenMon"]);
    }
    assert_eq!(g.dex_seen, ["CHIMECHO", "JIRACHI", "DEOXYS"]);
    // Original HasAllMons excludes exactly these six event species, by their
    // named constants, independently of the function under test's numbers.
    g.dex_caught = g.pokedex.species_names().into_iter().filter(|name|
        !["NONE", "MEW", "LUGIA", "HO_OH", "CELEBI", "JIRACHI", "DEOXYS"].contains(&name.as_str())
    ).collect();
    assert_eq!(g.dex_caught.len(), 380);
    assert!(g.has_all_mons());
    g.dex_caught.retain(|name| name != "CHIMECHO");
    assert!(!g.has_all_mons());
    g.dex_caught.push("JIRACHI".into());
    assert!(!g.has_all_mons(), "event Jirachi cannot stand in for Chimecho No.358");
    g.dex_caught.push("CHIMECHO".into());
    assert!(g.has_all_mons());
}

#[test]
fn species_numbers_native_variable_cry_and_gift_resolve_correct_species() {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    g.vars.set("VAR_0x8004", 410);
    species_stmt(&mut g, "playmoncry", vec!["VAR_0x8004", "CRY_MODE_NORMAL"]);
    assert_eq!(g.sfx.recent().back().unwrap().name, "DEOXYS");
    g.party.clear();
    g.run_givemon(&["410", "30", "ITEM_NONE"]);
    assert_eq!(g.party[0].species, "DEOXYS");
    assert_eq!(g.vars.get("VAR_RESULT"), 0);
    g.run_giveegg("411");
    assert_eq!(g.party[1].species, "CHIMECHO");
    assert!(g.party[1].is_egg);
    g.run_givemon(&["252", "30", "ITEM_NONE"]);
    assert_eq!(g.vars.get("VAR_RESULT"), 2, "old Unown placeholder has no normal imported stats");
    assert_eq!(g.party.len(), 2);
}

#[test]
fn species_numbers_selphy_request_is_native_and_old_save_migration_is_one_variable() {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    for (name, native) in [("SPINDA",308), ("DEOXYS",410), ("CHIMECHO",411)] {
        g.dex_seen = vec![name.into()];
        g.vars.set("VAR_RESORT_GORGEOUS_REQUESTED_MON", 0);
        g.sample_selphy_request();
        assert_eq!(g.vars.get("VAR_RESORT_GORGEOUS_REQUESTED_MON"), native);
        assert_eq!(g.script_strings[0], name);
        let saved = g.to_save();
        assert!(saved.selphy_request_is_native);
        let mut loaded = FireRedGame::new(&saved.map).unwrap();
        loaded.load_save(&saved);
        assert_eq!(loaded.vars.get("VAR_RESORT_GORGEOUS_REQUESTED_MON"), native);
    }
    g.vars.set("VAR_RESORT_GORGEOUS_REQUESTED_MON", 385);
    g.vars.set("VAR_TRAINER_CARD_MON_ICON_1", 385);
    let mut old = g.to_save();
    old.selphy_request_is_native = false;
    let mut loaded = FireRedGame::new(&old.map).unwrap();
    loaded.load_save(&old);
    assert_eq!(loaded.vars.get("VAR_RESORT_GORGEOUS_REQUESTED_MON"), 410);
    assert_eq!(loaded.vars.get("VAR_TRAINER_CARD_MON_ICON_1"), 385);
    let rewritten = loaded.to_save();
    assert!(rewritten.selphy_request_is_native);
    loaded.load_save(&rewritten);
    assert_eq!(loaded.vars.get("VAR_RESORT_GORGEOUS_REQUESTED_MON"), 410);
}

#[test]
fn species_numbers_daycare_withdrawals_return_native_not_national() {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    g.party.clear();
    g.daycare = Some(firered_data::save::DaycareSlot {
        mail: None,
        mon: firered_data::Mon::new(&g.pokedex, "CHIMECHO", 20, &[]), steps: 0,
    });
    assert_eq!(g.value_special("TakePokemonFromRoute5Daycare"), Some(411));
    assert_eq!(g.party[0].species, "CHIMECHO");
    g.daycare_four_island = Some(firered_data::save::DaycareSlot {
        mail: None,
        mon: firered_data::Mon::new(&g.pokedex, "SPINDA", 20, &[]), steps: 0,
    });
    g.vars.set("VAR_0x8004", 0);
    assert_eq!(g.value_special("TakePokemonFromDaycare"), Some(308));
    assert_eq!(g.party[1].species, "SPINDA");
}
