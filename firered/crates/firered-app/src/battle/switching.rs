//! Switching for single battles and field menus.

use super::*;

impl Battle {


    /// The incoming battler's own `ABILITYEFFECT_ON_SWITCHIN` lines
    /// (battle_util.c:1748): the entry weather / TRACE texts plus INTIMIDATE.
    /// Only the fresh mon's ability fires — the one that was already out never
    /// re-fires (`apply_intimidate` at battle start is the two-sided form).
    /// INTIMIDATE drops one stage every time the bearer steps in, not just
    /// while the target sits at 0 (`BattleScript_IntimidateActivates`).
    pub(super) fn switchin_lines(&mut self, is_player: bool) -> Vec<String> {
        let mut out = self.switchin_ability_texts(is_player);
        let ability = if is_player {
            self.player.ability.clone()
        } else {
            self.enemy.ability.clone()
        };
        if ability.as_deref() == Some("INTIMIDATE") {
            out.extend(self.intimidate_drop(is_player));
        }
        out
    }

    /// The switch-in SPIKES bill (`Cmd_switchineffects`,
    /// src/battle_script_commands.c:4961-5000): `maxHP / ((5 - spikesAmount) * 2)`
    /// — 1/8, 1/6, 1/4 for one, two and three layers — minimum 1. Returns 0
    /// when the mon floats over the layer (FLYING-type or LEVITATE), what the
    /// ROM's own gate does (:4971-4975); it prints nothing in that case.
    pub(super) fn spikes_bill(&self, mon: &Mon, layers: u8, pokedex: &Pokedex) -> u16 {
        if layers == 0
            || !firered_data::battle::spikes_catch(pokedex, mon.ability.as_deref(), &mon.type_ids)
        {
            return 0;
        }
        // `spikesAmount` never tops the three layers `Cmd_trysetspikes` caps it at.
        (mon.max_hp / ((5 - layers.min(3)) as u16 * 2)).max(1)
    }

    /// The replacements `tryfaintmon_spikes` walks through: each standing
    /// party mon from slot 1 on lands on the spikes, pays the bill, and — if
    /// the bill kills it — faints on the spot, so the next one is billed in
    /// turn. HP is deducted exactly once per walked mon; the walk stops at the
    /// first survivor. The last entry is the mon that actually stays out — or,
    /// when the walk ran the party dry, the last one the bill took (the `died`
    /// flag is what tells the two apart, and a dry whole-party walk is a loss).
    ///
    /// Each entry is `(name, species, slot, bill, died)`. The name and species
    /// ride back for the site's own `tryfaintmon` beat — the walker never holds
    /// the field, so `Step::Faint`, which reads the active battler, would name
    /// whoever took its place (`BattleScript_SpikesOnFaintedBattler` →
    /// `tryfaintmon BS_FAINTED` → `BattleScript_FaintTarget`, the same script
    /// both sides run, data/battle_scripts_1.s:3371-3384). They are read here,
    /// while the walk still holds the walker: the slot that comes back is the
    /// one `AutoSwitchBackup` later moves the fallen lead into. The foe's half
    /// ([`Self::enemy_spikes_chain`]) reports the same data plus its `getexp`
    /// beats; a player's walked mon is the *loser* of the exchange, so it
    /// awards nothing.
    pub(super) fn backup_spikes_chain(&mut self, pokedex: &Pokedex) -> Vec<(String, String, usize, u16, bool)> {
        let mut out = Vec::new();
        for i in 1..self.party.len() {
            if self.party[i].hp == 0 || self.party[i].is_egg {
                continue;
            }
            let name = self.party[i].display_name().to_string();
            let species = self.party[i].species.clone();
            let dmg = self.spikes_bill(&self.party[i], self.enemy_spikes, pokedex);
            if dmg > 0 {
                self.party[i].hp = self.party[i].hp.saturating_sub(dmg);
            }
            let died = self.party[i].hp == 0;
            out.push((name, species, i, dmg, died));
            if !died {
                break;
            }
        }
        out
    }

