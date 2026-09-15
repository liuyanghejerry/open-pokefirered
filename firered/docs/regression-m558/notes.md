# M558：双打敌方换人 —— `ShouldSwitch` 的双打分支

M557 报告最后一节列的"仍剩的差距"里的第一条：**双打敌方的换人**。原作
`ShouldSwitch` 的双打读法（同侧两只的 `battlerIn1/battlerIn2`、
`GetMostSuitableMonToSwitchInto` 的随机对手、两只同回合换人的互斥）与
`AI_TrySwitchOrUseItem` 的"先换人、换不了才用道具"顺序，这一轮按
`src/battle_ai_switch_items.c` 逐条接进 `double_battle.rs`。

代码：`firered/crates/firered-app/src/double_battle.rs`（判定链 + 结算相位）、
`firered/crates/firered-app/src/battle.rs`（抽出的共享挑选函数）。单打引擎的
换人与消息措辞**未动**。

---

## 1. 原作的双打分支（测量）

**`ShouldSwitch`（`src/battle_ai_switch_items.c:302-356`）双打与单打不同的只有四处：**

| 行号 | 原作 | 双打读法 |
|---|---|---|
| :308-312 | 门 | 缠绕 `STATUS2_WRAPPED` / 逃脱阻止 `STATUS2_ESCAPE_PREVENTION` / 扎根 `STATUS3_ROOTED` / **对方**（整侧）的 `SHADOW_TAG`·`ARENA_TRAP` |
| :313-315 | `MAGNET_PULL` 的钢判定 | 端口无该场效果，与单打同一处理（跳过） |
| :316-343 | `availableToSwitch` 计数 | `battlerIn1` = 自己，`battlerIn2` = **搭档**（缺席时退化为自己）；排除两只在场者**和两侧已定的换入目标**（`monToSwitchIntoId[battlerIn1/battlerIn2]`） |
| :344-347 | 触发的四条链 | `ShouldSwitchIfPerishSong` → `ShouldSwitchIfWonderGuard`（:39-40 **双打直接 return FALSE**）→ `FindMonThatAbsorbsOpponentsMove` → `ShouldSwitchIfNaturalCure` |
| :349-351 | 否决 | `HasSuperEffectiveMoveAgainstOpponents(FALSE)`（双打覆盖**两只**对手，:200-219）或 `AreStatsRaised`（:223-234，超中性 >3 段） |
| :352-353 | 最后的触发 | `FindMonWithFlagsAndSuperEffective(DOESNT_AFFECT, 2)` 然后 `(NOT_VERY_EFFECTIVE, 3)`（:236-300） |

`:236-300` 里还有一处双打专属：候选进入分支后 `battlerIn1 = gLastHitBy[gActiveBattler]`
（:283）——**反击判定只打"最后命中我的那一只"**，不是整侧。

**`GetMostSuitableMonToSwitchInto`（:428-544）双打分支 :437-448**：
`opposingBattler = Random() & BIT_FLANK`（在玩家左/右里抽一只，缺席翻到另一只），
其余同单打（`ModulateByTypeEffectiveness` 的类型排序 → "必须有超效招，否则作废
重挑" → 全不合格时退化为"谁打对方最疼"）。

**`AI_TrySwitchOrUseItem`（:358-400）**：`if (ShouldSwitch()) … else if (ShouldUseItem()) …`，
即**换人优先于道具**；换人即该 battler 的 `B_ACTION_SWITCH`（`BtlController_EmitTwoReturnValues(1, B_ACTION_SWITCH, 0)`），
用道具才是 `B_ACTION_USE_ITEM`（M557 已接）。

**换人的消息**（`src/battle_message.c`）：`sText_Trainer1WithdrewPkmn`(:410) =
`"{B_TRAINER1_CLASS} {B_TRAINER1_NAME}\nwithdrew {B_BUFF1}!"`、
`sText_Trainer1SentOutPkmn`(:391) = `"… sent\nout {B_OPPONENT_MON1_NAME}!"`
（`STRINGID_RETURNMON`/`STRINGID_SWITCHINMON` 的对手侧行）。

## 2. 端口接线

