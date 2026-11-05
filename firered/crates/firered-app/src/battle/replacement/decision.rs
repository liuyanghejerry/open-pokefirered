//! HandleFaintedMon's wild use-next question, with the existing printer,
//! controller and native YES/NO window. A decision never selects a new turn.
use super::{Battle, Command, Phase, Reason, Replacement, Step};
use crate::battle::{action_finished, BattleOutcome};
use dotzuki_renderer::input::{GbButton, InputState};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum CommandPhase {
    #[default]
    Print,
    Reset,
    Create,
    Input,
    Branch,
    Run,
    Failure,
    Return,
}

#[derive(Default)]
pub(super) struct Decision {
    phase: CommandPhase,
    cursor: usize,
    escaped: bool,
}

impl Decision {
    pub(super) fn cursor(&self) -> Option<usize> {
        (self.phase == CommandPhase::Input).then_some(self.cursor)
    }
    pub(super) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"phase":format!("{:?}",self.phase),"cursor":self.cursor,"escaped":self.escaped})
    }
}

impl Battle {
    pub(super) fn tick_single_faint_decision(&mut self, r: &mut Replacement, input: &InputState) {
        use CommandPhase as P;
        r.decision.phase = match r.decision.phase {
            P::Print => {
                if r.reason == Reason::ShiftOffer {
                    let name: String = self.enemy_queue[r.slot].display_name().chars().take(10).collect();
                    self.put_native_message_pages(282, &[
                        format!("{} is\nabout to use {name}.", self.trainer_name),
                        format!("Will {} change\nPOKéMON?", self.player_name),
                    ]);
                } else {
                    self.put_native_message(337, "Use next POKéMON?".into(), &[]);
                }
                self.emit_single_replacement(r, Command::Text);
                P::Reset
            }
            P::Reset => P::Create,
            P::Create => {
                r.decision.cursor = 0;
                P::Input
            }
            P::Input => {
                // Cmd_yesnobox uses two independent direction tests, then B
                // before A. Held keys and the creating frame are not consumed.
                let select = crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT);
                if input.is_just_pressed(GbButton::Up) && r.decision.cursor != 0 {
                    r.decision.cursor = 0;
                    self.pending_sfx.push(select.clone());
                }
                if input.is_just_pressed(GbButton::Down) && r.decision.cursor == 0 {
                    r.decision.cursor = 1;
                    self.pending_sfx.push(select.clone());
                }
                if input.is_just_pressed(GbButton::B) || input.is_just_pressed(GbButton::A) {
                    if input.is_just_pressed(GbButton::B) {
                        r.decision.cursor = 1;
                    }
                    self.pending_sfx.push(select);
                    P::Branch
                } else {
                    P::Input
                }
            }
            P::Branch => {
                if r.decision.cursor == 0 || r.reason == Reason::ShiftOffer {
                    P::Return
                } else {
                    P::Run
                }
            }
            P::Run => {
                r.decision.escaped = self.try_single_escape();
                if r.decision.escaped {
                    P::Return
                } else {
                    P::Failure
                }
            }
            P::Failure => {
                self.put_native_message(274, "Can't escape!".into(), &[0xfb]);
                self.emit_single_replacement(r, Command::Text);
                P::Return
            }
            P::Return => {
                r.phase = Phase::Done;
                P::Return
            }
        };
    }

    pub(super) fn finish_single_faint_decision(&mut self, r: &Replacement, steps: &mut Vec<Step>) {
        if r.reason == Reason::ShiftOffer {
            if r.decision.cursor == 0 {
                steps.push(Step::ChooseSingleShift);
            }
            steps.extend([
                Step::ReplaceSingleFainted { player: false, slot: r.slot },
                Step::SingleReplacementEntry { player: false },
            ]);
            return;
        }
        if !r.decision.escaped {
            steps.extend([
                Step::ChooseSingleReplacement,
                Step::SingleReplacementEntry { player: true },
            ]);
            return;
        }
        // TryRunFromBattle sets gCurrentTurnActionNumber to gBattlersCount:
        // no more selected slots, replacement choices or residuals execute.
        self.script.truncate(self.script_pos + 1);
        self.single_replacement.spikes_return = None;
        self.single_pending_outcome = Some(BattleOutcome::Ran);
        self.single_try_finish_returned = true;
        self.single_pending_faints = [false; 2];
        if self
            .single_action_owner
            .pending()
            .is_some_and(|t| t.stage == action_finished::Stage::Script)
        {
            self.single_action_owner
                .script_end(action_finished::Terminal::End2);
        }
        steps.extend([Step::FinishSingleAction, Step::FinishSingleTurn]);
    }

    pub(in crate::battle) fn single_faint_decision_cursor(&self) -> Option<usize> {
        self.single_replacement
            .active
            .as_ref()
            .and_then(|r| r.decision.cursor())
    }
}