    /// The foe's half of the same walk (`tryfaintmon_spikes`,
    /// data/battle_scripts_1.s:3365-3370): the trainer's queue instead of the
    /// party. The next queued mon steps in over the player's layers, pays the
    /// bill and — when the bill kills it — faints on the spot
    /// (`BattleScript_SpikesOnTargetFainted` → `BattleScript_HandleFaintedMon`),
    /// so the one behind it steps in onto the same spikes and is billed in
    /// turn. HP is deducted exactly once per walked mon and the walk stops at
    /// the first survivor. A killed mon is dropped from the queue and never
    /// sent out — it pays the bill and is gone. Its kill is still a faint on
    /// the books: `BattleScript_SpikesOnTargetFainted` runs `getexp` where the
    /// mon drops (data/battle_scripts_1.s:3365-3368), so `note_enemy_fainted`
    /// and `grant_faint_exp` run there too and the exp rides back per entry;
    /// its own `tryfaintmon` beat rides back with them, since the site has to
    /// announce a faint the display never watched land (`Step::FaintNamed`,
    /// which carries the name and species `Step::Faint` would read off the
    /// active battler). Each entry is `(name, species, bill, died, exp steps)`;
    /// the steps are empty for a mon that stood. The last entry is the mon that
    /// actually stays out — or, when the queue ran out, the last one the spikes
    /// took — and `self.enemy` holds it.
    ///
    /// Each walked mon steps in with the HP it carries — `switchindataupdate`
    /// copies the party row as it stands (data/battle_scripts_1.s:2874-2884),
    /// and the doubles bench entry keeps its HP the same way. The sites used to
    /// heal the pick to full first, which a bill that tops out at maxHP / 4 can
    /// never kill: the walk would have been dead code.
    pub(super) fn enemy_spikes_chain(&mut self, pokedex: &Pokedex) -> Vec<(String, String, u16, bool, Vec<Step>)> {
        let late_entry = self.enemy.hp == 0;
        let mut out = Vec::new();
        loop {
            // This legacy entry is also used by Roar. A live outgoing mon
            // is forced out randomly and remains in its original party slot;
            // only a faint (including a subsequent Spikes faint) asks the AI.
            let recall = self.enemy.hp != 0;
            let slot = if recall { self.force_enemy_replacement() }
                else { self.choose_enemy_replacement(pokedex) };
            let Some(slot) = slot else { break; };
            self.install_enemy_from_queue(slot, recall);
            let name = self.enemy.display_name().to_string();
            let species = self.enemy.species.clone();
            // A fresh mon takes the field, so the whole switch-in clear runs
            // (`Cmd_switchineffects` → `SwitchInClearSetData`); its own
            // primary status comes with it off the party row.
            self.switch_in_clear(false, false);
            self.enemy_truant_late_entry = late_entry;
            let dmg = self.spikes_bill(&self.enemy, self.player_spikes, pokedex);
            if dmg > 0 {
                self.enemy.hp = self.enemy.hp.saturating_sub(dmg);
            }
            let died = self.enemy.hp == 0;
            // `BattleScript_SpikesOnTargetFainted`'s own `getexp`
            // (data/battle_scripts_1.s:3365-3368): noted while `enemy` is still
            // the mon the bill took, and paid out as its own beats.
            let exp = if died {
                self.note_enemy_fainted();
                self.grant_faint_exp(pokedex)
            } else {
                Vec::new()
            };
            out.push((name, species, dmg, died, exp));
            if !died {
                break;
            }
        }
        out
    }

    /// `tryfaintmon`'s own tail (`BattleScript_HandleFaintedMon`,
    /// data/battle_scripts_1.s:3341-3390): the side that went down gets its
    /// faint beat, the SPIKES walk bands the replacement, and the battle ends
    /// when nobody is left to send. The strike's own damage blocks run this
    /// inline; the delayed FUTURE_SIGHT hit lands *outside* them and has to
    /// run it too (M1045 — the ROM's `BattleScript_MonTookFutureAttack` ends
    /// with `tryfaintmon BS_TARGET` / `checkteamslost`,
    /// data/battle_scripts_1.s:3473-3474).
    pub(super) fn faint_followup(&mut self, pokedex: &Pokedex, enemy_fainted: bool, steps: &mut Vec<Step>) {
        self.faint_tail(pokedex, enemy_fainted, true, true, steps);
    }

