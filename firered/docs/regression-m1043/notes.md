# M1043 —— 连续游玩 m20：西尔佛公司（Card Key → 7F 对手 → 11F Giovanni）

日期：2026-09-30。仓库 HEAD `7efcae4c`（M1042 已提交，工作树干净）。作业单：用户点名第 3 条
（*把连续游玩延伸下去*）的下一格，接 m19（结束时玩家在**紫堇镇中心门口 (6,5)**，拿着
POKé FLUTE + SILPH SCOPE）。

**一句话**：新增 **m20（`m20_silph_co`）+ 4 个子边界**（`m20a_saffron` / `m20b_cardkey` /
`m20c_rival` / `m20d_giovanni`），把"紫堇 → 8 号路 → 城门房 → 萨哈市（中心 + 商店）→ 西尔佛
1F..11F（Card Key、3F 门、7F 对手、11F 门、Giovanni、社长的 MASTER BALL）→ 出楼（街上火箭队
消失、市民回来）"整条链写进驱动器，并把**楼里的走位全部离线量清**（§1、§3）。
**状态：绿**。第一版（M1043 前半）红在 7F 对手的 BLASTOISE L40 上，§4 是那条红线的逐回合账
与三条出口；**§8 是红转绿的完整记录**：出口 ①（彩虹百货 5F 的 **X ATTACK**，实测端口在战斗里
真的会叠攻击）+ 出口 ③（`road_battle` 只在**队长**身上喝药）+ 第四件（**GUARD_SPEC**：挡住
FEATHERDANCE 的减攻）+ 9F 的免费床（含它自己的 Door2）+ 出楼那一步（1F 的箭垫）。两次单腿
**PASS（71.7 s / 71.6 s，8 战 / 1 白屏，落点与包尾逐字段相同）**；抓档 **38 档**、并行 **20/20**
见 §3。

## 1. 这一段的分支点与配方（全部离线量过）

### 1.0 起点（m19 末态）

玩家在紫堇镇中心门口 (6,5)；队伍 CHARIZARD **L44（126 血）** + ODDISH 20 / RATICATE 23 /
PIDGEY 13；包里 `POTION` **一瓶也没有**（m19 的尾巴把 5 瓶 SUPER_POTION 喝完了）、
`ANTIDOTEx3` / `REVIVEx3`（新买的）/`LIFT_KEY`/`SILPH_SCOPE`/`POKE_FLUTE`，钱 26736。

### 1.1 紫堇 → 萨哈（`m20a_saffron`）

| 事实 | 证据 |
|---|---|
| 紫堇的西缝在 **(0,10)**：踩上去按左 → 8 号路 (71,10)（m19 是反向走的） | 连线表 `LavenderTown ← Route8`（offset 0） |
| 8 号路西行到 **(8,10)**，按左踩 (7,10)（`0x63` 西箭垫）→ `Route8_WestEntrance` (11,5) | 8 号路 w1 |
| 城门房里跨过守卫行 ((6,4..6)) 走到 (1,5)，按左 → 萨哈市 **(58,27)** | `Route8_WestEntrance` w1 |
| 萨哈中心门 **(24,38)**（护士在 (7,2)，站位 (7,4)）、商店门 **(40,21)**（店员 (2,3)，柜台下 (2,5)） | 萨哈 w6 / w5 |
| 商店的货架是 **GREAT_BALL / HYPER_POTION / REVIVE / FULL_HEAL / ESCAPE_ROPE / MAX_REPEL** | `assets/maps/SaffronCity_Mart/events.json` 的 `mart` |
| 街上八个火箭队员是 `TRAINER_TYPE_NONE` + sight 0（**挡路但不打**），八个 `FLAG_HIDE_SAFFRON_ROCKETS` | `assets/maps/SaffronCity/events.json` |

走位：`lavender_to_saffron` → `saffron_center`（`heal_at_center(…, (24,38), "up", …)`）→
`saffron_mart`（买 **HYPER_POTION ×14 + REVIVE ×3**，只补差额；钱不够就买得起的量，
断言放成"要么有瓶子、要么钱已经买不起"）。

### 1.2 进楼与 1F..5F（`m20b_cardkey`）

* 萨哈 **(33,31)**（守卫原来的岗，M1042 之后空着）按上 → `SilphCo_1F (8,20)`；
  落点**本身就是一块箭垫**（`0x65`），所以进楼后先 `step_off_warp`。
* 楼里的**楼梯链全部是 standing warp**（0x67/0x6C..0x6F 都在 `is_standing_warp` 的
  0x60..=0x6F 里），逐跳表（每一跳的（起点层、该层走位、站位、按键、落点层、落点）都在
  `SILPH_CLIMB`，离线用 `/tmp/m1043/probe/silph_route.py` 对过**每一跳的 warp id 与落点**）：

```
1F (30,2) 按右 → 2F (30,2)      1F w3 (31,2)
2F (29,2) 按左 → 3F (28,2)      2F w0 (28,2)
3F (29,2) 按右 → 4F (30,2)      3F w3 (30,2)
4F (29,2) 按左 → 5F (28,2)      4F w0 (28,2)
```

* 5F 的 Card Key 球在 **(22,21)**（地图最下一行），**唯一能站的邻居是 (21,21)**（(22,20)
  被球自己挡着）。这一行的东半边（x9..35）与楼上的 x9/x10 列只由**三个口**相连：
  **(9,21)=Grunt1 的身位**、**(35,7)=Grunt2 的身位**、**(10,20) 的传送垫**（`0x67`，
  单程送到 9F (22,18)）。前两个是人，所以腿走**垫子往返**（`SILPH_BOUNCE_IN/OUT`）：
  `(10,19) 按下 → 9F (22,18) → 走到 (21,18) → 按右踩 → 5F (10,20) → (10,21) → 沿 row 21 东行到 (21,21)`。
  **关键**：从传送落点走开不会重新触发（`enter_map` 不跑 `on_arrive`），踩上去才会。

