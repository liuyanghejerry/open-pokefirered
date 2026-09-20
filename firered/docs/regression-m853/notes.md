# M853 — 文本光标精灵：原作素材 + 相位 + OBJ 那一半的调色板

## 缺口

M852 第五节自己记的那条：Controls Guide / Pikachu 页那颗**文字光标**，端口画的是
消息框那颗**下箭头 tile**（`down_arrows.png` 的第一格，10x12），原作那颗是**精灵**
素材 —— `CreateTextCursorSprite` 走 `sSpriteSheets_TextCursor[0]` =
`sDoubleArrowTiles1` = `graphics/fonts/down_arrow_3.4bpp`（src/text.c:1313-1323）。
形状差几像素，`(d)` 层当时把它的框排除掉（35 帧合计 593 px）。同一节末尾还留了一句
"`text_cursor_y2` 的相位可能也差 1 帧，但素材不对就没法单独验"。

这一轮把两件事一起收：素材换成原作那张、相位用真机帧号量出来 —— 量的时候又翻出第三件
事：**淡入的时候精灵的调色板比背景慢一帧**（`objPaletteToggle`）。`(d)` 层恢复整屏门控。

## 一、原作那一颗精灵

### 1. 素材、调色板、模板

| 项 | 位置 / 事实 |
|---|---|
| 表 | `sSpriteSheets_TextCursor[]`（src/text.c:52-57）：sheet 0 = `sDoubleArrowTiles1`、sheet 1 = `sDoubleArrowTiles2` |
| sheet 0 | `graphics/fonts/down_arrow_3.4bpp`（:32）—— 三个调用点都传 sheetId 0 |
| sheet 1 | `graphics/fonts/down_arrow_4.4bpp`（:33）—— **全仓库没有第二个调用点**：`CreateTextCursorSprite` 只有 `sheetId & 1` 这一位能选到它，`oak_speech.c:779` / `:968` / `field_specials.c:2488` 全传 0。抽出来了，没画 |
| 调色板 | `sSpritePalettes_TextCursor[0] = gStandardMenuPalette`（:59-63、src/new_menu_helpers.c:25 = `std_menu.gbapal`）= 端口 `text_codes::WINDOW_PALETTE` |
| 模板 | `sSpriteTemplate_TextCursor`（:65-75）：`gOamData_AffineOff_ObjNormal_16x16`、无动画、回调 `SpriteCB_TextCursor` |
| 造 | `CreateSprite(&sSpriteTemplate_TextCursor, x + 3, y + 4, subpriority)`（:1318），`oam.priority = priority & 3`、`sDelay = CURSOR_DELAY`（:1321） |
| 调用点 | `oak_speech.c:779` Controls Guide `(0, 230, 149, 0, 0)` → 格子 (225,145)；`oak_speech.c:968` Pikachu 页 `(0, 226, 145, 0, 0)` → (221,141)（外加 `oam.objMode = ST_OAM_OBJ_BLEND`）；`field_specials.c:2488` 盲文板 `(0, VAR_0x8004 + 27, VAR_0x8005, 0, 0)` |

消息框那颗（`TextPrinterDrawDownArrow`，src/text.c:471）是**窗口 tile**，另一回事 ——
本切片没动，`game.rs` 的 `draw_down_arrow` 照旧。

### 2. 形状（16x16 一格里，箭头在第 3..8 行）

```
down_arrow_3（sheet 0，实际用的）      down_arrow_4（sheet 1）
 3 4444444442......                    3 2222222229......
 4 2444444422......                    4 9222222299......
 5 .24444422.......                    5 .92222299.......
 6 ..244422........                    6 ..922299........
 7 ...2422.........                    7 ...9299.........
 8 ....22..........                    8 ....99..........
```

4 = 调色板 index 4 红、2 = index 2 深灰（阴影）；sheet 1 那支全是灰（2/9）。
一支箭一共 **40 个不透明像素**（后面 40 px 那个数就是它）。

### 3. 回调与节拍

`SpriteCB_TextCursor`（:1284-1311）+ `CURSOR_DELAY = 8`（:11）：

```c
if (sprite->sDelay) sprite->sDelay--;      // 只是倒数
else { sprite->sDelay = CURSOR_DELAY;      // 步进时才回填
       switch (sprite->sState) { case 0: y2 = 0; … case 1: y2 = 1; case 2: y2 = 2; case 3: y2 = 1; sState = 0; return; }
       sprite->sState++; }
```

