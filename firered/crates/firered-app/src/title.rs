//! Title screen: NEW GAME / CONTINUE, then hands control to the overworld.
//!
//! Split out of the old bin-only main.rs so both the native window (`main.rs`)
//! and the web build (`firered-web`) drive the identical flow. The native
//! `GameLoop` impl is gated off wasm32 (`dotzuki_renderer::window` does not
//! exist there — same gating convention as dotzuki-app); the web crate
//! implements `dotzuki_web::GameLoop` for a thin newtype instead.
//!
//! Save presence and the CONTINUE load go through [`crate::storage`] so the
//! web build reads the browser's localStorage instead of `save.json`.

use crate::game::FireRedGame;
use dotzuki_engine::render::{FrameBuffer, Rgba};
use firered_data::{GBA_SCREEN_HEIGHT, GBA_SCREEN_WIDTH};
use dotzuki_renderer::input::{GbButton, InputState};
#[cfg(not(target_arch = "wasm32"))]
use dotzuki_renderer::window::GameLoop;

/// Title screen wrapper: NEW GAME / CONTINUE, then hands control to the
/// overworld (decomp main menu NEW GAME + continue).
///
/// The screen's own startup (`CB2_InitTitleScreen` → `Task_TitleScreenMain`'s
/// scenes) runs first: [`Startup`] replays it frame for frame, and the settled
/// title below only takes the field once the startup reaches
/// `TITLESCREENSCENE_RUN`.
pub struct TitleScreen {
    game: FireRedGame,
    cursor: usize,
    has_save: bool,
    started: bool,
    menu_open: bool,
    frame: u32,
    /// `CB2_InitTitleScreen` and the startup's own scenes, then the settled
    /// title.
    startup: Startup,
    /// Title ember particles (Task_FlameSpawner port).
    rng: u32,
    spawn_timer: u32,
    spawn_delay: u32,
    spawn_offset: u32,
    embers: Vec<TitleEmber>,
}

/// One drifting ember on the title screen — the decomp's
/// SpriteCallback_TitleScreenFlame: fixed-point position (<<4), constant
/// velocity, ~57-frame life (the flame anim runs 3+6*9 frames).
#[derive(Clone, Copy)]
struct TitleEmber {
    sx: i32,
    sy: i32,
    vx: i32,
    vy: i32,
    age: u32,
}

/// Per-frame anim indices of sSpriteAnim_Flame (FIRERED): frame 0 for
/// 3 frames, then frames 1..9 for 6 frames each.
const EMBER_ANIM_START: [u32; 10] = [0, 3, 9, 15, 21, 27, 33, 39, 45, 51];
const EMBER_LIFE: u32 = 57;
/// sFlameXPositions (title_screen.c) — the 15 follower spawn columns.
const FLAME_X_POSITIONS: [u32; 15] = [4, 16, 26, 32, 48, 200, 216, 224, 232, 60, 76, 92, 108, 128, 144];

/// `BG_PLTT_ID(13)`: the slot BG1's own palette lives in (its tilemap's bank,
/// src/title_screen.c:370) — the `1 << 13` the startup's fades all name.
const BOX_ART_PALETTE: u32 = 1 << 13;
/// `PALETTES_BG`.
const PALETTES_BG: u32 = 0x0000FFFF;
/// `RGB_BLACK`, and `RGB(30, 30, 31)` — the colour the sweeps blend toward.
const RGB_BLACK: u16 = 0;
const RGB_SWEEP: u16 = 30 | (30 << 5) | (31 << 10);

/// BG1, the box art layer, as `TintPalette_GrayScale2` leaves its palette: one
/// byte a pixel, 0 where the layer is transparent and the pixel's 5-bit grey
/// plus one otherwise (the byte carries the mask and the grey together — three
/// thousand of the layer's opaque pixels tint to grey 0). Baked from the ROM's
/// own `graphics/title_screen/firered/box_art_mon.{png,pal,bin}` by
/// `tools/firered-asset-converter`'s `extract_title_box_art`.
const BOX_ART: &[u8] = include_bytes!("../../../assets/title_box_art.bin");

/// `sRoundedDownGrayscaleMap` (src/palette.c:70-79): the thirty-two greys
/// `TintPalette_GrayScale2` snaps its result to.
const GRAYSCALE_MAP: [u8; 32] = [
    0, 0, 0, 0, 0, 5, 5, 5, 5, 5, 11, 11, 11, 11, 11, 16, 16, 16, 16, 16, 21, 21, 21, 21, 21, 27,
    27, 27, 27, 27, 31, 31,
];

/// `BlendPalette` (src/blend_palette.c:5-20): `coeff` sixteenths of the way
/// from the unfaded colour to `color`, channel by channel. The ROM's channels
/// are `s8`s, so the difference is signed and its `>> 4` floors a negative one.
fn blend_entry(src: u16, color: u16, coeff: i32) -> u16 {
    let mut out = 0u16;
    for shift in [0, 5, 10] {
        let c = ((src >> shift) & 31) as i32;
        let t = ((color >> shift) & 31) as i32;
        out |= (((c + (((t - c) * coeff) >> 4)) & 31) as u16) << shift;
    }
    out
}

/// `RGB2(gray, gray, gray)` — the grey a tinted palette entry holds.
fn grey_color(gray: u8) -> u16 {
    (gray as u16) * (1 | (1 << 5) | (1 << 10))
}

/// `gPlttBufferUnfaded` / `gPlttBufferFaded` for the one slot the title's
/// startup animates (`BG_PLTT_ID(13)`, src/palette.c:57-58), indexed by the
/// grey a pixel's palette entry tints to rather than by the entry: the tint
/// leaves every entry of the slot a grey and every blend the startup runs is a
/// function of the colour alone. `BlendPalette` reads the unfaded buffer and
/// writes the faded one — which is why the ROM's zero-coefficient blends are
/// its way of *restoring* a slot — so both are kept.
#[derive(Clone, Copy)]
struct BoxPalette {
    unfaded: [u16; 32],
    faded: [u16; 32],
}

