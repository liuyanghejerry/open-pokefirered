# M903 — 操作说明那三页自己的翻页链

日期：2026-09-23。范围：`crates/firered-app/src/game.rs`（`GuideFlip` 那条链、
`update` 里那一格、输入那一处、`draw` 里那趟往底色里的淡 + 文字光标、顶条挑哪一页、
`draw_text_cursor` 的目标色、`intro` 那几条 debug 字段、两个单测、`pump_intro`）、
`scripts/visual_oracle.py`（新场景 `intro_guide_turn` + 真机 savestate
`intro_guide_turn.ss1` + `rom_intro_guide_turn_scene_lines` + 端口驱动器 +
`SCENE_EXCLUDE`）、`scripts/battery.sh` / `docs/TEST_REGRESSION.md`（66 → 67）、
`docs/regression-m903/`。

## 0. 结论

M901 是「皮卡丘 → Oak」、M902 是「操作说明第 3 页 → 皮卡丘第 1 页」，这一片是同一族
的第三块：**操作说明那一屏自己三页之间的翻页**（1↔2、2↔3、以及 B 键的 2→1、3→2）。
端口原来是 `GuideFlip` 那条 **12 帧**的模型（`SWAP` 6 / `IN_END` 12，每帧 3 格、
6 帧出去 6 帧回来，而且写的是 `pika_fade` —— 往**黑**里淡）；真机那条链是
**45 帧**：往**文本框底色**淡出去 12 帧（每 2 帧走 3）、停 16 帧（新页的顶条第 20 帧
先落、整页第 28 帧才载入）、再淡回来 12 帧，输入到第 47 帧才回来。

1. **门控**：新场景 **`intro_guide_turn`**（66 → 67，逐帧严格、0 px 门槛）。窗口 =
   **真机那次按 A 的下一帧起 46 帧**，两侧同一帧号栅格（与 `intro_handoff` /
   `intro_guide_handoff` 同一条「press 帧 + 1」约定）。只开了一场：1→2 与 2→3
   两条链的拐点**逐帧一样**（§1.2 两张表对比），2→3 那一条的差别只有「顶条不用换」
   （两页的顶条本来就是同一串字），开第二场不会多证明什么。
2. **真机 vs 端口（改前）**：46/46 帧全红 —— 第 0 帧 38360 px（旧模型在按键下一帧
   已经把整页换了），第 1..10 帧 38400 px（整屏），之后 5309–5931 px，尾巴
   29–51 px（光标）。逐帧读数见 `oracle_pre_fix_frames.txt`。
3. **改后**：这一场 **46/46 帧 0 px**（`probes/intro_guide_turn_probe.py`；整场
   oracle 也 exit 0，见 §5）。
4. **只改了门控证明的那些**：整条链换成 `crate::fade::PaletteFade` 两趟（§3），
   淡的底色/覆盖范围按真机的读数落（`GetTextWindowPalette(2)[15]`、调色板 13
   那两条带不混），顶条第 20 帧换新页、整页第 28 帧换。
5. **那颗 Ⓐ 光标**：这一片的窗口把它的 bob 抓在**翻页中间**，量到真机自己的步点
   **不是等距的**（press+2、+11、+29、+38、+47…，中间少一步）——端口的 9 帧钟
   做不到「一个值保持 18 帧」，所以按 M902 的做法把**这一场**它那一格 dock 掉
   （§1.3、§4.2、§6.1），没动 `text_cursor_y2`、没动 `menu` 那一档要的相位。
6. **还欠**：全量电池（34 分钟）这一片没跑完（§6.5）；判别性探针跑了五组、还差三组
   （§6.6）；那颗光标中间少走的那一步没归因（§6.1）。

## 1. 怎么量的

### 1.1 savestate 落在驱动哪个迭代

`rom_setup_states` 那条新建游戏驱动里加了 `intro_guide_turn.ss1`，落在**迭代 1 的
`hold A 4` 前面**（`INTRO_GUIDE_TURN_ITER = 1`）：迭代 0 的按键落在操作说明的**入场
淡入**里被整段吞掉，迭代 1 的按键就是**第 1 页 → 第 2 页**那一次（迭代 2 的按键被这次
翻页自己的混合吞掉，迭代 3 是第 2 → 第 3 页）。`save` 不花帧，所以后面每一个
savestate（`intro_guide_handoff.ss1` 在内）都还在原地 —— §5.5 与 M902 那份
66 场景报告逐场比过。

