//! BattleScript_EffectBatonPass: animation, mandatory choice, then switch.
//! The move animation withdraws the user; Cmd_returntoball emits TRUE.
//! finish owns the return through entry effects and Current=NONE moveend.
use super::{move_animation::AnimationPart, Reason, Selection};
use crate::double_battle::{
    battler_index, Action, DoubleBattle, DoubleStrikePhase, LiveDoubleStrike, Side,
};
use crate::{game::BattleLearnPage, move_anim::MoveAnim};
use dotzuki_renderer::input::InputState;
use firered_data::{MoveData, Pokedex};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    AttackString,
    Admission,
    NoAnimationPause(u8),
    Animation(AnimationPart),
    Controller(AnimationPart),
    Choose,
    AwaitChoice,
    Commit,
    Replacement,
}

pub(in crate::double_battle) struct Pass {
    action: Action,
    mv: MoveData,
    phase: Phase,
    selected: Option<Selection>,
    substitute: bool,
    animation: Option<MoveAnim<'static>>,
}

impl Pass {
    pub(in crate::double_battle) fn roles(&self) -> (&Action, Side, usize) {
        (&self.action, self.action.side, self.action.slot)
    }

    pub(in crate::double_battle) fn projection(&self) -> serde_json::Value {
        serde_json::json!({"phase":format!("{:?}",self.phase),
            "attacker":battler_index(self.action.side,self.action.slot),
            "reserve":self.selected.map(|s|s.reserve)})
    }
}

impl DoubleBattle {
    pub(in crate::double_battle) fn execute_baton_pass(
        &mut self,
        action: &Action,
        mv: &MoveData,
        dex: &Pokedex,
    ) {
        if !self.live_action_callbacks || !self.replacement.connected {
            if !self.baton_pass_switch(action.side, action.slot, dex) {
                self.native_but_it_failed();
            }
            return;
        }
        let position = self
            .messages
            .len()
            .checked_sub(1)
            .expect("Baton Pass attack string");
        let printer = BattleLearnPage::new_script_wait(
            &self.messages[position].replace('\n', "\\n"),
            1,
            crate::game::text_speed_per_char(self.text_speed) as usize,
        );
        let mut page = LiveDoubleStrike::new_page(position, printer, None);
        page.phase = DoubleStrikePhase::BatonPass;
        page.baton_pass = Some(Pass {
            action: action.clone(),
            mv: mv.clone(),
            phase: Phase::AttackString,
            selected: None,
            substitute: false,
            animation: None,
        });
        self.live_strike = Some(page);
    }

    fn start_baton_pass_animation(&self, pass: &mut Pass, part: AnimationPart) {
        let actor = battler_index(pass.action.side, pass.action.slot);
        pass.animation =
            self.replacement_move_animation(&pass.action, &pass.mv, actor, part, false);
        pass.phase = Phase::Animation(part);
    }

    /// Only required_party's successful SEND OUT command supplies this row.
    /// Selecting or viewing a member never installs it or cures the passer.
    pub(in crate::double_battle) fn accept_baton_pass_receiver(&mut self, reserve: usize) -> bool {
        let Some(pass) = self
            .live_strike
            .as_mut()
            .and_then(|p| p.baton_pass.as_mut())
        else {
            return false;
        };
        if pass.phase != Phase::AwaitChoice {
            return false;
        }
        pass.selected = Some(Selection {
            side: pass.action.side,
            slot: pass.action.slot,
            reserve,
        });
        pass.phase = Phase::Commit;
        true
    }

