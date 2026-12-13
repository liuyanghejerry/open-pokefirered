use super::*;

/// Which of the three "shake a battler's picture" tasks this is.  They share
/// the first five argument slots but differ in *what* the write puts in
/// `x2`/`y2` — M1017's probe read the three of them apart on the ROM:
///
/// * [`ShakeKind::Mon`] (`AnimTask_ShakeMon`, src/battle_anim_mon_movement.c:
///   94-137) flips the sprite's offset between **0 and +amp**: the "half
///   wave".  The init writes +amp and the first step — which the ROM runs
///   *again in the same frame*, `RunTasks` following the battle's own callback
///   in `AgbMain`'s loop — flips it straight back to 0, so on the screen the
///   half wave reads `0 0 amp amp 0 0 amp amp …` with a 2·(interval+1) period.
/// * [`ShakeKind::Mon2`] (`AnimTask_ShakeMon2`, :146-196) is the **full
///   square wave**: `x2` alternates between +amp and −amp, compared against
///   `x2 == amp` rather than against 0.  It also resolves the anim battler by
///   *position* for the ids 4..8 and aborts when that battler's sprite is not
///   visible, which in a single battle kills every partner-side task on the
///   spot (that is how GROWL's second task behaves on the ROM).
/// * [`ShakeKind::InPlace`] (`AnimTask_ShakeMonInPlace`, :198-250) is
///   *relative*: the init adds amp once and every later write moves ±2·amp
///   (by the parity of its own counter, not by the value in the sprite), and
///   the destroy hands back a ±amp half step — so it walks `-amp`, `+amp`,
///   `-amp`, … around wherever the sprite already was.
///
/// All three write the same field — `gSprites[gBattlerSpriteIds[side]].x2/y2`
/// — so the port keeps one signed offset per side and has the tasks read and
/// write *that*, exactly like the ROM's shared sprite field.  (The port used
/// to run one machine for all three names, which gave ShakeMon2 a half wave
/// and read ShakeMonInPlace's absolute offset as if it were an amplitude.)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::move_anim) enum ShakeKind {
    Mon,
    Mon2,
    InPlace,
}

/// One older shake task's CB2 write recorded during combined `tick()` so a
/// newly created absolute shake task can replay it between CB1 init and CB2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::move_anim) enum ShakeCb2Step {
    Zero,
    Mon { amp_x: i32, amp_y: i32 },
    Mon2 { amp_x: i32, amp_y: i32 },
    Delta { dx: i32, dy: i32 },
}

impl ShakeCb2Step {
    pub(in crate::move_anim) fn apply(self, o: &mut [i32; 2]) {
        match self {
            Self::Zero => *o = [0, 0],
            Self::Mon { amp_x, amp_y } => {
                o[0] = if o[0] == 0 { amp_x } else { 0 };
                o[1] = if o[1] == 0 { amp_y } else { 0 };
            }
            Self::Mon2 { amp_x, amp_y } => {
                o[0] = if o[0] == amp_x { -amp_x } else { amp_x };
                o[1] = if o[1] == amp_y { -amp_y } else { amp_y };
            }
            Self::Delta { dx, dy } => {
                o[0] += dx;
                o[1] += dy;
            }
        }
    }
}

/// One of the three shake tasks above.
pub(in crate::move_anim) struct ShakeMon {
    pub(in crate::move_anim) kind: ShakeKind,
    /// The battler whose sprite the task writes — the ROM's
    /// `gBattlerSpriteIds[GetAnimBattlerSpriteId(args[0])]`, which is `None`
    /// (SPRITE_NONE, or ShakeMon2's invisible-battler abort) when the anim
    /// battler names a partner and there is none in a single battle: the task
    /// then destroys itself on the frame it was created and nothing moves.
    pub(in crate::move_anim) slot: Option<usize>,
    /// `data[4]`/`data[5]`: the signed amplitude the writes compare against.
    pub(in crate::move_anim) amp_x: i32,
    pub(in crate::move_anim) amp_y: i32,
    /// `data[1]`: for Mon/Mon2 the shakes left, for InPlace the parity
    /// counter the ±2·amp write is chosen by.
    pub(in crate::move_anim) data1: i32,
    /// `data[2]`: for Mon/Mon2 the frames between writes, for InPlace the
    /// number of shakes to run.
    pub(in crate::move_anim) data2: i32,
    /// `data[3]`: frames left before the next write.
    pub(in crate::move_anim) data3: i32,
    /// `data[4]`: InPlace's own `interval` (Mon/Mon2 keep the interval in
    /// `data2`, and their `data[4]` is the amplitude above).
    pub(in crate::move_anim) data4: i32,
    /// `DestroyAnimVisualTask` already went off (the creation frame's first
    /// or second body call, or a later one): the ROM's task is off `gTasks`,
    /// so no further call reaches it.
    pub(in crate::move_anim) dead: bool,
}

impl ShakeMon {
    /// The three inits, each followed by the decomp's own immediate
    /// `func(taskId)` call.  `args` is the script's operand list starting at
    /// the anim battler: `[side, amp_x, amp_y, repeats, delay]`.
    pub(in crate::move_anim) fn new(
        kind: ShakeKind,
        slot: Option<usize>,
        args: &[i32],
        off: &mut [[i32; 2]; 4],
    ) -> ShakeMon {
        let g = |i: usize| args.get(i).copied().unwrap_or(0);
        let (amp_x, amp_y) = (g(1), g(2));
        let mut s = ShakeMon {
            kind,
            slot,
            amp_x,
            amp_y,
            data1: match kind {
                ShakeKind::InPlace => 0,
                _ => g(3),
            },
            data2: match kind {
                ShakeKind::InPlace => g(3),
                _ => g(4),
            },
            data3: match kind {
                ShakeKind::InPlace => 0,
                _ => g(4),
            },
            data4: match kind {
                ShakeKind::InPlace => g(4),
                _ => amp_x,
            },
            dead: false,
        };
        // The init's own write: ShakeMon/2 set the offset outright,
        // ShakeMonInPlace adds to whatever the sprite already carries.
        if let Some(slot) = slot {
            match kind {
                ShakeKind::InPlace => {
                    off[slot][0] += amp_x;
                    off[slot][1] += amp_y;
                }
                _ => {
                    off[slot][0] = amp_x;
                    off[slot][1] = amp_y;
                }
            }
        }
        // …and every one of the three inits ends with `func(taskId)`, so the
        // body also runs once right here.  (`Cmd_createvisualtask` runs it a
        // second time on the same frame — see the dispatch.)
        s.step(off);
        s
    }

    /// One `_Step` call; returns true while still alive.
    pub(in crate::move_anim) fn step(&mut self, shakes: &mut [[i32; 2]; 4]) -> bool {
        if self.dead {
            return false;
        }
        if self.data3 != 0 {
            self.data3 -= 1;
            return true;
        }
        let Some(slot) = self.slot else {
            // SPRITE_NONE / the aborting branch: the task destroys itself
            // before its first write.
            self.dead = true;
            return false;
        };
        match self.kind {
            ShakeKind::Mon => {
                let o = &mut shakes[slot];
                o[0] = if o[0] == 0 { self.amp_x } else { 0 };
                o[1] = if o[1] == 0 { self.amp_y } else { 0 };
                self.data3 = self.data2;
                self.data1 -= 1;
                if self.data1 == 0 {
                    *o = [0, 0];
                    self.dead = true;
                    return false;
                }
                true
            }
            ShakeKind::Mon2 => {
                let o = &mut shakes[slot];
                o[0] = if o[0] == self.amp_x { -self.amp_x } else { self.amp_x };
                o[1] = if o[1] == self.amp_y { -self.amp_y } else { self.amp_y };
                self.data3 = self.data2;
                self.data1 -= 1;
                if self.data1 == 0 {
                    *o = [0, 0];
                    self.dead = true;
                    return false;
                }
                true
            }
            ShakeKind::InPlace => {
                let d5 = self.amp_x * 2;
                let d6 = self.amp_y * 2;
                let o = &mut shakes[slot];
                if self.data1 & 1 != 0 {
                    o[0] += d5;
                    o[1] += d6;
                } else {
                    o[0] -= d5;
                    o[1] -= d6;
                }
                self.data3 = self.data4;
                self.data1 += 1;
                if self.data1 >= self.data2 {
                    if self.data1 & 1 != 0 {
                        o[0] += d5 / 2;
                        o[1] += d6 / 2;
                    } else {
                        o[0] -= d5 / 2;
                        o[1] -= d6 / 2;
                    }
                    self.dead = true;
                    return false;
                }
                true
            }
        }
    }
}

