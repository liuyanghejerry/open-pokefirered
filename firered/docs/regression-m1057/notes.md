# M1057 —— m25 跑绿：红莲道馆（SECRET KEY 门 + 六道答题门）→ BLAINE → 火山徽章

日期：2026-10-02（跨零点，抓档 00:13 结束）。仓库 HEAD `c5ab8b3f`（M1056 之后）。作业单：M1057 —— 把连续游玩
从 m24 推到 m25（红莲道馆 → BLAINE → 第 7 枚徽章），顺手量清"钥匙门 + 答题门"。

**状态：绿（25/25）** —— 路线与机制见 §1，改动见 §2，量到的机制见 §3，端口缺口与
修掉的那一处引擎 bug 见 §4，实机数字见 §5，抓档对拍见 §6，门控见 §7，遗留见 §8。

## 1. 路线与机制

### 1.1 出大宅：雕像状态机要走**两遍**（一层一次），而且不能再打野

m24 交班时（`m24_secret_key` 检查点）玩家在 `PokemonMansion_B1F (5,6)`，SECRET KEY
在手，`FLAG_POKEMON_MANSION_SWITCH_STATE` **立着**，队伍是 **4/5 濒死**
（CHARIZARD 0/156、ODDISH 0、RATICATE 0、PIDGEY 0、HORSEA 18/18），
其中 CHARIZARD 与 HORSEA 各挂着一个**中毒**状态（m24 那趟下海留下的账）。

**出路的形状（本片量实的第一件事）**：雕像开关在 **B1F 与 1F 各锁着半条路**，
两层的 OnLoad 都只在自己那一层重放"flag 立着"的那组 metatile：

| 状态 | B1F（`PressSwitch_B1F` / `ResetSwitch_B1F`） | 1F（`PressSwitch_1F` / `ResetSwitch_1F`） |
|---|---|---|
| flag **立** | (33..35,20..21) 是**墙**、(16,26..30) 是墙；(12,8..12) 的 (12,10)(12,11) 是地板 | (27..29,25..26)、(32..34,25..26)、(22..24,10..11) 是地板 |
| flag **落** | (33..35,20..21) 是**地下室地板**、(16,28..30) 是地板；(12,10..12) 是墙 | (31..33,18..19) 是地板；(27..29,25..26) 等变墙 |

驱动自己的 BFS（`walkability` 网格来自 `get_map`）量的分量：

* B1F：flag 立 → 从 (5,6) 出发的分量 **422 格**（y 只到 22，**到不了 (33,29) 楼梯**）；
  flag 落 → **577 格**，楼梯在里面。
* 1F：从 B1F 楼梯落点 (25,28) 出发，flag **落** → **121 格**（既到不了 (8,33) 前门、
  也到不了 (34,33)/(35,34) 东门）；flag **立** → **225 格**，东门在里面。

所以出路是：**(27,5) 雕像按下来（flag 落）→ 往南走 → (24,29) 雕像再按上去（flag 立）
→ (33,29) 楼梯 → 1F (25,27) → 东门 (34,33)**（1F 的东门是那个口袋唯一的出口，它的
warp 落到红莲镇的 (8,3)）。**这条两翻的走法本片量了三遍**：第一次只翻一遍（flag 落）
出门，1F 的 BFS 直接报 `no path (25,28) -> (8,32)`；1F 的**前门那一半与楼梯那一半
本来就不通**（楼梯口袋的两条边是 (19,22)/(20,22) 的 3F 洞与东门），不是端口缺口。

### 1.2 红莲道馆：一把钥匙 + 六道答题门

* **门**：`CinnabarIsland (20,4)` 的 warp 一直在，锁在**门前那格 (20,5)**：
  原作是 coord 触发器（`data/maps/CinnabarIsland/map.json` 的 `coord_events`：
  `(20,5)`, `var: VAR_TEMP_1 == 0` → `CinnabarIsland_EventScript_GymDoorLocked`，
  而 `VAR_TEMP_1` 由 `OnTransition` 的 `CheckUnlockGym`（`FLAG_HIDE_POKEMON_MANSION_
  B1F_SECRET_KEY` 立着 → 1）武装）；台词是 `CinnabarIsland_Text_DoorIsLocked`
  "The door is locked…"，段末把玩家推开一格（`Common_Movement_WalkInPlaceFasterUp`
  + `delay 20` + `CinnabarIsland_Movement_ForcePlayerFromDoor` 的 `walk_down`）。
  端口的实现见 §4.3：**读的是包里的 SECRET KEY**、台词是手写的一句。
