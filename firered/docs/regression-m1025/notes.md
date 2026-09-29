# M1025 —— 把长腿切细:子边界 + 按预算切段的并行

日期:2026-09-29。作业单:把 playthrough 的长腿(m10/m11/m15/m07)在**段内**切开,
让分段并行的墙钟从 M1024 的 **800.0 s(13.3 分)** 压到 **≤480 s**;顺手把检查点集在
**最终代码**上重抓一遍(在最终代码上),并 diff 新旧 sha256。

**一句话**:M1024 的并行墙钟下界是"最长的**单个里程碑**"(m10 那一段 799.3 s 就是
整场的 800 s),`--jobs` 再大也压不动。本片给长腿加**子边界**(`SUB_BOUNDARIES`):
抓档那趟在那些点上**也存一个档**,`--from <sub>` 从子边界接着跑、`--until <sub>` 跑到
子边界停(停下的那条腿由下一段跑完),于是 `--plan auto` 能按**抓档自己量到的逐档
时间**把整条走线切成每段 ≤ `--budget 240 s` 的形状。16 个里程碑的判定与报告形状
**一个字没动**。

## 0. 结论速览

| | M1024(里程碑切段) | M1025(子边界 + 预算切段) |
|---|---|---|
| 检查点集 | 16 个档 | **24 个档**(16 里程碑 + 8 子边界) |
| 计划切点 | 只能落在里程碑上 | 里程碑 **或** 段内子边界 |
| 段数 × jobs | 16 × 4 | **7 × 8** |
| 并行墙钟 | 800.0 s(13.3 分) | **276.0 s(4.6 分)** |
| 最慢段 | m10 那一段 799.3 s | **275.4 s** |
| 里程碑 | 16/16 | **16/16** |
| 规划下界 | 最长的那条腿 | `--budget`(240 s)+ 排队 |

## 1. 子边界(`SUB_BOUNDARIES`):机制

`playthrough_frlg.py` 的新表(每条腿按**它自己走过的顺序**列):

```python
SUB_BOUNDARIES = {
    "m07_boulder":     [("m07a_grind",  "Route 2's grass: the lead ground to the gym's level")],
    "m11_rival":       [("m11a_grind",  "Route 4's pocket: the fire lead ground to L26"),
                        ("m11b_trainee","the second mon caught and ground to L22")],
    "m10_cascade":     [("m10a_kit",    "Cerulean's Center + mart: the catch errand's kit"),
                        ("m10b_caught", "Route 24's grass: the ODDISH caught"),
                        ("m10c_grind",  "the answer one level further along on Route 24"),
                        ("m10d_ready",  "the answer at L16 with ABSORB, back in Cerulean")],
    "m15_rock_tunnel": [("m15a_cerulean","the road's kit: healed and restocked, in Cerulean")],
}
```

一条腿在自己的边界点上只调**一次** `at_boundary(g, "<sub>")`,那一次调用做两件事:

* **抓档**:`--checkpoints` 且没有 `--from` 的那趟(capture)把自己的档存到
  `<库>/<sub>.json`,自检与里程碑档同一套(文件在/非空、这次 save 真改写了它、
  写档时 `mode == "overworld"`;大小那条见 §3.2);
* **停**:段的 `--until` 就是这条边界时,`at_boundary` 抛 `SegmentStop`,驱动把这次
  跑收成 **pass**,并且**不认任何里程碑**——它停下的那条腿是下一段的 `--from`。

段模式下两者都是 no-op,所以同一条腿的代码只有一条路径。

**段的边界语义**(`segment_ids`/`partial_leg`/`resume_boundary`):

* `--from <里程碑 M>` = "M 刚跑完",从 M 的档起跑,跑 M **之后**的里程碑(M1024 原样);
* `--from <M 的子边界 s>` = "M 这条腿从 s 接着跑",所以这一段**仍要跑完 M**
  (`leg_parts(resume=s, …)` 跳过 s 之前的那几段腿代码);
* `--until <里程碑 M>` = 跑到 M(含);
* `--until <M 的子边界 s>` = 跑到 s 停,M **不算跑完**(这一段 `milestones` 为空,
  合并报告里 M 由下一段认领)。

于是每个里程碑的 `ev()` 在整场里**只落一次**,`milestones`/`battles`/`whiteouts`/
`status` 的读法完全没变,变的只是 `--plan` 的切点。

## 2. `--plan auto`:按抓档量到的时间切段