/// `AnimTask_Splash` (src/battle_anim_effects_2.c:2161-2232): MUD_SPORT's hop.
/// The script passes `[animBattler, hops]`; a zero hop count destroys the task
/// inside its own init, so nothing is ever queued.
///
/// One hop is four chunks of `sSplashEffectAffineAnimCmds` (:525-531, three
/// `AFFINEANIMCMD_FRAME`s of eight frames each) whose `RunAffineAnimFromTaskData`
/// calls — and the y2 writes in between — run the mon's own sprite through
/// `+3, +6, … +24` (case 0, eight frames), a flat `+24` (case 1, eight), a
/// twelve-write `-2` walk back down (case 2, thirteen frames — the last one is
/// the bare case switch), and finally the affine table's own `END` (case 3,
/// nine frames), which zeroes y2 (`RunAffineAnimFromTaskData`,
/// src/battle_anim_mons.c:1741-1746) and either re-prepares the animation for
/// the next hop or destroys the task.  Thirty-eight frames a hop, so MUD_SPORT's
/// six hops are 228.
///
/// `y2` is the very field the `ShakeMon` family writes, so the hop rides the
/// port's shared per-sprite offset — the renderer adds it to the battler's
/// sprite like the ROM's OAM build does.  One term of the ROM's y2 is *not*
/// modelled: cases 0, 1 and 3 call `RunAffineAnimFromTaskData`, whose
/// `SetBattlerSpriteYOffsetFromYScale` (src/battle_anim_mons.c:1218-1228) *sets*
/// y2 from the affine scale before the `+=` lands on top of it — so the ROM's
/// series is the hop's value plus a compensation of a few pixels (M1020's
/// probe of the real ROM: the attacker's y2 walks `3 7 10 13 17 20 23 26 | 26
/// 25 24 24 23 22 21 19 | 17 … -5 | -5 … 0` over the 38-frame cycle).  The port
/// does not scale a battler's picture at all, so that compensation reads as 0
/// and the port's series is the hop alone: within 5 px of the ROM's everywhere.
pub(in crate::move_anim) struct SplashMon {
    height: i32,
    /// The sprite the hop moves — `GetAnimBattlerSpriteId(args[0])`.  `None`
    /// is the ROM's SPRITE_NONE (a partner id in a single battle), where the
    /// ROM writes `gSprites[255]`'s y2; the port drops the write and keeps the
    /// task's own 228-frame life.
    pub(in crate::move_anim) slot: Option<usize>,
    /// data[2]: hops left.
    pub(in crate::move_anim) hops: i32,
    /// data[1]: which chunk of the hop the body is in (0..3).
    pub(in crate::move_anim) case: i32,
    /// data[3]: the eight-frame counter cases 0 and 1 bump.
    pub(in crate::move_anim) tick: i32,
    /// data[4]: the value cases 0 and 1 add and case 2 walks down by two.
    pub(in crate::move_anim) vel: i32,
    /// The affine runner's own cursor: `sSplashEffectAffineAnimCmds` has three
    /// eight-frame commands, and its `END` is the cursor at 3.
    pub(in crate::move_anim) aff_cmd: usize,
    pub(in crate::move_anim) aff_frame: i32,
    /// `DestroyAnimVisualTask` already fired (the last hop's `END`).
    pub(in crate::move_anim) out: bool,
}

impl SplashMon {
    /// The init (`gBattleAnimArgs[1] != 0` branch): data[0..4] and
    /// `PrepareAffineAnimInTaskData`, whose scale the port only needs as its
    /// frame count.
    pub(in crate::move_anim) fn new(slot: Option<usize>, hops: i32, height: i32) -> SplashMon {
        SplashMon {
            height,
            slot,
            hops,
            case: 0,
            tick: 0,
            vel: 0,
            aff_cmd: 0,
            aff_frame: 0,
            out: false,
        }
    }

    /// `RunAffineAnimFromTaskData`'s cursor for this table: eight calls a
    /// command, then the `END`.  Returns true on the call that *is* the END
    /// (the decomp's `FALSE` return).
    pub(in crate::move_anim) fn run_affine(&mut self) -> bool {
        if self.aff_cmd == 3 {
            return true;
        }
        self.aff_frame += 1;
        if self.aff_frame >= 8 {
            self.aff_frame = 0;
            self.aff_cmd += 1;
        }
        false
    }

    /// The hop adds to the foot offset written by the three affine commands.
    /// The airborne portion holds the end of the second command.
    pub(super) fn step(&mut self, shakes: &mut [[i32; 2]; 4], battlers: &mut [BattlerAnchor; 4],
                       matrices: &mut [Option<(i32, i32, i32, i32)>; 4]) -> bool {
        let alive = self.step_hop(shakes);
        if let Some(id) = self.slot {
            let t = self.aff_frame;
            let (x, y) = match self.aff_cmd {
                0 => (256 - 6 * t, 256 + 4 * t),
                1 => (208 + 10 * t, 288 - 10 * t),
                2 => (288 - 4 * t, 208 + 6 * t),
                _ => (256, 256),
            };
            matrices[id] = alive.then_some((x, 0, 0, y));
            battlers[id].y2 = battler_affine::grounded_y(self.height, y);
        }
        alive
    }

    fn step_hop(&mut self, shakes: &mut [[i32; 2]; 4]) -> bool {
        if self.out {
            return false;
        }
        let write = |shakes: &mut [[i32; 2]; 4], slot: Option<usize>, y: i32| {
            if let Some(slot) = slot {
                shakes[slot][1] = y;
            }
        };
        match self.case {
            0 | 1 => {
                self.run_affine();
                let y = if self.case == 0 {
                    self.vel += 3;
                    self.vel
                } else {
                    self.vel
                };
                write(shakes, self.slot, y);
                self.tick += 1;
                if self.tick > 7 {
                    self.tick = 0;
                    self.case += 1;
                }
            }
            2 => {
                if self.vel != 0 {
                    if let Some(slot) = self.slot {
                        shakes[slot][1] -= 2;
                    }
                    self.vel -= 2;
                } else {
                    self.case = 3;
                }
            }
            _ => {
                // Only the affine ground offset remains in case 3.
                write(shakes, self.slot, 0);
                if self.run_affine() {
                    self.hops -= 1;
                    if self.hops == 0 {
                        self.out = true;
                        return false;
                    }
                    self.aff_cmd = 0;
                    self.aff_frame = 0;
                    self.case = 0;
                }
            }
        }
        true
    }

    /// The frames the task is alive: `hops` × the 38 calls above.
    pub(in crate::move_anim) fn lifetime(&self) -> u32 {
        (self.hops.max(0) as u32) * 38
    }
}

/// `AnimTask_TranslateMonElliptical` / `...RespectSide`
/// (src/battle_anim_mon_movement.c:330-380): the mon's picture walks an
/// ellipse that begins and ends at its origin — the hop QUICK_ATTACK, AGILITY,
/// TAIL_WHIP, WRAP and fifteen more moves lead with (M1022 counts 19 call
/// sites, every one of them with a non-zero height).
///
/// The body writes the sprite's **`x2` and `y2`** outright, both axes on the
/// same call: `x2 = Sin(data[5], width)`, `y2 = -Cos(data[5], height) +
/// height` (a *rise* above the origin, so it starts and ends at 0).  The angle
/// is a `u8` wheel — `data[5] = (data[5] + 2^clamp(args[4], 5)) & 0xFF`, one
/// lap a wrap, `data[3]` laps in all — and the lap that empties `data[3]`
/// clears both axes and destroys the task **in the same call as that lap's
/// last write**, so the write itself is never visible.
///
/// M1022's `monsprites` probe of the ROM (QUICK_ATTACK: width 24, height 6,
/// one lap, speed 5 → a 32-unit step, an eight-call lap) read the attacker's
/// sprite walking `(x2, y2)` = `(16, 2) (24, 6) (16, 11) (0, 12) (-17, 11)
/// (-24, 6) (0, 0)` — with the first two of the lap's eight calls on the
/// creation frame (the init's own `func(taskId)` plus the frame's `RunTasks`
/// pass, the `ShakeMon` family's rule) and one a frame after that.  So the
/// opening `(0, 0)` call is invisible and the eight calls span seven frames.
pub(in crate::move_anim) struct Elliptical {
    /// `GetAnimBattlerSpriteId(args[0])` as `battlers`' index: the sprite both
    /// writes land on.  `None` is the ROM's partner id in a single battle —
    /// the write goes to a sprite the port does not have, but the task still
    /// runs its laps (`AnimTask_TranslateMonElliptical` has no `SPRITE_NONE`
    /// abort, unlike the shake tasks).
    pub(in crate::move_anim) slot: Option<usize>,
    /// data[1]: the ellipse's half-width.  `...RespectSide` negates it for a
    /// non-player attacker, which mirrors the whole path.
    pub(in crate::move_anim) width: i32,
    /// data[2]: the ellipse's half-height.
    pub(in crate::move_anim) height: i32,
    /// data[3]: laps left (`u8` on the ROM, decremented once a wrap).
    pub(in crate::move_anim) laps: i32,
    /// data[4]: `2^speed`, the angle units a call adds.
    pub(in crate::move_anim) period: i32,
    /// data[5]: the angle, a `u8` the body wraps.
    pub(in crate::move_anim) angle: i32,
    /// The body calls from the init's own onward: `laps` trips round a
    /// 256-unit wheel at `period` a call (the lifetime estimate).
    pub(in crate::move_anim) calls: u32,
    /// `DestroyAnimVisualTask` already fired.
    pub(in crate::move_anim) dead: bool,
}

