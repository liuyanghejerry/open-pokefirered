//! BattleScript_ThrowBall -> TrainerBallBlock (037335f4 scripts_2.s:54,116).
//! The selected item has no MoveEnd: its original terminal is finishaction.
//! Printer/controller acknowledgements, the Special VM and each waitmessage
//! remain separate owners. In particular DoingBattleAnim may clear before
//! Special_BallThrow's task/free-gfx tail has returned.
use super::*;
use crate::battle_sendout::Controller as SharedController;

#[cfg(test)]
#[path = "trainer_ball_tests.rs"]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pc {
    Used,
    HandleThrow,
    WaitUsed,
    Blocked,
    WaitBlocked,
    Thief,
    WaitThief,
    Finish,
}
#[derive(Clone, Debug)]
enum Controller {
    Idle,
    Print(u16, String),
    Printer,
    Throw,
    Special,
}
pub(super) struct TrainerBall {
    ball: String,
    kind: crate::ball_anim::BallKind,
    pc: Pc,
    controller: Controller,
    local_exec: u32,
    counter: u16,
    movie: bool,
    // Observation of the real last Special callback, retained after the VM
    // returns. This receipt never participates in script/controller gates.
    last_animation: Option<serde_json::Value>,
}

impl Battle {
    /// ItemUse rejects before RemoveBagItem and before selecting an action.
    /// The field supplies the actual party+PC capacity; Battle does not infer
    /// an available box from the six active-party records.
    pub(crate) fn set_capture_storage_full(&mut self, full: bool) {
        self.capture_storage_full = full;
    }

    pub(super) fn start_trainer_ball(&mut self, dex: &Pokedex, ball: String) {
        let kind = crate::ball_anim::BallKind::from_item_with_effect(
            &ball,
            self.studio_item_effects
                .get(&ball)
                .and_then(Option::as_ref)
                .or_else(|| dex.item_effect(&ball)),
        );
        // Freeze the remaining selected action once. No enemy UseMove or PP
        // command is executed by this deferred queue construction.
        self.script = self.begin_live_turn(dex, &TypeChart::load(), "STRUGGLE", false);
        self.script_pos = 0;
        self.begin_single_action(0, action_finished::Kind::Item);
        self.native_single_action_actor(0);
        // HandleAction_UseItem -> ClearFuryCutterDestinyBondGrudge (original
        // battle_main.c:4155, battle_util.c:3041). This belongs to the actual
        // admitted actor, after choices and before the first ball opcode;
        // neither cancelled Bag input nor capacity refusal reaches it.
        self.fury_count = 0;
        self.player_destiny = false;
        self.player_grudge = false;
        self.phase = BattlePhase::Resolving { t: 0 };
        self.native_text = None;
        self.trainer_ball = Some(TrainerBall {
            ball,
            kind,
            pc: Pc::Used,
            controller: Controller::Idle,
            local_exec: 0,
            counter: 0,
            movie: false,
            last_animation: None,
        });
    }

