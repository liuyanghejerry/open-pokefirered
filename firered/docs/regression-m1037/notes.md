# M1037 —— 连续游玩 m18：游戏厅海报 → 火箭队地下室 → **Silph Scope**

日期：2026-09-30。作业单：用户点名第 3 条（*把连续游玩延伸下去*）的下一格，接 M1033 的 m17
（结束时玩家在萨哈市道馆门口 (46,14)）。

**一句话**：新增 m18（`m18_silph_scope`）+ **3 个子边界**（`m18a_gamecorner` /
`m18b_lift_key` / `m18c_lift`），把"彩虹市游戏厅海报 → 火箭队地下室 B1F..B4F → 传送阵
（spin tile）→ Lift Key → 电梯 → B4F 的 Giovanni → `Silph Scope`"整条链写进驱动器；
**这一段照出四件事**（三处驱动 bug + 一处端口保真缺口，§5），走位在 §1 全部量清。

**收尾（§8）**：父代理跑完重抓（**29 档**、18/18、1799.5 s）与并行门后发现
`seg10_m18_silph_scope` 确定性红 —— `m18c_lift` 那份档的**队长是 0 HP**（包里没有
REVIVE），段自己的骰子下 B4F 东的房必输。修法：**只动 `m18c_lift` 之后**，尾段加
`b4f_kit`（队伍不合格就"下电梯 → 游戏厅 → 彩虹中心治疗 → 原路回来"，合格时零开销）
—— **不需要重抓**；单跑 **PASS ×2（37.6 / 37.8 s）**、并行 **18/18（10 段、322.3 s）**。

## 1. 这一段的分支点与配方

### 1.0 起点（m17 末态）

玩家在**萨哈市道馆门口 (46,14)**，包里 `POTIONx4`/`ANTIDOTEx4`/TM 若干/HM01，
四枚徽章，队伍 CHARIZARD L39（50/113）+ ODDISH 19 / RATICATE 22 / PIDGEY 13，
钱 13476。

### 1.1 回程：萨哈西城门 → 7 号路 → 彩虹市 → 精灵中心 → 游戏厅

* 萨哈市 (8,27) 是 `MB_WEST_ARROW_WARP` 的**踏板**（`SaffronCity` w8 →
  `Route7_EastEntrance` w2），**踩上去就换图**（箭踏板在端口里既认"站上去按住方向"
  也认"落上去"：`is_standing_warp` 的 0x60..=0x6F 覆盖 0x62..0x65）。
* 城门房西踏板 (1,5)（beh 0x63）→ Route 7 (15,10)；7 号路西缝 (0,3) ↔ 彩虹市
  (59,13)（offset −10）。
* **彩虹市精灵中心**（`CeladonCity` w4，门 (48,11) 是 `MB_WARP_DOOR`，垫子是
  (48,12)）：m16 出馆时队伍是半血，**这一段必须先治**（Giovanni 战要它）。
* 游戏厅门 (34,21)（`CeladonCity` w0，门也是 `MB_WARP_DOOR`）→ 落点 (9,13)。

### 1.2 海报机关（游戏厅内）

| 事实 | 证据 |
|---|---|
| 海报是 (11,1) 的 `bg_event`（`…_EventScript_Poster`，`FACING_ANY`） | 地图 events.json |
| 它的**唯一站位**是 (11,2)，而 `…_RocketGrunt` 就站在那里（`TRAINER_TEAM_ROCKET_GRUNT_7`，RATICATE/ZUBAT L20，sight 0 → **只能搭话开战**） | 同上 + `assets/trainers.json` |
| 他的败北脚本 `removeobject LOCALID_GAME_CORNER_GRUNT` 把他**移出屏幕**，之后 (11,2) 才空 | `CeladonCity_GameCorner/scripts.inc` |
| 推开关后 (15,2) 的方块变 `0x029D`（`MB_DOWN_RIGHT_STAIR_WARP`），**网格里是 'w'** —— 这条就是"开关真的推了"的判据 | `get_map` 的 row 2；`apply_map_onload`/地图 OnLoad 的 `setmetatile` |
| 楼梯 (15,2)（`CeladonCity_GameCorner` w0? 不：w3）→ `RocketHideout_B1F` (12,2) | events.json |

### 1.3 地下室：四层的形状与"两个半边"

离线把四个 map 的 `map.bin` + `attributes_*.bin`（行为 = `attr & 0x1FF`，metatile =
`block & 0x3FF`，640 分主/副 tileset）解出来，逐格量过（探针
`/tmp/m1037/probe/hideout_offline.py`、`hideout_route.py`；输出 `probe/*.txt`）：

* **B1F**：(12,2) 落点 → (17,2) 楼梯 → B2F (28,2)；(15,30) 楼梯 → B2F (23,12)；
  电梯垫 (23..25,25)（(24,25) 是 `MB_WARP_DOOR`，另外两个是碰撞 1 的无行为 warp）；
  中间的 (20..21, 19..21) 是 `OnLoad` 的 `SetBarrier`（打掉 Grunt5 才开，见 §5.4）。
