# M901 — 皮卡丘介绍页离场 → Oak 演讲第一条消息那条过场链

日期：2026-09-23。范围：`crates/firered-app/src/game.rs`（`IntroScene` 的新状态
`PikaExit` + 按键那一处 + 三处绘制 + `oak_box` 字段 + 一个逐帧单测）、
`scripts/visual_oracle.py`（新场景 `intro_handoff`、真机 savestate
`intro_handoff.ss1`、`rom_intro_handoff_scene_lines`、`SEQUENCE_*` 表、
`intro_typing` 的驱动器锚点）、`scripts/battery.sh` / `docs/TEST_REGRESSION.md`
（场景数 64 → 65）、`docs/regression-m901/`。

## 0. 结论

M900 §6.1 挂的那条账：**皮卡丘第 3 页按下 A 之后那段过场链没被门控照过**
（端口原来是一个 26 帧的 `Flip`，第 18 帧就跳到 Oak 演讲背景 + 盒子；真机那
289 帧里先是按键那一帧不动、接着 24 帧什么都没发生、再淡到黑、黑 80 帧、
Oak 那一屏载入 + 淡入 ~57 帧、再停 80 帧，才轮到盒子）。这一片照 M895–M900
那条路子做：**先立门控 → 看它证明哪一拍 → 只改那一处 → 改完第一件事跑
playthrough**。

1. **门控**：新场景 `intro_handoff`（64 → 65，逐帧严格）。窗口 = **真机离场那一次
   按 A 的下一帧起 305 帧**，两侧同一帧号栅格（`shot`/`capture` 的第 0 张对齐）。
   两端各是一个「按键帧 + 1」（真机 `wait 1` 之后的第一个 `shot`，端口
   `drive(["a"], frames=1)` 交出的第一个 capture —— `debug_step` 会把按键帧之后
   那个 release 帧一起走掉，docs/regression-m896 的 `field_box` 是同一条约定）。
2. **量到的拐点**（真机逐帧打点，§1.4）：光标消失 = 窗口第 1 帧、淡到黑起头 =
   第 25 帧、第一个暗格 = 第 29 帧（BG 那一半）/ 第 30 帧（OBJ 那一半）、全黑 =
   第 58/59 帧、`Task_PikachuIntro_Clear` = 第 64 帧、Oak 载入 = 第 145 帧、淡入
   第一个暗格 = 第 152 帧、`!gPaletteFade.active` = 第 208 帧、**盒子 + 第一个字
   = 第 288 帧**。
3. **改前**同一场景 **305/305 帧全红**（判别性探针 A：把按键那一处退回旧的
   `Flip` 分支 —— 第 0 帧就差了 4325 px（翻页自己那层 BLDALPHA 把文字压暗），
   第 18 帧起整屏换成 Oak 演讲 + 盒子），改后 **305/305 帧 0 px**（没有排除带，
   连光标那一格也逐帧对上）。
4. **只改了那一处**：`IntroScene` 新增 `PikaExit`（原作那条链一帧一格）+ 按键
   那一处分流 + 三处绘制带上淡入淡出的两个系数 + 盒子在打印前不画。
5. **改完第一件事**跑 playthrough：**13/13**（467 战 / 6 白屏，§5.1）。
6. **判别性**：每一处语义单独退回旧行为，门控都红（§4.3）。

## 1. 怎么量的

### 1.1 真机 savestate 落在哪

`rom_setup_states` 那条新建游戏驱动里加了一个 savestate（`save` 不花帧、后面每个
savestate 原地不动）：

* **迭代 10 的 press 就是离场那一次**：迭代 7 的 savestate（
  `intro_pikachu.ss1`）是皮卡丘第 1 页打好的那格，迭代 8、9 是两次翻页
  （1→2、2→3），迭代 10 的 press 把 `currentPage` 加到
  `NUM_PIKACHU_INTRO_PAGES` 上；迭代 16 的 press 打的是 Oak 演讲第一条消息
  （`intro_typing.ss1` 那格），从离场那一次按下的那一帧到盒子 = 6 × 44 + 25 =
  **289** 帧（窗口第 288 帧，§1.3）。