回填发生在**步进那一趟**，所以步子是第 9、18、27、36… 次回调，不是每 8 帧一次：
第 9 次写 0（看不出来）、第 18 次才第一次把 `y2` 抬到 1。序列 1, 2, 1, 0，周期 36 帧。

## 二、相位：真机帧号

无存档那条路（和 (d) 层同一套输入：`wait 1750; tap A`），ROM 一发连拍、端口一帧一次
CLI，比端口 tick `P` 与 ROM 标签 `P + 2`（M851/M852 的老账：整条链早 2 帧）。箭头墨水
的位置（红像素的行）：

| ROM 标签 | 墨水行 | y2 |
|---|---|---|
| 1913..1922（1912 及之前整屏太黑，量不出红像素） | 148..153 | 0 |
| 1923..1931 | 149..154 | 1 |
| 1932..1940 | 150..155 | 2 |
| 1941..1949 | 149..154 | 1 |
| 1950..1958 | 148..153 | 0 |
| 1959..1967 | 149..154 | 1 |
| 1968..1972 | 150..155 | 2 |

也就是**第一次抬到 1 是在标签 1923**，之后每 9 帧一格。

端口的钟 `guide_frames`：建 `IntroScene` 那一帧（tick 1906 = 标签 1908 = ROM 的 case 10）
起 4（`NEW_GAME_GUIDE_HEAD_START` 3 + 一帧 +1）。精灵是 case 7 造的，而它的 OAM 又在
回调之后一帧才画出来（和端口对寄存器/调色板用的那套"写这一帧、下一帧才画"是同一条），
两条合起来：tick `P` 上画的是回调跑了 `guide_frames - 1` 次的样子。第 18 次回调抬到 1
—— 于是第一次抬起来的 tick 就是 `guide_frames` **19**（tick 1921 = 标签 1923 ✓），式子
是 `t = frames - 19`、步长 9。

M852 记的"年龄 16 还是 17"就是这么回事：`sDelay` 的 8 是有回填的 8，加上精灵慢的那一帧，
落到端口钟上是 19。

## 三、顺带量出来的：精灵的调色板慢一帧

`UpdateNormalPaletteFade`（src/palette.c:393-440）**一帧只混一半**：
`gPaletteFade.objPaletteToggle` 为假走 BG 调色板、为真走 OBJ 那 16 个，`y` 只在 OBJ
那一趟之后才步进。所以每一格淡入淡出里，**精灵的调色板比背景慢一帧**：

* 标签 1914：背景最亮的 BG 像素 90（系数 10），箭头只有 57（系数 12）；
* 标签 1924：背景已经 255（系数 0），箭头还停在 198（系数 2）。

端口把 fade 当整屏后期处理（`IntroScene::draw` 里那两遍），所以换完素材、没补这一帧时，
量到的就是它：探针里 tick 1908..1924 的偶数帧**各差 40 px**（(d) 那 35 帧里 8 帧、合
320 px），奇数帧是 0 —— 每两步里差一步，步子在两者之间错开。

## 四、落地

`tools/firered-asset-converter/convert.py`

* `extract_text_window` 多抽 `down_arrow_3.bin` / `down_arrow_4.bin`（`_png_4bpp`，
  各 128 字节，docstring 里记了 sheet 1 没人用）；
* `write_text_window_gen` 生成 `TEXT_CURSOR_TILES` / `TEXT_CURSOR_ALT_TILES` 两个
  `include_bytes!`（后者注明"原作从不加载它，端口没有画它的地方"）。

`crates/firered-data/src/text_window_gen.rs` 重新生成（+2 常量、15 行）。

`crates/firered-app/src/game.rs`

* 新 `draw_text_cursor(fb, box_x, box_y, y2, pika_fade, entry)`：按 `TEXT_CURSOR_TILES`
  画 16x16、index 0 透明、颜色取 `WINDOW_PALETTE`；两个 fade 系数在 5bit 域里压上，
  算式和 `IntroScene::draw` 对整屏那两遍完全一样（所以它画出来的像素就是"这颗精灵
  真有自己那份调色板"时后期处理会留下的像素）。
* `text_cursor_y2`：`- 19`、步长 9（原来 `- 17`、步长 8）。
* 新 `IntroScene::text_cursor()`：哪一屏有这颗精灵（guide 三页 (225,145)、Pikachu 三页
  (221,141)，Oak speech 没有）、`y2` 多少。两个 `draw_intro_*` 里不再画它，改到
  `IntroScene::draw` 的两次 fade **之后** —— 它是 OBJ，走的是另一条时间线。
