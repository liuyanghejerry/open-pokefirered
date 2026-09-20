# M839 — 标题屏启动：从黑屏到定妆的十拍淡入

## 缺口

开机链最后一幕在 M836 收尾后，`boot_compare` 的 54 帧全 0；1465 帧起那 2110 px
残差不是电影，是**标题屏自己的启动过程**：端口在 1458 帧交棒，之后画面一直黑，
而 ROM 的标题屏已经开始亮起来。本轮把这段启动按 `src/title_screen.c` 逐帧做出来。

## ROM 的做法（`CB2_InitTitleScreen` + `Task_TitleScreenMain`）

1. `CB2_InitTitleScreen` 三拍：清 VRAM/OAM/PLTT + `InitBgsFromTemplates`；五组
   调色板/图块/地图装载；等 `FreeTempTileDataBuffersIfPossible` 通过后
   `BlendPalettes(PALETTES_BG, 16, RGB_BLACK)`（**整屏从黑开始**）、建主任务与
   计时任务、换 callback、`m4aSongNumStart(MUS_TITLE)`。**第二拍要等一帧**——图块
   拷贝还在飞，这一帧加上去，端口的时间轴才对得上（ROM 第一张有内容的帧是 1465）。
2. `SetTitleScreenScene_Init`：关 BG0（logo 最后才回来）、开 BG1–BG3、装扫描线效果。
3. `SetTitleScreenScene_FlashSprite`：BG1 上一道逐扫描线的 lighten 亮带——峰值 16、
   两侧各减 1，`data[2]` 从 128 起每帧 -4（亮带每帧上移 4 行），越界后收摊。
   注意 `UpdateScanlineEffectRegBuffer` 先写 `buffer[y] = 16`，随后的循环又把它改写成
   15，所以屏幕上看到的峰值是 15（8 位 239），不是 16。
4. `SetTitleScreenScene_FadeIn` 的十拍：盒绘调色板（BG 槽 13）先
   `TintPalette_GrayScale2` 再 `BeginNormalPaletteFade(1 << 13, 9, 16, 0, RGB_BLACK)`；
   等淡入结束 → 等 36 帧 → `BlendPalettesGradually(1 << 13, -4, 1, 16, RGB(30,30,31))`
   一个来回 → 等 20 帧再来一个 → 等 20 帧走 `-3` 的第三趟 → 到位后建空精灵、
   `BlendPalettes` + `BeginNormalPaletteFade(palettes, 1, 16, 0, RGB(30,30,31))`、
   `ShowBg(0)`、盒绘调色板换回原色、再走 `(1, 15, 0)` → 最后进 RUN。
5. 淡入那段的**节奏**来自 `gPaletteFade` 本身：`UpdatePaletteFade` 每帧只走 BG/O​BJ
   一半，`y` 每两次调用才动 2；`delay` 那几拍再按住一段——所以屏幕上十一个帧才
   亮一档（1521、1532、…、1598），不是平滑渐变。端口照抄这套调用节奏而不是近似。

## 落地（端口）

- **素材**：`tools/firered-asset-converter` 加 `extract_title_box_art()` →
  `assets/title_box_art.bin`（240×160 一字节一像素：0 = BG1 透明，其余 = 该像素调色
  板项 `TintPalette_GrayScale2` 之后的 5 位灰 **+1**——层里三千多个不透明像素的灰
  正是 0，所以一个字节同时带遮罩和灰度）。图块、图块表、调色板都取自原作自己的
  `graphics/title_screen/firered/box_art_mon.{png,bin,pal}`，`Q_8_8` 权重与
  `sRoundedDownGrayscaleMap`（src/palette.c:70-79, 813-830）在抽取时就应用。
  淡入之后所有混合（`BlendPalette` 往 `RGB(30,30,31)`、软件淡入、发光带的
  扫描线 lighten）都只是这个灰的函数，所以一个字节够用。
