use super::*;

impl FireRedGame {
    /// Any party mon knows SURF (deep water becomes walkable).
    pub(super) fn has_surf(&self) -> bool {
        self.party.iter().any(|m| m.moves.iter().any(|(n, _)| n == "SURF"))
    }

    /// `PartyHasMonWithSurf` (src/field_player_avatar.c:1184-1198): nobody can
    /// be sent out to SURF while the player already is on the water, so this
    /// is FALSE for a surfer whatever the party knows.
    pub(super) fn party_has_mon_with_surf(&self) -> bool {
        !self.surfing && self.has_surf()
    }

    /// The tile under the avatar is surfable water — the ROM's own reading of
    /// `PLAYER_AVATAR_FLAG_SURFING` after a load
    /// (`GetAdjustedInitialTransitionFlags`, src/overworld.c:877-898), with
    /// the two Seafoam current floors on foot
    /// (`MetatileBehavior_IsSurfableInSeafoamIslands`, :896-897 — their water
    /// tiles are the ones the current sweeps the player across).
    pub(super) fn on_water_tile(&self) -> bool {
        if matches!(self.map.name(), "SeafoamIslands_B3F" | "SeafoamIslands_B4F") {
            return false;
        }
        let (tx, ty) = self.actor.tile();
        firered_data::battle_bg::is_surfable(self.map.behavior_at(tx, ty))
    }

    /// Apply the surf transition requested by a scripted warp callback.
    pub(super) fn force_surf_avatar(&mut self) {
        // QL_GfxTransition_StartSurf does not recreate an existing surf
        // avatar or its field effect when another script requests surfing.
        if self.surfing { return; }
        self.bike_riding = false;
        self.surfing = true;
        self.player_riding = true;
        self.surf_blob = Some(SurfBlob { tile: self.actor.tile(), t: 0 });
        self.reset_player_animation();
    }

    /// `IsPlayerSurfingNorth` (src/field_player_avatar.c:1201-1207): facing
    /// north *while surfing* is WATERFALL's own gate.
    pub(super) fn surfing_north(&self) -> bool {
        self.surfing && self.actor.facing() == Direction::Up
    }

    /// Keep [`Self::surfing`] in step with the tile the player has just
    /// arrived on — the port's water entry is the walk itself (M370), where
    /// the ROM raises the flag in `FldEff_UseSurf` and drops it in
    /// `CreateStopSurfingTask` (src/field_player_avatar.c:1573-1590) as the
    /// surfer steps back onto land. Returns TRUE when it changed.
    pub(super) fn update_surfing(&mut self) -> bool {
        // Seafoam's initial map-load rule chooses on-foot even on water.
        // Once its fall/warp callback requests surf, subsequent water steps
        // retain that avatar; the initial-state rule is not a dismount rule.
        let on_water = if matches!(self.map.name(), "SeafoamIslands_B3F" | "SeafoamIslands_B4F") {
            let (x, y) = self.actor.tile();
            self.surfing && firered_data::battle_bg::is_surfable(self.map.behavior_at(x, y))
        } else { self.on_water_tile() };
        if on_water == self.surfing {
            self.player_riding=on_water;
            if on_water {
                if let Some(b)=self.surf_blob.as_mut() {b.tile=self.actor.tile();}
                else {self.surf_blob=Some(SurfBlob {tile:self.actor.tile(),t:0});}
            } else {self.surf_blob=None;}
            return false;
        }
        self.surfing = on_water;
        if on_water {
            self.start_surf_music();
            self.player_riding = true;
            self.surf_blob = Some(SurfBlob { tile: self.actor.tile(), t: 0 });
        } else {
            // `CreateStopSurfingTask`: `PLAYER_AVATAR_FLAG_SURFING` off, the
            // avatar back on foot and the map's own song back
            // (`Overworld_ChangeMusicToDefault`).
            self.player_riding = false;
            self.surf_blob = None;
            self.play_map_music();
        }
        true
    }

    /// `FldEff_UseSurf`'s own hand-over (src/field_effect.c:2986-2988):
    /// `Overworld_ClearSavedMusic`, then `Overworld_ChangeMusicTo(MUS_SURF)`
    /// when the section lets it (`Overworld_MusicCanOverrideMapMusic`).
    pub(super) fn start_surf_music(&mut self) {
        self.saved_bgm = None;
        if self.music_can_override(firered_data::sfx::MUS_SURF) {
            self.sfx.bgm(firered_data::sfx::MUS_SURF);
        }
    }

