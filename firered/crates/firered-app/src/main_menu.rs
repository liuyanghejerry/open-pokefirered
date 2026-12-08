//! 主菜单：`CB2_InitMainMenu` → `CB2_MainMenu`（src/main_menu.c，788 行）。
//!
//! 这一屏是**纯 BG0**：`sBgTemplate` 只有一个 BG0（charBase 0 / mapBase 30 /
//! priority 0，:130-137），窗口框（玩家在 OPTION 里挑的 user frame）和窗口里的
//! 文字全都画在这条 BG0 上。`WIN0` 是光标所在的那条横带：带内**不做**混合，
//! 带外按 `BLDY = 7` 压暗（`Task_SetWin0BldRegsAndCheckSaveFile`，:221-277）。
//!
//! 与 port 其它屏的像素模型不同，这里按 ROM 的做法存 **tilemap + char 数据**：
//! "窗口"就是把窗口自己的像素缓冲 `CopyWindowToVram` 进 char 数据
//! （src/window.c:223-241），tilemap 项由 `PutWindowTilemap`（:243-256）写。
//! ROM 的写落在缓冲/VRAM 里、下一帧才画出来，所以这一屏和 `title.rs` 的
//! `Startup` 一样，在 tick 开头发布一份 `Visible` 快照。
//!
//! `Task_WaitDma3AndFadeIn`（:393-402）从**白**淡入：CRY 那一拍刚把整屏淡到
//! 白，菜单接上时 `MainMenuGpuInit` 的 `DmaFill16` 只清 `PLTT + 2`，第 0 项留
//! 着白，`VBlankCB_MainMenu` 又还没装上（调色板缓冲这一段时间不搬运），所以
//! 菜单亮起来之前有几十帧是"陈旧白" —— 见 [`Visible::pal_live`]。

use crate::title::{blend_entry, darken, expand_5bit, PaletteFade, RGB_BLACK, RGB_WHITE};
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::{GbButton, InputState};
use firered_data::font::{LatinFont, TextWindow};
use firered_data::{GBA_SCREEN_HEIGHT, GBA_SCREEN_WIDTH, SaveState};

/// `enum MainMenuType`（src/main_menu.c:21-26）。
pub const MAIN_MENU_NEWGAME: u8 = 0;
pub const MAIN_MENU_CONTINUE: u8 = 1;
pub const MAIN_MENU_MYSTERYGIFT: u8 = 2;

/// `enum MainMenuWindow`（:28-36）——`sWindowTemplate` 的下标。
const WINDOW_NEWGAME_ONLY: usize = 0;
const WINDOW_CONTINUE: usize = 1;
const WINDOW_NEWGAME: usize = 2;
const WINDOW_MYSTERYGIFT: usize = 3;
/// Invalid-save notice; acknowledging it never writes or deletes save data.
const WINDOW_ERROR: usize = 4;

/// `PALETTES_ALL`（include/palette.h）：主菜单的两次 `BeginNormalPaletteFade`
/// 都是整份调色板。
const PALETTES_ALL: u32 = 0xFFFFFFFF;

/// `sMenuCursorYMax`（:139）：每种菜单类型光标能走到的最大值。
const MENU_CURSOR_Y_MAX: [u8; 3] = [0, 1, 2];

/// `sWindowCursorY` 之类不用 —— 窗口模板就这些字段（include/window.h 的
/// `struct WindowTemplate`），`bg` 恒为 0。
#[derive(Clone, Copy)]
struct WindowTemplate {
    tilemap_left: u8,
    tilemap_top: u8,
    width: u8,
    height: u8,
    palette_num: u8,
    base_block: u16,
}

/// `sWindowTemplate`（:74-121）：五个 24 格宽的窗口，paletteNum 都是 15。
/// NEWGAME_ONLY 与 CONTINUE 共用 baseBlock 0x001（同一时刻只会用到其中一个）。
const WINDOW_TEMPLATES: [WindowTemplate; 5] = [
    WindowTemplate { tilemap_left: 3, tilemap_top: 1, width: 24, height: 2, palette_num: 15, base_block: 0x001 },
    WindowTemplate { tilemap_left: 3, tilemap_top: 1, width: 24, height: 10, palette_num: 15, base_block: 0x001 },
    WindowTemplate { tilemap_left: 3, tilemap_top: 13, width: 24, height: 2, palette_num: 15, base_block: 0x0F1 },
    WindowTemplate { tilemap_left: 3, tilemap_top: 17, width: 24, height: 2, palette_num: 15, base_block: 0x121 },
    WindowTemplate { tilemap_left: 3, tilemap_top: 15, width: 24, height: 4, palette_num: 15, base_block: 0x001 },
];

/// `sBg_Pal`（`graphics/main_menu/bg.gbapal`，:123）的 5bit 原值 —— BG 槽 0。
/// 表 0 项 0 是整屏底色（`PLTT[0]`）：BG 上像素下标是 0 的地方（空 tile、框
/// art 的圆角外）都透出它。
const BG_PAL: [u16; 16] = [
    0x7E51, 0x7FFF, 0x28E6, 0x398B, 0x0821, 0x5672, 0x7779, 0x5ED6, 0x6F37, 0x1884, 0x460F, 0x3D46,
    0x61E5, 0x6A27, 0x728B, 0x7B11,
];

/// `sTextbox_Pal`（`textbox.gbapal`，:124）的 5bit 原值 —— BG 槽 15。项 10 是
/// 窗口内部的底色（`PIXEL_FILL(10)`），11/12 是 `sTextColor1 = {10, 11, 12}`
/// 的正文与阴影；项 1（也是白）在 `Task_PrintMainMenuText` 里被改写成性别色
/// （:342-346），而 CONTINUE 那四行摘要用 `sTextColor2 = {10, 1, 12}` 印 ——
/// 所以它们是**蓝的**（男）/粉的（女）。
const TEXTBOX_PAL: [u16; 16] = [
    0x7FFF, 0x7FFF, 0x318C, 0x675A, 0x043C, 0x3AFF, 0x0664, 0x4BD2, 0x6546, 0x7B14, 0x7FFF, 0x318C,
    0x675A, 0x0000, 0x0000, 0x0000,
];

/// `sTextColor1`（:126）—— `AddTextPrinterParameterized3` 的 color 数组顺序是
/// {底色, 正文, 阴影}（src/menu2.c:435-455 的 `fgColor = color[1]`、
/// `bgColor = color[0]`、`shadowColor = color[2]`）。
const TEXT_COLOR1: [u8; 3] = [10, 11, 12];
/// `sTextColor2`（:128）—— 正文用项 1（性别色）。
const TEXT_COLOR2: [u8; 3] = [10, 1, 12];

/// `PIXEL_FILL(10)`：窗口内部铺的底色下标。
const WINDOW_FILL: u8 = 10;

/// 菜单窗口字符区上限：`WINDOW_MYSTERYGIFT` 最高用到 `0x121 + 48 = 0x151`；
/// 9 个 user frame tile（`0x1B1..=0x1B9`）独立内联在 `Visible::frame_chars`，省去中间空洞。
const NUM_CHARS: usize = 0x151;
/// ROM 的 BG0 地图是 32x32；屏幕上只看得到前 20 行。
const MAP_W: usize = 32;
const MAP_H: usize = 32;

/// `AddTextPrinterParameterized3` 走的是 `sFontInfos[FONT_NORMAL]` 的 letterSpacing
/// （= 1，src/new_menu_helpers.c:81-89），但 `RenderText` **只给日文**加它：
/// `currentX += gGlyphInfo.width`（src/text.c:840-856），所以英文文本每字前进
/// 的就是字形自己的宽度。port 的 `game.rs` 对话框也是这么算的。
const NORMAL_LETTER_SPACING: i32 = 0;

/// `Task_ExecuteMainMenuSelection`（:418-491）最后落到的三个出口。
pub enum MenuExit {
    /// `StartNewGameScene()`（:474）。
    NewGame,
    /// `TryStartQuestLogPlayback(taskId)` selects the saved game's field or recap callback.
    Continue(Box<SaveState>),
    /// Original CB2_InitMysteryGift; it owns the loaded save independently.
    MysteryGift(Box<SaveState>),
    /// `Task_ReturnToTileScreen`（:525-532）→ `SetMainCallback2(CB2_InitTitleScreen)`。
    BackToTitle,
}

/// `Task_SetWin0BldRegsAndCheckSaveFile` 及其后继的任务函数链（:221-416）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Stage {
    /// `Task_SetWin0BldRegsAndCheckSaveFile`。
    CheckSaveFile,
    /// `Task_SetWin0BldRegsNoSaveFileCheck`。
    NoSaveFileCheck,
    SaveErrorFadeIn,
    SaveErrorInput,
    /// `Task_WaitFadeAndPrintMainMenuText`（它当场调用 `Task_PrintMainMenuText`）。
    WaitFadeAndPrint,
    /// `Task_WaitDma3AndFadeIn`。
    WaitDma3AndFadeIn,
    /// `Task_UpdateVisualSelection`。
    UpdateVisualSelection,
    /// `Task_HandleMenuInput`。
    HandleMenuInput,
    /// HandleMenuInput waits for the RFU identification attempt on A.
    CheckWirelessAdapter(u8),
    /// `Task_ExecuteMainMenuSelection`。
    ExecuteSelection,
    /// `Task_ReturnToTileScreen`。
    ReturnToTitle,
}

