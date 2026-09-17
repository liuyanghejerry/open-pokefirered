# M658 — POKéDEX 的表页（TABLE OF CONTENTS）：素材、背景与第一步

M657 把图鉴列为"占位实现"的路标后，这轮先做侦察 + 素材 + 表页的第一版。
**结论：图鉴背景不是一张数据图块表，而是四层纯色矩形**（`FillBgTilemapBufferRect`，
src/pokedex_screen.c:928-933），所以它完全可以从 `graphics/pokedex/` 的素材重建。

## 一、真机帧的逐格反推（方法）

拿 M653 探针留下的真机帧 `/tmp/refprobe/m653/dex/dx_0299.png`（240×160）与素材
`kanto_dex_bgtiles.png`（8×256 = 32 个 8×8 tile）+ `kanto_dex_bgpals.pal`（JASC-PAL，
16 组 × 16 色）逐格做**模板匹配**（tile × palette × 水平/垂直翻转），每一格都能
**距离 0** 命中 —— 也就是说背景可以逐像素重建。读出来的对应关系：

| 图层/区域 | 源码 | 命中的条带 tile |
|---|---|---|
| 上下两条横幅（BG0 的 0-1、18-19 行） | `FillBgTilemapBufferRect(0, 0x003, …)` | **3** |
| 中间空白（BG0 2-17 行、BG1/BG2 全屏） | `FillBgTilemapBufferRect(…, 0x000, …)` | **14** |

`.pal` 是 JASC 文本格式（不是二进制 gbapal），解析时按项目既有约定做
`v5<<3 | v5>>2` 展开；palette 0 就够画这些 tile。

## 二、素材与代码

- `convert.py::extract_pokedex` → `assets/pokedex/`：`dex_tiles.bin`（32 tile，4bpp）、
  `dex_pal.bin`（256 色 = 16 组）；`write_pokedex_gen` → `pokedex_gen.rs`（`DEX_TILES` /
  `DEX_PALETTE`）。**注意：不要用单个地图名去跑整个 convert.py** —— 它会顺带重写
  `maps/index.json`、`battle_gen.rs` 等已入库的生成物（这轮踩过，已 `git checkout` 复原）；
  要单独跑就用 `extract_pokedex` 那几行。
- `battle.rs::draw_pokedex_toc`：四层纯色背景（横幅 tile 3 / 空白 tile 14）；
  `MenuState::Dex` 现在以**表页**为入口（`dex_list: bool` 区分），按 `src/strings.c`
  的字样画两条红标题 + 七行栖息地 + 右侧 Seen/Owned 与底部 `#PICK #OK`；光标行按
  真机帧量到的 14 px 步距（首行 ink 在 y=21）。A 进 `NUMERICAL MODE` 打开端口原有的
  捕获列表（B 退回），其余行暂时没有页面。
- 新单测 `the_pokedex_entry_draws_the_rom_chrome`：断言横幅/空白的像素就是真机帧上
  的颜色（(198,181,140) / (247,247,239)）、头两行文字有墨、以及 A 能进列表页。

## 三、与真机的差距（逐像素量的）

与真机帧比较（5 位量化后）：**约 11.9k / 38400 像素不同**，主要是：

1. **字体**：端口用的是大字体，真机表页用的是 FONT_SMALL（行高 14 px、字面更小）。
   行距对得上，但每行字形更大，视觉上挤。
2. **球与计数图形**：真机右侧那颗大球**不在** `kanto_dex_bgtiles` 里（ball 区的格子
   匹配不上，距离 21~64）——它是另一个图形（下一步要找它的来源：`blit_wide_ellipse.png`
   只有 88×16，不是它）。
3. 计数区的位置/右对齐还差几像素；栖息地行没有按"该类是否见过"变灰（真机里
   Waters-edge 以下是灰的）。
4. 其余行动作还没接（只有 NUMERICAL MODE 有页面）。

## 四、电池

`cargo test -p firered-app` **1132 通过**（+1，另有 4 个 dex 明细用例按新入口补了
"DOWN + A 进列表"）；oracle **34 场景**（三个既有 needs_review 不变）；
playthrough **11/11**（553 战、10 全灭）。
