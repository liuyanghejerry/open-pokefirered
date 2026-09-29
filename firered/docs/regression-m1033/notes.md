# M1033 —— 连续游玩延伸到萨哈市（m17：茶 → 城门 → 萨哈市；道馆门口的火箭队是原作的关卡）

日期：2026-09-30。作业单：用户点名第 3 条（*把连续游玩延伸下去*）的下一格。作业单写的是
"m17 = 拿茶 → 过四门 → 萨哈道馆（SABRINA / 沼泽徽章）"。

**一句话（先说结论）**：这一段走到了**萨哈市**——彩虹市的康居大楼 1F 拿到**茶**、茶在
7 号路的城门房里被守卫"喝掉"（`removeitem ITEM_TEA`，四座城门共用一个 var）、玩家进城；
**沼泽徽章这一段拿不到**，而且这是**原作的关卡不是驱动的坑**：萨哈市在火箭队占领下，
`SaffronCity_EventScript_RocketGrunt3` 站在道馆门 (46,12) 的**唯一**踏板格 (46,13) 上
（门的另外三面在 layout 里就是墙），端口、原作、和攻略都一致——沼泽徽章要等
**西尔佛公司（Silph Co.）被清掉**（`FLAG_HIDE_SAFFRON_ROCKETS` 只有 11F 的 Giovanni
脚本会置位），而西尔佛公司自己又先要救出富士（`FLAG_RESCUED_MR_FUJI`）。所以 m17 的断言
**证明这个封锁**（走到门口、读出守卫、证出唯一踏板被占），把沼泽徽章连同"传送阵地板的走法"
一起留给下一片（配方在 §5）。原作的这一串前置（游戏厅地下室 → 宝可梦塔 → 西尔佛公司）
是三个迷宫，本片的时间预算装不下，也不该偷偷拿调试后门跳过去。

## 1. 这一段的分支点与配方

### 1.0 起点（m16 末态）

m16 结束时玩家在**彩虹市道馆 (6,5)**（ERIKA 已击败），四枚徽章 + TM19，钱 13476，
队伍 CHARIZARD L39（50/113） + ODDISH 19 / RATICATE 22 / PIDGEY 13，背包里
`POTIONx4`、`ANTIDOTEx4`、TM03/19/28x2/34/39、HM01。

### 1.1 分支点 A：出彩虹道馆要先砍那棵树（又一次 `FLAG_TEMP_*`）

道馆的出口是 (5..7,18) 的站立 warp，落点是城市的门板格 (11,30)（网格里是 `'#'`，
`step_off_warp` 负责走下来）。但**道馆南向唯一通道**是 (6,8) 那棵临时旗标的树
（`FLAG_TEMP_12`）——上一次地图加载（段跑自己的 boot、或任何一次进出）就把它长了回来，
所以 `leave_celadon_gym` 里是先 `cut_if_blocking((6,8))` 再走（m15 的
`leave_vermilion_gym` 同型，两片之后咬到同一件事）。

### 1.2 分支点 B：彩虹市 (40,35) 的树是**道馆口袋的唯一地板**（本片的驱动坑）

城市的几何是量出来的（`get_map` 的网格）：道馆所在的西口袋（y30..35、x4..19）与
城市东半（x24..55）在 y30..32 被 x20..23 的墙隔开；y33 是**单向跳台那一行**
（x4..10、x13..20 全是 `'l'`，只能从北往南跳）；唯一的南北通道是 **x40 的走廊**
（y33..36），而 (40,35) 上站着一棵砍树对象。也就是说：**从道馆门走到康居大楼
（30,11）或东边 7 号路，必须砍 (40,35)**。

**这一步照出了 `cut_tree` 的一个真 bug**（本片修）：它按"玩家在树的哪一侧"选站位，
判据只有 y 轴（`if g.st()["y"] < y: stand = (x, y-1)`）。玩家在 (11,31)（y 比树小、
但在**另一个口袋**里）时，它选 (40,34) 当站位——而到 (40,34) 的路**就是这棵树自己**，
`nav_to` 永远到不了（开发期那一跑：`nav_to(40,34) failed after 400 replans at
('CeladonCity', 40, 36)`）。修法是"站位由地图可达性来选"：先按玩家方向的那一侧试，
再用**对面那一侧**、再试左右两侧，第一个 `reachable(..., npcs=True)` 能到的就是站位；
四个都不可达时退回原来的选择（nav_to 自己的放宽阶梯还在）。m14/m16 的调用只会更稳
（它们原来的选择本来就是可达的那一侧）。

