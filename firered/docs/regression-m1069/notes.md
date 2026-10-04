# M1069 —— 战斗规则第二批（审计 §3、§6-§11）

日期：2026-10-04。仓库 HEAD `9d4efabb`（M1068，本片改动留在工作树）。作业单
`.kimi-code/m1069-workorder.md`，依据 `.kimi-code/m1060-audit.md` 的 §3/§6-§11
（每条都给了原作与端口的 `路径:行号`）。审计 §1/§2/§4/§5（DISABLE/ENCORE/SPITE
单打、换人清 volatile、INTIMIDATE、FORESIGHT）是 M1060 做的，本片不重做。

**状态：七条（A-G）全部落地并带单测；四道常规门 + 单腿 + 并行门 + 电池全实测。**

---

## 1. A（审计 §3）缠住 = 不能跑、不能换；ARENA_TRAP 的落地豁免

### 原作

* `IsRunningFromBattleImpossible`（`src/battle_main.c:3002-3050`）在**抽样之前**
  先问三件事，且返回两种不同的失败：
  1. 对面特性：SHADOW_TAG（`:3018`）、ARENA_TRAP（`:3026-3028`，只对被拉方
     **非飞行属性且非 LEVITATE** 生效）、MAGNET_PULL（`:3037-3040`，只对钢）；
  2. 自己身上 `STATUS2_ESCAPE_PREVENTION | STATUS2_WRAPPED | STATUS3_ROOTED`
     （`:3045-3049`）；
  3. 第一场教学战（`:3051-3055`）。
  MULTISTRING_CHOOSER 2 = `STRINGID_PREVENTSESCAPE`
  （"{X} prevents escape with {ability}!"，`battle_message.c:79`）、0 =
  `STRINGID_CANTESCAPE`（"Can't escape!"，`:333`）。
* 换人：`src/battle_main.c:3200-3207`（`HandleTurnActionSelectionState` 的
  `B_ACTION_SWITCH` 分支）把同一组判据走一遍——自己 `WRAPPED | ESCAPE_PREVENTION |
  ROOTED` 走 `PARTY_ACTION_CANT_SWITCH`（`party_menu.c:5960-5966` 打
  `gText_PkmnCantSwitchOut` = "{STR_VAR_1} can't be switched out!"），对面三个特性
  走 `PARTY_ACTION_ABILITY_PREVENTS`（`SetMonPreventsSwitchingString`，
  `pokemon.c:6014-6030`，打 `gText_PkmnsXPreventsSwitching` =
  "{B_BUFF1}'s {B_LAST_ABILITY} prevents switching!"）。
* MEAN_LOOK 系由 `MOVE_EFFECT_PREVENT_ESCAPE` 给**目标**挂标记
  （`battle_script_commands.c:604`/`:2674`）；WRAP 系是 `STATUS2_WRAPPED`；
  INGRAIN 是 `STATUS3_ROOTED`。

### 端口改前 / 改后

* 改前：`try_run`（`firered-data/src/battle.rs`）把 ARENA_TRAP/SHADOW_TAG 一律当
  挡路，**ARENA_TRAP 没有落地豁免**（注释自认简化）；`plan_run` 只在这一条路上，
  完全没读 `player_locked`/`player_trapped`/`player_ingrain`；换人菜单
  （`battle.rs` 的 `BattlePhase::SwitchMenu` A 键分支）也没有 trap gate。