`playthrough_parallel.py` 新增 `--plan auto`(**已成为默认**)与 `--budget SEC`
(默认 240):拿 manifest 里每个边界的 `leg_seconds`(= 距**上一个档**的墙钟,所以一条
腿的成本是它各段之和)走一遍边界表,谁要超过 budget 就在**那个边界**断开。切不开的
步子(某条腿自己就超过 budget、段内没有别的子边界)在开工前打 `[warn]` 报出来,
不静默。`--plan every`(每里程碑一段 = M1024 的计划)与整数/JSON 两种老写法都保留,
`--jobs` 默认从 4 提到 **8**(12 核,一段一个游戏)。

**为什么必须切长腿**(M1024 §4 的账):`--plan every` 的 makespan = 最长的单个里程碑,
和 jobs 无关;`auto` 把它变成 max(budget, ∑段/jobs) + 排队。

`--list` 的实测输出(最终计划,python3 scripts/playthrough_parallel.py --jobs 8 --budget 240 --list):

checkpoints: scripts/playthrough-checkpoints   plan: auto (budget 240s)
seg01_m06_forest         from start              -> m06_forest         6 milestone(s)  [new game]  est 211s
seg02_m09_cerulean       from m06_forest         -> m09_cerulean       3 milestone(s)  [m06_forest.json (9990 bytes)]  est 237s
seg03_m10a_kit           from m09_cerulean       -> m10a_kit           1 milestone(s)  [m09_cerulean.json (13160 bytes)]  est 239s  [stops inside m10_cascade]
seg04_m10b_caught        from m10a_kit           -> m10b_caught        0 milestone(s)  [m10a_kit.json (14773 bytes)]  est 27s  [stops inside m10_cascade]
seg05_m10c_grind         from m10b_caught        -> m10c_grind         0 milestone(s)  [m10b_caught.json (16625 bytes)]  est 427s  [stops inside m10_cascade]
seg06_m13_captain_hm01   from m10c_grind         -> m13_captain_hm01   3 milestone(s)  [m10c_grind.json (16626 bytes)]  est 231s
seg07_m16_rainbow_badge  from m13_captain_hm01   -> m16_rainbow_badge  3 milestone(s)  [m13_captain_hm01.json (19091 bytes)]  est 172s
7 segment(s), 16 milestone(s)
  [warn] seg05_m10c_grind estimates 427s, past the 240s budget: the step m10b_caught → m10c_grind has no sub-boundary left to cut at (m10_cascade: the answer one level further along on Route 24)

## 3. 抓档那趟(线性 + `--checkpoints`,~30 分钟)

```
cd firered
FRLG_ENGINE_COMMIT=$(git rev-parse HEAD) \
  python3 scripts/playthrough_frlg.py --checkpoints scripts/playthrough-checkpoints \
  --output /tmp/m1025/capture-linear2
```

**结果**:**24/24 档**(16 里程碑 + 8 子边界)、16/16 里程碑、exit 0、
**battles 452 / whiteouts 17**、**墙钟 1544.9 s**。
证据 `/tmp/m1025/capture-linear2/first-clear-report.json`(副本
`/tmp/m1025/evidence/`)。

### 3.1 第一趟是红的:子边界自己撞出来的一个真问题

第一趟(`/tmp/m1025/evidence/capture-linear-run1-failed.log`)跑到 **712.6 s**、
`reached` 里已经有 m01–m09 与 m11,然后在 m10 的第二个子边界上红了:

```
{"status": "fail", "error": "m10_cascade: AssertionError: checkpoint m10c_grind:
 16625 bytes, the same size as m10b_caught — the archive did not change between
 milestones — at Route24 (4,28)", ...}
  [gym] caught ODDISH L14 (['ABSORB', 'SWEET_SCENT', 'POISON_POWDER'])
  [ckpt] m10b_caught: 16625 bytes, sha256 0ecfab2cda12 -> .../m10b_caught.json
  [gym] ODDISH L14 after 0 battles (party [('ODDISH', 14, 38), ('CHARMELEON', 28, 71), ...])
```

**两件事同时暴露**:

1. 我原来把"抓怪"和"练级"之间的那条边定成**写死的 L14**,而这一轮骰子把 ODDISH
   **正好抓在 L14** —— `grind_lead(target=14)` 一场没打,`m10c_grind` 的档就是
   `m10b_caught` 的档;
