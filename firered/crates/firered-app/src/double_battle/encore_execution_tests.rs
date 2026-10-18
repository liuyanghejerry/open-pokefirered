//! HandleAction_UseMove's Encore decision, at the real frozen-turn boundary.
//!
//! Original: pret/pokefirered 037335f4c725d7c9aecdac87066f2002b4bd7e14,
//! battle_main.c:3980-4020; battle_util.c:GetMoveTarget (3054-3141);
//! battle_script_commands.c:Cmd_trysetencore (7642-7677).
//! These fixtures freeze an already selected four-action turn, as the live
//! message/EXP controllers do. Both the prior move and Encore itself run
//! through continue_turn; no Encore, charge, recharge or last-move flag is
//! injected. The sole late moves-bank write models a native lesson replacing
//! a slot while the stored continuation is suspended.
use super::*;

fn action(id: usize, name: &str, target: usize) -> Action {
    let (side, slot) = battler_at(id);
    let (target_side, target) = battler_at(target);
    Action {
        side,
        slot,
        move_name: name.into(),
        target,
        target_side,
        is_switch: false,
        is_item: false,
        item: None,
    }
}

fn set_book(b: &mut DoubleBattle, id: usize, names: &[&str]) {
    let (side, slot) = battler_at(id);
    let actor = b.battler_mut(side, slot);
    actor.mon.moves = names.iter().map(|name| ((*name).into(), 20)).collect();
    actor.party_moves = actor.mon.moves.clone();
}

fn board(dex: &Pokedex, victim: usize) -> DoubleBattle {
    let mon = |species: &str| {
        let mut m = Mon::new(dex, species, 40, &["ENCORE", "SPITE", "TAUNT", "SPLASH"]);
        m.hp = 5000;
        m.max_hp = 5000;
        m.ability = None;
        m.traded = false;
        m.held_item = None;
        m
    };
    let mut b = DoubleBattle::new_trainer(
        dex,
        &[mon("CHARMANDER"), mon("SQUIRTLE")],
        "TEST",
        "TEST",
        20,
        vec![mon("MEOWTH"), mon("RATTATA")],
        41,
    );
    for id in 0..4 {
        set_book(&mut b, id, &["ENCORE", "SPITE", "TAUNT", "SPLASH"]);
    }
    set_book(
        &mut b,
        victim,
        &["MEAN_LOOK", "SWORDS_DANCE", "SPLASH", "MEAN_LOOK"],
    );
    b.messages.clear();
    b.phase = DPhase::Resolve;
    b
}

fn splashes() -> [Action; 4] {
    std::array::from_fn(|id| action(id, "SPLASH", id))
}

fn stored_order(first: usize, second: usize) -> [usize; 4] {
    let mut ids = vec![first, second];
    ids.extend((0..4).filter(|id| *id != first && *id != second));
    ids.try_into().unwrap()
}

fn freeze(b: &mut DoubleBattle, dex: &Pokedex, actions: &[Action; 4], order: [usize; 4]) {
    b.selected_move_slots = std::array::from_fn(|i| {
        let a = &actions[i];
        b.battler(a.side, a.slot)
            .mon
            .moves
            .iter()
            .position(|m| m.0 == a.move_name)
    });
    b.last_order = order.map(|i| battler_index(actions[i].side, actions[i].slot));
    for a in actions {
        b.turn_priority[battler_index(a.side, a.slot)] =
            dex.move_(&a.move_name).map_or(0, |m| i32::from(m.priority));
    }
    b.messages.clear();
    b.pending_turn = None;
    b.phase = DPhase::Resolve;
}

fn prior_move(
    b: &mut DoubleBattle,
    dex: &Pokedex,
    chart: &TypeChart,
    victim: usize,
    name: &str,
    target: usize,
) {
    let mut actions = splashes();
    actions[victim] = action(victim, name, target);
    let order = stored_order(victim, victim ^ 1);
    freeze(b, dex, &actions, order);
    b.live_action_callbacks = false;
    b.continue_turn(dex, chart, actions, order, 0);
    let (side, slot) = battler_at(victim);
    assert_eq!(b.battler(side, slot).last_move.as_deref(), Some(name));
    assert!(b.pending_turn.is_none());
}

