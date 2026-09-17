# M659 — 图鉴表页（TABLE OF CONTENTS）做到与真机帧逐像素一致

M658 把表页做成了"背景对、内容差 11.9k 像素"。这轮把它收干净：**除了滚动箭头的
相位，整屏 38400 像素与真机帧完全一致（剩 80 px，全是箭头）**。

## 一、方法：拿 ROM 自己的字体表逐字匹配

M658 判"字体不对"是估计；这轮改成把真机帧的每个墨点与 ROM 的字体表对齐：

- 字体数据用反编译仓库的 `graphics/fonts/latin_normal.png` / `latin_small.png`
  按 gbagfx 的 latfont 布局解出字形（与 `convert.py::extract_font` 同一套规则），
  字宽用 `src/text.c` 的 `sFontNormalLatinGlyphWidths` / `sFontSmallLatinGlyphWidths`；
- 真机帧按颜色取掩码（墨色/影色都是 `kanto_dex_bgpals.pal` 的槽位色），
  对每个字符串扫 (字距, x, y) 找**距离 0** 的位置。

结论（全部距离 0，逐字符验证）：

| 元素 | 字体 | 字距 | 位置（cell 左上） |
|---|---|---|---|
| 列表标题行 | FONT_NORMAL | **0** | x 8，行顶 18+14i |
| 列表条目行 | FONT_NORMAL | **0** | x 20 |
| ▶ 光标 | FONT_NORMAL 的 `gText_SelectorArrow2`("▶", 码 0xEF) | — | x 12，行顶 18+14i |
| Seen:/Owned: | FONT_NORMAL | **0** | (168, 25) / (168, 53) |
| 计数数字（3 位右对齐） | FONT_NORMAL | **0** | x 200，行顶 37 / 65 |
| 顶部横幅 POKéDEX TABLE OF CONTENTS | FONT_NORMAL | **0** | 居中 x 39，行顶 2 |
| 底部 {DPAD_UPDOWN}PICK {A_BUTTON}OK | FONT_SMALL | 0 | 右对齐到 x 236，行顶 146 |

两个反直觉但被像素证实的事实：

1. **字距是 0**。列表模板写的是 `lettersSpacing = 1`、`DexScreen_AddTextPrinterParameterized`
   也传 1，但真机帧每字符正好走一个字宽表的值（27 字符的标题 = 162 px = 27×6），
   加 1 就对不上任何一格。
2. **"Seen:" 与数字同字体**：M658 以为标签是小字体（矮 1-2 px），实为同一张
   `latin_normal`，只是数字右侧对齐到 x 200（`PrintNum3RightAlign(..., 32, 21, ...)`
   = 168+32）。

## 二、颜色（都是 `sKantoDexPalette` 的槽位）

| 行类型 | 墨 | 影 |
|---|---|---|
| 标题行（`{COLOR DYNAMIC_COLOR_6}{SHADOW DYNAMIC_COLOR_5}`） | 15 橙 (255,140,57) | 14 红 (206,66,57) |
| 已解锁条目（`ItemPrintFunc_DexModeSelect` 的白/浅灰覆盖） | 1 黑 (0,0,0) | 3 浅褐 (231,222,198) |
| 未解锁条目（dynamic 1/2） | 10 (239,239,231) | 11 (214,214,214) |
| 计数数字（colorIdx 2 = {0,15,14}） | 15 橙 | 14 红 |
| 顶部/底部横幅（窗口 0/1，palette 15，colorIdx 4 = {0,1,2}） | 白 | (99,99,99) |
| ▶ 光标（cursorPal 1 / cursorShadowPal 3） | 1 黑 | 3 浅褐 |

`ItemPrintFunc_DexModeSelect` 的判据：`itemId >= DEX_CATEGORY_COUNT(9) || 该类已解锁`
—— 九类栖息地之外（各种排序模式）永不置灰。

## 三、栖息地数据与置灰

