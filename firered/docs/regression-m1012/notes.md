# M1012 —— 野生遇敌的 `Slice` 支：逐帧门控 + 行账

日期：2026-09-29。任务书：`sBattleTransitionTable_Wild[NORMAL]` 的 **row[0] =
`B_TRANSITION_SLICE`** —— 也就是**正常游玩**（玩家 lead 等级 ≥ 野生怪等级）时最
常见的野生切换 —— 一直没有逐帧门控，行账也没量过（M1006/M1007/M1008 的表里它是
"唯一没量的逐行 body"，见 `docs/regression-m1008/notes.md` §5.4）。本片把它量清、
把量到的规则落进端口、加一个逐帧 oracle 场景（`battle_transition_slice`）并挂进
电池与回归文档。

做法：**同一张地图、同一个落点、同一条走路、同一个遇敌帧**，只换队伍 ——
`route1_grass.ss1`（队伍空，row[1] `WhiteBarsFade`，M1006 那支）与它的一只
**L10 健康 lead** 版本 `route1_slice.ss1`（row[0] `Slice`）。两边都能读出 ROM 自己
挑出来的 row：`Task_BattleTransition` 的 `data[1]`（`LaunchBattleTransitionTask`，
src/battle_transition.c:645-648）。

## 1. 原作依据 + row 选择与行账实测

### 1.1 row 选择：正常游玩真的走 `Slice`（mGBA 内存读，非截图）

`sBattleTransitionTable_Wild[NORMAL]`（src/battle_setup.c:87-93）row 的选择在
`GetWildBattleTransition`（:612-620）：

```c
u8 enemyLevel = GetMonData(&gEnemyParty[0], MON_DATA_LEVEL);
u8 playerLevel = GetSumOfPlayerPartyLevel(1);       // :542-559
if (enemyLevel < playerLevel) return sBattleTransitionTable_Wild[type][0];
else                          return sBattleTransitionTable_Wild[type][1];
```

`GetSumOfPlayerPartyLevel(1)` 取的是**第一只非蛋、非空、HP ≠ 0** 的怪的等级
（不是全队和）。探针 `/tmp/m1012/probe/sliceprobe.lua` 在遇敌帧读任务表：

| 存盘（同一张 `route1_grass.ss1` 的落点） | `gPlayerParty[0]` | 遇敌帧 | ROM 自己写进 `data[1]` 的 body |
|---|---|---|---|
| `/tmp/vo-states/states/route1_grass.ss1`（原样） | 空（species 0 / lv 0 / hp 0，探针读出来） | k=75 | **9** = `B_TRANSITION_WHITE_BARS_FADE`（= M1006 那条 row[1]） |
| `/tmp/m1012/states/route1_slice.ss1`（本片造的 L10） | CHARMANDER species 4 / lv 10 / hp 20/20 / exp 560 / csum F9B8 | k=75 | **8** = `B_TRANSITION_SLICE` |

两只存盘的走路与遇敌帧完全相同（都是 `press RIGHT` 之后第 75 帧建
`Task_BattleTransition`）：换的只是"队伍里有没有一只等级 ≥ 野生怪的怪"。也就是说
**普通练度（1 号道路 L3–5 的怪 vs 一只 L10 的 starter）走的就是 row[0] =
`Slice`**；只有队伍空/濒死/等级低于野生怪时才走 M1006 那条白条。

**两只存盘的配方**（`tools/mgba/visual.lua` 的两个 setup-only writer，本片新增）：

```
load battle_oaks_lab_rival.ss1     # 全游戏唯一一只在队里的怪（CHARMANDER L5）
set_level 0 10 560                 # GROWTH_MEDIUM_SLOW 的 L10 经验（experience_tables.h:7）
grab_party_mon 0                   # 整个 0x64 字节的槽（含未加密尾巴）
load route1_grass.ss1
put_party_mon 0                    # gPlayerParty = 0x02024284（visual.lua 的 PARTY_SLOT0）
save route1_slice.ss1
```

`MON_DATA_LEVEL` 读的是**明文字节** +0x54（src/pokemon.c:2911）、`MON_DATA_HP` 读
+0x56，所以尾巴必须一起搬（`grab_box_mon` 只搬 0x50 字节，不够用）。

### 1.2 `Slice` 的帧账（谁在哪一帧上屏）

