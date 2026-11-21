use super::*;

impl FireRedGame {
    /// Animation follows the location even when the entry art is overridden.
    pub(super) fn battle_intro_terrain(&self, trainer_class: Option<&str>) -> (u8, u8) {
        let (x, y) = self.actor.tile();
        let scene = self.map.instance_battle_scene();
        let raw = firered_data::battle_bg::terrain_by_location(&firered_data::TerrainContext {
            map_type: self.map.instance_map_type(),
            battle_scene: scene,
            tile_behavior: self.map.behavior_at(x, y),
            trainer_class,
        }).id();
        let entry = if matches!(trainer_class, Some("TRAINER_CLASS_LEADER" | "TRAINER_CLASS_CHAMPION"))
            || !matches!(scene, "" | "MAP_BATTLE_SCENE_NORMAL") { 8 } else { raw };
        (raw, entry)
    }

    /// BattleSetup_GetTerrainId (battle_setup.c:466) + GetBattleTerrainOverride
    /// (battle_bg.c:26): the tile the player stands on and the map header
    /// decide the battle's `BATTLE_TERRAIN_*`, which drives both the
    /// background screen and NATURE_POWER / SECRET_POWER / CAMOUFLAGE.
    pub(super) fn battle_terrain(&self, trainer_class: Option<&str>) -> firered_data::BattleTerrain {
        let (x, y) = self.actor.tile();
        firered_data::terrain_for(&firered_data::TerrainContext {
            map_type: self.map.instance_map_type(),
            battle_scene: self.map.instance_battle_scene(),
            tile_behavior: self.map.behavior_at(x, y),
            trainer_class,
        })
    }

    pub(super) fn obedience_context(&self) -> firered_data::obedience::TrainerContext {
        firered_data::obedience::TrainerContext {
            identity: Some((self.trainer_id, self.player_name.clone())),
            badge02: self.flags.get("FLAG_BADGE02_GET") == Some(true),
            badge04: self.flags.get("FLAG_BADGE04_GET") == Some(true),
            badge06: self.flags.get("FLAG_BADGE06_GET") == Some(true),
            badge08: self.flags.get("FLAG_BADGE08_GET") == Some(true),
            exempt: false,
        }
    }

    /// ShouldGetStatBadgeBoost (pokemon.c): the original award flags supply
    /// Attack, Defense and both special stats, independently of trainer wins.
    pub(super) fn badge_boosts(&self) -> firered_data::BadgeBoosts {
        let blaine = self.has_flag("FLAG_BADGE07_GET");
        firered_data::BadgeBoosts {
            atk: self.has_flag("FLAG_BADGE01_GET"),
            def: self.has_flag("FLAG_BADGE05_GET"),
            sp_atk: blaine,
            sp_def: blaine,
        }
    }

    /// Debug setup: record a trainer as beaten for rematch bookkeeping.
    /// Badge awards remain separate. Scenario harness only.
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn debug_defeat_trainer(&mut self, trainer_id: &str) -> Result<(), String> {
        if firered_data::TrainerDb::load().get(trainer_id).is_none() {
            return Err(format!("unknown trainer '{trainer_id}'"));
        }
        if !self.defeated_trainers.iter().any(|t| t == trainer_id) {
            self.defeated_trainers.push(trainer_id.to_string());
        }
        Ok(())
    }

    /// Pick up the ground item at NPC `i` (`finditem`, asm/macros/event.inc:
    /// 1793-1799): the item goes to the bag and **the object's own flag goes
    /// up** — the macro's comment says exactly that ("sets the flag of the
    /// last-talked to object"), and `Std_FindItem` does it through
    /// `FlagSet(GetObjectEventFlagIdByObjectEventId(...))`. From there the map
    /// data decides whether the ball is there, so nothing has to remember the
    /// label.
    pub(super) fn pick_up_item(&mut self, i: usize, item: &str) {
        self.add_bag_item(item, 1);
        self.notice = Some(format!("Got {}!", item.replace('_', " ")));
        let flag = self.npcs[i].object_flag.clone();
        self.deactivate_object(i);
        if let Some(flag) = flag {
            self.set_flag(&flag);
        }
    }