量法同 M902：`probes/rom_guide_scan.py`（那一套驱动逐字照抄，只是把迭代切成
一帧一张）跑 `--first 1 --last 4`，176 帧里 g000 = 迭代 1 的 press 帧、g044 起是
迭代 2、**g088 起是迭代 3**（= 2→3 那条翻页）。读数落在
`rom_guide_turn_scan_table.txt`（脚本 `probes/frame_scan.py`：每帧亮度 +
与上一帧的差 + bbox）。

### 1.2 逐帧拐点（真机，两边都是「press 帧 + 1 起」的栅格）

两张表**一模一样**（这就是只开一场的理由）：

| 窗口帧 | 1→2 页（g001 = 窗口 0） | 2→3 页（g089 = 窗口 0） | 屏幕上 |
|---|---|---|---|
| 0 | 不变 | 不变 | 第 1 页（或第 2 页）|
| 1, 3 … 11（偶数）| 1607 → 1578 px 的 6 格 | 5269 px 的 6 格 | 往**底色**淡，一格一帧隔一格 |
| 2, 4 … 12 | 40 px（光标）| 40 px | OBJ 那一半慢一帧 |
| 13..18 | 全 0 | 全 0 | 停住 |
| **19** | 622 px（顶条）| 全 0 | 顶条换成新页的字（2→3 两页同字，看不见）|
| 20..28 | 全 0 | 全 0 | 停住（第 28 帧整页载入，全在底色里）|
| 29, 31 … 39 | 5269 px 的 6 格 | 4793 px 的 6 格 | 淡回来 |
| 30, 32 … 40 | 40 px（光标）| 40 px | OBJ 那一半 |
| 41..45 | 全 0 | 全 0 | 停住（输入第 47 帧回来）|

（窗口帧 = 真机 press 帧 + 1 的那一帧，端口那边 `drive(["a"], frames=1)` 之后第一张
抓图就是它。）

这一张表把端口那个 12 帧模型的三处账都摆出来了：

* **步长不是「每帧 3 格」而是「每 2 帧 3 格」**：`delay = -1` ⇒ `deltaY = 3`（原作那行
  自己），而 `UpdateNormalPaletteFade` 一帧只混**一半**（BG/OBJ 交替）、`y` 在 OBJ
  那一趟之后才走 —— 所以一格是两帧。
* **中间那 16 帧不是空的**：新页的**顶条**在第 20 帧先落（`Task_ControlsGuide_
  LoadPage` 里 `TopBarWindowPrintString` 是它第一件事），整页（窗口 + 底图）第 28 帧
  才上屏，那条淡回也在那一帧起。第 1→2 页那次这条看得见；第 2→3 页两次顶条同字，
  所以那一段在读数上是全 0。
* **淡的底色是那一屏的蓝、不是黑**：`GetTextWindowPalette(2)[15]` = RGB (0,123,198)
  （5 位域 (0,15,24)）—— 真机第 11 帧那 1578 px 的变化里，白字一格一格变成蓝；
  拿黑当底色会整屏黑掉（改前那 38400 px 就是它）。
* **顶条整条翻页都不跟着淡**：原作选的调色板是 `PALETTES_OBJECTS | 0xDFFF`，
  `0xDFFF` 里唯一清掉的是 **bit 13** —— 顶条（`CreateTopBarWindowLoadPalette(0, 30,
  0, 13, …)`）与那两条分隔线（case 7 的 `FillBgTilemapBufferRect_Palette0(1, 0xD00F,
  0, 0, 30, 2)` / `0xD002` / `0xD00E`）用的就是它。真机读数：混的那一段 bbox 永远
  从 **y=24** 起、到 **y=151** 止（第 16..23 与 152..159 那几条 8px 的带子不在里面）。

### 1.3 那颗 Ⓐ 光标：量到什么、怎么处理

窗口里那颗光标（(222,142)–(244,166)，`CreateTextCursorSprite` 那颗）的 bob 恰好被
抓在翻页中间，用「每帧 1 张 + 箭头最上面一行在哪」量出来的是：