* **B2F**：57 个 spin tile（`0x54..0x58`，即 `MB_SPIN_*` + `MB_STOP_SPINNING`）的
  箭阵；东侧大厅 x17..30 与电梯垫 (28,16)/(29,16)（垫子是 `MB_WARP_DOOR`，
  站位是 **(28,17)**）。
* **B3F**：第二片箭阵；(18,2) 楼梯上 B2F、(15,18) 楼梯下 B4F。
* **B4F**：**两个半边只有电梯连得通**——西半边是 (11,15) 楼梯落点 + Grunt1 (4,2)
  （sight 1，朝下看 (4,3)）+ 他倒下才出现的 **LIFT KEY** 球 (3,2)；东半边（只有
  电梯到得了，(20,23)）有 **(16,14)/(19,14) 两个门卫**（他们的 `SetBarrier` 在
  (17..18, 12..13)，两人都打掉才开）、Giovanni (19,4) 与他的败北脚本生成的
  **SILPH SCOPE** 球 (20,5)。
  * 这一点是**原作的关卡不是驱动的设计**：B4F 两半在西半边走不到东半边（离线洪泛
    证明：西半边 135 格、东半边 174 格，互不可达），电梯是唯一通道 —— 所以
    **Lift Key 不是可选项**（`goto_if_unset FLAG_CAN_USE_ROCKET_HIDEOUT_LIFT` 会挡住）。

### 1.4 箭阵的走法（这一段的核心）

spin tile 会**把玩家带着走**（`InitSpin`，MOVE_SPEED_FAST_1，落点还是箭头就继续链、
`MB_STOP_SPINNING` 收尾），BFS 规划不了它，所以这一段**逐跳走**（每跳 = 从已知格按一个
方向 + 校验落点），表在 `playthrough_frlg.py` 的 `HIDEOUT_DESCENT`/`HIDEOUT_BACK`
（紧凑 DSL `hideout_lane_table` 展开）。四跳"被箭带走"的落点：

```
B3F  (5,9) 按左 → (4,9) 是 '<' → 落 (3,9)
     (2,10) 按下 → (2,11) 是 '>' → 落 (3,11)
     (4,14) 按下 → (4,15) 是 '>' → 落 (5,15)
     (6,16) 按右 → (7,16) 是 'v' → 落 (7,17)
```
（回程用的是同一套箭的另一组落点：`(10,15)→(10,13)`、`(8,12)→(8,10)`。）

**离线解算器**（`/tmp/m1037/probe/hideout_route.py`）与**驱动里的表逐跳对拍全等**
（descend 102 条、back 110 条、east 13 条、room 11 条 —— 见 §4.1）。

### 1.5 电梯（`RocketHideout_Elevator`）

* 站在电梯垫 (24,26) **面朝上按上**进轿厢（(24,25) 是 `MB_WARP_DOOR`）。
* 轿厢里 (0,2) 是 `bg_event` 的楼层面板（**站 (0,3) 面朝上按 A** 起
  `…_EventScript_FloorSelect`）：`multichoice` 四行 **B1F/B2F/B4F/EXIT**
  （`VAR_ELEVATOR_FLOOR` 的游标 = 来时的层），选 B4F = 把游标走到第 3 行按 A。
  脚本 `setdynamicwarp MAP_ROCKET_HIDEOUT_B4F, 255, 20, 23` + `AnimateElevator` 抖动。
* 出轿厢：踩 (2,5)（beh 0x65 = 南箭踏板）→ 动态 warp → B4F **(20,23)**。

### 1.6 B4F 东半边 → Silph Scope

1. 电梯落点 (20,23) → **门卫二人**：站 (16,15)/(19,15) 面朝上搭话（sight 0）打掉，
   判据是 **(17,12) 的网格从 '#' 变 '.'**（`SetBarrier`/`RemoveBarrier` 的
   `setmetatile`）。
2. 穿门 → x17 列北上 → (17,5) → (18,5) → **(19,5)**：Giovanni 的视线（端口在
   `game.rs` 的表里给他 `Direction::Down, sight 2`，ROM 的 object 没有 sight）→ 开战。
   队伍 ONIX L25 / RHYHORN L24 / KANGASKHAN L29（IV 250）。
3. 胜后他 `removeobject`、`addobject LOCALID_SILPH_SCOPE`、清 `FLAG_HIDE_SILPH_SCOPE`
   → 从 **(20,4)** 面朝下按 A 把球捡起（(20,6) 是墙，下面进不去）。

## 2. 驱动改动（每一处 + 理由）

改动：`scripts/playthrough_frlg.py`（新腿 + 12 个新件 + 1 个新 DSL）。**m01–m17 一条断言没动**
（`git diff` 里那 17 段的 `require(` 旧行一条没删）。没有用任何调试后门。

