use super::*;

impl FireRedGame {
    pub(super) fn center_camera(&mut self) {
        // Whose foot tile the camera centres: the scene's own camera object
        // while one is spawned (`SpawnCameraObject`; its pans are
        // `applymovement LOCALID_CAMERA` runs, M757), otherwise the player —
        // and while the camera is locked with no object (the port's own
        // scenes), it stays where it is.
        let (px, py) = match self.camera_object {
            // The object only means anything while the camera is locked:
            // `RemoveCameraObject` clears both, and a scene that unlocks the
            // camera by hand gets the player back.
            Some((px, py)) if self.camera_locked => (px, py),
            _ if self.camera_locked => return,
            _ => (self.actor.px(), self.actor.py()),
        };
        self.camera.follow_target(Vec2::new(
            px + (MT / 2) as f32 - HALF_W,
            py + (MT / 2) as f32 - HALF_H,
        ));
    }

    /// `special SpawnCameraObject` (src/field_specials.c:318-323): the invisible
    /// camera object appears on the player's tile and the field camera follows
    /// it, so the scene can pan without the player moving.
    pub(super) fn spawn_camera_object(&mut self) {
        if self.camera_on_map(self.map.name()).is_some() { return; }
        let Some(slot) = self.first_free_object_slot() else { return; };
        // Append event identities rather than aliasing an inactive event whose
        // old physical slot can still have a ScriptMovement registration.
        let i = self.camera_events.len();
        let current = self.object_view_center();
        self.camera_events.push(CameraEventState {
            active: true, map: self.map.name().into(), home: current,
            current,
            position: ((current.0 * MT) as f32, (current.1 * MT) as f32),
            facing: Direction::Down,
            facing_locked: false,
            inanimate: false,
            elevation: Some(firered_data::field_objects::FieldElevationSnapshot::from_template(3, current)),
            ground_spawn_pending: true,
            sprite_y2: 0,
            animation: Default::default(), animation_advanced: false, animation_initialized: false,
            animation_pause_before_freeze: None, animation_error: None,
        });
        self.camera_events[i].reset_animation();
        if !self.set_object_slot(slot, ObjectSlotOwner::Camera(i)) { return; }
        self.camera_followed_sprite = self.object_sprite_id(ObjectSlotOwner::Camera(i));
        let sample = self.teachy_camera_sample();
        self.teachy_camera.retarget(sample);
        self.camera_event = Some(i);
        self.sync_camera_event_view();
        self.camera_locked = true;
    }

    /// Follow the player unconditionally, then remove only this map's camera.
    pub(super) fn remove_camera_object(&mut self) {
        self.camera_followed_sprite = self.object_sprite_id(ObjectSlotOwner::Player);
        let sample = self.teachy_camera_sample();
        self.teachy_camera.retarget(sample);
        if let Some(i) = self.camera_on_map(self.map.name()) { self.deactivate_camera_event(i); }
        self.camera_locked = false;
        self.center_camera();
    }

    /// `AnimateTeleporterHousing` / `AnimateTeleporterCable`
    /// (src/special_field_anim.c:223-345): `PlayerGetDestCoords` plus the
    /// special's own offset picks the machine — the right teleporter sits
    /// `+6, -5` from the player, the left one `-1, -5` (`gSpecialVar_0x8004`
    /// picks), and the cable's ball starts `+4, -5`.
    pub(super) fn start_teleporter_anim(&mut self, cable: bool) {
        let (px, py) = self.actor.tile();
        let (x, y) = if cable {
            (px + 4, py - 5)
        } else if self.vars.get("VAR_0x8004") == 0 {
            (px + 6, py - 5)
        } else {
            (px - 1, py - 5)
        };
        self.teleporter_anim = Some(TeleporterAnim { x, y, timer: 0, state: 0, cable });
    }

