use super::*;

impl FireRedGame {
    /// Strength boulders (PUSHABLE_BOULDER): FRLG moves the boulder exactly
    /// one tile per push (StartStrengthAnim applies a single walk step to
    /// both sprites) when the tile beyond is free — or an MB_FALL_WARP hole,
    /// into which the boulder drops: it leaves this floor (its own HIDE flag
    /// marker) and reveals the flagged boulder on the floor below (the
    /// trainer_type reveal flag, HandleBoulderFallThroughHole +
    /// GetBoulderRevealFlagByLocalIdAndMap).
    ///
    /// The gate is the ROM's own flag, not the party list (M809):
    /// `TryPushBoulder` (src/field_player_avatar.c:623-626) returns at once
    /// unless `FLAG_SYS_USE_STRENGTH` is up, and that flag is what using
    /// STRENGTH sets — from the party menu (`EventScript_FldEffStrength`) or by
    /// talking to a boulder (`EventScript_StrengthBoulder`) — until the map
    /// change clears it (`ClearTempFieldEventData`, src/event_data.c:55).
    /// Answers whether the push scene started: the ROM's
    /// `COLLISION_PUSHED_BOULDER` (`TryPushBoulder` deciding inside
    /// `CheckForObjectEventCollision`, src/field_player_avatar.c:568-586),
    /// one of the kinds `PlayerNotOnBikeMoving` keeps out of the collide
    /// call (:495-505) — so a started push is neither cued nor posed as a
    /// wall bump, while a boulder that cannot move is a plain one.
    pub(super) fn try_push_boulder(&mut self, dir: Direction) -> bool {
        if self.flags.get("FLAG_SYS_USE_STRENGTH") != Some(true) {
            return false;
        }
        let (px, py) = self.actor.tile();
        let (dx, dy) = match dir {
            Direction::Down => (0, 1),
            Direction::Up => (0, -1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        };
        let (fx, fy) = (px + dx, py + dy);
        // Native GetObjectEventIdByXY and object collision inspect active
        // events only; removed or camera-culled templates keep their coords.
        let Some(i) = self
            .npcs
            .iter()
            .position(|n| n.active && n.sprite_name == "pushable_boulder" && n.tile() == (fx, fy))
        else {
            return false;
        };
        let (nx, ny) = (fx + dx, fy + dy);
        let w = self.map.map_width() as i32;
        let h = self.map.map_height() as i32;
        if nx < 0 || ny < 0 || nx >= w || ny >= h {
            return false;
        }
        let beh = self.map.behavior_at(nx, ny);
        let passable = beh == MB_FALL_WARP
            || (!self.map.is_blocked(nx, ny)
                && !self.npcs.iter().any(|n| n.active && n.tile() == (nx, ny))
                && (nx, ny) != (px, py));
        if !passable {
            return false;
        }
        // StartStrengthAnim runs in CB1: its immediate Task_BumpBoulder
        // call executes only DoBoulderInit (locks/preventStep). DoBoulderDust
        // belongs to the later priority255 RunTasks pass, before sprites.
        self.boulder_push = Some(BoulderPush {
            npc: i, map: self.map.name().to_string(), fx, fy, nx, ny,
            direction: dir, #[cfg(test)] started: false,
        });
        let object=self.object_slot_for(ObjectSlotOwner::Npc(i)).expect("live strength event slot");
        self.native_begin_boulder_task(object,dir);
        self.bump_frames = 0;
        true
    }

    /// Strength's input/collision primitive, run at the ordinary CB1 input
    /// boundary. The rest of the player actor still has its existing later
    /// phase; it must not start a second Strength task there.
    pub(super) fn try_strength_field_input(&mut self, input: &InputState) {
        // Existing non-field callbacks and modal field tasks own their pads.
        if self.flags.get("FLAG_SYS_USE_STRENGTH") != Some(true)
            || self.field_controls_locked() || self.quest_log_state() == 2
            || self.menu.is_some() || self.dialogue.is_some() || self.script_overlay.is_some()
            || self.new_game.is_some() || self.intro.is_some() || self.new_game_arrival.is_some()
            || self.egg_hatch.is_some() || self.evolution_scene.is_some()
            || self.battle_evolution_return.is_some() || self.battle_move_learning
            || self.battle_learn_hm_retry || !self.pending_learns.is_empty()
            || self.battle.is_some() || self.double_battle.is_some() || self.diploma.is_some()
            || self.warp_anim.is_some() || self.sight_anim.is_some()
            || self.whiteout_blackout.is_some() || self.whiteout_text.is_some()
            || self.whiteout_recovery_fade.is_some() || self.pending_cb2_whiteout
            || self.pending_encounter.is_some() || self.encounter_intro.is_some() || self.trainer_intro.is_some()
            || self.shop.is_some() || self.pc_menu.is_some() || self.berry_rankings
            || self.fishing.is_some() || self.mail_view.is_some() || self.pouch.is_some()
            || self.prize_menu.as_ref().is_some_and(|p| p.stage == CounterStage::Choose)
            || self.coin_counter.as_ref().is_some_and(|p| p.stage == CounterStage::Choose)
            || self.thirsty_girl.as_ref().is_some_and(|p| p.stage == CounterStage::Choose)
            || self.vending.as_ref().is_some_and(|p| p.stage == CounterStage::Choose)
            || self.elevator_menu.is_some() || self.name_entry.is_some() || self.save_dialog.is_some()
            || self.teleport_task.is_some() || self.rope_task.is_some() || self.rope_item_pending
        { return; }
        // ProcessPlayerFieldInput precedes player_step: interactions/menus and
        // a trainer's sight own the callback instead of collision movement.
        if [GbButton::A, GbButton::Start, GbButton::Select].into_iter()
            .any(|b| input.is_just_pressed(b)) || self.check_sight_trainer().is_some()
        { return; }
        let pad = Self::held_direction(input);
        // Both ordinary movement and Strength use one copy of the bike
        // handler's direction/turn/slope dispatch, including downhill DIR_NONE.
        let bike_dispatch = self.bike_riding.then(||
            self.bike_input_dispatch(pad, input.is_held(GbButton::B), self.on_cycling_slope()));
        let dir = if let Some(dispatch) = bike_dispatch {
            if dispatch.turning { return; }
            if dispatch.roll { Some(Direction::Down) } else { pad }
        } else { pad };
        let Some(dir) = dir else { return; };
        // The same pad-live/turn/bump primitives are used by the later
        // ordinary player dispatcher; only MOVING can reach collision here.
        if !self.field_pad_live(self.bump_locks_input(pad)) || self.turn_beat > 0
            || (!self.bike_riding && self.pad_wants_turn(dir)) { return; }
        let (x, y) = self.actor.tile();
        let (dx, dy) = direction_delta(dir);
        let collision = Collide {
            registry: &self.registry, map: &self.map, events: &self.events, npcs: &self.npcs,
            from: (x, y), elevation: self.player_elevation.as_ref().map(|e| e.current),
            objects: Some(self.object_collision_samples()),
        }.collision_at(x + i32::from(dx), y + i32::from(dy));
        // Native CheckForPlayerAvatarCollision checks terrain/elevation before
        // object collision. An adjacent boulder on another level cannot push.
        if self.pending_on_frame_map_script().is_some() || self.ledge_hop_landing((x, y), dir).is_some() {
            return;
        }
        if collision == FieldCollision::Object && self.try_push_boulder(dir) {
            // CheckMovementInputNotOnBike selects MOVING before collision;
            // DoBoulderFinish does not reset it to NOT_MOVING.
            self.walk_moving = true;
            if let Some(dispatch) = bike_dispatch {
                self.bike_state = dispatch.state;
                self.slope_roll = dispatch.roll;
            }
        }
    }

    /// Shared ordinary player dispatcher gates, including bike collisions.
    pub(super) fn field_pad_live(&self, bump_locks: bool) -> bool {
        self.ledge_hop.is_none() && self.stop_surf.is_none()
            && self.player_script_dir.is_none() && !self.has_active_movements()
            && !self.field_controls_locked() && self.player_in_place.is_none()
            && self.current_push.is_none() && !self.actor.is_moving() && !bump_locks
    }

    pub(super) fn pad_wants_turn(&self, dir: Direction) -> bool {
        dir != self.actor.movement_direction() && !self.walk_moving
    }

    pub(super) fn bump_locks_input(&self, pad: Option<Direction>) -> bool {
        let cancelled = !self.bike_riding && pad.is_some_and(|d| d != self.actor.movement_direction());
        !cancelled && self.bump_frames > 0 && self.bump_frames < self.bump_cycle()
    }

    pub(super) fn on_cycling_slope(&self) -> bool {
        let (x, y) = self.actor.tile();
        self.bike_riding && matches!(self.map.behavior_at(x, y),
            MB_CYCLING_ROAD_PULL_DOWN | MB_CYCLING_ROAD_PULL_DOWN_GRASS)
    }

    // One existing bike dispatcher, projected without mutating state so CB1
    // collision admission and the later ordinary step cannot disagree. Its
    // retained legacy turn clock is not a full native held-action migration.
    pub(super) fn bike_input_dispatch(&self, held: Option<Direction>, b_held: bool, on_slope: bool) -> BikeInputDispatch {
        let mut state = self.bike_state;
        let mut dispatch = BikeInputDispatch { state, face: None, roll: false, climb: false, turning: false };
        let turn = held.is_some_and(|d| d != self.actor.movement_direction());
        if let BikeState::Turning(left) = state {
            dispatch.turning = left > 1;
            state = if dispatch.turning { BikeState::Turning(left - 1) } else { BikeState::Normal };
        }
        if !dispatch.turning {
            if state == BikeState::Slope && on_slope && turn {
                dispatch.face = held;
                state = BikeState::Turning(2);
                dispatch.turning = true;
            } else if state == BikeState::Slope && on_slope {
                if matches!(held, None | Some(Direction::Down)) { dispatch.roll = true; }
                else { dispatch.climb = true; }
            } else if !on_slope {
                state = BikeState::Normal;
                if turn {
                    dispatch.face = held;
                    state = BikeState::Turning(2);
                    dispatch.turning = true;
                }
            } else if !turn && (!b_held || held.is_some()) {
                state = BikeState::Slope;
                if matches!(held, None | Some(Direction::Down)) { dispatch.roll = true; }
                else { dispatch.climb = true; }
            }
        }
        dispatch.state = state;
        dispatch
    }

    /// The migrated Task_BumpBoulder leaf: runs after ScriptContext and Wing8,
    /// before AnimateSprites. Finish observes the preceding sprite callback.


    /// `MetatileBehavior_IsTallGrass` (src/metatile_behavior.c:432-438): the
    /// stepping-into-grass question the ground effects ask, which also accepts
    /// the grass tuft on the Cycling Road's downhill slope.
    pub(super) fn is_tall_grass_behavior(behavior: u16) -> bool {
        behavior == firered_data::battle_bg::behavior::TALL_GRASS
            || behavior == MB_CYCLING_ROAD_PULL_DOWN_GRASS
    }

    pub(super) fn shadow_owner_identity(&self, owner: ObjectSlotOwner) -> (String, u16) {
        match owner {
            ObjectSlotOwner::Player => ("MAP_NONE".into(), 255),
            ObjectSlotOwner::Npc(i) => (self.npcs[i].object_map.clone(), self.npcs[i].local_id_num),
            ObjectSlotOwner::Camera(i) => (self.camera_events[i].map.clone(), 127),
        }
    }

    pub(super) fn shadow_graphics_info(&self, owner: ObjectSlotOwner) -> firered_data::field_shadows::ShadowInfo {
        let graphics = firered_data::object_graphics::ObjectGraphics::shared();
        let graphics_id = match owner {
            ObjectSlotOwner::Player => {
                let base = if self.player_female { 7 } else { 0 };
                base + if self.player_riding { 2 } else if self.bike_riding { 1 } else { 0 }
            }
            ObjectSlotOwner::Npc(i) => self.npcs[i].graphics_id.or_else(||
                graphics.num(&format!("OBJ_EVENT_GFX_{}", self.npcs[i].sprite_name.to_uppercase()))).unwrap_or(16),
            ObjectSlotOwner::Camera(_) => 18,
        };
        firered_data::field_shadows::graphics_info(graphics.info_id(graphics_id, &self.vars))
    }

    pub(super) fn shadow_owner_position(&self, owner: ObjectSlotOwner) -> (i32, i32) {
        let (x, y) = match owner {
            ObjectSlotOwner::Player => (self.actor.px(), self.actor.py()),
            ObjectSlotOwner::Npc(i) => (self.npcs[i].px, self.npcs[i].py),
            ObjectSlotOwner::Camera(i) => self.camera_events[i].position,
        };
        (
            firered_data::platform::round_f32_i32(x) + 8,
            firered_data::platform::round_f32_i32(y) + 16 - i32::from(self.shadow_graphics_info(owner).height / 2),
        )
    }

    pub(super) fn start_shadow(&mut self, owner: ObjectSlotOwner, from: (i32, i32), dir: Direction, distance: i32) {
        let Some(slot) = self.object_slot_for(owner) else { return; };
        let (dx, dy) = direction_delta(dir);
        self.ensure_object_ground_spawn(owner);
        self.object_movement_coords[slot] = Some(((from.0 + i32::from(dx) * i32::from(distance != 0),
            from.1 + i32::from(dy) * i32::from(distance != 0)), from));
        if let Some((current, previous)) = self.object_movement_coords[slot] {
            match owner {
                ObjectSlotOwner::Npc(i) => self.npcs[i].update_ground_elevation(&self.map, &self.events, &self.registry, current, Some(previous)),
                ObjectSlotOwner::Camera(i) => {
                    self.camera_events[i].current = current;
                    self.camera_events[i].update_ground_elevation(&self.map, &self.events, &self.registry, Some(previous));
                }
                ObjectSlotOwner::Player => self.update_player_ground_elevation(current, Some(previous)),
            }
            self.begin_object_ground_step(owner,current,previous,true);
            self.refresh_object_priority_after_ground(owner);
        }
        if self.object_has_shadow[slot] { return; }
        self.object_has_shadow[slot] = true; // Native flag stays set even if allocation fails.
        let info = self.shadow_graphics_info(owner);
        let Some(sprite_id) = self.allocate_field_sprite(FieldSpriteOwner::Shadow, true) else { return; };
        let (map, local_id) = self.shadow_owner_identity(owner);
        let (dx, dy) = direction_delta(dir);
        self.field_shadows.push(FieldShadow {
            sprite_id, map, local_id, info,
            priority: 2,
            before_objects: None,
            // Native CreateSpriteAtEnd initializes x/y to zero; an effect
            // allocated behind the current callback cursor waits a frame.
            position: (0, 0),
            current: (from.0 + i32::from(dx) * i32::from(distance != 0), from.1 + i32::from(dy) * i32::from(distance != 0)),
            previous: from,
        });
    }

    pub(super) fn shift_shadow_halfway(&mut self, owner: ObjectSlotOwner, dir: Direction) {
        if let Some(slot) = self.object_slot_for(owner) {
            if let Some((current, previous)) = &mut self.object_movement_coords[slot] {
                *previous = *current;
                let (dx, dy) = direction_delta(dir);
                current.0 += i32::from(dx);
                current.1 += i32::from(dy);
            }
        }
        if let Some(slot) = self.object_slot_for(owner) {
            if let Some((current, previous)) = self.object_movement_coords[slot] {
                match owner {
                    ObjectSlotOwner::Npc(i) => self.npcs[i].update_ground_elevation(&self.map, &self.events, &self.registry, current, Some(previous)),
                    ObjectSlotOwner::Camera(i) => {
                        self.camera_events[i].current = current;
                        self.camera_events[i].update_ground_elevation(&self.map, &self.events, &self.registry, Some(previous));
                    }
                    ObjectSlotOwner::Player => self.update_player_ground_elevation(current, Some(previous)),
                }
                self.begin_object_ground_step(owner,current,previous,true);
                self.refresh_object_priority_after_ground(owner);
            }
        }
        let identity = self.shadow_owner_identity(owner);
        let (dx, dy) = direction_delta(dir);
        for shadow in &mut self.field_shadows {
            if (shadow.map.as_str(), shadow.local_id) == (identity.0.as_str(), identity.1) {
                shadow.previous = shadow.current;
                shadow.current.0 += i32::from(dx);
                shadow.current.1 += i32::from(dy);
            }
        }
    }

    pub(super) fn end_shadow(&mut self, owner: ObjectSlotOwner) {
        if let Some(slot) = self.object_slot_for(owner) {
            self.object_has_shadow[slot] = false;
            self.object_movement_coords[slot] = None;
        }
    }

    pub(super) fn field_shadow_sample(&self, shadow: &FieldShadow) -> Option<ShadowCallbackSample> {
        let owner = self.movement_object_owner(&shadow.map, shadow.local_id)?;
        let slot = self.object_slot_for(owner)?;
        Some(ShadowCallbackSample {
            priority: self.object_priority(owner),
            owner_sprite: self.object_sprite_id(owner)?,
            active: self.object_has_shadow[slot],
            blocked: firered_data::field_shadows::suppressed(
                self.map.behavior_at(shadow.current.0, shadow.current.1),
                self.map.behavior_at(shadow.previous.0, shadow.previous.1)),
            position: self.shadow_owner_position(owner),
        })
    }

    pub(super) fn capture_field_shadow_samples(&mut self) {
        self.field_callback_cursor = None;
        if !self.grass_rustles.is_empty() {
            self.field_grass_callbacks = [false; 64];
        }
        if !self.ground_sprites.sprites.is_empty() {
            self.ground_sprites.begin_frame();
        }
        if !self.dust.is_empty() {
            self.field_dust_callbacks = [false; 64];
        }
        if !self.field_shadows.is_empty() {
            self.field_shadow_callbacks = [false; 64];
            for idx in 0..self.field_shadows.len() {
                let sample = self.field_shadow_sample(&self.field_shadows[idx]);
                self.field_shadows[idx].before_objects = sample;
            }
        }
    }

    pub(super) fn tick_field_shadows(&mut self) {
        if self.field_shadows.is_empty() {
            return;
        }
        for mut shadow in std::mem::take(&mut self.field_shadows) {
            if self.field_shadow_callbacks[usize::from(shadow.sprite_id)] {
                shadow.before_objects = None;
                self.field_shadows.push(shadow);
                continue;
            }
            let after = self.field_shadow_sample(&shadow);
            let before = shadow.before_objects.take();
            let owner_sprite = after.or(before).map(|s| s.owner_sprite);
            let sample = if owner_sprite.is_some_and(|id| shadow.sprite_id < id) {
                if before.is_none() && after.is_some() {
                    // Created after the array cursor passed this slot; the
                    // native effect callback doesn't execute until next pass.
                    self.field_shadows.push(shadow);
                    continue;
                }
                before
            } else { after };
            if let Some(sample) = sample.filter(|s| s.active && !s.blocked) {
                shadow.priority = sample.priority;
                shadow.position = (sample.position.0, sample.position.1 + shadow.info.y_offset);
                self.field_shadows.push(shadow);
            } else {
                self.release_field_effect_sprite(shadow.sprite_id, FieldSpriteOwner::Shadow);
            }
        }
    }

    pub(super) fn tick_field_shadow_callback(&mut self, sprite_id: u8) {
        let Some(index) = self.field_shadows.iter().position(|s| s.sprite_id == sprite_id) else { return; };
        let mut shadow = self.field_shadows.remove(index);
        self.field_shadow_callbacks[usize::from(sprite_id)] = true;
        shadow.before_objects = None;
        if let Some(sample) = self.field_shadow_sample(&shadow).filter(|s| s.active && !s.blocked) {
            shadow.priority = sample.priority;
            shadow.position = (sample.position.0, sample.position.1 + shadow.info.y_offset);
            self.field_shadows.push(shadow);
        } else {
            self.release_field_effect_sprite(sprite_id, FieldSpriteOwner::Shadow);
        }
    }

    pub(super) fn tick_movement_with_held_guard(&mut self, task: &mut MovementTask, held: &[ObjectSlotOwner]) -> bool {
        if !task.refresh_object_slot(self) { return false; }
        // Preserve existing ScriptMovement arbitration: an engine held action
        // or an ordinary NPC step blocks issuance of a new script action.
        if task.scripted && !task.started
            && (held.contains(&task.owner())
                || task.target.is_some_and(|i| self.npcs.get(i).is_some_and(|n| n.walking_to.is_some()))) {
            return true;
        }
        if task.scripted && !task.started {
            if let Some((slot,_,_)) = task.object_slot {
                match self.object_held[slot] {
                    Some(HeldMovement::Running) => return true,
                    Some(HeldMovement::Finished) => self.clear_object_held_slot(slot),
                    None => {}
                }
            }
        }
        task.tick(self)
    }

    /// Migrate movement-driven objects, their shadows and dust into an actual
    /// ascending sprite callback pass. Free player/NPC AI and other effects
    /// still run in their existing phases; this is not the complete scheduler.
    pub(super) fn tick_movement_sprite_pass(&mut self, running: Vec<MovementTask>) -> Vec<MovementTask> {
        let mut tasks: Vec<Option<MovementTask>> = running.into_iter().map(Some).collect();
        for task in &mut tasks {
            if task.as_mut().is_some_and(|t| !t.refresh_object_slot(self)) { *task = None; }
        }
        let held: Vec<_> = tasks.iter().flatten().filter(|t| !t.scripted).map(MovementTask::owner).collect();
        let need_owners = !self.grass_rustles.is_empty() || !self.field_shadows.is_empty();
        let mut owners: Vec<(String, u16)> = Vec::new();
        if need_owners {
            owners.extend(tasks.iter().flatten().map(|t| self.shadow_owner_identity(t.owner())));
            for slot in 0..16 {
                if self.native_held_actions[slot].is_some() {
                    if let Some(owner)=self.object_slots[slot] {owners.push(self.shadow_owner_identity(owner));}
                }
            }
        }
        // Inactive events have no sprite callback, but their ScriptMovement
        // driver still consumes finished entries and can issue a held action.
        for task in &mut tasks {
            if let Some(t) = task {
                if self.object_sprite_id(t.owner()).is_none() && !self.tick_movement_with_held_guard(t, &held) {
                    *task = None;
                }
            }
        }
        for sprite_id in 0..64u8 {
            self.field_callback_cursor = Some(sprite_id);
            // Inspect live occupancy, not a precomputed callback list: effects
            // created into later slots execute this pass; reused earlier slots
            // wait until the next pass.
            match self.field_sprite_slots[usize::from(sprite_id)] {
                Some(FieldSpriteOwner::Object(slot)) => {
                    if let Some(owner)=self.object_slots[slot] {self.ensure_object_ground_spawn(owner);self.begin_object_animation_callback(owner);}
                    let native_held_callback=self.native_held_actions[slot].is_some() && self.object_held[slot].is_some();
                    let owns_callback = native_held_callback || tasks.iter().flatten().any(|t| self.object_sprite_id(t.owner()) == Some(sprite_id)
                        && (t.started || !t.scripted || t.target.is_none_or(|i| self.npcs[i].walking_to.is_none())));
                    if self.object_priority_ground_pending[slot] {
                        self.object_priority_ground_pending[slot]=false;
                        if let Some(owner)=self.object_slots[slot] {
                            match owner {
                                ObjectSlotOwner::Player => self.update_player_ground_elevation(self.saved_player_position(),None),
                                ObjectSlotOwner::Npc(i) => {
                                    let current=self.npcs[i].walking_to.unwrap_or_else(||self.npcs[i].tile());
                                    self.npcs[i].update_ground_elevation(&self.map,&self.events,&self.registry,current,None);
                                }
                                ObjectSlotOwner::Camera(i) => self.camera_events[i].update_ground_elevation(&self.map,&self.events,&self.registry,None),
                            }
                        }
                        self.fixed_sprite_priorities[slot]=None;
                    }
                    if let Some(ObjectSlotOwner::Camera(i)) = self.object_slots[slot] {
                        if self.camera_events[i].ground_spawn_pending {
                            self.camera_events[i].update_ground_elevation(&self.map, &self.events, &self.registry, None);
                            self.camera_events[i].ground_spawn_pending = false;
                            self.refresh_object_priority_after_ground(ObjectSlotOwner::Camera(i));
                        }
                    }
                    self.native_tick_held_sprite(slot);
                    for task in &mut tasks {
                        if let Some(t) = task {
                            if self.object_sprite_id(t.owner()) == Some(sprite_id)
                                && !self.tick_movement_with_held_guard(t, &held) {
                                *task = None;
                            }
                        }
                    }
                    if let Some(owner)=self.object_slots[slot] {
                        if owns_callback || matches!(owner,ObjectSlotOwner::Camera(_)) {
                            let (current,previous)=self.object_ground_coords(owner);
                            self.process_object_ground_stop(owner,current,previous);
                            self.finish_object_animation_callback(owner);
                        }
                    }
                    match self.object_slots[slot] {
                        Some(ObjectSlotOwner::Player) => {
                            if owns_callback && !self.player_animation_advanced {self.advance_player_animation();}
                        }
                        Some(ObjectSlotOwner::Npc(i)) => {
                            if owns_callback && !self.npcs[i].animation_advanced { self.advance_npc_sprite_animation(i); }
                        }
                        Some(ObjectSlotOwner::Camera(i)) => {
                            if !self.camera_events[i].animation_advanced {self.finish_object_animation_callback(ObjectSlotOwner::Camera(i)); self.camera_events[i].advance_animation(&self.vars); }
                        }
                        _ => {}
                    }
                    if let Some(owner)=self.object_slots[slot] {
                        if owns_callback || matches!(owner,ObjectSlotOwner::Camera(_)) {
                            self.update_object_visibility(owner);
                        }
                    }
                }
                Some(FieldSpriteOwner::TallGrass) => {
                    let belongs = self.grass_rustles.iter().find(|r| r.sprite_id == sprite_id)
                        .and_then(|r| self.field_effect_owner(r.identity))
                        .is_some_and(|who| {
                            let owner = who.map_or(ObjectSlotOwner::Player, ObjectSlotOwner::Npc);
                            owners.contains(&self.shadow_owner_identity(owner))
                        });
                    if belongs { self.tick_grass_callback(sprite_id); }
                }
                Some(FieldSpriteOwner::Dust) => self.tick_dust_callback(sprite_id),
                Some(FieldSpriteOwner::Ground) => self.tick_ground_sprite(sprite_id),
                Some(FieldSpriteOwner::SsAnne) => self.tick_ss_anne_sprite(sprite_id),
                Some(FieldSpriteOwner::Shadow) => {
                    let belongs = self.field_shadows.iter().find(|s| s.sprite_id == sprite_id)
                        .is_some_and(|s| owners.iter().any(|(map,id)| *map == s.map && *id == s.local_id));
                    if belongs { self.tick_field_shadow_callback(sprite_id); }
                }
                _ => {}
            }
        }
        self.field_callback_cursor = None;
        tasks.into_iter().flatten().collect()
    }

    pub(super) fn clear_grass_rustles(&mut self) {
        for r in std::mem::take(&mut self.grass_rustles) {
            self.release_field_effect_sprite(r.sprite_id, FieldSpriteOwner::TallGrass);
        }
    }

    pub(super) fn seed_return_ground_effects(&mut self) {
        for n in self.npcs.iter_mut().filter(|n| n.active) {
            let current = n.tile();
            n.update_ground_elevation(&self.map, &self.events, &self.registry, current, None);
        }
        for c in self.camera_events.iter_mut().filter(|c| c.active) {
            c.update_ground_elevation(&self.map, &self.events, &self.registry, None);
            c.ground_spawn_pending = false;
        }
        let owners:Vec<_>=self.object_slots.iter().flatten().copied().collect();
        for owner in owners { self.refresh_object_priority_after_ground(owner); }
        let tile = self.actor.tile();
        self.spawn_grass_rustle(tile.0, tile.1, tile, RustleOwner::Player, true);
        for (i, tile) in self.npcs.iter().enumerate()
            .filter(|(_, n)| n.active && !n.hidden).map(|(i, n)| (i, n.tile()))
            .collect::<Vec<_>>()
        {
            self.spawn_grass_rustle(tile.0, tile.1, tile, RustleOwner::Npc(i), true);
        }
    }

    pub(super) fn release_field_effect_sprite(&mut self, id: u8, owner: FieldSpriteOwner) {
        if self.field_sprite_slots[usize::from(id)] == Some(owner) {
            self.field_sprite_slots[usize::from(id)] = None;
        }
    }

    pub(super) fn spawn_dust(&mut self, tx: i32, ty: i32) {
        self.spawn_dust_with_elevation(tx,ty,self.field_elevation_at(tx,ty),2);
    }

    pub(super) fn spawn_dust_with_elevation(&mut self, tx:i32, ty:i32, elevation:u8, priority:u8) {
        let Some(sprite_id) = self.allocate_field_sprite(FieldSpriteOwner::Dust, true) else { return; };
        self.dust.push(DustPuff { elevation, priority, impact:firered_data::jump_landing::JumpImpact::Dust, sprite_id, tx, ty,
            frame:0, animation:firered_data::field_animation::FieldAnimation::dust() });
    }

    pub(super) fn spawn_jump_landing(&mut self, owner:ObjectSlotOwner, tile:(i32,i32)) {
        self.finish_object_ground_step(owner,tile,tile,true);
    }
    pub(super) fn emit_jump_landing(&mut self, owner:ObjectSlotOwner, tile:(i32,i32)) {
        use firered_data::jump_landing::JumpImpact;
        let Some(slot)=self.object_slot_for(owner) else {return;};
        // Native DoFlaggedGroundEffects suppresses the invisible camera object.
        if self.object_invisible[slot] {return;}
        let behavior=self.object_ground[slot].current_behavior;
        let Some(kind)=JumpImpact::select(behavior,true,self.object_jump_landing_disabled[slot]) else {return;};
        if kind==JumpImpact::TallGrass {
            self.spawn_jump_grass(tile,match owner {ObjectSlotOwner::Player=>RustleOwner::Player,
                ObjectSlotOwner::Npc(i)=>RustleOwner::Npc(i),ObjectSlotOwner::Camera(_)=>unreachable!()});
            return;
        }
        let elevation=self.object_elevation(owner).map_or_else(||self.field_elevation_at(tile.0,tile.1),|e|e.previous);
        let priority=if kind==JumpImpact::LongGrass {2}else{self.object_priority(owner)};
        self.spawn_jump_impact(kind,tile,elevation,priority);
    }

    pub(super) fn spawn_jump_impact(&mut self, impact:firered_data::jump_landing::JumpImpact, tile:(i32,i32), elevation:u8, priority:u8) {
        let Some(sprite_id)=self.allocate_field_sprite(FieldSpriteOwner::Dust,true) else {return;};
        self.dust.push(DustPuff {impact,elevation,priority,sprite_id,tx:tile.0,ty:tile.1,
            frame:0,animation:impact.animation()});
    }

    pub(super) fn spawn_jump_grass(&mut self, tile: (i32, i32), owner: RustleOwner) {
        if !Self::is_tall_grass_behavior(virtual_grid_behavior(&self.map,&self.events,&self.registry,tile.0, tile.1) as u8 as u16) { return; }
        // GroundEffect_JumpOnTallGrass creates the independent impact first,
        // then seeks ordinary grass command 4 only when no matching grass lives.
        if let Some(sprite_id) = self.allocate_field_sprite(FieldSpriteOwner::Dust, true) {
            self.dust.push(DustPuff { elevation: self.object_elevation(match owner { RustleOwner::Player => ObjectSlotOwner::Player,
                RustleOwner::Npc(i) => ObjectSlotOwner::Npc(i) }).map_or(3, |e| e.previous), priority: 2,
                impact: firered_data::jump_landing::JumpImpact::TallGrass, sprite_id, tx: tile.0, ty: tile.1,
                frame: 0, animation: firered_data::field_animation::FieldAnimation::jump_grass() });
        }
        self.spawn_grass_rustle(tile.0, tile.1, tile, owner, true);
    }

    pub(super) fn tick_dust_callback(&mut self, sprite_id: u8) {
        let Some(index) = self.dust.iter().position(|d| d.sprite_id == sprite_id) else { return; };
        self.field_dust_callbacks[usize::from(sprite_id)] = true;
        let mut d = self.dust.remove(index);
        // UpdateJumpImpactEffect reads animEnded BEFORE AnimateSprite.
        if d.animation.ended() {
            self.release_field_effect_sprite(sprite_id, FieldSpriteOwner::Dust);
        } else {
            d.animation.advance();
            d.frame += 1;
            self.dust.push(d);
        }
    }

    pub(super) fn tick_pending_dust(&mut self) {
        for sprite_id in 0..64u8 {
            if !self.field_dust_callbacks[usize::from(sprite_id)]
                && self.field_sprite_slots[usize::from(sprite_id)] == Some(FieldSpriteOwner::Dust) {
                self.tick_dust_callback(sprite_id);
            }
        }
    }

    #[cfg(test)]
    pub(super) fn tick_dust(&mut self) {
        self.field_dust_callbacks = [false; 64];
        self.tick_pending_dust();
    }

    /// `GroundEffect_StepOnTallGrass` (src/event_object_movement.c:8456-8470):
    /// an object event stepping *into* a tall grass tile rustles it — the
    /// effect lands on `currentCoords`, which at the begin-step frame is
    /// already the tile being entered (`InitNpcForMovement`, :5312-5326,
    /// shifts the coords before `DoGroundEffects_OnBeginStep` reads them,
    /// :8737-8751). ROM-measured: the sprite's own `data[1..2]` are that
    /// destination tile (docs/regression-m995 §1).
    ///
    /// `spawn` picks the shortened variant (`GroundEffect_SpawnOnTallGrass`,
    /// :8443-8455): a ledge landing (or a map load, `DoGroundEffects_OnSpawn`
    /// :8721-8735) sets `gFieldEffectArguments[7] = 1`, which starts the anim at
    /// its fifth command — and, because it is already past them, the four shakes
    /// are skipped. That *argument* is not the sprite's `data[7]`: the sprite
    /// comes up with `data[7] = 0` and stays until its walker leaves the tile,
    /// like the step variant (ROM-measured: M995's own ledge-landing sprite
    /// holds `flag=0` from its spawn to the frame the player steps off,
    /// `/tmp/m995/agent/probe8.log` f0161-f0177; and the Route 1 boy's spawn
    /// rustle at `/tmp/m1001/probe/npc_spawn.log` f0163-f0230). It also stands
    /// down when a rustle for that same object and tile is already up
    /// (`FindTallGrassFieldEffectSpriteId`, GroundEffect_JumpOnTallGrass
    /// :8590-8610).
    pub(super) fn spawn_grass_rustle(
        &mut self,
        tx: i32,
        ty: i32,
        from: (i32, i32),
        owner: RustleOwner,
        spawn: bool,
    ) {
        let slot_owner=match owner {RustleOwner::Player=>ObjectSlotOwner::Player,RustleOwner::Npc(i)=>ObjectSlotOwner::Npc(i)};
        // Pre-loop grass seeding is a renderer bridge; it must not consume
        // native cached-object spawn flags before the first actual callback.
        if !spawn {self.begin_object_ground_step(slot_owner,(tx,ty),from,false);}
        // The shared ground pass updates elevation even on non-grass tiles.
        // Return-to-field keeps the saved previous coordinate; it doesn't
        // replace it with currentCoords just because sprites were rebuilt.
        if !spawn {
            match owner {
                RustleOwner::Npc(i) => { if let Some(n) = self.npcs.get_mut(i) {
                    n.update_ground_elevation(&self.map, &self.events, &self.registry, (tx, ty), Some(from));
                } },
                RustleOwner::Player => self.update_player_ground_elevation((tx, ty), Some(from)),
            }
            self.refresh_object_priority_after_ground(slot_owner);
        }
        if !Self::is_tall_grass_behavior(virtual_grid_behavior(&self.map,&self.events,&self.registry,tx, ty) as u8 as u16) {
            return;
        }
        let who = match owner { RustleOwner::Player => None, RustleOwner::Npc(i) => Some(i) };
        let Some(identity) = self.field_effect_identity(who) else { return; };
        if spawn
            && self
                .grass_rustles
                .iter()
                .any(|r| r.identity == identity && (r.tx, r.ty) == (tx, ty))
        {
            return;
        }
        // The object event's coords as `DoGroundEffects_OnBeginStep` sees them:
        // `currentCoords` is already the tile being entered, `previousCoords`
        // the one it is leaving (`ShiftObjectEventCoords`, :2249-2255).
        let Some(sprite_id) = self.allocate_field_sprite(FieldSpriteOwner::TallGrass, true) else { return; };
        self.grass_rustles.push(GrassRustle {
            elevation: self.object_elevation(match owner { RustleOwner::Player => ObjectSlotOwner::Player,
                RustleOwner::Npc(i) => ObjectSlotOwner::Npc(i) }).map_or(3, |e| e.previous),
            animation: firered_data::field_animation::FieldAnimation::grass(spawn),
            callback_first_command: !spawn,
            sprite_id,
            tx,
            ty,
            frame: 0,
            flag: false,
            spawn,
            owner,
            identity,
            owner_cur: (tx, ty),
            owner_prev: from,
        });
    }

    /// Resolve local ID/map just as UpdateTallGrassFieldEffect does. Visibility
    /// does not remove an active object from TryGetObjectEventIdByLocalIdAndMap.
    pub(super) fn rustle_owner_state(&self, rustle: &mut GrassRustle) -> Option<((i32, i32), bool)> {
        let who = self.field_effect_owner(rustle.identity)?;
        rustle.owner = match who { None => RustleOwner::Player, Some(i) => RustleOwner::Npc(i) };
        let owner = who.map_or(ObjectSlotOwner::Player, ObjectSlotOwner::Npc);
        if let Some((current, previous)) = self.object_slot_for(owner)
            .and_then(|slot| self.object_movement_coords[slot]) {
            rustle.owner_cur = current;
            rustle.owner_prev = previous;
            return Some((current, true));
        }
        match who {
            None => Some((self.actor.tile(), self.actor.is_moving())),
            Some(i) => {
                let n = &self.npcs[i];
                Some((n.tile(), n.walking_to.is_some() || n.script_step))
            }
        }
    }

    /// Native UpdateTallGrassFieldEffect callback: resolve the originating
    /// object identity, check tile/previous flag/animEnded, then read owner
    /// coords and calculate subpriority. AnimateSprite advances only afterward.
    pub(super) fn tick_grass_callback(&mut self, sprite_id: u8) {
        let Some(index) = self.grass_rustles.iter().position(|r| r.sprite_id == sprite_id) else { return; };
        self.field_grass_callbacks[usize::from(sprite_id)] = true;
        let mut r = self.grass_rustles.remove(index);
        let Some((tile, moving)) = self.rustle_owner_state(&mut r) else {
            self.release_field_effect_sprite(sprite_id, FieldSpriteOwner::TallGrass);
            return;
        };
        if !Self::is_tall_grass_behavior(virtual_grid_behavior(&self.map,&self.events,&self.registry,r.tx, r.ty) as u8 as u16)
            || (r.flag && r.animation.ended()) {
            self.release_field_effect_sprite(sprite_id, FieldSpriteOwner::TallGrass);
            return;
        }
        Self::update_rustle_owner_coords(&mut r, tile, moving);
        r.callback_first_command = r.animation.command() == 0;
        r.animation.advance();
        r.frame += 1;
        self.grass_rustles.push(r);
    }

    pub(super) fn tick_pending_grass(&mut self) {
        for sprite_id in 0..64u8 {
            if !self.field_grass_callbacks[usize::from(sprite_id)]
                && self.field_sprite_slots[usize::from(sprite_id)] == Some(FieldSpriteOwner::TallGrass) {
                self.tick_grass_callback(sprite_id);
            }
        }
    }

    #[cfg(test)]
    pub(super) fn tick_grass_rustles(&mut self) {
        self.field_grass_callbacks = [false; 64];
        self.tick_pending_grass();
    }

    pub(super) fn update_rustle_owner_coords(r: &mut GrassRustle, tile: (i32, i32), moving: bool) {
        if tile != r.owner_cur {
            r.owner_prev = r.owner_cur;
            r.owner_cur = tile;
        }
        if !moving { r.owner_prev = r.owner_cur; }
        if r.owner_cur != (r.tx, r.ty) && r.owner_prev != (r.tx, r.ty) { r.flag = true; }
    }

    /// Test helper for a controlled owner-only phase; production uses the
    /// complete callback above so the old flag is checked before setting it.
    #[cfg(test)]
    pub(super) fn tick_grass_rustle_owners(&mut self) {
        for mut r in std::mem::take(&mut self.grass_rustles) {
            if let Some((tile, moving)) = self.rustle_owner_state(&mut r) {
                Self::update_rustle_owner_coords(&mut r, tile, moving);
                self.grass_rustles.push(r);
            } else {
                self.release_field_effect_sprite(r.sprite_id, FieldSpriteOwner::TallGrass);
            }
        }
    }

    /// Picture after AnimateSprite; callback subpriority retains its own
    /// pre-animation command because the callback runs first.
    pub(super) fn grass_rustle_picture(r: &GrassRustle) -> usize {
        [1usize, 2, 3, 4, 0][usize::from(r.animation.command())]
    }

    /// `DoBoulderFinish` (src/field_player_avatar.c:1445-1456): the push's
    /// landing — the persisted one-tile move, a fall through a hole (the
    /// boulder leaves this floor and its flagged twin appears on the one
    /// below), and the Victory Road floor switch the boulder presses.
    pub(super) fn finish_boulder_push(&mut self) {
        let Some(p) = self.boulder_push.take() else {
            return;
        };
        // Anything that took the boulder away mid-step (a map change) leaves
        // the bookkeeping to the map the push happened on.
        if self.map.name() != p.map {
            return;
        }
        // A held Strength step changes current/previous coordinates only.
        // DoBoulderFinish does not rewrite the object's initialCoords;
        // persistent template edits belong to the floor script, if any.
        self.boulder_moves
            .retain(|b| !(b.map == p.map && b.x == p.fx && b.y == p.fy));
        self.boulder_moves.push(firered_data::BoulderMove {
            map: p.map.clone(),
            x: p.fx,
            y: p.fy,
            nx: p.nx,
            ny: p.ny,
        });
        let (nx, ny) = (p.nx, p.ny);
        let i = p.npc;
        if self.map.behavior_at(nx, ny) == MB_FALL_WARP {
            // HandleBoulderFallThroughHole reads the landed terrain and the
            // saved template by localId. Push history cannot identify an
            // object once it has revisited a tile (including its spawn).
            self.sfx.play(firered_data::sfx::SE_FALL);
            let local_id = self.npcs[i].local_id_num;
            let template = self.object_templates.slots().iter()
                .find(|t| u16::from(t.local_id()) == local_id).copied();
            let (hide, reveal) = if let Some(t) = template {
                (Some(t.flag_id().to_string()), Some(t.trainer_type().to_string()))
            } else {
                // Authored maps without native templates retain symbolic
                // metadata, still identified by object ID rather than tile.
                self.events.objects.iter().enumerate()
                    .find(|(slot, o)| o.object_id.unwrap_or((*slot + 1) as u16) == local_id)
                    .map(|(_, o)| (o.flag.clone(),
                        o.trainer_type.starts_with("FLAG_").then(|| o.trainer_type.clone())))
                    .unwrap_or((None, None))
            };
            if let Some(flag) = hide {
                if flag != "0" { self.set_flag(&flag); }
            }
            if let Some(reveal) = reveal {
                // Retire readable legacy mirrors of the same numeric flag;
                // otherwise has_flag would keep the lower object hidden.
                if reveal != "0" {
                    let number = self.flags.num(&reveal);
                    let aliases: Vec<String> = self.story_flags.iter()
                        .map(|s| s.strip_prefix("hidden:").unwrap_or(s))
                        .filter(|s| number.is_some() && self.flags.num(s) == number)
                        .map(str::to_owned).collect();
                    for alias in aliases { self.clear_flag(&alias); }
                    self.clear_flag(&reveal);
                }
            }
            if i < self.npcs.len() {
                self.deactivate_object(i);
            }
            self.boulder_moves
                .retain(|b| !(b.map == p.map && b.nx == nx && b.ny == ny));
            return;
        }
        // HandleBoulderActivateVictoryRoadSwitch (field_control_avatar.c):
        // read the landed tile, then schedule its coordinate script directly.
        // The coordinate var/elevation gates apply to player steps, not rocks.
        // This is shared by Victory Road and all seven Tanoby floor buttons.
        if self.map.behavior_at(nx, ny) == MB_STRENGTH_BUTTON {
            // SetupScript runs once per matching event in the original loop;
            // without execution between them, the last matching script wins.
            if let Some(label) = self.events.coord_events.iter()
                .filter(|e| (e.x, e.y) == (nx, ny))
                .filter_map(|e| e.script.as_ref()).last().cloned()
            {
                self.cut_quest_log_recording();
                // DoBoulderFinish is in RunTasks, after ScriptContext. Preserve
                // that boundary: the script starts on the next callback.
                let previous = self.cb1_script_setup_only;
                self.cb1_script_setup_only = true;
                self.start_script(&label, None);
                self.cb1_script_setup_only = previous;
            }
        }
    }

    /// A map load puts the map's own object templates back
    /// (`LoadObjEventTemplatesFromHeader`, src/overworld.c:405-436, run from
    /// `LoadMapFromWarp` :793 and `LoadMapFromCameraTransition` :760/:820), so
    /// a Strength boulder's **push** only lasts the visit that made it:
    /// dropping this map's rows respawns its boulders on their templates
    /// (M1064).  The barrier a press opened belongs to the *var*, not to the
    /// boulder — `VictoryRoad_1F_OnLoad` (`data/maps/VictoryRoad_1F/scripts.inc:6-10`)
    /// and the other floors rebuild it from the var on the way in — which is
    /// exactly the reset the reference's own walkthroughs describe ("exit and
    /// re-enter the cave to reset the puzzle").  With the pushes kept instead,
    /// a boulder parked on 1F's button while `Route23_OnTransition` zeroed the
    /// var left the floor with no way north at all: the button only fires on a
    /// *landing* and its nook cannot be pushed out of (M1064's capture).
    pub(super) fn drop_boulder_pushes_for(&mut self, map_name: &str) {
        self.boulder_moves.retain(|b| b.map != map_name);
    }

}

/// `IcefallCaveIcePerStepCallback` task data (field_tasks.c). Coordinates
/// change at step start, and a four-tick delay precedes the metatile write.
#[derive(Default)]
pub(super) struct IceStepTask {
    pub(super) previous: Option<(i32, i32)>,
    pub(super) pending: Option<(i32, i32, bool, u8)>,
}

#[derive(Clone, Debug)]
pub(super) struct DeoxysRockBurst {
    pub(super) npc: usize,
    pub(super) frame: u16,
    pub(super) center: (i32, i32),
}

/// `FldEff_Dust` (src/field_effect_helpers.c:1112-1128): the puff a Strength
/// push leaves on the tile the boulder is leaving. `sPicTable_
/// GroundImpactDust`'s three 16x8 pictures run eight frames each
/// (`ANIMCMD_FRAME(i, 8)`, src/data/field_effects/field_effect_objects.h:
/// 288-301), followed by an end command and destruction callback; centred 8px right and
/// 12px down from the tile's top-left (`SetSpritePosToOffsetMapCoords(&x, &y,
/// 8, 12)`).
#[derive(Debug, Clone, Copy)]
pub(super) struct DustPuff {
    pub(super) elevation: u8,
    pub(super) priority: u8,
    /// Native UpdateJumpImpactEffect also drives the four grass-impact pictures.
    pub(super) impact: firered_data::jump_landing::JumpImpact,
    pub(super) animation: firered_data::field_animation::FieldAnimation,
    pub(super) sprite_id: u8,
    pub(super) tx: i32,
    pub(super) ty: i32,
    /// Frames since the puff started.
    pub(super) frame: u32,
}

/// One Strength push in flight (`Task_BumpBoulder`,
/// src/field_player_avatar.c:1400-1456): the boulder steps one tile at
/// `MOVE_SPEED_SLOWER` while the player walks in place, and the landing runs
/// when the step is over (`DoBoulderFinish`).
#[derive(Debug, Clone)]
pub(super) struct BoulderPush {
    /// The boulder's NPC.
    pub(super) npc: usize,
    /// The map the push started on (a `ScriptContext`-style guard: the
    /// bookkeeping only lands where the boulder lives).
    pub(super) map: String,
    /// The tile it is leaving, and the one it is stepping onto.
    pub(super) fx: i32,
    pub(super) fy: i32,
    pub(super) nx: i32,
    pub(super) ny: i32,
    /// CB1 starts with DoBoulderInit; priority255 starts the held actions
    /// later in this callback's RunTasks pass.
    pub(super) direction: Direction,
    #[cfg(test)]
    pub(super) started: bool,
}

/// Three eight-frame pictures, then the end command and the next callback.
/// Native CPU lifecycle spans 26 passes from the initial beginning state.
#[cfg(test)]
pub(super) const DUST_FRAMES: u32 = 26;

/// The puff's picture is 16x8; its file holds three of them back to back
/// (0x40 bytes each).

/// One tall grass rustle (`FldEff_TallGrass`, src/field_effect_helpers.c:
/// 262-289): a 16x16 picture on the tile an object event is stepping into,
/// which the ground-effect pass spawns on the frame the step begins
/// (`GroundEffect_StepOnTallGrass`, src/event_object_movement.c:8456-8470, or
/// the *spawn* variant `GroundEffect_SpawnOnTallGrass`, :8443-8455, a ledge
/// landing uses — `GroundEffect_JumpOnTallGrass`, :8590-8610).
///
/// The ROM keys the sprite's lifetime on the object event it belongs to
/// (`sprite->data[3]` = `localId << 8 | mapNum`, `data[4]` = `mapGroup`), on
/// the tile it stands on, and on `data[7]` — so the port carries the same
/// four things: whose step it was, where that owner is, where it was, and the
/// flag.
#[derive(Debug, Clone)]
pub(super) struct GrassRustle {
    pub(super) elevation: u8,
    pub(super) animation: firered_data::field_animation::FieldAnimation,
    pub(super) callback_first_command: bool,
    pub(super) sprite_id: u8,
    pub(super) tx: i32,
    pub(super) ty: i32,
    /// Number of callback advances; animation command/delay owns the clock.
    pub(super) frame: u32,
    /// `sprite->data[7]`: FALSE at creation for **both** variants — the ROM's
    /// `FldEff_TallGrass` (src/field_effect_helpers.c:262-289) only reads
    /// `gFieldEffectArguments[7]` to pick `SeekSpriteAnim(sprite, 4)`, it never
    /// writes `data[7]` — and set TRUE once neither the owner's current nor its
    /// previous tile is this sprite's any more.
    pub(super) flag: bool,
    /// The shortened spawn variant (`GroundEffect_SpawnOnTallGrass`): it skips
    /// the anim's first four commands. Native Seek delay reaches animEnded
    /// on callback 11; normal Begin animation reaches it on callback 51.
    pub(super) spawn: bool,
    /// Resolved runtime handle, refreshed from identity on every callback.
    pub(super) owner: RustleOwner,
    /// Native data[3..4]: local ID and originating map, independent of slots.
    pub(super) identity: (u8, u16),
    /// The owner's `currentCoords`/`previousCoords`, tracked every frame: the
    /// sprite sets `data[7]` once neither of them is its tile any more.
    pub(super) owner_cur: (i32, i32),
    pub(super) owner_prev: (i32, i32),
}

#[derive(Debug, Clone, Copy)]
pub(super) struct ShadowCallbackSample {
    pub(super) priority: u8,
    pub(super) owner_sprite: u8,
    pub(super) active: bool,
    pub(super) blocked: bool,
    pub(super) position: (i32, i32),
}

#[derive(Debug, Clone)]
pub(super) struct FieldShadow {
    pub(super) priority: u8,
    pub(super) sprite_id: u8,
    pub(super) map: String,
    pub(super) local_id: u16,
    pub(super) info: firered_data::field_shadows::ShadowInfo,
    pub(super) before_objects: Option<ShadowCallbackSample>,
    /// Native shadow sprite coordinates, independent of the owner jump y2.
    pub(super) position: (i32, i32),
    pub(super) current: (i32, i32),
    pub(super) previous: (i32, i32),
}

/// The object event a rustle belongs to (`TryGetObjectEventIdByLocalIdAndMap`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum RustleOwner {
    Player,
    Npc(usize),
}

