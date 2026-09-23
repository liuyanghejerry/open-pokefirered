# M899 — 场地框的打印机：换行那一拍也要 `per - 1` 帧（`\n` 收、`\l` 不收）

日期：2026-09-23。范围：`crates/firered-data/src/font.rs`（`Page::newline_breaks_after`）、
`crates/firered-app/src/game.rs`（共用件 `line_break_frames`、`Dialogue::break_wait` 与
`tick`/`finish_turn`/`advance` 三处接线、两个新单测）、
`crates/firered-app/src/debug_proto.rs`（那条按旧节拍写的 trace 单测改成真机的节拍）、
`scripts/visual_oracle.py`（新场景 `field_typing_nl`，进 `SEQUENCE_EXACT_SCENES`）、
`scripts/battery.sh` / `docs/TEST_REGRESSION.md`（场景数 62 → 63、单测数 1378 → 1380）、
`docs/regression-m899/`。

## 0. 结论

M898 §6.3 挂的那条账：**场地框的换行那一拍没改**。这一片照 M895/M896/M897/M898 四次
成功的路子做：**先加覆盖它的门控 → 看它证明哪一拍 → 只改那一处 → 改完第一件事跑
playthrough**。

1. **门控**：新场景 `field_typing_nl`（62 → 63，逐帧严格）。自家 1F 的电视文本
   `"There's a movie on TV.\nFour boys are walking on railroad\ltracks.\p…I better go, too."`
   在**存档默认的 MID**（每字 4 帧）下，第一行 22 个字，`\n` 正落在第 22 个字
   （"."）之后。窗口 = **按键后第 88…104 帧**，一帧一张：第一行最后一个字
   （89）、换行那一拍、第二行的前三个字（`F` 96 / `o` 100 / `u` 104）。
2. **量到的是 3 帧（`per - 1`）**：改前（收费关掉）同一场景 **17 帧里 9 帧红**，
   差值 24–32 px，bbox 全在第二行的字格上（x 16..22 / 22..28 / 28..33，
   y 139..148）：端口的 `F` 在 **93**、真机在 **96**，`o` 97 / **100**，
   `u` 101 / **104** —— 每一个都早 3 帧，而 96/100/104 这三帧两侧一致（端口正好
   在真机的节拍上追平一次）。改后 **17/17 帧 0 px**。
3. **源头**：两台框走的是**同一台 `RenderText`** —— 读字符前先把 `delayCounter`
   重新装到 `textSpeed`（= `per - 1`，src/text.c:656），`CHAR_NEWLINE`
   （src/text.c:663-666）返回 `RENDER_REPEAT`，而 `RenderFont` 的 `while (TRUE)`
   拿到 2 就原地再转一圈（src/text_printer.c:145-153）—— 那一圈把计数器的第一格
   用掉。所以场地框的 `\n` 同样多花 `per - 1` 帧（MID 3 / SLOW 7 / FAST 0）。
4. **先把 `\n` 与 `\l` 分清**（M898 §6.3 说的结构障碍）：`Page` 新增
   `newline_breaks_after(printed)` —— 统计"打完 `printed` 个字之后还站在几条 `\n`
   断行上"，**`\l` 断出来的行（它的行号在 `Page::scrolls` 里）不算**，下一行为空的
   也不算（`glyphs_revealed` / `glyphs_total_frames` 同一条规则）。收费的帧数走
   **M898 的共用件**：新增 `line_break_frames(per)`，`glyphs_revealed` /
   `glyphs_total_frames` 也改成调它 —— 尺只有一把。
5. **只改了这一处**：`Dialogue` 多了 `break_wait`；`tick` 的字循环在"刚打完的字正好
   是某条 `\n` 的最后一个字"时挂上 `line_break_frames(per)` 帧，挂起的帧里一个字都
   不动。别的没碰（`\l` 的滚动/停等、`\p` 的翻页链、`{PAUSE…}`、A/B 快进语义都原样）。
6. **改完第一件事**跑 playthrough：**13/13**（467 战 / 6 白屏，838.4s，与
   M895–M898 的 467/6 一字不差，§5.1）。
7. **一条账顺带作废**：M898 §6.3 说"现有场景没有一个跨过场地框的换行" —— 现在有了
   （`field_typing_nl` 就是），而且它证明端口**确实**差这一拍。

## 1. 怎么量的

### 1.1 场景：电视那条 `\n`，窗口钉在它周围

文本（`PalletTown_PlayersHouse_1F_Text_MovieOnTVFourBoysOnRailroad`，端口
`assets/text/lines.json` 里一字不差）：

