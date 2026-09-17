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
