//! Raw stats used by CalculateBaseDamage, before stat stages and integer division.
use super::{
    strike_effectiveness, typed_damage, BadgeBoosts, StatKind, StatStages, StatusCondition,
    TypeChart,
};
use crate::opponent_switch::{native::*, Battler};
use crate::pokedex::MoveData;
use crate::pokedex::{species_numbers::native_species_name, Mon};

#[derive(Clone, Copy, Default)]
pub struct DamageModifiers {
    /// Only the attacker's offensive and the defender's defensive badges.
    pub badges: BadgeBoosts,
    pub battle_tower: bool,
    pub plus_minus: bool,
}

pub fn complementary_ability(ability: Option<&str>) -> Option<&'static str> {
    match ability {
        Some("PLUS") => Some("MINUS"),
        Some("MINUS") => Some("PLUS"),
        _ => None,
    }
}

impl DamageModifiers {
    pub fn for_sides(
        badges: BadgeBoosts,
        player_attacks: bool,
        player_defends: bool,
        battle_tower: bool,
        plus_minus: bool,
    ) -> Self {
        Self {
            badges: BadgeBoosts {
                atk: player_attacks && badges.atk,
                sp_atk: player_attacks && badges.sp_atk,
                def: player_defends && badges.def,
                sp_def: player_defends && badges.sp_def,
            },
            battle_tower,
            plus_minus,
        }
    }

    pub fn raw_stats(
        self,
        attacker: &Mon,
        attacker_status: StatusCondition,
        defender: &Mon,
        defender_status: StatusCondition,
        type_id: u8,
    ) -> [u16; 4] {
        modified_stats(
            StatUser::new(attacker, attacker_status),
            StatUser::new(defender, defender_status),
            type_id,
            self,
        )
    }

    pub(super) fn for_pair(attacker: &Mon, defender: &Mon) -> Self {
        Self {
            plus_minus: complementary_ability(attacker.ability.as_deref())
                .is_some_and(|other| defender.ability.as_deref() == Some(other)),
            ..Self::default()
        }
    }
}

pub(crate) struct StatUser<'a> {
    species: &'a str,
    ability: u8,
    held: [u8; 2],
    stats: [u16; 4],
    status1: bool,
}

impl<'a> StatUser<'a> {
    pub(super) fn new(mon: &'a Mon, status: StatusCondition) -> Self {
        Self {
            species: &mon.species,
            ability: ability_id(mon.ability.as_deref().unwrap_or("NONE")),
            held: item_effect(mon.held_behavior().unwrap_or("NONE")),
            stats: [mon.attack, mon.defense, mon.sp_atk, mon.sp_def],
            status1: !matches!(
                status,
                StatusCondition::None | StatusCondition::Confusion(_) | StatusCondition::Sleep(0)
            ),
        }
    }
}

impl From<&Battler> for StatUser<'static> {
    fn from(b: &Battler) -> Self {
        Self {
            species: native_species_name(b.species).unwrap_or("NONE"),
            ability: b.ability,
            held: [b.hold_effect, b.hold_param],
            stats: b.stats,
            status1: b.status1 != 0,
        }
    }
}

fn scale(value: u16, percent: u32) -> u16 {
    (u32::from(value) * percent / 100) as u16
}

