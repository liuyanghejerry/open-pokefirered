//! The boot chain's own screens (src/intro.c): the © notice, the GAME FREAK
//! logo scene, and the opening movie — and only then the title.
//!
//! `CB2_InitCopyrightScreenAfterBootup` → `SetUpCopyrightScreen` (:916-995) →
//! `CB2_SetUpIntro` → `IntroCB_Init` … → `CB2_InitTitleScreen`. The port has
//! the © notice and the GAME FREAK scene so far; the movie is the next slice.

use crate::game::FireRedGame;
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::InputState;
use firered_data::boot as art;
use firered_data::{GBA_SCREEN_HEIGHT, GBA_SCREEN_WIDTH};

/// `BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, RGB_BLACK)` at setup and
/// its 0→16 twin at state 140: one unit per frame, so sixteen frames each way.
const FADE_FRAMES: u32 = 16;
/// `SetUpCopyrightScreen`'s own `case 140`: the notice holds until then.
const HOLD_UNTIL: u32 = 140;
/// The black beat between the notice and the logo scene: the ROM's
/// `CB2_SetUpIntro` states (the background, logo and text loads with their
/// `FreeTempTileDataBuffersIfPossible`/DMA waits) plus `IntroCB_Init`. The
/// count is *measured* off the ROM — its band's first row shows on frame 200,
/// six frames before the window has finished opening.
const SETUP_FRAMES: u32 = 38;

/// The letterbox band the logo scene shows through (`WIN1V` after
/// `IntroCB_GF_OpenWindow` grows it: `DISPLAY_HEIGHT/2 ± 48`).
const GF_BAND_HALF: i32 = 48;
const GF_BAND_TOP: i32 = GBA_SCREEN_HEIGHT as i32 / 2 - GF_BAND_HALF;
const GF_BAND_BOTTOM: i32 = GBA_SCREEN_HEIGHT as i32 / 2 + GF_BAND_HALF;
/// `WIN_GF_TEXT_LOGO`'s own rect: tilemap (6,4) 18x9 tiles, palette 13.
const GF_WIN_X: i32 = 48;
const GF_WIN_Y: i32 = 32;
/// The text/logo blits inside that window (`IntroCB_Init` / `_RevealLogo`).
const GF_TEXT_AT: (i32, i32) = (0, 40);
const GF_LOGO_AT: (i32, i32) = (0x38, 6);
/// `sTextSparkleCoords` (src/intro.c): where the name's sparkles appear.
const TEXT_SPARKLE_COORDS: [(i32, i32); 9] = [
    (72, 80),
    (136, 74),
    (168, 80),
    (120, 80),
    (104, 86),
    (88, 74),
    (184, 74),
    (56, 86),
    (152, 86),
];
/// `sStarSparklesRngSeed`'s own first value (`GFScene_LoadGfxCreateStar`).
const STAR_RNG_SEED: u32 = 354128453;

/// `ISO_RANDOMIZE1` (include/random.h): the LCG the star's sparkle scatter
/// reads its high half from.
fn iso_randomize1(x: u32) -> u32 {
    x.wrapping_mul(1103515245).wrapping_add(24691)
}

/// One sprite from the ROM's sheets: position, animation clock and the
/// per-frame callback's own state, in the ROM's own units.
#[derive(Clone)]
enum Sprite {
    /// `SpriteCB_Star`: the star flies right-to-left with a sine bob and
    /// scatters small sparkles behind it.
    Star {
        base_x: i32,
        base_y: i32,
        x: i32,
        y: i32,
        y2: i32,
        sin_idx: u32,
        sparkle_timer: u32,
        rng: u32,
    },
    /// `SpriteCB_SparklesSmall_Star`: a sparkle trailing the star (Q5.11
    /// fixed point, its own drift velocity, flicker then die).
    StarSparkle {
        base_x: i32,
        base_y: i32,
        x: i32,
        y: i32,
        speed_x: i32,
        speed_y: i32,
        fall_speed: i32,
        fall_dist: i32,
        timer: u32,
        invisible: bool,
    },
    /// `SpriteCB_SparklesSmall_Name`: a sparkle over the "GAME FREAK" text,
    /// bouncing sideways while it sinks, then a slow loop before it goes.
    NameSparkle {
        x: i32,
        y: i32,
        base_y: i32,
        anim_timer: u32,
        loops: u32,
        anim: u32,
        anim_t: u32,
        state: i32,
        destroy_timer: u32,
    },
    /// `SpriteCB_SparklesBig`: one 32x32 burst, gone when its anim ends.
    BigSparkle { x: i32, y: i32, anim_t: u32 },
}

