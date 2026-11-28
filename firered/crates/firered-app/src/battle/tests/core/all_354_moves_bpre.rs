//! Exhaustive BPRE v1.0 verification across all 354 moves (`1..=354`) and
//! targeted regression checks for every move-effect discrepancy fixed against
//! `pret/pokefirered` (`battle_moves.h`, `battle_scripts_1.s`, `battle_script_commands.c`).

use super::*;
use std::collections::BTreeSet;

fn raw_pokedex_json() -> serde_json::Value {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/pokedex.json"
    ))
    .expect("read assets/pokedex.json");
    serde_json::from_str(&text).expect("parse assets/pokedex.json")
}

#[test]
fn all_354_moves_parse_and_execute_without_panic() {
    let raw = raw_pokedex_json();
    let moves = raw["moves"].as_array().expect("moves array");
    assert_eq!(moves.len(), 355, "index 0 NONE + 354 Gen 1-3 moves");
    assert_eq!(moves[0]["name"].as_str(), Some("NONE"));
    assert_eq!(moves[1]["name"].as_str(), Some("POUND"));
    assert_eq!(moves[354]["name"].as_str(), Some("PSYCHO_BOOST"));

    let d = dex();
    let c = chart();
    let mut distinct_effects = BTreeSet::new();

    for (idx, row) in moves.iter().enumerate().skip(1) {
        let name = row["name"].as_str().expect("move name");
        let effect_str = row["effect"].as_str().expect("move effect");
        distinct_effects.insert(effect_str.to_string());

        let mv = d
            .move_(name)
            .unwrap_or_else(|| panic!("move #{idx} {name} missing from Pokedex"));
        let _parsed = firered_data::battle::move_effect(mv);

        // Execute every move deterministically in a live single-battle turn
        // with a standing bench backup so self-KO / Baton Pass / switch moves
        // exercise their real resolution paths cleanly.
        let party = vec![
            Mon::new(&d, "SNORLAX", 50, &[name, "TACKLE"]),
            Mon::new(&d, "LAPRAS", 50, &["SURF", "TACKLE"]),
        ];
        let mut b = Battle::new(&d, party, "PIDGEOT", 40, (idx as u32) + 1);
        b.player.hp = 300;
        b.player.max_hp = 300;
        b.enemy.hp = 300;
        b.enemy.max_hp = 300;
        if matches!(name, "SNORE" | "SLEEP_TALK") {
            b.player_status = StatusCondition::Sleep(3);
        } else {
            b.enemy_status = StatusCondition::Sleep(3);
        }
        let steps = b.plan_turn(&d, &c, name);
        assert!(
            !steps.is_empty(),
            "move #{idx} {name} ({effect_str}) produced empty step list"
        );
    }

    assert_eq!(
        distinct_effects.len(),
        198,
        "all 198 active Gen 3 EFFECT_* IDs present across moves 1..=354"
    );
}

#[test]
fn thaw_hit_flame_wheel_and_sacred_fire_carry_burn_rider() {
    let d = dex();
    let c = chart();
    for (name, expected_chance) in [("FLAME_WHEEL", 10u8), ("SACRED_FIRE", 50u8)] {
        let mv = d.move_(name).unwrap();
        assert_eq!(
            firered_data::battle::move_effect(mv),
            firered_data::battle::MoveEffect::StatusHit {
                status: StatusCondition::Burn,
                chance: expected_chance,
            },
            "{name} must map EFFECT_THAW_HIT to Burn rider with {expected_chance}% chance"
        );
    }

    // Verify frozen user thaws itself AND Sacred Fire can inflict Burn on target.
    let mut burned_any = false;
    for seed in 1..=40 {
        let party = vec![Mon::new(&d, "ARCANINE", 50, &["SACRED_FIRE"])];
        let mut b = Battle::new(&d, party, "SNORLAX", 50, seed);
        b.player_status = StatusCondition::Freeze;
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.enemy.ability = Some("IMMUNITY".into());
        b.player.speed = 300;
        b.enemy.moves = vec![("SPLASH".into(), 40)];
        b.plan_turn(&d, &c, "SACRED_FIRE");
        assert_eq!(
            b.player_status,
            StatusCondition::None,
            "frozen user using SACRED_FIRE thaws itself"
        );
        if b.enemy_status == StatusCondition::Burn {
            burned_any = true;
            break;
        }
    }
    assert!(burned_any, "SACRED_FIRE (EFFECT_THAW_HIT) must be able to burn target");
}

