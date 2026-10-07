# M1090：m35 登记前的**第三道缺口** —— 冰瀑洞的冰面下落链（端口没实现）

作业单：把 **m35_sapphire** 这条腿**登记并跑通** —— 六岛 Dotted Hole 的 SAPPHIRE 被抢 →
五岛 Rocket Warehouse 打 GIDEON 拿回 → 一岛 PC 交给 CELIO → Network Machine 接通
（`special SetPostgameFlags` + `setflag FLAG_HIDE_CERULEAN_CAVE_GUARD`）→ 华蓝洞窟的
守卫撤走。M1088 交了 RAINBOW PASS（四~七岛开港），M1089 把这条链的**内容**用例落地
（第 47 例）并修掉它前面的两道端口缺口（WaterPath 的多连线 span 规则、冰瀑洞 Back 的
`hidden_on_entry`）。

**结果：腿走不通 —— 卡在它第一步前面，而且不是「研究员旗标」那一行，是旗标**赖以举起
的那张图进不去**：端口的冰瀑洞（`FourIsland_IcefallCave_1F`）没有实现**薄冰的下落链**
（`setstepcallback` / `SetIcefallCaveCrackedIceMetatiles` / `warphole` 三条），于是 1F 的
北半（冰面房、HM07 的球、通往 Back 的门）在端口里**步行不可达**；而
`FLAG_HIDE_RUIN_VALLEY_SCIENTIST` 只能由「走进 `FourIsland_IcefallCave_Back`」举起
（M1089 的 G2），Back 又只能从 1F 那半进 —— 于是研究员永远站在 Ruin Valley 的
braille 门唯一入口格 (24,25) 上，门按不出来，**整条链（Dotted Hole → 仓库 → CELIO）
一步都走不了**。

**本片落地**：本文件（现场 + 全部可走段的实测侦察 + 腿的施工图）与两处文档更新。
**没有登记**腿 / 里程碑 / 计划段，**没有写** `scripts/playthrough-checkpoints/`
（作业单的处置：「必要时暂不登记、不写集合」，M1089 的先例）。`firered/crates/` 一行没动
；父代理在**同一棵树上**把 M1089 的 G3/G4 两处缺口修掉了（见本文件 §6，
已提交、app/data/内容三门都在它之上复跑绿）。

## 1. 现场：三条缺口（都在端口侧）

### 1.1 端口的数据自己就标着缺口

`assets/scripts/map_scripts.json` 把这三条标成 **not runnable**，`gap` 写得清清楚楚：

```
FourIsland_IcefallCave_1F_OnResume  runnable=False  gap="command setstepcallback"
FourIsland_IcefallCave_1F_OnLoad    runnable=False  gap="special SetIcefallCaveCrackedIceMetatiles"
FourIsland_IcefallCave_1F_OnFrame   runnable=False  gap="command warphole"      （脚本体是 …_EventScript_FallDownHole）
```

Rust 侧 grep 不到 `setstepcallback` / `warphole` / `SetIcefallCaveCrackedIceMetatiles`
三个名字（只有 `crates/firered-web/web/pkg/*.wasm` 这个编译产物里的字符串）。这跟
M1089 §3 里 G1/G2 是同一种账：**数据在、端口缺命令**。

### 1.2 原作那一段做什么（`/Users/liuyanghe02/develop/pokefirered`）

| 位置 | 内容 |
|---|---|
| `FourIsland_IcefallCave_1F/scripts.inc:8`（OnResume） | `setstepcallback STEP_CB_ICE` → `sPerStepCallbacks` 的第 4 格（`src/field_tasks.c:44`） |
| `:13`（OnLoad） | `special SetIcefallCaveCrackedIceMetatiles`：按旗标 1..9 把**已经踩过**的薄冰还原成裂纹冰（`src/field_tasks.c:152-165`） |
| `:20-24`（OnFrame） | `map_script_2 VAR_TEMP_1, 1, …_EventScript_FallDownHole` → `lockall` / `delay 20` / `set_invisible` / `SE_FALL` / `delay 60` / **`warphole MAP_FOUR_ISLAND_ICEFALL_CAVE_B1F`** / `waitstate` |
| `src/field_tasks.c:173-250` | `IcefallCaveIcePerStepCallback`：踩到 `MB_THIN_ICE(0x26)` → 记一格 + 4 帧后换成 `METATILE_SeafoamIslands_CrackedIce`（行为 `0x27`）；踩到 `0x27` → 4 帧后换成 `METATILE_SeafoamIslands_IceHole`（**metatile id 646**，行为 `MB_FALL_WARP 0x66`）并 `VarSet(VAR_TEMP_1, 1)` |
| `src/scrcmd.c:761-773` | `warphole`：`SetWarpDestination(mapGroup, mapNum, WARP_ID_NONE, x, y)` —— **同坐标落到目标图的同一格**，再走 `DoFallWarp`（`src/field_fadetransition.c:585`） |

