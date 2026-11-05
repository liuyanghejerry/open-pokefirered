//! Pp and locks regression tests.

use super::*;

#[test]
fn pp_multi_turn_continuations_spend_once_for_both_sides() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for side in [Side::Player, Side::Enemy] {
        for name in ["SKULL_BASH", "OUTRAGE", "UPROAR", "ROLLOUT"] {
            let mut b = fixture();
            for battler in b.player.iter_mut().chain(b.enemy.iter_mut()) {
                battler.mon.ability = None;
                battler.mon.hp = 20000; battler.mon.max_hp = 20000;
            }
            let actor = mon(&d, "CHARMANDER", name, 50);
            *b.battler_mut(side, 0) = DoubleBattler::new(actor);
            b.battler_mut(side, 0).mon.hp = 20000;
            b.battler_mut(side, 0).mon.max_hp = 20000;
            b.battler_mut(side, 0).stages.accuracy = 6;
            let mut a = assist_action(side); a.move_name = name.into();
            b.execute_action(&d, &c, &a);
            assert_eq!(b.battler(side, 0).mon.moves[0].1, 39, "first {side:?} {name}");
            // Raised accuracy makes Rollout establish a lock rather
            // than miss; the target has enough HP for both hits.
            let actor = b.battler(side, 0);
            assert!(actor.charging || actor.rampage_left > 0 || actor.uproar > 0
                || actor.rollout_count > 0, "lock established: {name}");
            b.execute_action(&d, &c, &a);
            assert_eq!(b.battler(side, 0).mon.moves[0].1, 39, "continuation {side:?} {name}");
            assert_eq!(b.battler(side, 0).persistent_moves()[0].1, 39,
                "saved PP after continuation {side:?} {name}");
        }
    }
}

#[test]
fn pp_multi_turn_flinch_interrupts_without_debit_and_restart_spends_again() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = fixture();
    b.player[0] = DoubleBattler::new(mon(&d, "CHARMANDER", "SKULL_BASH", 50));
    let mut a = assist_action(Side::Player); a.move_name = "SKULL_BASH".into();
    b.execute_action(&d, &c, &a);
    b.player[0].flinched = true;
    b.execute_action(&d, &c, &a);
    assert!(!b.player[0].charging);
    assert_eq!(b.player[0].mon.moves[0].1, 39);
    b.execute_action(&d, &c, &a);
    assert!(b.player[0].charging);
    assert_eq!(b.player[0].persistent_moves()[0].1, 38);
}
