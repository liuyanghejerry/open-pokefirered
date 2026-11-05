//! Interception regression tests.

use super::*;

/// SNATCH: the armed side steals the foe's upcoming snatchable move
/// (ROM FLAG_SNATCH_AFFECTED — REST yes, GROWL no) and gains the
/// effect in its place (decomp BattleScript_SnatchedMove).
#[test]
fn snatch_steals_status() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["SNATCH"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.player.hp = b.player.max_hp / 2;
    b.player.speed = 200;
    b.enemy.moves = vec![("REST".into(), 10)];
    // Same turn: arm, then the foe's REST is snatched — the SNATCHER
    // gains the REST effect (full heal + native Sleep3), the owner nothing.
    let steps = b.plan_turn(&d, &c, "SNATCH");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "SNORLAX SNATCHED PIDGEY's move!")), "snatched");
    assert_eq!(b.player.hp, b.player.max_hp, "snatcher gained the REST heal");
    assert!(matches!(b.player_status, StatusCondition::Sleep(3)), "native setup is 3; the snatcher's next action gate consumes the first tick");
    assert_eq!(b.enemy.hp, 500, "REST owner got nothing");
    // The flag clears next turn; an un-snatchable GROWL lands.
    b.enemy.moves = vec![("GROWL".into(), 30)];
    b.plan_turn(&d, &c, "TACKLE");
    assert_eq!(b.player_stages.attack, -1, "growl is not snatchable, lands");
}

/// BattleScript_SnatchedMove pays the original user's PP before
/// snatchsetbattlers. The replay spends no snatcher PP; self-target
/// REST leaves both native ids on the thief for its later MoveEnd.
#[test]
fn snatch_does_not_spend_snatcher_pp() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["SNATCH", "REST"])];
    let mut b = Battle::new(&d, party, "MEOWTH", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.player.hp = b.player.max_hp / 2;
    b.player.speed = 200;
    b.enemy.moves = vec![("REST".into(), 10)];
    let steps = b.plan_turn(&d, &c, "SNATCH");
    assert!(steps.iter().any(|st| matches!(st, Step::ShowText(t) if t == "SNORLAX SNATCHED MEOWTH's move!")), "snatched");
    assert_eq!(b.player.hp, b.player.max_hp, "snatcher gained the REST heal");
    assert_eq!(b.player.moves[1].1, 10, "the stolen REST spent no snatcher PP");
    assert_eq!(b.enemy.moves[0].1, 9, "the original user paid the stolen move's PP");
    // Original Cmd_snatchsetbattlers:9427-9439 sets both ids to
    // the thief for a user-target move; UPDATE_LAST_MOVES:4235-4258
    // therefore still records on the thief after the swap.
    assert_eq!(b.player_last_move.as_deref(), Some("REST"), "the thief owns the stolen self-target move's MoveEnd");
}