* **答题门**：六扇门各自是一组 `setmetatile`（第四参数=碰撞位）+ 一个
  `FLAG_CINNABAR_GYM_QUIZ_N`，门旁一块 sign（bg event，玩家站门下、面北按 A）。
  答对 → `CorrectAnswer`（"You're absolutely correct! Go on through!"）→ 开门；
  答错 → `IncorrectAnswer`（"Sorry! Bad call!"）→ **把该屋的馆员交给你**
  （`QuizNIncorrect` → `Battle<name>`）；打赢他照样开门（`Defeated<name>` →
  `QuizNCompleteTrainer`）。题目/答案（`text.inc`，本片逐条核过）：

  | 门 | sign 位 | 站在 | 题目 | 正解 |
  |---|---|---|---|---|
  | 1 | (22,10)/(23,10) | (22,11) | CATERPIE evolves into METAPOD? | **YES** |
  | 2 | (15,2)/(16,2) | (15,3) | There are nine certified POKéMON LEAGUE BADGES? | **NO** |
  | 3 | (13,10)/(14,10) | (13,11) | POLIWAG evolves three times? | **NO** |
  | 4 | (13,17)/(14,17) | (13,18) | Are electric moves effective against GROUND-type POKéMON? | **NO** |
  | 5 | (1,18)/(2,18) | (1,19) | POKéMON of the same kind and level are not identical? | **YES** |
  | 6 | (1,10)/(2,10) | (1,11) | TM28 contains TOMBSTONY? | **NO** |

* **房间的环**（本题的另一半）：入口列（x=22..28, y=17..23，QUINN (25,11) 在这一列）
  → **门 1** → 右上房 (22..28, 2..7) + 中上房 (13..20, 2..7)（ERIK (25,4)、
  AVERY (17,5)）→ **门 2** → 中中房 (13..20, 10..14)（RAMON (16,11)）→ **门 3** →
  中下房 (13..20, 17..22)（DEREK (16,18)）→ **门 4**（(11,21) 那格是
  `Wall_RetractedBarrier` **imp 1**，只有 (11,22)/(11,23) 变地板）→ 左下房
  (x=1..10, 18..23)（DUSTY (4,19)）→ **门 5** → 中左房 (1..9, 10..15)（ZAC (4,11)）
  → **门 6** → 左上房 (1..9, 3..8)——BLAINE (5,4) 在那里。
  六位馆员的 `trainer_sight_or_berry_tree_id` **都是 0**（答题走法不战；只有答错
  才把人交给你），本片在真腿上跑的是：**门 1 故意答错**（NO）→ QUINN 的三只
  （GROWLITHE/VULPIX/NINETALES L36）一场 → 门开；其余五扇答对。

### 1.3 道馆的两笔资源账（腿为什么这么写）

* **大宅的野怪**：B1F/1F 是遇敌地图（`assets/encounters.json` 的
  `PokemonMansion_B1F`：rate 5、KOFFING/RATICATE/DITTO/GROWLITHE L28..38），
  出大宅那 ~150 格按 5% 就是 **5 场**；`mansion_switch` 里那两段走到雕像的路
  本片量到**一场不落全打**（5 战把 78 HP 的 CHARIZARD 打到 0）。所以腿给大宅的
  每一跳都上了 `flee=True`（`road_flee`：菜单第四行 RUN，速度 145 对 L28..38
  必逃）——玩家带一支半死的队伍穿遇敌层也是这么走的。**这一改把白屏从"每次
  出大宅必白"降到 0**（leg8/leg9 都是 4 次白屏、钱包 4072 → 0）。
* **BLAINE 之前回中心**：六扇门开完（`FLAG_CINNABAR_GYM_QUIZ_*` 是**持久旗标**，
  重进地图 OnLoad 会把门重放成开）之后，腿先出馆、到红莲中心治疗、再进馆打
  BLAINE；包里那枚 X ATTACK 花在战斗第一回合（M1043 的 boss 前奏一次）；
  Cinnabar 的货架买 3 瓶 HYPER POTION（¥4072 恰好 3 瓶 + 472）。

