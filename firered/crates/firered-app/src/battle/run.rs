//! RUN admission and the selected player action; turn planning stays shared.
use super::{action_finished, turn, Battle, BattleOutcome, Step};
use firered_data::battle::{run_check, RunCheck, RunState};
use firered_data::{Pokedex, TypeChart};

pub(super) const HITMARKER_RUN: u32 = 1 << 15;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Refusal {
    Items,
    Trapped,
    Ability,
    Trainer,
    Tutorial,
}

#[cfg(test)]
mod tests;

impl Battle {
    /// The runner's own half of `IsRunningFromBattleImpossible` —
    /// `RunState`'s two type/ability facts plus the escape-prevention bits
    /// the engine keeps beside the battle mon (MEAN_LOOK's
    /// `STATUS2_ESCAPE_PREVENTION`, the trap moves' `STATUS2_WRAPPED`,
    /// INGRAIN's `STATUS3_ROOTED`).
    pub(super) fn run_state(&self) -> RunState {
        RunState {
            is_steel: self.is_type(&self.player, self.steel_type_id),
            is_grounded: self.player.ability.as_deref() != Some("LEVITATE")
                && !self.is_type(&self.player, self.flying_type_id),
            forbidden: self.player_locked || self.player_trapped > 0 || self.player_ingrain,
        }
    }

    /// TryRunFromBattle's speed branch increments runTries even when a faster
    /// runner needs no RNG. The item, ability and ghost branches skip both.
    pub(super) fn try_single_escape(&mut self) -> bool {
        let attempt = firered_data::battle::escape::attempt(
            &self.player,
            &self.enemy,
            self.run_tries,
            self.ghost_concealed,
            || self.rng.next(256),
        );
        self.run_tries = attempt.tries;
        if attempt.escaped {
            self.record_single_escape(attempt.method);
        }
        attempt.escaped
    }

    /// Admission returns to ChooseAction without spending a turn. A valid
    /// RUN selects the opponent first, then executes before that action.
    pub(super) fn plan_run(&mut self, dex: &Pokedex, chart: &TypeChart) -> Vec<Step> {
        self.retain_escape_action_menu();
        if self.is_trainer {
            return vec![Step::SingleSelectionRefusal(
                if self.has_first_battle_tutorial() {
                    Refusal::Tutorial
                } else {
                    Refusal::Trainer
                },
            )];
        }
        let check = if self.ghost_concealed {
            RunCheck::Success
        } else {
            run_check(&self.player, &self.enemy, self.run_state())
        };
        match check {
            RunCheck::Prevented => {
                self.native_last_used_ability =
                    super::native_action::ability_id(self.enemy.ability.as_deref());
                return vec![Step::SingleSelectionRefusal(Refusal::Ability)];
            }
            RunCheck::Forbidden => {
                return vec![Step::SingleSelectionRefusal(Refusal::Trapped)];
            }
            RunCheck::Success => {}
        }
        self.begin_live_turn_choice(dex, chart, "NONE", turn::PlayerTurn::Run)
    }

    pub(super) fn execute_player_run(&mut self, steps: &mut Vec<Step>) {
        self.begin_single_action(0, action_finished::Kind::Run);
        self.native_single_action_actor(0);
        if self.try_single_escape() {
            // TryRunFromBattle sets currentTurnActionNumber=battlersCount.
            // The selected foe and residuals never execute after success.
            self.script.truncate(self.script_pos + 1);
            steps.push(Step::End(BattleOutcome::Ran));
        } else {
            // HandleAction_Run clears these only on failure, before printing.
            self.clear_player_fury_destiny_grudge();
            steps.push(Step::SingleRunFailure { player: true });
        }
    }

    /// HandleAction_Run rechecks WRAPPED/ESCAPE_PREVENTION, after the earlier
    /// AI decision. Opponent escape uses its physical party nickname and has
    /// no paragraph confirmation. A failed attempt spends this action only.
    pub(super) fn execute_enemy_run(&mut self, steps: &mut Vec<Step>) -> bool {
        if self.defer_action_execution {
            steps.push(Step::ExecuteSingleRun);
            return false;
        }
        if self.enemy.hp == 0 || steps.iter().any(|s| matches!(s, Step::End(_))) {
            return false;
        }
        if self.enemy_trapped > 0 || self.enemy_locked {
            steps.push(Step::SingleRunFailure { player: false });
            return false;
        }
        if self.single_action_active() {
            self.script.truncate(self.script_pos + 1);
        }
        steps.push(Step::End(BattleOutcome::Fled));
        true
    }
}
