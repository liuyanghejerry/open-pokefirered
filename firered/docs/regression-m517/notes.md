# M517：特性系统第一刀（先测量，再按频率 × 影响面落 10 组）

特性是**单打与双打共同的**短板记录点：`FIDELITY_AUDIT.md` 双打行写"特性只有 3 个"，
§2 互证表写"单打 42 个有效无误；但 KEEN_EYE/STURDY 只是名字（无效果点），双打仅 2 个"。
本轮先把口径量清楚，再挑影响最大的做。行号为本轮提交时的值。

---

## 1. 测量：到底有几个特性、缺哪些

### 1.1 口径

- 花名册 = `firered/assets/pokedex.json` 的 **386 个物种**（`species[1..]`；`NONE` 占位
  不计），逐个读它的 `abilities` 两槽 → 去重后 **76 个不同特性**。
- 使用频率 = `firered/assets/trainers.json` 742 个训练家的**显式队伍槽位**（`party` 展开；
  一只怪按它的特性两槽各记一次），另列"槽位 1"（ROM 实际派生的那个特性，`CreateMon`
  用 `personality % 2` 取槽，本仓库的 `apply_personality` 同源）。
- "已实现"的判据不是"名字出现在源码里"，而是**有生效点**：该花名驱动了某个分支
  （扣血 / 免疫 / 挡招 / 改判定）。只在 AI 评分里出现（例：`OBLIVIOUS` 只让 AI 不去点
  ATTRACT）不算。

### 1.2 频率表（按训练家槽位降序，前 40 行）

| 特性 | 物种 | 队伍槽 | 槽位1 | 本刀前状态 |
|---|---:|---:|---:|---|
| INTIMIDATE | 15 | 192 | 192 | 已实现（入场降攻） |
| GUTS | 13 | 166 | 80 | 已实现（受伤时物攻 ×1.5） |
| **KEEN_EYE** | 16 | **164** | 160 | 名字（只有 AI 判据）→ **本刀** |
| SHED_SKIN | 10 | 154 | 16 | 已实现（回合末 1/3 治异常） |
| **RUN_AWAY** | 13 | **112** | 111 | 缺失 → **本刀** |
| LEVITATE | 19 | 112 | 112 | 已实现（地面招免疫） |
| **ROCK_HEAD** | 17 | **104** | 80 | 缺失 → **本刀** |
| **CHLOROPHYLL** | 19 | **97** | 97 | 缺失 → **本刀** |
| **STURDY** | 17 | **95** | 5 | 名字（只有 AI 判据）→ **本刀** |
| INNER_FOCUS | 12 | 85 | 47 | 已实现（不怕畏缩） |
| **SWIFT_SWIM** | 20 | **78** | 76 | 缺失 → **本刀** |
| STATIC | 12 | 72 | 36 | 已实现（接触 30% 麻痹） |
| POISON_POINT | 9 | 71 | 71 | 已实现 |
| FLASH_FIRE | 9 | 71 | 21 | 已实现（火招免疫；点火增幅未做） |
| WATER_VEIL | 4 | 43 | 0 | 已实现（不灼伤） |
| SOUNDPROOF | 6 | 42 | 42 | 已实现（挡声音招） |
| LIGHTNING_ROD | 6 | 41 | 23 | 已实现（双打重定向） |
| SYNCHRONIZE | 11 | 40 | 40 | 已实现（同步异常） |
| STENCH | 2 | 39 | 39 | **三代无对战效果**（只影响野外遭遇），不做 |
| STICKY_HOLD | 4 | 39 | 0 | 已实现（防偷/防打落） |
| **DAMP** | 8 | **36** | 8 | 缺失 → **本刀** |
| **EARLY_BIRD** | 13 | **35** | 9 | 缺失 → **本刀** |
| **SHELL_ARMOR** | 10 | **33** | 23 | 缺失 → **本刀** |
| OWN_TEMPO | 8 | 32 | 12 | 已实现（不混乱） |
| **SAND_VEIL** | 7 | **31** | 31 | 缺失 → **本刀** |
| WATER_ABSORB | 9 | 31 | 31 | 已实现 |
| INSOMNIA | 9 | 31 | 31 | 已实现 |
| OBLIVIOUS | 14 | 30 | 23 | **只做了 AI 规避**（引擎里不挡 ATTRACT） |
| MAGNET_PULL | 3 | 30 | 30 | 已实现（吸住钢系逃走） |
| **SHIELD_DUST** | 5 | **29** | 29 | 缺失 → **本刀** |
| VITAL_SPIRIT | 4 | 29 | 29 | 已实现 |
| NATURAL_CURE | 9 | 28 | 4 | 已实现 |
| CUTE_CHARM | 8 | 28 | 28 | 已实现 |
| LIMBER | 3 | 28 | 28 | 已实现 |
| ILLUMINATE | 5 | 26 | 24 | **三代无对战效果**（野外遇敌率），不做 |
| BLAZE | 9 | 24 | 24 | 已实现（1/3 HP 火力 ×1.5） |
| **CLEAR_BODY** | 8 | **21** | 21 | 缺失 → **本刀** |
| LIQUID_OOZE | 4 | 21 | 0 | 缺失（吸血反伤），本轮未做 |
| PICKUP | 6 | 19 | 19 | **对战外**（拾取），不做 |
| **COMPOUND_EYES** | 4 | **12** | 10 | 缺失 → **本刀** |
| **HYPER_CUTTER** | 8 | **8** | 8 | 缺失 → **本刀** |
| **SERENE_GRACE** | 6 | **4** | 0 | 缺失 → **本刀** |
| CLOUD_NINE / AIR_LOCK | 2/1 | 8/0 | 0/0 | 缺失（清天气），本轮未做 |
| RAIN_DISH / SUCTION_CUPS / TRACE / COLOR_CHANGE | 3/3/5/1 | 0/0/1/0 | — | 缺失，本轮未做 |

