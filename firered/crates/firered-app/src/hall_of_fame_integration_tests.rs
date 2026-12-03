//! State ownership around the original induction callback. The per-Game
//! test writer captures payloads; runtime QA separately exercises fixed-slot
//! disk/browser writes without touching the user's slot.
use super::*;

fn room() -> FireRedGame {
    let mut game = FireRedGame::new("PokemonLeague_HallOfFame").unwrap();
    game.vars.set("VAR_TEMP_1", 1); // this test explicitly calls the special
    game.story_flags.extend(["oak_intro_seen".into(), "pika_intro_seen".into(), "starter_chosen".into()]);
    game.player_name = "LEAF".into();
    game.player_female = true;
    game.trainer_id = 0x87654321;
    let mut lead = Mon::new(&game.pokedex, "CHARIZARD", 58, &["EMBER", "FLY"]);
    lead.hp = 1;
    lead.ot_id = 0x12345678;
    lead.personality = 0xabcdef01;
    lead.nickname = "FLARE".into();
    let mut egg = Mon::new(&game.pokedex, "TOGEPI", 5, &["GROWL"]);
    egg.is_egg = true;
    let mut veteran = Mon::new(&game.pokedex, "LAPRAS", 55, &["SURF"]);
    veteran.champion_ribbon = true;
    game.party = vec![lead, egg, veteran];
    game.play_frames = 60 * (3600 + 120 + 3);
    game
}

fn idle_until(game: &mut FireRedGame, predicate: impl Fn(&FireRedGame) -> bool) {
    for _ in 0..6000 {
        if predicate(game) { return; }
        game.update(&InputState::new());
    }
    panic!("induction did not reach the expected callback: {:?}",
        game.hall_of_fame_screen.as_ref().map(|screen| screen.debug_state()));
}

#[test]
fn hall_of_fame_forced_save_captures_full_team_before_exterior_and_uses_own_counter() {
    let mut game = room();
    let restore = game.last_heal_warp;
    game.game_stats.set("GAME_STAT_SAVED_GAME", 12);
    game.enter_hall_of_fame();
    assert_eq!(game.map.name(), "PokemonLeague_HallOfFame");
    assert!(game.hall_of_fame.is_empty(), "InitTeamSaveData has not run during InitHof");
    assert!(game.party[0].champion_ribbon);
    assert!(!game.party[1].champion_ribbon, "eggs do not earn the Champion Ribbon");
    assert_eq!(game.game_stats.get("GAME_STAT_RECEIVED_RIBBONS"), 1);
    assert_eq!(game.last_heal_warp, restore, "the continue warp is a separate owner");
    idle_until(&mut game, |g| !g.hof_test_saves.is_empty());
    assert_eq!(game.hof_test_saves.len(), 1);
    let saved = SaveState::from_json(&game.hof_test_saves[0]).unwrap();
    assert_eq!(saved.map, "PokemonLeague_HallOfFame");
    assert_eq!(saved.game_stats.iter().find(|(name, _)| name == "GAME_STAT_ENTERED_HOF").unwrap().1, 1);
    assert_eq!(game.game_stats.get("GAME_STAT_SAVED_GAME"), 12);
    assert!(saved.continue_game_warp_status);
    assert_eq!(saved.continue_game_warp.unwrap().map(), Some("PalletTown"));
    let team = saved.hall_of_fame_records[0].unwrap();
    assert_eq!(team.mons[0].species_name(&game.pokedex).as_deref(), Some("CHARIZARD"));
    assert_eq!((team.mons[0].ot_id, team.mons[0].personality, team.mons[0].level), (0x12345678, 0xabcdef01, 58));
    assert_eq!(team.mons[0].nickname_text(), "FLARE");
    assert_eq!(team.mons[1].species_name(&game.pokedex).as_deref(), Some("EGG"));
    assert_eq!(game.hall_of_fame.len(), 1);
    assert!(game.hall_of_fame_screen.is_some(), "the forced save precedes induction");
    assert!(game.cutscene.is_none());
    assert!(saved.play_frames < game.play_frames, "the main-loop play clock keeps running after the write");
}

#[test]
fn hall_of_fame_repeat_entry_awards_only_new_ribbons_and_keeps_first_time() {
    let mut game = room();
    game.enter_hall_of_fame();
    idle_until(&mut game, |g| !g.hof_test_saves.is_empty());
    let first = game.game_stats.get("GAME_STAT_FIRST_HOF_PLAY_TIME");
    game.enter_hall_of_fame();
    idle_until(&mut game, |g| g.hof_test_saves.len() == 2);
    assert_eq!(game.game_stats.get("GAME_STAT_RECEIVED_RIBBONS"), 1);
    assert_eq!(game.game_stats.get("GAME_STAT_FIRST_HOF_PLAY_TIME"), first);
    assert_eq!(game.game_stats.get("GAME_STAT_ENTERED_HOF"), 2);
    assert_eq!(game.hall_of_fame_records.len(), 2);
    game.party[2].champion_ribbon = false;
    game.enter_hall_of_fame();
    assert_eq!(game.game_stats.get("GAME_STAT_RECEIVED_RIBBONS"), 2);
}

