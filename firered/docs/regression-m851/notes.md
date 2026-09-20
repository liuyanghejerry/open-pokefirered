# M851-A — 标题屏按 A 之后那一拍（`TITLESCREENSCENE_CRY`）+ 真正的主菜单（`CB2_InitMainMenu`）

## 缺口

标题屏安定的那条路（开机 → 版权页 → GF 幕 → 开场电影 → 标题屏启动）已经逐帧零像素差，
但**按 A/START 之后**的那段还是手搓的：

* `TitleScreen::new()` 里放了一句喷火龙的叫喊（注释引的正是 `SetTitleScreenScene_Cry` 的
  case 0 那几行，但位置不对）；
* 按 A 之后直接 `blit_rgba` 贴一张**烤成整页位图**的菜单（`assets/title_menu_continue.bin`
  / `title_menu_new.bin`）：没有光标带变暗、没有 `WIN0` 跟着光标走、CONTINUE 的四行摘要
  也不是现算的；
* 没有存档时按 A 直接 `start_intro()`，原作其实**也**要先演 CRY 那一拍（叫喊 + 90 帧 +
  白淡出），之后主菜单只闪一下（`MAIN_MENU_NEWGAME` 那一支一帧都不显示）就开新游戏。

这一轮把 `src/title_screen.c:708-745` 与 `src/main_menu.c`（788 行）整条按源码重建，
并给抓帧装置加了一个 `--boot-input`。

## 一、ROM 的形状

### 1. CRY 那一拍（`SetTitleScreenScene_Cry`，src/title_screen.c:708-745）

`SetTitleScreenScene_Run` 的 case 1（:647-653）里 `JOY_NEW(A_BUTTON | START_BUTTON)` →
`SetTitleScreenScene(data, TITLESCREENSCENE_CRY)`（那一格是 `if/else` 链，所以"启动幕里被
A 跳过"的那一下**不会**顺手把 CRY 也点了）。CRY 自己的三格：

| state | 做什么 | 行号 |
|---|---|---|
| 0 | 等 `!gPaletteFade.active` → `PlayCry_Normal(TITLE_SPECIES, 0)`（`TITLE_SPECIES` = `SPECIES_CHARIZARD`）→ `DeactivateSlashSprite(tSlashSpriteId)` → `data[2] = 0` → `tState++` | :710-719 |
| 1 | `data[2]` 数到 **90**，再等 `!IsSlashSpriteDeactivated` → `BeginNormalPaletteFade(PALETTES_ALL & ~(1 << 0x1C) & ~(1 << 0x1D) & ~(1 << 0x1E) & ~(1 << 0x1F), 0, 0, 16, RGB_WHITE)` + `SignalEndTitleScreenPaletteSomethingTask()` + `FadeOutBGM(4)` | :720-727 |
| 2 | 等淡出结束 → `SeedRngAndSetTrainerId` … `LoadGameSave(SAVE_NORMAL)`（`SAVE_STATUS_EMPTY/INVALID` 再 `Sav2_ClearSetDefault()`）→ `SetMainCallback2(CB2_InitMainMenu)` | :728-745 |

两个容易读错的地方：

* **`IsSlashSpriteDeactivated` 是反的**（:1262-1268）：它返回 `gSprites[id].sState ^ 2`，也就是
  `sState != 2` 时为真。CRY 那句 `else if (!IsSlashSpriteDeactivated(...))` 要的才是
  "sState == 2"，即**精灵已经停用**。port 用直白的 `sSlashDeactivate` + `state == 2` 表达，
  注释里写明了这一层双重否定。
* **`SpriteCallback_Slash` 的停用分两处**（:1270-1310）：停在第 0 格（计时等着）时下一次回调
  当场 `invisible = TRUE; sState = 2`；正在扫（第 1 格）时要等飞出屏幕右边才停。而且 case 0 里
  设完 `sState = 2` **没有 break**，下面的 `sTimer--` 照样走（原样照抄）。
