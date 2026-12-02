use super::*;

impl FireRedGame {
    /// Handle a completed step onto `(x, y)`: map-edge connections and
    /// step-triggered warps (stairs, warp pads — anything with a behavior the
    /// game treats as a warp tile you *stand on*).
    /// IsWildLevelAllowedByRepel compares the first conscious non-egg mon.
    pub(super) fn wild_level_allowed_by_repel(&self, level: u8) -> bool {
        self.repel_steps == 0 || self.party.iter()
            .find(|mon| mon.hp > 0 && !mon.is_egg)
            .map(|mon| level >= mon.level).unwrap_or(false)
    }

    pub(super) fn encounter_rate_modifiers(&self) -> firered_data::encounters::rate::RateModifiers {
        let lead = self.party.first();
        firered_data::encounters::rate::RateModifiers {
            bike: self.bike_riding,
            flute: if self.flags.get("FLAG_SYS_WHITE_FLUTE_ACTIVE") == Some(true) { 1 }
                else if self.flags.get("FLAG_SYS_BLACK_FLUTE_ACTIVE") == Some(true) { 2 } else { 0 },
            cleanse_tag: lead.and_then(|m| m.held_item.as_deref()) == Some("CLEANSE_TAG"),
            ability: match lead.filter(|m| !m.is_egg).and_then(|m| m.ability.as_deref()) {
                Some("STENCH") => 1, Some("ILLUMINATE") => 2, _ => 0,
            },
        }
    }

    pub(super) fn roll_step_encounter(&mut self, map_name: &str, water: bool, entering: bool) {
        if self.quest_log_field.wild_disabled { return; }
        let Some(table) = self.encounters.land_for_set(map_name, self.vars.get("VAR_ALTERING_CAVE_WILD_SET")) else { return; };
        let rate = if water {
            table.water.as_ref().filter(|t| !t.mons.is_empty()).map(|t| t.rate)
        } else {
            (!table.mons.is_empty()).then_some(table.rate)
        };
        let Some(rate) = rate else { return; };
        let mods = self.encounter_rate_modifiers();
        if !self.wild_encounter.cooldown(rate, mods, &mut self.rng) { return; }
        if entering && self.rng.next(100) >= 60 { return; }
        if !self.wild_encounter.rate_test(rate, mods, false) {
            self.wild_encounter.failed(rate, self.repel_steps > 0);
            return;
        }
        // Native StandardWildEncounter checks the roamer before generating
        // any ordinary slot or level. A repelled roamer ends this attempt.
        let roamer = self.roamer.as_ref()
            .map(|r| r.try_encounter(map_name, &mut self.rng)).unwrap_or(false);
        let encounter = if roamer {
            self.roamer.as_ref().map(|r| (r.species.clone(), r.level, None))
        } else if water {
            self.encounters.generate_water_from(table, &mut self.rng)
                .map(|(species, level, _)| (species, level, None))
        } else {
            self.encounters.generate_land_from(table, &mut self.rng)
                .map(|(species, level, slot)| (species, level, Some(slot)))
        };
        if let Some((species, level, slot)) = encounter {
            if self.wild_level_allowed_by_repel(level) {
                self.pending_roamer = roamer;
                if !roamer {
                    self.prepared_enemy_mon = Some(self.create_field_wild_mon(&species, level, slot.unwrap_or(0)));
                }
                self.queue_field_wild_battle((species, level), roamer || !self.safari_active);
                self.pending_encounter_slot = slot;
                self.wild_encounter.reset();
            } else if !roamer {
                self.wild_encounter.failed(rate, self.repel_steps > 0);
            }
        }
    }

