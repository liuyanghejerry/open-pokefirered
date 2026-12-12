use super::*;

const SIN_TIMER_STEP: i32 = 3;

// The particle spawner walks this pattern cyclically, without a random draw.
// Positions are relative to the battler's picture, even on the opponent side.
const CHARGE_POINTS: [(i16, i16); 16] = [
    (58, -60), (-56, -36), (8, -56), (-16, 56),
    (58, -10), (-58, 10), (48, -18), (-8, 56),
    (16, -56), (-58, -42), (58, 30), (-48, 40),
    (12, -48), (48, -12), (-56, 18), (48, 48),
];

const HAZE_BLENDS: [u8; 20] = [0, 1, 2, 2, 2, 2, 3, 4, 4, 4, 5, 6, 6, 6, 6, 7, 8, 8, 8, 9];
const MIST_BLENDS: [u8; 20] = [0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 3, 4, 4, 4, 4, 4, 5];
const HAIL_COORDS: [(i16, i16, u8, i8); 10] = [
    (100, 120, 0, 2),
    (85, 120, 0, 0),
    (242, 120, 1, 1),
    (66, 120, 2, 1),
    (182, 120, 3, 0),
    (60, 120, 0, 2),
    (214, 120, 1, 0),
    (113, 120, 0, 1),
    (210, 120, 3, 1),
    (38, 120, 2, 0),
];

fn q8_8_inv(y: i16) -> i16 {
    if y == 0 { 0 } else { (0x10000i32 / i32::from(y)) as i16 }
}

fn q8_8_mul(a: i16, b: i16) -> i16 {
    ((i32::from(a) * i32::from(b)) >> 8) as i16
}

fn keep_pan_in_range(pan: i16) -> i16 {
    pan.clamp(SOUND_PAN_ATTACKER as i16, SOUND_PAN_TARGET as i16)
}

fn calc_pan_increment(source: i16, target: i16, inc: i16) -> i16 {
    let mag = inc.abs();
    if source < target {
        mag
    } else if source > target {
        -mag
    } else {
        0
    }
}

/// Seven crossings around the picture. The next arc starts at the actual
/// fixed-point endpoint, including any lost fraction and the last sine term.
pub(super) struct LeafBlade {
    tick: u32,
    start: (i32, i32),
    origin: (i32, i32),
    corner: (i32, i32),
    sub: i32,
    path: ArcFlight,
}