fn arm(b: &mut DoubleBattle, dex: &Pokedex, chart: &TypeChart, victim: usize, frozen: Action) {
    let user = victim ^ 1;
    let mut actions = splashes();
    actions[user] = action(user, "ENCORE", victim);
    actions[victim] = frozen;
    let order = stored_order(user, victim);
    freeze(b, dex, &actions, order);
    b.live_action_callbacks = true;
    b.continue_turn(dex, chart, actions, order, 0);
    let (side, slot) = battler_at(victim);
    assert!(
        b.battler(side, slot).encored.is_some(),
        "real Encore must land: {:?}",
        b.messages
    );
    assert_eq!(b.pending_turn.as_ref().unwrap().next, 1);
}

fn resume(b: &mut DoubleBattle, dex: &Pokedex, chart: &TypeChart) {
    let turn = b
        .pending_turn
        .take()
        .expect("actual message callback suspended a turn");
    b.messages.clear();
    b.continue_turn(dex, chart, turn.actions, turn.order, turn.next);
}

// Cmd_moveend:4236-4278 writes the history registers after the real
// animation/HP/result controllers. `resume` selects and queues a live move;
// it is deliberately not a MoveEnd shortcut. Finish its normal UI callbacks
// and remaining frozen actions before asserting committed history.
fn finish_live_round(b: &mut DoubleBattle, dex: &Pokedex, chart: &TypeChart) -> Vec<String> {
    let mut messages = Vec::new();
    for frame in 0..8_000 {
        messages.extend(b.messages.iter().cloned());
        if let Some(page) = &b.live_strike {
            messages.push(page.printer.lines().join("\n"));
        }
        if b.pending_turn.is_none() && b.live_strike.is_none() && b.messages.is_empty() {
            assert!(matches!(b.phase, DPhase::Choose { slot: 0 }));
            return messages;
        }
        let mut input = InputState::new();
        input.begin_frame();
        if frame % 2 == 0 {
            input.press(GbButton::A);
        }
        b.update_ui(dex, chart, &input);
    }
    panic!(
        "actual Encore move's controllers did not return: {:?}",
        b.debug_phase()
    );
}

fn pp(b: &DoubleBattle, id: usize, slot: usize) -> u8 {
    let (side, index) = battler_at(id);
    b.battler(side, index).mon.moves[slot].1
}

fn metronome_seed(dex: &Pokedex, called: &str) -> u32 {
    (0..100_000u32)
        .find(|seed| {
            let mut rng = EncounterRng::from_native_state(*seed);
            loop {
                let id = rng.next(512) + 1;
                if id >= dex.moves_count() {
                    continue;
                }
                let Some(mv) = dex.move_by_id(id) else {
                    continue;
                };
                if !firered_data::battle::metronome_forbidden(&mv.name) {
                    break mv.name == called;
                }
            }
        })
        .expect("a reproducible real Metronome chooser seed")
}

#[test]
fn fast_encore_retargets_the_frozen_self_move_and_draws_original_selected_target_rng() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    for victim in 0..4 {
        let mut b = board(&dex, victim);
        // A legitimate previous Mean Look targets the user's own partner;
        // neither opposing target is already escape-prevented.
        prior_move(&mut b, &dex, &chart, victim, "MEAN_LOOK", victim ^ 2);
        arm(
            &mut b,
            &dex,
            &chart,
            victim,
            action(victim, "SWORDS_DANCE", victim),
        );
        let held = b.pending_turn.as_ref().unwrap();
        assert_eq!(held.actions[victim].move_name, "SWORDS_DANCE");
        let order = b.last_order;
        let priority = b.turn_priority;
        let mut expected_rng = b.rng.clone();
        let expected_target = loop {
            let id = expected_rng.next(4) as usize;
            if (id & 1) != (victim & 1) {
                break id;
            }
        };
        resume(&mut b, &dex, &chart);
        let (side, slot) = battler_at(victim);
        let (target_side, target_slot) = battler_at(expected_target);
        assert_eq!(
            b.battler(target_side, target_slot).trapped_by,
            Some((side, slot)),
            "Encore must use GetMoveTarget, not the frozen self target; victim {victim}"
        );
        assert!(
            !b.battler(side, slot).trapped,
            "Encore must not make Mean Look target its user"
        );
        assert_eq!(
            (b.rng.state(), b.rng.calls()),
            (expected_rng.state(), expected_rng.calls()),
            "Mean Look has NO_ACC_CALC; only original GetMoveTarget's rejection draws belong here"
        );
        assert_eq!(b.current_chosen_move.as_deref(), Some("MEAN_LOOK"));
        assert_eq!(
            b.battler(side, slot).last_printed_move.as_deref(),
            Some("MEAN_LOOK")
        );
        assert_eq!(pp(&b, victim, 0), 18);
        assert_eq!(pp(&b, victim, 1), 20);
        assert_eq!(b.last_order, order);
        assert_eq!(b.turn_priority, priority);
        assert_eq!(
            b.pending_turn.as_ref().unwrap().actions[victim].move_name,
            "SWORDS_DANCE"
        );
    }
}

