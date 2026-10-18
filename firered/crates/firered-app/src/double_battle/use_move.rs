//! The original HandleAction_UseMove decision, before the attack canceller.
use super::*;

pub(super) struct PreparedMove {
    pub action: Action,
    pub slot: Option<usize>,
    pub target: Option<(Side, usize)>,
}

/// A single original move-script pass. The selected-action ledger outlives
/// called scripts and NEXT_TARGET, while this command state is consumed once.
struct HistoryPass {
    actor: (Side, usize),
    target: (Side, usize),
    result: u8,
    move_type: Option<u8>,
    fainted: u8,
}

/// Current/Chosen and the physical PP position survive a script call. No
/// history register is inferred from damage, captions or the scheduled actor.
pub(super) struct MoveEnd {
    owner: (Side, usize),
    printed: bool,
    obeyed: bool,
    swap: bool,
    fainted: u8,
    terminal: action_finished::Terminal,
    pass: Option<HistoryPass>,
}

impl DoubleBattle {
    pub(super) fn begin_native_move(&mut self, _dex: &Pokedex, action: &Action) {
        self.current_move = Some(action.move_name.clone());
        self.native_move_end = Some(MoveEnd {
            owner: (action.side, action.slot),
            printed: false,
            obeyed: false,
            swap: false,
            fainted: 0,
            terminal: action_finished::Terminal::End,
            pass: None,
        });
    }

    pub(super) fn observe_native_action(&mut self, action: &Action) {
        self.native_action_actor(action);
        self.current_move = Some(action.move_name.clone());
        let mv = self.catalog.move_(&action.move_name);
        let target = if mv.is_some_and(|mv| mv.target_user) {
            (action.side, action.slot)
        } else {
            self.obedience_random_target
                .unwrap_or_else(|| action.target_battler())
        };
        if let Some(end) = &mut self.native_move_end {
            end.owner = (action.side, action.slot);
            end.pass = Some(HistoryPass {
                actor: end.owner,
                target,
                result: 0,
                move_type: mv.map(|mv| mv.type_id),
                fainted: end.fainted,
            });
        }
    }

    pub(super) fn native_attack_string(&mut self) -> bool {
        let Some(end) = &mut self.native_move_end else {
            return false;
        };
        end.printed = true;
        true
    }

    pub(super) fn record_last_move(&mut self, action: &Action, name: Option<String>) {
        if self.native_move_end.is_none() {
            self.battler_mut(action.side, action.slot).last_move = name;
        }
    }

    pub(super) fn native_canceller_obeyed(&mut self) {
        if let Some(end) = &mut self.native_move_end {
            end.obeyed = self.current_move_obeyed;
        }
    }

    pub(super) fn native_move_failed(&mut self, failed: bool) {
        if let Some(pass) = self
            .native_move_end
            .as_mut()
            .and_then(|end| end.pass.as_mut())
        {
            if failed {
                pass.result |= 0x20;
            } else {
                pass.result &= !0x20;
            }
        }
    }

    pub(super) fn native_move_result(&mut self, flags: u8) {
        if let Some(pass) = self
            .native_move_end
            .as_mut()
            .and_then(|end| end.pass.as_mut())
        {
            pass.result = flags;
        }
    }

    pub(super) fn native_move_flag(&mut self, flag: u8) {
        if let Some(pass) = self
            .native_move_end
            .as_mut()
            .and_then(|end| end.pass.as_mut())
        {
            pass.result |= flag;
        }
    }

    pub(super) fn native_move_target(&mut self, target: (Side, usize)) {
        if let Some(pass) = self
            .native_move_end
            .as_mut()
            .and_then(|end| end.pass.as_mut())
        {
            pass.target = target;
        }
    }

    /// Used only where original JumpIfMoveFailed/typecalc explicitly clears
    /// both registers. MoveEnd failure itself must leave the old type alone.
    pub(super) fn native_clear_incoming(&mut self, target: (Side, usize)) {
        let b = self.battler_mut(target.0, target.1);
        b.last_hit_move = None;
        b.last_hit_type = None;
    }

    pub(super) fn native_accuracy_missed(&mut self, target: (Side, usize), flags: u8) {
        self.native_move_flag(flags);
        self.native_clear_incoming(target);
    }

    pub(super) fn native_move_type(&mut self, move_type: u8) {
        if let Some(pass) = self
            .native_move_end
            .as_mut()
            .and_then(|end| end.pass.as_mut())
        {
            pass.move_type = Some(move_type);
        }
    }

