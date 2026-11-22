//! Item effects write the live battlers and their physical party slots at different commands.
use super::super::{side_index, Action, DoubleBattle, MoveData, MoveEffect, Side};
use firered_data::battle::{steal_item_check, TrickItemCheck};

impl DoubleBattle {
    fn item_party_slot(&self, side: Side, slot: usize) -> usize {
        match side {
            Side::Player => self.slot_party_index[slot],
            Side::Enemy => usize::from(self.enemy_party_slots[slot]),
        }
    }

    pub(in crate::double_battle) fn item_knocked_off(&self, side: Side, slot: usize) -> bool {
        self.held_items.knocked_off[side_index(side)] & (1 << self.item_party_slot(side, slot)) != 0
    }

    pub(in crate::double_battle) fn item_transfer_allowed(&self, action: &Action) -> bool {
        self.trick_allowed
            && (self.trainer_id.as_deref() == Some("SECRET_BASE")
                || action.side == Side::Player && !self.item_knocked_off(action.side, action.slot))
    }

    pub(in crate::double_battle) fn write_transfer_items(
        &mut self,
        action: &Action,
        side: Side,
        slot: usize,
    ) {
        for (side, slot) in [(action.side, action.slot), (side, slot)] {
            self.battler_mut(side, slot).knocked_item = None;
            if side == Side::Player {
                self.player_party[self.slot_party_index[slot]].held_item =
                    self.player[slot].party_item().cloned();
            }
        }
    }

    pub(in crate::double_battle) fn transfer_hit_item(
        &mut self,
        action: &Action,
        side: Side,
        slot: usize,
        mv: &MoveData,
        effect: MoveEffect,
    ) {
        let actor = self.battler(action.side, action.slot);
        let target = self.battler(side, slot);
        let Some(item) = target.mon.held_item.clone() else {
            return;
        };
        if effect == MoveEffect::Thief && !self.item_transfer_allowed(action) {
            return;
        }
        let result = if effect == MoveEffect::Thief {
            steal_item_check(&actor.mon, &target.mon)
        } else if target.mon.ability.as_deref() == Some("STICKY_HOLD") {
            TrickItemCheck::StickyHold
        } else {
            TrickItemCheck::Allowed
        };
        let target_name = self.prefixed_battler_name(side, slot);
        match result {
            TrickItemCheck::Failed => return,
            TrickItemCheck::StickyHold => {
                self.messages.push(format!(
                    "{target_name}'s STICKY HOLD\nmade {} ineffective!",
                    self.move_label(&mv.name)
                ));
                return;
            }
            TrickItemCheck::Allowed => {}
        }
        let actor_name = self.prefixed_battler_name(action.side, action.slot);
        let item_name = self
            .studio_items
            .as_deref()
            .unwrap_or(firered_data::ItemDb::shared())
            .display_name(&item);
        let target = self.battler_mut(side, slot);
        target.mon.held_item = None;
        target.choiced = None;
        if effect == MoveEffect::Thief {
            self.battler_mut(action.side, action.slot).changed_item = Some(item);
            self.write_transfer_items(action, side, slot);
            self.messages
                .push(format!("{actor_name} stole\n{target_name}'s {item_name}!"));
        } else {
            target.knocked_item = Some(item);
            self.held_items.knocked_off[side_index(side)] |= 1 << self.item_party_slot(side, slot);
            self.messages.push(format!(
                "{actor_name} knocked off\n{target_name}'s {item_name}!"
            ));
        }
    }
}
