//! Real four-action queues exercise the boundary between incoming-move
//! history, MoveEnd, ActionFinished and a later Conversion 2 consumer.
//!
//! Only initial mons/stats/status/HP/seed and selected actions are declared.
//! No test writes LastLanded/LastHitByType/LastHitBy, installs a live owner,
//! removes queued messages, or reseeds a battle that has already started.
use super::*;
use std::collections::BTreeSet;

const HEAL_SEED: u32 = 202;

fn mon(d: &Pokedex, species: &str, moves: &[&str], speed: u16) -> Mon {
    let mut m = Mon::new(d, species, 50, moves);
    m.speed = speed;
    m.attack = 20;
    m.defense = 200;
    m.hp = 148;
    m.max_hp = 148;
    m.ability = None;
    m.held_item = None;
    m.traded = false;
    m
}

fn board(
    d: &Pokedex,
    c: &TypeChart,
    speed: u16,
    hp: u16,
    status: StatusCondition,
    seed: u32,
) -> DoubleBattle {
    let mut receiver = mon(d, "PORYGON", &["AGILITY", "CONVERSION_2", "SHARPEN"], speed);
    receiver.hp = hp;
    receiver.status = Some(status);
    let mut b = DoubleBattle::new_trainer_rng(
        d,
        &[receiver, mon(d, "MAGIKARP", &["SPLASH"], 140)],
        "TEST",
        "TEST",
        0,
        vec![
            mon(d, "DELIBIRD", &["PRESENT", "AGILITY", "AERIAL_ACE"], 150),
            mon(d, "MAGIKARP", &["SPLASH"], 130),
        ],
        EncounterRng::from_native_state(seed),
        true,
        0,
    );
    settle_intro(&mut b, d, c);
    assert_eq!(b.rng.state(), seed, "declared entry has no random ability");
    assert_eq!(b.rng.calls(), 0, "no live stream was replaced after entry");
    b.live_action_callbacks = true;
    b.grants_exp = false;
    b.obedience.exempt = true;
    b.text_speed = 2;
    b
}

fn action(id: usize, name: &str, target: usize) -> Action {
    let (side, slot) = battler_at(id);
    let (target_side, target) = battler_at(target);
    Action {
        side,
        slot,
        move_name: name.into(),
        target_side,
        target,
        is_switch: false,
        is_item: false,
        item: None,
    }
}

/// The existing frozen-selection boundary, with the real priority/speed
/// sorter and continuation. Subsequent rounds retain the exact live RNG.
fn start_round(b: &mut DoubleBattle, d: &Pokedex, c: &TypeChart, actions: [Action; 4]) {
    assert!(matches!(b.phase, DPhase::Choose { .. }));
    assert!(b.messages.is_empty());
    assert!(b.live_strike.is_none() && b.pending_turn.is_none());
    assert!(b.outcome.is_none());
    b.selected_move_slots = std::array::from_fn(|id| {
        let a = &actions[id];
        b.battler(a.side, a.slot)
            .mon
            .moves
            .iter()
            .position(|m| m.0 == a.move_name)
    });
    let order = b.action_order(d, &actions);
    b.last_order = order.map(|i| battler_index(actions[i].side, actions[i].slot));
    b.turn_priority = std::array::from_fn(|id| {
        d.move_(&actions[id].move_name)
            .map_or(0, |mv| i32::from(mv.priority))
    });
    b.phase = DPhase::Resolve;
    b.continue_turn(d, c, actions, order, 0);
}

fn moves(receiver: &str, delibird: &str) -> [Action; 4] {
    [
        action(0, receiver, 0),
        action(1, delibird, if delibird == "AGILITY" { 1 } else { 0 }),
        action(2, "SPLASH", 2),
        action(3, "SPLASH", 3),
    ]
}

#[derive(Default)]
struct Trace {
    messages: BTreeSet<String>,
    native_complete: BTreeSet<u16>,
    typed_stat_failure_captions: BTreeSet<String>,
    flute_observed: bool,
    completions: Vec<serde_json::Value>,
}