impl LeafBlade {
    fn step(&mut self, ctx: &mut AnimCtx) -> bool {
        let t = self.tick;
        self.tick += 1;
        let leg = ((t + 1) / 18) as usize;
        let phase = (t + 1) % 18;
        // The last trail sprite blinks nine times. The task observes its
        // removal on the following callback, after the sprite phase.
        if t > 118 { return t < 136; }
        let (x, y) = self.corner;
        let (px, py) = self.origin;
        let end = [(-x, y), (0, 0), (-x, -y), (x, y), (0, 0), (-x, y), (px, py)][leg];
        if phase == 0 || t == 0 {
            self.path = ArcFlight::unstepped(10, self.start, end,
                if end.1 < self.start.1 { -8 } else { 8 });
        }
        // StartSpriteAnim changes the displayed tile on AnimateSprites,
        // one tick after the task has configured the next crossing.
        let image = if phase == 0 { leg - 1 } else { leg };
        let priority = self.sub + if matches!(image, 0 | 3 | 6) { -1 } else { 1 };
        let draw = |path: &ArcFlight, machine| {
            let at = ((self.start.0 + path.flight.x2) as i16, (self.start.1 + path.flight.y2) as i16);
            let mut leaf = AnimSprite::task_child("sLeafBladeSpriteTemplate", 10063, ANIM_TARGET,
                at, priority, machine);
            leaf.variant = image;
            leaf
        };
        if (1..=11).contains(&phase) {
            let parity = ((leg as u32 + phase - 1) & 1) as u8;
            ctx.spawned.push(draw(&self.path, SpriteMachine::LeafTrail { age: parity }));
            // OAM has already sampled the leading leaf at the same
            // location. Only the trail remains there next callback.
            self.path.step();
        } else {
            ctx.spawned.push(draw(&self.path, SpriteMachine::Fixed { total: 1, age: 0 }));
        }
        if phase == 17 {
            self.start.0 += self.path.flight.x2;
            self.start.1 += self.path.flight.y2;
        }
        true
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Sandstorm {
    tick: u8,
    reverse: bool,
    pub tint: Option<([i32; 3], u8)>,
}

impl Sandstorm {
    pub(crate) fn layer(self) -> Option<(i32, i32, u32)> {
        let age = self.tick.saturating_sub(1);
        let alpha = if age < 133 {
            (age / 4).min(7)
        } else {
            // Heat Wave's target task changes which register writes make VBlank.
            let early = if self.tint.is_some() {
                matches!(age, 140 | 144 | 148 | 152)
            } else { age == 156 };
            6u8.saturating_sub((age + u8::from(early) - 133) / 4)
        };
        let dx = if self.reverse { 6 } else { -6 };
        (alpha > 0).then_some((dx * i32::from(age), -i32::from(age), u32::from(alpha)))
    }
}

pub(in crate::move_anim) enum ExtraTask {
    Sandstorm(Sandstorm),
    HeatWave { slot: usize, paired: bool, tick: i32 },
    Calls { left: u32 },
    MagicalLeaf { tick: u16 },
    SkyUppercut { delay: i32, dx: i16 },
    SeismicTossRise { tick: i16 },
    SeismicTossShake { base: i16, phase: u8 },
    SpeedImpact { slot: usize, tick: i32, dir: i32 },
    SpeedDust { tick: u32, base_y: i16 },
    SpeedReappear { slot: usize, tick: u8 },
    InvisibleUntilSignal { slot: usize },
    RockMon { slot: usize, tick: i32, span: i32, cycles: i32 },
    ShakeAndSink { slot: usize, tick: i32, amplitude: i32, period: i32, speed: i32, length: i32 },
    PainSplit { slot: usize, tick: u8, tilt: i32 },
    FissureBg { stop: i16 },
    GrowAndGrayscale { slot: usize, left: u8 },
    FakeOut { tick: u8 },
    Sketch { tick: u32, duration: u32, bottom: i32 },
    ShrinkTargetCopy {
        slot: usize,
        is_player: bool,
        height: i32,
        speed: i16,
        steps_left: i16,
        acc: i16,
        scale: i16,
        phase: u8,
    },
    ConversionAlpha { tick: u8, alpha: u8, phase: u8 },
    StartSinTimer { left: i16 },
    AdjustPan { cur: i16, target: i16, inc: i16, wait: i16, timer: i16 },
    Raindrops { tick: i16, interval: i16, total: i16, origin: (i16, i16) },
    Withdraw { slot: usize, player: bool, d0: i32, phase: u8, hold: u8 },
    CurseBlackBg { step: u8 },
    Flash { tick: u8 },
    FrozenIceCube { tick: u8 },
    OdorSleuth { tick: u8 },
    Nightmare { tick: u8 },
    NightShade { tick: u32, hold: u32, slot: usize },
    Teleport { tick: u8, slot: usize, height: i32 },
    GrudgeFlames { tick: u8, dy: i16 },
    Flail(battler_affine::Flail),
    SquishAndSweat { tick: u32, cycles: u32, side: i32, slot: usize, height: i32 },
    SmellingSalts { tick: u32, cycles: u32, slot: usize, height: i32 },
    FacadeBlend { tick: u32, duration: u32, slot: usize },
    ImprisonOrbs { tick: u8 },
    FlashAnimTag {
        tag: i32,
        timer: i16,
        delay_flags: i16,
        flashes_left: i16,
        color1: i32,
        amt1: i32,
        color2: i32,
        amt2: i32,
        phase: u8,
    },
    MoonlightEndFade { phase: u8, timer: i16, step: i16 },
    MorningSun { phase: u8, alpha: i16, uploaded: u8, beam: u8, delay: u8, pan: i32 },
    DrillPeckSplats { angle: i16 },
    AirCutter {
        phase: u8,
        timer: i16,
        delay: i16,
        spawned_count: u8,
        pan: i32,
        child_timers: Vec<i16>,
        wave: AirWave,
    },
    ElectricCharging {
        side: i32,
        point: usize,
        left_to_spawn: i16,
        timer: i16,
        interval: i16,
        stage: i16,
        stage_count: i16,
        stage_limit: i16,
        children: Vec<i16>,
    },
    ShockWaveBolt {
        start_y: i16,
        stride: i16,
        state: u8,
        timer: i16,
        leg: i16,
        y: i16,
        target_y: i16,
        dir: i16,
        tile: i16,
        hold: i16,
        pan: i16,
        pan_step: i16,
        children: Vec<i16>,
    },
    ShockWaveLightning {
        anchor_y: i16,
        state: u8,
        timer: i16,
        y: i16,
        end_y: i16,
        children: Vec<i16>,
    },
    Rollout {
        state: u8,
        slot: usize,
        counter: i16,
        hold: i16,
        steps_left: i16,
        dirt_interval: i16,
        dx: i16,
        dy: i16,
        acc_x: i16,
        acc_y: i16,
        pan: i16,
        pan_step: i16,
        rollout_val: u8,
        start_y: i16,
        elapsed: i16,
        right: bool,
        children: Vec<i16>,
    },
    Torment {
        state: u8,
        slot: usize,
        height: i32,
        count: u8,
        wait: i16,
        aff_step: u8,
        xscale: i16,
        yscale: i16,
        pan: i32,
        bubbles_timer: i16,
    },
    LeafBlade(LeafBlade),
    Hail {
        state: u8,
        wait: i16,
        sub: u8,
        idx: usize,
        delay: i16,
        vis: [bool; 4],
        coords: [(i16, i16); 4],
        sizes: [(i16, i16); 4],
        double: bool,
        origin: (i16, i16),
    },
    WaterSport(water::Sport),
    WaterSpoutLaunch(water::Launch),
    WaterSpoutRain(water::Rain),
    DigDown {
        slot: usize,
        state: u8,
        sine_idx: u8,
        rise: i16,
        sub: i16,
    },
    PatternShake { slot: usize, tick: u16, total: u16, vertical: bool, alternate: bool },
    ShakeTargetPowerDmg {
        slot: usize,
        timer: i32,
        delay: i32,
        left: i32,
        phase: i32,
        base_x: i32,
        shake_x: bool,
        shake_y: bool,
        x_pos: i32,
        x_neg: i32,
        y_amp: i32,
    },
    ScaleMonAndRestore {
        slot: usize,
        dx: i16,
        dy: i16,
        left: i16,
        orig: i16,
        sx: i16,
        sy: i16,
        obj_mode: u8,
    },
    ExtrasensoryDistortion {
        step: i16,
        shift: u8,
        base_idx: i16,
        y_start: i16,
        y_end: i16,
        state: u8,
        timer: i16,
    },
    TransparentClone {
        species: String,
        back: bool,
        x: i32,
        y: i32,
        height: i32,
        priority: i32,
        state: u8,
        d1: i16,
    },
    VoltTackleReappear {
        slot: usize,
        state: u8,
        timer: i16,
        blinks: i16,
        x2: i16,
        step_x: i16,
    },
    Barrage { tick: u8, arc: ArcFlight },
    HelpingHand { tick: i32, slot: usize },
    ScaryFace { tick: u8 },
    Fog { tick: u8, mist: bool, reverse: bool },
    Memento(mon_trace::Memento),
    SpiteShadow { tick: u8, slot: usize },
    DragonWave { top: i32, tick: i32 },
    RapidSpin { tick: i32, duration: i32, top: i32, bottom: i32, step: i32, reveal: bool },
    AttackerFade { slot: usize, tick: i32, period: i32, entering: bool, camouflage: bool },
    AcidArmor { slot: usize, bottom: i32, tick: i32 },
    PulseTag { tick: i32, tag: i32, color: [i32; 3], amplitude: i32, delay: i32, total: i32 },
    DoubleTeam { slot: usize, tick: u8, angle: u8, offsets: [i32; 2] },
    TeeterDance { slot: usize, tick: i32 },
    Thrash { slot: usize, tick: i32 },
    GlareEyeDots { tick: u8, origin: (i32, i32), delta: (i32, i32) },
    HeartsBackground {
        phase: u8,
        timer: u8,
        alpha: u8,
    },
}

pub(super) fn dragon_wave(rows: &mut [i16; 112], top: i32, tick: i32) {
    let amp = (tick / 2).min(3).min((74 - tick) / 2);
    for row in top.max(0)..=(top + 64).min(111) {
        let phase = (9 * (tick - 1) + 8 * (row - top)) as u8;
        rows[row as usize] = firered_data::trig::sin_scaled(phase, 2 * amp) as i16;
    }
}

impl ExtraTask {
    pub(super) fn fog(&self) -> Option<(i32, u32, u32)> {
        let Self::Fog { tick, mist, reverse } = *self else { return None };
        let age = tick.saturating_sub(1);
        let dx = if reverse { i32::from(age) } else { -i32::from(age) };
        let (eva, evb) = if mist && age < 104 {
            let a = MIST_BLENDS[usize::from(age.min(19))];
            (a, 16.min(17 - a))
        } else if mist {
            let a = 4u8.saturating_sub((age - 104) / 4);
            (a, 16 - a)
        } else if age < 161 {
            let a = HAZE_BLENDS[usize::from((age / 4).min(19))];
            (a, 16 - a)
        } else {
            let early = u8::from((172..=184).contains(&age));
            let a = 8u8.saturating_sub((age + early - 161) / 4);
            (a, 16 - a)
        };
        (eva != 0).then_some((dx, u32::from(eva), u32::from(evb)))
    }

    /// The pattern is stored in the task. Its amplitude comes from the
    /// current argument array each time the callback writes the offset.
    pub(super) fn pattern_offset(tick: u16, alternate: bool, vertical: bool, strength: i32) -> [i32; 2] {
        const PATTERNS: [[i32; 10]; 2] = [
            [-1, -1, 0, 1, 1, 0, 0, -1, -1, 1],
            [-1, 0, 1, 0, -1, 1, 0, -1, 0, 1],
        ];
        let value = PATTERNS[usize::from(alternate)][usize::from(tick % 10)] * strength;
        if vertical { [0, value.abs()] } else { [value, 0] }
    }

    pub(in crate::move_anim) fn step(&mut self, ctx: &mut AnimCtx) -> bool {
        match self {
            ExtraTask::HelpingHand { tick, slot } => {
                *tick += 1;
                let dx = match *tick {
                    14..=39 => (18 - 3 * (((*tick - 14) % 14) - 5).abs()).max(0),
                    42..=50 => (41 - *tick).max(-3),
                    51..=60 => 17 - 4 * (*tick - 55).abs(),
                    _ => 0,
                };
                ctx.battlers[*slot].x2 = if *slot & 1 == 0 { dx } else { -dx };
                *tick < 61
            }
            ExtraTask::GlareEyeDots { tick, origin, delta } => {
                *tick += 1;
                if *tick <= 52 && *tick % 4 == 0 {
                    // Twelve interpolated points, followed by one at the
                    // exact target. The last two can be a pixel apart.
                    let index = i32::from(*tick / 4 - 1);
                    let lerp = |offset: i32, distance: i32| -> i16 {
                        let step = if index == 12 { distance } else { ((distance * 256 / 11) * index) >> 8 };
                        (offset + step) as i16
                    };
                    let x = lerp(origin.0, delta.0);
                    let y = lerp(origin.1, delta.1);
                    for d in [-3, 3] {
                        ctx.spawned.push(AnimSprite::task_child("sGlareEyeDotSpriteTemplate", 10248,
                            ANIM_ATTACKER, (x + d, y + d), 35, SpriteMachine::Fixed { total: 37, age: 0 }));
                    }
                }
                *tick < 52 + 37
            }
            ExtraTask::DragonWave { top, tick } => {
                *tick += 1;
                if *tick >= 74 {
                    *ctx.scanline_dx = None;
                    return *tick < 75;
                }
                let rows = ctx.scanline_dx.get_or_insert_with(|| Box::new([0; 112]));
                dragon_wave(rows, *top, *tick);
                true
            }
            ExtraTask::RapidSpin { tick, duration, top, bottom, step, reveal } => {
                *tick += 1;
                // Two boundaries sweep upwards eight callbacks apart. The
                // strip between them flickers, alternating every two ticks.
                // Both DMA buffers receive the write before the next scan.
                let visible = *tick + 1;
                let start = (*bottom - visible * *step).max(*top);
                let end = (*bottom - (visible - 8).max(0) * *step).max(*top);
                let rows = ctx.scanline_dx.get_or_insert_with(|| Box::new([0; 112]));
                for (y, dx) in rows.iter_mut().enumerate() {
                    let y = y as i32;
                    let show = if y < start { !*reveal } else if y < end { visible & 2 != 0 } else { *reveal };
                    *dx = if show { 0 } else { 240 };
                }
                if *tick < *duration { return true; }
                if *reveal { *ctx.scanline_dx = None; }
                false
            }
            ExtraTask::AttackerFade { slot, tick, period, entering, camouflage } => {
                *tick += 1;
                // The alpha registers are sampled separately from OAM. A
                // write that completes before the upload appears one frame early.
                let early = match (*camouflage, *entering) {
                    (true, false) => matches!(*tick, 49..=69 | 79),
                    (true, true) => !matches!(*tick, 3 | 13),
                    (false, true) => (3..=9).contains(tick),
                    _ => false,
                };
                let level = ((*tick + i32::from(early)) / *period).min(16) as u8;
                ctx.picture_alpha[*slot] = if *entering { level } else { 16 - level };
                *tick < 16 * *period
            }
            ExtraTask::AcidArmor { tick, .. } => {
                *tick += 1;
                *tick < 109
            }
            ExtraTask::PulseTag { tick, tag, color, amplitude, delay, total } => {
                *tick += 1;
                let phase = (*tick / *delay) % (2 * *amplitude);
                let value = *amplitude - (phase - *amplitude).abs();
                ctx.tag_palette.pending = (value > 0).then_some((*tag, value as u8, *color));
                *tick < *total
            }
            ExtraTask::DoubleTeam { tick, angle, offsets, .. } => {
                let envelope = firered_data::trig::sin_scaled((*tick + 1) / 2, 256);
                *angle = angle.wrapping_add((envelope / 13) as u8);
                *offsets = [*angle, angle.wrapping_add(128)].map(|a|
                    firered_data::trig::sin_scaled(a, envelope / 6));
                *tick += 1;
                *tick < 130
            }
            ExtraTask::Sandstorm(storm) => {
                storm.tick += 1;
                if storm.tick == 158 {
                    *ctx.video_work = Some(VideoWork::ClearWindow { resume: ctx.frame + 3 });
                }
                storm.tick < 159
            }
            ExtraTask::HeatWave { slot, paired, tick } => {
                *tick += 1;
                let x = match *tick {
                    1 => 2,
                    2..=16 => 2 * *tick + if *tick & 2 != 0 { 2 } else { -2 },
                    17..=112 => if (*tick - 16) / 5 % 2 == 0 { 30 } else { 34 },
                    113..=128 => 2 * (128 - *tick) + if (*tick - 113) & 2 != 0 { 2 } else { -2 },
                    _ => 0,
                };
                ctx.shakes[*slot][0] = if *slot & 1 == 0 { -x } else { x };
                if *paired { ctx.shakes[*slot ^ 2][0] = ctx.shakes[*slot][0]; }
                *tick <= 128
            }
            ExtraTask::TeeterDance { slot, tick } => {
                *tick += 1;
                ctx.shakes[*slot][0] = if *tick <= 160 {
                    // The fast wobble continues for one cycle after the large arc.
                    firered_data::trig::sin_scaled((*tick * 8) as u8, 8)
                        + firered_data::trig::sin_scaled(((*tick).min(128) * 2) as u8, 32)
                } else { 0 };
                *tick <= 160
            }
            ExtraTask::Thrash { slot, tick } => {
                *tick += 1;
                let phase = *tick % 28;
                let x = match phase {
                    0..=7 => phase,
                    8..=21 => 14 - phase,
                    _ => phase - 28,
                };
                let direction = if *slot & 1 == 0 { 4 } else { -4 };
                ctx.shakes[*slot] = [direction * x, (*tick / 3 & 1) * 2];
                *tick < 84
            }
            ExtraTask::Memento(shadow) => shadow.step(),
            ExtraTask::SpiteShadow { tick, .. } => {
                *tick += 1;
                *tick < 134
            }
            ExtraTask::Fog { tick, mist, .. } => {
                *tick += 1;
                let clear = if *mist { 121 } else { 194 };
                if *tick == clear {
                    *ctx.video_work = Some(VideoWork::ClearWindow { resume: ctx.frame + 4 });
                }
                *tick <= clear
            }
            ExtraTask::ScaryFace { tick } => {
                *tick += 1;
                if *tick == 78 {
                    // Clearing both screen blocks spans four VBlanks. The
                    // visual counter is released when the clear completes.
                    *ctx.video_work = Some(VideoWork::ClearWindow { resume: ctx.frame + 4 });
                }
                *tick <= 78
            }
            ExtraTask::Barrage { tick, arc } => {
                *tick += 1;
                if *tick == 1 {
                    ctx.spawned.push(AnimSprite::task_child("sBarrageBallSpriteTemplate", 10254,
                        ANIM_ATTACKER, (0, 0), 35, SpriteMachine::Barrage { arc: *arc, tick: 0 }));
                }
                *tick < 58
            }
            ExtraTask::Calls { left } => {
                if *left <= 1 {
                    false
                } else {
                    *left -= 1;
                    true
                }
            }
            ExtraTask::PatternShake { slot, tick, total, vertical, alternate } => {
                *tick += 1;
                let offset = &mut ctx.shakes[*slot];
                if *tick >= *total {
                    *offset = [0; 2];
                    return false;
                }
                // The callback reads the live gBattleAnimArgs[1] every
                // time. Thunder's later palette commands replace the
                // original strength with 257 and then 2.
                *offset = Self::pattern_offset(*tick, *alternate, *vertical, ctx.arg1);
                true
            }
            ExtraTask::ShakeTargetPowerDmg {
                slot,
                timer,
                delay,
                left,
                phase,
                base_x,
                shake_x,
                shake_y,
                x_pos,
                x_neg,
                y_amp,
            } => {
                *timer += 1;
                if *timer > *delay {
                    *timer = 0;
                    *phase = (*phase + 1) & 1;
                    if *shake_x {
                        ctx.shakes[*slot][0] = if *phase != 0 {
                            *base_x + *x_pos
                        } else {
                            *base_x - *x_neg
                        };
                    }
                    if *shake_y {
                        ctx.shakes[*slot][1] = if *phase != 0 { *y_amp } else { 0 };
                    }
                    *left -= 1;
                    if *left <= 0 {
                        ctx.shakes[*slot] = [0, 0];
                        return false;
                    }
                }
                true
            }
            ExtraTask::ScaleMonAndRestore { slot, dx, dy, left, orig, sx, sy, obj_mode } => {
                *sx = sx.wrapping_add(*dx);
                *sy = sy.wrapping_add(*dy);
                let mx = i32::from(*sx);
                let my = i32::from(*sy);
                ctx.picture_matrix[*slot] = Some((mx, 0, 0, my));
                ctx.picture_alpha[*slot] = if *obj_mode == 1 { ctx.blend_eva.unwrap_or(16) } else { 16 };
                *left -= 1;
                if *left == 0 {
                    if *orig > 0 {
                        *dx = -*dx;
                        *dy = -*dy;
                        *left = *orig;
                        *orig = 0;
                    } else {
                        ctx.picture_matrix[*slot] = None;
                        ctx.picture_alpha[*slot] = 16;
                        return false;
                    }
                }
                true
            }
            ExtraTask::ExtrasensoryDistortion { step, shift, base_idx, y_start, y_end, state, timer } => {
                match *state {
                    0 => {
                        let buf = ctx.scanline_dx.get_or_insert_with(|| Box::new([0i16; 112]));
                        buf.fill(0);
                        let mut sine_idx = *base_idx;
                        let table = firered_data::trig::sine_table();
                        // The first HBlank transfer starts on the second
                        // callback. The final buffer repeats during release.
                        let jitter = (*timer + 1).min(23) & 3;
                        let s = (*y_start).clamp(0, 111) as usize;
                        let e = (*y_end).clamp(0, 111) as usize;
                        for y in s..=e {
                            let mut var2 = table[(sine_idx as usize) & 0xFF] >> *shift;
                            if var2 > 0 {
                                var2 += jitter;
                            } else if var2 < 0 {
                                var2 -= jitter;
                            }
                            buf[y] = var2;
                            sine_idx = sine_idx.wrapping_add(*step);
                        }
                        *timer += 1;
                        if *timer > 23 {
                            *state = 1;
                        }
                        true
                    }
                    1 => {
                        *ctx.scanline_dx = None;
                        *state = 2;
                        true
                    }
                    _ => false,
                }
            }
            ExtraTask::TransparentClone { species, back, x, y, height, priority, state, d1 } => {
                match *state {
                    0 | 1 => {
                        if *state == 0 { *d1 += 4; } else { *d1 -= 4; }
                        let table = firered_data::trig::sine_table();
                        let matrix = 256 - (i32::from(table[(*d1 as usize) & 0xFF]) >> 1);
                        let y_off = battler_affine::grounded_y(*height, matrix);
                        *ctx.role_play = Some(RolePlaySilhouette {
                            species: species.clone(),
                            back: *back,
                            x: *x,
                            y: *y + y_off,
                            priority: *priority,
                            alpha: ctx.blend_eva.unwrap_or(12),
                            x_scale: matrix,
                            y_scale: matrix,
                            double_size: true,
                            white_only: false,
                        });
                        if *state == 0 && *d1 == 48 { *state = 1; }
                        else if *state == 1 && *d1 == 0 { *state = 2; }
                        true
                    }
                    2 => {
                        *ctx.role_play = None;
                        *state = 3;
                        true
                    }
                    _ => false,
                }
            }
            ExtraTask::VoltTackleReappear { slot, state, timer, blinks, x2, step_x } => {
                match *state {
                    0 => {
                        ctx.battlers[*slot].x2 = i32::from(*x2);
                        ctx.hidden[*slot] = false;
                        *state = 1;
                        true
                    }
                    1 => {
                        *timer += 1;
                        if *timer > 1 {
                            *timer = 0;
                            ctx.hidden[*slot] = !ctx.hidden[*slot];
                            if *x2 != 0 {
                                *x2 = x2.wrapping_add(*step_x);
                                ctx.battlers[*slot].x2 = i32::from(*x2);
                            } else {
                                *state = 2;
                            }
                        }
                        true
                    }
                    2 => {
                        *timer += 1;
                        if *timer > 1 {
                            *timer = 0;
                            ctx.hidden[*slot] = !ctx.hidden[*slot];
                            *blinks += 1;
                            if *blinks == 8 {
                                *state = 3;
                            }
                        }
                        true
                    }
                    _ => {
                        ctx.hidden[*slot] = false;
                        false
                    }
                }
            }
            ExtraTask::HeartsBackground { phase, timer, alpha } => {
                match *phase {
                    0 => {
                        *timer += 1;
                        if *timer == 4 {
                            *timer = 0;
                            *alpha += 1;
                            if *alpha == 16 {
                                *phase = 1;
                            }
                        }
                        true
                    }
                    1 => {
                        *timer += 1;
                        if *timer == 141 {
                            *timer = 0;
                            *alpha = 16;
                            *phase = 2;
                        }
                        true
                    }
                    2 => {
                        *timer += 1;
                        if *timer == 4 {
                            *timer = 0;
                            *alpha -= 1;
                            if *alpha == 0 {
                                *phase = 3;
                            }
                        }
                        true
                    }
                    3 => {
                        *ctx.video_work = Some(VideoWork::ClearWindow { resume: ctx.frame + 3 });
                        *phase = 4;
                        true
                    }
                    _ => false,
                }
            }
            ExtraTask::MagicalLeaf { tick } => {
                const COLORS: [[i32; 3]; 7] = [
                    [31, 0, 0], [31, 19, 0], [31, 31, 0], [0, 31, 0],
                    [5, 14, 31], [22, 10, 31], [22, 21, 31],
                ];
                let level = (*tick % 17) as u8;
                let color = COLORS[usize::from(*tick / 17) % COLORS.len()];
                ctx.tag_palette.pending = (level != 0).then_some((10063, level, color));
                *tick = tick.wrapping_add(1);
                *ctx.arg7 as i16 != -1
            }
            ExtraTask::SkyUppercut { delay, dx } => {
                if *ctx.arg7 as i16 == -1 {
                    *ctx.bg_scroll = [0; 2];
                    *ctx.bg_small_screen = false;
                    return false;
                }
                *ctx.bg_small_screen = true;
                if *delay >= 0 {
                    *delay -= 1;
                } else {
                    ctx.bg_scroll[0] = ctx.bg_scroll[0].wrapping_add(*dx);
                }
                // Vertical travel starts immediately. Only the horizontal
                // kick waits for the script delay to expire.
                ctx.bg_scroll[1] = ctx.bg_scroll[1].wrapping_add(11);
                true
            }
            ExtraTask::SeismicTossRise { tick } => {
                // Add the signed velocity before decelerating. Division
                // truncates towards zero on the downward leg as well.
                *ctx.bg_small_screen = true;
                ctx.bg_scroll[1] = ctx.bg_scroll[1].wrapping_add((200 - *tick * 3) / 10);
                *tick += 1;
                *tick <= 120
            }
            ExtraTask::SeismicTossShake { base, phase } => {
                if *ctx.arg7 == 0xfff {
                    ctx.bg_scroll[1] = 0;
                    *ctx.bg_small_screen = false;
                    return false;
                }
                // The angle stays fixed. The amplitude wraps every 256.
                *phase = phase.wrapping_add(80);
                ctx.bg_scroll[1] = base.wrapping_add(firered_data::trig::cos_scaled(4, i32::from(*phase)) as i16);
                true
            }
            ExtraTask::SpeedImpact { slot, tick, dir } => {
                let t = *tick;
                *tick += 1;
                // Three impacts displace the target by eight pixels each.
                // The two-frame recoil perturbs the position used by each splat.
                ctx.battlers[*slot].x2 = *dir * if t < 36 {
                    8 * (t / 12 + 1) - if matches!(t % 12, 2 | 3 | 6 | 7) { 6 } else { 0 }
                } else { 59 - t };
                t < 59
            }
            ExtraTask::SpeedDust { tick, base_y } => {
                const OFFSETS: [(i16, i16); 4] = [(30, 28), (-20, 24), (16, 26), (-10, 28)];
                if *tick < 120 && *tick % 5 == 0 {
                    let (x, y) = OFFSETS[(*tick / 5 % 4) as usize];
                    ctx.spawned.push(AnimSprite::task_child("sSpeedDustSpriteTemplate", 10207,
                        ANIM_ATTACKER, (x, *base_y + y), 0, SpriteMachine::SpeedDust { age: 0, phase: *tick as u8 }));
                }
                *tick += 1;
                *tick < 133
            }
            ExtraTask::SpeedReappear { slot, tick } => {
                *tick += 1;
                ctx.hidden[*slot] = (*tick / 2) % 2 == 0 && *tick < 26;
                *tick < 28
            }
            ExtraTask::InvisibleUntilSignal { slot } => {
                if *ctx.arg7 == 0x1000 {
                    ctx.hidden[*slot] = false;
                    false
                } else {
                    // The initializer hides the attacker. A reappearance
                    // task may take ownership before the signal arrives.
                    true
                }
            }
            ExtraTask::RockMon { slot, tick, span, cycles } => {
                *tick += 1;
                let id = *slot;
                if *tick > *span * 4 * *cycles {
                    ctx.picture_matrix[id] = None;
                    return false;
                }
                // The angle advances in half-turn units of 0x8000. Discard
                // the low byte after applying the direction to the angle.
                let q = *tick % (*span * 4);
                let displacement = (*span - (q - *span).abs())
                    + 2 * (q - *span * 3).max(0);
                let sign = if id & 1 == 0 { 1 } else { -1 };
                let x = sign * displacement * (6 - *span / 2);
                let angle = ((-x * 128) >> 8) as u8;
                let sin = firered_data::trig::sin_scaled(angle, 256);
                let cos = firered_data::trig::cos_scaled(angle, 256);
                ctx.picture_matrix[id] = Some((cos, -sin, sin, cos));
                ctx.battlers[id].x2 = x;
                ctx.battlers[id].y2 = sin.abs() >> 3;
                true
            }
            ExtraTask::ShakeAndSink { slot, tick, amplitude, period, speed, length } => {
                *tick += 1;
                let mon = &mut ctx.battlers[*slot];
                mon.x2 = [*amplitude, 0, -*amplitude, 0][((*tick / *period) & 3) as usize];
                mon.y2 = *tick * *speed >> 8;
                *tick < *length
            }
            ExtraTask::PainSplit { slot, tick, tilt } => {
                *tick += 1;
                let id = *slot;
                let mon = &mut ctx.battlers[id];
                if *tick == 13 {
                    mon.x2 = 0;
                    mon.y2 = 0;
                    ctx.picture_matrix[id] = None;
                    return false;
                }
                let s = match *tilt { 1 => 1, 2 => -1, _ => 0 };
                ctx.picture_matrix[id] = Some(if s == 0 {
                    (224, 0, 0, 320)
                } else {
                    (194, -74 * s, 109 * s, 283)
                });
                mon.x2 = if (*tick / 3) & 1 == 0 { 2 } else { -2 };
                mon.y2 = if s == 0 { 4 } else if id & 1 == 0 { 18 } else { 2 };
                true
            }
            ExtraTask::FissureBg { stop } => {
                if *ctx.arg7 as i16 == *stop {
                    *ctx.bg_scroll = [0; 2];
                    *ctx.bg_small_screen = false;
                    return false;
                }
                true
            }
            ExtraTask::Sketch { tick, duration, bottom } => {
                *tick += 1;
                if *tick >= *duration {
                    *ctx.scanline_dx = None;
                    return false;
                }
                // Displace the undrawn rows offscreen. Each stroke reveals
                // one row, interlacing groups of four from the bottom up.
                let lines = ctx.scanline_dx.get_or_insert_with(|| Box::new([240; 112]));
                if *tick >= 21 && (*tick - 21) % 4 == 0 {
                    let stroke = (*tick - 21) / 4;
                    let y = *bottom - (stroke & !3) as i32 - [0, 3, 1, 2][(stroke & 3) as usize];
                    if let Some(dx) = lines.get_mut(y as usize) {
                        *dx = 0;
                    }
                }
                true
            }
            ExtraTask::GrowAndGrayscale { slot, left } => {
                *left -= 1;
                if *left == 0 {
                    ctx.gray[*slot] = false;
                    ctx.picture_matrix[*slot] = None;
                    ctx.picture_alpha[*slot] = 16;
                }
                *left != 0
            }
            ExtraTask::ShrinkTargetCopy {
                slot,
                is_player,
                height,
                speed,
                steps_left,
                acc,
                scale,
                phase,
            } => {
                if *phase == 0 {
                    *acc = acc.wrapping_add(*speed);
                    let x2 = i32::from(*acc >> 8);
                    ctx.battlers[*slot].x2 = if *is_player { x2 } else { -x2 };
                    *scale = scale.wrapping_add(16);
                    ctx.picture_matrix[*slot] = Some((i32::from(*scale), 0, 0, i32::from(*scale)));
                    ctx.battlers[*slot].y2 = battler_affine::grounded_y(*height, i32::from(*scale));
                    *steps_left -= 1;
                    if *steps_left <= 0 {
                        *phase = 1;
                    }
                    true
                } else if *phase == 1 {
                    if (*ctx.arg7 as u16) == 0xFFFF {
                        ctx.picture_matrix[*slot] = None;
                        ctx.picture_alpha[*slot] = 16;
                        ctx.battlers[*slot].x2 = 0;
                        ctx.battlers[*slot].y2 = 0;
                        *phase = 2;
                    }
                    true
                } else {
                    *phase += 1;
                    *phase < 3
                }
            }
            ExtraTask::ConversionAlpha { tick, alpha, phase } => {
                if *phase == 1 {
                    *ctx.arg7 = 0xFFFF;
                    *phase = 2;
                    true
                } else if *phase >= 2 {
                    false
                } else {
                    *tick += 1;
                    if *tick == 4 {
                        *tick = 0;
                        *alpha += 1;
                        *ctx.blend_eva = Some(16u8.saturating_sub(*alpha));
                        *ctx.blend_evb = Some(*alpha);
                        if *alpha == 16 {
                            *phase = 1;
                        }
                    }
                    true
                }
            }
            ExtraTask::StartSinTimer { left } => {
                *ctx.arg7 = (*ctx.arg7 + SIN_TIMER_STEP) & 0xFF;
                *left -= 1;
                *left > 0
            }
            ExtraTask::AdjustPan { cur, target, inc, wait, timer } => {
                let old_timer = *timer;
                *timer += 1;
                if old_timer == *wait {
                    *timer = 0;
                    let old_pan = *cur;
                    *cur = keep_pan_in_range(old_pan.wrapping_add(*inc));
                }
                *ctx.custom_pan = i32::from(*cur);
                *cur != *target
            }
            ExtraTask::Raindrops { tick, interval, total, origin } => {
                *tick += 1;
                if *interval > 0 && (*tick % *interval) == 1 {
                    let rx = ((ctx.random() as u16 as i32) % DISPLAY_WIDTH) as i16;
                    let ry = ((ctx.random() as u16 as i32) % (DISPLAY_HEIGHT / 2)) as i16;
                    // The initializer runs in CB1, before AnimateSprites.
                    // Subsequent drops are created by RunTasks, after OAM.
                    let steps = u8::from(*tick == 1);
                    let mut drop = AnimSprite::task_child("gRainDropSpriteTemplate", 10115,
                        ANIM_ATTACKER, (rx - origin.0, ry - origin.1), 4,
                        SpriteMachine::Raindrop { steps, x2: 0, y2: 0 });
                    drop.age = u32::from(steps);
                    ctx.spawned.push(drop);
                }
                *tick != *total
            }
            ExtraTask::Withdraw { slot, player, d0, phase, hold } => {
                let rot = if *player { -*d0 } else { *d0 };
                ctx.sprite_rot[*slot] = Some(rot);
                if *phase == 0 {
                    *d0 += 0xB0;
                } else if *phase == 1 {
                    *hold += 1;
                    if *hold == 30 {
                        *phase = 2;
                    }
                    return true;
                } else {
                    *d0 -= 0xB0;
                }
                ctx.shakes[*slot][1] =
                    firered_data::trig::sin_scaled(((rot >> 8) & 0xFF) as u8, 0x100).abs() >> 3;
                if *d0 == 0xF20 || *d0 == 0 {
                    if *phase == 2 {
                        ctx.sprite_rot[*slot] = Some(0);
                        ctx.shakes[*slot][1] = 0;
                        return false;
                    } else {
                        *phase += 1;
                    }
                }
                true
            }
            ExtraTask::CurseBlackBg { step } => {
                if *step < 16 {
                    *step += 1;
                    true
                } else if *step == 16 {
                    begin_script_fade(
                        ctx.fade,
                        F_PAL_BG,
                        0,
                        16,
                        16,
                        0,
                        ctx.attacker_slot,
                        ctx.target_slot,
                        ctx.battler_count == 4,
                    );
                    *step = 17;
                    true
                } else {
                    ctx.fade_active()
                }
            }
            ExtraTask::OdorSleuth { tick } => {
                *tick += 1;
                if *tick >= 73 { return false; }
                ctx.traces.push(mon_trace::odor_sleuth(ctx.target_slot, *tick));
                true
            }
            ExtraTask::NightShade { tick, hold, slot } => {
                *tick += 1;
                let shrink = tick.saturating_sub(27 + *hold);
                if shrink == 16 {
                    ctx.picture_matrix[*slot] = None;
                    ctx.picture_alpha[*slot] = 16;
                    return false;
                }
                let matrix = 128 + 8 * shrink as i32;
                ctx.picture_matrix[*slot] = Some((matrix, 0, 0, matrix));
                ctx.picture_alpha[*slot] = (*tick / 3).min(9) as u8;
                true
            }
            ExtraTask::Nightmare { tick } => {
                *tick += 1;
                if *tick <= 80 {
                    let t = i32::from(*tick);
                    let dx = if ctx.target_slot & 1 == 0 { -144 } else { 144 };
                    ctx.traces.push(mon_trace::TracePicture::target(ctx.target_slot,
                        [dx * t >> 8, -112 * t >> 8]));
                }
                if *tick < 84 {
                    // The two writes at the VBlank boundary become visible
                    // one field earlier than the regular two-tick fade.
                    let step = (tick.saturating_sub(2) + u8::from(matches!(*tick, 19 | 33))) / 2;
                    *ctx.blend_eva = Some(14u8.saturating_sub(step / 2));
                    *ctx.blend_evb = Some((2 + (step + 1) / 2).min(16));
                    true
                } else {
                    *ctx.blend_eva = None;
                    *ctx.blend_evb = None;
                    false
                }
            }
            ExtraTask::Flail(task) => task.step(
                &mut ctx.battlers[task.slot], &mut ctx.picture_matrix[task.slot]),
            ExtraTask::FrozenIceCube { tick } => {
                *tick += 1;
                if *tick == 1 {
                    for (template, x, y) in [
                        ("sIceCubeTopLeftSpriteTemplate", -16, -20),
                        ("sIceCubeBottomLeftSpriteTemplate", -16, 28),
                        ("sIceCubeTopRightSpriteTemplate", 32, -20),
                        ("sIceCubeBottomRightSpriteTemplate", 32, 28),
                    ] {
                        ctx.spawned.push(AnimSprite::task_child(template, 10010, ANIM_TARGET,
                            (x, y), 4, SpriteMachine::Fixed { total: 102, age: 0 }));
                    }
                }
                if *tick == 105 {
                    *ctx.blend_eva = None;
                    *ctx.blend_evb = None;
                    return false;
                }
                // Two highlights cycle the last three OBJ colors. On the way
                // out, two alpha writes meet the same display interrupt.
                *ctx.sprite_palette_rotation = match *tick {
                    27..=32 => (*tick - 27) / 3 + 1,
                    50..=55 => (*tick - 50) / 3 + 1,
                    _ => 0,
                };
                let age = *tick - 1;
                let fade = age.saturating_sub(56) + u8::from(age >= 60);
                let alpha = age.min(9).saturating_sub(fade);
                *ctx.blend_eva = Some(alpha);
                *ctx.blend_evb = Some(16 - alpha);
                true
            }
            ExtraTask::GrudgeFlames { tick, dy } => {
                *tick += 1;
                if *tick == 1 {
                    for index in 0..6 {
                        ctx.spawned.push(AnimSprite::task_child(
                            "sGrudgeFlameSpriteTemplate", 10253, ANIM_ATTACKER, (0, *dy), 28,
                            SpriteMachine::GrudgeFlame { angle: 42 * index, bob: 48 * index, tick: 0 },
                        ));
                    }
                }
                if *tick == 88 {
                    *ctx.blend_eva = None;
                    *ctx.blend_evb = None;
                    return false;
                }
                // Alternate the two BLDALPHA fields. The background stops at
                // four. Both writes make the same VBlank halfway through exit.
                let enter = tick.saturating_sub(2).min(28);
                let exit = tick.saturating_sub(60);
                *ctx.blend_eva = Some((enter + 1) / 2 - (exit + 1) / 2);
                *ctx.blend_evb = Some(16 - (enter / 2).min(12) + ((exit + u8::from(exit == 13)) / 2).min(12));
                true
            }
            ExtraTask::SmellingSalts { tick, cycles, slot, height } => {
                *tick += 1;
                if *tick == 13 * *cycles {
                    ctx.picture_matrix[*slot] = None;
                    ctx.battlers[*slot].x2 = 0;
                    ctx.battlers[*slot].y2 = 0;
                    return false;
                }
                let t = (*tick % 13) as i32;
                let y = 256 - 16 * t.min(12 - t);
                ctx.picture_matrix[*slot] = Some((256, 0, 0, y));
                ctx.battlers[*slot].x2 = if t >= 2 { 2 } else { 0 };
                ctx.battlers[*slot].y2 = battler_affine::grounded_y(*height, y);
                true
            }
            ExtraTask::SquishAndSweat { tick, cycles, side, slot, height } => {
                let id = *slot;
                if *tick == 25 * *cycles {
                    ctx.picture_matrix[id] = None;
                    ctx.battlers[id].y2 = 0;
                    return false;
                }
                let t = (*tick % 25) as i32 + 1;
                *tick += 1;
                let k = match t { 1..=6 => t, 7..=18 => 12 - t, 19..=24 => t - 24, _ => 0 };
                let y = 256 + 16 * k;
                ctx.picture_matrix[id] = Some((256 - 16 * k, 0, 0, y));
                ctx.battlers[id].y2 = battler_affine::grounded_y(*height, y);
                if matches!(t, 6 | 18) {
                    let (x, y) = if t == 6 { (30, 2) } else { (18, -38) };
                    for dir in [-1, 1] {
                        for row in 0..2 {
                            let init = (dir * (x + 4 * row), y + 6 * row);
                            ctx.spawned.push(AnimSprite::task_child(
                                "sSweatDropSpriteTemplate", 10243, *side, init, 25,
                                SpriteMachine::SweatDrop { tick: 0, dx: 2 * i32::from(dir) },
                            ));
                        }
                    }
                }
                true
            }
            ExtraTask::FacadeBlend { tick, duration, slot } => {
                // One 24-tick RGB555 cycle, blended at half strength with the
                // original battler palette on every pass.
                const HUES: [[i32; 3]; 24] = [
                    [28,25,1], [28,21,5], [27,18,8], [27,14,11], [26,10,15], [26,7,18], [25,3,21], [25,0,25],
                    [25,0,23], [25,0,20], [25,0,16], [25,0,13], [26,0,10], [26,0,6], [26,0,3], [27,0,0],
                    [27,1,0], [27,5,0], [27,9,0], [27,12,0], [28,16,0], [28,19,0], [28,23,0], [29,27,0],
                ];
                if *tick == *duration {
                    ctx.mon_palette_blend[*slot] = None;
                    return false;
                }
                ctx.mon_palette_blend[*slot] = Some((8, HUES[(*tick % 24) as usize]));
                *tick += 1;
                true
            }
            ExtraTask::Teleport { tick, slot, height } => {
                *tick += 1;
                let id = *slot;
                if *tick <= 20 {
                    let x = 256 + 64 * i32::from(*tick);
                    let y = 256 - 4 * i32::from(*tick);
                    ctx.picture_matrix[id] = Some((x, 0, 0, y));
                    ctx.battlers[id].y2 = battler_affine::grounded_y(*height, y);
                } else if *tick < if id & 1 == 0 { 29 } else { 25 } {
                    ctx.battlers[id].y2 -= 8;
                } else {
                    ctx.hidden[id] = true;
                    ctx.picture_matrix[id] = None;
                    return false;
                }
                true
            }
            ExtraTask::FakeOut { tick } => {
                *tick += 1;
                if *tick == 15 {
                    for bank in 1..=3 {
                        let value = Some((16, [31; 3]));
                        ctx.bg_palette_blend[bank] = value;
                        sync_raw_palette(bank, value, ctx.raw_bg_base, ctx.raw_bg_faded);
                    }
                }
                *tick < 16
            }
            ExtraTask::Flash { tick } => {
                *tick += 1;
                let amount = 16 - tick.saturating_sub(7) / 2;
                for bank in 1..=3 {
                    let value = Some((amount, [31; 3]));
                    ctx.bg_palette_blend[bank] = value;
                    sync_raw_palette(bank, value, ctx.raw_bg_base, ctx.raw_bg_faded);
                }
                for slot in 0..ctx.battler_count {
                    ctx.mon_palette_blend[slot] = Some((amount, [0; 3]));
                }
                *tick < 40
            }
            ExtraTask::ImprisonOrbs { tick } => {
                *tick += 1;
                let offsets = [(16, -16), (-16, 16), (16, 16), (-16, -16), (0, 0)];
                if *tick % 9 == 0 && *tick <= 45 {
                    let offset = offsets[usize::from(*tick / 9 - 1)];
                    ctx.spawned.push(AnimSprite::task_child(
                        "sImprisonOrbSpriteTemplate", 10249, ANIM_ATTACKER, offset, 0,
                        SpriteMachine::Fixed { age: 0, total: u32::from(77 - *tick) },
                    ));
                }
                if *tick < 79 {
                    // The alternating writes straddle VBlank. BPRE's
                    // BLDALPHA reads include both writes on these passes.
                    let phase = tick.saturating_sub(46).min(32);
                    let fade = phase + u8::from(matches!(phase, 2 | 17..=18 | 25..=29));
                    *ctx.blend_eva = Some(16 - fade / 2);
                    *ctx.blend_evb = Some((fade + 1) / 2);
                    true
                } else {
                    *ctx.blend_eva = None;
                    *ctx.blend_evb = None;
                    false
                }
            }
            ExtraTask::FlashAnimTag {
                tag,
                timer,
                delay_flags,
                flashes_left,
                color1,
                amt1,
                color2,
                amt2,
                phase,
            } => {
                if *phase == 0 {
                    if *timer > 0 {
                        *timer -= 1;
                        return true;
                    }
                    if ctx.fade_active() {
                        return true;
                    }
                    if *flashes_left == 0 {
                        *phase = 1;
                        return true;
                    }
                    let (amt, col) = if (*delay_flags & 0x100) != 0 {
                        (*amt1, *color1)
                    } else {
                        (*amt2, *color2)
                    };
                    begin_tag_fade(ctx.fade, *tag, amt, col);
                    *delay_flags ^= 0x100;
                    *timer = *delay_flags & 0xFF;
                    *flashes_left -= 1;
                    true
                } else if !ctx.fade_active() {
                    begin_tag_fade(ctx.fade, *tag, 0, 0);
                    false
                } else {
                    true
                }
            }
            ExtraTask::MoonlightEndFade { phase, timer, step } => match *phase {
                0 => {
                    // BG starts at black. OBJ uses the regular palette fade in parallel.
                    *step += 1;
                    let level = i32::from(*step);
                    let color = if level == 16 {
                        *phase = 1;
                        [27, 29, 31]
                    } else {
                        [26, 28, 30].map(|c| c * level >> 4)
                    };
                    if level > 1 { ctx.bg_palette_blend[1..=3].fill(Some((16, color))); }
                    true
                }
                1 => {
                    if !ctx.fade_active() {
                        *timer = 0;
                        *phase = 2;
                    }
                    true
                }
                2 => {
                    *timer += 1;
                    if *timer > 30 {
                        begin_script_fade(
                            ctx.fade,
                            F_PAL_BG | F_PAL_ATTACKER | F_PAL_TARGET | F_PAL_ATK_PARTNER | F_PAL_DEF_PARTNER,
                            0,
                            16,
                            0,
                            0x7FBB,
                            ctx.attacker_slot,
                            ctx.attacker_slot ^ 1,
                            ctx.battler_count == 4,
                        );
                        *phase = 3;
                    }
                    true
                }
                _ => ctx.fade_active(),
            },
            ExtraTask::MorningSun { phase, alpha, uploaded, beam, delay, pan } => {
                *uploaded = *alpha as u8;
                match *phase {
                    0 => {
                        ctx.emit_se(221, *pan);
                        *phase = 1;
                        true
                    }
                    1 => {
                        let old = *delay;
                        *delay += 1;
                        if old > 0 {
                            *delay = 0;
                            *alpha = (*alpha + 1).min(12);
                            // Only the first pulse starts before VBlank on the load frame.
                            if *beam == 0 && *alpha == 1 { *uploaded = 1; }
                            *ctx.blend_eva = Some(*alpha as u8);
                            *ctx.blend_evb = Some((16 - *alpha) as u8);
                            if *alpha == 12 {
                                *phase = 2;
                            }
                        }
                        true
                    }
                    2 => {
                        *alpha = (*alpha - 1).max(0);
                        *ctx.blend_eva = Some(*alpha as u8);
                        *ctx.blend_evb = Some((16 - *alpha) as u8);
                        if *alpha == 0 {
                            *beam += 1;
                            *phase = if *beam == 4 { 4 } else { 3 };
                        }
                        true
                    }
                    3 => {
                        *delay += 1;
                        if *delay == 4 {
                            *delay = 0;
                            *phase = 1;
                            ctx.emit_se(221, *pan);
                        }
                        true
                    }
                    4 => {
                        *ctx.video_work = Some(VideoWork::ClearWindow { resume: ctx.frame + 2 });
                        *phase = 5;
                        true
                    }
                    _ => {
                        *ctx.blend_eva = None;
                        *ctx.blend_evb = None;
                        false
                    }
                }
            }
            ExtraTask::DrillPeckSplats { angle } => {
                if (*angle % 32) == 0 {
                    let u = (*angle & 0xFF) as u8;
                    let sx = firered_data::trig::sin_scaled(u, -13) as i16;
                    let sy = firered_data::trig::cos_scaled(u, -13) as i16;
                    // The initializer creates the first hit before AnimateSprites.
                    // Later children are born in RunTasks and wait one callback.
                    let first = *angle == 0;
                    let affine = firered_data::move_anim_gfx::MoveAnimGfx::shared()
                        .template("gFlashingHitSplatSpriteTemplate")
                        .and_then(|t| t.affine.as_ref())
                        .and_then(|table| table.variants.get(3))
                        .map(|ops| {
                            let mut a = AffineAnim::new_variant(*ops, 3);
                            a.tick();
                            if first { a.tick(); }
                            a
                        });
                    ctx.spawned.push(AnimSprite {
                        template: "gFlashingHitSplatSpriteTemplate".into(),
                        kind: SpriteKind::HitSplat,
                        side: ANIM_TARGET,
                        x: sx,
                        y: sy,
                        anchor_override: Some(ANIM_TARGET),
                        tag: 10135,
                        variant: 0,
                        flip: (false, false),
                        subpriority: 3,
                        oam_priority: ANIM_OAM_PRIORITY,
                        oam_order: usize::MAX,
                        sprite_palette_rotation: 0,
                        age: u32::from(*angle == 0),
                        machine: SpriteMachine::FlashingHitSplat {
                            age: u8::from(first), hidden: first, init: (sx, sy),
                        },
                        default_lifetime: false,
                        affine,
                        counted: true,
                    });
                }
                *angle += 8;
                *angle <= 255
            }
            ExtraTask::AirCutter {
                phase,
                timer,
                delay,
                spawned_count,
                pan,
                child_timers,
                wave,
            } => {
                child_timers.retain_mut(|t| {
                    *t -= 1;
                    *t > 0
                });
                if *phase == 0 {
                    let prev = *timer;
                    *timer -= 1;
                    if prev <= 0 {
                        // AnimAirWaveProjectile: (first_leg + 1) + 9 (Step1: 8..0) + 31 (Step2: 30..0)
                        child_timers.push(wave.lifetime());
                        ctx.spawned.push(AnimSprite::task_child(
                            "sAirCutterProjectileSpriteTemplate", 10003, ANIM_ATTACKER, (0, wave.init_y),
                            wave.subpriority - i32::from(*spawned_count), SpriteMachine::AirWave(*wave),
                        ));
                        *timer = *delay;
                        *spawned_count += 1;
                        ctx.emit_se(198, *pan);
                        if *spawned_count > 2 {
                            *phase = 1;
                        }
                    }
                    true
                } else {
                    !child_timers.is_empty()
                }
            }
            ExtraTask::ElectricCharging {
                side,
                point,
                left_to_spawn,
                timer,
                interval,
                stage,
                stage_count,
                stage_limit,
                children,
            } => {
                children.retain_mut(|t| {
                    *t -= 1;
                    *t > 0
                });
                if *left_to_spawn != 0 {
                    *timer += 1;
                    if *timer > *interval {
                        *timer = 0;
                        let offset = CHARGE_POINTS[*point];
                        *point = (*point + 1) % CHARGE_POINTS.len();
                        let duration = 40 - *stage * 5;
                        let flight = LinearFlight::new(i32::from(duration),
                            (i32::from(offset.0), i32::from(offset.1)), (0, 0));
                        // Four cells, END, callback swap and animation restart
                        // precede translation. Its final callback releases the child.
                        ctx.spawned.push(AnimSprite::task_child(
                            "sChargingParticleSpriteTemplate", 10211, *side, offset, 2,
                            SpriteMachine::ChargingParticle { delay: 7, flight },
                        ));
                        children.push(duration + 8);
                        *stage_count += 1;
                        if *stage_count >= *stage_limit {
                            *stage_count = 0;
                            if *stage <= 5 {
                                *stage += 1;
                            }
                        }
                        *left_to_spawn -= 1;
                    }
                    true
                } else {
                    !children.is_empty()
                }
            }
            ExtraTask::ShockWaveBolt {
                start_y, stride,
                state,
                timer,
                leg,
                y,
                target_y,
                dir,
                tile,
                hold,
                pan,
                pan_step,
                children,
            } => {
                children.retain_mut(|t| {
                    *t -= 1;
                    *t > 0
                });
                match *state {
                    0 => {
                        *state = 1;
                        true
                    }
                    1 => {
                        *timer += 1;
                        if *timer > 0 {
                            *timer = 0;
                            let mut spark = AnimSprite::task_child("sElectricBoltSegmentSpriteTemplate",
                                10001, ANIM_ATTACKER, (*leg * *stride, *y - *start_y), 35,
                                SpriteMachine::Fixed { total: 13, age: 0 });
                            spark.variant = *tile as usize;
                            ctx.spawned.push(spark);
                            children.push(13); // ++data[0] > 12
                            *tile += *dir;
                            if *tile < 0 {
                                *tile = 7;
                            } else if *tile > 7 {
                                *tile = 0;
                            }
                            if *tile == 0 && *dir > 0 {
                                *pan = pan.wrapping_add(*pan_step);
                                ctx.emit_se(206, i32::from(*pan));
                            }
                            if (*dir < 0 && *y <= *target_y) || (*dir > 0 && *y >= *target_y) {
                                *leg += 1;
                                *state = if *leg == 5 { 3 } else { 2 };
                            } else {
                                *y = y.wrapping_add(*dir * 8);
                            }
                        }
                        if *hold > 0 {
                            *hold -= 1;
                        }
                        true
                    }
                    2 => {
                        if *hold > 0 {
                            *hold -= 1;
                        }
                        *timer += 1;
                        if *timer > 4 {
                            *timer = 0;
                            if (*leg & 1) != 0 {
                                *y = 4;
                                *target_y = 68;
                                *tile = 0;
                                *dir = 1;
                            } else {
                                *y = 68;
                                *target_y = 4;
                                *tile = 7;
                                *dir = -1;
                            }
                            *state = if *hold != 0 { 4 } else { 1 };
                        }
                        true
                    }
                    3 => !children.is_empty(),
                    _ => {
                        if *hold != 0 {
                            *hold -= 1;
                        } else {
                            *state = 1;
                        }
                        true
                    }
                }
            }
            ExtraTask::ShockWaveLightning { anchor_y, state, timer, y, end_y, children } => {
                children.retain_mut(|t| {
                    *t -= 1;
                    *t > 0
                });
                match *state {
                    0 => {
                        *state = 1;
                        true
                    }
                    1 => {
                        *timer += 1;
                        if *timer > 1 {
                            *timer = 0;
                            // sAnim_Lightning: 5 + 5 + 8 + 5 + 5 = 28 frames + 2 (END + observe) = 30
                            ctx.spawned.push(AnimSprite::task_child(
                                "gLightningSpriteTemplate", 10037, ANIM_TARGET,
                                (0, *y - *anchor_y), 38, SpriteMachine::Fixed { total: 30, age: 0 },
                            ));
                            children.push(30);
                            if *y >= *end_y {
                                *state = 2;
                            } else {
                                *y += 32;
                            }
                        }
                        true
                    }
                    _ => !children.is_empty(),
                }
            }
            ExtraTask::Rollout {
                state,
                slot,
                counter,
                hold,
                steps_left,
                dirt_interval,
                dx,
                dy,
                acc_x,
                acc_y,
                pan,
                pan_step,
                rollout_val, start_y, elapsed, right,
                children,
            } => {
                children.retain_mut(|t| {
                    *t -= 1;
                    *t > 0
                });
                match *state {
                    0 => {
                        *acc_x = acc_x.wrapping_sub(*dx);
                        *acc_y = acc_y.wrapping_sub(*dy);
                        ctx.battlers[*slot].x2 = i32::from(*acc_x >> 3);
                        ctx.battlers[*slot].y2 = i32::from(*acc_y >> 3);
                        *counter += 1;
                        if *counter == 10 {
                            *hold = 20;
                            *state = 1;
                        }
                        ctx.emit_se(123, i32::from(*pan));
                        true
                    }
                    1 => {
                        *hold -= 1;
                        if *hold == 0 {
                            *state = 2;
                        }
                        true
                    }
                    2 => {
                        *counter -= 1;
                        if *counter != 0 {
                            *acc_x = acc_x.wrapping_add(*dx);
                            *acc_y = acc_y.wrapping_add(*dy);
                        } else {
                            *acc_x = 0;
                            *acc_y = 0;
                            *state = 3;
                        }
                        ctx.battlers[*slot].x2 = i32::from(*acc_x >> 3);
                        ctx.battlers[*slot].y2 = i32::from(*acc_y >> 3);
                        true
                    }
                    3 => {
                        *elapsed += 1;
                        *counter += 1;
                        if *counter >= *dirt_interval {
                            *counter = 0;
                            if (1..=5).contains(rollout_val) {
                                let side = if *right { 1 } else { -1 };
                                *right = !*right;
                                let x = (*dx * *elapsed >> 3) + side * 4;
                                let y = *start_y + (*dy * *elapsed >> 3);
                                let distance = if side > 0 { 23 } else { -17 };
                                let arc = ArcFlight::unstepped(18, (0, 0), (distance, 0), -18);
                                ctx.spawned.push(AnimSprite::task_child(
                                    "gDirtPlumeSpriteTemplate", 10074, ANIM_ATTACKER, (x, y), 35,
                                    SpriteMachine::ArcFlight(arc),
                                ));
                                children.push(19);
                            }
                            *pan = pan.wrapping_add(*pan_step);
                            ctx.emit_se(203, i32::from(*pan));
                        }
                        *steps_left -= 1;
                        if *steps_left == 0 {
                            *state = 4;
                        }
                        true
                    }
                    _ => !children.is_empty(),
                }
            }
            ExtraTask::Torment {
                state,
                slot,
                height,
                count,
                wait,
                aff_step,
                xscale,
                yscale,
                pan,
                bubbles_timer,
            } => {
                if *bubbles_timer > 0 {
                    *bubbles_timer -= 1;
                }
                match *state {
                    0 => {
                        ctx.emit_se(221, *pan);
                        // The six bubbles start in alternating pairs. Each
                        // clap adds one at a higher subpriority. The task
                        // releases them together after the sixth squish.
                        let pair = i16::from(*count / 2);
                        let left = *count & 1 != 0;
                        let x = (32 - 6 * pair) * if left { -1 } else { 1 };
                        let pos = (x, -20 - 6 * pair);
                        let wait = [110, 85, 60, 45, 30, 15][usize::from(*count)];
                        let mut bubble = AnimSprite::task_child("gThoughtBubbleSpriteTemplate", 10087,
                            ANIM_ATTACKER, pos, 6 - i32::from(*count),
                            SpriteMachine::ThoughtBubble { tick: 0, wait, init: pos, task_child: true });
                        bubble.variant = usize::from(left);
                        ctx.spawned.push(bubble);
                        *aff_step = 0;
                        *xscale = 256;
                        *yscale = 256;
                        *count += 1;
                        *state = 1;
                        true
                    }
                    1 => {
                        if *aff_step < 12 {
                            let (dx, dy) = match *aff_step / 4 {
                                0 => (-12i16, 8i16),
                                1 => (20, -20),
                                _ => (-8, 12),
                            };
                            *xscale = xscale.wrapping_add(dx);
                            *yscale = yscale.wrapping_add(dy);
                            ctx.picture_matrix[*slot] = Some((i32::from(*xscale), 0, 0, i32::from(*yscale)));
                            ctx.battlers[*slot].y2 = battler_affine::grounded_y(*height, i32::from(*yscale));
                            *aff_step += 1;
                        } else {
                            ctx.picture_matrix[*slot] = None;
                            ctx.battlers[*slot].y2 = 0;
                            if *count == 6 {
                                *wait = 8;
                                *state = 3;
                            } else {
                                *wait = if *count <= 2 { 10 } else { 0 };
                                *state = 2;
                            }
                        }
                        true
                    }
                    2 => {
                        if *wait != 0 {
                            *wait -= 1;
                        } else {
                            *state = 0;
                        }
                        true
                    }
                    3 => {
                        if *wait != 0 {
                            *wait -= 1;
                        } else {
                            *state = 4;
                        }
                        true
                    }
                    4 => {
                        // StartSpriteAnim(2) on 6 thought bubbles ([2,2,2,2,END] -> 8 + 2 = 10 callbacks)
                        *bubbles_timer = 10;
                        *state = 5;
                        true
                    }
                    _ => *bubbles_timer > 0,
                }
            }
            ExtraTask::LeafBlade(leaves) => leaves.step(ctx),
            ExtraTask::Hail {
                state,
                wait,
                sub,
                idx,
                delay,
                vis,
                coords,
                sizes,
                double,
                origin,
            } => {
                match *state {
                    0 => {
                        *wait += 1;
                        if *wait > 2 {
                            *wait = 0;
                            *delay = 0;
                            *sub = 0;
                            *state = 1;
                        }
                        true
                    }
                    1 => {
                        if *delay == 0 {
                            let (hx, hy, pos, unk) = HAIL_COORDS[*idx];
                            let mut possible = false;
                            let (mut bx, mut by) = (hx, hy);
                            if unk != 2 && (*double || pos < 2) && vis[pos as usize] {
                                possible = true;
                                bx = coords[pos as usize].0;
                                by = coords[pos as usize].1;
                                let (w, h) = sizes[pos as usize];
                                if unk == 0 {
                                    bx -= w / 6;
                                    by -= h / 6;
                                } else if unk == 1 {
                                    bx += w / 6;
                                    by += h / 6;
                                }
                            }
                            let sx = bx - ((by + 8) / 2);
                            let impact = (possible && *sub == 0).then_some((bx - origin.0, by - origin.1));
                            let steps = ((bx - sx + 3) / 4).min((by + 15) / 8);
                            let mut stone = AnimSprite::task_child("sHailParticleSpriteTemplate", 10263,
                                ANIM_ATTACKER, (sx - origin.0, -8 - origin.1), 18,
                                SpriteMachine::Hailstone { tick: 0, steps, impact });
                            stone.start_task_affine(usize::from(*sub));
                            ctx.spawned.push(stone);
                            *ctx.awaited += 1;
                            *sub += 1;
                            if *sub == 3 {
                                *idx += 1;
                                *state = if *idx == 10 { 2 } else { 0 };
                            } else {
                                *delay = 1;
                            }
                        } else {
                            *delay -= 1;
                        }
                        true
                    }
                    _ => *ctx.awaited != 0,
                }
            }
            ExtraTask::WaterSport(sport) => sport.step(ctx),
            ExtraTask::WaterSpoutLaunch(launch) => launch.step(ctx),
            ExtraTask::WaterSpoutRain(rain) => rain.step(ctx),
            ExtraTask::DigDown { slot, state, sine_idx, rise, sub } => match *state {
                0 => {
                    ctx.hidden[*slot] = true;
                    *state = 1;
                    true
                }
                1 => {
                    *state = 2;
                    true
                }
                2 => {
                    *sine_idx = (*sine_idx + 6) & 0x7F;
                    *sub += 1;
                    if *sub > 2 {
                        *sub = 0;
                        *rise += 1;
                    }
                    let offset = *rise + (firered_data::trig::sine_table()[usize::from(*sine_idx)] >> 4);
                    if let Some(copy) = ctx.mon_bg_copies.iter_mut().flatten().find(|c| c.id == *slot) {
                        copy.offset[1] = i32::from(offset);
                    }
                    if offset > 63 {
                        *state = 3;
                    }
                    true
                }
                3 => {
                    *state = 4;
                    true
                }
                _ => {
                    ctx.hidden[*slot] = true;
                    false
                }
            },
        }
    }
}

impl<'a> MoveAnim<'a> {
    /// Main initializes projectiles before the timer's RunTasks callback.
    /// The combined tick has already run that callback, including on birth.
    pub(super) fn sine_timer_phase(&self) -> u8 {
        let advanced = self.main_move_controller && !self.native_frame_open
            && self.visual_tasks.iter().any(|t| t.name == "AnimTask_StartSinAnimTimer");
        (self.args[7] - if advanced { SIN_TIMER_STEP } else { 0 }) as u8
    }

    pub(in crate::move_anim) fn push_extra_task(&mut self, name: &str, mut task: ExtraTask, cb1_steps: bool) {
        let mut fade = self.palette_fade.take();
        let mut hw_fade = self.hw_fade;
        let mut battlers = self.battlers;
        let mut shakes = self.shakes;
        let mut sprite_rot = self.sprite_rot;
        let mut spawned: Vec<AnimSprite> = Vec::new();
        let mut spawned_tasks: Vec<LiveTask> = Vec::new();
        let mut awaited = self.awaited;
        let mut rng = self.rng;
        let mut rng_calls = self.rng_calls;
        let attacker_slot = self.battler_slot_of(ANIM_ATTACKER);
        let target_slot = self.battler_slot_of(ANIM_TARGET);
        let battler_count = if self.double_participants.is_some() { 4 } else { 2 };
        let frame = self.frame;
        let move_power = self.move_power;
        let cpu_terrain_x = self.cpu_terrain_x();

        let mut alive = true;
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
                role_play: &mut self.role_play,
                blend_eva: &mut self.blend_eva,
                blend_evb: &mut self.blend_evb,
                bg_palette_blend: &mut self.bg_palette_blend,
                mon_bg_copies: &mut self.mon_bg_copies,
                drawn_mon_palette_blend: &mut self.drawn_mon_palette_blend,
                drawn_bg_palette_blend: &mut self.drawn_bg_palette_blend,
                sprite_palette_rotation: &mut self.sprite_palette_rotation,
                tag_palette: &mut self.tag_palette,
                traces: &mut self.buffered_traces,
                raw_bg_base: &mut self.raw_bg_base,
                raw_bg_faded: &mut self.raw_bg_faded,
                drawn_raw_bg: &mut self.drawn_raw_bg,
                minimize: &mut self.minimize,
                stat_change: &mut self.stat_change,
                frame,
                sfx: &mut self.sfx_log,
                se_until: &mut self.se_until,
                metal: &mut self.metal,
                cure: &mut self.cure,
                surf: &mut self.surf,
                gray: &mut self.gray,
                video_work: &mut self.video_work,
                form_change: &mut self.form_change,
                arg1: self.args[1] as i16 as i32,
                arg7: &mut self.args[7],
                custom_pan: &mut self.custom_pan,
                hidden: &mut self.hidden,
                move_power,
                cpu_terrain_x,
                spawned_tasks: &mut spawned_tasks,
                next_task_serial: &mut self.next_task_serial,
                bg_scroll: &mut self.bg_scroll,
                bg_small_screen: &mut self.bg_small_screen,
                spawned: &mut spawned,
                awaited: &mut awaited,
                sprite_subpriority: 0,
                attacker_slot,
                target_slot,
                battler_count,
                rng: &mut rng,
                rng_calls: &mut rng_calls,
                scanline_dx: &mut self.scanline_dx,
            };
            if cb1_steps {
                alive = task.step(&mut ctx);
            }
            if alive && self.main_move_controller && !self.native_frame_open {
                alive = task.step(&mut ctx);
            }
        }
        self.palette_fade = fade;
        self.hw_fade = hw_fade;
        self.battlers = battlers;
        self.shakes = shakes;
        self.sprite_rot = sprite_rot;
        self.awaited = awaited;
        self.rng = rng;
        self.rng_calls = rng_calls;
        self.sprites.append(&mut spawned);
        self.visual_tasks.append(&mut spawned_tasks);

        if alive {
            self.push_task(name, (TaskMachine::Extra(Box::new(task)), 0), false);
        } else {
            self.spawn_log.push(SpawnRecord {
                kind: "task",
                name: name.to_string(),
                default_lifetime: false,
            });
        }
        self.pc += 1;
    }

