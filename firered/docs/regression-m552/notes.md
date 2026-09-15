# M552：窗口像素缓冲 + 字模格底 —— 控制码从"解析携带"变成"真生效"

M551 的表里 24 个控制码只有 7 条端到端生效，其余 15 条是"解析并携带"。
缺的前置就两块：**窗口自己的像素缓冲**（原作先画进 `gWindows[id].tileData`
再拷 VRAM）与**字形格的格底**（0/3 shade 出来是背景色）。这一轮两块都补上，
生效条数 **7 → 17**。

## 1. 原作那一层（行号）

- `CopyGlyphToWindow`（`src/text_printer.c:186-200`）：把字形格按
  `sFontHalfRowLookupTable`（`:156-173`）写进窗口缓冲。表的构造是
  `colors[] = {bgColor, fgColor, shadowColor}`、`lut[index] = colors[像素值]`，
  而 `sFontHalfRowOffsets`（`:16-30`）把像素值 3 折到 0 —— 所以**一个格子的
  0/3 就是背景色**、1 是字身、2 是影子。缓冲里存的是**调色板索引**，
  最后 `CopyWindowToVram` 才按窗口调色板出 RGB。
- `FillWindowPixelBuffer`（`src/window.c:369`）填整窗、`FillWindowPixelRect`
  （`:349-367`）填矩形：`CLEAR`/`CLEAR_TO`（`src/text.c:757-784`）与
  `MIN_LETTER_SPACING` 的补白（`:841-850`）都走它。
- `SHIFT_RIGHT`/`SKIP`/`SHIFT_DOWN`（`:740-747`、`:767-770`）改笔位；笔位就在
  这块缓冲的坐标系里。

## 2. 端口实现

- **firered-data**：`TextWindow`——调色板索引缓冲，`fill`/`fill_rect`/`set`/
  `at`/`put_glyph`（整格、四 shade 过表：0/3→bg、1→fg、2→shadow）。
- **app**：`draw_dialogue` 重写：先按打字机前缀把整页**重放进** `TextWindow`
  （帧帧幂等），再按 `WINDOW_PALETTE`（`graphics/text_window/stdpal_0.pal`）
  一次性 blit 到帧缓冲，最后画框线。于是：
  - `HIGHLIGHT c`：格底 = c → **文字底色真会变**（`{HIGHLIGHT RED}` 的测试里
    A 的格底是 WHITE、B 的是 [230,8,8]）；
  - `CLEAR n` / `CLEAR_TO x`：抹掉笔位所在的 span 并推进/对齐笔位
    （`ClearTextSpan(width); currentX += width`，`:757-784`）；
  - `SHIFT_RIGHT n` / `SKIP n`：笔位 x = 窗口左 + n；`SHIFT_DOWN n`：笔位 y；
  - `MIN_LETTER_SPACING n`：每个字形至少占 n 像素、补白被抹（`:841-850`）；
  - `FILL_WINDOW`：抹整窗（`:748-750`）——M551 那个"跳过已印字"的近似删掉了，
    缓冲模型下它就是一次 `fill`；
  - `COLOR`/`SHADOW`/`COLOR_HIGHLIGHT_SHADOW`：仍逐字重放（M551）。
- **副产品**：对话盒内部从端口写死的 0xF8 灰变成窗口调色板的
  `TEXT_COLOR_WHITE`（255,255,255），字身从 0x58 变成 `TEXT_COLOR_DARK_GRAY`
  （98,98,98）——因为现在**整块框内部都是窗口缓冲**，与真机同源。

## 3. 生效条数：7 → 17

| | 条数 | 是哪几条 |
|---|---|---|
| ✅ 端到端生效 | **17** | COLOR / HIGHLIGHT / SHADOW / COLOR_HIGHLIGHT_SHADOW / PAUSE / PAUSE_UNTIL_PRESS / WAIT_SE / PLAY_BGM / ESCAPE / SHIFT_RIGHT / SHIFT_DOWN / FILL_WINDOW / PLAY_SE / CLEAR / SKIP / CLEAR_TO / MIN_LETTER_SPACING |
| ⏳ 解析并携带 | 5 | FONT / RESET_FONT（端口只有一套拉丁字模，切了看不见）、PALETTE（**原作自己就把参数丢掉**，`:699-701`）、PAUSE_MUSIC / RESUME_MUSIC（缺音频后端的暂停/续播 API） |
| ❌ 端口无意义 | 2 | JPN / ENG（只有一套字宽） |

`CODE_TABLE` 的三档计数（17/5/2）由 `the_control_code_table_covers_the_decomp` 钉死。

本轮新接的两条（低成本高收益）：