### 1.3 5F → 3F → 7F（`m20c_rival`）

```
5F 走位 (10,19)→(10,7)→(14,7)，按右踩 (15,7) → 3F (4,6)     5F w1
3F 走位 row7 东行到 (22,7) → x22 列下到 (22,13)
   站 (22,13) 面朝左按 A 开 Door2（(21,13) 是它的 bg_event）
3F 走位 (22,13)→(19,13)→(19,14)→(14,14)，按左踩 (13,14) → 7F (5,4)   3F w2
7F 走位 (4,4)→(3,4)，按左踩 (2,4)（**对手的走位触发行**）→ 开战
```

* **3F 的 Door2（`FLAG_SILPH_3F_DOOR_2`，(20..21, 11..13)）是 3F 西行的唯一通道**：
  离线把四种门集合都试过，**最小集合是 {3F Door2, 11F Door}**（5F 的门不需要）。
* 7F 西袋（(5,4) 的垫子进来）**只有跨过 (2,4)/(2,5) 两条触发行**才能下到 (5,8) 的垫子——
  袋子的东半（x3..5）与西半（x0..1）之间只有这两格，所以**对手战是硬关卡**
  （离线洪泛：封掉两行后 (1,5) 不可达）。
* 对手的队伍看开局御三家（这里是 SQUIRTLE 系）：**PIDGEOT L37 / GROWLITHE L38 /
  BLASTOISE L40**（`assets/trainers.json` 的 `RIVAL_SILPH_CHARMANDER`，IV 100）。

### 1.4 11F（`m20d_giovanni`）与出楼

```
7F 走位 (5,7)→(4,8)，按右踩 (5,8) → 11F (2,5)      7F w1
11F 走位 (2,6)→x2 列下到 (2,18)→(3,18)→(4,18)→(5,18)
    站 (5,18) 面朝上按 A 开 11F 门（(5,17) 是 bg_event）
    按上经 (5,17),(5,16) 踩 (5,15)（**Giovanni 的触发行**）→ 开战
社长的 MASTER BALL：(5,10)→ 沿 row 10 东到 (9,10) → 面朝上按 A
出楼：11F (5,18)→(2,18)→(2,6) 按上踩 (2,5) → 7F (5,8) → (1,4)→(4,4) 按右踩 (5,4) → 3F (13,14)
     → 3F 走位到 (28,3) 按上踩 (28,2) → 2F (29,2) 按右踩 (30,2) → 1F (31,2)
     → 1F 走位 (29,7)→(29,19)→(10,19)→(10,20) 按左踩 (9,20) → 萨哈 (33,30) → (33,31)
```
* 11F 的**环（Giovanni 的房）只有一个口**：(5..6, 16..17) 的门；离线洪泛证明
  底行的 (5,18) 只能从左列 x0..2 下来（电梯厅那一侧的右列 x15..16 与它被 x13..14 隔开）。
* **9F 有一张免费的床**（`SilphCo_9F_EventScript_HealWoman`，(2,16)，
  `EventScript_OutOfCenterPartyHeal` → `HealPlayerParty`）：从垫子落点 (22,18) 到她下面
  (2,17) 是 **50 格**，腿在**垫子往返的中间**顺路去睡（`silph_nap`）——这是楼里唯一的
  治疗点，也是**唯一能治麻痹的地方**（§4.3）。

## 2. 驱动改动（每一处 + 理由）

改动：`scripts/playthrough_frlg.py`（新腿 + 1 张常量表 + 3 张逐跳表 + 11 个新件）。
**m01–m19 一条断言没动**（`git diff` 里那 19 段的 `require(` 旧行一条没删）。

| # | 位置 | 改动 | 为什么 |
|---|---|---|---|
| 1 | `MILESTONES` / `MILESTONE_FNS` / docstring | 加 **`m20_silph_co`** | 表是单一真源 |
| 2 | `SUB_BOUNDARIES` | 加 m20 的 **4 个子边界** | 这条腿自己有四段长走（§3） |
| 3 | `SILPH_CLIMB` / `SILPH_BOUNCE_IN` / `SILPH_BOUNCE_OUT` / `SILPH_TO_3F` / `SILPH_3F_TO_7F` / `SILPH_TO_11F` / `SILPH_EXIT` | 逐跳表（含该层走位 + 站位 + 按键 + 落点） | §1.2–§1.4 的离线量测；每一跳都用 `warp_edges` 复算过 |
| 4 | `silph_field` / `silph_kit` / `silph_step` | 楼里的场地循环（= `hideout_field`，`road_battle`）与"包里真有的瓶子" | 训练家 L25..38（M1037 §5.6） |
| 5 | `silph_stair` / `silph_climb` | 一跳一验、楼梯/垫子当跳、链会跳过"已经过去"的层 | 白屏梯子与边界起跑都要它 |
| 6 | `silph_door` | 面朝门按 A，判据 = **网格里那块地读成 floor**（`silph_doors.rs` 写裸 metatile id） | 门的开法（M1037 §5.8 的老规矩：判据挑端口真会写的） |
| 7 | `silph_take_card_key` / `silph_rival` / `silph_giovanni` / `silph_president` | 球、7F 对手行、11F 触发行、社长 | 四个"打到就换状态"的点 |
| 8 | `silph_nap` | 9F 的免费床（**每次经过都睡**） | §4.3：5F 的 ARBOK 会留下麻痹，而状态字段不在 debug state 里 |
| 9 | `saffron_center` / `saffron_mart` | 萨哈的中心 + 商店（HYPER_POTION×14 / REVIVE×3，只补差额、按钱包买） | m19 的尾巴把瓶子喝光了 |
| 10 | `lavender_to_saffron` / `silph_enter` | 回程与进楼（幂等） | 白屏梯子要它们 |
| 11 | `m20_silph_co` | 这条腿 + 4 个子边界 + 白屏/Replan 双梯子（含 m18 §8.5 的"走到自己的 resume 边"那条规矩） | —— |

