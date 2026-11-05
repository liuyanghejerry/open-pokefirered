use super::{
    battler_at, battler_index, Action, DoubleBattle, DoubleStrikePhase, LiveDoubleStrike, Side,
};
use crate::{
    battle_picture::{Snapshot, Transform},
    game::BattleLearnPage,
    move_anim::MoveAnim,
};
use dotzuki_renderer::input::InputState;
use firered_data::{IconDb, MoveData, Pokedex};

#[derive(Clone, Copy, Debug)]
enum Phase {
    Text,
    Data,
    ResetController,
    Pause(u8),
    StartOut,
    Out,
    OutController,
    StartAnimation,
    Animation,
    AnimationController,
    Back,
    BackController,
    Caption,
    Wait,
    End,
}

pub(super) struct Effect {
    action: Action,
    target: (Side, usize),
    phase: Phase,
    caption: String,
    failed: bool,
    substitute: bool,
    pub finish_move: bool,
}

impl Effect {
    pub(super) fn roles(&self) -> (&Action, Side, usize) {
        (&self.action, self.target.0, self.target.1)
    }
}

impl DoubleBattle {
    #[cfg(test)]
    pub(crate) fn transform_projection(&self) -> serde_json::Value {
        let active = self.live_strike.as_ref().and_then(|p| p.transform.as_ref()).map(|e|
            serde_json::json!({"phase": format!("{:?}", e.phase), "actor": battler_index(e.action.side,e.action.slot)}));
        let pictures: Vec<_> = (0..4).map(|id| {
            let (side, slot) = battler_at(id);
            self.battler(side,slot).transform_picture.as_ref().map(|p| serde_json::json!({
                "applied":p.applied,"published":p.published,"before":p.before.species,"after":p.after.species,
                "form":p.after.form as u8
            }))
        }).collect();
        serde_json::json!({"active":active,"pictures":pictures})
    }
    fn copy_transform(
        &mut self,
        dex: &Pokedex,
        actor: (Side, usize),
        target: (Side, usize),
        live: bool,
    ) -> Option<String> {
        // Cmd_transformdataexecution clears ChosenMove even on failure.
        self.current_chosen_move = Some("UNAVAILABLE".into());
        let t = self.battler(target.0, target.1);
        if t.transformed || t.semi_move().is_some() {
            self.native_move_flag(0x20);
            return None;
        }
        let target_mon = t.mon.clone();
        let target_stages = t.stages.clone();
        let target_form = t.castform_form;
        let a = self.battler(actor.0, actor.1);
        let icons = self
            .studio_icons
            .as_deref()
            .unwrap_or_else(|| IconDb::shared());
        let before = if let Some(picture) = &a.transform_picture {
            let (snapshot, form) = picture.visible(a.castform_form);
            let mut snapshot = snapshot.clone();
            snapshot.form = form;
            snapshot
        } else {
            Snapshot::new(
                icons,
                &a.mon.species,
                a.picture_personality(),
                a.mon.shiny,
                a.castform_form,
                false,
            )
        };
        let after = Snapshot::new(
            icons,
            &target_mon.species,
            target_mon.personality,
            a.mon.shiny,
            target_form,
            true,
        );
        let a = self.battler_mut(actor.0, actor.1);
        a.transform_picture = Some(Transform::new(before, after, !live));
        if !live {
            a.castform_form = target_form;
        }
        if a.pre_transform.is_none() {
            a.pre_transform = Some(a.mon.clone());
        }
        crate::battle::apply_transform(dex, &mut a.mon, &mut a.stages, &target_mon, &target_stages);
        a.transformed = true;
        a.picture_personality = Some(target_mon.personality);
        a.disabled = None;
        Some(format!(
            "{} transformed into {}!",
            self.prefixed_battler_name(actor.0, actor.1),
            firered_data::pokedex::species_display_name(&target_mon.species)
        ))
    }