/// One sprite of the field's own pass (M1004): the object events' field
/// sprites (the player and the NPCs), the tall grass rustles and the push's
/// dust. The ROM draws them in `SortSprites`' order — see
/// [`FireRedGame::field_sprite_order`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum FieldSprite {
    /// Object event 0 (`gPlayerAvatar.objectEventId`), sprite 0.
    Player,
    /// An NPC, by its index in [`FireRedGame::npcs`] (the object-event order).
    Npc(usize),
    /// A tall grass rustle, by its index in [`FireRedGame::grass_rustles`].
    Rustle(usize),
    /// The push's ground-impact dust (`FldEff_Dust`, M810).
    Dust(usize),
    Shadow(usize),
    Ground(usize),
    SsAnne(usize),
    FlyBird,
}

/// `sAnim_TallGrass` (src/data/field_effects/field_effect_objects.h:73-81):
/// `FRAME(1,10) FRAME(2,10) FRAME(3,10) FRAME(4,10) FRAME(0,10) END` — five
/// pictures, ten frames each. The picture the *k*-th command shows is the
/// sheet's frame `[1, 2, 3, 4, 0][k]`.
///
/// Nominal command duration used by legacy test setup. Runtime drawing reads
/// FieldAnimation commands; subpriority caches the command before advancement.
pub(super) const GRASS_RUSTLE_FRAMES: u32 = 10;

pub(super) const GRASS_RUSTLE_COMMANDS: u32 = 5;

/// Where the shortened *spawn* variant starts: `SeekSpriteAnim(sprite, 4)`
/// (src/field_effect_helpers.c:283-286) = its fifth command, i.e. picture 0.
pub(super) const GRASS_RUSTLE_SPAWN_CMD: u32 = 4;

/// Each picture is 2x2 tiles = 16x16 px = 0x80 bytes of 4bpp.
pub(super) const GRASS_RUSTLE_FRAME_BYTES: usize = 0x80;
