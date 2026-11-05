//! The original Choice and UPDATE_LAST_MOVES command boundary.
//!
//! This is separate from the selected action's ActionFinished owner. A pass
//! records command-produced flags/type/faint markers; it never infers a hit
//! from damage, HP, text, or the originally scheduled battler.
use super::*;

#[path = "move_end/registers.rs"]
mod registers;
#[path = "move_end/immunity.rs"]
mod immunity;
#[path = "move_end/synchronize.rs"]
mod synchronize;
#[path = "move_end/contact.rs"]
mod contact;
pub(super) use contact::Contact;
pub(super) use synchronize::{STATUS_ABILITY_EFFECT, SYNCHRONIZE_PENDING};
#[path = "move_end/items.rs"]
mod items;
pub(super) use immunity::Cure;
pub(super) use items::{Activation, Payload as HeldPayload};
#[path = "move_end/attacker_item.rs"]
mod attacker_item;
#[path = "move_end/item_transfer.rs"]
mod item_transfer;
pub(super) use item_transfer::{ItemCommand, ItemState};
#[cfg(test)]
#[path = "move_end/item_transfer_tests.rs"]
mod item_transfer_tests;
#[cfg(test)]
#[path = "move_end/ability_tests.rs"]
mod ability_tests;
#[cfg(test)]
#[path = "move_end/synchronize_tests.rs"]
mod synchronize_tests;
#[cfg(test)]
#[path = "move_end/contact_tests.rs"]
mod contact_tests;
pub(super) use registers::Registers;

#[derive(Clone, Debug, Default)]
pub(super) struct History {
    pub(super) resulting: [Option<String>; 2],
    pub(super) landed: [Option<String>; 2],
    pub(super) source: [Option<usize>; 2],
    pub(super) mirror: firered_data::battle::mirror_move::History<2>,
}

#[derive(Clone, Debug)]
pub(super) struct Pass {
    pub(super) flags: u8,
    pub(super) move_type: u8,
    pub(super) fainted: u8,
    pub(super) skip: bool,
    pub(super) end2: bool,
    pub(super) committed: bool,
    immunity_done: bool,
    synchronize_done: [bool; 2],
    pub(super) contact_done: bool,
    choice_done: bool,
    items_queued: bool,
    pub(super) attacker_item_done: bool,
    context: Option<ContextSnapshot>,
    current_override: Option<String>,
}

/// Command roles and move identity must survive an asynchronous movie, faint,
/// EXP/lesson and replacement. These are captured from the actual script,
/// never reconstructed from the replacement Mon or selected action later.
#[derive(Clone, Debug)]
struct ContextSnapshot {
    actor: usize,
    target: usize,
    chosen: Option<String>,
    current: String,
    marker: u32,
    obeyed: bool,
}

impl From<&native_action::ActionContext> for ContextSnapshot {
    fn from(context: &native_action::ActionContext) -> Self {
        Self {
            actor: usize::from(!context.player),
            target: context.target,
            chosen: context.native_chosen.clone(),
            current: context.current.clone(),
            marker: context.marker,
            obeyed: context.obeyed,
        }
    }
}

fn move_name(name: &str) -> Option<String> {
    match name {
        "NONE" | "MOVE_NONE" => None,
        "UNAVAILABLE" | "MOVE_UNAVAILABLE" => Some("UNAVAILABLE".into()),
        _ => Some(name.into()),
    }
}

impl Battle {
    /// Resume a caller after each MoveEnd child. A hit loop uses the same
    /// children without ending its selected action between hits.
    pub(super) fn queue_single_move_end_children(&mut self, context: &native_action::ActionContext,
        resume: Step, steps: &mut Vec<Step>) -> bool {
        self.native_single_move_context(context);
        if self.single_move_end_synchronize(false) {
            steps.push(Step::SingleSynchronize {attacker:false});
        } else if self.single_move_end_immunity(context) {
            steps.push(Step::SingleImmunityScan);
        } else if self.single_move_end_synchronize(true) {
            steps.push(Step::SingleSynchronize {attacker:true});
        } else if self.single_move_end_items(context) {
            steps.extend([Step::SingleMoveEndItems, Step::SingleReplacementAttackerItem]);
        } else { return false; }
        steps.push(resume);
        true
    }

    /// The loop has already run MoveEnd through NEXT_TARGET. Its final
    /// script enters again at case 2 / case 4, or case 14 for Triple Kick.
    pub(super) fn restart_single_multi_move_end(&mut self, history_only: bool) {
        let pass = self.single_move_end.as_mut().expect("multi-hit MoveEnd pass");
        pass.flags = self.single_move_registers.result;
        pass.committed = false;
        pass.immunity_done = history_only;
        pass.synchronize_done = [history_only; 2];
        pass.choice_done = history_only;
        pass.items_queued = history_only;
        pass.attacker_item_done = history_only;
    }

