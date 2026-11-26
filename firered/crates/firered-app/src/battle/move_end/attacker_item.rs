//! MoveEnd case 9 reads the actual attacker and damage banks after case 7
//! installs changedItems, including when switch-in has set Current=NONE.
use super::{Activation, Battle, HeldPayload};

impl Battle {
    pub(in crate::battle) fn prepare_single_replacement_attacker_item(
        &mut self,
    ) -> Option<Activation> {
        if self.native_current_move.is_some()
            && self
                .single_move_end
                .as_ref()
                .is_some_and(|pass| pass.attacker_item_done)
        {
            return None;
        }
        let actor = self.single_action_owner.native_attacker();
        let target = self.single_move_registers.target;
        let bank = self.single_move_registers.special[target];
        if self.single_move_registers.damage == 0 || self.single_move_registers.result & 0x29 != 0 {
            return None;
        }
        let holder = if actor == 0 {
            &self.player
        } else {
            &self.enemy
        };
        let behavior = holder.held_behavior();
        if behavior == Some("KINGS_ROCK") {
            // Random precedes Current's affected flag and target HP. NONE
            // cannot flinch, but a damaged bank still consumes this draw.
            if (bank.physical_damage != 0 || bank.special_damage != 0) && self.rng.next(100) < 10 {
                let affected = self
                    .native_current_move
                    .as_deref()
                    .and_then(|name| {
                        self.studio_moves
                            .get(name)
                            .map(|(m, _)| m)
                            .or_else(|| firered_data::Pokedex::shared().move_(name))
                    })
                    .is_some_and(|mv| mv.kings_rock);
                if affected {
                    let sub = if target == 0 {
                        self.player_sub
                    } else {
                        self.enemy_sub
                    };
                    super::super::apply_flinch(self, actor == 0, sub != 0, false, &mut Vec::new());
                }
            }
            return None;
        }
        if behavior != Some("SHELL_BELL")
            || matches!(bank.first_damage, 0 | 0xFFFF)
            || actor == target
            || holder.hp == 0
            || holder.hp == holder.max_hp
        {
            return None;
        }
        let item = holder.held_item.clone().unwrap();
        let display = holder.held_display_name(
            self.studio_items
                .as_deref()
                .unwrap_or(firered_data::ItemDb::shared()),
        );
        let damage = -(bank.first_damage / 8).max(1);
        let name = if actor == 0 {
            self.player.display_name().to_string()
        } else {
            self.foe_name()
        };
        self.single_move_registers.special[target].first_damage = 0;
        self.single_passive_hp_packet(damage);
        Some(Activation {
            id: actor as u8,
            item,
            string_id: 301,
            caption: format!("{name}'s {display}\nrestored its HP a little!"),
            write_status: false,
            update_icon: false,
            old_icon: None,
            pause: 32,
            payload: HeldPayload::Heal { damage },
        })
    }
}