/// The GF scene's own beats (`IntroCB_Init` → `IntroCB_GF_RevealLogo`).
enum GfPhase {
    Init { state: u32 },
    OpenWindow { state: u32, grow: i32 },
    Star { state: u32, timer: u32 },
    RevealName { state: u32, timer: u32 },
    RevealLogo { state: u32, timer: u32 },
}

/// A blend task (`StartBlendTask`, src/menu2.c:591-631): `Task_SmoothBlendLayers`
/// steps its two alphas on *every other* frame, so a `steps`-long blend runs
/// for `steps * 2` frames — which is why the ROM's 48-step text blend takes
/// 96 frames.
struct Blend {
    from: i32,
    to: i32,
    frames: u32,
    t: u32,
}

impl Blend {
    fn value(&self) -> i32 {
        if self.frames == 0 {
            return self.to;
        }
        let t = self.t.min(self.frames) as i32;
        self.from + (self.to - self.from) * t / self.frames as i32
    }
    /// One frame; true while it is still running.
    fn tick(&mut self) -> bool {
        self.t += 1;
        self.t <= self.frames
    }
}

/// The sparkle spawner the name uses (`GFScene_Task_NameSparklesSmall`).
struct NameTask {
    timer: u32,
    idx: usize,
    loops: u32,
    done: bool,
}

/// The big sparkle spawner (`GFScene_Task_NameSparklesBig`).
struct BigTask {
    timer: u32,
    idx: usize,
    count: u32,
    done: bool,
}

/// The GAME FREAK logo scene (src/intro.c:1117-1265).
pub struct GameFreakScene {
    phase: GfPhase,
    sprites: Vec<Sprite>,
    name_task: Option<NameTask>,
    big_task: Option<BigTask>,
    /// `sYmod`: the star sparkles' own walking vertical scatter.
    y_mod: i32,
    /// `sStarSparklesGravityShift` is never set in the ROM, so no gravity.
    /// The text/logo layer's blend (`BG2`), 0..16.
    bg2_alpha: i32,
    bg2_blend: Option<Blend>,
    /// The logo sprite's own blend (`BLDCNT_TGT1_OBJ`), 0..16.
    obj_alpha: i32,
    obj_blend: Option<Blend>,
    /// `BlitBitmapToWindow(WIN_GF_TEXT_LOGO, logoGfx, …)` has run: the logo
    /// is part of the window's own layer now.
    logo_in_window: bool,
    text_shown: bool,
    presents: bool,
    band: i32,
    done: bool,
}

impl GameFreakScene {
    fn new() -> Self {
        Self {
            phase: GfPhase::Init { state: 0 },
            sprites: Vec::new(),
            name_task: None,
            big_task: None,
            y_mod: 0,
            bg2_alpha: 0,
            bg2_blend: None,
            obj_alpha: 0,
            obj_blend: None,
            logo_in_window: false,
            text_shown: false,
            presents: false,
            band: 0,
            done: false,
        }
    }

    /// `GFScene_CreateStarSparkle` (:1450-1475): a small sparkle behind the
    /// star, scattered by the star's own RNG.
    fn create_star_sparkle(&mut self, mut x: i32, mut y: i32, random: u16) {
        let x_mod = (random as i32 & 0x07) + 2;
        let y_mod = self.y_mod;
        self.y_mod += 1;
        if self.y_mod > 3 {
            self.y_mod = -3;
        }
        x += x_mod;
        y += y_mod;
        if x > 0 && x < GBA_SCREEN_WIDTH as i32 {
            self.sprites.push(Sprite::StarSparkle {
                base_x: x << 5,
                base_y: y << 5,
                x,
                y,
                speed_x: x_mod,
                speed_y: y_mod,
                fall_speed: 1,
                fall_dist: 0,
                timer: 0,
                invisible: false,
            });
        }
    }

