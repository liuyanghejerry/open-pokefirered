//! Trainer items for double battles.

use super::*;

impl DoubleBattle {

    // ── AI ───────────────────────────────────────────────────────────────

    /// Scored move choice (CHECK_BAD_MOVE tier): damaging moves score
    /// `power × effectiveness` with a STAB bonus; status moves score a
    /// flat bonus when the target isn't already statused; a small jitter
    /// breaks ties like the decomp's random adjustment.
    ///
    /// In doubles the ROM picks the battler every AI check reads against
    /// with `Random() & BIT_FLANK` (BattleAI_SetupAIData,
    /// battle_ai_script_commands.c:316-323 — a coin flip between the two
    /// foes, flipped once more when that one is absent), and the same
    /// battler is emitted as the action's target
    /// (battle_controller_opponent.c:1377-1382). The scoring below runs
    /// against it, not against both foes.
    /// `AI_TrySwitchOrUseItem`'s item half for one doubles battler
    /// (battle_ai_switch_items.c:358-400 over `ShouldUseItem`): the decision
    /// runs at action selection, the effect + page at the action's
    /// turn-order slot. The ROM runs the same function for each active
    /// battler — doubles changes *which* mons are on the field, not the item
    /// rules (the tray is the trainer's, the triggers read the battler). `ShouldUseItem` over this engine's battler
    /// state, with the ROM's per-battler frame (its own HP/status, the side's
    /// MIST timer, the whole party as `validMons`).
    /// The foe's `B_ACTION_USE_ITEM` pending action: the item itself is
    /// applied when its turn comes (see `apply_enemy_item`).
    pub(super) fn item_action(
        &self,
        slot: usize,
        name: String,
        _kind: crate::battle::AiItemType,
        flags: u8,
    ) -> Action {
        Action {
            side: Side::Enemy,
            slot,
            move_name: name.clone(),
            target: slot,
            target_side: Side::Enemy,
            is_switch: false,
            is_item: true,
            item: Some((name, flags)),
        }
    }

    pub(super) fn pick_enemy_item(&mut self, slot: usize) -> Option<(usize, crate::battle::AiItemType, u8)> {
        let dex = self.catalog.clone();
        self.pick_enemy_item_with_catalog(&dex, slot)
    }

    pub(super) fn pick_enemy_item_with_catalog(&mut self, dex:&Pokedex, slot: usize) -> Option<(usize, crate::battle::AiItemType, u8)> {
        if self.enemy[slot].forced_action().is_some() {return None;}
        if !self.enemy[slot].alive() {
            return None;
        }
        let valid_mons = self.enemy.iter().filter(|b| b.alive()).count()
            + self.enemy_bench.iter().filter(|m| m.hp > 0).count();
        let ctx = crate::battle::AiItemContext {
            mon: &self.enemy[slot].mon,
            status: self.enemy[slot].status,
            confusion: self.enemy[slot].confusion,
            valid_mons,
            first_turn: self.turn == 0,
            mist: self.mist[side_index(Side::Enemy)],
            slots: &self.trainer_items,
        };
        let (index, kind) = crate::battle::should_use_item_for(dex,&ctx)?;
        let name = self.trainer_items.name(index)?.to_string();
        let flags = match kind {
            crate::battle::AiItemType::CureCondition => {
                crate::battle::ai_battler_cure_flags_for(dex,&name, self.enemy[slot].status, self.enemy[slot].confusion)
            }
            crate::battle::AiItemType::XStat => crate::battle::ai_x_stat_flags_for(dex,&name),
            _ => 0,
        };
        Some((index, kind, flags))
    }

    /// Apply a decided item to the battler and push the ROM's page
    /// (`BattleScript_AIUse*`, data/battle_scripts_2.s:134-169): it runs when
    /// the action comes round, `HandleAction_UseItem` → `useitemonopponent`.
    pub(super) fn apply_enemy_item(&mut self, slot: usize, name: &str, kind: crate::battle::AiItemType, flags: u8) {
        let dex = self.catalog.clone();
        self.apply_enemy_item_with_catalog(&dex, slot, name, kind, flags)
    }

    pub(super) fn apply_enemy_item_with_catalog(&mut self, dex: &Pokedex, slot: usize, name: &str, kind: crate::battle::AiItemType, flags: u8) {
        use crate::battle::AiItemType;
        match kind {
            AiItemType::FullRestore | AiItemType::HealHp | AiItemType::CureCondition => {
                let mon = self.enemy[slot].mon.clone();
                let status = self.enemy[slot].status.clone();
                let Some(after) = crate::battle::apply_ai_medicine_with_catalog(dex, name, &mon, status, &mut self.enemy[slot].confusion) else {
                    return;
                };
                self.enemy[slot].mon = after;
                self.enemy[slot].status =
                    self.enemy[slot].mon.status.unwrap_or(StatusCondition::None);
                if self.enemy[slot].status.is_none() {
                    self.enemy[slot].toxic = 0;
                    self.enemy[slot].nightmare = false;
                }
                let live = self.enemy[slot].mon.moves.clone();
                crate::battle::sync_battle_pp_for_moves(&mut self.enemy[slot].mon,&live,Some(&self.studio_moves));
            }
            AiItemType::XStat => {
                if name == "DIRE_HIT" {
                    self.enemy[slot].focus_energy = true;
                } else if let Some(stat) = crate::bag_use::x_stat_kind_with_effect(name,dex.item_effect(name)) {
                    self.enemy[slot].stages.modify(stat, 1);
                }
            }
            // ITEM3_GUARD_SPEC rides the side's MIST timer,
            // gSideTimers[side].mistTimer = 5.
            AiItemType::GuardSpec => self.mist[side_index(Side::Enemy)] = 5,
            AiItemType::NotRecognizable => return,
        }
        let display = dex.items().display_name(name);
        let mon_name = self.enemy[slot].mon.display_name().to_string();
        // SE_USE_ITEM — the scripts' own `playse`.
        self.pending_sfx
            .push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_USE_ITEM));
        self.messages.push(format!("{} used {}!", self.trainer_name, display));
        let (l1, l2) = crate::battle::ai_item_effect_page(&mon_name, &display, kind, flags);
        self.messages.push(l1);
        self.messages.push(l2);
    }
}
