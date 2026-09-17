# M644 — PC 存储系统的按键连发（并把首延迟改成 20）

M639 把 `JOY_REPT` 落地时只接了 OPTION / 命名屏 / 背包 / 商店。这轮接**宝可梦存储
系统**（PC 箱子）——前期就要用（PC 终端存怪、取道具），且原作在这里还会动全局。

## 一、原作

- 存储屏启动时 `ResetForPokeStorage` 里有一行 `gKeyRepeatStartDelay = 20;`
  （src/pokemon_storage_system_tasks.c:469），**而且没有任何地方还原它** ——
  和命名屏那笔 16 是同一个"泄漏"套路（`docs/regression-m639`）。于是：开过一次箱子
  之后，本会话内所有菜单的连发首延迟都变成 20（默认 40）。
- 存储屏的光标读法全是 `JOY_REPT`（src/pokemon_storage_system_data.c 里 22 处），
  所以按住方向键会连续走格；箱子左右边缘越界还兼切箱子。
- PC 的根菜单（"某人的 PC / 道具存储 …"）与道具子菜单是 `Menu_ProcessInput`
  风格的行菜单（src/player_pc.c:288-316，SE_SELECT），同样走 `ListMenu_ProcessInput`
  的连发。

## 二、端口

- `PcMenu::update` 里五处光标方向读取全部换成 `joy_rept`：
  - 根页 4 行菜单的 Up/Down；
  - 箱子页的 Up/Down（2x3 队伍块 / 6x5 箱子格）与 Left/Right（含跨箱）；
  - 两行子菜单的 Up/Down。
  A/B/START 仍是 `is_just_pressed`（`JOY_NEW`）✓。
- 选"POKéMON STORAGE"进入箱子页时调 `set_key_repeat_start_delay(20)`
  （对应 `ResetForPokeStorage`），注释写明这是原作的泄漏、不还原。

## 三、验证

- 新单测 `the_pc_storage_repeats_at_its_own_delay`：进 PC 前首延迟 40 → 进箱子页变
  **20** → 按住 Down 45 帧后光标走两格（按下 1 次 + 20 帧后 1 次连发）。
- `cargo test -p firered-app` **1117 通过**（+1）。
- oracle 全电池 33 场景：**30 pass + 3 个既有 needs_review**（223 / 371 / 228 px，
  逐像素与上一轮相同）；playthrough **11/11**。

## 四、遗留

- 图鉴（pokedex_screen.c 的左右翻格）与联合房间（union_room_chat.c，也会把首延迟写
  成 20）还没接；队伍界面确认原作是 `JOY_NEW`，不需要接。
- M643 的 `ShowPartyMenu` 装载状态机（队伍屏进场淡变）仍是下一步候选。