九格薄冰（`sIcefallCaveIceCoords`，`src/field_tasks.c:51-61`，与端口资产里行为 `0x26`
的格子**逐格相同**）：
`(8,3) (10,5) (15,5) (8,9) (9,9) (16,9) (8,10) (9,10) (8,14)`。
按同坐标落到 B1F：`(8,3)`（B1F 的冰面房区）与 `(15,5)` 落在**冰面房**，其余六格落在
B1F 西侧草地口袋（那条口袋自己只通向 1F-D 的梯子和一颗 FULL RESTORE）。

**这条链是设计上的必经路**：1F 的五个连通块里，到达块 B=61 格是「大厅」，C=16（Back 的
门 (3,6) 在其中）、D=5、E=14（HM07 的球 (12,16)）、A=21 **都只能靠下落或梯子进去**
（§1.3 的分量图）。HM07 → WATERFALL → 入口洞那道水瀑（x=15..19, y=14..20）爬上去 →
上层台地 → 梯子 (9,7) → 1F (2,8) → C → **(3,6) → Back（Lorelei 那场戏 → 研究员旗标）**。

### 1.3 端口的实测死路（探针全在 `/tmp/m1090/recon*/`）

* **走得到的部分**（probe12）：一岛 PC → 街上 → 一岛港 (8,5) 水手菜单 `A, A, 下×3, A`
  → 四岛港 → 街上 → 冰瀑洞口 (38,13) 按上 → **入口洞 (17,30)** → 冲浪过湖 → 梯子
  (10,21) → **1F (3,17)**。这一段**全程真实输入走通**。
* **1F 的北半进不去**（probe9/probe12）：`nav_to` 七个目标全 "no path" ——
  `(3,7) (3,6) (11,15) (12,16) (12,11) (12,3) (15,16)`。
* **两条 ledge 都是单向**（probe8，按格实测）：x=10 那列（y=11..17）是
  `MB_JUMP_WEST`（`(11,y)` 往西跳得到 `(9,y)`，反向不成立）；y=13 那排（x=2..4）是
  `MB_JUMP_SOUTH`（`(3,12)` 往南下得到 `(3,14)`，反向不成立）。所以「从大厅往北」
  没有捷径。
* **水瀑只能往下的**（probe12）：端口 `current_direction(MB_WATERFALL) = Down`
  （`game.rs:402`），冲浪到瀑底 (17,21) 按 A 什么也不发生（队里没人会 WATERFALL），
  而往上爬要招式 —— HM07 又在进不去的 E 里。
* **1F 的连通分量**（probe7，按端口 `get_map` 的碰撞图算）：

```
 10 ##CCC###BB##########        A = 21 格  x13..17 y2..9   （右上，只连 (12,3) 梯子）
 11 ##CCC###BBlDD#######        B = 61 格  x2..11 y3..17   （到达区＝大厅）
 12 ##CCC###BBlDw#######        C = 16 格  x2..4  y7..12   （(3,6)→Back 的门在其中）
 13 ##lll###BBlDD#######        D =  5 格  x11..12 y11..13 （(12,12) 梯子）
 14 ##BBB###B###########        E = 14 格  x11..15 y15..17 （HM07 的球 (12,16)）
 15 ##BBBBBBBBlEEEEE####
```

  C/D/E/A 都只能被「下落」或「梯子」送进去（D↔B1F(12,12)、A↔B1F(12,3)、E↔B1F(15,16)，
  而 B1F 自己的两块也分成两个分量：冰面房 97 格 / 西草地 34 格）——**端口的冰不裂，
  下落不存在，所以这一整套是死路**。
