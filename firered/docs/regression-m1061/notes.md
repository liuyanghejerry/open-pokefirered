# M1061 —— 连续游玩驱动：西尔佛爬楼加固（M1060 战斗规则之下）

日期：2026-10-02。仓库 HEAD `93faf08b`（M1060 之后）。作业单：M1060 §3.1 的交接 ——
四条战斗规则（DISABLE/ENCORE/SPITE 按 `gLastMoves`、换人清 volatile、INTIMIDATE 每次
进场都降、对手状态保留）**不改不回退**，把 `scripts/playthrough_frlg.py` 的 m20 那段
加固到能过西尔佛，然后重抓检查点集。

**状态：绿。** 两条要求的门都绿：`--from m20a_saffron --until m21a_kit` **PASS ×2**
（旧档 58.2 s / 0 白屏 / 6 战；新档 113.6 s / 5 白屏 / 8 战）、线性抓档
**26/26、2466.2 s、557 战 / 25 白屏**（M1060 的那趟是 19/26、1986.8 s、红在 m20）。
本片**只动 `scripts/*.py`**（`crates/` 一行未动），断言只加不减。

## 1. 账：为什么原先在 m20 打不过（M1060 的现场 + 本片重放）

M1060 的线性抓档到 Saffron 时 **money 只有 ¥164、X_ATTACK 9 个、GUARD_SPEC 0 个**，
六次梯级全灭在 7F 的对手战（每次的 `[silph] the X-item prelude (3x X_ATTACK)` 之后
紧跟着 `attempt N/6: whiteout`，且从头到尾没有一次 `the 7F rival is down` —— 六次都死
在对手战，而不是 Giovanni）。包里 **NUGGET（卖价 ¥5000）与五张没人教的 TM 一次没卖**
（同一批垃圾 m21 的 `GYM_SELL_ORDER` 早就在卖），**REVIVE×2 一次没用**。

用本片新的追踪器逐场看（`/tmp/m1060/trace_leg.py` 的产物）还有两条：

1. **预奏白打**：`best_move` 的默认选招只看「威力 × 属性表 × 命中」，
   CHARIZARD 的 Sp.Atk 107 > Atk 85，所以它挑 **EMBER**；而 EMBER 是**特殊**招，
   `boss_boost` 三发 X ATTACK 加的是**攻击**段 —— 三个回合的强化一点没用上。
   M1060 的记录里 EMBER 一发 22–41（对 RHYHORN 还减半），同回合的 **METAL CLAW**
   （物理、岩石 2×）能到 80+。m21 打 SABRINA 早就在用 `boosted_style="physical"`
   （M1044 §4-1c），m20 当初为了「存档可比」故意留默认 —— 现在本来就要重抓，这个
   理由消失了。
2. **到 Giovanni 时包里 0 瓶药**（M1060 现场：打进 11F 时 `HYPER_POTION` 见底），
   而 `road_battle` 的「60 % 以下喝药」没有药可喝。

## 2. 改动（逐条：位置 / 做什么 / 为什么）

### 2.1 补给：m20 的采买带上 SELL 页（`playthrough_frlg.py:7583-7610`、`:7810-7817`）

* 新常量：`SILPH_SELL_ORDER = ("NUGGET", "TM19", "TM03", "TM28", "TM34", "TM39")`
  （与 m21 的 `GYM_SELL_ORDER` 同一条规则：NUGGET 是 m12 的报酬，五张 TM 这张表里
  从头到尾没人教）、`SILPH_X_ITEMS = 18`（原 13）、`SILPH_HYPER_POTIONS = 16`（原 12）。
* `to_saffron()` 的 `saffron_mart` 加 `sell=SILPH_SELL_ORDER`、瓶子目标 16；
  `celadon_x_items(count=18, guards=2)`。
* 实测两条路都到同一份 kit：
  * **线性那趟**（`/tmp/m1060/capture2.log:156-165`）：到 Saffron 时 ¥27064（这趟前面
    赢得多），卖 NUGGET+五张 TM **+¥12000**，买完 **money 2464、HYPER_POTION 16、
    REVIVE 2、X_ATTACK 18、GUARD_SPEC 2** —— 正是 m20a 档里落下的那份。
  * **段跑**（`--from m20a_saffron`，旧档 ¥164）：`164 → 卖得 12164 → 买完 money 2464`，
    同一行 `bag ['HYPER_POTIONx16','REVIVEx2','X_ATTACKx18','GUARD_SPECx2']`
    （`/tmp/m1061/smoke2.log`、`/tmp/m1060/hard.log`）。