    pub(super) fn faint_tail(&mut self, pokedex: &Pokedex, enemy_fainted: bool, announce: bool, award_exp: bool, steps: &mut Vec<Step>) {
        if self.defer_single_faint(enemy_fainted, announce, steps) { return; }
        if self.player.hp==0 {self.player_minimized=false;}
        if self.enemy.hp==0 {self.enemy_minimized=false;}
        if enemy_fainted {
            if award_exp { self.note_enemy_fainted(); }
            if announce { steps.push(Step::Faint { enemy_fainted: true }); }
            // Residuals award experience in HandleFaintedMonActions before
            // checking either team's remaining members and sending replacements.
            if award_exp { steps.extend(self.grant_faint_exp(pokedex)); }
            if !self.is_trainer || self.enemy_queue.is_empty() {
                steps.push(Step::End(BattleOutcome::Won));
                return;
            }
            // SPIKES: `tryfaintmon_spikes` walks the trainer's queue
            // (data/battle_scripts_1.s:3365-3370) — a mon the bill kills
            // never takes the field, its own `tryfaintmon` beat still runs
            // where it drops, and the survivor's `switchineffects` line
            // follows its send-out (:2878-2884).
            let chain = self.enemy_spikes_chain(pokedex);
            let (doomed, survivor) = chain.split_at(chain.len().saturating_sub(1));
            for (name, species, dmg, _, exp) in doomed {
                if *dmg > 0 {
                    steps.push(Step::ShowText(format!("Foe {name} is hurt by SPIKES!")));
                }
                steps.push(Step::FaintNamed {
                    is_player: false,
                    name: format!("Foe {name}"),
                    species: species.clone(),
                });
                steps.extend(exp.iter().cloned());
            }
            if let Some((name, _, dmg, false, _)) = survivor.first() {
                steps.push(Step::EnemyDisplay { mon: Box::new(self.enemy.clone()), status: self.enemy_status, reset_hp: true });
                steps.push(Step::ShowText(format!(
                    "{} sent out {}!",
                    self.trainer_name, name
                )));
                if *dmg > 0 {
                    let foe = self.foe_name();
                    steps.push(Step::ShowText(format!("{foe} is hurt by SPIKES!")));
                } else {
                    for line in self.switchin_lines(false) {
                        steps.push(Step::ShowText(line));
                    }
                }
            } else {
                // The queue ran out on the spikes: the last walked mon died on
                // its own bill too, so its `tryfaintmon` beat still runs before
                // the battle ends (`BattleScript_SpikesOnFaintedBattler`,
                // data/battle_scripts_1.s:3371-3390).
                for (name, species, dmg, _, exp) in survivor {
                    if *dmg > 0 {
                        steps.push(Step::ShowText(format!("Foe {name} is hurt by SPIKES!")));
                    }
                    steps.push(Step::FaintNamed {
                        is_player: false,
                        name: format!("Foe {name}"),
                        species: species.clone(),
                    });
                    steps.extend(exp.iter().cloned());
                }
                steps.push(Step::End(BattleOutcome::Won));
            }
            return;
        }
        if announce { steps.push(Step::Faint { enemy_fainted: false }); }
        // A healthy backup takes over instead of a whiteout (FRLG: the next
        // party mon is sent out).
        if !self.party.iter().skip(1).any(|m| m.hp > 0 && !m.is_egg) {
            steps.push(Step::End(BattleOutcome::Lost));
            return;
        }
        let chain = self.backup_spikes_chain(pokedex);
        let (doomed, survivor) = chain.split_at(chain.len().saturating_sub(1));
        for (name, species, i, dmg, _) in doomed {
            if *dmg > 0 {
                steps.push(Step::ShowText(format!(
                    "{} is hurt by SPIKES!",
                    self.party[*i].display_name()
                )));
            }
            steps.push(Step::FaintNamed {
                is_player: true,
                name: name.clone(),
                species: species.clone(),
            });
        }
        if let Some((_, _, i, dmg, false)) = survivor.first() {
            steps.push(Step::AutoSwitchBackup { slot: *i });
            if *dmg > 0 {
                steps.push(Step::ShowText(format!(
                    "{} is hurt by SPIKES!",
                    self.party[*i].display_name()
                )));
            }
        } else {
            if let Some((name, species, i, dmg, true)) = survivor.first() {
                if *dmg > 0 {
                    steps.push(Step::ShowText(format!(
                        "{} is hurt by SPIKES!",
                        self.party[*i].display_name()
                    )));
                }
                steps.push(Step::FaintNamed {
                    is_player: true,
                    name: name.clone(),
                    species: species.clone(),
                });
            }
            steps.push(Step::End(BattleOutcome::Lost));
        }
    }

    /// Active player switch (battle menu / BATON_PASS foundation):
    #[allow(dead_code)] // wired to the battle UI from game.rs
    /// swaps the party lead with a healthy bench mon, resets the combat
    /// state and clears the outgoing mon's locks (perish/yawn/leech/bind/
    /// encore/disable/torment/rage/uproar/charge/cursed etc.). Returns an
    /// error for an invalid or fainted slot.
    pub fn try_switch(&mut self, idx: usize) -> Result<(), String> {
        self.try_switch_with(idx, false)
    }

    /// Mirror a `party.swap(0, idx)` into the slot bookkeeping: origin and
    /// sent_in follow their mons through the permutation.
    pub(super) fn track_swap(&mut self, idx: usize) {
        // Callers may append a declared reserve before starting a battle.
        // Every row must acquire an identity before its first permutation.
        while self.origin.len() < self.party.len() {
            self.origin.push(self.origin.len());
            self.sent_in.push(false);
        }
        if idx < self.origin.len() {
            self.origin.swap(0, idx);
            self.sent_in.swap(0, idx);
        }
        if !self.sent_in.is_empty() {
            self.sent_in[0] = true; // the incoming mon has now participated
        }
        if let Some(native) = &mut self.native_sendout {
            native.owner.state.party_indexes[0] = self.origin[0] as u8;
        }
    }

