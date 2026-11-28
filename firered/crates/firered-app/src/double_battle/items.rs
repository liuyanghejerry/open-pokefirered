//! Items for double battles.

use super::*;

impl DoubleBattle {

    /// The bag's A press on a row: route the item the way `HandleAction_Use
    /// Item` and the bag's own use functions do (battle_main.c:4150-4224,
    /// item_use.c:737-830).
    ///
    /// * Balls are thrown at the foes (only wild battles get that far —
    ///   a trainer battle answers with `BattleScript_TrainerBallBlock`,
    ///   battle_scripts_2.s:116-122);
    /// * `BattleUseFunc_StatBooster` items (X ATTACK … GUARD SPEC, DIRE HIT)
    ///   land on the battler *being commanded* — the ROM reads
    ///   `gPlayerParty[gBattlerPartyIndexes[gBattlerInMenuId]]`, i.e. whoever
    ///   the menu belongs to (item_use.c:755-764) — with no party screen;
    /// * `ITEM_TYPE_PARTY_MENU` rows (potions, status cures, REVIVE, ethers:
    ///   `BattleUseFunc_Medicine`, item_use.c:802-806) open the party screen,
    ///   which a double battle lays out `PARTY_LAYOUT_DOUBLE`
    ///   (`GetPartyLayoutFromBattleType`, party_menu.c:5823-5830): either
    ///   active — the partner included — or a bench member, "Use on which
    ///   POKéMON?" (PARTY_MSG_USE_ON_WHICH_MON, party_menu.c:4232);
    /// * everything else has no battle use at all — the ROM's battle bag only
    ///   offers USE for rows whose `ItemId_GetBattleUsage` is non-zero
    ///   (item_menu.c:1344-1358), which this port's flat list reports as
    ///   "It won't have any effect.".
    pub(super) fn use_battle_item(&mut self, dex: &Pokedex, slot: usize, name: &str) {
        let item_db = dex.items();
        let effect_name = item_db.behavior_name(name);
        let Some(item) = item_db.get(name).cloned() else {
            return;
        };
        // The ROM's own lines name the battler that took it
        // (`gPotentialItemEffectBattler = gBattlerInMenuId`, pokemon.c:4986).
        let who = self.player[slot].mon.display_name().to_string();
        // Balls: a trainer battle blocks the throw and the ball stays in the
        // bag (the single engine's rule — see its
        // `trainer_battle_blocks_balls_without_consuming`; the ROM removes it
        // in the *bag* flow, BattleUseFunc_PokeBallEtc, item_use.c:737-747).
        if item_db.is_ball(name) {
            self.set_bag_msg("The TRAINER blocked\nthe BALL!");
            return;
        }
        if effect_name == "POKE_DOLL" || effect_name == "FLUFFY_TAIL" {
            // BattleUseFunc_PokeDoll: PrintNotTheTimeToUseThat in a trainer
            // battle (item_use.c:821-831).
            self.set_bag_msg("It won't have any\neffect.");
            return;
        }
        // ---- The battler being commanded takes the item (no target pick):
        // X stat items, DIRE HIT and GUARD SPEC ----
        let x_boost = crate::bag_use::x_stat_kind_with_effect(name,dex.item_effect(name));
        if let Some(stat) = x_boost {
            if !self.player[slot].stages.modify(stat, 1) {
                // The stat is already at +6: the item is kept.
                self.set_bag_msg("It won't have any\neffect.");
                return;
            }
            if !self.bag.take(name) {
                return;
            }
            // `BufferStatRoseMessage` (pokemon.c:4957-4963):
            // "{mon}'s {STAT}\nrose!" — `gText_DefendersStatRose`.
            self.finish_item_use(slot, name, &format!("{}'s {}\nrose!", who, Self::stat_label(stat)));
            return;
        }
        if effect_name == "DIRE_HIT" {
            if self.player[slot].focus_energy {
                self.set_bag_msg("It won't have any\neffect.");
                return;
            }
            if !self.bag.take(name) {
                return;
            }
            // STATUS2_FOCUS_ENERGY, the same flag FOCUS_ENERGY raises;
            // gBattleText_GetPumped (battle_message.c:153).
            self.player[slot].focus_energy = true;
            self.finish_item_use(slot, name, &format!("{who} is getting\npumped!"));
            return;
        }
        if effect_name == "GUARD_SPEC" {
            if self.mist[side_index(Side::Player)] > 0 {
                self.set_bag_msg("It won't have any\neffect.");
                return;
            }
            if !self.bag.take(name) {
                return;
            }
            // ITEM3_GUARD_SPEC rides MIST for the team's whole side;
            // gBattleText_MistShroud (battle_message.c:151).
            self.mist[side_index(Side::Player)] = 5;
            self.finish_item_use(slot, name, &format!("{who} became\nshrouded in MIST!"));
            return;
        }
        if effect_name == "POKE_FLUTE" {
            // VARIOUS_CHECK_POKEFLUTE (battle_script_commands.c:6157-6200):
            // every battler on the field without SOUNDPROOF wakes up, and the
            // player's whole party loses its sleep too.
            if self.bag.count(name) == 0 { return; }
            // The key item's effect is BattleScript_UsePokeFlute, not medicine
            // applied inside the bag. The selected action owns its later sweep.
            self.used_item = Some(name.to_string());
            return;
        }
        // ---- Everything else that can be used in battle wants a party
        // target (medicine / ether / revive / PP-up rows). ----
        // The battle hook, not Item.type / fieldUseFunc, selects medicine.
        // Persim and other berries are BAG_MENU/OakStopsYou in the field but
        // have battleUsage 1 and BattleUseFunc_Medicine (items.json).
        if item.battle_usage == 1 {
            self.item_picking = Some(name.to_string());
            self.bench_navigation = Default::default();
            self.item_t = 0;
            self.cursor = 0;
            self.bench_msg = None;
            return;
        }
        self.set_bag_msg("It won't have any\neffect.");
    }

