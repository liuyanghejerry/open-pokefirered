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
    typed_substitute_damage_captions: BTreeSet<String>,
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
            if page.phase == DoubleStrikePhase::FaintCaption {
                trace.messages.insert(page.printer.visible_lines().join("\n"));
            }
            if page.phase == DoubleStrikePhase::BoostCaptionWait && page.printer.typed() {
                if let Some(boost) = page.stat_boost.as_ref().filter(|boost| boost.failed) {
                    trace
                        .typed_stat_failure_captions
                        .insert(boost.caption.clone());
                }
            }
            // CHAR_PROMPT_CLEAR leaves the complete visible page waiting
            // inside Printing; typed() is only true after confirmation has
            // advanced to the empty EOS page. Observe the renderer's real
            // two visible lines before that clear, not the later empty page.
            if page.phase == DoubleStrikePhase::SubstituteDamageCaption
                && page.printer.waiting()
                && page.printer.revealed()
                    >= page
                        .printer
                        .lines()
                        .iter()
                        .map(|line| line.chars().count())
                        .sum()
            {
                trace
                    .typed_substitute_damage_captions
                    .insert(page.printer.visible_lines().join("\n"));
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
    trace.native_complete.contains(&73)
        || trace
            .messages
            .iter()
            .any(|s| s.contains(" transformed\ninto the ") && s.ends_with(" type!"))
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
    b.admit_test_enemy(mon(&d, "NATU", &["TELEPORT"], 50));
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

// Original MoveEnd history regressions through the existing real queued UI.
// Reuses mon/action/start_round/finish and observes the ActionFinished boundary.
// No history register or live RNG is written. No product API is assumed.

fn producer_board(
    d: &Pokedex,
    c: &TypeChart,
    speed: u16,
    hp: u16,
    status: StatusCondition,
) -> DoubleBattle {
    // These level-50 moves are available through native level-up/TM/egg data.
    // All species, moves, stats, HP and status are declared before intro.
    let mut receiver = mon(d, "PORYGON", &["AGILITY", "CONVERSION_2", "PSYBEAM"], speed);
    receiver.hp = hp;
    receiver.status = Some(status);
    let mut b = DoubleBattle::new_trainer_rng(
        d,
        &[receiver, mon(d, "MAGIKARP", &["SPLASH"], 140)],
        "TEST",
        "TEST",
        0,
        vec![
            mon(d, "DELIBIRD", &["PRESENT", "AERIAL_ACE", "SPLASH"], 150),
            mon(d, "PIDGEY", &["SAND_ATTACK", "AGILITY", "PROTECT"], 130),
        ],
        EncounterRng::from_native_state(HEAL_SEED),
        true,
        0,
    );
    settle_intro(&mut b, d, c);
    assert_eq!(b.rng.state(), HEAL_SEED);
    assert_eq!(b.rng.calls(), 0);
    b.live_action_callbacks = true;
    b.grants_exp = false;
    b.obedience.exempt = true;
    b.text_speed = 2;
    b
}

fn producer_completion(trace: &Trace, actor: usize) -> &serde_json::Value {
    let records: Vec<_> = trace
        .completions
        .iter()
        .filter(|entry| entry["scheduled_actor"].as_u64() == Some(actor as u64))
        .collect();
    assert_eq!(
        records.len(),
        1,
        "one actual scheduled completion: {records:?}"
    );
    let record = records[0];
    assert_eq!(record["native_attacker"].as_u64(), Some(actor as u64));
    record
}

#[test]
fn moveend_agility_writes_its_self_target_before_action_finished() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for hp in [34, 148] {
        let mut b = producer_board(&d, &c, 100, hp, StatusCondition::None);
        let pp = b.player[0].mon.moves[0].1;
        start_round(
            &mut b,
            &d,
            &c,
            [
                action(0, "AGILITY", 0),
                action(1, "PRESENT", 0),
                action(2, "SPLASH", 2),
                action(3, "AGILITY", 3),
            ],
        );
        let trace = finish(&mut b, &d, &c);
        assert_present(&trace, hp == 148);
        assert_eq!(b.last_order, [1, 2, 3, 0]);
        assert_eq!(b.player[0].stages.speed, 2);
        assert_eq!(b.player[0].mon.moves[0].1, pp - 1);
        let ended = producer_completion(&trace, 0);
        assert_eq!(ended["last_landed_before"], "AGILITY", "{ended}");
        assert_eq!(
            ended["last_hit_type_before"],
            serde_json::json!(d.move_("AGILITY").unwrap().type_id),
            "{ended}"
        );
        assert_eq!(ended["last_hit_by_before"], 0, "{ended}");
        assert!(ended["last_landed_after"].is_null(), "{ended}");
        assert!(ended["last_hit_type_after"].is_null(), "{ended}");
        assert_eq!(ended["last_hit_by_after"], 0, "{ended}");
        assert_eq!(b.player[0].last_hit_by, Some((Side::Player, 0)));
    }
}