* **所以 Back 进不去**（probe9 的反证：用调试 warp 落到 1F (2,8) 之后，`nav_to(3,6)`
  一次成功换图进 `FourIsland_IcefallCave_Back (12,23)` —— 说明缺的不是那张图的走法，
  而是**到 (2,8) 的路**）。
* **Ruin Valley 的门被研究员堵死**（probe11）：一岛 → 六岛 → WaterPath → RuinValley
  (47,10) 全程走通（M1089 的 G1 修复确认有效），走到门前 (24,26) 之后
  `nav_to(24,25)` **no path**；`npc_at(24,25)` = `SixIsland_RuinValley_EventScript_Scientist`
  （面朝上，台词 "I can't figure out how I'm supposed to get inside."）；
  `FLAG_HIDE_RUIN_VALLEY_SCIENTIST` **不在** flags 里。门 (24,24) 是墙、唯一相邻可走格
  就是 (24,25)（48×40 的图上 x=22..26 / y=20..24 是一整块墙，门嵌在其中，下方
  y=25..26 是唯一的口袋）——**研究员站着就按不到门**。

### 1.4 顺带确认：端口**不该**背的那两笔

* M1089 的 **G1 修复是真的**：六岛 (23,12) 东 → `WaterPath (0,52)`；
  WaterPath 南巷 x=7/8 → (7,88) → (1,90) → 西进 **RuinValley (47,10)**（probe10/11）。
* M1089 的 **G2 修复（`hidden_on_entry`）本身也对**：只要进得了 Back，旗标就举
  （probe9 的调试 warp 复现：进 Back 后 (24,25) 上的人不在场）——它是**够不着**，
  不是**不工作**。

## 2. 侦察：这条腿**能走**的部分（全部实测，下一片直接可用）

### 2.1 一岛港的**分页**水手菜单（`EventScript_SeviiDestinationsPage1/2`）

RAINBOW PASS 在手之后，所有港口水手走的是 `DrawSeagallopDestinationMenu` 那条**分页**
列表（不进调试面的 `mchoice`）。列表内容由 `VAR_0x8004`（本港）与 `VAR_0x8005`（页）
决定（`game.rs:18323` 的 `seagallop_rows`，与原作 `src/script_menu.c:1255-1286` 同规则）：
**page 0 = 本港之前的四座 + OTHER + EXIT；page 1 = 三行（跳过本港）+ OTHER + EXIT**。

驱动两件事就够：
① 盲按（`A` 开话 → `A` 翻到列表 → `下×N` → `A`；若那一行是 OTHER，脚本自己跳 page 2
→ `下×M` → `A`）；
② **用 `script_pos` 等页面**：列表等按键时，当前帧的脚本标签正好是
`EventScript_SeviiDestinationsPage1` / `EventScript_SeviiDestinationsPage2`
（`st["script_pos"][0]`，比拍帧数稳）。

实测（probe13/probe14，全部落 `(8,5)` 坞口）：

| 航线 | 按法（第一次 A 之后） | 落点 |
|---|---|---|
| 一岛 → 四岛 | `A`，`下×3`，`A`（page 0 行 3 = FOUR ISLAND） | `FourIsland_Harbor (8,5)` |
| 一岛 → 六岛 | `A`，`下×4`，`A`（OTHER），`下×1`，`A`（page 1 行 1 = SIX ISLAND） | `SixIsland_Harbor (8,5)` |
| 四岛 → 六岛 | 同上一行（page 1 行 1） | `SixIsland_Harbor (8,5)` |
| 六岛 → 五岛 | 同上（origin SIX 时 page 1 = FOUR/FIVE/SEVEN/OTHER/EXIT） | `FiveIsland_Harbor (8,5)` |
| 五岛 → 一岛 | `A`，`下×1`，`A`（page 0 行 1 = ONE ISLAND） | `OneIsland_Harbor (8,5)` |

### 2.2 四座岛的街面（门/缝/梯子）