impl BoxPalette {
    /// `DmaFill16(3, 0, PLTT, PLTT_SIZE)`: what the screen's palette holds
    /// before the startup loads anything into it.
    fn black() -> Self {
        Self { unfaded: [0; 32], faded: [0; 32] }
    }

    /// `LoadPalette(gGraphics_TitleScreen_BoxArtMonPals, BG_PLTT_ID(13), …)`
    /// (src/title_screen.c:370) — as the tint leaves it, since the port's own
    /// copy of the layer *is* the tinted one. Only the unfaded half: the ROM's
    /// `VBlankCB` (and with it `TransferPlttBuffer`) is not registered until
    /// case 2, so what the screen shows stays the cleared black until then.
    fn load(&mut self) {
        for (gray, c) in self.unfaded.iter_mut().enumerate() {
            *c = grey_color(gray as u8);
        }
    }

    /// `BlendPalettes(selected, coeff, color)` for this slot.
    fn blend(&mut self, coeff: i32, color: u16) {
        for gray in 0..32 {
            self.faded[gray] = blend_entry(self.unfaded[gray], color, coeff);
        }
    }

    /// `TintPalette_GrayScale2` (src/palette.c:813-830) on the unfaded half:
    /// the port's copy of the slot is already the tint's own output, so this
    /// is the identity the ROM gets from `Q_8_8` weights and
    /// `sRoundedDownGrayscaleMap`.
    fn tint_gray_scale2(&mut self) {
        for c in self.unfaded.iter_mut() {
            let r = ((*c & 31) as u32).min(31);
            let g = (((*c >> 5) & 31) as u32).min(31);
            let b = (((*c >> 10) & 31) as u32).min(31);
            let gray = (r * 76 + g * 151 + b * 29) >> 8;
            *c = grey_color(GRAYSCALE_MAP[gray.min(31) as usize]);
        }
    }
}

/// `gPaletteFade`'s NORMAL_FADE (src/palette.c:151-190, 391-467, 757-777). The
/// ROM calls `UpdatePaletteFade` once a frame from `CB2_TitleScreenRun` and the
/// walk alternates the BG and OBJ halves of the selection: `y` moves two
/// sixteenths only on the BG calls, and the `delay` it started with holds those
/// calls for a while first. That cadence — not a smooth ramp — is what puts the
/// title's visible fade steps eleven frames apart, so it is modelled call for
/// call.
#[derive(Clone, Copy)]
struct PaletteFade {
    active: bool,
    y: i32,
    target_y: i32,
    y_dec: bool,
    delta_y: i32,
    delay_counter: i32,
    delay: i32,
    selected: u32,
    color: u16,
    /// The half of the selection being walked (the port has no OBJ palettes to
    /// blend, but the calls still flip it — the cadence rides on it).
    obj_toggle: bool,
    finishing: bool,
    finishing_counter: i32,
}

impl PaletteFade {
    fn new() -> Self {
        Self {
            active: false,
            y: 0,
            target_y: 0,
            y_dec: false,
            delta_y: 2,
            delay_counter: 0,
            delay: 0,
            selected: 0,
            color: 0,
            obj_toggle: false,
            finishing: false,
            finishing_counter: 0,
        }
    }

    /// `BeginNormalPaletteFade` (src/palette.c:151-190): sets the walk up and
    /// takes its first step on the spot. False when one is already running.
    fn begin(&mut self, pal: &mut BoxPalette, selected: u32, delay: i32, y: i32, target_y: i32, color: u16) -> bool {
        if self.active {
            return false;
        }
        let delay = delay.max(0);
        self.delta_y = 2;
        self.selected = selected;
        self.delay_counter = delay;
        self.delay = delay;
        self.y = y;
        self.target_y = target_y;
        self.color = color;
        self.active = true;
        self.y_dec = y >= target_y;
        self.update(pal);
        true
    }

    /// `UpdatePaletteFade` → `UpdateNormalPaletteFade` (src/palette.c:113-128,
    /// 391-467).
    fn update(&mut self, pal: &mut BoxPalette) {
        if !self.active {
            return;
        }
        if self.finishing {
            // `IsSoftwarePaletteFadeFinishing` (src/palette.c:757-777): four
            // calls of grace after the walk lands, then the fade is over.
            if self.finishing_counter == 4 {
                self.active = false;
                self.finishing = false;
                self.finishing_counter = 0;
            } else {
                self.finishing_counter += 1;
            }
            return;
        }
        if !self.obj_toggle {
            if self.delay_counter < self.delay {
                self.delay_counter += 1;
                return;
            }
            self.delay_counter = 0;
        }
        if !self.obj_toggle && self.selected & BOX_ART_PALETTE != 0 {
            pal.blend(self.y, self.color);
        }
        self.obj_toggle = !self.obj_toggle;
        if !self.obj_toggle {
            if self.y == self.target_y {
                self.selected = 0;
                self.finishing = true;
            } else if self.y_dec {
                self.y = (self.y - self.delta_y).max(self.target_y);
            } else {
                self.y = (self.y + self.delta_y).min(self.target_y);
            }
        }
    }
}

/// `BlendPalettesGradually`'s task (src/palette.c:899-990, the `tCoeff`…`tColor`
/// fields): it blends the slot `coeff` sixteenths of the way to `color` — once
/// on the call that starts it, since the ROM runs the new task's body on the
/// spot — then walks `coeff` toward `coeff_target`, by `-delay + 1` a call for
/// a negative `delay`, and ends the call after `coeff` lands on the target.
#[derive(Clone, Copy)]
struct Gradual {
    coeff: i32,
    target: i32,
    delta: i32,
    delay: i32,
    timer: i32,
    color: u16,
}

