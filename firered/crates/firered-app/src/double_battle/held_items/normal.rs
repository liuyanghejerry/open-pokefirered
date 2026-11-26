//! ITEMEFFECT_NORMAL: plan the script, then commit at its controller commands.
use super::{battler_at, battler_index, flow, Activation, DoubleBattle, Side, Timing};
use crate::double_battle::stage_of;
use firered_data::battle::{flavor_berry_flavor, flavor_relation, pinch_stat_berry, StatKind};

#[derive(Clone, Copy)]
pub(super) enum Payload {
    Restore,
    Heal {
        start: u16,
        target: u16,
        flavor: Option<u8>,
    },
    Pp {
        slot: usize,
        value: u8,
    },
    Stat {
        kind: StatKind,
        stages: i8,
        argument: u16,
    },
    Focus,
}

impl DoubleBattle {
    pub(in super::super) fn prepare_normal_item(
        &mut self,
        side: Side,
        slot: usize,
        move_turn: bool,
    ) -> Option<Activation> {
        if let Some(effect) = self.prepare_held_restore(side, slot, false) {
            return Some(effect);
        }
        let b = self.battler(side, slot);
        if move_turn || b.mon.hp == 0 {
            return None;
        }
        let item = b.mon.held_item.clone()?;
        let name = b.mon.held_behavior().unwrap_or(&item);
        let item_db = self
            .studio_items
            .as_deref()
            .unwrap_or(firered_data::ItemDb::shared());
        let item_name = b.mon.held_display_name(item_db);
        let enigma_param = b.mon.held_enigma_param();
        let holder = self.prefixed_battler_name(side, slot);
        let (hp, max) = (b.mon.hp, b.mon.max_hp);
        let flavor = flavor_berry_flavor(name);
        let mut consume = true;
        let (payload, caption) = if name == "LEFTOVERS" && hp < max {
            consume = false;
            (
                Payload::Heal {
                    start: hp,
                    target: hp.saturating_add((max / 16).max(1)).min(max),
                    flavor: None,
                },
                format!("{holder}'s {item_name}\nrestored its HP a little!"),
            )
        } else if hp <= max / 2
            && (matches!(name, "ORAN_BERRY" | "SITRUS_BERRY" | "BERRY_JUICE") || flavor.is_some())
        {
            let amount = match name {
                "ORAN_BERRY" => u16::from(enigma_param.unwrap_or(10)),
                "SITRUS_BERRY" => 30,
                "BERRY_JUICE" => 20,
                _ => (max / 8).max(1),
            };
            let dislike = flavor.filter(|&f| flavor_relation(b.mon.nature, f) < 0);
            (
                Payload::Heal {
                    start: hp,
                    target: hp.saturating_add(amount).min(max),
                    flavor: dislike,
                },
                format!("{holder}'s {item_name}\nrestored health!"),
            )
        } else if name == "LEPPA_BERRY" {
            // The original scans the party, even while the battler is Transformed
            // or has a temporary Mimic slot. Battle PP is a separate write.
            let moves = b.persistent_moves();
            let (index, (move_name, _)) = moves.iter().enumerate().find(|(_, (name, pp))| {
                !matches!(name.as_str(), "NONE" | "MOVE_NONE" | "") && *pp == 0
            })?;
            let mv = self.catalog.move_(move_name)?;
            let max_pp =
                u16::from(mv.pp) * (5 + u16::from(b.healthbox_mon().pp_ups[index].min(3))) / 5;
            let restore_cap = u16::from(enigma_param.unwrap_or(10));
            (
                Payload::Pp {
                    slot: index,
                    value: max_pp.min(restore_cap) as u8,
                },
                format!(
                    "{holder}'s {item_name}\nrestored {}'s PP!",
                    self.move_label(move_name)
                ),
            )
        } else if hp <= max / 4 {
            let kinds = [
                StatKind::Attack,
                StatKind::Defense,
                StatKind::Speed,
                StatKind::SpAtk,
                StatKind::SpDef,
            ];
            if name == "LANSAT_BERRY" && !b.focus_energy {
                self.battler_mut(side, slot).focus_energy = true;
                (
                    Payload::Focus,
                    format!("{holder} used\n{item_name} to hustle!"),
                )
            } else {
                let stages = b.stages;
                let (kind, amount) =
                    if name == "STARF_BERRY" && kinds.iter().any(|&k| stage_of(&stages, k) < 6) {
                        let kind = loop {
                            let k = kinds[self.rng.next(5) as usize];
                            if stage_of(&stages, k) < 6 {
                                break k;
                            }
                        };
                        (kind, 2)
                    } else {
                        (
                            pinch_stat_berry(name).filter(|&k| stage_of(&stages, k) < 6)?,
                            1,
                        )
                    };
                let index = kinds.iter().position(|&k| k == kind).unwrap() as u16;
                let stat = ["ATTACK", "DEFENSE", "SPEED", "SP. ATK", "SP. DEF"][index as usize];
                (
                    Payload::Stat {
                        kind,
                        stages: amount,
                        argument: if amount == 2 { 39 + index } else { 15 + index },
                    },
                    format!(
                        "Using {item_name}, the {stat}\nof {holder} {}rose!",
                        if amount == 2 { "sharply " } else { "" }
                    ),
                )
            }
        } else {
            return None;
        };
        // ItemBattleEffects updates permanent live PP before its queued party
        // controller executes; the copied move remains untouched otherwise.
        if let Payload::Pp { slot: index, value } = payload {
            let b = self.battler_mut(side, slot);
            if !b.transformed
                && b.pre_transform.is_none()
                && b.mon.moves.get(index).map(|m| &m.0) == b.party_moves.get(index).map(|m| &m.0)
            {
                b.mon.moves[index].1 = value;
            }
        }
        Some(Activation {
            actor: battler_index(side, slot),
            item,
            caption,
            write_status: false,
            update_icon: false,
            old_icon: None,
            finish_move: false,
            timing: Timing::Normal,
            payload,
            consume,
            bar: None,
            phase: flow::Phase::Data,
        })
    }

