use super::*;

impl FireRedGame {
    /// `applymovement` (M560): the object's script label or the player, plus
    /// the extracted `*_Movement_*` label. Unknown labels leave the field
    /// alone (the port never plays a half sequence).
    pub(super) fn movement_sequence(&self,label:&str)->Option<Vec<firered_data::movement::Instruction>>{
        let native=firered_data::movement::MovementSet::shared();
        let draft=self.studio.scene_draft.as_ref();
        // A map draft is a complete replacement, including deleted labels.
        let local=match draft.and_then(|d|d.map_movements.get(self.map.name())){
            Some(sequences)=>sequences.get(label).map(Vec::as_slice),
            None=>native.local_sequence(self.map.name(),label),
        };
        local.map(|s|s.to_vec())
            .or_else(||draft.and_then(|d|d.movements.get(label).cloned()))
            .or_else(||native.common_sequence(label).map(|s|s.to_vec()))
    }

    pub(super) fn start_movement(&mut self, who: Option<&str>, label: &str) {
        let local_id = match who {
            None=>255,
            Some(handle)=>self.local_id_number(handle)
                .or_else(||self.scene_object(handle).map(|i|self.npcs[i].local_id_num)).unwrap_or(0),
        };
        self.last_movement_local_id=local_id;
        let map=self.map.name().to_string();
        let slot=self.movement_object_owner(&map,local_id)
            .and_then(|owner|self.object_slot_for(owner));
        if let Err(error)=self.native_start_movement_label(slot,&map,label) {self.note_script_gap(&error);}
    }

    /// ScriptMovement_TryAddNewMovement rejects an unfinished script on the
    /// same event slot; it does not replace or run it in parallel. Engine-held
    /// actions are separate from that script ownership.
    pub(super) fn queue_script_movement(&mut self, task: MovementTask) -> bool {
        match self.native_start_typed_movement(task) {
            Ok(rejected) => !rejected,
            Err(error) => { self.note_script_gap(&error); false }
        }
    }

    /// ScriptMovement_UnfreezeObjectEvents destroys the sequence driver.
    /// An already issued held action still finishes; further script actions
    /// are never issued after release. Unstarted requests have no held action.
    pub(super) fn release_script_movements(&mut self) {
        self.native_release_script_movements();
    }

    /// The object a scene names: the decomp's `applymovement` takes a localId
    /// (`LOCALID_DOTTED_HOLE_THIEF`), the port's hand-written scenes mostly a
    /// script label — both are handles on the same `Npc`. A bare number is the
    /// object's own localId (`GetObjectEventIdByLocalIdAndMap` matches the
    /// number, src/event_object_movement.c:1482-1494); it is what
    /// `VAR_LAST_TALKED` carries, so two objects sharing a script label stay
    /// apart (M809).
    pub(super) fn scene_object(&self, handle: &str) -> Option<usize> {
        let num = handle.parse::<u16>().ok();
        let matches = |n: &Npc| n.object_map == self.map.name()
            && (num == Some(n.local_id_num) || n.script == handle || n.local_id.as_deref() == Some(handle));
        self.npcs.iter().position(|n| n.active && matches(n))
            .or_else(|| self.npcs.iter().position(matches))
    }

    pub(super) fn live_scene_object(&self, handle: &str) -> Option<usize> {
        if let Some(number) = self.local_id_number(handle) { return self.npc_by_local_id_number(number); }
        self.scene_object(handle).filter(|&i| self.npcs[i].active)
    }

    /// GetObjectEventIdByLocalIdAndMap ignores the map only for PLAYER (255).
    /// Connected maps retain event identities, even after coordinates shift.
    /// Logical view center while tracking a represented event. Native
    /// CameraMove maintains SaveBlock1.pos separately; retained pixel/tile
    /// offsets when changing the followed sprite still need full integration.
    pub(super) fn object_view_center(&self) -> (i32, i32) {
        if self.camera_locked {
            if let Some(c) = self.camera_event.and_then(|i| self.camera_events.get(i)).filter(|c| c.active) {
                return c.current;
            }
        }
        self.saved_player_position()
    }

    pub(super) fn camera_on_map(&self, map: &str) -> Option<usize> {
        self.camera_events.iter().position(|c| c.active && c.map == map)
    }

    pub(super) fn sync_camera_event_view(&mut self) {
        let camera = self.camera_event.and_then(|i| self.camera_events.get(i)).filter(|c| c.active);
        self.camera_object = camera.map(|c| c.position);
        self.camera_object_map = camera.map(|c| c.map.clone());
        if let Some(c) = camera {
            self.camera_object_home = c.home;
            self.camera_object_facing = c.facing;
        }
    }

    pub(super) fn set_camera_event_position(&mut self, i: usize, position: (f32, f32)) {
        if let Some(c) = self.camera_events.get_mut(i).filter(|c| c.active) { c.position = position; }
        self.sync_camera_event_view();
    }

    pub(super) fn advance_npc_sprite_animation(&mut self, i: usize) {
        self.begin_object_animation_callback(ObjectSlotOwner::Npc(i));
        // ShowStartMenu freezes normal object movement/animation. Preserve
        // an existing script/VS freeze instead of taking ownership of it.
        if self.menu.is_some() && matches!(self.npcs[i].movement,NpcMovement::RaiseHand(_))
            && self.npcs[i].frozen_frame.is_none() {
            self.freeze_npc(i);
            self.npcs[i].trainer_ui_frozen=self.npcs[i].frozen_frame.is_some();
        } else if self.menu.is_none() && self.npcs[i].trainer_ui_frozen
            && self.vs_seeker_task.is_none() && !self.vs_seeker_reset_pending && !self.script_lock {
            self.npcs[i].trainer_ui_frozen=false;
            self.unfreeze_object_animation(ObjectSlotOwner::Npc(i));
        }
        let normal=self.held_state(ObjectSlotOwner::Npc(i)).is_none()
            && self.npcs[i].frozen_frame.is_none() && !self.npcs[i].script_step;
        if normal {
            let n=&mut self.npcs[i];
            if let Some(direction)=n.trainer_face_pending.take() {
                n.trainer_idle=None; n.set_facing(direction); n.face_animation(&self.vars);
            }
            if let NpcMovement::RaiseHand(kind)=n.movement {
                let idle=n.trainer_idle.get_or_insert_with(||firered_data::trainer_idle::Idle::new(kind));
                if let Some(number)=idle.tick(n.animation.ended) {
                    n.animation.start(number); n.animation.paused=false; n.movement_animation_initialized=true;
                    if let Some(slot)=self.object_slots.iter().position(|o|*o==Some(ObjectSlotOwner::Npc(i))) {self.object_animation_control[slot].disable=false;}
                }
                n.sprite_x2=idle.x2; n.jump_z=i32::from(idle.y2);
            }
        }
        self.finish_object_animation_callback(ObjectSlotOwner::Npc(i));
        self.npcs[i].advance_animation(&self.vars);
    }

    pub(super) fn set_rematch_cardinal_movement(&mut self,i:usize,direction:Direction,zero_offsets:bool) {
        if let Some(slot)=self.object_slot_for(ObjectSlotOwner::Npc(i)) {self.object_copyable_movements[slot]=0;}
        let n=&mut self.npcs[i];
        n.movement=NpcMovement::Fixed;
        n.movement_type=match direction {Direction::Up=>"MOVEMENT_TYPE_FACE_UP",Direction::Down=>"MOVEMENT_TYPE_FACE_DOWN",
            Direction::Left=>"MOVEMENT_TYPE_FACE_LEFT",Direction::Right=>"MOVEMENT_TYPE_FACE_RIGHT"}.into();
        n.route_idx=0; n.trainer_face_pending=Some(direction);
        if zero_offsets {n.sprite_x2=0;n.jump_z=0;}
    }

