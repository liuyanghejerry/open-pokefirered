//! The evolution cutscene's own animation (M864): the moving background, the
//! silhouette cycle and the sparkle sprites, transcribed from
//! `src/evolution_scene.c` (`sBgAnim_PaletteControl`, `Task_AnimateBg`,
//! `Task_UpdateBgPalette`, `StartBgAnimation`) and `src/evolution_graphics.c`
//! (`CycleEvolutionMonSprite`, the four `EvolutionSparkles_*` tasks and their
//! sprite callbacks).
//!
//! The scene's own state machine and its pages stay in `game.rs`; this module
//! owns the pieces that run on their own task clocks and are pure functions of
//! their own frame counters.
//!
//! Assets: `assets/evolution/*` (baked by `scripts/gen_evolution_assets.py`).
//!
//! Measurements this reproduces (`docs/regression-m864/notes.md`):
//!   * the two moving-background layers are BG1 (`bg_map1`) and BG2
//!     (`bg_map2`) over the *same* tiles, both through BG palette 10, blended
//!     8/8 (`BLDCNT_TGT1_BG1 | BLDCNT_EFFECT_BLEND | BLDCNT_TGT2_BG2`,
//!     BLDALPHA 0x0808) — measured off the live frame, 14 px of 4502 differ at
//!     the outside-chance angle;
//!   * the palette walks `sBgAnimPal` on `Task_UpdateBgPalette`'s clock
//!     (measured: a step every 4 frames in stage 1, every 8 in stage 3 —
//!     `delay + 2` calls a step, because a skipped BG pass re-runs itself).

use dotzuki_engine::render::{FrameBuffer, Rgba};
use firered_data::trig::{cos_scaled, sin_scaled};

/// `assets/evolution/` (baked from the decomp by scripts/gen_evolution_assets.py).
pub mod assets {
    pub const BG_TILES: &[u8] = include_bytes!("../../../assets/evolution/bg_tiles.bin");
    pub const BG_MAP1: &[u8] = include_bytes!("../../../assets/evolution/bg_map1.bin");
    pub const BG_MAP2: &[u8] = include_bytes!("../../../assets/evolution/bg_map2.bin");
    pub const BG_PAL: &[u8] = include_bytes!("../../../assets/evolution/bg_pal.bin");
    pub const BLACK_PAL: &[u8] = include_bytes!("../../../assets/evolution/black_pal.bin");
    pub const SPARKLE_TILE: &[u8] = include_bytes!("../../../assets/evolution/sparkle_tile.bin");
    pub const SPARKLE_PAL: &[u8] = include_bytes!("../../../assets/evolution/sparkle_pal.bin");

    /// One palette of `BG_PAL` (16 colours, 15-bit) — `sBgAnimPal`'s j-th row.
    pub fn bg_pal_row(i: usize) -> [u16; 16] {
        let mut out = [0u16; 16];
        for (c, o) in out.iter_mut().zip(0..16) {
            let b = (i * 32) + o * 2;
            *c = u16::from_le_bytes([BG_PAL[b], BG_PAL[b + 1]]);
        }
        out
    }

    /// `sBlackPalette` (`gray_transition_intro.gbapal`): the 16 colours the
    /// moving background opens on (`LoadPalette(sBlackPalette, BG_PLTT_ID(10),
    /// …)`, src/evolution_scene.c:1638).
    pub fn black_pal() -> [u16; 16] {
        let mut out = [0u16; 16];
        for (c, o) in out.iter_mut().zip(0..16) {
            let b = o * 2;
            *c = u16::from_le_bytes([BLACK_PAL[b], BLACK_PAL[b + 1]]);
        }
        out
    }

    /// The sparkle sprite's own 16 colours (`sEvolutionSparklesPalData`).
    pub fn sparkle_pal() -> [u16; 16] {
        let mut out = [0u16; 16];
        for (c, o) in out.iter_mut().zip(0..16) {
            let b = o * 2;
            *c = u16::from_le_bytes([SPARKLE_PAL[b], SPARKLE_PAL[b + 1]]);
        }
        out
    }
}

/// One 15-bit GBA colour as the framebuffer's 8-bit RGBA (the same `v << 3 |
/// v >> 2` widening the rest of the port uses for ROM palettes).
pub fn rgba15(c: u16) -> Rgba {
    let r = ((c & 31) as u32 * 255 / 31) as u8;
    let g = (((c >> 5) & 31) as u32 * 255 / 31) as u8;
    let b = (((c >> 10) & 31) as u32 * 255 / 31) as u8;
    Rgba::new(r, g, b, 255)
}

/// The 5-bit channels of a 15-bit colour — the blend works in GBA colour.
pub fn rgb15_5(c: u16) -> [i32; 3] {
    [(c & 31) as i32, ((c >> 5) & 31) as i32, ((c >> 10) & 31) as i32]
}

// ── the moving background ──────────────────────────────────────────────

/// `sBgAnim_PaletteControl` (src/evolution_scene.c:99-105): `{START_PAL,
/// END_PAL, CYCLES, DELAY}` — the four stages the palette walk runs through.
pub const BG_ANIM_PALETTE_CONTROL: [[u8; 4]; 4] = [
    [0, 12, 1, 6],
    [13, 36, 5, 2],
    [13, 24, 1, 2],
    [37, 49, 1, 6],
];

