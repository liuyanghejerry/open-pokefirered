use super::*;

impl<'a> MoveAnim<'a> {
    pub fn tick(&mut self) -> bool {
        if !self.active {return false;}
        if !self.begin_display_frame() { return true; }
        // Preserve the established combined display-tick contract for all
        // existing callers. Only the explicit native API changes phase order.
        self.tick_visual_callbacks();
        if self.main_move_controller {
            let previous_serial = self.next_task_serial;
            let before_script: [[i32; 2]; 4] = std::array::from_fn(|id|
                [self.battlers[id].x2 + self.shakes[id][0], self.battlers[id].y2 + self.shakes[id][1]]);
            self.tick_script_callback();
            // All CB1 initializers see the pre-translation anchors. The
            // newborn Lunge sprites first move them together in AnimateSprites.
            let attacker = self.battler_slot_of(ANIM_ATTACKER);
            let target = self.battler_slot_of(ANIM_TARGET);
            let fading = self.palette_fade.as_ref().is_some_and(ScriptFade::active);
            let mut new_sprite_palette = false;
            for sprite in self.sprites.iter_mut().filter(|s| s.age == 0) {
                if let SpriteMachine::Lunge { left, vel, vertical, target_side, stored_callback, .. } = &mut sprite.machine {
                    if *left > 0 {
                        *left -= 1;
                        let mon = &mut self.battlers[role_slot(*target_side, attacker, target)];
                        if *vertical { mon.y2 += *vel; } else { mon.x2 += *vel; }
                    } else { *stored_callback = true; }
                } else if let SpriteMachine::ComplexBlend(blend) = &mut sprite.machine {
                    // The initializer already wrote colors[0] before the
                    // sprite's first callback. A running monbg must sample it.
                    new_sprite_palette = true;
                    if let (_, Some(write)) = blend.step(fading) {
                        write.apply(&mut self.bg_palette_blend, &mut self.mon_palette_blend,
                                    &self.raw_bg_base, &mut self.raw_bg_faded);
                    }
                }
            }
            // RunTasks clones the battler after newborn Lunge/Dip sprites
            // have moved it in AnimateSprites (ReturnStrongestHit).
            for task in self.visual_tasks.iter_mut().filter(|t| t.serial > previous_serial) {
                if let TaskMachine::MonTrace(trace) = &mut task.machine {
                    trace.run_task(&mut self.battlers, &self.shakes);
                }
            }
            self.finish_new_palette_callbacks(previous_serial, new_sprite_palette);
            // In a combined tick, RunTasks was evaluated before the script.
            // Re-sample only the amplitude after CB1 has supplied its args,
            // without advancing the pattern or counting another callback.
            for task in &self.visual_tasks {
                if let TaskMachine::Extra(extra) = &task.machine {
                    if let extra_tasks::ExtraTask::PatternShake { slot, tick, alternate, vertical, .. } = **extra {
                        self.shakes[slot] = extra_tasks::ExtraTask::pattern_offset(
                            tick, alternate, vertical, self.args[1] as i16 as i32);
                    }
                }
            }
            for copy in self.mon_bg_copies.iter_mut().flatten().filter(|c| c.follow) {
                let id = copy.id;
                let offset = [self.battlers[id].x2 + self.shakes[id][0], self.battlers[id].y2 + self.shakes[id][1]];
                if copy.task_serial > previous_serial || offset != before_script[id] {
                    copy.offset = offset;
                }
            }
            self.tick_sound_tasks();
        } else {
            // General and Special scripts run as priority-ten tasks after
            // the priority-one sound tasks have already had their callback.
            self.tick_sound_tasks();
            self.tick_script_callback();
        }
        self.active
    }

    pub(in crate::move_anim) fn video_busy(&self) -> bool {
        self.video_work.is_some_and(|job| match job {
            VideoWork::LoadWindow { resume } | VideoWork::ClearWindow { resume } => self.frame < resume,
            VideoWork::FinishBgLoad { .. } => false,
        })
    }

    pub(in crate::move_anim) fn begin_display_frame(&mut self) -> bool {
        self.frame += 1;
        self.field_fade_first_line = 0;
        self.pan_writes.clear();
        if self.resume_sprite_batch {
            // A direct changebg transfers its palette even when CB1 is
            // interrupted before the remaining impact effects are created.
            if matches!(self.bg, Some(4 | 5)) {
                self.drawn_raw_bg[2] = self.raw_bg_faded[2];
                self.drawn_bg_palette_blend[2] = self.bg_palette_blend[2];
            }
            return true;
        }
        if let Some(VideoWork::ClearWindow { resume }) = self.video_work {
            // VBlank still publishes the palette and the cleared window.
            self.drawn_metal = self.metal;
            self.drawn_cure = self.cure;
            self.drawn_surf = self.surf;
            self.drawn_gray = self.gray;
            self.drawn_mon_palette_blend = self.mon_palette_blend;
            self.drawn_attract_alpha = self.live_attract_bg_alpha();
            match (&self.scanline_dx, &mut self.drawn_scanline_dx) {
                (Some(src), Some(dst)) => **dst = **src,
                (Some(src), None) => self.drawn_scanline_dx = Some(src.clone()),
                (None, _) => self.drawn_scanline_dx = None,
            }
            if self.frame >= resume { self.video_work = None; }
        }
        // Clearing a window stalls the next callbacks, but VBlank still
        // uploads the OAM prepared by the preceding AnimateSprites pass.
        if self.video_busy() {
            if matches!(self.video_work, Some(VideoWork::ClearWindow { .. })) {
                self.publish_sprite_oam();
            }
            return false;
        }
        if self.affine_batch_hold == Some(self.frame) {
            // VBlank uploads the field palette and the terrain's initial
            // scroll before RunTasks refreshes the monbg palette.
            let mut invert = self.inverted_palettes;
            for copy in self.drawn_mon_bg_copies() {
                let bank = 1 << (16 + copy.id);
                invert = (invert & !bank) | (self.drawn_inverted_palettes & bank);
            }
            self.drawn_inverted_palettes = invert;
            for task in &self.visual_tasks {
                if let TaskMachine::ShakeBattleTerrain(shake) = &task.machine {
                    self.uploaded_shake_bg3 = Some(shake.x_offset);
                    self.uploaded_shake_bg3_y = Some(shake.y_offset);
                }
            }
            return false;
        }
        self.affine_batch_hold = None;
        if !matches!(self.video_work, Some(VideoWork::LoadWindow { .. })) {
            self.publish_sprite_oam();
        }
        true
    }

    fn sort_sprite_slots(&mut self) {
        let previous_live = std::mem::replace(&mut self.previous_live_slots, self.sprites.len());
        if self.sprites.is_empty() { return; }
        // DestroySprite does not remove a slot from gSpriteOrder. Allocate
        // newborns in ascending slot order, then stably sort the whole list,
        // leaving vacant slots behind the live sprites in their old order.
        let old = &mut self.sprite_order;
        // CB1 allocates the next group before AnimateSprites can free the
        // preceding one. A bubble dying in this CB2 cannot be reused until
        // the next CB1 even though both callbacks share a display frame.
        let births = self.sprites.iter().filter(|s| s.oam_order == usize::MAX).count();
        let required = previous_live + births;
        if old.len() < required {
            old.extend(old.len()..required);
        }
        let mut vacant = vec![true; old.len()];
        for sp in &self.sprites {
            if sp.oam_order != usize::MAX { vacant[sp.oam_order] = false; }
        }
        for sp in &mut self.sprites {
            if sp.oam_order == usize::MAX {
                // A star still waiting for its initializer was born inside
                // AnimateSprites. It reuses a slot freed earlier in this pass.
                let first = if matches!(sp.machine, SpriteMachine::MiniStar { age: -1, .. }) {
                    0
                } else { previous_live };
                let i = (first..old.len()).filter(|&i| vacant[i]).min_by_key(|&i| old[i]).unwrap();
                sp.oam_order = i;
                vacant[i] = false;
            }
        }
        let mut indices: Vec<_> = (0..self.sprites.len()).collect();
        indices.sort_by_cached_key(|&i| self.sprite_oam_key(&self.sprites[i]));
        let mut next = Vec::with_capacity(self.sprite_order.len());
        for i in indices {
            let sp = &mut self.sprites[i];
            next.push(self.sprite_order[sp.oam_order]);
            sp.oam_order = next.len() - 1;
        }
        next.extend(self.sprite_order.iter().zip(vacant).filter_map(|(&slot, free)| free.then_some(slot)));
        self.sprite_order = next;
    }

    fn publish_sprite_oam(&mut self) {
        self.sort_sprite_slots();
        // The visible OAM still holds the preceding callbacks' positions and
        // visibility. Palette changes have their own VBlank transfer.
        for sprite in &mut self.sprites { sprite.sprite_palette_rotation = self.sprite_palette_rotation; }
        self.displayed_projectiles.clear();
        self.displayed_projectiles.extend(self.sprites.iter().filter(|sp| sp.uses_buffered_oam())
            // RunTasks creates these after BuildOamBuffer. Their first uploaded
            // OAM comes from the following frame's AnimateSprites pass.
            .filter(|sp| !matches!(sp.machine, SpriteMachine::ElectricBoltSegment { ticks: 1, .. }
                | SpriteMachine::Hailstone { tick: 0, .. }
                | SpriteMachine::FlashingHitSplat { age: 0, .. }))
            .filter(|sp| sp.counted || sp.age != 0 || !matches!(sp.template.as_str(),
                "sSpeedDustSpriteTemplate" | "sChargingParticleSpriteTemplate" | "sElectricBoltSegmentSpriteTemplate" | "gLightningSpriteTemplate"
                | "sAirCutterProjectileSpriteTemplate" | "sGrudgeFlameSpriteTemplate" | "sGlareEyeDotSpriteTemplate"
                | "sSweatDropSpriteTemplate" | "sImprisonOrbSpriteTemplate" | "gDirtPlumeSpriteTemplate" | "gThoughtBubbleSpriteTemplate"))
            .filter(|sp| sp.age != 0 || !matches!(sp.machine, SpriteMachine::EruptionRock(_) | SpriteMachine::VoltBolt { .. } | SpriteMachine::SkillSwapOrb(_) | SpriteMachine::Raindrop { .. }))
            .cloned().map(|mut sprite| {
                // All three particles share a live callback group. OAM retains
                // the position and visibility that preceded those callbacks.
                if let SpriteMachine::GreenStar { group, part, oam, .. } = &mut sprite.machine {
                    *oam = Some(group.lock().unwrap().parts[*part]);
                }
                sprite
            }));
    }

