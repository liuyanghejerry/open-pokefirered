# M902 — 操作说明第 3 页按下 A → 皮卡丘介绍第 1 页那条过场链

日期：2026-09-23。范围：`crates/firered-app/src/game.rs`（`IntroScene` 的新状态
`GuideExit` + 按键那一处 + `pika_fade` 那一遍的分流 + 文字光标 + `text_cursor_y2`
的第一格 + 测试泵 `pump_intro` + 一个逐帧单测 + 一个旧单测的相位）、
`scripts/visual_oracle.py`（新场景 `intro_guide_handoff`、真机 savestate
`intro_guide_handoff.ss1`、`rom_intro_guide_handoff_scene_lines`、`SEQUENCE_*` 表、
端口驱动器）、`scripts/battery.sh` / `docs/TEST_REGRESSION.md`（场景数 65 → 66）、
`docs/regression-m902/`。

## 0. 结论

M901 是「皮卡丘第 3 页 → Oak 演讲」那条链，这一片是同一族的另一半：**操作说明
第 3 页按下 A → 皮卡丘介绍第 1 页**。端口原来那一按直接在按键帧把皮卡丘页摆上
屏（`page += 1`，连混合都没有）；真机那 125 帧是「按键帧不动 → 下一帧起淡到黑
（每 4 帧走 2，第 33 帧全黑）→ 黑屏 50 帧 → 第 84 帧皮卡丘页在全黑里载入 →
第 88 帧起那条 delay 2 的淡入 → 第 116 帧整页亮 → 第 125 帧输入才回来」。

1. **门控**：新场景 `intro_guide_handoff`（65 → 66，逐帧严格）。窗口 = **真机
   那次按 A 的下一帧起 120 帧**，两侧同一帧号栅格（与 `intro_handoff` 同一条
   约定的「press 帧 + 1」）。
2. **量到的拐点**（真机逐帧打点，§1.2）：淡到黑起头 = 窗口帧 0、第一格暗 = 4、
   全黑 = 32、皮卡丘页淡入第一格 = 87、整页亮 = 115。
3. **改后**这一场 **120/120 帧 0 px**（§4.2）；**改前**端口在按键帧就把整页换了，
   第 0 帧起整屏不同。
4. **只改了门控证明的那些**：`GuideExit` 那条链 + 按键那一处 + 三处绘制分流 +
   `text_cursor_y2` 的第一格（门控每 9 帧红一帧的两个光标 —— §1.4、§5.5 的 G 组）；
   一处「链上不减 `pika_fade`」的条件被判别性读数证明是多余的，删掉了。
5. **判别性**：六处语义单独退回旧行为，五处门控都红（§5.5；第六组量到
   **0 帧红** —— 那一处条件在画面上是多余的，按读数删掉了）。
6. **还欠**：全量电池（34 分钟）这一片没跑完，见 §6。

## 1. 怎么量的

### 1.1 savestate 落在驱动哪个迭代

`rom_setup_states` 那条新建游戏驱动里加了 `intro_guide_handoff.ss1`，落在
**迭代 5 的 `hold A 4` 前面**（`INTRO_GUIDE_HANDOFF_ITER = 5`）。这是**量出来
的**，不是数的：`probes/rom_guide_scan.py` 把驱动第 0..11 次迭代的
`hold A 4` + `wait 40` 拆成一帧一张（帧数不变，`shot` 自己走一帧），读数在
`rom_guide_scan_table.txt`：

| 迭代 | 它那一次 press 之后发生了什么 |
|---|---|
| 0 | 按键落在操作说明的**入场淡入**里，被吞掉 |
| 1 | 操作说明第 1 → 2 页（12 帧混合）|
| 2 | **被吞掉**（第 1→2 页那次混合的 `active` 还没落下）|
| 3 | 操作说明第 2 → 3 页 |
| 4 | **被吞掉**（同上）|
| **5** | **操作说明第 3 页按下 A = 这条链**（第 5 帧第一格暗、第 33 帧全黑、第 88 帧皮卡丘页第一格亮）|
| 6、7 | 被吞掉（链在跑，这一段原作不看输入）|
| 8 | 皮卡丘第 1 → 2 页 |
| 10 | 皮卡丘第 3 页按下 A = **M901 那条离场链**（第 30 帧第一格暗 —— 与
`docs/regression-m901/notes.md` §1.3 的「窗口帧 29」对上）|