`Task_Slice`（0x080D316D）→ `sSlice_Funcs = {Slice_Init, Slice_Main, Slice_End}`
（ROM 里表在 `0x083FA4E8`，指针 0x080D31A5 / 0x080D3221 / 0x080D32ED，disassembly
见 `/tmp/m1012/analysis/dis.txt`）。逐帧探针 `/tmp/m1012/probe/sliceprobe.lua`
（每帧 PNG + `gScanlineEffectRegBuffers[0]/[1]` = 0x02038700 / 0x02038E80，M1008
扫出来的地址）+ 该存盘的任务表：

| 帧（探针 k） | 任务/时钟 | 缓冲 `b1`（= 那一帧屏上用的那一份） |
|---|---|---|
| 75..106 | `Task_Intro`（32 帧灰闪，`data[1]` = 8） | 全 0（`ScanlineEffect_Clear` 之后） |
| 107 | 交接帧（intro 任务没了，BT 还在等） | 全 0 |
| 108 | `Transition_StartMain` 建 `Task_Slice`（priority 0，插在跑着的任务**前面**，`RunTasks` 这一帧走不到它）；`Task_Slice` 的 `data[0] = 0` | 全 0 |
| 109 | `Slice_Init` + `Slice_Main` #1（`Task_Slice` 的 `while` 循环一帧里跑两个）：Init 把 `buffers[1][i] = cameraX`、`[i+160] = DISPLAY_WIDTH` 直接写进去 | Init 值（`0x40` / `0xF0`）——屏上还是场地自己的行 |
| 110 | `Slice_Main` #2 | **Main #1** 的值（`0x3f`/`0x41`、`0xEF`/`0x1F1`，effX = 1） |
| 110 + n | `Slice_Main` #(n+1) | **Main #n** 的值 |
| 146 | （`Task_Slice` 已在 145 帧的 `Slice_End` 里销毁） | Main #37（effX = 240，所有窗口都空 = 整片黑） |
| 147..150 | — | 仍是 Main #37 的黑（`FadeScreenBlack` 的 16 帧渐变在这个全黑窗口下看不见） |

**一笔账：`Slice_Main` 写的是 `buffers[0]`，上屏的是 `buffers[1]`** ——
`VBlankCB_Slice` 的 `if (sTransitionData->vblankDma) DmaCopy16(3, buffers[0],
buffers[1], DISPLAY_HEIGHT * 4)`（disassembly：DMA3，src 0x02038700、dst
0x02038E80、cnt 0x80000140 = 320 个半字）才是把行搬到 HBlank 回调和 `WIN0H` DMA
面前的那一步，**所以一帧的 `Slice_Main` 写的东西下一帧才上屏**；`Slice_Init` 的
直接写（`cameraX` / `DISPLAY_WIDTH`）是它自己那一帧屏上的东西。`Slice_End` 与
`Slice_Main` #37 同帧跑（`tEffectX >= DISPLAY_WIDTH` → `tState++` → `while` 循环
里紧接着 `Slice_End`），所以**最后一帧之后还有两帧**显示 Main #37 的行（`Slice_End`
的 `FadeScreenBlack` + `Transition_WaitForMain` 发现任务没了的那一帧）。逐帧 oracle
的窗口因此是 **72 帧**（32 灰闪 + 1 交接 + 37 个 Main + 2 帧 End），与 ROM 帧逐帧
对齐（见 §4）。

### 1.3 行账：屏上第 y 行读缓冲的哪一行，第 0 行两条账怎么算

探针逐帧读 `b1`、逐帧 shot，对每帧每个像素比"黑/不黑"（阈值每通道 ≤ 8，
`winIn = WININ_WIN0_ALL`、`winOut = 0`：窗口内是内容、窗口外是黑 backdrop）：

| 候选 | 全帧失配（k=110..146，37 帧 × 38400 px） |
|---|---|
| **`b1[y-1]`（屏上第 y 行读缓冲第 y-1 行）** | **1715 px（0.121 %）** |
| `b1[y]` | 499 317 px（35.1 %） |
| `b0[…]` 各候选 | 2.8 % 起 |

也就是说 `Slice` 与 M1008 量过的其它逐行 body 同一笔账：**屏上第 y 行（y ≥ 1）
读缓冲第 y-1 行**（HBlank 回调在那一行画完之后才进，写进去的值从下一行生效）。
行内的 ±方向也与 `Slice_Main` 写缓冲的下标奇偶一致：缓冲奇数行 = `cameraX + tEffectX`
（内容向左），偶数行 = `cameraX - tEffectX`（内容向右），于是屏上奇数行读缓冲偶数行
（内容向右）、偶数行读缓冲奇数行（内容向左）—— 端口 `slice_transition` 的
`if y & 1 != 0 { +x }` 正是这笔账。