| 位置 | 门/缝 | 备注 |
|---|---|---|
| 一岛 | 港门 (12,18) ↔ `OneIsland_Harbor`；PC 门 (14,5) | 港内门 (8,2) ↔ 一岛 warp id 3；水手在 (8,6)，站 (8,5) 面朝下 |
| 四岛 | 港门 (10,28) ↔ `FourIsland_Harbor`；冰瀑洞口 **(38,12)**，从 (38,13) 按上 | 街面要**过水**（`walk(..., water=True)`，(10,28)→(38,13) 的路被 x≈32-41 的水面切开） |
| 冰瀑洞入口 | 上岸 (17,30) → 冲浪 → 梯子 (10,21) → 1F **(3,17)** | 上层台地的梯子 (9,7) → 1F (2,8)（要水瀑，见 §1） |
| 六岛 | 港门 (11,23) ↔ `SixIsland_Harbor`；东缝 **(23,12)** → `SixIsland_WaterPath (0,52)` | 六岛街面 24×30，y=12 那条横线是主路 |
| WaterPath | 南巷 x=7/8 一路到 y=88 → (1,90) → **西缝 → `SixIsland_RuinValley (47,10)`** | 24×100；y=51 那排 x=0..2 是 ledge（往南跳），南段的 `..` 是唯一旱路 |
| 五岛 | 港门 **(12,14)**，从 (12,13) **按上**进港（(12,15) 是墙）；东缝 **(23,12)** → `FiveIsland_Meadow (0,12)` | 门那一格两边 (11,14)/(13,14) 也可站 |
| 五岛 Meadow | 仓库门 **(12,21)**（24×40 图上），从 (12,22) 按上；西缝 (0,y) → `FiveIsland (23,y)` | 门口对面就是 (11,27)/(17,5)/(18,18) 三个火箭队员（进仓库的密码幕之后才打） |

### 2.3 这条链剩下的几站，内容用例已经用真实输入钉过

`content_regression.py` 的第 47 例（`m35-sapphire-and-machine`）把
braille 门（CUT 闸门 + `ruin_braille_cut`）→ 四坑（`PIT_HOPS`，逐层落点 = 目的地 warp
自己的格子）→ SapphireRoom（拾取 + 盗贼 + "Yes, nah, CHANSEY" +
`sapphire_stolen`/`learned_warehouse_password`）→ 出洞（楼梯 + (13,7) 南 ledge +
(6,9) 箭头垫）→ 五岛仓库（**60 步 `WAREHOUSE_MAZE`**，`MB_SPIN_*` 0x54-0x57 +
`MB_STOP_SPINNING` 0x58，逐格验落点）→ GIDEON（`FLAG_RECOVERED_SAPPHIRE`）→
一岛 PC 的 CELIO 那一幕（三个旗标 + 场景 var 6 + L50 RAIKOU）→
`nav_to(1,12)` 换图进 `CeruleanCave_1F` 全部走过一遍。腿把这些原样搬过去即可
（把里面的 `g.cmd(cmd="warp", …)` 换成 §2.1/§2.2 的走法）。

## 3. 腿的施工图（下一片可直接照做）

**里程碑**：`m35_sapphire`，档落在**一岛 PC**（CELIO 的柜台前 (15,7) 附近；
`m34_ruby` 的档就在这一步，形状一致）。**五个子边界**：

| 子边界 | 站台（终点） | 走法要点 |
|---|---|---|
| `m35a_icefall` | 四岛：冰瀑洞那一站之后（**旗标举起**） | 一岛港 `下×3` → 四岛港 → 街上 `water=True` → 洞口 (38,13) → 入口洞 (17,30) → 冲浪 (10,21) → 1F (3,17) → **（缺下落链，见 §1）** |
| `m35b_six` | 六岛 Ruin Valley 的门前 (24,26) | 四岛港 `OTHER→page1 下×1` → 六岛港 → 街 → (23,12) 东 → WaterPath 南巷 → (1,90) 西 → RuinValley (47,10) → (24,26) |
| `m35c_dotted` | 出洞后的 Ruin Valley | 门（CUT）→ 四个坑 → SapphireRoom（盗贼）→ 楼梯/ledge/箭头垫出洞 |
| `m35d_warehouse` | 五岛仓库 GIDEON 之后（SAPPHIRE 到手） | 六岛港 `OTHER→page1 下×1` → 五岛港 → 街 (23,12) 东 → Meadow (0,12) → (12,22) 按上 → 仓库 (24,25) → 60 步迷宫 → (27,5) 按上打 |
| `m35e_celio` | 一岛 PC：CELIO 收下 SAPPHIRE、机器接通、`FLAG_HIDE_CERULEAN_CAVE_GUARD` 举起 | 五岛港 `下×1` → 一岛港 → 街 → PC (14,5) → (15,7) 面朝上说话 |

