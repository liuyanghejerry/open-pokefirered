# M905 — 场地文本框的 `\l` 链：停下等按键 → 清下箭头 → 逐帧滚动 → 滚动后接着打印

日期：2026-09-24。范围：`crates/firered-app/src/game.rs`（`Dialogue` 的滚动那条链、
三个单测、一条新单测、`dscroll` 的两个调试读数）、`scripts/visual_oracle.py`
（新场景 `field_scroll` + 68 场景）、`scripts/battery.sh` / `docs/TEST_REGRESSION.md`
（67 → 68 场景、单测数）、`docs/regression-m905/`。

## 0. 结论

M897 §1.4 量到、但按「只改门控证明的那些」**留着没改**的那一条，M899 §6.1 又记过一次。
这一片照 M895–M904 那串的路子做：**先立门控 → 看它证明哪一拍 → 只改那一处 → 改完
第一件事跑 playthrough**。

1. **门控**：新场景 **`field_scroll`**（67 → 68，逐帧严格、0 px 门槛）。夹具是自家
   1F 那台电视的文本（`field_box` / `field_page` / `field_typing_nl` 同一张
   savestate、同一段走位），驱动 = 盒子一次 A（第 0 帧）+ **第 240 帧**的 `\l` 按键
   （`field_page` 那次 `\l` 的同一条栅格），窗口 = **按键后第 1…18 帧**，两侧同一
   帧号。
2. **改前读数**（判别性证据 `oracle_pre_fix.log`、`probes/frames_pre_fix.txt`）：
   18 帧里 **14 帧红** —— `f0..f7`（按键+1…+8：清箭头早 1 帧 + 每一格滚动早 1 帧，
   1291→589 px）、`f10..f12`（按键+11…+13：滚动后的首字 't' 早 3 帧，各 26 px）、
   `f14..f16`（按键+15…+17：再下一个字 'r' 同样早 3 帧，各 19 px）；`f8/f9`
   （按键+9/+10）与 `f13`（+14）、`f17`（+18）两侧一致 —— 那正是两条曲线每几帧交叉
   一次的地方。M897 §1.4 的「清箭头早 1、滚动早 1、首字早 3」逐条复现 ✓。
3. **量准的那条链**（真机逐帧，§1、§2）：按键那一帧画面**一点不动**（下箭头还在），
   擦除在**按键 + 1**、窗口的第 1 格在**按键 + 2**、8 格走完 15 px 在**按键 + 9**
   （最后一格 1 px），然后**四帧不变**，滚动后的首字在**按键 + 14**。端口原来是
   按键帧就清、按键 + 1 就滚、滚动一完就接着打印（首字在 +11）。
4. **只改一处**（`Dialogue`，§3）：新增 `scroll_start`（按键那一帧：装距离、清箭头
   只写缓冲，画面不动）与 `scroll_settle`（滚完还欠的两帧：`scrollDistance == 0`
   那一次重入 + 端口的绘制是立即的而真机的 copy 晚一帧）；`tick_scroll` 走这三段，
   `tick` 把尾巴那两帧吃掉，`advance` 的 `\l` 分支只挂起。
5. **门控改后**：`field_scroll` **18/18 帧 0 px**（`probes/field_scroll_probe.py`）。
6. **快照速度表**：`sWindowVerticalScrollSpeeds[] = {[SLOW]=1, [MID]=2, [FAST]=4}`
   （src/text.c:36-40）—— 端口 `text_speed` 0/1/2 的映射本来就是对的，这一片没动它。
7. **改完第一件事**跑 playthrough：**13/13（467 战 / 6 白屏）**，§5.1。
8. **`\n`（M899）与 `\p`（M897）都没动**，对战框（`battle.rs` 的 `B_WIN_MSG`）没动。

## 1. 怎么量的

### 1.1 两侧同一栅格