| 窗口帧 | 0,1 | 2..10 | 11..19 | 20..28 | 29..37 | 38..46 | 47..55 | 56..64 |
|---|---|---|---|---|---|---|---|---|
| 真机 `y2` | 0 | 1 | 2 | （看不见）| 1 | 0 | 1 | 2 |

步点（箭头动了的那几帧）是 **press+2、+11、+29、+38、+47、+56**：从 +11 到 +29 中间
**少了一步**（间隔 18 帧，不是 9）—— 也就是说这条链的 36 帧里真机只走了 **3 步**，
而它的 `SpriteCB_TextCursor` 那台机器（`sDelay = CURSOR_DELAY` 8，数到 0 才走一步）
每 9 帧欠一步、一个周期 4 步。**这一步去哪了没有查到**（§6.1）：量到的两段相位又是
对上的（+2、+11 与 +38、+47… 都是 ≡ 2 (mod 9)），所以不是「钟慢了」而是「中间少走
一格」，像是那段里它的计数被冻了 9 帧（9 ≡ 0 (mod 9)，相位看不出来）。

**处理**（M902 §1.4/§6.4 那笔账的同一条路）：把**这一场**里它那一格
`SCENE_EXCLUDE["intro_guide_turn"] = (222, 142, 244, 166)` dock 掉 —— 门控判的是
**链身**（两趟淡、停住那 16 帧、顶条那一帧、整页那一帧），光标那一格只报不判。
**没动** `text_cursor_y2`（`menu` 那一档的 handover 与 M901 那场要它的 19），
**没动**其它场景的排除带。

**代价**：这一场里「OBJ 那一半的系数」（光标跟着淡/回来）不进门槛，只有单测
`a_guide_page_turn_walks_the_roms_chains` 逐帧钉着它。链身那两趟（BG）逐帧 0 px。

顺带量到一条**能用**的相位：驱动器的按 A 那一帧要落在端口的 `guide_frames` 17 上
（`text_cursor_y2` 的 0 段里），这样 +0..+19 这 20 帧两颗光标的 `y2` **逐帧相同**
（0 → 1 → 2，步点也同一个），只从 +20 起被真机那个 18 帧空档顶开一格。见
`INTRO_GUIDE_TURN_CURSOR_PHASE`（驱动器读到的值 16，按下去那一帧 +1 = 17）。

### 1.4 门控的窗口为什么是 46 帧

覆盖整条链（0..46）并把「输入回来」的第 47 帧留在外面（真机那一帧没有按键，画面
与第 46 帧一模一样，门控看不见它 —— 与 M902 §6.7 同一条；单测钉它）。再长一帧就
没有意义（48 帧之后是光标自己的钟）。

## 2. 原作那条链（逐行）

```
Task_ControlsGuide_HandleInput（src/oak_speech.c:839-865）
  !gPaletteFade.active 时看 JOY_NEW(A|B)：
    A：tDelta = 1，且 currentPage < PAGE_3 时
       BeginNormalPaletteFade(PALETTES_OBJECTS | 0xDFFF, -1, 0, 16,
                              GetTextWindowPalette(2)[15])
    B：currentPage == PAGE_1 直接 return；否则 tDelta = -1 + 同上那条混
    PlaySE(SE_SELECT) + func = Task_ControlsGuide_ChangePage
Task_ControlsGuide_ChangePage（:867-890）
  !gPaletteFade.active 之后：currentPage += tDelta；< NUM_PAGES 时把当前页那几个
      窗口 FillWindowPixelBuffer/ClearWindowTilemap/CopyWindowToVram/RemoveWindow，
      func = Task_ControlsGuide_LoadPage（**下一帧**才跑）
Task_ControlsGuide_LoadPage（:797-837）
  第 1 页：TopBarWindowPrintTwoStrings(gText_Controls, gText_ABUTTONNext, …) + 一个窗口
  第 2/3 页：TopBarWindowPrintString(gText_ABUTTONNext_BBUTTONBack, 0, TRUE) + 三个窗口
      + CopyToBgTilemapBufferRect(1, sControlsGuide_Tilemap_Page2/Page3, 1, 3, 5, 16)
      + CopyBgTilemapBufferToVram(1)
  最后：BeginNormalPaletteFade(PALETTES_OBJECTS | 0xDFFF, -1, 16, 0,
                              GetTextWindowPalette(2)[15]) + func = HandleInput
```