impl Gradual {
    fn new(delay: i32, coeff: i32, coeff_target: i32, color: u16) -> Self {
        let (delay, delta) = if delay >= 0 { (delay, 1) } else { (0, -delay + 1) };
        Self {
            coeff,
            target: coeff_target,
            delta: if coeff_target < coeff { -delta } else { delta },
            delay,
            timer: 0,
            color,
        }
    }

    /// One call of `Task_BlendPalettesGradually`; false once the task ends.
    fn tick(&mut self, pal: &mut BoxPalette) -> bool {
        self.timer += 1;
        if self.timer <= self.delay {
            return true;
        }
        self.timer = 0;
        pal.blend(self.coeff, self.color);
        if self.coeff == self.target {
            return false;
        }
        self.coeff += self.delta;
        if self.delta >= 0 {
            if self.coeff < self.target {
                return true;
            }
        } else if self.coeff > self.target {
            return true;
        }
        self.coeff = self.target;
        true
    }
}

/// `TITLESCREENSCENE_*` (src/title_screen.c:21-29), the scenes
/// `Task_TitleScreenMain` walks.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Scene {
    Init,
    FlashSprite,
    FadeIn,
    Run,
}

/// What the frame being drawn shows: the ROM's writes land in the buffers
/// during one frame's callback (`CB2_TitleScreenRun`, after VBlank) and reach
/// the screen on the next one, so the port keeps last frame's.
#[derive(Clone, Copy)]
struct Visible {
    scanlines: [u8; 160],
    lighten_bg1: bool,
    box_art: [u16; 32],
    /// The settled plate's own blend, once the whole backdrop has started
    /// fading in: `(y, color)` of `gPaletteFade`.
    plate: Option<(i32, u16)>,
}

/// `CB2_InitTitleScreen` (src/title_screen.c:342-396) and the scenes
/// `Task_TitleScreenMain` runs before `TITLESCREENSCENE_RUN`: the screen comes
/// up black, flashes BG1 with a walk of scanline lighten, then fades the box
/// art's greyed palette in, sweeps it toward `RGB(30, 30, 31)` and back twice,
/// and finally brings the whole backdrop up before handing over to the running
/// title.
struct Startup {
    /// `gMain.state` of `CB2_InitTitleScreen`.
    init: u32,
    /// `FreeTempTileDataBuffersIfPossible`: case 1's tile copies are still in
    /// flight on the first case 2, the extra frame the ROM's own timeline has
    /// (its first filled frame is boot 1465).
    copies_pending: bool,
    scene: Scene,
    /// `tState`.
    state: u32,
    /// `data[2]`: the scenes' own little timer.
    timer: i32,
    pal: BoxPalette,
    fade: PaletteFade,
    /// `Task_BlendPalettesGradually`'s task (the sweeps' `id` 0).
    gradual: Option<Gradual>,
    /// `gScanlineEffectRegBuffers[src]`: what the flash's hblank DMA copies
    /// into `BLDY` for each scanline.
    scanlines: [u8; 160],
    /// `BLDCNT`'s `TGT1_BG1 | LIGHTEN` — the flash's own blend bit.
    lighten_bg1: bool,
    /// `ShowBg(0)` has run: the whole backdrop is coming up and the port draws
    /// its settled plate (under `gPaletteFade`) rather than the one layer.
    plate: bool,
    /// `TITLESCREENSCENE_RUN` has been reached: the settled title takes over.
    run: bool,
    visible: Visible,
}

impl Startup {
    fn new() -> Self {
        Self {
            init: 0,
            copies_pending: true,
            scene: Scene::Init,
            state: 0,
            timer: 0,
            pal: BoxPalette::black(),
            fade: PaletteFade::new(),
            gradual: None,
            scanlines: [0; 160],
            lighten_bg1: false,
            plate: false,
            run: false,
            visible: Visible {
                scanlines: [0; 160],
                lighten_bg1: false,
                box_art: [0; 32],
                plate: None,
            },
        }
    }

    /// One frame of the ROM's title callback: `CB2_InitTitleScreen`'s three
    /// states, then `Task_TitleScreenMain`'s scene, then `CB2_TitleScreenRun`'s
    /// own tail (`UpdatePaletteFade`). `skip` is the ROM's own `JOY_NEW(A | B |
    /// START)` cut to the run scene.
    fn tick(&mut self, game: &mut FireRedGame, skip: bool) {
        self.visible = Visible {
            scanlines: self.scanlines,
            lighten_bg1: self.lighten_bg1,
            box_art: self.pal.faded,
            plate: self.plate_blend(),
        };
        match self.init {
            0 => {
                // `ResetGpuRegs` and the VRAM/OAM/PLTT clears: the port's
                // screens each draw a whole frame, so what is left of them is
                // the cleared palette the screen starts black from.
                self.pal = BoxPalette::black();
                self.init += 1;
            }
            1 => {
                // The five palette/tile/map groups: BG0 the logo, BG1 the box
                // art (its palette into slot 13), BG2 the copyright line, BG3
                // the border, and `LoadSpriteGfxAndPals`. Only BG1 is replayed
                // by the port — the others arrive with the settled plate — so
                // this is where the box art's colours land.
                self.pal.load();
                self.init += 1;
            }
            2 => {
                if self.copies_pending {
                    self.copies_pending = false;
                    return;
                }
                // `BlendPalettes(PALETTES_BG, 16, RGB_BLACK)`: the screen
                // starts black. The main task and the timer task are made next,
                // the callback changes over, and `MUS_TITLE` starts.
                self.pal.blend(16, RGB_BLACK);
                self.init = 3;
                game.sfx.bgm(firered_data::sfx::MUS_TITLE);
            }
            _ => {
                // `Task_BlendPalettesGradually`'s own priority (0) puts it
                // ahead of the main task (4) in `RunTasks`, so the sweeps see
                // the task's state for this frame before their state machine
                // checks it.
                if let Some(task) = &mut self.gradual {
                    if !task.tick(&mut self.pal) {
                        self.gradual = None;
                    }
                }
                if skip && self.scene != Scene::Run {
                    self.skip_to_run();
                } else {
                    // `Task_TitleScreenMain`'s scene.
                    match self.scene {
                        Scene::Init => self.scene_init(),
                        Scene::FlashSprite => self.scene_flash_sprite(),
                        Scene::FadeIn => self.scene_fade_in(),
                        Scene::Run => self.run = true,
                    }
                }
                // `CB2_TitleScreenRun`'s own tail. (It only runs once the
                // callback has changed over, i.e. after case 2.)
                self.fade.update(&mut self.pal);
            }
        }
    }

