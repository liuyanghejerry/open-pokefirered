# M1070 —— 初始配招的最后一处（`CreateEgg`）+ BIDE 的两条边角 + CUTE_CHARM 的 1/3

日期：2026-10-04。HEAD `e046708d`（M1069），本片改动留在工作树。作业单
`.kimi-code/m1070-workorder.md`。A 段的依据是 `docs/regression-m1011/notes.md`
（点名了没统一的路径与行号）与 M1013/M1014 那次提交（`6641c35d`）；B 段是
`docs/regression-m1069/notes.md` §9 的两条尾巴。

**状态：A 段核对完成（M1013 已统一 10 处，本片补上最后一处 `CreateEgg`）；
B 段四条（单打空能量台词、单打替身累计、双打空能量、CUTE_CHARM 1/3）全部落地
并带单测；四道常规门 + 单腿 + 并行门 + 电池全实测。**

---

## 0. A 段：先核对，再补最后一处

### 0.1 结论先行：作业单点名的路径在 M1013 就统一了

本片开工先核代码（`git blame` + `grep -rn "moves_at_level\|initial_moveset" crates/`
逐调用点过），结论与作业单的前提不同：**脚本 `givemon`、游戏内交换、漫游者、
debug 给怪与 5 条手写礼物/交换分支，都已经在 M1013（`6641c35d`，2026-09-29）换到
`Growth::initial_moveset_at_level`** —— M1013 的提交说明写的是"十处调用点"
（下表 8 行，其中"手写 5 条"合成一行）。规则是 M1011 §1 的原作语义：按表序逐条给、
已会跳过、四槽满了挤第一槽。今天的行号：

| 路径 | 端口位置（HEAD + 本片） | 原作入口 | 统一于 |
|---|---|---|---|
| 训练家 | `crates/firered-data/src/trainers.rs` `build_party` | `CreateNPCTrainerParty` → `CreateMon` | M1011 |
| 野生怪 | `game.rs:30946`（`start_wild_battle`） | `GenerateWildMon` → `CreateMonWithNature` | M1011 |
| 礼物怪（脚本 `givemon`，含研究所初始怪） | `game.rs:23018`（`run_givemon`） | `ScrCmd_givemon` → `ScriptGiveMon` → `CreateMon` | M1013 |
| 游戏内交换 | `game.rs:26208`（`create_in_game_trade_mon`） | `CreateInGameTradePokemonInternal`（`trade_scene.c:2464`） | M1013 |
| 漫游者 | `game.rs:31049`（`build_roamer_mon`） | `CreateRoamerMonInstance`（`roamer.c:206-211`） | M1013 |
| debug 给怪（不带 `moves` 时） | `game.rs:15490`（`debug_give_pokemon`） | 无 ROM 对应物（驱动 fixture 面） | M1013 |
| 游戏厅兑奖 | `game.rs:11362`（`PrizeMenu::answer_confirm`） | 柜台脚本的 `givemon VAR_TEMP_1, <level>` | M1013 |
| 手写礼物/交换 5 条 | `game.rs:79266`（LAPRAS L25）、`79362`（化石 L5）、`79709`（TOGEPI 蛋）、`80063`（HITMON L25）、`80197`（交换兜底） | 同上各脚本 | M1013 |

**真机差异的实测不是本片重做的**：M1013 的探针
`tools/mgba/initial_moveset_paths_probe.lua`（沿用 M1011 的解密 + checksum 回读，
每条 csum=ok）量过 EEVEE L25 = HELPING HAND / SAND ATTACK / GROWL / QUICK ATTACK、
MR. MIME L15/L20、NIDORAN_F L20、JYNX L20（去重）、ELECTRODE L21（去重+挤首），
并把这 6 行钉进 `growth.rs` 的数据单测；漫游者与蛋是"源码路径 + 数据等价"。
本片复核了这些用例仍在跑（app/data 两门全绿，见 §6）。

### 0.2 本片补的一处：`CreateEgg`（`crates/firered-data/src/daycare.rs:225`）

`grep` 完全部 `moves_at_level` 调用点后，**只剩蛋的基础四招还是旧尺**（尾四条）：
`CreateEgg`（`src/daycare.c:1087-1091`）也是 `CreateMon(..., EGG_HATCH_LEVEL = 5, ...)`
→ `CreateBoxMon` → `GiveBoxMonInitialMoveset`；`BuildEggMoveset`（`:888`）是在这份
初始配招**之上**追加父方蛋招/TM 招，端口 `build_egg_moveset` 对的是那一半。M1013
§5.1 把它记成"数据上等价，留着更省事"——本片按作业单的"所有 `CreateMon` 派生路径"
把它也统一：

