# M1082：Dunsparce 隧道的两态合一（`OnTransition` 交还给原作）

作业单：M1081 §7.3 —— "等有人把写者改成读 `FLAG_SYS_NATIONAL_DEX` 并跑一遍
m31/m24 的腿再删 `MAP_SCRIPTS_HAND_WRITTEN`"。本片把这件事做完，另外把
M1081 §7.1.1 第一条（宝可梦塔 2F"单向口袋"）查清楚了。

## 1. 原作链

`data/maps/ThreeIsland_DunsparceTunnel/scripts.inc:5-20`：

```
ThreeIsland_DunsparceTunnel_OnTransition::
	setworldmapflag FLAG_WORLD_MAP_THREE_ISLAND_DUNSPARCE_TUNNEL
	specialvar VAR_RESULT, IsNationalPokedexEnabled
	copyvar VAR_0x8008, VAR_RESULT
	call_if_eq VAR_0x8008, TRUE,  …_SetLayoutDugOut        ; setmaplayoutindex DUG_OUT
	call_if_eq VAR_0x8008, FALSE, …_MoveProspectorToWall   ; setobjectxyperm 6,3 + FACE_RIGHT
	end
```

`IsNationalPokedexEnabled`（`src/event_data.c:106-113`）读三样：存档魔数 0xB9、
`VAR_NATIONAL_DEX == 0x6258`、`FLAG_SYS_NATIONAL_DEX`。M1081 之前端口的
`EnableNationalPokedex` 只写旗标（M1081 修好，三样一起写），而隧道的两个 port 侧
写者读的是端口自己的战后标记 `national_dex_ready`（名人堂举的），于是三处状态
互相不一致，整族 map script 被 `MAP_SCRIPTS_HAND_WRITTEN` 挡着。

## 2. 本片的改动

| 位置 | 改了什么 |
|---|---|
| `game.rs`：新 free fn `national_dex_enabled(story_flags, vars)` | `VAR_NATIONAL_DEX == 0x6258 && FLAG_SYS_NATIONAL_DEX` —— 与端口自己的 `IsNationalPokedexEnabled` special 同一条规则，注释里点名 `event_data.c:106-113` |
| `game.rs`：`apply_map_onload` 的 dunsparce 分支 | 改读 `national_dex_enabled(...)`（构造/进入地图那一次的问题）；注释写成"编译行也会跑，这里是同一问的两处问法" |
| `game.rs`：`spawn_npcs` 的 `MoveProspectorToWall` 规则 | 同上；`SpawnState` 增 `vars` 字段（3 处构造：`spawn_state`、新游戏路径、1 条旧测；另 1 处解构） |
| `game.rs`：`MAP_SCRIPTS_HAND_WRITTEN` | **删掉 `ThreeIsland_DunsparceTunnel` 那一项** —— 整族 map script（`OnTransition`）开始按数据跑 |
| `game.rs`：`dunsparce_prospector_nugget`（旧测） | 加"对照臂"：只有 `national_dex_ready` 时 prospector 仍在 (6,3)、(25,4) 仍堵；补上 var+flag 那对之后才 (23,2) + 通道打开 |
| `content_regression.py`：新用例 `dunsparce-tunnel-national-dex`（第 45 例） | 走**编译行**：`setworldmapflag` 是"这一族真的跑了"的证人（端口里只有脚本写它，M587），两态读布局与 prospector 的格子；含"旗标在、var 不在 → 仍是未挖开"的对照 |
| `playthrough_frlg.py`：m33 腿的注释 | 删掉"隧道写者仍读端口标记"那半句（已经不成立），指向新用例 |

## 3. 证据（release 二进制上的探针，`/tmp/m1082/`）

```
$ python3 /tmp/m1082/probe_dunsparce.py     # m33 档（三件套齐全）
map ThreeIsland_DunsparceTunnel 5 3
worldmap flag set: True                     # 编译行的 setworldmapflag
prospector: [(23, 2, None)]                 # setmaplayoutindex 那一支
blocked (25,4): False tile g

$ python3 /tmp/m1082/probe_dunsparce2.py    # 三态
undug (flag cleared):  prospector [(6, 3)] | (25,4) blocked
undug (var cleared):   prospector [(6, 3)] | (25,4) blocked
dug (pair restored):   prospector [(23, 2)] | (25,4) open
```

