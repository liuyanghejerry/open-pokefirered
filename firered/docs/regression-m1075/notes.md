# M1075 —— 战斗机制审计第三批：道具侧 + 天气/地形

日期：2026-10-05。仓库 HEAD `47283d1d`（M1074；本片改动留在工作树，**不提交**）。
作业单 `.kimi-code/m1075-workorder.md`，范围来自 `.kimi-code/m1060-audit.md` 结尾
"这一轮没查的（诚实边界）"点名的下一批：**道具侧**（BERRY / CHOICE_BAND / 焦点镜 /
先制之爪…）、**天气/地形**。方法照 m1060：先只读审计（逐条给原作 `路径:行号` 与
端口位置），再把真偏差修掉（每条带正/负例单测、单双打都查），改完跑门控。

**状态：审计覆盖天气全项 + 道具触发面；10 条真偏差落地并带单测（11 支，app 1604 → 1615，
data 325 不动）；门控见 §4。**

---

## 1. 审计表

行号：原作 `/Users/liuyanghe02/develop/pokefirered`（只读）、端口当前工作树。
"一致"= 逐条对过语义与数值；"偏差"= 有真差异（§2 逐条修法与依据）；
"未实现"= 端口没做（本片不顺手修，列在 §5）。

### 1.1 天气（四项效果 + 特性 + 持续/覆盖）

| # | 项 | 原作 | 端口 | 结论 |
|---|---|---|---|---|
| W1 | 雨/晴的属性招修正（雨 ×1.5 水、×0.5 火；晴 ×1.5 火、×0.5 水，作用在 `damage` 上、`+2` 之后） | `src/pokemon.c:2607-2636` | 单打 `battle.rs:13684-13696`、双打 `double_battle.rs:5494-5508` | 一致 |
| W2 | "任何非晴天气都削弱 SOLAR_BEAM"（雨/沙/雹 ÷2） | `src/pokemon.c:2624-2626` | **缺** → §2.1 补（单+双） | **偏差** |
| W3 | 沙暴/冰雹每回合末 1/16 残伤（走 `datahpupdate`，喂 BIDE） | `src/battle_script_commands.c:7219-7262` `Cmd_weatherdamage` | 单打 `battle.rs:15993-16039`、双打 `double_battle.rs:6311-6352` | 一致 |
| W4 | 沙暴豁免：岩石/地面/钢三属性 **或 ABILITY_SAND_VEIL**（另有无视 `UNDERGROUND/UNDERWATER`，端口无这两态） | `:7225` | **缺 SAND_VEIL 一支** → §2.2 补（单+双） | **偏差** |
| W5 | 冰雹豁免：冰属性（同样无视地/水下） | `:7248-7252` | 两引擎都有 | 一致 |
| W6 | 天气招覆盖规则：**同种天气已在场 → 失败**（`MOVE_RESULT_MISSED` + `B_MSG_WEATHER_FAILED`="But it failed!"），异种天气照覆盖，计时器重置 5 | `Cmd_setrain` `:6427-6442`、`Cmd_setsunny` `:6894-6909`、`Cmd_setsandstorm` `:7202-7216`、`Cmd_sethail` `:7990-8005` | **两边引擎都无条件覆盖** → §2.3 补（单+双） | **偏差** |
| W7 | 计时：`weatherDuration = 5`，每回合末减一，归零清 `_TEMPORARY` 位；特性天气带 `_PERMANENT` 位不减 | `src/battle_util.c:626-700` | 单打 `ent_weather_timer`、双打 `ent_weather`（`weather_permanent` 跳过） | 一致 |
| W8 | 特性入场：DRIZZLE→雨、DROUGHT→晴、SAND_STREAM→沙暴（永久位） | `src/battle_util.c:1748-1774` | `abilities::entry_weather` + 两引擎 `entry_abilities` | 一致 |
| W9 | `WEATHER_HAS_EFFECT` / `WEATHER_HAS_EFFECT2`：CLOUD_NINE / AIR_LOCK 任一侧在场则**一切**天气效果失效（天气本身与计时器保留） | `include/battle_util.h:49-50` | `abilities::suppresses_weather` + `eff_weather()`（单 `battle.rs:4260-4276`、双 `:745-760`） | 一致 |
| W10 | 晴天 THUNDER 50%、雨天 THUNDER 必中 | `:993-995`、`:1063` | 单 `battle.rs:12448-12460`、双 `:5500-5508` | 一致 |
| W11 | SAND_VEIL 在沙暴里让**防守方**命中 ×0.8 | `:1071-1073` | `abilities::accuracy_percent`（两引擎都调） | 一致 |
| W12 | SWIFT_SWIM / CHLOROPHYLL 速度翻倍（`GetWhoStrikesFirst`） | `src/battle_main.c:3409-3421` | `abilities::weather_speed_percent` | 一致 |
| W13 | RAIN_DISH 每回合末 1/16 | `src/battle_util.c:1822-1834` | `abilities::rain_dish_heal` + `ent_rain_dish` | 一致 |
| W14 | WEATHER_BALL：**类型**随天气变（雨水/沙岩/晴火/雹冰/无天气普），任何天气威力 50→100（`dmgMultiplier=2`） | `Cmd_setweatherballtype` `:9345-9367` | 单打只改威力、不改类型 → §2.4 补；双打整支未实现 | **偏差** |
| W15 | 地形：Gen3 **没有** terrain 机制；端口 `terrain` 字段只喂 NATURE_POWER / SECRET_POWER 的招式表 | `data/battle_scripts_1.s` `callterrainattack`（`sNaturePowerMoves`） | `firered_data::battle::nature_power_move` + M10xx 的既有单测 | 一致（"地形"在 FRLG 的全部内容） |
| W16 | 天气招 / 天气球在双打引擎的同位实现 | 同 W1-W14 | 天气招与 W1-W6 双打都在；**WEATHER_BALL 双打没有** | 未实现（记 §5） |
| W17 | CASTFORM / FORECAST 随天气变形改属性 | `src/battle_util.c` `ABILITYEFFECT_...`（Castform 形态） | 未实现 | 未实现（记 §5） |