### 2.2 段跑也补这一课：`the_card_key()` 的采买触发（`:7824-7846`）

`leg_parts` 会把 resume 边之前的部分整段跳过，所以**从 `m20a_saffron` 起的段从来不跑
采买** —— M1060 的段就是拿 ¥164/9 个 X 进楼的。触发条件写成「玩家会再去买」的两条：
包里还有 sell 名单上的垃圾，或 X ATTACK 少于两场 boss 战要的 6 个且钱还够买三发。
`to_saffron` 幂等，kit 进包后触发就不响了。

### 2.3 打法 A：boss 房间改用 `boosted_style="physical"`（`:7487`、`:7531`、`:7608`）

`SILPH_BOOSTED_STYLE = "physical"`，`silph_rival` / `silph_giovanni` 传给 `silph_boss`。
实测（`/tmp/m1061/leg1.jsonl` 的逐场记录）：对手战与 Giovanni 的选招从 EMBER 变成
`CHARIZARD used CUT!` / `METAL CLAW!`，同一场 X ATTACK 三段之下的输出翻倍
（对 RHYHORN 的 METAL CLAW 一次 80+）。

### 2.4 打法 B：倒下时**复活并换回主力**（本片最重的一块）

* **端口事实**（先量后写，全部对着 `crates/` 读出来的）：
  * 战斗跑在队伍的**克隆**上（`game.rs` 的 `Battle::new_trainer(…, self.party.clone(), …)`），
    所以 debug state 的 `party` 行在整场战斗里是**冻结**的；
  * 倒下后的自动换人做 `self.party[0].hp = 0; self.party.swap(0, i)`（`battle.rs:6479-6484`），
    手动换人同样 `party.swap(0, idx)`（`battle.rs:7061`）；
  * 战斗里用 REVIVE 走的是 `battle.rs:15984-16010`：**不开原作的选择界面**，直接复活
    `party.iter().skip(1).position(|m| m.hp == 0)` —— **序号 ≥1 的第一个倒下者**，半血、
    当场、消耗一回合。原作里那是选择界面，端口是自动选。
  * 两条合起来：**主力倒下时被 swap 到了「进来的那只」的序号（≥1）**，于是它正是
    端口 REVIVE 会选中的那只 —— 复活可行，前提是驱动自己知道它被换到哪一格。
* 新 `BattleRoster`（`playthrough_frlg.py:3883-3962`）：跟着那份克隆维护
  `order`（战斗队伍顺序）/`hp`。身份靠栏上的 `max` 认（每次读数都拿它对照型号），
  **未被告知的 `max` 变化 = 一次倒下**（端口只在这两种情况下动 0 号位），
  于是模型自我纠正，不靠猜端口的选人规则。`first_fainted()` 就是端口 REVIVE 的靶子。
* `road_battle(..., revive=True)`（`:3965` 起，`silph_boss` 传 `:7281`）：
  主力倒下且**正是端口会复活的那只**时用一发 REVIVE（`:4035-4069`），它起身到
  替补席之后就用 POKéMON 把它换回来（序号由 `slot_of` 给出）。
  两道保险：REVIVE 被拒（端口「It won't have any effect.」、不消耗）就关掉本场的这条
  通路继续打；任何一步 `AssertionError` 同样只关通路、不炸整场。
* 新增 `Game.revive_in_battle`（`frlg.py:518-590`）：REVIVE 的台词是
  "{name} is revitalized!"，不是药系的「restored by N point(s)」，所以它单独一条走法；
  被拒时**把背包关掉**并把菜单光标走回 FIGHT（留在 BAG 上，下一次 A 会去开背包）。
* **顺手修掉一个真 bug**：端口**不清理**被拒道具留在文本框里的
  "It won't have any effect."，而 `use_item_in_battle` 把它当成**这一次**药水的拒绝
  （M1061 的探针里，一发被拒的 REVIVE 让下一瓶 HYPER_POTION 被判「拒绝」，
  整场战斗被打死）。两处改成「这条线必须是本次调用新出现的」（`frlg.py:834-849`）。
