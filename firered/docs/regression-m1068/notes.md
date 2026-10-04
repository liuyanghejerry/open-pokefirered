# M1068 —— m29（通关）登记进回归表：冠军房的墙是 **PP**，不是钱

日期：2026-10-04。仓库 HEAD `3852e567`（M1067，本片改动在工作树里）。作业单
`.kimi-code/m1068-workorder.md`，前几片的证据在 `docs/regression-m1067/notes.md`、
`docs/regression-m1066/notes.md`。

**状态：m29 已登记进 `MILESTONES`/`SUB_BOUNDARIES`/`MILESTONE_FNS`/plan 四处。**

---

## 1. 一句话：M1067 的"钱不够"结论只对了一半——真正的墙是**PP**

M1067 的四个探针（30/60/99/120 瓶）全部倒在 LANCE 或冠军房前，结论是"要 120-150
瓶、35-45 轮刷钱，而且最后仍是一次掷硬币"。本片把探针推到 300 瓶 / ¥500k（`k300`）
之后发现：**给再多瓶也打不过**——8 次尝试照旧全灭，钱在冠军房面前不是变量。

逐帧看冠军房（探针 `probe_champ.py`，把 L70-80 的队首单挑冠军房）才看清：

* 四间房把主角的 PP 喝干：主角的四个招 `SCRATCH 35 / CUT 30 / STRENGTH 15 /
  METAL_CLAW 35`，`best_move` 先烧 STRENGTH（80 威力那一半），**LORELEI 一间就把它
  用光**（M1066 已经量到 "There's no PP left for this move!"）；四间房走完只剩
  `METAL_CLAW 10` 上下（本片实测：进冠军房那一刻 `[SCRATCH 35, CUT 30, STRENGTH 0,
  METAL_CLAW 10]`）。
* 冠军房是 6 只 L57-63、iv 255、带 4 瓶 FULL RESTORE 的队（`CHAMPION_FIRST_SQUIRTLE`：
  PIDGEOT 59 / ALAKAZAM 57 / RHYDON 59 / ARCANINE 59 / EXEGGUTOR 61 / BLASTOISE 63）。
  用剩下的 METAL_CLAW 打它，就是打不动——探针日志里主角反复 KO 在 BLASTOISE 的
  HYDRO PUMP 下（水克火 2×，一次 ~100+）。
* **同一个等级、满 PP 的队首单挑冠军房，一下就能过**：`probe_champ.py` 的等级扫描
  （只打冠军房、满血满 PP）——**L66 fail、L68 fail、L70 pass（1 瓶）、L72 pass
  （1 瓶）**。也就是说 M1067 那句"最后仍然是一次掷硬币"其实是"PP 不够"的另一种说法。

⇒ 这一片的核心修法是**给联盟的腿补一条 PP 恢复**，把等级要求从"L80+ 也白搭"降回
"L70 上下就够"。

---

## 2. 三处腿改动

### 2.1 `league_restore`：进冠军房前把 PP 补回来（`playthrough_frlg.py`）

`league_restore(g)` 在 **LANCE 的房里**（拿门之前）跑两件事：

1. 把队首的血喝满（`HYPER_POTION`，到 95% 以上）；
2. 把包里的一次性 PP 恢复用在队首身上——用的是 **ELIXIR**（+10 PP 给**全部**四个
   招式，`bag_use.rs` 的 `elixir_restores_every_move_without_a_menu`），因为 ETHER
   系要开"选哪个招"的菜单，而驱动没有那个光标；ELIXIR 的野外使用就是
   `field_use_item` 的一条现成页面走位。

`M29_PP_KEEP = 10`：只有当队首最短的那一招 PP < 10 时才喝，幂等。

调用点在 `m29_game_clear` 的 `the_champion()` 开头（`league_climb(CHAMPION_ROOM)`
之前）；白屏重试的每一轮都会再走一次（重试从中心爬回来，道具还在）。实测
（`probe_elixir.py e70c`，L70 起）：LANCE 掉的那一刻包里 `STRENGTH 0 /
METAL_CLAW 10`，一颗 ELIXIR 之后是 `STRENGTH 10 / METAL_CLAW 20`、血 194/194，
**冠军房当场过**。

### 2.2 ELIXIR 的来源：宝可梦塔 4F 的球（m19 的腿）

Kanto 能拿到的 PP 恢复有四颗 ETHER/MAX_ETHER（满金市街、2 号道路、岩山隧道 B1F、
火箭队基地 B4F）加一颗 **ELIXIR（宝可梦塔 4F (12,11)）**。只有 ELIXIR 不需要招式菜单，
所以只有它适合这条驱动。改法：

* `TOWER_ELIXIR_TILE = (12, 11)`，新的 `tower_elixir(g)` 在 `tower_climb` 走到 4F
  时调用（4F 本来就要从 (18,10) 走到西侧楼梯 (4,11)，球就在这条 row-11 走廊上）；
* 球只能从**东侧 (13,11)** 够到（(12,12) 是墙、(11,11) 是墙），所以
  `take_item_ball` 的 approach 表补了 `"left"/"right"` 两边（(x+1,y) 站位面朝左）；
* 幂等：球的 `FLAG_HIDE_POKEMON_TOWER_4F_ELIXIR` 或包里已有 ELIXIR 就跳过。

实测：`--from m19b_lavender --until m19_poke_flute` **PASS 34.9 s**（27 战 0 白屏，
包里出现 `ELIXIRx1`，之后的 6F/7F/富士老人全过）。

### 2.3 收尾断言改了（不是放宽，是**改对**）

`m29_game_clear` 原来在结尾 require 四位馆主还留在 `defeated_trainers` 里。**这条在
这个端口永远不可能成立**：`clear_flag` 对 `FLAG_DEFEATED_<TRAINER>` 显式地连带删掉
`defeated_trainers` 里的对应行（`game.rs:23547`，M789 的 `league_reset_and_hall_of_fame_entry`
单测钉的就是这个行为），而殿堂那场戏正好要 `clearflag FLAG_DEFEATED_LORELEI/BRUNO/
AGATHA/LANCE/CHAMP`。本片实测（`probe_elixir.py e70c`）：

