# M740 — 前期地图自己的钩子也要进审计（并抓到一个真盲点）

M739 把"前期范围"写进了审计，但那条规则是**按标签前缀**判断的（`PalletTown_…`）。
这一轮写测试时立刻抓到它的盲点：**早期地图挂钩子的标签未必属于早期地图**。

## 一、抓到的盲点

`ViridianCity_PokemonCenter_1F` / `Route4_PokemonCenter_1F` 等中心 1F 的
`on_resume` 指的都是 `CableClub_OnResume`（`data/scripts/cable_club.inc:1120`：

```
CableClub_OnResume::
	special InitUnionRoom
	end
```

），而这个标签的前缀是 `CableClub`，不在 `EARLY_MAPS` 里 —— 前缀规则看不见它，
于是 M739 的审计报告"前期一条不缺"，实际上这条根本没被检查。端口这边因为
`is_map_script_runnable` 为假而静默跳过它（单机端口没有无线联机），功能上没坏，
但"没坏"和"检查过"是两件事。

## 二、这一轮做了什么

- `crates/firered-app/src/game.rs`：新增
  `the_early_maps_drive_their_own_script_hooks` —— 遍历 34 张前期地图 × 六个
  钩子标签，断言每个存在的钩子**既可执行、也没落在
  `MAP_SCRIPTS_HAND_WRITTEN`**（手写名单里不能出现前期地图）。手写名单里目前
  确实一条前期地图都没有（FourIsland / 冰洞 / 联盟各室 / 训练家塔 / 一之岛中心）。
  唯一的例外按名字记录：`CableClub_OnResume`（无线，单机端口没有）。
- `scripts/verify_script_coverage.py`：前期判定改成**两条来源** —— 标签自己的
  前缀（对象/触发脚本），以及**前期地图自己点名的钩子标签**（`map_script`
  行）；后者才看得见 `CableClub_OnResume` 这类跨地图家族的共享标签。
  新增 `EARLY_OUT_OF_SCOPE` 表并写清理由（无线联机端口没有）。
- 审计现在报 `early-game scripts: none missing (34 maps in scope, 6 hand-written)`
  —— 其中 4 行是各中心 1F 的 `CableClub_OnResume`，2 行是两台电脑的手写路径。

## 三、测试与电池

- `the_early_maps_drive_their_own_script_hooks` 通过（前期 34 张地图共 12+ 条钩子）。
- `verify_script_coverage.py`：通过；`--calibrate` **4/4**。
- `cargo test -p firered-app --lib`：**1197 通过**、0 失败、5 ignored。

## 四、还没做的

- 同样的"按引用而不是按前缀"的规则可以推广到**对象脚本**：现在对象脚本仍按
  前缀判定，理论上共享的 `Common_EventScript_*` / `EventScript_*` 被前期地图的
  NPC 引用时也会漏检。要做的话需要让抽取器把"哪张地图引用了哪些标签"一并写进
  语料，值得单独一轮。
