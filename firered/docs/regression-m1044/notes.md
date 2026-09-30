# M1044 —— 连续游玩 m21：萨哈道馆 → 沼泽徽章（并把 m17 的过期断言换成最小版本）

日期：2026-09-30。仓库 HEAD `e604a459`（M1043 已提交，工作树干净）。作业单：用户点名第 3 条
（*把连续游玩延伸下去*）的下一格，也是本章最后一环：西尔佛之后街上的火箭队没了，
**萨哈道馆开门**。

**一句话**：新增 **m21（`m21_marsh_badge`）+ 3 个子边界**（`m21a_kit` / `m21b_trainers` /
`m21c_ring`），把"萨哈市 → 道馆门 → **传送阵迷宫** → 馆里七个训练家 → SABRINA → 沼泽徽章 +
TM04 → 出楼"整条链写进驱动器；`saffron_gym_door`（m17 那条"门被故事锁"的断言）按故事状态
定成**两态**：火箭队还在时证封锁，火箭队没了（m20 之后）时走**进门 + 过传送阵到 SABRINA 门口**
（不含打赢）。**状态：绿** —— 线性抓档 **21/21 / 42 档**、并行 **21/21（8 段、276.8 s）**、
m21 单腿 **PASS ×3**（40.2 / 39.4 / 84.6 s）。
**M1045 追记**：第一趟并行的 `seg08`（`m19a_out → m21`）曾红在 SABRINA 战上 —— 根因是
**端口把战斗里的"我方 HP"读成 0**（§4-0c）＋驱动侧五处（§3.3），改完复跑 **21/21**。

## 1. 这一段的分支点与配方（全部离线量过）

### 1.0 起点（m20 末态，检查点 `m20_silph_co.json`）

玩家在**萨哈市街上 (33,31)**（西尔佛门前的台阶），**钱 8016**，队伍
CHARIZARD **L48（137 血，0 血**——m20 的最后一场把它打空了**）** + ODDISH 20 / RATICATE 23 /
PIDGEY 13；包里 `X_ATTACKx2`、`REVIVEx2`、`CARD_KEY`、`MASTER_BALL`、`POKE_FLUTE`、
`NUGGETx1`、`MOON_STONEx1`…… **一瓶药都没有**（m19/m20 的尾巴喝光了）。

### 1.1 道馆门与传送阵（M1033 §5 的配方，量实并修正了两处）

* 门 `SaffronCity (46,12)`（w3）→ `SaffronCity_Gym` w1，落点 **(14,23)**（`dest_warp_id 1`）。
* 房间是 29×25 格、**九个 9×6 的小间**（3×3），小间之间只有**成对的 standing warp**
  （`SaffronCity_Gym/events.json` 的 30 个传送垫，`dest_warp_id` 直接指向本图另一块垫子），
  加上 row 23 的三块门垫。离线解（`/tmp/m1044/probe/gym_route.py`、`gym_tour.py`，读端口自己的
  `map.bin` + `attributes_primary.bin` + `events.json`，用驱动 `NAV_BLOCKED` 的同一套规则）：
  **每一跳的落点都逐块对过**（30 个垫子的 `dest_warp_id` 全部 OK）。
* **修正 ①（M1033 的走法里那条 "(14,23) 门垫 → (18,20)" 是错的）**：门垫是三块
  **(13..15,23)**，它们的 `dest_map` 是 `SaffronCity`（**出门**），不是同一张图的垫子；
  M1033 的离线解把 `dest_warp_id` 当成了本图的索引才解出那一步。真正的第一步是
  **走 (14,23) → (17,20)，按右踩 (18,20)**（B3 东口那块垫子）→ C3 `(28,23)`。
* **修正 ②（只有中间的垫子会传送）**：`(13,23)/(14,23)/(15,23)` 三块的 metatile 是
  0x285/0x286/0x287，**只有中间那块的行为是 0x65**（`(13,23)`、`(15,23)` 读 0）——
  端口（和原作的 `GetWarpEventAtPosition` 一样）只在"行为说这是 warp 的格子"上开传送，
  所以**出门只有 (14,23) 一条**（实机：站在 (15,23) 上按什么都没发生 —— m21 的第一趟就
  死在那一格）。
* **场馆里七块训练家的视线都是 sight 3 + 面朝下**：踩进他那条 3 格视线才会开战
  （`trainerbattle_single`）。视线与房间几何合起来决定了"哪条走廊可以只穿不打"：
  C2 的 x24 上 Tyron 的**身体** + 视线封住了 row 10 的横穿，绕行要**走 row 14**。

### 1.2 门票与两趟结构（`m21a_kit` / `m21b_trainers` / `m21c_ring`）

M1044 的第一版（一趟走完）量出两件事：

* **一次白屏 = 钱清零**：`whiteout_money_loss` = 等级×4×徽章倍率（4 徽章时 ≈ ¥19k），
  8016 的钱一次全没（抓档那趟的第一版 leg2/leg3/leg5 都是这样烂掉的），**所以这一腿
  不能靠白屏兜底**；
