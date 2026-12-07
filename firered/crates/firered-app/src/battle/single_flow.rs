//! Selected single-battle script ownership and the deferred TryFinish children.
//! MoveEnd records the outgoing battlers before experience or replacements.
use super::*;

impl Battle {
    /// ClearFuryCutterDestinyBondGrudge: admitted UseItem and failed RUN
    /// clear the player bank at action entry. Successful RUN leaves it alone.
    pub(super) fn clear_player_fury_destiny_grudge(&mut self) {
        self.fury_count[0] = 0;
        self.player_destiny = false;
        self.player_grudge = false;
    }

    pub(super) fn native_single_selected_absent(&self, id: usize) -> bool {
        self.single_selected_absent[id]
    }
    pub(super) fn native_single_live_absent(&self, id: usize) -> bool {
        self.single_absent[id]
    }
    pub(super) fn native_single_action_actor(&mut self, id: usize) {
        self.single_action_owner.actor(id);
    }
    pub(super) fn single_action_active(&self) -> bool {
        self.single_action_owner.pending().is_some()
    }
    pub(super) fn single_source_multiple_turns(&self, source: usize) -> bool {
        self.multi_turn_move(source == 0).is_some()
    }
    pub(super) fn begin_single_action(&mut self, id: usize, kind: action_finished::Kind) {
        self.single_action_owner.begin(id, kind);
        self.single_try_finish_returned = false;
    }

    /// RunTurnActionsFunctions overrides each remaining *selected* action to
    /// B_ACTION_FINISHED once checkteamslost has set gBattleOutcome. It never
    /// enters that action's UseMove/Switch/Item/Run handler or assigns its
    /// scheduled battler to gBattlerAttacker (original battle_main.c:3704-3724).
    /// A Pursuit switch continuation and Called/Replay returns are still the
    /// current selected ticket, so they must finish their real children first.
    /// FaintedMonSendOutNew's cancelallactions also maps remaining slots to
    /// ActionFinished (B_ACTION_CANCEL_PARTNER aliases B_ACTION_FINISHED).
    /// A successful forced entry cancels only the target's old choice, after
    /// its entry children return. It must not replace the real move's ticket.
    pub(super) fn single_outcome_overrides_selected(
        &mut self,
        step: &Step,
        steps: &mut Vec<Step>,
    ) -> bool {
        if self.single_action_active() {
            return false;
        }
        let scheduled = match step {
            Step::ExecuteSingleAction { player, .. }
            | Step::ExecuteSingleTryFinishSlot { player } => usize::from(!*player),
            Step::ExecutePlayerSwitch { .. }
            | Step::ExecutePursuitSingle { .. }
            | Step::ExecutePlayerRun
            | Step::FinishPlayerItemAction { .. } => 0,
            Step::ExecuteEnemySwitch { .. }
            | Step::ExecuteTrainerItem { .. }
            | Step::ExecuteSingleRun => 1,
            _ => return false,
        };
        if self.single_pending_outcome.is_none() && !self.single_replacement.cancel_remaining
            && !self.single_replacement.forced_cancelled[scheduled] {
            return false;
        }
        self.begin_single_action(scheduled, action_finished::Kind::ForcedFinished);
        // Deliberately retain Owner.native_attacker. Even a fainted or unused
        // scheduled slot performs cleanup on the preceding actual attacker.
        self.single_action_owner.script_end(if self.single_pending_outcome.is_some() {
            action_finished::Terminal::Outcome
        } else {action_finished::Terminal::ForcedFinished});
        steps.push(Step::FinishSingleAction);
        true
    }

    /// Called only at an actual tryfaintmon event, never to predict a hit.
    /// The caption/animation remains in the move script; GetExp is a child of
    /// HandleAction_TryFinish after that script's MoveEnd and end command.
    pub(super) fn defer_single_faint(
        &mut self,
        enemy: bool,
        announce: bool,
        steps: &mut Vec<Step>,
    ) -> bool {
        if !self.single_action_active() {
            return false;
        }
        let id = usize::from(enemy);
        if !self.single_pending_faints[id] {
            self.single_pending_faints[id] = true;
            if enemy {
                self.single_exp_due = true;
            }
            if announce {
                steps.push(Step::Faint {
                    enemy_fainted: enemy,
                });
            }
        }
        self.native_single_move_fainted(id);
        true
    }

