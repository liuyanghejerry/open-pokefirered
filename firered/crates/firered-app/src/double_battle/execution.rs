//! Execution for double battles.

use super::*;

impl DoubleBattle {

    pub(super) fn spend_move_pp(&mut self, dex: &Pokedex, action: &Action) {
        let cost = self.move_pp_cost(dex, action);
        let payment = self.pay_action_pp(action, cost);
        self.commit_action_pp(action, payment);
    }

    pub(super) fn move_pp_cost(&self, dex: &Pokedex, action: &Action) -> u8 {
        let mv = dex.move_(&action.move_name);
        let mv_target = mv.map(|m| m.target).unwrap_or(0);
        // trysetsnatch/trysetmagiccoat set ppNotAffectedByPressure before
        // their ppreduce, even when they fail as the turn's last action.
        if mv.is_some_and(|m|matches!(move_effect(m),MoveEffect::Snatch|MoveEffect::MagicCoat)) { 1 } else {
            let foes = action.side.other();
            let counted: Vec<&DoubleBattler> = match abilities::pressure_scope(mv_target) {
                abilities::PressureScope::Field => (0..4)
                    .map(|i| {
                        let (side, slot) = if i < 2 {
                            (Side::Player, i)
                        } else {
                            (Side::Enemy, i - 2)
                        };
                        (side, slot)
                    })
                    .filter(|&(side, slot)| {
                        side != action.side || slot != action.slot
                    })
                    .map(|(side, slot)| self.battler(side, slot))
                    .collect(),
                abilities::PressureScope::OtherSide => {
                    (0..2).map(|slot| self.battler(foes, slot)).collect()
                }
                // The default branch reads gBattlerTarget alone; the
                // FOLLOW_ME redirection that may move it happens before
                // this in the ROM, so the picked slot is the close one —
                // the cursor's own side included (a partner aimed at).
                abilities::PressureScope::Target => {
                    let (tside, tslot) = self.obedience_random_target.unwrap_or_else(||action.target_battler());
                    let tslot = tslot.min(1);
                    if tside == action.side && tslot == action.slot { vec![] }
                    else { vec![self.battler(tside, tslot)] }
                }
            };
            let abilities: Vec<Option<&str>> =
                counted.iter().map(|b| b.mon.ability.as_deref()).collect();
            if matches!(action.move_name.as_str(), "COUNTER" | "MIRROR_COAT")
                && self.counter_target(action).is_none() { 1 }
            else { abilities::pressure_pp_cost(&abilities) }
        }
    }

    /// ppreduce bills the physical selected cell, even when Current names a
    /// called move. The permanent controller compares that cell's move, not
    /// the called script's name; Transform and Mimic still stay temporary.
    pub(super) fn pay_action_pp(&mut self,action:&Action,cost:u8)->Option<(usize,u8)> {
        let index=self.action_move_slot(action)?;
        let b=self.battler_mut(action.side,action.slot);
        let cell=&mut b.mon.moves[index];
        if cell.1==0 {return None;}
        cell.1=cell.1.saturating_sub(cost);
        (!b.transformed && b.pre_transform.is_none() && b.party_moves.get(index).is_some_and(|p|p.0==cell.0))
            .then_some((index,cell.1))
    }

    pub(super) fn commit_action_pp(&mut self,action:&Action,payment:Option<(usize,u8)>) {
        let Some((index,pp))=payment else {return;};
        self.write_party_pp(action.side, action.slot, index, pp);
    }

    fn write_party_pp(&mut self, side: Side, slot: usize, index: usize, pp: u8) {
        self.battler_mut(side, slot).party_moves[index].1 = pp;
        if side == Side::Player {
            if let Some(row) = self.player_party.get_mut(self.slot_party_index[slot]).and_then(|m| m.moves.get_mut(index)) {
                row.1 = pp;
            }
        }
    }

