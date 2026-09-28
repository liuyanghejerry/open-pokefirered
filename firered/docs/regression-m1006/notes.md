# M1006 — 野生遇敌的战斗切换（battle transition）逐帧门控（整屏 0 px：83 → 0）

日期：2026-09-28。每一次野生遇敌都会先播这段切换，而 oracle 此前**一张场景都没
覆盖它**：`battle_intro`/`battle_sendout`/`battle_throw` 都停在切换**之后**。本片在
1 号道路的草丛里走出一次真的野生遇敌，把 `Task_Intro` 的 32 帧灰闪 + 链条的交接
帧 + body `WhiteBarsFade` 的 51 帧（共 **83 帧**）逐帧对起来，登记成场景
`battle_transition`，并把路上量到的**七处**端口时序/算式缺口全部收掉（§2 的 2.1 混合对象、2.2 的四笔时钟、
2.3 行映射、2.4 寄存器算式）—— 从改前
的 **1 754 888 px（79/83 帧非零，最差 38 400 px/帧）** 收到**每一帧 0 px**（判决计数；两条排除带
只盖窗外那两块场地动画，见 §2、§5）。

## 1. 场景设计

### 1.0 这一场量的是哪次遇敌、哪个 body

两侧都从 1 号道路 (12,7) 的草里出发（ROM 是 M996 建的 `route1_grass.ss1`，端口是
同一个位置的 `warp` 注入），**按住 RIGHT** 走四步到 (16,7)，第 72 帧落步、当帧
遇敌。这个输入带下遇敌是确定的（`Random()` 由固定 savestate + 固定输入带决定）：

* **ROM** 的这次遇敌走 `sBattleTransitionTable_Wild[NORMAL]` 的 **row[1]
  （`B_TRANSITION_WHITE_BARS_FADE`）** —— 因为 `route1_grass.ss1` 的 party 是**空
  的**（`/tmp/m1006/probe/party_probe.lua` 用 mGBA 读 `gPlayerParty`(0x02024284)
  的 +0x54 等级/+0x58 上限：六个槽全 0），`GetSumOfPlayerPartyLevel(1)`
  （src/battle_setup.c:542-556）因此是 **0**，而 1 号道路的野生等级是 2..5
  （`src/data/wild_encounters.json`：`3/3/3/3/2/2/3/3/4/4/5/4`），`enemyLevel < 0`
  永远假 ⇒ 永远 row[1]。body = **六条白条扫过 + 整片调色板变白 + 变黑**。
* **端口**"没有 POKéMON 就不掷表"，所以给一只 **hp = 0 的 L5 CHARMANDER**：它的
  `lead_level`（`game.rs` 的 `.find(|m| m.hp > 0)…unwrap_or(0)`）也是 **0** —— 与
  ROM 的空 party 同一个数，同一条 row，于是 `enc.id == 19`（0x13，
  `WhiteBarsFade`），与原作一致。

### 1.1 两侧的驱动

* **ROM 侧** `rom_battle_transition_scene_lines`：`route1_grass.ss1` + `wait 30` +
  `press RIGHT` + `wait SCENE_TRANS_ROM_WAIT`(= 76) + 83 张逐帧 `shot`。帧号以
  `press RIGHT` 之后的第一帧为 f0：f0..f7 是 8 帧 `PlayerTurnInPlace` 的 beat
  （`PostBattle…`，M994），f8..f71 是四次 16 帧的步子（四次落步的 diff 各 12..14
  k px），f72 是落步那一帧，**f73..f75 三帧静止**（场被锁住、画面没变），
  **f76 起是第一次灰闪**（`Task_Intro` 的 `TransitionIntro_FadeToGray` 第一次
  `BlendPalettes`）。窗口 = f76..f158 = **83 帧**。
