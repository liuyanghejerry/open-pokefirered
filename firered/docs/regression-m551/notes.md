# M551：控制码全表 + `{COLOR}` 一族 + NPC 台词颜色（FONT_MALE/FONT_FEMALE）+ 键盘列位

M550 的 notes 留了三块：`\f`/`\c` 一族控制码、命名键盘的列位、`FONT_MALE`/
`FONT_FEMALE`。三块都做完了。控制码的**全表**是本轮的产出之一，落在
`crates/firered-data/src/text_codes.rs::CODE_TABLE`（代码里的表就是下面这张）。

## 1. 控制码：真身在 `src/text.c` 的字节流

原作打印机（`src/text.c:638-800`）走的是**字节流**：字模字节就画，`0xFC`
（`EXT_CTRL_CODE_BEGIN`）后面跟着码字节，每个码再从流里吃掉自己的参数。
`charmap.txt` 把这些字节串起了名字，所以转换后的文本是一串 `{NAME}` token，
按同一套规则解码（`GameText::pages()`）。两种写法都要支持：
`{FONT_MALE}` 自带参数（`FC 06 04`），`{PLAY_BGM}{MUS_OBTAIN_BADGE}` 则把参数
写成**下一个 token**（`04 01` → 小端 id 260）——正合 259 这个数字：
`MUS_OBTAIN_BADGE` 在端口的歌曲表里就是 260。

### 全表（`include/characters.h:225-250`，行号指 src/text.c）

| 码 | 名字 | 参数 | 原作行为（行号） | 本端口 |
|---|---|---|---|---|
| 0x01 | `COLOR` | 1 色 | `fgColor = 参数`，重建半行查找表（:675-679） | ✅ 逐字上色 |
| 0x02 | `HIGHLIGHT` | 1 色 | `bgColor = 参数`（:680-684） | ⏳ 解析并携带；对话盒不是用字模格拼的，底色由框自己画 |
| 0x03 | `SHADOW` | 1 色 | `shadowColor = 参数`（:685-689） | ✅ 逐字上色 |
| 0x04 | `COLOR_HIGHLIGHT_SHADOW` | 3 色 | 三个一起设（:690-698） | ✅ |
| 0x05 | `PALETTE` | 1 字节 | 读了就扔（:699-701） | ⏳ 照原作扔 |
| 0x06 | `FONT` | 1 字体 id | `glyphId = 参数`（:702-705） | ⏳ 解析；端口只有一套拉丁字模，切了看不见 |
| 0x07 | `RESET_FONT` | — | 回打印机自己的字体（:706-707） | ⏳ 同上 |
| 0x08 | `PAUSE` | 1 帧数 | `delayCounter`，`RENDER_STATE_PAUSE`（:708-712、:906-911） | ✅ 卡帧 |
| 0x09 | `PAUSE_UNTIL_PRESS` | — | `RENDER_STATE_WAIT` 等 A/B（:713-717） | ⏳ 解析；`\l`/`\p` 的停靠已实现，这条要单独接 |
| 0x0A | `WAIT_SE` | — | `RENDER_STATE_WAIT_SE` 等音效放完（:718-720、:902-905） | ⏳ 解析；要接声音总线的时长 |
| 0x0B | `PLAY_BGM` | 2 字节 | `PlayBGM(小端 id)`（:721-728） | ✅ 同一帧交给 `SfxBus::bgm` |
| 0x0C | `ESCAPE` | 1 字节 | 下一个字形是 `0x100 + 参数`（:736-739） | ⏳ 解析；扩展字形端口按名字取 |
| 0x0D | `SHIFT_RIGHT` | 1 x | `currentX = 窗口 x + 参数`（:740-743） | ⏳ 解析；端口按行排版，没有逐字笔位 |
| 0x0E | `SHIFT_DOWN` | 1 y | `currentY = 窗口 y + 参数`（:744-747） | ⏳ 同上 |
| 0x0F | `FILL_WINDOW` | — | `FillWindowPixelBuffer(窗口, bgColor)`（:748-750） | ✅ 抹窗：它之前的字不再画 |
| 0x10 | `PLAY_SE` | 2 字节 | `PlaySE(小端 id)`（:729-735） | ✅ 同一帧交给 `SfxBus::play` |
| 0x11 | `CLEAR` | 1 宽 | 抹掉笔位起 `宽` 像素、笔位右移（:757-766） | ⏳ 解析；无窗口像素缓冲 |
| 0x12 | `SKIP` | 1 x | `currentX = 窗口 x + 参数`（:767-770） | ⏳ 同上 |
| 0x13 | `CLEAR_TO` | 1 x | 抹到 `窗口 x + 参数`（:771-784） | ⏳ 解析（游戏城那几屏在各自的渲染器里已按它排版） |
| 0x14 | `MIN_LETTER_SPACING` | 1 间距 | `minLetterSpacing = 参数`（:785-787） | ⏳ 解析；端口字距固定 |
| 0x15 | `JPN` | — | `japanese = TRUE`（:788-790） | ❌ 端口只有一套字宽 |
| 0x16 | `ENG` | — | `japanese = FALSE`（:791-793） | ❌ 同上 |
| 0x17 | `PAUSE_MUSIC` | — | `m4aMPlayStop(&gMPlayInfo_BGM)`（:751-753） | ⏳ 解析；要一个音频后端 API |
| 0x18 | `RESUME_MUSIC` | — | `m4aMPlayContinue`（:754-756） | ⏳ 同上 |

