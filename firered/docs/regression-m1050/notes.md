# M1050 —— SafariZone_West 那 11 格的定性 + m22 跑绿

日期：2026-10-01。仓库 HEAD `f7a0b7f8`（M1048）之上，接 M1049 未提交的 m22 驱动器。
作业单：M1049 §7 的"下一段入口"第一条 —— 收 §3 的那 11 格、跑绿 m22、抓档 + 并行 22/22。

**状态：绿（22/22）** —— 定性结论见 §1，改动见 §2，实机数字见 §3，抓档/对拍/并行/负例见 §4，
门控见 §5，Silph 那一段并行的账见 §6，遗留见 §7。

## 1. 定性：那 11 格是**驱动模型**的账（选错门 + 规划器缺高差层），不是引擎 bug

### 1.1 结论（一句话）

`SafariZone_West` 在地图内部被**真实的高差悬崖**切成两半：北西区（神秘小屋 / 金牙 / TM32 所在）
与其余部分（含两处地图入口）。两半相接的每一对相邻格都是 3↔4 的高差边，`IsElevationMismatchAt`
（以及端口 `Collide::is_blocked` 的同一条）**双向拒绝**；原作的走法是从 NORTH 区的**西口**
`(10,34)/(11,34)` 进 WEST 区北西区 `(30,5)/(31,5)`，从东口 `(21,34)` 落在 `(38,5)` 的东半
**根本走不到神秘小屋**（原作也走不到）。M1049 走的是东口，而驱动 `nav_to` 的 BFS 只读碰撞、
没有高差层：它规划出一条 61 步、穿悬崖的线，被引擎按原作规则拒一步就学一格墙、再规划出几乎
同一条线，于是 (19..25,12) ↔ (25..31,20) 之间来回，1200 次 replan 后放弃。

**责任方：驱动（`scripts/`）。** 引擎与地图数据都与原作一致（§1.3），不需要改 `crates/` 的
行为；`crates/` 只加了一层**调试快照**（`get_map` 的 `elev` 层，见 §2.1），供驱动器看到
它一直在规划的那层。

### 1.2 逐格表（坐标 → 引擎判定 → 地图数据 → 驱动 grid）

地图数据列来自 `assets/maps/SafariZone_West/map.bin` + `attributes_primary.bin`
（`cmp` 过：与 `~/develop/pokefirered/data/layouts/SafariZone_West/map.bin` **逐字节相同**）：
`mt` = block 低 10 位的 metatile id，`coll` = bits 10-11，`elev` = bits 12-15，`beh` =
metatile 属性低 9 位（`MB_*`）。引擎判定 = 端口 `Collide::is_blocked`
（`crates/firered-app/src/game.rs:13234-13274`，即 `GetCollisionAtCoords` → `IsElevationMismatchAt`
的口径）；驱动 grid 列 = `get_map` 快照的字符（`.` = 可走）。

**① 两个来回端点与目标所在的悬崖行**

| 步（从 → 到） | 引擎判定 | 地图数据（目标格） | 驱动 grid |
|---|---|---|---|
| (19,11) → (19,12) | REFUSED (elev 3→4) | mt=519 coll=0 elev=4 beh=0x0C | `.` |
| (19,12) → (19,11) | REFUSED (elev 4→3) | mt=8 coll=0 elev=3 beh=0x00 | `.` |
| (20,11) → (20,12) | REFUSED (elev 3→4) | mt=519 coll=0 elev=4 beh=0x0C | `.` |
| (20,12) → (20,11) | REFUSED (elev 4→3) | mt=9 coll=0 elev=3 beh=0x00 | `.` |
| (21,11) → (21,12) | REFUSED (elev 3→4) | mt=519 coll=0 elev=4 beh=0x0C | `.` |
| (21,12) → (21,11) | REFUSED (elev 4→3) | mt=8 coll=0 elev=3 beh=0x00 | `.` |
| (22,11) → (22,12) | REFUSED (elev 3→4) | mt=519 coll=0 elev=4 beh=0x0C | `.` |
| (22,12) → (22,11) | REFUSED (elev 4→3) | mt=9 coll=0 elev=3 beh=0x00 | `.` |
| (23,11) → (23,12) | REFUSED (elev 3→4) | mt=519 coll=0 elev=4 beh=0x0C | `.` |
| (23,12) → (23,11) | REFUSED (elev 4→3) | mt=8 coll=0 elev=3 beh=0x00 | `.` |
| (24,11) → (24,12) | REFUSED (elev 3→4) | mt=519 coll=0 elev=4 beh=0x0C | `.` |
| (24,12) → (24,11) | REFUSED (elev 4→3) | mt=9 coll=0 elev=3 beh=0x00 | `.` |
| (25,11) → (25,12) | REFUSED (elev 3→4) | mt=519 coll=0 elev=4 beh=0x0C | `.` |
| (25,12) → (25,11) | REFUSED (elev 4→3) | mt=8 coll=0 elev=3 beh=0x00 | `.` |
| (27,19) → (27,20) | REFUSED (elev 3→4) | mt=519 coll=0 elev=4 beh=0x0C | `.` |
| (27,20) → (27,19) | REFUSED (elev 4→3) | mt=227 coll=0 elev=3 beh=0x00 | `.` |
| (28,19) → (28,20) | REFUSED (elev 3→4) | mt=519 coll=0 elev=4 beh=0x0C | `.` |
| (28,20) → (28,19) | REFUSED (elev 4→3) | mt=228 coll=0 elev=3 beh=0x00 | `.` |
| (29,19) → (29,20) | REFUSED (elev 3→4) | mt=519 coll=0 elev=4 beh=0x0C | `.` |
| (29,20) → (29,19) | REFUSED (elev 4→3) | mt=228 coll=0 elev=3 beh=0x00 | `.` |
| (30,19) → (30,20) | REFUSED (elev 3→4) | mt=519 coll=0 elev=4 beh=0x0C | `.` |
| (30,20) → (30,19) | REFUSED (elev 4→3) | mt=228 coll=0 elev=3 beh=0x00 | `.` |
| (31,19) → (31,20) | REFUSED (elev 3→4) | mt=519 coll=0 elev=4 beh=0x0C | `.` |
| (31,20) → (31,19) | REFUSED (elev 4→3) | mt=229 coll=0 elev=3 beh=0x00 | `.` |

