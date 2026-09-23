# M900 — 开场那台自带 typewriter：新打印机第一帧就落第一个字 + `\n` 收 `per - 1`

日期：2026-09-23。范围：`crates/firered-app/src/game.rs`（`IntroScene` 的
`tick_printer` / `fresh_print_reveal` / 新字段 `break_wait` / `update` 的
`text_speed` 参数与五处接线 / 一个新单测 + 既有 intro 单测的签名跟改）、
`scripts/visual_oracle.py`（新场景 `intro_typing`、真机 savestate
`intro_typing.ss1`、`rom_intro_typing_scene_lines`、`SEQUENCE_*` 表）、
`scripts/battery.sh` / `docs/TEST_REGRESSION.md`（场景数 63 → 64、app 单测数
1380 → 1381）、`docs/regression-m900/`。

## 0. 结论

M899 §6.1 挂的那条账：**Intro 那台自带 typewriter 没被门控照过**。这一片照
M895–M899 五次成功的路子做：**先加覆盖它的门控 → 看它证明哪一拍 → 只改那一处
→ 改完第一件事跑 playthrough**。

1. **门控**：新场景 `intro_typing`（63 → 64，逐帧严格）。窗口 = **盒子落地那一
   帧起 60 帧**，两侧同一帧号栅格：Oak 演讲**第一条消息**（"Hello, there!\nGlad
   to meet you!"，全游戏最先出现的文字）在**新档默认 MID**（每字 4 帧）下从打字
   的第一拍、第一行 13 个字、那个 `\n`，一直到第二行前两个字（`Gl`）。
2. **量到的是两处**（都在同一台打印机里，下面都按"盒子落地那一帧 = +0"算）：
   * **新打印机的第一个字要与盒子同帧上屏**：真机 **+0** 就是盒子与 "H" 一起出现
     （`OakSpeechPrintMessage` 同一帧里 `DrawDialogueFrame` + `AddTextPrinter
     Parameterized2` + `CopyWindowToVram(COPYWIN_FULL)`，而 `CB2_NewGameScene`
     的 `RunTextPrinters` 跟在任务后面，src/oak_speech.c:677-683/1124-1136）；
     端口原来是 **+4** 才落第一个字（`type_acc >= 4`）。
   * **`\n` 要收 `per - 1` 帧**：真机第一行最后一个字（"!"）在 **+48**、第二行
     第一个字（"G"）在 **+55**（差 7 = `2 * per - 1`）；端口原来是 +52 → **+56**
     （差 4），即**每个 `\n` 之后的字都早 3 帧** —— 与 M899 在场地框上量到的
     同一条（同一个 `RenderText`）。
3. **改前**同一场景 **60 帧里 50 帧红**，差值 14–40 px（**单字格**，0.5% 阈值
   192 px 永远看不见）；改后 **60/60 帧 0 px**。
4. **只改了那一处**：`IntroScene` 的打印机 —— 一行 `tick_printer`（共用
   `text_speed_per_char` / `line_break_frames` / `Page::newline_breaks_after`）
   加一行 `fresh_print_reveal`。顺带把"每字 4 帧"这个写死的档位换成
   `Game::text_speed` 的读数（原作这条路读的就是 `GetTextSpeedSetting()`，
   src/oak_speech.c:761）。
5. **改完第一件事**跑 playthrough：**13/13**（467 战 / 6 白屏，838.6s，与
   M895–M899 的 467/6 一字不差，§5.1）。
6. **判别性**：两处各自单独改回旧行为，门控都红（54 帧 / 6 帧，§4.3）——两处
   都有独立证据，不是"一处改动顺手带过的"。

## 1. 怎么量的

### 1.1 场景：从 Box 落地那一帧起 60 帧

窗口锚在**盒子落地那一帧**（两侧都能唯一确定的"这一页打印机的第一帧"），
**不是**某个按键帧：两台引擎走到这一页的路子完全不一样 ——