### 1.2 道具触发面

| # | 项 | 原作 | 端口 | 结论 |
|---|---|---|---|---|
| I1 | 树果血线：`hp <= maxHP/2 && !moveTurn`（ORAN 10 / SITRUS 30，`HOLD_EFFECT_RESTORE_HP`，param 即回复量） | `src/battle_util.c:2562-2572` | 单打 `battle.rs:15267-15295`、双打 `:6466-6490` | 一致 |
| I2 | LEPPA：`!moveTurn`、招表里第一个 PP==0 的招回 param(10)、上限该招 maxPP | `:2573-2607` | 单打 `ent_items` 有；**双打的 `ent_items` 只做 HP/状态两类** | 单打一致；双打未实现（记 §5） |
| I3 | 状态树果 CHERI/CHESTO/PECHA/RAWST/ASPEAR/PERSIM/LUM，无 `moveTurn` 门 | `:2725-2800` | 两引擎都有 | 一致 |
| I4 | 睡眠树果**连 NIGHTMARE 一起清**（CURE_SLP `:2757-2762`；CURE_STATUS 的睡眠支 `:2774-2779`） | 同上 | 单打**缺** → §2.5 补；双打同样缺（未修，记 §5） | **偏差** |
| I5 | LEFTOVERS：`hp < maxHP && !moveTurn`，1/16（最小 1） | `:2626-2637` | 单 `ent_items1`、双 `ent_items1` | 一致 |
| I6 | QUICK_CLAW：param 20% → 先手（`gRandomTurnNumber`，每回合每只一次抽样，两个方向共用） | `src/battle_main.c:3447-3480` | 单 `battle.rs:10024-10031`（`next(100) < 20`，每侧每回合一次） | 一致；**双打未实现**（记） |
| I7 | FOCUS_BAND：`(Random()%100) < param(10)`，**每次造成伤害的命中都抽**（`Cmd_adjustnormaldamage`/`adjustnormaldamage2`/`tryKO`），只在"这一击会打死"时把伤害夹到 `hp-1`，**道具不消耗** | `src/battle_script_commands.c:1587-1612`、`:1627-1657`、`:7104-7126` | 单打原来只在**致死**时抽、且把道具吃掉 → §2.6 修 | **偏差** |
| I8 | KING'S_ROCK：`(Random()%100) < param(10)` 先抽，再要 `FLAG_KINGS_ROCK_AFFECTED` + 目标未死 | `:2995-3007` | 单打缺 FLAG 门（注释自认"any damaging move"）→ §2.7 补；双打用 `mv.kings_rock`（本片复核：对） | **偏差** |
| I9 | SHELL_BELL：`dmg/param(8)` 回血（最小 1），需要打过伤害且自己不满血 | `:3013-3030` | 单打 `battle.rs:14290-14299`、双打 `:5228-5237` | 一致 |
| I10 | SCOPE_LENS +1 暴击级、LUCKY_PUNCH/STICK +2（限 CHANSEY/FARFETCHD），`sCriticalHitChance[stage]` 上限 5 档 | `Cmd_critcalc` `:1174-1200` | `battle.rs:12482-12494` + `crit_stage`/`CRIT_CHANCES` | 一致 |
| I11 | CHOICE_BAND：**物理攻击 ×1.5**（`attack = 150*attack/100`，特攻侧读 `spAttack` 不受影响） | `src/pokemon.c:2459-2464` | 缺 → §2.8 补（`firered-data` 的 `calc_base_damage_ctx`，两引擎共用） | **偏差** |
| I12 | CHOICE_BAND 锁招：写点在 `MOVEEND_CHOICE_MOVE`（`HITMARKER_OBEYS` + 非 STRUGGLE + 成功 BATON_PASS 例外），读点在 `CheckMoveLimitations` / 菜单 `TrySetCantSelectMoveBattleScript`；换人（`SwitchInClearSetData`）与濒死（`FaintClearSetData`）清 | `src/battle_script_commands.c:4133-4162`、`src/battle_util.c:345-350`/`:397-399`、`src/battle_main.c:2426`/`:2490` | 完全没做 → §2.9 补（单打；双打未实现） | **偏差** |
| I13 | 防守方 EVASION_UP 道具把命中率乘 `(100-param)/100`：BRIGHT_POWDER param 10、LAX_INCENSE param 5（`Cmd_accuracycheck` 最后一步） | `src/battle_script_commands.c:1085-1090` | 缺 → §2.10 补（单+双） | **偏差** |
| I14 | 种族道具：THICK_CLUB（CUBONE/MAROWAK 攻 ×2）、LIGHT_BALL（PIKACHU 特攻 ×2）、DEEP_SEA_TOOTH（CLAMPERL 特攻 ×2）、DEEP_SEA_SCALE（CLAMPERL 特防 ×2）、SOUL_DEW（拉帝 ×1.5） | `src/pokemon.c:2466-2476` | `battle.rs:113-134` 的 `held_species_atk_mult` / `held_species_def_mult` | 一致 |
| I15 | 属性强化道具（`HOLD_EFFECT_*_POWER` 家族 + CHARCOAL/SILK_SCARF…）按 `(param+100)/100` 加在攻/特攻上，param 10 → ×1.1 | `src/pokemon.c:2454-2461` + `src/data/items.json` | `type_boost_percent`（12 项固定 110） | 一致（数值）；**param 5 的 SEA_INCENSE 未列入**、METAL_POWDER（DITTO）未实现（记 §5） |
| I16 | MACHO_BRACE 经验 ×1.5 / LUCKY_EGG ×1.5 | `src/battle_main.c:3447`、`:3472`；`src/battle_script_commands.c:3232` | MACHO_BRACE 有（`battle.rs:6862`），**LUCKY_EGG 未实现** | 部分（记 §5） |
| I17 | AMULET_COIN（`HOLD_EFFECT_DOUBLE_PRIZE`）奖金 ×2 | `src/battle_util.c:2535-2537` | 未实现 | 未实现（记 §5） |
| I18 | 混乱果（FIGY/WIKI/MAGO/AGUAV/IAPAPA）、属性上昇果（LIECHI/GANLON/…/STARF）、WHITE_HERB（RESTORE_STATS）、MENTAL_HERB/CURE_ATTRACT、ENIGMA BERRY | `:2609-2690`、`:2819-2930`、`:2965-2990` | 未实现（AI 表里有名字，战斗里没有效果） | 未实现（记 §5） |
| I19 | 台词面（"It ate its X!"、"hung on"、{X} prevents… 等） | `src/battle_message.c` | 端口自造台词与 ROM 有差异 | **按作业单不入**（`B_ANIM_*` 与台词照旧） |

