//! ITEMEFFECT_MOVE_END rescans native IDs from zero after every item script.
//! It uses BS_SCRIPTING, preserving the move attacker/target and history owner.
use super::{battler_at, Activation, DoubleBattle, LiveDoubleStrike, Timing};
use crate::{double_battle::DoubleStrikePhase, game::BattleLearnPage};
use dotzuki_renderer::input::InputState;

impl DoubleBattle {
    /// The switch-in command set Current=NONE, but SpecialStatus still
    /// belongs to the selected action until ActionFinished. King's Rock
    /// draws before checking NONE's (empty) affected-move flags.
    pub(in super::super) fn prepare_replacement_attacker_item(&mut self) -> Option<Activation> {
        assert!(self.current_move.is_none());
        let actor = self.native_action_attacker();
        let target = usize::from(self.native_global_target);
        let (side, slot) = battler_at(actor);
        let bank = self.script_registers.special[target];
        if self.script_registers.damage == 0 || self.script_registers.result & 0x29 != 0 {
            return None;
        }
        let holder = self.battler(side, slot);
        let behavior = holder.mon.held_behavior();
        if behavior == Some("KINGS_ROCK") {
            if bank.physical_damage != 0 || bank.special_damage != 0 {
                self.rng.next(100);
            }
            return None;
        }
        if behavior != Some("SHELL_BELL")
            || matches!(bank.first_damage, 0 | u16::MAX)
            || actor == target
            || holder.mon.hp == 0
            || holder.mon.hp == holder.mon.max_hp
        {
            return None;
        }
        let start = holder.mon.hp;
        let end = start
            .saturating_add((bank.first_damage / 8).max(1))
            .min(holder.mon.max_hp);
        let item = holder.mon.held_item.clone().unwrap();
        let caption = format!(
            "{}'s SHELL BELL\nrestored its HP a little!",
            self.prefixed_battler_name(side, slot)
        );
        self.script_registers.special[target].first_damage = 0;
        self.native_passive_hp_packet(-i32::from((bank.first_damage / 8).max(1)));
        Some(Activation {
            actor,
            item,
            caption,
            write_status: false,
            update_icon: false,
            old_icon: None,
            finish_move: false,
            timing: Timing::MoveEnd,
            payload: super::Payload::Heal {
                start,
                target: end,
                flavor: None,
            },
            consume: false,
            bar: None,
            phase: super::flow::Phase::StartAnimation,
        })
    }

    pub(in super::super) fn replacement_attacker_item_immediate(&mut self) {
        if let Some(effect) = self.prepare_replacement_attacker_item() {
            self.apply_held_item_immediate(effect);
        }
    }

    pub(in super::super) fn moveend_item_caption(&self) -> Option<String> {
        self.live_strike
            .as_ref()
            .filter(|p| p.position == 0 && p.phase == DoubleStrikePhase::MoveEndItems)
            .and_then(|p| p.held_item.as_ref())
            .map(|e| e.caption.clone())
    }
    pub(in super::super) fn moveend_items_needed(&mut self) -> bool {
        self.prepare_moveend_items();
        (0..4).any(|id| {
            let (side, slot) = battler_at(id);
            self.plan_held_restore(side, slot, Timing::MoveEnd)
                .is_some()
        })
    }
    pub(in super::super) fn next_moveend_held_restore(&mut self) -> Option<Activation> {
        (0..4).find_map(|id| {
            let (side, slot) = battler_at(id);
            // Unlike ITEMEFFECT_NORMAL, the original has no HP/absent gate.
            self.prepare_held_restore_at(side, slot, Timing::MoveEnd)
        })
    }

    pub(in super::super) fn moveend_held_restore_immediate(&mut self) {
        self.prepare_moveend_items();
        while let Some(effect) = self.next_moveend_held_restore() {
            self.apply_held_item_immediate(effect);
        }
        self.mark_native_items_complete();
    }

    /// Used by non-damaging scripts whose original moveend is reached after
    /// their final caption/controller. The remaining history pass stays live.
    pub(in super::super) fn start_moveend_held_restore(&mut self) -> bool {
        if !self.moveend_items_needed() {
            return false;
        }
        assert!(
            self.live_strike.is_none(),
            "moveend retains its parent until the live hit returns"
        );
        let position = self.messages.len();
        // Keep the last caption while the next controller is being admitted.
        self.messages
            .push(self.messages.last().cloned().unwrap_or_default());
        let printer = BattleLearnPage::new_script_wait(
            "",
            0,
            crate::game::text_speed_per_char(self.text_speed) as usize,
        );
        let mut page = LiveDoubleStrike::new_page(position, printer, None);
        page.phase = DoubleStrikePhase::MoveEndReturn;
        self.live_strike = Some(page);
        true
    }

    /// A damaging move already owns a live page. Its item subroutine runs in
    /// that page, before Shell Bell/King's Rock and without dropping the hit.
    pub(in super::super) fn tick_moveend_items(
        &mut self,
        page: &mut LiveDoubleStrike,
        input: &InputState,
    ) -> bool {
        self.prepare_moveend_items();
        if page.held_item.is_some() {
            if self.tick_held_item(page, input) {
                page.held_item = None;
            }
            return false;
        }
        if let Some(effect) = self.next_moveend_held_restore() {
            if effect.update_icon {
                page.icon_holds[effect.actor] = Some(effect.old_icon);
            }
            page.anim = None;
            page.held_item = Some(effect);
        } else {
            self.mark_native_items_complete();
            return true;
        }
        false
    }
}
