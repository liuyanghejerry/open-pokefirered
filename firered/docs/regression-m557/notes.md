# M557：AI 线收尾 —— CV 全部入口 + 双打敌方道具

M514/M517/M518 记的两条尾巴：`AI_CheckViability` 还有 52 个 `AI_CV_*` 入口没做、
双打敌方不会用道具。这一轮都收掉。

代码：`firered/crates/firered-app/src/battle.rs`（CV 各臂 + 共享的
`should_use_item` / `AiItemContext` / `apply_ai_medicine` / `ai_item_effect_page`）、
`firered/crates/firered-app/src/double_battle.rs`（双打侧的道具相位）。

---

## 1. CV 入口补完（38 → 89）

**测量**：`data/battle_ai_scripts.s:653-776` 的分派表一共引用 **89 个不同的
`AI_CV_*` 入口**（M514 时实现了 38 个）。按训练家招式实测（`assets/trainers.json`
× `assets/pokedex.json`）：**580 个非伤害招槽里，原作有 CV 入口的 512 个现在全部
有实现（88.3%）**；另 68 个槽位的招式在原作里根本没有 CV 入口（撒菱/鬼火/扎根/
充电/贝壳等 11 种效果）。

**本刀补的入口**（脚本行号 = 各 `AI_CV_*` 标签处；判定命令的实现行号见括号里的
文件）：

| 类别 | 入口（脚本行） |
|---|---|
| 命中/闪避 | `AlwaysHit`(:1112)、`Foresight`(:2062) |
| 能力等级 | `PsychUp`(:2212)、`BatonPass`(:2096)、`Haze`(:1311)、`Roar`(:1357)、`Curse`(:1987，幽灵/非幽灵两支)、`DragonDance`(:2753)、`Superpower`(:2522)、`Overheat`(:2719) |
| 条件/状态 | `Protect`(:2014，`get_protect_count` = `battle_ai_script_commands.c:1745-1755` 与 LOCK_ON 穿透)、`Endure`(:2081)、`DestinyBond`(:1910)、`Flail`/`Reversal`(:1930，33/20/8 分档)、`Refresh`(:2658)、`Recycle`(:2562)、`BellyDrum`(:2202)、`Imprison`(:2649)、`Snatch`(:2668，四段)、`MagicCoat`(:2539)、`KnockOff`(:2605)、`FakeOut`(:2374)、`SleepTalk`(:1905)、`Encore`(:1793，含 62 条 `EncouragedMovesToEncore` 白名单 :1811-1874)、`LockOn`(:1898)、`Conversion`(:1373)、`Bide`(:1350) |
| 天气/场地 | `RainDance`(:2159，SWIFT_SWIM 与 RAIN_DISH 两支)、`SunnyDay`(:2184)、`Hail`(:2387)、`MudSport`(:2701)、`WaterSport`(:2735) |
| 攻击类 | `ChargeUpMove`(:2310)、`SemiInvulnerable`(:2324)、`Counter`(:1725)、`MirrorCoat`(:2243)、`Eruption`(:2633)、`Endeavor`(:2615)、`Revenge`(:2581)、`BrickBreak`(:2595)、`VitalThrow`(:1635)、`FocusPunch`(:2413)、`SmellingSalt`(:2438)、`Facade`(:2405)、`SpeedDownFromChance`(:1180)、`Pursuit`(:2139)、`MirrorMove`(:844) |
| 道具/特性 | `Thief`(:1964)、`Trick`(:2448)、`ChangeSelfAbility`(:2486) |

**保留的原作 quirk**（都在代码注释里点明）：

- `Facade`(:2405-2411) 读的是**对方**的异常（注释 :2405 自己承认该读自己）。
- `SemiInvulnerable`(:2329-2331) 的冰雹/沙暴类型表写反（注释 :2329 说明）。
- `Pursuit`(:2139-2141) 的 `if_not_equal 0, End` 让 +1 **只在不是自己第一回合**时
  才可能发生。
