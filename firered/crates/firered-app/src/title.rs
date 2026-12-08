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
use firered_data::{GBA_SCREEN_HEIGHT, GBA_SCREEN_WIDTH, SaveState};
use dotzuki_renderer::input::{GbButton, InputState};
#[cfg(all(feature = "desktop", not(target_arch = "wasm32")))]
use dotzuki_renderer::window::GameLoop;

/// Title screen wrapper: NEW GAME / CONTINUE, then hands control to the
/// overworld (decomp main menu NEW GAME + continue).
///
/// The screen's own startup (`CB2_InitTitleScreen` → `Task_TitleScreenMain`'s
/// scenes) runs first: [`Startup`] replays it frame for frame, and the settled
/// title below only takes the field once the startup reaches
/// `TITLESCREENSCENE_RUN`.
pub struct TitleScreen {
    game: Box<FireRedGame>,
    started: bool,
    frame: u32,
    /// `CB2_InitTitleScreen` and the startup's own scenes, then the settled
    /// title.
    startup: Box<Startup>,
    /// Title ember particles (Task_FlameSpawner port).
    rng: u32,
    spawn_timer: u32,
    spawn_delay: u32,
    /// `Task_FlameSpawner`'s state 0 has run: it seeds the task's own RNG
    /// (`TitleScreen_srand(taskId, 3, 30840)`, which the port's `rng` already
    /// sits on) and spawns nothing, so the field's first burst is the *next*
    /// tick's.
    spawn_seeded: bool,
    spawn_offset: u32,
    embers: Vec<TitleEmber>,
    /// The embers as the frame being drawn sees them: an OBJ sprite reaches the
    /// screen a frame after the callback that made or moved it (`LoadOam`
    /// runs at the VBlank, before the frame's own updates), the same lag the
    /// BG layers' buffers have.
    drawn_embers: Vec<TitleEmber>,
    /// `Task_TitleScreen_BlinkPressStart`, made with the run scene.
    blink: Option<BlinkPressStart>,
    /// `CreateSlashSprite`'s own sprite, made with the run scene too.
    slash: Slash,
    /// The slash as the frame being drawn sees it (the same one-frame OAM lag
    /// `drawn_embers` has).
    drawn_slash: Slash,
    /// `TITLESCREENSCENE_CRY`：按 A/START 之后那一拍。
    cry: Option<Box<CryScene>>,
    /// `TITLESCREENSCENE_RESTART`：计时任务到点之后的五格（`SetTitleScreenScene_Restart`）。
    restart: Option<RestartScene>,
    /// `Task_TitleScreenTimer` 的 `data[0]`（`sTitleScreenTimerTaskId != TASK_NONE`
    /// 时每帧 +1 —— 见 [`TITLE_TIMER_FRAMES`]）。
    timer: u32,
    /// 计时任务还在（`sTitleScreenTimerTaskId != TASK_NONE`）。`CB2_InitTitleScreen`
    /// 的 case 0 把它清掉、case 2 再造一个；到 2700 它自己把 id 清掉。
    timer_alive: bool,
    /// RESTART 的 case 4 已经落下：屏幕该交给开机链了（调用方看
    /// [`TitleScreen::take_boot_restart`]）。
    boot_restart: bool,
    /// `CB2_InitMainMenu`：CRY 演完之后的主菜单。
    menu: Option<Box<crate::main_menu::MainMenu>>,
    /// Direct Continue holds the faded menu until the saved map's field callback.
    continue_load: Option<(Box<SaveState>, u8)>,
    /// CB2_MysteryGift owns the loaded save and its native menu independently
    /// of the fresh overworld retained by TitleScreen.
    mystery_gift: Option<Box<crate::mystery_gift_menu::MysteryGiftMenu>>,
    /// `CB2_SaveClearScreen_Init` (`src/clear_save_data_screen.c`): `Up + Select + B`.
    clear_save: Option<Box<crate::clear_save_screen::ClearSaveScreen>>,
    /// 菜单交棒之后还画菜单的那一帧（帧号 ≤ 它的都画菜单）：`StartNewGameScene`
    /// 只是换了回调，画面上的 VRAM/调色板是下一帧才变的。
    menu_draw_until: u32,
}

/// `Task_TitleScreen_BlinkPressStart` (src/title_screen.c:815-857): sixty
/// frames lit and thirty black, the text flipped by overwriting palette slot
/// 15's entries 1-5 — with the text's own colours, or `BackgroundPals[6]`.
#[derive(Default)]
struct BlinkPressStart {
    /// `data[0]`.
    counter: i32,
    /// `data[1]`: the phase, which also picks the period.
    phase: bool,
    /// `data[15]`（`:859-863`）：CRY 与 RESTART 各自在淡出开始那一格打上它。
    end_signal: bool,
    /// `data[14]`：淡出进行中看到 `data[15]` 就置上，等淡出结束自毁（:819-822）。
    ending: bool,
}

/// `SpriteCallback_Slash` (src/title_screen.c:1245-1281): the 64x64 sprite
/// `CreateSlashSprite` parks at (-32, 27) and leaves alone for 540 frames.
///
/// It is never *drawn*: its OAM mode is `ST_OAM_OBJ_WINDOW`, and
/// `SetGpuRegsForTitleScreenRun` turns the OBJ window on. The window is what
/// the run scene's `WINOUT` uses — `WINOUT_WIN01_*` outside it has no
/// colour-effect bit, `WINOUT_WINOBJ_ALL` inside has — so `BLDCNT`'s
/// `TGT1_BG0 | LIGHTEN`, `BLDY` 13, lights the wordmark only where the slash
/// is. Its sweep is what the run scene's own "slash" looks like.
#[derive(Clone, Copy)]
struct Slash {
    /// The sprite's own position: the box's *centre* (a 64x64 square's
    /// `centerToCornerVec` is (-32, -32)).
    x: i32,
    y: i32,
    /// `sTimer`.
    timer: i32,
    /// `sState`: 0 waiting, 1 sweeping, 2 deactivated.
    state: u32,
    /// `invisible`.
    invisible: bool,
    /// `sDeactivate` —— `DeactivateSlashSprite`（src/title_screen.c:1256-1260）
    /// 打的那一笔：精灵回调下一次跑的时候就把自己停掉（state 0 当场停、state 1
    /// 等这一轮扫完）。
    deactivate: bool,
}

/// `sSlash_Gfx` (`graphics/title_screen/slash.png`): the window's mask, one
/// byte a pixel, 1 where the sprite has a pixel.
const SLASH_MASK: &[u8] = include_bytes!("../../../assets/title_slash_mask.bin");

impl Slash {
    fn new() -> Self {
        Self {
            x: -32,
            y: 27,
            timer: 540,
            state: 0,
            invisible: false,
            deactivate: false,
        }
    }

    /// `DeactivateSlashSprite`（src/title_screen.c:1256-1260）。
    fn deactivate(&mut self) {
        self.deactivate = true;
    }

    /// "这个窗口精灵已经停用了"。原作的检查写成了双重否定：`IsSlashSpriteDeactivated`
    /// （src/title_screen.c:1262-1268）返回的是 `sState ^ 2`，也就是 **sState != 2
    /// 时返回 TRUE** —— 名字和返回值反着来；`SetTitleScreenScene_Cry` 那句
    /// `else if (!IsSlashSpriteDeactivated(id))` 要的正是"sState == 2"。port 这边
    /// 用直白的读法：停用 = `sState == 2`。（精灵不在时原作返回 FALSE，于是
    /// `!…` 为真、CRY 照样往下走；port 的精灵一直在，用不上那一支。）
    fn is_deactivated(&self) -> bool {
        self.state == 2
    }

    /// SpriteCallback_Slash. `CreateSprite` leaves `invisible` clear, and the
    /// parked sprite is off screen anyway — its box is x -64..-1 until the
    /// timer runs out.
    fn tick(&mut self) {
        match self.state {
            0 => {
                // 停用**不是**当场 return：这一格下面照样走 timer，原作也是
                // 这样写的（`sDeactivate` 那段后面没有 break，src/title_screen.c:
                // 1270-1285）。
                if self.deactivate {
                    self.invisible = true;
                    self.state = 2;
                }
                self.timer -= 1;
                if self.timer == 0 {
                    self.invisible = false;
                    self.state = 1;
                }
            }
            1 => {
                self.x += 9;
                if self.x == 67 {
                    self.y -= 7;
                }
                if self.x == 148 {
                    self.y += 7;
                }
                if self.x > GBA_SCREEN_WIDTH as i32 + 32 {
                    self.invisible = true;
                    if self.deactivate {
                        self.state = 2;
                    } else {
                        self.x = -32;
                        self.timer = 540;
                        self.state = 0;
                    }
                }
            }
            // `sState` 2：停用之后回调什么也不做。
            _ => {}
        }
    }

    /// Whether the window covers this screen pixel: the mask's own pixel, in
    /// a 64x64 box centred on the sprite's position.
    #[inline(always)]
    fn covers(&self, x: i32, y: i32) -> bool {
        if self.invisible {
            return false;
        }
        let (rx, ry) = (x - (self.x - 32), y - (self.y - 32));
        if !(0..64).contains(&rx) || !(0..64).contains(&ry) {
            return false;
        }
        SLASH_MASK[(ry * 64 + rx) as usize] != 0
    }
}

/// `BLDCNT_EFFECT_LIGHTEN` at `BLDY` = `evy`: every channel rises by `evy`/16
/// of its distance to white. The registers carry five bits but the increment
/// is not snapped to them — the ROM's own pixels are the eight-bit result
/// (`lighten(0) = 207` at `BLDY` 13).
#[inline(always)]
fn lighten(c: Rgba, evy: u32) -> Rgba {
    let ch = |v: u8| {
        let v = v as u32;
        (v + (((255 - v) * evy) >> 4)) as u8
    };
    Rgba::new(ch(c.r), ch(c.g), ch(c.b), 255)
}

/// `BLDCNT_EFFECT_DARKEN` at `BLDY` = `evy` —— 主菜单窗口外那层压暗
/// （`Task_SetWin0BldRegsAndCheckSaveFile` 的 `BLDY = 7`，src/main_menu.c:231）。
///
/// 三个通道的算法**不一样**，这是 mGBA 的实现细节
/// （src/gba/renderers/software-private.h:250-273，`_darken`：掩码是 0xFF/0xFF00/
/// 0xFF0000 的 32bit `mColor` 分支）：R 是 `a - (a*y)/16` 就地算，G/B 先把
/// 通道抬到高位再整除，于是等于 `floor(c*9/16)` —— R 用 floor(7c/16) 减、
/// G/B 用 floor(9c/16)，两者的差只在余数上，但真机像素就是这么差一格。
/// 真人真事：`(140,140,206)` 在 `BLDY = 7` 下是 `(79,78,115)`（R 79、G 78），
/// `(255,255,255)` 是 `(144,143,143)`（ROM 主菜单首帧的整屏色，见
/// docs/regression-m851）。
#[inline(always)]
pub(crate) fn darken(c: Rgba, evy: u32) -> Rgba {
    let r = {
        let v = c.r as u32;
        v - ((v * evy) >> 4)
    };
    let gb = |v: u8| ((v as u32) * (16 - evy)) >> 4;
    Rgba::new(r as u8, gb(c.g) as u8, gb(c.b) as u8, 255)
}

/// One drifting ember on the title screen — the decomp's
/// SpriteCallback_TitleScreenFlame: fixed-point position (<<4), constant
/// velocity, ~57-frame life (the flame anim runs 3+6*9 frames).
///
/// `slot` is the `gSprites[]` entry it lives in, and it decides the sprite's
/// Z order: every flame's OAM priority is 3 (`sOamData_FlameOrLeaf`), so the
/// OAM buffer keeps them in slot order and the *lowest* slot is drawn first
/// (under the others). `CreateSprite` hands out the **lowest free** slot and
/// `DestroySprite` frees it again (`src/sprite.c`), so the order is not the
/// creation order — a burst can land in slots an older burst just left.
///
/// `blank` is `data[6]` = 0: `CreateFlameSprite` then used
/// `sSpriteTemplate_BlankFlame`, whose tiles (`blank_flames.4bpp`) are all
/// zero — a sprite that is really there (it takes a slot, moves, ages) and
/// never draws a pixel. The port keeps it for the slot bookkeeping only.
#[derive(Clone, Copy)]
struct TitleEmber {
    sx: i32,
    sy: i32,
    vx: i32,
    vy: i32,
    age: u32,
    slot: usize,
    blank: bool,
}

/// `MAX_SPRITES` (include/constants/... , src/sprite.c): the sprite array the
/// embers share with everything else on the screen.
const TITLE_SPRITES: usize = 64;
/// The two slots the title screen's *other* sprites hold: the blank sprite
/// `CreateBlankSprite` parks at (24,144) and the slash `CreateSlashSprite`.
/// Read out of the ROM's `gSprites` at boot 2300 (with the array's base at
/// 0x02020284 — the flames' first slot is 16 there): they sit in slots 14 and
/// 15, and every ember the ROM has ever made lives in 16..63.
const BLANK_SPRITE_SLOT: usize = 14;
const SLASH_SPRITE_SLOT: usize = 15;

/// Per-frame anim indices of sSpriteAnim_Flame (FIRERED): frame 0 for
/// 3 frames, then frames 1..9 for 6 frames each. `ANIMCMD_FRAME`'s duration
/// is stored as `duration - 1` and the frame only changes once the counter
/// has run out, so the frame whose command starts at age `n` is the one on
/// screen for ages `n + 1 ..` — the indices are the last age *before* the
/// frame, not the first age of it.
const EMBER_ANIM_START: [u32; 10] = [0, 3, 9, 15, 21, 27, 33, 39, 45, 51];
/// The sprite's own life: `ANIMCMD_END` after frame 9's six, so the last
/// frame it is on screen for is age 57.
const EMBER_LIFE: u32 = 57;
/// sFlameXPositions (title_screen.c) — the 15 follower spawn columns.
const FLAME_X_POSITIONS: [u32; 15] = [4, 16, 26, 32, 48, 200, 216, 224, 232, 60, 76, 92, 108, 128, 144];

/// `BG_PLTT_ID(13)`: the slot BG1's own palette lives in (its tilemap's bank,
/// src/title_screen.c:370) — the `1 << 13` the startup's fades all name.
const BOX_ART_PALETTE: u32 = 1 << 13;
/// The logo's run of slots: `13 * PLTT_SIZE_4BPP` (BG0 is 8bpp, so its palette
/// is the whole of slots 0-12).
const LOGO_PALETTE_SLOTS: u32 = 0x00001FFF;
/// `PALETTES_BG`.
const PALETTES_BG: u32 = 0x0000FFFF;
/// `RGB_BLACK`, and `RGB(30, 30, 31)` — the colour the sweeps blend toward.
pub(crate) const RGB_BLACK: u16 = 0;
/// `RGB_WHITE` —— `SetTitleScreenScene_Cry` 的白淡出目标（:724）。
pub(crate) const RGB_WHITE: u16 = 0x7FFF;
const RGB_SWEEP: u16 = 30 | (30 << 5) | (31 << 10);
/// `sBgTemplates`' screen size 0: the layers' own 32x32 tiles, 256 px wide (the
/// visible window is 240 of them, and BG2 scrolls through the rest).
const LAYER_W: usize = 256;

/// The four BG layers `CB2_InitTitleScreen` case 1 loads, one byte a pixel
/// (0 = the layer's transparent colour) at 256x160, plus the palettes the same
/// case loads into the slots their tilemaps name. Baked from the ROM's own
/// `graphics/title_screen/…` by `tools/firered-asset-converter`'s
/// `extract_title_layers`, which is where the two stale reference images are
/// noted.
#[repr(C, align(4))]
struct AlignedTitleLayer([u8; 40960]);

static BOX_ART_ALIGNED: AlignedTitleLayer =
    AlignedTitleLayer(*include_bytes!("../../../assets/title_box_art.bin"));
static COPY_ART_ALIGNED: AlignedTitleLayer =
    AlignedTitleLayer(*include_bytes!("../../../assets/title_copy_art.bin"));
static FIELD_ART_ALIGNED: AlignedTitleLayer =
    AlignedTitleLayer(*include_bytes!("../../../assets/title_field_art.bin"));
static LOGO_ART_ALIGNED: AlignedTitleLayer =
    AlignedTitleLayer(*include_bytes!("../../../assets/title_logo_art.bin"));

const BOX_ART: &[u8] = &BOX_ART_ALIGNED.0;
const BOX_ART_PAL: &[u8] = include_bytes!("../../../assets/title_box_pal.bin");
const COPY_ART: &[u8] = &COPY_ART_ALIGNED.0;
const FIELD_ART: &[u8] = &FIELD_ART_ALIGNED.0;
const LOGO_ART: &[u8] = &LOGO_ART_ALIGNED.0;
const LOGO_ART_PAL: &[u8] = include_bytes!("../../../assets/title_logo_pal.bin");
const BG_PAL: &[u8] = include_bytes!("../../../assets/title_bg_pal.bin");

/// `sRoundedDownGrayscaleMap` (src/palette.c:70-79): the thirty-two greys
/// `TintPalette_GrayScale2` snaps its result to.
const GRAYSCALE_MAP: [u8; 32] = [
    0, 0, 0, 0, 0, 5, 5, 5, 5, 5, 11, 11, 11, 11, 11, 16, 16, 16, 16, 16, 21, 21, 21, 21, 21, 27,
    27, 27, 27, 27, 31, 31,
];

/// `BlendPalette` (src/blend_palette.c:5-20): `coeff` sixteenths of the way
/// from the unfaded colour to `color`, channel by channel. The ROM's channels
/// are `s8`s, so the difference is signed and its `>> 4` floors a negative one.
#[inline(always)]
pub(crate) fn blend_entry(src: u16, color: u16, coeff: i32) -> u16 {
    let mut out = 0u16;
    for shift in [0, 5, 10] {
        let c = ((src >> shift) & 31) as i32;
        let t = ((color >> shift) & 31) as i32;
        out |= (((c + (((t - c) * coeff) >> 4)) & 31) as u16) << shift;
    }
    out
}

/// One colour of a `LoadPalette`d palette, little-endian as the ROM stores it.
/// Reading past a layer's own run (the 8bpp logo's tilemap can name entries the
/// thirteen slots it loaded never covered) gives the cleared tail the PLTT
/// holds, i.e. black.
fn pal5(bytes: &[u8], index: usize) -> u16 {
    match bytes.get(index * 2..index * 2 + 2) {
        Some(b) => u16::from_le_bytes([b[0], b[1]]),
        None => 0,
    }
}

/// `RGB2(gray, gray, gray)` — the grey a tinted palette entry holds.
fn grey_color(gray: u8) -> u16 {
    (gray as u16) * (1 | (1 << 5) | (1 << 10))
}

/// The one slot the whole `FadeIn` runs on: `gPlttBufferUnfaded` /
/// `gPlttBufferFaded` for `BG_PLTT_ID(13)` (src/palette.c:57-58), the box art's
/// palette. `BlendPalette` reads the unfaded half and writes the faded one —
/// which is why the ROM's zero-coefficient blends are its way of *restoring* a
/// slot — so both are kept.
#[derive(Clone, Copy)]
struct BoxArtTransform { grayscale: bool, coeff: i32, color: u16 }
impl BoxArtTransform {
    fn black() -> Self { Self { grayscale: false, coeff: 16, color: RGB_BLACK } }
    fn apply(self, mut color: u16) -> u16 {
        if self.grayscale {
            let gray=((color&31) as u32*76+((color>>5)&31) as u32*151+((color>>10)&31) as u32*29)>>8;
            color=grey_color(GRAYSCALE_MAP[gray.min(31) as usize]);
        }
        blend_entry(color,self.color,self.coeff)
    }
}

/// Custom layers use transparent RGBA; native layers keep their indexed path.
fn title_pixel(custom: Option<&[u8]>, position: usize, native: u8, color: u16) -> Option<u16> {
    if let Some(pixels)=custom {
        let p=&pixels[position*4..position*4+4];
        return (p[3]!=0).then(||rgb5(Rgba::new(p[0],p[1],p[2],255)));
    }
    (native!=0).then_some(color)
}

#[derive(Clone, Copy)]
struct BoxPalette {
    grayscale: bool,
    transform: BoxArtTransform,
    unfaded: [u16; 16],
    faded: [u16; 16],
}

impl BoxPalette {
    /// `DmaFill16(3, 0, PLTT, PLTT_SIZE)`: what the screen's palette holds
    /// before the startup loads anything into it.
    fn black() -> Self {
        Self { unfaded: [0; 16], faded: [0; 16], grayscale: false, transform: BoxArtTransform::black() }
    }

