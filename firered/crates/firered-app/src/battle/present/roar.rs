//! EffectRoar's two accuracy commands and SuccessForceOut continuation.
use super::{
    native_action, native_pp, Battle, Controller, Pokedex, Present, SharedController, Step,
    NO_EFFECT,
};
use crate::battle::forced_switch::Selection;

#[derive(Clone, Copy, Debug)]
enum Pc {
    AttackString,
    Pp,
    SuctionCups,
    Roots,
    NoCalc,
    Accuracy,
    Select,
    Animation,
    PauseAnimation,
    ReturnAnimation,
    WaitAnimation,
    PauseFailure,
    SetFailed,
    Caption,
    WaitMessage,
    Finish,
}
#[derive(Clone)]
pub(super) struct Roar {
    pc: Pc,
    wait: u8,
    message: Option<u16>,
    failed: bool,
    selected: Option<Selection>,
}
impl Roar {
    pub(super) fn phase(&self) -> String {
        format!("{:?}", self.pc)
    }
    pub(super) fn projection(&self) -> serde_json::Value {
        serde_json::json!({"wait":self.wait,"message":self.message,"failed":self.failed,
            "selected":self.selected.map(|s|format!("{s:?}"))})
    }
    fn reject(&mut self, message: Option<u16>, failed: bool) {
        self.message = message;
        self.failed = failed;
        self.pc = Pc::PauseFailure;
    }
}
impl Present {
    pub(in crate::battle) fn roar(b: &Battle, context: native_action::ActionContext) -> Self {
        let mut p = Self::new(b, context);
        p.flags = b.single_move_registers.result;
        p.miss = p.context.protected.then_some(1);
        p.roar = Some(Roar {
            pc: Pc::AttackString,
            wait: 0,
            message: None,
            failed: false,
            selected: None,
        });
        p
    }
}
impl Battle {
    fn roar_accuracy(&mut self, p: &mut Present, dex: &Pokedex) -> bool {
        let tutorial =
            self.has_first_battle_tutorial() && p.context.player && self.oak_pages_shown & 2 == 0;
        let hit = tutorial
            || self.is_pokedude()
            || (!p.context.protected
                && self.future_accuracy_hits(dex, p.context.player, &p.context.current));
        if !hit || p.flags & NO_EFFECT != 0 {
            if !hit {
                p.flags |= 1;
                p.miss = Some(if p.context.protected { 1 } else { 0 });
            }
            self.native_single_move_result(p.flags);
            self.native_single_clear_incoming(p.context.target);
            return false;
        }
        // JumpIfMoveFailed queries ABSORBING on a hit. Neither Normal phasing
        // move is absorbed, but the ability register still records the query.
        let target = if p.context.target == 0 {
            &self.player
        } else {
            &self.enemy
        };
        self.native_last_used_ability = native_action::ability_id(target.ability.as_deref());
        p.context.last_used_ability = self.native_last_used_ability;
        true
    }

    fn roar_caption(&self, p: &Present, message: Option<u16>) -> (u16, String) {
        let target = self.present_name(p.context.target == 0);
        match message {
            Some(204) => (204, format!("{target} anchors\nitself with SUCTION CUPS!")),
            Some(181) => (181, format!("{target} anchored\nitself with its roots!")),
            _ if p.flags & 1 != 0 => self.present_failure_text(p),
            _ => (229, "But it failed!".into()),
        }
    }

