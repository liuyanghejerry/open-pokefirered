//! Turn for double battles.

use super::*;

impl DoubleBattle {

    // ── turn resolution ──────────────────────────────────────────────────

    pub(super) fn focus_punch_setups(&mut self, dex: &Pokedex, actions: &[Action;4]) {
        // Native battler ids: player left, foe left, player right, foe right.
        for id in 0..4 {
            let (side,slot)=battler_at(id);
            let Some(action)=actions.iter().find(|a|a.side==side && a.slot==slot) else {continue;};
            let actor=self.battler(side,slot);
            if action.is_item || action.is_switch || action.move_name!="FOCUS_PUNCH" || !actor.alive()
                || matches!(actor.status,StatusCondition::Sleep(_)) || actor.truant_slack
                || self.all_moves_unusable(dex,side,slot) {continue;}
            let name=self.prefixed_battler_name(side,slot);
            self.focus_events.push((self.messages.len(), side, slot));
            self.messages.push(format!("{name} is tightening\nits focus!"));
        }
    }

    pub(super) fn resolve_turn(&mut self, dex: &Pokedex, chart: &TypeChart) {
        // BattleBeginFirstTurn / BattleTurnPassed clear pending controller
        // choices before the next pair of AI action selections.
        self.enemy_switch_pending = [6; 2];
        self.move_presentations.clear();
        self.animation_queue.clear();
        self.active_animation = None;
        self.presented_pages = 0;
        self.text_page = 0;
        // BattleBeginFirstTurn / BattleTurnPassed: one shared draw before AI,
        // including turns where none of the four battlers holds a claw.
        self.random_turn_number = self.rng.next(65536) as u16;
        // AI_TrySwitchOrUseItem runs first at action selection for each of
        // the foe's battlers (battle_ai_switch_items.c:358-400): a battler
        // that changes out spends the turn on `B_ACTION_SWITCH`, one that
        // drinks something on `B_ACTION_USE_ITEM`, and only a battler that
        // does neither picks a move. The left battler decides first, and the
        // row it claims is closed to its partner for the turn (:337-338).
        let mut reserved: Option<usize> = None;
        let enemy0 = if let Some(bench) = self.enemy_should_switch(dex, chart, 0, None) {
            reserved = Some(bench);
            self.enemy_switch_action(0, bench)
        } else if let Some((index, kind, flags)) = self.pick_enemy_item_with_catalog(dex,0) {
            let name = self.trainer_items.name(index).unwrap_or_default().to_string();
            self.trainer_items.spend(index);
            self.item_action(0, name, kind, flags)
        } else {
            self.enemy_action(dex, chart, 0)
        };
        let enemy1 = if let Some(bench) = self.enemy_should_switch(dex, chart, 1, reserved) {
            self.enemy_switch_action(1, bench)
        } else if let Some((index, kind, flags)) = self.pick_enemy_item_with_catalog(dex,1) {
            let name = self.trainer_items.name(index).unwrap_or_default().to_string();
            self.trainer_items.spend(index);
            self.item_action(1, name, kind, flags)
        } else {
            self.enemy_action(dex, chart, 1)
        };
        let p0 = self.pending[0].take().expect("slot 0 action");
        let p1 = self.pending[1].take().expect("slot 1 action");
        let mut actions = [p0, p1, enemy0, enemy1];
        for action in &mut actions {
            if let Some(forced)=self.battler(action.side,action.slot).forced_action().cloned() {*action=forced;}
        }
        // CHOICE BAND's read side (`CheckMoveLimitations`'s choice arm,
        // battle_util.c:397-399, and the menu's
        // `TrySetCantSelectMoveBattleScript` :345-350): the recorded move is
        // the only one the holder may pick, so it replaces whatever the
        // player/AI answered with — and it does so *before* the order is built,
        // because GetWhoStrikesFirst reads the chosen move (the ROM's menu
        // could never hand it another one). The port has no grey-out phase
        // (the single engine's口径, M1075 §2.9); a lock whose move left the
        // moveset lapses; a PP-exhausted choice remains locked and falls
        // back to STRUGGLE at selection (`MOVEEND_CHOICE_MOVE`'s re-scan,
        // battle_script_commands.c:4155-4161) and STRUGGLE stays STRUGGLE.
        for action in actions.iter_mut() {
            if action.is_switch || action.is_item || action.move_name == "STRUGGLE" {
                continue;
            }
            let Some(locked) = self.battler(action.side, action.slot).choiced.clone() else {
                continue;
            };
            let band = self
                .battler(action.side, action.slot)
                .mon
                .held_behavior()
                == Some("CHOICE_BAND");
            let usable = self
                .battler(action.side, action.slot)
                .mon
                .moves
                .iter()
                .any(|(n, _)| *n == locked);
            if band && usable {
                action.move_name = locked;
            } else {
                self.battler_mut(action.side, action.slot).choiced = None;
            }
        }

        for action in &mut actions {
            if let Some(forced)=self.battler(action.side,action.slot).forced_action().cloned() {*action=forced;}
        }

        for (index,action) in actions.iter().enumerate() {
            if action.is_item || action.is_switch || action.move_name != "RAGE" {
                self.battler_mut(action.side, action.slot).rage = false;
            }
            self.selected_move_slots[index]=self.controller_move_slots[battler_index(action.side,action.slot)];
        }

        let order = self.action_order(dex, &actions);
        for (pos, &i) in order.iter().enumerate() {
            let a = &actions[i];
            self.last_order[pos] = battler_index(a.side, a.slot);
        }

        // Per-turn flags reset at the start of resolution.
        for b in self.player.iter_mut().chain(self.enemy.iter_mut()) {
            b.first_turn = b.first_turn.saturating_sub(1);
            b.helping_hand = false;
            // SNATCH/MAGIC_COAT armings are per-turn shields (mirror the
            // single-battle Protect phase clear, battle.rs:1868); IMPRISON
            // persists until switch-out.
            b.snatch = false;
            b.magic_coat = false;
            b.took_phys = 0;
            b.took_spec = 0;
            b.physical_source = None;
            b.special_source = None;
            // TurnValuesCleanUp(TRUE) clears the PROTECT/ENDURE flags at the
            // turn's end (battle_main.c:3630-3633); clearing them here, as
            // the turn opens, is the same thing from the action's point of
            // view and matches the single engine's phase clear.
            b.protected = false;
            b.endured = false;
            // HITMARKER_UNABLE_TO_USE_MOVE is per turn.
            b.couldnt_move = false;
        }

        // A replacement made after the preceding residual pass is now ready
        // for the new turn. Mid-turn faint replacements set this flag again.
        for b in self.player.iter_mut().chain(self.enemy.iter_mut()) {
            b.truant_late_entry = false;
        }

        self.focus_punch_setups(dex,&actions);
        if !self.focus_events.is_empty() {
            // CheckFocusPunch runs every preparation script before the first
            // action: no PP, obedience/accuracy RNG, damage or residual pass yet.
            self.pending_turn = Some(TurnContinuation { actions, order, next: 0 });
        } else {
            self.continue_turn(dex,chart,actions,order,0);
        }
    }

