//! AbilityBattleEffects(ON_DAMAGE). Admission uses the original damage banks,
//! not current HP differences or a new substitute check. The caller owns
//! script selection, battler writes and the controller-bearing child.
use crate::StatusCondition;

pub struct Input<'a> {
    pub ability: Option<&'a str>,
    pub move_name: &'a str,
    pub power: u8,
    pub move_type: u8,
    pub contact: bool,
    pub result: u8,
    pub damaged: bool,
    pub actor_hp: u16,
    pub actor_max_hp: u16,
    pub target_hp: u16,
    pub target_types: &'a [u8],
    pub confusion_self_damage: bool,
    pub oblivious: bool,
    pub infatuated: bool,
    pub actor_gender: Option<bool>,
    pub target_gender: Option<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reaction {
    ColorChange(u8),
    RoughSkin(u16),
    Status(StatusCondition),
    Infatuation,
}

pub fn reaction(input: Input<'_>, mut random: impl FnMut(u32) -> u32) -> Option<Reaction> {
    if input.result & 0x29 != 0 || !input.damaged {
        return None;
    }
    if input.ability == Some("COLOR_CHANGE") {
        return (input.move_name != "STRUGGLE"
            && input.power != 0
            && input.target_hp != 0
            && !input.target_types.contains(&input.move_type))
        .then_some(Reaction::ColorChange(input.move_type));
    }
    if input.actor_hp == 0 || input.confusion_self_damage || !input.contact {
        return None;
    }
    Some(match input.ability {
        Some("ROUGH_SKIN") => Reaction::RoughSkin(super::rough_skin_damage(input.actor_max_hp)),
        Some("EFFECT_SPORE") if random(10) == 0 => {
            let mut effect = random(4);
            while effect == 0 {
                effect = random(4);
            }
            Reaction::Status(match effect {
                1 => StatusCondition::Sleep(0),
                2 => StatusCondition::Poison,
                _ => StatusCondition::Paralysis,
            })
        }
        Some("POISON_POINT") if random(3) == 0 => Reaction::Status(StatusCondition::Poison),
        Some("STATIC") if random(3) == 0 => Reaction::Status(StatusCondition::Paralysis),
        Some("FLAME_BODY") if random(3) == 0 => Reaction::Status(StatusCondition::Burn),
        Some("CUTE_CHARM")
            if input.target_hp != 0
                && random(3) == 0
                && !input.oblivious
                && !input.infatuated
                && matches!((input.actor_gender,input.target_gender),(Some(a),Some(b)) if a!=b) =>
        {
            Reaction::Infatuation
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
