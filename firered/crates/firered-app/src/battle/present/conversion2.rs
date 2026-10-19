//! EffectConversion2's original script carried by the real Single controller.
//! History qualification is independent of the hit-type register, and the
//! selector is the shared literal-table command. No damage/bar opcode belongs
//! to this script. The normal action continuation owns MoveEnd and completion.
use super::*;

#[cfg(test)]
#[path = "conversion2_tests.rs"]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pc {
    AttackString,
    Pp,
    Resolve,
    AttackAnimation,
    AnimationPause,
    AnimationReturn,
    WaitAnimation,
    PrintType,
    FailedPause,
    SetFailed,
    ResultMessage,
    WaitMessage,
    GotoMoveEnd,
    MoveEnd,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Movie {
    Main,
    Special,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Callback {
    MainScript,
    MainTail,
    SpecialTail,
}

#[derive(Clone)]
pub(super) struct Conversion2 {
    pc: Pc,
    counter: u16,
    type_buffer: Option<[u8; 4]>,
    movie: Option<Movie>,
    sound_timer: [u8; 2],
}
impl Conversion2 {
    fn new() -> Self {
        Self {
            pc: Pc::AttackString,
            counter: 0,
            type_buffer: None,
            movie: None,
            sound_timer: [0; 2],
        }
    }
    pub(super) fn pc_name(&self) -> String {
        format!("{:?}", self.pc)
    }
    pub(super) fn counter(&self) -> u16 {
        self.counter
    }
    pub(super) fn sound_timer(&self) -> [u8; 2] {
        self.sound_timer
    }
    pub(super) fn movie_name(&self) -> Option<&'static str> {
        self.movie.map(|m| match m {
            Movie::Main => "Main",
            Movie::Special => "Special",
        })
    }
    pub(super) fn projection(&self) -> serde_json::Value {
        serde_json::json!({"pc":self.pc_name(),"counter":self.counter,"type_buffer":self.type_buffer})
    }
}

// Literal gTypeNames, battle_main.c:428. Native73 uses these abbreviations.
const TYPE_NAMES: [&str; 18] = [
    "NORMAL", "FIGHT", "FLYING", "POISON", "GROUND", "ROCK", "BUG", "GHOST", "STEEL", "???",
    "FIRE", "WATER", "GRASS", "ELECTR", "PSYCHC", "ICE", "DRAGON", "DARK",
];

impl Present {
    pub(in crate::battle) fn conversion2(
        b: &Battle,
        context: native_action::ActionContext,
    ) -> Self {
        let mut carrier = Self::new(b, context);
        carrier.conversion2 = Some(Conversion2::new());
        carrier
    }
}

impl Battle {
    fn resolve_single_conversion2(&mut self, dex: &Pokedex, player: bool) -> Option<[u8; 4]> {
        use crate::conversion2::{Input, LastLanded};
        let id = usize::from(!player);
        let landed = match self.single_history.landed[id].as_deref() {
            None | Some("NONE" | "MOVE_NONE") => LastLanded::None,
            Some("UNAVAILABLE" | "MOVE_UNAVAILABLE") => LastLanded::Unavailable,
            Some(name) => LastLanded::Move {
                two_turn: self
                    .studio_moves
                    .get(name)
                    .map(|(mv, _)| mv)
                    .or_else(|| dex.move_(name))
                    .is_some_and(|mv| crate::conversion2::is_two_turn(&mv.effect)),
            },
        };
        let mon = if player { &self.player } else { &self.enemy };
        let first = mon.type_ids.first().copied().unwrap_or(0);
        let input = Input {
            last_landed: landed,
            // None is the original zero type, not an eligibility predicate.
            last_hit_by_type: u16::from(
                if player {
                    self.player_last_hit_type
                } else {
                    self.enemy_last_hit_type
                }
                .unwrap_or(0),
            ),
            source_multiple_turns: self.single_history.source[id]
                .is_some_and(|source| self.single_source_multiple_turns(source)),
            types: [first, mon.type_ids.get(1).copied().unwrap_or(first)],
        };
        let kind = crate::conversion2::resolve(input, || self.rng.next(65536) as u16)?;
        if player {
            self.player.type_ids = vec![kind];
        } else {
            self.enemy.type_ids = vec![kind];
        }
        Some([0xfd, 3, kind, 0xff])
    }