```
There's a movie on TV.\n
Four boys are walking on railroad\l
tracks.\p
…I better go, too.$
```

页一 = 三行：`"There's a movie on TV."`（22）、`"Four boys are walking on railroad"`
（33）、`"tracks."`（7），`\l` 在第二行之后（`scrolls = [1]`）。整条消息里只有
一个 `\n`。

真机的节拍（M895/M896 已经在这个框上量死的那两条：盒子在按键后第 **4** 帧上屏、
打印机的第一跑在第 **5** 帧出第一个字；M898 又把"字与字 `per` 帧"钉在计数器上）：

| 落在哪一帧 | 是什么 | 端口（改前）|
|---|---|---|
| press + 4 | 盒子的像素 | press + 4 ✓ |
| press + 5 | 第 0 个字（"T"）| press + 5 ✓ |
| press + 5 + 4k | 第 k 个字（k ≤ 21，MID）| 同 |
| press + 89 | 第 21 个字（"."），第一行最后一个 | 89 ✓ |
| **press + 96** | 第 22 个字（"F"），**跨过 `\n`** | **93 ✗（早 3 帧）** |
| press + 100 / 104 | "o" / "u" | 97 / 101 ✗ |

窗口取 **press + 88 … press + 104**（17 帧，`SCENE_NL_FIRST = 88`）：起点比
"." 早一帧，终点是第二行第三个字 —— 既带着"换行前那一格是齐的"，也带着"换行后
前三个字"。窗口里**没有**光标（打印机还在打字，没停）、也没有第二次按键。

驱动器与 `field_box` / `field_page` 同一条（同一张 1F savestate、同一段走到电视
`(6,2)` 面朝上的路、同样一次 `hold A 1`），只是多了一段 `wait`：

* 真机：`hold A 1` 走按键那一帧（0-based 的第 0 帧），`wait 87` 走第 1…87 帧，
  然后每帧一个 `shot` —— 第 i 张就是按键后第 `i + 88` 帧（`shot` 先跑一帧再截图，
  docs/regression-m896 的标定）；
* 端口：`drive(["a"], frames=1)` = 按键帧 + 它 flush 的松键帧，
  `step(SCENE_NL_FIRST - 1)` = 第 2…88 帧，然后每帧一张 `capture_frame` ——
  第一张正好也是按键后第 88 帧。

### 1.2 改前的读数（判别性证据）

把收费临时关掉（`break_wait += … * 0`）跑同一场景（`probes/nl_probe_pre_fix.log`）：

```
f00 (88): 0px   f01 (89): 0px   f02 (90): 0px   f03 (91): 0px   f04 (92): 0px
f05 (93): 32px bbox=[16,139,22,148]     ← 端口的 "F" 早早上了屏
f06 (94): 32px   f07 (95): 32px
f08 (96): 0px                            ← 真机的 "F" 到了，两侧又一致
f09 (97): 28px bbox=[22,142,28,148]     ← "o" 早
f10 (98): 28px   f11 (99): 28px
f12 (100): 0px                           ← 真机的 "o" 到了
f13 (101): 24px bbox=[28,142,33,148]     ← "u" 早
f14 (102): 24px   f15 (103): 24px
f16 (104): 0px                           ← 真机的 "u" 到了
```

9 帧红、每帧一个字的字格（24–32 px），差的正是 **3 = `per - 1`** 帧；96/100/104
三帧归零，是端口"早 3 帧"、真机"标准节拍"两条曲线每四个帧交叉一次的地方。改后同一
场景 **17/17 帧 0 px**（`probes/nl_probe.log`）。

（差 24–32 px 这个量级 0.5% 的阈值（192 px）永远看不见 —— 与 M896/M897/M898 同款，
所以这个场景进 `SEQUENCE_EXACT_SCENES`：每一帧都必须字节相同。）

### 1.3 端口那 17 帧自己长什么样

改后的端口帧（`ours_field_typing_nl_f*.png`）按内容分组：f00 ／ f01–f07 ／
f08–f11 ／ f12–f15 ／ f16 —— 即第 89 帧出 "."、第 96 帧出 "F"、第 100 帧出 "o"、
第 104 帧出 "u"，**每一个字都落在真机的节拍上**，中间的三帧一个字都不动
（换行那一拍）。改前那组是 f00 ／ f01–f04 ／ f05–f08 ／ f09–f12 ／ f13–f16
（89 / 93 / 97 / 101），早 3 帧 —— 与 §1.2 的差值逐帧对得上。