    /// Fell the cut tree at NPC `i`: requires a party mon knowing CUT; the
    /// tree disappears and the cut persists through save/load.
    ///
    /// The port's own path, kept for a tree whose label the corpus does not
    /// carry (M808): every tree the port ships has `EventScript_CutTree` and
    /// runs the ROM's scene instead — this one has none of its gates (no
    /// badge, no YES/NO, no fall animation).
    pub(super) fn try_cut_tree(&mut self, i: usize) {
        if !self.party.iter().any(|m| m.moves.iter().any(|(n, _)| n == "CUT")) {
            self.notice = Some("You can't cut this tree without a mon that knows CUT!".into());
            return;
        }
        // `EventScript_CutTree` ends in `removeobject`: the tree's own
        // `FLAG_TEMP_1x` (the map data carries it) goes up, and the temp block
        // is wiped on the next map load — which is why the ROM's trees grow
        // back when you leave.
        let flag = self.npcs[i].object_flag.clone();
        if let Some(flag) = flag {
            self.set_flag(&flag);
        }
        self.deactivate_object(i);
        self.notice = Some("The tree was cut down!".into());
    }

    /// Teach CUT to the lead mon (S.S. Anne captain). Keeps the original
    /// four-move limit by dropping the oldest move.
    pub(super) fn learn_cut(&mut self) {
        let lead = &mut self.party[0];
        if lead.moves.iter().any(|(n, _)| n == "CUT") {
            self.notice = Some("The captain: you already know CUT!".into());
            return;
        }
        let pp = self.pokedex.move_("CUT").map(|m| m.pp).unwrap_or(10);
        if lead.moves.len() >= 4 {
            let old_name = lead.remove_move_slot(0).expect("full moveset").0;
            if !lead.known_moves.iter().any(|k| k == &old_name) {
                lead.known_moves.push(old_name);
            }
        }
        lead.moves.push(("CUT".to_string(), pp));
        self.notice = Some("The captain taught your lead mon CUT!".into());
    }

    pub(super) fn restore_cracked_ice(&mut self) {
        for (i,&(x,y)) in ICEFALL_COORDS.iter().enumerate() {
            if self.has_flag(&format!("FLAG_TEMP_{}",i+1)) {
                let block=(self.map.block_at(x,y)&0xF000)|0x35A;
                self.map.set_block(x,y,block);
            }
        }
    }
    pub(super) fn start_wing_flaps(&mut self) {
        self.wing_flaps.push((0,0));
        if let Some(id)=firered_data::sfx::id_of("SE_M_WING_ATTACK") {self.sfx.request(crate::sfx::SfxRequest::se(id));}
    }

    pub(super) fn tick_wing_flaps(&mut self) {
        if self.battle.is_some() || self.double_battle.is_some() {self.wing_flaps.clear();return;}
        let count=self.vars.get("VAR_0x8004");
        let delay=self.vars.get("VAR_0x8005");
        let mut plays=0;
        self.wing_flaps.retain_mut(|(elapsed,repeated)| {
            *elapsed=elapsed.wrapping_add(1);
            if *elapsed==delay {*elapsed=0;*repeated=repeated.wrapping_add(1);plays+=1;}
            *repeated!=count.wrapping_sub(1)
        });
        if let Some(id)=firered_data::sfx::id_of("SE_M_WING_ATTACK") {for _ in 0..plays {self.sfx.request(crate::sfx::SfxRequest::se(id));}}
    }

    /// Safari Zone entrance: pay 500 and get 30 SAFARI_BALL + 600 steps
    /// (safari_zone.c EnterSafariMode).
    /// Returns false when the player can't afford it (the warp is refused).
    pub(super) fn try_enter_safari(&mut self) -> bool {
        if self.safari_active {
            return true; // already paid this visit
        }
        if self.money < 500 {
            self.notice = Some("The entrance costs ¥500!".into());
            return false;
        }
        self.money -= 500;
        self.enter_safari_mode();
        true
    }