* 新字段 `pika_fade_prev` / `guide_entry_prev`（"上一帧背景用的那份系数"），
  `update` 开头留底；`Game::tick` 建 intro 时把 `guide_entry_prev` 起在 16
  （case 7 那次 `BlendPalettes(PALETTES_ALL, 16, RGB_BLACK)` 也把 OBJ 那一半压黑了）。
* 盲文板那条没动，只把 `BrailleCursorToggle` 的注释补上这颗精灵的名字（M580 记的缺口）。

`scripts/main_menu_compare.py`

* `(d)` 层去掉 `CURSOR_BOX` 排除，改整屏逐帧门控；report 里不再有 `cursor_box_*`，
  `worst_frame_diff` 就是整屏的数。

## 五、对照

**探针**（一次性，`/tmp/m853-probe/probe.py`：ROM 一发连拍 + 端口一帧一次 CLI，比
端口 tick 与 ROM 标签 +2）：

| 范围 | 结果 |
|---|---|
| tick 1886..1970 / 标签 1888..1972（85 帧） | **每帧整屏 0 像素**（含光标框） |
| 换格点 | 两边的 0→1、1→2、2→1、1→0 全落在同一帧上（tick 1921 / 1930 / 1939 / 1948 / 1957 / 1966） |

`main_menu_compare.py`（门控）：`(d)` 层 35 帧（标签 1891..1925）**最坏一帧 0 像素**，
光标框不再排除（M852 时是"排除掉 593 px、框外 0"）。其余两层与 M852 相同
（menu 两态各 0；no_save 只报告）。

## 六、电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1277 passed / 0 failed / 8 ignored**（+1：`the_text_cursor_sprite_lands_on_the_roms_box`；`the_text_cursor_bobs_on_its_own_clock` 按新的节拍重写） |
| `cargo test -p firered-data --lib` | **311 passed** |
| `python3 scripts/boot_compare.py --output /tmp/boot-cmp-m853` | verdict: **pass**（54 帧全 0） |
| `python3 scripts/title_compare.py --output /tmp/title-cmp-m853` | verdict: **pass**（startup 层 51 帧全 0；settled 层按老规矩只报告） |
| `python3 scripts/main_menu_compare.py --output /tmp/m853-menu --rom-sav /private/tmp/m851b/rom.sav` | verdict: **pass**（menu 两态各 0；no_save 报告；**handover 35 帧最坏 0**、`{"rom_x": 1891, "ours_x": 1889, "worst_frame_diff": 0}`） |
| `python3 scripts/content_regression.py` | **37/37 pass** |

## 七、还欠的 / 不确定

* **盲文板那颗没画**：`field_specials.c:2488` 的 `BrailleCursorToggle` 在端口里仍是
  no-op（M580 记的缺口）—— 素材与画法这一轮已经有了（`draw_text_cursor`），差的是
  盲文页自己的窗口坐标（`VAR_0x8004 + 27`、`VAR_0x8005`）与 `sBrailleTextCursorSpriteID`
  的生命周期，没 oracle 就没动。
* **`down_arrow_4` 抽了但没画**：ROM 里没有调用点（`sheetId & 1` 只有 0 用过），
  端口也没有画它的地方。
* **Pikachu 页那颗另外两件事没验**：
  1. `oam.objMode = ST_OAM_OBJ_BLEND`（src/oak_speech.c:969）—— 半透明 OBJ 要和下层
     做 alpha 混合，端口没做这一层（没有覆盖 Pikachu 页的 oracle）；
  2. `pika_frames` 的零点：端口是在菜单那次翻页（`self.page += 1`）的下一帧起钟，
     而 ROM 在页面切过去之前还有一次"先淡出到黑"（`Task_ControlsGuide_ChangePage`
     → `Task_ControlsGuide_Clear` → `LoadPage1`，`BeginNormalPaletteFade(…, 2, 0, 16, 0)`
     约 16 帧）端口没建模，所以那颗精灵的年龄起点与 ROM 差着这一段。本切片只保证它和
     `guide_frames` 用同一套公式。
* **OBJ 那一半的淡入只补在光标上**：Pikachu 三件套（body / ears / eyes，也是 OBJ）在同一次
  淡入里也会慢一帧；端口没有覆盖那段画面的 oracle，没动。
* **`(d)` 层仍是 35 帧**（标签 1891..1925）：再往后是 Controls Guide 的安定画面与翻页，
  属于 M593+ 那层。