    /// TryStartStepCountScript: the first event that owns the field prevents
    /// all lower-priority counters/rolls from running on this same step.
    pub(super) fn try_start_step_count_event(&mut self, forced_avatar: bool) -> bool {
        self.update_happiness_step_counter();
        if !forced_avatar {
            if self.update_vs_seeker_step_counter() { return true; }
            // Field poison (`UpdatePoisonStepCounter` -> `DoPoisonFieldEffect`,
            // src/field_control_avatar.c:709-732): `VAR_POISON_STEP_COUNTER`
            // walks 0..4 and only the wrap costs the point, so a poisoned mon
            // loses 1 HP every **fifth** step, not every step. The counter is
            // cleared when a battle starts (battle_setup.c:206) — see
            // `start_wild_encounter`.
            let poison_step = (self.vars.get("VAR_POISON_STEP_COUNTER") + 1) % 5;
            self.vars.set("VAR_POISON_STEP_COUNTER", poison_step);
            let poison_fainted = poison_step == 0 && self.do_field_poison_effect();
            if poison_fainted {
                // `UpdatePoisonStepCounter` TRUE → `ScriptContext_SetupScript(
                // EventScript_FieldPoison)` (src/field_control_avatar.c:665-668):
                // the script itself does the faint bookkeeping ("… fainted…" and
                // the poison cleared), decides whether the party is down, prints
                // the whiteout text and hands the screen to `CB2_WhiteOut`
                // (M710).
                self.start_script_at(
                    "EventScript_FieldPoison",
                    "EventScript_FieldPoison",
                    None,
                );
            }

            if poison_fainted { return true; }
            if self.daycare_step_tick() { return true; }
        }
        // Safari Zone: every completed step costs one of the 600
        // (`SafariZoneTakeStep`, src/safari_zone.c:42-53). `TryStartStepCountScript`
        // (src/field_control_avatar.c:649-679) calls it for every step of the
        // player's own unless an earlier VS/poison/egg branch takes
        // the step's script slot. The step that empties the counter hands the field to
        // `SafariZone_EventScript_TimesUp` (data/scripts/safari_zone.inc:24-29):
        // the PA's chime and line, then `Exit`'s `setvar …, 1` +
        // `ExitSafariMode` + warp into the entrance house — where that house's
        // own OnFrame row 1 (`ExitWarpIn`) says goodbye and walks the player
        // down through the counter row. The player is *not* left standing in
        // the zone with the visit silently over (M1054; before this the hook
        // just cleared `safari_active` and the zone's next battle degraded to
        // a plain wild one).
        if self.safari_active && self.safari_steps > 0 {
            self.safari_steps -= 1;
            if self.safari_steps == 0 {
                self.start_script_at(
                    "SafariZone_EventScript_TimesUp",
                    "SafariZone_EventScript_TimesUp",
                    None,
                );
                return true;
            }
        }
        false
    }

    pub(super) fn on_arrive(&mut self, x: i32, y: i32) {
        self.finish_field_arrival(x, y, false);
    }

