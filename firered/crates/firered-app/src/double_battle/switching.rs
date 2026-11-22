//! Switching for double battles.

use super::*;

impl DoubleBattle {

    /// switchhandleorder (ordinary/Baton Pass/faint) or forcerandomswitch.
    /// Selection's enemy reserve is an offset; the order always stores IDs.
    pub(super) fn update_party_order_on_switch(&mut self, selected: forced_switch::Selection) {
        let forced_switch::Selection { side, slot, reserve } = selected;
        let (outgoing, incoming) = match side {
            Side::Player => (self.slot_party_index[slot], reserve),
            Side::Enemy => (usize::from(self.enemy_party_slots[slot]),
                usize::from(self.enemy_bench_slots[reserve])),
        };
        self.party_order[side_index(side)].switch(outgoing, incoming);
    }

    /// The live action owns its announcement and animation wait. Rule-only
    /// callers use the same admission/selection and then commit immediately.
    pub(super) fn execute_roar(&mut self, action: &Action, mv: &MoveData, dex: &Pokedex) {
        if self.live_action_callbacks {
            self.start_live_roar(action, mv);
        } else if let Some(selected) = self.prepare_roar(action, mv) {
            self.queue_move_animation(action, selected.side, selected.slot, mv);
            self.install_forced_replacement(selected, dex);
        }
    }

    /// BattleScript_EffectRoar through Cmd_forcerandomswitch. Select once,
    /// before attackanimation; installing that member belongs after the wait.
    pub(super) fn prepare_roar(&mut self, action: &Action, mv: &MoveData)
        -> Option<forced_switch::Selection>
    {
        let Some((side, slot)) = self.pick_target(action, mv) else {
            self.native_but_it_failed();
            return None;
        };
        self.native_move_target((side, slot));
        let name = self.prefixed_battler_name(side, slot);
        let defender = self.battler(side, slot);
        if abilities::suction_cups(defender.mon.ability.as_deref()) {
            self.messages.push(format!("{name} anchors\nitself with SUCTION CUPS!"));
            return None;
        }
        if defender.rooted {
            self.messages.push(format!("{name} anchored\nitself with its roots!"));
            return None;
        }
        let sure_hit = self.sure_hit(action, side, slot);
        // NO_ACC_CALC_CHECK_LOCK_ON jumps directly to ButItFailed for an
        // unreachable target: no accuracy draw and no incoming-history clear.
        if !sure_hit && defender.semi_move().is_some() {
            self.native_but_it_failed();
            return None;
        }
        if defender.protected && mv.protect_affected {
            // Lock-On skips the first check, but never the second Protect
            // check. Only the first check's failure script adds FAILED.
            self.native_accuracy_missed((side, slot), if sure_hit { 1 } else { 0x21 });
            self.messages.push(format!("{name}\nprotected itself!"));
            return None;
        }
        if !sure_hit {
            let actor = self.battler(action.side, action.slot);
            let chance = firered_data::battle::status_accuracy(
                &actor.mon, actor.stages.accuracy, &defender.mon, defender.stages.evasion,
                defender.foresight, self.eff_weather(), mv.accuracy, mv.type_id < 9,
            );
            // The original compares Random()%100+1 > calc, including calc=0.
            if self.rng.next(100) >= chance {
                self.native_accuracy_missed((side, slot), 1);
                let actor = self.prefixed_battler_name(action.side, action.slot);
                self.messages.push(format!("{actor}'s\nattack missed!"));
                return None;
            }
        }
        let attacker_level = self.battler(action.side, action.slot).mon.level;
        let target_level = self.battler(side, slot).mon.level;
        let Some(reserve) = self.select_forced_replacement(side, attacker_level, target_level) else {
            self.native_but_it_failed();
            return None;
        };
        let selected = forced_switch::Selection { side, slot, reserve };
        self.update_party_order_on_switch(selected);
        Some(selected)
    }