    /// The blend the settled plate is drawn under, once `ShowBg(0)` has the
    /// whole backdrop fading in from the sweeps' colour — and the full plate
    /// once `y` has walked back to 0, which is the ROM's own fade ending with
    /// the palette buffer holding the loaded colours. `None` before then.
    fn plate_blend(&self) -> Option<(i32, u16)> {
        self.plate.then_some((self.fade.y, RGB_SWEEP))
    }

    /// `SetTitleScreenScene_Init` (src/title_screen.c:472-492): BG0 off — the
    /// logo comes back at the end of the intro — BG1 to BG3 on, and the
    /// scanline effect armed on the flash's own buffer.
    fn scene_init(&mut self) {
        self.scanlines = [0; 160];
        self.set_scene(Scene::FlashSprite);
    }

    /// `SetTitleScreenScene_FlashSprite` (src/title_screen.c:494-518): a band
    /// of lighten — one `BLDY` value a scanline, peaking at 16 and falling to
    /// nothing sixteen rows either side — walks four rows up the screen a
    /// frame until it leaves, lighting BG1's coverage whatever its colour.
    fn scene_flash_sprite(&mut self) {
        match self.state {
            0 => {
                self.lighten_bg1 = true;
                self.timer = 128;
                self.update_scanline_buffer(self.timer);
                self.state += 1;
            }
            1 => {
                self.timer -= 4;
                self.update_scanline_buffer(self.timer);
                if self.timer < 0 {
                    self.state += 1;
                }
            }
            _ => {
                // `SetGpuReg(REG_OFFSET_BLDCNT, 0)`: the flash is over.
                self.lighten_bg1 = false;
                self.set_scene(Scene::FadeIn);
            }
        }
    }

    /// `UpdateScanlineEffectRegBuffer` (src/title_screen.c:865-893): the
    /// buffer becomes a triangular pulse around `y` — 16 at the centre, the
    /// loop then writing 15 minus the distance over it — and 0 beyond.
    fn update_scanline_buffer(&mut self, y: i32) {
        if y >= 0 && y < 160 {
            self.scanlines[y as usize] = 16;
        }
        for i in 0..16 {
            let v = (15 - i) as u8;
            if y + i >= 0 && y + i < 160 {
                self.scanlines[(y + i) as usize] = v;
            }
            if y - i >= 0 && y - i < 160 {
                self.scanlines[(y - i) as usize] = v;
            }
        }
        for i in (y + 16).max(0)..160 {
            self.scanlines[i as usize] = 0;
        }
        let mut i = y - 16;
        while i >= 0 {
            self.scanlines[i as usize] = 0;
            i -= 1;
        }
    }

    /// `SetTitleScreenScene_FadeIn` (src/title_screen.c:521-604): the ten-state
    /// intro — `data[2]` is its little timer.
    fn scene_fade_in(&mut self) {
        match self.state {
            0 => {
                self.timer = 0;
                self.state += 1;
            }
            1 => {
                self.timer += 1;
                if self.timer > 10 {
                    // The box art's palette is greyed and faded back in from
                    // black — a slow fade (delay 9).
                    self.pal.tint_gray_scale2();
                    self.fade.begin(&mut self.pal, BOX_ART_PALETTE, 9, 16, 0, RGB_BLACK);
                    self.state += 1;
                }
            }
            2 => {
                if !self.fade.active {
                    self.timer = 0;
                    self.state += 1;
                }
            }
            3 => {
                self.timer += 1;
                if self.timer > 36 {
                    // The first sweep: the palette runs to the light grey in
                    // four big steps and back, a tick a frame.
                    self.gradual = Some(Gradual::new(-4, 1, 16, RGB_SWEEP));
                    self.gradual.as_mut().unwrap().tick(&mut self.pal);
                    self.timer = 0;
                    self.state += 1;
                }
            }
            4 => {
                if self.gradual.is_none() {
                    self.gradual = Some(Gradual::new(-4, 15, 0, RGB_SWEEP));
                    self.gradual.as_mut().unwrap().tick(&mut self.pal);
                    self.state += 1;
                }
            }
            5 => {
                self.timer += 1;
                if self.timer > 20 {
                    self.gradual = Some(Gradual::new(-4, 1, 16, RGB_SWEEP));
                    self.gradual.as_mut().unwrap().tick(&mut self.pal);
                    self.timer = 0;
                    self.state += 1;
                }
            }
            6 => {
                if self.gradual.is_none() {
                    self.gradual = Some(Gradual::new(-4, 15, 0, RGB_SWEEP));
                    self.gradual.as_mut().unwrap().tick(&mut self.pal);
                    self.state += 1;
                }
            }
            7 => {
                self.timer += 1;
                if self.timer > 20 {
                    // The third sweep is the slow one: three frames a step.
                    self.gradual = Some(Gradual::new(-3, 0, 16, RGB_SWEEP));
                    self.gradual.as_mut().unwrap().tick(&mut self.pal);
                    self.timer = 0;
                    self.state += 1;
                }
            }
            8 => {
                if self.gradual.is_none() {
                    // The blank sprite's palette, the whole backdrop blended
                    // to the sweep's colour and faded back in, BG0 shown
                    // again, the box art's own colours restored, and the box
                    // art's own fast fade (delay 1, from 15). The port's
                    // settled plate covers every layer but BG1, so from here
                    // it draws that plate under the same fade instead of the
                    // one layer.
                    self.pal.blend(16, RGB_SWEEP);
                    self.plate = true;
                    // `(PALETTES_BG & ~(1 << 13) & ~(1 << 14) & ~(1 << 15)) |
                    // (0x10000 << CreateBlankSprite())`: every BG slot but the
                    // box art's and the two background layers', plus the blank
                    // sprite's own OBJ palette — which the port has no buffer
                    // for, so its index is left at zero.
                    let slots = PALETTES_BG & !(1 << 13) & !(1 << 14) & !(1 << 15);
                    self.fade
                        .begin(&mut self.pal, slots | (0x10000 << 0), 1, 16, 0, RGB_SWEEP);
                    self.gradual = Some(Gradual::new(1, 15, 0, RGB_SWEEP));
                    self.state += 1;
                }
            }
            9 => {
                if self.gradual.is_none() && !self.fade.active {
                    self.set_scene(Scene::Run);
                }
            }
            _ => {}
        }
    }

