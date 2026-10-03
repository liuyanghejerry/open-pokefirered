# M1064 —— 连续游玩延伸到 m28：22/23 号道路 → 冠军之路 → 印第安高原

日期：2026-10-02。仓库 HEAD `ec22529a`（M1063 之后，本片的改动在工作树里，
**未提交**）。作业单 `.kimi-code/m1064-workorder.md`：从 `m27_strength`（HM04/STRENGTH
到手）把连续游玩推到**印第安高原**——22 号道路的晚场对手、23 号道路的八道徽章关卡、
冠军之路的推石与训练家、直到联盟大门前的宝可梦中心（四天王的门留给 m29）。

**状态：绿（单腿）。** `--from m27_strength --until m28_indigo` **PASS**
104.1 s / 13 战 / 0 白屏 / exit 0，`reached: ["m28"]`。抓档对拍、并行门与四道门控的数字
见 §6。本片动三个文件：`scripts/playthrough_frlg.py`（m28 一条腿 + 四个子边界 + 推石
helper + 遇敌/锁招两处修法）、`scripts/playthrough-plan.json`（m28 自己的四行切点，
既有 23 行没动）、`crates/firered-app/src/game.rs`（**行为改动 1 处**：多推石头的持久化，
见 §4.1；另加 4 条单测）、文档；`scripts/playthrough-checkpoints/` 只在抓档里被重写
（抓前快照 `/tmp/m1064/ckpt-before/`）。

## 1. 路线（m28 的四段）

出发点：m27 把玩家留在 `FuchsiaCity_WardensHouse (11,6)`（HM04 到手、STRENGTH 教会、
`FLAG_SYS_USE_STRENGTH` 立过、园长的石头推了一格）。

| 子边界 | 走法（全部实测） |
|---|---|
| `m28a_road` | 园长家出门 → 紫堇中心治疗 → Route 19 沙滩/海面南下（m24 的 `the_sea_road` 复用：19 号水路 → 20 号水路西行 → 海之洞穴 1F/B1F/B2F/B3F 四层 + 平静水道）→ 红莲岛 → 红莲中心 + 商店：卖 TM26/TM38/RARE_CANDY 三件（7874）→ 买 4 HYPER POTION + 4 MAX REPEL + 1 REVIVE → Route 21 南北两段冲浪北上 → 真新镇 → 1 号道路 → 常磐市（中心治疗 + 商店 9 POTION/1 ANTIDOTE） |
| `m28a_route23` | 22 号道路东半西行到栅栏行 (33,5)：`VAR_MAP_SCENE_ROUTE22 == 3` 时**晚场对手**的两组 coord 行压在这三格上（早场是开局那三行），必打——赢了他 `VAR → 4`，回常磐中心/商店补药再回来 → 池塘北岸 (22,7) 冲浪过池塘到西岸 (21,11) → 西门房 (8,6) 进门 → (7,2) 的 Boulder Badge 检查 → Route 23 → 七位警官（y=149/140/123/112/94/61/35，各查一枚徽章；湖在 y≈78..117，SOUL 关在湖上 (13,112)，两道湖关要冲浪）→ 走到 Victory Road 洞口 (5,29) |
| `m28b_victory` | 冠军之路：1F 推石开 (12,14)/(12,15) → 2F (6,17) 石头上 (2,19) 按钮开 (13,10)/(13,11) → 3F (32,5) 石头走 33 推上 (7,7) 按钮开 (12,12)/(12,13) → 3F 南区 (33,18) 石头推进 (34,18) 洞、玩家跟着掉到 2F (34,19) → 落点旁那颗被"掉洞揭示"的 (33,19) 石头向西 19 推上 (14,19) 按钮开 (33,16)/(33,17) → 2F (35,17) 按右进 3F 东口袋 → (38,10) 按左落回 2F 东室 (38,10) → (47,12) 按右出到 Route 23 (18,28) |
| `m28_indigo`（里程碑） | Route 23 北段：(18,28) → x=21 走廊 → 石头迷宫 → (11,1) → (11,0) → IndigoPlateau_Exterior (11,19) → (11,7) 按上 → 联盟宝可梦中心 1F (11,16)；护士在 (13,10)，站 **(13,12) 朝上** 对话治疗 |

## 2. 量到了什么

### 2.1 推石（原作 vs 端口，逐条）

**原作**（`src/field_player_avatar.c`）：

* `TryPushBoulder`（:621-647）的门是 **`FLAG_SYS_USE_STRENGTH`**；眼前那格必须坐着
  `OBJ_EVENT_GFX_PUSHABLE_BOULDER`；**落点**判据 =
  `行为 == MB_FALL_WARP || (GetCollisionAtCoords(石头, 落点, 方向) == COLLISION_NONE
  且 !MetatileBehavior_IsNonAnimDoor(行为))`。
* 一次推 = 一小段场景（`Task_BumpBoulder`/`DoBoulderDust`，:1400-1456）：石头自己
  24 帧慢走一格（`MOVE_SPEED_SLOWER`）、玩家 16 帧原地踏步、离开格冒
  `FLDEFF_DUST`、`SE_M_STRENGTH`；`DoBoulderFinish`（:1445-1456）等两边动作结束后落账：
  `HandleBoulderFallThroughHole`（`field_control_avatar.c:1066-1074`）+ 
  `HandleBoulderActivateVictoryRoadSwitch`（:1076-1094）。
* **落点是实心的门**：按钮的 coord_event 脚本里 `var_value = 99`，而 var 只会是
  0/100——**玩家踩按钮不会触发**，只有石头落上去时由
  `HandleBoulderActivateVictoryRoadSwitch` 直接跑那格脚本（`setmetatile` + `setvar 100`）。
* **掉洞**：`MB_FALL_WARP` 上的石头 remove 自己 + **清 reveal 旗标**
  （旗标藏在对象模板的 `trainerType` 字段里，`GetBoulderRevealFlagByLocalIdAndMap`，
  `event_object_movement.c:2546-2552`）。