- **`{PAUSE_UNTIL_PRESS}`**（`:713-717`、`:859-862`）：`RENDER_STATE_WAIT` 等
  A/B，**不画箭头**（`TextPrinterWait` 与 `…WithDownArrow` 的区别就在这）。
  打字机停住、下一次按下放行。
- **`{ESCAPE n}`**（`:736-739`）：后面那个字符改印字形 `0x100 + n`——与 charmap
  的 `{LV_2}`/`{NO}`/`{PP}` 同属扩展字形那一类。画字时用一个"待印字形"槽，
  笔位按 `LatinFont::width(0x100+n)` 推进。
- **`{WAIT_SE}`**（`:718-720`、`:902-905`）：`RENDER_STATE_WAIT_SE` 等音效放完。
  端口把这条交给游戏（进事件流），游戏用声音总线里那条 SE 自己的长度
  （`gSongTable` 的 `frames`）填 `Dialogue::se_wait`，打字机逐帧倒计时。

## 4. 测试（撤销即红的口子）

- data 不变（表的三档计数改成 17/5/2）。
- app +3：
  - `the_window_codes_move_the_pen_and_wipe_spans`：`{SHIFT_RIGHT 60}` 让第二个
    字落在窗口 x=60、`{SHIFT_DOWN 20}` 整格下移、`ABCDE{SHIFT_RIGHT 7}{CLEAR 30}F`
    把 ABCDE 抹掉并把 F 打在抹除区之后、`{MIN_LETTER_SPACING 20}` 让两字相隔
    20px（而不是 7px）。**撤销即红**：把 `TextWindow::fill_rect` 调成空实现，
    或把笔位/间距那几行去掉，本测试 FAILED。
  - `the_highlight_code_paints_the_glyph_cells`：`{HIGHLIGHT RED}` → A 的格底
    WHITE、B 的格底 [230,8,8]。**撤销即红**：`put_glyph` 里把 shade 0/3 跳过
    （M551 的行为）→ FAILED。
  - `the_escape_and_wait_se_codes`：`{ESCAPE 0x05}X` 印的是 `{LV_2}` 那个连字
    （0x105），后面的 `Q` 因此落在别处；`{WAIT_SE}` 把「游戏填进来的帧数」耗尽
    才继续。
- 既有的 `the_pause_and_fill_codes_hold_the_printer` 改成断言「抹掉的行是
  `TEXT_COLOR_WHITE`」（窗口自己的底色），不再断言旧的 0xF8。

## 5. 证据帧（`docs/regression-m552/`）

`shots.py` 一趟两个屏（Pallet 的 sign lady 与自家门牌），`before/` 是 M551 末
（`c204cee`）的二进制跑同一脚本：

| 帧 | 修前 | 修后 |
|---|---|---|
| `1-lady` | 框底 0xF8、字身 0x58 | 框底 `TEXT_COLOR_WHITE` 255、字身 `TEXT_COLOR_DARK_GRAY` 98（红字不变，因为发言者颜色 M551 已接） |
| `2-sign` | 同上（中性深灰） | 同上 |

`compare.py` 出并排图 `side-by-side.png`：两屏各 ~9900/11520 像素变化——整块
框内部换了颜色，正是"从端口自己画"改成"走窗口调色板"的直接后果。

## 6. 仍未做（即"解析并携带的 5 条"各缺什么）

- `FONT`/`RESET_FONT`：端口只有一套拉丁字模（`latin_normal` == `latin_male` ==
  `latin_female`，M551 验过），`{FONT_SMALL}` 要在对话盒里真生效得让打印机
  能切到 8×16 的小字体（数据里对话文本没有用它，只有游戏城那几屏用，
  而它们各自的渲染器已实现）。
- `PALETTE`：**原作自己就是空操作**（`:699-701` 读了参数就扔），端口照做；
  想要"文字底色"应该用 `HIGHLIGHT`（本轮已生效）。
- `PAUSE_MUSIC`/`RESUME_MUSIC`：要音频后端的 `m4aMPlayStop`/`m4aMPlayContinue`
  等价 API（现在 `SfxBus` 只有 `bgm`/`fade_music`/`music_playing`）。
- 另外两条本来就无意义：`JPN`/`ENG`。

## 7. 回归

- `cargo test -p firered-data` **239**、`-p firered-app` **875**
  （M551 末 871 + 3 条本轮 + 1 条改为窗口底色）、`--features audio` 见 PROGRESS；
- visual oracle 十九场景 / 校准、内容回归 13/13、playthrough m01–m05
  （结果见 `../PROGRESS.md` 的 M552 条目；十九屏里没有对话盒，本轮对其无影响）。