## 2. 改动

| # | 文件:位置 | 改动 | 理由 |
|---|---|---|---|
| 1 | `crates/firered-app/src/battle.rs`（`strike_inner` 的 IMPRISON 分支、`ai_move_limited`） | **修 bug**：我方出招那一支原来判在**自己的**招表上（`b.player.moves.iter().any(...)`，而招名就是从这张表来的 ⇒ 恒真）⇒ 对面用过 IMPRISON 之后我方**每一招**都印 "It was imprisoned!"；按原作改成判 **imprisoner（对面）的招表**（`GetImprisonedMovesCount`，src/battle_util.c:426-448），AI 侧同一把尺 | 红莲道馆 QUINN 的 NINETALES L36（空 `.moves` → 学招表初招，含 IMPRISON）一用 IMPRISON 这场就**不可能赢**：本片 leg5/leg6 同一份状态逐字节复现（`beat {len:64,t:54}`、foe_hp 73 不动、8000 次 A 不推进），IMPRISON 一修 leg10 起直接过。详见 §4.1 |
| 2 | `crates/firered-app/src/battle.rs`（tests） | 新单测 `a_foes_imprison_bars_only_what_the_foe_knows`（两支都钉：共享招被印、非共享招照打） | 上面那处 bug 的回归；原测只覆盖"我方用 IMPRISON"那一支 |
| 3 | `crates/firered-app/src/game.rs`（tests） | 新单测 `mansion_basements_way_out_is_the_switches_other_state`（flag 立时 (5,6) 的 BFS 到不了 (33,29)、(34,20) 是墙；按下 (27,5) 之后可达、钥匙房反而封上） | 出大宅那条"两翻"走法的地图事实 |
| 4 | `crates/firered-app/src/game.rs`（tests） | 新单测 `cinnabar_gym_quiz_trainers_watch_nothing`（贴着 AVERY (17,5) 站住/走过都不触发战斗） | 腿用 `avoid=False` 穿房间（走廊会从馆员那一格过）靠的就是这条 |
| 5 | `scripts/playthrough_frlg.py`（新增 `road_flee`） | 逃跑循环：菜单第四行 RUN，每次被拒就再来一次；**训练家战交回 `road_battle`**（原作跑不掉） | 大宅那 5 场野怪（§1.3） |
| 6 | 同上（`walk` 新参数 `flee=False`、`mansion_switch` 新参数 `flee=False`） | 只给 m25 的出大宅那几跳开；m24 的腿码一个字没动（它的检查点是"打下来"的相位） | 同上；M1055 §5 的规矩：旧腿不许漂 |
| 7 | 同上（`cinnabar_mart` 新参数 `revives=0`、`road_battle`/`best_move` 回到原签名） | Cinnabar 货架**没有** SUPER_POTION（ULTRA_BALL/GREAT_BALL/HYPER_POTION/REVIVE/FULL_HEAL/ESCAPE_ROPE/MAX_REPEL），`super_potions=0` 就能跳过那一排；`revives` 是可选的第三排 | m24 的默认值不动（它到这儿时包里已经有 SUPER POTION，早退） |
| 8 | 同上（`party_first_aid`） | 新 helper：先给**活着**的成员试状态药（ANTIDOTE→FULL_HEAL，用掉一瓶=治好一个），再给队长用一枚 REVIVE | 交班队伍 4 死 + 2 中毒；REVIVE 顺带清掉濒死留下的状态（`bag_use.rs` 的 `mon.status = None`），毒在四步一跳的 `VAR_POISON_STEP_COUNTER` 上会在大宅里把最后一个活人送走 |
| 9 | 同上（m25 段：`mansion_leave` / `mansion_hop` / `cinnabar_gym_enter` / `cinnabar_quiz` / `cinnabar_gym_quizzes` / `cinnabar_gym_leave` / `blaine_battle` / `m25_volcano_badge`） | 本片的目标腿 | —— |
| 10 | 同上（`MILESTONES` / `SUB_BOUNDARIES` / `MILESTONE_FNS` / 模块 docstring / `CINNABAR_*` 常量） | 加 `m25_volcano_badge` 与两个子边界 `m25a_out` / `m25b_quiz` | 表是单一真源 |
| 11 | `scripts/playthrough-plan.json` | 加一行 `{"from": "m24_secret_key", "until": "m25_volcano_badge"}`（14 → 15 段） | 新段自成一刀 |
| 12 | `scripts/playthrough-checkpoints/` | 重抓（**60 档** = 25 里程碑 + 35 子边界，manifest `status: pass`） | 本片动了引擎（IMPRISON）与新腿 |
| 13 | `docs/TEST_REGRESSION.md` / `docs/PROGRESS.md` | m25 行、口径数字、§3 实测段 | 文档跟上表 |