    /// `FldEff_UseWaterfall`'s creation half (`Task_UseWaterfall`,
    /// src/field_effect.c:1605-1617): the task takes the party slot the move
    /// named (`waterfall_1` hands it to the show-mon beat) and the chain runs
    /// on `[`WaterfallClimb`]`.
    pub(super) fn start_waterfall_climb(&mut self) -> bool {
        if self.waterfall.is_some() {
            return false;
        }
        let slot = self
            .field_effect_args
            .get(&0)
            .copied()
            .map(usize::from)
            .unwrap_or(0)
            .min(self.party.len().saturating_sub(1));
        self.waterfall = Some(WaterfallClimb {
            step: 0,
            left: 0,
            mon: slot,
        });
        self.script_overlay = Some(ScriptOverlay::Waterfall);
        true
    }

    pub(super) fn begin_waterfall_step(&mut self,w:&mut WaterfallClimb) {
        self.set_player_facing(Direction::Up);
        self.walk_player_animation(firered_data::movement::Speed::Slower,false);
        let from=self.actor.tile();if let Some(slot)=self.object_slot_for(ObjectSlotOwner::Player) {
            self.object_coordinates[slot].set_port_pair((from.0,from.1-1),from);
        }
        w.left=WATERFALL_STEP_FRAMES;w.step=2;
    }

    pub(super) fn advance_waterfall_step(&mut self,w:&mut WaterfallClimb) {
        let elapsed=WATERFALL_STEP_FRAMES-w.left;
        if elapsed%2==0 {self.actor.nudge(0.0,-1.0);}
        w.left-=1;
        if w.left==0 {
            let (x,y)=self.actor.tile();self.actor.place(x,y-1,Direction::Up);
            if let Some(slot)=self.object_slot_for(ObjectSlotOwner::Player) {self.object_coordinates[slot].reposition_port((x,y-1));}
            self.player_animation.paused=true;
            // Task observes held completion on the next callback.
            w.step=3;
        }
    }

    /// Native task checks the previous held callback before issuing the next
    /// WalkSlower; its first sprite callback moves in that same frame.
    pub(super) fn tick_waterfall(&mut self) -> bool {
        let Some(mut w)=self.waterfall.take() else {return false;};
        match w.step {
            0 => {
                self.field_effect_args.insert(0,w.mon as u16);self.start_show_mon(None);
                if let Some(s)=self.show_mon.as_mut() {s.toss=0;}
                self.script_overlay=Some(ScriptOverlay::Waterfall);w.step=1;
            }
            1 => {if self.show_mon.is_none() {self.begin_waterfall_step(&mut w);self.advance_waterfall_step(&mut w);}}
            2 => self.advance_waterfall_step(&mut w),
            3 => {
                let (x,y)=self.actor.tile();
                if self.map.behavior_at(x,y)==MB_WATERFALL {
                    self.begin_waterfall_step(&mut w);self.advance_waterfall_step(&mut w);
                } else {self.on_arrive(x,y);return false;}
            }
            _=>{}
        }
        self.waterfall=Some(w);true
    }

