use super::*;
use dotzuki_renderer::input::InputState;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Phase {
    AttackText,
    Pause(u8),
    WeatherCaption,
    WeatherText,
    WeatherStart,
    NoAnimation(u8),
    SubstituteOut,
    SubstituteOutController,
    SubstituteBack,
    SubstituteBackController,
    WeatherAnimation,
    WeatherController,
    Scan,
    FormStart,
    FormAnimation,
    FormController,
    FormCaption,
    FormText,
    End,
}

impl DoubleBattle {
    pub(in super::super) fn tick_weather_effect(
        &mut self,
        page: &mut LiveDoubleStrike,
        input: &InputState,
    ) -> bool {
        let mut effect = page.weather_effect.take().expect("weather script");
        let per = crate::game::text_speed_per_char(self.text_speed) as usize;
        match effect.phase {
            Phase::Pause(n) => {
                effect.phase = if n > 1 {
                    Phase::Pause(n - 1)
                } else {
                    Phase::WeatherCaption
                }
            }
            Phase::AttackText | Phase::WeatherText | Phase::FormText => {
                let (done, sounds) = page.printer.update(per, input, &mut page.se_left);
                self.pending_sfx.extend(sounds);
                if done || page.printer.script_wait_finished() {
                    effect.phase = match effect.phase {
                        Phase::AttackText => Phase::WeatherStart,
                        Phase::WeatherText if effect.move_name.is_none() => Phase::WeatherStart,
                        _ => Phase::Scan,
                    };
                }
            }
            Phase::WeatherCaption => {
                self.messages[page.position] = effect.caption.clone();
                page.printer = BattleLearnPage::new_script_wait(
                    &effect.caption.replace('\n', "\\n"),
                    if effect.move_name.is_some() { 64 } else { 1 },
                    per,
                );
                effect.phase = Phase::WeatherText;
            }
            Phase::WeatherStart => {
                if !self.anim_on {
                    effect.phase = Phase::NoAnimation(32);
                } else {
                    let (side, slot) = battler_at(effect.holder);
                    effect.substitute =
                        effect.move_name.is_some() && self.battler(side, slot).sub_hp > 0;
                    let swap = effect.substitute.then_some(true);
                    self.start_weather_movie(page, &mut effect, swap);
                }
            }
            Phase::NoAnimation(n) => {
                effect.phase = if n > 1 {
                    Phase::NoAnimation(n - 1)
                } else {
                    Phase::WeatherController
                }
            }
            Phase::WeatherAnimation
            | Phase::FormAnimation
            | Phase::SubstituteOut
            | Phase::SubstituteBack => {
                let anim = page.anim.as_mut().unwrap();
                anim.tick_shared(&mut self.rng);
                for event in anim.sfx_log.drain(..) {
                    self.pending_sfx.push(crate::sfx::SfxRequest::panned(
                        event.song as u16,
                        event.pan.clamp(-64, 63) as i8,
                        crate::sfx::SfxSource::MoveAnim,
                    ));
                }
                for cry in anim.cry_log.drain(..) {
                    let id = effect.holder ^ if cry.side >= 2 { 2 } else { 0 };
                    let (side, slot) = battler_at(id);
                    let species = &self.battler(side, slot).mon.species;
                    let source = self
                        .studio_cry_sources
                        .get(species)
                        .map(String::as_str)
                        .unwrap_or(species);
                    let cry_id = self
                        .studio_cries
                        .clip(source)
                        .map_or(crate::sfx::NO_CRY, |c| c.cry_id);
                    self.pending_sfx.push(crate::sfx::SfxRequest::cry(
                        cry_id,
                        cry.mode,
                        if side == Side::Player { -64 } else { 63 },
                    ));
                }
                if effect.phase == Phase::FormAnimation && anim.castform_graphics_applied() {
                    let change = effect.change.unwrap();
                    let (side, slot) = battler_at(change.actor);
                    if self.battler(side, slot).castform_form != change.form {
                        self.battler_mut(side, slot).castform_form = change.form;
                        self.refresh_replacement_picture(change.actor);
                    }
                }
                if anim.is_done() {
                    effect.phase = match effect.phase {
                        Phase::FormAnimation => Phase::FormController,
                        Phase::SubstituteOut => Phase::SubstituteOutController,
                        Phase::SubstituteBack => Phase::SubstituteBackController,
                        _ => Phase::WeatherController,
                    };
                }
            }
            Phase::SubstituteOutController => self.start_weather_movie(page, &mut effect, None),
            Phase::SubstituteBackController => {
                page.anim = None;
                effect.phase = Phase::WeatherCaption;
            }
            Phase::WeatherController if effect.substitute => {
                self.start_weather_movie(page, &mut effect, Some(false))
            }
            Phase::WeatherController => {
                page.anim = None;
                effect.phase = if effect.move_name.is_some() {
                    Phase::WeatherCaption
                } else {
                    Phase::Scan
                };
            }
            Phase::Scan => {
                effect.change = self.next_castform(&mut effect);
                effect.phase = if effect.change.is_some() {
                    Phase::FormStart
                } else {
                    Phase::End
                };
            }
            Phase::FormStart => {
                let change = effect.change.unwrap();
                let (side, slot) = battler_at(change.actor);
                if self.battler(side, slot).sub_hp > 0 {
                    // TryHandleLaunchBattleTableAnimation's high-bit branch
                    // precedes both behind-substitute and option handling.
                    if self.battler(side, slot).castform_form != change.form {
                        self.battler_mut(side, slot).castform_form = change.form;
                        self.refresh_replacement_picture(change.actor);
                    }
                    effect.phase = Phase::FormController;
                } else {
                    let player = side == Side::Player;
                    let mut anim = MoveAnim::from_label(
                        firered_data::move_anims::MoveAnimsDb::shared(),
                        "General_CastformChange",
                        player,
                        player,
                        0,
                    )
                    .unwrap();
                    self.bind_weather_animation(&mut anim, change.actor);
                    anim.bind_battle_animation_arg(change.form as u16);
                    page.anim = Some(anim);
                    effect.phase = Phase::FormAnimation;
                }
            }
            Phase::FormController => {
                page.anim = None;
                effect.phase = Phase::FormCaption;
            }
            Phase::FormCaption => {
                let text = self.castform_caption(effect.change.unwrap().actor);
                self.messages[page.position] = text.clone();
                page.printer =
                    BattleLearnPage::new_script_wait(&text.replace('\n', "\\n"), 64, per);
                effect.phase = Phase::FormText;
            }
            Phase::End => {
                if let Some((side, slot)) = effect.after_entry {
                    self.entry_abilities(side, slot);
                }
                if effect.finish_move {
                    if self.live_strike.is_some() {
                        self.defer_move_end_to_entry_effect();
                    } else {
                        self.finish_native_move();
                    }
                }
                return true;
            }
        }
        page.weather_effect = Some(effect);
        false
    }

