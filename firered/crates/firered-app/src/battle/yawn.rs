//! End-turn drowsiness expires into its own sleep script, without replaying
//! SetMoveEffect or the initial move's substitute/Safeguard checks.
use super::{status_effect::Change, Battle, StatusCondition, Step};

impl Battle {
    pub(super) fn ent_yawn(&mut self, player: bool, steps: &mut Vec<Step>) {
        let uproar = self.player_uproar != 0 || self.enemy_uproar != 0;
        let (ticks, mon, old) = if player {
            (&mut self.player_yawn, &self.player, self.player_status)
        } else {
            (&mut self.enemy_yawn, &self.enemy, self.enemy_status)
        };
        if !firered_data::battle::yawn::expires(
            ticks,
            match old {
                StatusCondition::Sleep(turns) => turns & 7 != 0,
                StatusCondition::Poison
                | StatusCondition::Burn
                | StatusCondition::Freeze
                | StatusCondition::Paralysis => true,
                _ => false,
            },
            mon.ability.as_deref(),
            uproar,
        ) {
            return;
        }
        self.cancel_multi_turn(player);
        let status = StatusCondition::Sleep(firered_data::roll_sleep_duration(self.rng.next(4)));
        let caption = format!(
            "{}\nfell asleep!",
            if player {
                self.player.display_name().to_string()
            } else {
                self.foe_name()
            }
        );
        if player {
            self.player_status = status;
            self.player.status = Some(status);
        } else {
            self.enemy_status = status;
            self.enemy.status = Some(status);
        }
        let change = Change {
            id: u8::from(!player),
            printer: self.single_action_owner.native_attacker() as u8,
            make_visible: true,
            status: Some(status),
            old_icon: Some(old),
            string_id: Some(35),
            caption,
            scroll: None,
        };
        self.queue_single_status(change, self.live_endturn_execution, steps);
    }
}

#[cfg(test)]
#[path = "yawn/tests.rs"]
mod tests;