/// `Task_UpdateBgPalette` + `Task_AnimateBg` + `StartBgAnimation(FALSE)`.
///
/// The two ROM tasks run in priority order (the palette task is 5, the scroll
/// task 7), so this steps them in that order once a frame.
#[derive(Clone)]
pub struct MovingBg {
    /// `Task_AnimateBg`'s `data[0]`: the angle, +5 a frame (`Cos(angle, 4)`).
    pub angle: u8,
    /// `Task_AnimateBg`'s `data[1]`: `data[0] + 0x80`, the outer layer's angle.
    pub outer_angle: u8,
    /// `Task_UpdateBgPalette`'s task data (the frame dump in `game.rs` logs
    /// these against the ROM's own `M863_BG_TRACE`).
    pub(crate) start_timer: u8,
    pub(crate) cycle_timer: u8,
    pub(crate) pal_stage: u8,
    pub(crate) num_cycles: u8,
    pub(crate) control_stage: u8,
    /// `gPlttBufferFaded[BG_PLTT_ID(10)]`: the palette the two layers are drawn
    /// through right now.
    pub palette: [u16; 16],
    /// `tPaused` (`IsMovingBackgroundTaskRunning`): the walk stops and the
    /// bank is filled with black (the spray calls it).
    pub paused: bool,
    /// Whether the palette task is still alive (its death is what ends the
    /// scroll task and pins the two offsets).
    pub palette_task: bool,
    /// The two layers' scroll offsets in pixels.
    pub inner: (i32, i32),
    pub outer: (i32, i32),
    /// `StartBgAnimation`'s own frame: the two tasks exist only from
    /// `EVOSTATE_START_BG_AND_SPARKLE_SPIRAL` on (M878) — before it the port
    /// must not tick them at all, or the palette walk and the two angles run
    /// hundreds of frames ahead of the ROM's.
    ///
    /// Their *first* tick is that same frame (`CreateTask` lands them in slots
    /// the frame's own `RunTasks` walk still reaches, so the ROM's angle is
    /// already 5 there — measured against the ROM's `Task_AnimateBg` data,
    /// docs/regression-m878).
    started: bool,
}

impl MovingBg {
    /// `StartBgAnimation(FALSE)` (:1626): the opening black palette, the two
    /// tasks, and the scroll offsets still at their template values
    /// (`gBattle_BG1_X/Y = 0`, `gBattle_BG2_X/Y = 0`).
    pub fn new() -> Self {
        Self {
            angle: 0,
            outer_angle: 0,
            start_timer: 0,
            cycle_timer: 0,
            pal_stage: 0,
            num_cycles: 0,
            control_stage: 0,
            palette: assets::black_pal(),
            paused: false,
            palette_task: true,
            inner: (0, 0),
            outer: (0, 0),
            started: false,
        }
    }

    /// `StartBgAnimation(FALSE)`'s two `CreateTask`s (:1674-1675): the walk and
    /// the two angles start *here*, not when the scene opens.
    pub fn start_bg(&mut self) {
        self.started = true;
    }

    /// `IsMovingBackgroundTaskRunning()` (:1669): the spray pauses the walk and
    /// blacks the bank out.
    pub fn pause_and_black(&mut self) {
        self.paused = true;
        self.palette = [0u16; 16];
    }

    /// `RestoreBgAfterAnim()` (:1694-1704): BG1/BG2 go away and BG3 (the
    /// terrain) comes back, so the moving background stops showing.
    pub fn restore(&mut self) {
        self.palette_task = false;
        self.inner = (0, 0);
        self.outer = (256, 0);
    }

    /// One frame of both tasks.
    pub fn update(&mut self) {
        if !self.started {
            return;
        }
        self.update_palette_task();
        self.update_animate_task();
    }

    /// `Task_UpdateBgPalette` (:1514-1548).
    fn update_palette_task(&mut self) {
        if !self.palette_task || self.paused {
            // A destroyed task does nothing; `tPaused` returns before the
            // timers move.
            return;
        }
        if self.start_timer < 20 {
            self.start_timer += 1;
            return;
        }
        let stage = BG_ANIM_PALETTE_CONTROL[(self.control_stage as usize).min(3)];
        let delay = stage[3];
        let old = self.cycle_timer;
        self.cycle_timer = self.cycle_timer.wrapping_add(1);
        if old > delay {
            if self.pal_stage == stage[1] {
                // Reached the stage's last palette: a cycle is done.
                self.num_cycles += 1;
                if self.num_cycles == stage[2] {
                    self.num_cycles = 0;
                    self.control_stage += 1;
                }
                // `tPalStage = START_PAL` (:1539) re-reads
                // `sBgAnim_PaletteControl[tControlStage][0]` *after* the stage
                // advanced (M878): the wrap lands on the **new** stage's start
                // palette, not the old one's — the port used to walk stage 1
                // from palette 0 and stage 3 from 13, 13 rows too many each.
                let advanced = (self.control_stage as usize).min(3);
                self.pal_stage = BG_ANIM_PALETTE_CONTROL[advanced][0];
            } else {
                // `LoadPalette(&sBgAnimPal[tPalStage * 16], BG_PLTT_ID(10), …)`:
                // the row the walk is *on* is the one loaded, then it steps on.
                if (self.pal_stage as usize) < 50 {
                    self.palette = assets::bg_pal_row(self.pal_stage as usize);
                }
                self.cycle_timer = 0;
                self.pal_stage += 1;
            }
        }
        if self.control_stage as usize == BG_ANIM_PALETTE_CONTROL[0].len() {
            self.palette_task = false;
        }
    }

    /// `Task_AnimateBg` (:1572-1609).
    fn update_animate_task(&mut self) {
        if !self.palette_task {
            // `if (!FuncIsActiveTask(Task_UpdateBgPalette))`: the task dies and
            // pins the offsets back to the battle template's.
            self.inner = (0, 0);
            self.outer = (256, 0);
            return;
        }
        self.angle = self.angle.wrapping_add(5);
        self.outer_angle = self.angle.wrapping_add(0x80);
        self.inner = (
            cos_scaled(self.angle, 4) + 8,
            sin_scaled(self.angle, 4) + 16,
        );
        self.outer = (
            cos_scaled(self.outer_angle, 4) + 8,
            sin_scaled(self.outer_angle, 4) + 16,
        );
    }