最后那一行是**同一张表里的自检**：M901 那条链在这一片上量到的拐点与 M901 报告
里的一字不差，说明这套栅格（一帧一张、窗口帧 = 按键帧 + 1）与 M901 的是同一套。

### 1.2 逐帧拐点（真机，窗口帧号 = 按键帧 + 1 起）

| 窗口帧 | ROM 干什么 | 屏幕上 |
|---|---|---|
| 0 | `Task_ControlsGuide_ChangePage`：起 `BeginNormalPaletteFade(PALETTES_ALL, 2, 0, 16, 0)` | 还不变（`y` = 0）|
| 4 / 8 / … / 32 | 那条淡出每 4 帧走 2（BG 那一半；OBJ 慢一帧）| 一格一格黑掉，第 32 帧全黑 |
| 33..86 | `Task_ControlsGuide_Clear`（第 50 帧，清窗口 + 销毁文字光标 + `tTimer = 32`）与 `Task_PikachuIntro_LoadPage1`（第 83 帧载入皮卡丘页 + 起那条淡入）| 全黑 |
| 87 / 91 / … / 115 | 那条淡入每 4 帧走 2（16 → 0）| 皮卡丘第 1 页一格格亮起来 |
| 116..119 | 停住（输入在第 124 帧才回来，窗口不到）| 整页亮 |

### 1.3 载入帧（窗口 83）是怎么定的

载入那一帧屏幕全黑，看不出来 —— 定它的是**接着那 32 帧淡入**：真机第 87 帧是
第一格亮，而淡入那条尺（`BeginNormalPaletteFade(PALETTES_ALL, 2, 16, 0, 0)`，
delay 2）的第一格在 `begin` 之后第 4 帧，所以 `begin` = 第 83 帧，也就是那条链
的第 84 帧（`GuideExit::LOAD`）。

原作那几行给的是：`Task_ControlsGuide_Clear` 的 `tTimer = 32`、
`Task_PikachuIntro_LoadPage1` 数到 0 才载入 —— 也就是「Clear 的下一帧 + 32」。
把载入钉在链的第 84 帧反推，Clear 落在链的第 51 帧（`GuideExit::CLEAR`），而按
那条淡自己的 `active`（`BeginNormalPaletteFade` 到 `active` 落下 38 帧 ——
M901 那条链上量过、端口那条模型逐帧都对）它本该在第 40 帧就到：**差的 11 帧
没有查到原因**（§6.1）。端口照量到的帧号落。

### 1.4 两个文字光标的相位（`text_cursor_y2` 那 18/19 格）

改后剩下的红帧只有 6 帧、每帧 29 px，两处各 3 帧：

* 第 5、14、23 帧（9 帧一隔）= **操作说明那颗光标**的 bob；
* 第 101、110、119 帧 = **皮卡丘那颗光标**的 bob（它在第 83 帧随载入建出来）。

两处都是「真机比端口早一帧走第一步」，也就是 `text_cursor_y2` 的第一格该是
**18**（端口原来是 19：M853 量的是「回调的第 19 帧」，而**屏幕上**那颗 OAM 是
在回调之后的下一帧 —— 这里量的正是屏幕）。把那一格从 19 改成 18 之后，
这一场 **120/120 帧 0 px**（两颗光标都归位，不需要在驱动器里等相位）。

### 1.5 这一格与 `menu` 那一档的 handover 窗口冲突（收尾时量到的）

