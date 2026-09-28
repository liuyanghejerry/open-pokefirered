# M1008 — 其余战斗切换 body 的"逐行寄存器写下一行"行账

日期：2026-09-28。M1006 在野生侧的 `B_TRANSITION_WHITE_BARS_FADE` 上量到
"HBlankCB 在当前行的 HBlank 里写 `REG_BLDY`，那一行**已经画过去了**"，M1007 在训练家
侧的 `B_TRANSITION_ANGLED_WIPES` 上量到同一笔账在 `REG_WIN0H` 上成立。本片把
**其余每一条逐行写寄存器的 body** 逐条量清，并把量到的口径落进端口。

做法：不改 ROM、不造新场景 —— 从 1 号道路那张野生遇敌的存盘里**把切换 id 换掉**
（`Task_BattleTransition` 的 `data[1] = tTransitionId`，`LaunchBattleTransitionTask`，
src/battle_transition.c:645-648；所有 id 共用同一段 32 帧灰闪 intro，:233-236），
于是同一份输入带能放出**表里任意一支 body**，逐帧 shot + 逐帧读 ROM 自己的
`gScanlineEffectRegBuffers[1]`（0x02038E80，M1008 自己扫出来的），把"屏上哪一行
用的是缓冲里哪一行"直接对上。12 次播放（含 2 支对照）都在 `/tmp/m1008/shots/`。

结论：**七支逐行 body 里，屏上第 y 行读的一律是缓冲的第 y-1 行**（y ≥ 1），
只有第 0 行按各 body 自己的 VBlank 动作分三种；三支非逐行 body（`Blur`、
`GridSquares`、`PokeballsTrail`）的逐行缓冲**整支 body 都是 0**，行账不适用。
端口改了 2 个文件里的 6 支 body（`ClockwiseWipe` / `Wave` / `Shuffle` / `Swirl` /
`Ripple` / `BigPokeball`），并顺带收掉 `BigPokeball` 的一处**整屏挡黑 bug**
（§2.4）。四道门见 §4。

## 1. 原作依据与逐 body 的行账

### 1.0 机制：为什么是"下一行"

两条独立的原作注释/代码把这条时序写死了：

* **HBlank DMA**：`DmaSet(0, buf, &REG_*, B_TRANS_DMA_FLAGS)`（`B_TRANS_DMA_FLAGS`
  = `DMA_START_HBLANK | DMA_REPEAT | DMA_16BIT | DMA_SRC_INC | DMA_DEST_FIXED`，
  src/battle_transition.c:23）—— DMA0 每个 HBlank 搬一个半字进那个寄存器。
  同一套机制的另一支实现（`src/scanline_effect.c:50-53`、`:66-67`）把结论写在注释里：
  > Set the DMA src to the value for the second scanline because the first DMA
  > transfer occurs in HBlank **after** the first scanline is drawn
  > … The HBlank DMA transfers do not occurr during VBlank, so the transfer
  > will begin on the HBlank after the first scanline

  也就是说：**第 n 行的 HBlank 里搬进去的值，从第 n+1 行开始生效**。搬进缓冲第
  `y` 行的值因此用在屏幕第 `y+1` 行 ⇒ **屏幕第 y 行 = 缓冲第 y-1 行**。
  `scanline_effect.c` 为了拿到"第 y 行用第 y 行"反而要**手工 +1 再补一次寄存器**
  （`dmaSrcBuffers = … + 1` 加 `setFirstScanlineReg()`）；`battle_transition.c` 的
  各 body 没有这层补偿，所以它们天然是"差一行"。
* **HBlankCB**：`SetHBlankCallback` 的调用点是 `HBlankIntr`（src/main.c:370-380），
  中断在**当前行画完之后**进；回调里写 `REG_*` 同样从下一行生效。