    /// Native Pressure helpers search for the named move independently of gCurrMovePos.
    pub(super) fn lose_named_move_pp_to_pressure(&mut self, source: (Side,usize), holder: (Side,usize), move_name: &str) {
        if self.battler(source.0, source.1).mon.ability.as_deref() != Some("PRESSURE") { return; }
        let mon = self.battler_mut(holder.0, holder.1);
        let Some(index) = mon.mon.moves.iter().position(|(name, _)| name == move_name) else { return; };
        let pp = mon.mon.moves[index].1.saturating_sub(1);
        mon.mon.moves[index].1 = pp;
        if !mon.transformed && mon.pre_transform.is_none() && mon.party_moves.get(index).is_some_and(|entry| entry.0 == move_name) {
            self.write_party_pp(holder.0, holder.1, index, pp);
        }
    }

    pub(super) fn execute_action(&mut self, dex: &Pokedex, chart: &TypeChart, action: &Action) {
        self.lightning_rod_redirected = [false; 4];
        let actual = if action.move_name != "STRUGGLE" {
            self.battler(action.side, action.slot).forced_action().cloned().unwrap_or_else(||action.clone())
        } else { action.clone() };
        let slot = self.battler(actual.side,actual.slot).mon.moves.iter().position(|m|m.0==actual.move_name);
        self.execute_prepared_action(dex,chart,&actual,slot,None);
    }

    #[inline(never)]
    pub(super) fn execute_prepared_action(&mut self,dex:&Pokedex,chart:&TypeChart,action:&Action,
        slot:Option<usize>,target:Option<(Side,usize)>) {
        let first_page = self.presented_pages + self.messages.len();
        let before = (self.player.clone(), self.enemy.clone());
        self.current_move_slot = slot.map(|slot|(action.side,action.slot,slot));
        self.begin_native_move(dex,action);
        {
            let actor = self.battler_mut(action.side, action.slot);
            actor.destiny_bond = false;
            actor.grudge = false;
        }
        self.execute_action_resolved(dex, chart, action, false, false, target);
        if self.live_strike.is_none() {self.finish_native_move();}
        else {self.defer_move_end_to_entry_effect();}
        self.rampage_pp_allowed = false;
        let end_page = self.presented_pages + self.messages.len();
        if end_page > first_page {
            self.move_presentations.push(MovePresentation {
                first_page, end_page, before,
                after: (self.player.clone(), self.enemy.clone()),
            });
        }
    }

    /// Weather moves and Baton Pass may return through a switch-in script.
    /// Initial entry and ActionFinished have different parents; only the
    /// caller which still owns moveend transfers that return obligation.
    pub(super) fn defer_move_end_to_entry_effect(&mut self) {
        if let Some(page)=self.live_strike.as_mut() {
            if let Some(effect)=page.held_item.as_mut() {effect.finish_move=true;}
            if let Some(effect)=page.weather_effect.as_mut() {effect.finish_move=true;}
            if let Some(effect)=page.transform.as_mut() {effect.finish_move=true;}
        }
    }

