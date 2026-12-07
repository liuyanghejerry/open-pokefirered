use super::*;

impl FireRedGame {
    /// GenerateWildMon executes before the battle transition. Keep the
    /// enemy intact while VBlank continues to advance the shared stream.
    pub(super) fn create_field_wild_mon(&mut self, species: &str, level: u8, slot: usize) -> firered_data::Mon {
        let chamber = (species == "UNOWN")
            .then(|| firered_data::unown::chamber_of_map(self.map.name())).flatten();
        let personality = if let Some(chamber) = chamber {
            // UNOWN reuses the field slot and rolls high word first.
            firered_data::unown::roll_unown_personality(chamber, slot, &mut self.rng)
        } else {
            // GenerateWildMon -> CreateMonWithNature: target nature,
            // then Random32 low word first until the PID matches.
            let nature = self.rng.next(25);
            loop {
                let lo = self.rng.next(0x1_0000);
                let p = lo | (self.rng.next(0x1_0000) << 16);
                if p % 25 == nature { break p; }
            }
        };
        // CreateBoxMon follows either PID path with two packed IV words.
        let lo = self.rng.next(0x1_0000);
        let hi = self.rng.next(0x1_0000);
        let ivs = [
            (lo & 31) as u8, ((lo >> 5) & 31) as u8, ((lo >> 10) & 31) as u8,
            (hi & 31) as u8, ((hi >> 5) & 31) as u8, ((hi >> 10) & 31) as u8,
        ];
        let growth = self.pokedex.growth();
        let moves = growth.initial_moveset_at_level(species, level);
        let mut mon = firered_data::Mon::new_with_ivs(&self.pokedex, species, level, &moves, ivs);
        mon.apply_personality(personality, &self.pokedex);
        mon.ot_id = self.trainer_id;
        mon.shiny = mon.shiny_value() < 8;
        mon
    }

    /// Snapshot the effective native GET_CAUGHT state for the catch script.
    /// Both ordinary and roaming wild battles reach the same
    /// trysetcaughtmondexflags/displaydexinfo commands. Refresh this snapshot
    /// when the opening publishes Seen; JSON folds its three mirrors into one.
    pub(super) fn initialize_capture_dex(battle: &mut Battle, seen: &[String], caught: &[String]) {
        battle.caught_species = caught.iter()
            .filter(|species| seen.contains(species)).cloned().collect();
        battle.caught_new_dex = !battle.caught_species.contains(&battle.enemy.species);
    }