* **馆里的账是"一场一药"**：CHARIZARD 48 对上 L31-38 的 PSYCHIC/CHANNELER，一场
  2-4 只怪要 4-8 个回合、挨 50-100 点伤害，一瓶 HYPER_POTION 回满 137。

所以 m21 的配方是**两趟**：先把钱变成药（`m21a_kit`：Center 治疗 + 商店**卖 Nugget**
—— `shop_sell` 是端口 mart 的 SELL 面，半价 ¥5000 —— 再买 **HYPER_POTION ×10**），
`m21b_trainers` 一趟把**七个**训练家打完（**便宜的先打**：Preston 1 只、Stacy 1 只先给
CHARIZARD 升级 48 → 49-50，再打 Tasha 3 只 / Amanda 2 只 / Johan 4 只 / Tyron 2 只 /
Cameron 3 只），出楼；`m21c_ring` 再治疗 + 补药（这一趟的钱来自刚刚赢的奖金），
第二次进馆走**直达 SABRINA 门口的 5 跳**，X 物品前奏（`silph_boss`：X ATTACK ×2）
＋ SABRINA，拿徽章 + TM04，出楼，回 Center，落点在道馆门口 **(46,14)**。

### 1.3 传送阵逐跳表（实现里的 `GYM_TOUR` / `GYM_TO_SABRINA` / `GYM_OUT_OF_*`）

一行 = 一跳；`pad` 行是"approach 格 + 按键"，**踩上去的格子才是传送垫**。

```
tour（七个训练家，便宜的先打）：                ring（第二次进馆，直达 SABRINA 门口）：
(14,23) 走 →(17,20) 按右 (18,20) → (28,23) C3   (14,23) 走 →(17,20) 按右 (18,20) → (28,23)
(28,23) 走 →(28,21) 按上 (28,20) → (28,12) C2   (28,23) 走 →(28,21) 按上 (28,20) → (28,12)
(28,12) 走 →(28,14)→(21,14)→(21,12)              (28,12) 走 →(28,14)→(21,14)→(21,12)
(21,12) 按左 (20,12) → (20,4) C1                (21,12) 按左 (20,12) → (20,4) C1
(20,4) 走 →(20,6) 按下 (20,7) → (0,4) A1        (20,4) 走 →(20,6) 按下 (20,7) → (0,4) A1
(0,4) 走 →(4,4) 开 PRESTON 的战                   (0,4) 走 →(0,6) 按下 (0,7) → (18,15) B2
(4,4) 走 →(7,7) 按右 (8,7) → (0,15) A2          (18,15) 走 →(14,12)：SABRINA 的搭话位
(0,15) 走 →(4,13) 开 STACY 的战
(4,13) 走 →(7,15) 按右 (8,15) → (8,23) A3
(8,23) 走 →(4,21) 开 TASHA 的战
(4,21) 走 →(1,23) 按左 (0,23) → (16,7) B1
(16,7) 走 →(14,5) 开 AMANDA 的战
(14,5) 走 →(16,5) 按上 (16,4) → (8,4) A1
(8,4) 走 →(0,5) 按上 (0,4) → (20,7) C1
(20,7) 走 →(24,5) 开 JOHAN 的战
(24,5) 走 →(20,5) 按上 (20,4) → (20,12) C2
(20,12) 走 →(24,12) 开 TYRON 的战
(24,12) 走 →(27,12) 按右 (28,12) → (28,20) C3
(28,20) 走 →(24,21) 开 CAMERON 的战
(24,21) 走 →(28,22) 按下 (28,23) → (18,20) B3
(18,20) 走 →(14,22) 按下 (14,23)：门垫 → 萨哈市 (46,12)
```

`/tmp/m1044/probe/gym_tour.py` 会把每一条 `walk` 的 BFS 路径和**还没打的训练家的视线**
对一遍（"这趟走位会撞上谁"），tour 的七场**正好**按 Preston → Stacy → Tasha → Amanda →
Johan → Tyron → Cameron 的顺序触发，别的行一条不碰（证据 `/tmp/m1044/evidence/gym-tour.txt`）。

### 1.4 SABRINA 的战斗账（单腿那趟）

她的队伍（`assets/trainers.json` 的 `LEADER_SABRINA`）：KADABRA L38 / MR_MIME L37 /
VENOMOTH L38 / **ALAKAZAM L43（PSYCHIC + RECOVER + CALM MIND）**，自带 HYPER_POTION×2 +
FULL_HEAL。我们的账（leg7 日志）：

```
进场 CHARIZARD L50 143/143，药 9 瓶，X_ATTACK ×2
silph_boss：先 GUARD_SPEC（包里没有，跳过）→ X ATTACK ×2（各花一回合，对手白打两下）
打完：药 9 → 5（4 瓶 = 她四只怪各 1 瓶上下），CHARIZARD 143/143、trainers 101 → 102，
      money 1096 → 5396（她的奖金），包尾 ['CARD_KEYx1','MASTER_BALLx1','HYPER_POTIONx5','TM04x1']
```

