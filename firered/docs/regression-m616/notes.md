# M616 — 命名屏：布局量清楚 + 背景/键盘美术抽出来

命名屏是开场最后一块没对齐的界面（端口的 `NameEntry` 是自绘网格）。这一轮先把 ROM 的
结构与美术抽出来、并用真机帧验证抽取，端口接线留下一轮。

## 一、ROM 的结构（src/naming_screen.c）

| 层 | 内容 |
|---|---|
| BG0 | charBase 0 / mapBase 30 / prio 0（这一页没往上放东西） |
| BG1 | charBase 2 / mapBase 29 / prio 1 —— `keyboard_upper.bin`（键盘上档）+ 窗口 `WIN_KB_PAGE_1` (3,10) 19x8 palette 10 |
| BG2 | 同上，`keyboard_lower.bin`（下档）+ `WIN_KB_PAGE_2` |
| BG3 | charBase 3 / mapBase 31 / prio 3 —— `background.bin`（整屏底）+ 文本输入窗 (8,6) 14x2 与它的框 (9,4) 16x2 |

- 四张 tilemap 都是 **32x20**；瓦片来自共享的 `menu.png`（`LoadBgTiles(1/2/3, gNamingScreenMenu_Gfx…, 0)`，
  :1869），**调色板** 是 `gNamingScreenMenu_Pal` 的六个 16 色块装在 BG 0..5（:1884）：
  menu / page_swap_upper / page_swap_lower / page_swap_others / buttons / cursor；
  键盘自己那套（keyboard.pal）在 BG 10（:1885）；背景里那层 `0xF00F` 用的是**文本窗**
  的标准调色板（15 号槽）。
- 键盘的**字母不是美术**：`PrintKeyboardKeys`（:1945）把键面字符印进 19x8 窗口
  （FONT_NORMAL_COPY_1，笔位 (0, i*16+1)），字符表是 `sKeyboardChars[page][row][col]`
  （:378）——上档 `ABCDEF .` / `GHIJKL ,` / `MNOPQRS` / `TUVWXYZ`，下档小写同序，
  符号页 `01234` / `56789` / `!?♂♀/-` / `…“”‘'`（行不满即键少）。
- 键盘两页是**半透明**的：`BLDCNT = EFFECT_BLEND | TGT2_BG1 | TGT2_BG2` +
  `BLDALPHA_BLEND(12, 8)`（:546-547），即按 8/16 与背景混。
- 光标 / OK / 翻页 / 返回 / 输入箭头 / 下划线各有自己的 sprite 表与调色板
  （`gNamingScreenMenu_Pal` 的后几块 + cursor.pal / buttons.pal）。

## 二、抽取（`convert.py::extract_naming_screen`）

`assets/naming/{background,keyboard_1,keyboard_2}.bin`，各 240x160 RGBA：四张 tilemap 逐格
取 `menu.png` 的瓦片像素，颜色按条目里的**调色板号**取（0..5 = 那六个 `.pal`，10 = keyboard.pal，
15 = `stdpal_0.pal`），index 0 透明。

## 三、验证

拿 setup drive 扫出来的命名屏真机帧（`i64`）比：把三层按优先级（BG3 → BG2 → BG1，键盘按
8/16 混）合成后，

- **背景层单独逐像素比：同值**（(2,20)=(247,239,198)、(2,30)=(231,222,90)、其余白，与真机一致）；
- 合成图与真机的差异集中在**窗口/文字/精灵**上（顶部条 "↔MOVE ⒶOK ⒷBACK"、"YOUR NAME?"
  框与里面的立绘/下划线、键盘上的字母、右侧 lower/SELECT/BACK/OK 按钮）——这些是端口要
  自己画的（窗口 + `sKeyboardChars` 文本 + 精灵），不是背景美术。

## 四、下一轮

1. 端口命名屏的**背景**换成这三张美术（键盘按 8/16 混）；
2. 键面**字母**按 `sKeyboardChars` 印进 19x8 窗口（笔位 (0, i*16+1)，FONT_NORMAL_COPY_1）；
3. 右上/右下的按钮与光标精灵（cursor/ok_button/page_swap_button/back_button/input_arrow）、
   文本输入框与下划线；
4. 输入与翻页动画、以及 `MainState_MoveToOKButton` 那套光标移动。