* **白淡出把整个 `PALETTES_ALL` 往白里混**（只排除 OBJ 槽 12-15），所以标题屏的每一层——框、
  版权行、盒绘、logo，连火焰精灵的 OBJ 调色板——都一起变白。`BlendPalette` 在 **5bit 域**里
  算，所以 port 是"每个像素先按 5bit 混、再展开"。

### 2. 主菜单（`CB2_InitMainMenu` → `CB2_MainMenu`，src/main_menu.c）

这一屏是**纯 BG0**：`sBgTemplate` 只有一个 BG0（charBase 0 / mapBase 30 / priority 0，
:130-137）。窗口框（玩家在 OPTION 里挑的 user frame）和窗口里的字都画在这条 BG0 上，
`WIN0` 是光标所在的那条横带。任务链（每帧一步）：

| 帧 | 任务函数 | 做什么 |
|---|---|---|
| N | `MainMenuGpuInit`（:166-214） | 清 DISPCNT/BG0-2、清 VRAM/OAM/PLTT（**`PLTT + 2` 起，第 0 项留着**）、`InitWindows`、`LoadPalette(sBg_Pal, BG_PLTT_ID(0))` + `LoadPalette(sTextbox_Pal, BG_PLTT_ID(15))`、`DISPCNT = OBJ_1D_MAP \| OBJ_ON \| WIN0_ON`、`tCursorPos = 0`、建任务 |
| N+1 | `Task_SetWin0BldRegsAndCheckSaveFile`（:221-277） | `WIN0H/WIN0V = 0`、`WININ = 0x0001`、`WINOUT = 0x0021`、`BLDCNT = TGT1_(BG0..BG3\|OBJ\|BD) \| DARKEN`、`BLDALPHA = 0`、**`BLDY = 7`**；`LoadUserFrameToBg(0)`；按 `gSaveFileStatus` 分流：存档 OK → MYSTERYGIFT/CONTINUE，空存档 → NEWGAME，损坏/无 flash → std 框 + 错误窗 |
| N+2 | `Task_SetWin0BldRegsNoSaveFileCheck`（:306-323） | 再写同一组寄存器；`tMenuType == NEWGAME` 就把任务接到 `Task_ExecuteMainMenuSelection`（**一帧菜单都不显示**），否则接 `Task_WaitFadeAndPrintMainMenuText` |
| N+3 | `Task_PrintMainMenuText`（:332-392，由上一拍当场调用） | 再写寄存器；`BG_PLTT_ID(15) + 1` 换成性别色（男 `RGB(4,16,31)` / 女 `RGB(31,3,21)`）；`FillWindowPixelBuffer(PIXEL_FILL(10))` + `AddTextPrinterParameterized3(…, FONT_NORMAL, …)` + `MainMenu_DrawWindow` + `PutWindowTilemap` + `CopyWindowToVram` |
| N+4 | `Task_WaitDma3AndFadeIn`（:393-402） | `WaitDma3Request(-1) != -1`（拷贝在下一个 VBlank 落地，所以只停一帧）→ `BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0xFFFF)`（**从白淡入**）+ `ShowBg(0)` + `SetVBlankCallback(VBlankCB_MainMenu)` |
| N+5 | `Task_UpdateVisualSelection`（:404-408）→ `MoveWindowByMenuTypeAndCursorPos`（:534-566） | `WIN0H = WIN_RANGE(18, 222)`；`WIN0V` 由菜单类型 + `tCursorPos` 定，写进去的是 `(top + (2 << 8)) \| (bot - 2)` |
| N+6… | `Task_HandleMenuInput`（:410-416）→ `HandleMenuInput`（:568-597） | A → `SE_SELECT` + 淡黑 + `Task_ExecuteMainMenuSelection`；B → `SE_SELECT` + 淡黑 + `WIN0H/WIN0V` 复位成全屏 + `Task_ReturnToTileScreen`（:525-532，淡完 `CB2_InitTitleScreen`）；UP/DOWN 改 `tCursorPos` 并回 `Task_UpdateVisualSelection` |

