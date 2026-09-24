# M909 — 开场的音乐与按键声：把 `IntroScene` 接上 sfx 总线

日期：2026-09-24。范围：`crates/firered-app/src/game.rs`（`IntroScene::update` 的
`sfx` 参数 + 六处事件 + 新单测 + 既有 intro 单测的调用点）、
`crates/firered-data/src/sfx.rs`（三个新常量）、`docs/regression-m909/`。

## 0. 结论

M901 §6.1 / M902 §6.2 / M903 §6.3 一路挂着的同一条账：**开场那段是静音的**。
`IntroScene` 只有「新游戏链 case 10」那一处接了 `MUS_NEW_GAME_INSTRUCT`（M900 的
`the_new_game_scene_runs_its_eleven_states` 钉着），**操作说明/皮卡丘/Oak 演讲那
几屏一条声音都没有**：翻页没有 `SE_SELECT`、皮卡丘那屏的曲子、离场那支曲子、
Oak 演讲那支曲子全都没接。

这一片按原作的链把它们接上（`src/oak_speech.c`）：

| 事件 | 原作 | 端口接线 |
|---|---|---|
| 操作说明第 1 页登场 | `Task_NewGameScene` case 10 的 `PlayBGM(MUS_NEW_GAME_INSTRUCT)`（:788）| **早就接了**（M900）|
| 操作说明每次翻页/离场按键 | `Task_ControlsGuide_HandleInput` 的 `PlaySE(SE_SELECT)`（:860）| 按下那一帧 `sfx.play(SE_SELECT)` |
| 皮卡丘第 1 页载入 | `Task_PikachuIntro_LoadPage1` 的 `PlayBGM(MUS_NEW_GAME_INTRO)`（:948）| `GuideExit` 的**载入帧** |
| 皮卡丘每次翻页/离场按键 | `Task_PikachuIntro_HandleInput` 的 `PlaySE(SE_SELECT)`（:1016）| 按下那一帧 |
| 离场那支曲子 | `PIKACHU_INTRO_EXIT` 的 `PlayBGM(MUS_NEW_GAME_EXIT)`（:1054）| `PikaExit` 链的**第 1 帧**（`DestroyTextCursorSprite` 那一格）|
| Oak 演讲的曲子 | `Task_OakSpeech_Init` 的 `PlayBGM(MUS_ROUTE24)`（:1109）| `PikaExit` 链的**载入帧**|

三条新常量（`firered-data/src/sfx.rs`）：`MUS_NEW_GAME_INTRO = 324`、
`MUS_NEW_GAME_EXIT = 325`、`MUS_ROUTE24 = 292`（`include/constants/songs.h:300/332/333`）。
三首曲子**都已经渲染过**（`assets/bgm/index.json`：8.0 / 12.0 / 1.5 / 20.3 秒），
`SE_SELECT` 也在 SE 表里（id 5）。

## 1. 改动

`crates/firered-app/src/game.rs`：

* `IntroScene::update` 多一个 `sfx: &mut crate::sfx::SfxBus` 参数（调用点在
  `FireRedGame::update` 里，`&mut self.sfx` 直接传）；
* 四处按键（操作说明的翻页与离场、皮卡丘的翻页与离场）各加一句
  `sfx.play(SE_SELECT)` —— 都在**按下那一帧**（与原来的 `PlaySE` 同格）；
* `GuideExit` 的载入那一段加 `sfx.bgm(MUS_NEW_GAME_INTRO)`；
* `PikaExit` 那一段：`ex.frame == 1` 时 `sfx.bgm(MUS_NEW_GAME_EXIT)`、
  `!was_loaded && ex.loaded`（载入那一帧）时 `sfx.bgm(MUS_ROUTE24)`；
* 新单测 `the_intro_plays_the_roms_music_and_selection_beeps`：把开场从操作说明
  第 1 页一路走到 Oak 演讲第一条消息，逐帧收集总线上的事件，断言
  **6 声 `SE_SELECT`**（三页操作说明 + 三页皮卡丘各一按）、三首曲子都在、且顺序是
  `MUS_NEW_GAME_INTRO → MUS_NEW_GAME_EXIT → MUS_ROUTE24`，三声皮卡丘的按键声在
  皮卡丘那首曲子之后；
* 既有 intro 单测的 26 处 `scene.update(...)` 调用点跟改（各自补一个 `SfxBus`）。

## 2. 验收

| 检查 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1387 passed / 0 failed / 10 ignored**（基线 1386 + 新增 1）|
| `cargo test -p firered-data --lib` | **313 passed** |
| `visual_oracle.py`（五场：bedroom / `intro_pause` / `intro_typing` / `intro_guide_turn` / `intro_handoff`）| 见 §2.1 |
| `playthrough_frlg.py` | 见 §2.1 |
| `bash scripts/battery.sh`（全量 21 阶段）| 见 §2.1 |

### 2.1 读数（最终树）

| 检查 | 结果 |
|---|---|
| `visual_oracle.py`（五场：bedroom / `intro_pause` / `intro_typing` / `intro_guide_turn` / `intro_handoff`）| **exit 0**：五场全 0 px（`intro_pause` 只有 dock 那一格有 bbox）—— 音频改动没碰画面 |
| `playthrough_frlg.py` | **13/13**（**467 战 / 6 白屏**，836.6s），与 M905/M907/M908 基线一字不差 |
| `bash scripts/battery.sh`（全量）| **exit 0，21 阶段 / 35 分 8 秒**（`battery.log`）：`app_tests` 1387、`data_tests` 313、`content` 37/37、`oracle` **全 69 场景严格模式 657s**、`playthrough` 13/13 837s、其余全 PASS |

## 3. 还欠的 / 不确定

1. **音高/时钟没有真机门控**：这一片钉的是「哪一帧起了哪一条」——帧号来自 M901/M902/M903
   逐帧量过的链（同一套栅格），**不是**声卡层面的比对。真机那边要量「m4a 引擎什么时候
   真的出声」需要读 `gMPlayInfo_*`（项目里现有的音频验证是 M878 那种 release 尾巴的
   单测），这一片没做。
2. **BGM 的替换/淡出语义**：`PlayBGM` 在真机上是换曲（旧的停、新的起），端口的总线
   是「发一条事件」，混音/交叉淡出由播放端决定；这一片只发事件。
3. **`SE_SELECT` 以外的音效**：`OakSpeechPrintMessage` 那台打印机按 `\p` 停等之后
   继续时真机有没有 SE（`TextPrinterWaitWithDownArrow` 那条链）、名字屏的键盘音、
   皮卡丘那屏的 `PlayCry` 之类，这一片都没动。
4. **音量/声像**：`SfxEvent` 带 `pan`/`volume`（状态里能看到），这一片用的是总线
   默认值（与既有的场地/对战调用一致），没逐条对过真机的 `pan`。