```
hof=1  lastheal=MAP_PALLET_TOWN  FLAG_SYS_GAME_CLEAR ✓  credits 走完 ✓
err: ELITE_FOUR_LORELEI is among the beaten ([...])   ← 只有这一条红
```

改成断言**重置本身**（`VAR_MAP_SCENE_POKEMON_LEAGUE` 回到 0，从存档文件读——debug
状态的快照没有 `vars` 块），保留 `FLAG_DEFEATED_*` 全清、`hof`、`FLAG_SYS_GAME_CLEAR`、
`lastheal`、八徽章。四位馆主的证据落在**各自房间掉的那一刻**（`league_fight` 的
require）和 `m29a..d` 四个子边界存档里。

---

## 3. 预算：等级是第二条腿，钱只是给等级买单

| 量 | 数 | 出处 |
|---|---|---|
| 农场（`BEAUTY_SHEILA_2`）一轮 | ¥3,528 + **~2,009 EXP**，墙钟 ~46 s | M1067 检查点：6 轮 +12,054 EXP；本片复测 |
| 一次干净通过（L70 + ELIXIR） | **~15-20 瓶 HYPER + ~15 发 X + 1-2 发 REVIVE** | `m29test` 单腿（下表） |
| 失败一轮（倒在房里） | ~5-20 瓶 | `e70*` 探针逐轮账 |
| 到联盟要的等级 | **~L70**（L66/L68 单挑冠军房 fail，L70/L72 pass） | `probe_champ.py` 扫描 |
| 58 轮农场 | **¥204,624**、+116,522 EXP（L58→L70 上下） | 本片设定 |

所以设定：`SEEKER_ROUNDS = 58`，每 7-8 轮一刀（`SEEKER_CUTS`，八刀，每刀 ~5-6 分钟），
联盟的包：`HYPER_POTION 130 / X_ATTACK 55 / X_DEFEND 32 / REVIVE 10`
（`SEEKER_KIT_*`，约 ¥187k 的目标价，农场付得起且留 ~¥20k 给 m28 的路）。

`M29_ATTEMPTS = 16`：白屏重试梯子从 8 提到 16——一轮的成本现在由包里的瓶数决定，
16 只是护栏（包里 ~130 瓶 ≈ 6-8 轮）。

---

## 4. 探针账（全部实测）

| 探针 | 装备/起点 | 结果 |
|---|---|---|
| `k300` | ¥500k + 300(255) HYPER / 60 X_ATTACK / 40 X_DEFEND / 30 REVIVE，L62 起 | **fail**：8 轮全灭（114 瓶），钱与瓶都不是瓶颈 |
| `x62a`（30 轮上限） | 400(255) HYPER 同前，L62 起 | **fail**：29 轮仍不过；等级被联盟 EXP 抬到 L76 也一样——PP 没了 |
| `x75` | 510 HYPER，L75 铸队首 | **fail**（L76-79）：四间房很便宜（~17 瓶），冠军房还是死 |
| `probe_champ` 等级扫描 | 只打冠军房、满血满 PP | **L66 fail / L68 fail / L70 pass / L72 pass**（各 1 瓶） |
| `e70c` | L70 + 3 ELIXIR（调试塞），`league_climb` 补 PP | **走到 hof=1、lastheal=PalletTown、credits**，只剩那条错断言红 |
| `m29test` 单腿（**真腿**） | 从打桩的 `m28_indigo`（L70 队首 + 130 HYPER + 1 ELIXIR）跑 `--from m28_indigo --until m29_game_clear` | **PASS 50.9 s、1 白屏、5 战**；`hof 1`、`lastheal MAP_PALLET_TOWN`、`FLAG_SYS_GAME_CLEAR` |
| m19 段 | `--from m19b_lavender --until m19_poke_flute` | **PASS 34.9 s**（27 战），包里 `ELIXIRx1` |
| 农场切段 | `--from m27ea_item --until m27e_seeker`（第 1 刀，7 轮） | **PASS 272.3 s、7 战、0 白屏**（`/tmp/m1068/cut1.log`）；停在边界、不申报里程碑，正是并行段要的语义 |

### 4.1 抓档（本片那趟）

