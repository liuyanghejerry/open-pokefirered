# M672 — 栖息地页的翻页动画

`DexScreen_FlipCategoryPageInDirection`（src/pokedex_screen.c:2506）——栖息地页
按 LEFT/RIGHT 翻页时那 40 来帧的过场。端口现在是瞬切，要补。

## 一、状态机（源码）

| data[0] | 左翻（to 前一页）| 右翻（to 后一页）|
|---|---|---|
| 0 | 分配 3 个 BG 缓冲；置 6 | …；置 2 |
| 2 | `BeginNormalPaletteFade(0x7FFF, 0, 0, 16, color)` —— **16 帧淡出**到 `color` | —— |
| 6 | —— | 把当前 BG1/2/3 的 tilemap 拷进缓冲；`data[1] = 9`；`PlaySE(SE_BALL_TRAY_ENTER)` |
| 3 | 把 BG3 填成 tile 0x00C（米色"翻页"底）、BG1/2 填 0 | —— |
| 4 | 淡入（0 帧）→ `DexScreen_CreateCategoryListGfx(FALSE)` 画**新页**→ 把新的 BG1/2/3 拷进缓冲 → 把 BG3 填 0x00C、BG1/2 填 0 → `data[1] = 0`、`PlaySE(SE_BALL_TRAY_ENTER)` | —— |
| 5 | `data[1] < 10`：`DexScreen_TurnCategoryPage_BgEffect(data[1]++)`；否则 data[0] = 1 | —— |
| 7 | —— | `data[1] != 0`：`effect(data[1]--)`；否则 `effect(0 或 data[0]，原作的 BUGFIX 分支)` + `BeginNormalPaletteFade(0x7FFF, 0, 16, 16, color)`（**16 帧淡入**）→ data[0]++ |
| 1 | 释放缓冲、返回 TRUE（动画结束）| |

`color = sKantoDexPalette[7]` = **`(165,148,99)`**（没有全国图鉴时）——淡出/淡入
的目标色就是它。

## 二、列动画

`DexScreen_TurnCategoryPage_BgEffect(page)`（:2469）：`page` 是
`sDexScreenPageTurnColumns[page]` 的行号（0..9），表是 10×30 的列映射：

```
   0: 30 ×30           （整屏空白）
   1: 5 11 17 23 29 30 …
   2: 2 5 8 11 … 29 30 …
   …
   9: 0 1 2 … 29        （整屏都是新页）
```

对 30 个目标列：映射值 == 30 → 该列填空（BG3 用 tile 0x00C、BG1/2 用 tile 0）；
否则从**缓冲里的新页**把 `srcCol` 那一列拷过来。所以画面是"新页的列按这张表
逐步铺开"，空白列露出的就是那层米色 tile。

## 三、真机帧（`tools/mgba/dex_habitat_flip_probe.lua`）

GRASSLAND 第 1 页按 RIGHT，逐帧 40 张 + 前后稳定帧（`/tmp/m670/rom/flip/`）：

- 第 1~3 帧：画面开始变色；第 4~10 帧：淡出到 `(165,148,99)`；
- 第 11~26 帧：整屏米色（新页是空的——夹具里 GRASSLAND 只有第 1 页有见过的
  物种，翻到的那页没有立绘，所以看不到"列铺开"的过程）；
- 第 27~40 帧：淡入回新页。

也就是说：**要看清列动画，夹具得选一个"下一页也有东西"的页**（比如把夹具的
物种补几只到同类的第 2 页上，或翻到 RARE 这类小分类）。下一步实现时先补一张
这样的真机帧。

## 四、本轮产物

- `tools/mgba/dex_habitat_flip_probe.lua`
- 本笔记
