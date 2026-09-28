# M1007 — 训练家战开场切换（battle_transition_trainer）逐帧门控

日期：2026-09-28。M1006 把**野生**遇敌的战斗切换（`battle_transition`，83 帧）登进了
oracle；本片补上**训练家**那半边：剧情里的第一场训练家战 —— 研究所那场对手战 ——
的整条开场（`Task_Intro` 的 32 帧灰闪 + 链条交接帧 + `B_TRANSITION_ANGLED_WIPES`
的 76 帧），两侧都从**真正的剧情链**驱到同一步，逐帧 109 张对起来，登记成场景
`battle_transition_trainer`。顺带把 M1006 §5.1 那条遗留（"训练家侧少了链条的交接
帧"）**量实并收掉**（§2.1），把 `AngledWipesState::visible` 的"写的是下一行"用像素
钉住（§2.2、§3.2）。

结论先放这儿：**109 帧里 87 帧带外逐像素 0 px，22 帧（f73..f94）各 2 px** ——
那 2 px 是场地那一格图块自己的账（§2.3，**没有**进排除带），因此本场景按
"逐帧 0 px 才挂精确表"的规矩留在**判决级**（最差帧 2/38400 = 0.005 %，判 pass；
两条排除带只盖两位 RNG 驱动的助手，§2.4）。

改动的边界：训练家侧补的 1 帧交接帧（§2.1）与 `AngledWipesState::visible` 的行
映射（§2.2）是**行为**改动；`battle_typing` 那条驱动的 +1 帧（§2.5）是它连带的
**重定标**；其余是 oracle 的新场景与两条排除带。四道门（§4）：app 1468 / data 315 /
oracle 76 场景全绿（旧 75 张逐张 0 px）/ 内容 37/37 / playthrough 13/13
（459 战、8 白屏，与 M1006 一致）。

## 1. 场景设计

### 1.0 这一场量的是哪次战斗、哪个 body

剧情里**第一场训练家战**：`battle_oaks_lab_rival.ss1`（Oak 拦路 → 研究所 → 拿
CHARMANDER → 对手拿 SQUIRTLE 那条链跑出来的存盘，玩家站在 (10,5)）。

body 是 **`B_TRANSITION_ANGLED_WIPES`**（端口 debug 状态里 `tintro.id` = 0x15）：

* 原作 `GetTrainerBattleTransition`（src/battle_setup.c:624-657）按地图类型取
  `sBattleTransitionTable_Trainer[TRANSITION_TYPE_NORMAL]`（:95-101）=
  `{B_TRANSITION_POKEBALLS_TRAIL, B_TRANSITION_ANGLED_WIPES}`，再用
  `GetSumOfEnemyPartyLevel(1) < GetSumOfPlayerPartyLevel(1)` 选列 —— 对手的
  SQUIRTLE 是 **L5**（`src/data/trainers.h` 的 RIVAL1 那一支）、玩家的
  CHARMANDER 也是 **L5**，`5 < 5` 为假 ⇒ **row[1] = ANGLED_WIPES**。
* 端口的表是同一支（`battle_transition.rs` 的 `trainer_transition(Kind::Normal,
  5, 5) == AngledWipes`，:1820 的单测就是这一行），所以两侧的 body 不必对齐、
  只由同一条规则定出来。

### 1.1 两侧的驱动

* **ROM 侧**（`rom_trainer_transition_scene_lines`）：`load battle_oaks_lab_rival.ss1`
  → `wait 30` → 走到触发行（`hold DOWN 32 / LEFT 64 / DOWN 16`：玩家 (10,5) →
  (6,8)，与 `battle_intro` 同一条走法）→ **前 5 个 box 的 A 拍**（`hold A 4` +
  `wait 84`，与 `battle_intro` 那条驱动同一个口径）→ `press A` + `wait 2` ——
  第 6 个 A 按下之后的**第 2 帧**就是 `Task_Intro` 的第一帧灰闪（drive 的
  **第 735 帧**：前缀 292 + 5×88 + 2 = 734，`shot` 先走一帧再拍 ⇒ f00 = 735）
  → 109 张逐帧 `shot`。
* **端口侧**（`rust_scenes` 的 `battle_transition_trainer` 块，自己的 server/save）：
  `m01_boot` → **整条 starter 链**（下楼、出门、Oak 拦路、进研究所、走到球那一排、
  拿 CHARMANDER、YES/NO 按 YES、昵称问按 NO、对手拿 SQUIRTLE）→ 按 ROM 同一条
  七步走（`SCENE_TRAINER_TRANS_WALK = [down×2, left×4, down×1]`，步数一致是为了
  连 M998 的腿跨相位也一起对上）→ 逐帧走到 `mode == trainer_intro`、停在
  `tintro.frame == 1`（并断言 `id == 0x15`，body 弄错就红）→ 每帧一张
  `capture_frame`。