impl Elliptical {
    /// The init, followed by the decomp's own immediate `func(taskId)` call.
    /// `args` is the script's operand list starting at the anim battler:
    /// `[side, width, height, laps, speed]`.
    pub(in crate::move_anim) fn new(slot: Option<usize>, args: &[i32], off: &mut [[i32; 2]; 4]) -> Elliptical {
        let g = |i: usize| args.get(i).copied().unwrap_or(0);
        let period = 1 << g(4).clamp(0, 5);
        let mut e = Elliptical {
            slot,
            width: g(1),
            height: g(2),
            laps: g(3),
            period,
            angle: 0,
            calls: g(3).max(0) as u32 * (256 / period as u32),
            dead: false,
        };
        e.step(off);
        e
    }

    /// One `_Step` call; returns true while still alive.
    pub(in crate::move_anim) fn step(&mut self, shakes: &mut [[i32; 2]; 4]) -> bool {
        if self.dead {
            return false;
        }
        let angle = self.angle as u8;
        if let Some(slot) = self.slot {
            shakes[slot][0] = firered_data::trig::sin_scaled(angle, self.width);
            shakes[slot][1] = -firered_data::trig::cos_scaled(angle, self.height) + self.height;
        }
        self.angle = (self.angle + self.period) & 0xFF;
        if self.angle == 0 {
            self.laps -= 1;
        }
        if self.laps == 0 {
            if let Some(slot) = self.slot {
                shakes[slot] = [0, 0];
            }
            self.dead = true;
            return false;
        }
        true
    }

    /// The frames the task holds `gAnimVisualTaskCount`: the two calls of the
    /// creation frame plus one a frame, less the call that destroys it.
    pub(in crate::move_anim) fn lifetime(&self) -> u32 {
        self.calls.saturating_sub(1)
    }
}

/// CreateVoltTackleBolt (src/battle_anim_electric.c:1058-1076): a bolt
/// sprite at the head's current x, the head advanced 16px along `sign`, the
/// animation phase cycling 0..3, and the task's live-bolt count bumped.
/// Returns TRUE once the head has crossed the target.
pub(in crate::move_anim) fn create_volt_tackle_bolt(
    ctx: &mut AnimCtx,
    sign: i32,
    x3: &mut i32,
    x4: i32,
    y: i32,
    anchor: (i32, i32),
    phase: &mut i32,
) -> bool {
    let x = *x3;
    *ctx.awaited += 1;
    let affine = firered_data::move_anim_gfx::MoveAnimGfx::shared()
        .template("gVoltTackleBoltSpriteTemplate")
        .and_then(|t| t.affine.as_ref())
        .and_then(|a| a.variants.first())
        .map(|ops| {
            let mut anim = AffineAnim::new_variant(ops.clone(), 0);
            anim.tick();
            anim
        });
    ctx.spawned.push(AnimSprite {
        template: "gVoltTackleBoltSpriteTemplate".to_string(),
        kind: SpriteKind::Particle,
        side: ANIM_ATTACKER,
        x: (x - anchor.0) as i16,
        y: (y - anchor.1) as i16,
        anchor_override: None,
        tag: 0,
        variant: 0,
        flip: (false, false),
        // `CreateSprite(&gVoltTackleBoltSpriteTemplate, …, 35)`
        // (battle_anim_electric.c:1057).
        subpriority: 35,
        oam_priority: ANIM_OAM_PRIORITY,
        oam_order: usize::MAX, sprite_palette_rotation: 0,
        age: 0,
        machine: SpriteMachine::VoltBolt { left: 13 },
        default_lifetime: false,
        affine,
        // CreateSprite does not bump gAnimVisualTaskCount; the spawning task holds the wait.
        counted: false,
    });
    *phase += sign;
    if *phase < 0 {
        *phase = 3;
    } else if *phase > 3 {
        *phase = 0;
    }
    *x3 += sign * 16;
    (sign == 1 && *x3 >= x4) || (sign == -1 && *x3 <= x4)
}

/// Visual-task machines.  `Fixed` covers args-derived counters whose whole
/// `AnimTask_HorizontalShake` (battle_anim_ground.c:555-640): shakes the
/// battle terrain (BG3) or the battler sprites back and forth horizontally.
///
/// The init reads three arguments: `args[0]` picks *what* shakes
/// (`MAX_BATTLERS_COUNT + 1` = 5 the terrain, `MAX_BATTLERS_COUNT` = 4 every
/// visible battler, 0-3 one battler — 2/3 name a partner `GetAnimBattlerSpriteId`
/// cannot find in a single battle, and the ROM destroys the task on the spot),
/// `args[1]` the amplitude (`args[1] + 3` pixels, or `gAnimMovePower / 10 + 3`
/// when the script passes 0), and `args[2]` the opening phase's length.
///
/// Both halves then run the *same* state machine
/// (`AnimTask_ShakeTerrain` :598 / `AnimTask_ShakeBattlers` :645): state 0
/// writes the shake every second frame for `tMaxTime` writes, state 1 keeps
/// writing in 4-write phases while `tHorizOffset` drops by one each phase, and
/// state 2 puts the shaken thing back and destroys the task.  Only the writer
/// differs — `gBattle_BG3_X` at the full amplitude for the terrain, each
/// battler sprite's `x2` at half of it for the battlers.
#[derive(Clone, Copy, Debug)]
pub(in crate::move_anim) struct HorizontalShake {
    pub(in crate::move_anim) kind: HShakeKind,
    /// `tState`.
    pub(in crate::move_anim) state: u8,
    /// `tDelay` / `tTimer`: the every-second-frame gate and the phase counter.
    pub(in crate::move_anim) delay: i32,
    pub(in crate::move_anim) timer: i32,
    /// `tHorizOffset` / `tInitHorizOffset`, in pixels.
    pub(in crate::move_anim) offset: i32,
    pub(in crate::move_anim) init_offset: i32,
    /// `tMaxTime`: how many writes the opening phase lasts.
    pub(in crate::move_anim) max_time: i32,
    /// `tInitialX`: the scroll the terrain is put back to at the end.
    pub(in crate::move_anim) initial_x: i32,
    /// `gBattle_BG3_X` as this task left it (the terrain mode's own reading;
    /// the ROM's is the global the BG3 layer scrolls by).
    pub(in crate::move_anim) bg3_x: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::move_anim) enum HShakeKind {
    /// `MAX_BATTLERS_COUNT + 1`: `gBattle_BG3_X`.
    Terrain,
    /// `MAX_BATTLERS_COUNT` (every visible battler) or a single 0-3 argument.
    Battlers { all: bool, side: i32 },
}

impl HorizontalShake {
    /// The init (`AnimTask_HorizontalShake`): `CreateTask` does *not* run the
    /// step function this frame — `Cmd_createvisualtask` only calls the init —
    /// so the first write lands two frames later (`++tDelay > 1`).
    pub(in crate::move_anim) fn new(kind: HShakeKind, initial_x: i32, amplitude: i32, max_time: i32) -> HorizontalShake {
        HorizontalShake {
            kind,
            state: 0,
            delay: 0,
            timer: 0,
            offset: amplitude,
            init_offset: amplitude,
            max_time,
            initial_x,
            bg3_x: initial_x,
        }
    }

    /// The pixels the shaken thing is displaced by *this* frame — the terrain's
    /// full amplitude, a battler's half (`SetBattlersXOffsetForShake`'s own
    /// rounding: `(offset / 2) + (offset & 1)` on the even writes, the plain
    /// half negated on the odd ones).
    pub(in crate::move_anim) fn battler_offset(&self) -> i32 {
        if self.timer & 1 == 0 {
            (self.offset / 2) + (self.offset & 1)
        } else {
            -(self.offset / 2)
        }
    }

    /// `tHorizOffset` the phase uses: the opening phase holds the initial
    /// amplitude, the run-down phases the current one.
    pub(in crate::move_anim) fn phase_offset(&self) -> i32 {
        if self.state == 0 {
            self.init_offset
        } else {
            self.offset
        }
    }

    /// The terrain writer: `gBattle_BG3_X = tInitialX ± offset`.
    pub(in crate::move_anim) fn terrain_x(&self) -> i32 {
        let d = self.phase_offset();
        if self.timer & 1 == 0 {
            self.initial_x + d
        } else {
            self.initial_x - d
        }
    }

