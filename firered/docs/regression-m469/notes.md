# M469 — 后退翻页的页名早一帧（flip 172 → 26px）

M468 之后 `summary_flip` 剩下的最大零头是**后退翻页第 24 帧（翻页计数 5）的 172px**：
ROM 的 `Task_FlipPages_FromInfo` 把页名与操作条**分两个 case** 打印（前进是同帧），
所以这一帧 ROM 的板上已经是新页名、操作条还是旧的。

实现：`draw_flip` 的 `HoldOld` 分支在 `back && frame == 5` 时补上
`draw_page_name(to)` + `draw_page_tabs(from)`——**先页名后进度条**，因为进度块最左十列
带着板子自己的圆头，晚画才不会被页名的底色盖掉（第一次只画页名，残留 44px）。

结果：**172 → 0**，`summary_flip` 的最差帧回到前进第 9 帧的 **26px（0.068%）**。

## 电池

- visual oracle **十六场景全部 pass**（15×0px + flip 0.068%）、校准 3/3；
- `cargo test` **729 全绿**（app 565 + data 164，4 ignored）。

## 已知缺口（下一刀）

- [ ] 前进第 9 帧 26px：ROM 那一帧只摆 HP 条的两片、且带的是"未打印"的美术，本端口照
      定型美术画整两片。
- [ ] EXP 条填充右半晚一帧（已记 `SCENE_EXCLUDE`）。
- [ ] 进/出 MOVES_INFO 的翻页分支；选招/遗忘模式（`PSS_MODE_SELECT_MOVE`/`FORGET_MOVE`）；
      item 差分的 ROM 侧逐帧参考；蛋页与蛋的遇见数据。