**明确没改的**：m01–m19 的断言、等级目标、`--output` 口径、`--checkpoints`/`--from`/`--until`/
子边界语义、**m17 的"道馆门被故事锁"断言**（作业单点名不动）。**没动 `crates/`**。

**m17 那条断言现在红不红？** 不红：任何一条有序的跑（线性抓档、分段并行）都在 m20 之前跑
m17，而 m17 的档案本身是那个时刻的状态（火箭队还在）。它会在**下一片（m21 萨哈道馆）**变成
需要改的那条 —— 因为那一片之后"门被故事锁"不再是事实，要换成"进门 + 过传送阵"
（M1033 notes §5 有 7 次传送到 SABRINA 门口的完整走法）。

## 3. 抓档与并行

```
FRLG_ENGINE_COMMIT=$(git rev-parse HEAD) \
  python3 scripts/playthrough_frlg.py --checkpoints scripts/playthrough-checkpoints \
  --output /tmp/m1043/capture-linear            # 20 里程碑 + 18 子边界 = 38 档
python3 scripts/playthrough_parallel.py --jobs 8 --budget 240 --plan auto \
  --output /tmp/m1043/parallel                  # 门控 20/20
```

**重抓那趟（2026-09-30 22:01–22:34）**：**PASS、20/20、493 战 / 19 白屏、2024.7 s（33.7 分）**；
`scripts/playthrough-checkpoints/` **38 档**（20 里程碑 + 18 子边界，含 m20 的 4 个子边界），
manifest 的 `engine_commit 7efcae4c`、`captured_at 2026-09-30T22:34:46+08:00`、`status pass`。
（这是**第二趟**：第一趟 21:19–21:53 也 PASS、20/20、493 战 / 19 白屏 / 2018.5 s，但那之后
驱动改了 X 物品的采买量（§8.5），m20a 之后的档跟着变，于是又抓了一趟 —— 现在这份与驱动一致。）
m20 自己的逐档时间与落点（manifest 的 `leg_seconds` / `map,x,y`）：

```
m19_poke_flute 19.5 → m20a_saffron 19.1 → m20b_cardkey 5.6 → m20c_rival 35.0
                     → m20d_giovanni 31.5 → m20_silph_co 4.0
m20a_saffron   SaffronCity (8,28)      m20c_rival    SilphCo_7F (2,4)
m20b_cardkey   SilphCo_5F (21,21)      m20d_giovanni SilphCo_11F (9,10)
m20_silph_co   SaffronCity (33,31)
```

**新旧 sha256 的对拍**（`manifest.json` 在 HEAD 的那份 vs 重抓的这份）：

| 集合 | 档数 | sha 变了的 |
|---|---|---|
| m01..m19（20 个里程碑档里的 19 个）+ 14 个子边界 | 33 | **0 个**（逐档字节相同） |
| 新增 | 5 | `m20_silph_co`、`m20a_saffron`、`m20b_cardkey`、`m20c_rival`、`m20d_giovanni` |
| 消失 | 0 | —— |

（引擎同一 commit `7efcae4c`，而本片改的件**全在 m19 之后**：`m19_poke_flute` 的 sha
`fb9e8ce9349a…` 与 M1042 那趟**逐字节相同**；`m01..m18` 与 14 个子边界也逐档相同
—— 变的只有 m20a 之后的 5 个新档。`git status` 里 `scripts/playthrough-checkpoints/`
只有 manifest 与 5 个新档。）

**第二趟的 sha 对拍**（`manifest.json` 在 HEAD 的那份 = M1042 的 33 档 vs 第二趟的 38 档）：
`moved sha: []`、`new only: [m20_silph_co, m20a_saffron, m20b_cardkey, m20c_rival, m20d_giovanni]`、
`gone: []`（第一趟的 33 个档在第二趟里也是同样的字节 —— 驱动改动只在 m20 的采买与之后）。

**并行（`--plan auto`）**：计划 **11 段**（`--jobs 8`；切点来自 manifest 的逐档时间——
m20 的腿被切成 `seg10_m20c_rival`（m15→m20c_rival，est 230 s）与
`seg11_m20_silph_co`（m20c_rival→m20_silph_co，est 36 s），唯一 `[warn]` 还是老的
`seg07_m10c_grind`（498 s 估计，m10 那条腿没有别的子边界可切）。

**结果：11 段全绿、20/20、exit 0**；整场墙钟 **287.8 s（4.8 分）**、`sum_segment_seconds`
**1492.4 s**、最慢段 = `seg08_m12_bill_ticket` **287.2 s**（11 段 > `--jobs 8`，有三段排队；
整场 ≈ 最慢段 + 0.6 s）、`battles 535 / whiteouts 13`（求和、只报不断言 —— RNG 不在存档里）。