（`X ATTACK ×2` 是 m20 §8.2 的"叠层"原样复用：ALAKAZAM 会 RECOVER，攻击叠两层才追得上
它的回血；她的 PSYBEAM/GUST 打 CHARIZARD 每发 25-45，143 血够撑到两瓶之间。
**§3.3 把它改成了"叠三发 + 只出物攻半"**：那一趟的账量出两件事 —— 进战斗时包里只有
4 发 X ATTACK（只叠得上 2 发），而且**叠了物攻却一直打 EMBER（特攻）**，
叠层整场没花出去；改后进战斗 6 发、叠 3 发（×2.5）、出招收窄到 CUT ≈ 107/发。）

### 1.5 断言（m21 尾巴）

`FLAG_DEFEATED_SABRINA` + `FLAG_BADGE06_GET`（沼泽徽章）+ `FLAG_GOT_TM04_FROM_SABRINA`
（或端口的 `TM04` 故事旗标）+ **包里 TM04 == 1**、四枚旧徽章仍在、**恰好五枚徽章**
（KOGA 那枚是后面剧情的事）、`trainers > trainers0`（真打了）、落点 (46,14)。
`m21b_trainers` 自己的断言是**七个都被打**：`gym_fight` 返回"这一趟**是我**打掉的他"
（走位踩到他的视线行 ∧ 端口 `defeated_trainers` 计数 +1），ladder 的第二趟/从
`m21b_trainers` 之后 resume 的段会把已经倒下的行读成"安静"（`M568`：倒下的训练家留着
身子、不留视线），那种情况由 `resumed_past` 放行——计数留给尾巴那条。

## 2. 驱动改动（每一处 + 理由）

改动：`scripts/playthrough_frlg.py`（新腿 + 3 张走位表 + 11 个新件 + `saffron_gym_door`
的两态化）、`scripts/frlg.py`（新件 `shop_sell` + `shop_buy` 的 SELL→BUY 回切）。
**m01–m16、m18–m20 一条断言没动**（`git diff` 里那些段的 `require(` 旧行一条没删）。

| # | 位置 | 改动 | 为什么 |
|---|---|---|---|
| 1 | `MILESTONES` / `MILESTONE_FNS` / docstring | 加 **`m21_marsh_badge`** | 表是单一真源 |
| 2 | `SUB_BOUNDARIES` | 加 m21 的 **3 个子边界**（`m21a_kit` / `m21b_trainers` / `m21c_ring`） | 这条腿自己有三段（买药 / 七场 / 领队），`--plan auto` 要在 ≤240 s 里切得开 |
| 3 | `saffron_gym_door`（m17 的件，**两态化**） | 火箭队还在（`FLAG_HIDE_SAFFRON_ROCKETS` 未置位）→ 原来的封锁断言（守卫是 `…RocketGrunt3`、门口唯一踏板 `reachable(npcs=True) == False`）；火箭队没了（m20 之后）→ `gym_walkthrough`：进门 + 过传送阵到 SABRINA 门口 + 原路出楼，**不打** | 作业单 §要做的第 2 条：把"门被故事锁"这条**过期断言**换成最小版本（进门 + 传送阵，不含打赢）；两条分支的判据是**故事自己写的旗标**，不是猜 |
| 4 | `gym_walkthrough`（新件，§2 的复用面） | m17 的 open 分支用它；它自己只用 m21 的走位表 | 走法只有一份（量过的那份） |
| 5 | `GYM_*` 常量 + `GYM_TRAINER_ROWS` | 门 / 落点 / SABRINA / 七条视线行 | §1.1、§1.3 的离线量测 |
| 6 | `GYM_TO_SABRINA` / `GYM_TOUR` / `GYM_OUT_OF_A1` / `GYM_OUT_OF_B2` | 逐跳表（walk/pad/fight/out 四类行） | §1.3；每一跳都离线对过 |
| 7 | `gym_kit` / `gym_field` / `gym_step` | 馆里的场地循环（= `hideout_field`，`lead_only` 留给队长）与"包里真有的瓶子" | 训练家 L31-43；`walk` 自己的 `road_battle` 默认会让后备喝药（M1043 §4.2） |
| 8 | `gym_pad` | 一跳一验（落脚点 + 站立不动）；幂等 | 传送垫 = standing warp，踩上去才是乘车 |
| 9 | `gym_fight` | 走进训练家的视线行、**由计数证明这一场真的打了**；倒下的行读成安静（M568） | §1.5 |
| 10 | `gym_out` / `gym_enter` | 出门（**只有 (14,23) 会传**）与进门（幂等、从 Center/街上都能接） | §1.1 修正 ② |
| 11 | `shop_sell`（`frlg.py`）+ `saffron_mart(..., sell=…)` | 商店的 SELL 面：走行、读 prompt 的道具名（走错行就 B 退出再下移一行）、量到整摞、答 YES、翻收据；买之前先把 `sell` 里点名的行卖掉 | §1.2：钱是这一腿的瓶颈（Nugget ¥10000 → 半价 ¥5000） |
| 12 | `shop_buy` | 进入 SELL 面时先切回 BUY | 同一次进店卖完再买，tab 还停在 SELL（leg4 实测：买 0 瓶） |
| 13 | `m21_marsh_badge` | 这条腿 + 3 个子边界 + 白屏/Replan 双梯子（含 m20 §8.5 的"走到自己的 resume 边"） | —— |