- **`firered_app::title`**：
  - `BoxPalette`：`gPlttBufferUnfaded`/`gPlttBufferFaded` 里 BG 槽 13 那一份，
    按灰索引而不是按项索引（所有混合都只跟颜色有关）。`BlendPalette` 是读 unfaded
    写 faded——ROM 的 `BlendPalettes(1 << 14, 0, RGB_BLACK)` 那种"零系数混合"就是
    它把槽还原回去的写法。
  - `PaletteFade`：`gPaletteFade` 的 NORMAL_FADE，含 `objPaletteToggle` 与
    `delayCounter` 的调用节奏、以及结束时那四次 `IsSoftwarePaletteFadeFinishing`。
  - `Gradual`：`BlendPalettesGradually` 的任务（新任务当场跑一次，负 `delay` 变成
    `-delay + 1` 的步长）。
  - `Startup`：三拍 + `Scene::Init/FlashSprite/FadeIn/Run` 状态机、扫描线缓冲、
    `ShowBg(0)` 之后的"整幕淡入"（端口用定妆 plate 走同一个 fade；见下"还差的"）。
  - **一帧的滞后**：ROM 的写入落在一帧的 callback 里、下一帧才上屏（`VBlankCB` 的
    `TransferPlttBuffer`），所以 `Startup::visible` 存的是上一次 tick 的缓冲，
    `draw` 用它。启动阶段画的就是黑底 + BG1（发光带或盒绘本身）。
- **`--screenshot --boot --frames N`**：交棒之后继续跑标题，整条链统一按开机帧号
  寻址（`--title --frames M` 仍是标题自己的帧，0 是黑屏第一拍）。
- **`scripts/title_compare.py` 重写**：不再依赖 `/tmp/vo-shots/tt_0600.png`，参考帧
  自己抓（`--rom-boot`，默认 2200）；新增 startup 档，逐帧比 1465–1620 那一段，
  门限 0；settled 档九帧取中位数（跟 plate 同法），残差只报不判（余下的是余烬/斩击
  精灵的相位）。

## 验收：逐帧对 ROM

`python3 scripts/title_compare.py --output /tmp/title-cmp`：

- startup 档 28 帧全 0（1465、1470、1476、1480、1484、1488、1489、1500、1510、1520、
  1521、1526、1532、1537、1543、1548、1554、1559、1565、1570、1576、1581、1587、
  1592、1598、1603、1610、1620）；
- settled 档中位数 4533 px、单帧 5140 px，都是余烬/斩击的相位，门限外，只报。

`/tmp/m840` 的全窗口逐帧矩阵（`portdiff.py`，156 帧）：

| 窗口 | 改前 | 改后 |
|---|---|---|
| 1465–1620 | 总差 **300361 px**，32 帧全 0（其余是黑帧） | 总差 **0 px**，**156 帧全 0** |
| 1621–1642 | 端口仍黑 | **全 0**（淡入到位后的静置段） |
| 1643–1700 | — | 每帧 1968–21000 px，共 1124357 px |
| 1701–1730 | — | 共 613447 px（整幕淡入的近似） |
| 1730 之后 | 端口仍黑 | 4000–5700 px/帧 = 余烬相位（改前是整屏差） |

`cargo test -p firered-app --lib`：**1250 passed, 0 failed**（新增两条：启动的
节拍与闪光帧的像素）。
`python3 scripts/boot_compare.py --output /tmp/boot-cmp-m840`：54 帧全 0，
`verdict: pass`（1458 帧也在内——启动第一帧必须仍是黑）。

## 量出来的锚点（开机帧）

| 帧 | 内容 |
|---|---|
| 1458 | 交棒（`CB2_InitTitleScreen`），屏幕仍是电影最后一帧的黑 |
| 1459–1462 | 三拍 + 等拷贝那一帧，全黑 |
| 1463 | `BlendPalettes(PALETTES_BG, 16, RGB_BLACK)`、建任务、`MUS_TITLE` |
| 1464 | `SetTitleScreenScene_Init` → FLASHSPRITE |
| **1465** | 发光带第一帧：中心 128，行 15 的亮值 239 |
| 1466–1488 | 亮带每帧上移 4 行；1488 是最后一帧有像素（中心 36，只剩 49/50 两行） |
| 1489–1520 | 全黑（亮带已出屏、淡入还没走） |
| 1521、1532、…、1598 | 淡入的八档：`y` = 14、12、…、0（盒绘灰逐档 1/16 亮起来） |
| 1599–1641 | 灰到顶后的静置（36 帧等待在其中） |
| 1642–1690 | 三趟 sweep（`BlendPalettesGradually` 的 1→16→0 循环）+ 窗口扫过 |
| 1690 | `ShowBg(0)` + 整幕淡入（逐槽）+ 盒绘换回原色 |
| 1726 | `TITLESCREENSCENE_RUN`（端口这一帧开始画定妆 plate） |