    pub(super) fn player_graphics_id(&self) -> u8 {
        if self.flash_player_pose {return if self.player_female {10}else{3};}
        if let Some(id)=self.quest_log_field.player_graphics {return id;}
        if let Some(id) = self.player_vs_seeker_graphics { return id; }
        if let Some(id) = self.player_fishing_graphics { return id; }
        static PLAYER_GFX_IDS: std::sync::OnceLock<[u8; 6]> = std::sync::OnceLock::new();
        let ids = PLAYER_GFX_IDS.get_or_init(|| {
            let db = firered_data::object_graphics::ObjectGraphics::shared();
            [
                db.num("OBJ_EVENT_GFX_RED_NORMAL").expect("player graphics"),
                db.num("OBJ_EVENT_GFX_RED_BIKE").expect("player graphics"),
                db.num("OBJ_EVENT_GFX_RED_SURF").expect("player graphics"),
                db.num("OBJ_EVENT_GFX_GREEN_NORMAL").expect("player graphics"),
                db.num("OBJ_EVENT_GFX_GREEN_BIKE").expect("player graphics"),
                db.num("OBJ_EVENT_GFX_GREEN_SURF").expect("player graphics"),
            ]
        });
        let base = if self.player_female { 3 } else { 0 };
        let off = if self.player_riding { 2 } else if self.bike_riding { 1 } else { 0 };
        ids[base + off]
    }
    pub(super) fn player_animation_direction(&self) -> u8 {
        match self.actor.facing() {Direction::Down=>0,Direction::Up=>1,Direction::Left=>2,Direction::Right=>3}
    }
    /// SetPlayerAvatarObjectEventIdAndObjectId restores gender from the saved
    /// ObjectEvent graphics, then SetPlayerAvatarExtraStateTransition derives
    /// normal/bike/surf state. The port persists the six legal menu-save
    /// avatars. An unsupported imported ID falls back to on-foot while keeping
    /// trainer identity; arbitrary corrupt native graphics are not modeled.
    pub(super) fn restore_saved_player_graphics(&mut self, graphics: u8) {
        let db = firered_data::object_graphics::ObjectGraphics::shared();
        let female = ["OBJ_EVENT_GFX_GREEN_NORMAL", "OBJ_EVENT_GFX_GREEN_BIKE", "OBJ_EVENT_GFX_GREEN_SURF"]
            .iter().any(|name| db.num(name) == Some(graphics));
        let male = ["OBJ_EVENT_GFX_RED_NORMAL", "OBJ_EVENT_GFX_RED_BIKE", "OBJ_EVENT_GFX_RED_SURF"]
            .iter().any(|name| db.num(name) == Some(graphics));
        if female || male { self.player_female = female; }
        self.bike_riding = db.num(if self.player_female { "OBJ_EVENT_GFX_GREEN_BIKE" } else { "OBJ_EVENT_GFX_RED_BIKE" }) == Some(graphics);
        self.surfing = db.num(if self.player_female { "OBJ_EVENT_GFX_GREEN_SURF" } else { "OBJ_EVENT_GFX_RED_SURF" }) == Some(graphics);
        self.player_riding = self.surfing;
        self.player_vs_seeker_graphics = None;
        self.player_fishing_graphics = None;
        self.player_fishing_offset = (0, 0);
        self.surf_blob = None;
    }
    /// ReturnToField's player-avatar transition owns the freshly created
    /// Sprite. ObjectEventTurn uses movementDirection (honoring facing lock),
    /// then StartSpriteAnim + SeekSpriteAnim(0) install the image immediately.
    /// This must also run when the restored graphics ID equals constructor 0.
    pub(super) fn recreate_player_sprite_on_return(&mut self) {
        self.player_inanimate = false;
        self.player_animation = Default::default();
        self.player_animation_graphics = self.player_graphics_id();
        self.player_animation_advanced = false;
        self.player_animation_pause_before_freeze = None;
        self.player_animation_error = None;
        self.actor.set_facing(self.actor.movement_direction());
        self.player_animation.start(self.player_animation_direction());
        let tables = firered_data::object_animation::ObjectAnimations::shared();
        self.player_animation_error = tables.program(
            tables.table_for_graphics(self.player_animation_graphics, &self.vars), self.player_animation.number)
            .and_then(|program| self.player_animation.seek(program, 0, false)).err();
        if self.surfing {
            self.surf_blob = Some(SurfBlob { tile: self.actor.tile(), t: 0 });
        }
    }
    pub(super) fn reset_player_animation(&mut self) {
        self.player_animation=Default::default();
        if !self.player_inanimate {self.player_animation.start(self.player_animation_direction());}
        self.player_animation_graphics=self.player_graphics_id();
        self.player_animation_advanced=false;
        self.player_animation_pause_before_freeze=None;self.player_animation_error=None;
    }
    pub(super) fn select_player_animation(&mut self,base:u8,alternate:bool) {
        self.unfreeze_object_animation(ObjectSlotOwner::Player);
        let id=self.player_graphics_id();
        if self.player_animation_graphics!=id {self.reset_player_animation();}
        let tables=firered_data::object_animation::ObjectAnimations::shared();
        self.player_animation_error=self.player_animation.set_step(tables,tables.table_for_graphics(id,&self.vars),
            base+self.player_animation_direction(),self.player_inanimate,alternate,false).err();
    }
    pub(super) fn set_player_copyable_movement(&mut self, movement: u8) {
        if let Some(slot)=self.object_slot_for(ObjectSlotOwner::Player) {
            self.object_copyable_movements[slot]=movement;
        }
    }

    /// Read-only component evidence; does not fabricate the remaining flags
    /// required by a complete Quest Log object snapshot.
    pub(crate) fn debug_copyable_movements(&self) -> serde_json::Value {
        use serde_json::json;
        json!({"objects":self.object_slots.iter().enumerate().map(|(slot,owner)| {
            let (map,local_id)=match owner {
                Some(ObjectSlotOwner::Player)=>(Some(self.map.name()),Some(0xffu16)),
                Some(ObjectSlotOwner::Npc(i))=>(Some(self.npcs[*i].object_map.as_str()),Some(self.npcs[*i].local_id_num)),
                Some(ObjectSlotOwner::Camera(i))=>(Some(self.camera_events[*i].map.as_str()),Some(127u16)),
                None=>(None,None),
            };
            json!({"object_slot":slot,"active":self.object_slot_active(*owner),"map":map,
                "local_id":local_id,"copyable_movement":self.object_copyable_movements[slot]})
        }).collect::<Vec<_>>()})
    }

    pub(super) fn coordinates_from_owner(&self,owner:ObjectSlotOwner)->firered_data::object_coordinates::ObjectCoordinates {
        let (initial,current)=match owner {ObjectSlotOwner::Player=>{let p=self.saved_player_position();(p,p)},
            ObjectSlotOwner::Npc(i)=>{let n=&self.npcs[i];(n.home,n.walking_to.unwrap_or_else(||n.tile()))},
            ObjectSlotOwner::Camera(i)=>{let c=&self.camera_events[i];(c.home,c.current)}};
        let previous=self.object_elevation(owner).map_or(current,|e|e.previous_coords);
        firered_data::object_coordinates::ObjectCoordinates::from_port(initial,current,previous)
    }
    pub(super) fn restore_object_coordinates(&mut self,saved:Option<[firered_data::object_coordinates::ObjectCoordinates;16]>) {
        if let Some(bank)=saved {
            self.object_coordinates=bank;
            // Return-to-field creates sprites at native currentCoords, not at
            // a stale logical/fractional position from the compatibility save.
            for slot in 0..16 {if let Some(owner)=self.object_slots[slot].filter(|o|self.object_slot_active(Some(*o))) {
                let c=bank[slot];let initial=firered_data::object_coordinates::ObjectCoordinates::port(c.initial);
                let current=firered_data::object_coordinates::ObjectCoordinates::port(c.current);
                let previous=firered_data::object_coordinates::ObjectCoordinates::port(c.previous);
                let elevation=match owner {
                    ObjectSlotOwner::Player=>{
                        // Restoring physical coordinates must not replace the
                        // saved movementDirection consumed by ObjectEventTurn.
                        let movement=self.actor.movement_direction();
                        self.actor.place(current.0,current.1,self.actor.facing());
                        self.actor.set_movement_direction(movement);
                        self.player_elevation.as_mut()
                    },
                    ObjectSlotOwner::Npc(i)=>{let n=&mut self.npcs[i];n.home=initial;n.px=(current.0*MT) as f32;n.py=(current.1*MT) as f32;n.elevation.as_mut()},
                    ObjectSlotOwner::Camera(i)=>{let c=&mut self.camera_events[i];c.home=initial;c.current=current;c.position=((current.0*MT) as f32,(current.1*MT) as f32);c.elevation.as_mut()},
                };
                if let Some(e)=elevation {e.previous_coords=previous;}
                self.init_fixed_object_sprite_priority(slot);
            }}
            self.sync_camera_event_view();
        }
        else {
            self.object_coordinates=[Default::default();16];
            for slot in 0..16 {if let Some(owner)=self.object_slots[slot].filter(|o|self.object_slot_active(Some(*o))) {
                self.object_coordinates[slot]=self.coordinates_from_owner(owner);
            }}
        }
    }
    pub(super) fn reposition_object_coordinates(&mut self,owner:ObjectSlotOwner,p:(i32,i32)) {
        if let Some(slot)=self.object_slot_for(owner) {
            self.object_coordinates[slot].reposition_port(p);
            self.object_ground[slot].reset_sprite();self.object_ground_spawn_pending[slot]=true;
        }
    }
    pub(crate) fn debug_object_coordinates(&self)->serde_json::Value {
        use serde_json::json;
        json!({"objects":self.object_slots.iter().enumerate().map(|(slot,owner)| {
            let c=self.object_coordinates[slot];json!({"object_slot":slot,"active":self.object_slot_active(*owner),"native":c,
                "port":{"initial":firered_data::object_coordinates::ObjectCoordinates::port(c.initial),
                    "current":firered_data::object_coordinates::ObjectCoordinates::port(c.current),
                    "previous":firered_data::object_coordinates::ObjectCoordinates::port(c.previous)}})
        }).collect::<Vec<_>>()})
    }
    #[inline]
    pub(super) fn object_ground_coords_slot(
        &self,
        slot: usize,
        _owner: ObjectSlotOwner,
    ) -> ((i32, i32), (i32, i32)) {
        if let Some(coords) = self.object_movement_coords[slot] {
            return coords;
        }
        let c = self.object_coordinates[slot];
        (
            firered_data::object_coordinates::ObjectCoordinates::port(c.current),
            firered_data::object_coordinates::ObjectCoordinates::port(c.previous),
        )
    }

