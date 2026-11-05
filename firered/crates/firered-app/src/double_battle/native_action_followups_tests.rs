//! Controller-selected physical cells and Cmd_metronome's own call boundary.
//!
//! Original pret/pokefirered 037335f4c725d7c9aecdac87066f2002b4bd7e14:
//! HandleInputChooseMove/Target, HandleAction_UseMove, Cmd_metronome,
//! GetMoveTarget, and BattleScript_EffectMetronome. These tests select through
//! the real D-pad/A controller and resume its actual queued turn. They do not
//! install called moves, selected-slot metadata, redirected flags or effects.
use super::*;

fn actor(dex: &Pokedex, species: &str, names: &[&str], speed: u16) -> Mon {
    let mut mon = Mon::new(dex, species, 40, names);
    mon.speed = speed;
    mon.max_hp = 4000;
    mon.hp = 4000;
    mon.ability = None;
    mon.held_item = None;
    mon.traded = false;
    mon
}

fn board(dex: &Pokedex, chart: &TypeChart, moves: &[&str]) -> DoubleBattle {
    board_with_reserve(dex, chart, moves, None)
}

fn board_with_reserve(
    dex: &Pokedex,
    chart: &TypeChart,
    moves: &[&str],
    reserve: Option<Mon>,
) -> DoubleBattle {
    let mut party = vec![
        actor(dex, "SMEARGLE", moves, 200),
        actor(dex, "SQUIRTLE", &["SPLASH"], 300),
    ];
    party.extend(reserve);
    let mut battle = DoubleBattle::new_trainer(
        dex,
        &party,
        "TEST",
        "TEST",
        20,
        vec![
            actor(dex, "MEOWTH", &["SPLASH"], 80),
            actor(dex, "RATTATA", &["SPLASH"], 40),
        ],
        41,
    );
    settle_intro(&mut battle, dex, chart);
    battle.live_action_callbacks = true;
    battle
}

fn key(b: &mut DoubleBattle, dex: &Pokedex, chart: &TypeChart, button: GbButton) {
    let mut input = InputState::new();
    input.begin_frame();
    input.press(button);
    assert!(b.update_ui(dex, chart, &input));
}

fn pick(
    b: &mut DoubleBattle,
    dex: &Pokedex,
    chart: &TypeChart,
    actor_slot: usize,
    move_slot: usize,
    target: Option<(Side, usize)>,
) {
    assert!(matches!(b.phase, DPhase::Choose { slot } if slot == actor_slot));
    assert!(b.action_list);
    key(b, dex, chart, GbButton::A);
    assert!(!b.action_list, "FIGHT must open the physical move list");
    if move_slot & 1 != 0 {
        key(b, dex, chart, GbButton::Right);
    }
    if move_slot & 2 != 0 {
        key(b, dex, chart, GbButton::Down);
    }
    assert_eq!(
        b.cursor, move_slot,
        "the actual controller selected this cell"
    );
    key(b, dex, chart, GbButton::A);
    if let Some(target) = target {
        assert!(
            b.picking_target,
            "selected-target moves must open the original cursor"
        );
        for _ in 0..4 {
            if b.target_pick() == target {
                break;
            }
            key(b, dex, chart, GbButton::Right);
        }
        assert_eq!(b.target_pick(), target);
        key(b, dex, chart, GbButton::A);
    } else {
        assert!(
            !b.picking_target,
            "native non-selected target classes commit without a target cursor"
        );
    }
}

fn finish_selection(b: &mut DoubleBattle, dex: &Pokedex, chart: &TypeChart) {
    pick(b, dex, chart, 1, 0, None);
    assert!(matches!(b.phase, DPhase::Resolve));
    assert!(
        b.pending_turn.is_some(),
        "live messages must suspend the real selected turn"
    );
}

fn select_metronome(b: &mut DoubleBattle, dex: &Pokedex, chart: &TypeChart) {
    select_metronome_cell(b, dex, chart, 0);
}

fn select_metronome_cell(b: &mut DoubleBattle, dex: &Pokedex, chart: &TypeChart, move_slot: usize) {
    pick(b, dex, chart, 0, move_slot, None);
    finish_selection(b, dex, chart);
    assert_eq!(b.last_order, [2, 0, 1, 3]);
    assert_eq!(b.pending_turn.as_ref().unwrap().next, 1);
    assert_eq!(b.current_chosen_move.as_deref(), Some("SPLASH"));
    assert_eq!(b.player[1].last_move.as_deref(), Some("SPLASH"));
    assert!(b
        .messages
        .iter()
        .any(|m| m.contains("SQUIRTLE used SPLASH")));
}