    fn conversion2_type_text(&self, player: bool, buffer: [u8; 4]) -> String {
        format!(
            "{} transformed\ninto the {} type!",
            self.present_name(player),
            TYPE_NAMES[usize::from(buffer[2])]
        )
    }

    /// Planning callers retain their existing immediate mechanics API. Actual
    /// live execution enters the native carrier before attackstring/ppreduce.
    pub(in crate::battle) fn eager_conversion2(
        &mut self,
        dex: &Pokedex,
        steps: &mut Vec<Step>,
        ctx: &mut native_action::ActionContext,
    ) {
        if ctx.marker & (native_pp::NO_ATTACK_STRING | native_action::ATTACKSTRING_PRINTED) == 0 {
            ctx.marker |= native_action::ATTACKSTRING_PRINTED;
            steps.push(Step::NativeText {
                string_id: 4,
                text: format!(
                    "{} used\n{}!",
                    self.present_name(ctx.player),
                    self.move_label(&ctx.current)
                ),
                suffix: Vec::new(),
            });
        }
        ctx.pp(
            self,
            dex.move_(&ctx.current).expect("Conversion 2 move"),
            false,
        );
        if let Some(buffer) = self.resolve_single_conversion2(dex, ctx.player) {
            self.native_single_move_result(0);
            steps.push(Step::AnimationDamage(0));
            steps.push(Step::CallerAnimation {
                player: ctx.player,
                target: ctx.target,
                move_name: ctx.current.clone(),
            });
            steps.push(Step::NativeText {
                string_id: 73,
                text: self.conversion2_type_text(ctx.player, buffer),
                suffix: Vec::new(),
            });
        } else {
            self.native_single_move_result(0x20);
            steps.push(Step::NativeText {
                string_id: 229,
                text: "But it failed!".into(),
                suffix: Vec::new(),
            });
        }
    }

    pub(super) fn conversion2_script(
        &mut self,
        p: &mut Present,
        dex: &Pokedex,
    ) -> Option<Vec<Step>> {
        if self.present_exec(p) != 0 {
            return None;
        }
        let mut c = p.conversion2.take().expect("actual C2 script carrier");
        let mut next = None;
        match c.pc {
            Pc::AttackString => {
                if p.context.marker
                    & (native_pp::NO_ATTACK_STRING | native_action::ATTACKSTRING_PRINTED)
                    == 0
                {
                    p.context.marker |= native_action::ATTACKSTRING_PRINTED;
                    let text = format!(
                        "{} used\n{}!",
                        self.present_name(p.context.player),
                        self.move_label(&p.context.current)
                    );
                    self.present_register(
                        p,
                        Controller::Print(4, text),
                        SharedController::WaitTextPrinter,
                    );
                }
                c.pc = Pc::Pp;
            }
            Pc::Pp => {
                self.present_pp(p, dex);
                c.pc = Pc::Resolve;
            }
            Pc::Resolve => {
                c.pc = if let Some(buffer) = self.resolve_single_conversion2(dex, p.context.player)
                {
                    c.type_buffer = Some(buffer);
                    Pc::AttackAnimation
                } else {
                    Pc::FailedPause
                };
            }
            Pc::AttackAnimation => {
                if self.anim_on {
                    self.present_register(
                        p,
                        Controller::HandleMove,
                        SharedController::MoveAnimation,
                    );
                    c.pc = Pc::WaitAnimation;
                } else {
                    c.counter = 0;
                    c.pc = Pc::AnimationPause;
                }
            }
            Pc::AnimationPause | Pc::FailedPause => {
                c.counter += 1;
                if c.counter >= 32 {
                    c.counter = 0;
                    c.pc = if c.pc == Pc::AnimationPause {
                        Pc::AnimationReturn
                    } else {
                        Pc::SetFailed
                    };
                }
            }
            Pc::AnimationReturn => c.pc = Pc::WaitAnimation,
            Pc::WaitAnimation => c.pc = Pc::PrintType,
            Pc::PrintType => {
                let text = self.conversion2_type_text(
                    p.context.player,
                    c.type_buffer.expect("frozen PREPARE_TYPE_BUFFER"),
                );
                self.present_register(
                    p,
                    Controller::Print(73, text),
                    SharedController::WaitTextPrinter,
                );
                c.pc = Pc::WaitMessage;
            }
            Pc::SetFailed => {
                p.flags |= 0x20;
                c.pc = Pc::ResultMessage;
            }
            Pc::ResultMessage => {
                self.present_register(
                    p,
                    Controller::Print(229, "But it failed!".into()),
                    SharedController::WaitTextPrinter,
                );
                c.pc = Pc::WaitMessage;
            }
            Pc::WaitMessage => {
                c.counter += 1;
                if c.counter >= 64 {
                    c.counter = 0;
                    c.pc = Pc::GotoMoveEnd;
                }
            }
            Pc::GotoMoveEnd => c.pc = Pc::MoveEnd,
            Pc::MoveEnd => {
                self.native_single_move_result(p.flags);
                next = Some(vec![Step::FinishChosenAction(Box::new(p.context.clone()))]);
            }
        }
        p.conversion2 = Some(c);
        next
    }