**明确没改的**：m01–m16、m18–m20 的断言与走位、`--output` 口径、`--checkpoints`/`--from`/
`--until`/子边界语义。**没动 `crates/`**。

## 3. 抓档与并行

```
FRLG_ENGINE_COMMIT=$(git rev-parse HEAD) \
  python3 scripts/playthrough_frlg.py --checkpoints scripts/playthrough-checkpoints \
  --output /tmp/m1044/capture-linear            # 21 里程碑 + 21 子边界 = 42 档
python3 scripts/playthrough_parallel.py --jobs 8 --budget 240 --plan auto \
  --output /tmp/m1044/parallel                  # 门控 21/21
```

**重抓的三趟**（同一命令；前两趟都红在驱动 bug 上，见 §4 的 0/0b）：

| 趟 | 起止 | 结果 | 红点 |
|---|---|---|---|
| 1 | 2026-09-30 23:57 – 2026-10-01 00:19 | **fail**（1302.2 s、21 个里程碑里的 11 个） | `m10_cascade`：m21 的新件 `gym_enter` 盖掉了华蓝道馆的同名件（§4-0） |
| 2 | 00:21 – 00:47 | **fail**（1778.1 s、20/21 里程碑 —— m17 绿、m18/m19/m20 全绿） | `m21b_trainers`：白屏把一趟 lane 打断，"这一趟碰了哪几行"丢账（§4-0b） |
| 3 | 00:47 – 01:17 | **PASS**（1778.5 s、**21/21**、501 战 / 20 白屏、**42 档**） | —— |

**第 3 趟之前的两处驱动改动**：`gym_enter` → **`saffron_gym_enter`**（重名）、
`the_trainers` 的七个断言改成**存档计数**（`trainers >= trainers0 + 7`）。
改后单腿 **PASS 39.4 s**（leg8）。

**第 3 趟（最终那份）**：`scripts/playthrough-checkpoints/` **42 档** = 21 里程碑 + 21 子边界
（m21 的四个：`m21a_kit` / `m21b_trainers` / `m21c_ring` / `m21_marsh_badge`），
manifest 的 `engine_commit e604a459`、`captured_at 2026-10-01T01:17:23+08:00`、`status pass`。
m21 自己的逐档时间与落点（manifest 的 `leg_seconds` / `map,x,y`）：

```
m21a_kit         3.0s  SaffronCity (40,21)      ← 商店门口（卖 Nugget + 买 10 瓶）
m21b_trainers   33.4s  SaffronCity (46,13)      ← 七个训练家打完、出楼
m21c_ring        5.3s  SaffronCity_Gym (14,12)  ← 再进馆、到 SABRINA 的搭话位
m21_marsh_badge  9.1s  SaffronCity (46,14)      ← 徽章 + TM04、出楼、Center
```

**新旧 sha256 的对拍**（`evidence/manifest-diff.txt`，工具 `/tmp/m1044/diff_manifest.py`）：

| 集合 | 档数 | 结果 |
|---|---|---|
| m01..m20（20 个里程碑档）+ 18 个子边界 | 38 | **`unchanged 38, moved 0`**（逐档字节相同 —— 本片改的件全在 m20 之后，且引擎同源） |
| 新增 | 4 | `m21a_kit` / `m21b_trainers` / `m21c_ring` / `m21_marsh_badge` |
| 消失 | 0 | —— |

（`m17_saffron_city` 也在那 38 个里：sha `8a5f83421300`、21446 B 逐字节不变 —— **两态化的
`saffron_gym_door` 在 m17 那一刻走的是原来那条火箭队分支**，状态没动。）

### 3.1 m21 自己的逐档时间与落点

```
m21a_kit        SaffronCity (46,14)?? → 见 manifest：落点是商店门口那条街
m21b_trainers   SaffronCity (46,13)   ← 出楼（step_off_warp 之后）
m21c_ring       SaffronCity_Gym (14,12) ← SABRINA 的搭话位
m21_marsh_badge SaffronCity (46,14)
```

### 3.2 稳定字段对拍 / 负例

**并行（`--plan auto`）第一趟（修 §3.3 之前）：20/21**：计划 **8 段**（`--jobs 8`；切点来自
manifest 的逐档时间），**7 段绿、`seg08_m21_marsh_badge` 红**、`exit 1`；整场墙钟
**275.9 s**、`sum_segment_seconds` 1388.7 s、最慢段 = `seg06_m13_captain_hm01` 275.3 s、
`battles 505 / whiteouts 13`（求和、只报不断言）。证据 `/tmp/m1044/parallel.log`、
`parallel/segments.json`、`parallel/first-clear-report.json`。

