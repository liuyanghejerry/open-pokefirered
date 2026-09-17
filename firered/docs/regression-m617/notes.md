# M617 — 命名屏接上端口（背景/键盘/框/光标，第一层）

M616 抽出来的三层美术接到端口的 `NameEntry` 上，并拿真机帧逐块量了差距。

## 一、落上的

| 块 | 做法 | 真机对照 |
|---|---|---|
| 背景（BG3） | `naming_gen::BACKGROUND` 整屏铺 | **0 px**（条纹色 (2,20)=(247,239,198)、(2,30)=(231,222,90) 全对） |
| 键盘两页（BG2/BG1） | `KEYBOARD_2` → `KEYBOARD_1`，各按 **8/16** 与下层混（`BLDCNT` 的 `TGT2_BG1\|BG2` + `BLDALPHA(12, 8)`，`naming_screen.c:546`） | 新增 `blend_screen()`（与 `blit_intro_screen` 并列的通用 240x160 混层） |
| 键盘窗（3,10）19x8 | 填键盘调色板 13 号（实测 (123,173,198)），键面文字按**列位置**印：`24 + sPageColumnXPos[page][col] + 9`（`sPageColumnXPos` 的 0/12/24/56/68/80/92/123 → 实测真机墨迹落在列位 +11） | 键盘块 1732 → **1648 px** |
| 键光标 | `naming_gen::CURSOR`（cursor.png 16x24）在当前键的格子上 | 随键盘 |
| 输入框 + 标题框 | `draw_user_window` 画 (9,4) 16x2 的框，标题 "YOUR NAME?"；下面 (8,6) 14x2 的输入窗画名字 + 空格处的下划线 + 左侧 `input_arrow` | 框/条目块 1349 px |

单测 `the_naming_keyboard_columns_follow_the_roms_table` 改成按新布局断言（符号页前两键的
22px 间隔、标签落在 24+列+9、背景不再是平纸）。

## 二、还没做（下一轮的量尺）

真机帧 i64（命名屏稳态）逐块差：

| 块 | 差异 | 原因 |
|---|---|---|
| 顶部条 (0,0)-(240,16) | 3840 px | ROM 是 "↔MOVE ⒶOK ⒷBACK"（小字号 + 按键图标），端口还是纯蓝图条 |
| 右侧按钮 | 3015 px | lower/SELECT、BACK/ⒷBUTTON、OK/START 三组（窗口 + `page_swap_frame`/`back_button`/`ok_button` 精灵） |
| 键盘字母 | ~1648 px | 字形：ROM 用 `FONT_NORMAL_COPY_1`（等宽 12px 变体），端口用 `LatinFont` 的比例字宽 |
| 框/条目 | 1349 px | 框里的**性别图标**（`pc_icon_*`/玩家头像精灵）、`input_arrow` 与下划线的精确形状、名字的灰/白配色 |

行为侧也还没接：翻页动画（`StartPageSwapAnim` 那套）、光标闪烁与移动、
`MainState_MoveToOKButton`（按住方向把光标吸到 OK）。

## 三、M618 补：顶部条落上

`PrintControls`（naming_screen.c:1988）把 `gText_MoveOkBack` =
`"{DPAD_ANY}MOVE {A_BUTTON}OK {B_BUTTON}BACK"` 印进 `WIN_BANNER`（(0,0) 30x2
palette 11）：FONT_SMALL、右对齐到 `DISPLAY_WIDTH - 4`、颜色 {…, WHITE,
DARK_GRAY}。三个按键图形来自 keypad 表（`DrawKeypadIcon`），**D-pad 那个**在
共享 sheet 的 **(96, 4)** 格（拿真机条上的图形逐像素匹配出来的，96/96 全中）。

端口把 `draw_keypad_icon()` 提成通用工具（sheet 内任意 (ox, oy, w, h) 格子，
1 = 白、2 = 影、0 透明），条按 152 起画：D-pad + "MOVE" + Ⓐ + "OK" + Ⓑ + "BACK"。
两个坑：小字号字形的墨迹在 16 行格子的 4..11 行，所以**笔位 y = 0**（不是 4，
第一版低 4px）；图标格子本身从 y = 4 画。

真机 i64 对照：顶部条 **3840 → 531 px**，整屏 13367 → **9939 px**。
（剩下 531 px 是字距的最后一两像素与图标细节。）