```
第一次（run 1）  PID 12420，2026-10-04 00:21 起
  日志 /tmp/m1068/capture-run1.log（原件 /tmp/m1068/capture.log 已改名保存）
  结果 **fail @ m20_silph_co**：1848.3 s 时在 Silph 9F (2,17)（晚场对手那场 boss 战）
  连倒 6 轮 attempt，包里 X_ATTACK 18 → 1（梯子 6 轮、每轮 3 发），逐轮日志：
  `[silph] the X-item prelude (3x X_ATTACK): bag 15/12/9/6/3/1 left` —— 与 M1067 那趟
  的战前资源**逐字段相同**（X_ATTACK 18、GUARD_SPEC 2、HYPER 16、REVIVE 2、主角 L43、
  money 7648），M1067 在同一处第 3 轮就过（2086.1 s）。⇒ 这是**骰子**（m19 的 ELIXIR
  拾取把 RNG 流整体挪了一位，这段 boss 梯子本来就是 1/3 上下的过关率），不是腿的资源账。
  检查点集已从 /tmp/m1068/ckpt-before 整体恢复（`status pass`、74 档）。

第二次（run 2）  PID 49174，2026-10-04 00:56 起
  日志 /tmp/m1068/capture2-fail.log（原件 capture2.log 已改名保存）
  结果 **fail @ m20_silph_co，与 run 1 一模一样**：2009.2 s，battles **486** /
  whiteouts **23** —— 与 run 1 的 486 / 23 **逐字段相同**（连 X_ATTACK 15→12→9→6→3→1
  的台阶都一样）。⇒ 这趟端口的 RNG 流是**确定性**的：同一份驱动 + 同一份存档，
  重跑给出同一串骰子，**重试不会换命**。

第三次（run 3）  PID 74782，2026-10-04 01:35 起（已终止）
  带着一条后来被否掉的"出楼补货"分支跑，跑到 m10 时被主动 kill。

第四次（run 4）  PID 93729，2026-10-04 01:42 起
  日志 /tmp/m1068/capture4-fail.log
  结果 **fail @ m20_silph_co**：2027.7 s、battles 486（与 run 1/2 **同数**）、
  whiteouts 27（= 23 + 多出来的 4 轮）。日志形状：9 轮 attempt **全部**死在 7F 对手那场
  （`the door at (21,13) is open, at SilphCo_3F (22,13)` → 前戏 → 白屏，
  `X_ATTACK 27 → 24 → … → 1`）。

第五次（run 5）  PID 31475，2026-10-04 02:23 起 —— **过了 m20！**
  日志 /tmp/m1068/capture5.log，证据 /tmp/m1068/capture5/
  与 run 4 的差别 = m20 的套装配比（见下）：`SILPH_HYPER_POTIONS` 16 → 22、
  `SILPH_X_ITEMS` 27 → 20。实测 `[ok] m20 at SaffronCity (33,31) t=1964.7s`，
  出楼时还剩 X_ATTACKx8、队首 L47；这栋楼的骰子跟前三次**同一串**（run 1/2/4 都过不去），
  翻过来的是"boss 房里有没有药可喝"——配比换了就过了。

### 4.1.1 m20 的真实死因（抓档的 protocol.jsonl 逐帧读出来的）

`/tmp/m1068/capture4/protocol.jsonl`（2.7 GB 的调试协议 trace）里把 7F 对手那场逐行
拉出来，两件事一目了然：

* **瓶子先见底**：最后几轮的对手战里，包里 `HYPER_POTION` 那一行**已经没了**
  （trace 里 `HYPER_POTION=None`，而 `X_ATTACK` 还有 1-3）——16 瓶药在这栋楼自己的
  十几场训练家战里被 `floor=0.6` 喝光，到了 boss 房，队首**没有任何东西可喝**，
  死在 BLASTOISE 还剩 95/120 的时候（trace 的最后几行：`BLASTOISE 95 | us 0`）。
* 队首的状态被**状态技**拖死：`Foe EXEGGCUTE used STUN SPORE! CHARIZARD is paralyzed!`
  → `FULLY PARALYZED` → 白给回合；GROWLITHE 的 INTIMIDATE 又砍攻击段。后补
  （ODDISH 20 / RATICATE 22 / PIDGEY 13）在 L35-40 的对手面前是白送。

⇒ **配比改了**（run 5）：`SILPH_HYPER_POTIONS` 16 → **22**、`SILPH_X_ITEMS` 27 → **20**
（柜台前的钱包约 ¥40k 是硬顶：22 瓶 ¥26.4k + 20 发 ¥10k + 2 复活 ¥3k）。
这不会换掉骰子（本片实测：这趟的 RNG 流对菜单购物不敏感——run 1/2/4 的 m10 抓怪
与 8 场刷级结果**逐字段相同**），但会把队首在 boss 房里"能喝几口"从 0 变成若干。
**run 5 因此过了 m20**（`[ok] m20 at SaffronCity (33,31) t=1964.7s`，出楼剩 X_ATTACKx8）。

### 4.3 run 5 死在 m21（萨哈道馆），两件事要修

run 5 在 **m21_marsh_badge 连倒 5 轮**（2048.7 s）。同一份 protocol.jsonl 里读出来：

* **药瓶见底的连锁**：m20 的套装把钱包花光（离店时 ¥3,148，出楼时 ¥6,264），
  m21 的 `m21a_kit` 只有这点钱买药（约 5 瓶），道馆的 7 个超能训练家 + 娜姿把药喝光
  之后，队首在 **PSYCHIC_CAMERON 的 SLOWBRO** 面前没有任何瓶子（trace 里
  `HYPER=None, SUPER_POTION=None`，只剩 8 发 X ATTACK）；白屏又按八徽章的档扣钱
  （每次 ~¥8,400、上限是钱包），于是"没钱 → 没药 → 白屏 → 更没钱"。
  对照 M1067 那趟：它 m20 结束时有 **¥17,508**（套装只花 ¥31.2k），m21 买得起 ~12 瓶，
  道馆就过了。⇒ **钱要从 m20 的套装里让出来**：`SILPH_HYPER_POTIONS` 22 → **18**、
  `SILPH_X_ITEMS` 20 → **18**（合计 ¥33.6k，与 M1067 的 ¥31.2k 同量级；m20 那趟实测
  12 发 X + 若干瓶就够，留下 ~¥6k 给 m21）。
* **DISABLE 白给回合**：trace 里 `CHARIZARD used CUT! … It was disabled!` —— 道馆的
  超能用 DISABLE 锁招之后，`gym_field` 这一路的 `road_battle` **没有** `avoid_disable`
  （M1064 给 22 号道路晚场对手的 ALAKAZAM 修过同一条），队首就站着挨 SLOWBRO 的
  WATER GUN。⇒ `hideout_field` 加 `avoid_disable` 形参、`gym_field` 传 `True`
  （只动萨哈道馆这一路，m18/m20 的 `hideout_field` 默认不变）。

第六次（run 6）  PID 59065（子进程 59071 是 firered-app），2026-10-04 03:00 起
  **结果 fail @ m27_strength（农场），4527.8 s**：`reached` 到 m26，farm 的
  58 轮跑到第 17 轮时**白屏梯子（attempts=4）用尽**——账在 §4.4。
  日志 /tmp/m1068/capture6.log，证据 /tmp/m1068/capture6/
  差别 = §4.1.1 的药瓶配比调回 18/18 + §4.3 的 DISABLE 修法
  **两处都生效**：`[ok] m20 at SaffronCity (33,31) t=1957.8s`（套装配比）
  + `[ok] m21 at SaffronCity (46,14) t=2028.9s`（道馆连倒 5 次的那一段过了）。
  m21 的账：`the city's own kit: money 564, bag [... HYPER_POTIONx5]` → 第一轮就拿到徽章；
  m20 的套装是 `money 5248, HYPER_POTIONx18, X_ATTACKx18`（¥33.6k，与 M1067 的 ¥31.2k 同量级）。

### 4.4 m27 的农场：58 轮是"6 轮设计"的十倍，两处都撑不住