* **状态取在那一帧之前**：`save` 放在迭代 10 的 `hold A 4` **前面**，于是驱动
  刚跑完迭代 9 的 `wait 40`，下一帧就是 press 帧。加完用「与 M900 的
  `oracle_64scenes_report.json` 逐场比」证明没挪动别人（§5.4）。
* **栅格**：窗口第 0 帧 = **press 帧的下一帧**（两侧一样）。真机侧 `load` +
  `press A` + `wait 1`（press 帧）+ 一帧一张 `shot`；端口侧
  `drive(["a"], frames=1)`（press 帧 + `debug_step` 刷出来的那个 release 帧，
  共 2 帧）之后一帧一张 `capture_frame`。真机的 press 帧与它下一帧画面完全相同
  （0 px，§1.4），所以这个「+1」不丢信息。
* 窗口长 **305 帧**：盒子在窗口第 288 帧，末尾四拍是打印机的前四个字
  （288 + 4k，那四拍与 `intro_typing` 的同一台机器同一条节拍）。

### 1.2 探针

* `probes/rom_handoff_scan.py`：从 `intro_pikachu.ss1` 起把迭代 8、9、10 一帧
  一张抓下来（第 0 张 = 离场 press 那一帧），读数在
  `rom_handoff_scan_table.txt`。
* `probes/rom_phase_scan.py`：同样的驱动，但**每一帧**都抓（含两次翻页），
  用来量两块动画的相位（§1.5）。
* `probes/intro_handoff_probe.py`：只跑端口那一侧、复用抓好的真机帧 —— 改一处
  代码 ~40 秒就能知道门控红不红（判别性验证与 §4 的读数都在它上面做）。

### 1.3 逐帧拐点（真机，窗口帧号）

| 窗口帧 | ROM 干什么 | 屏幕上 |
|---|---|---|
| 0 | （press 帧的下一帧）`PIKACHU_INTRO_EXIT` 那一格：`DestroyTextCursorSprite` + `tBlendTarget = 24` | 与 press 帧逐像素相同（光标还在） |
| 1 | `default`：`24 → 23` | **光标没了**（OAM 慢一帧） |
| 2..24 | `default`：每帧 `tBlendTarget--` | 什么都不动（那三块精灵自己的动画照走） |
| 25 | 数到 0：清 WIN 寄存器 + `BeginNormalPaletteFade(PALETTES_ALL, 2, 0, 16, RGB_BLACK)` | 还不变（`y` = 0） |
| 29 / 30 | 淡出每 4 帧走 2（BG 那一半 / OBJ 那一半慢一帧） | 第一格暗（顶条第 8 行 0,123,198 → 0,107,173） |
| 57 / 58 | 第 8 格 | BG 全黑 / 精灵也黑 |
| 64 | `Task_PikachuIntro_Clear`（`!gPaletteFade.active`）：清顶条/窗口/BG1/精灵 | 全黑 |
| 65..144 | `Task_OakSpeech_Init` 的 `tTimer = 80` | 全黑 |
| 145 | 载入 Oak 演讲底图/立绘/平台 + `BeginNormalPaletteFade(PALETTES_ALL, 5, 16, 0, RGB_BLACK)` | 全黑 |
| 152 / 153 | 淡入每 7 帧走 2（BG / OBJ） | 底图第一格亮 |
| 201 / 202 | 最后一格 | 恢复本色 |
| 208 | `!gPaletteFade.active` 之后 `Task_OakSpeech_WelcomeToTheWorld` 的 `tTimer = 80` | 停住 |
| 288 | `OakSpeechPrintMessage` | **盒子 9492 px + 第一个字一起上屏** |
| 292 / 296 / 300 / 304 | 每字 4 帧（新档默认 MID） | e / l / l / o |

