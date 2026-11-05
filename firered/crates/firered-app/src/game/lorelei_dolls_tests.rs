use super::*;
use std::io::Read;

#[test]
fn lorelei_original_c_all_counter_boundaries_and_hidden_flag_masks() {
    let mut raw = Vec::new();
    flate2::read::GzDecoder::new(&include_bytes!("../../../../assets/lorelei_dolls_native/cases.bin.gz")[..])
        .read_to_end(&mut raw).unwrap();
    assert_eq!(raw.len(), 58_624 * 7);
    let provenance: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../assets/lorelei_dolls_native/provenance.json")).unwrap();
    let names = provenance["flags"].as_array().unwrap().iter().map(|v|v.as_str().unwrap()).collect::<Vec<_>>();
    assert_eq!(FireRedGame::LORELEI_DOLLS.iter().map(|(flag,_)|*flag).collect::<Vec<_>>(), names);
    let mut g = FireRedGame::new("PalletTown").unwrap();
    g.vars.set("VAR_RESULT", 0x4567);
    let party = serde_json::to_value(&g.party).unwrap();
    let bag = g.bag.clone();
    for (index, row) in raw.chunks_exact(7).enumerate() {
        let clears = u32::from_le_bytes(row[..4].try_into().unwrap());
        g.game_stats.set("GAME_STAT_ENTERED_HOF", clears);
        let stored = g.game_stats.get("GAME_STAT_ENTERED_HOF");
        for (bit, (flag, _)) in FireRedGame::LORELEI_DOLLS.iter().enumerate() {
            if row[4] & (1 << bit) != 0 { g.set_flag(flag); } else { g.clear_flag(flag); }
        }
        assert_eq!(g.value_special("UpdateLoreleiDollCollection"), Some(0), "case {index}");
        let mask = FireRedGame::LORELEI_DOLLS.iter().enumerate().fold(0u8, |mask, (bit, (flag, _))| {
            mask | (u8::from(g.has_flag(flag)) << bit)
        });
        assert_eq!(mask, row[5], "C case {index}: count={clears} before={}", row[4]);
        assert_eq!(g.vars.get("VAR_RESULT"), 0x4567);
        assert_eq!(g.game_stats.get("GAME_STAT_ENTERED_HOF"), stored);
    }
    assert_eq!(serde_json::to_value(&g.party).unwrap(), party);
    assert_eq!(g.bag, bag);
}

#[test]
fn lorelei_collection_updates_only_on_her_house_transition_before_objects_spawn() {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    g.game_stats.set("GAME_STAT_ENTERED_HOF", 199);
    g.vars.set("VAR_RESULT", 0x4567);
    g.enter_map("ViridianCity", 20, 20);
    for (flag, _) in FireRedGame::LORELEI_DOLLS {
        assert!(g.has_flag(flag), "unrelated map must not unlock {flag}");
    }
    assert!(firered_data::object_scripts::is_map_script_runnable("FourIsland_LoreleisHouse", "on_transition"), "the original special/end closure must be admitted");
    g.enter_map("FourIsland_LoreleisHouse", 5, 5);
    for (flag, threshold) in FireRedGame::LORELEI_DOLLS {
        assert_eq!(g.has_flag(flag), *threshold > 199, "{flag}");
    }
    assert_eq!(g.vars.get("VAR_RESULT"), 0x4567);
    assert!(g.npcs.iter().any(|n|!n.hidden && n.sprite_name == "meowth"));
    assert!(!g.npcs.iter().any(|n|!n.hidden && n.sprite_name == "lapras"));
    g.game_stats.set("GAME_STAT_ENTERED_HOF", 0);
    g.enter_map("FourIsland_LoreleisHouse", 5, 5);
    assert!(!g.has_flag("FLAG_HIDE_LORELEI_HOUSE_MEOWTH_DOLL"), "never re-hide an unlocked doll");
    assert!(g.has_flag("FLAG_HIDE_LORELEIS_HOUSE_LAPRAS_DOLL"));
}

#[test]
fn lorelei_legacy_continue_does_not_replay_transition_or_clear_saved_hidden_flags() {
    let mut g = FireRedGame::new("FourIsland_LoreleisHouse").unwrap();
    g.teleport(5, 5);
    g.game_stats.set("GAME_STAT_ENTERED_HOF", 200);
    let mut save = g.to_save();
    save.field_objects = None; // legacy JSON without the ObjectEvent snapshot
    let mut restored = FireRedGame::new("PalletTown").unwrap();
    restored.load_save(&save);
    for (flag, _) in FireRedGame::LORELEI_DOLLS {
        assert!(restored.has_flag(flag), "Continue must preserve {flag}");
    }
}

#[test]
fn ereader_room_transition_only_sets_qualified_graphics_without_admitting_challenge() {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    g.vars.set("VAR_OBJ_GFX_ID_0", 255);
    g.vars.set("VAR_RESULT", 0x4567);
    let party = serde_json::to_value(&g.party).unwrap();
    let record = g.ereader_trainer.clone();
    assert!(firered_data::object_scripts::is_map_script_runnable("SevenIsland_House_Room2", "on_transition"));
    assert!(!firered_data::object_scripts::is_map_script_runnable("SevenIsland_House_Room2", "on_frame"));
    g.enter_map("SevenIsland_House_Room2", 5, 5);
    assert_eq!(g.vars.get("VAR_OBJ_GFX_ID_0"),
        firered_data::events::graphics_number("OBJ_EVENT_GFX_YOUNGSTER").unwrap());
    assert_eq!(g.vars.get("VAR_RESULT"), 0x4567);
    assert_eq!(serde_json::to_value(&g.party).unwrap(), party);
    assert_eq!(g.ereader_trainer, record, "graphics initialization must not rewrite the saved trainer");
    assert!(g.battle.is_none() && g.pending_encounter.is_none());
}