    /// One frame of that task. `MapGridSetMetatileIdAt` keeps the block's
    /// elevation and sets both collision bits, which is what the machine's own
    /// tiles carry.
    pub(super) fn tick_teleporter_anim(&mut self) {
        fn set(game: &mut FireRedGame, x: i32, y: i32, id: u16) {
            let old = game.map.block_at(x, y);
            game.map.set_block(x, y, (id & 0x3FF) | (old & 0xF000) | 0xC00);
        }
        let Some(mut anim) = self.teleporter_anim.take() else {
            return;
        };
        if anim.timer == 0 {
            if anim.cable {
                if anim.state != 0 {
                    // The tile the ball just left goes back to plain cable.
                    set(self, anim.x, anim.y, METATILE_TELEPORTER_CABLE_TOP);
                    set(self, anim.x, anim.y + 1, METATILE_TELEPORTER_CABLE_BOTTOM);
                    if anim.state == 4 {
                        return; // `DestroyTask`: four tiles is the cable's run
                    }
                    anim.x -= 1;
                }
                set(self, anim.x, anim.y, METATILE_TELEPORTER_CABLEBALL_TOP);
                set(self, anim.x, anim.y + 1, METATILE_TELEPORTER_CABLEBALL_BOTTOM);
            } else if anim.state & 1 == 0 {
                set(self, anim.x, anim.y, METATILE_TELEPORTER_LIGHT_YELLOW);
                set(self, anim.x, anim.y + 2, METATILE_TELEPORTER_DOOR_HALF_GLOWING);
            } else {
                set(self, anim.x, anim.y, METATILE_TELEPORTER_LIGHT_RED);
                set(self, anim.x, anim.y + 2, METATILE_TELEPORTER_DOOR_FULL_GLOWING);
            }
        }
        anim.timer += 1;
        if anim.timer < 16 {
            self.teleporter_anim = Some(anim);
            return;
        }
        anim.timer = 0;
        anim.state += 1;
        if anim.cable {
            self.teleporter_anim = Some(anim);
            return;
        }
        if anim.state == 13 {
            // The settled machine: green light, plain door.
            set(self, anim.x, anim.y, METATILE_TELEPORTER_LIGHT_GREEN);
            set(self, anim.x, anim.y + 2, METATILE_TELEPORTER_DOOR);
            return; // `DestroyTask`
        }
        self.teleporter_anim = Some(anim);
    }

    pub(super) fn held_direction(input: &InputState) -> Option<Direction> {
        if input.is_held(GbButton::Up) {
            Some(Direction::Up)
        } else if input.is_held(GbButton::Down) {
            Some(Direction::Down)
        } else if input.is_held(GbButton::Left) {
            Some(Direction::Left)
        } else if input.is_held(GbButton::Right) {
            Some(Direction::Right)
        } else {
            None
        }
    }

    /// Whether the tile one step in `dir` is a warp the player triggers from
    /// where they stand — the exclusion list `PlayCollisionSoundIfNotFacingWarp`
    /// checks before playing SE_WALL_HIT (src/field_player_avatar.c:1013-1035):
    /// arrow mats, the directional stair warps and the warp doors.
    pub(super) fn facing_warp_tile(&self, dir: Direction) -> bool {
        let (tx, ty) = self.actor.tile();
        let (dx, dy) = match dir {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        };
        let beh = self.map.behavior_at(tx + dx, ty + dy);
        if let Some(arrow) = arrow_warp_direction(beh) {
            return arrow == dir;
        }
        matches!(beh, MB_WARP_DOOR | MB_CAVE_DOOR) || is_standing_warp(beh)
    }

