# M639 — 菜单按键连发（JOY_REPT）按原作落地，含命名屏把首延迟改成 16 的"泄漏"

原作的菜单滚动不是"一按一格"：`ReadKeys`（src/main.c:294-327）每帧维护
`gMain.newAndRepeatedKeys`，菜单方向键读它（`JOY_REPT`，include/global.h:123）。
端口此前一律 `is_just_pressed`（等于 `JOY_NEW`），按住不动不会走格。

## 一、原作机制

- `gKeyRepeatStartDelay = 40` / `gKeyRepeatContinueDelay = 5`（`InitKeys`，src/main.c:285-287）：
  按下当帧立刻触发；此后若按住不放，**40 帧后**再触发一次，随后**每 5 帧**一次
  （计数到 0 的那帧把 `newAndRepeatedKeys` 置成整个按住集合，再把计数重置为 5）。
- 按住集合一变（松手、加按另一个键）计数回到 40。
- **两个延迟都是可写的全局**，而且有几屏会改它、还不还原：
  - 命名屏 `NamingScreen_Init`：把旧值存进结构体、写 **16**（src/naming_screen.c:493-497），
    全仓库再也找不到还原那笔拷贝的代码 ⇒ **一次命名之后，本存档内所有菜单都按 16 帧首延迟连发**；
  - PC 箱子（`pokemon_storage_system_tasks.c:469`）与联合房间（`union_room_chat.c:322`）各写 20。
- 谁读连发：`menu.c` 的 `ListMenu_ProcessInput`（:410-421，背包/商店等列表都走它）、
  OPTION 屏四方向（option_menu.c:415-451）、命名屏光标（naming_screen.c:1636-1643）、
  宝可梦图鉴左右翻格（pokedex_screen.c:1628-1639）、PC（player_pc / storage）。
  **START 菜单自己的光标是 `JOY_NEW`**（start_menu.c:410-419），队伍界面也是（party_menu.c 无 JOY_REPT）。
- 端口注：L=A 键位模式下连发是坏的（`ReadKeys` 拿未重映射的原始键与重映射后的 heldKeys
  比较，注释里原作自己标了 BUG），端口照抄这个坏法。

## 二、真机量法（10 个 hold 长度，一次拟合）

在 OPTION 屏（从 bedroom savestate 进入）按住 DOWN 若干帧，读选中带落在第几行
（七行环绕，行号 = 移动次数 mod 7）：

| hold 帧 | 30 | 40 | 41 | 45 | 46 | 50 | 55 | 60 | 62 | 80 |
|---|---|---|---|---|---|---|---|---|---|---|
| 落行 | 4 | 6 | 6 | 0 | 0 | 1 | 2 | 3 | 4 | 0 |
| 推得移动次数 | 4 | 6 | 6 | 7 | 7 | 8 | 9 | 10 | 11 | 14 |

用 `移动次数 = 1 + floor((h - S - 1)/5) + 1`（S = 首延迟）拟合，**只有 S = 16 全表吻合**
（S = 40 时 h = 30 应只移动 1 次，实测 4 次）。16 正是命名屏留下的那个值 ——
即真机存档在过完主角命名之后，连发首延迟就是 16。

## 三、端口实现

- `game.rs`：`read_keys(input)`（`ReadKeys` 的直译，三个 thread-local：held / newAndRepeated /
  计数器；thread-local 而非全局，是为了让并行跑的测试互不干扰 —— 原作只有一个 gMain，
  真机与端口的主循环都是单线程）、`joy_rept(button)`（`JOY_REPT`）、`init_keys()`（`InitKeys`，
  新游戏与测试的复位）、`set_key_repeat_start_delay`（命名屏的 poke）。
  `FireRedGame::update` 开头调 `read_keys`，取**原始输入**（`applymovement` 期间的 idle 替身
  不影响按键状态，原作读的是硬件）。
- 接上连发的菜单：OPTION 屏四方向、命名屏键盘光标、背包列表、商店列表。
- `NameEntry::new`（被 `new_box` / `new_nickname` 复用）里 `set_key_repeat_start_delay(16)`，
  注释写明这是原作的泄漏、不是笔误。
- 测试夹具：`press()` / `hatch_frame()` 造的是"单帧按下、没有松手帧"的合成边缘，
  必须 `init_keys()` 复位（否则连发计数会把两次同键按下当成一次长按）；`hatch_frame`
  还要显式喂一帧 `read_keys`（它绕开 `FireRedGame::update`）。

## 四、验证

- 单测：`key_repeat_uses_the_roms_40_and_5_frame_delays`（40/5 与 16/5 两套时序、
  按键集合变化复位、命名屏改全局）、`held_dpad_walks_the_option_rows`（按住 45 帧走两行、
  再 5 帧走第三行）。
- 真机 10 点扫描（上表）——ROM 侧的时序证据。
- `cargo test -p firered-app` 1114 通过（+2 条）。
- oracle 全电池 32 场景：**29 pass + 3 个既有 needs_review（223 / 371 / 228 px，逐像素与
  上一轮相同）**，无回归（`/tmp/vo-m639/report.json`）。
- content regression 全过；playthrough **11/11** 里程碑（553 场战斗、10 次全灭，与上一轮同）。

## 五、遗留

1. 沿未接：图鉴左右翻格、PC 箱子、联合房间（后两者各自还会把首延迟改成 20）、
   队伍界面确认过原作是 `JOY_NEW`，不需要接。
2. 各菜单里 `is_just_pressed` 的方向读取共 112 处，本轮只动了与原作 `JOY_REPT`
   对得上的四处 + 命名屏；其余按各自原作逐条核（下一步可批量收）。

## 六、文件

- `firered/crates/firered-app/src/game.rs`：`read_keys` / `joy_rept` / `init_keys` /
  `set_key_repeat_start_delay`、命名屏与商店列表的接入、两条单测、测试夹具复位。
- `firered/crates/firered-app/src/battle.rs`：OPTION 屏四方向、背包列表。