    fn conversion2_main_movie(&self, p: &Present) -> crate::move_anim::MoveAnim<'static> {
        let actor = p.context.player;
        let target = p.context.target == 0;
        let db = firered_data::move_anims::MoveAnimsDb::shared();
        let mut anim = if let Some((owned, sprites)) =
            self.studio_animations.get(&p.context.current)
        {
            let mut anim =
                crate::move_anim::MoveAnim::from_owned(owned.clone(), "PREVIEW", actor, target, 0)
                    .expect("owned C2 animation");
            anim.preview_sprites = Some(sprites.clone());
            anim
        } else {
            crate::move_anim::MoveAnim::new(
                db,
                self.move_animation_source(&p.context.current),
                actor,
                target,
                0,
            )
            .expect("original C2 animation")
        };
        anim.preview_icons = self.studio_icons.clone();
        anim.species = [self.player.species.clone(), self.enemy.species.clone()];
        anim.bind_substitute_pictures([
            self.shown_substitute(true),
            self.shown_substitute(false),
            false,
            false,
        ]);
        anim.move_power = 0;
        anim.move_damage = 0;
        anim
    }

    fn conversion2_movie_callback(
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
        for cue in &anim.sfx_log[sfx..] {
            self.pending_sfx.push(crate::sfx::SfxRequest::panned(
                cue.song as u16,
                cue.pan as i8,
                crate::sfx::SfxSource::MoveAnim,
            ));
        }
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

    pub(super) fn conversion2_controller(&mut self, p: &mut Present, id: usize) {
        let mut c = p.conversion2.take().expect("C2 owns the move controller");
        match p.controllers[id].clone() {
            Controller::HandleMove => {
                if self.native_se_playing {
                    c.sound_timer[id] = c.sound_timer[id].wrapping_add(1);
                    if c.sound_timer[id] < 30 {
                        p.conversion2 = Some(c);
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
                    self.move_anim = Some(self.conversion2_main_movie(p));
                    c.movie = Some(Movie::Main);
                    p.controllers[id] = Controller::DoMove(2);
                }
            }
            Controller::DoMove(2) => {
                let mut anim = self.move_anim.take().expect("actual C2 Main callback");
                if self.conversion2_movie_callback(&mut anim, p, Callback::MainScript) {
                    self.present_main_tail = Some(Box::new(anim));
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
            _ => unreachable!("C2 movie controller only"),
        }
        p.conversion2 = Some(c);
    }

    pub(super) fn conversion2_animation_tail(&mut self, p: &mut Present) {
        let mut c = p.conversion2.take().expect("C2 callback tail");
        if let Some(mut anim) = self.present_main_tail.take() {
            self.conversion2_movie_callback(&mut anim, p, Callback::MainTail);
        }
        if let Some(mut anim) = self.move_anim.take() {
            let callback = if c.movie == Some(Movie::Special) {
                Callback::SpecialTail
            } else {
                Callback::MainTail
            };
            if self.conversion2_movie_callback(&mut anim, p, callback) {
                c.movie = None;
            } else {
                self.move_anim = Some(anim);
            }
        }
        self.sync_low_hp_sound();
        p.conversion2 = Some(c);
    }
}
