use super::*;

impl FireRedGame {
    /// Run the map's per-step task even during dialogue/locks, as RunTasks
    /// does in the ROM. Battles replace the field callback and pause this task.
    pub(super) fn tick_ice_step(&mut self) {
        if self.battle.is_some() || self.double_battle.is_some() || self.warp_anim.is_some() {
            return;
        }
        let Some(mut task) = self.ice_step.take() else { return };
        if let Some((x, y, breaking, delay)) = task.pending {
            if delay != 0 {
                task.pending = Some((x, y, breaking, delay - 1));
            } else {
                let old = self.map.block_at(x, y);
                self.map.set_block(x, y, (old & 0xF000) | if breaking { 0x35B } else { 0x35A });
                self.sfx.play(if breaking { firered_data::sfx::SE_ICE_BREAK } else { firered_data::sfx::SE_ICE_CRACK });
                if breaking { self.vars.set("VAR_TEMP_1", 1); }
                task.pending = None;
            }
        } else {
            let tile = self.actor.tile();
            if task.previous.is_some_and(|previous| previous != tile) {
                let (x, y) = tile;
                let behavior = self.map.behavior_at(x, y);
                if matches!(behavior, MB_THIN_ICE | MB_CRACKED_ICE) {
                    if behavior == MB_THIN_ICE {
                        if let Some(i) = ICEFALL_ICE_COORDS.iter().position(|&coord| coord == tile) {
                            self.flags.set(&(i + 1).to_string());
                        }
                    }
                    task.pending = Some((x, y, behavior == MB_CRACKED_ICE, 4));
                }
            }
            task.previous = Some(tile);
        }
        self.ice_step = Some(task);
    }

    /// One frame of the warp cutscene (hardware LockPlayerFieldControls:
    /// input is dead until the fade-in finishes).
    pub(super) fn advance_warp(&mut self, w: &mut WarpAnim) {
        const STAGE_LEN: u32 = 16;
        w.frame += 1;
        if let Some(task)=w.forest.as_mut().filter(|_|matches!(w.kind,WarpKind::DefaultExit {..})) {
            let (done,music,black_fade)=task.tick(self.teleport_weather_palette_state!=1);
            if black_fade {
                // Priority-zero Task_RunMapPreviewScreenForest case1 replaces
                // the global fade before the priority-ten exit task polls it.
                if let WarpKind::DefaultExit {fade,..}=&mut w.kind {
                    *fade=crate::fade::PaletteFade::begin(0,16,0,crate::fade::FadeColor::Black,false);
                }
                w.weather_fade=crate::fade::WeatherFadeIn::for_weather(crate::field_weather::weather_name(self.field_weather));
                self.screen_fade=None;self.fade_color=(0.0,0.0,0.0);self.fade_level=1.0;
                self.teleport_weather_palette_state=1;
            }
            if done {w.forest=None;}
            if music {self.play_special_map_music();}
        }
        match w.kind {
            WarpKind::Door => self.advance_warp_door(w, STAGE_LEN),
            WarpKind::DoorExit => self.advance_warp_door_exit(w, STAGE_LEN),
            WarpKind::Fade => self.advance_warp_fade(w, STAGE_LEN),
            WarpKind::CavePreview { mut task } => {
                let b=current_raw_keys() & GbButton::B.bit_mask()!=0;
                if task.tick(b) {
                    self.start_default_warp_exit(w,if task.from_underground {"MAP_TYPE_UNDERGROUND"} else {"MAP_TYPE_ROUTE"});
                } else {w.kind=WarpKind::CavePreview {task};}
            },
            WarpKind::FlashEnter {mut task} => {
                if task.tick() {self.start_default_warp_exit(w,"MAP_TYPE_ROUTE");}
                else {w.kind=WarpKind::FlashEnter {task};}
            },
            WarpKind::FlashExit {mut task} => {
                if task.tick() {self.start_default_warp_exit(w,"MAP_TYPE_UNDERGROUND");}
                else {w.kind=WarpKind::FlashExit {task};}
            },
            WarpKind::DefaultExit { door, phase, wipe_frame, fade } => self.advance_default_warp_exit(w, door, phase, wipe_frame, fade),
            WarpKind::Stairs { task } => self.advance_warp_stairs(w, task),
            WarpKind::Fall => self.advance_warp_fall(w),
            WarpKind::Escalator { up } => self.advance_warp_escalator(w, up),
        }
    }

    pub(super) fn door_sound_at(&self,x:i32,y:i32)->u16 {
        let id=GameMap::block_metatile_id(self.map.block_at(x,y));
        if self.map.door_anim(id).is_some_and(|d|d.sliding){firered_data::sfx::SE_SLIDING_DOOR}else{firered_data::sfx::SE_DOOR}
    }

    pub(super) fn advance_warp_door(&mut self, w: &mut WarpAnim, stage_len: u32) {
        match w.stage {
            0 => {
                if w.frame >= stage_len {
                    w.stage = 1;
                    w.frame = 0;
                    self.set_player_facing(Direction::Up);
                    if let Some(slot)=self.object_slot_for(ObjectSlotOwner::Player) {
                        self.object_coordinates[slot].set_port_pair(w.door,self.actor.tile());
                    }
                }
            }
            1 => {
                self.actor.nudge(0.0, -1.0); // MOVE_SPEED_NORMAL walk-in
                if w.frame >= stage_len {
                    self.actor.place(w.door.0, w.door.1, Direction::Up);
                    if let Some(slot)=self.object_slot_for(ObjectSlotOwner::Player) {self.object_coordinates[slot].reposition_port(w.door);}
                    w.stage = 2;
                    w.frame = 0;
                }
            }
            2 => {
                if w.frame >= stage_len {
                    w.stage = 3;
                    w.frame = 0;
                    self.fade_level = 0.0;
                }
            }
            3 => {
                if w.frame==1 {self.set_warp_fade_out_color(&w.dest.0);}
                self.fade_level = w.frame as f32 / stage_len as f32;
                if w.frame >= stage_len {
                    let (m, x, y) = w.dest.clone();
                    let authored_departure = self.map.name().starts_with("Johto_")
                        || self.map.is_authored_door(GameMap::block_metatile_id(self.map.block_at(w.door.0,w.door.1)));
                    let from_type = GameMap::map_type(self.map.name());
                    let preview=self.cave_preview_for_destination(&m,from_type);
                    let forest=self.forest_preview_for_destination(&m);
                    self.enter_map_at_warp(&m,x,y,w.dest_warp_id);
                    if authored_departure && preview.is_none() && forest.is_none()
                        && !crate::map_preview::FlashEnterTask::applies(from_type,GameMap::map_type(self.map.name()))
                        && !crate::map_preview::FlashExitTask::applies(from_type,GameMap::map_type(self.map.name())) {
                        // Authored doors retain their complete open/walk/close
                        // timeline, including the plain fade into the room.
                        w.stage=4;w.frame=0;
                        self.prepare_door_arrival(w,x,y,false);
                    } else {
                        self.start_destination_transition(w,from_type,preview,forest);
                    }
                }
            }
            _ => {
                self.fade_level = 1.0 - (w.frame as f32 / stage_len as f32);
                if w.frame >= stage_len {
                    self.fade_level = 0.0;
                    w.stage = 5; // done — the caller drops the anim
                }
            }
        }
    }