# M841 — 标题屏启动（续）：窗口扫过、四层合成与逐槽淡入

## 缺口

M839 之后 1465–1620 已经全 0，但 1643 起还是每帧差 2000–21000 px：`FadeIn` 第三拍
起 `Task_TitleScreen_SlideWin0` 用一个窗口把 **BG2（PRESS START 与 © 行，槽 15）**
和 **BG3（青底与红条，槽 14）** 扫出来，端口那时只画 BG1（盒绘）。

## ROM 的做法

- `Task_TitleScreen_SlideWin0`（src/title_screen.c:756-812）：`WIN0` 是整屏高的一条
  横带，`WININ = WIN0_ALL`；`WINOUT` 决定窗外还看得见哪几层。
  0 拍 `WINOUT = BG0|BG1|BG2`（不含 BG3）→ 1 拍窗口右缘每帧 +24 px 长到 240 →
  2 拍等 10 帧 → 3 拍 `WINOUT = BG0|BG1|BG3`（不含 BG2）、窗口挪到右缘、BG2 的槽
  用零系数混合还原 → 4 拍窗口左缘每帧 -24 px 走回 0，同时 BG2 跟着左移
  （`ChangeBgX(2, …, 0)`，**op 0 = `BG_COORD_SET`**，见 include/bg.h:42-46：每拍
  把寄存器**置成**窗口左缘的负值，不是累加）→ 5 拍关掉 `DISPCNT` 的 WIN0。
- `SetTitleScreenScene_Init` 里 `HideBg(0)`：BG0（logo）在第八拍 `ShowBg(0)` 之前
  **不画**——它的遮罩那一片是青底露出来的地方，不画才对。
- 第八拍是**逐槽**的：槽 0–12（logo）`BlendPalettes(16, RGB(30,30,31))` 之后
  `BeginNormalPaletteFade(…, 1, 16, 0, RGB(30,30,31))`；槽 13（盒绘）换回原色后
  自己的 `BlendPalettesGradually(1<<13, 1, 15, 0, …)`；槽 14/15 早亮着、不再动。

## 素材（`convert.py::extract_title_layers` → `assets/`）

四层各一张 256×160 的索引图（0 = 透明）+ 各自的调色板：

| 文件 | 层 | 槽 | 来源 |
|---|---|---|---|
| `title_box_art.bin` / `title_box_pal.bin` | BG1 盒绘 | 13 | `firered/box_art_mon.{png,bin,pal}` |
| `title_copy_art.bin` | BG2 © 行 + PRESS START | 15 | `copyright_press_start.{png,bin}` |
| `title_field_art.bin` | BG3 边框（青底/黑/红条） | 14 | `firered/border_bg.bin` 图块表 + **ROM 的图块** |
| `title_logo_art.bin` / `title_logo_pal.bin` | BG0 wordmark | 0–12 | `firered/game_title_logo.{png,bin,pal}` |

两处**参考仓的素材是错的**，用别处的真值补上了：

1. `border_bg.png` 是一张过期的灰度图（它给的是索引 4/9），而 ROM 自己的
   `border_bg.4bpp.lz`（零售卡带 offset 3929484）里四个图块是 15 / 6 / 6+11 / 11
   —— 也就是红条、黑框、青底。索引写在 `BORDER_TILE_INDICES` 里，图块表
   （`firered/border_bg.bin`）与 ROM 的逐字节相同，所以只换图块即可。
2. `copyright_press_start.4bpp.lz`（offset 15392948）的字节与参考仓 PNG 的打包顺序
   不同（索引直方图、图块表都一致，渲染也对），端口用参考仓那份 —— 两者在成片里
   等价，验证见下。

盒绘那一层的**索引**现在是原文，`TintPalette_GrayScale2` 挪回端口在第八拍前的那
一帧真跑（原来是把灰度预烤进素材）；这样第八拍换回原色时端口也有原色可用。

## 端口

- `SlideWin0`：`Task_TitleScreen_SlideWin0` 的五个状态、`WINOUT` 的层位、`WIN0` 的
  左右缘与 BG2 的横移寄存器（**SET 语义**）。