    /// A battle-use item landed: the bag's message window carries the item's
    /// own line (the ROM has no "used it" line in battle —
    /// `DisplayItemMessageInBag` prints the effect message alone,
    /// item_use.c:775) and the use is remembered so closing the bag commits
    /// the battler's turn.
    pub(super) fn finish_item_use(&mut self, slot: usize, name: &str, line: &str) {
        let dex = self.catalog.clone();
        if let Some(&party_idx) = self.slot_party_index.get(slot) {
            if let Some(m) = self.player_party.get_mut(party_idx) {
                crate::bag_use::apply_item_friendship_to_mon(name, m, None, None, &dex);
                self.player[slot].mon.friendship = m.friendship;
            }
        }
        self.set_bag_msg(line);
        self.used_item = Some(name.to_string());
    }

    /// `DisplayItemMessageInBag` (item_menu.c:1018-1025): the line goes into
    /// the bag's own message window, which the bag page draws while it is up.
    pub(super) fn set_bag_msg(&mut self, text: impl Into<String>) {
        if let Some(state) = &mut self.bag_state {
            state.msg = Some(text.into());
        }
    }

    /// POKE FLUTE's own sweep (VARIOUS_CHECK_POKEFLUTE): sleep and NIGHTMARE
    /// are lifted from every non-SOUNDPROOF battler on the field and from the
    /// player's party; the returned line is the ROM's own
    /// (STRINGID_POKEFLUTE / STRINGID_POKEFLUTECATCHY).
    pub(super) fn play_poke_flute(&mut self) -> String {
        let dex = self.catalog.clone();
        // Read party sleep before clearing the live fields. The active row's
        // permanent species/personality supplies its ability gate.
        for slot in 0..2 {
            let idx = self.slot_party_index[slot];
            if let Some(mon) = self.player_party.get_mut(idx) { mon.status = Some(self.player[slot].status); }
        }
        let mut woke = false;
        for mon in &mut self.player_party { woke |= crate::bag_use::wake_flute_party_mon(mon, &dex); }
        for mon in &mut self.enemy_bench { crate::bag_use::wake_flute_party_mon(mon, &dex); }
        for side in [Side::Player, Side::Enemy] {
            for slot in 0..2 {
                let b = self.battler_mut(side, slot);
                let mut party_mon = b.outgoing_party_mon();
                crate::bag_use::wake_flute_party_mon(&mut party_mon, &dex);
                b.mon.status = party_mon.status;
                if b.mon.ability.as_deref() != Some("SOUNDPROOF") {
                    if matches!(b.status, StatusCondition::Sleep(_)) { b.status = StatusCondition::None; }
                    b.nightmare = false;
                }
            }
        }
        if woke { "The POKéMON hearing the FLUTE awoke!".to_string() }
        else { "Now, that's a catchy tune!".to_string() }
    }

