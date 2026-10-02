# M1063 —— 连续游玩延伸到 m27：园长的金牙 → HM04（力量）

日期：2026-10-02。仓库 HEAD `5064bdf5`（M1060+M1061+M1062 之后，本片的改动在工作树里）。
作业单：从 `m26_earth_badge`（常磐道馆内、八枚徽章 + TM26）把连续游玩推到 **m27** ——
回紫堇市、狩猎地带拿**金牙**、交给园长换 **HM04**，并**实测一次推石**。

**状态：绿。** 单腿 `--from m26_earth_badge --until m27_strength` **PASS 233.5 s / 43 战 /
0 白屏 / exit 0**；四道别的门与抓档对拍见 §5/§6。本片只动
`scripts/playthrough_frlg.py`（新增 m27 一条腿 + 五个边界）、`scripts/playthrough-plan.json`
（m27 自己的三行切点）、`crates/firered-app/src/game.rs`（**只加 3 条单测**，行为一行没改）
与文档；`scripts/playthrough-checkpoints/` 只在抓档里被重写。

## 1. 路线（m27 的四段）

出发点：m26 把玩家留在 `ViridianCity_Gym (2,3)`（GIOVANNI 已倒、八枚徽章、TM26 在手、
`VAR_MAP_SCENE_ROUTE22 = 3`）。

| 子边界 | 走法（全部实测） |
|---|---|
| `m27a_road` | 出馆：站 (17,21) 朝下按 = (17,22) 的 `MB_SOUTH_ARROW_WARP` 淡出回常磐街 → 常磐中心治疗 + 商店（3 瓶 POTION/1 瓶 ANTIDOTE）→ m06 的 `cross_forest`（常磐北门 → 2 号路 → 常磐森林 → 2 号路北半 → 尼比市）→ 尼比中心 → m08/m09 的 `to_mt_moon`（3 号路的之字 → 4 号路 → 月见山 1F）→ 月见山**东穿**：1F (5,6) 下 B1F，西半 (22,18) 下 B2F，(5,10) 回到 B1F **东半**，(45,4) 出到 4 号路 → (76,9) 按下的**单向跳台**落 Cerulean 西缘 → 华蓝中心 + 商店（6 瓶 POTION/1 瓶 ANTIDOTE）→ **披屋那条路**（m13 的 `m13_cerulean_south_lane`：东北那栋被抢的 House2 的 (30,11) 门 → 后墙的洞 (4,1) → 围栏院子的 x39/40 夹道 → 城南条 → (29,38) 按下）落 5 号路 → 5 号路南下 (24,31) → 南城门房 `Route5_SouthEntrance`（北门 (24,32) 进、走 (4,1) 那条夹道到 (4,8)、南门 (4,9) 出）→ **萨哈市北门 (34,5)** → 萨哈中心 → `saffron_to_lavender`（8 号路西门房 + 8 号路东行）→ 紫堇镇中心 + 商店（4 瓶 SUPER POTION）→ `lavender_to_route12` → `route12_gate_bypass`（12 号路北门房）→ `road_to_fuchsia`（12/13/14/15 号路）→ **紫堇市**，中心治疗 |
| `m27b_safari` | 狩猎地带售票口（`FuchsiaCity` (24,5) 的屋）：¥500 + 30 颗 SAFARI BALL + 600 步 → CENTER 区东口 → EAST 区 → NORTH 区 → **北区西口** (10,34)/(11,34) → WEST 区 (31,5)：沿 x=31 的走道南下到金牙那口球所在的高台走道 |
| `m27c_teeth` | (28,15) 面北按 A 拿 **金牙**（`SafariZone_West_EventScript_ItemGoldTeeth` → `finditem ITEM_GOLD_TEETH`）→ 原路出园（m23 的 `safari_leave`：West→North→East→Center→入口屋的出园戏）→ 紫堇市（Fuchsia）的中心治疗 |
| `m27d_warden` | 园长的家（`FuchsiaCity` (33,31) 的门，站 (33,32) 朝上）：(3,6) 面北按 A，先答他那句胡话（YES），再按 A 交金牙 → **HM04 入包 + `got_hm04`** |
| `m27_strength`（tail） | HM04 教给主力（忘掉 EMBER，槽位 2）→ 站到石头的东侧 (12,6) 面左 → 队伍页用 STRENGTH（`FLAG_SYS_USE_STRENGTH` 起来）→ **按左把石头从 (11,6) 推到 (10,6)** → 玩家进 (11,6) → 壁龛 (11,5) 的 **RARE CANDY** 拿走（路真的通了） |

