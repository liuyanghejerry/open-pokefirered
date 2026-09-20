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

# M842 — 余烬场的层位与 1693 那一帧

## 一、余烬（`Task_FlameSpawner` 的场）——先量再改

1. **量"第一粒余烬落在哪一帧"**：用逐帧差分（第 N 帧 vs 第 N−1 帧的非零像素数）。
   ROM 第一次动在 **1727**（224 px，之后 192、113、282…），端口那时是 **0**——
   也就是端口那一屏是**冻结的**：`TitleScreen` 交棒后 `startup.tick` 不再跑，
   `visible.run` 永远停在 false，于是 `settled()` 一直是 false，画的是
   `startup.draw` 的启动合成（没有余烬）。**这是 M841 引入的 bug**，本轮修掉：
   `settled()` 改读实时 `run`。
2. **OBJ 的层位**：`sOamData_FlameOrLeaf.priority = 3`（src/title_screen.c:96-103），
   而 BG 优先级是 BG0=0、BG1=1、BG2=2、BG3=3 —— 同优先级时 OBJ 赢。所以 ROM 的
   余烬**盖住边框（BG3）与背景，被 BG2/BG1/BG0 挡住**：成片里焰苗只从 © 行那条
   黑带之**上**（y ≤ 111）露出来，边界正好是 BG2 图块表在全透明/全不透明之间
   的那一行（`title_copy_art.bin` 的遮罩在 y ≤ 111 全 0、y ≥ 112 全 240）。
   端口原来把余烬画在**所有东西之上**，于是 1727 起每帧差 1844 px 起步。修法：
   `Startup::draw` 收一份 `embers: &[Option<Rgba>]` 的层，按 BG3 → OBJ → BG2 →
   BG1 → BG0 的顺序合成。
3. **OBJ 的一帧滞后**：ROM 的 `LoadOam` 在 VBlank（本帧回调之前）跑，所以这一帧
   显示的是**上一帧**的精灵状态；端口原来当场画，第一粒余烬比 ROM 早一帧
   （1726 vs 1727）。修法：`TitleScreen::update` 每帧开头把 `embers` 快照进
   `drawn_embers`，画的是快照。
4. **量出来的余烬相位**：修完 1–3 之后 1726 帧两边全 0，1727 起是**余烬场本身**
   的差：1727 = 224、1730 = 570、1740 = 1547、1750 = 2468、1760 = 2600、1800 =
   3008 px。逐项量过、**排除**的：
   - **列**：ROM 1727 那 224 px 的列分组（1–7、13–19、21–35、45–51…）与
     `sFlameXPositions` 的 15 列一一对上，端口的列也一样 —— 跟 RNG 相关的**水平**
     方向一致。
   - **帧位**：ROM 的可见焰苗露在 y = 110–111（两行），端口在拷贝层黑带之下的
     y = 117–131，被 BG2 挡住 ⇒ 端口看不见、ROM 看得见，差 6 行左右。
   - **整体上移 6 px 试过**：1727 反而 224→240、1750 2468→2389，两边互有胜负，
     **不是**一个统一的 y 偏移，已回退。
   - **焰苗图案**：`flames.png` 十帧的非零像素数（140、131、134、127、111、63、
     45、32、42、25）与端口 `title_flames.bin` 的十帧逐个相同，帧序与
     `sSpriteAnim_Flame` 的 `ANIMCMD_FRAME(0/4/8/…)` 也对得上 ⇒ 素材没问题。
   - 剩下没量完的：**生成时刻/`vy` 累积**（ROM 的可见顶端 1727→1730 升 4 行、
     1730→1735 升 5 行 ⇒ ≈1–1.3 px/帧，端口同量级）、每次爆发里**空焰的抑制**
     （首粒 50%）与**场的疏密**。下一轮从这里接着量。
5. **斩击精灵**（`SpriteCallback_Slash`）没做：端口没有它，成片里它是一条移动的
   白亮斜线（`slash.png` 只有两色），属于"还差的"。