    /// `AnimTask_ShakeTerrain` / `AnimTask_ShakeBattlers`: one step, `false`
    /// when the task destroys itself.
    pub(in crate::move_anim) fn step(&mut self, ctx: &mut AnimCtx) -> bool {
        match self.state {
            0 => {
                self.delay += 1;
                if self.delay > 1 {
                    self.delay = 0;
                    self.write(ctx);
                    self.timer += 1;
                    if self.timer == self.max_time {
                        self.timer = 0;
                        self.offset -= 1;
                        self.state = 1;
                    }
                }
                true
            }
            1 => {
                self.delay += 1;
                if self.delay > 1 {
                    self.delay = 0;
                    self.write(ctx);
                    self.timer += 1;
                    if self.timer == 4 {
                        self.timer = 0;
                        self.offset -= 1;
                        if self.offset == 0 {
                            self.state = 2;
                        }
                    }
                }
                true
            }
            _ => {
                self.restore(ctx);
                false
            }
        }
    }

    pub(in crate::move_anim) fn write(&mut self, ctx: &mut AnimCtx) {
        match self.kind {
            HShakeKind::Terrain => {
                let x = self.terrain_x();
                self.bg3_x = x;
            }
            HShakeKind::Battlers { all, side } => {
                let x = self.battler_offset() as i16;
                if all {
                    for slot in 0..ctx.battler_count {
                        ctx.battlers[slot].x2 = x as i32;
                    }
                } else {
                    ctx.anchor_mut(side).x2 = x as i32;
                }
            }
        }
    }

    pub(in crate::move_anim) fn restore(&mut self, ctx: &mut AnimCtx) {
        match self.kind {
            HShakeKind::Terrain => self.bg3_x = self.initial_x,
            HShakeKind::Battlers { all, side } => {
                if all {
                    for slot in 0..ctx.battler_count {
                        ctx.battlers[slot].x2 = 0;
                    }
                } else {
                    ctx.anchor_mut(side).x2 = 0;
                }
            }
        }
    }

    /// How many frames the task lives (`tMaxTime` writes every second frame,
    /// then `tHorizOffset - 1` four-write phases, then the restoring frame) —
    /// the audit's lifetime estimate.
    pub(in crate::move_anim) fn lifetime(&self) -> u32 {
        let writes = self.max_time.max(0) as u32 * 2;
        let phases = (self.offset.max(1) as u32 - 1) * 8;
        writes + phases + 1
    }
}

/// `AnimTask_ShakeBattleTerrain` (src/battle_anim_normal.c:863-905): the
/// *terrain-only* shake — ROCK_TOMB, BLAST_BURN and HYPER_VOICE use it where
/// Earthquake/Fissure/Magnitude use `AnimTask_HorizontalShake`'s terrain mode.
/// The script passes `[xOffset, yOffset, numShakes, shakeDelay]`; the task
/// writes the two offsets straight into `gBattle_BG3_X`/`gBattle_BG3_Y` (the
/// registers the BG3 layer scrolls by, so they are up the frame they are
/// written — unlike the battlers' `x2`/`y2`), then toggles them once every
/// `shakeDelay + 1` calls:
///
/// * `X` alternates between `+xOffset` (where the init left it) and
///   `-xOffset`;
/// * `Y` goes to `-yOffset` on the opening toggle and *stays* there until the
///   task dies — the ROM's own comparison cannot clear it (see `step`);
/// * the toggle that takes `numShakes` to zero puts both back to 0 and destroys
///   the task, so the screen is back where the move found it.
///
/// The init ends with its own `gTasks[taskId].func(taskId)` call, so the
/// creation frame spends two body calls (the same "init + the frame's task
/// pass" pair `AnimTask_ShakeMon` gets): the first only walks `tTimer` down
/// from `shakeDelay`, the second is the opening toggle.
///
/// Both registers are on the screen (M1034): `gBattle_BG3_X` through the
/// terrain asset's horizontal margin (M881) and `gBattle_BG3_Y` through the
/// vertical one (`assets/battle_terrain/index.json`'s height — four rows of
/// the map above and below the 240x160 view). [`MoveAnim::terrain_x`] and
/// [`MoveAnim::terrain_y`] are the numbers `battle.rs`'s field blit reads.
#[derive(Clone, Copy, Debug)]
pub(in crate::move_anim) struct ShakeBattleTerrain {
    /// `tXOffset` / `tYOffset`.
    pub(in crate::move_anim) x_offset: i32,
    pub(in crate::move_anim) y_offset: i32,
    /// `tNumShakes`: toggles left, counted down by the writes.
    pub(in crate::move_anim) num_shakes: i32,
    /// `tTimer`: frames of quiet before the next toggle.
    pub(in crate::move_anim) timer: i32,
    /// `tShakeDelay`: what `tTimer` is reloaded with.
    pub(in crate::move_anim) shake_delay: i32,
    /// `gBattle_BG3_X` / `gBattle_BG3_Y` as this task left them.
    pub(in crate::move_anim) bg3_x: i32,
    pub(in crate::move_anim) bg3_y: i32,
}

impl ShakeBattleTerrain {
    /// The init: the four arguments and the two opening register writes, then
    /// the decomp's own `func(taskId)` call — which, unlike
    /// `AnimTask_HorizontalShake`'s init, this one *has*, so the creation frame
    /// runs the body twice (`cmd_createvisualtask` runs the second).
    pub(in crate::move_anim) fn new(args: &[i32]) -> ShakeBattleTerrain {
        let g = |i: usize| args.get(i).copied().unwrap_or(0);
        let mut t = ShakeBattleTerrain {
            x_offset: g(0),
            y_offset: g(1),
            num_shakes: g(2),
            timer: g(3),
            shake_delay: g(3),
            bg3_x: g(0),
            bg3_y: g(1),
        };
        t.step();
        t
    }

    /// One `AnimTask_ShakeBattleTerrain_Step`; false once it destroyed itself.
    pub(in crate::move_anim) fn step(&mut self) -> bool {
        if self.timer != 0 {
            self.timer -= 1;
            return true;
        }
        self.bg3_x = if self.bg3_x == self.x_offset {
            -self.x_offset
        } else {
            self.x_offset
        };
        // `gBattle_BG3_Y == -tYOffset` is the ROM's own comparison of a **u16**
        // global against a negative `int`: the unsigned side promotes and the
        // two can never be equal for a positive offset, so this branch only
        // ever takes the `else` and the register holds `-tYOffset` until the
        // destroying toggle's reset below. That is measured, not theory: the
        // ROM's own `gBattle_BG3_Y` (0x02022982, found by scanning EWRAM for
        // the value) sits at 0xFFFE for **four** frames per ROCK_TOMB group
        // while the task's `tNumShakes` walks 3→2→1 (0x080BA4D1's `data[2]`
        // in the gate dump) — a middle `0` is never written. `yOffset = 0`
        // (BLAST_BURN, HYPER_VOICE) is the same value either way.
        self.bg3_y = -self.y_offset;
        self.timer = self.shake_delay;
        self.num_shakes -= 1;
        if self.num_shakes == 0 {
            self.bg3_x = 0;
            self.bg3_y = 0;
            return false;
        }
        true
    }

    /// The frames the task is still on `gVisualTasks` after its creation
    /// frame: `shakeDelay + 1` calls a shake, the creation frame spending two
    /// of the first one's.
    pub(in crate::move_anim) fn lifetime(&self) -> u32 {
        (self.num_shakes.max(1) as u32 - 1) * (self.shake_delay.max(0) as u32 + 1)
    }
}