### 1.3 分支点 C：茶是**物品**，四座城门共用一个 var

- **茶在**彩虹市**康居大楼 1F**（`CeladonCity_Condominiums_1F`）：城市的门在
  (30,11)（warp w3，从街面 (30,12) 向上进），进楼落在 (12,18) 的门垫上。
- **老太太**在 **(2,9)**（`OBJ_EVENT_GFX_OLD_WOMAN`，`…_EventScript_TeaWoman`，
  面向下）。她的**正下方 (2,10) 是房间的柜台（`'#'`）**——所以搭话的站位是她**旁边**
  的 (3,9)（面朝左），不是脚下那一格。她的脚本给 `ITEM_TEA` + `FLAG_GOT_TEA`。
- **城门**：四座城门房（`Route5_SouthEntrance`、`Route6_NorthEntrance`、
  `Route7_EastEntrance`、`Route8_WestEntrance`）各有三个触发格（(6,4..6)），
  条件是 `VAR_MAP_SCENE_ROUTE5_ROUTE6_ROUTE7_ROUTE8_GATES == 0`。有茶时守卫
  **把茶从包里拿走**（`removeitem ITEM_TEA`）并把那个 var 置 1——四座城门共用它，
  所以**过一座门等于四座都开**（这也是本片只走一座门的理由：另外三座是同一个机制，
  多走一趟只是几十格路）。
- **本片走的门**：彩虹市 → 7 号路（东接缝，offset −10：Celadon (59,13) ↔ Route7 (0,3)）
  → 7 号路的东门 (15,10)（warp w1，approch (14,10) 向右）→ 城门房
  `Route7_EastEntrance`（落点 (1,5)）→ 走廊东行**穿过 (6,5) 的触发格**（守卫喝完茶）
  → 东口 (11,5)/(11,6)（warp w2/w3）→ **萨哈市 (8,27)**。
- 7 号路本身的地形：西侧口袋（x0..9）与草地条（x11..18）之间是 x10 的**跳台列**
  （y2..4、y7），所以路在 **y9..11 的下层**走——驱动自己的 BFS 直接就走这条，
  不用跳台。

### 1.4 分支点 D：道馆门口的火箭队（沼泽徽章为什么这一段拿不到）

| 事实 | 证据（本片量到的） |
|---|---|
| 道馆门是 (46,12)，`SaffronCity` w3 → `SaffronCity_Gym` w1 | `get_map` 的 warps 行 |
| 门的左/右/上三格在 layout 里就是墙（x45..47 的 y12 与 (46,11) 的 block collision=1） | 网格 '#' + `data/layouts/SaffronCity/map.bin` 解码 |
| **(46,13) 是唯一能进门的那一格**，而 `SaffronCity_EventScript_RocketGrunt3` 站在上面 | `npcs()`：`(46,13) … script=SaffronCity_EventScript_RocketGrunt3`；`reachable((46,13), npcs=True) == False` |
| 那八个火箭队由 `FLAG_HIDE_SAFFRON_ROCKETS` 控制，**只有** `SilphCo_11F` 的 Giovanni 脚本置位 | 参考仓库 `data/maps/SilphCo_11F/scripts.inc:77` |
| 西尔佛公司的门口守卫（`…_DoorGuardGrunt`）在**没救富士**时被 `SaffronCity_OnTransition` 从 (34,31) 挪到 (33,31)——门板那一格 | 端口 live：`npcs()` 里他确实在 (33,31) |

也就是说原作的链是：**茶 → 进萨哈市 → （西尔佛公司先被守卫挡）→ 拿 Silph Scope（彩虹市
游戏厅地下室）→ 宝可梦塔救富士 → 西尔佛公司 11F 打 Giovanni（Rockets 消失）→ 道馆开门**。
端口的实现与它一致（`game.rs` 的 `SaffronCity` 段与 `MoveDoorGuardGrunt` 同型），
所以 m17 的走位就停在"走到道馆门口、证明这扇门被故事锁着"。

