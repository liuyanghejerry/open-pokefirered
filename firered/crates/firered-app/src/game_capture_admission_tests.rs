//! Game-owned PC capacity at the actual Bag/Safari ball admission boundary.
//!
//! Original 037335f4: item_use.c BattleUseFunc_PokeBallEtc refuses before
//! RemoveBagItem; battle_main.c STATE_WAIT_ACTION_CHOSEN does the equivalent
//! check for B_ACTION_SAFARI_BALL before scheduling the turn. Initial parties,
//! occupied physical PC cells and encounter are fixtures. Every later action
//! uses Game.update with real directional/A/B input, with no live phase,
//! outcome, RNG, capture result, inventory or PC mutation.
//!
//! Safari rejection is measured after the opponent has returned its original
//! preselection and the player input controller is ready. The guard assertions
//! therefore exclude those earlier AI draws from the rejected-selection delta.
use super::*;

fn fixture(party_count: usize, hole: Option<(usize, usize)>, safari: bool) -> FireRedGame {
    let mut g = FireRedGame::new(if safari {
        "SafariZone_Center"
    } else {
        "Route1"
    })
    .unwrap();
    for flag in ["oak_intro_seen", "pika_intro_seen", "starter_chosen"] {
        g.story_flags.push(flag.into());
    }
    g.set_flag("FLAG_SYS_POKEMON_GET");
    g.set_flag("FLAG_SYS_POKEDEX_GET");
    g.text_speed = 2;
    let mut mon = Mon::new(&g.pokedex, "BLASTOISE", 70, &["TACKLE"]);
    mon.status = Some(firered_data::StatusCondition::None);
    g.party = vec![mon.clone(); party_count];
    for (box_id, pc_box) in g.pc_boxes.iter_mut().enumerate() {
        for cell in 0..firered_data::save::PC_BOX_CAPACITY {
            if hole != Some((box_id, cell)) {
                pc_box.insert_slot(cell, mon.clone()).unwrap();
            }
        }
    }
    g.bag = firered_data::Bag::default();
    g.bag
        .add(if safari { "SAFARI_BALL" } else { "MASTER_BALL" }, 2);
    g.safari_active = safari;
    g.safari_steps = 400;
    // Repeated-capture positive controls skip the separate registration page.
    g.dex_seen.push("RATTATA".into());
    g.dex_caught.push("RATTATA".into());
    g.start_wild_battle("RATTATA", 7);
    g
}

fn tick(g: &mut FireRedGame, button: Option<GbButton>) {
    let mut input = InputState::new();
    if let Some(button) = button {
        input.press(button);
    }
    g.update(&input);
}

fn tap(g: &mut FireRedGame, button: GbButton) {
    tick(g, None);
    tick(g, Some(button));
    tick(g, None);
}

fn wait(g: &mut FireRedGame, label: &str, ready: impl Fn(&FireRedGame) -> bool) {
    for _ in 0..16000 {
        if ready(g) {
            return;
        }
        tick(g, None);
    }
    panic!("{label}: {}", g.debug_state());
}

fn menu(g: &mut FireRedGame) {
    for _ in 0..16000 {
        if g.battle.as_ref().is_some_and(|b| {
            if b.debug_phase() != "menu" {
                return false;
            }
            if !b.safari {
                return true;
            }
            let state = b.debug_substitute_state();
            let selection = &state["safari_selection"];
            selection["phase"] == "Selecting"
                && selection["selection_state"][1] == 4
                && selection["controllers"][0] == "Input"
        }) {
            return;
        }
        tap(g, GbButton::B);
    }
    panic!(
        "initial native battle opening did not return: {}",
        g.debug_state()
    );
}

fn use_ball_from_bag(g: &mut FireRedGame) {
    assert_eq!(g.battle.as_ref().unwrap().debug_phase(), "menu");
    tap(g, GbButton::Right);
    tap(g, GbButton::A);
    assert_eq!(g.battle.as_ref().unwrap().debug_phase(), "bag");
    tap(g, GbButton::Right);
    assert_eq!(g.battle.as_ref().unwrap().bag_state.pocket, 1);
    tap(g, GbButton::A);
    assert!(g.battle.as_ref().unwrap().bag_state.menu.is_some());
    tap(g, GbButton::A);
}

fn permanent(g: &FireRedGame) -> serde_json::Value {
    serde_json::json!({"party": g.party, "pc": g.pc_boxes,
        "seen": g.dex_seen, "caught": g.dex_caught})
}