    /// Match the ROM's ability search order. Shadow Tag / Arena Trap use
    /// the last opposing bearer; Magnet Pull uses the first opposing bearer,
    /// then the partner. The battler's own Magnet Pull never pins manual recall.
    pub(super) fn switch_refusal(&self, dex: &Pokedex, slot: usize) -> Option<String> {
        let (id, ability) = self.switch_blocker(dex, slot)?;
        let (side, slot) = battler_at(id);
        let prefix = if side == Side::Enemy { "Foe " } else { "" };
        Some(format!("{prefix}{}'s {ability}\nprevents switching!", self.battler(side, slot).mon.display_name()))
    }

    pub(super) fn switch_blocker(&self, dex: &Pokedex, slot: usize) -> Option<(usize, &'static str)> {
        let mon = &self.player[slot].mon;
        let flying = dex.type_id("TYPE_FLYING").is_some_and(|t| mon.type_ids.contains(&t));
        let steel = dex.type_id("TYPE_STEEL").is_some_and(|t| mon.type_ids.contains(&t));
        for ability in ["SHADOW_TAG", "ARENA_TRAP", "MAGNET_PULL"] {
            if !abilities::prevents_switch(Some(ability), mon.ability.as_deref(), flying, steel) {
                continue;
            }
            let bearer = if ability == "MAGNET_PULL" {
                self.enemy.iter().position(|b| b.mon.ability.as_deref() == Some(ability))
                    .map(|slot| battler_index(Side::Enemy, slot))
                    .or_else(|| {
                        let partner = &self.player[1 - slot];
                        (partner.mon.ability.as_deref() == Some(ability)).then_some(battler_index(Side::Player, 1 - slot))
                    })
            } else {
                self.enemy.iter().rposition(|b| b.mon.ability.as_deref() == Some(ability))
                    .map(|slot| battler_index(Side::Enemy, slot))
            };
            if let Some(id) = bearer {
                return Some((id, ability));
            }
        }
        None
    }

    /// Manual replacement (PKMN menu): swapping in a bench member
    /// consumes this slot's turn and happens at its turn-order position.
    pub fn choose_switch(
        &mut self,
        dex: &Pokedex,
        chart: &TypeChart,
        slot: usize,
        party_index: usize,
    ) {
        if !matches!(self.phase, DPhase::Choose { .. }) || self.outcome.is_some() {
            return;
        }
        if self.player[slot].bound > 0 || self.player[slot].trapped || self.player[slot].rooted {
            let name = self.player[slot].mon.display_name().to_string();
            self.messages
                .push(format!("{name} can't be switched out!"));
            return;
        }
        if let Some(refusal) = self.switch_refusal(dex, slot) {
            self.messages.push(refusal);
            return;
        }
        if self.player_party.get(party_index).is_some_and(|m| m.is_egg) {
            self.messages.push("An EGG can't battle!".into());
            return;
        }
        if !self.player_bench_candidate(party_index) {
            return;
        }
        if self.pending[1 - slot].as_ref().is_some_and(|p| p.is_switch && p.target == party_index) {
            let name = self.player_party[party_index].display_name();
            self.messages.push(format!("{name} has already been\nselected."));
            return;
        }
        self.pending[slot] = Some(Action {
            side: Side::Player,
            slot,
            move_name: String::new(),
            target: party_index,
            // A switch carries the party index; the side is unused.
            target_side: Side::Player,
            is_switch: true,
            is_item: false,
            item: None,
        });
        self.bench_picking = false;
        self.after_action(dex, chart, slot);
    }

    /// The replacement a forced switch pulls in (Cmd_forcerandomswitch,
    /// battle_script_commands.c:6952-6985): a random mon that can fight,
    /// never the battler itself nor its partner — the doubles-only clause
    /// (`gBattlePartyIndexes[gBattlerTarget ^ 2]`). The dragged-out battler
    /// goes back to the bench so it can be sent out again.
    pub(super) fn force_switch(&mut self, side: Side, slot: usize, dex: &Pokedex) {
        let Some(reserve) = self.random_forced_replacement(side) else {
            self.native_but_it_failed();
            return;
        };
        let selected = forced_switch::Selection { side, slot, reserve };
        self.update_party_order_on_switch(selected);
        self.install_forced_replacement(selected, dex);
    }