为什么不是海路/飞空（作业单列的两条，如实记）：**飞空没有**（HM02 不在包里 —— 包里只有
HM01/HM03，且这只队伍没有 FLY；`FLAG_GOT_HM02` 不在旗标表里，源头上是 16 号路那栋房子
的差事，本片没做）；**海路太绕**（要逆穿海之洞穴的西口→东口，见 §2.3 的现状），而作业单
自己点的陆路（常磐 → 2 号路/常磐森林 → 尼比 → …）正好把 m06/m08/m09/m22 已经绿过的
helper 全都复用上 —— 新增代码只有"华蓝城南条 → 5 号路 → 萨哈北门"这一段和狩猎地带/园长家。

## 2. 量到了什么（作业单 §2 的四项）

### 2.1 推石头的原作规则（逐格量 + 端口对照）

**原作**（`src/field_player_avatar.c`）：

* `TryPushBoulder`（:617-647）的门是 **`FLAG_SYS_USE_STRENGTH`**（没这个旗标连提示都
  没有，静默拒绝）；眼前那一格必须坐着 `OBJ_EVENT_GFX_PUSHABLE_BOULDER`；**落点**的判据是
  `MapGridGetMetatileBehaviorAt(落点) == MB_FALL_WARP || (GetCollisionAtCoords(石头, 落点,
  方向) == COLLISION_NONE && !MetatileBehavior_IsNonAnimDoor(落点)` —— 也就是"洞一定收，
  其余必须是**彻头彻尾没有碰撞**的一格（没墙、没对象）且不是非动画门"。
* **没有"方向"限制**：四个方向一视同仁，条件是"你要站的那一格能站 + 石头要去的那一格空"。
* 推起来是一幕小戏（`StartStrengthAnim` → `Task_BumpBoulder`，:1400-1459）：
  `DoBoulderInit` 锁住玩家的场地控制（`preventStep = TRUE`）→ `DoBoulderDust` 给玩家上
  "原地踏步"（16 帧）、给石头 `GetWalkSlowerMovementAction(方向)`（**MOVE_SPEED_SLOWER
  = 24 帧一格**）、在石头**原来那一格**放 `FLDEFF_DUST`、播 **`SE_M_STRENGTH`** →
  `DoBoulderFinish` 等两边动作都完 → `HandleBoulderFallThroughHole`（落点是洞就掉层：
  本层对象隐藏、下层那只有 `trainer_type` 里写的**揭示旗标**的孪生出现）+
  `HandleBoulderActivateVictoryRoadSwitch`（落点是 `MB_STRENGTH_BUTTON` 就压开关）。
* **朝向**：石头的动作是"走"，所以推完**朝推的方向**（实测端口也是：推左之后
  `facing = "left"`）。**玩家**只原地踏步，不跟进去 —— 手还按着的话，下一步才踏进空出来的格。
* 手动路（对石头按 A）是另一套：`EventScript_StrengthBoulder`
  （`data/scripts/field_moves.inc:119-133`）要 **`FLAG_BADGE04_GET`**（彩虹徽章）→
  已经用过就印"…made moving boulders possible"→ 要队伍里有 `MOVE_STRENGTH` →
  问 `Text_UseStrength`（YES/NO）→ `FLDEFF_USE_STRENGTH` → `EventScript_UseStrength`
  （`setflag FLAG_SYS_USE_STRENGTH` + 那句"…can move boulders"）。
