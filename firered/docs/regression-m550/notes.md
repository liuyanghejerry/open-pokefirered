# M550：对话窗口的 `\l` 上滚（CHAR_PROMPT_SCROLL）+ 命名键盘 SYMBOLS 页

M549 的 notes 留了两条：`\l`（71 处告示/台词用它，此前按字面量打印）与命名键盘
的 SYMBOLS 页。这一轮两条都做完。

## 1. `\l` = CHAR_PROMPT_SCROLL（原作 `0xFA`）

`charmap.txt` 第 87 行附近：`'\l' = FA @ scroll up window text`；
`include/characters.h:177` 的注释把语义写全了 ——
`#define CHAR_PROMPT_SCROLL 0xFA // waits for button press and scrolls dialog`。
端口的 `GameText::pages()` 此前只认 `\n`/`\p`，`\l` 落到 `Some(other)` 分支变成
字面量：`\` 没有字形画成 8px 空档，后面还跟一个 `l`，屏幕上是
`LEADER: ERIKA\lThe Nature-Loving P…`（被裁掉）。

### 照原作的状态机（src/text.c）

| 原作 | 端口 |
|---|---|
| `case CHAR_PROMPT_SCROLL: state = RENDER_STATE_SCROLL_START`（:800-801） | `GameText::pages()` 把 `l` 记成 `Page::scrolls`（该行结束后滚） |
| `RENDER_STATE_SCROLL_START`：`TextPrinterWaitWithDownArrow` 画 ↓ 并等 **A/B 新按下**（:872-880），然后 `scrollDistance = maxLetterHeight + lineSpacing`、`currentX` 回窗口左边、**`currentY` 不动** | `Dialogue::scroll_wait()` 停靠（`tick` 不再揭字），`waiting_press()` 让 ↓ 亮，`advance()` 启动滚动 |
| `RENDER_STATE_SCROLL`：每帧 `ScrollWindow(win, 0, sWindowVerticalScrollSpeeds[textSpeed], bg)` 直到走满一行（:881-899）；`sWindowVerticalScrollSpeeds` = SLOW 1 / MID 2 / FAST 4 px（:36-40） | `Dialogue::tick_scroll(speed)`，**每帧都跑、不看输入**（原作这一状态不读手柄）；距离 = 端口自己的一行 16px |
| `ScrollWindow` 只搬**窗口自己**的像素，框线不在窗口里（src/window.c:400-430） | `draw_dialogue` 减去抬升量并把绘制裁在框内（此前只在屏幕边界裁） |

要点：`\l` **不是换行**——它是"把这一行顶到窗口第一行、后续文字接着打在第二行"。
行高方面原作是 14px（FONT_NORMAL `maxLetterHeight 14 + lineSpacing 0`，
`new_menu_helpers.c:82-88`），端口的对话盒本来就把两行画在相隔 16px 的位置
（16px 字形格），所以滚动距离取它自己的一行 16px，落点才对齐。

### 数据层（`firered-data`）

`GameText::pages()` 现在返回 `Vec<Page>`：

```rust
pub struct Page { pub lines: Vec<String>, pub scrolls: Vec<usize> }
```

- `scrolls[k]` = "这一行的 `\l` 在它之后滚动"；`\l` 同时结束当前行
  （原作里 `\l` 也总是行尾，见下面的语料普查）。
- 查询：`char_len()`（**字符**数，不是字节：`é` 占一帧，和原作的字形计数一致）、
  `chars_before(line)`、`top_line(scrolls_done)`（滚完 `n` 次后窗口第一行是第几行）、
  `scroll_pending(scrolls_done, revealed)`（停靠判定）。
- `Page` 对 `Vec<String>` 做 `Deref` 并实现 `IntoIterator for &Page`，所以只读文本的
  老读者（开场子页、调试 dump、测试的 `pages.iter().flatten()`）一行都不用改。

### 语料普查（为什么这个模型够用）

把全部地图 NPC/告示 + `story_text` 分支行扫一遍，带 `\l` 的页只有两种形状：

| 形状 | 页数 | 例 |
|---|---|---|
| `…\n…\l…`（`\l` 在第 1 行之后，全页 1 个） | 74 | `Ha-haha!\nNot laughing!\lHa-hay fever!` |
| `…\n…\l…\l…`（两个 `\l`，各在行尾） | 2 | `Finally!\nThe ultimate TRAINERS of the\lPOKéMON LEAGUE are ready to\ltake on all comers!` |

两种都被 `top_line()`/`scroll_pending()` 的通用式覆盖（第二条实测：两次滚动后
第一行分别是 L1、L2）。

### 证据帧（`docs/regression-m550/`）

`shots.py` 一趟驱动三屏，`before/` 是**修前二进制**（`git checkout` 回 M549 的
`font.rs`/`lib.rs`/`game.rs` 再 build）跑同一脚本：

| 帧 | 修前 | 修后 |
|---|---|---|
| `1-sign`（Celadon 道馆牌，按一次） | `LEADER: ERIKA\lThe Nature-Loving P…`（字面量 + 裁剪） | `LEADER: ERIKA` + ↓（停靠在 `\l`） |
| `2-scrolling`（滚动进行中） | 无（框已关） | 整块内容上移 4px（实测墨水行带 125..133→121..129） |
| `2-scrolled`（滚完） | 框已关，屏上是地图 | `LEADER: ERIKA` / `The Nature-Loving Princess!` |
| `3-symbols`（命名键盘符号页） | `!? -/` 与 `. ,`（裁过的页） | `!?♂♀/-` 与 `…“”‘'`（原作那 24 个键） |
| `4-typed`（按撇号键后） | 姓名行只有 `RED` | 姓名行多了 `'` |