    /// Build the wild (or safari) battle screen from a fired encounter.
    /// Called by the intro-blink completion frame (M270).
    #[inline(never)]
    pub(super) fn start_wild_battle(&mut self, species: &str, level: u8) {
        #[cfg(target_os = "none")]
        {
            self.registry.prune_except(&[]);
            if self.native_field_message.idle_and_unmapped() {
                let _ = self.native_retire_inactive_field_message_window();
            }
        }
        self.trainer_party_ot_pending=false;
        self.rematch_battle_callback = false;
        // Battle palette loading replaces the Sweet Scent field palette.
        self.sweet_scent=None;
        // A battle restarts the field-poison clock (`ClearPoisonStepCounter`,
        // src/battle_setup.c:206): the next poisoned step after the battle is
        // five steps away, not one.
        self.vars.set("VAR_POISON_STEP_COUNTER", 0);
        self.wild_encounter.reset();
        // `PlayBattleBGM` → `GetBattleBGM`'s wild branch: MUS_VS_WILD
        // (src/pokemon.c:5850-5883, `PlayBattleBGM` 5880-5887) — a
        // `StartLegendaryBattle` (M577) swaps in the species' own theme
        // instead (src/battle_setup.c:349-373).
        let legendary = std::mem::take(&mut self.legendary_battle);
        let marowak_event = std::mem::take(&mut self.pending_marowak);
        let ghost_concealed = self.bag.count("SILPH_SCOPE")==0 && (marowak_event || matches!(self.map.name(),
            "PokemonTower_1F"|"PokemonTower_2F"|"PokemonTower_3F"|"PokemonTower_4F"|"PokemonTower_5F"|"PokemonTower_6F"|"PokemonTower_7F"));
        if !legendary {
            self.sfx.bgm(firered_data::sfx::MUS_VS_WILD);
        } else {
            // The special already started this song before its transition.
            // Retain a fallback for standalone injected legendary fixtures,
            // without restarting the real scene's same song at battle init.
            let music = Self::legendary_battle_music(species);
            if self.sfx.current_bgm() != Some(music) { self.sfx.bgm(music); }
        }
        self.fade_level = 0.0;
        let event_mon = self.prepared_enemy_mon.take().filter(|m| m.species == species && m.level == level);
        let precreated = event_mon.is_some();
        // Slot-less calls are debug/test injections; real land encounters
        // always carry their chosen slot through pending_encounter_slot.
        let slot = self.pending_encounter_slot.take().unwrap_or(0);
        let (seed, ivs) = if let Some(m) = event_mon.as_ref() {
            (m.personality, m.ivs)
        } else {
            let m = self.create_field_wild_mon(species, level, slot);
            (m.personality, m.ivs)
        };
        let terrain_id = self.battle_terrain(None).id();
        let map_weather = self.map.instance_battle_weather(self.field_weather);
        let (animation, entry) = self.battle_intro_terrain(None);
        #[cfg(target_os = "none")]
        if self.encounter_intro.is_none() && self.map.can_suspend_during_battle() {
            self.map.release_heap_buffers();
        }
        let mut b = if self.safari_active {
            self.alloc_safari_battle_boxed(species, level, seed, ivs)
        } else {
            self.alloc_wild_battle_boxed(species, level, seed, ivs)
        };
        if let Some(mon) = event_mon { b.enemy = mon; }
        b.marowak_event=marowak_event;
        b.ghost_concealed=ghost_concealed;
        b.ghost_battle=marowak_event || ghost_concealed;
        // DoGhostBattle / StartMarowakBattle conceal the physical party name.
        // Type255 restores the species name at the reveal callback.
        if b.ghost_battle {b.enemy.nickname="GHOST".into();}
        // The catch script's own two facts, decided while the caller still
        // owns the state (`BattleScript_SuccessBallThrow`, data/
        // battle_scripts_2.s:78-95): whether the species is new to the Pokédex
        // (`trysetcaughtmondexflags` skips the line otherwise), and — when the
        // party is full — the line `givecaughtmon` prints for the PC box the
        // mon will land in (`SendMonToPC`'s own search, done here so the
        // sentence and the placement name the same box).
        if let Some(draft)=&self.studio_scene_draft{b.studio_animations=draft.animations.clone();b.studio_moves=draft.moves.iter().map(|m|(m.record.name.clone(),(m.record.clone(),m.animation_source.clone()))).collect();}
        self.pending_catch_box = None;
        if self.party.len() >= 6 {
            if let Some(entry) = self.pc_catch_destination() {
                let (slot, name) = entry;
                let pc = if self.flags.get("FLAG_SYS_NOT_SOMEONES_PC") == Some(true) {
                    "BILL'S PC"
                } else {
                    "Someone's PC"
                };
                b.transfer_line = Some(format!(
                    "{species} was transferred to\n{pc}.\nIt was placed in\nBOX \u{201C}{name}.\u{201D}"
                ));
                self.pending_catch_box = Some(slot);
            } else {
                b.transfer_line = Some(format!(
                    "{species} could not be sent to the PC!\nThe PC is full!"
                ));
            }
        }
        // A wild mon's moveset is its species' own: `CreateMon` +
        // `GiveBoxMonInitialMoveset` (src/pokemon.c:1861, :2265) run the
        // level-up learnset in order, skip a move the mon already knows and
        // drop the first slot once four are held — the last four *distinct*
        // rows. The battle builder's placeholder TACKLE is for the unit
        // tests' hand-made battles; an encounter must carry the real thing
        // (M591: the gym answer is a caught ODDISH's ABSORB — a Tackle-only
        // Oddish is useless, and the ball copies whatever the battle's mon
        // knew). M1011 measured the rule on the ROM's own KAKUNA L9 (wild,
        // Pattern Bush: a single HARDEN) — the raw learnset tail this used to
        // take handed out two.
        let growth = self.pokedex.growth();
        let learned = growth.initial_moveset_at_level(species, level);
        let tail: Vec<String> = learned.iter().map(|m| (*m).to_string()).collect();
        if !precreated && !tail.is_empty() {
            b.enemy.moves = tail
                .iter()
                .map(|m| {
                    let pp = self.pokedex.move_(m).map(|mv| mv.pp).unwrap_or(5);
                    (m.clone(), pp)
                })
                .collect();
        }
        b.badges = self.badge_boosts();
        b.terrain = terrain_id;
        // LEGENDARY_FRLG: CHECK_BAD_MOVE | CHECK_VIABILITY | TRY_TO_FAINT
        // (battle_ai_script_commands.c:349), retaining wild/catch identity.
        if legendary { b.ai_flags = 7; }
        if !precreated {
            b.enemy.apply_personality(seed, &self.pokedex);
            b.enemy.ot_id = self.trainer_id;
            b.enemy.shiny = b.enemy.shiny_value() < 8;
        }
        b.bag = self.bag.clone();
        b.anim_on = self.battle_anim;
        self.stamp_battle_loss_context(&mut b);
        b.set_map_weather(map_weather);
        if self.tutorial_battle { b.enable_old_man_tutorial(); }
        let seen_flags = if self.tutorial_battle {
            firered_data::battle_seen::OLD_MAN_TUTORIAL
        } else if b.ghost_battle {
            firered_data::battle_seen::GHOST | if ghost_concealed {0} else {firered_data::battle_seen::GHOST_UNVEILED}
        } else if legendary {
            firered_data::battle_seen::LEGENDARY | firered_data::battle_seen::LEGENDARY_FRLG
        } else if self.safari_active {
            firered_data::battle_seen::SAFARI
        } else { 0 };
        // Persist the builder's actual flags before its local legendary
        // setup identity is lost. self.legendary_battle was consumed above.
        b.enable_native_single_sendout(seen_flags);
        if !b.connect_native_wild_opening(animation, entry, crate::battle_sendout::NativeFlags(seen_flags)) {
            self.native_field_tasks.reset();
            // Special controllers retain their own opening until their scripts
            // migrate; ordinary encounters register at DrawTrainers below.
            if firered_data::battle_seen::intro_draw_sets_seen(seen_flags,1,0) {
                self.dex_see_with_personality(&b.enemy.species,b.enemy.personality);
            }
        }
        Self::initialize_capture_dex(&mut b, &self.dex_seen, &self.dex_caught);
        b.set_enigma_berry(self.enigma_berry.clone());
        b.rng = self.rng.clone();
        b.turn_actions = std::mem::take(&mut self.battle_actions);
        self.battle = Some(b);
    }

