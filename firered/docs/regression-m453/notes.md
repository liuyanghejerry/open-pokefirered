# M453（进行中）— 摘要页 INFO：抽图 + 场景，渲染才起步

M452 的动作窗里 SUMMARY 行还是占位。本轮开了摘要页（`src/pokemon_summary_screen.c`，
INFO 页）这条线，先把**素材与场景**立起来，渲染只做到"页面自己的 tilemap 背景"。

## 已完成

- **抽图**：`extract_summary` → `assets/summary/`：`bg_tiles.bin`（16x32 瓦片 4bpp）、
  `bg_pal.bin`（7 个 bank × 16 色，tilemap 的 bank 位要用）、`page_info_map.bin`
  （`gSummaryScreen_PageInfo_Tilemap`，32x20）、`hp_bar.bin`/`exp_bar.bin`（96x8 填充条）
  与 `bar_pal.bin`；数据层 `firered-data/src/summary.rs`（含 entry 解析与一个测试）。
- **状态**：`MenuState::Summary`（B/START 退回队伍页）；动作窗的 SUMMARY 行改为进入它。
- **渲染**：`firered-app/src/summary.rs::draw_background` —— 按 `page_info_map` 把 30x20
  格（tile 索引 + h/v 翻转 + bank）铺出来；`draw` 现在只有背景。
- **场景**：第 12 个 `summary_info`（ROM 驱动 = `field_party_menu` 的 + 一次 A；Rust 同样）。

## 现状

ROM 抓拍（`screens/rom_summary_info.png`）里 INFO 页是：顶部 "POKéMON INFO" 头 + 右侧
No./NAME/TYPE/OT/IDNo/ITEM 六行数值、左侧大立绘 + 训练家备忘（"RASH nature. / Met in
PALLET TOWN at Lv 5."）、Lv/名字/HP/两页签。我们目前只有 tilemap 背景，
场景差 **99.97%（offset [-6,0]）**——即页面底图都对不上，说明 tilemap/BG 的映射还有错
（tile 尺寸、bank、或屏幕窗口的起点），下一步先把这个对上，再补立绘/数值/经验条。

## 下一刀

1. 先对背景：30x20 的窗口起点与 bank（offset -6 提示可能是横向 6px 的窗口偏移）、
   tile 数据的排布；
2. 再补：宝可梦立绘（64x64 正面图，已在前面的里程碑抽过）、名字/等级/性别、
   六行数值文本、HP/EXP 条、页签；
3. 场景进门槛后归档 + 写进 PROGRESS。