/// 一帧的可见状态：寄存器与 VRAM 的写在 ROM 里这一帧的 callback 落下、下一帧
/// 才画出来，所以 tick 开头先拍一张快照（与 `title.rs` 的 `Visible` 同一约定）。
#[derive(Clone)]
struct Visible {
    /// BG0 是否在显示（`ShowBg(0)`，`Task_WaitDma3AndFadeIn`，:399）。
    bg0_on: bool,
    /// `DISPCNT & WIN0_ON`。
    win0_on: bool,
    /// `WIN0H` 的范围（`WIN_RANGE(left, right)` 写进去的是
    /// `(left << 8) | right`）。
    win0_h: (i32, i32),
    /// `WIN0V` 的范围。
    win0_v: (i32, i32),
    /// `WININ` / `WINOUT`。
    winin: u16,
    winout: u16,
    /// `BLDCNT` / `BLDY`。
    bldcnt: u16,
    bldy: u32,
    /// `VBlankCB_MainMenu` 已经装上：调色板缓冲这一帧起会被
    /// `TransferPlttBuffer` 搬进 PAL RAM。在此之前屏幕上是上一屏留下的
    /// **陈旧白**（CRY 那一拍的白淡出把整个 PLTT 变成 0x7FFF，而
    /// `MainMenuGpuInit` 的 `DmaFill16` 只清 `PLTT + 2`，第 0 项留着）。
    pal_live: bool,
    /// 淡入/淡出的当前系数与目标色（`BlendPalette` 的 y / color）。
    fade_y: i32,
    fade_color: u16,
    /// 三个可见槽的未淡色（`gPlttBufferUnfaded` 里那三份）。
    bg_pal: [u16; 16],
    frame_pal: [u16; 16],
    text_pal: [u16; 16],
    /// `0x1B1..=0x1B9` 的 9 个 user frame tile（288 B 内联）。
    frame_chars: [[u8; 32]; 9],
    /// BG0 的 tilemap 与窗口 char 数据（按需惰性分配，仅在 `bg0_on` 后共享给 `shown`）。
    tilemap: Option<std::rc::Rc<Vec<u16>>>,
    chars: Option<std::rc::Rc<Vec<[u8; 32]>>>,
}

/// 一份可见状态：三层调色板 + 惰性 tilemap/char 数据（空存档 `NEW GAME` 路径 0 B `chars` 堆分配）。
fn visible_new_pair(frame_type: usize) -> (Visible, Visible) {
    let v = Visible {
        bg0_on: false,
        win0_on: true,
        win0_h: (0, 0),
        win0_v: (0, 0),
        winin: 0x0001,
        winout: 0x0021,
        bldcnt: 0,
        bldy: 0,
        pal_live: false,
        fade_y: 0,
        fade_color: 0,
        bg_pal: BG_PAL,
        frame_pal: frame_palette(frame_type),
        text_pal: TEXTBOX_PAL,
        frame_chars: [[0u8; 32]; 9],
        tilemap: None,
        chars: None,
    };
    (v.clone(), v)
}

/// `gSaveFileStatus`（include/save.h）在 port 里的三分法。
pub enum SaveFileStatus {
    /// `SAVE_STATUS_OK`：存档在、能读能解析。
    Ok(Box<SaveState>),
    /// `SAVE_STATUS_EMPTY`：没有存档。
    Empty,
    /// `SAVE_STATUS_INVALID` / `_ERROR`：存档在但读不出来（原作的 `_ERROR`
    /// 还分"损坏"与"没插 1M 卡"两支，port 走 `INVALID` 那一支）。
    Invalid,
}

/// 主菜单本体。
pub struct MainMenu {
    /// `LoadGameSave(SAVE_NORMAL)` 的结果（CRY 场景 case 2 读过，直接持有 `Box` 避免 6 KiB 栈拷贝）。
    save: Option<Box<SaveState>>,
    /// 存档在但读不出来；先显示提示，等待用户选择新游戏或返回标题。
    save_broken: bool,
    /// `tMenuType`。
    menu_type: u8,
    /// `tCursorPos`。
    cursor: u8,
    /// 任务函数（`gTasks[].func`）。
    stage: Stage,
    /// `gPaletteFade`。
    fade: PaletteFade,
    /// 活状态（这一帧的 callback 正在写）与画出来的快照。
    live: Visible,
    shown: Visible,
    /// 活状态里 VRAM 那几块改过：下一 tick 开头发布。
    dirty: bool,
    /// `gWindows[].tileData`：按需惰性分配，拷入 `chars` 后立即释放（省去常驻 30 KiB 堆缓冲）。
    windows: [Option<TextWindow>; 5],
}

impl MainMenu {
    fn window_mut(&mut self, win: usize) -> &mut TextWindow {
        let t = WINDOW_TEMPLATES[win];
        self.windows[win].get_or_insert_with(|| {
            TextWindow::new(t.width as usize * 8, t.height as usize * 8, WINDOW_FILL)
        })
    }

    /// `CB2_InitMainMenu` → `MainMenuGpuInit(1)`（:156-214）。
    pub fn new(status: SaveFileStatus) -> Self {
        let (save, broken) = match status {
            SaveFileStatus::Ok(s) => (Some(s), false),
            SaveFileStatus::Invalid => (None, true),
            SaveFileStatus::Empty => (None, false),
        };
        // 窗口框类型与性别都取自存档：`LoadUserFrameToBg` 读
        // `gSaveBlock2Ptr->optionsWindowFrameType`（:680），标题色读
        // `playerGender`（:342）。空存档那一支原作先 `Sav2_ClearSetDefault()`
        // 还原默认值（TYPE 1 / 男）。
        let frame_type = save.as_ref().map(|s| s.frame_type as usize).unwrap_or(0) % 10;
        let (live, shown) = visible_new_pair(frame_type);
        Self {
            save,
            save_broken: broken,
            // `MainMenuGpuInit` 里 `tCursorPos = 0`（:211），`tMenuType` 等
            // `Task_SetWin0BldRegsAndCheckSaveFile` 分流。
            menu_type: MAIN_MENU_CONTINUE,
            cursor: 0,
            stage: Stage::CheckSaveFile,
            fade: PaletteFade::new(),
            live,
            shown,
            dirty: true,
            windows: [None, None, None, None, None],
        }
    }

    #[inline(never)]
    pub fn new_boxed(status: SaveFileStatus) -> Box<Self> {
        Box::new(Self::new(status))
    }

    /// `MoveWindowByMenuTypeAndCursorPos`（:534-566）：`WIN0H` 固定 18..222，
    /// `WIN0V` 由菜单类型与光标定；写进寄存器的是 `(top + (2 << 8)) | (bot - 2)`，
    /// 也就是**实际可见带是 top+2 .. bot-2**。
    fn win0_rect(&self) -> ((i32, i32), (i32, i32)) {
        let (top, bot) = match self.menu_type {
            MAIN_MENU_CONTINUE | MAIN_MENU_MYSTERYGIFT => match self.cursor {
                1 => (0x60, 0x80),
                2 => (0x80, 0xA0),
                _ => (0x00, 0x60),
            },
            // MAIN_MENU_NEWGAME（default）。
            _ => (0x00, 0x20),
        };
        ((18, 222), (top + 2, bot - 2))
    }

    /// `Task_SetWin0BldRegsAndCheckSaveFile` 开头那七行寄存器（:225-231）；
    /// `Task_SetWin0BldRegsNoSaveFileCheck`（:310-316）与 `Task_PrintMainMenuText`
    /// （:335-341）写的是同一组。
    fn set_win0_bld_regs(&mut self) {
        self.live.win0_h = (0, 0);
        self.live.win0_v = (0, 0);
        self.live.winin = 0x0001;
        self.live.winout = 0x0021;
        // `BLDCNT_TGT1_(BG0|BG1|BG2|BG3|OBJ|BD) | BLDCNT_EFFECT_DARKEN` = 0x00FF。
        self.live.bldcnt = 0x00FF;
        self.live.bldy = 7;
        self.dirty = true;
    }

    fn live_tilemap_mut(&mut self) -> &mut [u16] {
        let rc = self
            .live
            .tilemap
            .get_or_insert_with(|| std::rc::Rc::new(vec![0u16; MAP_W * MAP_H]));
        std::rc::Rc::make_mut(rc).as_mut_slice()
    }

    fn live_chars_mut(&mut self) -> &mut [[u8; 32]] {
        let rc = self
            .live
            .chars
            .get_or_insert_with(|| std::rc::Rc::new(vec![[0u8; 32]; NUM_CHARS]));
        std::rc::Rc::make_mut(rc).as_mut_slice()
    }