| | 从"离开 Pikachu 第 3 页"到盒子落地 |
|---|---|
| 真机 | `PIKACHU_INTRO_EXIT` 的 24 帧混合 → `BeginNormalPaletteFade(…, 2, 0, 16, …)` 淡到黑 → `Task_PikachuIntro_Clear` → `Task_OakSpeech_Init` 的 `tTimer = 80` → `BeginNormalPaletteFade(…, 5, 16, 0, …)` 淡入 → `Task_OakSpeech_WelcomeToTheWorld` 才打印（src/oak_speech.c:1051-1121）。这一段**完全不看输入**：驱动在这期间连按的几个 A 全被吞掉，盒子的落地只跟着那次"离场"的 A 走（实测：驱动迭代 15 那次 press 与盒子之间只有 69 帧，说明它不是离场那次）|
| 端口 | 一个 26 帧的 `Flip`（`Flip::PRINT` = 第 18 帧 = 盒子那帧）|

所以窗口两侧各自从"自己盒子落地那帧"开始数（真机是 `intro_typing.ss1` +
一帧一张；端口是 `intro.flip` 落到 `page == 6` 那一帧起一帧一张），比的是
**打印机自己的节拍**：第一个字与盒子的关系、字距、`\n` 那一拍。

文本（端口 `assets/text/lines.json` 与 ROM `data/text/new_game_intro.inc`
`gOakSpeech_Text_WelcomeToTheWorld` 一字不差，页 6 = 它的第一个 `\p` 段）：

```
Hello, there!\n
Glad to meet you!\p …
```

第一行 13 个字、第二行 17 个字（`Page::char_len()` = 30），`\n` 落第 13 个字
之后。

### 1.2 真机那一侧（探针 A2/A3）

`savestate: intro_pikachu.ss1` → 按 setup 驱动重放迭代 8..15（每次 `hold A 4` +
`wait 40`）→ 迭代 16 的 `hold A 4` + `wait 21` → **`save intro_typing.ss1`**
（= 盒子落地前**一帧**）→ 之后一帧一张（`shot` 自己先跑一帧再截，docs/
regression-m896 的标定）。读数（`probes/` 里脚本跑出来的逐帧差分）：

| 帧 | 是什么 |
|---|---|
| 25 | **盒子 9492 px + "H" 的 40 px 一起上屏** |
| 29 / 33 / 37 / 41 / 45 | e / l / l / o / ,（每个 4 帧）|
| 49 | 空格（无墨，但占 4 帧）|
| 53 / 57 / 61 / 65 / 69 / 73 | t / h / e / r / e / **!**（第一行最后一个字）|
| **80** | **"G"**（第二行第一个字）：73 → 80 = **7 = `2 * per - 1`**，即 `\n` 收 `per - 1` = 3 帧 |
| 84 / 88 / 92 … | l / a / d …（恢复 4 帧）|
| ~149 起 | `\p` 停等：等待光标 8–9 帧一次的闪（窗口外）|

`save` + 60 帧、再 `load` 回来 + 60 帧 → 两组帧**逐字节相同**（探针 A3），
所以这个 savestate 可以当"逐帧栅格"的起点用。

### 1.3 端口那一侧（探针 B1/B2/B3）

同一段文本、同一台打印机（`IntroScene` 在 `Flip::PRINT` 那帧把 `page` 置 6、
同一帧画出盒子）。**改前**：

| 帧（相对盒子那帧）| 真机 | 端口（改前）|
|---|---|---|
| 0 | 盒子 + "H" | 盒子（**没有字**）|
| 4 / 8 / … / 48 | e / l / … / **!**（13 个字）| "H" 在 4、…、"!" 在 **52**（整条晚 4 帧）|
| 55 | **G**（`\n` 之后第一个字）| "G" 在 **56**（`\n` 只花了 4 帧）|

即：**头 13 个字整体晚 4 帧**（第一个字那一拍），**`\n` 之后只晚 1 帧**（因为
换行那一拍端口一分不收，把 3 帧的差吃掉了大半）。

### 1.4 端口那 60 帧自己长什么样

**改后**（`probes/intro_typing_probe.log`）：f00 = 盒子 + "H"，f04 / f08 …
f48 = 第一行最后一个字，f49–f51 一个字不动（换行那 3 帧），f55 = "G"、
f59 = "l" —— 与真机那一列逐帧对上（`intro_typing` 场景 60/60 帧 0 px）。

