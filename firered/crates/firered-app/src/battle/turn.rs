//! Turn for single battles and field menus.

use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PlayerTurn {
    Move,
    Item,
    Run,
}

impl Battle {

    /// The per-turn battle flags (`gProtectStructs` / `gBattleScripting`):
    /// cleared once at the top of the turn, before either side acts.
    pub(super) fn clear_turn_flags(&mut self) {
        self.move_end_faints=[false;2];
        self.move_end_turn_stopped=false;
        self.player_first_turn=self.player_first_turn.saturating_sub(1);
        self.enemy_first_turn=self.enemy_first_turn.saturating_sub(1);
        self.player_took_phys = 0; self.player_took_special = 0;
        self.enemy_took_phys = 0; self.enemy_took_special = 0;
        self.player_magic_coat = false;
        self.enemy_magic_coat = false;
        self.player_snatch = false;
        self.enemy_snatch = false;
        self.follow_me = [false; 2];
        self.player_protect = false;
        self.enemy_protect = false;
        self.player_endure = false;
        self.enemy_endure = false;
        self.player_flinched = false;
        self.enemy_flinched = false;
        self.enemy_action_spent = false;
    }

    /// BattleBeginFirstTurn / BattleTurnPassed draw once even without claws.
    /// GetWhoStrikesFirst compares both holders against this shared u16.
    pub(super) fn roll_quick_claw_flags(&mut self) {
        self.random_turn_number = self.rng.next(65536) as u16;
        self.refresh_quick_claw_flags();
    }

    pub(super) fn refresh_quick_claw_flags(&mut self) {
        let activates = u32::from(self.random_turn_number) < (0xFFFF * 20) / 100;
        self.player_quick_claw = self.player.held_behavior() == Some("QUICK_CLAW") && activates;
        self.enemy_quick_claw = self.enemy.held_behavior() == Some("QUICK_CLAW") && activates;
    }

    pub(super) fn turn_order_speed(&self, player: bool) -> u32 {
        if if player { self.player_quick_claw } else { self.enemy_quick_claw } {
            u32::MAX
        } else {
            self.eff_speed(player)
        }
    }

    pub(super) fn focus_punch_setup(&self, dex: &Pokedex, player: bool, chosen: &str, acts: bool, steps: &mut Vec<Step>) {
        let actor=if player {&self.player} else {&self.enemy};
        let status=if player {self.player_status} else {self.enemy_status};
        let loaf=if player {self.player_truant} else {self.enemy_truant};
        if !acts || self.native_move_marker & run::HITMARKER_RUN != 0 || chosen!="FOCUS_PUNCH" || actor.hp==0 || matches!(status,StatusCondition::Sleep(_))
            || loaf || self.all_moves_unusable(dex,player) {return;}
        let name=if player {actor.display_name().to_string()} else {self.foe_name()};
        steps.push(Step::PlayLabelAnim {label:"General_FocusPunchSetUp",attacker_is_player:player,target_is_player:player,
            controller_behind_substitute: if player { self.player_sub > 0 } else { self.enemy_sub > 0 }});
        steps.push(Step::ShowTextPage(format!("{name} is tightening"),"its focus!".into()));
    }

    pub(super) fn begin_live_turn(&mut self, pokedex:&Pokedex, chart:&TypeChart, name:&str, player_acts:bool)->Vec<Step> {
        self.begin_live_turn_choice(pokedex, chart, name, if player_acts {PlayerTurn::Move} else {PlayerTurn::Item})
    }

    pub(super) fn begin_live_turn_choice(&mut self, pokedex:&Pokedex, chart:&TypeChart, name:&str, action:PlayerTurn)->Vec<Step> {
        self.single_replacement.cancel_remaining=false;
        self.single_replacement.forced_cancelled=[false;2];
        self.single_selected_absent = self.single_absent;
        self.defer_action_execution=true;
        let steps=self.plan_selected_turn(pokedex,chart,name,action);
        self.defer_action_execution=false;
        steps
    }