* 队伍页那条路的门是**同一枚徽章**（`CursorCB_FieldMove` 的七条秘传技表：FLASH→徽章 1、
  CUT→2、FLY→3、**STRENGTH→4**、SURF→5、ROCK SMASH→6、WATERFALL→7），
  额外要求"面前就是可推的石头"（`SetUpFieldMove_Strength`，`src/fldeff_strength.c:14`）。

**端口现状**（`crates/firered-app/src/game.rs`）：

* `try_push_boulder`（:28572）逐条对上了门（`FLAG_SYS_USE_STRENGTH`）、对象类型、落点判据、
  MOVE_SPEED_SLOWER 的 24 帧、玩家的 16 帧原地踏步、原格的灰尘、`SE_M_STRENGTH`；
  `finish_boulder_push`（:28851）做落账（`boulder_moves` 持久化、掉层、VR 开关）。
* **一处小差**：端口的落点判据写的是 `!is_blocked && 无 NPC && 不是玩家自己那格`，
  **少了 `!MetatileBehavior_IsNonAnimDoor`** 那半 —— 一格里"能走但不是门"的非动画门
  原作拒绝、端口会推。可达存档上没有这种格，只记录。
* 端口**两套手动路都在**：`EventScript_StrengthBoulder`（含 BADGE04 门与 YES/NO）与
  `EventScript_FldEffStrength`（队伍页）都是语料里的 runnable 脚本；队伍页那一行的徽章表
  在 `firered-data/src/party_menu.rs` 的 `field_move_badge`。
* **实测（m27 的 tail，都是实机数字）**：园长的家 (11,6) 的石头，玩家站 (12,6) 面左 →
  `FLAG_SYS_USE_STRENGTH` 起 → 一按之后石头在 **(10,6)**、**朝向 `left`**、玩家落在
  **(11,6)**；存档 `boulder_moves` 里那一条是
  `{"map":"FuchsiaCity_WardensHouse","x":11,"y":6,"nx":10,"ny":6}`；壁龛 (11,5) 的
  RARE CANDY 拿到（**推之前那一格是撞不过去的**：`collide_at(11,6)` 为真）。

### 2.2 HM04 在野外的使用条件

* 原作：**彩虹徽章**（`FLAG_BADGE04_GET`）+ 队伍里有一只学得会/已经会 STRENGTH 的怪；
  "用"分两处入口（队伍页的 FIELD MOVES 行、对石头按 A 的那句问），两条都会
  `setflag FLAG_SYS_USE_STRENGTH`，而这个旗标**换图就清**（`ClearTempFieldEventData`，
  `TryPushBoulder` 读的就是它）。
* 端口：`try_push_boulder` 读同一个旗标（`game.rs:28578`），队伍页那条路的徽章表与
  面前有石头的要求都在（M809 起）；实测本片走的是**队伍页**那条（`pick_field_move`），
  教 HM04 的对象是主力 CHARIZARD（**HM 不被消耗**：教完 `bag HM04 x1` 仍在）。
* HM04 到手的那条链：园长家 (3,5) 的园长是**手写的**（交互分派
  `game.rs:79528` → `warden_interact`），旗标是 story flag **`got_hm04`**，
  不是语料脚本那条链的 `FLAG_GOT_HM04`/`removeitem ITEM_GOLD_TEETH`
  （**端口 vs 原作的一处差**：语料里 `FuchsiaCity_WardensHouse_EventScript_Warden` 是
  runnable 的，但分派先落到手写路径；两条都会把金牙从包里拿走、给 HM04，效果等价，
  只是旗标名不同 —— 腿里断言的是 `got_hm04`）。

### 2.3 金牙那口球的取得链