    #[inline(never)]
    fn alloc_safari_battle_boxed(
        &self,
        species: &str,
        level: u8,
        seed: u32,
        ivs: [u8; 6],
    ) -> Box<Battle> {
        let mut s = Battle::new_safari_boxed(
            &self.pokedex,
            self.party.clone(),
            species,
            level,
            seed,
            ivs,
        );
        s.safari_steps_left = self.safari_steps;
        s
    }

    #[inline(never)]
    fn alloc_wild_battle_boxed(
        &self,
        species: &str,
        level: u8,
        seed: u32,
        ivs: [u8; 6],
    ) -> Box<Battle> {
        Battle::new_with_ivs_boxed(
            &self.pokedex,
            self.party.clone(),
            species,
            level,
            seed,
            ivs,
        )
    }

    /// InitRoamer (roamer.c): spawn the roaming beast after the Network
    /// Machine scene — the species follows the starter pick, level 50,
    /// random IVs, starting on a random route in the Kanto network.
    pub(super) fn init_roamer(&mut self) {
        // GetStarterSpeciesById reads VAR_STARTER_MON, clamping invalid
        // choices to index 0 (BULBASAUR). Legacy marker order, including
        // starter_chosen, must not select the roaming species.
        let starter = starter_species_by_id(self.vars.get("VAR_STARTER_MON"))
            .unwrap_or("BULBASAUR");
        let species = firered_data::roamer::roamer_species(starter).to_string();
        // CreateBoxMon: Random32 low word then high word, followed by
        // two Random() words containing three IVs each.
        let lo = self.rng.next(0x1_0000);
        let hi = self.rng.next(0x1_0000);
        let personality = lo | (hi << 16);
        let iv_lo = self.rng.next(0x1_0000);
        let iv_hi = self.rng.next(0x1_0000);
        let ivs = [
            (iv_lo & 31) as u8, ((iv_lo >> 5) & 31) as u8,
            ((iv_lo >> 10) & 31) as u8, (iv_hi & 31) as u8,
            ((iv_hi >> 5) & 31) as u8, ((iv_hi >> 10) & 31) as u8,
        ];
        // CreateInitialRoamerMon stores the freshly built mon's max HP.
        let mon = Self::build_roamer_mon(&self.pokedex, &species, ivs, None, None, None);
        let hp = mon.max_hp;
        self.roamer = Some(firered_data::roamer::RoamerState::new(
            species, ivs, hp, Some(personality), &mut self.rng,
        ));
    }

