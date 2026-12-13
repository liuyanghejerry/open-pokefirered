use super::*;

impl<'a> MoveAnim<'a> {
    pub(in crate::move_anim) fn cmd_createvisualtask(&mut self, cmd: &AnimCmd) {
        self.current_task_priority=cmd.arg(1) as u8;
        let name = cmd.args()[0].sym().unwrap_or("").to_string();
        let argv: Vec<i32> = cmd.args()[2..].iter().map(|o| o.num()).collect();
        // Only supplied arguments replace the previous command's slots.
        // The pattern selector can be inherited from an earlier fade.
        for (dst, src) in self.args.iter_mut().zip(&argv) { *dst = i32::from(*src as i16); }
        let arg = |i: usize| argv.get(i).copied().unwrap_or(0);
        if self.castform_task(&name,arg(0)) {return;}
        if self.dispatch_extra_task(&name, &argv) { return; }
        if matches!(name.as_str(), "AnimTask_SafariOrGhost_DecideAnimSides" | "AnimTask_LoadBaitGfx" | "AnimTask_FreeBaitGfx" | "AnimTask_SafariGetReaction") {
            match name.as_str() {
                "AnimTask_SafariOrGhost_DecideAnimSides" => {
                    if let Some((actor, target)) = match arg(0) as i16 {0 => Some((0,1)), 1 => Some((1,0)), _ => None} {
                        self.attacker_is_player = actor == 0;
                        self.target_is_player = target == 0;
                        if let Some(participants) = self.double_participants.as_mut() {participants.0 = actor; participants.1 = target;}
                    }
                }
                "AnimTask_LoadBaitGfx" => {
                    let state = self.safari.get_or_insert_with(|| Box::new(safari::State::new(0)));
                    state.bait_loaded = true; state.bait_loads += 1;
                    self.cur_tag = 10269;
                }
                "AnimTask_FreeBaitGfx" => {
                    let state = self.safari.get_or_insert_with(|| Box::new(safari::State::new(0)));
                    state.bait_loaded = false; state.bait_frees += 1;
                }
                _ => {self.args[7] = i32::from(self.safari.as_ref().map_or(0, |state| state.reaction));}
            }
            self.spawn_log.push(SpawnRecord {kind:"task",name,default_lifetime:false});
            self.pc += 1; return;
        }
        if self.trainer_ball.is_some() {
            match name.as_str() {
                "AnimTask_LoadBallGfx" | "AnimTask_FreeBallGfx" | "AnimTask_IsBallBlockedByTrainerOrDodged" => {
                    let ball = self.trainer_ball.as_mut().unwrap();
                    match name.as_str() {
                        "AnimTask_LoadBallGfx" => {ball.loaded = true; ball.loads += 1;},
                        "AnimTask_FreeBallGfx" => {ball.loaded = false; ball.frees += 1;},
                        _ => {self.args[7] = -1;},
                    }
                    self.spawn_log.push(SpawnRecord {kind:"task",name,default_lifetime:false});
                    self.pc += 1; return;
                }
                "AnimTask_ThrowBall" => {
                    let target = self.anchor(ANIM_TARGET);
                    let coordinates = [target.coord_x() as u8, target.coord_y() as u8];
                    let ball = self.trainer_ball.as_mut().unwrap();
                    assert!(ball.loaded, "ball sprite requires its real graphics owner");
                    ball.sprite = Some(ball_throw::Sprite::new(coordinates));
                    self.push_task(&name, (TaskMachine::TrainerBallWait, 0), false);
                    self.pc += 1; return;
                }
                _ => {},
            }
        }
        if name == "AnimTask_Conversion2AlphaBlend" {
            let mut alpha = conversion2::Alpha::default();
            if let Some((eva,evb)) = alpha.step() {
                self.blend_eva = Some(eva); self.blend_evb = Some(evb);
            }
            // Cmd_createvisualtask invokes the callback now; CB2 RunTasks
            // performs its next call, with the real priority and visual count.
            self.push_task(&name, (TaskMachine::Conversion2Alpha(alpha), 0), false);
            self.pc += 1; return;
        }
        if name == "SoundTask_PlaySE1WithPanning" || name == "SoundTask_PlaySE2WithPanning" {
            // Both helpers start the song on its table player, pan the named
            // SE player, and immediately call DestroyAnimVisualTask.
            let song = arg(0) as u16;
            self.play_se(i32::from(song), self.frame);
            let channel = if name == "SoundTask_PlaySE1WithPanning" { 1 } else { 2 };
            let pan = if firered_data::sfx::se_for(song).is_some_and(|se| se.player == channel) {
                self.adjust_pan(i32::from(arg(1) as i8))
            } else { 0 };
            self.sfx_log.push(SfxEvent { frame: self.frame, song: i32::from(song), pan });
            self.spawn_log.push(SpawnRecord { kind: "task", name, default_lifetime: false });
            self.pc += 1;
            return;
        }
        if name == "AnimTask_GetReturnPowerLevel" || name == "AnimTask_GetFrustrationPowerLevel" {
            let value = self.friendship[self.attacker_slot()];
            self.args[ARG_RET_ID] = if name == "AnimTask_GetReturnPowerLevel" {
                match value { 0..=60 => 0, 61..=91 => 1, 92..=200 => 2, 201..=255 => 3 }
            } else {
                match value { 0..=30 => 0, 31..=100 => 1, 101..=200 => 2, 201..=255 => 3 }
            };
            self.spawn_log.push(SpawnRecord { kind: "task", name, default_lifetime: false });
            self.pc += 1;
            return;
        }
        if name == "AnimTask_AttackerPunchWithTrace" {
            let trace = mon_trace::MonTrace::punch(self.attacker_slot(), arg(0), arg(1));
            self.push_task(&name, (TaskMachine::MonTrace(trace), 0), false);
            self.pc += 1;
            return;
        }
        if name == "AnimTask_TraceMonBlended" {
            let actor = self.shake_slot(ShakeKind::Mon, arg(0)).filter(|&id| self.battler_visible[id]);
            let trace = mon_trace::MonTrace::new(arg(0), actor, arg(1), arg(2), arg(3));
            self.push_task(&name, (TaskMachine::MonTrace(trace), 0), false);
            self.pc += 1;
            return;
        }
        if name=="AnimTask_Minimize" {
            let actor=self.attacker_slot();let delta=self.picture_y_delta(actor,false);
            let mut view=MinimizeAnimation {actor,matrix:256,clones:Vec::new(),phase:0,counter:0,cycles:0,born:0,height:64-delta*2,base_subpriority:[30,40,20,50][actor]};
            // Ordinary move controller (CB1) creates it before CB2 RunTasks.
            if !self.native_frame_open { view.step(&mut self.battlers[actor]); }
            self.minimize=Some(view);
            self.push_task(&name,(TaskMachine::Minimize,0),false);self.pc+=1;return;
        }
        if name=="AnimTask_StatsChange" {
            let arg=self.battle_animation_arg;
            let (down,sharp,stat)=match arg {
                55..=58=>(matches!(arg,57|58),matches!(arg,56|58),255),
                15..=21|22..=28|39..=45|46..=52=>{
                    let (down,sharp,start)=if arg>=46 {(true,true,46)} else if arg>=39 {(false,true,39)} else if arg>=22 {(true,false,22)} else {(false,false,15)};
                    let stat=match arg-start {0=>0,1=>1,2=>3,3=>5,4=>6,5=>2,_=>4};(down,sharp,stat)
                }
                _=>{self.pc+=1;return;},
            };
            self.args[0]=i32::from(down);self.args[1]=stat as i32;self.args[2]=0;self.args[3]=0;self.args[4]=i32::from(sharp);
            let actor=self.attacker_slot();let partner=actor^2;
            let higher_partner=(self.double_participants.is_some() && matches!(actor,0|3) && self.battler_visible[partner]).then_some(partner);
            self.stat_change=Some(StatChangeMask {actor,higher_partner,down,stat,sharp,enabled:false,scroll:[0,0],alpha:0});
            // General scripts run in priority-10 Task_ClearBitWhenBattleTableAnimDone.
            // The new priority-5 task was inserted before that task, so Step1
            // first runs on the following frame (after immediate Init).
            self.push_task(&name,(TaskMachine::StatsChange {phase:1,counter:0,held:0},0),false);
            self.pc+=1;return;
        }
        if name=="AnimTask_StartSlidingBg" {
            let reverse=arg(2)!=0 && self.attacker_slot()&1!=0;
            let mut velocity=[arg(0) as i16,arg(1) as i16];
            if reverse {velocity=velocity.map(i16::wrapping_neg);}
            for i in 0..4 {self.args[i]=arg(i);}
            self.args[0]=velocity[0] as i32;self.args[1]=velocity[1] as i32;
            self.bg_small_screen=true;
            // Init creates a normal priority-5 task; both scripts' init
            // priorities (2/5) insert its first callback later in RunTasks.
            let mut accumulator=[0i16;2];
            for axis in 0..2 {accumulator[axis]=velocity[axis]&255;self.bg_scroll[axis]=self.bg_scroll[axis].wrapping_add(velocity[axis]>>8);}
            if self.args[7] as i16==arg(3) as i16 {self.bg_scroll=[0;2];self.bg_small_screen=false;}
            else {
                self.current_task_priority=5;
                self.push_task(&name,(TaskMachine::SlidingBg {velocity,accumulator,stop:arg(3) as i16},0),false);
                self.visual_tasks.last_mut().unwrap().counted=false;
            }
            self.pc+=1;return;
        }
        if name=="AnimTask_SetPsychicBackground" || name=="AnimTask_FadeScreenToWhite" {
            // Init removes the visual count, but the normal priority task
            // survives. Native Main still runs its birth-frame CB2 below.
            if (self.args[7] as u16)!=0xFFFF {
                let counter = u8::from(!self.native_frame_open);
                self.push_task(&name,(TaskMachine::PsychicPalette {counter,rotate_base:name=="AnimTask_FadeScreenToWhite"},0),false);
                self.visual_tasks.last_mut().unwrap().counted=false;
            }
            self.pc+=1;return;
        }
        if name == "AnimTask_RolePlaySilhouette" {
            let id = self.attacker_slot();
            let species = self.species_at(self.battler_slot_of(ANIM_TARGET)).to_string();
            let back = id & 1 == 0;
            let (coords, _) = firered_data::battle_bg::mon_coords(&species);
            self.role_play = Some(RolePlaySilhouette { species, back,
                x: self.battlers[id].coord_x() + if back { -20 } else { 20 },
                y: self.battlers[id].coord_y() + if back {coords.back_y as i32} else {coords.front_y as i32},
                priority: if self.mon_bg_copies.iter().flatten().any(|copy|copy.id==id) || id == 0 || id == 3 {2} else {1}, alpha: 0,
                x_scale: 256, y_scale: 256, double_size: false, white_only: true });
            self.blend_eva = Some(0); self.blend_evb = Some(16);
            let counter = u16::from(self.main_move_controller && !self.native_frame_open);
            self.push_task(&name,(TaskMachine::RolePlay {phase:0,counter,distortions:0},0),false);
            self.pc += 1; return;
        }
        if name == "AnimTask_SkillSwap" {
            let role = if arg(0) == 1 { ANIM_TARGET } else { ANIM_ATTACKER };
            let destination = if role == ANIM_TARGET { ANIM_ATTACKER } else { ANIM_TARGET };
            let edge = |side| {
                let (width, height) = self.mon_pic_size_side(side);
                let anchor = self.anchor(side);
                let y = self.pic_offset_y_side(side);
                if role == ANIM_TARGET { (anchor.coord_x()-width/2+8, y-height/2+8) }
                else { (anchor.coord_x()+width/2-8, y+height/2-8) }
            };
            let origin = (self.anchor(role).coord_x(), self.pic_offset_y_side(role));
            let start = edge(role);
            let dest = edge(destination);
            let amplitude = if role == ANIM_TARGET { -10 } else { 10 };
            let (counter, emitted, life) = if self.main_move_controller && !self.native_frame_open {
                let template = "sSkillSwapOrbSpriteTemplate";
                let affine = firered_data::move_anim_gfx::MoveAnimGfx::shared()
                    .template(template).and_then(|t| t.affine.as_ref())
                    .and_then(|table| table.variants.first())
                    // This is a RunTasks child. Its first AnimateSprites
                    // pass is on the following frame, like the later orbs.
                    .map(|ops| AffineAnim::new_variant(*ops, 0));
                self.sprites.push(AnimSprite {
                    template: template.into(), kind: SpriteKind::Particle, side: role,
                    x: (start.0 - origin.0) as i16, y: (start.1 - origin.1) as i16,
                    anchor_override: None, tag: 0, variant: 0, flip: (false, false),
                    subpriority: 0, oam_priority: ANIM_OAM_PRIORITY, oam_order: usize::MAX, sprite_palette_rotation: 0, age: 0,
                    machine: SpriteMachine::SkillSwapOrb(ArcFlight {
                        flight: LinearFlight::new(16, start, dest),
                        amplitude, angle_step: 0x8000 / 16, angle: 0,
                    }),
                    default_lifetime: false, affine, counted: false,
                });
                (0, 1, 95)
            } else {
                (6, 0, 96)
            };
            self.push_task(&name, (TaskMachine::SkillSwap { counter, emitted, tail: false,
                role, start, dest, origin, amplitude }, life), false);
            self.pc += 1;
            return;
        }
        if name=="AnimTask_MonToSubstitute" {
            // Init takes the first callback. RunTasks already applies one
            // scale step on the same frame, after BuildOamBuffer.
            let id = self.attacker_slot();
            let mut task = TaskMachine::MonToSubstitute {
                phase: 1, count: 0, xscale: 256, yscale: 256, velocity: 0,
            };
            if self.main_move_controller && !self.native_frame_open {
                self.scaling_oam[id] = Some(battler_affine::Oam::capture(
                    &self.battlers[id], self.picture_matrix[id], self.shakes[id]));
                if let TaskMachine::MonToSubstitute { count, xscale, yscale, .. } = &mut task {
                    self.picture_matrix[id] = Some(task_machines::substitute_scale(count, xscale, yscale));
                }
            }
            self.push_task(&name, (task, 0), false);
            self.pc+=1;return;
        }
        if name=="AnimTask_SubstituteFadeToInvisible" {
            self.push_task(&name,(TaskMachine::SubstituteFade {state:0,counter:0,amount:0},0),false);
            self.pc+=1;return;
        }
        if name=="AnimTask_SwapMonSpriteToFromSubstitute" {
            self.push_task(&name,(TaskMachine::SubstituteSwap {state:0,load_mon:arg(0)!=0,player:self.attacker_is_player},0),false);
            self.pc+=1;return;
        }
        // ── the animations' own cries (M554, src/battle_anim_sound_tasks.c) ──
        let cry = |this: &mut Self, mode: firered_data::cries::CryMode, side: i32| {
            let cue = CryCue { frame: this.frame, mode, side };
            this.cry_log.push(cue);
        };
        if name == "SoundTask_PlayCryHighPitch" {
            // `SongTask_PlayCryHighPitch` for the move's target battler
            // (src/battle_anim_sound_tasks.c:126-156; the high-pitched mode
            // is Howl's).
            cry(self, firered_data::cries::CryMode::HighPitch, arg(0));
            // The cry plays asynchronously. Its initializer retires now.
            self.pc += 1;
            return;
        }
        if name == "SoundTask_PlayDoubleCry" {
            // `SoundTask_PlayDoubleCry`: mode 1 now, mode 2 once the first
            // cry is done (Roar / Growl, src/battle_anim_sound_tasks.c:158-230).
            let growl = arg(1) == DOUBLE_CRY_GROWL; // 255 = growl, 2 = roar
            let side = arg(0);
            let first = if growl { firered_data::cries::CryMode::Growl1 } else { firered_data::cries::CryMode::Roar1 };
            cry(self, first, side);
            let length = self.cry_link_length(side, first).unwrap_or(CRY_HOLD_FRAMES);
            let second = CryCue {
                frame: self.frame + length,
                mode: if growl { firered_data::cries::CryMode::Growl2 } else { firered_data::cries::CryMode::Roar2 },
                side,
            };
            self.pending_cries.push((second.frame, second));
            let total = length + u32::from(self.native_frame_open);
            let task = (TaskMachine::Fixed { total, age: 0 }, total);
            self.push_task(&name, task, false);
            self.pc += 1;
            return;
        }
        if name == "SoundTask_PlayCryWithEcho" {
            // `SoundTask_PlayCryWithEcho` (Hyper Voice): the reversed-sample
            // echo, then its tail once the first cry is done
            // (src/battle_anim_sound_tasks.c:240-300).
            let first = firered_data::cries::CryMode::EchoStart;
            cry(self, first, 0);
            let length = self.cry_link_length(0, first).unwrap_or(CRY_HOLD_FRAMES);
            let second = CryCue {
                frame: self.frame + length,
                mode: firered_data::cries::CryMode::EchoEnd,
                side: 0,
            };
            self.pending_cries.push((second.frame, second));
            let total = length + u32::from(self.native_frame_open);
            let task = (TaskMachine::Fixed { total, age: 0 }, total);
            self.push_task(&name, task, false);
            self.pc += 1;
            return;
        }
        if name == "SoundTask_WaitForCry" {
            // WaitForCry polls the primary m4a link after two delay callbacks.
            // Count only the portion of the cry still playing at this point.
            let spilled = !self.cry_log.is_empty() || !self.pending_cries.is_empty();
            let remaining = self.cry_log.last().and_then(|cue| {
                self.cry_link_length(cue.side, cue.mode)
                    .map(|n| (cue.frame + n).saturating_sub(self.frame))
            });
            let total = remaining.map_or(if spilled { CRY_HOLD_FRAMES } else { 2 },
                |n| n.max(3) + u32::from(self.native_frame_open));
            let task = (TaskMachine::Fixed { total, age: 0 }, total);
            self.push_task(&name, task, false);
            self.pc += 1;
            return;
        }

        self.last_task_default = false;
        let task = if name == "AnimTask_Splash" {
            // `AnimTask_Splash` (see `SplashMon`): `argv` is
            // `[animBattler, hops]`.  A zero hop count destroys the task inside
            // its own init.  The body's first call is the creation frame's
            // `RunTasks` pass — the same "init + the frame's task pass" pair
            // the shake tasks get, only here the init does not call it itself —
            // so the port runs that one call here and the pushed task carries
            // the rest of the hop's 38-frame cycle.
            if arg(1) == 0 {
                self.pc += 1;
                return;
            }
            let slot = self.shake_slot(ShakeKind::Mon, arg(0));
            let height = slot.map_or(64, |id| 64 - 2 * self.picture_y_delta(id, false));
            let mut splash = SplashMon::new(slot, arg(1), height);
            let lifetime = splash.lifetime();
            if let Some(id) = slot {
                self.picture_matrix[id] = Some((256, 0, 0, 256));
                self.scaling_oam[id] = Some(battler_affine::Oam::capture(
                    &self.battlers[id], self.picture_matrix[id], self.shakes[id]));
            }
            if !self.native_frame_open {
                splash.step(&mut self.shakes, &mut self.battlers, &mut self.picture_matrix);
            }
            (TaskMachine::Splash(splash), lifetime)
        } else if name == "AnimTask_SmokescreenImpact" {
            // Four independent quadrants are spawned before AnimateSprites.
            // None holds the visual count while the smoke spreads.
            for i in 0..4 {
                let x = if i & 1 == 0 { -8 } else { 8 };
                let y = if i & 2 == 0 { -8 } else { 8 };
                let mut puff = AnimSprite::task_child(
                    "sSmokescreenImpactSpriteTemplate", 55019, ANIM_TARGET, (x, y), 2,
                    SpriteMachine::Fixed { total: 12 + u32::from(self.native_frame_open), age: 0 },
                );
                puff.flip = (x > 0, y > 0);
                self.sprites.push(puff);
            }
            self.pc += 1;
            return;
        } else if name == "AnimTask_AnimateGustTornadoPalette" || name == "AnimTask_RotateAuroraRingColors" {
            let (delay, remaining) = if name == "AnimTask_RotateAuroraRingColors" {
                (2, arg(0) as u16)
            } else {
                (arg(0) as u16, arg(1) as u16)
            };
            let mut cycle = battle_palette::PaletteCycle { delay, counter: 0, remaining };
            if self.main_move_controller && !self.native_frame_open && !cycle.step(&mut self.sprite_palette_rotation) {
                self.pc += 1;
                return;
            }
            (TaskMachine::SpritePaletteCycle(cycle), u32::from(remaining))
        } else if name == "AnimTask_HorizontalShake" {
            // AnimTask_HorizontalShake (battle_anim_ground.c:555-640): the
            // target is args[0] — 5 the terrain, 4 every visible battler, 0-3
            // one battler — and the amplitude is args[1] + 3 pixels, or
            // `gAnimMovePower / 10 + 3` when the script passes 0.  A single
            // battler whose sprite `GetAnimBattlerSpriteId` cannot find (the
            // partner ids 2/3, with no partner in a single battle) destroys
            // the task on the spot, so nothing is pushed at all.
            let kind = match arg(0) {
                5 => Some(HShakeKind::Terrain),
                4 => Some(HShakeKind::Battlers { all: true, side: ANIM_TARGET }),
                0 | 1 => Some(HShakeKind::Battlers { all: false, side: arg(0) }),
                _ => None,
            };
            let Some(kind) = kind else {
                self.pc += 1;
                return;
            };
            let amplitude = if arg(1) != 0 {
                arg(1) + 3
            } else {
                (self.move_power as i32 / 10) + 3
            };
            let mut shake = HorizontalShake::new(kind, self.cpu_terrain_x(), amplitude, arg(2));
            let lifetime = shake.lifetime();
            // A Main script creates the task in CB1. In a combined tick the
            // first CB2 RunTasks pass is the creation frame's ++tDelay.
            if self.main_move_controller && !self.native_frame_open { shake.delay = 1; }
            (TaskMachine::HorizontalShake(shake), lifetime)
        } else if name == "AnimTask_ShakeBattleTerrain" {
            // `AnimTask_ShakeBattleTerrain` (see `ShakeBattleTerrain`):
            // `argv` is `[xOffset, yOffset, numShakes, shakeDelay]`.  Its init
            // ends with its own `gTasks[taskId].func(taskId)` call, and the
            // frame's own task pass runs the task once more — the shake
            // family's pair, so the creation frame is where the first toggle
            // lands (`AnimTask_HorizontalShake`'s init has no such call, which
            // is why its own arm does not step here).
            // These RunTasks writes are uploaded by the following VBlank.
            self.uploaded_shake_bg3.get_or_insert(0);
            self.uploaded_shake_bg3_y.get_or_insert(0);
            let mut terrain = ShakeBattleTerrain::new(&argv);
            let lifetime = terrain.lifetime();
            let alive = terrain.step();
            if !alive {
                self.pc += 1;
                return;
            }
            (TaskMachine::ShakeBattleTerrain(terrain), lifetime)
        } else if name == "AnimTask_RotateMonToSideAndRestore"
            || name == "AnimTask_RotateMonSpriteToSide"
        {
            // The two `RotateMon*` inits (see `RotateMonToSide`): `argv` is
            // `[frames, rotation, animBattler, mode]` and the body is shared.
            // Neither init calls it, but the frame's own task pass runs it (the
            // freshly created task is already on `gTasks` when `RunTasks` walks
            // the list), and here that first call is not a no-op — it is the one
            // that writes the opening rotation — so the port runs it here.  What
            // the two keep apart is `data[7]`: `...AndRestore` hard-wires it to
            // 1 (its own mirror of `args[1]` is what its negation rides), the
            // sprite-to-side init takes it from the named battler's side — the
            // same two signs either way, and the switch for the y compensation.
            let side = arg(2);
            let slot = self.shake_slot(ShakeKind::Mon, side);
            let side_is_player = if side == ANIM_ATTACKER {
                self.attacker_is_player
            } else {
                self.target_is_player
            };
            let mut rot = if name == "AnimTask_RotateMonToSideAndRestore" {
                RotateMonToSide::and_restore(&argv, slot, side_is_player)
            } else {
                RotateMonToSide::to_side(&argv, slot, side_is_player)
            };
            let lifetime = rot.lifetime();
            if !self.native_frame_open {
                if let Some(id) = rot.slot {
                    self.queued_rot_oam[id] = Some(self.sprite_rot[id]);
                    if rot.compensate_y
                        && !self.mon_bg_copies.iter().flatten().any(|copy| copy.id == id)
                    {
                        self.queued_task_oam[id] = Some(self.shakes[id]);
                    }
                }
            }
            let alive = self.native_frame_open || rot.step(&mut self.shakes, &mut self.sprite_rot);
            if !alive {
                self.pc += 1;
                return;
            }
            (TaskMachine::RotateMonToSide(rot), lifetime)
        } else if name == "AnimTask_ElectricBolt" {
            let mut bolt = ElectricBolt {
                state: 0, x: argv.first().copied().unwrap_or(0) as i16,
                y: (self.anchor(ANIM_TARGET).coord_y() - self.pic_offset_y_side(ANIM_TARGET) + argv.get(1).copied().unwrap_or(0)) as i16,
                wide: argv.get(2).copied().unwrap_or(0) != 0,
            };
            // In split Main, RunTasks will still execute the new task this CB2.
            if !self.native_frame_open { bolt.step(&mut self.sprites); }
            (TaskMachine::ElectricBolt(bolt), 10)
        } else if name.starts_with("AnimTask_ShakeMon") {
            // The three shake tasks (see `ShakeKind`): the name picks the
            // wave, `argv` is the script's own operand list starting at the
            // anim battler — `[side, amp_x, amp_y, repeats, delay]`.
            let kind = if name == "AnimTask_ShakeMonInPlace" {
                ShakeKind::InPlace
            } else if name == "AnimTask_ShakeMon2" {
                ShakeKind::Mon2
            } else {
                ShakeKind::Mon
            };
            let slot = self.shake_slot(kind, arg(0));
            let mut a = [0i32; 8];
            for (i, v) in argv.iter().take(8).enumerate() {
                a[i] = *v;
            }
            // Both absolute shake initializers overwrite gSprites[id].x2/y2,
            // including the foot offset left by an active scaling task.
            if let Some(id) = slot.filter(|_| !matches!(kind, ShakeKind::InPlace)) {
                self.battlers[id].x2 = 0;
                // In the combined tick, the affine task has already applied
                // the later RunTasks write to y2. Preserve that grounded offset.
                let scale_writes_y = !self.native_frame_open && self.visual_tasks.iter().any(|task|
                    matches!(&task.machine, TaskMachine::BattlerAffine(scale) if scale.slot == id));
                if !scale_writes_y { self.battlers[id].y2 = 0; }
            }
            let before_shake = slot.map(|id| self.shakes[id]);
            let mut shake = ShakeMon::new(kind, slot, &a, &mut self.shakes);
            // `ShakeMon::new` ran the init and its own `func(taskId)` call;
            // the frame's `RunTasks` pass then runs the task once more (the
            // battle's own callback goes first in `AgbMain`'s loop), so on the
            // creation frame the body runs *twice*.  M1017's probe read that
            // off the ROM: the half wave's opening +amp is already gone by the
            // end of the frame it was written in.  A task the first call
            // destroyed (`repeats` 1, ShakeMonInPlace's ending half step, a
            // side with no sprite) is never pushed — the init's write is all
            // it ever does, and for the two absolute kinds that write is
            // already back to 0.
            // The visible OBJ uses what BuildOamBuffer saw between the init
            // and RunTasks. A battler copied onto BG follows the later write.
            // A later scale task can re-enable the OBJ while the BG copy
            // remains active. They still sample different shake phases.
            if let Some(id) = slot {
                if self.native_frame_open {
                    self.queued_task_oam[id].get_or_insert(before_shake.unwrap());
                } else {
                    self.queued_task_oam[id] = Some(self.shakes[id]);
                    // Any older shake task on this slot runs in CB2 between
                    // the new task's CB1 init and its first CB2 step (Beat Up
                    // release overlap and ReturnStrong live flip overlap).
                    if !matches!(kind, ShakeKind::InPlace) {
                        for prior in std::mem::take(&mut self.shake_cb2_steps[id]) {
                            prior.apply(&mut self.shakes[id]);
                        }
                    }
                }
            }
            let alive = !shake.dead && (self.native_frame_open || shake.step(&mut self.shakes));
            self.fx_log.push(FxEvent {
                frame: self.frame,
                kind: FxKind::ShakeMon {
                    side: shake.slot.map(|s| s as u8).unwrap_or(u8::MAX),
                    amp_x: shake.amp_x as i16,
                    amp_y: shake.amp_y as i16,
                    on: alive,
                },
            });
            if !alive {
                self.pc += 1;
                return;
            }
            let lifetime = 2 + shake.data1.max(0) as u32 * (shake.data2.max(0) as u32 + 1);
            (TaskMachine::Shake(shake), lifetime)
        } else if name.starts_with("AnimTask_BlendColorCycle") {
            // Init ran Begin(0→target) and set tRestoreBlend; the loop
            // begins the remaining cycles, the last one targeting 0.
            // `BlendColorCycle` unpacks args[0] itself and hands
            // args[1]/args[3]/args[4]/args[5] over as the fade's own
            // (battle_anim_normal.c:434-445).
            let cycles = arg(2).max(0) as u32;
            let attacker = self.battler_slot_of(ANIM_ATTACKER);
            let target = self.battler_slot_of(ANIM_TARGET);
            let by_tag = name == "AnimTask_BlendColorCycleByTag";
            if by_tag {
                begin_tag_fade_range(&mut self.palette_fade, arg(0), arg(1), 0, arg(4), arg(5));
            } else {
                begin_script_fade(&mut self.palette_fade, arg(0), arg(1), 0, arg(4), arg(5),
                    attacker, target, self.double_participants.is_some());
            }
            (
                TaskMachine::ColorCycle {
                    by_tag,
                    cycles_left: cycles.saturating_sub(1),
                    restore: true,
                    initial: arg(3),
                    target: arg(4),
                    delay: arg(1),
                    selector: arg(0),
                    color: arg(5),
                },
                0,
            )
        } else if matches!(name.as_str(), "AnimTask_BlendBattleAnimPal" |
            "AnimTask_BlendBattleAnimPalExclude" | "AnimTask_BlendParticle")
        {
            let tag = (name == "AnimTask_BlendParticle").then_some(arg(0));
            let mask = if tag.is_some() {
                0
            } else if name == "AnimTask_BlendBattleAnimPalExclude" {
                let attacker = self.attacker_slot();
                let target = self.battler_slot_of(ANIM_TARGET);
                let mut mask = if arg(0) == 6 { 0 } else { 0xE };
                for id in 0..4 {
                    let skip = match arg(0) {
                        0 => id == attacker,
                        1 => id == target,
                        2 => id == attacker || id == target,
                        3 => id & 1 == target & 1,
                        4 => id & 1 == attacker & 1,
                        _ => false,
                    };
                    if !skip && self.visible_anim_battler(id) { mask |= 1 << (16 + id); }
                }
                mask
            } else {
                let mut mask = self.selected_palette_mask(arg(0));
                for (bit,id) in [(7,0),(8,2),(9,1),(10,3)] {
                    if self.visible_anim_battler(id) && arg(0)&(1<<bit)!=0 {mask|=1<<(16+id);}
                }
                mask
            };
            let mut task = battle_palette::BattlePaletteTask {
                mask, tag, delay: arg(1) as u16, counter: 0, amount: arg(2) as i16,
                target: arg(3) as i16, color: rgb555_target(arg(4)),
            };
            // StartBlendAnimSpriteColor calls Step2 immediately. The CB2
            // pass visits surviving tasks in priority and insertion order.
            if !task.step(&mut self.bg_palette_blend, &mut self.mon_palette_blend,
                          &self.raw_bg_base, &mut self.raw_bg_faded, &mut self.tag_palette) {
                self.pc += 1;
                return;
            }
            (TaskMachine::BattlePal(task),0)
        } else if name == "AnimTask_SetAllNonAttackersInvisiblity" {
            let actor = self.attacker_slot();
            for id in 0..4 {
                if id != actor && self.battler_visible[id] {
                    self.hidden[id] = arg(0) != 0;
                }
            }
            self.pc += 1;
            return;
        } else if matches!(name.as_str(), "AnimTask_MetallicShine" | "AnimTask_DrawFallingWhiteLinesOnAttacker" | "AnimTask_StatusClearedEffect" | "AnimTask_CreateSurfWave") {
            if !matches!(self.video_work, Some(VideoWork::LoadWindow { .. })) {
                // Cmd_createvisualtask increments its count only after the
                // initializer finishes decompressing and uploading BG1.
                self.sound_paused_through = self.frame + 2;
                self.video_work = Some(VideoWork::LoadWindow { resume: self.frame + 2 });
                return;
            }
            self.video_work = None;
            let actor = self.attacker_slot();
            if name == "AnimTask_CreateSurfWave" {
                self.video_work = Some(VideoWork::FinishBgLoad { frame: self.frame });
                self.surf = Some(SurfWave { opponent: actor & 1 != 0, muddy: arg(0) != 0, age: 0 });
                (TaskMachine::SurfWave, 139)
            } else if name == "AnimTask_StatusClearedEffect" {
                let partner = actor ^ 2;
                self.cure = Some(CureBubbles {
                    actor, party: arg(0) != 0,
                    partner: (arg(0) != 0 && self.double_participants.is_some()
                        && self.battler_visible[partner]).then_some(partner),
                    age: u8::from(self.main_move_controller && !self.native_frame_open),
                });
                (TaskMachine::CureBubbles, 90)
            } else {
                let partner = actor ^ 2;
                let higher_partner = (self.double_participants.is_some() && matches!(actor, 0 | 3)
                    && self.battler_visible[partner]).then_some(partner);
                let falling = name == "AnimTask_DrawFallingWhiteLinesOnAttacker";
                if !falling {
                    self.gray[actor] = arg(1) == 0;
                    self.mon_palette_blend[actor] = (arg(1) != 0).then(|| (11, rgb555_target(arg(2))));
                }
                let origin_x = if falling { 32 } else { 96 };
                self.metal = Some(MetallicShine {
                    actor, higher_partner, falling, restore: !falling && arg(0) == 0,
                    age: u8::from(self.main_move_controller && !self.native_frame_open),
                    origin: (origin_x - self.battlers[actor].coord_x(),
                        32 - self.battlers[actor].pic_offset_y_default_of(self.species_at(actor), actor & 1 == 0)),
                });
                (TaskMachine::MetallicShine, if falling { 64 } else { 96 })
            }
        } else if name == "AnimTask_ShakeTargetBasedOnMovePowerOrDmg" {
            let slot = self.battler_slot_of(ANIM_TARGET);
            let raw = if arg(0) == 0 {
                i32::from(self.move_power) / 12
            } else {
                self.move_damage / 12
            };
            let d15 = raw.clamp(1, 16);
            let d14 = d15 / 2;
            let d13 = d14 + (d15 & 1);
            let base_x = self.shakes[slot][0];
            self.push_extra_task(
                &name,
                extra_tasks::ExtraTask::ShakeTargetPowerDmg {
                    slot,
                    timer: 0,
                    delay: arg(1).max(0),
                    left: arg(2).max(1),
                    phase: 0,
                    base_x,
                    shake_x: arg(3) != 0,
                    shake_y: arg(4) != 0,
                    x_pos: d13,
                    x_neg: d14,
                    y_amp: d15,
                },
                false,
            );
            return;
        } else if name == "AnimTask_ShakeTargetInPattern" {
            let slot = self.battler_slot_of(ANIM_TARGET);
            // The initializer changes the live offset before this frame's
            // OAM has been displayed. Keep the old image for that upload.
            let first = if self.native_frame_open {
                self.shakes[slot]
            } else {
                extra_tasks::ExtraTask::pattern_offset(1, self.args[3] != 0, arg(2) == 1, arg(1))
            };
            self.queued_task_oam[slot].get_or_insert(first);
            let task = extra_tasks::ExtraTask::PatternShake {
                slot, tick: 0, total: arg(0) as u16,
                vertical: arg(2) == 1, alternate: self.args[3] != 0,
            };
            self.push_extra_task(&name, task, true);
            return;
        } else if let Some(program) = battler_affine::Program::for_task(&name) {
            let role = if name == "AnimTask_StretchTargetUp" {
                ANIM_TARGET
            } else if matches!(name.as_str(), "AnimTask_UproarDistortion" | "AnimTask_DeepInhale") {
                arg(0)
            } else {
                ANIM_ATTACKER
            };
            let Some(side) = self.anchor_side_of(role) else {
                self.pc += 1;
                return;
            };
            let id = self.battler_slot_of(side);
            if program.shake && self.shakes[id][0] == 0 {
                // A concurrent ShakeMon2 owns the same x2. Its earlier priority
                // can already have flipped the initial sign in a combined tick.
                self.shakes[id][0] = 4;
            }
            let mut task = battler_affine::Scaling::new(id, 64 - 2 * self.picture_y_delta(id, false), program);
            // The first CB1 write can coincide with a shake. This display
            // still uses the OAM built before either initializer ran.
            if self.native_frame_open && self.scaling_oam[id].is_none() {
                self.scaling_oam[id] = Some(battler_affine::Oam::capture(
                    &self.battlers[id], self.picture_matrix[id], self.shakes[id]));
            }
            self.picture_matrix[id] = Some((256, 0, 0, 256));
            if self.main_move_controller && !self.native_frame_open {
                self.scaling_oam[id] = Some(battler_affine::Oam::capture(
                    &self.battlers[id], self.picture_matrix[id], self.shakes[id]));
                task.step(&mut self.battlers[id], &mut self.picture_matrix[id], &mut self.shakes[id]);
            }
            (TaskMachine::BattlerAffine(task), 0)
        } else if name == "AnimTask_WindUpLunge" {
            let id = self.battler_slot_of(arg(0));
            let mut task = WindUpLunge::new(id, [arg(1), arg(2)], arg(3), arg(4), arg(5), arg(6));
            self.queued_shake_oam_x[id] = Some(self.battlers[id].x2);
            self.queued_shake_oam_y[id] = Some(self.battlers[id].y2);
            if !self.native_frame_open && !task.step(&mut self.battlers[id]) {
                self.pc += 1;
                return;
            }
            (TaskMachine::WindUpLunge(task), 0)
        } else if name == "AnimTask_HardwarePaletteFade" {
            // BeginHardwarePaletteFade(args[0..5]) — only delay/y/targetY
            // matter for the task's own lifetime.
            if self.hw_fade.is_none_or(|f| !f.active) {
                let mut fade = HwFade::begin(arg(1), arg(2), arg(3));
                fade.window = self.spotlight_window;
                self.hw_fade = Some(fade);
            }
            (TaskMachine::HardwareFade, 0)
        } else if name == "AnimTask_SlideOffScreen" {
            // battle_anim_mon_movement.c:626-672.  args[0] names the battler
            // (ANIM_ATK_PARTNER / ANIM_DEF_PARTNER need a visible partner —
            // a single battle has none — and anything else is invalid; both
            // destroy the task inside the init, so nothing queues).
            // data[1] = (target is not the player) ? args[1] : -args[1].
            match self.anchor_side_of(arg(0)) {
                Some(side) => {
                    let speed = if self.target_is_player { -arg(1) } else { arg(1) };
                    let id = self.battler_slot_of(side);
                    self.queued_shake_oam_x[id] = Some(self.battlers[id].x2);
                    if !self.native_frame_open && !slide_off_screen(&mut self.battlers[id], speed) {
                        self.pc += 1;
                        return;
                    }
                    (TaskMachine::SlideOffScreen { side, speed }, 0)
                }
                None => {
                    self.pc += 1;
                    return;
                }
            }
        } else if name == "AnimTask_VoltTackleBolt" {
            // src/battle_anim_electric.c:985-1010 (case 0): the head starts
            // at the attacker's (or by args[0], the target's) anchor edge and
            // runs to the far side of the other one.
            let sign = if self.attacker_is_player { 1 } else { -1 };
            let (a, t) = (
                *self.anchor(ANIM_ATTACKER),
                *self.anchor(ANIM_TARGET),
            );
            let anchor = (a.coord_x(), self.pic_offset_y_side(ANIM_ATTACKER));
            let (mut x3, x4, x5, x6) = match arg(0) {
                0 => (
                    a.coord_x(),
                    sign * 128 + 120,
                    self.pic_offset_y_side(ANIM_ATTACKER),
                    0,
                ),
                4 => (
                    120 - sign * 128,
                    t.coord_x() - sign * 32,
                    self.pic_offset_y_side(ANIM_TARGET),
                    0,
                ),
                n => {
                    let mut p = if n & 1 != 0 { 256 } else { -16 };
                    let mut q = if n & 1 != 0 { -16 } else { 256 };
                    let y = if sign == 1 {
                        80 - n * 10
                    } else {
                        std::mem::swap(&mut p, &mut q);
                        n * 10 + 40
                    };
                    (p, q, y, 0)
                }
            };
            let (sign, mut x6) = if x3 < x4 { (1, x6) } else { (-1, 3) };
            let mut state = 1;
            if self.main_move_controller && !self.native_frame_open {
                let mut spawn_one = |this: &mut Self, x3: &mut i32, x6: &mut i32| -> bool {
                    let x = *x3;
                    this.awaited += 1;
                    let affine = firered_data::move_anim_gfx::MoveAnimGfx::shared()
                        .template("gVoltTackleBoltSpriteTemplate")
                        .and_then(|t| t.affine.as_ref())
                        .and_then(|a| a.variants.first())
                        .map(|ops| {
                            let mut anim = AffineAnim::new_variant(*ops, 0);
                            anim.tick();
                            anim
                        });
                    this.sprites.push(AnimSprite {
                        template: "gVoltTackleBoltSpriteTemplate".to_string(),
                        kind: SpriteKind::Particle,
                        side: ANIM_ATTACKER,
                        x: (x - anchor.0) as i16,
                        y: (x5 - anchor.1) as i16,
                        anchor_override: None,
                        tag: 0,
                        variant: 0,
                        flip: (false, false),
                        subpriority: 35,
                        oam_priority: ANIM_OAM_PRIORITY,
                        oam_order: usize::MAX, sprite_palette_rotation: 0,
                        age: 0,
                        machine: SpriteMachine::VoltBolt { left: 13 },
                        default_lifetime: false,
                        affine,
                        counted: false,
                    });
                    *x6 += sign;
                    if *x6 < 0 { *x6 = 3; } else if *x6 > 3 { *x6 = 0; }
                    *x3 += sign * 16;
                    (sign == 1 && *x3 >= x4) || (sign == -1 && *x3 <= x4)
                };
                if spawn_one(self, &mut x3, &mut x6) || spawn_one(self, &mut x3, &mut x6) {
                    state = 2;
                }
            }
            (
                TaskMachine::VoltTackleBolt {
                    state,
                    sign,
                    gate: 0,
                    x3,
                    x4,
                    x5,
                    x6,
                    anchor,
                },
                0,
            )
        } else if name == "AnimTask_EruptionLaunchRocks" {
            let actor = self.attacker_slot();
            let picture_y = self.battlers[actor].coord_y() + self.picture_y_delta(actor, true);
            let height = 64 - 2 * self.picture_y_delta(actor, false);
            self.picture_matrix[actor] = Some((256, 0, 0, 256));
            let launch = eruption::Launch::new(actor, picture_y, self.pic_offset_y_side(ANIM_ATTACKER),
                                               height, !self.native_frame_open);
            (TaskMachine::EruptionLaunchRocks(launch), 0)
        } else if name == "AnimTask_ScaleMonAndRestore" {
            let slot = self.battler_slot_of(arg(3));
            let steps = arg(2).max(1) as i16;
            let obj_mode = arg(4) as u8;
            self.mon_bg_hidden[slot] = false;
            // PrepareBattlerSpriteForRotScale enables affine drawing before
            // BuildOamBuffer, while the first scale delta lands in RunTasks.
            self.picture_matrix[slot] = Some((256, 0, 0, 256));
            if (self.native_frame_open && self.scaling_oam[slot].is_none())
                || (self.main_move_controller && !self.native_frame_open)
            {
                let mut oam = battler_affine::Oam::capture(
                    &self.battlers[slot],
                    self.picture_matrix[slot],
                    self.shakes[slot],
                );
                oam.blend = obj_mode == 1;
                self.scaling_oam[slot] = Some(oam);
            }
            self.picture_alpha[slot] = if obj_mode == 1 { self.blend_eva.unwrap_or(16) } else { 16 };
            self.push_extra_task(
                &name,
                extra_tasks::ExtraTask::ScaleMonAndRestore {
                    slot,
                    dx: arg(0) as i16,
                    dy: arg(1) as i16,
                    left: steps,
                    orig: steps,
                    sx: 0x100,
                    sy: 0x100,
                    obj_mode,
                },
                false,
            );
            return;
        } else if name == "AnimTask_SwayMon" {
            let slot = self.battler_slot_of(arg(4));
            for (destination, value) in self.args.iter_mut().zip(&argv) {*destination = *value as i16 as i32;}
            if !self.attacker_is_player {self.args[1] = (self.args[1] as i16).wrapping_neg() as i32;}
            let mut sway = safari::Sway::new(&argv, slot, self.attacker_slot(), self.battler_slot_of(ANIM_TARGET));
            if self.main_move_controller && !self.native_frame_open {
                self.queued_shake_oam_x[slot] = Some(self.battlers[slot].x2);
                self.queued_shake_oam_y[slot] = Some(self.battlers[slot].y2);
                let alive = sway.step(&mut self.battlers[slot]);
                if let Some(state) = self.safari.as_mut() {
                    state.last_sway = Some(sway.projection(&self.battlers[slot], alive));
                }
                if !alive {
                    self.pc += 1;
                    return;
                }
            }
            (TaskMachine::Sway(sway), 0)
        } else if name.starts_with("AnimTask_TranslateMonElliptical") {
            // `AnimTask_TranslateMonElliptical[RespectSide]` (see
            // `Elliptical`): `argv` is `[animBattler, width, height, laps,
            // speed]`.  The RespectSide wrapper mirrors the width — and with it
            // the whole path — when the *attacker* is not on the player's side
            // (`GetBattlerSide(gBattleAnimAttacker) != B_SIDE_PLAYER`).
            let slot = self.shake_slot(ShakeKind::Mon, arg(0));
            let mut a = [0i32; 8];
            for (i, v) in argv.iter().take(8).enumerate() {
                a[i] = *v;
            }
            if name.ends_with("RespectSide") && !self.attacker_is_player {
                a[1] = -a[1];
            }
            let mut ellipse = Elliptical::new(slot, &a, &mut self.shakes);
            if let Some(id) = slot { self.queued_task_oam[id] = Some(self.shakes[id]); }
            // `Elliptical::new` ran the init and its own `func(taskId)` call;
            // the frame's `RunTasks` pass then runs the task once more, so on
            // the creation frame the body runs *twice* — the shake family's
            // rule, and what M1022's probe read off the ROM (QUICK_ATTACK's
            // sprite already carries the second call's `(16, 2)` on the frame
            // the task is created).  A task the first call destroyed (`laps`
            // 0) is never pushed.
            let alive = if self.main_move_controller && !self.native_frame_open {
                ellipse.step(&mut self.shakes)
            } else { !ellipse.dead };
            if !alive {
                self.pc += 1;
                return;
            }
            let lifetime = ellipse.lifetime();
            (TaskMachine::Elliptical(ellipse), lifetime)
        } else if name == "AnimTask_BlendMonInAndOut" {
            let slot = self.battler_slot_of(arg(0));
            // GetAnimBattlerSpriteId rejects a partner absent in singles.
            if self.double_participants.is_none() && slot >= 2 {
                self.pc += 1;
                return;
            }
            (TaskMachine::BlendMon(battle_palette::MonBlend::new(slot, rgb555_target(arg(1)),
                arg(2) as i16, arg(3) as i16, arg(4) as i16)), 0)
        } else if matches!(name.as_str(), "AnimTask_CreateSpotlight" | "AnimTask_RemoveSpotlight") {
            self.spotlight_window = name == "AnimTask_CreateSpotlight";
            self.pc += 1;
            return;
        } else if name == "AnimTask_SetGrayscaleOrOriginalPal" {
            if (0..=7).contains(&arg(0)) {
                if let Some(id) = self.shake_slot(ShakeKind::Mon2, arg(0))
                    .filter(|&id| arg(0) < 4 || self.battler_visible[id]) {
                    self.gray[id] = arg(1) == 0;
                    self.mon_palette_blend[id] = None;
                }
            }
            self.pc += 1;
            return;
        } else if name == "AnimTask_InvertScreenColor" {
            // Only playfield and participating battler palettes are selected.
            // The UI and move particles keep their own OBJ colours.
            if arg(0) & 0x100 != 0 {
                self.inverted_palettes ^= 0b1110;
                for palette in self.raw_bg_faded[1..=3].iter_mut().flatten() {
                    for color in palette { *color ^= 0x7fff; }
                }
            }
            for (index, side) in [(1, ANIM_ATTACKER), (2, ANIM_TARGET)] {
                if arg(index) & 0x100 != 0 {
                    self.inverted_palettes ^= 1 << (16 + self.battler_slot_of(side));
                }
            }
            self.pc += 1;
            return;
        } else if name == "AnimTask_MusicNotesRainbowBlend"
            || name == "AnimTask_MusicNotesClearRainbowBlend"
            || name == "AnimTask_AllocBackupPalBuffer"
            || name == "AnimTask_FreeBackupPalBuffer"
            || name == "AnimTask_FreeMusicNotesPals"
        {
            // Self-destroying helpers: the init does its side effect (the
            // grayscale swap, the rainbow palette allocs, the window reset,
            // the palette-buffer copy, ...) and then destroys the task
            // itself, so they never block waitforvisualfinish/end.  Nothing
            // is queued — gAnimVisualTaskCount nets to zero on the spawn
            // frame.
            self.pc += 1;
            return;
        } else if name == "AnimTask_IsHealingMove" {
            // battle_anim_effects_3.c:1514: signed gAnimMoveDmg, zero also
            // heals. The task destroys itself immediately; no visual gate.
            self.args[ARG_RET_ID] = i32::from(self.move_damage <= 0);
            self.pc += 1;
            return;
        } else if name == "AnimTask_IsFuryCutterHitRight" || name == "AnimTask_GetFuryCutterHitCount" {
            self.args[ARG_RET_ID] = i32::from(if name == "AnimTask_IsFuryCutterHitRight" {
                self.fury_cutter_count & 1
            } else {
                self.fury_cutter_count
            });
            self.pc += 1;
            return;
        } else if name == "AnimTask_IsPowerOver99" {
            // `AnimTask_IsPowerOver99` (battle_anim_ground.c:713-717): the
            // one-frame query MAGNITUDE's script opens with.  It writes
            // **`gBattleAnimArgs[15]`** — not the `ARG_RET_ID` slot the
            // jumprettrue family reads — and destroys itself in the same
            // callback, so the `waitforvisualfinish` right after it passes
            // immediately; `jumpargeq 15, …` then picks `MagnitudeRegular`
            // (≤ 99) or `MagnitudeIntense`.  M882 measured what the fallback
            // cost: the un-modelled task held the script for ~24 extra frames
            // before the shake started (its own frame 28 instead of the ROM's
            // 3).
            self.args[15] = i32::from(self.move_power > 99);
            self.pc += 1;
            return;
        } else if name == "AnimTask_GetTrappedMoveAnimId" {
            // Original self-destroying query, before General_TurnTrap branches.
            self.args[0]=trapped_move_animation_id(self.battle_animation_arg);
            self.pc+=1;return;
        } else if name == "AnimTask_SetAnimTargetToBattlerTarget" {
            // One line in the ROM — `gBattleAnimTarget = gBattlerTarget;` — then
            // `DestroyAnimVisualTask` in the same callback (src/battle_anim_
            // utility_funcs.c:935-939): no args, no wait, nothing for
            // `waitforvisualfinish` to hold on.  It exists because the general
            // table launches every animation with attacker and target set to the
            // *same* battler (`gBattleAnimAttacker = atkBattler; gBattleAnimTarget
            // = defBattler;`, src/battle_gfx_sfx_util.c:230-231, and `playanimation`
            // hands one battler to all three operands, src/battle_controller_
            // player.c:2833), so every `General_*` script that wants the foe opens
            // with this redirect.  The port has no global anim target to rewrite:
            // `MoveAnim::from_label`'s `target_is_player` argument **is** the
            // redirected value, and `Battle::start_label_anim` hands it the
            // battler the landing struck (M1072).
            self.pc += 1;
            return;
        } else if name == "AnimTask_IsTargetPlayerSide"
            || name == "AnimTask_GetAttackerSide"
            || name == "AnimTask_IsContest"
            || name == "AnimTask_IsTargetSameSide"
        {
            // Instant query tasks: they write their answer into
            // gBattleAnimArgs[ARG_RET_ID] and destroy themselves — the
            // jumprettrue/false gates right after read it.
            self.args[ARG_RET_ID] = match name.as_str() {
                "AnimTask_IsTargetPlayerSide" => {
                    if self.target_is_player {
                        1
                    } else {
                        0
                    }
                }
                // GetBattlerSide returns B_SIDE_PLAYER = 0, B_SIDE_OPPONENT = 1.
                "AnimTask_GetAttackerSide" => (self.attacker_slot() & 1) as i32,
                // not a contest; attacker and target are on opposite sides
                _ => 0,
            };
            self.pc += 1;
            return;
        } else {
            self.last_task_default = true;
            let total = self.fallback_lifetime(&name, false);
            (
                TaskMachine::Fixed { total, age: 0 },
                total,
            )
        };
        // Only the final branch above is the declared default; the ported
        // arms in front of it land here too, so the flag is set there.
        self.push_task(&name, task, self.last_task_default);
        self.pc += 1;
    }