## 2. 原作那条链（逐行）

```
RENDER_STATE_HANDLE_CHAR（src/text.c:638-668）:
  if (delayCounter && textSpeed) { delayCounter--; … return RENDER_UPDATE; }
  …
  delayCounter = textPrinter->textSpeed;          // 重新装表（textSpeed = per - 1）
  currChar = *currentChar++;
  case CHAR_NEWLINE:  currentY += …; return RENDER_REPEAT;      // ← src/text.c:663-667
                          ↑
RenderFont（src/text_printer.c:145-153）:
  while (TRUE) { ret = fontFunction(…); if (ret != 2) return ret; }
  ⇒ 同一帧再进一次 HANDLE_CHAR：delayCounter = per - 1 ≠ 0 → 减一格 → RENDER_UPDATE
  ⇒ 换行吃掉计数器一格 = 下一个字比字距晚 `per - 1` 帧（MID 3 / SLOW 7 / FAST 0）
```

M898 在对战框上用开场问候量到过这条（真机 21297 → 21304 差 7 = `2 * per - 1`）；
这一次在场地框上用电视的第一条 `\n` 又量了一遍（89 → 96，同样 7 帧）。

端口这一片的对应：

| 原作 | 端口 |
|---|---|
| 每字 `per` 帧 | `Dialogue::tick` 的 `frame_acc`（字循环，`per` 帧一个字）|
| `CHAR_NEWLINE` 花掉一格计数器 | `Dialogue::break_wait` += `line_break_frames(per)` |
| 字符串里的 `\n` | `Page::newline_breaks_after(revealed)`（只看 `\n`，不看 `\l`）|
| `CHAR_PROMPT_SCROLL`（`\l`）| 原来的停等 + `RENDER_STATE_SCROLL` 那条链，**一个字没动** |
| `CHAR_PROMPT_CLEAR`（`\p`）| `turn_pending` / `finish_turn`（M897），**一个字没动** |
| `GetTextSpeedSetting()` | `text_speed_per_char`（M898 的共用件）|

## 3. 改了什么

`crates/firered-data/src/font.rs`：

* `Page::newline_breaks_after(printed) -> u32`：打完 `printed` 个字之后还站在几条
  `\n` 断行上。**两种边界在这里分家**：行 i（i > 0）的断行要收这一拍，除非
  （a）它是由 `\l` 断出来的 —— 那行的行号（`i - 1`）在 `Page::scrolls` 里，走的是
  "停下等按键 + 滚动窗口"那条路（src/text.c:872-899、M897）；或（b）这一行是空的
  —— 端口的占位/空行（`glyphs_revealed` / `glyphs_total_frames` 同一条规则）。

`crates/firered-app/src/game.rs`：

* 新增共用件 `line_break_frames(per)`（= `per - 1`，`per` 先夹到 ≥ 1）；
  `glyphs_revealed` / `glyphs_total_frames` 里的 `per.saturating_sub(1)` 都改成调它
  —— 对战框与场地框现在literally同一把尺；
* `Dialogue` 新增 `break_wait: u32`：`tick` 的字循环里，刚打出的字若正好是某条
  `\n` 的最后一个字，就挂上 `newline_breaks_after(revealed) * line_break_frames(per)`
  帧；挂起期间 `tick` 只减计数、不落字（`RENDER_REPEAT` 那个回声帧）；
* 三处复位：`Dialogue::new`（0）、`finish_turn`（翻页之后新页从头算）、
  `advance` 的"一次打完本段"分支（按键把计数器清零，remainder 跟着作废 —— 这一条
  是**照 src/text.c:639-649 推的**，没有单独量过，见 §6.5）。

`crates/firered-app/src/debug_proto.rs`：

* `typewriter_cadence_matches_decomp` 那条 trace 单测：它的框正是 SignLady 的
  `PalletTown_Text_HmmIsThatRight`（"Hmm…\nIs that right…"，第一行**四个字**），
  原来断言"前五个字每 4 帧一个"——那是**旧行为**。改成真机的节拍：前四个字照
  4 帧，然后换行那 3 帧（第 22…23 帧连着 6 帧都是 4 个字），第五个字（第二行第一个）
  落在 `2 * per - 1` 之后，之后恢复 4 帧。

`crates/firered-app/src/game.rs`（单测，§5）：

* `a_field_line_break_costs_per_minus_one_frames`：`"AB\nCD"` 在 MID/SLOW/FAST 三档
  逐帧钉住四个拐点（换行之后那个字与前一行的最后一个差 `2 * per - 1`）；
