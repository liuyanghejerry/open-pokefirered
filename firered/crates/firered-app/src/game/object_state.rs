use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ObjectSlotOwner { Player, Npc(usize), Camera(usize) }

/// Resource identities, independent of ObjectEvent's 16 physical slots and
/// framebuffer draw ordering. Other field effects still need to join this pool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FieldSpriteOwner { Object(usize), CameraHelper, WarpArrow, TallGrass, Dust, Shadow, Ground, SsAnne, FlyBird, Picture(field_picture_game::Kind) }

#[derive(Clone, Debug)]
pub(super) struct CameraEventState {
    pub(super) active: bool,
    pub(super) map: String,
    pub(super) home: (i32, i32),
    pub(super) position: (f32, f32),
    pub(super) current: (i32, i32),
    pub(super) facing: Direction,
    pub(super) facing_locked: bool,
    pub(super) inanimate: bool,
    pub(super) elevation: Option<firered_data::field_objects::FieldElevationSnapshot>,
    pub(super) ground_spawn_pending: bool,
    pub(super) sprite_y2: i16,
    pub(super) animation: firered_data::object_animation::ObjectAnimation,
    pub(super) animation_advanced: bool,
    pub(super) animation_initialized: bool,
    pub(super) animation_pause_before_freeze: Option<bool>,
    pub(super) animation_error: Option<firered_data::object_animation::AnimationError>,
}

impl CameraEventState {
    pub(super) fn reset_animation(&mut self) {
        self.sprite_y2=0;
        self.animation = firered_data::object_animation::ObjectAnimation::default();
        if !self.inanimate { self.animation.start(self.animation_direction()); }
        self.animation_advanced = false;
        self.animation_initialized = false;
        self.animation_pause_before_freeze = None;
        self.animation_error = None;
    }

    pub(super) fn animation_direction(&self) -> u8 {
        match self.facing { Direction::Down => 0, Direction::Up => 1,
            Direction::Left => 2, Direction::Right => 3 }
    }

    pub(super) fn select_animation(&mut self, base: u8, alternate: bool,
        vars: &firered_data::vars::VarStore) {
        let id = firered_data::object_graphics::ObjectGraphics::shared()
            .num("OBJ_EVENT_GFX_YOUNGSTER").expect("native camera graphics");
        let tables = firered_data::object_animation::ObjectAnimations::shared();
        self.animation_initialized = true;
        self.animation_error = self.animation.set_step(tables, tables.table_for_graphics(id,vars),
            base + self.animation_direction(),self.inanimate,alternate,false).err();
    }

    pub(super) fn face_animation(&mut self, vars: &firered_data::vars::VarStore) {
        self.select_animation(4,false,vars);
        self.animation.paused = true;
    }

    pub(super) fn walk_animation(&mut self, speed: firered_data::movement::Speed,
        vars: &firered_data::vars::VarStore) {
        use firered_data::movement::Speed;
        let base = match speed { Speed::Fast | Speed::Fast2 => 8,
            Speed::Faster => 12, Speed::Fastest => 16, _ => 4 };
        self.select_animation(base,true,vars);
        self.animation.paused = false;
    }

    pub(super) fn advance_animation(&mut self, vars: &firered_data::vars::VarStore) {
        // SpawnCameraObject uses MOVEMENT_TYPE_FACE_DOWN, not INVISIBLE AI.
        // Its ordinary callback first executes a face action; held actions
        // take precedence and initialize their own animation instead.
        if !self.animation_initialized && self.animation_pause_before_freeze.is_none() {
            self.face_animation(vars);
        }
        static YOUNGSTER_GFX: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
        let id = *YOUNGSTER_GFX.get_or_init(|| {
            firered_data::object_graphics::ObjectGraphics::shared()
                .num("OBJ_EVENT_GFX_YOUNGSTER")
                .expect("native camera graphics")
        });
        let tables = firered_data::object_animation::ObjectAnimations::shared();
        if let Err(error) = tables.program_for_graphics(id, vars, self.animation.number)
            .and_then(|program|self.animation.advance(program,false)) {
            self.animation_error = Some(error);
        }
        self.animation_advanced = true;
    }

    pub(super) fn update_ground_elevation(&mut self, map: &GameMap, events: &MapEvents, registry: &MapRegistry,
        from: Option<(i32, i32)>) {
        let Some(state) = &mut self.elevation else { return; };
        if let Some(previous) = from { state.previous_coords = previous; }
        state.update(virtual_grid_elevation(map, events, registry, self.current.0, self.current.1),
            virtual_grid_elevation(map, events, registry, state.previous_coords.0, state.previous_coords.1));
    }
}

/// heldMovementActive remains true when heldMovementFinished becomes true.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum HeldMovement { Running, Finished }

#[derive(Debug)]
pub(super) struct VsSeekerTask {
    pub(super) visible: Vec<(usize, usize, String)>,
    pub(super) gathered: Vec<(usize, String, u8)>,
    pub(super) flow: vs_seeker::Flow,
    pub(super) accepted: Vec<(String, u8, firered_data::trainer_idle::Kind)>,
    pub(super) response: u8,
    pub(super) wait_slot: Option<usize>,
}