* `data/scripts/item_ball_scripts.inc:213-215` 的
  `SafariZone_West_EventScript_ItemGoldTeeth: finditem ITEM_GOLD_TEETH`；对象在
  `SafariZone_West` 的 **(28,14)**（`OBJ_EVENT_GFX_ITEM_BALL`，旗标
  `FLAG_HIDE_SAFARI_ZONE_WEST_GOLD_TEETH`）。
* **走通的路只有西北那一片**（同 M1050 的单口判据）：NORTH 区的**西口**
  (10,34)/(11,34) → WEST (30,5)/(31,5)，从落点 (31,5) 沿 x=31 的走道南下 **11 步**到
  (28,13)/(28,15)（高台在左手边）；**东口** (38,5) 那一半到不了（§6 的单测里用
  引擎自己的 `elevation_step_ok` 洪泛钉住）。球从 (28,15) 面北按 A 拿。
* **再进园球还在不在**：不在了 —— 球自己的旗标 `FLAG_HIDE_SAFARI_ZONE_WEST_GOLD_TEETH`
  被 `finditem` 的场景立起来（腿里断言），和所有 item ball 一样是"拿过就没有"。
* 出园走 m23 的 `safari_leave`（West→North→East→Center→入口屋的出园戏，M1054 那套）；
  本片一趟**没触发 TimesUp**：见 §3 的步数账。

### 2.4 作业单点名的海之洞穴 B1F/B2F 石头：**这块不在图上**（量清了）

* `Route20_OnTransition` 是**语料里的可跑脚本**（`assets/scripts/map_scripts.json`）：
  `call_if_unset FLAG_STOPPED_SEAFOAM_B3F_CURRENT, Route20_EventScript_ResetSeafoamBouldersForB3F`
  → **setflag** `FLAG_HIDE_SEAFOAM_B1F_BOULDER_1/2`、`B2F_BOULDER_1/2`、`B3F_BOULDER_1/2`
  + **clearflag** `FLAG_HIDE_SEAFOAM_1F_BOULDER_1/2`（B4F 那两只是同一形）。
* 实测：`m24b_sea` 那一档（刚过 20 号路东海）就已经带着这 8 个旗标，m26 档也一样；
  本片用探针在 `SeafoamIslands_B1F`/`B2F` 里读 NPC 表 —— **一块石头都没有**，
  1F 才有两块（(22,12)/(32,9)），B3F 的 (23,8)/(24,8) 那对加 B3F 的四块 Strength 石头也
  在隐藏名单里。**M1055 说"B1F/B2F 的石头也没推——不需要"，实测是那时它们根本不在图上**
  （M1055 过 20 号路那一步就已经触发了这条重置；不是没走到，是没有石头可推）。
* 端口两套"电流已停"的写法不一致（**如实记，本片不改引擎**）：手写的
  `refresh_seafoam_currents`（game.rs:28947-28968）用的是老标记 story flag
  `seafoam_b3f_current_stopped`/`seafoam_b4f_current_stopped` —— 抓档快照里 **m01_boot
  那一档就已经带着这两个标记**，而全树只有这一个函数会 push 它们（它按"B3F 那对隐藏旗标
  都是落的 = 石头在 = 排水口堵着"判定，新游戏的第一次载图就是那个相位）；
  `apply_map_onload` 拿这个标记把 B3F/B4F 的水道换成静水布局；
  而语料脚本读的是 ROM 旗标 `FLAG_STOPPED_SEAFOAM_B3F_CURRENT`（**从头到尾没人立**）——
  于是"静水布局"生效、重置也生效，两头都按各自的理解走。要动的话就在
  `refresh_seafoam_currents` 里同时立 `FLAG_STOPPED_SEAFOAM_B3F_CURRENT`/`B4F` 那一对
  （或者反过来让 OnTransition 读老标记），但那会改掉 M1055 走通的静水走法，本片只记录。
* 因此本片把"实测一次推石"放在**园长家 (11,6)** —— 全游戏离 HM04 最近的合法推点
  （作业单允许"更近的合法推石点就报出来"）；1F 的 (22,12) 是洞外最近的一块
  （(22,11)/(22,13)/(21,12)/(23,12) 四向都空，(23,12) 不是洞 ⇒ 四向都能推一格）。