端口这一侧**必须走真链**、不能像 `battle_intro` 那样注入：注入只给
vars/party/flags，场地的对象状态差三处 —— 对手还站在地图给的 (5,4) 而不是链尾的
(9,5)、三颗球都还在、助手们的朝向/游走没跑过。量出来的：注入驱动下 109 帧每帧
多 700..1400 px（对手 + 两颗球三块），真链驱动下只剩两位助手那两块（§2.4）。

链的收尾有个坑（上一版就是死在这里）：`…_EventScript_CharmanderBall` 这条**锁着
场**的脚本要到对手走完、两个 box 拍完、`release` 之后才放开；`settle_scene` 的
三次静默只有 18 帧，比对手的 `Movement_RivalWalksToSquirtle` 短，于是 `face(down)`
落在一个还按着方向键的 `applymovement` 上（两端都丢这次输入）→ `face(down) failed:
up`。改成"对话框就 A、否则 `step(6)`、直到 `mode == overworld && !script`"。

### 1.2 相位怎么钉的：两端都从"第一帧灰闪"起，一一对应

* **量出来的**：ROM 的窗口第一帧 = drive 的第 735 帧（shot f00）；端口的第一帧 =
  `tintro.frame == 1`。两张画在带外逐像素相等（§2 的表）⇒ 窗口的对应关系是
  `rom f{735+i}` ↔ `ours i`，109 帧一一对应。
* oracle 那一跑的 ROM 驱动**自己也拍到了同一相位**：`/tmp/m1007/oracle/shots` 的
  `rom_battle_transition_trainer_f{0,1,7,23,33,60,108}` 与另一条独立扫描
  `rom/scan1/f{442+i}` 逐像素 0 px（两条驱动、两份 savestate，落点一样）。
* 为什么两端都从灰闪起、不从走路起：灰闪那 32 帧是任务书点名的 `Task_Intro`，
  body 的 76 帧是 `Task_AngledWipes`，中间那一帧是链条交接帧（§2.1）—— 三段都
  不能裁，裁掉就不知道 body 的相位从哪一帧算。

### 1.3 窗口为什么是 109 帧

`INTRO_BLINK_FRAMES`(32) + `INTRO_HANDOVER_FRAMES`(1) + `ANGLED_WIPE_FRAMES`(76)
= **109**。76 帧拆开是七条斜扫把（`sAngledWipes_MoveData`，src/battle_transition.c:
441-451）：每条 = `AngledWipes_SetWipeData` + `AngledWipes_DoWipe`（一帧 16 个游标
步，8..11 帧）加 `AngledWipes_TryEnd`／`StartNext` 那一帧，最后一条的 `TryEnd`
直接 `FadeScreenBlack` —— 端口的 clock（`port/chain/clock.json`）量出来是

| 段 | 窗口内的帧 | 帧数 |
|---|---|---|
| 灰闪（`tintro.wipe.phase == 0`） | i=0..32 | 33 |
| 扫把 0（`AngledWipes_DoWipe` / `phase 2`） | i=33..42，`TryEnd` i=43 | 11 |
| 扫把 1 | i=44..51，`TryEnd` i=52 | 9 |
| 扫把 2 | i=53..63，`TryEnd` i=64 | 12 |
| 扫把 3 | i=65..73，`TryEnd` i=74 | 10 |
| 扫把 4 | i=75..84，`TryEnd` i=85 | 11 |
| 扫把 5 | i=86..95，`TryEnd` i=96 | 11 |
| 扫把 6 | i=97..106，`TryEnd` i=107..108（= `FadeScreenBlack`） | 12 |

（扫把那一帧的 `wipe.phase == 3` 是 `TryEnd`；8..11 帧的差别是每条扫把自己的
线长——`sAngledWipes_MoveData` 的 `(start_x,start_y,end_x,end_y)` 步数不同，
`DoWipe` 一帧只走 16 步。）

窗口末尾：最后一张 capture 是变黑那一帧（i=108，`tintro.frame` = 109），战斗在
**下一帧**建起来（i=109 `mode == battle`）—— 与 `battle_transition` 同一条约定的
断言。

## 2. 逐帧表（改前 / 改后）

### 2.0 总表

四个版本：**改前**（M1006 的端口行为 = 本片两处都回退）、**只回退交接帧**
（行映射已是 `y-1`）、**只回退行映射**（交接帧已在）、**改后**（现在的源码）。
每一格是"那一帧的残差 px"（`diff_stats` 不带排除带、逐帧一一对应）：