    pub(super) fn single_script_end(&mut self, end2: bool, steps: &mut Vec<Step>) {
        if !end2 { self.single_move_registers.result = 0; }
        if !self.single_action_active() {
            return;
        }
        self.single_action_owner.script_end(if end2 {
            action_finished::Terminal::End2
        } else {
            action_finished::Terminal::End
        });
        steps.push(Step::TryFinishSingleAction);
    }

    pub(super) fn single_try_finish(&mut self, dex: &Pokedex, steps: &mut Vec<Step>) {
        if self.safari {
            // Original HandleFaintedMonActions:1146 returns FALSE before
            // EXP, replacements, abilities or NORMAL item case6 in Safari.
            self.single_try_finish_returned=true;
            steps.push(Step::FinishSingleAction);
            return;
        }
        if std::mem::take(&mut self.single_exp_due) {
            self.note_enemy_fainted();
            steps.extend(self.grant_faint_exp(dex));
            steps.push(Step::ResetSingleSentMons { include_absent: false });
        }
        steps.push(Step::SingleFaintReplacements { cursor: 0 });
    }

    pub(super) fn single_faint_replacements(&mut self, dex: &Pokedex, cursor: u8, steps: &mut Vec<Step>) {
        if (cursor == 2 && self.single_pending_faints[0] && self.player.hp == 0)
            || (cursor == 3 && self.single_pending_faints[1] && self.enemy.hp == 0)
        {
            steps.push(Step::TryFinishSingleAction);
            return;
        }
        if cursor == 0 {
            if let Some(outcome) = self.single_team_outcome() {
                self.single_pending_outcome = Some(outcome);
                self.single_try_finish_returned = true;
                self.move_end_faints = [false; 2];
                steps.push(Step::FinishSingleAction);
            } else {
                steps.push(Step::SingleFaintReplacements { cursor: 1 });
            }
        } else if cursor == 1 {
            self.single_required_replacement(dex, true, steps);
            steps.push(Step::SingleFaintReplacements { cursor: 2 });
        } else if cursor == 2 {
            self.single_required_replacement(dex, false, steps);
            steps.push(Step::SingleFaintReplacements { cursor: 3 });
        } else if cursor == 3 {
            self.single_pending_faints = [false; 2];
            self.move_end_faints = [false; 2];
            steps.push(Step::SingleFaintReplacements { cursor: 4 });
        } else if self.player.hp > 0 && self.ent_items_report(true, true, steps) {
            // Original HandleFaintedMonActions case6 calls NORMAL, bank0,
            // moveTurn=TRUE. It is not a scan of both item banks and must
            // re-enter only after the actual item child has returned.
            steps.push(Step::SingleFaintReplacements { cursor: 4 });
        } else {
            self.single_forecast_steps(steps);
            self.single_try_finish_returned = true;
            steps.push(Step::FinishSingleAction);
        }
    }

    pub(super) fn single_replacement_entry(
        &mut self,
        dex: &Pokedex,
        player: bool,
        steps: &mut Vec<Step>,
    ) {
        self.single_replacement_entry = false;
        let (mon, layers) = if player {
            (&self.player, self.enemy_spikes)
        } else {
            (&self.enemy, self.player_spikes)
        };
        let bill = self.spikes_bill(mon, layers, dex);
        if bill > 0 {
            self.single_passive_hp_packet(i32::from(bill));
            let actor = if player {
                &mut self.player
            } else {
                &mut self.enemy
            };
            actor.hp = actor.hp.saturating_sub(bill);
            let hp = actor.hp;
            let name = actor.display_name().to_string();
            if player {
                self.party[0].hp = hp;
            }
            steps.push(Step::ShowText(format!(
                "{}{name} is hurt by SPIKES!",
                if player { "" } else { "Foe " }
            )));
            if hp == 0 {
                self.single_pending_faints[usize::from(!player)] = false;
                self.defer_single_faint(!player, true, steps);
                steps.push(Step::SingleSpikesFaint { player });
            } else {
                steps.push(Step::SingleEntryEffects { player });
            }
        } else {
            steps.push(Step::SingleEntryEffects { player });
        }
    }