* 每个子边界的白屏阶梯照 `m34_ruby` 的形状（`[sapphire] … pass N fainted …`），
  重规划点用「玩家醒来在哪张图」分流：四岛/六岛/五岛的港与 PC 都算「回程重走」的起点。
* `m35a` 的**两种收尾**（取决于父代理怎么修，见 §4）：
  A. 补全下落链 → 走 `warphole` 那一条：1F 踩两次薄冰 → B1F 冰面房 → 梯子 (15,16) →
     1F-E → HM07 的球 → 教 WATERFALL → 回入口洞 (17,21) 冲浪朝北按 A 爬瀑 → 上层台地
     → 梯子 (9,7) → 1F (2,8) → (3,6) → **Back**（进图即举旗标 + 揭示家里的 Lorelei）。
  B. 换站台（把 `hidden_on_entry` 那条链挂到一张**走得到**的图上）→ 走到那张图即可，
     其余照旧。
* 幂等：`leg_parts(resume, parts, "m35")` 照 `m34_ruby` 的写法；尾巴（CELIO 那一幕）
  放在 parts 之外。

## 4. 门控（本片实测）

| 门 | 结果 |
|---|---|
| 内容 | **47/47 pass、0 fail、99.8 s**（`/tmp/m1090/content/report.json`）；用例数与 M1089 相同（本片没加例） |
| 并行门 | **48 段 = 34/34 里程碑 PASS、`failed: []`、`orphans: []`**（`--jobs 8 --budget 700 --plan scripts/playthrough-plan.json`，`/tmp/m1090/parallel/`，见下）—— plan/checkpoints/腿一个字没动，数字与 M1089 同 |
| 单腿 `--from m34_ruby --until m35_sapphire` | **跑不了**：`m35_sapphire` 没登记（腿走不通，见 §1）。替代证据：**本片所有走法都用探针脚本真实输入跑过**（`/tmp/m1090/recon*/` 与 `recon-probe*.log`），另跑一条**已登记的**单腿当冒烟：`--from m34d_ruby --until m34_ruby` **PASS 8.6 s / 2 战 / 0 白屏**（`/tmp/m1090/smoke-leg.log`） |
| app / data | **1655 / 326、0 failed**（父代理的 G3/G4 修复就在这两条门里：`warehouse_sapphire_and_move_tutor` 已按"战后让编译脚本跑完再读包"改写，并断言宝石**恰好一颗**） |
| 内容 | **47/47、0 fail**（`/tmp/m1090b/content/`；用例走的正是被改动的两条路径：仓库门与 GIDEON 那一幕） |
| 并行门 | 见上表（集合未变；父代理的两处改动**不在任何一条腿的路径上** —— 全仓 `playthrough_frlg.py` 里 `RocketWarehouse`/`SCIENTIST_GIDEON`/口令旗标的出现次数都是 **0**，所以 34/34 那趟对它同样成立） |

## 5. 收尾

`scripts/battery.sh`：**playthrough 估值不动**（2400 还是它 —— 没登记新腿，plan 没变）；
content 那行是粗略估值（60 s），不动。`scripts/playthrough-checkpoints/` **没写**
（`git status` 里只有本文件的 notes 与两处文档）。`/tmp/m1090/` 留给父代理看：
`recon-probe*.log` + `recon/`（走法侦察）、`content/`、`parallel/`、`smoke-leg.log`、
`BLOCKER.md`（本片开头的现场速报）。

## 6. 遗留与下一片

### 6.1 卡住腿的这一条（端口侧，需父代理定夺）

**冰瀑洞 1F 的冰面下落链三条**：`setstepcallback`（每步回调：`0x26`→`0x27`→冰洞
metatile 646 + `VAR_TEMP_1 = 1`）、`SetIcefallCaveCrackedIceMetatiles`（OnLoad 的旗标
还原）、`warphole`（`SetWarpDestination(map, WARP_ID_NONE, x, y)` + `DoFallWarp`，
**同坐标换层**）。端口的地图目前是静态的（`GameMap` 一次性从资产载入、
`behavior_at`/`is_blocked` 直接读），所以要落地这三条还得加一层「本图 metatile 覆盖表」。