**第 0 行是唯一没有"上一行"可读的行**，它的两个寄存器各自留了上一帧最后那笔写：

| 第 0 行的寄存器 | 实测 | 证据级别 |
|---|---|---|
| `WIN0H` | **上一帧的缓冲第 159 行窗口值**（`b1[k-1][319]` = 上一帧显示的 `240 - tEffectX`）：37 帧 **0 px** 失配。候选：本帧 `b1[k][319]` 错 240 px、上上帧错 472 px、Init 的 240 错 2591 px、没有窗口错 6289 px | 像素级 |
| `BG1/2/3HOFS` | **本帧显示的 `DISPLAY_WIDTH - tEffectX`**（= 缓冲里奇数行窗口那个值）：26 帧逐帧 **err 0.0**（逐特征对位）；同一帧用"上一帧的"差 1 px × 26 帧 | 像素级 |

第 0 行 **`BGxHOFS` 的机制没识别出来**：ROM 里唯一的写者 `HBlankCB_Slice`
（0x080D33C0，disassembly 与参考源码逐条一致：`ldrh r0,[0x04000006]` → `b1[0x780 + VCOUNT]`
→ `0x04000014/18/1C`）在第 0 行那一格留下的是 `b1[k-1][159] = cameraX + tEffectX`
（符号相反）；`b0[159]`/`b0[319]`/`BG1..3HOFS` 直接 poke 都**动不了**第 0 行的内容
（`/tmp/m1012/probe/slicepoke.lua`、`slicepoke319.lua`、`regpoke.lua`、`reg1.lua`；
poke 通路本身用 DISPCNT 的 forced-blank 验证过：poke 后屏幕确实变白），而 poke
`WIN0H` 只改窗口、不改内容。**端口的实现按实测的像素行为落**（`SliceState::row0_scroll`
= `DISPLAY_WIDTH - tEffectX`），机制记在 §5.1。

### 1.4 顺带核实的 M1008 §5.1（`Swirl` 的空边）

M1008 §5.1 记的是"`Swirl` 空边原作是 BG 图 256 宽回卷、端口画黑边"。本片**没有**
量这一条（它不属于 `Slice` 的行账，跑偏不在本片范围内）：只把它的证据链核到
M1008 的 `scroll_cols.py` 输出（`/tmp/m1008/analysis/scroll.txt`）——那里横向预测
要按 `mod 256` 才拟合得上（残差 31.9 对 649.5），说明原作那一支的确是回卷，端口
的黑边仍是**未收的差**，留给下一片（§5.3）。

## 2. 端口改动

### 2.1 `crates/firered-data/src/battle_transition.rs`（`SliceState`）

| 位置 | 改动 |
|---|---|
| `SliceState` | 新增 `prev_x` / `main_x` / `state` / `end_frames`：把 §1.2 的帧账落成状态机 —— 第一帧 = `Slice_Init` + `Slice_Main` #1（它的行就是屏上的第一帧），之后每帧一个 `Slice_Main`；`tEffectX` 到 240 之后两帧仍是 Main #37 的行（End 的两帧），再下一帧 `done` |
| `SliceState::row0_window(w)` | `w - prev_x`：第 0 行的 `WIN0H` = 上一帧显示过的 `DISPLAY_WIDTH - tEffectX` |
| `SliceState::row0_scroll(w)` | `w - effect_x`：第 0 行的 `BGxHOFS`（实测口径，机制见 §5.1） |

`SliceState` 原来的 `step()` 是"每帧推进一帧、立刻上屏"，与 §1.2/§1.3 的帧账差
两帧（端口早两帧）；现在 `effect_x` 的含义固定为"这一帧屏上是多少"。

### 2.2 `crates/firered-app/src/game.rs`

