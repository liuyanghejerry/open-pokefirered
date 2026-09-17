# M610 — 说明页的转场：整屏调色板淡出/淡入

## 一、ROM 的两个状态

- 按键（A 前进、B 后退，B 在页 1 无效）：`tDelta` 设好后
  `BeginNormalPaletteFade(PALETTES_OBJECTS | 0xDFFF, -1, 0, 16, GetTextWindowPalette(2)[15])`
  —— 整屏调色板（含 OBJ 槽）淡出（oak_speech.c:850/858）。
- `Task_ControlsGuide_ChangePage` 等这次淡出走完，才 `currentPage += tDelta`、
  清掉旧窗口，转 `Task_ControlsGuide_LoadPage`；LoadPage 打印新页并
  `BeginNormalPaletteFade(..., -1, 16, 0, ...)` 淡入（:835）。
- 离开说明段（页 3 按 A）：`ChangePage` 走 `BeginNormalPaletteFade(PALETTES_ALL, 2, 0, 16, 0)`
  → `Task_ControlsGuide_Clear`（清窗、清 BG1 的 (0,2) 30x18、销毁光标、把 BG 调色板 0 的
  15 号设成黑、`tTimer = 32`）→ 皮卡丘 LoadPage1。

## 二、量到的节奏

从真机**页 1 落地**的那段淡入量：16 个单位按**每帧 3** 走完（约 6 帧），
与 `delay = -1` → `deltaY = 3`、`delay = 0` 的算法一致
（`((c5 * (16 - coeff)) >> 4)`）。

端口因此把说明页转场做成 `GuideFlip`：`SWAP = 6`（淡出走完、翻页）、
`IN_END = 12`（淡入走完、交回输入），系数每帧 ±3，走的是与皮卡丘段同一个
`pika_fade`（都是硬件调色板淡入淡出机制）。A 前进、B 后退，页 1 的 B 无效。

**没有量到的**：按下到淡出开始之间是否还有额外延迟。三段探针里两次出现
「按下后 26 帧才开始淡出、且中间画面完全静止」的读数，而另两次同样的按法
完全不触发 —— 这个场景的输入在探针里不稳定（同一 `hold A 4` 在不同上下文
有时生效有时不生效），所以端口按「按下即开始」实现，并把这条记在这里。
不影响稳态页面对齐（页 1/2 仍 0 px）。

## 三、验证

- 单测 `a_guide_page_turn_fades_out_and_in`：淡出 3/6/9/12/15/16、第 7 帧翻页
  （仍是全黑）、随后 13/10/7/4 → 第 12 帧交回输入且系数归零。
- app 全套通过；oracle 全电池 26 场景不回归（说明页不在电池里 —— 端口驱动
  全靠 A 前进，稳态帧由 `/tmp/fd/port_guide.py` 单独比对：页 1/2 0 px）。
