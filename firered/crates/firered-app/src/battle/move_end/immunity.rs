//! ABILITYEFFECT_IMMUNITY scans native IDs from zero after each child returns.
//! Its source has no HP or absent gate, and clears only the matching status.
use super::{Battle, StatusCondition, Step};

#[derive(Clone, Copy, Debug)]
enum Kind {
    Major,
    Confusion,
    Love,
}

#[derive(Clone, Copy, Debug)]
pub(in crate::battle) struct Cure {
    pub(in crate::battle) id: u8,
    kind: Kind,
    ability: &'static str,
    reason: &'static str,
}

impl Battle {
    /// Compatibility planning has no controller loop, but shares the exact
    /// cure rules and scan order with the live MoveEnd child.
    pub(in crate::battle) fn single_immunity_cures_planned(&mut self, steps: &mut Vec<Step>) {
        while let Some(cure) = self.next_single_immunity_cure() {
            self.apply_single_immunity_cure(cure);
            if cure.id == 0 {
                self.party[0].status = self.player.status;
            }
            steps.push(Step::ShowText(self.single_immunity_caption(cure)));
        }
    }

    pub(in crate::battle) fn next_single_immunity_cure(&mut self) -> Option<Cure> {
        if self.safari {
            return None;
        }
        // AbilityBattleEffects(IMMUNITY, battler=0) writes this register even
        // when a later bank is cured or the scan returns no effect.
        self.native_last_used_ability =
            super::native_action::ability_id(self.player.ability.as_deref());
        if self.ghost_concealed
            && matches!(self.player.ability.as_deref(), Some("INTIMIDATE" | "TRACE"))
        {
            return None;
        }
        for id in 0..2 {
            let (mon, status, toxic, confusion, love) = if id == 0 {
                (
                    &self.player,
                    self.player_status,
                    self.player_toxic_turns,
                    self.player_confusion,
                    self.player_love,
                )
            } else {
                (
                    &self.enemy,
                    self.enemy_status,
                    self.enemy_toxic_turns,
                    self.enemy_confusion,
                    self.enemy_love,
                )
            };
            let Some(ability) = mon.ability.as_deref() else {
                continue;
            };
            let (kind, ability, reason) = match ability {
                "IMMUNITY" if status == StatusCondition::Poison || toxic > 0 => {
                    (Kind::Major, "IMMUNITY", "poison")
                }
                "OWN_TEMPO" if confusion > 0 => (Kind::Confusion, "OWN_TEMPO", "confusion"),
                "LIMBER" if status == StatusCondition::Paralysis => {
                    (Kind::Major, "LIMBER", "paralysis")
                }
                "INSOMNIA" if matches!(status, StatusCondition::Sleep(n) if n > 0) => {
                    (Kind::Major, "INSOMNIA", "sleep")
                }
                "VITAL_SPIRIT" if matches!(status, StatusCondition::Sleep(n) if n > 0) => {
                    (Kind::Major, "VITAL_SPIRIT", "sleep")
                }
                "WATER_VEIL" if status == StatusCondition::Burn => {
                    (Kind::Major, "WATER_VEIL", "burn")
                }
                "MAGMA_ARMOR" if status == StatusCondition::Freeze => {
                    (Kind::Major, "MAGMA_ARMOR", "ice")
                }
                "OBLIVIOUS" if love > 0 => (Kind::Love, "OBLIVIOUS", "love"),
                _ => continue,
            };
            return Some(Cure {
                id,
                kind,
                ability,
                reason,
            });
        }
        None
    }

    pub(in crate::battle) fn apply_single_immunity_cure(&mut self, cure: Cure) {
        let (mon, status, toxic, confusion, love, nightmare) = if cure.id == 0 {
            (
                &mut self.player,
                &mut self.player_status,
                &mut self.player_toxic_turns,
                &mut self.player_confusion,
                &mut self.player_love,
                &mut self.player_nightmare,
            )
        } else {
            (
                &mut self.enemy,
                &mut self.enemy_status,
                &mut self.enemy_toxic_turns,
                &mut self.enemy_confusion,
                &mut self.enemy_love,
                &mut self.enemy_nightmare,
            )
        };
        match cure.kind {
            Kind::Major => {
                if matches!(cure.ability, "INSOMNIA" | "VITAL_SPIRIT") {
                    *nightmare = false;
                }
                *status = StatusCondition::None;
                *toxic = 0;
            }
            Kind::Confusion => *confusion = 0,
            Kind::Love => *love = 0,
        }
        mon.status = super::status_option(*status);
    }

    pub(in crate::battle) fn single_immunity_caption(&self, cure: Cure) -> String {
        let name = if cure.id == 0 {
            self.player.display_name().into()
        } else {
            self.foe_name()
        };
        format!(
            "{name}'s {}\ncured its {} problem!",
            cure.ability.replace('_', " "),
            cure.reason
        )
    }
}
