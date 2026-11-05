use super::*;
use crate::double_battle::{battler_at, settle_intro, DPhase};
use dotzuki_renderer::input::GbButton;
use firered_data::Mon;

fn action(id: usize, target: usize, name: &str) -> Action {
    let (side, slot) = battler_at(id);
    let (target_side, target) = battler_at(target);
    Action {
        side,
        slot,
        target_side,
        target,
        move_name: name.into(),
        is_switch: false,
        is_item: false,
        item: None,
    }
}
fn board(dex: &Pokedex) -> DoubleBattle {
    let mut mon = Mon::new(
        dex,
        "SNORLAX",
        50,
        &["MIRROR_MOVE", "MIRROR_MOVE", "POUND", "SPLASH"],
    );
    mon.hp = 4000;
    mon.max_hp = 4000;
    mon.ability = None;
    mon.held_item = None;
    mon.moves[0].1 = 9;
    mon.moves[1].1 = 7;
    DoubleBattle::new_trainer(
        dex,
        &[mon.clone(), mon.clone()],
        "MIRROR",
        "TRAINER",
        0,
        vec![mon.clone(), mon],
        41,
    )
}

fn native_name(id: u32) -> Option<&'static str> {
    match id {
        0 => None,
        1 => Some("POUND"),
        45 => Some("GROWL"),
        119 => Some("MIRROR_MOVE"),
        352 => Some("WATER_PULSE"),
        65535 => Some("UNAVAILABLE"),
        _ => panic!("unexpected original move {id}"),
    }
}

#[test]
fn original_c_chooser_preserves_source_order_duplicates_and_rng_consumption() {
    let mut count = 0;
    for line in include_str!("../../../tests/fixtures/mirror_move/choose.csv").lines() {
        let row: Vec<u32> = line.split(',').map(|v| v.parse().unwrap()).collect();
        let (actor, profile, seed) = (row[0] as usize, row[1], row[2]);
        let mut history = History::default();
        let mut source = 0;
        for id in 0..4 {
            if id == actor {
                continue;
            }
            let name = match profile {
                1 if source == 0 => Some("GROWL"),
                2 | 7 => Some(if source < 2 { "POUND" } else { "GROWL" }),
                5 => Some(if source == 1 {
                    "WATER_PULSE"
                } else {
                    "UNAVAILABLE"
                }),
                6 => Some("POUND"),
                _ => None,
            };
            history.from[actor][id] = name.map(str::to_string);
            source += 1;
        }
        history.last[actor] = match profile {
            0 => Some("POUND".into()),
            2 => Some("UNAVAILABLE".into()),
            6 => Some("MIRROR_MOVE".into()),
            _ => None,
        };
        if profile == 4 {
            history.from[actor][actor] = Some("GROWL".into());
        }
        let before = (history.last.clone(), history.from.clone());
        let mut rng = EncounterRng::from_native_state(seed);
        let result = history.choose(actor, &mut rng);
        assert_eq!(result.as_deref(), native_name(row[3]), "{line}");
        assert_eq!(rng.state(), row[4], "{line}");
        assert_eq!(
            rng.calls(),
            u64::from(matches!(profile, 1 | 2 | 5 | 7)),
            "{line}"
        );
        assert_eq!(
            result.is_none(),
            row[5] != 0,
            "failure keeps Pressure out: {line}"
        );
        assert_eq!(
            result.is_none(),
            row[6] != 0,
            "success re-enables attackstring: {line}"
        );
        assert_eq!(before, (history.last, history.from));
        count += 1;
    }
    assert_eq!(count, 256);
}