    /// `LoadPalette(gGraphics_TitleScreen_BoxArtMonPals, BG_PLTT_ID(13), …)`
    /// (src/title_screen.c:370). Only the unfaded half: the ROM's `VBlankCB`
    /// (and with it `TransferPlttBuffer`) is not registered until case 2, so
    /// what the screen shows stays the cleared black until then.
    fn load(&mut self) {
        self.grayscale=false;
        for i in 0..16 {
            self.unfaded[i] = pal5(BOX_ART_PAL, i);
        }
    }

    /// `BlendPalettes(selected, coeff, color)` for this slot.
    fn blend(&mut self, coeff: i32, color: u16) {
        self.transform=BoxArtTransform { grayscale:self.grayscale, coeff, color };
        for i in 0..16 {
            self.faded[i] = blend_entry(self.unfaded[i], color, coeff);
        }
    }

    /// `TintPalette_GrayScale2` (src/palette.c:813-830): the palette is left
    /// greys (`Q_8_8` weights, `sRoundedDownGrayscaleMap` and all).
    fn tint_gray_scale2(&mut self) {
        self.grayscale=true;
        for c in self.unfaded.iter_mut() {
            let r = (*c & 31) as u32;
            let g = ((*c >> 5) & 31) as u32;
            let b = ((*c >> 10) & 31) as u32;
            let gray = (r * 76 + g * 151 + b * 29) >> 8;
            *c = grey_color(GRAYSCALE_MAP[gray.min(31) as usize]);
        }
    }
}

/// `Task_TitleScreen_SlideWin0` (src/title_screen.c:756-812): a full-height
/// `WIN0` whose horizontal range is swept across the screen while `WINOUT`
/// decides which layers show *outside* it, plus BG2's own horizontal scroll.
///
/// The two halves: the window grows from the left edge (revealing BG3, the
/// border), then — with BG2 hidden outside a window that is now the right-hand
/// side — BG2 slides back in from the right. `BlendPalettes(1 << 14/15, 0,
/// RGB_BLACK)` in cases 0 and 3 are the zero-coefficient blends that *restore*
/// those two slots from the unfaded buffer.
#[derive(Clone, Copy, Default)]
struct SlideWin0 {
    /// `data[0]`, the task's state.
    state: u32,
    /// `data[1]`: the sweeping edge, 1/256 px.
    edge: i32,
    /// `data[2]`: the same edge in whole pixels.
    x: i32,
    /// `data[3]`: case 2's ten-frame hold.
    timer: i32,
    /// `DISPCNT`'s `WIN0_ON`.
    on: bool,
    left: i32,
    right: i32,
    /// `WINOUT`'s `WIN01_BG0..BG3` bits: which layers show outside the window.
    outside: [bool; 4],
    /// BG2's horizontal scroll register, 1/256 px. `ChangeBgX(2, value, 0)`
    /// is `BG_COORD_SET` (include/bg.h:42-46), so the sweep's calls *place* the
    /// layer rather than accumulate: at each step of the slide the register
    /// holds exactly minus the window's left edge.
    bg2_x: i32,
}

impl SlideWin0 {
    /// One call of the task; false once it destroys itself. `slots_lit` is the
    /// pair of slots cases 0 and 3 restore — index 0 is BG3's (slot 14), index
    /// 1 BG2's (slot 15).
    fn tick(&mut self, slots_lit: &mut [bool; 2]) -> bool {
        match self.state {
            0 => {
                // `DISPCNT_WIN0_ON`, `WININ_WIN0_ALL`, and a `WINOUT` that
                // leaves BG3 out until the window reaches it.
                self.on = true;
                self.outside = [true, true, true, false];
                self.left = 0;
                self.right = 0;
                slots_lit[0] = true;
                self.state += 1;
            }
            1 => {
                // The window grows 24 px a frame until it is the whole screen.
                self.edge += 24 << 4;
                self.x = self.edge >> 4;
                if self.x >= GBA_SCREEN_WIDTH as i32 {
                    self.x = GBA_SCREEN_WIDTH as i32;
                    self.state += 1;
                }
                self.left = 0;
                self.right = self.x;
            }
            2 => {
                self.timer += 1;
                if self.timer >= 10 {
                    self.timer = 0;
                    self.state += 1;
                }
            }
            3 => {
                // `WINOUT` drops BG2 instead, the window moves to the right
                // edge (so BG2 is hidden everywhere), BG2 is scrolled a whole
                // screen left and its slot is restored.
                self.outside = [true, true, false, true];
                self.left = GBA_SCREEN_WIDTH as i32;
                self.right = GBA_SCREEN_WIDTH as i32;
                self.bg2_x = -0xF000;
                slots_lit[1] = true;
                self.edge = 10 * 24 << 4;
                self.state += 1;
            }
            4 => {
                // The window's left edge walks back to 0 while BG2 is scrolled
                // the same way, so the layer slides in from the right.
                self.edge -= 24 << 4;
                self.x = self.edge >> 4;
                if self.x <= 0 {
                    self.x = 0;
                    self.state += 1;
                }
                self.bg2_x = -(self.x << 8);
                self.left = self.x;
                self.right = GBA_SCREEN_WIDTH as i32;
            }
            _ => {
                self.on = false;
                return false;
            }
        }
        true
    }

    /// BG2's own pixel offset (`(reg >> 8) & 0x1FF`), wrapped to the layer.
    fn bg2_offset(&self) -> usize {
        ((self.bg2_x >> 8) as usize) & (LAYER_W - 1)
    }

