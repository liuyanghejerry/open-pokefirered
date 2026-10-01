# M1049 —— 连续游玩 m22：卡比兽（POKé FLUTE）→ 狩猎地带（HM03 Surf）

日期：2026-10-01。仓库 HEAD `f7a0b7f8`（M1048 已提交；`d4c54be1` 之上的一条文档提交，工作树
干净）。作业单：用户点名第 3 条（*把连续游玩延伸下去*）的下一格。m21 结束时玩家在
`SaffronCity (46,14)`（五枚徽章 + TM04；包里 `POKE_FLUTE`/`MASTER_BALL`/`SILPH_SCOPE`）。

**状态：红（未交付）** —— m22 的驱动器已写完（1 个里程碑 + 4 个子边界），前 3 段（`m22a_route12`
/ `m22b_snorlax` / `m22c_fuchsia`）在实机上逐段落实（详见 §2 的账），第 4 段（`m22d_safari`）
在**狩猎地带 WEST 区里最后 11 格**上停住（§3）。**检查点集没动**（没跑抓档：跑一半会把
`scripts/playthrough-checkpoints/` 留成混合状态），并行门也没跑。下一片从 §3 的那一处接着收。

> **M1050 已接上并交付**：那 11 格的定性（驱动模型：选错门 + 规划器缺高差层）、
> 修法与 m22 跑绿见 **`docs/regression-m1050/notes.md`**；§3 的结论摘要也补在下面。

## 1. 这一段的分支点与配方（全部离线量过 + 实机走到）

### 1.0 起点（m21 末态，检查点 `m21_marsh_badge.json`）

玩家在 `SaffronCity (46,14)`，**钱 4660**，队伍 CHARIZARD **L50 143/143**（SCRATCH/CUT/EMBER/
METAL_CLAW）+ ODDISH 20 / RATICATE 23 / PIDGEY 13；包里 `POKE_FLUTE`、`REVIVE×2`、`ANTIDOTE×2`、
`TM04`、`MASTER_BALL`…… **一瓶药都没有**。

### 1.1 紫堇 → 8 号路 → 紫堇镇（`saffron_to_lavender`）

`lavender_to_saffron`（m20）的镜像：萨哈西门 **(58,27)** 的踏步 (57,27) 按右进门房，穿守卫行
（茶已给过）到东门 (11,5) 按右出到 8 号路 (7,10)，再由 m19 的 `route8_to_lavender` 一路东行
（它自带 `avoid=False`——8 号路的训练家把路 fence 住）到紫堇镇。**实测绿**：整段 8 号路 +
紫堇治疗 + 商店 + 南下 12 号路，走到卡比兽行共 13.8 s（leg1，含 3 场路战）。

### 1.2 12 号路的门房（`route12_gate_bypass`）—— 卡比兽北侧那半是死地

`Route12`（24×120）在地图内部被水湾切成两半：**北条（rows 0..15，紫堇镇南缝 (11,0)/(12,0)
下来的那截）与南半（rows 22..119）之间没有地面**（rows 16..21 在条带能到的一切 x 上都是墙/水），
唯一的通路是 **`Route12_NorthEntrance_1F` 的两扇门**：(14,15) 北门 ↔ 屋内 (5,1)/(6,1)，
(14,21) 南门 ↔ 屋内 (5,11)/(6,11)。`/tmp/m1049/probe8.py` 的 BFS 在单次地图内
(12,1)→(14,71) **无路**，跨门房后 (14,22)→(14,118) **162 步** ✓。

### 1.3 卡比兽（`route12_snorlax` + `route12_beast_reload`）

* 兽在 **(14,70)**；row 69 的 **唯一地板就是 (14,69)**（(15,69) 是墙），所以从北南下时
  站在 (14,69) 面朝下按 A —— 端口走 `snorlax_interact`（`POKE_FLUTE` 在包/旗标里）→
  `Want to use the POKé FLUTE?` 的 YES/NO → **YES：笛子 + `FLAG_HIDE_ROUTE_12_SNORLAX` +
  L30 野生 SNORLAX 战**（`road_battle` 打赢，实测 CHARIZARD L50→L51，660 EXP，钱不变——野生战
  不给奖金）。
