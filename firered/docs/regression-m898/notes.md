# M898 — 对战消息框的打印机：换行那一拍要多花 `per - 1` 帧（顺带把 OPTION 接上）

日期：2026-09-23。范围：`crates/firered-app/src/battle.rs`（对战消息框的打印节拍、
`Battle::text_speed` / `set_text_speed` / `per_char` / `typed_cost` 与三个新单测）、
`crates/firered-app/src/game.rs`（共用件 `text_speed_per_char` / `glyphs_revealed` /
`glyphs_total_frames`，以及每帧把 OPTION 的读数同步给对战）、`scripts/visual_oracle.py`
（新场景 `battle_typing`，进 `SEQUENCE_EXACT_SCENES`：每帧必须 0 px）、
`scripts/battery.sh` / `docs/TEST_REGRESSION.md`（场景数 61 → 62）、`docs/regression-m898/`。

## 0. 结论

照 M895/M896/M897 的路子：**先加覆盖它的门控，再只改门控证明的那一处**。这一片的门控是
**对战消息框正在打字的那几十帧**（开局问候 "RIVAL AAAAAAA\nwould like to battle!"），
逐帧 0 px。

1. **量准了**（§1）：两侧同一帧号栅格（真机 `h_000` = 帧 21215，端口 `p_000` =
   进战斗那一帧，两侧的帧号差 **21128** 是量出来的 —— 盒子到达那一段逐帧全 0 px）。
   第一行 13 个字两侧一个字一个字对上（21249/21253/…/21297 ↔ p_121/125/…/169，
   每字 4 帧）；**换行之后端口早 3 帧**：真机第二行第一个字在 **21304**（= 第一行最后一
   个字的 7 帧之后 = `2 * per - 1`），端口在 21301。窗口里 70 帧有 **12 帧**带差
   （20–34 px，都在第二行前四个字的字格上）。
2. **源头（逐行）**：`RenderText` 的 `RENDER_STATE_HANDLE_CHAR` 在计数器归零那一格
   **先把 `delayCounter` 重新装到 `textSpeed`（= `per - 1`）再读字符**；`CHAR_NEWLINE`
   返回 `RENDER_REPEAT`，而 `RenderFont` 是 `while (ret == 2)` 原地再转一圈
   （src/text_printer.c:145-153）—— 那一圈把刚装上的计数器用掉一格。所以换行后的
   第一个字比字距晚 `per - 1` 帧（MID 3、SLOW 7、**FAST 0** —— `textSpeed` 为 0 时
   `delayCounter && textSpeed` 那条短路让换行在同一帧里就被跨过去）。端口原来是
   `typed_frames / 4`，换行**不收费**。
3. **只改一处**：对战消息框的打印机改成真机那把尺 —— `crate::game::glyphs_revealed`
   （每字 `per` 帧、每个非空行边界 `per - 1` 帧）与 `glyphs_total_frames`，
   `per` 由 OPTION 的 TEXT SPEED 定（`sTextSpeedFrameDelays` 8/4/1，
   `Battle::text_speed` 由 `FireRedGame::update` 每帧写入）。**场地框一行没动**
   （理由见 §6.3）。
4. **门控**：新场景 `battle_typing`（70 帧、`SEQUENCE_EXACT_SCENES` 逐帧严格）改后
   **70/70 帧 0 px**；**判别性**：改前同一场景当场红
   （`f54=34px … f68=20px`，见 §4 与 `oracle_gatecheck_pre_fix.log`）。
5. **改完第一件事**跑 playthrough：**13/13**（467 战 / 6 白屏 / 826.6s，与
   M895/M896/M897 的 467/6 一字不差 —— 驱动器没被带歪，§5.1）。
6. **M893 §6.1 那条账**（"对战消息框只有'已经逐字打'的那几条走了 OPTION"）**前半句
   作废**：那几条根本没走 OPTION —— 端口把每字帧数写死成 4（= MID），玩家把 TEXT SPEED
   调成 SLOW/FAST 对战框也不跟。这一片把它接上了。**后半句（其余消息仍是整句出现）
   成立，且这一片没动**：那要"逐字打印"每一条对战消息，量级见 §6.1。