下一轮：右侧三组按钮（3015 px，窗口 + `page_swap_frame`/`back_button`/`ok_button`
精灵）、键面 `FONT_NORMAL_COPY_1` 的字形（1648）、框里的性别图标与下划线（1349）。

## 四、M619 补：右侧按钮

四张精灵表抽出来（`swap_frame` 40x32、`swap_button` 32x16、`back_button`/`ok_button`
40x24，各自用自己的调色板），然后**拿真机帧做模板匹配**定位：

| 精灵 | 匹配 | 位置 |
|---|---|---|
| `back_button` | **910/910 全中** | (184, 104) |
| `ok_button` | **872/872 全中** | (184, 128) |
| `swap_frame` | 213/725 | 是子精灵拼的，直接匹配不佳 |
| `swap_button` | 无 | 它的颜色随页面变（`sPageToNextGfxId`），"lower" 那档用的是另一个调色板 |

BACK/OK 两个按匹配位置画上去后：右侧区域 3015 → **1414 px**，整屏 9939 → **8338 px**。

剩下的右侧部分（~1400 px）= 页翻按钮那一组（frame 的子精灵 + "lower" 按钮的调色板 +
"SELECT▸" 标签）与 "ⒷBUTTON"/"START▸" 两个标签；另外键面 `FONT_NORMAL_COPY_1` 的
字形（1648）与框里性别图标/下划线（1349）还没做。

## 五、M620 补：键面文字对位 + 盒子图标探路

- 键面文字逐格量真机：ROM 的墨迹落在**列位 + 11**（每格 12px、字形 5px 宽），端口原来
  在列位 + 9（墨迹 + 10）→ 改成 **+10**（墨迹 + 11）。键盘块 1648 → **1317 px**；
  剩下的 1317 px 主要是**字形本身**：端口用 `LatinFont`（比例字宽的 FONT_NORMAL），
  ROM 用 `FONT_NORMAL_COPY_1`，每个字母的墨迹宽度差 1px。
- 盒子里那个小头像试抽了 `pc_icon_on.png`（16x16）与 `input_arrow.png`（8x8）做模板
  匹配：盒内区域**都匹不上**（0.0 与 0.167），说明这一页显示的不是 PC 图标那一套；
  下一步应先看 `sSubspriteTable_PCIcon`/`sSpriteSheets` 里给"玩家名字"页加载的是哪张
  （`rival.png` 那一族）再抽。

整屏现状（真机 i64，8bit 逐像素）：**13367 → 8007 px**，分块：
键盘 1317、右侧 1414、盒子 1349、顶部条 531、背景 0。

## 六、M621 补：盒子（玩家图标 + 标题 + 输入行）

- **玩家图标**：`NamingScreen_CreatePlayerIcon`（naming_screen.c:2225）不是 PC 图标那套，
  而是 **object-event 精灵**：`CreateObjectGraphicsSprite(GetRivalAvatarGraphicsId…(
  PLAYER_AVATAR_STATE_NORMAL), …, 56, 37, …)` + `ANIM_STD_GO_SOUTH` —— 即玩家自己
  16x32 的朝南待机帧，OAM 左上 (48,21)。端口用 `SpriteSheet::player()` 的 0 号帧画上，
  实测该处像素几乎全对（差的是 overworld 精灵表本身的 ±1 调色板展开，另一类问题）。
- **标题**："YOUR NAME?" 的墨迹在真机上从 x73、行 34..41（影子 42..43）→ 笔位 (72,33)、
  **深灰墨 + 浅灰影**（原来用了白字）。
- **输入行**：`input_arrow` 与 `underscore` 两个精灵的模板匹配**双双 100%**：
  箭头 (88,52)、空槽下划线从 x105 起、每 8px 一个（两张都用
  `page_swap_others.pal` —— `sSpriteTemplate_InputArrow/_Underscore` 的 PALTAG ✓）。

整屏（真机 i64，8bit）：**8007 → 6172 px**；输入行 688 → **18 px**。
残余的大头是**字体**：键盘与标题的字形比真机宽 1px —— 命名屏用的是
`FONT_NORMAL_COPY_1`，端口用 `LatinFont`（FONT_NORMAL）。下一轮先比这两套字体的字形数据。

## 七、M622 补：字体的 1px 左留白（大收获）