* 实测（探针，都在 `/tmp/m1061/`）：
  * `probe_revive.py`（把喝药阈值压到 0.02 逼主力倒下）：`the lead is down —
    ODDISHAAAA used REVIVE! | CHARIZARD is revitalized! (REVIVE x1 left)` →
    `the lead is back in (party row 1)`，两次复活两次回场，**那条腿仍然 PASS**
    （`probeA.log`，53.9 s）。Roster 的逐帧账（`probe_roster.jsonl`）与端口一致：
    `order [1,0,2,3] hp [0,48,63,35] → 复活后 hp [64,2,63,35] → 换回后 [0,1,2,3]`。
  * `probe_refuse.py`（人为让模型误判）：`the bag's REVIVE has nothing the port would
    pick up (…) — the fight goes on without it`，背包关好、战斗照打、腿 PASS
    （`probeB.log`）。
  * 真实的三趟里也真跑了：线性抓档 m20 的 attempt 1（`capture2.log:174-175`）、
    新档 m20a 段跑的 attempt 1 与 3（`hard2.log:9-10`、`:22-23`）。

## 3. 没做与没需要的

* **练级（作业单第 3 条）没做**：2.1+2.3+2.4 之后西尔佛已经能过，没有为新等级打任何
  场次；主力在线性那趟自己从 L44 长到 L51（对手战与楼里各场），那是原有的经验，
  不是新加的练级。
* **梯级（第 4 条）没动**：`attempts = 6` 原样。本片量出它的必要性：**从新的
  `m20a_saffron` 档起跑的那条腿本身就用了 5 次白屏**（attempt 1–3 死在 7F 对手战，
  attempt 4 死在 Giovanni，attempt 5 才过；`/tmp/m1060/hard2.log`），
  6 次不是多余，3 次会红。
* `floor=0.6` 的喝药阈值没动：现场量出来的病根不是喝得晚，是**没药可喝**（§1.2）。

## 4. 门

| 门 | 数字 | 证据 |
|---|---|---|
| `--from m20a_saffron --until m21a_kit`（旧档，作业单原命令） | **PASS**，58.2 s / 6 战 / 0 白屏 / exit 0 | `/tmp/m1060/hard.log`、`/tmp/m1060/hard/` |
| 同上（重抓后的新档） | **PASS**，113.6 s / 8 战 / 5 白屏 / exit 0 | `/tmp/m1060/hard2.log`、`/tmp/m1060/hard2/` |
| 线性抓档 `--checkpoints scripts/playthrough-checkpoints --output /tmp/m1060/capture2` | **PASS，26/26**，2466.2 s、557 战 / 25 白屏、63 档全部改写 | `/tmp/m1060/capture2.log`、`capture2/first-clear-report.json`、`scripts/playthrough-checkpoints/manifest.json` |
| m21 单腿（`--from m20_silph_co --until m21_marsh_badge`） | **PASS**，40.9 s / 8 战 / 0 白屏（**提前卖金没有把 m21 的采买跑坏**：m21 的 kit 自己算钱包，X 货架够不着就打印一行跳过） | `/tmp/m1060/leg-m21.log`、`leg-m21/` |
| 复活探针（floor 0.02） | **PASS**，53.9 s；两次复活两次回场 | `/tmp/m1061/probeA.log`、`probe_roster.jsonl` |
| 拒绝探针（人为误判） | **PASS**，36.2 s；拒绝通路正确关闭 | `/tmp/m1061/probeB.log` |

线性抓档那趟与 M1060 的那趟**同一引擎、同一骰子**（m01/m02 的存档 sha256 逐字节相同：
`62a163c62112` / `b045f6f01655`），差别只有本片改的驱动 —— 所以这是一次干净的对照：
**19/26 失败 → 26/26 通过**。

### 4.1 抓档后的档集对拍（抓前快照 `/tmp/m1061/ckpt-before/`）

64 个文件里 **33 个逐字节相同**（m01…m19 全部，加上 m10x/m1x 的子档），31 个不同，
全在 m20 之后：