    /// Authored doors open on arrival, then close after the walk onto the
    /// front tile. Native ROM door timelines keep their existing behavior.
    pub(super) fn prepare_door_arrival(&mut self,w:&mut WarpAnim,x:i32,y:i32,johto_fade:bool) {
        let id=GameMap::block_metatile_id(self.map.block_at(x,y));
        let custom=self.map.is_authored_door(id)
            && y+1<(self.map.map_height()as i32) && !self.map.is_blocked(x,y+1);
        if (custom || johto_fade&&self.map.name().starts_with("Johto_"))
            && self.map.behavior_at(x,y)==MB_WARP_DOOR && self.map.door_anim(id).is_some() {
            w.kind=WarpKind::DoorExit;w.door=(x,y);w.stage=0;
            self.actor.place(x,y,Direction::Down);
        }
    }

    pub(super) fn advance_warp_door_exit(&mut self, w: &mut WarpAnim, stage_len: u32) {
        match w.stage {
            0 => {
                self.fade_level = 1.0 - w.frame as f32 / stage_len as f32;
                if w.frame >= stage_len {
                    self.fade_level = 0.0;
                    w.stage = 1;
                    w.frame = 0;
                    self.sfx.play(self.door_sound_at(w.door.0,w.door.1));
                }
            }
            1 => {
                if w.frame >= stage_len {
                    w.stage = 2;
                    w.frame = 0;
                }
            }
            2 => {
                self.actor.nudge(0.0, 1.0);
                if w.frame >= stage_len {
                    self.actor.place(w.door.0, w.door.1 + 1, Direction::Down);
                    if let Some(slot)=self.object_slot_for(ObjectSlotOwner::Player) {
                        self.object_coordinates[slot].reposition_port((w.door.0,w.door.1+1));
                    }
                    w.stage = 3;
                    w.frame = 0;
                }
            }
            _ => {
                if w.frame >= stage_len {
                    w.stage = 5;
                }
            }
        }
    }

    /// One frame of the trainer sight ritual. Returns true when the
    /// battle has started (the caller drops the anim).
    pub(super) fn advance_sight(&mut self, sa: &mut SightAnim) -> bool {
        sa.frame += 1;
        match sa.phase {
            0 => {
                if sa.frame >= SIGHT_EXCL_FRAMES {
                    sa.phase = 1;
                    sa.frame = 0;
                }
            }
            1 => {
                // The trainer walks tile-by-tile at MOVE_SPEED_NORMAL; the
                // shared NPC ticker drives the interpolation.
                self.tick_npcs();
                let arrived = self
                    .npcs
                    .get(sa.npc)
                    .map(|n| n.walking_to.is_none())
                    .unwrap_or(true);
                if arrived {
                    if sa.remaining > 0 {
                        sa.remaining -= 1;
                        if let Some(n) = self.npcs.get_mut(sa.npc) {
                            let (nx, ny) = n.tile();
                            let (dx, dy) = match n.facing {
                                Direction::Down => (0, 1),
                                Direction::Up => (0, -1),
                                Direction::Left => (-1, 0),
                                Direction::Right => (1, 0),
                            };
                            n.update_ground_elevation(&self.map, &self.events, &self.registry, (nx + dx, ny + dy), Some((nx, ny)));
                            if n.elevation.as_ref().is_some_and(|e|!e.fixed_priority) {
                                if let Some(slot)=self.object_slots.iter().position(|o|*o==Some(ObjectSlotOwner::Npc(sa.npc))) {
                                    self.fixed_sprite_priorities[slot]=None;
                                }
                            }
                            n.walking_to = Some((nx + dx, ny + dy));
                            // A scripted walk is an object event step like any
                            // other: stepping into tall grass rustles it (M995).
                            let (tx, ty) = (nx + dx, ny + dy);
                            if let Some(slot)=self.object_slot_for(ObjectSlotOwner::Npc(sa.npc)) {
                                self.object_movement_coords[slot]=Some(((tx,ty),(nx,ny)));
                            }
                            self.begin_object_ground_step(ObjectSlotOwner::Npc(sa.npc),(tx,ty),(nx,ny),false);
                            if Self::is_tall_grass_behavior(virtual_grid_behavior(&self.map,&self.events,&self.registry,tx, ty) as u8 as u16) {
                                self.spawn_grass_rustle(
                                    tx,
                                    ty,
                                    (nx, ny),
                                    RustleOwner::Npc(sa.npc),
                                    false,
                                );
                            }
                        }
                    } else {
                        sa.phase = 2;
                        sa.frame = 0;
                    }
                }
            }
            _ => {
                // Face the player and start the battle.
                let (px, py) = self.actor.tile();
                if let Some(n) = self.npcs.get_mut(sa.npc) {
                    let (nx, ny) = n.tile();
                    n.set_facing(match (px - nx, py - ny) {
                        (1, 0) => Direction::Right,
                        (-1, 0) => Direction::Left,
                        (_, d) if d > 0 => Direction::Down,
                        _ => Direction::Up,
                    });
                }
                // TrainerSeeFunc_PrepareToEngage fixes the live movement
                // callback, then saves its facing and currentCoords into the
                // current map's template. Camera respawns must read the new
                // tile; the existing ObjectEvent's initialCoords stay intact.
                if let Some(n) = self.npcs.get_mut(sa.npc) {
                    let movement = match n.facing {
                        Direction::Down => "MOVEMENT_TYPE_FACE_DOWN",
                        Direction::Up => "MOVEMENT_TYPE_FACE_UP",
                        Direction::Left => "MOVEMENT_TYPE_FACE_LEFT",
                        Direction::Right => "MOVEMENT_TYPE_FACE_RIGHT",
                    };
                    n.movement = NpcMovement::Fixed;
                    n.movement_type = movement.to_string();
                    n.route_idx = 0;
                    n.trainer_idle = None;
                    n.trainer_face_pending = None;
                    let template = (n.object_map == self.map.name())
                        .then(|| (n.local_id_num as u8, n.tile(), movement));
                    if let Some(slot) = self.object_slot_for(ObjectSlotOwner::Npc(sa.npc)) {
                        self.object_copyable_movements[slot] = 0;
                    }
                    if let Some((local, (x, y), movement)) = template {
                        self.write_native_object_template(local, &ObjectTemplateWrite::Position(x, y));
                        self.write_native_object_template(local, &ObjectTemplateWrite::Movement(movement.into()));
                    }
                }
                // TrainerSeeFunc_PrepareToEngage -> CancelPlayerForcedMovement.
                // This changes avatar control, not the remembered spin tile.
                self.end_forced_movement();
                // Only the explicitly owned Studio entry contract uses this
                // legacy animation. Retail encounters use the Task80 script.
                let root = self
                    .npcs
                    .get(sa.npc)
                    .map(|n| n.script.clone())
                    .unwrap_or_default();
                let authored = firered_data::object_scripts::is_authored(&root)
                    || self.studio_scene_draft.as_ref().is_some_and(|d|d.branches.contains_key(&root));
                if authored {
                    // Set before execution: the script may remove its owner.
                    if let Some(npc)=self.npcs.get_mut(sa.npc){npc.sight_contact=true;}
                    if self.start_object_script(&root,Some(sa.npc)){return true;}
                    if let Some(npc)=self.npcs.get_mut(sa.npc){npc.sight_contact=false;}
                }
                self.note_script_gap(&format!("authored sight entry could not start: {root}"));
                return true;
            }
        }
        false
    }