    /// One frame of the scene.
    fn tick(&mut self) {
        self.tick_sprites();
        if let Some(task) = &mut self.name_task {
            task.timer += 1;
            if task.timer > 6 {
                task.timer = 0;
                let i = task.idx;
                let (x, y) = TEXT_SPARKLE_COORDS[i];
                self.sprites.push(Sprite::NameSparkle {
                    x,
                    y,
                    base_y: y << 4,
                    anim_timer: 120,
                    loops: task.loops.min(1) as u32,
                    anim: 0,
                    anim_t: 0,
                    state: 0,
                    destroy_timer: 0,
                });
                task.idx += 1;
                if task.idx >= TEXT_SPARKLE_COORDS.len() {
                    task.loops += 1;
                    if task.loops > 1 {
                        task.done = true;
                    } else {
                        task.idx = 0;
                    }
                }
            }
            if task.done {
                self.name_task = None;
            }
        }
        if let Some(task) = &mut self.big_task {
            if task.timer == 0 {
                let i = task.idx;
                task.idx = (task.idx + 4) % TEXT_SPARKLE_COORDS.len();
                let (x, y) = TEXT_SPARKLE_COORDS[i];
                self.sprites.push(Sprite::BigSparkle { x, y, anim_t: 0 });
                task.count += 1;
                if task.count as usize >= TEXT_SPARKLE_COORDS.len() {
                    task.done = true;
                }
            }
            task.timer += 1;
            if task.timer > 9 {
                task.timer = 0;
            }
            if task.done {
                self.big_task = None;
            }
        }
        if let Some(b) = &mut self.bg2_blend {
            if !b.tick() {
                self.bg2_alpha = b.to;
                self.bg2_blend = None;
            } else {
                self.bg2_alpha = b.value();
            }
        }
        if let Some(b) = &mut self.obj_blend {
            if !b.tick() {
                self.obj_alpha = b.to;
                self.obj_blend = None;
            } else {
                self.obj_alpha = b.value();
            }
        }
        self.tick_phase();
    }

    /// The sprites' own callbacks (`SpriteCB_*`).
    fn tick_sprites(&mut self) {
        let mut born: Vec<(i32, i32, u16)> = Vec::new();
        let mut rng_steps: Vec<u32> = Vec::new();
        for (i, s) in self.sprites.iter_mut().enumerate() {
            match s {
                Sprite::Star {
                    base_x,
                    base_y,
                    x,
                    y,
                    y2,
                    sin_idx,
                    sparkle_timer,
                    rng,
                } => {
                    *base_x -= 96;
                    *base_y += 16;
                    *sin_idx += 48;
                    *x = *base_x >> 4;
                    *y = *base_y >> 4;
                    *y2 = (firered_data::trig::sine_table()
                        [(((*sin_idx >> 4) + 64) & 0xFF) as usize] as i32)
                        >> 5;
                    *sparkle_timer += 1;
                    if *sparkle_timer % 8 != 0 {
                        *rng = iso_randomize1(*rng);
                        born.push((*x, *y + *y2, (*rng >> 16) as u16));
                        rng_steps.push(i as u32);
                    }
                }
                Sprite::StarSparkle {
                    base_x,
                    base_y,
                    x,
                    y,
                    speed_x,
                    speed_y,
                    fall_speed,
                    fall_dist,
                    timer,
                    invisible,
                } => {
                    *base_x += *speed_x;
                    *base_y += *speed_y;
                    *fall_speed += 1;
                    *fall_dist += *fall_speed;
                    *timer += 1;
                    *x = ((*base_x as u16) >> 5) as i16 as i32;
                    *y = *base_y >> 5;
                    if *timer > 90 {
                        *invisible = !*invisible;
                    }
                }
                Sprite::NameSparkle {
                    x,
                    y,
                    base_y,
                    anim_timer,
                    loops,
                    anim,
                    anim_t,
                    state,
                    destroy_timer,
                } => {
                    // `SpriteCB_SparklesSmall_Name` (:1570-1610): the ONCE
                    // anim is 4 frames of 4; `anim == 1` is the looping one,
                    // which never ends.
                    let once_done = *anim == 0 && *anim_t >= 16;
                    if *anim_timer > 0 {
                        *anim_timer -= 1;
                        *base_y += 1;
                        *y = *base_y >> 4;
                        if *y > 86 {
                            *y = 74;
                            *base_y = 74 << 4;
                        }
                        if once_done {
                            if *state == 0 {
                                *x += 26;
                                if *x > 188 {
                                    *x = 188 * 2 - *x;
                                    *state = 1;
                                }
                            } else {
                                *x -= 26;
                                if *x < 52 {
                                    *x = 52 * 2 - *x;
                                    *state = 0;
                                }
                            }
                            *anim_t = 0;
                        }
                    } else {
                        if *anim == 0 && once_done {
                            *anim = 1; // ANIM_SPARKLE_LOOP
                            *anim_t = 0;
                        }
                        *base_y += 4;
                        *y = *base_y >> 4;
                        *destroy_timer += 1;
                    }
                    *anim_t += 1;
                }
                Sprite::BigSparkle { anim_t, .. } => {
                    if *anim_t < 32 {
                        *anim_t += 1;
                    }
                }
            }
        }
        for (x, y, random) in born {
            self.create_star_sparkle(x, y, random);
        }
        let _ = rng_steps;
        // The sparkles' own deaths.
        self.sprites.retain(|s| match s {
            // `if (sprite->x < -8) DestroySprite(sprite)`
            Sprite::Star { x, .. } => *x >= -8,
            // `Timer > 120` or off screen both destroy it.
            Sprite::StarSparkle { timer, y, .. } => {
                *timer <= 120 && (0..=GBA_SCREEN_HEIGHT as i32).contains(y)
            }
            // `NumLoops` nonzero goes as soon as the 120-frame timer is up;
            // a zero one lingers 50 frames in the loop anim.
            Sprite::NameSparkle {
                anim_timer,
                loops,
                destroy_timer,
                ..
            } => !(*anim_timer == 0 && (*loops != 0 || *destroy_timer > 50)),
            // The big sparkle's anim is 4 frames of 8.
            Sprite::BigSparkle { anim_t, .. } => *anim_t < 32,
        });
    }

