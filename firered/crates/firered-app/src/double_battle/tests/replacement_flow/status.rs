//! Status regression tests.

use super::*;

#[test]
fn double_fixed_family_foresight_type_checks_use_identified_target() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for side in [Side::Player, Side::Enemy] {
        for (name, amount) in [("SONIC_BOOM", 20), ("SUPER_FANG", 50),
            ("SEISMIC_TOSS", 40), ("NIGHT_SHADE", 40), ("DRAGON_RAGE", 40)] {
            for guard in [false, true] {
                let mut b = fixture();
                *b.battler_mut(side, 0) = DoubleBattler::new(mon(&d, "RATTATA", name, 50));
                let actor = b.battler_mut(side, 0);
                actor.mon.ability = None; actor.stages.accuracy = 6;
                actor.helping_hand = true; actor.focus_energy = true;
                let target = b.battler_mut(side.other(), 0);
                target.mon.hp = 101;
                target.mon.type_ids = vec![d.type_id("TYPE_GHOST").unwrap(), d.type_id("TYPE_NORMAL").unwrap()];
                target.mon.ability = guard.then(|| "WONDER_GUARD".into()); target.foresight = true;
                b.reflect[side_index(side.other())] = 5; b.light_screen[side_index(side.other())] = 5;
                let mut action = assist_action(side); action.move_name = name.into();
                b.messages.clear(); b.execute_action(&d, &c, &action);
                let blocked = name == "NIGHT_SHADE" || (guard && name != "SEISMIC_TOSS");
                assert_eq!(b.battler(side.other(), 0).mon.hp, if blocked { 101 } else { 101 - amount },
                    "{side:?}, {name}, guard {guard}");
                assert!(!b.messages.iter().any(|m| m.contains("effective") || m.contains("critical")));
            }
        }
    }
}

#[test]
fn double_counter_foresight_rechecks_wonder_guard_after_ghost_immunity() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for side in [Side::Player, Side::Enemy] {
        for super_effective in [false, true] {
            let mut b = fixture();
            *b.battler_mut(side, 0) = DoubleBattler::new(mon(&d, "RATTATA", "COUNTER", 50));
            *b.battler_mut(side.other(), 0) = DoubleBattler::new(mon(&d, "GASTLY", "SEISMIC_TOSS", 60));
            b.battler_mut(side, 0).mon.ability = None;
            b.battler_mut(side.other(), 0).mon.ability = None;
            let mut hit = assist_action(side.other()); hit.move_name = "SEISMIC_TOSS".into();
            b.execute_action(&d, &c, &hit);
            let target = b.battler_mut(side.other(), 0);
            target.mon.type_ids = vec![d.type_id("TYPE_GHOST").unwrap()];
            if super_effective { target.mon.type_ids.push(d.type_id("TYPE_NORMAL").unwrap()); }
            target.mon.ability = Some("WONDER_GUARD".into()); target.foresight = true;
            b.battler_mut(side, 0).stages.accuracy = 6;
            let mut action = assist_action(side); action.move_name = "COUNTER".into();
            b.execute_action(&d, &c, &action);
            assert_eq!(b.battler(side.other(), 0).mon.hp, if super_effective { 420 } else { 500 });
            assert_eq!(b.messages.iter().any(|m| m.contains("damage with WONDER GUARD")), !super_effective);
        }
    }
}
