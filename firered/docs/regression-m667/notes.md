# M667 — POKéDEX 的 NUMERICAL MODE 列表页：侦察

表页（M659）的 NUMERICAL MODE 这一行现在打开的是端口自建的"已捕获列表"，不是
原作的列表页。这轮先把真机帧、版面参数与行内容规则固定下来。

## 一、真机帧

`tools/mgba/dex_list_probe.lua`：从 `pallet_outdoor.ss1` 给旗标 + 10 只
seen/caught 位 → START → A（图鉴表页）→ A（NUMERICAL MODE）→ 每帧截图 40 帧
（白色淡入 + 滚动箭头闪烁）→ 再等 60 帧的稳定帧。

成品帧内容（稳定帧）：

```
POKéMON LIST                        ← 顶部横幅，居中（窗口 0，palette 15）
▶No001 ◓ BULBASAUR  [GRASS][POISON]
 No002 ◓ IVYSAUR    [GRASS][POISON]
 No003 ◓ VENUSAUR   [GRASS][POISON]
 No004 -----
 …                                   ← 未见过的只印编号 + 破折号
#PICK #OK #CANCEL                   ← 底部横幅（gText_PickOKExit）
                                    右下角还有红色滚动箭头（闪烁）
```

## 二、版面（源码）

| 元素 | 参数 |
|---|---|
| 列表窗口 | `sWindowTemplate_OrderedListMenu`（src/pokedex_screen.c:499）：bg1、tile **(2,2)**、**23×16**、palette **0**（= kanto dex 调色板，与表页同一套槽位） |
| 列表模板 | `sListMenuTemplate_OrderedListMenu`（:509）：`maxShowed 9`、`item_X 56`、`cursor_X 4`、`upText_Y 2`、`header_X 0`、`cursorPal 1`/`cursorShadowPal 3`、`fontId FONT_NORMAL`、`scrollMultiple 1` |
| 行内容 | `ItemPrintFunc_OrderedListMenu`（:1548）：`DexScreen_PrintMonDexNo(..., FONT_SMALL, species, 12, y)` 印 `No001`；**已捕获**时再 `BlitMenuInfoIcon` 球标（x 0x28）与属性图标（type1 在 0x78、type2 在 0x98，两者不同才印）——坐标都是相对窗口的 |
| 名字 | ListMenu 自己印（`item_X 56`），字符串是 `gSpeciesNames` |
| 顶部/底部 | `gText_PokemonListNoColor`（居中）与 `gText_PickOKExit`（右对齐到 236） |
| 进场 | `BeginNormalPaletteFade(~0x8000, 0, 16, 0, **RGB_WHITEALPHA**)`——从**白**淡入 16 帧（表页是从白淡入的那个状态机） |
| 滚动箭头 | `DexScreen_CreateDexOrderScrollArrows`（同表页的 AddScrollIndicatorArrowPair，右侧 (200,19)/(200,141)） |
| 图标素材 | 球标 `graphics/pokedex/caught_marker.4bpp`（`sDexScreen_CaughtIcon`）；属性图标 = `sMenuInfoIcons`（list_menu.c:52，`BlitMenuInfoIcon`） |

## 三、真机帧上量到的行

x 24..200 的暗色墨迹带（稳定帧）：**20-28、34-42、48-56、64-70、78-84、92-98、
106-112、120-126、134-140** —— 步距 **14 px**（与表页一致），首行墨迹在 20；
窗口在 tile (2,2) → cell 顶 16+2=18，FONT_NORMAL 的墨顶偏 2~3 px，与表页同一套。

## 四、下一步（实现）

1. 素材：`caught_marker`（4bpp ✓ 已有 PNG）+ 属性图标（`sMenuInfoIcons` 的 32×12 条，
   `graphics/interface/` 里的类型图标，另需 palette 槽 —— 端口在做招式菜单时可能
   已经抽过，先看 `battle_gen` / `menu_info_icon` 之类）；