| 位置 | 改动 |
|---|---|
| `slice_transition(fb, effect_x, row0_window)` | 行 1..159 的 ±× 位移不变（原先从第 0 行也过一遍，现在只走 `1..h`）；新增**第 0 行的窗口**：从 `row0_window` 起往右涂黑（`winOut = 0`） |
| `FireRedGame::slice_row0(fb, cam_y, scroll)`（新） | 第 0 行的**内容**：原作第 0 行上屏的是 `BGxHOFS = DISPLAY_WIDTH - tEffectX` 的内容 —— 那是端口自己那一帧**没有**的地图内容（要再往右 ~176 px），所以这里用同一套 `draw_metatile` 两趟（底层 + `overlay_top` 的顶层）按 `scroll` 这个相机把那一格元块重画到一块 scratch，再把 scratch 的第 0 扫描线拷进 `fb` |
| `FireRedGame::slice_shift()`（新） | 这一帧要位移多少（只有野生切换是 `Slice` 且 `tEffectX > 0` 时才是 `Some`）——`draw_field` 用它决定"两趟元块先画完再位移、最后画精灵"的顺序 |
| `draw_field` 的 Pass 1/2/3 | **OBJ 层不跟着位移**：原作只写 `BG1/2/3HOFS`，精灵（玩家、草叶晃动、尘）不动。端口的 `draw_field` 于是把两趟地图元块（`draw_metatile` 的底/顶）连着画完，再 `slice_shift_rows`，**最后**才 `draw_field_sprites`（非 `Slice` 帧的顺序一字未改）。代价：`Slice` 期间顶层不再遮精灵（玩家脚下的高草），记在 §5.2 |
| Slice 分支（绘制） | 先 `slice_row0`（只在 `effect_x > 0`，即真正开始推之后；灰闪帧与 Init 帧的第 0 行是场地自己的），再 `slice_window`（只涂两条窗口带；位移已经在 `draw_field` 里做完） |
| 新单测 `the_slice_pass_shifts_every_row_but_the_first` | 拿一条已知的行（x = 0..240）钉住：第 1 行（读缓冲第 0 行）向右 8、第 2 行向左 8、第 1 行左侧那条被窗口让出来的黑带、第 0 行**不被位移**且窗口从 `row0_window` 起涂黑 |

### 2.3 明确**没有**改的

* `Slice` 之外一个 body 都没动（`WhiteBarsFade`/`AngledWipes` 的 83/109 帧窗口
  原样；`Wave`/`Ripple`/`Shuffle`/`Swirl`/`ClockwiseWipe`/`BigPokeball` 的行账与
  M1008 的落法一字不改）。
* **OBJ 层**：原作的 `Slice` 只写 `BG1/2/3HOFS`，精灵（玩家、草叶晃动）**不跟着
  位移**；端口的 `slice_transition` 是对**整帧**做的后处理，精灵像素也跟着位移。
  这一笔没修（要拆成"地图层先移位、精灵后画"的绘制顺序改动），**如实记在 §5.2**，
  并落在新场景的第二条排除带里（那条带 = 精灵所在的行，与 M1006 登记的高草晃动
  带同址）。
* 场地的**活动图块**：原作在 `Slice_Init` 把 `SetVBlankCallback(VBlankCB_Slice)`
  之后就不再跑 `VBlankCB_Field` 的 `TransferTilesetAnimsBuffer`（动画冻结），端口
  仍在按帧推进 —— 与 M1006 同一笔老账，同样落在第一条排除带里。

## 3. 逐帧表（改前 / 改后）

场景 `battle_transition_slice`（72 帧 = 32 灰闪 + 1 交接 + 37 Main + 2 End），
两侧都是"`press RIGHT`/`warp` 到 (12,7) 走四步遇敌、第一帧灰闪起逐帧一张"，
capture i 对 shot i。数字是 oracle 的判决计数（逐通道和 > 24 的像素）。

| 帧 | 改前（M723 的"立刻上屏 + 整帧后处理"） | 中间版（只把行账/第 0 行修上：`/tmp/m1012/oracle`） | **最终版**（`/tmp/m1012/s2`，本片） |
|---|---|---|---|
| 0..31（灰闪） | 61..345 px（两条排除带内） | 同 | **0 px** |
| 32..68（交接 + body） | 9 367..13 735 px | 147..555 px（精灵层被一起位移） | **21..147 px**（§5.4 的第 0 行残余 + 两条排除带） |
| 69 | 1 280 px | 1 280 px | **1 280 px**（唯一超判决线的一帧，§5.5） |
| 70..71（End） | 0 px | 0 px | 0 px |

改后那 36 帧的残余（21..147 px/帧）全部落在第 0 行（`slice_row0` 的重画，
44..147 px）与两条排除带（活动图块 155..213、玩家/草叶精灵 78..132，
见 `SCENE_EXCLUDE`）；**带外**的行 1..159 逐帧 0 px。唯一超线的是第 69 帧：
ROM 自己最后两个 `Slice_Main`（`tEffectX` 232 / 240）各上屏**两帧**（实测：
第 68/69 帧的行黑都是 232、第 70/71 都是 240），端口每个 Main 只上屏一帧，
于是那一帧差一整段 8 px 窗口（8 列 × 全屏 = 1280 px）。

