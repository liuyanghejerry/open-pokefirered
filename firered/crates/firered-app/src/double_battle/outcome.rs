//! Outcome for double battles.

use super::*;

impl DoubleBattle {
    /// Reached after the trainer's last page. The prize script returns from
    /// its Pay Day message before Pickup reads the permanent party slots.
    pub(super) fn finish_victory_rewards(&mut self) -> bool {
        if !self.trainer_id.as_deref().is_some_and(|id| id.starts_with("TOWER_")) {
            let prize = self.prize();
            let text = if self.battle_money.award_trainer_prize(prize) {
                Some(format!("{} got ¥{prize}\nfor winning!", self.player_name))
            } else {
                self.battle_money.give(self.money_multiplier())
                    .map(|amount| format!("{} picked up\n¥{amount}!", self.player_name))
            };
            if let Some(text) = text {
                let per = crate::game::text_speed_per_char(self.text_speed) as usize;
                let prompt = format!(r"{}\p", text.replace('\n', r"\n"));
                self.learn_page = Some(crate::game::BattleLearnPage::new_script_wait(
                    &prompt, 64, per,
                ));
                self.messages.push(text);
                return true;
            }
        }
        for (idx, mon) in self.player_party.iter_mut().take(6).enumerate() {
            let active = self.slot_party_index.iter().position(|&slot| slot == idx);
            let held = active.map_or(mon.held_item.as_ref(), |slot| self.player[slot].party_item());
            if let Some(item) = firered_data::battle::rewards::pickup(
                mon, held.map(String::as_str), &mut self.rng,
            ) {
                mon.held_item = Some(item.into());
                if let Some(slot) = active {
                    self.player[slot].mon.held_item = Some(item.into());
                }
            }
        }
        false
    }

    /// A faint is recorded after its action, but replacements wait for
    /// HandleFaintedMonActions after field/battler residuals.
    pub(super) fn faint_pass(&mut self, dex: &Pokedex) {
        for (side,slot) in [(Side::Player,0),(Side::Enemy,0),(Side::Player,1),(Side::Enemy,1)] {
            if !self.battler(side,slot).alive() && !self.battler(side,slot).fainted {
                self.clear_fainted_battler(dex,side,slot);
            }
        }
        // Synchronize every fallen player before awarding enemy experience;
        // simultaneous KOs must not award a stale living party row experience.
        let opp_max_level = self
            .enemy
            .iter()
            .filter(|e| e.alive())
            .map(|e| e.mon.level)
            .max()
            .unwrap_or(0);
        for slot in 0..2 {
            if self.player[slot].alive() || self.player[slot].fainted { continue; }
            self.player[slot].fainted = true;
            let loss = firered_data::growth::battle_faint_friendship_loss(
                self.player[slot].mon.friendship,
                self.player[slot].mon.level,
                opp_max_level,
            );
            self.player[slot].mon.friendship = self.player[slot].mon.friendship.saturating_sub(loss);
            if !self.player[slot].faint_announced {
                self.messages.push(format!("{} fainted!", self.player[slot].mon.display_name()));
                self.player[slot].faint_announced = true;
            }
            self.store_battler(slot);
        }
        for slot in 0..2 {
            if self.enemy[slot].alive() || self.enemy[slot].fainted { continue; }
            self.enemy[slot].fainted = true;
            if !self.enemy[slot].faint_announced {
                self.messages.push(format!("{} fainted!", self.enemy[slot].mon.display_name()));
                self.enemy[slot].faint_announced = true;
            }
            let species = self.enemy[slot].mon.species.clone();
            let level = self.enemy[slot].mon.level;
            self.fainted_foes.push((species.clone(), level));
            self.grant_faint_exp(dex, &species, level);
        }
        self.check_teams_lost();
    }

    pub(super) fn check_teams_lost(&mut self) {
        if self.outcome.is_some() || self.move_learn.is_some() || self.learn_page.is_some()
            || self.learn_events.iter().any(|(_,event)|matches!(event,LearnEvent::Ask {..}|LearnEvent::Exp {..}|LearnEvent::Box {..}|LearnEvent::Award {..})) {return;}
        // checkteamslost combines the WON/LOST bits (DREW=3); local
        // draws share the loss pages and whiteout route.
        if !self.any_player_alive() {
            self.outcome = Some(if self.any_enemy_alive() { BattleOutcome::Lost } else { BattleOutcome::Drew });
            self.messages.extend(self.loss_pages());
        } else if !self.any_enemy_alive() {
            self.outcome = Some(BattleOutcome::Won);
            self.messages.extend(self.victory_speech());
        }
    }

    /// `Cmd_getmoneyreward`: 4 × the original roster's last level × the
    /// class multiplier × the latched item multiplier × 2 for doubles.
    /// The winner page quotes this full amount; AddMoney caps the wallet
    /// separately before that page prints.
    pub fn prize(&self) -> u32 {
        4 * self.trainer_last_level as u32 * self.money_mult as u32 * self.money_multiplier() * 2
    }

    /// `gBattleStruct->moneyMultiplier` (battle_main.c:2289 starts it at 1;
    /// `HOLD_EFFECT_DOUBLE_PRIZE` raises it to 2 when an AMULET_COIN holder
    /// takes the field, battle_util.c:2535-2537), and keeps that value even
    /// after the holder switches out or loses its item.
    pub fn money_multiplier(&self) -> u32 {
        self.entry_prize_multiplier()
    }

    /// `ComputeWhiteOutMoneyLoss` as the doubles see it — what `DoWhiteOut`
    /// will take when the player loses (M703's shared formula, M713 wires it
    /// into the loss pages).
    pub fn loss_amount(&self) -> u32 {
        let top = if self.player_party.is_empty() {
            0
        } else {
            self.player_party
                .iter()
                .filter(|m| !m.is_egg)
                .map(|m| m.level)
                .max()
                .unwrap_or(1)
        };
        firered_data::battle::whiteout_money_loss(top, self.badge_count, self.player_money)
    }

    /// The pages a **win** prints (`BattleScript_LocalTrainerBattleWon`, the
    /// same script the singles run): "Player defeated\n{CLASS} {NAME}!",
    /// the trainer's own defeat speech (`STRINGID_TRAINER1LOSETEXT`, the
    /// macro's `lose_text`). The prize command follows this speech.
    pub(super) fn victory_speech(&self) -> Vec<String> {
        let mut out = vec![format!("Player defeated\n{}!", self.trainer_name)];
        if let Some(text) = &self.trainer_defeat_text {
            out.extend(Self::text_boxes(text));
        }
        out
    }

    /// The pages a **loss** prints (`BattleScript_LocalBattleLost`'s trainer
    /// branch, data/battle_scripts_1.s:2940-2947): "…is out of usable
    /// POKéMON!", "Player lost against\n{CLASS} {NAME}!", then — when the
    /// whiteout will take money — "…paid ¥N as the prize money…", the dots
    /// page and "… whited out!".
    pub(super) fn loss_pages(&self) -> Vec<String> {
        let mut out = vec![
            format!("{} is out of\nusable POKéMON!", self.player_name),
            format!("Player lost against\n{}!", self.trainer_name),
        ];
        let loss = self.loss_amount();
        if loss > 0 {
            out.push(format!(
                "{} paid ¥{} as the prize\nmoney…",
                self.player_name, loss
            ));
            out.push("… … … …".to_string());
        }
        out.push(format!("{} whited out!", self.player_name));
        out
    }
}