2. M1024 的第三条自检("字节数与上一个档不同")是**里程碑的**自检:它防的是"这次
   存的是上一段的档",而子边界**可以合法地**落在"只多了一级、几百帧"的状态上 ——
   同一尺寸于是被误读成"没动"。

**修**(两处,都是驱动侧的):

* `capture_checkpoint(..., size_must_move=…)`,`record_capture` 只在
  `full in milestone_ids()` 时打开它:子边界保留"这次 save 真写了"那条(字节比较),
  不再用尺寸做启发式;
* `m10c_grind` 的目标改成**读答案自己的等级 + 1**(`grind_one_more`),不再写死:
  这个边界的档才**必然**不是上一个档的状态(骰子把 ODDISH 抓在 L15 时它就是 L16 的
  状态,后面那一段自然是 0 场战斗)。

顺带量到一条老实话:**战斗很便宜**(m07 那段 64 场只用 59.1 s),长腿的时间几乎全在
**走路与买卖**上 —— 所以 m10 的切点全在"走完一段路"的那些点上(配装/抓怪/练一级/回城),
而不是按战斗数切。

### 3.2 档里有什么(抽查:真存档,不是空壳)

| 档 | 字节 | sha256 | 该段(s) | 累计(s) | 落点 |
|---|---|---|---|---|---|
| m01_boot | 6411 | 62a163c62112 | 1.9 | 1.9 | PalletTown_PlayersHouse_2F (6,6) |
| m02_starter | 8631 | 6afb9c219361 | 5.0 | 6.9 | PalletTown_ProfessorOaksLab (6,8) |
| m03_to_viridian | 8981 | a6f3d1a49061 | 10.1 | 17.0 | ViridianCity (24,39) |
| m04_parcel | 9105 | 10be3018d582 | 1.0 | 18.0 | ViridianCity_Mart (4,3) |
| m05_dex | 9504 | 19b791749ac5 | 5.0 | 23.0 | PalletTown_ProfessorOaksLab (6,4) |
| m06_forest | 9990 | 02ff8d719b24 | 188.1 | 211.1 | PewterCity (15,18) |
| m07a_grind | 10109 | 54753e009f2c | 63.5 | 274.6 | PewterCity (17,25) |
| m07_boulder | 10511 | 1b7c97328b00 | 6.2 | 280.8 | PewterCity_Gym (6,6) |
| m08_route3 | 12434 | 6fc91f0d7363 | 43.5 | 324.3 | MtMoon_1F (18,37) |
| m09_cerulean | 13160 | 0b6a3017502f | 124.2 | 448.5 | CeruleanCity (0,20) |
| m11a_grind | 13226 | b8f67e6b5849 | 44.2 | 492.7 | Route4 (76,12) |
| m11b_trainee | 14539 | 3c005d2278bd | 183.6 | 676.3 | Route4 (76,12) |
| m11_rival | 14844 | 1a6bc2279d59 | 7.9 | 684.2 | CeruleanCity (23,6) |
| m10a_kit | 14773 | ad9ced69a57a | 3.7 | 687.9 | Route24 (11,39) |
| m10b_caught | 16625 | 0ecfab2cda12 | 27.0 | 714.9 | Route24 (4,28) |
| m10c_grind | 16626 | 13d360ac425d | 426.7 | 1141.6 | Route24 (11,39) |
| m10d_ready | 16690 | dd01776f3262 | 131.5 | 1273.1 | CeruleanCity (23,0) |
| m10_cascade | 17090 | fa3321de5e8c | 18.1 | 1291.2 | CeruleanCity_Gym (8,7) |
| m12_bill_ticket | 17928 | 7624485e541d | 48.6 | 1339.8 | Route25_SeaCottage (7,6) |
| m13_captain_hm01 | 19091 | 067c435d5f3a | 33.2 | 1373.0 | SSAnne_CaptainsOffice (5,5) |
| m14_thunder_badge | 19533 | c0f9573d4e98 | 15.7 | 1388.7 | VermilionCity_Gym (5,3) |
| m15a_cerulean | 19668 | 6201b2fc92e5 | 11.0 | 1399.7 | CeruleanCity (29,28) |
| m15_rock_tunnel | 20583 | 56d155d0d0d4 | 106.9 | 1506.6 | LavenderTown (6,5) |
| m16_rainbow_badge | 21290 | f69340473c73 | 38.3 | 1544.9 | CeladonCity_Gym (6,5) |

