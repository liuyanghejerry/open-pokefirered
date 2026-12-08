use super::*;

/// `Task_NewGameScene`（src/oak_speech.c:708-795）：`StartNewGameScene`（:686-692）
/// 之后那台 `gMain.state` 状态机 —— 主菜单交棒到 Controls Guide 之间的 11 格，
/// **每帧一格**（第 6 格等背景图的 LZ 解压，多停几帧）。
///
/// 这一段的画面在真机上几乎全是"空的"：case 0 把 VRAM 清干净、case 4 起
/// `gPaletteFade.bufferTransferDisabled = TRUE`、VBlank 回调也在 case 0 卸掉了，
/// 所以直到 case 10 的 `SetVBlankCallback(VBlankCB_NewGameScene)`（第一次
/// `TransferPlttBuffer`）之前，屏幕上只有底色：`PLTT[0]`。
///
/// 那个底色是**上一屏留下的**：`StartNewGameScene` 把 `gPlttBufferUnfaded[0]` /
/// `Faded[0]` 写成黑，但缓冲要等下一次搬运才落到 PAL RAM —— 主菜单那条路
/// （有存档）的 VBlank 回调早就装上了，所以底色变成黑；无存档那条路菜单自己
/// 都没装回调（`Task_WaitDma3AndFadeIn` 没跑到），PAL RAM 里还是 CRY 那一拍
/// 留下的**陈旧白**（0x7FFF）。主菜单的 `BLDY = 7` 也还挂着（case 2 才清），
/// 所以无存档那条路先看到的是白被压暗的 (144,143,143)，case 2 之后才是白。
///
/// case 7 的 `BlendPalettes(PALETTES_ALL, 16, RGB_BLACK)` 把**缓冲**压黑，
/// 但那一帧仍然没有搬运 —— 所以画面从白变黑是在 case 10 之后一帧，不是 case 7。
pub(crate) struct NewGameScene {
    /// `gMain.state`。
    pub(crate) state: u32,
    /// case 6 等 `FreeTempTileDataBuffersIfPossible` 的那几帧：`bg_tiles.4bpp.lz`
    /// 的解压。量出来的（见 docs/regression-m852）。
    pub(super) copy_hold: u32,
    /// PAL RAM 里 `PLTT[0]` 的那份底色（5bit）：起步是上一屏留下的（`NewGameScene::new`
    /// 的入参），case 7 之后缓冲里是黑。
    pub(super) backdrop_buffered: u16,
    /// 已经搬进 PAL RAM、画在屏幕上的那份。
    pub(super) backdrop_shown: u16,
    /// case 10 的 `SetVBlankCallback(VBlankCB_NewGameScene)`：缓冲下一次
    /// `TransferPlttBuffer`（下一帧的 VBlank）就落到 PAL RAM。
    pub(super) transfer_pending: bool,
    /// `BLDCNT`/`BLDY` 里那层压暗的**缓冲**值（上一屏留下的，case 2 清掉）。
    pub(super) darken_buffered: bool,
    /// 画出来的那份 —— ROM 的寄存器写在这一帧、下一帧才画出来。
    pub(super) darken_shown: bool,
    /// case 10 办完（`gTasks[taskId].func = Task_ControlsGuide_HandleInput`）——
    /// 屏幕从下一帧起归 Controls Guide。
    pub(crate) handed_over: bool,
}

/// case 6 的那几帧：`DecompressAndCopyTileDataToVram(1, sControlsGuide_PikachuIntro_
/// Background_Tiles, …)`（case 5 起）解压完之前 `FreeTempTileDataBuffersIfPossible`
/// 一直返回真。量法：ROM 的 case 2 写在 1894 那一帧（1895 起是白）、case 10 的
/// 第一次搬运在 1907（1908 起是黑），中间 3..10 共 8 格占 13 帧 —— 多出来的 5 帧
/// 全在 case 6 上（docs/regression-m852）。
pub(super) const NEW_GAME_TILE_COPY_FRAMES: u32 = 5;

/// Controls Guide 那一屏的起步偏移：ROM 在 case 7 就 `ControlsGuide_LoadPage1()`
/// 并把光标精灵造出来（src/oak_speech.c:773-779），也就是文字光标/闪动的时钟比
/// case 10 的交棒早 **3 帧**（case 7、8、9）。port 的 `IntroScene` 是在交棒那一
/// 帧才建的，所以把这三帧补进它的 `guide_frames`。
pub(super) const NEW_GAME_GUIDE_HEAD_START: u32 = 3;

/// 那颗 Ⓐ 光标自己的钟：交棒那一帧的读数（[`IntroScene::cursor_frames`]）。
///
/// 真机的精灵是 case 7 建的（比交棒早 3 帧，`NEW_GAME_GUIDE_HEAD_START`），但
/// **画上屏**又是那之后一帧 —— 从开机那一路读下来（`probes/cursor_clock.py`：
/// 精灵在 label 1904 出现、`y2` 在 label 1923 抬到 1，端口的交棒帧是 1908、
/// 白屏帧与真机同一格）定出这台钟在交棒那一帧读 **2**，比 `guide_frames` 少一格。
pub(super) const NEW_GAME_CURSOR_HEAD_START: u32 = 2;

/// 画的时候再扣掉的一格（见 [`NEW_GAME_CURSOR_HEAD_START`]）：真机那颗 OAM 是
/// **回调之后一帧**才画上屏的，端口在同一帧里画 —— 两处合起来，`y2` 那条
/// 0,1,2,1,0… 与真机逐帧同拍（M904 的三条门控都是逐帧 0 px 定的）。
pub(super) const TEXT_CURSOR_PORT_LEAD: u32 = 1;

impl NewGameScene {
    /// `StartNewGameScene`（:686-692）的那两行 `gPlttBufferUnfaded[0]` /
    /// `gPlttBufferFaded[0] = RGB_BLACK` 之后，主菜单留下的东西。`backdrop` 是
    /// PAL RAM 里 `PLTT[0]` 的**当前值**（无存档那条路是陈旧的白，带存档那条路
    /// 是搬运过的黑 —— 主菜单知道自己是哪一种）。
    pub(crate) fn new(backdrop: u16) -> Self {
        Self {
            state: 0,
            copy_hold: 0,
            backdrop_buffered: backdrop,
            backdrop_shown: backdrop,
            transfer_pending: false,
            // 主菜单的 `Task_SetWin0BldRegsAndCheckSaveFile` 写的 `BLDY = 7`
            // 还在（case 2 才 `SetGpuReg(REG_OFFSET_BLDCNT, 0)`）。
            darken_buffered: true,
            darken_shown: true,
            handed_over: false,
        }
    }

    /// 一帧。`sfx` 只用来起 case 10 的 `MUS_NEW_GAME_INSTRUCT`。
    pub(crate) fn tick(&mut self, sfx: &mut crate::sfx::SfxBus) {
        // 寄存器/调色板的写在 ROM 里是这一帧落下、下一帧才画出来：先把上一帧的
        // 账结掉（和 `title.rs` 的 `Visible`、`main_menu.rs` 的 `shown` 同一套）。
        self.darken_shown = self.darken_buffered;
        if self.transfer_pending {
            self.transfer_pending = false;
            self.backdrop_shown = self.backdrop_buffered;
        }
        match self.state {
            0 => {
                // `SetVBlankCallback(NULL)` / `SetHBlankCallback(NULL)`、清
                // VRAM/OAM/`PLTT + 2`、`ResetPaletteFade`、`ScanlineEffect_Stop`、
                // `ResetSpriteData`、`FreeAllSpritePalettes`、
                // `ResetTempTileDataBuffers`、`SetHelpContext(HELPCONTEXT_NEW_GAME)`
                // —— port 的屏幕是一帧一画的，"清空"在这里就等于"底色还是
                // 上一层留下的那份"，没有别的东西要清。
                // 注意 `PLTT + 2` 起被清掉：`PLTT[0]` 是唯一留下的那一项。
            }
            1 => {
                // `AllocZeroed(sOakSpeechResources)` + `CreateMonSpritesGfxManager(1, 1)`
                // —— port 的等价物是 `IntroScene` 自己的字段，等交棒那一帧建。
            }
            2 => {
                // WIN0H/WIN0V/WIN1H/WIN1V/WININ/WINOUT/BLDCNT/BLDALPHA/BLDY 全 0。
                // 只有 `BLDCNT`/`BLDY` 在画面上有账：菜单那层压暗到这一帧为止
                // （写在这一帧、下一帧才画出来）。
                self.darken_buffered = false;
            }
            3 => {
                // `ResetBgsAndClearDma3BusyFlags(0)` + `InitBgsFromTemplates(1,
                // sBgTemplates, 3)`（BG0 charBase2/mapBase31/prio0、BG1
                // charBase0/mapBase30/prio2、BG2 charBase0/mapBase28/
                // screenSize 1/paletteMode 1/prio1，:141-167）+ 两块 tilemap
                // buffer + `ChangeBgX/Y(…, BG_COORD_SET)` + `gSpriteCoordOffset* = 0`
                // —— port 的 Controls Guide 是烤好的整屏图，没有这一层。
            }
            4 => {
                // `gPaletteFade.bufferTransferDisabled = TRUE` +
                // `InitStandardTextBoxWindows` / `InitTextBoxGfxAndPrinters` +
                // `Menu_LoadStdPalAt(BG_PLTT_ID(13))` +
                // `LoadPalette(sOakSpeech_Background_Pals, BG_PLTT_ID(0))` +
                // `LoadPalette(GetTextWindowPalette(2) + 15, BG_PLTT_ID(0))`：
                // **缓冲**改了，但 `bufferTransferDisabled` 挡着不搬 —— 画面上
                // 什么都没变。
            }
            5 => {
                // `sOakSpeechResources->textSpeed = GetTextSpeedSetting()` +
                // `gTextFlags.canABSpeedUpPrint = TRUE` +
                // `DecompressAndCopyTileDataToVram(1, sControlsGuide_PikachuIntro_
                // Background_Tiles, 0, 0, 0)`：背景图的解压从这里开始，case 6
                // 等它。
            }
            6 => {
                // `if (FreeTempTileDataBuffersIfPossible()) return;` —— 解压没完
                // 就一直退回，`gMain.state` 不动。
                if self.copy_hold < NEW_GAME_TILE_COPY_FRAMES {
                    self.copy_hold += 1;
                    return;
                }
                // `ClearDialogWindowAndFrame(WIN_INTRO_TEXTBOX, TRUE)` +
                // `FillBgTilemapBufferRect_Palette0(1, 0, 0, 0, 32, 32)` +
                // `CopyBgTilemapBufferToVram(1)`：BG1 的 tilemap 清成 0。
            }
            7 => {
                // `CreateTopBarWindowLoadPalette(0, 30, 0, 13, 0x1C4)`、BG1 的三条
                // 横带（0xD00F 0,0,30,2 / 0xD002 0,2,30,1 / 0xD00E 0,19,30,1）、
                // `ControlsGuide_LoadPage1()`、`bufferTransferDisabled = FALSE`、
                // `CreateTextCursorSprite(0, 230, 149, 0, 0)`、
                // `BlendPalettes(PALETTES_ALL, 16, RGB_BLACK)`。
                //
                // 整屏压黑的是**缓冲**；VBlank 回调要到 case 10 才装回来，所以
                // 这一帧画面上还是白的。
                self.backdrop_buffered = RGB_BLACK;
            }
            8 | 9 => {
                // 原作的 switch 里没有这两格 —— 什么都不做，只 `gMain.state++`。
            }
            10 => {
                // `BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, RGB_BLACK)`（从黑
                // 淡入，交给 Controls Guide 的 `guide_entry`）、
                // `SetGpuReg(DISPCNT, …)`、`ShowBg(0)` / `ShowBg(1)`、
                // `SetVBlankCallback(VBlankCB_NewGameScene)`、
                // `PlayBGM(MUS_NEW_GAME_INSTRUCT)`（= 323，include/constants/songs.h:331）、
                // `gTasks[taskId].func = Task_ControlsGuide_HandleInput`、
                // `gMain.state = 0`，然后 `return`（**不再 ++**）。
                self.transfer_pending = true; // 下一帧的 VBlank 第一次 TransferPlttBuffer
                sfx.bgm(firered_data::sfx::MUS_NEW_GAME_INSTRUCT);
                self.handed_over = true;
                self.state = 0;
                return;
            }
            _ => {}
        }
        self.state += 1;
    }