* **第 0 行**（没有"第 -1 行"可读）由各 body 自己的 VBlank 动作决定：有
  `SetGpuReg(REG_OFFSET_WIN0H, gScanlineEffectRegBuffers[1][0])` 预取的
  （`VBlankCB_AngledWipes`:2754、`VBlankCB_ClockwiseWipe`:1399）第 0 行读缓冲第 0 行；
  `HBlankCB_WhiteBarsFade` 用 `if (index == 227) index = 0;` 在 VBlank 末尾补写一次
  （:2517-2523，M1006 已在像素上验证）；**不预取**的 body 第 0 行留着上一帧最后那笔
  写（即上一帧的缓冲第 159 行），而**滚动寄存器**（`BGxHOFS/VOFS`）的第 0 行留的
  是**场地自己**的滚动值 —— 场地每帧照样从 VBlank 写回这几个寄存器，于是切换的
  逐行效果**根本不覆盖第 0 行**。

### 1.1 逐 body 表（每条都带证据级别）

"缓冲"= `gScanlineEffectRegBuffers[1]`，即该 body 这一帧自己写进去、DMA/HBlankCB
要读的那一份（探针在 mGBA 的帧边界上读，见 §1.2）。

| body（原作函数） | 逐行寄存器 | 写入口径 | 屏幕第 y 行（y≥1） | 屏幕第 0 行 | 证据级别与数字 |
|---|---|---|---|---|---|
| `ClockwiseWipe`（CAVE 野生 row[0]） | `WIN0H` | `VBlankCB_ClockwiseWipe` 预取 + DMA（:1399-1400） | 缓冲 `y-1` | 缓冲 `0`（预取） | **像素级**：24 帧里"照 `y-1` 推每一行的黑区"错 246 px（0.027 %），照 `y` 错 2576（0.280 %），照 `y+1` 错 6767 |
| `AngledWipes`（NORMAL 训练家 row[1]，M1007 的对照） | `WIN0H` | 同上（:2754-2755） | 缓冲 `y-1` | 缓冲 `0` | **像素级**：49 帧错 663（0.044 %）对 11426（0.763 %）—— 与 M1007 的结论一致 |
| `Wave`（WATER 野生 row[0]） | `WIN0H` | DMA，**无预取**（:1553-1556） | 缓冲 `y-1` | **上一帧的缓冲第 159 行** | **像素级**：29 帧错 1625（0.146 %）对 12230（1.098 %）；第 0 行的窗口在 6 帧（k=112/113/120/121/130/131）上逐帧等于"上一帧 `b1[159]` 的窗口"（例：k=120 屏上首内容 x=91 = 上一帧 `b1[159]`=(91,240)，本帧 `b1[0]`=(59,240)、本帧 `b1[159]`=(113,240)） |
| `BigPokeball` 的抖动（CAVE 训练家 row[1]） | `BG0HOFS` | `VBlankCB_PatternWeave` DMA，无预取（:1071-1075） | 缓冲 `y-1` | 看不见（球的第一块图 0..5 行全透明） | **像素级**：拿原作自己的球图当模板量球的剪影边（9240 条行边）：`y-1` 平均错 3.9 px、`y` 错 36.4 px、不抖错 18.9 px |
| `BigPokeball` 的收圆 | `WIN0H` | `VBlankCB_CircularMask` DMA，无预取（:1077-1081） | 缓冲 `y-1` | 上一帧的缓冲第 159 行 | **像素级**：9 帧逐行的弦边（2802 条）：`y-1` 平均错 **0.00 px**、`y` 0.52 px、`y+1` 1.03 px；第 0 行的弦边在 5 帧（k=164..168）上逐帧等于上一帧 `b1[159]` |
| `Ripple`（WATER 野生 row[1]） | `BG1/2/3VOFS` | `HBlankCB_Ripple`（:1468-1475） | 缓冲 `y-1` | **场地自己的滚动值（效果不覆盖第 0 行）** | **像素级**：整帧预测（35 帧）均方残差 `y-1` 78.8 / `y` 716.0 / `y+1` 1090.7；第 1、2、7、20、40、120、158、159 行单独看是 0.0–0.4 对 145–1198。第 0 行：不滚动（场地自己那份）**0.00**，对本帧 `b1[0]` 1166、对上一帧 `b1[159]` 1157（各按参考帧看得见内容的帧数平均），且第 0 行像素在整支 body 的 32 帧里逐字节不变 |
| `Shuffle`（CAVE 训练家 row[0]） | `BG1/2/3VOFS` | `HBlankCB_Shuffle`（:874-881） | 缓冲 `y-1` | 场地自己的滚动值 | **像素级**：39 帧均方残差 `y-1` 33.5 / `y` 840.6 / `y+1` 1066.2；第 0 行 1.9 对 548（上一帧第 159 行）与 818（本帧 `b1[0]`） |
| `Swirl`（WATER 训练家 row[0]） | `BG1/2/3HOFS` | `HBlankCB_Swirl`（:810-817） | 缓冲 `y-1` | 场地自己的滚动值 | **像素级**：40 帧横向预测（BG 图 256 宽、按 `mod 256` 回卷）残差 `y-1` 31.9 / `y` 649.5 / `y+1` 760.6；第 0 行 1.7 对 857（上一帧第 159 行）与 1075（本帧 `b1[0]`） |
| `WhiteBarsFade`（NORMAL 野生 row[1]，M1006） | `BLDY` | `HBlankCB_WhiteBarsFade` + `index == 227 → 0` 预取（:2517-2523） | 缓冲 `y-1` | 缓冲 `0`（227 那笔预取） | **像素级**（M1006）：83 帧逐帧 0 px |
| `Blur`（FLASH row[0]） | `MOSAIC`（整屏） | `SetGpuReg(REG_OFFSET_MOSAIC, …)`，:749 | 不适用 | 不适用 | **缓冲级**：整支 body（44 帧）里 `gScanlineEffectRegBuffers[1][0..319]` 全是 0 —— 它一份逐行数据都不写 |
| `GridSquares`（CAVE/FLASH row[1]） | BG0 图块（整屏） | `GridSquares_Main` 换 tile 图 | 不适用 | 不适用 | **缓冲级**：56 帧里缓冲全 0 |
| `PokeballsTrail`（NORMAL 训练家 row[0]） | BG0 tile 写 + OBJ | `PokeballsTrail_Main` | 不适用 | 不适用 | **缓冲级**：整支 body 缓冲全 0 |
| `Slice`（NORMAL 野生 row[0]） | `WIN0H`（读 `[1][160]` 那半）+ `BGxHOFS` | `VBlankCB_Slice`（:2374）+ `HBlankCB_Slice`（:2377） | （本片未量） | （本片未量） | **源码级**：机制与上表同族，但不在本片的 body 名单里、也没有门控；见 §5.4 |