## 二、1693 那一帧（5969 px）——量完，结论是"都不差帧"

把盒绘调色板（槽 13）在 1688–1695 的值逐帧量出来（探针 = 调色板索引 11，
tint 后的灰 5：c=0 → 41、c=4 → 90、c=8 → 140、c=12 → 189、c=16 → 247）：

| 帧 | 1688–1690 | 1691 | 1692 | **1693** | 1694 | 1695 |
|---|---|---|---|---|---|---|
| ROM | 41 (c=0) | 90 (c=4) | 140 (c=8) | **247 (c=16)** | 247 | 239（换回原色后的 c=15） |
| 端口 | 41 | 90 | 140 | **189 (c=12)** | 247 | 239 |

- 第三趟 `BlendPalettesGradually(1 << 13, -3, 0, 16, …)` 的系数按源码是
  0、4、8、12、16（`tCoeffDelta = -delay + 1 = 4`，delay = 0 ⇒ 每拍都混）⇒ 可见档
  0、4、8、12、16 逐帧。ROM 的第 4 档（c=12）**没有出现**，直接从 8 跳到 16。
- **消费者那一侧不是差帧**：`ShowBg(0)` 与槽 0–12 的整套淡入在 ROM 上落在
  **1693**（logo 从 1694 起可见：1693 与 1694 的差正好是 logo 遮罩的 7608 px），
  端口的 `run`（state 9 → RUN）也在 1693，两边一致。
- **上一轮把 1693/1694 当成"第三趟 swept 相位差一帧"是错的**：1691、1692 两边都
  对得上，1694 起也对得上，只有 1693 缺了中间那一档。
- 结论：ROM 在 1693 上把槽 13 **整整一帧**显示成 sweep 色（c=16），而它自己的
  `SetTitleScreenScene_FadeIn` 源码推不出这一步（第三趟的 5 档必然经过 c=12）。
  逐字重读过 `Task_BlendPalettesGradually`、`BlendPalettes`、
  `SetTitleScreenScene_FadeIn`（含 case 8 的 `PALETTES_BG & ~(1<<13) & ~(1<<14) &
  ~(1<<15)` 掩码）以及 `ShowBg`/`LoadOam` 的时序，找不到一个合法的写入会在那一帧
  给出 c=16；也没有把端口改成"跳过 c=12"——那是照着单帧过拟合。**这一帧留作
  已知残差**，下一轮若要收，建议先把 ROM 的 `gPlttBufferFaded[208..224]` 直接
  读出来（需要给驱动的 Lua 加内存读，视觉 oracle 的约定要先讨论）。

## 三、本轮改动

- `firered_app::title`：
  - `settled()` 读实时 `run`（交棒后 startup 不再 tick）。
  - `TitleScreen` 加 `drawn_embers` 快照（OBJ 的一帧滞后）。
  - `Startup::draw(fb, embers)`：按 BG3 → OBJ → BG2 → BG1 → BG0 合成，余烬场
    作为 OBJ 层参与优先级；`TitleScreen::draw` 改用 `ember_layer()` 生成那一层。
  - 交棒后不再画烤好的 `title_screen.bin` 定妆板：定妆屏与启动屏现在用**同一套
    四层合成**（定妆板里冻着的余烬/花田因此不再出现在成片上）。
  - `Task_FlameSpawner` 的 state 0（`TitleScreen_srand`，不生成）补上：第一场
    爆发的精灵落在 1727 帧。
- 测试：`the_embers_sit_at_their_priority`（OBJ 与 BG3 同优先级时 OBJ 赢、被 BG2
  挡住），其余两条按新签名更新。

## 四、验收数字（boot 1643–1760，ROM vs 端口）

| | 本轮开始时（M841 的构建） | 现在 |
|---|---|---|
| 1643–1760 总差 | 56749 px，83/118 帧全 0 | 65490 px，83/118 帧全 0 |
| 1726 | 0 | **0** |
| 1727–1740 | 224 … 1433 px | 224 … 1547 px（余烬场本身的相位） |
| 1741–1760 | 1444 … 2311 px | 1668 … 2800 px |
| 1693 | 5969 px | 5969 px（见第二节） |
| settled（九帧中位数） | 2324 px | 2903 px |
| settled（单帧 2200） | 2462 px | 3133 px |