    /// 这一帧的屏幕：只有底色（VRAM 空着、`PLTT[0]` 是唯一画得出来的东西），
    /// 再叠主菜单留下的那层压暗。整整一屏一个颜色。
    pub(crate) fn draw(&self, fb: &mut FrameBuffer) {
        let colour = expand_5bit(self.backdrop_shown);
        fb.clear(if self.darken_shown { darken(colour, 7) } else { colour });
    }
}

/// New-game cut-scene (decomp `oak_speech.c` scene chain): the controls
/// guide, the Pikachu intro pages, Oak's speech, and both naming screens
/// run on a dedicated screen (their own background art in the original).
/// When it finishes, the game enters the world in the player's bedroom.
///
/// The naming screens reuse [`NameEntry`] as a nested overlay.
/// CB2_NewGame's black map-load interval, then FadeInFromBlack.
#[derive(Debug)]
pub(super) struct NewGameArrival {
    pub(super) load_wait: u8,
    pub(super) fade: Option<crate::fade::PaletteFade>,
}
impl NewGameArrival {
    pub(super) fn new() -> Self { Self { load_wait: 11, fade: None } }
    pub(super) fn tick(&mut self) -> bool {
        if self.load_wait > 0 { self.load_wait -= 1; return false; }
        if let Some(fade) = self.fade.as_mut() {
            if !fade.active() { return true; }
            fade.tick();
        } else {
            let mut fade = crate::fade::PaletteFade::begin(0, 16, 0, crate::fade::FadeColor::Black, false);
            fade.tick(); self.fade = Some(fade);
        }
        false
    }
    pub(super) fn coefficients(&self) -> (u8, u8) {
        self.fade.as_ref().map(|f| (f.bg_coeff(), f.obj_coeff())).unwrap_or((16, 16))
    }
}

/// Oak's three parallel exit tasks (oak_speech.c:1616-1787).
#[derive(Debug)]
pub(super) struct OakFinale {
    pub(super) frame: u32,
    pub(super) backdrop: crate::fade::PaletteFade,
    pub(super) window: Option<crate::fade::PaletteFade>,
    pub(super) portrait_black: Option<crate::fade::PaletteFade>,
    pub(super) white_wait: u8,
    pub(super) white_secondary: u8,
    pub(super) white_next: u8,
    pub(super) white_shown: u8,
    pub(super) black_wait: u8,
    pub(super) done_wait: u8,
}

impl OakFinale {
    pub(super) fn new() -> Self {
        let mut backdrop = crate::fade::PaletteFade::begin(4, 0, 16, crate::fade::FadeColor::Black, false);
        backdrop.tick();
        Self { frame: 0, backdrop, window: None, portrait_black: None,
            white_wait: 8, white_secondary: 8, white_next: 0, white_shown: 0,
            black_wait: 36, done_wait: 0 }
    }

    pub(super) fn tick(&mut self, sfx: &mut crate::sfx::SfxBus) -> bool {
        self.frame += 1;
        if self.frame == 40 { sfx.play(firered_data::sfx::SE_WARP_IN); }
        // FadeWhite's underflowing timer is 0, -1, ...; its <=0
        // branch therefore decrements the secondary delay on every blend.
        if self.white_next <= 14 {
            if self.white_wait > 0 { self.white_wait -= 1; }
            else {
                self.white_secondary = self.white_secondary.saturating_sub(1);
                self.white_shown = self.white_next;
                self.white_next += 1;
                self.white_wait = self.white_secondary;
                if self.white_next > 14 { self.white_shown = 16; }
            }
        }
        if self.backdrop.active() { self.backdrop.tick(); }
        else if self.window.is_none() {
            let mut fade = crate::fade::PaletteFade::begin(0, 0, 16, crate::fade::FadeColor::Black, false);
            fade.tick(); self.window = Some(fade);
        } else if let Some(fade) = self.window.as_mut() { fade.tick(); }
        // Scale reaches 96 on the fifth 20-frame step. The next task
        // decrements its 36-frame timer, then starts a palette-4/5 fade.
        if self.frame > 100 {
            if let Some(fade) = self.portrait_black.as_mut() {
                if fade.active() { fade.tick(); }
                else { self.done_wait += 1; if self.done_wait >= 2 { return true; } }
            } else if self.black_wait > 0 { self.black_wait -= 1; }
            else {
                let mut fade = crate::fade::PaletteFade::begin(2, 0, 16, crate::fade::FadeColor::Black, false);
                fade.tick(); self.portrait_black = Some(fade);
            }
        }
        false
    }

    /// Inverse Q8.8 affine matrices from oldScale-8 and newScale-16.
    pub(super) fn affine(&self) -> (i32, i32) {
        let step = (self.frame / 20).min(5) as i32;
        if step == 0 { (256, 256) }
        else { (65536 / (256 - (step - 1) * 32 - 8), 65536 / (256 - step * 32 - 16)) }
    }

    pub(super) fn draw_portrait(&self, fb: &mut FrameBuffer, data: &[u8]) {
        let (mx, my) = self.affine();
        if mx <= 0 || my <= 0 {
            return;
        }
        let black = self.portrait_black.as_ref().map(|f| f.bg_coeff()).unwrap_or(0);
        let white = self.white_shown;
        let lut: [u8; 32] = std::array::from_fn(|v5| {
            let mut c = Rgba::new(((v5 << 3) | (v5 >> 2)) as u8, 0, 0, 255);
            c = crate::fade::blend_rgb(c, crate::fade::FadeColor::White, white);
            c = crate::fade::blend_rgb(c, crate::fade::FadeColor::Black, black);
            c.r
        });
        // `sx = ((x - 120) * mx >> 8) + 32` is in `0..64` iff `-32*256 <= (x-120)*mx < 32*256`:
        let rx = (32 * 256 + mx - 1) / mx + 1;
        let ry = (68 * 256 + my - 1) / my + 1;
        let x0 = (120 - rx).max(0);
        let x1 = (120 + rx).min(SCREEN_W as i32);
        let y0 = (84 - ry).max(0);
        let y1 = (84 + ry).min(SCREEN_H as i32);
        let fb_w = fb.width as usize;
        #[cfg_attr(
            all(target_os = "none", target_arch = "arm"),
            instruction_set(arm::a32)
        )]
        #[inline(never)]
        unsafe fn draw_finale_portrait_iwram(
            fb_u32: *mut u32,
            fb_w: usize,
            src_u32: *const u32,
            lut: *const u8,
            x0: i32,
            x1: i32,
            y0: i32,
            y1: i32,
            mx: i32,
            my: i32,
        ) {
            let mut y = y0;
            while y < y1 {
                let sy = (((y - 84) * my) >> 8) + 84 - 16;
                if (sy as u32) < 96 {
                    let src_row = unsafe { src_u32.add((sy as usize) * 64) };
                    let dst_row = unsafe { fb_u32.add((y as usize) * fb_w) };
                    let mut sx_acc = (x0 - 120) * mx + (32 << 8);
                    let mut x = x0;
                    while x < x1 {
                        let sx = sx_acc >> 8;
                        sx_acc += mx;
                        if (sx as u32) < 64 {
                            let spx = unsafe { *src_row.add(sx as usize) };
                            if (spx >> 24) != 0 {
                                let r = unsafe { *lut.add(((spx & 0xFF) >> 3) as usize) };
                                let g = unsafe { *lut.add((((spx >> 8) & 0xFF) >> 3) as usize) };
                                let b = unsafe { *lut.add((((spx >> 16) & 0xFF) >> 3) as usize) };
                                unsafe {
                                    *dst_row.add(x as usize) =
                                        u32::from_le_bytes([r, g, b, (spx >> 24) as u8]);
                                }
                            }
                        }
                        x += 1;
                    }
                }
                y += 1;
            }
        }

        let fast_fb = (fb.data.as_ptr() as usize & 3) == 0
            && (data.as_ptr() as usize & 3) == 0
            && data.len() >= 64 * 96 * 4
            && fb.data.len() >= SCREEN_H as usize * fb_w * 4;
        if fast_fb {
            unsafe {
                draw_finale_portrait_iwram(
                    fb.data.as_mut_ptr() as *mut u32,
                    fb_w,
                    data.as_ptr() as *const u32,
                    lut.as_ptr(),
                    x0,
                    x1,
                    y0,
                    y1,
                    mx,
                    my,
                );
            }
            return;
        }
        for y in y0..y1 {
            let sy = (((y - 84) * my) >> 8) + 84 - 16;
            if !(0..96).contains(&sy) {
                continue;
            }
            let src_row = sy as usize * 64;
            let mut sx_acc = (x0 - 120) * mx + (32 << 8);
            for x in x0..x1 {
                let sx = sx_acc >> 8;
                sx_acc += mx;
                if !(0..64).contains(&sx) {
                    continue;
                }
                let i = (src_row + sx as usize) * 4;
                if data[i + 3] == 0 {
                    continue;
                }
                fb.set_pixel(
                    x as u32,
                    y as u32,
                    Rgba::new(
                        lut[(data[i] >> 3) as usize],
                        lut[(data[i + 1] >> 3) as usize],
                        lut[(data[i + 2] >> 3) as usize],
                        data[i + 3],
                    ),
                );
            }
        }
    }
}