| | ROM（mGBA，`hold A 1` + `wait` + `shot`） | 端口（debug server） |
|---|---|---|
| 按键帧 | `hold A 1` 走**按键那一帧**（0-based） | `drive(["a"], frames=1)` = 按键帧 + 它 flush 的松键帧（debug_srv.rs:197-206） |
| 之后的帧 | `wait n` 走 n 帧，然后每帧一张 `shot`（`shot` 先跑一帧再截图）| `step(1)` + 每帧一张 `capture_frame` |
| 采样口径 | `shot i` = **按键后第 i+1 帧**的画面（M896 §1 的标定）| 第 i 张 = 驱动之后第 i 帧的状态 |

驱动：走位到自家 1F 电视那格（`house_1f.ss1` 的同一段）→ `hold A 1`（盒子，第 0 帧）
→ `wait 239` → `hold A 1`（`\l`，第 **240** 帧）→ 逐帧抓 18 帧。与 `field_page` 的
前两次按键逐帧同一格（那一次的第三次按键在 320，本场景没有）。

### 1.2 两边各自停在哪一帧（余量）

探针：真机 = `probes/rom_scroll_scan.py`（盒子 A 之后**不按第二个 A**，200…245 逐帧；
`probes/rom_park_scan.txt`）；端口 = `probes/port_scroll.py --mode park`（同一段，
逐帧读 `dscroll`）。

| | 最后一个字的像素 | 打印机停在 `\l` | 光标第一次出现 |
|---|---|---|---|
| 真机 | **224**（36 px，(194,139)-(200,148)）| 225（`\l` 被吃掉那一帧）| **229**（40 px，(200,138)-(210,144)）|
| 端口 | **224**（`wait` 从 225 起非空）| 225 | —— |

224/225 之后真机只剩等待光标自己的钟：**229、238** 两个姿势（隔 9 帧 = `CURSOR_DELAY`
8 + 1）；端口的相位是它自己那台 8 帧钟。**按键在 240，两侧各有 15 帧余量** ✓
（M897 §1.1 记的 220 / 229 是 M899 把端口的 `\n` 那一拍补上之前的读数：端口 +3、
真机那 229 是光标第一次出现而不是最后一个字）。

### 1.3 真机自己的逐帧台阶（`probes/frames_pre_fix.txt` 的「自差」列）

| 帧 | 自差 | bbox | 是什么 |
|---|---|---|---|
| 240（按键）| 0 px | — | **按键那一帧：屏幕上什么都不动**（下箭头还在，§2）|
| 241 | （窗口外）| — | 下箭头被擦掉（`TextPrinterClearDownArrow` 的 copy 在这一帧上屏）|
| 242 | 1291 px | (16,120)-(200,150) | 窗口第 1 格：2 px |
| 243…248 | 1287 / 1244 / 1166 / 1039 / 971 / 859 px | 逐帧收窄 | 每帧 2 px（4 → 12） |
| 249 | 589 px | (16,124)-(200,136) | 最后一格：**1 px**（`scrollDistance` = 1 < speed 2），窗口到 15 px |
| 250…253 | 0 px | — | **四帧不动**（状态机 `scrollDistance == 0` 那一帧 + 打印机计数 `textSpeed` = 3 帧）|
| **254** | **26 px** | (16,140)-(21,148) | **滚动后的首字 't'**（= 按键 + 14）|
| 255…257 | 0 px | — | 复位（`per` = 4） |
| **258** | **19 px** | (21,142)-(26,148) | 下一个字 'r'（= 按键 + 18，常规节拍）|

窗口里**没有**第二次按键、也没有下箭头（它在 241 就被擦掉了）。

**擦除那一帧单独量过**（`probes/erase_frame_reading.txt`）：真机「停住那一帧」
（241 之前那一帧 = 240，**不按键**的那一跑）与「按键后第 1 帧」（241）**只差
40 px，bbox = (200,139)-(210,145) = 等待光标自己那一格** —— 也就是按键后第 1 帧
真机上只有「擦除」这一件事，窗口一格都没动 ✓（同一帧两侧的像素也一样：0 px）。

### 1.4 跨侧逐帧比（改前 / 改后）