| 段 | from | until | 里程碑 | est(s) | 实测(s) | battles | whiteouts | 状态 |
|---|---|---|---|---|---|---|---|---|
| seg01_m05_dex | start | m05_dex | 5 | 27 | 26.3 | 8 | 2 | pass |
| seg02_m06_forest | m05_dex | m06_forest | 1 | 214 | 49.0 | 20 | 1 | pass |
| seg03_m08_route3 | m06_forest | m08_route3 | 2 | 131 | 134.0 | 96 | 2 | pass |
| seg04_m11a_grind | m08_route3 | m11a_grind | 1 | 196 | 102.0 | 93 | 0 | pass |
| seg05_m10a_kit | m11a_grind | m10a_kit | 1 | 231 | 252.4 | 201 | 2 | pass |
| seg06_m10b_caught | m10a_kit | m10b_caught | 0 | 32 | 25.1 | 7 | 0 | pass |
| seg07_m10c_grind | m10b_caught | m10c_grind | 0 | 498 | 111.2 | 13 | 0 | pass |
| seg08_m12_bill_ticket | m10c_grind | m12_bill_ticket | 2 | 233 | 287.2 | 33 | 0 | pass |
| seg09_m15_rock_tunnel | m12_bill_ticket | m15_rock_tunnel | 3 | 196 | 259.9 | 22 | 1 | pass |
| seg10_m20c_rival | m15_rock_tunnel | m20c_rival | **4** | 230 | 198.8 | 40 | 3 | pass |
| **seg11_m20_silph_co** | m20c_rival | m20_silph_co | **1** | 36 | **40.9** | 2 | 2 | **pass** |

**稳定字段对拍（线性那趟 vs 并行段）**：**20 个里程碑的 `map`/`x`/`y` 全部一致**
（`m20`：线性 `SaffronCity (33,31)` | 并行 `SaffronCity (33,31)` ✓；`dex` 也一致 `[74,7]`）；
不一样的只有 RNG 驱动的等级/钱/个位 dex（如 m06 的 dex `[7,1]` vs `[8,1]`）——
这正是 `playthrough_parallel.py` 的 `rng_note` 口径。

**负例（更早的档必须红）**：

```
cp scripts/playthrough-checkpoints/m05_dex.json /tmp/m1043/ckpt-early/m20c_rival.json
python3 scripts/playthrough_frlg.py --checkpoints /tmp/m1043/ckpt-early \
    --from m20c_rival --until m20_silph_co --output /tmp/m1043/negative
```

**exit 1**：`m20_silph_co: AssertionError: 11F's own floor never came:
('PalletTown_ProfessorOaksLab', 6, 4)` —— 拿 m05 的档（大木研究所）当 m20c_rival 的起点，
m20 自己的楼梯链第一跳就找不到自己的楼层（证据 `/tmp/m1043/negative.log`）。

**m17 那条断言**：这一趟**不红** —— 线性跑与并行段里 m17 都落在 `SaffronCity (46,14)` 并通过
（有序的跑都在 m20 之前跑 m17，火箭队那时还在）。它会在 **m21（萨哈道馆）** 之后变成过期的
故事事实，那一版再换。

## 4. 红线的逐回合账（第一版：三趟全红）

单腿命令：

```
FRLG_ENGINE_COMMIT=$(git rev-parse HEAD) \
  python3 scripts/playthrough_frlg.py --checkpoints scripts/playthrough-checkpoints \
  --from m19_poke_flute --until m20_silph_co --output /tmp/m1043/legN
```

| 趟 | 墙钟 | 红点 | 修法 / 结论 |
|---|---|---|---|
| leg1 | 55.7 s | 三次尝试全部在 **7F 对手战**白屏；第三次死在商店的断言（钱包被白屏砍半，买不满 8 瓶） | ①商店改成"按钱包买、只补差额"，断言放宽到"要么有瓶、要么钱买不起"；②HYPER_POTION 8 → **14** 瓶 |
| leg2 | 37.2 s | 同上（**14 瓶也输**）：BLASTOISE L40 剩 26 血时我们倒下 | ③加 **9F 的免费床**（`silph_nap`），修麻痹；④商店断言再放宽 |
| leg3 | ~60 s | 同上，三次尝试全在 **BLASTOISE** 上白屏（9F 的床每次都睡了） | 未解决 —— 见 §4.3 |

`leg1/leg2/leg3/first-clear-report.json` 与 `protocol.jsonl`（逐帧协议，红趟保留）都在
`/tmp/m1043/`：`leg2` 的那份把整场对手战逐回合记下来了（§4.2 的账就是从它读的）。

### 4.1 走位本身是通的（三次都走到同一处）

三次单腿**每一次都**：萨哈购物 ✓ → 进楼 ✓ → 1F..5F 楼梯链 ✓ → **CARD KEY 到手** ✓
（`trainers 85 → 86`）→ 垫子往返 ✓ → 9F 的床 ✓ → 5F 西梯 → 3F → **3F 的门开**（网格读数
`(21,13)` → floor）✓ → **7F 的对手战开打** ✓。红点**只在对手的队伍**上，不在走位上。

### 4.2 对手战逐回合（leg2 的 `protocol.jsonl`）

```
PIDGEOT L37：EMBER ×3（39 / 42 / …）→ 它用 FEATHERDANCE → **CHARIZARD ATTACK fell**（攻击减半）
GROWLITHE L38：EMBER 一发秒（EXP +1363）
BLASTOISE L40（120 血）：CUT 每发只打 **11–13**（攻击减半的账）；它 **PROTECT 连发**吃掉我们
                          好几回合，WATER GUN 每发 **67**（2× 克制）
我们：HYPER_POTION 一次回满 129（每次浪费 ~60 点），8 瓶喝完时 BLASTOISE 还剩 26 血
最后：ODDISH / RATICATE / PIDGEY 各一下就被 BLASTOISE 秒 → 全灭 → 白屏
```