/// Oak's normal palette fade, naming-screen loader callbacks, and the
/// naming task's own fade. Input remains disabled through its finishing tail.
pub(super) enum IntroNamingTransition {
    Pending { rival: bool, left: u8 },
    Out { rival: bool, fade: crate::fade::PaletteFade },
    Load { left: u8 },
    In { fade: crate::fade::PaletteFade },
    ReturnPending { left: u8 },
    ReturnOut { fade: crate::fade::PaletteFade },
    ReturnLoad { left: u8 },
    ReturnIn { fade: crate::fade::PaletteFade },
}

pub(super) enum IntroTimerEvent { StartPlayerNaming, EndPlayerNaming }

pub(crate) struct IntroScene {
    /// Which text page is showing, indexing PAGES below in play order.
    pub(super) page: usize,
    /// Characters revealed by the typewriter on the current page.
    pub(super) revealed: usize,
    /// Frames since the last revealed character (text-speed accumulator).
    pub(super) type_acc: u32,
    /// Frames the printer still owes the `\n` it just crossed — the shared
    /// [`line_break_frames`] beat (`CHAR_NEWLINE` re-arms `RenderText`'s
    /// counter and `RenderFont`'s re-entry spends a turn of it, src/text.c:
    /// 663-666). The intro's printer is the same `RenderText` as the field
    /// box's and the break costs the same `per - 1` frames; the port charged
    /// nothing here until M900, which put every glyph after the break three
    /// frames early (docs/regression-m900).
    pub(super) break_wait: u32,
    /// Open naming screen (player name first, rival second), if any.
    pub(super) name_entry: Option<NameEntry>,
    pub(super) naming_transition: Option<IntroNamingTransition>,
    pub(super) timer_event: Option<IntroTimerEvent>,
    pub(super) player_rival_transition: Option<u32>,
    pub(super) rival_player_transition: Option<u32>,
    pub(super) name_confirm_wait: u8,
    pub(super) name_confirm_finish: Option<u32>,
    pub(super) name_confirm_open: bool,
    pub(super) printer_sped_up: bool,
    pub(super) sendoff_eos: Option<u32>,
    pub(super) sendoff_wait: u8,
    pub(super) finale: Option<OakFinale>,
    /// FadeOutOak → SlowFadeIn → AskPlayerGender. BG alpha reaches
    /// VRAM one frame before the platform's OBJ visibility changes.
    pub(super) gender_transition: Option<u32>,
    pub(super) player_intro_transition: Option<u32>,
    pub(super) gender_menu_open: bool,
    pub(super) gender_eos: Option<u32>,
    pub(super) name_confirm_cursor: usize,
    pub(super) rival_choices: Option<usize>,
    pub(super) rival_repeat_question: bool,
    pub(super) rival_shift: u8,
    /// Frames the printer has been parked at a `\p` — the waiting cursor's
    /// own phase clock (a step every `CURSOR_DELAY` = 8 frames).
    pub(super) arrow_frames: u32,
    /// Reading CHAR_PROMPT_CLEAR owes the last glyph's delay, then the
    /// CLEAR state's first callback draws the arrow.
    pub(super) arrow_delay: u32,
    /// Frames since the Pikachu section's page 1 loaded — the ROM's sprites
    /// are created there and `AnimateSprites` steps them from that frame.
    pub(super) pika_frames: u32,
    /// Which sub-page (`\p` paragraph) of the current screen the printer is on:
    /// the ROM's printer parks at every `\p` and one A press moves it on
    /// (`TextPrinterWaitWithDownArrow`), so a long message is read one
    /// paragraph at a time. `revealed` counts characters *within* this
    /// sub-page.
    pub(super) sub: usize,
    /// The answer to the gender question (`Task_OakSpeech_HandleGenderInput`
    /// writes `gSaveBlock2Ptr->playerGender`): false = BOY, the ROM's default.
    /// It also picks the portrait the rest of the speech shows, so it lives
    /// here until the scene hands it back to the game.
    pub(super) player_female: bool,
    /// The guide's page turn in flight, if any.
    pub(super) guide_flip: Option<GuideFlip>,
    /// 操作说明那一屏自己的闪动钟：从 case 7 起一帧一格 —— 皮卡丘那三页的页号
    /// 链与顶条的闪动都读它。**文字光标不读它**，见 [`Self::cursor_frames`]。
    pub(super) guide_frames: u32,
    /// The Ⓐ text cursor's **own** clock (`SpriteCB_TextCursor`, src/text.c:1282):
    /// 0 on the frame the port's model creates the sprite, one tick a frame —
    /// a separate clock from `guide_frames`/`pika_frames`, which tick the
    /// Pikachu section's three `SpriteAnim`s (M604/M900). Its value at the
    /// hand-over is `NEW_GAME_CURSOR_HEAD_START` (the ROM creates the sprite in
    /// case 7), and at the Pikachu page-1 load it restarts from 0 (that is where
    /// `CreateTextCursorSprite` runs again, src/oak_speech.c:968).
    ///
    /// 它与那些钟的**唯一**差别是翻页那一段：真机在 `Task_ControlsGuide_
    /// LoadPage` 那一趟里主循环停了 9 帧（`cursor_clock.py` 拿
    /// `gMain.keyRepeatCounter` 量到的：每帧一格，那 9 帧一步不走），于是那颗
    /// 光标的 9 帧钟整整欠一格 —— 这就是 M903 在 `intro_guide_turn` 里量到的
    /// 「一个值保持 18 帧」，也是 M902 在 `intro_guide_handoff` 里量到的那 11
    /// 帧（皮卡丘页载入前那一停）的同一条机制。端口把前者照抄：[`GuideFlip`]
    /// 的 `[BAR, LOAD]` 那 9 帧里这台钟不走（后端那条淡回也是从那 9 帧的末尾
    /// 才起步的，两处是同一笔）。
    pub(super) cursor_frames: u32,
    /// Controls Guide 那一屏的入场淡入：`Task_NewGameScene` 的 case 10
    /// （`BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, RGB_BLACK)`，
    /// src/oak_speech.c:783）从系数 16（整屏黑）走回 0。步长 2、每两帧一步
    /// （delay 0），量出来的落点见 docs/regression-m852。
    pub(super) guide_entry: u8,
    /// 同上，但**画出来的**那一份 —— ROM 的调色板写在下一帧的 VBlank 才搬进
    /// PAL RAM，所以屏幕上看到的系数慢一帧。
    pub(super) guide_entry_shown: u8,
    /// 入场淡入的两帧一步的计数器。
    pub(super) guide_entry_acc: u8,
    /// The Pikachu section's entry fade: the screen comes up from black over
    /// 32 frames (`BeginNormalPaletteFade(PALETTES_ALL, 2, 16, 0, 0)`,
    /// src/oak_speech.c:972). Measured one frame at a time off the ROM: the
    /// black coefficient drops 2 every 4 frames (16 → 0). It is a *palette*
    /// fade, so it runs to completion whatever the page task is doing — a flip
    /// does not stall it, and neither does the section ending.
    pub(super) pika_fade: u8,
    /// The fade's own four-frame step counter.
    pub(super) pika_fade_acc: u8,
    /// The page flip in flight, if any (`Task_PikachuIntro_HandleInput`'s
    /// BLDCNT/BLDALPHA states, src/oak_speech.c:1014-1049): the press starts
    /// BG0 (the text) fading out over the page's own art, the window and the
    /// bar are redrawn once it is invisible, and the new page fades back in
    /// while its typewriter runs. Measured off the ROM: 8 frames out, a
    /// 10-frame hold, then 8 frames back in — 26 frames from the press to the
    /// settled page, with input ignored throughout.
    pub(super) flip: Option<Flip>,
    /// The Pikachu page's three OBJ pieces' animation state
    /// (`CreatePikachuOrPlatformSprites`, src/oak_speech.c:1904): one
    /// `SpriteAnim` per sprite, ticked once a frame from the page-1 load.
    pub(super) pika_body: SpriteAnim,
    pub(super) pika_ears: SpriteAnim,
    pub(super) pika_eyes: SpriteAnim,
    /// 精灵那一半的调色板：`UpdateNormalPaletteFade` 一帧只混一半 —— 偶数趟走
    /// BG、奇数趟走 OBJ，`y` 在 OBJ 那一趟之后才步进（`gPaletteFade.objPaletteToggle`，
    /// src/palette.c:393-440）—— 所以每一格淡入淡出，**精灵的调色板比背景慢一帧**。
    /// 端口把 fade 当整屏后期处理（`draw` 里那两遍），这两位存的就是"上一帧背景用的
    /// 系数"：画那颗 OBJ 光标时用它。量出来的差：不补的话每两步里有一帧整支箭偏
    /// 一格（40 px），docs/regression-m853。
    pub(super) pika_fade_prev: u8,
    pub(super) guide_entry_prev: u8,
    /// 皮卡丘第 3 页按下 A 之后那条离场链（[`PikaExit`]），到 Oak 演讲第一条
    /// 消息的盒子落地为止。这一段**不看输入**（原作的 `Task_PikachuIntro_*` /
    /// `Task_OakSpeech_*` 都不读 `JOY_NEW`）。
    pub(super) exit: Option<PikaExit>,
    /// 操作说明第 3 页按下 A 之后那条过场链（[`GuideExit`]），到皮卡丘第 1 页
    /// 的淡入走完为止。这一段**不看输入**（原作的 `Task_ControlsGuide_*` 与
    /// `Task_PikachuIntro_LoadPage1` 都不读 `JOY_NEW`）。
    pub(super) guide_exit: Option<GuideExit>,
    /// Oak 演讲第一条消息的盒子上了没有：页面 6 上那条路（盒子与打字机）要等
    /// 过场链打印（`OakSpeechPrintMessage`）才画。别的路（性别问题之后那些页）
    /// 一直是 `true`。
    pub(super) oak_box: bool,
    /// A `\p` turn the player has asked for, waiting out the ROM's own chain
    /// (the field box's `Dialogue::turn_pending`, M897): the press releases
    /// the printer's wait, but the parked page's pixels stay up — the
    /// `RENDER_STATE_CLEAR` fill has no copy of its own — until the glyph that
    /// lifts the cleared window into VRAM, which is the new paragraph's first
    /// (`per + 1` frames after the press, src/text.c:863-871,
    /// docs/regression-m908).
    pub(super) turn_pending: bool,
    /// The frames that turn has counted.
    pub(super) turn_wait: u32,
    /// 「This world…」那条链（[`Nidoran`]）：NidoranF 从球里现身那一段。
    /// `None` = 还没到（页面 7 的打印机还在打字/停等）。
    pub(super) nidoran: Option<Nidoran>,
    /// 页面 7 那台打印机停下来之后还欠的帧数（`$` 那个读：`RenderText` 的计数器
    /// 最后一个字之后还要 `per` 帧才轮到它，M910 §1）——到 0 之后下一帧就是
    /// [`Nidoran`] 的第 0 帧。`None` = 那台打印机还没印完。
    pub(super) printer_finish: Option<u32>,
    /// 页面 8/9 那台打印机停下来的那一帧（链自己的帧号）—— 原作的
    /// `!IsTextPrinterActive`；那几条 `Task_*` 都在它的下一帧动手。
    pub(super) nidoran_stopped: Option<u32>,
    /// `Task_OakSpeech_IsInhabitedFarAndWide` 那道门（`tTimer >= 96` 且
    /// `IsCryFinished()`）开着的那一帧（链自己的帧号）。
    pub(super) nidoran_gate: Option<u32>,
    /// Per-page cached `(page, player_name, rival_name, rival_repeat_question, formatted_text, parsed_pages)`
    /// eliminating `20+` `String` clones and `2..3 × Dialogue::new` parses every frame!
    pub(super) cached_dialogue:
        std::cell::RefCell<Option<(usize, String, String, bool, String, Vec<Page>)>>,
}