    pub(super) fn object_ground_coords(&self, owner:ObjectSlotOwner) -> ((i32,i32),(i32,i32)) {
        let Some(slot)=self.object_slot_for(owner) else {let p=self.saved_player_position();return (p,p);};
        self.object_ground_coords_slot(slot, owner)
    }
    pub(super) fn run_object_ground_pass(&mut self, owner:ObjectSlotOwner, phase:firered_data::object_ground::Phase,
        current:(i32,i32),previous:(i32,i32)) -> Option<firered_data::object_ground::GroundPass> {
        let slot=self.object_slot_for(owner)?;
        if !self.object_ground[slot].will_pass(phase) { return None; }
        let cur=virtual_grid_behavior(&self.map,&self.events,&self.registry,current.0,current.1) as u8;
        let prev=virtual_grid_behavior(&self.map,&self.events,&self.registry,previous.0,previous.1) as u8;
        let pass=self.object_ground[slot].pass(phase,cur,prev,0);
        if pass.is_some() {
            // The physical coordinate bank supplies native ground callbacks,
            // including a saved previous cell after Sprite recreation.
            let current_tile=virtual_grid_elevation(&self.map,&self.events,&self.registry,current.0,current.1);
            let previous_tile=virtual_grid_elevation(&self.map,&self.events,&self.registry,previous.0,previous.1);
            let elevation=match owner {ObjectSlotOwner::Player=>self.player_elevation.as_mut(),
                ObjectSlotOwner::Npc(i)=>self.npcs[i].elevation.as_mut(),
                ObjectSlotOwner::Camera(i)=>self.camera_events[i].elevation.as_mut()};
            if let Some(e)=elevation {e.previous_coords=previous;e.update(current_tile,previous_tile);}
            self.mirror_object_ground_behavior(owner);self.refresh_object_priority_after_ground(owner);
            self.update_ground_sprites(owner,slot,phase,current,previous,prev);
            // UpdateObjectEventElevationAndPriority owns this Sprite field.
            // FireRed IsLongGrass always returns FALSE, so the subsequent
            // long-grass helper never selects tables 4/5 for a ground pass.
            if let Some(e)=self.object_elevation(owner).filter(|e|!e.fixed_priority) {
                self.object_subsprite_tables[slot]=firered_data::object_subsprites::ObjectSubsprites::elevation_table(e.previous);
            }
        }
        pass
    }
    /// Compatibility snapshots mirror the slot bank; only a triggered native
    /// ground pass samples metatile behaviors from the grid.
    pub(super) fn mirror_object_ground_behavior(&mut self, owner:ObjectSlotOwner) {
        let Some(slot)=self.object_slot_for(owner) else {return;};
        let ground=self.object_ground[slot];
        let elevation=match owner {ObjectSlotOwner::Player=>self.player_elevation.as_mut(),
            ObjectSlotOwner::Npc(i)=>self.npcs[i].elevation.as_mut(),
            ObjectSlotOwner::Camera(i)=>self.camera_events[i].elevation.as_mut()};
        if let Some(e)=elevation {e.update_behaviors(u16::from(ground.current_behavior),u16::from(ground.previous_behavior));}
    }
    pub(super) fn restore_object_ground(&mut self, saved:Option<[firered_data::object_ground::GroundState;16]>) {
        self.object_ground=saved.unwrap_or_default();
        for slot in 0..16 {
            let Some(owner)=self.object_slots[slot].filter(|o|self.object_slot_active(Some(*o))) else {continue;};
            if saved.is_none() {
                if let Some(b)=self.object_elevation(owner).and_then(|e|e.behaviors) {
                    self.object_ground[slot].current_behavior=b.current;
                    self.object_ground[slot].previous_behavior=b.previous;
                }
            }
            self.mirror_object_ground_behavior(owner);
        }
    }
    pub(super) fn set_object_sprite_anim_paused(&mut self, owner:ObjectSlotOwner, paused:bool) {
        match owner {ObjectSlotOwner::Player=>self.player_animation.paused=paused,
            ObjectSlotOwner::Npc(i)=>self.npcs[i].animation.paused=paused,
            ObjectSlotOwner::Camera(i)=>self.camera_events[i].animation.paused=paused}
    }
    pub(super) fn begin_object_animation_callback(&mut self, owner:ObjectSlotOwner) {
        let Some(slot)=self.object_slot_for(owner) else {return;};
        if self.object_animation_callback_started[slot] || !self.object_slot_active(Some(owner)) || self.object_sprite_id(owner).is_none() {return;}
        self.object_animation_callback_started[slot]=true;
        let mut paused=self.object_animation_pause(owner).anim;
        self.object_animation_control[slot].begin_callback(&mut paused);
        self.set_object_sprite_anim_paused(owner,paused);
    }
    pub(super) fn finish_object_animation_callback(&mut self, owner:ObjectSlotOwner) {
        let Some(slot)=self.object_slot_for(owner) else {return;};
        let mut paused=self.object_animation_pause(owner).anim;
        self.object_animation_control[slot].finish_callback(&mut paused);
        self.set_object_sprite_anim_paused(owner,paused);
    }
    pub(super) fn end_forced_movement(&mut self) {
        if self.player_forced_movement_active {
            self.player_forced_movement_active=false;
            self.player_facing_locked=false;self.actor.set_facing_locked(false);
            // ForcedMovement_None calls SetObjectEventDirection with the
            // current facing, restoring the independent movement direction.
            self.actor.set_movement_direction(self.actor.facing());
            if let Some(slot)=self.object_slot_for(ObjectSlotOwner::Player) {self.object_animation_control[slot].enable=true;}
        }
    }
    pub(crate) fn debug_object_animation_control(&self)->serde_json::Value {
        use serde_json::json;
        json!({"objects":self.object_slots.iter().enumerate().map(|(slot,owner)|json!({
            "object_slot":slot,"active":self.object_slot_active(*owner),"control":self.object_animation_control[slot],
            "sprite_paused":owner.filter(|o|self.object_slot_active(Some(*o))).map(|o|self.object_animation_pause(o).anim)
        })).collect::<Vec<_>>(),"forced_movement_active":self.player_forced_movement_active})
    }
    pub(super) fn ensure_object_ground_spawn(&mut self, owner:ObjectSlotOwner) {
        let Some(slot)=self.object_slot_for(owner) else {return;};
        if !self.object_ground_spawn_pending[slot] || self.object_sprite_id(owner).is_none() {return;}
        self.object_ground_spawn_pending[slot]=false;
        let (current,previous)=self.object_ground_coords(owner);
        self.run_object_ground_pass(owner,firered_data::object_ground::Phase::Spawn,current,previous);
    }
    pub(super) fn begin_object_ground_step(&mut self, owner:ObjectSlotOwner, current:(i32,i32),previous:(i32,i32),jump:bool) {
        self.ensure_object_ground_spawn(owner);
        let Some(slot)=self.object_slot_for(owner) else {return;};
        self.object_coordinates[slot].set_port_pair(current,previous);
        self.object_ground[slot].request_begin(jump);
        self.run_object_ground_pass(owner,firered_data::object_ground::Phase::Begin,current,previous);
    }
    pub(super) fn finish_object_ground_step(&mut self, owner:ObjectSlotOwner,current:(i32,i32),_previous:(i32,i32),jump:bool) {
        let Some(slot)=self.object_slot_for(owner) else {return;};
        // Actual movement completion calls ShiftStillObjectEventCoords before
        // the ground callback; a saved pending stop alone does not shift.
        self.object_coordinates[slot].reposition_port(current);
        self.object_ground[slot].request_finish(jump);
        self.process_object_ground_stop(owner,current,current);
    }
    pub(super) fn process_object_ground_stop(&mut self, owner:ObjectSlotOwner,current:(i32,i32),previous:(i32,i32)) {
        if let Some(pass)=self.run_object_ground_pass(owner,firered_data::object_ground::Phase::Finish,current,previous) {
            if pass.landed_jump {
                if let Some(slot)=self.object_slot_for(owner) {self.object_ground_jump_finished[slot]=true;}
                self.emit_jump_landing(owner,current);
            }
        }
    }
    pub(crate) fn debug_object_ground(&self) -> serde_json::Value {
        use serde_json::json;
        json!({"objects":self.object_slots.iter().enumerate().map(|(slot,owner)|json!({
            "object_slot":slot,"active":self.object_slot_active(*owner),"ground":self.object_ground[slot],
            "spawn_pending":self.object_ground_spawn_pending[slot],"subsprite_table":self.object_subsprite_tables[slot],"subsprite_mode":self.object_subsprite_modes[slot]})).collect::<Vec<_>>()})
    }

    pub(super) fn object_visibility_bounds(&self, owner:ObjectSlotOwner) -> firered_data::object_visibility::SpriteBounds {
        let cam_off = (
            -(firered_data::platform::round_f32_i32(self.camera.position.x)) as i16,
            (-(firered_data::platform::round_f32_i32(self.camera.position.y))
                - i32::from(self.fall_camera_pan)) as i16,
        );
        self.object_visibility_bounds_fast(owner, cam_off, self.map.name() == "SSAnne_Exterior")
    }

    fn object_visibility_bounds_fast(
        &self,
        owner: ObjectSlotOwner,
        cam_off: (i16, i16),
        is_ss_anne: bool,
    ) -> firered_data::object_visibility::SpriteBounds {
        use firered_data::object_graphics::ObjectGraphics;
        let graphics = ObjectGraphics::shared();
        let (px, py) = match owner {
            ObjectSlotOwner::Npc(i) if self.npcs[i].walking_to.is_none() => {
                // Stationary NPCs sit on exact integer pixel coordinates `(tx * 16, ty * 16)`.
                let n = &self.npcs[i];
                (n.px as i32, n.py as i32)
            }
            ObjectSlotOwner::Player if !self.actor.is_moving() => {
                (self.actor.px() as i32, self.actor.py() as i32 + i32::from(self.player_sprite_y_offset))
            }
            _ => {
                let (x, y) = self.object_pixel_position(owner);
                (
                    x,
                    y + if matches!(owner, ObjectSlotOwner::Player) {
                        i32::from(self.player_sprite_y_offset)
                    } else {
                        0
                    },
                )
            }
        };
        let (dimensions, offset, local) = match owner {
            ObjectSlotOwner::Player => (
                graphics.dimensions(self.player_graphics_id(), &self.vars),
                (
                    0,
                    (self.player_jump_z
                        + if self.player_riding {
                            self.surf_blob_bob()
                        } else {
                            0
                        }) as i16,
                ),
                255,
            ),
            ObjectSlotOwner::Npc(i) => {
                let n = &self.npcs[i];
                let dimensions = (!cfg!(target_os = "none"))
                    .then(|| self.custom_npc_sheet(n))
                    .flatten()
                    .map(|sheet| {
                        let (w, h) = sheet.frame_size();
                        (w as u16, h as u16)
                    })
                    .or_else(|| n.graphics_id.map(|id| graphics.dimensions(id, &self.vars)))
                    .unwrap_or_else(|| {
                        self.sprites
                            .iter()
                            .find(|(name, _)| *name == n.sprite_name)
                            .map(|(_, sheet)| {
                                let (w, h) = sheet.frame_size();
                                (w as u16, h as u16)
                            })
                            .unwrap_or((16, 16))
                    });
                (dimensions, (n.sprite_x2, n.jump_z as i16), n.local_id_num)
            }
            ObjectSlotOwner::Camera(i) => {
                static CAM_GFX: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
                let gid = *CAM_GFX.get_or_init(|| graphics.num("OBJ_EVENT_GFX_YOUNGSTER").unwrap());
                (
                    graphics.dimensions(gid, &self.vars),
                    (0, self.camera_events[i].sprite_y2),
                    127,
                )
            }
        };
        let (w, h) = dimensions;
        firered_data::object_visibility::SpriteBounds {
            position: ((px + 8) as i16, (py + 16 - i32::from(h) / 2) as i16),
            offset,
            corner: (-(w as i16 / 2) as i8, -(h as i16 / 2) as i8),
            camera_offset: Some(cam_off),
            dimensions,
            ss_anne_departure: is_ss_anne && local == 1,
        }
    }

