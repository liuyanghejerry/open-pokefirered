//! Scheduled actions outlive their MoveEnd history command and any nested
//! movie/text/faint/party callbacks. This owner advances exactly once after
//! the appropriate original end/end2/finishaction route has returned.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Terminal {
    End,
    End2,
    TryFinish,
    FinishAction,
    CancelPartner,
    NothingIsFainted,
    Outcome,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Script,
    WaitControllers,
    TryFinish,
}

#[derive(Clone, Copy, Debug)]
struct Ticket {
    serial: u64,
    scheduled: usize,
    attacker: usize,
    terminal: Terminal,
    stage: Stage,
    scanned_faints: bool,
    replacements_started: bool,
}

#[derive(Default)]
pub(super) struct Owner {
    ticket: Option<Ticket>,
    next_serial: u64,
    completed: u64,
    native_attacker: usize,
    round: Option<u32>,
    selected_absent: [bool; 4],
    became_absent: [bool; 4],
    cancel_partner: [bool; 4],
    pursuit_consumed: [bool; 4],
    last: Option<serde_json::Value>,
}

impl DoubleBattle {
    pub(super) fn native_action_attacker(&self) -> usize {
        self.action_finished.native_attacker
    }

    /// The original BattleStruct absence mask is a selection-time snapshot,
    /// independent of a later faint's HP and the live absence mask.
    pub(super) fn native_selected_absent(&self, actor: usize) -> bool {
        self.action_finished.round.is_some() && self.action_finished.selected_absent[actor]
    }

    pub(super) fn native_action_round(&mut self) {
        if self.action_finished.round == Some(self.turn) {
            return;
        }
        assert!(self.action_finished.ticket.is_none());
        self.action_finished.round = Some(self.turn);
        self.action_finished.selected_absent = std::array::from_fn(|id| {
            let (side, slot) = battler_at(id);
            !self.battler(side, slot).alive()
        });
        self.action_finished.became_absent = [false; 4];
        self.action_finished.cancel_partner = [false; 4];
        self.action_finished.pursuit_consumed = [false; 4];
    }

    pub(super) fn native_action_begin(&mut self, action: &Action) {
        assert!(self.action_finished.ticket.is_none());
        let scheduled = battler_index(action.side, action.slot);
        self.action_finished.next_serial += 1;
        let terminal = if self.action_finished.cancel_partner[scheduled] {
            Terminal::CancelPartner
        } else if self.action_finished.pursuit_consumed[scheduled] {
            Terminal::TryFinish
        } else if self.action_finished.selected_absent[scheduled] {
            Terminal::NothingIsFainted
        } else if action.is_switch {
            Terminal::End2
        } else {
            Terminal::End
        };
        // NothingIsFainted and CANCEL_PARTNER dispatch directly, without
        // HandleAction_UseMove's assignment to gBattlerAttacker. A bank
        // whose selected mon was replaced must retain the actual register
        // left by the preceding script, rather than naming its new mon.
        if !matches!(
            terminal,
            Terminal::NothingIsFainted | Terminal::CancelPartner | Terminal::TryFinish
        ) {
            self.action_finished.native_attacker = scheduled;
        }
        self.action_finished.ticket = Some(Ticket {
            serial: self.action_finished.next_serial,
            scheduled,
            attacker: self.action_finished.native_attacker,
            terminal,
            stage: Stage::Script,
            scanned_faints: false,
            replacements_started: false,
        });
    }

    pub(super) fn native_action_actor(&mut self, action: &Action) {
        let attacker = battler_index(action.side, action.slot);
        self.native_action_item_actor(attacker);
    }

    pub(super) fn native_action_item_actor(&mut self, attacker: usize) {
        self.action_finished.native_attacker = attacker;
        if let Some(ticket) = &mut self.action_finished.ticket {
            ticket.attacker = attacker;
        }
    }

    pub(super) fn native_action_absent(&self, action: &Action) -> Option<Terminal> {
        let id = battler_index(action.side, action.slot);
        if self.action_finished.cancel_partner[id] {
            Some(Terminal::CancelPartner)
        } else if self.action_finished.pursuit_consumed[id] {
            Some(Terminal::TryFinish)
        } else if self.action_finished.selected_absent[id] {
            Some(Terminal::NothingIsFainted)
        } else if self.action_finished.became_absent[id]
            || !self.battler(action.side, action.slot).alive()
        {
            // HandleAction_UseMove's later absent check dispatches FINISHED,
            // unlike a NothingIsFainted choice made during selection.
            Some(Terminal::FinishAction)
        } else {
            None
        }
    }

    pub(super) fn native_action_fainted(&mut self, side: Side, slot: usize) {
        if self.action_finished.round.is_some() {
            self.action_finished.became_absent[battler_index(side, slot)] = true;
        }
    }

    pub(super) fn consume_pursuit_action(&mut self, side: Side, slot: usize) {
        self.action_finished.pursuit_consumed[battler_index(side, slot)] = true;
        self.turn_actions.replace(4, battler_index(side, slot), crate::battle::turn_actions::Action::TryFinish);
    }

