//! FireRed battle_util.c IsMonDisobedient. RNG is supplied by the battle
//! stream; rejection sampling and the signed subtraction are intentional.
use crate::Mon;

#[derive(Debug, Clone, Default)]
pub struct TrainerContext {
    pub identity: Option<(u32, String)>,
    pub badge02: bool,
    pub badge04: bool,
    pub badge06: bool,
    pub badge08: bool,
    pub exempt: bool,
}

impl TrainerContext {
    /// None means unconditional obedience; Some(0) is an unflagged event mon.
    pub fn limit(&self, mon: &Mon) -> Option<u8> {
        if self.exempt { return None; }
        if matches!(mon.species.as_str(), "MEW" | "DEOXYS") && !mon.modern_fateful_encounter {
            return Some(0);
        }
        // Legacy saves and hand-built battle fixtures have no OT metadata.
        // A recorded OT always takes precedence over the historical trade bit.
        let foreign = if mon.ot_name.is_empty() {
            mon.traded
        } else if let Some((id, name)) = &self.identity {
            mon.ot_id != *id || !name.starts_with(&mon.ot_name)
        } else {
            mon.traded
        };
        if !foreign || self.badge08 { return None; }
        Some(if self.badge06 { 70 } else if self.badge04 { 50 }
            else if self.badge02 { 30 } else { 10 })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision { Obey, IgnoreAsleep, RandomMove(usize), Nap, SelfHit, Loaf(u8) }

pub struct Check<'a> {
    pub level: u8,
    pub limit: Option<u8>,
    pub move_name: &'a str,
    /// All four slots, including the selected slot, are marked when barred.
    pub forbidden: u8,
    pub asleep: bool,
    pub can_nap: bool,
}

pub fn decide(check: Check<'_>, mut random: impl FnMut(u32) -> u32) -> Decision {
    let Some(cap) = check.limit else { return Decision::Obey; };
    if check.level <= cap { return Decision::Obey; }
    let scale = check.level as u32 + cap as u32;
    if scale * random(256) >> 8 < cap as u32 { return Decision::Obey; }
    if check.asleep && matches!(check.move_name, "SNORE" | "SLEEP_TALK") {
        return Decision::IgnoreAsleep;
    }
    if scale * random(256) >> 8 < cap as u32 && check.move_name != "FOCUS_PUNCH" {
        if check.forbidden & 15 == 15 { return Decision::Loaf(random(4) as u8); }
        loop {
            let slot = random(4) as usize;
            if check.forbidden & (1 << slot) == 0 { return Decision::RandomMove(slot); }
        }
    }
    let gap = check.level as i32 - cap as i32;
    let roll = random(256) as i32;
    if roll < gap && check.can_nap { return Decision::Nap; }
    if roll - gap < gap { Decision::SelfHit } else { Decision::Loaf(random(4) as u8) }
}

pub fn loaf_message(name: &str, index: u8) -> String {
    match index & 3 {
        0 => format!("{name} is\nloafing around!"),
        1 => format!("{name} won't\nobey!"),
        2 => format!("{name} turned away!"),
        _ => format!("{name} pretended\nnot to notice!"),
    }
}

/// CalculateBaseDamage for confusion and disobedience: POUND, power 40,
/// no STAB, type effectiveness, screens or critical hit. The subsequent
/// script still calls adjustnormaldamage2; see adjust_self_hit.
pub fn self_hit_damage(mon: &Mon, stages: crate::StatStages, status: crate::StatusCondition,
    badges: crate::BadgeBoosts, current_move: &str) -> u16 {
    use crate::{StatKind, StatusCondition};
    let ability = mon.ability.as_deref();
    let item = mon.held_item.as_deref();
    let mut atk = mon.attack;
    let mut def = mon.defense;
    if matches!(ability, Some("HUGE_POWER" | "PURE_POWER")) { atk = atk.wrapping_mul(2); }
    if badges.atk { atk = (110 * atk as u32 / 100) as u16; }
    if badges.def { def = (110 * def as u32 / 100) as u16; }
    if item == Some("SILK_SCARF") { atk = (110 * atk as u32 / 100) as u16; }
    if item == Some("CHOICE_BAND") { atk = (150 * atk as u32 / 100) as u16; }
    if item == Some("METAL_POWDER") && mon.species == "DITTO" { def = def.wrapping_mul(2); }
    if item == Some("THICK_CLUB") && matches!(mon.species.as_str(), "CUBONE" | "MAROWAK") {
        atk = atk.wrapping_mul(2);
    }
    let primary = !matches!(status, StatusCondition::None | StatusCondition::Confusion(_));
    if ability == Some("HUSTLE") { atk = (150 * atk as u32 / 100) as u16; }
    if ability == Some("GUTS") && primary { atk = (150 * atk as u32 / 100) as u16; }
    if ability == Some("MARVEL_SCALE") && primary { def = (150 * def as u32 / 100) as u16; }
    // The original checks gCurrentMove here, even for a POUND override.
    if matches!(current_move, "SELF_DESTRUCT" | "EXPLOSION") { def /= 2; }
    let attack = stages.apply(StatKind::Attack, atk) as u32;
    let defense = stages.apply(StatKind::Defense, def).max(1) as u32;
    let mut damage = attack * 40 * (2 * mon.level as u32 / 5 + 2) / defense / 50;
    if status == StatusCondition::Burn && ability != Some("GUTS") { damage /= 2; }
    damage = damage.max(1);
    (damage + 2).min(u16::MAX as u32) as u16
}

/// CANCELLER_CONFUSED decrements only when this gate is reached. No coin
/// is drawn on the turn the last confusion count clears.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfusionAction { Clear, Continue, SelfHit }

pub fn tick_confusion(turns: &mut u8, mut random: impl FnMut(u32) -> u32) -> ConfusionAction {
    *turns = turns.saturating_sub(1);
    if *turns == 0 { ConfusionAction::Clear }
    else if random(2) == 0 { ConfusionAction::SelfHit }
    else { ConfusionAction::Continue }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelfHitSurvival { None, Endure, FocusBand }

/// BattleScript_DoSelfConfusionDmg's adjustnormaldamage2. It draws the
/// damage multiplier first, then FOCUS_BAND even on a nonlethal hit or
/// behind SUBSTITUTE. The doll prevents survival, but never takes this hit.
pub fn adjust_self_hit(base: u16, hp: u16, focus_band: bool, endured: bool,
    substitute: bool, mut random: impl FnMut(u32) -> u32) -> (u16, SelfHitSurvival) {
    let mut damage = (base as u32 * (100 - random(16)) / 100).max(1) as u16;
    let band = focus_band && random(100) < 10;
    let survival = if !substitute && damage >= hp && (endured || band) {
        damage = hp.saturating_sub(1);
        if endured { SelfHitSurvival::Endure } else { SelfHitSurvival::FocusBand }
    } else { SelfHitSurvival::None };
    (damage, survival)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(draws: &[u32], cap: u8, move_name: &str, forbidden: u8, nap: bool) -> Decision {
        let mut it = draws.iter();
        let result = decide(Check { level: 100, limit: Some(cap), move_name, forbidden,
            asleep: move_name == "SNORE", can_nap: nap }, |bound| {
            let n = *it.next().expect("unexpected RNG draw"); assert!(n < bound); n
        });
        assert!(it.next().is_none(), "unused draw"); result
    }
    #[test]
    fn branches_and_draw_counts() {
        assert_eq!(run(&[0], 10, "TACKLE", 1, true), Decision::Obey);
        assert_eq!(run(&[255], 10, "SNORE", 1, false), Decision::IgnoreAsleep);
        assert_eq!(run(&[255, 0, 0, 2, 3], 10, "TACKLE", 7, true), Decision::RandomMove(3));
        assert_eq!(run(&[255, 0, 2], 10, "TACKLE", 15, true), Decision::Loaf(2));
        assert_eq!(run(&[255, 255, 0], 10, "TACKLE", 1, true), Decision::Nap);
        assert_eq!(run(&[255, 255, 0], 10, "TACKLE", 1, false), Decision::SelfHit);
        assert_eq!(run(&[255, 255, 179], 10, "TACKLE", 1, true), Decision::SelfHit);
        assert_eq!(run(&[255, 255, 180, 3], 10, "TACKLE", 1, true), Decision::Loaf(3));
        assert_eq!(run(&[255, 0, 0], 10, "FOCUS_PUNCH", 1, true), Decision::Nap);
        assert_eq!(run(&[0, 0, 0], 0, "TACKLE", 1, false), Decision::SelfHit);
    }
    #[test]
    fn unconditional_and_level_cap_paths_spend_no_rng() {
        for (level, limit) in [(100, None), (10, Some(10)), (30, Some(30)), (70, Some(70))] {
            assert_eq!(decide(Check { level, limit, move_name: "TACKLE", forbidden: 15,
                asleep: false, can_nap: true }, |_| panic!("must not draw")), Decision::Obey);
        }
    }
    #[test]
    fn self_hit_uses_original_base_damage_and_modifiers() {
        use crate::{StatStages, StatusCondition, BadgeBoosts, StatKind};
        let dex = crate::Pokedex::load();
        let mut mon = Mon::new(&dex, "MEW", 100, &["POUND"]);
        mon.attack = 100; mon.defense = 100; mon.ability = None;
        let badges = BadgeBoosts::default(); let stages = StatStages::default();
        let damage = |m: &Mon, st, status, badge, mv| self_hit_damage(m, st, status, badge, mv);
        assert_eq!(damage(&mon, stages, StatusCondition::None, badges, "POUND"), 35);
        assert_eq!(damage(&mon, stages, StatusCondition::Burn, badges, "POUND"), 18);
        mon.ability = Some("GUTS".into());
        assert_eq!(damage(&mon, stages, StatusCondition::Burn, badges, "POUND"), 52);
        mon.ability = None;
        let mut up = stages; up.modify(StatKind::Attack, 2);
        assert_eq!(damage(&mon, up, StatusCondition::None, badges, "POUND"), 69);
        mon.held_item = Some("CHOICE_BAND".into());
        assert_eq!(damage(&mon, stages, StatusCondition::None, badges, "POUND"), 52);
        assert_eq!(damage(&mon, stages, StatusCondition::None, badges, "EXPLOSION"), 102);
    }
    #[test]
    fn confusion_count_and_coin_match_original_gate() {
        let mut turns = 1;
        assert_eq!(tick_confusion(&mut turns, |_| panic!("no final-turn draw")), ConfusionAction::Clear);
        assert_eq!(turns, 0);
        turns = 3;
        assert_eq!(tick_confusion(&mut turns, |n| { assert_eq!(n, 2); 0 }), ConfusionAction::SelfHit);
        assert_eq!(turns, 2);
        assert_eq!(tick_confusion(&mut turns, |_| 1), ConfusionAction::Continue);
        assert_eq!(turns, 1);
    }
    #[test]
    fn self_hit_adjustment_draw_order_and_survival() {
        let run = |draws: &[(u32, u32)], hp, band, endure, sub| {
            let mut it = draws.iter();
            let result = adjust_self_hit(35, hp, band, endure, sub, |bound| {
                let &(want, value) = it.next().expect("unexpected draw");
                assert_eq!(bound, want); value
            });
            assert!(it.next().is_none()); result
        };
        use SelfHitSurvival::*;
        assert_eq!(run(&[(16, 0)], 100, false, false, false), (35, None));
        assert_eq!(run(&[(16, 15)], 100, false, false, false), (29, None));
        assert_eq!(run(&[(16, 0), (100, 0)], 100, true, false, false), (35, None));
        assert_eq!(run(&[(16, 0), (100, 9)], 10, true, false, false), (9, FocusBand));
        assert_eq!(run(&[(16, 0), (100, 10)], 10, true, false, false), (35, None));
        assert_eq!(run(&[(16, 0), (100, 0)], 10, true, true, false), (9, Endure));
        assert_eq!(run(&[(16, 0), (100, 0)], 10, true, true, true), (35, None));
    }
    #[test]
    fn identity_badges_and_event_flags() {
        let dex = crate::Pokedex::load();
        let mut mon = Mon::new(&dex, "MEW", 100, &["POUND"]);
        let mut ctx = TrainerContext { identity: Some((123, "RED".into())), ..Default::default() };
        mon.ot_id = 123; mon.ot_name = "RED".into();
        assert_eq!(ctx.limit(&mon), Some(0));
        ctx.badge08 = true;
        assert_eq!(ctx.limit(&mon), Some(0));
        mon.modern_fateful_encounter = true;
        assert_eq!(ctx.limit(&mon), None);
        mon.ot_name = "LEAF".into(); ctx.badge08 = false;
        assert_eq!(ctx.limit(&mon), Some(10));
        ctx.badge02 = true; assert_eq!(ctx.limit(&mon), Some(30));
        ctx.badge04 = true; assert_eq!(ctx.limit(&mon), Some(50));
        ctx.badge06 = true; assert_eq!(ctx.limit(&mon), Some(70));
        ctx.badge08 = true; assert_eq!(ctx.limit(&mon), None);
        mon.ot_name = "RED".into(); mon.traded = true;
        ctx.badge08 = false; assert_eq!(ctx.limit(&mon), None, "traded back to original OT");
    }
}
