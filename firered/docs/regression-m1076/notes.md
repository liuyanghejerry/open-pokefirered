# M1076 —— 道具侧第二批：双打补齐 + 草药/树果族

日期：2026-10-05。仓库 HEAD `f11c468e`（M1075；本片改动留在工作树，**不提交**）。
作业单 `.kimi-code/m1076-workorder.md`，范围来自 `docs/regression-m1075/notes.md` **§5 遗留**：
第 1 条（双打未实现的六处道具）就是任务 A，第 2 条（未实现的道具效果）取第一批
（草药 + 树果族）为任务 B。行号：原作 `/Users/liuyanghe02/develop/pokefirered`（只读）、
端口当前工作树。

**状态：A 六处全部补齐（单打口径移植 + 双打目标/顺序差异按原作核过）、B 第一批全实现
（ENIGMA BERRY 除外，见 §5）；app 1615 → 1627、data 325 → 326；门控见 §4。**

---

## 1. 任务 A：双打补齐六处

单打侧在 M1075 已经做完，这里照移植；凡「双打的目标选择/回合顺序与单打不同」的地方
都回原作核了一遍（下面逐条给出）。

### 1.1 FOCUS_BAND（`double_battle.rs` 的 `strike`）

* 原作：`Cmd_adjustnormaldamage`（`src/battle_script_commands.c:1587-1612`；同形的
  `adjustnormaldamage2` `:1627-1657`、`Cmd_tryKO` `:7104-7126`）——`(Random() % 100) < param(10)`
  **每次造成伤害的命中都抽**，命中致死时把这一击夹到 `hp-1`（`MOVE_RESULT_FOE_HUNG_ON`），
  且全文件没有任何地方把这件道具清掉 ⇒ **不消耗**。
* 端口改前：双打完全没有这一支（打一下就死）。
* 端口改后：与单打同一拍（ENDURE 之后、faint 分支之前；替身分支在上游 `return`，所以
  娃娃吃掉的伤害不抽）——`rng.next(100) < 10`、`hp = 1`、道具保留。
* **顺带补齐了 OHKO 的那条边**：双打原来在结算尾部直接把 `d.mon.hp = 0`
  （`MoveEffect::Ohko` 分支），ENDURE / FOCUS_BAND 都拦不住。原作 `Cmd_tryKO`
  是把「目标的整条 HP」交给伤害通道的，所以端口改成：伤害 = 目标当前 HP、
  **不抽 85..100% 的 spread 骰**（那条脚本不跑 `Cmd_damagecalc`）、不受反射/会心/天气影响，
  再走同一套关闸。`sturdy_blocks_ohko_in_doubles` 仍绿。
* 单测：`double_battle::tests1076::focus_band_saves_in_doubles` —— 80 种子逐个：命中时
  无道具必倒（`hp == 0`）、有道具命中的每个种子都断言 `hp == 1` 且 `FOCUS_BAND` 还在；
  另 60 种子（LOCK_ON 让命中必中）验 OHKO 也能被夹住。

### 1.2 QUICK_CLAW（`double_battle.rs::resolve_turn`）

* 原作：`GetWhoStrikesFirst`（`src/battle_main.c:3447-3480`）读 `gRandomTurnNumber`
  ——`Random() < (0xFFFF * param(20)) / 100` 就把速度置 `UINT_MAX`，**同一回合所有持有者
  共用这一次抽样**。
* 端口：与单打同口径（`battle.rs:10061-10068` 每侧每回合一次 `rng.next(100) < 20`，
  只在持有道具时抽），双打按 battler 顺序对 4 个位置各抽一次，命中者在排序键里取
  `u32::MAX`。抽样发生在**排序之前**，所以先制度/速度的比较拿到的是原作的顺序。
* 单测：`quick_claw_moves_first_in_doubles` —— 10/5 速的玩家对 900/800 速的对手，
  60 种子：带爪子至少一次抢到先手、不带爪子**一次都抢不到**（负例）。

### 1.3 CHOICE_BAND 锁招（`DoubleBattler.choiced`）

* 原作三段：**写** `MOVEEND_CHOICE_MOVE`（`battle_script_commands.c:4133-4162`，
  `HITMARKER_OBEYS && holdEffect == CHOICE_BAND && gChosenMove != STRUGGLE &&
  *choicedMove == MOVE_NONE`；成功的 BATON_PASS 跳过；随后招表里找不到就把记录清掉）；
  **读** `CheckMoveLimitations`（`battle_util.c:397-399`）与菜单
  `TrySetCantSelectMoveBattleScript`（`:345-350`）；**清** `SwitchInClearSetData`
  （`battle_main.c:2426`）。
