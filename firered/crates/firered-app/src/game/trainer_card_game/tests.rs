//! Real portable Game callbacks, with isolated in-memory unit fixtures.
//! These tests never touch the fixed save slot and are not a fresh-story run.
use super::*;

fn game() -> FireRedGame {
    let mut game = FireRedGame::new("ViridianCity_PokemonCenter_1F").unwrap();
    game.player_name = "LEAF".into();
    game.player_female = true;
    game.story_flags.extend(["oak_intro_seen".into(), "pika_intro_seen".into(), "starter_chosen".into()]);
    game.set_flag("FLAG_SYS_POKEMON_GET");
    game.set_flag("FLAG_SYS_SAW_HELP_SYSTEM_INTRO");
    game.party = vec![Mon::new(&game.pokedex, "CHARMANDER", 5, &["SCRATCH"])];
    game.teleport(11, 2);
    game.script_run = None;
    game.cutscene = None;
    game.dialogue = None;
    game.reset_map_name_popup();
    game.help.save_status = 1;
    game.help.enable(false);
    game
}
fn key(button: GbButton) -> InputState {
    let mut input = InputState::new(); input.press(button); input
}
fn idle(game: &mut FireRedGame, frames: usize) {
    for _ in 0..frames { game.update_processed(&InputState::new()); }
}
fn wait(game: &mut FireRedGame, ready: impl Fn(&FireRedGame) -> bool) {
    for _ in 0..400 {
        if ready(game) { return; }
        idle(game, 1);
    }
    panic!("card/field callback did not reach the expected boundary: {}", game.debug_server_state());
}
fn open(game: &mut FireRedGame) {
    game.update_processed(&key(GbButton::Start));
    wait(game, |game| game.menu.as_ref().is_some_and(|menu| !menu.root_locked()));
    let row = game.menu.as_ref().unwrap().root_items().iter().position(|&row| row == "PLAYER").unwrap();
    while game.menu.as_ref().unwrap().cursor != row {
        game.update_processed(&key(GbButton::Down)); idle(game, 1);
    }
    game.update_processed(&key(GbButton::A));
    assert!(game.trainer_card.is_none(), "A starts a field fade; it cannot run Init0 too");
    assert!(game.trainer_card_entry.is_some());
    assert!(game.menu.as_ref().unwrap().menu_entry.is_none(), "no old guessed 53-frame loader");
    wait(game, |game| game.trainer_card.is_some());
    assert_eq!(game.trainer_card.as_ref().unwrap().debug_state()["callback"], 0,
        "ShowPlayerTrainerCard only installs CB2; Init0 belongs to the next callback");
    wait(game, |game| game.trainer_card.as_ref().is_some_and(|card| card.input_ready()));
    assert_eq!(game.help.context, 10);
}
fn saved_except_clock(game: &FireRedGame) -> serde_json::Value {
    let mut save = serde_json::to_value(game.to_save()).unwrap();
    save.as_object_mut().unwrap().remove("play_frames"); save
}

#[test]
fn trainer_card_game_snapshot_uses_real_flags_native_dex_mapping_stats_and_saved_records() {
    let mut game = game();
    game.trainer_id = 0xabcd_1234;
    game.set_flag("FLAG_SYS_POKEDEX_GET");
    game.set_flag("FLAG_SYS_NATIONAL_DEX");
    game.vars.set("VAR_NATIONAL_DEX", 0x6258);
    game.national_dex_magic = 0xB9;
    game.defeated_trainers = badge_flags_game::BADGES.iter().map(|(leader, _)| (*leader).into()).collect();
    game.set_flag("FLAG_BADGE01_GET");
    game.dex_caught = vec!["BULBASAUR".into(), "DEOXYS".into(), "BULBASAUR".into()];
    game.dex_seen = game.dex_caught.clone();
    game.game_stats.set("GAME_STAT_ENTERED_HOF", 1);
    game.game_stats.set("GAME_STAT_FIRST_HOF_PLAY_TIME", (123 << 16) | (45 << 8) | 56);
    game.berry_picking_best = 200; game.pokemon_jump_best = 201;
    game.vars.set("VAR_TRAINER_CARD_MON_ICON_1", 30027);
    game.vars.set("VAR_HOF_BRAG_STATE", 4);
    let before = saved_except_clock(&game);
    let card = game.generated_trainer_card();
    assert_eq!(card.trainer_id, 0x1234);
    assert_eq!(card.caught_mons, 2, "deduplicated original Dex flags, including No.386");
    assert_eq!(card.stars, 2, "HOF debut plus minigame pair, without a fabricated Dex star");
    assert_eq!(card.badges, [true,false,false,false,false,false,false,false], "defeated leaders do not grant badge flags");
    assert_eq!(card.mon_species[0], 439);
    assert_eq!(card.stickers[0], 4);
    assert_eq!(card.hof_debut, crate::trainer_card_data::HofDebut { hours:123, minutes:45, seconds:56 });
    assert_eq!(saved_except_clock(&game), before, "generating a card is read-only");
    let saved = game.to_save(); game.load_save(&saved);
    assert_eq!((game.berry_picking_best, game.pokemon_jump_best), (200,201));
}

