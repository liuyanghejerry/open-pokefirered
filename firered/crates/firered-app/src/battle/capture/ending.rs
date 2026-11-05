//! SuccessBallThrow's givecaughtmon, goto, outcome write and outer runner.
//! Once CAUGHT is set, RunTurnActionsFunctions overrides both selected slots
//! with ActionFinished. HandleEndTurn_FinishBattle then executes finishturn
//! before its following callback starts the fade.
use super::super::{Battle, BattleOutcome, Step};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::battle) enum Ending {
    #[default]
    Script,
    Actions(usize),
    FinishTurn,
    FinishBattle,
    Fade,
}

impl Ending {
    pub(in crate::battle) fn ready(self) -> bool {
        matches!(self, Self::Script | Self::Fade)
    }
}

impl Battle {
    pub(in crate::battle) fn tick_caught_ending(&mut self) -> bool {
        if self.caught_ending == Ending::Script
            && !matches!(
                self.script.get(self.script_pos),
                Some(Step::GiveCaughtMon | Step::CaughtPcDone | Step::CaughtOutcome)
            )
        {
            return false;
        }
        self.frame += 1;
        match self.caught_ending {
            Ending::Actions(slot) => {
                // This is the outer runner, not a script opcode: there is no
                // controller barrier and no TryFinish/EXP/residual pass.
                self.finish_single_outcome_action(slot);
                self.safari_caught_action_finished(slot);
                self.caught_ending = if slot == 0 {
                    Ending::Actions(1)
                } else if matches!(
                    self.turn_actions.at(2),
                    super::super::turn_actions::Action::TryFinish
                        | super::super::turn_actions::Action::Finished
                ) {
                    // ActionFinished reads the next raw action even when
                    // the two active battlers are exhausted. This EWRAM
                    // slot can still contain the previous double's action.
                    Ending::FinishBattle
                } else {
                    Ending::FinishTurn
                };
            }
            Ending::FinishTurn => {
                // A nonterminal retained action makes FinishBattle dispatch
                // the pending finishturn under the normal controller barrier.
                // That command sets FINISHED; the next callback starts fade.
                if !self.caught_command_busy() {
                    self.caught_ending = Ending::FinishBattle;
                }
            }
            Ending::FinishBattle => {
                // HandleEndTurn_FinishBattle; Game owns BeginFastPaletteFade
                // and the existing FreeResetData / ReturnFromBattle callbacks.
                self.caught_ending = Ending::Fade;
            }
            Ending::Fade => {}
            Ending::Script => {
                // HandleAction_RunBattleScript samples all controller bits
                // before issuing one opcode. A CB2 ACK grants the NEXT CB1.
                if self.caught_command_busy() {
                    return true;
                }
                match self.script[self.script_pos] {
                    Step::GiveCaughtMon => {
                        self.caught_delivery_requested = true;
                        self.script_pos += 1;
                        if self.caught_skip_pc_message
                            && matches!(self.script.get(self.script_pos), Some(Step::ShowText(_)))
                        {
                            // Naming already displayed the PC message and
                            // branched to CaughtPokemonSkipNickname's give.
                            self.script_pos += 2;
                        }
                        // Game places the actual party/PC record this frame.
                        // No following script command runs on this callback.
                    }
                    Step::CaughtPcDone => self.script_pos += 1,
                    Step::CaughtOutcome => {
                        self.outcome = Some(BattleOutcome::Caught);
                        self.safari_caught_outcome();
                        self.caught_ending = Ending::Actions(0);
                    }
                    _ => unreachable!(),
                }
            }
        }
        true
    }

    fn caught_command_busy(&self) -> bool {
        self.native_sendout
            .as_ref()
            .is_some_and(|n| n.owner.state.exec_mask != 0)
            || self
                .native_text
                .as_ref()
                .is_some_and(|text| !text.complete())
    }
}