    /// Hand a tile-forced step to the executor: the tile's behavior picks the
    /// movement action's own speed (a current sweeps at `MOVE_SPEED_FAST_2`,
    /// `MovementAction_RideWaterCurrent*_Step0`,
    /// src/event_object_movement.c:6257-6261; a spin arrow and a slip at
    /// `MOVE_SPEED_FAST_1`, `InitSpin` :7749 / `PlayerWalkFast`
    /// src/field_player_avatar.c:330-333) — the ROM sets the player's own held
    /// movement there, so the same lerp an `applymovement` runs takes it, one
    /// tile per push, and the field's flat pixel a frame does not.
    ///
    /// `DoForcedMovement` (`src/field_player_avatar.c:284-315`) asks the map
    /// first: a blocked tile cancels the push outright (`ForcedMovement_None`
    /// clears the flag) and the keypad gets the frame — the port drops the
    /// push and answers false so the caller falls through to the pad.
    pub(super) fn start_forced_step(&mut self, dir: Direction) -> bool {
        if self.player_script_walk().is_some() {
            return true; // the step in flight is the tile's own
        }
        let Some((_, speed)) = self.current_push else {
            return false;
        };
        let (dx, dy) = match dir {
            Direction::Down => (0, 1),
            Direction::Up => (0, -1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        };
        let (tx, ty) = self.actor.tile();
        let blocked = Collide {
            registry: &self.registry,
            map: &self.map,
            events: &self.events,
            npcs: &self.npcs,
            from: (tx, ty),
            elevation: self.player_elevation.as_ref().map(|e| e.current),
                    objects: Some(self.object_collision_samples()),
        }
        .is_blocked(tx + dx, ty + dy);
        self.player_forced_movement_active=true;
        if self.map.behavior_at(tx,ty)==MB_ICE {
            if let Some(slot)=self.object_slot_for(ObjectSlotOwner::Player) {self.object_animation_control[slot].disable=true;}
        }
        if blocked {
            self.current_push = None;
            self.end_forced_movement();
            return false;
        }
        let dir = match dir {
            Direction::Down => firered_data::movement::Dir::Down,
            Direction::Up => firered_data::movement::Dir::Up,
            Direction::Left => firered_data::movement::Dir::Left,
            Direction::Right => firered_data::movement::Dir::Right,
        };
        self.set_player_copyable_movement(if self.spin_push {3} else {2});
        self.movements.push(MovementTask::new(
            None,
            vec![
                firered_data::movement::Instruction::Walk { dir, speed },
                firered_data::movement::Instruction::StepEnd,
            ],
        ));
        // `DoForcedMovement` (:293-322) sets `runningState = MOVING` with the
        // step: the frame the ride ends on is a walker's, not a stander's, so a
        // pad direction it does not face costs no turn beat.
        self.walk_moving = true;
        true
    }

    /// The turn beat's own clock ([`TURN_BEAT_FRAMES`]): `turn_beat` reads
    /// 1..=8 while the beat plays — the frame it starts on reads 1, and the
    /// value the drawn frame sees is the frame's own
    /// ([`FireRedGame::step_frame`]) — and 0 once it has. The eighth frame
    /// plays out to zero, and the *frame after* it reads the pad again: the
    /// ROM consumes the finished held movement when the step's own dispatcher
    /// runs (`TryInterruptObjectEventSpecialAnim`'s
    /// `ObjectEventClearHeldMovementIfFinished`, src/field_player_avatar.c:
    /// 122-140).
    pub(super) fn tick_turn_beat(&mut self) {
        if self.bike_riding {
            // A rider's own TURNING beat is the bike's (`bike_state`,
            // src/bike.c:103-110); a dismounted rider's state goes with the
            // bike (`GetOnOffBike`).
            self.turn_beat = 0;
        } else if self.turn_beat >= TURN_BEAT_FRAMES {
            // The eighth frame has been drawn: the fast walk-in-place is a
            // step's worth of the walk rhythm, and it spends it — the beat
            // still sits on the still of the leg it led with, so the next
            // movement (the walk the pad is about to start, or another beat)
            // takes the *other* leg (`SetStepAnimHandleAlternation`,
            // src/event_object_movement.c:4747-4764; measured, M998 §1). An
            // interrupted beat never reaches this arm — its callers zero the
            // counter themselves and the alternation is left where it was.
            self.turn_beat = 0;
            self.walk_parity = !self.walk_parity;
        } else if self.turn_beat > 0 {
            self.turn_beat += 1;
        }
    }

    /// Frames one wall-bump cycle lasts: the slow thirty-two on foot, the
    /// normal sixteen on the bike (see [`BUMP_FRAMES`] / [`BIKE_BUMP_FRAMES`]).
    pub(super) fn bump_cycle(&self) -> u32 {
        if self.bike_riding {
            BIKE_BUMP_FRAMES
        } else {
            BUMP_FRAMES
        }
    }

    /// The ROM's `sLockFieldControls` (`LockPlayerFieldControls`, src/script.c:
    /// 197-205) as this frame's field input sees it: the primary context's
    /// control lock (independent of lock*/release* object freezing) — and
    /// the boulder push, which locks the field for its whole scene
    /// (`DoBoulderInit`, src/field_player_avatar.c:1420) until `DoBoulderFinish`
    /// (:1454) unlocks it. `overworld.c:1397-1403` gates both
    /// `ProcessPlayerFieldInput` and `player_step` on it, so everything
    /// pad-driven is dead — the box walkaway is the one thing *before* the gate
    /// (`FieldInput_HandleCancelSignpost`).
    pub(super) fn field_controls_locked(&self) -> bool {
        self.fly_flow.is_some() || self.script_lock || self.map_callback_active || !self.pending_map_callbacks.is_empty() || self.slot_machine_script_suspended() || self.boulder_push.is_some() || self.vs_seeker_task.is_some() || self.vs_seeker_reset_pending
    }

    /// The player's own scripted walk, if one is in flight: the executor's lerp
    /// (`MovementTask::player_walk`). The ROM runs an `applymovement` on the
    /// player through the very same held movement an NPC gets
    /// (`ScriptMovement_TakeStep`, src/script_movement.c:202-226) — the pixels
    /// come off the action's own speed (`UpdateWalk*Anim`,
    /// src/event_object_movement.c:8959-9019), not the field's flat pixel.
    pub(super) fn player_script_walk(&self) -> Option<&MovementTask> {
        self.movements.iter().chain(self.native_held_executors()).find(|m| m.player_walk())
    }

    /// The player sprite frame to show this instant: `(frame, hflip)` on this
    /// facing's FireRed tile set, using the decomp walk rhythm (see
    /// [`FireRedGame::step_frame`]).
    pub(super) fn player_frame(&self) -> (usize, bool) {
        if self.warp_anim.as_ref().is_some_and(|w|matches!(w.kind,WarpKind::Door)&&w.stage==1) {
            let (idle,a,b,flip)=facing_frames(self.actor.facing());return (self.step_frame(idle,a,b),flip);
        }
        (usize::from(self.player_animation.image),self.player_animation.h_flip)
    }

    /// FRLG step sprite (event_object_movement.c InitWalk* +
    /// SetStepAnimHandleAlternation): one 16-frame step (1px/frame; 8-frame
    /// running) shows the step sprite for the first half and the still sprite
    /// for the second half (`sAnim_Go*` = `FRAME(step, 8), FRAME(still, 8)`),
    /// and the leg alternates per completed step (StepAnimTable animPos
    /// {1,3,0,2}). Stopping settles on the still sprite — and *leaves the
    /// index there*: the sprite keeps the Go anim paused, so a walk, a beat or
    /// a bump that starts after a pause carries on with the other leg, exactly
    /// as it does mid-walk. Only a map load (or a scripted face) re-seats the
    /// sprite on the single-frame face anim, whose index 0 is what a fresh
    /// standstill starts from (M998 measured both off the ROM).
    pub(super) fn step_frame(&self, idle: usize, walk_a: usize, walk_b: usize) -> usize {
        // Door-warp walk-in (Task_DoorWarp case 1): a scripted
        // MOVEMENT_ACTION_WALK_NORMAL_UP — one full [step][still] step (the
        // stage frame runs 0..=15; the nudge is applied in the same update).
        // The leg is the walk rhythm's own, like any other step's (M998); the
        // map load two stages later re-seats it, so nothing has to spend it.
        if let Some(w) = &self.warp_anim {
            if (matches!(w.kind, WarpKind::Door) && w.stage == 1)
                || (matches!(w.kind, WarpKind::DoorExit) && w.stage == 2)
            {
                let step = if self.walk_parity { walk_b } else { walk_a };
                return if w.frame < 8 { step } else { idle };
            }
        }
        // The push's walk in place (M810): `GetWalkInPlaceNormalMovementAction`
        // is the same sixteen-frame step the field's own walk plays, without
        // moving a tile — the leg is the walk rhythm's own, carried in from
        // whatever moved last (`SetStepAnimHandleAlternation`, :4747-4764).
        if let Some((_, left)) = self.player_in_place {
            let elapsed = PLAYER_WALK_IN_PLACE_FRAMES.saturating_sub(left);
            let step = if self.walk_parity { walk_b } else { walk_a };
            return if elapsed < 8 { step } else { idle };
        }
        // A blocked step is the same walk in place again (`PlayerNotOnBikeCollide`,
        // src/field_player_avatar.c:884-888), the slow one on foot — its 32
        // frames spend the step pose for the first sixteen and the still for
        // the rest, the sprite anim halved (:6153-6165) — and the bike's
        // normal 8/8 over sixteen (:878-882). `bump_frames` counts the press's
        // blocked frames, its beat starting on the first of them, so the drawn
        // phase is one behind the counter. The leg is the walk rhythm's own: a
        // beat hands the next one the other leg, and the pause between two
        // beats keeps it (measured off the ROM — two 32-frame beats back to
        // back draw `[walk_b ×16][still ×16]` then `[walk_a ×16][still ×16]`,
        // docs/regression-m998 §1).
        if !self.actor.is_moving() && self.bump_frames > 0 && self.boulder_push.is_none() {
            let cycle = self.bump_cycle();
            let phase = (self.bump_frames - 1) % cycle;
            let step = if self.walk_parity { walk_b } else { walk_a };
            return if phase < cycle / 2 { step } else { idle };
        }
        // The on-foot turn beat (M994, [`TURN_BEAT_FRAMES`]): a pad direction
        // the player does not face is `PlayerTurnInPlace`'s fast walk-in-place
        // (`InitMoveInPlace`, src/event_object_movement.c:6209-6231), whose
        // `sAnim_GoFast*` is `FRAME(step, 4), FRAME(still, 4)` (:209-215): the
        // step pose for the beat's first four frames, the still for the last
        // four — the same split `in_place_pose` draws for the scripted beat,
        // one frame behind the counter because the frame it starts on reads 1.
        // The leg is the walk rhythm's parity — whatever moved last handed it
        // its other leg (`SetStepAnimHandleAlternation`'s `animPos` mapping,
        // :4747-4764; measured, M998 §1: a turn beat off the ROM's pause index
        // 1 leads `FRAME(6)` = leg B).
        if self.turn_beat > 0 {
            let step = if self.walk_parity { walk_b } else { walk_a };
            return in_place_pose(TURN_BEAT_FRAMES - self.turn_beat, TURN_BEAT_FRAMES, step, idle);
        }
        // A scripted walk of the player is the executor's lerp rather than the
        // field's step, but it wears the same pose split: the step sprite until
        // the tile is half walked, the still after, with the leg the parity
        // names (the landing flips it, as the field's arrival does).
        if let Some(m) = self.player_script_walk() {
            if let Some((fx, fy, tx, ty, total, elapsed)) = m.lerp {
                let left = ((tx - fx).abs() + (ty - fy).abs())
                    * (1.0 - elapsed as f32 / total.max(1) as f32);
                let step = if self.walk_parity { walk_b } else { walk_a };
                return if left >= MT as f32 / 2.0 { step } else { idle };
            }
        }
        // The player's scripted `walk_in_place_*` (`InitMoveInPlace`, src/
        // event_object_movement.c:6133-6140): the beat plays the walk anim with
        // the sprite unpaused, so it wears the step frames for its first half
        // and the still after — the leg the alternation took when the beat
        // began (`SetStepAnimHandleAlternation`, :4747-4764).
        if let Some((left, total)) = self.player_script_walk().and_then(|m| m.in_place_left()) {
            let step = if self.walk_parity { walk_b } else { walk_a };
            return in_place_pose(left, total, step, idle);
        }
        if !self.actor.is_moving() {
            return idle;
        }
        // Pixel distance to the step's target tile: 16 at step start, 0 on
        // arrival — the first half (the leading 8 walk px, 4 running px)
        // shows the step sprite.
        let (tx, ty) = self.actor.tile();
        let dist = ((tx * MT) as f32 - self.actor.px()).abs()
            + ((ty * MT) as f32 - self.actor.py()).abs();
        if dist >= MT as f32 / 2.0 {
            if self.walk_parity { walk_b } else { walk_a }
        } else {
            idle
        }
    }

    // ── rendering ───────────────────────────────────────────────────────────

}

/// `gPlayerAvatar.acroBikeState` (src/bike.c:31-35): which `BikeInputHandler_*`
/// the rider's own step reads — see [`FireRedGame::bike_state`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum BikeState {
    /// `BIKE_STATE_NORMAL` (`:56-101`): `B` holds the roll back on a pull tile.
    Normal,
    /// `BIKE_STATE_SLOPE` (`:112-147`): the roll/climb handler, which never
    /// reads `B`.
    Slope,
    /// `BIKE_STATE_TURNING` (`:103-110`): the frames the turn beat still owes,
    /// the facing already taken from the pad.
    Turning(u8),
}