**关于 §2-1 这处引擎改动**（作业单的"只有不改就走不下去的才改"）：不改就**真的走不下去** ——
QUINN 的 NINETALES 一定会用 IMPRISON（空 `.moves` 的初招里有它），用了之后我方
**任何**招式都被印住，战斗只能被磨死；驱动侧没有"不打这一场"的走法（门 1 的答错
分支就是本片要跑的那条机制，而答对只能跳过它、不能取消它）。改法是一行判定换成
原作那一支（§4.1 有逐帧证据与 ROM 依据），另配一条回归单测。

## 3. 量到了什么（答题门 / 钥匙门）

* **答题门是数据驱动的**：六扇门各是 `setmetatile` 一组 + `FLAG_CINNABAR_GYM_QUIZ_N`，
  门 4 的 (11,21) 那格 `imp 1`（"收起的栅栏"照样挡人），开门后 `DrawWholeMapView`
  重画——端口三样都走的是同一份数据（`game.rs` 的 `write_cinnabar_door` /
  `open_cinnabar_door`），本片在真腿上把六扇门**按房间顺序**开了一遍。
* **答错 = 把馆员交给你**：门 1 答 NO 之后 QUINN 从 (25,11) 走到 (23,11)（左 sign
  的 `VAR_TEMP_1=0` → `QuinnApproachLeft` 两格），我方被转成面右，然后
  `trainerbattle_no_intro`；打赢他 `Quiz1CompleteTrainer` → `Quiz1Complete`
  （`playse SE_UNLOCK` + 开门 + `setflag`）。真腿上验到的是 `trainers 122 → 123`
  + 门开后能走过去。
* **答对直接开**：其余五扇都印 "You're absolutely correct!"（腿里逐扇断言了文本），
  每扇之后 BFS 的走法网格立刻多出那条缝（门 4 只多出 (11,22)/(11,23) 两格）。
* **馆员没有视线**：六位 `trainer_sight_or_berry_tree_id` 都是 0 —— 答对走法是
  "省下队伍给馆主"的原作设计；本片因此能 `avoid=False` 穿房间（单测钉住）。
* **馆内地形**：红莲道馆**没有迷宫机关**（没有隐形墙、没有传送垫、没有推石头）——
  六扇门就是全部的地形，`map.bin` 的碰撞只有这些门与房间隔墙。本片逐房间量过：
  入口列到 BLAINE 的走法在六扇门开完后是一条直路（门 4 只多出 (11,22)/(11,23)
  两格），所以腿里没有一处"被拒一步学一格"的兜底。
* **钥匙门**：见 §1.2 与 §4.3。

## 4. 端口 vs 原作

### 4.1 IMPRISON 把"自己的招表"当成对手的（**真 bug，本片已修**）

* **原作**：`GetImprisonedMovesCount(battlerId, move)`（src/battle_util.c:426-448）
  遍历**对面**每一个 `STATUS3_IMPRISONED_OTHERS` 的 battler，看**它**的招表里有没有
  这一招；`Cmd_tryimprison`（src/battle_script_commands.c:9019-9060）还规定
  "使用者与任何对手没有共同招时 IMPRISON 直接失败"。
* **端口（改前）**：`strike_inner` 的 IMPRISON 分支里，`attacker_is_player` 那一支判的是
  `b.player.moves.iter().any(|(n, _)| n == &mv_name)` —— `mv_name` 正是从
  `b.player.moves` 里选出来的，所以**恒为真**：对面一旦用过 IMPRISON，我方**每一招**
  都走"被印住"那一支（0 伤害 + "It was imprisoned!"）。`ai_move_limited` 里那段注释
  （"the engine bars every move of the side it was used on"）说明这是照着当时的实现
  写的，不是照着原作写的。