    pub(super) fn legacy_object_invisible(&self,owner:ObjectSlotOwner)->bool {
        match owner {ObjectSlotOwner::Player=>self.player_script_hidden,
            ObjectSlotOwner::Npc(i)=>self.npcs[i].hidden || self.npcs[i].sprite_invisible,
            ObjectSlotOwner::Camera(_)=>true}
    }
    pub(super) fn restore_object_invisible(&mut self,saved:Option<[bool;16]>) {
        self.object_invisible=saved.unwrap_or_else(||std::array::from_fn(|slot| {
            self.object_slots[slot].filter(|o|self.object_slot_active(Some(*o))).is_some_and(|o|self.legacy_object_invisible(o))
        }));
        // SpawnObjectEventOnReturnToField creates fresh Sprite bytes. Only the
        // actual callback derives Sprite.invisible from the retained object.
        self.object_sprite_invisible=[false;16];
        if let Some(slot)=self.object_slot_for(ObjectSlotOwner::Player) {self.player_script_hidden=self.object_invisible[slot];}
    }
    pub(super) fn set_object_invisible(&mut self,owner:ObjectSlotOwner,invisible:bool) {
        if let Some(slot)=self.object_slot_for(owner) {self.object_invisible[slot]=invisible;}
        match owner {ObjectSlotOwner::Player=>self.player_script_hidden=invisible,
            ObjectSlotOwner::Npc(i)=>{self.npcs[i].hidden=false;},ObjectSlotOwner::Camera(_)=>{}}
    }
    pub(super) fn update_object_visibility(&mut self, owner:ObjectSlotOwner) {
        let Some(slot)=self.object_slot_for(owner) else {return;};
        let cam_off = (
            -(firered_data::platform::round_f32_i32(self.camera.position.x)) as i16,
            (-(firered_data::platform::round_f32_i32(self.camera.position.y))
                - i32::from(self.fall_camera_pan)) as i16,
        );
        self.update_object_visibility_slot(
            slot,
            owner,
            cam_off,
            self.map.name() == "SSAnne_Exterior",
        );
    }

    pub(super) fn update_object_visibility_slot(
        &mut self,
        slot: usize,
        owner: ObjectSlotOwner,
        cam_off: (i16, i16),
        is_ss_anne: bool,
    ) {
        let has_sprite = self.object_sprite_ids[slot].is_some_and(|id| {
            self.field_sprite_slots
                .get(usize::from(id))
                .is_some_and(|s| *s == Some(FieldSpriteOwner::Object(slot)))
        });
        if !self.object_slot_active(Some(owner)) || !has_sprite {
            return;
        }
        let offscreen = self
            .object_visibility_bounds_fast(owner, cam_off, is_ss_anne)
            .offscreen();
        self.object_offscreen[slot] = offscreen;
        self.object_sprite_offscreen[slot] = offscreen;
        self.object_sprite_invisible[slot] = self.object_invisible[slot] || offscreen;
        if let ObjectSlotOwner::Npc(i) = owner {
            self.npcs[i].sprite_invisible = self.object_sprite_invisible[slot];
        }
        self.object_visibility_callbacks[slot] = true;
    }

    pub(crate) fn debug_object_visibility(&self) -> serde_json::Value {
        use serde_json::json;
        json!({"objects":self.object_slots.iter().enumerate().map(|(slot,owner)| {
            let active=self.object_slot_active(*owner);
            let (map,local)=match owner {Some(ObjectSlotOwner::Player)=>(Some(self.map.name()),Some(255u16)),
                Some(ObjectSlotOwner::Npc(i))=>(Some(self.npcs[*i].object_map.as_str()),Some(self.npcs[*i].local_id_num)),
                Some(ObjectSlotOwner::Camera(i))=>(Some(self.camera_events[*i].map.as_str()),Some(127u16)),None=>(None,None)};
            let bounds=owner.filter(|_|active).map(|o|self.object_visibility_bounds(o));
            json!({"object_slot":slot,"active":active,"map":map,"local_id":local,
                   "offscreen":self.object_offscreen[slot],"sprite_offscreen":self.object_sprite_offscreen[slot],
                   "invisible":self.object_invisible[slot],"sprite_invisible":self.object_sprite_invisible[slot],
                   "origin":bounds.map(|b|b.origin()),"dimensions":bounds.map(|b|b.dimensions)})
        }).collect::<Vec<_>>()})
    }

    /// Read-only landing component and live effects, without advancing callbacks.
    pub(crate) fn debug_jump_landing_state(&self) -> serde_json::Value {
        use serde_json::json;
        json!({"objects": self.object_slots.iter().enumerate().map(|(slot, owner)| {
            json!({"object_slot":slot,"active":self.object_slot_active(*owner),
                   "disabled":self.object_jump_landing_disabled[slot]})
        }).collect::<Vec<_>>(), "impacts":self.dust.iter().map(|d| {
            json!({"kind":format!("{:?}",d.impact),"sprite_id":d.sprite_id,
                   "tile":[d.tx,d.ty],"elevation":d.elevation,"priority":d.priority,
                   "frame":d.frame,"command":d.animation.command(),"ended":d.animation.ended()})
        }).collect::<Vec<_>>()})
    }

    /// Only the actual pause/freeze component, not a complete native snapshot.
    pub(crate) fn debug_object_animation_pauses(&self) -> serde_json::Value {
        use serde_json::json;
        json!({"objects":self.object_slots.iter().enumerate().map(|(slot,owner)| {
            let active=self.object_slot_active(*owner);
            let (map,local_id)=match owner {
                Some(ObjectSlotOwner::Player)=>(Some(self.map.name()),Some(255u16)),
                Some(ObjectSlotOwner::Npc(i))=>(Some(self.npcs[*i].object_map.as_str()),Some(self.npcs[*i].local_id_num)),
                Some(ObjectSlotOwner::Camera(i))=>(Some(self.camera_events[*i].map.as_str()),Some(127u16)),
                None=>(None,None),
            };
            json!({"object_slot":slot,"active":active,"map":map,"local_id":local_id,
                "frozen":owner.map(|who|self.object_frozen(who)),
                "sprite_pause":owner.filter(|_|active).map(|who|self.object_animation_pause(who)),
                "backup":self.object_animation_pause_backups[slot]})
        }).collect::<Vec<_>>()})
    }

    pub(super) fn face_player_animation(&mut self) {self.select_player_animation(4,false);self.player_animation.paused=true;}
    pub(super) fn record_quest_log_player_action(&mut self, movement: u8) {
        let locked = self.field_controls_locked();
        if let Some(actions) = self.quest_log_recording.as_mut().and_then(|r|r.actions_mut()) {
            actions.record_player_step(movement,locked);
        }
    }
    /// Successful ProcessPlayerFieldInput causes, not a raw pad snapshot.
    /// QL_RecordFieldInput itself masks START/SELECT out of the stored byte.
    pub(super) fn record_quest_log_field_trigger(&mut self, cause: u8, direction: Option<Direction>, locks_field: bool) {
        let locked = self.field_controls_locked() || locks_field;
        let direction = direction.map_or(0,|d|Self::saved_direction(d)+1);
        if let Some(actions) = self.quest_log_recording.as_mut().and_then(|r|r.actions_mut()) {
            actions.record_input(u32::from(cause) | (u32::from(direction)<<16),locked);
        }
    }
    pub(super) fn walk_player_animation(&mut self,speed:firered_data::movement::Speed,run:bool) {
        use firered_data::movement::Speed;
        let base=if run {20} else {match speed {Speed::Fast|Speed::Fast2=>8,Speed::Faster=>12,Speed::Fastest=>16,_=>4}};
        self.select_player_animation(base,true);self.player_animation.paused=false;
    }
    pub(super) fn advance_player_animation(&mut self) {
        self.begin_object_animation_callback(ObjectSlotOwner::Player);
        self.finish_object_animation_callback(ObjectSlotOwner::Player);
        if self.player_animation_graphics!=self.player_graphics_id() {self.reset_player_animation();}
        // MovementType_Player has no ordinary face AI: the input dispatcher
        // or a held action selects animations. A script lock preserves Start phase.
        let tables=firered_data::object_animation::ObjectAnimations::shared();
        if let Err(error)=tables.program_for_graphics(self.player_animation_graphics,&self.vars,self.player_animation.number)
            .and_then(|program|self.player_animation.advance(program,false)) {self.player_animation_error=Some(error);}
        self.player_animation_advanced=true;
    }
    pub(super) fn set_player_facing(&mut self, facing: Direction) {
        self.actor.set_facing(facing);
    }

    /// DisableAnimation sets the bit; RestoreAnimation reads graphicsInfo.
    /// This is independent of sprite animPaused and ObjectEvent.disableAnim.
    pub(super) fn set_object_inanimate(&mut self, owner: ObjectSlotOwner, disable: bool) {
        match owner {
            ObjectSlotOwner::Player => self.player_inanimate = disable,
            ObjectSlotOwner::Npc(i) => {
                let default = self.npcs[i].graphics_id.is_some_and(|id|
                    firered_data::object_graphics::ObjectGraphics::shared().inanimate(id, &self.vars));
                self.npcs[i].inanimate = disable || default;
            }
            ObjectSlotOwner::Camera(i) => self.camera_events[i].inanimate = disable,
        }
    }

    pub(super) fn set_object_facing_locked(&mut self, owner: ObjectSlotOwner, locked: bool) {
        match owner {
            ObjectSlotOwner::Player => { self.player_facing_locked = locked; self.actor.set_facing_locked(locked); },
            ObjectSlotOwner::Npc(i) => self.npcs[i].facing_locked = locked,
            ObjectSlotOwner::Camera(i) => self.camera_events[i].facing_locked = locked,
        }
    }

    pub(super) fn set_camera_event_facing(&mut self, i: usize, facing: Direction) {
        if let Some(c) = self.camera_events.get_mut(i).filter(|c| c.active && !c.facing_locked) { c.facing = facing; }
        self.sync_camera_event_view();
    }