```rust
let moves = growth.initial_moveset_at_level(&species, 5);   // 旧：moves_at_level(..).rev().take(4).rev()
let mut egg = Mon::new_with_ivs(dex, &species, 5, &moves, ivs);
```

**为什么安全（不是免检）**：`make_egg` 的 species 必经 `baby_species`
（`GetEggSpecies` 的端口版，`growth.rs:156`），而**全图鉴 412 个 species 里，
"宝宝形态"（`baby_species(s) == s`）共 228 个，L5 前缀 ≤4 行且无重复 —— 两条规则
在这 228 个上逐条同值**；出现差异的 37 个 species（AGGRON、BLASTOISE、IVYSAUR……）
**全是进化型，永远不可能是蛋**。新单测
`daycare::tests::egg_base_moves_follow_give_box_mon_initial_moveset` 把这两条都钉住
（228 个逐个断言同值；37 个差异项逐个断言"是进化型"）。所以这条改动对任何一只真蛋
**行为零变化**，只是让口径不再有例外。

## 1. B1（M1069 §9 尾一）BIDE 空能量的台词

### 原作

`CANCELLER_BIDE`（`src/battle_util.c:1497-1507`）：反打那一拍若 `gTakenDmg == 0`，
跳 `BattleScript_BideNoEnergyToAttack`（`data/battle_scripts_1.s:3275-3281`）：

```
printstring STRINGID_PKMNUNLEASHEDENERGY     @ "{atk} unleashed energy!"
waitmessage
goto BattleScript_ButItFailed                @ :2054-2059 → orbyte MOVE_RESULT_FAILED
                                             @   → resultmessage → STRINGID_BUTITFAILED
                                             @     = "But it failed!"
```

没有 `accuracycheck`、没有 `attackanimation`、**没有伤害**。作业单说"原作走
`STRINGID_BUTNOEFFECT` 一族"——精确一点：ROM 的空能量分支**仍先打 "unleashed
energy" 那句**（和反打成功那条共用 `STRINGID_PKMNUNLEASHEDENERGY`），缺的是随后的
`BUTITFAILED`。所以修法不是"把 returned 换成 failed"，而是**在端口那句后面补上
"但失败了"那一句**（并让这一拍不再落进伤害/动画通道）。

### 端口改前 / 改后（`crates/firered-app/src/battle.rs`，`MoveEffect::Bide`）

* 改前：`phase == 3` 一律 `released = stored * 2`（空则 0）并推一句
  "The bide attack returned!"，然后落回公共伤害通道 —— 空能量也会走
  `Step::Attack`（招式动画/命中那一套），且没有失败台词。
* 改后：`phase == 3` 且 `stored == 0` 时，推
  "The bide attack returned!"（端口那句 = ROM 的 unleashed-energy）+
  "But it failed!"，清相位与锁，然后 `return` —— 与 ROM 一样**不**走
  accuracycheck/attackanimation/伤害（`Step::Attack` 是动画门的开关，所以必须
  在这里离开；同文件 SNORE/替身失败两处用的就是这条早退）。

### 单测钉住什么（+1 条）

`bide_with_no_energy_fails`：WOBBUFFET 对一只只会 SPLASH 的 SNORLAX 连蓄两回合
（`bide_stored` 恒 0），反打回合逐条断言两句台词都在、对手 HP 不变、`phase` 归 0、
锁清空。正例/反例的分界由既有的 `the_foe_bides_and_strikes_back`（有能量 ⇒ 只有
"returned" 且反打掉血）承担。

## 2. B2（M1069 §9 尾二）替身吃掉的伤害不喂 BIDE

### 原作

`Cmd_datahpupdate`（`src/battle_script_commands.c:1744`）分两支：

* 目标有 `STATUS2_SUBSTITUTE` 且 `substituteHP != 0`：只扣 `substituteHP`
  （:1763-1785），**不碰 `gTakenDmg`**（哪怕这一下把替身打碎）；
* 否则：`gTakenDmg[gActiveBattler] += gBattleMoveDamage`（:1804）。

即"替身吃掉的伤害不计入 BIDE 累计"。

### 端口改前 / 改后

* 改前（单打）：两处累计（`attacker_is_player` 分支里的 `enemy_bide_stored +=`、
  对手分支里的 `bide_stored +=`）都无条件加**全额伤害**，替身吃掉的部分照加。
* 改后：两处在进替身分支**之前**捕获 `had_sub = sub > 0`（分支会把 `sub` 扣到 0，
  所以不能事后看），累计改成 `phase != 0 && !had_sub`。
