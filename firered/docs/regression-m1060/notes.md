# M1060 —— 战斗规则「读错一侧 / 不清 volatile」族（审计后第一批）

日期：2026-10-02。仓库 HEAD `93faf08b`（M1059 之后）。作业单：M1060 —— 按
`.kimi-code/m1060-audit.md` 的**确凿偏差**批次修四条：A. DISABLE/ENCORE/SPITE 读错状态、
B. 换人不消 volatile、C. INTIMIDATE 只在攻击阶段为 0 时降、D. FORESIGHT/ODOR SLEUTH
单打只做了一半。原型是 M1057 修掉的 IMPRISON（`docs/regression-m1057/notes.md` §4.1）。

**状态：绿。** 四条全部照原作改掉，每条一支新单测（含负例），另有 4 条旧单测被改
（3 条因为旧的错误行为被编码进去而按原作改写断言、1 条只改了字段名）。app 单测
**1553 → 1559**、data 322 不变、内容
**39/39**、oracle **79/79 严格**（残差合计 2 px，唯一非零仍是 `battle_transition_trainer`
那笔老账）、单腿 **m25_volcano_badge → m26_earth_badge PASS**、并行 **26/26**。

## 1. 改动（逐条：原作怎样 / 端口改前改后 / 单测钉住什么）

### 1.0 汇总表

| # | 文件:位置 | 改动 |
|---|---|---|
| 1 | `crates/firered-app/src/battle.rs:11252`（DISABLE）、`:11284`（ENCORE）、`:11734`（SPITE） | 三处改成读「目标上次实际用出的招」`*_last_move`，按**招表里找槽**；SPITE 扣 `(Random() & 3) + 2`（2–5）、`pp <= 1` 失败 |
| 2 | `battle.rs:6912`（新 `switch_in_clear`）+ `:7027`（`try_switch_with`）、`:9502`（AI 换人）、`:4446`（对手倒下后替补上场）、`:6500`（`Step::AutoSwitchBackup`） | 四个入场口收敛到一份 `SwitchInClearSetData` 清单；对手换下时把状态回写 `Mon.status` |
| 3 | `battle.rs:4286`（新 `intimidate_drop`，`apply_intimidate`/`switchin_lines` 共用）+ `double_battle.rs:6863` | 删掉 `attack == 0` 门槛（改成「未到 -6 就 -1」），补 SUBSTITUTE / CLEAR_BODY / HYPER_CUTTER / WHITE_SMOKE 四个 guard |
| 4 | `battle.rs:12220`（命中）、`:12556`（挂标记）、`:13148`（类型表那一半）、`:7458`（AI 评分） | FORESIGHT 标记改成按「被标记的 battler」两侧各一份；类型那一半按双打那把尺补上；AI 评分改读被标记的**目标**侧 |
| 5 | `battle.rs`（tests ×6 新增 + 4 条旧测按原作改写） | 见每条末尾 |
| 6 | 双打 `entry_intimidate` | 与 C 同病（作业单点名），一起改 |

### 1.1 A. DISABLE / ENCORE / SPITE 读错状态（作业单 §1A）

* **原作**：三者都从 `gLastMoves[gBattlerTarget]` 出发 —— `Cmd_disablelastusedattack`
  （`src/battle_script_commands.c:7617-7640`）在目标招表里**找那一招所在的槽**，
  找不到（或槽里 PP==0）就跳 `BattleScript_ButItFailed`；`Cmd_trysetencore`
  （`:7642-7677`）同一来源，另加 STRUGGLE / ENCORE / MIRROR_MOVE 拒绝与 PP==0；
  `Cmd_tryspiteppreduce`（`:7943-7982`）要求 `pp[i] > 1`，然后扣
  `(Random() & 3) + 2`（2–5，且不超过槽里现有的 PP）。`gLastMoves` 的唯一记录点是
  `:4253`，`SwitchInClearSetData`（`src/battle_main.c:2394`）与开战时（`:2230`）置
  `MOVE_NONE` —— 所以「这只怪从没出过招」时三招全失败，"上次的招"可以是上一回合的。
