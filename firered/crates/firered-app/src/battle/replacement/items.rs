//! Held-item subroutine: bank/status response, existing animation owner,
//! native printer + waitmessage64, icon response, removeitem, then rescan.
use super::{Battle, Command, Phase as ReplacementPhase, Reason, Replacement, Step};
use crate::battle::move_end::HeldPayload;

#[derive(Default)]
pub(super) struct Script {
    phase: Phase,
    wait: u8,
}

#[derive(Default, Debug)]
enum Phase {
    #[default]
    Scan,
    DataReturn,
    Caption,
    Wait,
    Icon,
    Remove,
    HealthBar,
    DataHp,
    Return,
}

impl Script {
    pub(super) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"phase":format!("{:?}",self.phase),"wait":self.wait})
    }
}

impl Battle {
    pub(super) fn tick_single_held_item(&mut self, r: &mut Replacement) {
        let mut script = std::mem::take(&mut r.items);
        match script.phase {
            Phase::Scan if r.reason == Reason::HeldItemReturn => script.phase = Phase::Caption,
            Phase::Scan => {
                assert!(self.single_replacement.held.is_none());
                let effect = if r.reason == Reason::AttackerItem {
                    self.prepare_single_replacement_attacker_item()
                } else {
                    self.next_single_held_restore()
                };
                if let Some(effect) = effect {
                    if effect.write_status {
                        self.emit_single_replacement_at(r, effect.id, Command::Status);
                    }
                    self.single_replacement.held = Some(effect);
                    script.phase = Phase::DataReturn;
                } else {
                    r.phase = ReplacementPhase::Done;
                }
            }
            Phase::DataReturn => r.phase = ReplacementPhase::Done,
            Phase::Caption => {
                let effect = self.single_replacement.held.as_ref().unwrap();
                let id = effect.id;
                self.put_native_message(effect.string_id, effect.caption.clone(), &[]);
                self.emit_single_replacement_at(r, id, Command::Text);
                script.phase = Phase::Wait;
            }
            Phase::Wait => {
                script.wait += 1;
                if script.wait == 64 {
                    script.phase = match self.single_replacement.held.as_ref().unwrap().payload {
                        HeldPayload::Restore => Phase::Icon,
                        HeldPayload::Heal { .. } => Phase::HealthBar,
                    };
                }
            }
            Phase::Icon => {
                let effect = self.single_replacement.held.as_ref().unwrap();
                if effect.update_icon {
                    self.emit_single_replacement_at(r, effect.id, Command::StatusIcon);
                }
                script.phase = Phase::Remove;
            }
            Phase::Remove => {
                let effect = self.single_replacement.held.as_mut().unwrap();
                effect.old_icon = None;
                let id = effect.id;
                self.remove_single_held_restore(id);
                self.emit_single_replacement_at(r, id, Command::HeldItem);
                script.phase = Phase::Return;
            }
            Phase::HealthBar => {
                let effect = self.single_replacement.held.as_ref().unwrap();
                let HeldPayload::Heal { damage } = effect.payload else {
                    unreachable!()
                };
                self.emit_single_replacement_at(
                    r,
                    effect.id,
                    Command::HealthBar(damage.clamp(-10000, 10000) as i16),
                );
                script.phase = Phase::DataHp;
            }
            Phase::DataHp => {
                let id = self.commit_single_held_healing();
                self.emit_single_replacement_at(r, id, Command::Hp);
                script.phase = Phase::Return;
            }
            Phase::Return => {
                self.single_replacement.held = None;
                r.phase = ReplacementPhase::Done;
            }
        }
        r.items = script;
    }

    pub(in crate::battle) fn commit_single_held_healing(&mut self) -> u8 {
        let effect = self.single_replacement.held.as_ref().unwrap();
        let HeldPayload::Heal { damage } = effect.payload else {
            unreachable!()
        };
        let id = effect.id;
        let mon = if id == 0 {
            &mut self.player
        } else {
            &mut self.enemy
        };
        // ItemHealHP_Ret sets IGNORE_SUBSTITUTE; it does not consume the
        // bell or write any SpecialStatus damage bank during this heal.
        mon.hp = (i32::from(mon.hp) - damage).min(i32::from(mon.max_hp)) as u16;
        self.hp_show[usize::from(id)] = None;
        self.hp_hold_recoil[usize::from(id)] = false;
        self.strike_hp_target[usize::from(id)] = None;
        id
    }

    /// With animations disabled, Cmd_playanimation calls Pausex20 before
    /// testing semi-invulnerability/substitute. Otherwise the normal shared
    /// animation controller owns its tasks and real completion callback.
    pub(in crate::battle) fn single_held_item_animation(&mut self, steps: &mut Vec<Step>) -> bool {
        let effect = self.single_replacement.held.as_mut().unwrap();
        if !self.anim_on {
            effect.pause = effect.pause.saturating_sub(1);
            return effect.pause != 0;
        }
        let player = effect.id == 0;
        if crate::battle::semi_target_move(self, !player).is_none() {
            steps.push(Step::PlayLabelAnim {
                label: "General_HeldItemEffect",
                attacker_is_player: player,
                target_is_player: player,
                controller_behind_substitute: if player {
                    self.player_sub != 0
                } else {
                    self.enemy_sub != 0
                },
            });
        }
        false
    }

    pub(in crate::battle) fn single_held_icon(
        &self,
        player: bool,
    ) -> Option<firered_data::StatusCondition> {
        self.single_replacement
            .held
            .as_ref()
            .filter(|effect| effect.id == u8::from(!player))
            .and_then(|effect| effect.old_icon)
    }
}