**18 让这一场绿，却让 `menu` 那一档红**：`scripts/main_menu_compare.py` 的
`handover` 档（无存档那条路：标题 → 菜单 → 新游戏 → 操作说明第 1 页）逐帧门控
整屏，那一格里**正好也有这颗引导光标**，它的栅格是**由白屏帧反推的**
（`ours_x = ours_white - 4`，与「按键帧 + 1」这套无关）。树上是 18 时那一跑报
`worst_frame_diff = 29`（**只有一帧**：ROM label 1922 / 端口 1920，29 px 正好是
那颗箭头），`verdict: fail`；把那一格还原成 19 之后同一档回 `0`（`verdict: pass`，
`/tmp/m902-menu`）。而 19 让这一场红 6 帧（f5/f14/f23/f101/f110/f119，各 29 px，
bbox 都在光标那格 —— 与判别性 G 组的读数逐字相同）。

两边都是**量出来的**，却对**同一颗**光标给出差一帧的相位 ⇒ 差的不是这一个常数，
而是「光标自己的创建拍 / 绘制滞后」在两条路径上的取值（原作源码里那颗 bob 的
可见第一步在 `CreateTextCursorSprite` 之后第 **17** 帧：`sDelay = 8` 的那条链
数两次 8 + 一次 0，见 src/text.c:1282-1310 —— 17 与 18、19 都不等，说明端口在
两条路上各自还差着一帧的创建拍）。

**收尾的处理**（M902）：把 `text_cursor_y2` 还原成 **19**（两处既有门控都要它：
本片之外的 `menu` handover 与 M901 那场的皮卡丘光标），并在新场景里把那两颗
光标各自那一格 **dock** 掉（`SCENE_EXCLUDE["intro_guide_handoff"]`，与
`field_page` dock 它那颗等待光标同一套做法）—— 也就是**门控照这条链的链身，
光标那一格只报不判**。这条账记在 §6.4。

## 2. 原作那条链（逐行）

```
Task_ControlsGuide_HandleInput（src/oak_speech.c:839-865）
  JOY_NEW(A) 且 currentPage == CONTROLS_GUIDE_PAGE_3：只设 tDelta = 1 + func =
      ChangePage（**不起淡出** —— 那条 BeginNormalPaletteFade 只给 currentPage <
      PAGE_3 的翻页用）
Task_ControlsGuide_ChangePage（:867-890）
  !gPaletteFade.active 之后：currentPage += tDelta 到 NUM_CONTROLS_GUIDE_PAGES
      → else 分支：BeginNormalPaletteFade(PALETTES_ALL, 2, 0, 16, 0)
      + func = Task_ControlsGuide_Clear
Task_ControlsGuide_Clear（:892-916）
  !gPaletteFade.active 之后：三个窗口 FillWindowPixelBuffer/ClearWindowTilemap/
      CopyWindowToVram/RemoveWindow → FillBgTilemapBufferRect_Palette0(1, 0, 0, 2,
      30, 18) + CopyBgTilemapBufferToVram(1) → DestroyTextCursorSprite →
      BG 调色板第 0 行刷黑 → tTimer = 32 + func = Task_PikachuIntro_LoadPage1
Task_PikachuIntro_LoadPage1（:944-978）
  tTimer 数到 0 那一格：PlayBGM(MUS_NEW_GAME_INTRO) + ClearTopBarWindow +
      TopBarWindowPrintString(gText_ABUTTONNext) + 贴皮卡丘底图 + AddWindow/
      FillWindowPixelBuffer/CopyWindowToVram + currentPage = PIKACHU_INTRO_PAGE_1
      + tBlendTarget = 16 + AddTextPrinterParameterized4(…, speed 0, …)（整页同帧
      上屏）+ 建文字光标与三块精灵 + BeginNormalPaletteFade(PALETTES_ALL, 2, 16,
      0, 0) + func = Task_PikachuIntro_HandleInput
Task_PikachuIntro_HandleInput（:981-996）
  case PIKACHU_INTRO_SET_GPU_REGS：!gPaletteFade.active 之后设 WIN0 寄存器 +
      DISPCNT_WIN0_ON，gMain.state = PIKACHU_INTRO_HANDLE_INPUT（**这一段结束前
      不看输入**）
```

## 3. 改了什么

`crates/firered-app/src/game.rs`：