    /// Begin the plain fade ritual for a warp event (DoWarp path). Keeps
    /// the instant fallback (dynamic origin / refused entry).
    /// Original WarpFadeOutScreen, including its cave-preview override.
    pub(super) fn warp_fade_out_color(&self, destination:&str) -> crate::fade::FadeColor {
        if firered_data::map_preview::overrides_warp_fade_to_black(self.map.name(),destination) {
            return crate::fade::FadeColor::Black;
        }
        let from_type=GameMap::map_type(self.map.name());
        let to_type=GameMap::map_type(destination);
        let enter=to_type=="MAP_TYPE_UNDERGROUND" && matches!(from_type,
            "MAP_TYPE_TOWN"|"MAP_TYPE_CITY"|"MAP_TYPE_ROUTE"|"MAP_TYPE_UNDERWATER"
            |"MAP_TYPE_OCEAN_ROUTE"|"MAP_TYPE_UNKNOWN"|"MAP_TYPE_INDOOR"|"MAP_TYPE_SECRET_BASE");
        if enter {crate::fade::FadeColor::White} else {crate::fade::FadeColor::Black}
    }

    pub(super) fn set_warp_fade_out_color(&mut self, destination:&str) -> crate::fade::FadeColor {
        let color=self.warp_fade_out_color(destination);
        self.fade_color=if color==crate::fade::FadeColor::White {(1.0,1.0,1.0)}else{(0.0,0.0,0.0)};
        color
    }

    pub(super) fn start_fade_warp(&mut self, warp: &WarpEvent) {
        let resolved = if warp.dest_map_name.is_none() {
            self.dynamic_warp_target().map(|(m,x,y,id)|((m,x,y),id))
        } else {
            self.resolve_warp_dest(warp).map(|dest|(dest,warp.dest_warp_id as u8 as i8))
        };
        if let Some((dest,dest_warp_id)) = resolved {
            // DoWarp's own SE (src/field_fadetransition.c:541).
            self.sfx.play(firered_data::sfx::SE_EXIT);
            self.warp_anim = Some(WarpAnim {
                kind: WarpKind::Fade,
                stage: 0,
                frame: 0,
                door: self.actor.tile(),
                dest, dest_warp_id,
                offset: (0, 0), forest: None, weather_fade: None,
            });
        }
    }

    /// DoWarp / Task_Teleport2Warp: ladders, arrow mats, warp pads and
    /// walk-in doors — fade out, switch, fade in. No slide, player stays
    /// visible (the fade covers the switch).
    /// `DoEscalatorWarp` (src/field_fadetransition.c:591-595): the ride's own
    /// task, not `DoWarp` — no SE_EXIT, `SE_ESCALATOR` instead.
    pub(super) fn start_escalator_warp(&mut self, warp: &WarpEvent, up: bool) {
        if let Some(dest) = self.resolve_warp_dest(warp) {
            self.warp_anim = Some(WarpAnim {
                kind: WarpKind::Escalator { up },
                stage: 0,
                frame: 0,
                door: self.actor.tile(),
                dest, dest_warp_id: warp.dest_warp_id as u8 as i8,
                offset: (0, 0), forest: None, weather_fade: None,
            });
        }
    }

    pub(super) fn advance_warp_fade(&mut self, w: &mut WarpAnim, stage_len: u32) {
        match w.stage {
            0 => {
                if w.frame==1 {self.set_warp_fade_out_color(&w.dest.0);}
                self.fade_level = w.frame as f32 / stage_len as f32;
                if w.frame >= stage_len {
                    let (m, x, y) = w.dest.clone();
                    let from_type = GameMap::map_type(self.map.name());
                    let preview=self.cave_preview_for_destination(&m,from_type);
                    let forest=self.forest_preview_for_destination(&m);
                    // CB2_LoadMap initializes the stopped field context when
                    // Hall of Fame's main callback hands over to DoWarp.
                    if self.script_run.as_ref().is_some_and(|run| run.wait == ScriptWait::Ending) {
                        self.script_run = None;
                        self.script_lock = false;
                        self.script_lock_all = false;
                        self.script_lock_owner = None;
                    }
                    self.enter_map_at_warp(&m,x,y,w.dest_warp_id);
                    self.start_destination_transition(w,from_type,preview,forest);
                }
            }
            _ => {
                self.fade_level = 1.0 - (w.frame as f32 / stage_len as f32);
                if w.frame >= stage_len {
                    self.fade_level = 0.0;
                    w.stage = 5; // done
                }
            }
        }
    }

    pub(super) fn cave_preview_for_destination(&self,to:&str,from_type:&str)->Option<crate::map_preview::CavePreviewTask> {
        if !firered_data::map_preview::overrides_warp_fade_to_black(self.map.name(),to) {return None;}
        let screen=firered_data::map_preview::screen_for_map(to)?;
        Some(crate::map_preview::CavePreviewTask::new(screen,self.has_flag(&screen.flag),from_type=="MAP_TYPE_UNDERGROUND"))
    }