fn finish(b: &mut DoubleBattle, d: &Pokedex, c: &TypeChart) -> Trace {
    let mut trace = Trace::default();
    for frame in 0..24_000 {
        if let Some(last) = b
            .action_finished_projection()
            .get("last")
            .filter(|last| !last.is_null())
        {
            if !trace
                .completions
                .iter()
                .any(|old| old["serial"] == last["serial"])
            {
                trace.completions.push(last.clone());
            }
        }
        trace.messages.extend(b.messages.iter().cloned());
        trace.flute_observed |= b.flute_script.is_some();
        // Stat captions live in the actual BattleLearnPage controller,
        // rather than the legacy message queue. Observe only a typed page.
        if let Some(page) = &b.live_strike {
            if page.phase == DoubleStrikePhase::BoostCaptionWait && page.printer.typed() {
                if let Some(boost) = page.stat_boost.as_ref().filter(|boost| boost.failed) {
                    trace
                        .typed_stat_failure_captions
                        .insert(boost.caption.clone());
                }
            }
        }
        let present = b.double_present_projection();
        if let Some(text) = present.as_ref().and_then(|p| p.get("native_text")) {
            if text["active"] == false
                && text["queued"] == false
                && text["controller_pending"] == false
            {
                if let Some(id) = text["string_id"].as_u64() {
                    trace.native_complete.insert(id as u16);
                }
            }
        }
        if matches!(b.phase, DPhase::Choose { .. }) {
            assert!(b.live_strike.is_none() && b.pending_turn.is_none());
            assert!(b.messages.is_empty());
            let completion = b.action_finished_projection();
            assert!(completion["pending"].is_null());
            assert_eq!(
                completion["completed"].as_u64(),
                Some(u64::from(b.turn) * 4),
                "one consume per scheduled action, including the fourth action: {completion}"
            );
            return trace;
        }
        assert!(
            b.outcome.is_none(),
            "declared nonlethal queue: {:?}",
            b.messages
        );
        // Native Present advances its actual printer; only ordinary legacy
        // pages receive an A edge. No completion/result field is fabricated.
        let native = present.is_some_and(|p| p["pc"] != "DamageTail");
        let mut input = InputState::new();
        input.begin_frame();
        if !native && frame % 2 == 0 {
            input.press(GbButton::A);
        }
        assert!(b.update_ui(d, c, &input));
        b.native_present_text_printer(&input, false);
    }
    panic!(
        "real action queue did not finish: {:?} {:?}",
        b.phase, b.messages
    );
}

fn changed(trace: &Trace) -> bool {
    trace
        .messages
        .iter()
        .any(|s| s.contains("changed its type!"))
}

fn failed(trace: &Trace) -> bool {
    trace.messages.iter().any(|s| s.contains("But it failed!"))
}

fn assert_present(trace: &Trace, full: bool) {
    assert!(
        trace.native_complete.contains(&if full { 76 } else { 75 }),
        "the actual selected healing/full Present branch must finish: {:?}",
        trace.messages
    );
}

#[test]
fn same_turn_conversion_two_reads_present_before_receiver_action_finished() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for hp in [34, 148] {
        let mut b = board(&d, &c, 100, hp, StatusCondition::None, HEAL_SEED);
        let original = b.player[0].mon.type_ids.clone();
        let pp = b.player[0].mon.moves[1].1;
        start_round(&mut b, &d, &c, moves("CONVERSION_2", "PRESENT"));
        let trace = finish(&mut b, &d, &c);
        assert_present(&trace, hp == 148);
        assert!(
            changed(&trace),
            "same-turn LastLanded qualifies: {:?}",
            trace.messages
        );
        assert_ne!(b.player[0].mon.type_ids, original);
        assert_eq!(b.player[0].mon.moves[1].1, pp - 1);
        assert_eq!(b.turn, 1);
        assert!(
            b.player[0].last_hit_move.is_none() && b.player[0].last_hit_type.is_none(),
            "after reading the current hit, receiver ActionFinished clears its own incoming record"
        );
    }
}

#[test]
fn present_then_slow_agility_cannot_feed_next_turn_conversion_two() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for hp in [34, 148] {
        let mut b = board(&d, &c, 100, hp, StatusCondition::None, HEAL_SEED);
        let original = b.player[0].mon.type_ids.clone();
        start_round(&mut b, &d, &c, moves("AGILITY", "PRESENT"));
        let first = finish(&mut b, &d, &c);
        assert_present(&first, hp == 148);
        assert_eq!(b.last_order, [1, 2, 3, 0], "receiver actually acts fourth");
        assert_eq!(b.player[0].stages.speed, 2);
        assert!(b.eff_speed(Side::Player, 0) > b.eff_speed(Side::Enemy, 0));
        let pp = b.player[0].mon.moves[1].1;
        start_round(&mut b, &d, &c, moves("CONVERSION_2", "AGILITY"));
        let second = finish(&mut b, &d, &c);
        assert_eq!(b.last_order[0], 0);
        assert!(
            failed(&second),
            "no hit since receiver's own action: {:?}",
            second.messages
        );
        assert!(!changed(&second));
        assert_eq!(b.player[0].mon.type_ids, original);
        assert_eq!(
            b.player[0].mon.moves[1].1,
            pp - 1,
            "failure still pays once"
        );
        assert_eq!(b.turn, 2);
    }
}