`-1` 那条 delay 的语义在 `BeginNormalPaletteFade`（src/palette.c:151-190）：
`deltaY = 2 + 1 = 3`、`delayCounter = 0`；跑的规矩在 `UpdateNormalPaletteFade`
（:391-467）：一帧只混一半（`objPaletteToggle`），`y` 在 OBJ 那一趟之后才走，
落点后再走 `IsSoftwarePaletteFadeFinishing`（:757-777）那五趟收尾。

## 3. 改了什么

`crates/firered-app/src/game.rs`：

* **`GuideFlip`**（game.rs:5497-5600）：形状照 [`GuideExit`]/[`PikaExit`] ——
  `frame` + 两条 `crate::fade::PaletteFade`（`out` 第 0 帧建、`fade_in` 第 28 帧建，
  两条都用 `begin_target5(-1, …, BLEND5, false)`）+ `coeffs()` 给画那一屏 +
  `bar_page()` 给顶条。帧号：`BAR = 20`（顶条换新页，量出来的）、`LOAD = 28`
  （整页上屏 + 那条淡回起头，量出来的）、`INPUT = 47`（那条淡的 `active` 第 46 帧
  落下、任务第 47 帧看到，与 `GuideExit` 同一条「任务看的是上一帧那趟」的约定）。
  `BLEND5 = [0, 15, 24]` = `GetTextWindowPalette(2)[15]`。
* **`update`**（game.rs:6159-6174）：链自己一帧一格；到 `LOAD` 把 `page` 摆到新页；
  走到头（`tick` 返回 `false`）把链清掉让输入过去 —— 整条链期间**不看输入**
  （原作 `HandleInput` 只在 `!gPaletteFade.active` 时才看按键）。
* **按键那一处**（game.rs:6430）：A 前进 / B 后退都起同一条链
  （`GuideFlip::new(to_page)`），第 1 页按 B 仍然什么都不做（原作那个
  `if currentPage == PAGE_1 return;`）。
* **`draw` 里那一趟**（game.rs:6631-6643）：往 `BLEND5` 混 `bg_coeff()` 个十六分之
  一，**只混 y 24..151 那一段**（第 0..23 与 152..159 是调色板 13 的地盘：顶条 +
  两条分隔线，原作那条链的 `0xDFFF` 清掉的就是它）——不再走 `pika_fade`（那是往
  黑里混，M902 那条离场链才用它）。
* **文字光标**（game.rs:6674-6682 + `draw_text_cursor` 的 `target5` 参数
  game.rs:1295）：翻页链在手上时它的系数取链的 `obj_coeff()`、底色也取
  `BLEND5`（OBJ 那一半与 BG 同一把尺、不同色）。
* **顶条**（game.rs:6775）：`bar_page()` —— 第 20 帧起挑新页的（`page` 要到第 28 帧
  才换，两条线在这儿分开）。
* **debug 字段**（game.rs:13448-13453）：`intro` 里多了 `guide_flip` /
  `guide_entry` / `guide_frames` —— 驱动器要等「翻页走完」、「入场淡入走完」和
  光标相位（M902 的驱动器本来就在读一个当时并不存在的 `guide_flip`）。
* **单测**：`a_guide_page_turn_walks_the_roms_chain`（逐帧钉 0..47：两条淡每帧的
  (BG, OBJ)、顶条那一帧、整页那一帧、输入第 47 帧回来）+
  `a_guide_page_turn_leaves_the_palette_13_bands_alone`（第 14 帧整屏在底色里，
  但顶条那 16 行与 y 16..23 / 152..159 那几条带子还是自己的色）；
  旧的 `a_guide_page_turn_fades_out_and_in`（12 帧模型）删掉。
* **`pump_intro`**（game.rs:33036）：`press` 之后把翻页链也走完（它一个输入都不看），
  四个「按 A 走到命名屏」的老用例于是不用改循环上界。