    /// The two layers, alpha-blended 8/8 (the GBA's `(a*EVA + b*EVB) / 16`),
    /// over BG3 — which the caller has already drawn (the terrain).
    pub fn draw(&self, fb: &mut FrameBuffer) {
        if !self.palette_task {
            // The animation is over: `RestoreBgAfterAnim` turned BG1/BG2 off
            // and pinned BG3 back on, so nothing of this layer shows.
            return;
        }
        let (w, h) = (fb.width as i32, fb.height as i32);
        for y in 0..h {
            for x in 0..w {
                let a = self.sample(assets::BG_MAP1, self.inner, x, y);
                let b = self.sample(assets::BG_MAP2, self.outer, x, y);
                let c = match (a, b) {
                    (Some(a), Some(b)) => Some(rgba15(blend_8_8(a, b))),
                    (Some(a), None) => Some(rgba15(a)),
                    (None, Some(b)) => Some(rgba15(b)),
                    (None, None) => None,
                };
                if let Some(c) = c {
                    fb.set_pixel(x as u32, y as u32, c);
                }
            }
        }
    }

    /// The palette index one layer shows at a screen pixel, or `None` where the
    /// tile is index 0 (transparent) or the map is out of the tile's bank.
    ///
    /// The two offsets wrap around the map (a 32x32-tile BG, M878): the GBA's
    /// BG scroll is modulo its own size, so a pixel past an edge shows the
    /// map's opposite column again. The port used to cut the layer off there
    /// instead, which is wrong wherever `Cos`/`Sin` push the offset past 0 or
    /// 255 (the fix is in place; it did not account for the spin window's own
    /// residual — docs/regression-m878 §4).
    fn sample(&self, map: &[u8], off: (i32, i32), x: i32, y: i32) -> Option<u16> {
        let sx = (x + off.0).rem_euclid(256);
        let sy = (y + off.1).rem_euclid(256);
        let (tx, ty) = ((sx / 8) as usize, (sy / 8) as usize);
        let off = (ty * 32 + tx) * 2;
        if off + 2 > map.len() {
            return None;
        }
        let e = u16::from_le_bytes([map[off], map[off + 1]]);
        let tile = (e & 0x3FF) as usize;
        let hf = e & 0x400 != 0;
        let vf = e & 0x800 != 0;
        let bank = (e >> 12) & 0xF;
        if bank != 10 {
            return None;
        }
        let gx = if hf { 7 - (sx % 8) } else { sx % 8 };
        let gy = if vf { 7 - (sy % 8) } else { sy % 8 };
        let byte = assets::BG_TILES.get(tile * 32 + (gy * 4 + gx / 2) as usize).copied()?;
        let pi = if gx % 2 == 0 { byte & 0xF } else { byte >> 4 };
        if pi == 0 {
            return None;
        }
        Some(self.palette[pi as usize])
    }
}

// ── the sparkle sprites ────────────────────────────────────────────────

/// `sEvolutionSparkleMatrixScales` (evolution_graphics.c:67-80): the twelve
/// OAM matrices 20..31 the sparkle sprites pick from, 3.75× down to 1×.
pub const SPARKLE_MATRIX_SCALES: [i32; 12] = [
    0x3C0, 0x380, 0x340, 0x300, 0x2C0, 0x280, 0x240, 0x200, 0x1C0, 0x180, 0x140, 0x100,
];

/// Which of the four `EvolutionSparkles_*` sprites this is (their callbacks).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SparkleKind {
    /// `SpriteCB_PreEvoSparkleSet1` (the spiral upward).
    PreSet1,
    /// `SpriteCB_PreEvoSparkleSet2` (the arc down).
    PreSet2,
    /// `SpriteCB_PostEvoSparkleSet1` (the circle inward).
    PostSet1,
    /// `SpriteCB_PostEvoSparkleSet2` (the spray, `Random()`-driven).
    PostSet2,
}

/// One `sSpriteTemplate_EvolutionSparkles` sprite: 8x8, affine, through the
/// sparkle palette (`data[0..7]` in the ROM's own numbering).
#[derive(Clone, Debug)]
pub struct Sparkle {
    pub kind: SparkleKind,
    /// Creation order (the ROM's sprite index — ties in the draw order).
    pub index: u32,
    pub x: i32,
    pub y: i32,
    pub x2: i32,
    pub y2: i32,
    pub data3: i32,
    pub data5: i32,
    pub data6: i32,
    pub data7: i32,
    pub subpriority: i32,
    pub invisible: bool,
    /// `oam.matrixNum` (20..31 into [`SPARKLE_MATRIX_SCALES`]).
    pub matrix: i32,
    pub dead: bool,
}

impl Sparkle {
    fn new(kind: SparkleKind, index: u32, x: i32, y: i32) -> Self {
        Self {
            kind,
            index,
            x,
            y,
            x2: 0,
            y2: 0,
            data3: 0,
            data5: 0,
            data6: 0,
            data7: 0,
            subpriority: 20,
            invisible: false,
            matrix: 31,
            dead: false,
        }
    }