### 1.3 抽样（RNG 相位）

| 项 | 原作位置/次数 | 端口（本片） |
|---|---|---|
| FOCUS_BAND | 每次"能造成伤害的命中"抽 1 次（`Cmd_adjustnormaldamage` 在 `typecalc` 之后、`datahpupdate` 之前，`SetMoveEffect` 之前） | 同一拍：`b.rng.next(100)`，从"只致死时抽"改成"每次命中抽" ⇒ **次数变了**（这是修偏差的必然），位置仍在命中判定/暴击/85-100% 之后 |
| KING'S_ROCK | 先抽 `(Random()%100)<10`，再查 FLAG | 本片只在抽样**之后**加门 ⇒ 次数/位置不变 |
| BRIGHT_POWDER/LAX_INCENSE | 不抽骰（乘算） | 同 |
| CHOICE_BAND | 不抽骰 | 同 |
| 天气四项（W2/W4/W6/W14） | 都不抽骰 | 同（W6 只在失败支多打一行字） |

单腿与并行门（§4）就是这条的验证：所有改动都跑真实战斗。

---

## 2. 修法与依据（10 条，11 支单测）

### 2.1 SOLAR_BEAM 在非晴天气减半（单+双）

* 原作：`"Any weather except sun weakens solar beam"`（`src/pokemon.c:2624-2626`）——
  `(gBattleWeather & (B_WEATHER_RAIN | B_WEATHER_SANDSTORM | B_WEATHER_HAIL_TEMPORARY)) && gCurrentMove == MOVE_SOLAR_BEAM → damage /= 2`，在 `CalculateBaseDamage`
  的天气段里（`+2` 之后、返回之前）。