**并行第二趟（§3.3 的六处改动之后）：8 段全绿、21/21、exit 0**；整场墙钟 **276.8 s**、
`sum_segment_seconds` 1372.9 s、最慢段 = `seg06_m13_captain_hm01` **276.0 s**、
`battles 506 / whiteouts 10`（求和、只报）。`seg08_m21_marsh_badge`（`m19a_out → m21`，
3 个里程碑）**156.2 s 绿**（43 战 / 1 白屏）—— 证据 `/tmp/m1044/parallel2.log`、
`parallel2/segments.json`、`parallel2/first-clear-report.json`。

**并行第三趟（交付树上的最终复跑）：8 段全绿、21/21、exit 0**；整场墙钟 **317.6 s**、
`sum_segment_seconds` 1571.2 s、最慢段 = `seg06_m13_captain_hm01` **316.9 s**、
`battles 506 / whiteouts 10`；`seg08_m21_marsh_badge` **178.4 s 绿**（43 战 / 1 白屏）——
证据 `/tmp/m1044/parallel3.log`、`parallel3/segments.json`。

**`seg08` 的红线（`m19a_out → m21`，180.8 s、42 战 / 4 白屏）**：这一段把 m19/m20/m21
串在一起跑，m19/m20 都绿（`20/21` 里的 20），红在 **m21 的 SABRINA 战**：

```
[gym] the city's own kit: money 3512, bag [HYPER_POTIONx10, …]      ← 卖了 Nugget、买满 10 瓶
[gym] 七个训练家全倒（47 → 49 级，9 瓶药剩）→ the leader's own kit: money 1192, HYPER_POTIONx9
[silph] the X-item prelude (2x X_ATTACK) → [gym] attempt 1/3: whiteout（SABRINA 战里队长倒下）
```

**队长倒在她的 ALAKAZAM 上**（逐帧账见 `parallel/segments/seg08_m21_marsh_badge/protocol.jsonl`：
PSYCHIC 75-80 一发 + SUPERSONIC/PSYBEAM 的混乱 + 她的 RECOVER/CALM_MIND 拖回合），
白屏把 1.2 万的**钱清零**（4 徽章时 `level×4×倍率` 直接吃掉整包），于是 attempt 2/3
**一瓶药都没有**、X ATTACK 也只剩 2 发 → 三次全灭 → 腿红。这一段与抓档那趟的差别只在骰子：
抓档/leg7/leg8 的同一条腿用 **4 瓶药** 就赢了（§1.4 的账）。

**这条红线接下来是怎么收的**：见 **§3.3** —— 端口那一处"战斗里我方 HP 读成 0"（§4-0c）
是主因，加上驱动侧五处（叠 3 发 X ATTACK、只出物攻半、按需卖道具的采买、mart 早退要走出
店、`shop_sell` 不走 CANCEL 行）与梯子 3 → 5 次；改完 `seg08` 连跑两趟 PASS、并行两趟 21/21。
（另一个仍留着的候选：`best_move` 的打分没有攻方的攻/特攻与招的物/特分类 —— 本片用
`style="physical"` 只收窄了 m21 的 Boss 战，没有动共用件的默认行为；要动它就得重验所有腿、
单开一片。）

### 3.3 让 `seg08` 转绿的六处改动（M1045 追记）

`seg08` 的那条红线不是"钱/药不够"一句话能收的，逐帧量下来是**四件事**：

| # | 量到的事实 | 改动 |
|---|---|---|
| 1 | **端口把"战斗里我方 HP"读成 0**（`battle.hp 0 / max 143`）：SABRINA 的第二只怪换上来的那一帧起，一直到她的第三只倒下，读回来的 `hp` 都是 0，而同一帧的队伍行里 CHARIZARD 还是 143。驱动只读战斗字段 ⇒ **剩下 8 瓶药一瓶都不再喝**（那趟只喝了 2 瓶、队长的血一路见底死在 VENOMOTH 上） | `road_battle` 的喝药判据：战斗字段读到 0 而"血条 max 就是队长"时，改读**队伍行**（同一只怪的真实 HP）。端口的根因留 §4-4 | 
| 2 | 出场那瓶药花了、X ATTACK 也花了，**却打在 EMBER（特攻）上** —— X ATTACK 叠的是**物攻**段，EMBER 是 Gen 3 的"特殊"半（按**属性**分：FIRE 特攻），叠层全程没花出去（`best_move` 的分数只吃"威力×属性相性×命中"） | 新增 `best_move(g, foe, style=...)`（Gen 3 的物/特按属性表）＋ `road_battle(style=...)` ＋ `silph_boss(boosted_style=...)`：**X ATTACK 真的叠上了才**把出招收窄到物攻半（m20 的调用不传，走位与它那份档原样） |
| 3 | 进战斗时包里只有 2-4 发 X ATTACK ⇒ `silph_boss` 只叠 2 发（×2.0），而她的 ALAKAZAM 会 RECOVER | 新增 `the_x_items`：包里 X ATTACK < **6** 时走一趟**彩虹百货 5F**（`celadon_x_items`）补满 ⇒ 叠 3 发（×2.5，CUT ≈ 107/发） |
| 4 | 一次白屏把钱包清零（4 徽章时罚金吃掉整包）⇒ 重试**无药无钱**，剩下两次全是裸打 | `the_kit` 不再假定钱包：**按需卖**（`GYM_SELL_ORDER`：Nugget → TM19/TM03/TM28×2/TM34/TM39，半价、卖到够 8 瓶为止，模拟付款而不是重复读钱包），先补 X 物品再买药（`GYM_MIN_BOTTLES=4` 给药留地板）⇒ 重试也能重新武装 |
| 5 | **`saffron_mart` 的早退把人留在了柜台里**（包里已经够 8 瓶时直接 return，玩家站在店员面前；下一跳读到 `SaffronCity_Mart` 就 `Replan`） | 抽出 `leave_mart`，早退也走它 |
| 6 | `shop_sell` 的两处：走行会走到列表末尾的 **CANCEL 行**（A 一下就把店关了）、以及**卖不掉的道具**（MOON_STONE 在端口的道具表里价格是 0，`sellable` 是"有价、非关键"的过滤） | 走行改成"先 UP 顶到第一行、再一行一行下走"，行数按**可卖集合**算，绝不碰 CANCEL 行；`GYM_SELL_ORDER` 里不再放卖不掉的东西 |

