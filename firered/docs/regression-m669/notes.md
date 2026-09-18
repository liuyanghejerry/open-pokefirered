# M669 — 图鉴 mon page 的 A：栖息地页（AREA）

`DexScreen_DrawMonAreaPage`（src/pokedex_screen.c:2983）——详情页按 A 进的就
是这一页：左边 SIZE 的剪影对比，右边 Kanto 地图 + 红色栖息地标记，顶部
`NoNNN / 名字 / 属性片` 与 mini 图标。本轮先把真机帧、素材与两张表固定下来。

## 一、真机帧

`tools/mgba/dex_area_probe.lua`：同一套 Pallet Town 存档 + 10 只 seen/caught，
按 `No001 BULBASAUR`（野生表里没有 → AREA UNKNOWN）、`No003 VENUSAUR`
（剪影更大）、`No016 PIDGEY`（野生表里有 → 地图上带红标记）各抓一次：
进场 16 帧逐帧 + 稳定帧 + 退回后的 mon page；PIDGEY 那页另 dump BG 寄存器、
四层的 32×32 tilemap 与 OAM。产物在 `/tmp/m669/rom/`。

## 二、版面

| 元素 | 出处 | 位置（屏幕） |
|---|---|---|
| 面板 | BG3：`FillBgTilemapBufferRect_Palette0(3, …)` 行 2..17，宽 28（上限）、高 14（上限）| 四角 tile 4（含 H/V 翻）、上下边 5（下边 V 翻）、左右边 6（右边 H 翻）、内部 1；**没有分隔线**（与 mon page 不同） |
| SIZE 框 | BG0：left 1/top 9、width 10、height 6 的 29/30/31 框 | x 8..104、y 72..136 |
| mini 图标 | 窗口 `sWindowTemplate_AreaMap_MonIcon` (1,2) 4×4，palette 10 | (8,16)，32×32 的 `ListMenu_DrawMonIconGraphics` |
| 编号 + 名字 | `sWindowTemplate_AreaMap_SpeciesName` (5,2) 8×3 | `{NO}` 在窗口 (0,0)、名字 FONT_NORMAL 在窗口 (3,12) → 屏幕 (40,16) / (43,28) |
| SIZE 字 | `sWindowTemplate_AreaMap_Size` (2,7) 10×2 | 居中、窗口 y 4 → 屏幕 y 60（x 16..96 居中）|
| AREA 字 | `sWindowTemplate_AreaMap_Area` (18,2) 10×2 | **跟着地图一起下移 4 格**到 (18,6)（`SetWindowAttribute(… + kantoMapVoff)`，真机 dump 里它的 tile 落在行 6..7）→ x 144..224、y 48..64，字在窗口 y 4 → 屏幕 y 52，正好压在地图上边 |
| 属性片 | `sWindowTemplate_AreaMap_MonTypes` (5,5) 8×2、palette 11 | 两片在窗口 (0,1)/(32,1)，同型只画一片（`BlitMenuInfoIcon`，与列表页同一套素材） |
| Kanto 地图 | `sWindowTemplate_AreaMap_Kanto` (17,4) 12×9，palette 0 | 若没有解锁 Sevii 岛，`kantoMapVoff = 4` → 窗口下移 4 格到 (17,8)，即 x 136..232、y 64..136；`sTilemap_AreaMap_Kanto` = `graphics/pokedex/map_kanto.png`（96×72 = 12×9 格）整块拷进窗口 |
| 标记 | 一个 sprite 的若干 subsprite（`sAreaMarkers` 的 DEX_AREA 坐标 + 7 种形状），sprite 本体在 **(104, `kantoMapVoff*8 + 32` = 64)**，每个标记是它的偏移 | 屏幕 (104+dx, 64+dy) |
| AREA UNKNOWN | 没有标记时：`sBlitTiles_WideEllipse`（88×16）在窗口 (4,28)，`gText_AreaUnknown` 在 (96-宽)/2、窗口 y 29 | 屏幕 (140,92) 的椭圆 + y 93 的字 |
| 底部横幅 | `{START_BUTTON}CRY` 在 (8,2) + `gText_CancelPreviousData` = `"{A_BUTTON}CANCEL {B_BUTTON}PREVIOUS DATA"` 右对齐 236 | 白/灰（palette 15） |