    pub(super) fn finish_field_arrival(&mut self, x: i32, y: i32, camera_step_started: bool) {
        if !self.object_slot_for(ObjectSlotOwner::Player).is_some_and(|s|self.object_ground_jump_finished[s]) {
            self.finish_object_ground_step(ObjectSlotOwner::Player,(x,y),(x,y),false);
        }
        // ShiftStillObjectEventCoords precedes the finish-step ground pass.
        self.update_player_ground_elevation((x, y), Some((x, y)));
        let in_bounds = x >= 0
            && y >= 0
            && x < self.map.map_width() as i32
            && y < self.map.map_height() as i32;
        if !in_bounds {
            // Walked off the edge: follow the map connection.
            if let Some((name, nx, ny)) = connection_destination(&self.map, &self.events, &self.registry, x, y) {
                if !camera_step_started {
                    self.transition_connected_map_music(&name);
                    self.show_connected_map_name(&name);
                }
                use firered_data::map_view::ConnectionDirection as C;
                // Native CameraMove saves the window BEFORE the crossing
                // step, then moves the overlap after LoadMapFromCameraTransition.
                let (direction, previous) = if y < 0 { (C::North, (x, y + 1)) }
                    else if y >= self.map.map_height() as i32 { (C::South, (x, y - 1)) }
                    else if x < 0 { (C::West, (x + 1, y)) }
                    else { (C::East, (x - 1, y)) };
                let mut view = self.snapshot_map_view_at(previous);
                let field_step = self.quest_log_state() != 2
                    && !self.field_controls_locked() && self.script_run.is_none();
                let entry_epoch = self.map_entry_epoch.wrapping_add(1);
                self.roamer_via_connection = true;
                self.enter_map(&name, nx, ny);
                // LoadMapFromCameraTransition preserves the completed player
                // step. CB1 must inspect the destination's trainers/OnFrame
                // before consuming it; OnTransition may itself redirect us.
                if field_step && self.map_entry_epoch == entry_epoch
                    && self.map.name() == name && self.actor.tile() == (nx, ny)
                {
                    self.pending_connection_arrival = Some((entry_epoch, nx, ny));
                }
                self.map.move_connection_view((nx, ny), direction, &mut view);
                let surfing = self.on_water_tile();
                if surfing != self.surfing {
                    self.surfing = surfing;
                    self.play_special_map_music();
                }
            }
            return;
        }

        // CameraUpdate runs this pass on every camera tile crossing,
        // including free player steps (event_object_movement.c:2349-2353).
        // Removed unflagged templates can therefore spawn again.
        self.respawn_objects();

        // QL_UpdateObject replays a held action only. Its recorded FieldInput
        // callback owns counters/coord scripts/warps; reaching the visual tile
        // must not execute that later input twice or prematurely.
        if self.quest_log_state()==2 {return;}

        self.process_arrival_events(x, y);
    }

