# M1087：华蓝洞窟的闸门是**守卫的身体**（把 M1081 §7.1.1 的问题结掉）

作业单：M1081 §7.1.1 的第二条 —— "下一片先确认两件事：① 守卫到底是不是唯一进路
（(1,12) 的 warp 能不能从东侧进）；② 解锁点该不该按原作落在那场戏上。"

## 1. 结论（①）：是，守卫就是唯一进路，而且这是**原作自己的安排**

三条证据，全部来自原作数据与端口自己的格子：

| 证据 | 内容 |
|---|---|
| `data/layouts/CeruleanCity/map.bin` | 与端口的 `assets/maps/CeruleanCity/map.bin` **逐字节相同**（`cmp` 过）。 |
| 城市格子（端口的 `get_map` 快照） | 第 12 行是 `#w##…`、第 13 行是 `....…`：洞口 (1,12) 的四邻里只有 **(1,13)** 是可走的 —— 上下左右其余三格全是墙。 |
| 原作的守卫 | `LOCALID_CERULEAN_CAVE_GUARD` 站在 **(1,13)**、`MOVEMENT_TYPE_FACE_DOWN`，自己的脚本只有 `msgbox` + `end`（`CeruleanCity/scripts.inc:257-259`）—— **闸门是他的身体**，不是某条判定。 |

## 2. 结论（②）：解锁点确实在 Network Machine 那场戏上

他的旗标是 `FLAG_HIDE_CERULEAN_CAVE_GUARD`，原作里**只有一处** `setflag`：
`OneIsland_PokemonCenter_1F/scripts.inc:277`（那一段 `special SetPostgameFlags` +
`setflag FLAG_SYS_CAN_LINK_WITH_RS` + `setflag FLAG_HIDE_CERULEAN_CAVE_GUARD` +
`setvar VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F, 6` + `special InitRoamer`）。
所以洞窟的解锁时机就是**一岛 PC 的机器接通**那一步 ✓ —— 端口照做即可，不需要改动。

**这解释了 M1081 的六十种捕猎为什么用不了洞窟的十种**：那份档（m32 起跑）把这场戏
留在前头，守卫还站在洞口 ✓（不是端口的缺陷，也不是驱动走不进去）。

## 3. 本片落地：内容用例 `cerulean-cave-guard`（第 46 例）

把这两半钉进回归：同一段走法走两遍 —— 守卫站着时走不到洞口（`nav_to` 到不了
(1,12)、地图仍是 `CeruleanCity`），把旗标立起来（= 那场戏做的事）之后同一段走法
走到 (1,12) 并换图进 `CeruleanCave_1F` ✓。单跑 0.99 s，内容套 **46/46**、0 fail
（`/tmp/m1087/content/`）。

## 4. 今天的账对整条腿意味着什么（下一片）

洞窟的十种（MAGNETON / PARASECT / MACHOKE / PRIMEAPE / DITTO / ELECTRODE /
WOBBUFFET + 碎岩 GRAVELER + 好竿 POLIWHIRL / GYARADOS）是捕猎团**最大的一块**
未完项。解锁它的路已经清楚了，就是队列里的 **Celio/DottedHole 第二段**：

1. 六岛 Dotted Hole 的 **SAPPHIRE**（端口已有那一段脚本与盗贼的台词，
   `game.rs:24392` 一带）；
2. 一岛 PC 把 RUBY + SAPPHIRE 交给 CELIO → 机器接通 → `SetPostgameFlags` 那一行
   （`special` 已在 `game.rs:21451`）；
3. 守卫撤走（本片钉住的旗标）→ 洞口开。

之后就能像塔那样给 m33 的 tour 加一站（洞里的等级 46..61，`the_cerulean_cave`
本来就已经写好、只是没接线），抓档重跑、并行门。

## 5. 收尾

本片**没有动任何游戏代码**（只加了内容用例与文档）：app/data/oracle/并行门都不受
影响，内容套是唯一相关的门，46/46 绿。`pgrep` 复查为空；`/tmp/m1087/` 提交后删掉。