## 4. 宝可梦塔 2F 的"单向口袋"：查证结论 —— **不是端口缺陷，是驱动的边界**

M1081 §7.1.1 把"腿走到 2F 的西口袋就出不来"记成了一条待查线索。查证：

1. **布局是原作的**：`cmp assets/maps/PokemonTower_2F/map.bin
   /Users/liuyanghe02/develop/pokefirered/data/layouts/PokemonTower_2F/map.bin`
   逐字节相同。
2. **端口的格子也通**：`get_map` 里 2F 的西口袋 = `(2..6,12)`、`(4..6,11)`、
   `(3,13)`、`(4,9..10)`，唯一出口是 **(4,10) 那格楼梯**（快照里的 `w` = 站立
   warp）；按方向键实测是通的（(4,12)→(4,11) 成功、(7,12) 是墙）。
3. **驱动规划不了它**：`scripts/frlg.py:92` 的 `NAV_BLOCKED = set("#lwa~")` 把
   `w`/`a` 当墙，所以"走进去"之后 `bfs` 找不到任何出口 —— 复现了四条走法全失败：
   `(4,12)→(18,10)`、`(18,10)→(4,10)`、`(4,9)→(2,12)`、`(6,12)→(18,10)` 都是
   `no path`（同一次快照的图上这些格子是连通的）。
4. **原作里这也不是陷阱**：`TOWER_STAIRS` 的 2F 行就是 `approach (4,9)` +
   `press down` → 落到 3F `(4,10)`；下到 2F 的人站在 (4,10)，往上一格就是 2F
   主厅。也就是说"口袋"的出口**本来就是那格楼梯（踩上去换层）**，只是驱动的 BFS
   不会把"踩上 warp 格"当成一步。

**要补的是走法部件**：一条"走到 warp 格前、转向、按下去、容忍换图"的通用走法
（`enter_warp` 已经是这个形状，`heal_at_center` 在用；塔的腿该用它，而不是
`nav_to(楼梯格)`）。本片不动它 —— 它属于驱动，改了会动抓档的走法；记在这里，
下一片做。塔仍值 GASTLY / CUBONE / HAUNTER = 3 种，等级 14–25。

## 5. 门控（本片实测，`/tmp/m1082/`）

| 门 | 结果 |
|---|---|
| app 单测 | **1654 passed / 0 failed / 11 ignored**（55.5 s；本片改的是既有 `dunsparce_prospector_nugget` 的对照臂，条数不变） |
| data 单测 | **326 passed / 0 failed**（2.1 s） |
| 内容回归 | **45/45、0 fail**（88 s；新例 `dunsparce-tunnel-national-dex` 单跑 0.5 s，`/tmp/m1082/gates/content1/report.json`） |
| oracle | 79 场景、`strict_ok=True`、`calibration_ok=True`、`needs_review=[]`（879 s） |
| 并行门（电池里那趟） | **43 段 = 33/33 里程碑 PASS**、**976 战 / 23 白屏**、最慢段 **791.7 s**、`failed: []`、`orphans_killed: []`（与 M1081 的 976/23 逐项相同 —— 本片动的是生成对象时的闸门，没落在这条路的骰子面上） |
| 电池 | **22 阶段全过、50 分 31 秒、exit 0**（`/tmp/m1082/battery/`；playthrough 阶段 1532 s） |

## 6. 收尾

`pgrep -fl "playthrough|firered-app|visual_oracle|content_regression|battery"` 复查为空
（见提交信息里的收尾段）；本片的探针与门控证据在 `/tmp/m1082/`，提交后清掉。

## 7. 遗留（下一片）

1. **驱动走法部件**：能"终点是 warp 格"的规划（§4）；补完塔那一站就能把
   GASTLY / CUBONE / HAUNTER 收进 m33 的账。
2. **华蓝洞窟的洞口**：M1081 §7.1.1 的第二条还开着 —— 守卫的旗标由一岛 PC 的
   Network Machine 那场戏 `setflag`（`OneIsland_PokemonCenter_1F/scripts.inc:277`），
   要确认的是 (1,12) 那口 warp 有没有第二条进路（守卫是不是唯一闸门）。
3. M1080 §7 的队列不变：CASTFORM、Celio/DottedHole 第二段、五岛蛋先生那批。
