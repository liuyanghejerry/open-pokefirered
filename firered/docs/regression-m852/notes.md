# M852 — 主菜单之后"开新游戏"那一拍（`StartNewGameScene` + `Task_NewGameScene` 的 0..10 格）

## 缺口

M851-A 把菜单重建完之后，notes 第六节自己记下的那条：菜单按 A 选到 `NEW GAME` 之后，
端口的 `start_intro()`（`crates/firered-app/src/game.rs`）**直接**建 `IntroScene`，
于是画面从"菜单"一帧跨到开场电影的第一格（Controls Guide 的蓝底 (0,123,198)）。

原作中间还有一台 11 格的 `gMain.state` 状态机（`src/oak_speech.c:708-795`）：

```c
void StartNewGameScene(void)          // :686-692
{
    gPlttBufferUnfaded[0] = RGB_BLACK;
    gPlttBufferFaded[0]   = RGB_BLACK;
    CreateTask(Task_NewGameScene, 0);
    SetMainCallback2(CB2_NewGameScene);
}
```

这一轮把它按源码重建（含两个入口：菜单有存档 / 无存档），并把
`scripts/main_menu_compare.py` 的对照扩到这一段。

## 一、ROM 的形状

### 1. 那 11 格（`Task_NewGameScene`，src/oak_speech.c:708-795）

| 格 | 做什么 | 行号 |
|---|---|---|
| 0 | `SetVBlankCallback(NULL)` / `SetHBlankCallback(NULL)`、`DmaFill16` 清 VRAM / `DmaFill32` 清 OAM / `DmaFill16(…, PLTT + sizeof(u16), PLTT_SIZE - 2)`（**`PLTT[0]` 留着**）、`ResetPaletteFade`、`ScanlineEffect_Stop`、`ResetSpriteData`、`FreeAllSpritePalettes`、`ResetTempTileDataBuffers`、`SetHelpContext(HELPCONTEXT_NEW_GAME)` | :710-722 |
| 1 | `sOakSpeechResources = AllocZeroed(…)` + `CreateMonSpritesGfxManager(1, 1)` | :723-725 |
| 2 | `WIN0H/WIN0V/WIN1H/WIN1V/WININ/WINOUT/BLDCNT/BLDALPHA/BLDY` 全清 0 | :726-736 |
| 3 | `ResetBgsAndClearDma3BusyFlags(0)` + `InitBgsFromTemplates(1, sBgTemplates, 3)`（BG0 charBase2/mapBase31/prio0、BG1 charBase0/mapBase30/prio2、BG2 charBase0/mapBase28/**screenSize 1**/paletteMode 1/prio1，:141-167）+ 两块 tilemap buffer + `ChangeBgX/Y(…, BG_COORD_SET)` + `gSpriteCoordOffsetX/Y = 0` | :737-747 |
| 4 | **`gPaletteFade.bufferTransferDisabled = TRUE`**、`InitStandardTextBoxWindows()`、`InitTextBoxGfxAndPrinters()`、`Menu_LoadStdPalAt(BG_PLTT_ID(13))`、`LoadPalette(sOakSpeech_Background_Pals, BG_PLTT_ID(0))`、`LoadPalette(GetTextWindowPalette(2) + 15, BG_PLTT_ID(0))` | :748-755 |
| 5 | `sOakSpeechResources->textSpeed = GetTextSpeedSetting()`、`gTextFlags.canABSpeedUpPrint = TRUE`、`DecompressAndCopyTileDataToVram(1, sControlsGuide_PikachuIntro_Background_Tiles, 0, 0, 0)` | :756-763 |
| 6 | `if (FreeTempTileDataBuffersIfPossible()) return;` → `ClearDialogWindowAndFrame(WIN_INTRO_TEXTBOX, TRUE)`、`FillBgTilemapBufferRect_Palette0(1, 0, 0, 0, 32, 32)`、`CopyBgTilemapBufferToVram(1)` | :764-771 |
| 7 | `CreateTopBarWindowLoadPalette(0, 30, 0, 13, 0x1C4)`、BG1 的三条横带（`0xD00F` 0,0,30,2；`0xD002` 0,2,30,1；`0xD00E` 0,19,30,1）、`ControlsGuide_LoadPage1()`、**`bufferTransferDisabled = FALSE`**、`CreateTextCursorSprite(0, 230, 149, 0, 0)`、**`BlendPalettes(PALETTES_ALL, 16, RGB_BLACK)`** | :772-781 |
| 8/9 | switch 里没有这两格 —— 什么都不做，只 `gMain.state++` | :782 |
| 10 | `BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, RGB_BLACK)`、`SetGpuReg(DISPCNT, DISPCNT_MODE_0 \| OBJ_1D_MAP \| OBJ_ON)`、`ShowBg(0)`、`ShowBg(1)`、`SetVBlankCallback(VBlankCB_NewGameScene)`、`PlayBGM(MUS_NEW_GAME_INSTRUCT)`（= 323，include/constants/songs.h:331）、`gTasks[taskId].func = Task_ControlsGuide_HandleInput`、`gMain.state = 0`、**`return`**（不再 ++） | :782-792 |

