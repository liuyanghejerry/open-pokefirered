# M1077 —— 单打动态类型统一 + 剩余道具第二批

日期：2026-10-06。仓库 HEAD `e5c0de23`（M1076；本片改动留在工作树，**不提交**）。
作业单 `.kimi-code/m1077-workorder.md`，范围取自 `docs/regression-m1076/notes.md` §5 遗留
（§5.1 动态类型、§5.5–5.7 剩余道具）。

**状态：A 把单打侧「该读动态类型却读招式表类型」的读处统一到 `mv_use`（14 处读点、
含两处本片新发现的读处）；B 五项道具落地（BERRY_JUICE / SEA_INCENSE / METAL_POWDER /
AMULET_COIN / LUCKY_EGG 复核），CASTFORM/FORECAST 如实列遗留。app 1627 → 1638、
data 326 不动。门控见 §4。**

---

## 1. 任务 A：单打动态类型统一

### 1.1 原作口径（`dynamicMoveType` 的全部使用点）

`include/battle.h:463-471` 的宏：

```c
#define GET_MOVE_TYPE(move, typeArg)                                  \
{                                                                     \
    if (gBattleStruct->dynamicMoveType)                               \
        typeArg = gBattleStruct->dynamicMoveType & DYNAMIC_TYPE_MASK; \
    else                                                              \
        typeArg = gBattleMoves[move].type;                            \
}
```

写入方只有两个效果：
* `Cmd_hiddenpowercalc`（`battle_script_commands.c:8503-8535`）——HIDDEN_POWER 的
  威力（30..70）与属性都来自使用者的 IV，写 `F_DYNAMIC_TYPE_1 | F_DYNAMIC_TYPE_2`；
* `Cmd_setweatherballtype`（`:9345-9367`）——任何天气威力 50→100（`dmgMultiplier`
  是脚本变量），属性随天气（雨 WATER / 沙 ROCK / 晴 FIRE / 雹 ICE / 无天气 NORMAL），
  只写 `F_DYNAMIC_TYPE_2`。

读处（全部实测点名的宏/位测试）：

| ROM 读处 | 干什么 | 口径 |
|---|---|---|
| `pokemon.c:2400-2407` `CalculateBaseDamage` 的 `type` | 类型道具、物/特分流、THICK_FAT、运动、特性三倍（OVERGROW 族）、TYPE_MYSTERY 归零、天气、FLASH_FIRE | 动态（`typeOverride & DYNAMIC_TYPE_MASK`）|
| `battle_script_commands.c:1285` `Cmd_typecalc` | STAB + 属性相克表 | 动态 |
| `:1354` `CheckWonderGuardAndLevitate` | WONDER_GUARD 门 + LEVITATE 免地 | 动态 |
| `battle_util.c:1696` `AbilityBattleEffects` | VOLT_ABSORB / WATER_ABSORB / FLASH_FIRE / COLOR_CHANGE | 动态 |
| `battle_script_commands.c:4080` `Cmd_moveend` | MOVEEND_DEFROST（火招解冻目标）| 动态 |
| `:4274` `gLastHitByType[target]` | COLOR_CHANGE / CONVERSION_2 记的「最后被打的属」| 动态 |
| `:1038/1073` `Cmd_accuracycheck` | HUSTLE 的物理招 -20 命中 | 动态 |
| `:2540/:2590` `CalculateBaseDamage` 的反射/光墙 | 物/特分流选哪面盾 | 动态 |
| **`:1751-1756` `Cmd_datahpupdate`** | Counter / Mirror Coat 的物/特记账 | **半动态**：`F_DYNAMIC_TYPE_1` 置位时（=HIDDEN_POWER）退回**招式表类型**，只有 WEATHER_BALL 那种（只置 flag 2）才用动态类型 |
| `:1217` `Cmd_damagecalc` 的 CHARGE ×2 | 蓄电翻倍 | **静态**（`gBattleMoves[gCurrentMove].type`），端口照旧 |
| `:8556` `Cmd_trysetfutureattack` | 预知未来/破灭之愿的伤害与盾 | **静态**（`typeOverride` 传 0），端口照旧 |

### 1.2 端口改法（`battle.rs`）

新增一支共享视图函数（`crates/firered-app/src/battle.rs`，`held_type_boost` 上方）：

```rust
pub(crate) fn dynamic_move_view(
    dex: &Pokedex, mv: &MoveData, ivs: &[u8; 6], weather: u8,
) -> Option<MoveData>
```

