//! Controlled callback integration; natural script entry is tested separately.
use super::*;

fn fixture(mode: u8) -> FireRedGame {
    let mut g = FireRedGame::new("CeladonCity_GameCorner").unwrap();
    g.story_flags.extend(["oak_intro_seen".into(), "pika_intro_seen".into(), "starter_chosen".into()]);
    g.set_flag("FLAG_SYS_POKEMON_GET");
    g.set_flag("FLAG_SYS_SAW_HELP_SYSTEM_INTRO");
    g.teleport(4, 6); g.actor.set_facing(Direction::Right);
    g.script_run = None; g.cutscene = None; g.dialogue = None; g.reset_map_name_popup();
    g.help.save_status = 1; g.help.enable(false);
    g.button_mode = mode; g.coins = 100;
    g.begin_slot_machine(0);
    until(&mut g, |g| g.slots.as_ref().is_some_and(|m| m.betting_input_ready()));
    g
}
fn idle(g: &mut FireRedGame) { g.update_processed(&InputState::new()); }
fn key(g: &mut FireRedGame, key: GbButton) {
    let mut input = InputState::new(); input.press(key); g.update_processed(&input);
}
fn until(g: &mut FireRedGame, condition: impl Fn(&FireRedGame) -> bool) {
    for _ in 0..2000 { if condition(g) { return; } idle(g); }
    panic!("callback did not reach its observable boundary: {}", g.debug_slot_machine());
}

#[test]
fn slot_entry_retains_field_until_graphics_reset_after_first_palette_commit() {
    let mut g = FireRedGame::new("CeladonCity_GameCorner").unwrap();
    g.script_run = None; g.cutscene = None; g.reset_map_name_popup(); g.help.disable();
    g.dialogue = Some(Dialogue::new("Play the SLOTS?"));
    let frame = || FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160), Rgba::BLACK);
    let mut before = frame(); g.draw_game_frame(&mut before);
    g.begin_slot_machine(0);
    idle(&mut g);
    assert!(g.dialogue.is_some());
    let mut first = frame(); g.draw_game_frame(&mut first);
    assert_eq!(first.data, before.data, "GraphicsInit0 only changes the next CPU palette");
    idle(&mut g);
    assert!(g.dialogue.is_none());
    let mut reset = frame(); g.draw_game_frame(&mut reset);
    assert!(reset.data.chunks_exact(4).all(|p| p == [0,0,0,255]), "GraphicsInit1 resets the display after palette transfer");
}

#[test]
fn slot_callback_excludes_field_objects_and_tileset_tasks_but_keeps_outer_clock() {
    let mut g = fixture(1);
    let before: Vec<_> = g.npcs.iter().map(|n| (n.cooldown, n.walking_to, n.animation.number, n.animation.image, n.jump_z)).collect();
    let counters = g.tileset_anim_counters.clone();
    let tile = g.actor.tile(); let time = g.play_frames; let rng = g.rng.state();
    for _ in 0..64 { key(&mut g, GbButton::Left); }
    let after: Vec<_> = g.npcs.iter().map(|n| (n.cooldown, n.walking_to, n.animation.number, n.animation.image, n.jump_z)).collect();
    assert_eq!(before, after, "field objects have no callback while Slots owns CB2");
    assert_eq!(g.tileset_anim_counters, counters);
    assert_eq!(g.actor.tile(), tile);
    assert!(g.play_frames > time);
    assert_ne!(g.rng.state(), rng, "VBlank RNG continues outside CB2");
}

#[test]
fn slot_global_help_suspends_controller_and_restores_it_without_a_wager() {
    let mut g = fixture(0);
    key(&mut g, GbButton::R);
    assert_ne!(g.help.video_state, 0, "HELP mode shoulders retain the original global hook");
    assert_eq!(g.coins, 100); assert_eq!(g.slots.as_ref().unwrap().bet, 0);
    let frozen = g.debug_slot_machine(); let time = g.play_frames;
    for _ in 0..40 { idle(&mut g); assert_eq!(g.debug_slot_machine(), frozen); }
    assert!(g.play_frames > time);
    key(&mut g, GbButton::L);
    until(&mut g, |g| g.help.video_state == 0);
    assert_eq!(g.coins, 100);
    assert_eq!(g.slot_machine_callbacks, frozen["callbacks"].as_u64().unwrap() + 1);
}

#[test]
fn slot_lr_three_coin_bet_quit_refund_and_field_return_preserve_saved_party() {
    let mut g = fixture(1);
    let party = serde_json::to_value(g.to_save().party).unwrap();
    key(&mut g, GbButton::R);
    assert_eq!(g.help.video_state, 0);
    assert_eq!(g.coins, 97); assert_eq!(g.slots.as_ref().unwrap().bet, 3);
    // R starts the spin at the original next state; finish all three reels.
    for _ in 0..3 {
        until(&mut g, |g| g.slots.as_ref().unwrap().input_ready());
        key(&mut g, GbButton::A); idle(&mut g);
    }
    until(&mut g, |g| g.slots.as_ref().unwrap().betting_input_ready());
    let settled = g.coins;
    key(&mut g, GbButton::Down);
    until(&mut g, |g| g.slots.as_ref().unwrap().betting_input_ready());
    key(&mut g, GbButton::B);
    until(&mut g, |g| g.slots.as_ref().unwrap().input_ready());
    key(&mut g, GbButton::A);
    assert!(g.slot_machine_script_suspended());
    until(&mut g, |g| g.slots.is_none());
    assert!(g.slot_machine_return.is_some(), "cleanup still owns the saved callback and Local return");
    until(&mut g, |g| g.slot_machine_return.as_ref().is_some_and(|r| r.state == 5 && r.fade.as_ref().is_some_and(|f| !f.active())));
    idle(&mut g);
    assert!(g.slot_machine_return.as_ref().is_some_and(|r| r.weather_ready), "priority80 observes completion after priority10 has waited");
    idle(&mut g);
    assert!(!g.slot_machine_script_suspended(), "priority10 enables the script on the following callback");
    assert_eq!(g.coins, settled, "YES refunds only the unplayed bet");
    let saved = g.to_save();
    assert_eq!(serde_json::to_value(&saved.party).unwrap(), party);
    let mut loaded = FireRedGame::new("PalletTown").unwrap(); loaded.load_save(&saved);
    assert_eq!(loaded.coins, settled);
    assert!(loaded.slots.is_none()); assert!(loaded.slot_machine_return.is_none());
    assert_eq!(serde_json::to_value(loaded.to_save().party).unwrap(), party);
}