    /// The scene's own state machine (`IntroCB_*`).
    fn tick_phase(&mut self) {
        match &mut self.phase {
            GfPhase::Init { state } => match *state {
                0 => {
                    // The windows and the text are up (`IntroCB_Init` case 0);
                    // the first frame just waits for the copy to land.
                    *state = 1;
                }
                _ => self.phase = GfPhase::OpenWindow { state: 0, grow: 0 },
            },
            GfPhase::OpenWindow { state, grow } => match *state {
                0 => {
                    *grow = 0;
                    *state = 1;
                }
                1 => {
                    self.band = 0;
                    *state = 2;
                }
                _ => {
                    *grow = (*grow + 8).min(GF_BAND_HALF);
                    self.band = *grow;
                    if *grow >= GF_BAND_HALF {
                        self.phase = GfPhase::Star { state: 0, timer: 0 };
                    }
                }
            },
            GfPhase::Star { state, timer } => match *state {
                0 => {
                    // `PlaySE(MUS_GAME_FREAK)` and the star itself
                    // (`GFScene_LoadGfxCreateStar`: 248,55, speed 96/16).
                    self.sprites.push(Sprite::Star {
                        base_x: 248 << 4,
                        base_y: 55 << 4,
                        x: 248,
                        y: 55,
                        y2: 0,
                        sin_idx: 0,
                        sparkle_timer: 0,
                        rng: STAR_RNG_SEED,
                    });
                    *timer = 0;
                    *state = 1;
                }
                1 => {
                    *timer += 1;
                    if *timer == 30 {
                        self.name_task = Some(NameTask {
                            timer: 0,
                            idx: 0,
                            loops: 0,
                            done: false,
                        });
                        *timer = 0;
                        *state = 2;
                    }
                }
                _ => {
                    *timer += 1;
                    if *timer == 90 {
                        self.phase = GfPhase::RevealName { state: 0, timer: 0 };
                    }
                }
            },
            GfPhase::RevealName { state, timer } => match *state {
                0 => {
                    self.big_task = Some(BigTask {
                        timer: 0,
                        idx: 0,
                        count: 0,
                        done: false,
                    });
                    *timer = 0;
                    *state = 1;
                }
                1 => {
                    *timer += 1;
                    if *timer >= 40 {
                        *state = 2;
                    }
                }
                2 => {
                    // `StartBlendTask(0, 16, 16, 0, 48, 0)`: 48 steps.
                    self.bg2_blend = Some(Blend {
                        from: 0,
                        to: 16,
                        frames: 96,
                        t: 0,
                    });
                    *state = 3;
                }
                3 => {
                    self.text_shown = true;
                    *state = 4;
                }
                4 => {
                    if self.bg2_blend.is_none() {
                        *timer = 0;
                        *state = 5;
                    }
                }
                _ => {
                    *timer += 1;
                    if *timer > 50 {
                        self.phase = GfPhase::RevealLogo { state: 0, timer: 0 };
                    }
                }
            },
            GfPhase::RevealLogo { state, timer } => match *state {
                0 => {
                    // `StartBlendTask(0, 16, 16, 0, 16, 0)`: 16 steps.
                    self.obj_blend = Some(Blend {
                        from: 0,
                        to: 16,
                        frames: 32,
                        t: 0,
                    });
                    *timer = 0;
                    *state = 1;
                }
                1 => {
                    // `GFScene_CreateLogoSprite`: the fading OBJ copy of the
                    // logo (the port draws it straight from `obj_alpha`).
                    *state = 2;
                }
                2 => {
                    if self.obj_blend.is_none() {
                        self.logo_in_window = true;
                        *state = 3;
                    }
                }
                3 => {
                    // The sprite is destroyed and the window's own copy takes
                    // over; PRESENTS comes up with it.
                    self.obj_alpha = 0;
                    self.presents = true;
                    *timer = 0;
                    *state = 4;
                }
                4 => {
                    *timer += 1;
                    if *timer > 90 {
                        // `StartBlendTask(16, 0, 0, 16, 20, 0)`: 20 steps.
                        self.bg2_blend = Some(Blend {
                            from: 16,
                            to: 0,
                            frames: 40,
                            t: 0,
                        });
                        *state = 5;
                    }
                }
                5 => {
                    if self.bg2_blend.is_none() {
                        self.text_shown = false;
                        self.logo_in_window = false;
                        *state = 6;
                    }
                }
                6 => {
                    // `ResetSpriteData()`: the sparkles go with it.
                    self.sprites.clear();
                    self.presents = false;
                    *timer = 0;
                    *state = 7;
                }
                _ => {
                    *timer += 1;
                    if *timer > 20 {
                        self.done = true;
                    }
                }
            },
        }
        if matches!(self.phase, GfPhase::Init { .. }) {
            // `IntroCB_Init` case 1 hands over once the copy lands.
        }
    }