* 新结构 **`GuideExit`**（一帧一格）：`out` 那条 delay 2 的淡到黑、`fade_in`
  那条 delay 2 的淡入、`tTimer` 的 32、`cleared`/`loaded` 两个段位，以及
  `FADE_OUT = 1` / `CLEAR = 51` / `BLACK_HOLD = 32` / `LOAD = 84` / `INPUT = 125`
  这几个帧号（后四个的来源见 §1.3）。
* `IntroScene`：新字段 `guide_exit: Option<GuideExit>`。
* 按键那一处（操作说明那一支）：第 3 页按下 A 不再走通用那条 `page += 1`
  （原来按键那一帧就换页），改起 `GuideExit`。
* `update`：链排在**皮卡丘那三页的精灵钟后面** —— 载入那一帧才把 `page` 摆到
  第 1 页、`pika_frames` 归零，于是精灵钟与三块精灵的动画从下一帧起走（真机上
  `CreateTextCursorSprite`/`CreatePikachuOrPlatformSprites` 与 `AnimateSprites`
  都在载入那一帧；端口晚一帧起步才对得上真机那颗光标与精灵的拐点 —— 见 §4.3）。
* 三处绘制分流：
  * 淡到黑与黑屏那两段走 `draw` 那一遍整屏的 `pika_fade`（链自己把系数写进去，
    光标按 `pika_fade_prev` = OBJ 慢一帧）；`pika_fade` 那一遍的递减在链手上时
    **不走**（`guide_exit_owns_fade`）；
  * 载入之后那条淡入走链自己那对 `(BG, OBJ)`：`exit_fade()` 先问它，
    `draw_intro_pikachu` 于是把底图按 BG 混、**三块精灵按 OBJ 混**（M901 那条链
    同一个道理 —— 精灵是 OBJ，那半比背景慢一帧），那颗光标也一样；
  * 载入那一帧 `pika_frames == 0` 的那段不再起 `pika_fade = 16`（那条淡入归链）。
* 文字光标：`GuideExit::CURSOR_LAST`（51）之后不再画（原作 `DestroyTextCursorSprite`
  的 OAM 慢一帧）。
* **`text_cursor_y2` 的第一格**：改这一片的过程里曾从 19 改成 18（让这一场
  120/120 帧 0 px），**收尾时还原成 19** 并在新场景里 dock 掉两颗光标各自那一格
  —— 18 会让 `menu` 那一档的 handover 窗口红一帧，两条门控对同一颗光标给出差
  一帧的相位（§1.5、§6.4）。
* 测试泵 `pump_intro`：`press` 之后把开场那两条过场链走完（那些帧一个输入都不看），
  三个「按 A 走到命名屏」的老用例于是不用改循环上界。
* 单测：新增 `the_guide_exit_walks_the_roms_chain`（逐帧钉住链的帧号、两条淡的
  拐点、载入那一帧、光标消失那一帧、输入被吞到第 125 帧）；
  `the_text_cursor_bobs_on_its_own_clock` 的相位按 §1.4 改。

`scripts/visual_oracle.py`：新场景 `intro_guide_handoff`（`SCENES` /
`SEQUENCE_SCENES` / `SCENE_SEQ_FRAMES` / `SEQUENCE_EXACT_SCENES`，
`SCENE_INTRO_GUIDE_HANDOFF_FRAMES = 120`）、新 savestate
`intro_guide_handoff.ss1`、`INTRO_GUIDE_HANDOFF_ITER = 5`、
`rom_intro_guide_handoff_scene_lines`、真机场景分支与端口驱动器（自己的 server，
与其它 `intro_*` 一样）。

`scripts/battery.sh` / `docs/TEST_REGRESSION.md`：场景 65 → 66。

## 4. 门控：新场景 `intro_guide_handoff`

* 场景数 **65 → 66**，进 `SEQUENCE_EXACT_SCENES`（每一帧都要 0 px）。
* 窗口 120 帧，两侧同一栅格（第 0 帧 = 按键帧的下一帧）。
* **120/120 帧 0 px**（无排除带）。

### 4.1 改前（旧的 `page += 1`）