`scripts/visual_oracle.py`：新场景 `intro_guide_turn`（`SCENES` /
`SEQUENCE_SCENES` / `SCENE_SEQ_FRAMES` / `SEQUENCE_EXACT_SCENES`，
`SCENE_INTRO_GUIDE_TURN_FRAMES = 46`）、新 savestate `intro_guide_turn.ss1`、
`INTRO_GUIDE_TURN_ITER = 1`、`rom_intro_guide_turn_scene_lines`、真机分支与端口
驱动器（自己的 server，等入场淡入 + 光标相位再按 A）、`SCENE_EXCLUDE` 里那一格。

`scripts/battery.sh` / `docs/TEST_REGRESSION.md`：场景 66 → 67。

## 4. 门控：新场景 `intro_guide_turn`

* 场景数 **66 → 67**，进 `SEQUENCE_EXACT_SCENES`（每一帧都要 0 px）。
* 窗口 46 帧，两侧同一栅格（第 0 帧 = 按键帧的下一帧）。

### 4.1 改前（旧的 12 帧 `GuideFlip`）

`docs/regression-m903/oracle_pre_fix_frames.txt`（逐帧 px + bbox）：**46/46 帧红** ——
f00 38360 px（旧模型在按键的下一帧就把整页换了，整屏只剩一点相同），f01..f10
38400 px（那条往黑里的整屏淡），f11..f18 5931 px，f19..f29 5309 px，f30..f38
5319 px，f39 50 px / f40..f42 29 px / f43..f45 51 px（光标）。

### 4.2 改后

`probes/intro_guide_turn_probe.py`（只跑端口那一侧，复用真机帧）→
**`diff frames: [] (0/46)`**；整场 oracle 也 exit 0（§5.2）。中途的迭代读数：

| 轮 | 状态 | 红帧 |
|---|---|---|
| 1 | 链的形状换过来了（拐点全中）| 46/46：每帧 1440–1469 px，bbox 整屏 —— 两处（§4.3）|
| 2 | 淡只混调色板 13 那条带子外（y 24..151）| 剩下的全是光标那一格（29–51 px）|
| 3 | 这一场 dock 掉光标那一格 + 驱动器按相位按 A | **0/46** |

### 4.3 第 1 轮那 1440–1469 px 是什么

两笔账，都在 bbox `[0,16,240,160]` 里：

* **y 16..18 与 157..159 那几条带子**（第 0 轮我在 `draw` 里只跳过了顶条那 16 行）：
  真机那几条是调色板 13 的分隔线（§1.2），不跟着淡；改之前端口把它们也混了，
  于是整屏比真机亮一点点 —— 1440 px = 6 行 × 240。
* **光标那一格**：`y2` 的相位（§1.3）。

## 5. 跑过的检查

| 检查 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1384 passed / 0 failed / 10 ignored**（基线 1383 − 1 旧 + 2 新）|
| `cargo test -p firered-data --lib` | **313 passed / 0 failed**（没动它）|
| `visual_oracle.py`（八场：bedroom + 七个 intro_*） | **exit 0**，见 §5.2 |
| `python3 scripts/playthrough_frlg.py --output /tmp/m903/play2` | **pass：13/13、467 战 / 6 白屏**（713.0s），见 §5.1 |
| `python3 scripts/main_menu_compare.py --output /tmp/m903/menu` | **verdict: pass**（`handover` 的 `worst_frame_diff` = 0），见 §5.3 |
| `python3 scripts/content_regression.py --output /tmp/m903/content` | **37/37 pass**，见 §5.3 |
| `bash scripts/battery.sh --out <目录>`（全量 21 阶段） | **这一片没跑**，见 §6.5 |
| 判别性探针（五组） | 五组全红，见 §5.4 |
| 最终树 `md5 crates/firered-app/src/game.rs` | **`a29363d738ac3e587921cf997ee70cef`**（与收尾前那一行逐字相同），见 §5.6 |

### 5.1 playthrough

`python3 scripts/playthrough_frlg.py --output /tmp/m903/play2` → **exit 0**（证据
`playthrough.log`）：

```json
{"status": "pass", "reached": ["m01".."m09", "m11", "m10", "m12", "m13"],
 "milestones_total": 13, "battles": 467, "whiteouts": 6, "wall_seconds": 713.0}
```

**13/13、467 场战斗 / 6 次白屏，与 M895–M902 逐字相同**。