* **端口侧**（`rust_scenes` 的 `battle_transition` 块，自己的 server）：`m01_boot`
  → `give_pokemon CHARMANDER 5 hp=0` → `face down` → `warp Route1 (12,7)` →
  `step(SCENE_TRANS_SETTLE = 462)` → 按住 RIGHT。debug server **每按一帧必跟一帧
  全松**（`debug_frame_input`），所以按在 actor 空闲的那些帧上：转向 beat 的按下帧
  + `step(6)`，然后四次「按下帧 + `step(14)`」（每步 16 帧）—— 第 72 帧落步、
  当帧 `pending_encounter`、**第 73 帧 `intro.frame == 1`**（第一帧灰闪）。窗口从
  那一帧起、每帧一张 `capture_frame`（之间 `step(1)`，队列空 ⇒ 一帧就是一帧）。

### 1.2 相位怎么对齐：两端都从"第一次灰闪"起，一一对应

量出来的（不是推的）：端口的 **clock 72 = 落步那一帧**、**clock 73 = `intro.frame`
1**，与 ROM 的 **f72 / f76** 落在同一张画上 —— 两侧的窗口因此是
`rom f{76+i}` ↔ `ours f{i}`，逐帧一一对应（`/tmp/m1006/probe/probe_port_seq.py`
把每一帧的 `x/y/mode/enc` 都记在 `clock.json` 里：`f=73` 那一行是
`mode=encounter, enc={frame: 1, id: 19}`）。

那条 **3 帧的差**（ROM 的落步 f72 到第一帧灰闪 f76 之间有三个静止帧，端口只有一
个）不是相位差，是**原作自己的链条延迟**：`Task_BattleTransition` 在遇敌那一帧建
起来，`Transition_StartIntro` 建 `Task_Intro`（priority 4）与 intro 子任务
（priority 3），两次灰闪跑完 32 帧之后子任务自毁，`Task_Intro` 下一帧才看到
`IsIntroTaskDone`、`Transition_WaitForIntro` 再下一帧才 `Transition_StartMain`
把 body（priority 0，插在运行中的任务**前面**，`RunTasks` 那一趟走不到）建起来
—— body 的 `Init` 于是落在**再下一帧**。这一段见 §3.1 的
`INTRO_HANDOVER_FRAMES`：端口原来把 body 直接放在第 33 帧，量出来早了一帧。

### 1.3 窗口为什么是 83 帧、为什么两端都从灰闪起

* 32 帧灰闪（`INTRO_BLINK_FRAMES`：`CreateIntroTask(0,0,2,2,2)`，`tBlend` 每帧
  ±2、两次来回）+ 1 帧链条交接（§1.2）+ 51 帧 body
  （`WHITE_BARS_FADE_FRAMES`）= **83**。窗口不裁：灰闪那 32 帧是任务书点名的
  `Task_Intro`，body 的 51 帧里既有白条扫过、也有整片变白与变黑，少一帧就少一段
  时间线；代价是每侧每帧一张 PNG。
* 窗口**从灰闪第一帧起**、不从落步起：那三帧静止帧在端口侧不存在（端口当帧遇敌、
  当帧锁场），把落步帧算进来只会让"相位"变成两边不同的东西。

### 1.4 场地的相位：`SCENE_TRANS_SETTLE = 462`

窗口里的**场地**也要对：`gTileset_General` 的 `Flower`（counter 每帧 +1、到 640
回绕；花图每 16 帧换一张、5 张一轮 —— src/tileset_anims.c:176-188、:227-230）与
玩家最后一步踩出来的**高草晃动**。ROM 的 counter 是全局的（`route1_grass.ss1`
载入时 430，见 `SCENE_GRASS_SETTLE` 那段注释），端口换图清零，所以相位靠"各走
多少帧"凑：端口从 warp 到窗口第一帧走 `SETTLE + 73` 帧，量出来 **462** 让花丛
**逐帧 0 px**（447 / 462..464 / 479 都试过；花图差一帧就是整片不一样）。这一场只在窗外那两块场地动画上留了
两条排除带（1154 px），带外的每一帧都是 0 px。

## 2. 逐帧表（改前 / 改后）

### 2.0 总表