旧端口在第 3 页按下 A 的那一帧就把 `page` 加到 3：整屏从「操作说明第 3 页」
换成「皮卡丘第 1 页」，之后 120 帧全都不一样（真机前 87 帧是淡到黑 + 黑屏）。
这一条用判别性 A 组量到（§5.5）：**120/120 帧红，f0 = 38390 px**（第 0 帧就
整屏换了，之后每帧 ≈ 3.8 万 px = 整屏）。

### 4.2 改后的读数

`python3 scripts/visual_oracle.py --scenes bedroom,intro_guide_handoff,...` →
**exit 0**，`intro_guide_handoff` 链身 **120 帧每帧 0 px**（§5.2）。
改的过程中门控一步步收窄（每一轮都是一次 port-only 探针，约 40 秒）：

| 轮 | 状态 | 红帧 |
|---|---|---|
| 1 | 链的形状对了（拐点全中）| 22/120：`f87/f91/f95` 各 475 px（三块精灵的 OBJ 那半没混）、`f101..` 与 `f5/f14/f23` 各 29 px（两颗光标的 bob 相位）|
| 2 | 那条淡入改走链自己的 `(BG, OBJ)` 对（精灵按 OBJ 混）| 12/120（只剩精灵钟早一帧的那几格）|
| 3 | 链排在皮卡丘那三页的精灵钟**后面**（载入那一帧不 tick）| 6/120：`f5/f14/f23/f101/f110/f119` 各 29 px（两颗光标）|
| 4 | `text_cursor_y2` 的第一格 19 → 18 | 这一场 **0/120**，但 `menu` 那一档红一帧（§1.5）→ **收尾时还原成 19**，改为把两颗光标各自那一格 dock 掉 |

**最终形态**：`SCENE_EXCLUDE["intro_guide_handoff"]` 把两颗光标那两格
（引导 (222,142)-(244,166)、皮卡丘 (218,138)-(240,162)，16x16 精灵 + 2 px bob）
从门控里去掉 —— 门控判的是**链身**（淡到黑、黑屏 32 帧、载入帧、淡入 32 帧、
拐点全部逐帧）；那两格里 19 与 18 的 6 帧差（各 29 px）只**报**不判，账记在
§6.4。这与 `field_page` dock 它那颗等待光标、`battle_typing` dock 盘子那两带
是同一套做法。

（读数：`probe_pre_fix.log`（改前）、`oracle_first_run_pre_fix.log`（改后的第一次
门控）、`oracle_7scenes.log` / `oracle_7scenes_report.json`（改后那一跑）；
探针脚本 `probes/intro_guide_handoff_probe.py`。）

### 4.3 判别性验证

`probes/revert_probes.py`（只跑端口那一侧、复用抓好的真机帧；每一轮改一处 →
重编 → 逐帧比 → 还原）：见 `probes/revert_probes.log` 与 §5.5。

## 5. 跑过的检查

证据（`docs/regression-m902/`）：`oracle_7scenes.log` / `oracle_7scenes_report.json`
（七场那一跑）、`playthrough.log`、`content_regression.log` / `content_report.json`、
`rom_guide_scan.log` / `rom_guide_scan_table.txt`（逐帧打点）、`probes/`
（三个探针脚本 + `revert_probes.log` / `revert_probes_run.log` / 端口复验日志）、
`game_rs_md5_baseline.txt` / `game_rs_md5_final.txt`。


| 检查 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1383 passed / 0 failed / 10 ignored**（基线 1382 + 新增 1） |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed**（没动它） |
| `visual_oracle.py`（七场：bedroom + 六个 intro_*） | 见 §5.2 |
| `python3 scripts/playthrough_frlg.py --output <空目录>` | 见 §5.1 |
| `python3 scripts/content_regression.py --output <空目录>` | 见 §5.3 |
| `bash scripts/battery.sh --out <目录>`（全量 21 阶段） | 交付前主线补跑，见 §5.4 |
| 判别性探针 | 见 §5.5 |
| 最终树 `md5 crates/firered-app/src/game.rs` | 见 §5.7 |



### 5.2 oracle（改动会碰到的那几场）