    fn start_weather_movie(
        &self,
        page: &mut LiveDoubleStrike,
        effect: &mut WeatherEffect,
        swap: Option<bool>,
    ) {
        let actor = if effect.move_name.is_some() {
            effect.holder
        } else {
            0
        };
        let player = actor & 1 == 0;
        let db = firered_data::move_anims::MoveAnimsDb::shared();
        let mut anim = if let Some(out) = swap {
            MoveAnim::from_label(
                db,
                if out {
                    "Special_SubstituteToMon"
                } else {
                    "Special_MonToSubstitute"
                },
                player,
                player,
                0,
            )
        } else if let Some(name) = &effect.move_name {
            self.animation_for_move(name, player, player, 0)
        } else {
            let label = match effect.weather {
                1 => "General_Rain",
                2 => "General_Sun",
                3 => "General_Sandstorm",
                _ => "General_Hail",
            };
            MoveAnim::from_label(db, label, true, true, 0)
        }
        .expect("native weather animation");
        self.bind_weather_animation(&mut anim, actor);
        if effect.move_name.is_some() {
            anim.bind_substitute_pictures(std::array::from_fn(|id| {
                if id == actor {
                    swap == Some(true)
                } else {
                    let (s, i) = battler_at(id);
                    self.battler(s, i).sub_hp > 0
                }
            }));
        }
        page.anim = Some(anim);
        effect.phase = match swap {
            Some(true) => Phase::SubstituteOut,
            Some(false) => Phase::SubstituteBack,
            None => Phase::WeatherAnimation,
        };
    }

    pub(in super::super) fn live_weather_animation(&self) -> Option<(usize, &MoveAnim<'static>)> {
        let page = self.live_strike.as_ref().filter(|p| p.position == 0)?;
        let effect = page.weather_effect.as_ref()?;
        let actor = match effect.phase {
            Phase::FormAnimation | Phase::FormController => effect.change?.actor,
            Phase::WeatherAnimation | Phase::WeatherController => {
                if effect.move_name.is_some() {
                    effect.holder
                } else {
                    0
                }
            }
            Phase::SubstituteOut
            | Phase::SubstituteOutController
            | Phase::SubstituteBack
            | Phase::SubstituteBackController => effect.holder,
            _ => return None,
        };
        Some((actor, page.anim.as_ref()?))
    }
}