#[test]
fn late_present_record_survives_round_end_until_next_conversion_two() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for hp in [34, 148] {
        let mut b = board(&d, &c, 200, hp, StatusCondition::None, HEAL_SEED);
        let original = b.player[0].mon.type_ids.clone();
        start_round(&mut b, &d, &c, moves("AGILITY", "PRESENT"));
        let first = finish(&mut b, &d, &c);
        assert_present(&first, hp == 148);
        assert_eq!(
            b.last_order[0], 0,
            "receiver acted before the incoming Present"
        );
        assert_eq!(b.player[0].last_hit_move.as_deref(), Some("PRESENT"));
        assert_eq!(b.player[0].last_hit_type, d.type_id("TYPE_NORMAL"));
        assert_eq!(b.player[0].last_hit_by, Some((Side::Enemy, 0)));
        start_round(&mut b, &d, &c, moves("CONVERSION_2", "AGILITY"));
        let second = finish(&mut b, &d, &c);
        assert!(
            changed(&second),
            "round-end blanket clearing is incorrect: {:?}",
            second.messages
        );
        assert_ne!(b.player[0].mon.type_ids, original);
        assert_eq!(b.turn, 2);
    }
}

#[test]
fn ordinary_landed_move_uses_the_same_action_finished_boundary() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = board(&d, &c, 100, 100, StatusCondition::None, HEAL_SEED);
    let original = b.player[0].mon.type_ids.clone();
    start_round(&mut b, &d, &c, moves("AGILITY", "AERIAL_ACE"));
    let _ = finish(&mut b, &d, &c);
    assert!(b.player[0].mon.hp < 100 && b.player[0].mon.hp > 0);
    start_round(&mut b, &d, &c, moves("CONVERSION_2", "AGILITY"));
    let second = finish(&mut b, &d, &c);
    assert!(
        failed(&second),
        "ordinary hit cannot survive recipient Agility: {:?}",
        second.messages
    );
    assert!(!changed(&second));
    assert_eq!(b.player[0].mon.type_ids, original);
}

#[test]
fn sleep_cancelled_action_still_ends_its_incoming_record() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = board(&d, &c, 100, 34, StatusCondition::Sleep(2), HEAL_SEED);
    let original = b.player[0].mon.type_ids.clone();
    let pp = b.player[0].mon.moves[0].1;
    start_round(&mut b, &d, &c, moves("AGILITY", "PRESENT"));
    let first = finish(&mut b, &d, &c);
    assert_present(&first, false);
    assert!(first.messages.iter().any(|s| s.contains("asleep")));
    assert_eq!(
        b.player[0].mon.moves[0].1, pp,
        "asleep canceller pays no PP"
    );
    assert_eq!(b.player[0].stages.speed, 0);
    start_round(&mut b, &d, &c, moves("CONVERSION_2", "AGILITY"));
    let second = finish(&mut b, &d, &c);
    assert_eq!(
        b.player[0].status,
        StatusCondition::None,
        "actual second action wakes"
    );
    assert!(
        failed(&second),
        "cancelled action also completed: {:?}",
        second.messages
    );
    assert!(!changed(&second));
    assert_eq!(b.player[0].mon.type_ids, original);
}