#[test]
fn active_encore_rerolls_target_even_when_the_frozen_move_name_already_matches() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut b = board(&dex, 1);
    prior_move(&mut b, &dex, &chart, 1, "MEAN_LOOK", 3);
    arm(&mut b, &dex, &chart, 1, action(1, "MEAN_LOOK", 0));
    let mut expected = b.rng.clone();
    let target = loop {
        let id = expected.next(4) as usize;
        if id & 1 == 0 {
            break id;
        }
    };
    resume(&mut b, &dex, &chart);
    let (side, slot) = battler_at(target);
    assert_eq!(b.battler(side, slot).trapped_by, Some((Side::Enemy, 0)));
    assert_eq!((b.rng.state(), b.rng.calls()), (expected.state(), expected.calls()),
        "the original Encore branch calls GetMoveTarget unconditionally, even for an unchanged move name");
}

#[test]
fn a_new_earlier_duplicate_cannot_take_the_installed_encore_slots_pp() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut b = board(&dex, 1);
    set_book(
        &mut b,
        1,
        &["SWORDS_DANCE", "MEAN_LOOK", "SPLASH", "ENCORE"],
    );
    prior_move(&mut b, &dex, &chart, 1, "MEAN_LOOK", 3);
    arm(&mut b, &dex, &chart, 1, action(1, "SWORDS_DANCE", 1));
    assert_eq!(b.enemy[0].encore_pos, 1);
    b.enemy[0].mon.moves[0] = ("MEAN_LOOK".into(), 0);
    resume(&mut b, &dex, &chart);
    assert_eq!(b.current_chosen_move.as_deref(), Some("MEAN_LOOK"));
    assert_eq!(b.current_move_slot, Some((Side::Enemy, 0, 1)));
    assert_eq!(pp(&b, 1, 0), 0);
    assert_eq!(pp(&b, 1, 1), 18);
    assert!(
        !b.messages.iter().any(|s| s.contains("no PP left")),
        "{:?}",
        b.messages
    );
    assert_eq!(b.enemy[0].encore_pos, 1);
}

#[test]
fn endturn_changed_encore_slot_clears_silently_but_retains_native_pos_and_start() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut b = board(&dex, 1);
    set_book(
        &mut b,
        1,
        &["SWORDS_DANCE", "MEAN_LOOK", "SPLASH", "SPLASH"],
    );
    let mut actions = splashes();
    actions[0] = action(0, "ENCORE", 1);
    // The victim really used SPLASH before Encore, so no further victim
    // action can execute the mismatch branch before the original EOT pass.
    let order = [1, 0, 2, 3];
    freeze(&mut b, &dex, &actions, order);
    b.live_action_callbacks = true;
    b.continue_turn(&dex, &chart, actions, order, 0);
    resume(&mut b, &dex, &chart);
    assert_eq!(b.enemy[0].encore_pos, 2);
    let start = b.enemy[0].encore_timer_start;
    assert!((3..=6).contains(&start));
    b.enemy[0].mon.moves[2] = ("SWORDS_DANCE".into(), 20);
    resume(&mut b, &dex, &chart);
    resume(&mut b, &dex, &chart);
    resume(&mut b, &dex, &chart);
    assert!(b.enemy[0].encored.is_none());
    assert_eq!(b.enemy[0].encore_pos, 2);
    assert_eq!(b.enemy[0].encore_timer_start, start);
    assert!(
        !b.messages.iter().any(|s| s.contains("ENCORE ended")),
        "{:?}",
        b.messages
    );
}