（真机的帧号见探针表：`f001` 那一列起；本表的「窗口帧」= 真机 `f` 号 − 1。）

### 1.4 两块动画的相位

窗口头几帧里有三样东西在动：皮卡丘那三块精灵（`sPikachuIntro_PikachuBody_Anim`：
30 帧 image 0 + 30 帧低一像素的 image 16）、光标那颗 Ⓐ 的 `y2`
（`[1,2,1,0]` 每 9 帧一格）、以及第 25 帧起的淡出一个/淡入一个系数。

* 真机：精灵在第 3 帧（`f004`）从 image 16 跳到 image 0（耳朵那一块
  `(20,1)` 的像素从顶条的蓝变成精灵的墨），光标在第 0、1 帧的 `y2` 是 0。
* 端口：两块都由 `pika_frames` 一个钟推（`text_cursor_y2(pika_frames)` 与
  `SpriteAnim::tick`），两者的相对相位是固定的，所以驱动器在皮卡丘第 3 页上
  **等到 `pika_frames` ≡ 116 (mod 180)** 才按下去（180 = 60 与 36 的公倍数）：
  这样第一个 capture（= `drive` 走掉的那 2 帧之后）时钟是 118 —— 精灵在
  image 16 的半周、第 3 帧跳格，光标的 `y2` 在第 0 帧是 0。两个条件同时成立是
  相位对齐的全部要求，`probes/rom_phase_scan.py` 的表可以逐帧核。

## 2. 原作那条链（逐行）

```
Task_PikachuIntro_HandleInput（src/oak_speech.c:981-1075）
  case PIKACHU_INTRO_HANDLE_INPUT：JOY_NEW(A) → currentPage++
      → == NUM_PIKACHU_INTRO_PAGES 时 gMain.state = PIKACHU_INTRO_EXIT
        （同一帧还 PlaySE(SE_SELECT)）
  case PIKACHU_INTRO_EXIT：DestroyTextCursorSprite + PlayBGM(MUS_NEW_GAME_EXIT)
      + tBlendTarget = 24 + gMain.state++
  default：tBlendTarget 每帧 --，数到 0 那一格清 WIN 寄存器、
      ClearGpuRegBits(DISPCNT, DISPCNT_WIN0_ON)、
      BeginNormalPaletteFade(PALETTES_ALL, 2, 0, 16, RGB_BLACK)、
      func = Task_PikachuIntro_Clear
Task_PikachuIntro_Clear（:1077-1092）：!gPaletteFade.active 之后清窗口/BG1/精灵，
      tTimer = 80、func = Task_OakSpeech_Init
Task_OakSpeech_Init（:1094-1116）：tTimer 数到 0 那一格载入底图/立绘/平台、
      PlayBGM(MUS_ROUTE24)、BeginNormalPaletteFade(PALETTES_ALL, 5, 16, 0, RGB_BLACK)、
      tTimer = 80、ShowBg(2)、func = Task_OakSpeech_WelcomeToTheWorld
Task_OakSpeech_WelcomeToTheWorld（:1138-1153）：!gPaletteFade.active 之后 tTimer
      再数 80 帧，然后 OakSpeechPrintMessage(gOakSpeech_Text_WelcomeToTheWorld,
      sOakSpeechResources->textSpeed)
OakSpeechPrintMessage（:1124-1136）：DrawDialogueFrame + AddTextPrinterParameterized2
      + CopyWindowToVram 同一帧 ⇒ 盒子与第一个字同帧上屏（M900 量的那条）
```

两处节奏来自 `palette.c`：`BeginNormalPaletteFade` 自己走一趟
`UpdatePaletteFade`，之后 `CB2_NewGameScene` 每帧走一趟；`delay = 2` 时 BG 那一半
每 4 帧才轮到一次（`delayCounter` 只在 BG 那一趟查），`delay = 5` 时每 7 帧；
OBJ 那一半永远比 BG 慢一帧（`objPaletteToggle`，M862 的模型）。