    /// `LoadUserFrameToBg(0)`（:678-683）：把玩家挑的 user frame 的九个 tile
    /// 装到 0x1B1、调色板装进 BG 槽 2，再 `MainMenu_EraseWindow(ERROR)`。
    fn load_user_frame_to_bg(&mut self) {
        let ty = self.frame_type();
        let (sheet, _) = firered_data::studio_window_art::user(ty);
        for t in 0..9 {
            let (tx, tyy) = (t % 3, t / 3);
            let mut tile = [0u8; 32];
            for dy in 0..8 {
                for dx in 0..8 {
                    let b = sheet[(tyy * 8 + dy) * 12 + tx * 4 + dx / 2];
                    // port 的 user-frame 素材是 PNG 的原始 4bpp（高位是左
                    // 像素，`blit_user_frame_tile` 就是这么读的），而 BG 的
                    // char 数据里**低位是左像素** —— 装进来的时候倒一下。
                    let v = if dx % 2 == 0 { b >> 4 } else { b & 0xF };
                    tile[dy * 4 + dx / 2] |= if dx % 2 == 0 { v } else { v << 4 };
                }
            }
            self.live.frame_chars[t] = tile;
        }
        self.live.frame_pal = frame_palette(ty);
        // `MainMenu_EraseWindow(&sWindowTemplate[MAIN_MENU_WINDOW_ERROR])`
        // （:774-788）：矩形的宽高传的是 `tilemapLeft + width + 1` /
        // `tilemapTop + height + 1`（原作就这么写的），于是从 (2,14) 铺 28x20
        // 并绕回第 0、1 行 —— 那些格子是 tile 0（像素下标 0 = 透明），屏幕上
        // 什么都不改。
        self.fill_tilemap_rect(2, 14, 28, 20, 2 << 12);
        self.dirty = true;
    }

    fn show_save_error(&mut self) {
        self.load_user_frame_to_bg();
        self.window_mut(WINDOW_ERROR).fill(WINDOW_FILL);
        self.add_text(WINDOW_ERROR, 2, 2, TEXT_COLOR1, "Save file cannot be read.");
        self.add_text(WINDOW_ERROR, 2, 18, TEXT_COLOR1, "A: NEW GAME  B: TITLE");
        self.draw_window(WINDOW_ERROR);
        self.put_window_tilemap(WINDOW_ERROR);
        self.copy_window_to_vram(WINDOW_ERROR, COPYWIN_FULL);
        self.live.bg0_on = true;
        self.live.pal_live = true;
        self.live.win0_on = false;
        self.live.winout = 1;
        self.live.bldcnt = 0;
        self.fade.arm(PALETTES_ALL, 0, 16, 0, RGB_WHITE);
        self.dirty = true;
        self.stage = Stage::SaveErrorFadeIn;
    }

    /// `FillBgTilemapBufferRect`（src/bg.c）的 port 版：写一块 tilemap，越界按
    /// 32x32 的图**绕回**（`MainMenu_EraseWindow` 那个 28x20 正靠它绕到第 0、1
    /// 行）。
    fn fill_tilemap_rect(&mut self, x: i32, y: i32, w: i32, h: i32, entry: u16) {
        let tilemap = self.live_tilemap_mut();
        for dy in 0..h {
            for dx in 0..w {
                let tx = (x + dx).rem_euclid(MAP_W as i32) as usize;
                let ty = (y + dy).rem_euclid(MAP_H as i32) as usize;
                tilemap[ty * MAP_W + tx] = entry;
            }
        }
    }

    /// `MainMenu_DrawWindow`（:691-772）：窗口框一格宽，从
    /// `(tilemapLeft - 1, tilemapTop - 1)` 起；上边那块按**窗口整高**铺
    /// （`FillBgTilemapBufferRect(…, width, height, 2)` 的 height 传的是窗口
    /// 的高，:702-710），随后被 `PutWindowTilemap` 盖掉中间那块。
    fn draw_window(&mut self, win: usize) {
        let t = WINDOW_TEMPLATES[win];
        let (l, top) = (t.tilemap_left as i32, t.tilemap_top as i32);
        let (w, h) = (t.width as i32, t.height as i32);
        // 框那几个 tile 用的是 **palette 2**（`LoadUserFrameToBg` 把 user frame
        // 的调色板装在那儿），和窗口自己的 15 不是一回事。
        let f = |tile: u16| tile | (2 << 12);
        self.fill_tilemap_rect(l - 1, top - 1, 1, 1, f(0x1B1));
        self.fill_tilemap_rect(l, top - 1, w, h, f(0x1B2));
        self.fill_tilemap_rect(l + w, top - 1, 1, 1, f(0x1B3));
        self.fill_tilemap_rect(l - 1, top, 1, h, f(0x1B4));
        self.fill_tilemap_rect(l + w, top, 1, h, f(0x1B6));
        self.fill_tilemap_rect(l - 1, top + h, 1, 1, f(0x1B7));
        self.fill_tilemap_rect(l, top + h, w, 1, f(0x1B8));
        self.fill_tilemap_rect(l + w, top + h, 1, 1, f(0x1B9));
    }

    /// `PutWindowTilemap(windowId)`（src/window.c:243-256）：窗口那块矩形写满
    /// `baseBlock + i`，paletteNum 15。
    fn put_window_tilemap(&mut self, win: usize) {
        let t = WINDOW_TEMPLATES[win];
        let tilemap = self.live_tilemap_mut();
        for dy in 0..t.height as i32 {
            for dx in 0..t.width as i32 {
                let i = dy * t.width as i32 + dx;
                let entry = (t.base_block + i as u16) | ((t.palette_num as u16) << 12);
                let tx = t.tilemap_left as i32 + dx;
                let ty = t.tilemap_top as i32 + dy;
                tilemap[ty as usize * MAP_W + tx as usize] = entry;
            }
        }
        self.dirty = true;
    }

    /// `CopyWindowToVram(windowId, mode)`（src/window.c:223-241）：把窗口的像素
    /// 缓冲切成 8x8 的 tile 装进 `baseBlock`（`LoadBgTiles`）。`COPYWIN_MAP` 只
    /// 搬 tilemap（由 `PutWindowTilemap` 写过），`COPYWIN_GFX` 只搬 char，
    /// `COPYWIN_FULL` 两样都搬 —— 三者都落在同一帧里，画面上不分先后。
    fn copy_window_to_vram(&mut self, win: usize, mode: u8) {
        if mode != COPYWIN_MAP {
            let t = WINDOW_TEMPLATES[win];
            let was_some = self.windows[win].is_some();
            let buf = self.windows[win].take().unwrap_or_else(|| {
                TextWindow::new(t.width as usize * 8, t.height as usize * 8, WINDOW_FILL)
            });
            let chars = self.live_chars_mut();
            let mut idx = t.base_block as usize;
            for ty in 0..t.height as usize {
                for tx in 0..t.width as usize {
                    let mut tile = [0u8; 32];
                    for dy in 0..8 {
                        for dx in 0..8 {
                            let v = buf.at(tx * 8 + dx, ty * 8 + dy) & 0xF;
                            // GBA 的 4bpp：一个字节里**低位是左像素**。
                            tile[dy * 4 + dx / 2] |= if dx % 2 == 0 { v } else { v << 4 };
                        }
                    }
                    chars[idx] = tile;
                    idx += 1;
                }
            }
            #[cfg(not(target_os = "none"))]
            if was_some {
                self.windows[win] = Some(buf);
            }
            #[cfg(target_os = "none")]
            let _ = was_some;
        }
        self.dirty = true;
    }

    /// `AddTextPrinterParameterized3(windowId, FONT_NORMAL, x, y, color, -1, str)`
    /// （src/menu2.c:435）的 port 版：逐字把 16x16 的字形按
    /// `sFontHalfRowLookupTable` 的四档写进窗口缓冲（0/3 → 底色、1 → 正文、
    /// 2 → 阴影），笔每字前进 `字宽 + letterSpacing`（FONT_NORMAL 的
    /// letterSpacing 是 1）。
    fn add_text(&mut self, win: usize, x: i32, y: i32, color: [u8; 3], s: &str) {
        let (bg, fg, shadow) = (color[0], color[1], color[2]);
        let mut pen = x;
        let buf = self.window_mut(win);
        LatinFont::for_each_code(s, |code| {
            buf.put_latin_glyph_clipped(pen, y, 16, 16, code, fg, bg, shadow);
            pen += LatinFont::width(code) as i32 + NORMAL_LETTER_SPACING;
        });
    }

    /// `PrintContinueStats`（:610-616）。
    fn print_continue_stats(&mut self) {
        self.print_player_name();
        self.print_dex_count();
        self.print_play_time();
        self.print_badge_count();
    }

    /// `PrintPlayerName`（:618-629）："PLAYER" 在 x = 2，名字在 x = 62，y = 18。
    fn print_player_name(&mut self) {
        let name = self.player_name();
        self.add_text(WINDOW_CONTINUE, 2, 18, TEXT_COLOR2, "PLAYER");
        self.add_text(WINDOW_CONTINUE, 62, 18, TEXT_COLOR2, &name);
    }

    /// `PrintPlayTime`（:631-641）：`H:MM`，小时左对齐最多 3 位、分钟两位补零。
    fn print_play_time(&mut self) {
        let frames = self.save.as_ref().map(|s| s.play_frames).unwrap_or(0);
        let hours = frames / (60 * 3600);
        let minutes = (frames / (60 * 60)) % 60;
        let text = format!("{}:{:02}", hours, minutes);
        self.add_text(WINDOW_CONTINUE, 2, 34, TEXT_COLOR2, "TIME");
        self.add_text(WINDOW_CONTINUE, 62, 34, TEXT_COLOR2, &text);
    }