    pub(super) fn native_action_replaced(&mut self, side: Side, slot: usize) {
        if self.action_finished.round.is_some() {
            // Cmd_switchineffects changes the bank's frozen action to
            // B_ACTION_CANCEL_PARTNER. This is an alias of FINISHED and
            // does not first install the scheduled bank as native attacker.
            self.action_finished.cancel_partner[battler_index(side, slot)] = true;
            self.turn_actions.replace(4, battler_index(side, slot), crate::battle::turn_actions::Action::Finished);
        }
    }

    pub(super) fn native_action_script_end(&mut self, terminal: Terminal) {
        if let Some(ticket) = &mut self.action_finished.ticket {
            ticket.terminal = terminal;
            ticket.stage = Stage::WaitControllers;
        }
    }

    /// Cmd_end/end2 has returned to its parent before GiveExp starts. The
    /// already registered faint may have queued that callback while the
    /// move tail was still alive; entering it is not permission to replace.
    pub(super) fn native_action_enter_try_finish(&mut self, dex: &Pokedex) {
        let Some(ticket) = self.action_finished.ticket else {
            return;
        };
        if ticket.stage == Stage::Script
            || !matches!(ticket.terminal, Terminal::End | Terminal::End2 | Terminal::TryFinish)
            || self.live_strike.is_some()
            || self.flute_script.is_some()
            || self.focus_page.is_some()
        {
            return;
        }
        self.action_finished.ticket.as_mut().unwrap().stage = Stage::TryFinish;
        if !ticket.scanned_faints {
            self.action_finished.ticket.as_mut().unwrap().scanned_faints = true;
            self.faint_pass(dex);
        }
    }

    /// A pending ticket must finish before the next selected action or the
    /// residual pass. Legacy eager presentation is a planned transcript;
    /// real callback mode waits for its actual controllers and text owners.
    pub(super) fn native_action_poll(&mut self, dex: &Pokedex) -> bool {
        let Some(ticket) = self.action_finished.ticket else {
            return true;
        };
        if ticket.stage == Stage::Script {
            return false;
        }
        // A live move script and its own controller remain distinct from
        // the EXP/learn controllers that TryFinish itself dispatched.
        if self.live_strike.is_some()
            || self.flute_script.is_some()
            || self.focus_page.is_some()
            || self.live_action_callbacks && !self.messages.is_empty()
        {
            return false;
        }
        self.native_action_enter_try_finish(dex);
        if self.live_strike.is_some()
            || self.flute_script.is_some()
            || self.focus_page.is_some()
            || self.learn_page.is_some()
            || self.move_learn.is_some()
            || self.level_box.is_some()
            || self.learn_events.iter().any(|(_, event)| {
                matches!(
                    event,
                    LearnEvent::Ask { .. }
                        | LearnEvent::Exp { .. }
                        | LearnEvent::Box { .. }
                        | LearnEvent::Award { .. }
                )
            })
            || self.live_action_callbacks && !self.messages.is_empty()
        {
            return false;
        }
        if self.outcome.is_some() {
            self.action_finished.ticket.as_mut().unwrap().terminal = Terminal::Outcome;
        }
        let terminal = self.action_finished.ticket.unwrap().terminal;
        if matches!(terminal, Terminal::End | Terminal::End2 | Terminal::TryFinish) {
            // Both Cmd_end and Cmd_end2 dispatch TRY_FINISH. The normal
            // switch script ends with end2, so entry damage and required
            // replacement must return before its ActionFinished cleanup.
            if self.move_learn.is_some()
                || self.learn_page.is_some()
                || self.learn_events.iter().any(|(_, event)| {
                    matches!(
                        event,
                        LearnEvent::Ask { .. }
                            | LearnEvent::Exp { .. }
                            | LearnEvent::Box { .. }
                            | LearnEvent::Award { .. }
                    )
                })
                || self.live_action_callbacks && !self.messages.is_empty()
            {
                return false;
            }
            // HandleFaintedMonActions completes GiveExp (including every
            // level/lesson callback) before its state-4 replacement script.
            // In eager mode replace_fainted installs immediately, so calling
            // it during the first faint scan would cross that real barrier.
            if !self.action_finished.ticket.unwrap().replacements_started {
                self.action_finished
                    .ticket
                    .as_mut()
                    .unwrap()
                    .replacements_started = true;
                if self.outcome.is_none() {
                    self.replace_fainted(dex);
                }
            }
            if self.learn_events.iter().any(|(_, event)| {
                matches!(
                    event,
                    LearnEvent::Ask { .. }
                        | LearnEvent::Exp { .. }
                        | LearnEvent::Box { .. }
                        | LearnEvent::Award { .. }
                )
            }) || self.live_action_callbacks && !self.messages.is_empty()
            {
                return false;
            }
            if self.pending_replacements.iter().any(|pending| *pending) {
                self.advance_required_replacements(dex);
                if self.forced_replacement_slot.is_some()
                    || self.pending_replacements.iter().any(|pending| *pending)
                    || self.live_action_callbacks && !self.messages.is_empty()
                {
                    return false;
                }
            }
            // HandleFaintedMonActions case 6: all EXP and replacement
            // callbacks return before Intimidate, then Trace, can be scanned.
            if !self.poll_deferred_entry_effects() { return false; }
        }
        let ticket = self.action_finished.ticket.take().unwrap();
        let (side, slot) = battler_at(ticket.attacker);
        #[cfg(not(target_os = "none"))]
        let before_move = self.battler(side, slot).last_hit_move.clone();
        #[cfg(not(target_os = "none"))]
        let before_type = self.battler(side, slot).last_hit_type;
        #[cfg(not(target_os = "none"))]
        let before_source = self.battler(side, slot).last_hit_by;
        if ticket.terminal != Terminal::NothingIsFainted {
            self.clear_native_action_registers();
            self.clear_entry_action_flags();
            self.lightning_rod_redirected = [false; 4];
            self.current_move = None;
            let actor = self.battler_mut(side, slot);
            actor.last_hit_move = None;
            actor.last_hit_type = None;
            // gLastHitBy, ProtectStruct damage/source histories, STATUS2
            // charging/destiny-bond and per-turn flags are not this mask.
        }
        self.current_move_obeyed = false;
        self.script_registers.printed = false;
        self.script_registers.obeyed = false;
        self.native_switch_hitmarker &= !firered_data::opponent_switch::native::HITMARKER_CHARGING;
        self.rampage_pp_allowed = false;
        self.action_finished.completed += 1;
        #[cfg(not(target_os = "none"))]
        {
            self.action_finished.last = Some(serde_json::json!({
                "serial":ticket.serial,"scheduled_actor":ticket.scheduled,
                "native_attacker":ticket.attacker,"terminal":format!("{:?}",ticket.terminal),
                "scanned_faints":ticket.scanned_faints,
                "replacements_started":ticket.replacements_started,
                "last_landed_before":before_move,"last_hit_type_before":before_type,
                "last_hit_by_before":before_source.map(|(side,slot)|battler_index(side,slot)),
                "last_landed_after":self.battler(side,slot).last_hit_move,
                "last_hit_type_after":self.battler(side,slot).last_hit_type,
                "last_hit_by_after":self.battler(side,slot).last_hit_by.map(|(side,slot)|battler_index(side,slot)),
                "current_move_after":self.current_move,"chosen_after":self.current_chosen_move,
                "physical_slot_after":self.current_move_slot.map(|(side,slot,cell)|(battler_index(side,slot),cell))
            }));
        }
        true
    }

