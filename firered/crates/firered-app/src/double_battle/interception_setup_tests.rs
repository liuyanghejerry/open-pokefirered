//! Complete natural turns, including enemy selection and native action order.
//! pret/pokefirered 037335f4c725d7c9aecdac87066f2002b4bd7e14:
//! Cmd_trysetmagiccoat:9144-9157 / Cmd_trysetsnatch:9160-9172 set
//! ppNotAffectedByPressure before success or last-action failure. Their
//! scripts (2387-2396 / 2538-2548) then print and pay exactly one setup PP.
use super::*;

fn session(dex: &Pokedex, setup: &str, player_move: &str) -> DoubleBattle {
    let mon = |species: &str, name: &str, speed: u16| {
        let mut mon = Mon::new(dex, species, 40, &[name]);
        mon.moves = vec![(name.into(), if name == "MAGIC_COAT" { 15 } else { 10 })];
        mon.speed = speed;
        mon.max_hp = 400;
        mon.hp = 100;
        mon.ability = Some("PRESSURE".into());
        mon.held_item = None;
        mon.traded = false;
        mon
    };
    let mut battle = DoubleBattle::new_trainer(
        dex,
        &[mon("CHARMANDER", player_move, 400), mon("SQUIRTLE", "SPLASH", 300)],
        "YOUNG_COUPLE_GIA_JES", "GIA & JES", 20,
        vec![mon("MEOWTH", setup, 200), mon("RATTATA", "SPLASH", 100)], 41,
    );
    settle_intro(&mut battle, dex, &TypeChart::load());
    battle.messages.clear();
    battle
}

fn take_turn(battle: &mut DoubleBattle, dex: &Pokedex, left: &str, right: &str) {
    let chart = TypeChart::load();
    battle.choose_action(dex, &chart, 0, left, 0);
    battle.choose_action(dex, &chart, 1, right, 0);
    assert!(matches!(battle.phase, DPhase::Resolve));
    assert!(battle.pending_turn.is_none(), "all four legacy-mode actions completed");
}

#[test]
fn natural_enemy_snatch_pays_setup_once_then_intercepted_pressure_once() {
    let dex = Pokedex::load();
    let mut battle = session(&dex, "SNATCH", "RECOVER");

    take_turn(&mut battle, &dex, "RECOVER", "SPLASH");

    assert_eq!(battle.last_order[0], 1, "priority-four enemy Snatch precedes Recover");
    assert_eq!(battle.enemy[0].mon.hp, 300);
    assert_eq!(battle.player[0].mon.hp, 100);
    assert_eq!(battle.player[0].mon.moves[0].1, 9, "Recover pays only its ordinary PP");
    assert_eq!(battle.enemy[0].mon.moves[0].1, 8, "one setup PP plus PressurePPLose");
    assert_eq!(battle.enemy[0].party_moves[0].1, 8);
    assert_eq!(battle.messages.iter().filter(|s| s.contains("SNATCHED")).count(), 1);
}

#[test]
fn natural_enemy_magic_coat_pays_setup_once_then_intercepted_pressure_once() {
    let dex = Pokedex::load();
    let mut battle = session(&dex, "MAGIC_COAT", "THUNDER_WAVE");

    take_turn(&mut battle, &dex, "THUNDER_WAVE", "SPLASH");

    assert_eq!(battle.last_order[0], 1);
    assert_eq!(battle.player[0].status, StatusCondition::Paralysis);
    assert_eq!(battle.enemy[0].status, StatusCondition::None);
    assert_eq!(battle.player[0].mon.moves[0].1, 8, "Thunder Wave targets a Pressure holder");
    assert_eq!(battle.enemy[0].mon.moves[0].1, 13, "one setup PP plus PressurePPLose");
    assert_eq!(battle.enemy[0].party_moves[0].1, 13);
    assert_eq!(battle.messages.iter().filter(|s| s.contains("bounced back by MAGIC COAT")).count(), 1);
}

#[test]
fn natural_unclaimed_enemy_setups_ignore_pressure_on_every_possible_selected_foe() {
    let dex = Pokedex::load();
    for (name, expected) in [("SNATCH", 9), ("MAGIC_COAT", 14)] {
        let mut battle = session(&dex, name, "SPLASH");

        take_turn(&mut battle, &dex, "SPLASH", "SPLASH");

        assert_eq!(battle.last_order[0], 1);
        let coater = &battle.enemy[0];
        assert!(if name == "SNATCH" { coater.snatch } else { coater.magic_coat });
        assert_eq!(coater.mon.moves[0].1, expected, "{name}: an unused setup pays once");
        assert_eq!(coater.party_moves[0].1, expected);
    }
}

#[test]
fn natural_last_actor_cannot_arm_either_interception_move_but_pays_one_pp() {
    let dex = Pokedex::load();
    for (name, expected) in [("SNATCH", 9), ("MAGIC_COAT", 14)] {
        let mut battle = session(&dex, name, name);
        // All four actions have priority four; distinct speeds produce the
        // literal original turn positions P0, P1, E0, E1 without tie draws.
        for actor in [&mut battle.player[1], &mut battle.enemy[1]] {
            actor.mon.moves = vec![(name.into(), expected + 1)];
            actor.party_moves = actor.mon.moves.clone();
        }

        take_turn(&mut battle, &dex, name, name);

        assert_eq!(battle.last_order, [0, 2, 1, 3]);
        assert!(battle.turn_last);
        assert!(!(if name == "SNATCH" { battle.enemy[1].snatch } else { battle.enemy[1].magic_coat }),
            "{name}: original tryset rejects the final action index");
        for id in 0..4 {
            let (side, slot) = battler_at(id);
            let actor = battle.battler(side, slot);
            assert_eq!(if name == "SNATCH" { actor.snatch } else { actor.magic_coat }, id != 3);
            assert_eq!(actor.mon.moves[0].1, expected, "{name}, actor {id}");
            assert_eq!(actor.party_moves[0].1, expected);
        }
        assert_eq!(battle.messages.iter().filter(|s| s.as_str() == "But it failed!").count(), 1);
    }
}