    pub(super) fn execute_deferred_single_step(&mut self,pokedex:&Pokedex,chart:&TypeChart)->bool {
        let Some(step)=self.script.get(self.script_pos).cloned() else {return false;};
        if matches!(step, Step::ChooseBatonPass {player:true}) {
            self.phase = BattlePhase::SwitchMenu;
            self.switch_cursor = 0;
            self.switch_t = 0;
            self.switch_msg = None;
            self.open_single_party();
            return true;
        }
        let finishing=matches!(step,Step::FinishSingleTurn);
        self.live_endturn_execution=matches!(step,Step::FinishSingleTurn|Step::AdvanceSingleEndTurn {..});
        self.live_strike_execution=matches!(step,Step::SingleTryTrick {..}|Step::ApplySinglePostHit|Step::AdvanceSingleMultiHit|Step::ExecuteSingleAction {..}|Step::ResumeCalledAction(_)|Step::ExecutePursuitSingle {..});
        let mut steps=Vec::new();
        if !self.single_outcome_overrides_selected(&step, &mut steps) { match step {
            Step::ExecuteSingleAction {player,move_name,rebound,selection} => {
                if self.move_end_turn_stopped {
                    self.begin_single_action(usize::from(!player), action_finished::Kind::ForcedFinished);
                    self.single_action_owner.script_end(action_finished::Terminal::ForcedFinished);
                    steps.push(Step::FinishSingleAction);
                } else {
                    self.begin_single_action(usize::from(!player), action_finished::Kind::Move);
                    self.native_single_action_actor(usize::from(!player));
                    strike_selected_inner(self,pokedex,chart,&mut steps,player,move_name,rebound,selection);
                }
            },
            Step::ResumeCalledAction(mut context) => strike_action_sequence(self,pokedex,chart,&mut steps,&mut context),
            Step::ChooseBatonPass {player} => {
                debug_assert!(!player);
                let slot = self.choose_enemy_replacement(pokedex).expect("admitted Baton Pass receiver");
                steps.push(Step::CompleteBatonPass {player,slot});
            },
            Step::CompleteBatonPass {player,slot} => {
                if self.start_single_replacement(player,slot,replacement::Reason::BatonPass) {return true;}
                steps = self.complete_single_baton_pass(pokedex,player,slot);
            },
            Step::ForceSingleSwitch {player,selection} => {
                let (slot,reason) = match selection {
                    forced_switch::Selection::Wild => (0,replacement::Reason::ForcedExit),
                    forced_switch::Selection::Reserve {offset,..} => (offset,replacement::Reason::ForcedSwitch),
                };
                if self.start_single_replacement(player,slot,reason) {return true;}
                steps = self.complete_single_forced_switch(player,selection);
            },
            Step::FinishSingleForcedExit => {
                self.single_pending_outcome=Some(BattleOutcome::PlayerTeleported);
                self.single_action_owner.script_end(action_finished::Terminal::FinishAction);
                steps.push(Step::FinishSingleAction);
            },
            Step::FinishSingleForcedEntry {player} => {
                // Cmd_switchineffects finishes entry children before marking
                // this target's still-pending choice B_ACTION_CANCEL_PARTNER.
                self.single_replacement.forced_cancelled[usize::from(!player)]=true;
                self.turn_actions.replace(2, usize::from(!player), turn_actions::Action::Finished);
                self.record_single_switch_hp();
            },
            Step::PrintSingleSwitchOut {player} => {
                if self.single_pending_outcome.is_none() && !self.single_replacement.cancel_remaining {
                    if !self.single_action_active() {self.begin_single_action(usize::from(!player),action_finished::Kind::Switch);}
                    self.native_single_action_actor(usize::from(!player));
                    if self.start_single_replacement(player,0,replacement::Reason::RecallText) {return true;}
                    steps.push(Step::ShowText(self.single_recall_caption(player)));
                }
            },
            Step::ReplaceSingleFainted {player,slot} => {
                if self.start_single_replacement(player,slot,replacement::Reason::Fainted) {return true;}
                if player {steps.push(Step::AutoSwitchBackup {slot});}
                else {
                    self.install_enemy_from_queue(slot,false);
                    self.switch_in_clear(false,false);
                    self.single_pending_faints[1]=false;
                    steps.push(Step::EnemyDisplay {mon:Box::new(self.enemy.clone()),status:self.enemy_status,reset_hp:true});
                    steps.push(Step::ShowText(self.single_incoming_caption(false)));
                }
            },
            Step::RecordSingleSwitchHp {player} => {
                self.turn_actions.replace(2, usize::from(!player), turn_actions::Action::Finished);
                self.record_single_switch_hp();
            }
            Step::ExecuteSingleTryFinishSlot {player} => {
                self.begin_single_action(usize::from(!player), action_finished::Kind::TryFinish);
                self.single_action_owner.script_end(action_finished::Terminal::TryFinish);
                steps.push(Step::TryFinishSingleAction);
            },
            Step::FinishPlayerItemAction {terminal} => {
                if !self.single_action_active() { self.begin_single_action(0, action_finished::Kind::Item); }
                self.native_single_action_actor(0);
                match terminal {
                    action_finished::Terminal::End => self.single_script_end(false, &mut steps),
                    action_finished::Terminal::FinishAction => {
                        self.single_action_owner.script_end(terminal);
                        steps.push(Step::FinishSingleAction);
                    },
                    _ => unreachable!("player item/ball has an explicit original terminal"),
                }
            },
            Step::FinishChosenAction(context) => {
                let end2 = self.native_single_move_ends_with_end2();
                if !self.queue_single_move_end_children(&context, Step::FinishChosenAction(context.clone()), &mut steps) {
                context.finish(self);
                if std::mem::take(&mut self.single_pursuit_subscript) {
                    self.native_single_action_actor(0);
                    self.native_single_move_target(1);
                } else { self.single_script_end(end2, &mut steps); }
                }
            },
            Step::TryFinishSingleAction => self.single_try_finish(pokedex, &mut steps),
            Step::SingleFaintReplacements {cursor} => self.single_faint_replacements(pokedex, cursor, &mut steps),
            Step::SingleSpikesFaint {player} => self.single_spikes_faint(pokedex, player, &mut steps),
            Step::SingleUseNext => {
                assert!(self.start_single_replacement(true,0,replacement::Reason::UseNext));
                return true;
            },
            Step::SingleShiftOffer {slot} => {
                assert!(self.start_single_replacement(false,slot,replacement::Reason::ShiftOffer));
                return true;
            },
            Step::SingleShiftSwitch {slot} => {
                assert!(self.start_single_replacement(true,slot,replacement::Reason::ShiftSwitch));
                return true;
            },
            Step::ResetSingleSentMons {include_absent} => self.reset_single_sent_mons(include_absent),
            Step::SingleSpikesReplacements {cursor} => self.single_spikes_replacements(pokedex, cursor, &mut steps),
            Step::SingleReplacementEntry {player} => {
                if self.start_single_replacement(player,0,replacement::Reason::Entry) {return true;}
                self.single_replacement_entry(pokedex, player, &mut steps);
            },
            Step::CancelSingleRemainingActions => {
                self.single_replacement.cancel_remaining=true;
                self.turn_actions.cancel_all(2);
            }
            Step::SingleImmunityScan => {
                if self.start_single_replacement(true,0,replacement::Reason::Immunity) {return true;}
                self.single_immunity_cures_planned(&mut steps);
            },
            Step::SingleSynchronize {attacker} => {
                if self.start_single_synchronize(attacker, &mut steps) { return true; }
            },
            Step::SingleGhostTurn {player} => {
                assert!(self.start_single_replacement(player,0,replacement::Reason::GhostTurn));
                return true;
            },
            Step::SingleStatusEffect => {
                assert!(self.start_single_replacement(true,0,replacement::Reason::StatusEffect));
                return true;
            },
            Step::SingleStatusAnimation => self.single_status_animation(&mut steps),
            Step::SingleStatusReturn => {
                assert!(self.start_single_replacement(true,0,replacement::Reason::StatusReturn));
                return true;
            },
            Step::SingleContact => {
                if self.start_single_contact(&mut steps) {return true;}
            },
            Step::SingleContactReturn => {
                assert!(self.start_single_replacement(true,0,replacement::Reason::ContactReturn));
                return true;
            },
            Step::SingleMirrorMoveEnd => self.native_single_mirror_move_end(),
            Step::SingleChangedItems => self.commit_single_changed_items(),
            Step::SingleTryTrick {player, move_name} => self.single_try_trick(player, move_name, &mut steps),
            Step::SingleItemData(items) => {
                if self.run_single_item_command(move_end::ItemCommand::Data(items), &mut steps) { return true; }
            },
            Step::SingleItemAnimation {player, label} => {
                if self.run_single_item_command(move_end::ItemCommand::Animation {player, label}, &mut steps) { return true; }
            },
            Step::SingleItemText {id, pages} => {
                if self.run_single_item_command(move_end::ItemCommand::Text {id, pages}, &mut steps) { return true; }
            },
            Step::SingleMoveEndItems => {
                if self.start_single_replacement(true,0,replacement::Reason::HeldItems) {return true;}
                while let Some(effect) = self.next_single_held_restore() {
                    if effect.id == 0 {self.party[0].status = self.player.status;}
                    steps.push(Step::ShowText(effect.caption.clone()));
                    self.remove_single_held_restore(effect.id);
                    self.write_single_item_packet(usize::from(effect.id), None);
                }
            },
            Step::SingleHeldItemAnimation => {
                if self.single_held_item_animation(&mut steps) {return true;}
            },
            Step::SingleReplacementAttackerItem => {
                if self.start_single_replacement(true,0,replacement::Reason::AttackerItem) {return true;}
                if let Some(effect) = self.prepare_single_replacement_attacker_item() {
                    steps.push(Step::ShowText(effect.caption.clone()));
                    self.single_replacement.held = Some(effect);
                    if self.commit_single_held_healing() == 0 { self.party[0].hp = self.player.hp; }
                    self.single_replacement.held = None;
                }
            },
            Step::SingleHeldItemReturn => {
                assert!(self.start_single_replacement(true,0,replacement::Reason::HeldItemReturn));
                return true;
            },
            Step::EndSingleSwitch => self.single_script_end(true, &mut steps),
            Step::SingleReplacementMoveEnd => {
                steps.extend([Step::SingleReplacementDefrost, Step::SingleSynchronize {attacker:false},
                    Step::SingleImmunityScan, Step::SingleSynchronize {attacker:true},
                    Step::SingleReplacementChoice, Step::SingleChangedItems, Step::SingleMoveEndItems,
                    Step::SingleReplacementAttackerItem, Step::SingleReplacementVisible,
                    Step::SingleReplacementHistory]);
            },
            Step::SingleReplacementDefrost => {
                if self.start_single_replacement(true,0,replacement::Reason::Defrost) {return true;}
                if self.single_replacement_defrost() {
                    let target = self.single_move_registers.target;
                    let name = if target==0 {self.player.display_name().to_string()} else {self.foe_name()};
                    if target==0 { self.party[0].status = self.player.status; }
                    steps.push(Step::ShowText(format!("{name} was\ndefrosted!")));
                    self.pending_defrost_icon = None;
                }
            },
            Step::SingleReplacementChoice => self.single_replacement_choice(),
            Step::SingleReplacementVisible => {
                if self.start_single_replacement(true,0,replacement::Reason::Visible) {return true;}
                for phase in 0..3 { self.single_moveend_visibility(phase); }
            },
            Step::SingleReplacementHistory => self.single_replacement_history(),
            Step::SingleSwitchTail => {
                steps.push(Step::SingleImmunityScan);
                steps.push(Step::SingleMirrorMoveEnd);
                steps.push(Step::EndSingleSwitch);
            },
            Step::SingleEntryEffects {player} => self.single_switchin_effects(player, &mut steps),
            Step::SingleInitialEntry {cursor, order} => self.single_initial_effects(cursor, order, &mut steps),
            Step::SingleForecast => self.single_forecast_steps(&mut steps),
            Step::FinishSingleAction => {
                if !self.poll_single_action_finished() { return true; }
            },
            Step::ExecutePursuitSingle {player_attacker,slot,move_name} => {
                self.turn_actions.replace(2, usize::from(!player_attacker), turn_actions::Action::TryFinish);
                if !self.single_action_active() {
                    self.begin_single_action(usize::from(player_attacker), action_finished::Kind::Switch);
                }
                self.native_single_action_actor(usize::from(!player_attacker));
                self.single_pursuit_subscript = true;
                if player_attacker {
                    self.enemy_pending_switch = Some(slot);
                    strike_inner(self,pokedex,chart,&mut steps,true,move_name,false);
                    self.enemy_pending_switch = None;
                    self.live_switch_cancelled = self.enemy.hp==0 || steps.iter().any(|s|matches!(s,Step::Faint {enemy_fainted:true}));
                } else {
                    self.pending_switch = Some(slot);
                    strike_inner(self,pokedex,chart,&mut steps,false,move_name,false);
                    self.pending_switch = None;
                    self.live_switch_cancelled = self.player.hp==0 || steps.iter().any(|s|matches!(s,Step::Faint {enemy_fainted:false}));
                }
            },
            Step::ExecutePlayerSwitch {slot,baton} => {
                if !self.single_action_active() { self.begin_single_action(0, action_finished::Kind::Switch); }
                self.native_single_action_actor(0);
                if !self.live_switch_cancelled && self.start_single_replacement(true,slot,
                    if baton {replacement::Reason::BatonPass}else{replacement::Reason::Switch}) {return true;}
                steps=self.execute_player_switch_tail(pokedex,slot,baton);
                steps.push(Step::SingleSwitchTail);
            },
            Step::ExecuteEnemySwitch {slot} => {
                if !self.single_action_active() {self.begin_single_action(1, action_finished::Kind::Switch);}
                self.native_single_action_actor(1);
                if std::mem::take(&mut self.live_switch_cancelled) || slot >= self.enemy_queue.len() {
                    steps.push(Step::SingleSwitchTail);
                } else if self.start_single_replacement(false,slot,replacement::Reason::Switch) {
                    return true;
                } else {
                    self.install_enemy_from_queue(slot, true);
                    self.switch_in_clear(false, false);
                    steps.push(Step::EnemyDisplay {mon:Box::new(self.enemy.clone()),status:self.enemy_status,reset_hp:true});
                    steps.push(Step::ShowText(format!("{}, switch out! Come back!\nGo, {}!", self.trainer_name, self.enemy.display_name())));
                    steps.push(Step::SingleReplacementEntry {player:false});
                    steps.push(Step::SingleSwitchTail);
                }
            },
            Step::ExecuteTrainerItem {name,kind,flags} => {
                self.begin_single_action(1, action_finished::Kind::Item);
                self.native_single_action_actor(1);
                steps = self.execute_trainer_item(pokedex, name, kind, flags);
                // All four original AI item scripts end with moveendcase15
                // and finishaction, bypassing HandleAction_TryFinish.
                self.single_action_owner.script_end(action_finished::Terminal::FinishAction);
                steps.push(Step::FinishSingleAction);
            },
            Step::ApplySinglePostHit => self.apply_single_post_hit(pokedex,&mut steps),
            Step::ApplySingleConfusion { player } => {
                if let Some(turns) = self.try_confuse(player) {
                    steps.push(Step::StatusInflict {
                        is_player_target: player,
                        status: StatusCondition::Confusion(turns),
                    });
                }
            },
            Step::AdvanceSingleMultiHit => {
                if self.advance_single_multi_hit(pokedex, chart, &mut steps) {
                    self.live_strike_execution=false;
                    return true;
                }
            },
            Step::FinishSubstituteMove(prepared)=>{
                apply_single_damage_tail(self,pokedex,&mut steps,*prepared,None);
                finish_explosion(self,pokedex,&mut steps,0);
            },
            Step::ApplySinglePreFaint => self.apply_single_pre_faint(pokedex,&mut steps),
            Step::ApplySingleTryFaint => self.apply_single_try_faint(pokedex,&mut steps),
            Step::ApplySingleMoveEnd => self.apply_single_move_end(pokedex,&mut steps),
            Step::ApplySingleDefrost => self.apply_single_defrost(pokedex,&mut steps),
            Step::ApplySingleDamageTail => self.apply_single_damage_tail_live(pokedex,&mut steps),
            Step::FinishSingleTurn => {
                if let Some(outcome) = self.single_pending_outcome.take() {
                    assert!(!self.single_action_active(), "outcome handoff waits for every actual selected AF");
                    steps.push(Step::End(outcome));
                } else { self.finish_turn(pokedex,&mut steps); }
            },
            Step::RollKickCrash {player, kick} => {
                let damage = kick.roll(&mut self.rng);
                let before = if player { self.player.hp } else { self.enemy.hp };
                steps.push(Step::ChangeHp { enemy: !player, before, after: before.saturating_sub(damage) });
                steps.push(Step::ApplyKickCrash { player, damage });
            }
            Step::ApplyKickCrash {player, damage} => self.apply_kick_crash(pokedex, player, damage, &mut steps),
            Step::ApplySingleFutureDamage {player,damage} => self.apply_future_attack_damage(pokedex,player,damage,&mut steps),
            Step::FinishSingleFutureAttack {player} => {
                if (if player {self.player.hp}else {self.enemy.hp})==0 {self.faint_followup(pokedex,!player,&mut steps);}
            },
            Step::AdvanceSingleEndTurn {cursor,order,was_alive} => self.advance_single_endturn(pokedex,cursor,order,was_alive,&mut steps),
            Step::FinishSinglePerish {player} => self.resolve_perish_faint(pokedex,player,&mut steps),
            Step::TrySingleResidualFaint {player} => {
                if (if player {self.player.hp}else {self.enemy.hp})==0 {steps.push(Step::Faint {enemy_fainted:!player});}
            },
            Step::ExecuteSingleRun => {
                self.begin_single_action(1, action_finished::Kind::Run);
                self.native_single_action_actor(1);
                self.execute_enemy_run(&mut steps);
            },
            Step::ExecutePlayerRun => self.execute_player_run(&mut steps),
            Step::SingleRunFailure {player} => {
                if self.start_single_replacement(player, 0, replacement::Reason::EscapeFailed) {return true;}
            },
            Step::SingleSelectionRefusal(refusal) => {
                if self.start_single_replacement(true, 0, replacement::Reason::SelectionRefusal(refusal)) {return true;}
            },
            _=>return false,
        }}
        self.live_strike_execution=false;
        self.live_endturn_execution=false;
        // Contact's complete team check belongs to move-end, not an earlier
        // target-only outcome produced while this handler is still running.
        if !finishing && self.move_end_faints.iter().any(|v|*v) {
            steps.retain(|s|!matches!(s,Step::End(BattleOutcome::Won|BattleOutcome::Lost|BattleOutcome::Drew)));
        }
        self.script.splice(self.script_pos..=self.script_pos,steps);
        if self.script_pos>=self.script.len() {self.prompt();self.phase=BattlePhase::Menu;}
        else {self.phase=BattlePhase::Resolving {t:0};self.apply_step_text();}
        true
    }

