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
                    trace.step(&self.battlers, &self.shakes);
                }
            }
            self.finish_new_palette_callbacks(previous_serial, new_sprite_palette);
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
            VideoWork::FinishWaveLoad { .. } => false,
        })
    }

    pub(in crate::move_anim) fn begin_display_frame(&mut self) -> bool {
        self.frame += 1;
        self.pan_writes.clear();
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
        if self.video_busy() { return false; }
        if self.electric_oam_hold == Some(self.frame) {
            return false;
        }
        self.electric_oam_hold = None;
        if self.sprites.len() > 1 {
            let mut indices: Vec<_> = (0..self.sprites.len()).collect();
            indices.sort_by_cached_key(|&i| self.sprite_oam_key(&self.sprites[i]));
            for (order, slot) in indices.into_iter().enumerate() { self.sprites[slot].oam_order = order; }
        } else if let Some(sp) = self.sprites.first_mut() {
            sp.oam_order = 0;
        }
        // The visible OAM still holds the preceding callbacks' positions and
        // visibility. Palette changes have their own VBlank transfer.
        for sprite in &mut self.sprites { sprite.gust_palette_rotation = self.gust_palette_rotation; }
        self.displayed_projectiles.clear();
        self.displayed_projectiles.extend(self.sprites.iter().filter(|sp| sp.uses_buffered_oam())
            // RunTasks creates these after BuildOamBuffer. Their first uploaded
            // OAM comes from the following frame's AnimateSprites pass.
            .filter(|sp| !matches!(sp.machine, SpriteMachine::ElectricBoltSegment { ticks: 1, .. }))
            .filter(|sp| sp.age != 0 || !matches!(sp.machine, SpriteMachine::EruptionRock(_) | SpriteMachine::VoltBolt { .. } | SpriteMachine::SkillSwapOrb(_) | SpriteMachine::Raindrop { .. })).cloned());
        true
    }

    pub(in crate::move_anim) fn tick_visual_callbacks(&mut self) {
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
        self.drawn_minimize=self.minimize.clone();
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
        let uploaded_task_oam = std::mem::take(&mut self.queued_task_oam);
        let uploaded_rot = std::mem::take(&mut self.queued_rot_oam);
        self.uploaded_shake_bg3 = None;
        for task in &self.visual_tasks {
            if let TaskMachine::Shake(shake) = &task.machine {
                if let Some(id) = shake.slot.filter(|&id|
                    !self.mon_bg_copies.iter().flatten().any(|copy| copy.id == id)) {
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
            if let TaskMachine::Extra(extra) = &task.machine {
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
                if let extra_tasks::ExtraTask::VoltTackleReappear { slot, .. } = **extra {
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
            if let SpriteMachine::TerrainOrMonShake { kind: 0, val, .. } = &sp.machine {
                self.uploaded_shake_bg3 = Some(*val);
            }
        }
        self.drawn_battler_offsets = std::array::from_fn(|i| [
            uploaded_x[i].unwrap_or(self.battlers[i].x2),
            uploaded_y[i].unwrap_or(self.battlers[i].y2),
        ]);
        self.drawn_shakes = std::array::from_fn(|i| uploaded_task_oam[i].unwrap_or(self.shakes[i]));
        // `RunTasks` executes after `BuildOamBuffer` (which calls
        // `CopyMatricesToOamBuffer`), so `SetSpriteRotScale` writes land in the
        // following frame's OAM buffer and appear on the display frame after
        // that — queued through `queued_rot_oam` just like `queued_task_oam`.
        self.drawn_rotation =
            std::array::from_fn(|i| uploaded_rot[i].unwrap_or(self.sprite_rot[i]));
        self.drawn_substitute_picture=self.substitute_picture;self.drawn_picture_alpha=self.picture_alpha;self.drawn_picture_matrix=self.picture_matrix;
        for (id, uploaded) in std::mem::take(&mut self.scaling_oam).into_iter().enumerate() {
            if let Some(oam) = uploaded {
                self.drawn_picture_matrix[id] = oam.matrix;
                self.drawn_battler_offsets[id] = oam.offset;
                if uploaded_task_oam[id].is_none() {
                    self.drawn_shakes[id] = oam.shake;
                }
            }
        }
        let [[px, py], [ex, ey], ..] = self.drawn_battler_offsets;
        self.drawn_offsets = (ex, ey, px, py);
        self.drawn_mon_palette_blend = self.mon_palette_blend;
        self.drawn_role_play = self.role_play.clone();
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
        *self.drawn_bg_palette_blend = *self.bg_palette_blend;
        *self.drawn_raw_bg=*self.raw_bg_faded;
        self.drawn_bg_scroll=self.bg_scroll;self.drawn_bg_small_screen=self.bg_small_screen;
        self.drawn_mon_bg_copies = self.mon_bg_copies.clone();
        self.drawn_mon_bg_hidden = self.mon_bg_hidden;
        self.drawn_hidden = self.hidden;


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
        if let Some(VideoWork::FinishWaveLoad { frame }) = self.video_work {
            // Retail SURF sets sAnimFramesToWait=24 on frame 3; it first
            // decrements on frame 5. Frame 4 only finishes the preceding CB2.
            if self.frame == frame + 1 { return; }
            if self.frame > frame + 1 { self.video_work = None; }
        }
        // InitBattleAnimBg clears 8 KiB of tiles and the 32x64 tilemap.
        // In the retail trace the preceding CB1 runs on the first clear-task
        // callback, then two VBlanks pass inside its second callback. Even a
        // delay that already reached zero cannot resume CB1 during the copy.
        if self.main_move_controller && self.clear_mon_bg.is_some_and(|start| (2..=self.clear_mon_bg_runs).contains(&(self.frame - start))) {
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
                loop {
                    self.exec_one();
                    if self.wait != 0 || !self.active || self.video_busy() {
                        break;
                    }
                }
                // Both retail electric scripts cross VBlank during a batch of
                // these affine initializers. With seven or fewer, AgbMain
                // finishes in the same refresh (measured with the play clock).
                if self.spawn_log[first_spawn..].iter().filter(|spawn| matches!(spawn.name.as_str(),
                    "gSparkElectricityFlashingSpriteTemplate" | "gThunderboltOrbSpriteTemplate" | "gSpitUpOrbSpriteTemplate")).count() >= 8 {
                    self.electric_oam_hold = Some(self.frame + 1);
                }
            }
        }
    }

    pub(in crate::move_anim) fn tick_tasks(&mut self) {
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
            if let Some(copy)=copy.as_ref().filter(|c|c.follow) {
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
                gust_palette_rotation: &mut self.gust_palette_rotation,
                raw_bg_base:&mut self.raw_bg_base,raw_bg_faded:&mut self.raw_bg_faded,drawn_raw_bg:&mut self.drawn_raw_bg,
                minimize:&mut self.minimize,
                stat_change:&mut self.stat_change,frame,sfx:&mut self.sfx_log,
                se_until:&mut self.se_until,
                metal: &mut self.metal, cure: &mut self.cure, surf: &mut self.surf, gray: &mut self.gray, video_work: &mut self.video_work,
                form_change:&mut self.form_change,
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
            let clear_bg_stalled = self.main_move_controller
                && self
                    .clear_mon_bg
                    .is_some_and(|start| (2..=self.clear_mon_bg_runs).contains(&(self.frame - start)));
            let mut dead_sprites = 0usize;
            self.sprites.retain_mut(|s| {
                if clear_bg_stalled && matches!(s.machine, SpriteMachine::SlideMon { .. }) {
                    return true;
                }
                // The callback runs first and sees the affine runner's flag as
                // of the previous frame (`AnimateSprites` calls them in that
                // order, src/sprite.c:304-318).
                let affine_ended = s.affine.as_ref().is_some_and(|a| a.ended);
                ctx.sprite_subpriority = s.subpriority;
                let alive = s.machine.step(&mut ctx, affine_ended);
                ctx.flush_initial_fade();
                if alive {
                    if let SpriteMachine::TrickBag(bag) = &s.machine {
                        s.subpriority = bag.subpriority();
                    }
                    // `AnimateSprites` runs the sprite's callback and then
                    // `AnimateSprite` — the frame walk *and* the affine
                    // runner — in the same frame (src/sprite.c:304-318,
                    // 897-903).
                    if let Some(affine) = s.affine.as_mut() {
                        let squash_bag = match &s.machine {
                            SpriteMachine::PresentBag(bag) => bag.restart_affine,
                            SpriteMachine::TrickBag(bag) => bag.start_squash,
                            _ => false,
                        };
                        if squash_bag {
                                let ops = firered_data::move_anim_gfx::MoveAnimGfx::shared()
                                    .template(&s.template).and_then(|t|t.affine.as_ref())
                                    .and_then(|a|a.variants.get(1)).expect("native bag second affine table").clone();
                                affine.start(ops,1);
                        }
                        if let SpriteMachine::ConstrictBinding {released,restart,..}=&s.machine {
                            if *restart {affine.start(affine.ops.clone(),affine.anim_num);}
                            affine.paused=!*released;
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
                    TaskMachine::BattlerAffine(scaling) => {
                        let id = scaling.slot;
                        self.scaling_oam[id] = Some(battler_affine::Oam::capture(
                            &ctx.battlers[id], ctx.picture_matrix[id], ctx.shakes[id]));
                    }
                    TaskMachine::Extra(extra) => {
                        if let extra_tasks::ExtraTask::ScaleMonAndRestore { slot: id, .. } = **extra {
                            self.scaling_oam[id] = Some(battler_affine::Oam::capture(
                                &ctx.battlers[id], ctx.picture_matrix[id], ctx.shakes[id]));
                        }
                    }
                    _ => {}
                }
            }
            ctx.update_fade();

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
                let alive = t.machine.step(&mut ctx);
                ctx.flush_initial_fade();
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

    pub(in crate::move_anim) fn tick_sound_tasks(&mut self) {
        if self.video_busy() { return; }
        let frame = self.frame;
        let mut due = Vec::new();
        // The sound callbacks all have priority one. Equal-priority tasks
        // run in creation order, including a pan write between two SE starts.
        self.sound_tasks.retain_mut(|task| {
            let task = match task {
                SoundTask::Play(task) => task,
                SoundTask::Pan(slide) => {
                    if frame <= self.sound_paused_through { return true; }
                    let (alive, write) = slide.step();
                    if let Some(pan) = write {
                        self.pan_writes.push((self.sfx_log.len() + due.len(), pan));
                    }
                    return alive;
                }
            };
            if task.done() {
                return false;
            }
            if task.ticks_to_play > 0 {
                task.ticks_to_play -= 1;
            } else {
                due.push(SfxEvent { frame, song: task.song, pan: task.pan });
                task.remaining -= 1;
                task.ticks_to_play = task.wait;
            }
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
                        ticks_to_play: wait, wait, remaining, song, pan,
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
            "setbldcnt"
            | "splitbgprio"
            | "splitbgprio_all"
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
                    && (cmd.arg(1) as u16) == 0xFFFF
                {
                    for s in &mut self.sprites {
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
                self.clear_mon_bg_runs = CLEAR_MON_BG_RUNS;
                self.clear_mon_bg = self.mon_bg_task.contains(&true).then_some(self.frame);
                self.pc += 1;
            }
            "clearmonbg_static" => {
                self.fx(FxKind::ClearMonBg(cmd.arg(0)));
                self.mon_bg_hidden=[false;4]; self.mon_bg_copies=[None,None];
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
                self.bg_fade = Some(BgFade {
                    start: t,
                    out_done: t + 19,
                    in_done: t + 38,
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
            "createsoundtask" => {
                // Modelled as a 1-frame task emitting nothing (no audio).
                self.sound_tasks.push(SoundTask::Play(TimedSound {
                    ticks_to_play: 0,
                    wait: 0,
                    remaining: 0,
                    song: 0,
                    pan: 0,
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
            "gSafariBaitSpriteTemplate" | "gSafariRockTemplate" | "gBatonPassPokeballSpriteTemplate" => Some(ANIM_ATTACKER),
            "gAngerMarkSpriteTemplate" => Some(if argv.first() == Some(&0) {ANIM_ATTACKER} else {ANIM_TARGET}),
            "gThunderboltOrbSpriteTemplate" | "gCuttingSliceSpriteTemplate" => Some(ANIM_TARGET),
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
            "gRedXSpriteTemplate" | "gElectricPuffSpriteTemplate" => Some(if argv.first() == Some(&0) {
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
            "gSpinningBoneSpriteTemplate" => Some(ANIM_TARGET),
            // The two callbacks below always place their sprite on the
            // *attacker* whatever side the script named: `AnimVoltTackleOrbSlide`
            // (`GetBattlerSpriteCoord(gBattleAnimAttacker, …)`) and
            // `AnimSludgeProjectile` (`InitSpritePosToAnimAttacker`).
            "gVoltTackleOrbSlideSpriteTemplate" | "gSludgeProjectileSpriteTemplate" | "gGreenStarSpriteTemplate"
            | "gPresentSpriteTemplate" | "gWeakFrustrationAngerMarkSpriteTemplate"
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
        // The init callbacks that re-place their sprite leave the argv behind:
        // `sprite->x` is what both the flight and the renderer start from.
        let (init_x, init_y) = if template == "gSpinningSparkleSpriteTemplate" {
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
            "gYawnCloudSpriteTemplate"
                | "gVoltTackleOrbSlideSpriteTemplate"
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
            .and_then(|t| t.affine.as_ref())
            .and_then(|a| {
                let index = if constrict {argv.get(2).copied().unwrap_or(0).max(0) as usize % a.variants.len().max(1)} else if splat || init_variant {
                    splat_index.min(a.variants.len().saturating_sub(1))
                } else {
                    0
                };
                let ops = a.variants.get(index).or_else(|| a.variants.first())?;
                let mut anim = AffineAnim::new_variant(*ops, index);
                if matches!(template.as_str(), "gGustToTargetSpriteTemplate" | "gWaterGunDropletSpriteTemplate" | "gSpinningBoneSpriteTemplate" |
                            "gBasicHitSplatSpriteTemplate" | "gWaterHitSplatSpriteTemplate" |
                            "gHandleInvertHitSplatSpriteTemplate" |
                            "gSparkElectricityFlashingSpriteTemplate" | "gThunderboltOrbSpriteTemplate" |
                            "gThinRingExpandingSpriteTemplate" | "gThinRingShrinkingSpriteTemplate" |
                            "gAngerMarkSpriteTemplate" | "gRecycleSpriteTemplate" | "gTrickBagSpriteTemplate" |
                            "gPresentSpriteTemplate" | "gVoltTackleOrbSlideSpriteTemplate" |
                            "gAbsorptionOrbSpriteTemplate" | "gLeechLifeNeedleSpriteTemplate" |
                            "gSpitUpOrbSpriteTemplate" | "gFlashingHitSplatSpriteTemplate" |
                            "gSharpTeethSpriteTemplate" | "gClampJawSpriteTemplate") {
                    // CreateSpriteAndAnimate and the creation frame's AnimateSprites.
                    anim.tick();
                    if !self.native_frame_open { anim.tick(); }
                } else if constrict {anim.paused=true;anim.tick();}
                else if splat || matches!(template.as_str(), "gConversion2SpriteTemplate" | "gLetterZSpriteTemplate") {anim.tick();}
                Some(anim)
            });
        let green_group=if let SpriteMachine::GreenStar {group,init,..}=&machine {Some((group.clone(),*init))}else {None};
        let oam_priority = if template == "gSparkElectricitySpriteTemplate"
            && argv.get(6).is_some_and(|flags| flags & 1 != 0) {
            // Unused battle picture BGs start at priority zero. A monbg copy
            // sets its BG to priority two before the sprite asks for BG + 1.
            let id = self.battler_slot_of(anchor_override.unwrap_or(side));
            let bg2 = |slot: usize| matches!(slot, 0 | 3);
            if self.mon_bg_copies.iter().flatten().any(|copy| bg2(copy.id) == bg2(id)) { 3 } else { 1 }
        } else { ANIM_OAM_PRIORITY };
        let subpriority = match &machine { SpriteMachine::TrickBag(bag) => bag.subpriority(), _ => subpriority };
        self.sprites.push(AnimSprite {
            template,
            kind,
            side,
            x: init_x,
            y: init_y,
            anchor_override,
            tag: self.cur_tag,
            variant: self.last_sprite_variant,
            flip: self.last_sprite_flip,
            subpriority,
            oam_priority,
            oam_order: usize::MAX, gust_palette_rotation: 0,
            age: 0,
            machine,
            default_lifetime,
            affine,
            counted: true,
        });
        if let Some((group,init))=green_group {
            // AnimGreenStar calls CreateSprite twice (not AndAnimate),
            // StartSpriteAnim(1/2), then replaces both callbacks. Their
            // initializer must never draw another Random or create children.
            let parent=self.sprites.last().unwrap().clone();
            for part in 1..=2 {
                let mut child=parent.clone();child.variant=part;child.subpriority=(subpriority+1)&0xff;
                child.counted=false;child.machine=SpriteMachine::GreenStar {group:group.clone(),part,init};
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
                gust_palette_rotation: 0,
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
