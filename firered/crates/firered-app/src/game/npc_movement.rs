use super::*;

impl FireRedGame {
    /// The dock an object's own Step2 draws the very first time its movement
    /// callback runs — `UpdateObjectEventCurrentMovement`'s
    /// `while (callback(...))` chain (`src/event_object_movement.c:5110-5125`)
    /// entered with `sprite->data[1] == 0` and a bare `data[3]`: nothing in
    /// `InitObjectEventStateFromTemplate` (`:1370-1388`) pre-draws a delay, so
    /// a map load's *first* turn is a drawn `gMovementDelaysMedium` (or Short,
    /// or `Rotate*`'s flat 48) — and the walk loops draw nothing at all
    /// (`MovementType_WalkBackAndForth_Step2`, `:3862-3885`: their Step2 sets
    /// the movement action and returns, no `SetMovementDelay` anywhere).
    ///
    /// One frame comes off the wander trio's *first* dock: their Step2 returns
    /// TRUE, so Step3's first `WaitForMovementDelay` decrement shares the
    /// drawing frame (`:2708-2729`) — the same reason the refused-step branch
    /// stores a frame short.
    pub(super) fn first_dock(movement: NpcMovement, rng: &mut EncounterRng) -> u32 {
        match movement {
            NpcMovement::LookAround => Self::DELAYS_MEDIUM[rng.next(4) as usize],
            NpcMovement::FaceAnd(spec) => {
                if spec.short_dock {
                    Self::DELAYS_SHORT[rng.next(4) as usize]
                } else {
                    Self::DELAYS_MEDIUM[rng.next(4) as usize]
                }
            }
            NpcMovement::WanderAround
            | NpcMovement::WanderVertical
            | NpcMovement::WanderHorizontal => Self::DELAYS_MEDIUM[rng.next(4) as usize] - 1,
            // `MovementType_Rotate*_Step1` sets its flat 48 with no draw
            // (`:3766`, `:3810`) and returns FALSE, so it counts from the next
            // frame like the sight family's.
            NpcMovement::Rotate { .. } => 48,
            // The walk loops dock nothing; a fixed facing never ticks.
            _ => 0,
        }
    }


    /// The port's stand-in for `PLAYER_AVATAR_FLAG_DASH` — the running-shoes
    /// dash `PlayerRun` raises (src/field_player_avatar.c:517-524) and
    /// `ObjectEventIsTrainerAndCloseToPlayer` asks for with
    /// `TestPlayerAvatarFlags` (src/event_object_movement.c:2783). The actor's
    /// own `running` flag is that dash *plus* the three movers that share its
    /// speed and never raise the ROM's flag — the bike (`MovePlayerOnBike`), a
    /// scripted `player_run_*` (`StartRunningAnim`) and the spin arrows
    /// (`InitSpin(..., MOVE_SPEED_FAST_1)`); see `GetPlayerSpeed`'s own split
    /// (src/bike.c:363-371).
    pub(super) fn player_dashing(&self) -> bool {
        self.actor.is_running() && !self.bike_riding && !self.player_script_run && !self.spin_push
    }

    /// `GetVectorDirection` (src/event_object_movement.c:2801-2822), the
    /// `RUNFOLLOW_ANY` row of `gGetVectorDirectionFuncs`
    /// (data/object_events/movement_type_func_tables.h:185-187): the longer
    /// axis wins and a tie goes vertical.
    pub(super) fn vector_direction(dx: i32, dy: i32) -> Direction {
        if dx.abs() > dy.abs() {
            if dx < 0 {
                Direction::Left
            } else {
                Direction::Right
            }
        } else if dy < 0 {
            Direction::Up
        } else {
            Direction::Down
        }
    }

    /// `GetLimitedVectorDirection_SouthNorth` (:2839-2850): the vertical pair
    /// drops the horizontal axis outright.
    pub(super) fn limited_south_north(dy: i32) -> Direction {
        if dy < 0 {
            Direction::Up
        } else {
            Direction::Down
        }
    }

    /// `GetLimitedVectorDirection_WestEast` (:2852-2863).
    pub(super) fn limited_west_east(dx: i32) -> Direction {
        if dx < 0 {
            Direction::Left
        } else {
            Direction::Right
        }
    }

    /// `GetLimitedVectorDirection_WestNorth` (:2865-2883): the pairs and the
    /// diagonals only have to answer for the two facings they exclude — the
    /// answer is the *other* axis' direction, flipped to the pair when even
    /// that one is excluded (an east player makes the north-west pair face
    /// north, not east).
    pub(super) fn limited_west_north(dx: i32, dy: i32) -> Direction {
        match Self::vector_direction(dx, dy) {
            Direction::Down => match Self::limited_west_east(dx) {
                Direction::Right => Direction::Up,
                d => d,
            },
            Direction::Right => match Self::limited_south_north(dy) {
                Direction::Down => Direction::Up,
                d => d,
            },
            d => d,
        }
    }