**改前**
| 337 | 337 | 337 | 337 | 337 | 337 | 331 | 0 | 331 | 337 | 337 |
| 337 | 337 | 337 | 337 | 337 | 337 | 337 | 337 | 337 | 337 | 337 |
| 331 | 0 | 331 | 337 | 337 | 337 | 337 | 337 | 337 | 337 | 942 |
| 824 | 746 | 667 | 589 | 509 | 432 | 378 | 377 | 377 | 377 | 428 |
| 1176 | 1133 | 1069 | 876 | 672 | 528 | 416 | 396 | 396 | 458 | 581 |
| 705 | 829 | 1031 | 1092 | 1217 | 1326 | 1602 | 1592 | 1372 | 564 | 564 |
| 651 | 922 | 1233 | 1501 | 1596 | 1799 | 1173 | 460 | 460 | 510 | 875 |
| 1194 | 1382 | 1299 | 748 | 282 | 274 | 274 | 274 | 373 | 629 | 887 |
| 1143 | 1196 | 1087 | 978 | 870 | 681 | 245 | 230 | 230 | 248 | 445 |
| 689 | 913 | 1125 | 1392 | 1327 | 771 | 227 | 0 | 0 | 36480 |

**只回退交接帧**
| 337 | 337 | 337 | 337 | 337 | 337 | 331 | 0 | 331 | 337 | 337 |
| 337 | 337 | 337 | 337 | 337 | 337 | 337 | 337 | 337 | 337 | 337 |
| 331 | 0 | 331 | 337 | 337 | 337 | 337 | 337 | 337 | 337 | 982 |
| 854 | 764 | 675 | 585 | 495 | 406 | 340 | 337 | 337 | 337 | 369 |
| 1026 | 983 | 919 | 726 | 532 | 389 | 277 | 257 | 257 | 319 | 412 |
| 504 | 596 | 766 | 795 | 888 | 969 | 1209 | 1171 | 1083 | 257 | 257 |
| 352 | 633 | 954 | 1225 | 1318 | 1530 | 806 | 95 | 95 | 145 | 510 |
| 818 | 1006 | 937 | 466 | 10 | 2 | 2 | 2 | 113 | 379 | 649 |
| 915 | 968 | 859 | 750 | 642 | 453 | 15 | 0 | 0 | 18 | 215 |
| 459 | 683 | 901 | 1162 | 1169 | 703 | 227 | 0 | 0 | 36480 |

**只回退行映射**
| 337 | 337 | 337 | 337 | 337 | 337 | 331 | 0 | 331 | 337 | 337 |
| 337 | 337 | 337 | 337 | 337 | 337 | 337 | 337 | 337 | 337 | 337 |
| 331 | 0 | 331 | 337 | 337 | 337 | 337 | 337 | 337 | 337 | 337 |
| 377 | 377 | 377 | 377 | 377 | 377 | 377 | 377 | 377 | 377 | 377 |
| 396 | 487 | 487 | 487 | 487 | 404 | 396 | 396 | 396 | 396 | 426 |
| 458 | 490 | 522 | 554 | 586 | 618 | 646 | 682 | 710 | 564 | 564 |
| 564 | 588 | 620 | 652 | 675 | 575 | 584 | 460 | 460 | 460 | 460 |
| 460 | 378 | 378 | 364 | 284 | 274 | 274 | 274 | 274 | 292 | 314 |
| 336 | 356 | 342 | 328 | 314 | 300 | 246 | 230 | 230 | 230 | 230 |
| 230 | 230 | 230 | 224 | 230 | 158 | 68 | 0 | 0 | 0 |

**改后**
| 337 | 337 | 337 | 337 | 337 | 337 | 331 | 0 | 331 | 337 | 337 |
| 337 | 337 | 337 | 337 | 337 | 337 | 337 | 337 | 337 | 337 | 337 |
| 331 | 0 | 331 | 337 | 337 | 337 | 337 | 337 | 337 | 337 | 337 |
| 337 | 337 | 337 | 337 | 337 | 337 | 337 | 337 | 337 | 337 | 337 |
| 337 | 337 | 337 | 337 | 337 | 264 | 257 | 257 | 257 | 257 | 257 |
| 257 | 257 | 257 | 257 | 257 | 257 | 257 | 257 | 257 | 257 | 257 |
| 257 | 257 | 257 | 257 | 250 | 119 | 93 | 95 | 95 | 95 | 95 |
| 95 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 |
| 2 | 2 | 2 | 2 | 2 | 2 | 2 | 0 | 0 | 0 | 0 |
| 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

（每一段 11 个数 = 连续的 11 帧，第一段是 i=0..10，依此类推；四张表都是
`rom f{442+i}` ↔ `ours i`，也就是把"改前/改后"按同一相位对齐摆出来。）

| 版本 | 非零帧 | 整段总 px | 最差帧 | 带外（两条助手带不计） |
|---|---|---|---|---|
| 改前（两处都回退） | 105/109 | **105 400** | i=108（**36 480**，窗口早一帧结束） | 同左 |
| 只回退交接帧（有 `y-1`） | 103/109 | **89 825** | i=108（36 480） | 同左 |
| 只回退行映射（有交接帧） | 104/109 | **39 898** | i=63（710，斜边每行漏 1 px） | 同左 |
| **改后** | 93/109 | **22 190** | i=73（2 px） | 87 帧 0 px；22 帧各 **2 px**（共 44 px） |

