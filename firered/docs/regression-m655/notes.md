# M655 — START 菜单其余几行的进场（POKéDEX / TRAINER CARD / OPTION）

M650/M651 把队伍行与背包行的进场接上之后，`StartMenu_FadeScreenIfLeavingOverworld`
（src/start_menu.c:444-455，只放过 SAVE / EXIT / 狩猎区退出）还管着三行没接：
POKéDEX、TRAINER CARD 与 OPTION。这轮用真机探针把最后两行的装载长度量出来，
三行一次接完。

## 一、真机帧表（`tools/mgba/menu_rows_probe.lua`）

探针从 bedroom savestate 打开 START 菜单，按 n 次 DOWN + A（n = 0..5 各录一段），
离线按调色板反解每一帧的 y，就能分辨每行自己的那段：

| 行 | 淡出 | 自己的装载（全黑） | 淡入 |
|---|---|---|---|
| TRAINER CARD（PLAYER） | 16 帧（y 每 2 帧 +2） | **53 帧** | 16 帧（`deltaY` 2） |
| OPTION | 同上 | **34 帧** | 16 帧（`deltaY` 2） |
| POKéDEX | 同上 | 28 帧（M653 §5 已量） | **没有**（`startY == targetY == 0`） |
| （对照）队伍 / 背包 | 同上 | 28 / 14（M650/M651） | 8（`deltaY` 4）/ 16 |

每行的装载长度是它自己那套分帧装载器的节奏，所以逐行量、逐行写常量。

## 二、端口实现（`battle.rs`）

- `EntryPage` 扩到五个：`Party / Bag / Pokedex / Player / Option`，各自带
  `load_frames()`（28 / 14 / 28 / 53 / 34）、`fade_in()`（`(startY, delay)`：队伍
  `(16, -2)`、背包与 TRAINER CARD/OPTION `(16, 0)`、POKéDEX `(0, 0)` —— 后者的
  y 与目标相同，第一次 tick 就落地，正好是原作"没有淡入"的行为）与 `state()`。
- START 菜单的 POKéDEX（cursor 0，仅当已拿到图鉴）、TRAINER CARD（3）、OPTION（5）
  三行不再瞬切，改走和队伍/背包同一条 `MenuEntry::FadeOut(page)` 链；OPTION 行原先
  内联的那次 `PaletteFade::begin(16, 0)` 移到链里（`load_frames` 之后）。
- 新单测 `the_other_menu_rows_fade_through_their_own_loads` 逐行断言：淡出 17 帧
  （= 探针的 16 + 按下 A 那一帧，相位计数的边界）、黑场**精确等于**各自量到的帧数、
  淡入 17 帧（POKéDEX 为 1 帧）、期间按 B 无效、落点状态正确。
- `press()` 夹具（M651 加的 `pump_menu_entry`）自动等进场落地，所以既有用例无需改动。

## 三、电池

- `cargo test -p firered-app` **1128 通过**（+1 新单测）。
- oracle **34 场景**（三个既有 needs_review 不变）。其中 **`option_menu_fade` 从
  "猜帧数"改成了"按状态等"**：调试状态新增 `menu.entry`（fade-out/load/fade-in）与
  `menu.fade_y`，driven 等到"淡入中且 y == 8"再截图 —— 正好是 ROM 那场取的帧，
  两边现在 **0 px**。`option_menu` 的等待也从 30 帧改成 120 帧（OPTION 的进场
  现在要 ~66 帧）。
- playthrough **11/11**（553 战、10 全灭）。

## 四、留给下一轮的

1. **POKéDEX 页本身**还没进 oracle，也没有进场之外的对齐（M653 只在报告里记了它的
   进场与栖息地子菜单的连发）。
2. `StartMenu_FadeScreenIfLeavingOverworld` 现在五条"离开大地图"的行都接上了；
   SAVE / EXIT 本来就不走它 ✓，狩猎区退出同样的例外 ✓ —— 这一族到此完整。
3. 仍未做的：PC 重进存储页的 `deltaY 3` 路径（`pokemon_storage_system_tasks.c:631`
   的 delay -1）、`lock`/`lockall` 精确化、多球绘制的单测。