* **本片证据**：`/tmp/m1057/leg5`（白屏那一趟）与 `/tmp/m1057/leg6` 的
  `first-clear-report.json` 里 `error` 的逐字段现场**逐字节相同**：
  `{"beat": {"len": 64, "t": 54}, "foe": "VULPIX"…}`（另一次是同一条腿第二趟的
  `"message": ["CHARIZARD used", "CUT!"]`、`foe_hp` 73 不动、8000 次 A 之后
  `phase` 还停在 `resolving`）；手写探针逐回合打的账（`/tmp/m1057/probe_quinn2.log`）
  里看得最清楚：NINETALES 用过 IMPRISON 之后，"It was imprisoned!" 一节一节地印，
  NINETALES 的 HP 98/98 **一格不掉**，我方被 CONFUSE RAY/EMBER/QUICK ATTACK 磨到
  全灭。**修后**（leg10 起）同一场战斗里 CHARIZARD 只掉一次血就打完三只
  （135/156 收场），六扇门一次开完。
* 结论：这不是"腿的相位问题"，是端口把 ROM 的规则实现反了；改动只有判定用哪张表
  （+ AI 侧同一把尺），本片因此**动了一次引擎**（§2-1）。

### 4.2 m24 的野怪相位（不是缺口，是腿的账）

`mansion_switch` 里走到雕像的两段路原来会**照打**（战斗 5 场，见 §1.3），这是
`road_battle` 的默认行为；本片给 m25 的这两段换成了 `road_flee`。**m24 的腿码
一行没动**，所以 m24 检查点的相位不变（§6 的对拍里它是"只有 `play_frames` 动"）。

### 4.3 红莲道馆门的三处小差（**只记，不改**）

1. **锁的判据不同**：原作是 coord 触发器 + `VAR_TEMP_1`（由 `FLAG_HIDE_POKEMON_
   MANSION_B1F_SECRET_KEY` 在 `OnTransition` 里武装）；端口是 `game.rs` 的手写块，
   直接读**包里的 SECRET_KEY**（`self.bag.count("SECRET_KEY") == 0`）。行为在
   "拿了钥匙"这条路上等价，但**旗标与 var 不参与**：把钥匙丢掉/换存档的相位它不认。
2. **台词是手写的**：端口 `Dialogue::new("The door is locked...")`，原作
   `assets/text/lines.json` 里的 `CinnabarIsland_Text_DoorIsLocked` 是
   "The door is locked…"（三点 vs 省略号）。
3. **推开动作不同**：原作是 `applymovement`（原地转向 + `delay 20` + `walk_down`），
   端口是 `self.actor.place(x, y + 1, Direction::Up)`（一帧落到下一格）。
   三条都不挡路（本片那条腿压根没走"没钥匙"的分支），留给以后要钉这扇门的片。

### 4.4 大宅 1F 的两半

1F 的**前门那一半**与**B1F 楼梯那一半**互不相通（楼梯口袋只有 (19,22)/(20,22) 的
3F 洞和 (34,33)/(35,34) 的东门两条边），这是**原作的地图事实**：出大宅要走东门，
不是端口缺口。作业单里"出大宅 → 正门"的写法在 ROM 里走不通，本片按地图走。

## 5. 实机数字

（见 §5.1 单腿 / §5.2 线性抓档 / §5.3 并行 / §5.4 子边界续跑）

### 5.1 单腿（`--from m24_secret_key --until m25_volcano_badge`）

| 趟 | 结果 | 墙钟 | 战斗 | 白屏 | 收尾 |
|---|---|---|---|---|---|
| leg11 | PASS | 110.9 s | 2 | 3 | `CinnabarIsland_Gym (5,5)`、money 4700、`TM38×1`、trainers 130、CHARIZARD 56 |

### 5.2 线性抓档（权威门，`--checkpoints scripts/playthrough-checkpoints`）

- **25/25 里程碑、556 战 / 22 白屏、2343.0 s（39 分 3 秒）**、**60 档**（25 里程碑 +
  35 子边界）、manifest `status: pass`、`reached` 列表含 m01..m25。
- m25 这一段自己耗时 **30.3 s**（2312.7 → 2343.0）：`m25a_out` 11.8 s → `m25b_quiz` 7.5 s
  → `m25_volcano_badge` 11.0 s。**线性那趟的 m25 只打了 2 场、0 白屏**（单腿那趟
  110.9 s / 3 白屏，是同一段不同相位的骰子）。