* `a_l_scroll_boundary_costs_nothing`：同一条页里把两种断行并排量 —— `\n` 之后是
  `2 * per - 1`，`\l` 之后（按键 + 滚动跑完那一帧起算）仍然只是 `per`。

`scripts/visual_oracle.py`：新场景 `field_typing_nl`（§4）。**驱动器一个字没改**
（`scripts/frlg.py` / `playthrough_frlg.py` / `content_regression.py`）。

## 4. 门控：新场景 `field_typing_nl`

* 场景数 **62 → 63**：`SCENES` + `SEQUENCE_SCENES` +
  `SCENE_SEQ_FRAMES["field_typing_nl"] = SCENE_NL_FRAMES (= 17)` +
  `SEQUENCE_EXACT_SCENES`；`SCENE_NL_FIRST = 88`；`battery.sh`、
  `docs/TEST_REGRESSION.md` 同步；场景自己一条服务/存档（与 `field_box` /
  `field_page` 同款：自供、自开自关，不进 `own_run`）。
* 窗口：§1.1 的 17 帧，两侧同一帧号栅格（按键帧 = 0-based 第 0 帧），
  **逐帧严格**（`SEQUENCE_EXACT_SCENES`）：改前那 9 帧只有 24–32 px，0.5% 的阈值
  （192 px）永远看不见。
* **没有**排除带（`SCENE_EXCLUDE` 里没有它）：窗口里没有光标、没有 NPC、
  电视房那张图在这些帧上是静止的（同一张图 `field_page` 已经门控过按键后 321–332
  帧的 0 px）。
* **判别性**：把收费临时关掉 → 9 帧红（§1.2 的读数，`probes/nl_probe_pre_fix.log`）；
  改回来 → 17/17 帧 0 px、exit 0（§5.2）。证据都在 `probes/` 里：
  `nl_probe.py`（只跑端口那一侧、复用 oracle 抓好的真机帧）、两份读数日志。

## 5. 跑过的检查

| 检查 | 结果 |
|---|---|
| `cargo build -p firered-app --release` | 通过 |
| `cargo test -p firered-app --lib` | **1380 passed / 0 failed / 10 ignored**（改前 1378 + 新增 2）|
| `cargo test -p firered-data --lib` | **313 passed / 0 failed**（没动它的单测）|
| `python3 scripts/playthrough_frlg.py --output /tmp/m899/play` | **13/13，exit 0**（§5.1）|
| `python3 scripts/visual_oracle.py --scenes bedroom,field_typing,field_page,field_dialogue,field_furniture,field_typing_nl` | **exit 0，六场景全 0 px**（§5.2）|
| `python3 scripts/content_regression.py --output /tmp/m899/content` | **37/37，exit 0**（§5.3）|
| `bash scripts/battery.sh --out /tmp/m899/battery`（全量）| **exit 0，21 阶段（20 PASS + `blocking` REPORT），32 分 27 秒**（§5.4）|
| 全 63 场景 oracle（改好 `field_furniture` 的场景参数之后复跑）| **exit 0，485s，`needs_review` 空**（§5.5）|
| 最终树复验（build / 单测 / 6 场景 oracle / 探针）| 见 §5.6 |

### 5.1 playthrough（改完第一件事）

`python3 scripts/playthrough_frlg.py --output /tmp/m899/play` → exit 0：

```json
{"status": "pass", "reached": ["m01".."m09", "m11", "m10", "m12", "m13"],
 "milestones_total": 13, "battles": 467, "whiteouts": 6, "wall_seconds": 838.4}
```

**467 场战斗 / 6 次白屏，与 M895 / M896 / M897 / M898 四跑逐字相同**（端口语义的
改动没有被驱动器吃出新花样）；墙钟 838.4s（M898 826.6s）。m11 一次过。日志
`playthrough.log`。

### 5.2 oracle（改动会碰到的那几场）

`--scenes bedroom,field_typing,field_page,field_dialogue,field_furniture,`
`field_typing_nl` → **exit 0**：

| 场景 | px | 为什么挑它 |
|---|---|---|
| `bedroom` | 0 | 校准 |
| `field_typing` | 0 | 同一台打印机的"头两个字"节拍（M895）|
| `field_page` | 0（排除带 53,138–63,145）| 同一页的 `\l` 停等与 `\p` 翻页（M897）——**`\l` 没被顺手收费** |
| `field_dialogue` | 0 | 那页停下来的样子（M593）|
| `field_furniture` | 0 | 另一条带 `\n` 的场地文本（"It smells delicious!\nSomebody's been cooking here."）—— §5.4 那一处场景参数就是它 |
| `field_typing_nl` | **0（17 帧每帧 0）** | 新场景，§4 |