* 端口：单打 `battle.rs` 的天气伤害表（雨/晴四支）后面补一支"非晴且 SOLAR_BEAM → ÷2"；
  双打同表补同一支（双打的 `dmg0` 在 `MOVE_TARGET_BOTH` 的 ÷2 之后、命中/暴击之前，
  与原作同序）。
* 单测：`solar_beam_is_halved_outside_the_sun` —— 同种子下晴/无天气的蓄力-释放伤害为基准，
  雨/沙/雹三支逐个断言 `== 基准/2`（不抽骰，所以是精确相等，不是区间）。

### 2.2 沙暴的 SAND_VEIL 豁免（单+双）

* 原作：`Cmd_weatherdamage` `:7225` 的 `&& gBattleMons[...].ability != ABILITY_SAND_VEIL`
  （与三属性豁免并列；冰雹那支没有这种特性豁免）。
* 端口：`ent_weather_chip`（单）与 `ent_weather`（双）的 `immune` 计算里加
  `ability == SAND_VEIL`，只在沙暴支（冰雹不查）。
* 单测：`sand_veil_shrugs_off_the_sandstorm` —— 同盘面：无特性掉 1/16、SAND_VEIL 掉 0；
  名字带 `SAND_VEIL` 的怪**不是**岩石/地面/钢（SNORLAX），证明是特性那一支。

### 2.3 天气招在"自己的天气"上失败（单+双）

* 原作：四个 `Cmd_set*` 都是"同种天气已在场 → `MOVE_RESULT_MISSED` +
  `B_MSG_WEATHER_FAILED`（`gWeatherMoveStringIds` 打 "But it failed!"）"，异种天气才覆盖
  （`gBattleWeather = B_WEATHER_*_TEMPORARY`，`weatherDuration = 5`）。
  行号：`Cmd_setrain` `:6427-6442`、`Cmd_setsunny` `:6894-6909`、
  `Cmd_setsandstorm` `:7202-7216`、`Cmd_sethail` `:7990-8005`。
* 端口：两引擎的 `MoveEffect::SetWeather` 分支都先打招式行，再判 `self.weather == w`
  → "But it failed!" 且**不动计时器**；否则照旧设置 5 回合。
* 单测：`a_weather_move_fails_on_its_own_weather`（单）—— 预置 `weather=1, turns=3`，
  打 RAIN_DANCE 后 `weather_turns == 2`（只吃了回合末的 tick，没被重置成 5）、
  有 "But it failed!"；同一盘面 SUNNY_DAY 照覆盖（`weather == 2`、`turns == 4`）。
  双打：`weather_rules_in_doubles_hold_their_line` 的前半段（失败 + 覆盖各一遍）。

### 2.4 WEATHER_BALL 随天气改类型（单打）