fn resume_to_metronome(b: &mut DoubleBattle, dex: &Pokedex, chart: &TypeChart, native_seed: u32) {
    // A deterministic native RNG fixture at the real suspended action boundary;
    // the chooser and every target draw still execute in production.
    b.rng = EncounterRng::from_native_state(native_seed);
    let stored_order = b.last_order;
    for _ in 0..32 {
        if b.current_chosen_move.as_deref() == Some("METRONOME") {
            break;
        }
        key(b, dex, chart, GbButton::A);
    }
    assert_eq!(b.current_chosen_move.as_deref(), Some("METRONOME"));
    assert_eq!(b.pending_turn.as_ref().unwrap().next, 2);
    let frozen = &b.pending_turn.as_ref().unwrap().actions[0];
    assert_eq!(frozen.move_name, "METRONOME");
    // METRONOME is TARGET_DEPENDS, not USER. The original controller
    // emits opposite-left before Cmd_metronome selects its called target.
    assert_eq!(frozen.target_battler(), (Side::Enemy, 0));
    assert_eq!(
        b.last_order, stored_order,
        "the call cannot re-sort the stored turn"
    );
}

fn assert_call_history(b: &DoubleBattle, called: &str) {
    assert_eq!(b.current_move.as_deref(), Some(called));
    assert_eq!(b.current_chosen_move.as_deref(), Some("METRONOME"));
    assert_eq!(b.current_move_slot, Some((Side::Player, 0, 0)));
    let caller = b
        .messages
        .iter()
        .position(|m| m.contains("SMEARGLE used METRONOME"));
    let callee = b
        .messages
        .iter()
        .position(|m| m.contains(&format!("SMEARGLE used {}", b.move_label(called))));
    assert!(
        caller.is_some() && callee.is_some() && caller < callee,
        "the original caller and called attackstrings must both execute: {:?}",
        b.messages
    );
}

fn assert_completed_call_history(b: &DoubleBattle, resulting: &str) {
    // Cmd_attackstring does not store either native history array.
    // Cmd_moveend/MOVEEND_UPDATE_LAST_MOVES stores Chosen in both arrays;
    // Current is separately the resulting move (proved by the live effect
    // here and the independent original-C trace, not by LastPrinted).
    assert_eq!(b.player[0].last_move.as_deref(), Some("METRONOME"));
    assert_eq!(b.player[0].last_printed_move.as_deref(), Some("METRONOME"));
    assert_eq!(b.player[0].last_resulting_move.as_deref(), Some(resulting));
    assert_eq!(b.current_move.as_deref(), Some(resulting));
}

fn select_after_actual_interception(
    b: &mut DoubleBattle,
    dex: &Pokedex,
    chart: &TypeChart,
    interception: &str,
) {
    b.player[0].mon.speed = 400;
    let base_pp = dex.move_(interception).unwrap().pp;
    b.enemy[0].mon.moves = vec![(interception.into(), base_pp)];
    b.enemy[0].party_moves = b.enemy[0].mon.moves.clone();
    pick(b, dex, chart, 0, 0, None);
    finish_selection(b, dex, chart);
    assert_eq!(b.last_order, [1, 0, 2, 3]);
    assert_eq!(b.pending_turn.as_ref().unwrap().next, 1);
    assert_eq!(b.enemy[0].last_move.as_deref(), Some(interception));
    assert_eq!(b.enemy[0].mon.moves[0].1, base_pp - 1);
    assert_eq!(
        b.player[0].mon.moves[0].1, 10,
        "the slower Metronome action has not started"
    );
    match interception {
        "MAGIC_COAT" => assert!(b.enemy[0].magic_coat),
        "SNATCH" => assert!(b.enemy[0].snatch),
        _ => panic!("fixture must use a real native interception action"),
    }
}

#[test]
fn metronome_later_duplicate_caller_keeps_its_physical_cell_through_the_called_script() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut b = board(
        &dex,
        &chart,
        &["METRONOME", "MEAN_LOOK", "METRONOME", "SPLASH"],
    );
    b.player[0].mon.moves[0].1 = 9;
    b.player[0].mon.moves[1].1 = 11;
    b.player[0].mon.moves[2].1 = 7;
    b.enemy[1].mon.ability = Some("PRESSURE".into());
    select_metronome_cell(&mut b, &dex, &chart, 2);
    resume_to_metronome(&mut b, &dex, &chart, 1363);
    assert_eq!(b.current_chosen_move.as_deref(), Some("METRONOME"));
    assert_eq!(b.current_move_slot, Some((Side::Player, 0, 2)));
    assert_eq!(b.selected_move_slots[0], Some(2));
    assert_eq!(b.enemy[1].trapped_by, Some((Side::Player, 0)));
    assert_eq!(b.player[0].mon.moves.iter().map(|m| m.1).collect::<Vec<_>>(),
        vec![9, 11, 5, dex.move_("SPLASH").unwrap().pp],
        "called ppreduce retains slot2, rather than first matching Metronome or called Mean Look cell");
    assert_eq!((b.rng.state(), b.rng.calls()), (2_118_608_231, 4));
    assert_completed_call_history(&b, "MEAN_LOOK");
}

