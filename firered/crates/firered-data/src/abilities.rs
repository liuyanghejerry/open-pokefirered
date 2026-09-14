//! Gen-III ability hooks shared by the single- and double-battle engines.
//!
//! Each function is one timing class of `AbilityBattleEffects`
//! (src/battle_util.c:1646) or one of the ability checks that live inside the
//! damage/status scripts. The engines own the messages and the turn state; the
//! *decision* (does the ability fire?) stays here so both call it the same way.
//!
//! Weather ids are the port's own: 0 none / 1 rain / 2 sun / 3 sandstorm / 4 hail.

use crate::battle::StatKind;

/// Pinch-family weather speed: `GetWhoStrikesFirst` doubles the effective
/// speed of a SWIFT_SWIM bearer in rain and a CHLOROPHYLL bearer in sunlight
/// (src/battle_main.c:3409-3421). Returns the multiplier as a percentage so
/// the integer math stays in the caller's units.
pub fn weather_speed_percent(ability: Option<&str>, weather: u8) -> u32 {
    match (ability, weather) {
        (Some("SWIFT_SWIM"), 1) => 200,
        (Some("CHLOROPHYLL"), 2) => 200,
        _ => 100,
    }
}

/// `Cmd_statbuffchange`'s ability guards (src/battle_script_commands.c:
/// 6705-6756): CLEAR_BODY / WHITE_SMOKE refuse every decrease, HYPER_CUTTER
/// the Attack one, KEEN_EYE the Accuracy one. Increases and the mon's own
/// self-inflicted drops (Curse, Superpower) are allowed through — the check
/// sits on the *target* of the drop.
pub fn stat_drop_blocked(ability: Option<&str>, stat: StatKind, delta: i8) -> bool {
    if delta >= 0 {
        return false;
    }
    match ability {
        Some("CLEAR_BODY" | "WHITE_SMOKE") => true,
        Some("HYPER_CUTTER") => stat == StatKind::Attack,
        Some("KEEN_EYE") => stat == StatKind::Accuracy,
        _ => false,
    }
}

/// Critical-hit immunity (src/battle_script_commands.c:1196): BATTLE_ARMOR and
/// SHELL_ARMOR force `gCritMultiplier = 1` — the attacker never scores one.
pub fn crit_immune(ability: Option<&str>) -> bool {
    matches!(ability, Some("BATTLE_ARMOR" | "SHELL_ARMOR"))
}

/// `BattleScript_MoveEffectRecoil` skips the recoil for a ROCK_HEAD attacker
/// (data/battle_scripts_1.s:3901). STRUGGLE is exempt from the exemption: its
/// script jumps to the recoil branch before the ability test.
pub fn ignores_recoil(ability: Option<&str>, move_name: &str) -> bool {
    ability == Some("ROCK_HEAD") && move_name != "STRUGGLE"
}

/// `Cmd_tryohko` (src/battle_script_commands.c:7127): STURDY makes the OHKO
/// move miss before the level check runs.
pub fn blocks_ohko(ability: Option<&str>) -> bool {
    ability == Some("STURDY")
}

/// `Cmd_tryexplosion` (src/battle_script_commands.c:6261-6289): any battler on
/// the field with DAMP stops EXPLOSION/SELF_DESTRUCT outright.
pub fn blocks_explosion(ability: Option<&str>) -> bool {
    ability == Some("DAMP")
}

/// Accuracy modifiers that ride on abilities (src/battle_script_commands.c:
/// 1069-1073): COMPOUND_EYES lifts the *attacker's* accuracy ×130/100,
/// SAND_VEIL cuts it ×80/100 while the *defender* stands in a sandstorm.
/// Returns a percentage to multiply into the computed accuracy.
pub fn accuracy_percent(attacker: Option<&str>, defender: Option<&str>, weather: u8) -> u32 {
    let mut pct = 100;
    if attacker == Some("COMPOUND_EYES") {
        pct = pct * 130 / 100;
    }
    if defender == Some("SAND_VEIL") && weather == 3 {
        pct = pct * 80 / 100;
    }
    pct
}

/// `Cmd_seteffectwithchance` (src/battle_script_commands.c:2778): SERENE_GRACE
/// doubles the move's secondary-effect chance.
pub fn secondary_chance_percent(ability: Option<&str>) -> u32 {
    if ability == Some("SERENE_GRACE") {
        200
    } else {
        100
    }
}

/// SHIELD_DUST swallows every *secondary* effect — the rider of a damaging
/// move, not the move itself (src/battle_script_commands.c:2132 and the
/// `flags == 0` arm of Cmd_statbuffchange at :6753).
pub fn blocks_secondary(ability: Option<&str>) -> bool {
    ability == Some("SHIELD_DUST")
}