## 1. 怎么量的

### 1.1 两侧同一栅格

真机那侧走的是 `battle_intro` 已经熟的那条路（`battle_oaks_lab_rival.ss1` → 走位到
(6,8) 的触发格），**8 次 A 点按**（每次 `hold A 4` + `wait 84`，第 8 次结束时是帧
**21204**）+ `wait 42`（到帧 **21246**），然后**每帧一张 `shot`**：`shot` 先跑一帧再截图，
所以第 i 张就是帧 21247 + i 的屏幕（`probes/rom_typing_frames_script.txt`，日志
`probes/rom_typing_frames.log`）。探针那一跑把这段路走了两遍（一遍带第 9 次点按、一遍
不带），逐帧比过：**第 9 次点按对这段窗口没有任何影响**（0 px），场景里就不放它。

端口那侧：`rust_walk_into_rival_battle`（同样的注入）之后**每帧一张 `capture_frame`**
（`capture_frame` 不跑帧），`p_000` 是 `mode == "battle"` 的那一帧
（`probes/port_probe.py`）。

### 1.2 两侧帧号差 21128，而且是"整屏"的

把端口的 `p_i` 与真机的 `21215 + j` 逐对做量化（GBA 5 bit）后的整帧差，扫一遍找最小：

| 真机帧 | 落到的端口帧 | 全屏差（量化后）| 那一帧是什么 |
|---|---|---|---|
| 21247 | p_119 | 48 px（**全在盘子球条那两带**）| 盒子/球条到达 |
| 21249 | p_121 | 48 px（同上）| 第一行第一个字 'R' |
| 21265 | p_137 | 72 px（同上）| 第一行第 5 个字 'L' |
| 21266 | p_138 | **0** | 两个字的间隙 |
| 21273 / 21274 / 21275 | p_145 / 146 / 147 | 0 / 16 / 48 | 第 7 个字前后 |
| 21286..21288 | p_158..160 | **0** | 间隙 |
| 21300 | p_172 | **0** | 第一行最后一个字之后的间隙（换行前）|
| 21301..21303 | p_173..175 | **34**（字格）| 端口已经打出第二行第一个字 'w'，真机还没有 |
| 21304 | p_176 | **0** | 真机的 'w' 到了，两侧一致 |
| 21305..21307 | p_177..179 | 28 / 44 / 28 | 端口领先第二个字 |
| 21308 | p_180 | **0** | 又一致 |
| … | … | … | 每 4 帧重复一次 |

也就是说：**整屏（球条、立绘、平台、盒子、第一行）在那个 offset 上许多帧逐字节相同，
唯一的系统性差是"第二行的字早 3 帧"**。那 12 帧的门控差（其余 58 帧 0）是
`probes/cmp.py` 的输出（`probes/cmp_pre_fix.txt`）。

（盘子那两带另有 1 px 级的球边差 —— 见 §4 的 `SCENE_EXCLUDE`。）

### 1.3 真机自己的字格（帧号）

| 行 | 真机逐帧变化落在哪些帧 | 端口（同一个 offset）|
|---|---|---|
| 第一行 "RIVAL AAAAAAA"（13 字）| 21249, 21253, 21257, 21261, 21265, (21269 = 空格), 21273, 21277, 21281, 21285, 21289, 21293, 21297 | p_121 … p_169（**一字不差**）|
| 换行 | 21297 → **21304**（7 帧 = `2 * per - 1`）| p_169 → p_173（4 帧 = `per`）✗ |
| 第二行 "would like to battle!"（21 字）| 21304, 21308, …, 21384, (21389 起是等待光标) | p_173, p_177, … 每 4 帧，**一直领先 3 帧** |

## 2. 原作那条链（逐行）

