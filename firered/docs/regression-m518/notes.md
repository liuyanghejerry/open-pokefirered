# M518：特性系统第二刀（天气族 / 挡招反伤族 / 每目标 PP）

接着 M517 的剩余清单按优先级啃第二批。行号为本轮提交时的值。

**先说三条口径更正（都是测量后才发现写错的）：**

1. **`SNOW_WARNING` / `ICE_BODY` / `HYDRATION` / `SOLAR_POWER` 是四代特性，三代没有**
   ——本仓库 386 个物种里这四条的出现次数是 **0**（`assets/pokedex.json` 全表扫描），
   三代的冰雹只能由 `HAIL` 招式制造（`battle_script_commands.c:7225` 的 `Cmd_setweather`
   分支里 `B_WEATHER_HAIL_TEMPORARY`，没有永久位）。所以本轮不做，记进"不属于三代"，
   不做假实现。
2. **天气族的频率远低于直觉**：DRIZZLE 只有 KYOGRE、DROUGHT 只有 GROUDON、
   AIR_LOCK 只有 RAYQUAZA（都是盒子传说，训练家槽位 **0**），SAND_STREAM 只有 TYRANITAR
   （3 槽），CLOUD_NINE 是 PSYDUCK/GOLDUCK（8 槽），RAIN_DISH 是 LOTAD 系（0 槽）。
   本轮照要求做了，但按"频率 × 影响面"排序它们在 LIQUID_OOZE（21 槽）与
   OBLIVIOUS（30 槽）之后。
3. **被特性挡下的招"不扣 PP"是 M517 notes §2.1 记的偏差**，本轮按原作改正为**照扣**
   （依据见 §3.4）——不是反过来。

---

## 1. 本轮实现清单（8 组 / 13 个花名）

判据仍集中在 `firered-data/src/abilities.rs`（纯函数），调用点在 `battle.rs`（单打）
与 `double_battle.rs`（双打）。