（`Wave`/`CircularMask` 那两支第 0 行的"上一帧第 159 行"与滚动那三支的"场地自己的
值"看着矛盾，其实同源：**第 0 行读的是寄存器里留着的那笔写**。`WIN0H` 场地自己
不碰，所以留的就是上一帧最后一次 HBlank 搬进去的值；`BGxHOFS/VOFS` 场地每帧照样
从 VBlank 写回自己的相机值，于是切换的逐行写在第 0 行**根本没发生**。两支有预取的
`WIN0H` body 则在自己的 VBlankCB 里把第 0 行显式改写成缓冲第 0 行。）

### 1.2 探针怎么读的（相位）

* 存盘：`/tmp/vo-states/states/route1_grass.ss1`（M996 那张，1 号道路 (12,7) 的草里，
  朝南），按住 RIGHT 四步 —— 遇敌那一刻建 `Task_BattleTransition`（探针在 gTasks 里
  认出它的 func 指针 0x080D0979、priority 2、`data[1]` = 9 = WHITE_BARS_FADE），
  之后每帧把 `data[1]` 重写成本次要放的 id。
* 读点：mGBA 的 `emu:runFrame()` 返回在 **VCOUNT = 160**（VBlank 起点、CPU 还没进
  VBlank 中断）：此刻 `gScanlineEffectRegBuffers[1]` 里是**刚画过去那一帧用的那一份**
  （VBlank 的 `DmaCopy16(buffers[0] → buffers[1])` 还没跑），`buffers[0]` 已经是下一帧
  的值。这一点在先导跑里对过：whitebars 那支 k=125 时 `b1[0] = 0x0A`、`b0[0] = 0x0B`
  （bldY 一帧之差），而且 §1.1 里所有胜出的候选 buffer 都是 **b1**（`b0` 的候选差
  一个数量级）—— 读点对上了。