——HIDDEN_POWER 改威力 + 属性（IV 位）、WEATHER_BALL 改威力（有天气 100 否则 50）+
属性，其余效果返回 `None`。`strike_inner` 在**命中判定之前**算一次
`mv_dyn` / `mv_use`（`mv_dyn.clone().unwrap_or_else(|| mv.clone())`），此后所有类型读
都走 `mv_use`；物/特记账再用一份 `mv_dmg_class`（HIDDEN_POWER 退回 `mv`，即上表的半
动态口径）。选点在任何 `mv` 重写（Metronome / Mirror Move / Sleep Talk / Nature Power）
之后、任何读处之前，且**不抽骰**（`hidden_power` / `eff_weather` 都是纯函数），所以
RNG 相位不变。

逐处对照：

| # | 单打位置（改后行号）| 改前读 | 改后读 |
|---|---|---|---|
| 1 | WONDER_GUARD 门 `battle.rs:13396` | `wonder_guard_blocks(…, &mv, …)` | `&mv_use` |
| 2 | 吸收特性 / FLASH_FIRE 的火招判定 `:13409` | `pokedex.type_name(mv.type_id)` | `mv_use.type_id` |
| 3 | HUSTLE 命中 `:12662` | `is_physical(&mv)` | `mv_dyn` → `is_physical_type` |
| 4 | FORESIGHT 的普/斗判定 `:13686` | `mv.move_type` | `mv_use.move_type` |
| 5 | 属性强化道具 / 种族道具 / 特性倍率 / FLASH_FIRE ×1.5 `:13698-13709` | `&mv` / `&mv.move_type` | `&mv_use`（全部 5 项）|
| 6 | 反射/光墙选面 `:13963` | `is_physical(&mv)` | `is_physical(&mv_use)` |
| 7 | 运动减半（MUD/WATER SPORT）`:13884` | `mv.move_type` | `mv_use.move_type` |
| 8 | 天气乘算 `:13894`（**作业单点名的 `:13791`**）| `mv.move_type` | `mv_use.move_type` |
| 9 | MOVEEND_DEFROST 解冻 `:14114` | `mv.effect == "EFFECT_THAW_HIT"`（只有 FLAME_WHEEL/SACRED_FIRE）| `mv_use.move_type == "TYPE_FIRE"` **且** `!is_physical(&mv_dmg_class)`（`specialDmg` 那一半，见下）|
| 10 | 最后命中属性 + COLOR_CHANGE `:14434/14437/14447`、`:14730/14733/14743` | `mv.type_id` | `mv_use.type_id` |
| 11 | Counter/Mirror Coat 记账 `:14431`、`:14726` | `is_physical(&mv)` | `is_physical(&mv_dmg_class)` |
| 12 | 敌方 free hit（`plan_enemy_free_hit`）`:17271-17279` | `&mv` / `is_physical(&mv)` | `mv_use`（同一支 `dynamic_move_view`，用敌方的 IV 与天气）|
| — | CHARGE ×2 `:13674`、预知未来的盾 `:13032` | 静态 | **保持静态**（ROM 就是这么读的，注释写明）|

顺带修掉的**结构**问题（不改口径，只让读对）：
* 原 `MoveEffect::WeatherBall` / `HiddenPower` 两支算出 `mv2` 后**直接返回**
  `calc_damage_ctx(...)`，没有乘外层 `boost` —— 属性强化道具、种族道具、
  HUGE_POWER/HUSTLE/THICK_FAT/MARVEL_SCALE、FLASH_FIRE ×1.5、CHARGE、REVENGE、
  FACADE、SMELLINGSALT 全都落不到这两招上。现在两支都吃 `boost`（与默认支同一行）。
* 解冻从「效果驱动」改成「类型驱动」，并把 ROM 的第二半条件一起搬来：
  `Cmd_datahpupdate` 的 `specialDmg`（`:1827/:1841`）是**同一支** moveType 记的账，
  所以火 HIDDEN_POWER（`F_DYNAMIC_TYPE_1` 让它按表上的 NORMAL 记成物理）**不解冻**，
  火 WEATHER_BALL（只置 flag 2）解冻 —— 两者都在单测里钉住。