/// `AnimTask_RotateMonToSideAndRestore` / `AnimTask_RotateMonSpriteToSide`
/// (src/battle_anim_mon_movement.c:778-860): "tilt the mon, then put it back".
/// PECK drives the first, DOUBLE_EDGE / FURY_ATTACK / LOW_KICK / SKULL_BASH /
/// ARM_THRUST the second — the same `_Step` body behind two inits (M1030).
/// The script passes `[frames, rotation, animBattler, mode]`; the init prepares
/// the battler's sprite for rot/scale (`PrepareBattlerSpriteForRotScale`, which
/// is where the sprite borrows the healthbox's OAM matrix) and leaves the two
/// numbers the body walks on:
///
/// * `data[4]` the per-frame rotation.  `...AndRestore` mirrors `args[1]` when
///   the named battler is not on the player's side and then negates it
///   unconditionally (`data[7] = 1`); `...SpriteToSide` mirrors nothing and
///   negates when the named battler *is* the player's (`data[7] = 1`, whose
///   other job is the y compensation below) — the same sign either way, which
///   is why the two inits share this struct ([`RotateMonToSide::and_restore`] /
///   [`RotateMonToSide::to_side`]);
/// * `data[3]` the starting rotation: 0 unless `mode == 1`, in which case
///   `args[0] * args[1]` — the far end of the leg a *previous* task left the
///   sprite on, which is what makes DOUBLE_EDGE's second task (mode 1, `8,
///   -256`) carry on from where its first (mode 0) stopped.
///
/// The body adds `data[4]` to the rotation every call, hands it to
/// `SetSpriteRotScale(sprite, 0x100, 0x100, rot)` and, while `data[7]` is set,
/// writes the compensation `SetBattlerSpriteYOffsetFromRotation`
/// (src/battle_anim_mons.c:1233-1242) puts on the sprite: `y2 = |matrix.c| >> 3`,
/// and `matrix.c` is `-(scale * sin(rot)) >> 8` with the scale at 0x100 — so
/// `y2` is the 8.8 sine of `data[3]` over eight.  Each leg runs `args[0]`
/// calls; the first (mode 2) leg flips the step and hands over to the
/// unwinding leg (mode 1), whose last call resets the sprite's rot/scale and
/// destroys the task.  A mode 0 leg destroys the task **without** the reset:
/// the sprite keeps the matrix (and the `y2`) it stopped on — PECK's own
/// arguments (`3, -768, ANIM_TARGET, 2`) walk the rotation `-768 -1536 -2304
/// -1536 -768` and back to 0, which M1027's ROM probe read as `y2 = 2 4 7 4 2`
/// over five frames and then 0; FURY_ATTACK's (`4, 256, ANIM_ATTACKER, 2`) walk
/// `-256 … -1024 … -256`, `0` — M1030 read that one off the ROM's own sprite
/// row as `y2 = 1 2 3 2 1`, with the matrix `(255,6,-6,255) … (254,25,-25,254)
/// …` two frames behind it.
///
/// The rotation the port's `battle.rs` draws the battler's picture with is this
/// task's own write one frame on ([`MoveAnim::drawn_mon_rotation`]) — and the
/// matrix belongs to the *sprite*, not to the task, which is why it outlives it
/// into the next one ([`MoveAnim::sprite_rot`], the port's `gOamMatrices`).
#[derive(Clone, Copy, Debug)]
pub(in crate::move_anim) struct RotateMonToSide {
    /// `data[5]`: the sprite `GetAnimBattlerSpriteId(args[2])` resolved.
    pub(in crate::move_anim) slot: Option<usize>,
    /// `data[1]`: calls this leg has run.
    pub(in crate::move_anim) frame: i32,
    /// `data[2]`: calls a leg lasts (`args[0]`).
    pub(in crate::move_anim) frames: i32,
    /// `data[3]`: the rotation (`SetSpriteRotScale`'s own unit, 1/65536 turn).
    pub(in crate::move_anim) rotation: i32,
    /// `data[4]`: added to the rotation every call.
    pub(in crate::move_anim) step: i32,
    /// `data[6]`: 2 on the winding leg, 1 on the unwinding one.
    pub(in crate::move_anim) mode: i32,
    /// `data[7]`'s second job: whether `SetBattlerSpriteYOffsetFromRotation`
    /// runs on this task's sprite.  Hard-wired to 1 by `...AndRestore`;
    /// `...SpriteToSide` only compensates a mon on the *player's* side (the
    /// side that faces the camera).
    pub(in crate::move_anim) compensate_y: bool,
    pub(in crate::move_anim) out: bool,
}

impl RotateMonToSide {
    /// `AnimTask_RotateMonToSideAndRestore`'s init: `data[7]` is 1 whatever the
    /// side, so the sprite is always compensated.
    pub(in crate::move_anim) fn and_restore(args: &[i32], slot: Option<usize>, side_is_player: bool) -> RotateMonToSide {
        RotateMonToSide::new(args, slot, side_is_player, true)
    }

    /// `AnimTask_RotateMonSpriteToSide`'s init: `data[7] = IsContest() ? 1 :
    /// the named battler's side == the player's`, which both selects the y
    /// compensation and (with the decomp's `&& !IsContest()`) the negation the
    /// `...AndRestore` init reaches through its own mirror of `args[1]`.  The
    /// port has no contests, so the battle branch is the one modelled here.
    pub(in crate::move_anim) fn to_side(args: &[i32], slot: Option<usize>, side_is_player: bool) -> RotateMonToSide {
        RotateMonToSide::new(args, slot, side_is_player, side_is_player)
    }

    /// The two inits' shared arithmetic: `args` is the script's operand list
    /// `[frames, rotation, animBattler, mode]`, `side_is_player` the named
    /// battler's own `GetBattlerSide(...) == B_SIDE_PLAYER`.
    pub(in crate::move_anim) fn new(
        args: &[i32],
        slot: Option<usize>,
        side_is_player: bool,
        compensate_y: bool,
    ) -> RotateMonToSide {
        let g = |i: usize| args.get(i).copied().unwrap_or(0);
        // The named battler on the player's side mirrors both writes: PECK's
        // init through the `args[1]` mirror its `data[7] == 1` negation follows,
        // the sprite-to-side init through that negation alone.
        let sign = if side_is_player { -1 } else { 1 };
        let step = sign * g(1);
        // `data[3] = args[3] != 1 ? 0 : args[0] * args[1]`, after the mirror.
        let rotation = if g(3) != 1 { 0 } else { sign * g(0) * g(1) };
        RotateMonToSide {
            slot,
            frame: 0,
            frames: g(0),
            rotation,
            step,
            mode: g(3),
            compensate_y,
            out: false,
        }
    }

    /// `SetBattlerSpriteYOffsetFromRotation`: `|c| >> 3` with
    /// `c = -(0x100 * sin(rotation)) >> 8`.
    pub(in crate::move_anim) fn y_offset(&self) -> i32 {
        firered_data::trig::sin_scaled((self.rotation >> 8) as u8, 0x100).abs() >> 3
    }

    /// One `AnimTask_RotateMonSpriteToSide_Step`; false once the task
    /// destroyed itself.  `rots` is the port's `gOamMatrices`: the sprite's own
    /// matrix, which a mode 0 leg leaves standing for whoever writes it next.
    pub(in crate::move_anim) fn step(&mut self, shakes: &mut [[i32; 2]; 4], rots: &mut [Option<i32>; 4]) -> bool {
        if self.out {
            return false;
        }
        self.rotation += self.step;
        if let Some(slot) = self.slot {
            rots[slot] = Some(self.rotation);
            if self.compensate_y {
                let y = self.y_offset();
                shakes[slot][1] = y;
            }
        }
        self.frame += 1;
        if self.frame >= self.frames {
            match self.mode {
                0 => {
                    self.out = true;
                    return false;
                }
                1 => {
                    // ResetSpriteRotScale only resets the matrix. The next
                    // movement callback reads the compensated y2 unchanged.
                    if let Some(slot) = self.slot {
                        rots[slot] = Some(0);
                    }
                    self.rotation = 0;
                    self.out = true;
                    return false;
                }
                _ => {
                    self.frame = 0;
                    self.step = -self.step;
                    self.mode = 1;
                }
            }
        }
        true
    }

    /// The frames the task is still on `gVisualTasks` after its creation
    /// frame: one call a frame, `max(args[0], 1) * legs` calls in all, the
    /// first of them the creation frame's own.
    pub(in crate::move_anim) fn lifetime(&self) -> u32 {
        let legs = if self.mode == 2 { 2 } else { 1 };
        (self.frames.max(1) as u32) * legs - 1
    }
}

/// AnimTask_ElectricBolt emits an uncounted segment on alternate callbacks.
#[derive(Clone, Copy, Debug)]
pub(in crate::move_anim) struct ElectricBolt {
    pub(in crate::move_anim) state: u8,
    pub(in crate::move_anim) x: i16,
    pub(in crate::move_anim) y: i16,
    pub(in crate::move_anim) wide: bool,
}

impl ElectricBolt {
    pub(in crate::move_anim) fn step(&mut self, sprites: &mut Vec<AnimSprite>) -> bool {
        if self.state == 10 { return false; }
        if self.state % 2 == 0 {
            let index = self.state / 2;
            let pattern = i32::from(index % 4);
            let tile = if self.wide { 8 + pattern * 4 } else { pattern };
            sprites.push(AnimSprite {
                template: "sElectricBoltSegmentSpriteTemplate".into(), kind: SpriteKind::Particle,
                side: ANIM_TARGET, anchor_override: None, x: self.x,
                y: self.y + 16 * (i16::from(index) + 1),
                age: 0, subpriority: 2, oam_priority: ANIM_OAM_PRIORITY, oam_order: usize::MAX, sprite_palette_rotation: 0,
                tag: 0, variant: 0, flip: (false, false), affine: None,
                machine: SpriteMachine::ElectricBoltSegment { tile, wide: self.wide, ticks: 1 },
                counted: false, default_lifetime: false,
            });
        }
        self.state += 1;
        true
    }
}