#[test]
fn moveend_successful_conversion_two_writes_normal_self_before_cleanup() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = producer_board(&d, &c, 100, 34, StatusCondition::None);
    let original = b.player[0].mon.type_ids.clone();
    let pp = b.player[0].mon.moves[1].1;
    start_round(
        &mut b,
        &d,
        &c,
        [
            action(0, "CONVERSION_2", 0),
            action(1, "PRESENT", 0),
            action(2, "SPLASH", 2),
            action(3, "AGILITY", 3),
        ],
    );
    let trace = finish(&mut b, &d, &c);
    assert_present(&trace, false);
    assert!(
        changed(&trace),
        "actual C2 consumer must succeed: {:?}",
        trace.messages
    );
    assert_ne!(b.player[0].mon.type_ids, original);
    assert_eq!(b.player[0].mon.moves[1].1, pp - 1);
    let ended = producer_completion(&trace, 0);
    assert_eq!(ended["last_landed_before"], "CONVERSION_2", "{ended}");
    assert_eq!(
        ended["last_hit_type_before"],
        serde_json::json!(d.move_("CONVERSION_2").unwrap().type_id),
        "{ended}"
    );
    assert_eq!(ended["last_hit_by_before"], 0, "{ended}");
    assert!(ended["last_landed_after"].is_null(), "{ended}");
    assert!(ended["last_hit_type_after"].is_null(), "{ended}");
    assert_eq!(ended["last_hit_by_after"], 0, "{ended}");
}

#[test]
fn moveend_late_sand_attack_supplies_ground_for_next_fast_conversion_two() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = producer_board(&d, &c, 200, 148, StatusCondition::None);
    let original = b.player[0].mon.type_ids.clone();
    let sand_pp = b.enemy[1].mon.moves[0].1;
    start_round(
        &mut b,
        &d,
        &c,
        [
            action(0, "AGILITY", 0),
            action(1, "SPLASH", 1),
            action(2, "SPLASH", 2),
            action(3, "SAND_ATTACK", 0),
        ],
    );
    let first = finish(&mut b, &d, &c);
    let first_order = b.last_order;
    let first_accuracy = b.player[0].stages.accuracy;
    let first_hp = b.player[0].mon.hp;
    let first_sand_pp = b.enemy[1].mon.moves[0].1;
    let first_move = b.player[0].last_hit_move.clone();
    let first_type = b.player[0].last_hit_type;
    let first_source = b.player[0].last_hit_by;
    let first_completion = producer_completion(&first, 0).clone();
    let first_snapshot = serde_json::json!({
        "order":first_order,"accuracy":first_accuracy,"hp":first_hp,
        "sand_pp":first_sand_pp,"last_landed":first_move,
        "last_hit_type":first_type,"last_hit_by":first_source.map(|(side,slot)|battler_index(side,slot)),
        "receiver_completion":first_completion,"messages":first.messages
    });
    let c2_pp = b.player[0].mon.moves[1].1;
    start_round(
        &mut b,
        &d,
        &c,
        [
            action(0, "CONVERSION_2", 0),
            action(1, "SPLASH", 1),
            action(2, "SPLASH", 2),
            action(3, "AGILITY", 3),
        ],
    );
    let second = finish(&mut b, &d, &c);
    assert!(
        changed(&second),
        "late real Ground input must qualify; first={first_snapshot}, second={:?}",
        second.messages
    );
    assert_eq!(first_order, [0, 1, 2, 3]);
    assert_eq!(first_accuracy, -1, "Sand Attack really hit");
    assert_eq!(first_hp, 148, "this is not a damage-only producer");
    assert_eq!(first_sand_pp, sand_pp - 1);
    assert_eq!(first_move.as_deref(), Some("SAND_ATTACK"));
    assert_eq!(first_type, d.type_id("TYPE_GROUND"));
    assert_eq!(first_source, Some((Side::Enemy, 1)));
    assert_eq!(first_completion["last_hit_by_after"], 0);
    assert_eq!(b.last_order[0], 0);
    assert_ne!(b.player[0].mon.type_ids, original);
    assert_eq!(b.player[0].mon.moves[1].1, c2_pp - 1);
    assert_eq!(producer_completion(&second, 0)["last_hit_by_after"], 0);
}

