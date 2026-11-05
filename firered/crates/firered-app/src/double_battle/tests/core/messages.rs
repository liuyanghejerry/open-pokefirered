//! Messages regression tests.

use super::*;

#[test]
fn double_certain_status_hit_prints_ability_prevention_and_king_respects_shield_dust() {
    let d = dex(); let mut b = setup(); b.messages.clear();
    b.enemy[0].mon.nickname = "TARGET".into(); b.enemy[0].mon.ability = Some("LIMBER".into());
    b.enemy[0].status = StatusCondition::Burn;
    let action = Action { side: Side::Player, slot: 0, move_name: "ZAP_CANNON".into(), target_side: Side::Enemy,
        target: 0, is_switch: false, is_item: false, item: None };
    b.rng = EncounterRng::new(42); let mut expected = b.rng.clone(); expected.next(100);
    b.secondary_status_hit(&d, &action, Side::Enemy, 0, d.move_("ZAP_CANNON").unwrap(), false);
    assert_eq!(b.messages, vec!["Foe TARGET's LIMBER\nprevents paralysis!"]);
    assert_eq!(b.enemy[0].status, StatusCondition::Burn); assert_eq!(b.rng.state(), expected.state());
    b.enemy[0].mon.ability = Some("SHIELD_DUST".into()); b.enemy[0].flinched = false;
    b.player[0].mon.held_item = Some("KINGS_ROCK".into());
    let seed = (0..10000).find(|s| EncounterRng::new(*s).next(100) < 10).unwrap(); b.rng = EncounterRng::new(seed);
    b.move_end_attacker_item(&action, Side::Enemy, 0, d.move_("SCRATCH").unwrap(), 20, true, "actor");
    assert!(!b.enemy[0].flinched); assert_eq!(b.rng.calls(), 1);
}
