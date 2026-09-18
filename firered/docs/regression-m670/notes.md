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

对真机帧（`/tmp/m670/rom/grassland.png`，FOREST 第 1 页）：**0 px**（箭头的
浮动相位对上之后；端口渲染时逐帧扫一遍就能看到某些帧是逐像素重合的）。
过程中查清的三处：

- **选中槽位的光标框** = `ListMenuAddCursorObjectInternal(&sCursorStruct_
  CategoryPage)` 的 `cursorKind 0` —— 一个 **OBJ 圆角外框**
  （`sSelectorOutlineGfx` 的 8 块：0 TL / 1 TR / 2 上 / 3 左 / 4 右 / 5 下 /
  6 BL / 7 BR），画在名字牌的 64×40 上（`sCursorStruct_CategoryPage` 的
  rowWidth/rowHeight）。它的颜色**不是**静态红：页面每帧把
  `sDexScreen_CategoryCursorPals[2*palIdx+2]` 同时写进 OBJ 调色板 4 的 entry 1
  （`OBJ_PLTT_ID(4)+1`），所以外框和底板是同一个脉冲色；
- **翻页箭头** = `sScrollArrowsTemplate_CategoryMenu`：左右两个 16×16 箭头，
  中心 (16,80)/(224,80)，阈值是 `firstPageInCategory`/`lastPageInCategory-1`
  （到头就隐掉）。端口 `draw_scroll_arrow` 收的是左上角，所以要传 (8,72)/(216,72)；
  浮动方向按 `sScrollIndicatorTemplates` 的 `bounceDir`：**左右箭头沿 x 晃、
  上下箭头沿 y 晃**（端口原先一律沿 y，列表页正好都是上下箭头所以没露馅）；
  幅度 `gSineTable[pos] * 2 / 256` 在 C 里是**向零截断**，Rust 的 `>> 8` 是
  向下取整 —— 负半周差 1 px，这就是最后那 52 px；
- **名字牌上的球标**是 `sDexScreen_CaughtIcon`（`caught_marker.png`，
  **8×8**）取左上 8×8、用 dex 调色板的索引画 —— 和列表页那份 12×12 的
  `BlitMenuInfoIcon` 不是同一张图。

另注：`selector_outline.png` / `mini_page.png` 这类多格 PNG 是**行优先**的
（每行 = 宽度/2 字节），不是每格 32 字节连续 —— 读图时要按整幅图的宽来索引。