/// Page texts in play order — the reference's `gControlsGuide_Text_*`,
/// `gPikachuIntro_Text_Page*`, and `gOakSpeech_Text_*` (controls-guide and
/// Pikachu pages use the reference's own line breaks; the Oak speech joins
/// its segments in sequence). `…` renders as "..." (latin font).
pub(super) const INTRO_PAGES: [&str; 15] = [
    // Controls guide (3 pages) — the ROM's own strings
    // (`gControlsGuide_Text_*`, data/text/new_game_intro.inc:127-160): page 1
    // is one window, pages 2 and 3 three windows each
    // (`sControlsGuide_Pages2And3_Strings`, src/oak_speech.c:576). The renderer
    // places them; the joined text here only feeds the page machinery.
    "The various buttons will be explained in\\nthe order of their importance.",
    "Moves the main character.\\nAlso used to choose various data\\nheadings.\\nUsed to confirm a choice, check\\nthings, chat, and scroll text.\\nUsed to exit, cancel a choice,\\nand cancel a mode.",
    "Press this button to open the\\nMENU.\\nUsed to shift items and to use\\na registered item.\\nIf you need help playing the\\ngame, or on how to do things,\\npress the L or R Button.",
    // Pikachu intro (3 pages) — the ROM's own strings
    // (`gPikachuIntro_Text_Page1..3`, data/text/new_game_intro.inc:161-190).
    // Each is *one* screen: the blank line is a `\n\n`, not a `\p` — the ROM's
    // tall box (28x15) holds all four-plus-four lines at once.
    "In the world which you are about to\\nenter, you will embark on a grand\\nadventure with you as the hero.\\n\\nSpeak to people and check things\\nwherever you go, be it towns, roads,\\nor caves. Gather information and\\nhints from every source.",
    "New paths will open to you by helping\\npeople in need, overcoming challenges,\\nand solving mysteries.\\n\\nAt times, you will be challenged by\\nothers and attacked by wild creatures.\\nBe brave and keep pushing on.",
    "Through your adventure, we hope\\nthat you will interact with all sorts\\nof people and achieve personal growth.\\nThat is our biggest objective.\\n\\nPress the A Button, and let your\\nadventure begin!",
    // Oak speech — the ROM's own strings (`data/text/new_game_intro.inc`,
    // `gOakSpeech_Text_*`), `\p` terminators and `…` included: the trailing
    // `\p` is what parks the printer on a page break, and so what puts the
    // waiting cursor up on the last page of each of these.
    "Hello, there!\\nGlad to meet you!\\pWelcome to the world of POKéMON!\\pMy name is OAK.\\pPeople affectionately refer to me\\nas the POKéMON PROFESSOR.\\p$",
    "This world…$",
    "…is inhabited far and wide by\\ncreatures called POKéMON.\\p$",
    "For some people, POKéMON are pets.\\nOthers use them for battling.\\pAs for myself…\\pI study POKéMON as a profession.\\p$",
    "But first, tell me a little about\\nyourself.\\p$",
    // The gender question (`gOakSpeech_Text_AskPlayerGender`): the BOY/GIRL
    // window comes up once this message is printed (`Task_OakSpeech_
    // ShowGenderOptions`, src/oak_speech.c:1057), and the answer picks which
    // portrait the rest of the speech shows.
    "Now tell me. Are you a boy?\\nOr are you a girl?$",
    "Let's begin with your name.\\nWhat is it?\\p$",
    // (the grandson/rival and Let's-go pages are dynamic — see update)
    "",
    "",
];

/// How many screens the controls guide has (`NUM_CONTROLS_GUIDE_PAGES`).
pub(super) const GUIDE_PAGES: usize = 3;

/// The windows each guide page prints into (`sControlsGuide_WindowTemplate_*`,
/// src/oak_speech.c:178/201/236) as `(tilemapLeft, tilemapTop, width, height)`
/// in tiles, with the pen (`AddTextPrinterParameterized4`'s x, y) each page
/// uses — (2, 0) on page 1, (6, 0) for the three on pages 2 and 3.
pub(super) fn guide_windows(page: usize) -> &'static [(i32, i32, i32, i32, i32, i32)] {
    match page {
        0 => &[(0, 7, 30, 4, 2, 0)],
        1 => &[(6, 3, 24, 6, 6, 0), (6, 10, 24, 4, 6, 0), (6, 15, 24, 4, 6, 0)],
        _ => &[(6, 3, 24, 4, 6, 0), (6, 8, 24, 4, 6, 0), (6, 13, 24, 6, 6, 0)],
    }
}

/// The strings those windows hold, page by page (`gControlsGuide_Text_Intro`
/// and `sControlsGuide_Pages2And3_Strings`, src/oak_speech.c:576).
pub(super) fn guide_texts(page: usize) -> &'static [&'static str] {
    match page {
        0 => &["The various buttons will be explained in\\nthe order of their importance."],
        1 => &[
            "Moves the main character.\\nAlso used to choose various data\\nheadings.",
            "Used to confirm a choice, check\\nthings, chat, and scroll text.",
            "Used to exit, cancel a choice,\\nand cancel a mode.",
        ],
        _ => &[
            "Press this button to open the\\nMENU.",
            "Used to shift items and to use\\na registered item.",
            "If you need help playing the\\ngame, or on how to do things,\\npress the L or R Button.",
        ],
    }
}

/// 「操作说明那一屏自己的翻页」这条链（M903）：原作的 `Task_ControlsGuide_
/// HandleInput` → `Task_ControlsGuide_ChangePage` → `Task_ControlsGuide_LoadPage`
/// （src/oak_speech.c:839-890），一帧一格。第 1↔2、2↔3 两条方向（A 前进、B 后退）
/// 走的是同一条链 —— 原作里就是同一个 `HandleInput`/`ChangePage`/`LoadPage`。
///
/// `frame` 与 [`PikaExit`]/[`GuideExit`] 同一条约定：按键那一帧 = 0
/// （`HandleInput` 消费那一下的那一帧，它只设 `tDelta` 与 `func`；`BeginNormalPaletteFade`
/// 自己那一趟仍然写在 `y` = 0）。
///
/// | 帧 | ROM 干什么 | 屏幕上（真机逐帧读数，docs/regression-m903 §1）|
/// |---|---|---|
/// | 0 | 按键；那条约 `-1` 的淡（`deltaY` = 3）起头 | 不变 |
/// | 2, 4 … 12 | 那条淡每 2 帧走 3，往**文本框底色**里去 | 一格一格淡到蓝 |
/// | 3, 5 … 13 | OBJ 那一半慢一帧 | 那颗 Ⓐ 光标跟着淡 |
/// | 14..29 | 收尾 4 趟 + `ChangePage`（清窗口，全在底色里看不见）| 停住；新页顶条第 20 帧落 |
/// | 30, 32 … 40 | `LoadPage` 那条淡回（同一条 `-1` 的尺，16 → 0）| 新页一格格亮起来 |
/// | 31, 33 … 41 | OBJ 那一半 | 光标跟着回来 |
/// | 46 | 那条淡的 `active` 落下（第 41 帧落点 + 五趟收尾）| 停住 |
/// | 47 | `HandleInput` 第一次看按键（任务看到的比那一趟晚一帧，与 [`GuideExit`] 同一条约定）| 输入回来 |
///
/// 顶条（BG 调色板 13）**整条翻页都不跟着淡**：原作那条链选的调色板是
/// `PALETTES_OBJECTS | 0xDFFF`，`0xDFFF` 的 bit 13 是清的 —— 那是唯一一个不在
/// 里面的 BG 调色板，而顶条用的正是它（`CreateTopBarWindowLoadPalette(0, 30, 0,
/// 13, …)`）。它换文字的那一帧也就是 `LoadPage` 那一帧（第 20 帧看见）。
#[derive(Debug, Clone, Copy)]
pub(super) struct GuideFlip {
    /// 按键那一帧起数（那一帧 = 0）。
    pub(super) frame: u32,
    /// 翻到的那一页。
    pub(super) to_page: usize,
    /// 淡出去那一趟（第 0 帧建）。`begin` 自己走这一帧那一趟，之后一帧一格；
    /// 画面上用的是**这一帧走完**的系数（`UpdatePaletteFade` 在 `RunTasks` 之后）。
    pub(super) out: Option<crate::fade::PaletteFade>,
    /// `LoadPage` 那条淡回（第 28 帧随新页一起建）。
    pub(super) fade_in: Option<crate::fade::PaletteFade>,
}

