//! The controller-bearing parts of the Current=NONE MoveEnd tail. Immunity,
//! held items and history retain their own existing rule/command owners.
use super::{Battle, Command, Phase, Reason, Replacement};
use firered_data::StatusCondition;

#[derive(Default)]
pub(super) struct Script {
    phase: u8,
    wait: u8,
}

impl Script {
    pub(super) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"phase":self.phase,"wait":self.wait})
    }
}

impl Battle {
    pub(super) fn tick_single_replacement_move_end(&mut self, r: &mut Replacement) {
        if r.reason == Reason::Visible {
            if r.tail.phase < 3 {
                if let Some((id, visible)) = self.single_moveend_visibility(r.tail.phase) {
                    self.emit_single_replacement_at(r, id, Command::Visible(visible));
                }
                r.tail.phase += 1;
            } else {
                r.phase = Phase::Done;
            }
            return;
        }
        let target = self.single_move_registers.target as u8;
        match r.tail.phase {
            0 => {
                if !self.single_replacement_defrost() {
                    r.phase = Phase::Done;
                    return;
                }
                self.emit_single_replacement_at(r, target, Command::Status);
            }
            1 => {
                let name = if target == 0 {
                    self.player.display_name().to_string()
                } else {
                    self.foe_name()
                };
                self.put_native_message(52, format!("{name} was\ndefrosted!"), &[]);
                self.emit_single_replacement_at(r, target, Command::Text);
            }
            2 => {
                r.tail.wait += 1;
                if r.tail.wait != 64 {
                    return;
                }
            }
            3 => self.emit_single_replacement_at(r, target, Command::StatusIcon),
            4 => {
                self.pending_defrost_icon = None;
                r.phase = Phase::Done;
            }
            _ => unreachable!(),
        }
        r.tail.phase += 1;
    }

    pub(in crate::battle) fn single_replacement_defrost(&mut self) -> bool {
        let actor = self.single_action_owner.native_attacker();
        let target = self.single_move_registers.target;
        let status = if target == 0 {
            self.player_status
        } else {
            self.enemy_status
        };
        let mon = if target == 0 {
            &mut self.player
        } else {
            &mut self.enemy
        };
        // NONE has no power/contact/spread effect, but dynamic type and
        // SpecialStatus survive switch-in and can still admit case 1.
        if actor == target
            || mon.hp == 0
            || status != StatusCondition::Freeze
            || self.single_move_registers.result & 0x29 != 0
            || self.single_move_registers.special[target].special_damage == 0
            || self.single_move_registers.dynamic_type & 0x3F != 10
        {
            return false;
        }
        mon.status = None;
        if target == 0 {
            self.player_status = StatusCondition::None;
        } else {
            self.enemy_status = StatusCondition::None;
        }
        self.pending_defrost_icon = Some(target == 0);
        true
    }

    pub(in crate::battle) fn single_moveend_actor_restored(&self, actor: usize, flags: u8) -> bool {
        flags & 0x29 != 0
            || crate::battle::semi_target_move(self, actor != 0).is_none()
            || if actor == 0 {
                self.player_couldnt_move
            } else {
                self.enemy_couldnt_move
            }
    }

    /// MOVEEND_ATTACKER_INVISIBLE / ATTACKER_VISIBLE / TARGET_VISIBLE.
    /// A controller request is issued even for HP0 or an absent/freed OBJ;
    /// the controller itself must never resurrect that sprite.
    pub(in crate::battle) fn single_moveend_visibility(&mut self, phase: u8) -> Option<(u8, bool)> {
        let actor = self.single_action_owner.native_attacker();
        let target = self.single_move_registers.target;
        let semi = crate::battle::semi_target_move(self, actor != 0).is_some();
        match phase {
            0 if semi && self.native_move_marker & (1 << 7) != 0 => Some((actor as u8, false)),
            1 if self.single_moveend_actor_restored(actor, self.single_move_registers.result) => {
                self.single_move_registers.special[actor].restored_sprite = true;
                if semi {
                    if actor == 0 {
                        self.invuln_phase = 2;
                    } else {
                        self.enemy_chargeup = None;
                    }
                }
                Some((actor as u8, true))
            }
            2 if !self.single_move_registers.special[target].restored_sprite
                && crate::battle::semi_target_move(self, target != 0).is_none() =>
            {
                Some((target as u8, true))
            }
            _ => None,
        }
    }
}