* 改后：
  * `firered-data/src/battle.rs`：新增 `RunState { is_steel, is_grounded,
    forbidden }` 与 `RunCheck { Success, Prevented, Forbidden }`，`run_check()`
    照 `IsRunningFromBattleImpossible` 的顺序判（RUN_AWAY 先短路），`try_run`
    改成先 `run_check`、再走速度公式——**失败时不再消耗 runTries**（原作
    `TryRunFromBattle` 只在真正抽速度那一支里 `++runTries`）。
  * `battle.rs`：`run_state()` 组装三个事实（钢/落地/缠身）；
    `plan_run()` 按 `RunCheck` 分歧——`Prevented` 打
    "{foe} prevents escape with {ability}!"，`Forbidden` 打原来的
    "can't escape!"；新增 `switch_refusal()`（换人菜单的三种拒绝：自己的三种缠身
    打 `{name} can't be switched out!`，对面特性打 `{foe}'s {ability} prevents
    switching!`），挂进 `SwitchMenu` 的 A 键分支（排在"没力气""已经在场上"之后，
    与 `TrySwitchInPokemon` 的判据顺序一致）。
  * 顺带把 `steel_type_id`/`flying_type_id` 从 `update()` 的缓存挪进
    `new_with_ivs` 的构造（`update` 仍会刷新）——测试里不跑 `update` 也能拿到
    真 type id，否则这条规则在单测里永远判成"没落地"。

### 单测钉住什么（`battle.rs`，+2 条）

* `trapping_moves_refuse_the_run_and_the_recall`：对手 MEAN_LOOK 命中后
  `player_locked`，`plan_run` 不返回 `End(Ran)`、给 `Immobile`；`switch_refusal`
  是 "SNORLAX can't be switched\nout!"；WRAPPED（`player_trapped=3`）与 ROOTED
  （`player_ingrain`）各自同样拒绝；**负例**：三样都没有时 RUN 成功、菜单不拒。