2. 渲染：列表窗口（tile (2,2)、23×16、palette 0）+ 9 行（步距 14、`item_X 56`、
   `cursor_X 4` 的 ▶）+ 行内的 `No001`（FONT_SMALL）/球标/名字/属性图标 +
   顶部 `POKéMON LIST`（居中）+ 底部 `#PICK #OK #CANCEL`（右对齐 236）+
   右侧滚动箭头；
3. 数据：列表项 = 图鉴序（Kanto 1..151）的物种 + seen/caught 位
   （`DexScreen_InitListMenuForOrderedList` 填 `itemId = species | seen<<16 | caught<<17`），
   未捕获的行只印编号与破折号；
4. 用 `--screenshot` 与本节真机帧逐像素对比（同 M659/M661 的流程），随后进 oracle 电池。

## 五、本轮产物

- `tools/mgba/dex_list_probe.lua`（真机抓帧 + BG dump）
- 本笔记

## 六、实现（NUMERICAL MODE 换成真列表页）

上一节那 4 条按序落地，真机帧逐像素收敛：

| 阶段 | 差异像素 | 原因 |
|---|---|---|
| 初版 | 492 | 球标用错调色板、`No` 用两个字母而不是连字 |
| 球标改用 `dex_caught_pokeball.pal` | 156 | `src/graphics.c:1140-1142`：`gMenuInfoElements1_Pal` 是球标、`gMenuInfoElements2_Pal` 才是属性片 |
| `{NO}` 连字（charmap `NO` = 0x08 → 小字体 0x108 字形） | 48 | 用 `firered_data::NO_GLYPH` + 新的 `draw_small_glyph` |
| 剩余 48 px | — | **全部**在 tile (24..25,17..19) = x192..208,y136..160，即右下角滚动箭头的闪烁相位（oracle 会 dock 掉） |

要点：

- **素材**：`convert.py::extract_summary` 新增 `assets/summary/caught_icon.bin`（12×12 RGBA，
  覆盖 `sDexScreen_CaughtIcon` 的 3 个 tile），`firered-data::summary::caught_icon()` +
  `CAUGHT_ICON_W/H` 暴露给渲染侧；
- **渲染**：`battle.rs::draw_dex_numerical_list`（表页同一套背景 + 列表窗口 tile (2,2)/
  23×16/palette 0）：行 = `{NO}` 连字在 x28、三位数在 x37、球标 x56、名字（`item_X 56`
  相对窗口）在 x72、属性片 x136/x168（两属性同型只画一个）；未见过的印 `-----` 且不画球标；
  顶部 `POKéMON LIST` 居中、底部 `{DPAD_UPDOWN}PICK {A_BUTTON}OK {B_BUTTON}CANCEL`
  右对齐 236（复用 `draw_keypad_icon`）；滚动箭头 up 当 `first > 0`、down 当
  `first + 9 < 151`；
- **数据**：行是 Kanto 图鉴序 1..151，物种名取 `species_names()` 的 `n` 项
  （第 0 项是 NONE 占位，即 `names[row + 1]`），A 只在 `dex_seen` 含该物种时进详情页
  （原作 `itemId >> 16 & 1` 是 seen 位）；为此 `StartMenu::update` 多了
  `dex_seen: &[String]` 参数；
- **夹具**：`main.rs --dex-list`（在 `--dex` 基础上再按一次 A 进列表，等 120 帧）；
- **测试**：`the_dex_numerical_list_draws_the_rom_rows` 按真机帧取样断言（含"未见过的行
  不画球标"——扫整个球标槽而不是一个像素，因为窗口底色是逐帧交替的抖动填充）。

## 七、仍开放的

- 列表的滚动时序（原作 `scrollMultiple 1` / `itemsAbove`）未逐帧核对，现按表页的
  "光标越界滚一行"实现；
- 详情页仍是端口自建（原作 mon page 未做）；
- 表页其余行（栖息地子页 / A-Z / TYPE / LIGHTEST / SMALLEST）未做。