（完整 55 行在 `firered/scripts/` 无对应脚本，按上面口径用 Python 复算即可；
`STENCH`/`ILLUMINATE`/`PICKUP` 三个是"三代本来就没有对战效果"，属于**不必做**。）

### 1.3 "3 个"的出处

`FIDELITY_AUDIT.md` 里的"3"是**双打**（`double_battle.rs` 里显式接的只有
LEVITATE / INTIMIDATE / LIGHTNING_ROD）。**单打**当时已有 42 个生效点——这 42 个
在双打里也有一部分是"搭车"生效的（`calc_damage_ctx` / `TypeChart::effectiveness` /
`status_immune` 是两套引擎共用），实测双打可达 17 个。本轮把差距拆成两栏：

| | 本刀前 | 本刀后 |
|---|---:|---:|
| 单打有生效点 | 42 | **59**（+17） |
| 双打（显式接线） | 3 | **18** |
| 双打（含共用核心可达） | 17 | **32** |

---

## 2. 本轮做的 10 组（17 个花名，覆盖 7 种时机）

判据全部落在新文件 `crates/firered-data/src/abilities.rs`（纯函数，两套引擎共用），
调用点分别在 `firered-app/src/battle.rs`（单打）与 `double_battle.rs`（双打）。

| # | 花名 | 时机 | decomp 依据 | 单打调用点 | 双打调用点 |
|---|---|---|---|---|---|
| 1 | CLEAR_BODY / WHITE_SMOKE / HYPER_CUTTER / KEEN_EYE | 属性下降判定 | `battle_script_commands.c:6705-6751`（`Cmd_statbuffchange` 的三段 guard；WHITE_SMOKE 与 CLEAR_BODY 同分支，HYPER_CUTTER 只挡 ATK、KEEN_EYE 只挡 ACC） | `battle.rs:281` `stat_drop_guard`，用在 GROWL 类 `:5857`、双降类 TICKLE `:5887`、MEMENTO `:5373`、伤害招附带降属性 `:7002` | `double_battle.rs:2158`（`lower_stage`，挡 GROWL/TAIL_WHIP 类与附带降属性的招） |
| 2 | SHELL_ARMOR / BATTLE_ARMOR | 会心判定 | `battle_script_commands.c:1196`（`gCritMultiplier = 1`） | `battle.rs:6671`（玩家出手）、`:8477`（敌方自由一击） | `double_battle.rs:2461` |
| 3 | ROCK_HEAD | 反作用力结算 | `data/battle_scripts_1.s:3901`（`jumpifability BS_ATTACKER, ABILITY_ROCK_HEAD`；STRUGGLE 在它之前跳走） | `battle.rs:7307` | `double_battle.rs:2573` |
| 4 | STURDY | 一击必杀判定 | `battle_script_commands.c:7127`（`Cmd_tryohko`，在等级判定之前，`MOVE_RESULT_MISSED`） | `battle.rs:5735`（挡在命中判定之前） | `double_battle.rs:2366`（挡在伤害计算之前） |
| 5 | SWIFT_SWIM / CHLOROPHYLL | 回合行动顺序 | `battle_main.c:3409-3421`（`GetWhoStrikesFirst` 的 `speedMultiplier = 2`） | `battle.rs:2474`（`eff_speed`） | `double_battle.rs:424`（`eff_speed`，替换原先"天气倍数未接"的注释） |
| 6 | DAMP | 招式封锁 | `battle_script_commands.c:6261-6289`（`Cmd_tryexplosion` 扫**全场**，任何一只带 DAMP 即失败） | `battle.rs:5712`（在自爆结算 `:7271` 之前返回） | 未接（双打引擎还没有 EXPLOSION 自爆结算，见 §4） |
| 7 | EARLY_BIRD | 睡眠倒数 | `battle_util.c:1277-1288`（`toSub = 2`） | `battle.rs:2504`（`check_mobility`） | `double_battle.rs:982`（`immobile`） |
| 8 | SAND_VEIL / COMPOUND_EYES | 命中率修正 | `battle_script_commands.c:1069-1073`（攻方 ×130/100、守方沙暴中 ×80/100，乘在阶段缩放后的命中上） | `battle.rs:5832`（玩家出手）、`:8459`（敌方自由一击） | `double_battle.rs:2415` |
| 9 | SHIELD_DUST / SERENE_GRACE | 附加效果掷骰 | `battle_script_commands.c:2132`（SHIELD_DUST 吞掉非 primary 的效果）、`:2778`（SERENE_GRACE 把 `secondaryEffectChance` ×2）、`:6753`（SHIELD_DUST 也吞附带降属性） | `battle.rs:299` `secondary_fires`，用在状态类 `:6814`、束缚 `:6850`、畏缩 `:6976`、附带降属性 `:6994` | `double_battle.rs:2551`（同一组判据，覆盖双打的全部附加效果分支） |
| 10 | RUN_AWAY | 逃走判定 | `battle_main.c:3011-3013`（`CanEscapeWildMon` 的**第一句**就是 RUN_AWAY） | `firered-data/src/battle.rs:1135`（`try_run`） | 无（双打是训练家战，没有逃走） |

