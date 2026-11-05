//! Live held-item scripts. Bank changes precede presentation, while the
//! status badge and the consumed item wait for their script commands.
use super::{
    battler_at, Activation, BattleLearnPage, DoubleBattle, LiveDoubleStrike, Payload, Side,
};
use crate::move_anim::MoveAnim;
use dotzuki_renderer::input::InputState;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Phase {
    Data,
    DataController,
    StartAnimation,
    Pause(u8),
    Animation,
    AnimationController,
    Caption,
    Text,
    Healthbar,
    HealthData,
    HealthController,
    FlavorCaption,
    FlavorText,
    Confusion,
    ConfusionText,
    StatApply,
    EffectStart,
    EffectAnimation,
    EffectAnimationController,
    EffectCaption,
    Icon,
    IconController,
    RemoveItem,
    ItemData,
    End,
}

impl DoubleBattle {
    pub(in super::super) fn tick_held_item(
        &mut self,
        page: &mut LiveDoubleStrike,
        input: &InputState,
    ) -> bool {
        let mut effect = page.held_item.take().expect("held item script owner");
        let (side, slot) = battler_at(effect.actor);
        match effect.phase {
            Phase::Data => {
                self.commit_held_pp(&effect);
                if effect.write_status || matches!(effect.payload, Payload::Pp { .. }) {
                    if effect.write_status {
                        self.write_held_status(effect.actor);
                    }
                    effect.phase = Phase::DataController;
                } else {
                    effect.phase = Phase::StartAnimation;
                }
            }
            Phase::DataController => effect.phase = Phase::StartAnimation,
            Phase::StartAnimation => {
                let holder = self.battler(side, slot);
                if !self.anim_on {
                    // Cmd_playanimation tests NO_ANIMATIONS before the
                    // semi-invulnerable and controller substitute gates.
                    effect.phase = Phase::Pause(32);
                } else if holder.semi_move().is_some() {
                    effect.phase = after_item_animation(&effect);
                } else if crate::move_anim::general_animation_skipped_behind_substitute(
                    "General_HeldItemEffect",
                    holder.sub_hp > 0,
                ) {
                    effect.phase = Phase::AnimationController;
                } else {
                    let anim = self.held_animation(&effect, "General_HeldItemEffect", 0);
                    page.anim = Some(anim);
                    effect.phase = Phase::Animation;
                }
            }
            Phase::Pause(left) => {
                effect.phase = if left > 1 {
                    Phase::Pause(left - 1)
                } else {
                    after_item_animation(&effect)
                };
            }
            Phase::Animation => {
                let anim = page.anim.as_mut().unwrap();
                anim.tick_shared(&mut self.rng);
                for sound in anim.sfx_log.drain(..) {
                    self.pending_sfx.push(crate::sfx::SfxRequest::panned(
                        sound.song as u16,
                        sound.pan.clamp(-64, 63) as i8,
                        crate::sfx::SfxSource::MoveAnim,
                    ));
                }
                if anim.is_done() {
                    effect.phase = Phase::AnimationController;
                }
            }
            Phase::AnimationController => {
                page.anim = None;
                effect.phase = after_item_animation(&effect);
            }
            Phase::Caption => {
                self.register_held_caption(page, &effect.caption);
                effect.phase = Phase::Text;
            }
            Phase::Text => {
                let (done, sound) = page.printer.update(
                    crate::game::text_speed_per_char(self.text_speed) as usize,
                    input,
                    &mut page.se_left,
                );
                self.pending_sfx.extend(sound);
                if done || page.printer.script_wait_finished() {
                    effect.phase = if let Payload::Heal { start, target, .. } = effect.payload {
                        effect.bar = Some(crate::hp_bar::HpBar::new(
                            self.battler(side, slot).mon.max_hp,
                            start,
                            target,
                        ));
                        Phase::Healthbar
                    } else if effect.update_icon {
                        Phase::Icon
                    } else {
                        Phase::RemoveItem
                    };
                }
            }
            Phase::Healthbar => {
                if effect.bar.as_mut().unwrap().tick() {
                    effect.phase = Phase::HealthData;
                }
            }
            Phase::HealthData => {
                self.commit_held_hp(&effect);
                effect.phase = Phase::HealthController;
            }
            Phase::HealthController => {
                effect.bar = None;
                effect.phase = if self.held_flavor_caption(&effect).is_some() {
                    Phase::FlavorCaption
                } else if effect.consume {
                    Phase::RemoveItem
                } else {
                    Phase::End
                };
            }
            Phase::FlavorCaption => {
                self.register_held_caption(page, &self.held_flavor_caption(&effect).unwrap());
                effect.phase = Phase::FlavorText;
            }
            Phase::FlavorText | Phase::ConfusionText => {
                let (done, sound) = page.printer.update(
                    crate::game::text_speed_per_char(self.text_speed) as usize,
                    input,
                    &mut page.se_left,
                );
                self.pending_sfx.extend(sound);
                if done || page.printer.script_wait_finished() {
                    effect.phase = if effect.phase == Phase::FlavorText {
                        Phase::Confusion
                    } else {
                        Phase::RemoveItem
                    };
                }
            }
            Phase::Confusion => {
                effect.phase = if self.commit_held_confusion(&effect) {
                    Phase::EffectStart
                } else {
                    Phase::RemoveItem
                };
            }
            Phase::StatApply => {
                self.commit_held_stat(&effect);
                effect.phase = Phase::EffectStart;
            }
            Phase::EffectStart => {
                let (label, arg, stat) = if let Payload::Stat { argument, .. } = effect.payload {
                    ("General_StatsChange", argument, true)
                } else {
                    ("Status_Confusion", 0, false)
                };
                let holder = self.battler(side, slot);
                // Stats changes are the original animation-option exception.
                let skip = if stat {
                    crate::move_anim::general_animation_skipped_behind_substitute(
                        label,
                        holder.sub_hp > 0,
                    )
                } else {
                    !self.anim_on || holder.semi_move().is_some() || holder.sub_hp > 0
                };
                if skip {
                    effect.phase = Phase::EffectCaption;
                } else {
                    page.anim = Some(self.held_animation(&effect, label, arg));
                    effect.phase = Phase::EffectAnimation;
                }
            }
            Phase::EffectAnimation => {
                let anim = page.anim.as_mut().unwrap();
                anim.tick_shared(&mut self.rng);
                for sound in anim.sfx_log.drain(..) {
                    self.pending_sfx.push(crate::sfx::SfxRequest::panned(
                        sound.song as u16,
                        sound.pan.clamp(-64, 63) as i8,
                        crate::sfx::SfxSource::MoveAnim,
                    ));
                }
                if anim.is_done() {
                    effect.phase = Phase::EffectAnimationController;
                }
            }
            Phase::EffectAnimationController => {
                page.anim = None;
                effect.phase = Phase::EffectCaption;
            }
            Phase::EffectCaption => {
                if matches!(effect.payload, Payload::Stat { .. }) {
                    effect.phase = Phase::Caption;
                } else {
                    self.register_held_caption(page, &self.held_confusion_caption(&effect));
                    effect.phase = Phase::ConfusionText;
                }
            }
            Phase::Icon => {
                page.icon_holds[effect.actor] = None;
                self.refresh_replacement_healthbox(effect.actor);
                effect.phase = Phase::IconController;
            }
            Phase::IconController => effect.phase = Phase::RemoveItem,
            Phase::RemoveItem => {
                if effect.consume {
                    self.remove_held_item(&effect);
                    effect.phase = Phase::ItemData;
                } else {
                    effect.phase = Phase::End;
                }
            }
            Phase::ItemData => {
                self.write_held_item(effect.actor);
                effect.phase = Phase::End;
            }
            Phase::End => {
                if effect.finish_move {
                    self.finish_native_move();
                }
                return true;
            }
        }
        page.held_item = Some(effect);
        false
    }