    /// `PrintDexCount`（:643-659）：只有 `FLAG_SYS_POKEDEX_GET` 为真才印这两行。
    /// 数字取 `GetKantoPokedexCount` / `GetNationalPokedexCount(FLAG_GET_CAUGHT)`；
    /// 英文版的 `gTextJPDummy_Hiki` 是空串（src/strings.c:974-976），所以数字
    /// 后面没有后缀。
    fn print_dex_count(&mut self) {
        let Some(save) = &self.save else { return };
        if !save.has_flag("FLAG_SYS_POKEDEX_GET") {
            return;
        }
        let national = save.national_dex_enabled();
        let dex = firered_data::pokedex_screen::DexFlags::from_names(&save.dex_seen, &save.dex_caught);
        let count = dex.count(if national { 386 } else { 151 }, true);
        let text = count.to_string();
        self.add_text(WINDOW_CONTINUE, 2, 50, TEXT_COLOR2, "POKéDEX");
        self.add_text(WINDOW_CONTINUE, 62, 50, TEXT_COLOR2, &text);
    }

    /// `PrintBadgeCount`（:661-676）：`FLAG_BADGE01_GET` 起八枚数一遍，一位数字。
    fn print_badge_count(&mut self) {
        let Some(save) = &self.save else { return };
        let mut n = 0;
        for i in 1..=8 {
            let name = format!("FLAG_BADGE{:02}_GET", i);
            if save.has_flag(&name) {
                n += 1;
            }
        }
        let text = n.to_string();
        self.add_text(WINDOW_CONTINUE, 2, 66, TEXT_COLOR2, "BADGES");
        self.add_text(WINDOW_CONTINUE, 62, 66, TEXT_COLOR2, &text);
    }

    /// `Task_PrintMainMenuText`（:332-392）：先写同一组寄存器，再把窗口调色板
    /// 的项 1 换成性别色，最后按菜单类型铺窗口、印字、画框。
    fn print_main_menu_text(&mut self) {
        self.set_win0_bld_regs();
        let female = self.save.as_ref().map(|s| s.player_female).unwrap_or(false);
        // `LoadPalette(&pal, BG_PLTT_ID(15) + 1, PLTT_SIZEOF(1))`：RGB(4,16,31)
        // 男 / RGB(31,3,21) 女（:342-346）。
        self.live.text_pal[1] = if female {
            31 | (3 << 5) | (21 << 10)
        } else {
            4 | (16 << 5) | (31 << 10)
        };
        for w in self.windows.iter_mut() {
            *w = None;
        }
        match self.menu_type {
            MAIN_MENU_NEWGAME => {
                // 没有存档：一张 24x2 的 NEW GAME 小窗。
                self.add_text(WINDOW_NEWGAME_ONLY, 2, 2, TEXT_COLOR1, "NEW GAME");
                self.draw_window(WINDOW_NEWGAME_ONLY);
                self.put_window_tilemap(WINDOW_NEWGAME_ONLY);
                self.copy_window_to_vram(WINDOW_NEWGAME_ONLY, COPYWIN_FULL);
            }
            MAIN_MENU_CONTINUE => {
                self.add_text(WINDOW_CONTINUE, 2, 2, TEXT_COLOR1, "CONTINUE");
                self.print_continue_stats();
                self.copy_window_to_vram(WINDOW_CONTINUE, COPYWIN_GFX);
                self.add_text(WINDOW_NEWGAME, 2, 2, TEXT_COLOR1, "NEW GAME");
                self.draw_window(WINDOW_CONTINUE);
                self.draw_window(WINDOW_NEWGAME);
                self.put_window_tilemap(WINDOW_CONTINUE);
                self.put_window_tilemap(WINDOW_NEWGAME);
                self.copy_window_to_vram(WINDOW_NEWGAME, COPYWIN_FULL);
            }
            _ => {
                self.add_text(WINDOW_CONTINUE, 2, 2, TEXT_COLOR1, "CONTINUE");
                self.print_continue_stats();
                self.copy_window_to_vram(WINDOW_CONTINUE, COPYWIN_GFX);
                self.add_text(WINDOW_NEWGAME, 2, 2, TEXT_COLOR1, "NEW GAME");
                self.copy_window_to_vram(WINDOW_NEWGAME, COPYWIN_GFX);
                self.add_text(WINDOW_MYSTERYGIFT, 2, 2, TEXT_COLOR1, "MYSTERY GIFT");
                self.draw_window(WINDOW_CONTINUE);
                self.draw_window(WINDOW_NEWGAME);
                self.draw_window(WINDOW_MYSTERYGIFT);
                self.put_window_tilemap(WINDOW_CONTINUE);
                self.put_window_tilemap(WINDOW_NEWGAME);
                self.put_window_tilemap(WINDOW_MYSTERYGIFT);
                self.copy_window_to_vram(WINDOW_MYSTERYGIFT, COPYWIN_FULL);
            }
        }
    }

    /// 菜单的调色板缓冲这一帧有没有被搬进 PAL RAM（`VBlankCB_MainMenu` 装上了没）
    /// —— 交棒给 `Task_NewGameScene` 时它决定"上一屏留在 PAL RAM 里的 `PLTT[0]`
    /// 是哪一份"（无存档那条路走不到 `Task_WaitDma3AndFadeIn`，所以是 CRY 留下的
    /// 陈旧白）。
    pub(crate) fn palette_live(&self) -> bool {
        self.shown.pal_live
    }

    /// `StartNewGameScene`（src/oak_speech.c:686-692）的
    /// `gPlttBufferUnfaded[0] = RGB_BLACK; gPlttBufferFaded[0] = RGB_BLACK;`：
    /// 菜单的调色板缓冲第 0 项变黑，下一次搬运（这一帧的 VBlank）之后画出来的
    /// 菜单底色就是黑的 —— 那是交棒那一帧的菜单。
    pub(crate) fn start_new_game_backdrop_black(&mut self) {
        self.live.bg_pal[0] = RGB_BLACK;
        self.shown.bg_pal[0] = RGB_BLACK;
    }

    fn frame_type(&self) -> usize {
        self.save.as_ref().map(|s| s.frame_type as usize).unwrap_or(0) % 10
    }

    fn player_name(&self) -> String {
        let name = self.save.as_ref().map(|s| s.player_name.clone()).unwrap_or_default();
        if name.is_empty() {
            "RED".to_string()
        } else {
            name
        }
    }

    /// 光标带：`Task_UpdateVisualSelection`（:404-408）。
    fn update_visual_selection(&mut self) {
        let (h, v) = self.win0_rect();
        self.live.win0_h = h;
        self.live.win0_v = v;
        self.dirty = true;
    }

    /// `HandleMenuInput`（:568-597）。返回 `TRUE` = 光标动过（任务回
    /// `Task_UpdateVisualSelection` 重画带子）。
    fn handle_menu_input(&mut self, input: &InputState) -> bool {
        if input.is_just_pressed(GbButton::A) {
            // `PlaySE(SE_SELECT)` + `BeginNormalPaletteFade(PALETTES_ALL, 0, 0,
            // 16, RGB_BLACK)`；选中的落点在 `Task_ExecuteMainMenuSelection`。
            // Without an adapter, rfu_LMAN_REQBN_softReset_and_checkID holds
            // the sampled A edge across the next 27 VBlanks before fade-out.
            self.stage = Stage::CheckWirelessAdapter(27);
            return false;
        }
        if input.is_just_pressed(GbButton::B) {
            // `PlaySE(SE_SELECT)` + 淡黑 + `WIN0H/WIN0V` 复位成全屏 → 回标题屏。
            self.fade.arm(PALETTES_ALL, 0, 0, 16, RGB_BLACK);
            self.live.win0_h = (0, 240);
            self.live.win0_v = (0, 160);
            self.stage = Stage::ReturnToTitle;
            self.dirty = true;
            return false;
        }
        if input.is_just_pressed(GbButton::Up) && self.cursor > 0 {
            self.cursor -= 1;
            return true;
        }
        if input.is_just_pressed(GbButton::Down)
            && self.cursor < MENU_CURSOR_Y_MAX[self.menu_type as usize]
        {
            self.cursor += 1;
            return true;
        }
        false
    }

    /// `Task_ExecuteMainMenuSelection` 的动作判定（:418-491）。
    fn selection(&mut self) -> MenuExit {
        #[cfg(target_os = "none")]
        {
            self.live.tilemap = None;
            self.live.chars = None;
            self.shown.tilemap = None;
            self.shown.chars = None;
        }
        if self.menu_type == MAIN_MENU_MYSTERYGIFT && self.cursor == 2 {
            if let Some(save) = self.save.take() {
                return MenuExit::MysteryGift(save);
            }
        }
        let newgame = match self.menu_type {
            MAIN_MENU_CONTINUE => self.cursor == 1,
            MAIN_MENU_MYSTERYGIFT => match self.cursor {
                1 | 2 => self.cursor == 1,
                _ => false,
            },
            _ => true,
        };
        if newgame {
            self.save = None;
            return MenuExit::NewGame;
        }
        match self.save.take() {
            Some(s) => MenuExit::Continue(s),
            None => MenuExit::NewGame,
        }
    }