* **端口的坑（本片量到的，未改 `crates/`）**：`snorlax_answer` 只置旗标，**不把对象从当前
  地图实例上摘掉**；原作是 `Route12_OnResume` → `TryRemoveSnorlax` 的
  `removeobject VAR_LAST_TALKED`。所以打完仗兽的**身体还挡着 row 69**（probe6：置旗标后
  同一次地图加载里 `nav_to(14,71)` 仍然 blocked），只有**地图重载**才会不生成它
  （probe6 第三段：重载后 `get_npcs` 里没有它）。
* 驱动侧的绕法就是玩家的走法：**回到北门房、北门出去到条带（一次加载）、从北门再进、南门
  出去到南半（第二次加载）**——`route12_beast_reload`。两次加载都不生成兽，路就通了；
  顺路（`kit=`）**爬回紫堇镇治疗 + 补药**（`lavender_pit_stop`：Center + Mart，
  兽半场把镇子隔在北门房后面，这是去紫堇前最后的治疗点）。实测：兽战前钱 3624 →
  补到 **SUPER_POTION×11**、钱 344；南半路的训练家把钱包打回 **3524**（leg5/leg6 同）。

### 1.4 陆路到紫堇（`road_to_fuchsia`）—— 15 号路要"穿门房"

`Route12` 南半 → (14,118)/(15,119) 接 `Route13`(62,0) → 西行到 **(1,11)** 接 `Route14`(23,11)
→ 南下到 **(1,52)** 接 `Route15`(71,12) → 西行到 **(17,11)** → **16,11 门垫进门房**
(`Route15_WestEntrance_1F`) → 屋内 (1,6) 出门 → 落在 **Route15 西袋 (9,11)** → 西行到
**(1,11)** → 左出接 `FuchsiaCity`(47,21) → 城内走到 **(24,6)**（狩猎地带的门 (24,5) 就在墙上）。
`Route15` 的东西两半只有这个门房相通（row 9 是一整排跳台），`ROUTE14_SOUTH_SEAM=(1,52)`
是为了落在 (71,12) **避开那排跳台**（(1,47)→(71,7) 会需要一次 hop-ledge）。
离线 BFS（probe9）逐段对过：Route13 84 步、Route14 63 步、Route15 55 步、Fuchsia 44 步。
**实测绿**：整条陆路 197 s、11 场路战、0 白屏，CHARIZARD L52（leg4/leg5/leg6 三次都到）。

### 1.5 狩猎地带（`safari_enter` / `safari_walk` / `safari_hm03`）

* 门 **(24,5)**（在 FuchsiaCity 的墙行上，站 (24,6) 按上）；房里的**柜台行 y=3**（x=3,4,5）
  踩上去触发 `AskEnterSafariZone` → YES → **¥500、30 颗 SAFARI_BALL、600 步**
  （端口的 `try_enter_safari`）；内闸 (4,1) 进 `SafariZone_Center`（落在出口垫 (26,30)，
  用 `step_off_warp` 离开）。**实测绿**：钱 3524 → 3024、`safari [1, 596]`、
  `SAFARI_BALL×30`（leg6）。
* **路不是直线**：CENTER 区的西门 (8,17..19) 落在**湖区自己围出来的一个死袋**里 —— 布局
  （与参考仓库 `data/layouts/SafariZone_Center/map.bin` **逐字节相同**，本片 `cmp` 过）在
  rows 13..20 任何入口能到的 x 上都没有地板横过湖区，BFS 从入口 (26,29) 到西门是
  **no path**（probe11 的可达集图）。地图写出来的路是**绕大圈**：
  CENTER (42,16) → **EAST 区**（落 (8,27)，北行 78 步到 (9,10)）→ **NORTH 区**
  （落 (48,32)，西行 52 步到 (21,33)）→ **WEST 区**（落 (38,5)，南下右列 + 西行到 Secret House
  门 (12,8)，61 步）→ 神秘小屋 (12,7) → **L30 屋内服务员给 HM03**（`FLAG_GOT_HM03`）。
  总步数 ~230，600 步的额度够。