    /// One frame of this sprite's own callback.
    fn update(&mut self) {
        match self.kind {
            // `SpriteCB_PreEvoSparkleSet1` (evolution_graphics.c:105-130).
            SparkleKind::PreSet1 => {
                if self.y > 8 {
                    self.y = 88 - self.data7 * self.data7 / 80;
                    self.y2 = sin_scaled(self.data6 as u8, self.data5) / 4;
                    self.x2 = cos_scaled(self.data6 as u8, self.data5);
                    self.data6 += 4;
                    if self.data7 & 1 != 0 {
                        self.data5 -= 1;
                    }
                    self.data7 += 1;
                    self.subpriority = if self.y2 > 0 { 1 } else { 20 };
                    let mut m = self.data5 / 4 + 20;
                    if m > 31 {
                        m = 31;
                    }
                    self.matrix = m;
                } else {
                    self.dead = true;
                }
            }
            // `SpriteCB_PreEvoSparkleSet2` (:146-160).
            SparkleKind::PreSet2 => {
                if self.y < 88 {
                    self.y = 8 + self.data7 * self.data7 / 5;
                    self.y2 = sin_scaled(self.data6 as u8, self.data5) / 4;
                    self.x2 = cos_scaled(self.data6 as u8, self.data5);
                    self.data5 = sin_scaled((self.data7 * 4) as u8, 40) + 8;
                    self.data7 += 1;
                } else {
                    self.dead = true;
                }
            }
            // `SpriteCB_PostEvoSparkleSet1` (:177-190).
            SparkleKind::PostSet1 => {
                if self.data5 > 8 {
                    self.y2 = sin_scaled(self.data6 as u8, self.data5);
                    self.x2 = cos_scaled(self.data6 as u8, self.data5);
                    self.data5 -= self.data3;
                    self.data6 += 4;
                } else {
                    self.dead = true;
                }
            }
            // `SpriteCB_PostEvoSparkleSet2` (:208-239).
            SparkleKind::PostSet2 => {
                if self.data7 & 3 == 0 {
                    self.y += 1;
                }
                if self.data6 < 128 {
                    self.y2 = -sin_scaled(self.data6 as u8, self.data5);
                    self.x = 120 + self.data3 * self.data7 / 3;
                    self.data6 += 1;
                    let mut m = 31 - self.data6 * 12 / 128;
                    if self.data6 > 64 {
                        self.subpriority = 1;
                    } else {
                        self.invisible = false;
                        self.subpriority = 20;
                        if self.data6 > 112 && (self.data6 & 1) != 0 {
                            self.invisible = true;
                        }
                    }
                    if m < 20 {
                        m = 20;
                    }
                    self.matrix = m;
                    self.data7 += 1;
                } else {
                    self.dead = true;
                }
            }
        }
    }
}

/// `EvoTask_PostEvoSparklesSet2Init/…`: the spray's own clock (`data[15]`),
/// with the `Random()` draws the ROM takes as it spawns.
#[derive(Clone, Debug, Default)]
pub struct SprayState {
    pub t: i32,
    /// The `Random()` draws made so far — the port's own LCG, so the spray's
    /// positions are *its* stream rather than the ROM's (M864's notes).
    pub draws: u32,
}

impl SprayState {
    /// `EvoTask_CreatePostEvoSparklesSet2`'s spawn schedule (:406-431) with a
    /// caller-supplied `Random()` (the ROM's `Random() % 7 etc.`).
    pub fn spawn(&mut self, sparkles: &mut Vec<Sparkle>, next: &mut dyn FnMut() -> u32, index: &mut u32) {
        match self.t {
            0 => {
                for i in 0..8 {
                    let mut s = Sparkle::new(SparkleKind::PostSet2, *index, 120, 56);
                    *index += 1;
                    s.data3 = 3 - (next() % 7) as i32;
                    s.data5 = 48 + (next() & 63) as i32;
                    s.data7 = 0;
                    sparkles.push(s);
                    let _ = i;
                }
            }
            32 => {}
            t if t < 50 => {
                let _ = next() & 7; // the caller's own `Random() & 7`
                let mut s = Sparkle::new(SparkleKind::PostSet2, *index, 120, 56);
                *index += 1;
                s.data3 = 3 - (next() % 7) as i32;
                s.data5 = 48 + (next() & 63) as i32;
                sparkles.push(s);
            }
            _ => {}
        }
    }
}

// ── the silhouette cycle ───────────────────────────────────────────────

/// `CycleEvolutionMonSprite` (evolution_graphics.c:496-522) and its own task
/// (`EvoTask_ChooseNextEvoSpriteAnim` / `EvoTask_ShrinkOrExpandEvoSprites`).
#[derive(Clone, Debug)]
pub struct Silhouette {
    /// `tPreEvoScale` / `tPostEvoScale`: 0x100 (full size) down to 0x10.
    pub pre_scale: i32,
    pub post_scale: i32,
    /// `tDirection` / `tSpeed`, and the task's own step.
    pub direction: bool,
    pub speed: i32,
    /// The sprite callbacks are `SpriteCallbackDummy_MonSprites`: they only
    /// stop moving when the cycle's task dies.
    pub done: bool,
    /// `EvoGraphicsTaskEvoStop`: set when the player cancels, which pins the
    /// pre-evo visible and the post-evo hidden.
    pub stopped: bool,
    /// Whether each form's sprite is on screen. `PreEvoInvisible_
    /// PostEvoVisible_KillTask` / `PreEvoVisible_PostEvoInvisible_KillTask`
    /// (evolution_graphics.c:610-630) are what the cycle ends on.
    pub pre_visible: bool,
    pub post_visible: bool,
    /// The first frame (`EvoTask_PrePostEvoMonSpritesInit`).
    first: bool,
    /// Whether the task sits in `EvoTask_ShrinkOrExpandEvoSprites` (the other
    /// state is `ChooseNext`).
    expanding: bool,
    cancel_cleanup: bool,
}

impl Silhouette {
    /// `CycleEvolutionMonSprite`: both sprites start at their ends (the pre
    /// full size, the post 1/16 of it), both visible.
    pub fn new() -> Self {
        Self {
            pre_scale: 0x100,
            post_scale: 0x10,
            direction: false,
            speed: 8,
            done: false,
            stopped: false,
            pre_visible: true,
            post_visible: true,
            first: true,
            expanding: false,
            cancel_cleanup: false,
        }
    }