    /// `GetLimitedVectorDirection_EastNorth` (:2885-2903).
    pub(super) fn limited_east_north(dx: i32, dy: i32) -> Direction {
        match Self::vector_direction(dx, dy) {
            Direction::Down => match Self::limited_west_east(dx) {
                Direction::Left => Direction::Up,
                d => d,
            },
            Direction::Left => match Self::limited_south_north(dy) {
                Direction::Down => Direction::Up,
                d => d,
            },
            d => d,
        }
    }

    /// `GetLimitedVectorDirection_WestSouth` (:2905-2923).
    pub(super) fn limited_west_south(dx: i32, dy: i32) -> Direction {
        match Self::vector_direction(dx, dy) {
            Direction::Up => match Self::limited_west_east(dx) {
                Direction::Right => Direction::Down,
                d => d,
            },
            Direction::Right => match Self::limited_south_north(dy) {
                Direction::Up => Direction::Down,
                d => d,
            },
            d => d,
        }
    }

    /// `GetLimitedVectorDirection_EastSouth` (:2925-2943).
    pub(super) fn limited_east_south(dx: i32, dy: i32) -> Direction {
        match Self::vector_direction(dx, dy) {
            Direction::Up => match Self::limited_west_east(dx) {
                Direction::Left => Direction::Down,
                d => d,
            },
            Direction::Left => match Self::limited_south_north(dy) {
                Direction::Up => Direction::Down,
                d => d,
            },
            d => d,
        }
    }

    /// `GetLimitedVectorDirection_SouthNorthWest` (:2945-2955): a trio excludes
    /// one facing only, so its answer is the vertical/horizontal pair.
    pub(super) fn limited_south_north_west(dx: i32, dy: i32) -> Direction {
        match Self::vector_direction(dx, dy) {
            Direction::Right => Self::limited_south_north(dy),
            d => d,
        }
    }

    /// `GetLimitedVectorDirection_SouthNorthEast` (:2957-2967).
    pub(super) fn limited_south_north_east(dx: i32, dy: i32) -> Direction {
        match Self::vector_direction(dx, dy) {
            Direction::Left => Self::limited_south_north(dy),
            d => d,
        }
    }

    /// `GetLimitedVectorDirection_NorthWestEast` (:2969-2979).
    pub(super) fn limited_north_west_east(dx: i32, dy: i32) -> Direction {
        match Self::vector_direction(dx, dy) {
            Direction::Down => Self::limited_west_east(dx),
            d => d,
        }
    }

    /// `GetLimitedVectorDirection_SouthWestEast` (:2981-2991).
    pub(super) fn limited_south_west_east(dx: i32, dy: i32) -> Direction {
        match Self::vector_direction(dx, dy) {
            Direction::Up => Self::limited_west_east(dx),
            d => d,
        }
    }

    /// `ObjectEventIsTrainerAndCloseToPlayer` (src/event_object_movement.c:
    /// 2772-2799) + `TryGetTrainerEncounterDirection` (:2992-3014): the facing
    /// a sight trainer turns to when a dashing player is inside the square box
    /// of `trainerRange_berryTreeId` tiles around him. `None` is the ROM's
    /// `DIR_NONE`, and the caller draws instead. The box itself has no facing
    /// and no path check (the sight *battle* is `GetTrainerApproachDistance`'s
    /// ray); the direction is the type's own `RUNFOLLOW_*` row of
    /// `gGetVectorDirectionFuncs` (data/object_events/movement_type_func_tables.h:
    /// 185-197).
    pub(super) fn trainer_encounter_direction(
        trainer: &Npc,
        player: (i32, i32),
        dashing: bool,
        mask: RunFollow,
    ) -> Option<Direction> {
        // `TRAINER_TYPE_NORMAL` / `TRAINER_TYPE_BURIED` only (:2785) — the map
        // data of this game carries NORMAL for every sight trainer.
        if !dashing || trainer.trainer_type != "TRAINER_TYPE_NORMAL" {
            return None;
        }
        let (nx, ny) = trainer.tile();
        let (dx, dy) = (player.0 - nx, player.1 - ny);
        let range = trainer.sight as i32;
        if dx.abs() > range || dy.abs() > range {
            return None;
        }
        Some(match mask {
            RunFollow::Any => Self::vector_direction(dx, dy),
            RunFollow::NorthSouth => Self::limited_south_north(dy),
            RunFollow::EastWest => Self::limited_west_east(dx),
            RunFollow::NorthWest => Self::limited_west_north(dx, dy),
            RunFollow::NorthEast => Self::limited_east_north(dx, dy),
            RunFollow::SouthWest => Self::limited_west_south(dx, dy),
            RunFollow::SouthEast => Self::limited_east_south(dx, dy),
            RunFollow::NorthSouthWest => Self::limited_south_north_west(dx, dy),
            RunFollow::NorthSouthEast => Self::limited_south_north_east(dx, dy),
            RunFollow::NorthWestEast => Self::limited_north_west_east(dx, dy),
            RunFollow::SouthWestEast => Self::limited_south_west_east(dx, dy),
        })
    }