```
RENDER_STATE_HANDLE_CHAR（src/text.c:638-656）:
  if (delayCounter && textSpeed) { delayCounter--; ... return RENDER_UPDATE; }
  delayCounter = textSpeed;              // 先重新装表（textSpeed = per - 1，M895 量过）
  currChar = *currentChar++;
  case CHAR_NEWLINE: 换到下一行; return RENDER_REPEAT;
                          ↑
RenderFont（src/text_printer.c:145-153）: while (ret == 2) 原地再调一次 →
  再进 HANDLE_CHAR：现在 delayCounter = per - 1 ≠ 0 → 减一格，return RENDER_UPDATE
  ⇒ 这一帧被"换行"吃掉一格计数器 ⇒ 第二个行首字落在换行后第 per - 1 帧，
     也就是第一行最后一个字的 2 * per - 1 帧之后（MID 7、SLOW 15、FAST 1）
```

MID 的 7 帧 = 真机的 21297 → 21304，量得死死的。

端口对应（改后）：

| 原作 | 端口 |
|---|---|
| 每字 `per` 帧 | `glyphs_revealed` 的字循环（每字 `per`）|
| `CHAR_NEWLINE` 花掉一格计数器 | `glyphs_revealed` 的行边界（`per - 1`）|
| 字符串里的 `\n` | `message` 里第 2 行起的那一行 —— **末尾空行只是端口的占位**（"Go! <mon>!" 在原作里只有一行），不收费 |
| `GetTextSpeedSetting()`（每消息一次）| `Battle::per_char()` ← `text_speed`（`FireRedGame::update` 每帧写）|

`typed_cost()`（整条消息打完）与 `message_typed()`（脚本的 `pause` / `waitmessage`
卡在它后面）、`arrow_dy()`（等待光标的相位起点）、开场送出的 `typed_enough`
（`typed_cost() + SEND_OUT_LEAD`）都改用同一把尺。

## 3. 改了什么

`crates/firered-app/src/game.rs`：

- 新增共用件（对战框与场地框走同一个读数）：
  * `text_speed_per_char(text_speed) -> u32`：`sTextSpeedFrameDelays` 的 8/4/1
    （原先在场地框与钓竿框里各写了一遍 `match`，现在两处都调它）；
  * `glyphs_revealed(lines, frames, per) -> usize`：真机计数器走 `frames` 帧之后露出
    几个字（每字 `per`、每个非空行边界 `per - 1`）；
  * `glyphs_total_frames(lines, per) -> u32`：同一把尺的"打完要几帧"。
- `FireRedGame::update` 在 `b.update(...)` 之前 `b.set_text_speed(self.text_speed)` ——
  原作 `BattlePutTextOnWindow` 每条消息都读一次 `GetTextSpeedSetting()`。

`crates/firered-app/src/battle.rs`：

- `Battle` 新增 `pub text_speed: u8`（默认 1 = MID，测试自己造的 `Battle` 不受影响）
  与 `set_text_speed` / `per_char` / `typed_cost`。
- `typed_revealed()` / `message_typed()` / `arrow_dy()` / 开场送出的 `typed_enough` /
  打字中按 A 的"快进本段"全部改走 `typed_cost()` / `glyphs_revealed`；
  `TYPED_FRAMES_PER_CHAR` 这个写死的 4 没了（值仍然是 MID 的 4，来源改成 OPTION）。
- 单测三枚（§5）：`a_battle_message_prints_at_the_roms_beat`（MID 逐帧四个拐点）、
  `the_battle_printer_follows_the_option_speed`（8/4/1 与 `message_typed`）、
  `a_press_while_a_battle_message_types_prints_the_rest_of_it`（**现状**：打字中按一下
  = 本段打完；真机那套 `canABSpeedUpPrint` 的语义没做，见 §6.2）。

