//! Declared save-domain fixtures; all subsequent progress uses original
//! pc.inc, production callbacks and physical buttons. No audio device opens.
use super::*;
use super::super::{Direction, GbButton, InputState, Mon};
use serde_json::{json, Value};

fn game(national: bool) -> FireRedGame {
    let mut g = FireRedGame::new("ViridianCity_PokemonCenter_1F").unwrap();
    g.teleport(11, 2);
    g.actor.set_facing(Direction::Up);
    g.player_name = "RED".into();
    g.text_speed = 2;
    g.story_flags.extend(["oak_intro_seen", "pika_intro_seen", "starter_chosen"].map(str::to_owned));
    g.set_flag("FLAG_SYS_POKEDEX_GET");
    g.set_flag("FLAG_SYS_POKEMON_GET");
    g.party = vec![Mon::new(&g.pokedex, "CHARMANDER", 5, &["SCRATCH"])];
    g.dex_caught = vec!["CHARMANDER".into()];
    g.dex_seen = vec!["CHARMANDER".into(), "BULBASAUR".into()];
    if national {
        g.set_flag("FLAG_SYS_NATIONAL_DEX");
        g.national_dex_magic = 0xB9;
        g.vars.set("VAR_NATIONAL_DEX", 0x6258);
    }
    g
}
fn step(g: &mut FireRedGame, button: Option<GbButton>) {
    let mut input = InputState::new();
    if let Some(button) = button { input.press(button); }
    g.update(&input);
    assert!(g.dialogue.is_none(), "original PC and rating never create Dialogue");
    assert!(g.script_gaps.is_empty(), "{:?}", g.script_gaps);
}
fn tap(g: &mut FireRedGame, button: GbButton) {
    step(g, None);
    step(g, Some(button));
    step(g, None);
}
fn until(g: &mut FireRedGame, predicate: impl Fn(&FireRedGame) -> bool, confirm: bool) -> Vec<String> {
    let mut sources = Vec::new();
    for frame in 0..5000 {
        if let Some(source) = g.native_field_message.debug()["source"].as_str() {
            if sources.last().is_none_or(|last| last != source) { sources.push(source.to_owned()); }
        }
        if predicate(g) { return sources; }
        step(g, (confirm && frame % 8 == 0).then_some(GbButton::A));
    }
    panic!("PC callback did not finish: {:?}, {}", g.script_run.as_ref().map(|r| (&r.frames, &r.wait)), g.native_field_message.debug());
}
fn selector(g: &FireRedGame) -> bool {
    g.multichoice.as_ref().is_some_and(|m| m.row_labels().first() == Some(&"SOMEONE'S PC"))
}
fn open(g: &mut FireRedGame) {
    tap(g, GbButton::A);
    let sources = until(g, selector, true);
    assert!(sources.iter().any(|s| s == "Text_BootedUpPC"));
    assert_eq!(g.vars.get("VAR_RESULT"), 255);
    assert_eq!(g.help.context, 27);
    assert_eq!(g.script_run.as_ref().unwrap().wait, ScriptWait::Multichoice);
}
fn choose(g: &mut FireRedGame, row: usize) {
    assert!(selector(g));
    for _ in 0..row { tap(g, GbButton::Down); }
    tap(g, GbButton::A);
}
fn preserved(g: &FireRedGame) -> Value {
    json!({"party":g.party,"boxes":g.pc_boxes,"bag":g.bag,"money":g.money,
        "caught":g.dex_caught,"seen":g.dex_seen,"items":g.pc_items})
}

#[test]
fn pc_rating_accept_decline_and_cancel_return_through_original_script() {
    for national in [false, true] {
        for answer in [GbButton::A, GbButton::B] {
            let mut g = game(national);
            let old = preserved(&g);
            open(&mut g);
            choose(&mut g, 2);
            let intro = until(&mut g, |g| !g.native_field_message.debug()["yes_no"].is_null(), true);
            assert!(intro.iter().any(|s| s == "Text_AccessedProfOaksPC"));
            assert!(intro.iter().any(|s| s == "Text_HavePokedexRated"));
            // The original YESNO task has a five-callback input inhibit.
            for _ in 0..8 { step(&mut g, None); }
            tap(&mut g, answer);
            let sources = until(&mut g, selector, true);
            assert!(sources.iter().any(|s| s == "Text_ClosedLinkToProfOaksPC"));
            let rated = sources.iter().any(|s| s == "PokedexRating_Text_LessThan10");
            assert_eq!(rated, answer == GbButton::A);
            assert_eq!(sources.iter().any(|s| s == "PokedexRating_Text_NationalDexSeenXOwnedY"), rated && national);
            assert!(!g.has_flag("FLAG_OAKS_RATING_IS_VIA_PC"));
            assert!(!g.has_flag("FLAG_OAK_SAW_DEX_COMPLETION"));
            assert_eq!(g.help.context, 27);
            assert_eq!(g.multichoice.as_ref().unwrap().row_cursor(), 0);
            assert_eq!(preserved(&g), old);
            tap(&mut g, GbButton::B);
            until(&mut g, |g| g.script_run.is_none(), false);
            assert!(!g.script_lock);
            assert_eq!(g.help.context, 16);
        }
    }
}