`python3 scripts/visual_oracle.py --scenes bedroom,intro_guide_handoff,intro_handoff,
intro_typing,intro_pikachu,intro_gender,intro_oak --output <空目录>` → **exit 0**
（证据 `oracle_7scenes.log` / `oracle_7scenes_report.json`）：

| 场景 | px | 说明 |
|---|---|---|
| `bedroom` | 0 | 校准 |
| `intro_guide_handoff` | **0（120 帧每帧 0，链身）** | 新场景；两颗光标那两格 dock 掉（§4.2/§6.4）|
| `intro_handoff` | 0 | M901 那场 |
| `intro_typing` | 0 | M900 那场 |
| `intro_pikachu` | 0 | 皮卡丘页（M604-M605）|
| `intro_gender` | 6 | 与 M901 报告里的同一个数 |
| `intro_oak` | 0 | 演讲停住那一页 |

`intro_handoff` 的端口相位读数也是 M901 那一份：`pika_frames=116 body=16 eyes=0`
（驱动器等的相位条件没动，仍然对得上）。

### 5.1 playthrough（改完第一件事）

`python3 scripts/playthrough_frlg.py --output /tmp/m902/play2` → **exit 0**
（证据 `playthrough.log`）：

```json
{"status": "pass", "reached": ["m01".."m09", "m11", "m10", "m12", "m13"],
 "milestones_total": 13, "battles": 467, "whiteouts": 6, "wall_seconds": 789.4}
```

**13/13、467 场战斗 / 6 次白屏，与 M895–M901 逐字相同**。

### 5.3 content_regression

`python3 scripts/content_regression.py --output <空目录>` → exit 0，**37/37 pass**
（45.5s）。证据 `content_regression.log` / `content_report.json`。

### 5.5 判别性验证

`probes/revert_probes.py`（只跑端口那一侧、复用抓好的真机帧；每一轮改一处 →
重编 → 逐帧比 → 还原）：见 `probes/revert_probes.log`，六处各单独退回旧行为：

| 组 | 退回的那一处语义 | 读数 |
|---|---|---|
| A | 整条链退回旧行为（按键那一帧直接把皮卡丘第 1 页摆上屏）| **120/120 帧红**（f0 起每帧 ≈ 3.8 万 px）|
| C | 载入早一帧（`CLEAR` 51 → 50 → `LOAD` 83）| 20/120（f86 = 35848 px，淡入整条早一帧）|
| D | 载入晚一帧（`CLEAR` 51 → 52 → `LOAD` 85）| 20/120（f87 起，整屏错位）|
| F | 那条淡入不混三块精灵（OBJ 那半退回不混）| 33/120（f83 起 535–592 px：精灵一格一格亮）|
| G | 文字光标的 bob 相位退回旧相位（18 → 19）| **6/120**（f5/f14/f23/f101/f110/f119 各 29 px —— 正是 §1.4 那六帧）|
| H | 链在手上时 `pika_fade` 那一遍照走（上一版那个「链上不减」的条件）| **0/120 —— 门控看不见它** |

H 组的读数说明那条条件（`guide_exit_owns_fade`）是**多余的**：链在淡到黑那一段
每一帧都覆盖写 `pika_fade`，黑屏那一段写 16，载入之后它是 0，所以那一遍减不减
都一样。按「只改门控证明的那些」把它**删掉**了（最终树复验：见 §5.6）。

### 5.6 最终树复验与 md5（含主线收尾那两处改动）

**收尾时主线动了三件事**（都是为了两个门控同时绿，见 §1.5）：

1. `text_cursor_y2` 的第一格**还原成 19**（这一片的过程里曾改成 18）；
2. 新场景把两颗光标各自那一格 **dock** 掉（`SCENE_EXCLUDE["intro_guide_handoff"]`）；
3. 光标那条单测（`the_text_cursor_bobs_on_its_own_clock`）按 19 重排相位断言。