#[test]
fn moveend_protected_nonself_move_does_not_relabel_actor_as_its_own_source() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = producer_board(&d, &c, 100, 148, StatusCondition::None);
    let pp = b.player[0].mon.moves[2].1;
    let target_hp = b.enemy[1].mon.hp;
    start_round(
        &mut b,
        &d,
        &c,
        [
            action(0, "PSYBEAM", 3),
            action(1, "AERIAL_ACE", 0),
            action(2, "SPLASH", 2),
            action(3, "PROTECT", 3),
        ],
    );
    let trace = finish(&mut b, &d, &c);
    assert_eq!(b.last_order, [3, 1, 2, 0]);
    assert!(trace
        .messages
        .iter()
        .any(|s| s.contains("protected itself!")));
    assert!(b.player[0].mon.hp < 148 && b.player[0].mon.hp > 0);
    assert_eq!(b.enemy[1].mon.hp, target_hp);
    assert_eq!(b.player[0].mon.moves[2].1, pp - 1);
    let ended = producer_completion(&trace, 0);
    assert_eq!(ended["last_landed_before"], "AERIAL_ACE", "{ended}");
    assert_eq!(
        ended["last_hit_type_before"],
        serde_json::json!(d.type_id("TYPE_FLYING").unwrap())
    );
    assert_eq!(ended["last_hit_by_before"], 1, "{ended}");
    assert_eq!(ended["last_hit_by_after"], 1, "{ended}");
    // NO_EFFECT affects LastLanded, not the target's source assignment.
    assert_eq!(b.enemy[1].last_hit_move.as_deref(), Some("UNAVAILABLE"));
    assert!(b.enemy[1].last_hit_type.is_none());
    assert_eq!(b.enemy[1].last_hit_by, Some((Side::Player, 0)));
}

#[test]
fn moveend_asleep_nonself_move_keeps_actor_source_and_writes_actual_target() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = producer_board(&d, &c, 100, 148, StatusCondition::Sleep(2));
    let pp = b.player[0].mon.moves[2].1;
    let target_hp = b.enemy[1].mon.hp;
    start_round(
        &mut b,
        &d,
        &c,
        [
            action(0, "PSYBEAM", 3),
            action(1, "AERIAL_ACE", 0),
            action(2, "SPLASH", 2),
            action(3, "AGILITY", 3),
        ],
    );
    let trace = finish(&mut b, &d, &c);
    assert_eq!(b.last_order, [1, 2, 3, 0]);
    assert!(trace.messages.iter().any(|s| s.contains("asleep")));
    assert_eq!(b.player[0].status, StatusCondition::Sleep(1));
    assert_eq!(b.player[0].mon.moves[2].1, pp, "canceller does not pay PP");
    assert!(b.player[0].mon.hp < 148 && b.player[0].mon.hp > 0);
    assert_eq!(b.enemy[1].mon.hp, target_hp);
    let ended = producer_completion(&trace, 0);
    assert_eq!(ended["last_landed_before"], "AERIAL_ACE", "{ended}");
    assert_eq!(
        ended["last_hit_type_before"],
        serde_json::json!(d.type_id("TYPE_FLYING").unwrap())
    );
    assert_eq!(ended["last_hit_by_before"], 1, "{ended}");
    assert_eq!(ended["last_hit_by_after"], 1, "{ended}");
    // Original asleep script reaches MoveEnd; OBEYS gates Landed/type,
    // while LastHitBy writes the already selected target independently.
    assert_eq!(b.enemy[1].last_hit_move.as_deref(), Some("UNAVAILABLE"));
    assert!(b.enemy[1].last_hit_type.is_none());
    assert_eq!(b.enemy[1].last_hit_by, Some((Side::Player, 0)));
}

fn moveend_control_board(
    d: &Pokedex,
    c: &TypeChart,
    player: [Mon; 2],
    enemy: [Mon; 2],
) -> DoubleBattle {
    moveend_control_board_seed(d, c, player, enemy, HEAL_SEED)
}

fn moveend_control_board_seed(
    d: &Pokedex,
    c: &TypeChart,
    player: [Mon; 2],
    enemy: [Mon; 2],
    seed: u32,
) -> DoubleBattle {
    let mut b = DoubleBattle::new_trainer_rng(
        d,
        &player,
        "TEST",
        "TEST",
        0,
        Vec::from(enemy),
        EncounterRng::from_native_state(seed),
        true,
        0,
    );
    settle_intro(&mut b, d, c);
    assert_eq!(b.rng.state(), seed);
    assert_eq!(b.rng.calls(), 0);
    b.live_action_callbacks = true;
    b.grants_exp = false;
    b.obedience.exempt = true;
    b.text_speed = 2;
    b
}