    /// The item's party screen picked a member: apply it there
    /// (`ItemUseCB_Medicine`'s own target, party_menu.c:4436-4460 — the
    /// effect runs on the *party* copy, which is also what the live battler
    /// mirrors when the member is on the field).
    pub(super) fn give_item_to_party(&mut self, dex: &Pokedex, name: &str, idx: usize) {
        if self.bag.count(name) == 0 {
            self.bench_msg = Some("It won't have any\neffect.".into());
            return;
        }
        let growth = dex.growth();
        // An on-field member: the live battler holds the battle's own state
        // (HP, status and the PP its moves have spent) — sync the row the
        // item applies to first, or a potion would see undamaged HP and an
        // elixir unspent PP.
        self.sync_party_row_from_live(idx);
        let Some(mon) = self.player_party.get_mut(idx) else {
            return;
        };
        // The PP items that restore *one* move (and the PP-Ups) ask which one
        // first: `ItemUseCB_TryRestorePP` splits on `ITEM4_HEAL_PP_ONE`
        // (party_menu.c:4601-4615) and `ItemUseCB_PPUp` always opens the move
        // window (:4718-4724). The heal-all elixirs (`All`/`AllFull`) go
        // straight through with move slot 0, as the ROM does.
        let wants_move = match crate::bag_use::pp_restore_with_effect(name,dex.item_effect(name)) {
            Some(crate::bag_use::PpRestoreSpec::One(_))
            | Some(crate::bag_use::PpRestoreSpec::OneFull) => true,
            _ => crate::bag_use::pp_up_kind_with_effect(name,dex.item_effect(name)).is_some(),
        };
        if wants_move {
            self.pp_move = Some((name.to_string(), idx, 0));
            self.bench_msg = None;
            return;
        }
        let before_hp = mon.hp;
        let active = (0..2).find(|&slot| self.slot_party_index[slot] == idx);
        let outcome = if let Some(slot) = active {
            crate::bag_use::apply_item_to_battler(name, mon, &mut self.player[slot].confusion, self.player[slot].infatuated, &growth, dex)
        } else {
            crate::bag_use::apply_item_to_pokemon(name, mon, &growth, dex)
        };
        match outcome {
            crate::bag_use::ItemApplyOutcome::Used { message, consume, sfx } => {
                if consume && !self.bag.take(name) {
                    return;
                }
                if let Some(m) = self.player_party.get_mut(idx) {
                    crate::bag_use::apply_item_friendship_to_mon(name, m, None, None, dex);
                }
                if let Some(active) = (0..2).find(|&s| self.slot_party_index[s] == idx) {
                    self.player[active].mon.friendship = self.player_party[idx].friendship;
                }
                if sfx == Some(crate::bag_use::ItemUseSfx::GlassFlute) {
                    self.pending_sfx.push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_GLASS_FLUTE));
                }
                let after_hp = self.player_party[idx].hp;
                let nick = self.player_party[idx].display_name().to_string();
                // An on-field member: the battle-side battler is the live
                // copy (its HP/status are what the bars show), the party row
                // is what the battle writes back.
                if let Some(active) = (0..2).find(|&s| self.slot_party_index[s] == idx) {
                    let (hp, status, moves, ups) = {
                        let m = &self.player_party[idx];
                        (
                            m.hp,
                            m.status.clone().unwrap_or(StatusCondition::None),
                            m.moves.clone(),
                            m.pp_ups.clone(),
                        )
                    };
                    let b = &mut self.player[active];
                    if name == "RED_FLUTE" { b.infatuated = false; b.infatuated_by = None; }
                    b.mon.hp = hp;
                    b.mon.status = Some(status.clone());
                    b.status = status;
                    if status.is_none() {
                        b.toxic = 0;
                        b.nightmare = false;
                    }
                    // The battle reads the live copy's moves — an elixir's PP
                    // has to land there too.
                    b.restore_party_moves(&moves);
                    if !b.transformed { b.mon.pp_ups = ups; }
                }
                self.refresh_move_info(dex);
                // The party screen's own line: a healed HP bar names the mon
                // and the amount (`gText_PkmnHPRestoredByVar2`,
                // party_menu.c:4517-4525); everything else keeps the shared
                // effect layer's text.
                let line = if after_hp != before_hp {
                    let healed = after_hp.saturating_sub(before_hp);
                    format!("{nick}'s HP was restored\nby {healed} point(s).")
                } else {
                    message.clone()
                };
                self.set_bag_msg(line);
                self.used_item = Some(name.to_string());
                self.item_picking = None;
                self.cursor = 0;
                self.bench_msg = None;
            }
            crate::bag_use::ItemApplyOutcome::NoEffect { message } => {
                // gText_WontHaveEffect — the item stays in the bag and the
                // party screen is still up (party_menu.c:4470-4490).
                let lines: Vec<String> = message.split('\n').map(|l| l.to_string()).collect();
                self.bench_msg = Some(lines.join("\n"));
            }
            crate::bag_use::ItemApplyOutcome::OpenMoveChoice { item } => {
                // The effect layer wants a move slot (ETHER family): the same
                // chooser the ROM opens, kept on the party screen.
                self.pp_move = Some((item, idx, 0));
                self.bench_msg = None;
            }
            _ => {
                self.bench_msg = Some("It won't have any\neffect.".to_string());
            }
        }
    }

    /// The move chooser's A press: apply the PP item to the picked move
    /// (`SetSelectedMoveForPPItem` → `ItemUseCB_RestorePP`/`TryUsePPItemInBattle`,
    /// party_menu.c:4618-4626 / 4656-4706). A refusal keeps the item in the
    /// bag and the window up (`gText_WontHaveEffect`, :4687-4695); a use
    /// spends the battler's turn like every other battle item (M545's rule)
    /// and the bag comes back with the result line.
    pub(super) fn apply_pp_item(&mut self, dex: &Pokedex, item: &str, idx: usize, slot: usize) {
        self.sync_party_row_from_live(idx);
        let outcome = {
            let Some(mon) = self.player_party.get_mut(idx) else {
                return;
            };
            crate::bag_use::finish_move_choice(item, mon, slot, dex)
        };
        match outcome {
            crate::bag_use::ItemApplyOutcome::Used { message, consume, .. } => {
                if consume && !self.bag.take(item) {
                    return;
                }
                // The on-field battler is the live copy: its moves (and PP)
                // are what the battle reads, the party row is what the
                // session writes back.
                if let Some(active) = (0..2).find(|&s| self.slot_party_index[s] == idx) {
                    let (moves, ups) = {
                        let m = &self.player_party[idx];
                        (m.moves.clone(), m.pp_ups.clone())
                    };
                    self.player[active].restore_party_moves(&moves);
                    if !self.player[active].transformed { self.player[active].mon.pp_ups = ups; }
                    self.refresh_move_info(dex);
                }
                self.set_bag_msg(message);
                self.used_item = Some(item.to_string());
                self.pp_move = None;
                self.item_picking = None;
                self.cursor = 0;
                self.bench_msg = None;
            }
            crate::bag_use::ItemApplyOutcome::NoEffect { message } => {
                self.bench_msg = Some(message);
            }
            _ => {
                self.bench_msg = Some("It won't have any\neffect.".to_string());
            }
        }
    }

    /// The active banks use their live abilities. A benched party row uses
    /// its permanent ability. Heal Bell checks the user before its partner.
    pub(super) fn heal_party_status(&mut self, side: Side, actor: usize, aroma: bool) -> Vec<usize> {
        let mut protected = Vec::new();
        for slot in [actor, actor ^ 1] {
            if slot != actor && self.native_absent[battler_index(side, slot)] { continue; }
            let b = self.battler_mut(side, slot);
            if !aroma && b.mon.ability.as_deref() == Some("SOUNDPROOF") {
                protected.push(slot);
                continue;
            }
            b.status = StatusCondition::None;
            b.mon.status = Some(StatusCondition::None);
            b.toxic = 0;
            b.nightmare = false;
            if let Some(mon) = &mut b.pre_transform { mon.status = Some(StatusCondition::None); }
        }
        if side == Side::Player {
            for i in 0..self.player_party.len() {
                let active = self.slot_party_index.iter().position(|&p| p == i)
                    .filter(|&slot| slot == actor || !self.native_absent[battler_index(side,slot)]);
                let mon = &mut self.player_party[i];
                if aroma || !mon.summary_is_egg() && active.map_or(mon.ability.as_deref() != Some("SOUNDPROOF"), |s| !protected.contains(&s)) {
                    mon.status = Some(StatusCondition::None);
                }
            }
        } else {
            for mon in &mut self.enemy_bench {
                if aroma || !mon.summary_is_egg() && mon.ability.as_deref() != Some("SOUNDPROOF") { mon.status = Some(StatusCondition::None); }
            }
        }
        protected
    }
}
