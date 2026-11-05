//! HandleFaintedMon's optional player switch precedes the selected enemy.
use super::*;

fn knockout(d: &Pokedex) -> Battle {
    let mut b = battle(d);
    b.battle_style_set = false;
    b.player_name = "RED".into();
    b.player.moves = vec![("TACKLE".into(), 35)];
    b.party[0].moves = b.player.moves.clone();
    b.player.attack = 200;
    b.player.speed = 200;
    b.enemy.hp = 1;
    b.obedience.exempt = true;
    b
}

#[test]
fn trainer_faint_offers_shift_before_installing_the_next_opponent() {
    let d = Pokedex::shared();
    let c = TypeChart::load();
    let mut b = knockout(d);
    tap(&mut b, d, &c, GbButton::A);
    tap(&mut b, d, &c, GbButton::A);
    for frame in 0..16000 {
        if b.single_replacement_debug()
            .is_some_and(|r| r["reason"] == "ShiftOffer")
        {
            assert_eq!(b.enemy.species, "MAGIKARP");
            assert_eq!(b.enemy.hp, 0);
            assert_eq!(b.player.species, "EEVEE");
            assert!(b.single_action_owner.pending().is_some());
            return;
        }
        if b.enemy.species != "MAGIKARP" {
            break;
        }
        tick(&mut b, d, &c, frame);
    }
    panic!("opponent replacement skipped SHIFT: {:?}", b.message);
}

fn until(b: &mut Battle, d: &Pokedex, c: &TypeChart, ready: impl Fn(&Battle) -> bool) {
    for frame in 0..16000 {
        if ready(b) {
            return;
        }
        if b.single_party_debug().is_some() {
            b.update(d, c, &InputState::new());
        } else {
            tick(b, d, c, frame);
        }
    }
    panic!(
        "SHIFT stalled: {:?} {:?} {:?}",
        b.message,
        b.single_replacement_debug(),
        b.single_party_debug()
    );
}

fn question(b: &mut Battle, d: &Pokedex, c: &TypeChart) -> u8 {
    tap(b, d, c, GbButton::A);
    tap(b, d, c, GbButton::A);
    until(b, d, c, |b| b.single_faint_decision_cursor().is_some());
    let r = b.single_replacement.active.as_ref().unwrap();
    assert_eq!(r.reason, Reason::ShiftOffer);
    assert_eq!(b.single_faint_decision_cursor(), Some(0));
    assert!(b.native_text.as_ref().unwrap().complete());
    let raw = b.debug_native_message_raw_for_name_test().unwrap();
    assert_eq!(
        raw.iter().filter(|&&v| v == 0xfb).count(),
        1,
        "original paragraph prompt"
    );
    assert_eq!(b.native_text_debug().unwrap()["string_id"], 282);
    r.party_index
}