### 2. 这段画面的三个关键事实

1. **VBlank 回调在 case 0 就卸了**（`SetVBlankCallback(NULL)`），要到 case 10 才装回来
   （`VBlankCB_NewGameScene`）—— 所以 case 0..9 期间**没有 `TransferPlttBuffer`**：调色板
   缓冲怎么改（case 4 装底色调色板、case 7 的 `BlendPalettes(ALL, 16)` 压黑）都**画不出来**。
2. **VRAM 在 case 0 就被清空**，屏幕上只剩"底色"：每个像素都是 BG 的 index 0，也就是
   `PLTT[0]`。于是这一段整屏只有**一个颜色**，而这个颜色是**上一屏留下的**：
   * 主菜单那条路（有存档）装过 `VBlankCB_MainMenu`，`StartNewGameScene` 写的
     `gPlttBufferFaded[0] = RGB_BLACK` 早就搬进 PAL RAM —— 底色是**黑**；
   * 无存档那条路菜单自己都没走到 `Task_WaitDma3AndFadeIn`（回调没装），`PLTT[0]` 还是
     CRY 那一拍白淡出留下的**陈旧白**（0x7FFF）—— 底色是**白**。
3. **主菜单那层压暗还在**：`BLDCNT` / `BLDY = 7` 是菜单写的，case 2 才清 0 —— 所以无存档
   那条路先看到的是白被压暗的 **(144,143,143)**（`darken()`：R 走 `a - (a*7)/16`、
   G/B 走 `floor(a*9/16)`）。

### 3. 量出来的帧序（无存档，逐帧单发；标签 = 累计帧数 - 2）

| 标签 | 整屏颜色 | 对应 |
|---|---|---|
| 1890-1894 | (144,143,143) | 主菜单的压暗 + 陈旧白（菜单 init 的 +2 起，含 case 0..2） |
| 1895-1907 | (255,255,255) | case 2 清了 `BLDCNT` 之后的白（case 3..10） |
| 1908-1909 | (0,0,0) | case 10 的 `SetVBlankCallback` → 第一次搬运（压黑的缓冲）→ 淡入的系数 16 |
| 1910-1925 | (0,8,24) → (0,123,198) | 从黑 8 步淡入 Controls Guide，每步 2 帧 |

由此定出两件事：**case 2 的帧 = 1894**（下一帧才是白）、**case 10 的帧 = 1907**（下一帧才
是黑）→ case 3..10 共 8 格占 13 帧 → 多出来的 **5 帧全在 case 6**（背景图的 LZ 解压，
`FreeTempTileDataBuffersIfPossible`）→ 端口里是 `NEW_GAME_TILE_COPY_FRAMES = 5`。

## 二、落地

`crates/firered-app/src/game.rs`：

* **`NewGameScene`**（新）：那 11 格，一格一帧（case 6 停 5 帧）。它只有三样状态要在画面上
  结账：`backdrop_buffered`（调色板缓冲里的 `PLTT[0]`，case 7 压黑）、`backdrop_shown`
  （PAL RAM 里、画在屏幕上的那份，case 10 的搬运才更新）、`darken_buffered/_shown`
  （上一屏留下的 `BLDY = 7`，case 2 清）。寄存器/调色板写在这一帧、下一帧才画出来 ——
  和 `title.rs` 的 `Visible`、`main_menu.rs` 的 `shown` 同一套约定。
* **`FireRedGame::new_game`**：菜单交棒之后、`intro` 之前的那个屏幕；`update` 里每帧走一格
  （case 10 办完的下一帧建 `IntroScene`），`draw` 就是 `fb.clear(底色 +/- 压暗)`。
* **`start_intro()`** 保留（旗标 + 名册那两件事照旧），末尾改成起 `NewGameScene`；
  新增 `start_intro_with_backdrop(colour)` 给菜单那条路用 —— 无存档传陈旧白、有存档传黑。
* **`IntroScene`** 多了 `guide_entry` / `guide_entry_shown` / `guide_entry_acc`：Controls
  Guide 那一屏的**入场淡入**（case 10 的 `BeginNormalPaletteFade(…, 0, 16, 0, RGB_BLACK)`），
  系数每两帧降 2、从 16 走到 0；屏幕上看到的那份慢一帧（`_shown`）。另外建它的时候把
  `guide_frames` 起在 3（`NEW_GAME_GUIDE_HEAD_START`）—— ROM 的文字光标与闪动时钟
  （`ControlsGuide_LoadPage1` / `CreateTextCursorSprite`）在 case 7 就走起来了，比 case 10
  的交棒早 3 帧。
* `firered-data`：补了 `MUS_NEW_GAME_INSTRUCT = 323`（sfx.rs）。

`crates/firered-app/src/main_menu.rs`：

* `palette_live()`（菜单的调色板缓冲这一帧有没有真被搬进 PAL RAM —— 交棒时决定"上一屏
  留下的底色"是哪一份）；
* `start_new_game_backdrop_black()`（`StartNewGameScene` 的 `gPlttBufferFaded[0] = RGB_BLACK`
  那两行：交棒那一帧画出来的菜单底色就是黑的）。

