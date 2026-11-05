//! switchineffects returns to ActionSwitch, Roar or HandleFaintedMon.
//! A Spikes KO abandons each normal tail for EXP -> moveend -> replacement.
use super::{battler_at, battler_index, Command, DoubleBattle, LiveDoubleStrike, Reason, Side};
use crate::{double_battle::DoubleStrikePhase, game::BattleLearnPage};
use dotzuki_renderer::input::InputState;
use firered_data::Pokedex;

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Parent {
    Switch,
    ForcedMove,
    BatonPass,
    Fainted,
}

pub(super) struct Script {
    pub(super) parent: Parent,
    pub(super) stage: Stage,
    caption: Option<BattleLearnPage>,
    pub(super) spikes_faints: u32,
    entrant: usize,
}

impl Script {
    fn new(parent: Parent, entrant: usize, stage: Stage) -> Self {
        Self {
            parent,
            stage,
            caption: None,
            spikes_faints: 0,
            entrant,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stage {
    Pursuit,
    Replacing,
    Entry,
    FaintedEntry,
    SpikesExp(usize),
    Tail(Tail),
    Mandatory(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Tail {
    fainted: Option<usize>,
    phase: Phase,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Immunity,
    Items,
    AttackerItem,
    AttackerItemWait,
    AttackerInvisible,
    AttackerVisible,
    TargetVisible,
    History,
    Mirror,
    Return,
}

impl DoubleBattle {
    pub(in crate::double_battle) fn has_replacement_return(&self) -> bool {
        self.replacement.return_script.is_some()
    }
    pub(super) fn begin_action_switch_return(&mut self, id: usize) {
        assert!(self.replacement.return_script.is_none());
        self.replacement.return_script = Some(Script::new(Parent::Switch, id, Stage::Pursuit));
    }

    pub(in crate::double_battle) fn begin_forced_replacement_return(&mut self, id: usize) {
        assert!(self.replacement.return_script.is_none());
        self.replacement.return_script =
            Some(Script::new(Parent::ForcedMove, id, Stage::Replacing));
    }

    pub(super) fn begin_baton_pass_return(&mut self, id: usize) {
        assert!(self.replacement.return_script.is_none());
        self.replacement.return_script = Some(Script::new(Parent::BatonPass, id, Stage::Replacing));
    }

    pub(super) fn begin_fainted_replacement_return(&mut self) {
        if let Some(script) = &mut self.replacement.return_script {
            assert!(matches!(script.stage, Stage::Mandatory(_)));
            script.stage = Stage::Replacing;
        } else {
            self.begin_native_replacement_script();
            self.replacement.return_script = Some(Script::new(
                Parent::Fainted,
                usize::from(self.native_global_target),
                Stage::Replacing,
            ));
        }
    }

    pub(super) fn switch_replacement_return(
        &mut self,
        reason: Reason,
        side: Side,
        slot: usize,
        fainted: bool,
    ) {
        let Some(switch) = &mut self.replacement.return_script else {
            return;
        };
        assert_eq!(switch.stage, Stage::Replacing);
        switch.stage = if fainted {
            switch.spikes_faints += 1;
            Stage::SpikesExp(battler_index(side, slot))
        } else if reason == Reason::Fainted {
            Stage::FaintedEntry
        } else {
            Stage::Entry
        };
    }

    /// Keep the completed printer, including its scroll/window state, while
    /// an entry child returns. Starting the next command must not retype it.
    pub(in crate::double_battle) fn retain_replacement_caption(
        &mut self,
        printer: BattleLearnPage,
    ) {
        if let Some(switch) = &mut self.replacement.return_script {
            switch.caption = Some(printer);
        }
    }

    /// Called only after text/EXP/entry controllers have returned. Keeping
    /// the action's ticket in Script prevents TryFinish from jumping ahead.
    pub(in crate::double_battle) fn resume_replacement_script(&mut self, dex: &Pokedex) -> bool {
        let Some(stage) = self.replacement.return_script.as_ref().map(|s| s.stage) else {
            return false;
        };
        if !self.replacement.connected {
            return false;
        }
        if self.live_strike.is_some()
            || self.learn_page.is_some()
            || self.move_learn.is_some()
            || self.level_box.is_some()
        {
            return true;
        }
        match stage {
            Stage::Entry | Stage::SpikesExp(_) => {
                let fainted = if let Stage::SpikesExp(id) = stage {
                    Some(id)
                } else {
                    None
                };
                if fainted.is_some()
                    || matches!(self.replacement.return_script.as_ref().unwrap().parent, Parent::ForcedMove | Parent::BatonPass)
                {
                    self.prepare_replacement_moveend();
                }
                let switch = self.replacement.return_script.as_mut().unwrap();
                switch.stage = Stage::Tail(Tail {
                    fainted,
                    phase: Phase::Immunity,
                });
                let printer = switch
                    .caption
                    .take()
                    .unwrap_or_else(|| BattleLearnPage::new_script_wait("", 0, 1));
                let position = self.messages.len();
                self.messages.push(printer.lines().join("\n"));
                let mut page = LiveDoubleStrike::new_page(position, printer, None);
                page.phase = DoubleStrikePhase::ImmunityScan;
                self.live_strike = Some(page);
            }
            Stage::Mandatory(id) => {
                if self.forced_replacement_slot.is_some() {
                    return true;
                }
                // This is the script's BS_FAINTED, not the later TryFinish
                // scan: it must not overwrite gBattlerTarget while scanning.
                for slot in 0..2 {
                    self.store_battler(slot);
                }
                self.check_teams_lost();
                if self.outcome.is_none() && self.request_required_replacement(dex, id) {
                    return true;
                }
                self.finish_replacement_script();
                return false;
            }
            Stage::FaintedEntry => {
                // FaintedMonSendOutNew's doubles branch ends directly. It
                // never resumes the abandoned normal case-4/case-15 tail.
                self.finish_replacement_script();
                return false;
            }
            Stage::Pursuit | Stage::Replacing | Stage::Tail(_) => {}
        }
        true
    }

    fn finish_replacement_script(&mut self) {
        let script = self.replacement.return_script.take().unwrap();
        self.release_fainted_replacement();
        match script.parent {
            Parent::Switch => {
                self.replacement.ordinary = None;
                self.end_native_switch();
            }
            Parent::ForcedMove | Parent::BatonPass if script.spikes_faints == 0 => self.finish_native_move(),
            Parent::ForcedMove | Parent::BatonPass => self.end_native_switch(),
            Parent::Fainted => self.end_native_replacement_child(),
        }
    }

    pub(in crate::double_battle) fn replacement_tail_live(&self) -> bool {
        self.replacement
            .return_script
            .as_ref()
            .is_some_and(|s| matches!(s.stage, Stage::Tail(_)))
    }

    fn save_replacement_tail(&mut self, tail: Tail) {
        self.replacement.return_script.as_mut().unwrap().stage = Stage::Tail(tail);
    }

    pub(in crate::double_battle) fn tick_replacement_tail(
        &mut self,
        page: &mut LiveDoubleStrike,
        input: &InputState,
    ) -> bool {
        if self
            .replacement
            .active
            .as_ref()
            .is_some_and(|r| r.scene.owner.state.exec_mask != 0)
        {
            return false;
        }
        let Stage::Tail(mut tail) = self.replacement.return_script.as_ref().unwrap().stage else {
            unreachable!()
        };
        loop {
            match tail.phase {
                Phase::Immunity => {
                    if !self.tick_immunity_scan(page, input) {
                        return false;
                    }
                    if tail.fainted.is_none()
                        && self.replacement.return_script.as_ref().unwrap().parent == Parent::Switch
                    {
                        tail.phase = Phase::Mirror;
                        self.save_replacement_tail(tail);
                        return false;
                    }
                    // switchindataupdate set Current=NONE. Its zero power,
                    // contact and spread flags disable the hit-only cases.
                    // SpecialStatus damage still belongs to the prior action,
                    // so the item case below must consult the real banks.
                    assert!(self.current_move.is_none());
                    tail.phase = Phase::Items;
                    page.phase = DoubleStrikePhase::MoveEndItems;
                }
                Phase::Items => {
                    self.save_replacement_tail(tail);
                    if !self.tick_moveend_items(page, input) {
                        return false;
                    }
                    tail.phase = Phase::AttackerItem;
                }
                Phase::AttackerItem => {
                    if let Some(effect) = self.prepare_replacement_attacker_item() {
                        page.held_item = Some(effect);
                        tail.phase = Phase::AttackerItemWait;
                        self.save_replacement_tail(tail);
                        return false;
                    }
                    tail.phase = Phase::AttackerInvisible;
                }
                Phase::AttackerItemWait => {
                    if !self.tick_held_item(page, input) {
                        return false;
                    }
                    page.held_item = None;
                    tail.phase = Phase::AttackerInvisible;
                }
                Phase::AttackerInvisible => {
                    let actor = self.native_action_attacker();
                    let (side, slot) = battler_at(actor);
                    tail.phase = Phase::AttackerVisible;
                    if !self.anim_on && self.battler(side, slot).semi_move().is_some() {
                        self.emit_replacement(Command::Visible(actor as u8, false));
                        self.save_replacement_tail(tail);
                        return false;
                    }
                }
                Phase::AttackerVisible => {
                    let actor = self.native_action_attacker();
                    let (side, slot) = battler_at(actor);
                    tail.phase = Phase::TargetVisible;
                    if self.script_registers.result & 0x29 != 0
                        || self.battler(side, slot).semi_move().is_none()
                    {
                        self.emit_replacement(Command::Visible(actor as u8, true));
                        self.script_registers.special[actor].restored_sprite = true;
                        self.save_replacement_tail(tail);
                        return false;
                    }
                }
                Phase::TargetVisible => {
                    let target = usize::from(self.native_global_target);
                    let (side, slot) = battler_at(target);
                    tail.phase = Phase::History;
                    if !self.script_registers.special[target].restored_sprite
                        && self.battler(side, slot).semi_move().is_none()
                    {
                        self.emit_replacement(Command::Visible(target as u8, true));
                        self.save_replacement_tail(tail);
                        return false;
                    }
                }
                Phase::History => {
                    self.commit_native_move_pass();
                    tail.phase = Phase::Return;
                    self.save_replacement_tail(tail);
                    return false;
                }
                Phase::Mirror => {
                    self.switch_mirror_moveend();
                    tail.phase = Phase::Return;
                    self.save_replacement_tail(tail);
                    return false;
                }
                Phase::Return => {
                    if let Some(id) = tail.fainted {
                        self.replacement.return_script.as_mut().unwrap().stage =
                            Stage::Mandatory(id);
                    } else {
                        self.finish_replacement_script();
                    }
                    return true;
                }
            }
        }
    }

    /// Eager rule callers use the same scans/history in transcript order.
    /// Game always uses the controller/EXP barriers above.
    pub(in crate::double_battle) fn switch_spikes_faint_begin(
        &mut self,
        dex: &Pokedex,
        side: Side,
        slot: usize,
    ) -> bool {
        if self.native_move_end.is_none() {
            return false;
        }
        self.native_move_fainted(side, slot);
        self.clear_fainted_battler(dex, side, slot);
        true
    }

    pub(in crate::double_battle) fn switch_spikes_moveend_immediate(&mut self) {
        if self.replacement.connected || self.native_move_end.is_none() {
            return;
        }
        if let Some(script) = &mut self.replacement.return_script {
            script.spikes_faints += 1;
        }
        self.replacement_abandons_move_for_end2();
        self.prepare_replacement_moveend();
        self.immunity_scan_immediate();
        self.moveend_held_restore_immediate();
        self.replacement_attacker_item_immediate();
        self.commit_native_move_pass();
    }

    pub(crate) fn action_switch_debug(&self) -> Option<serde_json::Value> {
        self.replacement
            .return_script
            .as_ref()
            .filter(|s| s.parent == Parent::Switch)?;
        self.replacement_return_debug()
    }

    pub(crate) fn replacement_return_debug(&self) -> Option<serde_json::Value> {
        self.replacement.return_script.as_ref().map(|s| serde_json::json!({
            "parent":format!("{:?}",s.parent),"switcher":s.entrant, "stage":format!("{:?}",s.stage),
            "spikes_faints":s.spikes_faints, "attacker":self.native_action_attacker(),
            "target":self.native_global_target, "current":self.current_move, "chosen":self.current_chosen_move,
            "experience":{"events":self.learn_events.len(),"printer":self.learn_page.is_some(),
                "stats":self.level_box.is_some(),"learning":self.move_learn.is_some()},
        }))
    }
}