## 2. 驱动改动（每一处 + 理由）

改动：`scripts/playthrough_frlg.py`（新腿 + 7 个走位件 + 1 个共用件修复）。
**m01–m16 一条断言没动**（`git diff` 里那 16 段的 `require(` 旧行一条没删）；
新增的断言全在 m17 里。没有用任何调试后门（`warp`/`set_flag`/`setvar`）——`warp` 只出现在
本片的开发探针里。

| # | 位置 | 改动 | 为什么这是"一个玩家会做的事" |
|---|---|---|---|
| 1 | `MILESTONES` / `MILESTONE_FNS` / 模块 docstring | 加 **`m17_saffron_city`**（"Celadon's Condominiums: the TEA; Route 7's gate house: Saffron City"） | 表是单一真源；docstring 顺手把 m15/m16 也列全（原来停在 m14） |
| 2 | `leave_celadon_gym` | 出道馆 + **重砍 (6,8)**（临时旗标，段跑自己的 boot 就长回来） | §1.1 |
| 3 | `celadon_clear_path` | 彩虹市两棵砍树的共用判断（(40,35) 必砍、52,22 兜底），走位前判断 | §1.2；树的旗标是 `FLAG_TEMP_*`，出一次地图就回来 |
| 4 | `celadon_tea`（+ `SAFFRON_*`/`CELADON_*` 常量） | 康居大楼的门 → (3,9) 搭话 → `page_scene` 翻完她的台词 → 断言茶入包 + `FLAG_GOT_TEA` → 从 (12,18) 出门 | 玩家就是这么拿茶的：走进去、站位因为她被柜台挡着、听完两句 |
| 5 | `celadon_to_route7` / `route7_to_gate` / `gate_to_saffron` | 东接缝 → 7 号路下层 → 东门 → 城门房的触发格（翻掉守卫的台词）→ 萨哈市 | 每一跳幂等（白屏/重跑从任何地方再叫一次都对） |
| 6 | `saffron_gym_door` | 走萨哈市的街道到道馆门**门口**，断言：门是 warp、唯一踏板 (46,13) 上是 `…_RocketGrunt3`、`reachable(踏板, npcs=True) == False` | 玩家走到门口、看到守卫、转身走开；**这条断言故意写着"封锁"**——清掉西尔佛公司的那一片会在这里红，正好被点名去改这行（§5） |
| 7 | `road_to_saffron` | 从任何一段位置到萨哈市的一跳一跳（道馆 → 康居大楼 → 接缝 → 7 号路 → 城门 → 萨哈市） | m15/m16 的同形结构 |
| 8 | `m17_saffron_city` | 这条腿本身：4 次白屏梯子 + 断言（`FLAG_WORLD_MAP_SAFFRON_CITY`、`FLAG_GOT_TEA`、**包里没有 TEA**（守卫喝掉了）、四枚徽章仍在、终点在道馆门口） | —— |
| 9 | `cut_tree`（同文件，共用件） | 站位改用**可达性**来选（见 §1.2） | 这是 m14/m16 的老件；只让它更稳，判据一个字没放宽 |
| 10 | `take_door`（同文件，共用件） | 走完 approach 之后、`face` 之前加 `clear_prompts(g)`：上一场战斗留下的升级"学招"提示（`mode == "menu"`）会吃掉转向键 | 重抓后的并行跑在**岩山洞出口**上红了两次（逐字节相同的一次），玩家在那一格的状态是 `mode: menu, dir: left`；玩家会先按 B 退出框再转身（§4.1 的现场） |

**明确没改的**：m01–m16 的断言、等级目标、白屏梯子次数、`--output` 判定口径；
`--checkpoints`/`--from`/`--until`/子边界的语义（m17 没有加子边界：这条腿在线性里
8.8 s、段跑里 49.3 s，远在 `--budget 240` 之下，见 §3/§4）。

## 3. 抓档那趟（线性 + `--checkpoints`）与检查点集的重抓

```
FRLG_ENGINE_COMMIT=$(git rev-parse HEAD) \
  python3 scripts/playthrough_frlg.py --checkpoints scripts/playthrough-checkpoints \
  --output /tmp/m1033/capture-linear
```