- `Startup::draw`：按 BG 优先级从低到高合成四层——BG3 边框、BG2（按窗口与横移取
  像素）、BG1 盒绘（闪光带或自己的调色板）、BG0 logo（黑色直到第八拍，之后
  `blend(logo_pal[i], RGB(30,30,31), y)`）——窗口决定 BG2/BG3 在哪儿可见，
  `HideBg(0)` 决定 logo 画不画。
- `PaletteFade` 现在按**选择位**分派：`1 << 13` 走盒绘那一槽，`0x1FFF` 记下 logo
  的 `y`；槽 14/15 是"亮/不亮"两个布尔（零系数混合 = 还原）。
- 第八拍的 `BlendPalettesGradually` 也在创建那一帧跑一次体（ROM 的
  `BlendPalettesGradually` 结尾就调 `func(taskId)`）。

## 验收：逐帧对 ROM

`/tmp/m840` 的 `portdiff.py`（156 帧的窗口），boot 1643–1740：

| 窗口 | 改前（M839 的构建） | 改后 |
|---|---|---|
| 1643–1730 | 总差 **1737804 px**，只有 1621–1642 是 0 | 总差 **18312 px**，**98 帧里 83 帧全 0** |
| 1643–1692 | 每帧 1968–21000 px | **全 0** |
| 1693 | — | 5969 px（见下） |
| 1694–1726 | — | **全 0**（含逐槽淡入与整幕淡入） |
| 1727–1740 | 4000 px/帧（余烬相位） | 224–1433 px/帧（余烬相位） |

`python3 scripts/title_compare.py --output /tmp/title-cmp-m841`：startup 档 **54 帧
全 0**（1465–1726，含整个窗口扫过），settled 档中位数 2324 / 单帧 2462 px（余烬与
斩击的相位，只报不判），`verdict: pass`。
`python3 scripts/boot_compare.py --output /tmp/boot-cmp-m841`：54 帧全 0，pass。
`cargo test -p firered-app --lib`：**1250 passed, 0 failed**（两条标题测试：启动节拍
含窗口时间线，以及逐帧画出来的像素）。

## 量出来的锚点（开机帧，端口与 ROM 逐帧一致）

| 帧 | 内容 |
|---|---|
| 1642 | 窗口建立（`WIN0H = [0,0)`），BG3 的槽还原 |
| 1643–1652 | 窗口右缘 24 px/帧长到 240，青底逐帧露出来（1968、3936、…、16116 px） |
| 1653–1662 | 窗口全开，等 10 帧 |
| 1663 | `WINOUT` 去掉 BG2、窗口挪到右缘、BG2 槽还原、BG2 置到 -240 px |
| 1664–1673 | 窗口左缘 216→0，BG2 跟着走：© 行从右边滑进来 |
| 1674 | 关掉 WIN0（之后各层全开） |
| 1690–1694 | 第八拍：整幕淡入 + `ShowBg(0)` + 盒绘原色 |
| 1726 | `TITLESCREENSCENE_RUN`（端口这一帧开始画定妆 plate） |

## 还差的（下一轮）

1. **1693 那一帧（5969 px）**：第三趟 sweep 的最后一档（系数 16）在 ROM 上是 1693
   可见、端口晚一帧（1694）。两边的其余各档（1691 = 57、1692 = 123）都对得上，所以
   是这一趟 `BlendPalettesGradually` 的相位差一帧，不是调色板算错 —— 下一轮按
   "第三趟的第一拍落在哪一帧"量一次再改。
2. **余烬/斩击精灵**：`Task_FlameSpawner` 与 `SpriteCallback_Slash` 的相位，1727
   起每帧 200–1400 px（随时间增长）。端口 RNG 种子与调用顺序都跟 ROM 一致、RUN
   帧也对齐了，但实测对不上：先量"第一粒余烬出现在哪一帧"（两边都数），再决定是
   相位、坐标还是绘制顺序的差。
3. **计时任务与 RESTART/CRY 分支**：`Task_TitleScreenTimer`（2700 帧后重开）没做；
   ROM 里 A/START 是先进 CRY 再进主菜单，端口仍是自己的 CONTINUE/NEW GAME 页。