#[test]
fn controller_target_picker_keeps_the_later_physical_duplicate_and_its_pp() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut b = board(
        &dex,
        &chart,
        &["MEAN_LOOK", "SPLASH", "MEAN_LOOK", "SPLASH"],
    );
    b.player[0].mon.speed = 400;
    b.player[0].mon.moves[0].1 = 9;
    b.player[0].mon.moves[2].1 = 7;
    pick(&mut b, &dex, &chart, 0, 2, Some((Side::Enemy, 1)));
    finish_selection(&mut b, &dex, &chart);
    assert_eq!(b.pending_turn.as_ref().unwrap().next, 1);
    assert_eq!(b.current_chosen_move.as_deref(), Some("MEAN_LOOK"));
    assert_eq!(b.enemy[1].trapped_by, Some((Side::Player, 0)));
    assert!(!b.enemy[0].trapped);
    assert_eq!(
        b.current_move_slot,
        Some((Side::Player, 0, 2)),
        "clearing the target cursor must not replace the original physical move cell"
    );
    assert_eq!(b.selected_move_slots[0], Some(2));
    assert_eq!(
        (b.player[0].mon.moves[0].1, b.player[0].mon.moves[2].1),
        (9, 6)
    );
}

#[test]
fn controller_self_target_commit_keeps_the_later_physical_duplicate_and_its_pp() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut b = board(
        &dex,
        &chart,
        &["SWORDS_DANCE", "SPLASH", "SWORDS_DANCE", "SPLASH"],
    );
    b.player[0].mon.speed = 400;
    b.player[0].mon.moves[0].1 = 9;
    b.player[0].mon.moves[2].1 = 7;
    pick(&mut b, &dex, &chart, 0, 2, None);
    finish_selection(&mut b, &dex, &chart);
    assert_eq!(b.current_chosen_move.as_deref(), Some("SWORDS_DANCE"));
    assert_eq!(
        b.current_move_slot,
        Some((Side::Player, 0, 2)),
        "resetting the action-menu cursor must not lose the controller's chosen move cell"
    );
    assert_eq!(b.selected_move_slots[0], Some(2));
    assert_eq!(
        (b.player[0].mon.moves[0].1, b.player[0].mon.moves[2].1),
        (9, 6)
    );
    let current = b.live_strike.as_ref().unwrap().stat_boost.as_ref().unwrap();
    assert_eq!(current.action.move_name, "SWORDS_DANCE");
    assert_eq!(current.action.target_battler(), (Side::Player, 0));
}

#[test]
fn controller_usable_later_duplicate_is_not_cancelled_by_the_first_cells_empty_pp() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut b = board(
        &dex,
        &chart,
        &["MEAN_LOOK", "SPLASH", "MEAN_LOOK", "SPLASH"],
    );
    b.player[0].mon.speed = 400;
    b.player[0].mon.moves[0].1 = 0;
    b.player[0].mon.moves[2].1 = 7;
    pick(&mut b, &dex, &chart, 0, 2, Some((Side::Enemy, 1)));
    finish_selection(&mut b, &dex, &chart);
    assert_eq!(
        b.enemy[1].trapped_by,
        Some((Side::Player, 0)),
        "the actual selected cell has PP, regardless of another equal move ID"
    );
    assert!(!b
        .messages
        .iter()
        .any(|m| m.to_ascii_lowercase().contains("no pp")));
    assert_eq!(b.current_move_slot, Some((Side::Player, 0, 2)));
    assert_eq!(
        (b.player[0].mon.moves[0].1, b.player[0].mon.moves[2].1),
        (0, 6)
    );
}

#[test]
fn controller_later_duplicate_of_a_real_choice_lock_keeps_its_physical_cell() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut b = board(
        &dex,
        &chart,
        &["MEAN_LOOK", "SPLASH", "MEAN_LOOK", "SPLASH"],
    );
    b.player[0].mon.speed = 400;
    b.player[0].mon.held_item = Some("CHOICE_BAND".into());
    b.player[0].mon.moves[0].1 = 9;
    b.player[0].mon.moves[2].1 = 7;
    // The lock is earned by the real first action, rather than injected.
    pick(&mut b, &dex, &chart, 0, 0, Some((Side::Enemy, 0)));
    finish_selection(&mut b, &dex, &chart);
    for _ in 0..64 {
        if matches!(b.phase, DPhase::Choose { slot: 0 }) {
            break;
        }
        key(&mut b, &dex, &chart, GbButton::A);
    }
    assert!(matches!(b.phase, DPhase::Choose { slot: 0 }));
    assert_eq!(b.player[0].choiced.as_deref(), Some("MEAN_LOOK"));
    assert_eq!(
        (b.player[0].mon.moves[0].1, b.player[0].mon.moves[2].1),
        (8, 7)
    );

    // Choice limits the move ID, not which equal physical cell may be
    // selected. The real controller must not enter name-only admission.
    pick(&mut b, &dex, &chart, 0, 2, Some((Side::Enemy, 1)));
    finish_selection(&mut b, &dex, &chart);
    assert_eq!(b.selected_move_slots[0], Some(2));
    assert_eq!(b.current_move_slot, Some((Side::Player, 0, 2)));
    assert_eq!(
        (b.player[0].mon.moves[0].1, b.player[0].mon.moves[2].1),
        (8, 6)
    );
    assert_eq!(b.enemy[1].trapped_by, Some((Side::Player, 0)));
    assert_eq!(b.player[0].choiced.as_deref(), Some("MEAN_LOOK"));
}