/// life is known at spawn (BlendBattleAnimPal, ScaleMonAndRestore, SwayMon,
/// RotateMonSpriteToSide, BlendMonInAndOut) plus the
/// fallback default; `ColorCycle` drives the fade singleton per cycle.
#[derive(Clone,Debug)]
pub(crate) struct MinimizeClone {pub matrix:i32,pub offset:[i32;2],pub subpriority:i32,pub remaining:u8,pub serial:u32}
#[derive(Clone,Debug)]
pub(crate) struct MinimizeAnimation {
    pub actor: usize, pub matrix: i32, pub clones: Vec<MinimizeClone>,
    pub phase: u8, pub counter: u8, pub cycles: u8, pub born: u32,
    pub(super) height: i32, pub(super) base_subpriority: i32,
}
impl MinimizeAnimation {
    pub(in crate::move_anim) fn children(&mut self) {self.clones.retain_mut(|c|{c.remaining-=1;c.remaining!=0});}
    pub(in crate::move_anim) fn scale(&mut self,b:&mut BattlerAnchor,value:i32) {self.matrix=value;let displayed=((self.height<<8)/value).min(128);b.y2=(self.height-displayed)/2;}
    pub(in crate::move_anim) fn step(&mut self,b:&mut BattlerAnchor)->bool {
        match self.phase {
            0=>{
                if matches!(self.counter,0|3|6) {
                    self.clones.push(MinimizeClone {matrix:self.matrix,offset:[b.x2,b.y2],subpriority:self.base_subpriority-(self.counter/3) as i32,remaining:16,serial:self.born});self.born+=1;
                }
                self.counter+=1;self.scale(b,self.matrix+40);
                if self.counter==32 {self.cycles+=1;self.phase=1;}
            }
            1=>{if self.clones.is_empty() {self.counter=0;if self.cycles==3 {self.phase=3;}else{self.scale(b,256);self.phase=2;}}},
            2=>self.phase=0,
            3=>{self.counter+=1;if self.counter>32 {self.counter=0;self.phase=4;}},
            4=>{self.counter+=2;self.scale(b,self.matrix-80);if self.counter==32 {self.counter=0;self.phase=5;}},
            _=>return false,
        }
        true
    }
}

#[derive(Clone,Copy,Debug)]
pub(crate) struct StatChangeMask {pub actor:usize,pub higher_partner:Option<usize>,pub down:bool,pub stat:u8,pub sharp:bool,pub enabled:bool,pub scroll:[i16;2],pub alpha:u8}

#[derive(Clone, Copy)]
pub(in crate::move_anim) enum VideoWork {
    LoadWindow { resume: u32 },
    /// CB1 has finished uploading the BG. Its CB2 tail runs after VBlank.
    FinishBgLoad { frame: u32 },
    ClearWindow { resume: u32 },
}

/// Wind-up, stationary hold and horizontal thrust share one 8.8 accumulator.
/// The Y sine samples the previous angle. Its last sample survives the hold.
pub(super) struct WindUpLunge {
    pub slot: usize,
    elapsed: i32,
    wind: i32,
    thrust_start: i32,
    finish: i32,
    amplitude: i32,
    wind_dx: i32,
    thrust_dx: i32,
    x: i32,
}

impl WindUpLunge {
    pub(super) fn new(slot: usize, wind_by: [i32; 2], wind: i32, wait: i32, thrust_by: i32, thrust: i32) -> Self {
        let facing = if slot & 1 == 0 { 1 } else { -1 };
        Self {
            slot, elapsed: 0, wind, thrust_start: wind + wait,
            finish: wind + wait + thrust, amplitude: wind_by[1],
            wind_dx: (facing * wind_by[0] << 8) / wind.max(1),
            thrust_dx: (facing * thrust_by << 8) / thrust.max(1), x: 0,
        }
    }

    pub(super) fn step(&mut self, mon: &mut BattlerAnchor) -> bool {
        if self.elapsed < self.wind {
            self.x += self.wind_dx;
            let phase = (self.elapsed * (0x8000 / self.wind)) >> 8;
            mon.y2 = firered_data::trig::sin_scaled(phase as u8, self.amplitude);
        } else if self.elapsed >= self.thrust_start {
            self.x += self.thrust_dx;
        }
        mon.x2 = self.x >> 8;
        self.elapsed += 1;
        self.elapsed < self.finish
    }
}

pub(super) fn slide_off_screen(mon: &mut BattlerAnchor, speed: i32) -> bool {
    mon.x2 += speed;
    (-32..=DISPLAY_WIDTH + 32).contains(&(mon.x + mon.x2))
}

pub(in crate::move_anim) enum TaskMachine {
    WindUpLunge(WindUpLunge),
    Extra(Box<extra_tasks::ExtraTask>),
    MonTrace(mon_trace::MonTrace),
    TrainerBallWait,
    Sway(safari::Sway),
    Conversion2Alpha(conversion2::Alpha),
    Castform,
    Minimize,
    StatsChange {phase:u8,counter:u16,held:u16},
    MetallicShine,
    CureBubbles,
    SurfWave,
    BattlerAffine(battler_affine::Scaling),
    PsychicPalette { counter:u8, rotate_base:bool },
    SlidingBg { velocity:[i16;2], accumulator:[i16;2], stop:i16 },
    BattlePal(battle_palette::BattlePaletteTask),
    SpritePaletteCycle(battle_palette::PaletteCycle),
    RolePlay { phase: u8, counter: u16, distortions: u8 },
    /// battle_anim_psychic.c:847: twelve emissions, seven callbacks apart;
    /// then eighteen callbacks holding the last orb's uncounted sprite life.
    SkillSwap { counter: i16, emitted: usize, tail: bool, role: i32,
        start: (i32, i32), dest: (i32, i32), origin: (i32, i32), amplitude: i32 },
    /// battle_anim_mons.c:1628: ++counter >= delay (not delay+1).
    BlendMon(battle_palette::MonBlend),
    SubstituteFade {state:u8,counter:u8,amount:u8},
    SubstituteSwap {state:u8,load_mon:bool,player:bool},
    MonToSubstitute {phase:u8,count:u8,xscale:i32,yscale:i32,velocity:i32},
    Shake(ShakeMon),
    /// `AnimTask_Splash`: the MUD_SPORT hop (see [`SplashMon`]).
    Splash(SplashMon),
    /// `AnimTask_TranslateMonElliptical*`: the mon's picture on an ellipse
    /// (see [`Elliptical`]).
    Elliptical(Elliptical),
    /// AnimTask_HorizontalShake: the terrain / battler shake (M877).
    HorizontalShake(HorizontalShake),
    /// `AnimTask_ShakeBattleTerrain`: ROCK_TOMB/BLAST_BURN/HYPER_VOICE's
    /// terrain-only shake (see [`ShakeBattleTerrain`]).
    ShakeBattleTerrain(ShakeBattleTerrain),
    /// `AnimTask_RotateMonToSideAndRestore`: PECK's tilt (see
    /// [`RotateMonToSide`]).
    RotateMonToSide(RotateMonToSide),
    /// `AnimTask_ElectricBolt`: THUNDER_SHOCK/THUNDER_WAVE/THUNDER_BOLT's
    /// falling bolt (see [`ElectricBolt`]).
    ElectricBolt(ElectricBolt),
    /// AnimTask_BlendColorCycle family: the init Begin(0→target) already
    /// ran; `cycles_left` loop begins alternate initial/target, the last
    /// one targeting 0 (tNumBlends == 1).
    ColorCycle {
        by_tag: bool,
        cycles_left: u32,
        restore: bool,
        initial: i32,
        target: i32,
        delay: i32,
        /// The `F_PAL_*` selector and `blendColor` every cycle's
        /// `BeginNormalPaletteFade` carries (M875).
        selector: i32,
        color: i32,
    },
    Fixed { total: u32, age: u32 },
    /// AnimTask_SlideOffScreen: slides args[0]'s battler by `speed` px a
    /// frame (writing its x2) and destroys the task once the sprite leaves
    /// the screen — x + x2 outside [-32, DISPLAY_WIDTH + 32]
    /// (battle_anim_mon_movement.c:626-672).
    SlideOffScreen { side: i32, speed: i32 },
    /// AnimTask_EruptionLaunchRocks (src/battle_anim_fire.c:754-875): the
    /// attacker squashes up (32 frames), holds (5), narrows (6), launches
    /// seven rocks, shakes (24) and squashes back (8), then waits for every
    /// rock to leave the screen.  `side` is the attacker's B_SIDE_PLAYER.
    EruptionLaunchRocks(eruption::Launch),
    /// AnimTask_HardwarePaletteFade: the init arms the hardware fade
    /// singleton, and the task destroys itself on the first step that finds
    /// it idle (battle_anim_utility_funcs.c:213-227).
    HardwareFade,
    /// AnimTask_VoltTackleBolt (battle_anim_electric.c:985-1056): fires a
    /// pair of bolts a frame along the attacker→target axis until the head
    /// crosses the target, then waits for the live bolts to die.
    VoltTackleBolt {
        state: u8,
        /// data[1]: +1 / -1, which way the head advances.
        sign: i32,
        /// data[2]: the "one pair a frame" gate.
        gate: i32,
        /// data[3]: the bolt head's x, data[4] the target x, data[5] the y.
        x3: i32,
        x4: i32,
        x5: i32,
        /// data[6]: the bolt's animation phase, cycling 0..3.
        x6: i32,
        anchor: (i32, i32),
    },
}

