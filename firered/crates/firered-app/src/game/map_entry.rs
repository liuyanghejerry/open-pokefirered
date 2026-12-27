use super::*;

impl FireRedGame {
    /// Flags the port reveals by **walking into the room** whose scene brings
    /// the object in. The reference does it inside those scenes
    /// (`clearflag`/`addobject`); the port's scenes are hand-written, so the
    /// entry is the reveal. Everything else stays hidden until its own beat
    /// (`BROCK` → the running-shoes aide, the tower rescue → FUJI, …).
    ///
    /// M1080 pruned the four entries whose scenes are the data's own now (the
    /// Joyful Game Corner's punk and Cinnabar's three flags) — they were doing
    /// the reveal a *second* time, on top of the scripts', and undoing the
    /// `removeobject`s the scenes end with. See the two notes below.
    pub(super) fn revealed_on_entry(map_name: &str) -> &'static [&'static str] {
        match map_name {
            // `PalletTown_ProfessorOaksLab/scripts.inc:63,207` (the starter and
            // National-Dex scenes `addobject` him).
            "PalletTown_ProfessorOaksLab" => &["FLAG_HIDE_OAK_IN_HIS_LAB"],
            // The scriptless story rivals: the reference `addobject`s them from
            // the trigger tile the port stands them on
            // (`Route22/scripts.inc:27`, `SSAnne_2F_Corridor/scripts.inc:27`,
            // `CeruleanCity/scripts.inc:40`,
            // `PokemonLeague_ChampionsRoom/scripts.inc:67`).
            "Route22" => &["FLAG_HIDE_ROUTE_22_RIVAL"],
            "SSAnne_2F_Corridor" => &["FLAG_HIDE_SS_ANNE_RIVAL"],
            "CeruleanCity" => &["FLAG_HIDE_CERULEAN_RIVAL"],
            "PokemonLeague_ChampionsRoom" => &["FLAG_HIDE_OAK_IN_CHAMP_ROOM"],
            // M1080: Cinnabar's three left this table with the Joyful Game
            // Corner's punk (below) — the same double-fire, and the data owns
            // all of them: Blaine's defeat clears `FLAG_HIDE_CINNABAR_BILL`
            // (`CinnabarIsland_Gym/scripts.inc:62`), so does the Center's own
            // scene (`CinnabarIsland_PokemonCenter_1F/scripts.inc:46`) and the
            // Center's send-off to KANTO
            // (`OneIsland_PokemonCenter_1F/scripts.inc:484`); the pier's
            // decline clears `FLAG_HIDE_CINNABAR_POKECENTER_BILL`
            // (`CinnabarIsland/scripts.inc:161-170`); and the boat is the
            // scenes' own `addobject LOCALID_CINNABAR_SEAGALLOP`
            // (`CinnabarIsland/scripts.inc:193`), put away by
            // `setflag FLAG_HIDE_CINNABAR_SEAGALLOP` when it sails (:203).  The
            // reveal cleared all three on **every** entry to the island, which
            // undid the `removeobject`s that end the two post-game scenes
            // (`remove_object` raises the object's own flag): BILL stood on the
            // pier again every time the player came back, and the boat with him
            // — the pier m32's leg lands on (`playthrough_frlg.py`'s
            // `cinnabar_return_scene`) is the one that shows it.
            // TwoIsland's original SetShopState expansion scripts own the
            // three customers' hide flags, individually and in story order.
            // M1080: the Joyful Game Corner's punk left this table.  M1079 gave
            // the room's opening act to the data (it deleted the hand-written
            // stand-ins; §2.4 there), and this entry was the leftover: the
            // room's own scene —
            // `TwoIsland_JoyfulGameCorner_EventScript_HelpFindLostelleScene`
            // (`data/maps/TwoIsland_JoyfulGameCorner/scripts.inc:59-91`) — owns
            // him now, `addobject LOCALID_JOYFUL_GAME_CORNER_BIKER` for the
            // walk-in and `removeobject` when he leaves.  The reveal cleared his
            // hide flag on **every** entry to the room, so the `removeobject`
            // (which is what raises `FLAG_HIDE_TWO_ISLAND_GAME_CORNER_BIKER`,
            // `remove_object` above) was undone by the next door: he spawned on
            // his template tile (5,8) — the room's **only** warp — and the
            // player who walked back in after m31 could not leave.  m32 is the
            // leg that walks out of that door (`playthrough_frlg.py`'s
            // `leave_game_corner`); with the flag back to the new-game default
            // (`EventScript_ResetAllMapFlags`, data/event_scripts.s:1038) the
            // scene's own `addobject` is the only thing that puts him on the
            // field, which is what the cartridge does.
            _ => &[],
        }
    }







    /// `UpdateLoreleiDollCollection` (`src/field_specials.c`): the doll flags
    /// the reference *clears* per Hall-of-Fame clear count. The house's
    /// original OnTransition invokes this special before objects are spawned.
    pub(super) fn update_lorelei_dolls(&mut self) {
        let clears = self.game_stats.get("GAME_STAT_ENTERED_HOF") as usize;
        for (flag, min_clears) in Self::LORELEI_DOLLS {
            if clears >= *min_clears {
                self.clear_flag(flag);
            }
        }
    }



    /// What the object-visibility rule reads at spawn time (M567). Borrowed
    /// from the game rather than copied, so `spawn_npcs` stays a free function
    /// the new-game path can call before the struct exists.
    pub(super) fn spawn_state<'a>(&'a self, entry: (i32, i32), from_connection: bool) -> SpawnState<'a> {
        SpawnState {
            defeated: &self.defeated_trainers,
            picked: &self.picked_items,
            flags: &self.flags,
            story_flags: &self.story_flags,
            vars: &self.vars,
            national_dex_magic: self.national_dex_magic,
            boulders: &self.boulder_moves,
            hof_clears: self.game_stats.get("GAME_STAT_ENTERED_HOF") as usize,
            entry,
            from_connection,
            map_size: (self.map.map_width() as i32, self.map.map_height() as i32),
            outdoor: Self::map_type_is_outdoor(self.map.instance_map_type()),
            template_writes: &self.object_template_writes,
            // An authored event list owns its row coordinates, graphics and
            // movement. Native rows are indexed by the original header order
            // and cannot be overlaid onto a replacement list by array index.
            native_templates: (!self.studio.map_events.contains_key(self.map.name()))
                .then_some((self.map.name(), &self.object_templates)),
            registry: Some(&self.registry),
        }
    }

    /// Build sprite cache + NPC list from map object events. Objects whose
    /// trainer was defeated or whose item was already picked up are skipped,
    /// and since M567 so is every object whose own `flag` is set — the
    /// decomp's rule, which replaced the per-scene table this used to be.
    ///
    /// Returns the sprites, the NPCs, and the flags the obstacle rule set
    /// (the caller writes them, so the object stays hidden even after the
    /// player walks away from the edge).
    pub(super) fn spawn_npcs(
        map_name: &str,
        events: &MapEvents,
        state: &SpawnState<'_>,
        assets: Option<&firered_data::studio_graphics::PreviewSprites>,
    ) -> (Vec<(String, SpriteSheet)>, Vec<Npc>, Vec<String>) {
        Self::spawn_npcs_inner(map_name, events, state, assets, None)
    }

    pub(super) fn spawn_npcs_inner(
        map_name: &str,
        events: &MapEvents,
        state: &SpawnState<'_>,
        assets: Option<&firered_data::studio_graphics::PreviewSprites>,
        existing_active_npcs: Option<&[Npc]>,
    ) -> (Vec<(String, SpriteSheet)>, Vec<Npc>, Vec<String>) {
        let SpawnState {
            defeated,
            picked,
            flags,
            story_flags,
            vars,
            national_dex_magic,
            boulders,
            hof_clears,
            template_writes,
            native_templates,
            registry,
            entry,
            from_connection,
            map_size,
            outdoor,
        } = *state;
        let _ = (defeated, hof_clears);
        let mut sprites: Vec<(String, SpriteSheet)> = Vec::new();
        let mut npcs = if existing_active_npcs.is_some() {
            Vec::new()
        } else {
            Vec::with_capacity(events.objects.len())
        };
        let mut parked_flags: Vec<String> = Vec::new();
        // `TemplateIsObstacleAndVisibleFromConnectingMap`
        // (src/event_object_movement.c:1428-1466): an obstacle standing on the
        // edge the player just walked in through does not grow into the
        // doorway — the reference parks its own `FLAG_TEMP_11`-`FLAG_TEMP_1F`
        // on it for the visit.
        let edge_obstacle = |o: &firered_data::events::ObjectEvent| -> bool {
            let graphics = firered_data::object_graphics::ObjectGraphics::shared();
            // The native obstacle test precedes dynamic graphics resolution.
            let is_obstacle = graphics.num(&o.graphics_id).is_some_and(|id| matches!(id, 95 | 96));
            if !outdoor
                || !from_connection
                || !is_obstacle
            {
                return false;
            }
            // `SetHideObstacleFlag` only parks flags in the obstacle half of
            // the temp block.
            let num = flags.num(o.flag.as_deref().unwrap_or("")).unwrap_or(0);
            let (_, temp_end) = firered_data::flags::Flags::shared().temp_range();
            if num < 0x11 || num > temp_end {
                return false;
            }
            // The entry condition is written in view coordinates in the
            // reference (`pos.x == 0` is the west edge, i.e. the player's
            // map-local x is 0 here); the template side is map-local, which is
            // what `o.x`/`o.y` already are. `width`/`height` are the view sizes
            // minus the border (`VMap.Xsize - MAP_OFFSET_W - 1`, fieldmap.c:108).
            let (w, h) = map_size;
            let (px, py) = entry;
            (px == 0 && o.x <= MAP_OFFSET + 1)
                || (px == w - 1 && o.x >= w - MAP_OFFSET - 1)
                || (py == 0 && o.y <= MAP_OFFSET - 1)
                || (py == h - 1 && o.y >= h - MAP_OFFSET)
        };
        for (obj_index, header_event) in events.objects.iter().enumerate() {
            let spawn_template = native_templates.filter(|(name, _)| *name == map_name)
                .and_then(|(_, bank)| bank.for_spawn(map_name, obj_index));
            let native_template = spawn_template.map(|source| source.template);
            let object_map = spawn_template.map_or(map_name, |source| source.map);
            let early_local_id_num = header_event
                .object_id
                .unwrap_or_else(|| native_template.map_or((obj_index + 1) as u16, |t| u16::from(t.local_id())));
            if let Some(existing) = existing_active_npcs {
                if !from_connection
                    && existing.iter().any(|n| {
                        n.active && n.object_map == object_map && n.local_id_num == early_local_id_num
                    })
                {
                    continue;
                }
                if !from_connection && spawn_template.is_none_or(|s| !s.is_clone) {
                    let hidden_by_flag = if let Some(t) = native_template.filter(|_| story_flags.is_empty()) {
                        let fid = t.flag_id();
                        fid != 0 && flags.get_num(fid)
                    } else if let Some(flag) = &header_event.flag {
                        flags.get(flag) == Some(true)
                            || story_flags.iter().any(|f| f == flag || *f == format!("hidden:{flag}"))
                    } else {
                        false
                    };
                    if hidden_by_flag {
                        continue;
                    }
                }
            }
            let resolved_event = spawn_template.map(|source| {
                let mut event = if source.is_clone {
                    let registry = registry.expect("native clone spawning needs map registry");
                    let target_events = MapEvents::parse(registry.get(source.map).events_json())
                        .expect("embedded clone target events");
                    target_events.objects[usize::from(source.template.local_id()) - 1].clone()
                } else { header_event.clone() };
                let bytes = source.template.bytes();
                let (x, y) = source.template.position();
                event.x = i32::from(x); event.y = i32::from(y);
                event.graphics_id = source.template.graphics_id().to_string();
                event.elevation = bytes[8];
                event.movement_type = firered_data::object_templates::movement_type_name(bytes[9])
                    .unwrap_or("MOVEMENT_TYPE_NONE").to_string();
                event.movement_range_x = bytes[10] & 15;
                event.movement_range_y = bytes[10] >> 4;
                (event.movement_range_x, event.movement_range_y) =
                    firered_data::object_templates::live_movement_ranges(bytes[9],
                        event.movement_range_x, event.movement_range_y);
                event.trainer_type = match u16::from_le_bytes([bytes[12], bytes[13]]) {
                    1 => "TRAINER_TYPE_NORMAL", 2 => "TRAINER_TYPE_SEE_ALL_DIRECTIONS",
                    3 => "TRAINER_TYPE_BURIED", _ => "TRAINER_TYPE_NONE",
                }.to_string();
                event.trainer_sight = u16::from_le_bytes([bytes[14], bytes[15]]).to_string();
                let flag = source.template.flag_id();
                event.flag = if flag == 0 { None } else {
                    event.flag.filter(|name| flags.num(name) == Some(flag)).or_else(|| Some(flag.to_string()))
                };
                event
            });
            let o = resolved_event.as_ref().unwrap_or(header_event);

            let story = Self::STORY_TRAINERS
                .iter()
                .find(|t| t.0 == map_name && t.1 == header_event.x && t.2 == header_event.y);
            // The decomp's visibility test (TrySpawnObjectEvents,
            // src/event_object_movement.c:1792-1813): a template whose flag is
            // set does not get an object event. The port builds it anyway and
            // keeps it off the field (`hidden`), because the scripts bring
            // those objects in with `addobject` (`TrySpawnObjectEvent`,
            // :1653-1662 — it never looks at the flag), and M568 opens the
            // reference's whole 49-flag new-game list. `story_flags` still
            // carries the marker spelling of a set flag from older saves.
            // Authored flags have no native numeric ID; their saved name is
            // authoritative just as it is for has_flag and script conditions.
            let mut off_field = match &o.flag {
                Some(flag) => {
                    flags.get(flag) == Some(true)
                        || story_flags
                            .iter()
                            .any(|f| f == flag || *f == format!("hidden:{flag}"))
                }
                None => false,
            };
            if spawn_template.is_some_and(|source| source.is_clone)
                && native_template.is_some_and(|t| matches!(t.graphics_id(), 95 | 96))
                && (entry.0 - o.x).abs() <= MAP_OFFSET + 1
                && (entry.1 - o.y).abs() <= MAP_OFFSET - 1 {
                off_field = true;
            }
            if edge_obstacle(o) {
                if let Some(flag) = &o.flag {
                    parked_flags.push(flag.clone());
                }
                off_field = true;
            }
            // A beaten trainer **stays where they stand** (M568): the ROM only
            // stops the battle (`EventScript_NoTrainerBattle` = the script runs
            // on from the statement after `trainerbattle_*`, which the executor
            // does since M566) — the object leaves only if its own flag goes up
            // (a scene's `removeobject`/`setflag`).
            //
            // Legacy: saves written before M568 kept one-time pickups as a
            // list of scripts. Pickups raise the object's own `FLAG_HIDE_*`
            // now (`Std_FindItem`), so the list is only read, never written.
            if picked.contains(&o.script) {
                continue;
            }
            // Story-gated item balls (the Hideout's SILPH SCOPE) are the flag
            // rule now: their own `FLAG_HIDE_*` is one of the new-game ones and
            // the winning scene clears it (`STORY_ITEMS_GATED` retired, M568).
            // Cut trees and rock-smash rocks carry `FLAG_TEMP_1x` in the map
            // data, so the flag rule above already covers them — and because
            // the temp block is wiped on every map load, they grow back when
            // the player leaves, exactly like the ROM.
            // Every remaining "is this object out?" case — the Saffron
            // rockets, Bill's two shapes, the Nugget Bridge rocket, the
            // Vermilion aide, Lorelei's dolls, the fan club's late members —
            // is a `FLAG_HIDE_*` the data already carries and the port now
            // sets/clears where the ROM does (see `set_flag` call sites and
            // `update_lorelei_dolls`). One rule, no per-scene branches.
            let graphics = firered_data::object_graphics::ObjectGraphics::shared();
            // InitObjectEventStateFromTemplate first stores the dynamic result
            // in ObjectEvent.graphicsId. Sprite creation then independently
            // calls GetObjectEventGraphicsInfo on that live ID.
            let graphics_id = graphics.num(&o.graphics_id).map(|id| graphics.resolve(id, vars));
            let mut name = graphics_id
                .map(|id| graphics.sprite_name(id, vars).to_string()).unwrap_or_else(|| o.sprite_name());
            if name == "meteorite" { name = "pushable_boulder".to_string(); }
            #[cfg(target_os = "none")]
            let push_legacy_sheet = graphics_id.is_none() || assets.is_some();
            #[cfg(not(target_os = "none"))]
            let push_legacy_sheet = true;
            if push_legacy_sheet && !sprites.iter().any(|(n, _)| *n == name) {
                // Retain logical objects even when legacy sheet conversion is
                // absent. Native graphics ID 0 is Red; invisible journals use
                // movement visibility, not a special empty graphic.
                sprites.push((name.clone(), assets.map_or_else(||SpriteSheet::npc(&name),|assets|assets.npc(&name)).unwrap_or_else(SpriteSheet::blank)));
            }
            // `setobjectmovementtype` wrote this object's template during the
            // map's `OnTransition`: the spawn reads the rewritten row, not the
            // header's (M587).
            let movement_type = template_writes
                .iter()
                .find(|(m, l, w)| {
                    m.as_str() == map_name
                        && Some(l.as_str()) == o.local_id.as_deref()
                        && matches!(w, ObjectTemplateWrite::Movement(_))
                })
                .and_then(|(_, _, w)| match w {
                    ObjectTemplateWrite::Movement(t) => Some(t.as_str()),
                    _ => None,
                })
                .unwrap_or(o.movement_type.as_str());
            let movement_type = native_template.and_then(|t|
                firered_data::object_templates::movement_type_name(t.bytes()[9]))
                .unwrap_or(movement_type);
            let (movement, start_facing) = NpcMovement::parse(movement_type);
            let is_nurse = name == "nurse";
            // A clerk usually uses the `clerk` sprite; the Trainer Tower
            // MartClerk and a few receptionist-graphic shops reuse
            // `union_room_receptionist` — the mart_label is the real marker.
            let is_clerk = name == "clerk" || o.mart_label.is_some();
            let is_cut_tree = name == "cut_tree";
            let is_captain = name == "captain";
            let is_president = o.script.contains("EventScript_President");
            let is_lapras_guy = o.script.contains("LaprasGuy");
            let is_coin_clerk = o.script.contains("CoinsClerk");
            let is_daycare_man =
                o.script.contains("DaycareMan") || o.script.contains("DaycareWoman");
            // Story-bound trainer overrides (scriptless rival fights).
            let (trainer_id, trainer_type, sight) = if let Some(t) = story {
                (Some(t.3.to_string()), "TRAINER_TYPE_NORMAL".to_string(), t.5)
            } else {
                (
                    o.trainer_id.clone(),
                    o.trainer_type.clone(),
                    o.trainer_sight.parse().unwrap_or(0),
                )
            };
            // Strength boulders keep their pushed position (persisted).
            // The chain is walked to its **end**: `finish_boulder_push`
            // records one row per push, so a boulder shoved several tiles
            // holds as many rows, and the object's template is where the
            // *first* one started.  Reading only the first row put a
            // multi-push boulder back one tile on every map load — Victory
            // Road 1F's button boulder (M1064) is pushed eleven times and its
            // room needs a stair round trip in the middle.
            let pushed = {
                let mut cur = (o.x, o.y);
                let mut last = None;
                for _ in 0..256 {
                    match boulders
                        .iter()
                        .find(|b| b.map == map_name && b.x == cur.0 && b.y == cur.1)
                    {
                        Some(b) => {
                            last = Some(b);
                            cur = (b.nx, b.ny);
                        }
                        None => break,
                    }
                }
                last
            };
            // FRLG MoveProspectorToWall: before the National Dex the
            // prospector stands by the west wall at (6,3); once Oak's scene
            // has raised the ROM's pair he is back at his dig in the dug-out
            // room.  The question is the compiled `OnTransition`'s own —
            // `specialvar VAR_RESULT, IsNationalPokedexEnabled` — so this
            // rule and the script it mirrors cannot drift apart (M1082).
            let (ox, oy) =
                if o.script == "ThreeIsland_DunsparceTunnel_EventScript_Prospector"
                    && !national_dex_enabled(national_dex_magic, story_flags, flags, vars)
                {
                    (6, 3)
                } else {
                    (o.x, o.y)
                };
            // This load's `setobjectxyperm` writes beat the header's own tile
            // — the template the spawn reads was rewritten by the map's
            // `OnTransition` first (M587).
            let (ox, oy) = template_writes
                .iter()
                .find(|(m, l, w)| {
                    m.as_str() == map_name
                        && Some(l.as_str()) == o.local_id.as_deref()
                        && matches!(w, ObjectTemplateWrite::Position(..))
                })
                .and_then(|(_, _, w)| match w {
                    ObjectTemplateWrite::Position(x, y) => Some((*x, *y)),
                    _ => None,
                })
                .unwrap_or((ox, oy));
            let (ox, oy) = native_template.map(|t| {
                let (x, y) = t.position();
                // Retain the existing constructor's early prospector rule
                // until that constructor runs the real OnTransition callback.
                if o.script == "ThreeIsland_DunsparceTunnel_EventScript_Prospector"
                    && (i32::from(x), i32::from(y)) == (header_event.x, header_event.y)
                    && !national_dex_enabled(national_dex_magic, story_flags, flags, vars) { (ox, oy) }
                else { (i32::from(x), i32::from(y)) }
            }).unwrap_or((ox, oy));
            let (bpx, bpy, bhx, bhy) = match pushed {
                Some(b) => ((b.nx * MT) as f32, (b.ny * MT) as f32, b.nx, b.ny),
                None => ((ox * MT) as f32, (oy * MT) as f32, ox, oy),
            };
            npcs.push(Npc {
                sight_contact: false,
                object_map: object_map.to_string(),
                active: !off_field,
                frozen_frame: None,
                sprite_name: name,
                graphics_id,
                elevation: Some(firered_data::field_objects::FieldElevationSnapshot::from_template(
                    o.elevation, (bpx as i32 / MT, bpy as i32 / MT))),
                px: bpx,
                py: bpy,
                facing: if let Some(t) = story { t.4 } else { start_facing },
                facing_locked: false,
                inanimate: graphics_id.is_some_and(|id| graphics.inanimate(id, vars)),
                animation: {
                    let mut a = firered_data::object_animation::ObjectAnimation::default();
                    if !graphics_id.is_some_and(|id| graphics.inanimate(id, vars)) {
                        let d = if let Some(t) = story { t.4 } else { start_facing };
                        a.start(match d { Direction::Down => 0, Direction::Up => 1,
                            Direction::Left => 2, Direction::Right => 3 });
                    }
                    a
                },
                animation_advanced: false,
                movement_animation_initialized: false,
                animation_pause_before_freeze: None,
                animation_error: None,
                home_facing: if let Some(t) = story { t.4 } else { start_facing },
                // Off the field until a scene's `addobject` puts it out
                // (`TrySpawnObjectEvent`): the DottedHole thief is brought in
                // by the sapphire scene (SixIsland_DottedHole_SapphireRoom
                // /scripts.inc:14), the credits pair by the League's ending.
                hidden: off_field,
                sprite_invisible: movement_type == "MOVEMENT_TYPE_INVISIBLE",
                object_flag: o.flag.clone(),
                local_id: o.local_id.clone(),
                // The ROM's own numbering (`mapjson`: one-based list index).
                local_id_num: o.object_id.unwrap_or_else(||native_template.map_or((obj_index + 1) as u16, |t| u16::from(t.local_id()))),
                text: o.text.clone(),
                tower_opponent: None,
                movement,
                movement_type: movement_type.to_string(),
                trainer_idle: None, trainer_face_pending: None, trainer_ui_frozen: false, sprite_x2: 0,
                is_gym_leader: o.script.contains("EventScript_Brock")
                    || o.script.contains("EventScript_Gym")
                    || o.trainer_id.as_deref().is_some_and(|t| {
                        t.starts_with("LEADER_")
                            || t.starts_with("ELITE_FOUR_")
                            || t.starts_with("CHAMPION_")
                    }),
                script: o.script.clone(),
                trainer_id,
                trainer_type,
                sight: if o.prize_counter.is_some(){0}else{sight},
                item: o.item.clone(),
                is_nurse,
                is_clerk,
                mart_label: o.mart_label.clone(),
                prize_counter: o.prize_counter.clone(),
                is_cut_tree,
                is_captain,
                is_president,
                is_lapras_guy,
                is_coin_clerk,
                is_daycare_man,
                home: (bhx, bhy),
                range: (o.movement_range_x as i32, o.movement_range_y as i32),
                route: NpcMovement::route_from(movement_type),
                route_idx: 0,
                walking_to: None,
                slow_walk_elapsed: None,
                wander_needs_dock: false,
                first_dock_pending: true,
                // Object creation does not execute a movement callback.
                cooldown: 0,
                walk_parity: false,
                walk_in_place: false,
                script_step: false,
                jump_z: 0,
                back_forth_leg: None,
                bow: None,
                obstacle: None,
            });
        }
        (sprites, npcs, parked_flags)
    }

    pub(super) fn spawn_current_map_npcs(&mut self, tx: i32, ty: i32, from_connection: bool,
        connection_delta: (i32, i32)) {
        // Keep the connected map's live instances beside their fixed ObjectEvent
        // slots until this phase actually runs. Authored OnTransition callbacks
        // may yield; moving the vector out earlier leaves dangling NPC owners.
        let retained_objects = if from_connection {
            Some((std::mem::take(&mut self.npcs), std::mem::take(&mut self.sprites)))
        } else {
            self.npcs = Vec::new();
            self.sprites = Vec::new();
            None
        };
        // Respawn NPCs for the new map.
        let (sprites, npcs, parked) = {
            let state = self.spawn_state((tx, ty), from_connection);
            Self::spawn_npcs(self.map.name(), &self.events, &state, self.studio.npc_assets.as_deref())
        };
        for flag in parked {
            self.set_flag(&flag);
        }
        let fresh_objects = if let Some((old_npcs, old_sprites)) = retained_objects {
            self.teachy_camera.rebase(((connection_delta.0 * MT) as i16,
                                      (connection_delta.1 * MT) as i16));
            self.npcs = old_npcs;
            self.sprites = old_sprites;
            if let Some(e) = &mut self.player_elevation {
                e.previous_coords.0 += connection_delta.0;
                e.previous_coords.1 += connection_delta.1;
            }
            for n in &mut self.npcs {
                if !n.active { continue; }
                n.px += (connection_delta.0 * MT) as f32;
                n.py += (connection_delta.1 * MT) as f32;
                n.home.0 += connection_delta.0;
                n.home.1 += connection_delta.1;
                if let Some(e) = &mut n.elevation {
                    e.previous_coords.0 += connection_delta.0;
                    e.previous_coords.1 += connection_delta.1;
                }
                if let Some((x, y)) = &mut n.walking_to {
                    *x += connection_delta.0;
                    *y += connection_delta.1;
                }
            }
            for slot in 0..16 {
                let active=self.object_slot_active(self.object_slots[slot]);
                self.object_coordinates[slot].camera_shift(((-connection_delta.0) as i16,(-connection_delta.1) as i16),true,active);
            }
            for (current, previous) in self.object_movement_coords.iter_mut().flatten() {
                current.0 += connection_delta.0;
                current.1 += connection_delta.1;
                previous.0 += connection_delta.0;
                previous.1 += connection_delta.1;
            }
            // Script movement interpolation is stored outside the event;
            // retain its phase while moving its endpoints to the new grid.
            self.native_rebase_held_executors(connection_delta);
            for task in &mut self.movements {
                if let Some((x0, y0, x1, y1, _, _)) = &mut task.lerp {
                    *x0 += (connection_delta.0 * MT) as f32;
                    *x1 += (connection_delta.0 * MT) as f32;
                    *y0 += (connection_delta.1 * MT) as f32;
                    *y1 += (connection_delta.1 * MT) as f32;
                }
            }
            for c in &mut self.camera_events {
                if !c.active { continue; }
                c.position.0 += (connection_delta.0 * MT) as f32;
                c.position.1 += (connection_delta.1 * MT) as f32;
                c.home.0 += connection_delta.0;
                c.home.1 += connection_delta.1;
                c.current.0 += connection_delta.0;
                c.current.1 += connection_delta.1;
                if let Some(e) = &mut c.elevation {
                    e.previous_coords.0 += connection_delta.0;
                    e.previous_coords.1 += connection_delta.1;
                }
            }
            self.sync_camera_event_view();
            let view_center = self.object_view_center();
            for r in &mut self.grass_rustles {
                r.tx += connection_delta.0;
                r.ty += connection_delta.1;
                r.owner_cur.0 += connection_delta.0;
                r.owner_cur.1 += connection_delta.1;
                r.owner_prev.0 += connection_delta.0;
                r.owner_prev.1 += connection_delta.1;
            }
            for d in &mut self.dust {
                d.tx += connection_delta.0;
                d.ty += connection_delta.1;
            }
            for shadow in &mut self.field_shadows {
                shadow.current.0 += connection_delta.0;
                shadow.current.1 += connection_delta.1;
                shadow.previous.0 += connection_delta.0;
                shadow.previous.1 += connection_delta.1;
                shadow.position.0 += connection_delta.0 * MT;
                shadow.position.1 += connection_delta.1 * MT;
                if let Some(sample) = &mut shadow.before_objects {
                    sample.position.0 += connection_delta.0 * MT;
                    sample.position.1 += connection_delta.1 * MT;
                }
            }
            for sheet in sprites {
                if !self.sprites.iter().any(|s| s.0 == sheet.0) { self.sprites.push(sheet); }
            }
            let mut fresh = Vec::new();
            for n in npcs {
                if !n.active || !Self::object_in_camera_view(view_center, n.tile(), n.home) {
                    self.keep_inactive_template_handle(n);
                    continue;
                }
                // spawn_runtime_npc rejects duplicates and a full pool.
                // Unspawned templates remain separately available by localId.
                let duplicate = self.npcs.iter().any(|old| old.active
                    && old.object_map == n.object_map && old.local_id_num == n.local_id_num);
                if duplicate { continue; }
                if self.first_free_object_slot().is_none() { self.keep_inactive_template_handle(n); continue; }
                if let Some(i) = self.spawn_runtime_npc(n) { fresh.push(i); }
            }
            // RemoveObjectEventIfOutsideView keeps the instance when EITHER
            // its current position OR its initial position is still visible.
            for n in &mut self.npcs {
                if n.active && !Self::object_in_camera_view(view_center, n.tile(), n.home) {
                    n.active = false;
                    n.hidden = true;
                }
            }
            self.cull_camera_events(view_center);
            self.reap_inactive_field_sprites();
            fresh
        } else {
            self.sprites = sprites;
            self.npcs = npcs;
            self.player_inanimate = false;
        self.player_facing_locked = false;
            self.actor.set_facing_locked(false);
            self.player_elevation = Some(firered_data::field_objects::FieldElevationSnapshot::from_template(0, (tx, ty)));
            // InitObjectEventsLocal resets every object on a warp; a camera
            // event from the old map must not be allocated into this pool.
            self.reset_camera_events();
            self.reset_object_slots(true);
            (0..self.npcs.len()).collect()
        };
        if !from_connection {
            self.spawn_grass_rustle(tx, ty, (tx, ty), RustleOwner::Player, true);
        }
        // …and the same `DoGroundEffects_OnSpawn` reaches every NPC the map
        // spawns: each object event is created with `triggerGroundEffectsOnMove`
        // set and runs its ground effects on its first update (:1359, :1938), so
        // one standing on tall grass rustles its tile with the shortened variant
        // (M995 only wired the player's half; docs/regression-m995 §4). ROM-
        // measured at the Viridian → Route 1 crossing: the wandering boy's
        // object event comes up on f0162 and his own rustle — `data[3]` = his
        // `localId << 8 | mapNum`, `animCmdIndex` 4 — on f0163, still up 68
        // frames later while he stands there (`/tmp/m1001/probe/npc_spawn.log`).
        for (i, tile) in self
            .npcs
            .iter()
            .enumerate()
            .filter(|(i, n)| fresh_objects.contains(i) && n.active && !n.hidden)
            .map(|(i, n)| (i, n.tile()))
            .collect::<Vec<_>>()
        {
            self.spawn_grass_rustle(tile.0, tile.1, tile, RustleOwner::Npc(i), true);
        }
        // The sign lady's own `setobjectxyperm` / `setobjectmovementtype`
        // writes ride the template (`PalletTown_EventScript_SetSignLadyPos` /
        // `…_MoveSignLadyToRouteEntrance`, scripts.inc:24-35): the spawn reads
        // whatever this load's OnTransition wrote, the way the ROM's does
        // (M758 — the port used to move her here by hand).
        self.bind_tower_floor_npcs();
        // This is the local warp loader's departure pass, not the connected
        // map edge loader (which preserves the running object pool).
        if !from_connection {self.record_quest_log_map_departure();}
    }

    /// Normal CB2_ContinueSavedGame / ReturnToFieldLocal path. Retains TEMP
    /// and saved templates, runs OnLoad -> OnResume -> OnReturnToField, and
    /// never executes OnTransition or the warp table. Logical NPC/player/camera
    /// state is restored. The independent one-use continue-warp branch is
    /// selected by load_save before this ordinary return path.
    pub(super) fn continue_saved_map(&mut self, map_name: &str, tx: i32, ty: i32, facing: Direction,
        saved_view: Option<&firered_data::map_view::SavedMapView>, saved_layout: Option<u16>,
        saved_objects: Option<&[firered_data::field_objects::FieldObjectSnapshot]>,
        saved_auxiliary: Option<&firered_data::field_objects::AuxiliaryObjectSnapshot>,
        saved_copyable: [u8;16],
        saved_pause_backups: [firered_data::object_events::AnimationPause;16],
        saved_landing_disabled: [bool;16],
        saved_offscreen: [bool;16],
        saved_ground: Option<[firered_data::object_ground::GroundState;16]>,
        saved_animation_control: [firered_data::object_animation_control::AnimationControl;16],
        saved_coordinates: Option<[firered_data::object_coordinates::ObjectCoordinates;16]>,
        saved_invisible: Option<[bool;16]>) {
        self.script_run = None;
        self.script_overlay = None;
        self.script_lock = false;
        self.script_lock_all = false;
        self.script_lock_owner = None;
        // InitOverworldBgs initializes windows/field flags before ResumeMap.
        self.native_init_field_message_box();
        // ReturnToFieldLocal -> ResumeMap(FALSE) begins with ResetTasks.
        self.native_field_tasks.reset();
        self.movements.clear();
        #[cfg(test)] { self.script_movement_slots = [None; 16]; }
        self.cutscene = None;
        self.cutscene_delay = 0;
        self.player_script_dir = None;
        self.player_script_run = false;
        self.player_in_place = None;
        self.player_jump_z = 0;
        self.reset_camera_events();
        self.dialogue = None;
        self.warp_anim = None;
        self.deoxys_triangle = Default::default();
        self.multichoice_special_wait = Default::default();
        self.deoxys_rock_burst = None;
        self.photo_flash = None;
        self.photo_flash_last = None;
        self.ice_step = None;
        self.current_push = None;self.player_forced_movement_active=false;
        self.player_script_hidden = false;
        self.bump_frames = 0;
        self.walk_parity = false;
        self.turn_beat = 0;
        self.walk_moving = false;
        self.clear_grass_rustles();
        self.screen_fade = None;
        self.tileset_anim_counters.clear();
        self.keep_music_on_map_load = false;
        self.roamer_via_connection = false;
        self.npcs.clear();
        // Overworld_ResetStateOnContinue clears only Safari state, not the
        // five flags ClearTempFieldEventData clears on ordinary entry.
        self.safari_active = false;
        self.safari_steps = 0; // native step counter is EWRAM, not save-block data
        self.clear_flag("FLAG_SYS_SAFARI_MODE");
        self.vars.set("VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE", 0);
        if let Some(r) = &mut self.roamer {
            r.update_history(map_name);
            r.move_to_other_set(&mut self.rng);
        }
        #[cfg(target_os = "none")]
        let mut map = {
            self.map.release_heap_buffers();
            self.events.objects = Vec::new();
            self.events.warps = Vec::new();
            self.events.coord_events = Vec::new();
            self.events.bg_events = Vec::new();
            self.events.connections = Vec::new();
            self.events.mart = Vec::new();
            self.events.marts = Default::default();
            self.registry.prune_except(&[map_name]);
            let m = self.registry.take_or_load(map_name);
            self.registry.prune_except(&[]);
            m
        };
        #[cfg(not(target_os = "none"))]
        let mut map = self.registry.get(map_name).clone();
        // LoadSaveblockMapHeader preserves saved mapLayoutId; ordinary
        // LoadCurrentMapData instead replaces it with the header default.
        if let Some(id) = saved_layout {
            if !map.apply_layout(id) { self.note_script_gap(&format!("saved_map_layout_{id}")); }
        }
        apply_map_onload_with_transition_layouts(&mut map, self.national_dex_magic, &self.story_flags, &self.flags, &self.vars, saved_layout.is_none());
        // InitMapFromSavedGame restores the saved viewport before OnLoad.
        // Older JSON snapshots without it keep the rebuilt header map.
        if let Some(view) = saved_view {
            map.restore_saved_view((tx, ty), &mut view.clone());
        }
        self.events = MapEvents::parse(map.events_json()).expect("embedded events parse");
        #[cfg(target_os = "none")]
        for obj in &mut self.events.objects {
            if firered_data::object_scripts::get(&obj.script).is_some_and(|s| s.runnable) {
                obj.text = None;
            }
        }
        self.map = map;
        self.prune_map_registry_working_set();
        // The loaded logical object replaces the previous actor's direction
        // lock; an old live lock must not suppress the saved movement default.
        self.actor.set_facing_locked(false);
        self.actor.place(tx, ty, facing);
        self.player_facing_locked = saved_auxiliary.is_some_and(|s| s.player_facing_locked);
        self.actor.set_facing_locked(self.player_facing_locked);
        self.player_elevation = saved_auxiliary.and_then(|s| s.player_elevation.clone()).filter(|e| e.valid());
        if let Some(objects) = saved_objects { self.restore_field_objects(objects); }
        if saved_objects.is_some() {
            if let Some(auxiliary) = saved_auxiliary { self.restore_auxiliary_objects(auxiliary); }
        }
        self.object_templates.refresh_header_scripts(map_name);
        for (map, local, write) in self.object_template_writes.clone() {
            if map != map_name { continue; }
            if let Some(i) = self.events.objects.iter().position(|o| o.local_id.as_deref() == Some(&local)) {
                self.write_native_object_template((i + 1) as u8, &write);
            }
        }
        // Native loaded ObjectEvent components are visible to OnLoad/OnResume,
        // not restored afterward over changes made by those callbacks.
        self.object_copyable_movements=saved_copyable;
        self.object_animation_pause_backups=saved_pause_backups;
        self.object_jump_landing_disabled=saved_landing_disabled;
        self.object_offscreen=saved_offscreen;
        self.restore_object_coordinates(saved_coordinates);
        self.initialize_missing_player_ground_elevation();
        self.restore_object_invisible(saved_invisible);
        self.object_animation_control=saved_animation_control;
        self.restore_object_ground(saved_ground);
        for slot in 0..16 {if self.object_slot_active(self.object_slots[slot]) {
            self.object_ground[slot].reset_sprite();self.object_ground_spawn_pending[slot]=true;
        }}
        // InitMapFromSavedGame precedes ResumeMap(FALSE) and object reload.
        // Tower OnLoad must see saved TEMP_D before OnTransition could
        // replace it with the player's x coordinate.
        if saved_auxiliary.and_then(|saved| saved.player_graphics_id).is_none() {
            // Legacy JSON has no saved avatar graphics. Pick its tile fallback
            // before map callbacks, which may explicitly transition the avatar.
            self.surfing = self.on_water_tile();
            self.update_surfing();
        }
        self.run_map_script_now(map_name, "on_load");
        if saved_objects.is_none() {
            let (sprites, npcs, parked) = {
                let state = self.spawn_state(self.actor.tile(), false);
                Self::spawn_npcs(map_name, &self.events, &state, self.studio.npc_assets.as_deref())
            };
            self.sprites = sprites;
            self.npcs = npcs;
            self.reset_object_slots(true);
            for flag in parked { self.set_flag(&flag); }
            if let Some(auxiliary) = saved_auxiliary { self.restore_auxiliary_objects(auxiliary); }
            // Legacy template fallback allocates a new pool after OnLoad.
            self.object_copyable_movements=saved_copyable;
            self.object_animation_pause_backups=saved_pause_backups;
        self.object_jump_landing_disabled=saved_landing_disabled;
        self.object_offscreen=saved_offscreen;
        self.restore_object_coordinates(saved_coordinates);
        self.initialize_missing_player_ground_elevation();
        self.restore_object_invisible(saved_invisible);
        self.object_animation_control=saved_animation_control;
        self.restore_object_ground(saved_ground);
        for slot in 0..16 {if self.object_slot_active(self.object_slots[slot]) {
            self.object_ground[slot].reset_sprite();self.object_ground_spawn_pending[slot]=true;
        }}
        } else {
            // Return-to-field creates fresh sprite callback state; the native
            // object position/facing/sequence survive, the old delay does not.
            for n in self.npcs.iter_mut().filter(|n| n.active) {
                n.cooldown = 0;
                n.first_dock_pending = true;
            }
        }
        self.bind_tower_floor_npcs();
        // The native saved ObjectEvents already exist when OnResume runs.
        // Saved logical instances exist before OnLoad/OnResume; legacy saves
        // use the template fallback. Native bitfields/fixed slots remain pending.
        self.reset_field_sprites(); // ResumeMap resets resources before OnResume.
        self.run_map_script_now(map_name, "on_resume");
        self.recreate_field_object_sprites();
        self.run_map_script_now(map_name, "on_return_to_field");
        self.init_field_camera_helper();
        self.camera_locked = false;
        self.seed_return_ground_effects();
        if self.map.show_map_name() { self.show_map_name_popup(); }
        self.center_camera();
        self.camera.update(0.0);
        self.play_special_map_music();
    }

    /// Evict decoded native maps outside the active map and its connected neighbours.
    pub(super) fn prune_map_registry_working_set(&mut self) {
        let mut keep: Vec<&str> = Vec::with_capacity(1 + self.events.connections.len());
        #[cfg(not(target_os = "none"))]
        keep.push(self.map.name());
        for c in &self.events.connections {
            if let Some(name) = c.map_name.as_deref() {
                keep.push(name);
            }
        }
        self.registry.prune_except(&keep);
    }

    /// Switch maps using the native initial-avatar direction. Connected
    /// crossings preserve facing; placement does not fire arrival-tile warps.
    pub fn enter_map(&mut self, map_name: &str, tx: i32, ty: i32) {
        self.enter_map_at_warp(map_name,tx,ty,-1);
    }

    pub(super) fn enter_map_at_warp(&mut self,map_name:&str,tx:i32,ty:i32,warp_id:i8) {
        self.enter_map_at_warp_with_initial_direction(map_name,tx,ty,warp_id,None);
    }

    /// GetAdjustedInitialDirection (overworld.c): destination behavior takes
    /// precedence over a stored or explicit direction. FR's deep-south warp
    /// predicate is always false. Only exact SURFING/UNDERWATER transitions
    /// retain stored direction in the water branch.
    pub(super) fn adjusted_initial_warp_direction(behavior: u16, map_type: &str, cruise: bool,
        stored: Direction, explicit: bool, previous_transition: u8, transition: u8) -> Direction {
        if cruise && map_type == "MAP_TYPE_OCEAN_ROUTE" { return Direction::Right; }
        match behavior as u8 as u16 {
            MB_CAVE_DOOR | MB_WARP_DOOR => Direction::Down,
            MB_SOUTH_ARROW_WARP => Direction::Up,
            MB_NORTH_ARROW_WARP => Direction::Down,
            MB_WEST_ARROW_WARP => Direction::Right,
            MB_EAST_ARROW_WARP => Direction::Left,
            MB_UP_RIGHT_STAIR_WARP | MB_DOWN_RIGHT_STAIR_WARP => Direction::Left,
            MB_UP_LEFT_STAIR_WARP | MB_DOWN_LEFT_STAIR_WARP => Direction::Right,
            _ if (previous_transition == 0x10 && transition == 0x08)
                || (previous_transition == 0x08 && transition == 0x10)
                || behavior as u8 == 0x61 || explicit => stored,
            _ => Direction::Down,
        }
    }

    pub(super) fn enter_map_at_warp_with_initial_direction(&mut self,map_name:&str,tx:i32,ty:i32,
        warp_id:i8,initial_direction:Option<Direction>) {
        self.cancel_navigation();
        self.pending_connection_arrival = None;
        self.map_entry_epoch = self.map_entry_epoch.wrapping_add(1);
        let entry_epoch = self.map_entry_epoch;
        self.pending_map_callbacks.clear();
        self.pending_map_spawn = None;
        self.map_callback_active = false;
        if self.quest_log_state()==2 && crate::quest_log::EventPolicy::location_disabled(map_name) {
            let active=self.quest_log_palette_active();
            if let Some(q)=&mut self.quest_log_playback {q.on_disabled_map_change(active);}
            self.apply_quest_log_effects();
            return;
        }
        let stored_direction = initial_direction.unwrap_or(self.actor.facing());
        let previous_transition = if initial_direction.is_some() { 0x01 }
            else if self.surfing { 0x08 }
            else if GameMap::map_type(self.map.name()) == "MAP_TYPE_UNDERWATER" { 0x10 }
            else { 0x01 };
        if let Some(recording) = self.quest_log_recording.as_mut() {
            if !self.roamer_via_connection {
                recording.clear_wild_record();
            }
            recording.cut_on_map_change(&mut self.quest_log, map_name);
        }
        self.vs_seeker_reset_pending=false;
        self.reset_rematch_live_movements_on_map_change();
        self.reset_trainer_rematches();
        let (tx,ty)=if warp_id>=0 {
            self.registry.events_json_of(map_name)
                .and_then(|(resolved_name, raw_json)| {
                    self.studio.map_events.get(resolved_name).cloned()
                        .or_else(|| MapEvents::parse(raw_json).ok())
                })
                .and_then(|events|events.warp_tile(warp_id as usize)).unwrap_or((tx,ty))
        } else {(tx,ty)};
        self.location_warp_id=warp_id;
        let padding=self.warp_destination.0[3];
        self.warp_destination=Self::native_warp_data(map_name,tx,ty,warp_id);
        self.warp_destination.0[3]=padding;
        self.wild_encounter.reset();
        let from_connection = self.roamer_via_connection;
        // A full map load replaces the field tasks; a connection walk retains
        // its field callback and must retain the existing task owners.
        if !from_connection { self.native_init_field_message_box();self.native_field_tasks.reset(); }
        let old_player = self.actor.tile();
        let connection_delta = (tx - old_player.0, ty - old_player.1);
        self.deoxys_triangle = Default::default();
        self.multichoice_special_wait = Default::default();
        self.deoxys_rock_burst = None;
        self.photo_flash = None;
        self.photo_flash_last = None;
        if !from_connection {
            self.ice_step = None;
            self.player_script_hidden = false;
            self.bike_riding = false;
        }
        // A map load re-initialises the object events (`InitObjectEventStates`),
        // so a bumped player arrives with no held movement left.
        if !from_connection { self.bump_frames = 0; }
        // The sprite comes back on the single-frame face anim, whose command
        // index 0 is what `SetStepAnimHandleAlternation` reads without
        // remapping (:4747-4764): the first movement off a map load leads with
        // leg A. The map load is the *only* thing that resets the rhythm — a
        // standstill carries it (M998 §1).
        if !from_connection { self.walk_parity = false; }
        // The turn beat with it (M994) — and the walk dispatcher's own state
        // starts over: `PlayerAvatar_Init` sets `runningState = NOT_MOVING`
        // (src/field_player_avatar.c:1310).
        if !from_connection { self.turn_beat = 0; }
        if !from_connection { self.walk_moving = false; }
        // A map load drops the field effects the old map was running: the
        // ROM's `FieldEffectStop` pass clears `gSprites`' effect entries, so
        // no tall grass rustle survives the warp (M995).
        if !from_connection { self.clear_grass_rustles(); }
        // A map load drops any `fadescreen` blend still running: the ROM's
        // loader resets the palette fade, and the scenes that fade and then
        // warp (the credits, the Hall of Fame) fade the new map in themselves
        // (M761).
        if !from_connection {
            self.screen_fade = None;
            self.league_lighting = None;
            self.league_lighting_bank7 = None;
            #[cfg(target_os = "none")]
            {
                // Reclaim outgoing map's grid/overrides, NPCs, sprites, events, field message windows,
                // and cached neighbor maps BEFORE decoding the incoming map + events JSON so EWRAM
                // bump arena never splits!
                self.native_free_field_message_windows();
                self.dialogue = None;
                self.reset_field_picture_windows();
                self.map.release_heap_buffers();
                self.npcs = Vec::new();
                self.sprites = Vec::new();
                self.events.objects = Vec::new();
                self.events.warps = Vec::new();
                self.events.coord_events = Vec::new();
                self.events.bg_events = Vec::new();
                self.events.connections = Vec::new();
                self.events.mart = Vec::new();
                self.events.marts = Default::default();
                self.registry.prune_except(&[map_name]);
            }
        }
        #[cfg(target_os = "none")]
        let mut map = {
            self.map.release_heap_buffers();
            self.events.objects = Vec::new();
            self.events.warps = Vec::new();
            self.events.coord_events = Vec::new();
            self.events.bg_events = Vec::new();
            self.events.connections = Vec::new();
            self.events.mart = Vec::new();
            self.events.marts = Default::default();
            self.registry.prune_except(&[map_name]);
            let m = self.registry.take_or_load(map_name);
            self.registry.prune_except(&[]);
            m
        };
        #[cfg(not(target_os = "none"))]
        let mut map = self.registry.get(map_name).clone();
        apply_map_onload(&mut map, self.national_dex_magic, &self.story_flags, &self.flags, &self.vars);
        // Route20 OnTransition (ResetSeafoamBouldersForB3F/B4F): crossing
        // the sea route resets the boulder-drop chain while a current still
        // runs — lower-floor pairs hide again, upper ones respawn on their
        // spawn tiles (positions are per-visit in the decomp, so their
        // persisted pushes are dropped too).
        if map_name == "Route20" {
            let b3f_stopped = self.has_flag("FLAG_STOPPED_SEAFOAM_B3F_CURRENT");
            if !b3f_stopped {
                for f in Self::SEAFOAM_RESET_SHOW {
                    self.clear_flag(f);
                }
                for f in Self::SEAFOAM_RESET_HIDE_B3F {
                    self.set_flag(f);
                }
                self.boulder_moves.retain(|b| {
                    !(b.map.starts_with("SeafoamIslands_1F")
                        || b.map.starts_with("SeafoamIslands_B1F")
                        || b.map.starts_with("SeafoamIslands_B2F")
                        || b.map.starts_with("SeafoamIslands_B3F"))
                });
            }
            let b4f_stopped = self.has_flag("FLAG_STOPPED_SEAFOAM_B4F_CURRENT");
            if !b4f_stopped {
                for f in Self::SEAFOAM_RESET_SHOW_B3F_STRENGTH {
                    self.clear_flag(f);
                }
                for f in Self::SEAFOAM_RESET_HIDE_B4F {
                    self.set_flag(f);
                }
                self.boulder_moves
                    .retain(|b| !b.map.starts_with("SeafoamIslands_B3F"));
            }
        }
        // Ordinary map entry wipes the temp block (`ClearTempFieldEventData`,
        // src/event_data.c:49-56, called from src/overworld.c:762 and :797);
        // the save-block vars are untouched. That is the var block *and* the
        // temp flags (cut trees / smashed rocks live there, which is why the
        // ROM grows them back when the map reloads) plus the five `FLAG_SYS_*`
        // the reference clears with them.
        // ContinueSavedGame uses continue_saved_map and retains its saved
        // temporary puzzle state. This ordinary entry clears it before callbacks.
        self.vars.clear_temp();
        self.clear_temp_flags();
        self.ice_step=None;
        self.wing_flaps.clear();
        self.player_script_hidden=false;
        // `Overworld_ClearSavedMusic` (src/overworld.c:770): the `savebgm`
        // slot does not survive a map load (M587).
        self.saved_bgm = None;
        // The object templates are the map's own copy again
        // (`LoadObjEventTemplatesFromHeader`, src/overworld.c:405-436, runs on
        // every load), so last visit's `setobjectxyperm` /
        // `setobjectmovementtype` writes are gone (M587) — and a pushed
        // Strength boulder goes the same way: its tile lives in the *runtime*
        // object, which the loader respawns from the template, so a push only
        // lasts the visit that made it (M1064).
        self.object_template_writes.clear();
        self.drop_boulder_pushes_for(map_name);
        self.current_push = None;self.player_forced_movement_active=false;
        // The loader puts the **new** map and its object list in place before
        // the map's own `OnTransition` runs (`LoadCurrentMapData` /
        // `LoadObjEventTemplatesFromHeader` → `RunOnTransitionMapScript`,
        // src/overworld.c:757-772); the script's `setobjectxyperm` /
        // `setobjectmovementtype` need that order to find their templates
        // (M587).
        self.object_templates.load_header(map_name);
        self.map = map;
        self.events = self.studio.map_events.get(self.map.name()).cloned().unwrap_or_else(||MapEvents::parse(self.map.events_json()).expect("embedded events parse"));
        #[cfg(target_os = "none")]
        for obj in &mut self.events.objects {
            if firered_data::object_scripts::get(&obj.script).is_some_and(|s| s.runnable) {
                obj.text = None;
            }
        }
        self.prune_map_registry_working_set();
        // LoadMapFromWarp/CameraTransition set header weather before scripts.
        self.saved_weather=Some(self.map.instance_weather());
        self.field_weather=self.saved_weather.unwrap();
        self.weather_gamma=crate::field_weather::GammaClock::settled(self.field_weather);
        // `RunOnTransitionMapScript` (src/overworld.c:770/:807 →
        // src/script.c:400-405): the map's OnTransition runs **before** the
        // objects are spawned (its `setobjectxyperm` / `setobjectmovementtype`
        // decide where they stand), and after the temp block is cleared, the
        // way the ROM's loader orders it (M586).
        let previous_position = self.transition_player_coords.replace((tx, ty));
        let data_transition = self.run_map_script_now(map_name, "on_transition");
        if self.map_entry_epoch!=entry_epoch{return;}
        self.transition_player_coords = previous_position;
        // Both native camera connections and warp loads regenerate here.
        // Continue/ResumeMap uses continue_saved_map and does not reach this.
        self.try_regenerate_renewable_items();
        // ResumePausedWeather uses the script-adjusted saved weather during
        // field initialization, before the incoming screen fade starts.
        self.field_weather=self.saved_weather.unwrap();
        self.weather_gamma=crate::field_weather::GammaClock::settled(self.field_weather);
        // Reveal points (M568): walking into the room whose scene brings an
        // object in (`revealed_on_entry` documents each one).
        for flag in Self::revealed_on_entry(map_name) {
            self.clear_flag(flag);
        }
        // Three Island: the lone biker stands with the gang (`TwoIsland_Joyful
        // GameCorner/scripts.inc:89` is the reference's own clear), so he only
        // comes out while the gang is still there.
        if map_name == "ThreeIsland" && !self.has_flag("FLAG_HIDE_THREE_ISLAND_BIKERS") {
            self.clear_flag("FLAG_HIDE_THREE_ISLAND_LONE_BIKER");
        }
        // Route16/18 gate houses: the pedestrian check is their own
        // OnTransition's business (`call_if_set FLAG_GOT_BICYCLE,
        // …_DisableNeedBikeTrigger` sets VAR_TEMP_1 = 1 and clears
        // `FLAG_SYS_ON_CYCLING_ROAD`, and the NeedBike triggers read 0;
        // Route16_NorthEntrance_1F/scripts.inc:4-20). The port used to mirror
        // the write here off its own `got_bike` field — the map script runs
        // from data and reads the real flag (M759).
        // PalletTown's sign lady is the map's own OnTransition's business
        // (`PalletTown/OnTransition` → `…_SetSignLadyPos` /
        // `…_MoveSignLadyToRouteEntrance`, scripts.inc:10-35): the starter's
        // `setflag FLAG_PALLET_LADY_NOT_BLOCKING_SIGN` (Oak's lab,
        // `…_ChoseStarter`) sends her to the route entrance with
        // `setobjectxyperm` + `setobjectmovementtype` and `VAR_TEMP_2 = TRUE`
        // arms her tile; before that she stands by the sign at `(5, 15)`. The
        // port used to mirror that here off its own `start_menu_opened` — the
        // ROM arms her off the *starter*, and the mirror could put the tile up
        // while she was still across town (M758).
        // Tileset animations restart with the map (InitTilesetAnim_*).
        self.tileset_anim_counters.clear();
        // Vermilion Gym's trash cans and beam wall are its own scripts'
        // business now (M760): `…_OnTransition` → `special SetVermilionTrashCans`
        // + `copyvar VAR_TEMP_0/1` rolls the pair, `…_OnLoad` paints the beams,
        // and each can's script moves them (`…_SetOneBeamOff` / `…_SetBeamsOff`
        // / `…_SetBeamsOn` — the same metatiles the port used to write by hand).
        // `vermilion_switches` stays as the special's own record.
        // Cinnabar Gym's doors are its own OnLoad's business
        // (`call_if_set FLAG_CINNABAR_GYM_QUIZ_N` per door, and
        // `goto_if_set FLAG_DEFEATED_BLAINE, …_OnLoadOpenAllDoors` opens the
        // lot): the script's `setmetatile` writes ride the same map data the
        // port's own door records describe. The port used to replay it here off
        // its `cinnabar_quiz_N` spelling — `…_open_cinnabar_door` latches the
        // real flag now (`FLAG_CINNABAR_GYM_QUIZ_N`, M759), so the map script
        // owns the state.
        // `FLAG_DONT_SHOW_MAP_NAME_POPUP` (hall_of_fame.c:701): the credits
        // warp arrives without the name banner.
        if !from_connection && self.map.show_map_name() { self.show_map_name_popup(); }
        let facing = if from_connection { self.actor.facing() } else {
            let behavior = virtual_grid_behavior(&self.map, &self.events, &self.registry, tx, ty);
            let map_type = GameMap::map_type(map_name);
            let cruise = self.has_flag("FLAG_SYS_CRUISE_MODE");
            // Non-water avatar flags do not affect the direction decision.
            let transition = if cruise && map_type != "MAP_TYPE_INDOOR" { 0x01 }
                else if map_type == "MAP_TYPE_UNDERWATER" { 0x10 }
                else if !matches!(map_name,"SeafoamIslands_B3F" | "SeafoamIslands_B4F")
                    && firered_data::battle_bg::is_surfable(behavior) { 0x08 }
                else { 0x01 };
            Self::adjusted_initial_warp_direction(behavior,map_type,cruise,stored_direction,
                initial_direction.is_some(),previous_transition,transition)
        };
        self.actor.place(tx, ty, facing);
        // InitPlayerAvatar calls ObjectEventTurn after choosing the arrival
        // direction; its face animation must use that new direction too.
        if !from_connection { self.reset_player_animation(); }
        // `DoGroundEffects_OnSpawn` (src/event_object_movement.c:8721-8735): an
        // object event comes up with `triggerGroundEffectsOnMove` already set
        // (:1359 for a fresh spawn, :1938 `ResetObjectEventFldEffData` for a map
        // load), so one that *appears* on a tall grass tile rustles it at once —
        // the shortened variant, since it did not step into the tile
        // (`previousCoords` = `currentCoords` at spawn, :1367-1371). Walking
        // from Pallet Town into Route 1's southern grass is the case that shows.
        // Ground effects are allocated after the new map's object sprites.

        if !self.pending_map_callbacks.is_empty() || (self.map_callback_active && self.script_run.is_some()) {
            if !from_connection {
                // A warp retires the old ObjectEvents together with their NPC
                // storage. While a callback waits, only the new player exists;
                // no Sprite callback may retain an index into the old vector.
                self.object_slots = [None; 16];
                self.npcs.clear();
                self.reset_camera_events();
                self.reset_object_slots(false);
            }
            self.pending_map_spawn = Some((tx, ty, from_connection, connection_delta));
            self.pending_map_callbacks.push_back("__spawn_npcs".into());
        } else {
            self.spawn_current_map_npcs(tx, ty, from_connection, connection_delta);
        }
        // `RunOnLoadMapScript` (src/fieldmap.c:93/:100) and
        // Initialize the loaded avatar before OnWarp requests a transition.
        // Seafoam's ForcePlayerToStartSurfing must survive this initialization.
        self.surfing = self.on_water_tile();
        self.update_surfing();
        // `RunOnResumeMapScript` (src/overworld.c:783/:2122/:2447): both run
        // after the map and its objects are up; the warp-into-map table sits
        // right next to the spawn (`TryRunOnWarpIntoMapScript`,
        // src/overworld.c:2131/:2148) (M586).
        if !self.run_map_script_now(map_name, "on_load") {
            // The hand-written OnLoad equivalents stay the fallback; the map
            // script runs when the whole closure is supported.
        }
        if self.map_entry_epoch!=entry_epoch{return;}
        self.run_map_script_now(map_name, "on_resume");
        if self.map_entry_epoch!=entry_epoch{return;}
        if !from_connection { self.run_map_warp_into_table(map_name); }
        if self.map_entry_epoch!=entry_epoch{return;}
        // Roamer movement on every map load (UpdateLocationHistoryForRoamer
        // + move): a map-connection walk takes a normal RoamerMove (1/16
        // set jump), any other load (warps/doors/teleports) always jumps
        // to another location set (RoamerMoveToOtherLocationSet).
        if let Some(r) = &mut self.roamer {
            r.update_history(map_name);
            if self.roamer_via_connection {
                r.roamer_move(&mut self.rng);
            } else {
                r.move_to_other_set(&mut self.rng);
            }
        }
        self.roamer_via_connection = false;
        // Map load (overworld.c:803): arriving OUTDOORS clears
        // FLAG_SYS_FLASH_ACTIVE — the lit cave chain ends on exit.
        if !from_connection && Self::map_type_is_outdoor(self.map.instance_map_type()) {
            self.flash_active = false;
        }
        self.reset_default_flash_level();
        self.center_camera();
        self.camera.update(0.0);
        if self.player_animation_graphics!=self.player_graphics_id() {self.reset_player_animation();}

        // Map music: the header's own `music` field, requested on entry
        // (`Overworld_PlaySpecialMapMusic` → `GetCurrLocationDefaultMusic` →
        // `PlayNewMapMusic` → `MapMusicMain`'s `PlayBGM(sCurrentMapMusic)`,
        // src/overworld.c:996-1044, src/sound.c:75-88). `MUS_NONE` maps to
        // `mus_dummy` in `SfxBus::bgm`. `gDisableMapMusicChangeOnMapLoad = 2`
        // (the credits warp, src/hall_of_fame.c:703) keeps the music that is
        // already playing across the load.
        if std::mem::take(&mut self.keep_music_on_map_load) {
            // OnTransition already owns any script-requested music change,
            // including the League's single MUS_CREDITS cue. Preserve it.
            return;
        }
        // …and the song itself is the *special* one: the field fades in through
        // `FieldCB_WarpExitFadeFromBlack` → `Overworld_PlaySpecialMapMusic`
        // (src/field_fadetransition.c:158, :1014-1046), which prefers the
        // `savebgm` slot. The load cleared that slot on entry, so a script that
        // saved one during the load — the Cycling Road's
        // `special ForcePlayerOntoBike` is the one that does (M767) — wins over
        // the map's own song, exactly as the ROM's fade-in does.
        if !from_connection || self.saved_bgm.is_some() {
            self.play_special_map_music();
        }
    }

    pub(super) fn studio_script_warp(&mut self, run: &mut ScriptRun, args: &[&str], hole: bool) -> ScriptFlow {
        if !self.movements.is_empty() || self.camera_locked {
            self.studio.scene_error = Some("传送前请等待移动结束并恢复跟随镜头".into());
            return ScriptFlow::Done;
        }
        let destination = if hole {
            args.first().and_then(|id|self.registry.resolve_name(id)).map(|name| {
                let (x,y)=self.actor.tile(); (name.to_string(),x,y,-1)
            })
        } else { self.resolve_script_warp(args) };
        let Some((map,x,y,id))=destination else { return ScriptFlow::Done; };
        if self.registry.find(&map).is_none_or(|m|x<0||y<0||x as usize>=m.map_width()||y as usize>=m.map_height()) {
            self.studio.scene_error = Some("落洞目标地图不能容纳当前坐标".into());
            return ScriptFlow::Done;
        }
        let (locked,lock_all,callback)=(self.script_lock,self.script_lock_all,self.map_callback_active);
        self.enter_map_at_warp(&map,x,y,id);
        if hole {
            self.start_fall_arrival();
            self.warp_anim=Some(WarpAnim{kind:WarpKind::Fall,stage:2,frame:0,door:(x,y),
                dest:(map,x,y),dest_warp_id:-1,offset:(0,0),forest:None,weather_fade:None});
        }
        run.owner=None; self.script_lock_owner=None; self.last_talked_object=None;
        if self.map.is_blocked(x,y) {
            self.studio.scene_error=Some("传送落点在当前剧情状态下不可通行".into());
            return ScriptFlow::Done;
        }
        ScriptFlow::MapWarp{locked,lock_all,callback}
    }

    /// asm formatwarp: no argument, ID, coordinates, or ID plus coordinates.
    /// Native SetPlayerCoordsFromWarp gives a valid ID precedence over coords;
    /// signed-byte coordinate conversion happens in SetWarpDestination.
    pub(super) fn resolve_script_warp(&self,args:&[&str])->Option<(String,i32,i32,i8)> {
        let name=self.registry.resolve_name(*args.first()?)?;
        let (id,x,y)=match args.len() {
            1=>(-1,-1,-1),
            2=>(self.token_value(args[1]) as u8 as i8,-1,-1),
            3=>(-1,self.token_value(args[1]) as u8 as i8 as i32,self.token_value(args[2]) as u8 as i8 as i32),
            _=>(self.token_value(args[1]) as u8 as i8,self.token_value(args[2]) as u8 as i8 as i32,self.token_value(args[3]) as u8 as i8 as i32),
        };
        let map=self.registry.find(name)?;
        let indexed=if id>=0 {self.studio.map_events.get(map.name()).cloned()
            .or_else(||MapEvents::parse(map.events_json()).ok())?.warp_tile(id as usize)}else{None};
        let (x,y)=indexed.unwrap_or_else(||if x>=0 && y>=0 {(x,y)}else{
            (map.map_width() as i32/2,map.map_height() as i32/2)});
        Some((name.to_string(),x,y,id))
    }

    /// Resolve a warp event to its destination tile, running the
    /// bookkeeping that gates entry (dynamic-warp origin, Safari Zone
    /// gates). None = entry refused (the caller must not warp).
    pub(super) fn resolve_warp_dest(&mut self, warp: &WarpEvent) -> Option<(String, i32, i32)> {
        let dest = warp.dest_map_name.clone()?;
        // Safari Zone bookkeeping at the two long gates: entering the Center
        // from the entrance house pays up (500 + 30 balls); coming back
        // through the zone's exit mats hands the entrance house's OnFrame the
        // "which way did the visit end" var and *nothing else* — the visit
        // itself is still open at that moment, and the scene the house runs
        // (ExitEarly at var 2, ExitWarpIn at var 1) is what ends it
        // (`FuchsiaCity_SafariZone_Entrance/scripts.inc:6-52`, M1054).
        if dest == "SafariZone_Center" && self.map.name() == "FuchsiaCity_SafariZone_Entrance"
        {
            if !self.try_enter_safari() {
                return None;
            }
            // `…_EventScript_TryEnterSafariZone`'s own `setvar
            // VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE, 2` right before
            // its warp (scripts.inc:131): the var reads 2 for the whole visit,
            // which is what the house's OnFrame reads as "the player left the
            // ZONE early" when they walk back in (`…_EventScript_ExitEarly`).
            self.vars
                .set("VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE", 2);
        } else if dest == "FuchsiaCity_SafariZone_Entrance" && self.map.name().starts_with("SafariZone")
        {
            // The zone's exit mats. The ROM gets here with the var already at
            // 2 (set on the way in and never cleared while the visit ran);
            // the port re-states it there for a save written while that line
            // was still missing — a checkpoint captured before M1054 boots
            // inside the ZONE with the var at 0, and the house's OnFrame row
            // is what tells "left early" (2) from "the visit ran out" (1).
            // Nothing else happens here: the visit is still open, and
            // `ExitSafariMode` is the scene's own last statement.
            if self.safari_active {
                self.vars
                    .set("VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE", 2);
            }
        }
        let dest_map = self.registry.get(&dest);
        let dest_events = self.studio.map_events.get(dest_map.name()).cloned().or_else(||MapEvents::parse(dest_map.events_json()).ok());
        let dest_events=dest_events?;
        let target=dest_events.warps.get(warp.dest_warp_id)?;
        let (tx,ty)=(target.x,target.y);
        if target.dest_map_name.is_none() {
            self.dynamic_warp_origin_id=self.events.warps.iter()
                .position(|w|w.x==warp.x && w.y==warp.y).map(|id|id as u8 as i8);
            self.dynamic_warp_origin=Some((self.map.name().to_string(),self.actor.tile().0,self.actor.tile().1));
            // SetupWarp/SetDynamicWarp records the source in dynamicWarp when
            // the destination's exit is MAP_DYNAMIC. Floor initialization and
            // cancellation both read that same destination before any choice.
            self.dynamic_warp_dest=self.dynamic_warp_origin.clone();
            self.dynamic_warp_dest_id=self.dynamic_warp_origin_id;
        }
        // UpdateEscapeWarp (overworld.c:642): an OUTDOOR -> INDOOR warp
        // records the outdoor position the player came from (DIG / ESCAPE
        // ROPE return here). Native map types, facing delta and the
        // Viridian Forest exception determine whether this writer runs.
        let outdoor_now = Self::map_type_is_outdoor(self.map.instance_map_type());
        let outdoor_dest = Self::map_type_is_outdoor(self.registry.get(&dest).instance_map_type());
        // SetupWarp receives the warp event's MapPosition, including the
        // front door tile while the player is still standing one tile south.
        let (x,y)=(warp.x,warp.y);
        if self.escape_warp_data.update_entry(self.map.name(),outdoor_now,outdoor_dest,self.teleport_facing(),x,y) {
            self.sync_escape_warp_legacy();
        }
        Some((dest, tx, ty))
    }

}