#[test]
fn nature_power_called_target_pressure_pays_only_the_selected_later_caller_cell() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut b = board(
        &dex,
        &chart,
        &["NATURE_POWER", "STUN_SPORE", "NATURE_POWER", "SPLASH"],
    );
    b.terrain = firered_data::battle::TERRAIN_GRASS;
    b.player[0].mon.moves[0].1 = 9;
    b.player[0].mon.moves[1].1 = 11;
    b.player[0].mon.moves[2].1 = 7;
    b.enemy[1].mon.ability = Some("PRESSURE".into());
    pick(&mut b, &dex, &chart, 0, 2, None);
    finish_selection(&mut b, &dex, &chart);
    assert_eq!(b.last_order, [2, 0, 1, 3]);
    assert_eq!(b.pending_turn.as_ref().unwrap().next, 1);
    assert_eq!(b.player[0].mon.moves[2].1, 7);
    // Inject only a deterministic RNG state at the suspended action
    // boundary. Original GetMoveTarget takes13011%4=3; Stun Spore's one
    // accuracy check takes12602%100. No Nature Power chooser draw exists.
    b.rng = EncounterRng::from_native_state(1363);
    for _ in 0..32 {
        if b.current_chosen_move.as_deref() == Some("NATURE_POWER") {
            break;
        }
        key(&mut b, &dex, &chart, GbButton::A);
    }
    assert_eq!(b.current_chosen_move.as_deref(), Some("NATURE_POWER"));
    assert_eq!(b.pending_turn.as_ref().unwrap().next, 2);
    let frozen = &b.pending_turn.as_ref().unwrap().actions[0];
    assert_eq!(frozen.move_name, "NATURE_POWER");
    assert_eq!(frozen.target_battler(), (Side::Enemy, 0));
    assert_eq!(b.obedience_random_target, Some((Side::Enemy, 1)));
    assert_eq!(b.enemy[1].status, StatusCondition::Paralysis);
    assert_eq!(b.enemy[0].status, StatusCondition::None);
    assert_eq!(b.current_move_slot, Some((Side::Player, 0, 2)));
    assert_eq!(b.selected_move_slots[0], Some(2));
    assert_eq!(b.player[0].mon.moves.iter().map(|m| m.1).collect::<Vec<_>>(),
        vec![9, 11, 5, dex.move_("SPLASH").unwrap().pp],
        "EffectNaturePower has no ppreduce; called Stun Spore pays only the original caller cell with actual target Pressure");
    assert_eq!(b.player[0].persistent_moves()[2].1, 5);
    assert_eq!((b.rng.state(), b.rng.calls()), (825_923_701, 2));
    assert_eq!(b.current_move.as_deref(), Some("STUN_SPORE"));
    assert_eq!(b.player[0].last_move.as_deref(), Some("NATURE_POWER"));
    assert_eq!(
        b.player[0].last_printed_move.as_deref(),
        Some("NATURE_POWER")
    );
    assert_eq!(
        b.player[0].last_resulting_move.as_deref(),
        Some("STUN_SPORE")
    );
    for text in ["SMEARGLE used NATURE POWER!", "SMEARGLE used STUN SPORE!"] {
        assert_eq!(b.messages.iter().filter(|m| m.contains(text)).count(), 1);
    }
}

#[test]
fn metronome_selected_call_draws_its_own_original_target_and_retains_caller_history() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut b = board(&dex, &chart, &["METRONOME", "SPLASH", "MEAN_LOOK"]);
    b.player[0].mon.moves[0].1 = 10;
    b.player[0].mon.moves[2].1 = 7;
    select_metronome(&mut b, &dex, &chart);
    resume_to_metronome(&mut b, &dex, &chart, 1016);
    assert_eq!(
        b.enemy[0].trapped_by,
        Some((Side::Player, 0)),
        "Cmd_metronome must run its own GetMoveTarget rather than inherit the controller target"
    );
    assert!(!b.player[0].trapped);
    assert!(!b.enemy[1].trapped);
    // Original chooser: 2823 (forbidden Focus Punch), 24275 (Mean Look).
    // Original selected-target rejection: 17782 (ally), 56185 (opponent).
    assert_eq!((b.rng.state(), b.rng.calls()), (3_682_150_748, 4));
    assert_eq!(b.obedience_random_target, Some((Side::Enemy, 0)));
    assert_eq!(
        (b.player[0].mon.moves[0].1, b.player[0].mon.moves[2].1),
        (9, 7)
    );
    assert_call_history(&b, "MEAN_LOOK");
    assert_completed_call_history(&b, "MEAN_LOOK");
}

#[test]
fn metronome_called_script_pays_the_callers_physical_cell_with_called_target_pressure() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut b = board(&dex, &chart, &["METRONOME", "SPLASH", "MEAN_LOOK"]);
    b.player[0].mon.moves[0].1 = 10;
    b.player[0].mon.moves[2].1 = 7;
    // The original controller target (foe0) has no Pressure. The real
    // called target (foe1) does: premature caller billing cannot agree by
    // coincidence with the called script's original Cmd_ppreduce.
    b.enemy[1].mon.ability = Some("PRESSURE".into());
    select_metronome(&mut b, &dex, &chart);
    resume_to_metronome(&mut b, &dex, &chart, 1363);
    assert_eq!((b.player[0].mon.moves[0].1, b.player[0].mon.moves[2].1), (8, 7),
        "EffectMetronome has no ppreduce; the original called script debits the caller cell, using called target Pressure");
    assert_eq!(b.enemy[1].trapped_by, Some((Side::Player, 0)));
    assert_eq!((b.rng.state(), b.rng.calls()), (2_118_608_231, 4));
    assert_call_history(&b, "MEAN_LOOK");
    assert_completed_call_history(&b, "MEAN_LOOK");
}

