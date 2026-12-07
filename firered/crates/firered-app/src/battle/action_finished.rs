//! One completion ticket per selected single-battle action.
//!
//! MoveEnd is a separate command owned by the move script. In particular a
//! called move, Magic Coat/Snatch replay, or Pursuit switch child must not
//! manufacture another selected action here. The Battle service retains its
//! actual script/controller/faint/EXP/lesson/replacement owners; this module
//! neither predicts their completion from HP nor supplies a delay for them.
//!
//! Original reference 037335f4: battle_main.c HandleAction_TryFinish,
//! HandleAction_NothingIsFainted, HandleAction_ActionFinished (4433-4487),
//! and battle_script_commands.c Cmd_end/Cmd_end2/Cmd_end3 (3798-3820).

use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Move,
    Switch,
    Item,
    Run,
    NothingIsFainted,
    ForcedFinished,
    TryFinish,
    SafariBall,
    SafariBait,
    SafariRock,
    SafariWatch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Terminal {
    End,
    End2,
    FinishAction,
    NothingIsFainted,
    ForcedFinished,
    Outcome,
    TryFinish,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stage {
    Script,
    WaitControllers,
    TryFinish,
    Ready,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Ticket {
    pub(super) serial: u64,
    pub(super) scheduled_actor: usize,
    pub(super) native_attacker: usize,
    pub(super) kind: Kind,
    pub(super) terminal: Option<Terminal>,
    pub(super) stage: Stage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TryFinish {
    Busy,
    Done,
}

pub(super) trait Services {
    /// Actual admitted owners only. Menu input, EXP and required replacements
    /// must continue to run through Battle rather than being advanced here.
    fn script_or_controller_busy(&self) -> bool;

    /// HandleFaintedMonActions has returned only after its real children have
    /// returned. A Busy result may start one of those children.
    fn try_finish(&mut self) -> TryFinish;

    /// Perform the native cleanup for this terminal and return its observable
    /// before/after fields as an object. NothingIsFainted has the narrower
    /// marker-only cleanup. The actual attacker, not the scheduled selection,
    /// owns ActionFinished's incoming-history clear.
    fn action_finished(&mut self, attacker: usize, terminal: Terminal) -> Value;
}

#[derive(Debug, Default)]
pub(super) struct Owner {
    ticket: Option<Ticket>,
    completed: u64,
    // gBattlerAttacker is retained between actions. Neither an absent slot nor
    // RunTurnActionsFunctions' outcome override executes a UseMove assignment.
    native_attacker: usize,
    last: Option<Value>,
}

impl Owner {
    pub(super) fn begin(&mut self, scheduled_actor: usize, kind: Kind) {
        assert!(scheduled_actor < 2, "single selected actor must be 0 or 1");
        assert!(self.ticket.is_none(), "selected action is still pending");
        self.ticket = Some(Ticket {
            serial: self
                .completed
                .checked_add(1)
                .expect("action serial overflow"),
            scheduled_actor,
            native_attacker: self.native_attacker,
            kind,
            terminal: None,
            stage: Stage::Script,
        });
    }

    /// Call only when a native command actually assigns gBattlerAttacker,
    /// including MoveEnd's post-SWAP attacker and switch child scripts.
    pub(super) fn actor(&mut self, actor: usize) {
        assert!(actor < 2, "single native attacker must be 0 or 1");
        self.native_attacker = actor;
        if let Some(ticket) = &mut self.ticket {
            ticket.native_attacker = actor;
        }
    }

    /// A selected script's actual terminal (or its scheduled TryFinish entry),
    /// never a nested call/return/end3.
    /// End's result-flag clear belongs to the command executor; this owner only
    /// preserves the distinction from End2 while dispatching TryFinish.
    pub(super) fn script_end(&mut self, terminal: Terminal) {
        let ticket = self.ticket.as_mut().expect("no selected action to end");
        assert_eq!(ticket.stage, Stage::Script, "selected script already ended");
        ticket.terminal = Some(terminal);
        ticket.stage = Stage::WaitControllers;
    }

    /// Returns true only after this selected action's actual ActionFinished
    /// (or NothingIsFainted) cleanup has run, or when no ticket is pending.
    pub(super) fn poll(&mut self, services: &mut impl Services) -> bool {
        let Some(ticket) = self.ticket else {
            return true;
        };
        if ticket.stage == Stage::Script || services.script_or_controller_busy() {
            return false;
        }

        let terminal = ticket
            .terminal
            .expect("ended selected action has a terminal");
        if ticket.stage == Stage::WaitControllers {
            self.ticket.as_mut().unwrap().stage = if matches!(
                terminal,
                Terminal::End | Terminal::End2 | Terminal::TryFinish
            ) {
                Stage::TryFinish
            } else {
                Stage::Ready
            };
        }
        if self.ticket.unwrap().stage == Stage::TryFinish {
            if services.try_finish() == TryFinish::Busy {
                return false;
            }
            self.ticket.as_mut().unwrap().stage = Stage::Ready;
        }
        // A service that returned Done may itself have issued a controller
        // request. Do not repeat TryFinish while that request is completing.
        if services.script_or_controller_busy() {
            return false;
        }

        self.complete(services);
        true
    }

    /// RunTurnActionsFunctions overrides the current action before dispatch.
    /// ActionFinished itself has no exec-mask or TryFinish/controller wait.
    pub(super) fn finish_outcome(&mut self, scheduled_actor: usize, services: &mut impl Services) {
        if self.ticket.is_none() {
            self.begin(scheduled_actor, Kind::ForcedFinished);
        }
        let ticket = self.ticket.as_mut().unwrap();
        assert_eq!(ticket.scheduled_actor, scheduled_actor);
        ticket.terminal = Some(Terminal::Outcome);
        ticket.stage = Stage::Ready;
        self.complete(services);
    }

    fn complete(&mut self, services: &mut impl Services) {
        let ticket = self.ticket.unwrap();
        let terminal = ticket.terminal.expect("selected action terminal");
        #[cfg(target_os = "none")]
        {
            let _ = services.action_finished(ticket.native_attacker, terminal);
            self.completed = ticket.serial;
            self.ticket = None;
            return;
        }
        #[cfg(not(target_os = "none"))]
        {
            let Value::Object(mut receipt) = services.action_finished(ticket.native_attacker, terminal)
            else {
                panic!("ActionFinished service receipt must be an object");
            };
            // Metadata comes from this selected ticket and cannot be replaced by
            // a service snapshot (which may contain identically named fields).
            receipt.insert("serial".into(), ticket.serial.into());
            receipt.insert("scheduled_actor".into(), ticket.scheduled_actor.into());
            receipt.insert("native_attacker".into(), ticket.native_attacker.into());
            receipt.insert("kind".into(), format!("{:?}", ticket.kind).into());
            receipt.insert("terminal".into(), format!("{terminal:?}").into());
            self.completed = ticket.serial;
            self.last = Some(Value::Object(receipt));
            self.ticket = None;
        }
    }

    pub(super) fn native_attacker(&self)->usize {self.native_attacker}

    pub(super) fn completed(&self) -> u64 {
        self.completed
    }

    pub(super) fn pending(&self) -> Option<Ticket> {
        self.ticket
    }

    pub(super) fn projection(&self) -> Value {
        let pending = self.ticket.map(|ticket| {
            json!({
                "serial":ticket.serial,"scheduled_actor":ticket.scheduled_actor,
                "native_attacker":ticket.native_attacker,"kind":format!("{:?}",ticket.kind),
                "terminal":ticket.terminal.map(|terminal|format!("{terminal:?}")),
                "stage":format!("{:?}",ticket.stage)
            })
        });
        json!({"pending":pending,"completed":self.completed,"last":self.last})
    }
}

#[cfg(test)]
#[path = "action_finished_tests.rs"]
mod tests;