    pub(in crate::move_anim) fn tick_visual_callbacks(&mut self) {
        if self.resume_sprite_batch {
            // HBlank DMA alternates two scanline buffers even when sprite
            // allocation spans VBlank and RunTasks has not filled the next one.
            if let Some(rows) = &mut self.drawn_scanline_dx {
                for task in &self.visual_tasks {
                    let TaskMachine::Extra(extra) = &task.machine else { continue };
                    if let extra_tasks::ExtraTask::DragonWave { top, tick } = **extra {
                        extra_tasks::dragon_wave(rows, top, tick - 2);
                    }
                }
            }
            return;
        }
        // A combined tick already advanced OAM and visual effects before
        // the BG load interrupted CB1. Resume that same script first.
        if !self.native_frame_open && matches!(self.video_work, Some(VideoWork::LoadWindow { .. })) {
            self.deferred_deaths = GateCounters::default();
            return;
        }
        // Conversion writes the buffered BLDALPHA register in RunTasks.
        // The hardware sees its previous value until the next VBlank.
        self.buffered_blend = self.visual_tasks.iter().any(|task| match &task.machine {
            TaskMachine::Conversion2Alpha(_) => true,
            TaskMachine::Extra(extra) => matches!(**extra, extra_tasks::ExtraTask::ConversionAlpha { .. }),
            _ => false,
        }).then(|| self.alpha_blend()).flatten();
        std::mem::swap(&mut self.drawn_traces, &mut self.buffered_traces);
        self.buffered_traces.clear();
        for task in &mut self.visual_tasks {
            if let TaskMachine::MonTrace(trace) = &mut task.machine {
                trace.animate_children(&mut self.buffered_traces);
            }
        }
        // This raw CreateSprite is owned by AnimTask_ThrowBall, rather than
        // the counted createsprite command. Its callback precedes RunTasks.
        if let Some(ball) = self.trainer_ball.as_mut() { ball.animate_sprite(); }
        if let Some(state) = self.safari.as_mut() {state.animate_player();}
        // AnimateSprites decrements the cloned sprites before BuildOamBuffer
        // and RunTasks. Task-created copies first appear on the next frame.
        if let Some(view)=self.minimize.as_mut() {view.children();}
        self.drawn_minimize = self.buffered_minimize.take();
        self.buffered_minimize = self.minimize.clone();
        // Task_FadeToBg loads only after the out leg has completed. Palette
        // upload then reaches the next display frame while the field is black.
        let load=self.bg_fade.as_mut().and_then(|f| {
            if !f.loaded && self.frame>f.out_done {f.loaded=true;Some(f.target)}else{None}
        });
        if let Some(id)=load {self.load_background(id);}
        // The battlers' `x2`/`y2` *as the screen shows them*: the write lands
        // in the sprite's own state and the OAM buffer is built a frame later
        // (M881's Earthquake oracle pins both halves against the ROM).  The
        // shake tasks write the very same field on the ROM, so their offsets
        // ride the same one-frame lag (M1017: the ROM's own `gSprites[]` dump
        // shows `x2 = 3` on the frames the *next* screenshot carries it).
        let uploaded_x = std::mem::take(&mut self.queued_shake_oam_x);
        let uploaded_y = std::mem::take(&mut self.queued_shake_oam_y);
        let uploaded_hidden = std::mem::take(&mut self.queued_visibility);
        let uploaded_task_oam = std::mem::take(&mut self.queued_task_oam);
        let uploaded_rot = std::mem::take(&mut self.queued_rot_oam);
        self.uploaded_shake_bg3 = None;
        self.uploaded_shake_bg3_y = None;
        for task in &self.visual_tasks {
            if let TaskMachine::ShakeBattleTerrain(shake) = &task.machine {
                self.uploaded_shake_bg3 = Some(shake.bg3_x);
                self.uploaded_shake_bg3_y = Some(shake.bg3_y);
            }
            if let TaskMachine::Shake(shake) = &task.machine {
                // ScaleMonAndRestore can show an OBJ over its own BG copy.
                // The live BG follows RunTasks, the OBJ still needs OAM.
                if let Some(id) = shake.slot.filter(|&id| !self.mon_bg_hidden[id]) {
                    self.queued_task_oam[id] = Some(self.shakes[id]);
                }
            }
            if let TaskMachine::RotateMonToSide(rot) = &task.machine {
                if let Some(id) = rot.slot {
                    self.queued_rot_oam[id] = Some(self.sprite_rot[id]);
                    if rot.compensate_y
                        && !self.mon_bg_copies.iter().flatten().any(|copy| copy.id == id)
                    {
                        self.queued_task_oam[id] = Some(self.shakes[id]);
                    }
                }
            }
            if let TaskMachine::Sway(sway) = &task.machine {
                self.queued_shake_oam_x[sway.slot] = Some(self.battlers[sway.slot].x2);
                self.queued_shake_oam_y[sway.slot] = Some(self.battlers[sway.slot].y2);
            }
            if let TaskMachine::SlideOffScreen { side, .. } = &task.machine {
                let id = self.battler_slot_of(*side);
                self.queued_shake_oam_x[id] = Some(self.battlers[id].x2);
            }
            if let TaskMachine::WindUpLunge(task) = &task.machine {
                self.queued_shake_oam_x[task.slot] = Some(self.battlers[task.slot].x2);
                self.queued_shake_oam_y[task.slot] = Some(self.battlers[task.slot].y2);
            }
            if let TaskMachine::Extra(extra) = &task.machine {
                if let extra_tasks::ExtraTask::ShakeAndSink { slot, .. }
                    | extra_tasks::ExtraTask::Rollout { slot, .. }
                    | extra_tasks::ExtraTask::HelpingHand { slot, .. } = **extra {
                    self.queued_shake_oam_x[slot] = Some(self.battlers[slot].x2);
                    self.queued_shake_oam_y[slot] = Some(self.battlers[slot].y2);
                }
                if let extra_tasks::ExtraTask::HeatWave { slot, paired, .. } = **extra {
                    self.queued_task_oam[slot] = Some(self.shakes[slot]);
                    if paired { self.queued_task_oam[slot ^ 2] = Some(self.shakes[slot ^ 2]); }
                }
                if let extra_tasks::ExtraTask::PatternShake { slot, .. }
                    | extra_tasks::ExtraTask::TeeterDance { slot, .. } = **extra {
                    // Hardware uses nine bits for OBJ X and eight for Y.
                    // Keep the task's signed halfwords intact until upload.
                    let [x, y] = self.shakes[slot];
                    self.queued_task_oam[slot] = Some([((x + 256) & 511) - 256, i32::from(y as i8)]);
                }
                if let extra_tasks::ExtraTask::ShakeTargetPowerDmg { slot, .. } = **extra {
                    if !self.mon_bg_copies.iter().flatten().any(|copy| copy.id == slot) {
                        self.queued_task_oam[slot] = Some(self.shakes[slot]);
                    }
                }
                if let extra_tasks::ExtraTask::Withdraw { slot, .. } = **extra {
                    self.queued_rot_oam[slot] = Some(self.sprite_rot[slot]);
                    if !self.mon_bg_copies.iter().flatten().any(|copy| copy.id == slot) {
                        self.queued_task_oam[slot] = Some(self.shakes[slot]);
                    }
                }
                if let extra_tasks::ExtraTask::SpeedReappear { slot, .. } = **extra {
                    self.queued_visibility[slot] = Some(self.hidden[slot]);
                }
                if let extra_tasks::ExtraTask::VoltTackleReappear { slot, .. } = **extra {
                    self.queued_visibility[slot] = Some(self.hidden[slot]);
                    self.queued_shake_oam_x[slot] = Some(self.battlers[slot].x2);
                    self.queued_shake_oam_y[slot] = Some(self.battlers[slot].y2);
                }
            }
            if let TaskMachine::Elliptical(ellipse) = &task.machine {
                if let Some(id) = ellipse.slot {
                    self.queued_task_oam[id] = Some(self.shakes[id]);
                }
            }
            if let TaskMachine::HorizontalShake(shake) = &task.machine {
                match shake.kind {
                    HShakeKind::Terrain => self.uploaded_shake_bg3 = Some(shake.bg3_x),
                    HShakeKind::Battlers { all: true, .. } => {
                        for (slot, battler) in self.battlers.iter().enumerate() {
                            self.queued_shake_oam_x[slot] = Some(battler.x2);
                        }
                    }
                    HShakeKind::Battlers { side, .. } => {
                        let slot = self.battler_slot_of(side);
                        self.queued_shake_oam_x[slot] = Some(self.battlers[slot].x2);
                    }
                }
            }
        }
        for sp in &self.sprites {
            if let SpriteMachine::TerrainOrMonShake { kind, val, .. } = &sp.machine {
                match *kind {
                    0 => self.uploaded_shake_bg3 = Some(*val),
                    1 => self.uploaded_shake_bg3_y = Some(*val),
                    _ => {}
                }
            }
        }
        // A stalled BuildOamBuffer affects the following upload.
        let hold_positions = self.main_move_controller && self.clear_mon_bg
            .is_some_and(|start| (3..=self.clear_mon_bg_runs + 1).contains(&(self.frame - start)));
        if !hold_positions {
            self.drawn_battler_offsets = std::array::from_fn(|i| [
                uploaded_x[i].unwrap_or(self.battlers[i].x2),
                uploaded_y[i].unwrap_or(self.battlers[i].y2),
            ]);
        }
        if !hold_positions {
            // A hidden OBJ is represented by the BG copy, which sampled
            // RunTasks. Decide after all CB1 initializers, as a later one
            // can re-enable the OBJ on the same tick (Dream Eater).
            self.drawn_shakes = std::array::from_fn(|i| {
                if self.mon_bg_hidden[i] { self.shakes[i] }
                else { uploaded_task_oam[i].unwrap_or(self.shakes[i]) }
            });
        }
        if let Some(view) = &self.drawn_minimize {
            self.drawn_battler_offsets[view.actor][1] = battler_affine::grounded_y(view.height, view.matrix);
        } else if let Some(view) = &self.buffered_minimize {
            self.drawn_battler_offsets[view.actor][1] = 0;
        }
        // `RunTasks` executes after `BuildOamBuffer` (which calls
        // `CopyMatricesToOamBuffer`), so `SetSpriteRotScale` writes land in the
        // following frame's OAM buffer and appear on the display frame after
        // that — queued through `queued_rot_oam` just like `queued_task_oam`.
        self.drawn_rotation =
            std::array::from_fn(|i| uploaded_rot[i].unwrap_or(self.sprite_rot[i]));
        let last_matrix = self.drawn_picture_matrix;
        self.drawn_substitute_picture=self.substitute_picture;self.drawn_picture_alpha=self.picture_alpha;self.drawn_picture_matrix=self.picture_matrix;
        self.drawn_hidden = std::array::from_fn(|i| uploaded_hidden[i].unwrap_or(self.hidden[i]));
        for (id, uploaded) in std::mem::take(&mut self.scaling_oam).into_iter().enumerate() {
            self.drawn_obj_blend[id] = false;
            if let Some(oam) = uploaded {
                if hold_positions {
                    self.drawn_picture_matrix[id] = last_matrix[id];
                    continue;
                }
                if let Some((picture, alpha)) = oam.substitute {
                    self.drawn_substitute_picture[id] = picture;
                    self.drawn_picture_alpha[id] = alpha;
                }
                // Teleport hides the actor after the last scaled picture
                // has already been submitted for this display frame.
                if oam.matrix.is_some() && self.picture_matrix[id].is_none() {
                    self.drawn_hidden[id] = false;
                }
                self.drawn_picture_matrix[id] = oam.matrix;
                self.drawn_obj_blend[id] = oam.blend;
                self.drawn_battler_offsets[id] = oam.offset;
                if uploaded_task_oam[id].is_none() {
                    self.drawn_shakes[id] = oam.shake;
                }
            }
        }
        let [[px, py], [ex, ey], ..] = self.drawn_battler_offsets;
        self.drawn_offsets = (ex, ey, px, py);
        self.drawn_mon_palette_blend = self.mon_palette_blend;
        self.drawn_mon_fade_source = self.mon_fade_source;
        self.drawn_inverted_palettes = self.inverted_palettes;
        // The silhouette's matrix is copied before RunTasks. Its blend
        // register is independent and can already show a newer coefficient.
        self.drawn_double_team = self.visual_tasks.iter().find_map(|task| {
            let TaskMachine::Extra(extra) = &task.machine else { return None };
            let extra_tasks::ExtraTask::DoubleTeam { slot, offsets, .. } = **extra else { return None };
            Some((slot, offsets))
        });
        self.drawn_role_play = self.buffered_silhouette.take();
        if let Some(pic) = &self.role_play {
            if pic.white_only {
                self.buffered_silhouette = Some(pic.clone());
                if let Some(view) = &mut self.drawn_role_play {
                    let early = pic.alpha >= 6 && self.visual_tasks.iter().any(|t|
                        matches!(t.machine, TaskMachine::RolePlay { phase: 0, counter: 2, .. }));
                    view.alpha = pic.alpha + u8::from(early);
                }
            } else {
                // Extrasensory's clone is created in RunTasks, after the
                // current OAM buffer has already been assembled.
                self.buffered_silhouette = Some(pic.clone());
            }
        }
        self.drawn_stat_change=self.stat_change;
        self.drawn_metal = self.metal;
        self.drawn_cure = self.cure;
        self.drawn_surf = self.surf;
        self.drawn_gray = self.gray;
        self.drawn_attract_alpha = self.live_attract_bg_alpha();
        match (&self.scanline_dx, &mut self.drawn_scanline_dx) {
            (Some(src), Some(dst)) => **dst = **src,
            (Some(src), None) => self.drawn_scanline_dx = Some(src.clone()),
            (None, _) => self.drawn_scanline_dx = None,
        }
        self.drawn_form_change=self.form_change;
        self.tag_palette.publish();
        // A window upload spanning VBlank delays the pending field fade.
        if !matches!(self.video_work, Some(VideoWork::LoadWindow { .. })) {
            *self.drawn_bg_palette_blend = *self.bg_palette_blend;
            *self.drawn_raw_bg=*self.raw_bg_faded;
        }
        self.drawn_bg_scroll=self.bg_scroll;self.drawn_bg_small_screen=self.bg_small_screen;
        // The DMA clears the copy before the interrupted task releases
        // its slot. A returning battler can already have a different x2/y2.
        self.drawn_mon_bg_copies = if self.clear_bg_stalled() {
            [None, None]
        } else {
            self.mon_bg_copies.clone()
        };
        self.drawn_mon_bg_hidden = self.mon_bg_hidden;
        // Cries the double-cry / echo tasks scheduled for a later frame.
        let frame = self.frame;
        let mut due = Vec::new();
        self.pending_cries.retain(|(at, cue)| {
            if *at <= frame {
                due.push(*cue);
                false
            } else {
                true
            }
        });
        self.cry_log.extend(due);

        // Task/sprite callbacks run before the script callback this frame;
        // the palette-fade singleton ticks once per frame.
        // The script's gates see the counters the frame's own callbacks have
        // not touched yet (see `deferred_deaths`): reset the tick's tally
        // before `tick_tasks` fills it in.
        self.deferred_deaths = GateCounters::default();
        self.tick_tasks();
        // `Task_ClearMonBg` (src/battle_anim.c:792-813): created by
        // `clearmonbg`, the first run only counts and the work — releasing the
        // side's `sMonAnimTaskIdArray[]` — comes later.
        if let Some(start) = self.clear_mon_bg {
            let age = self.frame - start;
            if age == self.clear_mon_bg_runs {
                self.mon_bg_task = [false, false];
                self.mon_bg_copies = [None, None];
            } else if age > self.clear_mon_bg_runs {
                self.clear_mon_bg = None;
            }
        }

    }