#[test]
fn original_c_moveend_writer_matches_all_actor_target_pairs_and_result_gates() {
    let dex = Pokedex::load();
    let mut count = 0;
    for line in include_str!("../../../tests/fixtures/mirror_move/write.csv").lines() {
        let row: Vec<u32> = line.split(',').map(|v| v.parse().unwrap()).collect();
        let (actor, target, profile) = (row[0] as usize, row[1] as usize, row[2]);
        let (side, slot) = battler_at(actor);
        let mut b = board(&dex);
        if profile == 1 {
            b.native_absent[actor] = true;
        }
        if profile == 2 {
            b.battler_mut(side, slot).mon.hp = 0;
            b.native_action_round();
            b.battler_mut(side, slot).mon.hp = 4000;
        }
        let chosen = match profile {
            11 => "MIRROR_MOVE",
            12 => "UNAVAILABLE",
            13 => "WATER_PULSE",
            14 => "GROWL",
            _ => "POUND",
        };
        let result = match profile {
            4 => 1,
            5 => 8,
            6 => 32,
            7 => 2,
            8 => 4,
            _ => 0,
        };
        let fainted = match profile {
            9 => 1 << target,
            10 => 1 << actor,
            _ => 0,
        };
        let rng = (b.rng.state(), b.rng.calls());
        b.record_mirror_move(
            (side, slot),
            battler_at(target),
            Some(chosen),
            profile != 3,
            result,
            fainted,
        );
        for id in 0..4 {
            assert_eq!(
                b.mirror_move.last[id].as_deref(),
                if id == target {
                    native_name(row[3])
                } else {
                    None
                },
                "{line}"
            );
            for source in 0..4 {
                assert_eq!(
                    b.mirror_move.from[id][source].as_deref(),
                    if id == target && source == actor {
                        native_name(row[4])
                    } else {
                        None
                    },
                    "{line}"
                );
            }
        }
        assert_eq!(rng, (b.rng.state(), b.rng.calls()));
        count += 1;
    }
    assert_eq!(count, 240);
}

#[test]
fn switch_and_faint_clear_last_banks_and_only_the_departing_matrix_row_and_column() {
    let dex = Pokedex::load();
    for id in 0..4 {
        for faint in [false, true] {
            let mut b = board(&dex);
            b.mirror_move.last = std::array::from_fn(|_| Some("POUND".into()));
            b.mirror_move.from =
                std::array::from_fn(|_| std::array::from_fn(|_| Some("GROWL".into())));
            let (side, slot) = battler_at(id);
            if faint {
                b.clear_fainted_battler(&dex, side, slot);
            } else {
                let incoming = b.battler(side, slot).clone();
                b.install_battler(side, slot, incoming, true);
            }
            assert!(b.mirror_move.last.iter().all(Option::is_none));
            for target in 0..4 {
                for source in 0..4 {
                    assert_eq!(
                        b.mirror_move.from[target][source].as_deref(),
                        if target == id || source == id {
                            None
                        } else {
                            Some("GROWL")
                        }
                    );
                }
            }
        }
    }
}

#[test]
fn selected_mirror_uses_received_chosen_move_and_the_called_targets_pressure() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    for actor in 0..4 {
        let mut b = board(&dex);
        settle_intro(&mut b, &dex, &chart);
        let (side, slot) = battler_at(actor);
        let target = actor ^ 1;
        let (ts, ti) = battler_at(target);
        // Reach the real writer with an ordinary incoming hit; the target's
        // last_move is poisoned afterwards so copying that old bank fails.
        b.battler_mut(ts, ti).mon.moves[2] = ("POUND".into(), 30);
        b.execute_action(&dex, &chart, &action(target, actor, "POUND"));
        assert_eq!(b.mirror_move.last[actor].as_deref(), Some("POUND"));
        b.battler_mut(ts, ti).last_move = Some("SPLASH".into());
        b.battler_mut(ts, ti ^ 1).mon.ability = Some("PRESSURE".into());
        b.followme[usize::from(ts == Side::Enemy)] = Some(ti ^ 1);
        let hp = b.battler(ts, ti ^ 1).mon.hp;
        b.messages.clear();
        b.execute_prepared_action(
            &dex,
            &chart,
            &action(actor, target, "MIRROR_MOVE"),
            Some(1),
            None,
        );
        assert!(b.battler(ts, ti ^ 1).mon.hp < hp);
        assert_eq!(b.battler(side, slot).mon.moves[0].1, 9);
        assert_eq!(
            b.battler(side, slot).mon.moves[1].1,
            5,
            "only chosen duplicate slot pays called-target Pressure"
        );
        assert_eq!(b.battler(side, slot).party_moves[1].1, 5);
        assert_eq!(
            b.battler(side, slot).last_move.as_deref(),
            Some("MIRROR_MOVE")
        );
        assert_eq!(
            b.battler(side, slot).last_resulting_move.as_deref(),
            Some("POUND")
        );
        assert_eq!(
            b.battler(side, slot).last_printed_move.as_deref(),
            Some("MIRROR_MOVE")
        );
        assert!(!b.messages.iter().any(|m| m.contains("used SPLASH")));
    }
}