    /// 一帧（`CB2_MainMenu`：`RunTasks` + `AnimateSprites` + `BuildOamBuffer` +
    /// `UpdatePaletteFade`，:141-147）。返回 `Some` = 这一屏该交棒了。
    pub fn tick(&mut self, input: &InputState) -> Option<MenuExit> {
        // 发布上一帧的写：当 BG0 尚未开启时，`draw` 完全不读 `tilemap` / `chars`，
        // 保持 `shown` 的引用为 `None` 可确保 `print_main_menu_text` 原地写单份缓冲（省 13 KiB 堆拷贝）。
        if self.dirty {
            let hide_vram = !self.live.bg0_on;
            self.shown = self.live.clone();
            if hide_vram {
                self.shown.tilemap = None;
                self.shown.chars = None;
            }
            self.dirty = false;
        } else {
            if self.live.bg0_on && !self.shown.bg0_on {
                self.shown.tilemap = self.live.tilemap.clone();
                self.shown.chars = self.live.chars.clone();
            }
            self.shown.win0_h = self.live.win0_h;
            self.shown.win0_v = self.live.win0_v;
            self.shown.winin = self.live.winin;
            self.shown.winout = self.live.winout;
            self.shown.bldcnt = self.live.bldcnt;
            self.shown.bldy = self.live.bldy;
            self.shown.bg0_on = self.live.bg0_on;
            self.shown.win0_on = self.live.win0_on;
            self.shown.pal_live = self.live.pal_live;
            self.shown.fade_y = self.live.fade_y;
            self.shown.fade_color = self.live.fade_color;
        }

        let mut exit = None;
        match self.stage {
            Stage::CheckSaveFile => {
                if !self.fade.active {
                    self.set_win0_bld_regs();
                    if self.save.is_some() {
                        self.load_user_frame_to_bg();
                        // `IsMysteryGiftEnabled()`（:236）：旗标在存档里。
                        let mg = self
                            .save
                            .as_deref()
                            .map(crate::mystery_gift_menu::is_enabled_in_save)
                            .unwrap_or(false);
                        self.menu_type =
                            if mg { MAIN_MENU_MYSTERYGIFT } else { MAIN_MENU_CONTINUE };
                        self.stage = Stage::NoSaveFileCheck;
                    } else if self.save_broken {
                        self.menu_type = MAIN_MENU_NEWGAME;
                        self.show_save_error();
                    } else {
                        // `SAVE_STATUS_EMPTY`（default，:264-269）。
                        self.load_user_frame_to_bg();
                        self.menu_type = MAIN_MENU_NEWGAME;
                        self.stage = Stage::NoSaveFileCheck;
                    }
                }
            }
            Stage::SaveErrorFadeIn => {
                if !self.fade.active { self.stage = Stage::SaveErrorInput; }
            }
            Stage::SaveErrorInput => {
                if !self.fade.active { self.handle_menu_input(input); }
            }
            Stage::NoSaveFileCheck => {
                if !self.fade.active {
                    self.set_win0_bld_regs();
                    // 新游戏那一支**一帧菜单都不显示**：直接去
                    // `Task_ExecuteMainMenuSelection`（:306-323）。
                    self.stage = if self.menu_type == MAIN_MENU_NEWGAME {
                        Stage::ExecuteSelection
                    } else {
                        Stage::WaitFadeAndPrint
                    };
                }
            }
            Stage::WaitFadeAndPrint => {
                if !self.fade.active {
                    self.print_main_menu_text();
                    self.stage = Stage::WaitDma3AndFadeIn;
                }
            }
            Stage::WaitDma3AndFadeIn => {
                // `WaitDma3Request(-1) != -1`：拷贝在下一个 VBlank 落地，所以
                // 这一支只停一帧（:393-402）。
                self.stage = Stage::UpdateVisualSelection;
                self.live.bg0_on = true;
                self.live.pal_live = true;
                // `BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0xFFFF)`：从白
                // 淡入。
                self.fade.arm(PALETTES_ALL, 0, 16, 0, RGB_WHITE);
            }
            Stage::UpdateVisualSelection => {
                self.update_visual_selection();
                self.stage = Stage::HandleMenuInput;
            }
            Stage::HandleMenuInput => {
                // 光标动过就回 `Task_UpdateVisualSelection` 重画那条带子。
                if !self.fade.active && self.handle_menu_input(input) {
                    self.stage = Stage::UpdateVisualSelection;
                }
            }
            Stage::CheckWirelessAdapter(1) => {
                self.fade.arm(PALETTES_ALL, 0, 0, 16, RGB_BLACK);
                self.stage = Stage::ExecuteSelection;
            }
            Stage::CheckWirelessAdapter(remaining) => {
                self.stage = Stage::CheckWirelessAdapter(remaining - 1);
            }
            Stage::ExecuteSelection => {
                if !self.fade.active {
                    exit = Some(self.selection());
                }
            }
            Stage::ReturnToTitle => {
                if !self.fade.active {
                    exit = Some(MenuExit::BackToTitle);
                }
            }
        }
        // `CB2_MainMenu` 尾巴上的 `UpdatePaletteFade`。
        if let Some((y, color, _selected)) = self.fade.step() {
            self.live.fade_y = y;
            self.live.fade_color = color;
        }
        exit
    }

    pub fn debug_snapshot(&self) -> serde_json::Value {
        serde_json::json!({
            "stage": format!("{:?}", self.stage),
            "menu_type": self.menu_type,
            "cursor": self.cursor,
            "fade_active": self.fade.active,
            "save_broken": self.save_broken,
            "text_pal_1": self.live.text_pal[1],
            "ready": matches!(self.stage, Stage::HandleMenuInput | Stage::SaveErrorInput) && !self.fade.active,
        })
    }

    pub(crate) fn unblended_static_key(&self) -> u64 {
        let v = &self.shown;
        let mut h = 0x4D4D_0000_0000_0001u64;
        let mix = |acc: u64, x: u64| {
            acc.rotate_left(9)
                .wrapping_add(x)
                .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        };
        h = mix(
            h,
            u64::from(v.bg0_on) | (u64::from(v.win0_on) << 1) | (1u64 << 2),
        );
        h = mix(h, (v.win0_h.0 as u16 as u64) | ((v.win0_h.1 as u16 as u64) << 16));
        h = mix(h, (v.win0_v.0 as u16 as u64) | ((v.win0_v.1 as u16 as u64) << 16));
        h = mix(
            h,
            u64::from(v.winin)
                | (u64::from(v.winout) << 16)
                | (u64::from(v.bldcnt) << 32)
                | ((v.bldy as u64) << 48),
        );
        h = mix(h, 0);
        h = mix(h, u64::from(self.menu_type) | (u64::from(self.cursor) << 8));
        h = mix(
            h,
            v.tilemap
                .as_ref()
                .map_or(0, |rc| std::rc::Rc::as_ptr(rc) as usize as u64),
        );
        h = mix(
            h,
            v.chars
                .as_ref()
                .map_or(0, |rc| std::rc::Rc::as_ptr(rc) as usize as u64),
        );
        h.max(1)
    }

    /// Returns a deterministic visual state key when `shown` cannot change until
    /// another `dirty` write or register transition occurs, allowing GBA Mode 3
    /// to skip redundant software framebuffer fills on idle frames.
    pub fn static_mode3_frame_key(&self) -> Option<u64> {
        if self.dirty {
            return None;
        }
        let v = &self.shown;
        if v.pal_live && v.fade_y == 0 && v.fade_color == RGB_BLACK {
            return Some(self.unblended_static_key());
        }
        let mut h = 0x4D4D_0000_0000_0001u64;
        let mix = |acc: u64, x: u64| acc.rotate_left(9).wrapping_add(x).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        h = mix(h, u64::from(v.bg0_on) | (u64::from(v.win0_on) << 1) | (u64::from(v.pal_live) << 2));
        h = mix(h, (v.win0_h.0 as u16 as u64) | ((v.win0_h.1 as u16 as u64) << 16));
        h = mix(h, (v.win0_v.0 as u16 as u64) | ((v.win0_v.1 as u16 as u64) << 16));
        h = mix(h, u64::from(v.winin) | (u64::from(v.winout) << 16) | (u64::from(v.bldcnt) << 32) | ((v.bldy as u64) << 48));
        h = mix(h, (v.fade_y as u32 as u64) | (u64::from(v.fade_color) << 32));
        h = mix(h, u64::from(self.menu_type) | (u64::from(self.cursor) << 8));
        h = mix(h, v.tilemap.as_ref().map_or(0, |rc| std::rc::Rc::as_ptr(rc) as usize as u64));
        h = mix(h, v.chars.as_ref().map_or(0, |rc| std::rc::Rc::as_ptr(rc) as usize as u64));
        Some(h.max(1))
    }

    pub(crate) fn gba_mode3_hw_fade(&self) -> Option<(u64, bool, u8)> {
        if self.dirty {
            return None;
        }
        let v = &self.shown;
        if !v.pal_live {
            return Some((0, true, 16));
        }
        let is_black = v.fade_color == RGB_BLACK;
        let is_white = v.fade_color == crate::title::RGB_WHITE;
        if v.fade_y >= 16 && (is_black || is_white) {
            return Some((0, is_white, 16));
        }
        if v.fade_y > 0 && (is_black || is_white) {
            return Some((self.unblended_static_key(), is_white, v.fade_y.min(16) as u8));
        }
        None
    }