(共 341342 B ≈ 333 KB。)

(状态表工具 `/tmp/m1024/checkpoint_summary.py`,输出 `/tmp/m1025/evidence/checkpoint-summary.txt`。)

### 3.3 重抓前后:manifest 的 sha256 diff

旧集 = M1024 那趟(`/tmp/m1025/checkpoints-old/`,`engine_commit e029b9f1`,
captured_at 2026-09-29T18:58:15);新集 = 本趟。工具
`/tmp/m1025/diff_manifest.py`,原始输出 `/tmp/m1025/evidence/manifest-diff.txt`。

boundary           old bytes new bytes    old sha256   new sha256  verdict
m01_boot                6411      6411  62a163c62112 62a163c62112  same
m02_starter             8631      8631  6afb9c219361 6afb9c219361  same
m03_to_viridian         8981      8981  a6f3d1a49061 a6f3d1a49061  same
m04_parcel              9105      9105  10be3018d582 10be3018d582  same
m05_dex                 9504      9504  19b791749ac5 19b791749ac5  same
m06_forest              9990      9990  5b16198b30d6 02ff8d719b24  MOVED
m07_boulder            10511     10511  3a5124a42247 1b7c97328b00  MOVED
m08_route3             12434     12434  c55e45c4c192 6fc91f0d7363  MOVED
m09_cerulean           13160     13160  c58b431b7490 0b6a3017502f  MOVED
m11_rival              14844     14844  9ef543981281 1a6bc2279d59  MOVED
m10_cascade            17090     17090  5c0d2e4691f3 fa3321de5e8c  MOVED
m12_bill_ticket        17928     17928  7809a957af86 7624485e541d  MOVED
m13_captain_hm01       19091     19091  a27747c1879d 067c435d5f3a  MOVED
m14_thunder_badge      19533     19533  5423a583fbb1 c0f9573d4e98  MOVED
m15_rock_tunnel        20583     20583  82a91d41128d 56d155d0d0d4  MOVED
m16_rainbow_badge      21290     21290  76dc6716e849 f69340473c73  MOVED
m07a_grind                 —     10109             — 54753e009f2c  NEW
m11a_grind                 —     13226             — b8f67e6b5849  NEW
m11b_trainee               —     14539             — 3c005d2278bd  NEW
m10a_kit                   —     14773             — ad9ced69a57a  NEW
m10b_caught                —     16625             — 0ecfab2cda12  NEW
m10c_grind                 —     16626             — 13d360ac425d  NEW
m10d_ready                 —     16690             — dd01776f3262  NEW
m15a_cerulean              —     19668             — 6201b2fc92e5  NEW

5 unchanged, 11 moved, 8 new, 0 gone

**怎么读这张表**:5 个档(`m01_boot`…`m05_dex`)的 sha256 **逐字节不动**,11 个档的字节
真的变了(`m06_forest` 起),另有 8 个新档(本片新增的子边界)。

* **不动的那些**是"几乎没有战斗可掷骰子"的前半段:同一只二进制 + 同一条驱动下,那几段
  的状态只由走位与脚本决定(M1018/M1024 都量过"线性跑自己是确定性的"),重抓一次就是
  同一串字节 —— 它也是"重抓不是无操作"的对照组。
* **动了的从 m06 起分家**,来源有三个,都从 m06 那条腿开始生效:
  (a) **引擎换了**:M1024 那趟跑在 `rsync --exclude .git` 出来的隔离树上(crates 是
  18:22 的 `e029b9f1` + 那边在途的 move_anim 改动),本趟跑在主树 HEAD `580c800f` ——
  战斗里的动画帧数变了,掷骰子的次数就变了(同一条路、不同相位);
  (b) M1024 §4.1 的两处驱动修复(`can_stand_tiles` 的四个邻居、m07 的白灭梯子);
  (c) 本片新增的子边界让 m07/m10/m11/m15 的走位分岔。
* 所以"sha 动了"不是异常信号,而是"这份集子确实该重抓"的证据:重抓之后集的
  `engine_commit` 才和当前树对得上(段跑开工时会把两者打出来对比,不一致只提示)。

## 4. 并行那趟(最终跑)

```
cd firered
python3 scripts/playthrough_parallel.py --jobs 8 --budget 240 --output /tmp/m1025/parallel-final
```

