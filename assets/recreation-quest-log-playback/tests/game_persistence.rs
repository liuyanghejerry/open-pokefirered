//! Integration tests for RAM-only scene restoration. The only disk writes in
//! this module target a uniquely named private temp directory, never save.json
//! in the process working directory. Natural fixed-slot rereads are exercised
//! by the separately qualified native/Web Continue workflows.
use super::*;
use firered_data::quest_log::{NativeScene, SavedScenes, SceneBank, SCENE_BYTES};

fn game() -> FireRedGame {
    FireRedGame::new("PalletTown").unwrap()
}
fn value(g: &FireRedGame) -> serde_json::Value {
    serde_json::to_value(g.to_save()).unwrap()
}
fn recorded_scene() -> NativeScene {
    NativeScene::from_bytes(include_bytes!(
        "../../../firered/docs/regression-quest-log-rom/pallet_scene.bin"
    ))
    .unwrap()
}
fn one_scene(save: &mut SaveState) {
    let mut bank = SceneBank::default();
    bank.begin(recorded_scene());
    bank.end_scene();
    save.quest_log = Some(SavedScenes::from_bank(&bank));
}
fn seeded_save() -> SaveState {
    let mut g = game();
    g.player_name = "LEAF".into();
    g.rival_name = "BLUE".into();
    g.player_female = true;
    g.party = vec![
        firered_data::Mon::new(&g.pokedex, "DEOXYS", 35, &["PSYCHIC"]),
        firered_data::Mon::new(&g.pokedex, "NIDORAN_F", 12, &["TACKLE"]),
    ];
    g.party[1].is_egg = true;
    g.pc_boxes = (0..14)
        .map(firered_data::save::PcBox::new_default)
        .collect();
    g.pc_boxes[13].name = "MEADOW".into();
    let mon = firered_data::Mon::new(&g.pokedex, "UNOWN", 17, &["HIDDEN_POWER"]);
    assert!(g.pc_boxes[13].insert_slot(29, mon).is_ok());
    g.bag = Default::default();
    assert!(g.bag.add("POTION", 9));
    g.pc_items = Default::default();
    assert!(g.pc_items.add("ESCAPE_ROPE", 3));
    g.money = 98765;
    g.coins = 4321;
    g.berry_powder = 123456;
    g.set_flag("FLAG_SYS_NATIONAL_DEX");
    g.vars.set("VAR_NATIONAL_DEX", 0x6258);
    g.national_dex_magic = 0xB9;
    g.dex_seen = vec!["DEOXYS".into(), "UNOWN".into()];
    g.dex_caught = g.dex_seen.clone();
    g.play_frames = 678901;
    g.to_save()
}

#[test]
fn quest_log_game_no_scene_takes_real_ordinary_continue_branch() {
    let mut save = seeded_save();
    save.quest_log = Some(SavedScenes::from_bank(&SceneBank::default()));
    let mut expected = game();
    expected.load_save(&save);
    // The ordinary ReturnToFieldLocal callback freezes the loaded objects
    // until the saved map has faded in.
    expected.start_saved_field_warp_exit(true, true);
    let mut actual = game();
    assert!(!actual.start_continue_playback_or_warp(&save));
    actual.finish_local_continue(&save);
    assert!(actual.quest_log_playback.is_none());
    assert!(actual.quest_log_field.pending.is_none());
    assert_eq!(actual.quest_log_field.reads, 0);
    assert_eq!(
        value(&actual),
        value(&expected),
        "zero scenes must not replace ordinary Continue with a fake final recap"
    );
}

#[test]
fn quest_log_game_scene_only_mutates_ram_and_reconstructs_recorded_world() {
    let mut save = seeded_save();
    one_scene(&mut save);
    let before = serde_json::to_value(&save).unwrap();
    let snapshot = recorded_scene().snapshot();
    let mut actual = game();
    assert!(actual.start_continue_playback_or_warp(&save));
    assert!(actual.quest_log_playback.is_some());
    assert!(actual.quest_log_loader_callback());
    assert!(
        actual.quest_log_field.error.is_none(),
        "{:?}",
        actual.quest_log_field.error
    );
    assert_eq!(actual.flags.native_snapshot(), snapshot.flags);
    assert_eq!(actual.vars.native_snapshot(), snapshot.vars);
    assert!(
        actual.bag.slots.is_empty(),
        "ClearBag is a source replay operation"
    );
    assert!(
        actual.pc_items.slots.is_empty(),
        "ClearPCItemSlots is a source replay operation"
    );
    assert_eq!(
        serde_json::to_value(&save).unwrap(),
        before,
        "the scene must not edit the authoritative save input"
    );
    assert_eq!(
        actual.quest_log_field.reads, 0,
        "recorded scenes are RAM loads, not fixed-slot writes"
    );
    assert_eq!(actual.quest_log.scenes()[0].bytes().len(), SCENE_BYTES);
}

#[test]
fn quest_log_game_saved_restore_uses_fresh_private_payload_and_all_persistent_fields() {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "firered-ql-restore-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir(&path).unwrap();
    let slot = path.join("private-slot.json");
    let mut first = seeded_save();
    one_scene(&mut first);
    let mut actual = game();
    assert!(actual.start_continue_playback_or_warp(&first));
    actual.quest_log_loader_callback();
    assert!(actual.bag.slots.is_empty());
    // A different legitimate slot value appears after playback began. The
    // final native owner must not use its old RAM copy or the scene snapshot.
    let mut final_save = first.clone();
    final_save.money = 1234;
    final_save.coins = 77;
    final_save.player_name = "RED".into();
    final_save.national_dex_magic = Some(0);
    final_save.party[0].nickname = "ATTACK".into();
    let payload = serde_json::to_string(&final_save).unwrap();
    crate::storage::write_save_at(&slot, &payload).unwrap();
    let fresh =
        SaveState::from_json(&crate::storage::read_save_at(&slot).unwrap().unwrap()).unwrap();
    actual.restore_quest_log_saved_field(&fresh);
    let mut expected = game();
    expected.load_save(&final_save);
    // FieldCB2_QuestLogFinalScene follows the reread with this native exit
    // owner, which may freeze the live ObjectEvent animation backups.
    expected.start_quest_log_warp_exit(true);
    assert_eq!(value(&actual),value(&expected),"the final callback restores the complete ordinary-save projection, not a narrow party/bag subset");
    assert_eq!(
        std::fs::read_to_string(&slot).unwrap(),
        payload,
        "replay restoration never writes its mutated RAM to the slot"
    );
    std::fs::remove_file(slot).unwrap();
    std::fs::remove_dir(path).unwrap();
}

#[test]
fn quest_log_game_replay_retains_legacy_national_magic_and_source_party_clear_indices() {
    let mut save = seeded_save();
    one_scene(&mut save);
    save.national_dex_magic = None;
    let mut actual = game();
    assert!(actual.start_continue_playback_or_warp(&save));
    assert_eq!(
        actual.national_dex_magic, 0xB9,
        "legacy migration must also apply before scene callbacks"
    );
    actual.party = (0..5)
        .map(|_| firered_data::Mon::new(&actual.pokedex, "PIDGEY", 2, &["TACKLE"]))
        .collect();
    actual.vars.set("VAR_QUEST_LOG_MON_COUNTS", 3 << 12);
    actual.reset_quest_log_pokemon_counts();
    assert_eq!(
        actual.party.len(),
        4,
        "original clears physical slot5(empty) then4, not a logical truncate to3"
    );
}