说明：总差略升是因为定妆屏从"烤板"换成了合成 —— 烤板里的**花田**是 ROM 场的中位
数（统计上更贴近），而端口现在的花田是自己的活余烬场（相位还没对上）。结构变了，
余烬相位一旦对上，同一套合成的残差应该直接归零。settled 档只报不判，门禁仍过。

`python3 scripts/title_compare.py --output /tmp/title-cmp-m842`：startup 档 **54 帧
全 0**（1465–1726），settled 档 2903 / 3133 px（只报），`verdict: pass`。
`python3 scripts/boot_compare.py --output /tmp/boot-cmp-m842`：54 帧全 0，pass。
`cargo test -p firered-app --lib`：**1251 passed, 0 failed**。

## 五、还差的（下一轮）

1. **余烬场**（第一节第 4 点）：生成时刻/`vy` 累积、空焰抑制、场的疏密；斩击精灵
   整个没做。1693 那一帧若要收，先给驱动加内存读。
2. **定妆屏**：`title_screen.bin` 现在没人用了（合成取代）；若确认合成在定妆帧上
   更准，可以把它从 `assets/` 删掉，否则留着当后备。
3. **计时任务与 RESTART/CRY 分支**：`Task_TitleScreenTimer`（2700 帧后重开）没做；
   ROM 里 A/START 是先进 CRY 再进主菜单，端口仍是自己的 CONTINUE/NEW GAME 页。

## M843：余烬场的三处相位错，以及 ROM 扫描自己的漂移

### 一、先立一根硬锚点：PRESS START 的闪烁

扫 ROM 的 PRESS START 亮像素（y 112–132、x 30–200、R/G/B > 180）：

| 扫描帧 | 1726–1786 | 1787–1817 | 1818–1881 | 1882–1912 | 1913–1976 | 1977–2007 | 2008–2070 |
|---|---|---|---|---|---|---|---|
| 文本 | 亮 (61) | **黑 (31)** | 亮 (64) | **黑 (31)** | 亮 (64) | **黑 (31)** | 亮 (63) |

`Task_TitleScreen_BlinkPressStart`（src/title_screen.c:815-857）写的就是槽 15 的
1–5（`gGraphics_TitleScreen_BackgroundPals[6]` = 0 = 黑），周期 60/30。
**索引计数比源码多**（61/64、31）不是源码的事，见第二节。

### 二、ROM 扫描的重复帧：每 ~19 帧吞掉一帧，到 2296 累计 27

余烬在场时（内容每帧都在动）前后两帧**完全相同**的索引：
1780、1799、1818、1837、1856、1875、1894、1913、1932、1951、1970、1989、2008、
2045、2064、2083、2102、2121、2140、2159、2178、2197、2216、2235、2254、2273、
2292…（19 帧一个，偶尔 37）。

- **不是抓帧抖动**：对 `wait 1780`／`wait 1781` 各跑两次（4 次独立 mGBA 启动），
  四个 PNG 的 md5 全等（`be20a52d…`），与上一轮存下的 `rom_1780/1781.png` 也相同。
- 60/30 的像素计数也自洽：暗段 31 = 30 tick + 1 重复，亮段 64 = 60 tick + 4 重复
  （1818、1837、1856、1875 四个重复都落在 1818–1881 里）。
- 结论：**ROM 的扫描索引比它的游戏 tick 跑得快**，比对时要用
  「端口帧 F ↔ ROM 扫描 F + drift(F)」，drift = 该扫描索引之前出现的重复数
  （1781 起 +1、1799 起 +2、2184 时 +21、2296 时 +27）。

证据（同一个端口构建，三种对齐）：