搭车：**DAMP 进了 AI 的 `AI_CBM_Explosion`**（`battle_ai_scripts.s:227`
`if_equal ABILITY_DAMP, Score_Minus10`，`battle.rs:2771`），AI 不再点自爆招。

### 2.1 与原作的取舍（明文记录）

- **被挡的招不扣 PP**：本仓库既有的挡招分支（SOUNDPROOF、`：5642`）都在扣 PP 之前
  return，DAMP/STURDY 沿用同一形状。原作里 `Cmd_tryexplosion` / `Cmd_tryohko` 都在
  PP 扣减之后，所以这是**已知偏差**（一行位置问题，等有人把挡招段整体挪到 PP 之后）。
- **SERENE_GRACE / SHIELD_DUST 只作用于"打向目标"的效果**：原作 `SetMoveEffect` 的
  SHIELD_DUST 判据也覆盖 `MOVE_EFFECT_AFFECTS_USER`（即使用者自己的附带效果，三代
  的怪癖），本仓库不模拟这一层。
- **CLEAR_BODY 不挡"自己给自己"的下降**（OVERHEAT / SUPERPOWER 的自降）。原作
  `Cmd_statbuffchange` 的 guard 不分敌我，三代里 CLEAR_BODY 使用者确实连自己的自降
  都挡住——本仓库保持自降不被挡（`stages_self.modify` 不查 guard），记在 §4。