#[test]
fn hall_of_fame_failed_attempts_retry_same_record_and_keep_play_clock_running() {
    let mut game = room();
    game.game_stats.set("GAME_STAT_ENTERED_HOF", 997);
    game.hof_test_save_outcomes.extend([
        Err("host atomic write denied".into()),
        Err("host atomic write denied".into()),
        Ok(()),
    ]);
    game.enter_hall_of_fame();
    idle_until(&mut game, |g| g.hof_test_saves.len() == 3);
    assert_eq!(game.hall_of_fame_records.len(), 1, "retries never append another induction");
    assert_eq!(game.game_stats.get("GAME_STAT_ENTERED_HOF"), 999, "each write attempt is counted, capped at 999");
    let snapshots: Vec<_> = game.hof_test_saves.iter().map(|raw| SaveState::from_json(raw).unwrap()).collect();
    assert!(snapshots[1].play_frames > snapshots[0].play_frames, "backup checking still advances the play clock");
    assert_eq!(snapshots[0].hall_of_fame_records, snapshots[2].hall_of_fame_records);
    assert_eq!(game.map.name(), "PokemonLeague_HallOfFame");
    assert!(game.credits.is_none());
}

#[test]
fn hall_of_fame_continue_consumes_only_ram_status_and_fresh_loads_destination() {
    let mut source = room();
    source.vars.set("VAR_TEMP_1", 42);
    source.continue_game_warp = Some(Default::default());
    source.continue_game_warp_status = true;
    let persisted = source.to_save();
    let untouched = persisted.to_json();
    let mut loaded = FireRedGame::new("CeruleanCity").unwrap();
    loaded.load_save(&persisted);
    assert_eq!(loaded.map.name(), "PalletTown");
    assert_eq!(loaded.actor.tile(), (6, 8));
    assert_eq!(loaded.actor.facing(), Direction::Down);
    assert_eq!(loaded.vars.get("VAR_TEMP_1"), 0, "fresh load clears the source's TEMP block");
    assert!(!loaded.continue_game_warp_status);
    assert_eq!(loaded.continue_game_warp, persisted.continue_game_warp, "status consumption retains warp bytes");
    assert_eq!(persisted.to_json(), untouched, "Continue does not rewrite the saved slot");
    let next_save = loaded.to_save();
    loaded.load_save(&next_save);
    assert_eq!(loaded.map.name(), "PalletTown");
    assert!(!loaded.continue_game_warp_status);
    loaded.load_save(&persisted);
    assert_eq!(loaded.actor.tile(), (6, 8), "reset before the next SAVE re-reads the old on-disk status");
}

#[test]
fn hall_of_fame_legacy_count_migrates_without_fabricating_full_records() {
    let mut source = room();
    let mut saved = source.to_save();
    saved.hall_of_fame = vec![vec![("CHARIZARD".into(), 60)]; 75];
    saved.hall_of_fame_records.clear();
    saved.game_stats.retain(|(name, _)| name != "GAME_STAT_ENTERED_HOF");
    source.load_save(&saved);
    assert_eq!(source.game_stats.get("GAME_STAT_ENTERED_HOF"), 75);
    assert!(source.hall_of_fame_records.is_empty());
    assert_eq!(source.hall_of_fame.len(), 75, "load does not truncate a legacy history");
    source.update_lorelei_dolls();
    assert!(!source.has_flag("FLAG_HIDE_LORELEIS_HOUSE_NIDORAN_F_DOLL"));
    saved.game_stats.push(("GAME_STAT_ENTERED_HOF".into(), 4));
    source.load_save(&saved);
    assert_eq!(source.game_stats.get("GAME_STAT_ENTERED_HOF"), 4, "explicit native counter is authoritative");
}

#[test]
fn hall_of_fame_credits_end_requests_reset_without_live_warp_or_extra_save() {
    let mut game = room();
    game.set_flag("FLAG_DONT_SHOW_MAP_NAME_POPUP");
    let map = crate::credits_roll_map::CreditsMapScene::new(game.map.clone(), 0, 0);
    game.credits = Some(Box::new(CreditsScreen::closing_entry_for_test(game.player_female, map)));
    let source_map = game.map.name().to_string();
    idle_until(&mut game, |g| g.credits.as_deref().is_some_and(CreditsScreen::at_the_end));
    let mut input = InputState::new();
    input.press(GbButton::B);
    game.update(&input);
    assert!(game.credits.is_some(), "B cannot leave the original WAITBUTTON state");
    for _ in 0..602 {
        if game.soft_reset_requested { break; }
        game.update(&InputState::new());
    }
    assert!(game.soft_reset_requested, "600-frame timeout also reaches SoftReset");
    assert_eq!(game.map.name(), source_map, "credits do not warp the live state home");
    assert!(!game.has_flag("FLAG_DONT_SHOW_MAP_NAME_POPUP"));
    assert!(game.hof_test_saves.is_empty(), "credits do not overwrite the induction's forced save");
    game.sfx.enable_external_audio();
    let mut fresh = game.take_soft_reset().expect("outer owner consumes one reset request");
    assert!(game.take_soft_reset().is_none());
    assert!(fresh.party.is_empty());
    assert!(fresh.hall_of_fame.is_empty());
    assert_eq!(fresh.play_frames, 0, "RAM is reset; title loads the persisted snapshot later");
    assert_eq!((fresh.rng.state(), fresh.rng.calls()), (0, 0));
    assert!(fresh.sfx.take_audio_commands().iter().any(|command|
        matches!(command, crate::sfx::AudioCommand::StopAll)), "browser output stays attached to the new bus");
    let mut boot = crate::boot::BootScreens::new(fresh);
    let mut callbacks = 0;
    while boot.update(&InputState::new()).is_none() {
        callbacks += 1;
        assert!(callbacks < 2000, "full copyright/intro chain must hand over to title");
    }
    assert!(callbacks > 1000, "full reset includes the boot chain rather than directly resuming field");
}
