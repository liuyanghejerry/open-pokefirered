#[test]
fn league_door_original_rival_exit_overlaps_the_players_push() {
    let mut g = game_on("PokemonLeague_HallOfFame", 5, 4);
    // The same service that the actual induction callback uses. No movement
    // program or script context is installed by this fixture.
    g.set_warps_to_roll_credits();
    let rival = g.local_id_number("LOCALID_CREDITS_RIVAL").unwrap();
    let mut overlap = false;
    for _ in 0..500 {
        idle_frames(&mut g, 1);
        if g.object_movement_pending("IndigoPlateau_Exterior", rival)
            && g.object_movement_pending("IndigoPlateau_Exterior", 255) {
            overlap = true;
            break;
        }
    }
    assert!(overlap, "original consecutive applymovement rows start both owners before waitmovement 0");
}

#[test]
fn hall_of_fame_waitstate_survives_until_original_map_load_and_door_exit() {
    let mut g = game_on("PokemonLeague_HallOfFame", 5, 12);
    field029_drive_until(&mut g, "original HOF record and callback handoff", |g| g.hall_of_fame_screen.is_some());
    assert!(matches!(g.script_run.as_ref().map(|run| &run.wait), Some(ScriptWait::Ending)));
    assert!(g.script_lock_all, "releaseall after waitstate has not executed");
    for _ in 0..8000 {
        if g.warp_anim.is_some() { break; }
        mash_frame(&mut g, GbButton::A);
    }
    assert!(g.warp_anim.is_some());
    assert_eq!(g.map.name(), "PokemonLeague_HallOfFame");
    assert!(matches!(g.script_run.as_ref().map(|run| &run.wait), Some(ScriptWait::Ending)));
    assert_eq!(g.hof_test_saves.len(), 1);
    field029_wait_until(&mut g, "CB2_LoadMap replaces HOF context", |g| g.map.name() == "IndigoPlateau_Exterior");
    assert!(g.warp_anim.is_some(), "arrival still owns fade/door/walk");
    assert!(!matches!(g.script_run.as_ref().map(|run| &run.wait), Some(ScriptWait::Ending)));
    field029_wait_until(&mut g, "FieldCB_DefaultWarpExit finishes held down-step", |g| g.warp_anim.is_none());
    assert_eq!(g.actor.tile(), (11, 7));
    let music = g.sfx.recent().iter()
        .filter(|event| event.id == firered_data::sfx::MUS_CREDITS).count();
    assert_eq!(music, 1, "OnTransition owns exactly one credits music request");
}

#[test]
fn champion_credits_timeout_uses_all_six_hundred_wait_callbacks_without_resaving() {
    let mut g = champion_beaten();
    field029_wait_until(&mut g, "original League script reaches DoCredits", |g| g.credits.is_some());
    for _ in 0..18000 {
        if g.credits.as_deref().is_some_and(CreditsScreen::at_the_end) { break; }
        idle_frames(&mut g, 1);
    }
    assert!(g.credits.as_deref().is_some_and(CreditsScreen::at_the_end));
    let saved = g.hof_test_saves.clone();
    for _ in 0..600 {
        idle_frames(&mut g, 1);
        assert!(g.credits.as_deref().is_some_and(CreditsScreen::at_the_end));
        assert!(!g.soft_reset_requested);
    }
    idle_frames(&mut g, 1); // timer==0 executes WAITBUTTON -> TERMINATE
    assert!(g.credits.is_some() && !g.soft_reset_requested);
    assert!(!g.credits.as_ref().unwrap().at_the_end());
    idle_frames(&mut g, 1); // original TERMINATE callback returns 2
    assert!(g.credits.is_none() && g.soft_reset_requested);
    assert_eq!(g.hof_test_saves, saved, "the credits never write another SAVE");
}