    /// Cmd_switchineffects invokes ON_SWITCH_IN, which admits only Amulet
    /// Coin and White Herb. Prize doubling is a permanent battle latch,
    /// independent of EXP participants; it has no script child. Other effects belong
    /// to their own move/end-turn/HandleFaintedMonActions command boundaries.
    pub(super) fn single_entry_items(&mut self, player: bool, steps: &mut Vec<Step>) {
        let held = if player {
            self.player.held_behavior()
        } else {
            self.enemy.held_behavior()
        };
        if held == Some("AMULET_COIN") {
            self.prize_doubled = true;
        } else if held == Some("WHITE_HERB") {
            self.ent_items_report(player, true, steps);
        }
    }

    pub(super) fn poll_single_action_finished(&mut self) -> bool {
        let mut owner = std::mem::take(&mut self.single_action_owner);
        let done = owner.poll(self);
        self.single_action_owner = owner;
        done
    }

    pub(super) fn finish_single_outcome_action(&mut self, scheduled_actor: usize) {
        let mut owner = std::mem::take(&mut self.single_action_owner);
        owner.finish_outcome(scheduled_actor, self);
        self.single_action_owner = owner;
    }

    pub(crate) fn single_history_projection(&self) -> serde_json::Value {
        serde_json::json!({"last_moves":[self.player_last_move,self.enemy_last_move],
            "printed":[self.player_last_printed_move,self.enemy_last_printed_move],
            "resulting":self.single_history.resulting,"landed":self.single_history.landed,
            "mirror":{"last":self.single_history.mirror.last,"from":self.single_history.mirror.from},
            "source":self.single_history.source,"types":[self.player_last_hit_type,self.enemy_last_hit_type],
            "pending_faints":self.single_pending_faints,"experience_due":self.single_exp_due,
            "required_switch":self.single_required_switch,"absent":self.single_absent,
            "selected_absent":self.single_selected_absent})
    }
}

#[cfg(test)]
#[path = "single_flow_tests.rs"]
mod tests;

impl action_finished::Services for Battle {
    fn script_or_controller_busy(&self) -> bool {
        self.move_learn.is_some()
            || self.move_anim.is_some()
            || self.weather_forms.active.is_some()
            || self.transform.active.is_some()
            || self.hit_anim.is_some()
            || self.hp_anim.is_some()
            || self.single_faint.is_some()
            || self.single_present.is_some()
            || self.single_move_heal.is_some()
            || self.single_move_controller.is_some()
            || self.pending_single_damage.is_some()
            || self.pending_single_post.is_some()
            || self.single_required_switch
            || self.single_replacement_active()
            || self.native_text.as_ref().is_some_and(|t| !t.complete())
            || self.sendout_t.is_some_and(|t| t < SEND_OUT_LEN)
            || self.foe_sendout_t.is_some_and(|t| t < SEND_OUT_LEN)
    }
    fn try_finish(&mut self) -> action_finished::TryFinish {
        if self.single_try_finish_returned {
            action_finished::TryFinish::Done
        } else {
            action_finished::TryFinish::Busy
        }
    }
    fn action_finished(
        &mut self,
        attacker: usize,
        terminal: action_finished::Terminal,
    ) -> serde_json::Value {
        #[cfg(not(target_os = "none"))]
        let before = self.single_history_projection();
        if terminal != action_finished::Terminal::NothingIsFainted {
            self.native_single_clear_incoming(attacker);
            self.single_move_end = None;
            // HandleAction_ActionFinished clears gCurrentMove after the
            // faint/EXP/replacement children, before end-turn residuals.
            self.native_single_move_current(None);
            self.clear_single_action_registers();
        }
        self.clear_single_action_markers();
        self.current_move_obeyed = false;
        #[cfg(target_os = "none")]
        {
            serde_json::Value::Null
        }
        #[cfg(not(target_os = "none"))]
        {
            serde_json::json!({"before":before,"after":self.single_history_projection()})
        }
    }
}