- `KnockOff`(:2606-2608) 与 `Imprison`(:2649-2651) 同样在第一回合被
  `is_first_turn_for` 挡住。
- `Counter`/`MirrorCoat` 的 `if_target_not_taunted` 读对方（玩家）的挑拨计时。
- `Curse`/`Haze`/`Roar` 的等级比较用的是 decomp 的 0..12 刻度（中性 = 6），
  所以本端口"0 档"在这几条里等同于「< 7」。

**道具类先决条件是 `holdEffect`**（`Thief`/`Trick`/`Recycle` 三条）：本端口的
`assets/items.json` 只有派生字段（heal/cures/…），没有 ROM 的 `holdEffect`
列，于是这三条需要的值在 `battle.rs` 里列了一张小表
（`AiHoldEffect` + `ai_hold_effect`，源：`src/data/pokemon/item_effects.h` 与
`include/constants/hold_effects.h`），只覆盖这三个脚本会读到的项
（CHESTO/LUM/ORAN/SITRUS/LAX_INCENSE/LEFTOVERS/LIGHT_BALL/THICK_CLUB/
CHOICE_BAND/MACHO_BRACE/五种迷惑果）。

## 2. 双打敌方用道具

**原作流程**（与单打同一支函数）：`OpponentHandleChooseAction`
（`battle_controller_opponent.c:1339-1343`）第一件事就是 `AI_TrySwitchOrUseItem`
（`battle_ai_switch_items.c:358-400`）—— **每个在场 battler 各跑一次**（双打是
两个控制器实例），先判换人、再判道具；用道具即该 battler 的
`B_ACTION_USE_ITEM`，效果在该 battler 的**出手顺位**上由
`HandleAction_UseItem`（`battle_main.c:4150-4227`）跑
`gBattlescriptsForUsingItem`（`data/battle_scripts_2.s:36-42`），其中
`useitemonopponent`（`battle_script_commands.c:6050-6056`）落到
`PokemonUseItemEffects` —— 与玩家同一支例程。

**本端口的双打实现**：

| 环节 | 位置 | 说明 |
|---|---|---|
| 托盘 | `DoubleBattle::trainer_items`（`new_trainer` 里从 roster 的 `.items` 建） | 与单打同型 `TrainerItems`（4 槽 + `itemsNo`，槽用完清零不压缩） |
| 判定 | `pick_enemy_item(slot)` → `battle::should_use_item` | 共享函数：单打/双打各自喂 `AiItemContext`（mon、status、validMons、firstTurn、mist、slots） |
| 决出来的动作 | `item_action(slot, name, kind, flags)` | `Action { is_item: true, item: Some((name, flags)) }` —— 道具名与决策时记下的 `AI_itemFlags` 一起挂上去 |
| 效果 + 页面 | `apply_enemy_item`（在结算循环走到它那一格时调用） | 药系/异常走共享的 `apply_ai_medicine`（= `bag_use::apply_item_to_pokemon`）；X 道具改 `stages`、DIRE_HIT 置 `focus_energy`、GUARD_SPEC 置该侧 `mist = 5`；页面用共享的 `ai_item_effect_page` |

**双打与单打的三处差异**（都记在这里，代码注释也点了）：

1. **判定次数**：单打一次（一个在场 mon），双打每个在场 battler 各一次
   （`resolve_turn` 里对 slot 0/1 各调一次）。
2. **`validMons`**：原作的 `ShouldUseItem` 数的是 `gEnemyParty` 里活着的宝可梦
   （`battle_ai_switch_items.c:568-573`），双打因此是「在场 2 + 后备存活」——
   预算规则（:578）在双打里更早开始跳过靠后的槽位。