impl GuideFlip {
    /// 顶条换成新页那一帧（`TopBarWindowPrintString`，量出来的）。
    pub(super) const BAR: u32 = 20;
    /// 新页那一屏上屏、那条淡回起头那一帧（`Task_ControlsGuide_LoadPage`）。
    pub(super) const LOAD: u32 = 28;
    /// 输入回来的那一帧。那条淡的 `active` 在 `LOAD + 18` 那一次 `tick` 里落下
    /// （落点第 41 帧 + 五趟收尾），链**下一帧**才看到 —— `RunTasks` 在这条链里
    /// 先跑，`UpdatePaletteFade` 后跑，与 [`GuideExit`] 那条链同一条约定。
    pub(super) const INPUT: u32 = 47;

    /// 那条淡的底色：`GetTextWindowPalette(2)[15]`（src/oak_speech.c:835 那一行
    /// 的 `blendColor`，也是这一屏的底色）—— 量到的 RGB 是 (0,123,198)，
    /// 5 位域里就是 (0, 15, 24)。
    pub(super) const BLEND5: [i32; 3] = [0, 15, 24];

    pub(super) fn new(to_page: usize) -> Self {
        Self {
            frame: 0,
            to_page,
            out: Some(crate::fade::PaletteFade::begin_target5(
                -1,
                0,
                16,
                Self::BLEND5,
                false,
            )),
            fade_in: None,
        }
    }

    /// 一帧。返回 `true` = 这一帧还归它，`false` = 输入已经回来。
    pub(super) fn tick(&mut self) -> bool {
        self.frame += 1;
        if self.frame == Self::LOAD {
            self.out = None;
            // `Task_ControlsGuide_LoadPage` 最后那一行：同一条 `-1` 的尺反向
            // （16 → 0）。`begin` 自己走这一帧那一趟。
            self.fade_in = Some(crate::fade::PaletteFade::begin_target5(
                -1,
                16,
                0,
                Self::BLEND5,
                false,
            ));
            return true;
        }
        if let Some(fade) = self.fade_in.as_mut() {
            if fade.active() {
                fade.tick();
                return true;
            }
            return false;
        }
        if let Some(fade) = self.out.as_mut() {
            fade.tick();
        }
        true
    }

    /// 画面上那两个系数 `(BG, OBJ)`：淡出去那一段是 `out`（走完停在 16 ——
    /// 屏幕全在底色里），第 28 帧起是 `fade_in`。
    pub(super) fn coeffs(&self) -> (u8, u8) {
        match (self.fade_in.as_ref(), self.out.as_ref()) {
            (Some(f), _) => (f.bg_coeff(), f.obj_coeff()),
            (None, Some(f)) => (f.bg_coeff(), f.obj_coeff()),
            (None, None) => (16, 16),
        }
    }

    /// 顶条这一帧画哪一页的：第 20 帧（`BAR`）起是新页的 —— 这一条给画那一屏用
    /// （`self.page` 要到第 28 帧才换，见 [`GuideFlip::LOAD`]）。
    pub(super) fn bar_page(&self, current_page: usize) -> usize {
        if self.frame >= Self::BAR {
            self.to_page
        } else {
            current_page
        }
    }
}

/// A Pikachu-page flip in flight (see [`IntroScene::flip`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Flip {
    /// Frames since the press — 0 on the press frame itself.
    pub(super) frame: u32,
    /// The page the flip lands on, applied when the window is redrawn.
    pub(super) to_page: usize,
}

impl Flip {
    /// Frames 1-8 fade the text out; the print frame redraws the window and
    /// the bar; frames 19-26 fade back in; 27 hands input back.
    pub(super) const OUT_END: u32 = 8;
    pub(super) const PRINT: u32 = 18;
    pub(super) const IN_END: u32 = 26;

    /// `BLDALPHA`'s EVA for this frame — BG0's weight against the BG1 art.
    pub(super) fn eva(&self) -> u32 {
        if self.frame <= Self::OUT_END {
            16 - 2 * self.frame
        } else if self.frame >= Self::PRINT {
            (2 * (self.frame - Self::PRINT + 1)).min(16)
        } else {
            0
        }
    }
}

/// 「皮卡丘第 3 页按下 A → Oak 演讲第一条消息」这条离场链（M901）：原作的
/// `PIKACHU_INTRO_EXIT` → `Task_PikachuIntro_Clear` → `Task_OakSpeech_Init` →
/// `Task_OakSpeech_WelcomeToTheWorld`（src/oak_speech.c:1051-1153），一帧一格。
///
/// `frame` 就是 ROM 那条链自己的帧号：离场那一帧 = 0，也就是
/// `PIKACHU_INTRO_HANDLE_INPUT` 消费按键的那一帧（那一帧只把 `gMain.state`
/// 指向 `PIKACHU_INTRO_EXIT`，画面不动）。真机上量出来的逐帧读数见
/// docs/regression-m901/notes.md 的 §1，几何上是这样：
///
/// | 帧 | ROM 干什么 | 屏幕上 |
/// |---|---|---|
/// | 1 | `PIKACHU_INTRO_EXIT`：`DestroyTextCursorSprite` + `tBlendTarget = 24` | 光标没了（这一帧才看见） |
/// | 2..25 | `default`：每帧 `tBlendTarget--` | 什么都不动 |
/// | 26 | 数到 0：清 WIN 寄存器 + `BeginNormalPaletteFade(PALETTES_ALL, 2, 0, 16, RGB_BLACK)` | 还不变（`y` = 0） |
/// | 30..58 | 那条淡出每 4 帧走 2（BG 那一半；OBJ 那一半慢一帧） | 一步步黑掉，59 全黑 |
/// | 65 | `Task_PikachuIntro_Clear`（`!gPaletteFade.active`） | 全黑 |
/// | 66..145 | `Task_OakSpeech_Init` 的 `tTimer = 80` | 全黑 |
/// | 146 | 载入画底/立绘/平台 + `BeginNormalPaletteFade(PALETTES_ALL, 5, 16, 0, RGB_BLACK)` | 还是黑 |
/// | 153..202 | 那条淡入每 7 帧走 2 | 底图一点点亮起来 |
/// | 209..288 | `Task_OakSpeech_WelcomeToTheWorld` 的 `tTimer = 80` | 停住 |
/// | 289 | `OakSpeechPrintMessage` | 盒子 + 第一个字同帧上屏 |
///
/// 288 那一帧交棒（它不是 `Task_OakSpeech_WelcomeToTheWorld` 的了，是
/// `Task_OakSpeech_ThisWorld` 的），所以 [`PikaExit::tick`] 在那一帧返回
/// `false`，由 `IntroScene` 去打印（`fresh_print_reveal`）。
#[derive(Debug)]
pub(super) struct PikaExit {
    /// 离场那一帧起数（那一帧 = 0，链建起来的那一帧）。
    pub(super) frame: u32,
    /// 淡到黑那一趟（第 26 帧建）。`begin` 自己走第一趟，之后一帧一格；
    /// 画面上用的是**这一帧走完**的系数——ROM 的 `UpdatePaletteFade` 在
    /// `RunTasks` 之后（`CB2_NewGameScene`），写的就是这个屏幕上看的色。
    pub(super) out: Option<crate::fade::PaletteFade>,
    /// Oak 演讲底图那条淡入（第 146 帧建，delay 5）。
    pub(super) fade_in: Option<crate::fade::PaletteFade>,
    /// `tTimer`：黑屏那 80 帧与淡入之后那 80 帧共用（原作的 `tTimer` 也是）。
    pub(super) timer: u32,
    /// 走到 `Task_PikachuIntro_Clear` 之后了（黑屏计时器在跑）。
    pub(super) cleared: bool,
    /// `Task_OakSpeech_Init` 那一帧过了（Oak 那一屏已经载入）。
    pub(super) loaded: bool,
}

impl PikaExit {
    /// `default` 数到 0 的那一格：起那条淡到黑（`PIKACHU_INTRO_EXIT` 在第 1 帧
    /// `tBlendTarget = 24`，之后 24 帧 `tBlendTarget--`，第 26 帧才轮到
    /// `default` 的 `else`）。
    pub(super) const FADE_OUT: u32 = 26;
    /// 黑屏那 80 帧（`Task_OakSpeech_Init` 的 `tTimer`）。
    pub(super) const BLACK_HOLD: u32 = 80;
    /// 淡入之后到第一条消息那 80 帧（`Task_OakSpeech_WelcomeToTheWorld` 的
    /// `tTimer`）。
    pub(super) const WELCOME_HOLD: u32 = 80;
    /// `OakSpeechPrintMessage` 那一帧（`tick` 在它返回 `false`）：盒子与第一个
    /// 字同帧上屏 —— 也就是离场那一帧起第 289 帧。
    pub(super) const PRINT: u32 = 289;
    /// 文字光标**看得见**的最后一帧：`PIKACHU_INTRO_EXIT`（第 1 帧）里
    /// `DestroyTextCursorSprite` 销毁了它，但那一帧的 OAM 还是旧的 ——
    /// 真机上它到第 2 帧才从画面上消失（docs/regression-m901 §1）。
    pub(super) const CURSOR_LAST: u32 = 1;

    pub(super) fn new() -> Self {
        Self {
            frame: 0,
            out: None,
            fade_in: None,
            timer: 0,
            cleared: false,
            loaded: false,
        }
    }

