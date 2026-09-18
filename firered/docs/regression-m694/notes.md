# M694 — 战斗收尾的台词：删掉端口自造的那两句

M693 把训练家战的胜利台词搬回战斗内之后，收尾那一步只剩端口**自造**的两句：

```rust
BattleOutcome::Won  => vec!["You won the", "battle!"],
BattleOutcome::Ran  => vec!["Got away", "safely!"],
BattleOutcome::Lost => vec!["You have no", "POKéMON left!"],
```

对照原作（`Step::End` 这一步在原作里其实就是各条 battle script 的收尾）：

| 情形 | 原作 | 依据 |
|---|---|---|
| **野生**胜利 | **什么都不印** —— faint 路径跑完经验脚本就 `end2`，直接回地面 | `BattleScript_FaintEnemy` 一族；`sText_…` 里也没有 "won the battle" 这种串 |
| 训练家胜利 | 三页（M693 已实现：`victory_steps`） | data/battle_scripts_1.s:2912-2921 |
| 逃跑 | `sText_GotAwaySafely` = "Got away safely!" | src/battle_message.c:320 |
| **训练家**战失败 | **什么都不印**（`jumpifbattletype BATTLE_TYPE_TRAINER, …LocalBattleLostEnd`），白屏是地面的事 | data/battle_scripts_1.s:2930-2931 |
| 野生战失败 | `sText_PlayerWhiteout` = "{PLAYER} is out of\nusable POKéMON!" | src/battle_message.c:74 |

现在四条按上表：胜利不再有那句 "You won the battle!"，训练家战失败也没有
"no POKéMON left!"（这句原作只在**野生**失败时印，而且措辞不同）。

## 测试

`battle::tests::the_battle_end_prints_the_roms_own_last_box`：四个 `Step::End`
直接喂给执行器，断言野生胜利**空消息**、逃跑是 "Got away safely!"、
野生失败是 "{player} is out of / usable POKéMON!"、训练家失败也是空。
既有的 `a_trainer_win_prints_the_roms_last_words`（M693）继续覆盖训练家胜利。

## 留作后续

- 野生胜利原作的**经验脚本**（`X gained N EXP. Points!` + 经验条 + 升级）端口还是
  战后静默结算 —— 这是「每场战斗」里最大的一块，单独一轮做。
- 野生战失败原作的第二页/第三页（`sText_PlayerPanicked`：扣钱的 "…paid ¥N as the
  prize money…" + "…whited out!"）也没印，端口走的是地面 whiteout。

电池：`firered-app --lib` **1157 通过**（+1）、`firered-data` 285、视觉 oracle
41/41（strict）、content regression 23/23、playthrough 11/11。