#[test]
fn capped_sharpen_failure_still_finishes_the_receivers_action() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = board(&d, &c, 100, 34, StatusCondition::None, HEAL_SEED);
    // Initial declared stat stage; it does not create incoming-move history.
    b.player[0].stages.attack = 6;
    let original = b.player[0].mon.type_ids.clone();
    let pp = b.player[0].mon.moves[2].1;
    start_round(&mut b, &d, &c, moves("SHARPEN", "PRESENT"));
    let first = finish(&mut b, &d, &c);
    assert_present(&first, false);
    assert!(
        first
            .typed_stat_failure_captions
            .contains("PORYGON's ATTACK\nwon't go higher!"),
        "real capped SHARPEN page must finish typing: captions={:?}, legacy={:?}",
        first.typed_stat_failure_captions,
        first.messages
    );
    assert_eq!(b.player[0].stages.attack, 6);
    assert_eq!(b.player[0].mon.moves[2].1, pp - 1);
    start_round(&mut b, &d, &c, moves("CONVERSION_2", "AGILITY"));
    let second = finish(&mut b, &d, &c);
    assert!(
        failed(&second),
        "a failed real move still finishes its actor: {:?}",
        second.messages
    );
    assert!(!changed(&second));
    assert_eq!(b.player[0].mon.type_ids, original);
}

#[test]
fn real_item_controller_clears_only_its_actor_after_it_finishes() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = board(&d, &c, 200, 34, StatusCondition::None, HEAL_SEED);
    // Declared ordinary initial inventory, before any scheduled action.
    assert!(b.bag.add("POKE_FLUTE", 1));
    start_round(&mut b, &d, &c, moves("AGILITY", "PRESENT"));
    let first = finish(&mut b, &d, &c);
    assert_present(&first, false);
    assert_eq!(b.player[0].last_hit_move.as_deref(), Some("PRESENT"));
    let mut actions = moves("POKE_FLUTE", "AGILITY");
    actions[0].is_item = true;
    start_round(&mut b, &d, &c, actions);
    let item = finish(&mut b, &d, &c);
    assert!(
        item.flute_observed,
        "actual PokeFlute script/controller must own the item action"
    );
    assert_eq!(b.bag.count("POKE_FLUTE"), 1);
    let original = b.player[0].mon.type_ids.clone();
    start_round(&mut b, &d, &c, moves("CONVERSION_2", "AGILITY"));
    let next = finish(&mut b, &d, &c);
    assert!(
        failed(&next),
        "item ActionFinished must not leave a stale incoming move: {:?}",
        next.messages
    );
    assert!(!changed(&next));
    assert_eq!(b.player[0].mon.type_ids, original);
    assert_eq!(b.turn, 3);
}

#[test]
fn called_conversion_two_reads_before_outer_completion_and_charges_only_caller() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    // Original Random values from initial state29: 29559,62953,57519.
    // Present accuracy60, chooser233 (heal), then Metronome id176.
    // This is the sole initial stream declaration, not a late chooser seed.
    let receiver = mon(&d, "CLEFAIRY", &["METRONOME"], 100);
    let mut b = DoubleBattle::new_trainer_rng(
        &d,
        &[receiver, mon(&d, "MAGIKARP", &["SPLASH"], 140)],
        "TEST",
        "TEST",
        0,
        vec![
            mon(&d, "DELIBIRD", &["PRESENT"], 150),
            mon(&d, "MAGIKARP", &["SPLASH"], 130),
        ],
        EncounterRng::from_native_state(29),
        true,
        0,
    );
    settle_intro(&mut b, &d, &c);
    assert_eq!(b.rng.calls(), 0);
    b.live_action_callbacks = true;
    b.grants_exp = false;
    b.obedience.exempt = true;
    b.text_speed = 2;
    let original = b.player[0].mon.type_ids.clone();
    let pp = b.player[0].mon.moves[0].1;
    start_round(&mut b, &d, &c, moves("METRONOME", "PRESENT"));
    let trace = finish(&mut b, &d, &c);
    assert_present(&trace, true);
    assert!(
        changed(&trace),
        "real called Conversion2 must read this incoming hit: {:?}",
        trace.messages
    );
    assert_ne!(b.player[0].mon.type_ids, original);
    assert_eq!(b.player[0].mon.moves[0].1, pp - 1);
    assert_eq!(b.player[0].last_move.as_deref(), Some("METRONOME"));
    assert_eq!(
        b.player[0].last_resulting_move.as_deref(),
        Some("CONVERSION_2")
    );
    assert_eq!(b.turn, 1, "called script is not another scheduled action");
    assert!(b.player[0].last_hit_move.is_none() && b.player[0].last_hit_type.is_none());
}