    fn set_scene(&mut self, scene: Scene) {
        self.state = 0;
        self.scene = scene;
    }

    /// `Task_TitleScreenMain`'s button skip (src/title_screen.c:453-462):
    /// `ScheduleStopScanlineEffect`, `LoadMainTitleScreenPalsAndResetBgs`,
    /// `SetPalOnOrCreateBlankSprite` and `SetTitleScreenScene(…, RUN)`, all on
    /// the frame the button lands. The port's own copy of the palettes is the
    /// box art's alone — every other layer arrives with the settled plate —
    /// so this is the flash off, the sweeps dropped and the plate's colours
    /// straight up.
    fn skip_to_run(&mut self) {
        self.lighten_bg1 = false;
        self.scanlines = [0; 160];
        self.gradual = None;
        self.fade = PaletteFade::new();
        self.pal.faded = self.pal.unfaded;
        self.plate = true;
        self.run = true;
    }

    /// The blend the settled plate is showing, from the frame's own snapshot:
    /// `None` while the startup still owns the screen.
    fn plate_blend_visible(&self) -> Option<(i32, u16)> {
        self.visible.plate
    }

    /// The startup's own frame: black with BG1 on it — the flash's scanline
    /// lighten while it is up, the box art's own palette otherwise. Every
    /// other layer's palette is still the black the screen started from.
    fn draw(&self, fb: &mut FrameBuffer) {
        fb.clear(Rgba::BLACK);
        for y in 0..GBA_SCREEN_HEIGHT as usize {
            let evy = self.visible.scanlines[y] as u32;
            for x in 0..GBA_SCREEN_WIDTH as usize {
                let pixel = BOX_ART[y * GBA_SCREEN_WIDTH as usize + x];
                if pixel == 0 {
                    continue;
                }
                let color = if self.visible.lighten_bg1 {
                    // `BLDCNT_TGT1_BG1 | BLDCNT_EFFECT_LIGHTEN`: the layer's
                    // palette is black, so the scanline's own `BLDY` is all
                    // the pixel shows.
                    let v = ((255 * evy) >> 4) as u8;
                    Rgba::new(v, v, v, 255)
                } else {
                    expand_5bit(self.visible.box_art[(pixel - 1) as usize])
                };
                fb.set_pixel(x as u32, y as u32, color);
            }
        }
    }
}

/// A 5-bit channel as the ROM's own output has it (mgba's expansion, which is
/// how the port's baked plates are stored too).
fn expand_5bit(color: u16) -> Rgba {
    let mut out = [0u8; 3];
    for (i, shift) in [0, 5, 10].iter().enumerate() {
        let v = ((color >> shift) & 31) as u8;
        out[i] = (v << 3) | (v >> 2);
    }
    Rgba::new(out[0], out[1], out[2], 255)
}

impl TitleScreen {
    pub fn new(mut game: FireRedGame) -> Self {
        // The set piece's own monster cry (`PlayCry_Normal(TITLE_SPECIES, 0)`,
        // src/title_screen.c:708-716; `TITLE_SPECIES` is CHARIZARD in FireRed,
        // src/title_screen.c:31). `MUS_TITLE` is the startup's own cue
        // (`m4aSongNumStart(MUS_TITLE)`, src/title_screen.c:389).
        game.sfx
            .cry("CHARIZARD", firered_data::cries::CryMode::Normal, 0);
        let has_save = crate::storage::has_save();
        Self {
            game,
            cursor: 0,
            has_save,
            started: false,
            menu_open: false,
            frame: 0,
            startup: Startup::new(),
            rng: 30840,
            spawn_timer: 0,
            spawn_delay: 0,
            spawn_offset: 0,
            embers: Vec::new(),
        }
    }

    /// The startup's own frame, while it lasts (the ROM's
    /// `CB2_InitTitleScreen` → `Task_TitleScreenMain`).
    pub fn startup_running(&self) -> bool {
        !self.startup.run
    }

    /// TitleScreen_rand: ISO_RANDOMIZE1 LCG, high 16 bits.
    fn title_rand(&mut self) -> u32 {
        self.rng = self.rng.wrapping_mul(1103515245).wrapping_add(24691);
        self.rng >> 16
    }

