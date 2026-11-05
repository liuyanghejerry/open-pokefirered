//! SetMoveEffect and Yawn's data / statusanimation / print / wait64 / icon child.
//! Animation borrows the existing move-animation runner; the parent retains
//! its MoveEnd pass and the old status icon until updatestatusicon executes.
use super::{Battle, Command, Phase as OwnerPhase, Reason, Replacement, SfxBus, Step};
use firered_data::StatusCondition;

#[derive(Default)]
pub(super) struct Script {
    phase: Phase,
    wait: u8,
}
#[derive(Default, Debug)]
enum Phase {
    #[default]
    Data,
    Animation,
    Pause,
    Caption,
    Wait,
    Icon,
    Visible,
    Return,
}

impl Script {
    pub(super) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"phase":format!("{:?}",self.phase),"wait":self.wait})
    }
}

impl Battle {
    pub(in crate::battle) fn queue_single_status(
        &mut self,
        change: crate::battle::status_effect::Change,
        live: bool,
        steps: &mut Vec<Step>,
    ) {
        if change.string_id.is_none() {
            return;
        }
        if !live || !self.native_reshow_supported() {
            self.single_status_planned(change, steps);
            return;
        }
        // Hold the previous icon from the command's data mutation, before
        // the next callback starts its controller child.
        assert!(self.single_replacement.status.is_none());
        self.single_replacement.status = Some(change);
        steps.push(Step::SingleStatusEffect);
    }

    pub(in crate::battle) fn start_single_synchronize(
        &mut self,
        attacker: bool,
        steps: &mut Vec<Step>,
    ) -> bool {
        if !self.native_reshow_supported() {
            self.single_synchronize_planned(attacker, steps);
            return false;
        }
        let Some(effect) = self.apply_single_synchronize(attacker) else {
            return false;
        };
        assert!(self.single_replacement.status.is_none());
        self.single_replacement.status = Some(effect);
        assert!(self.start_single_replacement(true, 0, Reason::StatusEffect));
        true
    }

    pub(super) fn tick_single_status(&mut self, r: &mut Replacement, sfx: &mut SfxBus) {
        let effect = self.single_replacement.status.as_ref().unwrap();
        match r.status.phase {
            Phase::Data if r.reason == Reason::StatusReturn => r.status.phase = Phase::Caption,
            Phase::Data if effect.status.is_some() => {
                self.emit_single_replacement_at(r, effect.id, Command::Status);
                r.status.phase = Phase::Animation;
            }
            Phase::Data => {
                if effect.string_id.is_none() {
                    self.single_replacement.status = None;
                    r.phase = OwnerPhase::Done;
                } else {
                    r.status.phase = Phase::Pause;
                }
            }
            Phase::Animation => {
                if self.single_status_animation_label().is_some() && sfx.native_se_playing() {
                    r.sound_wait += 1;
                    if r.sound_wait <= 90 {
                        return;
                    }
                    sfx.request(crate::sfx::SfxRequest::stop_se_players());
                }
                r.sound_wait = 0;
                r.transfer
                    .followups
                    .extend([Step::SingleStatusAnimation, Step::SingleStatusReturn]);
                r.phase = OwnerPhase::Done;
            }
            Phase::Pause => {
                r.status.wait += 1;
                if r.status.wait == 32 {
                    r.status.wait = 0;
                    r.status.phase = Phase::Caption;
                }
            }
            Phase::Caption => {
                let id = effect.printer;
                let suffix = effect
                    .scroll
                    .as_ref()
                    .map(|line| {
                        let mut raw = vec![0xfa];
                        raw.extend(crate::battle_text::expanded(line));
                        raw
                    })
                    .unwrap_or_default();
                self.put_native_message(effect.string_id.unwrap(), effect.caption.clone(), &suffix);
                self.emit_single_replacement_at(r, id, Command::Text);
                r.status.phase = Phase::Wait;
            }
            Phase::Wait => {
                r.status.wait += 1;
                if r.status.wait == 64 {
                    r.status.phase = Phase::Icon;
                }
            }
            Phase::Icon => {
                let make_visible = effect.make_visible;
                if effect.status.is_some() {
                    self.emit_single_replacement_at(r, effect.id, Command::StatusIcon);
                    self.single_replacement.status.as_mut().unwrap().old_icon = None;
                }
                r.status.phase = if make_visible {
                    Phase::Visible
                } else {
                    Phase::Return
                };
            }
            Phase::Visible => {
                self.emit_single_replacement_at(r, effect.id, Command::Visible(true));
                r.status.phase = Phase::Return;
            }
            Phase::Return => {
                self.single_replacement.status = None;
                r.phase = OwnerPhase::Done;
            }
        }
    }

    fn single_status_animation_label(&self) -> Option<(&'static str, bool)> {
        let effect = self.single_replacement.status.as_ref().unwrap();
        let player = effect.id == 0;
        let sub = if player {
            self.player_sub
        } else {
            self.enemy_sub
        };
        if !self.anim_on
            || self.native_move_marker & (1 << 7) != 0
            || sub != 0
            || crate::battle::semi_target_move(self, !player).is_some()
        {
            return None;
        }
        let label = match effect.status.unwrap() {
            StatusCondition::Poison => "Status_Poison",
            StatusCondition::Burn => "Status_Burn",
            StatusCondition::Paralysis => "Status_Paralysis",
            StatusCondition::Freeze => "Status_Freeze",
            StatusCondition::Sleep(_) => "Status_Sleep",
            _ => unreachable!(),
        };
        Some((label, player))
    }

    pub(in crate::battle) fn single_status_animation(&self, steps: &mut Vec<Step>) {
        let Some((label, player)) = self.single_status_animation_label() else {
            return;
        };
        steps.push(Step::PlayLabelAnim {
            label,
            attacker_is_player: player,
            target_is_player: player,
            controller_behind_substitute: false,
        });
    }

    pub(in crate::battle) fn single_status_icon(&self, player: bool) -> Option<StatusCondition> {
        self.single_replacement
            .status
            .as_ref()
            .filter(|s| s.id == u8::from(!player))
            .and_then(|s| s.old_icon)
    }
}