* 逐行判定的两种量法：
  1. **窗口型**（`WIN0H` 那几支）：把每行预测成"窗口内是内容 / 窗口外是黑"（
     `ClockwiseWipe` 反过来），逐像素与 PNG 比，数不一致的像素；候选取
     `b1[y-1]`/`b1[y]`/`b1[y+1]`/`b0[…]`。`/tmp/m1008/probe/win0h_rows.py`。
  2. **滚动型**（`BGxVOFS/HOFS`）：把整帧预测成"场地参考帧按每行的偏移搬一行"，
     亮度按每帧一个最小二乘系数（把调色板淡出一起拟合掉），比均方残差；
     横向那支按 BG 图的 256 宽 `mod 256` 回卷。`/tmp/m1008/probe/scroll_rows2.py`、
     `scroll_rows3.py`（逐行分解）、`scroll_cols.py`。
  3. `BigPokeball` 的抖动用原作自己的球图（`assets/battle_transitions/big_pokeball*.bin`）
     当模板量剪影边：`/tmp/m1008/probe/ball_weave.py`。
* 相位不需要额外标定：每个 body 的 Init 帧在缓冲里一眼可辨（`Ripple_Init` 把整个
  缓冲写成 `cameraY`，`Shuffle_Init` 是 `memset(…, cameraY, …)`，`Swirl_Init` 是
  `SetSinWave(…, cameraX, 0, 2, 0, 160)`，`WhiteBarsFade_Init` 写 160 个 0 加 160 个
  `DISPLAY_WIDTH`），所以"哪一帧开始是效果"是从缓冲读出来的，不是推的。

## 2. 端口改动

### 2.1 `crates/firered-data/src/battle_transition.rs`

| 位置 | 改动 |
|---|---|
| `ClockwiseWipeState::black_span` | 读 `scan[y.saturating_sub(1)]`（原 `scan[y]`）—— 与 `AngledWipesState::visible` 同一笔账；注释里写清"预取 + DMA"与量到的 246/2576/6767 |
| `WaveState` | 新增字段 `carry: u16`：每帧 `step()` 先把 `windows[159]` 存进 `carry`（上一帧最后一行留在寄存器里的值），`visible(0)` 返回 `carry` 的窗口，`visible(y≥1)` 返回 `windows[y-1]`；`new()` 的初值就是 `Wave_Init` 那份 `WIN_RANGE(0, 242)` |
| `ShuffleState::offset` | `y == 0 → 0`（场地自己的滚动值），`y ≥ 1 → offsets[y-1]` |
| `SwirlState::offset` | 同上 |
| `RippleState::offset` | 同上 |
| `BigPokeballState` | 新增 `mask: [u16; WIPE_ROWS]` + `mask_carry: u16` + `mask_started: bool`，以及 `set_circular_mask()`（`SetCircularMask` 的忠实移植：整屏铺 `0x0A0A` 的"无窗口"对，再把圆心 (120,80) 的 64 条弦写进去、弦之间用上一条弦填 —— 原作那 64 步的**阶梯**形状也在里面）、`weave_shift(y)`（`y ≥ 1` 用 `sin_index + (y-1)*132`）、`masking()`（只有 `state ≥ 5` 才是收圆阶段）、`circle_visible(y)`（`y ≥ 1` 读 `mask[y-1]`，第 0 行读 `mask_carry`） |

### 2.2 `crates/firered-app/src/game.rs`

| 位置 | 改动 |
|---|---|
| `big_pokeball()` | 抖动改成 `ball.weave_shift(y)`；挡黑改成 `ball.masking()` + `ball.circle_visible(y)`（原来的解析圆与 `masking = radius < h` 都撤了，见 §2.4） |
| 新单测 `the_big_pokeball_shimmers_before_it_masks` | 抖动阶段**不许挡黑**（球缝里必须还是场地的像素）+ 收圆阶段每一行"弦外全黑、弦内有内容"，逐行对着 `circle_visible(y)` 断言 |