// Original 037335f4: battle_util.c CANCELLER_BIDE advances its tracker
// before returning to StoringEnergy/Attack/NoEnergyToAttack. Only the last
// two scripts (battle_scripts_1.s:3251/3275) enter attackcanceler again;
// Cmd_attackcanceler:846-865 then sets OBEYS without a new obedience roll.
// These queues obtain Bide's state and stored damage from actual actions.
fn bide_after_real_middle_round(
    d: &Pokedex,
    c: &TypeChart,
    take_damage: bool,
) -> (DoubleBattle, u8, u16) {
    let mut b = moveend_control_board(
        d,
        c,
        [
            mon(d, "SEEDOT", &["BIDE", "SPLASH"], 100),
            mon(d, "MAGIKARP", &["SPLASH"], 140),
        ],
        [
            mon(d, "DELIBIRD", &["AERIAL_ACE", "SPLASH"], 150),
            mon(d, "MAGIKARP", &["SPLASH"], 130),
        ],
    );
    let pp = b.player[0].mon.moves[0].1;
    let hp = b.player[0].mon.hp;
    start_round(
        &mut b,
        d,
        c,
        [
            action(0, "BIDE", 0),
            action(1, "SPLASH", 1),
            action(2, "SPLASH", 2),
            action(3, "SPLASH", 3),
        ],
    );
    let _ = finish(&mut b, d, c);
    assert_eq!(b.last_order, [1, 2, 3, 0]);
    assert_eq!(b.player[0].bide_phase, 2);
    assert!(b.player[0].multiple_turns);
    assert_eq!(b.player[0].last_move.as_deref(), Some("BIDE"));
    assert_eq!(b.player[0].last_resulting_move.as_deref(), Some("BIDE"));
    assert_eq!(b.player[0].last_printed_move.as_deref(), Some("BIDE"));
    assert_eq!(b.player[0].mon.moves[0].1, pp - 1);
    start_round(
        &mut b,
        d,
        c,
        [
            action(0, "BIDE", 0),
            if take_damage {
                action(1, "AERIAL_ACE", 0)
            } else {
                action(1, "SPLASH", 1)
            },
            action(2, "SPLASH", 2),
            action(3, "SPLASH", 3),
        ],
    );
    let middle = finish(&mut b, d, c);
    assert_eq!(b.player[0].bide_phase, 3);
    assert!(b.player[0].multiple_turns);
    assert_eq!(b.player[0].last_move.as_deref(), Some("UNAVAILABLE"));
    assert_eq!(
        b.player[0].last_resulting_move.as_deref(),
        Some("UNAVAILABLE")
    );
    assert_eq!(b.player[0].last_printed_move.as_deref(), Some("BIDE"));
    assert_eq!(b.player[0].mon.moves[0].1, pp - 1);
    assert!(middle
        .messages
        .iter()
        .any(|s| s.contains("is biding its time!")));
    assert!(!middle.messages.iter().any(|s| s.contains("used BIDE!")));
    let stored = hp - b.player[0].mon.hp;
    assert_eq!(b.player[0].bide_stored, u32::from(stored));
    if take_damage {
        assert!(stored > 0);
        assert_eq!(b.player[0].bide_source, Some((Side::Enemy, 0)));
    } else {
        assert_eq!(stored, 0);
        assert_eq!(b.player[0].bide_source, None);
    }
    (b, pp, stored)
}

#[test]
fn moveend_bide_real_middle_store_keeps_canceller_unobeyed() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for take_damage in [false, true] {
        let (b, _, _) = bide_after_real_middle_round(&d, &c, take_damage);
        assert_eq!(b.action_finished_projection()["completed"], 8);
    }
}

// finish() first observes the preceding round's persistent last receipt.
// Bound this test's observer to the real completion counter before selection.
fn bide_release_completion(trace: &Trace, completed_before: u64) -> &serde_json::Value {
    let records: Vec<_> = trace
        .completions
        .iter()
        .filter(|entry| {
            entry["serial"]
                .as_u64()
                .is_some_and(|serial| serial > completed_before)
                && entry["scheduled_actor"] == 0
        })
        .collect();
    assert_eq!(
        records.len(),
        1,
        "one current-round Bide completion: {records:?}"
    );
    let ended = records[0];
    assert_eq!(ended["serial"].as_u64(), Some(completed_before + 4));
    assert_eq!(ended["native_attacker"], 0);
    ended
}

