use super::*;
use crate::StatusCondition;

#[test]
fn daycare_store_restores_bonus_pp_and_pickup_heals_without_changing_identity() {
    let dex = Pokedex::shared();
    let mut mon = Mon::new(dex, "CHARMANDER", 6, &["SCRATCH", "GROWL"]);
    mon.nickname = "EMBER".into();
    mon.hp = 0;
    mon.status = Some(StatusCondition::Poison);
    mon.pp_ups = [2, 3, 0, 0];
    mon.moves[0].1 = 0;
    mon.moves[1].1 = 1;
    mon.ot_id = 0x1234_5678;
    mon.held_item = Some("ORAN_BERRY".into());
    let before = mon.clone();
    let slot = DaycareSlot::store(mon, dex);
    assert_eq!(slot.steps, 0);
    assert_eq!((slot.mon.moves[0].1, slot.mon.moves[1].1), (49, 64));
    assert_eq!(slot.cost(dex), 100);
    let result = slot.withdraw(dex);
    let mut expected = before;
    expected.hp = expected.max_hp;
    expected.status = None;
    expected.moves[0].1 = 49;
    expected.moves[1].1 = 64;
    assert_eq!(result, expected);
}

#[test]
fn daycare_exact_level_boundary_keeps_original_strict_learning_check() {
    let dex = Pokedex::shared();
    for extra in [0, 1] {
        let mon = Mon::new(dex, "CHARMANDER", 6, &["SCRATCH", "GROWL"]);
        let steps = dex.growth().exp_for_level("CHARMANDER", 7) - mon.exp + extra;
        let slot = DaycareSlot {
            mail: None,
            mon,
            steps,
        };
        assert_eq!(slot.levels_gained(dex), 1);
        assert_eq!(slot.level_after_steps(dex), 7);
        assert_eq!(slot.cost(dex), 200);
        let result = slot.withdraw(dex);
        assert_eq!(result.level, 7);
        assert_eq!(
            result.moves.iter().any(|(name, _)| name == "EMBER"),
            extra != 0
        );
    }
}

#[test]
fn daycare_replaces_oldest_moves_and_bonus_slots_without_evolving() {
    let dex = Pokedex::shared();
    let mut mon = Mon::new(dex, "CHARMANDER", 6, &["SCRATCH", "GROWL", "CUT", "DIG"]);
    mon.pp_ups = [3, 2, 1, 2];
    let steps = dex.growth().exp_for_level("CHARMANDER", 20) - mon.exp;
    let mut slot = DaycareSlot::store(mon, dex);
    slot.steps = steps;
    let result = slot.withdraw(dex);
    assert_eq!((result.species.as_str(), result.level), ("CHARMANDER", 20));
    assert_eq!(
        result
            .moves
            .iter()
            .map(|(name, _)| name.as_str())
            .collect::<Vec<_>>(),
        ["DIG", "EMBER", "METAL_CLAW", "SMOKESCREEN"]
    );
    assert_eq!(result.pp_ups, [2, 0, 0, 0]);
    assert_eq!(result.hp, result.max_hp);
}

#[test]
fn daycare_level_cap_stops_exp_at_max_and_does_not_add_to_a_level_100_mon() {
    let dex = Pokedex::shared();
    for level in [99, 100] {
        let mon = Mon::new(dex, "STARMIE", level, &["SURF"]);
        let max_exp = dex.growth().exp_for_level("STARMIE", 100);
        let slot = DaycareSlot {
            mail: None,
            mon,
            steps: 1_000_000,
        };
        assert_eq!(slot.cost(dex), if level == 99 { 200 } else { 100 });
        assert_eq!(slot.level_after_steps(dex), 100);
        let result = slot.withdraw(dex);
        assert_eq!((result.level, result.exp), (100, max_exp));
    }
}
