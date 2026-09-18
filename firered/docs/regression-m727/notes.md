# M727 — 山洞野生战的开场过渡：CLOCKWISE_WIPE 本体

M723 把"选哪一段"做完了（`kind_for_map` / `wild_transition` / `trainer_transition`
+ `SliceState`），但只画了 SLICE 本体；山洞（`MAP_TYPE_UNDERGROUND`）、闪光、
水面三档仍落到端口旧的灰色闪烁。这一轮补上**山洞档的第一列**——`ClockwiseWipe`，
它的收益不需要任何美术：整段动画只用窗口寄存器，原作的素材表里没有它的图。

## 一、原作是什么

`src/battle_transition.c:1207-1405`：`Task_ClockwiseWipe` 是一个六状态机
（`sClockwiseWipe_Funcs`），每帧跑一次"完整扫掠"：

```
ClockwiseWipe_Init        winIn = 0; winOut = WINOUT_WIN01_ALL;
                          win0H = WIN_RANGE(240, 241)（屏幕外）
                          buffers[1][i] = WIN_RANGE(243, 244)（屏幕外）
                          tWipeEndX = 120
                          （task 返回 TRUE，所以第一帧直接接 TopRight）
ClockwiseWipe_TopRight    InitBlackWipe(120, 80, tWipeEndX, 0, 1, 1)
                          每扫一行写 buffers[0][y] = WIN_RANGE(120, currX + 1)
                          扫完 tWipeEndX += 32，≥240 转下一状态
ClockwiseWipe_Right       终点 (240, tWipeEndY)；tWipeEndY < 80 时写
                          (120, currX+1)，否则写 (currX, 240)
                          扫完 tWipeEndY += 16，≥160 转下一状态，
                          否则把扫掠线以下的空行也填成同一个窗口
ClockwiseWipe_Bottom      终点 (tWipeEndX, 160)，写 (currX, 240)
                          tWipeEndX -= 32，≤0 转下一状态
ClockwiseWipe_Left        终点 (0, tWipeEndY)；tWipeEndY ≤ 80 时写
                          (120, currX)，否则写 (currX, 旧值低字节=240)
                          tWipeEndY -= 16，≤0 转下一状态
ClockwiseWipe_TopLeft     终点 (tWipeEndX, 0)；currX ≥ 120 时写 (0, 240)，
                          否则写 (120, currX)；tWipeEndX += 32，
                          currX > 120 转 End
ClockwiseWipe_End         FadeScreenBlack(); DestroyTask
```

`VBlankCB_ClockwiseWipe` 把 `buffers[0]` 拷进 `[1]` 并用 DMA0（`DMA_START_HBLANK`
+ `DMA_REPEAT`，`B_TRANS_DMA_FLAGS`）**逐扫描线**写 `REG_WIN0H`；`winIn = 0` /
`winOut = WINOUT_WIN01_ALL` 表示"窗口内所有图层都不显示、窗口外全显示"，所以
窗口自己的像素就是背景色（黑）——从屏幕中心向外旋开的黑幕。

### 窗口值的语义（这一轮最有价值的一条）