pub(crate) fn modified_stats(
    a: StatUser<'_>,
    d: StatUser<'_>,
    kind: u8,
    mods: DamageModifiers,
) -> [u16; 4] {
    let [mut attack, _, mut sp_atk, _] = a.stats;
    let [_, mut defense, _, mut sp_def] = d.stats;
    if matches!(a.ability, ABILITY_HUGE_POWER | ABILITY_PURE_POWER) {
        attack = attack.wrapping_mul(2);
    }
    if mods.badges.atk {
        attack = scale(attack, 110);
    }
    if mods.badges.def {
        defense = scale(defense, 110);
    }
    if mods.badges.sp_atk {
        sp_atk = scale(sp_atk, 110);
    }
    if mods.badges.sp_def {
        sp_def = scale(sp_def, 110);
    }

    if a.held[0] != 0 && HOLD_EFFECT_TO_TYPE.contains(&[a.held[0], kind]) {
        let stat = if kind < TYPE_MYSTERY {
            &mut attack
        } else {
            &mut sp_atk
        };
        *stat = scale(*stat, 100 + u32::from(a.held[1]));
    }
    match (a.held[0], a.species) {
        (HOLD_EFFECT_CHOICE_BAND, _) => attack = scale(attack, 150),
        (HOLD_EFFECT_SOUL_DEW, "LATIAS" | "LATIOS") if !mods.battle_tower => {
            sp_atk = scale(sp_atk, 150)
        }
        (HOLD_EFFECT_DEEP_SEA_TOOTH, "CLAMPERL") | (HOLD_EFFECT_LIGHT_BALL, "PIKACHU") => {
            sp_atk = sp_atk.wrapping_mul(2)
        }
        (HOLD_EFFECT_THICK_CLUB, "CUBONE" | "MAROWAK") => attack = attack.wrapping_mul(2),
        _ => {}
    }
    match (d.held[0], d.species) {
        (HOLD_EFFECT_SOUL_DEW, "LATIAS" | "LATIOS") if !mods.battle_tower => {
            sp_def = scale(sp_def, 150)
        }
        (HOLD_EFFECT_DEEP_SEA_SCALE, "CLAMPERL") => sp_def = sp_def.wrapping_mul(2),
        (HOLD_EFFECT_METAL_POWDER, "DITTO") => defense = defense.wrapping_mul(2),
        _ => {}
    }
    if d.ability == ABILITY_THICK_FAT && matches!(kind, TYPE_FIRE | TYPE_ICE) {
        sp_atk /= 2;
    }
    match a.ability {
        ABILITY_HUSTLE => attack = scale(attack, 150),
        ABILITY_PLUS | ABILITY_MINUS if mods.plus_minus => sp_atk = scale(sp_atk, 150),
        ABILITY_GUTS if a.status1 => attack = scale(attack, 150),
        _ => {}
    }
    if d.ability == ABILITY_MARVEL_SCALE && d.status1 {
        defense = scale(defense, 150);
    }
    [attack, defense, sp_atk, sp_def]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Pokedex;

    #[test]
    fn raw_stats_round_at_each_native_item_badge_and_ability_step() {
        let dex = Pokedex::load();
        let mut a = Mon::new(&dex, "RATTATA", 50, &["POUND"]);
        let mut d = a.clone();
        a.attack = 21;
        a.sp_atk = 31;
        d.defense = 23;
        d.sp_def = 37;
        let stats = |a: &Mon, d: &Mon, kind, mods| {
            modified_stats(
                StatUser::new(a, StatusCondition::None),
                StatUser::new(d, StatusCondition::Poison),
                kind,
                mods,
            )
        };
        let plain = DamageModifiers::default();
        let normal = dex.type_id("TYPE_NORMAL").unwrap();
        for ability in ["HUGE_POWER", "PURE_POWER"] {
            a.ability = Some(ability.into());
            a.held_item = Some("CHOICE_BAND".into());
            let mut mods = plain;
            mods.badges.atk = true;
            assert_eq!(stats(&a, &d, normal, mods)[0], 69);
        }
        a.ability = Some("HUSTLE".into());
        a.held_item = None;
        d.ability = Some("MARVEL_SCALE".into());
        assert_eq!(stats(&a, &d, normal, plain), [31, 34, 31, 37]);
        a.ability = None;
        d.ability = None;
        for (item, expected) in [("SEA_INCENSE", 32), ("MYSTIC_WATER", 34)] {
            a.held_item = Some(item.into());
            assert_eq!(stats(&a, &d, TYPE_WATER, plain)[2], expected);
            assert_eq!(stats(&a, &d, TYPE_FIRE, plain)[2], 31);
        }
        for (species, item, kind, index, value) in [
            ("CUBONE", "THICK_CLUB", TYPE_GROUND, 0, 42),
            ("PIKACHU", "LIGHT_BALL", TYPE_ELECTRIC, 2, 62),
            ("CLAMPERL", "DEEP_SEA_TOOTH", TYPE_WATER, 2, 62),
            ("CLAMPERL", "DEEP_SEA_SCALE", TYPE_WATER, 3, 74),
            ("DITTO", "METAL_POWDER", normal, 1, 46),
        ] {
            a.species = species.into();
            d.species = species.into();
            a.held_item = Some(item.into());
            d.held_item = Some(item.into());
            assert_eq!(stats(&a, &d, kind, plain)[index], value, "{item}");
        }
        a.species = "LATIOS".into();
        d.species = "LATIAS".into();
        a.held_item = Some("SOUL_DEW".into());
        d.held_item = Some("SOUL_DEW".into());
        d.ability = Some("THICK_FAT".into());
        assert_eq!(stats(&a, &d, TYPE_ICE, plain), [21, 23, 23, 55]);
        assert_eq!(
            stats(
                &a,
                &d,
                TYPE_ICE,
                DamageModifiers {
                    battle_tower: true,
                    ..plain
                }
            ),
            [21, 23, 15, 37]
        );
    }
}