* `arena_trap_spares_flyers_and_levitators`：对面 ARENA_TRAP 时，飞行系
  （PIDGEY）与 LEVITATE 都放行（正例）；落地怪被两处拒绝，且**两处文案都指名**
  ("Wild DIGLETT prevents escape with ARENA_TRAP!"、"...'s ARENA_TRAP prevents
  switching!")（负例）。
* `firered-data`：`run_blockers_stop_flight` 改写（ARENA_TRAP 只挡 grounded；
  飞行放行）；新增 `trapped_runners_cannot_flee`（forbidden 三支：Success → 对照、
  Forbidden、对面特性优先于自身状态、RUN_AWAY 仍最优先）。

## 2. B（审计 §6）SUBSTITUTE 挡对手的降能力招 + MEMENTO

### 原作

* 所有 StatDown 脚本共用 `jumpifstatus2 BS_TARGET, STATUS2_SUBSTITUTE,
  BattleScript_ButItFailedAtkStringPpReduce`（`data/battle_scripts_1.s:538`），
  **判替身在 accuracycheck 之前**；失败分支自己带 `attackstring` + `ppreduce`
  （`:539-541`），所以 PP 照扣、但没有 `attackanimation`。
* MEMENTO（`:2199-2232`）：`trymemento` → `setatkhptozero`（**自爆照算**）→
  `jumpifstatus2 BS_TARGET, STATUS2_SUBSTITUTE,
  BattleScript_EffectMementoPrintNoEffect`（打 `STRINGID_BUTNOEFFECT` =
  "But it had no effect!"）→ 跳过两级降能力。
* TICKLE（MultiDrop）**没有**这个 guard（`:2644-2649`），审计明说别误改——保持原样。

### 端口改前 / 改后

* 改前：`StatStage` 分支先抽命中、直接降能力，没有替身检查；MEMENTO 也没有。
* 改后：`StatStage` 且 `delta < 0` 时，若目标有替身 →
  `used_line` + "But it failed!" 后 `return`（不抽命中、不降、不播招式动画；
  PP 在更早的公共段已扣）；MEMENTO 增加 `target_sub` 分支：替身在则
  `used_line` + "But it had no effect!"，**自爆（Faint + 后备上场）照旧**。

### 单测钉住什么（`battle.rs`，+2 条）

* `a_substitute_eats_the_foes_stat_drop`：替身在时 GROWL 不降攻击、
  替身不掉血、台词 "But it failed!"、**PP 照扣**；负例：没替身时同样 GROWL 降一级。
* `memento_behind_a_doll_still_faints`：替身在时降能力为 0、台词
  "But it had no effect!"、**使用者仍倒下**且后备上场；负例：没替身时攻/特攻各 -2。

## 3. C（审计 §7）CUTE_CHARM 的性别判定（单打）

### 原作

`src/battle_util.c:2065-2082`（ABILITYEFFECT_CONTACT 的 CUTE_CHARM 支）：一次
`Random() % 3 == 0`，然后 `attacker != OBLIVIOUS`、**双方性别不同**
（`:2074`）、攻击方未被迷住、**双方都不是无性别**（`:2076-2077`）。
注意抽样的顺序：`Random()%3` 在性别/特性两个否决**之前**。

### 端口改前 / 改后

* 改前：`battle.rs` 的接触特性段对 CUTE_CHARM 抽了**两次** 30%
  （`inflict` 的 match 里一次、下面专门一段又一次，实测 ~51%），且完全没有性别
  比较。
* 改后：把 CUTE_CHARM 从 `inflict` 的 match 里摘掉，专门那一段成为唯一一次抽样，
  判据按原作排序（先抽样，再 OBLIVIOUS，再"双方 `female` 都有值且不同"）。
  双打本来就是对的（`double_battle.rs:5233-5237`），不动。

### 单测钉住什么（`battle.rs`，+1 条）

* `cute_charm_needs_opposite_genders`：NIDORAN_M 打 NIDORAN_F（对面 CUTE_CHARM）
  在 40 个种子里至少迷住一次（正例）；同性别 40 种子 0 次、无性别（MAGNEMITE）
  40 种子 0 次、OBLIVIOUS 40 种子 0 次（负例三支）。

## 4. D（审计 §8）HEAL_BELL / AROMATHERAPY 治整队 + SOUNDPROOF

### 原作

`Cmd_healpartystatus`（`src/battle_script_commands.c:7995-8100`）：

* HEAL_BELL：使用者（按**场上特性**判）若非 SOUNDPROOF → 清 status1 与
  `STATUS2_NIGHTMARE`，否则置 `B_MSG_BELL_SOUNDPROOF_ATTACKER`（双打伙伴同）；
  再遍历**整队**，逐个按（场上特性或 `GetAbilityBySpecies`）挑掉 SOUNDPROOF 的，
  剩下的整批清 status1。
* AROMATHERAPY：`toHeal = 全队`，不看特性。
* 文案顺序（`data/battle_scripts_1.s:1357-1372`）：先 `printfromtable
  gPartyStatusHealStringIds`（BELL = "A bell chimed!"、
  AROMA = "A soothing aroma wafted through the area!"），HEAL_BELL 额外再打
  `STRINGID_PKMNSXBLOCKSY`（"{X}'s {ability} blocks {move}!"）。

### 端口改前 / 改后

* 改前：单打只治出战的那一只——我方清 `party` 全队但对手只清 `enemy_status`，
  `enemy_queue`（替补）不动；没有 SOUNDPROOF 分支；不清 NIGHTMARE；两种招共用
  "A bell rang, curing statuses!" 一句（端口自造）。
* 改后：单打按 side 治**整队**（我方 `party`，对手 `enemy` + `enemy_queue`），
  HEAL_BELL 逐个跳过 SOUNDPROOF（使用中用**场上特性**，替补用记录特性）并补
  SOUNDPROOF 台词，AROMATHERAPY 全治；出战方的 NIGHTMARE 一并清（被 SOUNDPROOF
  挡住时不清，与原作同位）；文案换成原作两句。双打同样把 SOUNDPROOF 跳过补上
  （`heal_party_status(side, aroma)`，顺手清 `nightmare`），兼容原签名调用点。

### 单测钉住什么（`battle.rs`，+2 条）

* `heal_bell_cures_the_whole_side`：HEAL_BELL 清出战 + **替补**（`party[1]`）+
  NIGHTMARE（正例）；SOUNDPROOF 使用者自己的状态与 NIGHTMARE 保留、替补照治、
  台词含 "SOUNDPROOF blocks HEAL BELL!"（负例）；AROMATHERAPY 无视
  SOUNDPROOF（对照）。
* `the_foes_heal_bell_cures_its_bench`：对手用 HEAL_BELL（只有这一招）后
  `enemy_queue[0]` 的烧伤没了——正是审计那条"换上一只本来中毒的替补还带着状态"。

## 5. E（审计 §9）BIDE 的对手侧

### 原作

`Cmd_setbide`（`src/battle_script_commands.c:6839-6846`）对**任何** battler 都写
`STATUS2_MULTIPLETURNS | STATUS2_BIDE_TURN(2)` + `gLockedMoves` + `gTakenDmg = 0`；
`CANCELLER_BIDE`（`src/battle_util.c:1483-1508`）每次出手减一档，减到 0 时以
`gTakenDmg * 2` 反打（没累计到则走 `BattleScript_BideNoEnergyToAttack`）；
累计在 `Cmd_datahpupdate` 的 `gTakenDmg[target] += ...`
（`src/battle_script_commands.c:1804`）。

### 端口改前 / 改后

* 改前：`MoveEffect::Bide` 只实现玩家侧——`if attacker_is_player { ... } else { 推
  一个空 Attack step }`，对手用 BIDE 只是空过一回合；累计也只在"我方挨打"分支。
* 改后：状态按侧存（新增 `enemy_bide_phase/enemy_bide_stored/enemy_bide_lock`，
  换人时清），`plan_turn` 里象 `enemy_forced_move` 一样用 `enemy_bide_lock` 强制
  对手继续蓄；反击改走**公共伤害通道**（返回 `(dmg, 10, false, false)`），于是
  替身/濒死/经验/换人全部复用既有结算——玩家侧也一起收敛到这条通道（原来是自己
  手写扣血 + Faint/End）；累计窗口改成 `phase != 0`（真正"身上有 BIDE"就累计），
  对手侧对称。

### 单测钉住什么（`battle.rs`，+1 条）

* `the_foe_bides_and_strikes_back`：对手（只有 BIDE）第 1 回合起手
  （`enemy_bide_phase == 2`、还没累计——`setbide` 会清零）、第 2 回合锁着继续蓄且
  把伤害记进 `enemy_bide_stored`、第 3 回合反打使玩家掉血且相位归零（正例+时序）。
  负例位由"第 2 回合前玩家不掉血"承担（还在蓄）。

## 6. F（审计 §10）GRUDGE 的台词方向

### 原作

`sText_PkmnLostPPGrudge` = "{B_ATK_NAME}'s {B_BUFF1} lost all its PP due to the
GRUDGE!"（`src/battle_message.c:242`）——被零掉 PP 的是**刚出招的那一方**，
名字也在那一方。端口原来两处都打 "The foe's move was forgotten!" /
"The player's move was forgotten!"（对象指错）。

### 端口改前 / 改后

* 改前：`battle.rs` 濒死结算两处（对手倒下扣我方 PP、我方倒下扣对手 PP）各打一句
  指向错的文案；PP 归零的对象本身是对的。
* 改后：两处都改成 "{刚出招者}'s {招名} lost all its PP due to the GRUDGE!"，
  名字走 `player.display_name()` / `foe_name()`，招名走 `move_label(mv_name)`。

### 单测钉住什么（`battle.rs`，改写 1 条现有）

* `grudge_and_destiny_bond`：正向断言改成
  "SNORLAX's TACKLE lost all its PP due to the GRUDGE!"，**并新增反向**：
  玩家带着 GRUDGE 被打死时断言 "Wild PIDGEY's TACKLE lost all its PP due to the
  GRUDGE!"、对面那招 PP 归零。

## 7. G（审计 §11）双打三处时长/门

### 原作

* ENCORE `Cmd_trysetencore`（`battle_script_commands.c:7642-7677`）：
  `encoreTimer = (Random() & 3) + 3`（**3-6**）；last move 是
  STRUGGLE/ENCORE/MIRROR_MOVE 失败、找了招表没找到失败、`pp[i] == 0` 失败、
  已经被 encore 失败。
* DISABLE `Cmd_disablelastusedattack`（`:7617-7640`）：
  `disableTimer = (Random() & 3) + 2`（**2-5**）；`disabledMove != NONE` 失败、
  找不到失败、`pp == 0` 失败。
* SPITE `Cmd_tryspiteppreduce`（`:7943-7980`）：`(Random() & 3) + 2`（**2-5**，
  扣到不超过剩余），`pp > 1` 才成立，否则整招失败。
* RNG 相位：三次抽样都发生在效果命令内部（`ppreduce` 之后、`attackanimation`
  之前），端口把抽样放在同一条效果分支里。

### 端口改前 / 改后（`double_battle.rs`）

* 改前：ENCORE 固定 3、只判 `last_move` 存在；DISABLE 固定 3、只判 `last_move`
  存在；SPITE 固定 -4、只判 `pp == 0`。
* 改后：三处都按原作——ENCORE `3 + rng.next(4)`、加
  STRUGGLE/ENCORE/MIRROR_MOVE、招表命中、PP>0、未在 encore 中的门；DISABLE
  `2 + rng.next(4)`、加未在 disable 中、招表命中、PP>0 的门；SPITE
  `(2 + rng.next(4)).min(pp)`、`pp > 1` 门。抽样只在成功分支里抽（与
  `if (...) { Random() }` 同形）。

### 单测钉住什么（`double_battle.rs`，+3 条，另改写 1 条现有）

* `double_encore_lasts_three_to_six_turns`：40 个种子跑满，收集
  "回合结束时残值 + 1" = 恰好 {3,4,5,6}（ENDTURN 当回合扣 1）。
* `double_encore_refuses_its_gates`：STRUGGLE / PP=0 / 招表里没有 / 已在 encore
  四支负例各失败；对照（普通 last move）成功。
* `double_disable_lasts_two_to_five_turns`：40 种子收 {2,3,4,5}；PP=0 与已 disable
  两支负例。
* `double_spite_takes_two_to_five_pp`：40 种子收 {2,3,4,5}（目标睡着，避免它自己
  出手花掉 PP）；PP=1 负例整招失败。
* 改写现有 `tests526c::role_play_spite_and_teleport` 的 SPITE 断言：
  "四 PP" → 2-5（+目标自己一次出手）。

---

## 8. 门控（全实测；报告 `/tmp/m1069/gates/`）

| 门 | 结果 |
|---|---|
| app 单测 | **1583 passed / 0 failed / 11 ignored**（基线 1571，+12；49.4 s）|
| data 单测 | **323 passed / 0 failed**（基线 322，+1；2.0 s）|
| 内容回归 | **40/40**（100.8 s，exit 0，`/tmp/m1069/gates/content/report.json`）|
| oracle | **79 场景 / 严格 / 逐张 0 px**：`strict_ok=true`、`calibration_ok=true`、`needs_review=[]`（959.9 s）；唯一非零是 `battle_transition_trainer` 的 **2 px 老账**（worst_frame 73，bbox 与排除带与 M1068 一致），其余 78 张 0 px |
| 单腿 | `--from m25_volcano_badge --until m26_earth_badge` **PASS**：37.8 s、11 战、0 白屏、`reached=["m26"]`（`/tmp/m1069/gates/leg.log`）|
| 并行门 | `--jobs 8 --budget 700 --plan scripts/playthrough-plan.json` **PASS 34/34 段 = 29/29 里程碑**：整趟 1227.3 s、最慢段 **763.0 s**（`seg28_m27e_seeker8`）、723 战 / 18 白屏、`failed: []`（`/tmp/m1069/gates/parallel/first-clear-report.json`）|
| 电池 | 见 §8.1（22 阶段，`/tmp/m1069/battery-run.log` + `/tmp/m1069/battery/`）|

### 8.1 电池

`bash scripts/battery.sh --out /tmp/m1069/battery`：**22 阶段全过、总时长 44 分 24 秒、
exit 0**（`/tmp/m1069/battery-run.log`、证据 `/tmp/m1069/battery/`）——

| 阶段 | 结果 | 耗时 |
|---|---|---|
| app_tests | PASS | 55 s（**1583 passed / 0 failed / 11 ignored**）|
| data_tests | PASS | 2 s（**323 passed**）|
| web_check | PASS | 7 s |
| content | PASS | 79 s（40/40）|
| oracle | PASS | 912 s（79 场景严格）|
| playthrough | PASS | 1050 s（**34 段 / 29/29 里程碑、723 战 / 18 白屏、最慢段 656.5 s**）|
| boot / title / menu | PASS | 27 / 76 / 49 s |
| field_move / level_up / dex / evolution | PASS | 327 / 13 / 14 / 24 s |
| coverage / coverage_calibrate / story_text | PASS | 2 / 8 / 1 s |
| pokemon_data / trainers_data / field_moves_table | PASS | 0 / 0 / 0 s |
| move_anim / bgm_audit | PASS | 18 / 0 s |
| blocking | REPORT | 0 s |

无 FAIL。

### 8.2 RNG 相位与单腿

本片动到抽样顺序的地方有三处，都按原作的位置摆：

* 双打 ENCORE/DISABLE/SPITE 的时长：各在**成功分支**里抽一次
  `next(4)`（`if (...) { Random(); }` 同形）；
* 单打 StatStage 的替身 guard：按 `data/battle_scripts_1.s:538` 挪到
  `accuracycheck` **之前**，所以目标有替身时不再抽那一发命中；
* 单打 CUTE_CHARM：原来对同一个特性抽两次 30%（~51%），现在只抽一次，且抽样排在
  性别/OBLIVIOUS 两个否决之前（`battle_util.c:2073-2077` 的 && 链顺序）。

为证明没跑坏战斗线，跑了单腿（上表）与并行门（34 段各自跑真实战斗），全绿。

### 8.3 长任务的 PID / 日志

| 任务 | 方式 | PID | 日志 |
|---|---|---|---|
| 内容回归 | `nohup` | 由 shell 起（短命） | `/tmp/m1069/gates/content.log` |
| oracle | `nohup` | 7000（子进程） | `/tmp/m1069/gates/oracle.log` |
| 单腿 + 并行门（串联） | `nohup /tmp/m1069/gates/run_gates.sh` | **7381** | `/tmp/m1069/gates/chain.log`、`leg.log`、`parallel.log` |
| 电池 | `nohup bash -c 'bash scripts/battery.sh …'` | **33489** | `/tmp/m1069/battery-run.log` |

四个任务**串行**跑（没有并发）；`/tmp` 会被整体清空，所以本文件的数字与
`docs/PROGRESS.md`/`docs/TEST_REGRESSION.md` 是唯一的长期载体。

## 9. 遗留 / 下一批

审计 §11 之外仍未做的，按类列在这里（下一批的候选，不假装已覆盖）：

* **AI 分支**：`battle_ai_script_commands.c` 的脚本语义与端口手写 AI 不是一一
  对应，整层没审（审计"诚实边界"第 2 条）。
* **道具侧**：BERRY / CHOICE_BAND / 焦点镜 / 先制之爪等的战斗效果未逐条对。
* **天气/地形**：`Cmd_setterrain`/`settypebasedhalvers` 的余项、CASTFORM 系。
* **伤害 modifier**：`gBattleMoveDamage` 族的各种调整、`MOVE_RESULT` 细节。
* **双打其余机制**：HELPING_HAND / FOLLOW_ME / LIGHTNING_ROD 的目标重定向只看了
  结构；全场招的目标选择、双打天气未逐条对。
* **BIDE 的边角**：反打时 `gTakenDmg == 0` 的 `BattleScript_BideNoEnergyToAttack`
  （"But it failed!" 一族）端口两侧都还打 "The bide attack returned!"；替身吃掉的
  伤害是否计入 BIDE 累计（原作 `Cmd_datahpupdate` 的替身分支不累计），端口两侧
  都还算进去。
* **CUTE_CHARM 相位**：原作 `Random() % 3 == 0`（约 33%），端口两侧都用
  `next(10) < 3`（30%）；这不是本片的范围，保留。
* **`runTries` 复位**：原作 `gBattleStruct->runTries` 什么时候清零没有逐条对
  （端口是每场战斗清零）。