## 2. 原作那条链（逐行）

```
Task_NewGameScene case 5（src/oak_speech.c:760-762）:
  sOakSpeechResources->textSpeed = GetTextSpeedSetting();   // OPTIONS 的档位
  gTextFlags.canABSpeedUpPrint = TRUE;

OakSpeechPrintMessage(str, speed)（src/oak_speech.c:1124-1136）:
  DrawDialogueFrame(WIN_INTRO_TEXTBOX, FALSE);
  AddTextPrinterParameterized2(WIN_INTRO_TEXTBOX, FONT_MALE, str, speed, …);
  CopyWindowToVram(WIN_INTRO_TEXTBOX, COPYWIN_FULL);        // 同一帧里三件事

CB2_NewGameScene（src/oak_speech.c:677-683）:
  RunTasks(); RunTextPrinters(); AnimateSprites(); BuildOamBuffer(); UpdatePaletteFade();
  ⇒ 打印机的**第一次运行就在创建它的那一帧**（`AddTextPrinter` 把
    `delayCounter` 置 0，`RenderText` 见到 0 直接出字，src/text_printer.c:68-78 /
    src/text.c:639-656），而窗口的 `COPYWIN_FULL` 也落在这帧
  ⇒ **盒子与第一个字同帧上屏**

之后每个字 : `delayCounter` 在 `textSpeed`（= `per - 1`）与 0 之间循环，
`per` 帧一个字；`CHAR_NEWLINE`（src/text.c:663-666）把计数器重新装表后返回
`RENDER_REPEAT`，`RenderFont` 的 `while (TRUE)` 原地再转一圈（src/text_printer.c:
145-153）—— 换行后第一个字多等 `per - 1` 帧。这两条 M895/M898/M899 已经在场地框
与对战框上量过，这一片在**开场这台**上又量了一遍（0 → 25、73 → 80）。
```

端口这一片的对应：

| 原作 | 端口 |
|---|---|
| `sOakSpeechResources->textSpeed` = `GetTextSpeedSetting()` | `IntroScene::update` 的新参数 `text_speed` → `text_speed_per_char` |
| 新打印机 `delayCounter = 0`（第一帧出第一个字）| `fresh_print_reveal()`（= 1）|
| 每字 `per` 帧 | `tick_printer` 的 `type_acc`（共用节拍）|
| `CHAR_NEWLINE` 那一拍 `per - 1` | `tick_printer` 的 `break_wait += newline_breaks_after(revealed) * line_break_frames(per)` |
| `\p` 停等后继续（计数器已装表，再等 `per` 帧）| `self.sub += 1; revealed = 0` —— **没动**（原地那条路仍然 `per` 帧** |

（`\p` 继续那一拍是**按原作推的**：`RENDER_STATE_CLEAR` 只填窗口、把状态放回
`HANDLE_CHAR`（src/text.c:863-871），`delayCounter` 在读到 `\p` 时就装到
`textSpeed` 了（src/text.c:652-657），所以那一段的第一个字等 `per` 帧 —— 端口
的 `revealed = 0` 正好是这个读数，M897 在场地框的翻页上量到的是同一件事。这一片
没有单独给它上门控，见 §6.3。）

## 3. 改了什么

`crates/firered-app/src/game.rs`（`IntroScene`）：

* 新字段 `break_wait: u32`（换行欠的帧），`new()` / 六处页面或子页起步时清零；
* `fn fresh_print_reveal() -> usize { 1 }`：**新**打印机的第一个字落在创建它的
  那一帧（盒子就在那一帧上屏）。六处"新一页"的入口改调它：flip 的 `PRINT`、
  命名屏返回的两处、性别问题的 A、普通翻页那一处；**`\p` 继续那一处不动**
  （那不是新打印机）；
* `fn tick_printer(&mut self, pages: &[Page], per: u32)`：**共用节拍** ——
  `type_acc` 攒 `per` 帧出一个字，`break_wait` 里欠 `Page::newline_breaks_after`
  × `line_break_frames(per)`；两处打字循环（flip 尾段、主循环）都走它；
