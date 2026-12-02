//! Outcome for single battles and field menus.

use super::*;

impl Battle {
    pub(super) fn pickup_after_win(&mut self) {
        for physical in 0..self.party.len().min(6) {
            let Some(slot) = self.origin.iter().position(|&index| index == physical) else {
                continue;
            };
            let held = if slot == 0 {
                self.single_party_item(0)
            } else {
                self.party[slot].held_item.clone()
            };
            let Some(item) = firered_data::battle::rewards::pickup(
                &self.party[slot], held.as_deref(), &mut self.rng,
            ) else {
                continue;
            };
            if slot == 0 {
                self.write_single_item_packet(0, Some(item.into()));
                if !self.single_item_knocked_off(0) {
                    self.player.held_item = Some(item.into());
                }
            } else {
                self.party[slot].held_item = Some(item.into());
            }
        }
    }

    pub(crate) fn is_ereader_trainer(&self) -> bool {
        self.native_sendout_flags & firered_data::battle_seen::EREADER_TRAINER != 0
    }

    pub fn is_over(&self) -> bool {
        self.outcome.is_some() && self.caught_ending.ready()
    }

    /// FreeResetData runs in CB1 after the previous palette update became
    /// inactive. Release CPU sprites/images/windows, preserving published
    /// OAM, VRAM and palettes for the following VBlank. Settlement data stays
    /// owned by Battle until the return/evolution callback consumes it.
    pub(crate) fn free_exit_resources(&mut self) {
        if let Some(native) = &mut self.native_sendout {
            native.owner.reshow_reset_sprite_data();
            // FreeMonSpritesGfx: these are the actual decompressed images,
            // distinct from the already uploaded OBJ VRAM.
            native.owner.sprites.image_banks = Default::default();
        }
        if let Some(text) = &mut self.native_text {
            text.free_window_buffer();
        }
    }

    /// `getmoneyreward` (src/battle_script_commands.c): 4 × the trainer's
    /// last mon's level × the class's money multiple × `gBattleStruct->
    /// moneyMultiplier` (:5373). The multiplier starts at 1 (battle_main.c:
    /// 2289) and `HOLD_EFFECT_DOUBLE_PRIZE` raises it to 2 when an AMULET_COIN
    /// holder takes the field (`battle_util.c:2535-2537`, the
    /// ITEMEFFECT_ON_SWITCH_IN half); nothing ever resets it, including
    /// later switches, EXP participant resets or losing the held item.
    pub fn prize(&self) -> u32 {
        use firered_data::battle_seen::{BATTLE_TOWER, EREADER_TRAINER, LINK, TRAINER_TOWER};
        if self.native_sendout_flags & (BATTLE_TOWER | EREADER_TRAINER | LINK | TRAINER_TOWER) != 0 {
            return 0;
        }
        4 * self.trainer_last_level as u32 * self.trainer_money_mult * self.money_multiplier()
    }

    /// `gBattleStruct->moneyMultiplier` (1, or 2 with an AMULET_COIN holder
    /// on the player's side — battle_util.c:2535-2537).
    pub fn money_multiplier(&self) -> u32 {
        if self.prize_doubled {
            2
        } else {
            1
        }
    }

    /// A text's pages as the battle box shows them: `GameText::pages` splits
    /// on the ROM's own `\p`, and a page carrying more lines than the box
    /// holds (the `\l` scrolls) is shown in two-line helpings — the port's own
    /// simplification, noted in the regression docs.
    pub(super) fn text_pages(text: &str) -> Vec<Step> {
        let mut steps = Vec::new();
        // `GameText` has already cut the text at the ROM's own `\p` (page),
        // `\n` (row) and `\l` (scroll) breaks, so each `line` is one row.
        for page in firered_data::font::GameText::new(text).pages() {
            let mut i = 0;
            while i < page.lines.len() {
                let first = page.lines[i].clone();
                let second = page.lines.get(i + 1).cloned().unwrap_or_default();
                steps.push(Step::ShowTextPage(first, second));
                i += 2;
            }
        }
        steps
    }