    pub(crate) fn draw_unblended(&self, fb: &mut FrameBuffer) {
        self.draw_inner(fb, true);
    }

    /// 画出这一帧：唯一一条 BG0 + `WIN0` 的横带 + 带外的 `BLDY 7` 压暗。
    pub fn draw(&self, fb: &mut FrameBuffer) {
        self.draw_inner(fb, false);
    }

    fn draw_inner(&self, fb: &mut FrameBuffer, force_unblended: bool) {
        let v = &self.shown;
        let fade_y = if force_unblended { 0 } else { v.fade_y };
        let pal_live = force_unblended || v.pal_live;
        let darken_on = (v.bldcnt >> 6) == 3 && (v.bldcnt & (1 << 5)) != 0;
        let eval_pal = |pal: &[u16; 16], do_darken: bool| -> [u32; 16] {
            std::array::from_fn(|i| {
                let c = if !pal_live {
                    Rgba::WHITE
                } else {
                    expand_5bit(blend_entry(pal[i], v.fade_color, fade_y))
                };
                let c = if do_darken { darken(c, v.bldy) } else { c };
                u32::from_le_bytes([c.r, c.g, c.b, 255])
            })
        };
        let bg_lit = eval_pal(&v.bg_pal, false);
        let bg_dim = eval_pal(&v.bg_pal, darken_on);
        let frame_lit = eval_pal(&v.frame_pal, false);
        let frame_dim = eval_pal(&v.frame_pal, darken_on);
        let text_lit = eval_pal(&v.text_pal, false);
        let text_dim = eval_pal(&v.text_pal, darken_on);
        let zero_lit_rgba = if !pal_live {
            Rgba::WHITE
        } else {
            expand_5bit(blend_entry(0, v.fade_color, fade_y))
        };
        let zero_lit = u32::from_le_bytes([zero_lit_rgba.r, zero_lit_rgba.g, zero_lit_rgba.b, 255]);
        let zero_dim_rgba = if darken_on {
            darken(zero_lit_rgba, v.bldy)
        } else {
            zero_lit_rgba
        };
        let zero_dim = u32::from_le_bytes([zero_dim_rgba.r, zero_dim_rgba.g, zero_dim_rgba.b, 255]);

        let fb_w = fb.width as usize;
        let fb_h = fb.height as usize;
        let x_end = (GBA_SCREEN_WIDTH as usize).min(fb_w);
        let y_end = (GBA_SCREEN_HEIGHT as usize).min(fb_h);
        let tilemap_slice = v.tilemap.as_deref().map(Vec::as_slice).unwrap_or(&[]);
        let chars_slice = v.chars.as_deref().map(Vec::as_slice).unwrap_or(&[]);

        if !v.bg0_on || tilemap_slice.is_empty() {
            for y in 0..y_end {
                let in_band_y = (y as i32) >= v.win0_v.0 && (y as i32) < v.win0_v.1;
                let row_bytes = &mut fb.data[y * fb_w * 4..(y * fb_w + x_end) * 4];
                if !v.win0_on || !in_band_y {
                    let mask = v.winout;
                    let px = if (mask & 0x0020) != 0 { bg_dim[0] } else { bg_lit[0] };
                    let (pre, words, post) = unsafe { row_bytes.align_to_mut::<u32>() };
                    if pre.is_empty() && post.is_empty() {
                        words.fill(px);
                        continue;
                    }
                }
                for (x, dst) in row_bytes.chunks_exact_mut(4).enumerate() {
                    let inside = v.win0_on
                        && in_band_y
                        && (x as i32) >= v.win0_h.0
                        && (x as i32) < v.win0_h.1;
                    let mask = if inside { v.winin } else { v.winout };
                    let px = if (mask & 0x0020) != 0 { bg_dim[0] } else { bg_lit[0] };
                    dst.copy_from_slice(&px.to_le_bytes());
                }
            }
            return;
        }

        let zero_pal_lit = [zero_lit; 16];
        let zero_pal_dim = [zero_dim; 16];

        for y in 0..y_end {
            let ty = y >> 3;
            let row_in_tile = (y & 7) << 2;
            let in_band_y = v.win0_on && (y as i32) >= v.win0_v.0 && (y as i32) < v.win0_v.1;
            let out_row = &mut fb.data[y * fb_w * 4..(y * fb_w + x_end) * 4];
            let out_ptr = out_row.as_mut_ptr();
            let aligned = (out_ptr as usize & 3) == 0;

            if aligned && x_end == 240 {
                let dst_row = out_ptr as *mut u32;
                let tm_row = ty * MAP_W;
                for tx in 0..30usize {
                    let x0 = (tx * 8) as i32;
                    let x1 = x0 + 8;
                    let uniform_win = !in_band_y
                        || x1 <= v.win0_h.0
                        || x0 >= v.win0_h.1
                        || (x0 >= v.win0_h.0 && x1 <= v.win0_h.1);
                    let entry = tilemap_slice[tm_row + tx];
                    let tile = (entry & 0x03FF) as usize;
                    let pal = ((entry >> 12) & 0xF) as usize;
                    let nibbles: u32 = if (0x1B1..=0x1B9).contains(&tile) {
                        let t = &v.frame_chars[tile - 0x1B1];
                        u32::from_le_bytes([
                            t[row_in_tile],
                            t[row_in_tile + 1],
                            t[row_in_tile + 2],
                            t[row_in_tile + 3],
                        ])
                    } else if let Some(t) = chars_slice.get(tile) {
                        u32::from_le_bytes([
                            t[row_in_tile],
                            t[row_in_tile + 1],
                            t[row_in_tile + 2],
                            t[row_in_tile + 3],
                        ])
                    } else {
                        0
                    };

                    if uniform_win {
                        let inside = in_band_y && x0 >= v.win0_h.0 && x0 < v.win0_h.1;
                        let mask = if inside { v.winin } else { v.winout };
                        let dim = (mask & 0x0020) != 0;
                        let base_px = if dim { bg_dim[0] } else { bg_lit[0] };
                        let dst = unsafe { dst_row.add(tx * 8) };
                        if (mask & 0x0001) == 0 || nibbles == 0 {
                            unsafe {
                                *dst = base_px;
                                *dst.add(1) = base_px;
                                *dst.add(2) = base_px;
                                *dst.add(3) = base_px;
                                *dst.add(4) = base_px;
                                *dst.add(5) = base_px;
                                *dst.add(6) = base_px;
                                *dst.add(7) = base_px;
                            }
                        } else {
                            let pal_lut: &[u32; 16] = match (pal, dim) {
                                (0, false) => &bg_lit,
                                (0, true) => &bg_dim,
                                (2, false) => &frame_lit,
                                (2, true) => &frame_dim,
                                (15, false) => &text_lit,
                                (15, true) => &text_dim,
                                (_, false) => &zero_pal_lit,
                                (_, true) => &zero_pal_dim,
                            };
                            let mut n = nibbles;
                            for k in 0..8usize {
                                let idx = (n & 0xF) as usize;
                                n >>= 4;
                                unsafe {
                                    *dst.add(k) = if idx == 0 { base_px } else { pal_lut[idx] };
                                }
                            }
                        }
                    } else {
                        let mut n = nibbles;
                        for k in 0..8usize {
                            let idx = (n & 0xF) as usize;
                            n >>= 4;
                            let x = x0 + k as i32;
                            let inside = in_band_y && x >= v.win0_h.0 && x < v.win0_h.1;
                            let mask = if inside { v.winin } else { v.winout };
                            let dim = (mask & 0x0020) != 0;
                            let mut px = if dim { bg_dim[0] } else { bg_lit[0] };
                            if (mask & 0x0001) != 0 && idx != 0 {
                                px = match (pal, dim) {
                                    (0, false) => bg_lit[idx],
                                    (0, true) => bg_dim[idx],
                                    (2, false) => frame_lit[idx],
                                    (2, true) => frame_dim[idx],
                                    (15, false) => text_lit[idx],
                                    (15, true) => text_dim[idx],
                                    (_, false) => zero_lit,
                                    (_, true) => zero_dim,
                                };
                            }
                            unsafe {
                                *dst_row.add(tx * 8 + k) = px;
                            }
                        }
                    }
                }
                continue;
            }

            for x in 0..x_end {
                let inside = in_band_y
                    && (x as i32) >= v.win0_h.0
                    && (x as i32) < v.win0_h.1;
                let mask = if inside { v.winin } else { v.winout };
                let dim = (mask & 0x0020) != 0;
                let mut px = if dim { bg_dim[0] } else { bg_lit[0] };
                if (mask & 0x0001) != 0 {
                    let entry = tilemap_slice[ty * MAP_W + (x >> 3)];
                    let tile = (entry & 0x03FF) as usize;
                    let pal = ((entry >> 12) & 0xF) as usize;
                    let b = if (0x1B1..=0x1B9).contains(&tile) {
                        v.frame_chars[tile - 0x1B1][row_in_tile + ((x & 7) >> 1)]
                    } else if let Some(t) = chars_slice.get(tile) {
                        t[row_in_tile + ((x & 7) >> 1)]
                    } else {
                        0
                    };
                    let idx = if (x & 1) == 0 { b & 0xF } else { b >> 4 } as usize;
                    if idx != 0 {
                        px = match (pal, dim) {
                            (0, false) => bg_lit[idx],
                            (0, true) => bg_dim[idx],
                            (2, false) => frame_lit[idx],
                            (2, true) => frame_dim[idx],
                            (15, false) => text_lit[idx],
                            (15, true) => text_dim[idx],
                            (_, false) => zero_lit,
                            (_, true) => zero_dim,
                        };
                    }
                }
                if aligned {
                    unsafe { *(out_ptr as *mut u32).add(x) = px; }
                } else {
                    out_row[x * 4..x * 4 + 4].copy_from_slice(&px.to_le_bytes());
                }
            }
        }
    }
}