    /// 一帧。返回 `true` = 这一帧还归它，`false` = 这一帧该打印第一条消息了
    /// （`OakSpeechPrintMessage`，盒子与第一个字同帧上屏）。
    ///
    /// 「`!active` 是上一帧那趟的结果」这条与 ROM 一致：`CB2_NewGameScene` 是
    /// `RunTasks(); RunTextPrinters(); AnimateSprites(); BuildOamBuffer();
    /// UpdatePaletteFade();`（src/oak_speech.c:677-683）——任务先跑，游走结果
    /// 后面才写上，所以任务看到的 `gPaletteFade.active` 是上一帧的。
    pub(super) fn tick(&mut self) -> bool {
        self.frame += 1;
        if self.frame == Self::FADE_OUT {
            // `Task_PikachuIntro_HandleInput` 的 `default` 数到 0：那一格清掉
            // WIN0 寄存器（端口按整屏画，没有窗口那一层）并起淡出。
            // `begin` 自己就走这一帧那一趟（`BeginNormalPaletteFade` 里那次
            // `UpdatePaletteFade`），所以这里不能再走一趟。
            self.out = Some(crate::fade::PaletteFade::begin(
                2,
                0,
                16,
                crate::fade::FadeColor::Black,
                false,
            ));
            return true;
        }
        if let Some(fade) = self.out.as_mut() {
            if fade.active() {
                fade.tick();
            } else {
                // `Task_PikachuIntro_Clear`：顶条/窗口/BG1/皮卡丘与平台 sprite
                // 全清（屏幕已经全黑，看不见），然后 `tTimer = 80`。
                self.out = None;
                self.timer = Self::BLACK_HOLD;
                self.cleared = true;
            }
            return true;
        }
        if self.cleared && !self.loaded {
            if self.timer != 0 {
                self.timer -= 1;
                return true;
            }
            // `Task_OakSpeech_Init`：载入 Oak 演讲那一屏，起那条 delay 5 的淡入
            // （`ShowBg(2)` 与 `PlayBGM` 端口这里没有对应的东西）。同样地
            // `begin` 走的就是这一帧那一趟。
            self.loaded = true;
            self.timer = Self::WELCOME_HOLD;
            self.fade_in = Some(crate::fade::PaletteFade::begin(
                5,
                16,
                0,
                crate::fade::FadeColor::Black,
                false,
            ));
            return true;
        }
        if let Some(fade) = self.fade_in.as_mut() {
            if fade.active() {
                fade.tick();
                return true;
            }
            // `Task_OakSpeech_WelcomeToTheWorld`：`!gPaletteFade.active` 之后
            // 再数 80 帧。
            if self.timer != 0 {
                self.timer -= 1;
                return true;
            }
            return false;
        }
        true
    }
}

/// 「操作说明第 3 页按下 A → 皮卡丘介绍第 1 页」这条过场链（M902）：原作的
/// `Task_ControlsGuide_HandleInput` → `Task_ControlsGuide_ChangePage` →
/// `Task_ControlsGuide_Clear` → `Task_PikachuIntro_LoadPage1`
/// （src/oak_speech.c:839-978），一帧一格。
///
/// `frame` 与 [`PikaExit`] 同一条约定：按键那一帧 = 0（`HandleInput` 消费那
/// 一下的那一帧，它只设 `tDelta` 与 `func`，画面不动 —— 第 3 页连
/// `BeginNormalPaletteFade` 都没有，那一层混合只给第 1、2 页的翻页用）。
///
/// | 帧 | ROM 干什么 | 屏幕上 |
/// |---|---|---|
/// | 1 | `Task_ControlsGuide_ChangePage`：起 `BeginNormalPaletteFade(PALETTES_ALL, 2, 0, 16, 0)` | 还不变（`y` = 0）|
/// | 5..33 | 那条淡出每 4 帧走 2（BG 那一半；OBJ 慢一帧）| 一格一格黑掉，33 全黑 |
/// | 51 | `Task_ControlsGuide_Clear`：清三个窗口 + `DestroyTextCursorSprite` + BG 调色板第 0 行刷黑，`tTimer = 32` | 全黑（看不见）|
/// | 84 | `Task_PikachuIntro_LoadPage1`：贴底图/建窗口/建精灵 + 起那条 delay 2 的淡入 | 全黑（载入看不见）|
/// | 88..116 | 那条淡入每 4 帧走 2 | 皮卡丘第 1 页一格格亮起来 |
/// | 124 | `!gPaletteFade.active` 之后 `PIKACHU_INTRO_SET_GPU_REGS` | 输入下一帧才回来 |
///
/// 51/84 这两个数是**量出来的**，不是从原作那几行推的：真机那 88 帧（淡入
/// 第一格）与它自己那条 delay 2 的尺（每 4 帧走 2）反推出淡入的载入帧是 84，
/// 而 `Task_ControlsGuide_Clear` 的 `tTimer = 32` 又把 Clear 钉在 51 —— 那比
/// 「淡出自己的 `active` 落下的下一帧」晚 11 帧（`PikaExit` 那条链上是准的，
/// 同一条 `BeginNormalPaletteFade` 从建到 `active` 落下都是 38 帧）。那 11 帧
/// 哪来的没有查到（`docs/regression-m902/notes.md` §6），端口照量到的帧号落。
#[derive(Debug)]
pub(super) struct GuideExit {
    /// 按键那一帧起数（那一帧 = 0，链建起来的那一帧）。
    pub(super) frame: u32,
    /// 淡到黑那一趟（第 1 帧建）。`begin` 自己走第一趟，之后一帧一格；
    /// 画面上用的是**这一帧走完**的系数（`UpdatePaletteFade` 在 `RunTasks`
    /// 之后，写的就是屏幕上看的色）。
    pub(super) out: Option<crate::fade::PaletteFade>,
    /// `Task_ControlsGuide_Clear` 走过了（黑屏那 32 帧在跑）。
    pub(super) cleared: bool,
    /// `tTimer`（`Task_ControlsGuide_Clear` 的 32）。
    pub(super) timer: u32,
    /// 皮卡丘第 1 页那条淡入（第 84 帧随载入一起建）：`BeginNormalPaletteFade
    /// (PALETTES_ALL, 2, 16, 0, 0)` —— 与这一段自己的淡出同一条 delay 2 的尺。
    /// 它由链自己拿在手上（而不是丢给 `pika_fade`），因为三块精灵与文字光标都是
    /// OBJ：那一半比背景慢一帧，得让 `draw_intro_pikachu` 分别去混（M901 那条
    /// 链同一个道理）。
    pub(super) fade_in: Option<crate::fade::PaletteFade>,
    /// `Task_PikachuIntro_LoadPage1` 那一帧过了：皮卡丘第 1 页已经载入。
    pub(super) loaded: bool,
}

impl GuideExit {
    /// `Task_ControlsGuide_ChangePage` 那一帧（按键的下一帧）：起那条淡到黑
    /// （`Task_ControlsGuide_HandleInput` 在 `currentPage == CONTROLS_GUIDE_PAGE_3`
    /// 时不起混合，`ChangePage` 的 else 分支才起）。
    pub(super) const FADE_OUT: u32 = 1;
    /// `Task_ControlsGuide_Clear` 那一帧（量出来的，见上面）。
    pub(super) const CLEAR: u32 = 51;
    /// 黑屏那 32 帧（`Task_ControlsGuide_Clear` 的 `tTimer = 32`）。
    pub(super) const BLACK_HOLD: u32 = 32;
    /// `Task_PikachuIntro_LoadPage1` 那一帧 = Clear 的下一帧 + 32 帧 `tTimer`。
    pub(super) const LOAD: u32 = Self::CLEAR + 1 + Self::BLACK_HOLD;
    /// 文字光标**看得见**的最后一帧：`Task_ControlsGuide_Clear` 里
    /// `DestroyTextCursorSprite` 销毁了它，但那一帧的 OAM 还是旧的 —— 真机上
    /// 它下一帧才从画面上消失（黑屏里看不见，这一条只是把语义摆正）。
    pub(super) const CURSOR_LAST: u32 = Self::CLEAR;
    /// 输入回来的那一帧：那条淡入的 `!gPaletteFade.active`（淡入在第 84 帧
    /// 起，同一条尺 38 帧后落下 → 任务在第 124 帧那一次看到 `!active`）之后
    /// `PIKACHU_INTRO_SET_GPU_REGS` 让出，`gMain.state` 到
    /// `PIKACHU_INTRO_HANDLE_INPUT` 是它的下一帧。
    pub(super) const INPUT: u32 = Self::LOAD + 41;

    pub(super) fn new() -> Self {
        Self {
            frame: 0,
            out: None,
            fade_in: None,
            cleared: false,
            timer: 0,
            loaded: false,
        }
    }

    /// 一帧。返回 `true` = 这一帧还归它，`false` = 输入已经回来（这一帧之后
    /// 页面自己走）。
    pub(super) fn tick(&mut self) -> bool {
        self.frame += 1;
        if self.frame == Self::FADE_OUT {
            // `begin` 自己就走这一帧那一趟（`BeginNormalPaletteFade` 里那次
            // `UpdatePaletteFade`），所以这里不再多走一趟。
            self.out = Some(crate::fade::PaletteFade::begin(
                2,
                0,
                16,
                crate::fade::FadeColor::Black,
                false,
            ));
            return true;
        }
        if self.frame < Self::CLEAR {
            if let Some(fade) = self.out.as_mut() {
                fade.tick();
            }
            return true;
        }
        if self.frame == Self::CLEAR {
            // `Task_ControlsGuide_Clear`：三个窗口清掉、文字光标销毁、BG 调色板
            // 第 0 行刷黑（屏幕已经全黑，看得见的只有那颗光标没了 —— 下一帧），
            // 然后 `tTimer = 32`。
            self.out = None;
            self.cleared = true;
            self.timer = Self::BLACK_HOLD;
            return true;
        }
        if self.frame == Self::LOAD {
            // `Task_PikachuIntro_LoadPage1`：整页上屏（`speed = 0`）并起那条
            // 淡入 —— 由调用方把 `page` 摆好。`begin` 自己走这一帧那一趟，所以
            // 这一帧的系数是 16/16（全黑）。
            self.loaded = true;
            self.fade_in = Some(crate::fade::PaletteFade::begin(
                2,
                16,
                0,
                crate::fade::FadeColor::Black,
                false,
            ));
            return true;
        }
        if let Some(fade) = self.fade_in.as_mut() {
            if fade.active() {
                fade.tick();
            } else if self.frame >= Self::INPUT {
                return false;
            }
            return self.frame < Self::INPUT;
        }
        if self.loaded {
            return self.frame < Self::INPUT;
        }
        // 黑屏那 32 帧（`Task_PikachuIntro_LoadPage1` 的 `tTimer` 递减）。
        self.timer = self.timer.saturating_sub(1);
        true
    }

    /// 这一段自己给的那两个系数 `(BG, OBJ)`：**只有皮卡丘第 1 页那条淡入那一段**
    /// （载入之后 —— 三块精灵与文字光标是 OBJ，得比背景慢一帧，`draw_intro_pikachu`
    /// 与那颗光标分别读）。
    ///
    /// 淡到黑与黑屏那两段返回 `None`：那两段走 `draw` 那一遍整屏的 `pika_fade`
    /// （链自己把它写进去），不再经过这里。
    pub(super) fn fade(&self) -> Option<(u8, u8)> {
        self.fade_in.as_ref().map(|f| (f.bg_coeff(), f.obj_coeff()))
    }
}