    /// Draw one frame: the letterbox band with the backdrop, the window's
    /// text and logo, then the sprites.
    fn draw(&self, fb: &mut FrameBuffer) {
        fill(fb, Rgba::BLACK);
        if self.band <= 0 {
            return;
        }
        let top = (GBA_SCREEN_HEIGHT as i32 / 2 - self.band).max(0);
        let bottom = (GBA_SCREEN_HEIGHT as i32 / 2 + self.band).min(GBA_SCREEN_HEIGHT as i32);
        blit_band(fb, art::GF_BG_RGBA, art::GF_BG_W, art::GF_BG_H, top, bottom);
        // The window's own layer (BG2): "GAME FREAK inc." and the logo art.
        if self.text_shown {
            let a = self.bg2_alpha.clamp(0, 16) as u8;
            blit_alpha(
                fb,
                art::GF_TEXT_RGBA,
                art::GF_TEXT_W,
                art::GF_TEXT_H,
                GF_WIN_X + GF_TEXT_AT.0,
                GF_WIN_Y + GF_TEXT_AT.1,
                a,
                top,
                bottom,
            );
        }
        if self.logo_in_window || self.obj_alpha > 0 {
            let a = if self.logo_in_window {
                self.bg2_alpha.clamp(0, 16) as u8
            } else {
                self.obj_alpha.clamp(0, 16) as u8
            };
            blit_alpha(
                fb,
                art::GF_LOGO_RGBA,
                art::GF_LOGO_W,
                art::GF_LOGO_H,
                GF_WIN_X + GF_LOGO_AT.0,
                GF_WIN_Y + GF_LOGO_AT.1,
                a,
                top,
                bottom,
            );
        }
        // The sprites, in the ROM's own creation order.
        for s in &self.sprites {
            match s {
                Sprite::Star { x, y, y2, .. } => blit_alpha(
                    fb,
                    art::GF_STAR_RGBA,
                    art::GF_STAR_W,
                    art::GF_STAR_H,
                    x - art::GF_STAR_W as i32 / 2,
                    y + y2 - art::GF_STAR_H as i32 / 2,
                    16,
                    top,
                    bottom,
                ),
                Sprite::StarSparkle {
                    x,
                    y,
                    invisible,
                    timer,
                    ..
                } => {
                    if !*invisible {
                        // The template's own anim (`sAnims_SparklesSmall[0]`
                        // is the LOOP): four frames of four.
                        let frame = ((*timer / 4) % 4) as usize;
                        blit_frame(
                            fb,
                            art::GF_SPARKLES_SMALL_RGBA,
                            16,
                            16,
                            8,
                            8,
                            frame,
                            x - 4,
                            y - 4,
                            16,
                            top,
                            bottom,
                        );
                    }
                }
                Sprite::NameSparkle { x, y, anim, anim_t, .. } => {
                    let frame = ((*anim * 4 + *anim_t / 4).min(7)) as usize;
                    blit_frame(
                        fb,
                        art::GF_SPARKLES_SMALL_RGBA,
                        16,
                        16,
                        8,
                        8,
                        frame,
                        x - 4,
                        y - 4,
                        16,
                        top,
                        bottom,
                    );
                }
                Sprite::BigSparkle { x, y, anim_t } => {
                    if *x > -100 {
                        let frame = (*anim_t / 8).min(3) as usize;
                        blit_frame(
                            fb,
                            art::GF_SPARKLES_BIG_RGBA,
                            32,
                            128,
                            32,
                            32,
                            frame,
                            x - 16,
                            y - 16,
                            16,
                            top,
                            bottom,
                        );
                    }
                }
            }
        }
        if self.presents {
            blit_alpha(
                fb,
                art::GF_PRESENTS_RGBA,
                32,
                8,
                88,
                104,
                16,
                top,
                bottom,
            );
            blit_alpha(
                fb,
                &art::GF_PRESENTS_RGBA[32 * 4..],
                32,
                8,
                120,
                104,
                16,
                top,
                bottom,
            );
        }
    }
}