    /// Build the roaming mon with the supplied IVs and carried personality,
    /// HP and status. The encounter caller applies the native IV truncation;
    /// initialization keeps the full IVs. Its moves come from
    /// `CreateMonWithIVsPersonality` → `CreateMon` → `CreateBoxMon`'s
    /// `GiveBoxMonInitialMoveset` (src/roamer.c:206-211, src/pokemon.c:1861), the
    /// same rule every other freshly created mon follows — for the three
    /// beasts at `ROAMER_LEVEL` that is the learnset's last four rows anyway
    /// (each table lists six rows by L50 and none of them repeats), so the
    /// helper only makes the rule uniform.
    pub(super) fn build_roamer_mon(
        dex: &firered_data::Pokedex,
        species: &str,
        ivs: [u8; 6],
        hp: Option<u16>,
        status: Option<firered_data::StatusCondition>,
        personality: Option<u32>,
    ) -> firered_data::Mon {
        let growth = dex.growth();
        let learned: Vec<&str> =
            growth.initial_moveset_at_level(species, firered_data::roamer::ROAMER_LEVEL);
        let mut mon = firered_data::Mon::new_with_ivs(
            dex,
            species,
            firered_data::roamer::ROAMER_LEVEL,
            &learned,
            ivs,
        );
        if let Some(p) = personality {
            mon.apply_personality(p, dex);
        }
        if let Some(hp) = hp {
            mon.hp = hp.min(mon.max_hp);
        }
        mon.status = status;
        mon
    }

    /// A roamer encounter fired: build the battle from the stored state.
    pub(super) fn start_roamer_battle(&mut self) {
        #[cfg(target_os = "none")]
        {
            self.registry.prune_except(&[]);
            if self.native_field_message.idle_and_unmapped() {
                let _ = self.native_retire_inactive_field_message_window();
            }
        }
        self.trainer_party_ot_pending=false;
        self.rematch_battle_callback = false;
        self.pending_encounter_slot = None;
        let Some(r) = self.roamer.clone() else { return };
        self.wild_encounter.reset();
        // Shipped SetBoxMonData(MON_DATA_IVS) reads *data, only the low
        // byte (pokemon.c non-BUGFIX branch). Stored ROAMER IVs stay full.
        let encounter_ivs = [r.ivs[0], r.ivs[1] & 7, 0, 0, 0, 0];
        self.fade_level = 0.0;
        let terrain_id = self.battle_terrain(None).id();
        let map_weather = self.map.instance_battle_weather(self.field_weather);
        let (animation, entry) = self.battle_intro_terrain(None);
        #[cfg(target_os = "none")]
        if self.encounter_intro.is_none() && self.map.can_suspend_during_battle() {
            self.map.release_heap_buffers();
        }
        let seed = self.rng.state();
        let mut b = Battle::new_with_ivs_boxed(
            &self.pokedex,
            self.party.clone(),
            &r.species,
            r.level,
            seed,
            encounter_ivs,
        );
        let mon = Self::build_roamer_mon(
            &self.pokedex,
            &r.species,
            encounter_ivs,
            Some(r.hp),
            r.status.clone(),
            r.personality,
        );
        b.enemy = mon;
        b.roamer = true;
        // OT_ID_PLAYER_ID (CreateInitialRoamerMon): the shiny check is
        // live against the stored personality + trainer id.
        b.enemy.ot_id = self.trainer_id;
        b.enemy.shiny = b.enemy.shiny_value() < 8;
        b.enemy_status = b.enemy.status.clone().unwrap_or(firered_data::StatusCondition::None);
        b.bag = self.bag.clone();
        b.anim_on = self.battle_anim;
        b.terrain = terrain_id;
        self.roamer_battle = true;
        self.stamp_battle_loss_context(&mut b);
        b.set_map_weather(map_weather);
        b.rng = self.rng.clone();
        if !b.connect_native_wild_opening(animation, entry,
            crate::battle_sendout::NativeFlags(firered_data::battle_seen::ROAMER))
        {
            self.native_field_tasks.reset();
            self.dex_see_with_personality(&b.enemy.species, b.enemy.personality);
        }
        Self::initialize_capture_dex(&mut b, &self.dex_seen, &self.dex_caught);
        b.set_enigma_berry(self.enigma_berry.clone());
        b.turn_actions = std::mem::take(&mut self.battle_actions);
        self.battle = Some(b);
    }

}