    pub fn plan_turn(&mut self, pokedex: &Pokedex, chart: &TypeChart, player_move: &str) -> Vec<Step> {
        // Legacy synchronous turn planner: discard any preselected live-menu
        // decision so callers mutating `enemy.moves` after intro take effect.
        self.preselected_turn = None;
        self.plan_turn_action(pokedex, chart, player_move, true)
    }

    /// A bag/failed-ball action consumes the player's slot without running a
    /// move. The opponent and turn end still use the ordinary battle pipeline.
    pub(super) fn plan_turn_action(&mut self, pokedex: &Pokedex, chart: &TypeChart, player_move: &str, player_acts: bool) -> Vec<Step> {
        self.plan_selected_turn(pokedex, chart, player_move, if player_acts {PlayerTurn::Move} else {PlayerTurn::Item})
    }

    /// `BattleBeginFirstTurn`/`BattleTurnPassed` (`gRandomTurnNumber = Random()`)
    /// plus `HandleTurnActionSelectionState`'s opponent controller (`AI_TrySwitchOrUseItem`
    /// and `BattleAI_ChooseMoveOrAction`) run on entering the Action Menu, before the
    /// player picks FIGHT/BAG/POKEMON/RUN or confirms a move.
    pub(super) fn ensure_preselected_turn(&mut self, pokedex: &Pokedex, chart: &TypeChart) {
        if self.preselected_turn.is_some()
            || self.safari
            || self.pokedude.is_some()
            || self.enemy.hp == 0
            || self.player.hp == 0
        {
            return;
        }
        self.roll_quick_claw_flags();
        let prev_defer = self.defer_action_execution;
        self.defer_action_execution = true;
        let switch_slot = self.try_enemy_switch_slot(pokedex, chart);
        let item_steps = if switch_slot.is_none() {
            self.try_enemy_item_for(pokedex)
        } else {
            Vec::new()
        };
        let enemy_choice = if switch_slot.is_some() || !item_steps.is_empty() {
            EnemyChoice::Move("NONE".into())
        } else {
            self.choose_enemy_action(pokedex, chart)
        };
        self.defer_action_execution = prev_defer;
        self.preselected_turn = Some(PreselectedTurn {
            switch_slot,
            item_steps,
            enemy_choice,
        });
    }