**结果**：**25/25 档**（17 个里程碑 + 8 个子边界）、**17/17 里程碑**、exit 0、
**battles 452 / whiteouts 17**、**墙钟 1825.7 s（30.4 分）**。m17 这一腿在**线性**里只用
**8.8 s**（m16 1816.9 s → m17 1825.7 s）——因为线性跑里玩家已经在道馆里、茶这一趟只剩走位；
段跑里同一腿是 **49.3 s**（§4.2，多出来的是 boot、出门下门板、逐跳重规划）。
证据 `/tmp/m1033/capture-linear/first-clear-report.json`（副本
`/tmp/m1033/evidence/capture-linear-report.json`）、日志
`/tmp/m1033/evidence/capture-linear.log`。

### 3.1 重抓前后：manifest 的 sha256 diff

旧集 = M1025 那趟（`/tmp/m1033/checkpoints-old/`，`engine_commit 580c800f`，
captured_at 2026-09-29T21:24:24）；新集 = 本趟（`engine_commit 78cb2657`）。工具
`/tmp/m1033/diff_manifest.py`，原始输出 `/tmp/m1033/evidence/manifest-diff.txt`。

```
1 unchanged, 23 moved, 1 new, 0 gone
```

* **不动的只有 `m01_boot`**（6411 B，sha 逐字节相同）：它是开机第一格就存的档，
  几乎没有帧数进过存档，所以引擎换了也不动 —— 这正是"重抓不是无操作"的对照组。
* **其余 23 个档全部 MOVED，字节数一个没变**（每个档的字节数逐档相同：6411/8631/…/21290）。
  原因是本趟的 `engine_commit` 从 `580c800f` 走到了 `78cb2657`（M1026–M1032 的招式动画
  帧时序工作），而存档里带着**玩家自己的帧钟**（M1025 §3.2 记过这一条）——帧数一动，
  同一状态的字节就不同。**尺寸不变而 sha 变**也正是这条的指纹：走位/资源账没变，
  变的是相位。
* **新档 1 个：`m17_saffron_city`（21446 B，sha `a3ec16ace85d`）**，落点
  `SaffronCity (46,14)`（道馆门口）。

| | old bytes | new bytes | verdict |
|---|---|---|---|
| `m01_boot` | 6411 | 6411 | same（对照组） |
| `m02_starter`…`m16_rainbow_badge`（23 个） | 逐档相同 | 逐档相同 | MOVED（引擎相位） |
| `m17_saffron_city` | — | 21446 | NEW |

（逐档的 sha256 与落点见 `evidence/manifest-diff.txt`：`m01_boot`…`m17_saffron_city`
的完整表，含每个档的 `leg_seconds`。）

### 3.2 新集本身（逐档字节/墙钟/落点）

新集的 `leg_seconds`（= 距上一个档的墙钟）最长的三个仍是老的原子步：
`m10c_grind` 502.3 s、`m06_forest` 218.7 s、`m11b_trainee` 218.6 s；m17 是 8.8 s。
完整表见 `evidence/manifest-diff.txt` 末段（25 行）。

## 4. 并行那趟（最终跑）

```
python3 scripts/playthrough_parallel.py --jobs 8 --budget 240 --output /tmp/m1033/parallel-final5
```

`--plan auto`（按新 manifest 的逐档 leg 时间）把整条走线切成 **10 段**（M1025 是 7 段：
新抓的逐档时间让 `m05 → m06` 与 `m08 → m11a` 这两处也各自成段）；唯一的 `[warn]` 仍是
`m10b_caught → m10c_grind` 那一步（估计 **502.3 s**，段内没有别的子边界可切）。

### 4.1 头两趟红在同一处，而且**逐字节相同**（本片照出来的两处驱动 bug）

* 并行 1 / 并行 2（`parallel-final`、`parallel-final2`）：**16/17**，
  `seg09_m15_rock_tunnel`（m12 → m15）红在
  `m15_rock_tunnel: AssertionError: face(down) failed: left — at RockTunnel_1F (18,36)`；
  两趟的 `battles/whiteouts`（22 / 1）与那一行错误**逐字节相同** ⇒ 确定性，不是抖动。
