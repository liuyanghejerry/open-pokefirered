# M455 — 摘要页 KNOWN MOVES 页（第三个页面）+ 第 14 个场景

M454 补齐 SKILLS 页之后，本轮做摘要屏的**第三页 KNOWN MOVES**，开第 14 个 oracle 场景
`summary_moves`（ROM 驱动 = INFO 的 + 两次 RIGHT）。摘要页三页现在都能走。

## 页面构成

| 块 | 依据 |
|---|---|
| 底图 | `gSummaryScreen_PageMoves_Tilemap`（`page_moves.bin`，**32x32** 条目——比另两页大，为翻页留的） |
| 页名牌 | `gText_PokeSum_PageName_KnownMoves` = "KNOWN MOVES" |
| 控制条 | `gText_PokeSum_Controls_PageDetail` = **"{DPAD_LEFT}PAGE {A_BUTTON}DETAIL"}**：8+20+5+8+**28** = 69（"DETAIL" 比 "CANCEL" 窄 2px：T/I 是 4px 字形）→ 起点 152+84−69 = **167**；图标是 **DPAD_LEFT**（红点在左臂） |
| 页进度条 | PSS_PAGE_MOVES 的另一组列名：上行 **49,1,49,1,17,48**、下行 **65,19,65,19,33,64**（第三枚圆片是亮的） |
| 招式行 | `GetMoveNamePrinterYpos(i) = i*28+5` / `GetMovePpPrinterYpos(i) = i*28+16`：类型彩片在 (123, 21+28i)（窗口 5）、名字在 (163, 21+28i)、"PP" 在 196、"35" 右对齐到 206、"/" 在 218、"35" 右对齐到 224 |
| 招式文字色 | `sPrintMoveTextColors`：满 PP 用调色板 8 的 7/8（深灰 (32,32,32) + 浅灰 (222,222,222)），≤1/2 变黄（1/2）、≤1/4 变橙（3/4）、0 变红（5/6） |
| "PP" 字样 | `gText_PokeSum_PP` = **`{PP}`** = F9 06 = 字库的 **0x106 连字字形**（和 Lv 的 0x105 同类），新增 `font::PP_GLYPH` |
| 空槽 | 名字是 `gText_PokeSum_OneHyphen` = "-"，PP 那一行 ROM 帧上是 **"PP--"**（(196, 204)） |

左半页：**这一页的底图只有右半张**（左半的 map 条目全是 0 = 透明），ROM 上左半
y100..159 是**两色淡紫交错的一行一色**（(206,173,239)/(231,206,255)）——那是屏上另一层
（低层背景）露出来的，本移植按帧实测直接铺出来（docs/regression-m455）。左半图上
y16..99 仍是立绘框，y0..15 是页名牌。

## 对帧（首跑 25004px → 12px）

1. 首跑前先按帧把布局量准：控制条 2px 差（"DETAIL" 的宽度）、空槽的 "PP--"、左半的打底；
2. 修正后 **494px → 12px**；顺带把 `draw_background` 改成**跳过颜色 0**（BG 的颜色 0 是
   透明，低层露出来才对——之前会画成调色板的 0 号色）。

**剩 12px**：
- 空槽的 "--" 差 5px：ROM 的 '-' 字形体宽 6px、步进 7px，我们字库的 0xAE 是 5px 体宽、
  步进 6px（decomp 的 charmap 把 '-' 指到 0xAE，两边对不上；形状级差异，记档）；
- `(0,99)` 与 `(119,159)` 两个单像素（前者是立绘框左下角、后者是左半打底的右边缘），
  与 M453/M454 记的 `(0,159)` 同类。

## 结果（`/tmp/m455-vo`）

| 场景 | diff |
|---|---|
| bedroom / house_1f / pallet_outdoor / battle_intro / battle_oaks_lab_rival / battle_sendout / menu_start / bag_open | **0px** |
| summary_info | 1px |
| summary_skills | 2px |
| **summary_moves（新）** | **12px（0.031%）** |
| battle_moves | 4px |
| field_party | 114px |
| field_party_menu | 89px |

校准 `calibration_ok: true` ✓；内容回归 **11/11** ✓；playthrough **m01–m05** ✓；
`cargo test` **723 全绿**（app 559 + data 164）。

## 未做

- **翻页动画**（`PokeSum_FlipPages` 的 240px BG hofs 平移 + 层优先级调整 + 音效）仍然
  是直接换页；
- **MOVES_INFO 模式**（`PSS_MODE_SELECT_MOVE`/`PSS_MODE_FORGET_MOVE`：招式选择光标、
  `PokeSum_PrintSelectedMoveStats` 的威力/命中/描述、`page_moves_info.bin`）；以及
  `page_egg.bin`（蛋的页面）；
- 左半打底的那两层背景（BG1/BG2）还没有按层建模，是按帧铺的常量；
- 引擎自身流程仍不写 `ot_name`/`met_place`/`met_level`/`exp`（调试通道注入）。