    /// BattleAnimAdjustPanning for the single-battle layout.
    pub(in crate::move_anim) fn adjust_pan(&self, pan: i32) -> i32 {
        let mut pan = pan;
        if self.attacker_is_player {
            if self.target_is_player {
                if pan == SOUND_PAN_TARGET {
                    pan = SOUND_PAN_ATTACKER;
                } else if pan != SOUND_PAN_ATTACKER {
                    pan *= -1;
                }
            }
            // attacker on the player side, target on the foe side: unchanged
        } else if self.target_is_player {
            pan *= -1;
        } else if pan == SOUND_PAN_ATTACKER {
            pan = SOUND_PAN_TARGET;
        }
        pan.clamp(SOUND_PAN_ATTACKER, SOUND_PAN_TARGET)
    }
}

/// `AnimRedX_Step` (src/battle_anim_psychic.c:781-787): one callback of the
/// red X.  The blink covers the calls *after* the tenth from the end and the
/// destroy check reads the counter before it advances, so the sprite is up
/// for `args[1]` frames and the call that takes `data[1]` to `data[0]`
/// destroys it.  Returns false when the callback destroyed the sprite.
/// Shared with `sprite_machine`'s seeding: the call on a frame's *first* pass
/// over the sprite is the same callback the ROM runs on the frame the X first
/// shows up (M1051's ROCK TOMB pixel diff).
pub(in crate::move_anim) fn red_x_step(timer: &i32, age: &mut i32, hidden: &mut bool) -> bool {
    if *age > *timer - 10 {
        *hidden = *age & 1 == 1;
    }
    if *age == *timer {
        return false;
    }
    *age += 1;
    true
}

