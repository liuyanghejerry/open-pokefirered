use super::*;

#[test]
fn opposing_casts_keep_independent_native_target_counters_and_damage() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    let mut battle = Battle::new(&dex,
        vec![Mon::new(&dex, "UMBREON", 40, &["FUTURE_SIGHT"])], "UMBREON", 40, 7);
    battle.enemy.moves = vec![("FUTURE_SIGHT".into(), 10)];
    battle.player.max_hp = 30000; battle.player.hp = 30000;
    battle.enemy.max_hp = 30000; battle.enemy.hp = 30000;
    let mut steps = Vec::new();
    strike_inner(&mut battle, &dex, &chart, &mut steps, true, "FUTURE_SIGHT".into(), false);
    strike_inner(&mut battle, &dex, &chart, &mut steps, false, "FUTURE_SIGHT".into(), false);
    assert!(battle.has_future_attack(true) && battle.has_future_attack(false));
    let original = battle.future_shot.as_ref().unwrap().damage;
    assert!(original > 0, "typecalc immunity is absent at cast time");
    strike_inner(&mut battle, &dex, &chart, &mut steps, true, "FUTURE_SIGHT".into(), false);
    assert_eq!(battle.future_shot.as_ref().unwrap().damage, original);
    assert_eq!(battle.future_shot_other.as_ref().unwrap().turns, 3);
    for remaining in [2, 1] {
        battle.ent_future_attack(&dex, &mut Vec::new());
        assert_eq!(battle.future_shot.as_ref().unwrap().turns, remaining);
        assert_eq!(battle.future_shot_other.as_ref().unwrap().turns, remaining);
        assert_eq!((battle.player.hp, battle.enemy.hp), (30000, 30000));
    }
    let mut landing = Vec::new(); battle.ent_future_attack(&dex, &mut landing);
    assert!(!battle.has_future_attack(true) && !battle.has_future_attack(false));
    assert!(battle.player.hp < 30000 && battle.enemy.hp < 30000);
    let targets: Vec<_> = landing.iter().filter_map(|step| match step {
        Step::PlayLabelAnim { label: "General_FutureSightHit", target_is_player, .. } => Some(*target_is_player),
        _ => None,
    }).collect();
    assert_eq!(targets, [true, false]);
}