    fn plan_selected_turn(&mut self, pokedex: &Pokedex, chart: &TypeChart, player_move: &str, action: PlayerTurn) -> Vec<Step> {
        let player_acts = action == PlayerTurn::Move;
        let player_runs = action == PlayerTurn::Run;
        // The turn-scoped flags clear first (the ROM's turn start), BEFORE the
        // foe picks its action: a foe that spends the turn on an item or a
        // switch marks itself with the flinch below, and that mark has to
        // survive the rest of this function.
        let saved_choice = self.pending_ball_enemy_action.take();
        let preselected = self.preselected_turn.take();
        let capture_resumed = saved_choice.is_some();
        if !capture_resumed {
            self.clear_turn_flags();
            if preselected.is_none() {
                self.roll_quick_claw_flags();
            }
        }
        self.player_couldnt_move = false;
        self.enemy_couldnt_move = false;
        // Item use consumes the enemy's whole turn (B_ACTION_USE_ITEM): the
        // bottle message is prepended and the enemy's strike is suppressed
        // this turn via the standard flinch flag.
        let (switch_slot, item_steps, preselected_choice) = if let Some(pre) = preselected {
            (pre.switch_slot, pre.item_steps, Some(pre.enemy_choice))
        } else {
            let switch_slot = self.try_enemy_switch_slot(pokedex, chart);
            let item_steps = if switch_slot.is_none() { self.try_enemy_item_for(pokedex) } else { Vec::new() };
            (switch_slot, item_steps, None)
        };
        if !item_steps.is_empty() || switch_slot.is_some() {
            // B_ACTION_USE_ITEM / B_ACTION_SWITCH: the foe has no move action
            // this turn (the strike call below is skipped, without the flinch
            // line the flag would print).
            self.enemy_action_spent = true;
        }
        let (mut enemy_move, enemy_runs) = match saved_choice.or(preselected_choice).unwrap_or_else(|| {
            if self.enemy_action_spent { EnemyChoice::Move("NONE".into()) }
            else { self.choose_enemy_action(pokedex,chart) }
        }) {
            EnemyChoice::Move(name)=>(name,false),
            EnemyChoice::Run=>(String::new(),true),
        };
        let enemy_action = if switch_slot.is_some() {turn_actions::Action::Switch}
            else if !item_steps.is_empty() {turn_actions::Action::Item}
            else if enemy_runs {turn_actions::Action::Run}
            else {turn_actions::Action::Move};
        // ENCORE: an encored side is forced to repeat the locked move.
        if let Some((en, _)) = &self.enemy_encore.clone() {
            if enemy_move != "STRUGGLE" && enemy_move != *en {
                enemy_move = en.clone();
            }
        }
        // RAMPAGE lock, enemy side (the ROM's gLockedMoves covers both).
        if let Some(f) = &self.enemy_forced_move.clone() {
            enemy_move = f.clone();
        }
        // BIDE's own multi-turn lock: `Cmd_setbide` writes gLockedMoves for
        // the biding battler (:6841-6842), so the foe keeps charging whatever
        // the AI picked.
        if let Some(b) = &self.enemy_bide_lock.clone() {
            enemy_move = b.clone();
        }
        if self.enemy_uproar > 0 { enemy_move = "UPROAR".into(); }
        // QUICK_CLAW: 20% (param 20) to move first regardless of speed
        // (decomp GetWhoStrikesFirst: the roll sets speed to UINT_MAX). The
        // ROM draws it once per turn (`gRandomTurnNumber`) and both orders
        // read that same draw.
        self.refresh_quick_claw_flags();
        // A pending SWITCH consumes the turn: the foe's PURSUIT (if chosen)
        // hits the outgoing mon with doubled base power first. Other moves
        // hit the incoming mon after switch effects (FRLG HandleAction_Switch).
        if let Some(idx) = self.pending_switch.take() {
            self.select_single_actions(turn_actions::Action::Switch, enemy_action, true);
            let mut out=Vec::new();
            self.focus_punch_setup(pokedex,false,&enemy_move,!self.enemy_action_spent && !enemy_runs,&mut out);
            out.extend(item_steps);
            if let Some(slot) = switch_slot {
                if self.defer_action_execution {
                    out.push(Step::PrintSingleSwitchOut {player:false});
                    out.push(Step::ExecuteEnemySwitch { slot });
                } else {
                    self.install_enemy_from_queue(slot, true);
                    self.switch_in_clear(false, false);
                    out.push(Step::ShowText(format!("{}, switch out! Come back!\nGo, {}!", self.trainer_name, self.enemy.display_name())));
                }
            }
            self.turn_player_move = None;
            self.turn_enemy_move = if self.enemy_action_spent || enemy_runs { None } else { Some(enemy_move.clone()) };
            self.last_player_first = true;
            let pursuing = !self.enemy_action_spent && !enemy_runs && enemy_move == "PURSUIT"
                && self.enemy.moves.iter().any(|(n, pp)| n == "PURSUIT" && *pp > 0);
            if self.defer_action_execution {
                self.live_switch_cancelled=false;
                out.push(Step::PrintSingleSwitchOut {player:true});
                if pursuing {out.push(Step::ExecutePursuitSingle {player_attacker:false,slot:idx,move_name:enemy_move.clone()});}
                out.push(Step::ExecutePlayerSwitch {slot:idx,baton:false});
                if pursuing {out.push(Step::ExecuteSingleTryFinishSlot {player:false});}
                if !pursuing && !self.enemy_action_spent {
                    if enemy_runs {out.push(Step::ExecuteSingleRun);}
                    else {
                        let selection=Some(self.selected_single_action(false,&enemy_move));
                        out.push(Step::ExecuteSingleAction {player:false,move_name:enemy_move.clone(),rebound:false,selection});
                    }
                }
                out.push(Step::FinishSingleTurn);
                return out;
            }
            if pursuing {
                self.pending_switch = Some(idx);
                strike_inner(self, pokedex, chart, &mut out, false, enemy_move.clone(), false);
                self.pending_switch = None;
                // The ordinary faint handler has queued a backup if one exists.
                // PURSUIT KO cancels the chosen voluntary switch.
                if self.player.hp == 0 {
                    self.finish_turn(pokedex, &mut out);
                    return out;
                }
            }
            out.extend(self.execute_player_switch_tail(pokedex,idx,false));
            if !pursuing && !self.enemy_action_spent {
                if enemy_runs {
                    if self.execute_enemy_run(&mut out) {return out;}
                } else {strike_inner(self, pokedex, chart, &mut out, false, enemy_move.clone(), false);}
            }
            self.finish_turn(pokedex, &mut out);
            return out;
        }
        // RAMPAGE lock: the raging user is forced into its rampage move.
        let mut player_move_effective = if let Some(b) = &self.bide_lock {
            b.clone()
        } else if invuln_active_for(self) {
            self.invuln_lock.clone().unwrap_or_else(|| player_move.to_string())
        } else if let Some(f) = &self.forced_move {
            f.clone()
        } else {
            player_move.to_string()
        };
        if let Some((pn, _)) = &self.player_encore.clone() {
            if player_move_effective != "STRUGGLE" && player_move_effective != *pn {
                player_move_effective = pn.clone();
            }
        }
        // UPROAR: the raging shout locks the user into the move.
        if self.player_uproar > 0 {
            player_move_effective = "UPROAR".to_string();
        }
        // CHOICE BAND: the locked move is the only one the holder may select
        // (`CheckMoveLimitations`'s choice arm, src/battle_util.c:397-399, and
        // the menu's `TrySetCantSelectMoveBattleScript`, :345-350). The port
        // has no grey-out phase, so the pick is answered with the locked move
        // instead for direct callers. A lock whose move is gone lapses;
        // an exhausted locked move remains locked and selection uses STRUGGLE.
        // (`MOVEEND_CHOICE_MOVE`'s re-scan, battle_script_commands.c:4155-4161)
        // and STRUGGLE stays STRUGGLE.
        let choice_lock = |b: &mut Battle, is_player: bool,
                              pick: &mut String| {
            let held = if is_player { &b.player } else { &b.enemy };
            if pick=="STRUGGLE" || held.held_behavior() != Some("CHOICE_BAND") {
                return;
            }
            let locked = if is_player { b.player_choiced.clone() } else { b.enemy_choiced.clone() };
            let Some(locked) = locked else { return };
            let usable = held.moves.iter().any(|(n, _)| *n == locked);
            if usable {
                *pick = locked;
            } else if is_player {
                b.player_choiced = None;
            } else {
                b.enemy_choiced = None;
            }
        };
        if player_acts { choice_lock(self, true, &mut player_move_effective); }
        choice_lock(self, false, &mut enemy_move);
        if let Some(locked) = self.locked_action_move(false) { enemy_move = locked.to_string(); }
        if let Some(locked) = self.locked_action_move(true) { player_move_effective = locked.to_string(); }

        // Priority (QUICK_ATTACK class) beats speed; ties fall to speed.
        let p_prio = pokedex.move_(&player_move_effective).map(|m| m.priority).unwrap_or(0);
        let e_prio = if enemy_runs {0} else {pokedex.move_(&enemy_move).map(|m| m.priority).unwrap_or(0)};
        // The turn's choices are on record: ENDTURN_ORDER rebuilds the strike
        // order from `gChosenMoveByBattler` (battle_util.c:485-509).
        self.turn_player_move = if player_acts { Some(player_move_effective.clone()) } else { None };
        self.turn_enemy_move = if self.enemy_action_spent || enemy_runs { None } else { Some(enemy_move.clone()) };
        if player_runs {
            // STATE_WAIT_ACTION_CASE_CHOSEN sets RUN before the pre-turn
            // handler. Both Focus Punch preparations are skipped; Rage still
            // clears from the actual selected moves, with MOVE_NONE for RUN.
            self.native_move_marker |= run::HITMARKER_RUN;
            self.player_rage = false;
            if enemy_move != "RAGE" { self.enemy_rage = false; }
        }
        let (p_quick, e_quick) = (self.player_quick_claw, self.enemy_quick_claw);
        let player_first = if !player_acts {
            true // USE_ITEM is placed before move actions, without a speed comparison.
        } else if p_prio != e_prio {
            p_prio > e_prio
        } else if p_quick != e_quick {
            p_quick
        } else {
            // Same priority: the faster battler leads; equal speeds flip a
            // coin (battle_main.c:3509 `Random() & 1` — the player is
            // battler1, so an odd roll hands the turn to the enemy).
            let (p_speed, e_speed) = (self.turn_order_speed(true), self.turn_order_speed(false));
            if p_speed == e_speed {
                self.rng.next(2) == 0
            } else {
                p_speed > e_speed
            }
        };
        self.last_player_first = player_first;
        self.select_single_actions(if player_runs {turn_actions::Action::Run}
            else if player_acts {turn_actions::Action::Move} else {turn_actions::Action::Item},
            enemy_action, player_first);
        // HITMARKER_UNABLE_TO_USE_MOVE is per turn.
        self.player_couldnt_move = false;
        self.enemy_couldnt_move = false;
        let mut steps: Vec<Step> = Vec::new();
        self.focus_punch_setup(pokedex,true,&player_move_effective,player_acts && !enemy_runs,&mut steps);
        self.focus_punch_setup(pokedex,false,&enemy_move,!self.enemy_action_spent && !enemy_runs && !player_runs && !capture_resumed,&mut steps);
        steps.extend(item_steps);
        if let Some(slot) = switch_slot {
            let player_pursuing = player_acts && !player_runs && player_move_effective == "PURSUIT"
                && self.player.moves.iter().any(|(n, pp)| n == "PURSUIT" && *pp > 0);
            if self.defer_action_execution {
                self.live_switch_cancelled = false;
                steps.push(Step::PrintSingleSwitchOut {player:false});
                if player_pursuing {
                    steps.push(Step::ExecutePursuitSingle {player_attacker:true,slot,move_name:player_move_effective.clone()});
                }
                steps.push(Step::ExecuteEnemySwitch { slot });
                if player_pursuing {
                    steps.push(Step::ExecuteSingleTryFinishSlot {player:true});
                    steps.push(Step::FinishSingleTurn);
                    return steps;
                }
            } else {
                if player_pursuing {
                    let outgoing_slot = self.enemy_slot;
                    let retired_before = self.enemy_retired.len();
                    self.enemy_pending_switch = Some(slot);
                    strike_inner(self, pokedex, chart, &mut steps, true, player_move_effective.clone(), false);
                    self.enemy_pending_switch = None;
                    if self.enemy.hp == 0 || self.enemy_slot != outgoing_slot || self.enemy_retired.len() > retired_before {
                        self.finish_turn(pokedex, &mut steps);
                        return steps;
                    }
                }
                self.install_enemy_from_queue(slot, true);
                self.switch_in_clear(false, false);
                steps.push(Step::ShowText(format!(
                    "{}, switch out! Come back!\nGo, {}!",
                    self.trainer_name, self.enemy.display_name()
                )));
                if player_pursuing {
                    self.finish_turn(pokedex, &mut steps);
                    return steps;
                }
            }
        }


        if player_first {
            if player_runs {steps.push(Step::ExecutePlayerRun);}
            if player_acts {strike_inner(self,pokedex,chart,&mut steps,true,player_move_effective.clone(),false);}
            if !self.enemy_action_spent {
                if enemy_runs {
                    if self.execute_enemy_run(&mut steps) {return steps;}
                } else {strike_inner(self,pokedex,chart,&mut steps,false,enemy_move.clone(),false);}
            }
        } else {
            if !self.enemy_action_spent {
                if enemy_runs {
                    if self.execute_enemy_run(&mut steps) {return steps;}
                } else {strike_inner(self,pokedex,chart,&mut steps,false,enemy_move.clone(),false);}
            }
            if player_acts {strike_inner(self,pokedex,chart,&mut steps,true,player_move_effective.clone(),false);}
        }
        self.finish_turn(pokedex, &mut steps);
        steps
    }

