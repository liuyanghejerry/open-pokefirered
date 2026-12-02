use super::*;

impl FireRedGame {
    /// `ClearTempFieldEventData`'s flag half (`src/event_data.c:49-56`): the
    /// temp block plus the five `FLAG_SYS_*` it clears with them — and the
    /// `story_flags` mirrors of those same bits, so a wiped flag does not read
    /// as set through the mirror.
    pub(super) fn clear_temp_flags(&mut self) {
        self.flags.clear_temp();
        let table = firered_data::flags::Flags::shared();
        let (start, end) = table.temp_range();
        let cleared: Vec<&str> = table.cleared_with_temp().to_vec();
        self.story_flags.retain(|f| {
            if cleared.contains(&f.as_str()) {
                return false;
            }
            match table.num(f) {
                Some(n) => n < start || n > end,
                None => true,
            }
        });
    }

    /// The object an `applymovement`'s handle names: the player, a localId, a
    /// script label, or `VAR_LAST_TALKED` (the object being talked to).
    pub(super) fn script_object_arg(&self, token: &str, owner: Option<usize>) -> ScriptObject<'_> {
        if token == "LOCALID_PLAYER" {
            return ScriptObject::Player;
        }
        // `LOCALID_CAMERA` (`include/constants/event_objects.h`): the invisible
        // object `SpawnCameraObject` spawns; its runs pan the view.
        if token == "LOCALID_CAMERA" {
            return self.camera_on_map(self.map.name()).map(ScriptObject::Camera).unwrap_or(ScriptObject::None);
        }
        if token == "VAR_LAST_TALKED" || token.is_empty() {
            if let Some(handle) = self.last_talked_object.as_deref() {
                return self.scene_object(handle).map(ScriptObject::Npc).unwrap_or(ScriptObject::None);
            }
            return match owner {
                Some(i) => self.npcs.get(i).and_then(|n| self.npc_by_local_id_number(n.local_id_num))
                    .map(ScriptObject::Npc).unwrap_or(ScriptObject::None),
                // An engine-set `gSpecialVar_LastTalked` (the whiteout's healer
                // hands the party over this way, M705).
                None => self
                    .last_talked_object
                    .as_deref()
                    .and_then(|l| self.live_scene_object(l))
                    .map(ScriptObject::Npc)
                    .unwrap_or(ScriptObject::None),
            };
        }
        // Reserved IDs must also work through a numeric/variable operand.
        match self.local_id_number(token).map(|n| n as u8) {
            Some(255) => return ScriptObject::Player,
            Some(127) => return self.camera_on_map(self.map.name()).map(ScriptObject::Camera).unwrap_or(ScriptObject::None),
            _ => {}
        }
        // The var-holds-a-localId form (`local_ids.rs`):
        // `setvar VAR_0x8009, LOCALID_CASCADE_BADGE_GUARD` then
        // `applymovement VAR_0x8009, …` (data/scripts/route23.inc:120-133), or
        // `setvar VAR_TEMP_4, LOCALID_CHARMANDER_BALL` + `removeobject
        // VAR_TEMP_4` (PalletTown_ProfessorOaksLab/scripts.inc:1104). The ROM
        // matches the number against the current map's own object events
        // (`GetObjectEventIdByLocalIdAndMap`, src/event_object_movement.c), so
        // a number this map does not carry names nothing (M756).
        if token.starts_with("VAR_") {
            return match self.npc_by_local_id_number(self.vars.get(token)) {
                Some(i) => ScriptObject::Npc(i),
                None => ScriptObject::None,
            };
        }
        match self.live_scene_object(token) {
            Some(i) => ScriptObject::Npc(i),
            None => match self.local_id_name(token) {
                Some(name) => match self.live_scene_object(&name) {
                    Some(i) => ScriptObject::Npc(i),
                    None => ScriptObject::None,
                },
                None => ScriptObject::None,
            },
        }
    }

    /// `GetObjectEventIdByLocalIdAndMap` (src/event_object_movement.c): the map
    /// object whose `LOCALID_*` *number* this is. The header numbers a map's
    /// objects by their 1-based order (`local_ids.rs`), and the scripts reach
    /// for that form when a var carries the id; `LOCALID_NONE` is 0;
    /// PLAYER=255 and CAMERA=127 are handled before this NPC lookup.
    pub(super) fn npc_by_local_id_number(&self, number: u16) -> Option<usize> {
        let number = number as u8 as u16; // native object APIs take u8 after VarGet
        if number == 0 { return None; }
        self.npcs.iter().position(|n| n.active && n.object_map == self.map.name()
            && n.local_id_num == number)
    }

    pub(super) fn safari_entry_answer(&mut self, yes: bool) {
        if !yes {
            self.dialogue = Some(Dialogue::new("Okay.\nPlease come again!"));
            self.push_player_back(Direction::Up);
            return;
        }
        if !self.try_enter_safari() {
            self.dialogue = Some(Dialogue::new("Oops!\nNot enough money!"));
            self.push_player_back(Direction::Up);
            return;
        }
        self.dialogue = Some(Dialogue::new(
            "That'll be ¥500, please!\\pWe only use a special kind of \nPOKé BALLS here.\\p{P} received 30 SAFARI BALLS\nfrom the attendant.",
        ));
    }

    /// The tile a ledge hop from `from` towards `dir` lands on: the near tile
    /// has to be the matching `MB_JUMP_*` (`GetLedgeJumpDirection`,
    /// src/event_object_movement.c:8303-8327 — it reads the behavior of the
    /// tile being stepped *into*, src/field_player_avatar.c:568-576) and the
    /// far tile has to be walkable. The ROM's own maps guarantee that second
    /// half; the port checks it so a bad map cannot strand the player past a
    /// wall (a failed check simply leaves the ledge a wall, as before).
    pub(super) fn ledge_hop_landing(&self, from: (i32, i32), dir: Direction) -> Option<(i32, i32)> {
        let (dx, dy) = direction_delta(dir);
        let (dx, dy) = (dx as i32, dy as i32);
        let ledge = (from.0 + dx, from.1 + dy);
        let land = (ledge.0 + dx, ledge.1 + dy);
        if ledge_jump_direction(self.map.behavior_at(ledge.0, ledge.1)) != Some(dir) {
            return None;
        }
        let in_bounds = land.0 >= 0
            && land.1 >= 0
            && land.0 < self.map.map_width() as i32
            && land.1 < self.map.map_height() as i32;
        if !in_bounds {
            return None;
        }
        // The step over the ledge is measured from the ledge tile itself.
        let collide = Collide {
            registry: &self.registry,
            map: &self.map,
            events: &self.events,
            npcs: &self.npcs,
            from: ledge,
            elevation: self.player_elevation.as_ref().map(|e| e.current),
                    objects: Some(self.object_collision_samples()),
        };
        if collide.is_blocked(land.0, land.1) {
            return None;
        }
        Some(land)
    }

    /// `PlayerJumpLedge(direction)` (src/field_player_avatar.c:905-909):
    /// `PlaySE(SE_LEDGE)` and the `jump_2_*` action over the ledge. The stat
    /// is bumped where the collision resolves
    /// (`CheckForObjectEventCollision`, `:573-576`), i.e. right here.
    pub(super) fn start_ledge_hop(&mut self, dir: Direction, land: (i32, i32)) {
        self.set_player_copyable_movement(8);
        let (dx, dy) = direction_delta(dir);
        let (ax, ay) = (self.actor.px(), self.actor.py());
        self.set_player_facing(dir);
        self.walk_player_animation(firered_data::movement::Speed::Normal,false);
        self.start_shadow(ObjectSlotOwner::Player, self.actor.tile(), dir, 2);
        self.ledge_hop = Some(LedgeHop {
            dir,
            from: (ax, ay),
            // Two tiles: the ledge and the tile beyond it.
            to: (
                ax + dx as f32 * 2.0 * MT as f32,
                ay + dy as f32 * 2.0 * MT as f32,
            ),
            land,
            frame: 0,
        });
        self.ledges_hopped += 1;
        self.sfx.play(firered_data::sfx::SE_LEDGE);
    }

    /// One airborne frame: the same arc the objects' `jump_2_*` draws
    /// (`sJumpY_High`, `Npc::jump_z` on the player side). The tile the player
    /// crosses mid-air is *not* an arrival — only the landing tile runs
    /// [`Self::on_arrive`], so no warp, map edge or coordinate trigger can
    /// fire over the ledge.
    pub(super) fn advance_ledge_hop(&mut self, mut hop: LedgeHop) {
        hop.frame += 1;
        let t = hop.frame as f32 / LEDGE_HOP_FRAMES as f32;
        let (px, py) = (
            hop.from.0 + (hop.to.0 - hop.from.0) * t,
            hop.from.1 + (hop.to.1 - hop.from.1) * t,
        );
        let (ax, ay) = (self.actor.px(), self.actor.py());
        self.actor.nudge(px - ax, py - ay);
        self.player_jump_z = firered_data::movement::JumpDistance::Far.arc_y(hop.frame.saturating_sub(1));
        if hop.frame == 16 { self.shift_shadow_halfway(ObjectSlotOwner::Player, hop.dir); }
        if hop.frame >= LEDGE_HOP_FRAMES {
            self.player_animation.paused=true;
            self.end_shadow(ObjectSlotOwner::Player);
            self.player_jump_z = 0;
            self.actor.place(hop.land.0, hop.land.1, hop.dir);
            self.walk_parity = !self.walk_parity; // alternate legs next step
            // The landing's own ground effects (`GetAllGroundEffectFlags_
            // OnFinishStep` → `GetGroundEffectFlags_JumpLanding`,
            // src/event_object_movement.c:8204-8240): landing on tall grass
            // rustles it (`GroundEffect_JumpOnTallGrass`, :8590-8610), and
            // because the hop already *entered* the tile the shortened spawn
            // variant plays (`gFieldEffectArguments[7] = 1` →
            // `SeekSpriteAnim(sprite, 4)` — the *argument*, not the sprite's own
            // `data[7]`, which comes up 0 like the step variant's) — unless the
            // step's own rustle for this tile is still up
            // (`FindTallGrassFieldEffectSpriteId`). M995, M1001.
            self.spawn_jump_landing(ObjectSlotOwner::Player,hop.land);
            self.on_arrive(hop.land.0, hop.land.1);
        } else {
            self.ledge_hop = Some(hop);
        }
    }

    /// `…_Movement_ForcePlayerExit` / `…_Movement_WalkDown`: one step back off
    /// the trigger tile, the way the scene's own movement script walks the
    /// player (`Route23_Movement_WalkDown` steps south, the lab's
    /// `…_Movement_PlayerWalkUp` north).
    pub(super) fn push_player_back(&mut self, dir: Direction) {
        let (x, y) = self.actor.tile();
        let (dx, dy) = match dir {
            Direction::Up => (0, 1),
            Direction::Down => (0, -1),
            Direction::Left => (1, 0),
            Direction::Right => (-1, 0),
        };
        self.actor.place(x + dx, y + dy, dir);
        if let Some(slot)=self.object_slot_for(ObjectSlotOwner::Player) {self.object_coordinates[slot].reposition_port((x+dx,y+dy));}
        self.center_camera();
    }

    /// `TryRunCoordEventScript` (`field_control_avatar.c:1025-1042`): a coord
    /// event fires only while its map var still reads `var_value` — the
    /// "armed" test every map script in the decomp leans on (a temp var is
    /// re-armed by OnTransition on each visit, a `VAR_MAP_SCENE_*` one stays
    /// where the story left it).
    pub(super) fn coord_armed(ce: &firered_data::events::CoordEvent, vars: &firered_data::vars::VarStore) -> bool {
        if ce.var.is_empty() {
            return true;
        }
        vars.get(&ce.var) == ce.var_value.parse::<u16>().unwrap_or(0)
    }

    /// GetPlayerPosition uses PlayerGetElevation (previousElevation), not
    /// currentElevation. Only a coordinate event's elevation0 is a wildcard.
    pub(super) fn coord_elevation_matches(&self, event_elevation: i32) -> bool {
        event_elevation == 0 || event_elevation == i32::from(
            self.player_elevation.as_ref().map_or(0, |state| state.previous))
    }

    /// The reaction a coord event's script label stands for (the map data
    /// carries the label; the scene itself is written here). Returns true when
    /// the tile takes over the step.
    pub(super) fn run_coord_script(&mut self, script: &str) -> bool {
        if self.events.coord_events.iter().any(|e|e.kind=="studio_trigger" && e.script.as_deref()==Some(script)) {return self.start_authored_event_script(script);}
        // Ho-Oh's scriptless object is approached by the original coordinate
        // event (9,12/elevation3/TEMP1=0), not by an A interaction. The caller
        // has checked coordinates, original previousElevation and variable
        // gates. The dispatcher must not impose a second species-specific gate.
        if self.map.name() == "NavelRock_Summit"
            && script == "NavelRock_Summit_EventScript_HoOh"
            && firered_data::object_scripts::is_trigger_runnable(script)
        {
            return self.queue_hooh_coordinate_script();
        }
        // The cave's poacher encounter owns its battle, rocket exits and
        // final story flags. A map entry alone cannot replace this scene.
        if matches!(self.map.name(), "FourIsland_IcefallCave_Back" | "MtEmber_Exterior"
                    | "FiveIsland_RocketWarehouse")
            && firered_data::object_scripts::is_trigger_runnable(script)
        {
            return self.start_script(script, None);
        }
        // M579: the Trainer Tower's own rows — the lobby's entry trigger (the
        // counter tile that asks for the challenge) and the floors' battle
        // rows — run straight off the compiled trigger table
        // (`assets/scripts/triggers.json`), which is what makes the tower's
        // scenes the scripts' own. The rest of the maps keep their
        // hand-written branches below.
        if self.map.name().starts_with("TrainerTower_")
            && firered_data::object_scripts::is_trigger_runnable(script)
        {
            return self.start_script(script, None);
        }
        // Oak's lab row 8 is the scripts' own too (M719). The same three tiles
        // carry six coord events: `…_LeaveStarterSceneTrigger` while the map var
        // is 2 (OAK stops you before you pick) and `…_RivalBattleTrigger{Left,
        // Mid,Right}` at 3 (the rival challenges as you head for the door) —
        // data/maps/PalletTown_ProfessorOaksLab/map.json. Both are chains of
        // `applymovement` + `msgbox` + `trainerbattle_earlyrival`, so they run
        // off the compiled trigger table.
        //
        // Pallet Town's own rows go the same way since M720: the grass
        // intercept (`…_OakTrigger{Left,Right}`) is the whole scene — Oak's
        // `addobject`, his two boxes with the delays between them, the
        // exclamation, `opendoor 16,13` and the warp into the lab
        // (data/maps/PalletTown/scripts.inc:169-215).
        if matches!(
            self.map.name(),
            "PalletTown" | "PalletTown_ProfessorOaksLab"
        ) && firered_data::object_scripts::is_trigger_runnable(script)
        {
            return self.start_script(script, None);
        }
        // Seven tile rows the port used to answer by hand are the scripts' own
        // now (M755). Each is `runnable` in the trigger table and asks for
        // nothing the port lacks:
        //
        // * `EventScript_Set{Entering,Exiting}CyclingRoad`
        //   (data/event_scripts.s:1143-1153) only move VAR_MAP_SCENE_ROUTE16 —
        //   `FLAG_SYS_ON_CYCLING_ROAD` is Route16/18's own business
        //   (`Route16_OnTransition` sets it through
        //   `…_OnTransitionCyclingRoad`, the gate houses clear it), so the port
        //   stops keeping a second copy of that state on this row;
        // * `VermilionCity_EventScript_ExitedTicketCheck`
        //   (VermilionCity/scripts.inc:184-188) resets the ticket-check var as
        //   the player leaves the sailor's row;
        // * `PokemonTower_5F_EventScript_{PurifiedZone,ExitPurifiedZone}`
        //   (PokemonTower_5F/scripts.inc:8-24): the 3x3 zone heals through
        //   `special HealPlayerParty` and speaks its own line, the exit ring
        //   re-arms it with `setvar VAR_TEMP_1, 0`;
        // * `SeafoamIslands_B4F_EventScript_UpwardCurrent`
        //   (SeafoamIslands_B4F/scripts.inc:68-82): the current walks the
        //   player one tile up (`applymovement LOCALID_PLAYER,
        //   SeafoamIslands_B4F_Movement_WalkUp`);
        // * `MtMoon_B2F_EventScript_MiguelTrigger`
        //   (MtMoon_B2F/scripts.inc:14-22): MIGUEL's walk-on carries the whole
        //   encounter — the intro box, `playbgm MUS_ENCOUNTER_GYM_LEADER` and
        //   the post-battle "we each take a fossil" line the hand-written
        //   version dropped.
        if matches!(
            script,
            "EventScript_SetEnteringCyclingRoad"
                | "EventScript_SetExitingCyclingRoad"
                | "VermilionCity_EventScript_ExitedTicketCheck"
                | "PokemonTower_5F_EventScript_PurifiedZone"
                | "PokemonTower_5F_EventScript_ExitPurifiedZone"
                | "SeafoamIslands_B4F_EventScript_UpwardCurrent"
                | "MtMoon_B2F_EventScript_MiguelTrigger"
                // TEMP1 is armed by CheckUnlockGym from the mansion's found
                // flag. The original scene owns the delay, text and walk back.
                | "CinnabarIsland_EventScript_GymDoorLocked"
        ) && firered_data::object_scripts::is_trigger_runnable(script)
        {
            return self.start_script(script, None);
        }
        // Route 22's gatehouse and Route 23's seven checkpoints (M756): each
        // guard trigger carries its own tier — `setvar VAR_TEMP_1, N`,
        // `setvar VAR_0x8009, LOCALID_…_BADGE_GUARD`, `bufferstdstring STR_VAR_1,
        // STDSTRING_…_BADGE`, then the shared check
        // (data/scripts/route23.inc:115-198) — so the port's tier table and its
        // two hand-written lines are gone: a recognition plays the fanfare, a
        // refusal boos and walks the player one tile back down. The rows are
        // armed by `VAR_MAP_SCENE_ROUTE23` (`coord_armed`), and the scripts push
        // it themselves with `copyvar VAR_MAP_SCENE_ROUTE23, VAR_TEMP_1` — the
        // same chain the hand-written version kept by hand.
        if matches!(self.map.name(), "Route22_NorthEntrance" | "Route23")
            && firered_data::object_scripts::is_trigger_runnable(script)
        {
            return self.start_script(script, None);
        }
        // The two Cycling Road gate houses run from the compiled table now
        // (M786): their five counter rows per house (`setvar VAR_0x8008, 0..4`,
        // then `…_NeedBikeTrigger`: the "Excuse me! Wait up!" box, the walk up
        // to the counter for that row, "No pedestrians on CYCLING ROAD!" and
        // `Movement_WalkRight` back out) and the `Set{Entering,Exiting}
        // CyclingRoad` rows that move `VAR_MAP_SCENE_ROUTE16`. The rows are
        // armed through `VAR_TEMP_1`, which OnTransition clears while the
        // bicycle is in hand (see enter_map). The hand-written pair below stays
        // as the fallback.
        if matches!(
            self.map.name(),
            "Route16_NorthEntrance_1F" | "Route18_EastEntrance_1F"
        ) && firered_data::object_scripts::is_trigger_runnable(script)
        {
            return self.start_script(script, None);
        }
        // "No pedestrians on CYCLING ROAD": the gate houses' counter row
        // (`Route16_NorthEntrance_1F/scripts.inc:18-64`; OnTransition disarms
        // the row once the bicycle is in hand, which the coord gate applies
        // through VAR_TEMP_1 — see enter_map).
        if script.contains("_EventScript_NeedBikeTrigger") {
            if self.got_bike {
                return false;
            }
            self.dialogue = Some(Dialogue::new(
                "Excuse me!\nWait up, please!\\pNo pedestrians are allowed on\nCYCLING ROAD!",
            ));
            self.push_player_back(Direction::Up);
            return true;
        }
        // The lab's south row is the corpus's own now (see the
        // `PalletTown_ProfessorOaksLab` gate above, M719).
        // Viridian City's three street rows are the corpus's own too (M754).
        // The sleepy old man waves you off the south road
        // (`ViridianCity_EventScript_RoadBlocked` — he lies there while
        // VAR_MAP_SCENE_VIRIDIAN_CITY_OLD_MAN reads 0), the gym doors answer
        // with the doorstep scene (`…_GymDoorLocked`, armed while its own var
        // reads 0; the map's OnTransition unlocks it at seven badges through
        // `…_TryUnlockGym`), and the route-22 side lane starts the catching
        // lesson (`…_TutorialTrigger{Left,Right}` at var 1 — the two walk-ins,
        // the `special StartOldManTutorialBattle` WEEDLE, and the TEACHY TV
        // the lesson hands over). Each tile is armed by its own coord event
        // (`coord_armed`), so the var is the whole gate.
        if self.map.name() == "ViridianCity"
            && firered_data::object_scripts::is_trigger_runnable(script)
        {
            return self.start_script(script, None);
        }
        // Pallet Town's grass intercept is the corpus's own now (see the
        // PalletTown gate above, M720).
        // …and by the rival ambush's three rows (M781): `setvar VAR_TEMP_1`
        // with the two `setobjectxyperm` variants, the `RivalEnter` walk-in,
        // the intro box, the `VAR_STARTER_MON` battle, `famechecker
        // FAMECHECKER_BILL`, and the FAME CHECKER present (the "little present
        // as a favor" pair with its own `setflag FLAG_GOT_FAME_CHECKER` +
        // `giveitem` + explanation) before his exit walk.
        if self.map.name() == "CeruleanCity"
            && firered_data::object_scripts::is_trigger_runnable(script)
        {
            return self.start_script(script, None);
        }
        // Cerulean City's rival ambush (`CeruleanCity/scripts.inc:16-44`): the
        // three approach tiles all hand over to the same scene. The
        // hand-written reconstruction below stays as the fallback.
        if script.starts_with("CeruleanCity_EventScript_RivalTrigger") {
            if self.story_flags.iter().any(|f| f == "cerulean_rival_done") || self.party.is_empty() {
                return false;
            }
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
        // Pewter's own rows run from the compiled table now (M784): the gym
        // guide's four walk-on tiles (`VAR_MAP_SCENE_PEWTER_CITY` 0: his
        // `Follow me!` box, `MUS_FOLLOW_ME`, the three-way lead walk to the gym
        // door, `Go take on BROCK!` and his exit with `clearflag
        // FLAG_HIDE_PEWTER_CITY_GYM_GUIDE`), the running-shoes aide's three at
        // var 1 (the `AideNoticePlayer` run-up and the whole gift scene) and
        // the museum counter's three (`VAR_MAP_SCENE_PEWTER_CITY_MUSEUM_1F` 0:
        // the ¥50 ask and its own walk). The hand-written scenes below stay as
        // the fallback.
        if matches!(self.map.name(), "PewterCity" | "PewterCity_Museum_1F")
            && firered_data::object_scripts::is_trigger_runnable(script)
        {
            return self.start_script(script, None);
        }
        // The museum's three counter tiles (PewterCity_Museum_1F/scripts.inc:
        // 34-56): the ¥50 ask, gated on VAR_MAP_SCENE_PEWTER_CITY_MUSEUM_1F.
        // Each doorway's own label stashes which tile it was
        // (`setvar VAR_TEMP_1, 0/1/2`, `:33-56`) — the counter walk reads it.
        if script.starts_with("PewterCity_Museum_1F_EventScript_EntranceTrigger") {
            let row = if script.ends_with("Left") {
                0
            } else if script.ends_with("Mid") {
                1
            } else {
                2
            };
            self.vars.set("VAR_TEMP_1", row);
            self.museum_ticket_ask();
            return true;
        }
        // The ship and tower rival rows run from the compiled table now (M782):
        // `SSAnne_2F_Corridor`'s three tiles (`setvar VAR_TEMP_1`, `playse
        // SE_EXIT`, `addobject`, the walk-in and the `VAR_STARTER_MON` battle,
        // `MUS_RIVAL_EXIT` and the leave) and `PokemonTower_2F`'s two (the
        // exclamation + `Delay48` pair, the same battle shape).
        if matches!(self.map.name(), "SSAnne_2F_Corridor" | "PokemonTower_2F")
            && firered_data::object_scripts::is_trigger_runnable(script)
        {
            return self.start_script(script, None);
        }
        // Silph Co's two floors go the same way (M783): 7F's rival rows (the
        // exclamation + the walk-in, `RivalWhatKeptYou`/`RivalIntro`, the
        // `VAR_STARTER_MON` battle, `SE_WARP_IN` and his warp-out) and 11F's
        // Giovanni rows (`WalkInPlaceFasterDown`, `delay 25`, his intro, the
        // `BOSS_GIOVANNI_2` fight and the `fadescreen` sweep of him and his two
        // grunts with `FLAG_HIDE_SAFFRON_ROCKETS`/`FLAG_HIDE_SAFFRON_CIVILIANS`).
        if matches!(self.map.name(), "SilphCo_7F" | "SilphCo_11F")
            && firered_data::object_scripts::is_trigger_runnable(script)
        {
            return self.start_script(script, None);
        }
        // The rival's walk-on challenges on the ship, in the tower and at
        // Silph Co (`SSAnne_2F_Corridor/scripts.inc:4-22`,
        // `PokemonTower_2F/scripts.inc:8-20`, `SilphCo_7F/scripts.inc:20-33`,
        // `SilphCo_11F/scripts.inc:46-60`): the approach tiles hand over to the
        // same battle the talk-line starts (see STORY_TRAINERS).
        if script.ends_with("_EventScript_RivalTrigger")
            || script.ends_with("_EventScript_RivalTriggerLeft")
            || script.ends_with("_EventScript_RivalTriggerMid")
            || script.ends_with("_EventScript_RivalTriggerRight")
            || script.ends_with("_EventScript_RivalTriggerTop")
            || script.ends_with("_EventScript_RivalTriggerBottom")
            || script.ends_with("_EventScript_RivalTriggerDown")
        {
            return self.story_rival_walk_on();
        }
        if script.ends_with("_EventScript_GiovanniTriggerLeft")
            || script.ends_with("_EventScript_GiovanniTriggerRight")
        {
            return self.story_rival_walk_on();
        }
        // Pokémon Tower 6F: the ghost Marowak bars the stairway until the
        // SILPH SCOPE unveils it (`PokemonTower_6F/scripts.inc:4-30`); the
        // fight sets VAR_MAP_SCENE_POKEMON_TOWER_6F = 1 (`:29`).
        if script == "NavelRock_Summit_EventScript_HoOh"
            && firered_data::object_scripts::is_trigger_runnable(script) {
            return self.start_script(script, None);
        }
        if script == "PokemonTower_6F_EventScript_MarowakGhost"
            && firered_data::object_scripts::is_trigger_runnable(script) {
            return self.start_script(script, None);
        }
        // Vermilion's four rows run from the compiled table now (M785): the
        // gangway ticket check (`CheckTicket{Left,Right}` → `…_CheckTicket`: the
        // sailor turns to face you, `VAR_MAP_SCENE_VERMILION_CITY == 3` takes
        // the post-game Seagallop branches with their Rainbow/Tri-Pass
        // choices, `FLAG_GOT_SS_TICKET` flashes the ticket and arms
        // `VAR_VERMILION_CITY_TICKET_CHECK_TRIGGER`, otherwise the refusal walks
        // you back up the pier) and the `…_ExitedTicketCheck` pair that re-arms
        // it as you leave the row. The hand-written pair below stays as the
        // fallback.
        if self.map.name() == "VermilionCity"
            && firered_data::object_scripts::is_trigger_runnable(script)
        {
            return self.start_script(script, None);
        }
        // S.S. ANNE gangway ticket check (`VermilionCity/scripts.inc:174-216`):
        // the sailor asks for the ticket, flashing it lets you aboard; the row
        // below re-arms the check (`VAR_VERMILION_CITY_TICKET_CHECK_TRIGGER`).
        if script.starts_with("VermilionCity_EventScript_CheckTicket") {
            if self.story_flags.iter().any(|f| f == "ss_ticket_checked") {
                return false;
            }
            self.vars.set("VAR_VERMILION_CITY_TICKET_CHECK_TRIGGER", 1);
            if self.bag.count("SS_TICKET") > 0 {
                self.story_flags.push("ss_ticket_checked".into());
                self.dialogue = Some(Dialogue::new(&format!(
                    "Welcome to the S.S. ANNE!\\pExcuse me, do you have a ticket?\\p{P} flashed the S.S. TICKET!\\pGreat!\\nWelcome to the S.S. ANNE!",
                    P = self.player_name,
                )));
            } else {
                self.dialogue = Some(Dialogue::new(&format!(
                    "Welcome to the S.S. ANNE!\\pExcuse me, do you have a ticket?\\p{P} doesn't have the needed\\nS.S. TICKET.\\pSorry!\\pYou need a ticket to get aboard.",
                    P = self.player_name,
                )));
                self.push_player_back(Direction::Up);
            }
            return true;
        }
        // Pewter City's gym guide walks you to the gym the first time you pass
        // (`PewterCity/scripts.inc:256-282`, armed on
        // VAR_MAP_SCENE_PEWTER_CITY == 0) and the running-shoes aide's row
        // fires once that scene has run (`:662-681`, armed on == 1).
        if script.starts_with("PewterCity_EventScript_GymGuideTrigger") {
            self.vars.set("VAR_MAP_SCENE_PEWTER_CITY", 1);
            if !self.story_flags.iter().any(|f| f == "pewter_gym_guide_done")
                && !self.defeated_trainers.iter().any(|t| t == "LEADER_BROCK")
            {
                self.story_flags.push("pewter_gym_guide_done".into());
                // `PewterCity_EventScript_GymGuide` (scripts.inc:12-36): the
                // guide walks the player to the gym door and then leaves —
                // `applymovement` pairs with `waitmovement 0` between them,
                // and the exit walk ends with `removeobject`.
                let guide = "PewterCity_EventScript_GymGuide".to_string();
                self.start_cutscene(vec![
                    CutsceneStep::Say(
                        "You're a TRAINER, right?\\pBROCK's looking for new\\nchallengers. Follow me!",
                    ),
                    CutsceneStep::Bgm("MUS_FOLLOW_ME"),
                    CutsceneStep::Move {
                        who: None,
                        label: "PewterCity_Movement_PlayerWaitForGuideEast",
                        wait: true,
                    },
                    CutsceneStep::Move {
                        who: Some(guide.clone()),
                        label: "PewterCity_Movement_GuideMoveToLeadEast",
                        wait: true,
                    },
                    CutsceneStep::Move {
                        who: None,
                        label: "PewterCity_Movement_PlayerWalkToGymEast",
                        wait: true,
                    },
                    CutsceneStep::Move {
                        who: Some(guide.clone()),
                        label: "PewterCity_Movement_GuideWalkToGymEast",
                        wait: true,
                    },
                    CutsceneStep::Say("Go take on BROCK!"),
                    CutsceneStep::Move {
                        who: Some(guide.clone()),
                        label: "PewterCity_Movement_GymGuideExit",
                        wait: true,
                    },
                    CutsceneStep::Remove(guide),
                    CutsceneStep::Flag("hidden:FLAG_HIDE_PEWTER_CITY_GYM_GUIDE".into()),
                ]);
                return true;
            }
            return false;
        }
        if script.starts_with("PewterCity_EventScript_RunningShoesAideTrigger") {
            // `setvar VAR_TEMP_1, 1/2/3` per tile (`:661-675`).
            let row = if script.ends_with("Top") {
                1
            } else if script.ends_with("Mid") {
                2
            } else {
                3
            };
            return self.running_shoes_aide_scene(row);
        }
        // The four Saffron gate houses run from the compiled table now (M785):
        // each hash's three rows (`setvar VAR_TEMP_1, 0/1/2`, the player's turn
        // toward the counter, then the shared `…_GuardTrigger`) hold the whole
        // scene — `FLAG_GOT_TEA` picks the thirsty refusal (with its own
        // `BlockPlayerEntry` walk) or the tea branch (`removeitem ITEM_TEA`,
        // the walk to the guard, the shared-tea line and
        // `setvar VAR_MAP_SCENE_ROUTE5_ROUTE6_ROUTE7_ROUTE8_GATES, 1`). The
        // hand-written scene below stays as the fallback.
        if matches!(
            self.map.name(),
            "Route5_SouthEntrance"
                | "Route6_NorthEntrance"
                | "Route7_EastEntrance"
                | "Route8_WestEntrance"
        )
        {
            if self.vars.get("VAR_MAP_SCENE_ROUTE5_ROUTE6_ROUTE7_ROUTE8_GATES") == 0
                && firered_data::object_scripts::is_trigger_runnable(script)
            {
                return self.start_script(script, None);
            }
        }
        // The four Saffron gate houses share one scene
        // (`…_EventScript_GuardTrigger{,Left,Mid,Right}`,
        // Route5_SouthEntrance/scripts.inc:8-47 and its three siblings): the
        // guard is thirsty, TEA opens every gate (they share
        // VAR_MAP_SCENE_ROUTE5_ROUTE6_ROUTE7_ROUTE8_GATES).
        if script.contains("_EventScript_GuardTrigger")
            && matches!(
                self.map.name(),
                "Route5_SouthEntrance"
                    | "Route6_NorthEntrance"
                    | "Route7_EastEntrance"
                    | "Route8_WestEntrance"
            )
        {
            if self.bag.count("TEA") > 0 {
                self.bag.take("TEA");
                self.story_flags.push("guards_given_tea".into());
                self.vars
                    .set("VAR_MAP_SCENE_ROUTE5_ROUTE6_ROUTE7_ROUTE8_GATES", 1);
                self.dialogue = Some(Dialogue::new(
                    "Oh, that TEA...\\nIt looks awfully tasty...\\pHuh? I can have this drink?\\nGee, thanks!\\n...\\nGlug, glug...\\n...\\nGulp...\\nIf you want to go to SAFFRON\\nCITY...\\n...\\nYou can go on through.\\pI'll share this TEA with the other\\nguards!",
                ));
            } else {
                self.dialogue = Some(Dialogue::new(
                    "I'm on guard duty.\\nGee, I'm thirsty, though!\\pOh, wait there, the road's closed.",
                ));
                self.push_player_back(Direction::Up);
            }
            return true;
        }
        // The sign lady's scene on the route-entrance tile is the corpus's own
        // since M721 (`PalletTown_EventScript_SignLadyTrigger` →
        // `…_SignLadyShowSign`): her two turns, the TRAINER TIPS page shown
        // through `signmsg` (so the box wears the plaque), and the START-menu
        // lesson with `SetWalkingIntoSignVars` arming the walk-away cancel.
        // The Safari Zone counter row (`FuchsiaCity_SafariZone_Entrance/
        // scripts.inc:82-130` AskEnterSafariZone): ¥500 buys the 600-step,
        // 30-ball visit. The warp above the counter only carries the player in
        // and no-ops while a visit is already paid for, so the fee is asked
        // here — where the decomp asks it.
        if script.starts_with("FuchsiaCity_SafariZone_Entrance_EventScript_EntryTrigger") {
            if firered_data::object_scripts::is_trigger_runnable(script) {
                return self.start_script(script, None);
            }
            if self.safari_active {
                return false;
            }
            if self.start_script(script, None) {
                return true;
            }
            self.pending_choice = Some(ChoiceAction::SafariEntry);
            self.dialogue = Some(Dialogue::with_choice(
                "Welcome to the SAFARI ZONE!\\pFor just ¥500, you can play the\nSAFARI GAME.\\pYou can roam the wide-open safari\nand catch what you like.\\pWould you like to play?",
                &["YES", "NO"],
            ));
            return true;
        }
        // The robbed yard's grunt steps out and challenges
        // (`CeruleanCity/scripts.inc:197-224`). His two rows run from the
        // compiled trigger table now (M779): the `setvar VAR_TEMP_1` pick, the
        // turn-in-place pair, `msgbox GruntIntro` (whose last page carries
        // `{PLAY_BGM}{MUS_ENCOUNTER_ROCKET}`), `trainerbattle_no_intro`, the
        // `VAR_MAP_SCENE_CERULEAN_CITY_ROCKET` step and `GruntDefeated`'s TM28
        // hand-over with its `fadescreen` + `removeobject` +
        // `setflag FLAG_GOT_TM28_FROM_ROCKET`. The hand-written walk-on below
        // stays as the fallback.
        if script.starts_with("CeruleanCity_EventScript_GruntTrigger") {
            if self.vars.get("VAR_MAP_SCENE_CERULEAN_CITY_ROCKET") != 0 {
                return false;
            }
            self.pending_cerulean_grunt = true;
            self.dialogue = Some(Dialogue::new(
                "Hey! Stay out!\nIt's not your yard!\\p…Huh?\nMe?\\pI'm an innocent bystander!\nDon't you believe me?",
            ));
            return true;
        }
        // Nugget Bridge's rocket steps up to you as well (M779): both approach
        // tiles carry `…_RocketTrigger{Left,Right}` → `…_RocketTrigger`, and the
        // compiled trigger rows hold the whole scene — the `call_if_eq
        // VAR_TEMP_1` pick between his two walks, the player's own
        // `WalkInPlaceFasterRight`, the prize box, `BattleRocket`'s
        // `giveitem_msg` + `waitbuttonpress` + `trainerbattle_no_intro` and the
        // `releaseall` at the end. The hand-written walk-on below stays as the
        // fallback.
        if self.map.name() == "Route24"
            && firered_data::object_scripts::is_trigger_runnable(script)
        {
            return self.start_script(script, None);
        }
        if script.starts_with("Route24_EventScript_RocketTrigger") {
            return self.rocket_bridge_walk_on();
        }
        // Route 22's rival (`Route22/scripts.inc:4-45` early, :155-198 late):
        // the six approach rows — the early three while VAR_MAP_SCENE_ROUTE22
        // reads 1, the late three at 3 — run from the compiled trigger table
        // now (M780). Each row's `setobjectxyperm` + `addobject` bring him on,
        // the `VAR_TEMP_1` pick chooses his walk-in, `VAR_STARTER_MON` picks the
        // battle (`trainerbattle_earlyrival`), and the exit movement +
        // `setvar VAR_MAP_SCENE_ROUTE22, 2/4` closes the scene. The
        // hand-written pair below stays as the fallback.
        if self.map.name() == "Route22"
            && firered_data::object_scripts::is_trigger_runnable(script)
        {
            return self.start_script(script, None);
        }
        if script.starts_with("Route22_EventScript_EarlyRivalTrigger") {
            return self.route22_rival_walk_on(false);
        }
        if script.starts_with("Route22_EventScript_LateRivalTrigger") {
            return self.route22_rival_walk_on(true);
        }
        // Karate master's challenge row (`SaffronCity_Dojo/scripts.inc:4-19`):
        // he turns to face you and the dojo's scene var moves to 1.
        // The Dojo's two rows run from the compiled table now (M785): the
        // master turns to face you and the dojo's scene var moves to 1
        // (`SaffronCity_Dojo/scripts.inc:3-19`), which is what arms his own
        // challenge on the mat.
        if self.map.name() == "SaffronCity_Dojo"
            && firered_data::object_scripts::is_trigger_runnable(script)
        {
            return self.start_script(script, None);
        }
        if script.starts_with("SaffronCity_Dojo_EventScript_TriggerMasterBattle") {
            self.vars.set("VAR_MAP_SCENE_SAFFRON_CITY_DOJO", 1);
            return false; // the sight battle itself is his own object script
        }
        // Three Island's two biker rows and One Island's Pokémon Center exit
        // rows run from the compiled table now (M1079). Three Island's y=27
        // row is the gang's boss intro (armed while `VAR_MAP_SCENE_THREE_ISLAND`
        // reads 2: PAXTON's walk-in, the five-box argument, `setvar … 3`), and
        // its y=26 row is the four-fight scene at 3 (the goons' own
        // `trainerbattle_no_intro`s, PAXTON's, the `fadescreen` sweep of the
        // seven of them and `setvar … 4`) — data/maps/ThreeIsland/scripts.inc:
        // 150-258. The Center's own four tiles are Bill's "we got it done"
        // scene (armed at `VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F == 2`,
        // which is what handing the METEORITE over leaves behind;
        // OneIsland_PokemonCenter_1F/scripts.inc:413-470). Each tile is armed
        // by its own coord event (`coord_armed`), so the var is the whole gate
        // — and both maps' rows were answered by hand before (see
        // STORY_TRAINERS' note and the biker-defeat block below), which is why
        // they are wired here.
        if matches!(
            self.map.name(),
            "ThreeIsland"
                | "OneIsland_PokemonCenter_1F"
                | "TradeCenter"
                | "BattleColosseum_2P"
                | "BattleColosseum_4P"
                | "RecordCorner"
        ) && firered_data::object_scripts::is_trigger_runnable(script)
        {
            return self.start_script(script, None);
        }
        // Authored event scripts share the object-script table with NPCs and
        // signs. Map-specific native handlers above retain their precedence.
        if firered_data::object_scripts::is_runnable(script) || self.studio_scene_draft.as_ref().is_some_and(|draft|draft.branches.contains_key(script)) {
            return self.start_script(script, None);
        }
        false
    }

    /// The ship / tower / Silph Co rival walk-ons: the same battle the object
    /// script starts on A, triggered by the approach row instead.
    pub(super) fn story_rival_walk_on(&mut self) -> bool {
        let (tid, line) = match self.map.name() {
            "SSAnne_2F_Corridor" => (
                "RIVAL_SS_ANNE_CHARMANDER",
                "{R}: Hey, {P}!\nLong time no see!\\pHow's your POKéMON?\\pMine's looking pretty good!\\pLet me show you!",
            ),
            "PokemonTower_2F" => (
                "RIVAL_POKEMON_TOWER_CHARMANDER",
                "{R}: Hey, {P}!\\pWhat are you doing here in\nLAVENDER TOWN?\\pYour POKéMON don't look dead!\\pI can at least make them\nfaint!",
            ),
            "SilphCo_7F" => (
                "RIVAL_SILPH_CHARMANDER",
                "{R}: Yo, {P}!\\pYou're late!\\pI've already taken care of the\nROCKETS up here!",
            ),
            "SilphCo_11F" => (
                "BOSS_GIOVANNI_2",
                "Ah, {P}!\nSo we meet again!\\pThe president and I are\ndiscussing a vital matter.\\pYou have no right to interfere!",
            ),
            _ => return false,
        };
        if self.defeated_trainers.iter().any(|t| t == tid) {
            return false;
        }
        if !self
            .npcs
            .iter()
            .any(|n| n.trainer_id.as_deref() == Some(tid))
            && !self.defeated_trainers.is_empty() && tid == "BOSS_GIOVANNI_2"
            && self.story_flags.iter().any(|f| f == Self::SAFFRON_ROCKETS_GONE)
        {
            return false;
        }
        self.pending_trainer_after_dialogue = Some(tid.to_string());
        self.dialogue = Some(Dialogue::new(
            &(line.to_string())
                .replace("{R}", &self.rival_name)
                .replace("{P}", &self.player_name),
        ));
        true
    }

    /// Nugget Bridge's rocket walks up to the player and challenges
    /// (`Route24/scripts.inc:25-46` — the nugget comes with the fight, see
    /// the object script): VAR_MAP_SCENE_ROUTE24 == 0 is the "not yet" arm.
    pub(super) fn rocket_bridge_walk_on(&mut self) -> bool {
        if self.vars.get("VAR_MAP_SCENE_ROUTE24") != 0 {
            return false;
        }
        if self.story_flags.iter().any(|f| f == "route24_nugget") {
            return false;
        }
        self.add_bag_item("NUGGET", 1);
        self.story_flags.push("route24_nugget".into());
        self.pending_trainer_after_dialogue = Some("TEAM_ROCKET_GRUNT_6".to_string());
        self.dialogue = Some(Dialogue::new(
            "Congratulations! You beat our\nfive contest TRAINERS!\\pYou just earned a fabulous prize!\\p{H} received a NUGGET from\nthe ROCKET!",
        ));
        true
    }

    /// Route 22's rival, walk-on flavour (`Route22/scripts.inc:4-45` early,
    /// `:155-198` late): the early one fights while
    /// VAR_MAP_SCENE_ROUTE22 is 1 (set when the dex is delivered), the late
    /// one at 3 (set by Giovanni's fall); both leave and push the var on.
    pub(super) fn route22_rival_walk_on(&mut self, late: bool) -> bool {
        let scene = self.vars.get("VAR_MAP_SCENE_ROUTE22");
        let want = if late { 3 } else { 1 };
        if scene != want {
            return false;
        }
        let starter = match self.party.first().map(|m| m.species.as_str()) {
            Some("BULBASAUR") => "CHARMANDER",
            Some("SQUIRTLE") => "BULBASAUR",
            _ => "SQUIRTLE",
        };
        let tid = format!("RIVAL_ROUTE22_{}_{}", if late { "LATE" } else { "EARLY" }, starter);
        self.vars.set("VAR_MAP_SCENE_ROUTE22", if late { 4 } else { 2 });
        self.pending_trainer_after_dialogue = Some(tid);
        self.dialogue = Some(Dialogue::new(if late {
            "{R}: What? You're here again?\\pYou must be getting ready for the\nPOKéMON LEAGUE.\\pThen let's see how good you are!\\p{H} challenged {R}!"
        } else {
            "{R}: Yo! {P}!\\pLet's see if you've gotten\nany stronger!\\p{H} challenged {R}!"
        }));
        true
    }

    /// The second `msgbox` a script's flag/var branch reaches
    /// (`firered_data::story_text`): the map assets carry only the first one,
    /// so these lines are transcribed with the decomp's own text labels and
    /// checked by `scripts/verify_story_text.py`.
    pub(super) fn branch_line(&self, script: &str) -> Option<&'static str> {
        let ctx = firered_data::story_text::CondCtx {
            story_flags: &self.story_flags,
            defeated_trainers: &self.defeated_trainers,
            vars: &self.vars,
            bag: &self.bag,
            // `checkplayergender`: the port's intro never asks, so the hero
            // is male (`gSaveBlock2Ptr->playerGender` 0).
            player_male: !self.player_female,
        };
        firered_data::story_text::branch_text(script, &ctx).map(|b| b.line())
    }

    /// Show the branch line for `script` if the state reaches one, and report
    /// whether it did (the caller returns early so the plain line never shows).
    pub(super) fn say_branch_line(&mut self, script: &str) -> bool {
        match self.branch_line(script) {
            Some(line) => {
                self.dialogue = Some(Dialogue::with_names(
                    line,
                    &self.player_name,
                    &self.rival_name,
                ));
                true
            }
            None => false,
        }
    }

    /// `checkitemspace` + `giveitem`: the ROM's pockets have hard slot counts
    /// (src/item.c:167-263) and a script that runs out of room reaches its own
    /// `…_NoRoomFor<Item>` label. The port asks the bag first; on a refusal it
    /// puts `VAR_RESULT` to 0 (the `checkitemspace` FALSE) and prints that
    /// label's line through `story_text`.
    pub(super) fn give_item_or(&mut self, item: &str, n: u16, no_room_script: &str) -> bool {
        if self.add_bag_item(item, n) {
            return true;
        }
        self.vars.set("VAR_RESULT", 0);
        self.say_branch_line(no_room_script);
        false
    }

    /// Start a cutscene's step queue (M560).
    pub(super) fn start_cutscene(&mut self, steps: Vec<CutsceneStep>) {
        let map = self.map.name().to_string();
        self.cutscene = Some(Cutscene { steps: steps.into(), map });
    }

}