| 段 | 帧数 | 改前（每帧 px 的 min..max） | 改后 |
|---|---|---|---|
| f00..f06（第一次灰闪的上升段） | 7 | 10633..33995 | 0 |
| f07（blend 0 的那一帧） | 1 | 0 | 0 |
| f08..f22（上升尾 + 下沉 + 第二次上升） | 15 | 185..34008 | 0 |
| f23（blend 0） | 1 | 0 | 0 |
| f24..f30（第二次下沉 + 归零） | 7 | 10650..33989 | 0 |
| f31..f35（灰闪之后、body 头几帧） | 5 | 217 | 0 |
| f36..f42（白条起扫） | 7 | 5326..16492 | 0 |
| f43..f55（白条扫过 + 整片变白） | 13 | 17667..35592 | 0 |
| f56..f70（变白后段） | 15 | 6592..31397 | 0 |
| f71..f72（全白） | 2 | 0 | 0 |
| **f73..f82（`WhiteBarsFade_End` 变黑到全黑）** | **10** | **37920..38400** | **0** |
| **整段 f00..f82** | **83** | **1 754 888** | **0** |

改后每一帧 0 px（`/tmp/m1006/oracle/report.json` 的
`battle_transition.frames`：83 条、`diff_pixels` 全 0、`worst_frame` 0、
`best_offset [0,0]`）—— 判决计数，两条**排除带**在窗外那两块场地动画上
（`SCENE_EXCLUDE`，1154 px = 屏的 3.0 %）；带外 83 帧逐帧 0 px，带内的原始残差是
每帧 0..217 px（见 §5 的第 6、7 条）。

改前的数（`/tmp/m1006/table.txt` 的 `seq` 那一列，83 帧里 79 帧非零）也是本片
每一次改动的对照：每做掉一块，非零帧与最差帧就往下走 ——

| 步 | 改动 | 整段总 px | 最差帧 |
|---|---|---|---|
| seq | 改前 | 1 754 888 | 38400（f73..f82） |
| seq2 | + `apply_palette_fade` 改 5 位 `BlendPalette`、+ 白条的两个时钟 | 1 096 727 | 38400 |
| seq3 | + `lighten` 的行映射（+1 行） | 1 086 185 | 38400 |
| seq4 | + 链条交接帧 | 356 444 | 38400 |
| seq5 | + 变白与变黑**串起来**（原来只画了变白） | 318 524 | 38400 |
| seq6 | + 亮度寄存器的 mGBA 算式（8 位、逐字节掩码） | 11 324 | 241 |
| **oracle** | 最终源码 + oracle 自建的 savestate | **0** | **0** |

（seq..seq6 是对着 `/tmp/vo-states` 里那份**旧的**缓存 savestate 量的；oracle 那一
跑按自己的指纹重建了 savestate，两处场地的相位因此不同 —— 最终门控是最后那一行。）

### 2.1 灰闪：混合对象错了（32 帧，每帧 3 万 px）

差异像素在整屏（bbox 全屏），逐像素看是**每个像素都差一个 5 位档**：例如源色
`(14,25,20)`（5 位）在 ROM 里混成 `(13,23,18)`、端口混成 `(13,23,19)`。

* **原作规则**：`Task_BattleTransition_Intro` 的 `TransitionIntro_FadeToGray` /
  `FadeFromGray` 调 `BlendPalettes(-1, tBlend, RGB(11,11,11))`，混的是**调色板
  条目**、在 **5 位**域里做 `c + (((target - c) * coeff) >> 4)`
  （src/blend_palette.c:5-24），末了由硬件把那 5 位展开上屏。
* **端口原来**的 `apply_palette_fade` 是**整帧缓冲的 8 位线性插值**
  （`(px*(16-c) + target*c)/16`，target 取 `(11/31)*255 = 90`）—— 对纯白源往黑/
  白里做的那几条淡（warp 的 `apply_black_fade` 那条路）恰好落在同一档上，灰闪这条
  不行：5 位的算式与 8 位的算式在 `(31 - c) * coeff` 的取整上差一位。