* 原作：`Cmd_setweatherballtype` `:9345-9367` —— 任何天气 `dmgMultiplier = 2`，
  且 `dynamicMoveType` = 雨 WATER / 沙 ROCK / 晴 FIRE / 雹 ICE / 无天气 NORMAL。
  在 Gen3 的类型-物特表下，改类型**同时**改物理/特殊（水冰是特殊、岩是物理）。
* 端口：`MoveEffect::WeatherBall` 原来只 `mv2.power = 100`。补上 `type_id` + `move_type`
  两处（`pokedex.type_id(name)`），无天气时不改。
* 单测：`weather_ball_retypes_with_the_weather` —— SNORLAX 打 GEODUDE（岩/地面）：
  无天气 NORMAL `eff_x10 == 5`、雨天 WATER `== 40`、晴天 FIRE `== 5`、且雨天伤害更大。
* 旧测 `weatherball_brick_magiccoat` 的天气段**按新事实改写**：原来用 SNORLAX 打 PIDGEY
  比"晴天 2 倍"，但晴天改成火类型后 SNORLAX 走的是**特攻**（基础特攻低），那个 2 倍本来
  就是简化口径下的巧合。改用 ALAKAZAM（无 NORMAL/ROCK STAB）+ RATTATA（对普/岩都 1×）、
  把攻/特攻与防/特防各钉成相等，只让"沙暴 = ROCK 物理"这条杠杆动 —— 依旧是 2 倍断言。
  断言只加不减，没有放宽。

### 2.5 睡眠树果清 NIGHTMARE（单打）

* 原作：`HOLD_EFFECT_CURE_SLP`（CHESTO）`:2757-2762` 与 `HOLD_EFFECT_CURE_STATUS`
  （LUM）的睡眠支 `:2774-2779` 都 `status2 &= ~STATUS2_NIGHTMARE`；LUM 治别的状态时
  **不**清（那一行在 `if (status1 & SLEEP)` 里）。
* 端口：`ent_items` 在 cure 分支里记 `was_asleep`，只有 CHESTO/LUM **且原状态是睡眠**时
  清 `player_nightmare`/`enemy_nightmare`。
* 单测：`the_sleep_berries_clear_the_nightmare` —— CHESTO/LUM 治睡眠后 `nightmare == false`；
  负例：LUM 治中毒时 `nightmare` 保持 `true`。

### 2.6 FOCUS_BAND：不消耗 + 每次命中都抽（单打）

* 原作：`Cmd_adjustnormaldamage` `:1587-1612`（`adjustnormaldamage2` `:1627-1657`、
  `Cmd_tryKO` `:7104-7126` 同形）：先 `(Random() % 100) < param`，置
  `gSpecialStatuses[].focusBanded`；命中致死时把 `gBattleMoveDamage` 夹到 `hp-1`
  并置 `MOVE_RESULT_FOE_HUNG_ON`。**全文件没有任何地方把这个道具清掉** ⇒ 不消耗。
* 端口改前：`if hp == 0 && held == FOCUS_BAND && rng.next(10) == 0 { hp = 1; held_item = None; }`
  —— 只在致死时抽（相位差）+ 吃掉道具（行为差）。
* 端口改后：`if held == FOCUS_BAND && rng.next(100) < 10 && hp == 0 && !sub` 才回 1 HP，
  道具保留（`next(100)<10` 与 `next(10)==0` 同概率同抽样次数）。
* 单测：`focus_band_is_not_consumed_by_its_save` —— 200 个种子里每一发打中
  "The FOCUS BAND saved it!" 的种子都断言道具还在、HP == 1；正例由"saves > 0"承担。
  既有 `focus_band_survives_rarely` 原样保留（它只断言"至少救一次"，不受影响）。

### 2.7 KING'S_ROCK 的招式 flag 门（单打）

* 原作：`HOLD_EFFECT_FLINCH` `:2995-3007` —— `!(MOVE_RESULT_NO_EFFECT) &&
  TARGET_TURN_DAMAGED && (Random()%100) < param && gBattleMoves[gCurrentMove].flags &
  FLAG_KINGS_ROCK_AFFECTED && gBattleMons[target].hp`。**抽样在 flag 之前**，所以加门
  不动相位。
* 端口：单打两处补 `&& mv.kings_rock`（数据侧 `MoveData::kings_rock` 本来就有，
  双打早就在用）；负例用 EMBER（数据里 `kings_rock == false`）。