    pub(in crate::move_anim) fn tick_script_callback(&mut self) {
        if self.video_busy() { return; }
        if let Some(VideoWork::FinishBgLoad { frame }) = self.video_work {
            // Retail SURF sets sAnimFramesToWait=24 on frame 3; it first
            // decrements on frame 5. Frame 4 only finishes the preceding CB2.
            if self.frame == frame + 1 { return; }
            if self.frame > frame + 1 { self.video_work = None; }
        }
        // InitBattleAnimBg clears 8 KiB of tiles and the 32x64 tilemap.
        // In the retail trace the preceding CB1 runs on the first clear-task
        // callback, then two VBlanks pass inside its second callback. Even a
        // delay that already reached zero cannot resume CB1 during the copy.
        if self.clear_bg_stalled() {
            if let Some(f) = self.bg_fade.as_mut() {
                f.start += 1;
                f.out_done += 1;
                f.in_done += 1;
            }
            return;
        }
        match self.callback {
            Callback::WaitFrames => {
                // WaitAnimFrameCount: decrement-then-test; the decomp only
                // swaps the callback pointer here, so the stream resumes on
                // the *next* frame's Run call.
                if self.wait <= 0 {
                    self.callback = Callback::Run;
                    self.wait = 0;
                } else {
                    self.wait -= 1;
                }
            }
            Callback::Run => {
                // RunAnimScriptCommand: do-while on (wait == 0 && active) —
                // at least one command per Run call.
                let first_spawn = self.spawn_log.len();
                let resuming = std::mem::take(&mut self.resume_sprite_batch);
                loop {
                    self.exec_one();
                    // In a single battle the first upload crosses VBlank
                    // after 14 Conversion 2 squares or four rising hearts.
                    // Finish the batch before advancing the same CB2 pass.
                    let batch = &self.spawn_log[first_spawn..];
                    // The star-shaped confetti needs three Random calls
                    // per sprite. Two VBlanks interrupt allocation, then
                    // one more interrupts the first OAM transfer.
                    if self.double_participants.is_none() &&
                        batch.last().is_some_and(|s| s.name == "gFlatterConfettiSpriteTemplate") {
                        let pieces = batch.iter().rev().take_while(|s| s.name == "gFlatterConfettiSpriteTemplate").count();
                        if pieces == if resuming { 16 } else { 17 } {
                            self.resume_sprite_batch = true;
                            break;
                        }
                    }
                    if !resuming && self.double_participants.is_none() && match batch.len() {
                        3 => batch[0].name == "gBasicHitSplatSpriteTemplate"
                            && batch[1].name == "AnimTask_ShakeMon2"
                            && batch[2].name == "AnimTask_BlendBattleAnimPal"
                            && self.sprites.iter().any(|sp| sp.template == "gMegaPunchKickSpriteTemplate"),
                        6 => batch[0].name == "AnimTask_BlendPalInAndOutByTag"
                            && batch[1..].iter().all(|s| s.name == "gDragonDanceOrbSpriteTemplate"),
                        14 => batch.iter().all(|s| s.name == "gConversion2SpriteTemplate"),
                        15 => batch.iter().all(|s| s.name == "gPerishSongMusicNoteSpriteTemplate"),
                        5 => batch[0].name == "AnimTask_HeartsBackground"
                            && batch[1..].iter().all(|s| s.name == "gRedHeartRisingSpriteTemplate"),
                        _ => false,
                    } {
                        self.resume_sprite_batch = true;
                        break;
                    }
                    if self.wait != 0 || !self.active || self.video_busy() {
                        break;
                    }
                }
                if resuming && !self.resume_sprite_batch &&
                    self.spawn_log[first_spawn..].iter().any(|s| s.name == "gFlatterConfettiSpriteTemplate") {
                    self.affine_batch_hold = Some(self.frame + 1);
                }
                // The larger groups of affine initializers cross VBlank.
                // Needle Arm's ring of eight holds one tick at the impact,
                // while the preceding individual needles never do.
                if self.spawn_log[first_spawn..].iter().filter(|spawn| matches!(spawn.name.as_str(),
                    "gZapCannonSparkSpriteTemplate" | "gSparkElectricityFlashingSpriteTemplate" | "gThunderboltOrbSpriteTemplate" |
                    "gHiddenPowerOrbScatterSpriteTemplate" | "gSpitUpOrbSpriteTemplate" |
                    "gNeedleArmSpikeSpriteTemplate" | "gFirePlumeSpriteTemplate" | "gOverheatFlameSpriteTemplate")).count() >= 8 {
                    self.affine_batch_hold = Some(self.frame + 1);
                }
            }
        }
    }

