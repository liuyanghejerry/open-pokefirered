//! ON_DAMAGE admits one child per hit. The child owns controller waits;
//! admission reads native damage banks, not a second HP/substitute heuristic.
use super::super::*;
use firered_data::abilities::contact::{reaction, Input, Reaction};

#[derive(Clone)]
pub(in crate::battle) struct Contact {
    pub(in crate::battle) actor: u8,
    pub(in crate::battle) target: u8,
    pub(in crate::battle) reaction: Reaction,
    pub(in crate::battle) caption: String,
    pub(in crate::battle) string_id: u16,
}

impl Battle {
    pub(in crate::battle) fn queue_single_contact(
        &mut self,
        hit: &SinglePreparedDamage,
        steps: &mut Vec<Step>,
    ) -> bool {
        let pass = self.single_move_end.as_mut().expect("hit's MoveEnd pass");
        if pass.contact_done {
            return false;
        }
        pass.contact_done = true;
        if self.safari {
            return false;
        }
        let actor = self.single_action_owner.native_attacker();
        let target = self.single_move_registers.target;
        let a = if actor == 0 {
            &self.player
        } else {
            &self.enemy
        };
        let t = if target == 0 {
            &self.player
        } else {
            &self.enemy
        };
        let bank = &self.single_move_registers.special[target];
        self.native_last_used_ability = native_action::ability_id(t.ability.as_deref());
        let admitted = reaction(
            Input {
                ability: t.ability.as_deref(),
                move_name: &hit.mv_name,
                power: hit.mv.power,
                move_type: hit.mv_use.type_id,
                contact: hit.mv.makes_contact,
                result: self.single_move_registers.result,
                damaged: bank.physical_damage != 0 || bank.special_damage != 0,
                actor_hp: a.hp,
                actor_max_hp: a.max_hp,
                target_hp: t.hp,
                target_types: &t.type_ids,
                // Confusion's self-damage never enters this prepared move-hit path.
                confusion_self_damage: false,
                oblivious: a.ability.as_deref() == Some("OBLIVIOUS"),
                infatuated: if actor == 0 {
                    self.player_love != 0
                } else {
                    self.enemy_love != 0
                },
                actor_gender: a.female,
                target_gender: t.female,
            },
            |n| self.rng.next(n),
        );
        let Some(admitted) = admitted else {
            return false;
        };
        let name = |id| {
            if id == 0 {
                self.player.display_name().to_string()
            } else {
                self.foe_name()
            }
        };
        let ability = t.ability.as_deref().unwrap().replace('_', " ");
        let source = format!("{}'s {ability}", name(target));
        let (string_id, caption) = match admitted {
            Reaction::ColorChange(kind) => {
                let caption = format!(
                    "{source}\nmade it the {} type!",
                    hit.mv_use
                        .move_type
                        .strip_prefix("TYPE_")
                        .unwrap_or(&hit.mv_use.move_type)
                );
                let mon = if target == 0 {
                    &mut self.player
                } else {
                    &mut self.enemy
                };
                mon.type_ids = vec![kind, kind]; // SET_BATTLER_TYPE writes both slots.
                (198, caption)
            }
            Reaction::RoughSkin(damage) => {
                let caption = format!("{source}\nhurt {}!", name(actor));
                self.single_passive_hp_packet(i32::from(damage));
                (207, caption)
            }
            Reaction::Infatuation => {
                let caption = format!("{source}\ninfatuated {}!", name(actor));
                if actor == 0 {
                    self.player_love = 1;
                } else {
                    self.enemy_love = 1;
                }
                (310, caption)
            }
            Reaction::Status(_) => {
                self.native_move_marker |= status_effect::STATUS_ABILITY_EFFECT;
                (0, String::new())
            }
        };
        assert!(self.single_replacement.contact.is_none());
        self.single_replacement.contact = Some(Contact {
            actor: actor as u8,
            target: target as u8,
            reaction: admitted,
            caption,
            string_id,
        });
        steps.push(Step::SingleContact);
        true
    }

    pub(in crate::battle) fn start_single_contact(&mut self, steps: &mut Vec<Step>) -> bool {
        let contact = self.single_replacement.contact.as_ref().unwrap().clone();
        if let Reaction::Status(status) = contact.reaction {
            self.single_replacement.contact = None;
            let effect = status_effect::Effect::from_status(status, false).unwrap();
            let change = self.apply_single_major_status(effect, false, false, true, false);
            self.queue_single_status(change, true, steps);
            return false;
        }
        if self.start_single_replacement(contact.actor == 0, 0, replacement::Reason::Contact) {
            return true;
        }
        // Non-native compatibility scenes still share admission and writes.
        if matches!(contact.reaction, Reaction::RoughSkin(_)) {
            self.commit_single_contact_hp();
        }
        steps.push(Step::ShowText(contact.caption.clone()));
        self.finish_single_contact(steps);
        false
    }

    pub(in crate::battle) fn commit_single_contact_hp(&mut self) -> u8 {
        let contact = self.single_replacement.contact.as_ref().unwrap();
        let Reaction::RoughSkin(damage) = contact.reaction else {
            unreachable!()
        };
        let actor = contact.actor;
        let target_down = if contact.target == 0 {
            self.player.hp == 0
        } else {
            self.enemy.hp == 0
        };
        let mon = if actor == 0 {
            &mut self.player
        } else {
            &mut self.enemy
        };
        mon.hp = mon.hp.saturating_sub(damage);
        self.move_end_turn_stopped = target_down || mon.hp == 0;
        self.bide_feed(actor == 0, u32::from(damage));
        self.native_move_marker &= !((1 << 8) | (1 << 20));
        self.hp_show[usize::from(actor)] = None;
        self.hp_hold_recoil[usize::from(actor)] = false;
        self.strike_hp_target[usize::from(actor)] = None;
        actor
    }

    pub(in crate::battle) fn finish_single_contact(&mut self, steps: &mut Vec<Step>) {
        let contact = self.single_replacement.contact.take().unwrap();
        if matches!(contact.reaction, Reaction::RoughSkin(_))
            && (if contact.actor == 0 {
                self.player.hp
            } else {
                self.enemy.hp
            }) == 0
        {
            self.move_end_faints[usize::from(contact.actor)] = true;
            steps.push(Step::Faint {
                enemy_fainted: contact.actor != 0,
            });
        }
    }
}