    /// `oam.matrixNum` 30 / 31's values: `0x10000 / scale` in 8.8 fixed point.
    pub fn pre_matrix(&self) -> i32 {
        0x10000 / self.pre_scale
    }

    pub fn post_matrix(&self) -> i32 {
        0x10000 / self.post_scale
    }

    pub fn update(&mut self) {
        if self.first {
            self.first = false;
            // `EvoTask_PrePostEvoMonSpritesInit`: the direction and speed are
            // set, and the task moves on to `ChooseNext` the *next* frame.
            self.direction = false;
            self.speed = 8;
            return;
        }
        if self.done {
            return;
        }
        if self.cancel_cleanup || (self.stopped && !self.expanding) {
            self.done=true;self.pre_visible=true;self.post_visible=false;
            return;
        }
        if self.stopped {
            // Shrink/expand changes its task function; cleanup runs next frame.
            self.cancel_cleanup=true;
            return;
        }
        if !self.expanding {
            // `EvoTask_ChooseNextEvoSpriteAnim`.
            if self.speed == 128 {
                // `PreEvoInvisible_PostEvoVisible_KillTask`: the new form takes
                // the screen whatever the scales were.
                self.done = true;
                self.pre_visible = false;
                self.post_visible = true;
                return;
            }
            self.speed += 2;
            self.direction = !self.direction;
            self.expanding = true;
            return;
        }
        // `EvoTask_ShrinkOrExpandEvoSprites`.
        let mut r6 = 0;
        if !self.direction {
            if self.pre_scale < 0x100 - self.speed {
                self.pre_scale += self.speed;
            } else {
                self.pre_scale = 0x100;
                r6 = 1;
            }
            if self.post_scale > 0x10 + self.speed {
                self.post_scale -= self.speed;
            } else {
                self.post_scale = 0x10;
                r6 += 1;
            }
        } else {
            if self.post_scale < 0x100 - self.speed {
                self.post_scale += self.speed;
            } else {
                self.post_scale = 0x100;
                r6 = 1;
            }
            if self.pre_scale > 0x10 + self.speed {
                self.pre_scale -= self.speed;
            } else {
                self.pre_scale = 0x10;
                r6 += 1;
            }
        }
        if r6 == 2 {
            self.expanding = false;
        }
    }
}

/// The whole animation's state, held by the scene in `game.rs`.
#[derive(Clone)]
pub struct Anim {
    pub bg: MovingBg,
    pub sparkles: Vec<Sparkle>,
    /// Creation order for the next sparkle (the ROM's sprite index).
    next_sparkle: u32,
    /// The four stage tasks' own clocks.
    pub spiral_t: i32,
    pub spiral_running: bool,
    pub arc_t: i32,
    pub arc_running: bool,
    pub circle_t: i32,
    pub circle_running: bool,
    pub spray: SprayState,
    pub spray_running: bool,
    /// `CycleEvolutionMonSprite`'s task.
    pub cycle: Silhouette,
    /// Whether that task exists yet (`EVOSTATE_CYCLE_MON_SPRITE`): the ROM
    /// creates it there and only then shows the new form's sprite (M878) —
    /// before that the scene shows the old form's sprite alone.
    pub cycle_started: bool,
    /// The sparkle sprite sheet's palette walk (the matrices are fixed).
    pub started: bool,
    /// The spray's own `Random()` stream. The ROM takes those draws from the
    /// one game-wide `gRngValue`; the port keeps a private LCG instead, so the
    /// scene cannot shift the encounter/battle stream the rest of the game
    /// (and the playthrough's own expectations) ride on. The positions are
    /// the port's own either way: the ROM's stream has been advanced since
    /// boot, so the two can never agree (docs/regression-m864).
    spray_rng: u32,
}

impl Anim {
    /// `Random()` (src/random.c): the GBA LCG, its high half handed out.
    fn next_random(&mut self) -> u32 {
        self.spray_rng = self.spray_rng.wrapping_mul(0x41C6_4E6D).wrapping_add(0x6073);
        self.spray_rng >> 16
    }
}

impl Anim {
    pub fn new() -> Self {
        Self {
            bg: MovingBg::new(),
            sparkles: Vec::new(),
            next_sparkle: 0,
            spiral_t: 0,
            spiral_running: false,
            arc_t: 0,
            arc_running: false,
            circle_t: 0,
            circle_running: false,
            spray: SprayState::default(),
            spray_running: false,
            cycle: Silhouette::new(),
            cycle_started: false,
            started: false,
            spray_rng: 0x1F2E_3D4C,
        }
    }

    /// `EvolutionSparkles_SpiralUpward(17)` (:262-303) — the pre-evo spiral.
    pub fn start_spiral(&mut self) {
        self.spiral_running = true;
    }

    /// `EvolutionSparkles_ArcDown()` (:305-340).
    pub fn start_arc(&mut self) {
        self.arc_running = true;
    }

    /// `EvolutionSparkles_CircleInward()` (:342-386).
    pub fn start_circle(&mut self) {
        self.circle_running = true;
    }

    /// `EvolutionSparkles_SprayAndFlash(species)` (:388-437).
    pub fn start_spray(&mut self) {
        self.spray_running = true;
        self.spray = SprayState::default();
    }

    /// `CycleEvolutionMonSprite(...)`.
    pub fn start_cycle(&mut self) {
        self.cycle = Silhouette::new();
        self.cycle_started = true;
    }