    pub(in crate::move_anim) fn tick_tasks(&mut self) {
        for steps in &mut self.shake_cb2_steps { steps.clear(); }
        let clear_bg_stalled = self.clear_bg_stalled();
        // Resuming the final falling-lines callback continues RunTasks.
        // UpdatePaletteFade already ran before the interrupted BG clear.
        let resuming_lines = self.metal.is_some_and(|m| m.falling && m.age == 64);
        // The beam clear resumes inside RunTasks, after the three green
        // stars per group have already moved in the interrupted CB2.
        let resuming_beam = self.visual_tasks.iter().any(|task|
            matches!(&task.machine, TaskMachine::Extra(extra)
                if matches!(**extra, extra_tasks::ExtraTask::MorningSun { phase: 5, .. })));
        // BattleMainCB2: AnimateSprites, BuildOamBuffer, RunTextPrinters,
        // UpdatePaletteFade, then priority-ordered RunTasks.
        // Sprite callbacks: DestroyAnimSprite frees the visual-task count.
        // They run before the tasks (AnimateSprites before RunTasks) and both
        // may touch the fade singleton, the battler anchors and the sprite
        // list a task creates into — hence the ctx.
        let frame = self.frame;
        let attacker_slot = self.battler_slot_of(ANIM_ATTACKER);
        let target_slot = self.battler_slot_of(ANIM_TARGET);
        let mut fade = self.palette_fade.take();
        let mut hw_fade = self.hw_fade;
        let mut battlers = self.battlers;
        let mut shakes = self.shakes;
        let mut sprite_rot = self.sprite_rot;
        let mut spawned: Vec<AnimSprite> = Vec::new();
        let mut spawned_tasks: Vec<LiveTask> = Vec::new();
        let mut awaited = self.awaited;
        let mut rng = self.rng;
        let mut rng_calls=self.rng_calls;
        let cpu_terrain_x = self.cpu_terrain_x();
        // InsertTask keeps lower numerical priority first and appends equal
        // priority in creation order, independent of reused native task ids.
        // BG copy tasks are normal priority-10 tasks, not a pre-task pass.
        let mut schedule:Vec<(u8,u64,bool,usize)>=self.visual_tasks.iter().enumerate()
            .map(|(index,t)|(t.priority,t.serial,false,index)).collect();
        for (index,copy) in self.mon_bg_copies.iter().enumerate() {
            if let Some(copy)=copy.as_ref().filter(|c|c.follow && self.clear_mon_bg.is_none()) {
                schedule.push((10,copy.task_serial,true,index));
            }
        }
        schedule.sort_by_key(|(priority,serial,_,_)|(*priority,*serial));
        {
            let mut ctx = AnimCtx {
                trainer_ball: &self.trainer_ball,
                safari: &mut self.safari,
                fade: &mut fade,
                hw_fade: &mut hw_fade,
                battlers: &mut battlers,
                shakes: &mut shakes,
                sprite_rot: &mut sprite_rot,
                substitute_picture: &mut self.substitute_picture,
                picture_alpha: &mut self.picture_alpha,
                picture_matrix: &mut self.picture_matrix,
                mon_palette_blend: &mut self.mon_palette_blend,
                role_play: &mut self.role_play, blend_eva: &mut self.blend_eva, blend_evb: &mut self.blend_evb,
                bg_palette_blend: &mut self.bg_palette_blend,
                mon_bg_copies: &mut self.mon_bg_copies,
                drawn_mon_palette_blend: &mut self.drawn_mon_palette_blend,
                drawn_bg_palette_blend: &mut self.drawn_bg_palette_blend,
                sprite_palette_rotation: &mut self.sprite_palette_rotation,
                tag_palette: &mut self.tag_palette,
                traces: &mut self.buffered_traces,
                raw_bg_base:&mut self.raw_bg_base,raw_bg_faded:&mut self.raw_bg_faded,drawn_raw_bg:&mut self.drawn_raw_bg,
                minimize:&mut self.minimize,
                stat_change:&mut self.stat_change,frame,sfx:&mut self.sfx_log,
                se_until:&mut self.se_until,
                metal: &mut self.metal, cure: &mut self.cure, surf: &mut self.surf, gray: &mut self.gray, video_work: &mut self.video_work,
                form_change:&mut self.form_change,
                arg1: self.args[1] as i16 as i32,
                arg7:&mut self.args[7],custom_pan:&mut self.custom_pan,hidden:&mut self.hidden,
                move_power:self.move_power,cpu_terrain_x,
                spawned_tasks:&mut spawned_tasks,next_task_serial:&mut self.next_task_serial,
                bg_scroll:&mut self.bg_scroll,bg_small_screen:&mut self.bg_small_screen,
                spawned: &mut spawned,
                awaited: &mut awaited,
                sprite_subpriority: 0,
                attacker_slot,
                target_slot,
                battler_count: if self.double_participants.is_some() {4} else {2},
                rng: &mut rng,
                rng_calls: &mut rng_calls,
                scanline_dx: &mut self.scanline_dx,
            };
            // The mini-star initializer runs on its birth pass only if its
            // free OBJ slot follows the parent. Track slots, not OAM ranks.
            let slot_of = |s: &AnimSprite| self.sprite_order.get(s.oam_order).copied();
            let mut meteor_slots = 0u64;
            if self.sprites.iter().any(|s| matches!(s.machine, SpriteMachine::Meteor { .. })) {
                for s in &self.sprites {
                    let slot = slot_of(s).unwrap_or_else(|| meteor_slots.trailing_ones() as usize);
                    meteor_slots |= 1u64.checked_shl(slot as u32).unwrap_or(0);
                }
            }
            let mut dead_sprites = 0usize;
            self.sprites.retain_mut(|s| {
                // VBlanks inside Task_ClearMonBg repeat the uploaded OAM.
                // No sprite callback or affine step runs during the copy.
                if clear_bg_stalled || resuming_beam || (s.age == 0 && matches!(*ctx.video_work, Some(VideoWork::LoadWindow { .. }))) {
                    return true;
                }
                // The callback runs first and sees the affine runner's flag as
                // of the previous frame (`AnimateSprites` calls them in that
                // order, src/sprite.c:304-318).
                let affine_ended = s.affine.as_ref().is_some_and(|a| a.ended);
                ctx.sprite_subpriority = s.subpriority;
                let alive = if matches!(s.machine, SpriteMachine::MiniStar { age: -1, .. }) {
                    s.init_mini_star(ctx.random(), ctx.random(), false);
                    true
                } else {
                    s.machine.step(&mut ctx, affine_ended)
                };
                if let SpriteMachine::Meteor { tick, .. } = s.machine {
                    if tick & 1 == 0 {
                        let (x, y) = Self::offset(s);
                        let mut child = AnimSprite::mini_star(s.side, 10233,
                            (s.x + x as i16, s.y + y as i16), 5);
                        let free = meteor_slots.trailing_ones();
                        meteor_slots |= 1u64.checked_shl(free).unwrap_or(0);
                        if free as usize > slot_of(s).unwrap_or(0) {
                            child.init_mini_star(ctx.random(), ctx.random(), false);
                        }
                        ctx.spawned.push(child);
                    }
                }
                if !alive && meteor_slots != 0 {
                    if let Some(slot) = slot_of(s) {
                        meteor_slots &= !1u64.checked_shl(slot as u32).unwrap_or(0);
                    }
                }
                if let SpriteMachine::SlideMon { side, end: SlideEnd::OriginalPos { dir }, .. } = s.machine {
                    // This sprite writes the absolute offsets before OAM is
                    // built. A later in-place shake cannot carry across writes.
                    let id = role_slot(side, ctx.attacker_slot, ctx.target_slot);
                    for axis in 0..2 {
                        if dir == 0 || dir == axis as i32 + 1 {
                            ctx.shakes[id][axis] = 0;
                            if let Some(offset) = &mut self.queued_task_oam[id] { offset[axis] = 0; }
                        }
                    }
                }
                if let SpriteMachine::BowMon { slot, .. } = s.machine {
                    // BowMon updates y2 before BuildOamBuffer, even when a
                    // concurrent shake has queued the preceding x2.
                    if let Some(offset) = &mut self.queued_task_oam[slot] {
                        offset[1] = ctx.shakes[slot][1];
                    }
                }
                ctx.flush_initial_fade();
                if alive {
                    if let SpriteMachine::Twister { angle, .. } = s.machine {
                        s.oam_priority = if angle < 128 { 1 } else { 3 };
                    }
                    if let SpriteMachine::Feather(feather) = s.machine {
                        s.variant = usize::from(feather.behind);
                        s.flip.0 = feather.behind;
                        s.oam_priority = if feather.behind { 2 } else { 1 };
                    }
                    if let SpriteMachine::IceBall { impact: 1, .. } = s.machine {
                        s.variant = 1;
                    }
                    if let SpriteMachine::Guillotine { tick: 57, .. } = s.machine {
                        s.variant ^= 1;
                    }
                    if let SpriteMachine::SpinningLimb { tick, spin } = s.machine {
                        if tick == spin + 1 { s.affine = None; }
                    }
                    if let SpriteMachine::LeechSeed { landed: 13, .. } = s.machine {
                        s.variant = 1;
                    }
                    if let SpriteMachine::TrickBag(bag) = &s.machine {
                        s.subpriority = bag.subpriority();
                    }
                    if let SpriteMachine::Petal { path, priority: None } = &s.machine {
                        s.flip.0 = path.petal_flipped();
                    }
                    if let Some(priority) = s.machine.orbit_priority() {
                        s.subpriority = priority;
                    }
                    if let SpriteMachine::Spore { start, tick, .. } = s.machine {
                        let angle = (start + 2 * (tick - 1)) as u8;
                        s.oam_priority = if (64..192).contains(&angle) { 2 } else { 3 };
                    }
                    if let SpriteMachine::ConfuseRaySpiral { tick } = s.machine {
                        let angle = (19 * (tick - 1)) as u8;
                        s.oam_priority = if (65..=195).contains(&angle) { 2 } else { 1 };
                    }
                    if let SpriteMachine::WispFire { tick, start } = s.machine {
                        s.oam_priority = if (64..=195).contains(&((start + 7 * tick) as u8)) { 2 } else { 1 };
                    }
                    if let SpriteMachine::GrudgeFlame { angle, .. } = s.machine {
                        s.oam_priority = if (65..192).contains(&angle) { 3 } else { 2 };
                    }
                    if let SpriteMachine::Gas(gas) = &s.machine { s.oam_priority = gas.priority; }
                    if let SpriteMachine::Smog(cloud) = &s.machine {
                        s.oam_priority = cloud.priority();
                    }
                    if s.template == "gFollowMeFingerSpriteTemplate" {
                        if let SpriteMachine::PlacedFixed { age, .. } = s.machine {
                            match age {
                                43 => s.subpriority += 4,
                                63 => s.subpriority -= 4,
                                _ => {}
                            }
                        }
                    }
                    if let SpriteMachine::ThoughtBubble { tick, wait, .. } = s.machine {
                        if tick == wait + 9 { s.variant += 2; }
                    }
                    // `AnimateSprites` runs the sprite's callback and then
                    // `AnimateSprite` — the frame walk *and* the affine
                    // runner — in the same frame (src/sprite.c:304-318,
                    // 897-903).
                    if let Some(affine) = s.affine.as_mut() {
                        if matches!(s.machine, SpriteMachine::AuroraRing(_)) && *ctx.arg7 as i16 == -1 {
                            s.variant = 1;
                            affine.paused = false;
                        }
                        if let SpriteMachine::MimicOrb { age: 16, .. } = s.machine {
                            // ChangeSpriteAffineAnim keeps the current size
                            // while the returning orb switches to shrinking.
                            let ops = firered_data::move_anim_gfx::MoveAnimGfx::shared()
                                .template(&s.template).and_then(|t| t.affine.as_ref())
                                .and_then(|a| a.variants.get(1)).expect("Mimic return affine");
                            let (x, y) = (affine.x_scale, affine.y_scale);
                            affine.start(*ops, 1);
                            affine.x_scale = x;
                            affine.y_scale = y;
                        }
                        let start_second_affine = match &s.machine {
                            SpriteMachine::MilkBottle { tick: 41 } | SpriteMachine::SoftBoiled { tick: 51, .. } => true,
                            SpriteMachine::PlacedFixed { age: 104, .. } if s.template == "gFollowMeFingerSpriteTemplate" => true,
                            SpriteMachine::PlacedFixed { age: 27, .. } if s.template == "gMetronomeFingerSpriteTemplate" => true,
                            SpriteMachine::PresentBag(bag) => bag.restart_affine,
                            SpriteMachine::TrickBag(bag) => bag.start_squash,
                            _ => false,
                        };
                        if start_second_affine {
                                let ops = firered_data::move_anim_gfx::MoveAnimGfx::shared()
                                    .template(&s.template).and_then(|t|t.affine.as_ref())
                                    .and_then(|a|a.variants.get(1)).expect("second affine table");
                                affine.start(*ops, 1);
                        }
                        if let SpriteMachine::ConstrictBinding {released,restart,..}=&s.machine {
                            if *restart {affine.start(affine.ops.clone(),affine.anim_num);}
                            affine.paused=!*released;
                        }
                        if matches!(s.machine, SpriteMachine::SoftBoiled { tick: 72, .. }) {
                            let ops = firered_data::move_anim_gfx::MoveAnimGfx::shared()
                                .template(&s.template).and_then(|t| t.affine.as_ref())
                                .and_then(|a| a.variants.get(2)).expect("egg squash table");
                            affine.start(*ops, 2);
                        }
                        affine.tick();
                    }
                    s.age += 1;
                } else if s.counted {
                    // `DestroyAnimSprite` takes it out of
                    // `gAnimVisualTaskCount` — a death the script's own gates
                    // do not see until the next frame (`gates`).
                    dead_sprites += 1;
                }
                alive
            });
            self.deferred_deaths.counted_sprites += dead_sprites;
            for task in &self.visual_tasks {
                match &task.machine {
                    TaskMachine::MonToSubstitute { .. } => {
                        let id = ctx.attacker_slot;
                        let mut oam = battler_affine::Oam::capture(
                            &ctx.battlers[id], ctx.picture_matrix[id], ctx.shakes[id]);
                        oam.substitute = Some((ctx.substitute_picture[id], ctx.picture_alpha[id]));
                        self.scaling_oam[id] = Some(oam);
                    }
                    TaskMachine::BattlerAffine(scaling) => {
                        let id = scaling.slot;
                        self.scaling_oam[id] = Some(battler_affine::Oam::capture(
                            &ctx.battlers[id], ctx.picture_matrix[id], ctx.shakes[id]));
                    }
                    TaskMachine::Splash(splash) => {
                        if let Some(id) = splash.slot {
                            self.scaling_oam[id] = Some(battler_affine::Oam::capture(
                                &ctx.battlers[id], ctx.picture_matrix[id], ctx.shakes[id]));
                        }
                    }
                    TaskMachine::Extra(extra) => {
                        if let extra_tasks::ExtraTask::GrowAndGrayscale { slot: id, .. }
                            | extra_tasks::ExtraTask::ShrinkTargetCopy { slot: id, .. } = **extra
                        {
                            let mut oam = battler_affine::Oam::capture(
                                &ctx.battlers[id], ctx.picture_matrix[id], ctx.shakes[id]);
                            oam.blend = oam.matrix.is_some();
                            self.scaling_oam[id] = Some(oam);
                        }
                        if let extra_tasks::ExtraTask::RockMon { slot: id, .. }
                            | extra_tasks::ExtraTask::WaterSpoutLaunch(water::Launch { slot: id, .. })
                            | extra_tasks::ExtraTask::PainSplit { slot: id, .. }
                            | extra_tasks::ExtraTask::Teleport { slot: id, .. }
                            | extra_tasks::ExtraTask::Torment { slot: id, .. }
                            | extra_tasks::ExtraTask::SmellingSalts { slot: id, .. }
                            | extra_tasks::ExtraTask::NightShade { slot: id, .. }
                            | extra_tasks::ExtraTask::Flail(battler_affine::Flail { slot: id, .. })
                            | extra_tasks::ExtraTask::SquishAndSweat { slot: id, .. } = **extra {
                            self.scaling_oam[id] = Some(battler_affine::Oam::capture(
                                &ctx.battlers[id], ctx.picture_matrix[id], ctx.shakes[id]));
                        }
                        if let extra_tasks::ExtraTask::ScaleMonAndRestore { slot: id, obj_mode, .. } = **extra {
                            let mut oam = battler_affine::Oam::capture(
                                &ctx.battlers[id], ctx.picture_matrix[id], ctx.shakes[id]);
                            // ResetSpriteRotScale happens after OAM was built.
                            // The final scaled frame keeps its OBJ blend bit.
                            oam.blend = obj_mode == 1;
                            self.scaling_oam[id] = Some(oam);
                        }
                    }
                    _ => {}
                }
            }
            if !clear_bg_stalled && !resuming_lines && !matches!(*ctx.video_work, Some(VideoWork::LoadWindow { .. })) {
                ctx.update_fade();
            }

            // Visual tasks: a shake task that is still alive this frame is
            // logged with the offset it left on its sprite.
            let mut shake_events: Vec<FxEvent> = Vec::new();
            let mut dead_tasks = 0usize;
            let mut live=vec![true;self.visual_tasks.len()];
            for (_,_,background,index) in schedule {
                if background {
                    if let Some(copy)=ctx.mon_bg_copies[index].as_mut() {
                        let id = copy.id;
                        copy.offset = [ctx.battlers[id].x2 + ctx.shakes[id][0], ctx.battlers[id].y2 + ctx.shakes[id][1]];
                        copy.follow_palette(ctx.mon_palette_blend, ctx.bg_palette_blend);
                    }
                    continue;
                }
                let t=&mut self.visual_tasks[index];
                // While Task_ClearMonBg is interrupted neither the scroll
                // accumulator, the psychic palette timer nor the rain spawner advances.
                if clear_bg_stalled && matches!(&t.machine, TaskMachine::Extra(extra)
                    if matches!(**extra, extra_tasks::ExtraTask::SkyUppercut { .. } | extra_tasks::ExtraTask::WaterSpoutRain(_))) {
                    continue;
                }
                if clear_bg_stalled && matches!(t.machine,
                    TaskMachine::SlidingBg { .. } | TaskMachine::PsychicPalette { .. } |
                    TaskMachine::HorizontalShake(_) | TaskMachine::Splash(_) | TaskMachine::BattlePal(_)) {
                    continue;
                }
                if matches!(*ctx.video_work, Some(VideoWork::ClearWindow { .. }))
                    && matches!(t.machine, TaskMachine::BattlePal(_)) {
                    // A lower-priority palette writer waits for the BG clear.
                    continue;
                }
                let shake_pre = match &t.machine {
                    TaskMachine::Shake(shake) if !shake.dead && shake.data3 == 0 => {
                        shake.slot.map(|slot| (slot, shake.kind, shake.amp_x, shake.amp_y, ctx.shakes[slot]))
                    }
                    _ => None,
                };
                let alive = t.machine.step(&mut ctx);
                ctx.flush_initial_fade();
                if let Some((slot, kind, amp_x, amp_y, before)) = shake_pre {
                    let record = match kind {
                        ShakeKind::Mon if !alive => ShakeCb2Step::Zero,
                        ShakeKind::Mon => ShakeCb2Step::Mon { amp_x, amp_y },
                        ShakeKind::Mon2 if !alive => ShakeCb2Step::Zero,
                        ShakeKind::Mon2 => ShakeCb2Step::Mon2 { amp_x, amp_y },
                        ShakeKind::InPlace => ShakeCb2Step::Delta {
                            dx: ctx.shakes[slot][0] - before[0],
                            dy: ctx.shakes[slot][1] - before[1],
                        },
                    };
                    self.shake_cb2_steps[slot].push(record);
                }
                if let TaskMachine::Extra(extra) = &t.machine {
                    if matches!(**extra, extra_tasks::ExtraTask::MoonlightEndFade { phase: 2, timer: 0, .. }) {
                        // The task signals the moon and its five falling stars together.
                        for sprite in &mut self.sprites {
                            if let SpriteMachine::Moonlight { released, .. } = &mut sprite.machine {
                                *released = true;
                            }
                        }
                    }
                }
                if alive {
                    if let TaskMachine::Shake(shake) = &t.machine {
                        if let Some(slot) = shake.slot {
                            shake_events.push(FxEvent {
                                frame,
                                kind: FxKind::ShakeMon {
                                    side: slot as u8,
                                    amp_x: ctx.shakes[slot][0] as i16,
                                    amp_y: ctx.shakes[slot][1] as i16,
                                    on: true,
                                },
                            });
                        }
                    }
                } else {
                    // The priority-10 General script sees this priority-5
                    // task's death in the same RunTasks traversal.
                    if t.counted && !matches!(t.machine,TaskMachine::StatsChange {..}) {dead_tasks += 1;}
                }
                live[index]=alive;
            }
            let mut index=0;
            self.visual_tasks.retain(|_| {let keep=live[index];index+=1;keep});
            self.deferred_deaths.visual_tasks += dead_tasks;
            self.fx_log.extend(shake_events);
        }
        self.palette_fade = fade;
        self.hw_fade = hw_fade;
        self.shakes = shakes;
        self.sprite_rot = sprite_rot;
        self.battlers = battlers;
        self.awaited = awaited;
        self.rng = rng;
        self.rng_calls=rng_calls;
        // Sprites and child tasks a task created this frame first step next frame.
        self.sprites.append(&mut spawned);
        self.visual_tasks.append(&mut spawned_tasks);

    }

    /// Priority-one tasks run in CB2. A Main script in CB1 creates its
    /// sound tasks before this pass, a priority-ten Special script after it.
    pub(crate) fn queue_sound_requests(&mut self, start: usize, out: &mut Vec<crate::sfx::SfxRequest>) {
        let mut next = start;
        for (index, pan) in self.pan_writes.drain(..) {
            for cue in &self.sfx_log[next..index] { out.push(cue.request()); }
            out.push(crate::sfx::SfxRequest::se_pan(pan));
            next = index;
        }
        for cue in &self.sfx_log[next..] { out.push(cue.request()); }
    }

    pub(super) fn clear_bg_stalled(&self) -> bool {
        self.main_move_controller && self.clear_mon_bg
            .is_some_and(|start| (2..=self.clear_mon_bg_runs).contains(&(self.frame - start)))
    }

    pub(in crate::move_anim) fn tick_sound_tasks(&mut self) {
        if self.resume_sprite_batch || self.video_busy() || self.clear_bg_stalled() { return; }
        // The pan trace holds across both VBlanks inside Task_ClearMonBg.
        let hold_pan = self.frame <= self.sound_paused_through;
        let frame = self.frame;
        let mut due = Vec::new();
        // The sound callbacks all have priority one. Equal-priority tasks
        // run in creation order, including a pan write between two SE starts.
        self.sound_tasks.retain_mut(|task| {
            let task = match task {
                SoundTask::Play(task) => task,
                SoundTask::FireBlast { tick, from, to, ring, burst } => {
                    // Pan the ring SE by two units per callback. The 111th
                    // call changes the function and arms the burst timer.
                    if *tick < 110 && *tick % 11 == 0 {
                        let delta = *to - *from;
                        let pan = *from + delta.signum() * (2 * *tick).min(delta.abs());
                        due.push(SfxEvent { frame, song: *ring, pan });
                    } else if matches!(*tick, 111 | 117) {
                        due.push(SfxEvent { frame, song: *burst, pan: *to });
                    }
                    *tick += 1;
                    return *tick <= 117;
                }
                SoundTask::Pan(slide) => {
                    if hold_pan { return true; }
                    let (alive, write) = slide.step();
                    if let Some(pan) = write {
                        self.pan_writes.push((self.sfx_log.len() + due.len(), pan));
                    }
                    return alive;
                }
            };
            if let Some(cue) = task.step(frame) { due.push(cue); }
            !task.done()
        });
        for cue in &due {
            self.play_se(cue.song, frame);
        }
        self.sfx_log.extend(due);
    }