    /// Record a fainted enemy: species, level, and which game slots had
    /// entered battle by this point. Called at plan time before any queue
    /// refill replaces `enemy`.
    pub(super) fn note_enemy_fainted(&mut self) {
        let sent: Vec<usize> = (0..self.party.len())
            .filter(|s| self.sent_in[*s])
            .map(|s| self.origin[s])
            .collect();
        self.fainted_enemies
            .push((self.enemy.species.clone(), self.enemy.level, sent));
    }

    /// ResetSentPokesToOpponentValue (explicit SHIFT reset) includes the
    /// active slot even if absent; the per-opponent helper excludes it.
    pub(super) fn reset_single_sent_mons(&mut self, include_absent: bool) {
        self.sent_in.fill(false);
        if let Some(active) = self.sent_in.first_mut() {
            *active = include_absent || !self.single_absent[0];
        }
    }

    /// `SwitchInClearSetData` (src/battle_main.c:2329-2441) for the singles
    /// engine: everything a battler sheds when it takes the field, plus the
    /// marks the battler that just left was holding on its opponent
    /// (:2377-2384). `is_player` is the side *coming in* — in a 1v1 that is
    /// also the side that went out, which is what the cross-side clears key
    /// off. `baton_pass` applies the ROM's own whitelist for an
    /// `EFFECT_BATON_PASS` hand-off (:2362-2376, :2387-2392): stat stages,
    /// confusion, FOCUS_ENERGY, SUBSTITUTE, escape prevention and cursed
    /// survive, along with LEECH_SEED / always-hits / PERISH_SONG / ROOTED /
    /// the two sports on `statuses3`; everything else (ENCORE, DISABLE,
    /// TORMENT, TAUNT, STOCKPILE, NIGHTMARE, WRAPPED, …) goes. The outgoing
    /// mon's primary status never travels — it lives on the party row.
    pub(super) fn switch_in_clear(&mut self, is_player: bool, baton_pass: bool) {
        self.native_single_move_current(None);
        self.reset_single_form(is_player);
        self.transform.pictures[usize::from(!is_player)] = None;
        let id = usize::from(!is_player);
        self.clear_single_knocked_item_on_entry(id);
        self.single_history.landed[id] = None;
        self.single_history.resulting[id] = None;
        self.single_history.source[id] = None;
        self.single_history.mirror.clear(id);
        self.native_single_move_result(0);
        self.faint_hidden[usize::from(!is_player)]=false;
        self.substitute_picture[usize::from(!is_player)]=None;
        self.substitute_move_body[usize::from(!is_player)]=false;
        if is_player {self.player_first_turn=2;} else {self.enemy_first_turn=2;}
        // Cmd_switchineffects initializes the counter to 1; a voluntary
        // switch's end-turn pass changes it to 0 before its next action.
        if is_player {
            self.player_truant = self.player.ability.as_deref() == Some("TRUANT");
        } else {
            self.enemy_truant = self.enemy.ability.as_deref() == Some("TRUANT");
        }
        if is_player {
            // What the mon that just left was holding on the foe.
            self.enemy_love = 0;
            self.enemy_trapped = 0;
            self.enemy_wrap_move = None;
            if !baton_pass {
                self.enemy_locked = false;
                self.enemy_lock_player = 0;
            }
            // Its own volatile set (the baton-pass keepers last).
            self.player_love = 0;
            self.player_flinched = false;
            self.player_nightmare = false;
            self.player_stockpile = 0;
            self.player_taunted = 0;
            self.player_tormented = false;
            self.player_encore = None;
            self.player_encore_pos=0;self.player_encore_timer_start=0;
            self.native_chosen_move_positions[0]=Some(0);
            self.player_disabled = None;
            self.player_trapped = 0;
            self.player_wrap_move = None;
            self.player_yawn = 0;
            self.player_rage = false;
            self.player_uproar = 0;
            self.player_grudge = false;
            self.player_destiny = false;
            self.player_chargeup = None;
            self.player_charged = 0;
            self.player_imprison = false;
            self.player_last_move = None;
            self.player_last_printed_move = None;
            self.sketched = None;
            self.player_choiced = None;
            self.player_last_hit_type = None;
            self.player_flash_fire = false;
            self.player_foresight = false;
            self.player_magic_coat = false;
            self.player_snatch = false;
            self.player_protect = false;
            self.player_endure = false;
            self.player_recharging = false;
            self.player_recharge_move=None;
            self.player_transformed = false;
            self.player_fainted_transform = false;
            self.player_picture_personality = None;
            self.player_rampage = 0;
            self.forced_move = None;
            self.bide_phase = 0;
            self.bide_stored = 0;
            self.bide_lock = None;
            self.fury_count[0] = 0;
            self.rollout_count = 0;
            self.player_defense_curl = false;
            self.player_minimized = false;
            self.invuln_lock = None;
            self.invuln_phase = 2;
            if !baton_pass {
                self.player_confusion = 0;
                self.player_stages = StatStages::default();
                self.player_sub = 0;
                self.player_focus = false;
                self.player_cursed = false;
                self.player_locked = false;
                self.player_seeded = false;
                self.player_perish = 0;
                self.player_ingrain = false;
                self.player_mud_sport = 0;
                self.player_water_sport = 0;
                self.player_lock_enemy = 0;
            } else if self.player_lock_enemy > 0 {
                // `SwitchInClearSetData` (`src/battle_main.c:2354-2363`): refresh Lock-On /
                // Mind Reader to `STATUS3_ALWAYS_HITS_TURN(2)` so it survives this turn's end-of-turn tick.
                self.player_lock_enemy = 2;
            }
            self.player_status = primary_status(self.player.status);
        } else {
            self.player_love = 0;
            self.player_trapped = 0;
            self.player_wrap_move = None;
            if !baton_pass {
                self.player_locked = false;
                self.player_lock_enemy = 0;
            }
            self.enemy_love = 0;
            self.enemy_flinched = false;
            self.enemy_nightmare = false;
            self.enemy_stockpile = 0;
            self.enemy_taunted = 0;
            self.enemy_tormented = false;
            self.enemy_encore = None;
            self.enemy_encore_pos=0;self.enemy_encore_timer_start=0;
            self.native_chosen_move_positions[1]=Some(0);self.enemy_selected_move_slot=None;
            self.enemy_disabled = None;
            self.enemy_trapped = 0;
            self.enemy_wrap_move = None;
            self.enemy_yawn = 0;
            self.enemy_rage = false;
            self.enemy_uproar = 0;
            self.enemy_rollout_count = 0;
            self.fury_count[1] = 0;
            self.enemy_defense_curl = false;
            self.enemy_minimized = false;
            self.enemy_grudge = false;
            self.enemy_destiny = false;
            self.enemy_chargeup = None;
            self.enemy_charged = 0;
            self.enemy_imprison = false;
            self.enemy_last_move = None;
            self.enemy_last_printed_move = None;
            self.enemy_choiced = None;
            self.enemy_last_hit_type = None;
            self.enemy_flash_fire = false;
            self.enemy_foresight = false;
            self.enemy_magic_coat = false;
            self.enemy_snatch = false;
            self.enemy_protect = false;
            self.enemy_endure = false;
            self.enemy_recharging = false;
            self.enemy_recharge_move=None;
            self.enemy_transformed = false;
            self.enemy_picture_personality = None;
            self.enemy_transform_original = None;
            self.enemy_rampage = 0;
            self.enemy_forced_move = None;
            self.enemy_bide_phase = 0;
            self.enemy_bide_stored = 0;
            self.enemy_bide_lock = None;
            if !baton_pass {
                self.enemy_confusion = 0;
                self.enemy_stages = StatStages::default();
                self.enemy_sub = 0;
                self.enemy_focus = false;
                self.enemy_cursed = false;
                self.enemy_locked = false;
                self.enemy_seeded = false;
                self.enemy_perish = 0;
                self.enemy_ingrain = false;
                self.enemy_mud_sport = 0;
                self.enemy_water_sport = 0;
                self.enemy_lock_player = 0;
            } else if self.enemy_lock_player > 0 {
                self.enemy_lock_player = 2;
            }
            self.enemy_status = primary_status(self.enemy.status);
        }
    }