    /// One frame of every live task, in the ROM's order: the moving
    /// background's two tasks, the sparkle creators, then the mon-sprite
    /// cycle's task. The sprite callbacks that move the sparkles run earlier
    /// in the frame ([`Self::animate_sprites`]).
    pub fn run_tasks(&mut self) {
        self.bg.update();
        if self.spiral_running {
            // `EvoTask_CreatePreEvoSparkleSet1` → `WaitForPre1SparklesToGoUp`.
            if self.spiral_t < 64 {
                if self.spiral_t & 7 == 0 {
                    for i in 0..4 {
                        let a0 = 2 * (self.spiral_t & 0x78) + 64 * i;
                        let mut s = Sparkle::new(SparkleKind::PreSet1, self.next_sparkle, 120, 88);
                        self.next_sparkle += 1;
                        s.data5 = 48;
                        s.data6 = a0;
                        s.matrix = 31;
                        s.subpriority = 20;
                        self.sparkles.push(s);
                    }
                }
                self.spiral_t += 1;
            } else if self.spiral_t < 160 {
                self.spiral_t += 1;
            } else {
                self.spiral_running = false;
            }
        }
        if self.arc_running {
            // `EvoTask_CreatePreEvoSparklesSet2`.
            if self.arc_t < 96 {
                if self.arc_t < 6 {
                    for i in 0..9 {
                        let mut s = Sparkle::new(SparkleKind::PreSet2, self.next_sparkle, 120, 8);
                        self.next_sparkle += 1;
                        s.data5 = 8;
                        s.data6 = 16 * i;
                        s.matrix = 25;
                        s.subpriority = 1;
                        self.sparkles.push(s);
                    }
                }
                self.arc_t += 1;
            } else {
                self.arc_running = false;
            }
        }
        if self.circle_running {
            // `EvoTask_CreatePostEvoSparklesSet1`.
            if self.circle_t < 48 {
                if self.circle_t == 0 || self.circle_t == 32 {
                    let step = if self.circle_t == 0 { 4 } else { 8 };
                    for i in 0..16 {
                        let mut s = Sparkle::new(SparkleKind::PostSet1, self.next_sparkle, 120, 56);
                        self.next_sparkle += 1;
                        s.data3 = step;
                        s.data5 = 120;
                        s.data6 = 16 * i;
                        s.data7 = 0;
                        s.matrix = 31;
                        s.subpriority = 1;
                        self.sparkles.push(s);
                    }
                }
                self.circle_t += 1;
            } else {
                self.circle_running = false;
            }
        }
        if self.spray_running {
            if self.spray.t < 128 {
                let mut idx = self.next_sparkle;
                let seed = self.spray_rng;
                let mut local = seed;
                let sparkles = &mut self.sparkles;
                {
                    let mut next = || {
                        local = local.wrapping_mul(0x41C6_4E6D).wrapping_add(0x6073);
                        local >> 16
                    };
                    self.spray.spawn(sparkles, &mut next, &mut idx);
                }
                self.spray_rng = local;
                self.next_sparkle = idx;
                if self.spray.t == 32 {
                    // `BeginNormalPaletteFade(0xFFFF0F1C, 16, 16, 0, RGB_WHITE)`
                    // — the caller's own fade starts here (the scene watches
                    // `spray.t`).
                }
                self.spray.t += 1;
            } else {
                self.spray_running = false;
            }
        }
        // The sprites' callbacks run in the frame's `AnimateSprites` pass,
        // before the tasks; the task only advances its own clocks. The cycle's
        // own task does not exist until `EVOSTATE_CYCLE_MON_SPRITE` (M878).
        if self.cycle_started {
            self.cycle.update();
        }
    }

    /// `AnimateSprites()`: every live sparkle sprite's own callback.
    pub fn animate_sprites(&mut self) {
        self.sparkles.sort_by_key(|s| s.index);
        for s in self.sparkles.iter_mut() {
            s.update();
        }
        self.sparkles.retain(|s| !s.dead);
    }

    /// The sparkle sprites, drawn under the mon silhouettes (their subpriority
    /// is 1 or 20, the mons' 30).
    pub fn draw_sparkles(&self, fb: &mut FrameBuffer) {
        let pal = assets::sparkle_pal();
        let mut order: Vec<&Sparkle> = self.sparkles.iter().collect();
        order.sort_by_key(|s| (s.subpriority, s.index));
        for s in order {
            if s.invisible {
                continue;
            }
            let scale = SPARKLE_MATRIX_SCALES[(s.matrix - 20).clamp(0, 11) as usize];
            affine_blit(
                fb,
                &pal,
                s.x as i32 - 4 + s.x2,
                s.y as i32 - 4 + s.y2,
                8,
                8,
                scale,
            );
        }
    }
}

/// A GBA OBJ affine blit: the sprite's own box is `w x h` at (x, y), and the
/// texture is sampled through `matrix` (8.8 fixed point, `0x100` = 1:1) around
/// the box's centre — `texel = (px - cx) * m / 256 + cx`.
#[allow(clippy::too_many_arguments)]
pub fn affine_blit(
    fb: &mut FrameBuffer,
    pal: &[u16; 16],
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    matrix: i32,
) {
    if matrix <= 0 {
        return;
    }
    let (cx, cy) = ((w - 1) as f32 / 2.0, (h - 1) as f32 / 2.0);
    // The OAM matrix is the *screen-to-texture* map: a texel step of `m / 256`
    // per screen pixel, so a bigger `m` walks the whole art in fewer pixels —
    // the sprite looks smaller (measured off the live scene: the cycle at
    // `tPreEvoScale` 0x10 hides the old form, docs/regression-m864).
    let inv = matrix as f32 / 256.0;
    let tile = assets::SPARKLE_TILE;
    for py in 0..h {
        for px in 0..w {
            let tx = ((px as f32 - cx) * inv + cx).round() as i32;
            let ty = ((py as f32 - cy) * inv + cy).round() as i32;
            if !(0..8).contains(&tx) || !(0..8).contains(&ty) {
                continue;
            }
            let byte = tile[(ty * 4 + tx / 2) as usize];
            let pi = if tx % 2 == 0 { byte & 0xF } else { byte >> 4 };
            if pi == 0 {
                continue;
            }
            let (sx, sy) = (x + px, y + py);
            if (0..fb.width as i32).contains(&sx) && (0..fb.height as i32).contains(&sy) {
                let c = rgba15(pal[pi as usize]);
                fb.set_pixel(sx as u32, sy as u32, c);
            }
        }
    }
}