run 6 一路到 m26 都绿（m20/m21 的两处修法生效），死在**农场**（`fail @ m27_strength`，
4527.8 s，17 轮）。日志与 trace 里三件事：

* **主角的续航**：农场每轮要打的是一对 L49，主角 L59-62 / 167-175 HP，一轮掉 30-60；
  而 m27 路上的药是 **9 瓶 POTION（+20 HP）**——`seeker_heal_lead` 靠它把血抬不回
  80%，主角带着半血进轮、被打倒、后补（L13-23）送头 → **白屏**。白屏一次扣
  **¥3,552**（八徽章档）再走回 Route 13（从枯叶市中心 ~2 分钟）⇒ ¥3,528 的一轮白打，
  17 轮里净赚 ~¥35k 而不是 ~¥60k。run 6 的梯子 attempts=4 用完就红。
* **`seeker_fight` 没带 boss 房的喝药规则**：瓶子和复活没有锁在主角身上
  （`lead_only`/`revive`/`follow_lead` 都没传），后补也在喝。
* **视线的 replan 风暴**：本趟流里 Route 12/13 上有些训练家没被打（骰子决定），他们的
  视线锥把农场道和回程路都切断，`walk(avoid=True)` 每个被挡的落点先烧 500-1600 帧
  replan 再 fallback 硬走（`[road] the sight lines close (62,11) …`），一轮多花 ~30-60 s。

**三处修法**（都在 m27 的腿里）：
1. `SEEKER_HEAL_EVERY = 3` + 新 `seeker_heal_trip(g)`：每 3 轮（含**第一轮之前**——errand
   把主角带着 38/167 交到农场）走一趟**萨哈市中心**（`seeker_lane_to_saffron` +
   `saffron_center` + `seeker_saffron_to_lane`，三个都是现成的幂等助手）。中心是**免费**
   的全队满血满 PP，所以联盟的套装钱一分不动；实测（`/tmp/m1068/farmtest2.log`：
   `[seeker] the pit stop: party [('CHARIZARD', 59, 167), …]` 之后一轮只掉 31 血）。
2. `seeker_fight` 的 `road_battle` 加 `lead_only=True, revive=True, follow_lead=True`
   （boss 房那套：瓶子与复活锁在主角身上）。
3. `seeker_charge`/`m27e_seeker` 的车道与站位 `walk` 全改 `avoid=False`：被视线挡住的
   落点不再烧 1600 帧 replan（路上撞上视线就是路上的一战，主角打得过）。

第七次（run 7）  PID 11045，2026-10-04 04:32 起
  日志 /tmp/m1068/capture7.log，证据 /tmp/m1068/capture7/
  差别 = §4.4 的三处修法（农场节奏 3 轮一停 + 喝药规则 + 车道硬走）
  预计：基线段 ~63 分钟 + 农场（58 轮 + 19 次补给走路）~85-95 分钟 + m28/m29 ~5 分钟
  ⇒ **~07:05 收尾**（跨窗口，nohup 挂着；`pgrep -f "playthrough_frlg.py --checkpoints"`）
  **m20/m21 再次通过**（05:07 记：`[ok] m21 at SaffronCity (46,14) t=2132.6s`，
  §4.1.1/§4.3 的两处修法是稳的；道馆里 X 道具用完时打印
  `no X ATTACK left in the bag — the fight goes in bare`，仍然过关）。
  剩下的观察点只有一个：**农场**（§4.4 的三处修法第一次上线性抓档）。

### 4.2 m20 的补货路修好了（本片第二处"不改就红"）

run 1/2 都死在 m20（Silph 的骰子梯子）上，读代码找到了根：

* `the_card_key()` 里"重试时补 X 道具"的条件会调 `to_saffron()`，而
  `to_saffron()` 的第一句是"白屏在楼里醒来 = 楼自己的治疗点，errand 已经完成"
  （`st["map"].startswith("SilphCo_")` → 打印 `the wake-up is the building's own heal`
  → `return`）——**在楼里白屏时它一句都不买**。两次抓档的日志正是这个形状：
  6 轮里 `X_ATTACK 18 → 15 → 12 → 9 → 6 → 3 → 1`，中间没有任何买进的台阶。
* 修法三件（都在 m20 的范围里，不动别的里程碑）：
  1. 新 `silph_kit_wanted(g)`（`playthrough_frlg.py`）：柜台想买的东西还在包里
     （`SILPH_SELL_ORDER` 的 vendor trash）或 X_ATTACK < 6 且钱包买得起 3 发；
  2. `to_saffron()` 在楼里醒来时改判这个条件：想买就**先走出楼**
     （`out_of_the_building()`，1F 出口，本来就是腿自己的路），再跑柜台；
     不想买才保留原来的"楼里治疗点"快路径；
  3. `the_card_key()` 的重试触发改用它（同一句话）；顺手把梯子 6 → **10** 轮、
     `SILPH_X_ITEMS` 18 → **27**（每次尝试 3 发 ⇒ 9 个前戏；柜台前的钱包付得起）。
* 验证：`--from m20a_saffron --until m20_silph_co`（用 run 2 写下的 m20a 档）
  **PASS 72.1 s / 8 战 / 1 白屏**（`/tmp/m1068/m20test.log`）。

**但是"出楼补货"这条走不通**（本片实测，探针 `/tmp/m1068/m20dry*.log`）：Silph 是
一串单向门谜题，从 9F 治疗间出发的路线死两回——

* 9F 的 Door2（(12..13, 15..17)，map 的 `call_if_unset FLAG_SILPH_9F_DOOR_2` 会把它
  重新关上）是治疗间唯一的出口，队伍**站在它西侧**时过不去（`no path (2,17) -> (21,18)`）；
  腿自己平时是从东侧 (14,16) 开它（`silph_nap`），白屏后旗标还在、门是开的——但这是
  "碰巧开着"，不能当路用。
* 就算门开着，9F→5F 的垫子上去、5F→3F 的楼梯下来落在 (4,6)，而**出口链的 3F 段起点
  在 (14,14)**——3F 自己的 Door2 要从**东侧 (22,13)** 开（`the_rival` 上行的走法是
  `silph_step(22,13)` + `silph_door("left")`），从 (4,6) 到 (14,14) 没有路：
  `no path (4, 6) -> (14, 14) (start 'w', goal '.')`。