    /// The lines a trainer win prints **inside** the battle
    /// (`BattleScript_LocalTrainerBattleWon`, data/battle_scripts_1.s:
    /// 2912-2921): "Player defeated\nTRAINER!" (battle_message.c:373), the
    /// trainer's own defeat speech (:518 `STRINGID_TRAINER1LOSETEXT`, pages),
    /// then "{player} got ¥N\nfor winning!" (:73). A wild win prints none of
    /// them — the ROM hands the field straight back.
    pub(super) fn victory_steps(&self) -> Vec<Step> {
        let mut steps = vec![Step::ShowTextPage(
            "Player defeated".to_string(),
            format!("{}!", self.trainer_name),
        )];
        if let Some(text) = &self.trainer_defeat_text {
            steps.extend(Self::text_pages(text));
        }
        let prize = self.prize();
        if prize > 0 {
            steps.push(Step::TrainerPrize(prize));
        }
        steps
    }

    /// `ComputeWhiteOutMoneyLoss` as the battle sees it (the value
    /// `getmoneyreward` puts in the text buffer, src/battle_script_commands.c:
    /// 5403): highest party level × 4 × badge tier, capped at the wallet.
    pub fn loss_amount(&self) -> u32 {
        let top = if self.party.is_empty() {
            0
        } else {
            self.party
                .iter()
                .filter(|m| !m.is_egg)
                .map(|m| m.level)
                .max()
                .unwrap_or(1)
        };
        firered_data::battle::whiteout_money_loss(top, self.badge_count, self.player_money)
    }

    /// Whether the loss pages have been spliced in (`Step::End` runs twice:
    /// once to insert them, once for real when they are through).
    pub fn printed_loss_pages(&self) -> bool {
        self.loss_shown
    }

    /// The lines a loss prints **inside** the battle. An early rival fight
    /// takes `BattleScript_RivalBattleLost` (data/battle_scripts_1.s:2949-
    /// 2962); everything else takes `BattleScript_LocalBattleLost`
    /// (:2925-2947) whose two branches are `printstring` + `waitmessage`
    /// pairs (`\p` separates the pages inside a string).
    pub(super) fn loss_steps(&self) -> Vec<Step> {
        if self.is_ereader_trainer() {
            return Vec::new();
        }
        if self.loss_multistring != 0 {
            return self.rival_loss_steps();
        }
        self.whiteout_pages()
    }

    /// `BattleScript_RivalBattleLost`: the winner recalls its mon (unless it
    /// fainted too — `jumpifhasnohp BS_ATTACKER`, and `gBattlerAttacker` is
    /// the opponent in a player loss, src/battle_main.c:3789), the trainer
    /// slides back in, says its `sTrainerVictorySpeech` line, and only the
    /// whiteout case (CHOOSER 2) falls through to the pages.
    pub(super) fn rival_loss_steps(&self) -> Vec<Step> {
        let mut steps = Vec::new();
        if self.enemy.hp > 0 {
            // `sText_Trainer1RecallPkmn1` = "{trainer}: {mon}, come back!"
            // (battle_message.c:48; the mon placeholder is the *opponent's*
            // own name, the one "Wild {mon} appeared!" uses).
            steps.push(Step::ShowTextPage(
                format!(
                    "{}: {}, come back!",
                    self.trainer_name_only,
                    self.enemy.display_name()
                ),
                String::new(),
            ));
        }
        if let Some(text) = &self.trainer_win_text {
            steps.extend(Self::text_pages(text));
        }
        if self.loss_multistring == 2 {
            steps.extend(self.whiteout_pages());
        }
        steps
    }

    /// `BattleScript_LocalBattleLostPrintWhiteOut` / `…LostEnd` — the pages
    /// both branches share. A wild loss prints `sText_PlayerWhiteout`
    /// (battle_message.c:74) and then `sText_PlayerPanicked` (:75) — the
    /// money string is skipped when the amount is zero (`getmoneyreward`,
    /// battle_script_commands.c:5415-5418). A trainer loss jumps to
    /// `BattleScript_LocalBattleLostEnd` (:2940) and prints
    /// `sText_PlayerWhiteoutAgainstTrainer` (:76) and
    /// `sText_PlayerPaidAsPrizeMoney` (:77) instead.
    pub(super) fn whiteout_pages(&self) -> Vec<Step> {
        let loss = self.loss_amount();
        let mut steps = vec![Step::ShowTextPage(
            format!("{} is out of", self.player_name),
            "usable POKéMON!".to_string(),
        )];
        if self.is_trainer {
            steps.push(Step::ShowTextPage(
                "Player lost against".to_string(),
                format!("{}!", self.trainer_name),
            ));
        }
        if loss > 0 {
            if self.is_trainer {
                steps.push(Step::ShowTextPage(
                    format!("{} paid ¥{} as the prize", self.player_name, loss),
                    "money…".to_string(),
                ));
            } else {
                steps.push(Step::ShowTextPage(
                    format!("{} panicked and lost ¥{}…", self.player_name, loss),
                    String::new(),
                ));
            }
            steps.push(Step::ShowTextPage("… … … …".to_string(), String::new()));
        }
        steps.push(Step::ShowTextPage(
            format!("{} whited out!", self.player_name),
            String::new(),
        ));
        steps
    }