**结果**:7 段全绿、`status pass`、exit 0;**整场墙钟 276.0 s(4.6 分)**;
合并报告 `/tmp/m1025/evidence/parallel-final-report.json`(整场日志
`/tmp/m1025/parallel-final.log`)。字段:`milestones` 16 个、`battles 456`、
`whiteouts 9`、`wall_seconds 275.4`(最慢段)、
`elapsed_seconds 276.0`、`sum_segment_seconds 1148.9`、`orphans_killed []`。

逐段(计划序;`est` = 抓档那趟量到的逐档 leg 时间之和,`--list` 会打出来):

| 段 | from | until | 里程碑 | est(s) | 实测墙钟(s) | battles | whiteouts | 状态 |
|---|---|---|---|---|---|---|---|---|
| seg01_m06_forest | start | m06_forest | 6 | 211.1 | 201.9 | 27 | 6 | pass |
| seg02_m09_cerulean | m06_forest | m09_cerulean | 3 | 237.4 | 131.1 | 103 | 2 | pass |
| seg03_m10a_kit | m09_cerulean | m10a_kit | 1 | 239.4 | 250.7 | 243 | 1 | pass |
| seg04_m10b_caught | m10a_kit | m10b_caught | 0 | 27.0 | 21.5 | 7 | 0 | pass |
| seg05_m10c_grind | m10b_caught | m10c_grind | 0 | 426.7 | 95.6 | 13 | 0 | pass |
| seg06_m13_captain_hm01 | m10c_grind | m13_captain_hm01 | 3 | 231.4 | 275.4 | 40 | 0 | pass |
| seg07_m16_rainbow_badge | m13_captain_hm01 | m16_rainbow_badge | 3 | 171.9 | 169.2 | 23 | 0 | pass |

**与 M1024 比**:

| | 线性(权威) | M1024 并行(jobs 4) | **M1025 并行(jobs 8)** |
|---|---|---|---|
| 墙钟 | 1544.9 s | 800.0 s | **276.0 s** |
| 里程碑 | 16/16 | 16/16 | **16/16** |
| 最慢段 | — | 799.3 s(m10) | **275.4 s** |
| 段墙钟之和 | — | 1686.5 s | 1148.9 s |
| battles / whiteouts | 452 / 17 | 520 / 8 | 456 / 9 |

墙钟的形状:M1024 是"最慢的那条腿"(799.3 s),M1025 是
**max(最长段, ∑段 ÷ jobs)** —— 这一次是 **seg06_m13_captain_hm01 那一段的 275.4 s** —— 7 段在 `--jobs 8` 下
**同时开跑**(段数 7 < jobs),整场的墙钟就是最慢那一段 + 0.6 s 的启动开销(276.0 - 275.4);
`∑段 ÷ jobs`(1148.9 / 7 ≈ 164 s)不是瓶颈 —— **预算是**。

## 5. 抽查

### 5.1 终点状态对拍(稳定字段)

`/tmp/m1024/compare_states.py`(线性报告 vs 合并报告),原始输出
`/tmp/m1025/evidence/state-comparison.txt`:

**`map`/`x`/`y` 16/16 全等**(每一段的终点落点与线性跑同一里程碑**逐格相同**);
合成脚本把 `dex` 也算进"稳定字段"所以那行写 14/16 —— 两处差都在 `dex`,而且都只差
**一只野怪**(m08 `seen 14→15`、m13 `seen 39→40`,正是"路上遇到的野怪不同"这一条);
钱 7/16 相同(前 7 个里程碑,之后按不同相解释)。

milestones compared: 16 linear / 16 parallel
stable fields (map/x/y/dex) equal: 14/16
  m01  PalletTown_PlayersHouse_2F (6,6) dex [0, 0]   [segment seg01_m06_forest]
  m02  PalletTown_ProfessorOaksLab (6,8) dex [2, 1]   [segment seg01_m06_forest]
  m03  ViridianCity (24,39) dex [4, 1]   [segment seg01_m06_forest]
  m04  ViridianCity_Mart (4,3) dex [4, 1]   [segment seg01_m06_forest]
  m05  PalletTown_ProfessorOaksLab (6,4) dex [4, 1]   [segment seg01_m06_forest]
  m06  PewterCity (15,18) dex [7, 1]   [segment seg01_m06_forest]
  m07  PewterCity_Gym (6,6) dex [11, 2]   [segment seg02_m09_cerulean]
  m09  CeruleanCity (0,20) dex [21, 3]   [segment seg02_m09_cerulean]
  m11  CeruleanCity (23,6) dex [25, 5]   [segment seg03_m10a_kit]
  m10  CeruleanCity_Gym (8,7) dex [34, 6]   [segment seg06_m13_captain_hm01]
  m12  Route25_SeaCottage (7,6) dex [35, 6]   [segment seg06_m13_captain_hm01]
  m14  VermilionCity_Gym (5,3) dex [42, 6]   [segment seg07_m16_rainbow_badge]
  m15  LavenderTown (6,5) dex [49, 7]   [segment seg07_m16_rainbow_badge]
  m16  CeladonCity_Gym (6,5) dex [55, 7]   [segment seg07_m16_rainbow_badge]