见 §0.2 与 `probes/frames_pre_fix.txt` / `probes/frames_post_fix.txt`（改后 18 帧
全 0，`probes/field_scroll_probe.py` 的读数）。

## 2. 原作那条链（逐行）

```
`\l`（CHAR_PROMPT_SCROLL，src/text.c:800-802）：
    state = RENDER_STATE_SCROLL_START + TextPrinterInitDownArrowCounters（重置姿势钟、不画）
每帧：RENDER_STATE_SCROLL_START（:872-879）
    TextPrinterDrawDownArrow（:474-518：姿势钟到 0 就重画 + CopyWindowToVram）
    JOY_NEW(A|B) 那一帧：TextPrinterClearDownArrow（:520-531，往窗口**缓冲**里填底色
        + CopyWindowToVram(…, 0x2)）+ scrollDistance = maxLetterHeight + lineSpacing
        （FONT_NORMAL = 15）+ currentX = x + state = RENDER_STATE_SCROLL
        —— 这一帧的 copy 落在**下一帧**的屏幕上：按键帧画面不动、擦除在按键 + 1
每帧：RENDER_STATE_SCROLL（:881-899）
    scrollDistance != 0 时：scrollDistance < speed（sWindowVerticalScrollSpeeds
        = {1, 2, 4}，src/text.c:36-40）就把剩下的那点滚完（MID 最后一格 1 px），
        否则滚 speed；两种都 CopyWindowToVram(COPYWIN_GFX) —— 每帧一格、每帧一次 copy
        （所以第 1 格在按键 + 2，第 8 格 = 15 px 在按键 + 9）
    scrollDistance == 0 时：只把 state 挪回 RENDER_STATE_HANDLE_CHAR（**不 copy**）
之后：RENDER_STATE_HANDLE_CHAR（:642-651）
    delayCounter（= textSpeed = sTextSpeedFrameDelays - 1，MID 3）逐帧减，
    减到 0 的那一帧打印 + RENDER_PRINT（那次 copy 是滚动后的首字上屏）
    —— 3 帧计数 + 打印帧 + 1 帧 copy = 按键 + 14（MID）
```

端口对应（`Dialogue`，帧号 = 真机的**屏幕**帧，端口画得即时、真机的 copy 晚一帧）：

| 原作 | 端口（改后）|
|---|---|
| 按键帧：装距离 + 清箭头只写缓冲 | `advance()` 的 `\l` 分支 → `scroll_start = true`（画面不动、下箭头还在）|
| 下一帧：擦除上屏，`RENDER_STATE_SCROLL` 只装状态 | `tick_scroll` 的第一支：`scroll_start` 清掉、`scroll_running = true`，**不走距离** |
| `ceil(15 / speed)` 格，每帧一次 copy | `tick_scroll` 每帧 `scroll_px += speed` 直到 ≥ 15 就落定（`scroll_px = 0`、`scrolls_done += 1`）—— MID 2,4…14 + 落定那一帧，正好 8 帧 |
| `scrollDistance == 0` 那一次重入（不 copy）| `scroll_settle = 2` 的第一帧 |
| 端口的绘制即时、真机的 copy 晚一帧 | `scroll_settle` 的第二帧 |
| 计数 `textSpeed` 帧 + 打印帧 | `tick()` 的计数（`frame_acc` 到 `per`）|
| 打印的 copy 上屏 | **同一帧**（端口的「打印机帧」= 真机的「屏幕帧」，M895/M896）|

## 3. 改了什么（就一处）

`crates/firered-app/src/game.rs`：

* `Dialogue` 新增两个字段（game.rs:11304-11341）：
  * **`scroll_start`** —— 按键那一帧的相位（`RENDER_STATE_SCROLL_START` 只装距离、
    清箭头只写缓冲）；
  * **`scroll_settle`** —— 滚完还欠的两帧（`scrollDistance == 0` 的重入 + 端口绘制
    即时对真机 copy 晚一帧）。
* `tick_scroll`（game.rs:11604-11645）：三段 —— 起手帧不走距离、走的时候每帧
  `speed` 直到 ≥ `FIELD_LINE_PX`、落定那一帧挂上 `scroll_settle = 2`。