    pub(in crate::double_battle) fn tick_baton_pass(
        &mut self,
        page: &mut LiveDoubleStrike,
        dex: &Pokedex,
        input: &InputState,
    ) {
        let mut pass = page.baton_pass.take().expect("Baton Pass owner");
        let actor = battler_index(pass.action.side, pass.action.slot);
        match pass.phase {
            Phase::AttackString => {
                let (done, sound) = page.printer.update(
                    crate::game::text_speed_per_char(self.text_speed) as usize,
                    input,
                    &mut page.se_left,
                );
                self.pending_sfx.extend(sound);
                if done {
                    pass.phase = Phase::Admission;
                }
            }
            Phase::Admission => {
                // SWITCH_IGNORE_ESCAPE_PREVENTION: Ingrain, trapping and
                // trapping abilities do not prevent a Baton Pass choice.
                let eligible = match pass.action.side {
                    Side::Player => {
                        (0..self.player_party.len()).any(|i| self.player_bench_candidate(i))
                    }
                    Side::Enemy => self.enemy_bench.iter().any(|m| m.hp > 0 && !m.is_egg),
                };
                if !eligible {
                    self.native_but_it_failed();
                    self.remove_front_message();
                    page.phase = DoubleStrikePhase::AfterHit;
                } else if !self.anim_on {
                    pass.phase = Phase::NoAnimationPause(0);
                } else {
                    pass.substitute = self.battler(pass.action.side, pass.action.slot).sub_hp > 0;
                    let part = if pass.substitute {
                        AnimationPart::SubstituteOut
                    } else {
                        AnimationPart::Move
                    };
                    self.start_baton_pass_animation(&mut pass, part);
                }
            }
            Phase::NoAnimationPause(elapsed) => {
                pass.phase = if elapsed + 1 == 32 {
                    Phase::Controller(AnimationPart::Move)
                } else {
                    Phase::NoAnimationPause(elapsed + 1)
                };
            }
            Phase::Animation(part) => {
                if self.tick_replacement_move_animation(&mut pass.animation, actor, actor) {
                    pass.phase = Phase::Controller(part);
                }
            }
            Phase::Controller(AnimationPart::SubstituteOut) => {
                self.start_baton_pass_animation(&mut pass, AnimationPart::Move)
            }
            Phase::Controller(AnimationPart::Move) if pass.substitute => {
                self.start_baton_pass_animation(&mut pass, AnimationPart::SubstituteBack)
            }
            Phase::Controller(_) => pass.phase = Phase::Choose,
            Phase::Choose => {
                if pass.action.side == Side::Player {
                    for slot in 0..2 {
                        self.store_battler(slot);
                    }
                    self.forced_replacement_slot = Some(pass.action.slot);
                    self.bench_picking = true;
                    self.bench_navigation = Default::default();
                    self.bench_t = 0;
                    self.cursor = 0;
                    self.bench_msg = None;
                    self.required_action_cursor = None;
                    self.required_refusal = false;
                    self.open_required_party_transition(self.anim_on);
                    pass.phase = Phase::AwaitChoice;
                } else {
                    let reserve = self
                        .choose_enemy_replacement(dex, pass.action.slot)
                        .expect("admitted Baton Pass reserve");
                    pass.selected = Some(Selection {
                        side: pass.action.side,
                        slot: pass.action.slot,
                        reserve,
                    });
                    pass.phase = Phase::Commit;
                }
            }
            Phase::AwaitChoice => {}
            Phase::Commit => {
                self.begin_baton_pass_return(actor);
                self.begin_native_replacement(pass.selected.unwrap(), self.anim_on);
                self.replacement.active.as_mut().unwrap().reason = Reason::BatonPass;
                pass.phase = Phase::Replacement;
            }
            Phase::Replacement => {
                if self.tick_native_replacement(page, dex, input) {
                    self.remove_front_message();
                    page.phase = DoubleStrikePhase::AfterHit;
                }
            }
        }
        page.baton_pass = Some(pass);
    }

    pub(in crate::double_battle) fn baton_pass_actor_hidden(&self, id: usize) -> bool {
        self.anim_on
            && self
                .live_strike
                .as_ref()
                .filter(|p| p.position == 0)
                .and_then(|p| p.baton_pass.as_ref())
                .is_some_and(|pass| {
                    battler_index(pass.action.side, pass.action.slot) == id
                        && matches!(
                            pass.phase,
                            Phase::Animation(AnimationPart::SubstituteBack)
                                | Phase::Controller(AnimationPart::SubstituteBack)
                                | Phase::Choose
                                | Phase::AwaitChoice
                                | Phase::Commit
                        )
                })
    }

    pub(in crate::double_battle) fn live_baton_pass_animation(
        &self,
    ) -> Option<(usize, &MoveAnim<'static>)> {
        let pass = self
            .live_strike
            .as_ref()
            .filter(|p| p.position == 0)?
            .baton_pass
            .as_ref()?;
        Some((
            battler_index(pass.action.side, pass.action.slot),
            pass.animation.as_ref()?,
        ))
    }
}
