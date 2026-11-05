use super::*;

impl FireRedGame {
    /// A sleeping SNORLAX (Route12/Route16 EventScript_Snorlax): without the
    /// POKé FLUTE it just snores; with it, YES wakes the beast into a Lv30
    /// wild battle and marks it off the map either way.
    pub(super) fn snorlax_interact(&mut self) {
        if !self.story_flags.iter().any(|f| f == "poke_flute") {
            self.dialogue = Some(Dialogue::new(
                "A POKéMON is sprawled out in\na deep and comfortable slumber.",
            ));
            return;
        }
        self.pending_choice = Some(ChoiceAction::Snorlax);
        self.dialogue = Some(Dialogue::with_choice(
            "Want to use the POKé FLUTE?",
            &["YES", "NO"],
        ));
    }

    /// SNORLAX's answer: YES plays the flute, hides the beast and drops the
    /// player into the special wild battle (setwildbattle SPECIES_SNORLAX, 30).
    pub(super) fn snorlax_answer(&mut self, yes: bool) {
        if !yes {
            return;
        }
        let map = self.map.name().to_string();
        // FLAG_HIDE_ROUTE_12/16_SNORLAX (the beast leaves) plus the
        // FLAG_WOKE_UP_* marker its scripts branch on (Route 11's binoculars
        // read FLAG_WOKE_UP_ROUTE_12_SNORLAX, Route11_EastEntrance_2F/scripts.inc:9).
        self.set_flag(&format!("FLAG_HIDE_{}_SNORLAX", match map.as_str() {
            "Route12" => "ROUTE_12",
            _ => "ROUTE_16",
        }));
        self.story_flags.push(match map.as_str() {
            "Route12" => "woke_up_route12_snorlax".to_string(),
            _ => "woke_up_route16_snorlax".to_string(),
        });
        self.pending_snorlax_aftermath = true;
        self.dialogue = Some(Dialogue::new(&format!(
            "{} played the POKé FLUTE.\nSNORLAX woke up!",
            self.player_name
        )));
        self.queue_field_wild_battle(("SNORLAX".to_string(), 30), true);
    }

    /// The Cell Separation System (Route25_SeaCottage_EventScript_Computer →
    /// RunCellSeparator): frees BILL and swaps the POKéMON-shaped sprite for
    /// the human one. The PC's own script runs the scene since M757 — the
    /// camera pan (`special SpawnCameraObject` + `applymovement
    /// LOCALID_CAMERA`), the teleporter task and Bill's walk-out are all in it —
    /// so this hand-written version is the fallback for a corpus that does not
    /// carry it. Like that script it stops at the separator (M754): the S.S.
    /// TICKET and BILL's thanks belong to his `BillGiveSSTicket` branch, which
    /// runs when the player talks to him next.
    pub(super) fn bill_pc_interact(&mut self) {
        // `Route25_SeaCottage/scripts.inc:144-151`: with the S.S. TICKET in
        // hand the PC opens BILL's favorite-mon list
        // (`…_Text_BillsFavoriteMonList`, row in `story_text`); with
        // `BILL_IN_TELEPORTER` up (`FLAG_TEMP_2`, scripts.inc:1) the separator
        // runs; before that the machine just shows the teleporter.
        if self.has_flag("FLAG_GOT_SS_TICKET") {
            self.dialogue = Some(Dialogue::new("BILL's favorite POKéMON list!"));
            return;
        }
        if !self.has_flag("FLAG_TEMP_2") {
            self.dialogue = Some(Dialogue::new("A teleporter is displayed."));
            return;
        }
        // `RunCellSeparator`'s own head: `clearflag BILL_IN_TELEPORTER`,
        // `setflag FLAG_HELPED_BILL_IN_SEA_COTTAGE`, then the sprite swap —
        // and no ticket (that is `BillGiveSSTicket`'s own row).
        self.clear_flag("FLAG_TEMP_2");
        // The map's own scripts read the ROM's flags (M586): its OnTransition
        // re-shows the POKéMON-shaped BILL while `FLAG_HELPED_BILL_IN_SEA_
        // COTTAGE` is down, and swaps his pose once `FLAG_GOT_SS_TICKET` is up
        // (Route25_SeaCottage/scripts.inc:14-17).
        self.set_flag("FLAG_HELPED_BILL_IN_SEA_COTTAGE");
        self.clear_flag("FLAG_HIDE_BILL_HUMAN_SEA_COTTAGE");
        self.set_flag("FLAG_HIDE_BILL_CLEFAIRY");
        self.set_flag("FLAG_HIDE_NUGGET_BRIDGE_ROCKET");
        self.dialogue = Some(Dialogue::new(
            "Initiated the TELEPORTER's Cell\nSeparation System!",
        ));
    }

