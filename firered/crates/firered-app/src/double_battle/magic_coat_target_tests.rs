//! Magic Coat checks the resolved gBattlerTarget, not every opposing slot.
//!
//! pret/pokefirered 037335f4c725d7c9aecdac87066f2002b4bd7e14:
//! src/battle_script_commands.c, full Cmd_attackcanceler (819-911), and
//! src/battle_util.c, full GetMoveTarget (3054-3131). The coat belongs only
//! to the actual target after Follow Me. These are post-arming snapshots;
//! a Follow Me holder and a different coated battler can act before the
//! status user in one legal turn. No fixture arms both on the same actor.
use super::*;

fn session(dex: &Pokedex) -> DoubleBattle {
    let mon = |name: &str| {
        let mut mon = Mon::new(dex, name, 40, &["THUNDER_WAVE", "MAGIC_COAT"]);
        mon.moves = vec![("THUNDER_WAVE".into(), 20), ("MAGIC_COAT".into(), 14)];
        mon.ability = None;
        mon
    };
    let mut battle = DoubleBattle::new_trainer(
        dex,
        &[mon("CHARMANDER"), mon("SQUIRTLE")],
        "YOUNG_COUPLE_GIA_JES",
        "GIA & JES",
        20,
        vec![mon("MEOWTH"), mon("RATTATA")],
        41,
    );
    battle.messages.clear();
    battle
}

fn action(user: usize, target: usize) -> Action {
    let (side, slot) = battler_at(user);
    let (target_side, target) = battler_at(target);
    Action {
        side,
        slot,
        move_name: "THUNDER_WAVE".into(),
        target,
        target_side,
        is_switch: false,
        is_item: false,
        item: None,
    }
}

fn check_result(
    battle: &DoubleBattle,
    user: usize,
    recipient: usize,
    coater: usize,
    coat_consumed: bool,
    expected_rng: &EncounterRng,
) {
    for id in 0..4 {
        let (side, slot) = battler_at(id);
        let actor = battle.battler(side, slot);
        assert_eq!(
            actor.status,
            if id == recipient {
                StatusCondition::Paralysis
            } else {
                StatusCondition::None
            },
            "user {user}, recipient {recipient}, actor {id}"
        );
        assert_eq!(
            actor.mon.moves[0].1,
            if id == user { 19 } else { 20 },
            "the original user alone pays Thunder Wave PP, actor {id}"
        );
        assert_eq!(
            actor.mon.moves[1].1, 14,
            "no extra setup PP without Pressure"
        );
        assert_eq!(
            actor.magic_coat,
            id == coater && !coat_consumed,
            "only a coat actually used for reflection is consumed, actor {id}"
        );
    }
    assert_eq!(
        battle
            .messages
            .iter()
            .filter(|text| text.contains("bounced back by MAGIC COAT!"))
            .count(),
        usize::from(coat_consumed)
    );
    assert_eq!((battle.rng.state(), battle.rng.calls()), (expected_rng.state(), expected_rng.calls()),
        "exactly one accuracy Random() call; resolving or reflecting a selected target adds no roll");
}

fn execute(battle: &mut DoubleBattle, dex: &Pokedex, user: usize, target: usize) -> EncounterRng {
    // All actors are awake, unconfused and untraded. Thunder Wave's 100%
    // accuracy still consumes its one original accuracycheck Random().
    let mut expected_rng = battle.rng.clone();
    expected_rng.next(100);
    battle.execute_action(dex, &TypeChart::load(), &action(user, target));
    expected_rng
}

#[test]
fn an_unselected_opponents_coat_does_not_protect_its_partner() {
    let dex = Pokedex::load();
    for user in 0..4 {
        let mut battle = session(&dex);
        let target = user ^ 1;
        let coater = target ^ 2;
        let (side, slot) = battler_at(coater);
        battle.battler_mut(side, slot).magic_coat = true;

        let expected_rng = execute(&mut battle, &dex, user, target);

        check_result(&battle, user, target, coater, false, &expected_rng);
    }
}

#[test]
fn a_selected_allied_coat_reflects_back_to_the_original_user() {
    let dex = Pokedex::load();
    for user in 0..4 {
        let mut battle = session(&dex);
        let coater = user ^ 2;
        let (side, slot) = battler_at(coater);
        battle.battler_mut(side, slot).magic_coat = true;

        let expected_rng = execute(&mut battle, &dex, user, coater);

        check_result(&battle, user, user, coater, true, &expected_rng);
    }
}

#[test]
fn follow_me_redirects_away_from_the_coat_before_the_canceler_checks_it() {
    let dex = Pokedex::load();
    for user in 0..4 {
        let mut battle = session(&dex);
        let coater = user ^ 1;
        let redirect = coater ^ 2;
        let (side, slot) = battler_at(coater);
        battle.battler_mut(side, slot).magic_coat = true;
        let (redirect_side, redirect_slot) = battler_at(redirect);
        // Separate actors previously used MAGIC_COAT and FOLLOW_ME.
        battle.followme[side_index(redirect_side)] = Some(redirect_slot);

        let expected_rng = execute(&mut battle, &dex, user, coater);

        check_result(&battle, user, redirect, coater, false, &expected_rng);
    }
}