    pub(super) fn forest_preview_for_destination(&self,to:&str)->Option<crate::map_preview::ForestPreviewTask> {
        let screen=firered_data::map_preview::screen_for_map(to)?;
        if screen.kind!=1 || firered_data::dex_area::map_section(self.map.name())?==screen.map_section {return None;}
        Some(crate::map_preview::ForestPreviewTask::new(screen,self.has_flag(&screen.flag)))
    }

    pub(super) fn start_destination_transition(&mut self,w:&mut WarpAnim,from_type:&str,preview:Option<crate::map_preview::CavePreviewTask>,forest:Option<crate::map_preview::ForestPreviewTask>) {
        let (x,y)=self.actor.tile();
        self.prepare_door_arrival(w,x,y,true);
        if matches!(w.kind,WarpKind::DoorExit) {w.frame=0;return;}
        if let Some(task)=preview {
            self.screen_fade=None;self.freeze_rope_field();
            w.kind=WarpKind::CavePreview {task};w.stage=4;w.frame=0;
        } else if crate::map_preview::FlashEnterTask::applies(from_type,GameMap::map_type(self.map.name())) {
            self.screen_fade=None;self.freeze_rope_field();
            w.kind=WarpKind::FlashEnter {task:crate::map_preview::FlashEnterTask::new()};w.stage=4;w.frame=0;
            w.forest=forest;if forest.is_some() {self.reset_map_name_popup();}
        } else if crate::map_preview::FlashExitTask::applies(from_type,GameMap::map_type(self.map.name())) {
            self.screen_fade=None;self.freeze_rope_field();
            w.kind=WarpKind::FlashExit {task:crate::map_preview::FlashExitTask::new()};w.stage=4;w.frame=0;
            w.forest=forest;if forest.is_some() {self.reset_map_name_popup();}
        } else {
            self.start_default_warp_exit(w,from_type);w.forest=forest;
            if forest.is_some() {self.reset_map_name_popup();}
        }
    }

    /// FieldCB_DefaultWarpExit selects the arrival task from the destination
    /// behavior, independently of the outgoing warp. Special fall/stair/
    /// escalator callbacks keep their own arrivals.
    pub(super) fn start_default_warp_exit(&mut self, w: &mut WarpAnim, from_type: &str) {
        let (x, y) = self.actor.tile();
        let behavior = virtual_grid_behavior(&self.map, &self.events, &self.registry, x, y);
        let door = behavior == MB_WARP_DOOR;
        let cave = behavior == MB_CAVE_DOOR;
        let to_type = GameMap::map_type(self.map.name());
        let white = from_type == "MAP_TYPE_UNDERGROUND" && matches!(to_type,
            "MAP_TYPE_TOWN" | "MAP_TYPE_CITY" | "MAP_TYPE_ROUTE" | "MAP_TYPE_UNDERWATER"
            | "MAP_TYPE_OCEAN_ROUTE" | "MAP_TYPE_UNKNOWN" | "MAP_TYPE_INDOOR" | "MAP_TYPE_SECRET_BASE");
        let color = if white { crate::fade::FadeColor::White } else { crate::fade::FadeColor::Black };
        let fade = crate::fade::PaletteFade::begin(if door { 3 } else { 0 }, 16, 0, color, false);
        w.weather_fade=crate::fade::WeatherFadeIn::for_weather(crate::field_weather::weather_name(self.field_weather));
        self.screen_fade = None;
        self.fade_color = if white { (1.0, 1.0, 1.0) } else { (0.0, 0.0, 0.0) };
        self.fade_level = 1.0;
        self.teleport_weather_palette_state = 1;
        let stairs = stair_slide(behavior).is_some() && !self.quest_log_field.disable_stairs;
        if stairs {
            // Task_ExitStairs locks field input but does not freeze objects.
            self.script_lock=true;self.script_lock_all=true;self.script_lock_owner=None;
        } else { self.freeze_rope_field(); }
        self.set_object_invisible(ObjectSlotOwner::Player, door || cave);
        w.door = (x, y);
        w.stage = 4;
        w.frame = 0;
        w.kind = WarpKind::DefaultExit { door, phase: if door { 5 } else if cave { 1 } else if stairs { 11 } else { 10 }, wipe_frame: 0, fade };
    }

    pub(super) fn start_warp_exit_walk(&mut self, direction: Direction) {
        use firered_data::movement::{Instruction, Dir, Speed};
        let dir = match direction { Direction::Down => Dir::Down, Direction::Up => Dir::Up,
            Direction::Left => Dir::Left, Direction::Right => Dir::Right };
        self.set_object_invisible(ObjectSlotOwner::Player, false);
        // Held action, not a player input or a coordinate jump.
        self.start_player_held_movement(Instruction::Walk { dir, speed: Speed::Normal });
    }

    pub(super) fn play_door_sound(&mut self, x: i32, y: i32) {
        let id = GameMap::block_metatile_id(self.map.block_at(x, y));
        let sound=if self.map.is_authored_door(id) {self.door_sound_at(x,y)} else {firered_data::door_sound_effect(id)};
        self.sfx.play(sound);
    }