#[test]
fn pc_storage_and_player_pc_exits_resume_the_same_original_terminal() {
    let mut g = game(false);
    let old = preserved(&g);
    open(&mut g);
    choose(&mut g, 0);
    until(&mut g, |g| g.field_pc.owns(Service::Storage), true);
    assert_eq!(g.script_run.as_ref().unwrap().wait, ScriptWait::PcService);
    for _ in 0..8 { step(&mut g, None); }
    tap(&mut g, GbButton::B);
    until(&mut g, selector, false);
    assert_eq!(g.help.context, 27);
    assert!(!g.field_pc.owns(Service::Storage));
    choose(&mut g, 1);
    until(&mut g, |g| g.native_mailbox.is_some(), true);
    for _ in 0..600 { step(&mut g, None); }
    tap(&mut g, GbButton::B);
    until(&mut g, selector, false);
    assert!(!g.field_pc.owns(Service::Player));
    assert_eq!(g.help.context, 27);
    assert_eq!(preserved(&g), old);
    choose(&mut g, 3); // Four-row pre-Champion selector's LOG OFF.
    until(&mut g, |g| g.script_run.is_none(), false);
    assert!(!g.script_lock);
}

#[test]
fn pc_service_missing_window_does_not_resume_waitstate() {
    let mut g = game(false);
    open(&mut g);
    choose(&mut g, 0);
    until(&mut g, |g| g.field_pc.owns(Service::Storage), true);
    // Declared resource-loss fixture: absence is never an exit callback.
    g.pc_menu = None;
    for _ in 0..40 { step(&mut g, None); }
    assert_eq!(g.script_run.as_ref().unwrap().wait, ScriptWait::PcService);
    assert!(g.script_lock);
}

#[test]
fn pc_complete_national_rating_sets_original_completion_flag_and_can_be_repeated() {
    let mut g = game(true);
    g.dex_caught = g.pokedex.species_names().into_iter()
        .filter(|name| g.pokedex.national_no(name).is_some_and(|n| (1..=386).contains(&n))).collect();
    g.dex_seen = g.dex_caught.clone();
    open(&mut g);
    for _ in 0..2 {
        choose(&mut g, 2);
        until(&mut g, |g| !g.native_field_message.debug()["yes_no"].is_null(), true);
        for _ in 0..8 { step(&mut g, None); }
        tap(&mut g, GbButton::A);
        let sources = until(&mut g, selector, true);
        assert!(sources.iter().any(|s| s == "PokedexRating_Text_Complete"));
        assert!(sources.iter().any(|s| s == "PokedexRating_Text_YouveCompletedDex"));
        assert!(g.has_flag("FLAG_OAK_SAW_DEX_COMPLETION"));
        assert!(!g.has_flag("FLAG_OAKS_RATING_IS_VIA_PC"));
        assert_eq!(g.help.context, 27);
    }
}

#[test]
fn pc_hall_of_fame_return_answer_resumes_original_oak_branch_and_help_context() {
    // An explicit persisted-bank unit fixture, isolated from normal saves.
    struct Files(std::path::PathBuf);
    impl Drop for Files { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }
    let files = Files(std::env::temp_dir().join(format!("firered-pc-bank-test-{}-{}", std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos())));
    std::fs::create_dir(&files.0).unwrap();
    crate::storage::set_save_directory(&files.0).unwrap();
    let mut g = game(false);
    g.set_flag("FLAG_SYS_GAME_CLEAR");
    let team = firered_data::hall_of_fame::HallOfFameTeam::from_party(&g.party, &g.pokedex);
    std::fs::write(files.0.join("save.json"), json!({"hall_of_fame_records":[team]}).to_string()).unwrap();
    open(&mut g);
    let old = preserved(&g);
    choose(&mut g, 3);
    until(&mut g, |g| g.hall_of_fame_pc.as_ref().is_some_and(|pc| pc.debug_state()["task"] == "HandleInput"), false);
    assert_eq!((g.help.context, g.help.context_backup), (31, 27));
    tap(&mut g, GbButton::B);
    until(&mut g, |g| g.pc_menu.as_ref().is_some_and(|pc| pc.hof_return_wait)
        && g.hall_of_fame_pc_return.is_none(), false);
    assert_eq!(g.help.context, 16, "return loader map context persists until the answer");
    tap(&mut g, GbButton::Down); tap(&mut g, GbButton::Down); tap(&mut g, GbButton::A);
    let sources = until(&mut g, |g| !g.native_field_message.debug()["yes_no"].is_null(), true);
    assert!(sources.iter().any(|s| s == "Text_AccessedProfOaksPC"));
    assert_eq!(g.help.context, 27);
    for _ in 0..8 { step(&mut g, None); }
    tap(&mut g, GbButton::B);
    until(&mut g, selector, true);
    assert_eq!(preserved(&g), old);
}