impl std::ops::Deref for VsSeekerTask {
    type Target=vs_seeker::Flow;
    fn deref(&self)->&Self::Target {&self.flow}
}
impl std::ops::DerefMut for VsSeekerTask {
    fn deref_mut(&mut self)->&mut Self::Target {&mut self.flow}
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ScriptMovementRegistration { pub(super) object_slot: usize, pub(super) finished: bool }

pub(crate) struct MovementTask {
    /// Index into `FireRedGame::npcs`; `None` drives the player — or, with
    /// `camera`, the scene's own camera object.
    pub(super) target: Option<usize>,
    /// `applymovement LOCALID_CAMERA`: the run drives `FireRedGame::camera_object`
    /// (an initially invisible object with position and facing), which
    /// is what `SpawnCameraObject`'s pans are (M757).
    pub(super) camera: bool,
    pub(super) camera_event: Option<usize>,
    /// A ScriptMovement run, distinct from a single engine-held action.
    pub(super) scripted: bool,
    pub(super) object_slot: Option<(usize, u64, u64)>,
    pub(super) script_slot: Option<usize>,
    pub(super) seq: Vec<firered_data::movement::Instruction>,
    pub(super) cursor: usize,
    /// Frames the current instruction still needs (walks and delays).
    pub(super) timer: u32,
    /// NPC walk interpolation: from-px, from-py, to-px, to-py, frames, done.
    pub(super) lerp: Option<(f32, f32, f32, f32, u32, u32)>,
    /// The first instruction is begun on the task's first tick.
    pub(super) started: bool,
    /// Completion of this issued action survives the player field controller
    /// clearing held flags before the next ScriptMovement task pass.
    pub(super) action_finished: bool,
    /// A `waitmovement` is watching this task (the cutscene queue holds
    /// while it runs).
    pub(super) waited: bool,
    /// A jump in flight: its arc, the mid-air turn, and the direction it faces
    /// on landing.
    pub(super) jump: Option<(firered_data::movement::JumpDistance, Option<Direction>)>,
}

impl MovementTask {
    /// ObjectEventClearHeldMovement clears the active action, not its script.
    /// Native ScriptMovement_TakeStep already advanced its script pointer when
    /// it issued that action. Our cursor advances on landing instead, so skip
    /// exactly the issued action and start the next one on the next task tick.
    pub(super) fn clear_held_action(&mut self) {
        if self.started {
            self.cursor += 1;
            self.started = false;
        }
        self.timer = 0;
        self.action_finished = false;
        self.lerp = None;
        self.jump = None;
    }

    pub(super) fn new(target: Option<usize>, seq: Vec<firered_data::movement::Instruction>) -> Self {
        Self {
            target,
            camera: false,
            camera_event: None,
            scripted: false,
            object_slot: None,
            script_slot: None,
            seq,
            cursor: 0,
            timer: 0,
            lerp: None,
            started: false,
            action_finished: false,
            waited: false,
            jump: None,
        }
    }

    /// A run against the scene's camera object (`applymovement
    /// LOCALID_CAMERA`, `SpawnCameraObject`).
    pub(super) fn camera(seq: Vec<firered_data::movement::Instruction>) -> Self {
        let mut task = Self::new(None, seq);
        task.camera = true;
        task
    }

    pub(super) fn owner(&self) -> ObjectSlotOwner {
        if self.camera { ObjectSlotOwner::Camera(self.camera_event.unwrap_or(0)) }
        else { self.target.map(ObjectSlotOwner::Npc).unwrap_or(ObjectSlotOwner::Player) }
    }