（✅ = 端到端生效 7 条；⏳ = 解析并携带、盒子里不动 15 条；❌ = 端口无意义 2 条。
`CODE_TABLE` 里每行的 `Status` 就是这三档，`the_control_code_table_covers_the_decomp`
把计数钉死。）

端口语料里真正用到的码只有 4 个：`{FONT_*}`、`{PAUSE}`、`{PLAY_BGM}`、
`{PAUSE_MUSIC}`/`{RESUME_MUSIC}`（都在道馆徽章台词与游戏城那几屏），
`{CLEAR_TO}` 6 处（credits + 游戏城，各自的渲染器已实现）。`\l`/`\p`/`\n`
是 `CHAR_*`（0xFA/FB/FE），M550 已实现。

## 2. `{COLOR}` 一族与逐字上色

原作是**印一个字换一次色**：`GenerateFontHalfRowLookupTable(fg, bg, shadow)`
在控制码处重建，之后的字形按新表取窗调色板的槽。端口照这个语义：
`Dialogue::colors_at(base, 已印字数)` 从**基色**（发言者的颜色 + LIGHT_GRAY 影子）
开始，重放 `Page::events` 里它之前的 `{COLOR}`/`{SHADOW}`/
`{COLOR_HIGHLIGHT_SHADOW}`，再取 `WINDOW_PALETTE`（对话窗自己的 16 色，
`graphics/text_window/stdpal_0.pal`）的 RGB 画字——所以半行中途的 `{COLOR RED}`
只染它后面的字，前面的字保持原色。

## 3. `FONT_MALE`/`FONT_FEMALE`：英文版里它们是**颜色**

三张字模 PNG（`latin_normal/male/female.png`）**逐字节同 SHA**、三张宽度表
512 项全等、`new_menu_helpers.c` 里三者的 fg/bg/shadow 都是 2/1/3 ——
也就是说切字体在英文版里**画面上什么都不会变**。真身是发言者的颜色：

- `ContextNpcGetTextColor()`（`field_specials.c:1548-1570`）先看脚本设的
  `gSpecialVar_TextColor`，没有就取**被选中的对象事件**的精灵 id，查
  `sTextColorTable`（`dynamic_placeholder_text_util.c:11-126`，每个**精灵 id 对**
  两个半字节，偶数 id 在低半字节）；
- `GetDialogBoxFontId()`（`menu_helpers.c:237-243`）把颜色映射成字体 id；
- `AddTextPrinterDiffStyle()`（`new_menu_helpers.c:422-437`）开印：
  男 NPC → `FONT_MALE` + `TEXT_COLOR_BLUE`、女 NPC → `FONT_FEMALE` +
  `TEXT_COLOR_RED`、宝可梦/中性 → `FONT_NORMAL` + `TEXT_COLOR_DARK_GRAY`，
  影子统一 LIGHT_GRAY、底 WHITE。

（`data/maps/PalletTown_RivalsHouse/text.inc:64-70` 的 `#ifdef BUGFIX` 注释写明了
这件事："The localizers missed what should be a textcolor change in the
localizations." —— 日文版换字体、英文版换颜色，而英文 ROM 的 `#else` 分支里
那些 `{FONT_NORMAL}`/`{FONT_FEMALE}` token 是**不会变色的遗留**，所以端口把
`{FONT_MALE}` 当"同一套字"处理是对的。）