| 原作 | 端口实现（`double_battle.rs` 行号） |
|---|---|
| `ShouldSwitch` 的门 :308-312 | `enemy_should_switch` :1257 / 门 :1275-1285（`enemy[slot].bound > 0` / `trapped` / `rooted` / `player.iter().any(…)` 读**整侧**特性） |
| `availableToSwitch` :316-343 | `switch_candidates(reserved)` :1246-1252 —— 端口的 `enemy_bench` 就是"队伍减在场两只"，另排除搭档本回合已挑的行 |
| PerishSong :17-30 | `enemy[slot].perish == 1` :1287-1290（端口计时器在归零前的那一格触发，与单打一致） |
| WonderGuard :39-40 | 双打整条跳过（注释点明） |
| `FindMonThatAbsorbsOpponentsMove` :82-144 | `ai_absorb_pick` :1378-1410（`gLastLandedMoves[gActiveBattler]` → `last_hit_move`；火/水/电 → FLASH_FIRE/WATER_ABSORB/VOLT_ABSORB；候选 `Random() & 1`） |
| `ShouldSwitchIfNaturalCure` :146-174 | `ai_natural_cure_pick` :1413-1453 |
| 否决 :349-351 | `ai_has_se_move` :1346-1375（双打两只对手、缺席跳过、`noRng \|\| Random()%10`）+ 共享 `battle::stats_raised` |
| `FindMonWithFlagsAndSuperEffective` :236-300 | `ai_flags_pick` :1456-1488（`last_hit_move` 的相性 == flags，反击对象取 `last_hit_by`） |
| `GetMostSuitableMonToSwitchInto` :437-448 | `pick_switch_in` :1321-1343（`rng.next(2)` 抽玩家一只、缺席翻边）+ 共享 `battle::best_switch_in` |
| `AI_TrySwitchOrUseItem` :358-400 | `resolve_turn` :1856-1875：**换人 → 道具 → 出招**，左只先判，它挑走的行交给右只排除 |
| `B_ACTION_SWITCH` 的落地 | 结算循环 :2023-2053：交换 bench 行（ROM 的队伍顺序不动，所以搭档的行号仍有效）、两条原作消息、`spikes_bill` / `entry_abilities` / `entry_intimidate` / `show_switch_tray`，然后 `continue`（**当回合不出招**） |

**共享**（这一轮从单打方法体里抽出来，单打改为委托，行为不变）：
`battle.rs:1272` `mon_has_se_move`（= `TypeCalc(move, foe) & MOVE_RESULT_SUPER_EFFECTIVE`）、
`battle.rs:1282` `stats_raised`（`AreStatsRaised`）、
`battle.rs:1298` `best_switch_in`（`GetMostSuitableMonToSwitchInto` 全套：类型排序 →
必须有超效招 → 伤害兜底）。

**新字段**：`DoubleBattler::last_hit_move` / `last_hit_by`（:138-139，对应
`gLastLandedMoves[gBattlerTarget]` / `gLastHitBy[gBattlerTarget]`，
`battle_script_commands.c:4261-4281`），在伤害落地处与 `last_hit_type` 一起写（:5072-5075）。

## 3. 与单打的差异 / 已知取舍

1. **消息措辞**：单打换人用的是端口自创的 `"{trainer}, switch out! Come back!\nGo, {mon}!"`
   （`battle.rs:5858-5861`）；双打这一轮改成原作的两行（
   `"COOLTRAINER GEORGE withdrew MEOWTH!"` / `"COOLTRAINER GEORGE sent out ODDISH!"`）。
   单打侧按本轮范围**未动**，两处措辞暂不一致。
2. **`last_hit_move` 只在伤害路径写**：原作 `MOVEEND_MOVEKEYS` 对**任何落地招**
   （含状态招）都写 `gLastLandedMoves`，端口写在 `strike` 里，所以"上一次挨的是
   状态招"时端口仍看得到更早的伤害招（原作会因 `power == 0` 直接返回 FALSE）。
   后果：AI 在这种极少见局面下多一次换人机会。
3. **换人者中途倒下**：若它在自己的换人动作落地前被打倒、`faint_pass` 已补位，
   这条待执行换人仍会执行（玩家侧同一处理）；原作会丢弃被打倒者的动作。与玩家
   侧一起留待后续。
4. **玩家侧手动换人没跑 `entry_abilities`**（天气族/TRACE），敌方这条走了——与
   `faint_pass` 同构；旧账，本轮未动。
5. `MAGNET_PULL` 的钢判定与单打一致跳过（端口无该场效果）。

## 4. 测试映射与"撤销即红"

`double_battle::tests558`（九条，`firered/crates/firered-app/src/double_battle.rs`）：