* **端口改前**：三处都读 `b.enemy.moves.last()` / `b.player.moves.last()`
  （**招表最后那一格**，不是用过的招）；SPITE 固定扣 4、门槛只有 `pp != 0`。
  审计里那条最小场景（对手 4 招、刚用过槽 0 的招 → 端口锁/扣槽 3）逐字成立。
* **端口改后**：三处都读 `*_last_move`（这份正确的量就在旁边，TORMENT/MIMIC 在用），
  按名字在招表里定位槽；SPITE 的抽样放在原作的位置（**pp>1 门之后、扣 PP 之前**），
  DISABLE/ENCORE 的抽样位置一个字节没动。
* **单测**：新 `disable_encore_and_spite_read_the_used_move`
  （`battle.rs:32708`）—— 4 招怪、`enemy_last_move = GROWL`（槽 0）：
  DISABLE 锁 GROWL、ENCORE 锁 GROWL 且下一回合逼出 GROWL、SPITE 只扣 GROWL
  2–5 点且槽 3 不动；负例三支：`enemy_last_move = None` ⇒ 三招全 "But it failed!"，
  SPITE 在 `pp == 1` 时整招失败且一点不扣。旧测 `disable_and_encore` 与
  `move_effect_pp_sleep_lock` 的 SPITE 段按新规则改写（旧断言读的正是"最后一格"）。

### 1.2 B. 换人不消 volatile（作业单 §1B）

* **原作** `SwitchInClearSetData`（`src/battle_main.c:2329-2441`）逐项（本片对着源码一条
  一条过）：
  * 非 BATON_PASS：`statStages` 归零（只归自己那份）、`status2`/`status3` 归零、
    `gDisableStructs[active]` **整个**置 0（ENCORE/DISABLE/TORMENT 计时器/TAUNT/
    STOCKPILE/替身 HP/滚动·连续切计数…）、`gLastMoves[active] = MOVE_NONE`、
    `gBattleResources->flags->flags[active] = 0`；
  * 两支都做：别人身上「指向这只怪的」INFATUATION、被这只怪缠住的 WRAPPED；
    非 BATON_PASS 另加别人身上的 ESCAPE_PREVENTION / ALWAYS_HITS（若施加者=这只怪）；
  * BATON_PASS 白名单：`status2` 保 CONFUSION|FOCUS_ENERGY|SUBSTITUTE|
    ESCAPE_PREVENTION|CURSED；`status3` 保 LEECHSEED|ALWAYS_HITS|PERISH_SONG|
    ROOTED|MUDSPORT|WATERSPORT；`statStages` 保留；DisableStruct 只回拷
    substituteHP / batterWithSureHit / perishSongTimer / batterPreventingEscape。
* **端口改前**：`try_switch_with` 的清单缺 taunt/love/nightmare/stockpile/sub/ingrain/
  bide/last_move/last_hit_type…；AI 换人（`try_enemy_switch`）只清 8 项；
  `enemy_spikes_chain`（对手倒下后的替补）把 `enemy_status` 直接置 None；
  `Step::AutoSwitchBackup`（我方倒下后的替补）只清 6 项；**对手的状态从不回写**
  `Mon.status`（玩家侧有），所以中毒的敌怪换下再上场毒就没了。
* **端口改后**：新 `Battle::switch_in_clear(is_player, baton_pass)`
  （`battle.rs:6912`），四个入场口都走它：`try_switch_with`（主动换人；`keep_buffs`
  就是 BATON_PASS）、`try_enemy_switch`、`enemy_spikes_chain`、`Step::AutoSwitchBackup`。
  对手换下时 `self.enemy.status = Some(self.enemy_status)` 回写（玩家侧本来就有）；
  BATON_PASS 按白名单保留，并把 **CONFUSION 带到接班人**（`status2` 白名单里那一项，
  端口把混乱存在 `Mon.status` 里，所以显式搬一次）。
* **顺带按原作纠正的两处旧行为**（旧测把错的编码进去了，已改断言）：
  BATON_PASS **保留** PERISH_SONG 计数（旧测写 "perish not passed"）、**不保留**
  WRAPPED（旧测写 "bind passed"）。
