//! PressurePPLose at the Snatch interception, independently of ppreduce.
//!
//! pret/pokefirered 037335f4c725d7c9aecdac87066f2002b4bd7e14:
//! src/battle_script_commands.c, Cmd_attackcanceler (819-911), and
//! src/battle_util.c, PressurePPLose (78-103). The dispossessed user's
//! Pressure costs the thief one additional SNATCH PP; the SnatchedMove
//! script then pays the original move once. Its replay must not pay again.
use super::*;

fn player_snatcher(dex: &Pokedex, setup_pp: u8, pressure: bool) -> Battle {
    let mut player = Mon::new(dex, "ALAKAZAM", 50, &["SNATCH", "RECOVER"]);
    player.moves = vec![("SNATCH".into(), setup_pp), ("RECOVER".into(), 20)];
    let mut battle = Battle::new(dex, vec![player], "MEWTWO", 70, 41);
    assert_eq!(battle.enemy.ability.as_deref(), Some("PRESSURE"));
    if !pressure {
        // An otherwise identical ability-swapped control snapshot isolates
        // Pressure's PP side effect from turn order, AI and RNG consumers.
        battle.enemy.ability = Some("INNER_FOCUS".into());
    }
    battle.enemy.moves = vec![("RECOVER".into(), 20)];
    for mon in [&mut battle.player, &mut battle.enemy] {
        mon.max_hp = 400;
        mon.hp = 100;
        mon.held_item = None;
    }
    battle
}

fn pp(mon: &Mon, name: &str) -> u8 {
    mon.moves
        .iter()
        .find(|(move_name, _)| move_name == name)
        .unwrap()
        .1
}

fn assert_stolen_recovery(battle: &Battle, player_is_thief: bool) {
    let (thief, original) = if player_is_thief {
        (&battle.player, &battle.enemy)
    } else {
        (&battle.enemy, &battle.player)
    };
    assert_eq!(thief.hp, 300, "only the thief receives Recover's 200 HP");
    assert_eq!(original.hp, 100, "the original user receives no recovery");
    assert_eq!(pp(original, "RECOVER"), 19, "the original move pays once");
}

#[test]
fn player_snatch_pays_pressure_at_interception_and_persists_the_pp_byte() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut pressured = player_snatcher(&dex, 10, true);
    let mut control = player_snatcher(&dex, 10, false);

    pressured.plan_turn(&dex, &chart, "SNATCH");
    control.plan_turn(&dex, &chart, "SNATCH");

    assert_stolen_recovery(&pressured, true);
    assert_eq!(
        pp(&pressured.player, "SNATCH"),
        8,
        "one setup PP plus PressurePPLose on interception"
    );
    assert_eq!(
        pp(&pressured.player, "RECOVER"),
        20,
        "the stolen effect does not spend the thief's Recover PP"
    );
    assert_eq!(
        pp(&pressured.party[0], "SNATCH"),
        8,
        "the permanent party byte receives the same remaining PP"
    );
    assert_eq!(
        (pressured.rng.state(), pressured.rng.calls()),
        (control.rng.state(), control.rng.calls()),
        "PressurePPLose consumes no Random() draw"
    );
}

#[test]
fn enemy_snatch_also_pays_pressure_and_can_replay_a_zero_pp_move() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut player = Mon::new(&dex, "MEWTWO", 70, &["RECOVER"]);
    player.moves = vec![("RECOVER".into(), 20)];
    let mut battle = Battle::new(&dex, vec![player], "ALAKAZAM", 50, 41);
    assert_eq!(battle.player.ability.as_deref(), Some("PRESSURE"));
    // Recover is present but exhausted, so the enemy's only usable action
    // is SNATCH. A stolen effect is still allowed to replay with zero PP.
    battle.enemy.moves = vec![("SNATCH".into(), 10), ("RECOVER".into(), 0)];
    for mon in [&mut battle.player, &mut battle.enemy] {
        mon.max_hp = 400;
        mon.hp = 100;
        mon.held_item = None;
    }

    battle.plan_turn(&dex, &chart, "RECOVER");

    assert_stolen_recovery(&battle, false);
    assert_eq!(
        pp(&battle.enemy, "SNATCH"),
        8,
        "the opponent's Snatch also pays the intercepted user's Pressure"
    );
    assert_eq!(
        pp(&battle.enemy, "RECOVER"),
        0,
        "replay does not underflow or require its own PP"
    );
}

#[test]
fn snatch_without_pressure_only_spends_its_setup_pp() {
    let dex = Pokedex::load();
    let mut battle = player_snatcher(&dex, 10, false);

    battle.plan_turn(&dex, &TypeChart::load(), "SNATCH");

    assert_stolen_recovery(&battle, true);
    assert_eq!(pp(&battle.player, "SNATCH"), 9);
    assert_eq!(pp(&battle.player, "RECOVER"), 20);
    assert_eq!(pp(&battle.party[0], "SNATCH"), 9);
}

#[test]
fn pressure_does_not_underflow_a_snatch_that_used_its_last_pp_to_arm() {
    let dex = Pokedex::load();
    let mut battle = player_snatcher(&dex, 1, true);

    battle.plan_turn(&dex, &TypeChart::load(), "SNATCH");

    assert_stolen_recovery(&battle, true);
    assert_eq!(pp(&battle.player, "SNATCH"), 0);
    assert_eq!(pp(&battle.party[0], "SNATCH"), 0);
    assert_eq!(pp(&battle.player, "RECOVER"), 20);
}

#[test]
fn an_unclaimed_snatch_ignores_opposing_pressure_during_setup() {
    let dex = Pokedex::load();
    let mut battle = player_snatcher(&dex, 10, true);
    battle.enemy.moves = vec![("SPLASH".into(), 20)];

    let steps = battle.plan_turn(&dex, &TypeChart::load(), "SNATCH");

    assert!(battle.player_snatch, "the earlier setup remains unclaimed");
    assert_eq!(pp(&battle.player, "SNATCH"), 9);
    assert_eq!(pp(&battle.party[0], "SNATCH"), 9);
    assert!(!steps.iter().any(|step| matches!(step, Step::ShowText(s) if s.contains("SNATCHED"))));
}

#[test]
fn snatch_fails_when_last_in_the_natural_turn_but_still_pays_one_pp() {
    // Cmd_trysetsnatch:9160-9172 sets ppNotAffectedByPressure even on
    // the last-action failure path, before the shared attackstring/ppreduce.
    let dex = Pokedex::load();
    let mut battle = player_snatcher(&dex, 10, true);
    battle.player.ability = Some("PRESSURE".into());
    battle.player.speed = 10;
    battle.enemy.speed = 100;
    battle.enemy.moves = vec![("SNATCH".into(), 10)];

    let steps = battle.plan_turn(&dex, &TypeChart::load(), "SNATCH");

    assert!(!battle.last_player_first, "equal-priority opponent acts first");
    assert!(!battle.player_snatch, "the last actor cannot arm Snatch");
    assert!(battle.enemy_snatch, "the first actor did arm it");
    assert_eq!(pp(&battle.player, "SNATCH"), 9);
    assert_eq!(pp(&battle.party[0], "SNATCH"), 9);
    assert_eq!(pp(&battle.enemy, "SNATCH"), 9);
    assert_eq!(steps.iter().filter(|step| matches!(step, Step::ShowText(s) if s == "But it failed!")).count(), 1);
}