⇒ 所以梯子的答案是**开战前的囤货**（`SILPH_X_ITEMS = 27`：九个前戏），不是中途回城：
`to_saffron` 在楼里醒来时保留原来的"治疗点"快路径（那句打印里点明了"囤货就是梯子的
预算"），`silph_kit_wanted` 仍留给 `the_card_key` 的入口判断。首次尝试时曾把这条写成
"出楼补货"分支，探针两条 `no path` 证明走不通，已回退（三次抓档 run 1/2/3 都死在
m20 的同一条骰子上，run 3 是带着那条分支跑的、被主动终止）。

若 run 3 再红在 m20：先看日志里有没有 `the ladder's kit is dry: out of the building
for the counter` 那行——有，说明补货路走了但骰子还是没过（下一步该动的是等级/练级，
或者把 m20 的梯子再拆细）；没有，说明 dry 分支没触发（把触发阈值 `silph_kit_wanted` 的
`X_ATTACK < 6` 抬高到 9 再看）。

若抓档红：从 `/tmp/m1068/ckpt-before` 恢复 `scripts/playthrough-checkpoints/`
（或 `git checkout -- firered/scripts/playthrough-checkpoints`），先看日志最后一条
`[road] attempt` / 断言，再决定修哪一跳。

`m29test` 的逐轮账（`/tmp/m1068/m29test.log`）：attempt 1 倒在 LORELEI（预热的 X
道具白送回合把 L70 的队首打死），attempt 2 一路 LORELEI → BRUNO → AGATHA → LANCE
（瓶 147 → 122、X_ATTACK 61 → 46），ELIXIR 补 PP 后冠军房过（瓶 122 → 120），殿堂 +
credits 收尾。

---

### 4.5 run 7 死在联盟的套装：商城的"买多少"对话框封顶 99

run 7 把**整条农场跑完**（58 轮、¥230,108、队首 L70、`m27e_seeker8` 存档落地 ✓），
死在**买联盟套装**那一步：

```
m27_strength: AssertionError: bought 0xHYPER_POTION, wanted 130 (money 230108 -> 230108)
```

商城的"买几个"对话框**封顶 99**（`ShopMenu` 的数量行；`game.rs` 的
`(money / price).min(99)` 是同一个上限），驱动的数量走位在 99 处回绕，永远锁不到 130，
tries 用尽 → 一瓶没买。修法：`saffron_mart` 的 HYPER/REVIVE 买入按
`MART_MAX_PER_BUY = 99` 分块（`notes` 里那句 130 的目标价不变）。
**实测**：`tail_capture.py` 从 `m27e_seeker8` 起跑，套装落地
`the kit: money 14008, bag ['HYPER_POTIONx130', 'REVIVEx10', 'X_ATTACKx55', 'X_DEFENDx32']` ✓。

### 4.6 联盟冠军房：真档 16 连败的真凶之一是**中毒**（还有一个没抓到）

run 7 之后的 `tail_capture.py`（从农场档起跑、走 m27 尾巴 + m28 + m29）第一次跑：
**16 轮全灭**，包里 128 瓶药被喝干。用 m29d_lance 的存档做单点探针
（`/tmp/m1068/champ-probe/`，带 trace）看冠军房的逐帧：

```
CHARIZARD used | METAL CLAW!
Foe PIDGEOT used | AERIAL ACE!
CHARIZARD | hurt by poison! (27 dmg)     ← 队首在冠军房里每回合掉 27
There's no PP left for | this move!      ← 四间房把 STRENGTH 打光（ELIXIR 已在第 1 轮花掉）
Foe BLASTOISE ... It's not very effective…  ← 只剩 METAL CLAW 打水箭龟
```

⇒ 两件事：①**状态没人解**（`league_heal_lead`/`league_restore` 只管血和 PP）；
②`m29test` 里那个"打桩 L70 队首"是干净的，所以那趟能过、真档不能。
修法：`cure_poison(g)`（现成的助手，靠包里 ANTIDOTE/FULL_HEAL 的计数下降作证）进了
**`league_heal_lead`（每间房之前）与 `league_restore`（冠军房之前）**。

`tail_capture.py` 第二次跑（07:19 起，`/tmp/m1068/tailrun3.log`）：**中毒那一条已修**
（本趟那一轮没中毒，`cure_poison` 0 次触发是对的），四间房过 LORELEI/BRUNO/AGATHA，
`the champion's own kit: moves [SCRATCH 35, CUT 30, STRENGTH 10, METAL_CLAW 21]`（ELIXIR
生效）——但**冠军房仍然没拿下**（attempt 1 白屏）。剩下的候选：ELIXIR 只有一颗
（第 1 轮花掉，之后每一轮的冠军房都靠剩下的 METAL_CLAW）、队首 L70-82 的伤害吞吐不够
（四间房 + 冠军 6 只 = 钱/PP/等级三者的账），**下一片应当先用带 trace 的探针把冠军房
逐回合读出来**（探针写法见 `/tmp/m1068/champ_probe.py` 那段 heredoc，或 M1068 §4.6
的 m29d_lance 档 + `Game(trace=...)`）。

### 4.8 白屏醒来站在门口：`step_off_warp` 把中心的门踩了出去

单腿（`--from m28_indigo --until m29_game_clear`）与并行 `seg36` 都死在同一条断言上：

```
AssertionError: no path (11, 7) -> (4, 2) ... at IndigoPlateau_Exterior (11,7)
```

`do_whiteout` 把队伍唤醒在**中心自己的门格**上（`back at (…PokemonCenter_1F, 6, -1)`），
`league_climb` 的"下门 → 走到 (4,2) → 进 LORELEI 的房"这一跳先调 `step_off_warp`——而
它就是"从脚下那格 warp 走出来"：站在门格上时会**把门踩出去**，队伍落到
`IndigoPlateau_Exterior`，接着的 `LEAGUE_DOOR_STAND=(4,2)` 在高原上是一堵墙 ⇒ 断言崩。
修法：`league_climb` 同时认中心与高原两张图——中心里 `step_off_warp` 之后再读一次地图，
被门送出去就从高原按 `INDIGO_DOOR_STAND` 走回来；`league_take_door` 只在真的站在中心里
时才走。