    pub(super) fn start_transform_move(
        &mut self,
        dex: &Pokedex,
        action: &Action,
        target: (Side, usize),
        mv: &MoveData,
    ) {
        if !self.live_action_callbacks {
            let mut checkpoint = self.animation_checkpoint();
            let text = if let Some(text) =
                self.copy_transform(dex, (action.side, action.slot), target, false)
            {
                // Eager rules have already finished, but their queued picture
                // still publishes at the same graphics callback as a live move.
                let mut actor = self.battler(action.side, action.slot).clone();
                let picture = actor.transform_picture.as_mut().unwrap();
                picture.applied = false;
                picture.published = false;
                actor.castform_form = picture.before.form;
                if action.side == Side::Player {
                    checkpoint.actors.0[action.slot] = actor;
                } else {
                    checkpoint.actors.1[action.slot] = actor;
                }
                self.queue_move_animation_at(action, target.0, target.1, mv, checkpoint);
                text
            } else {
                "But it failed!".into()
            };
            self.messages.push(text);
            return;
        }
        assert!(self.live_strike.is_none());
        let position = self
            .messages
            .len()
            .checked_sub(1)
            .expect("Transform attack string");
        let printer = BattleLearnPage::new_script_wait(
            &self.messages[position].replace('\n', "\\n"),
            1,
            crate::game::text_speed_per_char(self.text_speed) as usize,
        );
        let mut page = LiveDoubleStrike::new_page(position, printer, None);
        page.phase = DoubleStrikePhase::Transform;
        page.transform = Some(Effect {
            action: action.clone(),
            target,
            phase: Phase::Text,
            caption: String::new(),
            failed: false,
            substitute: false,
            finish_move: false,
        });
        self.live_strike = Some(page);
    }