    /// Cmd_attackcanceler searches all battlers in gBattlerByTurnOrder,
    /// including the user's partner. BattleScript_SnatchedMove returns to
    /// that same canceler, so another armed battler can steal it again.
    pub(super) fn try_snatch_action(
        &mut self, dex: &Pokedex, chart: &TypeChart, action: &Action,
        rebound: bool, first_script_printed: bool, locked_multi: bool,
    ) -> bool {
        let Some(mv) = dex.move_(&action.move_name).filter(|mv| mv.snatch) else { return false; };
        let Some(thief_id) = self.last_order.iter().copied().find(|&id| {
            let (side, slot) = battler_at(id);
            self.battler(side, slot).snatch
        }) else { return false; };
        let (thief_side, thief_slot) = battler_at(thief_id);
        let victim = self.battler(action.side, action.slot);
        let victim_name = if action.side == Side::Enemy { format!("Foe {}", victim.mon.display_name()) }
            else { victim.mon.display_name().to_string() };
        self.lose_named_move_pp_to_pressure((action.side,action.slot),(thief_side,thief_slot),"SNATCH");
        let thief = self.battler_mut(thief_side, thief_slot);
        thief.snatch = false;
        let thief_name = if thief_side == Side::Enemy { format!("Foe {}", thief.mon.display_name()) }
            else { thief.mon.display_name().to_string() };
        // The original script prints/pays before switching battlers. Later
        // interceptions carry ATTACKSTRING_PRINTED and NO_PPDEDUCT.
        if !rebound {
            if !first_script_printed {
                self.record_attack_string(action);
                self.messages.push(format!("{victim_name} used {}!", self.move_label(&action.move_name)));
                if !locked_multi { self.spend_move_pp(dex, action); }
            }
            self.record_last_move(action,Some(action.move_name.clone()));
        }
        self.messages.push(format!("{thief_name} SNATCHED\n{victim_name}'s move!"));
        // Cmd_snatchsetbattlers moves both ids for a self-targeting move;
        // otherwise the post-swap target is the dispossessed user.
        let user_target = mv.target_user || (action.target_side == action.side && action.target == action.slot);
        let stolen = Action {
            side: thief_side, slot: thief_slot, move_name: action.move_name.clone(),
            target: if user_target { thief_slot } else { action.slot },
            target_side: if user_target { thief_side } else { action.side },
            is_switch: false, is_item: false, item: None,
        };
        // Each handoff clears one flag, so re-entry terminates without a
        // fresh order/RNG draw or restarting mobility/obedience/PP gates.
        // The original swapattackerwithtarget toggles the marker before
        // returning to the stolen effect. Choice precedes its MoveEnd undo.
        self.native_snatch_swap();
        self.execute_action_inner(dex, chart, &stolen, true);
        true
    }

    pub(super) fn prepare_spread_script(&mut self,dex:&Pokedex,original:&Action,printed:&mut bool,locked_multi:bool) {
        if *printed {return;}
        self.record_attack_string(original);
        self.messages.push(format!("{} used {}!",self.prefixed_battler_name(original.side,original.slot),self.move_label(&original.move_name)));
        if !locked_multi {self.spend_move_pp(dex,original);}
        *printed=true;
    }

    pub(super) fn record_choice_move(&mut self,action:&Action,disobedient_move:bool) {
        if self.native_move_end.is_some() { return; }
        let holder=self.battler(action.side,action.slot);
        if holder.mon.held_behavior()==Some("CHOICE_BAND") && !disobedient_move
            && holder.choiced.is_none() && !matches!(action.move_name.as_str(),"STRUGGLE"|"BATON_PASS") {
            self.battler_mut(action.side,action.slot).choiced=Some(action.move_name.clone());
        }
    }

    pub(super) fn record_choice_moveend(&mut self,side:Side,slot:usize,chosen_move:&str,obeyed:bool,failed:bool) {
        let holder=self.battler_mut(side,slot);
        if obeyed && holder.mon.held_behavior()==Some("CHOICE_BAND")
            && holder.choiced.is_none() && chosen_move!="STRUGGLE" {
            // The original early break is inside this admission gate;
            // otherwise even Baton Pass reaches the ordinary rescan.
            if chosen_move=="BATON_PASS" && !failed {return;}
            holder.choiced=Some(chosen_move.to_owned());
        }
        if holder.choiced.as_ref().is_some_and(|chosen| {
            !holder.mon.moves.iter().take(4).any(|(name,_)|name==chosen)
        }) {
            holder.choiced=None;
        }
    }