`white_bars_fade` / `angled_wipes` / `clockwise_wipe` / `wave_transition` /
`row_offsets` / `swirl_transition` / `blur_transition` / `grid_squares` /
`pokeballs_trail` 的**画法**都没动：改的都是数据层交出来的"这一行该用哪个值"。

### 2.3 为什么 `row_offsets` 不用动

`row_offsets(fb, rows)` 是 `Ripple`/`Shuffle` 共用的行搬移：
`from = (y + rows.offset(y)).clamp(0, h-1)`，`from == y` 时直接 `continue`。
三支滚动 body 的 `offset(0)` 现在返回 0 ⇒ 第 0 行**一个像素都不搬** —— 正是量到的
"场地自己的滚动值留在寄存器里"。

### 2.4 顺带收掉的一处整屏 bug（`BigPokeball`）

原代码 `let masking = radius < h;`：`radius` 在收圆之前**一直是 0**，于是
`0 < 160` 成立 ⇒ 抖动的那 40 多帧里端口把**整屏**（除 x=120 那一列）涂黑。
量到的原作不是这样：本片播放的 `BigPokeball` 在帧 112..152（整个抖动段）平均亮度
160..185、球的剪影可以逐行量出来（§1.1 那条 3.9 px 就是量它量出来的），也就是
**抖动阶段场地和球都在屏上**。改成 `masking() = state >= 5` 之后，端口在这 40 多帧
才和原作一样。原来那条 `the_big_pokeball_draws_its_layer` 之所以照样过，是因为它把
`(16, 0)` 那一步渲染出来时角落本来就是黑的（球的层把场地盖成全 0），跟挡黑无关 ——
它测不出这处 bug（现在多了一条 `the_big_pokeball_shimmers_before_it_masks` 来测）。

### 2.5 明确**没有**改的

* **第 0 行以外的东西一律没动**：`BigPokeball` 的抖动第 0 行（量不到 —— 球图前 6 行
  全透明，屏上第 0 行根本看不见球的像素）保留原来的式子；`Slice`（不在名单里、
  没有门控）一个字没动。
* **`Blur`/`GridSquares`/`PokeballsTrail` 没动**：量到它们整支 body 的逐行缓冲全是
  0，行账不适用（`Blur` 是整屏 `REG_MOSAIC`、`GridSquares` 是整屏 tile 换图、
  `PokeballsTrail` 是 BG0 的 tile 写 + OBJ）。
* **`Swirl` 的"空出来的边"没改**：原作是 BG 图 256 宽的回卷（横向预测要
  `mod 256` 才拟合得上，31.9 对 649.5），端口 `swirl_transition` 画的是黑边
  （M734 的老写法）。这是**另一笔**账（不是行账），没有门控能看见，见 §5.1。

## 3. 单测账

| 测试 | 改动 |
|---|---|
| `battle_transition.rs` 新 `the_per_row_bodies_read_the_row_above_the_one_they_write` | 用五支 body 的**公开接口**钉住行账：`WaveState` 第 24 行 = 缓冲第 23 行、第 0 行 = 上一帧第 159 行；`BigPokeballState::circle_visible` 第 24 行 = 缓冲第 23 行、收圆第一帧的第 0 行 = 场地自己的整行窗口、第二帧起 = 上一帧第 159 行；`Shuffle`/`Swirl`/`Ripple` 的 `offset(1)` = 缓冲第 0 行、`offset(0)` = 0 |
| `the_wipe_windows_decode_per_gbatek` | 整套断言往后挪一行（写在缓冲第 10 行的窗口现在从屏幕第 11 行起），并新增"屏幕第 0 行 = 缓冲第 0 行（预取）"一条 |
| `the_clockwise_wipe_turns_and_ends_black` | 首帧那条 `(None, Some((120,121)), None)` → `(None, Some((120,121)), Some((120,121)))`：中间线那一列的窗口现在也落在屏幕第 81 行（差一行） |
| `the_wave_eats_the_field_from_the_left` | 取样的两行从"屏幕 0 / 屏幕 24"改成"屏幕 24 / 屏幕 158"（第 0 行现在是上一帧第 159 行的窗口，Phase 上可能正好夹到 0），其余不变 |
| `game.rs` 新 `the_big_pokeball_shimmers_before_it_masks` | 见 §2.2 |
| `game.rs` `the_water_bodies_draw_their_own_frames` | 里子那半换成**逐行**断言：白行（场地第 40 行）落在且只落在"自己的 `from(y) = y + offset(y)` 指回 40"的那些屏幕上，并断言 `offset(0) == 0` —— 把行账钉到 `row_offsets` 这条绘制路径上，不只是数据层 |

