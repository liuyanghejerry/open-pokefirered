# M475 — 蛋的摘要页（`isEgg` 分支）

摘要页对未孵化的蛋有一整套自己的呈现（原作 `PokeSum_PrintTrainerMemo_Egg`、
`PrintInfoPage` 的蛋分支、`IsPageFlipInput` 对蛋直接返回 FALSE）：

| 位置 | 蛋的呈现 | 出处 |
|---|---|---|
| 等级/昵称行 | `No data` | `PrintMonLevelNickOnWindow2(gText_PokeSum_NoData)` |
| 操作条 | `{A_BUTTON}CANCEL`（没有左右翻页提示） | `gText_PokeSum_Controls_Cancel` |
| 右栏（窗口 (7,45)） | 孵化提示按剩余周期分四档（≤5 / ≤10 / ≤40 / 其余） | `sEggHatchTimeTexts[]`，阈值写在 `PrintInfoPage` |
| 底部备忘 | 蛋的来历（`An odd POKéMON EGG found by the DAY-CARE couple.`） | `sEggOriginTexts[]` |
| 立绘 | **通用蛋图**（`MON_DATA_SPECIES_OR_EGG`），不是孵出的种族 | `PokeSum_CreateMonPicSprite` |
| 翻页 | 完全不可（左右都不响应） | `IsPageFlipInput` |
| 整个摘要 | 只有 INFO 一页 | 同上 |

## 做了什么

1. `PageText` 增 `is_egg` + `egg_cycles_left`（本端口蛋的剩余周期就是 `Mon::egg_steps`——
   原作把剩余周期存在蛋的 friendship 字段里，这里用引擎自己的字段）；
2. `draw_lvl_nick` 的蛋分支印 `No data`；`draw_controls` 的蛋分支只画 `{A_BUTTON}CANCEL`
   （右对齐到窗口 x 0x54，起点 198）；
3. `draw_values` 的 INFO 页蛋分支：右栏 (167,61) 起三行孵化提示（14px 行距）、底部 (8,115)
   两行来历；
4. 蛋的立绘用 `front_for("EGG", …)`（`IconDb` 里本来就有蛋的前图）；
5. `MenuState::Summary` 里蛋的 LEFT/RIGHT 直接忽略。

## 测试

- `summary::the_egg_page_prints_its_own_lines`：两个极端的孵化档位渲染出的右栏整块像素不同、
  `No data` 有墨迹、操作条左半是纯蓝（没有 PAGE 键帽）；
- `game::an_egg_summary_stays_on_its_own_page`：队伍里放一只蛋 → 摘要页 → 按 RIGHT 等 40 帧
  仍在 INFO 页，且渲染出 `No data`。

## 电池

- `cargo test` **736 全绿**（app 572 + data 164，4 ignored）；
- visual oracle **十六场景全部 pass**（15×0px + flip 0.068%）、校准 3/3。

## 已知缺口（下一刀）

- [ ] 蛋页同样**没有 ROM 侧 oracle 帧**（ROM 要走到有蛋的存档）；来历文本目前只做了
      DAY-CARE 那一档（`sEggOriginTexts` 另外六档是交换/旅人/SPA 等来源，本端口还没有这些来源）。
- [ ] 蛋的 `METLOC_SPECIAL_EGG` 出身数据（M457 记档的缺口）；孵化时的演出（蛋壳动画）。
- [ ] 前进第 9 帧 26px；EXP 条右半晚一帧；MOVES_INFO 翻页分支；item 差分 ROM 侧逐帧参考。