3. **消息形状**：双打引擎的消息队列是单行页（`messages: Vec<String>`），所以
   原作的两行页在这里是**两页**（"STARYU's SUPER POTION" 与 "restored health!"
   各一页），单打用 `Step::ShowTextPage` 两行同屏。内容一致、版式不同。

玩家的道具仍是"背包里就生效、行动只占出手顺位"
（`BattleScript_PlayerUseItem` = `moveendcase 15; end`，`data/battle_scripts_2.s:130-132`），
与 M545/M546 一致；敌方的 `item` 字段是这一轮新加的。

## 3. 测试映射与"撤销即红"

| 测试 | 覆盖 |
|---|---|
| `battle::tests::ai_cv_family_two_fixed_scores` | 40 余条新入口的**确定性分支**，逐条钉分数（CV 单独开时中性招 = 100） |
| `battle::tests::ai_cv_family_two_seeded` | 26 条走 `if_random_less_than` 的入口，扫种子断言**分数集合** |
| `double_battle::tests557::a_hurt_foe_drinks_in_doubles` | 残血 foe 喝药：训练家页 + 效果页、槽位清零、血回到 200、当回合不出手 |
| `double_battle::tests557::healthy_foes_keep_their_items` | 健康不喝；中毒喝解药并清异常 |
| `double_battle::tests557::the_budget_rule_and_the_spent_slot_hold_in_doubles` | :578 预算规则在双打的 `validMons` 下成立；空托盘不再有 |
| `double_battle::tests557::the_other_battler_still_acts` | 每个 battler 各判各的（伙伴照常出手） |

**撤销即红**：把新入口里几条的返回值改回 0（`Bide`/`Protect`/`Trick`/`Encore`/
`Snatch`/双打的 `pick_enemy_item` 直接返回 `None`）后重跑，上面 6 条测试分别失败
（CV 两条报"left: 100 right: 98"这类，双打四条报缺消息/托盘没清/对手没掉血）。

## 4. 仍剩的差距

- **双打敌方的换人**：原作 `ShouldSwitch` 的双打分支（同侧两只在场时的
  `battlerIn1/battlerIn2` 与 `GetMostSuitableMonToSwitchInto` 的双打对手选择，
  `battle_ai_switch_items.c:437-448`）仍未接——本端口双打 AI 只会换人？不会：
  `enemy_action` 从不产生 `is_switch`（单打那一套换人链在双打里没跑）。
- **背包页的 `AI_itemType` 复位**：原作每次 `ShouldUseItem` 都会重写
  `AI_itemType[side]`；本端口按需重算，不存状态（行为等价，但调试状态里看不到）。
- **`Trash` 类可达性**：`AI_ITEM_X_STAT`/`AI_ITEM_GUARD_SPECS` 在火红的 742 行
  训练家里没人携带（M548 的测量），双打同样只能靠构造战斗覆盖。
- **CV 的 68 个无入口槽位**照旧（原作就没有）。
- `MultiBoost`（BulkUp/CalmMind/CosmicPower）与 `Tickle` 等仍只在
  CHECK_BAD_MOVE 侧判，CV 分派表里它们走 `AI_CV_DefenseUp`/`SpDefUp` 家族 ✓
  （这一轮已经覆盖）。

## 5. 回归结果

- `cargo test -p firered-app`：**893 通过 / 0 失败**（基线 887 + 6：CV 两条 + 双打四条）
- `cargo test -p firered-data`：**240 通过 / 0 失败**
- `cargo test -p firered-app --features audio`：**901 通过 / 0 失败**（基线 897 + 6）
- `python3 firered/scripts/visual_oracle.py`：**十九场景保持原样**（18×0px +
  `summary_flip` 26px 带排除）、校准 3/3；`SCENE_EXCLUDE` 未动（`/tmp/m557-vo`）
- `python3 firered/scripts/content_regression.py`：**13/13**（`/tmp/m557-content`）
- `python3 firered/scripts/playthrough_frlg.py`：**m01–m05 全过**（`/tmp/m557-play`）