    pub(super) fn advance_default_warp_exit(&mut self, w: &mut WarpAnim, door: bool, mut phase: u8, wipe_frame: u32, mut fade: crate::fade::PaletteFade) {
        if w.stage < 4 {
            w.stage += 1;
            w.frame = 0;
            return;
        }
        let fading=w.weather_fade.as_ref().map_or(fade.active(),crate::fade::WeatherFadeIn::active);
        let ready = !fading && self.teleport_weather_palette_state != 1 && w.forest.is_none();
        let standing = self.held_state(ObjectSlotOwner::Player) != Some(HeldMovement::Running);
        match phase {
            5 => {
                // SetUpWarpExitTask only created the task. Task_ExitDoor's
                // first invocation starts the wipe and its own 25-call timer.
                w.frame = 0;
                w.kind = WarpKind::DefaultExit { door, phase: 6, wipe_frame: 0, fade };
                return;
            }
            6 if w.frame == 25 => {
                self.play_door_sound(w.door.0, w.door.1);
                self.scene_door = Some(SceneDoor { x: w.door.0, y: w.door.1, opening: true, frame: 0, hold: true });
                phase = 7;
            }
            7 if self.scene_door.as_ref().is_none_or(|d| d.frame >= SCENE_DOOR_FRAMES) => {
                self.start_warp_exit_walk(Direction::Down);
                phase = 8; w.frame = 0;
            }
            8 if w.frame == 14 => {
                self.scene_door = Some(SceneDoor { x: w.door.0, y: w.door.1, opening: false, frame: 0, hold: false });
                phase = 9;
            }
            9 if ready && standing && self.scene_door.is_none() && barn_door_wipe_edges(wipe_frame).is_none() => {
                self.clear_finished_held_owner(ObjectSlotOwner::Player);
                phase = 4;
            }
            1 if ready => { self.start_warp_exit_walk(self.actor.facing()); phase = 2; }
            2 if standing => { phase = 4; }
            10 if ready => { phase = 4; }
            // Task_ExitStairs case0: fast walk in place and a signed 1/32
            // pixel displacement. The object coordinates stay on the warp.
            11 => {
                use firered_data::movement::{Instruction,Dir,Speed};
                let behavior=self.map.behavior_at(w.door.0,w.door.1);
                let (sx,sy)=stair_slide(behavior).expect("directional stair arrival");
                let speed=((sx*32.0) as i16,(sy*32.0) as i16);
                let dir=if matches!(behavior,MB_UP_RIGHT_STAIR_WARP|MB_DOWN_RIGHT_STAIR_WARP) {Dir::Left} else {Dir::Right};
                self.start_player_held_movement(Instruction::WalkInPlace {dir,speed:Speed::Fast});
                self.camera_locked=true;self.camera_object=None;
                let want=((speed.0*16)>>5,(speed.1*16)>>5);
                self.actor.nudge((want.0-w.offset.0) as f32,(want.1-w.offset.1) as f32);
                w.offset=want;w.frame=0;phase=12;
                w.weather_fade=crate::fade::WeatherFadeIn::for_weather(crate::field_weather::weather_name(self.field_weather));
                // The task restarts WarpFadeInScreen on its initialization frame.
                fade=crate::fade::PaletteFade::begin(0,16,0,if self.fade_color==(1.0,1.0,1.0) {crate::fade::FadeColor::White} else {crate::fade::FadeColor::Black},false);
            }
            12 => {
                let behavior=self.map.behavior_at(w.door.0,w.door.1);
                let (sx,sy)=stair_slide(behavior).expect("directional stair arrival");
                let remaining=16i16.saturating_sub(w.frame.min(16) as i16);
                let want=((((sx*32.0) as i16)*remaining)>>5,(((sy*32.0) as i16)*remaining)>>5);
                self.actor.nudge((want.0-w.offset.0) as f32,(want.1-w.offset.1) as f32);
                w.offset=want;
                if w.frame>16 {phase=13;}
            }
            13 if ready => {
                // CameraObjectReset1, UnlockPlayerFieldControls, DestroyTask.
                self.camera_locked=false;self.camera_object=None;
                self.center_camera();self.camera.update(0.0);
                self.script_lock=false;self.script_lock_all=false;self.script_lock_owner=None;
                w.stage=5;return;
            }
            4 => {
                self.unfreeze_npcs();
                self.script_lock = false; self.script_lock_all = false; self.script_lock_owner = None;
                w.stage = 5;
                return;
            }
            _ => {}
        }
        // Tasks poll the preceding fade state; UpdatePaletteFade follows.
        if let Some(weather)=w.weather_fade.as_mut() {
            self.fade_level=weather.tick() as f32/16.0;
        } else {
            // VBlank transfers the last completed BG palette. The task and
            // this frame's UpdatePaletteFade run after that transfer.
            let visible = fade.bg_coeff();
            fade.tick();
            self.fade_level = visible as f32 / 16.0;
        }
        w.kind = WarpKind::DefaultExit { door, phase, wipe_frame: wipe_frame.saturating_add(1), fade };
    }

    /// `EventScript_DoFallWarp` (data/scripts/hole.inc:23-32): `delay 20`, the
    /// player sprite goes invisible, `playse SE_FALL`, `delay 60`, then
    /// `special DoFallWarp` switches the map. `FieldCB_FallWarpExit` fades the
    /// new floor in.
    pub(super) fn start_fall_arrival(&mut self) {
        let owner = ObjectSlotOwner::Player;
        self.play_special_map_music();
        self.start_screen_fade("FADE_FROM_BLACK", 0);
        self.teleport_weather_palette_state = 1;
        self.teleport_freeze_field();
        // FallWarpEffect_1 falls through to the weather gate on
        // this frame. Capture MODE separately from ground TABLE.
        self.set_object_invisible(owner, true);
        if let Some(slot) = self.object_slot_for(owner) {
            let selected = self.selected_object_slot;
            self.selected_object_slot = slot;
            self.face_selected_object(self.actor.facing());
            self.selected_object_slot = selected;
        }
        let bounds = self.object_visibility_bounds(owner);
        let mut data = [0; 16];
        data[0] = 1;
        data[4] = i16::from(self.object_subsprite_mode(owner));
        let table = self.object_slot_for(owner)
            .map_or(0, |slot| self.object_subsprite_tables[slot]);
        self.set_object_fixed_priority(owner, true, None);
        self.teleport_sprite_priority = Some(1);
        self.set_object_subsprite_mode(owner, 2);
        self.fall_arrival = Some(firered_data::fall_phase::PhaseState {
            data, y: bounds.position.1, y2: self.player_jump_z as i16,
            object_flags: (1 << 13) | (1 << 26), priority_byte: 1 << 2,
            packed_subsprites: (table & 63) | (2 << 6),
        });
    }