    /// SetMoveEffect(MOVE_EFFECT_CONFUSION): own tempo / existing confusion
    /// stop before the 2..5-turn draw. Caller owns script-specific side/sub gates.
    pub(super) fn try_confuse(&mut self, player: bool) -> Option<u8> {
        let mon = if player { &self.player } else { &self.enemy };
        let left = if player { self.player_confusion } else { self.enemy_confusion };
        if mon.hp == 0 || mon.ability.as_deref() == Some("OWN_TEMPO") || left > 0 { return None; }
        let turns = 2 + self.rng.next(4) as u8;
        if player { self.player_confusion = turns; } else { self.enemy_confusion = turns; }
        Some(turns)
    }

    /// seteffectwithchance follows HP updates and precedes tryfaintmon.
    /// Continuations and NO_EFFECT still draw; only a valid new lock draws
    /// a duration. AFFECTS_USER ignores either battler's substitute.
    pub(super) fn rampage_hit_effect(&mut self, player: bool, mv: &firered_data::pokedex::MoveData, name: &str, affected: bool) {
        if move_effect(mv) != MoveEffect::Rampage { return; }
        self.rng.next(100);
        let (hp, left) = if player { (self.player.hp, self.player_rampage) }
            else { (self.enemy.hp, self.enemy_rampage) };
        if !affected || hp == 0 || left > 0 { return; }
        let turns = 2 + self.rng.next(2) as u8;
        if player { self.player_rampage = turns; self.forced_move = Some(name.into()); }
        else { self.enemy_rampage = turns; self.enemy_forced_move = Some(name.into()); }
    }