### 2.1 "训练家侧少一帧"**成立**（量出来的）

把交接帧那一行 `return` 去掉（"只回退交接帧"那一列），残差立刻就体现成**相位
差一个帧**、而不是几像素的算式差：

* **i=32**：body 早一帧开跑。第 1 条扫把那一帧就把屏幕行 0..17 的窗口收掉一块
  （cluster `x16..56 y0..17 = 645 px`；同一帧"改后"的残差只剩两条助手带 337 px、
  带外 0 px）。
* **i=108**：端口的窗口已经结束、进了战斗画面，ROM 还是最后那帧黑
  （36 480 px、`best_offset [0,8]` = 整屏少 8 行）。
* 整段 89 825 px（"改后"同一批帧带外只有 44 px）。

加回交接帧之后这两块**一起消失**（i=32 带外 0 px、i=108 逐像素相等）。所以
M1006 §5.1 的那条推测（"训练家那半边走的是同一条 `Task_BattleTransition` 链，
按理也该有那 1 帧"）成立；本片把它收掉之后，`INTRO_HANDOVER_FRAMES` 那一帧
（game.rs:1770-1782 的注释）对**两条**链都生效（`Task_BattleTransition` 的四个
状态本来就是共用的）。

### 2.2 body 的行映射：`AngledWipesState::visible` 读 `y-1` 被像素证实

把 `visible` 改回读第 `y` 行（"只回退行映射"那一列）：104/109 帧非零、整段
39 898 px、最差 i=63（710 px）。残差的形状就是**每一条扫描线自己的收边**：
逐帧的 cluster 全贴着扫把的斜边（i=45 的 `x16..56 y3..116 = 40 px`；i=60 的
`x113..224 y23..68 = 222 px` 与 `x114..224 y98..156 = 192 px`；i=90 的
`x55..172 y2..148 = 321 px`）—— 斜边上**每行漏 1 px 的 x**，行数一多就是几百像素。

这正是 M1006 §2.3 在 `WhiteBarsFadeState::lighten` 量到的同一笔账：`VBlankCB_*`
在每个扫描线的 **HBlank** 里把缓冲写进寄存器（`DmaSet(0, gScanlineEffectRegBuffers[1],
&REG_WIN0H, B_TRANS_DMA_FLAGS)`，src/battle_transition.c:2745-2757），而那一行的
像素**已经画过去了**；`SetGpuReg(REG_OFFSET_WIN0H, …[1][0])` 是给第 0 行预取
第一个值（src/scanline_effect.c:97-98 同一套写法）。于是**屏幕第 y 行用缓冲第
y-1 行、第 0 行用缓冲第 0 行**。改成 `y.saturating_sub(1)` 之后，本场景 109 帧
里 87 帧带外 0 px。

### 2.3 剩下那 2 px（f73..f94，(129,147)/(130,147)，场地那一格图块）

改后唯一在带外的残差是 **2 px**，出现 22 帧（i=73..94，共 44 px）：

| | ROM | 端口 |
|---|---|---|
| (129,147) | **232** | 216 |
| (130,147) | **232** | 200 |

量到的（都在 `/tmp/m1007/probe/cluster_diff.py` 与逐行 dump 里）：

* 这 2 px 是**那一帧唯一**的残差：把 i=73..94 每一帧逐行扫过，非黑像素的 run
  两端完全一致（第 147 行的缝都是 `[129,131)`，第 144/145/146 行的缝分别是
  `[126,…]/[127,…]/[128,…]`，逐行都差 1 —— 斜边本身**逐像素对上了**）。
* 端口那两个值是**场地自己的像素**：i=35（灰闪之后、还没开始扫）与 i≤72 两侧
  逐像素相等，ROM 的 `(129,147)/(130,147)` 是 `(216,200)`、端口一直也是
  `(216,200)`；端口在 i=73..94 没有变过。
* **ROM 在 i=73 那一帧把它改成了 `(232,232)`**（紧挨着这条竖带的"地板"色，等于
  右边那一格 tile 的头两列），之后再 22 帧不动；i≥95 这两行被扫把吃掉，看不见。
  同一帧 ROM 的画面变化里也只有这 2 px 是这一段之外的（`f514→f515` 的变化集
  两端各 713/715 px，差的就是它）。
* 也就是说：这不是窗口/行映射/时钟的账（那些都逐像素对上了），是**场地那一格
  图块自己的画**在 i=73 变了。本片没把它解释掉（§5 第 1 条），**没有**给它加
  排除带 —— 只有 2 px/帧，留在判决数里。

### 2.4 两条排除带里是两位 RNG 驱动的助手

改后 337/257/95 px 那些"帧内残差"全落在两条带里，是研究所的两位助手：