    pub(super) fn commit_held_pp(&mut self, effect: &Activation) {
        let Payload::Pp { slot: index, value } = effect.payload else {
            return;
        };
        let (side, slot) = battler_at(effect.actor);
        self.battler_mut(side, slot).party_moves[index].1 = value;
        if side == Side::Player {
            self.player_party[self.slot_party_index[slot]].moves[index].1 = value;
        }
    }

    pub(super) fn commit_held_hp(&mut self, effect: &Activation) {
        let Payload::Heal { start, target, .. } = effect.payload else {
            return;
        };
        let (side, slot) = battler_at(effect.actor);
        assert_eq!(
            self.battler(side, slot).mon.hp,
            start,
            "held HP controller owns its endpoint"
        );
        self.battler_mut(side, slot).mon.hp = target;
        self.native_passive_hp_packet(i32::from(start) - i32::from(target));
        self.present_commit_party_hp(side, slot);
        self.refresh_replacement_healthbox(effect.actor);
    }

    pub(super) fn commit_held_stat(&mut self, effect: &Activation) {
        if let Payload::Stat { kind, stages, .. } = effect.payload {
            let (side, slot) = battler_at(effect.actor);
            self.battler_mut(side, slot).stages.modify(kind, stages);
        }
    }

    pub(super) fn held_flavor_caption(&self, effect: &Activation) -> Option<String> {
        let Payload::Heal {
            flavor: Some(flavor),
            ..
        } = effect.payload
        else {
            return None;
        };
        let (side, slot) = battler_at(effect.actor);
        let holder = self.prefixed_battler_name(side, slot);
        let item = self
            .studio_items
            .as_deref()
            .unwrap_or(firered_data::ItemDb::shared())
            .display_name(&effect.item);
        Some(format!(
            "For {holder},\n{item} was too {}!",
            ["spicy", "dry", "sweet", "bitter", "sour"][flavor as usize]
        ))
    }

    pub(super) fn commit_held_confusion(&mut self, effect: &Activation) -> bool {
        let (side, slot) = battler_at(effect.actor);
        let b = self.battler(side, slot);
        if b.mon.hp == 0
            || b.confusion != 0
            || matches!(b.status, firered_data::StatusCondition::Confusion(_))
            || b.mon.ability.as_deref() == Some("OWN_TEMPO")
        {
            return false;
        }
        let turns = self.rng.next(4) as u8 + 2;
        self.battler_mut(side, slot).confusion = turns;
        true
    }

    pub(super) fn held_confusion_caption(&self, effect: &Activation) -> String {
        let (side, slot) = battler_at(effect.actor);
        format!(
            "{} became\nconfused!",
            self.prefixed_battler_name(side, slot)
        )
    }
}