    pub(in crate::move_anim) fn dispatch_extra_task(&mut self, name: &str, argv: &[i32]) -> bool {
        let arg = |i: usize| argv.get(i).copied().unwrap_or(0);
        if name == "GetIsDoomDesireHitTurn" {
            self.args[ARG_RET_ID] = i32::from(self.turn == 2);
            self.pc += 1;
            return true;
        }
        match name {
            "AnimTask_GetBattleTerrain" => {
                self.args[0] = self.battle_terrain;
                self.pc += 1;
                return true;
            }
            "AnimTask_GetRolloutCounter" => {
                let dst = arg(0).clamp(0, 15) as usize;
                self.args[dst] = i32::from(self.rollout_counter) - 1;
                self.pc += 1;
                return true;
            }
            "AnimTask_GetSeismicTossDamageLevel" => {
                self.args[ARG_RET_ID] = if self.move_damage < 33 {
                    0
                } else if self.move_damage < 66 {
                    1
                } else {
                    2
                };
                self.pc += 1;
                return true;
            }
            "AnimTask_GetTargetIsAttackerPartner" => {
                let partner = self.double_participants.is_some()
                    && (self.attacker_slot() ^ 2) == self.battler_slot_of(ANIM_TARGET);
                self.args[ARG_RET_ID] = i32::from(partner);
                self.pc += 1;
                return true;
            }
            "AnimTask_GetTargetSide" => {
                self.args[ARG_RET_ID] = i32::from(self.battler_slot_of(ANIM_TARGET) & 1 != 0);
                self.pc += 1;
                return true;
            }
            "AnimTask_GetWeather" => {
                self.args[ARG_RET_ID] = self.anim_weather;
                self.pc += 1;
                return true;
            }
            "AnimTask_InitAttackerFadeFromInvisible" => {
                self.blend_eva = Some(0);
                self.blend_evb = Some(16);
                self.pc += 1;
                return true;
            }
            "AnimTask_BlendBackground" => {
                for task in &mut self.visual_tasks {
                    if let TaskMachine::Extra(extra) = &mut task.machine {
                        if let ExtraTask::Sandstorm(storm) = &mut **extra {
                            storm.tint = Some((rgb555_target(arg(1)), arg(0).clamp(0, 16) as u8));
                        }
                    }
                }
                self.pc += 1;
                return true;
            }
            "AnimTask_CopyPalFadedToUnfaded" => {
                // Overheat snapshots the field first, then the red attacker.
                // Only the latter is faded a second time before restoration.
                if arg(0) == 1 {
                    let slot = self.attacker_slot();
                    self.mon_unfaded = self.mon_palette_blend[slot].map(|(amount, target)| (slot, amount, target));
                }
                self.pc += 1;
                return true;
            }
            "AnimTask_CopyPalUnfadedFromBackup" => {
                if arg(0) == 1 { self.mon_unfaded = None; }
                self.pc += 1;
                return true;
            }
            "AnimTask_CopyPalUnfadedToBackup"
            | "AnimTask_LoadMusicNotesPals"
            | "AnimTask_SporeDoubleBattle" => {
                self.pc += 1;
                return true;
            }
            "AnimTask_SetAttackerInvisibleWaitForSignal" => {
                let slot = self.attacker_slot();
                if self.args[7] != 0x1000 {
                    self.hidden[slot] = true;
                    self.push_task(name, (TaskMachine::Extra(Box::new(ExtraTask::InvisibleUntilSignal { slot })), 0), false);
                    self.visual_tasks.last_mut().unwrap().counted = false;
                }
                self.pc += 1;
                return true;
            }
            "AnimTask_PainSplitMovement" => {
                let slot = self.battler_slot_of(arg(0));
                self.push_extra_task(name, ExtraTask::PainSplit { slot, tick: 0, tilt: arg(1) }, false);
                return true;
            }
            "AnimTask_PositionFissureBgOnBattler" => {
                let stop = arg(2) as i16;
                if self.args[7] as i16 != stop {
                    // The crack occupies the first 64 by 128 area of BG3.
                    // Align its midpoint with the battler's picture.
                    self.bg_scroll = [(32 - self.anchor(arg(0)).coord_x()) as i16,
                                      (64 - self.pic_offset_y_side(arg(0))) as i16];
                    self.bg_small_screen = true;
                    self.current_task_priority = arg(1).clamp(0, 255) as u8;
                    self.push_task(name, (TaskMachine::Extra(Box::new(ExtraTask::FissureBg { stop })), 0), false);
                    self.visual_tasks.last_mut().unwrap().counted = false;
                }
                self.pc += 1;
                return true;
            }
            "AnimTask_SetCamouflageBlend" => {
                let color_word = match self.battle_terrain {
                    1 => 0x09E0,
                    2 => 0x2F1E,
                    3 => 0x4800,
                    4 | 5 => 0x7ECB,
                    6 => 0x2A16,
                    7 => 0x0D2E,
                    8 | 9 => 0x7FFF,
                    _ => 0x0B0C,
                };
                let mask = self.selected_palette_mask(arg(0));
                let mut task = battle_palette::BattlePaletteTask {
                    tag: None, mask,
                    delay: arg(1).max(0) as u16,
                    counter: 0,
                    amount: arg(2) as i16,
                    target: arg(3) as i16,
                    color: rgb555_target(color_word),
                };
                if task.step(
                    &mut self.bg_palette_blend,
                    &mut self.mon_palette_blend,
                    &self.raw_bg_base,
                    &mut self.raw_bg_faded,
                    &mut self.tag_palette,
                ) {
                    self.push_task(name, (TaskMachine::BattlePal(task), 0), false);
                } else if self.main_move_controller && !self.native_frame_open {
                    // A zero-step palette restore has no live task to visit
                    // in finish_new_palette_callbacks. BG copies still follow
                    // the restored OBJ palette in this RunTasks pass.
                    for copy in self.mon_bg_copies.iter_mut().flatten().filter(|c| c.follow) {
                        copy.follow_palette(&self.mon_palette_blend, &mut self.bg_palette_blend);
                    }
                }
                self.pc += 1;
                return true;
            }
            "AnimTask_BlendNonAttackerPalettes" => {
                let attacker = self.attacker_slot();
                let mut mask = 0u32;
                for id in 0..4 {
                    if id != attacker && self.visible_anim_battler(id) {
                        mask |= 1 << (16 + id);
                    }
                }
                let mut task = battle_palette::BattlePaletteTask {
                    tag: None, mask,
                    delay: arg(0).max(0) as u16,
                    counter: 0,
                    amount: arg(1) as i16,
                    target: arg(2) as i16,
                    color: rgb555_target(arg(3)),
                };
                if task.step(
                    &mut self.bg_palette_blend,
                    &mut self.mon_palette_blend,
                    &self.raw_bg_base,
                    &mut self.raw_bg_faded,
                    &mut self.tag_palette,
                ) {
                    self.push_task(name, (TaskMachine::BattlePal(task), 0), false);
                }
                self.pc += 1;
                return true;
            }
            "AnimTask_BlendPalInAndOutByTag" => {
                let total = (2 * arg(2).max(0) * arg(3).max(1) * arg(4).max(0)) as u32;
                if total == 0 {
                    self.pc += 1;
                    return true;
                }
                self.push_extra_task(name, ExtraTask::PulseTag {
                    tick: 0, tag: arg(0), color: rgb555_target(arg(1)),
                    amplitude: arg(2), delay: arg(3).max(1), total: total as i32,
                }, false);
                return true;
            }
            "AnimTask_CycleMagicalLeafPal" => {
                self.push_extra_task(name, ExtraTask::MagicalLeaf { tick: 0 }, false);
                return true;
            }
            "AnimTask_MoveSkyUppercutBg" => {
                let dx = if self.target_is_player { 5 } else { -5 };
                // The initializer also scrolls, before the first countdown step.
                self.push_extra_task(name, ExtraTask::SkyUppercut { delay: arg(0) + 1, dx }, true);
                return true;
            }
            "AnimTask_MoveSeismicTossBg" => {
                self.push_extra_task(name, ExtraTask::SeismicTossRise { tick: 0 }, true);
                return true;
            }
            "AnimTask_SeismicTossBgAccelerateDownAtEnd" => {
                self.push_extra_task(name, ExtraTask::SeismicTossShake { base: self.bg_scroll[1], phase: 0 }, true);
                return true;
            }
            "AnimTask_ShrinkTargetCopy" => {
                let slot = self.battler_slot_of(ANIM_TARGET);
                if self.hidden[slot] {
                    self.pc += 1;
                    return true;
                }
                self.mon_bg_hidden[slot] = false;
                self.picture_matrix[slot] = Some((256, 0, 0, 256));
                self.scaling_oam[slot] = Some(battler_affine::Oam::capture(
                    &self.battlers[slot], self.picture_matrix[slot], self.shakes[slot]));
                self.picture_alpha[slot] = self.blend_eva.unwrap_or(16);
                let height = 64 - 2 * self.picture_y_delta(slot, false);
                self.push_extra_task(
                    name,
                    ExtraTask::ShrinkTargetCopy {
                        slot,
                        is_player: slot & 1 == 0,
                        height,
                        speed: arg(0) as i16,
                        steps_left: arg(1).max(1) as i16,
                        acc: 0,
                        scale: 0x100,
                        phase: 0,
                    },
                    false,
                );
                return true;
            }
            "AnimTask_ConversionAlphaBlend" => {
                self.push_extra_task(name, ExtraTask::ConversionAlpha { tick: 0, alpha: 0, phase: 0 }, true);
                return true;
            }
            "AnimTask_StartSinAnimTimer" => {
                self.args[7] = 0;
                self.push_extra_task(name, ExtraTask::StartSinTimer { left: arg(0) as i16 }, false);
                return true;
            }
            "SoundTask_AdjustPanningVar" => {
                let src = self.adjust_pan(i32::from(arg(0) as i8)) as i16;
                let dst = self.adjust_pan(i32::from(arg(1) as i8)) as i16;
                let inc = calc_pan_increment(src, dst, i16::from(arg(2) as i8));
                let wait = arg(3) as i16;
                self.push_extra_task(
                    name,
                    ExtraTask::AdjustPan { cur: src, target: dst, inc, wait, timer: 0 },
                    true,
                );
                return true;
            }
            "AnimTask_CreateRaindrops" => {
                let origin = (
                    self.anchor(ANIM_ATTACKER).coord_x() as i16,
                    self.pic_offset_y_side(ANIM_ATTACKER) as i16,
                );
                self.push_extra_task(
                    name,
                    ExtraTask::Raindrops {
                        tick: 0,
                        interval: arg(1).max(1) as i16,
                        total: arg(2).max(1) as i16,
                        origin,
                    },
                    true,
                );
                return true;
            }
            "AnimTask_CreateSmallSolarBeamOrbs" => {
                // data[0] starts 0 (first call spawns at ++data[0]==7? Wait: data[0] starts 6 in C? Let's check:
                // in battle_anim_grass.c: if (++data[0] == 7) { data[0]=0; ++data[1]; } if (data[1]==15) Destroy!
                // Wait: 15 * 7 = 105 calls when data[0] starts 0! Let's check exact init in SolarBeam below: data[0] is 0 -> 105 calls!
                self.push_extra_task(name, ExtraTask::Calls { left: 105 }, true);
                return true;
            }
            "AnimTask_CurseStretchingBlackBg" => {
                self.push_extra_task(name, ExtraTask::CurseBlackBg { step: 0 }, false);
                return true;
            }
            "AnimTask_FlashAnimTagWithColor" => {
                begin_tag_fade(&mut self.palette_fade, arg(0), arg(4), arg(3));
                self.push_extra_task(
                    name,
                    ExtraTask::FlashAnimTag {
                        tag: arg(0),
                        timer: arg(1) as i16,
                        delay_flags: arg(1) as i16,
                        flashes_left: arg(2) as i16,
                        color1: arg(3),
                        amt1: arg(4),
                        color2: arg(5),
                        amt2: arg(6),
                        phase: 0,
                    },
                    false,
                );
                return true;
            }
            "AnimTask_MoonlightEndFade" => {
                // A self-targeted move still lights both sides of the field.
                let attacker = self.attacker_slot();
                let target = attacker ^ 1;
                begin_script_fade(
                    &mut self.palette_fade,
                    F_PAL_ATTACKER | F_PAL_TARGET | F_PAL_ATK_PARTNER | F_PAL_DEF_PARTNER,
                    0,
                    0,
                    16,
                    0x7FBB,
                    attacker,
                    target,
                    self.double_participants.is_some(),
                );
                self.push_extra_task(name, ExtraTask::MoonlightEndFade { phase: 0, timer: 0, step: 0 }, true);
                return true;
            }
            "AnimTask_MorningSunLightBeam" => {
                if !matches!(self.video_work, Some(VideoWork::LoadWindow { .. })) {
                    self.video_work = Some(VideoWork::LoadWindow { resume: self.frame + 1 });
                    return true;
                }
                self.video_work = Some(VideoWork::FinishBgLoad { frame: self.frame });
                let pan = self.adjust_pan(SOUND_PAN_ATTACKER);
                self.push_extra_task(
                    name,
                    ExtraTask::MorningSun { phase: 0, alpha: 0, uploaded: 0, beam: 0, delay: 0, pan },
                    self.native_frame_open,
                );
                return true;
            }
            "AnimTask_DrillPeckHitSplats" => {
                self.push_extra_task(name, ExtraTask::DrillPeckSplats { angle: 0 }, true);
                return true;
            }
            "AnimTask_AirCutterProjectile" => {
                let mut a0 = arg(0) as i16;
                let mut a1 = arg(1) as i16;
                let mut a2 = arg(2) as i16;
                if self.battler_slot_of(ANIM_TARGET) & 1 == 0 {
                    a0 = a0.wrapping_neg();
                    a1 = a1.wrapping_neg();
                    a2 = if (a2 & 1) != 0 { a2 & !1 } else { a2 | 1 };
                }
                let ax = self.anchor(ANIM_ATTACKER).coord_x() as i16;
                let (tx0, ty0) = if self.double_participants.is_some()
                    && self.visible_anim_battler(self.battler_slot_of(3))
                {
                    self.average_target_position(false)
                } else {
                    let t = self.anchor(ANIM_TARGET);
                    (t.coord_x(), t.coord_y())
                };
                let tx = (tx0 as i16).wrapping_add(a0);
                let x_diff = (tx - ax).abs();
                let d5 = q8_8_mul(x_diff, q8_8_inv(a2 & !1));
                let d6 = q8_8_mul(d5, 0x80);
                let ay = self.anchor(ANIM_ATTACKER).coord_y();
                let dx = i32::from(tx) - i32::from(ax);
                let dy = ty0 + i32::from(a1) - ay;
                let speed = [dx.signum() * i32::from(a2 & !1), (dy << 8) / i32::from(d5.max(1))];
                let wave = AirWave::new(d5.wrapping_sub(d6), (ay - self.pic_offset_y_side(ANIM_ATTACKER)) as i16,
                    self.picture_subpriority(ANIM_TARGET), [dx, dy], speed);
                let pan = self.adjust_pan(-SOUND_PAN_TARGET);
                self.push_extra_task(
                    name,
                    ExtraTask::AirCutter {
                        phase: 0,
                        timer: 0,
                        delay: arg(3) as i16,
                        spawned_count: 0,
                        pan,
                        child_timers: Vec::new(),
                        wave,
                    },
                    false,
                );
                return true;
            }
            "AnimTask_ElectricChargingParticles" => {
                self.push_extra_task(
                    name,
                    ExtraTask::ElectricCharging {
                        side: arg(0),
                        point: 0,
                        left_to_spawn: arg(1) as i16,
                        timer: 0,
                        interval: arg(2) as i16,
                        stage: 0,
                        stage_count: 0,
                        stage_limit: arg(3) as i16,
                        children: Vec::new(),
                    },
                    false,
                );
                return true;
            }
            "AnimTask_ShockWaveProgressingBolt" => {
                let ay = self.pic_offset_y_side(ANIM_ATTACKER) as i16;
                let pan1 = self.adjust_pan(SOUND_PAN_ATTACKER) as i16;
                let pan2 = self.adjust_pan(SOUND_PAN_TARGET) as i16;
                self.push_extra_task(
                    name,
                    ExtraTask::ShockWaveBolt {
                        start_y: ay,
                        stride: ((self.anchor(ANIM_TARGET).coord_x() - self.anchor(ANIM_ATTACKER).coord_x()) / 5) as i16,
                        state: 0,
                        timer: 0,
                        leg: 0,
                        y: ay,
                        target_y: 4,
                        dir: -1,
                        tile: 7,
                        hold: 12,
                        pan: pan1,
                        pan_step: (pan2 - pan1) / 3,
                        children: Vec::new(),
                    },
                    true,
                );
                return true;
            }
            "AnimTask_ShockWaveLightning" => {
                let end_y = (self.anchor(ANIM_TARGET).coord_y() + 32) as i16;
                let mut y = end_y;
                while y > 16 {
                    y -= 32;
                }
                self.push_extra_task(
                    name,
                    ExtraTask::ShockWaveLightning {
                        anchor_y: self.pic_offset_y_side(ANIM_TARGET) as i16,
                        state: 0,
                        timer: 0,
                        y,
                        end_y,
                        children: Vec::new(),
                    },
                    true,
                );
                return true;
            }
            "AnimTask_Rollout" => {
                let slot = self.attacker_slot();
                self.queued_shake_oam_x[slot] = Some(self.battlers[slot].x2);
                self.queued_shake_oam_y[slot] = Some(self.battlers[slot].y2);
                let ax = self.anchor(ANIM_ATTACKER).coord_x() as i16;
                let ay = (self.anchor(ANIM_ATTACKER).coord_y() + 24) as i16;
                let tx = self.anchor(ANIM_TARGET).coord_x() as i16;
                let ty = if self.double_participants.is_some()
                    && (slot ^ 2) == self.battler_slot_of(ANIM_TARGET)
                {
                    ay
                } else {
                    (self.anchor(ANIM_TARGET).coord_y() + 24) as i16
                };
                let rc = if (1..=5).contains(&self.rollout_counter) {
                    self.rollout_counter
                } else {
                    1
                };
                let steps: i16 = if rc == 1 { 32 } else { 48 - i16::from(rc) * 8 };
                let v5 = if steps < 0 { i32::from(steps) + 7 } else { i32::from(steps) };
                let dirt_interval = ((v5 >> 3) - 1) as i16;
                let dx = ((i32::from(tx) - i32::from(ax)) * 8 / i32::from(steps)) as i16;
                let dy = ((i32::from(ty) - i32::from(ay)) * 8 / i32::from(steps)) as i16;
                let pan1 = self.adjust_pan(SOUND_PAN_ATTACKER) as i16;
                let pan2 = self.adjust_pan(SOUND_PAN_TARGET) as i16;
                let pan_step = (pan2 - pan1) / steps;
                self.push_extra_task(
                    name,
                    ExtraTask::Rollout {
                        state: 0,
                        slot,
                        counter: 0,
                        hold: 0,
                        steps_left: steps,
                        dirt_interval,
                        dx,
                        dy,
                        acc_x: 0,
                        acc_y: 0,
                        pan: pan1,
                        pan_step,
                        rollout_val: rc,
                        start_y: ay - self.pic_offset_y_side(ANIM_ATTACKER) as i16,
                        elapsed: 0,
                        right: true,
                        children: Vec::new(),
                    },
                    false,
                );
                return true;
            }
            "AnimTask_TormentAttacker" => {
                let slot = self.attacker_slot();
                let height = 64 - 2 * self.picture_y_delta(slot, false);
                let pan = self.adjust_pan(SOUND_PAN_ATTACKER);
                self.push_extra_task(
                    name,
                    ExtraTask::Torment {
                        state: 0,
                        slot,
                        height,
                        count: 0,
                        wait: 0,
                        aff_step: 0,
                        xscale: 256,
                        yscale: 256,
                        pan,
                        bubbles_timer: 0,
                    },
                    false,
                );
                return true;
            }
            "AnimTask_LeafBlade" => {
                let (w, h) = self.mon_pic_size_side(ANIM_TARGET);
                let dir = if self.battler_slot_of(ANIM_TARGET) & 1 == 1 { 1 } else { -1 };
                let dy = 56 - 64 * dir - self.pic_offset_y_side(ANIM_TARGET);
                self.push_extra_task(name, ExtraTask::LeafBlade(LeafBlade {
                    tick: 0, start: (-dy, dy), origin: (-dy, dy),
                    corner: ((w / 2 + 10) * dir, h / 2 + 10),
                    sub: self.picture_subpriority(ANIM_TARGET), path: ArcFlight::default(),
                }), false);
                return true;
            }
            "AnimTask_Hail" => {
                let double = self.double_participants.is_some();
                let mut vis = [false; 4];
                let mut coords = [(0i16, 0i16); 4];
                let mut sizes = [(64i16, 64i16); 4];
                for id in 0..4 {
                    vis[id] = self.visible_anim_battler(id);
                    let y_pic = (self.battlers[id].y
                        + self.picture_y_delta(id, true)
                        + if id & 1 == 0 { 8 } else { 0 })
                    .min(MON_PIC_BOTTOM_CAP);
                    coords[id] = (self.battlers[id].x as i16, y_pic as i16);
                    let (c, _) = firered_data::battle_bg::mon_coords(self.species_at(id));
                    sizes[id] = if id & 1 == 0 {
                        (c.back_w as i16, c.back_h as i16)
                    } else {
                        (c.front_w as i16, c.front_h as i16)
                    };
                }
                self.push_extra_task(
                    name,
                    ExtraTask::Hail {
                        state: 0,
                        wait: 0,
                        sub: 0,
                        idx: 0,
                        delay: 0,
                        vis,
                        coords,
                        sizes,
                        double,
                        origin: coords[self.attacker_slot()],
                    },
                    false,
                );
                return true;
            }
            "AnimTask_WaterSport" => {
                self.push_extra_task(name, ExtraTask::WaterSport(water::Sport::new(self)), false);
                return true;
            }
            "AnimTask_WaterSpoutLaunch" => {
                let launch = water::Launch::new(self);
                let slot = launch.slot;
                self.scaling_oam[slot] = Some(battler_affine::Oam::capture(
                    &self.battlers[slot], self.picture_matrix[slot], self.shakes[slot]));
                self.push_extra_task(name, ExtraTask::WaterSpoutLaunch(launch), false);
                return true;
            }
            "AnimTask_WaterSpoutRain" => {
                self.push_extra_task(name, ExtraTask::WaterSpoutRain(water::Rain::new(self)), false);
                return true;
            }
            "AnimTask_DigDownMovement" => {
                let slot = self.attacker_slot();
                if arg(0) == 0 {
                    self.push_extra_task(
                        name,
                        ExtraTask::DigDown { slot, state: 0, sine_idx: 0, rise: 0, sub: 0 },
                        true,
                    );
                } else {
                    self.hidden[slot] = true;
                    self.battlers[slot].x2 = 0;
                    self.battlers[slot].y2 = 0;
                    self.pc += 1;
                }
                return true;
            }
            "AnimTask_DigUpMovement" => {
                let slot = self.attacker_slot();
                self.hidden[slot] = false;
                if arg(0) == 0 {
                    // Chained case 0 runs in init; case 1 destroys on next callback (1 call).
                    self.push_extra_task(name, ExtraTask::Calls { left: 1 }, false);
                } else {
                    // Chained case 0 runs in init; case 1 (1) + case 2 (1) + case 3 (12) + case 4 (1) = 15 calls.
                    self.push_extra_task(name, ExtraTask::Calls { left: 15 }, false);
                }
                return true;
            }
            "AnimTask_AcidArmor" => {
                let slot = self.attacker_slot();
                let bottom = self.anchor(ANIM_ATTACKER).coord_y() + 32;
                self.push_extra_task(name, ExtraTask::AcidArmor { slot, bottom, tick: 0 }, false);
                return true;
            }
            "AnimTask_AlphaFadeIn" => {
                let d0 = (arg(2) - arg(0)).abs();
                let d1 = (arg(3) - arg(1)).abs();
                let pairs = d0.max(d1) * 2 - i32::from(d0 > d1);
                let calls = (pairs.max(1) * (arg(4).max(0) + 1)) as u32;
                self.push_extra_task(name, ExtraTask::Calls { left: calls }, false);
                return true;
            }
            "AnimTask_AttackerFadeToInvisible" | "AnimTask_AttackerFadeFromInvisible" => {
                let slot = self.attacker_slot();
                let entering = name == "AnimTask_AttackerFadeFromInvisible";
                let camouflage = self.entry_name == "Move_CAMOUFLAGE";
                self.picture_alpha[slot] = if entering { 0 } else { 16 };
                // Ordinary OBJ alpha changes leave the BG copy opaque.
                // This task explicitly targets the attacker's BG layer.
                for copy in self.mon_bg_copies.iter_mut().flatten().filter(|c| c.id == slot) {
                    copy.fade_with_actor = true;
                }
                self.push_extra_task(name, ExtraTask::AttackerFade {
                    slot, tick: 0, period: arg(0).max(0) + 1, entering, camouflage,
                }, false);
                return true;
            }
            "AnimTask_BarrageBall" => {
                let origin = (self.anchor(ANIM_ATTACKER).coord_x(), self.pic_offset_y_side(ANIM_ATTACKER));
                let (x, y) = self.projectile_target(false);
                let arc = ArcFlight::unstepped(16, origin, (x, y + 10), -32);
                self.push_extra_task(name, ExtraTask::Barrage { tick: 0, arc }, false);
                return true;
            }
            "AnimTask_DestinyBondWhiteShadow" => {
                let attacker = self.anchor(ANIM_ATTACKER);
                // Destiny Bond targets the user in the battle script. The
                // white shadow flies to the battler directly across the field.
                let target = &self.battlers[self.attacker_slot() ^ 1];
                let start_y = self.picture_bottom(self.attacker_slot());
                let end_y = self.picture_bottom(self.attacker_slot() ^ 1);
                let frames = arg(1).max(1);
                let velocity = ((target.coord_x() - attacker.coord_x()) * 16 / frames, (end_y - start_y) * 16 / frames);
                self.sprites.push(AnimSprite::task_child(
                    "sDestinyBondWhiteShadowSpriteTemplate", 10188, ANIM_ATTACKER,
                    (0, (start_y - self.pic_offset_y_side(ANIM_ATTACKER)) as i16), 55,
                    SpriteMachine::DestinyShadow { tick: i32::from(!self.native_frame_open), velocity },
                ));
                let c0 = 48u32.max(arg(0).max(0) as u32 + 1);
                self.push_extra_task(name, ExtraTask::Calls { left: c0 + 50 }, false);
                return true;
            }
            "AnimTask_DoubleTeam" => {
                self.push_extra_task(name, ExtraTask::DoubleTeam {
                    slot: self.attacker_slot(), tick: 0, angle: 0, offsets: [0; 2],
                }, false);
                return true;
            }
            "AnimTask_DragonDanceWaver" => {
                let top = self.anchor(ANIM_ATTACKER).coord_y() - 32;
                self.push_extra_task(name, ExtraTask::DragonWave { top, tick: 0 }, false);
                return true;
            }
            "AnimTask_ExtrasensoryDistortion" => {
                let target = self.battler_slot_of(ANIM_TARGET);
                let (_, elev) = firered_data::battle_bg::mon_coords(self.species_at(target));
                let y_off = self.battlers[target].y - if target & 1 != 0 {
                    i32::from(elev)
                } else {
                    0
                };
                let (step, shift, base_idx) = match arg(0) {
                    0 => (2, 5, 64),
                    1 => (2, 5, 192),
                    _ => (4, 4, 0),
                };
                let y_start = (y_off - 32).max(0) as i16;
                let y_end = (y_off + 32) as i16;
                self.push_extra_task(
                    name,
                    ExtraTask::ExtrasensoryDistortion { step, shift, base_idx, y_start, y_end, state: 0, timer: 0 },
                    false,
                );
                return true;
            }
            "AnimTask_ExtremeSpeedImpact" => {
                let slot = self.battler_slot_of(ANIM_TARGET);
                let dir = if slot & 1 == 0 { 1 } else { -1 };
                self.push_extra_task(name, ExtraTask::SpeedImpact { slot, tick: 0, dir }, false);
                return true;
            }
            "AnimTask_ExtremeSpeedMonReappear" => {
                let slot = self.attacker_slot();
                self.queued_visibility[slot] = Some(self.hidden[slot]);
                self.push_extra_task(name, ExtraTask::SpeedReappear { slot, tick: 0 }, false);
                return true;
            }
            "AnimTask_FacadeColorBlend" => {
                let slot = self.battler_slot_of(arg(0));
                let duration = arg(1).max(0) as u32;
                self.push_extra_task(name, ExtraTask::FacadeBlend { tick: 0, duration, slot }, false);
                return true;
            }
            "AnimTask_FakeOut" => {
                self.push_extra_task(name, ExtraTask::FakeOut { tick: 0 }, false);
                return true;
            }
            "AnimTask_FlailMovement" => {
                if self.anchor_side_of(arg(0)).is_none() {
                    self.pc += 1;
                    return true;
                }
                let slot = self.battler_slot_of(arg(0));
                self.scaling_oam[slot] = Some(battler_affine::Oam::capture(
                    &self.battlers[slot], self.picture_matrix[slot], self.shakes[slot]));
                self.picture_matrix[slot] = Some((256, 0, 0, 256));
                self.push_extra_task(name, ExtraTask::Flail(battler_affine::Flail::new(slot)), false);
                return true;
            }
            "AnimTask_Flash" => {
                self.push_extra_task(name, ExtraTask::Flash { tick: 0 }, false);
                return true;
            }
            "AnimTask_FrozenIceCube" => {
                self.push_extra_task(name, ExtraTask::FrozenIceCube { tick: 0 }, false);
                return true;
            }
            "AnimTask_GlareEyeDots" => {
                let quarter = self.mon_pic_size_side(ANIM_ATTACKER).0 / 4;
                let dx = if self.attacker_slot() & 1 == 0 { quarter } else { -quarter };
                let delta = (
                    self.anchor(ANIM_TARGET).coord_x() - self.anchor(ANIM_ATTACKER).coord_x() - dx,
                    self.pic_offset_y_side(ANIM_TARGET) - self.pic_offset_y_side(ANIM_ATTACKER) + quarter,
                );
                self.push_extra_task(name, ExtraTask::GlareEyeDots { tick: 0, origin: (dx, -quarter), delta }, false);
                return true;
            }
            "AnimTask_GrowAndGrayscale" => {
                let slot = self.battler_slot_of(ANIM_TARGET);
                self.mon_bg_hidden[slot] = false;
                self.gray[slot] = true;
                self.picture_matrix[slot] = Some((208, 0, 0, 208));
                self.picture_alpha[slot] = self.blend_eva.unwrap_or(16);
                self.push_extra_task(name, ExtraTask::GrowAndGrayscale { slot, left: 81 }, false);
                return true;
            }
            "AnimTask_GrudgeFlames" => {
                let dy = (self.anchor(ANIM_ATTACKER).coord_y() - self.pic_offset_y_side(ANIM_ATTACKER)) as i16;
                self.push_extra_task(name, ExtraTask::GrudgeFlames { tick: 0, dy }, false);
                return true;
            }
            "AnimTask_HeartsBackground" | "AnimTask_ScaryFace" |
            "AnimTask_HazeScrollingFog" | "AnimTask_MistBallFog" | "AnimTask_LoadSandstormBackground" => {
                if !matches!(self.video_work, Some(VideoWork::LoadWindow { .. })) {
                    // VBlank transfers the preceding palette fade even
                    // while the background upload is still in progress.
                    *self.drawn_bg_palette_blend = *self.bg_palette_blend;
                    *self.drawn_raw_bg = *self.raw_bg_faded;
                    // Heat Wave starts its pan only after the load returns.
                    if name != "AnimTask_LoadSandstormBackground" {
                        self.sound_paused_through = self.frame + 3;
                    }
                    self.video_work = Some(VideoWork::LoadWindow { resume: self.frame + 2 });
                    return true;
                }
                self.video_work = None;
                let task = match name {
                    "AnimTask_LoadSandstormBackground" => ExtraTask::Sandstorm(Sandstorm {
                        tick: 0, reverse: arg(0) != 0 && !self.attacker_is_player, tint: None,
                    }),
                    "AnimTask_ScaryFace" => ExtraTask::ScaryFace { tick: 0 },
                    "AnimTask_HeartsBackground" => ExtraTask::HeartsBackground { phase: 0, timer: 0, alpha: 0 },
                    _ => {
                        let mist = name == "AnimTask_MistBallFog";
                        ExtraTask::Fog { tick: 0, mist, reverse: mist && !self.attacker_is_player }
                    }
                };
                self.push_extra_task(name, task, false);
                return true;
            }
            "AnimTask_HelpingHandAttackerMovement" => {
                let slot = self.attacker_slot();
                self.push_extra_task(name, ExtraTask::HelpingHand { tick: 0, slot }, false);
                return true;
            }
            "AnimTask_ImprisonOrbs" => {
                self.push_extra_task(name, ExtraTask::ImprisonOrbs { tick: 0 }, false);
                return true;
            }
            "AnimTask_InitMementoShadow" => {
                self.install_mon_bg(ANIM_ATTACKER, false);
                // Only the shadow uses the BG. The attacking OBJ stays
                // visible in front of it while the scanlines are stretched.
                self.mon_bg_hidden[self.attacker_slot()] = false;
                self.pc += 1;
                return true;
            }
            "AnimTask_MementoHandleBg" => {
                self.mon_bg_copies = [None, None];
                self.video_work = Some(VideoWork::ClearWindow { resume: self.frame + 2 });
                self.pc += 1;
                return true;
            }
            "AnimTask_MoveAttackerMementoShadow" | "AnimTask_MoveTargetMementoShadow" => {
                let target = name == "AnimTask_MoveTargetMementoShadow";
                let role = if target { ANIM_TARGET } else { ANIM_ATTACKER };
                let shadow = mon_trace::Memento::new(self, role);
                self.push_extra_task(name, ExtraTask::Memento(shadow), target);
                return true;
            }
            "AnimTask_MoveHeatWaveTargets" => {
                let slot = self.battler_slot_of(ANIM_TARGET);
                let paired = self.double_participants.is_some();
                self.queued_task_oam[slot] = Some(self.shakes[slot]);
                if paired { self.queued_task_oam[slot ^ 2] = Some(self.shakes[slot ^ 2]); }
                self.push_extra_task(name, ExtraTask::HeatWave { slot, paired, tick: 0 }, false);
                return true;
            }
            "AnimTask_NightShadeClone" => {
                // Keep the normal-sized picture on its BG. The real OBJ
                // grows over that copy and returns to unit scale.
                let slot = self.attacker_slot();
                self.mon_bg_hidden[slot] = false;
                self.picture_alpha[slot] = 0;
                self.picture_matrix[slot] = Some((128, 0, 0, 128));
                self.push_extra_task(name, ExtraTask::NightShade {
                    tick: 0, hold: arg(0).max(0) as u32, slot,
                }, false);
                return true;
            }
            "AnimTask_NightmareClone" => {
                self.push_extra_task(name, ExtraTask::Nightmare { tick: 0 }, false);
                return true;
            }
            "AnimTask_OdorSleuthMovement" => {
                self.push_extra_task(name, ExtraTask::OdorSleuth { tick: 0 }, false);
                return true;
            }
            "AnimTask_RapinSpinMonElevation" => {
                let side = if arg(0) == 0 { ANIM_ATTACKER } else { ANIM_TARGET };
                let slot = self.battler_slot_of(side);
                let (_, elev) = firered_data::battle_bg::mon_coords(self.species_at(slot));
                let var0 = self.battlers[slot].y - if slot & 1 != 0 { i32::from(elev) } else { 0 };
                let d0 = var0 + 36;
                let d2 = (var0 - 33).max(0);
                let step = arg(1).max(1);
                // 8 delay calls, then ceil((d0 - d2 + 1) / step) calls until d1 < d2!
                let shrink = ((d0 - d2) / step + 1).max(1) as u32;
                self.push_extra_task(name, ExtraTask::RapidSpin {
                    tick: 0, duration: 8 + shrink as i32, top: d2, bottom: d0, step, reveal: arg(2) != 0,
                }, false);
                return true;
            }
            "AnimTask_ShakeAndSinkMon" => {
                let slot = self.battler_slot_of(arg(0));
                if !self.native_frame_open {
                    self.queued_shake_oam_x[slot] = Some(self.battlers[slot].x2);
                    self.queued_shake_oam_y[slot] = Some(self.battlers[slot].y2);
                }
                self.push_extra_task(name, ExtraTask::ShakeAndSink {
                    slot, tick: 0, amplitude: arg(1), period: arg(2).max(0) + 1,
                    speed: arg(3), length: arg(4).max(1),
                }, true);
                return true;
            }
            "AnimTask_RockMonBackAndForth" => {
                if arg(1) == 0 || self.anchor_side_of(arg(0)).is_none() {
                    self.pc += 1;
                    return true;
                }
                let slot = self.battler_slot_of(arg(0));
                if !self.native_frame_open {
                    self.scaling_oam[slot] = Some(battler_affine::Oam::capture(
                        &self.battlers[slot], self.picture_matrix[slot], self.shakes[slot]));
                }
                self.push_extra_task(name, ExtraTask::RockMon {
                    slot, tick: 0, span: 8 - 2 * arg(2).clamp(0, 2), cycles: arg(1).max(1),
                }, false);
                return true;
            }
            "AnimTask_SketchDrawMon" => {
                let (_, h) = self.mon_pic_size_side(ANIM_TARGET);
                let duration = 22 + (h.max(1) as u32 - 1) * 4;
                let bottom = self.anchor(ANIM_TARGET).coord_y() + 32;
                self.push_extra_task(name, ExtraTask::Sketch { tick: 0, duration, bottom }, false);
                return true;
            }
            "AnimTask_SkullBashPosition" => {
                match arg(0) {
                    0 => self.push_extra_task(name, ExtraTask::Calls { left: 52 }, false),
                    1 => self.push_extra_task(name, ExtraTask::Calls { left: 9 }, false),
                    _ => self.pc += 1,
                }
                return true;
            }
            "AnimTask_SmellingSaltsSquish" => {
                if arg(0) == ANIM_ATTACKER || self.anchor_side_of(arg(0)).is_none() || arg(1) <= 0 {
                    self.pc += 1;
                    return true;
                }
                let slot = self.battler_slot_of(arg(0));
                let height = 64 - 2 * self.picture_y_delta(slot, false);
                self.scaling_oam[slot] = Some(battler_affine::Oam::capture(
                    &self.battlers[slot], self.picture_matrix[slot], self.shakes[slot]));
                self.picture_matrix[slot] = Some((256, 0, 0, 256));
                self.push_extra_task(name, ExtraTask::SmellingSalts {
                    tick: 0, cycles: arg(1) as u32, slot, height,
                }, false);
                return true;
            }
            "AnimTask_SpeedDust" => {
                let base_y = self.anchor(ANIM_ATTACKER).coord_y() - self.pic_offset_y_side(ANIM_ATTACKER);
                self.push_extra_task(name, ExtraTask::SpeedDust { tick: 0, base_y: base_y as i16 }, false);
                return true;
            }
            "AnimTask_SpiteTargetShadow" => {
                let slot = self.battler_slot_of(ANIM_TARGET);
                self.push_extra_task(name, ExtraTask::SpiteShadow { tick: 0, slot }, false);
                return true;
            }
            "AnimTask_SquishAndSweatDroplets" => {
                if arg(1) <= 0 || self.anchor_side_of(arg(0)).is_none() {
                    self.pc += 1;
                    return true;
                }
                let side = arg(0);
                let slot = self.battler_slot_of(side);
                let height = 64 - 2 * self.picture_y_delta(slot, false);
                self.scaling_oam[slot] = Some(battler_affine::Oam::capture(
                    &self.battlers[slot], self.picture_matrix[slot], self.shakes[slot]));
                self.picture_matrix[slot] = Some((256, 0, 0, 256));
                self.push_extra_task(name, ExtraTask::SquishAndSweat {
                    tick: 0, cycles: arg(1) as u32, side, slot, height,
                }, false);
                return true;
            }
            "AnimTask_TeeterDanceMovement" => {
                let slot = self.attacker_slot();
                self.queued_task_oam[slot] = Some(self.shakes[slot]);
                self.push_extra_task(name, ExtraTask::TeeterDance { slot, tick: 0 }, false);
                return true;
            }
            "AnimTask_Teleport" => {
                let slot = self.attacker_slot();
                let height = 64 - 2 * self.picture_y_delta(slot, false);
                self.scaling_oam[slot] = Some(battler_affine::Oam::capture(
                    &self.battlers[slot], self.picture_matrix[slot], self.shakes[slot]));
                self.picture_matrix[slot] = Some((256, 0, 0, 256));
                self.push_extra_task(name, ExtraTask::Teleport { tick: 0, slot, height }, false);
                return true;
            }
            "AnimTask_ThrashMoveMonVertical" => {
                let slot = self.attacker_slot();
                self.push_extra_task(name, ExtraTask::Thrash { slot, tick: 0 }, false);
                return true;
            }
            "AnimTask_TransparentCloneGrowAndShrink" => {
                let Some(side) = self.anchor_side_of(arg(0)) else {
                    self.pc += 1;
                    return true;
                };
                let slot = self.battler_slot_of(side);
                let species = self.species_at(slot).to_string();
                let back = slot & 1 == 0;
                let (coords, _) = firered_data::battle_bg::mon_coords(&species);
                let x = self.battlers[slot].coord_x();
                let y = self.battlers[slot].coord_y()
                    + if back { i32::from(coords.back_y) } else { i32::from(coords.front_y) };
                let height = 64 - 2 * self.picture_y_delta(slot, false);
                let priority = if self.mon_bg_copies.iter().flatten().any(|copy| copy.id == slot) || slot == 0 || slot == 3 {
                    2
                } else {
                    1
                };
                self.push_extra_task(
                    name,
                    ExtraTask::TransparentClone {
                        species,
                        back,
                        x,
                        y,
                        height,
                        priority,
                        state: 0,
                        d1: 0,
                    },
                    false,
                );
                return true;
            }
            "AnimTask_VoltTackleAttackerReappear" => {
                let slot = self.attacker_slot();
                let (x2, step_x) = if slot & 1 == 0 { (-32, 2) } else { (32, -2) };
                // Reappearance changes the hidden bit after the current
                // OAM has been built. Save it alongside the old position.
                if self.native_frame_open { self.queued_visibility[slot] = Some(self.hidden[slot]); }
                self.push_extra_task(
                    name,
                    ExtraTask::VoltTackleReappear { slot, state: 0, timer: 0, blinks: 0, x2, step_x },
                    true,
                );
                return true;
            }
            "AnimTask_Withdraw" => {
                let slot = self.attacker_slot();
                let player = self.attacker_is_player;
                if !self.native_frame_open {
                    self.queued_rot_oam[slot] = Some(self.sprite_rot[slot]);
                    if !self.mon_bg_copies.iter().flatten().any(|copy| copy.id == slot) {
                        self.queued_task_oam[slot] = Some(self.shakes[slot]);
                    }
                }
                self.push_extra_task(
                    name,
                    ExtraTask::Withdraw {
                        slot,
                        player,
                        d0: 0,
                        phase: 0,
                        hold: 0,
                    },
                    false,
                );
                return true;
            }
            _ => false,
        }
    }
}