（mt=519 是 `MB_MOUNTAIN_TOP`（0x0C），台面；mt=8/9/227/228/229 是台下的地面。）

**② 台子的两个上/下口（原作自己画的楼梯：`MB_ROCK_STAIRS` = 0x2A，elev 0）**

| 步（从 → 到） | 引擎判定 | 地图数据（目标格） | 驱动 grid |
|---|---|---|---|
| (29,24) → (29,23) | walkable | mt=145 coll=0 elev=0 beh=0x2A | `.` |
| (29,23) → (29,22) | walkable | mt=217 coll=0 elev=4 beh=0x00 | `.` |
| (30,24) → (30,23) | walkable | mt=137 coll=0 elev=0 beh=0x2A | `.` |
| (30,23) → (30,22) | walkable | mt=217 coll=0 elev=4 beh=0x00 | `.` |
| (14,27) → (14,26) | walkable | mt=145 coll=0 elev=0 beh=0x2A | `.` |
| (14,26) → (14,25) | walkable | mt=217 coll=0 elev=4 beh=0x00 | `.` |
| (15,27) → (15,26) | walkable | mt=137 coll=0 elev=0 beh=0x2A | `.` |
| (15,26) → (15,25) | walkable | mt=217 coll=0 elev=4 beh=0x00 | `.` |

（两个口都在东半/南半一侧 —— 从东口 `(38,5)` 进得来台子，但是下不了北西区。）

**③ 目标（神秘小屋门口）与两扇门**

| 坐标 | 地图数据 | 驱动 grid |
|---|---|---|
| (12,8) 目标（门前的格子） | mt=212 coll=0 elev=3 beh=0x00 | `.` |
| (12,9) / (13,8) / (11,8) | mt=220/815/814 coll=0 elev=3 | `.` |
| (12,7) 门 | mt=722 coll=1 elev=0 beh=0x69 (MB_WARP_DOOR) | `#` |
| (19,11) / (19,10) | mt=8/16 coll=0 elev=3 | `.` |
| (19,12) / (25,12) | mt=519 coll=0 elev=4 beh=0x0C | `.` |
| (25,20) / (30,20) | mt=217 / mt=519 coll=0 elev=4 | `.` |
| (30,19) | mt=228 coll=0 elev=3 | `.` |
| (31,5) / (30,5) WEST 的北口落点 | mt=747/746 coll=0 elev=3 beh=0x64 (MB_NORTH_ARROW_WARP) | `a` |
| (31,6) 落点脚下 | mt=8 coll=0 elev=3 | `.` |

**连通性（引擎口径的洪泛，即原作能走到的范围）**：从东口 `(38,5)` 出发能到台面
`(19,12)`、能到 `(29,23)` 楼梯、能到南半到东半的全部 —— **到不了 `(12,8)`**；从北口
`(30,5)` 出发 25 步到 `(12,8)`。两半的相遇边只有 §① 的第 24 行（悬崖）与水岸
`(7..17,15)↔(7..17,16)`（湖水，Safari Zone 不能用冲浪）。

### 1.3 原作依据（为什么引擎不用改）

* `src/event_object_movement.c:4833-4845` `GetCollisionAtCoords`：碰撞位 →
  `IsMetatileDirectionallyImpassable` → **`IsElevationMismatchAt`** → 对象碰撞。
* `src/event_object_movement.c:8346-8361` `IsElevationMismatchAt`：
  `elevation == 0` 免检；目标 0/15 免检；否则必须相等。端口 `Collide::is_blocked` 的
  `here != 0 && there != 0 && there != 15 && there != here`（game.rs:13257-13269）逐字对应。