* **单测**：
  * `a_switch_in_clears_the_volatile_set`（`battle.rs:34022`）—— 给首发挂满一整套
    volatile（ENCORE/DISABLE/TAUNT/TORMENT/替身/INGRAIN/NIGHTMARE/STOCKPILE/爱慕/
    FOCUS/CURSE/逃跑封锁/IMPRISON/DESTINY/GRUDGE/蓄力/`gLastMoves`/BIDE）换人后逐项
    断言清空；**"被 ENCORE 的怪换下再上场不再被锁"**（换上一个只会 GUST 的怪，
    下一回合打的必须是 GUST）；"中毒怪换下再上场仍是中毒"（往返各一次）。
  * `an_enemy_switch_keeps_the_status_and_sheds_the_volatiles`（`:34099`）—— AI 换人
    （PERISH 链拉它下场）：换下的那只在队伍行上**仍中毒**，新上场的怪不带
    ENCORE/TAUNT/替身/`gLastMoves`。
  * `baton_pass_keeps_buffs`（改写，`:33959`）—— 白名单逐项：stages/寄生/灭亡计数/
    替身/FOCUS/CURSE/INGRAIN/逃跑封锁/混乱留下，WRAPPED/ENCORE/STOCKPILE/NIGHTMARE
    丢掉。

### 1.3 C. INTIMIDATE 每次进场都降（作业单 §1C）

* **原作** `data/battle_scripts_1.s:3985-4011`（`BattleScript_IntimidateActivates`）：
  对每个对手 `setstatchanger STAT_ATK, 1` → `statbuffchange`，**只有已经 -6** 才会
  跳 `BattleScript_IntimidateFail`；前面还有三道显式分支：替身（`:3990`，**静默**失败）、
  以及 CLEAR_BODY / HYPER_CUTTER / WHITE_SMOKE（`:3991-3993` →
  `BattleScript_IntimidateAbilityFail`，印一页 "prevented … from working"）。
* **端口改前**：`battle.rs:4277`/`:4334`（开局两侧 + 换入）与双打
  `double_battle.rs:6874` 都带 `attack == 0` 门槛，也没有替身/特性 guard。
* **端口改后**：新 `intimidate_drop(user_is_player)`（`battle.rs:4286`）统一实现
  —— 替身/`-6` 静默返回、三特性走 `stat_drop_guard`（端口既有的那句
  "{name}'s {ability} prevents stat loss!"）、否则 `stages.attack -= 1`；
  `apply_intimidate`（开局两侧）与 `switchin_lines`（换入）都调它；双打的
  `entry_intimidate`（`double_battle.rs:6863`）同病一起改。
* **单测**：`intimidate_drops_attack_on_every_entry`（`battle.rs:34251`）—— 换威吓怪
  进场时目标 `-1 → -2`、`+1 → 0`（对面先强化的场景）；负例：`-6` 封顶静默、
  替身静默、CLEAR_BODY / HYPER_CUTTER / WHITE_SMOKE 各一支（并断言印了特性名的台词）。

### 1.4 D. FORESIGHT / ODOR SLEUTH 单打补全（作业单 §1D）

* **原作**：`Cmd_setforesight`（`src/battle_script_commands.c:8127-8130`）把
  `STATUS2_FORESIGHT` 挂在**目标**身上；命中判定（`:1045-1052`）读**目标**的这个标记
  → 忽略目标的回避；类型表 `sTypeEffectiveness` 的 `TYPE_FORESIGHT` 行
  （`src/battle_main.c:422`）在 `NORMAL→GHOST` / `FIGHTING→GHOST` 两行**之前** `break`
  —— 表里那两行就在它后面，于是被标记者不再免疫这两系。
* **端口改前**：单打只有一个方向的一半 —— `MoveEffect::Foresight` 只在
  `attacker_is_player` 时置 `foresight_enemy`（对手用 FORESIGHT 什么都不发生），
  命中只在「我方打对方」时把对方回避归 0；**一般/格斗打幽灵的解锁完全没有**；
  AI 的 `AI_CBM_Foresight` 评分读的还是自己那一侧。