（`field_page` 报告里的 bbox 是它 `SCENE_EXCLUDE` 掉的那格光标，两个数分开报 ——
与 M897 的读数一致。证据 `oracle_6scenes_report.json` / `oracle_6scenes.log`；
`field_furniture` 那一格是 §5.4 改好场景参数之后的读数，改之前它是 9 px。）

### 5.3 content_regression

`python3 scripts/content_regression.py --output /tmp/m899/content` → exit 0，
**37/37 pass**（45s）。证据 `content_report.json` / `content_regression.log`。

### 5.4 battery（全量）

`bash scripts/battery.sh --out /tmp/m899/battery` → **exit 0，21 个阶段
（20 PASS + `blocking` REPORT），总时长 32 分 27 秒**（`battery.log`）：

| 阶段 | 结果 |
|---|---|
| `app_tests` / `data_tests` / `web_check` | PASS（49s / 2s / 8s）|
| `content` | PASS 48s（37/37）|
| `oracle` | PASS 489s：**全 63 场景、严格模式，`needs_review` 空** |
| `playthrough` | PASS 837s（13/13）|
| `boot` / `title` / `menu` / `field_move` / `level_up` / `dex` / `evolution` | 全 PASS（24s / 69s / 47s / 319s / 10s / 13s / 23s）|
| `coverage` / `coverage_calibrate` / `story_text` / `pokemon_data` / `trainers_data` / `field_moves_table` / `move_anim` | 全 PASS（`blocking` 是 REPORT，不当闸门）|

**这一跑里唯一动过的一个数**：与 `docs/regression-m898/oracle_62scenes_report.json`
逐场比，62 个公共场景里 **61 个一字不差**，只有一个变了 ——
`field_furniture` 从 0 px 变成 **9 px**（bbox `[175,145,178,148]`，就是
"…cooking here**.**" 那个句号的一格）。判定与处置：

* **不是端口语义错**：同一个框、同一台打印机，真机那一侧自己的 shot 落在按键后第
  **224** 帧（`hold A 4` + `wait 20` + `wait 200` + `shot`），它拍到的是打完的样子；
* **是场景自己的余量**：那段端口驱动是 `press("a")` 之后 `step(200)`。文本 49 个字
  （`\n` 在第 20 个字之后），端口的最后一字落在按键后第 **200** 帧
  （`5 + 4 * 48 + 3`，那个 `+ 3` 就是 M899 新收的换行那一拍），而捕获落在
  **199** 帧 —— 差一帧。改前（不收费）最后一字在第 197 帧，199 帧的捕获还有两帧
  余量，所以 M595 以来一直是 0 px；
* **处置**：把端口那一侧的等待改成真机 shot 的那个帧号（`step(225)` = 第 224 帧），
  理由写在 `visual_oracle.py` 那段注释里。**游戏代码一个字节没改**，端口这时候的
  节拍已经被 `field_typing_nl` 证明是对的。

### 5.5 oracle（全 63 场景，改好场景参数之后复跑）

`bash scripts/battery.sh --only oracle --out /tmp/m899/oracle63` → **exit 0，485s**，
`needs_review` 空、校准 3/3。与 `docs/regression-m898/oracle_62scenes_report.json`
逐场比：

* **62 个公共场景这次一个都没变**（`changed common: []`）—— `field_furniture` 回 **0 px**；
* 6 个既有非零场景（`battle_move_anim` 182 / `summary_flip` 26 / `starter_yesno` 20 /
  `naming_screen` 19 / `intro_gender` 6 / `save_prompt` 2 px）**数值与 M898 一字不差**；
* 新场景 `field_typing_nl` 的 17 帧 = 全 0（无排除带）。

证据 `oracle_63scenes_report.json` / `oracle_63scenes.log`。

### 5.6 最终树复验

电池那一跑之后只动了三类东西、且都不改游戏行为：`docs/regression-m899/` 的笔记、
`visual_oracle.py` 里 `field_furniture` 那一段等待（§5.4）、以及 `game.rs` /
`font.rs` 注释里的三处行号出处（`src/text.c:663-666` 等）。在最终树上复跑：