* **AIDE1 (3,11)**：`MOVEMENT_TYPE_LOOK_AROUND`（map.json），量到的并集
  `x65..79 y116..135`（164 px）；
* **AIDE2 (11,10)**：同型，并集 `x193..207 y100..119`（173 px）。

原作每转一次头 = `SetObjectEventDirection(directions[Random() & 3])` 加
`SetMovementDelay(gMovementDelaysMedium[Random() & 3])` 帧（src/event_object_movement.c:
3017-3066），端口用自己那条 `npc_rng`（固定种子）走同一条链 —— **两边各自掷**，
所以同一条扫描线上的朝向常常不同（正面/侧面是整块精灵换掉）。两条带按 M1006 /
`pokecenter` 的先例登记（`SCENE_EXCLUDE`，`diff_pixels_no_exclude` 仍把原始差
报出来）：最差帧那一条的 `excluded_diff_pixels = 93`、`diff_pixels_no_exclude = 95`。

第三位助手（AIDE3 `MOVEMENT_TYPE_WANDER_UP_AND_DOWN`，起点 (2,10)）这一跑**恰好
对上**（两端都在 (2,9) 附近、同朝向），所以没有给它带 —— 它哪天走格不同，会在
带外多出一块（§5 第 3 条）。

### 2.5 连带的一处重定标：`battle_typing` 的端口钟 +1

训练家侧那 1 帧交接帧把端口**切换之后**的一切推后了一帧，而 `battle_typing`（M898）
那条驱动的钟是拿 ROM 的**绝对帧数**定的 —— ROM 侧是"走路 + 8 个 A 拍 + `wait 42` +
逐帧 shot"，钉的是切换**之前**起算的帧号；端口侧是"走到战斗出现 + N 帧"。于是
`N` 要 +1（`BATTLE_TYPING_PORT_FRAME` 119 → **120**，正是那条常量自己的注释写的
"our frame 120 is the ROM's tray frame"）。量的（把这一跑的 shots 里
`rom_battle_typing_f{i:02d}` 与 `ours_battle_typing_f{i+k:02d}` 对起来，带内计数）：

| 偏移 | 带内非零帧 | 带内总 px |
|---|---|---|
| `ours f_{i-1}` | 31 | 1138 |
| `ours f_i`（改前口径的 N=119） | 16（f2/f6/f10/…/f69，各 34..43 px） | 579 |
| **`ours f_{i+1}`（N=120）** | **0** | **0** |
| `ours f_{i+2}` | 15 | 559 |

16 帧的残差全落在打印机那 4 帧一拍的字模上（每帧正好一个字的像素数）；
`ours f_{i+1}` 对 `rom f_i` 70 帧逐帧 0 px ⇒ 端口画的比 ROM 晚一帧，N+1 正好抵掉。

同一条账上量过、**没有**动的：`battle_intro`（同一条 `rust_walk_into_rival_battle`
+ `g.step(338)`）在 337..341 全 **0 px** —— 330..336 那几帧只差 ▼ 游标那一格
（x127..137/y141..148，29 px；游标 ROM 那边自己 9 帧一走、端口 8 帧的钟，同
`intro_pause` 那条排除带的轴），而 337..341 是 5 帧宽的静态窗口，±2 帧都落在同一
相里 ⇒ 这个场景**量不出 ±1**，所以没有动它；`battle_oaks_lab_rival`、
`battle_moves`、`battle_sendout`、`battle_throw` 这一批一个字没改就是 0 px（它们
等的是条件/动画帧，自己会纠）。

## 3. 端口改动

### 3.1 `crates/firered-app/src/game.rs`

| 位置 | 改动 |
|---|---|
| `:74651`（新） | 训练家侧 intro 的 tick：32 帧灰闪之后先走交接帧（`intro.frame <= INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES` 时只 `return`），body 才从第 34 帧起 —— 野生侧 M1006 已有同一行，本片把训练家侧补齐（§2.1 的像素证据） |
| 五处单测 | 帧数口径加上 `INTRO_HANDOVER_FRAMES`，记录 body 相位的条件从 `> INTRO_BLINK_FRAMES` 改成 `> INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES`（见下表） |

| 单测 | 改动 |
|---|---|
| `trainer_battle_intro_runs_the_blinks_then_hands_over` | `frames == 34` → **35**（32 灰闪 + 交接 + body + 变黑一帧） |
| `trainer_battle_intro_plays_the_big_pokeball` | `INTRO_BLINK_FRAMES + BIG_POKEBALL_FRAMES + 1` → `+ INTRO_HANDOVER_FRAMES + …`；记录球相位的条件改 `> INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES` |
| `trainer_battle_intro_plays_the_cave_and_water_rows` | SHUFFLE / SWIRL / RIPPLE 三处都加 `INTRO_HANDOVER_FRAMES` |
| `trainer_battle_intro_plays_the_pokeball_trail` | `INTRO_BLINK_FRAMES + 68 + 1` → `+ INTRO_HANDOVER_FRAMES + 68 + 1`；采样条件同上 |
| `trainer_battle_intro_plays_the_angled_wipes` | `INTRO_BLINK_FRAMES + ANGLED_WIPE_FRAMES + 1` → `+ INTRO_HANDOVER_FRAMES + …`；采样条件同上 |

