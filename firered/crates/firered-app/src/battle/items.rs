//! Items for single battles and field menus.

use super::*;

impl Battle {

    /// The PP item's own screens while the bag phase is up: the party screen
    /// it opened (`EnterPartyFromItemMenuInBattle`, party_menu.c:5883-5900)
    /// and the move chooser riding on it (`ShowMoveSelectWindow`,
    /// :4548-4571). Returns true when they owned the frame.
    pub(super) fn item_screen_input(&mut self, pokedex: &Pokedex, input: &InputState) -> bool {
        if let Some((item, idx, cursor)) = self.item_move.clone() {
            let len = self.party.get(idx).map(|m| m.moves.len()).unwrap_or(0);
            if input.is_just_pressed(GbButton::Up) && cursor > 0 {
                self.item_move = Some((item.clone(), idx, cursor - 1));
            }
            if input.is_just_pressed(GbButton::Down) && cursor + 1 < len {
                self.item_move = Some((item.clone(), idx, cursor + 1));
            }
            if input.is_just_pressed(GbButton::B) {
                // `ReturnToUseOnWhichMon` (party_menu.c:4628-4634).
                self.item_move = None;
            }
            if input.is_just_pressed(GbButton::A) {
                self.apply_pp_item(pokedex, &item, idx, cursor);
            }
            return true;
        }
        if let Some((item, cursor, age)) = self.item_party.clone() {
            // The result line is a `{PAUSE_UNTIL_PRESS}` page
            // (`Task_ClosePartyMenuAfterText`): a press closes the screen and
            // the item's own turn goes to the foe.
            if self.item_party_hp.is_some() {
                // The crawl owns the screen: `PartyMenuModifyHP`'s task has
                // replaced the party menu's own handler (party_menu.c:1703),
                // so nothing takes input until it lands.
                return true;
            }
            if self.item_party_line.is_some() {
                if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
                    let used = self.item_party_used;
                    self.item_party_line = None;
                    self.item_party_used = false;
                    if used {
                        // `Task_ClosePartyMenuAfterText` → the battle screen
                        // comes back and the item's own turn goes to the foe.
                        self.item_party = None;
                        self.item_turn_to_enemy(pokedex);
                    }
                    // A refusal only clears its line: the screen stays up.
                }
                return true;
            }
            // Task_HandleChooseMonInput and UpdatePartySelectionSingleLayout
            // are shared by original USE_ITEM and GIVE. This owner supplies
            // its own medicine callback; the verified input leaf preserves
            // native CANCEL=7, cursor memory, repeated keys and Egg refusal.
            use crate::mailbox_party_input::{Action, lr_from_repeat};
            self.item_party_input.slot = cursor as u8;
            let repeated = crate::game::repeated_keys();
            let egg = self.party.get(cursor).is_some_and(|mon| mon.is_egg);
            let Ok(outcome) = self.item_party_input.step(
                self.party.len().min(6) as u8, input.pressed_mask(), repeated,
                lr_from_repeat(crate::game::input_button_mode(), repeated), egg,
            ) else { return true; };
            if let Some(sound) = outcome.sound {
                self.pending_sfx.push(crate::sfx::SfxRequest::se(sound));
            }
            match outcome.action {
                Action::Move { to, .. } => {
                    self.item_party = Some((item, usize::from(to), age));
                    return true;
                }
                Action::Cancel => {
                    self.item_party = None;
                    self.item_party_line = None;
                    return true;
                }
                Action::Ignored => return true,
                Action::Choose(_) => {}
            }
            {
                // Which function the item's own battle hook runs
                // (`BattleUseFunc_*`, item_use.c): the Ether/PP-Up family
                // opens the mon's move chooser (`ItemUseCB_TryRestorePP`,
                // party_menu.c:4591-4616), the medicine family applies to the
                // mon itself (`ItemUseCB_Medicine`, :4427-4462).
                let restore = crate::bag_use::pp_restore_with_effect(&item, pokedex.item_effect(&item));
                let wants_move = crate::bag_use::pp_up_kind_with_effect(&item, pokedex.item_effect(&item)).is_some()
                    || matches!(restore, Some(crate::bag_use::PpRestoreSpec::One(_) | crate::bag_use::PpRestoreSpec::OneFull));
                if wants_move {
                    self.item_move = Some((item, cursor, 0));
                } else if restore.is_some() {
                    self.apply_pp_item(pokedex, &item, cursor, 0);
                } else {
                    self.apply_medicine(pokedex, &item, cursor);
                }
            }
            return true;
        }
        false
    }

    /// `ItemUseCB_Medicine` (party_menu.c:4427-4462): the item is used on the
    /// mon the cursor picked.  A refusal keeps the item *and* the party screen
    /// (`gText_WontHaveEffect` in its band); a use spends the item, crawls the
    /// box's HP (`Task_PartyMenuModifyHP`) and prints the restored-HP line
    /// when the crawl lands.
    pub(super) fn apply_medicine(&mut self, pokedex: &Pokedex, item: &str, idx: usize) {
        if self.bag.count(item) == 0 { return; }
        let growth = pokedex.growth();
        let outcome = if idx == 0 {
            // The battle's live copy is what a slot-0 heal has to touch — and
            // the live *status* lives in the battle's own mirror until the mon
            // switches out, so it is written onto the copy before the shared
            // table reads it (otherwise a FULL_HEAL would refuse to cure what
            // the battle itself inflicted).
            let mut mon = self.player.clone();
            mon.status = status_option(self.player_status);
            let before = mon.hp;
            let out = crate::bag_use::apply_item_to_battler(item, &mut mon, &mut self.player_confusion, self.player_love > 0, &growth, pokedex);
            if matches!(out, crate::bag_use::ItemApplyOutcome::Used { .. }) {
                if item == "RED_FLUTE" { self.player_love = 0; }
                self.player = mon;
                self.player_status =
                    self.player.status.clone().unwrap_or(StatusCondition::None);
                if self.player_status.is_none() { self.player_toxic_turns = 0; self.player_nightmare = false; }
            }
            (out, before, idx)
        } else {
            let Some(mon) = self.party.get_mut(idx) else { return };
            let before = mon.hp;
            let out = crate::bag_use::apply_item_to_pokemon(item, mon, &growth, pokedex);
            (out, before, idx)
        };
        let (outcome, before, idx) = outcome;
        match outcome {
            crate::bag_use::ItemApplyOutcome::Used { message, consume, sfx } => {
                if consume && !self.bag.take(item) {
                    return;
                }
                if idx == 0 {
                    crate::bag_use::apply_item_friendship_to_mon(
                        item,
                        &mut self.player,
                        None,
                        None,
                        pokedex,
                    );
                    if let Some(m) = self.party.get_mut(0) {
                        m.friendship = self.player.friendship;
                    }
                } else if let Some(m) = self.party.get_mut(idx) {
                    crate::bag_use::apply_item_friendship_to_mon(item, m, None, None, pokedex);
                }
                if sfx == Some(crate::bag_use::ItemUseSfx::GlassFlute) {
                    self.pending_sfx.push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_GLASS_FLUTE));
                }
                let after = if idx == 0 { self.player.hp } else { self.party[idx].hp };
                if before == 0 && after > 0 {
                    if let Some(&orig) = self.origin.get(idx) {
                        if orig < 6 {
                            self.faint_friendship_settled[orig] = false;
                        }
                    }
                }
                // The crawl starts from the *old* HP the box was showing, not
                // from the value the effect already wrote (`PartyMenuModifyHP`
                // is handed the healed mon and walks the box to it).
                if after != before {
                    if let Some(m) = self.party.get_mut(idx) {
                        m.hp = before;
                    }
                    if idx == 0 {
                        self.player.hp = before;
                    }
                    self.item_party_hp = Some((idx, before, after, after.abs_diff(before)));
                } else {
                    self.item_party_line = Some(message);
                    self.item_party_used = true;
                }
            }
            crate::bag_use::ItemApplyOutcome::NoEffect { .. } => {
                self.item_party_line = Some("It won't have any effect.".into());
                self.item_party_used = false;
            }
            crate::bag_use::ItemApplyOutcome::OpenMoveChoice { item } => {
                self.item_move = Some((item, idx, 0));
            }
            _ => {
                self.item_party_line = Some("It won't have any effect.".into());
            }
        }
    }

    /// One frame of the party screen's HP crawl (`Task_PartyMenuModifyHP`):
    /// the box's HP moves one point and the mon is written with it, and the
    /// crawl lands on the target — where the restored-HP line goes up.
    pub(super) fn tick_item_party_hp(&mut self) {
        let Some((slot, shown, target, recovered)) = self.item_party_hp else { return };
        let next = if shown < target {
            shown.saturating_add(1)
        } else {
            shown.saturating_sub(1)
        };
        if let Some(m) = self.party.get_mut(slot) {
            m.hp = next;
        }
        if slot == 0 {
            self.player.hp = next;
        }
        if next == target {
            self.item_party_hp = None;
            let name = self
                .party
                .get(slot)
                .map(|m| m.display_name().to_string())
                .unwrap_or_default();
            self.item_party_line = Some(format!(
                "{name}'s HP was restored\nby {recovered} point(s)."
            ));
            self.item_party_used = true;
        } else {
            self.item_party_hp = Some((slot, next, target, recovered));
        }
    }

    /// The move chooser's A press: apply the PP item to that move
    /// (`SetSelectedMoveForPPItem` → `ItemUseCB_RestorePP`, party_menu.c:
    /// 4618-4656). A refusal keeps the item and the window
    /// (`gText_WontHaveEffect`); a use spends the turn like every other
    /// battle item.
    pub(super) fn apply_pp_item(&mut self, pokedex: &Pokedex, item: &str, idx: usize, slot: usize) {
        // Restore the party's permanent move/PP, as PokemonUseItemEffects
        // does. Temporary MIMIC / TRANSFORM slots never receive this write.
        if idx == 0 && !self.player_moves_are_transformed() {
            let live = self.player.moves.clone();
            if let Some(row) = self.party.first_mut() { sync_battle_pp(row, &live); }
        }
        let outcome = {
            let Some(mon) = self.party.get_mut(idx) else { return; };
            if matches!(crate::bag_use::pp_restore(item), Some(crate::bag_use::PpRestoreSpec::All(_) | crate::bag_use::PpRestoreSpec::AllFull)) {
                crate::bag_use::apply_item_to_pokemon(item, mon, &firered_data::Growth::load(), pokedex)
            } else { crate::bag_use::finish_move_choice(item, mon, slot, pokedex) }
        };
        match outcome {
            crate::bag_use::ItemApplyOutcome::Used { message, consume, .. } => {
                if consume && !self.bag.take(item) {
                    return;
                }
                if idx == 0 {
                    crate::bag_use::apply_item_friendship_to_mon(
                        item,
                        &mut self.player,
                        None,
                        None,
                        pokedex,
                    );
                    if let Some(m) = self.party.get_mut(0) {
                        m.friendship = self.player.friendship;
                    }
                } else if let Some(m) = self.party.get_mut(idx) {
                    crate::bag_use::apply_item_friendship_to_mon(item, m, None, None, pokedex);
                }
                if idx == 0 {
                    // Keep the party row (the bench copy) in step for the
                    // in-battle screens that read it.
                    if !self.player_moves_are_transformed() {
                        for (index, entry) in self.player.moves.iter_mut().enumerate() {
                            if let Some((name, pp)) = self.party[0].moves.get(index) {
                                if name == &entry.0 { entry.1 = *pp; }
                            }
                        }
                        self.player.pp_ups = self.party[0].pp_ups.clone();
                    }
                }
                self.item_party.get_or_insert((item.to_string(), idx, 0));
                self.item_party_line = Some(message);
                self.item_party_used = true;
                self.item_move = None;
                self.pp_choice = None;
            }
            // Close the move chooser and wait on the party result page.
            // A refusal returns to the party selection without spending a turn.
            crate::bag_use::ItemApplyOutcome::NoEffect { .. } => {
                self.item_party.get_or_insert((item.to_string(), idx, 0));
                self.item_party_line = Some("It won't have any effect.".into());
                self.item_party_used = false;
                self.item_move = None;
                self.pp_choice = None;
            }
            _ => {
                self.item_move = Some((item.to_string(), idx, slot));
            }
        }
    }

    /// Use an item from the bag on the lead mon, or throw a ball. Consumes
    /// the item; item use is a turn (the enemy still strikes after balls that
    /// fail and after heals).
    pub(super) fn use_item(&mut self, pokedex: &Pokedex, name: &str) {
        let db = pokedex.items();
        let Some(item) = db.get(name).cloned() else { return };
        let effect_name = db.behavior_name(name);

        // ---- Balls: the POKE_BALLS pocket decides (battleUsage 2 is
        // shared with the escape dolls; include/item.h leaves `type`
        // "unused for balls" and battle_main.c keys on the item id). ----
        if db.is_ball(name) {
            if self.capture_storage_full {
                // BattleUseFunc_PokeBallEtc: capacity precedes RemoveBagItem,
                // including Master Balls, trainer battles and Tower ghosts.
                self.bag_state.msg=Some("The BOX is full.".into());
                self.capture_capacity_refusal=true;
                self.phase=BattlePhase::BagMenu;
                return;
            }
            if !self.bag.take(name) {
                return;
            }
            // Cmd_handleballthrow checks GHOST before catch odds, including
            // the Master Ball. ItemUse already consumed the thrown ball.
            if self.ghost_battle {
                self.start_capture_prefix(capture_prefix::Policy::new(pokedex, name));
                return;
            }
            if self.is_trainer {
                self.start_trainer_ball(pokedex,name.into());
                return;
            }
            let dex=pokedex;let chart=TypeChart::load();
            let preselected=self.preselected_turn.take();
            self.clear_turn_flags();
            let choice=if let Some(pre)=preselected {
                pre.enemy_choice
            } else {
                self.roll_quick_claw_flags();
                self.choose_enemy_action(&dex,&chart)
            };
            self.select_single_actions(turn_actions::Action::Item,
                if matches!(choice, EnemyChoice::Run) {turn_actions::Action::Run} else {turn_actions::Action::Move}, true);
            let mut preparation=Vec::new();
            if let EnemyChoice::Move(name)=&choice {self.focus_punch_setup(&dex,false,name,true,&mut preparation);}
            self.pending_ball_enemy_action=Some(choice);
            let policy = capture_prefix::Policy::new(pokedex, name);
            if preparation.is_empty() { self.start_capture_prefix(policy); }
            else {
                preparation.push(Step::BeginBallThrow {policy});
                self.play_steps(preparation);
            }
            return;
        }

        // ---- Escape dolls: wild-only flee, no message, the battle just
        // ends (BattleScript_UseFluffyTail: SE_FLEE + B_OUTCOME_RAN). ----
        if effect_name == "POKE_DOLL" || effect_name == "FLUFFY_TAIL" {
            if self.is_trainer {
                self.message = vec!["It won't have any".into(), "effect.".into()];
                return;
            }
            if !self.bag.take(name) {
                return;
            }
            self.script = vec![Step::End(BattleOutcome::Ran)];
            self.script_pos = 0;
            self.phase = BattlePhase::Resolving { t: 0 };
            self.apply_step_text();
            return;
        }

        // ---- GUARD SPEC: Mist — the team's stats can't be lowered this
        // battle (ITEM3_GUARD_SPEC works like the move). ----
        if effect_name == "GUARD_SPEC" {
            if self.player_mist > 0 {
                self.message = vec!["It won't have any".into(), "effect.".into()];
                return;
            }
            if !self.bag.take(name) {
                return;
            }
            crate::bag_use::apply_item_friendship_to_mon(name, &mut self.player, None, None, pokedex);
            if let Some(m) = self.party.get_mut(0) { m.friendship = self.player.friendship; }
            self.player_mist = 5;
            self.message = vec![
                format!("{} used\n{}!", self.player.display_name(), name),
                "The team shrouded\nitself in MIST!".into(),
            ];
            self.item_turn_to_enemy(pokedex);
            return;
        }

        // ---- Flutes (BattleScript_UsePokeFlute et al). ----
        if effect_name == "POKE_FLUTE" {
            if self.bag.count(name) == 0 { return; }
            let woke = self.play_poke_flute(pokedex);
            self.flute_script = Some(Box::new(crate::poke_flute::PokeFluteScript::new(&self.player_name, woke, self.text_speed)));
            self.message = vec![self.flute_script.as_ref().unwrap().text().to_string()];
            self.phase = BattlePhase::Resolving { t: 0 };
            return;
        }
        if effect_name == "WHITE_FLUTE" || effect_name == "BLACK_FLUTE" {
            self.message = vec!["It won't have any".into(), "effect.".into()];
            return;
        }

        // ---- X stat items + DIRE_HIT (BattleScript_AIUseXstat shape:
        // "{mon} used X!" then the stat message; refusals keep the
        // item). ----
        let x_boost = crate::bag_use::x_stat_kind_with_effect(name,pokedex.item_effect(name));
        if let Some(stat) = x_boost {
            let applied = self.player_stages.modify(stat, 1);
            if !applied {
                // retVal TRUE in the decomp: the item is kept.
                self.message = vec!["It won't have any".into(), "effect.".into()];
                return;
            }
            if !self.bag.take(name) {
                return;
            }
            crate::bag_use::apply_item_friendship_to_mon(name, &mut self.player, None, None, pokedex);
            if let Some(m) = self.party.get_mut(0) { m.friendship = self.player.friendship; }
            let stat_line = match stat {
                StatKind::Attack => "ATTACK rose!",
                StatKind::Defense => "DEFENSE rose!",
                StatKind::Speed => "SPEED rose!",
                StatKind::SpAtk => "SP. ATK rose!",
                StatKind::Accuracy => "Accuracy rose!",
                _ => "rose!",
            };
            self.message = vec![
                format!("{} used\n{}!", self.player.display_name(), name),
                stat_line.into(),
            ];
            self.item_turn_to_enemy(pokedex);
            return;
        }
        if effect_name == "DIRE_HIT" {
            if self.player_focus {
                self.message = vec!["It won't have any".into(), "effect.".into()];
                return;
            }
            if !self.bag.take(name) {
                return;
            }
            crate::bag_use::apply_item_friendship_to_mon(name, &mut self.player, None, None, pokedex);
            if let Some(m) = self.party.get_mut(0) { m.friendship = self.player.friendship; }
            self.player_focus = true;
            self.message = vec![
                format!("{} used\n{}!", self.player.display_name(), name),
                // gText_PkmnUsedXToGetPumped ("to hustle!").
                "to hustle!".into(),
            ];
            self.item_turn_to_enemy(pokedex);
            return;
        }

        // ---- Medicine family: the battle bag hands over to the party menu
        // (`BattleUseFunc_Medicine` → `ItemUse_SwitchToPartyMenuInBattle` →
        // `EnterPartyFromItemMenuInBattle`, item_use.c:800-810,
        // party_menu.c:5875-5900) and the effect runs when the mon is picked
        // (`ItemUseCB_Medicine`, party_menu.c:4427-4462) — the shared effect
        // table (crate::bag_use) is what `apply_medicine` calls, so battle and
        // overworld semantics stay the same, and a refusal never consumes
        // (the original checks no-effect before `RemoveBagItem`). ----
        self.item_party_input = crate::mailbox_party_input::Cursor::new();
        self.item_party = Some((name.to_string(), 0, 0));
        self.item_move = None;
        self.item_party_line = None;
        self.item_party_hp = None;
    }

    /// Native sleep-only sweep; the message chooser belongs to the player party.
    pub(super) fn play_poke_flute(&mut self, dex: &Pokedex) -> bool {
        // Preserve the pre-sweep party sleep for the native player-only
        // MULTISTRING_CHOOSER. Enemy-only recovery still prints catchy tune.
        if let Some(lead) = self.party.first_mut() { lead.status = status_option(self.player_status); }
        let mut woke = false;
        for mon in &mut self.party { woke |= crate::bag_use::wake_flute_party_mon(mon, dex); }
        for mon in &mut self.enemy_queue { crate::bag_use::wake_flute_party_mon(mon, dex); }
        let mut enemy_party = self.enemy_party_mon();
        crate::bag_use::wake_flute_party_mon(&mut enemy_party, dex);
        self.enemy.status = enemy_party.status;
        if self.player.ability.as_deref() != Some("SOUNDPROOF") {
            if matches!(self.player_status, StatusCondition::Sleep(_)) { self.player_status = StatusCondition::None; }
            self.player_nightmare = false;
        }
        if self.enemy.ability.as_deref() != Some("SOUNDPROOF") {
            if matches!(self.enemy_status, StatusCondition::Sleep(_)) { self.enemy_status = StatusCondition::None; }
            self.enemy_nightmare = false;
        }
        // The player's permanent row can stay asleep when its native ability
        // is Soundproof even if a temporary ability lets the live mon wake.
        self.player.status = self.party.first().and_then(|mon| mon.status);
        woke
    }

    /// A successfully used battle item burns the turn: the enemy strikes after.
    /// The item's own message stays up for the first resolving screen —
    /// apply_step_text only runs once the step advances (the decomp
    /// prints PlayerUsedItem before the foe's action).
    pub(super) fn item_turn_to_enemy(&mut self, pokedex: &Pokedex) {
        let caption = self.message.join("\n");
        self.script = self.live_enemy_free_hit(pokedex, action_finished::Terminal::End);
        self.script.insert(0, Step::ShowText(caption));
        self.script_pos = 0;
        self.phase = BattlePhase::Resolving { t: 0 };
        self.typing = true;
        self.typed_frames = 0;
    }
}