    /// Standalone/eager commit. Game's live flow calls the same party helpers
    /// at its controller boundaries through replacement.rs.
    pub(super) fn install_forced_replacement(&mut self, selected: forced_switch::Selection, dex: &Pokedex) {
        let forced_switch::Selection { side, slot, reserve: pick } = selected;
        self.forced_departure_ability(side,slot);
        let incoming=match side {Side::Player=>self.player_party[pick].clone(),Side::Enemy=>self.enemy_bench[pick].clone()};
        self.install_selected_replacement(selected,incoming,false);
        if side==Side::Enemy {self.enemy_switch_pending[slot]=6;}
        let name=self.prefixed_battler_name(side,slot);
        self.messages.push(format!("{name} was\ndragged out!"));
        self.finish_forced_entry(side,slot,dex);
    }

    pub(super) fn forced_departure_ability(&mut self,side:Side,slot:usize)->bool {
        let outgoing=self.battler_mut(side,slot);
        if outgoing.mon.ability.as_deref()!=Some("NATURAL_CURE") {return false;}
        outgoing.status=StatusCondition::None;
        outgoing.mon.status=Some(StatusCondition::None);
        outgoing.toxic=0;
        true
    }

    /// switchindataupdate consumes the controller's copied battle data. The
    /// original party IDs and outgoing persistent row stay with their owners.
    pub(super) fn install_selected_replacement(&mut self,selected:forced_switch::Selection,incoming:Mon,baton:bool) {
        let forced_switch::Selection{side,slot,reserve}=selected;
        match side {
            Side::Player=>{
                self.store_battler(slot);
                self.slot_party_index[slot]=reserve;
                self.mark_sent_in(reserve);
            }
            Side::Enemy=>{
                self.enemy_bench[reserve]=self.enemy[slot].outgoing_party_mon();
                std::mem::swap(&mut self.enemy_party_slots[slot],&mut self.enemy_bench_slots[reserve]);
            }
        }
        self.install_battler(side,slot,DoubleBattler::switch_in(incoming),baton);
    }

    pub(super) fn finish_forced_entry(&mut self,side:Side,slot:usize,dex:&Pokedex) {
        self.spikes_bill_chain(side,slot,dex);
        if self.battler(side,slot).alive() {self.entry_abilities(side,slot);}
    }

    /// Explicit eager rule caller. Game's selection/controller return belongs
    /// to replacement/baton_pass; both paths share the data-install boundary.
    pub(super) fn baton_pass_switch(&mut self, side: Side, slot: usize, dex: &Pokedex) -> bool {
        let reserve = match side {
            Side::Player => (0..self.player_party.len()).find(|&i| self.player_bench_candidate(i)),
            Side::Enemy => self.choose_enemy_replacement(dex, slot),
        };
        let Some(reserve) = reserve else {return false;};
        self.forced_departure_ability(side, slot);
        self.update_party_order_on_switch(forced_switch::Selection {side, slot, reserve});
        let incoming = match side {
            Side::Player => self.player_party[reserve].clone(),
            Side::Enemy => self.enemy_bench[reserve].clone(),
        };
        self.install_selected_replacement(forced_switch::Selection {side, slot, reserve}, incoming, true);
        let name = self.battler(side, slot).mon.display_name();
        let text = if side == Side::Player {format!("Go! {name}!")}
            else {format!("{} sent out {name}!", self.trainer_name)};
        self.messages.push(text);
        if side == Side::Enemy {self.enemy_switch_pending[slot] = 6;}
        self.spikes_bill_chain(side, slot, dex);
        if self.battler(side, slot).alive() {self.entry_abilities(side, slot);}
        true
    }

