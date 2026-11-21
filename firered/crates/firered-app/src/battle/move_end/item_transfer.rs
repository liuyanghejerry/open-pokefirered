//! Held-item transfer has separate party/controller and live-battler writes.
//! Knock Off only clears the latter; its physical-party bit lasts all battle.
use super::{Battle, Step};
use firered_data::battle::TrickItemCheck;

#[derive(Debug, Default)]
pub(in crate::battle) struct ItemState {
    pub(in crate::battle) changed: [Option<String>; 2],
    knocked_off: [u8; 2],
    // The active-first compatibility party normally syncs from the live Mon.
    // Keep the original party item when Knock Off deliberately does not emit
    // SetMonData. A subsequent real item-data packet replaces this value.
    retained: [[Option<String>; 6]; 2],
}

#[derive(Clone, Debug)]
pub(in crate::battle) enum ItemCommand {
    Data([Option<String>; 2]),
    Animation { player: bool, label: &'static str },
    Text { id: u16, pages: Vec<String> },
}

impl Battle {
    fn single_item_slot(&self, id: usize) -> usize {
        if id == 0 {
            self.origin[0]
        } else {
            usize::from(self.enemy_slot)
        }
    }

    pub(in crate::battle) fn single_item_knocked_off(&self, id: usize) -> bool {
        self.single_items.knocked_off[id] & (1 << self.single_item_slot(id)) != 0
    }

    fn single_item_transfer_allowed(&self, player: bool, trick: bool) -> bool {
        let flags = self.native_sendout_flags;
        if !self.trick_allowed || flags & (1 << 19) != 0 {
            return false;
        }
        let special = flags & ((1 << 1) | (1 << 8) | (1 << 11)) != 0
            || self.trainer_id.as_deref() == Some("SECRET_BASE");
        special
            || player
                && !self.single_item_knocked_off(0)
                && (!trick || !self.single_item_knocked_off(1))
    }

    pub(in crate::battle) fn commit_single_changed_items(&mut self) {
        for id in 0..2 {
            if let Some(item) = self.single_items.changed[id].take() {
                let mon = if id == 0 {
                    &mut self.player
                } else {
                    &mut self.enemy
                };
                mon.held_item = Some(item);
            }
        }
    }

    pub(in crate::battle) fn write_single_item_packet(&mut self, id: usize, item: Option<String>) {
        if self.single_item_knocked_off(id) {
            let slot = self.single_item_slot(id);
            self.single_items.retained[id][slot] = item.clone();
        }
        if id == 0 {
            self.party[0].held_item = item;
        }
    }

    pub(in crate::battle) fn single_party_item(&self, id: usize) -> Option<String> {
        if self.single_item_knocked_off(id) {
            self.single_items.retained[id][self.single_item_slot(id)].clone()
        } else if let Some(item) = &self.single_items.changed[id] {
            Some(item.clone())
        } else {
            (if id == 0 { &self.player } else { &self.enemy })
                .held_item
                .clone()
        }
    }

    pub(in crate::battle) fn clear_single_knocked_item_on_entry(&mut self, id: usize) {
        if self.single_item_knocked_off(id) {
            let mon = if id == 0 {
                &mut self.player
            } else {
                &mut self.enemy
            };
            mon.held_item = None;
        }
    }

    fn single_item_name(&self, item: &str) -> String {
        self.studio_items
            .as_deref()
            .unwrap_or(firered_data::ItemDb::shared())
            .display_name(item)
    }

    fn single_item_actor_names(&self, player: bool) -> (String, String) {
        let own = self.player.display_name().to_string();
        let foe = self.foe_name();
        if player {
            (own, foe)
        } else {
            (foe, own)
        }
    }

    fn single_item_data(&mut self, player: bool, incoming: Option<String>, steps: &mut Vec<Step>) {
        let actor = usize::from(!player);
        self.single_items.changed[actor] = incoming.clone();
        let mut items = [self.player.held_item.clone(), self.enemy.held_item.clone()];
        items[actor] = incoming;
        if self.live_strike_execution {
            steps.push(Step::SingleItemData(items));
        } else {
            for (id, item) in items.into_iter().enumerate() {
                self.write_single_item_packet(id, item);
            }
        }
    }

    fn single_item_text(&self, id: u16, pages: Vec<String>, steps: &mut Vec<Step>) {
        if self.live_strike_execution {
            steps.push(Step::SingleItemText { id, pages });
        } else {
            steps.extend(pages.into_iter().map(Step::ShowText));
        }
    }

    fn single_item_animation(&self, player: bool, label: &'static str, steps: &mut Vec<Step>) {
        if self.live_strike_execution {
            steps.push(Step::SingleItemAnimation { player, label });
        }
    }

    fn single_sticky_hold(&self, player: bool, move_name: &str, steps: &mut Vec<Step>) {
        let (_, target) = self.single_item_actor_names(player);
        steps.push(Step::ShowTextPage(
            format!("{target}'s STICKY HOLD"),
            format!("made {} ineffective!", super::move_label(move_name)),
        ));
    }

