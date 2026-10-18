//! Four-battler Snatch acceptance tests, starting at an already armed turn.
//!
//! Original source: pret/pokefirered commit
//! 037335f4c725d7c9aecdac87066f2002b4bd7e14:
//! src/battle_script_commands.c, Cmd_attackcanceler (819-911),
//! Cmd_snatchsetbattlers (9427-9438), and data/battle_scripts_1.s,
//! BattleScript_SnatchedMove (3617-3626).
//! PressurePPLose is src/battle_util.c:78-103. The source searches every
//! battler in the stored turn order, clears one steal flag, and returns to
//! the same canceler after the SnatchedMove script. It does not restrict
//! the search to opponents or stop other armed battlers stealing again.
//!
//! These snapshots isolate that script handoff from AI, intro animation,
//! residual damage and fresh turn-order RNG. All four actors are alive.
use super::*;

fn session(dex: &Pokedex) -> DoubleBattle {
    let mon = |species: &str| {
        let mut mon = Mon::new(dex, species, 40, &["SNATCH", "SWORDS_DANCE"]);
        // The arming action has already spent SNATCH's ordinary PP.
        mon.moves = vec![("SNATCH".into(), 9), ("SWORDS_DANCE".into(), 11)];
        mon.ability = None;
        mon.traded = false;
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

fn boost_action(id: usize) -> Action {
    let (side, slot) = battler_at(id);
    Action {
        side,
        slot,
        move_name: "SWORDS_DANCE".into(),
        target: slot,
        target_side: side,
        is_switch: false,
        is_item: false,
        item: None,
    }
}

fn pp(battle: &DoubleBattle, id: usize, name: &str) -> u8 {
    let (side, slot) = battler_at(id);
    battle
        .battler(side, slot)
        .mon
        .moves
        .iter()
        .find(|(move_name, _)| move_name == name)
        .unwrap()
        .1
}

#[test]
fn snatch_steals_a_partners_boost_in_every_native_position() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    for user in 0..4 {
        let mut battle = session(&dex);
        let thief = user ^ 2; // Native battler ids: P0, E0, P1, E1.
        let (side, slot) = battler_at(thief);
        battle.battler_mut(side, slot).snatch = true;
        let mut order = vec![thief, user];
        order.extend((0..4).filter(|id| *id != thief && *id != user));
        battle.last_order = order.try_into().unwrap();
        let rng = (battle.rng.state(), battle.rng.calls());

        battle.execute_action(&dex, &chart, &boost_action(user));

        for id in 0..4 {
            let (side, slot) = battler_at(id);
            assert_eq!(
                battle.battler(side, slot).stages.attack,
                if id == thief { 2 } else { 0 },
                "user {user}, recipient {id}"
            );
        }
        assert_eq!(pp(&battle, user, "SWORDS_DANCE"), 10);
        assert_eq!(pp(&battle, thief, "SWORDS_DANCE"), 11);
        assert_eq!(pp(&battle, thief, "SNATCH"), 9);
        assert!(!battle.battler(side, slot).snatch);
        assert_eq!(
            battle
                .messages
                .iter()
                .filter(|m| m.contains(" SNATCHED\n"))
                .count(),
            1
        );
        assert_eq!((battle.rng.state(), battle.rng.calls()), rng);
    }
}

#[test]
fn snatch_returns_to_the_same_canceler_in_stored_turn_order() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    for (order, first, last) in [([3, 1, 0, 2], 3, 1), ([1, 3, 0, 2], 1, 3)] {
        let mut battle = session(&dex);
        battle.enemy[0].snatch = true;
        battle.enemy[1].snatch = true;
        battle.last_order = order;
        let rng = (battle.rng.state(), battle.rng.calls());

        battle.execute_action(&dex, &chart, &boost_action(0));

        let names = |id| {
            if id == 1 {
                "Foe MEOWTH SNATCHED\n"
            } else {
                "Foe RATTATA SNATCHED\n"
            }
        };
        let steals: Vec<_> = battle
            .messages
            .iter()
            .filter(|m| m.contains(" SNATCHED\n"))
            .collect();
        assert_eq!(
            steals.len(),
            2,
            "both original steal flags must be consumed: {:?}",
            battle.messages
        );
        assert!(
            steals[0].starts_with(names(first)),
            "first thief follows native order: {steals:?}"
        );
        assert!(
            steals[1].starts_with(names(last)),
            "the next thief steals the stolen move: {steals:?}"
        );
        for id in 0..4 {
            let (side, slot) = battler_at(id);
            assert_eq!(
                battle.battler(side, slot).stages.attack,
                if id == last { 2 } else { 0 }
            );
            assert!(!battle.battler(side, slot).snatch);
            assert_eq!(
                pp(&battle, id, "SWORDS_DANCE"),
                if id == 0 { 10 } else { 11 }
            );
        }
        assert_eq!(
            (battle.rng.state(), battle.rng.calls()),
            rng,
            "reuse the stored order, never reroll it"
        );
    }
}

#[test]
fn snatch_pays_pressure_from_the_dispossessed_user_to_the_thiefs_snatch_slot() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    // PressurePPLose does not exclude a user on the thief's own side.
    for thief in [1, 2] {
        let mut battle = session(&dex);
        battle.player[0].mon.ability = Some("PRESSURE".into());
        let (side, slot) = battler_at(thief);
        battle.battler_mut(side, slot).snatch = true;
        battle.last_order = if thief == 1 {
            [1, 0, 2, 3]
        } else {
            [2, 0, 1, 3]
        };

        battle.execute_action(&dex, &chart, &boost_action(0));

        assert_eq!(
            pp(&battle, thief, "SNATCH"),
            8,
            "the armed move pays Pressure at interception, thief {thief}"
        );
        assert_eq!(
            pp(&battle, 0, "SWORDS_DANCE"),
            10,
            "the original move still pays only once"
        );
        assert_eq!(
            pp(&battle, thief, "SWORDS_DANCE"),
            11,
            "no stolen-move PP is spent"
        );
        assert_eq!(
            battle.battler(side, slot).persistent_moves()[0],
            ("SNATCH".into(), 8)
        );
        assert_eq!(battle.battler(side, slot).stages.attack, 2);
    }
}

#[test]
fn snatched_effect_does_not_restart_the_thiefs_action_gates() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut battle = session(&dex);
    let thief = &mut battle.enemy[0];
    thief.snatch = true;
    thief.status = StatusCondition::Sleep(2);
    thief.disabled = Some(("SWORDS_DANCE".into(), 2));
    thief.taunted = 2;
    thief.tormented = true;
    thief.last_move = Some("SWORDS_DANCE".into());
    battle.last_order = [1, 0, 2, 3];
    let rng = (battle.rng.state(), battle.rng.calls());

    battle.execute_action(&dex, &chart, &boost_action(0));

    assert_eq!(battle.enemy[0].stages.attack, 2);
    assert_eq!(battle.player[0].stages.attack, 0);
    assert!(matches!(battle.enemy[0].status, StatusCondition::Sleep(2)));
    assert_eq!(pp(&battle, 0, "SWORDS_DANCE"), 10);
    assert_eq!(pp(&battle, 1, "SWORDS_DANCE"), 11);
    assert_eq!((battle.rng.state(), battle.rng.calls()), rng);
    assert!(!battle.messages.iter().any(|m| m.contains("fast asleep")
        || m.contains("disabled!")
        || m.contains("TAUNT!")
        || m.contains("TORMENT!")));
}