    /// One frame of a walk: `Step1`'s own 1-px `MOVE_SPEED_NORMAL` move toward
    /// the target tile (src/event_object_movement.c:8827-8831; sixteen of them
    /// take a metatile, `NpcTakeStep`, :8933-8946). Answers the new pixel and
    /// whether this frame lands the sprite on the tile.
    pub(super) fn step_pixel(px: f32, py: f32, tx: i32, ty: i32) -> (f32, f32, bool) {
        let (x, y) = ((tx * MT) as f32, (ty * MT) as f32);
        let (mut nx, mut ny, mut arrived) = (px, py, true);
        if nx != x {
            nx += (x - nx).signum() * 1.0;
            if nx == x || (x - nx).abs() < 1.0 {
                nx = x;
            } else {
                arrived = false;
            }
        }
        if ny != y {
            ny += (y - ny).signum() * 1.0;
            if ny == y || (y - ny).abs() < 1.0 {
                ny = y;
            } else {
                arrived = false;
            }
        }
        (nx, ny, arrived)
    }

    pub(super) fn npc_step_pixel(npc:&mut Npc,tx:i32,ty:i32)->(f32,f32,bool) {
        if let Some(elapsed)=&mut npc.slow_walk_elapsed {
            let speed=firered_data::movement::Speed::Slower;
            let before=speed.pixels(*elapsed);*elapsed+=1;
            if speed.pixels(*elapsed)==before {return (npc.px,npc.py,false);}
        }
        Self::step_pixel(npc.px,npc.py,tx,ty)
    }

    /// ObjectEventSetSingleMovement records ordinary NPC actions, not
    /// ObjectEventSetHeldMovement (script movements use the latter).
    pub(super) fn record_quest_log_npc_action(recording: &mut Option<crate::quest_log::RecordingScene>,
        npc: &Npc, movement: u8, locked: bool) {
        let Some(local) = u8::try_from(npc.local_id_num).ok() else { return; };
        let Some(map) = firered_data::rom_maps::map_numeric_of(&npc.object_map) else { return; };
        if let Some(actions) = recording.as_mut().and_then(|r|r.actions_mut()) {
            actions.record_npc_step(local,map as u8,(map>>8) as u8,movement,locked);
        }
    }