fn assert_no_selected_action(g: &FireRedGame) {
    let b = g.battle.as_ref().unwrap();
    let state = b.debug_substitute_state();
    assert_eq!(state["action_finished"]["completed"], 0);
    assert!(state["action_finished"]["pending"].is_null());
    assert!(b.ball_anim.is_none());
    assert!(b.caught.is_none());
    assert!(!b.is_over());
}

#[test]
fn ordinary_full_storage_refuses_in_the_real_bag_without_consuming_or_selecting_a_turn() {
    let mut g = fixture(6, None, false);
    menu(&mut g);
    // Let HandleTurnActionSelectionState complete the opponent's one-time preselection.
    g.update(&InputState::new());
    let before = permanent(&g);
    let count = g.bag.count("MASTER_BALL");
    let mut expected_vblank_draws = 0u64;
    let rng = g.rng.calls();
    let mut step_counting = |g: &mut FireRedGame, key: Option<GbButton>| {
        let mut input = InputState::new();
        if let Some(k) = key {
            input.press(k);
        }
        let battle_vb = g.battle.as_ref().is_some_and(|b| b.battle_vblank_rng_active());
        expected_vblank_draws += 1 + u64::from(battle_vb);
        g.update(&input);
    };
    let mut tap_counting = |g: &mut FireRedGame, key: GbButton| {
        step_counting(g, None);
        step_counting(g, Some(key));
        step_counting(g, None);
    };
    assert_eq!(g.battle.as_ref().unwrap().debug_phase(), "menu");
    tap_counting(&mut g, GbButton::Right);
    tap_counting(&mut g, GbButton::A);
    assert_eq!(g.battle.as_ref().unwrap().debug_phase(), "bag");
    tap_counting(&mut g, GbButton::Right);
    assert_eq!(g.battle.as_ref().unwrap().bag_state.pocket, 1);
    tap_counting(&mut g, GbButton::A);
    assert!(g.battle.as_ref().unwrap().bag_state.menu.is_some());
    tap_counting(&mut g, GbButton::A);
    let b = g.battle.as_ref().unwrap();
    assert_eq!(b.debug_phase(), "bag");
    assert_eq!(b.bag_state.msg.as_deref(), Some("The BOX is full."));
    assert_eq!(b.bag.count("MASTER_BALL"), count);
    assert_eq!(g.bag.count("MASTER_BALL"), count);
    assert_no_selected_action(&g);
    assert_eq!(permanent(&g), before);
    assert_eq!(
        g.rng.calls() - rng,
        expected_vblank_draws,
        "rejected Use has only the actual Game VBlank draws, no AI or capture draw"
    );
    tap(&mut g, GbButton::B);
    assert_eq!(g.battle.as_ref().unwrap().debug_phase(), "bag");
    assert!(g.battle.as_ref().unwrap().bag_state.msg.is_none());
    tap(&mut g, GbButton::B);
    assert_eq!(g.battle.as_ref().unwrap().debug_phase(), "menu");
    assert_no_selected_action(&g);
    assert_eq!(permanent(&g), before);
}

#[test]
fn safari_full_storage_prints_native344_without_ball_or_additional_input_time_rolls() {
    let mut g = fixture(6, None, true);
    menu(&mut g);
    let before = permanent(&g);
    let count = g.bag.count("SAFARI_BALL");
    let rng = (g.rng.calls(), g.sfx.frame());
    tap(&mut g, GbButton::A);
    wait(&mut g, "Safari full-box original selection printer", |g| {
        g.battle
            .as_ref()
            .and_then(|b| b.native_text_debug())
            .is_some_and(|p| p["string_id"] == 344 && p["waiting_new_ab"] == true)
    });
    assert_eq!(
        g.battle.as_ref().unwrap().message,
        vec!["The BOX is full!", "You can't catch any more!"]
    );
    assert_eq!(g.bag.count("SAFARI_BALL"), count);
    assert_no_selected_action(&g);
    assert_eq!(permanent(&g), before);
    assert_eq!(
        g.rng.calls() - rng.0,
        u64::from(g.sfx.frame().wrapping_sub(rng.1)) * 2,
        "capacity rejection adds only VBlankIntr + VBlankCB_Battle draws at this host input boundary, no additional Safari flee/capture roll"
    );
    tap(&mut g, GbButton::B);
    wait(
        &mut g,
        "endselectionscript returns to actual Safari menu",
        |g| g.battle.as_ref().is_some_and(|b| b.debug_phase() == "menu"),
    );
    assert_eq!(g.bag.count("SAFARI_BALL"), count);
    assert_no_selected_action(&g);
    assert_eq!(permanent(&g), before);
}