    /// One tile of a walk / slide / run: the NPC is interpolated by the task
    /// (`movement.c`'s `NpcTakeStep`), the player's step is the actor's own
    /// (`player_script_dir`). `legs` wears the step frames (`script_step`);
    /// a slide does not, a jump is in the air.
    pub(super) fn start_step(&mut self, game: &mut FireRedGame, dir: firered_data::movement::Dir, frames: u32, legs: bool) {
        use firered_data::movement::Dir;
        let (dx, dy) = match dir {
            Dir::Down => (0, 1),
            Dir::Up => (0, -1),
            Dir::Left => (-1, 0),
            Dir::Right => (1, 0),
        };
        self.timer = frames;
        let d = match dir {
            Dir::Down => Direction::Down,
            Dir::Up => Direction::Up,
            Dir::Left => Direction::Left,
            Dir::Right => Direction::Right,
        };
        if !self.camera {
            if let Some(slot) = game.object_slot_for(self.owner()) {
                let from = Self::tile_of(game, self.target);
                game.object_movement_coords[slot] = Some(((from.0 + dx, from.1 + dy), from));
                let owner = self.target.map_or(RustleOwner::Player, RustleOwner::Npc);
                game.spawn_grass_rustle(from.0 + dx, from.1 + dy, from, owner, false);
            }
        }
        if self.camera {
            let Some(i) = self.camera_event else { return; };
            game.set_camera_event_facing(i, d);
            let speed = match self.seq.get(self.cursor) {
                Some(firered_data::movement::Instruction::Walk { speed,.. }) => *speed,
                Some(firered_data::movement::Instruction::Slide(_)) => firered_data::movement::Speed::Fastest,
                _ => firered_data::movement::Speed::Fast,
            };
            game.camera_events[i].walk_animation(speed,&game.vars);
            if matches!(self.seq.get(self.cursor),Some(firered_data::movement::Instruction::PlayerRun(_) | firered_data::movement::Instruction::PlayerRunSlow(_))) {
                game.camera_events[i].select_animation(20,true,&game.vars);
            }
            let (fx, fy) = game.camera_events[i].position;
            let from = game.camera_events[i].current;
            game.camera_events[i].current.0 += dx;
            game.camera_events[i].current.1 += dy;
            game.camera_events[i].update_ground_elevation(&game.map, &game.events, &game.registry, Some(from));
            game.begin_object_ground_step(ObjectSlotOwner::Camera(i),game.camera_events[i].current,from,false);
            game.refresh_object_priority_after_ground(ObjectSlotOwner::Camera(i));
            self.lerp = Some((
                fx,
                fy,
                fx + (dx * MT) as f32,
                fy + (dy * MT) as f32,
                frames,
                0,
            ));
            // Native CameraUpdate refreshes the field objects when the
            // followed sprite begins a tile step, including camera pans.
            if game.camera_locked && game.camera_event == Some(i) { game.respawn_objects(); }
            return;
        }
        match self.target {
            Some(i) => {
                let (x, y) = Self::tile_of(game, Some(i));
                // The step frames: `NpcTakeStep`'s own sprite anim
                // (`SetSpriteDataForNormalStep` + the walk anims,
                // src/event_object_movement.c:8857-8946) — `npc_frame` wears
                // them while `script_step` is up, at the leg the walk rhythm is
                // on. The step *spends* that leg when it lands (see
                // `MovementTask::advance`), so chained steps alternate like the
                // field's own.
                if let Some(n) = game.npcs.get_mut(i) {
                    if legs {
                        n.script_step = true;
                    }
                    let speed = match self.seq.get(self.cursor) {
                        Some(firered_data::movement::Instruction::Walk { speed, .. }) => *speed,
                        Some(firered_data::movement::Instruction::Slide(_)) => firered_data::movement::Speed::Fastest,
                        _ => firered_data::movement::Speed::Fast,
                    };
                    n.walk_animation(speed, &game.vars);
                    if matches!(self.seq.get(self.cursor), Some(firered_data::movement::Instruction::PlayerRun(_) | firered_data::movement::Instruction::PlayerRunSlow(_))) {
                        n.select_step_animation(20, true, &game.vars);
                    }
                }
                self.lerp = Some((
                    (x * MT) as f32,
                    (y * MT) as f32,
                    ((x + dx) * MT) as f32,
                    ((y + dy) * MT) as f32,
                    frames,
                    0,
                ));
            }
            None => {
                // The player's scripted walk is the *same* lerp an NPC's runs:
                // `applymovement` hands any object — the player included — the
                // same held movement action (`ScriptMovement_TakeStep`,
                // src/script_movement.c:202-226), whose pixels come off the
                // action's own speed (`UpdateWalk*Anim`, src/event_object_
                // movement.c:8959-9019). The field must not walk it too, so
                // `player_script_dir` stays off and `buttons_off` swallows the
                // pad instead.
                let speed=match self.seq.get(self.cursor) {
                    Some(firered_data::movement::Instruction::Walk{speed,..})=>*speed,
                    Some(firered_data::movement::Instruction::Slide(_))=>firered_data::movement::Speed::Fastest,
                    _=>firered_data::movement::Speed::Fast,
                };
                game.walk_player_animation(speed,matches!(self.seq.get(self.cursor),Some(firered_data::movement::Instruction::PlayerRun(_) | firered_data::movement::Instruction::PlayerRunSlow(_))));
                let (px, py) = (game.actor.px(), game.actor.py());
                self.lerp = Some((
                    px,
                    py,
                    px + (dx * MT) as f32,
                    py + (dy * MT) as f32,
                    frames,
                    0,
                ));
            }
        }
    }

    /// Whether this task is the player's own scripted walk (an
    /// `applymovement LOCALID_PLAYER` run): the executor's lerp, with no jump
    /// arc under it and no camera object.
    pub(super) fn player_walk(&self) -> bool {
        self.target.is_none() && !self.camera && self.jump.is_none()
    }

    /// The `walk_in_place_*` the task is on right now, if that is its current
    /// instruction: the beat's own clock, `(left, total)` frames
    /// (`InitMoveInPlace`'s duration, src/event_object_movement.c:6133-6140 —
    /// `timer` counts it down once `begin` has run, and reads 0 on the frame
    /// the task is created).
    pub(super) fn in_place_left(&self) -> Option<(u32, u32)> {
        if self.action_finished { return None; }
        match self.seq.get(self.cursor) {
            Some(firered_data::movement::Instruction::WalkInPlace { speed, .. }) => {
                let total = speed.in_place_frames();
                Some((if self.timer == 0 { total } else { self.timer }, total))
            }
            _ => None,
        }
    }

    #[cfg(test)]
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    #[cfg(test)]
    pub fn target(&self) -> Option<usize> {
        self.target
    }

    pub(super) fn tile_of(game: &FireRedGame, target: Option<usize>) -> (i32, i32) {
        match target {
            Some(i) => game.npcs.get(i).map(|n| n.tile()).unwrap_or((0, 0)),
            None => game.actor.tile(),
        }
    }

    pub(super) fn set_facing(game: &mut FireRedGame, target: Option<usize>, d: Direction) {
        match target {
            Some(i) => {
                if let Some(n) = game.npcs.get_mut(i) {
                    n.set_facing(d);
                }
            }
            None => game.set_player_facing(d),
        }
    }