#[test]
fn original_c_double_use_move_target_and_rng_rows_match_the_live_preparer() {
    let dex = Pokedex::load();
    let trace = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/recreation-battle-pp/encore-execution-native/trace.jsonl"
    ));
    let mut count = 0;
    for line in trace.lines() {
        let row: serde_json::Value = serde_json::from_str(line).unwrap();
        let case = row["case"].as_str().unwrap();
        if !case.starts_with("double-") {
            continue;
        }
        count += 1;
        let mut b = board(&dex, 0);
        set_book(&mut b, 0, &["GROWL", "RECOVER", "SPLASH", "TACKLE"]);
        if case.starts_with("double-random") {
            b.player[0].mon.moves[1].0 = "THRASH".into();
        }
        if case.contains("lightning-rod") {
            b.player[0].mon.moves[1].0 = "THUNDERBOLT".into();
            b.enemy[1].mon.ability = Some("LIGHTNING_ROD".into());
        }
        if case.contains("follow-me") {
            b.followme[1] = Some(1);
        }
        if case.contains("left-absent") {
            b.enemy[0].mon.hp = 0;
            b.enemy[0].fainted = true;
        }
        for actor in b.player.iter_mut().chain(b.enemy.iter_mut()) {
            for (_, pp) in &mut actor.mon.moves {
                *pp = 10;
            }
        }
        let expected_move = dex
            .move_by_id(row["current_move"].as_u64().unwrap() as u32)
            .unwrap()
            .name
            .clone();
        b.player[0].encored = Some((
            expected_move.clone(),
            row["encore_timer"].as_u64().unwrap() as u8,
        ));
        b.player[0].encore_pos = row["encore_slot"].as_u64().unwrap() as u8;
        b.player[0].encore_timer_start = row["timer_start"].as_u64().unwrap() as u8;
        b.rng = EncounterRng::from_native_state(
            row["rng_state_before_action"].as_u64().unwrap() as u32
        );
        b.last_order = [0, 1, 2, 3];
        let selected = action(0, "SPLASH", 0);
        let prepared = b.prepare_use_move(&dex, &selected, Some(2));
        assert_eq!(prepared.action.move_name, expected_move, "{case}");
        assert_eq!(
            prepared.slot.unwrap() as u64,
            row["curr_slot"].as_u64().unwrap(),
            "{case}"
        );
        assert_eq!(
            battler_index(prepared.action.target_side, prepared.action.target) as u64,
            row["stored_target"].as_u64().unwrap(),
            "stored target: {case}"
        );
        assert_eq!(
            prepared
                .target
                .map(|(side, slot)| battler_index(side, slot))
                .unwrap() as u64,
            row["final_target"].as_u64().unwrap(),
            "final target: {case}"
        );
        assert_eq!(
            b.rng.state(),
            row["rng_after"].as_u64().unwrap() as u32,
            "state: {case}"
        );
        assert_eq!(
            b.rng.calls(),
            row["rng_values"].as_array().unwrap().len() as u64
                - row["rng_calls_before_action"].as_u64().unwrap(),
            "calls: {case}"
        );
        assert_eq!(selected.move_name, "SPLASH");
        assert_eq!(selected.target, 0);
        assert_eq!(b.last_order, [0, 1, 2, 3]);
        let expected_flags: Vec<bool> = row["lightning_rod"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| n.as_u64().unwrap() != 0)
            .collect();
        assert_eq!(
            b.lightning_rod_redirected.as_slice(),
            expected_flags.as_slice(),
            "native SpecialStatus flags at HandleAction boundary: {case}"
        );
        assert!(
            b.player[0].mon.moves.iter().all(|(_, pp)| *pp == 10),
            "no PP before the script: {case}"
        );
    }
    assert_eq!(count, 13);
}