    pub(super) fn camera_event_tile(&self, i: usize) -> (i32, i32) {
        // ShiftObjectEventCoords updates currentCoords when the held walk is
        // issued, before any sprite interpolation. This also remains valid
        // while update temporarily takes movement tasks out of the game.
        self.camera_events[i].current
    }

    pub(super) fn deactivate_camera_event(&mut self, i: usize) {
        if let Some(slot) = self.object_slot_for(ObjectSlotOwner::Camera(i)) {
            self.quest_log_object_components[slot] = self.quest_log_object_component(slot);
        }
        self.camera_events[i].active = false;
        if let Some(slot) = self.object_slot_for(ObjectSlotOwner::Camera(i)) { self.release_object_sprite(slot); }
        if self.camera_event == Some(i) { self.camera_event = None; }
        self.sync_camera_event_view();
    }

    pub(super) fn cull_camera_events(&mut self, player: (i32, i32)) {
        for i in 0..self.camera_events.len() {
            if self.camera_events[i].active
                && !Self::object_in_camera_view(player, self.camera_event_tile(i), self.camera_events[i].home) {
                self.deactivate_camera_event(i);
            }
        }
    }

    pub(super) fn reset_camera_events(&mut self) {
        self.camera_events.clear();
        self.camera_event = None;
        self.camera_locked = false;
        self.sync_camera_event_view();
    }

    pub(super) fn movement_object_owner(&self, map: &str, local_id: u16) -> Option<ObjectSlotOwner> {
        match local_id as u8 {
            255 => Some(ObjectSlotOwner::Player),
            127 => self.camera_on_map(map).map(ObjectSlotOwner::Camera),
            id => self.npcs.iter().position(|n| n.active && n.object_map == map
                && n.local_id_num == u16::from(id)).map(ObjectSlotOwner::Npc),
        }
    }

    pub(super) fn object_movement_task(&self, map: &str, local_id: u16) -> Option<usize> {
        let owner = self.movement_object_owner(map, local_id)?;
        let slot = self.object_slot_for(owner);
        self.movements.iter().position(|t|
            slot.is_some_and(|slot| t.object_slot.is_some_and(|binding| binding.0 == slot))
                || match owner {
                    ObjectSlotOwner::Player => t.target.is_none() && !t.camera,
                    ObjectSlotOwner::Camera(i) => t.camera && t.camera_event == Some(i),
                    ObjectSlotOwner::Npc(i) => t.target == Some(i) && !t.camera,
                })
    }

    pub(super) fn object_movement_pending(&self, map: &str, local_id: u16) -> bool {
        let slot=self.movement_object_owner(map,local_id).and_then(|owner|self.object_slot_for(owner));
        if let Some(finished)=self.native_movement_registered_finished(slot) {return !finished;}
        // Hand-written, unregistered engine sequences remain an explicit legacy
        // caller. Native WaitForMovementFinish never uses this fallback.
        self.object_movement_task(map,local_id).is_some()
    }

    /// An object handle as the commands spell it: a localId, a script label, or
    /// `VAR_LAST_TALKED` (the object the script was started from). The last one
    /// answers with the object's own localId number — the ROM's
    /// `gSpecialVar_LastTalked = gObjectEvents[…] .localId` — which is unique
    /// per map; only an object the port made without a template (none today)
    /// falls back to its script label.
    pub(super) fn script_handle(&self, token: &str, owner: Option<usize>) -> String {
        if token == "VAR_LAST_TALKED" {
            // ScrCmd_removeobject reads VarGet even in an ownerless immediate
            // OnResume context. The selected local ID survives the battle;
            // object-script ownership is only a fallback for legacy fixtures.
            if let Some(local_id) = self.local_id_number(token) {
                return local_id.to_string();
            }
            return owner
                .and_then(|i| self.npcs.get(i))
                .map(|n| {
                    if n.local_id_num != 0 {
                        n.local_id_num.to_string()
                    } else {
                        n.script.clone()
                    }
                })
                .or_else(|| self.last_talked_object.clone())
                .unwrap_or_default();
        }
        // A `LOCALID_*`, or a var/number holding one: the ROM's
        // `GetObjectEventIdByLocalIdAndMap` matches the *number* against the
        // current map's own object events (M719), so the tab's own three balls
        // can be told apart at run time (`setvar VAR_TEMP_4,
        // LOCALID_CHARMANDER_BALL` … `removeobject VAR_TEMP_4`).
        if let Some(name) = self.local_id_name(token) {
            return name;
        }
        token.to_string()
    }

    /// The local-id *number* a token stands for: a `LOCALID_*` name, a bare
    /// number, or a `VAR_*` holding one. `None` for anything else (and for the
    /// value 0, which is `LOCALID_NONE` — the ROM's "no object").
    pub(super) fn local_id_number(&self, token: &str) -> Option<u16> {
        // Authored names are map-local and need not exist in the ROM header.
        if let Some(npc) = self.npcs.iter().find(|n| n.object_map==self.map.name() && n.local_id.as_deref() == Some(token)) {
            return (npc.local_id_num != 0).then_some(npc.local_id_num);
        }
        if let Some(n) = firered_data::local_ids::number_of(token) {
            return (n != 0).then_some(n);
        }
        if token.chars().all(|c| c.is_ascii_digit()) && !token.is_empty() {
            return token.parse::<u16>().ok().filter(|n| *n != 0);
        }
        if token.starts_with("VAR_") {
            return Some(self.vars.get(token)).filter(|n| *n != 0);
        }
        None
    }

    /// The current map's `local_id` name for a token that names a number.
    pub(super) fn local_id_name(&self, token: &str) -> Option<String> {
        let want = self.local_id_number(token)?;
        self.npcs
            .iter()
            .find(|n|n.object_map==self.map.name() && n.local_id_num==want)
            .and_then(|n|n.local_id.clone())
    }

    pub(super) fn object_slot_active(&self, owner: Option<ObjectSlotOwner>) -> bool {
        match owner {
            Some(ObjectSlotOwner::Player) => true,
            Some(ObjectSlotOwner::Npc(i)) => self.npcs.get(i).is_some_and(|n| n.active),
            Some(ObjectSlotOwner::Camera(i)) => self.camera_events.get(i).is_some_and(|c| c.active),
            None => false,
        }
    }

    /// GetObjectEventIdByPosition scans active physical slots in order. An
    /// object's currentCoords changes at step admission, before its Sprite has
    /// reached that tile. Previous coordinates reserve collision, not dialogue.
    pub(super) fn object_slot_at(&self, position: (i32, i32), elevation: u8) -> Option<usize> {
        self.object_slots.iter().enumerate().find_map(|(slot, owner)| {
            let owner = (*owner)?;
            if !self.object_slot_active(Some(owner))
                || firered_data::object_coordinates::ObjectCoordinates::port(
                    self.object_coordinates[slot].current) != position
            {
                return None;
            }
            let current = self.object_elevation(owner).map_or(0, |state| state.current);
            // ObjectEventDoesElevationMatch: only zero is a wildcard. Tile
            // collision's separate elevation-15 exception does not apply.
            (current == 0 || elevation == 0 || current == elevation).then_some(slot)
        })
    }

    pub(super) fn object_collision_samples(&self) -> [Option<ObjectCollisionSample>; 16] {
        std::array::from_fn(|slot| {
            let owner = self.object_slots[slot]?;
            if !self.object_slot_active(Some(owner)) { return None; }
            let (current, elevation) = match owner {
                ObjectSlotOwner::Player => (self.saved_player_position(), self.player_elevation.as_ref()),
                ObjectSlotOwner::Npc(i) => {
                    let n = &self.npcs[i];
                    (n.walking_to.unwrap_or_else(|| n.tile()), n.elevation.as_ref())
                }
                ObjectSlotOwner::Camera(i) =>
                    (self.camera_event_tile(i), self.camera_events[i].elevation.as_ref()),
            };
            let (current, previous) = self.object_movement_coords[slot]
                .unwrap_or((current, elevation.map_or(current, |e| e.previous_coords)));
            Some(ObjectCollisionSample { owner, current, previous,
                elevation: elevation.map(|e| e.current) })
        })
    }

    pub(super) fn first_free_object_slot(&self) -> Option<usize> {
        self.object_slots.iter().position(|owner| !self.object_slot_active(*owner))
    }

    pub(super) fn held_state(&self, owner: ObjectSlotOwner) -> Option<HeldMovement> {
        self.object_slot_for(owner).and_then(|slot| self.object_held[slot])
    }

    // ObjectEventClearHeldMovement resets sprite data[1]/data[2] as well
    // as the held action. Normal RaiseHand callbacks restart after scripts;
    // ordinary freezing does not clear these data slots.
    pub(super) fn clear_object_held_slot(&mut self, slot: usize) {
        self.object_held[slot] = None;
        self.native_held_actions[slot] = None;
        if let Some(ObjectSlotOwner::Npc(i)) = self.object_slots[slot] {
            if let Some(idle) = self.npcs[i].trainer_idle.as_mut() {
                idle.movement_step = 0;
                idle.action_step = 0;
                idle.action = 255;
            }
        }
    }

    pub(super) fn clear_finished_held_owner(&mut self, owner: ObjectSlotOwner) {
        if let Some(slot) = self.object_slot_for(owner) {
            if self.object_slot_active(self.object_slots[slot]) && self.object_held[slot] == Some(HeldMovement::Finished) {
                self.clear_object_held_slot(slot);
            }
        }
    }

    pub(super) fn clear_held_owner(&mut self, owner: ObjectSlotOwner) {
        if let Some(slot) = self.object_slot_for(owner) { self.clear_object_held_slot(slot); }
    }

    pub(super) fn object_frozen(&self, owner: ObjectSlotOwner) -> bool {
        match owner {
            ObjectSlotOwner::Player => self.player_animation_pause_before_freeze.is_some(),
            ObjectSlotOwner::Npc(i) => self.npcs[i].frozen_frame.is_some(),
            ObjectSlotOwner::Camera(i) => self.camera_events[i].animation_pause_before_freeze.is_some(),
        }
    }