* **端口改后**：`foresight_enemy` 拆成 `player_foresight` / `enemy_foresight`
  （标记属于被标记的 battler）；挂标记按目标侧（`:12556`）；命中按目标侧读
  （`:12220`）；伤害计算里若「被打的那一侧带标记 + 招式是一般/格斗 + 防守方有幽灵系」
  就把幽灵系从防守方副本里去掉再算（`:13148`）——与双打 `double_battle.rs:5463-5483`
  同一把尺；AI 评分改读 `player_foresight`（`:7458`）。
* **单测**：`foresight_lets_normal_moves_hit_ghosts_in_singles`（`battle.rs:36371`）——
  我方 RATICATE 对野生 GASTLY：未标记时 HYPER FANG `eff_x10 == 0`、0 伤（负例）；
  FORESIGHT 命中后同一招落伤；**反向**：对手标记我方幽灵后对手的一般招也落。
  `foresight_cancels_the_marked_evasion_in_singles`（`:36423`）—— 目标回避 +6 时
  未标记 60 次里会 miss（种子固定，计数稳定）、标记后 20 次全中（负例+正例）。

## 2. 门控

| 门 | 数字 | 证据 |
|---|---|---|
| app 单测 | **1559 passed / 0 failed / 11 ignored**（M1059 的 1553 + 本片 6 条） | `/tmp/m1060/gates/app_tests.txt` |
| data 单测 | **322 passed / 0 failed**（一行未动） | `/tmp/m1060/gates/data_tests.txt` |
| 内容回归 | **39/39 pass**（81.7 s；双胞胎双打那条也绿） | `/tmp/m1060/content/report.json` |
| oracle | **79 场景、严格（`strict_ok: true`）、逐张 pass**；残差合计 **2 px**（唯一非零 = `battle_transition_trainer` 那笔老账）；校准 **`calibration_ok: true`**、911.4 s | `/tmp/m1060/oracle/report.json`、`/tmp/m1060/gates/oracle.log` |
| playthrough 单腿 | `--from m25_volcano_badge --until m26_earth_badge` **PASS**（48.8 s、11 战、1 白屏） | `/tmp/m1060/leg/`、`/tmp/m1060/gates/leg.log` |
| playthrough 并行 | **26/26**（16 段全绿、605 战 / 16 白屏、最慢段 270.0 s、墙钟 333.5 s） | `/tmp/m1060/parallel/first-clear-report.json`、`segments.json`、`/tmp/m1060/gates/parallel.log` |

逐段表（并行门，`--jobs 8 --budget 240 --plan scripts/playthrough-plan.json`）：
16 段全部 `pass / exit 0`；`seg15_m25_volcano_badge` 110.9 s / 2 战 / 3 白屏，
`seg16_m26_earth_badge` 46.0 s / 11 战 / 1 白屏（新段）；最慢 `seg07_m12_bill_ticket`
270.0 s。

## 3. 抓档与「骰子」：本片没有重抓（父代理决定）

* 本片**没有动任何走位/资源/驱动代码**（`scripts/` 一行未改），检查点集
  (`scripts/playthrough-checkpoints/`) 也没被写（`git status` 干净）。
* 检查点存的是地图/位置/队伍/旗标，**不含随机流**（`EncounterRng` 不进存档），
  所以"战斗规则改了"不会让某个档本身失效；**但战斗规则会挪腿上的骰子**：
  1. **SPITE 多抽一个 `rng.next(4)`**（只在 SPITE 成功那一步；位置照原作）；
  2. **INTIMIDATE 每次进场都降**（威吓轮换、对面先强化的场次会变）；
  3. **换人清 volatile** 会改变 ENCORE/TAUNT/NIGHTMARE 类场次的走向；
  4. **对手换人后状态保留**（中毒的敌怪再上场仍中毒）会改变 AI 场次的后续账。
* 实测：单腿 **PASS（48.8 s / 11 战 / 1 白屏**；M1059 同一段是 33.6 s / 11 战 / 0 白屏
  ——同一段不同相位）；并行 **26/26（605 战 / 16 白屏**；M1059 那趟是 628 战 / 16 白屏。
  **每一条腿都还能从原档跑到里程碑**（16 段全绿）。并行那两列 `battles`/`whiteouts`
  本来就**只报不断言**（分段跑的随机流不在存档里，见 `docs/TEST_REGRESSION.md` §0.5/§3.1），
  这一次的 −23 场既可能来自本片的规则改动（INTIMIDATE 反复进场、换人清 volatile、
  对手状态保留都会改 AI 场次的账），也可能只是这一趟自己的骰子；**本片没有为它做任何
  断言或对齐**，如实报出。
