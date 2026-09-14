# M456 — 摘要页「选中招式」页（MOVES_INFO）+ 第 15 个场景

M455 把 KNOWN MOVES 页做完之后，本轮做**在那一页按 A 进去的"选中招式"页**
（`PSS_PAGE_MOVES_INFO`），并开第 15 个 oracle 场景 `summary_moves_info`。首跑 32795px，
对到 **10px**。

## 页面构成

| 块 | 依据 |
|---|---|
| 底图 | **两张叠着**：`page_moves`（右半：绿面板 + 四个招式行，ROM 把这张留在另一层）+ `page_moves_info`（左下的 POWER/ACCURACY/EFFECT 盒子，map 的行 6..19、列 0..15） |
| 页名牌 | 仍是 "KNOWN MOVES"；页进度条换成 `PSS_PAGE_MOVES_INFO`（非 select 模式）的列名：上行 49,1,49,1,**50,48**、下行 65,19,65,19,**66,64** |
| 控制条 | `gText_PokeSum_Controls_PickSwitch` = "{DPAD_UPDOWN}PICK {A_BUTTON}SWITCH"：8+PICK(19)+空格(5)+8+SWITCH(28) = **68px** → 起点 **168** |
| 左半页 | 立绘**换成精灵小图标**（`PokeSum_CreateMonIconSprite`：`CreateMonIcon` 中心 (24,32) → 图在 (8,16) 的 32x32），大立绘与球标隐藏；面板底色变成**平的淡紫**（没有白扫描线、没有内斜角）；**不印 Lv**（`PrintMonLevelNickOnWindow2` 在 MOVES_INFO 只印昵称） |
| 属性彩片 | 窗口 6 = (48,32) 9x2，`BlitMenuInfoIcon` 在 (0,3) → 屏上 **(48,35)** 的 32x12 彩片 |
| 招式光标 | `CreateMoveSelectionCursorObjs`：两块 **64x32** 的红色框（`move_selection_cursor_left/right.png` 的第 0 帧），精灵中心 (152, pos*28+34)/(216, ...) → 图在 **(120, pos*28+18)** 与 (184, ...) |
| 第五行 | `PrintMovesPage` 在非 select 模式印 `gFameCheckerText_Cancel` 在窗口 (3, 117) → 屏上 **(163, 133)**，用**招式那套灰**（(32,32,32)/(222,222,222)），不是右栏的墨色 |
| 盒子数值 | `PokeSum_PrintSelectedMoveStats` 打在窗口 4 = (0,56)：威力 (57, 57)、命中 (57, 71)（都是 3 字符右对齐字段）、描述 (7, 98)，描述按 FONT_NORMAL 的 14px 行距换行 |
| 输入 | MOVES 页 A → MOVES_INFO；UP/DOWN 在**非空槽**之间移动光标；B 退回 MOVES |

## 素材

`extract_summary` 新增：`page_moves_info_map.bin`、`move_cursor_{left,right}.bin`
（各 64x32 RGBA，索引 0 透明）、`move_text.json`（`gMoveDescriptionPointers`，354 条招式
描述，C 源的 `\n` 已转成真换行）、`page_progress_moves_info.bin`。

## 对帧过程（32795 → 10px）

1. 首跑 32795px 的元凶是**没清屏**：M455 把 `draw_background` 改成"跳过颜色 0"之后，
   透明处会留着**上一帧**的内容（我们的帧缓冲是复用的）→ 现在 `summary::draw` 先
   `fb.clear(洋红)`（GBA 的 backdrop 就是调色板 0 的颜色 0，也就是表里标透明的洋红）；
2. MOVES_INFO 的底图是**两张叠着**（右半沿用 KNOWN MOVES 的、左下的盒子是自己的），
   且盒子要**画在立绘面板之上**（ROM 里是窗口）→ 32795 → 7309；
3. 控制条起点 165 → **168**（PICK/SWITCH 的 I/T 是 4px 字形，整串 68px）→ 715；
4. CANCEL 的墨色换成招式灰、淡紫面板不画内斜角 → 99；
5. MOVES_INFO **不印 Lv**（只印昵称）→ **10px**。

**剩 10px**：两个空槽的 "PP--"（各 5px）——M455 记过的同一件事：ROM 的 '-' 字形体宽
6px、步进 7px，我们字库的 0xAE 是 5px/6px（decomp 的 charmap 把 '-' 指到 0xAE，形状级差异）。

## 结果（`/tmp/m456-vo`）

| 场景 | diff |
|---|---|
| bedroom / house_1f / pallet_outdoor / battle_intro / battle_oaks_lab_rival / battle_sendout / menu_start / bag_open | **0px** |
| summary_info | 1px |
| summary_skills | 2px |
| battle_moves | 4px |
| **summary_moves_info（新）** | **10px（0.026%）** |
| summary_moves | 12px |
| field_party | 114px |
| field_party_menu | 89px |

校准 `calibration_ok: true` ✓；内容回归 **11/11** ✓；playthrough **m01–m05** ✓；
`cargo test` **723 全绿**（app 559 + data 164）。

## 未做

- **翻页动画**（`PokeSum_FlipPages` 的 240px BG hofs 平移 + 层优先级 + 音效）仍是直接换页；
- **选招模式**（`PSS_MODE_SELECT_MOVE` / `PSS_MODE_FORGET_MOVE`：第 5 个「招式槽」、
  A 拿起/B 交换/遗忘、`SwapMonMoveSlots`）与 `page_egg.bin`；
- 左半打底的两层背景（BG1/BG2）仍按帧铺常量，没有按层建模。
