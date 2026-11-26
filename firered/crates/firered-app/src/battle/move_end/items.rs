//! ITEMEFFECT_MOVE_END. This scan is distinct from NORMAL and ON_SWITCH_IN:
//! no HP/absent gate, no healing/PP/pinch berries, and no attacker assignment.
use super::{Battle, StatusCondition};

#[derive(Debug)]
pub(in crate::battle) struct Activation {
    pub(in crate::battle) id: u8,
    pub(in crate::battle) item: String,
    pub(in crate::battle) string_id: u16,
    pub(in crate::battle) caption: String,
    pub(in crate::battle) write_status: bool,
    pub(in crate::battle) update_icon: bool,
    pub(in crate::battle) old_icon: Option<StatusCondition>,
    pub(in crate::battle) pause: u8,
    pub(in crate::battle) payload: Payload,
}

#[derive(Clone, Copy, Debug)]
pub(in crate::battle) enum Payload {
    Restore,
    Heal { damage: i32 },
}

enum Change {
    Major,
    Confusion,
    Love,
    All,
    Stats,
}

impl Battle {
    pub(in crate::battle) fn next_single_held_restore(&mut self) -> Option<Activation> {
        (0..2).find_map(|id| self.single_held_restore(id))
    }

    fn single_held_restore(&mut self, id: u8) -> Option<Activation> {
        let player = id == 0;
        let mon = if player { &self.player } else { &self.enemy };
        let item = mon.held_item.clone()?;
        let behavior = mon.held_behavior().unwrap_or(&item);
        let (status, toxic, confusion, love, mut restored) = if player {
            (
                self.player_status,
                self.player_toxic_turns,
                self.player_confusion,
                self.player_love,
                self.player_stages,
            )
        } else {
            (
                self.enemy_status,
                self.enemy_toxic_turns,
                self.enemy_confusion,
                self.enemy_love,
                self.enemy_stages,
            )
        };
        let confused = confusion != 0 || matches!(status, StatusCondition::Confusion(n) if n != 0);
        let asleep = matches!(status, StatusCondition::Sleep(n) if n != 0);
        let major = matches!(
            status,
            StatusCondition::Paralysis
                | StatusCondition::Poison
                | StatusCondition::Burn
                | StatusCondition::Freeze
        ) || asleep
            || toxic != 0;
        let (change, string_id, text, icon) = match behavior {
            "CHERI_BERRY" if status == StatusCondition::Paralysis => {
                (Change::Major, 291, "cured paralysis!".into(), true)
            }
            "PECHA_BERRY" if status == StatusCondition::Poison || toxic != 0 => {
                (Change::Major, 292, "cured poison!".into(), true)
            }
            "RAWST_BERRY" if status == StatusCondition::Burn => {
                (Change::Major, 293, "healed its burn!".into(), true)
            }
            "ASPEAR_BERRY" if status == StatusCondition::Freeze => {
                (Change::Major, 294, "defrosted it!".into(), true)
            }
            "CHESTO_BERRY" if asleep => {
                (Change::Major, 295, "woke it from its sleep!".into(), true)
            }
            "PERSIM_BERRY" if confused => (
                Change::Confusion,
                296,
                "snapped it out of confusion!".into(),
                false,
            ),
            "MENTAL_HERB" if love != 0 => {
                (Change::Love, 297, "cured its love problem!".into(), true)
            }
            "LUM_BERRY" if major || confused => {
                // MOVE_END has no NORMAL's combined-status message. The
                // last native buffer write (confusion) wins when both exist.
                let condition = if confused {
                    "confusion"
                } else {
                    match status {
                        StatusCondition::Sleep(_) => "sleep",
                        StatusCondition::Paralysis => "paralysis",
                        StatusCondition::Burn => "burn",
                        StatusCondition::Freeze => "ice",
                        _ => "poison",
                    }
                };
                (
                    Change::All,
                    297,
                    format!("cured its {condition} problem!"),
                    true,
                )
            }
            "WHITE_HERB" if restored.restore_lowered() => {
                (Change::Stats, 300, "restored its status!".into(), false)
            }
            _ => return None,
        };
        let name = if player {
            self.player.display_name().to_string()
        } else {
            self.foe_name()
        };
        let display = mon.held_display_name(
            self.studio_items
                .as_deref()
                .unwrap_or(firered_data::ItemDb::shared()),
        );
        let effect = Activation {
            id,
            item,
            string_id,
            caption: format!("{name}'s {display}\n{text}"),
            write_status: !matches!(change, Change::Stats),
            update_icon: icon,
            old_icon: icon.then_some(status),
            pause: 32,
            payload: Payload::Restore,
        };
        let (mon, major_status, toxic, confusion, love, nightmare, stages) = if player {
            (
                &mut self.player,
                &mut self.player_status,
                &mut self.player_toxic_turns,
                &mut self.player_confusion,
                &mut self.player_love,
                &mut self.player_nightmare,
                &mut self.player_stages,
            )
        } else {
            (
                &mut self.enemy,
                &mut self.enemy_status,
                &mut self.enemy_toxic_turns,
                &mut self.enemy_confusion,
                &mut self.enemy_love,
                &mut self.enemy_nightmare,
                &mut self.enemy_stages,
            )
        };
        if matches!(change, Change::Major | Change::All) {
            *major_status = StatusCondition::None;
            *toxic = 0;
            if asleep {
                *nightmare = false;
            }
        }
        if matches!(change, Change::Confusion | Change::All) {
            *confusion = 0;
            if matches!(*major_status, StatusCondition::Confusion(_)) {
                *major_status = StatusCondition::None;
            }
        }
        if matches!(change, Change::Love) {
            *love = 0;
        }
        if matches!(change, Change::Stats) {
            *stages = restored;
        }
        mon.status = (!major_status.is_none()).then_some(*major_status);
        Some(effect)
    }

    pub(in crate::battle) fn remove_single_held_restore(&mut self, id: u8) {
        if id == 0 {
            self.player_last_consumed = self.player.held_item.take();
        } else {
            self.enemy_last_consumed = self.enemy.held_item.take();
        }
    }
}