#[test]
fn metronome_random_call_has_one_called_target_draw_and_no_fresh_action_second_stage() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut b = board(&dex, &chart, &["METRONOME", "SPLASH", "THRASH"]);
    b.player[0].mon.moves[0].1 = 10;
    b.player[0].mon.moves[2].1 = 7;
    select_metronome(&mut b, &dex, &chart);
    resume_to_metronome(&mut b, &dex, &chart, 26);
    assert_call_history(&b, "THRASH");
    let current = b.live_strike.as_ref().unwrap().matched.as_ref().unwrap();
    assert_eq!(current.action.move_name, "THRASH");
    assert_eq!((current.foe_side, current.target_slot), (Side::Enemy, 1));
    // Chooser 44580; GetMoveTarget RANDOM 44546; native ordinary accuracy
    // 24374. The live match boundary is before crit/damage/effect RNG.
    assert_eq!((b.rng.state(), b.rng.calls()), (1_597_399_799, 3));
    assert_eq!(
        (b.player[0].mon.moves[0].1, b.player[0].mon.moves[2].1),
        (9, 7)
    );
}

#[test]
fn metronome_user_call_needs_no_target_rng_and_keeps_the_selected_pp_owner() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut b = board(&dex, &chart, &["METRONOME", "SPLASH"]);
    b.player[0].mon.moves[0].1 = 10;
    b.player[0].mon.moves[1].1 = 7;
    select_metronome(&mut b, &dex, &chart);
    resume_to_metronome(&mut b, &dex, &chart, 304);
    assert_call_history(&b, "SPLASH");
    assert_eq!((b.rng.state(), b.rng.calls()), (177_592_346, 2));
    assert_eq!(
        (b.player[0].mon.moves[0].1, b.player[0].mon.moves[1].1),
        (9, 7)
    );
    assert!(b.messages.iter().any(|m| m.contains("nothing happened")));
    assert_completed_call_history(&b, "SPLASH");
}

#[test]
fn metronome_selected_call_honors_an_actual_faster_follow_me_without_target_rng() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut b = board(&dex, &chart, &["METRONOME", "SPLASH", "MEAN_LOOK"]);
    b.player[0].mon.speed = 400;
    b.player[0].mon.moves[0].1 = 10;
    b.player[0].mon.moves[2].1 = 7;
    b.enemy[1].mon.moves = vec![("FOLLOW_ME".into(), 20)];
    b.enemy[1].party_moves = b.enemy[1].mon.moves.clone();
    pick(&mut b, &dex, &chart, 0, 0, None);
    finish_selection(&mut b, &dex, &chart);
    assert_eq!(b.last_order, [3, 0, 2, 1]);
    assert_eq!(b.enemy[1].last_move.as_deref(), Some("FOLLOW_ME"));
    assert_eq!(
        b.followme,
        [None, Some(1)],
        "the actual earlier action installed the lure"
    );
    resume_to_metronome(&mut b, &dex, &chart, 1016);
    assert_eq!(b.enemy[1].trapped_by, Some((Side::Player, 0)));
    assert!(!b.enemy[0].trapped && !b.player[0].trapped);
    assert_eq!(
        (b.rng.state(), b.rng.calls()),
        (1_590_905_890, 2),
        "the native called GetMoveTarget reads real Follow Me without a random draw"
    );
    assert_eq!(
        (b.player[0].mon.moves[0].1, b.player[0].mon.moves[2].1),
        (9, 7)
    );
    assert_call_history(&b, "MEAN_LOOK");
    assert_completed_call_history(&b, "MEAN_LOOK");
}

#[test]
fn metronome_called_electric_redirect_announces_once_before_the_called_attackstring() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut b = board(&dex, &chart, &["METRONOME", "SPLASH", "THUNDERBOLT"]);
    b.player[0].mon.moves[0].1 = 10;
    b.player[0].mon.moves[2].1 = 7;
    b.enemy[0].mon.ability = Some("LIGHTNING_ROD".into());
    select_metronome(&mut b, &dex, &chart);
    resume_to_metronome(&mut b, &dex, &chart, 126);
    assert_call_history(&b, "THUNDERBOLT");
    let current = b.live_strike.as_ref().unwrap().matched.as_ref().unwrap();
    assert_eq!(current.action.move_name, "THUNDERBOLT");
    assert_eq!((current.foe_side, current.target_slot), (Side::Enemy, 0));
    // Three chooser draws; called GetMoveTarget chooses native foe3 and
    // redirects to foe1; then the called hit script's ordinary accuracy draw.
    assert_eq!((b.rng.state(), b.rng.calls()), (2_275_664_013, 5));
    let redirects: Vec<_> = b
        .messages
        .iter()
        .enumerate()
        .filter(|(_, m)| m.contains("LIGHTNING ROD took the attack"))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(redirects.len(), 1);
    let called = b
        .messages
        .iter()
        .position(|m| m.contains("SMEARGLE used THUNDERBOLT"))
        .unwrap();
    assert!(
        redirects[0] < called,
        "the called attackcanceler consumes the original redirect flag before attackstring"
    );
    assert_eq!(b.lightning_rod_redirected, [false; 4]);
    assert_eq!(
        (b.player[0].mon.moves[0].1, b.player[0].mon.moves[2].1),
        (9, 7)
    );
}

