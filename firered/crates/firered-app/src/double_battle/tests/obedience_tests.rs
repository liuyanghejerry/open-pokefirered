use super::*;
#[test]
fn obedience_in_doubles_naps_hits_self_and_preserves_pp() {
    let dex = Pokedex::load(); let chart = TypeChart::load();
    let mut nap = false; let mut hit = false; let mut loaf = false;
    for seed in 0..512 {
        let mut mew = Mon::new(&dex, "MEW", 100, &["PROTECT"]);
        mew.hp = 400; mew.max_hp = 400;
        let party = vec![mew, Mon::new(&dex, "SQUIRTLE", 20, &["TACKLE"])];
        let foes = vec![Mon::new(&dex, "MAGIKARP", 5, &["SPLASH"]); 2];
        let mut b = DoubleBattle::new_trainer(&dex, &party, "TEST", "TEST", 0, foes, seed);
        b.obedience.badge08 = true;
        let action = Action { side: Side::Player, slot: 0, move_name: "PROTECT".into(),
            target: 0, target_side: Side::Player, is_switch: false, is_item: false, item: None };
        let pp = b.player[0].mon.moves[0].1; b.execute_action(&dex, &chart, &action);
        assert!(!b.player[0].protected); assert_eq!(b.player[0].mon.moves[0].1, pp);
        nap |= matches!(b.player[0].status, StatusCondition::Sleep(2..=5));
        hit |= b.player[0].mon.hp < 400 && b.player[0].couldnt_move;
        loaf |= b.messages.iter().any(|s| s.contains("loafing") || s.contains("turned away")
            || s.contains("pretended") || s.contains("won't\nobey"));
        b.player[0].mon.modern_fateful_encounter = true; b.player[0].status = StatusCondition::None;
        b.execute_action(&dex, &chart, &action);
        assert!(b.player[0].protected); assert_eq!(b.player[0].mon.moves[0].1, pp - 1);
        if nap && hit && loaf { break; }
    }
    assert!(nap && hit && loaf, "exercise all refusal outcomes");
}
#[test]
fn obedience_called_moves_retarget_once_and_do_not_recheck_callers() {
    use firered_data::obedience::{Check, Decision, decide};
    let dex = Pokedex::load(); let chart = TypeChart::load();
    for called in ["UPROAR", "NATURE_POWER"] {
        let mut exercised = false;
        for seed in 0..512 {
            let mut expected_rng = EncounterRng::new(seed);
            let decision = decide(Check { level: 100, limit: Some(10), move_name: "PROTECT",
                forbidden: 13, asleep: false, can_nap: false }, |n| expected_rng.next(n));
            if decision != Decision::RandomMove(1) { continue; }
            let target = if expected_rng.next(2) != 0 { 0 } else { 1 };
            let mut mew = Mon::new(&dex, "MEW", 100, &["PROTECT", called]);
            mew.modern_fateful_encounter = true; mew.traded = true;
            mew.ability = Some("INSOMNIA".into());
            let party = vec![mew, Mon::new(&dex, "SQUIRTLE", 20, &["TACKLE"])];
            let foes = vec![Mon::new(&dex, "MAGIKARP", 5, &["SPLASH"]); 2];
            let mut b = DoubleBattle::new_trainer(&dex, &party, "TEST", "TEST", 0, foes, seed);
            b.rng = EncounterRng::new(seed);
            for foe in &mut b.enemy { foe.mon.hp = 1000; foe.mon.max_hp = 1000; }
            let pp = b.player[0].mon.moves.clone();
            let action = Action { side: Side::Player, slot: 0, move_name: "PROTECT".into(),
                target: 0, target_side: Side::Player, is_switch: false, is_item: false, item: None };
            b.execute_action(&dex, &chart, &action);
            assert_eq!(b.player[0].mon.moves[0].1, pp[0].1);
            assert_eq!(b.player[0].mon.moves[1].1, pp[1].1 - 1);
            assert_eq!(b.messages.iter().filter(|m| m.contains("ignored\norders!")).count(), 1);
            if called == "UPROAR" {
                assert_eq!(b.obedience_random_target, Some((Side::Enemy, target)));
                assert!(b.enemy[target].mon.hp < 1000);
                assert_eq!(b.enemy[target ^ 1].mon.hp, 1000);
            } else {
                assert!(b.messages.iter().any(|m| m.contains("NATURE POWER turned into")));
            }
            exercised = true; break;
        }
        assert!(exercised, "exercise {called}");
    }
}