    pub(super) fn advance_warp_fall(&mut self, w: &mut WarpAnim) {
        let owner = ObjectSlotOwner::Player;
        match w.stage {
            0 => {
                if w.frame >= FALL_DELAY_BEFORE_HIDE {
                    self.sfx.play(firered_data::sfx::SE_FALL);
                    w.stage = 1;
                    w.frame = 0;
                }
            }
            1 => {
                if w.frame >= FALL_DELAY_TO_WARP {
                    let (m, x, y) = w.dest.clone();
                    self.enter_map_at_warp(&m, x, y, w.dest_warp_id);
                    self.start_fall_arrival();
                    w.stage = 2;
                    w.frame = 0;
                }
            }
            _ => {
                let mut state = self.fall_arrival.take().expect("fall arrival task");
                if state.data[0] == 1 {
                    // FallWarpEffect_2 always yields, including the frame on
                    // which weather finishes: descent starts next frame.
                    if self.teleport_weather_palette_state != 1 { state.data[0] = 2; }
                } else if state.data[0] == 6 {
                    // FallWarpEffect_7 executes on the frame AFTER shake ends.
                    self.script_lock = false;
                    self.script_lock_all = false;
                    self.camera_locked = false;
                    self.camera_object = None;
                    self.unfreeze_npcs();
                    self.center_camera();
                    self.camera.update(0.0);
                    self.fall_camera_pan = 0;
                    self.player_jump_z = 0;
                    self.teleport_sprite_priority = None;
                    let (x, y) = self.actor.tile();
                    if matches!(self.map.name(), "SeafoamIslands_B3F" | "SeafoamIslands_B4F")
                        && firered_data::battle_bg::is_surfable(self.map.behavior_at(x, y))
                    {
                        self.vars.set("VAR_TEMP_1", 1);
                        self.force_surf_avatar();
                    }
                    w.stage = 5;
                    return;
                } else {
                    loop {
                        let bounds = self.object_visibility_bounds(owner);
                        state.y = bounds.position.1;
                        let old_flags = state.object_flags;
                        let signals = state.step(bounds.corner.1,
                            bounds.camera_offset.map_or(0, |offset| offset.1));
                        self.player_jump_z = i32::from(state.y2);
                        self.set_object_invisible(owner, state.object_flags & (1 << 13) != 0);
                        self.set_object_subsprite_mode(owner, state.packed_subsprites >> 6);
                        if old_flags & (1 << 26) != 0 && state.object_flags & (1 << 26) == 0 {
                            self.set_object_fixed_priority(owner, false, None);
                            self.teleport_sprite_priority = None;
                        }
                        if state.object_flags & 4 != 0 && old_flags & 4 == 0 {
                            let (current, previous) = self.object_ground_coords(owner);
                            self.spawn_grass_rustle(current.0, current.1, previous, RustleOwner::Player, false);
                        }
                        if state.object_flags & 8 != 0 && old_flags & 8 == 0 {
                            if let Some(slot) = self.object_slot_for(owner) {
                                self.object_ground[slot].request_finish(true);
                            }
                        }
                        if let Some(sound) = signals.sound { self.sfx.play(sound); }
                        if let Some((_, y)) = signals.camera_pan { self.fall_camera_pan = y; }
                        if !signals.continue_dispatch { break; }
                    }
                }
                // Stage3 means the task owns visibility (phase3 onwards), not
                // the outgoing hole script's unconditional hidden overlay.
                if state.object_flags & (1 << 13) == 0 { w.stage = 3; }
                self.fall_arrival = Some(state);
            }
        }
    }

    /// Riding an escalator (`StartEscalatorWarp` → `sEscalatorWarpFieldEffectFuncs`,
    /// src/field_effect.c:1323-1400): the ride plays `SE_ESCALATOR`
    /// (`EscalatorWarpEffect_2`, `:1348-1364`), staggers the sprite aside over
    /// 4 steps (`Escalator_AnimatePlayerGoingDown/Up`, `:1404-1430`, one step
    /// every other frame), fades out and switches floors, then slides the
    /// arrival back into place over 16 more steps
    /// (`EscalatorWarpInEffect_2/3`, `:1495-1525`).
    pub(super) fn advance_warp_escalator(&mut self, w: &mut WarpAnim, up: bool) {
        /// `Escalator_BeginFadeOutToNewMap` + `FieldCB_EscalatorWarpIn`.
        const SLIDE_OUT_END: u32 = 9;
        const SLIDE_IN_END: u32 = 32;
        match w.stage {
            0 => {
                // `advance_warp` bumps the frame before dispatching, so the
                // ride's first frame reads 1.
                if w.frame <= 1 {
                    self.sfx.play(firered_data::sfx::SE_ESCALATOR);
                }
                let want = escalator_offset(w.frame, up);
                self.actor
                    .nudge((want.0 - w.offset.0) as f32, (want.1 - w.offset.1) as f32);
                w.offset = want;
                if w.frame >= SLIDE_OUT_END {
                    w.stage = 1;
                    w.frame = 0;
                }
            }
            1 => {
                self.fade_level = w.frame as f32 / WARP_FADE_LEN as f32;
                if w.frame >= WARP_FADE_LEN {
                    let (m, x, y) = w.dest.clone();
                    self.enter_map_at_warp(&m,x,y,w.dest_warp_id);
                    w.offset = (0, 0);
                    w.stage = 2;
                    w.frame = 0;
                }
            }
            2 => {
                self.fade_level = 1.0 - (w.frame as f32 / SLIDE_IN_END as f32);
                let want = escalator_arrival_offset(w.frame);
                self.actor
                    .nudge((want.0 - w.offset.0) as f32, (want.1 - w.offset.1) as f32);
                w.offset = want;
                if w.frame >= SLIDE_IN_END {
                    // Land exactly in place.
                    self.actor
                        .nudge(-(w.offset.0 as f32), -(w.offset.1 as f32));
                    w.offset = (0, 0);
                    self.fade_level = 0.0;
                    w.stage = 5;
                }
            }
            _ => {}
        }
    }

    /// DoStairWarp calls Task_StairWarp immediately: lock/freeze/reset-camera
    /// precede the first scheduled wait-for-held-movement frame.
    pub(super) fn start_stair_warp(&mut self, warp:&WarpEvent, behavior:u16) {
        if warp.dest_map_name.is_none() {self.do_warp(warp);return;}
        let Some(dest)=self.resolve_warp_dest(warp) else {return;};
        let delay=if self.bike_riding {self.bike_riding=false;12} else {0};
        let padding=self.warp_destination.0[3];
        self.warp_destination=Self::native_warp_data(&dest.0,dest.1,dest.2,warp.dest_warp_id as u8 as i8);
        self.warp_destination.0[3]=padding;
        self.freeze_rope_field();self.camera_locked=true;self.camera_object=None;
        self.warp_anim=Some(WarpAnim {kind:WarpKind::Stairs {task:StairWarpTask::new(behavior,delay)},
            stage:1,frame:0,door:self.actor.tile(),dest,dest_warp_id:warp.dest_warp_id as u8 as i8,offset:(0,0),forest:None,weather_fade:None});
    }

    pub(super) fn stairs_walk_in_place(&mut self) {
        use firered_data::movement::{Instruction,Dir,Speed};
        let dir=match self.actor.facing() {Direction::Down=>Dir::Down,Direction::Up=>Dir::Up,
            Direction::Left=>Dir::Left,Direction::Right=>Dir::Right};
        self.clear_finished_held_owner(ObjectSlotOwner::Player);
        self.start_player_held_movement(Instruction::WalkInPlace {dir,speed:Speed::Normal});
    }