impl TaskMachine {
    /// One task run; returns false when DestroyAnimVisualTask fired.
    pub(in crate::move_anim) fn step(&mut self, ctx: &mut AnimCtx) -> bool {
        match self {
            TaskMachine::Extra(task) => task.step(ctx),
            TaskMachine::TrainerBallWait => ctx.trainer_ball.as_ref().is_some_and(|b| b.wait_task()),
            TaskMachine::Sway(sway) => {
                let mon = &mut ctx.battlers[sway.slot];
                let alive = sway.step(mon);
                if let Some(state) = ctx.safari.as_mut() {state.last_sway = Some(sway.projection(mon, alive));}
                alive
            }
            TaskMachine::Conversion2Alpha(alpha) => {
                if let Some((eva,evb)) = alpha.step() {
                    *ctx.blend_eva = Some(eva); *ctx.blend_evb = Some(evb);
                }
                !alpha.finished
            }
            TaskMachine::MetallicShine => {
                let metal = ctx.metal.as_mut().expect("scrolling lines BG1 task");
                if metal.falling && metal.age == 64 {
                    // The fourth pass ends in a VRAM clear. Curse destroys
                    // the task as soon as the interrupted callback resumes.
                    *ctx.metal = None;
                    return false;
                }
                metal.age += 1;
                if metal.age == 64 {
                    if metal.restore {
                        ctx.gray[metal.actor] = false;
                        ctx.mon_palette_blend[metal.actor] = None;
                    }
                    // Clearing the window and resetting the character base
                    // takes one additional VBlank for the falling lines.
                    let delay = if metal.falling { 4 } else { 3 };
                    *ctx.video_work = Some(VideoWork::ClearWindow { resume: ctx.frame + delay });
                }
                if metal.age == 96 {
                    *ctx.metal = None;
                    return false;
                }
                true
            }
            TaskMachine::BattlerAffine(task) => {
                let id = task.slot;
                let alive = task.step(&mut ctx.battlers[id], &mut ctx.picture_matrix[id], &mut ctx.shakes[id]);
                if !alive && task.hides_on_finish() { ctx.hidden[id] = true; }
                alive
            }
            TaskMachine::SurfWave => {
                let wave = ctx.surf.as_mut().expect("surf BG1 owner");
                match wave.age {
                    133 => {
                        // Step2 clears BG1 and BG2 with InitBattleAnimBg. The
                        // two clears hold four VBlanks before its final callback.
                        wave.age += 1;
                        *ctx.video_work = Some(VideoWork::ClearWindow { resume: ctx.frame + 5 });
                    }
                    134 => { *ctx.surf = None; return false; }
                    _ => wave.age += 1,
                }
                true
            }
            TaskMachine::CureBubbles => {
                let mask = ctx.cure.as_mut().expect("scrolling BG1 task");
                if mask.age == 90 {
                    *ctx.cure = None;
                    return false;
                }
                mask.age += 1;
                if mask.age == 90 {
                    // ResetBattleAnimBg runs across two VBlanks inside the
                    // final callback before DestroyAnimVisualTask releases the count.
                    *ctx.video_work = Some(VideoWork::ClearWindow { resume: ctx.frame + 2 });
                }
                true
            }
            TaskMachine::MonTrace(trace) => trace.run_task(ctx.battlers, ctx.shakes),
            TaskMachine::Minimize=>{
                let view=ctx.minimize.as_mut().expect("minimize owner");let actor=view.actor;
                if !view.step(&mut ctx.battlers[actor]) {*ctx.minimize=None;return false;}true
            }
            TaskMachine::Castform => ctx.form_change.as_mut().expect("Castform graphics task").step(),
            TaskMachine::StatsChange {phase,counter,held} => {
                let mask=ctx.stat_change.as_mut().expect("stat change mask owner");
                if *phase==1 {*phase=2;return true;}
                if *phase==2 {
                    mask.enabled=true;mask.scroll=[if mask.down {64}else{0},0];
                    let palette=firered_data::battle_bg::stat_change_mask_palette(mask.stat);
                    ctx.raw_bg_base[8]=Some(palette);ctx.raw_bg_faded[8]=Some(palette);ctx.bg_palette_blend[8]=None;
                    ctx.sfx.push(SfxEvent {frame:ctx.frame,song:if mask.down {238}else{232},pan:if mask.actor&1==0 {-64}else{64}});
                    *phase=3;return true;
                }
                mask.scroll[1]=mask.scroll[1].wrapping_add(if mask.down {-3}else{3});
                match *phase {
                    3=>{let old=*counter;*counter+=1;if old>0 {*counter=0;mask.alpha+=1;if mask.alpha==if mask.sharp {13}else{10} {*phase=4;}}},
                    4=>{*held+=1;if *held==if mask.sharp {30}else{20} {*phase=5;}},
                    5=>{let old=*counter;*counter+=1;if old>0 {*counter=0;mask.alpha-=1;if mask.alpha==0 {mask.enabled=false;*phase=6;}}},
                    _=>{*ctx.stat_change=None;return false;}
                }
                true
            }
            TaskMachine::SlidingBg {velocity,accumulator,stop} => {
                for axis in 0..2 {
                    accumulator[axis]=accumulator[axis].wrapping_add(velocity[axis]);
                    ctx.bg_scroll[axis]=ctx.bg_scroll[axis].wrapping_add(accumulator[axis]>>8);
                    accumulator[axis]&=0xFF;
                }
                if *ctx.arg7 as i16==*stop {
                    *ctx.bg_scroll=[0;2];*ctx.bg_small_screen=false;return false;
                }
                true
            }
            TaskMachine::PsychicPalette {counter,rotate_base} => {
                *counter+=1;
                if *counter==4 {
                    *counter=0;
                    if let Some(palette)=ctx.raw_bg_faded[2].as_mut() {palette[1..12].rotate_right(1);}
                    if *rotate_base {if let Some(palette)=ctx.raw_bg_base[2].as_mut() {palette[1..12].rotate_right(1);}}
                }
                (*ctx.arg7 as u16)!=0xFFFF
            }
            TaskMachine::SpritePaletteCycle(cycle) => cycle.step(ctx.sprite_palette_rotation),
            TaskMachine::BattlePal(task) => task.step(ctx.bg_palette_blend, ctx.mon_palette_blend,
                                                      ctx.raw_bg_base, ctx.raw_bg_faded, ctx.tag_palette),
            TaskMachine::RolePlay { phase, counter, distortions } => {
                if *phase == 2 {
                    *ctx.role_play = None; *ctx.blend_eva = None; *ctx.blend_evb = None;
                    return false;
                }
                if let Some(picture) = ctx.role_play.as_mut() {
                    if *phase == 0 {
                        let old = *counter; *counter += 1;
                        if old > 1 {
                            *counter = 0; picture.alpha += 1;
                            *ctx.blend_eva = Some(picture.alpha); *ctx.blend_evb = Some(16-picture.alpha);
                            if picture.alpha == 10 { *phase = 1; }
                        }
                    } else {
                        picture.x_scale -= 16; picture.y_scale += 128;
                        picture.double_size = true; *distortions += 1;
                        if *distortions == 9 { *ctx.role_play = None; *phase = 2; }
                    }
                }
                true
            }
            TaskMachine::SkillSwap { counter, emitted, tail, role, start, dest, origin, amplitude } => {
                *counter = counter.wrapping_add(1);
                if *tail { return *counter <= 17; }
                if *counter > 6 {
                    *counter = 0;
                    let variant = *emitted & 3;
                    let template = "sSkillSwapOrbSpriteTemplate";
        let affine = firered_data::move_anim_gfx::MoveAnimGfx::shared()
                        .template(template).and_then(|t| t.affine.as_ref())
                        .and_then(|table| table.variants.get(variant))
                        .map(|ops| AffineAnim::new_variant(ops.clone(), variant));
                    ctx.spawned.push(AnimSprite {
                        template: template.into(), kind: SpriteKind::Particle, side: *role,
                        x: (start.0-origin.0) as i16, y: (start.1-origin.1) as i16,
                        anchor_override: None, tag: 0, variant: 0, flip: (false, false),
                        subpriority: 0, oam_priority: ANIM_OAM_PRIORITY, oam_order: usize::MAX, sprite_palette_rotation: 0, age: 0,
                        machine: SpriteMachine::SkillSwapOrb(ArcFlight {
                            flight: LinearFlight::new(16, *start, *dest),
                            amplitude: *amplitude, angle_step: 0x8000/16, angle: 0,
                        }),
                        default_lifetime: false, affine, counted: false,
                    });
                    *emitted += 1;
                    if *emitted == 12 { *tail = true; }
                }
                true
            }
            TaskMachine::BlendMon(blend) => blend.step(ctx.mon_palette_blend),
            TaskMachine::MonToSubstitute {phase,count,xscale,yscale,velocity}=>{
                let id=ctx.attacker_slot;let a=&mut ctx.battlers[id];
                match *phase {
                    0=>{*xscale=256;*yscale=256;*phase=1;}
                    1=>{
                        ctx.picture_matrix[id] = Some(substitute_scale(count, xscale, yscale));
                        if *count==9 {ctx.picture_matrix[id]=None;ctx.picture_alpha[id]=0;*phase=2;}
                    }
                    2=>{ctx.substitute_picture[id]=Some(true);*velocity=0;*phase=3;}
                    3=>{a.y2=-200;a.x2=200;ctx.picture_alpha[id]=16;*phase=4;}
                    4=>{
                        *velocity+=112;a.y2+=*velocity>>8;
                        if a.y+if id&1==0 {17}else{16}+a.y2>=-32 {a.x2=0;}
                        a.y2=a.y2.min(0);
                        if a.y2==0 {
                            ctx.emit_se(118, if id & 1 == 0 { -64 } else { 63 });
                            *velocity-=0x800;*phase=5;
                        }
                    }
                    5=>{*velocity=(*velocity-112).max(0);a.y2-=*velocity>>8;if *velocity==0 {*phase=6;}}
                    _=>{
                        *velocity+=112;a.y2=(a.y2+(*velocity>>8)).min(0);
                        if a.y2 == 0 {
                            ctx.emit_se(118, if id & 1 == 0 { -64 } else { 63 });
                            return false;
                        }
                    }
                }
                true
            }
            TaskMachine::SubstituteFade {state,counter,amount}=>{
                let id=ctx.attacker_slot;
                match *state {
                    0=>{ctx.picture_alpha[id]=16;*state=1;true}
                    1=>{
                        let old=*counter;*counter+=1;
                        if old>1 {*counter=0;*amount+=1;ctx.picture_alpha[id]=16-*amount;if *amount==16 {*state=2;}}
                        true
                    }
                    _=>{ctx.picture_alpha[id]=0;false}
                }
            }
            TaskMachine::SubstituteSwap {state,load_mon,player} => {
                let id=ctx.attacker_slot;
                match *state {
                    0=>{
                        let a=&mut ctx.battlers[id];a.x2+=if *player {-5} else {5};
                        // Native x is u32: the negative player boundary wraps.
                        if (a.x+a.x2+32) as u32>304 {*state=1;}
                        true
                    }
                    1=>{ctx.substitute_picture[id]=Some(!*load_mon);ctx.picture_alpha[id]=16;*state=2;true}
                    _=>{
                        let a=&mut ctx.battlers[id];a.x2+=if *player {5} else {-5};
                        if (*player && a.x2>=0) || (!*player && a.x2<=0) {a.x2=0;false} else {true}
                    }
                }
            }
            TaskMachine::Shake(shake) => shake.step(ctx.shakes),
            TaskMachine::Splash(splash) => splash.step(ctx.shakes, ctx.battlers, ctx.picture_matrix),
            TaskMachine::Elliptical(ellipse) => ellipse.step(ctx.shakes),
            TaskMachine::HorizontalShake(shake) => shake.step(ctx),
            TaskMachine::ShakeBattleTerrain(shake) => shake.step(),
            TaskMachine::RotateMonToSide(rot) => rot.step(ctx.shakes, ctx.sprite_rot),
            TaskMachine::ElectricBolt(bolt) => bolt.step(ctx.spawned),
            TaskMachine::EruptionLaunchRocks(task) => task.step(ctx),
            TaskMachine::VoltTackleBolt {
                state,
                sign,
                gate,
                x3,
                x4,
                x5,
                x6,
                anchor,
            } => {
                if *state == 1 {
                    *gate += 1;
                    if *gate > 0 {
                        *gate = 0;
                        // CreateVoltTackleBolt twice: the head advances 16px
                        // a call and the pair stops as soon as it crosses.
                        if create_volt_tackle_bolt(ctx, *sign, x3, *x4, *x5, *anchor, x6)
                            || create_volt_tackle_bolt(ctx, *sign, x3, *x4, *x5, *anchor, x6) {
                            *state = 2;
                        }
                    }
                } else if *ctx.awaited == 0 {
                    return false;
                }
                true
            }
            TaskMachine::Fixed { total, age } => {
                *age += 1;
                *age < *total
            }
            TaskMachine::HardwareFade => ctx
                .hw_fade
                .as_ref()
                .is_some_and(|f| f.active),
            TaskMachine::SlideOffScreen { side, speed } => slide_off_screen(ctx.anchor_mut(*side), *speed),
            TaskMachine::WindUpLunge(task) => task.step(&mut ctx.battlers[task.slot]),
            TaskMachine::ColorCycle {
                by_tag,
                cycles_left,
                restore,
                initial,
                target,
                delay,
                selector,
                color,
            } => {
                if ctx.fade_active() {
                    return true;
                }
                if *cycles_left == 0 {
                    return false;
                }
                let (from, to) = if *restore {
                    (*target, *initial)
                } else {
                    (*initial, *target)
                };
                let to = if *cycles_left == 1 { 0 } else { to };
                if *by_tag {
                    begin_tag_fade_range(ctx.fade, *selector, *delay, from, to, *color);
                } else {
                    begin_script_fade(ctx.fade, *selector, *delay, from, to, *color,
                        ctx.attacker_slot, ctx.target_slot, ctx.battler_count == 4);
                }
                *restore = !*restore;
                *cycles_left -= 1;
                true
            }
        }
    }
}

