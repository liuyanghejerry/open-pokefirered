# M641 — 背包屏的进出淡变（`delay = -2` → deltaY 4）

M640 的 `PaletteFade` 这轮补上原作的 delay 语义并接到背包屏：

## 一、原作

- `BeginNormalPaletteFade(…, delay, start, target, color)`：`deltaY` 从 2 起，
  **负 delay 折算成速度**（`deltaY += -delay`、`delay = 0`）；正的 delay 则是
  每步之间空等 `delay` 帧（`UpdateNormalPaletteFade` 的 `delayCounter` 闸门）。
  两种情形都是"落在 target 后还要再过一次 update 才 `active = FALSE`"，那一帧
  仍按 target 值绘制。
- 背包：进场 `ShowBagOrBeginWin0OpenTask` → `(PALETTES_ALL, 0, 16, 0, RGB_BLACK)`
  （deltaY 2）；出场 `FadeOutOfBagMenu` / `ItemMenu_StartFadeToExitCallback` →
  `(PALETTES_ALL, -2, 0, 16, RGB_BLACK)`（deltaY 4，**比进场快一倍**）。
  淡变期间 `Task_BagMenu_HandleInput` 一律被 `!gPaletteFade.active` 挡着
  （item_menu.c 里十几处）。
- 队伍界面同理 `(-2, 16, 0)` / `(-2, 0, 16)`（party_menu.c:597/611）——尚未接。

## 二、端口

- `PaletteFade` 加 `delay`/`delay_counter` 与 `begin_with_delay(start, target, delay)`，
  负 delay 折成 delta（与 `BeginNormalPaletteFade` 同式）。
- `StartMenu` 的 `option_fade`/`option_closing` 改名共用的 `fade`/`fade_closing`。
- 背包：Root 里按 A 进屏时 `begin(16, 0)`；`MenuState::Bag` 每帧 tick、淡变未落地
  吞输入、B 走 `begin_with_delay(0, 16, -2)` 并等它走完才回 START 菜单；绘制末尾
  统一 `apply_black_fade`。
- 测试夹具：`open_bag()`（走菜单 → A → 空跑 12 帧）、`open_pouch()` 补同样的等待、
  三处复开背包的用例补 `idle_frames(12)`；退出路径改成"等淡变 → 断言回到 Root →
  `pump_menu` 过掉 Root 的绘制仪式 → 再按一次 B 关菜单"。

## 三、验证

- 真机逐帧（`hold START 4` + 90 → `hold A 4` 后连拍）：进场可见帧
  (90,90,74) → (123,123,99) → (156,156,123) → (189,189,148) → (222,222,173) →
  (255,255,206)，步长 33 = **y 每帧减 2**（deltaY 2 ✓）；
  端口同参数同读数（多出 y = 14/12 两帧，见下）。
- 单测 `fade_delays_carry_speed_and_pauses`：负 delay 与正 delay 的步进（M642 按
  BG/OBJ 交替修正后为 [0,4,4,8,8,12,12,16,16,16] 与 delay 2 的前 8 项）。
- `cargo test -p firered-app` 1116 通过（+1）。
- oracle 全电池 33 场景：**30 pass + 3 个既有 needs_review**（223 / 371 / 228 px，
  与上一轮逐像素相同）——`bag_open` 的静态帧不受淡变影响；playthrough **11/11**。

## 四、已知差异（记录）

- 原作背包进场时 BG/窗口是**分几帧装载**的：淡变前 3 帧画面仍是全黑，端口是
  "内容立即就位、从 y=16 开始淡入"，所以端口会多出 y = 14、12 两帧的可见内容。
  要完全对齐需要把背包的装载状态机（`ShowBagOrBeginWin0OpenTask` 之前的那串
  loadState）也建模，本轮没做；静态帧（oracle 的 `bag_open`）不受影响。

## 五、遗留

1. 队伍界面（`-2` 双向）与图鉴/商店等屏的进出淡变。
2. `BlendPalettesGradually`（PC 箱子）与硬件淡变（战场）各是另一套机制。