`{NO}`/名字/属性片的配色与 mon page 相同（实 1 / 影 3；窗口 palette 0）。

## 三、SIZE 的两个剪影

两枚 **OBJ** 精灵，都用 `sPalette_Silhouette`
（graphics/pokedex/silhouette_sprite_pal.gbapal，整块黑）：

| 精灵 | 位置 | 缩放/偏移（都来自 `gPokedexEntries[species]`） |
|---|---|---|
| 宝可梦立绘（64×64）| (40,104) | `SetOamMatrix(2, pokemonScale, 0, 0, pokemonScale)`，`y2 = pokemonOffset` |
| 训练家 back pic | (80,104) | `SetOamMatrix(1, trainerScale, 0, 0, trainerScale)`，`y2 = trainerOffset` |

两个 scale 都是 1/256 的仿射矩阵（BULBASAUR 的 pokemonScale = 356 ≈ 1.39），
OAM 仿射以精灵中心为轴；`pokemonOffset`/`trainerOffset` 是 OAM 的 `y2`（在
精灵回调里叠加到 y 上，用来让两者脚底对齐）。**这四个字段目前没被端口抽出**
（`pokedex_entries.json` 只有 category/desc/height/weight），实现时要补。

## 四、栖息地标记的数据链

```
gWildMonHeaders（陆/水/钓/碎岩四张表）
  → GetMapSecIdFromWildMonHeader → MAPSEC
  → sDexAreas_Kanto: MAPSEC → DEX_AREA（55 条，见 wild_pokemon_area.c:26）
  → sAreaMarkers: DEX_AREA → (形状, x, y)（pokedex_area_markers.c:101）
```

- 形状 7 种：8×8 圆、16×8 / 8×16 小、32×16 / 16×32 中、32×16 / 16×32 大
  （`sSubsprite_*`，tileOffset 0/1/3/5/13/21/29），素材是
  `graphics/pokedex/area_markers/marker_{0..6}.png` + `marker.pal`；
- **画法不是"画红点"**：`CreatePokedexAreaMarkers` 把标记 sprite 设成
  `ST_OAM_OBJ_WINDOW`，并把 BG1 整层填成 0x0F（标记自己的红）、
  `BLDCNT` 设成 BG1 为 target1 + BG0..BG3/BD 为 target2 的 alpha 混合
  （`BLDALPHA_BLEND(12, 8)`），`WINOUT` 只在窗口内显示 BG1。于是
  **标记形状 = OBJ 窗口，窗口内 BG1 的红以 12/8 混到地图上**，窗口外 BG1
  根本不显示。端口要复刻这个混合（`out = (12*红 + 8*地图)/16`），不是
  直接画实心红；真机帧里标记是"染红的地图"而不是纯色块就是这个原因；
- 港口已有 `assets/encounters.json`（124 张图的陆/水/钓/碎岩表）与
  `region_map::section_of_map`（地图名 → 地区段），所以这条链在端口里能重建：
  物种 → 含它的地图 → 地区段 → DEX_AREA → 标记坐标；
- 例外：游走宝可梦（`sRoamerPairs`）用 `GetRoamerLocationMapSectionId()` 现算
  一个标记；`MAPSEC_ALTERING_CAVE` 只算当前 `VAR_ALTERING_CAVE_WILD_SET` 那套。
- 一个物种在多少张表里出现就有多少个标记（会重复、不去重）。

Pidgey 那页（`mon_pidgey.png`）的红标记就是这条链的输出，可用来验收。

## 五、输入

