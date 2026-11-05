//! Spikes' goto HandleFaintedMon discards the old switch/move continuation.
//! Its selected action remains live through every mandatory send-out; only
//! FaintedMonEnd executes end2. A child of TryFinish retains that old terminal.
use super::{Battle, Pokedex, Step, PLAYER_FAINTED};
use crate::battle::{action_finished::Stage, BattleOutcome};

#[derive(Clone, Copy, Debug)]
pub(super) enum Return {
    Action,
    TryFinish,
    NoAction,
}

impl Battle {
    pub(in crate::battle) fn single_spikes_faint(
        &mut self,
        dex: &Pokedex,
        player: bool,
        steps: &mut Vec<Step>,
    ) {
        if self.single_replacement.spikes_return.is_none() {
            self.single_replacement.spikes_return =
                Some(match self.single_action_owner.pending() {
                    Some(ticket) if ticket.stage == Stage::Script => Return::Action,
                    Some(_) => Return::TryFinish,
                    None => Return::NoAction,
                });
        }
        // All supported callers expose one of these typed continuations.
        // Never discard a later selected action or the turn-end owner.
        if self.single_action_active() {
            let from = self.script_pos + 1;
            let end = self.script[from..]
                .iter()
                .position(|step| {
                    matches!(
                        step,
                        Step::SingleSwitchTail
                            | Step::FinishChosenAction(_)
                            | Step::SingleFaintReplacements { .. }
                            | Step::SingleSpikesReplacements { .. }
                            | Step::ExecuteSingleAction { .. }
                            | Step::ExecuteSingleTryFinishSlot { .. }
                            | Step::FinishSingleTurn
                    )
                })
                .map(|n| from + n)
                .expect("Spikes retains its enclosing script continuation");
            assert!(
                matches!(
                    self.script[end],
                    Step::SingleSwitchTail
                        | Step::FinishChosenAction(_)
                        | Step::SingleFaintReplacements { .. }
                        | Step::SingleSpikesReplacements { .. }
                ),
                "Spikes cannot cross the selected action boundary"
            );
            self.script.drain(from..=end);
        }
        if !player {
            // getexp is inside the Spikes child, before moveendall. It must
            // not be awarded again by the eventual TryFinish continuation.
            self.single_exp_due = false;
            self.note_enemy_fainted();
            steps.extend(self.grant_faint_exp(dex));
        }
        steps.push(Step::SingleReplacementMoveEnd);
        steps.push(Step::SingleSpikesReplacements { cursor: 0 });
    }

    pub(in crate::battle) fn single_team_outcome(&self) -> Option<BattleOutcome> {
        let player =
            self.player.hp != 0 || self.party.iter().skip(1).any(|m| m.hp != 0 && !m.is_egg);
        let enemy = self.enemy.hp != 0
            || self.is_trainer && self.enemy_queue.iter().any(|m| m.hp != 0 && !m.is_egg);
        match (player, enemy) {
            (true, true) => None,
            (false, false) => Some(BattleOutcome::Drew),
            (false, true) => Some(BattleOutcome::Lost),
            (true, false) => Some(BattleOutcome::Won),
        }
    }

    pub(in crate::battle) fn single_spikes_replacements(
        &mut self,
        dex: &Pokedex,
        cursor: u8,
        steps: &mut Vec<Step>,
    ) {
        match cursor {
            0 => {
                if let Some(outcome) = self.single_team_outcome() {
                    self.single_pending_outcome = Some(outcome);
                    self.finish_single_spikes(steps);
                } else {
                    steps.push(Step::SingleSpikesReplacements { cursor: 1 });
                }
            }
            1 => {
                self.single_required_replacement(dex, true, steps);
                steps.push(Step::SingleSpikesReplacements { cursor: 2 });
            }
            2 => {
                self.single_required_replacement(dex, false, steps);
                steps.push(Step::SingleSpikesReplacements { cursor: 3 });
            }
            3 => {
                self.single_pending_faints = [false; 2];
                self.move_end_faints = [false; 2];
                self.finish_single_spikes(steps);
            }
            _ => unreachable!("HandleFaintedMon replacement cursor"),
        }
    }

    pub(in crate::battle) fn single_required_replacement(
        &mut self,
        dex: &Pokedex,
        player: bool,
        steps: &mut Vec<Step>,
    ) {
        let id = usize::from(!player);
        let hp = if player {
            self.player.hp
        } else {
            self.enemy.hp
        };
        if !self.single_pending_faints[id] || hp != 0 {
            return;
        }
        if player {
            if !self.is_trainer {
                steps.push(Step::SingleUseNext);
                return;
            }
            steps.push(Step::ChooseSingleReplacement);
        } else {
            let slot = self
                .choose_enemy_replacement(dex)
                .expect("whole-party check precedes opponent replacement");
            if self.single_shift_allowed() {
                // Choose once, before the question. Optional party/Summary
                // callbacks must not rerun the opponent's selection or RNG.
                steps.push(Step::SingleShiftOffer { slot });
                return;
            }
            steps.push(Step::ReplaceSingleFainted {
                player: false,
                slot,
            });
        }
        steps.push(Step::SingleReplacementEntry { player });
    }

    fn single_shift_allowed(&self) -> bool {
        self.is_trainer
            && !self.battle_style_set
            && self.native_sendout_flags & ((1 << 0) | (1 << 1) | (1 << 8)) == 0
            && self.native_move_marker & PLAYER_FAINTED == 0
            && self.player.hp != 0
            // Cmd_jumpifcantswitch checks these volatile conditions, but
            // does not consult trapping abilities for this optional switch.
            && self.player_trapped == 0
            && !self.player_locked
            && !self.player_ingrain
            && self.party.iter().skip(1).any(|m| m.hp != 0 && !m.is_egg)
    }

    pub(super) fn reset_single_player_fainted(&mut self) {
        // VARIOUS_RESET_PLAYER_FAINTED runs after send-out, before entry
        // effects. A simultaneous KO retains the bit until both are alive.
        if self.is_trainer
            && self.native_sendout_flags & 3 == 0
            && self.player.hp != 0
            && self.enemy.hp != 0
        {
            self.native_move_marker &= !PLAYER_FAINTED;
        }
    }

    fn finish_single_spikes(&mut self, steps: &mut Vec<Step>) {
        match self
            .single_replacement
            .spikes_return
            .take()
            .expect("Spikes owns this return")
        {
            Return::Action => self.single_script_end(true, steps),
            Return::TryFinish => steps.push(Step::TryFinishSingleAction),
            Return::NoAction => {
                if let Some(outcome) = self.single_pending_outcome {
                    steps.push(Step::End(outcome));
                }
            }
        }
    }
}