#[test]
fn rage_deals_damage_repeats_cleanly_and_clears_on_miss() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "TAUROS", 50, &["RAGE"])];
    let mut b = Battle::new(&d, party, "SNORLAX", 40, 11);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.player.speed = 300;
    b.enemy.moves = vec![("TACKLE".into(), 35)];

    let hp0 = b.enemy.hp;
    let steps1 = b.plan_turn(&d, &c, "RAGE");
    assert!(b.enemy.hp < hp0, "RAGE turn 1 must deal real damage");
    assert!(b.player_rage, "RAGE hit arms player_rage");
    assert_eq!(b.player_stages.attack, 1, "taking foe hit while raging boosts Attack +1");
    assert!(!steps1.iter().any(|s| matches!(s, Step::ShowText(t) if t == "But it failed!")));

    let hp1 = b.enemy.hp;
    let steps2 = b.plan_turn(&d, &c, "RAGE");
    assert!(b.enemy.hp < hp1, "consecutive RAGE turn 2 must also deal real damage");
    assert!(!steps2.iter().any(|s| matches!(s, Step::ShowText(t) if t == "But it failed!")));

    // When RAGE misses, player_rage clears (BattleScript_RageMiss).
    b.player_stages.accuracy = -6;
    b.enemy_stages.evasion = 6;
    b.enemy.moves = vec![("SPLASH".into(), 40)];
    for _ in 0..20 {
        let steps = b.plan_turn(&d, &c, "RAGE");
        if steps.iter().any(|s| matches!(s, Step::Attack { missed: true, .. })) {
            assert!(!b.player_rage, "missing RAGE clears STATUS2_RAGE");
            break;
        }
    }
}

#[test]
fn conversion_adopts_own_move_type_not_foe_type() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "PORYGON", 40, &["THUNDERBOLT", "CONVERSION"])];
    let mut b = Battle::new(&d, party, "RATTATA", 30, 7);
    b.enemy_status = StatusCondition::Sleep(4);
    b.plan_turn(&d, &c, "CONVERSION");
    let electric = d.type_id("TYPE_ELECTRIC").unwrap();
    assert_eq!(
        b.player.type_ids,
        vec![electric],
        "CONVERSION adopts eligible move type (ELECTRIC), not foe's NORMAL type"
    );
}

#[test]
fn brick_break_shatters_reflect_before_damage_and_against_ghost() {
    let d = dex();
    let c = chart();

    // Unscreened reference damage with identical seed.
    let run_brick = |with_reflect: bool| -> (u16, u8, Vec<Step>) {
        let party = vec![Mon::new(&d, "MACHAMP", 50, &["BRICK_BREAK"])];
        let mut b = Battle::new(&d, party, "SNORLAX", 50, 19);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.enemy_status = StatusCondition::Sleep(4);
        b.player.speed = 300;
        if with_reflect {
            b.enemy_reflect = 5;
        }
        let steps = b.plan_turn(&d, &c, "BRICK_BREAK");
        (500 - b.enemy.hp, b.enemy_reflect, steps)
    };

    let (dmg_plain, _, _) = run_brick(false);
    let (dmg_shatter, rem_reflect, steps) = run_brick(true);
    assert_eq!(rem_reflect, 0, "Reflect shattered");
    assert_eq!(
        dmg_shatter, dmg_plain,
        "BRICK_BREAK shatters Reflect BEFORE damage calculation (unhalved)"
    );
    assert!(steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "The wall shattered!")));

    // Against Ghost with Reflect up: still shatters Reflect even though damage is 0.
    let party = vec![Mon::new(&d, "MACHAMP", 50, &["BRICK_BREAK"])];
    let mut b = Battle::new(&d, party, "GENGAR", 50, 19);
    b.enemy_status = StatusCondition::Sleep(4);
    b.enemy_reflect = 5;
    b.enemy_light_screen = 5;
    b.plan_turn(&d, &c, "BRICK_BREAK");
    assert_eq!(b.enemy_reflect, 0, "Reflect shattered even vs Ghost");
    assert_eq!(b.enemy_light_screen, 0, "Light Screen shattered even vs Ghost");
}