完整逐帧表：`/tmp/m1012/s2/report.json` 的 `battle_transition_slice.frames`。

## 4. 门控（真实数字，场景已 parked）

四道门都跑的是**最终源码**这一版（app/data/content 串行，oracle 与 playthrough
并发跑了两条独立的驱动器）；没有跑 `scripts/battery.sh`（提交前的事）。

| 门控 | 结果 | 证据 |
|---|---|---|
| `cargo test -p firered-app --lib` | **1470 passed / 0 failed / 10 ignored**（1469 基线 ＋ 1 条新的 `the_slice_pass_shifts_every_row_but_the_first`） | `/tmp/m1012/app-tests.log` |
| `cargo test -p firered-data --lib` | **319 passed / 0 failed / 0 ignored**（318 基线 ＋ 1 条新的 `the_slice_row0_reads_the_previous_frame_window_and_the_current_scroll`） | `/tmp/m1012/data-tests.log` |
| 视觉 oracle（**77 场景**，严格） | **77/77 pass**、`strict_ok: true`、`calibration_ok: true`、`needs_review: []`、890.7 s；非零只有 `battle_transition_trainer` 的 **2 px**（0.0052 %，最差帧 73 —— M1007 的老账，**没有变差**），其余 76 张逐张 0 px（`battle_transition_slice` **不在 `SCENES` 里**，见下） | `/tmp/m1012/oracle2/report.json` |
| 内容回归 | **37/37 pass**（`/tmp/m1012/content2/`，最终源码这一版跑的；`/tmp/m1012/content/` 是旧那版） | `/tmp/m1012/content2/report.json` |
| playthrough | **pass，13/13**（`reached` 全 13 个里程碑）、**battles 431**、**whiteouts 16**、1398.7 s —— 与 M1011 的 431 / 16 逐项一致（本片改的都是切换绘制与它的时钟，不碰世界状态） | `/tmp/m1012/playthrough2/first-clear-report.json` |

### 4.0 提交前那一轮的电池

**全部 PASS，49 分 4 秒**（证据 `/tmp/m1012/battery/`，日志 `/tmp/m1012/battery-run.log`）——
app_tests 1470 passed / 0 failed / 10 ignored（47s）、data_tests **319**（2s）、web_check、
content 37/37（51s）、oracle **77 场景严格**（880s，`strict_ok: true`、`calibration_ok: true`、
`needs_review: []`，非零仍只有 `battle_transition_trainer` 那 2 px 老账）、
playthrough 13/13（1436s，与本节两跑一致：431 战 / 16 白屏）、field_move 及其余 13 个对照
阶段全过；`blocking` 只出报表不门控。电池的 oracle 说明里写明了 `battle_transition_slice`
是 parked（可 `--scenes` 单跑）。

### 4.1 `battle_transition_slice` 是 **parked** 的

场景本身**不在 `SCENES`**（默认的 77 场景严格 oracle 不跑它），所以四道门全绿
不靠它；`SEQUENCE_SCENES` / `SCENE_SEQ_FRAMES`（72）与 `SCENE_EXCLUDE` 里它那
两条带都保留 —— 单跑：

```
python3 scripts/visual_oracle.py --scenes bedroom,battle_transition_slice \
    --output /tmp/m1012/s2      # 41.2 % → 3.33 %（见 §3 的逐帧表）
```

**为什么 parked**：它还有一笔**唯一超判决线**的残差 —— 第 69 帧 1 280 px
（3.33 % > 0.5 %）。其余 36 个 body 帧 21..147 px 全在线下、32 帧灰闪 0 px。
那一帧的账是量实的（§5.5：ROM 最后两个 Main 各上屏两帧，端口一帧），但**机制
没量出来**，所以按 M1012 的规矩**不为了变绿去裁窗口/加带/放宽阈值**，先把它
从 `SCENES` 里摘出来、把行账修复与精灵层的修复留在源码里（见 §2），残差留给
下一片。

## 5. 遗留（都是量实过的）