* **狩猎地带的野生战**：safari 战的菜单是 **BALL/BAIT/ROCK/RUN**（`gText_SafariZoneMenu`，
  端口 `battle_controller_safari`），没有 FIGHT；`road_battle` 新加的 safari 分支把光标走到
  **RUN**（index 3）再按 A —— 球是这次访问的预算（30 颗用完访问就结束，
  `B_OUTCOME_NO_SAFARI_BALLS`），路要的是地面。

## 2. 实机走到哪了（leg1..leg6，每一趟的账）

| 趟 | 结果 | 卡在哪 | 根因 → 改法 |
|---|---|---|---|
| leg1 | fail 13.8 s | "the beast is still on the road" | 旗标置了、**身体还在**（§1.3 的端口坑）→ 加"重载"走法 |
| leg2 | fail 14.8 s | `walk(14,14)` no path | 北条与南半是两张互不相通的半场 → 用门房的两扇门 |
| leg3 | fail（197 s 处） | 15 号路：从西袋里走 (17,11) no path | 门房穿过去落在**西袋**，那里该走 (1,11) → 分支按 x 判位置 |
| leg4 | fail（197 s） | 同上（阈值/常量还没改） | `ROUTE14_SOUTH_SEAM` 47→**52**（落 (71,12)，避开跳台）+ 位置分支 |
| leg5 | fail 196 s | `take_door(24,6)` 时人在 **Center 里** | 治疗之后没 `leave_center` → `to_fuchsia` 补上、`safari_enter` 也兜底 |
| leg6 | **fail 597 s** | `safari_walk`：WEST 区 (21,12)/(19,12) 一带 **nav 反复**、最后 no path | §3：**未收**（离线 BFS 从同一格到 (12,8) 只要 11 步且不受 NPC 阻挡，实机却 1200 次 replan 都过不去） |

leg6 走到的位置（这也是下一片的入口）：**`SafariZone_West`，`safari [1, 69]` 起步、走到
(19,12) 后开始来回**，`SAFARI_BALL×30` 一颗没扔（说明 safari 的 RUN 分支没被触发、一路上
也没开战），HM03 还没拿到。它的 `first-clear-report.json` / `protocol.jsonl` 在
`/tmp/m1049/leg6/`。

## 3. 没走完的那 11 格（M1050 已收，结论见下）

> **M1050 收掉了**：这 11 格是**驱动模型**的账 —— WEST 区内部被真实的高差悬崖切成两半
> （3↔4 双向拒绝，原作/引擎一致），而神秘小屋那一半的唯一入口是 NORTH 区的**西口**
> `(10,34)/(11,34)` → WEST `(30,5)/(31,5)`；leg6 走的东口 `(21,34)` → `(38,5)` 那一半
> 根本走不到 `(12,8)`。驱动 `nav_to` 的 BFS 没有高差层，于是规划出一条穿悬崖的 61 步线、
> 被拒一步学一格墙、1200 次 replan 不收敛。修法：`get_map` 快照加 `elev` 层（crates 只加
> 这一层 + 一条单测）、`bfs`/`nav_to`/`walk`/`take_door` 加 `elev_aware` 开关（默认关，
> 旧腿不受影响）、`SAFARI_WEST_STAND` 改西口 `(11,33)`、`safari_walk` 四段全开。
> **m22 单腿现在 210.9 s 绿**（battles 21 / whiteouts 0，safari 收尾 `[1, 306]`）。
> 逐格表、原作依据、改动清单、门控与遗留见 **`docs/regression-m1050/notes.md`**。

* 失败现场：`nav_to(12,8) failed after 1200 replans at ('SafariZone_West', 21, 12)`（leg6），
  trace 里可见玩家在 **(19..25,12) ↔ (25..31,20)** 之间来回（`/tmp/m1049/leg6/protocol.jsonl`）。