逐字形比 "YOUR NAME?"：端口与真机的字形**完全同形**，只差**一个字体的左留白** ——
真机的 "Y" 墨迹从 x73 起而笔位在 72，端口把墨迹画在笔位上。把标题笔位 +1（73）与
键盘键面笔位再 +1（`24 + 列位 + 11`）后：

| 块 | 之前 | 之后 |
|---|---|---|
| 标题 | 339 px | **0 px** |
| 键盘 | 1317 px | **677 px** |
| 整屏 | 6172 px | **5193 px** |

顺带把命名屏的轮廓理清了（相对 M616 的 13367 px）：**-62%**。

**剩下的 677 px 在光标**：真机的键光标是**粉色 (252,136,148)**、墨迹框 12x16（bbox
(32,80)-(43,95)），端口用的是 `cursor.pal` 里那个亮红 (255,8,8) 且按 16x24 整张贴
（把下面一帧也画了进去 ✗）。这个粉色不在 `cursor.pal`/`buttons.pal` 里，下一轮先查
`SpriteCB_Cursor`/调色板加载（可能是 OBJ 混合或另一套调色板）。

## 八、M623 补：光标与翻页按钮

- **光标**：`CreateCursorSprite` 的 OAM 是 `ST_OAM_OBJ_BLEND`（**半透明**），
  `SetCursorPos` 把**中心**放在 `(列位 + 38, 行*16 + 88)` → 16x16 单元左上
  `(列位 + 30, 行*16 + 80)`；`GFXTAG_CURSOR` 只装 0x80 字节（= 16x16，即图像顶部
  那一块）。端口按 8/16 与底下像素混着画 → 键盘 677 → 635、光标处 143 px。
- **翻页按钮**：它的调色板跟"将要翻到的那一页"走（`sPageToNextPalId`）——上档页显示的
  "lower" 按钮用 **page_swap_lower.pal**（它的棕 (214,156,115) 就是那套的第 13 号），
  抽出来后模板匹配从 0 升到 0.544，画在 (188,75)；右侧区域 1414 → 1301。
  `swap_frame` 仍是子精灵拼的（0.294），下一轮再拼。

整屏（真机 i64，8bit）：**13367 → 5038 px（-62%）**。

## 九、M624 补：翻页框与它的标签 + 名字的 8px 步进

- `sSubsprites_PageSwapFrame`（8 块：32x8/8x8 成对，x −20/+12、y −16/−8/0/+8）合起来就是
  抽出的整张 40x32 —— 以中心 (204,88) 放在 **(184,72)**；标签 `PageSwapText` 以中心
  (204,84)、两块 16x8/8x8 合 24x8，落在 **(192,80)**（`page_swap_lower.png` 40x8 的
  左 24 列）。两块画上后右侧区域 1301 → **1173 px**，整屏 5038 → **4910 px**。
- `DrawTextEntry` 是**每字 8px 一格**（`i * 8 + xpos + extraWidth`，naming_screen.c:1910），
  不是字体的比例宽 —— 端口的名字改按 8px 步进（本页名字为空，看不出差别，但语义对上了）。

命名屏整体（真机 i64，8bit）：**13367 → 4910 px（-63%）**。剩下的主要是三个小标签
（SELECT▸ / ⒷBUTTON / START▸，深底白字的小字号，位置还没量）与光标形状的最后几十像素。

## 十、M625 补：三个"标签"其实是背景 + 调色板定案

- 那三个小标签（SELECT▸ / ⒷBUTTON / START▸）**本来就在背景美术里**（`background.bin`
  的 BG3），不是精灵 —— 之前把它们记成待做项是误会。
- 右侧三张图的调色板用矩阵法定案（逐个 PNG × 每套调色板 × 位置）：
  `page_swap_frame.png` 在 (184,72) 与 `page_swap_lower.png` 在 (192,80) 都是
  **buttons.pal 下 100%**（725/725、192/192），而 `page_swap_button.png` 在整片区域
  **没有全中的位置**（最高 0.218）—— 说明这一帧里它不可见（或在框后面）。删掉之前
  那笔 0.544 的按钮绘制后：右侧 796 → **718**，整屏 4533 → **4455 px**。

命名屏（真机 i64，8bit）：**13367 → 4455 px（-67%）**。残余：键盘/光标 635、
右侧 718（框的闪烁状态与条纹）、顶部条 531、盒子 ~350。