`MainMenu_DrawWindow`（:691-772）的两个坑：上边那块 tile（0x1B2）是按
`FillBgTilemapBufferRect(…, width, height, 2)` **按窗口整高**铺的（height 传的是窗口的高），
随后被 `PutWindowTilemap` 盖掉中间；`MainMenu_EraseWindow`（:774-788）的宽高传的是
`tilemapLeft + width + 1` / `tilemapTop + height + 1`，于是从 (2,14) 铺 28x20 并**绕回**第 0、1
行（那些格子是 tile 0 = 透明像素，画面上什么都不改）。

## 二、量出来的（真机）

抓帧装置：`tools/mgba/visual.lua` 的 `wait/tap/shot`（`shot` 自己走一帧，所以**帧号 = 累计
帧数 - 2**；端口那边同一个标签就是 `--boot --frames N`）。驱动一律 `wait F; tap A; …`。

### 1. 白淡出的节拍（无存档，逐帧扫）

`scripts/main_menu_compare.py` 的 (c) 层把这一段变成了可复跑的记录：先用 2 帧栅格扫一遍
（`wait 1; shot` 对，`shot` 自己走一帧，所以每轮前进 2 帧），把栅格的第一格前后再逐帧单发
（每个标签单独跑一次 mGBA，标签才是精确的）。**实测（2026-09-21）**：

| 灰阶（`BlendPalette(0, RGB_WHITE, y)` 的 8bit 展开） | ROM 第一次出现 | 端口第一次出现 |
|---|---|---|
| 24（y = 2） | **1849** | **1844** |
| 57（y = 4） | 1851 | 1846 |
| 90 / 123 / 156 / 189 / 222（y = 6…14） | 1853 / 1855 / 1857 / 1859 / 1861 / 1863 | 1848 / 1850 / 1852 / 1854 / 1856 / 1858 |
| 255（y = 16，全白） | 1863 | 1858 |

两边的**格间隔都是 2 帧**（`rom_intervals` / `ours_intervals` 都是 `[2]*7`），
**起跳差是端口早 5 帧**（`port_early_by_exact = -5`）。

按 A 的标签是 1750（`tap A` 里按住 A 的那一帧），于是：

* **端口 94 帧**（1844 - 1750）—— 正是源码的算法：case 0 一帧 + 90 帧计数 = 起跳在
  1750 + 92 = 1842，`BeginNormalPaletteFade` 自己走的第一步是系数 0（画面上不动），
  第一格（系数 2）落在 1844；
* **ROM 99 帧**（1849 - 1750）—— 比源码的算法多 5 帧。这 5 帧没能定位：不是
  `IsSlashSpriteDeactivated` 那一支（按键时斩击精灵停在 x = -32、`data[2]` 数满时它早就
  是 `sState = 2` 了），也不是 `gPaletteFade` 的 delay（那条路 CRY 传的就是 0）。

所以白淡出这一段端口比 ROM 早 5 帧，如实记在第六节；端口没有为了对齐去改代码
（M851-B 只做脚本化）。

> M851-A 的笔记里这条写的是"早 2 帧"，那是被 drift 过的帧号骗了：当时的表按"文件名 =
> 标签"读的，而每轮 `wait 1; shot` 实际前进 2 帧、标签每轮只 +1，所以越到后面偏得越多。
> 现在的数字由脚本从 mGBA 自己的 `f=<累计帧数>` 日志推标签（标签 = 累计帧数 - 2），
> 并且第一格用逐帧单发复核过。

### 2. 主菜单的画面（带存档，`rom.sav` 是驱到卧室里存的那一份：PLAYER "AAAAAAA"、TIME 0:01）

* 逐像素对照由 `scripts/main_menu_compare.py` 的 (b) 层做（存档字段是从 `.sav` 里读出来
  再写进端口格式的 `save.json` 的，见第四节）：CONTINUE 那一态 **差 0 像素**，
  光标 DOWN 到 NEW GAME 那一态也 **差 0 像素**；
* 早先手工比过一次，那时给的 `save.json` 是 "RED" / 0:00、ROM 是 "AAAAAAA" / 0:01，
  两行摘要的内容自然不同 —— 现在名字/时间都是从 `.sav` 里读出来的，所以整屏可比。

