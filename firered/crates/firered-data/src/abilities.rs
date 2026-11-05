//! Gen-III ability hooks shared by the single- and double-battle engines.
//!
//! Each function is one timing class of `AbilityBattleEffects`
//! (src/battle_util.c:1646) or one of the ability checks that live inside the
//! damage/status scripts. The engines own the messages and the turn state; the
//! *decision* (does the ability fire?) stays here so both call it the same way.
//!
//! Weather ids are the port's own: 0 none / 1 rain / 2 sun / 3 sandstorm / 4 hail.

use crate::battle::StatKind;

pub mod contact;

/// Manual recall gate from `HandleTurnActionSelectionState` (battle_main.c).
/// The caller selects eligible bearers: Shadow Tag / Arena Trap on the opposing
/// side, Magnet Pull anywhere except the battler being recalled.
/// Trainer AI has a different Arena Trap rule and must not use this predicate.
pub fn prevents_switch(
    ability: Option<&str>,
    target_ability: Option<&str>,
    flying: bool,
    steel: bool,
) -> bool {
    match ability {
        Some("SHADOW_TAG") => true,
        Some("ARENA_TRAP") => !flying && target_ability != Some("LEVITATE"),
        Some("MAGNET_PULL") => steel,
        _ => false,
    }
}

/// Pinch-family weather speed: `GetWhoStrikesFirst` doubles the effective
/// speed of a SWIFT_SWIM bearer in rain and a CHLOROPHYLL bearer in sunlight
/// (src/battle_main.c:3409-3421). Returns the multiplier as a percentage so
/// the integer math stays in the caller's units.
///
/// `weather` must already be the *effective* weather — the caller zeroes it
/// while CLOUD_NINE / AIR_LOCK hold the field down (`WEATHER_HAS_EFFECT`,
/// include/battle_util.h:49).
pub fn weather_speed_percent(ability: Option<&str>, weather: u8) -> u32 {
    match (ability, weather) {
        (Some("SWIFT_SWIM"), 1) => 200,
        (Some("CHLOROPHYLL"), 2) => 200,
        _ => 100,
    }
}

// ── weather on the field (M518) ──────────────────────────────────────────────

/// The weather a switch-in ability starts (ABILITYEFFECT_ON_SWITCHIN,
/// src/battle_util.c:1748-1774): DRIZZLE → rain, SAND_STREAM → sandstorm,
/// DROUGHT → sunlight. 0 = the ability sets nothing.
///
/// The ROM marks these *permanent* (B_WEATHER_*_PERMANENT) — the end-turn
/// timers skip the countdown for them (src/battle_util.c:626-655), so the
/// caller must not arm a 5-turn timer.
pub fn entry_weather(ability: Option<&str>) -> u8 {
    match ability {
        Some("DRIZZLE") => 1,
        Some("SAND_STREAM") => 3,
        Some("DROUGHT") => 2,
        _ => 0,
    }
}

/// `WEATHER_HAS_EFFECT` (include/battle_util.h:49): while any battler on the
/// field carries CLOUD_NINE or AIR_LOCK, *every* weather effect is switched
/// off — the damage modifiers, the weather moves' side effects, Swift Swim,
/// Sand Veil, Rain Dish and the Castform forms alike. The weather itself
/// stays up (and its timer keeps running).
pub fn suppresses_weather(ability: Option<&str>) -> bool {
    matches!(ability, Some("CLOUD_NINE" | "AIR_LOCK"))
}

/// RAIN_DISH (src/battle_util.c:1822-1834): 1/16 max HP (min 1) at the end of
/// every turn the bearer is out in rain with `WEATHER_HAS_EFFECT`. 0 = no heal.
pub fn rain_dish_heal(ability: Option<&str>, weather: u8, max_hp: u16) -> u16 {
    if ability == Some("RAIN_DISH") && weather == 1 {
        (max_hp / 16).max(1)
    } else {
        0
    }
}

// ── on-hit / drain / phase-out (M518) ───────────────────────────────────────

/// LIQUID_OOZE (data/battle_scripts_1.s:347 for the drain moves, :3229 for
/// LEECH SEED): the drain heals its user, but a LIQUID_OOZE victim turns the
/// heal into the same amount of *damage* on the drainer.
pub fn liquid_ooze(ability: Option<&str>) -> bool {
    ability == Some("LIQUID_OOZE")
}

