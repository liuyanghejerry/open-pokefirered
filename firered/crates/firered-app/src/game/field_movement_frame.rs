use super::*;

impl FireRedGame {
    /// Run the field movement and sprite phase after modal input owners finish.
    pub(super) fn update_field_movement(
        &mut self,
        input: &InputState,
        physical_input: &InputState,
        dt: std::time::Duration,
        boulder_owned_input: bool,
    ) {
        // Retained field-side registration pages clear their modal flag on
        // close; caught-member naming now belongs to the active battle.
        if self.dex_entry_open && self.battle.is_none() && self.menu.is_none() {
            self.dex_entry_open = false;
        }

        // The bicycle has no field shortcut: the ROM's only way onto it is the
        // bag's USE (`FieldUseFunc_Bike`), the registered item and the Cycling
        // Road's own `special ForcePlayerOntoBike`. B on the field is the
        // running shoes' dash, nothing else (M767; the port used to toggle
        // riding here).
        // FRLG B-DASH (FLAG_SYS_B_DASH): hold B to run, once the Pewter
        // aide hands over the RUNNING SHOES.
        // `IsRunningDisallowed` (src/bike.c:254-262): the map's own
        // `allowRunning` and the tile it stands on (`MB_RUNNING_DISALLOWED`)
        // both get a veto — every indoor map of the early game is one, so the
        // dash is an outdoors move.
        // Ahead of `tick_npcs`: the sight branch there reads it, and the
        // ROM's own player step runs before the sprite callbacks within a
        // frame — `DoCB1_Overworld` in CB1, `OverworldBasic`'s
        // `AnimateSprites` in CB2 (src/overworld.c:1396-1418, :1460).
        self.actor.set_running(
            (self.running_shoes
                && !self.surfing
                // DoCB1_Overworld passes physical heldKeys to player_step;
                // QuestLogOverrideJoyVars only replaces FieldInput's direction.
                && physical_input.is_held(GbButton::B)
                && self.map.instance_allow_running()
                && !self.running_disallowed_tile())
                || self.bike_riding
                // A scripted `player_run_*` (`StartRunningAnim`).
                || self.player_script_run
                // Spin arrows take their forced step at MOVE_SPEED_FAST_1
                // (= running, 2 px a frame): `InitSpin(..., MOVE_SPEED_FAST_1)`
                // in MovementAction_Spin*_Step0 (src/event_object_movement.c:
                // 7746-7794), with the speed table at :158-164.
                || self.spin_push,
        );

        // NPCs wander while the player is free to move.
        self.tick_npcs();
        // The push's own clocks (M810): the dust puff runs eight frames a
        // picture (`sAnim_GroundImpactDust`) and the player's walk-in-place is
        // sixteen frames (`DoBoulderDust`).
        if let Some((_, left)) = self.player_in_place.as_mut() {
            *left = left.saturating_sub(1);
            if *left == 1 {self.player_animation.paused=true;}
            if *left == 0 {
                self.player_in_place = None;
                // The beat just spent itself — a step's worth of the walk
                // rhythm: the next movement leads with the other leg.
                self.walk_parity = !self.walk_parity;
            }
        }

        let playback_idle = InputState::new();
        let input = if self.quest_log_state() == 2 { &playback_idle } else { input };

        // Drive the player through the generic overworld actor. A completed step
        // reports its arrival tile — check standing warps / map edges there.
        // M560: a cutscene walk (`applymovement LOCALID_PLAYER`) forces the
        // direction and holds the buttons off.
        // The hop takes this frame's step: the tileset animations, the NPCs
        // and the sight check below all keep running, only the walk does not.
        // Advancing first means the frame that *starts* the hop raises it
        // (`PlayerJumpLedge` returns there without walking) and the action
        // then lasts its full 32 frames.
        let airborne = match self.ledge_hop.take() {
            Some(hop) => {
                self.advance_ledge_hop(hop);
                true
            }
            None => false,
        };
        // The stop-surfing hop is the same shape: `CreateStopSurfingTask` locks
        // the field, so its frames take the step the walk would have had.
        let stop_surfing = if self.stop_surf.is_some() {
            self.tick_stop_surf()
        } else {
            false
        };
        // The facing as the *field input* sees it: `ProcessPlayerFieldInput`
        // reads `playerDirection = GetPlayerFacingDirection()` at the frame's
        // start (src/field_control_avatar.c:200), before `player_step` and so
        // before the turn beat takes the pad's direction — a press that turns
        // the player therefore reads no door, board or arrow mat on that frame;
        // the read lands on the frame after, when the facing is already the
        // pad's (M994).
        let facing_at_start = self.actor.facing();
        // ── M994: the on-foot turn beat ─────────────────────────────────
        // `CheckMovementInputNotOnBike` (src/field_player_avatar.c:456-473)
        // dispatches the pad: an empty one is `NOT_MOVING`, a direction the
        // player does not face is `TURN_DIRECTION` —
        // `PlayerNotOnBikeTurningInPlace` (:480-483) → `PlayerTurnInPlace`
        // (:900-903) = `PlayerSetAnimId(GetWalkInPlaceFastMovementAction(dir), 1)`
        // — and only a walker already *moving* (`:463`'s `runningState !=
        // MOVING`) takes the pad's direction straight to the walk branch. The
        // beat is the fast walk-in-place: `InitMoveInPlace(..., 8)`
        // (src/event_object_movement.c:6209-6231) on `sAnim_GoFast*` =
        // `FRAME(step, 4), FRAME(still, 4)` (:209-215) — eight frames of
        // [step ×4][still ×4], the facing taken on the first, no pixel crossed.
        // Its held movement swallows the whole pad meanwhile
        // (`TryInterruptObjectEventSpecialAnim`, :146-171: the fast ids
        // 0x29-0x2C sit outside the `0x21-0x24` band a different direction may
        // cancel), so a released pad, a new direction and a still-held one all
        // wait the beat out; the frame after the eighth reads the pad afresh.
        // The actor and its ObjectEvent share one facing-lock component.
        // Movement direction still changes under that lock.
        self.actor.set_facing_locked(self.player_facing_locked);
        let pad = Self::held_direction(input);
        if !airborne && !stop_surfing && !self.field_controls_locked()
            && self.player_script_dir.is_none() && !self.has_active_movements()
            && self.current_push.is_none()
            && self.try_stair_warp_input(pad,facing_at_start)
        {
            return;
        }

        // COLLISION_DIRECTIONAL_STAIR_WARP -> PlayerFaceDirection: a player
        // still in MOVING state faces the stair rather than walking off it.
        // The next field-input frame may then launch TryArrowWarp.
        if self.walk_moving && !self.actor.is_moving() && !self.field_controls_locked()
            && self.player_script_dir.is_none() && !self.has_active_movements()
            && self.current_push.is_none() && !airborne && !stop_surfing
        {
            let (x,y)=self.actor.tile();
            let stair_direction=match self.map.behavior_at(x,y) {
                MB_UP_RIGHT_STAIR_WARP|MB_DOWN_RIGHT_STAIR_WARP=>Some(Direction::Right),
                MB_UP_LEFT_STAIR_WARP|MB_DOWN_LEFT_STAIR_WARP=>Some(Direction::Left),_=>None,
            };
            if let Some(dir)=pad.filter(|d|Some(*d)==stair_direction && *d!=facing_at_start) {
                self.set_player_facing(dir);self.walk_moving=false;return;
            }
        }
        // A wall bump holds the pad by its *action* too — with one exception:
        // that action may be cancelled by a different direction
        // (`id > MOVEMENT_ACTION_WALK_FAST_RIGHT` 0x20 and
        // `id < MOVEMENT_ACTION_WALK_IN_PLACE_NORMAL_DOWN` 0x25), and that band
        // is exactly the walk-in-place *slow* family (0x21-0x24) the on-foot
        // collide plays — so on foot a different direction clears the action
        // and applies at once, while the bike's normal walk-in-place
        // (0x25-0x28) is outside the band and waits the beat out.
        if self.bump_frames > 0
            && !self.bike_riding
            && !self.field_controls_locked()
            && pad.is_some_and(|d| d != self.actor.movement_direction())
        {
            self.bump_frames = 0;
        }
        let bump_locks = self.bump_locks_input(pad);
        // This frame draws and swallows as a beat frame while the beat still
        // owes frames ([`FireRedGame::tick_turn_beat`] has already advanced it
        // for the frame; the value itself is what
        // [`FireRedGame::step_frame`] poses).
        let mut turn_beat_frame = self.turn_beat > 0;
        // Where the ROM's `player_step` reaches the keypad
        // (`MovePlayerAvatarUsingKeypadInput`, :188-195): on foot (the rider's
        // own handler replaces the walk's dispatcher), with no held movement of
        // the player's own in flight (a step, a bump, a scripted walk, a hop),
        // the field unlocked, no `preventStep` (the push's in-place) and no
        // tile forced movement. Every other frame swallows the pad, and the
        // dispatcher's own state is left as it stands.
        let pad_live = !boulder_owned_input && !self.bike_riding
            && !airborne && !stop_surfing && self.field_pad_live(bump_locks);
        if pad_live && !turn_beat_frame && self.turn_beat == 0 {
            match pad {
                // `direction == DIR_NONE` → NOT_MOVING (:458-461).
                None => {
                    self.walk_moving=false;self.set_player_copyable_movement(1);
                    self.record_quest_log_player_action(Self::saved_direction(self.actor.facing()));
                    self.face_player_animation();
                },
                // `direction != … && runningState != MOVING` → TURN_DIRECTION
                // (:462-466): the beat, facing the pad from its first frame.
                Some(d) if self.pad_wants_turn(d) => {
                    self.actor.set_movement_direction(d);
                    self.actor.set_facing(d);
                    self.turn_beat = 1;
                    self.set_player_copyable_movement(1);
                    self.record_quest_log_player_action(0x29+Self::saved_direction(d));
                    self.walk_player_animation(firered_data::movement::Speed::Fast,false);
                    turn_beat_frame = true;
                }
                // The MOVING arm (:467-471): the walk branch — and the collide
                // it may turn into — take the pad from here.
                Some(_) => self.walk_moving = true,
            }
        }
        // Ledges (M563): `CheckForPlayerAvatarCollision` resolves a held step
        // into a `MB_JUMP_*` tile as `COLLISION_LEDGE_JUMP`, and
        // `PlayerNotOnBikeMoving` answers it with `PlayerJumpLedge(direction)`
        // instead of a walk (src/field_player_avatar.c:478-495, 568-576).
        // Not on the bike: the acro-bike ledge hop is a different path and
        // stays out (`BikeInputHandler`, src/bike.c:170-210). A turn beat's
        // frame holds the pad, so the pad direction it took is not a request to
        // step anywhere yet — the hop answers the frame after the beat, which
        // is when the walk branch would see it.
        if !airborne
            && !stop_surfing
            && !self.field_controls_locked()
            && self.stop_surf.is_none()
            && !self.has_active_movements()
            && !self.bike_riding
            && !self.actor.is_moving()
            && !turn_beat_frame
        {
            if let Some(d) = self
                .player_script_dir
                .or_else(|| Self::held_direction(input))
            {
                if let Some(land) = self.ledge_hop_landing(self.actor.tile(), d) {
                    self.record_quest_log_player_action(0x14+Self::saved_direction(d));
                    self.start_ledge_hop(d, land);
                } else if self.can_stop_surfing(d) {
                    // `CheckForObjectEventCollision` resolves the shore's own
                    // elevation step as `COLLISION_STOP_SURFING`, and
                    // `PlayerNotOnBikeMoving` answers it with the hopping
                    // movement instead of a walk (`CanStopSurfing` creates the
                    // task right there).
                    self.start_stop_surf(d);
                }
            }
        }
        // Airborne (the starting frame included): the buttons are off until
        // the landing — the stop-surfing hop locks them the same way.
        // A script that asked for it holds the player too — `lock`/`lockall`,
        // not merely "a script is running": the map's `ON_FRAME` checks and
        // the record signs run while the player keeps walking (M656).
        // A *forced* walk is not input, though: `applymovement LOCALID_PLAYER`
        // moves the player through the object-event system, which a lock never
        // touches (`sLockFieldControls` stops the pad, src/field_control_avatar.c).
        let forced_step = self.player_script_dir.is_some();
        let hopping = airborne
            || stop_surfing
            || self.ledge_hop.is_some()
            || self.stop_surf.is_some();
        // `DoBoulderDust` locks the field for the push's own 16 frames
        // (`gPlayerAvatar.preventStep = TRUE` + `LockPlayerFieldControls`,
        // src/field_player_avatar.c:1424-1425): the pad is dead while the
        // player walks in place.
        // A scripted `applymovement` walk of the player is a held movement like
        // any other object's (src/script_movement.c:202-226): the pad is
        // swallowed for its frames (`TryInterruptObjectEventSpecialAnim`,
        // src/field_player_avatar.c:147-172 — the walk ids sit outside the
        // interruptible band), and the executor's lerp owns the pixels.
        // A turn beat swallows it too (`turn_beat_frame`): the fast
        // walk-in-place is that same kind of held movement.
        if !self.field_controls_locked() { self.clear_finished_held_owner(ObjectSlotOwner::Player); }
        let buttons_off = hopping
            || boulder_owned_input
            || self.field_controls_locked()
            || self.player_in_place.is_some()
            || self.player_script_walk().is_some()
            || bump_locks
            || turn_beat_frame;
        let held = if buttons_off {
            None
        } else {
            self.player_script_dir
                .or_else(|| Self::held_direction(input))
        };
        // `MovePlayerOnBike` → `sBikeInputHandlers[gPlayerAvatar.acroBikeState]`
        // (src/bike.c:44-47, :56-147): the rider's own state machine, and the
        // two of its rules that show here are `B` gating the roll only while
        // the bike is still in BIKE_STATE_NORMAL (`:61` — the SLOPE handler
        // never reads it) and the TURNING beat a pad direction the bike does
        // not face costs before the move (`:103-110` → `BikeTransition_TurnDirection`
        // → `PlayerFaceDirection`, :151-161). Walking has none of it
        // (`MovePlayerNotOnBike`). The moves are the bike's own —
        // `PlayerWalkFaster` rolling, `PlayerWalkNormal` climbing, the pad
        // compared against DIR_NORTH so DIR_NONE and DIR_SOUTH roll (:65) —
        // not a tile forced movement, so they stay on the field's step.
        // The direction is `held`, not the raw pad: a held movement of the
        // player's own (a bump's walk-in-place, a scripted walk) swallows the
        // pad before the handler runs (`TryInterruptObjectEventSpecialAnim`,
        // src/field_player_avatar.c:147-172).
        let on_slope = self.on_cycling_slope();
        self.slope_roll = false;
        let mut slope_climb = false;
        let mut bike_turning = false;
        if !self.bike_riding {
            self.bike_state = BikeState::Normal;
        }
        if self.bike_riding && !self.actor.is_moving()
            && !self.field_controls_locked()
            && !boulder_owned_input && self.boulder_push.is_none()
        {
            let dispatch = self.bike_input_dispatch(held, input.is_held(GbButton::B), on_slope);
            self.bike_state = dispatch.state;
            self.slope_roll = dispatch.roll;
            slope_climb = dispatch.climb;
            bike_turning = dispatch.turning;
            if let Some(direction) = dispatch.face {
                self.actor.set_facing(direction);
                self.record_quest_log_player_action(Self::saved_direction(self.actor.movement_direction()));
            }
        }
        // The bicycle's own step speeds (`BikeTransition_*`, src/bike.c:179-214):
        // `PlayerRideWaterCurrent` on flat ground is MOVE_SPEED_FAST_2 (16 px in
        // 6 frames), the slope's roll `PlayerWalkFaster` is FASTER (4 px a
        // frame) and climbing it `PlayerWalkNormal` is NORMAL (1 px a frame) —
        // none of them the generic 2 px the rider flag above implies. Latched
        // while the actor is idle: the ROM fixes a movement action's speed for
        // its whole tile.
        if !self.actor.is_moving() {
            let bike = if self.surfing {
                Some(firered_data::movement::Speed::Fast)
            } else if !self.bike_riding {
                None
            } else if self.slope_roll {
                Some(firered_data::movement::Speed::Faster)
            } else if slope_climb {
                Some(firered_data::movement::Speed::Normal)
            } else {
                Some(firered_data::movement::Speed::Fast2)
            };
            self.actor.set_step_speed(bike.map(|s| MT as f32 / s.frames() as f32));
        }
        // A tile forced movement overrides the pad — the ROM runs
        // `TryDoMetatileBehaviorForcedMovement` ahead of the keypad and the
        // held movement swallows it while it plays (`player_step`,
        // src/field_player_avatar.c:136-155); a *blocked* one hands the frame
        // back (`DoForcedMovement` returns 0), so the pad is read.
        // player_step clears disableAnim before selecting a new pad/forced
        // action, but never while an existing held walk is still running.
        if !forced_step && !hopping && !self.field_controls_locked()
            && !self.actor.is_moving() && self.player_script_walk().is_none() {
            if let Some(slot)=self.object_slot_for(ObjectSlotOwner::Player) {self.object_animation_control[slot].disable=false;}
        }
        let dir = if forced_step && !hopping {
            self.player_script_dir
        } else if self.field_controls_locked() {
            // DoCB1_Overworld gates player_step itself on the field lock
            // (src/overworld.c:1406-1420), including its tile-forced and bike
            // dispatchers. An already issued held movement still runs in
            // AnimateSprites; a locked current must not issue another walk
            // beside the script's applymovement.
            None
        } else {
            match (hopping, self.current_push) {
                (true, _) => None,
                (false, Some((d, _))) => {
                    if self.start_forced_step(d) {
                        None
                    } else {
                        held
                    }
                }
                (false, None) => {
                    if self.slope_roll {
                        // `BikeTransition_Downhill` (src/bike.c:199-207).
                        Some(Direction::Down)
                    } else if bike_turning {
                        // `BikeTransition_TurnDirection`'s beat (:151-161): the
                        // facing already moved, the bike did not.
                        None
                    } else {
                        held
                    }
                }
            }
        };
        // `FieldInput_HandleCancelSignpost` (src/field_control_avatar.c:
        // 301-330): a box armed for it (`SetWalkingIntoSignVars`, the
        // walk-into-sign reading, the sign lady's own TRAINER TIPS page) is
        // dismissed by holding a direction *away* from it. The 6-frame inhibit
        // keeps the step that opened the box from closing it again, and
        // `DisableMsgBoxWalkaway` keeps a must-read box up. The frame steps
        // nothing — the ROM locks the field while its cancel script runs.
        // `TrySetUpWalkIntoSignpostScript` (src/field_control_avatar.c:745):
        // holding a direction the player already faces against a board reads it
        // without an A — and the frame steps nothing (the script takes over).
        // The reading is the *field-input* layer's, not the step's: it reads
        // the pad where `player_step` would still be swallowing it (a bump, a
        // turn beat) — `ProcessPlayerFieldInput` runs ahead of it
        // (overworld.c:1397-1408) and only wants the player facing the pad.
        let mut bumped_sign = false;
        if (!buttons_off || bump_locks || turn_beat_frame)
            && !self.field_controls_locked()
            && !forced_step
            && self.dialogue.is_none()
            && self.script_run.is_none()
            && Self::held_direction(input) == Some(facing_at_start)
        {
            if let Some(row) = self.facing_signpost_row() {
                if let Some(text) = firered_data::text_lines::line(row.text) {
                    self.msg_signpost = true;
                    // `SetUpWalkIntoSignScript` (src/field_control_avatar.c:
                    // 805-812): the walk-into-sign box is the cancelable one —
                    // hold a direction away from it and it closes.
                    self.walkaway_inhibit = 6;
                    self.msgbox_cancelable = true;
                    self.dialogue =
                        Some(Dialogue::with_names(&text, &self.player_name, &self.rival_name));
                    bumped_sign = true;
                }
            }
        }
        // The tile the player is stepping off, for the tall grass rustle's own
        // coords (`previousCoords`): the actor's `tile()` is the destination by
        // the time this frame's step is under way.
        let step_from = self.actor.tile();
        let was_moving = self.actor.is_moving();
        let arrived = if hopping || bumped_sign {
            None // a hop's own landing calls `on_arrive`; so does the box
        } else if forced_step {
            // A cutscene walk (`applymovement LOCALID_PLAYER`) is a forced
            // movement: it walks where the script says, walls included.
            self.actor.update(dir, &ScriptedMove)
        } else {
            self.actor.update(
                dir,
                &Collide {
                    registry: &self.registry,
                    map: &self.map,
                    events: &self.events,
                    npcs: &self.npcs,
                    from: self.actor.tile(),
                    elevation: self.player_elevation.as_ref().map(|e| e.current),
                    objects: Some(self.object_collision_samples()),
                },
            )
        };
        // FireRedActor::update restores the visual facing under a lock
        // without resetting its independent movement direction.
        // `GroundEffect_StepOnTallGrass` (src/event_object_movement.c:8456-8470):
        // the frame a step *begins*, on the tile being entered — the actor's
        // `tile()` has already moved to it, exactly as the ROM's
        // `InitNpcForMovement` shifts `currentCoords` before the ground-effect
        // pass reads it (M995).
        if !was_moving && self.actor.is_moving() {
            self.set_player_copyable_movement(2);
            let running=self.actor.is_running();
            if !self.spin_push && !forced_step {
                let action = if self.bike_riding {
                    if slope_climb {0x10} else if self.slope_roll {0x35} else {0x31}
                } else if self.surfing {0x1d} else if running {0x3d} else {0x10};
                let movement = action + Self::saved_direction(self.actor.movement_direction());
                self.record_quest_log_player_action(movement);
            }
            self.walk_player_animation(if self.surfing || running {firered_data::movement::Speed::Fast} else {firered_data::movement::Speed::Normal},
                running && !self.bike_riding && !self.spin_push && !self.player_riding);
            let (nx, ny) = self.actor.tile();
            self.spawn_grass_rustle(nx, ny, step_from, RustleOwner::Player, false);
        }
        if let Some((x, y)) = arrived {
            self.player_animation.paused=true;
            self.walk_parity = !self.walk_parity; // alternate legs next step
            self.on_arrive(x, y);
        } else {
            // Standing still does *not* reset the walk rhythm: the ROM's
            // sprite keeps the Go anim paused on the still of the leg the last
            // movement used, and `SetStepAnimHandleAlternation` reads exactly
            // that index, so the next walk (or beat) takes the other leg
            // across the gap (M998 measured it off the ROM: a step that led
            // leg A leaves index 1 behind, and the bump beat that follows
            // starts on index 2 = leg B). Only a map load re-seats the sprite
            // (`enter_map`/`teleport`).
            // No movement this frame: blocked (wall/boulder/edge) — end any
            // tile ride (its flag would otherwise keep it on). A ride the
            // executor is walking (`start_forced_step`) is not "no movement",
            // though: its flag has to survive the step it owns.
            if !self.field_controls_locked() && self.player_script_walk().is_none() {
                self.current_push = None;self.end_forced_movement();
            }
            // Doors (facing up at a warp door) and arrow mats fire on held
            // direction while stationary, not on step completion.
            // The field-input layer is not gated by the *bump*: `TryArrowWarp`
            // and `TryDoorWarp` read the pad in `field_control_avatar.c`, ahead
            // of `player_step` (`TryInterruptObjectEventSpecialAnim`) — but a
            // locked field (`sLockFieldControls`, the push among them) gates
            // `ProcessPlayerFieldInput` itself (overworld.c:1397-1403).
            // (The pad is passed as it stands, without the frame-start facing
            // check the ROM's own `playerDirection` comparison makes — the
            // port has always read a turning press' mat on the press' own
            // frame, one ahead of the ROM; see docs/regression-m994 §4.)
            self.try_interactive_warp(if self.field_controls_locked() {
                None
            } else {
                Self::held_direction(input)
            });
            // Strength first: a held direction pushes an adjacent boulder one
            // tile (once per stationary press — not again while stepping in).
            // A push that starts is the ROM's `COLLISION_PUSHED_BOULDER`, so
            // it is neither cued nor posed as a wall bump; one that cannot move
            // leaves the collision a plain object event (`TryPushBoulder`'s
            // answers inside `CheckForObjectEventCollision`,
            // src/field_player_avatar.c:568-586).
            // Strength collision was resolved once in CB1 before tasks and
            // sprites. A successful push owns the pad until the next CB1
            // after DoBoulderFinish unlocks it; never create it again here.
            let pushed = self.boulder_push.is_some();
            // Walking into an obstacle: `PlayerNotOnBikeCollide` →
            // `PlayCollisionSoundIfNotFacingWarp` → SE_WALL_HIT, skipped when
            // the tile ahead is a warp door / arrow mat (src/field_player_avatar.c:
            // 884-888, 1013-1035) or the push just started. The cue comes once
            // per beat — thirty-two frames on foot, sixteen on the bike
            // (`bump_cycle`) — and `bump_frames` is the beat's own clock (1..=cycle
            // while it plays, 0 when there is none): the action is a held
            // movement, so a beat that is running finishes even if the pad is
            // released, and the key still held past it starts a fresh one.
            // …and the beat that has just run its cycle out hands the next one
            // the other leg: the sprite is left paused on its still, which is
            // the half `SetStepAnimHandleAlternation` maps to the opposite leg
            // (src/event_object_movement.c:4747-4764 — measured, M998 §1:
            // consecutive beats alternate, leg B then leg A).
            if self.bump_frames >= self.bump_cycle() {
                self.bump_frames = 0;
                self.walk_parity = !self.walk_parity;
            }
            if let Some(dir) = dir {
                if pushed || self.actor.is_moving() {
                    // `COLLISION_PUSHED_BOULDER` never reaches the collide
                    // call: the push scene's own in-place owns the player.
                    self.bump_frames = 0;
                } else if self.bump_frames == 0 {
                    if !self.facing_warp_tile(dir) {
                        self.sfx.play(firered_data::sfx::SE_WALL_HIT);
                    }
                    self.bump_frames = 1;
                    self.set_player_copyable_movement(2);
                    let action=if self.bike_riding {0x25} else {0x21};
                    self.record_quest_log_player_action(action+Self::saved_direction(dir));
                    self.walk_player_animation(firered_data::movement::Speed::Normal,false);
                } else {
                    self.bump_frames += 1;
                }
            } else if self.actor.is_moving() || self.boulder_push.is_some() {
                self.bump_frames = 0;
            } else if self.bump_frames > 0 {
                // The action is a held movement: a beat that is running plays
                // out — and keeps the pad (`buttons_off`) — without one.
                self.bump_frames += 1;
            }
        }

        // Slow Step1 extends the delay before its final pause as well.
        if !self.bike_riding && self.bump_frames>0 && self.bump_frames%2==0 {
            self.player_animation.delay=(self.player_animation.delay+1)&63;
        }
        if self.turn_beat==TURN_BEAT_FRAMES || self.bump_frames==self.bump_cycle() {
            self.player_animation.paused=true;
        }
        // The tall grass rustles' owner half, the frame's walkers having moved:
        // the ROM's own rustle logic is a *sprite callback*, and `AnimateSprites`
        // runs the object events (the low sprite ids) before the field effects
        // (created at the end of the array) — so it reads `currentCoords` /
        // `previousCoords` as this frame's step left them, not as they were
        // before it (docs/regression-m1002 §1).
        self.tick_pending_grass();
        self.tick_pending_dust();
        self.tick_field_shadows();


        self.center_camera();
        self.camera.update(dt.as_secs_f32().max(0.0));
    }

}