    /// Native EnterSafariMode only initializes the visit. The counter's
    /// original script owns removemoney, messages, fanfare, movement and warp.
    pub(super) fn enter_safari_mode(&mut self) {
        self.game_stats.increment("GAME_STAT_ENTERED_SAFARI_ZONE");
        self.set_flag("FLAG_SYS_SAFARI_MODE");
        self.safari_active = true;
        // The native special assigns 30, rather than accumulating old balls.
        self.bag.slots.retain(|(n, _)| n != "SAFARI_BALL");
        self.add_bag_item("SAFARI_BALL", 30);
        self.safari_steps = 600;
    }

    /// `ExitSafariMode` (src/safari_zone.c:34-39): `ResetSafariZoneFlag` +
    /// `gNumSafariBalls = 0` + `gSafariZoneStepCounter = 0` — the visit's own
    /// end. The port's bag holds the balls, so the whole function is this.
    /// Both the exit scenes run it (`FuchsiaCity_SafariZone_Entrance`'s
    /// OnFrame rows and `SafariZone_EventScript_Exit`, data/scripts/
    /// safari_zone.inc:7-12); what the visit leaves *with* — the ¥500 and the
    /// 30 SAFARI BALLs — is `try_enter_safari`'s business.
    pub(super) fn exit_safari(&mut self) {
        // Hand back whatever is left (the house pays nothing back).
        self.bag.slots.retain(|(n, _)| n != "SAFARI_BALL");
        self.safari_active = false;
        self.safari_steps = 0;
        self.clear_flag("FLAG_SYS_SAFARI_MODE");
    }

    /// `CB2_EndSafariBattle`'s out-of-balls branch (src/safari_zone.c:60-77):
    /// a safari battle that ends with no SAFARI BALL held never returns to
    /// the field where it stood.
    ///
    /// * The battle's own script said so (`gBattleOutcome ==
    ///   B_OUTCOME_NO_SAFARI_BALLS`, its ANNOUNCER line already played) →
    ///   `SafariZone_EventScript_OutOfBallsMidBattle`
    ///   (data/scripts/safari_zone.inc:1-5): var 3, `ExitSafariMode`,
    ///   `setwarp` into the entrance — where that house's OnFrame row 3
    ///   (`ExitWalkIn`, the "ran out of balls mid-battle" row) says goodbye
    ///   and walks the player out.
    /// * Catching the mon with the last ball → `SafariZone_EventScript_
    ///   OutOfBalls` (:31-36, the PA's own line) and then the same `Exit`
    ///   (:7-12): var 1, `ExitSafariMode`, the same warp (row 1, `ExitWarpIn`).
    pub(super) fn safari_out_of_balls_scene(&mut self, mid_battle: bool) {
        if !mid_battle {
            // On a last-ball catch, return to the zone and continue the
            // original PA script. It owns the chime, blocking message,
            // ExitSafariMode and warp, in that order (safari_zone.c:72-77).
            self.start_script_at(
                "SafariZone_EventScript_OutOfBalls",
                "SafariZone_EventScript_OutOfBalls",
                None,
            );
            return;
        }
        self.battle_outcome = 8; // B_OUTCOME_NO_SAFARI_BALLS
        // ReturnFromBattleToOverworld hands the outcome to VAR_RESULT.
        self.vars.set("VAR_RESULT", 8);
        // CB2_EndSafariBattle runs this immediate script before WarpIntoMap.
        // Its native setwarp chooses the destination without loading a map.
        assert!(self.run_script_now("SafariZone_EventScript_OutOfBallsMidBattle"));
        let destination = self.warp_destination;
        let map = destination.map().expect("Safari script sets an embedded map");
        let (x, y) = destination.coords();
        self.enter_map_at_warp(map, i32::from(x), i32::from(y), destination.warp_id());
    }