#[test]
fn actual_voluntary_switch_returns_through_end2_try_finish_once() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = board(&d, &c, 100, 34, StatusCondition::None, HEAL_SEED);
    b.player_party
        .push(mon(&d, "PORYGON", &["CONVERSION_2"], 300));
    b.sent_in.push(false);
    let mut actions = moves("AGILITY", "AGILITY");
    actions[0] = Action {
        is_switch: true,
        target: 2,
        ..action(0, "SWITCH", 0)
    };
    start_round(&mut b, &d, &c, actions);
    let trace = finish(&mut b, &d, &c);
    assert_eq!(b.slot_party_index[0], 2);
    assert_eq!(b.player_party[0].hp, 34);
    assert_eq!(
        b.player[0].mon.moves[0].1,
        d.move_("CONVERSION_2").unwrap().pp
    );
    assert!(b.player[0].last_move.is_none());
    assert!(b.current_move.is_none());
    assert_eq!(b.action_finished_projection()["completed"], 4);
    let switch = trace
        .completions
        .iter()
        .find(|c| c["scheduled_actor"] == 0)
        .unwrap();
    assert_eq!(switch["terminal"], "End2");
    assert_eq!(switch["scanned_faints"], true);
}

fn tick_button(b: &mut DoubleBattle, d: &Pokedex, c: &TypeChart, button: Option<GbButton>) {
    let mut input = InputState::new();
    input.begin_frame();
    if let Some(button) = button {
        input.press(button);
    }
    assert!(b.update_ui(d, c, &input));
    b.native_present_text_printer(&input, false);
}

#[test]
fn voluntary_switch_spikes_ko_waits_for_actual_required_party_return() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = board(&d, &c, 100, 34, StatusCondition::None, HEAL_SEED);
    let mut doomed = mon(&d, "RATTATA", &["TACKLE"], 120);
    doomed.hp = 1;
    b.player_party.push(doomed);
    b.player_party.push(mon(&d, "NATU", &["PECK"], 80));
    b.sent_in.extend([false, false]);
    b.spikes[0] = 3;
    let other_pp = b.enemy[0].mon.moves[1].1;
    let mut actions = moves("AGILITY", "AGILITY");
    actions[0] = Action {
        is_switch: true,
        target: 2,
        ..action(0, "SWITCH", 0)
    };
    start_round(&mut b, &d, &c, actions);
    for frame in 0..24000 {
        if b.forced_replacement_slot.is_some() {
            break;
        }
        tick_button(
            &mut b,
            &d,
            &c,
            if frame % 2 == 0 {
                Some(GbButton::A)
            } else {
                None
            },
        );
    }
    assert_eq!(b.forced_replacement_slot, Some(0));
    assert_eq!(b.slot_party_index[0], 2);
    assert_eq!(b.player_party[2].hp, 0);
    assert_eq!(
        b.enemy[0].mon.moves[1].1, other_pp,
        "next scheduled action cannot pass the replacement controller"
    );
    let pending = b.action_finished_projection();
    assert_eq!(pending["completed"], 0);
    assert_eq!(pending["pending"]["terminal"], "End2");
    assert_eq!(pending["pending"]["stage"], "TryFinish");
    assert_eq!(pending["pending"]["scanned_faints"], true);
    // Real D-pad/A party input chooses the declared fourth party row.
    assert_eq!(b.bench_order(), vec![2, 1, 0, 3]);
    for _ in 0..3 {
        tick_button(&mut b, &d, &c, Some(GbButton::Down));
        tick_button(&mut b, &d, &c, None);
    }
    assert_eq!(b.bench_order()[b.cursor], 3);
    tick_button(&mut b, &d, &c, Some(GbButton::A));
    tick_button(&mut b, &d, &c, None);
    tick_button(&mut b, &d, &c, Some(GbButton::A));
    assert_eq!(b.slot_party_index[0], 3);
    assert!(b.forced_replacement_slot.is_none());
    assert_eq!(
        b.action_finished_projection()["completed"],
        0,
        "entry text still owns the same switch completion"
    );
    let trace = finish(&mut b, &d, &c);
    assert_eq!(b.player[0].mon.species, "NATU");
    let switch = trace
        .completions
        .iter()
        .find(|c| c["scheduled_actor"] == 0)
        .unwrap();
    assert_eq!(switch["terminal"], "End2");
    assert_eq!(switch["scanned_faints"], true);
}

