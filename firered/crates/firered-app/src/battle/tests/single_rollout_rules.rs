use super::*;

fn board() -> Battle {
    let d = Pokedex::load();
    let mut b = Battle::new(&d, vec![Mon::new(&d, "CHARMANDER", 40,
        &["ROLLOUT", "DEFENSE_CURL"])], "RATTATA", 40, 23);
    b.enemy.moves = vec![("ROLLOUT".into(), 20)];
    for mon in [&mut b.player, &mut b.enemy] {
        mon.ability = None; mon.attack = 100; mon.defense = 100;
        mon.hp = 20000; mon.max_hp = 20000;
    }
    b.player_stages.accuracy = 6; b.enemy_stages.accuracy = 6;
    b.player.speed = 999; b.enemy.speed = 1;
    b
}

#[test]
fn single_rollout_both_sides_have_independent_power_pp_and_five_hit_locks() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = board();
    b.player_defense_curl = true;
    let player_pp = b.player.moves[0].1;
    for hit in 0..5 {
        let steps = b.plan_turn(&d, &c, "ROLLOUT");
        let powers: Vec<_> = steps.iter().filter_map(|s| match s {
            Step::Attack { attacker_is_player, move_name, dyn_power: Some(p), .. }
                if move_name == "ROLLOUT" => Some((*attacker_is_player, p.power)),
            _ => None,
        }).collect();
        assert_eq!(powers, vec![(true, 60 << hit), (false, 30 << hit)]);
        assert_eq!(b.rollout_count, (hit + 1) % 5);
        assert_eq!(b.enemy_rollout_count, (hit + 1) % 5);
        assert_eq!(b.player.moves[0].1, player_pp - 1);
        assert_eq!(b.enemy.moves[0].1, 19);
    }
    assert!(b.forced_move.is_none() && b.enemy_forced_move.is_none());
    b.plan_turn(&d, &c, "ROLLOUT");
    assert_eq!(b.player.moves[0].1, player_pp - 2);
    assert_eq!(b.enemy.moves[0].1, 18);
}

#[test]
fn single_rollout_damage_uses_960_power_before_integer_division() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = board();
    b.enemy.moves = vec![("SPLASH".into(), 40)];
    b.rollout_count = 4; b.player_defense_curl = true;
    let steps = b.plan_turn(&d, &c, "ROLLOUT");
    let (damage, crit) = steps.iter().fold((None, false), |(damage, crit), s| match s {
        Step::Attack { attacker_is_player: true, damage, .. } => (Some(*damage), crit),
        Step::ShowText(t) if t.contains("critical") => (damage, true),
        _ => (damage, crit),
    });
    let base = 18 * 960 / 50 + 2;
    let mult = if crit { 2 } else { 1 };
    assert!((base * mult * 85 / 100..=base * mult).contains(&damage.unwrap()));
}

#[test]
fn single_rollout_cancellation_is_local_and_preserves_curl() {
    let mut b = board();
    b.rollout_count = 2; b.enemy_rollout_count = 3;
    b.player_defense_curl = true; b.enemy_defense_curl = true;
    b.forced_move = Some("ROLLOUT".into()); b.enemy_forced_move = Some("ROLLOUT".into());
    b.cancel_multi_turn(false);
    assert_eq!(b.enemy_rollout_count, 0); assert!(b.enemy_forced_move.is_none());
    assert_eq!(b.rollout_count, 2); assert!(b.forced_move.is_some());
    assert!(b.enemy_defense_curl && b.player_defense_curl);
}

#[test]
fn single_rollout_defense_curl_sets_at_max_stage_and_does_not_baton_pass() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = board();
    b.enemy.moves = vec![("DEFENSE_CURL".into(), 40)];
    b.player_stages.defense = 6; b.enemy_stages.defense = 6;
    b.plan_turn(&d, &c, "DEFENSE_CURL");
    assert!(b.player_defense_curl && b.enemy_defense_curl);
    b.switch_in_clear(true, true);
    assert!(!b.player_defense_curl);
    assert!(b.enemy_defense_curl);
    b.switch_in_clear(false, false);
    assert!(!b.enemy_defense_curl);
}

#[test]
fn rollout_gates_single_substitutes_absorb_whole_hit_and_advance_both_sequences() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = board();
    b.player_sub = 1; b.enemy_sub = 1;
    b.rollout_count = 2; b.enemy_rollout_count = 3;
    b.plan_turn(&d, &c, "ROLLOUT");
    assert_eq!((b.player.hp, b.enemy.hp), (20000, 20000));
    assert_eq!((b.player_sub, b.enemy_sub), (0, 0));
    assert_eq!((b.rollout_count, b.enemy_rollout_count), (3, 4));
    assert_eq!((b.bide_stored, b.enemy_bide_stored), (0, 0));
}

#[test]
fn rollout_gates_single_protect_cancels_and_next_use_spends_pp() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = board();
    b.player.speed = 1; b.enemy.speed = 999;
    b.enemy.moves = vec![("PROTECT".into(), 10)];
    b.rollout_count = 2; b.forced_move = Some("ROLLOUT".into());
    let pp = b.player.moves[0].1;
    b.plan_turn(&d, &c, "ROLLOUT");
    assert_eq!(b.rollout_count, 0); assert!(b.forced_move.is_none());
    assert_eq!(b.player.moves[0].1, pp);
    assert_eq!(b.enemy.hp, 20000);
    b.enemy.moves = vec![("SPLASH".into(), 40)];
    b.plan_turn(&d, &c, "ROLLOUT");
    assert_eq!(b.rollout_count, 1);
    assert_eq!(b.player.moves[0].1, pp - 1);
}

#[test]
fn rollout_gates_single_wonder_guard_cancels_the_sequence() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = board();
    b.enemy.moves = vec![("SPLASH".into(), 40)];
    b.enemy.ability = Some("WONDER_GUARD".into());
    b.rollout_count = 2; b.forced_move = Some("ROLLOUT".into());
    b.plan_turn(&d, &c, "ROLLOUT");
    assert_eq!(b.rollout_count, 0); assert!(b.forced_move.is_none());
    assert_eq!(b.enemy.hp, 20000);
}

#[test]
fn rollout_gates_single_miss_clears_lock_without_spending_continuation_pp() {
    let d = Pokedex::load(); let c = TypeChart::load();
    let mut observed = false;
    for seed in 0..32 {
        let mut b = board(); b.rng = firered_data::EncounterRng::new(seed);
        b.enemy.moves = vec![("SPLASH".into(), 40)];
        b.player_stages.accuracy = -6; b.enemy_stages.evasion = 6;
        b.rollout_count = 2; b.forced_move = Some("ROLLOUT".into());
        let pp = b.player.moves[0].1;
        let steps = b.plan_turn(&d, &c, "ROLLOUT");
        if steps.iter().any(|s| matches!(s, Step::Attack {
            attacker_is_player: true, missed: true, .. })) {
            assert_eq!(b.rollout_count, 0); assert!(b.forced_move.is_none());
            assert_eq!(b.player.moves[0].1, pp);
            observed = true; break;
        }
    }
    assert!(observed, "controlled low accuracy must yield a miss");
}