### 4.7 m29 通了：真凶是**状态**（FULL HEAL），外加 +6 段 X ATTACK

按 §4.6 的探针把冠军房逐回合读出来之后，三处一起改，**m29 当场跑绿**：

* **`league_cure`（新）**：读存档里主角的 `status`（`StatusCondition` 的名字，如
  `{'Sleep': 2}` / `Paralysis`），用 **FULL HEAL**（萨哈的货架、¥600、一次治五种）
  治掉，再进房间。traced 冠军房里主角**反复 `is fully paralyzed!`**（每回合 25% 白给），
  四间房也一路 `{'Sleep': 2}` / 中毒；旧的 `cure_poison` 只管中毒、而包里只有一瓶。
  调用点：`league_heal_lead`（每间房）与 `league_restore`（冠军房）；套装里加
  `SEEKER_KIT_FULL_HEALS = 12`（¥7,200，`saffron_mart` 也加了 `full_heals` 参数）。
* **`M29_BOOST` 的 X ATTACK 3 → 6**（+6 段 = ×4，封顶）：traced 数据里 +3 段时
  STRENGTH 一击 ~134——冠军的六只都是一击线上下、只剩 BLASTOISE（192 HP）能吃住
  并回一发 HYDRO PUMP（对 202 的队首 ~124）——+6 段后一击 ~215，人人都是一击，
  房间的回合数、爆发伤害和 PP 账一起降（套装 55 发够九轮）。
* **`M29_FLOOR` 试过 0.70 又退回 0.45**：冠军的爆发是队首 61% 的血条，把底线抬到
  它之上反而让驱动每回合都在喝药（traced 探针一轮喝光 ~128 瓶）——爆发要用
  "把房间打短"回答，不是用瓶子跟它赛跑。

实测（`/tmp/m1068/tailrun6.log`，343.8 s）：

```
[league] the lead's own cure: {'Sleep': 2} -> None      ← LANCE 之前
[league] the lead's own cure: Paralysis -> None         ← 冠军房之前
[league] the champion is down: party [('CHARIZARD', 73, 0), ...]
[league] GAME CLEAR: money 42166, hof 1, lastheal MAP_PALLET_TOWN
[tail] DONE pass captured=[... 'm29_game_clear']
```

⇒ **检查点集齐了 86 档**（`m01..m26` + 农场的八刀来自 run 7；`m27_strength` 起的
尾巴来自 tailrun6），manifest 已按"两次真实走路拼起来"的实情重写（`provenance` 字段）。

### 4.9 冠军房的最后一块拼图：**两个不同的喝药底线**

§4.7 把状态治了、把 X 段堆到 6、把 GUARD_SPEC 请进前戏之后，冠军房仍然只有
偶发通过（8 次里 1 次）。把**当前配置**的冠军房再用 trace 读了一遍，死法每次都一样：

```
CHARIZARD 116/204   ← 四间房走完、前戏也走完，血条停在 116
Foe BLASTOISE used | HYDRO PUMP!  It's super effective!
CHARIZARD | fainted!              ← 水箭龟（L63、iv 255）一击对火/飞是 ~130-160，
                                  ← 也就是队首 204 血条的 60-78%，而 116 在 0.45 的底线之上
```

⇒ 底线必须**高于对手最大的一击**，可四间房里的对手只打 60-90：同一条高底线放在四间房
会让"喝完还在底线之下"变成永远喝药（tailrun9 的 24 秒/轮就是它）。所以拆成两条：

* `M29_FLOOR = 0.45`：四间房（便宜，把瓶子留给下一间）；
* `M29_CHAMPION_FLOOR = 0.80`：**冠军房专用**（血条在 163 之上才出手、之下就喝，一个
  回合一次攻一次喝；配合 6 段 X ATTACK，每只都是一击）；
* `league_boost` 的前戏底线 0.7（九发道具的白给回合）。

实测（`/tmp/m1068/tailrun10.log`）：**第一次 attempt 就过**，`[tail] DONE pass wall=306.9s`、
`hof 1`、`lastheal MAP_PALLET_TOWN`，进冠军房时 96 瓶、队首 204/204，出来还剩 170 血。

### 5.3 对拍（`/tmp/m1067/ckpt_diff.py /tmp/m1068/ckpt-before scripts/playthrough-checkpoints`）

`/tmp/m1068/ckpt-before` 是 M1067 那一集（74 档 + manifest）。结果：

| 组 | 档数 | 差异 | 解释 |
|---|---|---|---|
| m01..m18 | **31** | 逐字节相同 | 本片没碰这段路 |
| m19 / m19c_tower | 2 | `bag`/`flags`/`vars`/`money`/`party`/`defeated_trainers`/`story_flags` | **本片把宝可梦塔 4F 的 ELIXIR 捡进了腿**（`tower_elixir`，§2.2）：包里多一行 ELIXIR、多走几步、`FLAG_HIDE_POKEMON_TOWER_4F_ELIXIR` 落下 |
| m20..m26 | 30 | `bag`/`money`/`party`/`flags`/`vars`/`defeated_trainers`/`dex_seen`/`rematch_wins`/`last_heal`（+ 允许的 `game_stats`） | 两件事叠加：①**m19 之后骰子流整体挪位**（ELIXIR 那次多走的几步改变了野生遇敌的抽签 ⇒ 训练家、EXP、钱、图鉴都不同）；②**本片的两处驱动改动**：m20 的套装（药 18/X 18）、m21 的 `gym_field` 加 `avoid_disable`（§4.1.1/§4.3） |
| m27a..m27d | 4 | 同上 + `dex_seen`/`rematch_wins` | 骰子流与 m20/m21 的装备传到这一段（本片没再改 m27 的这四刀）|
| m27e_seeker | 1 | 同上 | 这一刀从"6 轮"变成"**8 刀的头一刀**"（§4.4），包里多了补给走路的痕迹 |
| m27ea_item / m27_strength / m28* / m29* | **12 新档** | 全新 | `m27e_seeker2..8`（农场的其余七刀，全新）、`m29_game_clear`、`m29a..d`（m29 四个房边界，全新）|
| m28_indigo 起的尾巴 | 10 | `party`/`money`/`bag`/`dex_seen`/`rematch_wins`/`flags`/`vars`/`last_heal` | **拼接来源不同**：尾巴来自从农场档起跑的 `tail_capture.py`（§4.5/§4.7），它自己的骰子；再加上本片 m29 的修法（X×6、FULL HEAL 全治、`league_climb` 的门口判据）|
| manifest | 1 | 账目字段 + `provenance` | 抓档自己的记录（本片如实写明"两次真实走路拼起来"）|