    #[cfg_attr(
        all(target_os = "none", target_arch = "arm"),
        instruction_set(arm::a32)
    )]
    pub(super) fn tick_npcs(&mut self) {
        if self.quest_log_state() == 2 { return; }
        let quest_log_locked = self.field_controls_locked();
        if self.object_ground_spawn_pending != [false; 16] {
            for i in 0..self.npcs.len() {
                if self.npcs[i].active {
                    self.ensure_object_ground_spawn(ObjectSlotOwner::Npc(i));
                }
            }
        }
        let (ptx, pty) = self.actor.tile();
        // `TestPlayerAvatarFlags(PLAYER_AVATAR_FLAG_DASH)`, this frame's
        // (src/event_object_movement.c:2783; `set_running` above).
        let dashing = self.player_dashing();
        // Frozen normal movement and held movement are distinct branches of
        // UpdateObjectEventCurrentMovement; held actions take precedence.
        let mut held_mask = 0u64;
        let mut held_extra: Vec<usize> = Vec::new();
        let mut mark_held = |idx: usize| {
            if idx < 64 {
                held_mask |= 1u64 << idx;
            } else if !held_extra.contains(&idx) {
                held_extra.push(idx);
            }
        };
        for t in self.movements.iter().filter(|t| t.started) {
            if let Some(target) = t.target {
                mark_held(target);
            }
        }
        for (slot, owner) in self.object_slots.iter().enumerate() {
            if self.object_held[slot].is_some() {
                if let Some(ObjectSlotOwner::Npc(i)) = owner {
                    mark_held(*i);
                }
            }
        }
        let is_held = |idx: usize| -> bool {
            if idx < 64 {
                (held_mask & (1u64 << idx)) != 0
            } else {
                held_extra.contains(&idx)
            }
        };
        // MovementType_Invisible Step0 runs only on the unfrozen normal
        // movement branch. Held visibility overrides cannot consume it.
        for slot in 0..16 {
            let Some(ObjectSlotOwner::Npc(i)) = self.object_slots[slot] else { continue; };
            let n = &self.npcs[i];
            if !n.active || n.frozen_frame.is_some() || is_held(i) { continue; }
            if n.movement_type != "MOVEMENT_TYPE_INVISIBLE" {
                self.object_invisible_type_started[slot] = false;
            } else if !self.object_invisible_type_started[slot] {
                self.object_invisible_type_started[slot] = true;
                self.object_invisible[slot] = true;
                self.object_coordinates[slot].still();
                if let Some(e) = &mut self.npcs[i].elevation {
                    e.previous_coords = firered_data::object_coordinates::ObjectCoordinates::port(
                        self.object_coordinates[slot].current,
                    );
                }
            }
        }
        // A bow's own clock (`sAnim_NurseBow`, M707): its three beats run on
        // regardless of what the object is otherwise doing.
        for npc in self.npcs.iter_mut().filter(|n| n.active) {
            if let Some(t) = npc.bow {
                let done = firered_data::movement::NURSE_BOW_STAND_FRAMES * 2
                    + firered_data::movement::NURSE_BOW_DOWN_FRAMES;
                npc.bow = (t + 1 < done).then_some(t + 1);
            }
        }
        let mut moves: Vec<(usize, f32, f32, Direction)> = Vec::new();
        // NPC steps that began on tall grass this frame (M995): the rustle is
        // spawned after the loop, where `self` is free again.
        let mut rustles: Vec<(usize, i32, i32, (i32, i32))> = Vec::new();
        let mut objects: Option<[Option<ObjectCollisionSample>; 16]> = None;

        // AnimateSprites runs allocated Sprite slots in ascending order.
        // ObjectEvent order and the template vector can differ after holes,
        // addobject, camera allocation and ReturnToField sprite recreation.
        let mut npc_order_buf = [(0u8, 0usize, 0usize); 16];
        let mut npc_order_len = 0usize;
        for (slot, owner) in self.object_slots.iter().enumerate() {
            if let Some(ObjectSlotOwner::Npc(i)) = owner {
                if let Some(sprite) = self.object_sprite_ids[slot] {
                    npc_order_buf[npc_order_len] = (sprite, slot, *i);
                    npc_order_len += 1;
                }
            }
        }
        let npc_order = &mut npc_order_buf[..npc_order_len];
        npc_order.sort_unstable_by_key(|&(sprite, _, _)| sprite);
        for &(_, slot, i) in npc_order.iter() {
            let npc = &mut self.npcs[i];
            if !npc.active || npc.frozen_frame.is_some() || is_held(i) { continue; }
            if npc.first_dock_pending {
                npc.first_dock_pending = false;
                npc.cooldown = Self::first_dock(npc.movement, &mut self.rng);
                // Look/Face Step2 and Rotate Step1 return FALSE after setting
                // their full delay. Wander Step2 continues into Step3 once;
                // first_dock already accounts for that initial decrement.
                // Walking loops initialize and start their action this frame.
                let fixed_face = matches!(npc.movement_type.as_str(),
                    "MOVEMENT_TYPE_FACE_UP" | "MOVEMENT_TYPE_FACE_DOWN"
                    | "MOVEMENT_TYPE_FACE_LEFT" | "MOVEMENT_TYPE_FACE_RIGHT");
                if fixed_face || npc.movement.rom_movement_delay() {
                    // The first FaceDirection action releases the previous tile even
                    // if the sprite was recreated in the middle of a scripted walk.
                    let coordinates = &mut self.object_coordinates[slot];
                    coordinates.still();
                    if let Some(elevation) = &mut npc.elevation {
                        elevation.previous_coords = firered_data::object_coordinates::ObjectCoordinates::port(coordinates.current);
                    }
                    Self::record_quest_log_npc_action(&mut self.quest_log_recording,npc,
                        Self::saved_direction(npc.facing),quest_log_locked);
                    npc.face_animation(&self.vars);
                    continue;
                }
            }
            // The wander trio's own moves are paced by the ROM's draws (a
            // `gMovementDelaysMedium` dock, and a direction from its own
            // table); the walking loops keep the port's arithmetic.
            let wanderer = matches!(
                npc.movement,
                NpcMovement::WanderAround | NpcMovement::WanderVertical | NpcMovement::WanderHorizontal
            );
            // WalkSlower moves on even native tDelay only; all other normal
            // AI walks retain the existing one-pixel-per-callback cadence.
            if let Some((tx, ty)) = npc.walking_to {
                let (nx, ny, arrived) = Self::npc_step_pixel(npc, tx, ty);
                let (x, y) = ((tx * MT) as f32, (ty * MT) as f32);
                if arrived {
                    npc.update_ground_elevation(&self.map, &self.events, &self.registry, (tx, ty), Some((tx, ty)));
                    if npc.elevation.as_ref().is_some_and(|e|!e.fixed_priority) {
                        if let Some(slot)=self.object_slots.iter().position(|o|*o==Some(ObjectSlotOwner::Npc(i))) {
                            self.fixed_sprite_priorities[slot]=None;
                        }
                    }
                    npc.animation.paused = true;
                    npc.walking_to = None;
                    let slower=npc.slow_walk_elapsed.take().is_some();
                    if self.object_slots[slot] == Some(ObjectSlotOwner::Npc(i)) {
                        self.object_movement_coords[slot] = None;
                        let behavior=virtual_grid_behavior(&self.map,&self.events,&self.registry,tx,ty) as u8;
                        self.object_coordinates[slot].set_port_pair((tx,ty),(tx,ty));
                        self.object_ground[slot].request_finish(false);
                        self.object_ground[slot].pass(firered_data::object_ground::Phase::Finish,behavior,behavior,0);
                        if let Some(e)=npc.elevation.as_mut() {let g=self.object_ground[slot];e.update_behaviors(g.current_behavior.into(),g.previous_behavior.into());}
                        if let Some(objs) = objects.as_mut() {
                            objs[slot] = Some(ObjectCollisionSample { owner:ObjectSlotOwner::Npc(i),
                                current:(tx,ty),previous:(tx,ty),elevation:npc.elevation.as_ref().map(|e| e.current) });
                        }
                    }
                    npc.px = x;
                    npc.py = y;
                    // Normal's 16 callbacks consume half the 32-frame anim;
                    // Slower consumes both legs, so its next step keeps the
                    // starting leg (SetStepAnimHandleAlternation at cmd1/3).
                    if !slower {npc.walk_parity = !npc.walk_parity;}
                    if wanderer {
                        // Step6 sets Step1 and returns FALSE. The next sprite
                        // callback executes Face -> Step2 -> first delay tick;
                        // do not spend that callback or its RNG draw here.
                        npc.wander_needs_dock=true;
                        npc.cooldown=0;
                        continue;
                    } else {
                        // The walking loops dock nothing at all: their Step3
                        // hands back to Step1 (`MovementType_WalkBackAndForth_Step3`,
                        // :3873-3885, and `MovementType_WalkSequence_Step2`,
                        // :3935-3944) — but the chain stops there for this
                        // frame, so the next Step1/2/3, and the action's first
                        // pixel with them, is the *next* frame's (:5110-5125).
                        npc.cooldown = 0;
                        continue;
                    }
                } else {
                    npc.px = nx;
                    npc.py = ny;
                    moves.push((i, nx, ny, npc.facing));
                    continue;
                }
            }
            if npc.wander_needs_dock {
                npc.wander_needs_dock=false;
                Self::record_quest_log_npc_action(&mut self.quest_log_recording,npc,
                    Self::saved_direction(npc.facing),quest_log_locked);
                npc.face_animation(&self.vars);
                if wanderer {npc.cooldown=Self::DELAYS_MEDIUM[self.rng.next(4) as usize];}
            }
            // Step4's sight question (`ObjectEventIsTrainerAndCloseToPlayer` +
            // `TryGetTrainerEncounterDirection` with the type's own mask),
            // asked once: it is both Step3's early wake and Step4's facing.
            let encounter = npc.movement.encounter_mask().and_then(|mask| {
                Self::trainer_encounter_direction(npc, (ptx, pty), dashing, mask)
            });
            if npc.cooldown > 0 {
                // The Step3 of every type with a sight branch — LOOK_AROUND
                // (:3044-3052) and each FACE_*_AND_* (:3259, :3311, :3363,
                // :3415, :3467, :3519, :3571, :3623, :3675, :3727, and the
                // Rotate pair at :3772/:3816) — is
                // `WaitForMovementDelay(sprite) ||
                // ObjectEventIsTrainerAndCloseToPlayer(objectEvent)`: a dashing
                // player inside the box ends the dock early. Nothing clears
                // `tDelay` — Step2's next `SetMovementDelay` overwrites it
                // (:9154-9157, used at :3036/:3252/:3304/…) — so the frames
                // still owed are dropped and the turn below takes a fresh dock.
                // The ROM's `while (callback(...))` chain (:5110-5125) runs
                // Step3→Step4→Step1→Step2 in that same frame (the face action
                // is instant, :5285-5289), so this is one turn per frame for as
                // long as the runner stays in the box.
                //
                // The dock itself is `SetMovementDelay(sprite, d)` (:9154-9157),
                // counted down by `WaitForMovementDelay` (:9159-9167) as
                // `tDelay--` and *then* `tDelay == 0`: the decrement *is* the
                // test, so a dock of `d` set on frame N turns on frame N + d —
                // the last frame the dock is owed is the turn's own.
                let last_dock_frame = npc.movement.rom_movement_delay() && npc.cooldown == 1;
                if !last_dock_frame && encounter.is_none() {
                    npc.cooldown -= 1;
                    if npc.walk_in_place && npc.cooldown == 0 {
                        npc.animation.paused = true;
                        // The refused step's own beat is spent, and it was a
                        // step's worth of the walk anim: the alternation moves
                        // on with it, so the next beat (or walk) leads with the
                        // other leg (`SetStepAnimHandleAlternation`, :4747-4764,
                        // advances the anim command index the same way a
                        // completed step does).
                        npc.walk_parity = !npc.walk_parity;
                    }
                    continue;
                }
            }
            let dir = match npc.movement {
                // `MovementType_WanderAround_Step4` (:2735-2748) and the axis
                // pairs (:3108-3120, :3177-3189) draw the direction from the
                // type's own table — `directions[Random() & 3]` over
                // `gStandardDirections`, `& 1` over the pair — off the
                // shared Random stream (`rng`).
                NpcMovement::WanderAround => {
                    let k = self.rng.next(4) as usize;
                    STANDARD_DIRECTIONS[k]
                }
                NpcMovement::WanderVertical => {
                    let k = self.rng.next(2) as usize;
                    UP_AND_DOWN_DIRECTIONS[k]
                }
                NpcMovement::WanderHorizontal => {
                    let k = self.rng.next(2) as usize;
                    LEFT_AND_RIGHT_DIRECTIONS[k]
                }
                // `MovementType_LookAround` (src/event_object_movement.c:
                // 3017-3066): Step4 turns the object to
                // `directions[Random() & 3]` over `gStandardDirections`
                // (data/object_events/movement_type_func_tables.h:183) and Step2
                // docks it `gMovementDelaysMedium[Random() & 3]` frames
                // (`{32, 64, 96, 128}`, :679, used at :3037) before the next
                // turn. The turn is the `MOVEMENT_ACTION_FACE_*` pair
                // (`{MovementAction_FaceX_Step0, MovementAction_PauseSpriteAnim}`,
                // movement_action_func_tables.h:638-656): it only sets the
                // direction and its still frame (`FaceDirection`, :5276-5283),
                // so one tick can carry both — turn, then dock (`cooldown`; the
                // spawn cooldown stands in for the ROM's first dock).
                NpcMovement::LookAround => {
                    // Step4 asks `TryGetTrainerEncounterDirection(objectEvent,
                    // RUNFOLLOW_ANY)` first (:3059-3061): a sight trainer with
                    // a dashing player inside his box turns to face that
                    // player, and only a `DIR_NONE` answer draws.
                    match encounter {
                        Some(d) => npc.set_facing(d),
                        None => {
                            let k = self.rng.next(4) as usize;
                            npc.set_facing(STANDARD_DIRECTIONS[k]);
                        }
                    }
                    // Step2's own draw, waited out by `WaitForMovementDelay`.
                    let k = self.rng.next(4) as usize;
                    npc.cooldown = Self::DELAYS_MEDIUM[k];
                    Self::record_quest_log_npc_action(&mut self.quest_log_recording,npc,
                        Self::saved_direction(npc.facing),quest_log_locked);
                    npc.face_animation(&self.vars);
                    continue; // just turn this tick
                }
                // `MovementType_Face*And*` (src/event_object_movement.c:
                // 3232-3751): the same shape as LOOK_AROUND with the type's own
                // tables — Step4's `directions[Random() & 1]` for a pair and
                // `directions[Random() & 3]` for a trio (the trio tables repeat
                // a facing, so it is the table that carries the weights), then
                // Step2 docks it (`gMovementDelaysMedium` for the two axis
                // pairs, `gMovementDelaysShort` for the diagonals and trios).
                NpcMovement::FaceAnd(spec) => {
                    match encounter {
                        Some(d) => npc.set_facing(d),
                        None => {
                            let k = self.rng.next(spec.table.len() as u32) as usize;
                            npc.set_facing(spec.table[k]);
                        }
                    }
                    let delays = if spec.short_dock {
                        Self::DELAYS_SHORT
                    } else {
                        Self::DELAYS_MEDIUM
                    };
                    let k = self.rng.next(4) as usize;
                    npc.cooldown = delays[k];
                    Self::record_quest_log_npc_action(&mut self.quest_log_recording,npc,
                        Self::saved_direction(npc.facing),quest_log_locked);
                    npc.face_animation(&self.vars);
                    continue; // just turn this tick
                }
                // `MovementType_Rotate*_Step3` (:3781-3790, :3825-3843): the
                // encounter direction first, else the cycle's own next facing;
                // the dock is the flat 48 Step1 set, so nothing comes off the
                // stream.
                NpcMovement::Rotate { clockwise } => {
                    match encounter {
                        Some(d) => npc.set_facing(d),
                        None => npc.set_facing(NpcMovement::rotated(npc.facing, clockwise)),
                    }
                    npc.cooldown = 48;
                    Self::record_quest_log_npc_action(&mut self.quest_log_recording,npc,
                        Self::saved_direction(npc.facing),quest_log_locked);
                    npc.face_animation(&self.vars);
                    continue; // just turn this tick
                }
                // `MovementType_WalkBackAndForth_Step1/2` (:3848-3885): one leg
                // at a time, the same leg until a refusal — home on the way
                // *back* resets the sequence to leg 0 (:3868-3872), and the
                // range's refusal turns the object around (:3874-3881).
                NpcMovement::BackAndForth(initial) => {
                    if npc.back_forth_leg.is_none() {
                        npc.back_forth_leg = Some(initial);
                    }
                    let leg = npc.back_forth_leg.unwrap_or(initial);
                    if leg != initial && npc.tile() == npc.home {
                        npc.back_forth_leg = Some(initial);
                    }
                    npc.back_forth_leg.unwrap_or(initial)
                }
                // The `WALK_SEQUENCE_*` family walks its own `g*Directions`
                // route (`MoveNextDirectionInSequence`, :3909-3933): leg
                // `directionSequenceIndex`, home on the last leg resetting to
                // leg 0 (:3914-3915). The index only moves on a refusal, and the
                // type's own `_Step1` skips its home leg (:3949-4261) before the
                // entry is read.
                NpcMovement::Route => {
                    if npc.route.is_empty() {
                        continue;
                    }
                    if npc.route_idx == 3 && npc.tile() == npc.home {
                        npc.route_idx = 0;
                    }
                    if let Some((k, axis)) = NpcMovement::route_shortcut(&npc.route) {
                        // The wrapper's own `initialCoords.<axis> ==
                        // currentCoords.<axis>` — the object is at rest here, so
                        // its tile is the whole story.
                        let home = match axis {
                            Axis::X => npc.tile().0 == npc.home.0,
                            Axis::Y => npc.tile().1 == npc.home.1,
                        };
                        if npc.route_idx == k && home {
                            npc.route_idx = k + 1;
                        }
                    }
                    npc.route[npc.route_idx % npc.route.len()]
                }
                _ => continue, // fixed facing: unmoving
            };
            if objects.is_none() {
                objects = Some(self.object_collision_samples());
            }
            let npc = &mut self.npcs[i];
            let objs = objects.as_mut().unwrap();
            let (hx, hy) = (npc.home.0, npc.home.1);
            // Range limit (0 range = free in that axis) —
            // `IsCoordOutsideObjectEventMovementRange` (:4861-4883) is one of
            // `GetCollisionAtCoords`' own refusals (:4830-4844).
            let limit = |pos: i32, home: i32, r: i32| r == 0 || (pos - home).abs() <= r;
            let mut dir = dir;
            let mut redone = false;
            loop {
                let (dx, dy) = match dir {
                    Direction::Down => (0, 1),
                    Direction::Up => (0, -1),
                    Direction::Left => (-1, 0),
                    Direction::Right => (1, 0),
                };
                let (tx, ty) = (npc.tile().0 + dx, npc.tile().1 + dy);
                let in_range = limit(tx, hx, npc.range.0) && limit(ty, hy, npc.range.1);
                let collides = self.map.is_blocked(tx, ty)
                    || npc.elevation.as_ref().is_some_and(|e| e.mismatches_tile(virtual_grid_elevation(&self.map, &self.events, &self.registry, tx, ty)))
                    || objs.iter().flatten().any(|o| o.blocks(ObjectSlotOwner::Npc(i),
                        npc.elevation.as_ref().map(|e| e.current), (tx, ty)));
                if in_range && !collides {
                    npc.set_facing(dir);
                    let from = npc.tile();
                    npc.update_ground_elevation(&self.map, &self.events, &self.registry, (tx, ty), Some(from));
                    if npc.elevation.as_ref().is_some_and(|e|!e.fixed_priority) {
                        if self.object_slots[slot] == Some(ObjectSlotOwner::Npc(i)) {
                            self.fixed_sprite_priorities[slot]=None;
                        }
                    }
                    npc.walking_to = Some((tx, ty));
                    let action = if npc.movement_type=="MOVEMENT_TYPE_WANDER_AROUND_SLOWER" {0x08} else {0x10};
                    Self::record_quest_log_npc_action(&mut self.quest_log_recording,npc,
                        action+Self::saved_direction(dir),quest_log_locked);
                    npc.walk_animation(firered_data::movement::Speed::Normal, &self.vars);
                    npc.slow_walk_elapsed = (npc.movement_type=="MOVEMENT_TYPE_WANDER_AROUND_SLOWER").then_some(0);
                    if self.object_slots[slot] == Some(ObjectSlotOwner::Npc(i)) {
                        self.object_movement_coords[slot] = Some(((tx,ty),from));
                        let current_behavior=virtual_grid_behavior(&self.map,&self.events,&self.registry,tx,ty) as u8;
                        let previous_behavior=virtual_grid_behavior(&self.map,&self.events,&self.registry,from.0,from.1) as u8;
                        self.object_coordinates[slot].set_port_pair((tx,ty),from);
                        self.object_ground[slot].request_begin(false);
                        self.object_ground[slot].pass(firered_data::object_ground::Phase::Begin,current_behavior,previous_behavior,0);
                        if let Some(e)=npc.elevation.as_mut() {let g=self.object_ground[slot];e.update_behaviors(g.current_behavior.into(),g.previous_behavior.into());}
                        objs[slot] = Some(ObjectCollisionSample { owner:ObjectSlotOwner::Npc(i),
                            current:(tx,ty),previous:from,elevation:npc.elevation.as_ref().map(|e| e.current) });
                    }
                    // A wanderer's step into tall grass rustles it exactly like
                    // the player's (the ROM runs the same ground-effect pass for
                    // every object event, M995) — queued here because the NPCs
                    // are borrowed mutably.
                    if Self::is_tall_grass_behavior(virtual_grid_behavior(&self.map,&self.events,&self.registry,tx, ty) as u8 as u16) {
                        rustles.push((i, tx, ty, (npc.tile().0, npc.tile().1)));
                    }
                    npc.cooldown = 0;
                    // The leg is the rhythm's own and a pause keeps it: the
                    // object event's sprite stays on the still its last step
                    // left, which `SetStepAnimHandleAlternation` maps to the
                    // other leg (M998 §1 measured it on the player; nothing in
                    // the NPC's own path re-seats the anim).
                    npc.walk_in_place = false;
                    // …and the step's *first pixel* is this frame's: the ROM's
                    // `while (callback(...))` chain (:5110-5125) runs the type's
                    // Step1/2/3 and then the action's own Step0 → Step1 in one
                    // frame (`MovementAction_WalkNormalDown_Step0` calls its
                    // Step1, :5649-5653), whose `NpcTakeStep` spends the first
                    // of the metatile's sixteen pixels right there (:8933-8946).
                    // So a tile is sixteen frames, with no setup frame between
                    // the decision and the step (M976 read Step2's "sets the
                    // action" as one).
                    let (nx, ny, _) = Self::npc_step_pixel(npc, tx, ty);
                    npc.px = nx;
                    npc.py = ny;
                    moves.push((i, nx, ny, npc.facing));
                    break;
                }
                if !in_range && !redone && !wanderer {
                    // `COLLISION_OUTSIDE_RANGE` (:3874-3881 for the back-and-
                    // forth pair, :3919-3926 for a route): the leg advances —
                    // the back-and-forth pair turns around, the sequence reads
                    // its next route entry — and the new way is tried in the
                    // same frame.
                    redone = true;
                    match npc.movement {
                        NpcMovement::BackAndForth(_) => {
                            let leg = npc.back_forth_leg.unwrap_or(dir);
                            dir = opposite(leg);
                            npc.back_forth_leg = Some(dir);
                        }
                        NpcMovement::Route => {
                            npc.route_idx = (npc.route_idx + 1) % npc.route.len().max(1);
                            dir = npc.route[npc.route_idx % npc.route.len()];
                        }
                        _ => {}
                    }
                    continue;
                }
                if wanderer {
                    // `MovementType_WanderAround_Step4` (:2735-2748) has
                    // already faced the drawn direction and sends the object
                    // back to Step1 on a refusal: the walk loop draws the
                    // *next* dock right there (`SetMovementDelay`, :2716) —
                    // one frame's turn, no step. The frame is stored short by
                    // one, because Step3's first `WaitForMovementDelay`
                    // decrement shares that same frame (:2708-2729) and the
                    // countdown block above has already run for it.
                    npc.set_facing(dir);
                    npc.cooldown = Self::DELAYS_MEDIUM[self.rng.next(4) as usize] - 1;
                    Self::record_quest_log_npc_action(&mut self.quest_log_recording,npc,
                        Self::saved_direction(npc.facing),quest_log_locked);
                    npc.face_animation(&self.vars);
                } else {
                    // Any other refusal plays the object's own
                    // `GetWalkInPlaceNormalMovementAction` (:3884, :3928): a
                    // sixteen-frame step on the spot (`walk_in_place_*_normal`
                    // is the same sixteen frames, src/field_player_avatar.c:
                    // 1432), the leg left where it was — and the sprite plays
                    // it (`InitMoveInPlace`'s seek, :6133-6140), which is what
                    // `npc_frame` reads this flag for. Its own first frame is
                    // this one: the action's Step0 calls Step1 (:6185-6190) and
                    // `data[3]` is 16 → 15 right here, so the counter is stored
                    // one short — the same rule `first_dock` documents for the
                    // wander trio's first dock.
                    npc.set_facing(dir);
                    npc.cooldown = PLAYER_WALK_IN_PLACE_FRAMES - 1;
                    npc.walk_in_place = true;
                    Self::record_quest_log_npc_action(&mut self.quest_log_recording,npc,
                        0x25+Self::saved_direction(npc.facing),quest_log_locked);
                    npc.walk_animation(firered_data::movement::Speed::Normal, &self.vars);
                }
                break;
            }
        }
        // Apply all moves (borrow-free).
        for (i, nx, ny, facing) in moves {
            let n = &mut self.npcs[i];
            n.px = nx;
            n.py = ny;
            n.set_facing(facing);
        }
        for (i, tx, ty, from) in rustles {
            self.spawn_grass_rustle(tx, ty, from, RustleOwner::Npc(i), false);
        }
    }

}