#[test]
fn fast_encore_changes_current_chosen_move_without_reordering_the_frozen_roar_action() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut b = board(&dex, 1);
    set_book(&mut b, 1, &["MEAN_LOOK", "ROAR", "SPLASH"]);
    prior_move(&mut b, &dex, &chart, 1, "MEAN_LOOK", 3);
    let mut actions = splashes();
    actions[0] = action(0, "ENCORE", 1);
    actions[1] = action(1, "ROAR", 0);
    // ROAR was selected at priority -6. It stays last after Encore changes
    // the actual move to priority-zero Mean Look; only gChosenMove changes.
    let order = [0, 2, 3, 1];
    freeze(&mut b, &dex, &actions, order);
    let old_order = b.last_order;
    let old_priority = b.turn_priority;
    assert_eq!(old_priority[1], -6);
    b.live_action_callbacks = true;
    b.continue_turn(&dex, &chart, actions, order, 0);
    assert!(b.enemy[0].encored.is_some());
    resume(&mut b, &dex, &chart);
    resume(&mut b, &dex, &chart);
    assert_eq!(b.pending_turn.as_ref().unwrap().next, 3);
    resume(&mut b, &dex, &chart);
    assert_eq!(b.current_chosen_move.as_deref(), Some("MEAN_LOOK"));
    assert_eq!(b.enemy[0].last_printed_move.as_deref(), Some("MEAN_LOOK"));
    assert_eq!(b.turn_pos, 3);
    assert!(b.turn_last);
    assert_eq!(b.last_order, old_order);
    assert_eq!(b.turn_priority, old_priority);
    assert_eq!(
        b.pending_turn.as_ref().unwrap().actions[1].move_name,
        "ROAR"
    );
}

#[test]
fn overwritten_encore_slot_executes_its_replacement_and_clears_lock_even_if_old_move_exists_elsewhere(
) {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    for keep_old_name in [false, true] {
        let mut b = board(&dex, 1);
        prior_move(&mut b, &dex, &chart, 1, "MEAN_LOOK", 3);
        arm(&mut b, &dex, &chart, 1, action(1, "SWORDS_DANCE", 1));
        // The native learn controller may replace this raw move slot while
        // the earlier action's messages hold the original frozen turn.
        b.enemy[0].mon.moves[0] = ("SPLASH".into(), 17);
        if !keep_old_name {
            b.enemy[0].mon.moves[3] = ("ENCORE".into(), 20);
        }
        let rng = (b.rng.state(), b.rng.calls());
        resume(&mut b, &dex, &chart);
        assert!(
            b.enemy[0].encored.is_none(),
            "the original slot changed, keep_old={keep_old_name}"
        );
        assert_eq!(b.current_chosen_move.as_deref(), Some("SPLASH"));
        assert_eq!(b.enemy[0].last_move.as_deref(), Some("SPLASH"));
        assert_eq!(b.enemy[0].last_printed_move.as_deref(), Some("SPLASH"));
        assert_eq!(pp(&b, 1, 0), 16);
        assert_eq!(pp(&b, 1, 1), 20);
        assert_eq!(pp(&b, 1, 3), 20);
        assert_eq!(b.enemy[0].stages.attack, 0);
        assert_eq!(
            (b.rng.state(), b.rng.calls()),
            rng,
            "replacement SPLASH targets user without a draw"
        );
        assert!(
            !b.messages.iter().any(|s| s.contains("ENCORE ended")),
            "slot replacement clears silently"
        );
    }
}

#[test]
fn faster_spite_emptying_the_encore_slot_does_not_restore_the_frozen_move() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut b = board(&dex, 1);
    // Cmd_tryspiteppreduce (original battle_script_commands.c:7956)
    // refuses PP<=1. Prior Mean Look spends one, leaving two for the
    // actual Spite's minimum deduction of two to exhaust legitimately.
    b.enemy[0].mon.moves[0].1 = 3;
    prior_move(&mut b, &dex, &chart, 1, "MEAN_LOOK", 3);
    assert_eq!(pp(&b, 1, 0), 2);
    let mut actions = splashes();
    actions[0] = action(0, "ENCORE", 1);
    actions[2] = action(2, "SPITE", 1);
    actions[1] = action(1, "SWORDS_DANCE", 1);
    let order = [0, 2, 1, 3];
    freeze(&mut b, &dex, &actions, order);
    b.live_action_callbacks = true;
    b.continue_turn(&dex, &chart, actions, order, 0);
    assert!(b.enemy[0].encored.is_some());
    resume(&mut b, &dex, &chart);
    assert_eq!(
        pp(&b, 1, 0),
        0,
        "real Spite must exhaust the originally encored slot"
    );
    assert_eq!(b.pending_turn.as_ref().unwrap().next, 2);
    resume(&mut b, &dex, &chart);
    assert_eq!(b.current_chosen_move.as_deref(), Some("MEAN_LOOK"));
    assert_eq!(b.enemy[0].last_printed_move.as_deref(), Some("MEAN_LOOK"));
    assert!(
        b.messages.iter().any(|s| s.contains("no PP left")),
        "{:?}",
        b.messages
    );
    assert_eq!(pp(&b, 1, 1), 20);
    assert_eq!(b.enemy[0].stages.attack, 0);
}