| 检查 | 结果 |
|---|---|
| `cargo build -p firered-app --release` | 通过 |
| `cargo test -p firered-app --lib` | **1380 passed / 0 failed / 10 ignored** |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** |
| `python3 scripts/visual_oracle.py --scenes bedroom,field_typing,field_page,field_dialogue,field_furniture,field_typing_nl` | **exit 0：六场景全 0 px** |
| `python3 docs/regression-m899/probes/nl_probe.py --work /tmp/m899/oracle63/oracle` | **17/17 帧 0 px**（`probes/nl_probe.log`）|
| `python3 docs/regression-m899/probes/nl_probe.py`（收费临时关掉）| **9 帧红，24–32 px**（`probes/nl_probe_pre_fix.log`）|

（`crates/` 里的**行为**代码在电池那一跑之后一个字节没动。）

## 6. 还欠的 / 不确定

1. **Intro 那台 typewriter 没碰**：Oak 演讲 / 男女问题 / 命名那些页走的是
   `IntroScene` 自己的一套 `revealed`（不是 `Dialogue`），原作里它们也是同一台
   `RenderText` —— 那些文本里也有 `\n`（"Now tell me. Are you a boy?\nOr are you a
   girl?" 之类），所以**大概率有同一条账**。现有场景（`intro_oak` / `intro_gender` /
   `intro_pikachu` / `starter_yesno`）抓的都是**打完之后**停在那一页的样子，看不见
  节拍。没量也没改。
2. **`\l` 停等的相位差还在**（**推的，不是量的**）：端口在"这一行最后一个字"的下一
   个 tick 就进停等（`scroll_wait`），真机还要再多花一个字的时间把 `\l` 读掉
   （src/text.c:869-871：计数器先被 `CHAR_PROMPT_SCROLL` 重新装表，然后
   `RENDER_STATE_SCROLL_START` 才起停等）—— MID 下大约 **4 帧**的相位差。门控看不见
   它：`field_dialogue` 抓整个光标周期（相位被 dock 掉）、`field_page` 把光标那格
   `SCENE_EXCLUDE` 掉了。这一片按"只改证出来的那一处"没动它。
3. **只有 MID 那一档上了真机门控**：`field_typing_nl` 走存档默认（MID 4 帧/字）。
   SLOW / FAST 只在单测里钉了（8/4/1 与换行的 7/0）—— 与 M895 §6.3 / M898 §6.5
   同款取舍。
4. **钓鱼框 / 白屏文案 / 恭贺框**：前两个用的是同一个 `Dialogue`，所以自动跟着走
   （它们的文本都是单行，本来也收不到这一拍）；`EvolutionScene` 的恭贺框
   （`CONGRATS_FRAMES_PER_CHAR = 4`，`"Congratulations! You beat our\nfive contest
   TRAINERS!…"`）是**另一套**自己的 `typed / 4`，文本里有 `\n`，没量也没改 ——
   与 §6.1 同款。
5. **`advance()` 里那次 `break_wait = 0`**（§3）：按键把打印机计数器清零
   （src/text.c:639-649），所以断行剩下的帧跟着作废 —— 这是**照原作推的**，
   门控窗口里一次按键都没有，证明不了它。单测钉住的是"按键 = 本段一次打完"这条
   端口现状（M898 §6.2 的同一笔账：`canABSpeedUpPrint` 的完整语义没搬）。
6. **`double_battle` 的消息路径没碰**（M898 §6.6 的账）。
7. **"等它打完"的固定帧数可能有别的贴边处**：各种驱动/场景里那些
   `step(N)` / `wait N` 是按**改前的节拍**调过的（改前的场地框每个 `\n` 后的字都早
   3 帧，所以留的余量普遍只有几帧）。这一片碰到的是 `field_furniture`（§5.4，改的
   是场景参数不是游戏代码）；全 63 场景逐场对比没有第二处，`content_regression`
   （37/37）与 playthrough（13/13）也是绿的 —— 但那是**它们覆盖到的**范围，
   别处（旧的、没进门的脚本）不保证。
8. **那一拍的量法**（真机帧号）：这一片没有像 M898 那样自己重扫一遍真机（M898 是
   因为对战框的栅格要重新对齐）。这里直接复用 `field_box` / `field_page` 已经在用的
   那条驱动器与帧号栅格（`house_1f.ss1` + 走到 `(6,2)`），把窗口往后挪 88 帧 ——
   量出来的就是"真机第 96 帧有 F、改前的端口第 93 帧就有"（§1.2 的两次读数），
   与 M895/M896 在那条栅格上量的第 4/5 帧是同一个坐标系。