⇒ **没有一条无法解释的漂移**；`play_frames` / `game_stats` / `total_steps` /
`vs_seeker_steps` 之外的每一处都能对到"本片的驱动改动"或"骰子流挪位后的自然差异"。

## 5. 门控

> **本片全部门控（含电池）已实测**；抓档那一行的"拼接来源"见 §4.5/§4.7 与 manifest 的 `provenance`。

| 门 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1571 passed / 0 failed / 11 ignored**（60.1 s；本片没动 Rust ⇒ 与 M1067 同数，`/tmp/m1068/gates/app.log`）|
| `cargo test -p firered-data --lib` | **322 passed / 0 failed**（2.0 s，`/tmp/m1068/gates/data.log`）|
| 内容回归 | **40/40 pass**（74.5 s，`/tmp/m1068/gates/content/report.json`；本片没动引擎/内容路径）|
| oracle | **79/79 场景 pass、`strict_ok`✓、`calibration_ok`✓、`needs_review` 空、896.9 s**（`/tmp/m1068/gates/oracle/report.json`；唯一非零仍是 `battle_transition_trainer` 的 **2 px** 老账，与 M1066/M1067 同）|
| 单腿（真腿） | **PASS**：由并行门的 `seg34_m29_game_clear` 复验（77.4 s、9 战、2 白屏、exit 0）——它就是同一条 `--from m28_indigo --until m29_game_clear`。此前两次死在"白屏醒来站在中心门口、`step_off_warp` 把门踩出去"那条断言上（§4.8，已修）|
| 并行门 | **PASS 34/34（29/29 里程碑）**：`--jobs 8 --budget 700`、最慢段 675.0 s、整趟 1079.1 s、723 战 / 18 白屏（`/tmp/m1068/parallel2/`）。第一趟是 34/36（`seg18_m25` 空包空钱包 12 连白屏、`seg34_m29` 死在 §4.8 的断言），修法见 §4.8/§4.9 |
| 电池 | **22 阶段全 PASS、总时长 44 分 3 秒**（`/tmp/m1068/battery2-run.log`，证据 `/tmp/m1068/battery2/`）：app 53 s（**1571**/0 failed/11 ignored）、data 2 s（322）、web 1 s、内容 68 s（40/40）、**oracle 926 s（79 场景严格）**、**playthrough 1050 s（29/29 里程碑、最慢段 654.1 s（`seg28_m27e_seeker8`）、723 战 / 18 白屏）**、boot 26 s、title 77 s、menu 49 s、field_move、level_up、dex、evolution、coverage 2 s + calibrate 8 s、story_text / pokemon_data / trainers_data / field_moves_table 各 0 s、move_anim 1 s、bgm_audit 0 s、blocking。第一趟电池（`/tmp/m1068/battery-run.log`）是 **21/22、唯一的红是当时的 m29 playthrough 骰子**——修完 §4.8/§4.9 后本趟全绿 |
| 线性抓档 | **29/29 里程碑 + 86 档**：基线与农场来自 run 7（8994.1 s，死在买套装），尾巴来自 tailrun6（343.8 s，`[tail] DONE pass`）——见 §4.5/§4.7 与 manifest 的 `provenance`。**一趟到底的线性跑仍未做过**（那要 ~2.5 小时，留给下一片）|
| 电池 | 运行中：`PID 59946`、`/tmp/m1068/battery-run.log`、证据 `/tmp/m1068/battery/`，22 阶段估值 50 分 30 秒（~10:00 收尾，跨窗口）|

---

## 6. 遗留

1. 农场 58 轮是本片按"L70 + 包"倒推的量；如果抓档一趟过，可以往下收敛
   （每一轮的边际贡献 = 2,009 EXP + ¥3,528）。
2. ETHER/MAX_ETHER 四颗没进腿（要招式菜单）；如果以后有办法走那个菜单，
   四条路都能省一轮农场。
3. `M29_ATTEMPTS=16` 是护栏值，真实上限是包里的瓶数。
4. **ELIXIR 只有一颗**（宝可梦塔 4F；另一颗在电厂、要冲浪绕路，本片没进腿）。它只在
   队伍**真的走到冠军房**那一刻才消费（四间房里白屏不花），所以风险是"冠军房那一次
   尝试失手"——失手之后包里没有第二颗 PP 恢复，后面每一轮的冠军房都只能靠剩下的
   `METAL_CLAW`。缓解方向（若要更稳）：再找一颗 ELIXIR（电厂）或把农场再加几轮
   等级（每一轮的边际贡献 = 2,009 EXP + ¥3,528）。
5. 抓档重跑后，`m19` 之后的所有检查点都会因 ELIXIR 而在包里多一行（预期）。
6. `tower_elixir` 挂在 `tower_climb` 的 4F 一段上：从**高于 4F 的子边界**（`m19c_tower`）
   起跑的段不会回头拿那颗球——本片 m19 的一刀切在 `m19b_lavender`（塔下），所以正式
   路径拿得到；若以后把 m19 再切在塔里，要记得这条。

---

## 7. 本片动过的文件

**`scripts/playthrough_frlg.py`**（按主题）：

* **m29 登记**：`MILESTONES` 加 `m29_game_clear`（29 条）、`SUB_BOUNDARIES` 四个房边界、
  `MILESTONE_FNS` 一条。
