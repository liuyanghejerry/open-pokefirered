# M908 — 开场那台打印机的 `\p` 翻页：停住的页要挂 5 帧，清屏与新段落首字同帧

日期：2026-09-24。范围：`crates/firered-app/src/game.rs`（`IntroScene` 的
`turn_pending` / `turn_wait` + 按下那一处 + `the_oak_speech_reads_one_paragraph_at_a_time`
那条单测）、`scripts/visual_oracle.py`（新场景 `intro_pause` + `SCENE_EXCLUDE`）、
`scripts/battery.sh` / `docs/TEST_REGRESSION.md`（68 → 69）、`docs/regression-m908/`。

## 0. 结论

M900 §6.2 挂的那笔账：**开场这台打印机的 `\p` 停等/继续没有量过**（当时是「照原作推
的」：`RENDER_STATE_CLEAR` 只填窗口不重装计数器，所以「再等 `per` 帧」）。

这一片立了逐帧门控把它量出来，两处都错，而且**方向与场地框那次（M897）一致**：

1. **停住的页要挂 5 帧**：按下之后 `per + 1` 帧里屏幕上还是**停住的那一页**
   （`RENDER_STATE_CLEAR` 的填充自己没有 copy，像素冻住）；端口是**按下即清**，
   旧文本当场消失。真机 f0…f3 仍是停住的页，f4 才变。
2. **清屏与新段落的首个一个字同帧上屏**（f4 那一帧既是空窗、也是 "W" 露头的
   那一帧 —— `finish_turn` 的语义）；端口原来把 `sub += 1; revealed = 0`，
   首个字要再等 `per` 帧。

改后 `intro_pause` 这一场 **0 px**（停等光标那一格 dock 掉，见 §2）。

## 1. 门控 `intro_pause` 与读数

场景：沿用 `intro_typing` 的夹具与 savestate（`intro_typing.ss1` = Oak 演讲第一条
消息落地前一帧），`wait SCENE_INTRO_PAUSE_PRESS (= 152)` 之后 `hold A 1` 打一次按
键（`field_page` / `field_scroll` 那条约定：`shot i` = 按下后第 `i + 1` 帧），窗口
12 帧。端口侧同一个走位、同一帧号按（`step(PRESS - 1)` 然后 `drive(["a"], frames=1)`）。

改前读数（`intro_pause` 的首跑）：

| 窗口帧 | 真机 | 端口（改前）|
|---|---|---|
| f0…f3 | 停住的页（"Hello, there! / Glad to meet you!" + 等待光标）| **空白**（按下即清）|
| f4…f7 | **空窗**（f4 那一帧就是清屏那一帧）| 空白 |
| f8… | 新段落（"Welcome to the world of POKéMON!"）的字 | 首字早 1 帧（f7）|

差值：f0…f3 各 763/736 px（整片文本区）、f7 31 px、f11 20 px。

改后：**`intro_pause` 12 帧 0 px**（`SCENE_EXCLUDE["intro_pause"]` 只 dock 等待光标
那一格 `(112,136)-(128,150)` —— 它的滑步是每 9 帧一格、端口自成一台钟，与
`field_page` dock 它那颗等待光标是同一件事）。

## 2. 改了哪一处

`crates/firered-app/src/game.rs`（`IntroScene`）：

* 新字段 `turn_pending` / `turn_wait`；按下 `\p` 时不再立刻 `sub += 1`，而是置
  `turn_pending = true`（`turn_wait = 0`）—— 停住的那一页继续画着；
* `update` 的最前面（名字输入/过场链之后、打印机之前）加一段：挂起期间每帧
  `turn_wait += 1`，`turn_wait > per` 那一帧才 `sub += 1`，并且**把 `revealed`
  设成 1**（清屏与新段落首字同帧，`finish_turn` 的语义）。
* 结果：按下后 `per + 1` 帧（MID = 5）是停住的页，第 6 帧清屏 + 新段落首字。
* 单测 `the_oak_speech_reads_one_paragraph_at_a_time` 按新语义重排：按下只「请求
  翻页」、挂起期间按键被丢、`per + 1` 帧后 `sub` 前进且 `revealed == 1`。