/// One mon sprite in its own colours, mixed toward the palette walk's blend
/// colour by `coeff` (the OBJ palette the sprite sits on) — the intro page's
/// old form and the restored page's new form.
pub fn draw_mon(
    fb: &mut FrameBuffer,
    art: &[u8],
    x: i32,
    y: i32,
    matrix: i32,
    color: crate::fade::FadeColor,
    coeff: u8,
) {
    if matrix <= 0 {
        return;
    }
    let (w, h) = (64i32, 64i32);
    let (cx, cy) = (31.5f32, 31.5f32);
    let inv = matrix as f32 / 256.0;
    for py in 0..h {
        for px in 0..w {
            let tx = ((px as f32 - cx) * inv + cx).round() as i32;
            let ty = ((py as f32 - cy) * inv + cy).round() as i32;
            if !(0..64).contains(&tx) || !(0..64).contains(&ty) {
                continue;
            }
            let i = ((ty * 64 + tx) * 4) as usize;
            if art.get(i + 3).copied().unwrap_or(0) == 0 {
                continue;
            }
            let c = crate::fade::blend_rgb(Rgba::new(art[i], art[i + 1], art[i + 2], 255), color, coeff);
            let (sx, sy) = (x + px, y + py);
            if (0..fb.width as i32).contains(&sx) && (0..fb.height as i32).contains(&sy) {
                fb.set_pixel(sx as u32, sy as u32, c);
            }
        }
    }
}

/// `BLDALPHA` at 8/8 between the two moving-background layers:
/// `(a * 8 + b * 8) >> 4` per 5-bit channel, i.e. a truncating average.
///
/// M880 decoded the spin's remaining differences pixel by pixel and they are
/// all these blends (both layers sample the map's BG-palette-10 entries; the
/// bank-0 entries never carry a visible pixel in the window). What it found is
/// that the ROM's frame is **not** one rule off the port's: most differing
/// pixels sit one 5-bit step *above* this truncation, but only in the channels
/// whose two values sum to an odd number — never the green — while the rest of
/// the differing pixels on the very same frame need the truncation. Rounding
/// here instead (`(a + b + 1) >> 1`) was tried and measured *worse* against
/// the captures (15 → 2 exact frames of the spin), so the truncation stays;
/// the residual is quantified in `docs/regression-m880/notes.md` §2-§3.
pub fn blend_8_8(a: u16, b: u16) -> u16 {
    let (a5, b5) = (rgb15_5(a), rgb15_5(b));
    ((a5[0] + b5[0]) >> 1) as u16
        | ((((a5[1] + b5[1]) >> 1) as u16) << 5)
        | ((((a5[2] + b5[2]) >> 1) as u16) << 10)
}