* **已排除**：NPC 阻挡（WEST 区只有 4 个道具球：(17,13)/(28,14)/(27,24)/(16,27)，BFS 把它们
  全 block 掉后仍是 11 步，probe13）；地图/布局错（与参考仓库逐字节相同）；目标格是墙
  （(12,8) 在 grid 里是 '.'，probe14 会打出来）。
* **已复现（probe14）**：从干净存档 warp 到 `SafariZone_West (38,5)` 直接调驱动自己的
  `walk(12,8)`，**不需要**先在园区里走 —— 1–2 分钟就红（这次停在 (25,12)），
  `sight_tiles` 是空集（打印过），`(12,8)/(12,9)/(19,11)/(19,10)` 在 grid 里都是 '.'。
  （M1050 的结论：这个复现的**前提**不对 —— 东口那一半到不了 `(12,8)`，原作也走不到。）
* **最可疑的一层**：`nav_to` 把"按了方向但人没动"的格子学成 `learned_blocks`（frlg.py:1450
  一带），而 grid 快照只报 `is_blocked`/行为字符、**不含 elevation**（M370 的层）——WEST 区
  那条唯一走廊（(19,12)→(19,11)→(19,10)→(12,10)）里若有一格是"grid 说能走、实际 movement
  的 elevation 规则拒绝"，就会看到本片的现象：BFS 一直给出同一条路、走一步被拒、学成墙、
  再绕、再回来（trace 里 (19..25,12) ↔ (25..31,20) 的来回就是这个）。
  → **M1050 量实：正是它**（悬崖在 (19..25,11↔12) 与 (27..31,19↔20)，见 m1050 §1.2 的
  逐格表）。
* 之后才是：线性抓档（`--checkpoints scripts/playthrough-checkpoints`，22 里程碑 + 25 子边界 =
  **47 档**）→ manifest 对拍（本片已存 `evidence/manifest-old.json` 与
  `evidence/ckpt-old-hashes.json`，工具 `/tmp/m1049/diff_manifest.py`）→ 并行
  `playthrough_parallel.py --jobs 8 --budget 240 --plan auto` → **22/22**。
  （M1050 跑掉了：见 m1050 §4。）

## 4. 驱动改动（每一处 + 理由）

改动**只有 `scripts/playthrough_frlg.py`**（m01..m21 的断言与走位一条没动）：

| # | 位置 | 改动 | 为什么 |
|---|---|---|---|
| 1 | `MILESTONES` / `MILESTONE_FNS` | 加 **`m22_surf_hm`** | 表是单一真源 |
| 2 | `SUB_BOUNDARIES` | 加 4 个子边界：`m22a_route12` / `m22b_snorlax` / `m22c_fuchsia` / `m22d_safari` | 这条腿横跨 8 张地图，切点按"路 / 兽 / 路 / 园区" |
| 3 | `saffron_to_lavender` | m20 `lavender_to_saffron` 的镜像（含门房与 8 号路） | 起点在萨哈市 |
| 4 | `lavender_to_route12` / `route12_strip_out` / `route12_strip_in` / `route12_gate_bypass` | 12 号路的两半与门房 | §1.2 的地图事实 |
| 5 | `route12_snorlax` | 对话（YES/NO mchoice）→ L30 战 → 旗标/对象/可达性的三条断言 | §1.3 |
| 6 | `route12_beast_reload` | 门房两次加载 + 顺路的紫堇补给 | 端口"打完不摘对象"的坑（§1.3） |
| 7 | `lavender_pit_stop` | Center + Mart（8 瓶） | 兽半场后面没有治疗点 |
| 8 | `road_to_fuchsia` | 12→13→14→15→紫堇，15 号路**穿门房**、按 x 判东西两半 | §1.4 |
| 9 | `safari_enter` | 柜台行 → YES → ¥500/30 球/600 步 → 内闸 | §1.5 |
| 10 | `safari_walk` | CENTER→EAST→NORTH→WEST→Secret House | 西门死袋（§1.5） |
| 11 | `safari_hm03` | (6,6) 面朝上按 A，等 `FLAG_GOT_HM03` + 包里 HM03 | 服务员的 `giveitem_msg` |
| 12 | `m22_surf_hm` | 4 段 + 白屏/Replan 梯子（3 次，重跑 resume 之后的段） | 长腿 |
| 13 | `road_battle` 的 **safari 分支** | 菜单相 **RUN（index 3）** | safari 战没有 FIGHT，球是访问预算（§1.5） |
| 14 | `to_fuchsia` | 治疗后 `leave_center` | leg5 的红：人留在 Center 里，`take_door` 走不出去 |