* `tick`（game.rs:11730-11743）：在滚动那一支的早返回之后，把 `scroll_settle` 的
  两帧吃掉（这两帧一个字都不动）。
* `advance`（game.rs:11812-11822）：`\l` 那个分支从「当场上滚」改成「挂起起手帧」。
* `finish_turn`（game.rs:11686-11688）与 `new`（game.rs:11416-11417）：两个新字段
  复位。
* `debug_state` 的 `dscroll`（game.rs:13719-13720）多两个读数 `start` / `settle`
  （探针/驱动认相位用），其余键不变。

**没有**碰：`\n` 的 `per - 1` 那一拍（M899）、`\p` 的翻页链（M897）、
`{PAUSE…}` / `{PAUSE_UNTIL_PRESS}` / A-B 快进语义、打字那台钟（M895/M896）、
钓鱼竿那条 `Dialogue`、对战框 `battle.rs`、驱动器（`frlg.py` /
`playthrough_frlg.py` / `content_regression.py`）、`text_speed` → 速度的映射
（本来就是 `{1, 2, 4}`）。

单测：

* 新增 `game::tests::the_l_scrolls_frames_land_where_the_roms_do`：按 `update` 的
  帧序（先 `tick_scroll` 再 `tick`）走三个速度，钉「落定帧」与「滚动后首字」的
  绝对帧号（按键 + 1 + `ceil(15/speed)`，与首字 = 按键 + 2 + `ceil(15/speed)` + `per`）
  —— MID 9 / **14**、SLOW 16 / **25**、FAST 5 / **7**。
* `game::tests::the_l_scroll_waits_for_a_press_then_moves_one_line`：改成逐帧钉
  新链（按键帧不动 + 箭头还在 → 擦除帧不走距离 → 7 格 2 px → 第 8 格落定）。
* `game::tests::the_running_scroll_never_paints_over_the_frame`：多走一格（先擦除帧）。
* `game::tests::a_l_scroll_boundary_costs_nothing`（M899 那条：`\l` 之后不收
  `per - 1`）：改成从落定那一帧数起「尾巴两帧 + `per` 帧」，并保留
  「`\l` 之后比 `\n` 之后短」的对照。

## 4. 门控：新场景 `field_scroll`

* 场景数 **67 → 68**，进 `SEQUENCE_SCENES` / `SCENE_SEQ_FRAMES`
  （`SCENE_SCROLL_FRAMES = 18`）/ `SEQUENCE_EXACT_SCENES`（每一帧都要 0 px）。
* 驱动两侧同一栅格（§1.1），窗口 = 按键后第 1…18 帧。
* **没有** `SCENE_EXCLUDE`：窗口里下箭头已经被擦掉（两侧同一格底色），不需要 dock
  那一格（不像 `field_page` 要留停住的光标）。
* **判别性（不是顺手过）**：改前这一场 **14/18 帧红**（§0.2）；
  `probes/revert_probes.py` 的四组单点回退见 §6。

## 5. 跑过的检查

| 检查 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1386 passed / 0 failed / 10 ignored**（基线 1385 + 新增 1）|
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** |
| `python3 scripts/playthrough_frlg.py --output /tmp/m905/play` | **13/13、467 战 / 6 白屏**（§5.1）|
| `python3 scripts/visual_oracle.py --scenes bedroom,field_scroll,field_typing_nl,field_box,field_page,field_dialogue,field_typing,intro_guide_turn` | 见 §5.2 |
| `python3 scripts/main_menu_compare.py` | 见 §5.2 |
| `python3 scripts/content_regression.py` | 见 §5.2 |
| `bash scripts/battery.sh --out …`（全量 21 阶段） | 见 §5.3 |
| 判别性探针（四组） | 见 §6 |

（下面几节的读数在收尾时补。）

### 5.1 playthrough

`python3 scripts/playthrough_frlg.py --output /tmp/m905/play` → **exit 0**（证据
`playthrough.log`）：