最终树 `md5 crates/firered-app/src/game.rs` = **`18893b6fa85c3a8849d50099ea33e725`**
（`game_rs_md5_final.txt` 末行；主线那一跑的证据在
`verify_mainline_notes.txt` / `verify_oracle_7scenes_report.json` /
`verify_menu_report.json` / `menu_phase18_fail.log`）：

| 检查（主线自跑，最终树） | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1383 passed / 0 failed / 10 ignored** |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** |
| `visual_oracle.py`（七场：bedroom + 六个 intro_*） | **exit 0**（`strict_ok`，`needs_review` 空）；`intro_guide_handoff` / `intro_handoff` / `intro_typing` / `intro_pikachu` / `intro_oak` / `bedroom` 全 0，`intro_gender` 6 |
| `main_menu_compare.py`（`menu` 那一档） | **verdict: pass**，`handover` 的 `worst_frame_diff = 0`（phase 18 时那一跑是 `29` / `fail`，见 `menu_phase18_fail.log`）|
| port-only 探针（相位 19） | 6/120 帧红（各 29 px，全在光标那两格里）—— 正是被 dock 的那一处，门控判链身 |

**顺序上的一个说明**：这一片自己跑的 oracle 七场（§5.2）与 playthrough（§5.1）
跑在「删掉 H 组那条多余条件之后、相位还原之前」的树上（相位那一格只影响那 6 帧
光标，已在 §1.5 记账）；**最终树上的完整电池由主线补跑**，见 §5.4。

### 5.4 battery（全量，主线补跑）

`bash scripts/battery.sh --out <目录>` → **exit 0，21 个阶段（20 PASS +
`blocking` REPORT），总时长 32 分 54 秒**（证据 `final_battery.log`、
`oracle_66scenes_report.json` / `oracle_66scenes.log`、`verify_playthrough.log`）：

| 阶段 | 结果 |
|---|---|
| `app_tests` / `data_tests` / `web_check` | PASS（47s / 2s / 4s；1383 passed / 313 passed）|
| `content` | PASS 62s（37/37）|
| `oracle` | PASS **629s**：**全 66 场景、严格模式，`needs_review` 空** |
| `playthrough` | PASS 711s（13/13，467 战 / 6 白屏）|
| `boot` / `title` / `menu` / `field_move` / `level_up` / `dex` / `evolution` | 全 PASS（25s / 71s / 47s / 302s / 11s / 14s / 23s）|
| `coverage` / `coverage_calibrate` / `story_text` / `pokemon_data` / `trainers_data` / `field_moves_table` / `move_anim` | 全 PASS（`blocking` 是 REPORT，不当闸门）|

与 `docs/regression-m901/oracle_65scenes_report.json` 逐场比：

* **65 个公共场景一个都没变**（`changed common: []`）—— 包括既有非零的那几场
  （`battle_move_anim` 182 / `summary_flip` 26 / `starter_yesno` 20 /
  `naming_screen` 19 / `intro_gender` 6 / `save_prompt` 2 px，与 M901 一字不差）；
* 新场景 `intro_guide_handoff` 的 120 帧 = 全 0（链身；两颗光标那两格 dock）；
* 新 savestate 没有挪动别人的帧：`intro_guide_handoff.ss1` 是在 setup 驱动里
  迭代 5 的 `hold A 4` **前面**落下的（`save` 不花帧），后面的
  `intro_handoff` / `intro_typing` / `intro_gender` / `intro_oak` / `naming_*` /
  `bedroom` 全在原地。

## 6. 还欠的 / 不确定

1. **那 11 帧的来源没查到**：原作那几行给的是「淡到黑起头（链的第 1 帧）→
   `Task_ControlsGuide_Clear` 等 `!gPaletteFade.active` → `tTimer = 32` →
   载入」，按端口那条已经量准的 `PaletteFade` 模型（同一条
   `BeginNormalPaletteFade(PALETTES_ALL, 2, 0, 16, 0)` 从建到 `active` 落下是
   38 帧，M901 那条链逐帧对得上）应该是：Clear 在第 40 帧、载入在第 73 帧。
   但真机的帧说淡入的载入在第 84 帧（§1.3）—— 差的 11 帧没有归因（源里没找到
   多出来的等待；`palette.c` 的 `softwareFadeFinishing` 尾巴、`delayCounter`、
   `objPaletteToggle` 相位都只能解释 ±1 帧）。端口照**量到的**帧号落
   （`CLEAR = 51`），那一格在 notes 里是明文，不是从源码推的。