**端口**（`crates/firered-app/src/game.rs`）：

* `try_push_boulder`（:28572-28647）与 `finish_boulder_push`（:28851-28924）按上面的
  规则实现，`VR_SWITCHES`（:29388-29405）是四张（地图, 按钮格, var, 岩墙图块）表：
  1F (20,16)、2F (2,19)、2F (14,19)、3F (7,7)——与地图数据里的四个 coord_event 一一对应。
* **差异（记录，未改）**：端口的落点判据少了 `!IsNonAnimDoor` 那半。
  本段没有需要它把关的形状（没有石头贴着非动画门），先记账。
* **差异（记录，未改）**：2F (34,19) 那条 warp 事件在原作数据里写的是 3F
  `dest_warp_id 8`，而 3F 只有 5 条 warp——原作数据自己的死 warp；端口
  `resolve_warp_dest` 返回 None 不触发，于是那格是**普通可走地面**。本段正是要这样：
  掉洞落点 (34,19) 是 19 推向西的唯一"东侧站位"（实测：走上去不掉、不传送）。
* **差异（改了一处，见 §4.1）**：多推石头的持久化。

**实测（腿上逐格）**：

* 推完之后**玩家停在原地**（石头旧格是下一格才走过去的）：3F (32,18) 推右之后玩家仍在
  (32,18)，再按一次右才走到 (33,18)（所以"跟石头下洞"要按两次；lane 的下一站要重新走）。
* 推石场景的**落账**（`DoBoulderFinish`）在石头那一格走完 24 帧后：驱动每次推完给
  40×4 帧再走（`_push_boulder_once`），否则按钮/掉洞的账还没落。
* 推之前必须**先把方向按成"面朝石头"**：一格按键若花在转身 beat 上，`TryPushBoulder`
  根本不会被叫到（M1064 的第二次推就这样停过）。
* 立旗标两条路：队伍页 FIELD MOVES（`EventScript_FldEffStrength`）**在冠军之路的楼层上
  不立 `FLAG_SYS_USE_STRENGTH`**（那一段 `dofieldeffect`/`waitstate` 交不回场地）；
  **对着石头按 A 答 YES**（`EventScript_StrengthBoulder`）一次场景就立起来，腿走这条。
  旗标换图即清（`ClearTempFieldEventData`，`src/event_data.c:55`），每层楼各自立。

### 2.2 冠军之路的三层逐格账

* **1F**：按钮石 (7,18) → (20,16)，19 推 = 下 1（到 (7,19)）→ 右 5（到 (12,19)）→
  上 2（到 (12,17)）→ 右 7（到 (19,17)）→ 上 2（到 (19,15)）→ 右 1（(20,15)）→
  下 1（(20,16)）；开 (12,14)/(12,15)。
  **(12,20) 只能靠楼梯往返**：它的唯一非 warp 邻居是石头所在的 (12,19)，而 (12,20)
  本身贴着 (11,20) 洞口 warp——先按下去 Route 23、再按上来，落回 (11,20) 后按一下右
  （`victory_road_reenter`）。1F 的第二颗石头 (4,12) 堵死的 x=4 走廊推不开（只能沿
  x=4 南北推，北边是墙）。
* **2F**：开关1 (2,19) 用 (6,17)：左 2 → 下 2 → 左 2（lane 行见代码 `VR_PUSH_LANE`）；
  开 (13,10)/(13,11)。**开关2 (14,19)** 的石头是掉洞揭示的 (33,19)：从 (34,19) 向西
  19 推；开 (33,16)/(33,17)。elev 拓扑：东口袋的入口是 (32,17) elev 4 → (33,17)（岩墙）
  → (34,17) → (35,17)；`(34,15) elev 3 ↔ (34,16) elev 4` 被拒，`(32,16) elev 0 →
  (33,16) elev 4` 只在岩墙开后才通。大厅回东侧的走法：row19 东行到 (23,19) → (23,18) →
  row17 东行到 (35,17)（全程 `elev_aware=True`，否则被 elev 崖挡住）。
* **3F**：岭上开关 (7,7) 用 (32,5)：上 2 → 左 22 → 下 1 → 左 4 → 下 3 → 右 1（33 推；
  原作的 lane 数字与 Bulbapedia 的 walkthrough 一致），开 (12,12)/(12,13)。
  **为什么必须开它**：3F 的岭区与南区（有洞那半）本来只靠 (19,15) 那颗石头所在的一格
  走廊相连——往南推会停在 (19,16)（仍堵着走廊，再往南是墙），往北推要先站到 (19,16)，
  而 (19,16) 在南区里，进南区又只有 (12,12)/(12,13) 这条路。
  南区：站 (32,18) 把 (33,18) 推进 (34,18) 洞 → 掉到 2F、揭 (33,19)；玩家再按一次右
  走下洞，落到 2F (34,19)（实测 23 帧左右）。
* **东段**：2F (35,17) 按右 → 3F 东口袋 (39,18) → 走到 (38,10) 按左 → 2F (38,9)
  （warp 格），door 走出一格落到 **(38,10)** → 走到 (47,12) 按右 → Route 23 (18,28)，
  走出一格到 (18,29)。
* **旗标复位**：Route 23 的 `OnTransition`（`assets/scripts/map_scripts.json:15252-...`）
  每次进 23 号道路都 `clearflag FLAG_HIDE_VICTORY_ROAD_3F_BOULDER` +
  `setflag FLAG_HIDE_VICTORY_ROAD_2F_BOULDER` 并把四个 VR var 归零——**洞的落账在离开
  洞穴后会被翻回去**，所以里程碑的判据只能看**持久链**（`boulder_moves`）：
  2F 链里有 `(33,19) → …` 那一行（揭示过的石头才可能站在 (33,19) 上被推），3F 链里有
  `… → (7,7)`。掉洞那一推**不进链**（`finish_boulder_push` 的 fall 分支会把刚写的那行
  收回去）。

