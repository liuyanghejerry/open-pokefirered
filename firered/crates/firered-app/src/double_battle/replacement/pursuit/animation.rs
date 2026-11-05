//! The move controller's substitute/main/substitute callbacks and projections.
use super::{battler_at, DoubleBattle, Hit, MoveAnim, Side};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Movie {
    Before,
    SubstituteOut,
    StartMain,
    Main,
    SubstituteIn,
    End,
}

impl DoubleBattle {
    fn bind_pursuit_movie(&self, p: &Hit, anim: &mut MoveAnim<'static>, special: bool) {
        anim.preview_icons = self.studio_icons.clone();
        anim.bind_picture_forms(self.animation_forms());
        anim.bind_double_participants(
            p.actor(),
            if special { p.actor() } else { p.target_id() },
            std::array::from_fn(|id| {
                let (s, i) = battler_at(id);
                self.battler(s, i).mon.species.clone()
            }),
        );
        anim.bind_battler_visibility(std::array::from_fn(|id| {
            let (s, i) = battler_at(id);
            let b = self.battler(s, i);
            b.mon.hp > 0 && b.semi_move().is_none()
        }));
        let mut pictures = std::array::from_fn(|id| {
            let (s, i) = battler_at(id);
            self.battler(s, i).sub_hp > 0
        });
        if p.body {
            pictures[p.actor()] = false;
        }
        anim.bind_substitute_pictures(pictures);
    }

    fn pursuit_substitute(&self, p: &Hit, out: bool) -> MoveAnim<'static> {
        let mut anim = MoveAnim::from_label(
            firered_data::move_anims::MoveAnimsDb::shared(),
            if out {
                "Special_SubstituteToMon"
            } else {
                "Special_MonToSubstitute"
            },
            p.action.side == Side::Player,
            p.action.side == Side::Player,
            0,
        )
        .unwrap();
        self.bind_pursuit_movie(p, &mut anim, true);
        let mut pictures = std::array::from_fn(|id| {
            let (s, i) = battler_at(id);
            self.battler(s, i).sub_hp > 0
        });
        pictures[p.actor()] = out;
        anim.bind_substitute_pictures(pictures);
        anim
    }

    pub(super) fn pursuit_movie(&mut self, p: &mut Hit) -> bool {
        match p.movie.unwrap() {
            Movie::Before => {
                if self.battler(p.action.side, p.action.slot).sub_hp > 0 {
                    p.animation = Some(self.pursuit_substitute(p, true));
                    p.body = true;
                    p.movie = Some(Movie::SubstituteOut);
                } else {
                    p.movie = Some(Movie::StartMain);
                }
            }
            Movie::SubstituteOut | Movie::SubstituteIn => {}
            Movie::StartMain => {
                let mut anim = self
                    .animation_for_move(
                        "PURSUIT",
                        p.action.side == Side::Player,
                        p.target().0 == Side::Player,
                        1,
                    )
                    .unwrap();
                self.bind_pursuit_movie(p, &mut anim, false);
                anim.move_power = 40;
                anim.move_damage = p.damage;
                p.animation = Some(anim);
                p.movie = Some(Movie::Main);
            }
            Movie::Main => {
                let mut anim = p.animation.take().unwrap();
                let done = !anim.native_main_callback_shared(&mut self.rng);
                anim.native_main_cb2_shared(&mut self.rng);
                self.pursuit_movie_sounds(p, &mut anim);
                if !done {
                    p.animation = Some(anim);
                    return false;
                }
                if self.battler(p.action.side, p.action.slot).sub_hp > 0 {
                    p.animation = Some(self.pursuit_substitute(p, false));
                    p.body = false;
                    p.movie = Some(Movie::SubstituteIn);
                } else {
                    p.movie = Some(Movie::End);
                }
            }
            Movie::End => {
                p.animation = None;
                p.movie = None;
                return true;
            }
        }
        if let Some(mut anim) = p.animation.take() {
            if matches!(p.movie, Some(Movie::SubstituteOut | Movie::SubstituteIn)) {
                let done = !anim.native_special_cb2_shared(&mut self.rng);
                self.pursuit_movie_sounds(p, &mut anim);
                if done {
                    p.movie = Some(if p.movie == Some(Movie::SubstituteOut) {
                        Movie::StartMain
                    } else {
                        Movie::End
                    });
                } else {
                    p.animation = Some(anim);
                }
            } else {
                anim.native_main_cb2_shared(&mut self.rng);
                self.pursuit_movie_sounds(p, &mut anim);
                p.animation = Some(anim);
            }
        }
        false
    }

    fn pursuit_movie_sounds(&mut self, p: &Hit, anim: &mut MoveAnim<'static>) {
        for cue in anim.sfx_log.drain(..) {
            self.pending_sfx.push(crate::sfx::SfxRequest::panned(
                cue.song as u16,
                cue.pan as i8,
                crate::sfx::SfxSource::MoveAnim,
            ));
        }
        for cue in anim.cry_log.drain(..) {
            let id = match cue.side {
                1 => p.target_id(),
                2 => p.actor() ^ 2,
                3 => p.target_id() ^ 2,
                _ => p.actor(),
            };
            let (s, i) = battler_at(id);
            self.pending_sfx.push(crate::sfx::SfxRequest::cry(
                super::super::super::cry_id(&self.battler(s, i).mon.species),
                cue.mode,
                if s == Side::Player { -25 } else { 25 },
            ));
        }
    }

    pub(in crate::double_battle) fn pursuit_animation(
        &self,
    ) -> Option<(usize, &MoveAnim<'static>)> {
        let p = self
            .live_strike
            .as_ref()
            .filter(|page| page.position == 0)?
            .pursuit
            .as_ref()?;
        p.animation.as_ref().map(|a| (p.actor(), a))
    }
    pub(in crate::double_battle) fn pursuit_blink_off(&self, side: Side, slot: usize) -> bool {
        self.live_strike
            .as_ref()
            .and_then(|page| page.pursuit.as_ref())
            .is_some_and(|p| p.target() == (side, slot) && p.hidden)
    }
    pub(in crate::double_battle) fn pursuit_healthbox_offset(&self, id: usize) -> i32 {
        self.live_strike
            .as_ref()
            .and_then(|page| page.pursuit.as_ref())
            .filter(|p| p.target_id() == id)
            .map_or(0, |p| i32::from(p.healthbox_y))
    }
}
