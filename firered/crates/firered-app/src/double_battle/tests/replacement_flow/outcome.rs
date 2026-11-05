//! Outcome regression tests.

use super::*;

#[test]
fn egg_only_player_bench_cannot_prevent_loss() {
    let mut b = fixture();
    b.player_party[2].is_egg = true;
    b.player_party[3].is_egg = true;
    b.player[0].mon.hp = 1;
    b.player[1].mon.hp = 1;
    turn(&mut b, "SWIFT");
    assert_eq!(b.outcome, Some(BattleOutcome::Lost));
    assert!(!b.messages.iter().any(|m| m.contains("Go, PIDGEY!") || m.contains("Go, SLAKING!")));
}