## 3. 步数账（狩猎地带的 600 步，全是实机读数）

`safari` 的调试字段是 `[active, 剩余步数]`（进园那一帧 600 减去门口到垫子的几步）：

| 时点 | `safari` | 用掉 |
|---|---|---|
| 售票口答完 YES、落到 CENTER 区 | `[1, 596]` | 4 |
| WEST 区 (31,5)（北区西口落点） | `[1, 336]` | 264 |
| 金牙那口球 (28,14) | `[1, 324]` | 276 |
| 出园路上：NORTH 区落点 | `[1, 311]` | 13 |
| …EAST 区落点 | `[1, 179]` | 132 |
| …CENTER 区落点 | `[1, 69]` | 110 |
| 入口屋（出园戏把访问关掉） | `[0, 0]` | 69 |

（进出园都是探针逐跳读的：`/tmp/m1063/probe`，与腿里那趟的三次读数
`[1, 596]`/`[1, 336]`/`[1, 324]` 一致。）**一趟共 531 步**，出门时还剩 **69 步**，
所以这趟走的是"提前出园"那扇门（入口屋 OnFrame 第 2 行：问一句 → YES → 收回
SAFARI BALLs → 走下计数器行），**没有触发 TimesUp**；即使触发也是 M1054 的那幕
（第 1 行 `ExitWarpIn`），腿里的 `safari_leave` 两种都认。作业单担心的"600 步烧光"
有 **69 步**余量。

## 4. 改动（文件 / 位置 / 为什么）

| # | 文件 | 改动 |
|---|---|---|
| 1 | `scripts/playthrough_frlg.py` | 新增 m27 那一段：18 个坐标常量、`leave_viridian_gym`、`mt_moon_east_half`/`mt_moon_east`、`route4_to_cerulean`、`the_land_road`、`cerulean_to_route5`、`route5_to_saffron`、`the_east_road`、`safari_to_west`、`safari_teeth`、`warden_hm04`、`boulder_tiles`、`warden_push`、`m27_strength`；`MILESTONES`/`SUB_BOUNDARIES`（4 个子边界）/`MILESTONE_FNS`/模块 docstring 跟上 |
| 2 | `scripts/playthrough-plan.json` | 只加 m27 自己的三行切点：`m26_earth_badge → m27a_road`、`m27a_road → m27d_warden`、`m27d_warden → m27_strength`（既有 19 行一个字没动；不加的话 `build_plan` 会直接报"计划没覆盖整表"） |
| 3 | `crates/firered-app/src/game.rs` | **只加 3 条单测**（园长家石头的推法 + 金牙那口球的单口可达性 + Route 20 重置后海之洞穴只剩 1F 两块石头）；行为零改动 |
| 4 | `scripts/playthrough-checkpoints/` | 重抓（68 档 = 27 里程碑 + 41 子边界） |
| 5 | `docs/TEST_REGRESSION.md` / `docs/PROGRESS.md` / 本笔记 | 数字与口径 |
| 6 | `scripts/content_regression.py` | 加一条场景 **`warden-house-boulder-push`**（40/40）：真按键走队伍页的 STRENGTH 行 → 石头推到 (10,6) → 壁龛打开 → RARE CANDY 拿到；缺徽章那一相也钉了（页面留在原地、石头不动） |

**没有动引擎行为**：本片唯一的 `crates/` 改动是 `#[cfg(test)]` 里的三条测试。

### 4.1 复用与新增的边界

* 复用的 helper（一行未改）：`cross_forest`、`to_mt_moon`、`to_cerulean`、
  `viridian_center`/`viridian_mart`、`cerulean_center`/`cerulean_mart`、
  `m13_cerulean_south_lane`、`saffron_center`、`saffron_to_lavender`、`lavender_mart`、
  `heal_at_center`、`lavender_to_route12`、`route12_gate_bypass`、`road_to_fuchsia`、
  `fuchsia_center`、`safari_enter`、`safari_leave`/`safari_house_out`、`take_item_ball`、
  `take_door`、`enter_warp`、`pick_field_move`、`teach_machine`、`cut_tree`（没用到）等。