### 4.3 为什么打不过（本片最有价值的一格）

* **PI制**：CHARIZARD L44 是全队唯一的战力（`ivs: [0,0,0,0,0,0]`），三只后备是 L13..23；
  对手是 L37/38/40（IV 100）。**FEATHERDANCE 之后我们的伤害减半**（CUT 11–13 一发，
  BLASTOISE 120 血 = 10+ 回合），而 WATER GUN 每发 67（129 血 = 2 发）。
* **瓶子账**：一瓶 HYPER_POTION 回满 129，但只在 <60% 时喝（77 血），**每次浪费 60 点左右**；
  按"攻击/喝药交替"算，BLASTOISE 的 120 血要 10 次攻击 + 10 次喝药 ≈ **10 瓶**，而
  `road_battle` 只喝瓶子、后备怪也会把瓶子喝掉（leg2 里 RATICATE 喝了 4 瓶）。
* **麻痹**：5F 的 Grunt1（ARBOK L33）的 GLARE 把队长麻痹，之后"fully paralyzed"吃掉 ~25% 的
  回合；9F 的床能治（`HealPlayerParty`），但**治不了伤害账**。
* 三个可能的出口（留给下一片，按代价排序）：①**在 Celadon 百货买 X ATTACK**（¥500；
  **作业单写的是 2F，实测在 5F**（2F 的柜台只有球/瓶/状态药/TM，X 物品在 5F 的
  `…ClerkXItems`，见 §8.2-2）并在
  boss 战里先吃一发（`best_move` 之外的一条：`silph_boss_battle` 用 `use_item_in_battle`
  先叠攻击，攻击减半被抵消后 CUT ≈ 24/发，5 发就能打完 BLASTOISE）；
  ②把对手战前的那段路**多打几个训练家**（3F/5F 的训练家每场 ~700–1300 EXP，L45 → L47 大约
  4–5 场；楼里的经验足够，但要挑视线）；③给 `road_battle` 加"只在队长身上喝药"的闸
  （后备怪不喝），把 14 瓶全部留给队长（leg2 里 4 瓶被 RATICATE 浪费）。

## 5. 门控（本片跑到的）

| 门 | 结果 | 证据 |
|---|---|---|
| `python3 -m py_compile scripts/playthrough_frlg.py` | ok | 本片 |
| `cargo test -p firered-data --lib` | **321 passed / 0 failed**（1.95 s，改动后重跑） | `/tmp/m1043/evidence/unit-data.log` |
| `cargo test -p firered-app --lib` | **1511 passed / 0 failed / 11 ignored**（48.00 s，改动后重跑） | `/tmp/m1043/evidence/unit-app.log` |
| 内容回归（`content_regression.py`） | **37 pass / 0 fail**、exit 0（63.7 s，改动后重跑） | `/tmp/m1043/evidence/content.log`、`content/report.json` |
| m20 单腿 **×4** | **PASS / PASS / PASS / PASS**（71.7 / 71.6 / **72.2 / 72.1** s，四趟逐字段相同；后两趟是交付代码） | `leg16/17/18/19.log`、`legN/first-clear-report.json` |
| `--from m20c_rival --until m20_silph_co`（并行那段的复现） | **PASS**（41.1 s，旧档口径） | `/tmp/m1043/seg11.log` |
| 检查点重抓（20 里程碑 + 18 子边界） | **PASS、20/20、493 战 / 19 白屏 / 2024.7 s、38 档** | `/tmp/m1043/capture-linear2.log`、`scripts/playthrough-checkpoints/manifest.json` |
| `playthrough_parallel.py --jobs 8 --budget 240 --plan auto` | **20/20、exit 0**（11 段、整场 287.8 s） | `/tmp/m1043/parallel2.log`、`/tmp/m1043/parallel2/segments.json` |
| 负例（m05 的档冒充 m20c_rival） | **exit 1**（`11F's own floor never came: ('PalletTown_ProfessorOaksLab', 6, 4)`） | `/tmp/m1043/negative.log` |

**没有跑**：`scripts/battery.sh`（作业单点名不跑）、oracle（没动 `crates/`）。

**父代理的完整电池（21 阶段）**：**全部阶段 PASS、29 分 38 秒**；`oracle` 887 s
（**全 79 场景严格**，唯一非零仍是 `battle_transition_trainer` 2 px）、`playthrough`
**289 s / 20/20**（battles 535 / whiteouts 13，只报）、`move_anim` 四层 PASS。
证据 `/tmp/m1043/battery/`，日志 `/tmp/m1043/battery-run.log`。

## 6. 下一段入口（萨哈道馆 → 沼泽徽章）

m20 之后玩家在**萨哈市街上**，火箭队八个消失、市民回来，包里多 `CARD_KEY` + `MASTER_BALL`
（m20 的终点档 = `SaffronCity (33,31)`，钱 4100~9196，队长 L47-48）。下一片（m21）的三件事：

