# M709 — 训练家战的对手名：`Foe ` 而不是 `Wild `

M708 复查 `league-endgame-ladder` 时，真机日志里冒出 `Wild GYARADOS | fainted!`、
`Wild CHARIZARD | SP.DEF fell!` —— 那是**冠军战**（训练家战）。原因在
`battle.rs` 的 `who` 闭包：所有"非玩家"一律 `format!("Wild {}", …)`。

## 一、原作是什么

`HANDLE_NICKNAME_STRING_CASE`（src/battle_message.c:1807-1813）：对手一侧的名字
带前缀，**训练家战用 `sText_FoePkmnPrefix` = "Foe "，其余用
`sText_WildPkmnPrefix` = "Wild "**（:413-414）。带这个前缀的占位符是
`{B_ATK_NAME_WITH_PREFIX}` / `{B_DEF_NAME_WITH_PREFIX}` / `{B_EFF_NAME_WITH_PREFIX}`
等，覆盖了：

- `sText_AttackerUsedX` = `"{B_ATK_NAME_WITH_PREFIX} used\n{B_BUFF2}"`（:421，出招）
- `sText_AttackMissed` = `"{B_ATK_NAME_WITH_PREFIX}'s\nattack missed!"`（:65）
- `sText_ItDoesntAffect` = `"It doesn't affect\n{B_DEF_NAME_WITH_PREFIX}…"`（:70）
- 倒下、能力变化、异常状态等一切带 `…_NAME_WITH_PREFIX` 的句子。

## 二、这一轮做了什么

1. `Battle::foe_name()`：按 `is_trainer` 给出 `Foe X` / `Wild X`
   （原作 `HANDLE_NICKNAME_STRING_CASE` 的规则），`who` 闭包改用它。
2. 出招那一支自己拼名字（`sText_AttackerUsedX`），也改成 `foe_name()`——
   原先训练家战的 "X used" 也是无前缀，真机上是 `Foe GEODUDE used`。
3. 野生战完全不变（`Wild RATTATA used` / `Wild RATTATA appeared!`）。

## 三、单测

`battle::tests::the_foes_name_wears_the_rom_prefix`：野生战的 `foe_name()` 是
`Wild RATTATA`、训练家战是 `Foe GEODUDE`；用同一发 `Step::Attack` 走
`apply_step_text`，框里第一行分别是 `Wild RATTATA used` / `Foe GEODUDE used`。

## 四、电池

- `cargo test -p firered-app --lib`：**1164 通过**、0 失败、5 ignored。
- content regression：**23/23**（报告 `content_report.json`）。
- playthrough：**11/11 pass**，553 战、10 次白屏、`playthrough_report.json`。

## 五、还没做的

- `apply_intimidate` 那两句仍是自造（"… intimidates the foe!" /
  "The foe's X intimidates!"），原作是
  `sText_PkmnCutsAttackWith` = `"{B_SCR_ACTIVE_NAME_WITH_PREFIX}'s
  {B_SCR_ACTIVE_ABILITY}\ncuts {B_DEF_NAME_WITH_PREFIX}'s ATTACK!"`
  （src/battle_message.c:276）——两行的句子，端口要按"两行一格"的方式塞进战斗框。
- 双打引擎的对手名还没有前缀概念（`double_battle.rs` 里没有 "Wild "）。
- M708 记下的两条：冠军战在 L100 MEWTWO 手下仍会败（`debug_heal_party` 似乎
  不清状态）、`CB2_WhiteOut` 的 120 帧黑屏时序。