/// SUCTION_CUPS (data/battle_scripts_1.s:599): ROAR / WHIRLWIND cannot drag
/// its bearer out — the phasing-out script ends on its own message.
pub fn suction_cups(ability: Option<&str>) -> bool {
    ability == Some("SUCTION_CUPS")
}

/// ROUGH_SKIN's bill (src/battle_util.c:1982-1996): `maxHP / 16`, at least
/// 1, charged to whoever made contact.
pub fn rough_skin_damage(max_hp: u16) -> u16 {
    (max_hp / 16).max(1)
}

/// OBLIVIOUS (src/battle_script_commands.c:7297-7302 for ATTRACT, :2073 for
/// the CUTE_CHARM contact roll): the bearer can never be infatuated.
pub fn oblivious(ability: Option<&str>) -> bool {
    ability == Some("OBLIVIOUS")
}

/// FLASH_FIRE's damage side (src/pokemon.c:2644): once the bearer has absorbed
/// a fire move, its own fire moves are ×1.5. Returns a percentage.
pub fn flash_fire_percent(active: bool, move_type: &str) -> u32 {
    if active && move_type == "TYPE_FIRE" {
        150
    } else {
        100
    }
}

/// COLOR_CHANGE (src/battle_script_commands.c:1967-1980): a damaging hit
/// retypes the bearer to the striking type — unless it is already that type,
/// the move has no power, STRUGGLE was used, or the bearer fainted.
pub fn color_changes_to(ability: Option<&str>, move_power: u8, move_type_id: u8, current: &[u8]) -> bool {
    ability == Some("COLOR_CHANGE") && move_power != 0 && !current.contains(&move_type_id)
}

// ── PP (M518) ───────────────────────────────────────────────────────────────

/// `Cmd_ppreduce`'s target-class switch (src/battle_script_commands.c:
/// 1123-1144). Which battlers' PRESSURE adds to the PP bill.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PressureScope {
    /// Default: only the move's chosen target.
    Target,
    /// MOVE_TARGET_BOTH / MOVE_TARGET_OPPONENTS_FIELD: the opposing side.
    OtherSide,
    /// MOVE_TARGET_FOES_AND_ALLY: every other battler on the field.
    Field,
}

/// The scope `Cmd_ppreduce` reads for a move's target bitmask.
pub fn pressure_scope(move_target: u8) -> PressureScope {
    const BOTH: u8 = 1 << 3;
    const FOES_AND_ALLY: u8 = 1 << 5;
    const OPPONENTS_FIELD: u8 = 1 << 6;
    if move_target & FOES_AND_ALLY != 0 {
        PressureScope::Field
    } else if move_target & (BOTH | OPPONENTS_FIELD) != 0 {
        PressureScope::OtherSide
    } else {
        PressureScope::Target
    }
}

/// The PP one use costs: 1, plus one per PRESSURE bearer the move's scope
/// covers. The caller passes exactly the battlers `Cmd_ppreduce` counts —
/// for [`PressureScope::Field`] every battler except the user, otherwise the
/// opposing side.
pub fn pressure_pp_cost(counted: &[Option<&str>]) -> u8 {
    1 + counted
        .iter()
        .filter(|a| **a == Some("PRESSURE"))
        .count() as u8
}

// ── TRACE (M518) ────────────────────────────────────────────────────────────