1. **萨哈道馆**：`SaffronCity_Gym`（门 (46,12)，站位 (46,13)）——**11F 之后那扇门不再有人挡**
   （`FLAG_HIDE_SAFFRON_ROCKETS` 置位，m17 的断言那时会变成过期事实，见下）。进门是**传送阵
   迷宫**：m1033 notes §5 有到 SABRINA 门口的 7 次传送完整走法，工具
   `/tmp/m1033/probe/gym_pads.py`。道馆队伍全是 PSYCHIC（SABRINA 的 ALAKAZAM/…）——
   **队伍的答案 m20 已经量出来了**：GUARD_SPEC（挡掉 PSYCHIC 的减益）＋ X ATTACK 叠攻击
   ＋ 9F 那种"先补满再开打"的次序都写在 `boss_boost`/`silph_boss` 里，可以照抄；
   独角兽技能（TM34 SHOCK WAVE 在包里，能克制 GYARADOS 但不能克制 PSYCHIC）——
   道馆需要的可能是**物攻叠层 + 速度**，先把 `X_ATTACK`/`X_SPEED` 的采买（彩虹百货 5F）
   复用。
2. **m17 的那条断言**：`saffron_gym_door` 里的 `require(guard is not None)` /
   `require(not reachable(...))` 在 m20 之后就是**过期的故事事实**（火箭队没了），要换成
   "进门 + 过传送阵"的最小版本（作业单 §要做的第 1 条最后一句；本片按边界**没动它**，
   而且它在**有序的跑里仍然是绿的** —— 见 §3 末尾）。
3. **POKé FLUTE 的用处**还没走：12/16 号路的**卡比兽**（`Route12/scripts.inc` 的
   `…SnorlaxNoPokeFlute` 分支）——那两条路在后面（狩猎地带/双子岛）才需要。

**本片留下的账**：

* **§8.4-2 的端口缺口**（战斗背包的口袋视图在"数量 1"时读不到该道具）：驱动侧已经兜底
  （不带 prelude 照打 + 把背包界面关回去），但**根因没查**（`battle.rs` 的
  `BattleBag::rows` / `StartMenu::pocket_items` 那一线与 `Bag` 的槽位复制之间）。谁要修
  `crates/`，证据在 `/tmp/m1043/leg10..leg13` 与 `/tmp/m1043/parallel/segments/seg11_*.log`。
* **§8.4-3 的社长旗标**（`FLAG_GOT_MASTER_BALL_FROM_SILPH` 端口不写）：与本片无关的保真缺口，
  修它在 `game.rs` 的 `is_president` 分支补一行 `set_flag`。
* m20 的**方差**：这条腿的对手战仍靠骰子（leg16/17 都是"1 白屏"过关；抓档那趟 493 战 /
  19 白屏里 m20 自己贡献了几个）。梯子（3 次尝试 + 9F 的床 + 4 条子边界）把它压住了，
  但 `--jobs 8` 下 `seg10_m20c_rival` 198.8 s / `seg11` 40.9 s 是**这一段的实测口径**，
  下一片若再动 m20 的采买，要重抓。

## 7. 证据清单（`/tmp/m1043/`）

| 路径 | 内容 |
|---|---|
| `leg1.log` … `leg17.log`、`legN/first-clear-report.json` | 单腿的那些趟：`leg1-3` 是红线（§4），`leg4-15` 是出口 ①③/GUARD_SPEC/9F 的床/出楼那一步的迭代，**`leg16`/`leg17` 是两趟 PASS**（§8.3）；红趟的逐帧协议留在 `legN/protocol.jsonl` |
| `capture-linear.log` / `capture-linear2.log`、`scripts/playthrough-checkpoints/manifest.json` | 两趟重抓（都是 PASS 20/20、38 档；第二趟是最终那份，§3） |
| `parallel.log`（第一趟 19/20，`seg11` 红）、`parallel2.log` / `parallel2/segments.json`（**20/20**） | 并行门的两趟（§3、§8.5） |
| `seg11.log` / `seg11/first-clear-report.json` | `--from m20c_rival` 那一段的复现（修法验证 PASS 41.1 s） |
| `negative.log` | 负例（m05 的档冒充 m20c_rival → exit 1） |
| `ckpt-early/` | 负例用的假档目录 |
| `probe/silph_route.py` | 离线解算器：楼里十一张图的**逐格碰撞 + 行为 + warp 图 + 门的遮断**，BFS 出逐跳表（§1.2–§1.4 的依据）；`probe/*.txt` 是每层的网格转储 |
| `evidence/unit-data.log`、`unit-app.log`、`content.log` | 门控日志（§5） |

---

# 8. 红 → 绿（出口 ①③ + GUARD_SPEC + 9F 的床 + 出楼的那一步）

## 8.1 病根（§4.2/§4.3 的量测回顾）

对手战的账是**伤害账**：PIDGEOT 开场 **FEATHERDANCE**（队长 ATTACK −2 段）之后 CUT 只打
**11–13**（BLASTOISE L40 有 120 血），而它的 **WATER GUN 每发 67**（队长 129 血 = 两发）；
`road_battle` 一瓶 HYPER_POTION 回满 129（每次浪费 ~60 点），瓶数不够就是"打到对手剩 26 血
时自己先倒"。另外两笔：5F 的 Grunt1（ARBOK）的 **GLARE** 把队长麻痹（之后每四回合白扔一回合），
以及**后备怪也在喝瓶子**（leg2 里 RATICATE 喝了 4 瓶）。

## 8.2 五处改动（每一处都有量测）