**没有**碰：场地框/钓竿框/白屏/Oak speech 的打印节拍、打字中的 A/B 加速语义、
"哪些消息打字、哪些整句出现"、`double_battle` 的消息路径、驱动器
（`scripts/frlg.py` / `playthrough_frlg.py` / `content_regression.py`）一个字没改。

## 4. 门控：新场景 `battle_typing`

- 场景数 **61 → 62**：`visual_oracle.py` 的 `SCENES` + `SEQUENCE_SCENES` +
  `SCENE_SEQ_FRAMES["battle_typing"] = SCENE_BATTLE_TYPING_FRAMES (= 70)` +
  `SEQUENCE_EXACT_SCENES` + `SCENE_EXCLUDE`；`battery.sh`、`docs/TEST_REGRESSION.md`
  同步；场景自己一条服务/存档（它留下一场没打完的仗，与 `battle_intro` 同款，
  所以进 `own_run`）。
- 窗口：真机那一侧从盒子到达帧（帧 21247）起 70 帧、每帧一张；端口那一侧从自己的
  `p_119`（= 同一个逻辑点：盘子/盒子到达那一帧）起 70 帧、每帧一张。窗口覆盖
  **盒子到达 + 第一行 13 个字 + 换行 + 第二行前 4 个字**（第二行还在打字时结束，
  等待光标的 8 帧时钟不在里面）。
- **逐帧严格**：`SEQUENCE_EXACT_SCENES` 里加了 `battle_typing`（不走 0.5% 阈值）。
  这一条是必需的：改前那 12 帧的差只有 **20–34 px**，0.5% 的阈值是 192 px ——
  阈值永远看不见这个 bug。
- **判别性（不是"顺手过"）**：把 `typed_revealed` / `typed_cost` 临时改回旧行为
  （`typed_frames / 4`，换行不收费）重跑这个场景 → 红（证据
  `oracle_gatecheck_pre_fix.log`）：

  ```
  AssertionError: battle_typing: frames must be 0 px, got
    f54=34px, f55=34px, f56=34px, f58=28px, f59=28px, f60=28px, f62=24px,
    f63=24px, f64=24px, f66=20px, f67=20px, f68=20px
  ```

  改回来 → **70 帧全 0 px**、exit 0。
- `SCENE_EXCLUDE["battle_typing"] = [(0, 30, 240, 44), (0, 86, 240, 100)]`：
  **盘子自己的球条**（两排球的 y 32..38 / 88..94 与它们下面的条 40..43 / 96..99）。
  球滑入时它的**前沿差 1 px**（量到的差 16–64 px，全部落在这些行上），那是盘子的
  自己的时钟（M415/M418 那条轴），不是打印机的；窗口里其余部分（立绘、平台、
  整个消息框与它的字）必须 0 px。报告里这一栏是 `excluded_diff_pixels`（我们这一跑
  是 48 px，§5.2）。

## 5. 跑过的检查

| 检查 | 结果 |
|---|---|
| `cargo build -p firered-app --release` | 通过 |
| `cargo test -p firered-app --lib` | **1378 passed / 0 failed / 10 ignored**（改前 1375 + 新增 3）|
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** |
| `python3 scripts/playthrough_frlg.py --output /tmp/m898/play` | **13/13，exit 0**（§5.1）|
| `python3 scripts/visual_oracle.py --scenes bedroom,battle_intro,battle_typing,battle_sendout,battle_move_anim_sting,field_box,field_page,field_typing` | **exit 0，八场景全 0 px**（§5.2 的邻域复查）|
| `python3 scripts/visual_oracle.py`（全 62 场景）| 见 §5.3 |
| `python3 scripts/content_regression.py --output /tmp/m898/content` | **37/37，exit 0**（§5.4）|
| `bash scripts/battery.sh --out /tmp/m898/battery`（全量）| **exit 0，21/21 阶段 PASS，33 分 57 秒**（§5.5）|

### 5.1 playthrough（改完第一件事）

`python3 scripts/playthrough_frlg.py --output /tmp/m898/play` → exit 0：