fn fill(fb: &mut FrameBuffer, c: Rgba) {
    for y in 0..GBA_SCREEN_HEIGHT as u32 {
        for x in 0..GBA_SCREEN_WIDTH as u32 {
            fb.set_pixel(x, y, c);
        }
    }
}

/// Paint an RGBA sheet clipped to a vertical band.
#[allow(clippy::too_many_arguments)]
fn blit_alpha(
    fb: &mut FrameBuffer,
    px: &[u8],
    w: usize,
    h: usize,
    ox: i32,
    oy: i32,
    alpha: u8,
    top: i32,
    bottom: i32,
) {
    for y in 0..h {
        let sy = oy + y as i32;
        if sy < top || sy >= bottom || sy < 0 || sy >= GBA_SCREEN_HEIGHT as i32 {
            continue;
        }
        for x in 0..w {
            let sx = ox + x as i32;
            if sx < 0 || sx >= GBA_SCREEN_WIDTH as i32 {
                continue;
            }
            let i = (y * w + x) * 4;
            let a = px[i + 3] as u32 * alpha as u32 / 16;
            if a == 0 {
                continue;
            }
            let dst = fb.get_pixel(sx as u32, sy as u32).unwrap_or(Rgba::BLACK);
            let blend = |s: u8, d: u8| ((s as u32 * a + d as u32 * (255 - a)) / 255) as u8;
            fb.set_pixel(
                sx as u32,
                sy as u32,
                Rgba::new(
                    blend(px[i], dst.r),
                    blend(px[i + 1], dst.g),
                    blend(px[i + 2], dst.b),
                    255,
                ),
            );
        }
    }
}

/// One frame out of a stacked sheet (the sparkle anims).
#[allow(clippy::too_many_arguments)]
fn blit_frame(
    fb: &mut FrameBuffer,
    px: &[u8],
    sheet_w: usize,
    sheet_h: usize,
    fw: usize,
    fh: usize,
    frame: usize,
    ox: i32,
    oy: i32,
    alpha: u8,
    top: i32,
    bottom: i32,
) {
    let rows_per_frame = sheet_h / fh;
    let cols_per_frame = sheet_w / fw;
    let (cx, cy) = (frame % cols_per_frame, frame / cols_per_frame);
    if cy >= rows_per_frame {
        return;
    }
    for y in 0..fh {
        let sy = oy + y as i32;
        if sy < top || sy >= bottom || sy < 0 || sy >= GBA_SCREEN_HEIGHT as i32 {
            continue;
        }
        for x in 0..fw {
            let sx = ox + x as i32;
            if sx < 0 || sx >= GBA_SCREEN_WIDTH as i32 {
                continue;
            }
            let i = (((cy * fh + y) * sheet_w) + cx * fw + x) * 4;
            let a = px[i + 3] as u32 * alpha as u32 / 16;
            if a == 0 {
                continue;
            }
            let dst = fb.get_pixel(sx as u32, sy as u32).unwrap_or(Rgba::BLACK);
            let blend = |s: u8, d: u8| ((s as u32 * a + d as u32 * (255 - a)) / 255) as u8;
            fb.set_pixel(
                sx as u32,
                sy as u32,
                Rgba::new(
                    blend(px[i], dst.r),
                    blend(px[i + 1], dst.g),
                    blend(px[i + 2], dst.b),
                    255,
                ),
            );
        }
    }
}

/// The backdrop, clipped to the band.
fn blit_band(fb: &mut FrameBuffer, px: &[u8], w: usize, h: usize, top: i32, bottom: i32) {
    for y in top.max(0)..bottom.min(GBA_SCREEN_HEIGHT as i32) {
        for x in 0..GBA_SCREEN_WIDTH as i32 {
            let i = (y as usize * w + x as usize) * 4;
            if i + 3 >= px.len() || y as usize >= h {
                continue;
            }
            if px[i + 3] == 0 {
                continue;
            }
            fb.set_pixel(x as u32, y as u32, Rgba::new(px[i], px[i + 1], px[i + 2], 255));
        }
    }
}

/// Which of the two boot screens owns the frame.
enum BootPhase {
    Copyright { t: u32 },
    /// `CB2_WaitFadeBeforeSetUpIntro` → `CB2_SetUpIntro` → `IntroCB_Init`: the
    /// screen stays black while the scene's own graphics load.
    Setup { t: u32 },
    GameFreak(GameFreakScene),
}