* 端口：`DoubleBattler` 加 `choiced: Option<String>`（新 battler 天然是 `None`，
  换人即清）。写点在 `execute_action_inner` 的 `!rebound` 闸门 + 扣 PP 之后（= 出得了手）；
  读点在 `resolve_turn` 里**排序之前**（原作的先制度读的就是菜单选中的那招，而
  choice 怪的菜单里只有锁定招），命中就把行动替换成锁定招、失效则把记录作废
  （`MOVEEND_CHOICE_MOVE` 的重扫口径）；STRUGGLE 与 BATON_PASS 不写（同 M1075 单打口径）。
* 单测：`choice_band_locks_the_doubles_move` —— 正例：第 1 回合 TACKLE 后
  `choiced == Some("TACKLE")`，第 2 回合点 GROWL 出的是 TACKLE 且 GROWL 一次都没出现；
  负例：无道具的同伴不写记录，且换人（`choose_switch`）后新上场者是 `None`。

### 1.4 LEPPA（双打 `ent_items`）

* 原作：`HOLD_EFFECT_RESTORE_PP`（`battle_util.c:2573-2607`）——`!moveTurn`，招表里
  **第一个 PP == 0 的招**回 param(10)，上限该招 maxPP。
* 端口：与单打一致（单打 `battle.rs` 写 `*pp = 10`，双打同写法；maxPP 的口径两引擎相同，
  见 §5 遗留 3）。
* 单测：`leppa_restores_a_doubles_pp` —— 正例：EMBER 打到 0 PP，回合末回 10、果子吃掉、
  `last_consumed` 记上；负例：全招有 PP 时果子留在手上。

### 1.5 睡眠树果连 NIGHTMARE 清（双打 `ent_items`）

* 原作：`HOLD_EFFECT_CURE_SLP`（`:2757-2762`）与 `HOLD_EFFECT_CURE_STATUS` 的睡眠支
  （`:2774-2779`）都 `status2 &= ~STATUS2_NIGHTMARE`；LUM 治别的状态时**不**清
  （那一行在 `if (status1 & SLEEP)` 里）。
* 端口：`ent_items` 的 cure 支里记 `was_asleep`，只有 CHESTO/LUM 且原状态是睡眠时清
  `b.nightmare`。
* 单测：`sleep_berries_clear_the_doubles_nightmare` —— CHESTO/LUM 治睡眠后
  `nightmare == false`；负例：LUM 治中毒时保持 `true`。

### 1.6 WEATHER_BALL（双打 `strike`）

* 原作：`Cmd_setweatherballtype`（`:9345-9367`）——任何天气 `dmgMultiplier = 2`
  （威力 50 → 100），且 `dynamicMoveType` = 雨 WATER / 沙 ROCK / 晴 FIRE / 雹 ICE /
  无天气 NORMAL。`CalculateBaseDamage` 里的 `type` 变量认 `dynamicMoveType`
  （`pokemon.c:2404-2407`），所以**天气倍率、属性道具、运动、FLASH_FIRE 读的都是新类型**。
* 端口：双打原来整支没有。现在在 `mv_use` 里改类型 + 威力，并把 `strike` 内所有
  读招式类型的地方（运动减半、LEVITATE、FLASH_FIRE、天气倍率、FORESIGHT 的普/斗支、
  CHARGE、末次命中类型、MOVE_END_OTHER 的钩子）从 `mv` 换成 `mv_use` —— 与 ROM 同序。
* 单测：`weather_ball_retypes_in_doubles` —— SNORLAX 打 GEODUDE：无天气 NORMAL
  「效果不理想」、雨天 WATER「效果拔群」、晴天 FIRE「效果不理想」，且雨天伤害
  > 2× 另外两支（×4 属性 × ×1.5 天气）。
* **遗留**：单打侧（M1075 §2.4）只把类型喂给了伤害计算，天气倍率仍读招式表上的原类型
  —— 见 §5 遗留 1。

---

## 2. 任务 B：未实现道具第一批（草药 + 树果族）

两引擎同时实现，单测两侧各一支。共享的表落在 `firered-data/src/battle.rs`
（`flavor_berry_flavor` / `pinch_stat_berry` / `flavor_relation` / `StatStages::restore_lowered`），
引擎侧只写触发与施加。

### 2.1 WHITE_HERB（`HOLD_EFFECT_RESTORE_STATS`，`:2609-2624`）