    /// Whether a layer (0 = BG0 … 3 = BG3) shows at `x`. With `WIN0` off
    /// (`DISPCNT`'s own bit — the task's last case clears it) the in/out masks
    /// stop applying altogether and every layer shows.
    #[inline(always)]
    fn shows(&self, layer: usize, x: usize) -> bool {
        if !self.on {
            return true;
        }
        let inside = (x as i32) >= self.left && (x as i32) < self.right;
        inside || self.outside[layer]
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
pub(crate) struct PaletteFade {
    pub(crate) active: bool,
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
    pub(crate) fn new() -> Self {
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
    #[allow(clippy::too_many_arguments)]
    fn begin(&mut self, bgs: &mut BgStates, selected: u32, delay: i32, y: i32, target_y: i32, color: u16) -> bool {
        if !self.arm(selected, delay, y, target_y, color) {
            return false;
        }
        if let Some((y, color, selected)) = self.step() {
            Self::blend_slots(bgs, selected, y, color);
        }
        true
    }

    /// The same, for a screen whose palette store is not [`BgStates`] (the main
    /// menu keeps its three slots itself): the walk's state is set up here and
    /// the caller drives it with [`PaletteFade::step`].
    pub(crate) fn arm(&mut self, selected: u32, delay: i32, y: i32, target_y: i32, color: u16) -> bool {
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
        true
    }

    /// `UpdatePaletteFade` → `UpdateNormalPaletteFade` (src/palette.c:113-128,
    /// 391-467).
    fn update(&mut self, bgs: &mut BgStates) {
        if let Some((y, color, selected)) = self.step() {
            Self::blend_slots(bgs, selected, y, color);
        }
    }

    /// The one apply of the walk's own `(y, color)` — 5-bit, the domain
    /// `BlendPalette` works in.
    fn blend_slots(bgs: &mut BgStates, selected: u32, y: i32, color: u16) {
        // The selections the title's startup fades: the box art's own slot, and
        // the logo's run of slots 0-12 (`ShowBg(0)`'s whole backdrop). The
        // background layers' slots 14/15 are only ever in the CRY scene's
        // `PALETTES_ALL` fade, which the screen applies per pixel instead.
        if selected & BOX_ART_PALETTE != 0 {
            bgs.box_art.blend(y, color);
        }
        if selected & LOGO_PALETTE_SLOTS != 0 {
            bgs.logo_y = Some(y);
        }
    }

    /// One call of the walk: `Some((y, color, selected))` when this call is one
    /// of the apply halves — the caller blends that `(y, color)` into whatever
    /// slots `selected` names.
    pub(crate) fn step(&mut self) -> Option<(i32, u16, u32)> {
        if !self.active {
            return None;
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
            return None;
        }
        if !self.obj_toggle {
            if self.delay_counter < self.delay {
                self.delay_counter += 1;
                return None;
            }
            self.delay_counter = 0;
        }
        let applied = if self.obj_toggle {
            None
        } else {
            Some((self.y, self.color, self.selected))
        };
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
        applied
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
    box_art: [u16; 16],
    box_transform: BoxArtTransform,
    /// `ShowBg(0)`: `SetTitleScreenScene_Init` hides BG0, so the logo's layer
    /// is not drawn at all until the intro's eighth state turns it back on.
    logo_shown: bool,
    /// The logo's own slots: `Some(y)` once `ShowBg(0)` has the whole backdrop
    /// fading in from the sweeps' colour, `None` while they are still black.
    logo_fade: Option<i32>,
    /// `BlendPalettes(1 << 14, 0, RGB_BLACK)` / `(1 << 15, …)` have run: the
    /// border's and the copyright line's slots are lit.
    field_lit: bool,
    copy_lit: bool,
    /// Slot 15's colours as of the frame being drawn.
    copy_pal: [u16; 16],
    win: SlideWin0,
    /// `SetTitleScreenScene_Cry`'s white fade (src/title_screen.c:720-727): the
    /// whole screen is blended `Some(y)` sixteenths of the way to **white**
    /// before it is drawn — `BeginNormalPaletteFade(… & ~(1 << 0x1C) … 0x1F,
    /// 0, 0, 16, RGB_WHITE)`, which covers every BG slot *and* the OBJ slots the
    /// flames use, so it rides on the finished pixel rather than on
    /// [`BgStates`]' two slots.
    cry_y: Option<i32>,
    /// `SetTitleScreenScene_Restart`'s fade the other way: the same `PALETTES_ALL`
    /// treatment toward **black** (`BeginNormalPaletteFade(PALETTES_ALL, 3, 0,
    /// 0x10, RGB_BLACK)`, src/title_screen.c:679). The two are mutually
    /// exclusive — CRY is entered from the run scene's input, RESTART from the
    /// timer running out.
    restart_y: Option<i32>,
}

/// The BG half of the palette buffer the startup works on: the box art's own
/// slot (13) and the logo's run (0-12), which are the two the fades touch.
/// Everything else the screen shows — the border's and the copyright line's
/// slots — is only ever black or its loaded colours, so a flag apiece is
/// enough.
#[derive(Clone, Copy)]
struct BgStates {
    box_art: BoxPalette,
    /// Slot 15's colours — `background.pal`, except that
    /// `Task_TitleScreen_BlinkPressStart` overwrites entries 1-5 to blink the
    /// PRESS START text.
    copy_pal: [u16; 16],
    /// `ShowBg(0)` has run.
    logo_shown: bool,
    logo_y: Option<i32>,
    field_lit: bool,
    copy_lit: bool,
}

impl BgStates {
    /// `DmaFill16(3, 0, PLTT, PLTT_SIZE)`.
    fn black() -> Self {
        let mut copy_pal = [0u16; 16];
        for (i, c) in copy_pal.iter_mut().enumerate() {
            *c = pal5(BG_PAL, i);
        }
        Self {
            box_art: BoxPalette::black(),
            copy_pal,
            logo_shown: false,
            logo_y: None,
            field_lit: false,
            copy_lit: false,
        }
    }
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
    bgs: BgStates,
    fade: PaletteFade,
    /// `Task_BlendPalettesGradually`'s task (the sweeps' `id` 0).
    gradual: Option<Gradual>,
    /// `Task_TitleScreen_SlideWin0`, made by `FadeIn`'s third state.
    win: Option<SlideWin0>,
    /// `gScanlineEffectRegBuffers[src]`: what the flash's hblank DMA copies
    /// into `BLDY` for each scanline.
    scanlines: [u8; 160],
    /// `BLDCNT`'s `TGT1_BG1 | LIGHTEN` — the flash's own blend bit.
    lighten_bg1: bool,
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
            bgs: BgStates::black(),
            fade: PaletteFade::new(),
            gradual: None,
            win: None,
            scanlines: [0; 160],
            lighten_bg1: false,
            run: false,
            visible: Visible {
                scanlines: [0; 160],
                lighten_bg1: false,
                box_art: [0; 16],
                box_transform: BoxArtTransform::black(),
                logo_shown: false,
                logo_fade: None,
                field_lit: false,
                copy_lit: false,
                copy_pal: [0; 16],
                win: SlideWin0::default(),
                cry_y: None,
                restart_y: None,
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
            box_art: self.bgs.box_art.faded,
            box_transform: self.bgs.box_art.transform,
            logo_shown: self.bgs.logo_shown,
            logo_fade: self.bgs.logo_y,
            field_lit: self.bgs.field_lit,
            copy_lit: self.bgs.copy_lit,
            copy_pal: self.bgs.copy_pal,
            win: self.win.unwrap_or_default(),
            // 标题屏自己的那几拍没有整屏淡出（CRY 的白、RESTART 的黑才有），
            // 由 `TitleScreen::update` 在拍子开头填。
            cry_y: self.visible.cry_y,
            restart_y: self.visible.restart_y,
        };
        match self.init {
            0 => {
                // `ResetGpuRegs` and the VRAM/OAM/PLTT clears: the port's
                // screens each draw a whole frame, so what is left of them is
                // the cleared palette the screen starts black from.
                game.start_startup_timer(); // CB2_InitTitleScreen case 0
                self.bgs = BgStates::black();
                self.win = None;
                self.init += 1;
            }
            1 => {
                // The five palette/tile/map groups: BG0 the logo, BG1 the box
                // art (its palette into slot 13), BG2 the copyright line, BG3
                // the border, and `LoadSpriteGfxAndPals`. The layers' pixels
                // are the port's own baked sheets; this is where their palettes
                // land (the two background ones lit, the logo's still black).
                self.bgs.box_art.load();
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
                self.bgs.box_art.blend(16, RGB_BLACK);
                self.init = 3;
                game.sfx.bgm(firered_data::sfx::MUS_TITLE);
            }
            _ => {
                // `Task_BlendPalettesGradually`'s own priority (0) puts it
                // ahead of the main task (4) in `RunTasks`, so the sweeps see
                // the task's state for this frame before their state machine
                // checks it.
                if let Some(task) = &mut self.gradual {
                    if !task.tick(&mut self.bgs.box_art) {
                        self.gradual = None;
                    }
                }
                self.tick_win();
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
                self.fade.update(&mut self.bgs);
            }
        }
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
                    self.bgs.box_art.tint_gray_scale2();
                    self.fade.begin(&mut self.bgs, BOX_ART_PALETTE, 9, 16, 0, RGB_BLACK);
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
                    // `CreateTask(Task_TitleScreen_SlideWin0, 3)`: the window
                    // sweep — its own case 0 lands on the *next* frame, the
                    // task being inserted ahead of the main one — and the first
                    // sweep of the palette, which runs to the light grey in
                    // four big steps and back, a tick a frame.
                    self.win = Some(SlideWin0::default());
                    self.tick_win();
                    self.gradual = Some(Gradual::new(-4, 1, 16, RGB_SWEEP));
                    self.gradual.as_mut().unwrap().tick(&mut self.bgs.box_art);
                    self.timer = 0;
                    self.state += 1;
                }
            }
            4 => {
                if self.gradual.is_none() {
                    self.gradual = Some(Gradual::new(-4, 15, 0, RGB_SWEEP));
                    self.gradual.as_mut().unwrap().tick(&mut self.bgs.box_art);
                    self.state += 1;
                }
            }
            5 => {
                self.timer += 1;
                if self.timer > 20 {
                    self.gradual = Some(Gradual::new(-4, 1, 16, RGB_SWEEP));
                    self.gradual.as_mut().unwrap().tick(&mut self.bgs.box_art);
                    self.timer = 0;
                    self.state += 1;
                }
            }
            6 => {
                if self.gradual.is_none() {
                    self.gradual = Some(Gradual::new(-4, 15, 0, RGB_SWEEP));
                    self.gradual.as_mut().unwrap().tick(&mut self.bgs.box_art);
                    self.state += 1;
                }
            }
            7 => {
                self.timer += 1;
                if self.timer > 20 {
                    // The third sweep is the slow one: three frames a step.
                    self.gradual = Some(Gradual::new(-3, 0, 16, RGB_SWEEP));
                    self.gradual.as_mut().unwrap().tick(&mut self.bgs.box_art);
                    self.timer = 0;
                    self.state += 1;
                }
            }
            8 => {
                if self.gradual.is_none() {
                    // The blank sprite's palette, the whole backdrop blended
                    // to the sweep's colour and faded back in, `ShowBg(0)`,
                    // the box art's own colours restored, and the box art's own
                    // fast fade (delay 1, from 15).
                    //
                    // `(PALETTES_BG & ~(1 << 13) & ~(1 << 14) & ~(1 << 15)) |
                    // (0x10000 << CreateBlankSprite())`: every BG slot but the
                    // box art's and the two background layers' (those are
                    // already lit and never fade again), plus the blank
                    // sprite's own OBJ palette (`IndexOfSpritePaletteTag(
                    // PAL_TAG_SLASH)` — the second `sSpritePals` entry, index
                    // 1), which the port has no buffer for.
                    self.bgs.logo_shown = true;
                    self.bgs.logo_y = Some(16);
                    let slots = PALETTES_BG & !(1 << 13) & !(1 << 14) & !(1 << 15);
                    self.fade
                        .begin(&mut self.bgs, slots | (0x10000 << 1), 1, 16, 0, RGB_SWEEP);
                    // `CpuCopy16(gGraphics_TitleScreen_BoxArtMonPals,
                    // &gPlttBufferUnfaded[BG_PLTT_ID(13)], …)`: the box art's
                    // own colours come back, then fade down from 15.
                    self.bgs.box_art.load();
                    self.gradual = Some(Gradual::new(1, 15, 0, RGB_SWEEP));
                    // The new task's body runs on the spot, as the ROM's own
                    // `BlendPalettesGradually` ends by calling it.
                    self.gradual.as_mut().unwrap().tick(&mut self.bgs.box_art);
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

    /// One call of `Task_TitleScreen_SlideWin0`. Its priority (3) sits below
    /// the main task's (4), so it runs first each frame; the frame it is *made*
    /// on calls it on the spot, which is what puts the ROM's first visible
    /// strip of border on boot 1643 — one frame after the state that makes it.
    fn tick_win(&mut self) {
        if let Some(win) = &mut self.win {
            let mut lit = [self.bgs.field_lit, self.bgs.copy_lit];
            if !win.tick(&mut lit) {
                self.win = None;
            }
            self.bgs.field_lit = lit[0];
            self.bgs.copy_lit = lit[1];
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
        self.win = None;
        self.fade = PaletteFade::new();
        self.bgs.box_art.load();
        self.bgs.box_art.blend(0, RGB_BLACK);
        self.bgs.logo_shown = true;
        self.bgs.logo_y = Some(0);
        self.bgs.field_lit = true;
        self.bgs.copy_lit = true;
        self.set_scene(Scene::Run);
        self.run = true;
        self.visible = Visible {
            scanlines: self.scanlines,
            lighten_bg1: false,
            box_art: self.bgs.box_art.faded,
            box_transform: self.bgs.box_art.transform,
            logo_shown: true,
            logo_fade: Some(0),
            field_lit: true,
            copy_lit: true,
            copy_pal: self.bgs.copy_pal,
            win: Default::default(),
            cry_y: self.visible.cry_y,
            restart_y: self.visible.restart_y,
        };
    }

    /// The startup's own frame: the backdrop with the four BG layers on it, in
    /// BG priority order — the border (BG3), the copyright line and PRESS START
    /// (BG2), the box art (BG1, the one the intro animates) and the logo (BG0,
    /// black until `ShowBg(0)` starts its backdrop). `WIN0` and `WINOUT`
    /// decide which of the two background layers show where, and BG2 is
    /// scrolled by the sweep.
    ///
    /// `embers` is the drifting flame field's own layer, painted where it sits
    /// in that order: its sprites are OBJ priority 3 (`sOamData_FlameOrLeaf`,
    /// src/title_screen.c:96-103), so they cover the border and the backdrop
    /// (BG3 is priority 3 too and the OBJ wins the tie) and are hidden by
    /// BG2, BG1 and BG0 — which is why the settled screen's flames only show
    /// through the gaps between them.
    fn draw(&self, fb: &mut FrameBuffer, embers: &[Rgba], slash: &Slash) {
        let v = &self.visible;
        let custom_box=firered_data::studio_title_art::layer("box");
        let custom_logo=firered_data::studio_title_art::layer("logo");
        let custom_field=firered_data::studio_title_art::layer("field");
        let custom_copy=firered_data::studio_title_art::layer("copyright");
        // 场景级的那两种整屏混合：`SetTitleScreenScene_Cry` 往**白**（:720-727）、
        // `SetTitleScreenScene_Restart` 往**黑**（:679）。两者都是 `PALETTES_ALL`、
        // 落在每一槽（BG 与 OBJ 都在内）、在 5bit 域里算（`BlendPalette`）。
        // 没有这一拍时系数 0，`blend_entry` 是恒等，老路径一字不改。
        let (blend_to, blend_y) = match (v.cry_y, v.restart_y) {
            (Some(y), _) => (RGB_WHITE, y),
            (None, Some(y)) => (RGB_BLACK, y),
            (None, None) => (RGB_BLACK, 0),
        };
        let cry = |c5: u16| blend_entry(c5, blend_to, blend_y);
        let backdrop = expand_5bit(cry(0));
        let has_embers = !embers.is_empty();
        self.draw_inner(
            fb,
            slash,
            custom_box,
            custom_logo,
            custom_field,
            custom_copy,
            backdrop,
            cry,
            |y, row_buf| {
                if !has_embers {
                    return false;
                }
                let start = y * GBA_SCREEN_WIDTH as usize;
                row_buf.copy_from_slice(&embers[start..start + GBA_SCREEN_WIDTH as usize]);
                true
            },
            |x, y| {
                if has_embers {
                    embers[y * GBA_SCREEN_WIDTH as usize + x]
                } else {
                    Rgba::new(0, 0, 0, 0)
                }
            },
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_inner(
        &self,
        fb: &mut FrameBuffer,
        slash: &Slash,
        custom_box: Option<&'static [u8]>,
        custom_logo: Option<&'static [u8]>,
        custom_field: Option<&'static [u8]>,
        custom_copy: Option<&'static [u8]>,
        backdrop: Rgba,
        cry: impl Fn(u16) -> u16,
        mut fill_ember_row: impl FnMut(usize, &mut [Rgba; 240]) -> bool,
        ember_at: impl Fn(usize, usize) -> Rgba,
    ) {
        let v = &self.visible;
        if custom_box.is_none()
            && custom_logo.is_none()
            && custom_field.is_none()
            && custom_copy.is_none()
            && fb.width == GBA_SCREEN_WIDTH
            && fb.height == GBA_SCREEN_HEIGHT
        {
            let field_lut: [Rgba; 16] = std::array::from_fn(|i| {
                if i == 0 { Rgba::new(0, 0, 0, 0) } else { expand_5bit(cry(pal5(BG_PAL, i))) }
            });
            let copy_lut: [Rgba; 16] = std::array::from_fn(|i| {
                if i == 0 { Rgba::new(0, 0, 0, 0) } else { expand_5bit(cry(v.copy_pal[i])) }
            });
            let box_lut: [Rgba; 16] = std::array::from_fn(|i| {
                if i == 0 { Rgba::new(0, 0, 0, 0) } else { expand_5bit(cry(v.box_art[i])) }
            });
            let logo_lut: [Rgba; 256] = std::array::from_fn(|i| {
                if i == 0 || !v.logo_shown {
                    Rgba::new(0, 0, 0, 0)
                } else {
                    let c = pal5(LOGO_ART_PAL, i);
                    let src = match v.logo_fade {
                        Some(y) => blend_entry(c, RGB_SWEEP, y),
                        None => 0,
                    };
                    expand_5bit(cry(src))
                }
            });
            let mut ember_row = [Rgba::new(0, 0, 0, 0); 240];
            let bg2_off = v.win.bg2_offset();
            let win_on = v.win.on;
            let win_left = v.win.left;
            let win_right = v.win.right;
            let show_bg3_all = !win_on || v.win.outside[3];
            let show_bg2_all = !win_on || v.win.outside[2];
            for y in 0..GBA_SCREEN_HEIGHT as usize {
                let row_has_embers = fill_ember_row(y, &mut ember_row);
                let evy = v.scanlines[y] as u32;
                let row = y * LAYER_W;
                let screen = y * GBA_SCREEN_WIDTH as usize;
                let lighten_val = ((255 * evy) >> 4) as u8;
                let lighten_rgba = Rgba::new(lighten_val, lighten_val, lighten_val, 255);
                let slash_row: Option<(usize, usize, &[u8])> = if !slash.invisible && v.logo_shown {
                    let ry = y as i32 - (slash.y - 32);
                    if (0..64).contains(&ry) {
                        let sx0 = (slash.x - 32).max(0) as usize;
                        let sx1 = (slash.x + 32).min(GBA_SCREEN_WIDTH as i32).max(0) as usize;
                        if sx0 < sx1 {
                            Some((
                                sx0,
                                sx1,
                                &SLASH_MASK[(ry as usize * 64)..(ry as usize * 64 + 64)],
                            ))
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                } else {
                    None
                };
                let slash_ox = slash.x - 32;
                let out_row = &mut fb.data[screen * 4..(screen + GBA_SCREEN_WIDTH as usize) * 4];
                for (x, dst) in out_row.chunks_exact_mut(4).enumerate() {
                    let mut color = backdrop;
                    if v.field_lit
                        && (show_bg3_all || ((x as i32) >= win_left && (x as i32) < win_right))
                    {
                        let i = (FIELD_ART[row + x] & 15) as usize;
                        if i != 0 {
                            color = field_lut[i];
                        }
                    }
                    if row_has_embers {
                        let c = ember_row[x];
                        if c.a != 0 {
                            color = match (v.cry_y, v.restart_y) {
                                (Some(y), _) => expand_5bit(blend_entry(rgb5(c), RGB_WHITE, y)),
                                (None, Some(y)) => expand_5bit(blend_entry(rgb5(c), RGB_BLACK, y)),
                                (None, None) => c,
                            };
                        }
                    }
                    if v.copy_lit
                        && (show_bg2_all || ((x as i32) >= win_left && (x as i32) < win_right))
                    {
                        let i = (COPY_ART[row + ((x + bg2_off) & (LAYER_W - 1))] & 15) as usize;
                        if i != 0 {
                            color = copy_lut[i];
                        }
                    }
                    let bi = (BOX_ART[row + x] & 15) as usize;
                    if bi != 0 {
                        color = if v.lighten_bg1 { lighten_rgba } else { box_lut[bi] };
                    }
                    if v.logo_shown {
                        let li = LOGO_ART[row + x] as usize;
                        if li != 0 {
                            color = logo_lut[li];
                            if let Some((sx0, sx1, mask_row)) = slash_row {
                                if x >= sx0 && x < sx1 && mask_row[(x as i32 - slash_ox) as usize] != 0 {
                                    color = lighten(color, 13);
                                }
                            }
                        }
                    }
                    dst.copy_from_slice(&[color.r, color.g, color.b, color.a]);
                }
            }
            return;
        }
        fb.clear(Rgba::BLACK);
        for y in 0..GBA_SCREEN_HEIGHT as usize {
            let evy = v.scanlines[y] as u32;
            let row = y * LAYER_W;
            let screen = y * GBA_SCREEN_WIDTH as usize;
            for x in 0..GBA_SCREEN_WIDTH as usize {
                // 底色：`PLTT[0]`。这几拍里它是黑的（
                // `BlendPalettes(PALETTES_BG, 16, RGB_BLACK)` 之后没人把它点亮）。
                let mut color = backdrop;
                if v.win.shows(3, x) && v.field_lit {
                    let i = FIELD_ART[row + x] as usize;
                    if let Some(c)=title_pixel(custom_field,row+x,i as u8,pal5(BG_PAL,i)) {
                        color = expand_5bit(cry(c));
                    }
                }
                let c = ember_at(x, y);
                if c.a != 0 {
                    // 火焰是 OBJ 精灵，它的调色板槽同样在 `PALETTES_ALL` 里
                    // （CRY 那张掩码只排除 OBJ 槽 12-15），所以也过整屏混合 —— 精灵
                    // 调色板是 5bit，得先折回来再混，没淡出时原样用。
                    color = match (v.cry_y, v.restart_y) {
                        (Some(y), _) => expand_5bit(blend_entry(rgb5(c), RGB_WHITE, y)),
                        (None, Some(y)) => expand_5bit(blend_entry(rgb5(c), RGB_BLACK, y)),
                        (None, None) => c,
                    };
                }
                if v.win.shows(2, x) && v.copy_lit {
                    let i = COPY_ART[row + (x + v.win.bg2_offset()) % LAYER_W] as usize;
                    if let Some(mut c)=title_pixel(custom_copy,row+(x+v.win.bg2_offset())%LAYER_W,i as u8,v.copy_pal[i]) {
                        if custom_copy.is_some() && (1..=5).contains(&i) && v.copy_pal[i]==pal5(BG_PAL,6) { c=pal5(BG_PAL,6); }
                        color = expand_5bit(cry(c));
                    }
                }
                let i = BOX_ART[row + x] as usize;
                if let Some(c)=title_pixel(custom_box,row+x,i as u8,v.box_art[i]) {
                    color = if v.lighten_bg1 {
                        // `BLDCNT_TGT1_BG1 | BLDCNT_EFFECT_LIGHTEN`: the
                        // layer's palette is black, so the scanline's own
                        // `BLDY` is all the pixel shows.
                        let value = ((255 * evy) >> 4) as u8;
                        Rgba::new(value, value, value, 255)
                    } else {
                        expand_5bit(cry(if custom_box.is_some(){v.box_transform.apply(c)}else{c}))
                    };
                }
                let i = LOGO_ART[row + x] as usize;
                if let Some(c)=title_pixel(custom_logo,row+x,i as u8,pal5(LOGO_ART_PAL,i)).filter(|_|v.logo_shown) {
                    // The logo's own run of slots: black until `ShowBg(0)`,
                    // then the sweep's colour blended back to the logo's
                    // palette.
                    let src = match v.logo_fade {
                        Some(y) => blend_entry(c, RGB_SWEEP, y),
                        None => 0,
                    };
                    color = expand_5bit(cry(src));
                    if slash.covers(x as i32, y as i32) {
                        color = lighten(color, 13);
                    }
                }
                fb.set_pixel(x as u32, y as u32, color);
            }
        }
    }
}

/// A 5-bit channel as the ROM's own output has it (mgba's expansion, which is
/// how the port's baked plates are stored too).
#[inline(always)]
pub(crate) fn expand_5bit(color: u16) -> Rgba {
    let mut out = [0u8; 3];
    for (i, shift) in [0, 5, 10].iter().enumerate() {
        let v = ((color >> shift) & 31) as u8;
        out[i] = (v << 3) | (v >> 2);
    }
    Rgba::new(out[0], out[1], out[2], 255)
}

/// [`expand_5bit`] 的逆：把展开过的 8bit 颜色折回 5bit 槽位。精灵图（火焰、
/// 图标那些）是以 8bit 展开值存的，而 `BlendPalette` 在 5bit 域里算，所以要
/// 淡出的精灵像素得先折回来。
#[inline(always)]
pub(crate) fn rgb5(c: Rgba) -> u16 {
    let v = |k: u8| (k >> 3) as u16;
    v(c.r) | (v(c.g) << 5) | (v(c.b) << 10)
}

/// `SetTitleScreenScene_Cry`（src/title_screen.c:708-745）——标题屏安定之后按
/// A/START 的那一拍：喷火龙叫一声、斩击窗口停用、数 90 帧、整屏淡到**白**，
/// 然后 `LoadGameSave` + `CB2_InitMainMenu`。
///
/// 三个 state 各自对应原作的一个 case：
/// * 0（:710-719）：等 `gPaletteFade` 静下来 → `PlayCry_Normal(TITLE_SPECIES, 0)`
///   → `DeactivateSlashSprite` → `data[2] = 0`；
/// * 1（:720-727）：`data[2]` 数到 **90**，再等 `!IsSlashSpriteDeactivated`（也
///   就是 `sState == 2`）→ `BeginNormalPaletteFade(PALETTES_ALL & ~(1 << 0x1C)
///   & ~(1 << 0x1D) & ~(1 << 0x1E) & ~(1 << 0x1F), 0, 0, 16, RGB_WHITE)` +
///   `FadeOutBGM(4)`；
/// * 2（:728-745）：等淡出结束 → `LoadGameSave(SAVE_NORMAL)`（port 就是读
///   `save.json`）→ `SetMainCallback2(CB2_InitMainMenu)`。
///
/// ROM 的 `LoadGameSave` 要按扇区读一遍 flash，白屏比淡出本身长一截（带存档
/// 时量到 38 帧、空存档 13 帧，docs/regression-m851）；port 读文件是瞬时的，这
/// 一段留白没建模，见 notes 的"还欠的"。
struct CryScene {
    /// `tState`。
    state: u32,
    /// `data[2]`：case 1 那个 90 帧计数。
    timer: i32,
    /// `gPaletteFade`。
    fade: PaletteFade,
    /// 上一帧真写进缓冲的系数 —— 画的是上一帧的缓冲，所以要和 `fade.y` 分开记
    /// （`y` 会在 apply 之后的那次调用里先走一步）。
    applied_y: Option<i32>,
    /// case 2 的 `LoadGameSave` 结果。
    save: Option<Option<Result<Box<SaveState>, String>>>,
    /// `LoadGameSave` 那几帧的倒计时（见 [`SAVE_LOAD_FRAMES_EMPTY`]）。
    load_hold: u32,
    /// case 2 已经起过表。
    loading: bool,
    /// `SignalEndTitleScreenPaletteSomethingTask()` 已经打过（`TitleScreen::update`
    /// 取走，交给闪动任务）。
    signalled: bool,
}

impl CryScene {
    fn new() -> Self {
        Self {
            state: 0,
            timer: 0,
            fade: PaletteFade::new(),
            applied_y: None,
            save: None,
            load_hold: 0,
            loading: false,
            signalled: false,
        }
    }

    /// 一帧（`Task_TitleScreenMain` 走到 `SetTitleScreenScene_Cry`）。返回
    /// `true` = case 2 的手续办完，`CB2_InitMainMenu` 该上了。
    fn tick(&mut self, game: &mut FireRedGame, slash: &mut Slash) -> bool {
        match self.state {
            0 => {
                if !self.fade.active {
                    // `PlayCry_Normal(TITLE_SPECIES, 0)`：`TITLE_SPECIES` 在
                    // FireRed 里是 CHARIZARD（:31）。
                    game.sfx.cry("CHARIZARD", firered_data::cries::CryMode::Normal, 0);
                    slash.deactivate();
                    self.timer = 0;
                    self.state += 1;
                }
            }
            1 => {
                if self.timer < 90 {
                    self.timer += 1;
                } else if slash.is_deactivated() {
                    self.fade.arm(PALETTES_ALL, 0, 0, 16, RGB_WHITE);
                    if let Some((y, _c, _s)) = self.fade.step() {
                        self.applied_y = Some(y);
                    }
                    // `FadeOutBGM(4)`（:725）。
                    game.sfx.fade_music(4, false);
                    self.signalled = true;
                    self.state += 1;
                }
            }
            _ => {
                if !self.fade.active {
                    if !self.loading {
                        // ResetMenuAndMonGlobals precedes LoadGameSave in
                        // SetTitleScreenScene_Cry case 2, after Timer1 reseeds
                        // the shared stream and before reading the save.
                        game.seed_rng_and_set_trainer_id_lower();
                        game.seed_wild_encounter_rng();
                        // `LoadGameSave(SAVE_NORMAL)`：读存档 + `Sav2_ClearSetDefault()`
                        // （空存档时把 SaveBlock2 还原成默认值）。flash 那一段的
                        // 白屏用实测帧数补。
                        self.load_cry_save(game);
                        // 空 flash 上签名一读就挂，整份存档要读 + 校验，两者差几帧。
                        self.load_hold = if game.save_slot.exists() {
                            SAVE_LOAD_FRAMES_OK
                        } else {
                            SAVE_LOAD_FRAMES_EMPTY
                        };
                        self.loading = true;
                    }
                    if self.load_hold == 0 {
                        return true;
                    }
                    self.load_hold -= 1;
                }
            }
        }
        false
    }

    #[inline(never)]
    fn load_cry_save(&mut self, game: &mut FireRedGame) {
        #[cfg(target_os = "none")]
        game.release_title_cold_map_buffers();
        self.save = Some(game.save_slot.read_state_boxed());
        let view = self
            .save
            .as_ref()
            .and_then(|o| o.as_ref())
            .map(|r| r.as_deref().map_err(String::as_str));
        game.import_help_save_globals_ref(view);
    }
}

/// `SetTitleScreenScene_Restart`（src/title_screen.c:667-706）——标题屏静置
/// `TITLE_TIMER_FRAMES` 之后的那一拍：停掉斩击、整屏淡到**黑**、等 BGM 停、再数
/// 20 帧，然后 `SetMainCallback2(CB2_InitCopyrightScreenAfterTitleScreen)` 把屏幕
/// 交回开机链（`SetUpCopyrightScreen()`，src/intro.c:1013-1016）—— 版权页 → GF 幕
/// → 开场电影 → 标题屏，真机的"演示循环"。
///
/// 和 CRY 那一拍的三处不同：淡出往**黑**、`delay = 3`（CRY 是 0）、等的是
/// `IsNotWaitingForBGMStop()` 而不是 90 帧。
struct RestartScene {
    /// `tState`。
    state: u32,
    /// `data[2]`：case 3 的 20 帧计数。
    timer: i32,
    /// `gPaletteFade`（`BeginNormalPaletteFade(PALETTES_ALL, 3, 0, 0x10, RGB_BLACK)`）。
    fade: PaletteFade,
    /// 上一帧真写进缓冲的系数 —— 画的是上一帧的缓冲，所以要和 `fade.y` 分开记
    /// （`y` 会在 apply 之后的那次调用里先走一步）。
    applied_y: Option<i32>,
    /// `FadeOutMapMusic(10)` 之后还剩几帧 `IsNotWaitingForBGMStop()` 才为真
    /// （见 [`BGM_FADE_STEPS`]）。`None` = 还没起 fade。
    bgm_stop: Option<u32>,
    /// `SignalEndTitleScreenPaletteSomethingTask()` 已经打过（`TitleScreen::update`
    /// 取走，交给闪动任务）。
    signalled: bool,
}

impl RestartScene {
    fn new() -> Self {
        Self {
            state: 0,
            timer: 0,
            fade: PaletteFade::new(),
            applied_y: None,
            bgm_stop: None,
            signalled: false,
        }
    }

    /// `IsNotWaitingForBGMStop()`（src/sound.c:179-190）：`sMapMusicState` 5/6/7
    /// 都是"还在等 BGM 停"。RESTART 只碰 5 那一条（`FadeOutMapMusic` 写的）。
    fn bgm_stopped(&self) -> bool {
        self.bgm_stop.is_none_or(|left| left == 0)
    }

    /// 一帧（`Task_TitleScreenMain` 走到 `SetTitleScreenScene_Restart`）。返回
    /// `true` = case 4 办完，`CB2_InitCopyrightScreenAfterTitleScreen` 该上了。
    fn tick(&mut self, game: &mut FireRedGame, slash: &mut Slash) -> bool {
        // BGM 的淡出自己数它那 16 × speed 帧（`FadeOutBody` 挂在 VBlank 上）。
        if let Some(left) = &mut self.bgm_stop {
            *left = left.saturating_sub(1);
        }
        match self.state {
            0 => {
                slash.deactivate();
                self.state += 1;
            }
            1 => {
                if !self.fade.active && slash.is_deactivated() {
                    // `FadeOutMapMusic(10)`（src/sound.c:143-150）：先把地图音乐
                    // 淡掉（`sMapMusicState = 5`），`IsNotWaitingForBGMStop()` 到
                    // BGM 真停下为止都是假。
                    game.sfx.fade_music(10, false);
                    self.bgm_stop =
                        Some(BGM_FADE_STEPS * 10 + MAP_MUSIC_STATE_DELAY);
                    // `BeginNormalPaletteFade(PALETTES_ALL, 3, 0, 0x10, RGB_BLACK)`
                    // （:679）：`delay = 3`，所以第一次 apply 要等 4 帧
                    // （`UpdateNormalPaletteFade` 的 `delayCounter`），整趟 8 步 × 5 帧。
                    self.fade.arm(PALETTES_ALL, 3, 0, 16, RGB_BLACK);
                    if let Some((y, _c, _s)) = self.fade.step() {
                        self.applied_y = Some(y);
                    }
                    // `SignalEndTitleScreenPaletteSomethingTask()`（:680、:859-863）：
                    // 闪动任务在淡出结束之后自毁。
                    self.signalled = true;
                    self.state += 1;
                }
            }
            2 => {
                if self.bgm_stopped() && !self.fade.active {
                    self.state += 1;
                }
            }
            3 => {
                // `data[2]` 数到 20（:692-698）。原作在这一格和 case 2 各
                // `DestroyTask(FindTaskIdByFunc(Task_TitleScreen_BlinkPressStart))`
                // 一次 —— 端口那只闪动任务在自己的 `data[14]` 上早就自毁了（淡出
                // 一结束，见 `tick_blink`），这里不用再伸手。
                self.timer += 1;
                if self.timer >= 20 {
                    self.state += 1;
                }
            }
            _ => {
                // case 4（:700-705）：`HelpSystem_Disable()`、销毁主任务、
                // `SetMainCallback2(CB2_InitCopyrightScreenAfterTitleScreen)`。
                // 主任务就是 `TitleScreen` 自己 ——
                // 交棒由调用方做（`TitleScreen::take_boot_restart`）。
                return true;
            }
        }
        false
    }
}

/// `PALETTES_ALL`（include/palette.h）：`(1 << 16) - 1` 个 BG 槽加 OBJ 槽。
const PALETTES_ALL: u32 = 0xFFFFFFFF;

/// `LoadGameSave(SAVE_NORMAL)`（src/load_save.c）要按扇区把 flash 扫一遍 ——
/// 读 4KB、验签名、算校验和 —— 这一段在 ROM 里就是**几帧的白屏**（`SetMainCallback2(
/// CB2_InitMainMenu)` 要等它回来）。port 读的是 `save.json`，瞬时完成，这里用
/// mGBA 上量出来的帧数补上（`scripts/title_compare.py` 的同款标法）：
///
/// * 空存档（flash 全 0xFF）：扇区签名一读就挂，22 帧；
/// * 有效存档：整份读 + 校验，30 帧。
///
/// 量法：CRY 的白淡出走完（`gPaletteFade.active` 落下的那一帧）到主菜单第一帧
/// 的暗屏（`Task_SetWin0BldRegsAndCheckSaveFile` 的 `BLDY = 7` 落地）之间的白
/// 帧数 —— 见 docs/regression-m851 的对照表。
const SAVE_LOAD_FRAMES_EMPTY: u32 = 22;
const SAVE_LOAD_FRAMES_OK: u32 = 30;

/// `Task_TitleScreenTimer`（src/title_screen.c:431-438）：`VBlankCB` 每帧给它的
/// `data[0]++`（:427-428），到 **2700** 就把 `sTitleScreenTimerTaskId` 清成
/// `TASK_NONE` 并自毁。`Task_TitleScreenMain`（优先级 4，排在它 2 后面）的
/// `SetTitleScreenScene_Run` case 1 看见它没了 —— 同一帧 —— 就切
/// `TITLESCREENSCENE_RESTART`（:651-653）。
const TITLE_TIMER_FRAMES: u32 = 2700;

/// `FadeOutMapMusic(speed)` → `FadeOutBGM(speed)` → `m4aMPlayFadeOut(&gMPlayInfo_BGM,
/// speed)`（src/sound.c:143-150、:307-310，src/m4a.c:202-205）之后，BGM 要几帧
/// 才真的停下来（`IsBGMStopped()`，src/m4a.c:692-760 的 `FadeOutBody`）：
/// `fadeOV` 从 64 个单位起，每 `speed` 帧降 4 个 ⇒ **16 × speed** 帧之后轨道全停、
/// 状态位落成 `MUSICPLAYER_STATUS_PAUSE`。speed 10 ⇒ 160 帧 —— RESTART 这一段
/// 真正的长杆（淡黑的 40 帧早走完了）。
const BGM_FADE_STEPS: u32 = 64 / 4;

/// `MapMusicMain`（src/sound.c:83-110）挂在主循环的尾巴上、**在 callback2 之后**：
/// `sMapMusicState` 5 → 0 要等下一帧的任务才看得见 ⇒ `IsNotWaitingForBGMStop()`
/// 比 BGM 停下来的那一帧再晚一帧。
const MAP_MUSIC_STATE_DELAY: u32 = 1;

impl TitleScreen {
    pub fn studio_script_debug(&mut self, request: &serde_json::Value) -> Result<serde_json::Value, String> {
        self.game.studio_script_debug(request)
    }

    /// The external output device drains accepted sound commands each frame.
    pub fn sound_bus_mut(&mut self) -> &mut crate::sfx::SfxBus { &mut self.game.sfx }

    pub fn gba_field_map(&self) -> Option<&firered_data::GameMap> {
        if self.started
            && self.frame > self.menu_draw_until
            && self.continue_load.is_none()
            && self.mystery_gift.is_none()
            && self.clear_save.is_none()
        {
            self.game.gba_field_map()
        } else {
            None
        }
    }

    pub fn gba_field_view(&self) -> Option<crate::gba_ppu::GbaFieldView<'_>> {
        if self.started
            && self.frame > self.menu_draw_until
            && self.continue_load.is_none()
            && self.mystery_gift.is_none()
            && self.clear_save.is_none()
        {
            self.game.gba_field_view()
        } else {
            None
        }
    }

    pub fn gba_battle_view(&self) -> Option<crate::gba_ppu::GbaBattleView<'_>> {
        if self.started
            && self.frame > self.menu_draw_until
            && self.continue_load.is_none()
            && self.mystery_gift.is_none()
            && self.clear_save.is_none()
        {
            self.game.gba_battle_view()
        } else {
            None
        }
    }

    pub fn current_field_map(&self) -> &firered_data::GameMap {
        self.game.current_map_ref()
    }

    pub fn gba_runtime_status(&self) -> crate::gba_ppu::GbaRuntimeStatus<'_> {
        if self.clear_save.is_some() {
            return crate::gba_ppu::GbaRuntimeStatus {
                phase: "clear_save",
                map_name: "",
                player_x: 0,
                player_y: 0,
                party_len: 0,
                trainer_id: 0,
                in_battle: false,
                menu_open: true,
                dialogue_open: false,
            };
        }
        if self.mystery_gift.is_some() {
            return crate::gba_ppu::GbaRuntimeStatus {
                phase: "mystery_gift",
                map_name: "",
                player_x: 0,
                player_y: 0,
                party_len: 0,
                trainer_id: 0,
                in_battle: false,
                menu_open: true,
                dialogue_open: false,
            };
        }
        if self.continue_load.is_some() {
            return crate::gba_ppu::GbaRuntimeStatus {
                phase: "continue_load",
                map_name: self.game.current_map_name(),
                player_x: 0,
                player_y: 0,
                party_len: 0,
                trainer_id: 0,
                in_battle: false,
                menu_open: false,
                dialogue_open: false,
            };
        }
        if !self.started || self.frame <= self.menu_draw_until {
            return crate::gba_ppu::GbaRuntimeStatus {
                phase: if self.menu.is_some() { "main_menu" } else { "title" },
                map_name: "",
                player_x: 0,
                player_y: 0,
                party_len: 0,
                trainer_id: 0,
                in_battle: false,
                menu_open: self.menu.is_some(),
                dialogue_open: false,
            };
        }
        self.game.gba_runtime_status()
    }

    /// Credits use a full reset, unlike the title screen's idle restart.
    /// The caller runs BootScreens::new so the save globals are reloaded.
    pub fn take_soft_reset(&mut self) -> Option<FireRedGame> {
        self.game.take_soft_reset()
    }

    #[inline(never)]
    pub fn take_soft_reset_boxed(&mut self) -> Option<Box<FireRedGame>> {
        self.game.take_soft_reset_boxed()
    }

    pub(crate) fn request_soft_reset(&mut self) {
        self.game.request_soft_reset();
    }

    #[inline(never)]
    pub fn from_boxed(mut game: Box<FireRedGame>) -> Self {
        game.load_cold_help_save_globals_once();
        game.help.disable();
        game.help.set_context_dont_check_battle(0);
        // `MUS_TITLE` 是启动那一拍自己的曲子（`m4aSongNumStart(MUS_TITLE)`，
        // src/title_screen.c:389）。喷火龙的叫喊**不在这里**：原作是在
        // `TITLESCREENSCENE_CRY` 的 case 0（:710-716）才播的，见 [`CryScene`]。
        Self {
            game,
            started: false,
            frame: 0,
            startup: Box::new(Startup::new()),
            rng: 30840,
            spawn_timer: 0,
            spawn_delay: 0,
            spawn_seeded: false,
            spawn_offset: 0,
            embers: Vec::new(),
            drawn_embers: Vec::new(),
            blink: None,
            slash: Slash::new(),
            drawn_slash: Slash::new(),
            cry: None,
            restart: None,
            timer: 0,
            timer_alive: false,
            boot_restart: false,
            menu: None,
            continue_load: None,
            mystery_gift: None,
            clear_save: None,
            menu_draw_until: 0,
        }
    }

    pub fn new(game: FireRedGame) -> Self {
        Self::from_boxed(Box::new(game))
    }

    /// `CB2_InitTitleScreen`：菜单那边按 B（`Task_ReturnToTileScreen`）回来的
    /// 时候把整条启动链重来一遍 —— `ResetTasks` / `ResetSpriteData` /
    /// `DmaFill16(…, PLTT, …)` / `Task_FlameSpawner` 的 `TitleScreen_srand(
    /// taskId, tOff_Seed, 30840)` 全都从零开始。
    fn restart_title(&mut self) {
        *self.startup = Startup::new();
        self.rng = 30840;
        self.spawn_timer = 0;
        self.spawn_delay = 0;
        self.spawn_seeded = false;
        self.spawn_offset = 0;
        self.embers.clear();
        self.drawn_embers.clear();
        self.blink = None;
        self.slash = Slash::new();
        self.drawn_slash = Slash::new();
        self.cry = None;
        self.restart = None;
        self.timer = 0;
        self.timer_alive = false;
        self.menu = None;
        self.continue_load = None;
        self.mystery_gift = None;
        self.clear_save = None;
        self.menu_draw_until = 0;
    }

    /// 把游戏本体交给开机链：调用方拿到就建一份新的
    /// [`crate::boot::BootScreens`]（从版权页起，且**不做**开机那次的
    /// `LoadGameSave` / `Sav2_ClearSetDefault` —— 那条路是
    /// `CB2_InitCopyrightScreenAfterBootup` 才有的，src/intro.c:1002-1010）。
    /// 这里给 `TitleScreen` 换上一份 `PalletTown` 的空壳：交棒之后调用方立刻把它
    /// 丢掉，这份壳不会再跑一帧（和 `BootScreens::update` 交出去时同一个写法）。
    #[inline(never)]
    pub fn take_boot_restart_boxed(&mut self) -> Option<Box<FireRedGame>> {
        if !self.boot_restart {
            return None;
        }
        self.boot_restart = false;
        let placeholder = FireRedGame::new_boxed("PalletTown").ok()?;
        Some(std::mem::replace(&mut self.game, placeholder))
    }

    pub fn take_boot_restart(&mut self) -> Option<FireRedGame> {
        self.take_boot_restart_boxed().map(|b| *b)
    }

    /// `SignalEndTitleScreenPaletteSomethingTask()`（src/title_screen.c:859-863）：
    /// 给闪动任务打上 `data[15]` —— 它在淡出结束之后自毁。
    fn signal_blink_end(&mut self) {
        if let Some(blink) = self.blink.as_mut() {
            blink.end_signal = true;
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

    /// `CreateSprite` (src/sprite.c): the **lowest free** slot — the same walk
    /// the ROM's flame callback goes through, so the embers' Z order and the
    /// 64-slot ceiling come out identical.
    fn free_ember_slot(&self) -> Option<usize> {
        (0..TITLE_SPRITES).find(|slot| {
            *slot != BLANK_SPRITE_SLOT
                && *slot != SLASH_SPRITE_SLOT
                && !self.embers.iter().any(|e| e.slot == *slot)
        })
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
        let blank = self.title_rand() % 16 < 8;
        self.spawn_ember(x * 16, y * 16, vx, vy, blank);
        for &dx in &FLAME_X_POSITIONS {
            self.spawn_ember(
                (self.spawn_offset as i32 + dx as i32) * 16,
                y * 16,
                vx,
                vy,
                false,
            );
            vx = (self.title_rand() % 4) as i32 - 2;
            vy = (self.title_rand() % 8) as i32 - 16;
        }
        self.spawn_offset = (self.spawn_offset + 1) % 4;
    }

    /// `CreateFlameSprite`: the sprite, or nothing at all when `gSprites` has
    /// no free slot (`CreateSprite` returns `MAX_SPRITES` and the ROM skips
    /// the write). The blank flames are created exactly like the visible ones
    /// — they take a slot and keep it for their whole life.
    fn spawn_ember(&mut self, sx: i32, sy: i32, vx: i32, vy: i32, blank: bool) {
        let Some(slot) = self.free_ember_slot() else {
            return;
        };
        self.embers.push(TitleEmber { sx, sy, vx, vy, age: 0, slot, blank });
    }

    /// SpriteCallback_TitleScreenFlame + anim aging.
    fn update_embers(&mut self) {
        for e in &mut self.embers {
            e.age += 1;
            e.sx -= e.vx;
            e.sy += e.vy;
        }
        self.embers.retain(|e| {
            e.age <= EMBER_LIFE
                && (e.sx >> 4) >= -8
                && (e.sy >> 4) >= 16
                && (e.sy >> 4) <= 200
        });
    }

    /// `Task_TitleScreen_BlinkPressStart`'s own body. The task counts frames
    /// and, when the count reaches the phase's period, flips the text black or
    /// back. Only slot 15 is touched — the layer that carries the copyright
    /// line and the PRESS START text.
    ///
    /// `fade_active` is `gPaletteFade.active`: once `end_signal` is up (the CRY
    /// or RESTART beat's `SignalEndTitleScreenPaletteSomethingTask`) the task
    /// dies with the fade (`if (data[14] && !gPaletteFade.active) DestroyTask`,
    /// :819-822) — the ROM also re-blends slot 15 by the fade's own `y` when a
    /// flip lands mid-fade (:851-854); the port does that blend per pixel at
    /// draw time, so nothing to do here.
    fn tick_blink(&mut self, fade_active: bool) {
        let Some(blink) = self.blink.as_mut() else {
            return;
        };
        if blink.end_signal && fade_active {
            blink.ending = true;
        }
        if blink.ending && !fade_active {
            self.blink = None;
            return;
        }
        let period = if blink.phase { 30 } else { 60 };
        blink.counter += 1;
        if blink.counter < period {
            return;
        }
        blink.counter = 0;
        blink.phase = !blink.phase;
        let black = blink.phase;
        for i in 0..5 {
            self.startup.bgs.copy_pal[1 + i] = if black {
                pal5(BG_PAL, 6)
            } else {
                pal5(BG_PAL, 1 + i)
            };
        }
    }
}

impl TitleScreen {
    /// Advance one GB frame: the startup's own scenes until they hand over,
    /// then ember particles + menu flow until a menu entry starts the game,
    /// then the overworld takes over.
    pub fn click_to_move(&mut self, x: f32, y: f32) -> bool {
        self.started && self.frame > self.menu_draw_until && self.game.click_to_move(x, y)
    }

    pub fn cancel_navigation(&mut self) { self.game.cancel_navigation(); }

    pub fn enable_touch_ui(&mut self, enabled: bool) { self.game.enable_touch_ui(enabled); }
    pub fn pointer_down(&mut self, id: u64, x: f32, y: f32) { if self.started { self.game.pointer_down(id,x,y); } }
    pub fn pointer_move(&mut self, id: u64, x: f32, y: f32) { if self.started { self.game.pointer_move(id,x,y); } }
    pub fn pointer_up(&mut self, id: u64, x: f32, y: f32) -> bool { self.started && self.game.pointer_up(id,x,y) }
    pub fn pointer_cancel(&mut self) { self.game.pointer_cancel(); }

    pub fn touch_ui_snapshot(&mut self) -> serde_json::Value {
        if self.started { self.game.touch_ui_snapshot() } else { serde_json::Value::Null }
    }

    pub fn touch_ui_action(&mut self, revision: u32, action: &str) -> bool {
        self.started && self.game.touch_ui_action(revision, action)
    }

    pub fn update(&mut self, input: &InputState) {
        if self.started && (self.game.resume_naming_callback() || self.game.resume_field_easy_chat_callback() || self.game.resume_diploma_callback()) { return; }
        let pointer_input=if self.started {self.game.prepare_pointer_input(input)} else {None};
        let input=pointer_input.as_ref().unwrap_or(input);
        crate::game::set_input_button_mode(self.game.button_mode);
        let processed = crate::game::read_keys(input);
        self.update_processed(&processed);
    }

    /// Read-only observation for the opt-in web/native playtest harness.
    /// Use the native protocol's full UI-owner state; the compact replay
    /// snapshot deliberately omits active Mail/Easy Chat tasks and printers.
    /// Input and callback ownership still use the ordinary platform loop.
    pub fn runtime_debug_snapshot_json(&self)->String {
        serde_json::json!({"scene":"title","frame":self.frame,"started":self.started,
            "title_running":self.startup.run,"title_init":self.startup.init,
            "title_scene":format!("{:?}",self.startup.scene),"title_timer":self.timer,
            "restart":self.restart.is_some(),
            "visible_lit":self.startup.visible.logo_shown && self.startup.visible.field_lit && self.startup.visible.copy_lit,
            "main_menu":self.menu.is_some(),"main_menu_state":self.menu.as_ref().map(|m|m.debug_snapshot()),
            "cry":self.cry.is_some(),
            "mystery_gift":self.mystery_gift.as_ref().map(|gift|serde_json::json!({"phase":format!("{:?}",gift.phase()),"ready":gift.ready(),"options":gift.menu_options(),"notice":gift.notice_symbol(),"stamps":gift.saved_stamps().into_iter().map(|(sp,tid)|serde_json::json!({"species":sp,"trainer_id":tid})).collect::<Vec<_>>(),"max_stamps":gift.saved_max_stamps(),"native_snapshot":gift.native_snapshot()})),
            "clear_save":self.clear_save.as_ref().map(|cs|cs.debug_snapshot()),
            "game":self.game.debug_server_state()}).to_string()
    }

    fn update_processed(&mut self, input: &InputState) {
        self.game.advance_vblank_rng();
        if self.game.process_help_callback_with_play_time(input, self.started) { return; }
        let was_running = self.startup.run;
        self.update_title_callback(input);
        self.game.finish_pointer_frame();
        if !was_running && self.startup.run {
            self.game.help.set_context(1);
            self.game.enable_help_for_current_playback();
        }
        if self.started { self.game.refresh_help_context(); }
        self.game.finish_outer_sound_frame_if_unconsumed();
    }

    fn update_title_callback(&mut self, input: &InputState) {
        self.frame = self.frame.wrapping_add(1);
        if self.continue_load.is_some()
            || self.clear_save.is_some()
            || self.mystery_gift.is_some()
        {
            self.update_title_modal_screens(input);
            return;
        }
        // `VBlankCB` 的 `if (sTitleScreenTimerTaskId != TASK_NONE) data[0]++`
        // （src/title_screen.c:427-428）：VBlank 在每帧末尾跑，等于下一帧的帧首。
        // 计时任务造出来的那一帧末尾也要 +1（那一帧的帧首它还不存在）。
        if self.timer_alive {
            self.timer += 1;
            if self.timer >= TITLE_TIMER_FRAMES {
                self.timer_alive = false;
            }
        }
        if self.started {
            if self.frame > self.menu_draw_until {
                self.menu = None;
                self.cry = None;
                if self.embers.capacity() > 0 {
                    self.embers = Vec::new();
                }
                if self.drawn_embers.capacity() > 0 {
                    self.drawn_embers = Vec::new();
                }
            } else {
                self.drawn_embers.clear();
                self.drawn_embers.extend_from_slice(&self.embers);
            }
            self.game.update_game_callback(input);
            return;
        }
        self.drawn_embers.clear();
        self.drawn_embers.extend_from_slice(&self.embers);
        self.drawn_slash = self.slash;
        self.startup.visible.copy_pal = self.startup.bgs.copy_pal;
        self.update_unstarted_title_callback(input);
    }

    #[inline(never)]
    fn update_title_modal_screens(&mut self, input: &InputState) {
        if let Some((_, remaining)) = &mut self.continue_load {
            *remaining -= 1;
            if *remaining == 0 {
                self.menu = None;
                let (save, _) = self.continue_load.take().unwrap();
                self.game.finish_local_continue(&save);
                drop(save);
                self.started = true;
            }
            return;
        }
        if let Some(cs) = &mut self.clear_save {
            let mut do_clear = false;
            let done = cs.tick(input, || {
                do_clear = true;
            });
            for sound in cs.take_sounds() {
                self.game.sfx.play(sound);
            }
            if do_clear {
                self.game.clear_all_save_data();
            }
            if done {
                self.clear_save = None;
                self.game.request_soft_reset();
                self.restart_title();
            }
            return;
        }
        if let Some(gift) = &mut self.mystery_gift {
            let exit = gift.tick_owned(input, self.game.sfx.fanfare_task_active(), |save| {
                self.game.save_slot.write_regular_state(save, false)
            });
            for sound in gift.take_sounds() {
                if sound&0x8000!=0 {self.game.sfx.fanfare(sound&0x7fff);}else{self.game.sfx.play(sound);}
            }
            if exit { self.restart_title(); }
        }
    }

    #[inline(never)]
    fn update_unstarted_title_callback(&mut self, input: &InputState) {
        let mut skipped = false;
        if !self.startup.run {
            // `CB2_InitTitleScreen` and the scenes it hands to. The ROM's
            // `Task_TitleScreenMain` lets A/B/START cut the intro short (its
            // `if`/`else` means the press cannot also start the CRY that
            // frame); on the natural `Scene::Run` handoff frame (`case 0`
            // falling through to `case 1` in `SetTitleScreenScene_Run`),
            // `A`/`START` is NOT swallowed by startup skip.
            let want_skip = input.is_just_pressed(GbButton::A)
                || input.is_just_pressed(GbButton::B)
                || input.is_just_pressed(GbButton::Start);
            skipped = want_skip && self.startup.init >= 3 && self.startup.scene != Scene::Run;
            self.startup.tick(&mut self.game, want_skip);
            // `CreateTask(Task_TitleScreenTimer, 2)`（src/title_screen.c:386）：
            // case 2 办完的那一帧把计时任务造出来（和主任务同格）。`gMain.state`
            // 到 3 就是那一格。
            if self.startup.init >= 3 && !self.timer_alive {
                self.timer = 0;
                self.timer_alive = true;
            }
            if !self.startup.run {
                return;
            }
        }
        // `SetTitleScreenScene_Run`'s case 0 makes the blink task, and a task
        // made there ticks for the first time on the frame after. The blink is
        // priority 0, so it runs *before* the scene (`Task_TitleScreenMain`, 4)
        // — including its `gPaletteFade.active` view, which is the one the
        // previous frame's `UpdatePaletteFade` left behind.
        let fade_active = self
            .restart
            .as_ref()
            .is_some_and(|r| r.fade.active)
            || self.cry.as_ref().is_some_and(|c| c.fade.active);
        if self.blink.is_none() {
            self.blink = Some(BlinkPressStart::default());
            self.slash = Slash::new();
        } else {
            self.tick_blink(fade_active);
        }
        // ---- `TITLESCREENSCENE_RESTART`（src/title_screen.c:667-706）----
        // 主任务是 `RunTasks` 里优先级 4 的那只（闪动任务 0 在它前面），而 slash 是
        // **精灵**、回调跑在 `AnimateSprites`（所有任务之后）—— 所以 case 0 的
        // `DeactivateSlashSprite` 得挨着同一帧的 `slash.tick()`、并且排在它前面：
        // case 1 下一帧就问 `IsSlashSpriteDeactivated`。（CRY 那一拍同样晚一帧也
        // 看不出来 —— 它的 case 1 先等 90 帧。）
        if self.restart.is_some() {
            // 画的是上一帧写进缓冲的系数（`CB2_TitleScreenRun` 的尾巴每帧走一步
            // `UpdatePaletteFade`）。
            self.startup.visible.restart_y = self.restart.as_ref().and_then(|r| r.applied_y);
            let handover = {
                let restart = self.restart.as_mut().unwrap();
                restart.tick(&mut self.game, &mut self.slash)
            };
            let applied = self.restart.as_mut().unwrap().fade.step();
            if let Some((y, _c, _s)) = applied {
                self.restart.as_mut().unwrap().applied_y = Some(y);
            }
            if handover {
                // `SetMainCallback2(CB2_InitCopyrightScreenAfterTitleScreen)`
                // （:703）：屏幕从下一帧起归开机链（版权页那一屏）。这一帧还是
                // 标题屏自己的最后一帧（已经全黑）。
                self.game.help.disable();
                self.boot_restart = true;
            }
            if self.restart.as_ref().is_some_and(|r| r.signalled) {
                self.restart.as_mut().unwrap().signalled = false;
                self.signal_blink_end();
            }
        }
        // The slash is a sprite, not a task: `CreateSprite`'s own frame is
        // the first its callback runs on, so it ticks on its first frame too.
        self.slash.tick();
        if self.spawn_timer >= self.spawn_delay {
            self.spawn_timer = 0;
            if self.spawn_seeded {
                self.spawn_ember_burst();
            } else {
                self.spawn_seeded = true;
            }
        }
        self.spawn_timer += 1;
        self.update_embers();

        // ---- `TITLESCREENSCENE_CRY`（:708-745）与它递过去的 CB2_InitMainMenu ----
        if self.menu.is_some() {
            self.step_title_active_menu(input);
            return;
        }
        if self.cry.is_some() {
            self.step_title_active_cry();
            return;
        }
        // 启动幕里被"跳过"吃掉的那一下不会顺手把 CRY 也点了（原作那一格的 if/else）,
        // 所以要挡掉打过跳过的这一帧。
        if skipped {
            return;
        }
        // 这一帧的场景就是 RESTART（上面已经走过它那五格），`SetTitleScreenScene_Run`
        // 的 case 1 不再跑 —— 原作那边 `sSceneFuncs[tSceneNum]` 只认一个。
        if self.restart.is_some() {
            return;
        }
        // `SetTitleScreenScene_Run` 的 case 1（:647-653）—— 原作那一格是 if/else 链,
        // 顺序照抄：先 `JOY_NEW(A | START)` 进 CRY，**否则**才看计时任务在不在
        // （`!FuncIsActiveTask(Task_TitleScreenTimer)`；它到点就把 id 清成
        // `TASK_NONE`，见 `update` 的开头，主任务同一帧就看得见）。
        if input.is_held(GbButton::Up)
            && input.is_held(GbButton::Select)
            && input.is_held(GbButton::B)
        {
            self.open_title_clear_save();
        } else if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::Start) {
            self.cry = Some(Box::new(CryScene::new()));
        } else if !self.timer_alive && self.timer >= TITLE_TIMER_FRAMES {
            self.restart = Some(RestartScene::new());
        }
    }

    #[inline(never)]
    fn open_title_clear_save(&mut self) {
        self.slash.deactivate = true;
        self.game.help.disable();
        self.game.sfx.stop_all();
        self.clear_save = Some(Box::new(crate::clear_save_screen::ClearSaveScreen::new()));
    }

    #[inline(never)]
    fn step_title_active_menu(&mut self, input: &InputState) {
        let input = input.clone();
        let exit = self.menu.as_mut().unwrap().tick(&input);
        match exit {
            None => {}
            Some(crate::main_menu::MenuExit::Continue(state)) => {
                self.game.leave_help_startup_owner();
                let takes_immediate = state
                    .quest_log
                    .as_ref()
                    .is_some_and(|s| s.start_types().iter().any(|&t| t != 0))
                    || (state.continue_game_warp_status
                        && state.continue_game_warp.and_then(|w| w.map()).is_some());
                if takes_immediate {
                    self.menu = None;
                }
                match self.game.start_continue_playback_or_warp_owned(state) {
                    Ok(()) => {
                        self.menu = None;
                        self.started = true;
                    }
                    Err(state) => {
                        self.continue_load = Some((state, FireRedGame::LOCAL_CONTINUE_VBLANKS));
                    }
                }
            }
            Some(crate::main_menu::MenuExit::MysteryGift(state)) => {
                self.open_title_mystery_gift(state);
            }
            Some(crate::main_menu::MenuExit::NewGame) => {
                self.game.leave_help_startup_owner();
                let stale = !self.menu.as_ref().map(|m| m.palette_live()).unwrap_or(false);
                if firered_data::new_game::settings().enabled {
                    self.game = self.game.fresh_pallet_town_boxed(false);
                }
                self.game.start_intro_with_backdrop(if stale { RGB_WHITE } else { RGB_BLACK });
                if let Some(menu) = &mut self.menu {
                    menu.start_new_game_backdrop_black();
                }
                self.started = true;
                self.menu_draw_until = self.frame + 1;
            }
            Some(crate::main_menu::MenuExit::BackToTitle) => self.restart_title(),
        }
    }

    #[inline(never)]
    fn open_title_mystery_gift(&mut self, state: Box<SaveState>) {
        self.game.help.disable();
        self.game.sfx.bgm(329); // MUS_MYSTERY_GIFT, original songs.h
        #[cfg_attr(any(not(feature = "std"), target_arch = "wasm32"), allow(unused_mut))]
        let mut mg = crate::mystery_gift_menu::MysteryGiftMenu::new(state);
        #[cfg(all(feature = "std", not(target_arch = "wasm32")))]
        if let Some(ref hub) = self.game.link.hub_dir {
            mg.set_link_dir(Some(hub.clone()));
        }
        self.mystery_gift = Some(Box::new(mg));
        self.menu = None;
    }

    #[inline(never)]
    fn step_title_active_cry(&mut self) {
        let Some(cry) = &mut self.cry else {
            return;
        };
        self.startup.visible.cry_y = cry.applied_y;
        let done = cry.tick(&mut self.game, &mut self.slash);
        if let Some((y, _c, _s)) = cry.fade.step() {
            if let Some(c) = self.cry.as_mut() {
                c.applied_y = Some(y);
            }
        }
        if self.cry.as_ref().is_some_and(|c| c.signalled) {
            self.cry.as_mut().unwrap().signalled = false;
            self.signal_blink_end();
        }
        if done {
            let status = self.cry.as_mut().and_then(|c| c.save.take());
            self.cry = None;
            self.embers = Vec::new();
            self.drawn_embers = Vec::new();
            let status = match status {
                None | Some(None) => crate::main_menu::SaveFileStatus::Empty,
                Some(Some(Ok(state))) => crate::main_menu::SaveFileStatus::Ok(state),
                Some(Some(Err(_))) => crate::main_menu::SaveFileStatus::Invalid,
            };
            self.menu = Some(crate::main_menu::MainMenu::new_boxed(status));
        }
    }

    /// Draw the current screen: the four BG layers (the startup's own frames
    /// and, unchanged, the settled title), the embers over them, the main menu
    /// once the CRY beat has handed over, or the live game once started.
    pub fn draw(&mut self, fb: &mut FrameBuffer) {
        if self.game.help.draw_if_owned(fb) { return; }
        self.draw_title_frame(fb);
    }

    fn draw_title_frame(&mut self, fb: &mut FrameBuffer) {
        if let Some(cs) = &self.clear_save {
            cs.draw(fb);
            return;
        }
        if let Some(gift) = &self.mystery_gift {
            gift.draw(fb);
            return;
        }
        if self.started && self.frame > self.menu_draw_until {
            self.menu = None;
            self.game.draw(fb);
            return;
        }
        if let Some(menu) = &self.menu {
            // `CB2_MainMenu`：整屏就是那条 BG0（菜单自己的 tilemap + char 数据）。
            // 交棒之后的那一两帧也走这里 —— 回调换了，画面还没换。
            menu.draw(fb);
            return;
        }
        if self.startup.run {
            let v=&self.startup.visible;
            let fade=match (v.cry_y,v.restart_y) {
                (Some(y),_) => ([255,255,255],y.max(0) as u32),
                (_,Some(y)) => ([0,0,0],y.max(0) as u32),
                _ => ([0,0,0],0),
            };
            if crate::studio_ui::draw("title",fb,self.frame,fade){return;}
        }
        #[cfg(target_os = "none")]
        {
            self.startup.draw(fb, &[], &self.drawn_slash);
            return;
        }
        #[cfg(not(target_os = "none"))]
        self.with_ember_layer(|embers| self.startup.draw(fb, embers, &self.drawn_slash));
    }

    /// Expose a zero-framebuffer Hardware `Mode 0` presentation snapshot when `TitleScreen`
    /// itself is active (before `MainMenu` / `FireRedGame` handoff).
    pub(crate) fn gba_title_view(&self) -> Option<crate::gba_ppu::GbaTitleView<'_>> {
        if self.game.help.in_help != 0
            || self.clear_save.is_some()
            || self.mystery_gift.is_some()
            || (self.started && self.frame > self.menu_draw_until)
            || self.menu.is_some()
            || firered_data::studio_title_art::layer("box").is_some()
            || firered_data::studio_title_art::layer("logo").is_some()
            || firered_data::studio_title_art::layer("field").is_some()
            || firered_data::studio_title_art::layer("copyright").is_some()
        {
            return None;
        }
        let v = &self.startup.visible;
        let win0 = if v.win.on {
            let l = v.win.left.clamp(0, GBA_SCREEN_WIDTH as i32) as u8;
            let r = v.win.right.clamp(0, GBA_SCREEN_WIDTH as i32) as u8;
            let out_bits = u8::from(v.win.outside[0])
                | (u8::from(v.win.outside[1]) << 1)
                | (u8::from(v.win.outside[2]) << 2)
                | (u8::from(v.win.outside[3]) << 3);
            Some((l, r, out_bits))
        } else {
            None
        };
        let slash_objwin = if !self.drawn_slash.invisible && v.logo_shown && !v.lighten_bg1 {
            let sx = self.drawn_slash.x - 32;
            let sy = self.drawn_slash.y - 32;
            if sx > -64 && sx < GBA_SCREEN_WIDTH as i32 && sy > -64 && sy < GBA_SCREEN_HEIGHT as i32 {
                Some((sx as i16, sy as i16))
            } else {
                None
            }
        } else {
            None
        };

        let mut pal_h = 0x7170_CBF2_9CE4_8422u64;
        let mix = |acc: u64, val: u64| (acc ^ val).wrapping_mul(0x0100_0000_01B3);
        pal_h = mix(
            pal_h,
            u64::from(v.logo_shown)
                | (u64::from(v.copy_lit) << 1)
                | (u64::from(v.field_lit) << 2)
                | ((v.cry_y.unwrap_or(-99) as u32 as u64) << 8)
                | ((v.restart_y.unwrap_or(-99) as u32 as u64) << 24)
                | ((v.logo_fade.unwrap_or(-999) as u32 as u64) << 40),
        );
        for &c in &v.copy_pal {
            pal_h = mix(pal_h, u64::from(c));
        }
        for &c in &v.box_art {
            pal_h = mix(pal_h, u64::from(c));
        }

        let mut oam_h = 0x7172_9E37_79B9_7F4Au64;
        if let Some((sx, sy)) = slash_objwin {
            oam_h = mix(oam_h, 0x51A5_0000_0000 | ((sx as u16 as u64) << 16) | (sy as u16 as u64));
        }
        for e in &self.drawn_embers {
            if !e.blank {
                let gx = (e.sx >> 4) - 8;
                let gy = (e.sy >> 4) - 8;
                if gx > -16 && gx < 240 && gy > -16 && gy < 160 {
                    let mut fi = 0u64;
                    for (i, start) in EMBER_ANIM_START.iter().enumerate() {
                        if e.age > *start {
                            fi = i as u64;
                        }
                    }
                    oam_h = mix(
                        oam_h,
                        ((e.slot as u64) << 40)
                            | (fi << 32)
                            | ((gx as u16 as u64) << 16)
                            | (gy as u16 as u64),
                    );
                }
            }
        }

        Some(crate::gba_ppu::GbaTitleView {
            bg2_hofs: (v.win.bg2_offset() & 0x1FF) as u16,
            logo_shown: v.logo_shown,
            copy_lit: v.copy_lit,
            field_lit: v.field_lit,
            lighten_bg1: v.lighten_bg1,
            win0,
            slash_objwin,
            pal_key: pal_h.max(1),
            oam_key: oam_h.max(1),
            title: self,
        })
    }

    pub(crate) fn fill_gba_title_palettes(
        &self,
        bg_pltt: &mut [[u16; 16]; 16],
        obj_pltt0: &mut [u16; 16],
    ) {
        let v = &self.startup.visible;
        let (blend_to, blend_y) = match (v.cry_y, v.restart_y) {
            (Some(y), _) => (RGB_WHITE, y),
            (None, Some(y)) => (RGB_BLACK, y),
            (None, None) => (RGB_BLACK, 0),
        };
        let cry = |c5: u16| blend_entry(c5, blend_to, blend_y);

        // Slots 0..13 (`0..208`): 8bpp Logo palette (+ backdrop at `[0][0]`):
        bg_pltt[0][0] = cry(0);
        for idx in 1..208usize {
            let src = if v.logo_shown {
                match v.logo_fade {
                    Some(y) => blend_entry(pal5(LOGO_ART_PAL, idx), RGB_SWEEP, y),
                    None => 0,
                }
            } else {
                0
            };
            bg_pltt[idx >> 4][idx & 15] = cry(src);
        }
        // Slot 13 (`208..224`): 4bpp Box Art (Charizard):
        bg_pltt[13][0] = 0;
        for i in 1..16 {
            bg_pltt[13][i] = cry(v.box_art[i]);
        }
        // Slot 14 (`224..240`): 4bpp Field Border (`BG3`):
        bg_pltt[14][0] = 0;
        for i in 1..16 {
            bg_pltt[14][i] = if v.field_lit {
                cry(pal5(BG_PAL, i))
            } else {
                cry(0)
            };
        }
        // Slot 15 (`240..256`): 4bpp Copyright + Blinking PRESS START (`BG2`):
        bg_pltt[15][0] = 0;
        for i in 1..16 {
            bg_pltt[15][i] = if v.copy_lit {
                cry(v.copy_pal[i])
            } else {
                cry(0)
            };
        }

        // OBJ Palette Bank 0 (`title_flames.bin` exact 8 BGR555 colors):
        obj_pltt0[0] = 0;
        for (i, &c5) in TITLE_FLAME_PAL5.iter().enumerate() {
            obj_pltt0[i] = if i == 0 { 0 } else { cry(c5) };
        }
        for i in TITLE_FLAME_PAL5.len()..16 {
            obj_pltt0[i] = 0;
        }
    }

    pub(crate) fn fill_gba_title_oam(
        &self,
        slash_objwin: Option<(i16, i16)>,
        staged_oam: &mut [u16; 512],
    ) {
        for i in 0..128 {
            staged_oam[i * 4] = 0x0200;
            staged_oam[i * 4 + 1] = 0;
            staged_oam[i * 4 + 2] = 0;
            staged_oam[i * 4 + 3] = 0;
        }
        let mut next_slot = 0usize;
        if let Some((sx, sy)) = slash_objwin {
            // 64x64 Square (`shape=0, size=3`) `ST_OAM_OBJ_WINDOW` (`0x0800`) at OBJ tile 64:
            staged_oam[0] = ((sy as i32 & 0xFF) as u16) | 0x0800;
            staged_oam[1] = ((sx as i32 & 0x1FF) as u16) | (3 << 14);
            staged_oam[2] = 64;
            next_slot = 1;
        }

        #[derive(Clone, Copy)]
        struct OamEmber {
            gx: i16,
            gy: i16,
            slot: u8,
            tile: u16,
        }
        let mut active = [OamEmber {
            gx: 0,
            gy: 0,
            slot: 0,
            tile: 0,
        }; 64];
        let mut count = 0usize;
        for e in &self.drawn_embers {
            if !e.blank && count < active.len() {
                let gx = (e.sx >> 4) - 8;
                let gy = (e.sy >> 4) - 8;
                // Cull off-screen embers before 8-bit OAM Y wrapping (`-128..-16` would wrap to `128..240`!):
                if gx <= -16 || gx >= 240 || gy <= -16 || gy >= 160 {
                    continue;
                }
                let mut fi = 0usize;
                for (i, start) in EMBER_ANIM_START.iter().enumerate() {
                    if e.age > *start {
                        fi = i;
                    }
                }
                active[count] = OamEmber {
                    gx: gx as i16,
                    gy: gy as i16,
                    slot: e.slot as u8,
                    tile: (fi * 4) as u16,
                };
                count += 1;
            }
        }
        if count > 1 {
            // Back-to-front painter order: `(gy, Reverse(slot))` -> reverse for front-to-back OAM!
            active[..count].sort_unstable_by_key(|e| (e.gy, std::cmp::Reverse(e.slot)));
        }
        for idx in (0..count).rev() {
            if next_slot >= 128 {
                break;
            }
            let e = active[idx];
            staged_oam[next_slot * 4] = (e.gy as i32 & 0xFF) as u16; // 16x16 Square, normal
            staged_oam[next_slot * 4 + 1] = ((e.gx as i32 & 0x1FF) as u16) | (1 << 14);
            staged_oam[next_slot * 4 + 2] = e.tile | (3 << 10); // Priority 3, OBJ pal 0
            next_slot += 1;
        }
    }

    pub(crate) fn fill_gba_title_scanlines(&self, dma0_table: &mut [u16; 161]) {
        let v = &self.startup.visible;
        for y in 0..160 {
            dma0_table[y] = u16::from(v.scanlines[y].min(16));
        }
        dma0_table[160] = 0;
    }

    pub(crate) fn gba_mode3_hw_fade(&self) -> Option<(u64, bool, u8)> {
        if self.game.help.in_help != 0
            || self.clear_save.is_some()
            || self.mystery_gift.is_some()
        {
            return None;
        }
        if self.started && self.frame > self.menu_draw_until {
            if self.continue_load.is_some() {
                return Some((0, false, 16));
            }
            return self.game.gba_mode3_hw_fade();
        }
        if let Some(menu) = &self.menu {
            return menu.gba_mode3_hw_fade();
        }
        let v = &self.startup.visible;
        if let Some(y) = v.cry_y {
            if y > 0 {
                return Some((0, true, y.min(16) as u8));
            }
        }
        if let Some(y) = v.restart_y {
            if y > 0 {
                return Some((0, false, y.min(16) as u8));
            }
        }
        None
    }

    pub(crate) fn gba_mode3_hw_fade_underlay_key(&self) -> Option<u64> {
        if self.started && self.frame > self.menu_draw_until && self.continue_load.is_none() {
            return self.game.gba_mode3_hw_fade_underlay_key();
        }
        None
    }

    pub(crate) fn draw_gba_mode3_hw_fade_base(&mut self, fb: &mut FrameBuffer) {
        if self.started && self.frame > self.menu_draw_until && self.continue_load.is_none() {
            self.menu = None;
            self.game.draw_gba_mode3_hw_fade_base(fb);
            return;
        }
        if let Some(menu) = &self.menu {
            menu.draw_unblended(fb);
            return;
        }
        self.draw(fb);
    }

    pub(crate) fn static_mode3_frame_key(&self) -> Option<u64> {
        if self.game.help.in_help != 0 || self.clear_save.is_some() || self.mystery_gift.is_some() {
            return None;
        }
        if self.started && self.frame > self.menu_draw_until {
            if self.continue_load.is_some() {
                return None;
            }
            return self.game.static_mode3_frame_key();
        }
        if let Some(menu) = &self.menu {
            return menu.static_mode3_frame_key();
        }
        None
    }

    pub(crate) fn mode3_underlay_key(&self) -> Option<u64> {
        if self.game.help.in_help != 0
            || self.clear_save.is_some()
            || self.mystery_gift.is_some()
            || self.continue_load.is_some()
        {
            return None;
        }
        if self.started && self.frame > self.menu_draw_until {
            return self.game.mode3_underlay_key();
        }
        None
    }

    pub(crate) fn try_draw_mode3_incremental(
        &mut self,
        fb: &mut FrameBuffer,
        prev_underlay_key: Option<u64>,
    ) -> Option<u64> {
        if self.game.help.in_help != 0
            || self.clear_save.is_some()
            || self.mystery_gift.is_some()
            || self.continue_load.is_some()
        {
            return None;
        }
        if self.started && self.frame > self.menu_draw_until {
            self.menu = None;
            return self.game.try_draw_mode3_incremental(fb, prev_underlay_key);
        }
        None
    }



    #[cfg(test)]
    fn ember_layer(&self) -> Vec<Option<Rgba>> {
        let mut out = vec![None; GBA_SCREEN_WIDTH as usize * GBA_SCREEN_HEIGHT as usize];
        self.with_ember_layer(|layer| {
            for (dst, &c) in out.iter_mut().zip(layer.iter()) {
                if c.a != 0 {
                    *dst = Some(c);
                }
            }
        });
        out
    }

    /// Drifting ember particles (`Task_FlameSpawner`) as the OBJ layer's own
    /// pixels: one entry a pixel, `a == 0` where no sprite covers it.
    fn with_ember_layer(&self, f: impl FnOnce(&[Rgba])) {
        const FL: &[u8] = include_bytes!("../../../assets/title_flames.bin");
        const S: usize = 16;
        let mut layer_indices = [0usize; 64];
        let mut layer_len = 0usize;
        for (idx, e) in self.drawn_embers.iter().enumerate() {
            if !e.blank && layer_len < layer_indices.len() {
                layer_indices[layer_len] = idx;
                layer_len += 1;
            }
        }
        if layer_len == 0 {
            f(&[]);
            return;
        }
        layer_indices[..layer_len].sort_unstable_by_key(|&idx| {
            let e = &self.drawn_embers[idx];
            ((e.sy >> 4), std::cmp::Reverse(e.slot))
        });
        thread_local! {
            static EMBER_SCRATCH: std::cell::RefCell<Vec<Rgba>> =
                const { std::cell::RefCell::new(Vec::new()) };
        }
        EMBER_SCRATCH.with(|cell| {
            let mut out = cell.borrow_mut();
            let total = GBA_SCREEN_WIDTH as usize * GBA_SCREEN_HEIGHT as usize;
            if out.len() != total {
                out.resize(total, Rgba::new(0, 0, 0, 0));
            } else {
                out.fill(Rgba::new(0, 0, 0, 0));
            }
            for &idx in &layer_indices[..layer_len] {
                let e = &self.drawn_embers[idx];
                let (gx, gy) = ((e.sx >> 4) - 8, (e.sy >> 4) - 8);
                let mut fi = 0usize;
                for (i, start) in EMBER_ANIM_START.iter().enumerate() {
                    if e.age > *start {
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
                                out[dy as usize * GBA_SCREEN_WIDTH as usize + dx as usize] =
                                    Rgba::new(FL[si], FL[si + 1], FL[si + 2], 255);
                            }
                        }
                    }
                }
            }
            f(&out);
        });
    }
}

/// Exact 8 non-transparent `BGR555` colors present in `title_flames.bin` (plus slot 0 = transparent).
const TITLE_FLAME_PAL5: [u16; 9] = [0, 703, 6808, 9055, 18126, 18399, 20204, 21259, 24575];

/// Build all static Hardware `Mode 0` VRAM blocks for `TitleScreen` in place inside `scratch_u32[0..11264]`:
/// - `0..4096`: `Charblock 0` (`16 KiB` 8bpp `LOGO_ART`, `<= 170` unique tiles)
/// - `4096..8192`: `Charblock 1` (`16 KiB` 4bpp `BOX_ART` + `COPY_ART` + `FIELD_ART`, `<= 192` unique tiles)
/// - `8192..10240`: `Screenblocks 28..31` (`8 KiB`: `SB28=BG1`, `SB29=BG2`, `SB30=BG3`, `SB31=BG0`)
/// - `10240..11264`: `OBJ VRAM tiles 0..128` (`4 KiB`: `0..40` = 10 `16×16` flames, `64..128` = `64×64` Slash `OBJWIN`)
#[cfg_attr(
    all(target_os = "none", target_arch = "arm"),
    instruction_set(arm::a32)
)]
#[inline(never)]
fn pack_gba_title_4bpp_layer(
    art: &[u8],
    pal_bank: u16,
    sb: &mut [u16],
    cb1: &mut [u32],
    ht: &mut [u16; 512],
    next_id: &mut usize,
) {
    let pal_bits = pal_bank << 12;
    let mut tile = [0u32; 8];
    for ty in 0..20usize {
        for tx in 0..32usize {
            let mut nz = 0u32;
            let mut h = 0x811C_9DC5u32;
            for r in 0..8usize {
                let off = (ty * 8 + r) * LAYER_W + tx * 8;
                let w = u32::from(art[off] & 15)
                    | (u32::from(art[off + 1] & 15) << 4)
                    | (u32::from(art[off + 2] & 15) << 8)
                    | (u32::from(art[off + 3] & 15) << 12)
                    | (u32::from(art[off + 4] & 15) << 16)
                    | (u32::from(art[off + 5] & 15) << 20)
                    | (u32::from(art[off + 6] & 15) << 24)
                    | (u32::from(art[off + 7] & 15) << 28);
                tile[r] = w;
                nz |= w;
                h = (h ^ w).wrapping_mul(0x0100_0193);
            }
            if nz == 0 {
                sb[ty * 32 + tx] = 0;
                continue;
            }
            let mut slot = (h as usize) & 511;
            let id = loop {
                let entry = ht[slot];
                if entry == 0 {
                    let alloc = if *next_id < 512 {
                        let id = *next_id;
                        *next_id += 1;
                        let base = id * 8;
                        for k in 0..8 {
                            cb1[base + k] = tile[k];
                        }
                        ht[slot] = id as u16;
                        id
                    } else {
                        0
                    };
                    break alloc;
                }
                let cand = entry as usize;
                let base = cand * 8;
                let mut eq = true;
                for k in 0..8 {
                    if cb1[base + k] != tile[k] {
                        eq = false;
                        break;
                    }
                }
                if eq {
                    break cand;
                }
                slot = (slot + 1) & 511;
            };
            sb[ty * 32 + tx] = if id == 0 { 0 } else { pal_bits | (id as u16) };
        }
    }
}

#[cfg_attr(
    all(target_os = "none", target_arch = "arm"),
    instruction_set(arm::a32)
)]
#[inline(never)]
pub(crate) fn build_gba_title_static_vram(scratch_u32: &mut [u32]) {
    if scratch_u32.len() < 11264 {
        return;
    }
    for w in &mut scratch_u32[..11264] {
        *w = 0;
    }
    let (cb0, rest) = scratch_u32[..11264].split_at_mut(4096);
    let (cb1, rest) = rest.split_at_mut(4096);
    let (sbs_u32, obj_u32) = rest.split_at_mut(2048);
    let sbs_u16 = unsafe { core::slice::from_raw_parts_mut(sbs_u32.as_mut_ptr() as *mut u16, 4096) };
    let (sb28_bg1, sbs_rest) = sbs_u16.split_at_mut(1024);
    let (sb29_bg2, sbs_rest) = sbs_rest.split_at_mut(1024);
    let (sb30_bg3, sb31_bg0) = sbs_rest.split_at_mut(1024);

    // 1. Deduplicate 8bpp `LOGO_ART` (`256×160`) into `cb0` (`16` u32 words/tile) + `sb31_bg0`:
    {
        let mut ht = [0u16; 512];
        let mut next_id = 1usize;
        let mut tile = [0u32; 16];
        for ty in 0..20usize {
            for tx in 0..32usize {
                let mut nz = 0u32;
                let mut h = 0x811C_9DC5u32;
                for r in 0..8usize {
                    let off = (ty * 8 + r) * LAYER_W + tx * 8;
                    let w0 = u32::from_le_bytes([
                        LOGO_ART[off],
                        LOGO_ART[off + 1],
                        LOGO_ART[off + 2],
                        LOGO_ART[off + 3],
                    ]);
                    let w1 = u32::from_le_bytes([
                        LOGO_ART[off + 4],
                        LOGO_ART[off + 5],
                        LOGO_ART[off + 6],
                        LOGO_ART[off + 7],
                    ]);
                    tile[r * 2] = w0;
                    tile[r * 2 + 1] = w1;
                    nz |= w0 | w1;
                    h = (h ^ w0).wrapping_mul(0x0100_0193);
                    h = (h ^ w1).wrapping_mul(0x0100_0193);
                }
                if nz == 0 {
                    sb31_bg0[ty * 32 + tx] = 0;
                    continue;
                }
                let mut slot = (h as usize) & 511;
                let id = loop {
                    let entry = ht[slot];
                    if entry == 0 {
                        let alloc = if next_id < 256 {
                            let id = next_id;
                            next_id += 1;
                            let base = id * 16;
                            for k in 0..16 {
                                cb0[base + k] = tile[k];
                            }
                            ht[slot] = id as u16;
                            id
                        } else {
                            0
                        };
                        break alloc;
                    }
                    let cand = entry as usize;
                    let base = cand * 16;
                    let mut eq = true;
                    for k in 0..16 {
                        if cb0[base + k] != tile[k] {
                            eq = false;
                            break;
                        }
                    }
                    if eq {
                        break cand;
                    }
                    slot = (slot + 1) & 511;
                };
                sb31_bg0[ty * 32 + tx] = id as u16;
            }
        }
    }

    // 2. Deduplicate 4bpp `BOX_ART` (pal 13), `COPY_ART` (pal 15), `FIELD_ART` (pal 14) into `cb1` (`8` u32/tile):
    {
        let mut ht = [0u16; 512];
        let mut next_id = 1usize;
        pack_gba_title_4bpp_layer(BOX_ART, 13, sb28_bg1, cb1, &mut ht, &mut next_id);
        pack_gba_title_4bpp_layer(COPY_ART, 15, sb29_bg2, cb1, &mut ht, &mut next_id);
        pack_gba_title_4bpp_layer(FIELD_ART, 14, sb30_bg3, cb1, &mut ht, &mut next_id);
    }

    // 3. Pack 10 `16×16` 4bpp flame frames into OBJ tiles `0..40`:
    const FL: &[u8] = include_bytes!("../../../assets/title_flames.bin");
    for fi in 0..10usize {
        let fbase = fi * 16 * 16 * 4;
        for ty in 0..2usize {
            for tx in 0..2usize {
                let tid = fi * 4 + ty * 2 + tx;
                for r in 0..8usize {
                    let mut w = 0u32;
                    for c in 0..8usize {
                        let px = (fbase + ((ty * 8 + r) * 16 + (tx * 8 + c)) * 4) as usize;
                        if FL[px + 3] != 0 {
                            let bgr = ((FL[px] as u16) >> 3)
                                | (((FL[px + 1] as u16) >> 3) << 5)
                                | (((FL[px + 2] as u16) >> 3) << 10);
                            let mut ci = 1u32;
                            for (pi, &pc) in TITLE_FLAME_PAL5.iter().enumerate().skip(1) {
                                if pc == bgr {
                                    ci = pi as u32;
                                    break;
                                }
                            }
                            w |= ci << (c * 4);
                        }
                    }
                    obj_u32[tid * 8 + r] = w;
                }
            }
        }
    }

    // 4. Pack `64×64` `SLASH_MASK` into OBJ tiles `64..128` for `ST_OAM_OBJ_WINDOW`:
    for ty in 0..8usize {
        for tx in 0..8usize {
            let tid = 64 + ty * 8 + tx;
            for r in 0..8usize {
                let mut w = 0u32;
                let row_off = (ty * 8 + r) * 64 + tx * 8;
                for c in 0..8usize {
                    if SLASH_MASK[row_off + c] != 0 {
                        w |= 1u32 << (c * 4);
                    }
                }
                obj_u32[tid * 8 + r] = w;
            }
        }
    }
}