    pub(super) fn native_single_move_begin(&mut self, current_type: u8) {
        self.single_move_registers.result = 0;
        self.single_move_end = Some(Pass {
            flags: 0,
            move_type: current_type,
            fainted: self.single_move_registers.fainted,
            skip: false,
            end2: false,
            committed: false,
            immunity_done: false,
            synchronize_done: [false; 2],
            contact_done: false,
            choice_done: false,
            items_queued: false,
            attacker_item_done: false,
            context: None,
            current_override: None,
        });
    }

    pub(super) fn native_single_move_context(&mut self, context: &native_action::ActionContext) {
        if let Some(pass) = self.single_move_end.as_mut().filter(|pass| !pass.committed) {
            let mut snapshot: ContextSnapshot = context.into();
            if let Some(current) = &pass.current_override {
                snapshot.current = current.clone();
            }
            self.native_current_move = move_name(&snapshot.current);
            // Selection, faint/replacement and SetMoveEffect own these bits.
            // A context captured before their asynchronous children must not
            // erase a new bit or restore one that the child already cleared.
            let command_bits = replacement::PLAYER_FAINTED | STATUS_ABILITY_EFFECT | SYNCHRONIZE_PENDING | super::run::HITMARKER_RUN;
            self.native_move_marker = (context.marker & !command_bits)
                | (self.native_move_marker & command_bits);
            self.single_move_registers.chosen = context.native_chosen.clone();
            self.single_move_registers.target = context.target;
            let actor = snapshot.actor;
            let changed_actor = pass.context.as_ref().is_none_or(|old| old.actor != actor);
            pass.context = Some(snapshot);
            if changed_actor { self.native_single_action_actor(actor); }
        }
    }

    pub(super) fn native_single_move_current(&mut self, current: Option<&str>) {
        self.native_current_move = current.and_then(move_name);
        if let Some(pass) = self.single_move_end.as_mut().filter(|pass| !pass.committed) {
            let current = current.unwrap_or("NONE").to_string();
            pass.current_override = Some(current.clone());
            if let Some(context) = &mut pass.context {
                context.current = current;
            }
        }
    }

    pub(super) fn native_single_move_target(&mut self, target: usize) {
        self.single_move_registers.target = target;
        if let Some(context) = self
            .single_move_end
            .as_mut()
            .filter(|pass| !pass.committed)
            .and_then(|pass| pass.context.as_mut())
        {
            context.target = target;
        }
    }

    pub(super) fn native_single_move_flag(&mut self, flags: u8) {
        self.single_move_registers.result |= flags;
        if let Some(pass) = self.single_move_end.as_mut().filter(|pass| !pass.committed) {
            pass.flags |= flags;
        }
    }

    pub(super) fn native_single_move_result(&mut self, flags: u8) {
        self.single_move_registers.result = flags;
        if let Some(pass) = self.single_move_end.as_mut().filter(|pass| !pass.committed) {
            pass.flags = flags;
        }
    }

    pub(super) fn native_single_move_type(&mut self, current_type: u8) {
        if let Some(pass) = self.single_move_end.as_mut().filter(|pass| !pass.committed) {
            pass.move_type = current_type;
        }
    }

    /// Actual JumpIfMoveFailed and the specific Levitate/Wonder Guard
    /// typecalc branches clear these two registers, never the source bank.
    /// UPDATE_LAST_MOVES's own NO_EFFECT branch does not clear the old type.
    pub(super) fn native_single_clear_incoming(&mut self, target: usize) {
        self.single_history.landed[target] = None;
        if target == 0 {
            self.player_last_hit_type = None;
        } else {
            self.enemy_last_hit_type = None;
        }
    }

    pub(super) fn native_single_move_fainted(&mut self, battler: usize) {
        if battler == 0 {
            self.native_move_marker |= replacement::PLAYER_FAINTED;
        }
        self.single_move_registers.fainted |= 1 << battler;
        if let Some(pass) = self.single_move_end.as_mut().filter(|pass| !pass.committed) {
            pass.fainted |= 1 << battler;
        }
    }

    /// An end2-only page never executes Choice or UPDATE_LAST_MOVES.
    pub(super) fn native_single_move_skip(&mut self, end2: bool) {
        if let Some(pass) = self.single_move_end.as_mut().filter(|pass| !pass.committed) {
            pass.skip = true;
            pass.end2 = end2;
        }
    }