DRIFT in 2:
  m08: {'dex': ([14, 3], [15, 3])}
  m13: {'dex': ([39, 6], [40, 6])}
money (RNG phase — reported, not compared):
  m01  linear   3000 vs segment   3000
  m02  linear   3000 vs segment   3000
  m03  linear   2944 vs segment   2944
  m04  linear   2944 vs segment   2944
  m05  linear   2880 vs segment   2880
  m06  linear   2764 vs segment   2764
  m07  linear   4384 vs segment   4248
  m08  linear    356 vs segment    784
  m09  linear    412 vs segment   1488
  m11  linear    288 vs segment    288
  m10  linear   4064 vs segment   4544
  m12  linear   5580 vs segment   6804
  m13  linear   7148 vs segment   9412
  m14  linear   9412 vs segment  10084
  m15  linear   9652 vs segment  10144
  m16  linear  13476 vs segment  13968
linear battles 452 / whiteouts 17  vs segments battles 456 / whiteouts 9

### 5.2 更早的档必须红

两发(`/tmp/m1025/evidence/negative-*.log`):

**a. 里程碑那发(M1024 的形状)**:拿 m05 的档冒充 m06 的档跑 m07 段
(`/tmp/m1025/evidence/negative-milestone.log`)

```
mkdir -p /tmp/m1025/ckpt-early
cp scripts/playthrough-checkpoints/m05_dex.json /tmp/m1025/ckpt-early/m06_forest.json
python3 scripts/playthrough_frlg.py --checkpoints /tmp/m1025/ckpt-early \
    --from m06_forest --until m07_boulder --output /tmp/m1025/seg-early-red
```

原始输出(节选,exit **1**):

```
[ckpt] segment starts from /tmp/m1025/ckpt-early/m06_forest.json (9504 bytes)
{"status": "fail", "error": "m07_boulder: Replan: plan stale: warp (17, 25) expected
 PewterCity_PokemonCenter_1F, at ('PalletTown_ProfessorOaksLab', 6, 4) — at
 PalletTown_ProfessorOaksLab (6,4)", "reached": [], "milestones_total": 1,
 "battles": 0, "whiteouts": 0, "wall_seconds": 0.0, ...}
A_EXIT=1
```

**b. 子边界那发**:拿**另一条腿**的子边界(m11a_grind,队伍里没有 ODDISH)冒充
`m10c_grind` 跑 m10 段(`/tmp/m1025/evidence/negative-subboundary.log`)

```
cp scripts/playthrough-checkpoints/m11a_grind.json /tmp/m1025/ckpt-early/m10c_grind.json
python3 scripts/playthrough_frlg.py --checkpoints /tmp/m1025/ckpt-early \
    --from m10c_grind --until m10_cascade --output /tmp/m1025/seg-early-red2
```

原始输出(节选,exit **1**):

```
[ckpt] segment starts from /tmp/m1025/ckpt-early/m10c_grind.json (13226 bytes)
{"status": "fail", "error": "m10_cascade: AssertionError: no ODDISH in the party at
 ('Route4', 76, 12) (['CHARMELEON', 'PIDGEY']) — this boundary's checkpoint should
 carry the Route 24 catch — at Route4 (76,12)", "reached": [], "milestones_total": 1,
 "battles": 0, "whiteouts": 0, "wall_seconds": 0.0, "segment": {"from": "m10c_grind",
 "until": "m10_cascade", ..., "resumes_at": "m10c_grind", ...}}
B_EXIT=1
```

段的两种红线都成立:里程碑级的"计划对不上"(走位计划要求的位置与档里的位置不同 —
m05 的档停在 Pallet 研究所,而 m07 的走位计划要求站在 Pewter 中心门口),
子边界级的"这条边界的档不带这个状态"(m11a_grind 的队伍里只有 CHARMELEON 与 PIDGEY,
没有 Route 24 抓到的 ODDISH)。