### 2.3 22/23 号道路

* **22 号道路晚场对手**：`VAR_MAP_SCENE_ROUTE22 == 3` 时 x=33 的 y=4..6 三格上武装的
  是晚场那一组 coord 行（早场是同一排的另三行、var 读 1）；队伍是 SQUIRTLE 线
  （PIDGEOT 47 / RHYHORN 45 / GROWLITHE 45 / EXEGGCUTE 45 / ALAKAZAM 47 /
  BLASTOISE 53），奖金 ~2582。八枚徽章在手也绕不过去：西半的道馆门房只能靠游过池塘
  （HM03）才到得了，池塘北岸就在这三行西边。
  **修法**：`best_move(..., skip=...)` + `road_battle(..., avoid_disable=True)`——被
  DISABLE 锁住的招换掉、打别的（之前的死循环就是这个：反复按被锁的招）。
* **Route 23 八道关**：判据是 ROM 徽章旗标 `FLAG_BADGE01..08_GET` 加一个进度 var
  `VAR_MAP_SCENE_ROUTE23`：门房那关（Route22_NorthEntrance (7,2)）在 var 读 0 时武装，
  路上七关在 var 读 1..7 时各自武装，认出就 `copyvar` 把 var 抬上去；不够则印拒绝词
  （`Text_OnlyPassWithBadgeDontHaveYet`）并把玩家沿 `Route23_Movement_WalkDown` 推回
  南边一格。**八道关全过、台词都收齐**（腿上回读每一关的文本并断言 var == 8）。
* **`page_scene` 补 A**：脚本持住场地但**没有对话框**时（`waitbuttonpress` 那一拍）要补按
  A，否则"关框那一按"已经被花掉、脚本卡住——徽章关卡的门就是死在这（M1064 修）。
* 遇敌/补给：Route 23 陆地遇敌 rate 21、L32..44，不用 Repel 会把队伍打空；红莲的柜台
  是联盟前最后一个卖 HYPER POTION 的（4 瓶）+ MAX REPEL 4；对手战后回常磐补药。

## 3. 引擎改动（两处行为，都是裁决后落地）

1. **多推石头的持久化按原作收窄**（§7 详述）：新 `drop_boulder_pushes_for`
   （`game.rs:28941-28958`），在 `enter_map`（:30427 一带）与 `load_save`（:15709 一带）
   清掉该图的 `boulder_moves`；链尾逻辑因此只在**同一次拜访**里生效。
   （M810 起端口是"每次推都跨载图记着"，M1064 的 1F 死锁正是它多出来的那一相。）
2. **箭号 warp 按原作只认自己的方向**（§7.4）：到达路径加 `arrow_ok`
   （`game.rs:31555-31583` 一带）——`MB_*_ARROW_WARP` 只在该步的方向与箭头一致时开，
   横穿是普通地面；站立路径的 `arrow_warp_direction == dir` 分支本来就在
   （`try_interactive_warp`，`:31912-31921`）。
3. 另加一处**小修**（不是行为改动）：Tanoby Key 解谜时补 `setflag
   FLAG_SYS_UNLOCKED_TANOBY_RUINS`（`game.rs:79040` 一带），好让那张地图自己的
   `OnTransition` 每次进图重摆石头（原作 `scripts.inc:9/128`）——原来的"把解谜落点
   记进 `boulder_moves`"随第 1 条一起退役。

单测：`cargo test -p firered-app --lib` **1567 passed / 0 failed / 11 ignored**
（M1063 为 1562；本片净 +5：新增 4 条 m28 的 + 本轮新增/改写见 §7.5，删掉 1 条钉住旧持久
的旧测）；`-p firered-data --lib` **322 passed**。

## 4. 驱动侧改动（`scripts/playthrough_frlg.py`）

* 新常量：VR 1F/2F/3F/洞/东段/按钮的格坐标、`VR_3F_PUSH_RUNS`（33 推的 run 表）、
  `VR_2F_BARRIER2`、`VR_2F_DOOR`、`ROUTE23_EAST_DOOR`/`LANDING`。
* 新 helper：`_push_boulder_once`（一次推：walk 到站位 → 立旗标 → 面朝 → 按 → 等落账）、
  `boulder_push_lane`（固定 lane；站位上没有石头的那一行跳过 → 断点续推）、
  `_boulder_push_runs`（长 lane 按 run 表推、路径先铺好、推过的跳过）、`_row19_boulder`、
  `victory_road` 的 3F 段循环（2F/3F 之间上下楼梯、按 var 决定下一步）。
* **1F 的口袋**：`victory_road_reenter`（出洞再进的往返）删掉——口袋改成从 (10,20)
  横穿 (11,20) 的箭号垫子走进去（那时它只是普通地面，且不换图就不重置石头）。
* **东门/洞门**：`victory_road` 里显式"先走上垫子、再按垫子自己的方向"；
  `face_and_press`（`:13305`）与 `take_door`（`:3512` 一带）加了四方向兜底，
  海之洞穴等既有腿的垫子因此照原作走。
* 遇敌/锁招：`best_move(skip=)`、`road_battle(avoid_disable=)`（opt-in）、`page_scene`
  的补 A、`arm_strength`（问石头）、`walk(..., elev_aware=True)`、`flee=True`、
  walk 重试预算 40 → 120。
* `playthrough-plan.json`：m28 四行切点（`m27_strength → m28a_road → m28a_route23 →
  m28b_victory → m28_indigo`），既有行没动。

## 5. 端口与原作的差异账

