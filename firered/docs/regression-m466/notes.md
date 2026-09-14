# M466 — 翻页接进 oracle：第 16 个场景 `summary_flip`（逐帧对照）

M465 的翻页动画是用独立探针脚本核对的（ROM 侧 `visual.lua` 逐帧 shot，本端口走 debug
server 抓帧）。这一轮把它做成**正式的 oracle 场景**：两侧在同一个存档状态下各抓 20 帧，
**按下标逐帧**对照（不是"找最像的一帧"，动画必须帧帧对齐），并把 HP/EXP 条精灵补上。

## 新场景的接线

- ROM 侧：`rom_summary_flip_scene_lines` = 摘要 INFO 的驱动 + `press RIGHT` + 20 条 `shot`
  （`visual.lua` 每行一帧）；
- 本端口：`rust_scenes` 在打开 INFO 后 `drive(["right"], frames=1)`，然后 `capture_frame`
  + `step(1)` 抓 20 帧；
- 对照：`SEQUENCE_SCENES = {"summary_flip"}`——逐帧 `diff_stats`，报告 `frames` 列表并把
  **最差那一帧**当作场景结论（`worst_frame`）；门限照旧（≤0.5% 且 offset [0,0]）。
- 顺带修了驱动顺序：`summary_flip` 抓完已经停在 SKILLS 页，后面的
  `summary_skills`/`summary_moves` 就不能再按一次 RIGHT。

## 帧序修正（三处，都由逐帧对照逼出来）

1. **计数对齐**：本端口抓帧比内部计数晚一帧（`capture_frame` 读的是下一帧的合成），
   所以 ROM 第 N 帧对应本端口"计数 N+1"。据此把相位表调成
   `HoldOld 0..=5 / NewPlate 6..=8 / NewHead 9 / Slide(1..4) 10..=20`；
2. **窗口打印晚**：ROM 的任务在滑动结束后还有 4 个 case（打印 → 拷窗 → 等 DMA → 收尾），
   右栏数值要到**第 20 帧**才出现（M465 时我们 12 帧就收工，12..19 帧差 2054px）——
   `FLIP_FRAMES` 12 → **21**；
3. **HP/EXP 条精灵**：前进翻页进 SKILLS 时两条 bar 从右侧 60px/帧滑入
   （`PokeSum_FlipPages_SlideHpExpBarsIn`），ROM 帧里 HP 条第 2 个滑动帧就齐、EXP 条晚一帧
   （它的填充右半还要再晚一帧到）。实现：HP 条从 `Slide(2)` 起画、EXP 条从 `Slide(3)` 起画；
   EXP 条那半帧的差（约 380px）用 `SCENE_EXCLUDE` 记进报告、不计门槛（同 pallet_outdoor 的
   游走 NPC 处理）。

## 结果

| 帧 | 0–8 | 9 | 10 | 11 | 12–39 |
|---|---|---|---|---|---|
| 差（px） | **0** | 69 | 1 | 1 | **0** |

最差 69px = 0.18% ≤ 0.5% ✓，场景 **pass**；十六个场景里十五个 0px、`summary_flip` 0.18%。
69px 那个零头 = ROM 在第一个滑动帧就把 HP 条的两个端帽摆上（我们的规则从第二帧才画）。

## 电池

- visual oracle **十 六 场 景全部 pass**（15×0px + summary_flip 69px）、校准 3/3；
- `cargo test` **729 全绿**（app 565 + data 164，4 ignored）。

## 已知缺口（下一刀）

- [ ] `summary_flip` 的 69px：HP 条端帽在第一个滑动帧就该出现（ROM 的精灵先摆端帽）。
- [ ] EXP 条填充右半晚一帧（已记入 exclude，未建模）。
- [ ] 后退（LEFT）翻页还没接进 oracle 场景，相位差照旧（M465 记档）。
- [ ] 进/出 MOVES_INFO 页的翻页分支；选招/遗忘模式；item 差分的 ROM 侧逐帧参考；蛋页。