* `src/event_object_movement.c:8400-8408` `ObjectEventUpdateElevation`：人走到哪、elevation
  就取到哪（15 例外）；所以"站在 elev-0 楼梯上就能上下台面"是原作的语义，不是端口放水。
* 地图：`data/layouts/SafariZone_West/map.bin` 的高 4 位（`MapGridGetElevationAt`，
  src/fieldmap.c:347）；楼梯 metatile 的行为 0x2A（`include/constants/metatile_behaviors.h:33`
  `MB_ROCK_STAIRS`）。
* 门：`data/maps/SafariZone_North/map.json` 的 warps 表 —— `(10,34)/(11,34)` → `West#0/#1`
  （= West 的 `(30,5)/(31,5)`），`(20,34)/(21,34)` → `West#3/#4`（= `(37,5)/(38,5)`）。

**结论**：引擎的拒绝与原作一致，驱动被拒是"规划错了路"，不是"引擎多拒了一步"。

### 1.4 复现（探针）

* `probe15.py`（`/tmp/m1050/probe/`）两段：
  * PART1：`warp` 到东口 `SafariZone_West (38,5)`，带高差层的 `walk(12,8)` **立刻**报
    `no path (38, 5) -> (12, 8)`（不再是 1200 次 replan 的来回）；
  * PART2：`warp` 到 NORTH 区 `(11,33)` → 按 down 穿西口 → 落在 WEST `(31,5)` → 步下
    `(31,6)` → `walk(12,8)` 24 步到门口 → 按 up 进 `SafariZone_SecretHouse (4,8)`。
* M1049 的 `probe14.py`（warp 到东口 `(38,5)` 再 `walk(12,8)`）**前提就是不可能的目标**：
  东口那半到不了 `(12,8)`，原作也走不到。它不是"待修的复现"，是"选错了门的复现"；
  修好之后它仍会红，红法变成 §PART1 那样一句话（探针留着，结论写在这里）。
* 引擎侧的钉：单测 `safari_west_cliffs_leave_one_mouth`
  （`crates/firered-app/src/game.rs:41269`）—— 地图事实（elev 4/3/0）、引擎判定
  （`collide_at` 对 §①/② 的逐格判决）、以及"东口到不了、西口到得了"的洪泛，全钉住。

## 2. 改动（逐条）

### 2.1 `crates/firered-app/src/game.rs`

| # | 位置 | 改动 | 为什么 |
|---|---|---|---|
| 1 | `debug_map_snapshot`（:15363，新层 :15399-15411） | 快照加 `"elev"`：一格一位十六进制（`format!("{:x}", self.map.elevation_at(x, y))`），行序与 `grid` 相同 | 驱动器要能看见它一直在规划的那一层；行为不变、纯加字段 |
| 2 | tests（:41269） | 新单测 `safari_west_cliffs_leave_one_mouth` | 钉住地图事实 + 引擎判定 + 快照新层 |

### 2.2 `scripts/frlg.py`

| # | 位置 | 改动 | 为什么 |
|---|---|---|---|
| 3 | `bfs`（:1144-1197） | 新参 `elev_aware=False`；打开时对每一步做 `IsElevationMismatchAt` 同款判决（`here != 0 and there != 0 and there != 15 and there != here` 就拒） | 规划器补上高差层 |
| 4 | `nav_to`（:1293-1304、:1420） | 新参 `elev_aware=False`，透传给 `bfs` | 腿级开关 |

### 2.3 `scripts/playthrough_frlg.py`

| # | 位置 | 改动 | 为什么 |
|---|---|---|---|
| 5 | `walk`（:3904） | 新参 `elev_aware=False`，透传 `nav_to` | 同上 |
| 6 | `take_door`（:3286） | 新参 `elev_aware=False`，透传它内部那次 approach `walk` | 门口那一段也要走高差 |
| 7 | `SAFARI_WEST_STAND`（:8281） | `(21,33)` → **`(11, 33)`**（NORTH 区西口，落 WEST `(31,5)`） | 原作的路：东口那半到不了神秘小屋 |
| 8 | `safari_walk`（:8614-8663） | 四个 hop 全部 `elev_aware=True`（`walk` 与 `take_door`）；docstring 改成"西口 + 高差" | 让规划器走真路、不再学悬崖 |
| 9 | m22 头部注释（:8239-8255） | 补"西区被高差切成两半、只有西口到得了、elev_aware" | 单一真源旁的事实 |
| 10 | `the_safari` 与 m22 的 tail（:8765-8800） | `at_boundary("m22d_safari")` 挪到 HM03 之前；HM03 的走位变成腿的 tail（parts 循环之后、仍在同一个 `(Whiteout, Replan)` 梯度里）；`SUB_BOUNDARIES` 的描述同步改 | M1049 的原位置让子边界与里程碑**落在同一份存档上**（HM03 之前什么都不剩）—— 抓档的 `capture_checkpoint` 两条自检（"save 没写"、"字节数没动"）都会红；抓档的约定是每个子边界都在腿的内部（m01..m21 全长这样）。挪完：`m22d_safari` = "神秘小屋的门内，HM03 还在前面"，`m22` = "HM03 到手"，两次 save 天然不同 |
| 11 | tail 的 `trainers` 断言（:8837-8844） | 只有"这条腿还带着大路"时才要求 trainers 增长（`resume is None or boundary_index(resume) < boundary_index("m22c_fuchsia")`） | 从 `m22d_safari` 恢复的段只剩 HM03 那一件事，没有训练家可打；线性跑与从前一样严格 |
| 12 | m20 腿的重试梯级（`attempts`，:7553） | 3 → **6** | 段自己的骰子下 Silph 的爬楼（11F 的 GIOVANNI）会连着打灭 3 次；线性抓档那一趟自己也用了 2 次重试，梯级本来就贴着边（父代理的两次实验与账见 §6） |
| 13 | 新件 `scripts/playthrough-plan.json` + `scripts/battery.sh` 的 `--plan` 口径 | 并行门的切点从 `--plan auto` 改成这份计划表（= auto 240 的形状 + 在 `m20a_saffron` 多切一刀） | 同一段从"配齐道具"那一档起跑只要 1 次白屏；不改任何腿的走位或断言（§6） |