`battle_transition.rs` 的 `the_white_bars_lighten_their_rows_and_fade_out` /
`the_bars_light_the_row_after_the_one_they_write`（M1006 那两条）与
`the_angled_wipes_narrow_every_row_and_end`（M1007）**都没动**，仍过。

跑完的账：`firered-data` **316 passed / 0 failed**（315 基线 + 1 条新的，
另有 3 条既有测试的断言按新口径改写）；`firered-app` **1469 passed / 0 failed /
10 ignored**（1468 基线 + 1 条新的，另有 1 条既有测试的断言换成逐行版）。

## 4. 门控

（四道门；mGBA 驱动的几道**串行**跑。没有跑 `scripts/battery.sh` —— 那是提交前的
事。）

| 门控 | 结果 | 证据 |
|---|---|---|
| `cargo test -p firered-app --lib` | **1469 passed / 0 failed / 10 ignored**（1468 基线 ＋ 1 条新测试；`the_big_pokeball_draws_its_layer` 那条老测试仍过 —— 见 §2.4 解释为什么它测不出那处 bug） | `/tmp/m1008/app-tests.log` |
| `cargo test -p firered-data --lib` | **316 passed / 0 failed / 0 ignored**（315 基线 ＋ 1 条新测试；另有 3 条既有测试按新口径改写） | `/tmp/m1008/data-tests.log` |
| 视觉 oracle（全 **76** 场景，严格） | **76/76 pass**、`strict_ok: true`、`calibration_ok: true`、`needs_review: []`、**902.4 s**（M1007 的 76 场景是 877.1 s）；`comparisons` 里 `diff_pixels` 非零的**只有** `battle_transition_trainer`（2 px、0.0052 %、判 pass —— 与 M1007 同一处场地图块，**没有变差**）。`battle_transition` **0 px**（M1006 那条 83 帧窗口原样）；其余 74 张逐张 0 px | `/tmp/m1008/oracle/report.json`（`gates.log` 的 oracle 段） |
| 内容回归 | **37/37 pass**（71.8 s，与 M1006/M1007 同一个数） | `/tmp/m1008/content/report.json`、`gates.log` 的 content 段 |
| playthrough | **pass，13/13**（`reached` 全 13 个里程碑）、`battles: 459`、`whiteouts: 8`、`wall_seconds: 1062.9 s` —— 与 M1006 的 459 / 8、M1007 的 459 / 8 **一致**，说明端口的时序/RNG 未受影响（本片改的都是切换的绘制，不碰世界状态） | `/tmp/m1008/playthrough/first-clear-report.json`、`gates.log` 的 playthrough 段 |
| 电池 21 阶段（提交前那一轮） | **全部 PASS，42 分 23 秒**（证据 `/tmp/m1008/battery/`，日志 `/tmp/m1008/battery-run.log`）—— app_tests 1469 passed / 0 failed / 10 ignored（46s）、data_tests **316**（3s）、web_check、content 37/37（67s）、oracle **76 场景严格**（870s，`strict_ok: true`、`calibration_ok: true`、`needs_review: []`；非零只有 `battle_transition_trainer` 的 2 px，与 M1007 同处、未变差）、playthrough 13/13（1058s，459 战 / 8 白屏）、field_move（285s）及其余 13 个对照阶段全过；`blocking` 只出报表不门控 | `/tmp/m1008/battery-run.log` |