`compare.py` 生成并排图 `side-by-side.png` 并打印差值（489 / 10560 / 202 / 129 px）。
调试协议新增 `dscroll`（`done`/`px`/`running`/`wait`/`top`），证据帧就是按它抓的
（"停靠在 `\l`"与"上移 4px"都是从这个字段读出来的，不是靠肉眼看图）。

## 2. 命名键盘 SYMBOLS 页

`src/naming_screen.c:378-392` 的 `sKeyboardChars` 逐行：

```c
[KEYBOARD_LETTERS_UPPER] = { __("ABCDEF ."), __("GHIJKL ,"), __("MNOPQRS"), __("TUVWXYZ") },
[KEYBOARD_LETTERS_LOWER] = { __("abcdef ."), __("ghijkl ,"), __("mnopqrs"), __("tuvwxyz") },
[KEYBOARD_SYMBOLS]       = { __("01234"), __("56789"), __("!?♂♀/-"), __("…“”‘'") }
```

`KB_PAGES` 现在就是这四行（不再补空格），列数按 `sPageColumnCounts`（:396-403）
`[8, 8, 6]` —— 符号页只有 6 列，光标的行宽 `row_len()` 按页取。取键从
`as_bytes()[col] as char` 改成 `chars().nth(col)`：**撤销这条即红**——按字节索引时
符号页第一格打出来的是 `â`（`…` 的首字节）而不是 `…`。空键（短行末列）按下无反应。

字形早在字模里：`! ? ♂ ♀ / - … “ ” ‘ '` 分别是 0xAB..0xB6 那一带，M549 修好
charmap 读取器后 `'` 也进了表。`=`（0x35）有字形但**原作的键盘表里没有它**，
所以没有加键。

## 3. 测试

- data：`game_text_l_scrolls_instead_of_printing` —— 解析（`l` 断行 + 记行号）、
  `top_line`/`chars_before`/`char_len`、停靠条件的边界（差一个字符不算停靠）。
- app：
  - `the_l_scroll_waits_for_a_press_then_moves_one_line`（直接驱动 `Dialogue`）：
    打到 `\l` 停住 → 「停靠时 tick 不再揭字」→ 按下 → 8 帧 × 2px 走满 16px →
    `top_line()` 变 1 → 剩下的打完才算完页 → 再按一下关框；滚动中的按下被吞掉。
  - `the_signs_l_scroll_paints_the_scrolled_box`（真告示 + 像素）：滚动前的框 ==
    只印那两行的框；滚动后 == 印 `LEADER: ERIKA` + 公主行的框。
  - `the_running_scroll_never_paints_over_the_frame`：滚到半行时，框以上一个像素
    都没被画到（哨兵底色对比）。
  - `the_naming_keyboard_pages_are_the_reference_layout`：三页行内容、`[8,8,6]`
    列数、每个键都有字形。
  - `the_symbols_page_types_its_glyphs`：真开开场命名屏，PAGE×2 到符号页，
    打字得到 `…`、`'`、`♂`，空键无反应，6 列换行。
- **撤销即红已验证**：把 `l` 的处理改回字面量 ⇒ 3 条 app + 1 条 data 全 FAILED；
  把键盘取键改回字节索引 ⇒ `the_symbols_page_types_its_glyphs` FAILED（打出来 `â`）。
- 既有测试助手相应放宽：`close_dialogue` 40→200、`until_choice` 48→200 次按键
  （每个 `\l` 要一次按下 + 它自己的动画帧，而测试的 `press` 就是 1 帧）。
  **不给助手插空闲帧**——那会让游荡 NPC 在测试里走开（本轮踩过：
  屋顶卖饮料的女孩走到两格外，`thirsty_girl` 那条测试因此误判）。

## 4. 回归

- `cargo test -p firered-data` **234**（229 基线 + M549 的四条 + 本轮一条）、
  `-p firered-app` **866**（861 + 3 条 `\l` + 2 条键盘）；
- visual oracle 十九场景 / 校准、内容回归 13/13、playthrough m01–m05
  （结果见 `../PROGRESS.md` 的 M550 条目）。