    /// Day-Care interactions: deposit the last party mon, pick it up with
    /// the stored steps converted to EXP (FRLG rules). The Four Island
    /// day-care runs two slots (DAYCARE_MON_COUNT) — deposits fill the
    /// first empty one, pickups take the first occupied.
    pub(super) fn daycare_interact(&mut self) {
        let two_slot = self.map.name() == "FourIsland_PokemonDayCare";
        let first_empty = if two_slot {
            self.daycare_four_island.is_none()
        } else {
            self.daycare.is_none()
        };
        if (first_empty || (two_slot && self.daycare2.is_none())) && self.party.len() > 1 {
            let slot = match self.store_daycare_party_mon(self.party.len() - 1) {
                Ok(slot) => slot,
                Err(error) => { self.daycare_service_failure(error); return; }
            };
            if !two_slot {
                self.daycare = Some(slot);
            } else if first_empty {
                self.daycare_four_island = Some(slot);
            } else {
                self.daycare2 = Some(slot);
            }
            self.notice = Some("Deposited at the Day-Care! (¥100 per level)".into());
            return;
        }
        if self.party.len() >= 6 {
            self.notice = Some("Your POKéMON party is full.".into());
            return;
        }
        let second = two_slot && first_empty;
        let boarded = if !two_slot {
            self.daycare.take()
        } else if second {
            self.daycare2.take()
        } else {
            self.daycare_four_island.take()
        };
        let Some(slot) = boarded else {
            self.notice = Some("Deposit needs at least two mons!".into());
            return;
        };
        match self.settle_pickup_with_fee(slot) {
            Ok((mon, levels, fee)) => {
                self.notice = Some(format!("Your {} grew {} levels! Fee ¥{}", mon.species, levels, fee));
                self.party.push(mon);
                if two_slot && !second {
                    self.daycare_four_island = self.daycare2.take();
                }
            }
            Err(slot) if !two_slot => self.daycare = Some(slot),
            Err(slot) if second => self.daycare2 = Some(slot),
            Err(slot) => self.daycare_four_island = Some(slot),
        }
    }

    /// The boarded mon a special's `VAR_0x8004` names: 0 is the first slot, 1
    /// the second (`daycare->mons[slotId]`). Cloned so the caller can mutate
    /// the game while holding it.
    pub(super) fn daycare_slot(&self, which: u16) -> Option<firered_data::DaycareSlot> {
        if which == 0 {
            self.daycare_four_island.clone()
        } else {
            self.daycare2.clone()
        }
    }

    pub(super) fn daycare_levels_gained(&self, slot: &firered_data::DaycareSlot) -> u32 {
        u32::from(slot.levels_gained(&self.pokedex))
    }

    /// The fallback interaction uses the same rules as the original script
    /// specials. A declined payment must not add EXP or alter the held mon.
    pub(super) fn settle_pickup_with_fee(
        &mut self,
        slot: firered_data::DaycareSlot,
    ) -> Result<(firered_data::Mon, u32, u32), firered_data::DaycareSlot> {
        let levels = self.daycare_levels_gained(&slot);
        let fee = slot.cost(&self.pokedex);
        if self.money < fee {
            self.notice = Some(format!("Fee is ¥{} — not enough!", fee));
            return Err(slot);
        }
        let mon = match self.withdraw_daycare_mon(&slot) {
            Ok(mon) => mon,
            Err(error) => { self.daycare_service_failure(error); return Err(slot); }
        };
        self.money -= fee;
        Ok((mon, levels, fee))
    }

    /// field_specials.c:679-719: 100 random native-species attempts, then a
    /// downward search. Persist the native ID; National order is only the
    /// Pokédex flag lookup, represented here by each canonical seen name.
    pub(super) fn sample_selphy_request(&mut self) {
        const REQUEST: &str = "VAR_RESORT_GORGEOUS_REQUESTED_MON";
        let wanted = self.vars.get(REQUEST);
        if wanted == 0 || wanted == 0xffff {
            if self.dex_seen.is_empty() {
                self.note_script_gap("SampleResortGorgeousMonAndReward: no seen species");
                return;
            }
            let dex = &self.pokedex;
            let dex_seen = &self.dex_seen;
            let seen = |raw: u16| dex.native_species_name(raw)
                .filter(|name| dex.species(name).is_some()
                    && dex_seen.iter().any(|s| s == *name))
                .map(|_| raw);
            let mut raw = 1u16;
            let mut selected = None;
            for _ in 0..100 {
                raw = self.rng.next(411) as u16 + 1;
                if let Some(species) = seen(raw) { selected = Some(species); break; }
            }
            if selected.is_none() {
                for _ in 0..411 {
                    if let Some(species) = seen(raw) { selected = Some(species); break; }
                    raw = if raw == 1 { 411 } else { raw - 1 };
                }
            }
            let Some(species) = selected else {
                self.note_script_gap("SampleResortGorgeousMonAndReward: invalid seen species");
                return;
            };
            self.vars.set(REQUEST, species);
            let reward = if self.rng.next(100) >= 30 { "ITEM_LUXURY_BALL" } else {
                ["ITEM_BIG_PEARL", "ITEM_PEARL", "ITEM_STARDUST", "ITEM_STAR_PIECE",
                    "ITEM_NUGGET", "ITEM_RARE_CANDY"][self.rng.next(6) as usize]
            };
            self.vars.set("VAR_RESORT_GORGEOUS_REWARD", firered_data::ItemDb::shared()
                .index_of(reward.trim_start_matches("ITEM_")).unwrap_or(0) as u16);
            self.vars.set("VAR_RESORT_GOREGEOUS_STEP_COUNTER", 0);
        }
        self.script_strings[0] = self.pokedex.native_species_name(self.vars.get(REQUEST))
            .unwrap_or_default().to_string();
    }

    pub(super) fn tick_selphy_request_steps(&mut self) {
        if self.vars.get("VAR_RESORT_GORGEOUS_REQUESTED_MON") != 0 {
            let steps = self.vars.get("VAR_RESORT_GOREGEOUS_STEP_COUNTER").wrapping_add(1);
            if steps >= 250 {
                self.vars.set("VAR_RESORT_GORGEOUS_REQUESTED_MON", 0xffff);
                self.vars.set("VAR_RESORT_GOREGEOUS_STEP_COUNTER", 0);
            } else {
                self.vars.set("VAR_RESORT_GOREGEOUS_STEP_COUNTER", steps);
            }
        }
    }

}