| 组 | 花名 | 时机 | decomp 依据 | 单打 | 双打 |
|---|---|---|---|---|---|
| ① | **DRIZZLE / SAND_STREAM / DROUGHT** | 入场 + 回合末计时 | `battle_util.c:1748-1774`（`ABILITYEFFECT_ON_SWITCHIN` 的三个 case）；永久位 `B_WEATHER_*_PERMANENT` 让回合末计时跳过（`battle_util.c:626-655`） | `battle.rs:1672` `entry_weather_for`：开场 `apply_switchin_abilities`（:1762）、玩家换人（:2468/:2581）、被吼下场的敌方新宠（:4981/:7287） | `double_battle.rs:471` `entry_abilities`：`new_trainer` 的四只开场（:415）、`faint_pass` 的补位（:2860/:2882） |
| ② | **CLOUD_NINE / AIR_LOCK** | 全场压制 | `include/battle_util.h:49` 的 `WEATHER_HAS_EFFECT` 宏；消费点 `battle_script_commands.c:993/1063/1071/2258/7225/8484/9347`、`pokemon.c:2608`、`battle_util.c:1616/1823` | `battle.rs:1648` `weather_has_effect` + `:1657` `eff_weather`，天气效果一律读 `eff_weather()`（速度 `:2601`、命中 `:5996`、伤害 `:6765`、月光/柔光 `:4739`、日光束 `:4772`、气象球 `:6671`、沙暴/冰雹掉血 `:7760`） | `double_battle.rs:441/455`，效果点 `:2400`（伤害）/`:2412`（打雷）/`:2559`（命中）/`:2915`（掉血） |
| ③ | **RAIN_DISH** | 回合末 | `battle_util.c:1822-1834`（`ENDTURN` 的 `ABILITY_RAIN_DISH`，1/16，先过 `WEATHER_HAS_EFFECT`） | `battle.rs:7771`（回合末，逐侧） | `double_battle.rs:2989`（`residual`，四只逐只） |
| ④ | **LIQUID_OOZE** | 吸血结算 / 寄生种子结算 | 吸血：`data/battle_scripts_1.s:347`（`BS_TARGET` 带 OOZE 就 `DMG_CHANGE_SIGN`）；寄生：`:3229`（`BS_ATTACKER`=被种者） | 吸血 `battle.rs:7620`、寄生 `:8211` | 吸血 `double_battle.rs:2714` |
| ⑤ | **SUCTION_CUPS** | 强制换人 | `data/battle_scripts_1.s:599`（`jumpifability BS_TARGET, ABILITY_SUCTION_CUPS` 在命中判定**之前**，报文 `BattleScript_AbilityPreventsPhasingOut`） | `battle.rs:4964`（ROAR/WHIRLWIND 分支） | 双打还没有 ROAR（M516 notes §4 的"10 槽空转"仍在）→ 无落点 |
| ⑥ | **OBLIVIOUS** | 状态施加 / 接触型 | ATTRACT：`battle_script_commands.c:7297-7302`（在性别判定与命中之前）；CUTE_CHARM 接触掷骰：`:2073`（`gBattleMons[gBattlerAttacker].ability != ABILITY_OBLIVIOUS`） | `battle.rs:6224`（ATTRACT）、`:6984`（CUTE_CHARM） | 双打没有 ATTRACT（同上下）→ 无落点 |
| ⑦ | **FLASH_FIRE 增幅** | 受击激活 + 伤害计算 | 激活：`battle_util.c:1918-1943`（`RESOURCE_FLAG_FLASH_FIRE`，已激活则只播报不重复计数）；增幅：`pokemon.c:2644`（`(15 * damage) / 10`，在 `+2` 之前） | 激活 `battle.rs:6476`、增幅 `:6584` | 激活 `double_battle.rs:2484`、增幅 `:2528` |
| ⑧ | **PRESSURE 每目标 PP** | 招式使用（扣 PP） | `Cmd_ppreduce`，`battle_script_commands.c:1123-1144`：`MOVE_TARGET_FOES_AND_ALLY` → `COUNT_ON_FIELD`（除自己外全场）、`MOVE_TARGET_BOTH`/`OPPONENTS_FIELD` → `COUNT_OTHER_SIDE`（对面整侧）、其余 → 只算 `gBattlerTarget`（且 `attacker != target`） | `battle.rs:5852-5861` | `double_battle.rs:1221-1250`（`action.target` 即 `gBattlerTarget`） |
| ⑨ 搭车 | **TRACE** | 入场 | `battle_util.c:2231-2288`：单打取对面唯一一只；双打击杀两只都活着时 `Random() & 1`，否则取活着的那只；无来源则什么都不发生 | `battle.rs:1694` `entry_trace_for`（走同一个 `trace_pick`） | `double_battle.rs:486-504` |
| ⑩ 搭车 | **COLOR_CHANGE** | 受击后 | `battle_script_commands.c:1967-1980`：招式有威力、非 STRUGGLE、目标未倒下、且不是已有属性才变 | `battle.rs:7280`（敌方挨打）、`:7421`（我方挨打） | 未接（双打 strike 里没有对应的"挨打后"钩子，见 §4） |
| ⑪ 搭车 | **双打的招式特性倍率**（M517 遗留） | 伤害计算 | `pokemon.c:2437-2502` 的 `HUGE_POWER/PURE_POWER/HUSTLE/THICK_FAT/MARVEL_SCALE` 此前**只接在单打**（M517 notes 没记这条） | 已有 | `double_battle.rs:2524` 调 `crate::battle::ability_dmg_mult`（新接） |
| ⑫ 搭车 | **被挡的招照扣 PP**（M517 §2.1 的修正） | 招式使用 | `ppreduce` 在每张招式脚本的头部：`BattleScript_EffectExplosion:376-381`（`ppreduce` 在 `tryexplosion` 之前）、`BattleScript_SoundproofProtected:4121-4125`（`attackstring`→`ppreduce`→播报） | `battle.rs:5831-5880`：PP 段整体挪到 DAMP/STURDY/SOUNDPROOF/护盾**之前** | 双打原本就在入口先扣 PP ✓（`double_battle.rs:1138-1252`） |

**双打专属规则单独核过的点**：DRIZZLE 等在双打的入场是**四只逐只**按 battler 顺序结算
（`battle_util.c:1209-1213` 的循环），不是只判玩家；CLOUD_NINE 是**任一场上者**即压制
（`ABILITYEFFECT_CHECK_ON_FIELD` 扫全场）；PRESSURE 的 `COUNT_OTHER_SIDE` 在双打是
**两只**（不是一只）；TRACE 在双打是二选一掷币；RAIN_DISH 是**四只逐只**各回 1/16。

---

## 2. 测试映射（19 条，全部"有/无"对照；撤销实现会 FAIL）