端口实现：抽取器新增 `extract_npc_text_colors`，把
`constants/event_objects.h` 的精灵 id 与 `sTextColorTable` 合成
`assets/npc_text_colors.json`（152 条，键是本端口的精灵名 `woman_1`）；
`text_codes::npc_text_color(精灵名)` 查表（表外中性 = 原作的越界分支）；
`FireRedGame.speaker_color` 每次 A 键交互开头归中性
（`ResetContextNpcTextColor`），面对面是 NPC 就取它精灵的颜色，分支行
（`say_branch_line*`）按脚本名找到 NPC 同样上色；画字时它是基色。

## 4. 命名键盘的列位

`sPageColumnXPos`（`naming_screen.c:405-409`）：字母页
`{0,12,24,56,68,80,92,123}`（三三 + 五、中间两处 32px 空档）、符号页
`{0,22,44,66,88,110}`（六键等距 22px）。端口从自己的 12px 边距起按这些偏移画，
字形格仍是 16px（与 ROM 字宽一致）；`{PAGE,DEL,END}` 那一行保持端口自己的 60px。

## 5. 测试（撤销即红的口子都验过）

- data +5：①24 个码全用上的一份文本 → 逐条钉解码顺序与"已印字数"偏移，
  含 `{PLAY_SE}{SE_SELECT}`、`{PLAY_BGM}{MUS_OBTAIN_BADGE}` 的**参数自带 token**
  写法；②真文本 Pewter 徽章台词 → `Font(2) → PauseMusic → PlayBgm(260) →
  Pause(0xFE) → Pause(0x56) → ResumeMusic` + 末页 `Font(4)`；③全表：0x01..0x18
  无缺、名字都在 charmap 里、参数个数对、三档计数 7/15/2；④精灵颜色表
  （`youngster`→男、`lass`/`woman_1`/`little_girl`→女、表外中性）+ 调色板 16 色；
  ⑤…（`game_text_pages`/`strips_placeholders` 随 `{TOKEN}` 语义更新）。
- app +5：①`plain{COLOR RED}red{SHADOW GREEN}!` 的框里同时有 DARK_GRAY（前半）、
  RED（后半）、GREEN（感叹号影子）与开场的 LIGHT_GRAY；②`{PAUSE 5}` 卡 5 帧、
  第 6 帧继续，`{FILL_WINDOW}` 之前的字不再画；③徽章 `{PLAY_BGM}` 端到端——
  按一次 A，声音总线里就有 `MUS_OBTAIN_BADGE`，且 `{PAUSE 0xFE}` 随即卡住；
  ④真屏：Pallet Town 的 sign lady（`WOMAN_1`）一开口 `speaker_color == Female`、
  框里是 [230,8,8]，空按一次 A 回中性；⑤键盘列位表 + 画面上前两键确实在
  x=12 与 x=34、中间 30..34 是空的。

## 6. 证据帧（`docs/regression-m551/`）

`shots.py` 一趟驱动五屏，`before/` 用**修前二进制**（`git checkout` 回 M550 的
`6dddc1e`）跑同一脚本：

| 帧 | 修前 | 修后 |
|---|---|---|
| `1-lady`（Pallet 的 sign lady，`WOMAN_1`） | 中性深灰 | **红**（`TEXT_COLOR_RED`） |
| `2-sign`（自家门牌，无发言者） | 深灰 | 深灰（不变） |
| `3-man`（胖大叔，`FAT_MAN`） | 深灰 | **蓝**（`TEXT_COLOR_BLUE`） |
| `4-symbols`（命名屏符号页） | 24px 等距网格 | 原作 `{0,22,44,66,88,110}` |
| `5-letters`（命名屏字母页） | 24px 等距网格 | 原作三三 + 五分组 |

`compare.py` 出并排图 `side-by-side.png` 并打印各屏差值像素数：
`1-lady` 206px（灰→红）、`2-sign` 186px（**颜色也变了**：从端口原来写死的
0x58 灰变成对话窗调色板的 DARK_GRAY 98,98,98 —— 这屏是对照组，说明"无发言者
仍是中性"）、`3-man` 217px（灰→蓝）、`5-letters` 1301px、`4-symbols` 950px
（两页的键位都换成了原作的列位表）。

## 7. 回归

- `cargo test -p firered-data` **239**（M550 末 234 + 5）、
  `-p firered-app` **871**（M550 末 866 + 5）、`--features audio` 见 PROGRESS；
- visual oracle 十九场景 / 校准、内容回归 13/13、playthrough m01–m05
  （结果见 `../PROGRESS.md` 的 M551 条目）。