| # | 位置 | 原作 | 端口 | 状态 |
|---|------|------|------|------|
| 1 | `TryPushBoulder` 落点判据 | `MB_FALL_WARP` 或（无碰撞 **且** 非 `IsNonAnimDoor`） | 少了 `IsNonAnimDoor` 那半 | 记着，本段无影响 |
| 2 | 2F (34,19) 的 warp 事件 | dest 3F `dest_warp_id 8`（3F 只有 5 条 warp） | `resolve_warp_dest` 返回 None、不触发 | 正是本段要的：那格当普通地面用 |
| 3 | 推过的石头跨载图 | 每次载图 `LoadObjEventTemplatesFromHeader` 重抄模板 → 只活一次拜访 | 原来全持久（M810 起） | **本片按原作收窄**（§7.3） |
| 4 | 队伍页 FIELD MOVES 的 STRENGTH | 原作用完即生效 | 冠军之路楼层上不立 `FLAG_SYS_USE_STRENGTH` | 腿改走"问石头"，行为等价 |
| 5 | 箭号 warp 的方向 | `TryArrowWarp` 只认自己的方向 | 原来到达即开、不分方向 | **本片修**（§7.4） |
| 6 | Tanoby 的"解谜环" | `setflag FLAG_SYS_UNLOCKED_TANOBY_RUINS` + 进图重摆 | 原来记进 `boulder_moves` | **本片改**（§3.3） |

## 6. 门控与抓档

* `app_tests`：**1567 passed / 0 failed**（§3）。
* `data_tests`：**322 passed**。
* `content`：`content_regression.py` **40/40 pass**（64.3 s，exit 0）。
* `oracle`：`visual_oracle.py` **79 场景、strict_ok=True、逐张 pass**（唯一非零仍是
  `battle_transition_trainer` 的 2 px；20 张逐帧窗 1496 帧；校准 OK；941.6 s）。
* 单腿（收窄后重跑）：`--from m27_strength --until m28_indigo` **PASS 93.5 s / 13 战 /
  0 白屏**（`reached: ["m28"]`）。
* 线性抓档与并行门：见 §8 的回填（抓前快照 `/tmp/m1064/ckpt-before/`，68 档 + manifest）。

## 7. 死锁与裁决：`boulder_moves` 按原作收窄（本片落地）

### 7.1 症状与最小复现

冠军之路 1F 的按钮按下之后，只要**离开洞穴**（走过 (11,20) 的洞门回 Route 23，或被打进
白屏），Route 23 的 `OnTransition` 把 `VAR_MAP_SCENE_VICTORY_ROAD_1F` 归零（原作
`data/maps/Route23/scripts.inc:6-11`），再回 1F 时 `OnLoad` 按 var != 100 重建岩墙
（原作 `VictoryRoad_1F_OnLoad`），而**被推石头还停在按钮 (20,16) 上**——按钮只在"石头
**落到**它上面"那一拍开墙（`finish_boulder_push` 的 `p.switch` 分支），**(20,16) 又是个
nook**（南 (20,17)、东 (21,16) 都是墙，石头推不出来、也推不进第二块）⇒ 1F 北上的两条路
都没了（岩墙那条关着；x=4/5 那条被 (4,12) 的石头堵死）。里程碑断言死在
`grid[14][12] == '#'` 上，腿卡在 (11,19)。
纯按键复现：`/tmp/m1064/vr_deadlock_repro.py`（`m27_strength` 档 → warp 进 1F (11,19) →
跑 1F lane 压上按钮 → 走 (11,20) 洞门出去、原样回来 → `wall (12,14): '#'`、
`NORTH ROUTE UNREACHABLE`）。

### 7.2 裁决与依据（原作每次载图重抄模板）

**原作**：`LoadMapFromWarp`/`LoadMapFromCameraTransition` 每次都跑
`LoadObjEventTemplatesFromHeader()`（`src/overworld.c:405-436`，调用点 :760/:793/:820）
——对象的模板位置**每次载图从地图数据重抄**，只有 `setobjectxyperm`/`copyobjectxytoperm`
（`src/scrcmd.c:1090/1094` → `TryOverrideObjectEventTemplateCoords`,
`src/event_object_movement.c:2651`）写回过的位置才活到那一次载图为止；而
`setobjectxyperm` 的典型用法是地图脚本**每次进图重放一遍**（本片就用到一处：Tanoby Key 的
`OnTransition → call_if_set FLAG_SYS_UNLOCKED_TANOBY_RUINS, MoveBouldersToSolvedPos`，
`data/maps/SevenIsland_SevaultCanyon_TanobyKey/scripts.inc:6-9`）。
玩家侧的说法也对得上："exit and re-enter the cave to reset the puzzle"（Bulbapedia 1F）。
端口原来把**每一次推**都记进 `boulder_moves` 并跨载图使用（M810 起），于是多出"按钮上
停着石头、墙却被 var 重建"这一相——父代理裁决：**照原作收窄**。

### 7.3 改法（`crates/firered-app/src/game.rs`）

* 新 `drop_boulder_pushes_for(map_name)`（`game.rs:28941-28958`）：把该图的
  `boulder_moves` 行清掉，`spawn_npcs` 的链尾逻辑随之回到模板位。
* 调用点两处：`enter_map`（`game.rs:30427` 一带，紧挨着 `object_template_writes.clear()`）
  与 `load_save`（`game.rs:15709` 一带，载入存档 = 一次进图）。
* **同一次拜访里**的推仍按链记账（1F 的 19 推、2F 的 19 推、3F 的 33 推都在同一次拜访里
  完成，不再需要任何跨图返回）✓。

### 7.4 顺手必须修的一处：箭号 warp 是**有方向的**（否则 1F lane 没法走）