/// `sUserFrames[type]` 的调色板装进 BG 槽 2（`LoadUserFrameToBg` 的
/// `LoadPalette(…, BG_PLTT_ID(2), PLTT_SIZE_4BPP)`）。port 的表是 8bit 展开值，
/// 而 `BlendPalette` 在 5bit 域里算，所以这里折回 5bit（`v8 >> 3`，与
/// `<<3 | >>2` 的展开互逆）。
fn frame_palette(ty: usize) -> [u16; 16] {
    let mut out = [0u16; 16];
    let (_, src) = firered_data::studio_window_art::user(ty);
    for i in 0..16 {
        let v = |k: usize| (src[i][k] >> 3) as u16;
        out[i] = v(0) | (v(1) << 5) | (v(2) << 10);
    }
    out
}

/// `COPYWIN_*`（include/window.h:34-39）。
const COPYWIN_MAP: u8 = 0;
const COPYWIN_GFX: u8 = 1;
const COPYWIN_FULL: u8 = 2;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::FireRedGame;

    /// 一份能过菜单的存档：名字、时间、图鉴/徽章旗标都能自己摆。
    fn save() -> SaveState {
        let g = FireRedGame::new("PalletTown").unwrap();
        g.to_save()
    }

    fn menu(s: SaveFileStatus) -> MainMenu {
        MainMenu::new(s)
    }

    /// 把菜单推到"等输入"那一拍（`Task_HandleMenuInput` 且淡入已结束）。
    fn run_to_input(m: &mut MainMenu, frames: u32) {
        let input = InputState::new();
        for _ in 0..frames {
            if m.tick(&input).is_some() {
                return;
            }
        }
    }

    /// 某个窗口缓冲里一块矩形内的"墨点"数：正文色是 11（`sTextColor1`）或 1
    /// （`sTextColor2` 的性别色），底色是 10。
    fn ink(win: &Option<TextWindow>, x0: i32, y0: i32, x1: i32, y1: i32) -> usize {
        let Some(win) = win.as_ref() else {
            return 0;
        };
        let mut n = 0;
        for y in y0..y1 {
            for x in x0..x1 {
                if *&x < 0 || y < 0 || x as usize >= win.width() || y as usize >= win.height() {
                    continue;
                }
                let v = win.at(x as usize, y as usize);
                if v == 11 || v == 1 {
                    n += 1;
                }
            }
        }
        n
    }

    fn frame(m: &MainMenu) -> FrameBuffer {
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(GBA_SCREEN_WIDTH, GBA_SCREEN_HEIGHT),
            Rgba::BLACK,
        );
        m.draw(&mut fb);
        fb
    }

    /// `Task_SetWin0BldRegsAndCheckSaveFile` → `MoveWindowByMenuTypeAndCursorPos`
    /// （src/main_menu.c:221-277, 534-566）：有存档时 `tCursorPos` 从 0
    /// （CONTINUE）起，`WIN0H` 恒为 18..222，`WIN0V` 写进去的是
    /// `(top + (2 << 8)) | (bot - 2)` —— 可见带 2..58（CONTINUE）/ 2..30
    /// （NEW GAME）/ 98..126（光标 1）/ 130..158（光标 2）。
    #[test]
    fn the_cursor_band_walks_the_roms_four_ranges() {
        let mut m = menu(SaveFileStatus::Ok(Box::new(save())));
        assert_eq!(m.menu_type, MAIN_MENU_CONTINUE, "a save selects CONTINUE");
        assert_eq!(m.cursor, 0, "…and the cursor starts on it");
        run_to_input(&mut m, 40);
        // `shown` 慢一帧（VRAM/寄存器的写在下一帧才画），`live` 是当场那一份。
        m.tick(&InputState::new());
        assert_eq!(m.shown.win0_h, (18, 222), "WIN0H: WIN_RANGE(18, 222)");
        assert_eq!(m.shown.win0_v, (2, 94), "cursor 0: 0x00..0x60 shrunk by 2");
        // DOWN → 光标 1（NEW GAME 那一格）。
        let mut input = InputState::new();
        input.press(GbButton::Down);
        m.tick(&input);
        assert_eq!(m.cursor, 1, "DOWN moves the cursor");
        // 光标动过的那一帧只把任务接到 `Task_UpdateVisualSelection`，
        // 寄存器是下一帧写的。
        m.tick(&InputState::new());
        assert_eq!(m.live.win0_v, (0x62, 0x7E), "cursor 1: 0x60..0x80, shrunk by 2");
        // `sMenuCursorYMax[MAIN_MENU_CONTINUE] = 1`：到底了，DOWN 不动。
        input.press(GbButton::Down);
        m.tick(&input);
        assert_eq!(m.cursor, 1, "sMenuCursorYMax stops the cursor");
        // UP 回去。
        let mut input = InputState::new();
        input.press(GbButton::Up);
        m.tick(&input);
        m.tick(&InputState::new());
        assert_eq!(m.cursor, 0);
        assert_eq!(m.live.win0_v, (2, 94), "…and the band is back");
        // NEW GAME（无存档）那一支：0x00..0x20 —— 24 行高的带子。
        let mut n = menu(SaveFileStatus::Empty);
        n.tick(&InputState::new());
        assert_eq!(n.menu_type, MAIN_MENU_NEWGAME);
        assert_eq!(n.live.win0_v, (0, 0), "…no band before the print stage");
        // MYSTERY GIFT 有第三格（0x80..0xA0），CONTINUE 没有。
        let mut mg = save();
        mg.flags.push("FLAG_SYS_MYSTERY_GIFT_ENABLED".to_string());
        let mut m2 = menu(SaveFileStatus::Ok(Box::new(mg)));
        run_to_input(&mut m2, 40);
        assert_eq!(m2.menu_type, MAIN_MENU_MYSTERYGIFT, "IsMysteryGiftEnabled");
        let mut input = InputState::new();
        for _ in 0..2 {
            input.begin_frame();
            input.press(GbButton::Down);
            m2.tick(&input);
            m2.tick(&InputState::new());
            input.release(GbButton::Down);
        }
        m2.tick(&InputState::new());
        assert_eq!(m2.cursor, 2);
        assert_eq!(m2.live.win0_v, (0x82, 0x9E), "cursor 2: 0x80..0xA0, shrunk by 2");
    }

    /// `BLDY = 7` 只在 `WIN0` **外面**生效：带内是原色，带外是压暗过的
    /// （`WININ = 0x0001` 只有 BG0 位，没有效果位；`WINOUT = 0x0021` 有第 5
    /// 位的效果使能）。压暗的算法见 `title::darken`：R 走 `a - (a*7)/16`、
    /// G/B 走 `floor(a*9/16)`，所以整屏白会变成 (144,143,143)。
    #[test]
    fn the_darkening_rides_the_window_only() {
        let mut m = menu(SaveFileStatus::Ok(Box::new(save())));
        run_to_input(&mut m, 40);
        let fb = frame(&m);
        // 框 art 的环 13（`sUserFrames[0]` 的 (140,140,206)）：带里那一格是原色，
        // 带外同一张 tile（NEW GAME 窗上沿）是压暗过的。
        assert_eq!(fb.get_pixel(100, 2).unwrap(), Rgba::new(140, 140, 206, 255), "the band");
        assert_eq!(fb.get_pixel(100, 98).unwrap(), Rgba::new(79, 78, 115, 255), "…the outside");
        // 底色 `sBg_Pal[0]` = (139,148,255) 的 5bit 展开：带外一律压暗。
        assert_eq!(fb.get_pixel(2, 120).unwrap(), Rgba::new(79, 83, 143, 255), "the backdrop");
        // 窗口里的白在带内不受影响。
        assert_eq!(fb.get_pixel(100, 20).unwrap(), Rgba::WHITE, "the CONTINUE window");
    }

    /// `Task_PrintMainMenuText`（src/main_menu.c:332-392）+ `PrintContinueStats`
    /// （:610-676）：CONTINUE 的四行摘要 —— 名字（PLAYER 与名字各占一格）、时间
    /// `H:MM`、**只有拿到图鉴才有的 POKéDEX 行**、八枚徽章数。
    #[test]
    fn the_continue_rows_come_from_the_save() {
        let mut s = save();
        s.player_name = "AA".to_string();
        s.play_frames = 3 * 3600 * 60 + 5 * 60; // 3:05
        let mut m = menu(SaveFileStatus::Ok(Box::new(s)));
        run_to_input(&mut m, 40);
        let win = m.windows[WINDOW_CONTINUE].clone();
        assert!(ink(&win, 2, 2, 60, 18) > 0, "the CONTINUE label");
        assert!(ink(&win, 2, 18, 60, 34) > 0, "the PLAYER label");
        // x = 62 起是值：名字、时间、徽章数。
        assert!(ink(&win, 62, 18, 62 + 7 * 8, 34) > 0, "the player name");
        assert!(ink(&win, 2, 34, 60, 50) > 0, "the TIME label");
        let time = ink(&win, 62, 34, 62 + 6 * 8, 50);
        assert!(time > 0, "the H:MM value");
        assert!(ink(&win, 2, 66, 60, 82) > 0, "the BADGES label");
        assert!(ink(&win, 62, 66, 62 + 8, 82) > 0, "the badge count");
        // 没有 `FLAG_SYS_POKEDEX_GET`：POKéDEX 那两行整块不印（那一行是白的）。
        assert_eq!(ink(&win, 2, 50, 120, 66), 0, "POKéDEX is gated on the flag");
        // 拿到图鉴：标签和数字都出来。
        let mut s2 = save();
        s2.flags.push("FLAG_SYS_POKEDEX_GET".to_string());
        s2.dex_caught = vec!["PIKACHU".to_string(), "RATTATA".to_string()];
        s2.dex_seen = s2.dex_caught.clone();
        let mut m2 = menu(SaveFileStatus::Ok(Box::new(s2)));
        run_to_input(&mut m2, 40);
        let win2 = m2.windows[WINDOW_CONTINUE].clone();
        assert!(ink(&win2, 2, 50, 60, 66) > 0, "the POKéDEX label");
        assert!(ink(&win2, 62, 50, 62 + 4 * 8, 66) > 0, "…and its count");
        // 名字长了，值那一格的墨点跟着多。
        assert!(ink(&win2, 62, 18, 62 + 7 * 8, 34) > ink(&win, 62, 18, 62 + 7 * 8, 34));
    }

    /// 没有存档（`SAVE_STATUS_EMPTY`）：`Task_SetWin0BldRegsAndCheckSaveFile`
    /// 把任务直接接到 `Task_ExecuteMainMenuSelection`（:264-269, 306-323），
    /// `MAIN_MENU_NEWGAME` **一帧菜单都不显示**就开新游戏 —— 窗口里一个字都
    /// 没印。
    #[test]
    fn an_empty_save_skips_the_menu() {
        let mut m = menu(SaveFileStatus::Empty);
        let mut exit = None;
        for _ in 0..20 {
            if let Some(e) = m.tick(&InputState::new()) {
                exit = Some(e);
                break;
            }
        }
        assert_eq!(m.menu_type, MAIN_MENU_NEWGAME, "SAVE_STATUS_EMPTY -> NEWGAME");
        assert!(matches!(exit, Some(MenuExit::NewGame)), "StartNewGameScene");
        // 文字一个都没印：CONTINUE / NEW GAME 那两行格子都是底色。
        for win in 0..5 {
            let n = ink(&m.windows[win], 0, 0, 192, 120);
            assert_eq!(n, 0, "window {win} stays blank");
        }
    }

    /// `HandleMenuInput`（:568-597）+ `Task_ExecuteMainMenuSelection`（:418-491）：
    /// A 选中的是光标那一格；B 是 `Task_ReturnToTileScreen`（回标题启动）。
    #[test]
    fn a_confirms_the_row_under_the_cursor_and_b_goes_back() {
        // CONTINUE：A 把存档交出去（`TryStartQuestLogPlayback` 那一支）。
        let mut s = save();
        s.map = "ViridianCity".to_string();
        let mut m = menu(SaveFileStatus::Ok(Box::new(s)));
        run_to_input(&mut m, 40);
        let mut input = InputState::new();
        input.press(GbButton::A);
        m.tick(&input);
        let mut exit = None;
        for _ in 0..60 {
            if let Some(e) = m.tick(&InputState::new()) {
                exit = Some(e);
                break;
            }
        }
        match exit {
            Some(MenuExit::Continue(state)) => assert_eq!(state.map, "ViridianCity"),
            _ => panic!("A on CONTINUE hands the save over"),
        }
        // 光标在 NEW GAME 那一格时，A 是开新游戏。
        let mut m = menu(SaveFileStatus::Ok(Box::new(save())));
        run_to_input(&mut m, 40);
        let mut input = InputState::new();
        input.press(GbButton::Down);
        m.tick(&input);
        m.tick(&InputState::new());
        let mut input = InputState::new();
        input.press(GbButton::A);
        m.tick(&input);
        let mut exit = None;
        for _ in 0..60 {
            if let Some(e) = m.tick(&InputState::new()) {
                exit = Some(e);
                break;
            }
        }
        assert!(matches!(exit, Some(MenuExit::NewGame)), "NEW GAME");
        // B：回标题屏。
        let mut m = menu(SaveFileStatus::Ok(Box::new(save())));
        run_to_input(&mut m, 40);
        let mut input = InputState::new();
        input.press(GbButton::B);
        m.tick(&input);
        let mut exit = None;
        for _ in 0..40 {
            if let Some(e) = m.tick(&InputState::new()) {
                exit = Some(e);
                break;
            }
        }
        assert!(matches!(exit, Some(MenuExit::BackToTitle)), "CB2_InitTitleScreen");
    }

    #[test]
    fn mystery_gift_row_hands_loaded_save_to_its_own_scene_not_continue() {
        let mut original = save();
        original.flags.push("FLAG_SYS_MYSTERY_GIFT_ENABLED".into());
        original.map = "FourIsland".into();
        let mut m = menu(SaveFileStatus::Ok(Box::new(original.clone())));
        run_to_input(&mut m, 40);
        m.cursor = 2;
        let mut input = InputState::new(); input.press(GbButton::A);
        m.tick(&input);
        let mut exit = None;
        for _ in 0..60 {
            if let Some(value) = m.tick(&InputState::new()) { exit = Some(value); break; }
        }
        match exit {
            Some(MenuExit::MysteryGift(state)) => assert_eq!(*state, original),
            _ => panic!("third row must launch CB2_InitMysteryGift with the loaded save"),
        }
    }

    #[test]
    fn mystery_gift_gate_recognizes_native_ids_and_preserved_legacy_story_aliases() {
        let id=firered_data::flags::Flags::shared().num("FLAG_SYS_MYSTERY_GIFT_ENABLED").unwrap();
        for (flags,story) in [
            (vec!["FLAG_SYS_MYSTERY_GIFT_ENABLED".into()],vec![]),
            (vec![format!("0x{id:04x}")],vec![]),
            (vec![id.to_string()],vec![]),
            (vec![],vec!["FLAG_SYS_MYSTERY_GIFT_ENABLED".into()]),
            (vec![],vec!["hidden:FLAG_SYS_MYSTERY_GIFT_ENABLED".into()]),
            (vec![],vec!["sys_mystery_gift_enabled".into()]),
            (vec![],vec![format!("hidden:FLAG_0x{id:04X}")]),
        ] {
            let mut state=save();state.flags=flags;state.story_flags=story;
            let mut menu=MainMenu::new(SaveFileStatus::Ok(Box::new(state)));
            run_to_input(&mut menu,40);
            assert_eq!(menu.menu_type,MAIN_MENU_MYSTERYGIFT);
        }
        for (flags,story) in [(vec![],vec![]),(vec!["FLAG_MYSTERY_GIFT_DONE".into()],vec!["unrelated_story".into()]),(vec![format!("0x{:x}",id-1)],vec![])] {
            let mut state=save();state.flags=flags;state.story_flags=story;
            let mut menu=MainMenu::new(SaveFileStatus::Ok(Box::new(state)));
            run_to_input(&mut menu,40);
            assert_eq!(menu.menu_type,MAIN_MENU_CONTINUE);
        }
    }
}