### 3. 不建模的那段白屏

`LoadGameSave(SAVE_NORMAL)` 在 ROM 里是按扇区扫 flash 的（读 4KB、验签名、算校验和），这一段
是**几帧的白屏**（`SetMainCallback2(CB2_InitMainMenu)` 要等它回来）。量出来的长度：

| 存档 | 白屏长度 | 量法 |
|---|---|---|
| 空存档（flash 全 0xFF） | **22 帧** | 白淡出走完（1863）到主菜单第一帧的暗屏（1890） |
| 有效存档 | **30 帧** | 同一段（带存档时整条链再晚几帧） |

port 读 `save.json` 是瞬时的，这两段留白用实测常数补上
（`SAVE_LOAD_FRAMES_EMPTY` / `SAVE_LOAD_FRAMES_OK`）。补完之后无存档那条路的
"亮 → 暗屏 → 开新游戏"落点和 ROM 对上：菜单那一屏（陈旧白被 `BLDY 7` 压暗成
`(144,143,143)`）的**第一帧 ROM 是 1890、端口是 1888**（`main_menu_compare.py` 的
`rom_menu_first_grey` / `ours_menu_first_grey`）。

## 三、落地

1. **`crates/firered-app/src/title.rs`**
   * `CryScene`：CRY 那一拍的三格状态机（叫喊在 case 0、`data[2]` 数 90、斩击停用、
     白淡出 16 步、`LoadGameSave` 的留白、`CB2_InitMainMenu` 的交接）；
   * `TitleScreen::new()` 里那句叫喊**删掉**（挪进 CRY 的 case 0）；
   * `Slash` 补上 `sDeactivate` 与 `sState = 2` 的两支；
   * 运行场景的输入：`JOY_NEW(A | START)` 进 CRY（并且挡住"被跳过吃掉"的那一帧，对齐原作的
     `if/else`）；CRY / 菜单期间标题屏自己的输入不再受理；
   * `Startup::draw` 多了 `Visible::cry_y`：白淡出按 **5bit** 混在每层展开之前（含火焰精灵
     像素——精灵调色板同样在 `PALETTES_ALL` 里），系数 0 时不改变原来那条路径一个像素；
   * `restart_title()`：菜单按 B 回来的 `CB2_InitTitleScreen`（`Startup` 重来、余烬/斩击/
     PRESS START 全清、`TitleScreen_srand(…, 30840)`）。
2. **`crates/firered-app/src/main_menu.rs`（新）**：按 ROM 的做法存 **tilemap + char 数据**
   （窗口就是 `CopyWindowToVram` 进 char 数据的像素缓冲），`FONT_NORMAL` 的打印机
   （letterSpacing：`RenderText` **只给日文**加，英文每字前进字形自己的宽度，
   src/text.c:840-856 —— 和 `game.rs` 的对话框一个算法）、`MainMenu_DrawWindow` /
   `PutWindowTilemap` / `MainMenu_EraseWindow`、`PrintContinueStats` 的四行、
   `MoveWindowByMenuTypeAndCursorPos`、`HandleMenuInput` 的三个出口（CONTINUE 把存档交给
   `FireRedGame::load_save`；NEW GAME 走 `start_intro`；B 回标题屏）。
3. **`--boot-input "1750:A,2060:DOWN,2120:A"`**（`crates/firered-app/src/main.rs`）：
   开机帧到点就"点一下"（按住一帧、下一帧松开 = `JOY_NEW`），同帧多键用 `+` 连；
   解析失败按 CLI 的老规矩报错退出。
4. **删掉** `assets/title_menu_continue.bin` / `title_menu_new.bin`（整页位图那两张，
   全仓 grep 后确认没有别的引用）。