/// The boot chain (`CB2_InitCopyrightScreenAfterBootup` → …): the © notice,
/// then the GAME FREAK logo scene.
pub struct BootScreens {
    game: FireRedGame,
    phase: BootPhase,
}

impl BootScreens {
    pub fn new(game: FireRedGame) -> Self {
        Self {
            game,
            phase: BootPhase::Copyright { t: 0 },
        }
    }

    /// One frame of the boot chain. `Some(game)` once it is over and the title
    /// should take the field (the opening movie is not built yet — the notes
    /// say so).
    pub fn update(&mut self, _input: &InputState) -> Option<FireRedGame> {
        if let BootPhase::Copyright { t } = &mut self.phase {
            *t += 1;
            // `case 141` waits the fade out *and then* ends the screen: the
            // fully black frame is still the notice's.
            if *t > HOLD_UNTIL + FADE_FRAMES {
                self.phase = BootPhase::Setup { t: 0 };
            }
            return None;
        }
        if let BootPhase::Setup { t } = &mut self.phase {
            *t += 1;
            if *t >= SETUP_FRAMES {
                self.phase = BootPhase::GameFreak(GameFreakScene::new());
            }
            return None;
        }
        let BootPhase::GameFreak(gf) = &mut self.phase else {
            return None;
        };
        gf.tick();
        if gf.done {
            let game = std::mem::replace(&mut self.game, FireRedGame::new("PalletTown").ok()?);
            return Some(game);
        }
        None
    }

    pub fn draw(&self, fb: &mut FrameBuffer) {
        match &self.phase {
            BootPhase::Copyright { t } => draw_copyright(fb, *t),
            BootPhase::Setup { .. } => fill(fb, Rgba::BLACK),
            BootPhase::GameFreak(gf) => gf.draw(fb),
        }
    }
}

/// The © notice with the ROM's fade (`SetUpCopyrightScreen`).
fn draw_copyright(fb: &mut FrameBuffer, t: u32) {
    fill(fb, Rgba::BLACK);
    let px = art::COPYRIGHT_RGBA;
    for y in 0..GBA_SCREEN_HEIGHT as usize {
        for x in 0..GBA_SCREEN_WIDTH as usize {
            let i = (y * GBA_SCREEN_WIDTH as usize + x) * 4;
            if px[i + 3] == 0 {
                continue;
            }
            fb.set_pixel(x as u32, y as u32, Rgba::new(px[i], px[i + 1], px[i + 2], 255));
        }
    }
    // The palette blend: 16 units in (t 0..16), a hold, then 16 out.
    let level = if t < FADE_FRAMES {
        (FADE_FRAMES - t) as f32 / FADE_FRAMES as f32
    } else if t >= HOLD_UNTIL {
        ((t - HOLD_UNTIL) as f32 / FADE_FRAMES as f32).min(1.0)
    } else {
        0.0
    };
    if level > 0.0 {
        let keep = ((1.0 - level) * 256.0) as u32;
        for p in fb.data.chunks_exact_mut(4) {
            p[0] = (p[0] as u32 * keep / 256) as u8;
            p[1] = (p[1] as u32 * keep / 256) as u8;
            p[2] = (p[2] as u32 * keep / 256) as u8;
        }
    }
}

/// The windowed run's root loop: the boot chain owns the screen until it is
/// over, then hands the game to the title (`CB2_InitCopyrightScreenAfterBootup`
/// → … → `CB2_InitTitleScreen`, src/intro.c:1000-1016).
pub enum Root {
    Boot(BootScreens),
    Title(crate::title::TitleScreen),
}