impl DamageModifiers {
    pub fn base_damage(
        self,
        attacker: &Mon,
        attacker_stages: &StatStages,
        attacker_status: StatusCondition,
        defender: &Mon,
        defender_stages: &StatStages,
        defender_status: StatusCondition,
        mv: &MoveData,
        power: u16,
    ) -> u32 {
        let mut power = power;
        // CalculateBaseDamage modifies gBattleMovePower before the formula.
        if attacker.hp <= attacker.max_hp / 3 {
            let pinch = matches!(
                (attacker.ability.as_deref(), mv.move_type.as_str()),
                (Some("OVERGROW"), "TYPE_GRASS")
                    | (Some("BLAZE"), "TYPE_FIRE")
                    | (Some("TORRENT"), "TYPE_WATER")
                    | (Some("SWARM"), "TYPE_BUG")
            );
            if pinch {
                power = (power as u32 * 150 / 100) as u16;
            }
        }

        // Physical vs special split: Gen III physical types are
        // NORMAL/FIGHTING/FLYING/GROUND/ROCK/BUG/GHOST/POISON/STEEL.
        let physical = matches!(
            mv.move_type.as_str(),
            "TYPE_NORMAL"
                | "TYPE_FIGHTING"
                | "TYPE_FLYING"
                | "TYPE_GROUND"
                | "TYPE_ROCK"
                | "TYPE_BUG"
                | "TYPE_GHOST"
                | "TYPE_POISON"
                | "TYPE_STEEL"
        );
        let [attack, mut defense, sp_atk, sp_def] = self.raw_stats(
            attacker,
            attacker_status,
            defender,
            defender_status,
            mv.type_id,
        );
        if mv.effect == "EFFECT_EXPLOSION" {
            defense /= 2;
        }
        let (atk, def) = if physical {
            (
                attacker_stages.apply(StatKind::Attack, attack),
                defender_stages.apply(StatKind::Defense, defense),
            )
        } else {
            (
                attacker_stages.apply(StatKind::SpAtk, sp_atk),
                defender_stages.apply(StatKind::SpDef, sp_def),
            )
        };
        let (atk, def) = (u32::from(atk), u32::from(def));

        // Base damage: every intermediate step is integer division (like the C).
        let level_term = 2 * attacker.level as u32 / 5 + 2;
        let mut dmg = atk * power as u32;
        dmg *= level_term;
        // agbcc's ARM __divsi3 returns zero on a zero divisor. Very small
        // Defense with explosion/negative stages can reach that path.
        dmg = dmg.checked_div(def).unwrap_or(0);
        dmg /= 50;
        if physical
            && matches!(attacker_status, StatusCondition::Burn)
            && attacker.ability.as_deref() != Some("GUTS")
        {
            dmg /= 2;
        }
        if dmg == 0 && physical {
            dmg = 1;
        }
        dmg += 2; // the trailing +2 of CalculateBaseDamage
        dmg
    }
}

impl DamageModifiers {
    pub fn damage(
        self,
        dex: &crate::Pokedex,
        chart: &TypeChart,
        attacker: &Mon,
        attacker_stages: &StatStages,
        attacker_status: StatusCondition,
        defender: &Mon,
        defender_stages: &StatStages,
        defender_status: StatusCondition,
        mv: &MoveData,
        power: u16,
        multiplier: u32,
    ) -> (u16, u16) {
        let eff = strike_effectiveness(dex, chart, mv, defender);
        if eff == 0 {
            return (0, 0);
        }
        let base = self.base_damage(
            attacker,
            attacker_stages,
            attacker_status,
            defender,
            defender_stages,
            defender_status,
            mv,
            power,
        );
        let damage = typed_damage(dex, chart, attacker, defender, mv, base * multiplier);
        (damage.min(u32::from(u16::MAX)) as u16, eff)
    }
}
