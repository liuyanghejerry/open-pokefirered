//! SetMoveEffect's major-status command and its native presentation handoff.
use super::{native_action, Battle, Pokedex, StatusCondition, Step};

pub(super) const STATUS_ABILITY_EFFECT: u32 = 1 << 13;
pub(super) const SYNCHRONIZE_PENDING: u32 = 1 << 14;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(super) enum Effect {
    Sleep = 1,
    Poison = 2,
    Burn = 3,
    Freeze = 4,
    Paralysis = 5,
    Toxic = 6,
    TriAttack = 9,
}

impl Effect {
    pub(super) fn from_byte(byte: u8) -> Option<Self> {
        Some(match byte {
            1 => Self::Sleep,
            2 => Self::Poison,
            3 => Self::Burn,
            4 => Self::Freeze,
            5 => Self::Paralysis,
            6 => Self::Toxic,
            9 => Self::TriAttack,
            _ => return None,
        })
    }

    pub(super) fn from_status(status: StatusCondition, toxic: bool) -> Option<Self> {
        Some(match status {
            StatusCondition::Sleep(_) => Self::Sleep,
            StatusCondition::Poison if toxic => Self::Toxic,
            StatusCondition::Poison => Self::Poison,
            StatusCondition::Burn => Self::Burn,
            StatusCondition::Freeze => Self::Freeze,
            StatusCondition::Paralysis => Self::Paralysis,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug)]
pub(super) struct Change {
    pub id: u8,
    pub printer: u8,
    pub make_visible: bool,
    pub status: Option<StatusCondition>,
    pub old_icon: Option<StatusCondition>,
    pub string_id: Option<u16>,
    pub caption: String,
    pub scroll: Option<String>,
}

impl Battle {
    /// Only successful poison/burn/paralysis commands arm Synchronize.
    pub(super) fn record_single_status_effect(&mut self, status: StatusCondition, toxic: bool) {
        let Some(effect) = Effect::from_status(status, toxic) else {
            return;
        };
        if matches!(
            effect,
            Effect::Poison | Effect::Burn | Effect::Paralysis | Effect::Toxic
        ) {
            self.single_move_registers.synchronize_effect = effect as u8;
            self.native_move_marker |= SYNCHRONIZE_PENDING;
        }
    }

    /// SetMoveEffect, primary-status branch plus Tri Attack's recursive case.
    /// The chance command has already run; rejection never refunds that draw.
    pub(super) fn apply_single_major_status(
        &mut self,
        effect: Effect,
        primary: bool,
        certain: bool,
        affects_user: bool,
        had_substitute: bool,
    ) -> Change {
        let actor = self.single_action_owner.native_attacker();
        let target = self.single_move_registers.target;
        let id = if affects_user { actor } else { target };
        let source = if affects_user { target } else { actor };
        let name = |id| {
            if id == 0 {
                self.player.display_name().to_string()
            } else {
                self.foe_name()
            }
        };
        let ability = |id| {
            if id == 0 {
                self.player.ability.as_deref()
            } else {
                self.enemy.ability.as_deref()
            }
            .unwrap_or("NONE")
            .replace('_', " ")
        };
        let mut change = Change {
            id: id as u8,
            printer: actor as u8,
            make_visible: false,
            status: None,
            old_icon: None,
            string_id: None,
            caption: String::new(),
            scroll: None,
        };
        let (mon, existing, toxic, sub, safeguard) = if id == 0 {
            (
                &self.player,
                self.player_status,
                self.player_toxic_turns,
                self.player_sub,
                self.player_safeguard,
            )
        } else {
            (
                &self.enemy,
                self.enemy_status,
                self.enemy_toxic_turns,
                self.enemy_sub,
                self.enemy_safeguard,
            )
        };
        let ability_effect = self.native_move_marker & STATUS_ABILITY_EFFECT != 0;
        if self.pokedude.is_some() && id == 1 && effect != Effect::Sleep
            || !primary && !ability_effect && mon.ability.as_deref() == Some("SHIELD_DUST")
            || !primary && !ability_effect && effect != Effect::TriAttack && safeguard != 0
            || mon.hp == 0
            || !affects_user && (sub != 0 || had_substitute)
        {
            return change;
        }

        if effect == Effect::TriAttack {
            // Effect 9 is outside Safeguard's range. Status1 is checked before
            // the selection draw; its recursive command is never Certain.
            if !existing.is_none() || toxic != 0 {
                return change;
            }
            let chosen = Effect::from_byte(self.rng.next(3) as u8 + 3).unwrap();
            return self.apply_single_major_status(chosen, false, false, false, had_substitute);
        }

        let prevention = match effect {
            Effect::Poison | Effect::Toxic => Some(("IMMUNITY", 201, "poisoning")),
            Effect::Burn => Some(("WATER_VEIL", 305, "burns")),
            Effect::Paralysis => Some(("LIMBER", 199, "paralysis")),
            _ => None,
        };
        if let Some((guard, string_id, problem)) = prevention
            .filter(|(guard, _, _)| mon.ability.as_deref() == Some(*guard) && (primary || certain))
        {
            if ability_effect {
                change.string_id = Some(355);
                change.caption = format!(
                    "{}'s {}\nprevents {}'s",
                    name(actor),
                    ability(actor),
                    name(target)
                );
                change.scroll = Some(format!("{} from working!", ability(target)));
            } else {
                change.string_id = Some(string_id);
                // Poison/paralysis strings use DEF_ABILITY, even AFFECTS_USER.
                let owner = if effect == Effect::Burn { id } else { target };
                change.caption = format!("{}'s {}\nprevents {problem}!", name(id), ability(owner));
            }
            self.native_last_used_ability = native_action::ability_id(Some(guard));
            self.native_move_marker &= !STATUS_ABILITY_EFFECT;
            return change;
        }
        let dex = Pokedex::shared();
        let typed = |kind| dex.type_id(kind).is_some_and(|t| mon.type_ids.contains(&t));
        let poison_type = typed("TYPE_POISON") || typed("TYPE_STEEL");
        let type_block = matches!(effect, Effect::Poison | Effect::Toxic) && poison_type
            || effect == Effect::Burn && typed("TYPE_FIRE");
        if type_block && ability_effect && (primary || certain) {
            change.string_id = Some(362);
            change.caption = format!(
                "{}'s {}\nhad no effect on {}!",
                name(source),
                ability(source),
                name(id)
            );
            return change; // The original type-prevention branch retains bit13.
        }
        if !existing.is_none() || toxic != 0 {
            return change;
        }
        if effect == Effect::Toxic && poison_type {
            self.native_single_move_flag(8);
            return change;
        }
        let status = match effect {
            Effect::Sleep => StatusCondition::Sleep(0),
            Effect::Poison | Effect::Toxic => StatusCondition::Poison,
            Effect::Burn => StatusCondition::Burn,
            Effect::Freeze => StatusCondition::Freeze,
            Effect::Paralysis => StatusCondition::Paralysis,
            Effect::TriAttack => unreachable!(),
        };
        if firered_data::status_immune(dex, mon.ability.as_deref(), &mon.type_ids, status)
            || effect == Effect::Sleep
                && mon.ability.as_deref() != Some("SOUNDPROOF")
                && (self.player_uproar != 0 || self.enemy_uproar != 0)
            || effect == Effect::Freeze && self.eff_weather() == 2
        {
            return change;
        }

        let (normal_id, ability_id, normal, by_ability) = match effect {
            Effect::Sleep => (
                35,
                36,
                format!("{}\nfell asleep!", name(id)),
                format!("made {} sleep!", name(id)),
            ),
            Effect::Poison => (
                40,
                41,
                format!("{}\nwas poisoned!", name(id)),
                format!("poisoned {}!", name(id)),
            ),
            Effect::Burn => (
                46,
                47,
                format!("{} was burned!", name(id)),
                format!("burned {}!", name(id)),
            ),
            Effect::Freeze => (
                49,
                50,
                format!("{} was\nfrozen solid!", name(id)),
                format!("froze {} solid!", name(id)),
            ),
            Effect::Paralysis => (
                55,
                56,
                format!("{} is paralyzed!\nIt may be unable to move!", name(id)),
                format!("paralyzed {}!", name(id)),
            ),
            Effect::Toxic => (
                44,
                44,
                format!("{} is badly\npoisoned!", name(id)),
                String::new(),
            ),
            Effect::TriAttack => unreachable!(),
        };
        change.string_id = Some(if ability_effect {
            ability_id
        } else {
            normal_id
        });
        change.caption = if ability_effect && effect != Effect::Toxic {
            format!("{}'s {}\n{by_ability}", name(source), ability(source))
        } else {
            normal
        };
        if ability_effect && effect == Effect::Paralysis {
            change.scroll = Some("It may be unable to move!".into());
        }
        let status = if matches!(effect, Effect::Sleep | Effect::Freeze) {
            self.cancel_multi_turn(id == 0);
            if effect == Effect::Sleep {
                StatusCondition::Sleep(firered_data::roll_sleep_duration(self.rng.next(4)))
            } else {
                status
            }
        } else {
            status
        };
        change.status = Some(status);
        change.old_icon = Some(existing);
        if id == 0 {
            self.player_status = status;
            self.player.status = Some(status);
            self.player_toxic_turns = u8::from(effect == Effect::Toxic);
        } else {
            self.enemy_status = status;
            self.enemy.status = Some(status);
            self.enemy_toxic_turns = u8::from(effect == Effect::Toxic);
        }
        self.native_move_marker &= !STATUS_ABILITY_EFFECT;
        self.record_single_status_effect(status, effect == Effect::Toxic);
        change
    }

    pub(super) fn single_status_planned(&mut self, change: Change, steps: &mut Vec<Step>) {
        if change.id == 0 && change.status.is_some() {
            self.party[0].status = self.player.status;
        }
        if change.string_id.is_some() {
            let mut caption = change.caption;
            if let Some(scroll) = change.scroll {
                caption.push('\n');
                caption.push_str(&scroll);
            }
            steps.push(Step::ShowText(caption));
        }
    }
}

#[cfg(test)]
mod tests;