pub(in crate::move_anim) struct LiveTask {
    pub(in crate::move_anim) counted: bool,
    pub(in crate::move_anim) priority: u8,
    pub(in crate::move_anim) serial: u64,
    pub(in crate::move_anim) machine: TaskMachine,
    /// Counted lifetime estimate (observability; `Fixed` machines only).
    pub(in crate::move_anim) lifetime: u32,
    /// The `createvisualtask` symbol this task came from.
    pub(in crate::move_anim) name: String,
    /// Its lifetime came from the declared fallback constant.
    pub(in crate::move_anim) default_lifetime: bool,
}

/// Sound-task model: emits its remaining events on schedule, then destroys
/// itself (decrementing gAnimSoundTaskCount — what `waitsound`/`end` watch).
pub(in crate::move_anim) enum SoundTask {
    Play(TimedSound),
    Pan(sound_pan::Slide),
    FireBlast { tick: i32, from: i32, to: i32, ring: i32, burst: i32 },
}

pub(super) fn substitute_scale(count: &mut u8, sx: &mut i32, sy: &mut i32) -> (i32, i32, i32, i32) {
    *count += 1;
    *sx += 0x60;
    *sy -= 0xd;
    (*sx, 0, 0, *sy)
}

pub(in crate::move_anim) struct TimedSound {
    pub(in crate::move_anim) ticks_to_play: u8,
    pub(in crate::move_anim) wait: u8,
    pub(in crate::move_anim) remaining: u32,
    pub(in crate::move_anim) song: i32,
    pub(in crate::move_anim) pan: i32,
    /// LoopSEAdjustPanning changes the next cue's pan, not the mixer
    /// channel of a cue already in flight.
    pub(in crate::move_anim) slide: Option<sound_pan::Slide>,
}

impl TimedSound {
    pub(in crate::move_anim) fn step(&mut self, frame: u32) -> Option<SfxEvent> {
        let cue = if self.ticks_to_play == 0 && !self.done() {
            self.remaining -= 1;
            self.ticks_to_play = self.wait;
            Some(SfxEvent { frame, song: self.song, pan: self.pan })
        } else {
            self.ticks_to_play = self.ticks_to_play.saturating_sub(1);
            None
        };
        if let Some(slide) = &mut self.slide {
            let (active, pan) = slide.step();
            if let Some(pan) = pan { self.pan = i32::from(pan); }
            if !active { self.slide = None; }
        }
        cue
    }

    pub(in crate::move_anim) fn done(&self) -> bool {
        self.remaining == 0
    }
}

/// The decomp's gAnimScriptCallback function pointer, as a state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::move_anim) enum Callback {
    /// RunAnimScriptCommand.
    Run,
    /// WaitAnimFrameCount.
    WaitFrames,
}