    pub fn try_switch_with(&mut self, idx: usize, keep_buffs: bool) -> Result<(), String> {
        self.install_player_switch(idx, keep_buffs)?;
        if !self.single_action_active() && !self.single_required_switch && !self.single_replacement_entry && !self.live_strike_execution {
            if let Some(line) = self.switchin_ability_texts(true).into_iter().next() {
                self.message = vec![line, String::new()];
            }
        }
        Ok(())
    }

    fn install_player_switch(&mut self, idx: usize, keep_buffs: bool) -> Result<(), String> {
        if idx == 0 || idx >= self.party.len() {
            return Err(format!("invalid slot {idx}"));
        }
        if self.party[idx].is_egg { return Err("An EGG can't battle!".into()); }
        if self.party[idx].hp == 0 {
            return Err(format!("slot {idx} has no HP"));
        }
        if self.player.ability.as_deref() == Some("NATURAL_CURE") {
            self.player_status = StatusCondition::None;
        }
        let packet = self.party[idx].clone();
        self.install_player_switch_packet(idx, packet, keep_buffs);
        Ok(())
    }

    /// Install the controller's frozen GetMonData reply, after its ack. The
    /// departure script already handled Natural Cure; faint replacement
    /// must not run that ability merely because it uses this same data path.
    pub(super) fn install_player_switch_packet(&mut self, idx: usize, packet: Mon, keep_buffs: bool) {
        // Write the outgoing mon's battle state back into the party slot: HP
        // and status as ever, plus the PP the battle spent and its held item
        // (a TRICK swap or an eaten berry) — a switched-out mon keeps both,
        // which is what the ROM's single party record gives for free. A
        // TRANSFORM copy is dropped here instead (the flag is cleared below,
        // and the ROM's battle mon is discarded on the way out).
        self.party[0].hp = self.player.hp;
        self.party[0].status = status_option(self.player_status);
        if !self.player_moves_are_transformed() {
            let live = self.player.moves.clone();
            sync_battle_pp_for_moves(&mut self.party[0], &live,Some(&self.studio_moves));
        }
        self.party[0].held_item = self.single_party_item(0);
        // Confusion stays on the battler through Baton Pass, independently
        // of either party row's primary status (switch_in_clear's whitelist).
        self.party.swap(0, idx);
        self.track_swap(idx);
        self.player = packet;
        self.switch_in_clear(true, keep_buffs);
        // PlayerHandleSwitchInAnim clears both menu cursors as the fresh mon
        // steps out — the action menu and the move list both reopen on slot 0
        // (battle_controller_player.c:2099-2100).
        self.cursor = 0;
        self.move_cursor = 0;
    }

