// Candidate child of game.rs. Fixture seeding is confined to setup; all flow
// below uses actual Game.update input and its real audio/VBlank services.
use super::*;
use dotzuki_renderer::input::{GbButton, InputState};
fn fixture() -> FireRedGame {
    let mut game = FireRedGame::new("Route1").unwrap();
    for flag in ["oak_intro_seen", "pika_intro_seen", "starter_chosen"] {
        game.story_flags.push(flag.into());
    }
    game.set_flag("FLAG_SYS_POKEMON_GET");
    game.set_flag("FLAG_SYS_POKEDEX_GET");
    game.player_name = "RED".into();
    game.rival_name = "BLUE".into();
    game.text_speed = 2;
    game.party = vec![firered_data::Mon::new(
        &game.pokedex,
        "BLASTOISE",
        70,
        &["TACKLE"],
    )];
    game.bag = firered_data::Bag::default();
    game.bag.add("MASTER_BALL", 1);
    game
}
fn frame(game: &mut FireRedGame, input: &InputState) {
    game.update(input);
}
fn idle(game: &mut FireRedGame) {
    frame(game, &InputState::new());
}
fn tap(game: &mut FireRedGame, button: GbButton) {
    idle(game);
    let mut pad = InputState::new();
    pad.press(button);
    frame(game, &pad);
    idle(game);
}
fn printer(game: &FireRedGame) -> Option<serde_json::Value> {
    game.battle.as_ref().and_then(|b| b.native_text_debug())
}
fn wait(game: &mut FireRedGame, label: &str, done: impl Fn(&FireRedGame) -> bool) {
    for _ in 0..12000 {
        if done(game) {
            return;
        }
        idle(game);
    }
    panic!("{label}: {:?}", game.debug_server_state());
}
fn prompt(game: &mut FireRedGame, id: u64) {
    wait(game, "actual native freshAB prompt", |g| {
        printer(g)
            .is_some_and(|p| p["string_id"].as_u64() == Some(id) && p["waiting_new_ab"] == true)
    });
}
#[test]
fn master_ball_gotcha_and_data_added_block_native_script_then_nickname_owns_a_separate_ready_gate()
{
    let mut game = fixture();
    game.start_wild_battle("HO_OH", 70);
    // Intro still uses the pre-existing legacy host in this capture-only
    // patch. This input helper is not an opening/original-timing assertion.
    for _ in 0..12000 {
        if game
            .battle
            .as_ref()
            .is_some_and(|b| b.debug_phase() == "menu")
        {
            break;
        }
        tap(&mut game, GbButton::B);
    }
    wait(&mut game, "legacy opening action menu", |g| {
        g.battle.as_ref().is_some_and(|b| b.debug_phase() == "menu")
    });
    tap(&mut game, GbButton::Right);
    tap(&mut game, GbButton::A);
    wait(&mut game, "actual battle bag", |g| {
        g.battle.as_ref().is_some_and(|b| b.debug_phase() == "bag")
    });
    tap(&mut game, GbButton::Right); // actual POCKET_POKE_BALLS tab.
    assert_eq!(game.battle.as_ref().unwrap().bag_state.pocket, 1);
    tap(&mut game, GbButton::A); // MASTER BALL -> USE.
    assert!(game.battle.as_ref().unwrap().bag_state.menu.is_some());
    tap(&mut game, GbButton::A);
    prompt(&mut game, 267);
    let before = game.dex_caught.clone();
    let captures = game.game_stats.get("GAME_STAT_POKEMON_CAPTURES");
    for _ in 0..200 {
        idle(&mut game);
    }
    assert_eq!(printer(&game).unwrap()["string_id"], 267);
    assert_eq!(game.dex_caught, before);
    assert!(
        !before.iter().any(|s| s == "HO_OH"),
        "trysetcaught follows Gotcha's native paragraph"
    );
    tap(&mut game, GbButton::B);
    prompt(&mut game, 271);
    assert!(game.dex_caught.iter().any(|s| s == "HO_OH"));
    for _ in 0..200 {
        idle(&mut game);
    }
    assert_eq!(printer(&game).unwrap()["string_id"], 271);
    assert_eq!(game.party.len(), 1);
    assert!(
        game.battle.as_ref().unwrap().dex_info.is_none(),
        "displaydexinfo cannot precede DataAdded ACK"
    );
    tap(&mut game, GbButton::B);
    wait(&mut game, "nickname printer started", |g| {
        g.battle
            .as_ref()
            .is_some_and(|b| b.debug_phase() == "nickname_ask")
    });
    assert_eq!(printer(&game).unwrap()["input_ready"], false);
    // B while its plain EOS text prints accelerates text, never answers NO.
    tap(&mut game, GbButton::B);
    assert_eq!(game.party.len(), 1);
    assert!(game
        .battle
        .as_ref()
        .is_some_and(|b| b.debug_phase() == "nickname_ask"));
    wait(
        &mut game,
        "native YES/NO creation and next input callback",
        |g| printer(g).is_some_and(|p| p["input_ready"] == true),
    );
    tap(&mut game, GbButton::B);
    wait(&mut game, "givecaught once", |g| g.party.len() == 2);
    assert_eq!(game.party[1].species, "HO_OH");
    assert_eq!(game.party[1].pokeball, 1);
    assert_eq!(game.game_stats.get("GAME_STAT_POKEMON_CAPTURES"), captures);
    assert_eq!(game.bag.count("MASTER_BALL"), 0);
}
