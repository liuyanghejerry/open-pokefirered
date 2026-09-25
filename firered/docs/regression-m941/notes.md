# M941 — 换人脚本那段尾巴：主动换人要结撒菱，入场特性要看谁先开口

日期：2026-09-25。M940 的笔记登记了两条"撒菱之外的换人缺口"：**菜单主动换人完全不结撒菱**、
**换人触发入场特性（INTIMIDATE）在单打里没接**。本片把原作那段脚本尾巴
（`Cmd_switchineffects`，`src/battle_script_commands.c:4961-5016`）整条读下来，
发现这两件事其实是**同一段 `if / else`**：

```c
if (!(SIDE_STATUS_SPIKES_DAMAGED) && (SIDE_STATUS_SPIKES) && !TYPE_FLYING && ability != LEVITATE)
{
    ... 按层数结账，gBattlescriptCurrInstr = BattleScript_SpikesOn{Target,Attacker,FaintedBattler};
}
else
{
    ... truant 计数复位 ...
    if (!AbilityBattleEffects(ABILITYEFFECT_ON_SWITCHIN, gActiveBattler, 0, 0, 0)
        && !ItemBattleEffects(ITEMEFFECT_ON_SWITCH_IN, gActiveBattler, FALSE))
    { ... }
}
```

也就是说：**踩到撒菱的那一次换人，入场特性（INTIMIDATE / 天气 / TRACE）不会触发** ——
`if` 分支把脚本换掉并 `BattleScriptPushCursor()`，`else` 里的
`AbilityBattleEffects(ABILITYEFFECT_ON_SWITCHIN)` 根本走不到。这条顺序是本片量出来的第二个结论。

## 1. 主动换人结撒菱（`plan_turn` 的 `pending_switch` 分支）

菜单换人（`HandleAction_Switch`）与 BATON_PASS 都走 `pending_switch`：
`try_switch_with` 把新上场的宝可梦换好、推出 "Go, X!" 之后就直接返回了，撒菱一点没算。
现在按原作顺序补上：

```
Go, X!            ← STRINGID_SWITCHINMON
X is hurt by SPIKES!   ← switchineffects 的账单（层数与公式同 M940 的 spikes_bill）
```

若这一脚把新上场的打到 0，按 `BattleScript_SpikesOnTargetFainted` 的意思当场倒下
（推 `Step::Faint`，再按端口既有的自动补位 `Step::AutoSwitchBackup`；队里没人可补就是败北）。
新测试 `a_voluntary_switch_in_pays_for_the_spikes`：三层撒菱 + 换上 MANKEY → 扣 maxHP/4、
台词排在 "Go, …!" 之后、`party[0]` 与 `player` 的 HP 一致（测试里给对手只留 GROWL，
保证账单是这一回合唯一的伤害）。

## 2. 入场特性：`switchin_lines` 与"踩到撒菱就不触发"

原来的 `switchin_ability_texts` 只管气象与 TRACE（双打侧另有 `entry_intimidate`），
新增 `switchin_lines(is_player)` = 它 + **这一只自己**的 INTIMIDATE
（`{X}'s INTIMIDATE\ncut {Y}'s ATTACK!`，降档检查沿用既有
`apply_intimidate` 的 `target == 0` 条件；**已经在场的那一只不会重放**，那是
`apply_intimidate` 那个双方形态在开场做的事）。

四处换人点改成走它，并且按上面那段 `if / else` 分成两支：

| 位置 | 谁上场 | 处理 |
|---|---|---|
| `plan_turn` 的 `pending_switch` 分支 | 玩家（菜单 / BATON_PASS） | 账单 > 0 → 只打撒菱；否则推入场特性台词 |
| `Battle::try_switch_with` | 同上（`self.message` 那一份） | 保持原样（只放气象/TRACE），真正的台词由分支推进步列表 |
| `plan_turn` 的 ROAR 拖人 | 对手 | 同上两支 |
| `plan_turn` 的训练家补位 | 对手 | 同上两支 |

新测试 `a_voluntary_switch_in_fires_intimidate_unless_spikes_claim_it`：
换上 GROWLITHE（INTIMIDATE）→ 对手攻击降一档且台词在步列表里；同一场景给玩家一侧铺一层
撒菱 → 攻击**不**降、也没有台词。

## 3. 还剩下的（下一片的靶子）

* **`tryfaintmon_spikes` 在补位路径上的级联**：这一脚把新上场的打到 0 时，原作会
  `getexp` → `HandleFaintedMon` 再走一次补位；端口在主动换人那条路径上已经补了
  "倒下 + 自动补位"，但**补位路径**（`Step::AutoSwitchBackup`）仍是"计划时算账、
  显示时重新挑一只"，所以账单与台词可能指向不同的宝可梦（M940 笔记里那条）。
  要修得把"挑哪一只"变成计划时决定、显示时照用。
* `AutoSwitchBackup` 处理器里的入场特性（`battle.rs:5437`）还留在 `switchin_ability_texts`：
  它拿不到 `pokedex`（`apply_step_text` 没有这个参数），所以"踩到撒菱就闭嘴"这条规则
  还没在那里生效。
* `ItemBattleEffects(ITEMEFFECT_ON_SWITCH_IN)`（原作 else 分支里的第二半）没有建模。

## 4. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1404 passed / 0 failed / 10 ignored**（M940 的 1402 + 本片两条） |
| oracle 严格模式 | **70/70 场景 pass**，`strict_ok`/`calibration_ok` 均 true，`needs_review` 空；非零仍是那六张（battle_move_anim 182、summary_flip 26、starter_yesno 20、naming_screen 19、intro_gender 6、save_prompt 2）—— 与 M920～M940 逐项相同 |
| playthrough | **13/13 里程碑**，467 战 / 6 白屏，870.2s（这一轮的 RNG 路径比前几片短） |
| 内容回归 | 37/37 |
| 电池 21 阶段 | **全部 PASS**，36 分 18 秒（证据 `/tmp/m941/battery/`） |