**oracle 那一跑的源码修订**：这一跑在 16:12 起（先重建 savestate、再 release 构建、
再逐场景），本片最后落在源码里的编辑只有两处是它之后做的 —— `BigPokeballState`
收圆第 0 行 carry 的下标（`mask[160] → mask[159]`）与几条**测试**的断言；前者唯一的
读者是 `circle_visible(0)`，而全 76 张场景里**没有任何一张**渲染 `BIG_POKEBALL`
（见下面那条源码级论证），所以这一跑的数就是最终源码的数。`app-tests.log` /
`data-tests.log` 是最终源码的跑。

**旧 76 张不变的论证（源码级）**：本片改的六支 body 里，`ClockwiseWipe`/`Wave`/
`Ripple`/`Shuffle`/`Swirl`/`BigPokeball` 的绘制路径**没有任何一张旧场景走到**
（旧场景表里 `battle_transition` 走的是 `WhiteBarsFade`、`battle_transition_trainer`
走的是 `AngledWipes`，两者本片一个字没动；`Blur`/`GridSquares`/`PokeballsTrail` 的
代码路径也没动）。唯一可能被别处用到的是 `BigPokeballState` 的 `masking()`/
`circle_visible()`/`weave_shift()` —— 只有 `big_pokeball()` 一个调用点。

## 5. 遗留

1. **`Swirl` 空边是黑边、原作是回卷**（§2.7）：横向预测要按 BG 图 256 宽
   `mod 256` 才拟合得上（残差 31.9 对 649.5），端口画的是黑边。要收得先把端口
   场地绘制的"屏外那 16 列地图内容"这一段接出来（`BG1CNT` 的 256 宽图、相机
   最多 15 px 的余量），不是行账的活。
2. **`BigPokeball` 的抖动第 0 行没量到**：球图前 6 行全透明，屏上第 0 行看不见球的
   像素，所以这一行留在原式子上。它真要量，得等球图换一张（或者从 OAM/BG 寄存器
   侧读 `BG0HOFS` 的第 0 行值 —— 本片的 mGBA 脚本里 I/O 读是坏的，见 §6 的
   `api.lua` 一栏）。
3. **`BigPokeball` 收圆阶段球层自己的抖动**：原作在收圆阶段把 DMA 从 `BG0HOFS`
   改指 `WIN0H`（`DmaStop(0)` + `DmaSet(…, &REG_WIN0H, …)`），`BG0HOFS` 于是留回
   场地自己的值；端口在收圆阶段仍按 `weave_shift(y)` 抖球。这一笔没量（收圆阶段
   球铺满屏、量不出参考），留在端口自己的近似里。
4. **`Slice` 是唯一没量的逐行 body**：`VBlankCB_Slice` 把
   `&gScanlineEffectRegBuffers[1][DISPLAY_HEIGHT]` DMA 进 `WIN0H`（**读的是缓冲的
   第二半**，与 `WhiteBarsFade` 同款布局），`HBlankCB_Slice` 再逐行写 `BG1HOFS`。
   它不在本片的九支名单里，而且 `SliceState` 在端口里是**双份**用途（intro 的
   `slice_transition` 与切换表的 `Slice`），要动得先分清两条路径。量它的成本与
   本片相同（换 id 播放一次即可），留给下一片。
5. **没有新加 oracle 场景**，理由：洞窟行那条"最便宜的"野生遇敌（Mt Moon）在
   **空/低等级队伍**下走的是 `GridSquares`（`enemyLevel < playerLevel` 不成立 ⇒
   row[1]），而 `GridSquares` 是整屏换图、**没有行账**，登进去测不到本片的账；
   要测带行账的那几支得走"洞窟训练家"（`Shuffle`/`BigPokeball`），那需要一张
   **Mt Moon 里的 ROM 存盘** —— 现有存盘最远到 Pewter 的商店（
   `rom_setup_pewter_shop_lines`），从那儿进洞要再走 Route 3，setup 驱动与
   savestate 指纹都要重做；端口一侧倒是现成（`game_on("MtMoon_1F", …)` 那两条
   单测已经在用）。水域那几支（`Wave`/`Ripple`/`Swirl`）要冲浪（Soul Badge）更贵。
   本片的行账因此是**探针级像素证据**（同一个 ROM、同一份输入带、逐帧读寄存器 +
   逐帧 shot），不是 oracle 场景。