1. **第 0 行的 `BGxHOFS` 机制**：实测口径（`DISPLAY_WIDTH - tEffectX`，本帧）是
   **像素级**的（26 帧逐帧 err 0.0），但 ROM 里找不到写这条寄存器的那一笔 ——
   `HBlankCB_Slice`（0x080D33C0，disassembly 与参考源码逐条一致）留下的是
   `cameraX + tEffectX`（符号相反）；`b0[159]`/`b0[319]`/`BG1..3HOFS` 的 poke
   都改不动它（poke `WIN0H` 只改窗口）。端口按实测行为实现。
2. **`Slice` 期间的顶层遮挡**：端口的 `Slice` 把地图两趟元块连着画完再位移、
   最后画精灵（因为原作只写 `BGxHOFS`、OBJ 层不动），代价是**推的过程中顶层
   不再遮精灵**（玩家脚下的高草）。改前那一版相反（整帧后处理：精灵被一起
   位移 ✗，200..280 px/帧落在排除带里）。真正的修法是"地图层各自位移、精灵夹
   在两层之间"，要重写绘制顺序，留给下一片。
3. **`Swirl` 的空边仍是黑边**（M1008 §5.1）：本片只核了 M1008 的证据链（横向
   预测要 `mod 256` 才拟合得上），没改。
4. **第 0 行的重画残余 44..147 px/帧**：`slice_row0` 把拓扑、方向、
   `DISPLAY_WIDTH - tEffectX` 都对上了（改前是整行 240 px 全错），残余集中在
   活动图块那几格（第一条排除带）与逐行窗口边界的 1 px。
5. **第 69 帧的 1 280 px**（唯一的红线帧）：ROM 的**最后两个** `Slice_Main`
   （`tEffectX` 232 与 240）各上屏**两帧** —— 实测每帧的行黑（= 窗口宽度）：
   第 67 帧 217、68 帧 232、**69 帧 232**、70 帧 240、71 帧 240，第 69 帧不是
   240 的全黑；行 0 的窗口也照常推进（23 → 8 → 0）。端口现在每个 Main 只上屏
   一帧，第 69 帧因此差一整段 8 px 窗口。`Slice_Main` 只写缓冲（disassembly 核
   过）、`Slice_End` 与 Main #37 同帧，所以"为什么多一帧"没量出来 —— 这一笔
   就是 parked 的原因（§4.1）。
6. **`Slice` 的第一帧口径**：ROM 的第一帧效果帧（`tEffectX` = 1）是交接帧的
   **下一帧**（第 33 帧，逐帧 shot 的 ±1 位移），端口按同一相位对齐；探针缓冲
   读数与逐帧 shot 的相位差在 §1.2 的表里如实保留（`b1[k]` 与 PNG 的配对在
   M1008 验证过，本片复跑也对上）。

## 6. 证据清单（都在 `/tmp/m1012/`）

| 路径 | 内容 |
|---|---|
| `probe/graft.lua` | 造 `route1_slice.ss1`（L10 + 整槽搬运）的过程与读数（`gPlayerParty[0]` 的前后） |
| `probe/sliceprobe.lua`、`shots/slice/`（150 帧 PNG + `buf.tsv` + `tasks.tsv`） | 主探针：逐帧 PNG + 逐帧任务表 + `buffers[0]/[1]`；`data[1]` 打印出 8 |
| `probe/slicepoke.lua`、`slicepoke319.lua`、`regpoke.lua`、`reg1.lua`、`winpoke.lua`、`writetest.lua`、`shots/poke*`、`shots/regread`、`shots/win0h55` | 第 0 行机制的排除实验（`b0[159]`/`b0[319]`/`BG1..3HOFS`/`WIN0H` 的 poke + DISPCNT 变白的通路验证） |
| `analysis/slice_rows.py`、`slice_rows.txt` | 全帧逐行候选拟合（`b1[y-1]` 0.121 % vs `b1[y]` 35.1 %） |
| `analysis/slice_row0.py`、`slice_row0.txt` | 第 0 行的窗口候选（`b1[k-1][319]` 0 失配）与逐帧内容位移（26 帧 err 0.0） |
| `dis.sh`、`mkelf.py`、`analysis/dis.txt` | ROM 反汇编（`Task_Slice` / `Slice_Init` / `Slice_Main` / `VBlankCB_Slice` / `HBlankCB_Slice`，Thumb，`llvm-objdump`），用来核参考源码 |
| `scene2..scene6/`、`oracle-scene/` | 端口改动的逐版对照（scene4 = 改前 35.8 %，scene6 = 改后） |
| `oracle/`、`content/`、`playthrough/`、`gates.log`、`app-tests.log`、`data-tests.log` | 四道门的证据 |