* 单测：`kings_rock_needs_the_move_flag` —— 先断数据（EMBER 无 flag、TACKLE 有），
  再 300 种子：TACKLE 至少颤一次、EMBER 一次都不颤。

### 2.8 CHOICE_BAND 的物理攻击 ×1.5（两引擎共用）

* 原作：`CalculateBaseDamage` `src/pokemon.c:2459-2464`：
  `if (attackerHoldEffect == HOLD_EFFECT_CHOICE_BAND) attack = (150 * attack) / 100;`
  —— 加在 `attack` 这个变量上、**物特分支之前**；特殊支读的是 `spAttack`，所以只影响
  物理招。
* 端口：`firered-data/src/battle.rs::calc_base_damage_ctx` 的物理支里，先对
  `attacker.attack` 乘 `150/100` 再走等级修正（与原作的先后一致）。
* 单测：`choice_band_boosts_and_locks` 的伤害段 —— 同种子 TACKLE 变大且不超过 1.5×；
  负例：EMBER（特殊）数值**逐位相同**。

### 2.9 CHOICE_BAND 的锁招（单打）

* 原作三段：
  * **写**：`Cmd_moveend` 的 `MOVEEND_CHOICE_MOVE` `:4133-4162` ——
    `HITMARKER_OBEYS && holdEffectAtk == CHOICE_BAND && gChosenMove != STRUGGLE &&
    (*choicedMove == MOVE_NONE || MOVE_UNAVAILABLE)` 时写 `gChosenMove`；成功 BATON_PASS
    跳过（`:4149-4153`）；随后若招表里找不到这一招就把记录清掉（`:4155-4161`）。
  * **读**：`CheckMoveLimitations` `src/battle_util.c:397-399` 与菜单
    `TrySetCantSelectMoveBattleScript` `:345-350` —— 记录存在且不是这一招 ⇒ 不可选。
  * **清**：换人 `SwitchInClearSetData` `src/battle_main.c:2426`、濒死
    `FaintClearSetData` `:2490`。
* 端口实现（单打）：
  * 新增 `player_choiced` / `enemy_choiced`（`Option<String>`，构造处初始化）；
  * 写在 `strike_inner` 的"出得了手"闸门之后（`使用了`、非 STRUGGLE、非 BATON_PASS、
    只看第一笔记录），对应 `MOVEEND_CHOICE_MOVE`；
  * 读在 `plan_turn` 的招式决议段（Encore/UPROAR 之后）——端口没有"灰掉不可选"的
    菜单层，所以改成"玩家/AI 的点招被替换成锁定招"；**锁定招不在招表或 PP 为 0 时
    记录自动作废**（`:4155-4161`），STRUGGLE 仍是 STRUGGLE；
  * 清在 `switch_in_clear` 的两支里（换人 = `SwitchInClearSetData`）。
* 单测：`choice_band_boosts_and_locks` 的锁段 —— 玩家 CHIMCHAR…（实际盘面
  SNORLAX[TACKLE,GROWL] 对 MAGIKARP）：第 1 回合用 TACKLE 后 `player_choiced ==
  Some("TACKLE")`；第 2 回合点 GROWL，计划里只有 TACKLE（且没有 GROWL 的出手行）；
  `switch_in_clear(true, false)` 后记录清空。对手侧：
  `the_foes_choice_band_locks_its_ai_pick`（AI 的点招被记录覆盖）。

### 2.10 BRIGHT_POWDER / LAX_INCENSE 的命中率（单+双）

* 原作：`Cmd_accuracycheck` `:1085-1090` —— 取**目标**的 hold effect，若为
  `HOLD_EFFECT_EVASION_UP` 则 `calc = calc * (100 - param) / 100`；参数来自
  `items.json`：BRIGHT_POWDER 10、LAX_INCENSE 5。位置在 COMPOUND_EYES/SAND_VEIL/HUSTLE
  三支**之后**、`Random() % 100 + 1 > calc` 之前。
* 端口：单打 `acc_pct` 计算完特性乘算后补这一支；双打在同一处（`base * abilities::accuracy_percent / 100` 之后）。
* 单测：`evasion_items_shave_the_accuracy`（单）—— 200 种子统计：TACKLE 是 95 命中，
  裸打有基线 miss（实测 10）、LAX_INCENSE 更多（95→90）、BRIGHT_POWDER 再更多（→85），
  三段严格递增；双打同口径见 `weather_rules_in_doubles_hold_their_line` 尾段
  （120 种子，敌人挨的总伤害 hp_sum：裸 ≥ 熏香 > 亮粉的**反序**：`incense > bare`、
  `powder > incense`）。