    /// Start the instruction at the cursor: turns and visibility land at once,
    /// walks interpolate (NPC) or hand the actor a forced direction (player),
    /// delays just wait.
    pub(super) fn begin(&mut self, game: &mut FireRedGame) {
        use firered_data::movement::{Dir, Instruction};
        let Some(instr) = self.seq.get(self.cursor).copied() else {
            self.timer = 0;
            return;
        };
        self.timer = instr.frames();
        if let Some((slot,generation,epoch)) = self.object_slot {
            if epoch == game.object_pool_epoch && generation == game.object_slot_generation[slot] {
                if !matches!(instr, Instruction::StepEnd) {
                    game.object_held[slot] = Some(HeldMovement::Running);
                } else if self.scripted {
                    // ScriptMovement clears the completed action before StepEnd.
                    game.clear_object_held_slot(slot);
                }
            }
        }
        game.ensure_object_ground_spawn(self.owner());
        game.unfreeze_object_animation(self.owner());
        if let Some(i) = self.target {
            if let Some(n) = game.npcs.get_mut(i) {
                // ObjectEventSetHeldMovement unfreezes before issuing an action.
                n.movement_animation_initialized = true;
                // Only a step instruction leaves the step frames on.
                n.script_step = false;
            }
        }
        let facing = |d: Dir| match d {
            Dir::Down => Direction::Down,
            Dir::Up => Direction::Up,
            Dir::Left => Direction::Left,
            Dir::Right => Direction::Right,
        };
        if instr==Instruction::RevealTrainer {return;}
        if let Instruction::Inanimate(disable) = instr {
            game.set_object_inanimate(self.owner(), disable);
            return;
        }
        if let Instruction::FacingLocked(locked) = instr {
            game.set_object_facing_locked(self.owner(), locked);
            return;
        }
        if let Instruction::JumpLandingGroundEffect(enabled) = instr {
            if let Some(slot)=game.object_slot_for(self.owner()) {game.object_jump_landing_disabled[slot]=!enabled;}
            return;
        }
        if let Instruction::FixedPriority(fixed) = instr {
            game.set_object_fixed_priority(self.owner(),fixed,None);
            return;
        }
        if self.camera {
            if let Some(i) = self.camera_event {
                let c = &mut game.camera_events[i];
                c.animation_initialized = true;
            }
            // `SpawnCameraObject` spawns an **invisible** object event
            // (`OBJ_EVENT_GFX_YOUNGSTER` + `invisible = TRUE`): a pan is a run
            // of `walk_*` steps. Facing is still ObjectEvent state even though
            // the sprite starts invisible.
            match instr {
                Instruction::SetVisible(v) => game.set_object_invisible(self.owner(),!v),
                Instruction::Walk { dir, speed } => self.start_step(game, dir, speed.frames(), false),
                Instruction::Slide(dir) => self.start_step(game, dir, firered_data::movement::Speed::Fastest.frames(), false),
                Instruction::PlayerRun(dir) => self.start_step(game, dir, firered_data::movement::Speed::Fast.frames(), false),
                Instruction::PlayerRunSlow(dir) => self.start_step(game, dir, 11, false),
                Instruction::Face(dir) => { if let Some(i) = self.camera_event {
                    let c = &mut game.camera_events[i];
                    if let Some(e) = &mut c.elevation { e.previous_coords = c.current; }
                    if let Some(slot)=game.object_slot_for(ObjectSlotOwner::Camera(i)) {game.object_coordinates[slot].still();}
                    game.set_camera_event_facing(i, facing(dir));
                    game.camera_events[i].face_animation(&game.vars);
                } },
                Instruction::WalkInPlace { dir, speed } => {
                    if let Some(i) = self.camera_event {
                        game.set_camera_event_facing(i,facing(dir));
                        game.camera_events[i].walk_animation(speed,&game.vars);
                    }
                },
                Instruction::Jump { dir, distance, turn } => {
                    let i = self.camera_event.unwrap();
                    let from = game.camera_event_tile(i);
                    game.set_camera_event_facing(i, facing(dir));
                    game.camera_events[i].walk_animation(firered_data::movement::Speed::Normal,&game.vars);
                    game.start_shadow(self.owner(), from, facing(dir), distance.tiles());
                    let (dx, dy) = direction_delta(facing(dir));
                    let (dx, dy) = (i32::from(dx), i32::from(dy));
                    let (x, y) = game.camera_events[i].position;
                    game.camera_events[i].current = (from.0 + dx * i32::from(distance.tiles() != 0),
                        from.1 + dy * i32::from(distance.tiles() != 0));
                    self.jump = Some((distance, turn.map(facing)));
                    self.lerp = Some((x, y, x + (dx * distance.tiles() * MT) as f32,
                        y + (dy * distance.tiles() * MT) as f32, distance.frames(), 0));
                    game.sync_camera_event_view();
                }
                _ => {},
            }
            return;
        }
        match instr {
            Instruction::Face(d) => {
                Self::set_facing(game, self.target, facing(d));
                // FaceDirection shifts previousCoords without triggering a
                // ground pass. WalkInPlace / SetObjectEventDirection do not.
                match self.target {
                    Some(i) => {
                        let current = game.object_slot_for(ObjectSlotOwner::Npc(i))
                            .and_then(|slot| game.object_movement_coords[slot]).map(|(c, _)| c)
                            .or(game.npcs[i].walking_to).unwrap_or_else(|| game.npcs[i].tile());
                        if let Some(e) = &mut game.npcs[i].elevation { e.previous_coords = current; }
                        if let Some(slot)=game.object_slot_for(ObjectSlotOwner::Npc(i)) {game.object_coordinates[slot].still();}
                        game.npcs[i].face_animation(&game.vars);
                    }
                    None => {
                        let current = game.saved_player_position();
                        if let Some(e) = &mut game.player_elevation { e.previous_coords = current; }
                        if let Some(slot)=game.object_slot_for(ObjectSlotOwner::Player) {game.object_coordinates[slot].still();}
                        game.face_player_animation();
                    }
                }
            },
            Instruction::ObstacleBreak { .. } => {
                if let Some(i) = self.target {
                    let n = &mut game.npcs[i];
                    n.obstacle = Some(ObstacleRemoval { phase: 1, delay: 0 });
                    // SetAndStartSpriteAnim selects/Seek(0), not Start/Begin.
                    n.animation.number = 1;
                    n.animation.paused = false;
                    if let Some(id) = n.graphics_id {
                        let tables = firered_data::object_animation::ObjectAnimations::shared();
                        n.animation_error = tables.program(tables.table_for_graphics(id, &game.vars), 1)
                            .and_then(|program| n.animation.seek(program, 0, false)).err();
                    }
                    self.timer = 0; // callback state, not nominal FRAME+blink sum
                }
            }
            Instruction::NurseBow => {
                // `MovementAction_NurseJoyBowDown_Step0`
                // (src/event_object_movement.c:7020-7024): face south and play
                // `sAnim_NurseBow`; the action lives until the anim is done.
                Self::set_facing(game, self.target, Direction::Down);
                if let Some(i) = self.target {
                    if let Some(n) = game.npcs.get_mut(i) {
                        n.bow = Some(0);
                        n.animation.start(20);
                        n.animation.paused = false;
                    }
                }
            }
            Instruction::StartAnimInDirection => {
                if let Some(i) = self.target {
                    let n = &mut game.npcs[i];
                    n.animation.start(n.animation.number);
                    n.animation.paused = false;
                } else if self.camera {
                    if let Some(i) = self.camera_event {
                        let c = &mut game.camera_events[i];
                        c.animation.start(c.animation.number); c.animation.paused = false;
                    }
                } else {
                    game.player_animation.start(game.player_animation.number);
                    game.player_animation.paused = false;
                }
            }
            Instruction::WalkInPlace { dir, speed } => {
                Self::set_facing(game, self.target, facing(dir));
                if let Some(i) = self.target {
                    if let Some(n) = game.npcs.get_mut(i) {
                        n.script_step = true;
                        n.walk_animation(speed, &game.vars);
                    }
                } else {game.walk_player_animation(speed,false);}
                // Neither side flips the alternation here: the beat *wears*
                // the leg the rhythm is on (its own Step0 goes through
                // `SetStepAnimHandleAlternation`, :4747-4764, off the index the
                // last movement left), and it spends it when its clock runs out
                // — see `MovementTask::advance`. Flipping at the start instead
                // would draw the leg the *next* movement is going to take.
            }
            Instruction::FacePlayer => {
                let (px, py) = game.actor.tile();
                let (nx, ny) = Self::tile_of(game, self.target);
                let d = if px < nx {
                    Direction::Left
                } else if px > nx {
                    Direction::Right
                } else if py < ny {
                    Direction::Up
                } else {
                    Direction::Down
                };
                Self::set_facing(game, self.target, d);
                if let Some(i) = self.target { game.npcs[i].face_animation(&game.vars); }
                else {game.face_player_animation();}
            }
            Instruction::FaceAwayPlayer => {
                let (px, py) = game.actor.tile();
                let (nx, ny) = Self::tile_of(game, self.target);
                let d = if px < nx {
                    Direction::Right
                } else if px > nx {
                    Direction::Left
                } else if py < ny {
                    Direction::Down
                } else {
                    Direction::Up
                };
                Self::set_facing(game, self.target, d);
                if let Some(i) = self.target { game.npcs[i].face_animation(&game.vars); }
                else {game.face_player_animation();}
            }
            Instruction::FaceOriginalDirection => {
                if let Some(i) = self.target {
                    let f = game.npcs[i].home_facing;
                    game.npcs[i].set_facing(f);
                    game.npcs[i].face_animation(&game.vars);
                }
            }
            Instruction::Emote(kind) => {
                // `MovementAction_Emote*` starts the `FLDEFF_*_ICON` field
                // effect over the object and lets the sequence run straight
                // on (`src/event_object_movement.c:7068-7100`).
                use firered_data::movement::Emote as Kind;
                let bubble = match kind {
                    Kind::Exclamation => firered_data::emotes::Emote::Exclamation,
                    Kind::Question => firered_data::emotes::Emote::Question,
                    Kind::X => firered_data::emotes::Emote::X,
                    Kind::DoubleExclamation => {
                        firered_data::emotes::Emote::DoubleExclamation
                    }
                    Kind::Smile => firered_data::emotes::Emote::Smile,
                };
                game.raise_emote(self.target, bubble);
            }
            Instruction::SetVisible(v) => {game.set_object_invisible(self.owner(),!v);}
            Instruction::Walk { dir, speed } => {
                Self::set_facing(game, self.target, facing(dir));
                self.start_step(game, dir, speed.frames(), true);
            }
            // `slide_*`: the same move at `MOVE_SPEED_FASTEST` with the sprites
            // held (`MovementAction_Slide*`, src/event_object_movement.c:
            // 6385-6448) — no legs.
            Instruction::Slide(dir) => {
                Self::set_facing(game, self.target, facing(dir));
                self.start_step(
                    game,
                    dir,
                    firered_data::movement::Speed::Fastest.frames(),
                    false,
                );
            }
            // `player_run_*`: `StartRunningAnim` (src/event_object_movement.c:
            // 5333-5337) moves at `MOVE_SPEED_FAST_1` — the actor's own run.
            Instruction::PlayerRun(dir) | Instruction::PlayerRunSlow(dir) => {
                Self::set_facing(game, self.target, facing(dir));
                let frames=if matches!(instr,Instruction::PlayerRunSlow(_)) {11}
                    else {firered_data::movement::Speed::Fast.frames()};
                self.start_step(game, dir, frames, true);
                if self.target.is_none() {
                    game.player_script_run = true;
                }
            }
            // The arc families (`DoJumpSpriteMovement`, src/event_object_
            // movement.c:9089-9121): `distance` tiles over 16 or 32 frames,
            // the sprite lifted by `sJumpY_High` / `sJumpY_Normal`, and the
            // paired in-place jumps turn at the top.
            Instruction::Jump { dir, distance, turn } => {
                Self::set_facing(game, self.target, facing(dir));
                self.jump = Some((distance, turn.map(facing)));
                let from = Self::tile_of(game, self.target);
                game.start_shadow(self.owner(), from, facing(dir), distance.tiles());
                match self.target {
                    Some(i) => {
                        let (x, y) = Self::tile_of(game, Some(i));
                        let (dx, dy) = match dir {
                            Dir::Down => (0, 1),
                            Dir::Up => (0, -1),
                            Dir::Left => (-1, 0),
                            Dir::Right => (1, 0),
                        };
                        let t = distance.tiles();
                        if let Some(n) = game.npcs.get_mut(i) {
                            n.script_step = false; // the animation runs independently of the jump arc
                            n.walk_animation(firered_data::movement::Speed::Normal, &game.vars);
                        }
                        self.timer = distance.frames();
                        self.lerp = Some((
                            (x * MT) as f32,
                            (y * MT) as f32,
                            ((x + dx * t) * MT) as f32,
                            ((y + dy * t) * MT) as f32,
                            distance.frames(),
                            0,
                        ));
                    }
                    None => {
                        game.walk_player_animation(firered_data::movement::Speed::Normal,false);
                        // The player's own tile crossing is the actor's walk —
                        // but a jump crosses ledges, so the task moves them
                        // itself (`ShiftObjectEventCoords`).
                        let (dx, dy) = match dir {
                            Dir::Down => (0, 1),
                            Dir::Up => (0, -1),
                            Dir::Left => (-1, 0),
                            Dir::Right => (1, 0),
                        };
                        let t = distance.tiles() as f32;
                        let (px, py) = (game.actor.px(), game.actor.py());
                        self.timer = distance.frames();
                        self.lerp = Some((
                            px,
                            py,
                            px + dx as f32 * t * MT as f32,
                            py + dy as f32 * t * MT as f32,
                            distance.frames(),
                            0,
                        ));
                    }
                }
            }
            Instruction::RevealTrainer | Instruction::JumpLandingGroundEffect(_) | Instruction::FacingLocked(_) | Instruction::FixedPriority(_) | Instruction::Inanimate(_) | Instruction::StepEnd | Instruction::Delay(_) => {}
        }
    }