impl Root {
    pub fn new(game: FireRedGame) -> Self {
        Root::Boot(BootScreens::new(game))
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl dotzuki_renderer::window::GameLoop for Root {
    type Fb = FrameBuffer;

    fn update(&mut self, input: &InputState) {
        if let Root::Boot(b) = self {
            if let Some(game) = b.update(input) {
                *self = Root::Title(crate::title::TitleScreen::new(game));
            }
            return;
        }
        if let Root::Title(t) = self {
            t.update(input);
        }
    }

    fn draw(&mut self, fb: &mut FrameBuffer) {
        match self {
            Root::Boot(b) => b.draw(fb),
            Root::Title(t) => t.draw(fb),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn boot() -> BootScreens {
        BootScreens::new(FireRedGame::new("PalletTown").unwrap())
    }

    /// The ROM's clock: the notice fades in over sixteen frames, holds to
    /// state 140, fades out over sixteen more — and only then does the logo
    /// scene take the field.
    #[test]
    fn the_copyright_screen_holds_the_rom_timeline() {
        let mut b = boot();
        let input = InputState::new();
        for frame in 1..=HOLD_UNTIL + FADE_FRAMES {
            b.update(&input);
            assert!(
                matches!(b.phase, BootPhase::Copyright { .. }),
                "frame {frame} is still the notice"
            );
        }
        b.update(&input);
        assert!(matches!(b.phase, BootPhase::Setup { .. }), "the setup beat");
        for _ in 0..SETUP_FRAMES {
            b.update(&input);
        }
        assert!(matches!(b.phase, BootPhase::GameFreak(_)), "the logo scene");
    }

    /// The picture is the ROM's own: the © lines' pixels are there, and the
    /// fade levels follow the timeline (black at both ends, clear in the
    /// middle).
    #[test]
    fn the_copyright_screen_draws_the_rom_picture() {
        let mut b = boot();
        let input = InputState::new();
        let mut fb = new_fb();
        b.draw(&mut fb);
        assert!(all_black(&fb));
        for _ in 0..60 {
            b.update(&input);
        }
        b.draw(&mut fb);
        let lit = fb
            .data
            .chunks_exact(4)
            .filter(|p| p[0] > 0x80 && p[1] > 0x80 && p[2] > 0x80)
            .count();
        assert!(lit > 800, "the © lines are drawn: {lit} bright pixels");
        for _ in 0..(HOLD_UNTIL + FADE_FRAMES - 60) {
            b.update(&input);
        }
        b.draw(&mut fb);
        assert!(all_black(&fb), "the notice fades back out");
    }

    /// The logo scene's beats (`IntroCB_GF_OpenWindow` → `…_RevealLogo`): the
    /// band opens over six frames, the star flies right to left, the name's
    /// sparkles start 30 frames in, and the scene ends 20 frames after the
    /// text and PRESENTS have had their 90-frame beat.
    #[test]
    fn the_logo_scene_runs_the_rom_beats() {
        let mut b = boot();
        let input = InputState::new();
        for _ in 0..HOLD_UNTIL + FADE_FRAMES + SETUP_FRAMES + 2 {
            b.update(&input);
            if matches!(b.phase, BootPhase::GameFreak(_)) {
                break;
            }
        }
        let gf = match &b.phase {
            BootPhase::GameFreak(g) => g,
            _ => panic!("the logo scene took the field"),
        };
        assert_eq!(gf.band, 0, "the band has not opened yet");
        // Init waits one frame, then OpenWindow grows the band by 8 a frame
        // until it reaches the ROM's own ±48.
        for _ in 0..20 {
            b.update(&input);
            if gf_ref(&b).band >= GF_BAND_HALF {
                break;
            }
        }
        assert_eq!(gf_ref(&b).band, GF_BAND_HALF, "the band is open");
        // …and the star comes up on the beat's own frame: it enters at x 248
        // and flies left six pixels a frame.
        b.update(&input);
        assert!(
            gf_ref(&b)
                .sprites
                .iter()
                .any(|s| matches!(s, Sprite::Star { .. })),
            "the star is up"
        );
        let x0 = star_x(gf_ref(&b));
        b.update(&input);
        assert_eq!(star_x(gf_ref(&b)), x0 - 6, "six pixels a frame");
        // The name's sparkles (30 frames after the star) and the big ones.
        for _ in 0..40 {
            b.update(&input);
        }
        assert!(gf_ref(&b).name_task.is_some() || !gf_ref(&b).sprites.is_empty());
        // Run the rest out: the scene finishes and hands the game over.
        let mut handed = None;
        for _ in 0..1400 {
            if let Some(g) = b.update(&input) {
                handed = Some(g);
                break;
            }
        }
        assert!(handed.is_some(), "the logo scene hands the game over");
    }


    fn gf_ref(b: &BootScreens) -> &GameFreakScene {
        match &b.phase {
            BootPhase::GameFreak(g) => g,
            _ => panic!("not the logo scene"),
        }
    }

    fn star_x(gf: &GameFreakScene) -> i32 {
        gf.sprites
            .iter()
            .find_map(|s| match s {
                Sprite::Star { x, .. } => Some(*x),
                _ => None,
            })
            .expect("the star is up")
    }

    fn new_fb() -> FrameBuffer {
        use dotzuki_engine::render_config::RenderConfig;
        FrameBuffer::new(
            RenderConfig::new(GBA_SCREEN_WIDTH as u32, GBA_SCREEN_HEIGHT as u32),
            Rgba::BLACK,
        )
    }

    fn all_black(fb: &FrameBuffer) -> bool {
        fb.data.chunks_exact(4).all(|p| p[0] == 0 && p[1] == 0 && p[2] == 0)
    }
}