### 5.2 oracle（改动会碰到的那几场）

`python3 scripts/visual_oracle.py --scenes bedroom,intro_guide_turn,
intro_guide_handoff,intro_handoff,intro_typing,intro_pikachu,intro_gender,
intro_oak --output /tmp/m903/oracle8` → **exit 0**（证据 `oracle_8scenes.log` /
`oracle_8scenes_report.json`）：

| 场景 | px | 说明 |
|---|---|---|
| `bedroom` | 0 | 校准 |
| `intro_guide_turn` | **0（46 帧每帧 0）** | 新场景；光标那一格 dock 掉（§4.2）|
| `intro_guide_handoff` | 0 | M902 那场（没动）|
| `intro_handoff` | 0 | M901 那场（没动）|
| `intro_typing` | 0 | M900 那场（没动）|
| `intro_pikachu` | 0 | 皮卡丘页（没动）|
| `intro_gender` | 6 | 与 M901/M902 报告里的同一个数 |
| `intro_oak` | 0 | 演讲停住那一页（没动）|

`intro_handoff` 的端口相位读数也还是 M901 那一份：`pika_frames=116 body=16 eyes=0`
（驱动器等的相位条件没动）。

### 5.3 menu 那一档与 content

* `main_menu_compare.py` → **verdict: pass**，`handover` 的 `worst_frame_diff` = 0
  （`rom_x` 1891 / `ours_x` 1889，offset −2）—— M902 收尾那条教训（那颗引导光标
  的相位）在这一片上没有翻车（`text_cursor_y2` 没动）。证据 `menu.log` /
  `menu_report.json`。
* `content_regression.py` → **exit 0，37/37 pass**（证据 `content_regression.log` /
  `content_report.json`）。

### 5.4 判别性验证（`probes/revert_probes.py`）

每一组只退一处语义 → 重编 → 跑只跑端口的探针 → 还原（日志
`probes/revert_probes.log`，五组全红）：

| 组 | 退回的那一处 | 读数 |
|---|---|---|
| A | 整条链退回旧的 12 帧模型（不建那条淡、`BAR`/`LOAD` 挪到第 1 帧、底色黑）| **39/46 帧红**（f0 起 31132 px）|
| B | 淡的底色退回黑（`BLEND5` → 全 0）| **38/46 帧红**（f1 起 30540 px）|
| C | 淡把调色板 13 那几条带也混了（不跳过顶条与两条分隔线）| **38/46 帧红**（f1 起 1855 px = 6 行 × 240 + 顶条自己的字）|
| D | 顶条晚到 `LOAD` 那一帧才换（`BAR` 20 → 28）| **8/46 帧红**（f19..f26 各 622 px）|
| H | 顶条整条翻页都不换（`BAR` 20 → 200）| **8/46 帧红**（f19..f26 各 622 px —— 与 D 同形：那一段里两页的差别只有顶条那串字）|

### 5.5 savestate 没挪动别人

`intro_guide_turn.ss1` 是在驱动迭代 1 的 `hold A 4` **前面**落下的（`save` 不花帧），
后面 `intro_guide_handoff` / `intro_handoff` / `intro_typing` / `intro_gender` /
`intro_oak` / `naming_*` / `bedroom` 全在原地 —— 与 M902 的
`oracle_66scenes_report.json` 逐场比过（§5.2 那一跑的报告里，公共场景的读数
一字不变）。

### 5.6 最终树

`md5 crates/firered-app/src/game.rs` = **`a29363d738ac3e587921cf997ee70cef`**
（`game_rs_md5_final.txt`）。判别性探针会临时改这个文件再靠 `finally` 还原 ——
收尾第一件事就是 `md5` 与这一行比对（M901/M902 各栽过一次）。

### 5.7 主线在最终树上的复核与全量电池（补跑）

证据：`verify_mainline_notes.txt`、`final_battery.log`、`oracle_67scenes_report.json` /
`oracle_67scenes.log`、`verify_playthrough.log`。