    // ----- command execution (one command per call) -----

    pub(in crate::move_anim) fn exec_one(&mut self) {
        if self.pc >= self.entry.len() {
            // The decomp's script memory is linear: labels fall through
            // into the next one when they run off their end.
            let next = self.owned_db.as_deref().unwrap_or(self.db).next_label(&self.entry_name).map(str::to_string);
            match next {
                Some(n) => {
                    self.entry = self.label_stream(&n).expect("next label exists");
                    self.entry_name = n;
                    self.pc = 0;
                }
                None => self.active = false,
            }
            return;
        }
        let cmd = self.entry[self.pc].clone();
        match cmd.op() {
            "loadspritegfx" => {
                self.cur_tag = cmd.arg(0);
                self.pc += 1;
                self.wait = 1; // the upload frame
                self.callback = Callback::WaitFrames;
            }
            "unloadspritegfx" => self.pc += 1,
            "createsprite" => {self.cmd_createsprite(&cmd);self.flush_command_fade();}
            "createvisualtask" => {self.cmd_createvisualtask(&cmd);self.flush_command_fade();}
            "delay" => {
                let n = cmd.arg(0);
                self.wait = if n == 0 { -1 } else { n };
                self.callback = Callback::WaitFrames;
                self.pc += 1;
            }
            "waitforvisualfinish" => {
                // Cmd_waitforvisualfinish (src/battle_anim.c:436-447) re-reads
                // `gAnimVisualTaskCount` every frame it is blocked (it leaves
                // `sAnimFramesToWait = 1` and the callback stays
                // `RunAnimScriptCommand`), but the count it reads is the one
                // the *previous* frame left (M1035's frame table).
                let counts = self.gate_view();
                if counts.visual_tasks == 0 && counts.counted_sprites == 0 {
                    self.pc += 1;
                    self.wait = 0;
                } else {
                    self.wait = 1;
                }
            }
            "waitbgfadeout" => {
                let done = match &self.bg_fade {
                    Some(b) => self.frame >= b.out_done,
                    None => true, // no fade running (post-completion edge)
                };
                if done {
                    self.pc += 1;
                    self.wait = 0;
                } else {
                    self.wait = 1;
                }
            }
            "waitbgfadein" => {
                let done = match &self.bg_fade {
                    Some(b) => self.frame >= b.in_done,
                    None => true,
                };
                if done {
                    if self.bg_fade.is_some() {
                        self.bg_fade = None;
                    }
                    self.pc += 1;
                    self.wait = 0;
                } else {
                    self.wait = 1;
                }
            }
            "nop" | "nop2" => self.pc += 1,
            "end" => {
                // Cmd_end (src/battle_anim.c:466-513): the visual tasks, the
                // sound ones and the `monbg` copies' own live tasks first,
                // then whatever SE is still playing.
                let counts = self.gate_view();
                let tasks_done = counts.visual_tasks == 0
                    && counts.counted_sprites == 0
                    && counts.sound_tasks == 0
                    && !counts.mon_bg[0]
                    && !counts.mon_bg[1];
                if self.se_wait_step(tasks_done) {
                    self.wait = 1;
                } else {
                    self.active = false;
                }
            }
            "playse" => {
                self.play_se(cmd.arg(0), self.frame);
                self.sfx_log.push(SfxEvent {
                    frame: self.frame,
                    song: cmd.arg(0),
                    pan: 0,
                });
                self.pc += 1;
            }
            "playsewithpan" => {
                self.play_se(cmd.arg(0), self.frame);
                self.sfx_log.push(SfxEvent {
                    frame: self.frame,
                    song: cmd.arg(0),
                    pan: self.adjust_pan(cmd.arg(1)),
                });
                self.pc += 1;
            }
            "loopsewithpan" => {
                // The command calls Task_LoopAndPlaySE immediately. CB2's
                // RunTasks then counts the first tick toward the next play.
                let song = cmd.arg(0);
                let pan = self.adjust_pan(cmd.arg(1));
                self.play_se(song, self.frame);
                self.sfx_log.push(SfxEvent { frame: self.frame, song, pan });
                let remaining = u32::from((cmd.arg(3) as u8).wrapping_sub(1));
                if remaining != 0 {
                    let wait = cmd.arg(2) as u8;
                    self.sound_tasks.push(SoundTask::Play(TimedSound {
                        ticks_to_play: wait, wait, remaining, song, pan, slide: None,
                    }));
                }
                self.pc += 1;
            }
            "waitplaysewithpan" => {
                // Task_WaitAndPlaySE also receives the creation frame's
                // RunTasks callback when the Main script runs in CB1.
                self.sound_tasks.push(SoundTask::Play(TimedSound {
                    ticks_to_play: cmd.arg(2) as u8,
                    wait: 0,
                    remaining: 1,
                    song: cmd.arg(0),
                    pan: self.adjust_pan(cmd.arg(1)),
                    slide: None,
                }));
                self.pc += 1;
            }
            "panse" | "panse_adjustnone" | "panse_adjustall" => {
                let operand = |i| i16::from(cmd.arg(i) as i8);
                let flip = |value: i16| if self.attacker_is_player { value }
                    else { i16::from((value as i8).wrapping_neg()) };
                let (initial, target, increment) = match cmd.op() {
                    "panse_adjustnone" => (operand(1), operand(2), operand(3)),
                    "panse_adjustall" => (flip(operand(1)), flip(operand(2)), flip(operand(3))),
                    _ => {
                        let a = self.adjust_pan(i32::from(operand(1))) as i16;
                        let b = self.adjust_pan(i32::from(operand(2))) as i16;
                        (a, b, i16::from(((b - a).signum() * operand(3).abs()) as i8))
                    }
                };
                self.play_se(cmd.arg(0), self.frame);
                self.sfx_log.push(SfxEvent { frame: self.frame, song: cmd.arg(0), pan: i32::from(initial) });
                self.pan_writes.push((self.sfx_log.len(), initial as i8));
                self.sound_tasks.push(SoundTask::Pan(sound_pan::Slide::new(
                    initial, target, increment, cmd.arg(4) as u8,
                )));
                self.pc += 1;
            }
            "stopsound" => {
                // Cmd_stopsound (src/battle_anim.c:1720-1725): both SE players
                // are stopped outright, so an animation that asks for it can
                // end without draining the cue (the low-HP beep's kind).
                self.se_until = [0, 0];
                self.pc += 1;
            }
            "setpan" => {
                self.pan_writes.push((self.sfx_log.len(), self.adjust_pan(cmd.arg(0)) as i8));
                self.pc += 1;
            }
            "splitbgprio_all" => {
                for copy in self.mon_bg_copies.iter_mut().flatten() {
                    // splitbgprio_all promotes BG1. The player picture on
                    // BG2 keeps its usual priority, behind priority-2 OBJ.
                    if matches!(copy.id, 1 | 2) { copy.priority = 1; }
                }
                self.pc += 1;
            }
            "setbldcnt"
            | "splitbgprio"
            | "splitbgprio_foes"
            | "teamattack_moveback"
            | "teamattack_movefwd" => {
                self.pc += 1;
            }
            "setarg" => {
                let id = cmd.arg(0) as usize;
                if id < self.args.len() {
                    self.args[id] = cmd.arg(1);
                }
                if self.main_move_controller
                    && !self.native_frame_open
                    && id == 7
                    && matches!(cmd.arg(1) as u16, 0xFFFF | 0xFFF)
                {
                    // CB1 sets the stop signal before the CB2 palette and
                    // scrolling tasks see it. Keep this frame's gate snapshot.
                    self.visual_tasks.retain(|task| {
                        if let TaskMachine::Extra(extra) = &task.machine {
                            match **extra {
                                extra_tasks::ExtraTask::SeismicTossShake { .. } if cmd.arg(1) == 0xFFF => {
                                    self.bg_scroll = [0; 2];
                                    self.bg_small_screen = false;
                                }
                                extra_tasks::ExtraTask::SkyUppercut { .. } if cmd.arg(1) as u16 == 0xFFFF => {
                                    self.bg_scroll = [0; 2];
                                    self.bg_small_screen = false;
                                }
                                extra_tasks::ExtraTask::MagicalLeaf { .. } if cmd.arg(1) as u16 == 0xFFFF => {}
                                _ => return true,
                            }
                            self.deferred_deaths.visual_tasks += usize::from(task.counted);
                            return false;
                        }
                        true
                    });
                }
                if self.main_move_controller && !self.native_frame_open && id == 7 && (cmd.arg(1) as u16) == 0xFFFF {
                    // In a combined tick, the old orbiters already ran before
                    // the script. Release them at the same CB2 boundary as setarg.
                    self.sprites.retain(|s| !matches!(s.machine,
                        SpriteMachine::ReversalOrb { wait_signal: true, .. }));
                    for s in &mut self.sprites {
                        if let SpriteMachine::AuroraRing(_) = &s.machine {
                            s.variant = 1;
                            if let Some(aff) = s.affine.as_mut().filter(|a| a.paused) {
                                aff.paused = false;
                                aff.tick();
                            }
                        }
                        if let SpriteMachine::ConstrictBinding { released, .. } = &mut s.machine {
                            if !*released {
                                *released = true;
                                if let Some(aff) = s.affine.as_mut() {
                                    aff.paused = false;
                                    aff.tick();
                                }
                            }
                        }
                    }
                }
                self.pc += 1;
            }
            "jumpargeq" => {
                let id = cmd.arg(0) as usize;
                if self.args.get(id).copied().unwrap_or(0) == cmd.arg(1) {
                    self.jump(cmd.args()[2].sym().unwrap_or(""));
                } else {
                    self.pc += 1;
                }
            }
            "jumpreteq" => {
                if self.args[ARG_RET_ID] == cmd.arg(0) {
                    self.jump(cmd.args()[1].sym().unwrap_or(""));
                } else {
                    self.pc += 1;
                }
            }
            "jumprettrue" => {
                if self.args[ARG_RET_ID] != 0 {
                    self.jump(cmd.args()[0].sym().unwrap_or(""));
                } else {
                    self.pc += 1;
                }
            }
            "jumpretfalse" => {
                if self.args[ARG_RET_ID] == 0 {
                    self.jump(cmd.args()[0].sym().unwrap_or(""));
                } else {
                    self.pc += 1;
                }
            }
            "choosetwoturnanim" => {
                let target = if self.turn & 1 != 0 {
                    cmd.args()[1].sym().unwrap_or("")
                } else {
                    cmd.args()[0].sym().unwrap_or("")
                };
                self.jump(target);
            }
            "jumpifmoveturn" => {
                if cmd.arg(0) as u32 == self.turn {
                    self.jump(cmd.args()[1].sym().unwrap_or(""));
                } else {
                    self.pc += 1;
                }
            }
            "jumpifcontest" => self.pc += 1, // not a contest
            "goto" => self.jump(cmd.args()[0].sym().unwrap_or("")),
            "call" => {
                let target = cmd.args()[0].sym().unwrap_or("").to_string();
                self.stack.push((self.entry_name.clone(), self.pc + 1));
                self.jump(&target);
            }
            "return" => {
                if let Some((name, pc)) = self.stack.pop() {
                    match self.label_stream(&name) {
                        Some(stream) => {
                            self.entry = stream;
                            self.entry_name = name;
                            self.pc = pc;
                        }
                        None => self.active = false,
                    }
                } else {
                    self.active = false;
                }
            }
            "monbg" => {
                // Cmd_monbg (src/battle_anim.c:530-616): the target's copy
                // becomes a live task (`sMonAnimTaskIdArray[0]`). The second
                // task (`[1]`) needs the target's *partner*, which a single
                // battle has not got (`IsBattlerSpriteVisible` is false), so
                // only the first slot is ever set here.
                self.fx(FxKind::MonBg(cmd.arg(0)));
                self.install_mon_bg(cmd.arg(0),true);
                self.pc += 1;
            }
            "monbg_static" => {
                // Cmd_monbg_static (:816): the very same BG copy, but it
                // creates no task, so `Cmd_end` has nothing to wait for.
                self.fx(FxKind::MonBg(cmd.arg(0)));
                self.install_mon_bg(cmd.arg(0),false);
                self.pc += 1;
            }
            "clearmonbg" => {
                self.fx(FxKind::ClearMonBg(cmd.arg(0)));
                self.mon_bg_hidden=[false;4];
                // The retaliation and post-Rest captures hold the play
                // clock for one VBlank while Task_ClearMonBg copies data.
                self.clear_mon_bg_runs = if matches!(self.entry_name.as_str(), "Move_COUNTER" | "Move_NIGHTMARE") {
                    2
                } else {
                    CLEAR_MON_BG_RUNS
                };
                self.clear_mon_bg = self.mon_bg_task.contains(&true).then_some(self.frame);
                self.pc += 1;
            }
            "clearmonbg_static" => {
                self.fx(FxKind::ClearMonBg(cmd.arg(0)));
                self.mon_bg_hidden=[false;4]; self.mon_bg_copies=[None,None];
                if self.entry_name == "DigSetUp" {
                    self.video_work = Some(VideoWork::ClearWindow { resume: self.frame + 2 });
                } else if self.entry_name == "Move_MEMENTO" {
                    self.video_work = Some(VideoWork::ClearWindow { resume: self.frame + 2 });
                }
                self.pc += 1;
            }
            "setalpha" => {
                let evb = cmd.arg(1);
                self.blend_eva = Some((cmd.arg(0) & 0xFF) as u8);
                self.blend_evb = Some((evb & 0xFF) as u8);
                self.fx(FxKind::SetAlpha(
                    (((evb & 0xFF) << 8) | (cmd.arg(0) & 0xFF)) as u32,
                ));
                self.pc += 1;
            }
            "blendoff" => {
                self.blend_eva = None;
                self.blend_evb = None;
                self.fx(FxKind::BlendOff);
                self.pc += 1;
            }
            "fadetobg" | "fadetobgfromset" | "restorebg" => {
                // The hardware fade takes over BLDCNT. Finishing the fade
                // clears it, so an earlier setalpha no longer mixes OBJs.
                self.blend_eva = None;
                self.blend_evb = None;
                if cmd.op() == "restorebg" {
                    self.fx(FxKind::RestoreBg);
                } else {
                    // fadetobgfromset carries three ids and picks by the
                    // target's side: bg2 when the target is the player, bg1
                    // otherwise (src/battle_anim.c Cmd_fadetobgfromset; the
                    // third id is for the contest variant).
                    let id = if cmd.op() == "fadetobgfromset" {
                        if self.target_is_player {
                            cmd.arg(1)
                        } else {
                            cmd.arg(0)
                        }
                    } else {
                        cmd.arg(0)
                    };
                    self.fx(FxKind::FadeToBg(id));
                }
                // Task_FadeToBg: 16-unit hardware fade out, the bg swap,
                // 16-unit fade back (1 unit per frame + finishing/state
                // frames; single battles take the opponent-side bg for
                // fadetobgfromset).
                let t = self.frame;
                let target=if cmd.op()=="restorebg" {None}
                    else if cmd.op()=="fadetobgfromset" {Some(if self.target_is_player {cmd.arg(1)}else{cmd.arg(0)} as u8)}
                    else {Some(cmd.arg(0) as u8)};
                // In the retail move scripts the ghost BG transfer crosses
                // one more VBlank at full black. Shadow Ball finishes the
                // upload in the same VBlank (continuous play-time counter).
                let extra = u32::from((target == Some(2) && self.entry_name.starts_with("Move_")
                    && self.entry_name != "Move_SHADOW_BALL") || matches!(target, Some(4 | 5 | 12..=14)));
                self.bg_fade = Some(BgFade {
                    start: t,
                    out_done: t + 19 + if matches!(target, Some(4 | 5)) { 0 } else { extra },
                    in_done: t + 38 + extra,
                    target, loaded:false,
                });
                self.pc += 1;
            }
            "changebg" => {
                // `changebg` swaps the background outright (no fade), while
                // `fadetobg` runs Task_FadeToBg around its swap.
                self.load_background(Some(cmd.arg(0) as u8));
                self.fx(FxKind::FadeToBg(cmd.arg(0)));
                self.pc += 1;
            }
            "invisible" => {
                let slot = self.battler_slot_of(cmd.arg(0));
                self.hidden[slot] = true;
                self.drawn_hidden[slot] = true;
                self.fx(FxKind::Invisible(cmd.arg(0)));
                self.pc += 1;
            }
            "visible" => {
                let slot = self.battler_slot_of(cmd.arg(0));
                self.hidden[slot] = false;
                self.drawn_hidden[slot] = false;
                self.fx(FxKind::Visible(cmd.arg(0)));
                self.pc += 1;
            }
            "createsoundtask" if cmd.args().first().and_then(|op| op.sym()) == Some("SoundTask_LoopSEAdjustPanning") => {
                let start = self.adjust_pan(cmd.arg(2)) as i16;
                let end = self.adjust_pan(cmd.arg(3)) as i16;
                let increment = (end - start).signum() * i16::from(cmd.arg(4) as i8).abs();
                let mut task = TimedSound {
                    ticks_to_play: 0,
                    wait: cmd.arg(7) as u8,
                    remaining: u32::from(cmd.arg(5) as u8),
                    song: cmd.arg(1),
                    pan: i32::from(start),
                    slide: Some(sound_pan::Slide::new(start, end, increment, cmd.arg(6) as u8)),
                };
                // The initializer invokes the task once before RunTasks.
                if let Some(cue) = task.step(self.frame) {
                    self.play_se(cue.song, self.frame);
                    self.sfx_log.push(cue);
                }
                if !task.done() { self.sound_tasks.push(SoundTask::Play(task)); }
                self.pc += 1;
            }
            "createsoundtask" if cmd.args().first().and_then(|op| op.sym()) == Some("SoundTask_FireBlast") => {
                self.sound_tasks.push(SoundTask::FireBlast {
                    tick: 0, from: self.adjust_pan(-64), to: self.adjust_pan(63),
                    ring: cmd.arg(1), burst: cmd.arg(2),
                });
                self.pc += 1;
            }
            "createsoundtask" => {
                // Other callbacks still use the one-pass placeholder.
                self.sound_tasks.push(SoundTask::Play(TimedSound {
                    ticks_to_play: 0, wait: 0, remaining: 0, song: 0, pan: 0, slide: None,
                }));
                self.pc += 1;
            }
            "waitsound" => {
                // Cmd_waitsound (src/battle_anim.c:1526-1553): the *sound* task
                // count first, then the same SE drain `end` does.  The count is
                // the previous frame's (see `gates`).
                if self.se_wait_step(self.gate_view().sound_tasks == 0) {
                    self.wait = 1;
                } else {
                    self.wait = 0;
                    self.pc += 1;
                }
            }
            other => {
                // Unknown mnemonic: skip (the generator whitelists all ops,
                // so this is dead code kept as a guard).
                let _ = other;
                self.pc += 1;
            }
        }
    }