`INTRO_HANDOVER_FRAMES` 本身（`:1782`）一个字没动 —— 它 1780-1781 行的注释早就
写着"训练家侧走同一条链"，本片只是把代码补齐。

### 3.2 `crates/firered-data/src/battle_transition.rs`

| 位置 | 改动 |
|---|---|
| `:714`（改） | `AngledWipesState::visible`：读 `windows[y.saturating_sub(1)]`（原来是 `windows[y]`），注释里写下 `VBlankCB_AngledWipes` 的 HBlank DMA 时序、`SetGpuReg(…WIN0H, …[1][0])` 的预取、以及"改前每行早 1 px 的 x"这条实测（§2.2） |

`ANGLED_WIPE_FRAMES`(76)、`ANGLED_WIPE_DATA`、`ANGLED_WIPE_DELAYS` 都没动。

### 3.3 `scripts/visual_oracle.py`

* 新场景 `battle_transition_trainer`：`SCENE_TRAINER_TRANS_FRAMES = 109`、
  `SCENE_TRAINER_TRANS_TAPS = 5`、`SCENE_TRAINER_TRANS_WALK = [(down,2),(left,4),(down,1)]`；
* `rom_trainer_transition_scene_lines`（新的 ROM 驱动）；
* `rom_scene` 里的分支（`.ss1` = `battle_oaks_lab_rival.ss1`，代表帧 = 窗口第一帧）；
* `rust_scenes` 里的端口驱动块（自己的 server；整条 starter 链、走到触发行、
  逐帧到 `tintro.frame == 1`、逐帧 capture、窗口末尾断言与 `mode == battle`）；
* 挂进 `SCENES`、`SEQUENCE_SCENES`、`SCENE_SEQ_FRAMES`、`SCENE_EXCLUDE`（两条
  助手带）；**不**挂 `SEQUENCE_EXACT_SCENES`（§2.3 的 2 px，规矩是"逐帧 0 px"）；
* 文件头的场景索引加一条；`own_run` 加它（它要自己那台 server 从头跑链）。

### 3.4 `scripts/visual_oracle.py`——`battle_typing` 的重定标

| 位置 | 改动 |
|---|---|
| `:938` 一带 | `BATTLE_TYPING_PORT_FRAME` **119 → 120**（§2.5 的逐帧证据：改前口径下 16 帧各 34..43 px，`ours f_{i+1} == rom f_i` 则 70 帧 0 px），注释里写明这是训练家侧交接帧的连带账 |

这是 M1006 §5.1 预告过的那件事（"两张场景的端口钟是绝对帧数定标的"）—— 量下来
只有 `battle_typing` 真的需要动（同批的 `battle_intro`/`battle_oaks_lab_rival`/
`battle_moves`/`battle_sendout`/`battle_throw` 都是 0 px，见 §2.5）。

## 4. 门控

（四道门；mGBA 驱动的几道**串行**跑。没有跑 `scripts/battery.sh` —— 那是提交前
的事。）