```json
{"status": "pass", "reached": ["m01"…"m09", "m11", "m10", "m12", "m13"],
 "milestones_total": 13, "battles": 467, "whiteouts": 6, "wall_seconds": 839.8}
```

**13/13、467 场战斗 / 6 次白屏，与 M895–M904 逐字相同** —— 驱动器没被这条链带歪。

### 5.2 oracle 八场 / menu / content

`python3 scripts/visual_oracle.py --scenes
bedroom,field_scroll,field_typing_nl,field_box,field_page,field_dialogue,field_typing,intro_guide_turn
--output /tmp/m905/oracle8` → **exit 0**（证据 `oracle_8scenes.log` /
`oracle_8scenes_report.json`，95.6 s，校准 3/3、`needs_review` 空）：

| 场景 | px | 说明 |
|---|---|---|
| `bedroom` | 0 | 校准 |
| `field_scroll` | **0（18 帧每帧 0）** | 新场景，§4 |
| `field_typing_nl` | 0（17 帧每帧 0）| M899 那场没被带歪 |
| `field_box` | 0（10 帧每帧 0）| M896 那场没被带歪 |
| `field_page` | 0（12 帧每帧 0）| M897 那场没被带歪（它自己那次 `\l` 按键在本片之前 80 帧，光标那一格仍 dock）|
| `field_dialogue` | 0 | 停住相位 |
| `field_typing` | 0 | M895 那拍 |
| `intro_guide_turn` | 0（46 帧每帧 0）| M903/M904 那场 |

`python3 scripts/main_menu_compare.py --output /tmp/m905/menu` → **verdict: pass**
（`handover` 的 `worst_frame_diff` = 0，`rom_x` 1891 / `ours_x` 1889）—— 证据
`menu.log` / `menu_report.json`。

`python3 scripts/content_regression.py --output /tmp/m905/content` → **exit 0，37/37
pass**（48.4 s）—— 证据 `content_regression.log` / `content_report.json`。

### 5.3 电池（全量 21 阶段）

`bash scripts/battery.sh --out /tmp/m905/battery` → **exit 0，21/21 阶段 PASS，总时长
35 分 33 秒**（证据 `battery.log`；各阶段日志在 `/tmp/m905/battery/`，要点已归档）：

| 阶段 | 结果 |
|---|---|
| `app_tests` / `data_tests` / `web_check` | PASS（52s / 2s / 2s）|
| `content` | PASS 64s（37/37）|
| `oracle` | **PASS 647s：全 68 场景、严格模式，`needs_review` 空** |
| `playthrough` | PASS 837s（13/13、**467 战 / 6 白屏**，`battery_playthrough.log`）|
| `boot` / `title` / `menu` / `field_move` / `level_up` / `dex` / `evolution` | 全 PASS（24s / 68s / 46s / 319s / 11s / 13s / 23s）|
| `coverage` / `coverage_calibrate` / `story_text` / `pokemon_data` / `trainers_data` / `field_moves_table` / `move_anim` / `blocking` | 全 PASS（`blocking` 是 REPORT，不当闸门）|

**逐场对照**（`probes/compare_oracle.py`，证据 `probes/oracle_68_vs_67.txt`）：把这一跑的
68 场景报告与 `docs/regression-m904/oracle_67scenes_report.json`（改动前最后一次全量）
逐场比 ——

* **67 个公共场景一个都没变**（`diff_pixels` / `diff_pixels_no_exclude` /
  `excluded_bands` 三项逐场相同）；
* 新场景 `field_scroll` 的 18 帧 = `[0,0,…,0]`；
* 新报告里非 pass 的场：**无**；`strict_ok: true`；那一跑 oracle 的
  `wall_seconds` = 646.0。

### 5.4 最终树复验