#[test]
fn actual_faster_magic_coat_reflects_a_metronome_called_move_without_a_second_target_draw() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut b = board(&dex, &chart, &["METRONOME", "SPLASH", "THUNDER_WAVE"]);
    b.player[0].mon.moves[0].1 = 10;
    b.player[0].mon.moves[2].1 = 7;
    select_after_actual_interception(&mut b, &dex, &chart, "MAGIC_COAT");
    // Real chooser 46165 -> Thunder Wave. The called GetMoveTarget rejects
    // ally2 (44922), accepts foe1 (61089), then its armed canceler bounces.
    resume_to_metronome(&mut b, &dex, &chart, 318);
    assert_eq!(
        b.player[0].status,
        StatusCondition::Paralysis,
        "the called script must enter the actual target's original Magic Coat canceler"
    );
    assert_eq!(b.enemy[0].status, StatusCondition::None);
    assert!(
        !b.enemy[0].magic_coat,
        "the real one-shot bounce was consumed"
    );
    assert_eq!(b.current_chosen_move.as_deref(), Some("METRONOME"));
    assert_eq!(b.current_move_slot, Some((Side::Player, 0, 0)));
    assert_eq!(
        (b.player[0].mon.moves[0].1, b.player[0].mon.moves[2].1),
        (9, 7)
    );
    assert_eq!(
        b.enemy[0].mon.moves[0].1,
        dex.move_("MAGIC_COAT").unwrap().pp - 1,
        "replay cannot bill a second ordinary move"
    );
    let bounced = b
        .messages
        .iter()
        .filter(|m| m.contains("bounced back by MAGIC COAT"))
        .count();
    assert_eq!(bounced, 1);
    let mut expected = EncounterRng::from_native_state(318);
    for _ in 0..4 {
        expected.next(65536);
    }
    assert_eq!((b.rng.state(), b.rng.calls()), (expected.state(), 4),
        "one chooser, two original selected-target draws and one reflected accuracy draw; no second targeting pass");
}

#[test]
fn actual_faster_snatch_steals_a_metronome_call_and_pays_only_its_original_user_target_pp() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut b = board(&dex, &chart, &["METRONOME", "SPLASH", "SWORDS_DANCE"]);
    b.player[0].mon.moves[0].1 = 10;
    b.player[0].mon.moves[2].1 = 7;
    // Initial Metronome DEPENDS points at Pressure foe0, but called
    // Swords Dance USER points at the caller. Its native pre-handoff
    // ppreduce costs1, unlike premature Metronome billing's cost2.
    b.enemy[0].mon.ability = Some("PRESSURE".into());
    select_after_actual_interception(&mut b, &dex, &chart, "SNATCH");
    resume_to_metronome(&mut b, &dex, &chart, 266);
    assert_eq!((b.player[0].mon.moves[0].1, b.player[0].mon.moves[2].1), (9, 7),
        "the real SnatchedMove script pays the physical caller cell using the called USER target, once before handoff");
    assert!(!b.enemy[0].snatch);
    assert_eq!(
        b.enemy[0].mon.moves[0].1,
        dex.move_("SNATCH").unwrap().pp - 1
    );
    let current = b.live_strike.as_ref().unwrap().stat_boost.as_ref().unwrap();
    assert_eq!(current.action.move_name, "SWORDS_DANCE");
    assert_eq!((current.action.side, current.action.slot), (Side::Enemy, 0));
    assert_eq!(current.action.target_battler(), (Side::Enemy, 0));
    assert_eq!(b.current_chosen_move.as_deref(), Some("METRONOME"));
    assert_eq!(b.current_move_slot, Some((Side::Player, 0, 0)));
    assert_eq!(
        b.messages.iter().filter(|m| m.contains("SNATCHED")).count(),
        1
    );
    assert_eq!(
        (b.rng.state(), b.rng.calls()),
        (1_477_303_733, 1),
        "the actual chooser called Swords Dance; original USER targeting and Snatch consume no RNG"
    );
    for _ in 0..2000 {
        if b.enemy[0].stages.attack == 2 {
            break;
        }
        key(&mut b, &dex, &chart, GbButton::A);
    }
    assert_eq!(b.enemy[0].stages.attack, 2);
    assert_eq!(b.player[0].stages.attack, 0);
    assert_eq!(
        (b.player[0].mon.moves[0].1, b.player[0].mon.moves[2].1),
        (9, 7)
    );
}

