# M668 — 图鉴的 mon page（详情页）：真机帧与版面

列表页按 A 进的是 `Task_DexScreen_ShowMonPage`（src/pokedex_screen.c:1908），
端口现在画的还是自建版（大字号、立绘半尺寸、没有面板）。这轮把版面、素材
来源与各字段的算法固定下来。

## 一、真机帧

`tools/mgba/dex_mon_probe.lua`：Pallet Town 的存档 → 给旗标 + 10 只 seen/caught
→ START → A（表页）→ A（NUMERICAL MODE 列表）→ A（No001 BULBASAUR，已捕获）
→ 30 帧逐帧（白淡入 + 叫声）→ 稳定帧；再 A 进栖息地页、B 退回、DOWN 换一只、
START 喊叫声、UP 回 No001、B 回列表；另外在 No004（未见过的 CHARMANDER）上
按 A 验证列表不动。稳定帧与 BG dump 在 `/tmp/m668/rom/`。

版面（稳定帧）：

```
(0,0)-(240,16)    顶部横幅：POKéMON LIST（表页那套，没被清掉）
(0,16)-(240,88)   面板上半：白，圆角
(0,88)-(240,92)   分隔线（浅棕 / 深棕 / 深棕 / 浅棕）
(0,92)-(240,144)  面板下半：米色
(0,144)-(240,160) 底部横幅：{START_BUTTON}CRY（左）与 {A_BUTTON}NEXT DATA {B_BUTTON}CANCEL（右对齐 236）
```

层序（BG0 优先级 0 在最上，BG3 优先级 3 在最下）：

| 层 | 内容 | 备注 |
|---|---|---|
| BG0 | 只有两处横幅（行 0-1、18-19，tile F0xx/palette 15）；行 2..17 全是 tile 0 = 透明 | 所以面板其实是 BG3 画的 |
| BG1 | 三个窗口：MonPic (19,3,8×8,palette 9)、SpeciesStats (2,3,13×8,palette 0)、FlavorText (0,11,30×7,palette 0) | 窗口**没有边框**，内部填 index 0 = 透明，所以只有立绘真的画出来 |
| BG2 | 全 0（透明） | `FillBgTilemapBufferRect_Palette0(2, 0, ...)` |
| BG3 | 行 0-1、18-19 是 tile 0x0E（被 BG0 盖住）；行 2..17 是面板 | 面板来自 `DexScreen_DexPageZoomEffectFrame(3, 6)` |

## 二、面板（BG3 行 2..17）

`DexScreen_DexPageZoomEffectFrame(3, 6)`：`width = 6 + scale*4` 上限 28、
`height = 3 + scale*2` 上限 14，`divY = top+1 + height/2 + 1`；scale 6 → width 28、
height 14，left 0、top 2 → divY 11。四角/四边就是 `sKantoDexTiles` 的 4..11：

| 位置 | tile | 真机 dump |
|---|---|---|
| 上行 | 4（角）+ 5×28 + H 翻的 4 | 行 2：`0004 0005…0005 0404` |
| 分隔线以上 | 6 + 1×28 + H 翻的 6 | 行 3..10 |
| 分隔线 | 7 + 8×28 + H 翻的 7 | 行 11（tile 7/8 自带那条深棕线） |
| 分隔线以下 | 9 + 2×28 + H 翻的 9 | 行 12..16 |
| 下行 | 10 + 11×28 + H 翻的 10 | 行 17 |

板内颜色就是这套 tile 自带的：tile 1 = 槽 5 白、tile 2 = 槽 3 米色
（`(231,222,198)`）、tile 6/9 左边 2 px 是槽 2 `(198,181,140)`。**素材全在已有的
`DEX_TILES` 里**，不用新抽。

## 三、各字段（源码）

窗口都在 BG1、坐标是**相对窗口**的：

| 字段 | 出处 | 位置（窗口内 → 屏幕） | 字体/配色 |
|---|---|---|---|
| `{NO}` + 三位数 | `DexScreen_PrintMonDexNo`（:2215） | (0,8) → (16,32) | FONT_SMALL，colorIdx 0 = 实 1 / 影 3 |
| 物种名 | `AddTextPrinterParameterized(..., 28, 8, 0)` | (28,8) → (44,32) | FONT_NORMAL，字距 1 |
| 分类 | `DexScreen_PrintMonCategory`（:2669） | (0,24) → (16,48) | FONT_SMALL；捕获过印 `gPokedexEntries[].categoryName` 到第一个空格，否则 11 个 `?`；后面紧跟 `" POKéMON"` |
| 身高 | `DexScreen_PrintMonHeight`（:2712） | (0,36) → (16,60)，值在 x+30 | 标签 `HT`，值 = 公式 |
| 体重 | `DexScreen_PrintMonWeight`（:2760） | (0,48) → (16,72)，值在 x+30 | 标签 `WT`，值 + `gText_Lbs` = `"lbs."` |
| 脚印 | `DexScreen_DrawMonFootprint`（:2892） | (88,40) → (104,64)，16×16 | 只在该物种**捕获过**时画 |
| 立绘 | `DexScreen_LoadMonPicInWindow(..., 144)` → `LoadMonPicInWindow` | 窗口 (19,3) → 屏幕 (152,24)，**64×64 原尺寸**（不是半尺寸） | palette 9 = 该物种自己的 front pic 调色板 |
| 图鉴文 | `DexScreen_PrintMonFlavorText`（:2855） | 窗口 (0,11) 内 (0,8) → 屏幕 y 96 | FONT_NORMAL、字距 1、行距 0，实 1 / 影 **2**（不是 3）；整段按最长行居中：`x = max(0, (240 - 最长行宽)/2)`，各行再从这个 x 左对齐；**没捕获就不印** |