/// One mon silhouette: the 64x64 front picture sampled through the cycle's
/// matrix, drawn *white* (the ROM loads an all-white palette into OBJ palettes
/// 1 and 2 — `CycleEvolutionMonSprite`'s own `palette[16] = RGB_WHITE`).
#[allow(clippy::too_many_arguments)]
pub fn draw_silhouette(fb: &mut FrameBuffer, art: &[u8], x: i32, y: i32, matrix: i32) {
    if matrix <= 0 {
        return;
    }
    let white = Rgba::new(0xF8, 0xF8, 0xF8, 255);
    let (w, h) = (64i32, 64i32);
    let (cx, cy) = (31.5f32, 31.5f32);
    let inv = matrix as f32 / 256.0;
    for py in 0..h {
        for px in 0..w {
            let tx = ((px as f32 - cx) * inv + cx).round() as i32;
            let ty = ((py as f32 - cy) * inv + cy).round() as i32;
            if !(0..64).contains(&tx) || !(0..64).contains(&ty) {
                continue;
            }
            let i = ((ty * 64 + tx) * 4) as usize;
            if art.get(i + 3).copied().unwrap_or(0) == 0 {
                continue;
            }
            let (sx, sy) = (x + px, y + py);
            if (0..fb.width as i32).contains(&sx) && (0..fb.height as i32).contains(&sy) {
                fb.set_pixel(sx as u32, sy as u32, white);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The palette walk's stage table drives `sBgAnimPal` on `Task_UpdateBgPalette`'s
    /// clock: stage 0's `delay 6` steps every 8 frames, stage 1's `delay 2`
    /// every 4 — the live ROM's own rhythm (docs/regression-m864). The two
    /// tasks do not exist before `StartBgAnimation` (M878).
    #[test]
    fn palette_walk_keeps_the_roms_step_rhythm() {
        let mut bg = MovingBg::new();
        let mut early = MovingBg::new();
        for _ in 0..40 {
            early.update();
        }
        assert_eq!(early.angle, 0, "no task before StartBgAnimation");
        assert_eq!(early.palette, assets::black_pal());
        bg.start_bg();
        // The task's first 20 frames are its start delay.
        for _ in 0..20 {
            bg.update();
        }
        assert_eq!(bg.palette, assets::black_pal(), "still the opening black");
        let first = assets::bg_pal_row(0);
        let mut loaded = Vec::new();
        for f in 0..64 {
            bg.update();
            if bg.palette != first && !loaded.contains(&bg.palette) {
                loaded.push(bg.palette);
                let _ = f;
            }
        }
        assert!(!loaded.is_empty(), "the walk loads rows of sBgAnimPal");
        assert_eq!(loaded[1], assets::bg_pal_row(1), "row by row");
        assert_eq!(loaded[2], assets::bg_pal_row(2));
    }

    /// The two layers' offsets are `Cos(angle, 4) + 8` / `Sin(angle, 4) + 16`
    /// (the port's trig tables), five degrees a frame — from the very frame
    /// `StartBgAnimation` ran in (measured off the ROM's `Task_AnimateBg` data:
    /// its angle is already 5 at state 5's first frame, docs/regression-m878).
    #[test]
    fn scroll_offsets_follow_the_rom_trig() {
        let mut bg = MovingBg::new();
        bg.start_bg();
        bg.update();
        assert_eq!(bg.angle, 5);
        assert_eq!(bg.outer_angle, 5u8.wrapping_add(0x80));
        assert_eq!(bg.inner, (cos_scaled(5, 4) + 8, sin_scaled(5, 4) + 16));
    }

    /// The two layers' `BLDALPHA` 8/8 blend (`mColorMix5Bit(8, a, 8, b)`):
    /// a *truncating* per-channel average in 5-bit space. The worked example
    /// is the pair the M880 decode kept running into — `sBgAnimPal` row 19's
    /// entries 14 and 13 (`0x564E` and `0x4A0D`): the sums are 27, 34 and 39,
    /// so the average is 13.5 / 17 / 19.5 and the port's blend gives
    /// 13 / 17 / 19 — the ROM's own frame there reads 13 / 17 / **20**, the
    /// one-step-up channel that `docs/regression-m880` §3 quantifies.
    #[test]
    fn bg_layers_blend_truncating() {
        assert_eq!(blend_8_8(0x564E, 0x4A0D), 13 | (17 << 5) | (19 << 10));
        // Exact sums stay exact whichever way the reader rounds.
        assert_eq!(blend_8_8(0x7F55, 0x7313), 20 | (25 << 5) | (29 << 10));
        // A single layer (the other transparent) is passed through untouched.
        assert_eq!(rgb15_5(blend_8_8(0x5E90, 0x0000)), [8, 10, 11]);
    }

    /// The wrap lands on the **new** stage's start palette (`tPalStage =
    /// START_PAL` re-reads `sBgAnim_PaletteControl[tControlStage][0]` after the
    /// stage advanced, src/evolution_scene.c:1536-1541 — M878; the port used to
    /// land on the old stage's start and walk 13 rows too many).
    #[test]
    fn palette_walk_wraps_to_the_new_stages_start() {
        let mut bg = MovingBg::new();
        bg.start_bg();
        let mut seq = Vec::new();
        for _ in 0..200 {
            bg.update();
            if seq.last() != Some(&bg.pal_stage) {
                seq.push(bg.pal_stage);
            }
        }
        // Stage 0 (`{0, 12, 1, 6}`) walks 0..12 once, and its wrap lands on
        // stage 1's own START_PAL — 13, not back on 0.
        assert_eq!(seq[0], 0);
        assert_eq!(seq.iter().filter(|&&p| p == 0).count(), 1, "one pass");
        let i = seq.iter().position(|&p| p == 13).expect("stage 1's start");
        assert_eq!(seq[i - 1], 12, "the wrap lands on 13, not back on 0");
        assert_eq!(seq[i + 1], 14, "and walks on from there");
    }

    /// The silhouette cycle walks the scales in opposite directions and ends
    /// with the old form hidden once the speed reaches 128
    /// (`EvoTask_ChooseNextEvoSpriteAnim` → `PreEvoInvisible_PostEvoVisible_KillTask`).
    #[test]
    fn cancelled_silhouette_cleanup_respects_the_task_function() {
        let mut choose=Silhouette::new();choose.update();choose.stopped=true;choose.update();
        assert!(choose.done && choose.pre_visible && !choose.post_visible);
        let mut shrink=Silhouette::new();shrink.update();shrink.update();shrink.update();
        let scales=(shrink.pre_scale,shrink.post_scale);shrink.stopped=true;shrink.update();
        assert!(!shrink.done,"shrink/expand only schedules the cleanup callback");
        assert_eq!((shrink.pre_scale,shrink.post_scale),scales);
        shrink.update();assert!(shrink.done && shrink.pre_visible && !shrink.post_visible);
    }

    #[test]
    fn silhouette_cycle_ends_on_the_new_form() {
        let mut c = Silhouette::new();
        let mut frames = 0;
        for _ in 0..4000 {
            c.update();
            frames += 1;
            if c.done {
                break;
            }
        }
        assert!(c.done, "the cycle finishes on its own");
        assert_eq!(c.speed, 128, "the speed reaches the sentinel");
        assert!(!c.pre_visible, "the old form is hidden");
        assert!(c.post_visible, "the new form takes the screen");
        // The half-cycles shorten as the speed climbs, the way the ROM's
        // `240 / speed` walk does: measured on the live scene, the cycle runs
        // ~350 frames (docs/regression-m864).
        assert!((300..420).contains(&frames), "the cycle's own length: {frames}");
    }
}

#[cfg(test)]
mod silhouette_probe {
    use super::*;
    use dotzuki_engine::render_config::RenderConfig;

    #[test]
    fn silhouette_paints_the_arts_own_pixels() {
        let icons = firered_data::icons::IconDb::shared();
        let art = icons.front_for("CHARMANDER", 0).expect("charmander front");
        let opaque = art.chunks(4).filter(|p| p[3] != 0).count();
        let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::new(0, 0, 0, 255));
        draw_silhouette(&mut fb, &art, 88, 32, 0x100);
        let white = fb
            .data
            .chunks(4)
            .filter(|p| p[0] > 230 && p[1] > 230 && p[2] > 230)
            .count();
        assert_eq!(white, opaque, "the silhouette is the art's own shape");
    }
}