* 现场（段自己的 `protocol.jsonl` + 报告的 `failure_state`）：玩家在岩山洞出口 (18,36)，
  `mode: "menu"`、`menu.state: "party"`、`party_age` 一路增长——**上一场战斗的升级学招
  提示**还开着（端口是 `PSS_MODE_SELECT_MOVE`，套在 summary 里、summary 套在 party 页里），
  `face()` 的方向键全被它吃掉。
* **修 1（`take_door`）**：`walk` 之后、`face` 之前**反复** `clear_prompts`（最多 12 次直到
  场地接手）——一次 B 只退一层，玩家的"连按 B"就是多层（`game.rs` 自己的测试助手
  `dismiss_learn_prompt` 是同一件事）。
* 并行 3（`parallel-final3`）：**16/17**，但错误点**往下挪了一扇门**：
  `face(down) failed: left — at Route10 (10,79)`（Route 10 南段到紫堇镇的接缝）。
  也就是修 1 在洞口生效了，下一个 `walk` + `face` 的调用点又撞上同一类：
  **学招提示是在战斗结束后几帧才弹出来的**——`walk` 返回时场地还是干净的，等到
  `face()` 按键时它已经在屏上了。
* **修 2（`frlg.py` 的 `Game.face`）**：face 的重试循环里先"退出挡路的框"——`mode ==
  "menu"` 连按 B（一次一层）、`mode == "dialog"` 翻页，然后才转向。这一处覆盖**所有**
  调用点（不止 take_door），触发条件与判据一个字没放宽：原来这里直接 `require` 失败。
* 并行 4/5：见 §4.2（修 2 之后的最终跑）。

（这两处都在 m15/m16 的老件里，**不是 m17 引入的**；是"重抓之后换了相位"才暴露出来的——
m12 的档变了、这一段的骰子跟着变，学招提示落到了门那几帧上。这正是 M1025 §3.1 那条
"别把子边界定成写死的数值"的同类教训：驱动对"场地什么时候真的干净"的假设太窄。）

### 4.2 最终跑（`parallel-final5`）的逐段账

**结果**：**10 段全绿、17/17、exit 0**；整场墙钟 **288.2 s（4.8 分）**、
`sum_segment_seconds` 1309.8 s、最慢段 = `seg08_m12_bill_ticket` 287.6 s、
`battles 498 / whiteouts 9`（求和，RNG 不同相，只报不断言）。证据
`evidence/parallel-final-report.json`、`evidence/parallel-final-segments.json`、
`evidence/parallel-final.log`。

| 段 | from | until | 里程碑 | est(s) | 实测(s) | battles | whiteouts | 状态 |
|---|---|---|---|---|---|---|---|---|
| seg01_m05_dex | start | m05_dex | 5 | 27 | 26.5 | 8 | 2 | pass |
| seg02_m06_forest | m05_dex | m06_forest | 1 | 219 | 49.3 | 20 | 1 | pass |
| seg03_m08_route3 | m06_forest | m08_route3 | 2 | 131 | 134.1 | 96 | 2 | pass |
| seg04_m11a_grind | m08_route3 | m11a_grind | 1 | 196 | 102.1 | 93 | 0 | pass |
| seg05_m10a_kit | m11a_grind | m10a_kit | 1 | 232 | 253.1 | 201 | 2 | pass |
| seg06_m10b_caught | m10a_kit | m10b_caught | 0 | 32 | 25.3 | 7 | 0 | pass |
| seg07_m10c_grind | m10b_caught | m10c_grind | 0 | **502** | **111.8** | 13 | 0 | pass |
| seg08_m12_bill_ticket | m10c_grind | m12_bill_ticket | 2 | 235 | **288.1** | 33 | 0 | pass |
| seg09_m15_rock_tunnel | m12_bill_ticket | m15_rock_tunnel | 3 | 197 | 260.9 | 22 | 1 | pass |
| seg10_m17_saffron_city | m15_rock_tunnel | m17_saffron_city | 2 | 54 | 58.6 | 5 | 1 | pass |

（`est` 只当调度：`seg07` 估计 502 s、实测 111.8 s，`seg08` 反过来；M1025 §7.3 那条
"est 不是门控"照旧。10 段 > `--jobs 8` ⇒ 有两段排队，整场 288.2 s ≈ 最慢段 287.6 s。）

### 4.3 稳定字段对拍（`evidence/state-comparison.txt`）