    /// SetActionsAndBattlersTurnOrder: item/switch actions in native id
    /// order, then move actions in native id order; pairwise swaps compare
    /// only move actions. Speed ties draw a fresh Random() & 1 per pair.
    pub(super) fn action_order(&mut self, dex: &Pokedex, actions: &[Action; 4]) -> [usize; 4] {
        for a in actions {
            self.turn_priority[battler_index(a.side, a.slot)] = if a.is_item || a.is_switch {
                0
            } else {
                dex.move_(&a.move_name).map(|m| i32::from(m.priority)).unwrap_or(0)
            };
        }
        let native: [usize; 4] = std::array::from_fn(|id| actions.iter()
            .position(|a| battler_index(a.side, a.slot) == id).expect("four battler actions"));
        let mut order = native;
        let mut pos = 0;
        for special in [true, false] {
            for &i in &native {
                if (actions[i].is_item || actions[i].is_switch) == special {
                    order[pos] = i;
                    pos += 1;
                }
            }
        }
        for i in 0..3 {
            for j in (i + 1)..4 {
                let a = &actions[order[i]];
                let b = &actions[order[j]];
                if !a.is_item && !a.is_switch && !b.is_item && !b.is_switch
                    && self.rival_strikes_first(battler_index(a.side, a.slot), battler_index(b.side, b.slot)) {
                    order.swap(i, j);
                }
            }
        }
        self.turn_actions.select(order.map(|index| {
            use crate::battle::turn_actions::Action as NativeAction;
            let action = &actions[index];
            let id = battler_index(action.side, action.slot);
            let kind = if !self.battler(action.side, action.slot).alive() {
                NativeAction::NothingFainted
            } else if action.is_item {
                NativeAction::Item
            } else if action.is_switch {
                NativeAction::Switch
            } else {
                NativeAction::Move
            };
            (id, kind)
        }));
        order
    }