#[test]
fn actual_ai_medicine_uses_finishaction_without_try_finish() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = board(&d, &c, 100, 34, StatusCondition::None, HEAL_SEED);
    b.enemy[0].mon.hp = 34;
    let pp = b.enemy[0].mon.moves.clone();
    let mut actions = moves("AGILITY", "AGILITY");
    actions[1] = Action {
        is_item: true,
        item: Some(("POTION".into(), 0)),
        ..action(1, "POTION", 1)
    };
    start_round(&mut b, &d, &c, actions);
    let trace = finish(&mut b, &d, &c);
    assert_eq!(b.enemy[0].mon.hp, 54);
    assert_eq!(b.enemy[0].mon.moves, pp);
    assert!(trace.messages.iter().any(|s| s.contains("used POTION!")));
    let item = trace
        .completions
        .iter()
        .find(|c| c["scheduled_actor"] == 1)
        .unwrap();
    assert_eq!(item["terminal"], "FinishAction");
    assert_eq!(item["scanned_faints"], false);
}

#[test]
fn faint_experience_and_real_lesson_finish_before_required_replacement_installs() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let growth = firered_data::Growth::load();
    let mut lead = Mon::new(&d, "SNORLAX", 50, &["TACKLE"]);
    lead.speed = 500;
    lead.attack = 500;
    let mut learner = Mon::new(
        &d,
        "CHARMANDER",
        18,
        &["SCRATCH", "GROWL", "EMBER", "METAL_CLAW"],
    );
    learner.exp = growth.exp_for_level("CHARMANDER", 19) - 1;
    learner.speed = 400;
    learner.max_hp = 500;
    learner.hp = 500;
    learner.moves[2].1 = 7;
    let mut fainted = Mon::new(&d, "RATTATA", 5, &["TACKLE"]);
    fainted.hp = 1;
    fainted.speed = 1;
    let mut survivor = Mon::new(&d, "SNORLAX", 30, &["TACKLE"]);
    survivor.max_hp = 1000;
    survivor.hp = 1000;
    survivor.speed = 2;
    let mut b = DoubleBattle::new_trainer_rng(
        &d,
        &[lead, learner],
        "TEST",
        "TEST",
        0,
        vec![fainted, survivor, Mon::new(&d, "NATU", 5, &["PECK"])],
        EncounterRng::from_native_state(HEAL_SEED),
        true,
        0,
    );
    settle_intro(&mut b, &d, &c);
    b.live_action_callbacks = true;
    b.obedience.exempt = true;
    b.text_speed = 2;
    start_round(
        &mut b,
        &d,
        &c,
        [
            action(0, "TACKLE", 1),
            action(1, "TACKLE", 0),
            action(2, "EMBER", 3),
            action(3, "TACKLE", 2),
        ],
    );
    for frame in 0..24000 {
        if b.move_learn.is_some() {
            break;
        }
        tick_button(
            &mut b,
            &d,
            &c,
            if frame % 2 == 0 {
                Some(GbButton::A)
            } else {
                None
            },
        );
    }
    assert_eq!(b.move_learn, Some((1, "SMOKESCREEN".into())));
    assert!(
        b.live_strike.is_none() && b.native_move_end.is_none(),
        "the actual move script reached End before its EXP/lesson callback"
    );
    assert_eq!(b.enemy[0].mon.species, "RATTATA");
    assert_eq!(b.enemy[0].mon.hp, 0);
    assert_eq!(
        b.enemy_bench[0].species, "NATU",
        "EXP/lesson cannot install the replacement early"
    );
    assert_eq!(
        b.player[1].mon.moves[2].1, 7,
        "later selected action still owns unspent PP"
    );
    let owner = b.action_finished_projection();
    assert_eq!(owner["completed"], 0);
    assert_eq!(owner["pending"]["stage"], "TryFinish");
    assert_eq!(owner["pending"]["scanned_faints"], true);
    assert_eq!(owner["pending"]["replacements_started"], false);
    let rng = (b.rng.calls(), b.rng.state());
    for _ in 0..120 {
        tick_button(&mut b, &d, &c, None);
    }
    assert_eq!(b.enemy[0].mon.species, "RATTATA");
    assert_eq!((b.rng.calls(), b.rng.state()), rng);
    assert_eq!(b.player[1].mon.moves[2].1, 7);
    // The existing lesson-result entry is the actual menu callback; the
    // learned/declined text and remaining EXP still run through update_ui.
    assert!(b.finish_move_learning(None, &d));
    assert_eq!(b.enemy[0].mon.species, "RATTATA");
    let _ = finish(&mut b, &d, &c);
    assert_eq!(b.enemy[0].mon.species, "NATU");
    assert_eq!(
        b.enemy[0].mon.moves[0].1,
        d.move_("PECK").unwrap().pp,
        "the new mon cannot execute the departed RATTATA's frozen action"
    );
    assert_eq!(b.player[1].mon.moves[2].1, 6);
    assert_eq!(b.action_finished_projection()["completed"], 4);
}