    /// `DisplayCantUseSurfMessage` (src/party_menu.c:4079-4096) — SURF's own
    /// four-way refusal, in the ROM's order.
    pub(super) fn cant_use_surf_message(&self) -> &'static str {
        use firered_data::party_menu as pm;
        if self.surfing {
            // `TestPlayerAvatarFlags(PLAYER_AVATAR_FLAG_SURFING)`.
            return pm::ALREADY_SURFING;
        }
        // `DisplayCantUseSurfMessage`'s second branch: the tile in front is a
        // current (`MetatileBehavior_IsFastWater`).
        let (fx, fy) = self.facing_tile();
        if self.map.behavior_at(fx, fy) == firered_data::battle_bg::behavior::FAST_WATER {
            return pm::CURRENT_TOO_FAST;
        }
        // The cycling road (:4086-4088): `MAP_GROUP(MAP_ROUTE17)` with the
        // map number of Route 17 or Route 18 — both live in the same group
        // (data/maps/map_groups.json), so this is simply the two maps.
        if matches!(self.map.name(), "Route17" | "Route18") {
            return pm::ENJOY_CYCLING;
        }
        pm::CANT_SURF_HERE
    }

    pub(super) fn player_field_collision_at(&self,x:i32,y:i32)->FieldCollision {
        Collide {registry:&self.registry,map:&self.map,events:&self.events,npcs:&self.npcs,
            from:self.actor.tile(),elevation:self.player_elevation.as_ref().map(|e|e.current),
            objects:Some(self.object_collision_samples())}.collision_at(x,y)
    }

    /// `IsPlayerFacingSurfableFishableWater` (src/field_player_avatar.c:
    /// 1209-1222): the tile in front is a water tile *and* its elevation
    /// differs from the player's (`COLLISION_ELEVATION_MISMATCH`) while the
    /// player stands at elevation 3 — the Kanto shore's own step down onto the
    /// water (`IsElevationMismatchAt`, src/event_object_movement.c:8346).
    pub(super) fn facing_surfable_fishable_water(&self) -> bool {
        let (fx,fy)=self.facing_tile();
        self.player_elevation.as_ref().map(|e|e.current).unwrap_or(0)==3
            && self.player_field_collision_at(fx,fy)==FieldCollision::ElevationMismatch
            && is_water_behavior(virtual_grid_behavior(&self.map,&self.events,&self.registry,fx,fy))
    }

    /// `FieldCallback_Surf` (src/party_menu.c:4056-4059) → `FldEff_UseSurf`
    /// (src/field_effect.c:2982-3068): the field's own task, the one the M847
    /// stub stood in for. It runs on `surf_effect` (see [`SurfFieldEffect`]):
    /// the toss, the show-mon beat, the ride's jump and the blob — the song
    /// goes over right away (`FldEff_UseSurf`'s first act, :2986-2988).
    pub(super) fn surf_from_party(&mut self) {
        self.start_surf_music();
        // `FieldCallback_PrepareFadeInFromMenu` (src/party_menu.c:4003-4013):
        // the field fades in from the black the page's exit left
        // (`FadeInFromBlack` = `BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0,
        // RGB_BLACK)`, sixteen frames), and `Task_FieldMoveWaitForFade` hands
        // the work to the effect once it lands (`gPostMenuFieldCallback` =
        // `FieldCallback_Surf`). The effect's own first step drives that
        // blend, so it is exact whether or not the frame is otherwise busy.
        self.fade_level = 1.0;
        self.fade_color = (0.0, 0.0, 0.0);
        self.start_surf_effect();
    }

    /// The blob's own clock (`sSurfBlobAnim_*`'s `ANIMCMD_FRAME(x, 48)`): one
    /// frame a frame while the player rides.
    pub(super) fn tick_surf_blob(&mut self) {
        if let Some(b) = self.surf_blob.as_mut() {
            b.t = b.t.wrapping_add(1);
        }
    }

    /// `FldEff_UseSurf`'s own task (`Task_FldEffUseSurf`, src/field_effect.c:
    /// 2992-3068), one frame a frame. `false` once it is over (the ROM's
    /// `FieldEffectActiveListRemove` + `DestroyTask`).
    pub(super) fn advance_surf_mount_jump(&mut self, e: &mut SurfFieldEffect) {
        let total = firered_data::movement::JumpDistance::Normal.special_frames();
        let elapsed = total - e.jump;
        if elapsed % 2 == 0 {
            // `!(sprite->sTimer & 1)` → `Step1`: one pixel every other
            // frame (the ROM's `InitJump` puts the *coords* on the
            // destination and slides the sprite, which is the same
            // screen motion the nudge + camera makes here).
            let (dx, dy) = self.facing_delta();
            self.actor.nudge(dx as f32, dy as f32);
        }
        self.player_jump_z =
            firered_data::movement::JumpDistance::Normal.arc_y_special(elapsed);
        e.jump = e.jump.saturating_sub(1);
        if e.jump == 0 {
            self.player_jump_z = 0;
            self.actor.place(e.dest.0, e.dest.1, self.actor.facing());
            if let Some(slot)=self.object_slot_for(ObjectSlotOwner::Player) {self.object_coordinates[slot].reposition_port(e.dest);}
            self.player_animation.paused=true;
            e.step = 5;
        }
    }

    pub(super) fn tick_surf_effect(&mut self) -> bool {
        let Some(mut e) = self.surf_effect.take() else {
            return false;
        };
        match e.step {
            // `UseSurfEffect_1`: lock the field, freeze the objects, prevent
            // steps, raise `PLAYER_AVATAR_FLAG_SURFING` and resolve the tile
            // in front (`PlayerGetDestCoords` + `MoveCoords`) — the tile the
            // blob is born on and the jump lands on.
            0 => {
                if e.hold > 0 {
                    // The field is back but the screen is still black: the
                    // ROM holds it there before `FadeInFromBlack`'s first step.
                    e.hold -= 1;
                    self.fade_level = 1.0;
                } else {
                    // `Task_FieldMoveWaitForFade`: `FadeInFromBlack`'s blend —
                    // y runs 16 → 0 two steps every other frame (the ROM's
                    // BG/OBJ alternation), sixteen frames — and then the effect
                    // proper starts.
                    let y = 16 - (e.fade / 2) * 2;
                    self.fade_level = y as f32 / 16.0;
                    e.fade += 1;
                    if y == 0 {
                        self.fade_level = 0.0;
                        // UseSurfEffect_1 freezes non-player objects; their
                        // sprite animation pauses as well as their field AI.
                        for i in 0..self.npcs.len() {self.freeze_npc(i);}
                        for i in 0..self.camera_events.len() {self.freeze_camera_event(i);}
                        self.surfing = true;
                        let (fx, fy) = self.facing_tile();
                        e.dest = (fx, fy);
                        e.step = 1;
                    }
                }
            }
            // `UseSurfEffect_2`: a beat of standing (`UseSurfEffect_1` and
            // this step's wait for the movement), then the player's toss —
            // `StartPlayerAvatarSummonMonForFieldMoveAnim` + `MOVEMENT_
            // ACTION_START_ANIM_IN_DIRECTION`, `sAnim_FieldMove`'s 24 frames.
            1 => {
                if e.wait > 0 {
                    e.wait -= 1;
                } else if e.toss > 0 {
                    e.toss -= 1;
                } else {
                    e.step = 2;
                }
            }
            // `UseSurfEffect_3` + `_4`'s first half: `FLDEFF_FIELD_MOVE_SHOW_
            // MON_INIT` with the slot | 0x80000000, then wait the beat out.
            2 => {
                let slot = e.mon as u16;
                self.field_effect_args.insert(0, slot);
                self.start_show_mon(None);
                // `UseSurfEffect_3` starts the beat's *init* effect, not
                // `CreateFieldEffectShowMon`: this chain's own toss (the step
                // above) is the only one, so the beat must not replay it.
                if let Some(s) = self.show_mon.as_mut() {
                    s.toss = 0;
                }
                // The beat is *inside* this task (`UseSurfEffect_3` waits for
                // it to leave the active list) — the overlay goes straight
                // back so the chain keeps running it.
                self.script_overlay = Some(ScriptOverlay::Surf);
                e.step = 3;
            }
            3 => {
                if self.show_mon.is_none() {
                    // `UseSurfEffect_4`: the avatar becomes the surfer
                    // (`GetPlayerAvatarGraphicsIdByStateId(PLAYER_AVATAR_GFX_
                    // RIDE)`), the jump starts (`GetJumpSpecialMovementAction`
                    // — the get-on picture with the high arc) and the blob is
                    // created on the destination tile.
                    self.player_riding=true;
                    self.start_player_surf_jump_animation(self.actor.movement_direction());
                    if let Some(slot)=self.object_slot_for(ObjectSlotOwner::Player) {self.object_coordinates[slot].set_port_pair(e.dest,self.actor.tile());}
                    e.jump=firered_data::movement::JumpDistance::Normal.special_frames();
                    self.surf_blob=Some(SurfBlob {tile:e.dest,t:0});
                    e.step=4;
                    self.advance_surf_mount_jump(&mut e);
                }
            }
            4 => {
                // The jump (`DoJumpSpecialSpriteMovement`): 32 frames, one
                // pixel every *other* frame, the high arc read at half speed —
                // and then the player owns the tile (`UseSurfEffect_5`'s
                // face-direction).
                self.advance_surf_mount_jump(&mut e);
            }

            // `UseSurfEffect_5`'s tail: the bob state goes on, the field
            // unlocks and the help context becomes the surfing one.
            _ => {
                self.player_jump_z = 0;
                self.surf_effect=None;
                self.unfreeze_npcs();
                self.face_player_animation();
                self.on_arrive(e.dest.0,e.dest.1);
                return false;
            }
        }
        self.surf_effect = Some(e);
        true
    }

    /// `FldEff_UseSurf`'s creation half: `gTasks[taskId].data[15] =
    /// gFieldEffectArguments[0]` (the slot the page's row named) and the
    /// task's step 0.
    pub(super) fn start_surf_effect(&mut self) {
        let slot = self
            .field_effect_args
            .get(&0)
            .copied()
            .map(usize::from)
            .unwrap_or(0)
            .min(self.party.len().saturating_sub(1));
        self.surf_effect = Some(SurfFieldEffect {
            step: 0,
            hold: SURF_BLACK_HOLD_FRAMES,
            wait: SURF_SETTLE_FRAMES,
            toss: SURF_TOSS_FRAMES,
            mon: slot,
            dest: self.facing_tile(),
            jump: 0,
            fade: 0,
        });
        self.script_overlay = Some(ScriptOverlay::Surf);
    }

    /// `FLDEFF_SURF_BLOB`'s sprite at `blob`'s tile: `FldEff_SurfBlob` puts it
    /// at the tile's own coords + (8, 8) (`SetSpritePosToOffsetMapCoords`),
    /// which for the 32x32 art is the tile's centre; the animation follows the
    /// player's movement direction (`SynchroniseSurfAnim`: south 0/1, north
    /// 2/3, west 4/5, east = west flipped) with 48 frames a picture, and while
    /// a picture's *second* frame shows the player rides one pixel lower
    /// (`CreateBobbingEffect`'s `if (surfBlobSprite->animCmdIndex != 0)
    /// playerSprite->y2++`).
    pub(super) fn draw_surf_blob(&self, fb: &mut FrameBuffer, cam_x: i32, cam_y: i32, blob: &SurfBlob) {
        let facing = self.actor.facing();
        let flip = facing == Direction::Right;
        let pair = match facing {
            Direction::Down => 0,
            Direction::Up => 2,
            Direction::Left | Direction::Right => 4,
        };
        // 48 frames a picture, then its partner (the anims' `ANIMCMD_FRAME(x, 48)`).
        let frame = pair + ((blob.t / 48) % 2) as usize;
        let sheet = firered_data::maps::SpriteSheet::surf_blob();
        // BOB_PLAYER_AND_MON tracks the player's sprite position; get-on/off
        // uses BOB_MON_ONLY and leaves the blob on its water tile.
        let (x,y)=if self.surf_effect.is_none() && self.stop_surf.is_none() {
            (
                firered_data::platform::round_f32_i32(self.actor.px()),
                firered_data::platform::round_f32_i32(self.actor.py()),
            )
        } else {(blob.tile.0*MT,blob.tile.1*MT)};
        let cx=x+MT/2-cam_x;
        let cy=y+MT/2-cam_y;
        for fy in 0..32 {
            let py = cy - 16 + fy as i32;
            if py < 0 || py >= SCREEN_H {
                continue;
            }
            for fx in 0..32 {
                let src_fx = if flip { 31 - fx } else { fx };
                let c = sheet.pixel(frame, src_fx, fy);
                if c.a == 0 {
                    continue;
                }
                let px = cx - 16 + fx as i32;
                if px < 0 || px >= SCREEN_W {
                    continue;
                }
                fb.set_pixel(px as u32, py as u32, self.sweet_scent_colour(c,true));
            }
        }
    }

    /// `sAnim_FieldMove` (src/data/object_events/object_event_anims.h:633-640,
    /// `ANIMCMD_FRAME(0..3, 4)` then `ANIMCMD_FRAME(4, 8)`): the 24 frames the
    /// player holds while a field move is summoned, drawn with `toss` frames
    /// still to run.
    pub(super) fn draw_field_move_toss(&self, fb: &mut FrameBuffer, cam_x: i32, cam_y: i32, toss: u32) {
        // Stretch all five native poses across the authored duration.
        let total = firered_data::field_animation::settings().toss_frames.max(1) as u32;
        let frame = match 24 * total.saturating_sub(toss) / total {
            0..=3 => 0,
            4..=7 => 1,
            8..=11 => 2,
            12..=15 => 3,
            _ => 4,
        };
        let sheet = firered_data::maps::SpriteSheet::player_field_move_for_gender(self.player_female);
        let screen_x = firered_data::platform::round_f32_i32(self.actor.px()) - cam_x;
        let screen_y = firered_data::platform::round_f32_i32(self.actor.py()) - cam_y - MT;
        for fy in 0..PLAYER_FRAME_H {
            let py = screen_y + fy as i32;
            if py < 0 || py >= SCREEN_H {
                continue;
            }
            for fx in 0..PLAYER_FRAME_W {
                let c = sheet.pixel(frame, fx, fy);
                if c.a == 0 {
                    continue;
                }
                let px = screen_x + fx as i32;
                if px < 0 || px >= SCREEN_W {
                    continue;
                }
                fb.set_pixel(px as u32, py as u32, c);
            }
        }
    }

    /// `CreateBobbingEffect`'s own pixel (src/field_effect_helpers.c:1041-1060):
    /// the player rides one pixel lower while the blob shows the *second*
    /// picture of its pair (`surfBlobSprite->animCmdIndex != 0`); the blob
    /// itself never moves (`sBobDirection` starts at 0 and stays there, the
    /// ROM's own quirk). The stop-surfing hop sets the blob to `BOB_MON_ONLY`
    /// (`Task_StopSurfingInit`), which leaves the player still.
    pub(super) fn surf_blob_bob(&self) -> i32 {
        if self.stop_surf.is_some() {
            return 0;
        }
        self.surf_blob
            .as_ref()
            .map_or(0, |b| ((b.t / 48) % 2) as i32)
    }

    /// `CanStopSurfing` (src/field_player_avatar.c:597-611): surfing, the tile
    /// one step `dir` away at elevation 3, and nobody standing there — the
    /// shore's own step up (`COLLISION_STOP_SURFING`).
    pub(super) fn can_stop_surfing(&self, dir: Direction) -> bool {
        if !self.surfing {
            return false;
        }
        let (tx, ty) = self.actor.tile();
        let (dx, dy) = match dir {
            Direction::Down => (0, 1),
            Direction::Up => (0, -1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        };
        let (fx, fy) = (tx + dx, ty + dy);
        self.player_field_collision_at(fx,fy)==FieldCollision::ElevationMismatch
            && virtual_grid_elevation(&self.map,&self.events,&self.registry,fx,fy)==3
            && !self.object_collision_samples().iter().flatten().any(|o|
                o.owner!=ObjectSlotOwner::Player && o.current==(fx,fy)
                    && o.elevation.map_or(true,|e|e==0 || e==3))
    }

    /// `CreateStopSurfingTask`: the map's own song comes back, `PLAYER_AVATAR_
    /// FLAG_SURFING` goes off (on foot instead) and the hop starts — the
    /// avatar keeps the riding pictures until it lands.
    pub(super) fn start_player_surf_jump_animation(&mut self, dir: Direction) {
        if self.player_animation_graphics!=self.player_graphics_id() {self.reset_player_animation();}
        // InitJumpSpecial directly StartSpriteAnim; inanimate does not gate it.
        let direction=match dir {Direction::Down=>0,Direction::Up=>1,Direction::Left=>2,Direction::Right=>3};
        self.player_animation.start(20+direction);
        self.player_animation.paused=false;
    }

    pub(super) fn start_stop_surf(&mut self, dir: Direction) {
        if !self.can_stop_surfing(dir) {
            return;
        }
        self.record_and_stop_surf(dir);
    }

    pub(super) fn seafoam_current_landing(&mut self) {
        use crate::quest_log::PlaybackState;
        if self.quest_log_playback.as_ref().is_some_and(|q|
            matches!(q.action_state(), PlaybackState::Running | PlaybackState::ActionEnd))
        {
            return;
        }
        self.record_and_stop_surf(Direction::Up);
    }

    fn record_and_stop_surf(&mut self, dir: Direction) {
        if self.quest_log_state() == 1 {
            if let Some(actions) = self.quest_log_recording.as_mut().and_then(|r| r.actions_mut()) {
                // QL_PLAYER_GFX_STOP_SURF_S through QL_PLAYER_GFX_STOP_SURF_E.
                actions.record_graphics(4 + Self::saved_direction(dir), 16);
            }
        }
        self.create_stop_surf(dir);
    }

    /// CreateStopSurfingTask also runs from the Seafoam landing special,
    /// which already chose its destination and does not use collision input.
    pub(super) fn create_stop_surf(&mut self, dir: Direction) {
        self.surfing = false;
        self.saved_bgm = None; // Overworld_ClearSavedMusic before restoring default.
        self.play_map_music();
        let (tx, ty) = self.actor.tile();
        let (dx, dy) = match dir {
            Direction::Down => (0, 1),
            Direction::Up => (0, -1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        };
        self.set_player_facing(dir);
        self.start_player_surf_jump_animation(dir);
        if let Some(slot)=self.object_slot_for(ObjectSlotOwner::Player) {self.object_coordinates[slot].set_port_pair((tx+dx,ty+dy),(tx,ty));}
        self.stop_surf = Some(StopSurf {
            left: firered_data::movement::JumpDistance::Normal.special_frames(),
            dir,
            dest: (tx + dx, ty + dy),
        });
        // CreateStopSurfingTask issues held jump before this frame's sprite pass.
        self.tick_stop_surf();
    }

    /// One frame of the hop; `true` while it is in flight. The field stays
    /// locked until the landing (`Task_WaitStopSurfing` unlocks it, swaps the
    /// avatar back to `PLAYER_AVATAR_GFX_NORMAL` and destroys the blob).
    pub(super) fn tick_stop_surf(&mut self) -> bool {
        let Some(mut s) = self.stop_surf.take() else {
            return false;
        };
        if s.left==0 {
            // Task_WaitStopSurfing observes the previous sprite callback's
            // completion, then swaps graphics and issues a face action.
            self.player_riding=false;
            self.surf_blob=None;
            self.face_player_animation();
            self.on_arrive(s.dest.0,s.dest.1);
            return true; // the frame still belongs to the task, not pad input
        }
        let total = firered_data::movement::JumpDistance::Normal.special_frames();
        let elapsed = total - s.left;
        if elapsed % 2 == 0 {
            // `GetJumpSpecialWithEffectMovementAction` = `InitJumpSpecial` +
            // `DoJumpSpecialAnim`: the sprite slides a pixel every other frame
            // while `InitJump`'s own coords shift waits for the landing.
            let (dx, dy) = match s.dir {
                Direction::Down => (0, 1),
                Direction::Up => (0, -1),
                Direction::Left => (-1, 0),
                Direction::Right => (1, 0),
            };
            self.actor.nudge(dx as f32, dy as f32);
        }
        self.player_jump_z =
            firered_data::movement::JumpDistance::Normal.arc_y_special(elapsed);
        s.left -= 1;
        if s.left == 0 {
            self.player_jump_z=0;
            self.player_animation.paused=true;
            self.actor.place(s.dest.0,s.dest.1,s.dir);
            if let Some(slot)=self.object_slot_for(ObjectSlotOwner::Player) {self.object_coordinates[slot].reposition_port(s.dest);}
            // Keep ride graphics/blob until the following task callback.
        }
        self.stop_surf = Some(s);
        true
    }

    /// The player's own picture while riding the water: `sAnimTable_RedGreen
    /// Surf`'s facing pictures — south 0, north 1, west 2 (east is 2 flipped).
    /// The hop's `ANIM_GET_ON_OFF_POKEMON_*` pictures (9/10/11) are the *same*
    /// three through `sPicTable_RedSurf`, so the jump needs no picture of its
    /// own.
    pub(super) fn ride_frames(&self) -> (usize, bool) {
        (usize::from(self.player_animation.image),self.player_animation.h_flip)
    }

    pub(super) fn has_waterfall(&self) -> bool {
        self.party
            .iter()
            .any(|m| m.moves.iter().any(|(n, _)| n == "WATERFALL"))
    }

    /// `checkpartymove MOVE_WATERFALL`'s answer (`ScrCmd_checkpartymove`,
    /// src/scrcmd.c): the first slot whose moves include it, or `PARTY_SIZE`
    /// (6) when nobody does — the same reading `checkpartymove` itself uses.
    pub(super) fn waterfall_mon_slot(&self) -> u16 {
        self.party
            .iter()
            .position(|m| m.moves.iter().any(|(n, _)| n == "WATERFALL"))
            .map(|i| i as u16)
            .unwrap_or(6)
    }

}

/// The toss `UseSurfEffect_2` plays before the show-mon beat
/// (`MOVEMENT_ACTION_START_ANIM_IN_DIRECTION` over `sAnim_FieldMove`:
/// 4+4+4+4+8 = 24 frames — the beat itself replays nothing here, its own
/// `CreateFieldEffectShowMon` toss is for the *other* field moves).
pub(super) const SURF_TOSS_FRAMES: u32 = 24;

/// The field's own black hold between the page's exit fade and
/// `FadeInFromBlack` (measured: the ROM is black from +9 to +29 with the
/// fade-in on +30..+45; the port's page fade ends black at +9 too, so this is
/// the rest of it).
pub(super) const SURF_BLACK_HOLD_FRAMES: u32 = 16;

/// `UseSurfEffect_2`'s wait before the toss — the ROM stands seven frames
/// (the movement's own settle) before `sAnim_FieldMove` starts.
pub(super) const SURF_SETTLE_FRAMES: u32 = 7;

/// `FLDEFF_USE_SURF`'s task (`Task_FldEffUseSurf`, src/field_effect.c:
/// 2992-3068): the five `UseSurfEffect_*` steps, one a frame.
pub(super) struct SurfFieldEffect {
    /// `task->data[0]`: which `UseSurfEffect_*` is running.
    pub(super) step: u8,
    /// The field's own black hold before `FadeInFromBlack` starts: the ROM is
    /// black from the page's fade-out to frame +29 and its fade-in runs
    /// +30..+45 (`field_move_probe.lua`'s capture); the port's `Task_Close
    /// PartyMenu` fade leaves the screen black five frames in, so the rest is
    /// spelled out here.
    pub(super) hold: u32,
    /// `UseSurfEffect_2`'s wait for the player's movement before the toss
    /// starts — measured: the ROM stands seven frames, then tosses.
    pub(super) wait: u32,
    /// `UseSurfEffect_2`'s toss still to play (`sAnim_FieldMove`: 4+4+4+4+8).
    pub(super) toss: u32,
    /// `task->data[15]`: the party slot the page's row named.
    pub(super) mon: usize,
    /// `task->data[1..3]`: the tile in front (`PlayerGetDestCoords` +
    /// `MoveCoords`) — where the blob is born and the jump lands.
    pub(super) dest: (i32, i32),
    /// The jump's own countdown (`GetJumpSpecialMovementAction`).
    pub(super) jump: u32,
    /// `FadeInFromBlack`'s own clock, before the effect proper starts.
    pub(super) fade: u32,
}

/// `GetWalkSlowerMovementAction`'s own clock: `UpdateWalkSlowerAnim`
/// (src/event_object_movement.c:8959-8973) steps one pixel every *other* frame
/// until `tStepNo > 15` — the sixteenth pixel completes on callback31.
pub(super) const WATERFALL_STEP_FRAMES: u32 = 31;

/// `FLDEFF_USE_WATERFALL` in flight (`Task_UseWaterfall`, src/field_effect.c:
/// 1605-1665): the show-mon beat first, then one slow northward step a tile
/// while the player stands on `MB_WATERFALL`.
pub(super) struct WaterfallClimb {
    /// `task->data[0]`: 0 = `waterfall_1`'s beat, 1 = waiting it out, 2 = the
    /// walk (`waterfall_3`/`_4`).
    pub(super) step: u8,
    /// Frames left in the current step (`waterfall_4`'s wait).
    pub(super) left: u32,
    /// `task->data[1]`: the party slot `waterfall_1` hands the beat.
    pub(super) mon: usize,
}

/// `CreateStopSurfingTask` (src/field_player_avatar.c:1573-1640): the hop off
/// the water onto land. `Task_StopSurfingInit` starts
/// `GetJumpSpecialWithEffectMovementAction(direction)` — the same 32-frame
/// high-arc jump the ride's mount uses — and `Task_WaitStopSurfing` waits it
/// out, then swaps the avatar back to the walking sheet, destroys the blob
/// (`DestroySprite(fieldEffectSpriteId)`) and unlocks the field.
pub(super) struct StopSurf {
    /// `DoJumpSpecialSpriteMovement`'s own countdown (32 frames).
    pub(super) left: u32,
    /// The direction hopped.
    pub(super) dir: Direction,
    /// The land tile the hop lands on.
    pub(super) dest: (i32, i32),
}

/// The water blob (`FLDEFF_SURF_BLOB`, `FldEff_SurfBlob` /
/// `UpdateSurfBlobFieldEffect`, src/field_effect_helpers.c:944-1060): a 32x32
/// sprite centred on the tile the player rides — six pictures, two per
/// direction, holding 48 frames each, and the player one pixel lower while
/// the second of a pair shows (`CreateBobbingEffect`).
#[derive(Clone, Copy)]
pub struct SurfBlob {
    /// The tile it is pinned to (`SynchroniseSurfPosition` follows the
    /// player's coords; while riding that is the same tile).
    pub tile: (i32, i32),
    /// Frames since it was created: the animation's own clock.
    pub t: u32,
}