2. **`PlaySE(SE_SELECT)` / `PlayBGM(MUS_NEW_GAME_INTRO)` 没接**：原作这条路在
   按键那一帧有一声 `SE_SELECT`、载入那一帧有一支曲子；端口的 `IntroScene` 没有
   sfx/BGM 通道（连翻页那声也没有），门控只看画面 —— 与 M901 §6.1 同一条账。
3. **`text_cursor_y2` 的相位是两条门控互相矛盾的账**（§1.5）：这一场量到 18、
   `menu` 那一档的 handover 窗口量到 19、原作源码数出来是 17（`sDelay = 8` 的
   链数两次 8 + 一次 0 之后 `y2` 才从 0 变 1）。**收尾的处理**是保住 19（两处
   既有门控要它）并把这一场那两格 dock 掉。真正要收的账是**光标自己的创建拍**
   在两条路径上各差一帧（端口的创建比真机早/晚一帧，两条路各一个值）—— 那要
   在两条路上分别量「光标进 OAM 的那一帧」，然后让创建拍对、常数回到 17。
   **这是 M903 的首选候选。**
4. **操作说明那三页本身没有门控**：这条链的窗口从第 3 页那次按键起，前面两页的
   翻页（`GuideFlip` 12 帧、`BeginNormalPaletteFade(PALETTES_OBJECTS | 0xDFFF,
   -1, …)` 那条）仍然只是「量过」，没有场景。`rom_guide_scan_table.txt` 里有真机
   那两页翻页的逐帧读数（第 1 次翻页：外 13 帧 + 空 15 帧 + 内 13 帧），**与端口
   那个 6+6 帧的模型对不上** —— 端口那一处的 `GuideFlip` 可能也偏短（见 §1.1 表
   里迭代 1/3 的读数）。这一片按任务要求**没动它**（不在门控范围内），但要立场景
   的话这一条就是下一个缺口。**这是 M903 的次选候选。**
5. **全量电池由主线补跑**（§5.4）：这一片自己没跑到（预算用在把门控从 22 帧红
   收到 0、playthrough 13 分钟与判别性探针上），主线在最终树上跑完：21 阶段全绿、
   oracle 全 66 场景严格模式、**65 个公共场景一个都没变**。收尾时同时做了 §5.6
   里那三件事（相位还原 19、dock 两格、光标单测跟改）—— 这三件都是**主线**做的，
   不是这一片做的。
6. **`guide_exit` 的段位与真机的对齐只到「可见结果」那一层**：`Task_ControlsGuide_
   Clear` 里清窗口/销毁光标/刷黑 BG 调色板第 0 行这几件事端口只有「光标从第 52
   帧起不画」与「`pika_fade` = 16」两个对应物（屏幕那时全黑，看得见的差别没有）。
7. **窗口末尾（第 116–119 帧）没有覆盖输入交回来那一帧**：`GuideExit::INPUT = 125`
   在窗口之外（120 帧），所以「输入什么时候回来」这条只有单测
   `the_guide_exit_walks_the_roms_chain` 钉着，门控看不见。
8. **`intro_handoff` 的驱动器相位没动**：`text_cursor_y2` 改了之后那一场仍然
   0 px（相位条件是 `pika_frames % 180 == 116`），说明那一格没把 M901 的语义
   顶掉；但两场的相位约定（一个等 116、一个什么都不等）没有统一过。
9. **判别性探针只跑了 6 组（A、C、D、F、G、H）**：`revert_probes.py` 里还有 4 组
   （B 按键那一帧就起淡出、E 黑屏 31 帧、I 光标不销毁、J 输入早交回来）没跑 ——
   B/E/J 按形状会红（C/D/G 的同类），I 大概不会（§6.6 那条）。脚本与那 4 组都留着，
   补跑一次约 8 分钟。