* 原作：所有 `statStages[i] < DEFAULT_STAT_STAGE`（`NUM_BATTLE_STATS = 8`，
  `include/constants/pokemon.h:178` —— 攻/防/速/特攻/特防 + 命中/回避，没有 HP 位）
  一律回到 0，然后 `removeitem` **消耗**。无 `!moveTurn` 门（两趟 ITEMS 都查），
  另有 `ITEMEFFECT_ON_SWITCH_IN` 那一支。
* 端口：`StatStages::restore_lowered()`（7 项，< 0 才动）；触发面 = 有任意负数才吃；
  两趟都查。ON_SWITCH_IN 那一支在本端口是**空操作**（换人时 battler 重建、能力级
  本来就归零），记在 §5 遗留 4。
* 单测：单打 `herbs_clean_up_in_singles`、双打 `herbs_clean_up_in_doubles`：正例
  （攻 -2、回避 -1 → 全 0、果子消耗、有台词）；负例（无负数 → 果子留着、无台词）。

### 2.2 MENTAL_HERB（`HOLD_EFFECT_CURE_ATTRACT`，`:2819-2827`）

* 原作（**Gen III 的列表只有一项**）：`status2 & STATUS2_INFATUATION` → 清掉，
  `BattleScript_BerryCureChosenStatusEnd2` + `removeitem`。作业单里写的
  「INFATUATION/TAUNT/ENCORE/DISABLE 等」是四代以后的口径，本 ROM 里 TAUNT/ENCORE/
  DISABLE 与它无关（`battle_util.c` 里 `CURE_ATTRACT` 只出现在 :2819/:2922 两处，
  都是 infatuation 支）。
* 端口：单打清 `player_love`/`enemy_love`（>0 才吃），双打清 `infatuated`。
* 单测：两引擎的 `herbs_clean_up_*` 各含正例（着迷 → 清、消耗）与负例（没着迷 →
  留着）；单打那支还断言 `player_taunted` **不动**，把「只清着迷」钉住。

### 2.3 五种混乱果（FIGY/WIKI/MAGO/AGUAV/IAPAPA，`TRY_EAT_CONFUSE_BERRY` `:2454-2469`）

* 原作：`hp <= maxHP / 2 && !moveTurn` 时回复 `maxHP / param(8)`（最小 1、封顶不缺的
  那部分），随后 `GetFlavorRelationByPersonality(personality, flavor) < 0`
  （`pokemon.c:5959-5963`，表在 `:1398-1426`）就走
  `BattleScript_BerryConfuseHealEnd2`（**回复 + 自己混乱**），否则
  `BattleScript_ItemHealHP_RemoveItem`（只回复）；两支都 `removeitem`。
  口味表：FIGY=spicy(0)、WIKI=dry(1)、MAGO=sweet(2)、AGUAV=bitter(3)、IAPAPA=sour(4)
  （`include/berry.h:16-23`）。
* 端口：`flavor_berry_flavor` + `flavor_relation`；混乱时长用引擎既有口径
  `2 + rng.next(4)`（= `SetMoveEffect` 的 MOVE_EFFECT_CONFUSION 支），已在混乱中时不再
  覆盖（`setmoveeffect` 会失败）。
* 单测：两引擎各一支 —— 正例（Bold 讨厌辣 → FIGY 回 1/8 + 混乱 + 吃掉；四种口味各找
  一个讨厌它的性格再各验一遍）；负例（Hardy 对辣无所谓 → 照回血但不混乱；血量在
  半线之上 → 什么都不发生）。

### 2.4 六种「属性上昇果」+ STARF（`:2655-2718`）

原作这一族一共**七**件，作业单的「六种属性上昇果」对应其中六件，明细如下：

| 道具 | holdEffect | param | 触发 | 效果 |
|---|---|---|---|---|
| LIECHI_BERRY | `HOLD_EFFECT_ATTACK_UP` | 4 | `hp <= maxHP/4 && !moveTurn && 攻 < +6` | 攻 +1 |
| GANLON_BERRY | `HOLD_EFFECT_DEFENSE_UP` | 4 | 同上（防） | 防 +1 |
| SALAC_BERRY | `HOLD_EFFECT_SPEED_UP` | 4 | 同上（速） | 速 +1 |
| PETAYA_BERRY | `HOLD_EFFECT_SP_ATTACK_UP` | 4 | 同上（特攻） | 特攻 +1 |
| APICOT_BERRY | `HOLD_EFFECT_SP_DEFENSE_UP` | 4 | 同上（特防） | 特防 +1 |
| **LANSAT_BERRY** | `HOLD_EFFECT_CRITICAL_UP` | 4 | 同上 + `!(status2 & FOCUS_ENERGY)` | **FOCUS_ENERGY**（不是能力级） |
| **STARF_BERRY** | `HOLD_EFFECT_RANDOM_STAT_UP` | 4 | 同上 + 攻..特防里至少一项 < +6 | 随机一项 **+2**（`do { i = Random() % 5 } while (级 == +6)`） |