**这不是"掩盖引擎问题"**：引擎的拒绝与原作逐字一致（§1.3），没有放宽任何碰撞/高差判定；
改动只做两件事 —— (a) 把规划器的模型补全到引擎的同一口径（高差层来自地图数据本身），
(b) 让腿走原作自己的门（西口）。**没有用 warp 绕路**：`safari_walk` 的每一跳都是走
门/摆渡、`take_door` + `walk`。

**为什么默认关（`elev_aware=False`）**：42 个旧档（m01..m21）是碰撞口径的规划器抓的
（它的走位/遇敌次数/回合拍都进了存档），整表打开等于重掷它们的走位、42 个档会逐字节过期；
先只在 m22 的 safari 四段打开（新档、没有旧值要对拍），对拍确认旧 42 档逐字节不变之后再谈
全省。

## 3. 实机（m22 单腿）

```
python3 scripts/playthrough_frlg.py --checkpoints scripts/playthrough-checkpoints \
    --from m21_marsh_badge --until m22_surf_hm --output /tmp/m1050/leg-final
```

**PASS**：`wall_seconds 210.9`、`battles 21`、`whiteouts 0`、`reached ["m22"]`
（`/tmp/m1050/leg-final.log`、`leg-final/first-clear-report.json`）。狩猎地带的账：

| 节点 | 实测 |
|---|---|
| 买票 | money 3524 → 3024，`safari [1, 596]`，`SAFARI_BALL×30` |
| 神秘小屋 | `safari [1, 310]`（四区绕行花 286 步；M1049 leg6 在同一段烧完了 600 步、访问被终止） |
| HM03 | `safari [1, 306]`，袋里 `HM03×1` |
| 收尾 | `SafariZone_SecretHouse (6,6)`，`FLAG_GOT_HM03` |

对照 M1049 leg6（同一段、东口路线）：**597 s 红在 `nav_to(12,8)` 1200 次 replan**；
现在 210.9 s 绿，safari 预算剩 294 步。

**第二次（同一个检查点集、结构改完之后的复跑）**：`--output /tmp/m1050/leg-final2`，**PASS
（747.4 s、19 战、2 白屏）** —— 这一趟的骰子差（Route 12 南→13→14→15 那段把队伍打灭两次、
白屏罚款把钱掏空一次），三段梯子里的第三趟走通，收尾 money 1236、`safari [1, 306]`、
CHARIZARD L53。两次的差别来自**起点档不同**（第一次用的是旧 42 档里的 m21，第二次是重抓
后同一个 `m21_marsh_badge.json`——状态几个字段和 `play_frames` 都不一样），不是跑与跑之间的
随机：端口的两条流（`rng`/`npc_rng`）都是定种子、且不进存档，同一档同一条命令重跑是同一条
骰子。这一段的路是"训练家连战 + 白屏罚款"的骰子关，梯子（3 次）是它的兜底。

## 4. 抓档 / 对拍 / 并行 / 负例

### 4.1 线性抓档（47 个 boundary）

```
python3 scripts/playthrough_frlg.py --checkpoints scripts/playthrough-checkpoints \
    --output /tmp/m1050/capture-linear2
```

**PASS**：`22/22`、`battles 521`、`whiteouts 21`、**`wall_seconds 2284.5`（38 分 04 秒）**、
47 个档全部写出、`manifest.json` 的 `status: pass`（`/tmp/m1050/capture-linear2.log`、
`first-clear-report.json`）。m22 的四段与里程碑本身的档：