/// The state the object-spawn rule reads (M567): the port's own bookkeeping
/// plus the flag layer, the entry tile and whether the player walked in over a
/// map connection (the south-edge obstacle rule).
pub(super) struct SpawnState<'a> {
    pub(super) defeated: &'a [String],
    pub(super) picked: &'a [String],
    pub(super) flags: &'a firered_data::flags::FlagSet,
    pub(super) story_flags: &'a [String],
    /// `IsNationalPokedexEnabled`'s own half (M1082): the Dunsparce Tunnel's
    /// prospector/dug-out rule is the ROM's pair, so the spawn needs the vars.
    pub(super) vars: &'a firered_data::vars::VarStore,
    pub(super) national_dex_magic: u8,
    pub(super) boulders: &'a [firered_data::BoulderMove],
    pub(super) hof_clears: usize,
    pub(super) entry: (i32, i32),
    pub(super) from_connection: bool,
    pub(super) map_size: (i32, i32),
    pub(super) outdoor: bool,
    /// This load's object-template writes (`setobjectmovementtype` /
    /// `setobjectxyperm`, M587).
    pub(super) template_writes: &'a [(String, String, ObjectTemplateWrite)],
    pub(super) native_templates: Option<(&'a str, &'a firered_data::object_templates::ObjectTemplates)>,
    pub(super) registry: Option<&'a MapRegistry>,
}