    fn register_held_caption(&mut self, page: &mut LiveDoubleStrike, text: &str) {
        if page.phase != crate::double_battle::DoubleStrikePhase::MoveEndItems {
            self.messages[page.position] = text.to_owned();
        }
        page.printer = BattleLearnPage::new_script_wait(
            &text.replace('\n', "\\n"),
            64,
            crate::game::text_speed_per_char(self.text_speed) as usize,
        );
    }

    fn held_animation(&self, effect: &Activation, label: &str, argument: u16) -> MoveAnim<'static> {
        let (side, _) = battler_at(effect.actor);
        let player = side == Side::Player;
        let mut anim = MoveAnim::from_label(
            firered_data::move_anims::MoveAnimsDb::shared(),
            label,
            player,
            player,
            self.turn,
        )
        .expect("held item animation");
        anim.preview_icons = self.studio_icons.clone();
        anim.bind_picture_forms(self.animation_forms());
        anim.bind_battle_animation_arg(argument);
        anim.bind_double_participants(
            effect.actor,
            effect.actor,
            std::array::from_fn(|id| {
                let (side, slot) = battler_at(id);
                self.battler(side, slot).mon.species.clone()
            }),
        );
        anim.bind_battler_visibility(std::array::from_fn(|id| {
            let (side, slot) = battler_at(id);
            let b = self.battler(side, slot);
            b.alive() && !self.native_absent[id] && b.semi_move().is_none()
        }));
        anim.bind_substitute_pictures(std::array::from_fn(|id| {
            let (side, slot) = battler_at(id);
            self.battler(side, slot).sub_hp > 0
        }));
        anim
    }

    pub(in super::super) fn live_held_hp_bar(&self, actor: usize) -> Option<&crate::hp_bar::HpBar> {
        let page = self.live_strike.as_ref().filter(|p| p.position == 0)?;
        let effect = page.held_item.as_ref().filter(|e| e.actor == actor)?;
        effect.bar.as_ref()
    }

    pub(in super::super) fn live_held_animation(&self) -> Option<(usize, &MoveAnim<'static>)> {
        let page = self.live_strike.as_ref().filter(|p| p.position == 0)?;
        let effect = page.held_item.as_ref()?;
        if !matches!(
            effect.phase,
            Phase::Animation
                | Phase::AnimationController
                | Phase::EffectAnimation
                | Phase::EffectAnimationController
        ) {
            return None;
        }
        Some((effect.actor, page.anim.as_ref()?))
    }

    pub(crate) fn held_item_projection(&self) -> serde_json::Value {
        serde_json::json!({
            "prize_multiplier":self.entry_prize_multiplier(),
            "active":self.live_strike.as_ref().and_then(|p| p.held_item.as_ref()).map(|e|
                serde_json::json!({"holder":e.actor,"item":e.item,"phase":format!("{:?}",e.phase),
                    "write_status":e.write_status,"update_icon":e.update_icon}))
        })
    }
}

fn after_item_animation(effect: &Activation) -> Phase {
    if matches!(effect.payload, Payload::Stat { .. }) {
        Phase::StatApply
    } else {
        Phase::Caption
    }
}