    pub(super) fn native_action_round_end(&mut self) {
        assert!(self.action_finished.ticket.is_none());
        self.action_finished.round = None;
    }

    pub(crate) fn action_finished_projection(&self) -> serde_json::Value {
        let ticket = self.action_finished.ticket.map(|ticket| {
            serde_json::json!({
                "serial":ticket.serial,"scheduled_actor":ticket.scheduled,
                "native_attacker":ticket.attacker,"terminal":format!("{:?}",ticket.terminal),
                "stage":format!("{:?}",ticket.stage),"scanned_faints":ticket.scanned_faints,
                "replacements_started":ticket.replacements_started
            })
        });
        serde_json::json!({"pending":ticket,"completed":self.action_finished.completed,
            "current_move":self.current_move,"chosen_move":self.current_chosen_move,
            "physical_slot":self.current_move_slot.map(|(side,slot,cell)|(battler_index(side,slot),cell)),
            "last":self.action_finished.last,"selected_absent":self.action_finished.selected_absent,
            "became_absent":self.action_finished.became_absent,
            "cancel_partner":self.action_finished.cancel_partner,
            "pursuit_consumed":self.action_finished.pursuit_consumed,
            "scope":"Scheduled completion, existing incoming-history/current/obeyed/LR channels; complete raw battle-script register bank/stack remains unrepresented."})
    }

    /// Read the live banks without advancing scripts or constructing the
    /// editor's full snapshot. Both hosts publish this with each debug frame.
    pub(crate) fn action_finished_battlers_projection(&self) -> serde_json::Value {
        serde_json::json!((0..4).map(|position| {
            let (side, slot) = battler_at(position);
            let live = self.battler(side, slot);
            serde_json::json!({
                "position":position,"species":live.mon.species,
                "hp":live.mon.hp,"max_hp":live.mon.max_hp,
                "type_ids":live.mon.type_ids,"speed":live.mon.speed,
                "speed_stage":live.stages.speed,
                "last_landed":live.last_hit_move,"last_hit_by_type":live.last_hit_type,
                "last_chosen":live.last_move,"last_resulting":live.last_resulting_move,
                "last_printed":live.last_printed_move,
                "last_hit_by":live.last_hit_by.map(|(side,slot)|battler_index(side,slot)),
                "multiple_turns":live.multiple_turns
            })
        }).collect::<Vec<_>>())
    }
}