| 门控 | 结果 | 证据 |
|---|---|---|
| `cargo test -p firered-app --lib` | **1468 passed / 0 failed / 10 ignored**、46.8 s（与 M1006 同一个数：本片没有新增单测，改的是 5 条既有单测的帧数口径 + intro tick 一处） | `/tmp/m1007/app-tests.log` |
| `cargo test -p firered-data --lib` | **315 passed / 0 failed / 0 ignored**、1.8 s（`AngledWipesState` 的窗口单测与 `trainer_transition(Kind::Normal, 5, 5)` 那条都仍过） | `/tmp/m1007/data-tests.log` |
| 视觉 oracle（全 **76** 场景，严格） | **76/76 pass**、`strict_ok: true`、`calibration_ok: true`、`needs_review: []`、877.1 s（M1006 的 75 场景是 854.8 s，本片多一张 109 帧的窗口）；`diff_pixels` 非零的**只有**新场景（22 帧各 2 px、`worst_frame` 73、`excluded_diff_pixels` 93、`diff_pixels_no_exclude` 95、判 pass） | `/tmp/m1007/oracle/report.json`、`oracle.log` |
| 旧 75 张**不变** | M1006 那一跑的 `oracle/shots` 已经不在 `/tmp` 里了（M1005/M1006 的 shots 都没了），所以这一版**没法**逐字节重做 M1006 的"3823 张 PNG 相同"对比。替代证据两条：**(a)** 旧 75 张在新一跑里**逐张 0 px**（对着 ROM 的对照没变）；**(b)** 源码级：两处行为改动只可能碰到训练家 intro（`INTRO_HANDOVER_FRAMES`，而只有本场景的窗口含它）与 `AngledWipesState::visible`（只有 ANGLED_WIPES body 读），其余场景的窗口都不含这两样 | `/tmp/m1007/oracle/report.json` |
| 内容回归 | **37/37 pass**、51.0 s（与 M1006 的 37/37 一致） | `/tmp/m1007/content/report.json`、`content.log` |
| playthrough | **pass，13/13**（`reached` 全 13 个里程碑）、`battles: 459`、`whiteouts: 8`、`wall_seconds: 1056.2 s` —— 与 M1006 的 459 / 8 **一致**，说明端口时序/RNG 未受影响 | `/tmp/m1007/playthrough/first-clear-report.json`、`playthrough.log` |
| 顺带（驱动重定标那一批） | `battle_intro` / `battle_typing` / `battle_oaks_lab_rival` / `battle_moves` / `battle_sendout` / `battle_throw` 单跑一批**全 0 px**（`battle_typing` 重定标之后；见 §2.5） | `/tmp/m1007/battle/report.json` |
| 电池 21 阶段（提交前那一轮） | **全部 PASS，42 分 14 秒**（证据 `/tmp/m1007/battery/`，日志 `/tmp/m1007/battery-run.log`）—— app_tests 1468 passed / 0 failed / 10 ignored（47s）、data_tests **315**（3s）、web_check、content 37/37（51s）、oracle **76 场景严格**（846s，`strict_ok: true`、`calibration_ok: true`、`needs_review: []`；非零只有本片新场景的 2 px（带外）、`excluded_diff_pixels: 93`）、playthrough 13/13（1058s，459 战 / 8 白屏）、field_move（315s）及其余 13 个对照阶段全过；`blocking` 只出报表不门控 | `/tmp/m1007/battery-run.log` |

## 5. 遗留

1. **那 2 px 没有解释掉**（§2.3）：`(129,147)/(130,147)`，ROM 在 i=73 那一帧把
   场地那一格从 `(216,200)` 改成 `(232,232)`、端口两边都没动。窗口/行映射/时钟
   都逐像素对上了，所以它既不是切换的账、也不是动画相位（两端在那 22 帧里都不
   变）。要接着挖的话，剩下的路子是**ROM 侧的内存探针**（`gObjectEvents` 的
   精灵表 / OAM，看那一格是不是多了个只有 2 px 露在外面的精灵）或者照 M1006
   §2.3 的做法逐行 onset 扫那一列。它只有 2 px/帧，没有进排除带。
2. **`battle_transition_trainer` 留在判决级**：带外不是"逐帧 0 px"（22 帧各 2 px），
   所以按规矩没有挂 `SEQUENCE_EXACT_SCENES`。判决线是 192 px（0.5 %），本场景的
   最差帧 2 px —— 判 **pass**；但 0.5 % 的判决看不见"一两像素级"的东西，这一点要
   记住（§2.3 那 2 px 就是判决级别的盲区）。
3. **AIDE3（(2,10) 的 `WANDER_UP_AND_DOWN`）没有带**：它本跑恰好对上。它一次
   游走走格/换朝向就会在带外露出来（AIDE1/AIDE2 那两条带也只盖住两头各自的格子，
   助手若被脚本叫去别处就盖不住了）。它们的 `npc_rng` 是固定种子，所以**同一份
   驱动**下是确定的 —— 驱动一改（例如再动 `SCENE_TRAINER_TRANS_WALK`）要重量。
4. **其余 body 还是单帧/相位级**：本片只把 `ANGLED_WIPES` 的逐行窗口钉住了；
   `POKEBALLS_TRAIL`（训练家 NORMAL 的 row[0]）、`SHAKE/SHUFFLE`、`BIG_POKEBALL`、
   `BLUR`/`GRID_SQUARES`、`SWIRL`/`RIPPLE` 等仍没有逐帧窗口。它们的扫描线效果
   （`REG_BG0HOFS` 的逐行 DMA、`SetSinWave` 的行偏移）**同样有"写的是下一行"的
   问题**（§2.2），要开工照 M1006 §2.3 的逐行 onset 扫一遍即可。
5. **`visible(y)` 只在 `AngledWipesState` 上量到并修了**：`WhiteBarsFadeState::lighten`
   是 M1006 修的（`:y-1`），`ClockwiseWipeState` / `WaveState` / `RippleState` /
   `SwirlState` 的 `visible(y)`/`offset(y)` 仍是"第 y 行用第 y 行"，没有逐帧门控
   能看见它们。
6. **场景成本**：端口侧要走整条 starter 链（约 1 分钟的 server 时间：`m01_boot` +
   两段 warp + Oak 拦路 + 球那一排 + 对手拿球），ROM 侧 5 个 box 的 A 拍 + 109 张
   shot；`--scenes bedroom,battle_transition_trainer` 一跑 ~91 s（含 setup）。