- **SHIELD_DUST 不吞"招式本身的属性下降"**：`Cmd_statbuffchange` 只有 `flags == 0`
  （附加效果通道）才被吞；本仓库的 `StatDownHit` 走的就是附加效果通道，所以被吞是
  对齐的；但**直接**降属性的状态招（GROWL）走 `StatStage` 通道，不被吞（正确）。

---

## 3. 测试映射（把任一条实现撤销，对应测试就 FAIL）

| 测试 | 观测 | 撤销后 |
|---|---|---|
| `battle::tests::stat_drop_abilities_guard_their_stats`（单打 `:13702`） | GROWL 后敌人 ATK 阶段：无特性 −1，CLEAR_BODY/WHITE_SMOKE 0 + 播报；HYPER_CUTTER 挡 ATK 不挡 ACC，KEEN_EYE 反之 | FAILED（ATK 变回 −1） |
| `battle::tests::armor_abilities_forbid_crits`（`:13745`） | 先用 120 个种子找出"会心会发生"的那一颗，再用同一颗种子打 SHELL_ARMOR/BATTLE_ARMOR——必须不会心 | FAILED（会心照出） |
| `battle::tests::rock_head_skips_recoil`（`:13774`） | 同种子两次 TAKE_DOWN：伤害相同，ROCK_HEAD 那次的 HP 恰好高出 `伤害/4` | FAILED（HP 追平） |
| `battle::tests::sturdy_blocks_one_hit_ko_moves`（`:13806`） | 对照：80 个种子里 FISSURE 至少命中一次；带 STURDY 时 80 个种子全不倒下且播报 | FAILED（被打死） |
| `battle::tests::weather_abilities_double_speed`（`:13836`） | 速度 50 vs 90 时"谁先出手"：晴天/雨天分别开关 SWIFT_SWIM/CHLOROPHYLL | FAILED（回合顺序不变） |
| `battle::tests::compound_eyes_never_misses_tackle`（`:13867`） | 40 颗种子：TACKLE（95）对照组会空，COMPOUND_EYES（95×130→123）0 次空 | FAILED（出现空招） |
| `battle::tests::sand_veil_hides_in_a_sandstorm`（`:13893`） | 40 颗种子内空招次数：沙暴+ SAND_VEIL 9 次 vs 对照 2 次；无沙暴时两者相同 | FAILED（9→2） |
| `battle::tests::shield_dust_swallows_secondaries`（`:13922`） | MUD_SLAP（100% 附带降命中）后守方 ACC 阶段：对照 <0，SHIELD_DUST =0 | FAILED（降回 −1） |
| `battle::tests::serene_grace_doubles_the_rider_chance`（`:13942`） | 40 颗种子内 BODY_SLAM（30%）麻痹次数：对照 11，SERENE_GRACE 25 | FAILED（回到 11） |
| `battle::tests::early_bird_burns_two_sleep_turns`（`:13972`） | Sleep(4) 走一回合后剩几回合：对照 3，EARLY_BIRD 2 | FAILED（变回 3） |
| `battle::tests::damp_stops_explosion`（`:13994`） | SELF_DESTRUCT：对照自杀；DAMP 放**自己**或放**目标**都失败并播报 | FAILED（照炸） |
| `double_battle::tests::weather_ability_speed_reaches_doubles` | 双打四人行动顺序：慢的盟友在雨/晴里抢先 | FAILED |
| `double_battle::tests::stat_drop_ability_reaches_doubles` | 双打 GROWL 打 CLEAR_BODY 那只 → DEF/ATK 阶段 0 | FAILED |
| `double_battle::tests::sturdy_blocks_ohko_in_doubles` | 双打 FISSURE 打 STURDY → 不死 + 播报 | FAILED |
| `double_battle::tests::rock_head_skips_recoil_in_doubles` | 双打 TAKE_DOWN 后使用者 HP 更高 | FAILED |
| `double_battle::tests::early_bird_reaches_doubles` | 双打 Sleep(4) → 对照 3 / EARLY_BIRD 2 | FAILED |
| `firered-data` `battle::tests::run_away_always_escapes` | 慢速 RUN_AWAY 用最坏掷值也逃得掉；无特性时同掷值逃不掉；ARENA_TRAP 挡不住它 | FAILED |
| `firered-data` `abilities::tests::*`（6 条） | 纯函数逐条（天气速度、属性下降 guard、暴击/必杀/反伤/自爆、命中与附加效果、睡眠、逃走） | FAILED |