* **改法**：`apply_palette_fade` 改成原作的算式（5 位 + 算术右移，`fade_level`
  先还原成整数 `coeff = round(level * 16)`、颜色还原成 5 位
  `round(color * 31)`），复用 `fade::blend5`。

### 2.2 body 的时钟：白条的三个一帧账（51 帧）

灰闪收掉之后 body 仍是每帧一两万 px（f73..f82 是整屏 38400）。逐帧量下来是
**三处各一帧**的账，全部按原作代码与实测钉死：

**(a) 链条的交接帧**（§1.2）：`Task_Intro` 与 intro 子任务各自晚一帧才看到对方
结束，`Transition_StartMain` 建的 body（priority 0）当帧不跑 —— body 的 `Init`
比端口的旧模型晚一帧。改法：`INTRO_HANDOVER_FRAMES = 1`（`game.rs`），端口在
第 33 帧只画那一帧的场（blend 已经是 0，画面上与第 32 帧逐字节相同）。

**(b) 白条的 sprite 回调跑在 `WhiteBarsFade_StartBars` 那一帧**：`OverworldBasic`
的顺序是 `RunTasks()` → `AnimateSprites()`（src/overworld.c:1396-1418），而
`StartBars` 正是在 `RunTasks` 里把六条白条建出来的 —— 它们的回调同一帧就跑了一
次（delay 各减一 / delay 0 的那条直接写第一笔）。端口的 `WhiteBarsFadeState`
原来在 state 2（`WaitBars`）才开始 `step_white_bar`，于是**六条白条每次都晚一帧**
（实测：六条带的首帧全比 ROM 晚一帧）。

**(c) `WaitBars` 读的 counter 是**上一帧**回调留下的**：同一份顺序（任务在前、
回调在后），所以那一帧的 `counter >= NUM_WHITE_BARS` 要看的是上一帧的回调结果，
端口原来在同一帧里先跑白条再看 counter ⇒ 白与变黑各早一帧。

改法都在 `crates/firered-data/src/battle_transition.rs` 的
`WhiteBarsFadeState`：state 1（StartBars）也 `tick_bars()`、state 2 先查 counter
再 `tick_bars()`（新函数 `tick_bars` 就是那一趟 `AnimateSprites`）。总长度仍是
51 帧（`WHITE_BARS_FADE_FRAMES` 不变 —— 一处提前一帧、另一处推后一帧，正好抵消）。

**(d) 变白与变黑要串起来**：`lighten()`（state ≥ 3 时返回 16，即整片调色板白）
与 `darkness()`（`WhiteBarsFade_End` 的 `bldY` 斜坡）在末尾**同时**非零，端口原来
的写法是 `if light > 0 { … } else if dark > 0 { … }` 的**二选一** ⇒ 变黑那 10 帧
整屏 38400 px。改法：先混白、再在结果上混黑（原作也是这么两趟：`WaitBars` 的
`BlendPalettes(…, 16, RGB_WHITE)` 之后 `BlendToBlack` 把 `BLDCNT` 换成
`DARKEN`）。

### 2.3 亮度寄存器的行映射：`HBlankCB` 写的是**下一行**（+1 行）

`HBlankCB_WhiteBarsFade` 在**当前行**的 HBlank 里把 `REG_BLDY` 写成
`gScanlineEffectRegBuffers[1][VCOUNT]`（src/battle_transition.c:2496-2502），而那
一行的像素**已经画过去了** —— 于是白条在缓冲里写的那 27 行，亮的是屏幕上
**下一行**起的 27 行。实测（ROM 逐行onset）六条带落在屏幕行
`0..27 / 28..54 / 55..81 / 82..108 / 109..135 / 136..159`，对应的 delay 是
`0/9/15/6/12/3` —— 也就是缓冲的第 y 行亮屏幕第 y+1 行、屏幕第 0 行用缓冲的第 0
行（`VCOUNT` 的 HBlank 序列里没有第 −1 行）。改法：`lighten(y)` 读
`self.bldy[y.saturating_sub(1)]`。