端口手上没有硬件，必须自己把 `WIN_RANGE(X1, X2)` 翻成像素。GBATEK
（[GBA 技术资料](https://www.akkit.org/info/gbatek.htm)）写得很死：

```
4000040h - WIN0H
  0-7   X2, Rightmost coordinate of window, plus 1
  8-15  X1, Leftmost coordinate of window
Garbage values of X2>240 or X1>X2 are interpreted as X2=240.
```

也就是说：

- 窗口覆盖 `[X1, X2)`（**X2 是右边界+1**，不是闭区间）；
- `X1 > X2` 不是"空窗口"，而是**硬件把它修成 X2 = 240**，即"从 X1 一直到屏幕右缘"；
- `X1 = X2 = 0` 才是什么都不显示（GBATEK 同段：`the window is not displayed if
  X1=X2=00h`）；初始化那对 `(243, 244)`、`(240, 241)` 因 `X1 ≥ 240` 落在屏幕外。

这条修正了"看起来是 bug 的地方其实是设计"：`ClockwiseWipe_Left` / `_TopLeft`
在扫到第四象限时**故意**写反的 `(120, currX)`，靠的正是 `X2 = 240` 的修补；
原作在这两个函数上的注释（"The animation after the rotation angle reaches 1.5π
will not be displayed"）指的就是这段：黑幕在第四象限**不再增长**，停在屏幕右半，
最后由 `ClockwiseWipe_End` 的 `FadeScreenBlack` 一次性压黑交棒给战斗。

按这套语义重放整段：37 帧扫掠 + 1 帧 End，黑像素覆盖
0.2% → 75.0%（第 27 帧，第三象限扫完）→ 第四象限原地保持（74.7% 上下）
→ 第 37 帧（TopLeft 最后一次扫掠，`(0, 240)` 整行）压满 → 第 38 帧 End。

## 二、这一轮做了什么

- `crates/firered-data/src/battle_transition.rs`：新增 `ClockwiseWipeState`
  —— 逐字对齐原作的六状态机（`init_black_wipe` / `update_black_wipe` 的分数进位、
  `sweep_write_first`（`do…while(!Update)` 的 TopRight/Bottom/TopLeft）与
  `sweep_update_last`（`while(TRUE){…; if(finished) break; …}` 的 Right/Left，
  这两个状态在扫完那一帧还会多写一次）、两处"扫掠线外补行"的填充、
  `black_span(y)`（GBATEK 解码）与 `phase()`。缓冲区按 ROM 的
  `gScanlineEffectRegBuffers[2][0x3C0]` 取 161 行（`ClockwiseWipe_Bottom` 会走到
  第 160 行）；每个状态的最后一次 `UpdateBlackWipe` 落在终点行上，所以那一行
  **不会**被写（原作同）。
- `crates/firered-app/src/game.rs`：`BattleIntro` 多一个 `wipe`；tick 侧接上
  `Transition::ClockwiseWipe`（End 帧置 `fade_level = 1.0`，与原作
  `FadeScreenBlack` 同位）；绘制侧在 `slice_transition` 旁加 `clockwise_wipe`
  —— 同样是对场地像素的后处理（端口没有扫描线硬件），逐行按 `black_span` 涂黑。
- **补上共用的 `Task_Intro` 灰闪（同时修正 M723 的一处时序缺口）**：
  `sTasks_Intro[]` 对**所有**过渡都填 `Task_Intro`，`Transition_StartIntro` 建它、
  `Transition_WaitForIntro` 等它结束才 `Transition_StartMain`。端口此前把它当
  "未实现本体的替代品"：SLICE 完全没有灰闪，其余本体只有灰闪。现在 `BattleIntro`
  的前 32 帧固定是 `CreateIntroTask(0, 0, 2, 2, 2)` 的两次灰闪（`tBlend` 每帧 ±2
  到 16，8+8 帧一轮，两轮），第 33 帧起才是本体 —— 未实现本体的那几个总时长仍是
  33 帧（灰闪后直接交棒，缺口不变），SLICE / 黑幕各多出 32 帧，和原作一致。
  1 号道路的草丛遇敌（最常见的早期遇敌）此前是没有灰闪的，这一轮起对上了。
- 调试协议：`enc` 在 wipe 多带一个 `phase`（`sClockwiseWipe_Funcs` 的下标），
  驱动脚本据此能区分"旋转的黑幕"和旧的灰闪。

## 三、测试

- data：`the_wipe_windows_decode_per_gbatek`（`[X1, X2)`、`X1 > X2 → 240`、
  `(0,0)` 空、`X1 ≥ 240` 屏幕外）；`the_clockwise_wipe_turns_and_ends_black`
  （38 帧、各状态帧数 `[3, 10, 8, 10, 5] + End`、第一帧只有中线上 80 个像素、
  第四象限保持、第 37 帧全屏 38400 像素、End 置 `faded_black`）。
- app：`cave_encounter_intro_plays_the_clockwise_wipe`（月见山 1F 的
  `pending_encounter` → `enc.id == 0x0F`、32 帧灰闪 + 37 帧本体 = 第 70 帧建
  战斗、本体各状态帧数不变）；`the_clockwise_wipe_draws_its_windows`（后处理本身：
  中线上黑、`X2` 右侧不黑、未扫到的行留原样、最后一帧整屏黑）；
  `encounter_intro_plays_the_maps_transition` 补一条：前 32 帧 `x == 0`（灰闪），
  第 33 帧推挤才开始。
- content / playthrough 见下。

## 四、电池

- `cargo test -p firered-app --lib`：**1177 通过**、0 失败、5 ignored。
- `cargo test -p firered-data --lib`：**295 通过**。
- content regression：**23/23**（`/tmp/cr-m727/report.json`）。
- playthrough：**11/11 pass**，469 战、8 次白屏、447.9s
  （`/tmp/pt-m727/`；月见山 1F/B2F 有遇敌，新的黑幕在真实流程里跑过）。
- `extract_object_scripts.py --check` / `extract_movements.py` /
  `extract_heal_locations.py` / `extract_local_ids.py` / `extract_texts.py`
  全部 "up to date"；`verify_story_text.py` 191 行、0 差异。

## 五、还没做的（下一轮候选）

- 这一档的第二列 `GRID_SQUARES`（野生等级 ≥ 队伍等级和时走它）仍是旧灰闪；
  `Flash`（`BLUR` / `GRID_SQUARES`）与 `Water`（`WAVE` / `RIPPLE`）同理。
- 训练家战开场过渡（`POKEBALLS_TRAIL` 已解读：5 个球、y=16+32i、速度 ±8、
  延迟 [0,16,32,8,24]，走过之处留 4 tile 高的纯黑竖条；但训练家战目前是"直接
  建战斗"，加过渡要改上百个单测的时序，成本另算）。注意训练家战同样先走
  `Task_Intro`（32 帧灰闪）再进本体。
- 双打的 `trainerslidein` 训练家立绘。
- 视觉对照：山洞档还没有 ROM 侧的对照场景（oracle 的 `battle_intro` 是 Route 1
  的 SLICE），而这一轮改了开场时序（+32 帧灰闪），**下一轮应当重跑
  `visual_oracle.py` 的 `battle_intro` 场景**确认它没被时序改动带偏（本轮没跑：
  它不在电池里，且需要 mGBA 环境）。山洞档的对照还需要先在 mGBA 侧拿到进山洞的
  存档（现有 setup 是 Pallet Town 线性驱动），所以本轮只给"按原作代码 + GBATEK
  语义"的证据，不给像素级结论。