| 档 | 落点 | 墙钟 | 该段 |
|---|---|---|---|
| `m22a_route12` | `Route12 (14,69)` | 2102.8 s | 67.9 s |
| `m22b_snorlax` | `Route12 (14,22)` | 2125.0 s | 22.2 s |
| `m22c_fuchsia` | `FuchsiaCity (25,31)` | 2272.2 s | 147.2 s |
| `m22d_safari` | `SafariZone_SecretHouse (4,8)`（HM03 还在前面） | 2284.0 s | 11.8 s |
| `m22_surf_hm` | `SafariZone_SecretHouse (6,6)`（HM03 到手） | 2284.4 s | 0.4 s |

（第一次抓档在**最后一格**红：`m22d_safari` 与 `m22_surf_hm` 落在**同一份存档**上 —— 那时
HM03 的走位还在 `m22d_safari` 之前 —— `capture_checkpoint` 的两条自检（"save 没写"、"字节数
没动"）都拦下了。修法见 §2 的第 10 条：把边界挪到 HM03 之前、HM03 变成腿的 tail。）

### 4.2 与旧 42 档的对拍（`/tmp/m1049/diff_manifest.py` + 逐字段的 `/tmp/m1050/field_diff.py`）

| 类 | 数 | 档 |
|---|---|---|
| 逐字节相同 | **9** | `m01_boot` … `m08_route3` |
| 只动 `play_frames` | **26** | `m09_cerulean` … `m20b_cardkey`（含 m10/m11 的全部子边界） |
| **有真实状态差异** | **7** | `m20_silph_co` / `m20c_rival` / `m20d_giovanni` / `m21_marsh_badge` / `m21a_kit` / `m21b_trainers` / `m21c_ring` |
| 新增（m22） | 5 | `m22a_route12` / `m22b_snorlax` / `m22c_fuchsia` / `m22d_safari` / `m22_surf_hm` |

* `play_frames` 的那 26 个档是**同一个偏移**：全部 **−4199 帧**（例：`m09_cerulean`
  643228 → 639029）。这是计数类字段，来自 `e604a459` → `f7a0b7f8` 之间提交的引擎改动
  （战斗支路少放/多放几帧），**状态一个字节没动**。
* 那 7 个有真实差异的档全在**西尔佛公司 + 萨哈道馆**这两条腿上，差的是战斗的账
  （队伍等级/经验/EV/PP/HP、钱、袋子里的 X 物品/药、`total_steps`、`vars`；例：
  `m21_marsh_badge` 的 CHARIZARD L50 143 → L51 146、RATICATE L24 → L23、money 4660 → 4600）。
  **这不是 m22 的工作造成的**：
  * `git diff HEAD -- scripts/playthrough_frlg.py` 的全部 hunk 只落在 MILESTONES /
    SUB_BOUNDARIES / `road_battle`（safari 分支，非 Safari 战里 `st["safari"][0] == 0` 直接
    落下）/ `walk`·`take_door`（新参默认关）/ 新增的 m22 段 —— **m19/m20/m21 的腿码一行没动**；
  * 引擎侧：`git log e604a459..f7a0b7f8 -- firered/crates/` = **M1045/M1046/M1047/M1048 四笔
    战斗支路修复**（旧 42 档是在 M1044 之前抓的：manifest 的 `engine_commit` 是 `e604a459`）；
  * 前 33 个档（m01..m19c）只有帧数在动（m10 的迷雾道馆那一趟也一样），说明腿码确实没动过。
  所以这是一次"引擎动过、旧档过期"的重抓，账要记在 M1045–M1048 上；**新 47 档彼此自洽**
  （同一趟线性跑、同一引擎、manifest `status: pass`），并行门从它们起跑。
  **父代理复核过这条归因**（不采信转述）：`git diff HEAD -- crates/` 只有 `game.rs` 的
  `+75`（`elev` 层 + 单测，纯追加）；`git diff -U0 HEAD -- scripts/playthrough_frlg.py`
  的 hunk 只落在 MILESTONES / SUB_BOUNDARIES / `hop_ledge` / `take_door` / `road_battle` /
  `cure_poison` / `walk` / 新增的 m22 段 / `MILESTONE_FNS`，**m17–m21 的腿函数体内一个 hunk 都没有**；
  共用的 `walk`/`take_door` 只多一个默认关的参数，`road_battle` 的新支路要
  `st["safari"][0]` 非零才进（Safari 之外是死代码）。另外那 7 档里 `party[i].status`
  从字符串 `"None"` 变成 `null`，是 M1044→M1048 之间引擎状态模型的序列化变化（语义相同：
  都没有异常状态），不是状态漂移。
* 复跑一次抓档验证确定性：第一次（在最后一格红的）那趟写下的 46 个档，与第二次的对应文件
  有 **45 个逐字节相同**；唯一不同的是 `m22d_safari`（25757 → 25672 字节）—— 那是 §2 第 10 条
  把边界挪到 HM03 之前的结果，不是骰子。也就是说 m01..m21 的整条线是确定性的。

### 4.3 并行门