#[test]
fn real_taunt_struggle_selection_has_priority_over_a_later_fast_encore() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut b = board(&dex, 1);
    set_book(&mut b, 1, &["ENDURE", "SPLASH"]);
    let mut actions = splashes();
    actions[1] = action(1, "ENDURE", 1);
    actions[0] = action(0, "TAUNT", 1);
    let order = [1, 0, 2, 3];
    freeze(&mut b, &dex, &actions, order);
    b.live_action_callbacks = false;
    b.continue_turn(&dex, &chart, actions, order, 0);
    assert_eq!(b.enemy[0].last_move.as_deref(), Some("ENDURE"));
    assert!(
        b.all_moves_unusable(&dex, Side::Enemy, 0),
        "actual Taunt makes the status-only set unusable"
    );
    let struggle = b.struggle_action(Side::Enemy, 0);
    let original_pp = pp(&b, 1, 0);
    arm(&mut b, &dex, &chart, 1, struggle);
    resume(&mut b, &dex, &chart);
    assert_eq!(b.current_chosen_move.as_deref(), Some("STRUGGLE"));
    assert!(
        b.live_strike.is_some(),
        "actual noValid action reached its live hit controller"
    );
    assert_eq!(
        b.enemy[0].last_printed_move.as_deref(),
        Some("ENDURE"),
        "selection does not execute UPDATE_LAST_MOVES early"
    );
    assert!(b.enemy[0].encored.is_some());
    assert_eq!(pp(&b, 1, 0), original_pp);
    finish_live_round(&mut b, &dex, &chart);
    assert_eq!(b.enemy[0].last_printed_move.as_deref(), Some("STRUGGLE"));
    assert_eq!(b.enemy[0].last_move.as_deref(), Some("STRUGGLE"));
    assert_eq!(b.enemy[0].last_resulting_move.as_deref(), Some("STRUGGLE"));
    assert_eq!(
        pp(&b, 1, 0),
        original_pp,
        "Struggle never charges the Encore slot"
    );
}

#[test]
fn actual_metronome_skull_bash_lock_precedes_later_encore_without_recasting_metronome() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut b = board(&dex, 1);
    set_book(&mut b, 1, &["METRONOME", "SPLASH"]);
    let seed = metronome_seed(&dex, "SKULL_BASH");
    b.rng = EncounterRng::from_native_state(seed);
    prior_move(&mut b, &dex, &chart, 1, "METRONOME", 0);
    assert!(
        b.enemy[0].charging,
        "actual called Skull Bash must have charged: {:?}",
        b.messages
    );
    assert_eq!(b.enemy[0].forced_action().unwrap().move_name, "SKULL_BASH");
    // Cmd_metronome:7519 changes Current, not Chosen. The first real
    // MoveEnd consequently records selected METRONOME and resulting SKULL_BASH.
    assert_eq!(b.enemy[0].last_move.as_deref(), Some("METRONOME"));
    assert_eq!(
        b.enemy[0].last_resulting_move.as_deref(),
        Some("SKULL_BASH")
    );
    let frozen = b.enemy[0].forced_action().unwrap().clone();
    let original_pp = pp(&b, 1, 0);
    arm(&mut b, &dex, &chart, 1, frozen);
    assert_eq!(
        b.enemy[0].encored.as_ref().map(|e| e.0.as_str()),
        Some("METRONOME")
    );
    resume(&mut b, &dex, &chart);
    assert_eq!(b.current_chosen_move.as_deref(), Some("SKULL_BASH"));
    assert!(
        b.live_strike.is_some(),
        "native locked release reached its real hit controller"
    );
    assert_eq!(
        b.enemy[0].last_printed_move.as_deref(),
        Some("METRONOME"),
        "the queued release has not reached its own MoveEnd"
    );
    assert!(!b.enemy[0].charging);
    assert_eq!(pp(&b, 1, 0), original_pp);
    assert!(
        !b.messages.iter().any(|s| s.contains("used METRONOME")),
        "{:?}",
        b.messages
    );
    let messages = finish_live_round(&mut b, &dex, &chart);
    // HandleAction_UseMove:3989 sets both Current and Chosen to LockedMove
    // on this second action, so its actual MoveEnd records SKULL_BASH in all
    // three history banks, while retaining the original caller's physical PP.
    assert_eq!(b.enemy[0].last_printed_move.as_deref(), Some("SKULL_BASH"));
    assert_eq!(b.enemy[0].last_move.as_deref(), Some("SKULL_BASH"));
    assert_eq!(
        b.enemy[0].last_resulting_move.as_deref(),
        Some("SKULL_BASH")
    );
    assert_eq!(pp(&b, 1, 0), original_pp);
    assert!(
        !messages
            .iter()
            .any(|s| s.replace('\n', " ").contains("used METRONOME")),
        "no second Metronome call at any real controller boundary: {messages:?}"
    );
}