5. **压暗的算法**（`title::darken`）：`BLDCNT_EFFECT_DARKEN` 的 `BLDY = 7` 三个通道**不一样**
   —— R 是 `a - (a*7)/16`、G/B 是 `floor(a*9/16)`（mGBA `_darken` 在 32bit `mColor` 分支里
   G/B 先把通道抬到高位再整除，src/gba/renderers/software-private.h:250-273）。整屏白因此是
   **(144,143,143)**、`(140,140,206)` 是 **(79,78,115)** —— 这两条是拿 ROM 的像素反推出来的，
   端口主菜单与 ROM 的 0 差就是它的验收。**窗口的横竖范围都是左闭右开**：`WIN_RANGE(18, 222)`
   只盖到 x = 221、`(top + 2, bot - 2)` 只盖到 y = bot - 3（ROM 的 x = 222 与 y = 94 那一列/
   行是暗的）。

## 四、对照结果

对照跑在 **`scripts/main_menu_compare.py`** 里（M851-B 把 M851-A 那次临时目录里的实验
脚本化了）。三层：

```
python3 scripts/main_menu_compare.py --output /tmp/m851-menu
python3 scripts/main_menu_compare.py --output /tmp/m851-menu \
    --rom-sav /private/tmp/m851b/rom.sav     # 用现成的 .sav，跳过 setup 驱动
```

(a) setup：在 `--output` 里放一份**隔离的 ROM 拷贝**（`assets/` 那份只读，`.sav` 也只落在
拷贝旁边），驱"开机 → 开场 → 卧室 → START → SAVE → YES"，把 mGBA 写出的 `<rom>.sav` 缓存成
`--output/rom_fixture.sav`；`--rom-sav PATH` 给了就直接用那份、跳过驱动，同一目录重跑吃缓存
（`--force-setup` 可以强制重驱）。存档字段（名字 / 时间 / 图鉴 / 徽章 / 性别 / 窗口框类型）
是**从 `.sav` 里读出来的**（flash 扇区 `id` 0 的 `SaveBlock2` + `id` 1..4 拼起来的
`SaveBlock1`，旗标区 +0xEE0，一位一个旗标；名字走 `assets/font/charmap.json` 解码 —— 存档里
是游戏自己的字符码，'A' = 0xBB 不是 ASCII），再写成端口格式的 `save.json`，不写死。
setup 拿不到有效存档就报错退出（不静默跳过门控）。
(b) menu：**门控 0 像素**，两态各出一张 `cmp_main_menu_{continue,new_game}.png`
（ROM | 端口 | 热区）。
(c) no_save：**报告，不门控** —— 白淡出每一格的帧号（2 帧栅格 + 逐帧单发复核）。

实跑（`--rom-sav /private/tmp/m851b/rom.sav`，2026-09-21，`report.json` 在输出目录）：

| 层 | 数字 |
|---|---|
| setup | `source: cli:…/rom.sav`；PLAYER "AAAAAAA" / 0:01 / 无 POKéDEX / 0 徽章 / 窗口框 TYPE 1；扇区 0..13 的 counter 都是 1 |
| menu CONTINUE | ROM 标签 1952 ↔ 端口 `--boot --frames 1952 --boot-input "1750:A"` → **0 像素** |
| menu NEW GAME（光标 DOWN） | ROM 标签 1995 ↔ 端口 `--boot --frames 1995 --boot-input "1750:A,1950:DOWN"` → **0 像素** |
| no_save（报告） | 白淡出：ROM 1849/1851/…/1863、端口 1844/1846/…/1858 → **端口早 5 帧**；两边的格间隔都是 **2 帧**；菜单第一帧（陈旧白被压暗那一屏）ROM **1890** / 端口 **1888** |
| 不带 `--rom-sav` 的整跑（现场驱存档） | 40 s，三层同上（`source: drive`，驱出来的存档字段与缓存那份一致） |

> 主菜单那两态是**整帧**比的（不是取窗口），量化到 5bit 后逐像素；两态都落在安定期里，
> 所以标签取 ROM 的那两个也照样对得上（安定期里相邻帧本来就一样）。