* 端口：`pinch_stat_berry` 表 + 三条自带触发（STARF 的重抽循环在借出 battler 之前
  先抽完，保证 RNG 相位与「先抽后施加」一致）；LANSAT 设 `focus_energy`/`player_focus`。
* 单测：两引擎各一支 —— 五种正例（各升对应项 +1、消耗）+ 各自负例（血量在 1/4 之上
  不消耗）；STARF 正例（恰好一项 +2）+ 负例（五项全 +6 → 不吃）；LANSAT 正例 + 负例
  （已经 focus → 不吃）。data 侧 `held_item_tables_match_the_decomp` 把口味表/果实表/
  `restore_lowered` 一起钉住。

### 2.5 ENIGMA BERRY —— **不实现，列遗留**（见 §5 遗留 2）

---

## 3. 单测账

| 门 | M1075 基线 | 本片 | 增量 |
|---|---|---|---|
| `cargo test -p firered-app --lib` | 1615 / 0 failed / 11 ignored | **1627** / 0 failed / 11 ignored | **+12**：双打 9 支（`focus_band_saves_in_doubles`、`quick_claw_moves_first_in_doubles`、`choice_band_locks_the_doubles_move`、`leppa_restores_a_doubles_pp`、`sleep_berries_clear_the_doubles_nightmare`、`weather_ball_retypes_in_doubles`、`flavor_berries_heal_and_may_confuse_in_doubles`、`pinch_berries_raise_their_stat_in_doubles`、`herbs_clean_up_in_doubles`）+ 单打 3 支（`herbs_clean_up_in_singles`、`flavor_berries_heal_and_may_confuse_in_singles`、`pinch_berries_raise_their_stat_in_singles`） |
| `cargo test -p firered-data --lib` | 325 / 0 failed | **326** / 0 failed | **+1**：`battle::tests::held_item_tables_match_the_decomp` |

没有改写旧测；断言只加不减。

---

## 4. 门控（全实测；报告 `/tmp/m1076/gates/` 与 `/tmp/m1076/battery/`）

| 门 | 期望 | 实测 |
|---|---|---|
| app/data 单测 | ≥1615 / ≥325 | **1627 passed / 0 failed / 11 ignored**（54.9 s）、**data 326 / 0**（2.1 s）；见 §3 |
| 内容回归 | 41/41 | **41/41 pass**、exit 0（**71.7 s**）；`/tmp/m1076/gates/content/report.json` |
| oracle | 79 严格（唯一非零 `battle_transition_trainer` 2 px 老账） | **79/79 pass**、`strict_ok: true`、`calibration_ok: true`、`needs_review: []`（**901.1 s**）；79 张里**只有** `battle_transition_trainer` 非零 = **2 px**（worst_frame 73，bbox [129,100,207,148]，与 M1069-M1075 同一笔老账）；其余 78 张 0 px |
| 单腿 | `--from m29_game_clear --until m30_sevii_first_trip` PASS | **PASS**：2 战、0 白屏、**9.3 s**、`reached ["m30"]` |
| 并行门 | 35 段 / 30 里程碑 | **PASS 35/35 段 = 30/30 里程碑**：端到端 **1023.4 s**（35 段累计 7938.0 s）、最慢段 **776.2 s**（`seg28_m27e_seeker8`）、**846 战 / 23 白屏**、`failed: []`、`orphans_killed: []` |
| 电池 | 22 阶段全 PASS | 见 §4.1 |

**跑法与串行性**：release 二进制（`cargo build --release --features debug-server -p firered-app`）
在改完代码后一次建成（20 s），四条门由一条 nohup 链 `/tmp/m1076/gates/run_chain.sh`
（PID **51587**，日志 `/tmp/m1076/gates/chain.log`、汇总 `gate-summary.txt`）**串行**跑：
build(22:39:27→22:39:47) → content(→22:40:59, 72 s) → oracle(→22:56:00, 901 s) →
单腿(→22:56:10, 10 s) → 并行门(→**23:13:13 CHAIN DONE**，1023 s，全 exit 0)。
链跑完之后才起电池（PID **70439**，日志 `/tmp/m1076/battery-run.log`），全程没有两道重活并发。

### 4.1 电池

`bash scripts/battery.sh --out /tmp/m1076/battery`（nohup，PID **70439**，日志
`/tmp/m1076/battery-run.log`）：**22 阶段全 PASS、总时长 40 分 38 秒**
（末行 `PASS: 全部阶段通过（证据在 /tmp/m1076/battery/）`，`FAIL` 一次都没有）。