pub(in crate::move_anim) fn sprite_kind(template: &str) -> SpriteKind {
    if template.starts_with("StudioSprite:"){return SpriteKind::Particle;}
    if template.contains("HitSplat")
        || template.contains("Splat")
        || template == "gScratchSpriteTemplate"
        // `gCrossImpactSpriteTemplate` carries ANIM_TAG_CROSS_IMPACT's own art
        // and sits on a battler like the hit splats do (battle_anim_normal.c:
        // 971-981); without this it fell into the mote path.
        || template == "gCrossImpactSpriteTemplate"
    {
        SpriteKind::HitSplat
    } else if template.contains("Lunge")
        || template.contains("Dip")
        || template.contains("SlideMon")
        || template.contains("Sway")
        || template.contains("ScaleMon")
    {
        SpriteKind::MonMove
    } else {
        SpriteKind::Particle
    }
}

pub(in crate::move_anim) fn sprite_lifetime(template: &str) -> u32 {
    if template.contains("HitSplat") {
        HIT_SPLAT_LIFETIME
    } else if template.contains("Lunge")
        || template.contains("Dip")
        || template.contains("SlideMon")
        || template.contains("Sway")
        || template.contains("ScaleMon")
    {
        MON_MOVE_LIFETIME
    } else {
        DEFAULT_SPRITE_LIFETIME
    }
}