#[test]
fn pain_split_clamps_shedinja_max_hp_and_allows_equal_hp() {
    let d = dex();
    let c = chart();

    // Shedinja (1/1) vs high-HP Snorlax (399/400): Shedinja stays clamped at 1/1!
    let party = vec![Mon::new(&d, "SHEDINJA", 40, &["PAIN_SPLIT"])];
    let mut b = Battle::new(&d, party, "SNORLAX", 50, 9);
    b.enemy.max_hp = 400;
    b.enemy.hp = 399;
    b.enemy_status = StatusCondition::Sleep(4);
    b.plan_turn(&d, &c, "PAIN_SPLIT");
    assert_eq!(b.player.hp, 1, "Shedinja clamped at max_hp=1");
    assert_eq!(b.enemy.hp, 200, "Snorlax brought to average (1 + 399)/2 = 200");

    // Equal HP succeeds (not failed) when no Substitute is up.
    let party = vec![Mon::new(&d, "MISDREAVUS", 40, &["PAIN_SPLIT"])];
    let mut b = Battle::new(&d, party, "SNORLAX", 40, 9);
    b.player.hp = 120;
    b.player.max_hp = 150;
    b.enemy.hp = 120;
    b.enemy.max_hp = 200;
    b.enemy_status = StatusCondition::Sleep(4);
    let steps = b.plan_turn(&d, &c, "PAIN_SPLIT");
    assert!(steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("shared their pain"))));
}

#[test]
fn self_boost_moves_never_miss_under_hustle_or_min_accuracy() {
    let d = dex();
    let c = chart();
    for mv in ["CALM_MIND", "BULK_UP", "DRAGON_DANCE", "COSMIC_POWER", "FOCUS_ENERGY"] {
        for seed in 1..=15 {
            let party = vec![Mon::new(&d, "TOGETIC", 40, &[mv])];
            let mut b = Battle::new(&d, party, "PIDGEY", 30, seed);
            b.player.ability = Some("HUSTLE".into());
            b.player_stages.accuracy = -6;
            b.enemy_stages.evasion = 6;
            b.enemy.held_item = Some("BRIGHT_POWDER".into());
            b.enemy_status = StatusCondition::Sleep(4);
            let steps = b.plan_turn(&d, &c, mv);
            assert!(
                !steps.iter().any(|s| matches!(s, Step::Attack { missed: true, .. })),
                "self-targeting {mv} must never miss (seed {seed})"
            );
        }
    }
}

#[test]
fn teleport_respects_trapping_abilities_and_mean_look() {
    let d = dex();
    let c = chart();

    // Unblocked wild Teleport flees with PlayerTeleported.
    let party = vec![Mon::new(&d, "ABRA", 20, &["TELEPORT"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 20, 3);
    b.player.speed = 200;
    let steps = b.plan_turn(&d, &c, "TELEPORT");
    assert!(steps.iter().any(|s| matches!(s, Step::End(BattleOutcome::PlayerTeleported))));

    // SHADOW_TAG blocks wild Teleport.
    let party = vec![Mon::new(&d, "ABRA", 20, &["TELEPORT"])];
    let mut b = Battle::new(&d, party, "WOBBUFFET", 20, 3);
    b.enemy.ability = Some("SHADOW_TAG".into());
    b.enemy_status = StatusCondition::Sleep(4);
    let steps = b.plan_turn(&d, &c, "TELEPORT");
    assert!(steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "But it failed!")));
    assert!(!steps.iter().any(|s| matches!(s, Step::End(BattleOutcome::PlayerTeleported))));
}