| 对齐 | ROM 扫描 2184 | ROM 扫描 2205 | 端口 2265–2273（斩击） |
|---|---|---|---|
| 同索引 | 2927–3087 px | 2903–3401 px | 3076–4162 px |
| 漂移修正 | 端口 2163 = **135 px** | 端口 2183 = **120 px** | 端口 2265–2273 ↔ 扫描 2292–2300 = **2–137 px** |

上一轮把 settled 的 2903 px 记成"余烬相位差"，其实是这层漂移；修正后定妆屏只差
120–135 px。

### 三、本轮改的三处相位错（都在 `firered_app::title`）

1. **精灵的 x/y 是中心，不是框角。** `UpdateOamCoords` 写
   `oam.x = sprite->x + x2 + centerToCornerVecX`，`sCenterToCornerVecTable` 给
   16×16 方块 (-8, -8)（64×64 是 (-32, -32)）。端口原来把焰苗的 16×16 框画在
   `(sx>>4, sy>>4)` 上 —— 所以 ROM 的焰苗比它**左 8 px、上 8 px**，198 帧一开始
   就差一整片。修法是 `(sx>>4)-8`。这一处也让上一轮"列分布差 ~8 列"、"整体下移
   6 px"两个疑点一起消掉：不是素材、不是生成时刻，是坐标约定。
2. **动画换帧晚一帧。** `ANIMCMD_FRAME(n, d)` 的时长存成 `d-1`，`ContinueAnim`
   在计数归零那一帧才换 ⇒ 帧 0 占 age 1–3，换帧条件是 `age > start`（原来
   `>=` 早一帧，每 6 帧一次、1741 起每帧还差 1300–2400 px）；`ANIMCMD_END` 落在
   帧 9 的第 6 帧之后 ⇒ 末帧是 age 57（原来 `< 57` 少一帧，整发焰苗提前一帧消失）。
3. **闪烁移植**：`Task_TitleScreen_BlinkPressStart`（60/30、写槽 15 的 1–5，
   黑 = `BackgroundPals[6]`）。任务在 RUN 的 case 0 创建、**下一帧才第一次 tick**；
   调色板写进 `BgStates::copy_pal`，由 `Visible` 在每帧开头快照 —— 与 ROM 的
   "写到缓冲、下一帧才上屏"一致。端口的文本（同一个 tick）在 1786 变黑、ROM 在
   扫描 1787，差的 1 帧正是第二节的 drift（1781 起 +1）。

顺带修掉：`SetTitleScreenScene_FadeIn` case 8 的 fade 掩码
`0x10000 << CreateBlankSprite()`，`IndexOfSpritePaletteTag(PAL_TAG_SLASH)` = 1
（`sSpritePals` 第二项）——原来端口 << 0，fade 选了错的 OBJ 调色板。

### 四、空焰抑制与场的疏密（请求第 2 项）

- **首粒的空焰**：`(rand % 16) < 8` 时用 `sSpriteTemplate_BlankFlame`
  （`blank_flames` 34 张全透明图）：它**占精灵格、照样跑动画、什么也不画**。端口
  的做法是"干脆不生成"——成片上等价（不占格，也不动像素），这条不用改。
- **疏密**：每发 16 个（1 首粒 + 15 个 `sFlameXPositions` 列）、`tDelay = 18`
  ⇒ tick 1726、1744、1762…（每 18 帧一发，端口一致）、寿命 57 帧 ⇒ 稳态约 48 个
  在场，ROM 的 `MAX_SPRITES` = 64 ⇒ 不会溢出，"生成空精灵"与"不生成"的差别
  到不了成片。修完第三节 1、2 两条后，1727–1780 逐帧只剩 **2–118 px**（换帧边界
  与个别 1 px），场的形状、列、相位、生死都对齐了。

### 五、斩击精灵：不是画出来的，是 OBJ window（请求第 3 项）