    pub(super) fn native_single_move_ends_with_end2(&self) -> bool {
        self.single_move_end.as_ref().is_some_and(|pass| pass.end2)
    }

    pub(super) fn native_single_move_finish(&mut self, context: &native_action::ActionContext) {
        // A deferred called/replayed script supplies its final actual roles.
        // Refresh an uncommitted pass, preserving an explicit native Current
        // override; a committed pass can never execute MoveEnd twice.
        self.native_single_move_context(context);
        self.native_single_move_commit();
    }

    /// Case 4 runs after the hit's contact child and before Choice/items.
    /// A cure suspends this same pass until its data/text/icon controllers
    /// return. A no-effect scan neither opens controllers nor adds a frame.
    /// Pursuit's 3..6 slice includes this case; end2-only scripts do not.
    pub(super) fn single_move_end_immunity(&mut self, context: &native_action::ActionContext) -> bool {
        self.native_single_move_context(context);
        let Some(pass) = self.single_move_end.as_mut() else { return false; };
        if pass.committed || pass.skip || pass.immunity_done { return false; }
        pass.immunity_done = true;
        self.next_single_immunity_cure().is_some()
    }

    pub(super) fn single_move_end_synchronize(&mut self, attacker: bool) -> bool {
        let Some(pass) = self.single_move_end.as_mut() else { return false; };
        let done = &mut pass.synchronize_done[usize::from(attacker)];
        if pass.committed || pass.skip || *done { return false; }
        *done = true;
        if !attacker && self.single_pursuit_subscript { return false; }
        self.single_synchronize_available(attacker)
    }

    pub(super) fn single_move_end_legacy_abilities_done(&mut self) {
        if let Some(pass) = self.single_move_end.as_mut() {
            pass.immunity_done = true;
            pass.synchronize_done[1] = true;
        }
    }

    pub(super) fn single_move_end_legacy_next_hit(&mut self) {
        self.native_move_marker &= !SYNCHRONIZE_PENDING;
        self.single_move_end_legacy_restart();
    }

    pub(super) fn single_move_end_legacy_restart(&mut self) {
        if let Some(pass) = self.single_move_end.as_mut() {
            pass.immunity_done = false;
            pass.synchronize_done = [false; 2];
        }
    }

    /// Ordinary MoveEnd suspends its caller for item controllers before
    /// history/ActionFinished. Choice sees the old live item; case 7 then
    /// installs changedItems, and cases 8/9 see the newly received item.
    pub(super) fn single_move_end_items(&mut self, context: &native_action::ActionContext) -> bool {
        self.native_single_move_context(context);
        let Some(pass) = self.single_move_end.as_ref() else { return false; };
        if pass.committed || pass.skip || pass.items_queued || self.single_pursuit_subscript {
            return false;
        }
        let Some(snapshot) = pass.context.clone() else { return false; };
        self.single_commit_choice(&snapshot, pass.flags);
        self.commit_single_changed_items();
        let pass = self.single_move_end.as_mut().unwrap();
        pass.choice_done = true;
        pass.items_queued = true;
        true
    }

    pub(super) fn native_single_move_commit(&mut self) -> bool {
        let Some(pass) = self.single_move_end.as_mut().filter(|pass| !pass.committed) else {
            return false;
        };
        let Some(context) = pass.context.clone() else {
            return false;
        };
        pass.committed = true;
        let pass = pass.clone();
        let actor = context.actor;
        if pass.skip {
            if !self.single_pursuit_subscript {
                self.native_single_action_actor(actor);
            }
            return true;
        }
        if !pass.choice_done { self.single_commit_choice(&context, pass.flags); }
        // Pursuit's switch-script call executes through Choice, then returns.
        // It does not execute UPDATE_LAST_MOVES/SWAP or finish a new action.
        if self.single_pursuit_subscript {
            return true;
        }
        self.commit_single_changed_items();
        if self.single_moveend_actor_restored(context.actor, pass.flags) {
            self.single_move_registers.special[context.actor].restored_sprite = true;
        }
        self.single_commit_history(&context, pass.flags, pass.move_type, pass.fainted);
        true
    }

    fn single_originally_baton(&self, chosen: &str) -> bool {
        if let Some((mv, _)) = self.studio_moves.get(chosen) {
            move_effect(mv) == MoveEffect::BatonPass
        } else {
            Pokedex::shared()
                .move_(chosen)
                .is_some_and(|mv| move_effect(mv) == MoveEffect::BatonPass)
        }
    }