    /// Resolve native event-slot reuse before inspecting held-action state.
    pub(super) fn refresh_object_slot(&mut self, game: &FireRedGame) -> bool {
        if let Some((slot, generation, epoch)) = self.object_slot {
            if game.object_pool_epoch != epoch { return false; }
            if game.object_slot_generation[slot] != generation {
                if !self.scripted { return false; }
                if self.started { self.clear_held_action(); }
                match game.object_slots[slot] {
                    Some(ObjectSlotOwner::Npc(i)) => { self.target = Some(i); self.camera = false; self.camera_event = None; }
                    Some(ObjectSlotOwner::Player) => { self.target = None; self.camera = false; self.camera_event = None; }
                    Some(ObjectSlotOwner::Camera(i)) => { self.target = None; self.camera = true; self.camera_event = Some(i); }
                    None => return false,
                }
                self.object_slot = Some((slot, game.object_slot_generation[slot], epoch));
            }
        }
        true
    }

    pub(super) fn tick(&mut self, game: &mut FireRedGame) -> bool {
        if !self.refresh_object_slot(game) { return false; }
        if let Some((slot, _, _)) = self.object_slot {
            if !game.object_slot_active(game.object_slots[slot]) {
                // The native driver still visits inactive object IDs, but
                // their removed sprite cannot finish a newly held action.
                if !self.scripted || game.object_held[slot] == Some(HeldMovement::Running) { return true; }
                if self.action_finished || game.object_held[slot] == Some(HeldMovement::Finished) {
                    game.clear_object_held_slot(slot);
                    self.clear_held_action();
                }
                if !matches!(self.seq.get(self.cursor), None | Some(firered_data::movement::Instruction::StepEnd)) {
                    game.object_held[slot] = Some(HeldMovement::Running);
                    self.started = true; // script pointer advanced; no sprite callback
                    return true;
                }
                self.finish_registration(game);
                return false;
            }
        }
        if self.scripted && self.started {
            if let Some((slot, _, _)) = self.object_slot {
                if self.action_finished || game.object_held[slot] == Some(HeldMovement::Finished) {
                    game.clear_object_held_slot(slot);
                    self.clear_held_action();
                }
            }
        }
        let alive = self.advance(game);
        if !alive {
            self.finish_registration(game);
            if let Some((slot,generation,epoch)) = self.object_slot {
                if epoch == game.object_pool_epoch && generation == game.object_slot_generation[slot]
                    && game.object_slot_active(game.object_slots[slot]) {
                    if self.scripted { game.clear_object_held_slot(slot); }
                    else { game.object_held[slot] = Some(HeldMovement::Finished); }
                }
            }
            // The sequence is over: the object is back on its standing frame.
            if let Some(i) = self.target {
                if let Some(n) = game.npcs.get_mut(i) {
                    n.script_step = false;
                }
                if self.scripted { game.freeze_npc(i); }
            } else if self.camera && self.scripted {
                if let Some(i) = self.camera_event { game.freeze_camera_event(i); }
            } else if self.scripted && game.held_state(ObjectSlotOwner::Player).is_none()
                && game.player_animation_pause_before_freeze.is_none() {
                game.freeze_object_animation(ObjectSlotOwner::Player);
            }
        }
        alive
    }