#[test]
fn metronome_can_call_mirror_move_without_replacing_the_selected_pp_cell_or_history() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    for live in [false, true] {
        let mut b = board(&dex);
        settle_intro(&mut b, &dex, &chart);
        b.execute_action(&dex, &chart, &action(1, 0, "POUND"));
        assert_eq!(b.mirror_move.last[0].as_deref(), Some("POUND"));
        b.player[0].mon.moves[0].0 = "METRONOME".into();
        b.player[0].party_moves[0].0 = "METRONOME".into();
        b.player_party[0].moves[0].0 = "METRONOME".into();
        for foe in &mut b.enemy {
            foe.mon.ability = Some("PRESSURE".into());
        }
        b.anim_on = false;
        b.text_speed = 2;
        b.live_action_callbacks = live;
        // The first native Random() & 511 roll is MOVE_MIRROR_MOVE - 1.
        b.rng = EncounterRng::from_native_state(1196);
        b.messages.clear();
        if live {
            let mut actions = std::array::from_fn(|id| action(id, id, "SPLASH"));
            actions[0] = action(0, 1, "METRONOME");
            b.selected_move_slots = [Some(3); 4];
            b.selected_move_slots[0] = Some(0);
            b.phase = DPhase::Resolve;
            b.continue_turn(&dex, &chart, actions, [0, 1, 2, 3], 0);
            let mut mirror_seen = false;
            for frame in 0..8000 {
                mirror_seen |= b.live_strike.as_ref().is_some_and(|p| p.mirror.is_some());
                if b.action_finished_projection()["completed"]
                    .as_u64()
                    .unwrap()
                    > 0
                {
                    break;
                }
                let mut input = InputState::new();
                if frame % 2 == 0 {
                    input.press(GbButton::A);
                }
                b.update_ui(&dex, &chart, &input);
                b.native_present_text_printer(&input, false);
            }
            assert!(mirror_seen);
            assert!(
                b.action_finished_projection()["completed"]
                    .as_u64()
                    .unwrap()
                    > 0
            );
        } else {
            b.execute_prepared_action(&dex, &chart, &action(0, 1, "METRONOME"), Some(0), None);
            assert!(
                b.messages.iter().any(|line| line.contains("MIRROR MOVE")),
                "{:?}",
                b.messages
            );
        }
        assert_eq!(b.player[0].mon.moves[0].1, 7);
        assert_eq!(b.player[0].party_moves[0].1, 7);
        assert_eq!(b.player_party[0].moves[0].1, 7);
        assert_eq!(b.player[0].mon.moves[1].1, 7);
        assert_eq!(b.player[0].last_move.as_deref(), Some("METRONOME"));
        assert_eq!(b.player[0].last_resulting_move.as_deref(), Some("POUND"));
        assert_eq!(b.player[0].last_printed_move.as_deref(), Some("METRONOME"));
        assert!(b.enemy.iter().any(|foe| foe.mon.hp < 4000));
    }
}

#[test]
fn no_incoming_history_fails_for_one_pp_without_pressure_or_chooser_rng() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    for actor in 0..4 {
        let mut b = board(&dex);
        let (side, slot) = battler_at(actor);
        let (ts, ti) = battler_at(actor ^ 1);
        b.battler_mut(ts, ti).last_move = Some("POUND".into());
        b.battler_mut(ts, ti).mon.ability = Some("PRESSURE".into());
        let rng = (b.rng.state(), b.rng.calls());
        b.execute_prepared_action(
            &dex,
            &chart,
            &action(actor, actor ^ 1, "MIRROR_MOVE"),
            Some(1),
            None,
        );
        assert_eq!(b.battler(side, slot).mon.moves[1].1, 6);
        assert_eq!(b.battler(side, slot).party_moves[1].1, 6);
        assert_eq!(rng, (b.rng.state(), b.rng.calls()));
        assert!(b.messages.iter().any(|s| s == "The MIRROR MOVE failed!"));
    }
}