    fn single_commit_choice(&mut self, context: &ContextSnapshot, flags: u8) {
        let chosen = context.chosen.as_deref().unwrap_or("UNAVAILABLE");
        // Cmd_moveend Choice precedes SWAP. FAILED alone does not prohibit
        // locking; only successful originally-chosen Baton Pass is excluded.
        {
            let mon = if context.actor == 0 {
                &self.player
            } else {
                &self.enemy
            };
            let lock = if context.actor == 0 {
                &mut self.player_choiced
            } else {
                &mut self.enemy_choiced
            };
            if context.obeyed
                && mon.held_behavior() == Some("CHOICE_BAND")
                && chosen != "STRUGGLE"
                && (lock.is_none()
                    || lock.as_deref().is_some_and(|n| {
                        matches!(n, "NONE" | "MOVE_NONE" | "UNAVAILABLE" | "MOVE_UNAVAILABLE")
                    }))
            {
                if chosen == "BATON_PASS" && flags & 0x20 == 0 { return; }
                *lock = move_name(chosen);
            }
            if lock
                .as_ref()
                .is_some_and(|name| !mon.moves.iter().any(|(n, _)| n == name))
            {
                *lock = None;
            }
        }
    }

    fn single_commit_history(&mut self, context: &ContextSnapshot, flags: u8, move_type: u8, fainted: u8) {
        let mut actor = context.actor;
        let mut target = context.target;
        let chosen = context.chosen.as_deref().unwrap_or("UNAVAILABLE");
        let originally_baton = self.single_originally_baton(chosen);
        if context.marker & native_action::SWAP_ATTACKER_TARGET != 0 {
            std::mem::swap(&mut actor, &mut target);
        }
        self.native_single_action_actor(actor);
        self.single_move_registers.target = target;
        self.native_move_marker &= !native_action::SWAP_ATTACKER_TARGET;
        if context.marker & native_action::ATTACKSTRING_PRINTED != 0 {
            if actor == 0 {
                self.player_last_printed_move = move_name(chosen);
            } else {
                self.enemy_last_printed_move = move_name(chosen);
            }
        }
        if self.native_single_live_absent(actor)
            || self.native_single_selected_absent(actor)
            || originally_baton
        {
            self.native_single_mirror_move_end();
            return;
        }
        let unavailable = Some("UNAVAILABLE".to_string());
        let last = if context.obeyed {
            move_name(chosen)
        } else {
            unavailable.clone()
        };
        if actor == 0 {
            self.player_last_move = last;
        } else {
            self.enemy_last_move = last;
        }
        self.single_history.resulting[actor] = if context.obeyed {
            move_name(&context.current)
        } else {
            unavailable.clone()
        };
        // LastHitBy is independent of OBEYS and NO_EFFECT. Only the actual
        // tryfaintmon marker suppresses this write; HP0 is not that marker.
        if fainted & (1 << target) == 0 {
            self.single_history.source[target] = Some(actor);
        }
        if context.obeyed && flags & 0x29 == 0 {
            if context.chosen.is_none() || matches!(chosen, "UNAVAILABLE" | "MOVE_UNAVAILABLE") {
                self.single_history.landed[target] = unavailable;
            } else {
                self.single_history.landed[target] = move_name(&context.current);
                if target == 0 {
                    self.player_last_hit_type = Some(move_type);
                } else {
                    self.enemy_last_hit_type = Some(move_type);
                }
            }
        } else {
            self.single_history.landed[target] = unavailable;
        }
        self.native_single_mirror_move_end();
    }

    fn single_replacement_context(&self) -> ContextSnapshot {
        assert!(self.native_current_move.is_none(), "switch-in sets Current=NONE");
        ContextSnapshot {
            actor: self.single_action_owner.native_attacker(),
            target: self.single_move_registers.target,
            chosen: Some(self.single_move_registers.chosen.clone().unwrap_or_else(|| "NONE".into())),
            current: "NONE".into(),
            marker: self.native_move_marker,
            obeyed: self.native_move_marker & native_action::OBEYS != 0,
        }
    }

    pub(super) fn single_replacement_choice(&mut self) {
        self.single_commit_choice(&self.single_replacement_context(), self.single_move_registers.result);
    }

    pub(super) fn single_replacement_history(&mut self) {
        let context = self.single_replacement_context();
        let regs = &self.single_move_registers;
        self.single_commit_history(&context, regs.result, regs.dynamic_type & 0x3F, regs.fainted);
        // A normal Baton return still reaches FinishChosenAction, but its
        // stale context must not execute this already-completed pass again.
        if let Some(pass) = &mut self.single_move_end { pass.committed = true; }
    }

}

#[cfg(test)]
#[path = "move_end_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "move_end/mirror_tests.rs"]
mod mirror_tests;