* 新 helper 都写成"幂等 + 按当前地图分支"的形状（白屏梯级能从任何一张图上重新规划），
  与 m22–m26 一致。
* **华蓝城南条的两条路都记一下**：本片走**披屋的洞**（m13 的
  `m13_cerulean_south_lane`，不用砍树）；另一条是 (26,32) 的树
  （`cerulean_clear_tree` + 直走城南条），也可以，本片没走。

## 5. 门

（数字见下面各小节；`--plan` 用的还是 `scripts/playthrough-plan-json` 那条命令形状：
`--jobs 8 --budget 240 --plan scripts/playthrough-plan.json`。）

### 5.1 单腿（`--from m26_earth_badge --until m27_strength`）

**PASS，233.5 s（3 分 54 秒）、43 战、0 白屏、exit 0**，证据 `/tmp/m1063/leg-full.log`、
`/tmp/m1063/leg-full/first-clear-report.json`（**收尾前又在当前文件上重跑一次**：
**PASS 234.1 s / 43 战 / 0 白屏**，收尾状态一模一样 —— money 1556、CHARIZARD 58、
trainers 138，`/tmp/m1063/leg-final/`）。腿内节点（日志里的四行）：

* `[road] Cerulean's own kit`（华蓝中心/商店之后的钱账）；
* `[road] Fuchsia again`（紫堇**市**中心治疗完，m27a_road 那一边界）：这一段单独跑
  `--until m27a_road` 是 **204.0 s / 27 战 / 0 白屏**（整腿那一趟的日志不带每节点时间，
  只报总账）；
* 售票 → `m27b_safari`（WEST 区落点）；
* 金牙 → 出园 → 紫堇市中心 → `m27c_teeth`；
* 园长家 → HM04 + `got_hm04` → `m27d_warden`；
* tail：教 HM04（`['SCRATCH','CUT','EMBER','METAL_CLAW']` → `['SCRATCH','CUT','STRENGTH','METAL_CLAW']`）
  → 队伍页 STRENGTH → 推石 `[(11,6)] → [(10,6)]`（玩家落在 (11,6)）→ RARE CANDY。
* 收尾状态：`FuchsiaCity_WardensHouse (11,6)`、money **1556**、
  `bag [TM38×1, POTION×9, ANTIDOTE×2, TM26×1, HM04×1, RARE_CANDY×1]`、
  队伍 `[(CHARIZARD,58,164),(ODDISH,19,48),(RATICATE,22,61),(PIDGEY,13,35),(HORSEA,14,32)]`、
  trainers 135 → 138。

### 5.2 段跑（从 m26 档重放 / 从子边界续跑 / 单档重放）

| 段 | 结果 |
|---|---|
| `m26_earth_badge → m27a_road` | PASS **204.0 s** / 27 战 / 0 白屏 |
| `m26_earth_badge → m27b_safari` | PASS **218.0 s** / 37 战 / 0 白屏 |
| `m26_earth_badge → m27_strength` | PASS **233.5 s** / 43 战 / 0 白屏（整腿） |
| `m27a_road → m27b_safari`（抓档后从新档续跑） | PASS **12.3 s** / 8 战 / 0 白屏 |
| `m27b_safari → m27c_teeth` | PASS **13.3 s** / 8 战 / 0 白屏 |
| `m27c_teeth → m27d_warden` | PASS **2.3 s** / 0 战 / 0 白屏 |
| `m27d_warden → m27_strength`（只剩推石那一按） | PASS **1.6 s** / 0 战 / 0 白屏 |