**另一条更小的路（端口已有先例）**：`hidden_on_entry` 里那张 `FourIsland_IcefallCave_Back`
换成一张**走得到**的图 —— 先例是同一张表里的
`FiveIsland_LostCave_Room10 | FiveIsland_ResortGorgeous_House`（"the port has no Lost Cave
chain, so her house counts too"）。候选：`FourIsland_IcefallCave_1F`（同一座洞、走得到，
本片 probe12 已验证到 (3,17)）或 `FourIsland_LoreleisHouse`（原作里那场戏的下场就是她
在家）。一行改动即可解锁整条 m35 的腿；代价是与原作那一幕的对应关系变粗，得在
`hidden_on_entry` 的 doc 里写明。

### 6.2 本片顺带量到、没动的

* `MB_THIN_ICE(0x26)` / `MB_CRACKED_ICE(0x27)` 在端口里**当普通地板**（`map.is_blocked`
  只看碰撞层，`behavior_at` 认得出来但没人用）；`METATILE_SeafoamIslands_IceHole`
  那类 `MB_FALL_WARP(0x66)` 端口只在**静态**格子上当「站在上面的 warp」处理
  （`resolve_warp_dest` 要该格有 warp 事件），运行时换 metatile 的那条路完全没接。
* 冰瀑洞 B1F 的冰面**滑动**是有的（`MB_ICE 0x23`，`game.rs` 有单测），冰洞/薄冰不是。
* M1089 的 G3/G4 由父代理在本片期间修掉（`game.rs`：盗贼补举
  `FLAG_LEARNED_YES_NAH_CHANSEY`、GIDEON 的宝石只发一次）—— 本片没碰，也没据此改任何断言。

### 6.3 腿登记之后

`the_cerulean_cave`（早已写好、只差接线）接进 m33 的 tour：洞里十种
MAGNETON/PARASECT/MACHOKE/PRIMEAPE/DITTO/ELECTRODE/WOBBUFFET + GRAVELER +
POLIWHIRL/GYARADOS（M1087 起）

## 6. 父代理这一半：G3/G4 两处缺口修掉（已提交）

| 缺口 | 现场 | 修法 |
|---|---|---|
| **G4 GIDEON 的 SAPPHIRE 发两颗** | 端口手写的收尾（`bag.add("SAPPHIRE", 1)` + `set_flag FLAG_RECOVERED_SAPPHIRE`）与**编译**的 `…_DefeatedGideon`（`setflag` + `giveitem`）都发 → 战后包里两颗，CELIO 的 `removeitem` 只收一颗、交完还剩 1（原作 0） | 手写收尾只剩端口自己的标记（`got_sapphire`），物品与旗标**交给编译脚本**；字段通知也去掉（编译 `giveitem` 自己打盒）。`warehouse_sapphire_and_move_tutor` 改成"战后把编译尾段驱动完再读包"，并断言 `count("SAPPHIRE") == 1` |
| **G3 口令旗标的拼法没互认** | 盗贼举的是端口标记 `learned_warehouse_password`，而仓库门的编译行问的是 ROM 旗标 `FLAG_LEARNED_YES_NAH_CHANSEY`（`SixIsland_DottedHole_SapphireRoom/scripts.inc:54` → `FiveIsland_Meadow/scripts.inc:12`） | 盗贼那一幕**同时**举 ROM 旗标（`set_flag("FLAG_LEARNED_YES_NAH_CHANSEY")`），编译门从此自己看得见口令；端口原有的手写闸门留着不碍事 |

验证：app **1655** / data **326**、0 failed；内容 **47/47**、0 fail（`/tmp/m1090b/content/`）。
两处都在 `game.rs`，都不在任何一条 playthrough 腿的路径上（见上表）。

（G5 —— braille 门那一幕的手写一按 —— 没有动：它要接的是
`SixIsland_RuinValley_EventScript_DottedHoleDoor`（YESNO + braille 页）加
`CutMoveRuinValleyCheck`/`CutMoveOpenDottedHoleDoor`（`src/field_specials.c:2296-2318`）
的野外 CUT 钩子；`braillemessage`/`waitbuttonpress` 端口都已支持（`game.rs:22887` /
`:21193`），所以下一片可行。留在队列里。）