* `update(…, text_speed: u8, …)`：`per = text_speed_per_char(text_speed)`，
  写死的 4 帧/字去掉；A/B 跳过那一下顺手 `break_wait = 0`（原作按键把计数器
  清零，src/text.c:639-649）；
* 单测：新增 `the_intro_printer_keeps_the_shared_beat`（MID/SLOW/FAST 三档逐帧
  钉住拐点 + 走一遍 flip 入口）；既有 intro 单测的 `update` 调用补上 `1`（MID）。

`scripts/visual_oracle.py`：新场景 `intro_typing`、新 savestate
`intro_typing.ss1`（setup 驱动的迭代 16，`wait` 拆成 21 + 19 帧把状态夹在盒子
前一帧，`save` 不花帧、后面每个 savestate 原地不动）、`rom_intro_typing_scene
_lines`、`SCENES` / `SEQUENCE_SCENES` / `SCENE_SEQ_FRAMES` /
`SEQUENCE_EXACT_SCENES` / `SCENE_INTRO_TYPING_FRAMES = 60`、真机场景分支与端口
驱动（自己的 server，与其它 `intro_*` 一样）。

`scripts/battery.sh` / `docs/TEST_REGRESSION.md`：场景 63 → 64、app 单测
1380 → 1381。

## 4. 门控：新场景 `intro_typing`

* 场景数 **63 → 64**：`SCENES` + `SEQUENCE_SCENES` +
  `SCENE_SEQ_FRAMES["intro_typing"] = SCENE_INTRO_TYPING_FRAMES (= 60)` +
  `SEQUENCE_EXACT_SCENES`；`battery.sh`、`docs/TEST_REGRESSION.md` 同步；
  场景自一条服务（自供、自开自关，与 `field_typing_nl` 同款）。
* 窗口：§1.1 的 60 帧，两侧同一帧号栅格（**盒子落地帧 = 0**），**逐帧严格**：
  改前那 50 帧每帧 14–40 px，0.5% 阈值（192 px）永远看不见。
* **没有**排除带（`SCENE_EXCLUDE` 里没有它）：窗口里没有光标（Oak 演讲的页
  不建 `CreateTextCursorSprite`）、没有 NPC、`\p` 停等的闪在窗口外。
* **判别性**（§4.3）：两处各自单独改回旧行为都红。

### 4.1 真机 savestate 怎么来的

setup 驱动的迭代 16（`i == INTRO_TYPING_ITER`）是打印那条消息的那一次；它的
`hold A 4` + `wait 40` 拆成 `hold A 4` + `wait 21` + `save` + `wait 19` —— 状态
正好落在盒子落地的前一帧（`save` 不花帧，后面每个 savestate 原地不动，§5.4 的
逐场对比可证）。

### 4.2 改后的读数

`python3 scripts/visual_oracle.py --scenes bedroom,intro_oak,intro_pikachu,`
`intro_gender,intro_typing --output <空目录>` → **exit 0**：

| 场景 | px | 说明 |
|---|---|---|
| `bedroom` | 0 | 校准 |
| `intro_oak` | 0 | 演讲停住那一页（M596-M599）——**没被顺手弄坏** |
| `intro_pikachu` | 0 | 打字机自己的页（M604-M605）|
| `intro_gender` | 6（bbox 145,75–151,85）| 与 M899 报告里的**同一个数**（性别窗的既有残差）|
| `intro_typing` | **0（60 帧每帧 0）** | 新场景 |

### 4.3 判别性验证

`docs/regression-m900/probes/intro_typing_probe.py`（只跑端口那一侧、复用 oracle
抓好的真机帧）：

| 条件 | 读数 |
|---|---|
| 改后 | **0 帧红**（`intro_typing_probe.log`）|
| 只把 `fresh_print_reveal()` 改回 0（第一个字回到"再等 `per` 帧"）| **54 帧红**，f00–f51 每帧 14–40 px（单字格）+ f55–f58 各 40 px（`intro_typing_probe_fresh_print_pre_fix.log`）|
| 只把 `\n` 那一拍改回不收费（`* 0`）| **6 帧红**：f52–f54 各 40 px（端口早 3 帧出 "G"）+ f56–f58 各 20 px（"l" 同样早）—— **换行那一拍单独被门控住**（`intro_typing_probe_break_pre_fix.log`）|