    /// Restore the permanent identity for recall or Cmd_givecaughtmon.
    /// HP, primary status and item changes belong to the original party row.
    pub(super) fn enemy_party_mon(&self) -> Mon {
        let mut mon = self.enemy_transform_original.as_deref().cloned()
            .unwrap_or_else(|| self.enemy.clone());
        self.restore_enemy_form_types(&mut mon);
        if self.enemy_transform_original.is_none() {
            if let Some(sp) = firered_data::Pokedex::shared().species(&mon.species) {
                let usable: Vec<&String> = sp.abilities.iter().filter(|a| a.as_str() != "NONE").collect();
                mon.ability = match usable.len() {
                    0 => None,
                    1 => Some(usable[0].clone()),
                    _ => Some(usable[(mon.personality & 1) as usize].clone()),
                };
            }
        }
        mon.hp = self.enemy.hp;
        mon.status = status_option(self.enemy_status);
        mon.held_item = self.single_party_item(1);
        mon
    }

    pub(super) fn execute_player_switch_tail(&mut self,pokedex:&Pokedex,idx:usize,baton:bool)->Vec<Step> {
        if std::mem::take(&mut self.live_switch_cancelled) {return Vec::new();}
        let mut out=Vec::new();
    // The switch resolves now (BATON_PASS keeps the buffs).
    if self.player.hp > 0 {
        let _ = self.try_switch_with(idx, baton);
    } else if let Some(i) = self.party.iter().skip(1).position(|m| m.hp > 0).map(|k| k + 1) {
        let _ = self.try_switch_with(i, false);
    }
    out.push(Step::ShowText(format!("Go, {}!", self.player.display_name())));
    if self.single_action_active() {
        out.push(Step::SingleReplacementEntry {player: true});
        return out;
    }
    // The switch script's tail (`Cmd_switchineffects`,
    // battle_script_commands.c:4968-5016): the spikes branch claims the
    // switch-in — the mon pays for the layer and a mon that doesn't
    // survive it faints on the spot (`tryfaintmon_spikes` →
    // BattleScript_SpikesOnTargetFainted); otherwise the battler's own
    // ON_SWITCHIN ability runs instead (battle_util.c:1748).
    let dmg = self.spikes_bill(&self.player, self.enemy_spikes, pokedex);
    if dmg > 0 {
        let hp = self.player.hp.saturating_sub(dmg);
        self.player.hp = hp;
        self.party[0].hp = hp;
        out.push(Step::ShowText(format!(
            "{} is hurt by SPIKES!",
            self.player.display_name()
        )));
        if hp == 0 {
            out.push(Step::Faint { enemy_fainted: false });
            // `tryfaintmon_spikes` walks the replacements through the
            // same layers (data/battle_scripts_1.s:3341-3390): one the
            // bill kills faints on the spot
            // (`BattleScript_SpikesOnTargetFainted` →
            // `BattleScript_HandleFaintedMon`) and the next standing mon
            // is billed in turn. A killed replacement is billed but never
            // sent out — its own faint still runs where it drops, named
            // off the step (`Step::FaintNamed`) instead of off the mon
            // that took its place. The step below is the survivor's
            // send-out, so its own line follows it.
            let chain = self.backup_spikes_chain(pokedex);
            let (doomed, survivor) = chain.split_at(chain.len().saturating_sub(1));
            for (name, species, i, dmg, _) in doomed {
                if *dmg > 0 {
                    out.push(Step::ShowText(format!(
                        "{} is hurt by SPIKES!",
                        self.party[*i].display_name()
                    )));
                }
                // The same `tryfaintmon` beat the foe's walk gets
                // (`tryfaintmon BS_FAINTED` runs `BattleScript_FaintTarget`
                // on either side, data/battle_scripts_1.s:3376-3384),
                // ahead of the switch-out prompt and the send-out.
                out.push(Step::FaintNamed {
                    is_player: true,
                    name: name.clone(),
                    species: species.clone(),
                });
            }
            if let Some((_, _, i, dmg, false)) = survivor.first() {
                out.push(Step::AutoSwitchBackup { slot: *i });
                if *dmg > 0 {
                    out.push(Step::ShowText(format!(
                        "{} is hurt by SPIKES!",
                        self.party[*i].display_name()
                    )));
                }
            } else {
                // The walk ran dry: the last entry died on its own bill
                // too, so it still gets the pass every walked mon before
                // it gets (`BattleScript_SpikesOnFaintedBattler`,
                // data/battle_scripts_1.s:3371-3390) — hurt line, then
                // `tryfaintmon` — and only then the loss.
                if let Some((name, species, i, dmg, true)) = survivor.first() {
                    if *dmg > 0 {
                        out.push(Step::ShowText(format!(
                            "{} is hurt by SPIKES!",
                            self.party[*i].display_name()
                        )));
                    }
                    out.push(Step::FaintNamed {
                        is_player: true,
                        name: name.clone(),
                        species: species.clone(),
                    });
                }
                out.push(Step::End(BattleOutcome::Lost));
            }
        }
    } else {
        for line in self.switchin_lines(true) {
            out.push(Step::ShowText(line));
        }
    }
        out
    }