#[test]
fn moveend_bide_real_damaged_release_sets_obeys_and_records_exact_source_target() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let (mut b, pp, stored) = bide_after_real_middle_round(&d, &c, true);
    let completed_before = b.action_finished_projection()["completed"]
        .as_u64()
        .unwrap();
    assert_eq!(completed_before, 8);
    let hp: [u16; 4] = std::array::from_fn(|id| {
        let (side, slot) = battler_at(id);
        b.battler(side, slot).mon.hp
    });
    // The actual source acts first and then receives the slower release.
    // Its ActionFinished already ran, so the incoming Bide record remains
    // observable instead of being cleared by its own later completion.
    start_round(
        &mut b,
        &d,
        &c,
        [
            action(0, "BIDE", 0),
            action(1, "SPLASH", 1),
            action(2, "SPLASH", 2),
            action(3, "SPLASH", 3),
        ],
    );
    let release = finish(&mut b, &d, &c);
    assert_eq!(b.last_order, [1, 2, 3, 0]);
    assert_eq!(b.enemy[0].mon.hp, hp[1] - stored * 2);
    for id in [0, 2, 3] {
        let (side, slot) = battler_at(id);
        assert_eq!(b.battler(side, slot).mon.hp, hp[id]);
    }
    assert_eq!(b.player[0].last_move.as_deref(), Some("BIDE"));
    assert_eq!(b.player[0].last_resulting_move.as_deref(), Some("BIDE"));
    assert_eq!(b.player[0].last_printed_move.as_deref(), Some("BIDE"));
    assert_eq!(b.enemy[0].last_hit_move.as_deref(), Some("BIDE"));
    assert_eq!(
        b.enemy[0].last_hit_type,
        Some(d.move_("BIDE").unwrap().type_id)
    );
    assert_eq!(b.enemy[0].last_hit_by, Some((Side::Player, 0)));
    assert_eq!(b.player[0].mon.moves[0].1, pp - 1);
    assert_eq!(b.player[0].bide_phase, 0);
    assert_eq!(b.player[0].bide_stored, 0);
    assert_eq!(b.player[0].bide_source, None);
    assert!(!b.player[0].multiple_turns && b.player[0].locked_action.is_none());
    assert!(!release.messages.iter().any(|s| s.contains("used BIDE!")));
    assert_eq!(
        bide_release_completion(&release, completed_before)["terminal"],
        "End"
    );
}

#[test]
fn moveend_bide_real_empty_release_sets_obeys_despite_but_it_failed() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let (mut b, pp, _) = bide_after_real_middle_round(&d, &c, false);
    let completed_before = b.action_finished_projection()["completed"]
        .as_u64()
        .unwrap();
    assert_eq!(completed_before, 8);
    let hp: [u16; 4] = std::array::from_fn(|id| {
        let (side, slot) = battler_at(id);
        b.battler(side, slot).mon.hp
    });
    start_round(
        &mut b,
        &d,
        &c,
        [
            action(0, "BIDE", 0),
            action(1, "SPLASH", 1),
            action(2, "SPLASH", 2),
            action(3, "SPLASH", 3),
        ],
    );
    let release = finish(&mut b, &d, &c);
    for id in 0..4 {
        let (side, slot) = battler_at(id);
        assert_eq!(b.battler(side, slot).mon.hp, hp[id]);
    }
    assert_eq!(b.player[0].last_move.as_deref(), Some("BIDE"));
    assert_eq!(b.player[0].last_resulting_move.as_deref(), Some("BIDE"));
    assert_eq!(b.player[0].last_printed_move.as_deref(), Some("BIDE"));
    assert_eq!(b.player[0].mon.moves[0].1, pp - 1);
    assert_eq!(b.player[0].bide_phase, 0);
    assert!(!b.player[0].multiple_turns && b.player[0].locked_action.is_none());
    assert!(release.messages.iter().any(|s| s == "But it failed!"));
    assert!(!release.messages.iter().any(|s| s.contains("used BIDE!")));
    let ended = bide_release_completion(&release, completed_before);
    assert_eq!(ended["terminal"], "End");
    assert_eq!(ended["last_landed_before"], "UNAVAILABLE");
    assert_eq!(ended["last_hit_by_before"], 0);
    assert!(ended["last_landed_after"].is_null());
}