#[test]
fn trainer_card_game_owns_callbacks_ignores_start_and_restores_input_only_after_field_fade() {
    let mut game = game(); open(&mut game);
    let saved = saved_except_clock(&game);
    let frames = game.play_frames;
    let npc_positions: Vec<_> = game.npcs.iter().map(|npc| (npc.px,npc.py,npc.animation.image)).collect();
    game.update_processed(&key(GbButton::Start)); idle(&mut game, 120);
    assert!(game.trainer_card.as_ref().unwrap().input_ready());
    assert!(!game.trainer_card.as_ref().unwrap().on_back());
    assert_eq!(game.play_frames, frames + 121);
    assert_eq!(saved_except_clock(&game), saved);
    assert_eq!(game.npcs.iter().map(|npc| (npc.px,npc.py,npc.animation.image)).collect::<Vec<_>>(), npc_positions);
    game.update_processed(&key(GbButton::A));
    wait(&mut game, |game| game.trainer_card.as_ref().is_some_and(|card| card.input_ready() && card.on_back()));
    assert_eq!(game.help.context, 11);
    game.update_processed(&key(GbButton::B));
    wait(&mut game, |game| game.trainer_card.as_ref().is_some_and(|card| card.input_ready() && !card.on_back()));
    assert_eq!(game.help.context, 10);
    game.update_processed(&key(GbButton::B));
    let row = game.menu.as_ref().unwrap().root_items().iter().position(|&row| row == "PLAYER").unwrap();
    let draw_callbacks = 5 + (game.menu.as_ref().unwrap().root_items().len() + 1) / 2;
    let mut states = Vec::new();
    for _ in 0..160 {
        if let Some(returning) = &game.trainer_card_return { states.push(returning.state); }
        if game.trainer_card.is_none() && game.trainer_card_return.is_none() { break; }
        game.update_processed(&key(GbButton::Down));
    }
    assert!(game.trainer_card.is_none() && game.trainer_card_return.is_none());
    for state in [-1,0,1,2,4] { assert_eq!(states.iter().filter(|&&value| value == state).count(),1,"return boundary {state}"); }
    assert_eq!(states.iter().filter(|&&state| state == 3).count(), draw_callbacks + 1);
    assert!(states.contains(&5));
    assert_eq!(states.iter().filter(|&&state| state == 6).count(), 1, "the newly created menu task initializes without reading input");
    assert_eq!(game.menu.as_ref().unwrap().state, crate::battle::MenuState::Root);
    assert_eq!(game.menu.as_ref().unwrap().cursor, row, "held input was blocked through the field fade");
    assert_eq!(game.help.context, 16, "original Pokémon Center field context");
    idle(&mut game, 1); game.update_processed(&key(GbButton::Down));
    assert_eq!(game.menu.as_ref().unwrap().cursor, row + 1, "normal START input is restored");
    game.update_processed(&key(GbButton::A));
    assert!(game.save_dialog.is_some(), "SAVE is actionable without writing the slot in this unit test");
}

#[test]
fn trainer_card_game_help_suspends_card_tasks_and_vblank_but_not_the_running_play_clock() {
    let mut game = game(); open(&mut game);
    let mut frame = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
    game.draw(&mut frame);
    let card_before = game.trainer_card.as_ref().unwrap().debug_state();
    let clock = game.play_frames;
    game.update_processed(&key(GbButton::R));
    assert_ne!(game.help.video_state, 0);
    let paused = game.trainer_card.as_ref().unwrap().debug_state();
    assert_eq!(paused["callback"], card_before["callback"], "HELP suppresses CB2 immediately");
    assert_eq!(paused["vblanks"].as_u64().unwrap(), card_before["vblanks"].as_u64().unwrap()+1,
        "the interrupt preceding the R read still belongs to the card");
    idle(&mut game, 80);
    assert_eq!(game.trainer_card.as_ref().unwrap().debug_state(), paused);
    assert_eq!(game.play_frames, clock + 81);
    assert_eq!(game.help.context, 10);
    game.update_processed(&key(GbButton::R));
    wait(&mut game, |game| game.help.video_state == 0);
    assert!(game.trainer_card.as_ref().unwrap().input_ready());
    assert!(!game.trainer_card.as_ref().unwrap().on_back());
}

#[test]
fn trainer_card_game_vblank_precedes_cpu_window_and_matches_actual_original_rom_scanline_latch() {
    let mut game = game(); open(&mut game);
    game.update_processed(&key(GbButton::A));
    let view = game.trainer_card.as_ref().unwrap().visual_state();
    assert_eq!(view.win0_v, [7,153]);
    assert_eq!(view.scanline_offsets, &[0;160], "the first flip CB2 cannot publish a future VBlank copy");
    idle(&mut game, 1);
    let view = game.trainer_card.as_ref().unwrap().visual_state();
    assert_eq!(view.win0_v, [14,146]);
    let expected = include_bytes!("../../../../../../assets/recreation-trainer-card/effects/rom_flip_cpu_top7.bin");
    let expected:Vec<u16> = expected.chunks_exact(2).map(|b|u16::from_le_bytes([b[0],b[1]])).collect();
    assert_eq!(view.scanline_offsets.as_slice(), expected.as_slice(), "original CPU top7, transferred next VBlank while current WIN0 reaches14");
    wait(&mut game, |game| game.trainer_card.as_ref().unwrap().visual_state().win0_v[0] == 49);
    let view = game.trainer_card.as_ref().unwrap().visual_state();
    let expected = include_bytes!("../../../../../../assets/recreation-trainer-card/effects/rom_flip_display_top42.bin");
    let expected:Vec<u16> = expected.chunks_exact(2).map(|b|u16::from_le_bytes([b[0],b[1]])).collect();
    assert_eq!(view.win0_v, [49,111]);
    assert_eq!(view.scanline_offsets.as_slice(), expected.as_slice(), "actual original ROM frame007 window49 uses displayed curve42");
}