* 结论：**本片没重抓**（作业单明确"不要自己重抓"）。如果父代理要按 `RECAPTURE_WHEN`
  的规矩重抓（比如要求抓档那趟的账与引擎逐字节对齐），命令就是
  `python3 scripts/playthrough_frlg.py --checkpoints scripts/playthrough-checkpoints --output /tmp/...`
  （~40 分钟），本片的四条改动都在它的覆盖里。

### 3.1 父代理的重抓尝试：**在 m20 的西尔佛爬楼失败了**（如实记，档集暂不更新）

父代理按 M1050 的先例，在新引擎上重抓一次（`playthrough_frlg.py --checkpoints … --output
/tmp/m1060/capture`，日志 `/tmp/m1060/capture.log`）：**m20_silph_co 的梯级 6/6 全灭**在
`SilphCo_9F (2,17)`，退出码 1。

* 现场：这一趟到 Celadon 时 **money 只有 164、X_ATTACK 只有 9 个**（M1055 抓的那趟同一处是
  money 1436 / X_ATTACK 13），六次重试把 X 攻击烧光后 "the fight goes in bare"，
  再输；包里那个 **NUGGET（¥5000）一次都没卖**。
* 归因：**规则修正是对的，难关是真的** —— DISABLE/ENCORE 现在真按 `gLastMoves` 锁招、
  INTIMIDATE 每次进场都降、换人清 volatile、对手状态保留，这些都让 AI 更像原作、也让
  "X 攻击 ×3 + 主力一招" 这种简单打法在后半程打不过；前面几段多输的几场又把钱罚光，
  爬楼时既没药也没强化。
* 结论：**这不是引擎 bug，是驱动的问题**（玩家会卖金块补货、会换人、会用复活），
  留给下一片"驱动加固"（卖杂物补货 + 梯级里用 REVIVE + 必要时换人/练级），
  与 m27（HM04/力量）一起做。
* 因此本片**不动检查点集**：它仍是 M1059 引擎那一份（63 档），并行门在新引擎上照样
  **26/26**（§2），下一次重抓随驱动加固一起做。

### 3.2 父代理的收尾状态（本片交付时仍在追的门）

* M1060 的**引擎四修**（本文件 §1/§2）+ **M1061 的驱动加固**（`docs/regression-m1061/notes.md`：
  段跑补采买、boss 房物理招、倒下换位复活、`use_item_in_buy` 的"被拒道具"误判修复）都已落地。
* 线性抓档在加固后 **26/26 PASS**（2466.2 s、557 战 / 25 白屏），检查点集 **63 档**已按新引擎重写。
* **并行门**（`--plan scripts/playthrough-plan.json`）在切细（m23b_kit / m25a_out / m25b_quiz 三刀）
  与把 m23/m25 的梯级提到 8/12 之后到 **25/26**：唯一红的是
  `seg18_m25_volcano_badge`（`m25b_quiz → m25_volcano_badge` = BLAINE 那一仗）——
  段跑从"答题门已过"的档起跑时**包里没药、钱是 0**（白屏罚金掏空），与硬化代理给 m20
  修的"段跑跳过采买"同款；已派代理按同一手法补 m25 的段内补货，**本片交付时那一步仍在跑**。
* **§3.2 的收尾（已绿）**：M1062 的驱动代理按 m20 同款给 m25 补了"段内采买"（`cinnabar_restock`，
  卖球换药）＋ 把复活链路的 `follow_lead` 判据修正（战斗条 `max` 与冻结的 party 行在升级后
  错位，主力被当替补，第 1 次尝试 0 瓶药）→ `seg18` **PASS 11.6 s**、并行门 **26/26**、
  线性抓档 **26/26**（2345.8 s、558 战 / 23 白屏）；父代理的完整电池 **22 阶段 30 分 4 秒、exit 0**
  （`/tmp/m1062/battery/`）。详见 `docs/regression-m1062/notes.md`。