## 3. 改了什么

`crates/firered-app/src/game.rs`：

* 新结构 **`PikaExit`**（`game.rs:5501` 起）：一帧一格，`frame` 就是 ROM 那条链
  自己的帧号（0 = 离场 press 那一帧）。两个 `crate::fade::PaletteFade`
  （26 帧建的那条 `delay = 2` 淡出、146 帧建的那条 `delay = 5` 淡入）、`tTimer`
  的 80 与 80、`cleared` / `loaded` 两个段位。`tick()` 的次序与 ROM 一致：
  **先看 `!active`（那是上一帧那趟的结果，ROM 里任务先跑、`UpdatePaletteFade`
  后跑）再走这一帧那一趟**；`begin` 建 fade 那一帧不再多走一趟。
* `IntroScene`：新字段 `exit: Option<PikaExit>` 与 `oak_box: bool`（第一条消息的
  盒子印了没有）。
* 按键那一处（`game.rs:6116`）：皮卡丘第 3 页按 A 不再起 `Flip`，改成
  `self.exit = Some(PikaExit::new())` —— 第 1、2 页之间的 `Flip` 一个字没动。
* 绘制三处：`exit_fade()` 给出这条链当前的两个系数；`draw_intro_pikachu` 在画
  三块 sprite **之前**把已经画好的那一屏按 BG 系数混一遍、三块 sprite 自己的
  像素按 OBJ 系数混（`blit_intro_sprite_frame` 新增 `mix` 参数，
  `blit_intro_sprite` 也一样）；`draw_intro_standard_box` 给底图/立绘走 BG、
  平台三块走 OBJ，并且 `oak_box` 为假时直接返回（盒子要等打印）；`text_cursor`
  在第 2 帧起返回 `None`（`CURSOR_LAST = 1`：`DestroyTextCursorSprite` 那一帧的
  OAM 还是旧的）。
* 交棒那一帧（链的第 289 帧）：`revealed = fresh_print_reveal()`、`oak_box = true`
  然后 **`return None`** —— 那一帧就是 `OakSpeechPrintMessage` 的那一趟，不能再
  tick 一次打印机（ROM 的 `RunTextPrinters` 一帧只跑一趟），否则后面每个字都早
  一帧。
* 这一段的输入全吞掉（那 289 帧里页面/打印机/命名那些路都不走）。
* 单测：新增 `the_pika_exit_walks_the_roms_chain`（逐帧钉住链的帧号、每条淡的
  系数拐点、盒子那一帧、输入被吞）；`the_intro_printer_keeps_the_shared_beat`
  的尾巴改成走这条链（原来走的是那个手动构造的 `Flip`）。
* debug state 多一个 `"exit"`（链自己的帧号），驱动/探针靠它对相位。

`scripts/visual_oracle.py`：新场景 `intro_handoff`（`SCENES` /
`SEQUENCE_SCENES` / `SCENE_SEQ_FRAMES` / `SEQUENCE_EXACT_SCENES`，
`SCENE_INTRO_HANDOFF_FRAMES = 305`）、新 savestate `intro_handoff.ss1`、
`INTRO_HANDOFF_ITER = 10`、`INTRO_HANDOFF_PIKA_PHASE = 116`、
`INTRO_HANDOFF_PHASE_CYCLE = 180`、`rom_intro_handoff_scene_lines`、真机场景分支
与端口驱动（自己的 server，与其它 `intro_*` 一样）；`intro_typing` 的驱动器锚点
从「`flip` 落到 page 6」改成「page 6 且 `shown >= 1`」（那条链打印的那一帧），
并且在链上改成逐帧步进（原来每轮 `step(4)`，锚点会晚到 3 帧）。

`scripts/battery.sh` / `docs/TEST_REGRESSION.md`：场景 64 → 65。

## 4. 门控：新场景 `intro_handoff`

