//! MoveEnd cases 2/5 and their primary SetMoveEffect child. The saved effect
//! and hit marker are command registers, not a guess from either Mon's status.
use super::{native_action, Battle, Step};
use crate::battle::status_effect::{Change, Effect};
pub(in crate::battle) use crate::battle::status_effect::{
    STATUS_ABILITY_EFFECT, SYNCHRONIZE_PENDING,
};

impl Battle {
    pub(in crate::battle) fn single_synchronize_available(&mut self, attacker: bool) -> bool {
        if self.safari {
            return false;
        }
        let id = if attacker {
            self.single_action_owner.native_attacker()
        } else {
            self.single_move_registers.target
        };
        let mon = if id == 0 { &self.player } else { &self.enemy };
        self.native_last_used_ability = native_action::ability_id(mon.ability.as_deref());
        mon.ability.as_deref() == Some("SYNCHRONIZE")
            && self.native_move_marker & SYNCHRONIZE_PENDING != 0
    }

    /// AbilityBattleEffects consumes bit 14 even if the primary status child
    /// later returns on HP, substitute, existing status or immunity.
    pub(in crate::battle) fn apply_single_synchronize(&mut self, attacker: bool) -> Option<Change> {
        if !self.single_synchronize_available(attacker) {
            return None;
        }
        self.native_move_marker &= !SYNCHRONIZE_PENDING;
        self.native_move_marker |= STATUS_ABILITY_EFFECT;
        let saved = &mut self.single_move_registers.synchronize_effect;
        *saved &= !0xc0;
        if *saved == 6 {
            *saved = 2;
        }
        let effect = Effect::from_byte(*saved).expect("successful status arms Synchronize");
        Some(self.apply_single_major_status(effect, true, false, !attacker, false))
    }

    /// Non-controller planning shares all acceptance rules and marker writes.
    pub(in crate::battle) fn single_synchronize_planned(
        &mut self,
        attacker: bool,
        steps: &mut Vec<Step>,
    ) {
        let Some(effect) = self.apply_single_synchronize(attacker) else {
            return;
        };
        self.single_status_planned(effect, steps);
    }
}