/// M910：「This world…」之后那一段 —— NidoranF 从球里现身、叫一声、再收回
/// （src/oak_speech.c 的 `Task_OakSpeech_ThisWorld` → `…ReleaseNidoranFFromPokeBall`
/// → `…IsInhabitedFarAndWide` → `…IStudyPokemon` → `…ReturnNidoranFToPokeBall` →
/// `…TellMeALittleAboutYourself`，:1155-1245）。
///
/// `frame` 是这条链自己的帧号：**0 = 现身那一格**（`Task_OakSpeech_ReleaseNidoranF
/// FromPokeBall` 那一趟：球 sprite 建在 (100, 66) 上、`delay = 32`，精灵的 x/y 被
/// 摆到球的起点、`invisible = TRUE`，`tTimer = 0` 交给 `IsInhabitedFarAndWide`）。
///
/// 原作那条链的栅格是「任务帧」（`CB2_NewGameScene` 每帧跑一趟 `RunTasks`），屏幕
/// 上的画面比它慢一帧（OAM 与窗口 VRAM 拷贝都在下一帧的 VBlank 才搬进去，量出来的
/// 读数见 docs/regression-m910 §1）。端口这一层没有那一帧内部延迟：本结构的
/// `frame` **就是屏幕上那一帧**，所以「现身那一格」= 球第一次画出来的那一帧
/// （真机上的 release 那一帧 = `frame + 1`）。
///
/// | 帧 | ROM 干什么 | 屏幕上（真机逐帧读数）|
/// |---|---|---|
/// | 0 | `ReleaseNidoranFFromPokeBall`：球建在 (100, 66)、`delay = 32` | 球（12x12，中心 (100, 66)）|
/// | 1..31 | `SpriteCB_PokeballReleaseMon`：每帧 `sDelay--` | 球不动 |
/// | 32 | `sDelay` 到 0：`StartSpriteAnim(sprite, 1)` + 开球粒子 + `LaunchBallFadeMonTask` + 精灵 `invisible = FALSE` + `BATTLER_AFFINE_EMERGE` + `sTrigIdx = 0`；`tTimer == 32` ⇒ 打印「…is inhabited…」+ `PlayCry_Normal` | 球开、粒子、精灵（40/256）|
/// | 33..42 | `SpriteCB_ReleasedMonFlyOut`：`sTrigIdx += 4`、`x/y` 往 (96, 96) 插值、`x2/y2 = -gSineTable[trigIdx]/8` | 精灵长大并飞出去 |
/// | 37..42 | 球那张 sheet 切到壳（`ANIMCMD_FRAME(8, 5)`）| 球只剩壳 |
/// | 43 | `ANIMCMD_END` ⇒ `animEnded` ⇒ 球 `invisible` | 球没了 |
/// | 65 | `sTrigIdx` = 128：精灵落到 (96, 96)、球 sprite 销毁 | 精灵就位 |
/// | 96 | `tTimer >= 96`（且 `IsCryFinished()`）⇒ `Task_OakSpeech_IStudyPokemon` | 停住 |
///
/// 白闪那一趟（`LaunchBallFadeMonTask` 的 `BeginNormalPaletteFade(selectedPalettes, 0,
/// 0, 16, RGB_WHITE)`，载入的掩码 `0xFFFF1FFF`）：第 32 帧建，BG 每 2 帧走 2、OBJ
/// 慢一帧（`UpdateNormalPaletteFade` 的两半一帧一边），686 帧后那一格全白、白屏 8
/// 帧，`Task_FadeMon_ToNormal` 等到 `!active` 再起那条回程（第 54 帧）。精灵身上那
/// 条自己那条 `BlendPalette` 每帧都被这趟淡重写，所以画面上精灵读的就是**这一趟的
/// OBJ 系数**（量出来的：675/676 两年的精灵读数都等于 OBJ 那一半）。
pub(super) struct Nidoran {
    /// 链自己的帧号（0 = 现身那一格）。
    pub(super) frame: u32,
    /// 球建出来那一刻的精灵状态（`invisible`、x/y）——见 [`Nidoran::mon`]。
    /// 白闪那一趟淡出去（第 32 帧建）。
    pub(super) flash_out: Option<crate::fade::PaletteFade>,
    /// 白闪那条回程（第 54 帧建，`Task_FadeMon_ToNormal` 等到 `!active` 才起）。
    pub(super) flash_in: Option<crate::fade::PaletteFade>,
    /// `tTimer`：`Task_OakSpeech_IsInhabitedFarAndWide` 那台（第 32 帧打印 + 叫声，
    /// 第 96 帧换任务）。
    pub(super) timer: u32,
    /// 「…is inhabited far and wide by」那句打印了没有（`tTimer == 32` 那一格）。
    pub(super) printed: bool,
    /// `Task_OakSpeech_IStudyPokemon` 那一格过了（`tTimer >= 96` 且叫声完了）。
    pub(super) study: bool,
    /// 这一帧该给页面机那边交棒的东西（见 [`Nidoran::tick`]）。
    /// 收回那一段（[`Nidoran::RECALL`] 起）：球/精灵的命运由它自己定。
    pub(super) recall: Option<Recall>,
}

/// `Task_OakSpeech_ReturnNidoranFToPokeBall` + `Task_OakSpeech_TellMeALittleAbout
/// Yourself`（:1206-1245）：球收回精灵那一段。
///
/// | 帧 | ROM 干什么 |
/// |---|---|
/// | 0 | `ClearDialogWindowAndFrame` + `CreateTradePokeballSprite(…, 100, 66, 0, 0, 32, 0xFFFF1F3F)`，`tTimer = 48`、`tSpriteTimer = 64` |
/// | 1..31 | `SpriteCB_TradePokeball`：`sDelay--` |
/// | 11 | `SpriteCB_TradePokeballSendOff` 的 `PlaySE(SE_BALL_TRADE)` |
/// | 32 | 球开：精灵 `BATTLER_AFFINE_RETURN`（每帧 -2/256 走 18 帧，再 -16/256 走 15 帧）+ `y2 = -data[1] >> 8`（每帧 +96/256）|
/// | 64 | `tSpriteTimer` 数到 0：`tTimer == 48` ⇒ 精灵与球 sprite 一起销毁 |
/// | 112 | `tTimer` 数到 0 ⇒ 打印「But first, tell me a little about yourself.」|
pub(super) struct Recall {
    /// 收回链自己的帧号（0 = `CreateTradePokeballSprite` 那一格）。
    pub(super) frame: u32,
    /// `tSpriteTimer`（64 起，每帧减一）。
    pub(super) sprite_timer: u32,
    /// `tTimer`（48 起）。
    pub(super) timer: u32,
}

impl Nidoran {
    /// 球的起点（`CreatePokeballSpriteToReleaseMon(spriteId, …, 100, 66, 0, 0, 32,
    /// 0xFFFF1FFF)`，src/oak_speech.c:1176）。
    pub(super) const BALL_X: i32 = 100;
    pub(super) const BALL_Y: i32 = 66;
    /// 精灵的落点（`CreateNidoranFSprite` 的 `CreateSprite(&gMultiuseSpriteTemplate,
    /// 96, 96, 1)`，:1893）。
    pub(super) const HOME_X: i32 = 96;
    pub(super) const HOME_Y: i32 = 96;
    /// 球的 `sDelay` 数到 0 那一格（`SpriteCB_PokeballReleaseMon`），也是
    /// `tTimer == 32` 那一格（打印「…is inhabited…」+ `PlayCry_Normal`）。
    pub(super) const OPEN: u32 = 32;
    /// `SpriteCB_PokeballReleaseMon` 那一格起，精灵飞出去要走多少帧
    /// （`sTrigIdx` 每帧 +4、到 128 为止）。
    pub(super) const FLY_FRAMES: u32 = 32;
    /// `Task_OakSpeech_IsInhabitedFarAndWide` 换任务的 `tTimer` 门（:1189）。
    pub(super) const GATE: u32 = 96;
    /// `Task_OakSpeech_ReturnNidoranFToPokeBall` 那一格（`IStudyPokemon` 那页的打印机
    /// 停下来之后）。
    pub(super) const RECALL: u32 = 0;
    /// `BATTLER_AFFINE_EMERGE` 的两条命令：40/256 起步，12 帧每帧 +18/256。
    pub(super) const EMERGE_BASE: i32 = 0x28;
    pub(super) const EMERGE_STEP: i32 = 0x12;
    pub(super) const EMERGE_FRAMES: u32 = 12;

    pub(super) fn new() -> Self {
        Self {
            frame: 0,
            flash_out: None,
            flash_in: None,
            timer: 0,
            printed: false,
            study: false,
            recall: None,
        }
    }

    /// 球这一帧画哪一张 sheet（0 闭 / 1 开），`None` = 不画：
    /// `StartSpriteAnim(sprite, 1)` 那条 `sBallAnimSeq1`（`ANIMCMD_FRAME(4, 5)` +
    /// `ANIMCMD_FRAME(8, 5)` + `ANIMCMD_END`，src/pokeball.c:138-142），一帧一格、
    /// 动画从建它那一帧起走（`BeginAnim` 在 `AnimateSprite` 里，同帧生效）。
    ///
    /// **第二格的 `FRAME(8, 5)` 画的是空帧**：`gBallGfx_Poke`
    /// （graphics/interface/ball/poke.png 的第三帧）整张透明 —— 球壳那张带红盖的
    /// `gOpenPokeballGfx`（ball_open.png）是 `LoadBallGfx` 在**对战**里盖上去的
    /// （`LZDecompressVram(gOpenPokeballGfx, OBJ_VRAM0 + 0x100 + tileStart*32)`，
    /// src/pokeball.c:1298-1321），而开场这条 `CreatePokeballSpriteToReleaseMon`
    /// 只 `LoadCompressedSpriteSheetUsingHeap(&gBallSpriteSheets[BALL_POKE])`
    /// （:1027-1050）—— 所以**开场这里第 5 格之后球就看不见了**（真机 f37..f42
    /// 那一片读数：球的位置上只有精灵与粒子）。
    pub(super) fn ball_frame(&self) -> Option<usize> {
        match self.frame {
            f if f < Self::OPEN => Some(0),
            // `FRAME(4, 5)` 那张：`BeginAnim` 那一格 + 四格 `ContinueAnim`。
            f if f < Self::OPEN + 5 => Some(1),
            _ => None,
        }
    }