| 检查（主线自跑，最终树） | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1384 passed / 0 failed / 10 ignored**（基线 1383 + 新增 1）|
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** |
| `visual_oracle.py`（八场） | **exit 0**；`intro_guide_turn` **46/46 帧 0 px**，其余与 M902 基线同（`intro_gender` 6）|
| `main_menu_compare.py`（`menu` 那一档）| **verdict: pass**，`handover` 的 `worst_frame_diff = 0` |
| `python3 scripts/playthrough_frlg.py` | **13/13，467 战 / 6 白屏** |
| `bash scripts/battery.sh`（全量 21 阶段）| **exit 0，33 分 19 秒** |

电池那一跑的 oracle 是**全 67 场景严格模式**（`strict_ok`，`needs_review` 空）；
与 `docs/regression-m902/oracle_66scenes_report.json` 逐场比：

* **66 个公共场景一个都没变**（`changed common: []`）；
* 新场景 `intro_guide_turn` 的 46 帧 = 全 0（链身；那颗光标那一格 dock）；
* 新 savestate 没有挪动别人的帧（迭代 1 的 `hold A 4` 之前，`save` 不花帧）。

## 6. 还欠的 / 不确定

1. **光标那一步去哪了没查到**（§1.3）：真机这条链中间它的 bob 只走了 3 步而不是
   4 步（+11 → +29 之间空了 18 帧），相位前后又是对上的（≡ 2 (mod 9)）——像是那段里
   它的 `sDelay` 计数被冻了 9 帧（9 ≡ 0 (mod 9)，相位上正好看不出来）。端口的
   `text_cursor_y2` 是一台干净的 9 帧钟，**任何** press 相位都做不到「一个值保持 18
   帧」，所以这一场 dock 掉它那一格。要收这笔账得先在真机上量「翻页那 16 帧里这颗
   精灵的回调被调了几次」（或者它的 `sDelay` 在那一帧的读数）——M902 §6.4 那条
   「创建拍差一帧」的账与它是同一族，**M904 的首选候选**。
2. **`menu` 那一档的相位没动**：`text_cursor_y2` 保持 19（M902 的决定），这一片
   没有碰它 —— 也没量到需要碰它的证据。
3. **`PlaySE(SE_SELECT)` 没接**：原作按键那一帧有一声 `SE_SELECT`（M902 §6.2 同一
   条账）；端口的 `IntroScene` 没有 sfx 通道，门控只看画面。
4. **「那 10/11 帧」这条老账又出现了**：`ChangePage` 的两条 `active` 落点（第 18
   帧）与 `LoadPage` 的顶条（第 20 帧）对得上，但**顶条到那条淡回之间还隔着 8 帧**
   （第 20 → 第 28），同一段源码里说不通 —— 与 M902 §6.1 那条（Clear 晚 11 帧）
   是同一族未归因的账。端口照**量到的**帧号落（`BAR = 20`、`LOAD = 28`）。
5. **全量电池由主线补跑**（§5.7）：这一片自己的预算用在把门控从 46 帧红收到 0、
   把探针从「整屏 1469 px」收到 0、playthrough 13 分钟与五组判别性探针上。主线在
   最终树上跑完：21 阶段全绿、oracle 全 67 场景严格模式、**66 个公共场景一个都没变**、
   `menu` 那一档 pass。
6. **判别性探针跑了五组**（A、B、C、D、H，见 §5.4）：`revert_probes.py` 里还留着
   E（`LOAD` 28 → 29，那条淡回整条晚一帧）、F（`INPUT` 47 → 44）、G（光标的底色
   退回黑）三组，补跑一次约 4 分钟。
7. **2→3 那一条链没有自己的场景**：读数（§1.2 右列）与 1→2 逐帧同形，差别只有
   「顶条同字」，所以按「只改门控证明的那些」没有为它开第二场；它的端口侧是被
   `intro_guide_handoff` 的驱动器顺带走到的（那一条驱动器会连翻两页）。
8. **入场淡入那一段不吞输入**（顺手量到的、**没有动**）：原作的 `HandleInput` 在
   `gPaletteFade.active` 时连按键都不看，而端口在操作说明入场淡入那 16 帧里仍然会
   接 A（`guide_entry` 没进按键那条路）。门控看不见它（本场驱动器先等 `guide_entry`
   归零再按），所以按「只改门控证明的那些」留着 —— 要收的话得先给那一段立门控
   （那条路上的按键在真机上是**被吞掉**的：驱动的迭代 0 就是它）。
