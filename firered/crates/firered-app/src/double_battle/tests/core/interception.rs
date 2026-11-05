//! Interception regression tests.

use super::*;

/// Attacks redirect to the remaining foe when the designated target
/// is already down.
#[test]
fn attack_redirects_off_fainted_target() {
    let d = dex();
    let c = chart();
    let mut b = setup();
    b.enemy[0].mon.hp = 0;
    b.enemy[0].fainted = true;
    b.admit_test_enemy_bench(Vec::new());
    b.choose_action(&d, &c, 0, "SCRATCH", 0); // targets the down slot
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    assert!(b.enemy[1].mon.hp < 200, "hit redirected to the live foe");
    assert!(b.messages.iter().any(|m| m.contains("SCRATCH")));
}
