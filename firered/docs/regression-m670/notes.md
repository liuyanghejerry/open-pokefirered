# M670 — 图鉴表页的其余行：四个特征列表 + 栖息地页

表页（M659）除 NUMERICAL MODE 外的行：A TO Z / TYPE / LIGHTEST / SMALLEST
（`DexScreen_CreateCharacteristicListMenu`）走的是**和列表页同一套版面**，只是
挑法与排序不同；九个栖息地行走的是另一页（`DexScreen_CreateCategoryListGfx`，
2x2 的立绘 + 名字牌 + 页码），本轮先做前四个。

## 一、四个特征列表（已实现，A TO Z 对真机帧 0 px 相位内）

`DexScreen_InitListMenuForOrderedList`（src/pokedex_screen.c:1401-1470）：

| 行 | item id | 顺序表 | 保留哪些 |
|---|---|---|---|
| NUMERICAL MODE | 9 | ——（1..151）| 全部（含未见过）|
| A TO Z MODE | 10 | `gPokedexOrder_Alphabetical` | **见过**的 |
| TYPE MODE | 11 | `gPokedexOrder_Type` | **捕获**的 |
| LIGHTEST MODE | 12 | `gPokedexOrder_Weight` | 捕获的 |
| SMALLEST MODE | 13 | `gPokedexOrder_Height` | 捕获的 |

- 四张顺序表在 `src/data/pokemon/pokedex_orders.h`；三张用 `NATIONAL_DEX_*`
  写、**TYPE 那张用 `SPECIES_*`**，都按 `max_n`（没有全国图鉴时 = 151）过滤；
- 顶栏文字不同：NUMERICAL 是 `gText_PokemonListNoColor`（POKéMON LIST），
  四个特征列表是 `gText_SearchNoColor`（**SEARCH**）；
- 每行内容/滚动/球标/属性片与 NUMBERICAL 列表完全相同（`ItemPrintFunc_
  OrderedListMenu`）；行里的编号是 `DexScreen_PrintMonDexNo` 的**全国编号**；
- 列表里 NIDORAN♀/♂ 用的是 `gSpeciesNames` 的性别字形（端口要在绘制时把
  `NIDORAN_F`/`NIDORAN_M` 映射回去，否则那两行差 ~80 px）。

实现：`firered-data::pokedex_orders::{DexOrder, ORDER_*}`（新抽
`assets/pokedex/orders.json` + `pokedex_orders_gen.rs`），端口 `StartMenu.dex_order`
记住打开的是哪一行；列表页与 mon page 的 UP/DOWN 都走同一份行表。

## 二、九个栖息地页

`DexScreen_CreateCategoryListGfx` + `DexScreen_CreateCharacteristicListMenu`
是两套东西：栖息地行走的是**小页面**——

- BG3 整屏填 tile 2（米色）、BG2/BG1 清空；
- 窗口 0 = 顶栏（居中分类名；非"刚登记"时右侧加 `gText_Page` 的
  `PAGE xx/xx`，x 160 右对齐），窗口 1 = 底栏
  `gText_PickFlipPageCheckCancel`；
- 每页最多 4 只：每只一个 8x8 tile（64x64）的**立绘窗口**（palette =
  slot + 1，`DexScreen_LoadMonPicInWindow`）＋一个 8x5 的名字牌
  （`sCategoryMonInfoBgTiles` = graphics/pokedex/mini_page.png；里面是
  `{NO}`+编号在 (12,0)、名字 FONT_NORMAL 在 (2,13)、捕获过时球标在 (2,3)）；
- 位置表 `sPageIconCoords_{1,2,3,4}Mons`（立绘与名字牌的 tile 坐标）、
  背景块 `sCategoryPageIconWindowBg`、翻页动画列 `sDexScreenPageTurnColumns`
  与 `DexScreen_FlipCategoryPageInDirection`（多状态机 + 调色板淡出）；
- 翻页键：左右（`gText_PickFlipPageCheckCancel` 里的 `{DPAD_LEFTRIGHT}
  FLIP PAGE`）、A = CHECK（进 mon page）、B = CANCEL。

真机帧已抓在 `/tmp/m670/rom/grassland.png`（GRASSLAND 页）。

## 三、栖息地页（M671，进行中）

`battle.rs::draw_dex_category_page` + `MenuState::DexCategory` 已按上表落地：
BG3 的米色底 + 两条横幅、四个槽位的圆角底板（`sCategoryPageIconWindowBg`
的 8×8 tilemap，palette bank = slot+5，其中 entry 2/8 由
`sDexScreen_CategoryCursorPals` 每帧覆盖——选中的槽位每 4 帧换一档、共 16 帧
一轮）、立绘、名字牌（mini_page + `{NO}`/名字/球标）、页脚
`{DPAD_LEFTRIGHT}PICK{PLUS}FLIP PAGE {A_BUTTON}CHECK {B_BUTTON}CANCEL`、
顶栏的分类名（FONT_NORMAL，x 8）与 `PAGEnn/nn`（FONT_NORMAL 右对齐 232，
`DexScreen_PrintStringWithAlignment` 的两种对齐都是 FONT_NORMAL）。

输入：LEFT/RIGHT 在槽位间走、到头翻上一/下一页（跳过未解锁页）、A 进 mon page
（只对见过的）、B 回表页。（原作的 L/R 肩键翻页在端口的八键输入模型里没有对应，
未接；`DexScreen_InputHandler_GetShoulderInput` 记在这里。）

对真机帧（`/tmp/m670/rom/grassland.png`，FOREST 第 1 页）还剩 ~330 px：
- ~200 px = **选中槽位的光标框**：ROM 在名字牌外圈画一圈 cursor 色
  （`ListMenuAddCursorObjectInternal(&sCursorStruct_CategoryPage)`，粉 247,132,107），
  端口还没画这个框（它的位置/形状要按 `sCursorStruct_CategoryPage` 的
  left 0/top 160/rowWidth 64/rowHeight 40 再对一次）；
- ~70 px = 右上角那个翻页指示箭头（同上去看 `ListMenuUpdateCursorObject`
  传的坐标是像素还是格）；
- ~60 px = 名字牌上球标的 1~2 px 偏移（`sDexScreen_CaughtIcon` 取左上 8×8
  已改对，位置还要再抠）。
