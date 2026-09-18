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
- 第 11~26 帧：整屏米色；**顶栏此刻已经是新页的**（`Forest POKéMON` +
  `PAGE 2/ 3`——`DexScreen_CreateCategoryListGfx` 在动画开始时就重画了窗口 0/1）；
- 第 27~40 帧：淡入，第 40 帧起是新页（WEEDLE 的立绘与名字牌，左右两个箭头
  都出现）。

夹具换成 **FOREST**（第 1/2/5 页都有见过的物种）后确认：右翻的 10 步
**不是"新页铺开"而是"旧页收起"**——case 6 把当前 BG 拷进缓冲后并没有画新页
（新页是在动画结束、`FlipCategoryPageInDirection` 返回 TRUE 之后由
`Task_DexScreen_CategorySubmenu` 的后续状态画的），所以整段就是旧页的列按
`sDexScreenPageTurnColumns` 逐步被抹成米色。左翻（case 4）相反：先把新页画进
BG 再拷缓冲，所以那 10 步是"新页铺开"。这一点决定了实现时两个方向要各自
准备缓冲。

## 四、实现尝试的结论（供下一轮用）

按上面两张表在端口里搭了一版（`DexFlip` 状态机 + 逐列合成 + 调色板淡入淡出），
逐帧对真机帧时发现两件事必须先在源码里坐实：

1. **右翻也有淡出**：真机帧 4~10 帧画面（顶栏以外）整体变米色，说明 `0x7FFF`
   的 palette fade 在右翻里同样发生；端口照 case 6/7 直译（只有列塌缩、没有
   淡）对不上。淡出的目标色 `(165,148,99)` 与 BG3 的空白列 tile `0x00C` 同色，
   所以"淡出"和"列塌缩"在画面上分不开——夹具里顶栏（palette bank 15，不在
   0x7FFF 里）始终可见，这是唯一能区分两者的锚点；
2. **列动画在淡出期间看不见**：整屏都在 fade 到 16 的时候，列怎么变都是米色，
   所以真机帧中段看不到"铺开/收起"的过程；要看列效果得让淡出在列动画之前
   结束（或选一页下一页也有内容的夹具，配合逐帧 dump 的 BG tilemap）。

## 四之二、逐帧 trace 与最新实现

用 `emu:read16(0x05000000 + 3*2)` 逐帧读 BG 调色板 0 的槽 3（页面自己的米色）
以及 BG3 的 tilemap 行，得到的关键事实：

- **淡化是"跳"的，不是渐变的**：调色板在整段时间里一直是 `637C`（米色），
  第 10 帧直接变成 `3254`（淡出色）——正是 `case 7` else 里那句
  `BeginNormalPaletteFade(0x7FFF, 0, 16, 16, color)`（起点就是 16）；
- 所以右翻 = 先生成 10 帧列（`data[1]` 9→1）→ 第 10 帧跑
  `effect(data[0])`（此时 `data[0] == 7`，原作那个非 BUGFIX 分支）并把淡
  设到 16 → 画新页 → 淡回 0；
- 调色板的"冻结"靠 `case 8/9` 的 `gPaletteFade.bufferTransferDisabled`：
  新页是在**调色板冻结**时画上去的，所以它一出现就是亮的。

端口实现据此落成 `DexFlip { left, phase, mask, fade, old }`，单测
`the_dex_habitat_flip_follows_the_roms_two_timelines` 钉住了行序
（9→1、然后第 7 行那一帧）、淡的跳变与回程、以及"淡出色只盖住两条横幅之间、
横幅本身（palette bank 15）始终亮着"。

## 四之三、按真机帧校准后的时序（已落地）

把真机逐帧的场地颜色与 BG3 的列状态做成表之后，右翻的真实时序是：

| 帧 | 真机 | 端口 |
|---|---|---|
| 按 RIGHT | 无变化（任务晚 1~2 帧）| 无变化 |
| +1..9 | 列按 `sDexScreenPageTurnColumns` 的 9→2 逐行收（每帧一行）| 同 |
| +10 | 第 9 帧跑 `effect(data[0]=7)`（glitch 行）**并把淡色跳到 16** | 同 |
| +11..22 | 米色平台期（12 帧）| `hold = 12` |
| +23..25 | 画新页（调色板仍冻着，所以直接是亮的）| 同 |
| +26..39 | 淡回：**每 2 帧一档**，y 从 16 到 0（8 档）| `tick` 每两帧 `-2` |
| +40 | 新页 | 同 |

校准后逐帧对位（允许 ±3 帧相位）：列阶段与平台期已经对齐到 **70~105 px**
（剩下的就是右侧翻页箭头的浮动相位）；淡回阶段的**起点**也对上了
（port 27 ↔ rom 28，2365 px），但后半段仍差 —— 真机那 16 帧调色板序列是

```
16 (平台期，到被跳变那帧起第 16 帧)
14 14 12 12 10 10  8  8  6  6  4  4  2  2  0
```

（每个值两帧，`gPaletteFade` 的 BG/OBJ 交替让可见值每两帧才变一次），
端口现在的 `tick` 每两帧 `-2` 与它对得上，但**起点差 1~2 帧**，所以后半段整帧
错位。下一步把"平台期的长度"与"第一帧是否直接落到 14"这两点按这张表定死，
再把左翻也抓一组真机帧（左翻是"新页铺开"+ 立刻复位淡色，形状不同）。
另外这轮修掉一个语义错误：翻页期间光标要**收起**
（`DexScreen_CreateCategoryPageSelectionCursor(0xFF)`），所有底板都回到未选中
色——端口原先仍把源页画成"选中"，差出两千多像素。

## 五、本轮产物

- `tools/mgba/dex_habitat_flip_probe.lua`
- 本笔记