`SpriteCallback_Slash` 的精灵 `objMode = ST_OAM_OBJ_WINDOW`：**它一个像素都不
上屏**，它是 `SetGpuRegsForTitleScreenRun` 打开的 OBJ window。`WINOUT` 只给窗口
**内**颜色效果位（`WINOUT_WINOBJ_ALL`），窗口外的 `WINOUT_WIN01_*` 没有 CLR 位
⇒ `BLDCNT` 的 `TGT1_BG0 | LIGHTEN`、`BLDY = 13` 只在 slash 罩住的**字标**像素上
生效 —— 成片里那条移动的白亮斜线就是这么来的。

- 几何：64×64（`ST_OAM_SIZE_3`）、`centerToCornerVec` (-32, -32)；掩膜 1088 px。
  用 ROM 的 2296–2299 与 k = 4..7 的**对称差**核对：ROM 的 54 / 169 / 321 / 516
  与掩膜算出来的 54 / 169 / 321 / 516 **完全一致** ⇒ 位置与相位锁死。
- 亮化公式：**8 位域**线性 `c + (255 - c) * 13 / 16`（截断；黑 → 207，与 ROM
  帧里 90 组「字标色 → 亮后色」逐组相同）。按 5 位域 +13 算会得 206，错。
- 时序：与 spawner 同一帧（RUN case 0、tick 1725）创建；`CreateSprite` 那一帧
  精灵回调就跑，所以第 540 帧（tick 2264）可见，之后 +9/帧，x = 67 时 y -= 7、
  x = 148 时 y += 7，x > 272 时隐藏并重新计时 540。
- 验证：端口 2265–2273 ↔ ROM 扫描 2292–2300（drift +27）= **2–137 px** ✓
  （不修正漂移是 3076–4162 px）。
- 素材：`assets/title_slash_mask.bin`（64×64，1 字节/像素，1 = 非透明），由
  `convert.py::extract_title_layers` 从 `graphics/title_screen/slash.png` 生成；
  单独重跑该函数只新增这一个文件，其余 title 素材逐字节不变。

### 六、验收数字（1726–1800，75 帧）

| | 改前（本轮开局） | 改后 |
|---|---|---|
| 同索引总差 | 185825 px（只有 1726 为 0） | **27534 px** |
| 逐帧同索引 | 224 → 3530 | 1727–1780：**2–118**；1781 起是 drift（同索引 ~1000） |
| 漂移修正总差（逐帧取最优偏移） | 181586 px | **5523 px** |
| settled 九帧中位数 | 2903 px | **2188 px** |
| settled 单帧 2200 | 3133 px | 2903 px（同索引，drift 22 未修） |
| settled 漂移修正单帧 | — | 扫描 2184 ↔ 端口 2163 = **135**；扫描 2205 ↔ 端口 2183 = **120** |
| 斩击窗口 | 未实现 | 端口 2265–2273 ↔ 扫描 2292–2300 = **2–137** |

门禁：`python3 scripts/title_compare.py --output /tmp/title-cmp` startup 档 54 帧
**全 0**、settled 2188 / 2903（只报）、`verdict: pass`；
`python3 scripts/boot_compare.py --output /tmp/boot-cmp-m843` 54 帧**全 0**、pass。
`cargo test -p firered-app --lib`：**1253 passed, 0 failed**（1251 + 新增 2 条：
闪烁周期、斩击的等待/扫掠/罩住的像素数）。

### 七、还差的（下一轮）

1. **比对脚本要吃掉 drift**：`title_compare.py`／任何逐帧比对的 1780 之后都应
   按第二节的表偏移，否则门禁之外的帧永远"差一整帧"。STARTUP_FRAMES 与 boot
   档的帧都在 1726 之前，暂不受影响。
2. **RESTART / CRY / Timer**：`Task_TitleScreenTimer`（2700 帧后重开）、
   `SignalEndTitleScreenPaletteSomethingTask` 的淡出收尾、slash 的 `sState 2`
   （离场时 deactivate）都没做；端口仍用自己的 CONTINUE/NEW GAME 页。
3. `title_screen.bin` 定妆板现在没人用，可以删。
4. 定妆屏那 120–135 px 的残差还没逐块看（本轮只量到"漂移修正后就这么多"）。