#[test]
fn initially_absent_fourth_slot_uses_nothing_without_becoming_script_attacker() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = board(&d, &c, 200, 34, StatusCondition::None, HEAL_SEED);
    // Initial declared HP, before selection; no completed history is seeded.
    b.enemy[1].mon.hp = 0;
    let pp = b.enemy[1].mon.moves[0].1;
    start_round(&mut b, &d, &c, moves("AGILITY", "AGILITY"));
    let _ = finish(&mut b, &d, &c);
    assert_eq!(b.enemy[1].mon.moves[0].1, pp);
    let end = b.action_finished_projection();
    assert_eq!(end["last"]["scheduled_actor"], 3);
    assert_eq!(end["last"]["native_attacker"], 2);
    assert_eq!(end["last"]["terminal"], "NothingIsFainted");
    assert_eq!(end["completed"], 4);
}

#[test]
fn selected_slot_fainted_then_replaced_cannot_execute_the_departed_action() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = board(&d, &c, 200, 34, StatusCondition::None, HEAL_SEED);
    b.player[0].mon.moves.push(("SWIFT".into(), 20));
    b.player[0].party_moves = b.player[0].mon.moves.clone();
    b.player_party[0].moves = b.player[0].mon.moves.clone();
    b.enemy[1].mon.hp = 1;
    b.enemy_bench.push(mon(&d, "NATU", &["TELEPORT"], 50));
    let actions = [
        action(0, "SWIFT", 3),
        action(1, "AGILITY", 1),
        action(2, "SPLASH", 2),
        action(3, "SPLASH", 3),
    ];
    start_round(&mut b, &d, &c, actions);
    let trace = finish(&mut b, &d, &c);
    assert!(trace.messages.iter().any(|s| s.contains("fainted!")));
    assert_eq!(b.enemy[1].mon.species, "NATU");
    assert_eq!(b.enemy[1].mon.moves[0].0, "TELEPORT");
    assert_eq!(b.enemy[1].mon.moves[0].1, d.move_("TELEPORT").unwrap().pp);
    let end = b.action_finished_projection();
    assert_eq!(end["last"]["scheduled_actor"], 3);
    assert_eq!(end["last"]["terminal"], "CancelPartner");
    assert_eq!(
        end["last"]["native_attacker"], 2,
        "CANCEL_PARTNER dispatches FINISHED without assigning the replaced bank as attacker"
    );
    assert_eq!(end["completed"], 4);
    assert!(end["pending"].is_null());
}

#[test]
fn later_absent_use_move_installs_scheduled_attacker_without_a_replacement() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = board(&d, &c, 200, 34, StatusCondition::None, HEAL_SEED);
    b.player[0].mon.moves.push(("SWIFT".into(), 20));
    b.player[0].party_moves = b.player[0].mon.moves.clone();
    b.player_party[0].moves = b.player[0].mon.moves.clone();
    b.enemy[1].mon.hp = 1;
    let pp = b.enemy[1].mon.moves[0].1;
    start_round(
        &mut b,
        &d,
        &c,
        [
            action(0, "SWIFT", 3),
            action(1, "AGILITY", 1),
            action(2, "SPLASH", 2),
            action(3, "SPLASH", 3),
        ],
    );
    let trace = finish(&mut b, &d, &c);
    assert!(trace.messages.iter().any(|s| s.contains("fainted!")));
    assert_eq!(b.enemy[1].mon.hp, 0);
    assert_eq!(b.enemy[1].mon.moves[0].1, pp);
    let end = b.action_finished_projection();
    assert_eq!(end["last"]["scheduled_actor"], 3);
    assert_eq!(end["last"]["terminal"], "FinishAction");
    assert_eq!(
        end["last"]["native_attacker"], 3,
        "UseMove assigns its scheduled bank before checking the later absent flag"
    );
    assert_eq!(end["completed"], 4);
}