    /// Step input after trainer and OnFrame priority. Physical ground effects
    /// have already completed; a connection must not replay them a second time.
    pub(super) fn process_arrival_events(&mut self, x: i32, y: i32) -> bool {
        // ProcessPlayerFieldInput's tookStep counters run before coord/warp
        // scripts. Scripted movement and forced tiles do not produce tookStep.
        let forced_field_tile = matches!(self.map.behavior_at(x, y),
            0x40..=0x48 | 0x50..=0x53 | 0x13 | 0x23 | 0x54..=0x57);
        let field_step = !forced_field_tile && !self.field_controls_locked()
            && self.script_run.is_none();
        if field_step {
            self.game_stats.increment("GAME_STAT_STEPS");
            self.total_steps = self.total_steps.saturating_add(1);
            if let Some(gift) = self.mystery_gift.as_mut() {
                let steps = self.vars.get("VAR_WONDER_NEWS_STEP_COUNTER");
                if let Some(next) = gift.advance_wonder_news_steps(steps) {
                    self.vars.set("VAR_WONDER_NEWS_STEP_COUNTER", next);
                }
            }
            self.increment_renewable_item_step_counter();
            // `RunMassageCooldownStepCounter` (src/field_specials.c:2067-2072):
            // one per step, capped at 500. The ROM counts in the save-block var
            // (`VAR_MASSAGE_COOLDOWN_STEP_COUNTER`), which is what Daisy's own
            // script reads and clears (M722) — so the var is the state here too.
            let cooldown = self.vars.get("VAR_MASSAGE_COOLDOWN_STEP_COUNTER");
            if cooldown < 500 {
                self.vars.set("VAR_MASSAGE_COOLDOWN_STEP_COUNTER", cooldown + 1);
            }
            self.tick_selphy_request_steps();
            if self.map.name() == "BirthIsland_Exterior" {
                let count = self.vars.get("VAR_DEOXYS_INTERACTION_STEP_COUNTER") + 1;
                self.vars.set("VAR_DEOXYS_INTERACTION_STEP_COUNTER", if count > 99 { 0 } else { count });
            }
        }

        // Route 23's badge checkpoints (data/scripts/route23.inc:115-143):
        // the trigger tile only runs once the previous tier was recognized
        // (the coord event's `VAR_MAP_SCENE_ROUTE23` index), and either
        // recognizes this badge — which arms the next checkpoint — or refuses
        // and pushes the player back down.
        // Every other coord event runs through the same gate the decomp's
        // TryRunCoordEventScript applies (field_control_avatar.c:1025-1042:
        // `VarGet(ce->trigger) == ce->index`), then dispatches on the script
        // label the map data carries.
        // GetCoordEventScriptAtPosition (field_control_avatar.c:1044-1062)
        // walks every coord event on the tile and runs the first whose var
        // test passes; each script is dispatched by the label the map data
        // carries.
        //
        // …but only for the player's **own** step: this whole pass lives
        // inside `ProcessPlayerFieldInput`, which `DoCB1_Overworld` skips
        // while the field controls are locked (`if
        // (!ArePlayerFieldControlsLocked())`, src/overworld.c:1403-1416), and
        // a scripted walk never sets `Input.tookStep` in the first place. So
        // a scene's own `applymovement` across a trigger row stays silent —
        // the Safari Zone's exit walks the player down through the entrance
        // house's ¥500 counter row and that row must not ask again (M1054).
        let here: Vec<_> = self
            .events
            .coord_events
            .iter()
            .filter(|c| c.x == x && c.y == y && self.coord_elevation_matches(c.elevation))
            .cloned()
            .collect();
        let coord_active = self.script_run.is_none() && !self.script_lock;
        for ce in here {
            if !coord_active || !Self::coord_armed(&ce, &self.vars) {
                continue;
            }
            // The badge-guard checkpoints used to be answered here (the tier
            // table + `badge_guard_trigger`); their scripts are the port's own
            // since M756, so they go through `run_coord_script` like every
            // other tile.
            if let Some(script) = ce.script.clone() {
                if self.run_coord_script(&script) {
                    return true;
                }
            }
        }

        // Oak's grass intercept runs from the map's own trigger table now
        // (M720, see `run_coord_script`).
        // Viridian City's four tiles go the same way since M754 (see the same
        // gate): their coord events carry the arming vars and the scripts are
        // runnable, so there is nothing left to repeat here.

        // Cerulean City rival ambush (FRLG RivalTrigger*, (22..24,6)): the
        // rival stops the player north of the gym square, battles, and
        // leaves the FAME CHECKER behind.
        if self.map.name() == "CeruleanCity"
            && y == 6
            && (22..=24).contains(&x)
            && self.vars.get("VAR_MAP_SCENE_CERULEAN_CITY_RIVAL") == 0
            && !self.story_flags.iter().any(|f| f == "cerulean_rival_done")
            && !self.party.is_empty()
        {
            let pick = match self.party[0].species.as_str() {
                "BULBASAUR" => "RIVAL_CERULEAN_CHARMANDER",
                "SQUIRTLE" => "RIVAL_CERULEAN_BULBASAUR",
                _ => "RIVAL_CERULEAN_SQUIRTLE",
            };
            self.pending_cerulean_rival = Some(pick.to_string());
            self.dialogue = Some(Dialogue::new(&format!(
                "{R}: Yo! {P}!\\pYou're still struggling along back\\nhere?\\pI'm doing great! I caught a bunch\\nof strong and smart POKéMON!\\pHere, let me see what you caught,\\n{P}!",
                R = self.rival_name,
                P = self.player_name,
            )));
            return true;
        }

        // Cerulean City robbed yard (FRLG GruntTrigger, approach tiles
        // (33,5)/(33,7)): the TEAM ROCKET GRUNT challenges, and his defeat
        // returns the stolen TM28.
        if self.map.name() == "CeruleanCity"
            && matches!((x, y), (33, 5) | (33, 7))
            && !self
                .defeated_trainers
                .contains(&"TEAM_ROCKET_GRUNT_5".to_string())
            && !self.party.is_empty()
        {
            self.dialogue = Some(Dialogue::new(
                "Hey! Stay out!\\nIt's not your yard!\\p...Huh?\\nMe?\\pI'm an innocent bystander!\\nDon't you believe me?",
            ));
            self.pending_cerulean_grunt = true;
            return true;
        }

        // Saffron Silph Co. front door (FRLG: the DoorGuardGrunt NPC blocks
        // the doorstep at (33,31) until Mr. Fuji is rescued — the tower
        // ghost calmed *and* Fuji talked to, `FLAG_RESCUED_MR_FUJI` — after
        // which he dozes off). The door tile itself is a facing-trigger, so
        // the block fires on the approach tile below it while the player is
        // headed north.
        //
        // The flag is the ROM's own, not the port's `marowak_calmed` spelling
        // (M1042): `SaffronCity_OnTransition` runs from data and its
        // `call_if_unset FLAG_RESCUED_MR_FUJI` is what puts the guard on the
        // doorstep (`setobjectxyperm LOCALID_SAFFRON_DOOR_GUARD_GRUNT, 33, 31`),
        // and the guard's own row (`SaffronCity_EventScript_DoorGuardGrunt`,
        // runnable) is what plays his two lines — so with the guard standing
        // there this block is the *standing-on-his-tile* spelling of the same
        // refusal. Reading `marowak_calmed` here would keep refusing after the
        // rescue, one flag too early.
        if self.map.name() == "SaffronCity"
            && matches!((x, y), (33, 31))
            && !self.has_flag("FLAG_RESCUED_MR_FUJI")
        {
            self.dialogue = Some(Dialogue::new(
                "I'm a security guard.\\pSuspicious kids I don't allow in!",
            ));
            return true;
        }

        // The remaining League bridge also fires on the arrival tile.
        if let Some((_, _, _, dest, dx, dy)) = Self::STORY_WARPS
            .iter()
            .find(|e| e.0 == self.map.name() && e.1 == x && e.2 == y)
        {
            let d = dest.to_string();
            self.enter_map(&d, *dx, *dy);
            return true;
        }
        if let Some(warp) = self.events.warp_at(x, y).cloned().filter(|_| field_step) {
            let beh = self.map.behavior_at(x, y);
            // Walk-into doors: cabin doors etc. are walkable tiles (col 0),
            // so stepping onto them fires the warp. Blocked door tiles fire
            // the other way (facing them while stationary, see
            // `try_interactive_warp`).
            let walk_into_door =
                matches!(beh, MB_WARP_DOOR | MB_CAVE_DOOR) && !self.map.is_blocked(x, y);
            // Arrow warps are **directional** (`TryArrowWarp`,
            // src/field_control_avatar.c:826-853 → `IsArrowWarpMetatileBehavior`
            // :944-960, which compares the metatile against the *step's* way):
            // the warp fires only when the step onto the tile moves the way
            // the arrow points, and walking across one is ordinary floor.
            // Victory Road 1F's own cave mouth is `MB_SOUTH_ARROW_WARP`
            // (metatile 647) and the room's boulder lane needs the (12,20)
            // pocket: the only other door to it is that tile, so a
            // direction-blind warp made the pocket reachable only by leaving
            // the cave — which resets the boulder (M1064).
            let arrow_ok = arrow_warp_direction(beh)
                .map_or(true, |d| d == self.actor.facing());
            if (is_standing_warp(beh) || walk_into_door) && arrow_ok {
                // Badge-gated mats refuse before warping; the tile joins the
                // blocked set so the player standing on it isn't retriggered.
                if let Some(msg) = self.gate_refusal(self.map.name(), x, y) {
                    if !msg.is_empty() { self.notice = Some(msg); }
                    if !self.blocked_gates.contains(&(self.map.name().to_string(), x, y)) {
                        self.blocked_gates.push((self.map.name().to_string(), x, y));
                    }
                    return true;
                }
                self.blocked_gates.retain(|(m, bx, by)| !(m == self.map.name() && *bx == x && *by == y));
                // Standing warps play their hardware ritual (M271):
                // directional stairs slide diagonally (Task_StairWarp);
                // ladders/arrows/pads/walk-in doors fade (DoWarp).
                if warp.dest_map_name.is_none() {
                    if matches!(
                        self.map.name(),
                        "TradeCenter" | "BattleColosseum_2P" | "BattleColosseum_4P"
                    ) && self.start_script_at(
                        "TradeCenter_ConfirmLeaveRoom",
                        "TradeCenter_ConfirmLeaveRoom",
                        None,
                    ) {
                        self.script_lock = true;
                        return true;
                    }
                    self.start_fade_warp(&warp); // MAP_DYNAMIC still uses DoWarp and destination arrival
                    return true;
                }
                if matches!(beh, MB_UP_ESCALATOR | MB_DOWN_ESCALATOR) {
                    // `TryStartWarpEventScript` -> `DoEscalatorWarp`
                    // (src/field_control_avatar.c:864-868): fires on step
                    // arrival onto the escalator tile, never from adjacent
                    // tiles across the glass handrail.
                    self.start_escalator_warp(&warp, beh == MB_UP_ESCALATOR);
                    return self.warp_anim.is_some();
                }
                if let Some(dest) = self.resolve_warp_dest(&warp) {
                    let kind = if beh == MB_FALL_WARP {
                        // Holes drop the player (`TryStartWarpEventScript` →
                        // `MetatileBehavior_IsFallWarp`, src/field_control_avatar.c:
                        // 889-894).
                        WarpKind::Fall
                    } else {
                        WarpKind::Fade
                    };
                    // Task_StairWarp / DoWarp both announce the ride with
                    // SE_EXIT (src/field_fadetransition.c:812, 541); a fall
                    // keeps its own SE_FALL cue (see `advance_warp_fall`).
                    if !matches!(kind, WarpKind::Fall) {
                        self.sfx.play(firered_data::sfx::SE_EXIT);
                    }
                    self.warp_anim = Some(WarpAnim {
                        kind,
                        stage: 0,
                        frame: 0,
                        door: (x, y),
                        dest, dest_warp_id: warp.dest_warp_id as u8 as i8,
                        offset: (0, 0), forest: None, weather_fade: None,
                    });
                }
                return true;
            }
        }

        // The avatar's own state follows the tile just arrived on
        // (`PLAYER_AVATAR_FLAG_SURFING`): the port's water entry is the walk
        // itself (M370), and with it comes the surfer's song.
        self.update_surfing();

        if field_step {
            let forced_avatar = self.current_push.is_some();
            if self.try_start_step_count_event(forced_avatar) {
                self.current_push=None; self.spin_push=false;
                return true;
            }
            if !forced_avatar {
                if self.repel_steps > 0 {
                    self.repel_steps -= 1;
                    if self.repel_steps == 0 {
                        self.start_script_at("EventScript_RepelWoreOff", "EventScript_RepelWoreOff", None);
                        self.current_push=None; self.spin_push=false;
                        return true;
                    }
                }
                // checkStandardWildEncounter first checks the facing board,
                // even if the player released the direction during this step.
                let keys = self.native_field_message_keys().clone();
                if self.process_walk_into_sign(&keys, &keys, true) { return true; }
                // Wild encounter: stepping onto a land-encounter tile (tall grass).
                // With no POKéMON, wild encounters are suppressed (a pre-starter
                // player never rolls the table; the Oak intercept owns this edge).
                if self.party.is_empty() {
                    self.last_behavior = self.map.behavior_at(x, y);
                } else if self.map.encounter_type_at(x, y) == 1 {
                    let behavior_now = self.map.behavior_at(x, y);
                    let entering = behavior_now != self.last_behavior;
                    self.last_behavior = behavior_now;
                    let map_name = self.map.name().to_string();
                    // Tanoby chambers stay silent until the ruins are unlocked
                    // (FRLG UnlockedTanobyOrAreNotInTanoby: the Unown tables exist
                    // but only roll with FLAG_SYS_UNLOCKED_TANOBY_RUINS).
                    let tanoby_locked = map_name.starts_with("SevenIsland_TanobyRuins_")
                        && map_name.ends_with("Chamber")
                        && !self.has_flag("FLAG_SYS_UNLOCKED_TANOBY_RUINS");
                    if !tanoby_locked {
                        self.roll_step_encounter(&map_name, false, entering);
                    }
                } else if (self.map.encounter_type_at(x, y) == 2
                    || (self.surfing && firered_data::battle_bg::is_bridge(self.map.behavior_at(x, y))))
                    && self.has_surf()
                {
                    let behavior_now = self.map.behavior_at(x, y);
                    let entering = behavior_now != self.last_behavior;
                    self.last_behavior = behavior_now;
                    let map_name = self.map.name().to_string();
                    self.roll_step_encounter(&map_name, true, entering);
                } else {
                    self.last_behavior = self.map.behavior_at(x, y);
                }
            }
        }

        // The tile's own forced movement (`sForcedMovementFuncs`,
        // src/field_player_avatar.c:224-250), armed on the tile just landed on:
        // a spin arrow (Rocket Hideout, Viridian Gym, Five Island's warehouse)
        // keeps the last arrow across plain tiles, changes on another arrow,
        // and stops on MB_STOP_SPINNING (TryUpdatePlayerSpinDirection) at
        // MOVE_SPEED_FAST_1 (`InitSpin`, src/event_object_movement.c:7749, and
        // each forced step plays SE_M_RAZOR_WIND2); ice carries the player on
        // in the step's own direction (`ForcedMovement_Slip`, :330-333 →
        // `DoForcedMovementInCurrentDirection`'s `movementDirection`, :324-328)
        // at `PlayerWalkFast` = MOVE_SPEED_FAST_1; the water currents and the
        // waterfall sweep in the tile's own direction at MOVE_SPEED_FAST_2
        // (`PlayerRideWaterCurrent`, :384-401, the waterfall's row :246). The
        // tile itself decides — the layouts that calm a channel under the
        // drains swap the *blocks* (the port's CALM tables), so the currents
        // those layouts keep sweeping.
        let behere = self.map.behavior_at(x, y);
        let spin = spin_direction(behere).or_else(|| {
            // The native lastSpinTile retains the previous arrow until a
            // stop tile. current_push still owns the just-completed ride.
            if self.spin_push && behere != MB_STOP_SPINNING {
                self.current_push.map(|(direction, _)| direction)
            } else {
                None
            }
        });
        self.spin_push = spin.is_some();
        if spin.is_some() {
            self.sfx.play(firered_data::sfx::SE_M_RAZOR_WIND2);
        }
        self.current_push = spin
            .map(|d| (d, firered_data::movement::Speed::Fast))
            .or_else(|| {
                (behere == MB_ICE)
                    .then_some((self.actor.facing(), firered_data::movement::Speed::Fast))
            })
            .or_else(|| {
                current_direction(behere)
                    .map(|d| (d, firered_data::movement::Speed::Fast2))
            });
        if self.current_push.is_none() {self.end_forced_movement();}
        self.pending_encounter.is_some()
    }

