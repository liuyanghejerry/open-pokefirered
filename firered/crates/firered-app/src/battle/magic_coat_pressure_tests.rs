//! The Magic Coat call to original PressurePPLose, not ordinary ppreduce.
//!
//! pret/pokefirered 037335f4c725d7c9aecdac87066f2002b4bd7e14:
//! src/battle_script_commands.c, full Cmd_attackcanceler (819-911), calls
//! PressurePPLose(attacker, actual target, MOVE_MAGIC_COAT) before clearing
//! bounceMove. src/battle_util.c:78-103 pays from MAGIC_COAT, saturating at 0.
use super::*;

fn player_coater(dex: &Pokedex, setup_pp: u8, pressure: bool) -> Battle {
    let mut mon = Mon::new(dex, "GRUMPIG", 50, &["MAGIC_COAT", "THUNDER_WAVE"]);
    mon.moves = vec![("MAGIC_COAT".into(), setup_pp), ("THUNDER_WAVE".into(), 20)];
    let mut battle = Battle::new(dex, vec![mon], "MEWTWO", 70, 41);
    assert_eq!(battle.enemy.ability.as_deref(), Some("PRESSURE"));
    if !pressure {
        battle.enemy.ability = Some("INNER_FOCUS".into());
    }
    battle.enemy.moves = vec![("THUNDER_WAVE".into(), 20)];
    battle
}

fn pp(mon: &Mon, name: &str) -> u8 {
    mon.moves
        .iter()
        .find(|(move_name, _)| move_name == name)
        .unwrap()
        .1
}

fn assert_reflected_wave(battle: &Battle, player_is_coater: bool) {
    let (coater, original, coater_status, original_status) = if player_is_coater {
        (
            &battle.player,
            &battle.enemy,
            battle.player_status,
            battle.enemy_status,
        )
    } else {
        (
            &battle.enemy,
            &battle.player,
            battle.enemy_status,
            battle.player_status,
        )
    };
    assert_eq!(coater_status, StatusCondition::None);
    assert_eq!(original_status, StatusCondition::Paralysis);
    assert_eq!(
        pp(original, "THUNDER_WAVE"),
        19,
        "only the original user pays Thunder Wave PP"
    );
    assert_eq!(coater.hp, coater.max_hp);
    assert_eq!(original.hp, original.max_hp);
}

#[test]
fn player_magic_coat_pays_intercepted_pressure_and_persists_the_byte() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut pressured = player_coater(&dex, 15, true);
    let mut control = player_coater(&dex, 15, false);

    pressured.plan_turn(&dex, &chart, "MAGIC_COAT");
    control.plan_turn(&dex, &chart, "MAGIC_COAT");

    assert_reflected_wave(&pressured, true);
    assert_eq!(
        pp(&pressured.player, "MAGIC_COAT"),
        13,
        "one setup PP and one PressurePPLose"
    );
    assert_eq!(pp(&pressured.party[0], "MAGIC_COAT"), 13);
    assert_eq!(
        pp(&pressured.player, "THUNDER_WAVE"),
        20,
        "reflection spends no coater Thunder Wave PP"
    );
    assert_eq!(
        (pressured.rng.state(), pressured.rng.calls()),
        (control.rng.state(), control.rng.calls()),
        "the extra PP payment consumes no RNG"
    );
}

#[test]
fn enemy_magic_coat_pays_pressure_without_requiring_reflected_move_pp() {
    let dex = Pokedex::load();
    let mut mon = Mon::new(&dex, "MEWTWO", 70, &["THUNDER_WAVE"]);
    mon.moves = vec![("THUNDER_WAVE".into(), 20)];
    let mut battle = Battle::new(&dex, vec![mon], "GRUMPIG", 50, 41);
    assert_eq!(battle.player.ability.as_deref(), Some("PRESSURE"));
    battle.enemy.moves = vec![("MAGIC_COAT".into(), 15), ("THUNDER_WAVE".into(), 0)];

    battle.plan_turn(&dex, &TypeChart::load(), "THUNDER_WAVE");

    assert_reflected_wave(&battle, false);
    assert_eq!(pp(&battle.enemy, "MAGIC_COAT"), 13);
    assert_eq!(pp(&battle.enemy, "THUNDER_WAVE"), 0);
}

#[test]
fn magic_coat_without_pressure_only_spends_the_setup_pp() {
    let dex = Pokedex::load();
    let mut battle = player_coater(&dex, 15, false);

    battle.plan_turn(&dex, &TypeChart::load(), "MAGIC_COAT");

    assert_reflected_wave(&battle, true);
    assert_eq!(pp(&battle.player, "MAGIC_COAT"), 14);
    assert_eq!(pp(&battle.party[0], "MAGIC_COAT"), 14);
    assert_eq!(pp(&battle.player, "THUNDER_WAVE"), 20);
}

#[test]
fn pressure_cannot_underflow_magic_coats_last_setup_pp() {
    let dex = Pokedex::load();
    let mut battle = player_coater(&dex, 1, true);

    battle.plan_turn(&dex, &TypeChart::load(), "MAGIC_COAT");

    assert_reflected_wave(&battle, true);
    assert_eq!(pp(&battle.player, "MAGIC_COAT"), 0);
    assert_eq!(pp(&battle.party[0], "MAGIC_COAT"), 0);
}

#[test]
fn an_unclaimed_magic_coat_ignores_opposing_pressure_during_setup() {
    let dex = Pokedex::load();
    let mut battle = player_coater(&dex, 15, true);
    battle.enemy.moves = vec![("SPLASH".into(), 20)];

    let steps = battle.plan_turn(&dex, &TypeChart::load(), "MAGIC_COAT");

    assert!(battle.player_magic_coat, "the earlier coat remains unclaimed");
    assert_eq!(pp(&battle.player, "MAGIC_COAT"), 14);
    assert_eq!(pp(&battle.party[0], "MAGIC_COAT"), 14);
    assert!(!steps.iter().any(|step| matches!(step, Step::ShowText(s) if s.contains("bounced back"))));
}

#[test]
fn magic_coat_fails_when_last_in_the_natural_turn_but_still_pays_one_pp() {
    // Full Cmd_trysetmagiccoat:9144-9157 sets target=user and ignores
    // Pressure even when gCurrentTurnActionNumber is the final index.
    let dex = Pokedex::load();
    let mut battle = player_coater(&dex, 15, true);
    battle.player.ability = Some("PRESSURE".into());
    battle.player.speed = 10;
    battle.enemy.speed = 100;
    battle.enemy.moves = vec![("MAGIC_COAT".into(), 15)];

    let steps = battle.plan_turn(&dex, &TypeChart::load(), "MAGIC_COAT");

    assert!(!battle.last_player_first);
    assert!(!battle.player_magic_coat, "the last actor cannot arm Magic Coat");
    assert!(battle.enemy_magic_coat, "the first actor did arm it");
    assert_eq!(pp(&battle.player, "MAGIC_COAT"), 14);
    assert_eq!(pp(&battle.party[0], "MAGIC_COAT"), 14);
    assert_eq!(pp(&battle.enemy, "MAGIC_COAT"), 14);
    assert_eq!(steps.iter().filter(|step| matches!(step, Step::ShowText(s) if s == "But it failed!")).count(), 1);
}