| 测试 | 覆盖 |
|---|---|
| `a_doomed_foe_switches_into_the_type_preferred_mon` | 灭亡歌链触发换人；`GetMostSuitableMonToSwitchInto` 的类型排序把 PSYDUCK（草打水 20）排在 PIDGEY（草打一般/飞 10→5）前面，且两只都有超效招；两条原作消息 |
| `a_countered_foe_switches_into_its_resist` | `FindMonWithFlagsAndSuperEffective` 的 flags=5 支：BUBBLE 打不动 ODDISH（5），ODDISH 的草招反击水主（20） |
| `the_switching_foe_spends_its_turn` | `B_ACTION_SWITCH` 吃回合：换出的 MEOWTH 与换进的 PIDGEY 都没出手（玩家 HP 满） |
| `the_partner_still_acts_while_its_ally_switches` | 搭档照常出手且打中 |
| `a_foe_with_an_empty_bench_stays` | :342-343：后备空则不换 |
| `the_roots_and_the_trappers_hold_a_foe_in` | :308-312 门：扎根不换、对方侧的 SHADOW_TAG 不换；同一张盘去掉门就换（正反对照） |
| `two_switching_foes_never_claim_the_same_row` | :337-338 搭档已挑的行被排除；两只同回合换人后场上/后备各是两只，不撞行 |
| `the_switch_comes_before_the_item_tray` | :364-399 顺序：残血 + 有 HYPER_POTION + 灭亡歌 → 换人，托盘不动 |
| `a_healthy_foe_keeps_its_mon` | 反向对照：健康、没有落地招、没有计时器 → 不换 |

**撤销即红**（两次都是改完跑 `cargo test -p firered-app tests558`，随后
`git checkout -- firered/crates/firered-app/src/double_battle.rs` 还原，还原后 9/9 绿）：

1. 在 `enemy_should_switch` 顶部插 `return None;`（判定整体撤掉）→ **7 红 2 绿**
   （绿的两条正是反向对照：空后备、健康不换），红的是
   `two_switching_foes_never_claim_the_same_row` / `the_switching_foe_spends_its_turn` /
   `a_countered_foe_switches_into_its_resist` / `the_switch_comes_before_the_item_tray` /
   `a_doomed_foe_switches_into_the_type_preferred_mon` /
   `the_partner_still_acts_while_its_ally_switches` / `the_roots_and_the_trappers_hold_a_foe_in`。
2. 把 `pick_switch_in` 换成 `return Some(cands[0])`（丢掉类型排序与随机对手）→
   只有 `a_doomed_foe_switches_into_the_type_preferred_mon` 红（其余只要求"换了人"，
   仍然通过）——即那条测试钉的正是"换成谁"。

## 5. 仍剩的差距

- **AI 侧**：`AI_CBM_*` 的 -12 分支因 `TypeChart` 把吸收特性折进相性 0 而不可达；
  CLEAR_BODY/WHITE_SMOKE/KEEN_EYE/HYPER_CUTTER 的阻挡；引擎的 IMPRISON 门过宽；
  `if_has_move_with_effect AI_TARGET` 的"招式槽 × 历史槽"配对 quirk；双打 `AI_CBM_*`
  仍按单打分派核对（原作 `AI_DoubleBattle` 在火红是空脚本）。
- **本轮条目**：`MAGNET_PULL` 的钢判定（端口无该场效果）；`last_hit_move` 不含
  状态招（见 §3.2）；换人者中途倒下的丢弃规则（见 §3.3）；玩家侧手动换人缺
  `entry_abilities`（见 §3.4）。
- 双打 AI 的道具/换人现在都会发生，但**双打 AI 不会给自己换人以外的"组合动作"**
  （原作也没有：`AI_TrySwitchOrUseItem` 只处理换人与道具）✓。

## 6. 回归结果

- `cargo test -p firered-app`：**902 通过 / 0 失败**（基线 893 + 9 条 `tests558`）
- `cargo test -p firered-data`：**240 通过 / 0 失败**
- `cargo test -p firered-app --features audio`：**912 通过 / 0 失败**（基线 903 + 9）
- `python3 firered/scripts/visual_oracle.py --output /tmp/m558-vo`：**十九场景保持**
  （18×0px + `summary_flip` 26px 带排除，含 `double_battle` 0px）、校准 3/3，
  `SCENE_EXCLUDE` 未动
- `python3 firered/scripts/content_regression.py --output /tmp/m558-content`：**13/13**
- `python3 firered/scripts/playthrough_frlg.py --output /tmp/m558-play`：**m01–m05 全过**