    pub(in crate::move_anim) fn fx(&mut self, kind: FxKind) {
        self.fx_log.push(FxEvent {
            frame: self.frame,
            kind,
        });
    }

    /// Queue a visual task and note it in the spawn log (M571's audit reads
    /// the log to rank the templates still running on guessed lifetimes).
    pub(in crate::move_anim) fn push_task(
        &mut self,
        name: &str,
        task: (TaskMachine, u32),
        default_lifetime: bool,
    ) {
        self.spawn_log.push(SpawnRecord {
            kind: "task",
            name: name.to_string(),
            default_lifetime,
        });
        self.next_task_serial+=1;
        self.visual_tasks.push(LiveTask {
            counted:true,
            priority:self.current_task_priority, serial:self.next_task_serial,
            machine: task.0,
            lifetime: task.1,
            name: name.to_string(),
            default_lifetime,
        });
    }

    /// The fallback lifetime for a template/task without a ported callback:
    /// the declared default (by kind for sprites), or 0 while the audit asks
    /// what the animation would cost without the guess
    /// (`zero_all_defaults` / `zeroed`).
    pub(in crate::move_anim) fn fallback_lifetime(&self, name: &str, is_sprite: bool) -> u32 {
        if self.zero_all_defaults || self.zeroed.iter().any(|z| z == name) {
            0
        } else if is_sprite {
            sprite_lifetime(name)
        } else {
            DEFAULT_SPRITE_LIFETIME
        }
    }

    pub(in crate::move_anim) fn jump(&mut self, label: &str) {
        if let Some(stream) = self.label_stream(label) {
            self.entry = stream;
            self.entry_name = label.to_string();
            self.pc = 0;
        } else {
            self.active = false;
        }
    }