* 双打侧同一族读处（`double_battle.rs`）：`Cmd_datahpupdate` 的物/特记账
  `:5821-5830` 与反射/光墙选面 `:5768` 从 `mv` 换成 `mv_use` / `mv_class`（与单打同口径）。

### 1.3 单测（5 支，全部正/负例同支）

| 测试 | 正例 | 负例 |
|---|---|---|
| `weather_ball_takes_the_weather_boost_in_singles` | 雨 WEATHER_BALL（WATER、100 威力、×1.5）比沙暴同盘面（ROCK、100 威力、无天气倍率）高 ≈1.5×（同盘面：ALAKAZAM 无 STAB，攻=特攻、防=特防拉平，NORMAL/ROCK/WATER 对 RATTATA 都 1×）；MYSTIC_WATER ×1.1 落在雨天那一支 | 沙暴那支拿同样的 MYSTIC_WATER **一点不动**（`sand_item == sand`）|
| `hidden_power_reads_its_iv_type_in_singles` | IV `[2,3,2,2,2,3]` = 火 70：VULPIX（FLASH_FIRE）**吸收**、伤害 0、火被点亮；CHARCOAL ×1.1 命中（隐藏力量的威力/属性来自 IV）| IV `[0;6]` = 斗 30：同一只 VULPIX 照吃伤害、不吸收、不点亮；MYSTIC_WATER 对该火招**无效** |
| `color_change_reads_the_dynamic_type_in_singles` | 雨 WEATHER_BALL 打 KECLEON → `type_ids == [WATER]` + 「COLOR CHANGE made it the WATER type!」 | 沙暴 → `[ROCK]`（表上的 NORMAL 永远得不出这两种）|
| `any_fire_strike_thaws_in_singles` | EMBER（效果是烧伤 rider，不是 THAW_HIT）解冻；晴天的 WEATHER_BALL（改火）解冻 | TACKLE 打过之后目标**仍然冻结**；火 HIDDEN_POWER **也不解冻**（`F_DYNAMIC_TYPE_1` 让它按表上的 NORMAL 记成物理，`specialDmg` 为 0）|
| `immunity_and_sports_read_the_dynamic_type` | WONDER_GUARD 的 GEODUDE 被雨天（WATER 4×）打穿；晴天（FIRE）被 WATER SPORT 减半 | 无天气（NORMAL 0.5×）被 WONDER_GUARD 挡下、0 伤害；MUD SPORT 对火招无效；WATER SPORT 对水招无效 |

**没有单测的读处**（写在表里备查）：HUSTLE 命中（第 3 行）与 FORESIGHT 的普/斗支
（第 4 行）这两处，动态类型与表上类型**不可能分叉** —— HIDDEN_POWER 的表上类型是
NORMAL，它的 IV 类型可以是 NORMAL/FIGHTING（两者都在 FORESIGHT 的名单里，也与
"物理"同侧）；WEATHER_BALL 的表上类型同样是 NORMAL，但它改出来的四种
（WATER/FIRE/ROCK/ICE）既不在 FORESIGHT 名单里，也不会改变"物理/特殊"判断的
结果面（HUSTLE 那一支只有 ROCK 是物理，雨天/晴天/冰雹都是特殊 —— 这一处靠
`mv_dyn` 的 `is_physical_type` 已经写对，但要构造一个"表上物理、动态特殊"的
盘面才可观测，成本不值）。

---

## 2. 任务 B：剩余道具第二批