#[test]
fn a_selected_opposing_coat_still_reflects_and_only_spends_the_users_pp() {
    let dex = Pokedex::load();
    for user in 0..4 {
        let mut battle = session(&dex);
        let coater = user ^ 1;
        let (side, slot) = battler_at(coater);
        battle.battler_mut(side, slot).magic_coat = true;

        let expected_rng = execute(&mut battle, &dex, user, coater);

        check_result(&battle, user, user, coater, true, &expected_rng);
    }
}

#[test]
fn reflection_does_not_repeat_lightning_rod_target_selection() {
    // VARIOUS_SET_MAGIC_COAT_TARGET (6073-6079) returns to the original
    // attacker without calling GetMoveTarget or checking Lightning Rod.
    let dex = Pokedex::load();
    for user in 0..4 {
        let mut battle = session(&dex);
        let coater = user ^ 1;
        let (side, slot) = battler_at(coater);
        battle.battler_mut(side, slot).magic_coat = true;
        let (side, slot) = battler_at(user ^ 2);
        battle.battler_mut(side, slot).mon.ability = Some("LIGHTNING_ROD".into());

        let expected_rng = execute(&mut battle, &dex, user, coater);

        check_result(&battle, user, user, coater, true, &expected_rng);
        assert!(!battle.messages.iter().any(|s| s.contains("LIGHTNING ROD took the attack")));
    }
}

#[test]
fn an_allied_coaters_reflection_uses_follow_me_on_the_coaters_opposite_side() {
    let dex = Pokedex::load();
    for user in 0..4 {
        let mut battle = session(&dex);
        let coater = user ^ 2;
        let lure = user ^ 1;
        let (side, slot) = battler_at(coater);
        battle.battler_mut(side, slot).magic_coat = true;
        let (side, slot) = battler_at(lure);
        battle.followme[side_index(side)] = Some(slot);

        let expected_rng = execute(&mut battle, &dex, user, coater);

        check_result(&battle, user, lure, coater, true, &expected_rng);
    }
}

#[test]
fn actual_magic_coater_pays_pressure_in_all_positions_and_target_sides() {
    let dex = Pokedex::load();
    for user in 0..4 {
        for coater in [user ^ 1, user ^ 2] {
            let mut battle = session(&dex);
            let (source_side, source_slot) = battler_at(user);
            battle.battler_mut(source_side, source_slot).mon.ability = Some("PRESSURE".into());
            let (side, slot) = battler_at(coater);
            battle.battler_mut(side, slot).magic_coat = true;

            let expected_rng = execute(&mut battle, &dex, user, coater);

            assert_eq!(
                battle.battler(source_side, source_slot).status,
                StatusCondition::Paralysis
            );
            assert_eq!(battle.battler(side, slot).status, StatusCondition::None);
            assert!(!battle.battler(side, slot).magic_coat);
            assert_eq!(
                battle.battler(side, slot).mon.moves[1].1,
                13,
                "PressurePPLose charges the actual coater's MAGIC_COAT, {user}->{coater}"
            );
            assert_eq!(
                battle.battler(side, slot).party_moves[1].1,
                13,
                "the permanent party_moves byte is updated alongside the active byte"
            );
            assert_eq!(battle.battler(side, slot).persistent_moves()[1].1, 13);
            for id in 0..4 {
                let (side, slot) = battler_at(id);
                assert_eq!(
                    battle.battler(side, slot).mon.moves[0].1,
                    if id == user { 19 } else { 20 }
                );
            }
            assert_eq!(
                (battle.rng.state(), battle.rng.calls()),
                (expected_rng.state(), expected_rng.calls())
            );
        }
    }
}

#[test]
fn pressure_saturates_magic_coats_armed_zero_and_one_pp_slots() {
    let dex = Pokedex::load();
    for remaining in [0, 1] {
        let mut battle = session(&dex);
        battle.player[0].mon.ability = Some("PRESSURE".into());
        battle.enemy[0].magic_coat = true;
        // The original arming action has already committed both PP bytes.
        battle.enemy[0].mon.moves[1].1 = remaining;
        battle.enemy[0].party_moves[1].1 = remaining;

        let expected_rng = execute(&mut battle, &dex, 0, 1);

        assert_eq!(battle.player[0].status, StatusCondition::Paralysis);
        assert_eq!(battle.enemy[0].status, StatusCondition::None);
        assert_eq!(battle.enemy[0].mon.moves[1].1, 0);
        assert_eq!(battle.enemy[0].party_moves[1].1, 0);
        assert_eq!(battle.player[0].mon.moves[0].1, 19);
        assert_eq!(battle.enemy[0].mon.moves[0].1, 20);
        assert_eq!(
            (battle.rng.state(), battle.rng.calls()),
            (expected_rng.state(), expected_rng.calls())
        );
    }
}