### 2.4 亮度寄存器的算式：8 位、逐字节掩码（`_brighten` / `_darken`）

收完前三块之后剩下的差值都落在**被照亮/变暗的那些像素的值**上，而且是**逐通道**
的：例如源 5 位 `(7,11,2)` 在白条的 L=3 下 ROM 是 `(11,15,7)`、端口是 `(11,14,7)`
—— 绿通道高一步，而 5 位的 `v + ((31-v)*3 >> 4) = 14` 给不出 15。

量出来的是 oracle 的渲染器自己的算式：mGBA 的 32 位构建（Homebrew 的 libmgba）
把颜色存成 **BGR8**（红在 bit 0-7、绿 8-15、蓝 16-23），`_brighten` / `_darken`
（src/gba/renderers/software-private.h）把一条通道**连着它的位移**掩出来、在
**8 位**里做 `a ± (…)/16`、再掩回去 —— 位移让绿与蓝把进位/借位留在了下面那个字节
里、掩码把它丢掉：

* 变亮：`a + ((0xFF - a) * bldy) / 16`（`a` 是该字节值）—— 源 11（`expanded` 90）
  在 bldy 3 下是 `90 + (255-90)*3/16 = 120`，5 位档 15 ✓（ROM 的帧就是 120）；
* 变暗：`a - (a * bldy) / 16` —— 纯白屏按 1 变暗是 `(240, 239, 239)`（绿/蓝被掩
  掉一次借位），**不是** `(240,240,240)`；ROM 的 f73..f82 逐字节就是这个三元组
  （f73 `(240,239,239)`、f74 `(208,207,207)`、…、f81 `(16,15,15)`）。

改法：`game.rs` 的 `white_bars_fade` 加 `blend_byte(v, shift, lift, amount)`
（每个通道一次），并且把端口 art 的 `v * 255 / 31` 先用 mGBA 的
`(v << 3) | (v >> 2)` 展回 8 位（M866 的约定）。变亮那一趟用 8 位算式之后与
`(v<<3)|(v>>2)` 的老写法在 99.6% 的通道上一致（`/tmp/m1006` 的模型拟合：
38 236/38 400），剩下 0.4% 正是掩码截掉的那些。

## 3. 端口改动

### 3.1 `crates/firered-app/src/game.rs`

| 位置 | 改动 |
|---|---|
| `:1782`（新） | `INTRO_HANDOVER_FRAMES = 1`：`Task_Intro` → 子任务自毁 → `Transition_WaitForIntro` → `Transition_StartMain` 这条链的交接帧（含"priority 0 的任务插在运行中的前面"那条注释） |
| `:74519`（改） | 野生遇敌的 intro tick：32 帧灰闪之后先走交接帧（`intro.frame <= INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES` 时只 `return`），body 才从第 34 帧起 |
| `:73664`（改） | `white_bars_fade`：变亮与变暗串起来（先白后黑）、每个通道走 `blend_byte`、源色先展成 mGBA 的 8 位 |
| `:73708`（新） | `blend_byte(v, shift, lift, amount)`：mGBA 32 位构建的 `_brighten`/`_darken`（逐字节掩码、位移处参与算术），含"纯白变暗 = (240,239,239)"那条实测 |
| `:80089`（改） | `apply_palette_fade`：改成原作的 `BlendPalette`（5 位 + 算术右移；`coeff = round(level*16)`、`target5 = round(color*31)`），复用 `fade::blend5` |

`apply_black_fade` / `apply_white_fade` 一个字没动（它们本来就是 5 位、软算式，
是 warp 淡出与 intro 白闪那一趟的路）；托盘/精灵的 `blend_pixel` 也没动。

### 3.2 `crates/firered-data/src/battle_transition.rs`