#[test]
fn actual_metronome_hyper_beam_recharge_precedes_encore_and_does_not_reroll_a_target() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut b = board(&dex, 1);
    set_book(&mut b, 1, &["METRONOME", "SPLASH"]);
    b.enemy[0].stages.accuracy = 6;
    b.rng = EncounterRng::from_native_state(metronome_seed(&dex, "HYPER_BEAM"));
    prior_move(&mut b, &dex, &chart, 1, "METRONOME", 0);
    assert!(
        b.enemy[0].recharging,
        "actual called Hyper Beam must establish recharge"
    );
    let frozen = b.enemy[0].forced_action().unwrap().clone();
    let original_pp = pp(&b, 1, 0);
    assert_eq!(frozen.move_name, "HYPER_BEAM");
    arm(&mut b, &dex, &chart, 1, frozen);
    assert_eq!(
        b.enemy[0].encored.as_ref().map(|e| e.0.as_str()),
        Some("METRONOME")
    );
    let rng = (b.rng.state(), b.rng.calls());
    resume(&mut b, &dex, &chart);
    assert_eq!(b.current_chosen_move.as_deref(), Some("HYPER_BEAM"));
    assert!(
        b.messages.iter().any(|s| s.contains("must recharge")),
        "{:?}",
        b.messages
    );
    assert!(!b.enemy[0].recharging);
    assert_eq!(pp(&b, 1, 0), original_pp);
    assert_eq!(
        (b.rng.state(), b.rng.calls()),
        rng,
        "recharge wins before Encore's GetMoveTarget"
    );
}

// Original Cmd_attackcanceler:888 announces the recorded redirection only
// after mobility, no-PP, obedience, Magic Coat and Snatch have returned.
// The actual live continuation below must not announce at target selection.
fn electrical_prior(dex: &Pokedex, chart: &TypeChart) -> DoubleBattle {
    let mut b = board(dex, 1);
    set_book(&mut b, 1, &["THUNDERBOLT", "SWORDS_DANCE", "SPLASH"]);
    prior_move(&mut b, dex, chart, 1, "THUNDERBOLT", 3);
    // Opposing ability is part of the next-turn battle fixture, not a
    // synthetic redirected flag. The true GetMoveTarget must discover it.
    b.player[1].mon.ability = Some("LIGHTNING_ROD".into());
    b
}

fn pin_selected_lightning_rod_draw(b: &mut DoubleBattle) {
    // Original Random(seed0) returns0: the enemy's selected-target producer
    // first picks player-left0, then redirects to player-right2's ability.
    b.rng = EncounterRng::from_native_state(0);
}

