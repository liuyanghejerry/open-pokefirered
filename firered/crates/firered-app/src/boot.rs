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

#[path = "boot_gba.rs"]
mod boot_gba;

/// `BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, RGB_BLACK)` at setup and
/// its 0→16 twin at state 140: one unit per frame, so sixteen frames each way.
const FADE_FRAMES: u32 = 16;
/// `SetUpCopyrightScreen`'s own `case 140`: the notice holds until then. The
/// ROM's `gMain.state` lags the absolute frame counter by fourteen frames (its
/// own boot + state 0's setup): the measurement pins the ROM's fade-out to
/// 154→170 (its brightness curve is this port's shifted by two frames when the
/// port starts it at 156).
const HOLD_UNTIL: u32 = 154;
/// 开机那一路在版权页之前的那一段：`AgbMain` 的初始化（堆、`InitMainCallbacks`、
/// 声音引擎……），屏幕上还是 `PLTT[0]` 的白。量出来的：真机开局第 1..14 帧全白，
/// 第 15 帧起才是版权页的淡入 —— 版权页自己的白占 3 帧（见下），所以这一段是 11。
///
/// RESTART 那一路**没有**它：`CB2_InitCopyrightScreenAfterTitleScreen()`
/// （src/intro.c:1013-1016）= `SetUpCopyrightScreen()`，第一帧就是版权页自己的
/// 第 1 帧（真机 4348 白、4351 就是系数 14）。
const BOOTUP_FRAMES: u32 = 11;
/// 版权页自己的"整片白"：`SetUpCopyrightScreen` 的 case 0 把 `PLTT[0]` 写成
/// `RGB_WHITE`（`REVISION < 0xA` 这一支，src/intro.c:926-937）、VRAM 清 0 ——
/// 每个像素都是 index 0，白；`LoadCopyrightGraphics` 的调色板（entry 0 = 黑）要
/// 下一帧才画出来。真机的 RESTART 上白三帧（4348-4350），上一路（开机）白到 14。
const COPYRIGHT_WHITE_FRAMES: u32 = 3;
/// 白之后 `BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, RGB_WHITEALPHA)` 的
/// 系数从 16 起，**每两帧降 2**（`UpdateNormalPaletteFade` 的 `objPaletteToggle`：
/// 一帧 BG、一帧 OBJ，`y` 在 OBJ 那趟之后才步进）⇒ 14、12、…、0 各两帧，共 16 帧。
/// 真机开局的 15/16 → 223、17/18 → 191、… 就是这个。
const COPYRIGHT_DESCENT_FRAMES: u32 = 16;
/// The black beat between the notice and the logo scene: the ROM's
/// `CB2_SetUpIntro` states (the background, logo and text loads with their
/// `FreeTempTileDataBuffersIfPossible`/DMA waits) plus `IntroCB_Init`. The
/// count is *measured* off the ROM — its band's first row shows on frame 200,
/// six frames before the window has finished opening.
const SETUP_FRAMES: u32 = 24;