* 双打：累计点在 `strike` 的替身早退（`double_battle.rs:5626-5640`）**之后**，
  替身吃掉的一击根本走不到那里 —— 复查确认本来就不累计，不改。

### 单测钉住什么（+1 条）

`bide_ignores_damage_eaten_by_a_substitute`：三段。
玩家侧（正例）：WOBBUFFET 蓄力中挂 `player_sub = 500`，对手一击打进替身后
`bide_stored` 保持原值（蓄力那一回合的旧值不动）；对照组（同一局面不挂替身）
`bide_stored` 变大。对手侧（正例）：PIDGEY 蓄力、`enemy_sub = 500`，玩家一击
被替身吃掉后 `enemy_bide_stored == 0`。

## 3. B3（顺带）双打的空能量路径

双打是另一套引擎，但走的是同一份 ROM 脚本（`BattleScript_BideNoEnergyToAttack`）。
改前 `dmg = (stored * 2).max(1)` —— 空能量也**白打 1 点**；改后 `stored == 0` 时打
"X unleashed its energy!" + "But it failed!"，0 伤害、相位清空（`double_battle.rs`
的 phase-3 分支）。单测 `bide_with_no_energy_fails_in_doubles`：四个人都只用
GROWL（只动能力等级、不接触、无伤害），BIDE 三回合蓄满后反打，断言两句台词都在、
两只敌怪 HP 都不变、相位归 0。

（作业单写的"端口两侧都还打 'The bide attack returned!'"指的是单打那两个方向；
双打这条是同类脚本的同一句话缺口，一并收了，独立单测。）

## 4. B4（M1069 §9 尾三）CUTE_CHARM 30% → 33%

### 原作

`src/battle_util.c:2073`：`(Random() % 3) == 0`，且抽样排在 OBLIVIOUS 与性别两个
否决**之前**（M1069 已经摆对顺序，只差模数）。

### 端口改前 / 改后

`battle.rs:13694`：`b.rng.next(10) < 3`（30%）→ `b.rng.next(3) == 0`（1/3）。

**RNG 相位**：`EncounterRng::next` 每次调用都推进一格 LCG（`encounters.rs:76`，值取
`(state >> 16) % bound`），`next(10)` 与 `next(3)` 都是**一次抽样** ⇒ 抽样次数不变、
后续流一字不动，只有"哪些抽样值算命中"变。双打的 CUTE_CHARM 本来就是 `next(3)`
（`double_battle.rs:5275`），不动。

### 单测钉住什么（+1 条，改的是"触发集合"口径）

`cute_charm_rolls_one_in_three`：同一块板（NIDORAN_M 攻 NIDORAN_F、对面
CUTE_CHARM、40 个种子）跑一遍，**逐个断言触发集合**：

* 新规则（`% 3`）的 canonical 集合 = 40 个种子里 `[3, 4, 7, 8, 11, 12, 16, 25, 29,
  30, 34, 38, 39]`（13 个）；
* 旧规则（`next(10) < 3`）实测集合 = `[4, 8, 12, 15, 16, 19, 23, 27, 30, 31, 34,
  38]`（12 个）—— 单独列出只在旧规则下触发的 15/19/23/27/31 与只在新规则下触发的
  3/7/11/25/29/39，各断言一遍，所以退回 30% 必红。
* 只数个数是不够的（两条规则的计数在这块板上恰好接近），所以钉的是**集合**；
  M1069 的性别/无性别/OBLIVIOUS 三支负例仍在 `cute_charm_needs_opposite_genders` 里。

## 5. 单测账

| 门 | M1069 基线 | 本片 | 增量 |
|---|---|---|---|
| `cargo test -p firered-app --lib` | 1583 / 0 failed / 11 ignored | **1587 / 0 failed / 11 ignored** | **+4**：`bide_with_no_energy_fails`、`bide_ignores_damage_eaten_by_a_substitute`、`bide_with_no_energy_fails_in_doubles`、`cute_charm_rolls_one_in_three` |
| `cargo test -p firered-data --lib` | 323 / 0 failed | **324 / 0 failed** | **+1**：`daycare::tests::egg_base_moves_follow_give_box_mon_initial_moveset`（A 段那一处）|

没有任何旧测被改写或删除（B 段两处旧行为没有专门的旧测；CUTE_CHARM 的旧测是
"至少触发一次"的口径，新规则仍然成立）。

## 6. 门控（全实测；报告 `/tmp/m1070/gates/`）