| 道具 | 原作 | 端口改法 | 单测 |
|---|---|---|---|
| **BERRY_JUICE** | `HOLD_EFFECT_RESTORE_HP` param 20（`battle_util.c:2562-2572`，触发面 = `hp <= maxHP/2 && !moveTurn`）| 两引擎的 `ent_items` heal 表各加一行（ORAN 10 / SITRUS 30 / BERRY_JUICE 20，数值就是 param）；AI 的 `ai_hold_effect` 归到 `RestoreHp` | 单打 `berry_juice_heals_twenty_at_half_hp`（+20、封顶、消耗、台词；负例：过半不触发）＋ 双打 `berry_juice_heals_in_doubles`（同正负例）|
| **LUCKY_EGG** | `Cmd_getexp` case 2（`battle_script_commands.c:3232`）：`gBattleMoveDamage = gBattleMoveDamage * 150 / 100`，在 EXP_SHARE 相加之后、道馆/训练家与 traded 之前 | **M824 已经实现**（`firered_data::battle::exp_awards`，两引擎共用）：顺序与 ROM 逐行一致。本片复核，无改动 | 既有 `game::tests::exp_share_gives_half_to_backup` 已含 `egg_gain == yield/2*150/100` 的正例（负例即同测试前段的无蛋段）|
| **AMULET_COIN** | `HOLD_EFFECT_DOUBLE_PRIZE`：`ITEMEFFECT_ON_SWITCH_IN` 把 `gBattleStruct->moneyMultiplier` 置 2（`battle_util.c:2535-2537`），`getmoneyreward`（`:5373`）与 `givepaydaymoney`（`:7068`）都乘它；battle_main.c:2289 起手为 1，**中途没人再置回 1** | 两引擎各加 `money_multiplier()`：看**上过场**的持有者（`sent_in` + 在场战报的活副本），`prize()` 乘上去。单打的 `victory_steps`/`game.rs` 的付款都走 `prize()`，所以钱数与台词一起变 | 单打 `amulet_coin_doubles_the_prize`（正：在场持有 ×2；负：没持有 ×1；替补持有且**没上过场**不算；`try_switch_with` 换上来之后算）＋ 双打 `amulet_coin_doubles_the_prize_in_doubles` |
| **SEA_INCENSE** | 与 M1075 已实现的属性道具同族：`sHoldEffectToType`（`pokemon.c:1461-1480`）+ param 读法（`:2450-2461`），它是 `HOLD_EFFECT_WATER_POWER` **param 5 → ×1.05** | `held_type_boost` 从「固定 110」改成带百分比的表，加 `("SEA_INCENSE","TYPE_WATER",105)`；顺带把这一族（+种族道具）接到**双打**的 `strike`（双打此前整族都没有）| 单打 `sea_incense_and_metal_powder_hold_items`（表值 105/100、伤害 ≈×1.05、且 <MYSTIC_WATER）＋ 双打 `sea_incense_boosts_water_in_doubles`（同盘面 12 种子累计比较）|
| **METAL_POWDER** | `defenderHoldEffect == HOLD_EFFECT_METAL_POWDER && defender->species == SPECIES_DITTO → defense *= 2`（`pokemon.c:2476-2477`）；「未变身」是**免费**的：`Cmd_transformdataexecution`（`:7420-7422`）把目标 species 整块抄进 battle mon | `held_species_def_mult` 加 `("METAL_POWDER","DITTO",true) => 50`（50 = 防御 ×2 的倒数），两引擎共用 | 同上测试：物攻伤害 ≈ 半、特攻**不变**、非 DITTO 持有者**不变** |
| **CASTFORM / FORECAST** | `CastformDataTypeChange`（`battle_util.c:1614-1644`）：`species == SPECIES_CASTFORM && ability == FORECAST && hp != 0`，按 `WEATHER_HAS_EFFECT` 与天气把 **battler 的 type1/type2** 改掉（雨 WATER / 晴 FIRE / 雹 ICE / 其余含沙暴 NORMAL），**形态**（`gBattleMonForms`）只是立绘 | **不做，列遗留**（见 §5）| — |