**外加**：m21 自己的白屏梯子 **3 → 5 次**（这一腿唯一"叠不掉"的就是领队战：她的
ALAKAZAM 有 RECOVER/CALM_MIND、VENOMOTH 有 SUPERSONIC，driver 控不了；每次重试都在
Center 回满、并能从预留里重新武装 —— 梯子严格优于骰子）。

**检查点集要不要重抓？**：这六处都落在 **m21 腿自己的代码**（m20 档"之后"的走线），
m01..m20 的 38 个档与四份 m21 档**字节未动**；并行第二趟就是拿这份档集跑绿的（21/21）。
严格意义上，那四个 m21 子边界档是**改动前**的 m21 代码留下的状态（包里 10 瓶药 + 2 发
X ATTACK 的那套 kit）—— 它们仍是这条 lane 上的**合法落点**（从 `m21a_kit` / `m21b_trainers`
/ `m21c_ring` 起跑的段自己能补齐：kit 会在钱包允许时补 X 物品、`the_ring` 会补药），
只是与"新代码现在会留下的那套"不同；谁要字节级一致的 m21 子边界，下一片按 `RECAPTURE_WHEN`
的第一条重抓一次即可（重抓后并行门要跟着重跑）。

**验证**：`seg08` 的复现（`--from m19a_out --until m21_marsh_badge`）**连跑两趟 PASS**
（159.0 s / 159.3 s，各 43 战 / 1 白屏，m19+m20+m21 全到；第二趟 hers 是**第一趟就赢**的）——
`/tmp/m1044/seg08a.log`、`seg08b.log`；并行门见下。**最终树上的单腿**（`leg12`，84.5 s PASS）
把"预留"这条也验实了：attempt 1 是骰子（6 发 X ATTACK + 8 瓶药也可能输），白屏后
`the_kit` 把 **TM19/TM03/TM28×2/TM34/TM39 一次卖掉**（¥8000）→ 重新武装到 **6 发 X ATTACK +
8 瓶药** → attempt 2 赢下徽章（日志里两段 kit 的账可查）。

**稳定字段对拍**（`evidence/state-comparison.txt`，线性抓档 vs 并行第三趟）：
**21 个里程碑的 `map`/`x`/`y` 逐格全等**（m21 两边都是 `SaffronCity (46,14)`）；
`dex` 在 m08 / m13 / m20 / m21 差一只（路上遇到的野怪不同 —— `rng_note` 的口径）。
第一趟并行那段还是红的（20/21，见上），§3.3 改完之后两趟并行都齐。

* **更早的档必须红**：拿 `m17_saffron_city.json`（火箭队还在、四枚徽章、队伍 L39）冒充
  `m20_silph_co` 的起点跑 m21 → **exit 1**（门口 (46,13) 上站着 `…RocketGrunt3`，
  `saffron_gym_enter` 的走位到不了）：**exit 1**、4.9 s，
  `the gym's walk to (46, 13) never came: ('SaffronCity', 47, 13) (nav_to(46,13) failed after 40 replans)`
  —— 日志 `/tmp/m1044/negative.log`（旧代码，4.9 s）与 `/tmp/m1044/negative2.log`
  （**最终树，14.5 s** —— kit 照新逻辑走完：卖 Nugget、彩虹补 X ATTACK 到 6、买 8 瓶，
  才在门口红）、假档目录 `/tmp/m1044/ckpt-early/`。

## 4. 这一轮照出来的坑（驱动侧 + 端口侧；`crates/` 本片不动）