（`/tmp/m1063/leg-road*`、`leg-safari*`、`leg-full*`、`sub-m27a_road*`、`sub-m27b_safari*`、
`sub-m27c_teeth*`、`sub-push*`；探针另跑了两条短测量：园长家的交换 + 推石、狩猎地带逐跳步数表。
四条"子边界续跑"全绿 = 抓档出来的新档**每一档都能起跑**。）

### 5.3 单测与内容回归

* `cargo test -p firered-app --lib`：**1562 passed / 0 failed / 11 ignored**（= M1060 的
  1559 + 本片 3 条：`the_wardens_boulder_opens_the_rare_candy_nook`、
  `the_gold_teeth_ball_hangs_off_the_west_mouth_only`、
  `route_20s_reset_leaves_only_the_first_floor_boulders`）。
* `cargo test -p firered-data --lib`：**322 passed / 0 failed**（与基线一致）。
* 内容回归：**40/40 pass**，66.1 s（`/tmp/m1063/content-full/report.json`；比 M1062 多一条
  `warden-house-boulder-push` —— 真按键走队伍页 STRENGTH → 推石 → RARE CANDY，缺徽章相也钉了，
  单独 `--only` 连跑 3 次都过）。
* 视觉 oracle：`visual_oracle.py --output /tmp/m1063/oracle` —— **79 场景、严格
  （`strict_ok: true`）、逐张 pass**，全库残差合计 **2 px**（唯一非零仍是
  `battle_transition_trainer` 那 2 px 老账）、20 张逐帧（seq）窗口 0 px、
  注错校准 `calibration_ok: true`、**892.5 s**（`/tmp/m1063/oracle/report.json`；
  本片没动渲染/数据，与 M1062 那趟一致）。

### 5.4 并行门（`--plan scripts/playthrough-plan.json --jobs 8 --budget 240`）

**PASS 27/27**、22 段、**648 战 / 20 白屏**、最慢段 **287.0 s**（`seg07_m12_bill_ticket`）、
段合计 2393.2 s、整趟 **340.3 s**、exit 0（`/tmp/m1063/parallel.log`、
`/tmp/m1063/parallel/first-clear-report.json`）。m27 自己的三段：

| 段 | 结果 |
|---|---|
| `seg20_m27a_road`（`m26_earth_badge → m27a_road`） | PASS **191.7 s** / 27 战 / 0 白屏 |
| `seg21_m27d_warden`（`m27a_road → m27d_warden`） | PASS **26.1 s** / 15 战 / 0 白屏 |
| `seg22_m27_strength`（`m27d_warden → m27_strength`） | PASS **1.5 s** / 0 战 / 0 白屏 |

**父代理的完整电池（22 阶段，M1063 的树上复核跑）**：**全部阶段 PASS、32 分 4 秒、exit 0**
（`/tmp/m1063/battery2/`、`/tmp/m1063/battery2-run.log`）——app 49 s、data 19 s、content 83 s（**40/40**，
电池那一行的说明文字随手改成 40/40）、oracle 911 s（79 场景严格）、playthrough 290 s（**27/27**）、
`bgm_audit` 0 s、move_anim 46 s、其余全 PASS、`blocking` REPORT。
（第一趟电池（`/tmp/m1063/battery/`）红在 `boot`/`title`/`menu` 三档：那三个阶段启动时
`target/release/firered-app` **正在被并发重编译而短暂不存在**（施工代理的收尾构建与电池撞车，
证据：`boot.log` 的 `FileNotFoundError`，且其后的 `field_move` 阶段用同一二进制 PASS）——重跑即全绿。）

**父代理的抓档对拍（独立复核）**：抓前 63 档与抓后**逐字节相同 63/63、0 处差异、新增 5 档**，
只有 manifest 元数据动（battles、档数、`engine_commit`）。

## 6. 抓档与对拍

* 抓前快照：`/tmp/m1063/ckpt-before/`（M1062 抓的 **63 档 + manifest**，命令
  `cp -a scripts/playthrough-checkpoints /tmp/m1063/ckpt-before`）。