1F lane 的 ↑2 需要站在 (12,20) 的**口袋**里，而口袋的另一个门就是洞门 (11,20)。原作那个
tile 是 **`MB_SOUTH_ARROW_WARP`**（metatile 647，`assets/maps/VictoryRoad_1F/` 的
32 位属性表：behavior = attr & 0x1FF = 0x65），而原作 `TryArrowWarp`
（`src/field_control_avatar.c:826-853` → `IsArrowWarpMetatileBehavior` :944-960）只在
**玩家站在垫子上、按下的方向与箭头一致**时开 warp：**横穿**是普通地面。
端口原来在"到达"那一拍就开（方向无关），于是口袋只能靠出洞再进（而那现在会重置石头）。
改法：到达路径上加方向门（`game.rs:31555-31583` 一带，`arrow_ok`），站立路径本来就有
（`try_interactive_warp` 的 `arrow_warp_direction == dir` 分支，`game.rs:31912-31921`）。
**影响到的既有行为**（逐条核过，全部按原作口径测试已改，见 §7.5）：海之洞穴 1F/2F 的洞门、
百货大楼电梯门与楼顶垫子、S.S. Anne 栈桥、一号/二号岛港口、Route 8 西门房、胜利之路 2F
东门——它们都是 `MB_*_ARROW_WARP`，驱动改成"先走上垫子、再按垫子自己的方向"
（`face_and_press` 与 `take_door` 加了四方向兜底，`scripts/playthrough_frlg.py:13305`、
`:3512` 一带）；1F 的洞门 / 胜利之路东门由 `victory_road` 显式按方向按（`:13485`、`:13606`）。

### 7.5 单测（`cargo test -p firered-app --lib` **1567 passed / 0 failed**）

* 新 `a_pushed_boulder_lives_only_for_its_visit`：同一次拜访里石头停在链尾；**下一次载图**
  （`enter_map`）与**读档**（`load_save`）都让它回模板位、该图的链清空。
* 新 `a_solved_victory_road_1f_still_has_a_way_north_after_a_revisit`（就是 7.1 的死锁
  复现的单测版）：出洞再回来，石头回模板位、岩墙按 var 重建、**再推一次就通**。
* 按原作口径改写（都不放宽、只改口径）：`victory_road_floor_switch_opens_barrier`
  （按钮的墙由 var 撑、石头随拜访走）、`victory_roads_second_switch_opens_the_west_wall`
  （同一次拜访的布景用 `place_boulders_by_chain`）、`mtember_boulder_pushes_one_tile`
  （载入后回模板位）、`tanoby_key_seven_switches`（解谜后由地图自己的 OnTransition
  重摆石头——端口补了 `setflag FLAG_SYS_UNLOCKED_TANOBY_RUINS`，`game.rs:79040` 一带）、
  以及上表那批 warp 测试（按垫子方向驱动）。
* 删掉的旧测：`a_multi_push_boulder_holds_the_chains_end_across_a_reload`（它钉的正是
  被裁决掉的跨载图持久 ✗）。

### 7.6 m28 的判据随之调整（不是放宽）

每个地板都被**再进过一次**（2F 为掉洞、3F 为东口袋、2F 再为东室），所以里程碑结尾时
三层的链都空 —— 这是原作模型本身的结果。洞穴的判据因此全在腿里
（`victory_road`：每按下一个开关就断言石头压在开关格上、对应的岩墙开，
`VR_1F_BUTTON`/`VR_SWITCH`/`VR_2F_SWITCH2`/`VR_3F_SWITCH` 四处；m28_indigo 只留
"训练家数增加"这条存档级证据）。单腿改法后实测 **PASS 93.5 s / 13 战 / 0 白屏**。



**症状**：冠军之路 1F 的按钮按下之后，只要**离开洞穴**（走过 (11,20) 的洞门回 Route 23，
或被打进白屏），Route 23 的 `OnTransition` 把 `VAR_MAP_SCENE_VICTORY_ROAD_1F` 归零
（`assets/scripts/...Route23_OnTransition`，原作 `data/maps/Route23/scripts.inc:6-11` 同一份），
再回 1F 时 `OnLoad` 按 var != 100 重建岩墙（原作 `VictoryRoad_1F_OnLoad`），
而端口的**被推石头自己还停在 (20,16) 的按钮上**（`boulder_moves` 持久化）——
按钮只在"石头**落到**它上面"那一拍开墙（`finish_boulder_push` 的 `p.switch` 分支），
**（20,16）是个 nook**（南 (20,17)、东 (21,16) 都是墙），石头推进去就再也推不出来、
也推不进第二块（被第一块占着）⇒ 1F 北上的两条路都没了
（按钮那条 12,14/12,15 关着；x=4/5 那条被 (4,12) 的石头堵死）。
里程碑断言死在 `grid[14][12] == '#'` 上，腿卡在 (11,19)。

**最小复现**（纯按键、不需要白屏，`/tmp/m1064/vr_deadlock_repro.py`：从
`scripts/playthrough-checkpoints/m27_strength.json` 起，`warp` 进 `VictoryRoad_1F (11,19)`，
跑 1F 的 lane 把按钮压上，再走 (11,20) 的洞门出去、原样回来）：

```
in 1F: ('VictoryRoad_1F', 11, 19)
lane A done: boulders [(4, 12), (12, 19), (16, 3)]
boulders [(4, 12), (16, 3), (20, 16)] var-check tile (12,14): g      # 按钮压上、墙开
at the mouth row: ('VictoryRoad_1F', 11, 19)
after stepping south onto (11,20): ('Route23', 5, 28) overworld       # 洞门 warp（踩到就触发）
back in 1F: ('VictoryRoad_1F', 11, 19)
boulders now [(4, 12), (16, 3), (20, 16)] wall (12,14): '#'          # 墙回来了，石头还在按钮上
NORTH ROUTE UNREACHABLE: nav_to(4,2) failed after 600 replans at ('VictoryRoad_1F', 4, 13)
var 1F: 0
```

**两边的规则（证据）**：

* 端口：`game.rs: spawn_npcs`（:30198-30222）按 `boulder_moves` 沿链还原被推石头的位置
  （**跨载图持久**）；`finish_boulder_push`（:28851-28924）只在"落点行为 == 
  `MB_STRENGTH_BUTTON`"时开墙置 var；地图脚本（`VictoryRoad_1F_OnLoad`）在 var != 100 时
  重建岩墙。