| 测试 | 观测 | 撤销后 |
|---|---|---|
| `entry_weather_abilities_fill_the_field`（单打 `:14383`） | 开场（`settle_intro` 走到菜单）后的 `weather`/永久位/播报：无特性 (0,false,false)，DRIZZLE (1,true,true)、DROUGHT (2,…)、SAND_STREAM (3,…)；敌方持有也生效 | FAILED |
| `entry_weather_never_runs_out`（`:14407`） | 打 8 回合后仍是雨天且 `weather_turns == 0`（没武装计时）；对照：同样 8 回合的 5 回合雨天已放晴 | FAILED |
| `cloud_nine_suppresses_every_weather_effect`（`:14436`） | 雨天水系伤害 vs 场上带 CLOUD_NINE 时更低；SWIFT_SWIM 先手 vs AIR_LOCK 时有先手权丢失 | FAILED |
| `rain_dish_heals_in_rain`（`:14493`） | 同种子两跑：雨天比晴天恰多回 320/16 = 20 | FAILED |
| `liquid_ooze_reverses_the_drain`（`:14520`） | 同种子：无特性时 `攻击者HP = 有特性时 + 2×吸血量`（治疗变伤害） | FAILED |
| `liquid_ooze_punishes_the_leech_seed_planter`（`:14565`） | 同种子（先搜出种子命中的那颗）：无特性时播种者回血，有特性时反而掉血，差值 2×(400/8) | FAILED |
| `suction_cups_blocks_roar`（`:14601`） | 训练家战 ROAR：对照让敌方队伍少 1 只；SUCTION_CUPS 时队伍数不变 + 播报 | FAILED |
| `oblivious_blocks_attract`（`:14633`） | ATTRACT：对照 `enemy_love > 0`；OBLIVIOUS 时 0 + 播报 | FAILED |
| `flash_fire_absorbs_and_boosts`（`:14663`） | 阶段一：被火招打而 HP 不变 + 标志置位 + 播报；阶段二：同种子下自身火招伤害恰为无标志时的 ×1.5 | FAILED |
| `trace_copies_the_foe_ability`（`:14711`） | 入场后自身特性 = 对方特性 + 播报；对照（对方无特性）保持 TRACE | FAILED |
| `color_change_retypes_the_bearer`（`:14725`） | 被水系击中后守方 `type_ids` 变成水；对照保持原属性 | FAILED |
| `blocked_moves_still_cost_pp`（`:14751`） | FISSURE 打 STURDY、SELF_DESTRUCT 对 DAMP 都被挡，但 PP 仍从 5 → 4；PRESSURE 目标被挡时仍扣 2 | FAILED |
| `double_battle::tests::entry_weather_reaches_doubles`（`:3377`） | 四只开场后 `weather`/永久位/播报（DRIZZLE 雨、SAND_STREAM 沙暴、DROUGHT 晴） | FAILED |
| `...cloud_nine_suppresses_weather_in_doubles`（`:3405`） | 双打行动顺序：SWIFT_SWIM 盟友在雨里抢先，对面一只带 CLOUD_NINE 时不抢 | FAILED |
| `...rain_dish_reaches_doubles`（`:3435`） | 双打 `residual` 后 HP：雨天 > 晴天 | FAILED |
| `...flash_fire_reaches_doubles`（`:3467`） | 敌方 EMBER 打 FLASH_FIRE 盟友：HP 不变 + 标志置位 + 播报；随后自身 EMBER 伤害 ×1.5 | FAILED |
| `...liquid_ooze_reaches_doubles`（`:3510`） | 双打 ABSORB：目标带 OOZE 时攻击者掉血而非回血 | FAILED |
| `...pressure_bills_per_target_in_doubles`（`:3533`） | SURF（`MOVE_TARGET_BOTH`）PP：两只都带 PRESSURE 扣 3、一只扣 2、都没有扣 1；单体招只算选中的那只（扣 2） | FAILED |
| `...trace_reaches_doubles`（`:3570`） | 双打 TRACE 抄到两只敌宠之一的特性 + 播报；都无特性时保持 TRACE | FAILED |
| `firered-data` `abilities::tests::*`（`entry_weather_and_suppression`、`drain_and_phaseout_guards`、`flash_fire_and_color_change`、`pressure_scope_and_cost`、`trace_picks_a_living_opponent`，5 条） | 纯函数逐条 | FAILED |

**证伪实验（本轮实测）**：把本轮新增的 10 个判据（`entry_weather`、`suppresses_weather`、
`rain_dish_heal`、`liquid_ooze`、`suction_cups`、`oblivious`、`flash_fire_percent`、
`color_changes_to`、`pressure_pp_cost`、`trace_pick`）逐个改成"永远不生效"
（保留签名）→ 上述 19 条里 **18 条 FAILED**；第 19 条（单打 `trace_copies_the_foe_ability`）
起初仍通过——因为单打那条走的是"直接读对面特性"的旧写法，随即把它也改为共用
`trace_pick`，再跑该条 **FAILED**，恢复后通过。**19/19 都能证伪。**

---

## 3. 与 M517 notes 的出入（按实修正）

### 3.1 天气族的花名册权重比想象的低

M517 notes §4 把天气四件套列为"下一刀候选第 3 位"，本轮按要求的优先级做了，但测量显示
它们在**本仓库的花名册**里是低权重（KYOGRE/GROUDON/RAYQUAZA 各 1 物种且 0 训练家槽）。
真正高频的是 LIQUID_OOZE（21 槽）、OBLIVIOUS（30 槽）、FLASH_FIRE 增幅（71 槽）——
这三条本轮都做了，加上 SUCTION_CUPS 与每目标 PP。