    /// Native Task_StairWarp data words, including signed fixed-point sprite
    /// offsets. Fade/music are polled before this frame's palette update.
    pub(super) fn advance_warp_stairs(&mut self,w:&mut WarpAnim,mut task:StairWarpTask) {
        match w.stage {
            0 => {
                self.freeze_rope_field();self.camera_locked=true;self.camera_object=None;
                w.stage=1;w.frame=0;
            }
            1 => {
                if self.turn_beat==0 && self.held_state(ObjectSlotOwner::Player)!=Some(HeldMovement::Running) {
                    self.clear_finished_held_owner(ObjectSlotOwner::Player);
                    if task.data[15]!=0 {task.data[15]-=1;}
                    else {
                        self.rope_fade_old_music();
                        self.teleport_sprite_priority=Some(1);
                        let (sx,sy)=native_stair_velocity(task.data[1] as u16).expect("directional stairs");
                        task.data[2]=sx;task.data[3]=sy;
                        self.stairs_walk_in_place();
                        self.sfx.play(firered_data::sfx::SE_EXIT);
                        w.stage=2;w.frame=0;
                    }
                }
            }
            2 | 3 => {
                if task.data[3]>0 || task.data[6]>6 {task.data[5]=task.data[5].wrapping_add(task.data[3]);}
                task.data[4]=task.data[4].wrapping_add(task.data[2]);
                task.data[6]=task.data[6].wrapping_add(1);
                let want=(task.data[4]>>5,task.data[5]>>5);
                self.actor.nudge((want.0-w.offset.0) as f32,(want.1-w.offset.1) as f32);
                w.offset=want;
                if self.held_state(ObjectSlotOwner::Player)==Some(HeldMovement::Finished) {self.stairs_walk_in_place();}
                if w.stage==2 {
                    task.data[15]+=1;
                    if task.data[15]>=12 {
                        let color=self.set_warp_fade_out_color(&w.dest.0);
                        task.fade=Some(crate::fade::PaletteFade::begin(0,0,16,color,false));
                        self.screen_fade=None;w.stage=3;w.frame=0;
                    }
                } else if task.fade.as_ref().is_some_and(|fade|!fade.active()) && self.sfx.map_music_stopped() {
                    w.stage=4;w.frame=0;
                }
            }
            4 => {
                let (map,x,y)=w.dest.clone();let from_type=GameMap::map_type(self.map.name());
                self.teleport_sprite_priority=None;
                let preview=self.cave_preview_for_destination(&map,from_type);
                let forest=self.forest_preview_for_destination(&map);
                self.enter_map_at_warp(&map,x,y,w.dest_warp_id);
                w.offset=(0,0); // new sprite, not the old source's x2/y2
                self.start_destination_transition(w,from_type,preview,forest);
                return;
            }
            _ => unreachable!("source stair task stage"),
        }
        if let Some(fade)=task.fade.as_mut() {fade.tick();self.fade_level=fade.bg_coeff() as f32/16.0;}
        w.kind=WarpKind::Stairs {task};
    }

    pub(super) fn dynamic_warp_target(&self) -> Option<(String,i32,i32,i8)> {
        self.dynamic_warp_dest.clone().map(|(m,x,y)|(m,x,y,self.dynamic_warp_dest_id.unwrap_or(-1)))
            .or_else(||self.dynamic_warp_origin.clone().map(|(m,x,y)|(m,x,y,self.dynamic_warp_origin_id.unwrap_or(-1))))
    }

    /// Execute a warp event: teleport to its destination map's warp tile.
    pub(super) fn do_warp(&mut self, warp: &WarpEvent) {
        if warp.dest_map_name.is_none() {
            // MAP_DYNAMIC warp (elevators): `setdynamicwarp` names the target
            // when the script picked a floor (`ScrCmd_setdynamicwarp`,
            // src/scrcmd.c:819-829); otherwise it is the recorded origin that
            // entering this map from a directional step left behind.
            if let Some((m,x,y,id))=self.dynamic_warp_target() {
                self.enter_map_at_warp(&m,x,y,id);
            }
            return; // warp into an unconverted map — do nothing
        }
        if let Some((dest, tx, ty)) = self.resolve_warp_dest(warp) {
            self.enter_map_at_warp(&dest,tx,ty,warp.dest_warp_id as u8 as i8);
        }
    }

}

/// `CB2_WhiteOut`'s black hold (`gMain.state >= 120`, src/overworld.c:1547).
pub(super) const CB2_WHITEOUT_FRAMES: u32 = 120;

/// Field return fade remains a separate legacy walk; the battle exit uses
/// FastBlackFade's alternating RGB555 banks and software finishing tail.
pub(super) const FIELD_FADE_IN_FRAMES: u32 = 16;

/// Warp cutscene kinds (decomp field_fadetransition.c, M268/M271):
/// - Door (Task_DoorWarp): door opens 16f -> player walks up 16f -> door
///   closes 16f (player hidden) -> fade to black 16f -> map switch ->
///   fade in 16f.
/// - Fade (DoWarp/Task_Teleport2Warp): ladders, arrow mats, warp pads and
///   walk-in doors — plain fade out 16f, map switch, fade in 16f.
/// - Stairs (Task_StairWarp): 1f lock, 12f diagonal slide, fade-out 16f
///   while still sliding, map switch, fade in 16f.
#[derive(Clone)]
pub(super) enum WarpKind {
    FlashExit { task: crate::map_preview::FlashExitTask },
    FlashEnter { task: crate::map_preview::FlashEnterTask },
    CavePreview { task: crate::map_preview::CavePreviewTask },
    Door,
    /// Arrival through an authored Johto door: fade in, open, walk out, close.
    DoorExit,
    Fade,
    /// Task_ExitDoor phases 6/7/8/9/4; NonAnimDoor 1/2; NonDoor 10.
    DefaultExit { door: bool, phase: u8, wipe_frame: u32, fade: crate::fade::PaletteFade },
    /// Riding an escalator (`StartEscalatorWarp`, src/field_effect.c:1323-1400):
    /// the player staggers aside over ~8 frames, the screen fades, the map
    /// switches and the arrival slides back into place over 32.
    Escalator { up: bool },
    /// Falling through a hole (`EventScript_DoFallWarp`, data/scripts/hole.inc:
    /// 23-32): 20 frames of standing, the player sprite goes invisible
    /// (`Movement_SetInvisible`) with SE_FALL, 60 more frames of nothing, then
    /// the map switches (`special DoFallWarp` → `DoFallWarp`,
    /// src/field_fadetransition.c:585-589).
    Fall,
    /// Task_StairWarp's native signed data words and palette fade.
    Stairs { task: StairWarpTask },
}