    /// The switch-in SPIKES bill plus the walk `tryfaintmon_spikes` runs
    /// behind it (`Cmd_switchineffects`, battle_script_commands.c:4984-4990 →
    /// data/battle_scripts_1.s:3365-3370): the battler that lands on the
    /// spiked side pays `maxHP / ((5 - layers) * 2)` — 1/8, 1/6, 1/4 for one,
    /// two, three layers — and a mon the bill kills faints on the spot
    /// (`BattleScript_SpikesOnTargetFainted` → `BattleScript_HandleFaintedMon`),
    /// so the next standing bench mon steps in onto the same layers and is
    /// billed in turn. The walk stops at the first survivor; when the bench is
    /// empty the slot keeps the downed battler and the outcome check ends the
    /// battle.
    ///
    /// M949's singles caveat does not bite here: those lines have to reuse
    /// `Step::Faint`, which names the *active* battler, while the doubles
    /// builds every line from the mon's own name — so the switch-in that dies
    /// on the way in *is* announced, with the same bookkeeping `faint_pass`
    /// keeps for a slot it finds down, instead of being left standing on the
    /// field at 0 HP.
    pub(super) fn spikes_bill_chain(&mut self, side: Side, slot: usize, dex: &Pokedex) {
        let late_entry = self.battler(side, slot).truant_late_entry;
        loop {
            self.spikes_bill(side, slot, dex);
            if self.battler(side, slot).mon.hp > 0 {
                break;
            }
            let (name, species, level) = {
                let b = self.battler(side, slot);
                (
                    b.mon.display_name().to_string(),
                    b.mon.species.clone(),
                    b.mon.level,
                )
            };
            {
                let b = self.battler_mut(side, slot);
                b.fainted = true;
                b.faint_announced = true;
            }
            if !self.switch_spikes_faint_begin(dex, side, slot) {
                self.clear_departing_links(side,slot,false);
            }
            self.messages.push(format!("{name} fainted!"));
            match side {
                Side::Enemy => {
                    self.fainted_foes.push((species.clone(), level));
                    // `Cmd_getexp` runs at each faint of the cascade, inside
                    // the battle.
                    self.grant_faint_exp(dex, &species, level);
                }
                // The downed row takes the battle's own state (0 HP): the
                // session writes `player_party` back.
                Side::Player => self.store_battler(slot),
            }
            self.switch_spikes_moveend_immediate();
            if side==Side::Player && self.live_action_callbacks {
                self.pending_replacements[battler_index(side,slot)]=true;
                break;
            }
            match side {
                Side::Player => {
                    let Some(i) = (0..self.player_party.len())
                        .find(|&i| self.player_bench_candidate(i))
                    else {
                        break;
                    };
                    let mon = self.player_party[i].clone();
                    let name = mon.display_name().to_string();
                    self.update_party_order_on_switch(forced_switch::Selection {side, slot, reserve: i});
                    self.slot_party_index[slot] = i;
                    self.mark_sent_in(i);
                    self.install_battler(Side::Player,slot,DoubleBattler::switch_in(mon),false);
                    self.player[slot].truant_late_entry = late_entry;
                    self.messages.push(format!("Go, {name}!"));
                }
                Side::Enemy => {
                    let Some(i) = self.choose_enemy_replacement(dex, slot)
                    else {
                        break;
                    };
                    let name = self.enemy_bench[i].display_name().to_string();
                    self.install_enemy_from_bench(slot, i, false);
                    self.enemy[slot].truant_late_entry = late_entry;
                    // STRINGID_SWITCHINMON's opponent-side row.
                    self.messages
                        .push(format!("{} sent out {name}!", self.trainer_name));
                }
            }
        }
    }