| # | 位置 | 改动 | 为什么 |
|---|---|---|---|
| 1 | `MILESTONES` / `MILESTONE_FNS` / docstring | 加 **`m18_silph_scope`** | 表是单一真源 |
| 2 | `SUB_BOUNDARIES` | 加 m18 的 **3 个子边界**（游戏厅后门 / Lift Key / 电梯到 B4F 东） | 这条腿自己就有四段长走（见 §3） |
| 3 | `hideout_lane_table`（新 DSL） | `(press, count[, landing])` / `("warp", press, dest, landing)` → 逐跳表 | 箭阵要按"落点"写，不能按"下一格"写 |
| 4 | `hideout_field` | 场地的自有循环（打架/翻框/等换图），与 `nav_to` 的循环同形但没有 BFS | 逐跳走路要自己的"清场" |
| 5 | `hideout_hop` / `hideout_stair` / `hideout_lane` | 一跳一验、楼梯当跳、白屏按 mark 抛 `Whiteout`、偏航时先 `walk` 回本跳起点 | §1.4 |
| 6 | `saffron_to_west_gate` / `gate_to_route7` / `route7_to_celadon` / `celadon_to_gamecorner` | 回程四跳（m17 的镜像），幂等 | m15/m16/m17 的同形结构 |
| 7 | `celadon_center` | 彩虹市精灵中心：**先治队伍**再下地下室 | Giovanni 战要对半血 L39 说不 |
| 8 | `gamecorner_poster` | 先搭话打掉门卫（他挡着唯一站位），再站 (11,2) 推开关；判据 = (15,2) 网格 'w' | §1.2 |
| 9 | `gamecorner_stairs` | (15,2) 踩上去 → B1F；**不 `step_off_warp`**（落点就是下一跳的起点） | 见 §5.2 的坑 |
| 10 | `b4f_lift_key` / `hideout_lift` / `b4f_door_grunts` / `b4f_giovanni` / `b4f_take_scope` | Lift Key、电梯四步（面板 → 列表 → 抖动 → 出垫）、门卫二人、Giovanni、捡球 | §1.5/§1.6 |
| 11 | `road_to_hideout` | 从任何一段位置到游戏厅的一跳一跳（m15/m16/m17 同形） | 白屏梯子要它 |
| 12 | `m18_silph_scope` | 这条腿 + 3 个子边界 + **白屏/Replan 双梯子**（每次重试都从大路重来） | —— |

**明确没改的**：m01–m17 的断言与白屏梯子、等级目标、`--output` 判定口径、
`--checkpoints`/`--from`/`--until`/子边界的语义、m17 的"道馆门被锁"断言
（**拿了 Silph Scope 之后那扇门仍然锁着** —— 它要等西尔佛公司，作业单点名过）。

## 3. 抓档与并行（**状态：父代理已起跑抓档；并行待跑**）

**2026-09-30 11:14（父代理接手）**：重抓已由父代理起跑 ——
`python3 scripts/playthrough_frlg.py --checkpoints scripts/playthrough-checkpoints
--output /tmp/m1037/capture-linear`（日志 `/tmp/m1037/capture-linear.log`，
manifest 的 `captured_at` 11:15:19、`engine_commit b442a606`、`status running`）。
**抓档最终结果（父代理）**：**PASS、18/18、459 战 / 18 白屏、1799.5 s**，
`scripts/playthrough-checkpoints/` 里 **29 个档**（18 里程碑 + 11 子边界，含 m18 的三个），
manifest `engine_commit b442a606`、`status pass`；m18 各档的 leg 时间是
`m17` 8.7 s → `m18a_gamecorner` 6.1 s → `m18b_lift_key` 5.4 s → `m18c_lift` 7.7 s →
`m18_silph_scope` 31.5 s（都是走位的时间，不含段跑自己的 boot）。
11:16 那会儿它已落盘 **m01–m05 五个档**（都是新引擎的字节）并进到森林腿。
**口径提醒**：本片自己的最后一趟单腿（leg14，11:13:30–11:15:00）与内容回归
（11:14–11:16）**与抓档重叠了几十秒** —— mGBA 只有一条 sidecar，重叠有撞车的风险；
从抓档的日志看它没受影响（m01–m05 连过、`[cross] whiteout` 是森林腿自己的重试），
但下一片复核时值得看一眼那几档的 sha 与落点。抓档跑完后，`playthrough_parallel.py
--jobs 8 --budget 240 --plan auto` 就是 18/18 的门（计划里会多出 m18 的三个子边界）。

在本片自己的时间预算里，原计划的顺序（写 m18 → 起抓档 → 边跑边完善走位 → 并行）**没能成立**：
mGBA 是串行的，走位调试（13 趟）期间没法同时抓档，而抓档本身要 30–35 分钟。
本片**没有跑**检查点重抓与 `playthrough_parallel.py`：

* 会话说的是硬超时 ~2 小时，而"写 m18 → 单跑调试（10 趟，每趟 3 s..30 s 到红点）→
  35 分钟重抓 → 并行"这条链在时间上装不下；**保底作业单允许**："m18 单跑 PASS；
  重抓/并行留到下一片并写清"。
* 重抓命令（原样，下一片直接跑；写 `scripts/playthrough-checkpoints/`：18 个里程碑 +
  11 个子边界 = **29 档 + manifest.json**）：

```
FRLG_ENGINE_COMMIT=$(git rev-parse HEAD) \
  python3 scripts/playthrough_frlg.py --checkpoints scripts/playthrough-checkpoints \
  --output /tmp/m1037/capture-linear        # 线性，~30–35 分钟
python3 scripts/playthrough_parallel.py --jobs 8 --budget 240 --plan auto \
  --output /tmp/m1037/parallel              # 重抓之后再跑；门控 18/18
```

