//! Script registers outlive a MoveEnd pass and its selected-action ticket.
//! Switch/item case 15 must read these, never reconstruct an opponent move.
use super::{native_action, Battle, Pokedex};

#[derive(Debug, Default)]
pub(in crate::battle) struct Registers {
    pub(in crate::battle) chosen: Option<String>,
    pub(in crate::battle) target: usize,
    pub(in crate::battle) result: u8,
    pub(in crate::battle) fainted: u8,
    pub(in crate::battle) damage: i32,
    pub(in crate::battle) dynamic_type: u8,
    pub(in crate::battle) synchronize_effect: u8,
    pub(in crate::battle) special: [SpecialStatus; 2],
}

/// The damage fields are s32 in the original SpecialStatus. They survive
/// switch-in/faint clearing; only ActionFinished clears all banks together.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::battle) struct SpecialStatus {
    pub(in crate::battle) first_damage: i32,
    pub(in crate::battle) physical_damage: i32,
    pub(in crate::battle) special_damage: i32,
    pub(in crate::battle) physical_source: u8,
    pub(in crate::battle) special_source: u8,
    pub(in crate::battle) restored_sprite: bool,
}

// HandleAction_{NothingIsFainted,ActionFinished}, original battle_main.c.
const ACTION_MARKER_CLEAR: u32 = (1 << 4)
    | (1 << 6)
    | (1 << 8)
    | (1 << 10)
    | (1 << 11)
    | (1 << 13)
    | (1 << 14)
    | (1 << 16)
    | (1 << 17)
    | (1 << 18)
    | (1 << 20)
    | (1 << 25)
    | (1 << 26)
    | (1 << 27);

impl Battle {
    pub(in crate::battle) fn clear_single_action_registers(&mut self) {
        self.single_move_registers.result = 0;
        self.single_move_registers.damage = 0;
        self.single_move_registers.dynamic_type = 0;
        self.single_move_registers.special = Default::default();
    }

    /// Cmd_datahpupdate's non-passive damage branch. A substitute records
    /// first damage but never a body bucket; overkill remains in Damage,
    /// while all SpecialStatus damage fields receive actual HP loss.
    pub(in crate::battle) fn single_damage_record(
        &mut self,
        target: usize,
        packet: u16,
        dealt: u16,
        body_physical: Option<bool>,
    ) {
        self.single_move_registers.damage = i32::from(packet);
        let bank = &mut self.single_move_registers.special[target];
        if bank.first_damage == 0 {
            bank.first_damage = i32::from(dealt);
        }
        match body_physical {
            Some(true) => {
                bank.physical_damage = i32::from(dealt);
                bank.physical_source = (target ^ 1) as u8;
            }
            Some(false) => {
                bank.special_damage = i32::from(dealt);
                bank.special_source = (target ^ 1) as u8;
            }
            None => {}
        }
    }

    /// Passive HP scripts overwrite the packet, never SpecialStatus damage.
    pub(in crate::battle) fn single_passive_hp_packet(&mut self, packet: i32) {
        self.single_move_registers.damage = packet;
    }

    pub(in crate::battle) fn single_strike_data_record(
        &mut self,
        player: bool,
        damage: u16,
        before_hp: u16,
        before_sub: u16,
        physical: bool,
    ) {
        let target = usize::from(player);
        let (hp, sub) = if player {
            (self.enemy.hp, self.enemy_sub)
        } else {
            (self.player.hp, self.player_sub)
        };
        let (packet, dealt, body) = if before_sub != 0 {
            (damage, before_sub.saturating_sub(sub), None)
        } else {
            // adjustnormaldamage clamps survival before datahpupdate, but
            // lethal damage without Endure/False Swipe/Band keeps overkill.
            let packet = if hp == 1 {
                damage.min(before_hp.saturating_sub(1))
            } else {
                damage
            };
            (packet, before_hp.saturating_sub(hp), Some(physical))
        };
        self.single_damage_record(target, packet, dealt, body);
    }

    pub(in crate::battle) fn clear_single_action_markers(&mut self) {
        self.native_move_marker &= !ACTION_MARKER_CLEAR;
    }

    pub(in crate::battle) fn native_single_mirror_move_end(&mut self) {
        let a = self.single_action_owner.native_attacker();
        let regs = &self.single_move_registers;
        let t = regs.target;
        let Some(chosen) = regs.chosen.as_deref() else {
            return;
        };
        let affected = self
            .studio_moves
            .get(chosen)
            .map(|(m, _)| m)
            .or_else(|| Pokedex::shared().move_(chosen))
            .is_some_and(|mv| mv.mirror_move);
        if self.native_single_live_absent(a)
            || self.native_single_selected_absent(a)
            || self.native_move_marker & native_action::OBEYS == 0
            || a == t
            || regs.fainted & (1 << t) != 0
            || regs.result & 0x29 != 0
            || !affected
        {
            return;
        }
        self.single_history.mirror.last[t] = Some(chosen.into());
        self.single_history.mirror.from[t][a] = Some(chosen.into());
    }
}