#[test]
fn moveend_substitute_hit_produces_incoming_without_bearer_hp_damage() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = producer_board(&d, &c, 200, 148, StatusCondition::None);
    // Initial declared volatile state, before any selected action.
    b.player[0].sub_hp = 40;
    let body = b.player[0].mon.hp;
    let expected_substitute_caption = format!(
        "The SUBSTITUTE took damage\nfor {}!",
        b.player[0].mon.display_name()
    );
    start_round(
        &mut b,
        &d,
        &c,
        [
            action(0, "AGILITY", 0),
            action(1, "AERIAL_ACE", 0),
            action(2, "SPLASH", 2),
            action(3, "AGILITY", 3),
        ],
    );
    let first = finish(&mut b, &d, &c);
    assert_eq!(b.last_order[0], 0);
    assert_eq!(b.player[0].mon.hp, body);
    assert!(b.player[0].sub_hp > 0 && b.player[0].sub_hp < 40);
    assert!(
        first
            .typed_substitute_damage_captions
            .contains(&expected_substitute_caption),
        "the actual substitute controller must print the complete page: {:?}",
        first.typed_substitute_damage_captions
    );
    let landed = b.player[0].last_hit_move.clone();
    let hit_type = b.player[0].last_hit_type;
    let source = b.player[0].last_hit_by;
    let original = b.player[0].mon.type_ids.clone();
    let pp = b.player[0].mon.moves[1].1;
    start_round(
        &mut b,
        &d,
        &c,
        [
            action(0, "CONVERSION_2", 0),
            action(1, "SPLASH", 1),
            action(2, "SPLASH", 2),
            action(3, "AGILITY", 3),
        ],
    );
    let second = finish(&mut b, &d, &c);
    assert!(changed(&second),"substitute still records original incoming move: landed={landed:?}, type={hit_type:?}, source={source:?}, messages={:?}",second.messages);
    assert_eq!(landed.as_deref(), Some("AERIAL_ACE"));
    assert_eq!(hit_type, d.type_id("TYPE_FLYING"));
    assert_eq!(source, Some((Side::Enemy, 0)));
    assert_ne!(b.player[0].mon.type_ids, original);
    assert_eq!(b.player[0].mon.moves[1].1, pp - 1);
}

#[test]
fn moveend_first_charge_records_a_move_but_conversion_two_rejects_multiple_turn_source() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = moveend_control_board(
        &d,
        &c,
        [
            mon(&d, "BLASTOISE", &["SKULL_BASH"], 200),
            mon(&d, "MAGIKARP", &["SPLASH"], 140),
        ],
        [
            mon(&d, "PORYGON", &["CONVERSION_2"], 100),
            mon(&d, "MAGIKARP", &["SPLASH"], 130),
        ],
    );
    let types = b.enemy[0].mon.type_ids.clone();
    let hp = b.enemy[0].mon.hp;
    let charge_pp = b.player[0].mon.moves[0].1;
    let c2_pp = b.enemy[0].mon.moves[0].1;
    start_round(
        &mut b,
        &d,
        &c,
        [
            action(0, "SKULL_BASH", 1),
            action(1, "CONVERSION_2", 1),
            action(2, "SPLASH", 2),
            action(3, "SPLASH", 3),
        ],
    );
    // The existing charge command returns its actual queued message before
    // the slower consumer is dispatched. Read the command boundary only.
    let landed = b.enemy[0].last_hit_move.clone();
    let hit_type = b.enemy[0].last_hit_type;
    let source = b.enemy[0].last_hit_by;
    let multiple = b.player[0].multiple_turns;
    let trace = finish(&mut b, &d, &c);
    assert!(
        failed(&trace),
        "real Conversion2 must reject an active two-turn source: {:?}",
        trace.messages
    );
    assert!(!changed(&trace));
    assert_eq!(landed.as_deref(), Some("SKULL_BASH"));
    assert_eq!(hit_type, d.type_id("TYPE_NORMAL"));
    assert_eq!(source, Some((Side::Player, 0)));
    assert!(multiple && b.player[0].multiple_turns && b.player[0].charging);
    assert_eq!(b.enemy[0].mon.hp, hp);
    assert_eq!(b.enemy[0].mon.type_ids, types);
    assert_eq!(b.player[0].mon.moves[0].1, charge_pp - 1);
    assert_eq!(b.enemy[0].mon.moves[0].1, c2_pp - 1);
}