| # | 位置 | 改动 | 量测 / 证据 |
|---|---|---|---|
| 1 | `road_battle(..., lead_only=True)`（新增参数） | 瓶子只花在**队长**身上（判定 = 活动怪的 `max` 是不是队长的 `max`） | 出口 ③；leg2 的 4 瓶浪费 |
| 2 | `celadon_x_items`（新件） | 彩虹百货 **5F** 的 X 物品柜（店员 (1,7)，从 (3,7) 隔着柜台搭话）：买 **X_ATTACK ×8 + GUARD_SPEC ×4**（¥500/¥700；城市商店不卖这些）。路线：萨哈西门 → 7 号路 → 彩虹 → 百货 (11,14) → 1F (4,2) → 2F (9,2) → 3F (9,2) → 4F (9,2) → 5F；**每一跳都离线验过**（`/tmp/m1043/probe` 的校验脚本） | §8.3；`assets/maps/CeladonCity_DepartmentStore_5F/events.json` 的 `…ClerkXItems` |
| 3 | `boss_boost` / `boss_road`（新件） | 开打**先叠 X 物品**：**GUARD_SPEC ×1**（`battle.rs` 的 MIST 挡"下降"→ 抵消 FEATHERDANCE）＋ **X ATTACK ×2–3**（+1 段/发，×1.5/发）；每发都花一个回合（对手白打一下），所以先**把队长补满**（最多两瓶、只在 <60% 时） | 出口 ①。端口一侧是**真的**：`battle.rs::use_item` → `bag_use::x_stat_kind`（+1 段、道具消耗、`"ATTACK rose!"`、回合交给对手），单测 `game.rs::battle_x_item_boosts_attack`。**GUARD_SPEC** 同理（`player_mist = 5`） |
| 4 | `silph_nap`（9F 的床，补 Door2 + 路线） | 9F 的治疗女 (2,16)：**她的房间有门**（`FLAG_SILPH_9F_DOOR_2`，(12..13, 15..17)），腿先站 (14,16) 面朝左把它开开；从垫子落点 (22,18) 到她下面是 **70 格**。她同时**治麻痹**（`HealPlayerParty`）——楼里唯一的治疗点 | 离线把门算进去之前，实机网格直接 `no path (22,18) -> (2,17)`（leg7）——**离线模型当时把门当开着的**，这是一个教训（§8.4-1） |
| 5 | `silph_giovanni`（三处）+ `SILPH_EXIT` 末跳 | ①触发行在 **(5,15)**，从 (5,18) 上去要**按三次**（`press` 一次一格）；②打 Giovanni 前**先去 9F 睡一觉**（rival 打完队长 0 血，`-- 9F's own heal and back`：路由 11F (2,6) → 7F (5,8) → 7F (4,4) → 3F (13,14) → 3F (4,7) → 5F (15,7) → x10 列 → 垫子 → 9F，回程同路，全部复用已有逐跳表）；③**出楼走 (7,20) 按右踩 (8,20) 的箭垫**——(9,20) 是"有 warp 事件但脚下是普通地板"的格子，端口（和 ROM 一样）走上去**什么都不会发生**（leg14 的整条腿就死在这一步） | leg9/10/11/12/13/14/15 的红点逐个转绿 |

**顺带修掉的两处**：`boss_boost` 的判定行要认得 GUARD_SPEC 的 `"…shrouded in MIST!"`（不是
`"rose!"`）；`Whiteout` 是 `AssertionError` 的子类 ⇒ "兜底"里要先 `except Whiteout: raise`。

## 8.3 结果（四次单腿，逐字段相同）

```
FRLG_ENGINE_COMMIT=$(git rev-parse HEAD) python3 scripts/playthrough_frlg.py \
  --checkpoints scripts/playthrough-checkpoints \
  --from m19_poke_flute --until m20_silph_co --output /tmp/m1043/legN
```

| 趟 | 结果 | 墙钟 | 战 / 白屏 | 落点 | 包尾 | trainers / dex / money | 证据 |
|---|---|---|---|---|---|---|---|
| leg16 | **PASS、exit 0** | 71.7 s | 8 / 1 | `SaffronCity (33,31)` | `GUARD_SPECx1, CARD_KEYx1, MASTER_BALLx1` | 93 / [73,7] / 9196 | `leg16.log`、`leg16/first-clear-report.json` |
| leg17 | **PASS、exit 0** | 71.6 s | 8 / 1 | `SaffronCity (33,31)` | 同 | 同 | `leg17.log`、`leg17/first-clear-report.json` |
| leg18 | **PASS、exit 0** | 72.2 s | 8 / 1 | `SaffronCity (33,31)` | 同 | 同 | `leg18.log`、`leg18/first-clear-report.json` |
| leg19 | **PASS、exit 0** | 72.1 s | 8 / 1 | `SaffronCity (33,31)` | 同 | 同 | `leg19.log`、`leg19/first-clear-report.json` |

（`leg16/17` 是 §8.2 那五处改动之后；`leg18/19` 是 §8.5 的两处修法**之后**、也就是**交付的那份
代码**上跑的 —— 四趟的 `status`/落点/包尾/ trainers/dex 逐字段相同。）

关键行（leg16）：

```
  [silph] Celadon's own X items: money 4336, X_ATTACK x8, GUARD_SPEC x4
  [silph] 9F's own nap: party [('CHARIZARD', 45, 129), …]
  [silph] the X-item prelude (1x GUARD_SPEC): bag 3 left, party [('CHARIZARD', 46, 33), …]   ← 3F 的仗打完只剩 33 血
  [silph] the X-item prelude (3x X_ATTACK): bag 4 left, …
  [silph] the 7F rival is down: trainers 91, money 4072, party [('CHARIZARD', 46, 0), …]     ← 队长倒下、但赢下来了
  [silph] the party is in no state for the ring … — 9F's own heal and back
  [silph] the X-item prelude (1x GUARD_SPEC) + (2x X_ATTACK)
  [silph] GIOVANNI is down: trainers 93, money 9196, flags [… FLAG_HIDE_SAFFRON_ROCKETS …]
  [silph] the PRESIDENT's MASTER BALL: bag ['GUARD_SPECx1', 'CARD_KEYx1', 'MASTER_BALLx1']
  [silph] the building is clear: money 9196, trainers 93, dex [73, 7]
[ok] m20 at SaffronCity (33,31) t=71.7s
```