/// ABILITYEFFECT_TRACE (src/battle_util.c:2231-2288): the switch-in copies an
/// ability from the opposing side. `candidates` are the *living* opposing
/// actives' abilities in battler order — with two eligible foes the ROM rolls
/// `Random() & 1`, with one it takes it, with none nothing happens (TRACE
/// fires once per switch-in; the caller clears its armed flag).
pub fn trace_pick(candidates: &[Option<&str>], roll: u32) -> Option<usize> {
    let eligible: Vec<usize> = candidates
        .iter()
        .enumerate()
        .filter(|(_, a)| a.is_some_and(|a| !a.is_empty() && a != "NONE"))
        .map(|(i, _)| i)
        .collect();
    match eligible.len() {
        0 => None,
        1 => Some(eligible[0]),
        _ => Some(eligible[(roll as usize) % eligible.len()]),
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

/// The sleep/freeze stages of AtkCanceller_UnableToUseMove. A thaw-hit
/// move keeps FREEZE here and clears it only at the late CANCELLER_THAW.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrimaryNotice { None, Asleep, WokeUp, UproarWake, Frozen, Defrosted }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrimaryGate {
    pub status: crate::StatusCondition,
    pub notice: PrimaryNotice,
    pub blocked: bool,
}

pub fn primary_action_gate(status: crate::StatusCondition, ability: Option<&str>,
    move_name: &str, thaw_hit: bool, uproar: bool,
    mut random: impl FnMut(u32) -> u32) -> PrimaryGate {
    use crate::StatusCondition::*;
    use PrimaryNotice as N;
    match status {
        Sleep(n) => {
            if uproar && ability != Some("SOUNDPROOF") {
                return PrimaryGate { status: None, notice: N::UproarWake, blocked: false };
            }
            match sleep_tick_ability(ability, n) {
                std::option::Option::None => PrimaryGate { status: None, notice: N::WokeUp, blocked: false },
                Some(left) => {
                    let allowed = matches!(move_name, "SNORE" | "SLEEP_TALK");
                    PrimaryGate { status: Sleep(left), notice: if allowed { N::None } else { N::Asleep }, blocked: !allowed }
                }
            }
        },
        Freeze => {
            if random(5) == 0 { PrimaryGate { status: None, notice: N::Defrosted, blocked: false } }
            else { PrimaryGate { status: Freeze, notice: if thaw_hit { N::None } else { N::Frozen }, blocked: !thaw_hit } }
        },
        _ => PrimaryGate { status, notice: N::None, blocked: false },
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

    #[test]
    fn entry_weather_and_suppression() {
        assert_eq!(entry_weather(Some("DRIZZLE")), 1);
        assert_eq!(entry_weather(Some("SAND_STREAM")), 3);
        assert_eq!(entry_weather(Some("DROUGHT")), 2);
        assert_eq!(entry_weather(Some("INTIMIDATE")), 0);
        assert_eq!(entry_weather(None), 0);
        assert!(suppresses_weather(Some("CLOUD_NINE")));
        assert!(suppresses_weather(Some("AIR_LOCK")));
        assert!(!suppresses_weather(Some("DRIZZLE")));
        // RAIN_DISH only heals in rain (the caller gates on WEATHER_HAS_EFFECT).
        assert_eq!(rain_dish_heal(Some("RAIN_DISH"), 1, 160), 10);
        assert_eq!(rain_dish_heal(Some("RAIN_DISH"), 1, 4), 1);
        assert_eq!(rain_dish_heal(Some("RAIN_DISH"), 2, 160), 0);
        assert_eq!(rain_dish_heal(None, 1, 160), 0);
    }

    #[test]
    fn drain_and_phaseout_guards() {
        assert!(liquid_ooze(Some("LIQUID_OOZE")));
        assert!(!liquid_ooze(Some("STICKY_HOLD")));
        assert!(suction_cups(Some("SUCTION_CUPS")));
        assert!(!suction_cups(None));
        assert!(oblivious(Some("OBLIVIOUS")));
        assert!(!oblivious(Some("CUTE_CHARM")));
    }

    #[test]
    fn flash_fire_and_color_change() {
        assert_eq!(flash_fire_percent(true, "TYPE_FIRE"), 150);
        assert_eq!(flash_fire_percent(true, "TYPE_WATER"), 100);
        assert_eq!(flash_fire_percent(false, "TYPE_FIRE"), 100);
        // COLOR_CHANGE retypes on a damaging hit; not on a status move, not
        // when the type already matches.
        assert!(color_changes_to(Some("COLOR_CHANGE"), 60, 5, &[0]));
        assert!(!color_changes_to(Some("COLOR_CHANGE"), 0, 5, &[0]));
        assert!(!color_changes_to(Some("COLOR_CHANGE"), 60, 5, &[5]));
        assert!(!color_changes_to(None, 60, 5, &[0]));
    }

    #[test]
    fn pressure_scope_and_cost() {
        assert_eq!(pressure_scope(0), PressureScope::Target);
        assert_eq!(pressure_scope(1 << 2), PressureScope::Target);
        assert_eq!(pressure_scope(1 << 3), PressureScope::OtherSide);
        assert_eq!(pressure_scope(1 << 6), PressureScope::OtherSide);
        assert_eq!(pressure_scope(1 << 5), PressureScope::Field);
        let pressure = Some("PRESSURE");
        let plain = Some("INTIMIDATE");
        assert_eq!(pressure_pp_cost(&[]), 1);
        assert_eq!(pressure_pp_cost(&[pressure]), 2);
        assert_eq!(pressure_pp_cost(&[pressure, pressure]), 3);
        assert_eq!(pressure_pp_cost(&[pressure, plain, None]), 2);
    }

    #[test]
    fn trace_picks_a_living_opponent() {
        assert_eq!(trace_pick(&[], 0), None);
        assert_eq!(trace_pick(&[None], 0), None);
        assert_eq!(trace_pick(&[Some("")], 7), None);
        assert_eq!(trace_pick(&[Some("NONE")], 7), None);
        assert_eq!(trace_pick(&[Some("LEVITATE")], 3), Some(0));
        // Two eligible foes: the roll decides, dead/empty slots are skipped.
        assert_eq!(trace_pick(&[Some("LEVITATE"), Some("DAMP")], 0), Some(0));
        assert_eq!(trace_pick(&[Some("LEVITATE"), Some("DAMP")], 1), Some(1));
        assert_eq!(trace_pick(&[None, Some("DAMP")], 0), Some(1));
        assert_eq!(trace_pick(&[Some("DAMP"), Some("LEVITATE")], 3), Some(1));
    }
    #[test]
    fn primary_sleep_advances_allowed_moves_and_wakes_before_action() {
        use crate::StatusCondition as S; use PrimaryNotice as N;
        for name in ["SNORE", "SLEEP_TALK"] {
            let gate = primary_action_gate(S::Sleep(2), None, name, false, false, |_| panic!("sleep uses no RNG"));
            assert_eq!(gate, PrimaryGate { status: S::Sleep(1), notice: N::None, blocked: false });
            let gate = primary_action_gate(S::Sleep(1), None, name, false, false, |_| panic!());
            assert_eq!(gate, PrimaryGate { status: S::None, notice: N::WokeUp, blocked: false });
        }
        let gate = primary_action_gate(S::Sleep(2), Some("EARLY_BIRD"), "TACKLE", false, false, |_| panic!());
        assert_eq!(gate.status, S::None); assert!(!gate.blocked);
        let gate = primary_action_gate(S::Sleep(3), Some("EARLY_BIRD"), "TACKLE", false, false, |_| panic!());
        assert_eq!(gate.status, S::Sleep(1)); assert!(gate.blocked);
    }

    #[test]
    fn primary_uproar_wakes_except_soundproof() {
        use crate::StatusCondition as S; use PrimaryNotice as N;
        let gate = primary_action_gate(S::Sleep(3), None, "TACKLE", false, true, |_| panic!());
        assert_eq!(gate, PrimaryGate { status: S::None, notice: N::UproarWake, blocked: false });
        let gate = primary_action_gate(S::Sleep(3), Some("SOUNDPROOF"), "TACKLE", false, true, |_| panic!());
        assert_eq!(gate, PrimaryGate { status: S::Sleep(2), notice: N::Asleep, blocked: true });
    }

    #[test]
    fn primary_freeze_draws_even_for_thaw_hit_and_defers_self_thaw() {
        use crate::StatusCondition as S; use PrimaryNotice as N;
        for thaw in [false, true] {
            for roll in 0..5 {
                let mut calls = 0;
                let gate = primary_action_gate(S::Freeze, None, "FLAME_WHEEL", thaw, false, |bound| {
                    assert_eq!(bound, 5); calls += 1; roll
                });
                assert_eq!(calls, 1);
                assert_eq!(gate.status, if roll == 0 { S::None } else { S::Freeze });
                assert_eq!(gate.blocked, roll != 0 && !thaw);
                assert_eq!(gate.notice, if roll == 0 { N::Defrosted } else if thaw { N::None } else { N::Frozen });
            }
        }
    }

}