    pub(super) fn roar_script(&mut self, p: &mut Present, dex: &Pokedex) -> Option<Vec<Step>> {
        if self.present_exec(p) != 0 {
            return None;
        }
        let mut r = p.roar.take().unwrap();
        let mut next = None;
        match r.pc {
            Pc::AttackString => {
                if p.context.marker
                    & (native_pp::NO_ATTACK_STRING | native_action::ATTACKSTRING_PRINTED)
                    == 0
                {
                    p.context.marker |= native_action::ATTACKSTRING_PRINTED;
                    self.present_register(
                        p,
                        Controller::Print(
                            4,
                            format!(
                                "{} used\n{}!",
                                self.present_name(p.context.player),
                                self.move_label(&p.context.current)
                            ),
                        ),
                        SharedController::WaitTextPrinter,
                    );
                }
                r.pc = Pc::Pp;
            }
            Pc::Pp => {
                self.present_pp(p, dex);
                r.pc = Pc::SuctionCups;
            }
            Pc::SuctionCups => {
                let target = if p.context.target == 0 {
                    &self.player
                } else {
                    &self.enemy
                };
                if target.ability.as_deref() == Some("SUCTION_CUPS") {
                    self.native_last_used_ability = native_action::ability_id(Some("SUCTION_CUPS"));
                    p.context.last_used_ability = self.native_last_used_ability;
                    r.reject(Some(204), false);
                } else {
                    r.pc = Pc::Roots;
                }
            }
            Pc::Roots => {
                if if p.context.target == 0 {
                    self.player_ingrain
                } else {
                    self.enemy_ingrain
                } {
                    r.reject(Some(181), false);
                } else {
                    r.pc = Pc::NoCalc;
                }
            }
            Pc::NoCalc => {
                if self.present_no_calc_accuracy(p) {
                    r.pc = Pc::Accuracy;
                } else {
                    r.reject(None, true);
                }
            }
            Pc::Accuracy => {
                if self.roar_accuracy(p, dex) {
                    r.pc = Pc::Select;
                } else {
                    r.reject(None, false);
                }
            }
            Pc::Select => {
                r.selected = self.select_single_forced_switch(dex, p.context.target == 0);
                if r.selected.is_some() {
                    r.pc = Pc::Animation;
                } else {
                    r.reject(None, true);
                }
            }
            Pc::Animation => {
                if self.anim_on && p.flags & NO_EFFECT == 0 {
                    self.present_register(
                        p,
                        Controller::HandleMove,
                        SharedController::MoveAnimation,
                    );
                    r.pc = Pc::WaitAnimation;
                } else {
                    r.pc = Pc::PauseAnimation;
                }
            }
            Pc::PauseAnimation => {
                r.wait += 1;
                if r.wait == 32 {
                    r.wait = 0;
                    r.pc = Pc::ReturnAnimation;
                }
            }
            Pc::ReturnAnimation => r.pc = Pc::WaitAnimation,
            Pc::WaitAnimation => {
                let selection = r.selected.expect("successful force-out");
                let finish = if selection == Selection::Wild {
                    Step::FinishSingleForcedExit
                } else {
                    Step::FinishChosenAction(Box::new(p.context.clone()))
                };
                next = Some(vec![
                    Step::ForceSingleSwitch {
                        player: p.context.target == 0,
                        selection,
                    },
                    finish,
                ]);
            }
            Pc::PauseFailure => {
                r.wait += 1;
                if r.wait == 32 {
                    r.wait = 0;
                    r.pc = if r.failed { Pc::SetFailed } else { Pc::Caption };
                }
            }
            Pc::SetFailed => {
                p.flags |= 32;
                self.native_single_move_result(p.flags);
                r.pc = Pc::Caption;
            }
            Pc::Caption => {
                let (id, text) = self.roar_caption(p, r.message);
                self.present_register(
                    p,
                    Controller::Print(id, text),
                    SharedController::WaitTextPrinter,
                );
                r.pc = Pc::WaitMessage;
            }
            Pc::WaitMessage => {
                r.wait += 1;
                if r.wait == 64 {
                    r.wait = 0;
                    r.pc = Pc::Finish;
                }
            }
            Pc::Finish => next = Some(vec![Step::FinishChosenAction(Box::new(p.context.clone()))]),
        }
        p.roar = Some(r);
        next
    }

    pub(in crate::battle) fn eager_roar(
        &mut self,
        dex: &Pokedex,
        steps: &mut Vec<Step>,
        context: &mut native_action::ActionContext,
    ) {
        steps.extend(context.attack_string(self));
        context.pp(self, dex.move_(&context.current).unwrap(), false);
        let mut p = Present::roar(self, context.clone());
        // Reuse the command owner for all rule checks; no controller or frame
        // is advanced by this legacy synchronous planning interface.
        p.roar.as_mut().unwrap().pc = Pc::SuctionCups;
        loop {
            self.roar_script(&mut p, dex);
            let r = p.roar.as_ref().unwrap();
            if matches!(r.pc, Pc::PauseFailure) {
                if r.failed {
                    p.flags |= 32;
                    self.native_single_move_result(p.flags);
                }
                let (id, text) = self.roar_caption(&p, r.message);
                steps.push(Step::NativeText {
                    string_id: id,
                    text,
                    suffix: Vec::new(),
                });
                break;
            }
            if matches!(r.pc, Pc::Animation) {
                steps.push(Step::CallerAnimation {
                    player: context.player,
                    target: context.target,
                    move_name: context.current.clone(),
                });
                steps.extend(
                    self.complete_single_forced_switch(context.target == 0, r.selected.unwrap()),
                );
                if r.selected != Some(Selection::Wild) {
                    // The legacy planner resolves effects synchronously. It
                    // shares the hazard rule and existing faint/EXP owner;
                    // the live script never takes this precomputed path.
                    let player = context.target == 0;
                    assert!(matches!(
                        steps.pop(),
                        Some(Step::SingleReplacementEntry { .. })
                    ));
                    let mon = if player { &self.player } else { &self.enemy };
                    let bill = self.spikes_bill(
                        mon,
                        if player {
                            self.enemy_spikes
                        } else {
                            self.player_spikes
                        },
                        dex,
                    );
                    if bill != 0 {
                        self.single_passive_hp_packet(i32::from(bill));
                        let mon = if player {
                            &mut self.player
                        } else {
                            &mut self.enemy
                        };
                        mon.hp = mon.hp.saturating_sub(bill);
                        if player {
                            self.party[0].hp = mon.hp;
                        }
                        steps.push(Step::ShowText(format!(
                            "{} is hurt by SPIKES!",
                            self.present_name(player)
                        )));
                    }
                    let mon = if player { &self.player } else { &self.enemy };
                    if mon.hp == 0 {
                        steps.push(Step::FaintNamed {
                            is_player: player,
                            name: self.present_name(player),
                            species: mon.species.clone(),
                        });
                        self.faint_tail(dex, !player, false, true, steps);
                    } else {
                        steps.extend(self.switchin_lines(player).into_iter().map(Step::ShowText));
                    }
                }
                break;
            }
        }
        *context = p.context;
    }
}