* 原作：`LoadMapFromWarp`/`LoadMapFromCameraTransition` 每次 warp 都
  `LoadObjEventTemplatesFromHeader()`（`src/overworld.c:760/793/820`）——**对象的模板位置
  每次载图从地图数据重抄**，只有被 `copyobjectxytoperm`/`setobjectxyperm`
  （`src/scrcmd.c:1090/1094` → `TryOverrideObjectEventTemplateCoords`,
  `src/event_object_movement.c:2651`；训练家那边 `src/trainer_see.c:351`）写回过的位置才活下来；
  `VictoryRoad_1F_EventScript_FloorSwitch` 里恰好有
  `copyobjectxytoperm LOCALID_VICTORY_ROAD_1F_BOULDER`（原作 `scripts.inc:24`）——**按钮那块**
  的位置是"copy 过"的，其余推过的石头在载图时回模板位。

**结论/待裁决**：端口的"所有推过的石头都持久"比原作宽——原作里只有落到按钮上的那块
（以及 Seafoam 那类被脚本 copy 过的）会跨载图留位置，**其余推过的石头在出图/回图时回原位**。
若照原作收窄（`OnLoad` 重建岩墙时把该图的 `boulder_moves` 行清掉、石头回模板位），
本死锁自然消失（出发前那 19 推要重来，但路还在）；若保留现在的持久化，
就得让"载图时墙已关、而按钮上还压着石头"这一相也能开墙（例如 `OnLoad` 里按石头位置补判一次）。
两条都要动 `crates/`，按边界留给父代理裁决；驱动侧**没有**纯按键的解法
（nook 里的石头推不动、按钮只能被"落上去"触发）。

**对本片门控的影响**：单腿在**没有洞穴白屏**时是绿的（跑了两次、都是 0 白屏、104/105 s）；
线性抓档这次撞上一次洞穴白屏就死在这里。风险不在驱动而在上面这条语义。

## 8. 本片收尾

* **单腿（收窄后重跑）**：`--from m27_strength --until m28_indigo` **PASS 93.5 s / 13 战 / 0 白屏**。
* **并行门（28/28）**：用**与 `playthrough-plan.json` 同一批切点**跑过——
  `/tmp/m1064/audit-plan.json`（把计划里三条需要新档的 m28 子边界行换成一行
  `m27_strength → m28_indigo`，其余 22 行原样）：**status pass、28/28、646 战 / 21 白屏、
  最慢段 260.8 s、整趟 414.2 s**（`/tmp/m1064/parallel-audit5.log`）。正式计划的三条
  m28 行要等抓档写出 `m28a_road`/`m28a_route23`/`m28b_victory` 才能跑。
* **线性抓档**：本片试了 6 次，4 次被**别的代理的场清**杀掉（他们的
  `pkill -f "target/release/firered-app"` 是全局模式，连我这边的二进制一起杀；日志里能看到
  他们自己的 `pkill` 命令行），另 1 次死在 m24 的白屏续跑上（已修，见下），最新一次仍在跑。
  抓前快照 `/tmp/m1064/ckpt-before/`（68 档 + manifest）仍在；killed 的那些次只重写了
  `m01..m0x` 的档，逐字段与抓前相同（只动 `play_frames`），manifest 要到抓档结束才写。
* **m24 的白屏续跑（本轮修的驱动缺口）**：这支腿在 Cinnabar 治疗过，之后在**大宅里白屏**就会
  醒在 Cinnabar，而 `the_kit`/`the_sea`/`the_cave`（Fuchsia 的差事）从 Cinnabar 走不了 ⇒
  `Replan: m24 cannot leave Fuchsia's gym from ('CinnabarIsland_PokemonCenter_1F', 7, 4)`。
  改法：三段各自的入口加地图守卫（`AT_OR_PAST_CINNABAR`/`PAST_THE_KIT`，
  `playthrough_frlg.py:10942` 一带），已经在那边就打印一行跳过。
* **对拍（抓档后补）**：与 `/tmp/m1064/ckpt-before/` 的 68 档逐字段比，只允许
  `battles`/`whiteouts`/`play_frames` 这类账目字段与新增档；跑 `python3 /tmp/m1064/ckpt_diff.py`。
* **工作树改动**：`scripts/playthrough_frlg.py`、`scripts/playthrough-plan.json`、
  `scripts/content_regression.py`（cycling-road 用例按垫子方向驱动）、
  `crates/firered-app/src/game.rs`（两处行为 + 一处 Tanoby 小修 + 单测）、
  `docs/regression-m1064/notes.md`、`docs/PROGRESS.md`、`docs/TEST_REGRESSION.md`。

## 9. 接手关（第二轮，2026-10-03）：线性抓档过 m28

上一轮的收尾停在"单腿绿、抓档红"：抓档每次跑到 m28 都在冠军之路被打灭（
`/tmp/m1064/capture-final2.log` 尾巴：`[road] attempt 10/12 … 11/12 whiteout`）。本节是
第二轮把抓档跑绿的账。

### 9.1 死因量清：冠军之路的**野生消耗**，不是训练家连战

探针 `/tmp/m1064/probe_cave2.py`（把 `road_battle`/`road_flee`/`walk` 包一层，逐场打
调用栈、模式、队伍血、袋子、钱、`defeated_trainers` 增量），从 `m28a_route23` 档跑
`--until m28b_victory`：

* 进洞时的家底（`scripts/playthrough-checkpoints/m28a_route23.json`）：`CHARIZARD` L60 /
  170 HP，招式 SCRATCH/CUT/STRENGTH/METAL_CLAW（**全是物理**），袋子只有 `POTION x9` +
  `ANTIDOTE x1`，钱 1808——**没有 REPEL、没有 REVIVE、没有 X 道具**。
* 这一次（`/tmp/m1064/probe1.log`、`probe2.log`）洞里共 **24 场战斗，其中训练家 0 场**：
  每场的 `mode=encounter`、`defeated_delta=[]`（`defeated_trainers` 一个没涨），
  调用栈全是 `<boulder_push_lane|_push_boulder_once|walk>` 或 `<_boulder_push_runs|…>`——
  即**推石 lane 的站位 walk 里撞上的野生怪**。