    pub(super) fn finish_registration(&self, _game: &mut FireRedGame) {
        // Engine/legacy sequence cleanup has no Task50 pointer or finished bit.
        // Only native_run_movement_task may finish a registered movement script.
    }

    /// The frame's own work; [`MovementTask::tick`] cleans up after it.
    pub(super) fn advance(&mut self, game: &mut FireRedGame) -> bool {
        use firered_data::movement::Instruction;
        if !self.started {
            self.started = true;
            self.begin(game);
        }
        loop {
            if self.cursor >= self.seq.len() {
                return false;
            }
            if matches!(self.seq.get(self.cursor), Some(Instruction::ObstacleBreak { .. })) {
                if let Some(i) = self.target {
                    let n = &mut game.npcs[i];
                    if let Some(removal) = &mut n.obstacle {
                        match removal.phase {
                            1 => {
                                if n.animation.ended { removal.phase = 2; removal.delay = 32; }
                                return true; // END observed without toggling this callback
                            }
                            2 => {
                                if let Some(slot)=self.object_slot.map(|b|b.0) {game.object_invisible[slot]=!game.object_invisible[slot];}
                                removal.delay -= 1;
                                if removal.delay == 0 { if let Some(slot)=self.object_slot.map(|b|b.0) {game.object_invisible[slot]=true;} removal.phase = 3; }
                                return true; // Finish occurs on the following callback
                            }
                            _ => {} // MovementAction_Finish does not pause the animation
                        }
                    }
                }
            }
            if matches!(self.seq.get(self.cursor), Some(Instruction::StartAnimInDirection)) {
                let ended = if let Some(i) = self.target { game.npcs[i].animation.ended }
                    else if self.camera { self.camera_event.is_some_and(|i| game.camera_events[i].animation.ended) }
                    else { game.player_animation.ended };
                if !ended { return true; }
            }
            if self.timer > 0 {
                // WaitSpriteAnim observes ended before AnimateSprite on this
                // callback. The final FRAME's duration is not action completion.
                if matches!(self.seq.get(self.cursor), Some(Instruction::NurseBow)) {
                    if let Some(i) = self.target {
                        if self.timer == 1 && !game.npcs[i].animation.ended { return true; }
                    }
                }
                let jump_owner = self.owner();
                let step_speed = match self.seq.get(self.cursor) {
                    Some(Instruction::Walk { speed, .. }) => Some(*speed),
                    Some(Instruction::Slide(_)) => Some(firered_data::movement::Speed::Fastest),
                    Some(Instruction::PlayerRun(_)) => Some(firered_data::movement::Speed::Fast),
                    _ => None,
                };
                if let Some((fx, fy, tx, ty, total, elapsed)) = self.lerp.as_mut() {
                    *elapsed += 1;
                    let t = if matches!(self.seq.get(self.cursor),Some(Instruction::PlayerRunSlow(_))) {
                        // Original UpdateRunSlowAnim increments delay first:
                        // odd callbacks Step1, even callbacks Step2, until16.
                        ((*elapsed*3/2).min(MT as u32)) as f32/MT as f32
                    }else {step_speed.map_or_else(|| *elapsed as f32 / (*total).max(1) as f32,
                        |speed| speed.pixels(*elapsed) as f32 / MT as f32)};
                    let (px, py) = (*fx + (*tx - *fx) * t, *fy + (*ty - *fy) * t);
                    if self.camera {
                        if let Some(i) = self.camera_event { game.set_camera_event_position(i, (px, py)); }
                    } else if let Some(i) = self.target {
                        if let Some(n) = game.npcs.get_mut(i) {
                            n.px = px;
                            n.py = py;
                        }
                    } else if self.jump.is_none() {
                        // The player's scripted walk: the field does not drive
                        // it (`player_script_dir` is off), so the lerp owns the
                        // pixels here like it does for an NPC.
                        let (ax, ay) = (game.actor.px(), game.actor.py());
                        game.actor.nudge(px - ax, py - ay);
                    }
                    // A jump's arc (`sJumpY_*`, src/event_object_movement.c:
                    // 9050-9073) and the paired in-place jumps' mid-air turn
                    // (`DoJumpInPlaceAnim`, `:6806-6814`).
                    if let Some((distance, turn)) = self.jump {
                        let (total, elapsed) = (*total, *elapsed);
                        let z = distance.arc_y(elapsed.saturating_sub(1)); // native sTimer is sampled before increment
                        if distance.tiles() == 2 && elapsed == total / 2 {
                            game.shift_shadow_halfway(jump_owner, if tx > fx { Direction::Right } else if tx < fx { Direction::Left } else if ty > fy { Direction::Down } else { Direction::Up });
                        }
                        match self.target {
                            None if self.camera => {
                                if let Some(i)=self.camera_event {game.camera_events[i].sprite_y2=z as i16;}
                                if distance.tiles() == 2 && elapsed == total / 2 {
                                    // shift_shadow_halfway already advanced the native
                                    // coordinate and updated the camera's elevation.
                                    game.sync_camera_event_view();
                                }
                                if let Some(t) = turn { if elapsed == total / 2 {
                                    let i = self.camera_event.unwrap();
                                    game.set_camera_event_facing(i,t);
                                    game.camera_events[i].select_animation(4,false,&game.vars);
                                }}
                            }
                            Some(i) => {
                                if let Some(n) = game.npcs.get_mut(i) {
                                    n.jump_z = z;
                                    if let Some(t) = turn {
                                        if elapsed == total / 2 {
                                            n.set_facing(t); // the paired ones turn over
                                            n.select_step_animation(4, false, &game.vars);
                                        }
                                    }
                                }
                            }
                            None => {
                                game.player_jump_z = z;
                                // A jump crosses ledges, so the *task* moves
                                // the player (`ShiftObjectEventCoords` +
                                // the sprite's own movement,
                                // src/event_object_movement.c:5748-5775) —
                                // the actor's walk would refuse the tile.
                                let (ax, ay) = (game.actor.px(), game.actor.py());
                                game.actor.nudge(px - ax, py - ay);
                                if let Some(t) = turn {
                                    if elapsed == total / 2 {
                                        game.set_player_facing(t);
                                        game.select_player_animation(4,false);
                                    }
                                }
                            }
                        }
                    }
                }
                // The instruction's own clock: the lerp above lands a walk on
                // its last frame, and the landing clears what the step held.
                if matches!(self.seq.get(self.cursor), Some(Instruction::WalkInPlace {
                    speed: firered_data::movement::Speed::Slow, .. })) && self.timer & 1 != 0 {
                    if let Some(i) = self.target { game.npcs[i].animation.delay = (game.npcs[i].animation.delay + 1) & 63; }
                    else if self.camera { if let Some(i) = self.camera_event {
                        game.camera_events[i].animation.delay = (game.camera_events[i].animation.delay + 1) & 63;
                    }} else {game.player_animation.delay=(game.player_animation.delay+1)&63;}
                }
                self.timer -= 1;
                if self.timer > 0 {
                    return true;
                }
                // A `walk_in_place_*` beat that just ran its clock out is a
                // step's worth of the walk rhythm (`InitMoveInPlace`'s duration
                // is one step's own 32/16/8/4, src/event_object_movement.c:
                // 6133-6140): it hands the next movement the other leg. The
                // beat's frames wore the leg that was current when it began
                // (see `MovementTask::begin`).
                if matches!(
                    self.seq.get(self.cursor),
                    Some(Instruction::WalkInPlace { .. })
                ) {
                    match self.target {
                        Some(i) => {
                            if let Some(n) = game.npcs.get_mut(i) {
                                n.walk_parity = !n.walk_parity;
                                n.animation.paused = true;
                            }
                        }
                        None if !self.camera => {game.walk_parity = !game.walk_parity;game.player_animation.paused=true;},
                        None => { if let Some(i) = self.camera_event { game.camera_events[i].animation.paused = true; } }
                    }
                }
            }
            let Some(instr) = self.seq.get(self.cursor).copied() else {
                return false;
            };
            // Land the walk that just finished.
            if let Some((_, _, tx, ty, ..)) = self.lerp.take() {
                if let Some(slot) = game.object_slot_for(self.owner()) {
                    game.object_movement_coords[slot] = None;
                }
                match self.target {
                    Some(i) => {
                        if let Some(n) = game.npcs.get_mut(i) {
                            n.update_ground_elevation(&game.map, &game.events, &game.registry, (tx as i32 / MT, ty as i32 / MT), Some((tx as i32 / MT, ty as i32 / MT)));
                            n.px = tx;
                            n.py = ty;
                            // ShiftObjectEventCoords changes current/previous
                            // coordinates; initialCoords remains the spawn home.
                            n.animation.paused = true;
                            n.script_step = false; // back to the still frame
                            n.jump_z = 0; // and back on the ground
                            // A landed step spends the leg it walked with: the
                            // next one (scripted or not) leads with the other.
                            n.walk_parity = !n.walk_parity;
                        }
                        game.refresh_object_priority_after_ground(ObjectSlotOwner::Npc(i));
                    }
                    None if self.camera => {
                        // The camera object lands on the tile the pan reached;
                        // nobody else moves (M757).
                        if let Some(i) = self.camera_event {
                            game.camera_events[i].animation.paused = true;
                            game.camera_events[i].sprite_y2=0;
                            let current = game.camera_events[i].current;
                            game.camera_events[i].update_ground_elevation(&game.map, &game.events, &game.registry, Some(current));
                            game.refresh_object_priority_after_ground(ObjectSlotOwner::Camera(i));
                            game.set_camera_event_position(i, (tx, ty));
                        }
                    }
                    None => {
                        // A jumped player lands on the tile the arc reached.
                        game.player_animation.paused=true;
                        let d = game.actor.facing();
                        let (x, y) = ((tx / MT as f32) as i32, (ty / MT as f32) as i32);
                        game.actor.place(x, y, d);
                        game.update_player_ground_elevation((x, y), Some((x, y)));
                        if self.jump.is_none() {
                            // A scripted *walk*'s landing is the field's own
                            // arrival: the leg alternates and the tile's
                            // standing warp / map edge is checked (`on_arrive`).
                            game.walk_parity = !game.walk_parity;
                            game.player_script_run = false; // a run lasts one tile
                            game.on_arrive(x, y);
                        }
                    }
                }
                if self.jump.is_none() && (self.target.is_some() || self.camera) {
                    let owner=self.owner();let (current,_)=game.object_ground_coords(owner);
                    game.finish_object_ground_step(owner,current,current,false);
                }
            }
            if self.jump.take().is_some() {
                let tile=if self.camera {self.camera_event.map(|i|game.camera_event_tile(i)).unwrap_or((0,0))}
                    else {Self::tile_of(game,self.target)};
                game.spawn_jump_landing(self.owner(),tile);
                game.end_shadow(self.owner());
                if self.target.is_none() && !self.camera { game.player_jump_z = 0; }
            }
            if matches!(instr, Instruction::NurseBow) {
                if let Some(i) = self.target { game.npcs[i].animation.paused = true; }
            }
            if let Instruction::StepEnd = instr {
                return false;
            }
            if self.scripted {
                // AnimateSprites completes the held action this frame. The
                // ScriptMovement task can consume that result only on its
                // next frame, including zero-duration Face/flag actions.
                if let Some((slot, _, _)) = self.object_slot {
                    game.object_held[slot] = Some(HeldMovement::Finished);
                }
                self.action_finished = true;
                return true;
            }
            self.cursor += 1;
            if self.cursor >= self.seq.len() {
                return false;
            }
            self.begin(game);
            if self.timer == 0 && self.lerp.is_none() && game.player_script_dir.is_none() {
                continue; // instant instruction: same frame
            }
            return true;
        }
    }
}