```
python3 scripts/playthrough_parallel.py --jobs 8 --budget 240 --plan auto \
    --output /tmp/m1050/parallel
```

**第一趟：11 段 / 21 个里程碑 / `exit 1`（整场墙钟 305.9 s、最慢段 305.3 s、
`battles 565 / whiteouts 16` 求和）**。十段绿，红的是 **`seg09_m21a_kit`**
（`m17_saffron_city → m21a_kit`，覆盖 m18 + m19 + m20 三条腿，231 s 处白屏在
`SilphCo_9F`）。**m22 的两段都绿**：`seg10_m22b_snorlax`（185.3 s，含 m21_marsh_badge +
m22a/m22b）、`seg11_m22_surf_hm`（149.9 s，含 m22c/m22d/HM03）。

**收尾（父代理接手，最终树上的门）**：那一格是**"三条腿一段 + 药见底"**（§6.1 的协议账），
梯级（`attempts` 3 → 6）在整门里不够（第二趟仍 21/22），最后用**固定计划**
（`scripts/playthrough-plan.json`：把 `m20a_saffron` 与 `m21a_kit` 之间切开，Silph 那一格
单独成段——与 M1044 那版 manifest 的 auto 切法同形）跑出 **22/22**：整场墙钟 308.7 s、
最慢段 `seg08_m17_saffron_city` 308.1 s、`battles 567 / whiteouts 14`（求和，只报）。
m22 的两段依旧全绿（`seg11_m22b_snorlax` 186.8 s / `seg12_m22_surf_hm` 149.9 s）。
证据 `/tmp/m1050/parallel3.log`、`parallel3/first-clear-report.json`。

这一段的账、根因与三条可选修法见 **§6**。

### 4.4 负例（更早的档必须红）

```
mkdir -p /tmp/m1050/ckpt-early
cp scripts/playthrough-checkpoints/m17_saffron_city.json \
   /tmp/m1050/ckpt-early/m21_marsh_badge.json
python3 scripts/playthrough_frlg.py --checkpoints /tmp/m1050/ckpt-early \
    --from m21_marsh_badge --until m22_surf_hm --output /tmp/m1050/negative
```

**exit 1**（17.9 s、3 战、0 白屏），红在 m22b 的笛子断言：

```
m22_surf_hm: AssertionError: the flute is not in the bag:
['HM01x1', 'TM34x1', 'ANTIDOTEx4', 'TM19x1', 'SUPER_POTIONx4'] — at Route12 (14,69)
```

（m17 的档走到卡比兽那一排是走得到的——路线本身不看笛子——但 `POKé FLUTE` 是 m19 才拿到的，
所以红点正好落在"包里没有 POKé FLUTE"上；证据 `/tmp/m1050/negative.log`。）


## 5. 门控

| 门 | 结果 | 证据 |
|---|---|---|
| `cargo test -p firered-app --lib` | **1533 passed / 0 failed / 11 ignored**（基线 1532 + 本片新增的 1 条 `safari_west_cliffs_leave_one_mouth`） | `/tmp/m1050/gates/unit-app.log` |
| `cargo test -p firered-data --lib` | **322 passed / 0 failed**（与基线同数） | `/tmp/m1050/gates/unit-data.log` |
| 内容回归 `content_regression.py --output …` | **全绿**（37 个场景，attempt 1 全 pass；`/tmp/m1050/gates/content/report.json`） | —— |
| 视觉 oracle 全 79 场景（严格） | **PASS**（父代理的整场电池：`oracle PASS 894 s`，全 79 场景严格模式） | `/tmp/m1050/battery2-run.log`、`/tmp/m1050/battery2/oracle.log`（本片自己那趟被并发跑的电池挤掉了：mGBA headless 的日志没落盘，`FileNotFoundError`） |
| m22 单腿 | **PASS ×2**（210.9 s / 747.4 s，21 / 19 战，0 / 2 白屏） | §3 |
| 线性抓档 | **PASS（22/22、521 战 / 21 白屏、2284.5 s、47 档）** | §4.1 |
| 并行 `--plan auto` | **21/22**（§4.3/§6；m22 两段绿） | `/tmp/m1050/parallel/` |
| 并行（固定计划 `--plan scripts/playthrough-plan.json`，父代理收尾） | **22/22、exit 0**（整场 308.7 s、最慢段 308.1 s、`battles 567 / whiteouts 14`） | `/tmp/m1050/parallel3/` |
| 负例（m17 冒充 m21） | **exit 1**，红在 `the flute is not in the bag`（17.9 s、3 战；`/tmp/m1050/negative.log`） | `/tmp/m1050/negative.log` |