    /// Task_FlameSpawner case 1: one spawn burst every `spawn_delay`
    /// frames (0 on the first call — the decomp's tDelay starts at 0),
    /// a lead flame at a random column plus 15 followers on the
    /// sFlameXPositions grid, ~50% of leads suppressed (blank flames).
    fn spawn_ember_burst(&mut self) {
        self.title_rand(); // advanced and discarded, as in the decomp
        self.spawn_delay = 18;
        let mut vx = (self.title_rand() % 4) as i32 - 2;
        let mut vy = (self.title_rand() % 8) as i32 - 16;
        let y = (self.title_rand() % 3 + 116) as i32;
        let x = (self.title_rand() % 240) as i32;
        if self.title_rand() % 16 >= 8 {
            self.embers.push(TitleEmber { sx: x * 16, sy: y * 16, vx, vy, age: 0 });
        }
        for &dx in &FLAME_X_POSITIONS {
            self.embers.push(TitleEmber {
                sx: (self.spawn_offset as i32 + dx as i32) * 16,
                sy: y * 16,
                vx,
                vy,
                age: 0,
            });
            vx = (self.title_rand() % 4) as i32 - 2;
            vy = (self.title_rand() % 8) as i32 - 16;
        }
        self.spawn_offset = (self.spawn_offset + 1) % 4;
    }

    /// SpriteCallback_TitleScreenFlame + anim aging.
    fn update_embers(&mut self) {
        for e in &mut self.embers {
            e.age += 1;
            e.sx -= e.vx;
            e.sy += e.vy;
        }
        self.embers.retain(|e| {
            e.age < EMBER_LIFE
                && (e.sx >> 4) >= -8
                && (e.sy >> 4) >= 16
                && (e.sy >> 4) <= 200
        });
    }
}

impl TitleScreen {
    /// Advance one GB frame: the startup's own scenes until they hand over,
    /// then ember particles + menu flow until a menu entry starts the game,
    /// then the overworld takes over.
    pub fn update(&mut self, input: &InputState) {
        self.frame = self.frame.wrapping_add(1);
        if self.started {
            self.game.update(input);
            return;
        }
        if !self.startup.run {
            // `CB2_InitTitleScreen` and the scenes it hands to. The ROM's
            // `Task_TitleScreenMain` lets A/B/START cut the intro short — the
            // port's own menu input below does the same, one frame on.
            let skip = input.is_just_pressed(GbButton::A)
                || input.is_just_pressed(GbButton::B)
                || input.is_just_pressed(GbButton::Start);
            self.startup.tick(&mut self.game, skip);
            if !self.startup.run {
                return;
            }
        }
        if self.spawn_timer >= self.spawn_delay {
            self.spawn_timer = 0;
            self.spawn_ember_burst();
        }
        self.spawn_timer += 1;
        self.update_embers();
        if !self.has_save {
            // No save: START/A goes straight into the new game (the
            // original never shows a menu without a CONTINUE entry).
            if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::Start) {
                // Leaving the title fades its own music out:
                // `FadeOutBGM(4)` (src/title_screen.c:722-730).
                self.game.sfx.fade_music(4, false);
                self.game.start_intro();
                self.started = true;
            }
            return;
        }
        if !self.menu_open {
            // Title art + steady PRESS START. START/A opens the full-screen
            // CONTINUE/NEW GAME page (decomp Task_TitleScreen menu).
            if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::Start) {
                self.menu_open = true;
                self.cursor = 0; // CONTINUE preselected
            }
            return;
        }
        if input.is_just_pressed(GbButton::B) {
            self.menu_open = false;
            return;
        }
        let entries = if self.has_save { 2 } else { 1 };
        if input.is_just_pressed(GbButton::Up) || input.is_just_pressed(GbButton::Down) {
            self.cursor = (self.cursor + 1) % entries;
        }
        if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::Start) {
            if self.cursor == 0 {
                // CONTINUE: carry the saved state into the overworld.
                match crate::storage::read_save() {
                    Some(Ok(raw)) => match firered_data::SaveState::from_json(&raw) {
                        Ok(state) => {
                            self.game.load_save(&state);
                            self.started = true;
                            return;
                        }
                        Err(e) => {
                            log::error!("save invalid: {e}");
                        }
                    },
                    Some(Err(e)) => {
                        log::error!("save unreadable: {e}");
                    }
                    None => {
                        log::warn!("CONTINUE with no save present");
                    }
                }
            }
            // NEW GAME (or a failed CONTINUE load): the intro runs first;
            // the bedroom loads when it ends.
            self.game.start_intro();
            self.started = true;
        }
    }

    /// Draw the current screen: the startup's own frames while they last, then
    /// title plate + embers, the CONTINUE/NEW GAME menu page, or the live game
    /// once started.
    pub fn draw(&mut self, fb: &mut FrameBuffer) {
        if self.started {
            self.game.draw(fb);
            return;
        }
        if let Some((y, color)) = self.startup.plate_blend_visible() {
            // `ShowBg(0)` is behind us: every layer is coming up under the
            // startup's own fade, which the settled plate is drawn through
            // (`y` walks back to 0, leaving the plate untinted).
            self.draw_settled(fb, y, color);
            return;
        }
        self.startup.draw(fb);
    }

    /// The settled title: the plate, its embers, and — while the startup's
    /// whole-backdrop fade is still running — the fade's own blend.
    fn draw_settled(&mut self, fb: &mut FrameBuffer, fade_y: i32, fade_color: u16) {
        // Baked static title plate: the full original frame (wordmark,
        // FIRERED VERSION banner, Charizard art, flower field, PRESS START,
        // copyright bar) median-composited from 9 real ROM frames so no
        // drifting ember is frozen into it (M359).
        const BG: &[u8] = include_bytes!("../../../assets/title_screen.bin");
        blit_rgba(
            fb,
            BG,
            GBA_SCREEN_WIDTH as usize,
            GBA_SCREEN_HEIGHT as usize,
            0,
            0,
        );

        // Drifting ember particles (the ROM's flame field), drawn over the
        // plate exactly like the decomp's OBJ layer.
        const FL: &[u8] = include_bytes!("../../../assets/title_flames.bin");
        const S: usize = 16;
        for e in &self.embers {
            let (gx, gy) = (e.sx >> 4, e.sy >> 4);
            let mut fi = 0usize;
            for (i, start) in EMBER_ANIM_START.iter().enumerate() {
                if e.age >= *start {
                    fi = i;
                }
            }
            let base = fi * S * S * 4;
            for py in 0..S {
                for px in 0..S {
                    let si = base + (py * S + px) * 4;
                    if FL[si + 3] != 0 {
                        let dx = gx + px as i32;
                        let dy = gy + py as i32;
                        if dx >= 0
                            && dy >= 0
                            && dx < GBA_SCREEN_WIDTH as i32
                            && dy < GBA_SCREEN_HEIGHT as i32
                        {
                            fb.set_pixel(
                                dx as u32,
                                dy as u32,
                                Rgba::new(FL[si], FL[si + 1], FL[si + 2], 255),
                            );
                        }
                    }
                }
            }
        }

        if self.menu_open {
            // Full-screen menu page, captured from the original: the
            // CONTINUE page carries the save summary panel, the NEW GAME
            // page the gray button — selection is the page styling itself.
            let page = if self.cursor == 0 {
                include_bytes!("../../../assets/title_menu_continue.bin")
            } else {
                include_bytes!("../../../assets/title_menu_new.bin")
            };
            blit_rgba(
                fb,
                page,
                GBA_SCREEN_WIDTH as usize,
                GBA_SCREEN_HEIGHT as usize,
                0,
                0,
            );
        }

        if fade_y > 0 {
            // The startup's whole-backdrop fade (`BeginNormalPaletteFade(…,
            // 1, 16, 0, RGB(30, 30, 31))`) still running: every layer's
            // palette is that many sixteenths of the way to the colour, so
            // the plate is too.
            for px in fb.data.chunks_exact_mut(4) {
                let color = ((px[0] >> 3) as u16) | (((px[1] >> 3) as u16) << 5) | (((px[2] >> 3) as u16) << 10);
                let blended = blend_entry(color, fade_color, fade_y);
                for (i, shift) in [0, 5, 10].iter().enumerate() {
                    let v = ((blended >> shift) & 31) as u8;
                    px[i] = (v << 3) | (v >> 2);
                }
            }
        }
    }
}