`scripts/visual_oracle.py`：新场景 `intro_pause`（`SCENES` / `SEQUENCE_SCENES` /
`SCENE_INTRO_PAUSE_PRESS = 152` / `SCENE_INTRO_PAUSE_FRAMES = 12` /
`SEQUENCE_EXACT_SCENES` + `SCENE_EXCLUDE` 那一格）；真机侧
`rom_intro_pause_scene_lines`（复用 `intro_typing.ss1`），端口侧一个自己的 server
（与其它 `intro_*` 一样）。场景数 68 → 69。

## 3. 验收

| 检查 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1386 passed / 0 failed / 10 ignored**（改的是既有那条）|
| `cargo test -p firered-data --lib` | **313 passed** |
| `visual_oracle.py`（八场：bedroom / `intro_pause` / `intro_typing` / `intro_handoff` / `intro_guide_turn` / `intro_gender` / `intro_oak` / `field_page`）| 见 §3.1 |
| `playthrough_frlg.py` | 见 §3.1 |
| `bash scripts/battery.sh`（全量 21 阶段）| 见 §3.1 |

### 3.1 读数（最终树）

| 检查 | 结果 |
|---|---|
| `visual_oracle.py`（八场）| **exit 0**：`intro_pause` **12 帧 0 px**（只 dock 等待光标那一格）、`intro_typing` / `intro_handoff` / `intro_guide_turn` / `intro_oak` / `field_page` / `bedroom` 全 0、`intro_gender` 6 px（既有残差）|
| `playthrough_frlg.py` | **13/13，exit 0**（**467 战 / 6 白屏**，838.6s —— 与 M905/M907 基线一字不差）|
| `bash scripts/battery.sh`（全量）| **20 PASS + `blocking` REPORT**；oracle 全 **69 场景**严格模式、**68 个公共场景一字未变**、新场 `intro_pause` 12 帧全 0 |
| content 那一次 **flake** | 第一跑在 `route1-clerk-sample-potion` 上撞 `ConnectionRefusedError`（调试服务启动竞态，不是语义）；**单独复跑 `content_regression.py` 37/37 通过**（`content_rerun_report.json`）。为留干净证据又整跑了一次电池（§3.2）|

### 3.2 电池（干净那一跑）

`bash scripts/battery.sh --out /tmp/m908-battery2` → **exit 0，21 阶段 / 34 分 45 秒**
（`battery.log`）：`app_tests` 1386 / `data_tests` 313 / `content` **37/37** /
`oracle` **全 69 场景严格模式 658s** / `playthrough` **13/13 837s** / 其余全 PASS。

与 `docs/regression-m907/oracle_report.json`（68 场景）逐场比：**68 个公共场景
一字未变**，新场 `intro_pause` 12 帧全 0（`oracle_8scenes_report.json` 是收尾那一次
带 `intro_pause` 的八场跑）。



## 4. 还欠的 / 不确定

1. **等待光标那一格是 dock 掉的**（§1）：它的滑步相位（9 帧一格）在真机与端口各是
   一台钟 —— 与 M902/M903 那两颗开场光标、`field_page` 的等待光标是同一笔账
   （「光标自己的创建拍/钟」）；这一片按既有做法只报不判。
2. **`per + 1` 这个帧数在场地框与开场之间差一帧的疑问没有定论**：场地框那边
   （M897，门控绿）是「按下那一帧 + `per - 1` 帧停住、第 `per + 1` 帧清屏」= 从按下
   起 `per` 帧；这一片量到的开场是**从按下起 `per + 1` 帧**才清屏（门控绿）。两处都是
   量出来的，差的这一帧要么是两台打印机的窗口/拷贝路径不同，要么是两场门控的栅格
   差一帧 —— 没有第三条证据能判。**记账。**
3. **只有 MID 上了真机门控**（SLOW/FAST 只在单测里跟着 `per` 走）。
4. **别的 `\p` 路径没量**：性别问题页之后那几页、命名屏之后那几页，以及对战消息框
   的 `\p`（那是另一台打印机）。
