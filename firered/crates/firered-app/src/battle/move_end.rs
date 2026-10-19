//! The original Choice and UPDATE_LAST_MOVES command boundary.
//!
//! This is separate from the selected action's ActionFinished owner. A pass
//! records command-produced flags/type/faint markers; it never infers a hit
//! from damage, HP, text, or the originally scheduled battler.
use super::*;

#[derive(Clone, Debug, Default)]
pub(super) struct History {
    pub(super) resulting: [Option<String>; 2],
    pub(super) landed: [Option<String>; 2],
    pub(super) source: [Option<usize>; 2],
}

#[derive(Clone, Debug)]
pub(super) struct Pass {
    pub(super) flags: u8,
    pub(super) move_type: u8,
    pub(super) fainted: u8,
    pub(super) skip: bool,
    pub(super) end2: bool,
    pub(super) committed: bool,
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
    pub(super) fn native_single_move_begin(&mut self, current_type: u8) {
        self.single_move_end = Some(Pass {
            flags: 0,
            move_type: current_type,
            fainted: 0,
            skip: false,
            end2: false,
            committed: false,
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
            pass.context = Some(snapshot);
        }
    }

    pub(super) fn native_single_move_current(&mut self, current: Option<&str>) {
        if let Some(pass) = self.single_move_end.as_mut().filter(|pass| !pass.committed) {
            let current = current.unwrap_or("NONE").to_string();
            pass.current_override = Some(current.clone());
            if let Some(context) = &mut pass.context {
                context.current = current;
            }
        }
    }

    pub(super) fn native_single_move_target(&mut self, target: usize) {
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
        if let Some(pass) = self.single_move_end.as_mut().filter(|pass| !pass.committed) {
            pass.flags |= flags;
        }
    }

    pub(super) fn native_single_move_result(&mut self, flags: u8) {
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

    pub(super) fn native_single_move_commit(&mut self) -> bool {
        let Some(pass) = self.single_move_end.as_mut().filter(|pass| !pass.committed) else {
            return false;
        };
        let Some(context) = pass.context.clone() else {
            return false;
        };
        pass.committed = true;
        let pass = pass.clone();
        let mut actor = context.actor;
        let mut target = context.target;
        if pass.skip {
            if !self.single_pursuit_subscript {
                self.native_single_action_actor(actor);
            }
            return true;
        }
        let chosen = context.chosen.as_deref().unwrap_or("UNAVAILABLE");
        let originally_baton = if let Some((mv, _)) = self.studio_moves.get(chosen) {
            move_effect(mv) == MoveEffect::BatonPass
        } else {
            Pokedex::shared()
                .move_(chosen)
                .is_some_and(|mv| move_effect(mv) == MoveEffect::BatonPass)
        };
        // Cmd_moveend Choice precedes SWAP. FAILED alone does not prohibit
        // locking; only successful originally-chosen Baton Pass is excluded.
        {
            let mon = if actor == 0 {
                &self.player
            } else {
                &self.enemy
            };
            let lock = if actor == 0 {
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
                && (!originally_baton || pass.flags & 0x20 != 0)
            {
                *lock = move_name(chosen);
            }
            if lock
                .as_ref()
                .is_some_and(|name| !mon.moves.iter().any(|(n, _)| n == name))
            {
                *lock = None;
            }
        }
        // Pursuit's switch-script call executes through Choice, then returns.
        // It does not execute UPDATE_LAST_MOVES/SWAP or finish a new action.
        if self.single_pursuit_subscript {
            return true;
        }
        if context.marker & native_action::SWAP_ATTACKER_TARGET != 0 {
            std::mem::swap(&mut actor, &mut target);
        }
        self.native_single_action_actor(actor);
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
            return true;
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
        if pass.fainted & (1 << target) == 0 {
            self.single_history.source[target] = Some(actor);
        }
        if context.obeyed && pass.flags & 0x29 == 0 {
            if context.chosen.is_none() || matches!(chosen, "UNAVAILABLE" | "MOVE_UNAVAILABLE") {
                self.single_history.landed[target] = unavailable;
            } else {
                self.single_history.landed[target] = move_name(&context.current);
                if target == 0 {
                    self.player_last_hit_type = Some(pass.move_type);
                } else {
                    self.enemy_last_hit_type = Some(pass.move_type);
                }
            }
        } else {
            self.single_history.landed[target] = unavailable;
        }
        true
    }
}

#[cfg(test)]
#[path = "move_end_tests.rs"]
mod tests;
