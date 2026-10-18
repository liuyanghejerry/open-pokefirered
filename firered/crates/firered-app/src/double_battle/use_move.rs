//! The original HandleAction_UseMove decision, before the attack canceller.
use super::*;

pub(super) struct PreparedMove {
    pub action: Action,
    pub slot: Option<usize>,
    pub target: Option<(Side, usize)>,
}

/// Current/Chosen and the original physical PP position survive a script
/// call. History is committed by moveend, including after a live controller.
pub(super) struct MoveEnd {
    deferred: bool,
    owner: (Side, usize),
    printed: bool,
    obeyed: bool,
    failed: bool,
}

impl DoubleBattle {
    pub(super) fn begin_native_move(&mut self, dex: &Pokedex, action: &Action) {
        self.current_move = Some(action.move_name.clone());
        self.native_move_end = Some(MoveEnd {
            deferred: action.move_name == "NATURE_POWER"
                || dex.move_(&action.move_name).is_some_and(|mv|mv.effect=="EFFECT_PRESENT")
                || dex.move_(&action.move_name).is_some_and(|mv| {
                    matches!(
                        move_effect(mv),
                        MoveEffect::Metronome | MoveEffect::BatonPass
                    )
                }),
            owner: (action.side, action.slot),
            printed: false,
            obeyed: false,
            failed: false,
        });
    }

    pub(super) fn observe_native_action(&mut self, action: &Action) {
        self.native_action_actor(action);
        self.current_move = Some(action.move_name.clone());
        if let Some(end) = &mut self.native_move_end {
            end.owner = (action.side, action.slot);
            // A disobedient replacement can become Nature Power after
            // begin_native_move. Defer its parent history before it prints
            // or writes LastMoves, just as for a selected calling move.
            if action.move_name == "NATURE_POWER" {
                end.deferred = true;
            }
        }
    }

    pub(super) fn native_attack_string(&mut self) -> bool {
        let Some(end) = &mut self.native_move_end else {
            return false;
        };
        end.printed = true;
        end.deferred
    }

    pub(super) fn record_last_move(&mut self, action: &Action, name: Option<String>) {
        if !self
            .native_move_end
            .as_ref()
            .is_some_and(|end| end.deferred)
        {
            self.battler_mut(action.side, action.slot).last_move = name;
        }
    }

    pub(super) fn native_canceller_obeyed(&mut self) {
        if let Some(end) = &mut self.native_move_end {
            end.obeyed = self.current_move_obeyed;
        }
    }

    pub(super) fn native_move_failed(&mut self, failed: bool) {
        if let Some(end) = &mut self.native_move_end {
            end.failed = failed;
        }
    }

    pub(super) fn finish_native_move(&mut self) {
        let Some(end) = self.native_move_end.take() else {
            return;
        };
        let chosen = self.current_chosen_move.clone();
        let resulting = self.current_move.clone();
        // originallyUsedMove is Chosen, including when Current was changed
        // by Metronome or cleared by SwitchInClearSetData.
        let originally_baton = chosen
            .as_deref()
            .and_then(|name| self.catalog.move_(name))
            .is_some_and(|mv| move_effect(mv) == MoveEffect::BatonPass);
        if end.deferred {
            let obeyed = end.obeyed;
            let b = self.battler_mut(end.owner.0, end.owner.1);
            if end.printed {
                b.last_printed_move = chosen.clone();
            }
            if !originally_baton {
                b.last_move = if obeyed { chosen.clone() } else { None };
                b.last_resulting_move = if obeyed { resulting } else { None };
            }
            if let Some(chosen) = chosen {
                self.record_choice_moveend(end.owner.0, end.owner.1, &chosen, obeyed, end.failed);
            }
        } else {
            let b = self.battler_mut(end.owner.0, end.owner.1);
            if end.printed && b.last_move == chosen {
                b.last_resulting_move = resulting;
            }
        }
        self.native_action_script_end(action_finished::Terminal::End);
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
        if let Some(end) = &mut self.native_move_end {
            end.deferred = true;
        }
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
