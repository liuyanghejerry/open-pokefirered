# M454 — 摘要页 SKILLS 页 + 第 13 个场景

M453 把摘要页的 INFO 页做到 1px。本轮接着做**第二页 SKILLS**（`src/pokemon_summary_screen.c`），
并开第 13 个 oracle 场景 `summary_skills` 钉住它；同时补上摘要页的**翻页输入**。

## 页面构成（`sWindowTemplates_Skills` / `PrintSkillsPage`）

| 块 | 位置 | 依据 |
|---|---|---|
| 页面底图 | 整屏 | `gSummaryScreen_PageSkills_Tilemap`（`page_skills.bin`） |
| 页名牌 | (0,0) 13x2 | 名字换成 `gText_PokeSum_PageName_PokemonSkills` = "POKéMON SKILLS" |
| 控制条 | (152,0) | SKILLS 页印 `gText_PokeSum_Controls_Page` = **"{DPAD_LEFTRIGHT}PAGE"**（宽 8+20 = 28 → 起点 152+84-28 = 208） |
| 页进度条 | BG3 列 13..18 | `PokeSum_DrawPageProgressTiles` 的 PSS_PAGE_SKILLS 分支：上行 **49,1,17,16,18,21**、下行 **65,19,33,32,34,37**（同一块 345 里另六个走向） |
| 右栏数值 | 窗口 (160,16) 10x14 | 窗口内 x 14/50、y 4/22/35/48/61/74/87/100：HP "22/22"、五项能力、EXP、距下一级，按 `GetNumberRightAlign63/27`（63 或 27 − 每字 6px）右对齐 |
| "EXP. POINTS"框 | 窗口 (48,96) 14x4 | 两个标签在窗口 (26,7)/(26,20)（`PokeSum_PrintExpPoints_NextLv`），即屏上 (74,103)/(74,116) |
| 能力行 | 窗口 (8,128) 29x4 | `PokeSum_PrintAbilityNameAndDesc`：名字在窗口 (66,1)、说明在 (2,15)，即屏上 (74,129)/(10,143) |
| HP 条 | 9 个 8x8 精灵，中心 172+8i, y36 | `CreateHpBarObjs`/`UpdateHpBarObjs`：精灵中心 → 图在 (168,32)..(239,39)；0/1 号是 **"HP" 标签**两块、2..7 号是填充（8 = 满、0..7 部分）、8 号是药丸右缘；三档调色板（>1/2 绿、>1/5 黄、否则红） |
| EXP 条 | 11 个 8x8 精灵，中心 156+8i, y132 | `CreateExpBarObjs`/`UpdateExpBarObjs`：图在 (152,128)..(239,135)；0/1 号左端、10 号右端，2..9 号按**当前等级段内**的经验填充 |

## 素材

`extract_summary` 新增：

- `page_skills_map.bin`（`gSummaryScreen_PageSkills_Tilemap`）；
- `page_progress_skills.bin`（页进度条的 SKILLS 走向；同一套 tile 块的两组列名）；
- `hp_bar.bin` / `exp_bar.bin` 改成**索引条**（每像素一个字节、按 8x8 tile 排列）——
  HP 条要在三档调色板下重画，颜色不能烘进图里（上一版按 RGBA 烘死，且是**行主序**，
  与精灵的 tile 编号不是一回事，本轮一并修正）；
- `bar_shades.bin`（三档调色板：`exp_bar.gbapal` + `hp_bar_yellow.gbapal` + `hp_bar_red.gbapal`）；
- `ability_text.json`（`gAbilityNames`/`gAbilityDescriptionPointers`，78 条：由
  `[ABILITY_X] = sXDescription` 与字符串表拼出，键是 `pokedex.json` 里的名字）。

## 渲染

`summary.rs` 拆出 `Page{Info,Skills}`：底图/页名/控制条/进度条都按页取，`draw` 再按页画
各自的字段；新增 `draw_skills_values`、`draw_skills_exp_labels`、`draw_ability_line`、
`draw_skills_hp_bar`、`draw_skills_exp_bar`、`blit_bar_tile`。`battle.rs` 的
`MenuState::Summary` 带 `summary_page`（LEFT/RIGHT 切页；ROM 的 240px BG hofs 平移动画
还没做，见下）。

## 对帧过程（1123 → 2px）

1. 首跑 1123px：两条 bar 全白（`hp_bar.bin` 抽成了行主序，渲染按 tile 读 → 全错位）
   → 改抽图为 tile 序，**1123 → 350px**；
2. 350px：右栏数值全错——ROM 的能力是 12/11/13/10/14，我们的 IV `[31,0,0,0,0,9]`
   （M453 为凑 RASH 选的）把攻击等项压到 0 IV。按 ROM 显示值反解 IV 区间
   （Lv6：HP 22→[22,31]、ATK 12→[13,29]、DEF 11→[14,30]、SPE 14→[17,31]、
   RASH 的 SpA 13→[4,19]、SpD 10→[17,31]），再筛 `personality % 25 == 19`、
   非闪光（OT 11291）、公 → 取 **`[22,13,14,20,6,22]`**；
   EXP 也按 ROM 帧读出来是 **205**（等级段起点 179 + 教程战赚的 26），走新加的
   `give_pokemon` 的 `exp` 参数注入 → **350 → 35px**；
3. 35px：EXP 条多填了一格——`UpdateExpBarObjs` 用的是**等级段内**的经验
   （`exp - table[level]` 对 `table[level+1] - table[level]`），我一开始拿"距下一级"
   当分母还错用了取模 → 改成 `exp_in_level`/`exp_band` → **2px**。

**剩 2px**：`(0,159)`（所有场景都有的那个底色像素）与 `(25,98)`（ROM 在左半页下边框那行
里有一个 (120,128,144) 的浅色像素，像是某个精灵的边缘）。都不影响 0.5% 门槛，记档待查。

## 结果（`/tmp/m454-vo`）

| 场景 | diff |
|---|---|
| bedroom / house_1f / pallet_outdoor / battle_intro / battle_oaks_lab_rival / battle_sendout / menu_start / bag_open | **0px** |
| summary_info | 1px |
| battle_moves | 4px |
| **summary_skills（新）** | **2px（0.0052%）** |
| field_party | 114px |
| field_party_menu | 89px |

校准 `calibration_ok: true` ✓；内容回归 **11/11** ✓；playthrough **m01–m05** ✓；
`cargo test` **723 全绿**（app 559 + data 164）。

## 未做

- **翻页动画**：ROM 的 `PokeSum_FlipPages` 把当前页按 240px 的 BG hofs 平移出去、
  新页推入（还有 `PokeSum_UpdateBgPriorityForPageFlip` 的层优先级调整与翻页音效）；
  本移植直接换页（记档）。
- **MOVES 页**（`page_moves.bin` + 4 个招式槽、PP、`PokeSum_PrintSelectedMoveStats`、
  招式选择/交换/遗忘三种模式）与 `page_moves_info`、`page_egg` 两张底图。
- 引擎自身流程仍不写 `ot_name`/`met_place`/`met_level`/`exp`（摘要页要显示的数据目前由
  调试通道注入；赠予/收服该写 MON_DATA_* 那一套，另开）。
