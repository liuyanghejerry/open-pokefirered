# M907 — `EvolutionScene` 恭贺框那台打印机：`\n` 收 3 帧、首字与盒子同帧

日期：2026-09-24。范围：`crates/firered-app/src/game.rs`（`EvolutionScene` 的恭贺
打印机与 `evolution_scene_ends_on_the_congrats_page` 那条单测）、
`scripts/evolution_compare.py`（新的 `congrats` 逐帧档 + `entrance` 档的取帧方式）、
`docs/regression-m907/`。

## 0. 结论

进化的恭贺框不是进化场景自己的一套打字机：原作把它交给**对战消息框**那台
（`BattlePutTextOnWindow(gStringVar4, B_WIN_MSG)`，src/evolution_scene.c:775-777，
极巨化的孪生段 :1209-1211 同），于是与场地框/开场/Oak 演讲**同一把尺**：每字 `per`
帧、`\n` 收 `per - 1` 帧、**消息落地那一帧装打印机、第一个字落在下一帧**（窗口的
tilemap 下一次 VBlank 才进 VRAM）。

端口的旧模型是 `revealed = typed / 4`（`CONGRATS_FRAMES_PER_CHAR = 4`）：**首字比
真机晚 3 帧**、**`\n` 一分钱不收**。这一片把它换成共用节拍，并加了逐帧门控。

**量到的两半**（真机 `/tmp/m863-rom`，逐帧差分，只看非光标变化）：

* 以**首字**为锚（端口帧 ↔ ROM 23414，diff 0）时，唯一红的是 **f23542…f23550**
  （`\n` 之后的那三格）⇒ 缺的就是 `\n` 那一拍；
* 以**盒子**为锚（ROM 23413 ↔ 端口帧）时，从 +1 起每格都差（34/28/25 px…）⇒ 端口
  的首字整整晚 3 帧。

改后 `evolution_compare.py` 的 `congrats` 档：**137 帧全 0**。

## 0. 原作那台打印机是谁

`src/evolution_scene.c:775-777`（以及极巨化的孪生段 :1209-1211）：

```c
StringExpandPlaceholders(gStringVar4, gText_CongratsPkmnEvolved);
BattlePutTextOnWindow(gStringVar4, B_WIN_MSG);
PlayBGM(MUS_EVOLVED);
```
—— 恭贺框**不是**进化场景自己的一套打字机，而是**对战消息框那台**
（`BattlePutTextOnWindow(…, B_WIN_MSG)`）：速度取 `GetTextSpeedSetting()`
（`battle_message.c:2778-2789`），于是与场地框/开场/Oak 演讲**同一把尺**：
每字 `per` 帧、`\n` 收 `per - 1` 帧、**装上打印机的第一帧就落第一个字**
（M895/M898/M900 已经分别在三台机器上量过这三条）。

端口的现状（`crates/firered-app/src/game.rs`）：`CONGRATS_FRAMES_PER_CHAR = 4`、
`revealed() = typed / 4`、`congrats_waiting()` 用 `text.len() * 4` —— 也就是
**首字比真机晚 4 帧**（`typed` 从 0 起、第一帧只到 `typed = 1`）、**`\n` 一分钱不收**，
而且把速度写死成 MID（不跟 OPTIONS）。

## 1. 真机读数（`/tmp/m863-rom` 的逐帧 PNG，逐帧差分）

恭贺那条文本是 `gText_CongratsPkmnEvolved` = `"Congratulations! Your {nick}\nevolved
into {species}!{WAIT_SE}\p"`（本夹具 `CHARMANDER → CHARMELEON`）。把 f23380…23660
逐帧差分，只看「非光标」的变化（光标闪是每 9 帧 29 px）：

| 帧 | 变化 px | 是什么 |
|---|---|---|
| **f23413** | **858** | 盒子那一下（窗口清/重画）—— 恭贺消息落地 |
| f23414 | 34 | 第一个字（"C"）|
| f23418 / 23422 / 23426 / … | 19–46 | 每个 **4 帧**一个字（MID）|
| f23474 → **f23482** | 0 → 30 | 空了一格（空格：占 4 帧、无墨）|
| f23494 → **f23502** | 0 → 34 | 同上 |
| f23538 → **f23545** | 0 → 31 | **`\n` 那一拍：7 帧**（= `2 * per - 1`）|
| … | | 第二行继续每 4 帧一个字 |
| ~f23640 起 | 每 9 帧 29 | 打完，停在等待光标上（`\p`）|

**两条结论**：① 每字 4 帧（MID，与端口写死的 4 一致）；② **`\n` 要多花 3 帧**
（f23538 → f23545 = 7 = `2*per - 1`），端口那一拍**一帧也不收**。首字与盒子的
关系：盒子那一下在 f23413、第一个字紧随其后（f23413/23414 这两个读数差一帧，
门控按「落地帧」锚定时会把它定死）。

## 2. 改了什么