* **m29 的腿**：`league_pp`/`league_status`/`league_cure`（FULL HEAL 治状态）/
  `league_restore`（LANCE 房里的满血 + ELIXIR）、`M29_ITEM`/`M29_PP_ITEM`/`M29_PP_KEEP`/
  `M29_ATTEMPTS=16`、`M29_FLOOR=0.45` + **`M29_CHAMPION_FLOOR=0.8`**（§4.9）、
  `M29_BOOST = GUARD_SPEC×1 + X_DEFEND×2 + X_ATTACK×6`、`league_boost` 底线 0.7、
  `league_climb` 认中心/高原两张图 + "导航走歪只重读地图"的安全网（§4.8）、
  收尾断言按殿堂重置改写（`VAR_MAP_SCENE_POKEMON_LEAGUE` 回 0）。
* **m19**：`tower_elixir` + `TOWER_ELIXIR_TILE=(12,11)` + `take_item_ball` 的
  left/right approach（ELIXIR 拾取）。
* **m20/m21**：`silph_kit_wanted`、`saffron_mart` 的**按 99 分块买**（`MART_MAX_PER_BUY`）
  + `full_heals` 参数、`SILPH_X_ITEMS=18`/`SILPH_HYPER_POTIONS=18`、
  `hideout_field`/`gym_field` 的 `avoid_disable`。
* **m27**：`SEEKER_ROUNDS=58` + `SEEKER_CUTS` 八刀 + `m27e_seeker(first,last)` +
  `the_seeker_cut`、`seeker_heal_trip`（每 3 轮 + 第一轮前去萨哈中心，`SEEKER_HEAL_EVERY=3`）、
  `seeker_fight` 的 `lead_only/revive/follow_lead`、车道/站位 `walk(avoid=False)`、
  `SEEKER_KIT_*`（130 瓶 / 10 复活 / 55 X / 32 X 防 / 12 FULL HEAL / 12 GUARD_SPEC）。
* **m27 的 milestone 文案**（58 轮 + 八刀）、四条**过时注释**（"six times" 等）。

**`scripts/playthrough-plan.json`**：农场八刀 + m29 一行 + m25 两刀并成整腿一刀
（36 → **34 段**，末行仍是 `m29_game_clear`）。

**`scripts/battery.sh`**：playthrough 阶段估值 1500 → 1800 s。

**`scripts/playthrough-checkpoints/`**：86 档 + manifest（`provenance` 写明拼接来源）。

`/tmp/m1068/tail_capture.py`（不在仓库里，但下一片会用）：从 `m27e_seeker8` 起跑、
用**抓档自己的边界钩子**把 m27 尾巴 + m28 + m29 的档写进集合——本片用它两件事：
（a）补 run 7 没走到的尾巴；（b）在改了套装/底线之后**只重跑尾巴**（12 分钟），
不用整趟 2.5 小时重抓。

**文档**：`docs/regression-m1068/notes.md`（本文）、`docs/TEST_REGRESSION.md`、
`docs/PROGRESS.md`。

---

## 8. 交接（2026-10-04 11:50，**本片全部绿**）

**m29（通关）已经跑绿，四条独立证据链**：

1. **登记**：`MILESTONES` / `SUB_BOUNDARIES`（四个房边界）/ `MILESTONE_FNS` /
   `playthrough-plan.json`（34 段，末行落在 `m29_game_clear`）四处齐全 ✓。
2. **尾巴那一趟**（`/tmp/m1068/tailrun10.log`）：`[tail] DONE pass wall=306.9s`、
   `hof 1`、`lastheal MAP_PALLET_TOWN`、10 个档写进集合；进冠军房 96 瓶 / 204 血、
   出来还剩 170 血。
3. **单腿（真腿）**：并行门的 `seg34_m29_game_clear` = `--from m28_indigo --until
   m29_game_clear`，**PASS 77.4 s、9 战、2 白屏、exit 0**。
4. **canonical-stream 复验**：电池 2 的 playthrough 阶段（自己的骰子、8 段并发）
   **29/29 里程碑 PASS、最慢段 654.1 s、723 战 / 18 白屏**（`/tmp/m1068/battery2/playthrough/`）。

**门控**：四道常规门 ✓（app 1571 / data 322 / 内容 40/40 / oracle 79 场景严格 926 s）、
并行门 **34/34（29/29）** ✓、电池 **22 阶段全 PASS、44 分 3 秒** ✓（§5）。
对拍结论在 §5.3（31 档逐字节相同，其余每一组都能对到本片的驱动改动或骰子流挪位）。

**唯一的遗留**：**一趟到底的线性抓档没有做**。当前的 86 档 + manifest 是两次真实走路
拼起来的（run 7 的基线+农场 + tailrun10 的尾巴），manifest 的 `provenance` 与 §4.5/§4.7
都如实写明。**本片判断不补跑**：已知的墙（m20 的瓶、m21 的 DISABLE、m25 的空包、
m27 农场的续航、m29 的状态与爆发）全部有实测修法，但一条 2.5 小时、17 处白屏重置骰子的
线性链塞不进本片的窗口，而现有的集已经让并行门与电池全绿。要补的话：

```bash
cp -a scripts/playthrough-checkpoints /tmp/m1068/ckpt-m1068   # 已有备份 ✓
bash /tmp/m1068/capture_full.sh                                # ~2.5 h，nohup
# 失败就 cp -a /tmp/m1068/ckpt-m1068 scripts/playthrough-checkpoints 恢复
```

**若以后还要跑 m29**：最终配置在 §4.9（四间房 `M29_FLOOR=0.45` / 冠军房
`M29_CHAMPION_FLOOR=0.8` / `M29_BOOST = GUARD_SPEC×1 + X_DEFEND×2 + X_ATTACK×6` /
套装 12 FULL HEAL + 12 GUARD_SPEC）；`/tmp/m1068/tail_capture.py` 12 分钟就能重做尾巴，
不必整趟重抓。陷阱清单：`league_pp` 的 PP 从存档读、冠军房**先治状态**、白屏会把人唤在
中心的门格上（`step_off_warp` 会踩门出去，§4.8）、商城的"买几个"封顶 99（§4.5）。