## 5. 跑过的检查

| 检查 | 结果 |
|---|---|
| `cargo build -p firered-app --release` | 通过 |
| `cargo test -p firered-app --lib` | **1381 passed / 0 failed / 10 ignored**（改前 1380 + 新增 1）|
| `cargo test -p firered-data --lib` | **313 passed / 0 failed**（没动它）|
| `python3 scripts/playthrough_frlg.py --output /tmp/m900/play` | **13/13，exit 0**（§5.1）|
| `python3 scripts/visual_oracle.py --scenes bedroom,intro_oak,intro_pikachu,intro_gender,intro_typing` | **exit 0**（§4.2）|
| `python3 scripts/content_regression.py --output /tmp/m900/content` | **37/37，exit 0**（48.4s）|
| `bash scripts/battery.sh --out /tmp/m900/battery`（全量）| 见 §5.4 |
| 判别性探针（三跑）| 见 §4.3 |

### 5.1 playthrough（改完第一件事）

`python3 scripts/playthrough_frlg.py --output /tmp/m900/play` → exit 0：

```json
{"status": "pass", "reached": ["m01".."m09", "m11", "m10", "m12", "m13"],
 "milestones_total": 13, "battles": 467, "whiteouts": 6, "wall_seconds": 838.6}
```

**467 场战斗 / 6 次白屏，与 M895–M899 五跑逐字相同**（开场是所有新档的必经之路，
`m01_boot` 那 300 次 A 是按页面推进的，打印机的 4 帧改前后都不改变按 A 的语义）；
墙钟 838.6s（M899 838.4s）。日志 `playthrough.log`。

### 5.2 oracle（改动会碰到的那几场）

见 §4.2（`oracle_5scenes_report.json`：五场景 exit 0，`intro_typing` 60 帧全 0）。

### 5.3 content_regression

`python3 scripts/content_regression.py --output /tmp/m900/content` → exit 0，
**37/37 pass**（48.4s）。证据 `content_report.json` / `content_regression.log`。

### 5.4 battery（全量）与全 64 场景

`bash scripts/battery.sh --out /tmp/m900/battery` → **exit 0，21 个阶段
（20 PASS + `blocking` REPORT），总时长 33 分 19 秒**（`battery.log`）：

| 阶段 | 结果 |
|---|---|
| `app_tests` / `data_tests` / `web_check` | PASS（54s / 2s / 5s）|
| `content` | PASS 48s（37/37）|
| `oracle` | PASS **519s**：**全 64 场景、严格模式，`needs_review` 空** |
| `playthrough` | PASS 842s（13/13，§5.1 的复跑）|
| `boot` / `title` / `menu` / `field_move` / `level_up` / `dex` / `evolution` | 全 PASS（24s / 69s / 45s / 320s / 11s / 13s / 23s）|
| `coverage` / `coverage_calibrate` / `story_text` / `pokemon_data` / `trainers_data` / `field_moves_table` / `move_anim` | 全 PASS（`blocking` 是 REPORT，不当闸门）|

与 `docs/regression-m899/oracle_63scenes_report.json` 逐场比（`oracle_64scenes_
report.json`）：

* **63 个公共场景一个都没变**（`changed common: []`）—— 包括 M899 那次动过的
  `field_furniture`（0 px）与所有既有非零场景（`battle_move_anim` 182 /
  `summary_flip` 26 / `starter_yesno` 20 / `naming_screen` 19 / `intro_gender` 6 /
  `save_prompt` 2 px，数值与 M899 一字不差）；
* 新场景 `intro_typing` 的 60 帧 = 全 0（无排除带），最差帧 0；
* 这一跑也确认了新 savestate 没有挪动任何别人的帧：`intro_typing.ss1` 是在
  setup 驱动里**拆开一个 `wait`** 落下的（`save` 不花帧），后面的
  `intro_gender` / `intro_oak` / `naming_*` / `bedroom` 全在原地。

### 5.5 最终树复验

