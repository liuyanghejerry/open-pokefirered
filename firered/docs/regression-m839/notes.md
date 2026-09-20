# M839 — 标题屏启动：先做侦察（还没动实现）

开机链最后一幕在 M836 收尾后，`boot_compare` 的 54 帧全 0。剩下 1465 帧起的 2110 px
残差不是电影，是**标题屏自己的启动过程**：端口在 1458 帧交棒，之后画面保持黑，而 ROM
的标题屏已经开始亮起来。

## ROM 的做法（src/title_screen.c）

`CB2_InitTitleScreen` 只有三拍：

- `case 0`：`SetVBlankCallback(NULL)`、`StartTimer1()`、`ResetTasks/ResetSpriteData/
  FreeAllSpritePalettes/ResetPaletteFade/ResetGpuRegs`，把 VRAM/OAM/PLTT 全部清零，
  再 `InitBgsFromTemplates(0, sBgTemplates, …)`；
- `case 1`：五组调色板/图块/地图装载（BG0 标题 logo、BG1 盒绘、BG2 版权与
  PRESS START、BG3 边框，外加 `LoadSpriteGfxAndPals()`）；
- `case 2`：等 `FreeTempTileDataBuffersIfPossible()` 通过后
  `BlendPalettes(PALETTES_BG, 16, RGB_BLACK)`（**整屏从黑开始**）、
  `CreateTask(Task_TitleScreenMain, 4)` + `Task_TitleScreenTimer`、
  `SetVBlankCallback(VBlankCB)`、`SetMainCallback2(CB2_TitleScreenRun)`、
  `m4aSongNumStart(MUS_TITLE)`。

也就是：标题屏先黑三拍、再从黑淡入（淡入本身在 `Task_TitleScreenMain` 里），
**音乐是 `MUS_TITLE`**（端口已有这个常量与曲子）。

## 端口这一侧

- `crates/firered-app/src/title.rs` 的标题屏是"直接亮"的，没有启动三拍，也没有从黑淡入；
  `scripts/title_compare.py` 比对的是 ROM 第 2200 帧那个**已经安定**的标题画面，
  所以这个启动阶段一直没有被验收覆盖。
- `title_compare.py` 需要 `--reference`（默认指向 `/tmp/vo-shots/tt_0600.png`）。本轮
  试跑时该文件不存在（默认路径下的 vo-shots 目录不在了），mGBA 侧直接非零退出——
  下一轮跑之前要先给 `--reference` 或补上那张参考图。

## 淡入本身：`SetTitleScreenScene_FadeIn` 的十拍

`Task_TitleScreenMain` 的启动场景是 `TITLESCREENSCENE_FADEIN`，即
`SetTitleScreenScene_FadeIn`，它自己的 `tState` 有十拍（`data[2]` 是它的小计时器）：

| 拍 | 内容 |
|---|---|
| 0–1 | 空转；`data[2] > 10` 时把 **BG 槽 13**（盒绘精灵调色板）`TintPalette_GrayScale2` 后 `BeginNormalPaletteFade(1 << 13, 9, 16, 0, RGB_BLACK)`（delay 9 → 从黑淡入得很慢）|
| 2 | 等这次淡入结束 |
| 3–4 | 等 36 帧 → `CreateTask(Task_TitleScreen_SlideWin0, 3)` + `BlendPalettesGradually(1 << 13, -4, 1, 16, RGB(30,30,31))`（一档 4 帧，一个来回）|
| 5–6 | 再等 20 帧 + 第二次来回 |
| 7–8 | 再等 20 帧 + `BlendPalettesGradually(1 << 13, -3, 0, 16, RGB(30,30,31))`（一档 3 帧）：到位后建一个空精灵、`BlendPalettes` + `BeginNormalPaletteFade`（delay 1）淡入整个背景、`ShowBg(0)`、把盒绘调色板换回原色、再起一次 `BlendPalettesGradually(1 << 13, 1, 15, 0, …)` |
| 9 | 等两条渐变都结束 → `SetTitleScreenScene(data, TITLESCREENSCENE_RUN)`（进入常规标题画面）|

也就是说标题屏的"亮起来"是**盒绘（BG 槽 13）先黑白、再分层渐亮**的一段动画，
不是一次简单淡入；`MUS_TITLE` 在 `CB2_InitTitleScreen` 的 case 2 就已经起了。

## 下一轮

1. 给 `title.rs` 补启动三拍：清屏/装载/`BlendPalettes(PALETTES_BG, 16, RGB_BLACK)`
   + 从黑淡入（照 `Task_TitleScreenMain` 的节奏），并在启动时起 `MUS_TITLE`；
2. 把 `scripts/title_compare.py` 的参考图重建（或加一个 `--rom-frames` 让它自己抓），
   再把 1465–1600 的启动帧纳入逐帧比对。