    pub(in crate::move_anim) fn cmd_createsprite(&mut self, cmd: &AnimCmd) {
        let template = cmd.args()[0].sym().unwrap_or("").to_string();
        // Stream layout (asm/macros/battle_anim_script.inc):
        // [op, template, anim_battler, subpriority_offset, a0, a1, ...] —
        // the ROM flags byte merges anim_battler|subpriority, so the side
        // is operand 1 (0 = attacker, 1 = target) and gBattleAnimArgs
        // start at operand 3.
        let side = if cmd.arg(1) != 0 {
            ANIM_TARGET
        } else {
            ANIM_ATTACKER
        };
        // The rank this sprite takes in the OAM order (M1040): the flags byte
        // the macro builds is `ANIMSPRITE_IS_TARGET | (offset & 0x7F)`, and
        // `Cmd_createsprite` reads the base picture off *that* bit — not off
        // the operand's own bit 6, which is the delta's sign (battle_anim.c:
        // 372-393).
        let attacker_pic=self.picture_subpriority(ANIM_ATTACKER);
        let target_pic=self.picture_subpriority(ANIM_TARGET);
        let subpriority = createsprite_subpriority(
            cmd.arg(2),
            side == ANIM_TARGET,
            attacker_pic,
            target_pic,
        );
        let argv: Vec<i32> = cmd.args()[3..].iter().map(|o| o.num()).collect();
        let kind = sprite_kind(&template);
        // AnimHitSplatBasic & friends: args[2] selects the anchor (0 =
        // attacker, else target); args[3] picks the affine variant.  Two
        // templates ignore the script side outright: AnimTranslateStinger
        // places its needle on the *attacker* although Poison Sting's script
        // names ANIM_TARGET for the subpriority (battle_anim_bug.c:369), and
        // AnimWaterGunDroplet sits on the *target* although Water Gun's
        // createsprite flags the attacker (battle_anim_water.c:771).
        let anchor_override = match template.as_str() {
            "gWhirlwindLineSpriteTemplate" => Some(if argv.get(2) == Some(&0) { ANIM_ATTACKER } else { ANIM_TARGET }),
            "gHiddenPowerOrbScatterSpriteTemplate" | "gLeechSeedSpriteTemplate" | "gWavyMusicNotesSpriteTemplate"
            | "gFireBlastRingSpriteTemplate" | "gDragonRageFireSpitSpriteTemplate"
            | "gTriAttackTriangleSpriteTemplate" | "gOutrageFlameSpriteTemplate" => Some(ANIM_ATTACKER),
            "gBulletSeedSpriteTemplate" | "gWaterPulseRingSpriteTemplate" | "gSandAttackDirtSpriteTemplate" | "gMudSlapMudSpriteTemplate" | "gMudsportMudSpriteTemplate" |
            "gSwirlingSnowballSpriteTemplate" | "gPoisonGasCloudSpriteTemplate" => Some(ANIM_ATTACKER),
            "gMegaPunchKickSpriteTemplate" |
            "gLockOnTargetSpriteTemplate" | "gLockOnMoveTargetSpriteTemplate" |
            "gMegahornHornSpriteTemplate" | "gTealAlertSpriteTemplate" |
            "gWhiteHaloSpriteTemplate" | "gOpeningEyeSpriteTemplate" |
            "gFallingCoinSpriteTemplate" | "gLightningSpriteTemplate" | "gSpiderWebSpriteTemplate" => Some(ANIM_TARGET),
            "gSporeParticleSpriteTemplate" | "gWaterBubbleSpriteTemplate" | "gSmogCloudSpriteTemplate" | "gToxicBubbleSpriteTemplate" | "gRockFragmentSpriteTemplate"
            | "gSmallDriftingBubblesSpriteTemplate" | "gEmberFlareSpriteTemplate" => Some(ANIM_TARGET),
            "gSmallBubblePairSpriteTemplate" => Some(if argv.get(3) == Some(&0) { ANIM_ATTACKER } else { ANIM_TARGET }),
            "gEmberSpriteTemplate" | "gRockBlastRockSpriteTemplate" => Some(ANIM_ATTACKER),
            "gSpikesSpriteTemplate" | "gSonicBoomSpriteTemplate" => Some(ANIM_ATTACKER),
            "gAcidPoisonBubbleSpriteTemplate" => Some(ANIM_ATTACKER),
            "gPsywaveRingSpriteTemplate" | "gSignalBeamRedOrbSpriteTemplate"
            | "gSignalBeamGreenOrbSpriteTemplate" | "gShadowBallSpriteTemplate"
            | "gGoldRingSpriteTemplate" | "gMetalSoundSpriteTemplate"
            | "gScreechRingSpriteTemplate" | "gSupersonicRingSpriteTemplate"
            | "gOctazookaBallSpriteTemplate" | "gMistBallSpriteTemplate"
            | "gAuroraBeamRingSpriteTemplate" => Some(ANIM_ATTACKER),
            "gSafariBaitSpriteTemplate" | "gSafariRockTemplate" | "gBatonPassPokeballSpriteTemplate" => Some(ANIM_ATTACKER),
            "gAngerMarkSpriteTemplate" => Some(if argv.first() == Some(&0) {ANIM_ATTACKER} else {ANIM_TARGET}),
            "gThunderboltOrbSpriteTemplate" | "gCuttingSliceSpriteTemplate" | "gAirCutterSliceSpriteTemplate"
            | "gIceCrystalSpiralInwardSmall" | "gIceCrystalSpiralInwardLarge" => Some(ANIM_TARGET),
            "gSparkElectricitySpriteTemplate" => {
                let partner_visible = self.visible_anim_battler(self.battler_slot_of(2));
                Some(match argv.get(4).copied().unwrap_or(ANIM_ATTACKER) {
                    2 if partner_visible => 2,
                    3 if partner_visible => 3,
                    0 | 2 => ANIM_ATTACKER,
                    _ => ANIM_TARGET,
                })
            }
            "gSparkElectricityFlashingSpriteTemplate" => Some(if argv.get(7).copied().unwrap_or(0) & 0x8000 != 0 {
                ANIM_TARGET
            } else {
                ANIM_ATTACKER
            }),
            "gLinearStingerSpriteTemplate" | "gWebThreadSpriteTemplate" |
            "gSwiftStarSpriteTemplate" | "gRazorLeafCutterSpriteTemplate" |
            "gRazorLeafParticleSpriteTemplate" | "gSpinningSparkleSpriteTemplate" |
            "gBreathPuffSpriteTemplate" => Some(ANIM_ATTACKER),
            "gWaterGunDropletSpriteTemplate" | "gElectricitySpriteTemplate" | "gEllipticalGustSpriteTemplate" => Some(ANIM_TARGET),
            "gGustToTargetSpriteTemplate" => Some(ANIM_ATTACKER),
            // `AnimRedX` moves its sprite onto args[0]'s battler when that is
            // 0 and leaves it on the createsprite placement — the animation
            // *target* — otherwise (battle_anim_psychic.c:790-793).  Both
            // placements are `X_2`/`Y_PIC_OFFSET`, so the choice is the anchor
            // alone: IMPRISON's `…, ANIM_ATTACKER, 5, ANIM_ATTACKER, 40`
            // stamps the X on the user, ROCK_TOMB's `…, ANIM_TARGET, 5,
            // ANIM_TARGET, 50` leaves it over the target (M1051).
            "gDirtMoundSpriteTemplate" | "gDirtPlumeSpriteTemplate" |
            "gTailGlowOrbSpriteTemplate" | "gRedXSpriteTemplate" | "gElectricPuffSpriteTemplate" => Some(if argv.first() == Some(&0) {
                ANIM_ATTACKER
            } else {
                ANIM_TARGET
            }),
            "gFistFootSpriteTemplate" => Some(if argv.get(3) == Some(&0) {
                ANIM_ATTACKER
            } else {
                ANIM_TARGET
            }),
            // AnimEndureEnergy places its sprite on args[0]'s battler
            // (battle_anim_effects_1.c:4812-4826).
            "gEndureEnergySpriteTemplate" => Some(if argv.first() == Some(&0) {
                ANIM_ATTACKER
            } else {
                ANIM_TARGET
            }),
            // AnimTravelDiagonally's own init calls park the hand/foot on
            // args[5]'s battler (battle_anim_mons.c:1493-1505).  KARATE CHOP's
            // template is the same callback behind a second name
            // (battle_anim_fight.c:88-97 and :100-109 both end in
            // `AnimSlideHandOrFootToTarget`).
            "gJumpKickSpriteTemplate" | "gKarateChopSpriteTemplate" | "gSnoreZSpriteTemplate" => {
                Some(if argv.get(5) == Some(&0) {
                    ANIM_ATTACKER
                } else {
                    ANIM_TARGET
                })
            }
            // These two name their battler in args[0] — AnimHitSplatRandom's
            // `args[0] == ANIM_ATTACKER` and AnimHitSplatOnMonEdge's
            // `GetAnimBattlerSpriteId(args[0])` (battle_anim_normal.c:944-969) —
            // so they cannot take the hit splat family's args[2] rule below.
            // `AnimFistOrFootRandomPos` is the same shape: DOUBLE KICK's
            // createsprite names the attacker while args[0] = 1 parks the
            // fist on the target (battle_anim_fight.c:461-464).
            "gRandomPosHitSplatSpriteTemplate" | "gMonEdgeHitSplatSpriteTemplate"
            | "gFistFootRandomPosSpriteTemplate" | "gSlashSliceSpriteTemplate" => {
                Some(if argv.first() == Some(&0) {
                    ANIM_ATTACKER
                } else {
                    ANIM_TARGET
                })
            }
            // `AnimCrossChopHand` places the hand on the *target* whatever side
            // the script's createsprite named (`InitSpritePosToAnimTarget`,
            // battle_anim_fight.c:514).
            "gCrossChopHandSpriteTemplate" | "gConstrictBindingSpriteTemplate"
            | "gSharpTeethSpriteTemplate" | "gClampJawSpriteTemplate"
            | "gVineWhipSpriteTemplate" | "gSlamHitSpriteTemplate"
            | "gViceGripSpriteTemplate" | "gStompFootSpriteTemplate"
            | "gPresentHealParticleSpriteTemplate" | "gConversion2SpriteTemplate"
            | "gAbsorptionOrbSpriteTemplate" | "gLeechLifeNeedleSpriteTemplate"
            | "gRedHeartBurstSpriteTemplate" => Some(ANIM_TARGET),
            "gThinRingExpandingSpriteTemplate" | "gThinRingShrinkingSpriteTemplate"
            | "gHealingBlueStarSpriteTemplate" | "gExplosionSpriteTemplate" => Some(if argv.get(2) == Some(&0) {ANIM_ATTACKER} else {ANIM_TARGET}),
            // `AnimSlidingKick` does the same (`InitSpritePosToAnimTarget`,
            // :550) — ROLLING KICK's createsprite names the attacker for the
            // subpriority, but the foot still lands on the target.
            "gSlidingKickSpriteTemplate" => Some(ANIM_TARGET),
            // `AnimGrantingStars` only overrides the createsprite placement when
            // args[2] is 0, and then it is the attacker's own coords
            // (battle_anim_effects_1.c:4159-4161).
            "gGrantingStarsSpriteTemplate" => Some(if argv.get(2) == Some(&0) {
                ANIM_ATTACKER
            } else {
                ANIM_TARGET
            }),
            "gSpinningBoneSpriteTemplate" | "gGuillotineSpriteTemplate" | "gMeanLookEyeSpriteTemplate"
            | "gWillOWispFireSpriteTemplate" | "gCurseGhostSpriteTemplate" => Some(ANIM_TARGET),
            "gCurseNailSpriteTemplate" => Some(ANIM_ATTACKER),
            // The two callbacks below always place their sprite on the
            // *attacker* whatever side the script named: `AnimVoltTackleOrbSlide`
            // (`GetBattlerSpriteCoord(gBattleAnimAttacker, …)`) and
            // `AnimSludgeProjectile` (`InitSpritePosToAnimAttacker`).
            "gConfuseRayBallBounceSpriteTemplate" |
            "gHyperBeamOrbSpriteTemplate" | "gHydroCannonChargeSpriteTemplate" | "gHydroCannonBeamSpriteTemplate" |
            "gZapCannonBallSpriteTemplate" | "gZapCannonSparkSpriteTemplate" | "gDragonBreathFireSpriteTemplate" |
            "gSuperpowerOrbSpriteTemplate" | "gSuperpowerFireballSpriteTemplate" |
            "gVoltTackleOrbSlideSpriteTemplate" | "gSludgeProjectileSpriteTemplate" | "gGreenStarSpriteTemplate"
            | "gPresentSpriteTemplate" | "gWeakFrustrationAngerMarkSpriteTemplate"
            | "gBlackBallSpriteTemplate" | "gIceBallChunkSpriteTemplate"
            | "gEggThrowSpriteTemplate" | "gLetterZSpriteTemplate" | "gRedHeartProjectileSpriteTemplate" => {
                Some(ANIM_ATTACKER)
            }
            _ => match kind {
                // AnimSpriteOnMonPos (the hit splats, gScratchSpriteTemplate …)
                // picks its mon from args[2]: 0 = the attacker, anything else the
                // target (battle_anim_mons.c:1409-1430).
                SpriteKind::HitSplat => match argv.get(2).copied() {
                    Some(0) => Some(ANIM_ATTACKER),
                    Some(n) if n != 0 => Some(ANIM_TARGET),
                    _ => None,
                },
                _ => None,
            },
        };
        let machine = self.sprite_machine(&template, &argv, anchor_override.unwrap_or(side));
        if template == "gFangSpriteTemplate" && self.bg_fade.as_ref()
            .is_some_and(|fade| matches!(fade.target, Some(4 | 5)) && fade.out_done == self.frame) {
            // The fang has been initialized when the BG upload reaches
            // VBlank. Its first OAM survives the interrupted callback.
            self.video_work = Some(VideoWork::ClearWindow { resume: self.frame + 2 });
        }
        // The init callbacks that re-place their sprite leave the argv behind:
        // `sprite->x` is what both the flight and the renderer start from.
        let (init_x, init_y) = if template == "gRoarNoiseLineSpriteTemplate" {
            (self.initial_x_offset(argv.first().copied().unwrap_or(0)) as i16,
             (self.anchor(side).coord_y() - self.pic_offset_y_side(side) + argv.get(1).copied().unwrap_or(0)) as i16)
        } else if template == "gSpinningSparkleSpriteTemplate" {
            (
                self.initial_x_offset(argv.first().copied().unwrap_or(0)) as i16,
                argv.get(1).copied().unwrap_or(0) as i16,
            )
        } else {
            machine.init_offsets().unwrap_or((
                argv.first().copied().unwrap_or(0) as i16,
                argv.get(1).copied().unwrap_or(0) as i16,
            ))
        };
        let default_lifetime = self.last_sprite_default;
        self.spawn_log.push(SpawnRecord {
            kind: "sprite",
            name: template.clone(),
            default_lifetime,
        });
        // A template with a real `affineAnims` table starts its runner here
        // (`CreateSprite` marks the sprite as beginning, src/sprite.c:540).
        // Two of them start on a *chosen* variant instead of the first one,
        // because their init callback calls `StartSpriteAffineAnim` itself —
        // the hit splat family, whose `args[3]` is that variant
        // (battle_anim_normal.c:911-941) — and for those the chained
        // `AnimateSprite` that `CreateSpriteAndAnimate` runs right after the
        // init callback is what begins the animation, on the creation frame
        // (`cmd_createsprite` ticks it once, the way the flight machines'
        // `spawned()` does).
        let splat = matches!(
            template.as_str(),
            "gBasicHitSplatSpriteTemplate"
                | "gWaterHitSplatSpriteTemplate"
                | "gHandleInvertHitSplatSpriteTemplate"
                | "gPersistHitSplatSpriteTemplate"
                | "gMonEdgeHitSplatSpriteTemplate"
                | "gRandomPosHitSplatSpriteTemplate"
                | "gFlashingHitSplatSpriteTemplate"
        );
        // `AnimHitSplatRandom`'s variant is `args[1]` (already drawn when it was
        // -1, `sprite_machine` leaves it in `last_sprite_variant`); the other
        // four take `args[3]`.  Three more templates start on a variant their
        // *own* init callback picked with `StartSpriteAffineAnim` —
        // `AnimYawnCloud` (args[0]), `AnimVoltTackleOrbSlide` (1) and
        // `AnimSleepLetterZ` (1 for a foe attacker's copy) — and leave it in
        // the same field.
        let init_variant = matches!(
            template.as_str(),
            "gYawnCloudSpriteTemplate" | "gTearDropSpriteTemplate"
                | "gVoltTackleOrbSlideSpriteTemplate"
                | "gGrowingShockWaveOrbSpriteTemplate"
                | "gDragonBreathFireSpriteTemplate"
                | "gUproarRingSpriteTemplate"
                | "gSleepLetterZSpriteTemplate"
                | "gSharpTeethSpriteTemplate"
                | "gClampJawSpriteTemplate"
        );
        let splat_index = if template == "gRandomPosHitSplatSpriteTemplate" || init_variant {
            self.last_sprite_variant
        } else {
            argv.get(3).copied().unwrap_or(0).max(0) as usize
        };
        let constrict=template=="gConstrictBindingSpriteTemplate";
        let affine = firered_data::move_anim_gfx::MoveAnimGfx::shared()
            .template(&template)
            // The rock OBJ is not in affine mode. Bullet Seed pauses its
            // rotation on the way out and restarts it on the bounce.
            .filter(|_| !matches!(machine, SpriteMachine::Twister { .. } | SpriteMachine::BulletSeed { .. }))
            .and_then(|t| t.affine.as_ref())
            .and_then(|a| {
                let index = if template == "gIceBallChunkSpriteTemplate" {
                    usize::from(self.rollout_counter.saturating_sub(1)).min(4)
                } else if constrict {argv.get(2).copied().unwrap_or(0).max(0) as usize % a.variants.len().max(1)} else if splat || init_variant {
                    splat_index.min(a.variants.len().saturating_sub(1))
                } else {
                    0
                };
                let ops = a.variants.get(index).or_else(|| a.variants.first())?;
                let mut anim = AffineAnim::new_variant(*ops, index);
                if template == "gHiddenPowerOrbSpriteTemplate" {
                    anim.tick();
                    anim.paused = true;
                } else if template == "gAuroraBeamRingSpriteTemplate" && self.args[7] as i16 != -1 {
                    anim.paused = true;
                } else if matches!(template.as_str(), "gGustToTargetSpriteTemplate" | "gWaterGunDropletSpriteTemplate" | "gSpinningBoneSpriteTemplate" |
                            "gShadowBallSpriteTemplate" | "gAuroraBeamRingSpriteTemplate" |
                            "gSpiderWebSpriteTemplate" | "gLargeFlameSpriteTemplate" | "gDragonRageFireSpitSpriteTemplate" |
                            "gMegahornHornSpriteTemplate" | "gTriAttackTriangleSpriteTemplate" | "gSpinningHandOrFootSpriteTemplate" |
                            "gFangSpriteTemplate" | "gSludgeProjectileSpriteTemplate" |
                            "gStockpileAbsorptionOrbSpriteTemplate" | "gPowerAbsorptionOrbSpriteTemplate" |
                            "gFlyBallUpSpriteTemplate" | "gDiveBallSpriteTemplate" |
                            "gBounceBallShrinkSpriteTemplate" | "gRazorWindTornadoSpriteTemplate" |
                            "gBonemerangSpriteTemplate" | "gRockBlastRockSpriteTemplate" |
                            "gHiddenPowerOrbScatterSpriteTemplate" | "gPersistHitSplatSpriteTemplate" | "gFocusPunchFistSpriteTemplate" |
                            "gAromatherapyBigFlowerSpriteTemplate" |
                            "gSilverWindBigSparkSpriteTemplate" | "gSilverWindMediumSparkSpriteTemplate" |
                            "gSunlightRaySpriteTemplate" | "gWhirlpoolSpriteTemplate" |
                            "gSilverWindSmallSparkSpriteTemplate" |
                            "gMegaPunchKickSpriteTemplate" | "gHyperVoiceRingSpriteTemplate" |
                            "gFastFlyingMusicNotesSpriteTemplate" | "gPsychUpSpiralSpriteTemplate" |
                            "gLusterPurgeCircleSpriteTemplate" | "gSlowFlyingMusicNotesSpriteTemplate" | "gTearDropSpriteTemplate" | "gYawnCloudSpriteTemplate" |
                            "gSwordsDanceBladeSpriteTemplate" | "gWavyMusicNotesSpriteTemplate" |
                            "gFallingCoinSpriteTemplate" | "gKnockOffStrikeSpriteTemplate" |
                            "gLetterZSpriteTemplate" | "gMimicOrbSpriteTemplate" | "gUproarRingSpriteTemplate" | "gMetronomeFingerSpriteTemplate" | "gFollowMeFingerSpriteTemplate" |
                            "gWaterBubbleProjectileSpriteTemplate" | "gWaterBubbleSpriteTemplate" |
                            "gPoisonBubbleSpriteTemplate" | "gSludgeBombHitParticleSpriteTemplate" |
                            "gAcidPoisonBubbleSpriteTemplate" | "gAcidPoisonDropletSpriteTemplate" |
                            "gMetalSoundSpriteTemplate" | "gScreechRingSpriteTemplate" | "gSupersonicRingSpriteTemplate" |
                            "gSleepLetterZSpriteTemplate" | "gSoftBoiledEggSpriteTemplate" |
                            "gIceBallChunkSpriteTemplate" | "gIceBeamInnerCrystalSpriteTemplate" | "gIceCrystalSpiralInwardLarge" | "gPsywaveRingSpriteTemplate" |
                            "gIceCrystalHitLargeSpriteTemplate" | "gIceCrystalHitSmallSpriteTemplate" |
                            "gBasicHitSplatSpriteTemplate" | "gWaterHitSplatSpriteTemplate" | "gRandomPosHitSplatSpriteTemplate" |
                            "gHandleInvertHitSplatSpriteTemplate" | "gMonEdgeHitSplatSpriteTemplate" |
                            "gSparkElectricityFlashingSpriteTemplate" | "gThunderboltOrbSpriteTemplate" |
                            "gBlendThinRingExpandingSpriteTemplate" | "gThinRingExpandingSpriteTemplate" | "gThinRingShrinkingSpriteTemplate" |
                            "gAngerMarkSpriteTemplate" | "gRecycleSpriteTemplate" | "gTrickBagSpriteTemplate" |
                            "gZapCannonSparkSpriteTemplate" | "gDragonBreathFireSpriteTemplate" |
                            "gHydroCannonChargeSpriteTemplate" | "gHydroCannonBeamSpriteTemplate" |
                            "gWaterPulseRingSpriteTemplate" | "gConfuseRayBallBounceSpriteTemplate" |
                            "gWeatherBallWaterDownSpriteTemplate" | "gWeatherBallRockDownSpriteTemplate" | "gWeatherBallIceDownSpriteTemplate" |
                            "gSuperpowerOrbSpriteTemplate" | "gTailGlowOrbSpriteTemplate" | "gPsychoBoostOrbSpriteTemplate" |
                            "gRockScatterSpriteTemplate" |
                            "gGrowingChargeOrbSpriteTemplate" | "gGrowingShockWaveOrbSpriteTemplate" |
                            "gPresentSpriteTemplate" | "gVoltTackleOrbSlideSpriteTemplate" |
                            "gAbsorptionOrbSpriteTemplate" | "gLeechLifeNeedleSpriteTemplate" |
                            "gSpitUpOrbSpriteTemplate" | "gFlashingHitSplatSpriteTemplate" |
                            "gSharpTeethSpriteTemplate" | "gClampJawSpriteTemplate") {
                    // CreateSpriteAndAnimate and the creation frame's AnimateSprites.
                    anim.tick();
                    if !self.native_frame_open { anim.tick(); }
                } else if constrict {anim.paused=true;anim.tick();}
                else if splat || matches!(template.as_str(), "gConversionSpriteTemplate" | "gConversion2SpriteTemplate") {anim.tick();}
                Some(anim)
            });
        let green_group=if let SpriteMachine::GreenStar {group,init,..}=&machine {Some((group.clone(),*init))}else {None};
        let oam_priority = if let SpriteMachine::Spore { start, tick, .. } = &machine {
            let angle = (start + 2 * (tick - 1)) as u8;
            if (64..192).contains(&angle) { 2 } else { 3 }
        } else if let SpriteMachine::Gas(gas) = &machine {
            gas.priority
        } else if let SpriteMachine::Smog(cloud) = &machine {
            cloud.priority()
        } else if matches!(machine, SpriteMachine::FlyingSand { .. }) {
            // The crescent is split into two priority-one sub-OBJs.
            1
        } else if matches!(machine, SpriteMachine::WindDrift { .. }) {
            match argv.get(5) {
                Some(1) => 3,
                Some(2) => 1,
                _ => 2,
            }
        } else if template == "gProtectSpriteTemplate"
            || (template == "gSparkElectricitySpriteTemplate"
                && argv.get(6).is_some_and(|flags| flags & 1 != 0)) {
            // Unused battle picture BGs start at priority zero. A monbg copy
            // sets its BG to priority two before the sprite asks for BG + 1.
            let id = self.battler_slot_of(anchor_override.unwrap_or(side));
            let bg2 = |slot: usize| matches!(slot, 0 | 3);
            if self.mon_bg_copies.iter().flatten().any(|copy| bg2(copy.id) == bg2(id)) { 3 } else { 1 }
        } else { ANIM_OAM_PRIORITY };
        let oam_priority = match machine {
            SpriteMachine::Twister { angle, .. } => if angle < 128 { 1 } else { 3 },
            SpriteMachine::Feather(feather) => if feather.behind { 2 } else { 1 },
            SpriteMachine::ConfuseRaySpiral { .. } => 1,
            SpriteMachine::WispFire { tick, start } =>
                if (64..=195).contains(&((start + 7 * tick) as u8)) { 2 } else { 1 },
            _ => oam_priority,
        };
        let subpriority = match &machine {
            SpriteMachine::Petal { .. } | SpriteMachine::ReversalOrb { .. } |
            SpriteMachine::HyperBeam { .. } => machine.orbit_priority().unwrap_or(subpriority),
            SpriteMachine::Ingrain { orbit: None, .. } => {
                let i = if template == "gFrenzyPlantRootSpriteTemplate" { 3 } else { 2 };
                attacker_pic + argv.get(i).copied().unwrap_or(0)
            }
            SpriteMachine::TrickBag(bag) => bag.subpriority(),
            SpriteMachine::LightWall { .. } if self.attacker_is_player => 200,
            _ => subpriority,
        };
        self.sprites.push(AnimSprite {
            // Subsequent loads don't change a template's palette bank.
            tag: match template.as_str() {
                "gZapCannonBallSpriteTemplate" => 10171,
                "gAirWaveCrescentSpriteTemplate" => 10154,
                "gDizzyPunchDuckSpriteTemplate" => 10073,
                "gWeatherBallNormalDownSpriteTemplate" => 10283,
                "gWeatherBallIceDownSpriteTemplate" => 10263,
                "gPetalDanceBigFlowerSpriteTemplate" | "gPetalDanceSmallFlowerSpriteTemplate" => 10159,
                "gWaterBubbleProjectileSpriteTemplate" => 10146,
                "gSuperpowerFireballSpriteTemplate" => 10256,
                "gSuperpowerOrbSpriteTemplate" | "gGrowingChargeOrbSpriteTemplate" | "gGrowingShockWaveOrbSpriteTemplate" => 10212,
                "gRazorLeafParticleSpriteTemplate" => 10063,
                "gRazorLeafCutterSpriteTemplate" => 10160,
                "gLusterPurgeCircleSpriteTemplate" => 10267,
                "gMoonSpriteTemplate" => 10194,
                "gMoonlightSparkleSpriteTemplate" => 10195,
                "gTearDropSpriteTemplate" => 10155,
                _ if matches!(machine, SpriteMachine::JaggedNote { .. }) => 10225,
                _ => self.cur_tag,
            },
            template,
            kind,
            side,
            x: init_x,
            y: init_y,
            anchor_override,
            variant: self.last_sprite_variant,
            flip: self.last_sprite_flip,
            subpriority,
            oam_priority,
            oam_order: usize::MAX, sprite_palette_rotation: 0,
            age: 0,
            machine,
            default_lifetime,
            affine,
            counted: true,
        });
        if matches!(self.sprites.last().map(|s| &s.machine), Some(SpriteMachine::Meteor { tick: 0, .. })) {
            let mut child = AnimSprite::mini_star(side, 10233, (init_x, init_y), 5);
            child.init_mini_star(self.random(), self.random(), false);
            self.sprites.push(child);
        }
        if let Some((group,init))=green_group {
            // AnimGreenStar calls CreateSprite twice (not AndAnimate),
            // StartSpriteAnim(1/2), then replaces both callbacks. Their
            // initializer must never draw another Random or create children.
            let parent=self.sprites.last().unwrap().clone();
            for part in 1..=2 {
                let mut child=parent.clone();child.variant=part;child.subpriority=(subpriority+1)&0xff;
                child.counted=false;child.machine=SpriteMachine::GreenStar {group:group.clone(),part,init,oam:None};
                self.sprites.push(child);
            }
        }
        if let Some(parent) = self.sprites.last().filter(|s| matches!(s.machine, SpriteMachine::ThunderWave { .. })) {
            // AnimThunderWave creates a second counted OBJ at x + 32. Both
            // callbacks run in the creation frame's AnimateSprites pass.
            let mut right = parent.clone();
            right.x += 32;
            if let SpriteMachine::ThunderWave { right_half, .. } = &mut right.machine { *right_half = true; }
            self.sprites.push(right);
        }
        if let Some((left, jitter, parent_side, parent_anchor, parent_oam_prio)) =
            self.sprites.last().and_then(|s| match s.machine {
                SpriteMachine::FistFootRandomPos { left, jitter } => {
                    Some((left, jitter, s.side, s.anchor_override, s.oam_priority))
                }
                _ => None,
            })
        {
            // AnimFistOrFootRandomPos spawns an uncounted gBasicHitSplatSpriteTemplate
            // via CreateSprite at (sprite->x, sprite->y) with subpriority + 1,
            // StartSpriteAffineAnim(0), and SpriteCallbackDummy; it is destroyed
            // in AnimFistOrFootRandomPos_Step alongside the parent.
            let child_affine = firered_data::move_anim_gfx::MoveAnimGfx::shared()
                .template("gBasicHitSplatSpriteTemplate")
                .and_then(|t| t.affine.as_ref())
                .and_then(|a| a.variants.first().cloned())
                .map(|ops| {
                    let mut anim = AffineAnim::new_variant(ops, 0);
                    if !self.native_frame_open {
                        anim.tick();
                    }
                    anim
                });
            let cx = init_x.wrapping_add(jitter.0);
            let cy = init_y.wrapping_add(jitter.1);
            self.sprites.push(AnimSprite {
                template: "gBasicHitSplatSpriteTemplate".to_string(),
                kind: SpriteKind::HitSplat,
                side: parent_side,
                x: cx,
                y: cy,
                anchor_override: parent_anchor,
                tag: self.cur_tag,
                variant: 0,
                flip: (false, false),
                subpriority: (subpriority + 1) & 0xFF,
                oam_priority: parent_oam_prio,
                oam_order: usize::MAX,
                sprite_palette_rotation: 0,
                age: 0,
                machine: SpriteMachine::FistFoot { left, init: (cx, cy) },
                default_lifetime: false,
                affine: child_affine,
                counted: false,
            });
        }
        // The decomp loads gBattleAnimArgs with the sprite's argv before
        // creating it; later jumpargeq reads see the same pollution.
        for (i, v) in argv.iter().take(16).enumerate() {
            self.args[i] = *v;
        }
        // AnimAngerMark mirrors the global argument itself, before storing its
        // affine-ended destruction callback (battle_anim_effects_2.c:2285).
        if self.sprites.last().is_some_and(|sprite| sprite.template == "gAngerMarkSpriteTemplate")
            && self.battler_slot_of(if argv.first() == Some(&0) {ANIM_ATTACKER} else {ANIM_TARGET}) & 1 != 0 {
            self.args[1] = (self.args[1] as i16).wrapping_neg() as i32;
        }
        self.pc += 1;
    }

    /// `Random()` (src/random.c:10-14): the global LCG's high halfword, in
    /// `[0, 0xFFFF]` — never negative, which is what makes
    /// `Random() % 48 - 24` land in `[-24, 23]` (`AnimHitSplatRandom`'s own
    /// jitter).
    pub(in crate::move_anim) fn random(&mut self) -> i32 {
        self.rng_calls+=1;
        lcg_random(&mut self.rng)
    }

    /// SetAnimSpriteInitialXOffset (battle_anim_mons.c:735-757): a positive
    /// offset runs *toward* the other battler, so it flips sign when the
    /// attacker sits right of its target, and a same-column pair falls back on
    /// the attacker's own side.
    pub(in crate::move_anim) fn initial_x_offset(&self, offset: i32) -> i32 {
        let attacker_x = self.anchor(ANIM_ATTACKER).coord_x();
        let target_x = self.anchor(ANIM_TARGET).coord_x();
        if attacker_x > target_x || (attacker_x == target_x && !self.attacker_is_player) {
            -offset
        } else {
            offset
        }
    }

}