// The native window loop drives TitleScreen through
// `dotzuki_renderer::window::run`; the module does not exist on wasm32, so
// the impl is native-only and the web crate forwards its own
// `dotzuki_web::GameLoop` to the inherent `update`/`draw` above.
#[cfg(all(feature = "desktop", not(target_arch = "wasm32")))]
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
#[path = "tests/title_help_title_tests.rs"]
mod help_title_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_diploma_printing_resumes_before_input_and_main_loop_clocks() {
        let mut title = TitleScreen::new(FireRedGame::diploma_printing_fixture());
        title.started = true;
        let keys = crate::game::input_keys_snapshot();
        let clocks = (title.frame, title.game.play_frames, title.game.rng.calls(), title.game.sfx.frame());
        let mut pulse = InputState::new();
        pulse.press(GbButton::A);
        pulse.press(GbButton::Start);
        for interrupt in 1..=7 {
            title.update(&pulse);
            assert_eq!(crate::game::input_keys_snapshot(), keys);
            assert_eq!(title.frame, clocks.0);
            assert_eq!(title.game.play_frames, clocks.1 + u64::from(interrupt == 7));
            assert_eq!(title.game.rng.calls(), clocks.2 + interrupt);
            assert_eq!(title.game.sfx.frame(), clocks.3 + interrupt as u32);
        }
        title.update(&InputState::new());
        assert_eq!(title.frame, clocks.0 + 1);
        assert_eq!(title.game.play_frames, clocks.1 + 2);
    }

    #[test]
    fn title_easy_chat_initialization_resumes_before_new_input_and_main_loop_clocks() {
        for kind in [0, 14] {
            let mut title = TitleScreen::new(FireRedGame::easy_chat_opening_fixture(kind));
            title.started = true;
            let keys = crate::game::input_keys_snapshot();
            let clocks = (title.frame, title.game.play_frames,
                title.game.rng.calls(), title.game.sfx.frame());
            let mut pulse = InputState::new();
            pulse.press(GbButton::A);
            pulse.press(GbButton::Start);
            title.update(&pulse);
            assert_eq!(crate::game::input_keys_snapshot(), keys);
            assert_eq!(title.frame, clocks.0);
            assert_eq!(title.game.play_frames, clocks.1 + 1);
            assert_eq!(title.game.rng.calls(), clocks.2 + 1);
            assert_eq!(title.game.sfx.frame(), clocks.3 + 1);
            let chat = title.game.profile_chat.as_ref().unwrap().debug_snapshot();
            assert_eq!(chat["owner"]["state"], 0);
            assert_eq!(chat["field_scene"], "Editing");
            title.update(&InputState::new());
            let chat = title.game.profile_chat.as_ref().unwrap().debug_snapshot();
            assert_eq!(chat["owner"]["state"], 1);
            assert!(chat["yes_no"].is_null(), "the unsampled START pulse did not enter confirmation");
            assert_eq!(title.game.play_frames, clocks.1 + 2);
        }
    }

    #[test]
    fn title_naming_loading_and_redraw_preserve_held_keys_and_discard_unsampled_pulses() {
        for hold in [false, true] {
            let mut title = TitleScreen::new(crate::game::pc_naming_loading_game());
            title.started = true;
            let naming = |t: &TitleScreen| {
                t.game.debug_server_state()["pc_storage"]["naming"].clone()
            };
            let mut a = InputState::new();
            a.press(GbButton::A);
            // Original box-template loader: InitBGs spans frames 3..4,
            // MainState_FadeIn spans 12..19. Held A cannot type at entry.
            for frame in 2..=41 {
                let keys = crate::game::input_keys_snapshot();
                let clocks = (title.frame, title.game.rng.calls(), title.game.sfx.frame());
                title.update(&a);
                if [4, 13, 14, 15, 16, 17, 18, 19].contains(&frame) {
                    assert_eq!(crate::game::input_keys_snapshot(), keys, "ReadKeys at {frame}");
                    assert_eq!(title.frame, clocks.0);
                } else {
                    assert_eq!(title.frame, clocks.0 + 1);
                }
                assert_eq!(title.game.rng.calls(), clocks.1 + 1);
                assert_eq!(title.game.sfx.frame(), clocks.2 + 1);
                assert_eq!(naming(&title)["name"], "");
                assert_eq!(naming(&title)["ready"], frame == 41);
            }
            title.update(&InputState::new());
            let mut select = InputState::new();
            select.press(GbButton::Select);
            title.update(&select);
            for _ in 0..80 {
                if naming(&title)["phase"].as_str().unwrap().starts_with("DeckRedraw") { break; }
                title.update(&InputState::new());
            }
            assert_eq!(naming(&title)["phase"], "DeckRedraw(1)");
            let keys = crate::game::input_keys_snapshot();
            let clocks = (title.frame, title.game.play_frames, title.game.rng.calls(), title.game.sfx.frame());
            title.update(&a);
            assert_eq!(crate::game::input_keys_snapshot(), keys);
            assert_eq!(title.frame, clocks.0, "resume the same title-shell callback");
            assert_eq!(title.game.play_frames, clocks.1 + 1);
            assert_eq!(title.game.rng.calls(), clocks.2 + 1);
            assert_eq!(title.game.sfx.frame(), clocks.3 + 1);
            assert_eq!(naming(&title)["ready"], true);
            assert_eq!(naming(&title)["name"], "");
            let released = InputState::new();
            title.update(if hold { &a } else { &released });
            assert_eq!(naming(&title)["name"], if hold { "a" } else { "" });
            title.update(&a);
            assert_eq!(naming(&title)["name"], "a");
        }
    }

    #[test]
    fn vblank_rng_survives_boot_title_and_game_handoffs_once_per_frame() {
        let game = FireRedGame::new("PalletTown").unwrap();
        assert_eq!((game.rng.state(), game.rng.calls()), (0, 0));
        let mut boot = crate::boot::BootScreens::new(game);
        let input = InputState::new();
        let mut expected = 0u32;
        let mut frames = 0;
        let game = loop {
            frames += 1;
            expected = expected.wrapping_mul(0x41c64e6d).wrapping_add(0x6073);
            if let Some(game) = boot.update(&input) { break game; }
            assert!(frames < 2000, "boot must hand over");
        };
        assert_eq!((game.rng.state(), game.rng.calls()), (expected, frames));
        let mut title = TitleScreen::new(game);
        // Title startup and its settled idle screen must share the same RNG,
        // despite their separate ember PRNG and early callback returns.
        for _ in 0..800 {
            title.update(&input);
            frames += 1;
            expected = expected.wrapping_mul(0x41c64e6d).wrapping_add(0x6073);
            assert_eq!((title.game.rng.state(), title.game.rng.calls()), (expected, frames));
        }
        title.game.start_intro();
        title.started = true;
        for _ in 0..200 {
            title.update(&input);
            frames += 1;
            expected = expected.wrapping_mul(0x41c64e6d).wrapping_add(0x6073);
            assert_eq!((title.game.rng.state(), title.game.rng.calls()), (expected, frames),
                "title delegates; it must not advance again before game.update");
        }
        let game = *std::mem::replace(&mut title.game, Box::new(FireRedGame::new("PalletTown").unwrap()));
        let mut restarted = crate::boot::BootScreens::after_title(game);
        let returned = loop {
            frames += 1;
            expected = expected.wrapping_mul(0x41c64e6d).wrapping_add(0x6073);
            if let Some(game) = restarted.update(&input) { break game; }
            assert!(frames < 5000);
        };
        assert_eq!((returned.rng.state(), returned.rng.calls()), (expected, frames));
    }

    #[test]
    fn vblank_rng_game_updates_match_original_post_seed_idle_traces() {
        // Real mGBA BPRE snapshots before runFrame. Replay only the segments
        // AFTER player reseeding (or rival frame 0), with the sampled raw
        // state supplied. This does not model Timer1 or native naming exit.
        let trace = include_str!("../tests/fixtures/naming_rng_live.csv");
        for name in ["boy", "girl", "rival"] {
            let rows: Vec<Vec<u32>> = trace.lines().skip(1).filter_map(|line| {
                let mut cells = line.split(',');
                if cells.next()? != name { return None; }
                let row: Vec<u32> = cells.map(|v| v.parse().unwrap()).collect();
                (row[0] >= if name == "rival" { 0 } else { 40 }).then_some(row)
            }).collect();
            let mut game = FireRedGame::new("PalletTown").unwrap();
            game.start_intro();
            game.rng = firered_data::EncounterRng::from_native_state(rows[0][1]);
            let input = InputState::new();
            for (index, row) in rows.iter().enumerate() {
                assert_eq!(game.rng.state(), row[1], "{name} original frame {}", row[0]);
                assert_eq!(game.rng.calls(), index as u64);
                if index + 1 < rows.len() { game.update(&input); }
            }
        }
    }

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

    /// The startup's frame with no embers on it.
    fn frame(s: &Startup) -> FrameBuffer {
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(GBA_SCREEN_WIDTH, GBA_SCREEN_HEIGHT),
            Rgba::BLACK,
        );
        s.draw(
            &mut fb,
            &[],
            &Slash::new(),
        );
        fb
    }

    /// The box art palette entry whose `TintPalette_GrayScale2` is the grey
    /// 16 — the layer's brightest, so the fade's steps read on it.
    fn grey_16_entry() -> usize {
        let mut pal = BoxPalette::black();
        pal.load();
        pal.tint_gray_scale2();
        pal.unfaded.iter().position(|c| *c == grey_color(16)).expect("a grey 16 entry")
    }

    /// The startup's beats, tick for tick — the ROM's own, measured through
    /// `scripts/title_compare.py`: the flash's first filled frame is boot 1465
    /// (its band centred on row 128, walking up four rows a frame), the box
    /// art's grey lands on 1598, and the window's sweep — the border's reveal,
    /// then the copyright line sliding in — runs 1642-1674.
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
        let entry = grey_16_entry();
        let mut grey_steps: Vec<(i32, u16)> = vec![(1459, s.bgs.box_art.faded[entry])];
        let mut beats = Vec::new();
        let mut window = Vec::new();
        let mut last = (s.init, s.scene, s.state);
        for i in 0..400i32 {
            if s.visible.lighten_bg1 {
                flash.push((1458 + i, band_centre(&s.visible.scanlines)));
            }
            let spot = s.bgs.box_art.faded[entry];
            if grey_steps.last().map(|(_, v)| *v) != Some(spot) {
                grey_steps.push((1459 + i, spot));
            }
            let win = (
                s.visible.win.on,
                s.visible.win.left,
                s.visible.win.right,
                s.visible.field_lit,
                s.visible.copy_lit,
            );
            if window.last().map(|(_, w)| *w) != Some(win) {
                window.push((1458 + i, win));
            }
            if (s.init, s.scene, s.state) != last {
                last = (s.init, s.scene, s.state);
                beats.push((1459 + i, s.init, s.scene, s.state));
            }
            if s.run {
                break;
            }
            tick(&mut s, &mut g);
        }
        // The flash: BG1's coverage, lit by a band whose centre starts at row
        // 128 and leaves the screen 34 ticks later.
        assert_eq!(flash.len(), 34, "the band is up for 34 frames");
        for (n, (frame, centre)) in flash.iter().enumerate() {
            assert_eq!(*frame, 1465 + n as i32, "one frame a step");
            assert_eq!(*centre, Some((128 - 4 * n as i32).max(0)), "four rows a step");
        }
        // The grey: `TintPalette_GrayScale2` then `BeginNormalPaletteFade(…,
        // 9, 16, 0, RGB_BLACK)`, whose walk steps every eleven frames and lands
        // the box art's full grey on 1598.
        let frames: Vec<i32> = grey_steps.iter().map(|(f, _)| *f).collect();
        assert_eq!(
            &frames[1..9],
            &[1521, 1532, 1543, 1554, 1565, 1576, 1587, 1598],
            "eleven frames a step"
        );
        let want: Vec<u16> = [14, 12, 10, 8, 6, 4, 2, 0]
            .iter()
            .map(|y| blend_entry(grey_color(16), RGB_BLACK, *y))
            .collect();
        let got: Vec<u16> = grey_steps[1..9].iter().map(|(_, v)| *v).collect();
        assert_eq!(got, want, "the fade's own coefficients");
        // The window's sweep: the border (BG3) is revealed from the left in
        // 24-px steps while BG2 is still hidden outside it, then — from 1663 —
        // BG2's slot is lit and the window's *left* edge walks back, sliding
        // the copyright line in from the right, until the window is switched
        // off at 1674.
        let want_window = [
            (1642, (true, 0, 0, true, false)),
            (1643, (true, 0, 24, true, false)),
            (1652, (true, 0, 240, true, false)),
            (1663, (true, 240, 240, true, true)),
            (1664, (true, 216, 240, true, true)),
            (1673, (true, 0, 240, true, true)),
            (1674, (false, 0, 0, true, true)),
        ];
        for want in want_window {
            assert!(window.contains(&want), "the window's own beat {:?}", want);
        }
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
        assert_eq!(at(3, Scene::FadeIn, 2), Some(1511), "the grey and the fade on 1511");
        assert_eq!(at(3, Scene::FadeIn, 3), Some(1605), "the fade is over on 1605");
        assert_eq!(at(3, Scene::FadeIn, 8), Some(1690), "the third sweep");
        assert_eq!(at(3, Scene::FadeIn, 9), Some(1694), "`ShowBg(0)`: the backdrop comes up");
        assert_eq!(at(3, Scene::Run, 0), Some(1725), "`TITLESCREENSCENE_RUN` on 1725");
    }

    /// What the startup draws, frame by frame: the flash's scanline lighten
    /// over BG1, the border's teal coming through the window, the copyright
    /// line's own bar once its slot is lit — and the ember layer's place in
    /// the priority order.
    #[test]
    fn the_startup_draws_its_layers() {
        let mut g = FireRedGame::new("PalletTown").unwrap();
        let mut s = Startup::new();
        for i in 0..400i32 {
            let lit = |x: u32, y: u32| frame(&s).get_pixel(x, y).unwrap();
            match 1458 + i {
                // The flash's band centre row, at BG1's own coverage.
                1465 => {
                    assert_eq!(lit(200, 128), Rgba::new(239, 239, 239, 255), "the band's centre");
                    assert_eq!(lit(200, 114), Rgba::new(15, 15, 15, 255), "its outer row");
                    assert_eq!(lit(200, 113), Rgba::BLACK, "nothing beyond it");
                    assert_eq!(lit(10, 128), Rgba::BLACK, "and only where BG1 covers");
                }
                // The grey at its full walk.
                1598 => assert_eq!(lit(200, 128), Rgba::new(41, 41, 41, 255), "BG1's grey"),
                // The border's teal, inside the window and not outside it.
                1645 => {
                    assert_eq!(lit(40, 60), Rgba::new(66, 181, 165, 255), "the border inside");
                    assert_eq!(lit(100, 60), Rgba::BLACK, "…and hidden outside");
                }
                // The copyright line's bar, its slot lit and the window open.
                1673 => assert_eq!(lit(10, 155), Rgba::new(140, 0, 0, 255), "the © bar"),
                _ => {}
            }
            if s.run {
                break;
            }
            tick(&mut s, &mut g);
        }
    }

    /// The embers are OBJ priority 3 (`sOamData_FlameOrLeaf`): they cover the
    /// border and the backdrop and are hidden by BG2, BG1 and BG0. The settled
    /// screen's flames only show through the gaps between those layers, which
    /// is why the field's own pixels stop at the copyright line's black band.
    #[test]
    fn the_embers_sit_at_their_priority() {
        let mut g = FireRedGame::new("PalletTown").unwrap();
        let mut s = Startup::new();
        let mut last = (s.scene, s.state);
        let mut checked = 0;
        for i in 0..400i32 {
            if (s.scene, s.state) != last {
                last = (s.scene, s.state);
            }
            if s.run {
                break;
            }
            tick(&mut s, &mut g);
        }
        // The settled screen: the ember layer paints every pixel it covers,
        // and the layers above it win where they are opaque.
        let mut embers = vec![Rgba::new(0, 0, 0, 0); GBA_SCREEN_WIDTH as usize * GBA_SCREEN_HEIGHT as usize];
        let probe = |x: usize, y: usize| y * GBA_SCREEN_WIDTH as usize + x;
        // (10, 60) sits on the border's teal — no layer above it, so the ember
        // shows. (10, 155) sits on the copyright line's bar.
        for (x, y) in [(10usize, 60usize), (10, 155)] {
            embers[probe(x, y)] = Rgba::new(1, 2, 3, 255);
            checked += 1;
        }
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(GBA_SCREEN_WIDTH, GBA_SCREEN_HEIGHT),
            Rgba::BLACK,
        );
        s.draw(&mut fb, &embers, &Slash::new());
        assert_eq!(checked, 2);
        assert_eq!(
            fb.get_pixel(10, 60).unwrap(),
            Rgba::new(1, 2, 3, 255),
            "the border does not hide the embers (the OBJ wins the priority-3 tie)"
        );
        assert_eq!(
            fb.get_pixel(10, 155).unwrap(),
            Rgba::new(140, 0, 0, 255),
            "the copyright line does"
        );
    }

    /// `Task_TitleScreen_BlinkPressStart` (src/title_screen.c:815-857): the
    /// run scene's case 0 makes it, its first tick is the frame after, and it
    /// flips the PRESS START text through palette slot 15 — sixty frames lit,
    /// thirty black, black being `gGraphics_TitleScreen_BackgroundPals[6]`.
    #[test]
    fn the_press_start_text_blinks_on_the_roms_period() {
        let game = FireRedGame::new("PalletTown").unwrap();
        let mut t = TitleScreen::new(game);
        t.startup.run = true;
        t.blink = Some(BlinkPressStart::default());
        let lit: Vec<u16> = (1..=5).map(|i| pal5(BG_PAL, i)).collect();
        let black = pal5(BG_PAL, 6);
        assert_eq!(black, RGB_BLACK, "the text's black is the palette's own zero");
        let text: Vec<u16> = (1..=5).map(|i| t.startup.bgs.copy_pal[i]).collect();
        assert_eq!(text, lit, "the text starts lit");
        for _ in 0..59 {
            t.tick_blink(false);
        }
        let text: Vec<u16> = (1..=5).map(|i| t.startup.bgs.copy_pal[i]).collect();
        assert_eq!(text, lit, "fifty-nine ticks are still the lit half");
        t.tick_blink(false);
        let text: Vec<u16> = (1..=5).map(|i| t.startup.bgs.copy_pal[i]).collect();
        assert_eq!(text, vec![black; 5], "the sixtieth blanks it");
        for _ in 0..29 {
            t.tick_blink(false);
        }
        let text: Vec<u16> = (1..=5).map(|i| t.startup.bgs.copy_pal[i]).collect();
        assert_eq!(text, vec![black; 5], "the black half runs thirty");
        t.tick_blink(false);
        let text: Vec<u16> = (1..=5).map(|i| t.startup.bgs.copy_pal[i]).collect();
        assert_eq!(text, lit, "…and it comes back at the thirtieth's end");
        // Only the text's own five entries move: the layer's other colours —
        // the black band's zero and the copyright line's own — are untouched.
        assert_eq!(t.startup.bgs.copy_pal[0], pal5(BG_PAL, 0));
        assert_eq!(t.startup.bgs.copy_pal[6], pal5(BG_PAL, 6));
    }

    /// `SpriteCallback_Slash` (src/title_screen.c:1245-1281): 540 frames
    /// parked off screen, then +9 a frame with a seven-pixel step down at x 67
    /// and back up at 148, and a wrap once it is past the right edge. The
    /// window's own box is a 64x64 square centred on the position, so nothing
    /// on screen is covered while it is parked.
    #[test]
    fn the_slash_waits_and_then_sweeps_the_roms_path() {
        let covered = |s: &Slash| {
            (0..GBA_SCREEN_WIDTH as i32)
                .flat_map(|x| (0..GBA_SCREEN_HEIGHT as i32).map(move |y| (x, y)))
                .filter(|(x, y)| s.covers(*x, *y))
                .count()
        };
        let mut s = Slash::new();
        assert_eq!((s.x, s.y, s.timer, s.state), (-32, 27, 540, 0));
        assert_eq!(covered(&s), 0, "parked at -32, its box is x -64..-1");
        for _ in 0..539 {
            s.tick();
        }
        assert_eq!((s.timer, s.state), (1, 0), "the timer counts on the creation frame");
        s.tick();
        assert_eq!((s.timer, s.state, s.invisible), (0, 1, false), "540 frames of waiting");
        assert_eq!((s.x, s.y), (-32, 27), "the sweep's own frame is still x -32");
        assert_eq!(covered(&s), 0, "and still off screen");
        // The sweep. The box enters the screen three steps in, and it is four
        // steps in that it first covers a *wordmark* pixel — which is the
        // frame the ROM's captures first show the lighten on: its scan 2296 is
        // the port's drawn 2269, i.e. this frame.
        let on_logo = |x: i32, y: i32| {
            (0..GBA_SCREEN_WIDTH as i32)
                .flat_map(|px| (0..GBA_SCREEN_HEIGHT as i32).map(move |py| (px, py)))
                .filter(|(px, py)| LOGO_ART[(*py as usize) * LAYER_W + *px as usize] != 0)
                .filter(|(px, py)| {
                    let (rx, ry) = (px - (x - 32), py - (y - 32));
                    (0..64).contains(&rx) && (0..64).contains(&ry)
                        && SLASH_MASK[(ry * 64 + rx) as usize] != 0
                })
                .count()
        };
        let mut seen = Vec::new();
        let mut logo_seen = Vec::new();
        for _ in 0..4 {
            s.tick();
            seen.push(covered(&s));
            logo_seen.push(on_logo(s.x, s.y));
        }
        assert_eq!(s.x, 4, "four steps of nine");
        assert_eq!(seen, vec![0, 0, 120, 459], "the window's own sweep");
        assert_eq!(logo_seen[..2], [0, 0], "nothing of the wordmark yet");
        assert_eq!(logo_seen[2], 0, "…nor three steps in");
        assert_eq!(logo_seen[3], 54, "the fourth is the ROM's own first frame");
        for _ in 0..7 {
            s.tick();
        }
        assert_eq!((s.x, s.y), (67, 20), "the first step down");
        for _ in 0..9 {
            s.tick();
        }
        assert_eq!((s.x, s.y), (148, 27), "the second step back");
        for _ in 0..14 {
            s.tick();
        }
        assert_eq!((s.x, s.state, s.timer), (-32, 0, 540), "past the right edge, park again");
    }
    /// 最近的喷火龙叫喊事件（`SfxEvent::name` 对 cry 就是种族名）。
    fn cries(t: &TitleScreen) -> Vec<&str> {
        t.game
            .sfx
            .recent()
            .iter()
            .filter(|e| e.source == crate::sfx::SfxSource::Cry)
            .filter(|e| e.name == "CHARIZARD")
            .map(|e| e.name.as_ref())
            .collect()
    }

    /// `SetTitleScreenScene_Cry`（src/title_screen.c:708-745）—— 按 A/START 之后
    /// 的那一拍：**叫喊发生在 case 0**（`PlayCry_Normal(TITLE_SPECIES, 0)`，
    /// `TITLE_SPECIES` 是 CHARIZARD）、斩击窗口先停用、`data[2]` 数满 90 帧才起
    /// 白淡出（淡到白、16 步），淡完才把屏幕交给 `CB2_InitMainMenu`。
    #[test]
    fn title_seeds_rate_stream_once_before_save_load_not_after_loading_hold() {
        let mut t=TitleScreen::new(FireRedGame::new("PalletTown").unwrap());
        t.startup.run=true;t.startup.init=3;
        t.game.rng=firered_data::EncounterRng::from_native_state(1);
        let mut expected=t.game.rng.clone();
        let input=InputState::new();
        // Each separate title exit seeds once, including returning from a
        // cancelled main menu; waiting for flash never seeds again.
        for _ in 0..2 {
            t.menu=None;
            t.cry=Some(Box::new(CryScene::new()));
            t.cry.as_mut().unwrap().state=2;
            t.cry.as_mut().unwrap().fade.active=true;
            t.update(&input);
            expected.next(65536); // VBlank only while fade is still active
            assert_eq!((t.game.rng.state(),t.game.rng.calls()),(expected.state(),expected.calls()));
            assert!(!t.cry.as_ref().unwrap().loading);
            t.cry.as_mut().unwrap().fade.active=false;
            t.update(&input);
            expected.next(65536); // VBlank
            expected.seed_native(0); // this fixture bypasses timer startup
            expected.next(65536); // ResetMenuAndMonGlobals
            assert!(t.cry.as_ref().unwrap().loading);
            assert_eq!((t.game.rng.state(),t.game.rng.calls()),(expected.state(),expected.calls()));
            for _ in 0..200 {
                if t.menu.is_some() {break;}
                t.update(&input);expected.next(65536);
                assert_eq!((t.game.rng.state(),t.game.rng.calls()),(expected.state(),expected.calls()));
            }
            assert!(t.menu.is_some(),"main menu follows the flash hold");
        }
    }

    #[test]
    fn the_cry_beat_plays_between_the_title_and_the_menu() {
        let g = FireRedGame::new("PalletTown").unwrap();
        let mut t = TitleScreen::new(g);
        // 启动幕已经跑完（不然按 A 会被"跳过"吃掉）。
        t.startup.run = true;
        // 按 A 之前一声都不叫：原作只在 CRY 那一拍的 case 0 播
        // （`TitleScreen::new` 从前那一声是放错位置的）。
        assert_eq!(cries(&t), Vec::<&str>::new(), "the title screen itself never cries");
        let mut input = InputState::new();
        input.press(GbButton::A);
        t.update(&input);
        assert!(t.cry.is_some(), "A opens TITLESCREENSCENE_CRY");
        assert_eq!(cries(&t).len(), 0, "…and the RUN case only sets the scene");
        input.release(GbButton::A);
        // case 0：叫喊 + 斩击停用 + `data[2] = 0`。
        t.update(&input);
        let c = t.cry.as_ref().unwrap();
        assert_eq!((c.state, c.timer), (1, 0), "case 0 hands to case 1 with data[2] = 0");
        assert_eq!(cries(&t).len(), 1, "the cry rings out in case 0");
        assert!(t.slash.deactivate, "DeactivateSlashSprite");
        // 精灵回调在 port 里这一帧已经走过了（`update` 先跑精灵再跑场景；原作
        // 是 `RunTasks` 在前、`AnimateSprites` 在后，所以它的 sState 同一帧就
        // 变 2）。停着不动的精灵一格像素都不盖，差这一帧看不见。
        t.slash.tick();
        assert!(t.slash.is_deactivated(), "…and sState becomes 2");
        // case 1：数满 90 帧期间不淡出。
        let mut steps: Vec<i32> = Vec::new();
        let mut fade_at = None;
        let mut menu_at = None;
        for i in 2..400 {
            let before = t.cry.as_ref().map(|c| c.state);
            t.update(&input);
            let after = t.cry.as_ref().map(|c| c.state);
            if after == Some(2) && before == Some(1) {
                fade_at = Some(i);
            }
            if let Some(c) = &t.cry {
                if let Some(y) = c.applied_y {
                    if steps.last() != Some(&y) {
                        steps.push(y);
                    }
                }
            }
            if t.menu.is_some() {
                menu_at = Some(i);
                break;
            }
        }
        // 按 A 是 tick 0，case 0 是 tick 1，case 1 的计数是 tick 2..91：
        // 90 帧数满之后的那一帧（tick 92）才起白淡出。
        assert_eq!(fade_at, Some(92), "data[2] counts 90 frames before the fade");
        // 白淡出：`BeginNormalPaletteFade(…, 0, 0, 16, RGB_WHITE)` —— 系数
        // 每两帧一步，`BeginNormalPaletteFade` 自己走的那一步（系数 0）算在起跳
        // 那一帧上。
        assert_eq!(steps, vec![0, 2, 4, 6, 8, 10, 12, 14, 16], "sixteen steps to white");
        // 淡完之后还要等 `LoadGameSave` 那一小段（flash 扫描）才轮到主菜单。
        let menu_at = menu_at.expect("CB2_InitMainMenu");
        assert!(
            menu_at >= 92 + 9 * 2 + SAVE_LOAD_FRAMES_EMPTY as usize,
            "the menu opens after the flash read, not on the fade's last step: {menu_at}"
        );
        assert!(t.cry.is_none());
        // 白淡出那一拍画出来是白的（系数 16 = 整屏白）。
        let white = steps.last().copied().unwrap();
        assert_eq!(white, 16);
    }

    /// `SpriteCallback_Slash` 的 `sDeactivate` 两支（src/title_screen.c:1270-1310）：
    /// 停在第 0 格（等着）时当场变成 `sState = 2`；正在扫（第 1 格）时要等这一轮
    /// 飞出屏幕右边才停。
    #[test]
    fn the_slash_deactivates_wherever_it_stands() {
        // 第 0 格：立刻停。
        let mut s = Slash::new();
        s.deactivate();
        s.tick();
        assert_eq!((s.state, s.invisible), (2, true), "parked: state 2 at once");
        assert!(s.is_deactivated());
        // 第 1 格：等飞出去。
        let mut s = Slash::new();
        s.timer = 1;
        s.tick();
        assert_eq!(s.state, 1, "the sweep is on");
        s.deactivate();
        let mut frames = 0;
        while s.state == 1 {
            s.tick();
            frames += 1;
            assert!(frames < 64, "the sweep ends");
        }
        assert_eq!(s.state, 2, "deactivated when it leaves the right edge");
        assert!(s.invisible);
        // 没停用的精灵扫完是回左边重来，不是停。
        let mut s = Slash::new();
        s.timer = 1;
        s.tick();
        while s.state == 1 {
            s.tick();
        }
        assert_eq!((s.state, s.x, s.timer), (0, -32, 540), "…back to the park");
    }

    /// 主菜单按 B：`Task_ReturnToTileScreen`（src/main_menu.c:525-532）→
    /// `SetMainCallback2(CB2_InitTitleScreen)` —— 标题屏整条启动链重来一遍
    /// （`Startup` 回到 init 0、余烬 / 斩击 / PRESS START 全清、
    /// `TitleScreen_srand(taskId, tOff_Seed, 30840)` 的种子也从零开始）。
    #[test]
    fn b_from_the_menu_restarts_the_title_startup() {
        let g = FireRedGame::new("PalletTown").unwrap();
        // The original empty-slot branch starts NEW GAME without a menu.
        // Exercise B from a real save-backed menu in a private fixed slot.
        let directory=std::env::temp_dir().join(format!("firered-title-return-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        crate::storage::set_save_directory(&directory).unwrap();
        crate::storage::write_save(&g.to_save().to_json()).unwrap();
        let mut t = TitleScreen::new(g);
        t.startup.run = true;
        // A 进 CRY 那一拍，一路跑到主菜单能收输入为止。
        let mut input = InputState::new();
        input.press(GbButton::A);
        t.update(&input);
        input.release(GbButton::A);
        for _ in 0..400 {
            t.update(&input);
            if t.menu.is_some() {
                break;
            }
        }
        assert!(t.menu.is_some(), "the menu opens");
        for _ in 0..40 {
            t.update(&input);
        }
        // B 回标题屏。
        let mut b = InputState::new();
        b.press(GbButton::B);
        t.update(&b);
        let idle = InputState::new();
        let mut restarted = false;
        for _ in 0..60 {
            t.update(&idle);
            if t.menu.is_none() {
                restarted = true;
                break;
            }
        }
        assert!(restarted, "B hands back to CB2_InitTitleScreen");
        assert_eq!(
            (t.startup.init, t.startup.scene, t.startup.state, t.startup.run),
            (0, Scene::Init, 0, false),
            "…with the startup from the top"
        );
        assert!(t.blink.is_none() && t.embers.is_empty(), "…and the run scene's bits cleared");
        assert!(
            !t.timer_alive && t.timer == 0 && t.restart.is_none(),
            "…计时任务也从 CB2_InitTitleScreen 的 case 0 起（`sTitleScreenTimerTaskId = TASK_NONE`）"
        );
        assert_eq!(t.rng, 30840, "TitleScreen_srand(…, 30840)");
        // 再跑几十帧：新的启动幕自己会往前走（`gMain.state` 递增）。
        for _ in 0..12 {
            t.update(&idle);
        }
        assert!(t.startup.init > 0, "the fresh startup ticks");
        std::fs::remove_dir_all(directory).unwrap();
    }

    /// M854：`Task_TitleScreenTimer` 数 VBlank，到 **2700** 就把 id 清掉、自毁；
    /// `Task_TitleScreenMain` 的 `SetTitleScreenScene_Run` case 1 在**同一帧**看见
    /// 它没了（计时任务优先级 2 排在主任务 4 前面），切到 `TITLESCREENSCENE_RESTART`。
    /// 端口的钟从 `CB2_InitTitleScreen` 的 case 2 起（那一帧的末尾 +1）。
    #[test]
    fn the_title_timer_hands_over_to_the_restart_at_2700() {
        let game = FireRedGame::new("PalletTown").unwrap();
        let mut t = TitleScreen::new(game);
        t.startup.run = true;
        t.startup.init = 3;
        t.blink = Some(BlinkPressStart::default());
        t.timer_alive = true;
        t.timer = 0;
        let idle = InputState::new();
        for expected in 1..TITLE_TIMER_FRAMES {
            t.update(&idle);
            assert_eq!(t.timer, expected, "VBlank 每帧 +1");
            assert!(t.restart.is_none(), "没到点就不切");
        }
        assert!(t.timer_alive, "`sTitleScreenTimerTaskId != TASK_NONE`");
        t.update(&idle);
        assert_eq!(t.timer, TITLE_TIMER_FRAMES);
        assert!(!t.timer_alive, "到点它自己把 id 清掉");
        assert!(t.restart.is_some(), "主任务同一帧切到 RESTART");
        assert!(t.cry.is_none(), "不是 CRY 那一拍");
        assert!(!t.boot_restart && t.take_boot_restart().is_none(), "case 4 还没走完");
    }

    /// M854：原作那一格是 if/else —— 计时到点那一帧要是按了 A，走的是 CRY
    /// （`JOY_NEW(A|START)` 那个 `else if` 在 `!FuncIsActiveTask(Task_TitleScreenTimer)`
    /// 前面，:651-653），RESTART 不会进来。
    #[test]
    fn a_press_beats_the_restart_on_the_timers_own_frame() {
        let game = FireRedGame::new("PalletTown").unwrap();
        let mut t = TitleScreen::new(game);
        t.startup.run = true;
        t.startup.init = 3;
        t.blink = Some(BlinkPressStart::default());
        t.timer_alive = true;
        t.timer = TITLE_TIMER_FRAMES - 1;
        let mut input = InputState::new();
        input.press(GbButton::A);
        t.update(&input);
        assert_eq!(t.timer, TITLE_TIMER_FRAMES, "计时还是数到了 2700");
        assert!(!t.timer_alive, "计时任务自己也死了");
        assert!(t.cry.is_some(), "但这一格走的是 CRY");
        assert!(t.restart.is_none(), "RESTART 没进来");
    }

    /// M854：`SetTitleScreenScene_Restart`（src/title_screen.c:667-706）的五格 ——
    /// 停斩击、`BeginNormalPaletteFade(PALETTES_ALL, 3, 0, 0x10, RGB_BLACK)`（`delay = 3`
    /// ⇒ 前三帧只数 `delayCounter`、八格每格 5 帧）、`FadeOutMapMusic(10)` 之后等
    /// BGM 真停（16 × 10 帧 + `MapMusicMain` 那一帧）、`data[2]` 数 20 帧、交棒。
    #[test]
    fn the_restart_scene_walks_its_five_states() {
        use firered_data::cries::CryMode;
        let _ = CryMode::Normal;
        let mut game = FireRedGame::new("PalletTown").unwrap();
        let mut slash = Slash::new();
        let mut r = RestartScene::new();
        // case 0：`DeactivateSlashSprite(tSlashSpriteId)`。
        assert!(!r.tick(&mut game, &mut slash));
        assert!(slash.deactivate, "case 0 打上停用");
        assert_eq!(r.state, 1);
        // 精灵的回调在 `AnimateSprites`（所有任务之后）—— 同一帧的后半段，case 1
        // 下一帧就问它。
        slash.tick();
        assert!(slash.is_deactivated(), "下一帧斩击落在 sState 2");
        // case 1：起 fade（第一次 apply 还在 `delayCounter` 里）。
        assert!(!r.tick(&mut game, &mut slash));
        assert_eq!(r.state, 2);
        assert!(r.fade.active);
        assert!(r.signalled, "SignalEndTitleScreenPaletteSomethingTask");
        assert_eq!(
            r.bgm_stop,
            Some(BGM_FADE_STEPS * 10 + MAP_MUSIC_STATE_DELAY),
            "FadeOutMapMusic(10) 之后 BGM 要 16 × 10 帧才停"
        );
        // case 1 那一帧就走了一次 apply（y = 0，屏幕上还看不出来）。
        assert_eq!(r.applied_y, Some(0), "第一次 apply 的 y 是 0");
        // 之后每帧一次 `step()`（`CB2_TitleScreenRun` 尾巴的 `UpdatePaletteFade`），
        // `delay = 3` ⇒ 每 5 帧一格，第五格到 16（整屏黑）。
        let mut ys = Vec::new();
        for frame in 0..60 {
            if let Some((y, _c, _s)) = r.fade.step() {
                ys.push((frame, y));
            }
        }
        assert_eq!(
            ys,
            vec![
                (4, 2),
                (9, 4),
                (14, 6),
                (19, 8),
                (24, 10),
                (29, 12),
                (34, 14),
                (39, 16)
            ],
            "delay = 3 ⇒ 每 5 帧一格；y 到 16 就是整屏黑"
        );
        // case 2：等 `IsNotWaitingForBGMStop() && !gPaletteFade.active`。
        let mut frames = 0;
        while r.state == 2 {
            assert!(!r.tick(&mut game, &mut slash));
            r.fade.step();
            frames += 1;
            assert!(frames < 400, "卡在 case 2");
        }
        assert_eq!(frames, BGM_FADE_STEPS * 10 + MAP_MUSIC_STATE_DELAY, "161：BGM 停下的下一帧");
        assert_eq!(r.state, 3);
        // case 3：`data[2]` 数 20 帧。
        let mut n = 0;
        while r.state == 3 {
            assert!(!r.tick(&mut game, &mut slash));
            n += 1;
            assert!(n <= 20, "case 3 只数 20 帧");
        }
        assert_eq!(n, 20, "二十帧");
        assert_eq!(r.state, 4);
        // case 4：`SetMainCallback2(CB2_InitCopyrightScreenAfterTitleScreen)`。
        assert!(r.tick(&mut game, &mut slash), "case 4 交棒");
    }

    /// M855：焰苗按 `CreateSprite` 的**最低空位**拿 `gSprites[]` 槽位（空焰也占
    /// 一格），绘制顺序则是 `SortSprites` 的那条：优先级相同看 `oam.y`，y 大的
    /// 排在 OAM 前面 ⇒ 画在上面；同 y 时保持槽位升序 ⇒ 槽位小的在上面。
    #[test]
    fn the_embers_take_slots_and_paint_by_y() {
        let game = FireRedGame::new("PalletTown").unwrap();
        let mut t = TitleScreen::new(game);
        t.spawn_ember_burst();
        assert_eq!(t.embers.len(), 16, "一发 16 颗");
        let mut slots: Vec<usize> = t.embers.iter().map(|e| e.slot).collect();
        slots.sort_unstable();
        let mut want: Vec<usize> = (0..14).collect();
        want.extend([16, 17]);
        assert_eq!(slots, want, "最低空位；空精灵（slot 14）与斩击（slot 15）的槽留着");
        assert_eq!(
            t.embers.iter().filter(|e| e.blank).count(),
            1,
            "领队那一颗按 `(rand % 16) < 8` 抽空焰（这一把抽中）"
        );
        assert!(t.embers[0].blank, "空焰就是领队（最先创建、拿最低的槽）");
        // 满场之后不再创建（`CreateSprite` 返回 MAX_SPRITES）。
        t.embers.clear();
        for slot in 0..TITLE_SPRITES {
            if slot != BLANK_SPRITE_SLOT && slot != SLASH_SPRITE_SLOT {
                t.embers.push(TitleEmber {
                    sx: 0, sy: 0, vx: 0, vy: 0, age: 0, slot, blank: false,
                });
            }
        }
        t.spawn_ember(0, 0, 0, -10, false);
        assert_eq!(t.embers.len(), TITLE_SPRITES - 2, "没有空位就不再生成");

        // 绘制顺序：同一位置、不同动画帧的两颗 —— 槽位小的在上面（`SortSprites`
        // 同优先级时保持 `gSpriteOrder` 的升序，OAM 靠前的画在上面）。
        let solo = |e: &TitleEmber| {
            let mut one = TitleScreen::new(FireRedGame::new("PalletTown").unwrap());
            one.drawn_embers = vec![*e];
            one.ember_layer()
        };
        let pair = |a: &TitleEmber, b: &TitleEmber| {
            let mut two = TitleScreen::new(FireRedGame::new("PalletTown").unwrap());
            two.drawn_embers = vec![*a, *b];
            two.ember_layer()
        };
        let lower = TitleEmber { sx: 100 * 16, sy: 50 * 16, vx: 0, vy: 0, age: 0, slot: 30, blank: false };
        let upper = TitleEmber { sx: 100 * 16, sy: 50 * 16, vx: 0, vy: 0, age: 20, slot: 20, blank: false };
        let (a, b) = (solo(&lower), solo(&upper));
        let both = pair(&lower, &upper);
        let mut checked = 0;
        for i in 0..both.len() {
            if let (Some(pa), Some(pb)) = (a[i], b[i]) {
                if pa != pb {
                    assert_eq!(both[i], Some(pb), "像素 {i}：槽位小的在上面");
                    checked += 1;
                }
            }
        }
        assert!(checked > 10, "两颗叠在一起该有重叠像素（{checked} 处）");

        // y 大的排在 OAM 前面 ⇒ 画在上面（`SortSprites` 只在 `sprite1Y < sprite2Y`
        // 时交换），哪怕它的槽位更大。
        let mut below = upper;
        below.sy = (50 + 4) * 16;
        below.slot = 30;
        let c = solo(&below);
        let both = pair(&lower, &below);
        let mut checked = 0;
        for i in 0..both.len() {
            if let (Some(pa), Some(pc)) = (a[i], c[i]) {
                if pa != pc {
                    assert_eq!(both[i], Some(pc), "像素 {i}：y 大的在上面");
                    checked += 1;
                }
            }
        }
        assert!(checked > 10, "错开四行之后该有重叠像素（{checked} 处）");
    }
}

#[cfg(test)]
#[path = "input_runtime_integration_tests.rs"]
mod input_runtime_integration_tests;

#[cfg(test)]
#[path = "tests/title_quest_log_continue_tests.rs"]
mod quest_log_continue_tests;

#[cfg(test)]
mod root_soft_reset_handoff_tests {
    use super::*;
    use crate::boot::Root;

    #[test]
    fn root_consumes_the_real_credits_reset_then_installs_an_unticked_cold_boot() {
        // Declared original THEENDGFX boundary, exactly the existing credits
        // integration entry. No test writes a pending SoftReset or Root phase.
        let mut game = FireRedGame::new_with_slot("PalletTown", true, crate::storage::SaveSlot::Memory(None)).unwrap();
        let saved = game.to_save().to_json();
        game.save_slot.write(&saved).unwrap();
        game.money = 123_456;
        let map = crate::credits_roll_map::CreditsMapScene::new(
            firered_data::GameMap::load("PalletTown").unwrap(), 0, 0,
        );
        game.credits = Some(Box::new(crate::credits_roll::CreditsRoll::closing_entry_for_test(false, map)));
        game.sfx.enable_external_audio();
        let mut title = TitleScreen::new(game);
        title.started = true;
        let mut root = Root::Title(Box::new(title));
        let mut input = InputState::new();

        let mut reached_wait = false;
        for _ in 0..3000 {
            input.begin_frame();
            root.tick(&input);
            let Root::Title(t) = &root else { panic!("cannot reset before original WAITBUTTON"); };
            if t.game.credits.as_deref().is_some_and(crate::credits_roll::CreditsRoll::at_the_end) {
                reached_wait = true;
                break;
            }
        }
        assert!(reached_wait, "actual credits callbacks reach WAITBUTTON");
        input.begin_frame();
        input.press(GbButton::B);
        root.tick(&input);
        assert!(matches!(&root, Root::Title(t) if t.game.credits.is_some()),
            "original B does not exit the credits WAITBUTTON");
        input.begin_frame();
        input.release(GbButton::B);

        let mut reset = false;
        for _ in 0..602 {
            let before = match &root {
                Root::Title(t) => (t.game.rng.state(), t.game.rng.calls(), t.game.sfx.frame()),
                _ => unreachable!(),
            };
            root.tick(&input);
            input.begin_frame();
            match &mut root {
                Root::Title(t) => {
                    assert_eq!((t.game.rng.state(), t.game.rng.calls()),
                        (before.0.wrapping_mul(0x41c64e6d).wrapping_add(0x6073), before.1+1));
                    assert_eq!(t.game.sfx.frame(), before.2+1, "title delegates only one sound frame");
                }
                Root::Boot(b) => {
                    assert_eq!(b.sound_bus_mut().frame(), 0, "new Boot has not updated on the reset callback");
                    let commands = b.sound_bus_mut().take_audio_commands();
                    assert!(commands.iter().any(|c|matches!(c,crate::sfx::AudioCommand::StopAll)),
                        "actual SoftReset stops output while preserving its attached backend");
                    reset = true;
                    break;
                }
            }
        }
        assert!(reset, "original600-frame WAITBUTTON timeout must reach real SoftReset");
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(GBA_SCREEN_WIDTH, GBA_SCREEN_HEIGHT),
            Rgba::BLACK,
        );
        root.draw_frame(&mut fb);
        assert!(fb.data.chunks_exact(4).all(|p|p[..3]==[255,255,255]),
            "cold reset starts Bootup white, not the idle restart's inherited black");
        let mut expected = 0u32;
        for frame in 1..=1458u64 {
            root.tick(&input);
            input.begin_frame();
            expected = expected.wrapping_mul(0x41c64e6d).wrapping_add(0x6073);
            if frame<1458 { assert!(matches!(root,Root::Boot(_))); }
        }
        let Root::Title(t) = &root else {panic!("cold boot again hands over exactly1458 callbacks later");};
        assert_eq!(t.frame, 0, "fresh Title is installed but not ticked");
        assert!(!t.started);
        assert_eq!((t.game.rng.state(),t.game.rng.calls()),(expected,1458));
        assert_eq!(t.game.sfx.frame(),1458);
        assert_ne!(t.game.money,123_456,"SoftReset does not retain the old live RAM");
        assert_eq!(t.game.save_slot.read().unwrap().unwrap(), saved);
    }

    #[test]
    fn root_reset_to_title_reloads_cold_save_globals_and_stops_audio() {
        let mut game = FireRedGame::new_with_slot(
            "PalletTown",
            true,
            crate::storage::SaveSlot::Memory(None),
        )
        .unwrap();
        game.button_mode = 2; // L=A persisted in SaveBlock2
        let saved = game.to_save().to_json();
        game.save_slot.write(&saved).unwrap();
        game.button_mode = 0;
        game.money = 999_999;
        game.sfx.enable_external_audio();
        game.sfx.bgm(firered_data::sfx::MUS_PALLET);
        let _ = game.sfx.take_audio_commands();

        let mut title = TitleScreen::new(game);
        title.started = true;
        title.frame = 42;
        let mut root = Root::Title(Box::new(title));

        root.reset_to_title();

        let Root::Title(fresh) = &mut root else {
            panic!("reset_to_title must install Root::Title directly");
        };
        assert!(!fresh.started);
        assert_eq!(fresh.frame, 0);
        assert_ne!(fresh.game.money, 999_999);
        assert_eq!(
            fresh.game.button_mode, 2,
            "cold save globals reloaded from SaveSlot on reset_to_title"
        );
        assert_eq!(fresh.game.save_slot.read().unwrap().unwrap(), saved);
        let cmds = fresh.sound_bus_mut().take_audio_commands();
        assert!(
            cmds.iter()
                .any(|c| matches!(c, crate::sfx::AudioCommand::StopAll)),
            "reset_to_title stops active audio while keeping external_audio attached"
        );
    }
}
