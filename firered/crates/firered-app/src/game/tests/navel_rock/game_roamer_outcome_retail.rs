// Controlled initial ended battle, then actual Game return callbacks.
// This does not prove the natural in-battle Roar path.
// Expected numbers/active bits come from original battle.h76-82 and the retail
// ReturnFromBattleToOverworld branch, not from the candidate product condition.
use super::*;

#[test]
fn roamer_retail_all_seven_outcome_codes_sync_before_return() {
    use crate::battle::BattleOutcome;
    let cases = [
        (BattleOutcome::Won, 1, false),
        (BattleOutcome::Lost, 2, true),
        (BattleOutcome::Drew, 3, false),
        (BattleOutcome::Ran, 4, true),
        (BattleOutcome::PlayerTeleported, 5, false),
        (BattleOutcome::Fled, 6, true),
        (BattleOutcome::Caught, 7, false),
    ];
    for (outcome, code, remains_active) in cases {
        assert_eq!(outcome.code(), code, "native code, independent of enum order");
        let mut g = game_on("Route1", 10, 6);
        g.roamer = Some(firered_data::roamer::RoamerState {
            species: "SUICUNE".into(), level: 50, ivs: [0; 6], hp: 23,
            personality: None, status: None, active: true,
            location: "Route1".into(), history: Default::default(),
        });
        g.roamer_battle = true;
        let mut b = Battle::new(&g.pokedex, g.party.clone(), "SUICUNE", 50, 0);
        let expected_hp = if code == 1 || code == 3 { 0 } else { 5 };
        b.enemy.hp = expected_hp;
        b.enemy_status = firered_data::StatusCondition::Poison;
        if code == 2 || code == 3 { b.player.hp = 0; }
        if code == 7 { b.caught = Some(b.enemy.clone()); }
        b.outcome = Some(outcome);
        g.battle = Some(Box::new(b));
        // No setters after this initial precondition. The real Game exit fade,
        // result assignment, HP/status sync, relocation and callback all run.
        for _ in 0..240 {
            if g.battle.is_none() { break; }
            idle_frames(&mut g, 1);
        }
        assert!(g.battle.is_none(), "settled native result{code} returned");
        assert_eq!(g.battle_outcome, code);
        assert_eq!(g.vars.get("VAR_RESULT"), u16::from(code));
        assert!(!g.roamer_battle);
        let roamer = g.roamer.as_ref().unwrap();
        assert_eq!(roamer.hp, expected_hp, "sync HP even for deactivated result{code}");
        assert_eq!(roamer.status, Some(firered_data::StatusCondition::Poison),
            "sync status before result{code} return");
        assert_ne!(roamer.location, "Route1", "relocate every native result{code}");
        assert_eq!(roamer.active, remains_active, "retail outcome{code}");
        assert_eq!(g.whiteout_blackout.is_some(), code == 2 || code == 3,
            "HP/status/deactivation already settled before whiteout result{code}");
    }
}