### 3.2 SAND_VEIL 复核结果：已接，且本轮补上了 `WEATHER_HAS_EFFECT` 门

M517 把 SAND_VEIL 接在 `accuracy_percent(attacker, defender, weather)` 上，当时
`weather` 传的是**原始天气**。本轮把该参数换成本引擎的 `eff_weather()`，于是
CLOUD_NINE / AIR_LOCK 也会把沙隐关掉（`battle_script_commands.c:1071` 的
`WEATHER_HAS_EFFECT &&` 前缀），与 SWIFT_SWIM/CHLOROPHYLL（`:993`/`660` 同理）一致。

### 3.3 `SNOW_WARNING` 等四代特性不做

见文首第 1 条：0 物种、三代无此机制，写了就是假实现。三代冰雹只有 `HAIL` 招式。

### 3.4 被挡的招照扣 PP（M517 §2.1 的清理）

M517 记的偏差是"本仓库挡招分支都在扣 PP 之前 return（SOUNDPROOF/DAMP/STURDY），
而原作 `ppreduce` 在脚本头部"。本轮把 PP 段整体上移到四个挡招分支之前
（`battle.rs:5831-5880`），并顺手把 PRESSURE 的计费换成 `Cmd_ppreduce` 的目标类别规则。
副作用（都朝原作方向）：被 PROTECT/护盾挡下、被 SOUNDPROOF/DAMP/STURDY 挡下、
以及因回避而 miss 的招，现在都照扣 PP。判据在 `blocked_moves_still_cost_pp`。

---

## 4. 剩余缺口（下一批候选，按频率 × 影响面）

1. **双打里没有落点的三条**（都是引擎缺前提，不是特性判据缺）：
   - **SUCTION_CUPS**：双打 ROAR/WHIRLWIND 仍是空转招（M516 notes §4 的 10 槽）。
   - **OBLIVIOUS**：双打没有 ATTRACT（`DoubleBattler.infatuated` 字段在，但没有引入路径）。
   - **COLOR_CHANGE**：双打 strike 里没有"挨打之后"的钩子（单打有）。
2. **PLUS / MINUS**（各 1 物种 / 0 槽）：`pokemon.c:2484-2487` 的"队友带另一个则特攻 ×1.5"，
   双打专属，判据一行（`ABILITY_ON_FIELD2`）。
3. **FORECAST / CASTFORM 形态**（1 物种）：`CastformDataTypeChange`
   （`battle_util.c:1614-1641`）需要形态/种族值切换，本仓库没有形态系统 → 成本较高。
4. **FLASH_FIRE 的一个细节**：原作在 `+2` 之前乘 1.5（`pokemon.c:2644`），本仓库在
   `calc_damage_ctx` 之外乘（与 HUGE_POWER 等同一位置），差一个 `+2` 的取整误差。
5. **天气的临时/永久位共存**：原作 `gBattleWeather` 用位掩码同时保存 `_TEMPORARY` 与
   `_PERMANENT`（`include/constants/battle.h:206-218`），本仓库用一个 `weather` + 布尔位
   近似——先放天气招再打死 DRIZZLE 持有者这类组合场景会有出入。
6. **特性数量仍待补**：`TRACE` 只做了入场一次性（原作 `STATUS3_TRACE` 允许每回合重逢时
   再触发，`battle_util.c:2231-2237`）；`PRESSURE` 的 `MOVE_TARGET_OPPONENTS_FIELD`
   在双打的落点（SPIKES 那类场地招）尚未有招可测。

---

## 5. 数量结论

| | M517 后 | M518 后 |
|---|---:|---:|
| 单打有生效点的特性 | 59 | **70**（+11：DRIZZLE/DROUGHT/SAND_STREAM/CLOUD_NINE/AIR_LOCK/RAIN_DISH/LIQUID_OOZE/SUCTION_CUPS/OBLIVIOUS/TRACE/COLOR_CHANGE；FLASH_FIRE 由"仅免疫"升级为"免疫 + 增幅"） |
| 双打显式接线 | 18 | **27**（+9：DRIZZLE/DROUGHT/SAND_STREAM/CLOUD_NINE/AIR_LOCK/RAIN_DISH/LIQUID_OOZE/TRACE/FLASH_FIRE） |
| 双打含共用核心可达 | 32 | **45**（+13：上面 9 条 + 首次经 `ability_dmg_mult` 在双打生效的 HUGE_POWER/PURE_POWER/HUSTLE/THICK_FAT/MARVEL_SCALE 中的 5 条，减去已计入的 FLASH_FIRE 免疫路径不重复计数） |

测试：`cargo test -p firered-app` **696 passed / 0 failed**（677 + 19），
`cargo test -p firered-data` **199 passed / 0 failed**（194 + 5）。