17 个里程碑**逐格**比 `map/x/y`：**17/17 全等**（含 m17 = `SaffronCity (46,14)`）。
把 `dex` 也算进去时 **15/17**：两处差都只差**一只野怪**（m06 `seen 7→8`、m08 `seen 14→15`），
正是"路上遇到的野怪不同"这一条（M1025 §5.1 同型）。钱按 RNG 相位解释（m01–m05 全等，
之后分家）。线性 `battles 452 / whiteouts 17` vs 分段 `498 / 9`（只报不断言）。

### 4.4 新腿单独跑与"更早的档必须红"

* **单腿跑**（最终集 + 最终代码）：`--from m16_rainbow_badge --until m17_saffron_city` →
  **PASS 49.3 s / 49.4 s**（两次）、`battles 0 / whiteouts 0`、`reached ["m17"]`；日志
  `evidence/leg25-final.log`。同一命令在开发期（旧集）跑过三次（`evidence/leg1..3.log`，
  前两次红：一次是城市的树、一次是 `cut_tree` 的站位，见 §1.2）。
* **更早的档必须红**（两发，`evidence/evidence-negative-*.log`）：
  * 拿 `m05_dex.json` 冒充 `m16_rainbow_badge.json` 跑 m17 段 → **exit 1**，
    `m17 has no road from ('PalletTown_ProfessorOaksLab', 6, 4)`；
  * 拿 `m15_rock_tunnel.json` 冒充 → **exit 1**，
    `m17 has no road from ('LavenderTown', 6, 5)`。
  （m17 的**自己**的档冒充起点是**绿**的 —— 这条腿幂等，`road_to_saffron` 已经在
  萨哈市时直接返回；与 M1025 §5.3"子边界档真能接上"同一条性质。）

## 5. 遗留（下一段从哪接）——**沼泽徽章的完整配方**

m17 结束时玩家在**萨哈市 (46,14)**（道馆门口），包里没有茶（守卫喝了），
`FLAG_WORLD_MAP_SAFFRON_CITY` 置位。沼泽徽章要先把三条链走完：

1. **Silph Scope**：彩虹市游戏厅（`CeladonCity_GameCorner`，门 (34,21)）→ 海报后的
   火箭队地下室（`RocketHideout_B1F..B4F`，传送阵 + Lift Key）→ B4F 的 Giovanni
   给 **Silph Scope**。
2. **宝可梦塔 / 富士**：紫堇镇 `PokemonTower_1F..7F`（7 层，`FLAG_RESCUED_MR_FUJI`
   在 7F 置位）——塔里的幽灵系要 Silph Scope 才打得动。
3. **西尔佛公司**：`FLAG_RESCUED_MR_FUJI` 一置位，门口守卫回 (34,31)，可以进
   `SilphCo_1F..11F`（Card Key、对手战、11F Giovanni）——他的胜利脚本
   `setflag FLAG_HIDE_SAFFRON_ROCKETS`，街道上的八个火箭队**消失**。
4. 然后 m17 里那条"被锁"的断言会红（这正是它的用途），把 `saffron_gym_door` 换成
   "进门 + 过传送阵"，道馆才到手。

**道馆的传送阵走法（本片已经离线解出来，供下一片直接用）**：面板是 32 个互相成对的
standing warp（`SaffronCity_Gym/events.json` 的 warp 表，`dest_warp_id` 直接指向同一张表），
房间是 5×4 的格子（墙：y=0,1,8,9,16,17,24 与 x=9,10,18,19）。从门 (46,12) 落到的
**(14,23)** 起，**7 次传送**到 SABRINA 的房门口：

```
(14,23) 门垫（落点；走开一格再踩回来，让 immunity 过期）→ (18,20)
(18,20) 的面板            → (28,23)
走到 (28,20)              → 面板 → (28,12)
沿 y12 西行到 (20,12)     → 面板 → (20,4)
走到 (20,7)               → 面板 → (0,4)
走到 (0,7)                → 面板 → (18,15)
沿 y15 西行到 (14,15)，再北上 (14,12) → SABRINA (14,11)
```

（工具：`/tmp/m1033/probe/gym_pads.py`，纯粹离线读 `events.json` 的 warp 表 + 网格；
另见 §1.4 的门口封锁。道馆里 6 个训练家（Cameron/Tyron/Johan/Preston/Stacy/Tasha）
各有 sight 3 的视线，Sabrina 自己 VICTREEBEL/TANGELA/VILEPLUME 系。）