## 8.4 这一轮照出来的端口缺口与地图事实（都写在这里，`crates/` 本片不动）

1. **离线"门"必须按实际开合建模**（驱动侧的教训）：`/tmp/m1043/probe/silph_route.py` 第一版
   把 9F 当"门全开"，实机网格立刻 `no path (22,18) -> (2,17)`；9F 的四扇门
   （`FLAG_SILPH_9F_DOOR_1..4`）与 **3F/11F/5F 的门一样**在 `assets/silph_doors.json` 里，
   走位前要先算"哪一扇要开"。**9F 的床只需要 Door2**（南边那条）。
2. **战斗背包的"口袋视图"会漏掉包里确实有的道具**（端口侧，待查）：`X_ATTACK is not in ITEMS:
   ['NUGGET','ANTIDOTE','MOON_STONE','HYPER_POTION','REVIVE']`，而同一帧的 `state.bag` 读的是
   `X_ATTACKx1`（leg10/11/12/13 都在"包里只剩 1 瓶"时出现；≥3 时从来不出现）。本片在驱动侧
   兜底（兜不住就**不带 prelude 打**，并把背包界面关回去），**没有动 `crates/`**。
3. **社长的 `FLAG_GOT_MASTER_BALL_FROM_SILPH` 端口不写**（保真缺口，M1041 §5.1 的同型）：
   `game.rs` 的 `is_president` 分支是手写的，只 `bag.add("MASTER_BALL")` + 推自己的 story flag
   `master_ball`，而 ROM 的 `SilphCo_11F_EventScript_President` 那一行还有
   `setflag FLAG_GOT_MASTER_BALL_FROM_SILPH`。断言因此只挑**端口真会写的**（球在包里 +
   `master_ball`），缺口在这里点名。
4. **1F 的 (9,20) 是"有 warp 事件的普通地板"**（地图事实，ROM 同）：走上去/按方向都不触发；
   出楼必须踩 **(8,20) 的箭垫**（0x65），而它的邻居 (7,20)/(9,20) 与它同层（elev 3）才能踩上去。
5. **`Whiteout` 是 `AssertionError` 的子类**（驱动侧）：任何 `except AssertionError` 的兜底都要
   先放 `except Whiteout: raise`，否则会把"全灭"吞成"换个打法继续"。


## 8.5 并行门照出的第六处与修法（`seg11_m20_silph_co` 红 → 绿）

**现象**（第一次并行，20 里程碑 **19/20**）：`seg11_m20_silph_co`
（`--from m20c_rival --until m20_silph_co`）**15.0 s 红**：

```
  [silph] the party is in no state for the ring ([('CHARIZARD', 47, 0), …]) — 9F's own heal and back
  [silph] 9F's own nap: party [('CHARIZARD', 47, 135), …]
  [silph] the X-item prelude (1x GUARD_SPEC): bag 0 left, …
  [silph] the prelude's bag view refused: X_ATTACK is not in ITEMS: ['NUGGET','ANTIDOTE','MOON_STONE','REVIVE'] — the fight goes in without it
  [silph] attempt 1/3: whiteout: the party fainted, back at ('SilphCo_9F', 2, 17) — back onto the road
{"status": "fail", "error": "m20_silph_co: AssertionError: 11F's own floor never came: ('SilphCo_9F', 2, 17) …"}
```

**两处根因**（都是驱动侧）：

1. **白屏醒在 9F 时，`giovanni` 的"回大路"被自己的状态判据跳过了**：醒来时 9F 的床
   （`HealPlayerParty`）已经把队伍治满 ⇒ `any(0 血) / party_fit` 都为假 ⇒ 那一件
   （"9F 的床 + 原路回到 11F"）整段没跑，于是 `silph_climb(SILPH_TO_11F)`（起点是 7F）被跳过、
   `require(11F)` 直接红。修法：判据里加上 **`st["map"] == "SilphCo_9F"`** ——
   "人在 9F"本身就是"这条路还没走"的充分条件（走路是走路，治疗是治疗）。
2. **`m20c_rival` 那份档里只剩 1 瓶 X ATTACK，而端口的战斗背包视图在"数量 1"时读不到它**
   （§8.4-2）：这一段的 Giovanni 只能"裸打"，第一趟就白屏。修法两条：
   （a）**买更多**（`celadon_x_items(count=13, guards=2)`；瓶子 14 → 12 让出预算）——
   抓档那一趟即使前面白屏两次、rival 战吃掉 3 发，`m20c_rival` 档里也还剩 ≥2 瓶；
   （b）判据本就只要求"有得用就用"：兜底路径让"没叠上"的仗照打，梯子重试。

**验证**（重抓之后**又重抓了一次**，见 §3）：

```
python3 scripts/playthrough_frlg.py --checkpoints scripts/playthrough-checkpoints \
  --from m20c_rival --until m20_silph_co --output /tmp/m1043/seg11     # PASS 41.1 s（2 战 / 2 白屏）
playthrough_parallel.py --jobs 8 --budget 240 --plan auto --output /tmp/m1043/parallel2   # 20/20，见 §3
```

（`seg11` 那一趟的日志里仍有 `no X ATTACK left in the bag — the fight goes in bare`：
它是在**旧档**（1 瓶）上跑的，两次白屏后第三趟靠 L48 的队长裸打赢了 —— 修法 2-(a) 之后的档
不会再走到这一步。）
