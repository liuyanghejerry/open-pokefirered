//! NO_ACC_CALC_CHECK_LOCK_ON shared by Yawn and Roar's first check.
use super::{Battle, Present, NO_EFFECT};

impl Battle {
    pub(super) fn present_no_calc_accuracy(&mut self, p: &mut Present) -> bool {
        let tutorial =
            self.has_first_battle_tutorial() && p.context.player && self.oak_pages_shown & 2 == 0;
        if tutorial || self.is_pokedude() {
            if p.flags & NO_EFFECT != 0 {
                self.native_single_clear_incoming(p.context.target);
                return false;
            }
            return true;
        }
        let locked = if p.context.player {
            self.player_lock_enemy != 0
        } else {
            self.enemy_lock_player != 0
        };
        if locked {
            // This command advances even if attackcanceler marked Protect.
            true
        } else if crate::battle::semi_target_move(self, p.context.player).is_some() {
            // No new MISSED bit and no incoming-history clear on this jump.
            false
        } else if p.context.protected {
            p.flags |= 1;
            p.miss = Some(1);
            self.native_single_move_result(p.flags);
            self.native_single_clear_incoming(p.context.target);
            false
        } else {
            true
        }
    }
}