| 位置 | 改动 |
|---|---|
| `:790`-`:848`（改） | `WhiteBarsFadeState::step`：state 1（`StartBars`）也跑一趟回调（新 `tick_bars`，`:842`）、state 2（`WaitBars`）**先查 counter 再跑回调**；文档注释把 `OverworldBasic` 的 `RunTasks` → `AnimateSprites` 顺序写成这一帧的模型 |
| `:866`（改） | `lighten(y)`：读 `bldy[y.saturating_sub(1)]` —— `HBlankCB` 的写落在**下一行**（实测的六条行带写进了注释） |

`WHITE_BARS_FADE_FRAMES`（51）不变：§2.2 的两处各挪一帧正好抵消。

### 3.3 单测

| 测试 | 改动 |
|---|---|
| `game.rs` 的 `cave_encounter_intro_plays_the_clockwise_wipe` / `wild_encounter_intro_plays_the_water_bodies` / `the_flash_row_plays_the_blur` / `wild_encounter_intro_plays_the_grid_squares` / `wild_encounter_intro_plays_the_white_bars` | 总帧数加上 `INTRO_HANDOVER_FRAMES`；记录 body 相位的条件从 `intro.frame > INTRO_BLINK_FRAMES` 改成 `> INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES`（交接帧那一帧 body 还没跑） |
| `debug_proto.rs` 的 `encounter_intro_plays_the_maps_transition` | 同上（`Slice` 的 `x` 在交接帧也是 0） |
| `battle_transition.rs` 的 `the_white_bars_lighten_their_rows_and_fade_out` | **未改**（`WHITE_BARS_FADE_FRAMES` 不变、peak/darkness 不变，仍过）——但它现在量的是新时钟：StartBars 那一帧就有回调 |

### 3.4 `scripts/visual_oracle.py`

* 新场景 `battle_transition`：`SCENE_TRANS_FRAMES = 83`、
  `SCENE_TRANS_ROM_WAIT = 76`、`SCENE_TRANS_SETTLE = 462`；
* `rom_battle_transition_scene_lines`（新的 ROM 驱动）；
* `rom_scene` 里的分支（`.ss1` = `route1_grass.ss1`，代表帧 = 窗口第一帧）；
* `rust_scenes` 里的端口驱动块（自己的 server；走路、相位断言、逐帧 capture、
  窗口末尾断言 `enc.frame == 83` 之后下一帧 `mode == "battle"`）；
* 挂进 `SCENES`、`SEQUENCE_SCENES`、`SCENE_SEQ_FRAMES`、`SEQUENCE_EXACT_SCENES`
  （83 帧逐帧 0 px）；文件头的场景索引加一条。

## 4. 门控

（四道门；mGBA 驱动的几道**串行**跑。没有跑 `scripts/battery.sh` —— 那是提交前的
事。）

| 门控 | 结果 | 证据 |
|---|---|---|
| `cargo test -p firered-app --lib` | **1468 passed / 0 failed / 10 ignored**（基线 1467 ＋ 1 条新测试：`the_brightness_registers_mix_in_eight_bit_expanded_colours`；另有 5+1 条既有测试的帧数口径改写） | — |
| `cargo test -p firered-data --lib` | **315 passed / 0 failed / 0 ignored**（313 ＋ 2 条新测试：白条的时钟、行映射） | — |
| 视觉 oracle（全 **75** 场景，严格） | **75/75 pass**、`strict_ok: true`、`calibration_ok: true`、`needs_review: []`、`comparisons` 里 `diff_pixels` 非零的条目为空、854.8 s（M1005 的 74 场景是 810.7 s，本片多一张 83 帧的窗口）；新场景 `battle_transition` **83 帧逐帧 0 px**（`worst_frame` 0、`best_offset [0,0]`；两条排除带 1154 px，带内原始残差 0..217 px/帧） | `/tmp/m1006/oracle/report.json`、`oracle.log` |
| 旧 74 张场景**不变** | 与 M1005 那一跑逐文件比：**3823 张 PNG 逐字节相同、0 处不同**（`apply_palette_fade` 换了算式，但没有任何旧场景的帧踩到"半程"的 `fade_level` —— 它们的淡都是整片的黑/白） | `/tmp/m1005/oracle/shots` vs `/tmp/m1006/oracle/shots` |
| 内容回归 | **37/37 pass**（44.1 s） | `/tmp/m1006/content/report.json`、`content.log` |
| playthrough | **pass，13/13**（`reached` 全 13 个里程碑）、`battles: 459`、`whiteouts: 8`、`wall_seconds: 986.0 s` —— 与 M1005 的 459 / 8 一致，说明端口时序/RNG 未受影响 | `/tmp/m1006/playthrough/first-clear-report.json`、`playthrough.log` |