/// Blit an opaque RGBA buffer 1:1 into the frame buffer.
fn blit_rgba(fb: &mut FrameBuffer, data: &[u8], w: usize, h: usize, ox: usize, oy: usize) {
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) * 4;
            let px = ox + x;
            let py = oy + y;
            if px < GBA_SCREEN_WIDTH as usize && py < GBA_SCREEN_HEIGHT as usize {
                fb.set_pixel(px as u32, py as u32, Rgba::new(data[i], data[i + 1], data[i + 2], 255));
            }
        }
    }
}

// The native window loop drives TitleScreen through
// `dotzuki_renderer::window::run`; the module does not exist on wasm32, so
// the impl is native-only and the web crate forwards its own
// `dotzuki_web::GameLoop` to the inherent `update`/`draw` above.
#[cfg(not(target_arch = "wasm32"))]
impl GameLoop for TitleScreen {
    type Fb = FrameBuffer;

    fn update(&mut self, input: &InputState) {
        TitleScreen::update(self, input)
    }

    fn draw(&mut self, fb: &mut FrameBuffer) {
        TitleScreen::draw(self, fb)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The centre of the flash's scanline band, or `None` when it is off the
    /// screen.
    fn band_centre(scanlines: &[u8; 160]) -> Option<i32> {
        let peak = scanlines.iter().copied().max().unwrap_or(0);
        (peak > 0).then(|| scanlines.iter().position(|v| *v == peak).unwrap() as i32)
    }

    /// One tick of the startup, with the game the ROM's own callbacks would
    /// have.
    fn tick(s: &mut Startup, g: &mut FireRedGame) {
        s.tick(g, false);
    }

    /// The startup's beats, tick for tick. The numbers are the ROM's own,
    /// measured through `scripts/title_compare.py`: the flash's first filled
    /// frame is boot 1465 (its band centred on row 128, walking up four rows a
    /// frame), the box art's grey lands on 1598, and the screen's own beats
    /// follow `SetTitleScreenScene_FadeIn`'s ten states.
    ///
    /// The ROM's writes reach the screen a frame after the tick that makes
    /// them, and so do the port's: a *visible* reading taken before tick `i`
    /// is the frame `1458 + i`, a palette or state reading the frame
    /// `1459 + i`.
    #[test]
    fn the_title_startup_runs_the_rom_beats() {
        let mut g = FireRedGame::new("PalletTown").unwrap();
        let mut s = Startup::new();
        let mut flash = Vec::new();
        let mut grey_steps = Vec::new();
        let mut beats = Vec::new();
        // The screen's own palette starts cleared, as `CB2_InitTitleScreen`'s
        // first case leaves it.
        assert!(s.pal.faded.iter().all(|c| *c == 0), "the palette starts black");
        let mut seen_grey = *s.pal.faded.last().unwrap();
        let mut last = (s.init, s.scene, s.state);
        let mut run_at = None;
        for i in 0..400i32 {
            if s.visible.lighten_bg1 {
                flash.push((1458 + i, band_centre(&s.visible.scanlines)));
            }
            if *s.pal.faded.last().unwrap() != seen_grey {
                seen_grey = *s.pal.faded.last().unwrap();
                grey_steps.push((1459 + i, seen_grey));
            }
            if (s.init, s.scene, s.state) != last {
                last = (s.init, s.scene, s.state);
                beats.push((1459 + i, s.init, s.scene, s.state));
            }
            if s.run {
                run_at = Some(1459 + i);
                break;
            }
            tick(&mut s, &mut g);
        }
        // The flash: BG1's coverage, lit by a band whose centre starts at row
        // 128 and leaves the screen 34 ticks later.
        assert_eq!(flash.len(), 34, "the band is up for 34 frames");
        for (n, (frame, centre)) in flash.iter().enumerate() {
            assert_eq!(*frame, 1465 + n as i32, "one frame a step");
            // Four rows a step, clamped once the band runs off the screen's
            // top (`UpdateScanlineEffectRegBuffer`'s own negative `y`).
            assert_eq!(*centre, Some((128 - 4 * n as i32).max(0)), "four rows a step");
        }
        // The grey: `TintPalette_GrayScale2` then `BeginNormalPaletteFade(…,
        // 9, 16, 0, RGB_BLACK)`, whose walk takes a step every eleven frames
        // and lands the box art's full `RGB2(16, 16, 16)` on 1598. The last
        // entry of the palette is the tint's 31 — `31 - ceil(31y/16)` for the
        // walk's `y` = 14, 12, …, 0.
        let frames: Vec<i32> = grey_steps.iter().map(|(f, _)| *f).collect();
        // The first thing the palette shows is the fade: `DmaFill16(3, 0,
        // PLTT, …)` and case 2's own `BlendPalettes(PALETTES_BG, 16,
        // RGB_BLACK)` both leave it black.
        assert_eq!(
            &frames[..8],
            &[1521, 1532, 1543, 1554, 1565, 1576, 1587, 1598],
            "eleven frames a step"
        );
        let want: Vec<u16> = [14, 12, 10, 8, 6, 4, 2, 0]
            .iter()
            .map(|y| blend_entry(grey_color(31), RGB_BLACK, *y))
            .collect();
        let got: Vec<u16> = grey_steps[..8].iter().map(|(_, v)| *v).collect();
        assert_eq!(got, want, "the fade's own coefficients");
        assert_eq!(frames[8], 1642, "…and the first sweep's own blend");
        // The scene machine, on the frames the port draws its states on.
        let at = |init: u32, scene: Scene, state: u32| {
            beats.iter()
                .find(|(_, i, s, t)| *i == init && *s == scene && *t == state)
                .map(|(f, ..)| *f)
        };
        assert_eq!(at(2, Scene::Init, 0), Some(1461), "the tile copies are in flight");
        assert_eq!(at(3, Scene::Init, 0), Some(1463), "case 2 lands the black screen");
        assert_eq!(at(3, Scene::FlashSprite, 0), Some(1464), "the init scene hands to the flash");
        assert_eq!(at(3, Scene::FlashSprite, 1), Some(1465), "…whose band starts on 1465");
        assert_eq!(at(3, Scene::FadeIn, 0), Some(1499), "the flash is over on 1499");
        assert_eq!(at(3, Scene::FadeIn, 1), Some(1500), "the timer starts");
        assert_eq!(at(3, Scene::FadeIn, 2), Some(1511), "the grey and the fade on 1511");
        assert_eq!(at(3, Scene::FadeIn, 3), Some(1605), "the fade is over on 1605");
        assert_eq!(at(3, Scene::FadeIn, 4), Some(1642), "the first sweep's way back");
        assert_eq!(at(3, Scene::FadeIn, 5), Some(1645), "the second wait");
        assert_eq!(at(3, Scene::FadeIn, 6), Some(1666), "the second sweep");
        assert_eq!(at(3, Scene::FadeIn, 7), Some(1669), "the third wait");
        assert_eq!(at(3, Scene::FadeIn, 8), Some(1690), "the third sweep");
        assert_eq!(at(3, Scene::FadeIn, 9), Some(1694), "`ShowBg(0)`: the backdrop comes up");
        assert_eq!(at(3, Scene::Run, 0), Some(1726), "`TITLESCREENSCENE_RUN` on 1726");
    }

    /// The flash's own frame: BG1's coverage under a scanline lighten — black's
    /// palette lightened by the row's `BLDY`, which is the triangular band
    /// `UpdateScanlineEffectRegBuffer` writes.
    #[test]
    fn the_flash_lights_the_band_only() {
        let mut g = FireRedGame::new("PalletTown").unwrap();
        let mut s = Startup::new();
        // Six ticks in, the seventh's snapshot is the frame the ROM fills
        // first (boot 1465): the band centred on row 128.
        for _ in 0..7 {
            tick(&mut s, &mut g);
        }
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(GBA_SCREEN_WIDTH, GBA_SCREEN_HEIGHT),
            Rgba::BLACK,
        );
        s.draw(&mut fb);
        let lit = |x: u32, y: u32| fb.get_pixel(x, y).unwrap();
        // The band's own rows, x=200 being inside BG1's coverage there: 15
        // sixteenths of white at the centre row (the pulse's peak is written
        // 15 by the loop's first step), 1 at its outer row, nothing beyond.
        assert_eq!(lit(200, 128), Rgba::new(239, 239, 239, 255), "the centre row");
        assert_eq!(lit(200, 114), Rgba::new(15, 15, 15, 255), "its outer row");
        assert_eq!(lit(200, 113), Rgba::BLACK, "nothing beyond it");
        assert_eq!(lit(10, 128), Rgba::BLACK, "and only where BG1 covers");
    }
}