/// `HandleSleepStatus` (src/battle_util.c:1277-1288): EARLY_BIRD subtracts 2
/// from the sleep counter each turn where the others subtract 1.
pub fn sleep_tick_ability(ability: Option<&str>, sleep: u8) -> Option<u8> {
    let step = if ability == Some("EARLY_BIRD") { 2 } else { 1 };
    if sleep <= step {
        None
    } else {
        Some(sleep - step)
    }
}

/// CanEscapeWildMon (src/battle_main.c:3011-3013) and GetFleeType
/// (:4246-4251): a RUN_AWAY bearer always escapes a wild battle.
pub fn run_away(ability: Option<&str>) -> bool {
    ability == Some("RUN_AWAY")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weather_speed_only_in_matching_weather() {
        assert_eq!(weather_speed_percent(Some("SWIFT_SWIM"), 1), 200);
        assert_eq!(weather_speed_percent(Some("CHLOROPHYLL"), 2), 200);
        assert_eq!(weather_speed_percent(Some("SWIFT_SWIM"), 2), 100);
        assert_eq!(weather_speed_percent(Some("CHLOROPHYLL"), 1), 100);
        assert_eq!(weather_speed_percent(Some("SWIFT_SWIM"), 0), 100);
        assert_eq!(weather_speed_percent(None, 1), 100);
    }

    #[test]
    fn stat_drop_guards() {
        assert!(stat_drop_blocked(Some("CLEAR_BODY"), StatKind::Attack, -1));
        assert!(stat_drop_blocked(Some("WHITE_SMOKE"), StatKind::Speed, -2));
        assert!(stat_drop_blocked(Some("HYPER_CUTTER"), StatKind::Attack, -1));
        assert!(!stat_drop_blocked(Some("HYPER_CUTTER"), StatKind::Defense, -1));
        assert!(stat_drop_blocked(Some("KEEN_EYE"), StatKind::Accuracy, -1));
        assert!(!stat_drop_blocked(Some("KEEN_EYE"), StatKind::Attack, -1));
        // Nothing blocks a rise, and a plain mon takes its drops.
        assert!(!stat_drop_blocked(Some("CLEAR_BODY"), StatKind::Attack, 1));
        assert!(!stat_drop_blocked(None, StatKind::Attack, -1));
    }

    #[test]
    fn crit_and_ohko_and_recoil_guards() {
        assert!(crit_immune(Some("BATTLE_ARMOR")));
        assert!(crit_immune(Some("SHELL_ARMOR")));
        assert!(!crit_immune(Some("HYPER_CUTTER")));
        assert!(blocks_ohko(Some("STURDY")));
        assert!(!blocks_ohko(Some("SHELL_ARMOR")));
        assert!(ignores_recoil(Some("ROCK_HEAD"), "TAKE_DOWN"));
        assert!(!ignores_recoil(Some("ROCK_HEAD"), "STRUGGLE"));
        assert!(!ignores_recoil(None, "TAKE_DOWN"));
        assert!(blocks_explosion(Some("DAMP")));
        assert!(!blocks_explosion(Some("ROCK_HEAD")));
    }

    #[test]
    fn accuracy_riders() {
        assert_eq!(accuracy_percent(Some("COMPOUND_EYES"), None, 0), 130);
        assert_eq!(accuracy_percent(None, Some("SAND_VEIL"), 3), 80);
        assert_eq!(accuracy_percent(None, Some("SAND_VEIL"), 1), 100);
        assert_eq!(
            accuracy_percent(Some("COMPOUND_EYES"), Some("SAND_VEIL"), 3),
            104
        );
    }

    #[test]
    fn secondary_and_sleep_riders() {
        assert_eq!(secondary_chance_percent(Some("SERENE_GRACE")), 200);
        assert_eq!(secondary_chance_percent(None), 100);
        assert!(blocks_secondary(Some("SHIELD_DUST")));
        assert!(!blocks_secondary(Some("SERENE_GRACE")));
        // EARLY_BIRD wakes a 2-turn sleeper immediately, a normal mon does not.
        assert_eq!(sleep_tick_ability(Some("EARLY_BIRD"), 2), None);
        assert_eq!(sleep_tick_ability(None, 2), Some(1));
        assert_eq!(sleep_tick_ability(Some("EARLY_BIRD"), 3), Some(1));
        assert_eq!(sleep_tick_ability(None, 1), None);
    }

    #[test]
    fn run_away_only_for_its_bearer() {
        assert!(run_away(Some("RUN_AWAY")));
        assert!(!run_away(Some("INTIMIDATE")));
        assert!(!run_away(None));
    }
}