7. **`SCENE_TRAINER_TRANS_TAPS = 5` 是量出来的**：它把 ROM 驱动钉在"第 6 个 A
   按下之后的第 2 帧 = 灰闪第一帧"（drive 第 735 帧）。savestate 或 setup 驱动
   一变，落点要重量（本跑 oracle 自建的 savestate 与独立扫描逐像素同相，见 §1.2）。
8. **`battle_intro` 那一条驱动的 ±1 帧量不出来**（§2.5）：它在 337..341 都是 0 px
   （5 帧宽的静态窗口），而 `BATTLE_TYPING_PORT_FRAME` 那一条量出来要 +1。两者是
   同一条映射（"our clock = the ROM's tray clock + 120"），所以 `battle_intro` 的
   `g.step(338)` 现在**可能**也差一帧 —— 只是那个窗口看不出来。哪天它要当精确门控
   用（或那一段的游标相位一起进门控），先照 §2.5 的办法（把 `ours f_{i+k}` 逐帧
   对 `rom f_i`）重量一次。

## 6. 证据清单（都在 `/tmp/m1007/`）

| 路径 | 内容 |
|---|---|
| `probe/chain_probe2.py` | 端口侧的整条链 + 逐帧 capture（**修好的**驱动；`port/chain` 是它的输出，120 帧 + `clock.json`） |
| `probe/chain_debug.py` | 定位上一版驱动死点的那条探针（`settle_scene` 之后场还锁着、脚本名与 NPC 表） |
| `probe/cmp_seq.py` / `cluster_diff.py` | 逐帧对照（ROM `f{442+i}` ↔ 端口 `i`）与**每一帧的残差 cluster**（§2.3 的 2 px 就是它逐行挖出来的） |
| `probe/rom_scan.py` / `scan_stats.py` | ROM 侧 992 张逐帧扫描（灰闪落点 f442 = drive 第 735 帧）与灰度统计 |
| `probe/flag_probe.py` / `npc_probe.py` | 端口侧的 flag/NPC 探针（注入驱动与真链驱动差在哪三处） |
| `probe/intro_clock.py`、`intro-clock/`（12 张） | `battle_intro` 那条钟的 ±1 帧量测（§2.5）：330..336 差 ▼ 游标一格、337..341 与 ROM 的 shot 逐像素相等 |
| `battle/`、`battle.log` | 重定标之后的对手战场景一批（`battle_intro` / `battle_typing` / `battle_oaks_lab_rival` / `battle_moves` / `battle_sendout` / `battle_throw`）全部 0 px |
| 跨跑复现 | 三条独立跑（`scene-2` 单场景、`battle` 那一批、`oracle` 全量）里同名的 PNG 逐字节相同：`ours_bedroom`、`rom_bedroom`、新场景的 `rom_*_f00/f73` 与 `ours_*_f73`、`rom_battle_typing_f00`（sha256 前 12 位比对）—— 驱动与 savestate 都可复现 |
| `rom/scan1/`（992 张）、`rom/scan1.log` | ROM 侧的逐帧扫描（§2 的 ROM 半边） |
| `port/chain/`（120 张 + `clock.json`） | **改后**的端口逐帧（109 帧窗口 + 尾巴） |
| `port/before-both/`、`port/before-handover/`、`port/before-visible/` | 另外三个版本（改前 / 只回退交接帧 / 只回退行映射）的逐帧 capture |
| `table-after.txt`、`table-before-both.txt`、`table-before-handover.txt`、`table-before-visible.txt` | 四张逐帧表的原始输出（每一帧的 diff px、bbox、cluster） |
| `port/post/`（130 张） | 上一版（注入驱动）的端口 capture —— 用来量出"注入 vs 真链"的场对象差（对手 + 两颗球） |
| `code-backup/` | A/B 用的源码备份（`game.rs`、`.nohandover`、`battle_transition.rs`）与校验和 |
| `scene-2/report.json`、`scene-2.log` | **单场景**那一跑（`--scenes bedroom,battle_transition_trainer`）：`battle_transition_trainer` 0.0052 % / 2 px、`worst_frame 73`、`excluded_diff_pixels 93`、`diff_pixels_no_exclude 95`、verdict pass、校准 ok |
| `oracle/`、`oracle.log` | 全 76 场景那一跑（含新场景） |
| `content/`、`content.log` | 内容回归 |
| `playthrough/first-clear-report.json`、`playthrough.log` | playthrough |
| `/tmp/m1006/oracle/shots`（**已不存在**） | M1006 那一跑的 shots 已经不在 `/tmp` 里了 —— 所以 §4 那行"旧 75 张不变"用的是"旧 75 张在新一跑里逐张 0 px"加上源码级论证，不是逐字节复现 M1006 的 3823 张对比 |