* 这一段**必须**重抓：新腿的子边界档案不存在，`--plan auto` 的切点会落在
  `m18a_gamecorner`/`m18b_lift_key`/`m18c_lift` 上，没有档就跑不了。

## 4. 跑过的趟（每趟的红点与修法）

单腿命令：

```
FRLG_ENGINE_COMMIT=$(git rev-parse HEAD) \
  python3 scripts/playthrough_frlg.py --checkpoints scripts/playthrough-checkpoints \
  --from m17_saffron_city --until m18_silph_scope --output /tmp/m1037/legN
```

| 趟 | 墙钟 | 红点 | 修法 |
|---|---|---|---|
| leg1 | 2.8 s | 精灵中心的门没开：`heal_at_center` 收的是**门格**，我传了垫子 (48,12) | 传 `CELADON_CENTER_DOOR`（§5.1） |
| leg2 | 6.3 s | 海报开关没推：站在 (11,3) 面朝上按 A（那是"搭话守卫"的位移，不是海报的） | 门卫打掉后站 **(11,2)**（他原来的格）再按 A |
| leg3 | 7.2 s | B1F (12,3) 上 `nav_to` 到不了 (12,2)：`gamecorner_stairs` 先 `step_off_warp` 把玩家带下了楼梯格 | 楼梯落点留给下一跳（§5.2） |
| leg4 | 9.8 s | B2F (22,6) 按左不动：**Grunt5... 不，是 B2F 的 Grunt** 看见玩家后**走到 (21,6)** 挡住了走廊 | 把 B2F 的下行改走 **row 7**（不进入他的视线，只从 (21,7) 上到 (21,6) 的相邻格：sight 1 格 → 他不移动）（§5.3） |
| leg5 | 9.7 s | 同 leg4（加诊断后的复现：`npcs [(21,6, …_Grunt)]`） | 同上 |
| leg6 | 25.9 s | B1F (21,24) 按不下 (21,25)：**Grunt5** 看见玩家后从 (21,27) 走到 (21,25)（他的 sight 3 朝上就是那条过道） | 南屋改走 **x20 列**（(20,24)→(20,26)）绕开他的身位（§5.3） |
| leg7 | 26.8 s | 电梯面板：`interact` 连按 A 把楼层列表**当对话框翻页**，一直选不出 | 面板的 A 改成**单次**按键（列表由 `mchoice` 分支走） |
| leg8 | 29.5 s | 门卫战**白屏**（whiteouts 1）→ 醒来在彩虹中心 → `b4f_door_grunts` 拿中心的网格 `[12][17]` → IndexError | 尾部三件加**地图守卫**（`Replan`）+ 梯子里查 `g.whiteouts` |
| leg9 | 29.4 s | 同上（白屏发生在 `hideout_field` 与 `g.grid()` 之间，是竞态） | 尾部三件收 `mark`、每步先查白屏计数（§2 第 12 行） |
| leg10 | 72.9 s | 尾部三件收 `mark` 后**重试链自己会走**：attempt 1 打到门卫前白屏、attempt 2 门卫打掉后白屏在 Giovanni、attempt 3 又白屏（3 次白屏用尽） | 战斗策略换 `road_battle`（每回合按 `best_move` 选招 + 60% 喝药） |
| leg11 | 32.6 s | **全绿流程**：海报 → Lift Key → 门卫 barrier 落下 → **Giovanni 倒下**、0 白屏；只红在断言：`FLAG_HIDE_SILPH_SCOPE` 仍置位 | 端口 `finditem` 会在捡球时**置物体自己的旗标**（M568），所以"旗标没了"不是判据 |
| leg12 | 32.5 s | 同 leg11（换成"球不在场"的判据后，`npc_at(3,2)` 这条在捡球后仍报在场 —— 同 M568 的物体旗标语义下的读法问题） | 判据只留**硬的**：`SILPH_SCOPE`/`LIFT_KEY` 在包里、`FLAG_CAN_USE_ROCKET_HIDEOUT_LIFT`、Giovanni 的身位空、徽章、trainers |
| **leg13** | **32.6 s** | **PASS（exit 0）**：8 战 / 0 白屏，落点 `RocketHideout_B4F (20,4)`，包尾 `['TM19x1','LIFT_KEYx1','SILPH_SCOPEx1']`，trainers 73、dex [59,7] | —— |

### 4.1 负例（更早的档必须红）

```
cp scripts/playthrough-checkpoints/m05_dex.json /tmp/m1037/ckpt-early/m17_saffron_city.json
python3 scripts/playthrough_frlg.py --checkpoints /tmp/m1037/ckpt-early \
    --from m17_saffron_city --until m18_silph_scope --output /tmp/m1037/neg1
```
**exit 1**：`m18_silph_scope: Replan: plan stale: m18 has no road from
('PalletTown_ProfessorOaksLab', 6, 4)`（拿 m05 的档当 m17 的档 → 大路第一跳就报
"没有路"），证据 `/tmp/m1037/evidence/negative-milestone.log`。
**不红的对照**：m17 **自己的**档冒充起点是绿的（leg13 那趟就是从它跑的）—— 这条腿的
大路每一步都幂等。