电池那一跑之后只动了 `docs/regression-m900/` 里的笔记与证据文件（游戏代码、
`visual_oracle.py` 一个字节没动）。在最终树上复跑：

| 检查 | 结果 |
|---|---|
| `cargo build -p firered-app --release` | 通过 |
| `cargo test -p firered-app --lib` | **1381 passed / 0 failed / 10 ignored** |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** |
| `python3 scripts/visual_oracle.py --scenes bedroom,intro_oak,intro_pikachu,intro_gender,intro_typing` | **exit 0** |
| `python3 docs/regression-m900/probes/intro_typing_probe.py`（只跑端口那一侧）| **exit 0：60 帧全 0**（`probes/intro_typing_probe.log`）|

## 6. 还欠的 / 不确定

1. **两条引擎走到这一页的路子仍然不对齐**（§1.1）：真机从 Pikachu 第 3 页到 Oak
   演讲第 1 页要经过 `PIKACHU_INTRO_EXIT` 的 24 帧混合、一次淡到黑、
   `tTimer = 80` 的计时器、一次 80 帧量级的淡入，端口只有一个 26 帧的 `Flip`。
   这一片**没有**动它（那是"屏与屏之间的过场链"，不是打印机那一拍），门控因此
   把窗口锚在"盒子落地那一帧"上，只比打印机自己的节拍。**这条账还在**，而且是
   开场最显眼的一处（真机这一段里驱动连按的几个 A 都被吞掉）。
2. **`\p` 继续那一拍的相位差**（**推的，不是量的**）：原作停等结束后
   `RENDER_STATE_CLEAR` 只填窗口不重装计数器（src/text.c:863-871），端口
   `sub += 1; revealed = 0` 正好也是"再等 `per` 帧"，但**窗口清屏那一两帧**两侧
   未必一致（M897 在场地框上量到"停住的画面保持到按键后第 4 帧、新字在第 5 帧"）
   —— Intro 这台没量。窗口里没有 `\p`，门控看不见它。
3. **只有 MID 那一档上了真机门控**：`intro_typing` 走新档默认（MID 4 帧/字），
   SLOW/FAST 只在单测里钉住（8 帧 + 换行 7 / 1 帧 + 换行 0）。顺带把端口写死的
   "4 帧/字"换成了 `Game::text_speed` 的读数 —— 这一半（跟着 OPTIONS 走）是照
   原作 `sOakSpeechResources->textSpeed = GetTextSpeedSetting()` 推的，只有
   MID 有真机证据。
4. **A/B 快进语义没搬**：原作 `gTextFlags.canABSpeedUpPrint = TRUE`
   （src/oak_speech.c:762）+ 按住 A 时 `delayCounter = 0`（src/text.c:639-649）
   意味着按键把这一段"加速打完"；端口是 `revealed = sub_len`（一次跳完）。这是
   M898 §6.2 挂的同一笔账，这一片没动（窗口里一次按键都没有）。
5. **命名页的提示语**（"Let's begin with your name.\nWhat is it?"）走的是同一台
   打印机、同一段代码，所以按构造跟着走；但**没有单独门控**（要到那页得把
   guide/Pikachu/Oak 演讲全按过去，且真机那一段的过场链更长）。
6. **`EvolutionScene` 的恭贺框**（`CONGRATS_FRAMES_PER_CHAR = 4`，文本里有 `\n`）
   是**另一套**自己的 `typed / 4` —— M899 §6.4 的账，仍在。
7. **"等它打完"的固定帧数**：各种驱动/场景里那些 `step(N)` / `wait N` 是按旧节拍
   调过的（改前开场每个 `\n` 之后的字都早 3 帧、第一个字晚 4 帧）。这一片碰到的
   是 §5.4 的逐场对比（全 64 场景），以及 playthrough（13/13）与
   `content_regression`（37/37）—— 都在它们覆盖到的范围内。
8. **这一片没有重扫真机**：量法沿用 M895-M899 的帧号栅格（`intro_pikachu.ss1` +
   setup 驱动自己的迭代），新 savestate 的位置由驱动自身的帧数决定（§4.1），
   并用 `save`/`load` 双向验证（探针 A3）与场景自己的 60 帧 0 px 交叉证明。