    /// Damage/sweep entry already selected this target. No chooser, PP or
    /// accuracy is rerun to describe the command's actual roles.
    pub(super) fn native_target_pass(
        &mut self,
        action: &Action,
        target: (Side, usize),
        move_type: u8,
    ) {
        if let Some(end) = &mut self.native_move_end {
            let fainted = end.fainted;
            let pass = end.pass.get_or_insert_with(|| HistoryPass {
                actor: (action.side, action.slot),
                target,
                result: 0,
                move_type: Some(move_type),
                fainted,
            });
            pass.actor = (action.side, action.slot);
            pass.target = target;
            pass.move_type = Some(move_type);
        }
    }

    pub(super) fn native_move_fainted(&mut self, side: Side, slot: usize) {
        if let Some(end) = &mut self.native_move_end {
            let bit = 1 << battler_index(side, slot);
            end.fainted |= bit;
            if let Some(pass) = &mut end.pass {
                pass.fainted |= bit;
            }
        }
    }

    pub(super) fn native_snatch_swap(&mut self) {
        if let Some(end) = &mut self.native_move_end {
            end.swap = !end.swap;
        }
    }

    /// The original common ButItFailed script sets FAILED. Commands such
    /// as statbuffchange/protect set MISSED themselves and do not use this.
    pub(super) fn native_but_it_failed(&mut self) {
        self.native_move_flag(0x20);
        self.messages.push("But it failed!".into());
    }

    /// Commands with print-from-table failure (weather, side screens,
    /// protect, stockpile) set MISSED, not BattleScript_ButItFailed.
    pub(super) fn native_missed_failure(&mut self) {
        self.native_move_flag(1);
        self.messages.push("But it failed!".into());
    }

    /// Consume Choice then UPDATE_LAST_MOVES in their original order. The
    /// latter's SWAP changes history/ActionFinished roles, never Choice's
    /// preceding holder. Both are one script pass, not one selected action.
    pub(super) fn commit_native_move_pass(&mut self) {
        let Some(mut end) = self.native_move_end.take() else {
            return;
        };
        let Some(mut pass) = end.pass.take() else {
            self.native_move_end = Some(end);
            return;
        };
        let chosen = self.current_chosen_move.clone();
        let current = self.current_move.clone();
        if let Some(chosen) = chosen.as_deref() {
            self.record_choice_moveend(
                pass.actor.0,
                pass.actor.1,
                chosen,
                end.obeyed,
                pass.result & 0x20 != 0,
            );
        }
        if end.swap {
            std::mem::swap(&mut pass.actor, &mut pass.target);
            end.swap = false;
        }
        end.owner = pass.actor;
        let final_action = Action {
            side: pass.actor.0,
            slot: pass.actor.1,
            move_name: current.clone().unwrap_or_else(|| "NONE".into()),
            target_side: pass.target.0,
            target: pass.target.1,
            is_switch: false,
            is_item: false,
            item: None,
        };
        self.native_action_actor(&final_action);
        if end.printed {
            self.battler_mut(pass.actor.0, pass.actor.1)
                .last_printed_move = chosen.clone();
        }
        let originally_baton = chosen
            .as_deref()
            .and_then(|name| self.catalog.move_(name))
            .is_some_and(|mv| move_effect(mv) == MoveEffect::BatonPass);
        let actor_id = battler_index(pass.actor.0, pass.actor.1);
        let absent = self.native_absent[actor_id] || self.native_selected_absent(actor_id);
        if !absent && !originally_baton {
            let unavailable = Some("UNAVAILABLE".to_string());
            let actor = self.battler_mut(pass.actor.0, pass.actor.1);
            actor.last_move = if end.obeyed {
                chosen.clone()
            } else {
                unavailable.clone()
            };
            actor.last_resulting_move = if end.obeyed {
                current.clone()
            } else {
                unavailable.clone()
            };
            let target = self.battler_mut(pass.target.0, pass.target.1);
            if pass.fainted & (1 << battler_index(pass.target.0, pass.target.1)) == 0 {
                target.last_hit_by = Some(pass.actor);
            }
            if end.obeyed && pass.result & 0x29 == 0 {
                if chosen
                    .as_deref()
                    .is_some_and(|name| matches!(name, "UNAVAILABLE" | "MOVE_UNAVAILABLE"))
                {
                    target.last_hit_move = unavailable;
                } else {
                    target.last_hit_move = current;
                    target.last_hit_type = pass.move_type;
                }
            } else {
                target.last_hit_move = unavailable;
            }
        }
        self.native_move_end = Some(end);
    }