    fn trainer_ball_exec(&self, p: &TrainerBall) -> u32 {
        self.native_sendout
            .as_ref()
            .map_or(p.local_exec, |n| n.owner.state.exec_mask)
    }
    fn trainer_ball_register(
        &mut self,
        p: &mut TrainerBall,
        c: Controller,
        shared: SharedController,
    ) {
        assert!(matches!(p.controller, Controller::Idle));
        p.controller = c;
        if let Some(n) = &mut self.native_sendout {
            n.owner.state.exec_mask |= 1;
            n.owner.state.completed_mask &= !1;
            n.owner.state.controllers[0] = shared;
        } else {
            p.local_exec |= 1;
        }
    }
    fn trainer_ball_ack(&mut self, p: &mut TrainerBall) {
        p.controller = Controller::Idle;
        if let Some(n) = &mut self.native_sendout {
            n.owner.state.exec_mask &= !1;
            n.owner.state.completed_mask |= 1;
            n.owner.state.controllers[0] = SharedController::RunCommand;
        } else {
            p.local_exec &= !1;
        }
    }
    fn trainer_ball_script(&mut self, p: &mut TrainerBall, dex: &Pokedex) -> bool {
        if self.trainer_ball_exec(p) != 0 {
            return false;
        }
        match p.pc {
            Pc::Used => {
                let items = self.studio_items.as_deref().unwrap_or_else(|| dex.items());
                let text = format!(
                    "{} used\n{}!",
                    self.player_name,
                    items.display_name(&p.ball)
                );
                self.trainer_ball_register(
                    p,
                    Controller::Print(257, text),
                    SharedController::WaitTextPrinter,
                );
                p.pc = Pc::HandleThrow;
            }
            Pc::HandleThrow => {
                self.trainer_ball_register(p, Controller::Throw, SharedController::MoveAnimation);
                p.pc = Pc::WaitUsed;
            }
            Pc::WaitUsed | Pc::WaitBlocked | Pc::WaitThief => {
                p.counter += 1;
                if p.counter >= 64 {
                    p.counter = 0;
                    p.pc = match p.pc {
                        Pc::WaitUsed => Pc::Blocked,
                        Pc::WaitBlocked => Pc::Thief,
                        _ => Pc::Finish,
                    };
                }
            }
            Pc::Blocked => {
                self.trainer_ball_register(
                    p,
                    Controller::Print(259, "The TRAINER blocked the BALL!".into()),
                    SharedController::WaitTextPrinter,
                );
                p.pc = Pc::WaitBlocked;
            }
            Pc::Thief => {
                self.trainer_ball_register(
                    p,
                    Controller::Print(260, "Don't be a thief!".into()),
                    SharedController::WaitTextPrinter,
                );
                p.pc = Pc::WaitThief;
            }
            Pc::Finish => {
                self.single_action_owner
                    .script_end(action_finished::Terminal::FinishAction);
                self.script
                    .insert(self.script_pos, Step::FinishSingleAction);
                self.phase = BattlePhase::Resolving { t: 0 };
                self.apply_step_text();
                return true;
            }
        }
        false
    }
    fn trainer_ball_movie_tail(&mut self, p: &mut TrainerBall) {
        if !p.movie {
            return;
        }
        let mut anim = self.move_anim.take().expect("live trainer ball Special VM");
        let sfx = anim.sfx_log.len();
        let alive = anim.native_special_cb2_shared(&mut self.rng);
        p.last_animation = anim.trainer_ball_projection();
        for cue in &anim.sfx_log[sfx..] {
            self.pending_sfx.push(crate::sfx::SfxRequest::panned(
                cue.song as u16,
                cue.pan as i8,
                crate::sfx::SfxSource::MoveAnim,
            ));
        }
        if alive {
            self.move_anim = Some(anim);
        } else {
            p.movie = false;
        }
    }
    pub(super) fn tick_trainer_ball(&mut self, dex: &Pokedex) -> bool {
        // BattleScript_PrintFullBox is a selection script, not a turn. Its
        // paragraph printer is completed by real A/B input in native CB2.
        if self.safari_capacity_message {
            self.frame += 1;
            if self.native_text.as_ref().is_some_and(|t| t.complete()) {
                self.safari_capacity_message = false;
                self.native_text = None;
                self.prompt();
                self.phase = BattlePhase::Menu;
            }
            return true;
        }
        let Some(mut p) = self.trainer_ball.take() else {
            return false;
        };
        self.frame += 1;
        if self.trainer_ball_script(&mut p, dex) {
            return true;
        }
        match p.controller.clone() {
            Controller::Idle => {}
            Controller::Print(id, text) => {
                self.put_native_message(id, text, &[]);
                p.controller = Controller::Printer;
            }
            Controller::Printer => {
                if let Some(t) = &mut self.native_text {
                    t.controller();
                }
                if self.native_text.as_ref().is_some_and(|t| t.complete()) {
                    self.trainer_ball_ack(&mut p);
                }
            }
            Controller::Throw => {
                let db = firered_data::move_anims::MoveAnimsDb::shared();
                let mut anim =
                    crate::move_anim::MoveAnim::from_label(db, "Special_BallThrow", true, false, 0)
                        .expect("original Special_BallThrow");
                anim.species = [self.player.species.clone(), self.enemy.species.clone()];
                anim.preview_icons = self.studio_icons.clone();
                anim.bind_trainer_ball(p.kind);
                self.move_anim = Some(anim);
                p.movie = true;
                p.controller = Controller::Special;
            }
            Controller::Special => {
                // CompleteOnSpecialAnimDone: OR, not an EOF-only barrier.
                if self
                    .move_anim
                    .as_ref()
                    .is_none_or(|a| !a.trainer_ball_doing() || a.is_done())
                {
                    self.trainer_ball_ack(&mut p);
                }
            }
        }
        // Native Special callback runs after the ascending controller pass,
        // including the same CB2 that launches it and its post-ACK tail.
        self.trainer_ball_movie_tail(&mut p);
        self.trainer_ball = Some(p);
        true
    }
    pub(super) fn trainer_ball_projection(&self) -> Option<serde_json::Value> {
        self.trainer_ball.as_ref().map(|p|serde_json::json!({"ball":p.ball,"pc":format!("{:?}",p.pc),
            "controller":format!("{:?}",p.controller),"exec":self.trainer_ball_exec(p),"counter":p.counter,
            "movie":p.movie,"native_text":self.native_text_debug(),
            "animation":self.move_anim.as_ref().and_then(|a|a.trainer_ball_projection()).or_else(||p.last_animation.clone())}))
    }
}
