# M711 — 进场能力的台词：原作那句 + 摆在动作菜单之前

M709 记下的"intimidate 文案还是自造"这一条，这一轮连**显示位置**一起修。

## 一、原作是什么

进场能力（DRIZZLE / DROUGHT / SAND_STREAM / TRACE / INTIMIDATE）的台词由
`BattleScript_DroughtActivates` / `BattleScript_TraceActivates` /
`BattleScript_IntimidateActivates`（data/battle_scripts_1.s:3985-4002 等）
在**动作菜单之前**印出来。Intimidate 的那句是：

```
setstatchanger STAT_ATK, 1, TRUE
…
statbuffchange …                       ← 只有真的降下来才印
printstring STRINGID_PKMNCUTSATTACKWITH
waitmessage
```

`sText_PkmnCutsAttackWith` = `"{B_SCR_ACTIVE_NAME_WITH_PREFIX}'s
{B_SCR_ACTIVE_ABILITY}\ncuts {B_DEF_NAME_WITH_PREFIX}'s ATTACK!"`
（src/battle_message.c:276）——两个名字都带 wild/foe 前缀（M709 那条规则）。

## 二、这一轮做了什么

1. **文案换原作**：`apply_intimidate` 不再拼 "… intimidates the foe!" /
   "The foe's X intimidates!"，改成
   `"{attacker}'s INTIMIDATE\ncut {target}'s ATTACK!"`（内部 `\n` 就是第二行）。
2. **显示位置**：`apply_switchin_abilities` 原来把这几行 `push` 进 `message` ——
   而调用点是 `prompt()` 之后，`message` 前两行就是 "What will / X do?"，
   那几行永远画不出来（帧被 `take(2)` 截掉）。现在它把台词**返回**给调用方，
   由新的 `open_action_menu_or_abilities()` 决定：没有台词就直接开菜单；
   有台词就一页一框地摆在动作菜单**之前**（`intro_ability_lines` +
   `abilities_pending`，A 键翻页，最后一页开菜单）。
3. 野生/训练家两边都走同一条（前缀规则在 `foe_name()` 里）。

## 三、单测

- 新 `the_switch_in_ability_line_is_a_box_before_the_menu`：TAUROS（INTIMIDATE）
  vs 野生 PIDGEY，逐帧按 A 记录 `message` 变化 —— 中间必须出现
  `["TAUROS's INTIMIDATE", "cut Wild PIDGEY's ATTACK!"]` 这一页，且菜单最后才开。
- `intimidate_lowers_enemy_attack` / `trace_copies_the_foe_ability` /
  `entry_weather_abilities_fill_the_field` 只留效果断言（原来断的是"这几行在
  `message` 里"，那正好是这次修掉的行为）。

## 四、电池

- `cargo test -p firered-app --lib`：**1166 通过**、0 失败、5 ignored。
- content regression：**23/23**（报告 `content_report.json`）。
- playthrough：**11/11 pass**，553 战、10 次白屏、`playthrough_report.json`。

## 五、还没做的

- 双打引擎的进场能力台词与 `Foe ` 前缀（`double_battle.rs` 里还是自造句）。
- `CB2_WhiteOut` 的 120 帧黑屏 + `FadeInFromBlack` 真时长。
- 冠军战在 L100 MEWTWO 手下仍会败（M708 记的）——要单独查。
