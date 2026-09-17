# M615 — 性别页进 oracle（第 27 个场景，6 px）

M612–M614 的性别页对齐现在有回归网了，手法沿用 M606/M613 两轮验证过的那套。

## 一、ROM 侧：setup drive 多存一份

`rom_setup_states` 的 146 轮里，**第 57 轮**是性别问题（BOY/GIRL 窗口已出、消息已印完）。
这是用「savestate 扫掠」定的：按 setup drive 的原样跑一遍（`hold A 4; wait 40` × 146），
在 i=48..70 每轮多存一份 `save`（不耗帧），再逐个 `load + wait 4 + shot`，找第一个窗口
白色 (146,74)=(255,255,255) 出现的 —— 就是 i57。

场景脚本与 `intro_gender`/`intro_oak` 同款：`load` + `wait 30` + `shot`（一页静态画面）。

## 二、端口侧：只在该页之前按 A

- 页号 11 之前：`g.d.press("a")` + `step 4`（打字机被 A 加速，正好快进）。
- 到页 11 之后**停手**：这一页的 A 是「回答」，会把页面翻过去 —— 改为等
  `shown` 连续 8 帧不变（消息无 `\p`，一印完就稳定），再抓一张。

## 三、结果

`[compare] intro_gender: 0.0156% (6px) offset=[0,0] bbox=[145,75,151,85] -> pass`

那 6 px 就是 ▶ 光标影子最后一两格的细节（M614 把 2668 px 收到 6 px 时留下的同几格），
不影响判定（阈值 0.5%）。

全电池 27 场景：0 px 的仍是 23 个（外加 `intro_gender` 6 px、`summary_flip` 26 px，
两条招式动画照旧 needs_review）。