/// `IntroCB_Scene1`'s own setup: its states 0-1 wait on the tile copies
/// (`FreeTempTileDataBuffersIfPossible`, the grass' `DecompressAndCopyTileData
/// ToVram`). Measured off the ROM: three black frames (705-707, the shot's
/// backgrounds not up yet) and then the white lead-in on 708.
const SCENE1_SETUP_FRAMES: u32 = 2;
/// The grass task's own two-frame lag (`Scene1_Task_AnimateGrass`'s
/// `ChangeBgY` is one of the ROM's buffered register writes, and the shot's
/// frames are *displayed* frames): the task is created with the lead-in on
/// 708, and the cycle's first change lands on 716.
const SCENE1_GRASS_DELAY: u32 = 2;
/// The fade's tail before the shot's own clock starts (`UpdatePaletteFade`'s
/// `softwareFadeFinishing` counter plus the buffered writes' lag): the picture
/// clears on 718, the clock's first tick is 726, and its 20/30 marks land on
/// 745 (`Scene1_Task_BgZoom` + the grass scroll) and 755 (the white wipe).
const SCENE1_FADE_TAIL: u32 = 7;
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
    band: i32,
    /// `IntroCB_GF_Star` case 0's `PlaySE(MUS_GAME_FREAK)`, for the boot chain
    /// to hand to the game's own sound engine.
    pub cue: Option<BootCue>,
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
            band: 0,
            cue: None,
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
                    // `IntroCB_GF_Star` case 0's `PlaySE(MUS_GAME_FREAK)`.
                    self.cue = Some(BootCue::Se(firered_data::sfx::MUS_GAME_FREAK));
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
                    // over. `GFScene_CreatePresentsSprite()` is
                    // `#if REVISION >= 1` (src/intro.c:1247-1249): the port's
                    // target ROM is the 1.0 USA build, and the ROM frames bear
                    // that out — nothing is drawn between the logo's own beat
                    // and scene 1's grass (measured at frames 660-760).
                    self.obj_alpha = 0;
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
        self.draw_inner(fb, false);
    }

    fn draw_inner(&self, fb: &mut FrameBuffer, skip_full_letterbox_clear: bool) {
        if self.band <= 0 {
            fill(fb, Rgba::BLACK);
            return;
        }
        let top = (GBA_SCREEN_HEIGHT as i32 / 2 - self.band).max(0);
        let bottom = (GBA_SCREEN_HEIGHT as i32 / 2 + self.band).min(GBA_SCREEN_HEIGHT as i32);
        let fb_w = fb.width as usize;
        let fb_h = fb.height as usize;
        let top_u = (top as usize).min(fb_h);
        let bot_u = (bottom as usize).min(fb_h);
        let black_w = u32::from_le_bytes([0, 0, 0, 255]);
        if !skip_full_letterbox_clear {
            let (pre, words, post) = unsafe { fb.data.align_to_mut::<u32>() };
            if pre.is_empty() && post.is_empty() && words.len() >= fb_w * fb_h {
                words[..top_u * fb_w].fill(black_w);
                words[bot_u * fb_w..fb_h * fb_w].fill(black_w);
            } else {
                fill(fb, Rgba::BLACK);
            }
        } else if self.band < GF_BAND_HALF {
            let (pre, words, post) = unsafe { fb.data.align_to_mut::<u32>() };
            if pre.is_empty() && post.is_empty() && words.len() >= fb_w * fb_h {
                let clear_t0 = top_u.saturating_sub(2);
                let clear_b1 = (bot_u + 2).min(fb_h);
                words[clear_t0 * fb_w..top_u * fb_w].fill(black_w);
                words[bot_u * fb_w..clear_b1 * fb_w].fill(black_w);
            }
        }
        if fb_w == art::GF_BG_W
            && fb_h == art::GF_BG_H
            && top_u < bot_u
            && art::GF_BG_RGBA.blit_opaque_rows_to_fb(&mut fb.data, top_u, bot_u)
        {
            // Unpacked `top_u..bot_u` directly in ARM32 IWRAM (8 pixels per 32-bit ROM word).
        } else {
            art::GF_BG_RGBA.blit_band_with_pal_lut(
                &mut fb.data,
                fb_w,
                art::GF_BG_W,
                art::GF_BG_H,
                0,
                0,
                top_u,
                bot_u,
                0,
                (GBA_SCREEN_WIDTH as usize).min(fb_w),
                false,
                false,
                false,
                |p| {
                    if p[3] == 0 {
                        black_w
                    } else {
                        u32::from_le_bytes([p[0], p[1], p[2], 255])
                    }
                },
            );
        }
        // The window's own layer (BG2): "GAME FREAK inc." and the logo art.
        if self.text_shown {
            let a = self.bg2_alpha.clamp(0, 16) as u8;
            blit_alpha(
                fb,
                &art::GF_TEXT_RGBA,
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
                &art::GF_LOGO_RGBA,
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
                    &art::GF_STAR_RGBA,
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
                            &art::GF_SPARKLES_SMALL_RGBA,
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
                    // Both of the sprite's anims walk the same four 8x8
                    // frames: the ONCE one stops at the end (the callback
                    // restarts it), the LOOP one wraps (`sAnim_SparklesSmall_*`).
                    let frame = ((*anim_t / 4) % 4) as usize;
                    blit_frame(
                        fb,
                        &art::GF_SPARKLES_SMALL_RGBA,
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
                            &art::GF_SPARKLES_BIG_RGBA,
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
    }
}

#[inline]
fn fill_letterbox_and_band(fb: &mut FrameBuffer, band_c: Rgba) {
    fill_letterbox_and_band_opt(fb, band_c, false);
}

#[inline]
fn fill_letterbox_and_band_opt(fb: &mut FrameBuffer, band_c: Rgba, skip_letterbox: bool) {
    let black_w = u32::from_le_bytes([0, 0, 0, 255]);
    let band_w = u32::from_le_bytes([band_c.r, band_c.g, band_c.b, band_c.a]);
    let (pre, words, post) = unsafe { fb.data.align_to_mut::<u32>() };
    let fb_w = fb.width as usize;
    let fb_h = fb.height as usize;
    let top = (GF_BAND_TOP.max(0) as usize).min(fb_h);
    let bot = (GF_BAND_BOTTOM.max(0) as usize).min(fb_h);
    if pre.is_empty() && post.is_empty() && words.len() >= fb_w * fb_h {
        if !skip_letterbox {
            words[..top * fb_w].fill(black_w);
            words[bot * fb_w..fb_h * fb_w].fill(black_w);
        }
        words[top * fb_w..bot * fb_w].fill(band_w);
        return;
    }
    if !skip_letterbox {
        fill(fb, Rgba::BLACK);
    }
    for y in GF_BAND_TOP..GF_BAND_BOTTOM {
        for x in 0..GBA_SCREEN_WIDTH as i32 {
            fb.set_pixel(x as u32, y as u32, band_c);
        }
    }
}

fn fill(fb: &mut FrameBuffer, c: Rgba) {
    let word = u32::from_le_bytes([c.r, c.g, c.b, c.a]);
    let (prefix, words, suffix) = unsafe { fb.data.align_to_mut::<u32>() };
    if prefix.is_empty() && suffix.is_empty() {
        words.fill(word);
    } else {
        fb.clear(c);
    }
}

#[inline(always)]
fn div255_exact(v: u32) -> u8 {
    // Exact integer identity for all `0 <= v < 65535` (zero software division!).
    ((v + 1 + (v >> 8)) >> 8) as u8
}

#[inline(always)]
fn put_fb_pixel(fb: &mut FrameBuffer, px_idx: usize, r: u8, g: u8, b: u8) {
    let ptr = fb.data.as_mut_ptr();
    if (ptr as usize & 3) == 0 {
        unsafe {
            (ptr as *mut u32)
                .add(px_idx)
                .write(u32::from_le_bytes([r, g, b, 255]));
        }
    } else {
        let o = px_idx * 4;
        fb.data[o..o + 4].copy_from_slice(&[r, g, b, 255]);
    }
}

#[inline(always)]
fn blend_fb_pixel(fb: &mut FrameBuffer, px_idx: usize, sr: u8, sg: u8, sb: u8, a: u32) {
    if a >= 255 {
        put_fb_pixel(fb, px_idx, sr, sg, sb);
    } else {
        let inv = 255 - a;
        let ptr = fb.data.as_mut_ptr();
        if (ptr as usize & 3) == 0 {
            unsafe {
                let p = (ptr as *mut u32).add(px_idx);
                let dst = *p;
                let r = div255_exact(sr as u32 * a + (dst & 0xFF) * inv);
                let g = div255_exact(sg as u32 * a + ((dst >> 8) & 0xFF) * inv);
                let b = div255_exact(sb as u32 * a + ((dst >> 16) & 0xFF) * inv);
                *p = u32::from_le_bytes([r, g, b, 255]);
            }
        } else {
            let o = px_idx * 4;
            let r = div255_exact(sr as u32 * a + fb.data[o] as u32 * inv);
            let g = div255_exact(sg as u32 * a + fb.data[o + 1] as u32 * inv);
            let b = div255_exact(sb as u32 * a + fb.data[o + 2] as u32 * inv);
            fb.data[o..o + 4].copy_from_slice(&[r, g, b, 255]);
        }
    }
}

/// Paint an RGBA sheet clipped to a vertical band.
#[allow(clippy::too_many_arguments)]
fn blit_alpha(
    fb: &mut FrameBuffer,
    px: &firered_data::PackedRgba,
    w: usize,
    h: usize,
    ox: i32,
    oy: i32,
    alpha: u8,
    top: i32,
    bottom: i32,
) {
    if alpha == 0 {
        return;
    }
    if alpha >= 16 {
        let fb_w = fb.width as usize;
        let fb_h = fb.height as usize;
        let y0 = top.max(0).max(oy) as usize;
        let y1 = bottom
            .min(GBA_SCREEN_HEIGHT as i32)
            .min(fb_h as i32)
            .min(oy + h as i32)
            .max(0) as usize;
        let x0 = ox.max(0) as usize;
        let x1 = (ox + w as i32)
            .min(GBA_SCREEN_WIDTH as i32)
            .min(fb_w as i32)
            .max(0) as usize;
        if y0 < y1 && x0 < x1 {
            px.blit_band_with_pal_lut(
                &mut fb.data,
                fb_w,
                w,
                h,
                -ox,
                -oy,
                y0,
                y1,
                x0,
                x1,
                false,
                false,
                false,
                |p| u32::from_le_bytes([p[0], p[1], p[2], 255]),
            );
        }
        return;
    }
    let fb_w = fb.width as usize;
    let fb_h = fb.height as usize;
    for y in 0..h {
        let sy = oy + y as i32;
        if sy < top || sy >= bottom || sy < 0 || sy >= GBA_SCREEN_HEIGHT as i32 || sy as usize >= fb_h {
            continue;
        }
        let row_px = sy as usize * fb_w;
        for x in 0..w {
            let sx = ox + x as i32;
            if sx < 0 || sx >= GBA_SCREEN_WIDTH as i32 || sx as usize >= fb_w {
                continue;
            }
            let c_u32 = px.rgba_u32_at(y * w + x);
            let ca = c_u32 >> 24;
            if ca == 0 {
                continue;
            }
            let a = (ca * alpha as u32) >> 4;
            if a == 0 {
                continue;
            }
            blend_fb_pixel(
                fb,
                row_px + sx as usize,
                c_u32 as u8,
                (c_u32 >> 8) as u8,
                (c_u32 >> 16) as u8,
                a,
            );
        }
    }
}

/// One frame out of a stacked sheet (the sparkle anims).
#[allow(clippy::too_many_arguments)]
fn blit_frame(
    fb: &mut FrameBuffer,
    px: &firered_data::PackedRgba,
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
    if alpha == 0 {
        return;
    }
    let rows_per_frame = sheet_h / fh;
    let cols_per_frame = sheet_w / fw;
    let (cx, cy) = (frame % cols_per_frame, frame / cols_per_frame);
    if cy >= rows_per_frame {
        return;
    }
    let fb_w = fb.width as usize;
    let fb_h = fb.height as usize;
    if alpha >= 16 {
        let y0 = top.max(0).max(oy) as usize;
        let y1 = bottom
            .min(GBA_SCREEN_HEIGHT as i32)
            .min(fb_h as i32)
            .min(oy + fh as i32)
            .max(0) as usize;
        let x0 = ox.max(0) as usize;
        let x1 = (ox + fw as i32)
            .min(GBA_SCREEN_WIDTH as i32)
            .min(fb_w as i32)
            .max(0) as usize;
        if y0 < y1 && x0 < x1 {
            px.blit_band_with_pal_lut(
                &mut fb.data,
                fb_w,
                sheet_w,
                sheet_h,
                (cx * fw) as i32 - ox,
                (cy * fh) as i32 - oy,
                y0,
                y1,
                x0,
                x1,
                false,
                false,
                false,
                |p| u32::from_le_bytes([p[0], p[1], p[2], 255]),
            );
        }
        return;
    }
    for y in 0..fh {
        let sy = oy + y as i32;
        if sy < top || sy >= bottom || sy < 0 || sy >= GBA_SCREEN_HEIGHT as i32 || sy as usize >= fb_h {
            continue;
        }
        let row_px = sy as usize * fb_w;
        for x in 0..fw {
            let sx = ox + x as i32;
            if sx < 0 || sx >= GBA_SCREEN_WIDTH as i32 || sx as usize >= fb_w {
                continue;
            }
            let c_u32 = px.rgba_u32_at(((cy * fh + y) * sheet_w) + cx * fw + x);
            let ca = c_u32 >> 24;
            if ca == 0 {
                continue;
            }
            let a = (ca * alpha as u32) >> 4;
            if a == 0 {
                continue;
            }
            blend_fb_pixel(
                fb,
                row_px + sx as usize,
                c_u32 as u8,
                (c_u32 >> 8) as u8,
                (c_u32 >> 16) as u8,
                a,
            );
        }
    }
}

/// The backdrop, clipped to the band.
fn blit_band(
    fb: &mut FrameBuffer,
    px: &firered_data::PackedRgba,
    w: usize,
    h: usize,
    top: i32,
    bottom: i32,
) {
    let fb_w = fb.width as usize;
    let fb_h = fb.height as usize;
    let x_end = (GBA_SCREEN_WIDTH as usize).min(fb_w);
    for y in top.max(0)..bottom.min(GBA_SCREEN_HEIGHT as i32).min(fb_h as i32) {
        if y as usize >= h {
            continue;
        }
        let row_px = y as usize * fb_w;
        let src_row = y as usize * w;
        for x in 0..x_end {
            let idx = src_row + x;
            if idx >= px.pixel_count() {
                continue;
            }
            let c_u32 = px.rgba_u32_at(idx);
            if (c_u32 >> 24) == 0 {
                continue;
            }
            put_fb_pixel(
                fb,
                row_px + x,
                c_u32 as u8,
                (c_u32 >> 8) as u8,
                (c_u32 >> 16) as u8,
            );
        }
    }
}

/// The opening movie's first shot (`IntroCB_Scene1`, src/intro.c): the grass
/// close-up with the white light behind it — the grass cycles its three
/// animation frames every six frames, then the "zoom" (the background's own
/// three frames, every four) and the grass scrolling off as the second shot
/// takes over.
pub struct Scene1 {
    /// The song this shot starts, for the boot chain to play (`None` once it
    /// has been handed over).
    pub cue: Option<BootCue>,
    state: u32,
    timer: u32,
    grass_timer: u32,
    /// Frames left before the grass task starts ticking (its `ChangeBgY` is a
    /// buffered write, so the shot shows the change two frames after the tick).
    grass_delay: u32,
    grass_frame: i32,
    /// `sGpuBgConfigs2[BG_SCENE1_GRASS].bg_y`, 8.8. `ChangeBgY(…, tFrame << 15,
    /// SET)` resets it on a cadence frame, and the exit's `ChangeBgY(…,
    /// tScroll, BG_COORD_SUB)` keeps subtracting the *cumulative* scroll from
    /// whatever it holds — the "stutter" the ROM's own comment mentions
    /// (src/intro.c:1393-1395).
    grass_reg: i32,
    /// 8.8 fixed point, `tScroll += 0x120` per frame once it exits.
    grass_scroll: i32,
    exiting: bool,
    bg_timer: u32,
    bg_frame: i32,
    /// The white blend: 16 at `BeginNormalPaletteFade(…, -2, 16, 0, RGB_WHITE)`
    /// and back to 16 on the way out (`BlendPalettes(…, 16, RGB_WHITE)`).
    white: i32,
    /// `gPaletteFade.objPaletteToggle`: only every other frame carries a step.
    white_toggle: bool,
    done: bool,
}

impl Scene1 {
    fn new() -> Self {
        Self {
            cue: None,
            state: 0,
            timer: 0,
            grass_timer: 0,
            grass_delay: 0,
            grass_frame: 0,
            grass_reg: 0,
            grass_scroll: 0,
            exiting: false,
            bg_timer: 0,
            bg_frame: 0,
            // The setup frames are black (the shot's backgrounds are still
            // being copied in); the white lead-in comes up with state 2.
            white: 0,
            white_toggle: false,
            done: false,
        }
    }

    /// One frame: the setup beats, then the grass task and the zoom task.
    fn tick(&mut self) {
        match self.state {
            0 => {
                // `IntroCB_Scene1` case 0/1/2: the background and grass tiles
                // load (each state waits for its copy), then the fade begins.
                self.timer += 1;
                if self.timer >= SCENE1_SETUP_FRAMES {
                    self.timer = 0;
                    self.state = 1;
                }
            }
            1 => {
                // `CreateTask(Scene1_Task_AnimateGrass)` and the white lead-in:
                // `BeginNormalPaletteFade` writes the white palette straight to
                // the hardware, so the shot is up the frame it is entered.
                self.white = 16;
                self.grass_timer = 0;
                self.grass_delay = SCENE1_GRASS_DELAY;
                self.timer = 0;
                self.state = 2;
                // `CreateTask` inside the callback: the task list's walker has
                // already passed the new task's slot, so it first runs next
                // frame.
                return;
            }
            2 => {
                // The lead-in sits fully white while `BeginNormalPaletteFade`
                // runs its own first update: the ROM's frames hold it for four
                // (708-711).
                self.timer += 1;
                if self.timer >= 3 {
                    self.timer = 0;
                    self.state = 3;
                }
            }
            3 => {
                // `BeginNormalPaletteFade(…, -2, 16, 0, RGB_WHITE)`: `deltaY` 4
                // and `objPaletteToggle` puts the step on every *other* frame,
                // so the picture drops four units every two frames. Measured
                // off the ROM: 0.725 at 712/713, 0.486 at 714/715, 0.207 at
                // 716/717, clear at 718.
                self.white_toggle = !self.white_toggle;
                if self.white_toggle {
                    self.white = (self.white - 4).max(0);
                }
                if self.white == 0 && self.white_toggle {
                    // `m4aSongNumStart(MUS_INTRO_FIGHT)`.
                    self.cue = Some(BootCue::Music(firered_data::sfx::MUS_INTRO_FIGHT));
                    self.timer = 0;
                    self.state = 4;
                }
            }
            _ => {
                // `IntroCB_Scene1` case 4, after the fade's own tail (the ROM
                // only reaches it once `gPaletteFade.active` has cleared).
                self.timer += 1;
                if self.timer <= SCENE1_FADE_TAIL {
                    return self.tick_tasks();
                }
                let t = self.timer - SCENE1_FADE_TAIL;
                if t == 20 {
                    // `CreateTask(Scene1_Task_BgZoom)` + the grass scroll.
                    self.exiting = true;
                }
                if t >= 30 {
                    // `BlendPalettes(PALETTES_ALL & ~1, 16, RGB_WHITE)`: an
                    // instant white wipe into the second shot.
                    self.white = 16;
                    self.done = true;
                }
            }
        }
        self.tick_tasks();
    }

    /// The shot's tasks (`Scene1_Task_AnimateGrass`, `Scene1_Task_BgZoom`).
    fn tick_tasks(&mut self) {
        // The grass task only exists once the lead-in has created it, and its
        // changes show two frames after its own tick.
        if self.state >= 2 {
            if self.grass_delay > 0 {
                self.grass_delay -= 1;
            } else {
                // `Scene1_Task_AnimateGrass`: every six frames the next frame.
                self.grass_timer += 1;
                if self.grass_timer > 5 {
                    self.grass_timer = 0;
                    self.grass_frame = (self.grass_frame + 1) % 3;
                    self.grass_reg = self.grass_frame << 15;
                }
            }
        }
        if self.exiting {
            self.grass_scroll += 0x120;
            self.grass_reg -= self.grass_scroll;
        }
        // `Scene1_Task_BgZoom`: every four frames, up to the third frame.
        if self.exiting {
            self.bg_timer += 1;
            if self.bg_timer > 3 {
                self.bg_timer = 0;
                if self.bg_frame < 2 {
                    self.bg_frame += 1;
                }
            }
        }
    }

    fn draw(&self, fb: &mut FrameBuffer) {
        self.draw_inner(fb, false);
    }

    fn draw_inner(&self, fb: &mut FrameBuffer, skip_letterbox: bool) {
        if self.state < 2 {
            fill(fb, Rgba::BLACK);
            return;
        }
        let (br, bg, bb) = art::backdrop_rgba();
        let band_bg = white_blend(Rgba::new(br, bg, bb, 255), self.white);
        fill_letterbox_and_band_opt(fb, band_bg, skip_letterbox);
        let bg_y = self.bg_frame * art::S1_FRAME_STEP;
        blit_window_faded(fb, &art::S1_BG_RGBA, art::S1_STRIP_W, art::S1_STRIP_H, bg_y, self.white);
        let grass_y = self.grass_reg >> 8;
        blit_window_faded(fb, &art::S1_GRASS_RGBA, art::S1_STRIP_W, art::S1_STRIP_H, grass_y, self.white);
    }
}

/// One 240x160 window out of a strip, at `y` (clamped: the ROM's backgrounds
/// stop at their own edges), with optional 5-bit white palette blend.
fn blit_window_faded(
    fb: &mut FrameBuffer,
    px: &firered_data::PackedRgba,
    w: usize,
    h: usize,
    y: i32,
    white: i32,
) {
    let fb_w = fb.width as usize;
    let x_end = (GBA_SCREEN_WIDTH as usize).min(fb_w);
    let y_start = (GF_BAND_TOP as usize).min(fb.height as usize);
    let y_end = (GF_BAND_BOTTOM as usize).min(fb.height as usize);
    px.blit_band_with_pal_lut(
        &mut fb.data,
        fb_w,
        w,
        h,
        0,
        y,
        y_start,
        y_end,
        0,
        x_end,
        false,
        false,
        false,
        |c_px| {
            let c = white_blend(Rgba::new(c_px[0], c_px[1], c_px[2], 255), white);
            u32::from_le_bytes([c.r, c.g, c.b, 255])
        },
    );
}

/// `BlendPalette`'s own five-bit blend (src/blend_palette.c:5-20) for a single
/// colour: `c + (((31 - c) * y) >> 4)`. The second shot's palette fade reaches
/// its layers through their *palettes* rather than one overlay, and the
/// objects' palettes are one `UpdatePaletteFade` call behind the backgrounds'
/// (`gPaletteFade.objPaletteToggle` writes only one half each call).
fn white_blend(c: Rgba, y: i32) -> Rgba {
    if y <= 0 {
        return c;
    }
    let y = y.min(16) as u32;
    let blend = |v: u8| {
        let v5 = (v as u32) >> 3;
        let n5 = v5 + (((31 - v5) * y) >> 4);
        ((n5 << 3) | (n5 >> 2)) as u8
    };
    Rgba::new(blend(c.r), blend(c.g), blend(c.b), 255)
}

/// The same blend toward black: `c + (((0 - c) * y) >> 4)`, whose shift floors
/// — `c - (c * y + 15) / 16`. The fight scene's last fade really is this over
/// every palette but the backdrop's.
fn black_blend(c: Rgba, y: i32) -> Rgba {
    if y <= 0 {
        return c;
    }
    let y = y.min(16) as u32;
    let blend = |v: u8| {
        let v5 = (v as u32) >> 3;
        let n5 = v5 - (v5 * y + 15) / 16;
        ((n5 << 3) | (n5 >> 2)) as u8
    };
    Rgba::new(blend(c.r), blend(c.g), blend(c.b), 255)
}

/// `GetAnchorCoord` (src/sprite.c:1197-1218): the correction a scaled sprite's
/// own `x2`/`y2` needs to keep its matrix anchor where it was. The ROM's own
/// arithmetic — a division, a 512-shifted correction and a `modifier - …` — is
/// what puts each zoomed sprite exactly where the ROM's frames show it (the
/// Nidorino's box lands on (143, 51) on the zoom's first step, say).
fn anchor_coord(base_dim: i32, xformed: i32, modifier: i32) -> i32 {
    let sub = xformed - base_dim;
    let shift = if sub < 0 { (-sub) >> 9 } else { -(sub >> 9) };
    modifier - ((modifier * xformed) / base_dim + shift)
}

/// `UpdateSpriteMatrixAnchorPos`'s own work: the `x2`/`y2` a sprite of size
/// `w`x`h` anchored on (`ax`, `ay`) wants at scale `m` (`sAffineAnimStates`'s
/// own accumulator, 0x100 = 1:1). The matrix the hardware samples with is
/// `0x10000 / m`, so a bigger `m` is a bigger sprite.
fn anchor_offset(m: i32, w: i32, h: i32, ax: i32, ay: i32) -> (i32, i32) {
    let pa = 65_536 / m;
    (
        anchor_coord(w << 8, (w << 16) / pa, ax),
        anchor_coord(h << 8, (h << 16) / pa, ay),
    )
}

/// One affine-double object (`ST_OAM_AFFINE_DOUBLE`): its display box is twice
/// the sprite's own size, centred on the sprite's position, and every screen
/// pixel in it samples the art at
/// `((screen - centre) * (0x10000 / m) >> 8) + size / 2` — the ROM's own
/// fixed-point arithmetic, which is why the zoomed sprites' edges land on the
/// ROM's pixels rather than on a rounded-off approximation.
#[allow(clippy::too_many_arguments)]
fn blit_affine(
    fb: &mut FrameBuffer,
    cx: i32,
    cy: i32,
    m: i32,
    w: i32,
    h: i32,
    black: i32,
    texel: impl Fn(i32, i32) -> Option<Rgba>,
) {
    let pa = (65_536 / m).max(1);
    let max_dx = (((w / 2 + 1) << 8) + pa - 1) / pa + 1;
    let sx_start = (cx - max_dx).max(0);
    let sx_end = (cx + max_dx).min(GBA_SCREEN_WIDTH as i32).min(fb.width as i32);
    if sx_start >= sx_end {
        return;
    }
    let fb_w = fb.width as usize;
    let aligned = (fb.data.as_ptr() as usize & 3) == 0 && fb.data.len() >= fb_w * (GF_BAND_BOTTOM as usize) * 4;
    for sy in GF_BAND_TOP..GF_BAND_BOTTOM {
        let v = (((sy - cy) * pa) >> 8) + h / 2;
        if v < 0 || v >= h {
            continue;
        }
        let mut u_acc = (sx_start - cx) * pa;
        if aligned {
            let row_u32 = unsafe { (fb.data.as_mut_ptr() as *mut u32).add(sy as usize * fb_w) };
            for sx in sx_start..sx_end {
                let u = (u_acc >> 8) + w / 2;
                u_acc += pa;
                if u < 0 || u >= w {
                    continue;
                }
                let Some(c) = texel(u, v) else { continue };
                let bc = black_blend(c, black);
                unsafe {
                    *row_u32.add(sx as usize) = u32::from_le_bytes([bc.r, bc.g, bc.b, 255]);
                }
            }
        } else {
            for sx in sx_start..sx_end {
                let u = (u_acc >> 8) + w / 2;
                u_acc += pa;
                if u < 0 || u >= w {
                    continue;
                }
                let Some(c) = texel(u, v) else { continue };
                fb.set_pixel(sx as u32, sy as u32, black_blend(c, black));
            }
        }
    }
}

/// Fast 4bpp LUT affine blitter for Scene 3's zoomed Nidorino & 4 Gengar back pieces:
/// computes `black_blend` at most 16 times per sprite and samples raw 4bpp nibbles directly.
#[allow(clippy::too_many_arguments)]
fn blit_affine_packed_4bpp(
    fb: &mut FrameBuffer,
    px: &firered_data::PackedRgba,
    cx: i32,
    cy: i32,
    m: i32,
    w: i32,
    h: i32,
    black: i32,
    tile_base: Option<usize>,
    frame_y_base: usize,
) -> bool {
    let fb_w = fb.width as usize;
    if (fb.data.as_ptr() as usize & 3) != 0
        || fb.data.len() < fb_w * (GF_BAND_BOTTOM as usize) * 4
    {
        return false;
    }
    let Some((src4, pal64)) = px.mode_4bpp_raw() else {
        return false;
    };
    let mut lut = [0u32; 16];
    for i in 0..16 {
        let p = i * 4;
        if pal64[p + 3] != 0 {
            let bc = black_blend(Rgba::new(pal64[p], pal64[p + 1], pal64[p + 2], 255), black);
            lut[i] = u32::from_le_bytes([bc.r, bc.g, bc.b, 255]);
        }
    }
    let pa = (65_536 / m).max(1);
    let max_dx = (((w / 2 + 1) << 8) + pa - 1) / pa + 1;
    let sx_start = (cx - max_dx).max(0);
    let sx_end = (cx + max_dx).min(GBA_SCREEN_WIDTH as i32).min(fb_w as i32);
    if sx_start >= sx_end {
        return true;
    }
    let dst_u32 = fb.data.as_mut_ptr() as *mut u32;
    let src_len = src4.len();
    let tiles_per_row = (w as usize) >> 3;
    for sy in GF_BAND_TOP..GF_BAND_BOTTOM {
        let v = (((sy - cy) * pa) >> 8) + h / 2;
        if v < 0 || v >= h {
            continue;
        }
        let vi = v as usize;
        let row_u32 = unsafe { dst_u32.add(sy as usize * fb_w) };
        let mut u_acc = (sx_start - cx) * pa;
        if let Some(tile) = tile_base {
            let tile_row_base = tile + (vi >> 3) * tiles_per_row;
            let vy_in_tile = vi & 7;
            for sx in sx_start..sx_end {
                let u = (u_acc >> 8) + w / 2;
                u_acc += pa;
                if (u as u32) < (w as u32) {
                    let ui = u as usize;
                    let t = tile_row_base + (ui >> 3);
                    let x = ((t & 7) << 3) | (ui & 7);
                    let y = ((t >> 3) << 3) | vy_in_tile;
                    let idx = y * SCENE3_BACK_SHEET_W + x;
                    let b_idx = idx >> 1;
                    if b_idx < src_len {
                        let b = src4[b_idx];
                        let ci = if (idx & 1) == 0 { (b >> 4) as usize } else { (b & 0xF) as usize };
                        let c = lut[ci];
                        if c != 0 {
                            unsafe {
                                *row_u32.add(sx as usize) = c;
                            }
                        }
                    }
                }
            }
        } else {
            let row_base = (frame_y_base + vi) * (w as usize);
            for sx in sx_start..sx_end {
                let u = (u_acc >> 8) + w / 2;
                u_acc += pa;
                if (u as u32) < (w as u32) {
                    let idx = row_base + u as usize;
                    let b_idx = idx >> 1;
                    if b_idx < src_len {
                        let b = src4[b_idx];
                        let ci = if (idx & 1) == 0 { (b >> 4) as usize } else { (b & 0xF) as usize };
                        let c = lut[ci];
                        if c != 0 {
                            unsafe {
                                *row_u32.add(sx as usize) = c;
                            }
                        }
                    }
                }
            }
        }
    }
    true
}

/// One pixel of the fight sheet's 64x192 tile run (`gf_s3_gengar_back.bin`):
/// the sprite's own pixel (`u`, `v`) sits at tile
/// `tile + (v / 8) * (w / 8) + u / 8`, whose 8x8 block the sheet keeps
/// row-major — so a 32-wide sprite's rows are packed two to a sheet row.
fn back_texel(tile: usize, w: usize, u: i32, v: i32) -> Option<Rgba> {
    let (ui, vi) = (u as usize, v as usize);
    let t = tile + (vi / 8) * (w / 8) + ui / 8;
    let x = (t % 8) * 8 + ui % 8;
    let y = (t / 8) * 8 + vi % 8;
    let c_px = art::S3_GENGAR_BACK_RGBA.rgba_at(y * SCENE3_BACK_SHEET_W + x);
    if c_px[3] == 0 {
        None
    } else {
        Some(Rgba::new(c_px[0], c_px[1], c_px[2], 255))
    }
}

/// One pixel of the Nidorino's own stacked frames (64x320, five 64x64).
fn nidorino_texel(frame: usize, u: i32, v: i32) -> Option<Rgba> {
    let idx = (frame * art::S3_MON_H + v as usize) * art::S3_MON_W + u as usize;
    let c_px = art::S3_NIDORINO_RGBA.rgba_at(idx);
    if c_px[3] == 0 {
        None
    } else {
        Some(Rgba::new(c_px[0], c_px[1], c_px[2], 255))
    }
}

/// A blit that *wraps* on both axes, the way a GBA background does: the
/// screen's pixel (x, y) reads the strip's ((x0 + x) mod w, (y0 + y) mod h).
/// The second shot's layers all pan across their whole map (256 px wide by
/// 256 or 512 tall — `screenSize` 0 and 2 in `sBgTemplates_Scene2`).
fn blit_wrapped(
    fb: &mut FrameBuffer,
    px: &firered_data::PackedRgba,
    w: usize,
    h: usize,
    x0: i32,
    y0: i32,
    white: i32,
) {
    let fb_w = fb.width as usize;
    let x_end = (GBA_SCREEN_WIDTH as usize).min(fb_w);
    let y_start = (GF_BAND_TOP as usize).min(fb.height as usize);
    let y_end = (GF_BAND_BOTTOM as usize).min(fb.height as usize);
    px.blit_band_with_pal_lut(
        &mut fb.data,
        fb_w,
        w,
        h,
        x0,
        y0,
        y_start,
        y_end,
        0,
        x_end,
        true,
        true,
        false,
        |c_px| {
            let c = white_blend(Rgba::new(c_px[0], c_px[1], c_px[2], 255), white);
            u32::from_le_bytes([c.r, c.g, c.b, 255])
        },
    );
}

/// One 64x64 object set down by its *centre* (`CreateSprite`'s convention:
/// the OAM position is the sprite's centre).
fn blit_sprite(
    fb: &mut FrameBuffer,
    px: &firered_data::PackedRgba,
    w: usize,
    h: usize,
    cx: i32,
    cy: i32,
    white: i32,
) {
    let x0 = cx - w as i32 / 2;
    let y0 = cy - h as i32 / 2;
    let fb_w = fb.width as usize;
    let y_start = y0.max(GF_BAND_TOP).clamp(0, fb.height as i32) as usize;
    let y_end = (y0 + h as i32).min(GF_BAND_BOTTOM).clamp(0, fb.height as i32) as usize;
    let x_start = x0.max(0).min(GBA_SCREEN_WIDTH as i32) as usize;
    let x_end = (x0 + w as i32).clamp(0, GBA_SCREEN_WIDTH as i32).min(fb_w as i32) as usize;
    px.blit_band_with_pal_lut(
        &mut fb.data,
        fb_w,
        w,
        h,
        -x0,
        -y0,
        y_start,
        y_end,
        x_start,
        x_end,
        false,
        false,
        false,
        |c_px| {
            let c = white_blend(Rgba::new(c_px[0], c_px[1], c_px[2], 255), white);
            u32::from_le_bytes([c.r, c.g, c.b, 255])
        },
    );
}

/// `IntroCB_Scene2`'s own beats: the lead-in's white comes up the frame the
/// shot is entered (756) and steps out over 760/762/764/766 — the first shot's
/// own clock, shifted by 48. The shot's two phases then run the ROM's sixty
/// frames each, but their clocks start a few frames into them (the fade's
/// `softwareFadeFinishing` tail, the layer reveals' own buffered-write lag and
/// — for the close-up — the DMA wait `IntroCB_Scene2` case 5 does): measured,
/// the cut lands on 832 and the wipe onto scene 3 on 896.
const SCENE2_FADE_TAIL: u32 = 6;
const SCENE2_CUT_TAIL: u32 = 3;
const SCENE2_WIDE_FRAMES: u32 = 60;
const SCENE2_CLOSE_FRAMES: u32 = 60;
/// The wide shot's two pan tasks first show one frame after their own script
/// starts (the register writes are buffered): the forest starts moving on 758.
const SCENE2_PAN_DELAY: u32 = 1;
/// `CreateSprite(&sSpriteTemplate_Scene2_Gengar, 72, 80, …)` and Nidorino's
/// 168: the wide shot's two objects, by centre.
const SCENE2_GENGAR_AT: (i32, i32) = (72, 80);
const SCENE2_NIDORINO_AT: (i32, i32) = (168, 80);

/// The opening movie's second shot (`IntroCB_Scene2`, src/intro.c): the forest
/// pans behind the plants while Gengar and Nidorino stand in the wide shot,
/// then the shot cuts to their close-ups and pans those (`Scene2_Task_PanMons`)
/// before the fight scene takes over.
pub struct Scene2 {
    state: u32,
    timer: u32,
    /// `BG_SCENE2_BACKGROUND`'s X, 8.8 (`Scene2_Task_PanForest`'s
    /// `ChangeBgX(…, 0x0E0, BG_COORD_SUB)`).
    bg_x: i32,
    /// `BG_SCENE2_PLANTS`'s X, 8.8 (`…, 0x110, BG_COORD_ADD`).
    plants_x: i32,
    /// `BG_SCENE2_BACKGROUND`'s Y, 8.8: 0 for the wide shot (its map's upper
    /// half), `0x10000` once the close-up takes over.
    bg_y: i32,
    /// The close-ups' own Y registers, 8.8: `ChangeBgY(…, 0x1CE00, SET)` and
    /// `ChangeBgY(…, 0x2800, SET)`, then ±0x20 / 0x24 per frame.
    gengar_y: i32,
    nidorino_y: i32,
    /// The close-up is on (the sprites are gone, the mon backgrounds shown).
    close_up: bool,
    /// Frames of the current phase's own tail before its clock starts (the
    /// fade's finishing at first, the DMA wait at the cut).
    tail: u32,
    /// Frames left before the pan tasks first run (see `SCENE2_PAN_DELAY`).
    pan_delay: u32,
    white: i32,
    /// The objects' own palette step — one call behind (see [`white_blend`]).
    white_obj: i32,
    white_toggle: bool,
    done: bool,
}

impl Scene2 {
    fn new() -> Self {
        Self {
            // `IntroCB_Scene2`'s state 0 has already run by the frame the movie
            // hands over: this shot's first *tick* is the lead-in the wipe
            // hides.
            state: 1,
            timer: 0,
            bg_x: 0,
            plants_x: 0,
            bg_y: 0,
            gengar_y: 0x1_CE00,
            nidorino_y: 0x2800,
            close_up: false,
            tail: SCENE2_FADE_TAIL,
            pan_delay: SCENE2_PAN_DELAY,
            // `IntroCB_Scene2` case 0's `BlendPalettes(PALETTES_ALL & ~1, 16,
            // RGB_WHITE)`: the shot opens white, right where the first one's
            // own wipe left it.
            white: 16,
            white_obj: 16,
            white_toggle: false,
            done: false,
        }
    }

    /// One frame: the lead-in's fade, the wide shot's sixty, the close-up's.
    fn tick(&mut self) {
        // The objects' palettes get their write one `UpdatePaletteFade` call
        // after the backgrounds': they always show the *previous* frame's step.
        self.white_obj = self.white;
        match self.state {
            1 => {
                // Case 2: `BeginNormalPaletteFade(PALETTES_ALL & ~1, -2, 16, 0,
                // RGB_WHITE)` — the same four-unit, two-frame steps as the
                // first shot, and `CreateTask(Scene2_Task_PanForest)` with the
                // two sprite creations happen on this very frame. The task's
                // own first tick is the next frame (the walker has already
                // passed its slot).
                self.white = 16;
                self.timer = 0;
                self.state = 2;
                self.pan_delay = SCENE2_PAN_DELAY;
                return;
            }
            2 => {
                // The lead-in holds for four frames (756-759).
                self.timer += 1;
                if self.timer >= 3 {
                    self.timer = 0;
                    self.state = 3;
                }
            }
            3 => {
                self.white_toggle = !self.white_toggle;
                if self.white_toggle {
                    self.white = (self.white - 4).max(0);
                }
                if self.white == 0 && self.white_toggle {
                    self.timer = 0;
                    self.state = 4;
                }
            }
            _ => {
                self.timer += 1;
                if self.timer <= self.tail {
                    return self.tick_tasks();
                }
                let t = self.timer - self.tail;
                if self.close_up {
                    if t >= SCENE2_CLOSE_FRAMES {
                        // `SetIntroCB(this, IntroCB_Scene3_Entrance)`: the white
                        // wipe the fight scene opens on.
                        self.white = 16;
                        self.done = true;
                    }
                } else if t >= SCENE2_WIDE_FRAMES {
                    // Case 4's own cut: the pan task and the sprites go, the
                    // close-up's task starts and the background drops to its
                    // lower half. `Scene2_Task_PanMons` first runs next frame.
                    self.close_up = true;
                    self.bg_y = 0x1_0000;
                    self.timer = 0;
                    self.tail = SCENE2_CUT_TAIL;
                    return;
                }
            }
        }
        self.tick_tasks();
    }

    /// `Scene2_Task_PanForest` / `Scene2_Task_PanMons`.
    fn tick_tasks(&mut self) {
        if self.close_up {
            // `Scene2_Task_PanMons`: Gengar up, Nidorino down, ~1/8 px a frame.
            self.gengar_y += 0x20;
            self.nidorino_y -= 0x24;
        } else if self.state >= 2 {
            if self.pan_delay > 0 {
                self.pan_delay -= 1;
                return;
            }
            // `Scene2_Task_PanForest`: the forest left, the plants right.
            self.bg_x -= 0x0E0;
            self.plants_x += 0x110;
        }
    }

    fn draw(&self, fb: &mut FrameBuffer) {
        self.draw_inner(fb, false);
    }

    fn draw_inner(&self, fb: &mut FrameBuffer, skip_letterbox: bool) {
        let (br, bg, bb) = art::backdrop_rgba();
        fill_letterbox_and_band_opt(fb, Rgba::new(br, bg, bb, 255), skip_letterbox);
        let bg_y = self.bg_y >> 8;
        if !self.close_up {
            // The wide shot: the forest, its two objects, the plants over both.
            blit_wrapped(
                fb,
                &art::S2_BG_RGBA,
                art::S2_BG_W,
                art::S2_BG_H,
                self.bg_x >> 8,
                bg_y,
                self.white,
            );
            blit_sprite(
                fb,
                &art::S2_GENGAR_RGBA,
                art::S2_MON_W,
                art::S2_MON_H,
                SCENE2_GENGAR_AT.0,
                SCENE2_GENGAR_AT.1,
                self.white_obj,
            );
            blit_sprite(
                fb,
                &art::S2_NIDORINO_RGBA,
                art::S2_MON_W,
                art::S2_MON_H,
                SCENE2_NIDORINO_AT.0,
                SCENE2_NIDORINO_AT.1,
                self.white_obj,
            );
            blit_wrapped(
                fb,
                &art::S2_PLANTS_RGBA,
                art::S2_BG_W,
                art::S2_BG_W,
                self.plants_x >> 8,
                0,
                self.white,
            );
        } else {
            // The close-up: the background's lower half, then Gengar (behind)
            // and Nidorino (in front of it, `sBgTemplates_Scene2`'s priorities
            // 2 and 1).
            blit_wrapped(
                fb,
                &art::S2_BG_RGBA,
                art::S2_BG_W,
                art::S2_BG_H,
                self.bg_x >> 8,
                bg_y,
                self.white,
            );
            blit_wrapped(
                fb,
                &art::S2_GENGAR_CLOSE_RGBA,
                art::S2_BG_W,
                art::S2_BG_W,
                0,
                self.gengar_y >> 8,
                self.white,
            );
            blit_wrapped(
                fb,
                &art::S2_NIDORINO_CLOSE_RGBA,
                art::S2_BG_W,
                art::S2_BG_W,
                0,
                self.nidorino_y >> 8,
                self.white,
            );
        }
    }
}


/// `IntroCB_Scene3_Entrance`'s own beats: the shot opens on the wipe the second
/// one left (895-897), cuts to the fight scene's forest on 898, and then runs
/// the entrance — the Gengar layer sliding in from 0x1800 at 0x400 a frame
/// (its bounce flipping its Y every thirty), Nidorino walking from x=0 to 180,
/// and the grass clump the state 3 creates on its sixteenth frame.
const SCENE3_ENTRANCE_WHITE: u32 = 3;
/// `WIN0H`: the left half hides the Gengar layer while it slides in.
const SCENE3_WIN0_H: i32 = GBA_SCREEN_WIDTH as i32 / 2;
/// `Scene3_Task_GengarEnter`: 0x1800 + 0x400 a frame (16 less once forty moves
/// are in) up to 0xEF00; `WIN0` goes off at 0x8000.
const SCENE3_GENGAR_X_START: i32 = 0x1800;
const SCENE3_GENGAR_X_END: i32 = 0xEF00;
const SCENE3_GENGAR_X_FAST: i32 = 0x400;
const SCENE3_GENGAR_WIN0_OFF: i32 = 0x8000;
/// `Scene3_Task_GengarBounce`: `(tState << 15) + 0x1F000`, flipped every 30.
const SCENE3_GENGAR_Y_BASE: i32 = 0x1_F000;
const SCENE3_GENGAR_Y_STEP: i32 = 0x8000;
/// `Scene3_Task_BgScroll`: 0x400 a frame until the grass clump passes, 0x20 then.
const SCENE3_BG_FAST: i32 = 0x400;
const SCENE3_BG_SLOW: i32 = 0x20;
/// `Scene3_StartNidorinoEntrance(sprite, 0, 180, 52)`: x walks from 0 to 180
/// over 52 frames of 16x-fixed steps, then eases off one unit a frame from 40.
const SCENE3_NIDORINO_X_END: i32 = 180;
const SCENE3_NIDORINO_SPEED: i32 = ((SCENE3_NIDORINO_X_END - 0) << 4) / 52;
const SCENE3_NIDORINO_Y: i32 = 100;
/// `IntroCB_Scene3_Fight`'s first beat: thirty frames of calm, then
/// `Scene3_StartNidorinoCry` — the crouch for nine frames, the cry itself (the
/// cry *sound* is not wired into the boot chain yet), then a fourty-nine frame
/// bounce before the callback goes back to `SpriteCallbackDummy`.
const SCENE3_FIGHT_CALM: u32 = 30;
const SCENE3_CRY_CROUCH: u32 = 9;
const SCENE3_CRY_BOUNCE: u32 = 48;
/// `Scene3_Task_GengarAttack`: the Gengar layer's own arc — `tSinIdx` starts at
/// 64 and steps back over state 1 (sixteen frames), pauses (state 2, its 14th
/// frame flags `gengarAttackLanded`), swings forward over state 3 (eight
/// frames, the swipe sprites and the third animation frame on its 4th) and
/// returns over state 4 (four frames).
/// `swipe.png`'s own height (it holds the two 32x64/32x16 blocks the swipe
/// anims name).
const SCENE3_SWIPE_SHEET_H: usize = 160;
const GENGAR_FRAME_NORMAL: i32 = 0;
const GENGAR_FRAME_ARM_UP: i32 = 2;
const GENGAR_FRAME_SWIPE: i32 = 3;
/// `SpriteCB_NidorinoRecoil`: crouch for five frames, then the backward jump
/// (`sSpeedX` from 40 easing off, the sine riding `sOffsetX`), the landing and
/// the ground slide with a dust burst every seventh frame (two sprites a burst,
/// from a *fixed* seed so the intro plays the same every time).
const SCENE3_RECOIL_CROUCH: u32 = 5;
const SCENE3_RECOIL_JUMP: u32 = 16;
const SCENE3_RECOIL_SLIDE: u32 = 13;
/// `RAND_MULT` (`include/random.h`), the dust's own little LCG: the seed rides
/// on `sRandSeed` (an `s16`, so only the low half of the product survives).
const SCENE3_RAND_MULT: i32 = 1_103_515_245;
/// The Nidorino's own animation frames (`ANIM_NIDORINO_*` = the sheet's tile
/// offsets 0/64/128/192/256 = its five 64x64 frames).
const NIDORINO_NORMAL: usize = 0;
const NIDORINO_CRY: usize = 1;
const NIDORINO_CROUCH: usize = 2;
const NIDORINO_HOP: usize = 3;
const NIDORINO_ATTACK: usize = 4;

/// `Scene3_StartNidorinoHop`'s own fields, from the recoil's return hop
/// (`16, -sprite->x2, 4`) through the two short ones before the attack
/// (`8, 12, 5`).
#[derive(Clone, Copy)]
struct HopState {
    state: u32,
    air_time: i32,
    offset_x: i32,
    speed_x: i32,
    sin_idx: i32,
    speed_y: i32,
    timer: u32,
    /// `sHeightShift`: 5 is the short hop that stays crouched (its last state
    /// is skipped), 4 the return hop that ends back in the normal frame.
    height_shift: u32,
}

/// `Scene3_StartNidorinoAttack` + `SpriteCB_NidorinoAttack`'s own fields.
#[derive(Clone, Copy)]
struct AttackState {
    state: u32,
    timer: i32,
    shake_timer: i32,
    speed: i32,
}

/// `Scene3_CreateGengarSprite`: the fight's four Gengar back sprites, each
/// (tile offset, width, height, centre x, centre y, matrix anchor x, anchor y)
/// — the tile runs `sAnims_Scene3_Gengar` names, the centres the loop's own
/// `(i & 1) * 48 + 49` / `(i / 2) * 64 + 72`, and the anchors
/// `sGengarZoomMatrixAnchors` (every piece's corner nearest the composite's
/// middle, so the zoom grows the whole back about its centre).
const SCENE3_GENGAR_BACK: [(usize, usize, usize, i32, i32, i32, i32); 4] = [
    (0, 64, 64, 49, 72, 63, 63),
    (64, 32, 64, 97, 72, 0, 63),
    (96, 64, 64, 49, 136, 63, 0),
    (160, 32, 64, 97, 136, 0, 0),
];
/// The order the four pieces are drawn in, *back to front* — measured off the
/// ROM's zoom frames, where growing them makes the pieces overlap by 10-12 px
/// and the winner is plain to see. `SortSprites` keys them by (priority, y):
/// all four are OBJ priority 1 / subpriority 8, so the lower pair (their OAM
/// y 76 against the upper pair's 4) sorts in front — that much is in the
/// code. Which of a tied pair wins comes out of that sort's documented
/// undefined behaviour; the pixels say sprite 0 is over sprite 1 and sprite 3
/// over sprite 2, which is this order (1 behind 0, 2 behind 3) drawn as
/// written.
const SCENE3_GENGAR_BACK_ORDER: [usize; 4] = [1, 0, 2, 3];
/// The fight sheet's own layout (`sFightSceneGengarBack_Gfx`): 64x192 of 8x8
/// tiles, so a 32-wide sprite's rows are packed two to a sheet row — the
/// pieces are cut by *tile run*, not by rectangle.
const SCENE3_BACK_SHEET_W: usize = 64;
/// `sAffineAnim_Scene3_Mons_Zoom`: `AFFINEANIMCMD_FRAME(256, 256, 0, 0)` then
/// `AFFINEANIMCMD_FRAME(32, 32, 0, 8)`. The engine's own scale accumulator
/// (`sAffineAnimStates[].xScale`, 0x100 being 1:1) *adds* the relative step
/// every frame the animation is continued — `DecrementAffineAnimDelayCounter`
/// returns the pause flag, so `AffineAnimDelay` applies the frame each time —
/// so the sprites grow to 2x over the eight frames after the zoom's own, and
/// the OAM matrix the hardware samples with is `0x10000 / scale`.
const SCENE3_ZOOM_START: i32 = 0x100;
const SCENE3_ZOOM_STEP: i32 = 32;
const SCENE3_ZOOM_STEPS: u32 = 8;
/// `BeginNormalPaletteFade((1 << 1) | (1 << 2), 2, 0, 16, RGB_WHITE)`: only the
/// two BG palettes (the forest and the Gengar layer's) go white — the sprites'
/// own palettes are in the upper half of the selector and stay untouched.
const SCENE3_FADE_BG: u32 = (1 << 1) | (1 << 2);
/// `BeginNormalPaletteFade(PALETTES_ALL & ~1, -2, 0, 16, RGB_BLACK)`: every
/// palette but the backdrop's, both halves. A negative delay raises the step
/// to four units and drops the wait entirely (`BeginNormalPaletteFade` sets
/// `deltaY = 2 + -delay`, `delay = 0`), so the black fade moves a step a
/// frame — the forest on one frame, the sprites on the next.
const SCENE3_FADE_ALL: u32 = 0xFFFF_FFFE;

/// The grass clump (`Scene3_CreateGrassSprite` + `SpriteCB_Grass`): created on
/// the entrance's sixteenth frame at x 296, 5 px a frame to 52 (where the pan
/// slows), then 1 px to -32.
const SCENE3_GRASS_AT: i32 = 296;
const SCENE3_GRASS_SLOW_AT: i32 = 52;
const SCENE3_GRASS_Y: i32 = 112;

/// `SpriteCB_NidorinoRecoil`'s own fields.
#[derive(Clone, Copy)]
struct RecoilState {
    state: u32,
    timer: u32,
    offset_x: i32,
    sin_idx: i32,
    land_timer: u32,
    slowdown_timer: u32,
    rand_seed: i16,
    speed_x: i32,
}

/// One recoil dust puff (`CreateNidorinoRecoilDustSprites`).
struct DustSprite {
    x16: i32,
    y16: i32,
    x: i32,
    y: i32,
    speed_x: i32,
    speed_y: i32,
    age: u32,
    /// `sInvisibleTimer`: the dust flashes in and out on its own three-frame
    /// cycle (`++sInvisibleTimer > 1` toggles `invisible`), the pair's two
    /// sprites starting one apart so only one of them shows at a time.
    invisible_timer: u32,
    invisible: bool,
}

/// A sound the boot chain's own beats start, handed to the game's engine
/// (`BootScreens` plays it): the ROM reaches for `m4aSongNumStart` /
/// `PlaySE` / `PlayCry_ByMode` from inside the movie's callbacks, which do not
/// own a sound engine of their own here.
pub enum BootCue {
    /// `m4aSongNumStart` (a BGM request).
    Music(u16),
    /// `PlaySE` — the logo scene starts `MUS_GAME_FREAK` this way.
    Se(u16),
    /// `PlayCry_ByMode(species, pan, mode)`.
    Cry { species: &'static str, pan: i8, mode: firered_data::cries::CryMode },
}

/// The grass clump's own state (`SpriteCB_Grass`).
struct GrassClump {
    x16: i32,
    speed: i32,
    slow: bool,
}

/// `gPaletteFade`'s normal-fade clock (`BeginNormalPaletteFade` +
/// `UpdateNormalPaletteFade`, src/palette.c): one *half* of the palette buffer
/// is blended per update — the BG half on one call, the OBJ half on the next,
/// `objPaletteToggle` choosing which — and the blend level only steps when the
/// toggle comes back round (`if (!toggle) { …delay… }` guards the level, the
/// advance sits after the second half's blend). Both of the shot's fades fall
/// out of that: the white one (delay 2, BG palettes only) moves every four
/// frames, and the black one (delay -2, four units a step) alternates between
/// the forest and the sprites — measured, the forest takes its first step on
/// 1382 and the sprites on 1383.
struct PaletteFade {
    /// Which palettes the fade covers; bit n is palette n (0..15 the BG's, 16+
    /// the sprites').
    selected: u32,
    y: i32,
    target: i32,
    delta: i32,
    delay: i32,
    counter: i32,
    /// The next update blends the OBJ half.
    obj_half: bool,
    active: bool,
    /// `softwareFadeFinishing`: the level reached the target, five more updates
    /// and `active` clears.
    finishing: bool,
    finish_counter: u32,
    /// The level each half was last blended at — the state the screen is in.
    level_bg: i32,
    level_obj: i32,
}

impl PaletteFade {
    fn new() -> Self {
        Self {
            selected: 0,
            y: 0,
            target: 0,
            delta: 2,
            delay: 0,
            counter: 0,
            obj_half: false,
            active: false,
            finishing: false,
            finish_counter: 0,
            level_bg: 0,
            level_obj: 0,
        }
    }

    /// `BeginNormalPaletteFade`, whose own `UpdatePaletteFade()` runs one
    /// blend right away.
    fn begin(&mut self, selected: u32, delay: i32, start: i32, target: i32) {
        self.delta = 2;
        self.delay = delay;
        if delay < 0 {
            self.delta += -delay;
            self.delay = 0;
        }
        self.selected = selected;
        self.counter = self.delay;
        self.y = start;
        self.target = target;
        self.active = true;
        self.finishing = false;
        self.finish_counter = 0;
        self.obj_half = false;
        self.update();
    }

    /// One `UpdateNormalPaletteFade`.
    fn update(&mut self) {
        if !self.active {
            return;
        }
        if self.finishing {
            if self.finish_counter == 4 {
                self.active = false;
                self.finishing = false;
                self.finish_counter = 0;
            } else {
                self.finish_counter += 1;
            }
            return;
        }
        if !self.obj_half {
            if self.counter < self.delay {
                self.counter += 1;
                return;
            }
            self.counter = 0;
        }
        if !self.obj_half {
            if self.selected & 0xFFFF != 0 {
                self.level_bg = self.y;
            }
        } else if self.selected >> 16 != 0 {
            self.level_obj = self.y;
        }
        self.obj_half = !self.obj_half;
        if !self.obj_half {
            if self.y == self.target {
                self.selected = 0;
                self.finishing = true;
            } else {
                self.y = if self.y < self.target {
                    (self.y + self.delta).min(self.target)
                } else {
                    (self.y - self.delta).max(self.target)
                };
            }
        }
    }
}

/// The opening movie's third shot (`IntroCB_Scene3_Entrance` / `_Fight`): the
/// fight scene's forest with the animated Gengar layer sliding in over it and
/// Nidorino walking on — then the fight itself, Nidorino's cry, its two short
/// hops back, its jump at Gengar, Gengar's own attack and Nidorino's recoil,
/// the four Gengar back sprites taking the layer's place, the two zooms and
/// the white and black fades that hand the screen to the title.
pub struct Scene3 {
    state: u32,
    timer: u32,
    /// `BG_SCENE3_GENGAR`'s X, 8.8 (`Scene3_Task_GengarEnter`).
    gengar_x: i32,
    /// Its own scroll clock: the task speeds 0x400 a frame, easing by 16 once
    /// forty moves are in.
    gengar_moves: u32,
    gengar_speed: i32,
    /// `Scene3_Task_GengarBounce`'s `tState`/`tTimer` and its pause flag.
    bounce_state: i32,
    bounce_timer: u32,
    bounce_paused: bool,
    /// `BG_SCENE3_BACKGROUND`'s X, 8.8 (`Scene3_Task_BgScroll`).
    bg_x: i32,
    bg_slow: bool,
    /// Nidorino's entrance (`Scene3_StartNidorinoEntrance`, 16x fixed point).
    nidorino_x: i32,
    nidorino_x16: i32,
    nidorino_speed: i32,
    nidorino_timer: u32,
    nidorino_entering: bool,
    /// The clump of grass (`Scene3_CreateGrassSprite`, on the sixteenth frame
    /// of state 3).
    grass: Option<GrassClump>,
    /// The white the shot opens on, cut off whole by state 2's
    /// `BlendPalettes(PALETTES_ALL & ~1, 0, RGB_WHITE)`.
    white: i32,
    /// `WIN0`'s left half still hides the Gengar layer (off at 0x8000).
    win0: bool,
    /// The entrance is over: the fight's own beats own the shot from here.
    fight: bool,
    /// Frames the shot has been ready to hand over (the ROM's `SetIntroCB`
    /// lands one callback later, so the port waits two frames — measured: the
    /// cry comes out on 987).
    handover: u32,
    /// `IntroCB_Scene3_Fight`'s own state: the cry, the two hops, the attack,
    /// the Gengar back sprites, the layer's exit, the two zooms and the fades.
    fight_state: u32,
    /// The Nidorino's own animation frame (`StartSpriteAnim`'s index) and the
    /// `x2`/`y2` its callbacks ride on.
    anim: usize,
    y2: i32,
    x2: i32,
    /// The sprite's own y once `Scene3_NidorinoZoom` has folded `y2` in.
    nidorino_y: i32,
    /// `Scene3_StartNidorinoHop`'s state (the recoil's return hop and the two
    /// short ones before the attack).
    hop: Option<HopState>,
    /// `Scene3_StartNidorinoAttack`'s state.
    attack: Option<AttackState>,
    /// The Gengar's attack task exists (it is created only once the fight's
    /// state 3 hands over).
    atk_running: bool,
    /// `Scene3_Task_GengarAttack`'s own state machine and its sine arc.
    atk_state: u32,
    atk_timer: u32,
    atk_sin: i32,
    atk_frame: i32,
    atk_mult_y: i32,
    atk_mult_x: i32,
    atk_base_x: i32,
    /// The two swipe sprites it makes (`CreateGengarSwipeSprites`): their own
    /// countdowns, the flicker and the anims. Index 0 is the top one.
    swipe: [Option<(u32, u32)>; 2],
    /// `gengarAttackLanded`, the flag that hands the fight on to Nidorino's
    /// recoil.
    attack_landed: bool,
    /// `SpriteCB_NidorinoRecoil`'s own state and its fields.
    rec: Option<RecoilState>,
    /// The dust sprites (`CreateNidorinoRecoilDustSprites` + `SpriteCB_RecoilDust`):
    /// each is (x16, y16, x, y, speed_x, speed_y, age, flicker).
    dust: Vec<DustSprite>,
    /// `SpriteCB_NidorinoCry`'s `sState`/`sStateTimer`/`sBounceTimer`.
    cb_state: u32,
    cb_timer: u32,
    cb_bounce: u32,
    /// `Scene3_CreateGengarSprite` has made the four back sprites.
    back: bool,
    /// `HideBg(BG_SCENE3_GENGAR)` has run (the state 10's sprites take over).
    layer_hidden: bool,
    /// The zoom's own scale accumulator (`0x100` = 1:1) and how many of its
    /// eight steps have been applied (`zoom_fresh` marks its own frame, whose
    /// command is the identity).
    zoom: i32,
    zooming: bool,
    zoom_steps: u32,
    zoom_fresh: bool,
    /// The shot's two normal fades: the white one over the BG palettes, then
    /// the black one over everything (which starts the forest from white).
    fade: PaletteFade,
    fade_from_white: bool,
    /// The sprite's callback is `SpriteCallbackDummy` (nothing animating).
    idle: bool,
    /// `SpriteCB_NidorinoCry`'s `PlayCry_ByMode(SPECIES_NIDORINO, 0x3F,
    /// CRY_MODE_DOUBLES)`, for the boot chain to play.
    pub cue: Option<BootCue>,
    done: bool,
}

impl Scene3 {
    fn new() -> Self {
        Self {
            state: 0,
            timer: 0,
            gengar_x: SCENE3_GENGAR_X_START,
            gengar_moves: 0,
            gengar_speed: SCENE3_GENGAR_X_FAST,
            bounce_state: 0,
            bounce_timer: 0,
            bounce_paused: false,
            bg_x: 0,
            bg_slow: false,
            nidorino_x: 0,
            nidorino_x16: 0,
            nidorino_speed: 0,
            nidorino_timer: 0,
            nidorino_entering: false,
            grass: None,
            // Case 0's `BlendPalettes(PALETTES_ALL & ~1, 16, RGB_WHITE)`.
            white: 16,
            win0: true,
            fight: false,
            handover: 0,
            fight_state: 0,
            anim: NIDORINO_NORMAL,
            y2: 0,
            x2: 0,
            nidorino_y: SCENE3_NIDORINO_Y,
            hop: None,
            attack: None,
            atk_running: false,
            atk_state: 0,
            atk_timer: 0,
            atk_sin: 64,
            atk_frame: GENGAR_FRAME_NORMAL,
            atk_mult_y: 0,
            atk_mult_x: 0,
            atk_base_x: 0,
            swipe: [None, None],
            attack_landed: false,
            rec: None,
            dust: Vec::new(),
            cb_state: 0,
            cb_timer: 0,
            cb_bounce: 0,
            back: false,
            layer_hidden: false,
            zoom: SCENE3_ZOOM_START,
            zooming: false,
            zoom_steps: 0,
            zoom_fresh: false,
            fade: PaletteFade::new(),
            fade_from_white: false,
            idle: true,
            cue: None,
            done: false,
        }
    }

    fn tick(&mut self) {
        match self.state {
            0 => {
                // The forest and the Gengar layer load behind the wipe.
                self.state = 1;
            }
            1 => {
                // `ResetBgPositions()` and the Gengar layer's own
                // `ChangeBgX/Y(…, BG_COORD_SET)`.
                self.bg_x = 0;
                self.state = 2;
            }
            2 => {
                // `IntroCB_Scene3_Entrance` case 2: `BlendPalettes(PALETTES_ALL
                // & ~1, 0, RGB_WHITE)` lands the picture whole and the two
                // tasks and Nidorino's sprite are created — and they all take
                // their first step on this very frame (`RunTasks` runs the
                // tasks before the intro's own callback, and the sprite's OAM
                // is rebuilt each frame).
                self.white = 0;
                self.nidorino_entering = true;
                self.nidorino_speed = SCENE3_NIDORINO_SPEED;
                self.state = 3;
                self.entrance_tick();
            }
            _ => {
                if self.fight {
                    self.fight_tick();
                } else {
                    self.entrance_tick();
                }
            }
        }
    }

    /// `IntroCB_Scene3_Fight`, in the ROM's own order: the shot's tasks, then
    /// the state's own body, then `AnimateSprites` (the sprite callbacks).
    fn fight_tick(&mut self) {
        self.idle_tasks();
        match self.fight_state {
            0 => {
                self.fight_state = 1;
                self.timer = 0;
            }
            1 => {
                self.timer += 1;
                if self.timer > SCENE3_FIGHT_CALM {
                    self.start_nidorino_cry();
                    self.fight_state = 2;
                }
            }
            2 => {
                // `Scene3_NidorinoAnimIsRunning` — and one measured quirk: the
                // ROM hands over on the cry's *own* last frame, not the frame
                // after the one `SpriteCB_NidorinoCry` writes
                // `SpriteCallbackDummy` on. The sprite's last frame is 1045
                // (the NORMAL art is drawn from there), the attack's own state 0
                // first applies on 1076, and the 31-frame state 3 below lands
                // exactly 31 frames after 1045 — one frame earlier than the
                // callback-order reading puts it. Measured off the ROM's layer
                // (its arc fits frame 2/xSub 0 on 1076 and 1077's step on the
                // next frame).
                if !self.nidorino_anim_running() || self.cry_ends_this_frame() {
                    self.timer = 0;
                    self.fight_state = 3;
                }
            }
            3 => {
                self.timer += 1;
                if self.timer > SCENE3_FIGHT_CALM {
                    // `Scene3_PauseGengarBounce` + `Scene3_StartGengarAttack`.
                    self.bounce_paused = true;
                    self.start_gengar_attack();
                    self.timer = 0;
                    self.fight_state = 4;
                }
            }
            4 => {
                if self.attack_landed {
                    self.start_nidorino_recoil();
                    self.fight_state = 5;
                }
            }
            5 => {
                if !self.nidorino_anim_running() {
                    // `Scene3_ResumeGengarBounce()`: the layer's own task picks
                    // up again, and the attack's is long gone — so the layer's
                    // Y is the bounce's once more. Measured: the ROM's next
                    // flip lands 30 frames after this one (1215) and the one
                    // after that on 1245, so the port restarts the counter (and
                    // the paused level — the layer has been sitting on the
                    // *normal* frame the attack left it on, 0x1F000) here.
                    self.bounce_paused = false;
                    self.bounce_state = 0;
                    self.bounce_timer = 0;
                    self.atk_running = false;
                    self.timer = 0;
                    self.fight_state = 6;
                }
            }
            6 => {
                self.timer += 1;
                if self.timer > 16 {
                    // Nidorino's first hop backwards, in preparation to attack.
                    self.start_nidorino_hop(8, 12, 5);
                    self.fight_state = 7;
                }
            }
            7 => {
                if !self.nidorino_anim_running() {
                    self.start_nidorino_hop(8, 12, 5);
                    self.fight_state = 8;
                }
            }
            8 => {
                if !self.nidorino_anim_running() {
                    self.timer = 0;
                    self.fight_state = 9;
                }
            }
            9 => {
                self.timer += 1;
                if self.timer > 20 {
                    self.start_nidorino_attack();
                    self.timer = 0;
                    self.fight_state = 10;
                }
            }
            10 => {
                // `Scene3_IsGengarMidBounce()`: the layer has to be on its own
                // "normal" frame (tState 0) when the four back sprites take
                // over, so nothing moves under the swap.
                if self.bounce_state == 0 {
                    self.bounce_paused = true;
                    self.back = true;
                    self.fight_state = 11;
                }
            }
            11 => {
                self.layer_hidden = true;
                self.timer = 0;
                self.fight_state = 12;
            }
            12 => {
                self.timer += 1;
                if self.timer == 48 {
                    // `BeginNormalPaletteFade((1 << 1) | (1 << 2), 2, 0, 16,
                    // RGB_WHITE)`: the forest and the layer's palette go white,
                    // two units every four frames — measured, its first step
                    // lands on 1302.
                    self.fade.begin(SCENE3_FADE_BG, 2, 0, 16);
                }
                if self.timer > 120 {
                    self.start_zoom();
                    self.timer = 0;
                    self.fight_state = 13;
                }
            }
            13 => {
                self.timer += 1;
                if self.timer > 8 {
                    // `CpuFill16(RGB_WHITE, &gPlttBufferUnfaded[BG_PLTT_ID(1)],
                    // 2 * PLTT_SIZE_4BPP)` first: the black fade then blends
                    // the forest from *white*, which is why it keeps its white
                    // a step longer than the sprites.
                    self.fade_from_white = true;
                    self.fade.begin(SCENE3_FADE_ALL, -2, 0, 16);
                    self.fight_state = 14;
                }
            }
            14 => {
                if !self.fade.active {
                    self.timer = 0;
                    self.fight_state = 15;
                }
            }
            15 => {
                self.timer += 1;
                if self.timer > 60 {
                    // `SetIntroCB(this, IntroCB_ExitToTitleScreen)`: the movie
                    // is over; the exit's own two frames follow.
                    self.timer = 0;
                    self.fight_state = 16;
                }
            }
            16 => {
                // `IntroCB_ExitToTitleScreen`: `FillPalette(RGB_BLACK, 0,
                // PLTT_SIZE)` on its first frame, then the hand-over
                // (`SetMainCallback2(CB2_InitTitleScreen)`) on the second —
                // measured, the ROM's own last movie frame is 1458.
                self.timer += 1;
                if self.timer >= 2 {
                    self.done = true;
                }
            }
            _ => {}
        }
        self.gengar_attack_tick();
        self.swipe_tick();
        self.hop_tick();
        self.recoil_tick();
        self.attack_tick();
        self.dust_tick();
        self.nidorino_callback();
        // `AnimateSprites` also carries the affine animation on: the zoom's
        // own frame applies the animation's first command (the identity), and
        // each frame after it adds one 32-unit step.
        if self.zooming && !self.zoom_fresh && self.zoom_steps < SCENE3_ZOOM_STEPS {
            self.zoom_steps += 1;
            self.zoom = SCENE3_ZOOM_START + SCENE3_ZOOM_STEP * self.zoom_steps as i32;
        }
        self.zoom_fresh = false;
        // …and `UpdatePaletteFade` runs last, after the sprites have been
        // drawn up: the fade's own clock turns once a frame.
        self.fade.update();
    }

    /// The shot's own moving parts that keep running through the fight:
    /// `Scene3_Task_GengarBounce`, the grass clump's `SpriteCB_Grass` and
    /// `Scene3_Task_BgScroll`.
    fn idle_tasks(&mut self) {
        if !self.bounce_paused {
            self.bounce_timer += 1;
            if self.bounce_timer >= 30 {
                self.bounce_timer = 0;
                self.bounce_state ^= 1;
            }
        }
        if let Some(g) = &mut self.grass {
            if !g.slow {
                g.x16 -= g.speed;
                if g.x16 >> 5 <= SCENE3_GRASS_SLOW_AT {
                    self.bg_slow = true;
                    g.slow = true;
                }
            } else {
                g.x16 -= 32;
                if g.x16 >> 5 <= -32 {
                    self.grass = None;
                }
            }
        }
        self.bg_x -= if self.bg_slow { SCENE3_BG_SLOW } else { SCENE3_BG_FAST };
    }

    /// `Scene3_StartGengarAttack`.
    fn start_gengar_attack(&mut self) {
        self.attack_landed = false;
        self.atk_running = true;
        self.atk_state = 0;
        self.atk_timer = 0;
        self.atk_sin = 64;
        self.atk_base_x = self.gengar_x;
    }

    /// `Scene3_Task_GengarAttack` + `Scene3_ApplyGengarAnim`.
    fn gengar_attack_tick(&mut self) {
        if !self.atk_running || self.atk_state == 5 {
            return;
        }
        match self.atk_state {
            0 => {
                self.atk_frame = GENGAR_FRAME_ARM_UP;
                self.atk_timer = 0;
                self.atk_mult_y = 6;
                self.atk_mult_x = 32;
                self.atk_state = 1;
            }
            1 => {
                self.atk_sin -= 2;
                self.atk_timer += 1;
                if self.atk_timer > 15 {
                    self.atk_timer = 0;
                    self.atk_state = 2;
                }
            }
            2 => {
                self.atk_timer += 1;
                // `if (++tTimer == 14) …gengarAttackLanded = TRUE;` — but the
                // flag reaches the fight one frame later than that puts the
                // recoil: measured, the ROM's crouch is drawn on 1108, i.e. on
                // the pause's 15th frame plus the fight's own next frame (the
                // attack task runs *after* the fight's callback), so the port
                // sets the flag on the 15th.
                if self.atk_timer == 15 {
                    self.attack_landed = true;
                }
                if self.atk_timer > 15 {
                    self.atk_timer = 0;
                    self.atk_state = 3;
                }
            }
            3 => {
                self.atk_sin += 8;
                self.atk_timer += 1;
                if self.atk_timer == 4 {
                    self.create_gengar_swipe_sprites();
                    self.atk_mult_y = 32;
                    self.atk_mult_x = 48;
                    self.atk_frame = GENGAR_FRAME_SWIPE;
                }
                if self.atk_timer > 7 {
                    self.atk_timer = 0;
                    self.atk_state = 4;
                }
            }
            4 => {
                self.atk_sin -= 8;
                self.atk_timer += 1;
                if self.atk_timer > 3 {
                    self.atk_frame = GENGAR_FRAME_NORMAL;
                    self.atk_sin = 64;
                    self.atk_timer = 0;
                    self.atk_state = 5;
                }
            }
            _ => {}
        }
    }

    /// The arc's own X/Y offsets (`Scene3_ApplyGengarAnim`): `xSub` and `ySub`
    /// in pixels, off the layer's base X and the frame's own Y.
    fn gengar_arc(&self) -> (i32, i32) {
        let table = firered_data::trig::sine_table();
        let x_sub = -((table[(self.atk_sin + 64) as usize] as i32 * self.atk_mult_x) >> 8);
        let y_sub = self.atk_mult_y
            - ((table[self.atk_sin as usize] as i32 * self.atk_mult_y) >> 8);
        (x_sub, y_sub)
    }

    /// `Scene3_CreateGengarSwipeSprites`: the two swipes at (132, 78) and
    /// (132, 118), the lower one on its own animation — and `SpriteCB_GengarSwipe`
    /// keeps flickering each of them until its anim runs out.
    fn create_gengar_swipe_sprites(&mut self) {
        self.swipe = [Some((0, 0)), Some((0, 1))];
    }

    /// `SpriteCB_GengarSwipe` + the two anims (`ANIMCMD_FRAME(0, 8)`,
    /// `ANIMCMD_FRAME(32, 4)`, `END` for the top one and the 64/72 tiles for
    /// the lower): both are made one frame before their first visible one and
    /// live twelve frames — measured off the ROM, which draws them on
    /// 1114/1116/1118/1120 with the first art frame and on 1122/1124 with the
    /// second, and not on 1112, 1113 or 1115 up (the sprites are made on 1112,
    /// the attack's own frame-3 switch).
    fn swipe_tick(&mut self) {
        for slot in self.swipe.iter_mut() {
            let Some((age, _)) = *slot else { continue };
            let age = age + 1;
            if age > 13 {
                *slot = None;
                continue;
            }
            let frame = if age <= 9 { 0 } else { 1 };
            *slot = Some((age, frame));
        }
    }

    /// `Scene3_StartNidorinoRecoil`.
    fn start_nidorino_recoil(&mut self) {
        self.anim = NIDORINO_CROUCH;
        self.y2 = 0;
        self.idle = false;
        // The cry's callback is retired with it (`SpriteCallbackDummy`), so its
        // own state machine must not touch the sprite again.
        self.cb_state = 3;
        self.rec = Some(RecoilState {
            state: 0,
            timer: 0,
            offset_x: 0,
            sin_idx: 0,
            land_timer: 0,
            slowdown_timer: 0,
            rand_seed: 0,
            speed_x: 40,
        });
    }

    /// `SpriteCB_NidorinoRecoil`.
    fn recoil_tick(&mut self) {
        let Some(mut r) = self.rec else { return };
        match r.state {
            0 => {
                r.timer += 1;
                if r.timer > SCENE3_RECOIL_CROUCH - 1 {
                    self.anim = NIDORINO_HOP;
                    r.state = 1;
                }
            }
            1 => {
                r.offset_x += r.speed_x;
                r.sin_idx += 8;
                r.land_timer += 1;
                if r.land_timer > SCENE3_RECOIL_JUMP - 1 {
                    // Nidorino hits the ground.
                    self.anim = NIDORINO_CROUCH;
                    r.timer = 0;
                    r.rand_seed = 0x4757;
                    r.speed_x = 28;
                    r.state = 2;
                } else {
                    r.slowdown_timer += 1;
                    if r.slowdown_timer > 0 {
                        r.slowdown_timer = 0;
                        r.speed_x -= 1;
                    }
                }
                let table = firered_data::trig::sine_table();
                self.y2 = -((table[r.sin_idx as usize] as i32 * 3) >> 5);
            }
            2 => {
                r.offset_x += r.speed_x;
                r.timer += 1;
                if r.timer > 6 {
                    let (x, y, seed) = (180 + (r.offset_x >> 4), SCENE3_NIDORINO_Y + self.y2, r.rand_seed);
                    self.create_recoil_dust(x, y, seed);
                    r.rand_seed = (r.rand_seed as i32).wrapping_mul(SCENE3_RAND_MULT) as i16;
                }
                if r.timer > 12 {
                    self.anim = NIDORINO_NORMAL;
                    r.state = 3;
                    r.timer = 0;
                }
            }
            _ => {
                // Scene 3 waits sixteen frames and hands the sprite over to
                // the return hop (`Scene3_StartNidorinoHop(sprite,
                // sNidorinoRecoilReturnTime, -sprite->x2, 4)`: sixteen frames
                // of air, back to x2 = 0 — which the ROM's own `(u16)` cast
                // lands on 3, the fixed-point remainder).
                r.timer += 1;
                if r.timer > 16 {
                    let target = -(r.offset_x >> 4);
                    self.rec = None;
                    self.start_nidorino_hop(16, target, 4);
                    return;
                }
            }
        }
        self.x2 = r.offset_x >> 4;
        self.rec = Some(r);
    }

    /// `CreateNidorinoRecoilDustSprites`: a pair at (x - 22, y + 24), the
    /// second one's speeds rolled from the seed the first one leaves — the
    /// seed is the ROM's own `s16`, so only the low half of each product
    /// survives (`seed *= RAND_MULT` on an `s16`).
    fn create_recoil_dust(&mut self, x: i32, y: i32, seed: i16) {
        let mut s = seed;
        for i in 0..2 {
            self.dust.push(DustSprite {
                x16: (x - 22) << 4,
                y16: (y + 24) << 4,
                x: x - 22,
                y: y + 24,
                speed_x: (s as i32 % 13) + 8,
                speed_y: s as i32 % 3,
                age: 0,
                invisible_timer: i,
                invisible: false,
            });
            s = ((s as i32).wrapping_mul(SCENE3_RAND_MULT)) as i16;
        }
    }

    /// The dust's anim frame (`sAnim_RecoilDust`'s 10/10/10/8).
    fn dust_frame(age: u32) -> usize {
        match age {
            0..=10 => 0,
            11..=20 => 1,
            21..=30 => 2,
            _ => 3,
        }
    }

    /// `SpriteCB_RecoilDust`: drifts left/up, flashes in and out on its own
    /// three-frame cycle and dies when its four-frame anim runs out.
    fn dust_tick(&mut self) {
        self.dust.retain_mut(|d| {
            d.x16 -= d.speed_x;
            d.y16 += d.speed_y;
            d.x = d.x16 >> 4;
            d.y = d.y16 >> 4;
            d.age += 1;
            d.invisible_timer += 1;
            if d.invisible_timer > 1 {
                d.invisible_timer = 0;
                d.invisible = !d.invisible;
            }
            // `sAnim_RecoilDust`: 10 + 10 + 10 + 8 frames, then `animEnded` —
            // which the sprite's callback only sees on the frame *after* the
            // last one, so a puff is drawn 39 times, not 38 (measured: the
            // ROM's oldest burst is still up on 1173 and gone on 1174).
            d.age <= 39
        });
    }

    /// `Scene3_StartNidorinoCry`.
    fn start_nidorino_cry(&mut self) {
        self.anim = NIDORINO_CROUCH;
        self.cb_state = 0;
        self.cb_timer = 0;
        self.y2 = 3;
        self.idle = false;
    }

    /// `Scene3_NidorinoAnimIsRunning`: the sprite's callback is still ours.
    fn nidorino_anim_running(&self) -> bool {
        !self.idle
    }

    /// The cry's callback is on the invocation that ends it (its state 2's
    /// 49th) — the frame `SpriteCB_NidorinoCry` writes `SpriteCallbackDummy`
    /// and `ANIM_NIDORINO_NORMAL` on. The fight's state 2 hands over on that
    /// frame (measured; see [`Scene3::fight_tick`]).
    fn cry_ends_this_frame(&self) -> bool {
        !self.idle && self.cb_state == 2 && self.cb_timer + 1 > SCENE3_CRY_BOUNCE
    }

    /// `SpriteCB_NidorinoCry`.
    fn nidorino_callback(&mut self) {
        if self.idle {
            return;
        }
        match self.cb_state {
            0 => {
                self.cb_timer += 1;
                if self.cb_timer > SCENE3_CRY_CROUCH - 1 {
                    self.anim = NIDORINO_CRY;
                    self.y2 = 0;
                    self.cb_state = 1;
                }
            }
            1 => {
                // `PlayCry_ByMode(SPECIES_NIDORINO, 0x3F, CRY_MODE_DOUBLES)`.
                self.cue = Some(BootCue::Cry {
                    species: "NIDORINO",
                    pan: 0x3f,
                    mode: firered_data::cries::CryMode::Doubles,
                });
                self.cb_timer = 0;
                // The bob's own counter comes out one short here — measured:
                // the ROM's `y2` first lifts on 997, not 998.
                self.cb_bounce = 1;
                self.cb_state = 2;
            }
            2 => {
                self.cb_bounce += 1;
                if self.cb_bounce > 1 {
                    self.cb_bounce = 0;
                    self.y2 = if self.y2 == 0 { 1 } else { 0 };
                }
                self.cb_timer += 1;
                if self.cb_timer > SCENE3_CRY_BOUNCE {
                    self.anim = NIDORINO_NORMAL;
                    self.y2 = 0;
                    self.idle = true;
                }
            }
            // The cry is over: its callback is `SpriteCallbackDummy`, and the
            // recoil (or anything after it) owns the sprite — a stale state 2
            // must not write over the new callback's animation (measured: the
            // crouch the recoil starts with is drawn on 1108, the ROM's own
            // frame, and not overwritten back to NORMAL).
            _ => {}
        }
    }

    /// `Scene3_StartNidorinoHop`: the sprite's own 16x fixed-point arc, its
    /// flight time and height shift, and the crouch it starts from.
    fn start_nidorino_hop(&mut self, time: i32, target_x: i32, height_shift: u32) {
        self.hop = Some(HopState {
            state: 0,
            air_time: time,
            offset_x: self.x2 << 4,
            speed_x: (target_x << 4) / time,
            sin_idx: 0,
            speed_y: 0x800 / time,
            timer: 0,
            height_shift,
        });
        self.anim = NIDORINO_CROUCH;
        self.idle = false;
    }

    /// `SpriteCB_NidorinoHop`.
    fn hop_tick(&mut self) {
        let Some(mut h) = self.hop else { return };
        match h.state {
            0 => {
                h.timer += 1;
                if h.timer > 4 {
                    self.anim = NIDORINO_HOP;
                    h.timer = 0;
                    h.state = 1;
                }
            }
            1 => {
                h.air_time -= 1;
                if h.air_time > 0 {
                    // Nidorino moving through the air.
                    h.offset_x += h.speed_x;
                    h.sin_idx += h.speed_y;
                    self.x2 = h.offset_x >> 4;
                    let table = firered_data::trig::sine_table();
                    self.y2 =
                        -((table[(h.sin_idx >> 4) as usize] as i32) >> h.height_shift);
                } else {
                    // Nidorino lands. The `(u16)` the ROM casts its offset
                    // through is what leaves the return hop three pixels short
                    // of x2 = 0 (measured: the sprite settles on 183).
                    self.x2 = ((h.offset_x as u16) as i32) >> 4;
                    self.y2 = 0;
                    self.anim = NIDORINO_CROUCH;
                    if h.height_shift == 5 {
                        // The short hops before the attack stay crouched.
                        self.idle = true;
                        self.hop = None;
                    } else {
                        h.timer = 0;
                        h.state = 2;
                    }
                }
            }
            _ => {
                h.timer += 1;
                if h.timer > 4 {
                    self.anim = NIDORINO_NORMAL;
                    self.idle = true;
                    self.hop = None;
                }
            }
        }
        if self.hop.is_some() {
            self.hop = Some(h);
        }
    }

    /// `Scene3_StartNidorinoAttack`.
    fn start_nidorino_attack(&mut self) {
        // `sprite->x += sprite->x2; sprite->x2 = 0`: the second hop's own
        // offset folds into the position the shake then rides (measured: the
        // sprite's centre is 204 the moment the attack starts).
        self.nidorino_x += self.x2;
        self.x2 = 0;
        self.attack = Some(AttackState {
            state: 0,
            timer: 0,
            shake_timer: 0,
            // `sNidorinoUnusedVar = 36; … sprite->sSpeed = 36`.
            speed: 36,
        });
        self.anim = NIDORINO_CROUCH;
        self.idle = false;
    }

    /// `SpriteCB_NidorinoAttack`: the shake, the wind-up, then the jump at
    /// Gengar (`sNidorinoJumpMult` 3 over `sNidorinoJumpDiv` 4, the speed
    /// easing off from 36 to 12, and the callback going `SpriteCallbackDummy`
    /// once the sine has run past its peak — the frame the sprite freezes on,
    /// measured: 1367, x2 -64, y2 -48).
    fn attack_tick(&mut self) {
        let Some(mut a) = self.attack else { return };
        match a.state {
            0 => {
                a.timer += 1;
                if a.timer & 1 != 0 {
                    // Nidorino shakes horizontally before attacking.
                    a.shake_timer += 1;
                    if a.shake_timer & 1 != 0 {
                        self.x2 += 1;
                    } else {
                        self.x2 -= 1;
                    }
                }
                if a.timer > 17 {
                    a.timer = 0;
                    a.state = 1;
                }
            }
            1 => {
                a.timer += 1;
                if a.timer >= 40 {
                    self.anim = NIDORINO_ATTACK;
                    a.timer = 0;
                    a.shake_timer = 0;
                    a.state = 2;
                }
            }
            _ => {
                // Nidorino jumps at Gengar.
                a.timer += a.speed;
                self.x2 = -(a.timer >> 4);
                let table = firered_data::trig::sine_table();
                self.y2 = -((table[(a.timer >> 4) as usize] as i32 * 3) >> 4);
                a.shake_timer += 1; // Does nothing
                if a.speed > 12 {
                    a.speed -= 1;
                }
                if (a.timer >> 4) > 63 {
                    self.idle = true;
                    self.attack = None;
                }
            }
        }
        if self.attack.is_some() {
            self.attack = Some(a);
        }
    }

    /// `Scene3_NidorinoZoom` + `Scene3_GengarZoom`: the two offsets fold into
    /// the Nidorino's position (`x += x2; y += y2`), both sprites' callbacks
    /// go idle, and the four back sprites each start their own
    /// `StartSpriteAffineAnim(…, AFFINEANIM_ZOOM)` with
    /// `sGengarZoomMatrixAnchors`; the port's own frame here is the
    /// animation's identity frame (measured: 1372 still fits the unscaled art,
    /// and the eight steps follow).
    fn start_zoom(&mut self) {
        self.nidorino_x += self.x2;
        self.nidorino_y += self.y2;
        self.x2 = 0;
        self.y2 = 0;
        self.idle = true;
        self.zooming = true;
        self.zoom = SCENE3_ZOOM_START;
        self.zoom_steps = 0;
        self.zoom_fresh = true;
    }

    /// `IntroCB_Scene3_Entrance` case 3, in the ROM's own order: `RunTasks`
    /// runs the shot's tasks, then the intro's callback (this state's body) and
    /// only then `AnimateSprites` — the two sprite callbacks.
    fn entrance_tick(&mut self) {
        // `Scene3_Task_GengarEnter`.
        if self.gengar_x < SCENE3_GENGAR_X_END {
            self.gengar_moves += 1;
            if self.gengar_moves >= 40 && self.gengar_speed > 16 {
                self.gengar_speed -= 16;
            }
            self.gengar_x = (self.gengar_x + self.gengar_speed).min(SCENE3_GENGAR_X_END);
            if self.gengar_x >= SCENE3_GENGAR_WIN0_OFF {
                self.win0 = false;
            }
        }
        // `AnimateSprites`: `SpriteCB_NidorinoEnter`. The callback below sees
        // the *previous* frame's state (the ROM's own callback runs before
        // `AnimateSprites`), so the shot hands over one frame after the walk-on
        // has really finished.
        let was_entering = self.nidorino_entering;
        self.nidorino_step();
        // `SpriteCB_Grass`: the step comes first and the `<= 52` check after
        // it, which is what slows the pan down on the ROM's own frame. The
        // clump the state's body makes below starts stepping next frame.
        // `Scene3_Task_BgScroll`. It runs with the shot's tasks — *before* the
        // sprite callbacks — but the clump's own check turns it slow on the
        // frame the ROM shows the pan already slowed (measured: the forest's
        // step drops from 4 px to 1 on 962, the clump's `<= 52` landing on the
        // same frame).
        self.idle_tasks();
        // The state's own body.
        self.timer += 1;
        if self.timer == 16 {
            self.grass = Some(GrassClump {
                x16: SCENE3_GRASS_AT << 5,
                speed: 160,
                slow: false,
            });
        }
        if !was_entering && self.gengar_x >= SCENE3_GENGAR_X_END {
            // Both the walk-on and the slid-in layer are done and
            // `SetIntroCB(this, IntroCB_Scene3_Fight)` is due — the ROM's own
            // callback lands a frame later again, so the port waits two.
            self.handover += 1;
            if self.handover >= 2 {
                self.fight = true;
            }
        }
    }

    /// `Scene3_SpriteCB_NidorinoEnter`.
    fn nidorino_step(&mut self) {
        if !self.nidorino_entering {
            return;
        }
        self.nidorino_timer += 1;
        if self.nidorino_timer >= 40 && self.nidorino_speed > 1 {
            self.nidorino_speed -= 1;
        }
        self.nidorino_x16 += self.nidorino_speed;
        self.nidorino_x = self.nidorino_x16 >> 4;
        if self.nidorino_x >= SCENE3_NIDORINO_X_END {
            self.nidorino_x = SCENE3_NIDORINO_X_END;
            self.nidorino_entering = false;
        }
    }

    fn draw(&self, fb: &mut FrameBuffer) {
        self.draw_inner(fb, false);
    }

    fn draw_inner(&self, fb: &mut FrameBuffer, skip_letterbox: bool) {
        if self.white >= 16 {
            fill_letterbox_and_band_opt(fb, Rgba::WHITE, skip_letterbox);
            return;
        }
        let (br, bg, bb) = art::backdrop_rgba();
        fill_letterbox_and_band_opt(fb, Rgba::new(br, bg, bb, 255), skip_letterbox);
        let level = self.fade.level_bg;
        let fade_from_white = self.fade_from_white;
        let fb_w = fb.width as usize;
        let x_end = (GBA_SCREEN_WIDTH as usize).min(fb_w);
        let y_start = (GF_BAND_TOP as usize).min(fb.height as usize);
        let y_end = (GF_BAND_BOTTOM as usize).min(fb.height as usize);
        art::S3_BG_RGBA.blit_band_with_pal_lut(
            &mut fb.data,
            fb_w,
            art::S3_BG_W,
            art::S3_BG_H,
            self.bg_x >> 8,
            0,
            y_start,
            y_end,
            0,
            x_end,
            true,
            true,
            false,
            |c_px| {
                let c = Rgba::new(c_px[0], c_px[1], c_px[2], 255);
                let out = if fade_from_white {
                    black_blend(Rgba::WHITE, level)
                } else {
                    white_blend(c, level)
                };
                u32::from_le_bytes([out.r, out.g, out.b, 255])
            },
        );
        // Everything below is an OBJ: the black fade takes them two steps
        // behind the forest's own.
        let obj_fade = self.fade.level_obj;
        // `SpriteCB_RecoilDust`: 16x16 puffs, flashing in and out on the ROM's
        // own three-frame cycle. OBJ priority 1 / subpriority 10 — behind the
        // Nidorino's sprite (subpriority 9) *and* behind BG0, so both cover it.
        for d in &self.dust {
            if d.invisible {
                continue;
            }
            blit_frame(
                fb,
                &art::S3_RECOIL_RGBA,
                art::S3_RECOIL_W,
                art::S3_RECOIL_W * 4,
                art::S3_RECOIL_W,
                art::S3_RECOIL_W,
                Scene3::dust_frame(d.age),
                d.x - art::S3_RECOIL_W as i32 / 2,
                d.y - art::S3_RECOIL_W as i32 / 2,
                16,
                GF_BAND_TOP,
                GF_BAND_BOTTOM,
            );
        }
        // The Nidorino sprite (OBJ priority 1 / subpriority 9), in front of the
        // forest and of the dust — and behind the four Gengar back sprites once
        // they are up (subpriority 8, so they take the OAM order ahead of it).
        if self.nidorino_x > -32 {
            // `CreateSprite(&sSpriteTemplate_Scene3_Nidorino, 0, 0, 9)` + the
            // entrance's own `sprite->x/y`: the sprite is set down by its
            // centre. From `Scene3_NidorinoZoom` on it is an affine-double
            // object: its own 64x64 box grows with the zoom, anchored on the
            // sprite's (0, 42).
            let (x2, y2) = if self.zooming {
                anchor_offset(self.zoom, art::S3_MON_W as i32, art::S3_MON_H as i32, 0, 42)
            } else {
                (self.x2, self.y2)
            };
            let (cx, cy) = (self.nidorino_x + x2, self.nidorino_y + y2);
            if self.zooming {
                if !blit_affine_packed_4bpp(
                    fb,
                    &art::S3_NIDORINO_RGBA,
                    cx,
                    cy,
                    self.zoom,
                    art::S3_MON_W as i32,
                    art::S3_MON_H as i32,
                    obj_fade,
                    None,
                    self.anim * art::S3_MON_H,
                ) {
                    blit_affine(
                        fb,
                        cx,
                        cy,
                        self.zoom,
                        art::S3_MON_W as i32,
                        art::S3_MON_H as i32,
                        obj_fade,
                        |u, v| nidorino_texel(self.anim, u, v),
                    );
                }
            } else {
                blit_frame(
                    fb,
                    &art::S3_NIDORINO_RGBA,
                    art::S3_MON_W,
                    art::S3_MON_H * art::S3_NIDORINO_FRAMES,
                    art::S3_MON_W,
                    art::S3_MON_H,
                    self.anim,
                    cx - art::S3_MON_W as i32 / 2,
                    cy - art::S3_MON_H as i32 / 2,
                    16,
                    GF_BAND_TOP,
                    GF_BAND_BOTTOM,
                );
            }
        }
        // `Scene3_CreateGengarSprite`: Gengar's back, four 64x64/32x64 pieces
        // cut from the fight sheet's own tile runs, drawn in their measured OAM
        // order (back to front) — they are OBJ priority 1 / subpriority 8, so
        // *behind* BG0: nothing of them shows until `HideBg` on the shot's
        // state 11. Like the Nidorino they go affine-double when the zoom
        // starts, each about its own `sGengarZoomMatrixAnchors` corner.
        if self.back {
            for &i in SCENE3_GENGAR_BACK_ORDER.iter() {
                let (tile, w, h, x, y, ax, ay) = SCENE3_GENGAR_BACK[i];
                let (x2, y2) = if self.zooming {
                    anchor_offset(self.zoom, w as i32, h as i32, ax, ay)
                } else {
                    (0, 0)
                };
                let m = if self.zooming { self.zoom } else { SCENE3_ZOOM_START };
                if !blit_affine_packed_4bpp(
                    fb,
                    &art::S3_GENGAR_BACK_RGBA,
                    x + x2,
                    y + y2,
                    m,
                    w as i32,
                    h as i32,
                    obj_fade,
                    Some(tile),
                    0,
                ) {
                    blit_affine(fb, x + x2, y + y2, m, w as i32, h as i32, obj_fade, |u, v| {
                        back_texel(tile, w, u, v)
                    });
                }
            }
        }
        // `SpriteCB_GengarSwipe`: the two swipes' sprites are made one frame
        // before their first visible one (measured — the flash pattern is
        // 1114/1116/1118/1120 with the first art frame and 1122/1124 with the
        // second) and vanish when their anims run out. They are OBJ priority 1,
        // like Nidorino's own sprite: *behind* BG0, so the Gengar layer covers
        // the lower half of the slash.
        for (i, slot) in self.swipe.iter().enumerate() {
            let Some((age, frame)) = *slot else { continue };
            if age < 3 || age % 2 == 0 {
                continue;
            }
            let (y, fh, sheet_frame) = if i == 0 {
                (78, 64, frame as usize)
            } else {
                // The lower sprite is a 32x16: the sheet's own rows 128 and 144.
                (118, 16, 8 + frame as usize)
            };
            blit_frame(
                fb,
                &art::S3_SWIPE_RGBA,
                art::S3_SWIPE_W,
                SCENE3_SWIPE_SHEET_H,
                art::S3_SWIPE_W,
                fh,
                sheet_frame,
                132 - art::S3_SWIPE_W as i32 / 2,
                y - fh as i32 / 2,
                16,
                GF_BAND_TOP,
                GF_BAND_BOTTOM,
            );
        }
        // BG0: the animated Gengar layer, in front of every OBJ priority-1
        // sprite — but `WIN0` hides it over the left half until it has slid far
        // enough in, and the shot's state 11 (`HideBg`) takes it off for good
        // once the four back sprites have taken over. While the attack's arc
        // runs, `Scene3_ApplyGengarAnim` owns its frame and both of its
        // coordinates; after it the layer keeps the last thing the attack's
        // task wrote (its own frame 0, the normal posture) until the bounce's
        // next flip.
        let (gengar_x, gengar_y) = if self.atk_running {
            let (x_sub, y_sub) = self.gengar_arc();
            (
                (self.atk_base_x - (x_sub << 8)) >> 8,
                (((self.atk_frame << 15) + SCENE3_GENGAR_Y_BASE - (y_sub << 8)) >> 8),
            )
        } else {
            (
                self.gengar_x >> 8,
                (self.bounce_state * SCENE3_GENGAR_Y_STEP + SCENE3_GENGAR_Y_BASE) >> 8,
            )
        };
        if !self.layer_hidden {
            let x_start = if self.win0 {
                (SCENE3_WIN0_H.max(0) as usize).min(x_end)
            } else {
                0
            };
            art::S3_GENGAR_RGBA.blit_band_with_pal_lut(
                &mut fb.data,
                fb_w,
                art::S3_BG_W,
                art::S3_GENGAR_H,
                gengar_x,
                gengar_y,
                y_start,
                y_end,
                x_start,
                x_end,
                true,
                true,
                false,
                |c_px| u32::from_le_bytes([c_px[0], c_px[1], c_px[2], 255]),
            );
        }
        // The grass clump (OBJ priority 0, in front of everything).
        if let Some(g) = &self.grass {
            blit_frame(
                fb,
                &art::S3_GRASS_RGBA,
                art::S3_MON_W,
                art::S3_GRASS_H * 2,
                art::S3_MON_W,
                art::S3_GRASS_H,
                0,
                (g.x16 >> 5) - art::S3_MON_W as i32 / 2,
                SCENE3_GRASS_Y - art::S3_GRASS_H as i32 / 2,
                16,
                GF_BAND_TOP,
                GF_BAND_BOTTOM,
            );
        }
    }
}

/// Which of the two boot screens owns the frame.
enum BootPhase {
    /// `AgbMain` 的初始化那几帧：屏幕上还是 `PLTT[0]` 的白（`BOOTUP_FRAMES`）。
    /// 开机那一路才有；RESTART 从 [`BootPhase::Copyright`] 直接开始。
    Bootup { t: u32 },
    Copyright { t: u32 },
    /// `CB2_WaitFadeBeforeSetUpIntro` → `CB2_SetUpIntro` → `IntroCB_Init`: the
    /// screen stays black while the scene's own graphics load.
    Setup { t: u32 },
    GameFreak(GameFreakScene),
    /// The first shot of the movie (`IntroCB_Scene1`).
    Scene1(Scene1),
    /// Its second (`IntroCB_Scene2`): the wide shot and the mon close-ups.
    Scene2(Scene2),
    /// Its third (`IntroCB_Scene3_Entrance` / `_Fight`): the fight scene, from
    /// the entrance to the fades that hand the screen to the title.
    Scene3(Scene3),
    /// `IntroCB_ExitToTitleScreen` (`src/intro.c:1923-1942`): state 0 fills the
    /// palette black on the button-skip frame; state 1 hands over on the next.
    ExitToTitle,
}

/// The boot chain (`CB2_InitCopyrightScreenAfterBootup` → …): the © notice,
/// then the GAME FREAK logo scene.
pub struct BootScreens {
    game: Option<Box<FireRedGame>>,
    phase: BootPhase,
    /// 交棒那一帧画的是**上一屏**的最后一帧：`SetMainCallback2` 只是换回调，
    /// 屏幕要下一帧才变。RESTART 交出来时上一帧正好是全黑的标题屏（淡黑早就走完
    /// 了），所以这一帧就是一片黑 —— 真机上 4345（标题屏）之后的 4346 才是版权页。
    inherited_frame: bool,
}

impl BootScreens {
    #[inline]
    fn game_ref(&self) -> &FireRedGame {
        self.game.as_deref().expect("boot game owned")
    }

    #[inline]
    fn game_mut(&mut self) -> &mut FireRedGame {
        self.game.as_deref_mut().expect("boot game owned")
    }

    /// The external output device drains accepted sound commands each frame.
    pub fn sound_bus_mut(&mut self) -> &mut crate::sfx::SfxBus { &mut self.game_mut().sfx }

    #[inline(never)]
    pub fn new_boxed(mut game: Box<FireRedGame>) -> Self {
        crate::game::init_keys();
        game.load_cold_help_save_globals_once();
        game.help.disable();
        game.help.set_context_dont_check_battle(0);
        Self { game: Some(game), phase: BootPhase::Bootup { t: 0 }, inherited_frame: false }
    }

    pub fn new(game: FireRedGame) -> Self {
        Self::new_boxed(Box::new(game))
    }

    /// `CB2_InitCopyrightScreenAfterTitleScreen()`（src/intro.c:1013-1016）：
    /// 标题屏的 `TITLESCREENSCENE_RESTART` 走到 case 4 之后，屏幕从这里重来 ——
    /// 就是 `SetUpCopyrightScreen()` 本身，**不做**开机那次的
    /// `ResetMenuAndMonGlobals` / `Save_ResetSaveCounters` / `LoadGameSave` /
    /// `Sav2_ClearSetDefault` / `SetPokemonCryStereo`（那些在
    /// `CB2_InitCopyrightScreenAfterBootup` 里，:1002-1010），也没有开机初始化
    /// 那 11 帧 —— 版权页自己的钟从第 1 帧起。
    #[inline(never)]
    pub fn after_title_boxed(mut game: Box<FireRedGame>) -> Self {
        game.help.disable();
        Self {
            game: Some(game),
            phase: BootPhase::Copyright { t: BOOTUP_FRAMES },
            inherited_frame: true,
        }
    }

    pub fn after_title(game: FireRedGame) -> Self {
        Self::after_title_boxed(Box::new(game))
    }

    /// Boxed boot frame step (zero stack unbox/rebox on handoff to TitleScreen).
    #[inline(never)]
    pub fn update_boxed(&mut self, input: &InputState) -> Option<Box<FireRedGame>> {
        crate::game::set_input_button_mode(self.game_ref().button_mode);
        let processed = crate::game::read_keys(input);
        self.game_mut().advance_vblank_rng();
        if self.game_mut().process_help_callback_with_play_time(&processed, false) { return None; }
        let mut result = self.update_boot_callback(&processed);
        if let Some(game) = &mut result { game.finish_outer_sound_frame_if_unconsumed(); }
        else if let Some(game) = &mut self.game { game.finish_outer_sound_frame_if_unconsumed(); }
        result
    }

    /// One frame of the boot chain. `Some(game)` once it is over and the title
    /// should take the field — the fight scene's own last beat
    /// (`IntroCB_ExitToTitleScreen`'s hand-over) is the frame the ROM's title
    /// screen is set up on.
    pub fn update(&mut self, input: &InputState) -> Option<FireRedGame> {
        self.update_boxed(input).map(|b| *b)
    }

    pub fn runtime_debug_snapshot_json(&self) -> String {
        let (phase, t) = match &self.phase {
            BootPhase::Bootup { t } => ("bootup", *t),
            BootPhase::Copyright { t } => ("copyright", *t),
            BootPhase::Setup { t } => ("setup", *t),
            BootPhase::GameFreak(_) => ("game_freak", 0),
            BootPhase::Scene1(_) => ("scene1", 0),
            BootPhase::Scene2(_) => ("scene2", 0),
            BootPhase::Scene3(_) => ("scene3", 0),
            BootPhase::ExitToTitle => ("exit_to_title", 0),
        };
        serde_json::json!({
            "scene": "boot",
            "phase": phase,
            "t": t,
            "inherited_frame": self.inherited_frame,
            "help": self.game_ref().help.debug_state(),
        })
        .to_string()
    }

    fn update_boot_callback(&mut self, input: &InputState) -> Option<Box<FireRedGame>> {
        self.inherited_frame = false;
        if let BootPhase::Bootup { t } = &mut self.phase {
            *t += 1;
            if *t >= BOOTUP_FRAMES {
                self.phase = BootPhase::Copyright { t: *t };
            }
            return None;
        }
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
        if matches!(self.phase, BootPhase::ExitToTitle) {
            return self.game.take();
        }
        // `MainCB2_Intro` / `Task_CallIntroCallback` (`src/intro.c:1106-1115`):
        // `JOY_NEW(A_BUTTON | START_BUTTON | SELECT_BUTTON)` jumps immediately
        // to `IntroCB_ExitToTitleScreen` (state 0 fills black; state 1 hands
        // over next frame). `B_BUTTON` does NOT skip the intro in BPRE v1.0.
        if input.is_just_pressed(dotzuki_renderer::input::GbButton::A)
            || input.is_just_pressed(dotzuki_renderer::input::GbButton::Start)
            || input.is_just_pressed(dotzuki_renderer::input::GbButton::Select)
        {
            self.phase = BootPhase::ExitToTitle;
            return None;
        }
        if let BootPhase::GameFreak(gf) = &mut self.phase {
            gf.tick();
            let cue = gf.cue.take();
            if gf.done {
                // `SetIntroCB(this, IntroCB_Scene1)`: the first shot of the
                // movie follows the logo scene.
                self.phase = BootPhase::Scene1(Scene1::new());
            }
            if let Some(cue) = cue {
                self.play_cue(cue);
            }
            return None;
        }
        if let BootPhase::Scene1(s1) = &mut self.phase {
            s1.tick();
            let cue = s1.cue.take();
            if s1.done {
                // `SetIntroCB(this, IntroCB_Scene2)`: the wide shot follows the
                // first one's wipe.
                self.phase = BootPhase::Scene2(Scene2::new());
            }
            if let Some(cue) = cue {
                self.play_cue(cue);
            }
            return None;
        }
        if let BootPhase::Scene2(s2) = &mut self.phase {
            s2.tick();
            if s2.done {
                // `SetIntroCB(this, IntroCB_Scene3_Entrance)`: the fight scene's
                // own entrance follows the wipe.
                self.phase = BootPhase::Scene3(Scene3::new());
            }
            return None;
        }
        let BootPhase::Scene3(s3) = &mut self.phase else {
            return None;
        };
        s3.tick();
        let cue = s3.cue.take();
        if s3.done {
            if let Some(cue) = cue {
                self.play_cue(cue);
            }
            return self.game.take();
        }
        if let Some(cue) = cue {
            self.play_cue(cue);
        }
        None
    }

    /// Hands one of the movie's own cues to the game's sound engine.
    fn play_cue(&mut self, cue: BootCue) {
        let game = self.game_mut();
        match cue {
            BootCue::Music(id) => {
                game.sfx.bgm(id);
            }
            BootCue::Se(id) => {
                game.sfx.play(id);
            }
            BootCue::Cry { species, pan, mode } => {
                game.sfx.cry(species, mode, pan);
            }
        }
    }

    pub fn gba_mode3_hw_fade(&self) -> Option<(u64, bool, u8)> {
        if self.inherited_frame {
            return Some((0, false, 16));
        }
        match &self.phase {
            BootPhase::Bootup { .. } => Some((0, true, 16)),
            BootPhase::Copyright { t } => {
                let ct = t.saturating_sub(BOOTUP_FRAMES);
                if ct <= COPYRIGHT_WHITE_FRAMES {
                    Some((0, true, 16))
                } else if ct >= HOLD_UNTIL - BOOTUP_FRAMES + FADE_FRAMES {
                    Some((0, false, 16))
                } else if ct <= COPYRIGHT_WHITE_FRAMES + COPYRIGHT_DESCENT_FRAMES {
                    let step = (ct - COPYRIGHT_WHITE_FRAMES + 1) / 2;
                    let evy = (16 - 2 * step) as u8;
                    (evy > 0).then_some((0xB000_0002, true, evy))
                } else if ct >= HOLD_UNTIL - BOOTUP_FRAMES {
                    let out = (ct - (HOLD_UNTIL - BOOTUP_FRAMES)).min(FADE_FRAMES) as u8;
                    (out > 0).then_some((0xB000_0002, false, out))
                } else {
                    None
                }
            }
            BootPhase::Setup { .. } | BootPhase::ExitToTitle => Some((0, false, 16)),
            BootPhase::GameFreak(gf) if gf.band <= 0 => Some((0, false, 16)),
            BootPhase::Scene1(s1) if s1.state < 2 => Some((0, false, 16)),
            BootPhase::Scene3(s3)
                if s3.fade_from_white && s3.fade.level_bg >= 16 && s3.fade.level_obj >= 16 =>
            {
                Some((0, false, 16))
            }
            _ => None,
        }
    }

    pub fn gba_intro_movie_view(&self) -> Option<crate::gba_ppu::GbaIntroMovieView<'_>> {
        boot_gba::gba_intro_movie_view(self)
    }

    pub(crate) fn build_gba_intro_movie_static_vram(&self, scratch_bytes: &mut [u8]) {
        boot_gba::build_gba_intro_movie_static_vram(self, scratch_bytes);
    }

    pub(crate) fn fill_gba_intro_movie_palettes(
        &self,
        bg_pltt: &mut [[u16; 16]; 16],
        obj_pltt: &mut [[u16; 16]; 16],
    ) {
        boot_gba::fill_gba_intro_movie_palettes(self, bg_pltt, obj_pltt);
    }

    pub(crate) fn fill_gba_intro_movie_oam(&self, oam: &mut [u16; 512]) {
        boot_gba::fill_gba_intro_movie_oam(self, oam);
    }

    pub fn try_draw_gba_mode3_bgr555(
        &self,
        fb_bytes: &mut [u8],
        force_full_clear: bool,
    ) -> Option<(u8, u8)> {
        boot_gba::try_draw_boot_bgr555(self, fb_bytes, force_full_clear)
    }

    pub fn draw_gba_mode3_hw_fade_base(&self, fb: &mut FrameBuffer) {
        if matches!(self.phase, BootPhase::Copyright { .. }) && !self.inherited_frame {
            draw_copyright(
                fb,
                BOOTUP_FRAMES + COPYRIGHT_WHITE_FRAMES + COPYRIGHT_DESCENT_FRAMES + 1,
            );
            return;
        }
        self.draw(fb);
    }

    pub fn mode3_underlay_key(&self) -> Option<u64> {
        if self.inherited_frame {
            return None;
        }
        match &self.phase {
            BootPhase::GameFreak(gf) if gf.band > 0 => {
                let top = ((GBA_SCREEN_HEIGHT as i32 / 2 - gf.band) - 2).clamp(0, 160) as u64;
                let bot = ((GBA_SCREEN_HEIGHT as i32 / 2 + gf.band) + 2).clamp(0, 160) as u64;
                Some(0xAA13_0000_0000_0000 | (top << 8) | bot)
            }
            BootPhase::Scene1(s1) if s1.state >= 2 => Some(0xAA13_0000_0000_2080),
            BootPhase::Scene2(_) | BootPhase::Scene3(_) => Some(0xAA13_0000_0000_2080),
            _ => None,
        }
    }

    pub fn try_draw_mode3_incremental(
        &self,
        fb: &mut FrameBuffer,
        prev_underlay_key: Option<u64>,
    ) -> Option<u64> {
        let ukey = self.mode3_underlay_key()?;
        let prev_k = prev_underlay_key?;
        if (prev_k >> 48) != 0xAA13 {
            return None;
        }
        // Letterbox bars outside the active band are already pure black in `fb` and `VRAM`.
        match &self.phase {
            BootPhase::GameFreak(gf) => gf.draw_inner(fb, true),
            BootPhase::Scene1(s1) => s1.draw_inner(fb, true),
            BootPhase::Scene2(s2) => s2.draw_inner(fb, true),
            BootPhase::Scene3(s3) => s3.draw_inner(fb, true),
            _ => self.draw(fb),
        }
        let prev_top = (prev_k >> 8) & 0xFF;
        let prev_bot = prev_k & 0xFF;
        let cur_top = ((ukey >> 8) & 0xFF).min(prev_top);
        let cur_bot = (ukey & 0xFF).max(prev_bot);
        Some((ukey & !0xFFFF) | (cur_top << 8) | cur_bot)
    }

    pub fn static_mode3_frame_key(&self) -> Option<u64> {
        if self.inherited_frame {
            return Some(0xB000_0003);
        }
        match &self.phase {
            BootPhase::Bootup { .. } => Some(0xB000_0001),
            BootPhase::Copyright { t } => {
                let ct = t.saturating_sub(BOOTUP_FRAMES);
                if ct <= COPYRIGHT_WHITE_FRAMES {
                    Some(0xB000_0001)
                } else if ct >= HOLD_UNTIL - BOOTUP_FRAMES + FADE_FRAMES {
                    Some(0xB000_0003)
                } else if ct <= COPYRIGHT_WHITE_FRAMES + COPYRIGHT_DESCENT_FRAMES {
                    let step = (ct - COPYRIGHT_WHITE_FRAMES + 1) / 2;
                    Some(0xB000_0100 | u64::from(step))
                } else if ct < HOLD_UNTIL - BOOTUP_FRAMES {
                    Some(0xB000_0002)
                } else {
                    let out = (ct - (HOLD_UNTIL - BOOTUP_FRAMES)).min(FADE_FRAMES);
                    Some(0xB000_0200 | u64::from(out))
                }
            }
            BootPhase::Setup { .. } | BootPhase::ExitToTitle => Some(0xB000_0003),
            BootPhase::GameFreak(gf) => {
                if gf.band <= 0 {
                    Some(0xB000_0003)
                } else if gf.sprites.is_empty() {
                    Some(
                        (0xB0u64 << 56)
                            | ((gf.band.clamp(0, 127) as u64) << 24)
                            | (u64::from(gf.text_shown) << 18)
                            | (u64::from(gf.logo_in_window) << 17)
                            | ((gf.bg2_alpha.clamp(0, 16) as u64) << 8)
                            | (gf.obj_alpha.clamp(0, 16) as u64),
                    )
                } else {
                    None
                }
            }
            BootPhase::Scene1(s1) if s1.state < 2 => Some(0xB000_0003),
            BootPhase::Scene1(s1) if s1.white >= 16 => Some(0xB000_2001),
            BootPhase::Scene1(s1) => Some(
                (0xB1u64 << 56)
                    | ((s1.white.clamp(0, 16) as u64) << 28)
                    | ((s1.bg_frame.clamp(0, 7) as u64) << 24)
                    | (((s1.grass_reg >> 8) as u32 as u64) & 0xFF_FFFF),
            ),
            BootPhase::Scene2(s2) => {
                let bx = ((s2.bg_x >> 8).rem_euclid(art::S2_BG_W as i32)) as u64;
                let by = ((s2.bg_y >> 8).rem_euclid(art::S2_BG_H as i32)) as u64;
                let l1 = if s2.close_up {
                    ((s2.gengar_y >> 8).rem_euclid(art::S2_BG_W as i32)) as u64
                } else {
                    ((s2.plants_x >> 8).rem_euclid(art::S2_BG_W as i32)) as u64
                };
                let l2 = if s2.close_up {
                    ((s2.nidorino_y >> 8).rem_euclid(art::S2_BG_W as i32)) as u64
                } else {
                    0
                };
                Some(
                    (0xB2u64 << 56)
                        | (u64::from(s2.close_up) << 55)
                        | ((s2.white.clamp(0, 16) as u64) << 50)
                        | ((s2.white_obj.clamp(0, 16) as u64) << 45)
                        | (by << 24)
                        | (bx << 16)
                        | (l1 << 8)
                        | l2,
                )
            }
            BootPhase::Scene3(s3) if s3.white >= 16 => Some(0xB000_2001),
            BootPhase::Scene3(s3)
                if s3.fade_from_white && s3.fade.level_bg >= 16 && s3.fade.level_obj >= 16 =>
            {
                Some(0xB000_0003)
            }
            BootPhase::Scene3(s3) => {
                let has_dust = s3.dust.iter().any(|d| !d.invisible);
                let has_swipe = s3
                    .swipe
                    .iter()
                    .any(|slot| slot.is_some_and(|(age, _)| age >= 3 && age % 2 != 0));
                if s3.grass.is_some() || has_dust || has_swipe {
                    return None;
                }
                let bx = ((s3.bg_x >> 8).rem_euclid(art::S3_BG_W as i32)) as u64;
                let (x2, y2) = if s3.zooming {
                    anchor_offset(s3.zoom, art::S3_MON_W as i32, art::S3_MON_H as i32, 0, 42)
                } else {
                    (s3.x2, s3.y2)
                };
                let ncx = ((s3.nidorino_x + x2).clamp(-64, 320) + 64) as u64;
                let ncy = ((s3.nidorino_y + y2).clamp(-64, 255) + 64) as u64;
                let flags = u64::from(s3.fade_from_white)
                    | (u64::from(s3.back) << 1)
                    | (u64::from(s3.layer_hidden) << 2)
                    | (u64::from(s3.win0) << 3)
                    | (u64::from(s3.zooming) << 4);
                let zoom_step = (((s3.zoom - SCENE3_ZOOM_START) / 32).clamp(0, 15)) as u64;
                let mut k = (0xB3u64 << 56)
                    | (flags << 51)
                    | ((s3.fade.level_bg.clamp(0, 16) as u64) << 46)
                    | ((s3.fade.level_obj.clamp(0, 16) as u64) << 41)
                    | (zoom_step << 37)
                    | ((s3.anim.min(7) as u64) << 34)
                    | (bx << 26)
                    | (ncx << 17)
                    | (ncy << 8);
                if !s3.layer_hidden {
                    let (gx, gy) = if s3.atk_running {
                        let (x_sub, y_sub) = s3.gengar_arc();
                        (
                            (s3.atk_base_x - (x_sub << 8)) >> 8,
                            ((s3.atk_frame << 15) + SCENE3_GENGAR_Y_BASE - (y_sub << 8)) >> 8,
                        )
                    } else {
                        (
                            s3.gengar_x >> 8,
                            (s3.bounce_state * SCENE3_GENGAR_Y_STEP + SCENE3_GENGAR_Y_BASE) >> 8,
                        )
                    };
                    let gkey = (((gx.rem_euclid(art::S3_BG_W as i32) as u64) << 9)
                        | (gy.rem_euclid(art::S3_GENGAR_H as i32) as u64))
                        .wrapping_mul(0x9E37_79B9_7F4A_7C15);
                    k ^= gkey & 0x00FF_FFFF_FFFF_FFFF;
                }
                Some(k)
            }
            _ => None,
        }
    }

    pub fn draw(&self, fb: &mut FrameBuffer) {
        if self.inherited_frame {
            // 交棒那一帧：屏幕还是上一屏的（标题屏淡黑之后的黑）。
            fill(fb, Rgba::BLACK);
            return;
        }
        match &self.phase {
            BootPhase::Bootup { .. } => fill(fb, Rgba::WHITE),
            BootPhase::Copyright { t } => draw_copyright(fb, *t),
            BootPhase::Setup { .. } => fill(fb, Rgba::BLACK),
            BootPhase::GameFreak(gf) => gf.draw(fb),
            BootPhase::Scene1(s1) => s1.draw(fb),
            BootPhase::Scene2(s2) => s2.draw(fb),
            BootPhase::Scene3(s3) => s3.draw(fb),
            BootPhase::ExitToTitle => fill(fb, Rgba::BLACK),
        }
    }
}

/// The © notice with the ROM's fade (`SetUpCopyrightScreen`).
///
/// `t` 是**开机那一路的帧号**（`BootScreens::new` 的第 1 帧是 1）：版权页自己的钟
/// 从 `BOOTUP_FRAMES` 之后算，RESTART 那一路（`BootScreens::after_title`）就是
/// 从版权页自己的第 1 帧起的。
fn draw_copyright(fb: &mut FrameBuffer, t: u32) {
    // 版权页自己的钟。
    let ct = t.saturating_sub(BOOTUP_FRAMES);
    if ct <= COPYRIGHT_WHITE_FRAMES {
        fill(fb, Rgba::WHITE);
        return;
    }
    if ct >= HOLD_UNTIL - BOOTUP_FRAMES + FADE_FRAMES {
        fill(fb, Rgba::BLACK);
        return;
    }
    let fb_w = fb.width as usize;
    let fb_h = fb.height as usize;
    let y_end = (GBA_SCREEN_HEIGHT as usize).min(fb_h);
    let x_end = (GBA_SCREEN_WIDTH as usize).min(fb_w);
    let (fade_target, fade_coeff): (crate::fade::FadeColor, u8) =
        if ct <= COPYRIGHT_WHITE_FRAMES + COPYRIGHT_DESCENT_FRAMES {
            let step = (ct - COPYRIGHT_WHITE_FRAMES + 1) / 2;
            (crate::fade::FadeColor::White, (16 - 2 * step) as u8)
        } else if ct >= HOLD_UNTIL - BOOTUP_FRAMES {
            let out = (ct - (HOLD_UNTIL - BOOTUP_FRAMES)).min(FADE_FRAMES) as u8;
            (crate::fade::FadeColor::Black, out)
        } else {
            (crate::fade::FadeColor::Black, 0)
        };
    art::COPYRIGHT_RGBA.blit_band_with_pal_lut(
        &mut fb.data,
        fb_w,
        GBA_SCREEN_WIDTH as usize,
        GBA_SCREEN_HEIGHT as usize,
        0,
        0,
        0,
        y_end,
        0,
        x_end,
        false,
        false,
        false,
        |p| {
            let base = if p[3] == 0 {
                Rgba::BLACK
            } else {
                Rgba::new(p[0], p[1], p[2], 255)
            };
            let c = if fade_coeff == 0 {
                base
            } else {
                crate::fade::blend_rgb(base, fade_target, fade_coeff)
            };
            u32::from_le_bytes([c.r, c.g, c.b, 255])
        },
    );
}

/// The windowed run's root loop: the boot chain owns the screen until it is
/// over, then hands the game to the title (`CB2_InitCopyrightScreenAfterBootup`
/// → … → `CB2_InitTitleScreen`, src/intro.c:1000-1016).
pub enum Root {
    Boot(Box<BootScreens>),
    Title(Box<crate::title::TitleScreen>),
}

impl Root {
    pub fn pointer(&mut self, phase: u32, id: u64, x: f32, y: f32) {
        if let Self::Title(t) = self {
            match phase {
                0 => t.pointer_down(id, x, y),
                1 => t.pointer_move(id, x, y),
                2 => { t.pointer_up(id, x, y); }
                _ => t.pointer_cancel(),
            }
        }
    }

    #[inline(never)]
    pub fn new_boxed(game: Box<FireRedGame>) -> Self {
        Self::Boot(Box::new(BootScreens::new_boxed(game)))
    }

    #[inline(never)]
    pub fn new(game: FireRedGame) -> Self {
        Self::new_boxed(Box::new(game))
    }

    #[inline(never)]
    pub fn from_title_boxed(game: Box<FireRedGame>) -> Self {
        Self::Title(Box::new(crate::title::TitleScreen::from_boxed(game)))
    }

    #[inline(never)]
    pub fn from_title(game: FireRedGame) -> Self {
        Self::from_title_boxed(Box::new(game))
    }

    /// Soft-resets the active Kanto session directly to the Title Screen with
    /// fresh cold save globals (`load_cold_help_save_globals_once`) and stops
    /// active audio while retaining the attached output backend and save slot.
    #[inline(never)]
    pub fn reset_to_title(&mut self) {
        let game = match self {
            Self::Title(t) => {
                t.request_soft_reset();
                t.take_soft_reset_boxed()
            }
            Self::Boot(b) => {
                b.game_mut().request_soft_reset();
                b.game_mut().take_soft_reset_boxed()
            }
        };
        if let Some(game) = game {
            crate::game::init_keys();
            *self = Self::from_title_boxed(game);
        }
    }

    pub fn sound_bus_mut(&mut self) -> &mut crate::sfx::SfxBus {
        match self {
            Self::Boot(b) => b.sound_bus_mut(),
            Self::Title(t) => t.sound_bus_mut(),
        }
    }

    pub fn gba_field_map(&self) -> Option<&firered_data::GameMap> {
        match self {
            Self::Boot(_) => None,
            Self::Title(t) => t.gba_field_map(),
        }
    }

    pub fn gba_field_view(&self) -> Option<crate::gba_ppu::GbaFieldView<'_>> {
        match self {
            Self::Boot(_) => None,
            Self::Title(t) => t.gba_field_view(),
        }
    }

    pub fn gba_battle_view(&self) -> Option<crate::gba_ppu::GbaBattleView<'_>> {
        match self {
            Self::Boot(_) => None,
            Self::Title(t) => t.gba_battle_view(),
        }
    }

    pub fn gba_title_view(&self) -> Option<crate::gba_ppu::GbaTitleView<'_>> {
        match self {
            Self::Boot(_) => None,
            Self::Title(t) => t.gba_title_view(),
        }
    }

    pub fn gba_intro_movie_view(&self) -> Option<crate::gba_ppu::GbaIntroMovieView<'_>> {
        match self {
            Self::Boot(b) => b.gba_intro_movie_view(),
            Self::Title(_) => None,
        }
    }

    pub fn current_field_map(&self) -> Option<&firered_data::GameMap> {
        match self {
            Self::Boot(_) => None,
            Self::Title(t) => Some(t.current_field_map()),
        }
    }

    pub fn gba_mode3_hw_fade(&self) -> Option<(u64, bool, u8)> {
        match self {
            Self::Boot(b) => b.gba_mode3_hw_fade(),
            Self::Title(t) => t.gba_mode3_hw_fade(),
        }
    }

    pub fn gba_mode3_hw_fade_underlay_key(&self) -> Option<u64> {
        match self {
            Self::Boot(_) => None,
            Self::Title(t) => t.gba_mode3_hw_fade_underlay_key(),
        }
    }

    pub fn draw_gba_mode3_hw_fade_base(&mut self, fb: &mut FrameBuffer) {
        match self {
            Self::Boot(b) => b.draw_gba_mode3_hw_fade_base(fb),
            Self::Title(t) => t.draw_gba_mode3_hw_fade_base(fb),
        }
    }

    pub fn static_mode3_frame_key(&self) -> Option<u64> {
        match self {
            Self::Boot(b) => b.static_mode3_frame_key(),
            Self::Title(t) => t.static_mode3_frame_key(),
        }
    }

    pub fn mode3_underlay_key(&self) -> Option<u64> {
        match self {
            Self::Boot(b) => b.mode3_underlay_key(),
            Self::Title(t) => t.mode3_underlay_key(),
        }
    }

    pub fn try_draw_mode3_incremental(
        &mut self,
        fb: &mut FrameBuffer,
        prev_underlay_key: Option<u64>,
    ) -> Option<u64> {
        match self {
            Self::Boot(b) => b.try_draw_mode3_incremental(fb, prev_underlay_key),
            Self::Title(t) => t.try_draw_mode3_incremental(fb, prev_underlay_key),
        }
    }

    pub fn try_draw_gba_mode3_bgr555(
        &self,
        fb_bytes: &mut [u8],
        force_full_clear: bool,
    ) -> Option<(u8, u8)> {
        match self {
            Self::Boot(b) => b.try_draw_gba_mode3_bgr555(fb_bytes, force_full_clear),
            Self::Title(_) => None,
        }
    }

    pub fn gba_runtime_status(&self) -> crate::gba_ppu::GbaRuntimeStatus<'_> {
        match self {
            Self::Boot(_) => crate::gba_ppu::GbaRuntimeStatus {
                phase: "boot",
                map_name: "",
                player_x: 0,
                player_y: 0,
                party_len: 0,
                trainer_id: 0,
                in_battle: false,
                menu_open: false,
                dialogue_open: false,
            },
            Self::Title(t) => t.gba_runtime_status(),
        }
    }

    pub fn click_to_move(&mut self, x: f32, y: f32) -> bool {
        match self {
            Self::Title(t) => t.click_to_move(x, y),
            Self::Boot(_) => false,
        }
    }

    pub fn cancel_navigation(&mut self) {
        if let Self::Title(t) = self {
            t.cancel_navigation();
        }
    }

    pub fn touch_ui_snapshot(&mut self) -> serde_json::Value {
        match self {
            Self::Title(t) => t.touch_ui_snapshot(),
            Self::Boot(_) => serde_json::Value::Null,
        }
    }

    pub fn touch_ui_action(&mut self, revision: u32, action: &str) -> bool {
        match self {
            Self::Title(t) => t.touch_ui_action(revision, action),
            Self::Boot(_) => false,
        }
    }

    pub fn studio_script_debug(&mut self, request: &serde_json::Value) -> Result<serde_json::Value, String> {
        match self {
            Self::Title(title) => title.studio_script_debug(request),
            Self::Boot(_) => Err("Game is booting; retry shortly".into()),
        }
    }

    pub fn runtime_debug_snapshot_json(&self) -> String {
        match self {
            Self::Title(title) => title.runtime_debug_snapshot_json(),
            Self::Boot(boot) => boot.runtime_debug_snapshot_json(),
        }
    }

    /// Construction is a cold operation, separate from every outer frame.
    #[inline(never)]
    pub fn for_map(map: &str, from_title: bool) -> Result<Self, String> {
        let game = FireRedGame::new_boxed(map)?;
        Ok(if from_title { Self::from_title_boxed(game) } else { Self::new_boxed(game) })
    }

    /// Exactly one existing Boot/Title callback. A handoff never ticks the
    /// newly installed screen in the same frame.
    #[inline(never)]
    pub fn tick(&mut self, input: &InputState) {
        if matches!(self, Self::Boot(_)) {
            self.tick_boot(input);
            return;
        }
        if let Self::Title(t) = self {
            t.update(input);
        }
        // These callees may move a complete Game. Their temporary values do
        // not exist on the stack while t.update executes the real field.
        if !self.finish_soft_reset() {
            self.finish_title_restart();
        }
    }

    #[inline(never)]
    fn tick_boot(&mut self, input: &InputState) {
        if let Self::Boot(b) = self {
            if let Some(game) = b.update_boxed(input) {
                *self = Self::from_title_boxed(game);
            }
        }
    }

    #[inline(never)]
    fn finish_soft_reset(&mut self) -> bool {
        if let Self::Title(t) = self {
            if let Some(game) = t.take_soft_reset_boxed() {
                *self = Self::new_boxed(game);
                return true;
            }
        }
        false
    }

    #[inline(never)]
    fn finish_title_restart(&mut self) {
        if let Self::Title(t) = self {
            if let Some(game) = t.take_boot_restart_boxed() {
                // after_title retains the inherited (black) handoff frame;
                // the next update begins the copyright callback.
                *self = Self::Boot(Box::new(BootScreens::after_title_boxed(game)));
            }
        }
    }

    pub fn draw_frame(&mut self, fb: &mut FrameBuffer) {
        match self {
            Self::Boot(b) => b.draw(fb),
            Self::Title(t) => t.draw(fb),
        }
    }
}