#[test]
fn shift_yes_no_and_party_cancel_keep_the_selected_enemy_and_action() {
    let d = Pokedex::shared();
    let c = TypeChart::load();
    for answer in ["yes", "no", "cancel"] {
        let mut b = knockout(d);
        // Even the fainted enemy's trapping ability is not a SHIFT blocker.
        b.enemy.ability = Some("SHADOW_TAG".into());
        b.player.ability = Some("NATURAL_CURE".into());
        b.player_status = StatusCondition::Poison;
        b.party[1].nickname = "Sparky".into();
        b.enemy_queue[0].nickname = "Nibbles".into();
        let slot = question(&mut b, d, &c);
        assert!(b.message.iter().any(|line| line == "about to use Nibbles."));
        let turn = b.battle_turn;
        let pp = b.player.moves[0].1;
        let rng = (b.rng.state(), b.rng.calls());
        for _ in 0..60 {
            b.update(d, &c, &InputState::new());
        }
        assert_eq!(rng, (b.rng.state(), b.rng.calls()));
        // setatktoplayer0 is executed only by the YES branch, including a
        // subsequent cancel. Model the script register entering as bank 1.
        b.single_action_owner.actor(1);
        if answer == "no" {
            let mut input = InputState::new();
            input.press(GbButton::A);
            input.press(GbButton::B);
            b.update(d, &c, &input); // B wins, no raw escape attempt
        } else {
            tap(&mut b, d, &c, GbButton::A);
            until(&mut b, d, &c, |b| {
                b.single_party_debug()
                    .is_some_and(|p| p["phase"] == "Picking")
            });
            assert_eq!(b.single_party_debug().unwrap()["purpose"], "Shift");
            assert_eq!(b.single_action_owner.native_attacker(), 0);
            assert_eq!(b.enemy.species, "MAGIKARP");
            assert_eq!(b.player.species, "EEVEE");
            if answer == "cancel" {
                tap(&mut b, d, &c, GbButton::B);
            } else {
                choose(&mut b, d, &c, 1);
            }
        }
        let mut recall = false;
        let mut player_sent = false;
        for frame in 0..16000 {
            if let Some(r) = &b.single_replacement.active {
                if r.reason == Reason::ShiftSwitch {
                    assert_eq!(b.enemy.hp, 0, "player completes recall/send-out first");
                    recall |= r.phase == Phase::WaitReturn;
                    player_sent |= r.phase == Phase::WaitSwitchIn;
                }
                if r.reason == Reason::Fainted {
                    assert_eq!(r.party_index, slot, "no second opponent choice");
                }
            }
            if matches!(b.phase, BattlePhase::Menu) {
                break;
            }
            if b.single_party_debug().is_some() {
                b.update(d, &c, &InputState::new());
            } else {
                tick(&mut b, d, &c, frame);
            }
        }
        assert!(matches!(b.phase, BattlePhase::Menu));
        assert_eq!(b.enemy_slot, slot);
        assert_eq!(b.enemy.display_name(), "Nibbles");
        assert_eq!(
            b.player.species,
            if answer == "yes" { "PIKACHU" } else { "EEVEE" }
        );
        assert_eq!(
            b.single_action_owner.native_attacker(),
            usize::from(answer == "no")
        );
        assert_eq!(
            b.battle_turn,
            turn + 1,
            "only the already selected turn finishes"
        );
        assert_eq!(b.run_tries, 0);
        assert_eq!(
            b.enemy.moves[0].1, 40,
            "new opponent gets no action in this turn"
        );
        assert_eq!(
            if answer == "yes" {
                b.party[1].moves[0].1
            } else {
                b.player.moves[0].1
            },
            pp
        );
        if answer == "yes" {
            assert!(recall && player_sent);
            assert_eq!(b.party[1].status, None, "Nature Cure belongs to recall");
            assert_eq!(
                b.sent_in,
                [true, false],
                "next opponent has fresh EXP participants"
            );
        }
    }
}

#[test]
fn shift_gate_matches_original_style_flags_volatiles_and_healthy_reserves() {
    let d = Pokedex::shared();
    for case in 0..12 {
        let mut b = knockout(d);
        b.enemy.hp = 0;
        b.single_pending_faints[1] = true;
        let allowed = matches!(case, 0 | 10 | 11);
        match case {
            1 => b.battle_style_set = true,
            2 => b.native_sendout_flags |= 1 << 1, // LINK
            3 => b.native_sendout_flags |= 1 << 8, // BATTLE_TOWER
            4 => b.native_sendout_flags |= 1,      // DOUBLE
            5 => b.native_move_marker |= PLAYER_FAINTED,
            6 => b.player_trapped = 2,
            7 => b.player_locked = true,
            8 => b.player_ingrain = true,
            9 => b.party[1].hp = 0,
            10 => b.native_sendout_flags |= 1 << 19, // TRAINER_TOWER is distinct
            11 => b.enemy.ability = Some("SHADOW_TAG".into()),
            _ => {}
        }
        let mut steps = Vec::new();
        b.single_required_replacement(d, false, &mut steps);
        assert_eq!(
            matches!(steps.first(), Some(Step::SingleShiftOffer { .. })),
            allowed,
            "case {case}"
        );
    }
    let mut b = knockout(d);
    b.party[1].is_egg = true;
    b.enemy.hp = 0;
    b.single_pending_faints[1] = true;
    let mut steps = Vec::new();
    b.single_required_replacement(d, false, &mut steps);
    assert!(matches!(
        steps.first(),
        Some(Step::ReplaceSingleFainted { .. })
    ));
}