#[test]
fn moveend_status_spread_commits_each_actual_target_before_next_target() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = moveend_control_board(
        &d,
        &c,
        [
            mon(&d, "PIKACHU", &["GROWL"], 100),
            mon(&d, "MAGIKARP", &["SPLASH"], 140),
        ],
        [
            mon(&d, "DELIBIRD", &["SPLASH"], 150),
            mon(&d, "PIDGEY", &["AGILITY"], 130),
        ],
    );
    let hp = [b.enemy[0].mon.hp, b.enemy[1].mon.hp];
    let pp = b.player[0].mon.moves[0].1;
    start_round(
        &mut b,
        &d,
        &c,
        [
            action(0, "GROWL", 1),
            action(1, "SPLASH", 1),
            action(2, "SPLASH", 2),
            action(3, "AGILITY", 3),
        ],
    );
    let trace = finish(&mut b, &d, &c);
    assert_eq!(b.last_order, [1, 2, 3, 0]);
    for slot in 0..2 {
        let target = &b.enemy[slot];
        assert_eq!(target.stages.attack, -1);
        assert_eq!(target.mon.hp, hp[slot]);
        assert_eq!(
            target.last_hit_move.as_deref(),
            Some("GROWL"),
            "target{slot}, messages={:?}",
            trace.messages
        );
        assert_eq!(target.last_hit_type, d.type_id("TYPE_NORMAL"));
        assert_eq!(target.last_hit_by, Some((Side::Player, 0)));
    }
    assert_eq!(b.player[0].mon.moves[0].1, pp - 1);
}

#[test]
fn moveend_full_recover_keeps_zero_result_flags_and_records_self() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = moveend_control_board(
        &d,
        &c,
        [
            mon(&d, "PORYGON", &["RECOVER"], 100),
            mon(&d, "MAGIKARP", &["SPLASH"], 140),
        ],
        [
            mon(&d, "DELIBIRD", &["SPLASH"], 150),
            mon(&d, "MAGIKARP", &["SPLASH"], 130),
        ],
    );
    let hp = b.player[0].mon.hp;
    let pp = b.player[0].mon.moves[0].1;
    start_round(
        &mut b,
        &d,
        &c,
        [
            action(0, "RECOVER", 0),
            action(1, "SPLASH", 1),
            action(2, "SPLASH", 2),
            action(3, "SPLASH", 3),
        ],
    );
    let trace = finish(&mut b, &d, &c);
    assert_eq!(b.player[0].mon.hp, hp);
    assert_eq!(b.player[0].mon.moves[0].1, pp - 1);
    let ended = producer_completion(&trace, 0);
    // Original tryhealhalfhealth -> AlreadyAtFullHp never sets FAILED.
    assert_eq!(ended["last_landed_before"], "RECOVER", "{ended}");
    assert_eq!(
        ended["last_hit_type_before"],
        serde_json::json!(d.type_id("TYPE_NORMAL").unwrap())
    );
    assert_eq!(ended["last_hit_by_before"], 0);
    assert_eq!(ended["last_hit_by_after"], 0);
}

#[test]
fn moveend_safeguard_end2_never_executes_choice_or_history_update() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut user = mon(&d, "PIKACHU", &["THUNDER_WAVE"], 100);
    user.held_item = Some("CHOICE_BAND".into());
    let mut b = moveend_control_board(
        &d,
        &c,
        [user, mon(&d, "MAGIKARP", &["SPLASH"], 140)],
        [
            mon(&d, "PIDGEY", &["AERIAL_ACE"], 150),
            mon(&d, "WOBBUFFET", &["SAFEGUARD"], 130),
        ],
    );
    let target_hp = b.enemy[0].mon.hp;
    let pp = b.player[0].mon.moves[0].1;
    start_round(
        &mut b,
        &d,
        &c,
        [
            action(0, "THUNDER_WAVE", 1),
            action(1, "AERIAL_ACE", 0),
            action(2, "SPLASH", 2),
            action(3, "SAFEGUARD", 3),
        ],
    );
    let trace = finish(&mut b, &d, &c);
    assert!(trace
        .messages
        .iter()
        .any(|s| s.contains("protected by SAFEGUARD!")));
    assert_eq!(b.enemy[0].mon.hp, target_hp);
    assert_eq!(b.enemy[0].status, StatusCondition::None);
    assert_eq!(b.player[0].mon.moves[0].1, pp - 1);
    assert!(b.enemy[0].last_hit_move.is_none() && b.enemy[0].last_hit_type.is_none());
    assert!(
        b.enemy[0].last_hit_by.is_none(),
        "end2 must not invent MoveEnd target source"
    );
    assert!(b.player[0].last_printed_move.is_none() && b.player[0].last_move.is_none());
    assert!(
        b.player[0].choiced.is_none(),
        "end2 skipped the entire Choice stage"
    );
    let ended = producer_completion(&trace, 0);
    assert_eq!(ended["terminal"], "End2");
    assert_eq!(ended["last_landed_before"], "AERIAL_ACE");
    assert_eq!(ended["last_hit_by_before"], 1);
    assert_eq!(ended["last_hit_by_after"], 1);
}