    /// Use bag slot `index` on the lead mon (overworld BAG page). Returns the
    /// feedback message; the item is consumed only when it has an effect.
    /// Native tookStep only increments its saved u16 counter, capped at1500.
    pub(super) fn increment_renewable_item_step_counter(&mut self) {
        let counter=self.vars.get("VAR_RENEWABLE_ITEM_STEP_COUNTER");
        let next=firered_data::hidden_items::increment_step_counter(counter);
        if next!=counter {self.vars.set("VAR_RENEWABLE_ITEM_STEP_COUNTER",next);}
    }

    /// LoadMapFromWarp/CameraTransition call after their OnTransition script.
    /// Every native table row samples one whole tier, even on another map.
    pub(super) fn try_regenerate_renewable_items(&mut self) {
        let Some(map)=firered_data::rom_maps::map_numeric_of(self.map.name()) else {return;};
        let counter=self.vars.get("VAR_RENEWABLE_ITEM_STEP_COUNTER");
        let (vars,flags,story,rng)=(&mut self.vars,&mut self.flags,&mut self.story_flags,&mut self.rng);
        firered_data::hidden_items::try_regenerate((map>>8) as u8 as i8,map as u8 as i8,counter,
            || vars.set("VAR_RENEWABLE_ITEM_STEP_COUNTER",0),
            |flag,set| {
                // All these metadata-backed names are FLAG_HIDDEN_ITEM_*.
                // Keep the same readable/legacy mirrors as set_flag/clear_flag;
                // a stale story mirror must not hide a newly respawned item.
                let name=firered_data::hidden_items::flag_name(flag).expect("native renewable flag name");
                let legacy=format!("hidden:{name}");
                if set {
                    flags.set_num(flag);
                    story.retain(|old|old!=&legacy);
                    if !story.iter().any(|old|old==name) {story.push(name.into());}
                } else {
                    flags.clear_num(flag);
                    story.retain(|old|old!=name&&old!=&legacy);
                }
            }, || rng.next(0x1_0000) as u16);
    }

    fn bg_facing_matches(&self, event: &firered_data::events::BgEvent) -> bool {
        match event.player_facing_dir.as_str() {
            "" | "BG_EVENT_PLAYER_FACING_ANY" => true,
            "BG_EVENT_PLAYER_FACING_NORTH" => self.actor.facing() == Direction::Up,
            "BG_EVENT_PLAYER_FACING_SOUTH" => self.actor.facing() == Direction::Down,
            "BG_EVENT_PLAYER_FACING_WEST" => self.actor.facing() == Direction::Left,
            "BG_EVENT_PLAYER_FACING_EAST" => self.actor.facing() == Direction::Right,
            _ => false,
        }
    }

    pub(super) fn interactable_bg_at(&self, x: i32, y: i32, elevation: u8) -> Option<&firered_data::events::BgEvent> {
        self.events.bg_events.iter().find(|event| {
            event.x == x && event.y == y && (event.elevation == 0 || event.elevation == i32::from(elevation))
        }).filter(|event| self.bg_facing_matches(event))
    }

    /// The hidden-item bg spot at a tile, if not already collected.
    pub(super) fn uncollected_hidden_item_at(
        &self,
        x: i32,
        y: i32,
        underfoot_only: bool,
    ) -> Option<(String, String, u32)> {
        let (px, py) = self.actor.tile();
        let elevation = i32::from(self.map.elevation_at(px, py));
        let spot = self.events.bg_events.iter().find(|b| {
            b.kind == "hidden_item" && (b.x, b.y) == (x, y)
                && b.underfoot == underfoot_only && (b.elevation == 0 || b.elevation == elevation)
                && self.bg_facing_matches(b)
        })?;
        let flag = spot.flag.clone()?;
        if self.has_flag(&flag) {
            return None;
        }
        Some((flag, spot.item.clone().unwrap_or_default(), spot.quantity.max(1)))
    }

}