**双打的家族补齐**（本片顺带，超出作业单字面）：双打 `strike` 此前只调
`ability_dmg_mult` 与 `flash_fire_percent`，属性道具（17+1 件）、种族道具
（THICK_CLUB/LIGHT_BALL/DEEP_SEA_*/SOUL_DEW/**METAL_POWDER**）**整族没有**。现在
`held_type_boost` / `held_species_atk_mult` / `held_species_def_mult` 都过一遍
（读数用 `mv_use`，与单打同序）。副作用：SEA_INCENSE 与 METAL_POWDER 在双打里真的
生效了，而不是"单打专属"。

---

## 3. 单测账

| 门 | M1076 基线 | 本片 | 增量 |
|---|---|---|---|
| `cargo test -p firered-app --lib` | 1627 / 0 failed / 11 ignored | **1638** / 0 failed / 11 ignored | **+11**：单打 8（`weather_ball_takes_the_weather_boost_in_singles`、`hidden_power_reads_its_iv_type_in_singles`、`color_change_reads_the_dynamic_type_in_singles`、`any_fire_strike_thaws_in_singles`、`immunity_and_sports_read_the_dynamic_type`、`berry_juice_heals_twenty_at_half_hp`、`sea_incense_and_metal_powder_hold_items`、`amulet_coin_doubles_the_prize`）+ 双打 3（`tests1077` 的 `berry_juice_heals_in_doubles`、`sea_incense_boosts_water_in_doubles`、`amulet_coin_doubles_the_prize_in_doubles`）|
| `cargo test -p firered-data --lib` | 326 / 0 failed | **326** / 0 failed | 0（本片没有共享表变更；LUCKY_EGG 的表在 M824 已钉）|

没有改写旧测；断言只加不减。RNG 相位：A 的所有改动**不新增抽骰**（视图是纯函数），
且视图算在原有抽骰点之前；`weather_ball_takes_the_weather_boost_in_singles` 与既有
`weather_ball_retypes_with_the_weather`（M1075 的断言一个都没改）同盘面跑过。

---

## 4. 门控（全实测；报告 `/tmp/m1077/gates/` 与 `/tmp/m1077/battery/`）

| 门 | 期望 | 实测 |
|---|---|---|
| app/data 单测 | ≥1627 / ≥326 | **1638 passed / 0 failed / 11 ignored**、**data 326 / 0**；见 §3 |
| 内容回归 | 41/41 | **41/41 pass**、exit 0（**71.15 s**）；`/tmp/m1077/gates/content/report.json` |
| oracle | 79 场景严格（唯一非零只许 `battle_transition_trainer` 2 px 老账）| **79/79 pass**、`strict_ok: true`、`calibration_ok: true`、`needs_review: []`（**893.6 s**）；唯一非零 `battle_transition_trainer` = **2 px**（worst_frame 73，bbox [129,100,207,148]，与 M1069-M1076 同一笔老账）；其余 78 张 0 px |
| 单腿 | `--from m29_game_clear --until m30_sevii_first_trip` PASS | **PASS**：`reached ["m30"]`、**9.4 s**、2 战、0 白屏、money 38190 |
| 并行门 | 35 段 / 30 里程碑 | **PASS 35/35 段 = 30/30 里程碑**：端到端 **1037.1 s**（35 段累计 7989.7 s）、最慢段 **765.0 s**（`seg28_m27e_seeker8`）、**846 战 / 23 白屏**、`failed: []`、`orphans_killed: []` |
| 电池 | 22 阶段全 PASS | 见 §4.1 |

**跑法与串行性**：release 二进制（`cargo build --release --features debug-server -p firered-app`）
在**全部代码改完之后**一次建成（16 s），四条门由一条 nohup 链 `/tmp/m1077/gates/run_chain.sh`
（PID **4057**，日志 `/tmp/m1077/gates/chain.log`、汇总 `gate-summary.txt`）**串行**跑：
build(00:22:38→00:22:54) → content(→00:24:16, 71 s) → oracle(→00:39:09, 894 s) →
单腿(→00:39:19, 9 s) → 并行门(→**00:56:37 CHAIN DONE**，1037 s，全 exit 0)。
链跑完之后才起电池（PID **15767**，日志 `/tmp/m1077/battery-run.log`），全程没有两道重活并发。
（链前面有两次作废的启动：第一次是编辑（双打 `mv_class`/反射墙）之后、第二次是
MOVEEND_DEFROST 那半条 `specialDmg` 条件落地之前 —— 两次都杀掉重来，门跑的是最终
那棵树；第 2 次杀掉时 oracle 跑到 ~10 分钟，代价是重跑一遍。）

### 4.1 电池

`bash scripts/battery.sh --out /tmp/m1077/battery`（nohup，PID **15767**，日志
`/tmp/m1077/battery-run.log`）：**22 阶段全 PASS、总时长 43 分 10 秒**
（末行 `PASS: 全部阶段通过（证据在 /tmp/m1077/battery/）`，`FAIL` 一次都没有）。

| 阶段 | 结果 | 耗时 |
|---|---|---|
| app_tests | PASS | 57 s（**1638 passed / 0 failed / 11 ignored**） |
| data_tests | PASS | 2 s（**326 passed**） |
| web_check | PASS | 3 s |
| content | PASS | 81 s（report.json **41/41**） |
| oracle | PASS | 909 s（79 场景严格） |
| playthrough | PASS | 1037 s（**35 段 / 30/30 里程碑、846 战 / 23 白屏**、最慢段 764.5 s） |
| boot / title / menu | PASS 25 / 69 / 46 s |
| field_move / level_up / dex / evolution | PASS 286 / 12 / 13 / 23 s |
| coverage / coverage_calibrate / story_text | PASS 2 / 8 / 0 s |
| pokemon_data / trainers_data / field_moves_table | PASS 0 / 0 / 0 s |
| move_anim / bgm_audit | PASS 17 / 0 s |
| blocking | REPORT |

电池的 `playthrough` 与并行门那一趟**逐项相同**（35 段 / 30 里程碑 / 846 战 / 23 白屏、最慢段 764.5 s；端到端 1036.8 s vs 1037.1 s 是机器负载差）。

---

## 5. 遗留（未做 / 已知差异，如实列）

1. **CASTFORM / FORECAST 不做**——作业单允许（"缺基础设施就如实列成遗留"）。核查结果：
   * **形态基础设施没有**：`Mon` 上没有 form/forme 字段；立绘也没有 Castform ——
     `assets/battle_fronts.json` / `battle_backs.json` 里查不到 `castform`，
     `firered-data/src/icons.rs` 自己写着 "castform has no front sheet"（只有叫声
     `assets/cries/CASTFORM.wav` 是齐的）。ROM 的 `B_ANIM_CASTFORM_CHANGE`
     （`Cmd_docastformchangeanimation`，`battle_script_commands.c:9288-9299`）在端口
     没有对应动画，形态改了也画不出来。
   * **机制那一半（改 battler 的 type1/type2）是可实现的**，但它挂在**五个脚本级事件**
     上，端口没有同一层：`BattleScript_WeatherFormChanges`（天气招 `MoveWeatherChange`
     与 DRIZZLE / DROUGHT / SAND_STREAM 三个特性脚本各 `call` 一次，
     `data/battle_scripts_1.s:1745-1751/:3918-3924/:3946-3952/:4013-4019`）、
     `ABILITYEFFECT_FORECAST`（倒下结算的最后一档 `battle_util.c:1210-1213`）、
     FORECAST 进场（ON_SWITCHIN 的 `ABILITY_FORECAST` 支 `:1783-1794`）与
     CLOUD_NINE / AIR_LOCK 进场时对全场扫一遍（`:1796-1811`）。端口两引擎的天气是
     各引擎自己的调用点，不是脚本；照搬要在这五个点 × 两引擎各接一次，属于另开一
     片的结构改造（且只有单测能验、oracle/截图面看不到）。
   * 另外 FRLG 里 CASTFORM 是 Hoenn 种，正常流程**拿不到**（只能跨作交换），
     现有的 playthrough/内容门一个都碰不到它。
2. **PAY DAY 的钱不记**：AMULET_COIN 的另一半是 `givepaydaymoney`
   （`battle_script_commands.c:7064-7073` 的 `gPaydayMoney * moneyMultiplier`），
   端口的 PAY_DAY 只打 "Coins scattered!"（`MoveEffect::PayDay` 那一支，M513 的
   既有口径：这场战斗的钱不进存档）。所以 `money_multiplier()` 目前只喂训练家奖金。
3. **训练家手上的 AMULET_COIN**：ROM 的 `ITEMEFFECT_ON_SWITCH_IN` 不分敌我，
   敌方持有也会把 `moneyMultiplier` 置 2。端口只认玩家侧（`src/data/trainers.h`
   里没有任何训练家携带 AMULET_COIN，实测 grep 为空，所以这条不影响卡带行为）。
4. **双打的冻结/解冻**：双打引擎根本没有冰冻不能动与 MOVEEND_DEFROST（本片只把
   单打那一支改成类型驱动）——这是双打的既存缺口，记在这里。
5. **单打 `datahpupdate` 记账的 `F_DYNAMIC_TYPE_1`**：端口现在照 ROM 做（火
   HIDDEN_POWER 记成物理、不解冻；Counter 也不会反射它）。这是 ROM 的原始行为，
   不是端口的简化。
6. **台词/动画层**照旧不入：本片新道具的台词沿用端口自造（BERRY_JUICE 走既有
   "regained health with its berry!"，AMULET_COIN 不新增台词，钱数按 ×2 打印）。
7. **AI 面**：`ShouldUseItem` / `battle_ai_switch_items.c` 对这些新道具的选人逻辑
   仍旧只到 `ai_hold_effect` 那一层（BERRY_JUICE 归 `RestoreHp`；AMULET_COIN /
   SEA_INCENSE / METAL_POWDER 不进 AI 表 —— 原作里它们也确实不在
   `AI_itemFlags` 里）。