6. **本片量到的"第 0 行三种口径"没有一个进单测以外的门**：三支滚动 body 的第 0 行
   在端口里就是"不搬"，而这件事只有在 oracle 里对着真实场地才看得见；洞窟/水域
   的场景补上之后要重量一次。
7. **探针的 mGBA 侧 API 有两个坑**（都记在 `/tmp/m1008/probe/api.lua`）：
   `emu.addMemoryCallback` / `emu.setBreakpoint` 在这个 libmgba 构建里**不存在**
   （只好用帧边界读 + 像素判定），而 `emu:read16` 读 I/O 寄存器**读出来的不是
   那个寄存器的值**（`0x04000010`..`0x04000016`、`0x04000040` 会读出同一个数、
   逐帧乱跳）——所以本片的判据只用 RAM 缓冲与像素，没有用寄存器读。

## 6. 证据清单（都在 `/tmp/m1008/`）

| 路径 | 内容 |
|---|---|
| `probe/explore.lua`、`explore.tsv` | 先导跑：找到 gTasks（IWRAM 签名）与"遇敌那一帧新建的任务"，列出各任务 func/priority/data |
| `probe/dump_tasks.lua`、`tasks.tsv` | 逐帧任务表：`Task_BattleTransition` = func 0x080D0979、priority 2、`data[1]` = 9（WHITE_BARS_FADE）；遇敌在 k=75 |
| `probe/scanbuf.lua` | 扫出 `gScanlineEffectRegBuffers[1] = 0x02038E80`（`WhiteBarsFade_Init` 那 160 个 `0x00F0`，命中 0x02038FC0 = `[1][160]`） |
| `probe/rowprobe.lua` | **主探针**：换 id 播放任意 body，逐帧 PNG + 逐帧 dump `buffers[0]`/`buffers[1]`（320 个半字）与 I/O 读 |
| `probe/run_all.sh`、`run_all.log` | 12 次播放（id 9 白条 / 5 顺时针 / 7 波 / 6 涟漪 / 2 洗牌 / 1 漩涡 / 3 大球 / 0 模糊 / 10 方格 / 4 球迹 / 11 斜扫对照 / 8 切片） |
| `shots/<tag>/f*.png`、`buf.tsv` | 每次 110 帧（k=100..209）的逐帧 PNG 与逐帧缓冲（`buf.tsv` 每行：k、帧号、VCOUNT、6 个寄存器读、`b0[0..319]`、`b1[0..319]`） |
| `probe/win0h_rows.py` | 窗口型行账（`WIN0H` 那几支）：逐帧逐像素比"窗口内外 vs 黑"，四种候选 |
| `probe/scroll_rows2.py`、`scroll_rows3.py`、`scroll_cols.py` | 滚动型行账：整帧预测 + 逐行分解（纵向两支）与横向（`mod 256`）那支 |
| `probe/ball_weave.py` | 大球抖动：拿原作球图当模板量剪影边的行偏移 |
| `probe/row0.py`、`analysis/row0.txt` | **第 0 行的全套证据**：`Wave`/收圆那两支的"本帧 vs 上一帧 vs 场地自己"窗口表、收圆的逐行弦边、三支滚动 body 的第 0 行残差 |
| `probe/win0h_rows.py` → `analysis/win0h.txt`、`scroll_rows*.py`/`scroll_cols.py` → `analysis/scroll.txt`、`ball_weave.py` → `analysis/ball.txt` | §1.1 表里那些数字的原始输出 |
| `probe/api.lua` | mGBA 脚本 API 探测（`addMemoryCallback` 不存在、I/O `read16` 不可信 —— §5.7） |
| `probe/diag.lua`、`diag2.lua` | 存盘/寄存器读的先导诊断 |
| `gates.log`、`app-tests.log`、`data-tests.log` | 四道门的日志 |
| `oracle/`、`content/`、`playthrough/` | oracle / 内容回归 / playthrough 的证据 |
