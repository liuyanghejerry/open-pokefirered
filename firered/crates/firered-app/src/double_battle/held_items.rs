//! Restoration rules for switch-in, NORMAL(moveTurn=TRUE), and MOVE_END items.
//! The rule commits battle-bank changes; the live script owns controller
//! data, animation, caption, status icon and only then item removal.
use super::{battler_at, battler_index, DoubleBattle, DoubleStrikePhase, LiveDoubleStrike, Side};
use crate::game::BattleLearnPage;
use firered_data::StatusCondition;

mod flow;
mod move_end;
mod transfer;
mod normal;
use normal::Payload;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Timing {
    SwitchIn,
    Normal,
    MoveEnd,
}

struct Restoration {
    stages: Option<firered_data::battle::StatStages>,
    major: bool,
    confusion: bool,
    love: bool,
    was_asleep: bool,
}

#[derive(Default)]
pub(super) struct Runtime {
    prize_doubled: bool,
    knocked_off: [u8; 2],
}

pub(super) struct Activation {
    actor: usize,
    item: String,
    caption: String,
    write_status: bool,
    update_icon: bool,
    old_icon: Option<StatusCondition>,
    pub(super) finish_move: bool,
    timing: Timing,
    payload: Payload,
    consume: bool,
    bar: Option<crate::hp_bar::HpBar>,
    phase: flow::Phase,
}

impl DoubleBattle {
    pub(super) fn entry_prize_multiplier(&self) -> u32 {
        if self.held_items.prize_doubled {
            2
        } else {
            1
        }
    }

    /// The original has no side test and never clears this latch after an
    /// item is lost or exchanged. A benched holder has not activated it.
    pub(super) fn switch_in_held_item(&mut self, side: Side, slot: usize) {
        if self.battler(side, slot).mon.held_behavior() == Some("AMULET_COIN") {
            self.held_items.prize_doubled = true;
        }
        if let Some(effect) = self.prepare_held_restore(side, slot, true) {
            self.dispatch_held_item(effect);
        }
    }

    /// HandleFaintedMonActions case 6 calls NORMAL with battlerId=0 and
    /// moveTurn=TRUE. It is not the four-battler MOVE_END scan, nor ITEMS1;
    /// HP/PP/flavor/pinch berries and Leftovers must not run at this boundary.
    pub(super) fn poll_after_entry_item(&mut self) -> bool {
        let Some(effect) = self.prepare_held_restore(Side::Player, 0, false) else {
            return true;
        };
        let live = self.live_action_callbacks;
        self.dispatch_held_item(effect);
        !live
    }

    fn prepare_held_restore(
        &mut self,
        side: Side,
        slot: usize,
        switch_in: bool,
    ) -> Option<Activation> {
        self.prepare_held_restore_at(
            side,
            slot,
            if switch_in {
                Timing::SwitchIn
            } else {
                Timing::Normal
            },
        )
    }

    fn prepare_held_restore_at(
        &mut self,
        side: Side,
        slot: usize,
        timing: Timing,
    ) -> Option<Activation> {
        let (effect, restore) = self.plan_held_restore(side, slot, timing)?;
        let b = self.battler_mut(side, slot);
        if let Some(stages) = restore.stages {
            b.stages = stages;
        }
        if restore.major {
            if restore.was_asleep {
                b.nightmare = false;
            }
            b.status = StatusCondition::None;
            b.toxic = 0;
        }
        if restore.confusion {
            b.confusion = 0;
            if matches!(b.status, StatusCondition::Confusion(_)) {
                b.status = StatusCondition::None;
            }
        }
        if restore.love {
            b.infatuated = false;
            b.infatuated_by = None;
        }
        Some(effect)
    }