    pub(in crate::battle) fn single_try_trick(
        &mut self,
        player: bool,
        move_name: String,
        steps: &mut Vec<Step>,
    ) {
        let (actor, target) = if player {
            (&self.player, &self.enemy)
        } else {
            (&self.enemy, &self.player)
        };
        let result = if self.single_item_transfer_allowed(player, true) {
            firered_data::battle::trick_item_check(actor, target)
        } else {
            TrickItemCheck::Failed
        };
        match result {
            TrickItemCheck::Failed => {
                self.native_single_move_flag(0x20);
                steps.push(Step::ShowText("But it failed!".into()));
                return;
            }
            TrickItemCheck::StickyHold => {
                self.single_sticky_hold(player, &move_name, steps);
                return;
            }
            TrickItemCheck::Allowed => {}
        }
        let (actor, target) = if player {
            (&mut self.player, &mut self.enemy)
        } else {
            (&mut self.enemy, &mut self.player)
        };
        let given = actor.held_item.take();
        let taken = std::mem::replace(&mut target.held_item, given.clone());
        self.player_choiced = None;
        self.enemy_choiced = None;
        self.single_item_data(player, taken.clone(), steps);
        if self.live_strike_execution {
            steps.push(Step::CallerAnimation {
                player,
                target: usize::from(player),
                move_name,
            });
        } else {
            steps.push(Step::Attack {
                attacker_is_player: player,
                move_name,
                damage: 0,
                eff_x10: 10,
                missed: false,
                dyn_power: None,
            });
        }
        let (actor, target) = self.single_item_actor_names(player);
        self.single_item_text(
            175,
            vec![format!("{actor} switched\nitems with its opponent!")],
            steps,
        );
        let mut pages = Vec::new();
        if let Some(item) = &taken {
            pages.push(format!(
                "{actor} obtained\n{}.",
                self.single_item_name(item)
            ));
        }
        if let Some(item) = &given {
            pages.push(format!(
                "{target} obtained\n{}.",
                self.single_item_name(item)
            ));
        }
        let id = if taken.is_some() && given.is_some() {
            360
        } else if taken.is_some() {
            358
        } else {
            359
        };
        self.single_item_text(id, pages, steps);
    }

    pub(in crate::battle) fn single_steal_item(
        &mut self,
        player: bool,
        move_name: &str,
        steps: &mut Vec<Step>,
    ) {
        if !self.single_item_transfer_allowed(player, false) {
            return;
        }
        let (actor, target) = if player {
            (&self.player, &self.enemy)
        } else {
            (&self.enemy, &self.player)
        };
        // Unlike Trick, Sticky Hold is checked before the attacker's item
        // and before mail/Enigma restrictions in MOVE_EFFECT_STEAL_ITEM.
        if target.held_item.is_some() && target.ability.as_deref() == Some("STICKY_HOLD") {
            self.single_sticky_hold(player, move_name, steps);
            return;
        }
        let Some(item) = target.held_item.clone() else {
            return;
        };
        if actor.held_item.is_some()
            || target.held_behavior() == Some("ENIGMA_BERRY")
            || target
                .held_behavior()
                .is_some_and(|name| firered_data::mail::index_of(name).is_some())
        {
            return;
        }
        if player {
            self.enemy.held_item = None;
            self.enemy_choiced = None;
        } else {
            self.player.held_item = None;
            self.player_choiced = None;
        }
        self.single_item_data(player, Some(item.clone()), steps);
        self.single_item_animation(player, "General_ItemSteal", steps);
        let (actor, target) = self.single_item_actor_names(player);
        self.single_item_text(
            142,
            vec![format!(
                "{actor} stole\n{target}'s {}!",
                self.single_item_name(&item)
            )],
            steps,
        );
    }

    pub(in crate::battle) fn single_knock_off(
        &mut self,
        player: bool,
        move_name: &str,
        steps: &mut Vec<Step>,
    ) {
        let id = usize::from(player);
        let target = if player { &self.enemy } else { &self.player };
        let Some(item) = target.held_item.clone() else {
            return;
        };
        if target.ability.as_deref() == Some("STICKY_HOLD") {
            self.single_sticky_hold(player, move_name, steps);
            return;
        }
        let slot = self.single_item_slot(id);
        self.single_items.retained[id][slot] = Some(item.clone());
        self.single_items.knocked_off[id] |= 1 << slot;
        if player {
            self.enemy.held_item = None;
            self.enemy_choiced = None;
        } else {
            self.player.held_item = None;
            self.player_choiced = None;
        }
        self.single_item_animation(player, "General_ItemKnockoff", steps);
        let (actor, target) = self.single_item_actor_names(player);
        self.single_item_text(
            183,
            vec![format!(
                "{actor} knocked off\n{target}'s {}!",
                self.single_item_name(&item)
            )],
            steps,
        );
    }
}