#[derive(Clone,Copy)]
pub(super) struct StairWarpTask {
    pub(super) data:[i16;16],
    pub(super) fade:Option<crate::fade::PaletteFade>,
}

impl StairWarpTask {
    pub(super) fn new(behavior:u16,delay:i16)->Self {
        let mut data=[0;16];data[1]=behavior as i16;data[15]=delay;
        Self {data,fade:None}
    }
}

pub(super) const ICEFALL_COORDS:[(i32,i32);9]=[(8,3),(10,5),(15,5),(8,9),(9,9),(16,9),(8,10),(9,10),(8,14)];

pub(super) struct WarpAnim {
    pub(super) kind: WarpKind,
    pub(super) stage: u8,
    pub(super) frame: u32,
    pub(super) door: (i32, i32),
    pub(super) dest: (String, i32, i32),
    pub(super) dest_warp_id: i8,
    /// Sprite offset already applied by a slide (`sprite->x2/y2` on hardware);
    /// animations nudge by the delta to the next frame's value.
    pub(super) offset: (i16, i16),
    pub(super) forest: Option<crate::map_preview::ForestPreviewTask>,
    pub(super) weather_fade: Option<crate::fade::WeatherFadeIn>,
}

impl WarpAnim {
    pub(super) fn player_hidden(&self) -> bool {
        match self.kind {
            WarpKind::Door => matches!(self.stage, 2 | 3),
            WarpKind::DoorExit => matches!(self.stage, 0 | 1),
            // The falling player is invisible from the moment the movement
            // script's `set_invisible` runs until FallWarpEffect_3 reveals it.
            WarpKind::Fall => matches!(self.stage, 1 | 2),
            _ => false,
        }
    }
}

/// `Escalator_AnimatePlayerGoingDown/Up` (src/field_effect.c:1404-1430): the
/// outgoing ride shifts the player's sprite by `Cos(0x84, n)` / `Sin(0x94, n)`
/// (down) or `Cos(0x7c, n)` / `Sin(0x76, n)` (up), where the amplitude `n` is
/// the step counter — it grows by one every *other* frame and the ride ends
/// once `n > 3` (`EscalatorWarpEffect_3/5`), i.e. 4 steps over 9 frames.
/// `Sin(index, amplitude) = (amplitude * gSineTable[index]) >> 8`,
/// `Cos(index, amplitude) = (amplitude * gSineTable[index + 64]) >> 8`
/// (src/trig.c:1-9); the table is `battle::SINE_TABLE`.
pub(crate) fn escalator_offset(frame: u32, up: bool) -> (i16, i16) {
    let n = (frame / 2).min(4) as i32;
    let (x_angle, y_angle) = if up { (0x7c, 0x76) } else { (0x84, 0x94) };
    (
        crate::battle::sin_scaled((x_angle + 64) as u8, n) as i16,
        crate::battle::sin_scaled(y_angle as u8, n) as i16,
    )
}

/// `EscalatorWarpInEffect_2/3` (src/field_effect.c:1495-1525): the arrival
/// slides the sprite back into place — the amplitude starts at 16 and drops by
/// one every other frame until it reaches 0 (32 frames).
pub(crate) fn escalator_arrival_offset(frame: u32) -> (i16, i16) {
    let n = 16 - (frame / 2).min(16) as i32;
    (
        crate::battle::sin_scaled((0x84 + 64) as u8, n) as i16,
        crate::battle::sin_scaled(0x94, n) as i16,
    )
}

/// The fall-hole timeline's two halves; frame `FALL_DELAY_BEFORE_HIDE` is the
/// first frame of the fall (`EventScript_DoFallWarp`'s `delay 20` boundary).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FallPhase {
    /// `delay 20` — the player is still standing on the hole.
    Standing,
    /// `set_invisible` + `playse SE_FALL` + `delay 60`.
    Falling,
}

/// Which half of the fall script frame `frame` (counted from the animation's
/// start) is in.
pub(crate) fn fall_phase(frame: u32) -> FallPhase {
    if frame < FALL_DELAY_BEFORE_HIDE {
        FallPhase::Standing
    } else {
        FallPhase::Falling
    }
}

/// The fall-hole script's frame budget (`data/scripts/hole.inc:23-32`): the
/// `delay 20` before `set_invisible`, then the `delay 60` before the warp.
pub(super) const FALL_DELAY_BEFORE_HIDE: u32 = 20;

pub(super) const FALL_DELAY_TO_WARP: u32 = 60;

/// The fade-in length every warp shares (`advance_warp`, 16 frames).
pub(super) const WARP_FADE_LEN: u32 = 16;

/// The door-warp's open-door overlay this instant: `(door tile, image index)`
/// where image 0..=2 are the anim sheet's increasingly-open frames (field_door.c
/// sDoorAnimFrames_Open/CloseSmall, 4-frame dwell each). `None` shows the closed
/// metatile (also the first open quarter and the last close quarter) and when no
/// door warp is running.
pub(super) fn door_anim_frame(warp: Option<&WarpAnim>) -> Option<(i32, i32, usize)> {
    let w = warp?;
    // Stage frame runs 0..=15 (the >=16 check transitions within the same
    // advance), four anim quarters per stage.
    let quarter = w.frame as usize / 4;
    let stage = match w.kind {
        WarpKind::Door => w.stage,
        WarpKind::DoorExit => w.stage.checked_sub(1)?,
        _ => return None,
    };
    match stage {
        // Open: closed, img0, img1, img2.
        0 if quarter > 0 => Some((w.door.0, w.door.1, quarter - 1)),
        // Walk-in: the door stays fully open.
        1 => Some((w.door.0, w.door.1, 2)),
        // Close: img2, img1, img0, closed.
        2 if quarter < 3 => Some((w.door.0, w.door.1, 2 - quarter)),
        _ => None,
    }
}

/// Outward Task_BarnDoorWipe/Child WIN0H/WIN1H boundaries. Parent
/// initializes, creates the child, waits, then restores the GPU windows.
/// Software rendering models the windows, not the hardware registers.
pub(super) fn barn_door_wipe_edges(frame: u32) -> Option<(u32, u32)> {
    if frame <= 1 { return Some((120, 120)); }
    let mut offset = 0i32;
    for _ in 0..frame.saturating_sub(2) {
        if offset > 120 { return None; }
        offset += if 120 - offset < 90 { 4 } else { 2 };
    }
    if offset > 120 { Some((0, 240)) } else { Some(((120 - offset) as u32, (120 + offset) as u32)) }
}