* 每场野生扣 8–35 HP（洞里遇敌表 L28..40），24 场 ≈ 350 HP；家底只有 170 HP + 9×20 HP
  （POTION 回 20）≈ 350 HP ⇒ 全灭，t≈80 s，白屏落 `ViridianCity_PokemonCenter_1F`。
* 训练家为什么没进账：`walk` 的 `avoid=True` 用 `sight_tiles` 把视线锥挡住了路，洞里
  11 位训练家（1F 2、2F 5、3F 5，L40..48、iv 100）全被绕开——**上一轮"死在训练家连战里"
  的印象与实测不符**，洞里的账是野生的。
* 为什么是"打"不是"逃"：`_push_boulder_once` 的站位 walk 没带 `flee=True`（`walk` 只在
  `flee=True` 时才 `road_flee`），于是每只野生都按 `road_battle(item=POTION)` 打完；
  而 3F 的 33 推 lane 每推一次都要重走一段，命中率高。空袋子时那 9 瓶 POTION 就是全部
  续航。
* 另一处同源缺口：`road_flee` 里**训练家的接手是 `road_battle(g)`**——连调用方的 `item`
  都不带（M1057 写的分支），洞里真被视线锥咬住时等于空手打。

### 9.2 改法（只改 `scripts/playthrough_frlg.py`，断言只按段的作用域收口（见 9.5），没有放宽）

1. `road_flee(g, max_iters=4000, item=None, trainer_opts=None)`（:4362）：训练家接手改走
   `road_battle(g, item=item, **trainer_opts)`；`trainer_opts=None` 时**仍是旧的
   `road_battle(g)`**，既有各腿逐字节同行为。
2. `walk(..., flee=False, flee_trainer=None)`（:4421）：`flee` 分支把 `item`/`flee_trainer`
   交给 `road_flee`（:4474 一带）。
3. `_push_boulder_once` / `boulder_push_lane` / `_boulder_push_runs` 各加
   `flee=False, flee_trainer=None`（:13779 / :13814 / :13841），只往站位 walk 传。
4. 新常量 `VR_FLEE_TRAINER = {"revive": True, "follow_lead": True, "avoid_disable": True}`
   （:13205 一带）＝ boss 房那套（M1061/M1062 的 opt-in 口径，**不全局开**）；
   `victory_road` 里洞内的 14 处 walk/lane（1F 推石 lane / 1F (10,20) 口袋 / 1F laneB /
   2F lane / 3F runs / 3F 洞 / 2F 两次上梯 / 2F 东梯 / 3F 东梯 / 2F 出口）全部
   `flee=True, flee_trainer=VR_FLEE_TRAINER`——野生逃、训练家带瓶子打。

### 9.3 数字（改前 → 改后）

| 跑法 | 结果 |
|---|---|
| `--from m28a_route23 --until m28b_victory`（改前，probe2） | 24 场全打（0 训练家）、80.6 s、**白屏**（队伍全灭） |
| 同上（改后，probe3） | **56 次逃跑、0 场对战、0 白屏、97.9 s**，出洞时队伍 **170/170 满血、`POTION x9` 一瓶没动** |
| 单腿 `--from m27_strength --until m28_indigo`（改后，leg1） | **PASS 196.0 s / 15 战 / 11 白屏**——11 次白屏**全在 22 号道路晚场对手那一场**（第 12 次过），**洞穴零白屏** |
| 同上（最终代码、9.6 的断言收口之后再跑一遍，leg-final） | **PASS 238.3 s / 15 战 / 11 白屏**（同样的账：对手那关 11 次、洞零白屏） |

晚场对手（`ROUTE22` 栅栏行 `TRAINER_RIVAL_ROUTE22_LATE_SQUIRTLE`，PIDGEOT 47 / RHYHORN 45 /
GROWLITHE 45 / EXEGGCUTE 45 / ALAKAZAM 47 / BLASTOISE 53，六只）是一道骰子关：
`/tmp/m1064/probe4.log` 里 L59→61 连败 7 次，第 8 次（主力升到 L62、袋子已空）才胜——
胜的那次双方都倒了两只、奖金 1908。它是本片唯一还要靠 ladder 的地方；洞穴不再是。

### 9.4 抓档（本轮）与对拍

* 抓前快照 `/tmp/m1064/ckpt-before3`（71 档：上一轮失败抓档留在工作树里的那份，含
  `m28a_road`/`m28a_route23` 两个未跟踪档；`ckpt-before2` 是更早的、与 git HEAD 逐字段
  相同的 69 档快照）。
* 抓档命令：`python3 scripts/playthrough_frlg.py --checkpoints
  scripts/playthrough-checkpoints --output /tmp/m1064/capture-final3`
  （日志 `/tmp/m1064/capture-final3.log`）。
* **结果：`status: pass`、28/28 里程碑、640 战 / 24 白屏、2806.2 s（46 分 46 秒）**，
  末尾 `{"status": "pass", "reached": [... "m27", "m28"], "milestones_total": 28}`；
  manifest `status: pass`、**72 条检查点记录**（70 → 72：`m28b_victory`、`m28_indigo`
  两个新档），`scripts/playthrough-checkpoints/` 73 个文件（含 manifest）。