电池跑完之后又在最终树上跑了一遍八场 oracle（`--scenes
bedroom,field_scroll,field_typing_nl,field_box,field_page,field_dialogue,field_typing,intro_guide_turn`）
→ **exit 0**，八场读数与电池前那一跑**逐场相同**（证据
`oracle_8scenes_final_tree.log` / `oracle_8scenes_final_tree_report.json`）。
电池那一跑与这一棵最终树之间只差 `visual_oracle.py` 两处**注释**
（`SCENE_SCROLL_PRESS` 那一段的余量数字改成量到的 224/225、以及
`SEQUENCE_EXACT_SCENES` 上面的说明改用量到的 589–1291 / 19–26 px），没有代码差别 ——
`game.rs` 的 md5 从判别性探针第一跑到收尾一直是
**`907e23cda0560cf4d9c31ee81f579dc1`**（`game_rs_md5_baseline.txt` /
`game_rs_md5_final.txt`，探针日志里 `[restore]` 每轮都打一次）。

## 6. 判别性

`probes/revert_probes.py`（每组一处最小文本回退 → 重编 → 只跑端口的
`field_scroll` 探针 → 还原；日志 `probes/revert_probes.log`）：

| 组 | 退回的那一处 | 红帧 |
|---|---|---|
| 基线 | 不回退 | **0/18** |
| A | 起手帧也走一格（+ 落定条件照旧）| **10/18**：f0..f7（1291→589 px）与 f12（26）、f16（19）|
| B | 「按键后第 1 帧」就开始滚（`scroll_running = true` 之后立刻 `scroll_px += speed`）| **10/18**：与 A 同形 |
| C | 滚完立刻接着打印（`scroll_settle = 0`，没有尾巴那两帧）| **4/18**：f11、f12（各 26 px）、f15、f16（各 19 px）|
| D | 窗口少滚 1 px（第 8 帧就落到 15）| **3/18**：f7（589 px）、f12（26）、f16（19）|
| E | 下箭头在**按键那一帧**就被拿掉 | **0/18 —— 门控看不见它**（窗口从按键后第 1 帧起；见 §7.1）|

A/B 同形是量的结果、不是重复：**窗口从按键后第 1 帧起**，所以「按键帧自己就上滚」
与「按键帧仍不动、只是擦除帧也走一格」在门槛里是同一件事（都表现为滚动早 1 帧）。
门控看不见的那条语义（E）单列出来 —— 它证明「门控只盖它盖得到的那几帧」是量到的。

改前的整条旧链（M904 的端口）另有一份独立证据：`oracle_pre_fix.log`（那一跑是
**14/18 帧红**：f0..f7、f10..f12、f14..f16 —— 比 A/B 多 f10/f11 与 f14/f15，
因为旧链连尾巴那两帧都没有）。

## 7. 还欠的 / 不确定

1. **按键那一帧本身没进窗口**（§6 的 E 组就是这一条的实测）：端口那套普通
   `press` + `step` 驱动抓不到按键帧（`debug_step` 会补一帧松键，M897 §6.3 同一条），
   所以「按键帧画面不动、下箭头还在」这条语义只有**单测**
   （`the_l_scrolls_frames_land_where_the_roms_do` 里的 `advance` 那两行断言）钉着，
   门控只证明它的**后果**（擦除在按键后第 1 帧、第 1 格在按键后第 2 帧）。
   探针里能抓到（M897 §1.1 那条 `press` + `wait_until <永不成立> max_frames=1`），
   要进门槛得给两侧再加一条「按键帧」驱动 —— 本片没做。
2. **`{PAUSE_UNTIL_PRESS}` 的恢复没改**（M897 §6.2 的老账，与本片同族）：
   `advance()` 里 `wait_press = false` 也是按键帧当场上效，真机那边同样要等下一次
   copy。没量、没动。
3. **只有 MID 那一相进门槛**：速度表 `{SLOW 1, MID 2, FAST 4}` 与首字的
   `per + 1` 帧在单测里三个速度都钉了（落定 16/9/5、首字 25/14/7），没上真机
   —— 与 M895 §6.3、M897 §6.7 同款取舍。
4. **真机的「229 / 238」那两个光标姿势没进门槛**：窗口里箭头在按键后第 1 帧就被
   擦掉，那两帧不在窗口内；`field_page` 那场仍按原样 dock 光标那一格（本片没动
   `SCENE_EXCLUDE`）。