**其他仍然成立的老账**（m1018 §5 那几条没动）：HM05 FLASH 没领、宝可梦塔没进、
视线锥不模拟遮挡、`battle_loop` 的第 0 格招在 m01–m14 里还在。

## 6. 门控

| 门 | 结果 | 证据 |
|---|---|---|
| `cargo test -p firered-app --lib` | **1506 passed / 0 failed / 10 ignored**（48.87 s） | `/tmp/m1033/evidence/unit-app.log` |
| `cargo test -p firered-data --lib` | **321 passed / 0 failed**（2.00 s） | `/tmp/m1033/evidence/unit-data.log` |
| 内容回归 | **37/37 pass**、exit 0（`engine_commit 78cb2657`，62.5 s） | `/tmp/m1033/evidence/content.log`、`/tmp/m1033/content/report.json` |
| `playthrough_parallel.py --jobs 8 --budget 240` | **10 段全绿、17/17、288.2 s**、exit 0 | `evidence/parallel-final-report.json`、`evidence/parallel-final.log` |
| 线性抓档那趟（`--checkpoints`，权威口径的同一进程） | **17/17、452 战 / 17 白屏、1825.7 s**、exit 0 | `evidence/capture-linear-report.json`、`evidence/capture-linear.log` |
| **完整电池（21 阶段，父代理复核跑）** | **全部阶段 PASS、29 分 33 秒**；`oracle` 887 s（**全 79 场景严格**，唯一非零仍是 `battle_transition_trainer` 2 px）、`playthrough` **289 s / 17/17**（battles 498 / whiteouts 9，求和只报）、`move_anim` 四层 PASS | 证据 `/tmp/m1033/battery/`，日志 `/tmp/m1033/battery-run.log` |

**抓档那趟之后动过驱动（诚实记账）**：`cut_tree` 的站位选择（§1.2，m17 之前就修好，
抓档那趟用的是修后的版本）、`take_door` 的退出提示循环（§4.1，修 1）与 `Game.face` 的
退框（§4.1，修 2）。后两处是**只在"框挡路"时才会走到**的路径：抓档那趟在这几个
`take_door`/`face` 点上场地是干净的（否则它自己就会红），所以**档的字节不受影响** ——
与 M1025 §7.6 的口径一致（严谨做法仍是"改完驱动再重抓一次"，留给下一次重抓）。

## 7. 证据清单（`/tmp/m1033/`）

| 路径 | 内容 |
|---|---|
| `evidence/capture-linear-report.json`、`capture-linear.log` | **抓档那趟**（25 档、17/17、452 战 / 17 白屏、1825.7 s） |
| `evidence/manifest-diff.txt` | 新/旧 manifest 的逐档 sha256 + 逐档 leg 秒（§3.1/§3.2） |
| `evidence/parallel-final-report.json`、`parallel-final-segments.json`、`parallel-final.log` | **最终并行跑**（10 段、17/17、288.2 s） |
| `evidence/parallel-run1-red.log` | 并行 1（`seg09` 红在岩山洞出口，确定性：并行 2 的原始输出在 `parallel-final2.log`） |
| `evidence/state-comparison.txt` | 线性 vs 并行的稳定字段对拍（§4.3） |
| `evidence/leg25-final.log`、`leg1.log`…`leg3.log` | 新腿单跑（最终集 PASS 49.3 s；开发期三次，前两次的失败现场） |
| `evidence/evidence-negative-milestone.log`、`evidence-negative-subboundary.log` | "更早的档必须红"两发（§4.4） |
| `evidence/unit-app.log`、`unit-data.log`、`content.log` | 三道不依赖驱动的门（§6） |
| `probe/p1.py`…`probe/p6.py`、`probe/p1.log`、`probe/p5.log` | 开发探针：康居大楼/7 号路/城门/萨哈市/道馆的网格与 npcs、`cut_tree` 站位的复现 |
| `probe/gym_pads.py` | 萨哈道馆传送阵的离线解（§5 的走法） |
| `checkpoints-old/` | M1025 那套检查点（重抓前的 24 档 + manifest），diff 用 |