* 场景数 **64 → 65**，`SEQUENCE_EXACT_SCENES`（每一帧都要 0 px，不是 0.5% 阈值：
  这条链的拐点全是单帧边沿 —— 光标那一格 40 px、一个字 20–40 px、淡的那一格整屏
  只差一两级，阈值 192 px 永远看不见）。
* 没有排除带：**305 帧全 0 px**。
* 窗口 305 帧、两侧同一栅格（第 0 帧 = press 帧的下一帧，§1.1）。

### 4.1 改前（旧 26 帧 `Flip`）

旧端口在第 3 页按下 A 之后走 `Flip { to_page: 6 }`：第 18 帧整屏换成 Oak 演讲
背景 + 盒子，第 26 帧交回输入。判别性探针的 A 组（把按键那一处退回旧的 `Flip`
分支）读数：**305/305 帧红** —— 第 0 帧就差 4325 px（那 26 帧里翻页自己那层
BLDALPHA 把窗口的文字压暗，真机这一段根本没有任何混合），第 18 帧起是「端口
Oak 演讲 + 盒子 vs 真机皮卡丘第 3 页」（≈ 3.8 万 px），一直红到窗口末尾。

### 4.2 改后的读数

`python3 scripts/visual_oracle.py --scenes bedroom,intro_handoff,intro_typing,
intro_pikachu,intro_gender,intro_oak --output <空目录>` → **exit 0**，六场全 pass，
`intro_handoff` **305 帧每帧 0 px**（§5.2）。

### 4.3 判别性验证

`probes/revert_probes.py`（只跑端口那一侧、复用抓好的真机帧；每一轮改一处 →
重编 → 逐帧比 → 还原）：见 `probes/revert_probes.log` 与 §5.5。

## 5. 跑过的检查

| 检查 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1382 passed / 0 failed / 10 ignored**（改前 1381 + 新增 1） |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed**（没动它） |
| `visual_oracle.py`（六场：bedroom/intro_handoff/intro_typing/intro_pikachu/intro_gender/intro_oak） | **exit 0**，六场全 pass（§5.2） |
| `python3 scripts/playthrough_frlg.py --output <空目录>` | **13/13，467 战 / 6 白屏**（§5.1） |
| `python3 scripts/content_regression.py --output <空目录>` | **37/37**（48s） |
| `bash scripts/battery.sh --out <目录>`（全量 21 阶段） | **exit 0，33 分 39 秒；20 PASS + `blocking` REPORT**（§5.4） |
| 判别性探针（十跑） | 十处各自单独退回旧行为，门控都红（§5.5） |
| 最终树 `md5 crates/firered-app/src/game.rs` | 与电池那一跑逐字节相同（探针跑完还原无差） |

### 5.1 playthrough（改完第一件事）

`python3 scripts/playthrough_frlg.py --output /tmp/m901/play4` → exit 0：

```json
{"status": "pass", "reached": ["m01".."m09", "m11", "m10", "m12", "m13"],
 "milestones_total": 13, "battles": 467, "whiteouts": 6, "wall_seconds": 815.7}
```

**13/13、467 场战斗 / 6 次白屏，与 M895–M900 逐字相同**；电池那一跑里 `playthrough`
阶段 817s 也是同一读数（`battery.log`）。

**这一跑之前先修了驱动器的一个老洞**（`scripts/frlg.py` / `playthrough_frlg.py`，
不是游戏代码）：这段链把开场的帧数往后推了 289 帧，整个 run 的帧时间线跟着挪，
于是 `leave_center` 那条「从道馆中心里 `nav_to(7, 7)` 走到门口」的路赶上了它一直
藏着的竞态 —— 白色出局自己的 warp 在调用者的 `map` 读与这次 `nav_to` 之间落地，
`nav_to` 于是拿「城里的 (22,19) → 屋内的 (7,7)」去查 BFS，报 `no path`（两个格子
在城里都是 `#`）。两处都是驱动器自己的健壮性，改法也是照着它已有的约定来的：