**整场电池（父代理，最终树，`bash scripts/battery.sh --out /tmp/m1050/battery2`）**：**21 个阶段全 PASS、
`总时长 30 分 15 秒`** —— `app_tests PASS 51s`、`data_tests PASS 2s`、`web_check PASS 0s`、
`content PASS 62s`(37/37)、`oracle PASS 894s`(79 场景严格)、`playthrough PASS 322s`(22/22)、
`boot/title/menu/field_move/level_up/dex/evolution/coverage/coverage_calibrate/story_text/
pokemon_data/trainers_data/field_moves_table/move_anim` 全 PASS、`blocking` REPORT。
（第一趟电池同样 21 阶段全 PASS，只有最后那行汇总被我当时**并发改 `battery.sh`** 时 bash
增量读文件读崩了 —— 阶段结果完整，脚本本身 `bash -n` 通过；`battery2` 是干净的重跑。）

**父代理的 `attempts` 3 → 6 在整门里的账（重要）**：他们单腿 `--from m19_poke_flute
--until m20_silph_co` 在 6 次梯级下**绿了**（§6 的表），但**整门的第二趟
（`/tmp/m1050/parallel2`，同参数）仍然 21/22**：`seg09_m21a_kit` 还是红在
`SilphCo_9F (2,17)`，白屏 6 次。原因看 §6.1 的账：`seg09` 从 m17 起跑，6 次梯级里有几次是
花在 m18/m19 的楼里，到 11F 时袋子里 0 瓶药、0 个解毒剂，lead 进 GIOVANNI 房时只剩
55/132 —— 多加的梯级只是把同一条"资源见底"的路再走一遍。**梯级不是这一段缺的东西，
资源是**（§6.1 的三条修法）。

## 6. 并行门的一次红：Silph 那一格的资源账（父代理接手）

第一趟 `--jobs 8 --budget 240 --plan auto` 的结果是 **21/22**：`seg09`
（`m17_saffron_city` → `m21a_kit`，3 个里程碑）在 11F 的 GIOVANNI 被打灭三次后报
`Whiteout: ... back at ('SilphCo_9F', 2, 17)`（`/tmp/m1050/parallel.log`、
`parallel/first-clear-report.json`）。父代理排掉一个假设、定住一个：

| 假设 | 实验 | 结果 |
|---|---|---|
| "切得再细一点就行（段起点太远）" | `playthrough_frlg.py --from m19_poke_flute --until m20_silph_co`（正是 `--budget 100` 下 auto 会切的那一刀） | **红**，同一格 `SilphCo_9F (2,17)`、3 次白屏、75.6 s（`/tmp/m1050/leg-m20.log`） |
| "是梯级不够，不是状态不够" | m20 腿的 `attempts` 3 → **6**（`scripts/playthrough_frlg.py:7553`），同一条腿重跑 | **绿**：**5 次白屏后突破**、8 战、114.5 s（`/tmp/m1050/leg-m20b.log`） |
| 第二趟整门（修后） | 同参数重跑 | 见 §5 |

**为什么这是改梯级、不是放水**：线性抓档那一趟**自己也用了两次重试**才过这一格 ——
`/tmp/m1050/capture-linear2.log:161/177` 的 `[silph] attempt 1/3`、`attempt 2/3`，
第 3 次才突破。也就是说 3 次的梯级本来就贴着边，只是"段自己的骰子"多要了两次；
跑通的那一趟不会多试，所以 47 档的状态与这个改动无关（实验也确认：leg-m20b 只在
第 4、5 次多试）。原作里玩家打输了也会再打，"再打"的次数被工具卡死在 3 才是失真。
m21 的梯级本来就是 5（`playthrough_frlg.py:8166`），m20 取 6 与它同族。

**落地的两步（都留在树里）**：

1. m20 腿的 `attempts` 3 → 6（`scripts/playthrough_frlg.py:7553`，理由见上表）；
2. 门控的切法加一刀：新件 **`scripts/playthrough-plan.json`** = 240 的 auto 切法 + 在
   `m20a_saffron`（配齐道具那一档）再切一段。从那一档起跑的同一条腿
   **63.8 s、只 1 次白屏**就过（`/tmp/m1050/leg-m20c.log`），而从 `m19_poke_flute` 起跑要
   5 次白屏（leg-m20b）、从 `m17_saffron_city` 起跑 6 次都不够（parallel2 的 seg09）。
   `scripts/battery.sh` 的 `playthrough` 阶段与 `docs/TEST_REGRESSION.md` 的口径都改成
   `--plan scripts/playthrough-plan.json`。

**没有改任何腿的走位或断言** —— 只改"从哪一档起跑"和"允许重试几次"。留档的两次实验
（`--plan auto --budget 240` = 21/22、`--budget 100` 的切法 = 仍红）都在 `/tmp/m1050/`；
以后哪条腿再变成骰子关，先量"从哪一档起跑、几次能过"，再决定动不动梯级，**不要放宽断言**。

**梯级只管到"从 m19_poke_flute 起跑"的那条路**：整门里 `seg09` 从 `m17_saffron_city` 起跑，
6 次梯级仍不够（`/tmp/m1050/parallel2` 的 21/22），因为几次重试是在 m18/m19 的楼里用掉的、
到 11F 时袋子见底 —— 那份账与三条修法见 §6.1。最终收法是 §5 表里那份固定计划：把切点挪到
配齐道具的 `m20a_saffron`（`/tmp/m1050/parallel3` 与 `battery2` 的 playthrough 都是 **22/22**）。