    /// A script that jumps to an end2-only protection page never executes
    /// Cmd_moveend. Preserve its old registers instead of inventing success.
    pub(super) fn native_skip_move_pass(&mut self, end2: bool) {
        if let Some(end) = &mut self.native_move_end {
            end.pass = None;
            if end2 {
                end.terminal = action_finished::Terminal::End2;
            }
        }
    }

    pub(super) fn finish_native_move(&mut self) {
        let Some(terminal) = self.native_move_end.as_ref().map(|end| end.terminal) else {
            return;
        };
        self.commit_native_move_pass();
        self.native_move_end = None;
        self.native_action_script_end(terminal);
    }

    /// Cmd_metronome / Cmd_callterrainattack set only Current and run
    /// GetMoveTarget once. Each
    /// enters a new script with the original completed mobility tracker,
    /// not the NO_PP/ALLOW_NO_PP channel used by Coat/Snatch replays.
    pub(super) fn execute_called_move(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        caller: &Action,
        called: String,
    ) {
        let mut action = caller.clone();
        action.move_name = called;
        let target = dex
            .move_(&action.move_name)
            .and_then(|mv| self.native_get_move_target(&action, mv));
        if let Some((side, slot)) = target {
            action.target_side = side;
            action.target = slot;
        }
        self.execute_action_resolved(dex, chart, &action, false, true, target);
    }

    /// Read live DisableStruct/moves only when this stored action actually
    /// executes. The frozen action, priority and turn order are never edited.
    pub(super) fn prepare_use_move(
        &mut self,
        dex: &Pokedex,
        selected: &Action,
        selected_slot: Option<usize>,
    ) -> PreparedMove {
        // HandleAction_ActionFinished clears all SpecialStatuses before
        // the next stored action starts; early cancelled actions must not
        // leak a redirected flag into another battler's move.
        self.lightning_rod_redirected = [false; 4];
        let mut action = selected.clone();
        let mut slot = selected_slot;
        let mut retarget = false;
        if action.move_name == "STRUGGLE" {
            // noValidMoves precedes both locked moves and Encore.
            retarget = true;
        } else if let Some(locked) = self
            .battler(action.side, action.slot)
            .forced_action()
            .cloned()
        {
            action = locked;
        } else if let Some((encored, _)) = self.battler(action.side, action.slot).encored.clone() {
            let pos = usize::from(self.battler(action.side, action.slot).encore_pos);
            let current = self
                .battler(action.side, action.slot)
                .mon
                .moves
                .get(pos)
                .map(|m| m.0.clone())
                .unwrap_or_else(|| "NONE".into());
            action.move_name = current.clone();
            slot = Some(pos);
            if current != encored {
                let owner = self.battler_mut(action.side, action.slot);
                owner.encored = None;
                owner.encore_pos = 0;
                // encoreTimerStartValue is not cleared by the original.
            }
            // There is deliberately no PP check here. A faster Spite can
            // empty the slot after selection; the native canceller reports
            // NoPPForMove instead of restoring the user's frozen choice.
            retarget = true;
        } else if let Some(pos) = selected_slot {
            if let Some(current) = self.battler(action.side, action.slot).mon.moves.get(pos) {
                if current.0 != action.move_name {
                    action.move_name = current.0.clone();
                    retarget = true;
                }
            }
        }
        if let Some(mv) = dex.move_(&action.move_name) {
            if retarget {
                if let Some((side, index)) = self.native_get_move_target(&action, mv) {
                    action.target_side = side;
                    action.target = index;
                }
            }
            let target = self.native_use_move_target(&action, mv);
            // Action retains gBattleStruct->moveTarget. The separate final
            // target is gBattlerTarget and is pinned for this script's
            // canceler/PP/effects; locked continuations keep the stored cell.
            PreparedMove {
                action,
                slot,
                target,
            }
        } else {
            PreparedMove {
                action,
                slot,
                target: None,
            }
        }
    }

