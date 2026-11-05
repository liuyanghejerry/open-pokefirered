//! Single Roar/Whirlwind: physical party selection and the recall handoff.
use super::{native_party, Battle, BattleOutcome, Step};
use firered_data::{battle::forced_switch as rule, Pokedex, StatusCondition};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Selection {
    Wild,
    Reserve { offset: usize, physical: u8 },
}

impl Battle {
    pub(super) fn select_single_forced_switch(
        &mut self,
        dex: &Pokedex,
        player: bool,
    ) -> Option<Selection> {
        let (attacker, target, active) = if player {
            (&self.enemy, &self.player, self.origin[0] as u8)
        } else {
            (&self.player, &self.enemy, self.enemy_slot)
        };
        let rows = if player {
            native_party::player(&self.player, &self.party, &self.origin)
        } else {
            native_party::enemy(
                &self.enemy,
                self.enemy_slot,
                &self.enemy_queue,
                &self.enemy_queue_slots,
                &self.enemy_retired,
            )
        };
        let usable = std::array::from_fn(|i| {
            rows.get(i).is_some_and(|mon| {
                mon.hp != 0
                    && !mon.is_egg
                    && dex
                        .native_species_id(&mon.species)
                        .is_some_and(|id| id != 0)
            })
        });
        let outcome = rule::select(
            attacker.level,
            target.level,
            self.is_trainer.then_some(rule::Party {
                usable: &usable,
                active: &[active],
            }),
            || self.rng.next(65536) as u16,
        );
        let selected = match outcome {
            rule::Outcome::Failed => return None,
            rule::Outcome::Wild => Selection::Wild,
            rule::Outcome::Party(physical) => {
                let offset = if player {
                    self.origin
                        .iter()
                        .position(|&id| id == usize::from(physical))
                } else {
                    self.enemy_queue_slots.iter().position(|&id| id == physical)
                }
                .expect("chosen physical reserve belongs to target party");
                Selection::Reserve { offset, physical }
            }
        };
        // TryDoForceSwitchOut records the old physical identity before animation.
        if let Some(native) = &mut self.native_sendout {
            native.owner.state.buffer_party_indexes[usize::from(!player)] = active;
        }
        Some(selected)
    }

    pub(super) fn forced_switch_picture_offscreen(&self, player: bool) -> bool {
        self.single_replacement.forced_offscreen == Some(usize::from(!player))
    }

    pub(super) fn single_dragged_caption(&self, player: bool) -> String {
        let name = if player {
            self.player.display_name().to_owned()
        } else {
            self.foe_name()
        };
        format!("{name} was\ndragged out!")
    }

    /// Compatibility callers share selection and installation. Game uses the
    /// actual return/data/send-out controllers in replacement.rs instead.
    pub(super) fn complete_single_forced_switch(
        &mut self,
        player: bool,
        selection: Selection,
    ) -> Vec<Step> {
        let mon = if player {
            &mut self.player
        } else {
            &mut self.enemy
        };
        if mon.ability.as_deref() == Some("NATURAL_CURE") {
            mon.status = None;
            if player {
                self.player_status = StatusCondition::None;
                self.party[0].status = None;
            } else {
                self.enemy_status = StatusCondition::None;
            }
        }
        let Selection::Reserve { offset, .. } = selection else {
            return vec![Step::End(BattleOutcome::PlayerTeleported)];
        };
        if player {
            self.install_player_switch_packet(offset, self.party[offset].clone(), false);
        } else {
            self.install_enemy_from_queue(offset, true);
            self.switch_in_clear(false, false);
            self.enemy_display = None;
        }
        vec![
            Step::NativeText {
                string_id: 340,
                text: self.single_dragged_caption(player),
                suffix: vec![0xfb],
            },
            Step::SingleReplacementEntry { player },
        ]
    }
}

#[cfg(test)]
mod tests;