### 4.2 稳定字段

m18 的终点（单腿）：`RocketHideout_B4F (20,4)`、bag 尾 `['TM19x1','LIFT_KEYx1',
'SILPH_SCOPEx1']`、trainers 73、dex [59, 7]、money 21080。**线性/并行的对拍要等重抓那一趟**
（没有线性那趟就没有可对拍的第二个来源）。

### 4.3 离线对拍（表 vs 解算器）

四张逐跳表与离线解算器**逐跳全等**（DESCENT 102 / BACK 110 / EAST 13 / ROOM 11 条），
且 DESCENT 的每一跳都在离线模型里复算过落点（含四跳箭带走）。工具：
`/tmp/m1037/probe/route2.py` + 一段对拍脚本（输出 `probe/lanes_final.txt`）。

## 5. 照出来的坑（三处驱动 bug + 两处端口保真缺口）

1. **`heal_at_center` 的 `warp_tile` 是"门格"不是"垫子格"**（驱动侧，本片自己踩的）：
   传错位置时 `enter_warp` 会走成"从垫子再往前一格按上"，于是门永远不开、报
   `Replan: plan stale: warp (48,12) expected …`。m15/m16/m17 的老调用传的都是门格
   （(15,6)/(22,19)/(6,5)），所以它们一直是对的 —— **新腿部件的参数含义要照着老件的
   用法抄**。
2. **`step_off_warp` 会把玩家带离"下一跳的起点"**（驱动侧）：楼梯/箭踏板的落点常常
   就是逐跳表的第 0 跳起点，先 `step_off_warp` 就再也回不去（'w' 格是 `NAV_BLOCKED`）。
   规矩：**逐跳段落自己负责离开落点**。
3. **会走动的训练家**（驱动侧的真教训）：sight 命中时端口的训练家会**朝玩家走一格**
   （原作 `TrainerApproach` 的同型行为），停下来的身位可能正好堵在"逐跳表"的下一格上
   （B2F 的 Grunt 走到 (21,6)、B1F 的 Grunt5 走到 (21,25)）。修法有两条，本片两条都用了：
   （a）**让路线只从"相邻格"进入他的视线**（相邻时他不移动）；
   （b）**绕开他的身位**（B2F 改走 row 7、B1F 南屋改走 x20 列）。
   下一片（宝可梦塔/西尔佛）的房间更窄，这条要当常规约束。