* `nav_to`：一跳走到一半地图变了（warp 在脚下触发）= 这一跳结束，直接返回当前
  状态让调用者重新规划 —— 与它上面那条 whiteout 的处理同一个道理（原来会在
  **新地图**里拿旧地图的目标查 BFS，报的正是这次看到的 `no path`）；
* `leave_center`：进来时若已经不在 `_PokemonCenter_1F` 里就直接返回（那两句
  坐标只对屋内成立）。

两处都只在「本来就要失败」的那条路上生效（成功的 run 里地图不会在一跳中间变），
所以 M895–M900 的 13/13 与 467/6 一字未动 —— 电池那一跑的 `playthrough` 阶段
复跑也是同一个读数。

### 5.2 oracle（改动会碰到的那几场）

`python3 scripts/visual_oracle.py --scenes bedroom,intro_handoff,intro_typing,
intro_pikachu,intro_gender,intro_oak --output <空目录>` → **exit 0**：

| 场景 | px | 说明 |
|---|---|---|
| `bedroom` | 0 | 校准 |
| `intro_handoff` | **0（305 帧每帧 0）** | 新场景，没有排除带 |
| `intro_typing` | 0 | M900 那场（驱动器锚点跟改） |
| `intro_pikachu` | 0 | 皮卡丘页（M604-M605）|
| `intro_gender` | 6 | 与 M900 报告里的同一个数 |
| `intro_oak` | 0 | 演讲停住那一页 |

### 5.3 content_regression

`python3 scripts/content_regression.py --output <空目录>` → exit 0，**37/37 pass**
（48.4s）。证据 `content_report.json` / `content_regression.log`。

### 5.4 battery（全量）与全 65 场景

`bash scripts/battery.sh --out /tmp/m901/battery` → **exit 0，21 个阶段
（20 PASS + `blocking` REPORT），总时长 33 分 39 秒**（`battery.log`）：

| 阶段 | 结果 |
|---|---|
| `app_tests` / `data_tests` / `web_check` | PASS（57s / 2s / 4s；1382 passed / 313 passed）|
| `content` | PASS 48s（37/37）|
| `oracle` | PASS **570s**：**全 65 场景、严格模式，`needs_review` 空** |
| `playthrough` | PASS 817s（13/13，467 战 / 6 白屏，§5.1）|
| `boot` / `title` / `menu` / `field_move` / `level_up` / `dex` / `evolution` | 全 PASS（24s / 72s / 47s / 321s / 11s / 13s / 24s）|
| `coverage` / `coverage_calibrate` / `story_text` / `pokemon_data` / `trainers_data` / `field_moves_table` / `move_anim` | 全 PASS（`blocking` 是 REPORT，不当闸门）|

与 `docs/regression-m900/oracle_64scenes_report.json` 逐场比
（`oracle_65scenes_report.json`，比对脚本的读数）：

* **64 个公共场景一个都没变**（`changed common: []`）—— 包括既有非零的那几场
  （`battle_move_anim` 182 / `summary_flip` 26 / `starter_yesno` 20 /
  `naming_screen` 19 / `intro_gender` 6 / `save_prompt` 2 px，数值与 M900 一字
  不差）；
* 新场景 `intro_handoff` 的 305 帧 = 全 0（无排除带），最差帧 0；
* 这一跑也确认了新 savestate 没有挪动任何别人的帧：`intro_handoff.ss1` 是在
  setup 驱动里迭代 10 的 `hold A 4` **前面**落下的（`save` 不花帧），后面的
  `intro_typing` / `intro_gender` / `intro_oak` / `naming_*` / `bedroom` 全在原地。

### 5.5 判别性验证

`probes/revert_probes.py`（只跑端口那一侧、复用真机帧；每一轮改一处 → 重编 →
逐帧比 → 还原，跑完 `game.rs` 的 md5 与电池那一跑逐字节相同）：见
`probes/revert_probes.log`，十处各自单独退回旧行为**门控都红**：