顺带同步了 `scripts/battery.sh` 的 oracle 说明与 `docs/TEST_REGRESSION.md` 的
oracle 行（场景数 + 新场景）。

| 电池 21 阶段（提交前那一轮） | **全部 PASS，42 分 54 秒**（证据 `/tmp/m1006/battery/`，日志 `/tmp/m1006/battery-run.log`）—— app_tests 1468 passed / 0 failed / 10 ignored（52s）、data_tests **315**（3s）、web_check、content 37/37（71s）、oracle **75 场景严格**（849s，`strict_ok: true`、`calibration_ok: true`、`needs_review: []`，**非零条目为空**；`battle_transition` 83 帧 0 px，且**这一跑的 `diff_pixels_no_exclude` 也是 0** —— 排除带在电池这跑里一个像素都没挡）、playthrough 13/13（1036s）、field_move（329s）及其余 13 个对照阶段全过；`blocking` 只出报表不门控 | `/tmp/m1006/battery-run.log` |

## 5. 遗留

1. **训练家那半边的 intro 没有加交接帧**：`TrainerIntro`（`game.rs:74624` 一带）
   走的是同一条 `Task_BattleTransition` 链，按理也该有那 1 帧（§1.2/§2.2a）——
   本片只改了野生侧：`battle_intro`/`battle_typing` 两张场景的端口钟是"绝对帧数"
   定标的（`g.step(338)`），加一帧会把它们整体推后一帧、要一起重新定标。要么
   一起改（连同那两张场景的钟），要么留着等有训练家侧逐帧窗口时再动。
2. **`apply_palette_fade` 换了算式之后，其它用到 `fade_level`/`fade_color` 的
   屏幕（warp 的 16 步淡、脚本 `fadescreen`）也从 8 位线性插值换成了 5 位
   `BlendPalette`**。它们现在在 oracle 里仍是逐张 0 px（74 张旧场景一跑过就知道，
   见 §4 那张表），但"半程"的中间帧此前**没有**任何场景钉过数值：换成原算式只会
   更对（对纯白往黑/白跑的那几条，两条算式本来就只有 ±1 的差）。
3. **`_brighten` 那一趟还差了 0.4% 的通道**（§2.4 的拟合：38 236/38 400）：剩下的
   是掩码截掉的那些边界值，本片的窗口里没有露头的像素（83 帧 0 px），但其它
   body（trainer 的 ANGLED_WIPES 之类）若哪天进门控，得先确认那些边界值。
4. **两个 body 之外的 body 都没量过**：`ClockwiseWipe`（CAVE 的 row[0]）、
   `Blur`/`GridSquares`（FLASH）、`Wave`/`Ripple`（WATER）和 trainer 的那几条如今
   都只有单帧/相位级的覆盖（或没有）。它们各自的扫描线效果（`win0H` 的逐行
   DMA、`REG_BGSHOFS` 的逐行写）**都有同样的"写的是下一行"问题**（§2.3 那个
   `VCOUNT` 的 HBlank 时序）——这一片只在 `WhiteBarsFade` 的 `lighten` 上量到并
   修了，其余几条的 `visible(y)` / `offset(y)` 仍是"第 y 行用第 y 行的值"。
   要在它们身上开工，照 §2.3 的做法逐行 onset 扫一遍即可。