    /// Direction-key warps checked every frame while stationary (the decomp's
    /// `TryDoorWarp` / `TryArrowWarp` paths):
    ///
    /// - Facing a warp door (MB_WARP_DOOR) one tile up + a warp event there:
    ///   the door tile is deliberately collision=1; the game force-walks the
    ///   player in and warps (Task_DoorWarp). We warp directly.
    /// - Standing on an arrow warp mat with its direction held: exit mats.
    /// ProcessPlayerFieldInput checks the current staircase before player_step
    /// can turn or begin a new tile movement.
    pub(super) fn try_stair_warp_input(&mut self, held: Option<Direction>, facing: Direction) -> bool {
        if self.actor.is_moving() || held != Some(facing) { return false; }
        let (x,y)=self.actor.tile();
        let behavior=self.map.behavior_at(x,y);
        let direction=match behavior {
            MB_UP_RIGHT_STAIR_WARP|MB_DOWN_RIGHT_STAIR_WARP=>Direction::Right,
            MB_UP_LEFT_STAIR_WARP|MB_DOWN_LEFT_STAIR_WARP=>Direction::Left,
            _=>return false,
        };
        if facing!=direction {return false;}
        let Some(warp)=self.events.warp_at(x,y).cloned() else {return false;};
        self.start_stair_warp(&warp,behavior);
        self.warp_anim.is_some()
    }