    /// One bill — `Cmd_switchineffects`' spikes branch
    /// (battle_script_commands.c:4984-4990): `maxHP / ((5 - layers) * 2)`
    /// — 1/8, 1/6, 1/4 for one, two, three layers — charged to the battler
    /// that landed on that side.
    pub(super) fn spikes_bill(&mut self, side: Side, slot: usize, dex: &Pokedex) {
        self.clear_native_faint_marker(battler_index(side, slot));
        let Some(dmg) = self.spikes_entry_damage(side, slot, dex) else { return; };
        self.native_passive_hp_packet(i32::from(dmg));
        let name = self.battler(side, slot).mon.display_name().to_string();
        let b = self.battler_mut(side, slot);
        b.mon.hp = b.mon.hp.saturating_sub(dmg);
        self.messages.push(format!("{name} is hurt by SPIKES!"));
    }

    pub(super) fn spikes_entry_damage(&self, side: Side, slot: usize, dex: &Pokedex) -> Option<u16> {
        let layers = self.spikes[side_index(side)];
        if layers == 0 {
            return None;
        }
        // Cmd_switchineffects' gate (battle_script_commands.c:4971-4975): a
        // Flying-type or a LEVITATE holder walks over the spikes untouched —
        // and silent, since the ROM only skips the bill script (there is no
        // "unaffected by SPIKES" string in the game).
        if !firered_data::battle::spikes_catch(
            dex,
            self.battler(side, slot).mon.ability.as_deref(),
            &self.battler(side, slot).mon.type_ids,
        ) {
            return None;
        }
        let max = self.battler(side, slot).mon.max_hp;
        Some((max / ((5 - layers) as u16 * 2)).max(1))
    }

    pub(super) fn replace_fainted(&mut self, dex: &Pokedex) {
        if self.outcome.is_some() { return; }
        if self.live_action_callbacks {
            for id in 0..4 {let (side,slot)=battler_at(id);if !self.battler(side,slot).alive() {self.pending_replacements[id]=true;}}
            return;
        }
        // Original battler-index order is player-left, enemy-left,
        // player-right, enemy-right. Never reuse a currently occupied row.
        for (side, slot) in [(Side::Player, 0), (Side::Enemy, 0), (Side::Player, 1), (Side::Enemy, 1)] {
            self.native_global_target = battler_index(side, slot) as u8;
            if self.battler(side, slot).alive() { continue; }
            match side {
                Side::Player => {
                    let next = (0..self.player_party.len()).find(|&i|
                        self.player_bench_candidate(i));
                    let Some(i) = next else { self.native_absent[battler_index(side,slot)]=true;continue };
                    let mon = self.player_party[i].clone();
                    let name = mon.display_name().to_string();
                    self.update_party_order_on_switch(forced_switch::Selection {side, slot, reserve: i});
                    self.slot_party_index[slot] = i;
                    self.mark_sent_in(i);
                    self.install_battler(Side::Player,slot,DoubleBattler::switch_in(mon),false);
                    self.player[slot].truant_late_entry = true;
                    self.messages.push(format!("Go, {name}!"));
                },
                Side::Enemy => {
                    let next = self.choose_enemy_replacement(dex, slot);
                    let Some(i) = next else { self.native_absent[battler_index(side,slot)]=true;continue };
                    let name = self.enemy_bench[i].display_name().to_string();
                    self.install_enemy_from_bench(slot, i, false);
                    self.enemy[slot].truant_late_entry = true;
                    self.messages.push(format!("{} sent out {name}!", self.trainer_name));
                },
            }
            self.spikes_bill_chain(side, slot, dex);
            self.entry_abilities(side, slot);
            self.check_teams_lost();
            if self.outcome.is_some() { return; }
        }
    }

    /// HandleFaintedMon's mandatory party screen is a controller barrier,
    /// not a new turn action. Native battler IDs order simultaneous slots.
    pub(super) fn advance_required_replacements(&mut self,dex:&Pokedex) {
        // Live strike callbacks return before the ordinary menu sync.
        // The required party page must show committed HP, status and PP.
        for slot in 0..2 {self.store_battler(slot);}
        self.check_teams_lost();
        if self.outcome.is_some() {self.pending_replacements=[false;4];return;}
        for id in 0..4 {
            // HandleFaintedMonActions assigns Target even for scan rows
            // which do not dispatch a replacement script.
            self.native_global_target = id as u8;
            if self.request_required_replacement(dex, id) { return; }
        }
    }