5. **`route1_grass.ss1` 的 party 是空的**：ROM 侧这次遇敌因此是"空 party 也掷
   表"。端口"没有 POKéMON 就不掷表"（`game.rs:31405` 一带的注释），两边在这一点
   上行为不同 —— 本片用"hp=0 的 lead"把端口凑成同一个 `lead_level = 0`，没有去
   改那条抑制（预玩家拿不到 POKéMON，改它得先想清楚 Oak 拦截那条路）。
6. **两条排除带里是场地自己的动画**（也是本片唯一没收到 0 的地方）：
   `(155, 0, 213, 5)` 那条是屏幕顶端一排**活动图块**（`gTileset_General` 的动画
   帧写的那几格）：ROM 的 counter 是全局的（这张存盘 433）、端口换图清零，靠
   `SCENE_TRANS_SETTLE` 凑相位 —— 447/462..464/475/479 都量过，462 最小，但还剩
   0..50 px/帧。`(78, 73, 132, 89)` 那条是玩家最后一步踩过的草上的**高草晃动**：
   它的生成帧两边一致（第 72 帧落步），但这条约 93 px/帧**与 settle 完全无关**
   （三个 settle 值一样多）—— 指向的是精灵美术/图序那一层，本片没有继续往下挖
   （它只在切换的 10 帧上露面，切换自己的像素全在带外）。两条带哪天收掉，这两条
   排除带就能撤。
7. **savestate 一旦重造，两条带的相位要重量**：它们对 `route1_grass.ss1` 的相位
   敏感（`field_grass` 的 `SCENE_GRASS_SETTLE = 478` 同理）。M1006 期间量到过
   "重建 savestate 之后 462 从 0 px 变成 61..217 px"的情况 —— 排掉那段之后
   counter 两边一致（433），说明差的是**帧**而不是 counter（也说明这条场景的
   相位窗口很窄：settle 只差 1 就整片不一样）。

## 6. 证据清单（都在 `/tmp/m1006/`）

| 路径 | 内容 |
|---|---|
| `probe/probe_port_seq.py` | 量测驱动：端口侧那一套走路 + 逐帧 capture（settle 由参数给），每帧记 `x/y/px/dir/mode/enc` 到 `clock.json` —— §1.2 的相位就是它量的 |
| `probe/probe_port_frames.py` | 第一版探针（按住 RIGHT、只记录），用来找遇敌发生的那一帧 |
| `probe/scan_rom.py` | ROM 侧的第一遍扫描（`press RIGHT` + 200 帧 shot）—— f9..f72 的走路、f76 起的灰闪、f158 的全黑都是它定的 |
| `probe/rom_clock.lua`、`pos_scan.lua`、`pos_clock.lua`、`party_probe.lua`、`blend_probe*.lua` | mGBA 侧的直接探针：走路每格 16 帧（`0x02025594` 12→16）、`gPlayerParty` 的等级/HP（空 party）、以及两次想直接量 BLDY 混合的尝试（都被游戏自己的每帧重写挡了，见 §2.4 的说明） |
| `romwork/shots/scan_right_f*.png` | ROM 侧的 200 帧 shot（本片全部逐帧对照的 ROM 侧那一半） |
| `probe/seq/`、`seq2/`..`seq6/`、`s462/`（+ `s44x`/`s47x`） | 端口侧各阶段的逐帧 capture（§2.0 那张进度表就是它们） |
| `table.txt` | §2.0 的逐帧总表（各阶段的每一帧 diff） |
| `one2/report.json`、`one2.log` | **单场景**那一跑（`--scenes bedroom,battle_transition`、带排除带；那一次 `SCENE_TRANS_SETTLE` 还是 463）：`battle_transition` 0 px、`worst_frame` 0 —— 462/463 都能过 |
| `oracle/`、`oracle.log` | 全 75 场景那一跑（含新场景） |
| `content/`、`content.log` | 内容回归 37/37 |
| `playthrough/first-clear-report.json`、`playthrough.log` | playthrough：`status: pass`、13/13、459 战、8 白屏、986.0 s |
| `/tmp/m1005/oracle/shots`（只读对照） | §4 那条"旧 74 张不变"的比对基准：3823 张 PNG 逐字节相同 |
