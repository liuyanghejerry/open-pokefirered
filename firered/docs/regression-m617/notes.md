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