    /// One BS_FAINTED party/controller request. The TryFinish scan changes
    /// Target before calling; an explicit HandleFaintedMon script does not.
    pub(super) fn request_required_replacement(&mut self, dex: &Pokedex, id: usize) -> bool {
        if !self.pending_replacements[id] { return false; }
        let (side, slot) = battler_at(id);
        if self.battler(side, slot).alive() { self.pending_replacements[id] = false; return false; }
        // The faint script has returned before HandleFaintedMon requests a
        // replacement. Residual callers still use the compatibility movie;
        // retire its retained OBJ at this same handoff, before GetMonData.
        self.faint_hidden[id] = true;
        if side == Side::Player {
            if (0..self.player_party.len()).any(|i| self.player_bench_candidate(i)) {
                self.forced_replacement_slot = Some(slot); self.bench_picking = true;
                self.bench_navigation = Default::default();
                self.bench_t = 0; self.cursor = 0; self.bench_msg = None;
                self.required_action_cursor = None; self.required_refusal = false; self.phase = DPhase::Resolve;
                self.open_required_party_transition(false);
                return true;
            }
            self.pending_replacements[id] = false; self.native_absent[id] = true; return false;
        }
        self.pending_replacements[id] = false;
        let Some(i) = self.choose_enemy_replacement(dex, slot) else { self.native_absent[id] = true; return false; };
        if self.start_fainted_replacement(forced_switch::Selection { side, slot, reserve: i }) { return true; }
        let name = self.enemy_bench[i].display_name().to_string();
        self.install_enemy_from_bench(slot, i, false);
        self.enemy[slot].truant_late_entry = true;
        self.messages.push(format!("{} sent out {name}!", self.trainer_name));
        self.spikes_bill_chain(side, slot, dex);
        if self.battler(side, slot).alive() { self.entry_abilities(side, slot); }
        self.check_teams_lost(); self.refresh_move_info(dex);
        true
    }

    /// SwitchInClearSetData: normal switches clear outgoing owners' marks;
    /// BATON PASS keeps incoming marks and refreshes opposing targets only.
    pub(super) fn install_battler(&mut self,side:Side,slot:usize,mut incoming:DoubleBattler,baton:bool)->DoubleBattler {
        if self.item_knocked_off(side, slot) { incoming.knocked_item = incoming.mon.held_item.take(); }
        self.mirror_move.clear(battler_index(side,slot));
        self.native_action_replaced(side,slot);
        self.native_absent[battler_index(side,slot)]=false;
        self.faint_hidden[battler_index(side,slot)]=false;
        if baton {
            let outgoing=self.battler(side,slot);
            // Native status2/status3 masks and copied DisableStruct fields.
            // Apply before spikes and entry abilities, never to a later
            // replacement if the intended receiver faints on entry.
            incoming.stages=outgoing.stages.clone();
            incoming.confusion=outgoing.confusion;
            incoming.focus_energy=outgoing.focus_energy;
            incoming.sub_hp=outgoing.sub_hp;
            incoming.trapped=outgoing.trapped;
            incoming.trapped_by=outgoing.trapped_by;
            incoming.cursed=outgoing.cursed;
            incoming.seeded=outgoing.seeded;
            incoming.seeded_by=outgoing.seeded_by;
            incoming.perish=outgoing.perish;
            incoming.rooted=outgoing.rooted;
            incoming.mud_sport=outgoing.mud_sport;
            incoming.water_sport=outgoing.water_sport;
            incoming.always_hit=outgoing.always_hit;
            incoming.sure_hit_by=outgoing.sure_hit_by;
        }
        self.clear_departing_links(side,slot,baton);
        for (target_side,target) in [(Side::Player,0),(Side::Enemy,0),(Side::Player,1),(Side::Enemy,1)] {
            let marked=self.battler_mut(target_side,target);
            if marked.always_hit>0 && marked.sure_hit_by==Some((side,slot)) {
                if !baton {marked.always_hit=0;marked.sure_hit_by=None;}
                else if target_side!=side {marked.always_hit=2;}
            }
        }
        let outgoing=std::mem::replace(self.battler_mut(side,slot),incoming);
        // The original SwitchInClearSetData clears global Current after
        // either an own switch or forced target switch; Chosen survives.
        self.current_move=None;
        self.native_move_result(0);
        outgoing
    }