/// Map-load tile edits (the decomp's MAP_SCRIPT_ON_LOAD setmetatile family),
/// applied identically on fresh construction and every `enter_map`: the
/// Seafoam current-stopped calm-water layouts and other layout transitions.
pub(super) fn apply_map_onload(
    map: &mut firered_data::GameMap,
    national_dex_magic: u8,
    story_flags: &[String],
    flags: &firered_data::flags::FlagSet,
    vars: &firered_data::vars::VarStore,
) {
    apply_map_onload_with_transition_layouts(map, national_dex_magic, story_flags, flags, vars, true);
}

pub(super) fn apply_map_onload_with_transition_layouts(
    map: &mut firered_data::GameMap,
    national_dex_magic: u8,
    story_flags: &[String],
    flags: &firered_data::flags::FlagSet,
    vars: &firered_data::vars::VarStore,
    transition_layouts: bool,
) {
    // Dunsparce Tunnel (FRLG OnTransition setmaplayoutindex): with the
    // National Dex enabled the tunnel loads the DUG_OUT layout — the east
    // room (prospector at 23,2 and the Port shortcut warp) opens up.  Since
    // M1082 the gate is the ROM's own rule (`IsNationalPokedexEnabled`), not
    // the port's post-game marker: the compiled `OnTransition` now runs too
    // (the hand-written table entry is gone), and this load-time copy makes a
    // game that *constructs* on the map ask the same question.
    if transition_layouts && map.name() == "ThreeIsland_DunsparceTunnel" && national_dex_enabled(national_dex_magic, story_flags, flags, vars) {
        assert!(map.apply_layout(firered_data::map_layouts::id_of("LAYOUT_THREE_ISLAND_DUNSPARCE_TUNNEL_DUG_OUT").unwrap()));
    }
    // The Victory Road rock barriers used to be walled here; since M586 the
    // maps' own `OnLoad` scripts do it (`call_if_ne
    // VAR_MAP_SCENE_VICTORY_ROAD_*, 100, …SetRockBarrier` → `setmetatile`,
    // VictoryRoad_1F/scripts.inc:5-13) on the same vars.
    // Seafoam currents stopped: the channel swaps to the calm-water layout.
    if transition_layouts && map.name() == "SeafoamIslands_B3F"
        && story_flags
            .iter()
            .any(|f| f == "seafoam_b3f_current_stopped")
    {
        assert!(map.apply_layout(firered_data::map_layouts::id_of("LAYOUT_SEAFOAM_ISLANDS_B3F_CURRENT_STOPPED").unwrap()));
    }
    if transition_layouts && map.name() == "SeafoamIslands_B4F"
        && story_flags
            .iter()
            .any(|f| f == "seafoam_b4f_current_stopped")
    {
        assert!(map.apply_layout(firered_data::map_layouts::id_of("LAYOUT_SEAFOAM_ISLANDS_B4F_CURRENT_STOPPED").unwrap()));
    }
}