    /// Apply a completed battle back to the overworld party.
    pub fn finish(&mut self, party: &mut Vec<Mon>, bag: &mut firered_data::Bag) {
        if self.pokedude.is_some() {return;}
        // Sync bag counts (items consumed during the battle).
        *bag = self.bag.clone();
        // The tutorial uses no player battler; do not normalize or write party rows.
        if self.old_man { return; }
        // The active slot follows the battle copy; then push every battle
        // slot back to ITS OWN game slot (switches permute the battle copy —
        // origin[battle slot] holds the game slot each mon came from).
        let copied_moves = self.player_moves_are_transformed();
        let held_item = self.single_party_item(0);
        if let Some(first) = self.party.first_mut() {
            first.hp = self.player.hp;
            first.status = Some(self.player_status);
            // PP/data commands update the original party record. Knock Off
            // deliberately clears only the live battle item, so the item
            // owner supplies that slot's retained party value here.
            // A TRANSFORM clone is skipped: the ROM discards the battle mon
            // and the party keeps its own moveset.
            if !copied_moves {
                let live = self.player.moves.clone();
                sync_battle_pp_for_moves(first, &live,Some(&self.studio_moves));
            }
            first.held_item = held_item;
        }
        for (s, src) in self.party.iter().enumerate() {
            if let Some(&g) = self.origin.get(s) {
                // Slot 0's row was just brought up to the live copy above;
                // the rest carry their own battle state (a switch-out copies
                // it in `try_switch_with`). PP by move name and the held item
                // ride along — the ROM's party record is the battle's mon.
                if let Some(dst) = party.get_mut(g) {
                    dst.hp = src.hp;
                    dst.status = src.status;
                    sync_battle_pp_for_moves(dst, &src.moves,Some(&self.studio_moves));
                    dst.held_item = src.held_item.clone();
                    // The exp the battle handed out (M824) lives on the
                    // party record already, but its level-ups changed the
                    // stats and the moveset there: carry them across (the
                    // ROM's record and the battle mon are one object, its
                    // level-up block refreshes `gBattleMons` from it,
                    // battle_script_commands.c:3319-3337).
                    dst.exp = src.exp;
                    dst.level = src.level;
                    dst.max_hp = src.max_hp;
                    dst.attack = src.attack;
                    dst.defense = src.defense;
                    dst.speed = src.speed;
                    dst.sp_atk = src.sp_atk;
                    dst.sp_def = src.sp_def;
                    dst.friendship = src.friendship;
                    // `MonGainEVs` runs with the exp message.
                    dst.evs = src.evs;
                    // These are persistent party rows, not the TRANSFORM /
                    // MIMIC battle copy. SKETCH already writes its own row at
                    // execution, so switches and spent PP keep the right owner.
                    dst.moves = src.moves.clone();
                    dst.known_moves = src.known_moves.clone();
                }
            }
        }
        // Fallback for standalone unit-test callers that set `hp = 0` directly
        // without ticking faint controllers; live battle faints already ran
        // `apply_player_faint_friendship` (including the >=30 level-gap tier).
        for (idx, m) in party.iter_mut().enumerate() {
            if m.hp == 0 && !self.faint_friendship_settled.get(idx).copied().unwrap_or(false) {
                let loss = firered_data::growth::battle_faint_friendship_loss(
                    m.friendship,
                    m.level,
                    self.enemy.level,
                );
                m.friendship = m.friendship.saturating_sub(loss);
            }
        }
        // Standalone battle clients may still settle a catch here. The game
        // already services GiveCaughtMon during the script; do not duplicate
        // that member in its end callback.
        if !self.caught_delivered && self.caught.is_some() {
            if party.len() < 6 {
                party.push(self.caught.take().expect("checked caught member"));
            } else {
                self.caught_to_pc = true;
            }
        }
        // Every outcome preserves battle HP/status here. Healing belongs to
        // the field callback: CB2_WhiteOut waits 120 frames before DoWhiteOut,
        // while the early-rival and Trainer Tower callbacks/scripts heal in
        // their own branches. The party copy above already includes the active.
    }
}