5. **`scroll_px` 的最后一格不做 clamp**：真机是 `scrollDistance < speed` 时把剩下的
   那点滚完（MID 最后一格 1 px），端口是「越界就落定」（`scroll_px = 0` +
   `scrolls_done += 1`）——两种画的是**同一张屏幕**（窗口落在行高上，`f8` 那一帧
   0 px 就是证据），但端口没有「部分偏移」的中间态。要在别处（`{SHIFT_DOWN}` 之类）
   复用这台机器的话得留意这条。
6. **`FIELD_LINE_PX = 15` 这个常数没动**：它来自 `maxLetterHeight + lineSpacing`
   （换算是 14 + 0 = 14 与量到的 15 不符，M550 记过的那条老账），本片按量到的 15 用。
7. **滚动期间的输入**：端口在滚动那几帧把 A/B 全吞掉（`update` 里
   `d.scroll_running` 那一处，M550 的语义），真机是 `RENDER_STATE_SCROLL` 根本不看
   pad —— 两边一样，但**没有**单独量过（`advance()` 的 `scroll_running` 早返回有单测）。

## 8. 交付物与状态

* 代码：`crates/firered-app/src/game.rs`（§3；md5
  `907e23cda0560cf4d9c31ee81f579dc1`）。
* 门控：`scripts/visual_oracle.py`（新场景 `field_scroll` + 常量 + 驱动 + 三张表；
  md5 `3e4657d1b7f2714deea0972a9b8f21bc`）、`scripts/battery.sh`（68 场景）、
  `docs/TEST_REGRESSION.md`（68 场景 + 单测数 1386）。
* `firered-data` **没动**。
* 证据（本目录）：`battery.log`、`oracle_68scenes_report.json` /
  `oracle_68scenes.log`、`battery_playthrough.log`、`oracle_8scenes_report.json` /
  `oracle_8scenes.log`、`oracle_8scenes_final_tree*.log|json`、
  `oracle_pre_fix.log`、`playthrough.log`、`content_report.json` /
  `content_regression.log`、`menu_report.json` / `menu.log`、
  `game_rs_md5_baseline.txt` / `game_rs_md5_final.txt`、`probes/`（六个脚本 +
  读数日志）。
* **没有提交**（`git status --short`：`game.rs` / `visual_oracle.py` /
  `battery.sh` / `TEST_REGRESSION.md` 四个改动 + 本目录未跟踪）。
  `crates/firered-app/save.json` 是 git-ignored、由驱动脚本重写（本片没碰它；
  收尾 md5 `d21ce16ad6c12babc6a702561f019fe3`、3485 字节）。

## 8. 主线收尾复核

这一片的验收（§5 那张表）与电池都是作者自己在最终树上跑的；主线在**冻结的同一棵
树**（`game.rs` md5 `907e23cda0560cf4d9c31ee81f579dc1`、`visual_oracle.py` md5
`3e4657d1b7f2714deea0972a9b8f21bc`）上抽了两档复跑，读数一致 —— 证据
`verify_mainline_notes.txt` / `verify_oracle_8scenes_report.json`：

| 检查（主线自跑） | 结果 |
|---|---|
| `md5` 两个文件 | 与 `game_rs_md5_final.txt` / 报告里的值逐字相同 |
| `cargo test -p firered-app --lib` / `-p firered-data --lib` | **1386 passed / 0 failed / 10 ignored** / **313 passed** |
| `visual_oracle.py`（八场：bedroom + `field_scroll`/`field_typing_nl`/`field_box`/`field_page`/`field_dialogue` + 两场 intro）| **exit 0**；`field_scroll` **18/18 帧 0 px**（worst 0、无非零帧），其余全 0 |
| `main_menu_compare.py` | **verdict: pass**，`handover` 的 `worst_frame_diff = 0` |

全量电池（21 阶段 / 35 分 33 秒 / exit 0、oracle 全 68 场景严格模式）是这一片自己
跑的（`battery.log`）；主线抽的这两档与它互为独立证据。
