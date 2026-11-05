//! Multi hit regression tests.

use super::*;

#[test]
fn pp_multi_turn_rollout_five_hits_then_new_use_pays() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = fixture();
    b.player[0] = DoubleBattler::new(mon(&d, "CHARMANDER", "ROLLOUT", 50));
    b.player[0].stages.accuracy = 6;
    b.enemy[0].mon.hp = 20000; b.enemy[0].mon.max_hp = 20000;
    let mut a = assist_action(Side::Player); a.move_name = "ROLLOUT".into();
    for hit in 1..=5 {
        b.execute_action(&d, &c, &a);
        assert_eq!(b.player[0].rollout_count, hit % 5);
        assert_eq!(b.player[0].persistent_moves()[0].1, 39);
    }
    b.execute_action(&d, &c, &a);
    assert_eq!(b.player[0].rollout_count, 1);
    assert_eq!(b.player[0].persistent_moves()[0].1, 38);
}

#[test]
fn rollout_gates_double_substitute_and_ko_advance_before_early_return() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = fixture();
    b.player[0] = DoubleBattler::new(mon(&d, "CHARMANDER", "ROLLOUT", 50));
    b.player[0].stages.accuracy = 6; b.player[0].rollout_count = 2;
    b.enemy[0].sub_hp = 1;
    let hp = b.enemy[0].mon.hp;
    let mut a = assist_action(Side::Player); a.move_name = "ROLLOUT".into();
    b.execute_action(&d, &c, &a);
    assert_eq!(b.enemy[0].mon.hp, hp); assert_eq!(b.enemy[0].sub_hp, 0);
    assert_eq!(b.player[0].rollout_count, 3);
    b.enemy[0].mon.hp = 1;
    b.execute_action(&d, &c, &a);
    assert_eq!(b.enemy[0].mon.hp, 0);
    assert_eq!(b.player[0].rollout_count, 4);
}

#[test]
fn double_multi_hit_stops_at_faint_endure_and_attacker_rough_skin_faint() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for gate in 0..3 {
        let mut b = fixture();
        b.player[0] = DoubleBattler::new(mon(&d, "RATTATA", "DOUBLE_KICK", 50));
        b.player[0].mon.ability = None; b.player[0].stages.accuracy = 6;
        b.enemy[0].mon.ability = if gate == 2 { Some("ROUGH_SKIN".into()) } else { None };
        if gate == 2 { b.player[0].mon.hp = 1; }
        else { b.enemy[0].mon.hp = 1; }
        b.enemy[0].endured = gate == 1;
        let mut action = assist_action(Side::Player); action.move_name = "DOUBLE_KICK".into();
        b.messages.clear(); b.execute_action(&d, &c, &action);
        if gate == 0 { assert_eq!(b.enemy[0].mon.hp, 0); }
        if gate == 1 { assert_eq!(b.enemy[0].mon.hp, 1); assert_eq!(b.enemy[0].took_phys, 0); }
        if gate == 2 {
            assert_eq!(b.player[0].mon.hp, 0);
            assert!(!b.messages.iter().any(|m| m.starts_with("Hit ")));
        } else { assert!(b.messages.iter().any(|m| m == "Hit 1 time(s)!")); }
    }
}

#[test]
fn double_triple_kick_rolls_each_hit_and_stops_after_first_miss() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut counts = [false; 4];
    for side in [Side::Player, Side::Enemy] {
        for seed_case in 0..32u32 {
            let seed = seed_case.wrapping_mul(0x9e3779b9);
            let mut b = fixture(); b.badges = Default::default();
            *b.battler_mut(side, 0) = DoubleBattler::new(mon(&d, "RATTATA", "TRIPLE_KICK", 50));
            b.battler_mut(side, 0).mon.ability = None;
            let target = b.battler_mut(side.other(), 0);
            target.mon.hp = 20000; target.mon.max_hp = 20000;
            target.mon.ability = Some("BATTLE_ARMOR".into());
            b.rng = EncounterRng::new(seed); let mut expected = b.rng.clone();
            let mut landed = 0; let mut total = 0;
            for hit in 1..=3 {
                if expected.next(100) >= 90 { break; }
                let mut mv = d.move_("TRIPLE_KICK").unwrap().clone(); mv.power = hit * 10;
                let a = b.battler(side, 0); let target = b.battler(side.other(), 0);
                let base = calc_damage_ctx(&d, &c, &a.mon, &a.stages,
                    StatusCondition::None, &target.mon, &target.stages, &mv).0;
                total += firered_data::damage_spread(base as u32, expected.next(16) as u8).max(1) as u16;
                landed += 1;
            }
            expected.next(100); // TripleKickEnd seteffectwithchance, even on first miss
            counts[landed] = true;
            let mut action = assist_action(side); action.move_name = "TRIPLE_KICK".into();
            b.messages.clear(); b.execute_action(&d, &c, &action);
            assert_eq!(b.battler(side.other(), 0).mon.hp, 20000 - total);
            assert_eq!(b.messages.iter().any(|m| m.contains("attack missed")), landed == 0);
            assert_eq!(b.messages.iter().any(|m| m == &format!("Hit {landed} time(s)!")), landed > 0);
            assert_eq!(b.battler(side, 0).persistent_moves()[0].1, 39);
            assert_eq!(b.rng.next(65536), expected.next(65536));
        }
    }
    assert!(counts.iter().all(|v| *v), "{counts:?}");
}

#[test]
fn double_twineedle_final_poison_respects_substitute_safeguard_and_immunities() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for gate in 0..5 {
        for seed in 0..8 {
            let mut b = fixture();
            b.player[0] = DoubleBattler::new(mon(&d, "RATTATA", "TWINEEDLE", 50));
            b.player[0].mon.ability = None; b.player[0].stages.accuracy = 6;
            b.enemy[0].mon.hp = 20000; b.enemy[0].mon.max_hp = 20000;
            b.enemy[0].mon.ability = match gate { 1 => Some("SHIELD_DUST".into()),
                2 => Some("IMMUNITY".into()), _ => None };
            if gate == 0 { b.enemy[0].sub_hp = 10000; }
            if gate == 3 { b.safeguard[1] = 5; }
            if gate == 4 { b.enemy[0].mon.type_ids = vec![d.type_id("TYPE_STEEL").unwrap()]; }
            b.rng = EncounterRng::new(seed);
            let mut action = assist_action(Side::Player); action.move_name = "TWINEEDLE".into();
            b.messages.clear(); b.execute_action(&d, &c, &action);
            assert!(matches!(b.enemy[0].status, StatusCondition::None));
            assert!(b.messages.iter().any(|m| m == "Hit 2 time(s)!"));
            if gate == 0 { assert_eq!(b.enemy[0].mon.hp, 20000); assert_eq!(b.enemy[0].took_phys, 0); }
        }
    }
}