#[derive(Clone, Copy)]
pub(super) struct BikeInputDispatch {
    pub(super) state: BikeState,
    pub(super) face: Option<Direction>,
    pub(super) roll: bool,
    pub(super) climb: bool,
    pub(super) turning: bool,
}

/// One ledge hop in flight (`PlayerJumpLedge`, src/field_player_avatar.c:
/// 905-909): `PlaySE(SE_LEDGE)` + `PlayerSetAnimId(GetJump2MovementAction(dir))`
/// — the same `jump_2_*` the objects use (src/event_object_movement.c:
/// 5816-5878), i.e. **two tiles in 32 frames** with the `sJumpY_High` arc
/// (`firered_data::movement::JumpDistance::Far`).
///
/// The near tile is the ledge itself (never an arrival — no warp/coord
/// trigger may fire mid-air), the far tile is where the player lands.
pub(super) struct LedgeHop {
    pub(super) dir: Direction,
    /// Pixels the hop started from and the landing pixel (two tiles on).
    pub(super) from: (f32, f32),
    pub(super) to: (f32, f32),
    /// The landing tile (the second one).
    pub(super) land: (i32, i32),
    /// Frames elapsed; the frame `LEDGE_HOP_FRAMES` lands.
    pub(super) frame: u32,
}

/// The object-event `jump_2_*` action's `distanceToTime[JUMP_DISTANCE_FAR]`
/// (src/event_object_movement.c:9091-9095): a ledge hop takes 32 frames.
pub(super) const LEDGE_HOP_FRAMES: u32 = 32;
