# M819 — 跑鞋与自行车要看地图自己的许可

## 缺口

原作的这两件事都由**地图表头**管，端口此前一个字段都没读（`assets/maps/*/meta.json`
里的 `allow_running` / `allow_cycling` 从没人读）：

- 跑（B-dash）：`IsRunningDisallowed(behavior)`（src/bike.c:254-262）＝
  `!gMapHeader.allowRunning` 或 该格是 `MB_RUNNING_DISALLOWED`（0x0A）。
  前期**每一张室内图**（道馆、民宅、宝可梦中心、博物馆、圣安奴号走廊）的
  `allow_running` 都是 false——也就是说室内根本不能跑。
- 骑车：`Overworld_IsBikingAllowed()`＝`gMapHeader.bikingAllowed`
  （src/overworld.c:948-954）；背包 USE 在不让骑的图上走
  `PrintNotTheTimeToUseThat`（src/item_use.c:267），先一步还有
  `FLAG_SYS_ON_CYCLING_ROAD` 上的"不能下车"（`gText_CantDismountBike`）。

## 落地

- **数据**：`assets/maps/index.json` 每张图加上 `allow_running` / `allow_cycling`
  两个字段（值取自转换器自己写出的 `assets/maps/*/meta.json`，全 425 张；
  `convert.py` 也一并改好，将来重跑会自动带上）；`GameMap::allow_running` /
  `allow_cycling` 两个访问器，和既有的 `map_type` / `music` 共用一个索引解析。
- **执行**：`actor.set_running` 的门加上"地图许可 + 该格不是
  `MB_RUNNING_DISALLOWED`"；`FieldUseFunc_Bike` 分支先判 Cycling Road 上的下车
  拒绝（FRLG 的 rail 判定是 RSE 遗留的桩，`MetatileBehavior_IsVerticalRail` 直接
  返回 FALSE，所以只剩这个旗标），再判 `bikingAllowed`，不让上就回
  `NOT_THE_TIME_MESSAGE`（原作的 `PrintNotTheTimeToUseThat`）。

## 测试

- `game.rs::running_and_cycling_need_the_maps_permission`（新）：许可值本身
  （Route1 true / ViridianCity_Gym false、PalletTown true / Gym false）；
  按住 B+方向时 `actor.is_running()` 室外为真、宝可梦中心为假；道馆里用自行车
  → "This isn't the time to use that!" 且没上车；镇里照旧能上。

## 电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1231 passed / 0 failed / 5 ignored**（+1） |
| `cargo test -p firered-data --lib` | **307 passed** |
| `scripts/content_regression.py` | **35/35** |
| `scripts/playthrough_frlg.py` | **13/13**（501.7 s，439 场战斗 / 12 次全灭重来） |
| `scripts/verify_script_coverage.py` | 0 problems |

## 说明

- `MB_RUNNING_DISALLOWED`（0x0A）那张表在 FRLG 的地图里主要落在楼梯/传送格一类；
  本轮的实现照`IsRunningDisallowed` 的两半都写了。
- 自行车那次改动顺带把"上车/下车"的边界理清：`FLAG_SYS_ON_CYCLING_ROAD` 上不能
  下车（本轮新加），地图不让骑时不能上车。

## 下一批候选（盘点里排下来的）

开场动画（`src/intro.c` 的版权 → GF 标志 → 草 → Gengar/Nidorino）；NPC 移动类型
（`MOVEMENT_TYPE_WALK_BACK_AND_FORTH`、`FACE_DOWN_AND_LEFT` 等）；升级触发进化的
过场；经验在战斗中逐只结算；以及登记页那三笔画面细节。