    /// battle_util.c:GetMoveTarget, including rejection draws and the
    /// recorded-target stage that precedes HandleAction's final target.
    fn native_get_move_target(&mut self, action: &Action, mv: &MoveData) -> Option<(Side, usize)> {
        use firered_data::pokedex::{
            TARGET_RANDOM, TARGET_SELECTED, TARGET_USER, TARGET_USER_OR_SELECTED,
        };
        let foes = action.side.other();
        let lure =
            self.followme[side_index(foes)].filter(|&index| self.battler(foes, index).mon.hp != 0);
        match mv.target {
            TARGET_SELECTED => {
                if let Some(index) = lure {
                    return Some((foes, index));
                }
                let mut index = self.struggle_execution_target(action.side)?;
                if mv.move_type == "TYPE_ELECTRIC"
                    && (0..2).any(|i| {
                        self.battler(foes, i).mon.ability.as_deref() == Some("LIGHTNING_ROD")
                    })
                    && self.battler(foes, index).mon.ability.as_deref() != Some("LIGHTNING_ROD")
                {
                    index ^= 1;
                    self.mark_lightning_rod_redirect(foes, index);
                }
                Some((foes, index))
            }
            TARGET_RANDOM => {
                if let Some(index) = lure {
                    return Some((foes, index));
                }
                Some(self.native_random_opponent(action.side))
            }
            TARGET_USER | TARGET_USER_OR_SELECTED => Some((action.side, action.slot)),
            // DEPENDS/BOTH/FOES_AND_ALLY/OPPONENTS_FIELD all begin at the
            // opposing left, independent of the attacker's flank.
            _ => {
                let index = if self.battler(foes, 0).alive() { 0 } else { 1 };
                Some((foes, index))
            }
        }
    }

    fn native_random_opponent(&mut self, side: Side) -> (Side, usize) {
        let foes = side.other();
        let mut index = if self.rng.next(2) != 0 { 0 } else { 1 };
        if !self.battler(foes, index).alive() {
            index ^= 1;
        }
        (foes, index)
    }

    fn mark_lightning_rod_redirect(&mut self, side: Side, slot: usize) {
        self.lightning_rod_redirected[battler_index(side, slot)] = true;
    }

    /// Target choice only records the native SpecialStatus bit. Actual
    /// TookAttack runs after the attack canceller's early exits and reflects
    /// its then-current target, including a reflected/called script's target.
    pub(super) fn announce_lightning_rod(&mut self, action: &Action) {
        let (side, slot) = self
            .obedience_random_target
            .unwrap_or_else(|| action.target_battler());
        let flag = &mut self.lightning_rod_redirected[battler_index(side, slot)];
        if !*flag {
            return;
        }
        *flag = false;
        let name = self.battler(side, slot).mon.display_name().to_string();
        self.messages
            .push(format!("{name}'s LIGHTNING ROD took the attack!"));
    }

    /// The second half of HandleAction_UseMove. In particular RANDOM gets
    /// another draw after GetMoveTarget, even when Follow Me supplied the
    /// first stored target. A registered but fainted lure still suppresses
    /// Lightning Rod; the selected-target override additionally needs HP.
    fn native_use_move_target(&mut self, action: &Action, mv: &MoveData) -> Option<(Side, usize)> {
        use firered_data::pokedex::{TARGET_RANDOM, TARGET_SELECTED, TARGET_USER};
        let foes = action.side.other();
        let lure = self.followme[side_index(foes)];
        if mv.target == TARGET_SELECTED {
            if let Some(index) = lure.filter(|&index| self.battler(foes, index).mon.hp != 0) {
                return Some((foes, index));
            }
        }
        let mut target = (action.target_side, action.target.min(1));
        if lure.is_none()
            && (mv.power != 0 || mv.target != TARGET_USER)
            && self.battler(target.0, target.1).mon.ability.as_deref() != Some("LIGHTNING_ROD")
            && mv.move_type == "TYPE_ELECTRIC"
        {
            let rod = self
                .last_order
                .iter()
                .copied()
                .map(battler_at)
                .find(|&(side, index)| {
                    side == foes
                        && (side, index) != target
                        && self.battler(side, index).mon.ability.as_deref() == Some("LIGHTNING_ROD")
                });
            if let Some((side, index)) = rod {
                self.mark_lightning_rod_redirect(side, index);
                return Some((side, index));
            }
        }
        if mv.target & TARGET_RANDOM != 0 {
            return Some(self.native_random_opponent(action.side));
        }
        if !self.battler(target.0, target.1).alive() {
            if target.0 == foes {
                target.1 ^= 1;
            } else {
                target = (foes, action.slot);
                if !self.battler(target.0, target.1).alive() {
                    target.1 ^= 1;
                }
            }
        }
        Some(target)
    }
}