#[cfg(all(feature = "desktop", not(target_arch = "wasm32")))]
impl dotzuki_renderer::window::GameLoop for Root {
    type Fb = FrameBuffer;

    fn update(&mut self, input: &InputState) {
        self.tick(input);
    }

    fn draw(&mut self, fb: &mut FrameBuffer) {
        self.draw_frame(fb);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_keeps_persistent_game_screens_off_the_call_stack() {
        assert!(std::mem::size_of::<Root>() <= 3 * std::mem::size_of::<usize>());
        assert!(std::mem::size_of::<BootScreens>() > std::mem::size_of::<Root>());
        assert!(std::mem::size_of::<crate::title::TitleScreen>() > std::mem::size_of::<Root>());
    }


    /// The first shot's own beats, frame by frame — the numbers are measured
    /// off the ROM (`tools/mgba` captures of the boot chain, M830/M831): three
    /// black frames while the tile copies run, the white lead-in on 708, its
    /// four-unit steps every other frame from 712, the grass' six-frame cycle
    /// whose first change lands on 716, and the shot's own clock (745 the
    /// zoom and the scroll, 755 the white wipe into the second one).
    #[test]
    fn the_first_shot_runs_the_rom_beats() {
        let mut s = Scene1::new();
        // The scene is created on frame 705 and its first tick is 706, so the
        // offset here is `absolute - 705`.
        let mut cue_at = None;
        let mut white = Vec::new();
        let mut grass = Vec::new();
        let mut exiting_at = None;
        let mut done_at = None;
        for i in 0..=50 {
            white.push(s.white);
            grass.push(s.grass_frame);
            if s.exiting && exiting_at.is_none() {
                exiting_at = Some(i);
            }
            if s.done && done_at.is_none() {
                done_at = Some(i);
            }
            if s.cue.is_some() && cue_at.is_none() {
                cue_at = Some(i);
                s.cue = None;
            }
            s.tick();
        }
        let want_white = [
            (0, 0),
            (3, 16),
            (4, 16),
            (6, 16),
            (7, 12),
            (8, 12),
            (9, 8),
            (10, 8),
            (11, 4),
            (12, 4),
            (13, 0),
            (39, 0),
            (40, 0),
        ];
        for (i, w) in want_white {
            assert_eq!(white[i], w, "white on frame {}", 705 + i);
        }
        assert_eq!(white[50], 16, "the wipe is up on 755");
        let want_grass = [
            (0, 0),
            (10, 0),
            (11, 1),
            (16, 1),
            (17, 2),
            (22, 2),
            (23, 0),
            (28, 0),
            (29, 1),
            (34, 1),
            (35, 2),
        ];
        for (i, g) in want_grass {
            assert_eq!(grass[i], g, "grass on frame {}", 705 + i);
        }
        assert_eq!(exiting_at, Some(40), "the zoom starts on 745");
        assert_eq!(done_at, Some(50), "the wipe hands over on 755");
        // `m4aSongNumStart(MUS_INTRO_FIGHT)` lands the frame the lead-in
        // clears — 718, i.e. the offset 13.
        assert_eq!(cue_at, Some(13), "the movie's own tune starts on 718");
    }

    /// The second shot's beats (`IntroCB_Scene2`), frame by frame: the wipe
    /// holds through 759, the lead-in steps out on 760/762/764/766, the forest
    /// starts panning on 758 and the forest/mon cut lands on 832 (with the
    /// wipe onto the fight scene on 896). Measured off the ROM (M832).
    #[test]
    fn the_second_shot_runs_the_rom_beats() {
        let mut s = Scene2::new();
        // The scene is created on frame 755 (`IntroCB_Scene2` already entered)
        // and its first tick is 756, so the offset here is `absolute - 755`.
        let mut white = Vec::new();
        let mut bg_x = Vec::new();
        let mut close_up = Vec::new();
        let mut done_at = None;
        for i in 0..=141 {
            white.push(s.white);
            bg_x.push(s.bg_x);
            close_up.push(s.close_up);
            if s.done && done_at.is_none() {
                done_at = Some(i);
            }
            s.tick();
        }
        for (i, w) in [(0, 16), (1, 16), (4, 16), (5, 12), (6, 12), (7, 8), (9, 4), (11, 0), (139, 0), (140, 16)] {
            assert_eq!(white[i], w, "white on frame {}", 755 + i);
        }
        assert_eq!(white[140], 16, "the wipe onto the fight scene is up on 895");
        assert_eq!(bg_x[2], 0, "the forest stands still until 757");
        assert_eq!(bg_x[3], -0x0E0, "…and starts panning on 758");
        assert_eq!(bg_x[76], -0x0E0 * 74, "one 0xE0 step a frame up to the cut");
        assert_eq!(bg_x[80], -0x0E0 * 74, "…and the pan task dies with it");
        assert!(!close_up[76], "the wide shot still runs on 831");
        assert!(close_up[77], "the close-up takes over on 832");
        assert_eq!(done_at, Some(140), "the fight scene's wipe lands on 895");
    }

    /// The fight scene's entrance (`IntroCB_Scene3_Entrance`), frame by frame —
    /// measured off the ROM (M833): the wipe the second shot handed over on
    /// holds through 897, the picture lands whole on 898 with the forest
    /// already a step in (0xE0/4 px) and Nidorino walking, the Gengar layer
    /// slides in from 0x1800 at 0x400 a frame (its `WIN0` left-half mask going
    /// off at 0x8000), the grass clump arrives on the sixteenth frame, and both
    /// the walk-on and the slide are done at 930.
    #[test]
    fn the_fight_scenes_entrance_runs_the_rom_beats() {
        let mut s = Scene3::new();
        // Created on 895 (`IntroCB_Scene3_Entrance`'s state 0), so the offset is
        // `absolute - 895`.
        let mut white = Vec::new();
        let mut gengar_x = Vec::new();
        let mut bg_x = Vec::new();
        let mut win0 = Vec::new();
        let mut fight_at = None;
        let mut grass_at = None;
        let mut cry_at = None;
        for i in 0..=300 {
            white.push(s.white);
            gengar_x.push(s.gengar_x);
            bg_x.push(s.bg_x);
            win0.push(s.win0);
            if s.fight && fight_at.is_none() {
                fight_at = Some(i);
            }
            if s.grass.is_some() && grass_at.is_none() {
                grass_at = Some(i);
            }
            if s.cue.is_some() && cry_at.is_none() {
                cry_at = Some(i);
                s.cue = None;
            }
            s.tick();
        }
        assert_eq!(&white[0..=2], &[16, 16, 16], "the wipe holds through 897");
        assert_eq!(white[3], 0, "the picture lands whole on 898");
        assert_eq!(gengar_x[3], 0x1800 + 0x400, "the Gengar layer is a step in");
        assert_eq!(bg_x[3], -0x400, "…and so is the forest");
        assert!(win0[3], "WIN0 still hides its left half");
        assert_eq!(s.nidorino_x, SCENE3_NIDORINO_X_END, "Nidorino has arrived");
        assert_eq!(grass_at, Some(18), "the grass clump is made on 913");
        assert_eq!(s.nidorino_x, SCENE3_NIDORINO_X_END, "…and it stays put");
        // The walk-on and the slide are both done on 954; `SetIntroCB` and the
        // fight's own state 0 land on the two frames after (`handover`).
        assert_eq!(fight_at, Some(60), "the fight takes over on 955");
        // `PlayCry_ByMode(SPECIES_NIDORINO, 0x3F, CRY_MODE_DOUBLES)`: the
        // crouch switches to the cry art on 995 and the call itself is the
        // callback's *next* state, 996 (the offset 101).
        assert_eq!(cry_at, Some(101), "the cry rings out on 996");
        // The layer is off the left half's mask once it passes 0x8000.
        let off = ((SCENE3_GENGAR_WIN0_OFF - SCENE3_GENGAR_X_START) / SCENE3_GENGAR_X_FAST) as usize;
        assert!(win0[3 + off - 2], "WIN0 still masks just short of 0x8000");
        assert!(!win0[3 + off - 1], "…and goes off on it");
    }

    /// The fight's own tail (`IntroCB_Scene3_Fight`'s states 6-16), on the
    /// ROM's clock — measured off the ROM frame by frame (M836): the two short
    /// hops back, the attack's shake and jump, the four Gengar back sprites
    /// taking the layer's place, the zoom, and the two fades that hand the
    /// screen over. Every frame from 1158 to 1464 is pixel-exact against the
    /// ROM's own captures.
    #[test]
    fn the_fights_tail_runs_the_rom_beats() {
        let mut s = Scene3::new();
        // The scene is created on the frame the second shot hands over (895)
        // and its first tick is 896, so the state a tick leaves is the frame
        // `896 + i` — and that state is what the frame draws.
        let mut hop_starts = Vec::new();
        let mut was_hopping = false;
        let mut back_at = None;
        let mut hidden_at = None;
        let mut zoom_at = None;
        let mut zoom_second = None;
        let mut zoom_last = None;
        let mut white_step_at = None;
        let mut black_at = None;
        let mut black_bg = Vec::new();
        let mut black_obj = Vec::new();
        let mut done_at = None;
        for i in 0..=600 {
            let frame = 896 + i;
            s.tick();
            if s.hop.is_some() && !was_hopping {
                hop_starts.push(frame);
            }
            was_hopping = s.hop.is_some();
            if s.back && back_at.is_none() {
                back_at = Some(frame);
            }
            if s.layer_hidden && hidden_at.is_none() {
                hidden_at = Some(frame);
            }
            if s.zooming {
                if zoom_at.is_none() {
                    zoom_at = Some((frame, s.zoom));
                } else if frame == zoom_at.unwrap().0 + 1 {
                    zoom_second = Some(s.zoom);
                }
                zoom_last = Some(s.zoom);
            }
            if s.fade.level_bg == 2 && white_step_at.is_none() {
                white_step_at = Some(frame);
            }
            if s.fade_from_white {
                if black_at.is_none() {
                    black_at = Some(frame);
                }
                black_bg.push((frame, s.fade.level_bg));
                black_obj.push((frame, s.fade.level_obj));
            }
            if s.done && done_at.is_none() {
                done_at = Some(frame);
            }
        }
        // The recoil's return hop starts on 1158 (five crouched frames before
        // its leap on 1163), then Nidorino's two short hops before the attack.
        assert_eq!(
            hop_starts,
            vec![1158, 1202, 1215],
            "the recoil's return hop and the fight's two short ones"
        );
        // The attack lands 21 frames after the second hop is over (1249); the
        // fight's state 10 makes the back sprites at 1250 and `HideBg` takes
        // the layer off on 1251.
        assert!(s.attack.is_none(), "the jump has run its course");
        assert_eq!(back_at, Some(1250), "the four back sprites are made on 1250");
        assert_eq!(hidden_at, Some(1251), "…and the layer goes on 1251");
        // The white fade: `BeginNormalPaletteFade((1 << 1) | (1 << 2), 2, …)`
        // 48 frames into state 12, its first visible step four frames later.
        assert_eq!(white_step_at, Some(1302), "the forest's white starts on 1302");
        // The zoom's own frame is the affine animation's identity (1372), then
        // one 32-unit step a frame to 2x.
        assert_eq!(zoom_at, Some((1372, SCENE3_ZOOM_START)), "the zoom starts on 1372");
        assert_eq!(zoom_second, Some(SCENE3_ZOOM_START + SCENE3_ZOOM_STEP), "one step a frame");
        assert_eq!(zoom_last, Some(SCENE3_ZOOM_START + 8 * SCENE3_ZOOM_STEP), "…up to 2x");
        // The black fade takes the forest from white first (1382) and the
        // sprites a frame behind it (1383), two calls a step.
        assert_eq!(black_at, Some(1381), "the black fade starts on 1381");
        assert_eq!(
            black_bg.iter().position(|(_, l)| *l == 16).map(|i| black_bg[i].0),
            Some(1388),
            "the forest is black on 1388"
        );
        assert_eq!(
            black_obj.iter().position(|(_, l)| *l == 16).map(|i| black_obj[i].0),
            Some(1389),
            "…and the sprites one frame later"
        );
        // `IntroCB_ExitToTitleScreen`'s hand-over: the ROM's own last movie
        // frame (`SetMainCallback2(CB2_InitTitleScreen)`), 1458.
        assert_eq!(done_at, Some(1458), "the movie hands over on 1458");
    }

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
        // `BOOTUP_FRAMES` 帧的开机初始化（屏幕全白）都在 `Bootup` 上，版权页自己
        // 的钟从它之后算 —— 第 `BOOTUP_FRAMES` 帧的 `update` 就把状态交给版权页
        // 了（M854：RESTART 那一路没有这一段）。
        for frame in 1..=BOOTUP_FRAMES - 1 {
            b.update(&input);
            assert!(
                matches!(b.phase, BootPhase::Bootup { .. }),
                "frame {frame} is still the bootup beats"
            );
        }
        for frame in BOOTUP_FRAMES..=(HOLD_UNTIL + FADE_FRAMES) {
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

    /// M854: RESTART hands back to `CB2_InitCopyrightScreenAfterTitleScreen`
    /// (`SetUpCopyrightScreen` only) — no bootup beats, no save load. The
    /// hand-over frame is still the last title frame (black), then the notice's
    /// own three white frames and the descent out of them, two units a frame
    /// every other frame: the ROM's 4346/4347-4349/4350.
    #[test]
    fn the_restart_boot_starts_on_the_copyright_screen() {
        let game = FireRedGame::new("PalletTown").unwrap();
        let mut b = BootScreens::after_title(game);
        let input = InputState::new();
        let mut fb = new_fb();
        b.draw(&mut fb);
        assert!(all_black(&fb), "the hand-over frame is still the title's");
        let mut means = Vec::new();
        for _ in 0..7 {
            b.update(&input);
            b.draw(&mut fb);
            means.push(fb.get_pixel(120, 80).unwrap());
        }
        assert_eq!(&means[..3], &[Rgba::WHITE; 3], "three frames of flat white");
        // 5bit 域里 `0 + ((31 - 0) * 14 >> 4)` = 27，展开就是 222：真机同一个系数
        // 下整屏均值量到 223.0（`scripts/title_compare.py` 的 restart 层）。
        assert_eq!(means[3], Rgba::rgb(0xDE, 0xDE, 0xDE), "then the coefficient 14");
        assert_eq!(means[4], means[3], "each level holds two frames");
        assert_eq!(means[5], Rgba::rgb(0xBD, 0xBD, 0xBD), "then 12");
        assert_eq!(means[6], means[5]);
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
        // The screen starts *white*: this revision fades in from
        // `RGB_WHITEALPHA`, and the ROM's first twelve frames measure 255.
        assert!(all_white(&fb), "the lead-in is white");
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
        // …and it goes back to black on the way out (`case 140`'s RGB_BLACK).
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

    fn all_white(fb: &FrameBuffer) -> bool {
        fb.data.chunks_exact(4).all(|p| p[0] == 0xFF && p[1] == 0xFF && p[2] == 0xFF)
    }
}

#[cfg(test)]
mod root_owner_handoff_tests {
    use super::*;

    fn rng(root: &Root) -> (u32, u64) {
        match root {
            Root::Boot(b) => {
                let g = b.game.as_ref().expect("boot game");
                (g.rng.state(), g.rng.calls())
            }
            Root::Title(t) => {
                let v: serde_json::Value = serde_json::from_str(&t.runtime_debug_snapshot_json()).unwrap();
                (v["game"]["rng"].as_u64().unwrap() as u32, v["game"]["rng_calls"].as_u64().unwrap())
            }
        }
    }

    fn bus(root: &mut Root) -> &mut crate::sfx::SfxBus {
        match root {
            Root::Boot(b) => b.sound_bus_mut(),
            Root::Title(t) => t.sound_bus_mut(),
        }
    }

    fn next(seed: u32) -> u32 {
        // Original ISO_RANDOMIZE1; this expectation does not call production RNG.
        seed.wrapping_mul(0x41c64e6d).wrapping_add(0x6073)
    }

    fn framebuffer() -> FrameBuffer {
        FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(GBA_SCREEN_WIDTH, GBA_SCREEN_HEIGHT),
            Rgba::BLACK,
        )
    }

    #[test]
    fn root_boot_hands_off_on_1458_without_ticking_the_new_title_or_sound_frame() {
        let mut root = Root::for_map("PalletTown", false).unwrap();
        let idle = InputState::new();
        let mut expected = 0u32;
        assert_eq!(rng(&root), (0, 0));
        for frame in 1..=1458u64 {
            root.tick(&idle);
            expected = next(expected);
            assert_eq!(rng(&root), (expected, frame), "one original VBlank on callback {frame}");
            assert_eq!(u64::from(bus(&mut root).frame()), frame, "one outer sound frame");
            if frame < 1458 {
                assert!(matches!(root, Root::Boot(_)), "movie still owns frame {frame}");
            }
        }
        let Root::Title(t) = &root else { panic!("original movie handoff on1458"); };
        let v: serde_json::Value = serde_json::from_str(&t.runtime_debug_snapshot_json()).unwrap();
        assert_eq!(v["frame"], 0, "installing Title is not its first update");
        assert_eq!(v["started"], false);
        let before = bus(&mut root).recent().iter().cloned().collect::<Vec<_>>();
        assert_eq!(before.iter().map(|e|e.name.as_ref()).collect::<Vec<_>>(),
            ["MUS_GAME_FREAK", "MUS_INTRO_FIGHT", "NIDORINO"]);
        assert_eq!((before[1].frame, before[2].frame), (718, 996), "existing original intro sound beats");
        assert_eq!(before[0].source, crate::sfx::SfxSource::PlaySe);
        assert_eq!(before[1].source, crate::sfx::SfxSource::PlayBgm);
        assert_eq!((before[2].pan, before[2].cry_mode),
            (63, Some(firered_data::cries::CryMode::Doubles.name())));

        let mut fb = framebuffer();
        root.draw_frame(&mut fb);
        assert_eq!(rng(&root), (expected, 1458), "draw does not call VBlank/update");
        assert_eq!(bus(&mut root).recent().iter().cloned().collect::<Vec<_>>(), before);
        assert_eq!(bus(&mut root).frame(), 1458);

        for frame in 1459..=1466u64 {
            root.tick(&idle);
            expected = next(expected);
            assert_eq!(rng(&root), (expected, frame));
            assert_eq!(u64::from(bus(&mut root).frame()), frame);
            let Root::Title(t) = &root else { panic!("title startup owns callback"); };
            let v: serde_json::Value = serde_json::from_str(&t.runtime_debug_snapshot_json()).unwrap();
            assert_eq!(v["frame"], frame-1458);
        }
        let events = bus(&mut root).recent().iter().cloned().collect::<Vec<_>>();
        assert_eq!(&events[..before.len()], &before);
        assert_eq!(events.len(), 4, "no lost/repeated handoff sound request");
        assert_eq!((events[3].name.as_ref(), events[3].frame), ("MUS_TITLE", 1462));
    }

    #[test]
    fn root_natural_idle_restart_preserves_rng_and_the_inherited_black_frame() {
        let mut root = Root::for_map("PalletTown", true).unwrap();
        let idle = InputState::new();
        let mut expected = 0u32;
        let mut handoff = None;
        for frame in 1..=3500u64 {
            root.tick(&idle);
            expected = next(expected);
            assert_eq!(rng(&root), (expected, frame), "idle/restart VBlank remains shared");
            assert_eq!(u64::from(bus(&mut root).frame()), frame);
            if let Root::Boot(b) = &root {
                assert!(b.inherited_frame, "after_title draws the outgoing title's last black frame");
                assert!(matches!(b.phase, BootPhase::Copyright { t: BOOTUP_FRAMES }),
                    "restart skips Bootup and does not update copyright on the installation callback");
                handoff = Some(frame);
                break;
            }
        }
        let frame = handoff.expect("natural title timer/five-state restart must hand over");
        assert!(frame > 2700, "the original timer and fade run, not a requested immediate restart");
        let sound_before = bus(&mut root).recent().iter().cloned().collect::<Vec<_>>();
        assert_eq!(sound_before.iter().filter(|e|e.name=="MUS_TITLE").count(), 1);
        assert!(sound_before.windows(2).all(|p|p[0].frame<=p[1].frame), "event order survives ownership move");
        let mut fb = framebuffer();
        root.draw_frame(&mut fb);
        assert!(fb.data.chunks_exact(4).all(|p|p[..3]==[0,0,0]));
        assert_eq!(rng(&root), (expected, frame));
        assert_eq!(bus(&mut root).recent().iter().cloned().collect::<Vec<_>>(), sound_before);

        root.tick(&idle);
        expected = next(expected);
        let Root::Boot(b) = &root else { panic!("copyright remains active"); };
        assert!(!b.inherited_frame);
        assert!(matches!(b.phase, BootPhase::Copyright { t } if t==BOOTUP_FRAMES+1));
        assert_eq!(rng(&root), (expected, frame+1));
        assert_eq!(u64::from(bus(&mut root).frame()), frame+1);
        root.draw_frame(&mut fb);
        assert!(fb.data.chunks_exact(4).all(|p|p[..3]==[255,255,255]), "next callback starts copyright white");
    }

    #[test]
    fn gba_direct_bgr555_boot_movie_matches_reference_rgba_frames() {
        let game = FireRedGame::new_with_slot(
            "PalletTown",
            true,
            crate::storage::SaveSlot::Memory(None),
        )
        .unwrap();
        let mut root = Root::new(game);
        let idle = InputState::new();
        let mut ref_fb = framebuffer();
        let mut gba_fb = framebuffer();
        let mut prev_static_key: Option<u64> = None;
        let mut prev_ref_bgr = vec![0u16; 240 * 160];
        let mut direct_active = false;
        let mut checked_direct_frames = 0usize;
        let mut checked_mode0_frames = 0usize;
        let mut loaded_vram_id = 0usize;
        let mut vram_scratch = vec![0u8; 153_600];
        let mut bg_pltt = [[0u16; 16]; 16];
        let mut obj_pltt = [[0u16; 16]; 16];
        let mut oam = [0u16; 512];
        let mut last_pal_key = 0u64;
        let mut last_oam_key = 0u64;

        for f in 1..=1458usize {
            root.tick(&idle);
            if matches!(root, Root::Title(_)) {
                break;
            }
            ref_fb.clear(Rgba::BLACK);
            root.draw_frame(&mut ref_fb);
            let cur_ref_bgr: Vec<u16> = ref_fb
                .data
                .chunks_exact(4)
                .map(|p| crate::gba_ppu::rgba_to_bgr555(Rgba::new(p[0], p[1], p[2], 255)))
                .collect();

            if let Some(iview) = root.gba_intro_movie_view() {
                direct_active = false;
                checked_mode0_frames += 1;
                if loaded_vram_id != iview.vram_identity {
                    iview.build_static_vram(&mut vram_scratch);
                    loaded_vram_id = iview.vram_identity;
                    last_pal_key = 0;
                    last_oam_key = 0;
                }
                if last_pal_key != iview.pal_key {
                    iview.fill_palettes(&mut bg_pltt, &mut obj_pltt);
                    last_pal_key = iview.pal_key;
                }
                if last_oam_key != iview.oam_key {
                    iview.fill_oam(&mut oam);
                    last_oam_key = iview.oam_key;
                }

                // Exact GBA Hardware Mode 0 PPU software simulation (`CB0` 8bpp, `CB1` 4bpp, `SB27..31`, `WIN0/WIN1`, 1D `OAM` normal & affine-double):
                let cb0 = &vram_scratch[0..16_384];
                let cb1 = &vram_scratch[16_384..32_768];
                let sbs: &[u16; 5 * 1024] =
                    unsafe { &*(vram_scratch.as_ptr().add(32_768) as *const [u16; 5 * 1024]) };
                let obj_vram = &vram_scratch[43_008..64_512];
                let flat_bg: &[u16; 256] =
                    unsafe { &*(bg_pltt.as_ptr() as *const [u16; 256]) };

                let win0_on = (iview.dispcnt & 0x2000) != 0;
                let win1_on = (iview.dispcnt & 0x4000) != 0;
                let w0_x0 = (iview.win0h >> 8) as usize;
                let w0_x1 = (iview.win0h & 0xFF) as usize;
                let w0_y0 = (iview.win0v >> 8) as usize;
                let w0_y1 = (iview.win0v & 0xFF) as usize;
                let w1_x0 = (iview.win1h >> 8) as usize;
                let w1_x1 = (iview.win1h & 0xFF) as usize;
                let w1_y0 = (iview.win1v >> 8) as usize;
                let w1_y1 = (iview.win1v & 0xFF) as usize;

                let sample_bg = |bg_idx: usize, cnt: u16, hofs: u16, vofs: u16, sx: usize, sy: usize| -> Option<u16> {
                    let sb_base = ((cnt >> 8) & 31) as usize;
                    let is_8bpp = (cnt & 0x0080) != 0;
                    let tall_512 = (cnt >> 14) == 2;
                    let bx = (sx + hofs as usize) & 255;
                    let by = (sy + vofs as usize) & if tall_512 { 511 } else { 255 };
                    let sb_num = sb_base + (by >> 8);
                    if !(27..=31).contains(&sb_num) {
                        return None;
                    }
                    let entry = sbs[(sb_num - 27) * 1024 + ((by >> 3) & 31) * 32 + (bx >> 3)];
                    let tid = (entry & 0x03FF) as usize;
                    let tx = bx & 7;
                    let ty = by & 7;
                    let _ = bg_idx;
                    if is_8bpp {
                        let ci = cb0[tid * 64 + ty * 8 + tx] as usize;
                        (ci != 0).then(|| flat_bg[ci])
                    } else {
                        let b = cb1[tid * 32 + ty * 4 + (tx >> 1)];
                        let nib = if (tx & 1) == 0 { b & 0xF } else { b >> 4 } as usize;
                        let bank = ((entry >> 12) & 15) as usize;
                        (nib != 0).then(|| bg_pltt[bank][nib])
                    }
                };

                let pa = oam[3] as i16 as i32;
                let pd = oam[15] as i16 as i32;

                for sy in 0..160usize {
                    for sx in 0..240usize {
                        let mask = if win0_on && sx >= w0_x0 && sx < w0_x1 && sy >= w0_y0 && sy < w0_y1 {
                            iview.winin & 0x1F
                        } else if win1_on && sx >= w1_x0 && sx < w1_x1 && sy >= w1_y0 && sy < w1_y1 {
                            (iview.winin >> 8) & 0x1F
                        } else if win0_on || win1_on {
                            iview.winout & 0x1F
                        } else {
                            0x1F
                        };
                        let eff_bg1 = (iview.dispcnt & 0x0200) != 0 && (mask & 0x02) != 0;
                        let eff_bg2 = (iview.dispcnt & 0x0400) != 0 && (mask & 0x04) != 0;
                        let eff_bg3 = (iview.dispcnt & 0x0800) != 0 && (mask & 0x08) != 0;
                        let eff_obj = (iview.dispcnt & 0x1000) != 0 && (mask & 0x10) != 0;

                        let mut best_obj: Option<(u16, u16)> = None; // (prio, color)
                        if eff_obj {
                            for s in 0..128usize {
                                let a0 = oam[s * 4];
                                let mode = (a0 >> 8) & 3;
                                if mode == 2 {
                                    continue;
                                }
                                let a1 = oam[s * 4 + 1];
                                let a2 = oam[s * 4 + 2];
                                let prio = (a2 >> 10) & 3;
                                if best_obj.is_some_and(|(bp, _)| bp <= prio) {
                                    continue;
                                }
                                let shape = (a0 >> 14) & 3;
                                let size = (a1 >> 14) & 3;
                                let (w, h): (i32, i32) = match (shape, size) {
                                    (0, 1) => (16, 16),
                                    (0, 3) => (64, 64),
                                    (1, 1) => (32, 16),
                                    (1, 3) => (64, 32),
                                    (2, 3) => (32, 64),
                                    _ => continue,
                                };
                                let mut oy = (a0 & 0xFF) as i32;
                                if oy >= 160 {
                                    oy -= 256;
                                }
                                let mut ox = (a1 & 0x1FF) as i32;
                                if ox >= 240 {
                                    ox -= 512;
                                }
                                let (bw, bh) = if mode == 3 { (w * 2, h * 2) } else { (w, h) };
                                let lx = sx as i32 - ox;
                                let ly = sy as i32 - oy;
                                if lx < 0 || lx >= bw || ly < 0 || ly >= bh {
                                    continue;
                                }
                                let (u, v) = if mode == 3 {
                                    let dx = lx - w;
                                    let dy = ly - h;
                                    ((((dx * pa) >> 8) + w / 2), (((dy * pd) >> 8) + h / 2))
                                } else {
                                    (lx, ly)
                                };
                                if u < 0 || u >= w || v < 0 || v >= h {
                                    continue;
                                }
                                let base_tile = (a2 & 0x03FF) as usize;
                                let w_tiles = (w as usize) / 8;
                                let tid = base_tile + ((v as usize) >> 3) * w_tiles + ((u as usize) >> 3);
                                let b = obj_vram[tid * 32 + ((v as usize) & 7) * 4 + (((u as usize) & 7) >> 1)];
                                let nib = if ((u as usize) & 1) == 0 { b & 0xF } else { b >> 4 } as usize;
                                if nib != 0 {
                                    let bank = ((a2 >> 12) & 15) as usize;
                                    best_obj = Some((prio, obj_pltt[bank][nib]));
                                }
                            }
                        }

                        let mut out_c = flat_bg[0];
                        for prio in 0..=3u16 {
                            if let Some((op, oc)) = best_obj {
                                if op == prio {
                                    out_c = oc;
                                    break;
                                }
                            }
                            if prio == 1 && eff_bg1 {
                                if let Some(c) = sample_bg(1, iview.bg1_cnt, iview.bg1_hofs, iview.bg1_vofs, sx, sy) {
                                    out_c = c;
                                    break;
                                }
                            }
                            if prio == 2 && eff_bg2 {
                                if let Some(c) = sample_bg(2, iview.bg2_cnt, iview.bg2_hofs, iview.bg2_vofs, sx, sy) {
                                    out_c = c;
                                    break;
                                }
                            }
                            if prio == 3 && eff_bg3 {
                                if let Some(c) = sample_bg(3, iview.bg3_cnt, iview.bg3_hofs, iview.bg3_vofs, sx, sy) {
                                    out_c = c;
                                    break;
                                }
                            }
                        }

                        let exp = cur_ref_bgr[sy * 240 + sx];
                        if out_c != exp {
                            let dr = ((out_c & 31) as i32 - (exp & 31) as i32).abs();
                            let dg = (((out_c >> 5) & 31) as i32 - ((exp >> 5) & 31) as i32).abs();
                            let db = (((out_c >> 10) & 31) as i32 - ((exp >> 10) & 31) as i32).abs();
                            assert!(
                                dr <= 1 && dg <= 1 && db <= 1,
                                "Mode 0 Intro PPU mismatch at frame {f} ({sx}, {sy}): got=0x{out_c:04X} exp=0x{exp:04X}"
                            );
                        }
                    }
                }
                continue;
            }

            let sk = root.static_mode3_frame_key();
            if sk.is_some() && sk == prev_static_key {
                if let Some(diff_i) = (0..cur_ref_bgr.len()).find(|&i| cur_ref_bgr[i] != prev_ref_bgr[i]) {
                    panic!(
                        "static_mode3_frame_key collision at boot frame {f} (key={sk:?}) at ({}, {}): cur=0x{:04X} prev=0x{:04X}",
                        diff_i % 240,
                        diff_i / 240,
                        cur_ref_bgr[diff_i],
                        prev_ref_bgr[diff_i]
                    );
                }
            }
            prev_static_key = sk;
            prev_ref_bgr.copy_from_slice(&cur_ref_bgr);

            if let Some((_, to_white, evy)) = root.gba_mode3_hw_fade() {
                if evy >= 16 {
                    let want = if to_white { 0x7FFFu16 } else { 0x0000u16 };
                    assert!(
                        cur_ref_bgr.iter().all(|&px| px == want),
                        "hw_fade evy=16 mismatch at boot frame {f}"
                    );
                }
                continue;
            }

            let force_clear = !direct_active;
            if let Some((_y0, _y1)) = root.try_draw_gba_mode3_bgr555(&mut gba_fb.data, force_clear) {
                direct_active = true;
                checked_direct_frames += 1;
                let bgr_slice = unsafe {
                    std::slice::from_raw_parts(gba_fb.data.as_ptr() as *const u16, 240 * 160)
                };
                for i in 0..(240 * 160) {
                    let got = bgr_slice[i];
                    let exp = cur_ref_bgr[i];
                    if got != exp {
                        let dr = ((got & 31) as i32 - (exp & 31) as i32).abs();
                        let dg = (((got >> 5) & 31) as i32 - ((exp >> 5) & 31) as i32).abs();
                        let db = (((got >> 10) & 31) as i32 - ((exp >> 10) & 31) as i32).abs();
                        assert!(
                            dr <= 1 && dg <= 1 && db <= 1,
                            "BGR555 pixel mismatch at frame {f} ({}, {}): got=0x{got:04X} exp=0x{exp:04X}",
                            i % 240,
                            i / 240
                        );
                    }
                }
            }
        }
        assert!(
            checked_direct_frames >= 500 && checked_mode0_frames >= 690,
            "exercised both GameFreak/Scene1 BGR555 ({checked_direct_frames}) and Scene2/Scene3 Mode 0 ({checked_mode0_frames})"
        );
    }
}