0. **驱动的跨腿回归**（第一次重抓 1302.2 s 处红）：m21 的新件一开始叫 **`gym_enter`**，把 M1016 起就有的
   **同名件**（华蓝道馆的进门件，`m10_cascade` 在用）**盖掉了** —— 单跑 m21 是绿的
   （m21 自己走自己的），**抓档那趟在 m10_cascade 上红**：
   `Replan: plan stale: m21 cannot reach Saffron's gym from ('CeruleanCity', 22, 19)`
   （第一次重抓 1302.2 s / 21.7 分钟处，证据 `/tmp/m1044/capture-linear.log` 的那一行与
   `first-clear-report.json` 的 traceback：`m10_cascade` → `gym_enter` → 那句 m21 文案）。
   改名 `saffron_gym_enter` 后重抓。教训：**腿名/件名一律带自己的前缀**，而"单腿绿"证明不了
   别人没被盖掉 —— 线性抓档（跑全表）是唯一会撞出它的门。顺带扫了一遍：
   `playthrough_frlg.py` 顶层里**还有一处同类重名**（`route7_to_celadon`，m16 段与 m18 段
   各定义一次，后者生效，M1016/M1037 起就在），两条腿都绿，本片不动它（有它自己的历史，
   改了 m16/m18 都要重验）。

0b. **"七个都打了"的证据不能用"这一趟碰了哪几行"**（第二次重抓在 m21 上红）：白屏会把一趟
   lane 打断，`gym_lane` 的返回值（这一趟触发了哪几行）就丢了前半趟的账 —— 抓档那趟：
   前四个在 attempt 1 打掉、白屏发生在 JOHAN 的仗里，attempt 2 又打掉三个，集合里只剩
   三个，而 `trainers` 计数 94 → 101 全对。改成**存档自己的计数**
   （`st["trainers"] >= trainers0 + 7`）作断言，"这一趟碰了哪几行"只当报告 —— 计数是
   幂等的，白屏重试、从子边界 resume 都对（leg8 用它跑 PASS 39.4 s）。

0c. **战斗里的"我方 HP"会被读成 0**（端口侧，待修；这是 `seg08` 那条红线的**主因**）：
   SABRINA 的第二只怪换上来的那一帧（`LEADER SABRINA sent out VENOMOTH!` 前后）起，
   debug 状态的 `battle.hp` 一直是 **0**（`max` 仍是队长的 143、队伍行里 CHARIZARD 也还是
   143），直到她的第三只倒下才恢复 —— 逐帧账见 §5 里 `leg10` 的现场。驱动原来只读战斗
   字段 ⇒ 喝药判据 `hp > 0` 不成立 ⇒ **其余 8 瓶药一瓶没喝**，队长死在 VENOMOTH 上。
   本片在驱动侧绕开（`road_battle` 在"战斗字段 0 且血条 max 是队长"时改读队伍行），
   **根因留在端口**（`battle.rs`/`game.rs` 的 `b.player.hp` 与换人流程）。

1. **`DREAM EATER` 在"目标醒着"的失败路径上会把战斗挂死**（端口侧，待修）：
   抓档前的那趟（`/tmp/m1044/leg2`）里，CHANNELER AMANDA 的 HAUNTER 对我方的
   **RATICATE（NORMAL，只剩 STRUGGLE）**用了 DREAM EATER —— 目标没睡着，端口走
   `plan_turn` 的 `EFFECT_DREAM_EATER` 失败分支（`battle.rs:10135`：0 伤害 +
   `"It wasn't affected!"`），然后战斗停在 `phase: resolving`：
   `move_anim` 一直不结束（`StrikeBeat::Anim` 的持有条件），`beat.t` 从 13 涨到 269
   再从头涨，8000 次按 A 一帧都没推进。**AI 为什么挑它**：GHOST 的 LICK 对 NORMAL
   是 0×，NORMAL 的招对 HAUNTER 也是 0×，两侧都只剩"没效果的招"时，DREAM EATER
   （AI 打分 -8，但比 0 伤害的招高）就成了它的选择 —— 也就是说
   **"NORMAL 系后备 对上 GASTLY/HAUNTER"** 这个组合一出现就可能挂死。
   证据：`/tmp/m1044/evidence/leg2-battle-stall.txt`（逐帧的 `phase/beat/msg`）、
   `/tmp/m1044/leg2/first-clear-report.json` 的 `error`。
   本片在**驱动侧**回避（把队长养住、别让后备上场：见 §1.2 的账），根因留给端口。
2. **道馆门垫的"行为"是其一半**：`(13..15,23)` 三块都挂着 `SaffronCity` 的 warp
   事件，但只有中间那块 metatile 的行为是 0x65 —— 出门只有一条路（§1.1 修正 ②）。
   这是**地图事实**（端口与 ROM 同），不是驱动的坑：走位表按行为写。
3. **marT 的 SELL 面**：端口有（半价、`L`/`R` 翻 tab、数量的 `…Okay?` 确认），
   驱动的 `shop_sell` 是新件；一个坑：**买卖同一次进店时 tab 要切回来**（§2 第 12 条）。

## 5. 门控（本片跑到的）