#[test]
fn copied_and_transformed_mirror_slots_spend_only_battle_pp_on_success_and_failure() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    for actor in 0..4 {
        for temporary in ["MIMIC", "TRANSFORM"] {
            for success in [false, true] {
                let mut b = board(&dex);
                let (side, slot) = battler_at(actor);
                let a = b.battler_mut(side, slot);
                a.party_moves[1] = (temporary.into(), 17);
                if temporary == "TRANSFORM" {
                    a.pre_transform = Some(a.mon.clone());
                    a.transformed = true;
                }
                if side == Side::Player {
                    b.player_party[slot].moves[1] = (temporary.into(), 17);
                }
                for target in 0..2 {
                    b.battler_mut(side.other(), target).mon.ability = Some("PRESSURE".into());
                }
                b.mirror_move.last[actor] = success.then(|| "POUND".into());
                b.execute_prepared_action(
                    &dex,
                    &chart,
                    &action(actor, actor ^ 1, "MIRROR_MOVE"),
                    Some(1),
                    None,
                );
                assert_eq!(
                    b.battler(side, slot).mon.moves[1].1,
                    if success { 5 } else { 6 }
                );
                assert_eq!(b.battler(side, slot).party_moves[1], (temporary.into(), 17));
                if side == Side::Player {
                    assert_eq!(b.player_party[slot].moves[1], (temporary.into(), 17));
                }
            }
        }
    }
}

#[test]
fn live_mirror_prefix_waits_sixty_four_callbacks_before_selection_or_pp() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    for succeeds in [false, true] {
        let mut b = board(&dex);
        settle_intro(&mut b, &dex, &chart);
        b.live_action_callbacks = true;
        b.anim_on = false;
        b.grants_exp = false;
        b.text_speed = 2;
        b.mirror_move.last[0] = succeeds.then(|| "POUND".into());
        b.enemy[1].mon.ability = Some("PRESSURE".into());
        b.followme[1] = Some(1);
        let mut actions = std::array::from_fn(|id| action(id, id, "SPLASH"));
        actions[0] = action(0, 1, "MIRROR_MOVE");
        b.selected_move_slots = [Some(3); 4];
        b.selected_move_slots[0] = Some(1);
        b.last_order = [0, 1, 2, 3];
        b.messages.clear();
        b.phase = DPhase::Resolve;
        b.continue_turn(&dex, &chart, actions, [0, 1, 2, 3], 0);
        let rng = (b.rng.state(), b.rng.calls());
        let mut pauses = 0;
        let mut completed = false;
        let mut failure_data = false;
        for frame in 0..4000 {
            if let Some(call) = b.live_strike.as_ref().and_then(|p| p.mirror.as_ref()) {
                assert_eq!(b.action_finished_projection()["completed"], 0);
                if matches!(call.phase, Phase::Pause(_)) {
                    pauses += 1;
                    assert_eq!(b.player[0].mon.moves[1].1, 7);
                    assert_eq!(rng, (b.rng.state(), b.rng.calls()));
                }
                if matches!(call.phase, Phase::FailureData) {
                    assert_eq!(b.player[0].mon.moves[1].1, 6);
                    assert_eq!(b.player[0].party_moves[1].1, 7);
                    failure_data = true;
                }
            } else {
                assert_eq!(b.player[0].mon.moves[1].1, if succeeds { 5 } else { 6 });
                assert_eq!(b.player[0].party_moves[1].1, if succeeds { 5 } else { 6 });
                if succeeds {
                    assert!(
                        b.live_strike.is_some(),
                        "called hit owns the same pending action"
                    );
                }
                completed = true;
                break;
            }
            let mut input = InputState::new();
            if frame % 2 == 0 {
                input.press(GbButton::A);
            }
            b.update_ui(&dex, &chart, &input);
            b.native_present_text_printer(&input, false);
        }
        assert!(completed);
        assert_eq!(pauses, 64);
        assert_eq!(failure_data, !succeeds);
    }
}