    pub(super) fn turn_order_speed(&self, side: Side, slot: usize) -> u32 {
        if self.battler(side, slot).mon.held_behavior() == Some("QUICK_CLAW")
            && u32::from(self.random_turn_number) < (0xFFFF * 20) / 100 {
            u32::MAX
        } else {
            self.eff_speed(side, slot)
        }
    }

    pub(super) fn pause_turn_for_controllers(&mut self,dex:&Pokedex,actions:&[Action;4],order:[usize;4],next:usize)->bool {
        if !self.native_action_poll(dex) {
            self.pending_turn=Some(TurnContinuation {actions:actions.clone(),order,next});
            self.refresh_move_info(dex);return true;
        }
        let reward=self.learn_events.iter().any(|(_,event)|matches!(event,LearnEvent::Ask {..}|LearnEvent::Exp {..}|LearnEvent::Box {..}|LearnEvent::Award {..}));
        // Live action controllers finish before the next action pays PP,
        // spends Random or begins the residual pass.
        if !reward && !(self.live_action_callbacks && !self.messages.is_empty()) {return false;}
        self.pending_turn=Some(TurnContinuation {actions:actions.clone(),order,next});
        self.refresh_move_info(dex);
        true
    }

    #[inline(never)]
    pub(super) fn continue_turn(&mut self,dex:&Pokedex,chart:&TypeChart,actions:[Action;4],order:[usize;4],start:usize) {
        if !self.native_action_poll(dex) {
            self.pending_turn=Some(TurnContinuation {actions,order,next:start});return;
        }
        self.native_action_round();
        // After the EXP/learn controller returns, check the completed faint
        // before allowing another selected action to run.
        self.check_teams_lost();
        // gCurrentTurnActionNumber == gBattlersCount - 1: the battler that
        // moves last in the turn can never raise PROTECT
        // (battle_script_commands.c:6228-6229).
        for (turn_pos, &i) in order.iter().enumerate().skip(start) {
            if self.outcome.is_some() {break;}
            let action = actions[i].clone();
            // An eager transcript may still precede a PokeFlute script. It
            // has not begun this item action, so it owns no completion yet.
            if action.is_item && action.side==Side::Player && action.move_name=="POKE_FLUTE"
                && !self.messages.is_empty() {
                self.pending_turn=Some(TurnContinuation {actions:actions.clone(),order,next:turn_pos});return;
            }
            self.turn_pos = turn_pos;
            self.turn_last = turn_pos == order.len() - 1;
            self.native_action_begin(&action);
            if let Some(terminal)=self.native_action_absent(&action) {
                self.native_action_script_end(terminal);
                if self.pause_turn_for_controllers(dex,&actions,order,turn_pos+1) {return;}
                continue;
            }
            if action.is_item {
                {
                    let actor = self.battler_mut(action.side, action.slot);
                    actor.fury_count = 0;
                    actor.destiny_bond = false;
                    actor.grudge = false;
                }
                if action.side == Side::Player && action.move_name == "POKE_FLUTE" {
                    // Let preceding controllers/messages return before this
                    // script's sweep, rather than hiding them under its page.
                    if !self.messages.is_empty() {
                        self.pending_turn = Some(TurnContinuation { actions: actions.clone(), order, next: turn_pos });
                        return;
                    }
                    let woke = self.play_poke_flute().contains("awoke");
                    self.flute_script = Some(crate::poke_flute::PokeFluteScript::new(&self.player_name, woke, self.text_speed));
                    self.messages.push(self.flute_script.as_ref().unwrap().text().to_string());
                    self.pending_turn = Some(TurnContinuation { actions: actions.clone(), order, next: turn_pos + 1 });
                    return;
                }
                // HandleAction_UseItem (battle_main.c:4150-4227): the foe's
                // item applies *here*, at its turn-order slot, through
                // `gBattlescriptsForUsingItem` (:36-42) → `useitemonopponent`
                // (battle_script_commands.c:6050-6056). The player's own item
                // ran in the bag instead, so its action only spends the turn
                // (`BattleScript_PlayerUseItem` is `moveendcase 15; end`,
                // battle_scripts_2.s:130-132).
                if let Some((name, flags)) = action.item.clone() {
                    let kind = dex.items()
                        .get(&name)
                        .map(|_| crate::battle::ai_item_type_for(dex,&name))
                        .unwrap_or(crate::battle::AiItemType::NotRecognizable);
                    self.apply_enemy_item_with_catalog(dex, action.slot, &name, kind, flags);
                }
                // AIUse* scripts terminate with finishaction; the player's
                // ordinary PlayerUseItem script instead terminates with end.
                self.native_action_script_end(if action.side==Side::Enemy {
                    action_finished::Terminal::FinishAction
                }else {action_finished::Terminal::End});
                if self.pause_turn_for_controllers(dex,&actions,order,turn_pos+1) {return;}
                if self.outcome.is_some() {return;}
                continue;
            }

            if action.is_switch {
                self.execute_action_switch(dex, &action, &actions);
                if self.live_strike.is_some() {
                    self.pending_turn=Some(TurnContinuation {actions:actions.clone(),order,next:turn_pos+1});
                    self.refresh_move_info(dex);return;
                }
                if self.pause_turn_for_controllers(dex,&actions,order,turn_pos+1) {return;}
                continue;
            }
            let prepared = self.prepare_use_move(dex, &action, self.selected_move_slots[i]);
            self.execute_prepared_action(dex, chart, &prepared.action, prepared.slot, prepared.target);
            if self.live_strike.is_some() {
                self.pending_turn=Some(TurnContinuation {actions:actions.clone(),order,next:turn_pos+1});
                self.refresh_move_info(dex);return;
            }
            self.faint_pass(dex);
            if self.pause_turn_for_controllers(dex,&actions,order,turn_pos+1) {return;}
            if self.outcome.is_some() {
                break;
            }
        }
        // The fourth action consumes its completion before residual; it
        // cannot depend on a fifth action beginning to clear its registers.
        self.native_action_round_end();
        if self.outcome.is_none() {
            if !self.residual(dex) { return; }
            self.finish_residual_turn(dex);
        }
        self.refresh_move_info(dex);
        self.followme = [None, None];
    }

    #[inline(never)]
    pub(super) fn finish_residual_turn(&mut self, dex: &Pokedex) {
            self.faint_pass(dex);
            self.replace_fainted(dex);
            self.turn += 1;
            if !self.any_player_alive() {
                self.outcome = Some(if self.any_enemy_alive() { BattleOutcome::Lost } else { BattleOutcome::Drew });
                self.messages.extend(self.loss_pages());
            } else if !self.any_enemy_alive() {
                self.outcome = Some(BattleOutcome::Won);
                self.messages.extend(self.victory_speech());
            }
        // The slots may have switched, Transformed or been replaced above;
        // the move list reads this at the next Choose phase.
        self.refresh_move_info(dex);
        // TurnValuesCleanUp(FALSE): the FOLLOW_ME lure lasts one turn
        // (battle_main.c:3653-3654).
        self.followme = [None, None];
    }
}