    pub(super) fn object_animation_pause(&self, owner: ObjectSlotOwner) -> firered_data::object_events::AnimationPause {
        let anim=match owner { ObjectSlotOwner::Player=>self.player_animation.paused,
            ObjectSlotOwner::Npc(i)=>self.npcs[i].animation.paused,
            ObjectSlotOwner::Camera(i)=>self.camera_events[i].animation.paused };
        let affine=self.object_slot_for(owner).is_some_and(|slot|self.object_affine_paused[slot]);
        firered_data::object_events::AnimationPause {anim,affine}
    }

    pub(super) fn animation_freeze_event(&self, owner: ObjectSlotOwner, slot: usize) -> firered_data::object_events::ObjectEvent {
        use firered_data::object_events::{ObjectEvent,Flag};
        let mut event=ObjectEvent::default();
        event.set_flag(Flag::Active,self.object_slot_active(Some(owner)));
        event.set_flag(Flag::HeldMovementActive,self.object_held[slot].is_some());
        event.set_flag(Flag::Frozen,self.object_frozen(owner));
        event.set_flag(Flag::SpriteAnimPausedBackup,self.object_animation_pause_backups[slot].anim);
        event.set_flag(Flag::SpriteAffineAnimPausedBackup,self.object_animation_pause_backups[slot].affine);
        event
    }

    pub(super) fn freeze_object_animation(&mut self, owner: ObjectSlotOwner) -> bool {
        use firered_data::object_events::{AnimationPause,Flag};
        let Some(slot)=self.object_slot_for(owner) else {return true;};
        if !self.object_slot_active(Some(owner)) {return true;}
        let mut event=self.animation_freeze_event(owner,slot);
        let mut pause=self.object_animation_pause(owner);
        if event.freeze_animation(&mut pause) {return true;}
        let backup=AnimationPause {anim:event.has_flag(Flag::SpriteAnimPausedBackup),
            affine:event.has_flag(Flag::SpriteAffineAnimPausedBackup)};
        self.object_animation_pause_backups[slot]=backup;
        self.object_affine_paused[slot]=pause.affine;
        match owner {
            ObjectSlotOwner::Player=>{self.player_animation_pause_before_freeze=Some(backup.anim);self.player_animation.paused=pause.anim;}
            ObjectSlotOwner::Npc(i)=>{
                let frame=self.npc_frame(&self.npcs[i]);
                let n=&mut self.npcs[i];n.frozen_frame=Some(frame);
                n.animation_pause_before_freeze=Some(backup.anim);n.animation.paused=pause.anim;
            }
            ObjectSlotOwner::Camera(i)=>{let c=&mut self.camera_events[i];
                c.animation_pause_before_freeze=Some(backup.anim);c.animation.paused=pause.anim;}
        }
        false
    }

    pub(super) fn unfreeze_object_animation(&mut self, owner: ObjectSlotOwner) {
        let Some(slot)=self.object_slot_for(owner) else {return;};
        if !self.object_slot_active(Some(owner)) || !self.object_frozen(owner) {return;}
        let mut event=self.animation_freeze_event(owner,slot);
        let mut pause=self.object_animation_pause(owner);
        event.unfreeze_animation(&mut pause);
        self.object_affine_paused[slot]=pause.affine;
        match owner {
            ObjectSlotOwner::Player=>{self.player_animation_pause_before_freeze=None;self.player_animation.paused=pause.anim;}
            ObjectSlotOwner::Npc(i)=>{let n=&mut self.npcs[i];n.frozen_frame=None;
                n.animation_pause_before_freeze=None;n.animation.paused=pause.anim;}
            ObjectSlotOwner::Camera(i)=>{let c=&mut self.camera_events[i];
                c.animation_pause_before_freeze=None;c.animation.paused=pause.anim;}
        }
        // Unfreeze does not erase either ObjectEvent backup bit.
    }

    pub(super) fn freeze_npc(&mut self, i: usize) {
        if self.movements.iter().any(|t| t.target == Some(i)
            && (t.started || !t.scripted)
            && t.object_slot.map_or(true, |(slot,generation,epoch)|
                epoch == self.object_pool_epoch && generation == self.object_slot_generation[slot]
                    && self.object_slots[slot] == Some(ObjectSlotOwner::Npc(i)))) { return; }
        self.freeze_object_animation(ObjectSlotOwner::Npc(i));
    }

    pub(super) fn freeze_camera_event(&mut self, i: usize) {
        self.freeze_object_animation(ObjectSlotOwner::Camera(i));
    }

    pub(super) fn unfreeze_npcs(&mut self) {
        for owner in self.object_slots.into_iter().flatten() {self.unfreeze_object_animation(owner);}
    }

    pub(super) fn begin_object_freeze(&mut self, run: &mut ScriptRun, requested_selected: bool) {
        let selected = requested_selected && self.selected_object_event().is_some();
        self.script_lock = true;
        self.script_lock_all = !requested_selected;
        self.script_lock_owner = if selected {
            match self.selected_object_event() { Some(ObjectSlotOwner::Npc(i)) => Some(i), _ => None }
        } else { None };
        self.native_begin_freeze(selected);
        run.wait = ScriptWait::Freeze { selected, player_stopped: false, selected_stopped: false };
    }

    pub(super) fn select_object_event(&mut self, npc: usize) {
        if let Some(slot) = self.object_slot_for(ObjectSlotOwner::Npc(npc)) {
            if self.object_slot_active(self.object_slots[slot]) { self.selected_object_slot = slot; }
        }
    }

    pub(super) fn selected_object_event(&self) -> Option<ObjectSlotOwner> {
        let owner = self.object_slots[self.selected_object_slot];
        self.object_slot_active(owner).then_some(owner).flatten()
    }

    pub(super) fn face_selected_object(&mut self, direction: Direction) {
        use firered_data::movement::{Dir, Instruction};
        let Some(owner) = self.selected_object_event() else { return; };
        if self.held_state(owner).is_some() { return; }
        let (target, camera) = match owner {
            ObjectSlotOwner::Npc(i) => {
                if self.npcs[i].walking_to.is_some() || (self.npcs[i].walk_in_place && self.npcs[i].cooldown > 0) { return; }
                (Some(i), false)
            }
            ObjectSlotOwner::Player => {
                if self.actor.is_moving() { return; }
                (None, false)
            }
            ObjectSlotOwner::Camera(_) => (None, true),
        };
        let camera_event = match owner { ObjectSlotOwner::Camera(i) => Some(i), _ => None };
        if self.movements.iter().any(|t| (!t.scripted || t.started) && t.object_slot.is_some_and(|(slot, generation, epoch)|
                slot == self.selected_object_slot && generation == self.object_slot_generation[slot]
                    && epoch == self.object_pool_epoch)
            || (t.target == target && t.camera == camera && t.camera_event == camera_event && (!t.scripted || t.started))) { return; }
        let dir = match direction {
            Direction::Down => Dir::Down, Direction::Up => Dir::Up,
            Direction::Left => Dir::Left, Direction::Right => Dir::Right,
        };
        let mut task = MovementTask::new(target, vec![Instruction::Face(dir), Instruction::StepEnd]);
        task.camera = camera;
        task.camera_event = camera_event;
        let slot = self.selected_object_slot;
        task.object_slot = Some((slot, self.object_slot_generation[slot], self.object_pool_epoch));
        self.object_held[slot] = Some(HeldMovement::Running);
        self.unfreeze_object_animation(owner);
        self.movements.push(task);
    }

    /// Held face actions run in the sprite pass even while a field message is
    /// up. Modal UI must not strand them behind the ordinary walking branch.
    pub(super) fn tick_selected_faces(&mut self) {
        use firered_data::movement::Instruction;
        let tasks = std::mem::take(&mut self.movements);
        for mut task in tasks {
            let held_face = !task.scripted && task.object_slot.is_some()
                && matches!(task.seq.as_slice(), [Instruction::Face(_), Instruction::StepEnd]);
            if !held_face || task.tick(self) { self.movements.push(task); }
        }
    }

    pub(super) fn clear_selected_held_movement(&mut self) {
        let Some(owner) = self.selected_object_event() else { return; };
        let slot = self.selected_object_slot;
        let generation = self.object_slot_generation[slot];
        let epoch = self.object_pool_epoch;
        self.clear_object_held_slot(slot);
        self.movements.retain_mut(|task| {
            let matches = if let Some(binding) = task.object_slot {
                binding == (slot, generation, epoch)
            } else {
                match owner {
                    ObjectSlotOwner::Npc(i) => task.target == Some(i) && !task.camera,
                    ObjectSlotOwner::Player => task.target.is_none() && !task.camera,
                    ObjectSlotOwner::Camera(i) => task.camera && task.camera_event == Some(i),
                }
            };
            if !matches { return true; }
            if task.scripted { task.clear_held_action(); true } else { false }
        });
    }

    pub(super) fn object_slot_for(&self, owner: ObjectSlotOwner) -> Option<usize> {
        self.object_slots.iter().position(|slot| *slot == Some(owner))
    }

    pub(super) fn reset_field_sprites(&mut self) {
        self.reset_field_picture_sprites();
        self.fall_arrival=None;self.fall_camera_pan=0;
        self.teleport_task=None;
        self.rope_task=None;self.rope_item_pending=false;self.rope_sprite_state=None;
        self.player_sprite_y_offset=0;
        self.teleport_sprite_priority=None;
        self.teleport_weather_palette_state=0;
        self.object_animation_callback_started=[false;16];
        self.clear_grass_rustles();
        self.dust.clear();
        self.field_shadows.clear();
        self.ground_sprites = Default::default();
        self.ss_anne_sprites.clear();
        self.object_has_shadow = [false; 16];
        self.object_movement_coords = [None; 16];
        self.field_grass_callbacks = [false; 64];
        self.field_shadow_callbacks = [false; 64];
        self.field_dust_callbacks = [false; 64];
        self.field_sprite_slots = [None; 64];
        self.object_sprite_ids = [None; 16];
        self.object_subsprite_tables = [0;16];
        self.object_subsprite_modes = [0;16];
        self.object_affine_paused = [false;16];
        self.object_sprite_offscreen = [false;16];
        self.object_sprite_invisible = [false;16];
        self.object_invisible_type_started = [false;16];
        self.object_visibility_callbacks = [false;16];
        for slot in 0..16 {if self.object_slot_active(self.object_slots[slot]) {
            self.object_ground[slot].reset_sprite();self.object_ground_spawn_pending[slot]=true;
        }}
        self.fixed_sprite_priorities = [None;16];
        self.object_priority_ground_pending = [false;16];
        self.camera_helper_sprite = None;
        self.camera_followed_sprite = None;
        self.warp_arrow_sprite = None;
    }

