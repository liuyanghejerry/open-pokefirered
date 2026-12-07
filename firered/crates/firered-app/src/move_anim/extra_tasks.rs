use super::*;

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

fn leaf_blade_pos_factor(x1: i16, x2: i16, y1: i16, y2: i16) -> i16 {
    let dx = (i32::from(x2) - i32::from(x1)).abs();
    let dy = (i32::from(y2) - i32::from(y1)).abs();
    if dy == 0 {
        0
    } else if dx < dy {
        -8
    } else {
        8
    }
}

pub(in crate::move_anim) enum ExtraTask {
    Calls { left: u32 },
    WaitArg7I16 { stop: i16, scroll_bg3_y: i16 },
    WaitArg7Eq { stop: i32, scroll_bg3_y: i16 },
    InvisibleUntilSignal { slot: usize },
    FissureBg { stop: i16 },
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
    FlashAnimTag {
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
    MorningSun { phase: u8, alpha: i16, beam: u8, delay: u8, pan: i32 },
    DrillPeckSplats { angle: i16 },
    AirCutter {
        phase: u8,
        timer: i16,
        delay: i16,
        spawned_count: u8,
        pan: i32,
        child_timers: Vec<i16>,
        first_leg: i16,
    },
    ElectricCharging {
        left_to_spawn: i16,
        timer: i16,
        interval: i16,
        stage: i16,
        stage_count: i16,
        stage_limit: i16,
        children: Vec<i16>,
    },
    ShockWaveBolt {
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
    LeafBlade {
        state: u16,
        next_state: u16,
        pause_timer: i16,
        trail_toggle: i16,
        arc_left: i16,
        children: Vec<(i16, i16)>,
    },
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
        children: Vec<(i16, i16, i16, i16, bool, u8, i16)>,
    },
    WaterSport {
        state: u8,
        slot_sign: i16,
        timer: i16,
        spawn_toggle: i16,
        x: i16,
        passes: i16,
        landed_any: bool,
        children: Vec<(u8, i16)>,
    },
    WaterSpoutLaunch {
        state: u8,
        slot: usize,
        power: i16,
        timer: i16,
        wobble: i16,
        squash_left: i16,
        base_x: i16,
        base_y: i16,
        children: Vec<(u8, i16, i16, i16, i16, i16)>,
    },
    WaterSpoutRain {
        state: u8,
        timer: i16,
        spawned: i16,
        total: i16,
        x_base: i16,
        x_span: i16,
        y_base: i16,
        x_seed: i16,
        sine_idx: u8,
        hit_any: bool,
        shook: bool,
        falls: Vec<(i16, i16)>,
        splats: Vec<(i16, i16)>,
    },
    DigDown {
        slot: usize,
        state: u8,
        sine_idx: u8,
        rise: i16,
        sub: i16,
    },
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
    HeartsBackground {
        phase: u8,
        timer: u8,
        alpha: u8,
    },
}

impl ExtraTask {
    pub(in crate::move_anim) fn step(&mut self, ctx: &mut AnimCtx) -> bool {
        match self {
            ExtraTask::Calls { left } => {
                if *left <= 1 {
                    false
                } else {
                    *left -= 1;
                    true
                }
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
                        let s = (*y_start).clamp(0, 111) as usize;
                        let e = (*y_end).clamp(0, 111) as usize;
                        for y in s..=e {
                            let mut var2 = table[(sine_idx as usize) & 0xFF] >> *shift;
                            if var2 > 0 {
                                var2 += *timer & 3;
                            } else if var2 < 0 {
                                var2 -= *timer & 3;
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
                        let scale = 256 - (i32::from(table[(*d1 as usize) & 0xFF]) >> 1);
                        let matrix = if scale != 0 { 0x10000 / scale } else { 256 };
                        let displayed = ((*height << 8) / matrix).min(128);
                        let y_off = (*height - displayed) / 2;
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
            ExtraTask::WaitArg7I16 { stop, scroll_bg3_y } => {
                if *scroll_bg3_y != 0 {
                    ctx.bg_scroll[1] = ctx.bg_scroll[1].wrapping_add(*scroll_bg3_y);
                }
                if *ctx.arg7 as i16 == *stop {
                    if *scroll_bg3_y != 0 {
                        ctx.bg_scroll[1] = 0;
                    }
                    false
                } else {
                    true
                }
            }
            ExtraTask::WaitArg7Eq { stop, scroll_bg3_y } => {
                ctx.bg_scroll[1] = ctx.bg_scroll[1].wrapping_add(*scroll_bg3_y);
                if *ctx.arg7 == *stop {
                    ctx.bg_scroll[1] = 0;
                    false
                } else {
                    true
                }
            }
            ExtraTask::InvisibleUntilSignal { slot } => {
                if *ctx.arg7 == 0x1000 {
                    ctx.hidden[*slot] = false;
                    false
                } else {
                    ctx.hidden[*slot] = true;
                    true
                }
            }
            ExtraTask::FissureBg { stop } => *ctx.arg7 as i16 != *stop,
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
                        ctx.battlers[*slot].x2 = 0;
                        ctx.battlers[*slot].y2 = 0;
                        *phase = 2;
                    }
                    true
                } else {
                    *phase += 1;
                    *phase < 4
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
                *ctx.arg7 = (*ctx.arg7 + 3) & 0xFF;
                *left -= 1;
                *left >= 0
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
                    ctx.spawned.push(AnimSprite {
                        template: "gRainDropSpriteTemplate".into(),
                        kind: SpriteKind::Particle,
                        side: ANIM_ATTACKER,
                        x: rx - origin.0,
                        y: ry - origin.1,
                        anchor_override: Some(ANIM_ATTACKER),
                        tag: 0,
                        variant: 0,
                        flip: (false, false),
                        subpriority: 4,
                        oam_priority: ANIM_OAM_PRIORITY,
                        oam_order: usize::MAX,
                        gust_palette_rotation: 0,
                        age: 0,
                        machine: SpriteMachine::Raindrop { steps: 0, x2: 0, y2: 0 },
                        default_lifetime: false,
                        affine: None,
                        counted: false,
                    });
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
            ExtraTask::FlashAnimTag {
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
                    begin_script_fade(
                        ctx.fade,
                        0,
                        0,
                        amt,
                        amt,
                        col,
                        ctx.attacker_slot,
                        ctx.target_slot,
                        ctx.battler_count == 4,
                    );
                    *delay_flags ^= 0x100;
                    *timer = *delay_flags & 0xFF;
                    *flashes_left -= 1;
                    true
                } else if !ctx.fade_active() {
                    begin_script_fade(
                        ctx.fade,
                        0,
                        0,
                        0,
                        0,
                        0,
                        ctx.attacker_slot,
                        ctx.target_slot,
                        ctx.battler_count == 4,
                    );
                    false
                } else {
                    true
                }
            }
            ExtraTask::MoonlightEndFade { phase, timer, step } => match *phase {
                0 => {
                    *timer += 1;
                    if *timer > 0 {
                        *timer = 0;
                        *step += 1;
                        if *step > 15 {
                            *phase = 1;
                        }
                    }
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
                            0x7FBD,
                            ctx.attacker_slot,
                            ctx.target_slot,
                            ctx.battler_count == 4,
                        );
                        *phase = 3;
                    }
                    true
                }
                _ => ctx.fade_active(),
            },
            ExtraTask::MorningSun { phase, alpha, beam, delay, pan } => match *phase {
                0 => {
                    ctx.emit_se(172, *pan);
                    *phase = 1;
                    true
                }
                1 => {
                    let old = *delay;
                    *delay += 1;
                    if old > 0 {
                        *delay = 0;
                        *alpha = (*alpha + 1).min(12);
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
                        ctx.emit_se(172, *pan);
                    }
                    true
                }
                _ => {
                    *ctx.blend_eva = None;
                    *ctx.blend_evb = None;
                    false
                }
            },
            ExtraTask::DrillPeckSplats { angle } => {
                if (*angle % 32) == 0 {
                    let u = (*angle & 0xFF) as u8;
                    let sx = firered_data::trig::sin_scaled(u, -13) as i16;
                    let sy = firered_data::trig::cos_scaled(u, -13) as i16;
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
                        gust_palette_rotation: 0,
                        age: u32::from(*angle == 0),
                        machine: SpriteMachine::Fixed { total: 13 - u32::from(*angle == 0), age: 0 },
                        default_lifetime: false,
                        affine: None,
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
                first_leg,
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
                        child_timers.push(*first_leg + 41);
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
                        // 6 (anim0 [1,1,1,1,END] + swap) + 1 (AnimElectricChargingParticles) + (40 - stage*5 + 1)
                        children.push(48 - *stage * 5);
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
            ExtraTask::ShockWaveLightning { state, timer, y, end_y, children } => {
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
                rollout_val,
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
                        *counter += 1;
                        if *counter >= *dirt_interval {
                            *counter = 0;
                            if (1..=5).contains(rollout_val) {
                                // TranslateAnimHorizontalArc with data[0] = 18 -> 19 callbacks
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
            ExtraTask::LeafBlade {
                state,
                next_state,
                pause_timer,
                trail_toggle,
                arc_left,
                children,
            } => {
                children.retain_mut(|(d0, d1)| {
                    *d0 += 1;
                    if *d0 > 1 {
                        *d0 = 0;
                        *d1 += 1;
                        if *d1 > 8 {
                            return false;
                        }
                    }
                    true
                });
                match *state {
                    0 | 2 | 4 | 6 | 8 | 10 => {
                        *trail_toggle += 1;
                        if *trail_toggle > 0 {
                            let parity = (children.len() as i16) & 1; // matches data[13] & 1
                            let _ = parity;
                            children.push(((*arc_left & 1) ^ 1, 0));
                            *trail_toggle = 0;
                        }
                        if *arc_left <= 0 {
                            *next_state = *state + 1;
                            *state = 0xFF;
                        } else {
                            *arc_left -= 1;
                        }
                        true
                    }
                    1 | 3 | 5 | 7 | 9 | 11 => {
                        *arc_left = 10;
                        *state += 1;
                        true
                    }
                    12 => {
                        *trail_toggle += 1;
                        if *trail_toggle > 0 {
                            children.push(((*arc_left & 1) ^ 1, 0));
                            *trail_toggle = 0;
                        }
                        if *arc_left <= 0 {
                            *state = 13;
                        } else {
                            *arc_left -= 1;
                        }
                        true
                    }
                    13 => !children.is_empty(),
                    _ => {
                        *pause_timer += 1;
                        if *pause_timer > 5 {
                            *pause_timer = 0;
                            *state = *next_state;
                        }
                        true
                    }
                }
            }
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
                children,
            } => {
                children.retain_mut(|(x, y, tx, ty, possible, aff, cont)| {
                    if *cont > 0 {
                        *cont += 1;
                        return *cont <= 20;
                    }
                    *x += 4;
                    *y += 8;
                    if *x < *tx && *y < *ty {
                        return true;
                    }
                    if *possible && *aff == 0 {
                        *cont = 1;
                        true
                    } else {
                        false
                    }
                });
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
                            children.push((sx, -8, bx, by, possible, *sub, 0));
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
                    _ => !children.is_empty(),
                }
            }
            ExtraTask::WaterSport {
                state,
                slot_sign,
                timer,
                spawn_toggle,
                x,
                passes,
                landed_any,
                children,
            } => {
                for (cstate, cleft) in children.iter_mut() {
                    if *cleft <= 0 {
                        if *cstate == 0 {
                            let _ = ctx.random();
                            let _ = ctx.random();
                            let _ = ctx.random();
                            *cstate = 1;
                            *cleft = 6;
                        } else {
                            *landed_any = true;
                            *cstate = 2;
                        }
                    } else {
                        *cleft -= 1;
                    }
                }
                children.retain(|(cstate, _)| *cstate < 2);

                let mut spawn = || {
                    *spawn_toggle += 1;
                    if *spawn_toggle > 1 {
                        *spawn_toggle = 0;
                        children.push((0, 16));
                    }
                };

                match *state {
                    0 => {
                        spawn();
                        if *landed_any {
                            *state = 1;
                        }
                        true
                    }
                    1 => {
                        spawn();
                        *timer += 1;
                        if *timer > 16 {
                            *timer = 0;
                            *state = 2;
                        }
                        true
                    }
                    2 => {
                        spawn();
                        *x += *slot_sign * 6;
                        if !(-16..=256).contains(x) {
                            *passes += 1;
                            *timer = 0;
                            *state = if *passes > 2 { 6 } else { 3 };
                        }
                        true
                    }
                    3 => {
                        spawn();
                        *timer += 1;
                        if *timer > 7 {
                            *state = 4;
                        }
                        true
                    }
                    4 => {
                        spawn();
                        *x -= *slot_sign * 6;
                        if !(-16..=256).contains(x) {
                            *passes += 1;
                            *timer = 0;
                            *state = 5;
                        }
                        true
                    }
                    5 => {
                        spawn();
                        *timer += 1;
                        if *timer > 7 {
                            *state = 2;
                        }
                        true
                    }
                    6 => {
                        if children.is_empty() {
                            *state = 7;
                        }
                        true
                    }
                    _ => false,
                }
            }
            ExtraTask::WaterSpoutLaunch {
                state,
                slot,
                power,
                timer,
                wobble,
                squash_left,
                base_x,
                base_y,
                children,
            } => {
                children.retain_mut(|(st, idx, px, py, vx, vy)| {
                    if *st == 0 {
                        *vx += (*idx % 6) * 3;
                        *vy += (*idx % 3) * 3;
                        *st = 1;
                    }
                    *px += *vx;
                    *py += *vy;
                    let sx = *px >> 4;
                    let sy = *py >> 4;
                    (-8..=248).contains(&sx) && (-8..=120).contains(&sy)
                });
                match *state {
                    0 => {
                        *squash_left = 32;
                        *state = 1;
                        // fall through to case 1!
                        *timer += 1;
                        *squash_left -= 1;
                        true
                    }
                    1 => {
                        *timer += 1;
                        if *timer > 1 {
                            *timer = 0;
                            *wobble += 1;
                            ctx.battlers[*slot].x2 = if (*wobble & 1) != 0 { 3 } else { -3 };
                        }
                        *squash_left -= 1;
                        if *squash_left <= 0 {
                            ctx.battlers[*slot].x2 = 0;
                            *timer = 0;
                            *wobble = 0;
                            *state = 2;
                        }
                        true
                    }
                    2 => {
                        *timer += 1;
                        if *timer > 4 {
                            *squash_left = 8;
                            *timer = 0;
                            *state = 3;
                        }
                        true
                    }
                    3 => {
                        *squash_left -= 1;
                        if *squash_left <= 0 {
                            *timer = 0;
                            *wobble = 0;
                            *state = 4;
                        }
                        true
                    }
                    4 => {
                        let inc = (4 - *power).max(1);
                        let mut trig: u8 = 172;
                        let mut count = 0i16;
                        let mut i = 0i16;
                        while i < 20 {
                            let mut orb = (
                                0u8,
                                i,
                                *base_x * 16,
                                *base_y * 16,
                                firered_data::trig::cos_scaled(trig, 64) as i16,
                                firered_data::trig::sin_scaled(trig, 64) as i16,
                            );
                            if (count & 1) != 0 {
                                orb.4 += (orb.1 % 6) * 3;
                                orb.5 += (orb.1 % 3) * 3;
                                orb.0 = 1;
                                orb.2 += orb.4;
                                orb.3 += orb.5;
                            }
                            let sx = orb.2 >> 4;
                            let sy = orb.3 >> 4;
                            if (-8..=248).contains(&sx) && (-8..=120).contains(&sy) {
                                children.push(orb);
                            }
                            count += 1;
                            trig = trig.wrapping_add((inc * 2) as u8);
                            i += inc;
                        }
                        *state = 5;
                        // fall through to case 5!
                        *timer += 1;
                        true
                    }
                    5 => {
                        *timer += 1;
                        if *timer > 1 {
                            *timer = 0;
                            *wobble += 1;
                            if *wobble == 10 {
                                *squash_left = 8;
                                *timer = 0;
                                *wobble = 0;
                                *state = 6;
                            }
                        }
                        true
                    }
                    6 => {
                        *squash_left -= 1;
                        if *squash_left <= 0 {
                            ctx.battlers[*slot].y2 = 0;
                            *state = 7;
                        }
                        true
                    }
                    _ => !children.is_empty(),
                }
            }
            ExtraTask::WaterSpoutRain {
                state,
                timer,
                spawned,
                total,
                x_base,
                x_span,
                y_base,
                x_seed,
                sine_idx,
                hit_any,
                shook,
                falls,
                splats,
            } => {
                splats.retain_mut(|(d1, d2)| {
                    *d1 += 1;
                    if *d1 > 1 {
                        *d1 = 0;
                        *d2 += 1;
                        if *d2 == 12 {
                            return false;
                        }
                    }
                    true
                });
                let mut newly_splat = 0usize;
                falls.retain_mut(|(y, target_y)| {
                    *y += 8;
                    if *y >= *target_y {
                        *hit_any = true;
                        newly_splat += 1;
                        false
                    } else {
                        true
                    }
                });
                for _ in 0..newly_splat {
                    splats.push((0, 0));
                }
                if *state == 0 {
                    *timer += 1;
                    if *timer > 2 {
                        *timer = 0;
                        let sine = firered_data::trig::sine_table()[usize::from(*sine_idx)];
                        let target_y = ((sine + 3) >> 4) + *y_base;
                        falls.push((0, target_y));
                        *spawned += 1;
                        *sine_idx = sine_idx.wrapping_add(39);
                        let rnd = (1_103_515_245u32
                            .wrapping_mul(*x_seed as u16 as u32)
                            .wrapping_add(12_345)
                            >> 16) as i32;
                        *x_seed = ((rnd % i32::from(*x_span)) + i32::from(*x_base)) as i16;
                    }
                    if *hit_any && !*shook {
                        *shook = true;
                        let amp = i32::from(ctx.move_power) / 10 + 3;
                        for side in [ANIM_TARGET, 3] {
                            if side == ANIM_TARGET || ctx.battler_count == 4 {
                                let mut shake = HorizontalShake::new(
                                    HShakeKind::Battlers { all: false, side },
                                    ctx.cpu_terrain_x,
                                    amp,
                                    12,
                                );
                                shake.delay = 1;
                                let life = shake.lifetime();
                                *ctx.next_task_serial += 1;
                                ctx.spawned_tasks.push(LiveTask {
                                    counted: true,
                                    priority: 80,
                                    serial: *ctx.next_task_serial,
                                    machine: TaskMachine::HorizontalShake(shake),
                                    lifetime: life,
                                    name: "AnimTask_HorizontalShake".into(),
                                    default_lifetime: false,
                                });
                            }
                        }
                    }
                    if *spawned >= *total {
                        *state = 1;
                    }
                    true
                } else {
                    !falls.is_empty() || !splats.is_empty()
                }
            }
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
                gust_palette_rotation: &mut self.gust_palette_rotation,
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
            "AnimTask_BlendBackground"
            | "AnimTask_CopyPalFadedToUnfaded"
            | "AnimTask_CopyPalUnfadedToBackup"
            | "AnimTask_InitMementoShadow"
            | "AnimTask_LoadMusicNotesPals"
            | "AnimTask_MementoHandleBg"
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
            "AnimTask_PositionFissureBgOnBattler" => {
                let stop = arg(2) as i16;
                if self.args[7] as i16 != stop {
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
                    mask,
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
                ) {
                    self.push_task(name, (TaskMachine::BattlePal(task), 0), false);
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
                    mask,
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
                self.push_extra_task(name, ExtraTask::Calls { left: total }, false);
                return true;
            }
            "AnimTask_CycleMagicalLeafPal" => {
                self.push_extra_task(name, ExtraTask::WaitArg7I16 { stop: -1, scroll_bg3_y: 0 }, true);
                return true;
            }
            "AnimTask_MoveSkyUppercutBg" => {
                self.push_extra_task(name, ExtraTask::WaitArg7I16 { stop: -1, scroll_bg3_y: -4 }, true);
                return true;
            }
            "AnimTask_SeismicTossBgAccelerateDownAtEnd" => {
                self.push_extra_task(name, ExtraTask::WaitArg7Eq { stop: 0xFFF, scroll_bg3_y: -24 }, true);
                return true;
            }
            "AnimTask_ShrinkTargetCopy" => {
                let slot = self.battler_slot_of(ANIM_TARGET);
                if self.battler_hidden(slot) {
                    self.pc += 1;
                    return true;
                }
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
                let attacker = self.attacker_slot();
                let target = self.battler_slot_of(ANIM_TARGET);
                begin_script_fade(
                    &mut self.palette_fade,
                    0,
                    0,
                    arg(4),
                    arg(4),
                    arg(3),
                    attacker,
                    target,
                    self.double_participants.is_some(),
                );
                self.push_extra_task(
                    name,
                    ExtraTask::FlashAnimTag {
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
                let attacker = self.attacker_slot();
                let target = self.battler_slot_of(ANIM_TARGET);
                begin_script_fade(
                    &mut self.palette_fade,
                    F_PAL_ATTACKER | F_PAL_TARGET | F_PAL_ATK_PARTNER | F_PAL_DEF_PARTNER,
                    0,
                    0,
                    16,
                    0x7FBD,
                    attacker,
                    target,
                    self.double_participants.is_some(),
                );
                self.push_extra_task(name, ExtraTask::MoonlightEndFade { phase: 0, timer: 0, step: 0 }, true);
                return true;
            }
            "AnimTask_MorningSunLightBeam" => {
                let pan = self.adjust_pan(SOUND_PAN_ATTACKER);
                self.push_extra_task(
                    name,
                    ExtraTask::MorningSun { phase: 0, alpha: 0, beam: 0, delay: 0, pan },
                    true,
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
                let (tx0, _) = if self.double_participants.is_some()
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
                        first_leg: d5.wrapping_sub(d6),
                    },
                    false,
                );
                return true;
            }
            "AnimTask_ElectricChargingParticles" => {
                self.push_extra_task(
                    name,
                    ExtraTask::ElectricCharging {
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
                let _ = leaf_blade_pos_factor(0, 0, 0, 0);
                self.push_extra_task(
                    name,
                    ExtraTask::LeafBlade {
                        state: 0,
                        next_state: 0,
                        pause_timer: 0,
                        trail_toggle: 0,
                        arc_left: 10,
                        children: Vec::new(),
                    },
                    false,
                );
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
                        children: Vec::new(),
                    },
                    false,
                );
                return true;
            }
            "AnimTask_WaterSport" => {
                let ax = self.anchor(ANIM_ATTACKER).coord_x() as i16;
                let sign = if self.attacker_slot() & 1 == 0 { 1i16 } else { -1i16 };
                self.push_extra_task(
                    name,
                    ExtraTask::WaterSport {
                        state: 0,
                        slot_sign: sign,
                        timer: 0,
                        spawn_toggle: 0,
                        x: ax + sign * 8,
                        passes: 0,
                        landed_any: false,
                        children: Vec::new(),
                    },
                    false,
                );
                return true;
            }
            "AnimTask_WaterSpoutLaunch" => {
                let slot = self.attacker_slot();
                let bx = self.anchor(ANIM_ATTACKER).coord_x() as i16;
                let by = self.pic_offset_y_side(ANIM_ATTACKER) as i16;
                self.push_extra_task(
                    name,
                    ExtraTask::WaterSpoutLaunch {
                        state: 0,
                        slot,
                        power: i16::from(self.water_spout_power),
                        timer: 0,
                        wobble: 0,
                        squash_left: 0,
                        base_x: bx,
                        base_y: by,
                        children: Vec::new(),
                    },
                    false,
                );
                return true;
            }
            "AnimTask_WaterSpoutRain" => {
                let player = self.attacker_slot() & 1 == 0;
                let x_base = if player { 136i16 } else { 16i16 };
                let y_base = if player { 40i16 } else { 80i16 };
                let pwr = i16::from(self.water_spout_power);
                self.push_extra_task(
                    name,
                    ExtraTask::WaterSpoutRain {
                        state: 0,
                        timer: 0,
                        spawned: 0,
                        total: pwr * 5 + 5,
                        x_base,
                        x_span: 98,
                        y_base,
                        x_seed: x_base + 49,
                        sine_idx: 0,
                        hit_any: false,
                        shook: false,
                        falls: Vec::new(),
                        splats: Vec::new(),
                    },
                    false,
                );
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
            // Pure deterministic call-count visual tasks:
            "AnimTask_AcidArmor" => {
                // case 0: 31 + 32 = 63, case 1: 13, case 2: 32, case 3: 1 = 109 calls.
                self.push_extra_task(name, ExtraTask::Calls { left: 109 }, false);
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
            "AnimTask_AttackerFadeToInvisible" => {
                let calls = 16 * (arg(0).max(0) as u32 + 1);
                self.push_extra_task(name, ExtraTask::Calls { left: calls }, false);
                return true;
            }
            "AnimTask_AttackerPunchWithTrace" => {
                self.push_extra_task(name, ExtraTask::Calls { left: 17 }, false);
                return true;
            }
            "AnimTask_BarrageBall" => {
                self.push_extra_task(name, ExtraTask::Calls { left: 58 }, false);
                return true;
            }
            "AnimTask_DestinyBondWhiteShadow" => {
                let c0 = 48u32.max(arg(0).max(0) as u32 + 1);
                self.push_extra_task(name, ExtraTask::Calls { left: c0 + 50 }, false);
                return true;
            }
            "AnimTask_DoubleTeam" => {
                self.push_extra_task(name, ExtraTask::Calls { left: 130 }, false);
                return true;
            }
            "AnimTask_DragonDanceWaver" => {
                self.push_extra_task(name, ExtraTask::Calls { left: 75 }, false);
                return true;
            }
            "AnimTask_DrawFallingWhiteLinesOnAttacker" => {
                self.push_extra_task(name, ExtraTask::Calls { left: 64 }, false);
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
                self.push_extra_task(name, ExtraTask::Calls { left: 60 }, false);
                return true;
            }
            "AnimTask_ExtremeSpeedMonReappear" => {
                self.push_extra_task(name, ExtraTask::Calls { left: 28 }, false);
                return true;
            }
            "AnimTask_FacadeColorBlend" => {
                let calls = arg(1).max(0) as u32 + 1;
                self.push_extra_task(name, ExtraTask::Calls { left: calls }, false);
                return true;
            }
            "AnimTask_FakeOut" => {
                self.push_extra_task(name, ExtraTask::Calls { left: 16 }, false);
                return true;
            }
            "AnimTask_FlailMovement" => {
                if self.anchor_side_of(arg(0)).is_none() {
                    self.pc += 1;
                    return true;
                }
                self.push_extra_task(name, ExtraTask::Calls { left: 42 }, false);
                return true;
            }
            "AnimTask_Flash" => {
                self.push_extra_task(name, ExtraTask::Calls { left: 40 }, false);
                return true;
            }
            "AnimTask_FrozenIceCube" => {
                self.push_extra_task(name, ExtraTask::Calls { left: 106 }, false);
                return true;
            }
            "AnimTask_GlareEyeDots" => {
                self.push_extra_task(name, ExtraTask::Calls { left: 89 }, false);
                return true;
            }
            "AnimTask_GrowAndGrayscale" => {
                self.push_extra_task(name, ExtraTask::Calls { left: 81 }, false);
                return true;
            }
            "AnimTask_GrudgeFlames" => {
                self.push_extra_task(name, ExtraTask::Calls { left: 88 }, false);
                return true;
            }
            "AnimTask_HazeScrollingFog" => {
                let _ = HAZE_BLENDS;
                self.push_extra_task(name, ExtraTask::Calls { left: 194 }, false);
                return true;
            }
            "AnimTask_HeartsBackground" => {
                if !matches!(self.video_work, Some(VideoWork::LoadWindow { .. })) {
                    self.sound_paused_through = self.frame + 3;
                    self.video_work = Some(VideoWork::LoadWindow { resume: self.frame + 3 });
                    return true;
                }
                self.video_work = None;
                self.push_extra_task(name, ExtraTask::HeartsBackground { phase: 0, timer: 0, alpha: 0 }, false);
                return true;
            }
            "AnimTask_HelpingHandAttackerMovement" => {
                self.push_extra_task(name, ExtraTask::Calls { left: 61 }, false);
                return true;
            }
            "AnimTask_ImprisonOrbs" => {
                self.push_extra_task(name, ExtraTask::Calls { left: 79 }, false);
                return true;
            }
            "AnimTask_LoadSandstormBackground" => {
                self.push_extra_task(name, ExtraTask::Calls { left: 159 }, false);
                return true;
            }
            "AnimTask_MistBallFog" => {
                let _ = MIST_BLENDS;
                self.push_extra_task(name, ExtraTask::Calls { left: 121 }, false);
                return true;
            }
            "AnimTask_MoveAttackerMementoShadow" => {
                let slot = self.attacker_slot();
                let (_, h) = self.mon_pic_size_side(ANIM_ATTACKER);
                let top = self.pic_offset_y_side(ANIM_ATTACKER) - h / 2 - 7;
                let limit = if slot & 1 == 0 { -12 } else { -64 };
                let c1 = ((top - limit) / 8 + 1).max(1) as u32;
                // case 0: 46 calls (data[11]: 0->12 takes 12 odd steps = 23 pairs = 46 calls, wait:
                // ++data[2] & 1: 1..23 -> 12 odd, 11 even (data[12]: 16->5? No, data[12]!=8 stops at 8 after 8 even = 16!).
                // At 23rd pair (46th call), data[11]==12 and data[12]==8!
                // case 2: (x+32) - (x-32) = 64; shrinks by 8/call -> 8 calls!
                // case 3: 1, case 4: 1 -> 46 + c1 + 8 + 2 = 56 + c1.
                self.push_extra_task(name, ExtraTask::Calls { left: 56 + c1 }, false);
                return true;
            }
            "AnimTask_MoveTargetMementoShadow" => {
                let slot = self.battler_slot_of(ANIM_TARGET);
                let y_bot = self.battlers[slot].y + 31;
                let (_, h) = self.mon_pic_size_side(ANIM_TARGET);
                let top = self.pic_offset_y_side(ANIM_TARGET) - h / 2 - 7;
                let start = if slot & 1 == 0 { -12 } else { -64 };
                let c0 = ((y_bot - start + 7) / 8).max(1) as u32;
                let c1_top = ((top - start + 7) / 8).max(1) as u32;
                // width goes 8 -> 64 (+8 per call for 7 calls, 8th call sets data[1]=1) = 8 calls; need both!
                let c1 = c1_top.max(8);
                // Init runs 5 calls (cases 0..=4, 1st in CB1), Step runs c0 + c1 + 46 + 2!
                self.push_extra_task(name, ExtraTask::Calls { left: 5 + c0 + c1 + 48 }, true);
                return true;
            }
            "AnimTask_MoveHeatWaveTargets" => {
                self.push_extra_task(name, ExtraTask::Calls { left: 129 }, false);
                return true;
            }
            "AnimTask_NightShadeClone" => {
                let calls = 44 + arg(0).max(0) as u32;
                self.push_extra_task(name, ExtraTask::Calls { left: calls }, false);
                return true;
            }
            "AnimTask_NightmareClone" => {
                self.push_extra_task(name, ExtraTask::Calls { left: 84 }, false);
                return true;
            }
            "AnimTask_OdorSleuthMovement" => {
                self.push_extra_task(name, ExtraTask::Calls { left: 73 }, false);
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
                self.push_extra_task(name, ExtraTask::Calls { left: 8 + shrink }, false);
                return true;
            }
            "AnimTask_RockMonBackAndForth" => {
                if arg(1) == 0 || self.anchor_side_of(arg(0)).is_none() {
                    self.pc += 1;
                    return true;
                }
                let a2 = arg(2).clamp(0, 2) as u32;
                let d3 = 8 - 2 * a2;
                let calls = arg(1).max(1) as u32 * (4 * d3) + 1;
                self.push_extra_task(name, ExtraTask::Calls { left: calls }, false);
                return true;
            }
            "AnimTask_RotateAuroraRingColors" => {
                let calls = arg(0).max(1) as u32;
                self.push_extra_task(name, ExtraTask::Calls { left: calls }, false);
                return true;
            }
            "AnimTask_ScaryFace" => {
                self.push_extra_task(name, ExtraTask::Calls { left: 78 }, false);
                return true;
            }
            "AnimTask_SketchDrawMon" => {
                let (_, h) = self.mon_pic_size_side(ANIM_TARGET);
                let calls = 22 + (h.max(1) as u32 - 1) * 4;
                self.push_extra_task(name, ExtraTask::Calls { left: calls }, false);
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
                let calls = 13 * arg(1) as u32;
                self.push_extra_task(name, ExtraTask::Calls { left: calls }, false);
                return true;
            }
            "AnimTask_SpeedDust" => {
                self.push_extra_task(name, ExtraTask::Calls { left: 133 }, false);
                return true;
            }
            "AnimTask_SpiteTargetShadow" => {
                // Chained case 0 runs in init; remaining: Step1 cases 1..=4 (4) + Step2 (128, chains Step3 case 0) + Step3 cases 1..=2 (2) = 134 calls.
                self.push_extra_task(name, ExtraTask::Calls { left: 134 }, false);
                return true;
            }
            "AnimTask_SquishAndSweatDroplets" => {
                if arg(1) <= 0 || self.anchor_side_of(arg(0)).is_none() {
                    self.pc += 1;
                    return true;
                }
                let calls = 25 * arg(1) as u32 + 1;
                self.push_extra_task(name, ExtraTask::Calls { left: calls }, false);
                return true;
            }
            "AnimTask_TeeterDanceMovement" => {
                self.push_extra_task(name, ExtraTask::Calls { left: 161 }, false);
                return true;
            }
            "AnimTask_Teleport" => {
                let c1 = if self.attacker_slot() & 1 == 0 { 9 } else { 5 };
                self.push_extra_task(name, ExtraTask::Calls { left: 20 + c1 }, false);
                return true;
            }
            "AnimTask_ThrashMoveMonVertical" => {
                self.push_extra_task(name, ExtraTask::Calls { left: 84 }, false);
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
                self.push_extra_task(
                    name,
                    ExtraTask::VoltTackleReappear { slot, state: 0, timer: 0, blinks: 0, x2, step_x },
                    true,
                );
                self.drawn_hidden[slot] = self.hidden[slot];
                self.drawn_battler_offsets[slot][0] = self.battlers[slot].x2;
                let [[px, py], [ex, ey], ..] = self.drawn_battler_offsets;
                self.drawn_offsets = (ex, ey, px, py);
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