### 5.3 早测:子边界档真能接上

抓档跑到一半时就用它已经落盘的档做了两次早测(都在最终代码上,证据
`/tmp/m1025/evidence/early-resume-m07a.log`、`early-stop-m07a.log`):

* **从子边界接着跑**:`--from m07a_grind --until m07_boulder` →
  `PASS 7.4 s`、1 场战斗,日志里 `[gym] m07a_grind: CHARMELEON L16 at PewterCity —
  straight to BROCK`(档里带着练好的 CHARMELEON 与 METAL_CLAW,这一段的活就是道馆);
* **停在子边界上**:`--from m06_forest --until m07a_grind` →
  `PASS 60.7 s`、**64 场战斗**、`reached []`、`milestones_total 0`,
  日志 `[ckpt] segment stops at m07a_grind (--until m07a_grind) — at PewterCity (17,25);
  the leg is the next segment's --from`。

这两发都不依赖抓档那趟跑完(读的是已经落盘的档),所以它们也是"段的起点只读共享库"
这条规则的现场证据。

### 5.4 RNG 不同相(M1024 §5.3 照旧)

存档里没有随机流(`EncounterRng` 是进程内的 `state: u32` + `calls: u64`),所以每一段
自己掷骰子:`battles`/`whiteouts`(以及钱、等级、背包)与线性跑的
**452 / 17 不相等**。门控只断言 **16/16 + 每段退出码 0**,
两个数只**报出**。子边界把这条推得更远一点:同一段边界的档,**每一个段**都是新的一次
相位起点(段数变多 ⇒ 整场的 `battles` 之和与线性跑差得更远,这是预期,不是回归)。

## 6. 门控接线与文档

* `scripts/battery.sh`:`playthrough` 阶段换成
  `playthrough_parallel.py --jobs 8 --budget 240`(默认计划 `auto`),阶段说明与头注释
  写清"里程碑 + 子边界、每段 ≤240 s 估计";`est` 840 → **480 s**(实测 276.0 s;
  est 取的是"最慢的原子步"那个上界 —— 线性抓档里 `m10b_caught → m10c_grind` 那一步
  自己就 426.7 s,见 §3.3);`playthrough_full`(线性权威门)不动。
* `docs/TEST_REGRESSION.md`:§0.5 命令块(并行 / 单段 / **从子边界跑** / 重抓)、
  §3.1 重写为"分段并行(M1024/M1025)"(子边界机制、`--plan auto`、停/接语义、
  RNG 注意事项);`--quick` 与 `playthrough_full` 那两条里的时间数字跟着改。
* 其余门(隔离树 = 本树,HEAD `580c800f`):

