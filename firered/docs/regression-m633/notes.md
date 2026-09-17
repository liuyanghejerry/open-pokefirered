# M633 — ROM 侧 savestate 第一次走出 Pallet：盖戳传送进 Viridian City

## 一、为什么先做这个

按"改一次能改善多少内容"清了一遍脚本覆盖：对象脚本 **1217/1250** 可跑、触发
**463/491**，卡住的全是后期脚本（Birth Island、Navel Rock、Cable Club、Trainer
Tower…），**没有早期项**——所以前期剧情的瓶颈不在脚本覆盖，而在**验证面**：
ROM 侧的 savestate 全在 Pallet Town / 研究所，商店、宝可梦中心、PC 这些"进游戏
十分钟就会用到"的界面拿不到真机帧。

第一段出路是 Route 1，但它的草地峡谷**必然**遭遇野生战斗，而帧驱动的 ROM 脚本
没法像端口 playthrough 那样重规划（白屏重来），所以不能走。改用双打场景已经在用
的 **`stamp_warp`** 手法：按住方向走过一个传送格的同时改写 `sWarpDestination`
（warpId = -1 + x/y），门就会把玩家送去**我们指定的**目的地。

## 二、落上的

`rom_setup_viridian_lines()`（setup 驱动末尾）：

- 从 `pallet_outdoor.ss1`（屋门口 (6,8)）出发，按住 **UP** 走上门口垫子，同时盖戳
  `(gMapGroup_TownsAndRoutes = 3, MAP_VIRIDIAN_CITY = 1, 24, 36)`
  ——索引就是 `include/constants/map_groups.h:204` 的 `(1 | (3 << 8))`；
- 落点先试了 (12,38)：在树丛里卡住 ✗；换 **(24,36)**（端口 playthrough 走这条路线
  时用的落点）后玩家站在路上、能自由走动 ✓；
- 存 `viridian.ss1` 并留一张 `setup_viridian.png`。

这条路径**不经过 Route 1、不触发野生战斗、也不打实验室那场对手战**——盖戳发生在
自家屋门。代价是这份 savestate 没有初始宝可梦（对手战没打），所以它的用途是
**商店 / 宝可梦中心 / PC / 城市地图**这类不需要队伍的前期界面；需要队伍的界面
（队伍、图鉴、训练家卡）得等下一段驱动。

## 三、回归

- `cargo test -p firered-app`：**1110 通过 / 0 失败 / 5 忽略**（本轮没动端口代码，
  只扩了 ROM 侧驱动）。
- oracle 全电池（`--strict`）：**31 场景 28 pass**，与上一轮完全一致
  （`needs_review` 三个 = 两个既有 + `naming_screen` 231）；新增的驱动步骤不影响
  任何既有 savestate（它们都在此之前保存）。
- 内容回归 / 通关：本轮未跑（端口代码未变，上一轮为 23/23 与 11/11）。

## 四、下一轮

1. 用这份 savestate 做**第一个 Viridian 场景**（建议：宝可梦商店柜台 —— 第一次
   购物是前期最复杂的一块菜单）；
2. 需要队伍的界面：把对手战那段 A 连打调通（能赢/能输都要能收敛），再用研究所的
   门盖戳出去；
3. 命名屏光标基色（需要 ROM 运行时 OBJ 调色板）；`starter_yesno` 残 20 px。