    /// MOVEEND_NEXT_TARGET returns to the same move script, with the target
    /// partner and NO_ATTACKSTRING. Interception changes the current attacker
    /// and target; the next-target decision must use those resulting ids.
    /// The original PP/string ledger is separate from that mutable ownership.
    pub(super) fn execute_spread_script(
        &mut self,dex:&Pokedex,chart:&TypeChart,original:&Action,replay:bool,
        mut printed:bool,locked_multi:bool,skipped:Option<(Side,usize)>,
        resolved_target:Option<(Side,usize)>,_disobedient_move:bool,
    ) {
        let mut action=original.clone();
        let mut no_attack_string=skipped.is_some();
        let target=skipped.map(|(side,slot)|(side,slot^1))
            .or(resolved_target)
            .or_else(||dex.move_(&original.move_name).and_then(|mv|self.pick_target(original,mv)));
        let Some((side,slot))=target else {
            self.prepare_spread_script(dex,original,&mut printed,locked_multi);
            self.messages.push("But nothing happened!".into());return;
        };
        action.target_side=side;action.target=slot;
        if !replay {
            self.record_last_move(original,Some(original.move_name.clone()));
        }
        loop {
            // Each script pass re-enters the target-side canceler. Mobility,
            // obedience and the original move's PP have already been handled.
            loop {
                if let Some(mv)=dex.move_(&action.move_name) {
                    self.native_target_pass(&action,action.target_battler(),mv.type_id);
                }
                if self.soundproof_blocks(action.target_side,action.target,&action.move_name) {
                    self.prepare_spread_script(dex,original,&mut printed,locked_multi);
                    self.soundproof_message(action.target_side,action.target,&action.move_name);
                    break;
                }
                if self.battler(action.target_side,action.target).magic_coat {
                    let coater=(action.target_side,action.target);
                    let old_user=(action.side,action.slot);
                    self.lose_named_move_pp_to_pressure(old_user,coater,"MAGIC_COAT");
                    self.battler_mut(coater.0,coater.1).magic_coat=false;
                    self.prepare_spread_script(dex,original,&mut printed,locked_multi);
                    self.messages.push(format!("{}'s {} was bounced back by MAGIC COAT!",
                        self.prefixed_battler_name(old_user.0,old_user.1),action.move_name));
                    // setmagiccoattarget does not select a target again. It
                    // checks only the new user's opposite-side Follow Me.
                    let lure_side=coater.0.other();
                    let reflected=self.followme[side_index(lure_side)]
                        .filter(|&slot|self.battler(lure_side,slot).alive())
                        .map(|slot|(lure_side,slot)).unwrap_or(old_user);
                    action.side=coater.0;action.slot=coater.1;
                    action.target_side=reflected.0;action.target=reflected.1;
                    continue;
                }
                self.prepare_spread_script(dex,original,&mut printed,locked_multi);
                // A single script's effect sees precisely this target. The
                // generic effect handlers remain shared with ordinary moves.
                let target=(action.target_side,action.target);
                self.execute_action_target(dex,chart,&action,true,true,Some(target),true);
                break;
            }
            self.commit_native_move_pass();
            if no_attack_string {break;}
            no_attack_string=true;
            let partner=action.target^1;
            if !self.battler(action.target_side,partner).alive() {break;}
            action.target=partner;
        }
    }

    /// `rebound` = the bounce/steal re-execution channel (M352): the move
    /// was already cancelled once by SNATCH/MAGIC_COAT, so the re-run
    /// skips the mobility/obedience gates, rechecks Soundproof, spends no PP, pushes no "used"
    /// line and touches no last_move, but still checks other armed Snatches (decomp
    /// BattleScript_MagicCoatBounce / BattleScript_SnatchedMove go
    /// straight to the move effect).
    pub(super) fn execute_action_inner(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        action: &Action,
        rebound: bool,
    ) {
        self.execute_action_checked(dex, chart, action, rebound, false);
    }

    pub(super) fn execute_action_checked(
        &mut self, dex: &Pokedex, chart: &TypeChart, action: &Action,
        rebound: bool, obedience_checked: bool,
    ) {
        self.execute_action_resolved(dex,chart,action,rebound,obedience_checked,None);
    }

    pub(super) fn execute_action_resolved(
        &mut self, dex: &Pokedex, chart: &TypeChart, action: &Action,
        rebound: bool, obedience_checked: bool, resolved_target: Option<(Side,usize)>,
    ) {
        self.execute_action_target(dex,chart,action,rebound,obedience_checked,resolved_target,false);
    }
}