| 组 | 退回的那一处语义 | 读数 |
|---|---|---|
| A | 整条链退回旧的 26 帧 `Flip`（第 18 帧跳 Oak 背景 + 盒子）| **305/305 帧红**（f0 = 4325 px，f18 起 ≈ 3.8 万 px）|
| B | 光标消失的帧（`CURSOR_LAST` 1 → 0）| 1/305：f0 = 40 px（那一格正好是光标）|
| C | 淡到黑起头那一帧（`FADE_OUT` 26 → 25）| 37/305（f28 = 37808 px 起，每格都早一帧）|
| D | 三块 sprite 用 BG 那一半的系数（OBJ 慢一帧不成立）| 8/305：f29 = 394 px、f33…f57 各 319 px |
| E | 盒子不等打印（页面 6 一上来就画）| 143/305（f145 起 8408 px）|
| F | 打印那一帧多 tick 一次打印机（每个字早一帧）| 4/305：f291 = 31、f295/299 = 20、f303 = 28 px |
| G | 底图不混那条淡入的系数 | 56/305（f145 起 32721 px）|
| H | 淡入的 delay 5 → 0 | 112/305（f147 起 34868 px）|
| I | 黑屏 80 帧 → 79 帧 | 21/305（f151 起，整屏错位）|
| J | 淡出的步长 2 → 0 | 130/305（f27 起 37808 px）|

最终树复验（电池与探针都跑完之后）：
`python3 docs/regression-m901/probes/intro_handoff_probe.py --work
/tmp/m901/battery/oracle` → **exit 0：305 帧全 0**（`probe_port_only_final.log`）。

### 5.6 主线在最终树上的独立复跑（收尾）

子代理那 2 小时的预算用完被杀（没有最终报告），主线接手时按顺序复核了一遍 ——
**最终树的 md5 = `34761b2f81223daeb8adb96f8e691cf1`**（与探针跑完记下的那一份
逐字节相同）：

| 检查（主线自跑，最终树） | 结果 |
|---|---|
| `md5 crates/firered-app/src/game.rs` | `34761b2f81223daeb8adb96f8e691cf1`（与探针后的记录一致）|
| `cargo test -p firered-app --lib` | **1382 passed / 0 failed / 10 ignored** |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** |
| `visual_oracle.py --scenes bedroom,intro_handoff,intro_typing,intro_pikachu,intro_gender,intro_oak` | **exit 0**（`strict_ok` = True、`needs_review` 空）；`intro_handoff` **305/305 帧 0 px**、`intro_typing` 60/60 帧 0 px、`intro_gender` 6 px、其余 0 —— 证据 `oracle_6scenes_report.json`（最终树那一跑）|
| `python3 scripts/playthrough_frlg.py --output <空目录>` | **exit 0：13/13，467 战 / 6 白屏，794.3s** —— 证据 `verify_playthrough.log` / `verify_playthrough_report.json` |

**一条流程上的坑（记下来免得下次踩）**：判别性探针是在 `game.rs` 上「改一处 →
重编 → 比 → 还原」，`finally` 负责还原；探针进程被杀在某一轮中间时，树上会**短暂
留着那一轮的临时回退**（这一次是 J 组：淡出的步长 2 → 0）。所以收尾第一件事应当
是 `md5 crates/firered-app/src/game.rs` 与记录比对、并在最终树上重跑单测 —— 直接
信子代理的「全绿」可能在看一份被探针改过的树（这一次 `FADE_OUT`/`CURSOR_LAST`/
`BLACK_HOLD`/两条 delay 都是对的，还原在 20:14:32 落地）。

## 6. 还欠的 / 不确定