    pub(super) fn release_object_sprite(&mut self, slot: usize) {
        self.object_subsprite_tables[slot]=0;self.object_subsprite_modes[slot]=0;
        self.fixed_sprite_priorities[slot] = None;
        self.object_priority_ground_pending[slot] = false;
        if let Some(id) = self.object_sprite_ids[slot].take() {
            if self.field_sprite_slots[usize::from(id)] == Some(FieldSpriteOwner::Object(slot)) {
                self.field_sprite_slots[usize::from(id)] = None;
            }
        }
        // Native helper's data[0] is a sprite ID; destroying its target does
        // not clear that reference. Reusing the sprite slot changes its target.
    }

    pub(super) fn reap_inactive_field_sprites(&mut self) {
        for slot in 0..16 {
            if !self.object_slot_active(self.object_slots[slot]) { self.release_object_sprite(slot); }
        }
    }

    pub(super) fn allocate_field_sprite(&mut self, owner: FieldSpriteOwner, from_end: bool) -> Option<u8> {
        self.reap_inactive_field_sprites();
        let id = if from_end { self.field_sprite_slots.iter().rposition(Option::is_none) }
            else { self.field_sprite_slots.iter().position(Option::is_none) }?;
        self.field_sprite_slots[id] = Some(owner);
        // A slot at/before the native array cursor cannot execute again this
        // pass, even if it was empty when visited. Preserve that in fallback.
        if self.field_callback_cursor.is_some_and(|cursor| id <= usize::from(cursor)) {
            match owner {
                FieldSpriteOwner::TallGrass => self.field_grass_callbacks[id] = true,
                FieldSpriteOwner::Dust => self.field_dust_callbacks[id] = true,
                FieldSpriteOwner::Shadow => self.field_shadow_callbacks[id] = true,
                FieldSpriteOwner::Ground => self.ground_sprites.mark(id as u8),
                _ => {},
            }
        }
        Some(id as u8)
    }

    pub(super) fn init_object_subsprite_state(&mut self,slot:usize) {
        if self.object_sprite_ids[slot].is_none(){return;}
        let Some(owner)=self.object_slots[slot] else{return;};
        let id=match owner {ObjectSlotOwner::Player=>self.player_graphics_id(),
            ObjectSlotOwner::Npc(i)=>self.npcs[i].graphics_id.unwrap_or(16),ObjectSlotOwner::Camera(_)=>18};
        self.object_subsprite_tables[slot]=0;
        self.object_subsprite_modes[slot]=u8::from(firered_data::object_subsprites::ObjectSubsprites::shared().has_tables(id,&self.vars));
    }
    pub(super) fn object_subsprite_mode(&self,owner:ObjectSlotOwner)->u8 {
        self.object_slot_for(owner).map_or(0,|slot|self.object_subsprite_modes[slot])
    }
    pub(super) fn set_object_subsprite_mode(&mut self,owner:ObjectSlotOwner,mode:u8) {
        if let Some(slot)=self.object_slot_for(owner){self.object_subsprite_modes[slot]=mode&3;}
    }

    pub(super) fn object_sprite_id(&self, owner: ObjectSlotOwner) -> Option<u8> {
        let slot = self.object_slot_for(owner)?;
        if !self.object_slot_active(Some(owner)) { return None; }
        self.object_sprite_ids[slot].filter(|&id|
            self.field_sprite_slots[usize::from(id)] == Some(FieldSpriteOwner::Object(slot)))
    }

    pub(super) fn init_field_camera_helper(&mut self) {
        if self.camera_helper_sprite.is_none() {
            self.teachy_camera.reset_ground();
            self.teachy_camera.new_helper();
            self.camera_helper_sprite = self.allocate_field_sprite(FieldSpriteOwner::CameraHelper, false);
        }
        self.camera_followed_sprite = self.object_sprite_id(ObjectSlotOwner::Player);
    }

    /// Return-to-field recreates sprites in physical ObjectEvent order,
    /// including cameras in low slot holes, before creating the helper.
    pub(super) fn rebuild_field_sprites(&mut self) {
        self.reset_field_sprites();
        self.recreate_field_object_sprites();
        self.init_field_camera_helper();
    }

    pub(super) fn recreate_field_object_sprites(&mut self) {
        for slot in 0..16 {
            if !self.object_slot_active(self.object_slots[slot]) { continue; }
            // Every ObjectEvent/Sprite reset below belongs to the original
            // CreateSprite success branch. Failure retains the previous ID,
            // partial pixels, animation and held executor unchanged.
            let Some(sprite_id) = self.allocate_field_sprite(FieldSpriteOwner::Object(slot), false) else { continue; };
            // SpawnObjectEventOnReturnToField creates zeroed Sprite data and
            // ResetObjectEventFldEffData clears single/held movement. The
            // new picture starts at the retained logical current coordinate.
            if let Some(ObjectSlotOwner::Npc(i)) = self.object_slots[slot] {
                let at = firered_data::object_coordinates::ObjectCoordinates::port(self.object_coordinates[slot].current);
                let n = &mut self.npcs[i];
                n.px = (at.0 * MT) as f32;
                n.py = (at.1 * MT) as f32;
                n.walking_to = None;
                n.slow_walk_elapsed = None;
                n.wander_needs_dock = false;
                n.walk_in_place = false;
                n.script_step = false;
                n.jump_z = 0;
                n.cooldown = 0;
                n.first_dock_pending = true;
                n.reset_animation();
            }
            self.object_sprite_ids[slot] = Some(sprite_id);
            self.init_object_subsprite_state(slot);
            self.init_fixed_object_sprite_priority(slot);
            if self.object_slots[slot] == Some(ObjectSlotOwner::Player) {
                self.recreate_player_sprite_on_return();
                self.warp_arrow_sprite = self.allocate_field_sprite(FieldSpriteOwner::WarpArrow, true);
            }
            // The native reset runs only after CreateSprite succeeds. Clear
            // the actual raw action/executor as well as its active flags.
            self.clear_object_held_slot(slot);
        }
    }

    pub(super) fn set_object_slot(&mut self, slot: usize, owner: ObjectSlotOwner) -> bool {
        self.release_object_sprite(slot);
        self.object_has_shadow[slot] = false;
        self.object_movement_coords[slot] = None;
        self.object_slots[slot] = Some(owner);
        self.native_held_actions[slot] = None;
        self.native_inactive_object_frozen[slot] = false;
        self.object_coordinates[slot]=self.coordinates_from_owner(owner);
        self.object_held[slot] = None;
        self.object_copyable_movements[slot] = 0;
        self.object_animation_pause_backups[slot]=Default::default();
        self.object_affine_paused[slot]=false;
        self.object_jump_landing_disabled[slot]=false;
        self.object_offscreen[slot]=false;
        self.object_invisible[slot]=self.legacy_object_invisible(owner);
        self.object_sprite_invisible[slot]=self.object_invisible[slot];
        self.object_invisible_type_started[slot]=false;
        self.object_ground[slot]=Default::default();
        self.object_animation_control[slot]=Default::default();self.object_animation_callback_started[slot]=false;self.object_ground[slot].reset_sprite();
        self.object_ground_spawn_pending[slot]=true;self.object_ground_jump_finished[slot]=false;
        self.object_sprite_offscreen[slot]=false;
        self.object_visibility_callbacks[slot]=false;
        self.object_slot_generation[slot] = self.object_slot_generation[slot].wrapping_add(1);
        self.object_sprite_ids[slot] = self.allocate_field_sprite(FieldSpriteOwner::Object(slot), false);
        self.init_object_subsprite_state(slot);
        self.init_fixed_object_sprite_priority(slot);
        self.quest_log_object_components[slot] = self.quest_log_object_component(slot);
        if owner == ObjectSlotOwner::Player && self.warp_arrow_sprite.is_none() {
            self.warp_arrow_sprite = self.allocate_field_sprite(FieldSpriteOwner::WarpArrow, true);
        }
        if self.object_sprite_ids[slot].is_some() { return true; }
        match owner {
            ObjectSlotOwner::Npc(i) => { self.npcs[i].active = false; self.npcs[i].hidden = true; }
            ObjectSlotOwner::Camera(i) => self.deactivate_camera_event(i),
            ObjectSlotOwner::Player => self.note_script_gap("player_sprite_pool_full"),
        }
        false
    }

    pub(super) fn reset_object_slots(&mut self, camera_view: bool) {
        self.movements.clear(); // ResumeMap resets tasks before reinitialising events.
        *self.native_held_actions = std::array::from_fn(|_|None);
        self.native_inactive_object_frozen = [false;16];
        #[cfg(test)] { self.script_movement_slots = [None; 16]; }
        self.object_pool_epoch = self.object_pool_epoch.wrapping_add(1);
        self.object_slots = [None; 16];
        *self.quest_log_object_components = [Some(Default::default());16];
        self.object_copyable_movements = [0;16];
        self.object_animation_pause_backups = [Default::default();16];
        self.object_jump_landing_disabled = [false;16];
        self.object_offscreen = [false;16];
        self.object_invisible = [false;16];
        self.object_ground = [Default::default();16];
        self.object_coordinates=[Default::default();16];
        self.object_animation_control=[Default::default();16];
        self.object_animation_callback_started=[false;16];
        self.player_forced_movement_active=false;
        self.object_ground_spawn_pending = [false;16];
        self.object_ground_jump_finished = [false;16];
        self.reset_field_sprites();
        self.object_held = [None; 16];
        self.set_object_slot(0, ObjectSlotOwner::Player);
        for i in 0..self.npcs.len() {
            if !self.npcs[i].active { continue; }
            if camera_view && !Self::object_in_camera_view(self.object_view_center(), self.npcs[i].tile(), self.npcs[i].home) {
                self.deactivate_object(i);
                continue;
            }
            if let Some(slot) = self.first_free_object_slot() {
                self.set_object_slot(slot, ObjectSlotOwner::Npc(i));
            } else { self.deactivate_object(i); }
        }
        if camera_view { self.cull_camera_events(self.object_view_center()); }
        for i in 0..self.camera_events.len() {
            if !self.camera_events[i].active { continue; }
            if let Some(slot) = self.first_free_object_slot() {
                self.set_object_slot(slot, ObjectSlotOwner::Camera(i));
            } else { self.deactivate_camera_event(i); }
        }
        self.init_field_camera_helper();
    }