fn finish_actual_capture(g: &mut FireRedGame) {
    wait(g, "actual Gotcha paragraph", |g| {
        g.battle
            .as_ref()
            .and_then(|b| b.native_text_debug())
            .is_some_and(|p| p["string_id"] == 267 && p["waiting_new_ab"] == true)
    });
    tap(g, GbButton::B);
    wait(g, "actual native nickname choice", |g| {
        g.battle
            .as_ref()
            .and_then(|b| b.native_text_debug())
            .is_some_and(|p| p["string_id"] == 269 && p["input_ready"] == true)
    });
    tap(g, GbButton::Down);
    tap(g, GbButton::A); // NO: no naming entry or injected delivery.
    for frame in 0..16000 {
        if g.battle.is_none() {
            return;
        }
        tick(g, (frame % 16 == 0).then_some(GbButton::A));
    }
    panic!(
        "actual capture did not return to field: {}",
        g.debug_state()
    );
}

fn native_ball_movie(g: &FireRedGame) -> bool {
    g.battle.as_ref().and_then(|b| b.native_sendout_debug())
        .is_some_and(|n| n["capture"]["active"] == true && n["capture"]["controller_pending"] == true)
}

#[test]
fn a_single_hole_in_the_last_box_admits_and_delivers_the_caught_mon_there() {
    let mut g = fixture(6, Some((13, 29)), false);
    menu(&mut g);
    let party = g.party.clone();
    let boxes = g.pc_boxes.clone();
    use_ball_from_bag(&mut g);
    wait(&mut g, "admitted ball launches shared Special after printer ACK", native_ball_movie);
    assert!(native_ball_movie(&g));
    assert!(g.battle.as_ref().unwrap().ball_anim.is_none(), "aggregate movie must not run alongside native callbacks");
    assert_eq!(g.bag.count("MASTER_BALL"), 1);
    finish_actual_capture(&mut g);
    assert_eq!(g.battle_outcome, 7);
    assert_eq!(g.party, party);
    for box_id in 0..13 {
        assert_eq!(g.pc_boxes[box_id], boxes[box_id]);
    }
    assert_eq!(g.pc_boxes[13].mons.len(), boxes[13].mons.len() + 1);
    assert_eq!(g.pc_boxes[13].get_slot(29).unwrap().species, "RATTATA");
    assert_eq!(g.bag.count("MASTER_BALL"), 1);
}

#[test]
fn party_space_or_one_physical_pc_hole_still_allows_real_ball_admission() {
    for safari in [false, true] {
        for (party_count, hole) in [(5, None), (6, Some((13, 29)))] {
            let mut g = fixture(party_count, hole, safari);
            menu(&mut g);
            let before = permanent(&g);
            let ball = if safari { "SAFARI_BALL" } else { "MASTER_BALL" };
            let count = g.bag.count(ball);
            if safari {
                tap(&mut g, GbButton::A);
                let mut saw_used = false;
                let mut saw_status_icon = false;
                for _ in 0..16000 {
                    let b = g.battle.as_ref().expect("admitted Safari BALL remains in battle");
                    let p = b.debug_substitute_state()["safari_selection"].clone();
                    let text = b.native_text_debug();
                    saw_used |= text.as_ref().is_some_and(|t| t["string_id"] == 257);
                    assert!(!text.as_ref().is_some_and(|t| t["string_id"] == 344),
                        "available storage must never print the full-BOX refusal");
                    saw_status_icon |= p["action"]["pc"] == "StatusIcon"
                        || p["action"]["controller"] == "Icon";
                    if native_ball_movie(&g) { break; }
                    tick(&mut g, None);
                }
                assert!(saw_used, "the actual used257 printer precedes the ball movie");
                assert!(saw_status_icon, "the actual status-icon command precedes the ball movie");
            } else {
                use_ball_from_bag(&mut g);
                wait(&mut g, "admitted ball launches shared Special after printer ACK", native_ball_movie);
            }
            assert!(
                native_ball_movie(&g),
                "party={party_count}, hole={hole:?}, safari={safari}"
            );
            assert_eq!(g.bag.count(ball), count - 1);
            if safari {
                let n=g.battle.as_ref().unwrap().native_sendout_debug().unwrap();
                assert_eq!(n["safari_balls"],count-1,"actual Safari healthbox count written before movie");
                assert_eq!(n["safari_count_pending"],false);
            }
            assert_eq!(permanent(&g), before, "admission has not yet awarded a mon");
        }
    }
}