| 阶段 | 结果 | 耗时 |
|---|---|---|
| app_tests | PASS | 65 s（**1627 passed / 0 failed / 11 ignored**）|
| data_tests | PASS | 2 s（**326 passed**）|
| web_check | PASS | 5 s |
| content | PASS | 70 s（report.json **41/41**）|
| oracle | PASS | 896 s（79 场景严格）|
| playthrough | PASS | 893 s（**35 段 / 30/30 里程碑、846 战 / 23 白屏**、最慢段 658.7 s）|
| boot / title / menu | PASS | 25 / 70 / 46 s |
| field_move / level_up / dex / evolution | PASS | 290 / 13 / 13 / 23 s |
| coverage / coverage_calibrate / story_text | PASS | 2 / 8 / 0 s |
| pokemon_data / trainers_data / field_moves_table | PASS | 0 / 0 / 0 s |
| move_anim / bgm_audit | PASS | 17 / 0 s |
| blocking | REPORT | 0 s |

电池的 `playthrough` 与并行门那一趟**逐项相同**（35 段 / 30 里程碑 / 846 战 / 23 白屏，
端到端 892.7 s vs 1023.4 s 是机器负载差）。

---

## 5. 遗留（未做 / 已知差异，如实列）

1. **WEATHER_BALL 在单打的天气倍率口径**：单打 `battle.rs` 的天气乘算读的是招式表上的
   原类型（`:13791` 一带），所以雨天 WEATHER_BALL 的 ×1.5 没吃到（类型改对了、属性表
   也对，只有这一档漏）。双打本片按 ROM 的 `dynamicMoveType` 口径做对了（`mv_use`）。
   同一类问题也覆盖 HIDDEN_POWER 与属性强化道具/运动/FLASH_FIRE 的单打侧 —— 都属于
   「单打的 `type` 变量没有 dynamic 概念」，建议单开一片统一收（改动面在 43k 行的
   单打伤害路径里，本片不顺手动）。
2. **ENIGMA BERRY**：原作里它**不是**「受克制伤害回血」（那是四代），而是**存档里携带的
   自定义树果**：`gEnigmaBerries[battler]` 从 `gSaveBlock1Ptr->enigmaBerry` 抄
   （`src/battle_main.c:762-788` / `:790-830`），`IsEnigmaBerryValid()`
   （`src/berry.c:984-994`）校验 `stageDuration`/`maxYield`/校验和；**校验不过**
   （普通卡带、没有 e-Reader/事件写入）时 `holdEffect = HOLD_EFFECT_NONE`、param 0 ——
   也就是**完全没有效果**。端口没有 enigma 存档字段，照 Gen4 规则实现反而会**引入**偏差，
   所以列遗留；要做的前提是先把 e-Reader 那份存档结构搬进来（另开片）。
3. **LEPPA 的 maxPP 上限**：原作 `changedPP + param > maxPP → maxPP`
   （`battle_util.c:2590-2596`）。端口的 `Mon.moves` 只存当前 PP、不存 PP-UP 加成
   （两引擎的既有口径都是 `*pp = 10`），本片沿用，不改口径。
4. **WHITE_HERB 的 ON_SWITCH_IN 支**（`battle_util.c:2538-2560`）：本端口换人时 battler
   重建、能力级清零，这一支恒不触发，属于结构性等价，不另写。
5. **作业单里点名不做的**：LUCKY_EGG / AMULET_COIN / SEA_INCENSE（param 5 的属性道具）/
   METAL_POWDER / CASTFORM / FORECAST —— 升级/钱/形态子系统，另开片。
6. **AI 面**：`battle_ai_switch_items.c` / `ShouldUseItem` 对这些新道具的选人逻辑没查
   （本片只做战斗内的持有物触发面）。树果袋/果树面同样不在本片。
7. **BERRY_JUICE**（`HOLD_EFFECT_RESTORE_HP` param 20，与 ORAN/SITRUS 同一个
   `battle_util.c:2562-2572` 分支）两引擎都还没接 —— 它是作业单清单外的一件，
   本片不动、顺手记下（接的时候就是 heal 表里加一行）。
8. **台词与动画层**照旧不入：新加的道具台词是端口自造（结构与 ROM 的
   `B_MSG_STAT_ROSE_ITEM` / `STRINGID_PKMNSITEMRESTOREDSTATUS` /
   `STRINGID_PKMNUSEDXTOGETPUMPED` / `STRINGID_FORXCOMMAYZ` 同义不同字），
   `B_ANIM_HELD_ITEM_EFFECT` 一类的动画没接。