    fn transform_animation(
        &self,
        effect: &Effect,
        label: Option<&str>,
        doll: bool,
    ) -> MoveAnim<'static> {
        let id = battler_index(effect.action.side, effect.action.slot);
        let player = effect.action.side == Side::Player;
        let mut anim = if let Some(label) = label {
            MoveAnim::from_label(
                firered_data::move_anims::MoveAnimsDb::shared(),
                label,
                player,
                player,
                0,
            )
        } else {
            self.animation_for_move(
                &effect.action.move_name,
                player,
                effect.target.0 == Side::Player,
                0,
            )
        }
        .expect("original Transform animation");
        anim.preview_icons = self.studio_icons.clone();
        anim.bind_picture_forms(self.animation_forms());
        anim.bind_double_participants(
            id,
            if label.is_some() {
                id
            } else {
                battler_index(effect.target.0, effect.target.1)
            },
            std::array::from_fn(|n| {
                let (s, i) = battler_at(n);
                let b = self.battler(s, i);
                b.picture_species().to_string()
            }),
        );
        anim.bind_substitute_pictures(std::array::from_fn(|n| {
            if n == id {
                doll
            } else {
                let (s, i) = battler_at(n);
                self.battler(s, i).sub_hp > 0
            }
        }));
        anim.bind_battle_animation_arg(
            self.battler(effect.action.side, effect.action.slot)
                .transform_picture
                .as_ref()
                .unwrap()
                .after
                .form as u16,
        );
        anim
    }

    pub(super) fn tick_transform(
        &mut self,
        dex: &Pokedex,
        page: &mut LiveDoubleStrike,
        input: &InputState,
    ) -> bool {
        let mut effect = page.transform.take().unwrap();
        let actor = (effect.action.side, effect.action.slot);
        let id = battler_index(actor.0, actor.1);
        match effect.phase {
            Phase::Text | Phase::Wait => {
                let (done, sounds) = page.printer.update(
                    crate::game::text_speed_per_char(self.text_speed) as usize,
                    input,
                    &mut page.se_left,
                );
                self.pending_sfx.extend(sounds);
                if done || page.printer.script_wait_finished() {
                    effect.phase = if matches!(effect.phase, Phase::Text) {
                        Phase::Data
                    } else {
                        Phase::End
                    };
                }
            }
            Phase::Data => {
                effect.caption = self
                    .copy_transform(dex, actor, effect.target, true)
                    .unwrap_or_else(|| {
                        effect.failed = true;
                        "But it failed!".into()
                    });
                effect.substitute = self.battler(actor.0, actor.1).sub_hp > 0;
                effect.phase = if effect.failed {
                    Phase::Pause(32)
                } else {
                    Phase::ResetController
                };
            }
            Phase::ResetController => {
                effect.phase = if effect.substitute {
                    Phase::StartOut
                } else {
                    Phase::StartAnimation
                }
            }
            Phase::Pause(n) => {
                effect.phase = if n > 1 {
                    Phase::Pause(n - 1)
                } else {
                    Phase::Caption
                }
            }
            Phase::StartOut => {
                page.anim =
                    Some(self.transform_animation(&effect, Some("Special_SubstituteToMon"), true));
                effect.phase = Phase::Out;
            }
            Phase::OutController => {
                page.anim = None;
                effect.phase = Phase::StartAnimation;
            }
            Phase::StartAnimation => {
                // Cmd_attackanimation explicitly exempts TRANSFORM from OFF.
                page.anim = Some(self.transform_animation(&effect, None, false));
                effect.phase = Phase::Animation;
            }
            Phase::Out | Phase::Animation | Phase::Back => {
                let picture = self
                    .battler_mut(actor.0, actor.1)
                    .transform_picture
                    .as_mut()
                    .unwrap();
                picture.publish();
                let anim = page.anim.as_mut().unwrap();
                anim.tick_shared(&mut self.rng);
                for cue in anim.sfx_log.drain(..) {
                    self.pending_sfx.push(crate::sfx::SfxRequest::panned(
                        cue.song as u16,
                        cue.pan as i8,
                        crate::sfx::SfxSource::MoveAnim,
                    ));
                }
                if anim.transform_graphics_applied() {
                    let b = self.battler_mut(actor.0, actor.1);
                    let picture = b.transform_picture.as_mut().unwrap();
                    if !picture.applied {
                        picture.applied = true;
                        b.castform_form = picture.after.form;
                        anim.replace_battler_species(id, picture.after.species.clone());
                    }
                }
                if anim.is_done() {
                    effect.phase = match effect.phase {
                        Phase::Out => Phase::OutController,
                        Phase::Back => Phase::BackController,
                        _ => Phase::AnimationController,
                    };
                }
            }
            Phase::AnimationController => {
                if effect.substitute {
                    page.anim = Some(self.transform_animation(
                        &effect,
                        Some("Special_MonToSubstitute"),
                        false,
                    ));
                    effect.phase = Phase::Back;
                } else {
                    page.anim = None;
                    effect.phase = Phase::Caption;
                }
            }
            Phase::BackController => {
                page.anim = None;
                effect.phase = Phase::Caption;
            }
            Phase::Caption => {
                self.messages[page.position] = effect.caption.clone();
                page.printer = BattleLearnPage::new_script_wait(
                    &effect.caption.replace('\n', "\\n"),
                    64,
                    crate::game::text_speed_per_char(self.text_speed) as usize,
                );
                effect.phase = Phase::Wait;
            }
            Phase::End => {
                if effect.finish_move {
                    self.finish_native_move();
                }
                return true;
            }
        }
        page.transform = Some(effect);
        false
    }

    pub(super) fn live_transform_animation(&self) -> Option<(usize, &MoveAnim<'static>)> {
        let page = self.live_strike.as_ref().filter(|p| p.position == 0)?;
        let effect = page.transform.as_ref()?;
        Some((
            battler_index(effect.action.side, effect.action.slot),
            page.anim.as_ref()?,
        ))
    }
}