    /// GetAvailableObjectEventId scans all active identities, then chooses
    /// the first inactive slot. Inactive templates outside the pool remain
    /// handles; an old occupied slot is not moved to follow its template.
    pub(super) fn spawn_runtime_npc(&mut self, npc: Npc) -> Option<usize> {
        if self.npcs.iter().any(|n| n.active && n.object_map == npc.object_map
            && n.local_id_num == npc.local_id_num) { return None; }
        let slot = self.first_free_object_slot()?;
        let index = self.npcs.iter().enumerate().find(|(i, n)| !n.active
            && n.object_map == npc.object_map && n.local_id_num == npc.local_id_num
            && (self.object_slot_for(ObjectSlotOwner::Npc(*i)).is_none()
                || self.object_slots[slot] == Some(ObjectSlotOwner::Npc(*i))))
            .map(|(i, _)| i);
        let i = if let Some(i) = index { self.npcs[i] = npc; i }
            else { let i = self.npcs.len(); self.npcs.push(npc); i };
        if self.set_object_slot(slot, ObjectSlotOwner::Npc(i)) { Some(i) } else { None }
    }

    pub(super) fn keep_inactive_template_handle(&mut self, mut npc: Npc) {
        if self.npcs.iter().any(|n| n.object_map == npc.object_map && n.local_id_num == npc.local_id_num) { return; }
        npc.active = false; npc.hidden = true;
        self.npcs.push(npc);
    }

    /// `ScrCmd_addobject` (src/scrcmd.c:1056-1062): `TrySpawnObjectEvent` — the
    /// object comes out at its template tile **regardless of its flag** (the
    /// command never looks at one). The port builds every template that a
    /// script can bring in at map load (hidden), so this is the reveal half.
    ///
    /// The object event is *created* here, so it comes up with
    /// `triggerGroundEffectsOnMove` set and rustles tall grass on its first
    /// update, the way the map-load half does (`TrySpawnObjectEventTemplate`
    /// :1359 → `DoGroundEffects_OnSpawn` :8721-8735; M1001). A `set_visible`
    /// from an `applymovement` is *not* a creation — that object already ran its
    /// ground effects — so it does not come through here.
    pub(super) fn add_object(&mut self, handle: &str) {
        if let Some(i) = self.scene_object(handle) {
            if self.npcs[i].active { return; }
            let local_id = self.npcs[i].local_id_num;
            let mut state = self.spawn_state(self.actor.tile(), false);
            // addobject ignores the hide flag and recreates from the saved
            // template, not the old inactive instance's coordinates/action.
            state.picked = &[];
            state.boulders = &[];
            let (sprites, candidates, _) = Self::spawn_npcs(self.map.name(), &self.events, &state, self.studio.npc_assets.as_deref());
            let Some(mut npc) = candidates.into_iter().find(|n| n.local_id_num == local_id) else { return; };
            npc.active = true;
            npc.hidden = false;
            let Some(i) = self.spawn_runtime_npc(npc) else { return; };
            for sheet in sprites {
                if !self.sprites.iter().any(|s| s.0 == sheet.0) { self.sprites.push(sheet); }
            }
            let tile = self.npcs[i].tile();
            self.spawn_grass_rustle(tile.0, tile.1, tile, RustleOwner::Npc(i), true);
        }
    }

    /// RemoveObjectEvent destroys the sprite and marks its slot inactive; it
    /// does not compact the other instances or retarget their task handles.
    pub(super) fn deactivate_object(&mut self, i: usize) {
        if let Some(slot) = self.object_slot_for(ObjectSlotOwner::Npc(i)) {
            self.quest_log_object_components[slot] = self.quest_log_object_component(slot);
        }
        if let Some(slot) = self.object_slot_for(ObjectSlotOwner::Npc(i)) { self.release_object_sprite(slot); }
        if let Some(n) = self.npcs.get_mut(i) {
            n.active = false;
            // The current renderer uses hidden for absent placeholders too.
            n.hidden = true;
        }
    }

    /// `ScrCmd_removeobject` → `RemoveObjectEventByLocalIdAndMap`
    /// (src/event_object_movement.c:1518-1526): off the field **and its own
    /// object flag up** — the flag is the half that survives a map reload.
    pub(super) fn remove_object(&mut self, handle: &str) {
        if let Some(i) = self.scene_object(handle) {
            if !self.npcs[i].active { return; }
            let flag = self.npcs[i].object_flag.clone();
            self.deactivate_object(i);
            if let Some(flag) = flag {
                self.set_flag(&flag);
            }
        }
    }

    /// `ScrCmd_hideobjectat` (src/scrcmd.c:1112-1120) →
    /// `SetObjectInvisibility(localId, mapNum, mapGroup, TRUE)`: the object at
    /// that local id goes off the field **without** raising its flag, so the
    /// next map load brings it back (that is what tells it apart from
    /// `removeobject`).
    ///
    /// Every use in the corpus names the map the game is on
    /// (`hideobjectat LOCALID_PLAYER, 0`, data/scripts/cable_club.inc) and
    /// targets the **player** object, which in this port is `self.actor` and
    /// not an object event at all — so nothing matches and nothing hides (the
    /// link-room scenes that use it are unreachable here anyway: they sit
    /// behind `IsWirelessAdapterConnected`). The object half is wired for
    /// real, so a `hideobjectat LOCALID_X, <this map>` moves that NPC off the
    /// field.
    pub(super) fn hide_object_at(&mut self, id_token: &str, _map_token: &str) {
        if id_token == "LOCALID_PLAYER" {
            self.player_script_hidden = true;
            return;
        }
        let handle = self.script_handle(id_token, None);
        if let Some(i) = self.live_scene_object(&handle) {
            self.npcs[i].hidden = true;
        }
    }

    /// SetCurrentMapLayout uses the native one-based table index, not a
    /// map-specific list of metatile differences.
    pub(super) fn apply_map_layout_index(&mut self, token: &str) {
        let id = firered_data::map_layouts::id_of(token).unwrap_or_else(|| {
            let numeric = token.strip_prefix("0x").and_then(|s| u16::from_str_radix(s, 16).ok())
                .or_else(|| token.parse::<u16>().ok());
            match numeric {
                Some(n) if n >= 0x4000 => self.vars.get_code(n),
                Some(n) => n,
                None => self.token_value(token),
            }
        });
        if !self.map.apply_layout(id) {
            self.note_script_gap(&format!("map_layout_{id}"));
        }
    }

    /// Raise the object flag of the template whose script is `label` on this
    /// map — what the ROM's scenes do with a bare `setflag` when the object is
    /// a plain map template (a legendary, a story NPC).
    pub(super) fn hide_object_with_script(&mut self, label: &str) {
        let flag = self
            .events
            .objects
            .iter()
            .find(|o| o.script == label)
            .and_then(|o| o.flag.clone());
        if let Some(flag) = flag {
            self.set_flag(&flag);
        }
    }

    /// `TrySpawnObjectEvents` (src/event_object_movement.c:1792-1813): a camera
    /// update spawns every template inside the view whose flag is clear — the
    /// other half of the map-load spawn, and the half `removeobject` leans on
    /// being there. The lab's `…_ChooseStarterScene` is the pair in the wild:
    /// `removeobject LOCALID_OAKS_LAB_PROF_OAK` takes Oak off the field *and*
    /// raises his `FLAG_HIDE_OAK_IN_HIS_LAB`, and the `clearflag` two
    /// statements later hands him back — the ROM has him standing at (6,3) by
    /// the time the ball's confirm box is up (M859; the port used to lose him
    /// for the rest of the scene, which is 194 px of the starter scene's
    /// frame). The port runs the rule where the flag falls rather than on the
    /// next step: what comes back is a fresh template object with no scene
    /// state of its own, and the ROM's own camera update is anyway a step away
    /// in every scene that clears such a flag mid-scene.
    pub(super) fn respawn_objects(&mut self) {
        self.respawn_objects_for_camera(true);
    }

    pub(super) fn respawn_objects_for_camera(&mut self, cull: bool) {
        let player = self.object_view_center();
        let state = self.spawn_state(self.actor.tile(), false);
        let (sprites, npcs, parked) = Self::spawn_npcs_inner(
            self.map.name(),
            &self.events,
            &state,
            self.studio.npc_assets.as_deref(),
            Some(&self.npcs),
        );
        for flag in parked {
            self.set_flag(&flag);
        }
        for sheet in sprites {
            if !self.sprites.iter().any(|s| s.0 == sheet.0) { self.sprites.push(sheet); }
        }
        for mut npc in npcs {
            if !npc.active || !Self::object_in_camera_view(player, npc.tile(), npc.home) { continue; }
            if self.npcs.iter().any(|n| n.active && n.object_map == npc.object_map
                && n.local_id_num == npc.local_id_num) { continue; }
            let tile = npc.tile();
            let Some(i) = self.spawn_runtime_npc(npc) else { continue; };
            self.spawn_grass_rustle(tile.0, tile.1, tile, RustleOwner::Npc(i), true);
        }
        for n in &mut self.npcs {
            if cull && n.active && !Self::object_in_camera_view(player, n.tile(), n.home) {
                n.active = false;
                n.hidden = true;
            }
        }
        if cull { self.cull_camera_events(player); }
        self.reap_inactive_field_sprites();
    }

    pub(super) fn object_in_camera_view(player: (i32, i32), current: (i32, i32), initial: (i32, i32)) -> bool {
        let inside = |(x, y)| x >= player.0 - 9 && x <= player.0 + 10
            && y >= player.1 - 7 && y <= player.1 + 9;
        inside(current) || inside(initial)
    }

}