* **对拍**（`python3 /tmp/m1064/ckpt_diff2.py <before> <after>`）：
  * `ckpt-before3 → 抓档后`：**70 档逐字节相同**，只有 `manifest.json` 变（status
    `fail`→`pass`、battles 739→640、whiteouts 33→24、captured_at、command、
    checkpoint_count 70→72），另 **NEW** `m28b_victory.json`、`m28_indigo.json`。
    ——即**本轮驱动改动没有造成任何状态漂移**（快照是同一引擎下上一轮失败抓档留下的
    70 档，重跑逐字节复现）。
  * `ckpt-before2（= git HEAD 的 68 档 + manifest）→ 抓档后`：1 档相同、24 档只动
    `play_frames`、**44 档有状态字段变化（全部落在 m18..m27）**、NEW 4 档、GONE 0 档。
    这 44 档的漂移**不是本轮引入的**：`ckpt-before2 → ckpt-before3` 的逐字段比就是同一批
    44 档（上一轮 M1064 自己那次抓档留下的状态），来源是 M1064 的引擎改动（箭号 warp 按
    方向、推石只活一次拜访）改了 m18（火箭队基地的箭头地板）之后各腿的步数/随机流，
    典型如 `m18_silph_scope`：money 18488 → 21080、`defeated_trainers` 72 → 73、
    队伍血/等级微移；`m19a_out` 的 map/x/y 也随白屏后的落点变。
  * 结论：m28 两档为新增、m01..m17 逐字节相同、m18..m27 的漂移可归因到上一轮的引擎改动，
    manifest 是账目；没有讲不清的漂移。

### 9.5 门控（本轮，抓档之后逐条跑）

| 门 | 结果 |
|---|---|
| 线性抓档 | **PASS 28/28、640 战 / 24 白屏、2806.2 s（46 分 46 秒）**（`/tmp/m1064/capture-final3.log`）|
| 并行门 | **PASS 28/28**、648 战 / 25 白屏、最慢段 **285.4 s**、整趟 **356.4 s**（`/tmp/m1064/parallel-final2.log`；26 段：`seg23_m28a_road` 33.9 s / `seg24_m28a_route23` 87.0 s / `seg25_m28b_victory` 108.4 s / `seg26_m28_indigo` 2.0 s）|
| `app_tests` | `cargo test -p firered-app --lib` **1567 passed / 0 failed / 11 ignored** |
| `data_tests` | `cargo test -p firered-data --lib` **322 passed / 0 failed** |
| 内容回归 | `scripts/content_regression.py` **40/40 pass、66.2 s、exit 0**（`/tmp/m1064/content-final/report.json`）|
| oracle | `scripts/visual_oracle.py` **79 场景、strict_ok=True、逐张 pass、0 张 fail、893.8 s**（唯一非零仍是 `battle_transition_trainer` 的 **2 px**，`/tmp/m1064/oracle-final2/report.json`）|

**并行门第一趟是 27/28**，红的是 `seg26_m28_indigo`（`--from m28b_victory --until m28_indigo`，
1.9 s，exit 1）：`m28_indigo: AssertionError: the road's own trainers were really fought
(143 -> 143)`——这条"训练家数要涨"的断言是第一轮为**整条腿**（从 m27 起跑、含 22 号道路
晚场对手）写的；计划表在 `m28b_victory`（洞口）切一刀之后，"洞里 → 高原"那段只剩
`indigo_road`（Route 23 北段，本来就没有训练家），计数不可能动。
**改法（不放宽）**：断言按段的作用域判——`resume` 在 `m28b_victory` 或更后的运行（这一段
的路已经在它启动的档里）用"晚场对手确实在 `defeated_trainers` 里"这条**存档级证据**顶替
计数增量（原断言本来就同时在查它），并**新增一条 `st["trainers"] >= trainers0`**（这一段
不许把训练家打没）；`resume is None`（整条腿，含线性抓档）**仍走原来的严格增量**
（`playthrough_frlg.py:14073` 一带）。改后 `seg26` 单跑 **PASS 2.0 s**，并行门重跑 **28/28**。

### 9.5.1 父代理的完整电池（22 阶段，本片树上复核跑）

**全部阶段 PASS、34 分 29 秒、exit 0**（`/tmp/m1064/battery/`、`/tmp/m1064/battery-run.log`）——
app 99 s（**1567 passed / 0 failed / 11 ignored**）、data 20 s（322）、web_check 24 s、
content 108 s（**40/40**）、oracle 901 s（79 场景严格）、playthrough 310 s（**28/28**、26 段、
648 战 / 25 白屏、墙钟 248.8 s）、boot 26 s、title 76 s、menu 50 s、field_move 与其余全 PASS、
move_anim 四层 18 s、`bgm_audit` 0 s、`blocking` REPORT。

**父代理的备注**：本片的 /tmp 运行证据曾随系统清空 `/private/tmp` 一起丢失（笔记里的
路径引用随之悬空，但数字与结论都在本文里）；这轮电池是在**当前工作树**上重跑出来的、
路径可复现的新证据。另：本片§8 记的"别的代理的全局 `pkill -f target/release/firered-app`
会杀掉场"是真实的协作坑——本轮的电池与抓档都改成了**先 `pgrep` 确认再跑**。

### 9.6 遗留与可疑处

* **晚场对手仍是骰子关**：本片没动它（`route22_rival` 的 `lead_only/revive/follow_lead/
  avoid_disable/style="physical"` 是第一轮调的）。实测两趟分别在第 12 次与第 8 次才过，
  每次失败约 7–8 s、白屏扣一半钱。能做但没做的：在 19/20/21 号水路（m28a_road 本来就要
  过）**故意打水上的野生**练 2–3 级再进 22 号道路，账会多 2–4 分钟。当前 12 次的 ladder
  够用（本轮抓档与并行门都过了），故留给后续。
* **`road_flee` 的 `trainer_opts` 只给冠军之路开了**：其它用 `flee=True` 的腿
  （m24/m25 的大宅）仍是旧的**空手**打训练家（M1057 的实测口径），没动它们的骰子。
* **对拍的口径**：检查点集在"同引擎、同输入"下是**逐字节可复现**的（本轮 70 档如此），
  所以对拍的漂移只可能来自引擎/驱动的改动本身——`ckpt-before2`（= git HEAD 的 68 档）
  那 44 档差异全部落在上一轮的 M1064 改动上（§9.4）。
* 本轮的证据目录：`/tmp/m1064/{capture-final3.log,leg1.log,probe1..4.log,parallel-final2.log,
  content-final/,oracle-final.log,diff-before3-final.txt,diff-head-final.txt,ckpt-before3/}`。