- 收尾状态：`CinnabarIsland_Gym (5,5)`、money **8340**、`TM38×1`、`SECRET_KEY×1`、
  trainers 130、CHARIZARD 55（24/156）。

### 5.3 并行门（`--jobs 8 --budget 240 --plan scripts/playthrough-plan.json`）

- **25/25**、592 战 / 16 白屏、**最慢段 266.9 s**（段合计 2008.4 s）、墙钟 328.1 s、exit 0。
- 新段 `seg15_m25_volcano_badge`（`m24_secret_key → m25_volcano_badge`）：**PASS 108.7 s /
  2 战 / 3 白屏**。
- 计划表只加了这一行（14 → 15 段）。

### 5.4 子边界的续跑检查（计划表没用到的两条路）

| 段 | 结果 | 数字 |
|---|---|---|
| `--from m25a_out --until m25b_quiz` | PASS | 8.3 s / 1 战 / 0 白屏（从街上重进馆：六扇门一次开完、QUINN 那场照打） |
| `--from m25b_quiz --until m25_volcano_badge` | PASS | 11.4 s / 1 战 / 0 白屏（从 BLAINE 门口起：出馆 → 中心 → 回馆 → BLAINE，六扇门由旗标重放） |

## 6. 抓档对拍（与抓前快照逐字段）

抓前的 58 个文件（57 档 + manifest）备在 `/tmp/m1057/ckpt-before/`（M1055 抓的那一份，
引擎 `136c814a`），抓后 60 档 + manifest：

- **57/57 档逐字节相同**（`json.loads(a) == json.loads(b)`，连 `play_frames` 都没动）；
- 新增 3 档：`m25a_out` / `m25b_quiz` / `m25_volcano_badge`；
- 唯一"漂移"是 `manifest.json` 自己的元数据：`battles` 554 → 556（+2 = 本片那两场）、
  `captured_at`、`checkpoint_count` 57 → 60、`capture_output`/`command`/`engine_commit`。
  **没有任何状态字段差异**（M1054 之后 `vars` 里多的那行 `VAR_MAP_SCENE_FUCHSIA_CITY_
  SAFARI_ZONE_ENTRANCE` 在两边都有 —— 抓前那份是 M1055 抓的，已经在 M1054 之后了 ——
  所以这次连排除项都不需要）。

原因：本片动的是 m25 自己的腿码（新参数 `flee` 默认关、`mansion_switch` 的新参数默认
关、`cinnabar_mart` 的 `revives` 默认 0）与一处**修反了的引擎判定**（IMPRISON）——
前者对 m24 及以前的调用逐字等价，后者在前 24 条腿上没有任何一场战斗踩到（踩到就说明
那场本来也是坏的）。

## 7. 门控

| 门 | 数字 | 证据 |
|---|---|---|
| app 单测 | **1550 passed / 0 failed / 11 ignored**（M1055 的 1547 + 本片 3 条） | `/tmp/m1057/gates/app_tests.txt` |
| data 单测 | **322 passed / 0 failed** | `/tmp/m1057/gates/`（`cargo test -p firered-data --release`） |
| 内容回归 | **39/39 pass**（78.1 s） | `/tmp/m1057/content/report.json` |
| oracle | **79 场景、严格（`strict_ok: true`）、逐张 pass**；全库残差合计 **2 px**（唯一非零就是 `battle_transition_trainer` 那 2 px 老账）；注错校准 **`calibration_ok: true`**、**897.4 s** | `/tmp/m1057/oracle/report.json`、`/tmp/m1057/gates/oracle.log` |
| playthrough 单腿 | m24_secret_key → m25_volcano_badge **PASS**（110.9 s、2 战、3 白屏） | `/tmp/m1057/leg11/`、`leg11.log` |
| playthrough 并行 | **25/25**、592 战 / 16 白屏、最慢段 266.9 s、墙钟 328.1 s、exit 0；`seg15_m25_volcano_badge` 108.7 s / 2 战 / 3 白屏 | `/tmp/m1057/gates/parallel.log`、`/tmp/m1057/parallel/` |
| 线性抓档 | **25/25**、556 战 / 22 白屏 / 2343.0 s、60 档、manifest `status: pass` | `/tmp/m1057/capture/first-clear-report.json` |
| 子边界续跑 | `m25a_out → m25b_quiz` PASS 8.3 s；`m25b_quiz → m25_volcano_badge` PASS 11.4 s | `/tmp/m1057/sub-m25a.log`、`sub-m25b.log` |
| **完整电池（22 阶段，父代理复核跑）** | **全部阶段 PASS、31 分 15 秒、exit 0** —— app 63 s、data 2 s、content 64 s（39/39）、oracle 916 s（79 场景严格）、playthrough 332 s（**25/25**）、**`bgm_audit` PASS 0 s**、move_anim 四层 3 s、其余全 PASS、`blocking` REPORT | `/tmp/m1057/battery/`、`/tmp/m1057/battery-run.log` |

