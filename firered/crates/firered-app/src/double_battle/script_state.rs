//! Battle-script registers outlive an individual move script. End/end2
//! return before GiveExp and HandleFaintedMon; ActionFinished clears the
//! per-action subset only after those children have returned.
use super::{battler_at, DoubleBattle};

#[derive(Clone, Copy, Default, Debug)]
pub(super) struct SpecialStatus {
    pub first_damage: u16,
    pub physical_damage: u16,
    pub special_damage: u16,
    pub restored_sprite: bool,
}

#[derive(Default, Debug)]
pub(super) struct Registers {
    pub printed: bool,
    pub obeyed: bool,
    pub swap: bool,
    pub fainted: u8,
    pub result: u8,
    pub dynamic_type: Option<u8>,
    pub damage: i32,
    pub special: [SpecialStatus; 4],
}

impl DoubleBattle {
    pub(super) fn clear_native_action_registers(&mut self) {
        self.script_registers.printed = false;
        self.script_registers.obeyed = false;
        self.script_registers.result = 0;
        self.script_registers.dynamic_type = None;
        self.script_registers.damage = 0;
        self.script_registers.special = [SpecialStatus::default(); 4];
        // FAINTED and SWAP_ATTACKER_TARGET are not in ActionFinished's mask.
    }

    pub(super) fn native_damage_commit(
        &mut self,
        target: usize,
        packet: u16,
        dealt: u16,
        body_physical: Option<bool>,
    ) {
        self.script_registers.damage = i32::from(packet);
        let bank = &mut self.script_registers.special[target];
        if bank.first_damage == 0 {
            bank.first_damage = dealt;
        }
        match body_physical {
            Some(true) => bank.physical_damage = dealt,
            Some(false) => bank.special_damage = dealt,
            None => {} // A substitute supplies first damage, not body damage.
        }
    }

    pub(super) fn native_passive_hp_packet(&mut self, damage: i32) {
        self.script_registers.damage = damage;
    }

    /// Full MOVEEND restores the attacker before UPDATE_LAST_MOVES. This
    /// flag survives another HandleFaintedMon script in the same action.
    pub(super) fn native_moveend_visible(&mut self, actor: usize, result: u8) {
        let (side, slot) = battler_at(actor);
        if result & 0x29 != 0 || self.battler(side, slot).semi_move().is_none() {
            self.script_registers.special[actor].restored_sprite = true;
        }
    }

    pub(crate) fn script_registers_debug(&self) -> serde_json::Value {
        let r = &self.script_registers;
        serde_json::json!({"printed":r.printed,"obeyed":r.obeyed,"swap":r.swap,
            "fainted":r.fainted,"result":r.result,"dynamic_type":r.dynamic_type,"damage":r.damage,
            "special":r.special.iter().map(|s|serde_json::json!({"first_damage":s.first_damage,
                "physical":s.physical_damage,"special":s.special_damage,"restored":s.restored_sprite})).collect::<Vec<_>>()})
    }
}
