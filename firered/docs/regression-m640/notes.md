# M640 — 软件调色板淡入淡出（`BeginNormalPaletteFade`）按原作落地，OPTION 屏进出

OPTION 屏进来时是从黑淡入、退出时淡出到黑（src/option_menu.c:369/397），端口此前瞬切。
这轮把原作那套**软件调色板淡变**做成通用件并接到 OPTION 屏上：真机淡入的 7 帧逐帧
0 px、淡入淡出的 8 个中间值全部对上。

## 一、原作机制（src/palette.c:151/393、src/blend_palette.c:5）

- `BeginNormalPaletteFade(selectedPalettes, delay, startY, targetY, blendColor)`：
  `y = startY`、`deltaY = 2`（负 delay 会加大步长）、`targetY` 是终点；每帧先把每个
  被选中的调色板按当前 `y` 混向 `blendColor`，然后 `y` 朝 `targetY` 走一步。
- 混色是**5 位有符号**运算：`c + (((blend - c) * y) >> 4)`。混向黑（`RGB_BLACK`）
  时就是 `c - ceil(c * y / 16)`（C 的算术右移是向下取整，减负数即向上取整）——
  这一条是量出来的：端口先按 `c - (c*y >> 4)`（截断）算，真机帧差一档。
- OPTION 屏：进场 `(PALETTES_ALL, 0, 0x10, 0, RGB_BLACK)`（y 16 → 0，约 8 步，9 帧），
  出场 `(…, 0, 0, 0x10, …)`（0 → 16）；淡变期间 `Task_OptionMenu` 的 loadState 0-2
  挡着输入，出场还要等淡变走完才 `CloseAndSaveOptionMenu`。
- 其它用同一套的：背包/队伍/图鉴等屏的进出、存档弹窗等（后面按屏接）。

## 二、真机量法（OPTION 屏淡入逐帧）

从 bedroom savestate 走进 OPTION、按 A 打开，然后截图（`shot` 自己推进 1 帧，所以
`shot; wait 1` 的口对是 2 帧一组；docs/regression-m642 一度写成"shot 不推进帧"，
docs/regression-m645 已改回本说法）：

- 前一屏淡出 6 帧 → 全黑到 f22（`hold A 4` 之后约 48 帧）→ 淡入九档：y = 16, 14,
  12, 10, 8, 6, 4, 2, 0 —— **每 2 帧一档**（`UpdateNormalPaletteFade` 的 BG/OBJ 交替，
  见 docs/regression-m642；M640 当时按"每帧一档"实现，是原作的 2 倍速，M642 已修正）。
- 标题窗白底在屏幕上的读数：0, 24, 57, 90, 123, 156, 189, 222, 255；
  列表窗（再经 BLDY=2 压暗）：0, 21, 50, 79, 108, 137, 166, 195, 224。
- 这套值同时定住了两件事：淡变的取整方向（ceil 而非 floor）与"先淡变、后压暗"的顺序。

## 三、端口实现

- `game.rs`：`PaletteFade { y, target, delta, active }`（`begin(start, target)` /
  `y()` / `tick()`，delta 固定 2）+ `apply_black_fade(fb, y)`（5 位有符号混向黑，
  再按 GBA 的 5 位展开成 8 位）。
- `battle.rs`：`StartMenu` 加 `option_fade` / `option_closing`；
  - 进 OPTION（Root 里按 A）→ `PaletteFade::begin(16, 0)`；
  - `MenuState::Option` 每帧 tick，淡变未落地时吞掉输入（对应原作 loadState 0-2）；
  - A/B 退出 → `begin(0, 16)` 并置 `option_closing`，淡变走完才回 START 菜单
    （对应 `CloseAndSaveOptionMenu`）；
  - 绘制：`draw_option_screen(fb, fade_y)` —— 先把整屏画出来、再做淡变、最后做
    列表窗的 BLDY 压暗（顺序与原作一致；反过来的话列表窗会差一档）。
- 测试夹具加 `open_option_menu(g)`：走菜单 → 按 A → 空跑 10 帧等淡入落地，
  三条既有 OPTION 单测改用它。

## 四、验证

- 真机逐帧：淡入的 7 个中间帧（y = 14…2）整帧 **0 px**（`/tmp/fd/fade2_rom_f23..f29.png`
  vs `/tmp/fd/fade_ours_f00..f06.png`）。
- oracle 新场景 `option_menu_fade`：停在 y = 8 那一帧（ROM 侧 `hold A 4` + 52 帧，
  端口侧按 A 后 5 帧），**0 px**；`option_menu`、`bedroom` 同批 0 px。
- 单测 `the_palette_fade_matches_the_roms_frames`：白底在 y = 16…0 上的 9 个读数
  （0, 24, 57, 90, 123, 156, 189, 222, 255）与步进。
- `cargo test -p firered-app` 1115 通过（+1）。
- oracle 全电池 **33 场景：30 pass + 3 个既有 needs_review**（223 / 371 / 228 px，
  与上一轮逐像素相同），新场景 `option_menu_fade` 0 px。
- playthrough **11/11** 里程碑（553 场战斗、10 次全灭，与上一轮同）。

## 五、遗留

1. 其它屏的进出淡变还没接（背包、队伍、图鉴、商店……原作各自有自己的
   `BeginNormalPaletteFade` 参数，要逐屏核 delay/start/target）。
2. START 菜单本身的开合（`StartMenu` 的滑入）用的是窗口动画，不是调色板淡变，另论。
3. `BlendPalettesGradually`（多步渐变，PC/箱子用）与硬件淡变（BLDY，战场用）是两套
   不同机制，端口已有 HwFade，前者未接。

## 六、文件

- `firered/crates/firered-app/src/game.rs`：`PaletteFade` / `apply_black_fade`、
  `open_option_menu` 夹具、单测
- `firered/crates/firered-app/src/battle.rs`：OPTION 屏的进出淡变与绘制顺序
- `firered/scripts/visual_oracle.py`：新场景 `option_menu_fade`