---

## 3. 单测账

| 门 | M1074 基线 | 本片 | 增量 |
|---|---|---|---|
| `cargo test -p firered-app --lib` | **1604** / 0 failed / 11 ignored | **1615** / 0 failed / 11 ignored | **+11**：`focus_band_is_not_consumed_by_its_save`、`a_weather_move_fails_on_its_own_weather`、`sand_veil_shrugs_off_the_sandstorm`、`solar_beam_is_halved_outside_the_sun`、`evasion_items_shave_the_accuracy`、`choice_band_boosts_and_locks`、`the_foes_choice_band_locks_its_ai_pick`、`the_sleep_berries_clear_the_nightmare`、`kings_rock_needs_the_move_flag`、`weather_ball_retypes_with_the_weather`（单打 10 条）+ `double_battle::tests354::weather_rules_in_doubles_hold_their_line`（双打 1 条） |
| `cargo test -p firered-data --lib` | **325** / 0 failed | **325** / 0 failed | 0（CHOICE_BAND ×1.5 写进 `calc_base_damage_ctx`，由 app 侧单测覆盖） |

改写的旧测：`weatherball_brick_magiccoat` 的天气段（§2.4）——原因见那里；
断言没有放宽（仍是 2 倍区间）。

> 注：作业单写"当前 main app **1605**"，实测 HEAD 的 `cargo test -p firered-app --lib`
> 是 **1604**（`git show HEAD:...battle.rs` 逐文件数 `#[test]` 也是 1628 vs 现在 1639，
> 差 11 = 本片增量）。门控要求"≥1605、只加不减"，**1615 ≥ 1605** 且增量为纯加。

---

## 4. 门控（全实测；报告 `/tmp/m1075/gates/`）

（本节数字由链条与电池实测填：见下方"实测"。）

| 门 | 期望 | 实测 |
|---|---|---|
| app/data 单测 | ≥1605 / ≥325 | **1615 passed / 0 failed / 11 ignored**（52.5 s）、**data 325 / 0**（2.0 s）；见 §3 |
| 内容回归 | 41/41 | **41/41 pass**、exit 0（80.8 s）；`/tmp/m1075/gates/content/report.json` |
| oracle | 79 严格（唯一非零 `battle_transition_trainer` 2 px 老账） | **79/79 pass**、`strict_ok: true`、`calibration_ok: true`（rom/ours 自比 0 px、注入探针 64 px 被抓）、`needs_review: []`（**877.0 s**）；79 张里**只有** `battle_transition_trainer` 非零 = **2 px**（worst_frame **73**，bbox [129,100,207,148]，排除带与 M1069-M1074 同一笔老账）；其余 78 张 0 px |
| 单腿 | `--from m29_game_clear --until m30_sevii_first_trip` PASS | **PASS**：`reached ["m30"]`、2 战、0 白屏、**9.2 s**；终盘 METEORITE×1 / TRI PASS×1 / var 1 / money 38190 |
| 并行门 | 35 段 / 30 里程碑 | **PASS 35/35 段 = 30/30 里程碑**：整趟 **781.6 s**、最慢段 **782.2 s**（`seg28_m27e_seeker8`）、**846 战 / 23 白屏**、`failed: []` |
| 电池 | 22 阶段全 PASS | 见 §4.1 |

**跑法与串行性**：release 二进制（`cargo build --release --features debug-server -p firered-app`）
在改完代码后一次建成（15 s），四条门由一条 nohup 链
`/tmp/m1075/gates/run_chain.sh`（PID **20108**，日志 `chain.log`）**串行**跑：
build(21:01:44) → content(21:01:59 → 21:03:20) → oracle(21:03:20 → 21:17:57) →
单腿(21:17:57 → 21:18:07) → 并行门(21:18:07 → **21:35:46 CHAIN DONE**，全 exit 0)。
链跑完之后才起电池（PID **31306**，日志 `/tmp/m1075/battery-run.log`），全程没有两道重活并发。

### 4.1 电池

`bash scripts/battery.sh --out /tmp/m1075/battery`（nohup，PID **31306**，日志
`/tmp/m1075/battery-run.log`）：**22 阶段全 PASS、总时长 42 分 22 秒、exit 0**
（`FAIL` 一次都没有）。