`crates/firered-app/src/title.rs`：

* 菜单交出 `MenuExit::NewGame` 时不再立刻把屏幕交给游戏：`StartNewGameScene` 只是换了回调，
  画面上的 VRAM/调色板是下一帧才变的 —— `menu_draw_until = 当前帧 + 1` 让**交棒那一帧和它
  的下帧**仍然画菜单（`draw` 里先看这个）。两帧之后才是 `NewGameScene` 的那一屏。

## 三、对照装置（`scripts/main_menu_compare.py` 新增 (d) 层）

`(d) handover`：**门控**，35 帧。走的是**无存档**那条路（另用一份没有 `.sav` 的 ROM 拷贝、
端口的 cwd 里也不放 `save.json`）：

* ROM 侧一发连拍（`wait 0; shot` —— `shot` 自己走一帧，所以一轮正好一帧），覆盖
  1885..1932；
* 端口侧一帧一次 CLI（`--boot --frames L --boot-input "1750:A"`）；
* 两边各自找自己的 **X**：白屏的第一帧（前面一帧还是 (144,143,143)）减 4 —— case 2 的
  `BLDCNT = 0` 写在 X+3、下一帧才是白，所以白屏第一帧 = X+4；
* 从 X 起逐帧比 35 帧，**排除下箭头光标那 10x12（16x16）的框**（见第五节），另外报数。

实测（2026-09-21，`--rom-sav /private/tmp/m851b/rom.sav`）：

| 项 | 数字 |
|---|---|
| `rom_x` / `ours_x` | **1891** / **1889**（端口早 2 帧 —— 就是 M851 记的"菜单 init 那 2 帧"，整条链一路带着） |
| 35 帧里最坏一帧的差 | **0 像素** |
| 光标框里的差（35 帧合计） | 593 像素（形状差，见第五节） |

也就是说：菜单那两帧的菜单 → 3 帧灰 → 12 帧白 → 2 帧黑 → 从黑 8 步淡入 Controls Guide，
这一段**与 ROM 逐帧一致**（端口整体早 2 帧）。

## 四、电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1276 passed / 0 failed / 8 ignored**（+1：`the_new_game_scene_runs_its_eleven_states`；另有三个旧测试加了 `skip_new_game_scene` —— 它们原来假设 `start_intro()` 之后 intro 立刻就在） |
| `cargo test -p firered-data --lib` | **311 passed** |
| `python3 scripts/boot_compare.py --output /tmp/boot-cmp-m852` | verdict: **pass**（54 帧全 0） |
| `python3 scripts/title_compare.py --output /tmp/title-cmp-m852` | verdict: **pass**（startup 层 51 帧全 0；settled 层按老规矩只报告） |
| `python3 scripts/main_menu_compare.py --output /tmp/m852-full --rom-sav /private/tmp/m851b/rom.sav` | verdict: **pass**（menu 两态各 0 像素；no_save 报告；**handover 35 帧 0 像素**） |
| `python3 scripts/content_regression.py` | **37/37 pass** |

## 五、还欠的 / 不能门控的

* **Controls Guide 那颗下箭头光标**：port 画的是**下箭头 tile 素材**
  （`assets/text_window/down_arrows.bin` 的第一格，128x16 里的 cell 0），原作那颗是**精灵**
  素材 —— `CreateTextCursorSprite` 走 `sSpriteSheets_TextCursor[0]` =
  `sDoubleArrowTiles1` = `graphics/fonts/down_arrow_3.4bpp`（src/text.c:52-56、:1316）。
  两张图都是下箭头、用同一个调色板，所以只差几像素（形状 + 上下各一格的相位）；M851-B 那次
  也比出过 51 px。这是 M593 那一层（开场电影的下箭头）留下的老账，**本切片没动**：
  `(d)` 层把它的 10x12 框排除掉（35 帧合计 593 px，`report.json` 里逐帧记着），等哪天补
  `down_arrow_3`/`down_arrow_4` 的素材时一起收。顺带记一条：`text_cursor_y2` 的相位可能
  也差了 1 帧（ROM 的 `sDelay = CURSOR_DELAY` 让 `y2` 在年龄 16 才第一次变成 1，port 的
  `- 17` 是年龄 17），但那颗精灵的**素材**不对，相位没法单独验，所以没改。
* **`MUS_NEW_GAME_INSTRUCT` 之外的声音**：case 10 只起 BGM，端口也没有别的 SE 调用点，
  对得上；Controls Guide 翻页时的 SE 不在本切片。
* **存档那条路的交棒**只走了代码路径（`palette_live()` → 黑底色），**没有逐帧对照**：
  `(d)` 层走的是无存档那条（菜单立刻执行）。带存档那条路的前两帧在 ROM 里还是"菜单那一屏
  + 黑色底色"，port 也照着画（`menu_draw_until` + `start_new_game_backdrop_black`），但
  没有量过。
* **`(d)` 层只看 35 帧**（X..X+34）：再往后是 Controls Guide 自己的安定画面与光标闪动，
  属于 M593-M614 那一层，`(b)` 层的老账（51 px）也在那儿。