#[test]
fn encore_lightning_rod_is_not_announced_when_real_spore_prevents_the_action() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut asleep = None;
    for seed in 0..32 {
        let mut b = board(&dex, 1);
        set_book(&mut b, 1, &["THUNDERBOLT", "SWORDS_DANCE", "SPLASH"]);
        set_book(&mut b, 3, &["SPORE", "SPLASH"]);
        let mut actions = splashes();
        actions[1] = action(1, "THUNDERBOLT", 2);
        actions[3] = action(3, "SPORE", 1);
        let order = [1, 3, 0, 2];
        freeze(&mut b, &dex, &actions, order);
        b.rng = EncounterRng::from_native_state(seed);
        b.live_action_callbacks = false;
        b.continue_turn(&dex, &chart, actions, order, 0);
        if matches!(b.enemy[0].status,StatusCondition::Sleep(n) if n>=2) {
            asleep = Some(b);
            break;
        }
    }
    let mut b = asleep.expect("real Spore must establish a sleeping native action fixture");
    assert_eq!(b.enemy[0].last_move.as_deref(), Some("THUNDERBOLT"));
    b.player[1].mon.ability = Some("LIGHTNING_ROD".into());
    arm(&mut b, &dex, &chart, 1, action(1, "SWORDS_DANCE", 1));
    let pp_before = pp(&b, 1, 0);
    pin_selected_lightning_rod_draw(&mut b);
    resume(&mut b, &dex, &chart);
    assert!(
        b.messages.iter().any(|s| s.contains("fast asleep")),
        "{:?}",
        b.messages
    );
    assert_eq!(pp(&b, 1, 0), pp_before);
    assert!(
        !b.messages.iter().any(|s| s.contains("LIGHTNING ROD")),
        "native mobility exits before TookAttack announcement: {:?}",
        b.messages
    );
}

#[test]
fn encore_lightning_rod_is_not_announced_when_real_spite_leaves_no_pp() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut b = electrical_prior(&dex, &chart);
    // The previous actual move spent one; two is the native Spite gate.
    // Configure its remaining PP before selection, then let real Spite
    // empty it after Encore, rather than injecting a no-PP result.
    b.enemy[0].mon.moves[0].1 = 2;
    let mut actions = splashes();
    actions[0] = action(0, "ENCORE", 1);
    actions[2] = action(2, "SPITE", 1);
    actions[1] = action(1, "SWORDS_DANCE", 1);
    let order = [0, 2, 1, 3];
    freeze(&mut b, &dex, &actions, order);
    b.live_action_callbacks = true;
    b.continue_turn(&dex, &chart, actions, order, 0);
    assert!(b.enemy[0].encored.is_some());
    resume(&mut b, &dex, &chart);
    assert_eq!(pp(&b, 1, 0), 0, "actual Spite must exhaust Thunderbolt");
    pin_selected_lightning_rod_draw(&mut b);
    resume(&mut b, &dex, &chart);
    assert!(
        b.messages.iter().any(|s| s.contains("no PP left")),
        "{:?}",
        b.messages
    );
    assert_eq!(pp(&b, 1, 1), 20);
    assert!(
        !b.messages.iter().any(|s| s.contains("LIGHTNING ROD")),
        "native no-PP branch exits before TookAttack announcement: {:?}",
        b.messages
    );
}

#[test]
fn encore_lightning_rod_actionable_redirect_announces_once_before_the_attack_string() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut b = electrical_prior(&dex, &chart);
    arm(&mut b, &dex, &chart, 1, action(1, "SWORDS_DANCE", 1));
    pin_selected_lightning_rod_draw(&mut b);
    resume(&mut b, &dex, &chart);
    let announcements: Vec<_> = b
        .messages
        .iter()
        .enumerate()
        .filter(|(_, s)| s.contains("LIGHTNING ROD"))
        .collect();
    assert_eq!(announcements.len(), 1, "{:?}", b.messages);
    let attack = b
        .messages
        .iter()
        .position(|s| s.contains("used THUNDERBOLT"))
        .expect("actual Thunderbolt attack string");
    assert!(
        announcements[0].0 < attack,
        "original TookAttack returns before attackstring"
    );
    assert_eq!(b.current_chosen_move.as_deref(), Some("THUNDERBOLT"));
    assert_eq!(pp(&b, 1, 0), 18);
    assert_eq!(pp(&b, 1, 1), 20);
}