| 门 | 结果 | 证据 |
|---|---|---|
| `python3 -m py_compile scripts/playthrough_frlg.py scripts/frlg.py` | ok | 本片 |
| m21 单腿（`--from m20_silph_co --until m21_marsh_badge`） | **PASS ×4**（**40.2 / 39.4 / 84.6 / 84.5 s**，各 8 战；前两趟 0 白屏，后两趟（§3.3 的改动后）各 1-2 白屏但梯子收住、落点/包尾/徽章逐字段相同） | `/tmp/m1044/leg7.log`、`leg8.log`、`leg11.log`、`leg12.log` 与各自的 `first-clear-report.json` |
| `seg08`（`--from m19a_out --until m21_marsh_badge`）×2 | **PASS / PASS**（159.0 / 159.3 s，43 战 / 1 白屏） | `/tmp/m1044/seg08a.log`、`seg08b.log` |
| `cargo test -p firered-data --lib` | **321 passed / 0 failed**（1.91 s，最终树上再跑） | `/tmp/m1044/evidence/unit-data2.log`（首跑 `unit-data.log`） |
| `cargo test -p firered-app --lib` | **1511 passed / 0 failed / 11 ignored**（51.38 s，最终树上再跑） | `/tmp/m1044/evidence/unit-app2.log`（首跑 `unit-app.log`） |
| 内容回归（`content_regression.py`） | **37 pass / 0 fail**、exit 0 | `/tmp/m1044/evidence/content2.log`（首跑 `content.log`） |
| 检查点重抓（21 里程碑 + 21 子边界） | 见 §3 | |
| `playthrough_parallel.py --jobs 8 --budget 240 --plan auto` | 第一趟 **20/21**（`seg08` 红）→ 六处改动后 **21/21、exit 0**（8 段、276.8 s）→ **交付树上再跑 21/21**（8 段、317.6 s） | `/tmp/m1044/parallel2.log`、`parallel3.log` 与各自的 `segments.json` |
| 负例（m17 的档冒充 m20 起点） | **exit 1**（火箭队还堵着门口，进门走位到不了 (46,13)；最终树复跑 14.5 s 同样红） | `/tmp/m1044/negative2.log`（首跑 `negative.log`） |
| **完整电池（21 阶段，父代理复核跑）** | **全部阶段 PASS、31 分 13 秒**；`oracle` 895 s（**全 79 场景严格**，唯一非零仍是 `battle_transition_trainer` 2 px）、`playthrough` **318 s / 21/21**（battles 506 / whiteouts 10，只报）、`move_anim` 四层 PASS | 证据 `/tmp/m1044/battery/`，日志 `/tmp/m1044/battery-run.log` |

## 6. 下一段入口（12/16 号路的卡比兽 / 双子岛 / 狩猎地带）

**（M1045 追记：`seg08` 的 SABRINA 红线已按 §3.3 收掉 —— 并行第二趟 21/21。
下面这段是红线还在时的原始记录，留作账。）**

m21 之后玩家在**萨哈市 (46,14)**（道馆门口），五枚徽章（少 KOGA 的粉红徽章与
BLAINE/GIOVANNI 的），包里 `TM04`、`X_ATTACKx2`、`HYPER_POTIONx5`、`POKE_FLUTE`、
`MASTER_BALL`。**POKé FLUTE 的用处还没走**：

1. **12 号路的卡比兽**（`Route12`，从紫堇镇南边下去）：原作要在它面前用 **POKé FLUTE**
   （`Route12/scripts.inc` 的 `…SnorlaxNoPokeFlute` 分支）才开 12/13/14/15 号路那一片，
   狩猎地带与**冲浪**都在它后面；
2. **16 号路**（彩虹市西边）的那只同理（`Route16`）；
3. **双子岛（Seafoam）**与**狩猎地带（Safari Zone）**：需要冲浪/怪力，先把卡比兽放倒。

## 7. 证据清单（`/tmp/m1044/`）

| 路径 | 内容 |
|---|---|
| `leg1.log` … `leg7.log`、`legN/first-clear-report.json` | m21 的迭代趟：leg1 是 `row[2]` 解包 bug（3.4 s），leg2 是 DREAM EATER 挂死（§4.1），leg3/4 是卖了 Nugget 但 `shop_buy` 没切回 BUY tab（买 0 瓶），leg5 是 `gym_out` 从 A1 直接走去门口（无路），leg6 是站上 (15,23) 没传送（§1.1 修正 ②）；`leg2/protocol.jsonl` 保留（失败趟的逐帧协议） |
| `evidence/leg2-battle-stall.txt` | DREAM EATER 挂死的逐帧账（`phase/beat/msg`） |
| `probe/gym_route.py` `probe/gym-route.txt` | 传送阵离线解（30 个垫子的落点 + 从门到 SABRINA 门口的走法） |
| `probe/gym_tour.py` `evidence/gym-tour.txt` | 重排后的两趟走位逐行验证（每条 walk 的 BFS 路径 vs 未打的视线） |
| `evidence/manifest-old.json` | 重抓前的 manifest（sha256 对拍用） |
| `capture-linear.log`、`scripts/playthrough-checkpoints/manifest.json` | 重抓那趟 |
| `parallel.log` / `parallel/segments.json` | 并行门 |
| `evidence/state-comparison.txt` | 线性 vs 并行的 `map`/`x`/`y` 对拍（21/21 全等） |
| `evidence/` 其余 | 门控日志（app/data/content）、`manifest-diff.txt` |