## 五、电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1275 passed / 0 failed / 8 ignored**（+8：`the_cry_beat_plays_between_the_title_and_the_menu`、`the_slash_deactivates_wherever_it_stands`、`b_from_the_menu_restarts_the_title_startup`，以及 `main_menu` 的五个——光标带四个取值 / 压暗只走带外 / 四条摘要 / 空存档跳过菜单 / A 与 B 两个出口） |
| `cargo test -p firered-data --lib` | **311 passed** |
| `python3 scripts/boot_compare.py --output /tmp/boot-cmp-m851` | verdict: **pass**（54 帧全 0） |
| `python3 scripts/title_compare.py --output /tmp/title-cmp-m851` | verdict: **pass**（startup 层 51 帧全 0；settled 层按老规矩只报告） |
| `python3 scripts/main_menu_compare.py --output /tmp/m851-menu` | **verdict: pass**（CONTINUE 与 NEW GAME 两态各 0 像素；白淡出那段只报告） |
| `python3 scripts/content_regression.py` | **37/37 pass** |
| `python3 scripts/playthrough_frlg.py` | **13/13**（467 场战斗 / 6 次白屏 / 497.9s，与 M850 的基线一致） |

> `title_compare.py` 的 startup 层门控到开机帧 1726（RUN 场景那一帧），而**叫喊挪走之后
> 端口在标题屏上按 A 之前不再叫**——这是忠于原作的（原作只在 CRY 的 case 0 播）。
> 该比较器只看像素，所以没有因此变红（实测 pass）。

## 六、还欠的

* **白淡出起跳的那 5 帧**：ROM 从"按键"到"第一格白"是 99 帧，源码的算法给 94
  （case 0 一帧 + 90 帧计数 + `BeginNormalPaletteFade` 的一步 = 按键 + 92 起跳，
  第一格在 +94）—— 端口实现的正是 94（`port_early_by_exact = -5`，
  `main_menu_compare.py` 的 (c) 层复核）。差的 5 帧没定位到（不是斩击精灵那一支、
  不是 `gPaletteFade` 的 delay）。菜单那两屏的安定帧不受影响（0 像素），
  菜单第一帧的落点也只差 2 帧（ROM 1890 / 端口 1888）。
* **错误支路**：`SAVE_STATUS_INVALID` / `SAVE_STATUS_ERROR`（损坏 / 没插 flash）里原作要
  `SetStdFrame0OnBg(0)` 把 std 框装进 BG 的 char 数据、再 `PrintMessageOnWindow4` 弹一行错误
  文字等 A（:246-274、:279-304）。port 现在只把这一档折进"NEWGAME"（不弹窗、装 std 框那一步
  留了个空壳），MYSTERY GIFT 那条支路（`:370-388`，`IsWirelessAdapterConnected` 与找不到适配器
  时的 `Task_MysteryGiftError`）也没做。
* **菜单之后的"新游戏"**：ROM 的 `StartNewGameScene()` 之后还有一段白 + 一帧黑，才进开场
  电影的第一格（无存档那条路逐帧量出来：主菜单那屏的暗 1890-1894、白 1895-1908、黑 1909、
  蓝的渐亮 1911-1921，到 (0,123,198) 约 1924）。port 的 `start_intro()` 1889 起就直接是
  开场电影的满亮度画面（灰只有 1888 那一帧）。这一段的账记在新游戏/开场电影那一层，
  本切片没动 —— `main_menu_compare.py` 的 (c) 层只报到"菜单第一帧"（1890 / 1888）为止。
* **`Task_ReturnToTileScreen` 之后的重启**只测了单测（`b_from_the_menu_restarts_the_title_startup`），
  没做跨屏的逐帧对照：`main_menu_compare.py` 只管"菜单两态"与"白淡出那段"，没有抓
  "菜单 → 标题屏启动（第二遍）"的帧。`title_compare.py` 也只跑第一遍。
* `main_menu_compare.py` 的 (b) 层比的是**整帧**，没有像 `field_move_compare.py` 那样
  拆成"主体线 / 排除区"；等哪天菜单上出现动的东西（Mystery Gift 那条支路）再说。
* 主菜单的**音效**（`PlaySE(SE_SELECT)`）还是没接：端口这一屏没有 SE 通道的调用点，
   只做了画面的账。