#[cfg(test)]
mod invalid_save_notice_tests {
    use super::*;
    #[test]
    fn invalid_save_waits_for_confirmation_and_can_return_to_title() {
        for button in [GbButton::A, GbButton::B] {
            let mut menu=MainMenu::new(SaveFileStatus::Invalid);
            for _ in 0..180 { assert!(menu.tick(&InputState::new()).is_none()); }
            assert_eq!(menu.stage,Stage::SaveErrorInput);
            assert!(menu.save.is_none() && menu.save_broken);
            let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
            menu.draw(&mut fb);
            assert!(fb.data.chunks_exact(4).any(|pixel|pixel[..3]!=fb.data[..3]),"notice must be visible");
            if let Ok(out)=std::env::var("STUDIO_SAVE_NOTICE_OUTPUT") {
                fb.save_png(&std::path::PathBuf::from(out).join("invalid-save.png")).unwrap();
            }
            let mut input=InputState::new();input.press(button);assert!(menu.tick(&input).is_none());
            let mut exit=None;
            for _ in 0..100 { exit=menu.tick(&InputState::new());if exit.is_some(){break;} }
            match button {
                GbButton::A=>assert!(matches!(exit,Some(MenuExit::NewGame))),
                GbButton::B=>assert!(matches!(exit,Some(MenuExit::BackToTitle))),
                _=>unreachable!(),
            }
            assert!(menu.save.is_none() && menu.save_broken);
        }
    }
}
