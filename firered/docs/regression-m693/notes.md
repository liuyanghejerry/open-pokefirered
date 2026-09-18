# M693 — 训练家战的胜利台词搬回**战斗内**

「每场训练家战」都会走到的那段收尾，端口此前是一条**地面 notice**
（"Defeated X! Won ¥N for winning!"）。原作是战斗里自己的三页
（`BattleScript_LocalTrainerBattleWon`，data/battle_scripts_1.s:2912-2921）：

```
printstring STRINGID_PLAYERDEFEATEDTRAINER1   ; "Player defeated\n{TRAINER}!"（battle_message.c:373）
trainerslidein BS_ATTACKER ; waitstate        ; 对手立绘滑入（本轮未做，见下）
printstring STRINGID_TRAINER1LOSETEXT         ; 对手自己的败北台词（宏的 lose_text）
getmoneyreward                                 ; 4 * 最后一只等级 * 职业倍率
printstring STRINGID_PLAYERGOTMONEY            ; "{player} got ¥N\nfor winning!"（:73）
waitmessage B_WAIT_TIME_LONG
```

而**野生战**这三页一页都没有 —— 原作打完直接把地面还给你。

## 改了什么

- `Battle` 新增三个字段：`trainer_money_mult`（职业倍率）、`trainer_defeat_text`
  （宏的 `lose_text` 解析出的正文）、`player_name`；外加 `prize()`（唯一一处
  算钱）与 `victory_steps()`。
- 执行器的 `Step::End` 分支：训练家战、且是**赢**、且还没印过时，把三页
  `ShowTextPage` **插到 End 前面**再走一遍（End 是最后一步，插进去正好在它之前）；
  败北台词经 `GameText::pages()` 拆页，页内多于两行（`\l` 滚动）时按两行一页摊开
  —— 这是端口的简化，记在这里。
- `game.rs`：钱只**入账**（金额取 `battle.prize()`，与台词同一个数），
  不再自己拼 notice；`trainerbattle*` 语句把宏的 `lose_text` 交给战斗。
- 训练家战的开场白（`intro`）与这里的败北台词用的是同一份文本库
  （`assets/text/lines.json`），所以没有新增抽取。

## 测试

- 新增 `a_trainer_win_prints_the_roms_last_words`：打 BROCK，把战斗里的每一页
  记下来，断言依次出现 "Player defeated"、"BROCK!"（类名 + 名字）、
  **"took you for granted"**（`PewterCity_Gym_Text_BrockDefeat`，即宏的 lose_text）
  和 "for winning!"，并且钱确实进了账。
- `trainer_win_pays_money` / `defeated_trainer_does_not_rematch` 两条旧断言
  （地面 notice 里的 "Won ¥"/"Defeated"）按新行为改掉：金额由战斗报出，
  notice 不再重复。

## 留作后续

- `trainerslidein` 的**立绘滑入**（对手在战斗中被击败时滑进画面）还没做：需要
  战斗内再摆一次训练家立绘精灵（开场那次是 `OpponentHandleDrawTrainerPic`）。
- 双打（`double_battle.rs`）的胜利台词走的是它自己那条路（"You defeated …!
  Got ¥N for winning!"），要不要一起换成原作三页，等单打这版稳定后再做。

电池：`firered-app --lib` **1156 通过**（+1）、`firered-data` 285、视觉 oracle
41/41（strict）、content regression 23/23、playthrough 11/11。