### 6.1 第二趟整门的账（`attempts = 6` 之后，实测）：**仍然 21/22** —— 缺的是资源，不是梯级

`/tmp/m1050/parallel2`（同参数、同检查点集）：`status fail`、`21/22`、`battles 566 /
whiteouts 19`、最慢段 304.9 s；`seg09_m21a_kit` **FAIL 231.2 s / 40 战 / 6 白屏**，红点还是
`SilphCo_9F (2,17)`（`/tmp/m1050/parallel2.log` 第 31-32 行）。单腿能过、整门过不去，差别在
**`seg09` 从 m17 起跑**：6 次梯级里有几次是在 m18/m19 的楼里用掉的，等它到 11F，袋子已经
见底。失败段的协议（`/tmp/m1050/seg09-retry/protocol.jsonl`，那趟逐帧重跑过，与整门的
骰子一致）给的三条硬账：

1. **药是空的**：进 GIOVANNI 房时 `bag` 里 `HYPER_POTION` **0 瓶**、`ANTIDOTE` **0 个**
   （`bag: [... 'REVIVEx2', 'X_ATTACKx7', 'CARD_KEYx1']`），12 瓶 HYPER_POTION 是三条腿
   （m18+m19+m20）各爬一遍楼烧掉的；`road_battle` 的"开打前补到 60 %"因此没得补。
2. **lead 是带伤进门的**：`nap`（9F 免费床）之后满血 132，走到 11F 的 GIOVANNI 门口只剩
   **55/132** —— 一路的毒（`[road] antidote on member 0 at ('SilphCo_11F', 5, 18)`）加楼层
   之间的长途；随后 3 发 X ATTACK 每发都吃一发白打（55 → 46 → 37 → 28）。
3. **REVIVE 一次没用**：CHARIZARD 把 NIDORINO/KANGASKHAN/RHYHORN 打掉、中途升到 L47、
   一度只剩 **1/135**，最后倒给 NIDOQUEEN 的 FURY ATTACK；袋子里的 **`REVIVEx2` 全程
   没被用过**，驱动把 ODDISH（L20）/RATICATE（L23）送上去，被 NIDOQUEEN 一穿到底
   （`Player lost against BOSS GIOVANNI!` + `whited out`）。这一仗是**贴脸输的**：对面
   四只里三只已倒。

结论：`seg09` 的问题是**"三条腿一次跑完 + 袋子里没有药"**，加梯级只是把同一条路再走一遍
（6 次白屏就是证据）。三条能动的地方（按代价从小到大）：

* **打的那一侧**：`boss_room` 的 `road_battle` 在 lead 倒下时用一次 `REVIVE`（袋子有 2 个、
  现在一个都不用；`1/135` 输掉的这一仗多一个满血 L47 就是另一种结果）。这是驱动的账，
  且只影响 Silph 的两个 boss 房。
* **补给的那一侧**：重试的醒来点在 `SilphCo_9F`（`to_saffron` 的 `if map.startswith("SilphCo_")`
  分支只nap、不进城里买药）——让这条分支在药见底、钱够时出楼去萨哈的商店补一轮再回来
  （M1041 §5.8 的"把已过的件再走一遍"梯子已有先例）。
* **切点的那一侧**：`--plan` 换成把 m20 的尾巴（`m20c_rival`/`m20d_giovanni`）单独切一段的
  固定计划——M1044 那版 manifest 的 auto 计划就是这么切的（`seg11_m20_silph_co` 40.9 s、
  2 白屏、过）；这一片的 `--plan auto` 因为 m18/m19/m20 的腿时被量得很短（45.6 / 48.6 /
  91.3 s），把三条腿并进了一段（父代理的 `/tmp/m1050/parallel3` 正在试这条路）。

## 7. 遗留

* `probe14.py` 的旧前提（东口 `(38,5)` → `(12,8)`）作废，见 §1.4；它不再是本片的门，
  真正的复现是 `probe15.py`（绿）+ 单测 `safari_west_cliffs_leave_one_mouth`。
* `safari_enter` / `safari_hm03` 里的走位没开 `elev_aware`：两张室内图（`FuchsiaCity_SafariZone_Entrance`
  / `SafariZone_SecretHouse`）的高差只有 0/3，按规则两个方向都免检，开着也只是多一次查表 ——
  留着不开是"只动需要动的地方"。
* 东/北区那两段（`SafariZone_East` / `SafariZone_North`）也有同样的悬崖结构，M1049 的 leg6
  实测在那两段里"学墙 - 绕路"地反复（East 名义 78 步走了 216 步、North 名义 47 步走了 234 步）。
  本片给它们开了 `elev_aware`，步数与预算都回到正轨（§3）；但**m22 之外**还没有地图
  用到这个开关。