    fn plan_held_restore(
        &self,
        side: Side,
        slot: usize,
        timing: Timing,
    ) -> Option<(Activation, Restoration)> {
        let switch_in = timing == Timing::SwitchIn;
        let b = self.battler(side, slot);
        if timing == Timing::Normal && b.mon.hp == 0 {
            return None;
        }
        let item = b.mon.held_item.clone()?;
        let behavior = b.mon.held_behavior().unwrap_or(&item);
        let status = b.status;
        let confusion = b.confusion != 0 || matches!(status, StatusCondition::Confusion(_));
        let major = !status.is_none() && !matches!(status, StatusCondition::Confusion(_));
        let mut stages = b.stages;
        let lowered = stages.restore_lowered();
        let (restore_stats, cure_major, cure_confusion, cure_love, update_icon, text) =
            match behavior {
                "WHITE_HERB" if lowered => (
                    true,
                    false,
                    false,
                    false,
                    false,
                    "restored its status!".to_owned(),
                ),
                _ if switch_in => return None,
                "CHERI_BERRY" if matches!(status, StatusCondition::Paralysis) => {
                    (false, true, false, false, true, "cured paralysis!".into())
                }
                "CHESTO_BERRY" if matches!(status, StatusCondition::Sleep(_)) => (
                    false,
                    true,
                    false,
                    false,
                    true,
                    "woke it from its sleep!".into(),
                ),
                "PECHA_BERRY" if matches!(status, StatusCondition::Poison) || b.toxic != 0 => {
                    (false, true, false, false, true, "cured poison!".into())
                }
                "RAWST_BERRY" if matches!(status, StatusCondition::Burn) => {
                    (false, true, false, false, true, "healed its burn!".into())
                }
                "ASPEAR_BERRY" if matches!(status, StatusCondition::Freeze) => {
                    (false, true, false, false, true, "defrosted it!".into())
                }
                "PERSIM_BERRY" if confusion => (
                    false,
                    false,
                    true,
                    false,
                    false,
                    "snapped it out of confusion!".into(),
                ),
                "MENTAL_HERB" if b.infatuated => (
                    false,
                    false,
                    false,
                    true,
                    true,
                    "cured its love problem!".into(),
                ),
                "LUM_BERRY" if major || confusion => {
                    let text = if major && confusion && timing != Timing::MoveEnd {
                        "normalized its status!".into()
                    } else {
                        let condition = if confusion {
                            "confusion"
                        } else {
                            match status {
                                StatusCondition::Sleep(_) => "sleep",
                                StatusCondition::Poison => "poison",
                                StatusCondition::Paralysis => "paralysis",
                                StatusCondition::Burn => "burn",
                                StatusCondition::Freeze => "ice",
                                _ => unreachable!(),
                            }
                        };
                        format!("cured its {condition} problem!")
                    };
                    (false, true, true, false, true, text)
                }
                _ => return None,
            };
        let old_icon = super::box_status(b);
        let item_name = b.mon.held_display_name(
            self.studio_items
                .as_deref()
                .unwrap_or(firered_data::ItemDb::shared()),
        );
        let caption = format!(
            "{}'s {item_name}\n{text}",
            self.prefixed_battler_name(side, slot)
        );
        Some((
            Activation {
                actor: battler_index(side, slot),
                item,
                caption,
                // MOVE_END emits status data even for confusion or attraction.
                // White Herb returns before that shared controller command.
                write_status: cure_major || timing == Timing::MoveEnd && !restore_stats,
                update_icon,
                old_icon,
                finish_move: false,
                timing,
                payload: Payload::Restore,
                consume: true,
                bar: None,
                phase: flow::Phase::Data,
            },
            Restoration {
                stages: restore_stats.then_some(stages),
                major: cure_major,
                confusion: cure_confusion,
                love: cure_love,
                was_asleep: matches!(status, StatusCondition::Sleep(_)),
            },
        ))
    }

    pub(super) fn dispatch_held_item(&mut self, effect: Activation) {
        // Both ON_SWITCH_IN/RESTORE_STATS and NORMAL install this register.
        if effect.timing != Timing::MoveEnd {
            self.native_action_item_actor(effect.actor);
        }
        if self.live_action_callbacks {
            assert!(
                self.live_strike.is_none(),
                "held-item script needs its parent callback"
            );
            if effect.timing != Timing::MoveEnd {
                self.release_fainted_replacement();
            }
            let position = self.messages.len();
            self.messages.push(String::new());
            let printer = BattleLearnPage::new_script_wait(
                "",
                0,
                crate::game::text_speed_per_char(self.text_speed) as usize,
            );
            let mut page = LiveDoubleStrike::new_page(position, printer, None);
            page.phase = DoubleStrikePhase::HeldItem;
            if effect.update_icon {
                page.icon_holds[effect.actor] = Some(effect.old_icon);
            }
            page.held_item = Some(effect);
            self.live_strike = Some(page);
        } else {
            self.apply_held_item_immediate(effect);
        }
    }

    pub(super) fn write_status_data(&mut self, actor: usize) {
        let (side, slot) = battler_at(actor);
        let status = self.battler(side, slot).status;
        self.battler_mut(side, slot).mon.status = Some(status);
        if side == Side::Player {
            self.player_party[self.slot_party_index[slot]].status = Some(status);
        }
    }

    fn remove_held_item(&mut self, effect: &Activation) {
        let (side, slot) = battler_at(effect.actor);
        let b = self.battler_mut(side, slot);
        assert_eq!(b.mon.held_item.as_deref(), Some(effect.item.as_str()));
        b.last_consumed = b.mon.held_item.take();
    }

    fn write_held_item(&mut self, actor: usize) {
        let (side, slot) = battler_at(actor);
        if side == Side::Player {
            self.player_party[self.slot_party_index[slot]].held_item =
                self.player[slot].mon.held_item.clone();
        }
    }

    fn apply_held_item_immediate(&mut self, effect: Activation) {
        self.commit_held_pp(&effect);
        if effect.write_status {
            self.write_status_data(effect.actor);
        }
        self.commit_held_stat(&effect);
        self.messages.push(effect.caption.clone());
        self.commit_held_hp(&effect);
        if let Some(text) = self.held_flavor_caption(&effect) {
            self.messages.push(text);
            if self.commit_held_confusion(&effect) {
                self.messages.push(self.held_confusion_caption(&effect));
            }
        }
        if effect.consume {
            self.remove_held_item(&effect);
            self.write_held_item(effect.actor);
        }
    }

}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod normal_tests;