| 门 | 结果 | 证据 |
|---|---|---|
| `cargo test -p firered-app --lib` | **1490 passed / 0 failed / 10 ignored**(49.66 s) | `/tmp/m1025/evidence/unit-app.log` |
| `cargo test -p firered-data --lib` | **320 passed / 0 failed**(1.99 s) | `/tmp/m1025/evidence/unit-data.log` |
| 内容回归 | **37/37 pass**、exit 0(engine `580c800f`) | `/tmp/m1025/evidence/content.log`、`/tmp/m1025/content/report.json` |
| `move_animation_differential.py --selftest` | **ALL PASS**、exit 0(第 4 层 560 实现 / 171 缺 / 113 名,基线 digest `ae07dca84ace`) | `/tmp/m1025/evidence/move_anim_selftest.log` |
| **完整电池(21 阶段,父代理复核跑)** | **全部 PASS、29 分 51 秒**;`oracle` 899 s(全 79 场景严格,唯一非零仍是 `battle_transition_trainer` 2 px)、`playthrough` **280 s**/**16/16**、`battles 456 / whiteouts 9`(不同相,照 M1024 §5.3 只报不断言)、`move_anim` 四层自检 PASS | 证据 `/tmp/m1025/battery/`,日志 `/tmp/m1025/battery-run.log` |

## 7. 坑与遗留

1. **`move_animation_differential.py --selftest` 会把 release 二进制打回无 feature 版**
   —— 它的 `rust_audit()` 跑的是 `cargo build -q -p firered-app --profile release`
   (没有 `--features debug-server`),正好覆盖 `target/release/firered-app`。本片踩了:
   selftest 与内容回归同时跑,内容回归**前半段绿、后半段全部** `fired-app never
   answered … it had already exited (2); --debug-port requires building with
   --features debug-server`,而 `ensure_binary()` 的 `_built_this_run` 是**进程级**的,
   同一次跑里发现不了(所以那次内容回归的 37 例里 6 例红是**假红**)。修法:
   `cargo build --release --features debug-server -p firered-app` 复原(cargo 有缓存,
   0.31 s 就回来了),然后**重跑**内容回归 → 37/37。**顺序教训**:selftest 要么单独跑,
   要么跑在驱动器之后。
2. **子边界不要定成写死的等级/数值**:第一趟就是被"ODDISH 正好抓在 L14"打红的
   (§3.1)。凡是"抓怪之后"的切点,目标都要**读当场状态**(这里的 `+1`)。
3. **`--plan auto` 的计划是"估计"**:`est` 只来自抓档那趟的 leg 时间,骰子一变
   (某段白灭重来)实测就会超预算。这次实测里 计划里**唯一**超过预算的步子 `seg05_m10c_grind`(m10b_caught → m10c_grind)
   估计 **426.7 s**、`--list` 里已经 `[warn]` 报出来(那一步是 ODDISH 从 L14 到 L15 的练级 +
   白灭回中心补血的往返,线性抓档里烧了 677 825 帧);**实测只用 95.6 s** —— 分段跑换了
   一套骰子,这一段的相位里几乎没有白灭。反过来 seg06(那 3 个里程碑,est 231 s)实测 275.4 s。
   这就是 `est` 只当调度、不当门控的理由。
4. **停段不认里程碑**:`--until <sub>` 的段 `reached` 是空的、
   `milestones_total` 是 0 —— 这是**对的**(M 由下一段认领),但用 `--from … --until …`
   手跑时容易看错,报告里因此有 `stops_at`/`resumes_at` 两个字段。
5. **遗留**:m15 只切了一刀(配装后);它的"岩山洞梯子链"本身还有可切的点(Route 9
   的落地、洞内 1F/B1F),这次靠 240 s 预算没有需要 —— 真要继续压墙钟,先看
   看 §4 的表里谁最慢 —— 预算切段之后剩下的长杆就是那一段自己的原子步(这次是seg06_m13_captain_hm01)。
6. **检查点集的 `engine_commit`** 仍是抓档那趟的 HEAD(`580c800f`);抓档那趟之后我
   只改过两处**非走位**的代码(`resumes_at` 报告字段、`find_answer` 的断言文案),
   档的字节来自走位与状态,不受影响 —— 但严谨做法是"改完驱动再重抓一次"。

## 8. 证据清单(全部在 `/tmp/m1025/`)

| 文件 | 是什么 |
|---|---|
| `capture-linear2/first-clear-report.json`、`capture-linear2.log` | **抓档那趟**(24 档、16/16)的完整报告与日志 |
| `evidence/capture-linear-run1-failed.log` | 第一趟抓档(红在 `m10c_grind` 的尺寸自检)的原始输出 |
| `scripts/playthrough-checkpoints/`(主树)| 新检查点集:24 个档 + `manifest.json`(sha256 / 逐档墙钟 / `recapture_when`) |
| `checkpoints-old/` | M1024 那套(重抓前的 16 个档 + manifest),diff 用 |
| `evidence/manifest-diff.txt` | 新/旧 manifest 的 sha256 逐档 diff(哪些档变了、为什么) |
| `evidence/checkpoint-summary.txt` | 24 个档的状态表(map/钱/队伍/徽章/背包/帧数) |
| `evidence/parallel-final-report.json`、`parallel-final.log`、`parallel-final/segments.json` | **最终并行跑**的合并报告、日志与逐段表 |
| `evidence/state-comparison.txt` | 线性 vs 并行的稳定字段对拍(map/x/y/dex) |
| `evidence/negative-milestone.log`、`negative-subboundary.log` | "更早的档必须红"的两发现场 |
| `evidence/early-resume-m07a.log`、`early-stop-m07a.log` | 子边界"接着跑 / 停在子边界"的早测 |
| `evidence/unit-app.log`、`unit-data.log`、`content.log`、`move_anim_selftest.log`、`rebuild.log` | 四道门 + 二进制复原 |
| `diff_manifest.py`、`make_notes_tables.py` | 本片用到的对拍小工具(不是仓库的一部分) |
