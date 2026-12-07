use super::super::{semi_target_move, Battle, BattlePhase};
use super::forms::Effect;
use crate::move_anim::MoveAnim;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Phase {
    Pause(u8),
    WeatherCaption,
    WeatherText(u8),
    WeatherStart,
    NoAnimation(u8),
    WeatherAnimation,
    WeatherController,
    Scan,
    FormStart,
    FormAnimation,
    FormController,
    FormCaption,
    FormText(u8),
    End,
}

impl Battle {
    pub(in super::super) fn start_single_weather(&mut self, effect: Effect) {
        assert!(self.weather_forms.active.is_none() && self.move_anim.is_none());
        self.strike = None;
        self.strike_result = None;
        self.learn_page = None;
        self.weather_forms.active = Some(effect);
    }

    /// Called immediately after the animation tasks and before their controller
    /// is released, including the invisible Castform script's one-frame branch.
    pub(in super::super) fn commit_single_form_graphics(&mut self) {
        if self
            .move_anim
            .as_deref()
            .is_some_and(MoveAnim::castform_graphics_applied)
        {
            if let Some(change) = self.weather_forms.active.as_ref().and_then(|e| e.change) {
                self.weather_forms.forms[change.actor] = change.form;
            }
        }
    }

    pub(in super::super) fn single_weather_animation(&mut self, label: &'static str, id: usize, argument: u16) {
        let player = id == 0;
        let mut anim = MoveAnim::from_label(
            firered_data::move_anims::MoveAnimsDb::shared(),
            label,
            player,
            player,
            0,
        )
        .expect("original weather animation");
        anim.preview_icons = self.studio_icons.clone();anim.bind_picture_forms(self.animation_forms());
        anim.species = [self.player.species.clone(), self.enemy.species.clone()];
        anim.bind_substitute_pictures([
            self.shown_substitute(true),
            self.shown_substitute(false),
            false,
            false,
        ]);
        anim.bind_battler_visibility([
            self.player.hp != 0 && !self.faint_hidden[0] && semi_target_move(self, false).is_none(),
            self.enemy.hp != 0 && !self.faint_hidden[1] && semi_target_move(self, true).is_none(),
            false,
            false,
        ]);
        anim.bind_battle_animation_arg(argument);
        self.move_anim = Some(Box::new(anim));
    }

    /// A single script owner holds the return until its controller, printer
    /// and waitmessage have all finished. The normal Game frame advances the
    /// shared MoveAnim and native text printer, with no extra update loop.
    pub(in super::super) fn tick_single_weather(&mut self) -> bool {
        let Some(mut effect) = self.weather_forms.active.take() else {
            return false;
        };
        match effect.phase {
            Phase::Pause(n) => {
                effect.phase = if n > 1 {
                    Phase::Pause(n - 1)
                } else {
                    Phase::WeatherCaption
                }
            }
            Phase::WeatherCaption => {
                self.put_native_message(effect.string_id, effect.caption.clone(), &[]);
                effect.phase = Phase::WeatherText(effect.caption_wait);
            }
            Phase::WeatherText(n) | Phase::FormText(n) => {
                if self.native_text.as_ref().is_some_and(|t| t.complete()) {
                    let weather = matches!(effect.phase, Phase::WeatherText(_));
                    effect.phase = if n <= 1 {
                        if weather && effect.weather != 0 {
                            Phase::WeatherStart
                        } else {
                            Phase::Scan
                        }
                    } else if weather {
                        Phase::WeatherText(n - 1)
                    } else {
                        Phase::FormText(n - 1)
                    };
                }
            }
            Phase::WeatherStart => {
                if self.anim_on {
                    let (native_anim, label) = match effect.weather {
                        1 => (crate::battle_sendout::GeneralAnimation::Rain, "General_Rain"),
                        2 => (crate::battle_sendout::GeneralAnimation::Sun, "General_Sun"),
                        3 => (crate::battle_sendout::GeneralAnimation::Sandstorm, "General_Sandstorm"),
                        _ => (crate::battle_sendout::GeneralAnimation::Hail, "General_Hail"),
                    };
                    // The entry/map scripts issue playanimation BS_ATTACKER
                    // with gBattleScripting.battler and the anim attacker at 0.
                    if !self.queue_native_general_animation(native_anim, true, false) {
                        self.single_weather_animation(label, 0, 0);
                    }
                    effect.phase = Phase::WeatherAnimation;
                } else {
                    effect.phase = Phase::NoAnimation(32);
                }
            }
            Phase::NoAnimation(n) => {
                effect.phase = if n > 1 {
                    Phase::NoAnimation(n - 1)
                } else {
                    Phase::WeatherController
                }
            }
            Phase::WeatherAnimation => {
                if self.move_anim.is_none() && !self.native_general_animation_active() {
                    effect.phase = Phase::WeatherController;
                }
            }
            Phase::WeatherController => effect.phase = Phase::Scan,
            Phase::Scan => {
                effect.change = self.next_single_castform(&mut effect);
                effect.phase = if effect.change.is_some() {
                    Phase::FormStart
                } else {
                    Phase::End
                };
            }
            Phase::FormStart => {
                let change = effect.change.expect("admitted Castform change");
                if (if change.actor == 0 {
                    self.player_sub
                } else {
                    self.enemy_sub
                }) > 0
                {
                    self.weather_forms.forms[change.actor] = change.form;
                    effect.phase = Phase::FormController;
                } else {
                    // Castform has the high-bit table-animation flag and
                    // deliberately runs even with battle animations disabled.
                    self.single_weather_animation(
                        "General_CastformChange",
                        change.actor,
                        change.form as u16,
                    );
                    effect.phase = Phase::FormAnimation;
                }
            }
            Phase::FormAnimation => {
                if self.move_anim.is_none() {
                    effect.phase = Phase::FormController;
                }
            }
            Phase::FormController => effect.phase = Phase::FormCaption,
            Phase::FormCaption => {
                self.put_native_message(
                    314,
                    self.single_castform_caption(effect.change.unwrap().actor),
                    &[],
                );
                effect.phase = Phase::FormText(64);
            }
            Phase::End => {
                self.script_pos += 1;
                if self.script_pos >= self.script.len() {
                    self.prompt();
                    self.phase = BattlePhase::Menu;
                } else {
                    self.phase = BattlePhase::Resolving { t: 0 };
                    self.apply_step_text();
                }
                return true;
            }
        }
        self.weather_forms.active = Some(effect);
        true
    }
}