新增 `scripts/extract_dex_categories.py` → `crates/firered-data/src/dex_categories_gen.rs`：
`DEX_CATEGORIES`（9 类的标签 + 物种表，共 386 只，每只只属于一类，顺序照
`gDexCategories[]`）与 `is_unlocked(category, seen_fn)`。置灰判据就是 ROM 的
`DexScreen_IsCategoryUnlocked`：该类**任一页任一物种**有 seen 位即解锁。

## 四、选择窗口的大球（M658 的"来源待查"）

`sWindowTemplate_SelectionIcon` = tile (21,11) → 屏幕 (168,88)，8×6 tile = 64×48，
内容就是 `graphics/pokedex/cat_icon_*.png`（`sTopMenuIconTiles_*`，`sTopMenuSelectionGfxPtrs`
按 itemId 索引）。**调色板取自 PNG 自身的色表**（Makefile 的 `%.gbapal: %.png`），
已逐个与 rom 的 `.gbapal` 做字节比对（16/16 相同）。

一个关键点：**调色板 0 号色不画**。真机帧里该图 671 个 0 号色像素**全部**等于页面
自己的 4×4 背景格纹（逐点验证），即 0 号色在这屏上是透明的。

## 五、结果

`--screenshot --dex` 现在会（照 `tools/mgba/dex_probe.lua` 的夹具）给 10 只
grassland/forest 物种打 seen+caught 位，再进表页。与真机帧
`/tmp/refprobe/m653/dex/dx_0299.png` 对比：

| 区域 | 差异 |
|---|---|
| 顶部横幅 / 列表 / 计数窗 / 大球 | **0 / 0 / 0 / 0** |
| 全屏 | **80 px，全部是滚动箭头**（x 193-206, y 136-147） |

## 六、剩下的

1. **滚动箭头的相位**：机制已按 `AddScrollIndicatorArrowPair`（(200,19) 上、
   (200,141) 下，`sScrollIndicatorTemplates[2/3]` 的 ±8 频率、±2 px 摆动、32 帧周期，
   阈值 0/10 决定显示）实现，摆动幅度与周期与真机一致（对着 dx_0285-0329 的箭头
   顶边序列核过）；但**相位**取决于进屏帧号，两侧各自自由跑，单帧对比时差 2 px。
2. 列表的滚动：端口现在按"光标越界就滚一行"处理，19 行全部可达、标题行不可选；
   ROM 的 `ListMenu` 是整窗滚动（`maxShowed=9` + `modeSelectItemsAbove`），
   后续可比对滚动过程的帧。
3. 其余行动作：NUMERICAL MODE 后面是端口自己的捕获列表（原作是数值/图鉴序列表），
   栖息地七行、A TO Z / TYPE / LIGHTEST / SMALLEST 都还没有页面。
4. `SEARCH`/`OTHER` 这些标题行在 ROM 里也是不可选项（已按 `LIST_HEADER` 处理）。

## 七、进 oracle 电池（M666）

- ROM 侧 `tools/mgba/visual.lua` 新增写命令 `set_dex <species...>`：给图鉴旗标
  （`gSaveBlock1Ptr->flags` +0xEE0，`FLAG_SYS_POKEDEX_GET` = 0x829）与
  SaveBlock2 的 `pokedex.seen`/`owned`（+0x18+0x44 / +0x18+0x10）和 SaveBlock1 的
  两份影子（+0x5F8 / +0x3A18）写位——就是 `tools/mgba/dex_probe.lua` 的做法；
- 端口侧调试协议新增 `set_dex { seen, caught }`（物种名），与 `set_flag
  got_pokedex` 一起构成夹具；常量 `ROM_DEX_SPECIES` / `ROM_DEX_NAMES` 在
  `scripts/visual_oracle.py`，与探针的 10 只一致（全是草原/森林类，所以另外七类
  在表页上仍是灰的）；
- 新场景 `pokedex_toc`：ROM 从 `pallet_outdoor.ss1` 载入 → `set_dex` → START → A →
  等 160 帧；端口 warp 到 PalletTown → `set_flag`/`set_dex` → START → A。
  第一次跑就是 **0.0%（0px）→ pass**；滚动箭头每 32 帧摆 ±2 px，所以与
  `trainer_card` 一样归入 `ANIMATED_SCENES`、捕获窗口取 64 帧。
