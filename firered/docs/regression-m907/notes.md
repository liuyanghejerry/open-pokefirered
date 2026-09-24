# M907（量到了，未改）— `EvolutionScene` 恭贺框那台打印机：`\n` 收 3 帧、首字与盒子同帧

日期：2026-09-24。这一片**只做了测量**：账量清楚了、修法与门控位置也定了，但
「端口改动 + 逐帧门控 + 电池」是一个整体，留到下一片一起做（照 M893 的教训：
不先立门控就改语义）。下面每个数字都能在 `/tmp/m863-rom` 与现有脚本里复核。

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

## 2. 修法（下一片照这个做）

1. **门控先行**：在 `scripts/evolution_compare.py` 里加一个**逐帧门控的档**
   （`congrats` typing，与现有 `entrance` / `flash` / `closing` 并列）：两侧各锚在
   「恭贺消息落地那一帧」（真机 = f23413/23414 那一下；端口 = `EvolutionScene` 里
   `text` 被设上的那一帧，`port.log` 的 `typed` 从 0 起的那一帧），窗口 ~60 帧
   （覆盖第一行 26 个字 + `\n` 那一拍 + 第二行前几个字），逐帧 0 px。ROM 帧已经有
   （`--rom /tmp/m863-rom`），端口帧由现有的
   `cargo test -p firered-app -- --ignored evolution_anim_frame_dump` 生成。
2. **改端口**：`EvolutionScene` 的恭贺打印机换成共用节拍 ——
   * 首字落在消息落地那一帧（`fresh_print_reveal()` 那一族语义）；
   * `\n` 欠 `per - 1` 帧（`line_break_frames(per)`，与 `Dialogue` / `IntroScene`
     同一个共用件；断行位置用 `Page::newline_breaks_after`，`Dialogue::new(&text)
     .pages[0]` 就有）；
   * `congrats_waiting()` 的总帧数跟着加（`len * per + breaks * (per - 1)`）。
   * **可选**（另一个小账）：`per` 取 OPTIONS（`GetTextSpeedSetting()`），
     现在写死 4；要动得给 `EvolutionScene` 加 `text_speed`（构造点 2-3 处）。
3. 收尾：单测（`evolution_scene_ends_on_the_congrats_page` 里那些 `57 * 4` 的读数
   要跟着新节拍改）+ `evolution_compare.py` + 全量电池。

## 3. 为什么这一片没落地

修法本身小，但**没有门控就不能改**（M893 的教训），而门控要动
`evolution_compare.py` 的档与端口 dump 的锚定 —— 两件事必须一起做完才算一片。
这一轮的时间用在了 M906 的两次复现/回退（那条更贵、也更基础），所以这条账先量到
这里、写清楚，下一片直接照 §2 做。

## 4. 顺带记下的

* 恭贺页打完之后的**等待光标**：每 9 帧 29 px 的闪（与 M853 那颗 Ⓐ 同一个钟），
  门控窗口末尾会碰到它 —— 照 `field_page` 的做法 dock 那一格，或把窗口收在它之前。
* 这一片的读数也把 `evolution_compare.py` 的 `closing` 档（ROM_CLOSING = 24000）
  解释清楚了：那一帧是**打完停住**的恭贺页（只有光标在动），所以它一直 0 px 是对的。