```json
{"status": "pass", "reached": ["m01".."m09", "m11", "m10", "m12", "m13"],
 "milestones_total": 13, "battles": 467, "whiteouts": 6, "wall_seconds": 826.6}
```

**467 场战斗 / 6 次白屏，与 M895 / M896 / M897 的三跑逐字相同**；墙钟 826.6s
（M897 是 840.6s）。m11（M893 栽的那一关）一次过。日志 `playthrough.log`。

### 5.2 oracle（邻域：改动会碰到的那几场）

`--scenes bedroom,battle_intro,battle_typing,battle_sendout,battle_move_anim_sting,`
`field_box,field_page,field_typing` → **exit 0**，八个场景**全 0 px**：

| 场景 | px | 为什么挑它 |
|---|---|---|
| `bedroom` | 0 | 校准 |
| `battle_intro` | 0 | 开场问候打完那一帧（打字链的上游）|
| `battle_typing` | **0**（70 帧每帧 0）| 新场景，§4 |
| `battle_sendout` | 0 | 送出那两行消息的节拍（`typed_cost() + SEND_OUT_LEAD` 的调用方）|
| `battle_move_anim_sting` | 0 | 招式动画场景的固定帧驱动 |
| `field_box` / `field_page` / `field_typing` | 0 | 场地框那条链没动过 |

### 5.3 oracle（全 62 场景）

`python3 scripts/visual_oracle.py --output /tmp/m898/oracle-full` → **exit 0，506.0s**，
`needs_review` 空、校准 3/3（`oracle_62scenes_report.json` / `oracle_62scenes.log`）。
与 `docs/regression-m897/oracle_61scenes_report.json`（改动前最后一次全量）逐场比：

- **61 个公共场景一个都没变**（`changed common scenes: []`）；
- 6 个既有非零场景（`battle_move_anim` 182 / `summary_flip` 26 / `starter_yesno` 20 /
  `naming_screen` 19 / `intro_gender` 6 / `save_prompt` 2 px）**数值一字不差**；
- 新场景 `battle_typing` 的 70 帧 = 全 0（`excluded_diff_pixels` 48 = 盘子球条那两带）。

### 5.4 content_regression

`python3 scripts/content_regression.py --output /tmp/m898/content` → exit 0，
**37/37 pass**（45.7s）；与 `docs/regression-m897/content_report.json` 逐条比：
**37 个 id 的状态完全一致**。证据 `content_report.json` / `content_regression.log`。

### 5.5 battery（全量）

`bash scripts/battery.sh --out /tmp/m898/battery` → **exit 0，21/21 阶段 PASS，
总时长 33 分 57 秒**（日志 `battery.log`）。要点：

| 阶段 | 结果 |
|---|---|
| `app_tests` / `data_tests` / `web_check` | PASS（51s / 2s / 6s；这一跑里 `app_tests` 是 1377 —— 第三条单测（§3）是电池之后才补的，补完的最终树复验在 §5.6）|
| `content` | PASS 45s（37/37）|
| `oracle` | **PASS 536s：全 62 场景、严格模式，`needs_review` 空** |
| `playthrough` | PASS 813s（13/13）|
| `boot` / `title` / `menu` / `field_move` / `level_up` / `dex` / `evolution` | 全 PASS（36s / 91s / 48s / 336s / 11s / 14s / 23s）|
| `coverage` / `coverage_calibrate` / `story_text` / `pokemon_data` / `trainers_data` / `field_moves_table` / `move_anim` | 全 PASS（`blocking` 是 REPORT，不当闸门）|

### 5.6 最终树复验

电池跑完之后只动了三处、且都不改行为：`docs/regression-m898/` 的笔记、**第三条单测**
（§3 —— 纯测试代码，`cargo build --release` 不编它）、以及 `game.rs` 顶部共用件注释里的
两处出处（`GetTextSpeedSetting` 的源文件与行号、`AddTextPrinter` 的引用）。在最终树上复跑：