#[test]
fn shift_spikes_faint_discards_optional_return_then_requires_a_healthy_player() {
    let d = Pokedex::shared();
    let c = TypeChart::load();
    let mut b = knockout(d);
    b.party[1].hp = 1;
    b.enemy_spikes = 3;
    question(&mut b, d, &c);
    tap(&mut b, d, &c, GbButton::A);
    choose(&mut b, d, &c, 1);
    until(&mut b, d, &c, |b| {
        b.single_party_debug()
            .is_some_and(|p| p["phase"] == "Picking")
    });
    assert_eq!(b.player.hp, 0);
    assert_eq!(b.player.species, "PIKACHU");
    assert_eq!(
        b.enemy.hp, 0,
        "old enemy choice is not installed after the player's Spikes KO"
    );
    assert_eq!(b.single_party_debug().unwrap()["purpose"], "Required");
    assert_ne!(b.native_move_marker & PLAYER_FAINTED, 0);
    assert!(
        !b.script[b.script_pos..].iter().any(|s| matches!(
            s,
            Step::ResetSingleSentMons {
                include_absent: true
            }
        )),
        "abandoned SHIFT continuation"
    );
    tap(&mut b, d, &c, GbButton::B);
    assert_eq!(b.single_party_debug().unwrap()["phase"], "Picking");
    choose(&mut b, d, &c, 1);
    for frame in 0..16000 {
        assert!(
            b.single_faint_decision_cursor().is_none(),
            "PLAYER_FAINTED suppresses a repeated SHIFT offer"
        );
        if matches!(b.phase, BattlePhase::Menu) {
            break;
        }
        tick(&mut b, d, &c, frame);
    }
    assert!(matches!(b.phase, BattlePhase::Menu));
    assert_eq!(b.player.species, "EEVEE");
    assert_eq!(b.enemy.species, "RATTATA");
    assert_eq!(
        b.native_move_marker & PLAYER_FAINTED,
        0,
        "clear only after both send-outs"
    );
    assert_eq!(
        b.fainted_enemies.len(),
        1,
        "no duplicate experience for the old opponent"
    );
    assert_eq!(b.sent_in, [true, false]);
}

#[test]
fn simultaneous_knockout_keeps_player_fainted_until_both_replacements_are_alive() {
    let d = Pokedex::shared();
    let c = TypeChart::load();
    let mut b = knockout(d);
    b.player.moves = vec![("DOUBLE_EDGE".into(), 15)];
    b.party[0].moves = b.player.moves.clone();
    b.player.hp = 1;
    b.player.ability = None;
    tap(&mut b, d, &c, GbButton::A);
    tap(&mut b, d, &c, GbButton::A);
    until(&mut b, d, &c, |b| {
        b.single_party_debug()
            .is_some_and(|p| p["phase"] == "Picking")
    });
    assert_eq!((b.player.hp, b.enemy.hp), (0, 0));
    assert_ne!(b.native_move_marker & PLAYER_FAINTED, 0);
    choose(&mut b, d, &c, 1);
    for frame in 0..16000 {
        assert!(!b
            .single_replacement_debug()
            .is_some_and(|r| r["reason"] == "ShiftOffer"));
        if b.player.hp != 0 && b.enemy.hp == 0 {
            assert_ne!(b.native_move_marker & PLAYER_FAINTED, 0);
        }
        if matches!(b.phase, BattlePhase::Menu) {
            break;
        }
        tick(&mut b, d, &c, frame);
    }
    assert!(matches!(b.phase, BattlePhase::Menu));
    assert_eq!(b.player.species, "PIKACHU");
    assert_eq!(b.enemy.species, "RATTATA");
    assert_eq!(b.native_move_marker & PLAYER_FAINTED, 0);
}

#[test]
fn shift_resets_experience_participants_but_preserves_the_earlier_amulet_coin() {
    let d = Pokedex::shared();
    let c = TypeChart::load();
    let mut b = knockout(d);
    b.party[1] = Mon::new(d, "PIKACHU", 30, &["SWIFT"]);
    b.party[1].sp_atk = 10_000;
    b.party[1].speed = 200;
    b.player.held_item = Some("AMULET_COIN".into());
    b.single_entry_items(true, &mut Vec::new()); // the fixture starts after initial entry
    b.trainer_money_mult = 10;
    question(&mut b, d, &c);
    tap(&mut b, d, &c, GbButton::A);
    choose(&mut b, d, &c, 1);
    until(&mut b, d, &c, |b| matches!(b.phase, BattlePhase::Menu));
    let retired_exp = b.party[1].exp;
    let active_exp = b.player.exp;
    assert_eq!(b.fainted_enemies[0].2, [0]);
    assert_eq!(b.sent_in, [true, false]);
    tap(&mut b, d, &c, GbButton::A);
    tap(&mut b, d, &c, GbButton::A);
    until(&mut b, d, &c, |b| b.outcome.is_some());
    assert_eq!(b.outcome, Some(crate::battle::BattleOutcome::Won));
    assert_eq!(b.fainted_enemies[1].2, [1]);
    assert_eq!(
        b.party[1].exp, retired_exp,
        "retired member did not meet the second enemy"
    );
    assert!(b.player.exp > active_exp);
    assert_eq!(b.money_multiplier(), 2);
    assert_eq!(b.prize(), 4 * 30 * 10 * 2);
}
