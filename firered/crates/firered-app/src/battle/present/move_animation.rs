//! Shared Single move-animation controller: SE gate, substitute swaps and
//! original main/special CB1/CB2 callbacks, independent of the effect script.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Movie {
    Main,
    Special,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Callback {
    MainScript,
    MainTail,
    SpecialTail,
}

#[derive(Clone, Default)]
pub(super) struct Animation {
    pub(super) movie: Option<Movie>,
    pub(super) sound_timer: [u8; 2],
}
impl Animation {
    pub(super) fn sound_timer(&self) -> [u8; 2] {
        self.sound_timer
    }
    pub(super) fn movie_name(&self) -> Option<&'static str> {
        self.movie.map(|m| match m {
            Movie::Main => "Main",
            Movie::Special => "Special",
        })
    }
}

impl Battle {
    #[inline(never)]
    fn present_main_movie(&self, p: &Present) -> Box<crate::move_anim::MoveAnim<'static>> {
        let actor = p.context.player;
        let target = p.context.target == 0;
        let db = firered_data::move_anims::MoveAnimsDb::shared();
        let mut anim = if let Some((owned, sprites)) =
            self.studio_animations.get(&p.context.current)
        {
            let mut anim =
                crate::move_anim::MoveAnim::from_owned_boxed(owned.clone(), "PREVIEW", actor, target, 0)
                    .expect("owned status animation");
            anim.preview_sprites = Some(sprites.clone());
            anim
        } else {
            crate::move_anim::MoveAnim::new_boxed(
                db,
                self.move_animation_source(&p.context.current),
                actor,
                target,
                0,
            )
            .expect("original status animation")
        };
        let user = if actor { &self.player } else { &self.enemy };
        anim.bind_user_types(&user.type_ids);
        anim.bind_field(self.terrain, self.eff_weather());
        anim.preview_icons = self.studio_icons.clone();
        anim.friendship = [self.player.friendship, self.enemy.friendship, 0, 0];
        anim.bind_picture_forms(self.animation_forms());
        anim.species = [self.player.species.clone(), self.enemy.species.clone()];
        if self.is_trainer { anim.bind_single_trainer_slots(); }
        anim.bind_substitute_pictures([
            self.shown_substitute(true),
            self.shown_substitute(false),
            false,
            false,
        ]);
        anim.move_power = 0;
        anim.fury_cutter_count = self.fury_count[usize::from(!actor)] as u8;
        // A power-zero typecalc can still modify the signed damage register.
        anim.move_damage = if p.direct_status.is_some() || p.roar.is_some() {
            self.single_move_registers.damage
        } else {
            0
        };
        anim
    }

    fn present_movie_callback(
        &mut self,
        anim: &mut crate::move_anim::MoveAnim<'static>,
        p: &Present,
        callback: Callback,
    ) -> bool {
        let sfx = anim.sfx_log.len();
        let cries = anim.cry_log.len();
        let done = !match callback {
            Callback::MainScript => anim.native_main_callback_shared(&mut self.rng),
            Callback::MainTail => anim.native_main_cb2_shared(&mut self.rng),
            Callback::SpecialTail => anim.native_special_cb2_shared(&mut self.rng),
        };
        anim.queue_sound_requests(sfx, &mut self.pending_sfx);
        let fresh = anim.cry_log[cries..]
            .iter()
            .map(|cue| (cue.mode, cue.side))
            .collect::<Vec<_>>();
        if done && callback != Callback::MainScript {
            for id in 0..2 {
                self.substitute_picture[id] = anim.drawn_substitute_picture(id);
            }
        }
        for (mode, side) in fresh {
            let player = if side == 0 || side == 2 {
                p.context.player
            } else {
                p.context.target == 0
            };
            let species = if player {
                self.player.species.clone()
            } else {
                self.displayed_enemy().species.clone()
            };
            self.queue_cry(
                &species,
                mode,
                if player {
                    crate::sfx::SOUND_PAN_ATTACKER
                } else {
                    crate::sfx::SOUND_PAN_TARGET
                },
            );
        }
        done
    }

    pub(super) fn present_move_controller(&mut self, p: &mut Present, id: usize) {
        let mut c = std::mem::take(&mut p.animation);
        match p.controllers[id].clone() {
            Controller::HandleMove => {
                if self.native_se_playing {
                    c.sound_timer[id] = c.sound_timer[id].wrapping_add(1);
                    if c.sound_timer[id] < 30 {
                        p.animation = c;
                        return;
                    }
                    self.pending_sfx
                        .push(crate::sfx::SfxRequest::stop_se_players());
                }
                c.sound_timer[id] = 0;
                p.controllers[id] = Controller::DoMove(0);
            }
            Controller::DoMove(0) => {
                if self.shown_substitute(p.context.player) && !self.substitute_move_body[id] {
                    self.substitute_move_body[id] = true;
                    self.move_anim = Some(self.substitute_swap_animation(p.context.player, true));
                    c.movie = Some(Movie::Special);
                }
                p.controllers[id] = Controller::DoMove(1);
            }
            Controller::DoMove(1) => {
                if c.movie.is_none() {
                    self.move_anim = Some(self.present_main_movie(p));
                    c.movie = Some(Movie::Main);
                    p.controllers[id] = Controller::DoMove(2);
                }
            }
            Controller::DoMove(2) => {
                let mut anim = self.move_anim.take().expect("actual move Main callback");
                if self.present_movie_callback(&mut anim, p, Callback::MainScript) {
                    if p.roar.is_some() {
                        self.single_replacement.forced_offscreen = Some(p.context.target);
                    }
                    self.present_main_tail = Some(anim);
                    c.movie = None;
                    if if p.context.player {
                        self.player_sub > 0
                    } else {
                        self.enemy_sub > 0
                    } {
                        self.move_anim =
                            Some(self.substitute_swap_animation(p.context.player, false));
                        c.movie = Some(Movie::Special);
                        self.substitute_move_body[id] = false;
                    }
                    p.controllers[id] = Controller::DoMove(3);
                } else {
                    self.move_anim = Some(anim);
                }
            }
            Controller::DoMove(3) => {
                if c.movie.is_none() {
                    self.present_ack(p, id);
                }
            }
            _ => unreachable!("move controller only"),
        }
        p.animation = c;
    }

    pub(super) fn present_animation_tail(&mut self, p: &mut Present) {
        let mut c = std::mem::take(&mut p.animation);
        if let Some(mut anim) = self.present_main_tail.take() {
            self.present_movie_callback(&mut anim, p, Callback::MainTail);
        }
        if let Some(mut anim) = self.move_anim.take() {
            let callback = if c.movie == Some(Movie::Special) {
                Callback::SpecialTail
            } else {
                Callback::MainTail
            };
            if self.present_movie_callback(&mut anim, p, callback) {
                c.movie = None;
            } else {
                self.move_anim = Some(anim);
            }
        }
        self.sync_low_hp_sound();
        p.animation = c;
    }
}