* 抓档命令：`python3 scripts/playthrough_frlg.py --checkpoints scripts/playthrough-checkpoints
  --output /tmp/m1063/capture`（线性权威门，一个进程一套骰子）。
* **结果：27/27、598 战 / 23 白屏、2784.2 s（46 分 24 秒）、exit 0**；manifest
  `status: pass`、`checkpoint_count 68`、`engine_commit 5064bdf5`、`wall_seconds 2784.2`。
  m27 一段自己 230.1 s：`m27a_road` 200.2 / `m27b_safari` 12.2 / `m27c_teeth` 13.7 /
  `m27d_warden` 2.4 / `m27_strength` 1.6。
* **逐字段对拍（`json.loads(a) == json.loads(b)`）**：

| | 数量 | 结果 |
|---|---|---|
| 抓前后都在的档 | **63** | **63/63 逐字节相同**（连 `play_frames` 都没动） |
| 新增档 | **5** | `m27a_road` / `m27b_safari` / `m27c_teeth` / `m27d_warden` / `m27_strength` |
| 消失档 | 0 | — |
| manifest | 1 | 元数据动了：`battles 558 → 598`、`checkpoint_count 63 → 68`、`captured_at`、`command`/`capture_output`/`wall_seconds`；`engine_commit` 两趟都是 `5064bdf5` |

  `m27_strength` 档自己的关键字段：`map FuchsiaCity_WardensHouse (11,6)`、
  `boulder_moves = [{"map":"FuchsiaCity_WardensHouse","x":11,"y":6,"nx":10,"ny":6}]`、
  `bag` 尾部 `HM04×1 / RARE_CANDY×1`、主力 moves `['SCRATCH','CUT','STRENGTH','METAL_CLAW']`。
* 为什么 63 档一个字节都没动：本片只**新增**代码（m27 的腿、四个子边界、三条单测）与
  文档，既有 helper 与引擎行为一行没改（`git diff` 里 `playthrough_frlg.py` 的删除行只有
  docstring 的 6 行重排，`crates/` 的改动全在 `#[cfg(test)]` 里）。

## 7. 遗留 / 可疑（如实记）

1. **海之洞穴那两套"电流已停"的写法不一致**（§2.4）：老标记 story flag 立着、ROM 旗标
   `FLAG_STOPPED_SEAFOAM_B3F_CURRENT`/`B4F` 没人立，于是"静水布局"生效、
   `Route20_OnTransition` 的重置也生效 —— 洞里的 B1F/B2F/B3F/B4F 石头**每次过海都被藏**。
   要动就动 `refresh_seafoam_currents`（同时立 ROM 旗标），但那会改 M1055 走通的静水走法。
2. **园长的交换走的是手写路径**（`got_hm04`，不是 `FLAG_GOT_HM04`）：分派
   (`game.rs:79528`) 先落手写；语料脚本是 runnable 的但被遮住。效果等价（金牙出包、HM04
   入包、能推石），但若以后有别的脚本/场景读 `FLAG_GOT_HM04`，这里要一起改。
3. **端口的推石落点判据少了 `IsNonAnimDoor` 那半**（§2.1）：可达存档上无影响。
4. **m27 那一趟的 `m27a_road` 204 s 是单段最长**（并行门里正好在 240 s 预算内）；
   如果以后这一段的骰子变糟，可以再切 `m27a_road` 内部的子边界（比如华蓝）。
5. **本片没有为练级打任何场次**：m27 的战斗都是路上的训练家与野生怪（单腿那趟 43 场），
   抓档那趟 `defeated_trainers` 135 → 137、主力 CHARIZARD 57 → 57（等级来自战斗经验；
   早先那次单腿是 57 → 58，两趟的骰子不同）。
6. `m27c_teeth` 那一档的 `safari` 字段是 `[0, 0]`（出园时清掉），想复现"在园里"的相位
   要用 `m27b_safari` 那一档。