    pub(super) fn finish_turn(&mut self, pokedex: &Pokedex, steps: &mut Vec<Step>) {
        if self.defer_action_execution {steps.push(Step::FinishSingleTurn);return;}
        // A contact faint is announced inside the move but team exhaustion
        // and replacements must wait for its target's damage/faint work.
        let contact_faints=std::mem::take(&mut self.move_end_faints);
        if contact_faints.iter().any(|v|*v) {
            // Legacy target tails can have planned an outcome before the
            // contact attacker also fainted. Recheck the complete teams.
            steps.retain(|s|!matches!(s,Step::End(BattleOutcome::Won|BattleOutcome::Lost|BattleOutcome::Drew)));
            let player_has_mon=self.player.hp>0 || self.party.iter().skip(1).any(|m|m.hp>0 && !m.is_egg);
            let enemy_has_mon=self.enemy.hp>0 || self.is_trainer && self.enemy_queue.iter().any(|m|m.hp>0 && !m.is_egg);
            if !player_has_mon || !enemy_has_mon {
                self.resolve_residual_faints(pokedex,contact_faints,steps);
            } else {
                // Surviving teams select replacements after residuals, so a
                // new enemy must not receive the old holder's end-turn pass.
                self.move_end_faints=contact_faints;
            }
        }

        // Immediate move paths can have planned a win/loss before the
        // attacker's recoil or self-KO also exhausted its team. checkteamslost
        // combines both bits before the battle returns to the field.
        let player_alive = self.player.hp > 0 || self.party.iter().skip(1).any(|m| m.hp > 0 && !m.is_egg);
        let enemy_alive = self.enemy.hp > 0 || self.is_trainer && self.enemy_queue.iter().any(|m| m.hp > 0 && !m.is_egg);
        if !player_alive && !enemy_alive {
            for s in steps.iter_mut() {
                if matches!(s, Step::End(BattleOutcome::Won | BattleOutcome::Lost)) { *s = Step::End(BattleOutcome::Drew); }
            }
        }
        // A battle-ending script does not return to BattleTurnPassed.
        if steps.iter().any(|s| matches!(s, Step::End(_))) { return; }
        // BattleTurnPassed calls TurnValuesCleanUp(TRUE) before field,
        // battler and future/perish effects. These shields are action-only.
        self.player_protect=false;self.enemy_protect=false;
        self.player_endure=false;self.enemy_endure=false;
        // BattleBeginTurn: sleep cancels multi-turn state before residuals.
        for player in [true,false] {
            let status=if player {self.player_status} else {self.enemy_status};
            if matches!(status,StatusCondition::Sleep(_)) && self.multi_turn_move(player).is_some() {
                self.cancel_multi_turn(player);
            }
        }
        // Advance the preparation turn. Semi-invulnerable locks clear at
        // release/cancellation; freeze can postpone that release.
        if invuln_active_for(self) {
            if self.invuln_phase == 0 {
                self.invuln_phase = 1;
            } else if self.invuln_phase == 1
                && !matches!(self.invuln_lock.as_deref(), Some("FLY" | "DIG" | "DIVE" | "BOUNCE"))
            {
                self.invuln_lock = None;
                self.invuln_phase = 2;
            }
        }
        // Weather timer + sandstorm/hail residual (1/16; non-immune types).
        // Canonical BPRE (`battle_main.c:TurnValuesCleanUp` & `Cmd_attackcanceler`):
        // `STATUS2_DESTINY_BOND` and `STATUS3_GRUDGE` persist across turn end until
        // the bearer's next action (`Cmd_attackcanceler` / `ClearFuryCutterDestinyBondGrudge`).
        // ── bookkeeping that is not part of the ROM's two tables ──
// BIDE phase advance (charge turns).
if self.bide_phase == 1 || self.bide_phase == 2 {
    self.bide_phase += 1;
}
if self.enemy_bide_phase == 1 || self.enemy_bide_phase == 2 {
    self.enemy_bide_phase += 1;
}
// Infatuation has no native duration: only departure or curing clears it.
        // ── ENDTURN_* tables (battle_util.c:451-463 / :722-741) ──
        self.endturn_tables(pokedex, steps);
        if !self.live_endturn_execution && !steps.iter().any(|s|matches!(s,Step::End(_))) {self.battle_turn += 1;}
    }

    pub(super) fn live_enemy_free_hit(&mut self, dex: &Pokedex, terminal: action_finished::Terminal) -> Vec<Step> {
        let mut steps = vec![Step::FinishPlayerItemAction {terminal}];
        steps.extend(self.begin_live_turn(dex, &TypeChart::load(), "STRUGGLE", false));
        steps
    }

    pub(super) fn plan_enemy_free_hit(&mut self) -> Vec<Step> { self.plan_enemy_free_hit_with_catalog(Pokedex::shared()) }
    pub(super) fn plan_enemy_free_hit_with_catalog(&mut self, dex: &Pokedex) -> Vec<Step> {
        self.plan_turn_action(dex, &TypeChart::load(), "STRUGGLE", false)
    }

}