| 阶段 | 结果 | 耗时 |
|---|---|---|
| app_tests | PASS | 53 s（**1615 passed / 0 failed / 11 ignored**，52.49 s 内核）|
| data_tests | PASS | 2 s（**325 passed**，2.06 s 内核）|
| web_check | PASS | 5 s |
| content | PASS | 81 s（**41/41**）|
| oracle | PASS | 855 s（79 场景严格）|
| playthrough | PASS | 1059 s（**35 段 / 30/30 里程碑、846 战 / 23 白屏、最慢段 781.5 s**）|
| boot / title / menu | PASS | 23 / 67 / 45 s |
| field_move / level_up / dex / evolution | PASS | 281 / 12 / 12 / 22 s |
| coverage / coverage_calibrate / story_text | PASS | 2 / 8 / 0 s |
| pokemon_data / trainers_data / field_moves_table | PASS | 0 / 0 / 0 s |
| move_anim / bgm_audit | PASS | 15 / 0 s |
| blocking | REPORT | 0 s |

电池的 playthrough 与并行门那一趟**逐项相同**（35 段 / 30 里程碑 / 846 战 / 23 白屏，
`first-clear-report.json` 的 `wall_seconds` 781.5 vs 781.6 —— 同一批分段骰子）。


---

## 5. 遗留（未查 / 未修，如实列）

1. **双打未实现的道具**：FOCUS_BAND、QUICK_CLAW、CHOICE_BAND（×1.5 由数据侧共用函数
   覆盖到了，但锁招没有）、LEPPA（PP 果）、睡眠清 NIGHTMARE、以及 WEATHER_BALL 整支。
   双打的 `ItemBattleEffects` 面比单打窄，本片按作业单"单双打都查"的要求**逐条查了**
   这些点、但没有补实现（补的是：两引擎共用的天气四项 —— 其中天气招失败/沙暴 SAND_VEIL/
   SOLAR_BEAM 减半/亮粉命中都是单+双一起，另外 CHOICE_BAND ×1.5 落在两引擎共用的
   `calc_base_damage_ctx` 上，所以双打也吃到了）。
2. **未实现的道具效果**（§1.2 的 I18/I15/I16/I17）：混乱果五种、属性上昇果六种、STARF、
   WHITE_HERB、MENTAL_HERB、ENIGMA BERRY、LUCKY_EGG、AMULET_COIN、SEA_INCENSE(param 5)、
   METAL_POWDER。FRLG 里多数游戏内可得（果树/商店），但**不在本片的"真偏差"口径内**
   —— 它们是"没做"，不是"做错"。
3. **台词层**：FOCUS_BAND 的 ROM 文案是 `{X} hung on using its {ITEM}!`，端口沿用
   "The FOCUS BAND saved it!"；天气招失败的 ROM 文案来自 `gWeatherMoveStringIds`
   （端口打 "But it failed!"，与 ROM 的 `B_MSG_WEATHER_FAILED` 条目同义但不完全同字）。
   按作业单"`B_ANIM_*` 与台词照旧不入"未动。
4. **CHOICE_BAND 的极端叠加**：ROM 里"锁招 + ENCORE 指向别的招"会让全部招式不可选
   → STRUGGLE（`CheckMoveLimitations` 两个 bit 同时置）。端口是"Encore/UPROAR 先、
   锁招后"的覆盖顺序，这种组合下端口用锁定招，原作走 STRUGGLE。这是菜单层缺失带来的
   简化，记为已知差异。
5. **BATON_PASS 的锁**：ROM 只在"成功的 BATON_PASS"上跳过锁，失败时照锁；端口干脆
   不锁 BATON_PASS（少一个"这招失败了吗"的判定）。
6. **WEATHER_BALL 的 `dmgMultiplier` 与 `dynamicMoveType`** 在 ROM 里是脚本级变量，
   还服务 `NATURE_POWER`、`HIDDEN_POWER` 之类；端口各招各写，语义等价但结构不同。
7. **`PURSUIT`/`CURSE` 等"借天气"的边角**没有逐条对（本轮范围外）。
8. 审计只覆盖 `battle.rs` / `double_battle.rs` / `data/battle.rs` 的**战斗内**行为；
   AI 选招层（`battle_ai_script_commands.c`）与野外/树果袋面没进本片。