    /// Cmd_cleareffectsonfaint + FaintClearSetData (battle_main.c:2433).
    /// Runs after the faint-animation controller returns, before its caption.
    /// Do not run switch-in initialization: side effects, damage history and
    /// the transformed battle identity are not reset by the original command.
    pub(super) fn clear_effects_on_faint(&mut self, player: bool, pokedex: &Pokedex) {
        let id = usize::from(!player);
        self.single_history.landed[id] = None;
        self.single_history.resulting[id] = None;
        self.single_history.source[id] = None;
        self.single_history.mirror.clear(id);
        self.substitute_move_body[usize::from(!player)]=false;
        if player {
            self.player_status = StatusCondition::None;
            self.player.status = None;
            if let Some(row) = self.party.first_mut() { row.status = None; }
            self.player_toxic_turns = 0;
            self.player_first_turn = 2;
            self.player_truant = false;
            self.player_protect_uses = 0;
            self.player_flinched = false;
            self.player_couldnt_move = false;
            self.cursor = 0;
            self.move_cursor = 0;
            self.enemy_love = 0;
            self.enemy_locked = false;
            self.enemy_trapped = 0;
            self.enemy_wrap_move = None;
            self.player_love = 0;
            self.player_flinched = false;
            self.player_nightmare = false;
            self.player_stockpile = 0;
            self.player_taunted = 0;
            self.player_tormented = false;
            self.player_encore = None;
            self.player_encore_pos=0;self.player_encore_timer_start=0;
            self.native_chosen_move_positions[0]=Some(0);
            self.player_disabled = None;
            self.player_trapped = 0;
            self.player_wrap_move = None;
            self.player_yawn = 0;
            self.player_rage = false;
            self.player_uproar = 0;
            self.player_grudge = false;
            self.player_destiny = false;
            self.player_chargeup = None;
            self.player_charged = 0;
            self.player_imprison = false;
            self.player_last_move = None;
            self.player_last_printed_move = None;
            self.sketched = None;
            self.player_choiced = None;
            self.player_last_hit_type = None;
            self.player_flash_fire = false;
            self.player_foresight = false;
            self.player_magic_coat = false;
            self.player_snatch = false;
            self.player_protect = false;
            self.player_endure = false;
            self.player_recharging = false;
            self.player_recharge_move=None;
            self.player_fainted_transform |= self.player_transformed;
            self.player_transformed = false;
            self.player_picture_personality = None;
            self.player_rampage = 0;
            self.forced_move = None;
            self.bide_phase = 0;
            self.bide_lock = None;
            self.fury_count[0] = 0;
            self.rollout_count = 0;
            self.player_defense_curl = false;
            self.player_minimized = false;
            self.invuln_lock = None;
            self.invuln_phase = 2;
            self.player_confusion = 0;
            self.player_stages = StatStages::default();
            self.player_sub = 0;
            self.player_focus = false;
            self.player_cursed = false;
            self.player_locked = false;
            self.player_seeded = false;
            self.player_perish = 0;
            self.player_ingrain = false;
            self.player_mud_sport = 0;
            self.player_water_sport = 0;
            self.enemy_lock_player = 0;
        } else {
            self.enemy_status = StatusCondition::None;
            self.enemy.status = None;
            if let Some(original) = &mut self.enemy_transform_original { original.status = None; }
            self.enemy_toxic_turns = 0;
            self.enemy_first_turn = 2;
            self.enemy_truant = false;
            self.enemy_protect_uses = 0;
            self.enemy_flinched = false;
            self.enemy_couldnt_move = false;
            self.player_love = 0;
            self.player_locked = false;
            self.player_trapped = 0;
            self.player_wrap_move = None;
            self.enemy_love = 0;
            self.enemy_flinched = false;
            self.enemy_nightmare = false;
            self.enemy_stockpile = 0;
            self.enemy_taunted = 0;
            self.enemy_tormented = false;
            self.enemy_encore = None;
            self.enemy_encore_pos=0;self.enemy_encore_timer_start=0;
            self.native_chosen_move_positions[1]=Some(0);self.enemy_selected_move_slot=None;
            self.enemy_disabled = None;
            self.enemy_trapped = 0;
            self.enemy_wrap_move = None;
            self.enemy_yawn = 0;
            self.enemy_rage = false;
            self.enemy_uproar = 0;
            self.enemy_rollout_count = 0;
            self.fury_count[1] = 0;
            self.enemy_defense_curl = false;
            self.enemy_minimized = false;
            self.enemy_grudge = false;
            self.enemy_destiny = false;
            self.enemy_chargeup = None;
            self.enemy_charged = 0;
            self.enemy_imprison = false;
            self.enemy_last_move = None;
            self.enemy_last_printed_move = None;
            self.enemy_choiced = None;
            self.enemy_last_hit_type = None;
            self.enemy_flash_fire = false;
            self.enemy_foresight = false;
            self.enemy_magic_coat = false;
            self.enemy_snatch = false;
            self.enemy_protect = false;
            self.enemy_endure = false;
            self.enemy_recharging = false;
            self.enemy_recharge_move=None;
            self.enemy_transformed = false;
            self.enemy_picture_personality = None;
            self.enemy_rampage = 0;
            self.enemy_forced_move = None;
            self.enemy_bide_phase = 0;
            self.enemy_bide_lock = None;
            self.enemy_confusion = 0;
            self.enemy_stages = StatStages::default();
            self.enemy_sub = 0;
            self.enemy_focus = false;
            self.enemy_cursed = false;
            self.enemy_locked = false;
            self.enemy_seeded = false;
            self.enemy_perish = 0;
            self.enemy_ingrain = false;
            self.enemy_mud_sport = 0;
            self.enemy_water_sport = 0;
            self.player_lock_enemy = 0;
        }
        if self.pending_defrost_icon == Some(player) { self.pending_defrost_icon = None; }
        let mon = if player { &mut self.player } else { &mut self.enemy };
        if let Some(species) = pokedex.species(&mon.species) {
            mon.type_ids = species.types.iter().filter_map(|t| pokedex.type_id(t)).collect();
        }
    }

    /// The switch-menu refusals beyond the party's own HP/slot checks
    /// (`TrySwitchInPokemon`, src/battle_main.c:3200-3207): the mon on the
    /// field can't be recalled while WRAPPED / escape-prevented / ROOTED
    /// (`gText_PkmnCantSwitchOut`), and the foe's SHADOW_TAG / ARENA_TRAP
    /// (grounded target only) / MAGNET_PULL (Steel target only) pin it
    /// (`gText_PkmnsXPreventsSwitching`).
    pub(super) fn switch_refusal(&self) -> Option<String> {
        if self.player_trapped > 0 || self.player_locked || self.player_ingrain {
            return Some(format!("{} can't be switched\nout!", self.player.display_name()));
        }
        let pinned = abilities::prevents_switch(
            self.enemy.ability.as_deref(),
            self.player.ability.as_deref(),
            self.is_type(&self.player, self.flying_type_id),
            self.is_type(&self.player, self.steel_type_id),
        );
        pinned.then(|| {
            format!(
                "{}'s {}\nprevents switching!",
                self.foe_name(),
                self.enemy.ability.as_deref().unwrap_or("")
            )
        })
    }
}