| 键 | 行为 |
|---|---|
| A | 回 mon page（`gText_CancelPreviousData` 的 `{A_BUTTON}CANCEL`）|
| B | 同上（`{B_BUTTON}PREVIOUS DATA`）——两者都退回详情页 |
| START | 重放叫声（`DexScreen_InputHandler_StartToCry`）|

## 六、真机 dump 佐证（PIDGEY 那页）

`area_bg.txt` 里四层的 tilemap 与上面的表对得上：

- BG3：行 2 = `0004 0005…0005 0404`，行 3..16 = `0006 0001…0001 0406`，
  行 17 = `0804 0805…0805 0C04`（H/V 翻就是 0x0400/0x0800 位）——面板没有
  分隔线；
- BG0：SIZE 框在 left 1/top 9：`001D`(29) 角、`041D` H 翻、`081D` V 翻、
  `0C1D` 双翻，边是 `001E`/`001F`；
- BG2：MonIcon 在 (1,2) 4×4 且 tile 带 palette 10（`A0AD…`）、MonTypes 在
  (5,5) 带 palette 11（`B0BD…`）、SpeciesName 在 (5,2)、Size 在 (2,7)、
  Area 在 (18,6)、Kanto 地图在 (17,8) 12×9（tile `0001…006C` = 108 格）。

## 七、实现（真机帧逐像素 0 差异）

`battle.rs::draw_dex_area_page` 按上面的表重画，三个物种（No001 BULBASAUR
无标记 / No003 VENUSAUR 大剪影 / No016 PIDGEY 十三个标记）对真机帧**都是
0 px**。几个关键点：

- **面板没有分隔线**：`blit_dex_tile_flip` 要跳过 palette index 0（BG 上它
  是透明的），否则 SIZE 框的内部会画成 `(156,156,189)` 的紫灰；
- **标记是 OBJ 窗口 + 一次混合**：先把所有标记形状的并集收集起来，再对每个
  被覆盖的像素做一次 `(12*红 + 8*地图)/16`（GBA 的混合在 5bit 上饱和，
  所以要 clamp 到 255；重叠的标记**不能各混一次**，否则颜色偏红）；
- **标记的 tile 偏移是累计 tile 数**：`sSubsprites` 的 0/1/3/5/13/21/29 是
  tile，字节要 ×32（0/32/96/160/416/672/928）；
- **SIZE 的缩放是"除数"**：`SetOamMatrix` 里的 `pokemonScale`/`trainerScale`
  是 256 分之一的**缩小系数**，实际缩放 = `256 / value`（BULBASAUR 356 →
  0.72、PIDGEY 492 → 0.52、VENUSAUR 的 375 训练家 → 0.68，三个物种分别量出
  24 px / 18 px / 39 px，与真机帧一致）；精灵以 (x, y + offset) 为**中心**
  缩放（训练家 256/256 时与真机帧逐像素重合，验证了这条约定）；
- 没有野生分布的物种印宽椭圆 + 居中的 `AREA UNKNOWN`（文字在窗口
  `((96-宽)/2, 29)`，不是椭圆自己的 (4,28) 矩形里）。

数据层（M669 前半程）：`extract_dex_areas`（sAreaMarkers 80 条 + sDexAreas_
Kanto 55 条）、`extract_map_sections`（425 张地图各自的 region_map_section，
原作读的正是这一份）、`dex_area.rs::markers_for`，以及图鉴条目的四个缩放
字段。素材：`map_kanto.bin`、`area_markers.bin`、`wide_ellipse.bin`。

## 八、本轮产物

- `tools/mgba/dex_area_probe.lua`（真机抓帧 + BG/OAM dump）
- 本笔记
- `battle.rs::draw_dex_area_page` + `MenuState::DexArea`（mon page 按 A 进、
  A/B 退回、START 叫声），`--dex-area` 夹具，
  `the_dex_area_page_draws_the_rom_layout` 单测