**证伪实验（本轮实测，两次）**：

1. 把 `abilities.rs` 的 11 个判据逐个改成"永远不生效"（保留签名）→
   `cargo test -p firered-app` 的 11 个单打新用例 **11 FAILED / 0 passed**。
2. 把 `double_battle.rs` 的 5 个调用点逐一改回未接线形状 → 5 个双打新用例
   **5 FAILED**。

两次共覆盖本轮 16 个新用例，**16/16 都能证伪**。两个既有用例按新语义调整（见下）。

**既有用例的连带修正**（都是"旧断言建立在缺口上"）：

1. `battle::tests::sand_attack_lowers_enemy_accuracy_stage`：对手是 PIDGEOT，
   天然带 KEEN_EYE，SAND_ATTACK 现在**打不中它的命中率**了。用例里显式
   `b.enemy.ability = None` 并注明原因，公式部分（`accuracy_eff`）照旧。
2. `firered-data` `battle::tests::escape_follows_speed_rule`：用的 RATTATA 天然带
   RUN_AWAY，慢速那只现在必逃。用例里把两侧特性清空，继续测公式本身
   （RUN_AWAY 自己的用例另立一条）。

---

## 4. 剩余差距（按"频率 × 影响面"排，下一刀的候选）

1. **OBLIVIOUS（14 物种 / 30 槽）**：引擎里**不挡 ATTRACT**，只有 AI 评分绕开。
   原作的 `ABILITYEFFECT_IMMUNITY` 里 `STATUS2_INFATUATION` 直接清掉
   （`battle_util.c:2136-2141`）。一行判据，见 `battle.rs:6053-6060`。
2. **LIQUID_OOZE（4 / 21）**：吸血招反伤 + 寄生种子反伤
   （`data/battle_scripts_1.s:347`、`:3229`）。
3. **天气四件套（DRIZZLE / DROUGHT / SAND_STREAM / AIR_LOCK + CLOUD_NINE）**：
   本花名册各 1–2 个物种、训练家槽 8–11，但它们是**入场型特性**的另一半
   （`battle_util.c:1704-1813`）；本仓库的天气系统已有（5 回合计时），接线成本低。
4. **残余回合末型**：RAIN_DISH（`battle_util.c:1822-1834`，3 物种）、
   Leftovers 类道具已做、SPEED_BOOST/SHED_SKIN/TRUANT 已做。
5. **SUCTION_CUPS（3 物种）**：挡 ROAR/WHIRLWIND（`data/battle_scripts_1.s:599`）——
   ROAR 在双打里还是空转招（M516 notes §4），两件事可以一起做。
6. **TRACE（5 物种 / 1 槽）/ COLOR_CHANGE（PORYGON 1 物种）/ FORECAST（CASTFORM）**：
   低频率但属于"入场/受击型"的最后几块。
7. **PLUS / MINUS（各 1 物种）**：`pokemon.c:2484-2487` 的双打特攻 ×1.5。
8. **CACOPHONY**：本花名册 0 物种（三代里它其实没有对战效果），不必做。
9. **FLASH_FIRE 的增幅**（点火后火招 ×1.5，`battle_util.c:1918-1943`）仍未做；
   **PRESSURE 的逐目标 PP**（`battle_script_commands.c:1130-1141`）仍只做单体版本。
10. **双打缺 EXPLOSION / SELF_DESTRUCT 的自爆结算**，所以 DAMP 在双打没有落点；
    `MoveEffect::Explosion` 现在在双打里只走普通伤害分支（不会让使用者倒下）。

---

## 5. 数量结论

| | M517 前 | M517 后 |
|---|---:|---:|
| 单打有生效点的特性 | 42 | **59** |
| 双打显式接线 | 3 | **18** |
| 双打含共用核心可达 | 17 | **32** |
| 花名册里的"三代根本无对战效果"（不必做） | — | 3（STENCH / ILLUMINATE / PICKUP） |

测试：`cargo test -p firered-app` **677 passed / 0 failed**（+16），
`cargo test -p firered-data` **194 passed / 0 failed**（+7）。