| 门 | 结果 | 证据 |
|---|---|---|
| `cargo test -p firered-app --lib` | **1587 passed / 0 failed / 11 ignored**（52.7 s） | `/tmp/m1070/gates/app-tests-after2.log`（基线 1583：`app-tests-baseline.log`）|
| `cargo test -p firered-data --lib` | **324 passed / 0 failed**（1.9 s） | 基线 323：`/tmp/m1070/gates/data-tests-baseline.log` |
| 内容回归 | **40/40 pass**、exit 0（92.4 s） | `/tmp/m1070/gates/content/report.json` |
| oracle（全 79 场景，严格） | **79/79 pass**、`strict_ok: true`、`calibration_ok: true`、`needs_review: []`（937.0 s）；唯一非零 `battle_transition_trainer` **2 px**（`worst_frame` 73，M1007 起的同一笔老账，没有变差） | `/tmp/m1070/gates/oracle/report.json` |
| 单腿 | `--from m25_volcano_badge --until m26_earth_badge` **PASS**：37.7 s、11 战、0 白屏、`reached=["m26"]` | `/tmp/m1070/gates/leg.log` |
| 并行门 | `--jobs 8 --budget 700 --plan scripts/playthrough-plan.json` **PASS 34/34 段 = 29/29 里程碑**：整趟 1153.4 s、最慢段 **729.9 s**、723 战 / 18 白屏、`failed: []` | `/tmp/m1070/gates/parallel/first-clear-report.json`、`segments.json` |
| 电池 | 见 §6.1 | `/tmp/m1070/battery-run.log` + `/tmp/m1070/battery/` |

内容/oracle/单腿/并行四门**串行**跑（一个 nohup 链，
`/tmp/m1070/gates/run_chain.sh`，PID **69548**，日志 `chain.log`）；电池单起
（PID **93060**），在并行走完之后才开跑（重活不并发）。数字与 M1069 对比：
oracle 79 场景/2 px 老账一致、单腿 37.7 s（M1069 37.8 s）、并行 723 战 / 18 白屏
（M1069 一样），最慢段 729.9 s vs 763.0 s —— 都是分段各自的骰子。

### 6.1 电池

`bash scripts/battery.sh --out /tmp/m1070/battery`：**22 阶段全过、总时长 46 分 58 秒、
exit 0**（`/tmp/m1070/battery-run.log`，证据 `/tmp/m1070/battery/`）——

| 阶段 | 结果 | 耗时 |
|---|---|---|
| app_tests | PASS | 55 s（**1587 passed / 0 failed / 11 ignored**，50.0 s 内核）|
| data_tests | PASS | 3 s（**324 passed**，2.0 s 内核）|
| web_check | PASS | 5 s |
| content | PASS | 77 s（40/40）|
| oracle | PASS | 933 s（79 场景严格）|
| playthrough | PASS | 1194 s（**34 段 / 29/29 里程碑、723 战 / 18 白屏、最慢段 733.4 s**）|
| boot / title / menu | PASS | 26 / 75 / 48 s |
| field_move / level_up / dex / evolution | PASS | 323 / 13 / 14 / 24 s |
| coverage / coverage_calibrate / story_text | PASS | 1 / 9 / 0 s |
| pokemon_data / trainers_data / field_moves_table | PASS | 0 / 0 / 0 s |
| move_anim / bgm_audit | PASS | 18 / 0 s |
| blocking | REPORT | 0 s |

无 FAIL。app/data 两份 `test result` 行在
`/tmp/m1070/battery/app_tests.log`、`data_tests.log`；playthrough 的
`first-clear-report.json` 与并行门那一趟逐项一致（34 段 / 29/29 / 723 / 18）。

## 7. 遗留

* **接触特性的另外三条也是 30%**：`battle.rs:13618-13620` 的 STATIC / FLAME_BODY /
  POISON_POINT 用 `next(10) < 3`，原作同样是 `Random() % 3`（`battle_util.c:2026`
  / `:2041` / `:2056`）；EFFECT_SPORE 单打是 `next(10) < 3`，原作是
  `Random() % 10 == 0` 再 `Random() & 3`（双打已对）。都在同一段里，本片按任务书
  只动 CUTE_CHARM，记在这里。
* **BIDE 累计的其它口径**：ROM 的 `gTakenDmg` 是 `datahpupdate` 级的 —— 反伤、
  异常/天气伤害等一切走 `datahpupdate` 的扣血都会累计；端口只在招式伤害通道累计。
  这是另一条账（本片只收"替身"那半）。
* **礼物/交换/游戏厅的 IV**：`ScriptGiveMon` 的 `USE_RANDOM_IVS` 端口还是 IV=0
  （M1013 §5.5 的老账），照旧。
* **蛋的另一半**（`BuildEggMoveset` / 孵化）本片没动。