    pub(super) fn try_interactive_warp(&mut self, held: Option<Direction>) {
        if self.actor.is_moving() {
            return;
        }
        // Story bridge: facing the trigger tile while stationary enters the
        // league (missing-lobby workaround).
        if let Some(dir) = held {
            let (tx, ty) = self.actor.tile();
            let (fx, fy) = match dir {
                Direction::Up => (tx, ty - 1),
                Direction::Down => (tx, ty + 1),
                Direction::Left => (tx - 1, ty),
                Direction::Right => (tx + 1, ty),
            };
            if let Some((_, _, _, dest, dx, dy)) = Self::STORY_WARPS
                .iter()
                .find(|e| e.0 == self.map.name() && e.1 == fx && e.2 == fy)
            {
                let d = dest.to_string();
                self.enter_map(&d, *dx, *dy);
                return;
            }
            // Badge-gated doors: refuse before any warp fires. A tile that
            // blocked earlier unblocks itself once the condition passes.
            if let Some(msg) = self.gate_refusal(self.map.name(), fx, fy) {
                if !msg.is_empty() { self.notice = Some(msg); }
                if !self.blocked_gates.contains(&(self.map.name().to_string(), fx, fy)) {
                    self.blocked_gates.push((self.map.name().to_string(), fx, fy));
                }
                return;
            }
            self.blocked_gates.retain(|(m, bx, by)| !(m == self.map.name() && *bx == fx && *by == fy));
        }
        let Some(dir) = held else { return };
        let (tx, ty) = self.actor.tile();

        if dir == Direction::Up {
            let (fx, fy) = (tx, ty - 1);
            // TryDoorWarp only recognizes the animated 0x69 door. A 0x60
            // cave entrance is TryStartWarpEventScript after completing a step.
            if self.map.behavior_at(fx,fy)==MB_WARP_DOOR {
                if let Some(warp) = self.events.warp_at(fx, fy).cloned() {
                    // Doors play the enter cutscene (Task_DoorWarp): door
                    // opens, player walks in, door closes, fade out/in.
                    if let Some(dest) = self.resolve_warp_dest(&warp) {
                        self.record_quest_log_field_trigger(0x20,Some(dir),true);
                        // `PlaySE(GetDoorSoundEffect(x, y))` — SE_DOOR for the
                        // animated doors, SE_SLIDING_DOOR for the sliding ones
                        // (src/field_fadetransition.c:750, src/field_door.c:510);
                        self.play_door_sound(fx, fy);
                        self.warp_anim = Some(WarpAnim {
                            kind: WarpKind::Door,
                            stage: 0,
                            frame: 0,
                            door: (fx, fy),
                            dest, dest_warp_id: warp.dest_warp_id as u8 as i8,
                offset: (0, 0), forest: None, weather_fade: None,
                        });
                    }
                    return;
                }
            }
        }

        if let Some(arrow_dir) = arrow_warp_direction(self.map.behavior_at(tx, ty)) {
            if arrow_dir == dir {
                if let Some(warp) = self.events.warp_at(tx, ty).cloned() {
                    if matches!(
                        self.map.name(),
                        "TradeCenter" | "BattleColosseum_2P" | "BattleColosseum_4P"
                    ) && self.start_script_at(
                        "TradeCenter_ConfirmLeaveRoom",
                        "TradeCenter_ConfirmLeaveRoom",
                        None,
                    ) {
                        self.script_lock = true;
                        return;
                    }
                    // Arrow mats are DoWarp on hardware (TryArrowWarp): the
                    // plain fade-out/switch/fade-in ritual.
                    self.start_fade_warp(&warp);
                }
            }
        }
        // A warp event does not make a wall traversable. TryDoorWarp in
        // field_control_avatar.c requires MB_WARP_DOOR; e.g. Seven Island's
        // closed Trainer House door retains its event but has behavior 0.
    }

}