#[test]
fn real_later_sketch_reads_the_completed_metronome_chosen_history_not_its_called_move() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut b = board(&dex, &chart, &["METRONOME", "SPLASH", "MEAN_LOOK"]);
    b.player[0].mon.moves[0].1 = 10;
    b.player[1].mon.moves = vec![("SKETCH".into(), 1)];
    b.player[1].party_moves = b.player[1].mon.moves.clone();
    b.player[1].mon.speed = 100;
    b.enemy[0].mon.speed = 300;
    pick(&mut b, &dex, &chart, 0, 0, None);
    pick(&mut b, &dex, &chart, 1, 0, Some((Side::Player, 0)));
    assert_eq!(b.last_order, [1, 0, 2, 3]);
    assert_eq!(b.enemy[0].last_move.as_deref(), Some("SPLASH"));
    resume_to_metronome(&mut b, &dex, &chart, 1016);
    // Resume the next actual controller-owned action, not a copied effect
    // invocation. Sketch's original Cmd_copymovepermanently reads the
    // completed caller's gLastPrintedMoves, which moveend sets to Chosen.
    for _ in 0..32 {
        if b.player[1].mon.moves[0].0 != "SKETCH" {
            break;
        }
        key(&mut b, &dex, &chart, GbButton::A);
    }
    assert_eq!(b.player[1].mon.moves[0].0, "METRONOME");
    assert_eq!(b.player[1].party_moves[0].0, "METRONOME");
    assert_eq!(
        b.player[1].mon.moves[0].1,
        dex.move_("METRONOME").unwrap().pp
    );
    assert_eq!(b.player[0].last_move.as_deref(), Some("METRONOME"));
    assert_eq!(b.player[0].last_printed_move.as_deref(), Some("METRONOME"));
    assert_eq!(
        b.enemy[0].trapped_by,
        Some((Side::Player, 0)),
        "the completed resulting move was still the naturally called Mean Look"
    );
    assert_eq!(
        b.player[0].last_resulting_move.as_deref(),
        Some("MEAN_LOOK")
    );
}

#[test]
fn metronome_called_roar_does_not_restore_the_departed_targets_history_into_its_replacement() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut b = board(&dex, &chart, &["METRONOME", "SPLASH", "ROAR"]);
    b.player[0].mon.moves[0].1 = 10;
    b.admit_test_enemy(actor(&dex, "ABRA", &["SPLASH"], 20));
    // Establish incumbent history by a genuine preceding complete turn.
    pick(&mut b, &dex, &chart, 0, 1, None);
    finish_selection(&mut b, &dex, &chart);
    for _ in 0..64 {
        if matches!(b.phase, DPhase::Choose { slot: 0 }) {
            break;
        }
        key(&mut b, &dex, &chart, GbButton::A);
    }
    assert!(matches!(b.phase, DPhase::Choose { slot: 0 }));
    for target in &b.enemy {
        assert_eq!(target.last_move.as_deref(), Some("SPLASH"));
        assert_eq!(target.last_printed_move.as_deref(), Some("SPLASH"));
        assert_eq!(target.last_resulting_move.as_deref(), Some("SPLASH"));
    }
    select_metronome(&mut b, &dex, &chart);
    // Original chooser58925 calls Roar46, target40067 selects native foe3.
    resume_to_metronome(&mut b, &dex, &chart, 1428);
    assert_eq!(b.enemy[1].mon.species, "RATTATA", "a called move also waits for its animation");
    assert!(b.live_strike.as_ref().is_some_and(|page|page.roar.is_some()));
    // The caller is suspended until the actual Roar owner returns. Keep
    // driving ordinary controller input; do not install a replacement or
    // rewrite either history array to bypass that boundary.
    for _ in 0..8_000 {
        if b.enemy[1].mon.species == "ABRA" { break; }
        key(&mut b, &dex, &chart, GbButton::A);
    }
    assert!(b.live_strike.is_none(), "the called animation returned to MoveEnd");
    assert_eq!(
        b.enemy[1].mon.species, "ABRA",
        "the real called Roar switched its target"
    );
    assert_eq!(b.enemy[1].last_move, None);
    assert_eq!(b.enemy[1].last_printed_move, None);
    assert_eq!(
        b.enemy[1].last_resulting_move, None,
        "native MoveEnd cannot undo another battler's switch-in history reset"
    );
    assert_eq!(b.enemy[0].last_move.as_deref(), Some("SPLASH"));
    assert_eq!(b.player[0].last_printed_move.as_deref(), Some("METRONOME"));
    assert_eq!(b.player[0].last_move.as_deref(), Some("METRONOME"));
    assert_eq!(
        b.player[0].last_resulting_move, None,
        "original SwitchInClearSetData clears global Current even for a forced target switch"
    );
    assert_eq!(b.current_move, None);
    assert_eq!(b.player[0].mon.moves[0].1, 9);
}