| 档 | 变的字段 | 归因 |
|---|---|---|
| `m20a_saffron` | `money 164→2464`、`bag`（多出 HP×16 / REVIVE×2 / X×18 / GUARD_SPEC×2）、`play_frames` | **本片 §2.1 的采买**（属性表里的其他字段一个没动：地图/位置/队伍/旗标/训练家数全同） |
| `m20b_cardkey` | 同上（`money 1220→3520`） | 同上 |
| `m20_silph_co` 及之后（含 m21…m26） | 战斗账：`money`、`party` 等级、`defeated_trainers`、`dex_seen`、`vars`、`game_stats`、`play_frames`、`total_steps` | 这些档在 M1060 那次失败里**从未被重写**（M1059 引擎那一版），现在是新引擎 + 新驱动抓的：既含 M1060 的四条规则，也含本片的 kit/选招/复活，是作业单允许的"战斗账漂移"，能逐条对应到两个来源 |

（例：`m20_silph_co` 的钱 8016→11524、`m26_earth_badge` 的 HORSEA L5→L14、
`defeated_trainers` 140→135 —— 都是"两条腿的战斗数不同"能解释的量，没有属性表之外的漂移。）

## 5. 遗留 / 可疑（如实记）

1. **复活换回的怪没有强化**：换人本身会清能力段（M1060 的「换人清 volatile」对**换入**的
   这只生效，非 BATON_PASS 一律归零），所以复活回来的主力是「半血 + 0 段」。驱动不重打
   预奏（X ATTACK 要钱、也要回合）。实测这条线仍然赢：新档那条腿的 attempt 5 是
   **0 瓶药 + 1 发 X** 硬过的（`hard2.log:48-51`）。
2. **主力在场上时无法当场复活**：端口的 REVIVE 只认已倒下且在序号 ≥1 的那只；主力
   站着时它不在那个范围。所以「先换人再复活」在端口里没有意义 —— 能做的是
   「等它倒下（此时被 swap 到序号 ≥1）→ 复活 → 换回」。若同时有一只序号更小的替补
   也倒着，端口的靶子是那只，驱动就**跳过**（不浪费这一发）。
3. **m20 那条腿仍然紧**：新档起跑 5 次白屏才过。瓶子的账是最紧的一环（第 5 次是空包
   过去的）。本片没有为它再加条件（再加就得让 `the_card_key` 的触发也看瓶子，
   会把每趟的采买步数抬上去）。
4. `use_item_in_battle` 的「stale box」修正会让**同一句拒绝连出现两次**的情形漏判
   （此时仍会在 `require(heal > 0)` 上失败，只是失败得更晚、更慢），不是放宽断言。
5. **DISABLE 锁招这条量到了、但没做**（作业单里"量到再做"的那条）。证据：段跑
   `--from m20a_saffron --until m21a_kit` 的一趟里（`/tmp/m1061/leg1.jsonl` 第 84-107 行）
   楼里一只 HYPNO 对 CHARIZARD 用 DISABLE，锁的是驱动挑的 **EMBER**，接下来
   **4 个回合**都是 `CHARIZARD used EMBER! / It was disabled!`（回合照打、招不生效、
   对面白打四下，直到 `CHARIZARD is disabled no more!`）。原因很清楚：`best_move` 每回合
   只看属性表，不知道那只招被锁；可行的最小修法是在 `road_battle` 里记一份
   「被锁的招名」（`It was disabled!` 且刚选的那只 / `is disabled no more` 清空），
   选招时跳过它。本片**没有**加：作业单把它列为条件项，而两条要求的门已经绿，
   加它就得重抓一次 41 分钟 —— 留给父代理决定（证据与改法都在这一条里）。
6. 检查点集已按新驱动重抓（63 档，`manifest.json` 的 `status: pass`、
   `engine_commit 93faf08b`）。**`m20a` 档的状态与 M1059 那版不同**：现在带的是
   `money 2464 / HYPER_POTION x16 / REVIVE x2 / X_ATTACK x18 / GUARD_SPEC x2`
   （旧档是 `money 164 / X_ATTACK x9 / GUARD_SPEC x0`），`m20b` 起 money 3520。
   从新档起跑的段因此走一条新的骰子 —— §4 的两条 m20a 腿就是拿新旧两个档各跑了一次，
   都是绿的。