* `crates/firered-app/src/game.rs`（`EvolutionScene`）：
  * 新字段 `revealed` / `type_acc` / `break_wait`（原先 `revealed` 是从 `typed`
    算出来的，装不下「欠帧」这件事）；
  * `total_frames()`：`1 + (chars - 1) * per + breaks * (per - 1)`（本夹具 57 个字、
    1 个 `\n` ⇒ 228 帧，旧的 `57 * 4 = 228` 恰好撞上同一个数）；
  * `tick_evolution` 的节拍：`break_wait` 先还，然后每 `per` 帧出一个字，出到
    「第一行最后一个字」那一刻把 `line_break_frames(per)` 挂进 `break_wait`；
  * 文本落地那一处（`finish_evolution_swap`）把 `type_acc` 装成 `per - 1` ——
    于是**下一个 tick**（也就是屏幕上消息落地的下一帧）落第一个字；
  * `congrats_waiting()` 的总帧数改调 `total_frames()`。
* `scripts/evolution_compare.py`：
  * 新档 **`congrats`**（逐帧门控）：锚在真机的**第一个字**（`ROM_CONGRATS_FIRST =
  23414`，`best_match` 在端口 1300..1560 里找；`anchor_diff` 必须是 0），然后
  **不再逐帧重找**（每帧各自找最佳匹配会正好掩盖这条账），一路走到
  `ROM_CONGRATS_LAST = 23550`（`\n` 之后第二行的第二个字），137 帧全要 0；
  * `entrance` 档的取帧：`typed >= 28 * 4` 的那一帧现在与真机的 `ROM_INTRO_PAGE`
    （22280）差 2 帧（新节拍让打印多花 3 帧、等待光标的相位跟着挪），改成在
    阈值 ±8 帧里取最佳匹配帧（与 `closing` 档同款），门控仍是 0 px；
  * 两档都进 `ok` 判定（`verdict: pass`）。
* 单测 `evolution_scene_ends_on_the_congrats_page`：按新节拍重排 —— 第一个字在
  「消息落地后第 1 帧」、每 4 帧一个字、第 32 个字在 125、`\n` 那一格在 132、
  最后一个字在 228；再加一条 400 帧的逐帧走表钉住 `typed` 的封顶。

## 3. 这条账的另一半：它同时说明了一件旧事

`evolution_compare.py` 的 `closing` 档（`ROM_CLOSING = 24000`）一直 0 px 是对的：
那一帧是**打完停住**的恭贺页（只有等待光标在动）。也就是说旧模型下「打完的样子」
没错，错的是**打的过程** —— 这正是这一片补上的那 137 帧。

## 4. 验收

| 检查 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1386 passed / 0 failed / 10 ignored**（同基线：改的是既有那条单测）|
| `cargo test -p firered-data --lib` | **313 passed** |
| `evolution_compare.py`（全场景）| **verdict: pass**；`congrats` **137 帧全 0**（锚 `anchor_diff = 0`）、`entrance` 0/0、`flash` 保持段 0、`closing` 0 |
| `visual_oracle.py`（六场：bedroom/evolution/field_scroll/intro_typing/intro_handoff/battle_typing）| 见 §4.1 |
| `playthrough_frlg.py` | 见 §4.1 |
| `bash scripts/battery.sh`（全量 21 阶段）| 见 §4.1 |

### 4.1 读数（最终树）

| 检查 | 结果 |
|---|---|
| `visual_oracle.py`（六场：bedroom / `evolution` / `field_scroll` / `intro_typing` / `intro_handoff` / `battle_typing`）| **exit 0**：六场全 0 px（含 `evolution` 那一场的**停住页**）|
| `playthrough_frlg.py` | **13/13，exit 0**（**467 战 / 6 白屏**，834.6s —— 与 M905 基线一字不差）|
| `bash scripts/battery.sh`（全量）| **exit 0，21 阶段 / 35 分 20 秒**（`battery.log`）|
| 电池的 `evolution` 档 | **PASS 23s**：`verdict: pass`、`congrats` 137 帧全 0、`entrance` 0/0、`flash` 保持段 0、`closing` 0（`evolution_compare.log`）|
| 电池的 `oracle` 档 | **PASS 648s**：全 **68 场景**严格模式（`oracle_report.json`）|

（改动的只有进化场景那台打印机与那条单测：`oracle` 那 68 场逐场比与 M905/M906 的
报告一致，没有别的场景被牵动。）

## 5. 还欠的 / 不确定

1. **`per` 仍写死 4**（MID）：原作走 `GetTextSpeedSetting()`（`BattlePutTextOnWindow`
   的 `B_WIN_MSG` 分支）。要跟 OPTIONS 得给 `EvolutionScene` 加 `text_speed`
   （构造点 2-3 处）—— 这一片没做，门控也只跑 MID。
2. **`type_acc` 的装填在 FAST（`per = 1`）下会早一帧**（`per - 1 = 0` 时第一个字
   落在落地那一帧而不是下一帧）：没有真机读数，且整条节拍本来就该跟着 OPTIONS
   走（见 1）。
3. **`\p` 那一段**（恭贺行末尾的 `{WAIT_SE}\p`）：端口用 `congrats_waiting()`
   自己那套（打完 + 8 帧 + 按 A），这一片没量它相对真机的相位。
4. **`entrance` 档取帧的 ±8 窗**：它是「等待光标的相位是一台自己的钟」这个老问题
   （`field_page` 当初是 dock 那一格）的另一种处理；窗口里的 `page_diff` 仍要求 0，
   但选帧本身是搜索出来的 —— 真机那一页的**光标相位**仍旧没有单独量过。