#[test]
fn ordinary_failed_baton_pass_locks_choice_band_but_preserves_the_original_history_gate() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut b = board(&dex, &chart, &["BATON_PASS", "SPLASH"]);
    b.player[0].mon.speed = 400;
    // A real prior Splash establishes nonempty history while itemless.
    // The slower partner's real Trick then supplies Choice Band, without
    // pre-locking Splash or injecting a Last/LastResulting value.
    b.player[1].mon.moves = vec![("TRICK".into(), 10)];
    b.player[1].party_moves = b.player[1].mon.moves.clone();
    b.player[1].mon.held_item = Some("CHOICE_BAND".into());
    pick(&mut b, &dex, &chart, 0, 1, None);
    pick(&mut b, &dex, &chart, 1, 0, Some((Side::Player, 0)));
    for _ in 0..64 {
        if matches!(b.phase, DPhase::Choose { slot: 0 }) {
            break;
        }
        key(&mut b, &dex, &chart, GbButton::A);
    }
    assert!(matches!(b.phase, DPhase::Choose { slot: 0 }));
    assert_eq!(b.player[0].mon.held_item.as_deref(), Some("CHOICE_BAND"));
    assert_eq!(b.player[0].choiced, None);
    assert_eq!(b.player[0].last_move.as_deref(), Some("SPLASH"));
    assert_eq!(b.player[0].last_resulting_move.as_deref(), Some("SPLASH"));
    let pp = b.player[0].mon.moves[0].1;
    pick(&mut b, &dex, &chart, 0, 0, None);
    pick(&mut b, &dex, &chart, 1, 0, Some((Side::Enemy, 0)));
    assert_eq!(b.pending_turn.as_ref().unwrap().next, 1);
    assert!(b.messages.iter().any(|m| m.contains("But it failed!")));
    assert_eq!(b.player[0].mon.species, "SMEARGLE");
    assert_eq!(
        b.player[0].choiced.as_deref(),
        Some("BATON_PASS"),
        "native MOVEEND_CHOICE_MOVE skips successful Baton Pass only, not a failure"
    );
    assert_eq!(b.player[0].mon.moves[0].1, pp - 1);
    assert_eq!(b.player[0].last_printed_move.as_deref(), Some("BATON_PASS"));
    assert_eq!(b.player[0].last_move.as_deref(), Some("SPLASH"));
    assert_eq!(
        b.player[0].last_resulting_move.as_deref(),
        Some("SPLASH"),
        "originallyUsedMove's Baton Pass effect excludes both history writes even on failure"
    );
    assert_eq!(b.current_move.as_deref(), Some("BATON_PASS"));
}

#[test]
fn ordinary_successful_baton_pass_skips_choice_lock_and_keeps_new_mon_history_clear() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut receiver = actor(&dex, "ABRA", &["SPLASH"], 20);
    receiver.held_item = Some("CHOICE_BAND".into());
    let mut b = board_with_reserve(&dex, &chart, &["BATON_PASS", "SPLASH"], Some(receiver));
    b.player[0].mon.speed = 400;
    b.player[0].mon.held_item = Some("CHOICE_BAND".into());
    let pp = b.player[0].mon.moves[0].1;
    pick(&mut b, &dex, &chart, 0, 0, None);
    finish_selection(&mut b, &dex, &chart);
    assert_eq!(b.player[0].mon.species, "ABRA");
    assert_eq!(b.slot_party_index[0], 2);
    assert_eq!(b.player_party[0].moves[0].1, pp - 1);
    assert_eq!(b.player[0].choiced, None);
    assert_eq!(b.player[0].last_printed_move.as_deref(), Some("BATON_PASS"));
    assert_eq!(b.player[0].last_move, None);
    assert_eq!(b.player[0].last_resulting_move, None);
    assert_eq!(b.current_move, None);
    assert_eq!(b.current_chosen_move.as_deref(), Some("BATON_PASS"));
}

#[test]
fn actual_metronome_baton_pass_keeps_native_chosen_history_and_clears_current_on_switch() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let receiver = actor(&dex, "ABRA", &["SPLASH"], 20);
    let mut b = board_with_reserve(
        &dex,
        &chart,
        &["METRONOME", "SPLASH", "BATON_PASS"],
        Some(receiver),
    );
    b.player[0].mon.moves[0].1 = 10;
    b.player[0].mon.moves[2].1 = 7;
    select_metronome(&mut b, &dex, &chart);
    // The real chooser rejects56701/3965, then17633 calls Baton Pass226.
    // USER GetMoveTarget does not draw; original switch clears Current.
    resume_to_metronome(&mut b, &dex, &chart, 233);
    assert_eq!(b.player[0].mon.species, "ABRA");
    assert_eq!(b.slot_party_index[0], 2);
    assert_eq!(b.player_party[0].moves[0].1, 9);
    assert_eq!(b.player_party[0].moves[2].1, 7);
    assert_eq!(b.player[0].mon.moves[0].1, dex.move_("SPLASH").unwrap().pp);
    assert_eq!(b.current_chosen_move.as_deref(), Some("METRONOME"));
    assert_eq!(b.current_move, None);
    assert_eq!(b.player[0].last_printed_move.as_deref(), Some("METRONOME"));
    assert_eq!(b.player[0].last_move.as_deref(),Some("METRONOME"),
        "originallyUsedMove is Chosen, so Metronome does not hit the ordinary Baton Pass history exclusion");
    assert_eq!(b.player[0].last_resulting_move, None);
    assert_eq!(b.player[0].choiced, None);
    assert_eq!((b.rng.state(), b.rng.calls()), (1_155_660_114, 3));
}