#[test]
fn moveend_real_ground_record_distinguishes_matrix_immunity_from_accuracy_and_wonder_guard_clear() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for (species, ability, seed, want_type, want_choice, want_flags) in [
        ("GENGAR", "LEVITATE", 202, Some(4u8), true, 8u64),
        ("SHEDINJA", "WONDER_GUARD", 202, None, true, 9),
        ("GENGAR", "LEVITATE", 58, None, false, 9),
    ] {
        let mut receiver = mon(&d, species, &["SPITE"], 100);
        receiver.ability = Some(ability.into());
        if species == "SHEDINJA" {
            receiver.hp = 1;
            receiver.max_hp = 1;
        }
        let mut b = moveend_control_board_seed(
            &d,
            &c,
            [receiver, mon(&d, "MAGIKARP", &["SPLASH"], 140)],
            [
                mon(&d, "DELIBIRD", &["PRESENT", "SPLASH"], 150),
                mon(&d, "PIDGEY", &["SAND_ATTACK", "AGILITY"], 50),
            ],
            seed,
        );
        start_round(
            &mut b,
            &d,
            &c,
            [
                action(0, "SPITE", 3),
                action(1, "SPLASH", 1),
                action(2, "SPLASH", 2),
                action(3, "SAND_ATTACK", 0),
            ],
        );
        let _ = finish(&mut b, &d, &c);
        assert_eq!(b.player[0].stages.accuracy, -1);
        assert_eq!(b.player[0].last_hit_move.as_deref(), Some("SAND_ATTACK"));
        assert_eq!(b.player[0].last_hit_type, d.type_id("TYPE_GROUND"));
        assert_eq!(b.player[0].last_hit_by, Some((Side::Enemy, 1)));
        let hp = b.player[0].mon.hp;
        start_round(
            &mut b,
            &d,
            &c,
            [
                action(0, "SPITE", 3),
                action(1, "PRESENT", 0),
                action(2, "SPLASH", 2),
                action(3, "AGILITY", 3),
            ],
        );
        let mut prefix = None;
        let mut terminal = None;
        for _ in 0..8_000 {
            if let Some(p) = b.double_present_projection() {
                // Observe the original clear before Cmd_moveend replaces
                // LastLanded with UNAVAILABLE: misses have just returned
                // from accuracy, hit branches have just run typecalc.
                let after_prefix = if want_choice {
                    p["pc"] == "Choice"
                } else {
                    p["pc"] == "AttackString"
                };
                if prefix.is_none() && after_prefix {
                    let target = &b.player[0];
                    prefix = Some((
                        target.last_hit_move.clone(),
                        target.last_hit_type,
                        target.last_hit_by,
                        p.clone(),
                    ));
                }
                if p["pc"] == "Finish" {
                    terminal = Some(p);
                    break;
                }
            }
            let mut input = InputState::new();
            input.begin_frame();
            assert!(b.update_ui(&d, &c, &input));
            b.native_present_text_printer(&input, false);
        }
        let terminal = terminal.expect("actual native Present result printer and wait finish");
        let (prefix_landed, prefix_type, prefix_source, prefix_pc) =
            prefix.expect("actual accuracy/typecalc boundary before MoveEnd");
        assert_eq!(
            prefix_landed.as_deref(),
            if want_type.is_some() {
                Some("SAND_ATTACK")
            } else {
                None
            },
            "JumpIfMoveFailed/typecalc clears both registers; pure matrix immunity clears neither: {prefix_pc}"
        );
        assert_eq!(prefix_type, want_type, "{prefix_pc}");
        assert_eq!(
            prefix_source,
            Some((Side::Enemy, 1)),
            "the prefix clear must preserve the real prior Sand Attack source: {prefix_pc}"
        );
        assert_eq!(
            terminal["choice_draw"].is_number(),
            want_choice,
            "{terminal}"
        );
        assert_eq!(terminal["flags"].as_u64(), Some(want_flags), "{terminal}");
        let trace = finish(&mut b, &d, &c);
        let ended = producer_completion(&trace, 0);
        assert_eq!(b.player[0].mon.hp, hp);
        assert_eq!(
            ended["last_landed_before"], "UNAVAILABLE",
            "{terminal} {ended}"
        );
        assert_eq!(
            ended["last_hit_type_before"],
            serde_json::json!(want_type),
            "{terminal} {ended}"
        );
        assert_eq!(ended["last_hit_by_before"], 1);
        assert_eq!(ended["last_hit_by_after"], 1);
    }
}