    /// SwitchInClearSetData / FaintClearSetData: escape prevention stays
    /// attached to a BATON PASS source slot, but wraps and attraction end
    /// on every departure. Unrelated users' marks remain intact.
    pub(super) fn clear_departing_links(&mut self,side:Side,slot:usize,baton:bool) {
        for (target_side,target) in [(Side::Player,0),(Side::Enemy,0),(Side::Player,1),(Side::Enemy,1)] {
            let marked=self.battler_mut(target_side,target);
            if !baton && marked.trapped_by==Some((side,slot)) {marked.trapped=false;marked.trapped_by=None;}
            if marked.bound_by==Some((side,slot)) {marked.bound=0;marked.bound_by=None;marked.wrap_move=None;}
            if marked.infatuated_by==Some((side,slot)) {marked.infatuated=false;marked.infatuated_by=None;}
        }
    }

    /// Cmd_cleareffectsonfaint / FaintClearSetData (battle_main.c:2433).
    /// Keep battle-mon identity and ProtectStruct damage buckets: the ROM
    /// resets only the named flags, not the whole battler or protect struct.
    pub(super) fn clear_fainted_battler(&mut self,dex:&Pokedex,side:Side,slot:usize) {
        self.native_move_fainted(side, slot);
        self.mirror_move.clear(battler_index(side,slot));
        self.native_action_fainted(side,slot);
        self.clear_departing_links(side,slot,false);
        self.cancel_multi_turn(side,slot);
        let b=self.battler_mut(side,slot);
        b.status=StatusCondition::None;b.mon.status=Some(StatusCondition::None);
        b.stages=StatStages::default();
        b.entry_flags=Default::default();
        b.confusion=0;b.bound=0;b.wrap_move=None;b.bound_by=None;
        b.trapped=false;b.trapped_by=None;b.charge=0;b.flinched=false;
        b.recharging=false;b.infatuated=false;b.infatuated_by=None;
        b.rage=false;b.defense_curl=false;b.minimized=false;b.encored=None;b.encore_pos=0;b.encore_timer_start=0;
        b.taunted=0;b.tormented=false;b.disabled=None;
        b.imprison=false;b.snatch=false;b.magic_coat=false;b.transformed=false;
        // pre_transform and party_moves are persistence metadata, not STATUS2.
        b.picture_personality=None;b.protected=false;b.endured=false;b.helping_hand=false;
        b.protect_uses=0;b.sub_hp=0;b.focus_energy=false;
        b.mud_sport=false;b.water_sport=false;b.rooted=false;b.seeded=false;b.seeded_by=None;
        b.perish=0;b.nightmare=false;b.cursed=false;b.grudge=false;b.destiny_bond=false;
        b.stockpile=0;b.always_hit=0;b.sure_hit_by=None;b.toxic=0;
        b.truant_slack=false;b.truant_late_entry=false;b.foresight=false;b.yawn=0;
        b.flash_fire=false;b.choiced=None;b.first_turn=2;b.couldnt_move=false;
        b.last_move=None;b.last_printed_move=None;b.last_resulting_move=None;b.last_hit_move=None;b.last_hit_type=None;b.last_hit_by=None;
        if let Some(species)=dex.species(&b.mon.species) {
            b.mon.type_ids=species.types.iter().filter_map(|ty|dex.type_id(ty)).collect();
        }
    }
}

#[cfg(test)]
#[path = "tests/roar.rs"]
mod tests;