**父代理复核（抓档对拍，逐字段）**：抓前 57 档备在 `/tmp/m1057/ckpt-before/`；用独立脚本
逐档比过 —— **57/57 逐字节相同（连 `play_frames` 都没动）、0 处差异**，新增 3 档
（`m25a_out` / `m25b_quiz` / `m25_volcano_badge`）⇒ 60 档；唯一动的是 `manifest` 自己的
元数据（`battles` 554 → 556、`captured_at`、档数、`engine_commit`）。这与 M1054 那次
（`vars` 多一行的序列化账）不同：本片动的是 m25 自己的腿码与一处**修反的引擎判定**
（IMPRISON），前 24 条腿一场都没踩到。

## 8. 遗留

1. **道馆门的三处小差**（§4.3）：锁的判据（包里的 SECRET KEY vs `VAR_TEMP_1`）、台词
   （"..." vs "…"）、推开动作（`place` 一帧 vs `applymovement`）—— 本片只记，没动引擎。
2. **CUT 在战斗里那次挂死的根因没有单独定位**：leg5/leg6 的现场是 `StrikeBeat::Anim`
   不结束、消息拍自己 64 帧一循环、8000 次 A 不推进（与 M1044 的 DREAM EATER 同一形状）。
   本片先把 **IMPRISON 判反**这条真 bug 修掉（§4.1）—— 修完后同一场战斗不再出现"被印
   住的零伤害出招"，CUT 照打（leg10 起六扇门一次过）。**如果以后还有别的招式踩到同一个
   挂死**，M1044 那套驱动侧回避（换招/换人）仍然可用；根因（`move_anim` 的零伤害
   `Step::Attack` 会不会把动画门卡住）留给以后要钉它的片。
3. **HM04 / 园长的金牙（作业单 §1 的可选项）没做**：金牙在狩猎地带 WEST 区的球里
   （`data/scripts/item_ball_scripts.inc:334` 的 `finditem ITEM_GOLD_TEETH`），
   回报链在紫堇的园长家 —— 两条都不在本片的路上（m25 从大宅出发、终点在红莲镇），
   绕回去要重走陆路/海路整趟。留作以后"补 HM04 / 力量"的片（内容回归已有
   `warden-hm04-gold-teeth-chain`）。
4. **1F 的 (2,29) FULL RESTORE / B1F 的 TM22、TM14 三个球没拿**：本片出大宅走的是
   东门那条线，三个球都不顺路（拿了要多走 ~40 格遇敌地形）。
5. **`m25b_quiz` 之后的重进**：腿靠"六扇门的 `FLAG_CINNABAR_GYM_QUIZ_*` 是持久旗标 +
   OnLoad 重放"再进馆；如果以后的片要钉"馆主打完再进"，注意 `FLAG_DEFEATED_BLAINE`
   也会让 OnLoad 走"全开"那一支（`OnLoadOpenAllDoors`）。
6. m26 的入口状态：玩家停在 `CinnabarIsland_Gym (5,5)`、火山徽章 + TM38 在手、
   money 8340、**BILL 已经在红莲镇上**（打 BLAINE 的 `setvar VAR_MAP_SCENE_CINNABAR_
   ISLAND, 1` + `clearflag FLAG_HIDE_CINNABAR_BILL` 会在**离开道馆回到岛上那一帧**把
   他的一岛船戏（`CinnabarIsland_OnFrame`）触发 —— 下一条腿要先跑那场戏）。