1. **`PlaySE(SE_SELECT)` / `PlayBGM(MUS_NEW_GAME_EXIT)` / `MUS_ROUTE24` 没接**：
   原作这条路在按键与离场那一帧各有一声/一支曲子，端口的 `IntroScene` 从头到尾
   就没有 sfx 通道（连翻页那声 `SE_SELECT` 也没有），这一片没有为它开一条新路，
   门控只看画面。要接的话是另一件事（`update` 的签名 + 六处调用点）。
2. **`NidoranF` 精灵**：`Task_OakSpeech_Init` 里 `CreateNidoranFSprite` 建出来
   是 `invisible = TRUE`（要等 "This world…" 那一段的
   `Task_OakSpeech_ReleaseNidoranFFromPokeBall` 才放出来），所以 Oak 那一屏的
   这一条窗口里它不画也算对 —— 但它一旦要出现，端口还没有这张图。
3. **`ShowBg(2)` / BG 的层开关没建模**：端口按整屏画，链里清 WIN 寄存器、清
   BG1、`ShowBg(2)` 这些寄存器动作没有对应物；可见结果一致（那些帧要么全黑、
   要么两层都可见），但真要再过一层 BG 就得补。
4. **窗口起点是「press 帧 + 1」**：两端都是（§1.1）。真正的 press 帧画面与之逐
   像素相同（真机 0 px，端口那边的 press 帧落在 `drive` 内部、拿不到），所以这
   一格不是漏掉的语义，但严格说窗口不是从 press 帧起的。
5. **`text_cursor_y2` 的钟**：端口这颗光标与三块精灵共用一个 `pika_frames`，真机
   是两颗独立的 sprite 钟（`SpriteAnim` 只对精灵；光标是 `CreateTextCursorSprite`
   的 `sDelay`/`sState` 状态机）。**这一片量到的相位（第 0 帧 `y2` = 0、第 3 帧
   精灵跳格）是自洽的**，但两支钟在真机上会不会在别的路径上漂开（比如翻页时
   光标被隐藏/停走）没有单独量过 —— 这一段窗口里没有翻页，所以门控看不见。
6. **窗口末尾只到第 4 个字**：盒子之后那台打印机 M900 已经逐帧量过（`intro_typing`
   场景 60 帧全 0），这一片不复述；`\p` 停等、A/B 快进那两条账仍在 M900 §6。
7. **`oak_box` 只为这条链服务**：别的进入页面 6 的路（性别问题之后那几页）一直
   是 `true`，所以那个字段读起来像「全局开关」，实际只有链会写它。
8. **`intro_gender` / `intro_oak` / `intro_pikachu` 的驱动器仍然是每轮 `step(4)`**
   （只有 `intro_typing` 改成逐帧）—— 它们比的是稳态，步长不影响判定；如果以后
   要拿它们量相位，得跟 `intro_typing` 一样在链上逐帧走。
9. **playthrough 驱动器的那两处健壮性修改（§5.1）是本片「顺带」的**：它们不是
   游戏代码、门控也不覆盖它们，是这段链把帧时间线整体后移 289 帧之后浮出来的
   老竞态。改法严格照着驱动器自己的既有约定（whiteout 那一支）；如果主线希望
   这类改动单独走一片，可以只留 `intro_handoff` 的门控、把这两处还原 —— 那
   `m11` 会稳定地报 `no path (22,19) -> (7,7)`（两次复跑读数一致）。
10. **`Flip` 里「落到 Oak 演讲那一页」的两支已删**（M901 之后第 3 页的 A 走链，
   落点只可能是皮卡丘那三页；单测 `the_pika_exit_walks_the_roms_chain` 与
   `intro_pikachu` 场景都还绿）。留下的 `Flip` 本体（OUT_END/PRINT/IN_END 与
   `eva`）一个字没动。
11. **黑屏那 80 帧里端口仍然在走三块 sprite 的动画**（真机在 `Task_PikachuIntro_
   Clear` 就把它们销毁了）：可见结果一样（那一整段 `y` = 16，`BlendPalette` 把
   每个色压到 0），所以门控看不见差；真要在那一段接别的可见物就得补销毁。