| 检查 | 结果 |
|---|---|
| `cargo build -p firered-app --release` | 通过 |
| `cargo test -p firered-app --lib` | **1378 passed / 0 failed / 10 ignored** |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** |
| `python3 scripts/visual_oracle.py --scenes bedroom,battle_intro,battle_typing,battle_sendout,field_box,field_page` | **exit 0：六场景全 0 px**，`battle_typing` 70 帧无一带差（排除带 48 px）|

（`crates/` 里的**行为**代码在电池那一跑之后一个字节没动。）

## 6. 还欠的 / 不确定

1. **"其余消息仍是整句出现"这一条没做**（M893 §6.1 的后半句，仍然成立）：端口的
   对战消息里只有开场问候、送出那两行与特性行是"打字"的，招式/伤害/状态那些
   `apply_step_text` 出来的消息仍然**整句上屏**。要做"逐字打印每一条"就得让整个
   对战流程等打印机（467 场 × 约 10 条 × 约 20 字 × 4 帧 ≈ 37 万帧 ≈ 1.7 小时的
   M893 估算），驱动器也就得改成"按住 A"（真机 `canABSpeedUpPrint` 的语义：按住时
   1 字/帧）。这一片按"只改门控证明的那一处"没碰它 —— 门控抓的是**已经会打字**的
   那条消息的节拍，不是"哪些消息该打字"。
2. **A/B 加速没有搬**（照 M893 的教训，也照本片的规矩）：端口的语义现在是"打字中按
   一下 A = 把本段剩下的字一次打完"（`advance()` / 开场那一支），真机是
   "`canABSpeedUpPrint` + 新的一按把 `delayCounter` 清零（只多打一个字），按住
   A/B 时每帧一个字"（src/text.c:639-649，`BattlePutTextOnWindow` 把它设成 TRUE，
   src/battle_message.c:2784）。两者**不是一回事**，本片没量也没改 —— 只是用
   `a_press_while_a_battle_message_types_prints_the_rest_of_it` 把**端口现状**
   钉住（免得以后被人顺手改掉而没人知道），门控窗口里一次按键都没有，证明不了它。
3. **场地框的同一拍没改**：`Dialogue::tick` 的 `\n` 现在仍然不收费（真机同一个
   `RenderText`，应该也收 `per - 1`）。没改的原因是结构：场地的 `Page.lines` 把
   `\n` 与 `\l` 的断行**混在一个列表里**，而 `\l` 是"停下等按键 + 滚动"、**不该**
   收这一拍 —— 要改得先让 `Page` 分得清两种边界。现有场景也没有一个跨过场地框的
   换行（`field_typing` 只看按键后 14 帧，"There's a movie on TV." 的 `\n` 在 23 个字
   之后）。**这是一条真账**，留给以后。
4. **盘子的球条那 1 px**（`SCENE_EXCLUDE` 那两带）没解：滑入时球的前沿差 1 px
   （16–64 px 的差），是盘子自己的时钟。门控把它们排除后**另报**
   （这一跑 `excluded_diff_pixels = 48`）。
5. **只有 MID 那一档上了真机门控**：`battle_typing` 走的是存档默认（MID 4 帧/字）。
   SLOW / FAST 只在单测里钉了帧数（8/4/1 与换行的 7/0）—— 与 M895 §6.3 同款取舍。
   要上真机得让那一场仗在 OPTION 改过速度之后再开（`battle_oaks_lab_rival.ss1` 是
   lab 里"踩到 (6,8) 就开打"的状态，START 菜单能开、OPTION 走得通，但整条
   开打前的过场会按新速度重排，驱动器要重量）。
6. **`double_battle` 的消息路径没碰**：双打有自己的一套消息（`dbattle` 的 `msg`），
   这一片只动了单打那份。
7. **门控的判别性靠一次临时改**（§4 的 gatecheck）：那次跑的是"旧行为"，
   证据留在 `oracle_gatecheck_pre_fix.log`；树里现在没有那段临时代码。