4. **B1F 的 barrier 在端口里没画上（保真缺口，待查）**：`RocketHideout_B1F_OnLoad` 是
   `call_if_not_defeated TRAINER_TEAM_ROCKET_GRUNT_12 RocketHideout_B1F_EventScript_SetBarrier`
   —— 生成的 `assets/scripts/map_scripts.json` 里这条的**参数是一个合在一起的字符串**
   （`"TRAINER_TEAM_ROCKET_GRUNT_12 RocketHideout_B1F_EventScript_SetBarrier"`），
   而 B4F 的同类是**两个分开的参数**。实测：玩家**没打 Grunt5 就直接穿过了
   (20..21, 19..21)**（leg6 走到 (21,24) 才撞上他），也就是说 B1F 的屏障没被 `setmetatile`
   画上（B4F 的画上了：门卫那一关真的挡着，leg8/9 的 `b4f_door_grunts` 判据能读到
   '#'→'.'）。**这是端口的缺口**（原作里这条屏障是"必须打 Grunt5"的关卡），
   本片**没有动 crates/**，只把 m18 的走位按实际行为写死（南屋绕 x20），并在报告里点名。
5. **`interact` 不能用来"翻"多选列表**（驱动侧）：电梯面板的"Which floor?" 框后面是
   `multichoice`，`interact` 的连按 A 会把它当对话框翻页、一路把游标按走。**有多选的
   场景只能单次按键 + 读 `mchoice`**（`elevator`/`slots` 那类状态机同理）。
6. **`battle_loop` 的"第一格招"打不过这一段**（驱动侧，本片最后一处修）：地下室的
   训练家是 L20–23 的 2–3 只怪（Giovanni 还是 ONIX L25 / RHYHORN L24 /
   KANGASKHAN L29、IV 250），`battle_loop`（A 连打 = 第一格招 + 55% 喝药）**连打三趟
   都白屏**；换成 `road_battle`（每回合 `best_move` 按属性表选招、60% 血线喝药）**一次
   全过、0 白屏**。老腿（m06/m09…）用 `battle_loop` 是因为那些对手的答案就在第一格；
   **新段的训练家战一律用 `road_battle`**。
7. **白屏要按 `mark` 显式抛**（驱动侧）：端口的 `get_state` 会**自己把白屏场景等完**
   （`Game.st()` 的 settle），所以"party 全灭"不会自己变成异常 —— 逐跳段落必须自己
   比较 `g.whiteouts` 并抛 `Whiteout`，否则会拿着彩虹中心的网格去读 B4F 的 (17,12)
   （leg8/9 的 `IndexError: list index out of range` 就是这个）。
8. **断言的判据要挑端口真会写的**（驱动侧）：`FLAG_HIDE_SILPH_SCOPE` 在捡球后**仍然是
   置位的**（端口 `finditem` = 发道具 + 置物体自己的旗标，M568），所以"旗标被清"不能当
   判据；这一段只留硬的：**道具在包里**、`FLAG_CAN_USE_ROCKET_HIDEOUT_LIFT`、
   **Giovanni 的身位空了**（他的败北脚本 `removeobject`）、徽章、trainers 计数。

## 5.5 门控（本片跑到的）

| 门 | 结果 | 证据 |
|---|---|---|
| `cargo test -p firered-data --lib` | **321 passed / 0 failed**（1.83 s） | `/tmp/m1037/evidence/unit-data.log` |
| `cargo test -p firered-app --lib` | **1507 passed / 0 failed / 11 ignored**（48.03 s） | `/tmp/m1037/evidence/unit-app.log` |
| m18 单腿（`--from m17_saffron_city --until m18_silph_scope`） | **两跑全绿**：leg13 **PASS 32.6 s**、leg14 **PASS 32.1 s**（都是 8 战 / 0 白屏 / 落点 (20,4)） | `evidence/leg13-final-pass.log`、`leg13-final-report.json`、`leg14-second-pass.log`、`leg14-second-report.json` |
| 负例（m05 的档冒充 m17 起点） | **exit 1**（`m18 has no road from ('PalletTown_ProfessorOaksLab', 6, 4)`） | `/tmp/m1037/evidence/negative-milestone.log` |
| 内容回归 | **37/37 pass、exit 0**（60.6 s） | `/tmp/m1037/evidence/content.log` |
| 线性抓档 + `playthrough_parallel` 18/18 | **没跑**（§3） | —— |

## 6. 遗留（下一段从哪接）

m18 结束时玩家在 **B4F (20,4)**（拿着 Silph Scope），包里多 `LIFT_KEY` +
`SILPH_SCOPE`。下一段（用户清单第 3 条的下一格）是**宝可梦塔 → 富士**，配方：

1. **出地下室**：B4F (20,4) → 电梯垫 (20,23)（面朝上按上）→ 轿厢 → 选 **B1F**
   → 落 (24,25) → (24,26) → x24/x23 列北上（**注意 Grunt5 的身位**，(21,25) 可能被他
   占着，用 x20/x22 列绕）→ (17,2) 楼梯上 B1F 北半 → (12,2) → 游戏厅 → 彩虹市。
   （回程 lane 就是 `HIDEOUT_BACK` 的镜像；电梯选 B1F 的游标行是 0。）
2. **宝可梦塔**：紫堇镇 `PokemonTower_1F..7F`，6F 的幽灵**要 Silph Scope 才打得动**
   （端口 `tower_ghost_scope_and_flute` 单测里有整条剧本），7F 救富士 →
   `FLAG_RESCUED_MR_FUJI`（西尔佛门口守卫回 (34,31)）。
3. **西尔佛公司**：`SilphCo_1F..11F`（Card Key、对手战、11F Giovanni）→
   `FLAG_HIDE_SAFFRON_ROCKETS` 置位 → **m17 的"道馆门被锁"断言会在这里红**（这正是它的
   用途，见 m1033 notes §1.4/§5），把它换成"进门 + 过传送阵"（萨哈道馆的传送阵走法在
   m1033 notes §5，工具 `/tmp/m1033/probe/gym_pads.py`）。

**本片留下的账**：检查点集重抓 + 并行 18/18（§3 的命令原样可用）；`TEST_REGRESSION.md`
的里程碑清单/18 个/29 档/段落数还没改（重抓那趟一起改，数字要现量）；
`battery.sh` 的 `playthrough` est 540 s 也等重抓后的实测再定。

## 7. 证据清单（`/tmp/m1037/`）

| 路径 | 内容 |
|---|---|
| `leg1.log` … `leg10.log` | 单腿的十趟（每趟的红点与修法见 §4） |
| `legN/first-clear-report.json`、`legN/protocol.jsonl` | 红趟的完整报告与逐帧协议（绿趟不留 trace，同老规矩） |
| `probe/hideout_offline.py`、`probe/b1f.txt` | 四个 map 的离线几何（方块/行为/warp/物体），B1F 的完整网格 |
| `probe/hideout_route.py`、`probe/route2.py`、`probe/lanes_final.txt` | 多图最短路 + 逐跳表生成（驱动表的来源） |
| `probe/md.py` | 通用离线地图转储（任意 map、任意窗口） |

---

# 8. 续（父代理复跑后的修）：让 B4F 的尾巴对骰子稳健

## 8.1 现象

父代理按保底条款跑完**重抓 + 并行门**：重抓 **PASS、18/18、459 战 / 18 白屏、1799.5 s**，
**29 个档**（18 里程碑 + 11 子边界，engine `b442a606`，status pass）；
并行 **17/18** —— `seg10_m18_silph_scope`（`--from m18c_lift --until m18_silph_scope`）
**确定性失败**（两次逐字节相同）：

```
[hideout] the door barrier is down at ('RocketHideout_B4F', 19, 15)
[hideout] attempt 1/3: whiteout: the party fainted, back at ('CeladonCity_PokemonCenter_1F', 7, 4)
[hideout] attempt 2/3: plan stale: m18 left B4F's floor: ('CeladonCity_PokemonCenter_1F', 7, 4)
```

## 8.2 根因（看档，已确认）

`scripts/playthrough-checkpoints/m18c_lift.json`（落点 `RocketHideout_B4F (17,15)`，
钱 16164）的队伍：

| 槽 | 物种 | 等级 | HP |
|---|---|---|---|
| 0 | CHARIZARD | 40 | **0 / 116（倒下）** |
| 1 | ODDISH | 19 | 48 / 48 |
| 2 | RATICATE | 22 | 61 / 61 |
| 3 | PIDGEY | 13 | 35 / 35 |

包里是 `POTIONx4` / `ANTIDOTEx4` / `LIFT_KEYx1` —— **没有 REVIVE**。也就是说：线性抓档那趟
在 m18c 那一刻**队长已经倒下**（它自己是靠自己的骰子把尾巴赢了），而段跑从这份档起跑时
骰子不同相 ⇒ B4F 东的门卫（3×L23，两人）+ Giovanni（ONIX 25 / RHYHORN 24 /
KANGASKHAN 29，IV 250）**必输**，三次重试全部白屏。原文的断言没有问题（它们只要求
"拿到 Silph Scope + 三道硬旗标"），缺的是**在打之前把队伍治好**这一步。

## 8.3 改法（**只动 `m18c_lift` 之后的代码 ⇒ 现有 29 个档全部仍然有效，不需要重抓**）

| 位置 | 改动 |
|---|---|
| `party_fit(st, floor=0.6)`（新） | "能打这间房"的判据：没人倒下 + 队长 ≥60% 血 |
| `b4f_kit(g)`（新，尾段第一步） | 队伍不合格就**走出去再走进来**：B4F 电梯垫 (20,23)（站 (20,24) 面朝上按上）→ 轿厢 → 选 **B1F** → B1F (24,25) → 踩 (12,2) 上楼梯回游戏厅 → 踩 (9,13) 南箭垫出到彩虹市 → `celadon_center` 治疗 → 原路返回（`celadon_to_gamecorner` → `gamecorner_stairs` → `hideout_lift(g, "B4F")` → `hideout_lane(HIDEOUT_EAST)`）；队伍合格时**一步都不走**（好骰子的腿保持快路） |
| `hideout_lift(g, floor)` | 泛化成**双向**：`floor="B1F"` 时从 B4F 的 (20,24) 上轿厢、列表选 B1F（游标 = 来时的 B4F 行 2 → 走到行 0）、出 (2,5) 落 B1F (24,25) |
| `b1f_to_gamecorner(g)`（新） | B1F (12,2) 的站上楼梯（`MB_UP_LEFT_STAIR_WARP`，面朝左按左也认）回游戏厅 |
| `gamecorner_to_celadon(g)`（新） | 游戏厅的出门口 (9,13)（`MB_SOUTH_ARROW_WARP`）：踩上去就换图到彩虹市 (34,21) |
| 梯子 | 尾段变成 `(b4f_kit, b4f_door_grunts, b4f_giovanni, b4f_take_scope)`，四步都带同一个白屏 `mark` |

**没有放宽任何断言**；门卫与 Giovanni 的仗本来就跑 `road_battle`（§5.6），未改。

## 8.4 验证（两次单跑，原始输出）

```
FRLG_ENGINE_COMMIT=$(git rev-parse HEAD) python3 scripts/playthrough_frlg.py \
  --checkpoints scripts/playthrough-checkpoints --from m18c_lift \
  --until m18_silph_scope --output /tmp/m1037/segA     # 第二次换 segB
```

两次都 **PASS、exit 0**，形状一致（都是"先出门治疗再回来"这条）：

```
  [hideout] the party is in no state for the room ([('CHARIZARD', 40, 0), ('ODDISH', 19, 48), ('RATICATE', 22, 61), ('PIDGEY', 13, 35)]) — the Celadon Center and back
  [road] the sight lines close (24,26): nav_to(24,26) failed after 500 replans at ('RocketHideout_B1F', 24, 11) — walking through
  [hideout] back at the room's door, party [('CHARIZARD', 40, 116), ('ODDISH', 19, 48), ('RATICATE', 22, 61), ('PIDGEY', 13, 35)]
  [road] antidote on member 0 at ('RocketHideout_B4F', 19, 15)
  [hideout] the door barrier is down at ('RocketHideout_B4F', 19, 15)
  [hideout] GIOVANNI is down at ('RocketHideout_B4F', 19, 5), money 20536, bag ['POTIONx4', 'TM19x1', 'LIFT_KEYx1']
  [hideout] the SILPH SCOPE: … bag [..., 'LIFT_KEYx1', 'SILPH_SCOPEx1'], trainers 72, dex [59, 7], party [('CHARIZARD', 41, 41), …]
[ok] m18 at RocketHideout_B4F (20,4) t=37.6s
{"status": "pass", …, "battles": 3, "whiteouts": 0, "wall_seconds": 37.6, "segment": {"from": "m18c_lift", "until": "m18_silph_scope", …, "resumes_at": "m18c_lift", …}}
```

| 趟 | 结果 | 墙钟 | 战/白屏 | 证据 |
|---|---|---|---|---|
| run1 | **PASS、exit 0** | 37.6 s | 3 / 0 | `evidence/seg-m18c-run1.log`、`seg-m18c-run1-report.json` |
| run2 | **PASS、exit 0** | 37.8 s | 3 / 0 | `evidence/seg-m18c-run2.log`、`seg-m18c-run2-report.json` |

（那一行 `[road] the sight lines close (24,26) … walking through` 是驱动器**本来就有**的
两步行为：先避开所有训练家的视线格规划，避不开就"直接走过去"——B1F 那条去电梯垫的路
正好被 Grunt5 的视线格盖住，代价是 500 次重规划，跑得慢一点但结论不变。）

## 8.5 并行门（`--jobs 8 --budget 240 --plan auto`）

计划（`--list`）：**10 段**、18 个里程碑，唯一 `[warn]` 还是老的
`seg07_m10c_grind`（488 s 估计，m10 那条腿没有别的子边界可切）。两段是新的：
`seg09_m18c_lift`（`m13_captain_hm01 → m18c_lift`，4 个里程碑，est 211 s）与
`seg10_m18_silph_scope`（`m18c_lift → m18_silph_scope`，1 个里程碑，est 32 s）。

**结果：10 段全绿、18/18、exit 0**；整场墙钟 **322.3 s（5.4 分）**、`sum_segment_seconds` **1285.7 s**、最慢段 = `seg08_m13_captain_hm01` **321.7 s**（10 段 > `--jobs 8`，有两段排队；整场 ≈ 最慢段 + 0.6 s 启动）；`battles 508 / whiteouts 7`（求和、RNG 不同相，只报不断言）。**上一次红的 `seg10_m18_silph_scope` 这次 36.3 s 绿。**

| 段 | from | until | 里程碑 | est(s) | 实测(s) | battles | whiteouts | 状态 |
|---|---|---|---|---|---|---|---|---|
| seg01_m05_dex | start | m05_dex | 5 | 27 | 26.2 | 8 | 2 | pass |
| seg02_m06_forest | m05_dex | m06_forest | 1 | 216 | 48.9 | 20 | 1 | pass |
| seg03_m08_route3 | m06_forest | m08_route3 | 2 | 132 | 134.0 | 96 | 2 | pass |
| seg04_m11a_grind | m08_route3 | m11a_grind | 1 | 198 | 101.9 | 93 | 0 | pass |
| seg05_m10a_kit | m11a_grind | m10a_kit | 1 | 233 | 252.1 | 201 | 2 | pass |
| seg06_m10b_caught | m10a_kit | m10b_caught | 0 | 32 | 24.8 | 7 | 0 | pass |
| seg07_m10c_grind | m10b_caught | m10c_grind | 0 | 487 | 111.0 | 13 | 0 | pass |
| seg08_m13_captain_hm01 | m10c_grind | m13_captain_hm01 | 3 | 232 | 321.7 | 40 | 0 | pass |
| seg09_m18c_lift | m13_captain_hm01 | m18c_lift | 4 | 211 | 223.9 | 27 | 0 | pass |
| seg10_m18_silph_scope | m18c_lift | m18_silph_scope | 1 | 32 | 36.3 | 3 | 0 | pass |

（`est` 只当调度不当门控：`seg07` 估 487 s 实测 111.0 s，`seg08` 反过来估 232 s 实测 321.7 s —— 它自己也超了 240 s 预算，和 `seg07` 一样属于"那条腿自己的原子步"；这一片的墙钟由它决定。）

## 8.6 门控（改动后重跑）

| 门 | 结果 | 证据 |
|---|---|---|
| `cargo test -p firered-data --lib` | 321 passed / 0 failed | `/tmp/m1037/evidence/unit-data.log` |
| `cargo test -p firered-app --lib` | 1507 passed / 0 failed / 11 ignored | `/tmp/m1037/evidence/unit-app.log` |
| 内容回归 | 37/37 pass、exit 0 | `/tmp/m1037/evidence/content.log` |
| `--from m18c_lift --until m18_silph_scope` ×2 | PASS / PASS（37.6 s / 37.8 s） | §8.4 |
| `playthrough_parallel.py --jobs 8 --budget 240` | **18/18** | `/tmp/m1037/parallel-final.log`、`/tmp/m1037/evidence/parallel-final-report.json` |
| 检查点集 | **29 档**（18 里程碑 + 11 子边界）、engine `b442a606`、status pass、1799.5 s（父代理那趟；本片未重抓——改动都在 `m18c_lift` 之后） | `scripts/playthrough-checkpoints/manifest.json` |
| **完整电池（21 阶段，父代理复核跑）** | **全部阶段 PASS、29 分 51 秒**；`oracle` 876 s（**全 79 场景严格**，唯一非零仍是 `battle_transition_trainer` 2 px）、`playthrough` **316 s / 18/18**（battles 508 / whiteouts 7，只报）、`move_anim` 四层 PASS | 证据 `/tmp/m1037/battery/`，日志 `/tmp/m1037/battery-run.log` |