身高公式（`height` 是分米）：`inches = 10000*height/254`（单位是 0.1 英寸），
`inches % 10 >= 5` 就进位 10，然后 `feet = inches/120`、`inches = (inches - feet*120)/10`，
印成 `F'II"`（feet 不足 10 位补一个 0 占位）。BULBASAUR：7 → 275 → 285 → 2 英尺
4 → `2'04"`。

体重公式（`weight` 是百克）：`lbs = weight*100000/4536`（0.01 磅），`lbs % 10 >= 5`
进位，然后从 10^5 位开始**前导零变空格**地印，最后两位是 `.x`，再接 `lbs.`。
BULBASAUR：69 → 1521 → `15.2 lbs.` ✓ 与真机帧一致。

底部横幅：`FillWindowPixelBuffer(1, PIXEL_FILL(15))` 后
`DexScreen_AddTextPrinterParameterized(1, FONT_SMALL, gText_Cry, 8, 2, 4)` ——
`gText_Cry` = `"{START_BUTTON}CRY"`，colorIdx 4 = 实 1 / 影 2（palette 15 里是白/灰）；
`DexScreen_PrintControlInfo(gText_NextDataCancel)`：`"{A_BUTTON}NEXT DATA {B_BUTTON}CANCEL"`
右对齐到 236，同一组配色。顶部横幅**不清**，仍是 POKéMON LIST。

## 四、输入

| 键 | 行为 |
|---|---|
| A | 进栖息地页（`DexScreen_DrawMonAreaPage`，:2974）——本轮不做，留给下一轮 |
| B | 回列表（`RemoveDexPageWindows` + 淡出，state 1） |
| UP / DOWN | 上一只 / 下一只（`DexScreen_TryScrollMonsVertical`），带淡出再画 |
| START | 再喊一次叫声（`DexScreen_InputHandler_StartToCry`） |

列表页上按 A 只在**见过**时进详情页（`(itemId >> 16) & 1`），未见过的行按 A
什么也不发生——真机帧 `list_unseen_a.png` 就是这条规则的证据。

## 五、本轮产物

- `tools/mgba/dex_mon_probe.lua`
- 本笔记

## 六、实现

`battle.rs::draw_dex_mon_page` 按上面那套重画（`MenuState::DexDetail`），
真机帧逐像素收敛到 **0 px**：

| 层 | 端口 |
|---|---|
| 面板 | 行 2..17 用已有 `DEX_TILES` 的 4/5/6/1/7/8/9/2/10/11（右列 H 翻），等价于 `DexScreen_DexPageZoomEffectFrame(3, 6)` 在 left 0/top 2、width 28、height 14、divY 11 下的结果 |
| 顶部横幅 | 仍是 `POKéMON LIST`（原作只清 BG0 的行 2 以下） |
| 底部横幅 | `{START_BUTTON}CRY` 在 (8,2)，`{A_BUTTON}NEXT DATA {B_BUTTON}CANCEL` 右对齐 236 |
| 立绘 | `icons.front(species)` 64×64 原尺寸在 (152,24)（不再是半尺寸） |
| 图鉴文 | y 96 起、行距 14，按最长行居中（`latin_width`），影色用窗口调色板的槽 2 |

数据侧（`firered-data`）：

- `DexEntryText::feet_inches()` / `pounds()`：原作的分米→英尺英寸、百克→磅
  两个公式（含 `MIN_LETTER_SPACING 5` 与「前导零变空格」的行为）；英尺的
  撇号/引号是 charmap 的 `{SGL_QUOTE_RIGHT}`/`{DBL_QUOTE_RIGHT}`（0xB4/0xB2，
  不是 ASCII 的直引号）。BULBASAUR = `  2'04"`、`  15.2`，与真机帧一致；
- 渲染侧对应加了 `draw_text_small_min_ls` / `small_width_min_ls`（最小字距）
  与 `latin_width`。

**输入**：UP/DOWN 在**见过的**物种间前后走（`DexScreen_TryScrollMonsVertical`
的 seen 位规则），B 回列表，START 重放叫声（`DexScreen_InputHandler_StartToCry`）；
A 进栖息地页（`DexScreen_DrawMonAreaPage`）留到 M669。

## 七、顺带修掉的两个数据层缺陷

1. **图鉴文只剩第一行**：`convert.py::extract_pokedex_entries` 的正则只吃
   `_(` 后的**一个**字符串字面量，而原作的描述都是相邻字面量拼接
   （`"…right\n" "from the day…\n" "The seed…"`）——全 385 条的描述以前都
   被截成第一行。现在整段捕获、`\n` 还原成真换行，385/385 都是完整三行。
2. **键位图标取错位置**：`font::keypad_icon_pixel` 用的是 `tile * 0x20` 字节，
   只有在 tile 是 16 的倍数时（A=0、DPAD_UPDOWN=0x20）才落在正确位置；
   图集其实是 128 px 宽（16 tile 一行），tile t 的起点是
   `(t / 16) * 512 + (t % 16) * 4` 字节。以前 `{B_BUTTON}` 画出来的是 START
   胶囊的右半截（列表页底部横幅因此差 20 px），`{START_BUTTON}` 更是画成了
   A/B/L 三块凑在一起。修真机帧上的 B 图标图案与图集逐像素比对后确认新公式
   （补丁后 mon page 与列表页双双 0 px）。

## 八、仍开放的

- A 的栖息地页（`DexScreen_DrawMonAreaPage`：地图 + 分布 + mini 立绘）；
- 图鉴表页其余行（A-Z / TYPE / LIGHTEST / SMALLEST 与九个栖息地子页）；
- `DexScreen_DexPageZoomEffectFrame` 的进场（原作淡入 + 面板缩放，端口目前
  直接画终态）。