    /// 开球粒子那一台的 release 参数（`ball_anim::draw_ball_open_particles` 的约定：
    /// 第 `i` 号粒子在 `t = release + i` 那一帧半径 0、之后每帧 +2）：粒子的任务在
    /// 第 [`Self::OPEN`] 帧建，它自己的第一趟在下一帧建第 0 号
    /// （`PokeBallOpenParticleAnimation`，src/battle_anim_special.c:1448-1493）——
    /// 那一帧屏幕上就有它了（半径 0，(100, 61)；真机 f33 那一块 14 px 的读数就是
    /// 它，docs/regression-m910 §1）。
    pub(super) fn particles_release(&self) -> u32 {
        Self::OPEN + 1
    }

    /// 精灵这一帧的状态 `(x, y, x2, y2, scale256)`；`None` = 还不该画
    /// （`invisible` —— 建出来到球开之前都是）。
    pub(super) fn mon(&self) -> Option<(i32, i32, i32, i32, i32)> {
        if self.frame < Self::OPEN {
            return None;
        }
        // 收回那一段的第 64 帧（`tSpriteTimer` 数到 0）里
        // `Task_TellMeALittleAboutYourself` 把精灵与球两个 sprite 一起销毁。
        if self.recall.as_ref().map(|r| r.frame >= 64).unwrap_or(false) {
            return None;
        }
        // `SpriteCB_ReleasedMonFlyOut`：`sTrigIdx` 每帧 +4，球开那一格（本结构
        // 的 [`Self::OPEN`]）是 0 —— 那一格 `sTrigIdx` 刚从 `SpriteCB_
        // PokeballReleaseMon` 里清零，精灵还在球的位置上。
        let trig = 4 * self.frame.saturating_sub(Self::OPEN + 1);
        if trig >= 128 {
            return Some((Self::HOME_X, Self::HOME_Y, 0, 0, 256));
        }
        let trig = trig as i32;
        // `(sFinalMonX - sprite->x) * sTrigIdx / 128 + sprite->x`（C 的整数除法，
        // 负值向零截断）。
        let x = Self::BALL_X + (-4 * trig) / 128;
        let y = Self::BALL_Y + (30 * trig) / 128;
        // `sine = -(gSineTable[(u8)sTrigIdx] / 8)`。
        let sine = -(firered_data::trig::sine_table()[trig as usize] as i32) / 8;
        let scale = Self::EMERGE_BASE
            + Self::EMERGE_STEP * (self.frame - Self::OPEN).min(Self::EMERGE_FRAMES) as i32;
        Some((x, y, sine, sine, scale))
    }

    /// `Task_FadeMon_ToNormal` 开始往回调精灵那一块调色板的那一帧（链自己的
    /// 帧号）：它要等那条白闪的淡出去走完（`!gPaletteFade.active`），实测落在
    /// 第 55 帧 —— 那一帧起精灵读 `sBallOpenFadeColors[BALL_POKE]` 的粉。
    pub(super) const MON_FADE_START: u32 = 55;
    /// `sBallOpenFadeColors[BALL_POKE]`：`LaunchBallFadeMonTask` 把精灵那一块
    /// 调色板混过去的底色（真机读数 (255,181,247)，5 位域 (31,22,30)）。
    pub(super) const BALL_OPEN_PINK: [i32; 3] = [31, 22, 30];

    /// 精灵那一半调色板这一帧混成什么：`(底色是不是那支粉, 系数)`。
    ///
    /// 球开那一格 `LaunchBallFadeMonTask(TRUE, …)` 把精灵那 16 格整块混成
    /// `sBallOpenFadeColors[BALL_POKE]`（粉，系数 16），但要等那条白闪走完
    /// `Task_FadeMon_ToNormal` 才从 16 一路减回 0；那之前它一帧都不写，精灵读的
    /// 就是整屏那条淡的 OBJ 系数（往白）。
    ///
    /// 两趟同帧写同一块调色板时**后写的赢**：`RunTasks`（任务那趟）排在
    /// `UpdatePaletteFade`（整屏那趟）**前面**（`CB2_NewGameScene`，src/oak_speech.c:
    /// 677-683），所以 OBJ 那一趟的帧上精灵是白的、BG 那一趟的帧上才是粉的 ——
    /// 真机 f55/57/… 粉、f56/58/… 白，量出来的就是这个交替。
    ///
    /// 系数 16 → 0 走完 16 步就**停住**（`Task_FadeMon_ToNormal` 到 0 就结束），
    /// 所以这里必须饱和减：精灵出现之后会一直留在场上（玩到「I study POKéMON」
    /// 那页才回收），帧号早就越过 `MON_FADE_START + 16` 了 —— 直接相减会在
    /// debug/`overflow-checks` 下 panic（`attempt to subtract with overflow`，
    /// 用户在 `cargo run` 里撞到的就是它），release 下则绕成 255 的系数、颜色全错。
    pub(super) fn mon_tint(&self) -> (bool, u8) {
        let f = Self::MON_FADE_START;
        if self.frame >= f && (self.frame - f) % 2 == 0 {
            (true, 16u32.saturating_sub(self.frame - f) as u8)
        } else {
            (false, self.fade().1)
        }
    }

    /// 白闪那一趟现在的 `(BG, OBJ)` 系数：出去那趟走完一直是它自己的两个数，回程
    /// 起头之后换回程那两个（`Task_FadeMon_ToNormal` 在 `!active` 之后才起回程，
    /// 中间那 8 帧白屏两个系数都停在 16）。
    pub(super) fn fade(&self) -> (u8, u8) {
        if let Some(f) = self.flash_in.as_ref() {
            return (f.bg_coeff(), f.obj_coeff());
        }
        if let Some(f) = self.flash_out.as_ref() {
            return (f.bg_coeff(), f.obj_coeff());
        }
        (0, 0)
    }

    /// 一帧。返回这一帧要交给页面机的那件事。
    pub(super) fn tick(&mut self) -> NidoranEvent {
        self.frame += 1;
        let mut event = NidoranEvent::None;
        if self.frame == Self::OPEN {
            // `SpriteCB_PokeballReleaseMon` 的 `sDelay == 0` 那一支：球开、粒子、
            // 精灵出场，并起那条淡到白的整屏白闪（`LaunchBallFadeMonTask` 的两条
            // `BeginNormalPaletteFade` 之一 —— `selectedPalettes` 用的是
            // `0xFFFF1FFF`：BG 全部 + OBJ 0..12）。
            self.flash_out = Some(crate::fade::PaletteFade::begin(
                0,
                0,
                16,
                crate::fade::FadeColor::White,
                false,
            ));
        }
        if let Some(f) = self.flash_out.as_mut() {
            if f.active() {
                f.tick();
            } else {
                // `Task_FadeMon_ToNormal`：`!gPaletteFade.active` 之后起回程
                // （`BeginNormalPaletteFade(selectedPalettes, 0, 16, 0, RGB_WHITE)`）。
                self.flash_out = None;
                // `begin` 走的是 `BeginNormalPaletteFade` 里那一趟，`CB2_NewGameScene`
                // 收尾的 `UpdatePaletteFade` 是同一帧里第二趟 —— 这一帧就是
                // `Task_FadeMon_ToNormal` 建它那一帧，两趟都得走。
                let mut f = crate::fade::PaletteFade::begin(
                    0,
                    16,
                    0,
                    crate::fade::FadeColor::White,
                    false,
                );
                f.tick();
                self.flash_in = Some(f);
            }
        } else if let Some(f) = self.flash_in.as_mut() {
            if f.active() {
                f.tick();
            }
        }
        // `Task_OakSpeech_IsInhabitedFarAndWide` 的 `tTimer`：`ReleaseNidoranF…`
        // 那一格把它清零（本结构的第 0 帧），之后每帧加一 —— 第 32 帧打印
        // 「…is inhabited far and wide by…」并 `PlayCry_Normal(INTRO_SPECIES, 0)`，
        // 数到 96（且 `IsCryFinished()`）才换任务。
        self.timer += 1;
        if self.timer == Self::OPEN && !self.printed {
            self.printed = true;
            event = NidoranEvent::PrintInhabited;
        }
        if self.timer >= Self::GATE && !self.study {
            self.study = true;
            event = NidoranEvent::Study;
        }        if let Some(r) = self.recall.as_mut() {
            r.frame += 1;
            if r.sprite_timer != 0 {
                r.sprite_timer -= 1;
            } else if r.timer != 0 {
                r.timer -= 1;
                if r.timer == 0 {
                    event = NidoranEvent::PrintTellMe;
                }
            }
        }
        event
    }

    /// `Task_OakSpeech_ReturnNidoranFToPokeBall` 那一格：`IStudyPokemon` 那页的
    /// 打印机停下来之后，原作用 `CreateTradePokeballSprite` 把精灵收回球里。
    pub(super) fn start_recall(&mut self) {
        self.recall = Some(Recall { frame: 0, sprite_timer: 64, timer: 48 });
    }

    /// 收回那一段的球这一帧画哪一张 sheet（`SpriteCB_TradePokeball` 的那条
    /// `sBallAnimSeq1`；`SpriteCB_TradePokeballSendOff` 在动画走完那一格切到
    /// `ANIMCMD_FRAME(8)` 的壳，精灵同时 `invisible = TRUE`）。
    pub(super) fn recall_ball_frame(&self) -> Option<usize> {
        let r = self.recall.as_ref()?;
        match r.frame {
            f if f < 32 => Some(0),
            f if f < 32 + 5 => Some(1),
            f if f < 32 + 11 => Some(2),
            _ => None,
        }
    }
}

/// [`Nidoran::tick`] 每一帧交给页面机的那件事。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum NidoranEvent {
    None,
    /// 第 32 帧：打印「…is inhabited far and wide by creatures called POKéMON.」
    /// 并叫一声。
    PrintInhabited,
    /// 第 96 帧（且叫声完了）：`Task_OakSpeech_IStudyPokemon` 那一格 —— 那页
    /// 打印机一停就打印「I study POKéMON as a profession.」。
    Study,
    /// 收回那一段走完：打印「But first, tell me a little about yourself.」。
    PrintTellMe,
}

// Child implementations share these scene models and preserve game-level visibility.
mod flow;
mod render;