**没动 `crates/`**；`saffron_mart` / `lavender_mart` / `road_item` 等共用件一行没改。

## 5. 门控（本片跑到的）

| 门 | 结果 | 证据 |
|---|---|---|
| `python3 -m py_compile scripts/playthrough_frlg.py scripts/frlg.py` | ok | —— |
| `cargo test -p firered-app --lib` | **1532 passed / 0 failed / 11 ignored**（48.40 s，基线同数） | `/tmp/m1049/evidence/unit-app.log` |
| `cargo test -p firered-data --lib` | **322 passed / 0 failed**（1.89 s，基线同数） | `/tmp/m1049/evidence/unit-data.log` |
| m22 单腿（`--from m21_marsh_badge --until m22_surf_hm`） | **红**：leg1..leg6 六趟，逐趟的红点与根因见 §2；**已走到 SafariZone_West (19,12)，HM03 前 11 格** | `/tmp/m1049/leg6.log`、`/tmp/m1049/leg6/first-clear-report.json`（`wall_seconds 597.0`、`battles 20`、`whiteouts 0`） |
| 内容回归（`content_regression.py`） | **没跑**（与 mGBA 串行的门；留给下一片） | —— |
| 检查点重抓 / 并行 22/22 / 负例 | **没跑**：只跑到一半会把 `scripts/playthrough-checkpoints/` 留成新旧混合，检查点集**保持原样**（42 档、`engine_commit e604a459`、`status pass`；旧 manifest 抄件在 `/tmp/m1049/evidence/manifest-old.json`） | —— |

## 6. 证据清单（`/tmp/m1049/`）

| 路径 | 内容 |
|---|---|
| `leg1.log` … `leg6.log` + `legN/first-clear-report.json` | 六趟单腿的账（§2 表逐条对应；失败的趟留了 `protocol.jsonl`） |
| `probe/probe_geo.py`、`probe2..probe13.py` | 离线地理：Lavender/Route12/13/14/15/Fuchsia 的网格与 BFS、Safari 四张图的可达集、门房的两扇门、NPC 阻挡对照 |
| `probe6.py` | "打完旗标但身体还在、重载才消失"的三段证据 |
| `probe11.py` | CENTER 区可达集图（西门死袋） |
| `probe14.py` | West 区最后 11 格的失败复现（下一片接着查） |
| `evidence/manifest-old.json`、`evidence/ckpt-old-hashes.json` | 抓档前的检查点集（42 档）与逐档 sha256 |
| `evidence/unit-app.log`、`evidence/unit-data.log` | 门控 |
| `diff_manifest.py`、`state_compare.py` | 抓档对拍 / 稳定字段对拍的工具（下一片直接用） |

## 7. 下一段入口

1. **先收 §3 的那 11 格**（West 区的 nav），让 m22 单腿绿；再抓档 + 并行 22/22。
2. m22 之后玩家在 **狩猎地带的神秘小屋**（或出园后的紫堇市，看收尾怎么切），包里 **HM03**；
   下一格是 **KOGA 道馆（粉红徽章）** —— 紫堇道馆的隐形墙迷宫（`FuchsiaCity_Gym`），
   馆里全是毒系；打完 + 徽章后是 **海路**（Route19 冲浪 → Route20 → 双子岛 Seafoam 的
   推石/瀑布 → Cinnabar），那一段第一次要用 **HM03 的 SURF**（m22 之前没有冲浪，
   Route19 的水是过不去的）。
3. 顺路可做：狩猎地带的**剩余道具**（Gold Teeth → 拿着它回紫堇把 HM04 换到手）、
   Route 12/13/14/15 漏下的道具球、16 号路那只卡比兽（需要自行车，走 16/17/18 的备选路）。
