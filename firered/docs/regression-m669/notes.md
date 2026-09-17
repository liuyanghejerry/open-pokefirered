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

## 七、实现进度

数据层（本轮已落地，`firered-data`）：

- `extract_dex_areas`（convert.py）抽 `sAreaMarkers`（80 条：形状 + 窗口内
  坐标）与 `sDexAreas_Kanto`（55 条：MAPSEC → DEX_AREA）→
  `assets/pokedex/dex_areas.json`，再由 `write_dex_area_gen` 落成
  `crates/firered-data/src/dex_area_gen.rs`；
- `extract_map_sections` 抽每张地图自己的 `region_map_section`
  （`data/maps/*/map.json`，425 张）→ `assets/maps/sections.json`（同落进
  `dex_area_gen.rs` 的 `MAP_SECTIONS`）。原作正是读地图自己的这一段
  （`Overworld_GetMapHeaderByGroupAndId(...)->regionMapSectionId`），不是
  region_map 的 FLY 表 —— 后者只有 45 段、缺森林/洞窟等室内段；
- `dex_area.rs`：`markers_for(species, encounters)` 走
  `encounters.maps()` → 地图段 → `MAPSEC` → `DEX_AREA` → 标记；PIDGEY =
  13 个（1/2/3/5/6/7/8/12/13/14/15/24/25 号道路），御三家 = 0 个（对应
  真机帧的 AREA UNKNOWN）✓；
- 图鉴条目新增 `pokemon_scale/pokemon_offset/trainer_scale/trainer_offset`
  四个字段（SIZE 剪影用），BULBASAUR 356/16/256/-2、ONIX 257/0/515/12 ✓。

渲染层（下一轮）：地图素材（`map_kanto.png`）、标记素材（7 张 + marker.pal）、
`blit_wide_ellipse.png`、`silhouette_sprite_pal`，以及窗口/剪影的绘制。

## 八、本轮产物

- `tools/mgba/dex_area_probe.lua`（真机抓帧 + BG/OAM dump）
- 本笔记