## 4. 下一批（审计里本片**没做**的，按审计编号）

* #3 **MEAN_LOOK / BLOCK / SPIDER_WEB / WRAP / ROOTED 不挡逃跑与换人**（`player_locked`
  只在 AI 评分里被读；`plan_run` / RUN 菜单 / 换人菜单都没有 trap gate）。
* #6 **SUBSTITUTE 不挡对手的降能力招**（`StatStage`/MEMENTO/TICKLE 三处；TICKLE 原作
  本来就不查替身，别误改）。
* #7 **CUTE_CHARM 缺性别判定**（单打；双打是对的）。
* #8 **HEAL_BELL / AROMATHERAPY 只治半支队**（`enemy_queue` 替补的状态不动、没有
  SOUNDPROOF 分支、不清 NIGHTMARE）。
* #9 **BIDE 只有玩家侧**（AI 选中 BIDE 就是空过一回合）。
* #10 **GRUDGE 台词两侧互换**（PP 扣对了、文案指错对象）。
* #11 **双打的三处数量偏差**：DBL ENCORE 固定 3 回合（原作 3–6，且缺
  STRUGGLE/ENCORE/MIRROR_MOVE/PP==0 门）、DBL DISABLE 固定 3（原作 2–5）、
  DBL SPITE 固定 -4 且只判 PP==0（原作 2–5、PP<=1 失败）。**本片故意没动**：
  双打这三处读的 `last_move` 方向是对的，只是数额；改它们会动双打的骰子，而
  Route 14 的双胞胎双打在 m22 的腿路上（内容回归也有一条）。
* 审计 §附 里"没查的"（AI 打分层、道具侧、天气/地形、SAFARI 等）原样保留。

## 5. 遗留 / 可疑（如实记）

1. **`player_status` 把「主要状态」与「混乱」合并成一个枚举**（`StatusCondition::Confusion`
   混在中毒/烧伤里）。本片的 `switch_in_clear` 只按"这个枚举照抄/清空"，因此
   **换下场的怪在队伍行上仍带着混乱**（原作：混乱是 `status2`，下场即消）。这是端口
   本来的数据模型限制，本片没有改它（改它要拆 `Mon.status`，超出这四条的范围）；
   BATON_PASS 的"混乱传给接班人"倒是按原作实现了。
2. **`enemy_spikes_chain` 里替补被 SPIKES 打死**的连锁仍按原实现（新怪上场走
   `switch_in_clear`，但"被钉子打死→再换一个"的 ROM 级联没有补）。
3. **`intimidate_drop` 的特性 guard 台词**用端口既有的
   "{name}'s {ability} prevents stat loss!" 句式，原作的
   `STRINGID_PREVENTEDFROMWORKING`（"{defender}'s {ability} prevented {attacker}'s … from
   working!"）是另一句 —— 端口的特性台词本来就普遍是改写句，没在这里引入新的逐字文本。
4. **BATON_PASS 的"末招"**：原作 `gLastMoves` 在两种换人下都清 `MOVE_NONE`，本片
   一致（`switch_in_clear` 无条件清）。
5. **双打的三处数额**见 §4 #11（本片只改双打的 INTIMIDATE）。

## 6. 与原作的对照点（本片量过的行号）

* DISABLE `:7617-7640`、ENCORE `:7642-7677`、SPITE `:7943-7982`、`gLastMoves` 记录
  `:4253`、开战清零 `battle_main.c:2230`、换入清零 `:2394`。
* `SwitchInClearSetData` `battle_main.c:2329-2441`（本片逐行过了一遍：`:2362-2376`
  的 status2/status3 白名单、`:2377-2384` 的跨侧清理、`:2382-2386` 的 DisableStruct
  置零、`:2387-2392` 的白名单回拷、`:2394` 的 `gLastMoves`）。
* INTIMIDATE `data/battle_scripts_1.s:3985-4011`（含 `:4007-4011` 的特性失败页）。
* FORESIGHT `battle_script_commands.c:8127-8130`（挂标记）、`:1045-1052`（命中）、
  `battle_main.c:422`（类型表的 `TYPE_FORESIGHT` 行）。
