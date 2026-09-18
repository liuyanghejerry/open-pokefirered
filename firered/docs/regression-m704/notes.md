# M704 — 早期对手战的胜利台词（`sTrainerVictorySpeech`）与文本占位符展开

M703 在 `BattleScript_RivalBattleLost` 的第一串上留了个洞：端口没有"训练家赢了
你"的台词表。这一轮把它补上，顺带修掉战斗台词里的 `{RIVAL}` / `{PLAYER}`。

## 一、原作是什么

`trainerbattle TRAINER_BATTLE_EARLY_RIVAL, …, pointer1, pointer2`
（asm/macros/event.inc:731-733，宏 `trainerbattle_earlyrival`，
:777-779）：pointer1 = 对手的**败北**台词（玩家赢时印），pointer2 = **胜利**
台词（玩家输时印）。参数表 `sEarlyRivalBattleParams`（src/battle_setup.c:
155-166）把它装进 `sTrainerVictorySpeech`；**只有**这个战斗模式装载它，其它
参数表（:168 起）都是 `TRAINER_PARAM_CLEAR_VAL_32BIT`。

玩家输给对手时的脚本 `BattleScript_RivalBattleLost`
（data/battle_scripts_1.s:2949-2962）：

```
BattleScript_RivalBattleLost::
	jumpifhasnohp BS_ATTACKER, BattleScript_RivalBattleLostSkipMonRecall
	printstring STRINGID_TRAINER1MON1COMEBACK      ; "{trainer}: {foe mon}, come back!"  (battle_message.c:48)
	waitmessage
	returnatktoball
	waitstate
BattleScript_RivalBattleLostSkipMonRecall::
	trainerslidein BS_ATTACKER
	waitstate
	printstring STRINGID_TRAINER1WINTEXT           ; "{B_TRAINER1_WIN_TEXT}" (= sTrainerVictorySpeech)  (:49)
	jumpifbyte CMP_EQUAL, cMULTISTRING_CHOOSER, 2, BattleScript_LocalBattleLostPrintWhiteOut
	end2
```

- `HandleEndTurn_BattleLost`（src/battle_main.c:3786-3792）在对手战时把
  `gBattlerAttacker` 指向**对手**，所以 `jumpifhasnohp BS_ATTACKER` 问的是
  "赢家自己也倒了吗"——倒了就不念召回那句。
- `MULTISTRING_CHOOSER` 1（`RIVAL_BATTLE_HEAL_AFTER`）→ `end2`，**没有**白屏页；
  2 → 落回 `BattleScript_LocalBattleLostPrintWhiteOut`（M703 已实现）。
- 最早的两场对手战：Oak 研究所（`RIVAL_BATTLE_TUTORIAL` = 3 → CHOOSER 1）与
  22 号路（flags 0 → CHOOSER 2），两句台词都是
  `PalletTown_ProfessorOaksLab_Text_RivalDefeat` / `Text_RivalVictory`
  （data/maps/PalletTown_ProfessorOaksLab/scripts.inc:333、Route22/scripts.inc:61）。

`{B_TRAINER1_NAME}`（battle_message.c:2050-2085）是**不带职业前缀**的名字；对手系
职业（RIVAL_EARLY / RIVAL_LATE / CHAMPION）用的是存档里的对手名
（`PLACEHOLDER_ID_RIVAL`）。

## 二、这一轮做了什么

1. `Battle` 新增 `trainer_win_text`（= `sTrainerVictorySpeech`）与
   `trainer_name_only`（= `{B_TRAINER1_NAME}`）；`game.rs` 的
   `trainerbattle_earlyrival` 把宏的第 3、4 个参数读进
   `pending_defeat_text` / `pending_victory_text`，构造战斗时交给 Battle。
   `trainer_display` 拆出 `trainer_name_only`（对手名/存档对手名），
   显示名仍是 `{class} {name}`。
2. `loss_steps()` 分流：CHOOSER≠0 走新的 `rival_loss_steps()`——召回页
   （赢家还有血时）→ 胜利台词页 → 仅 CHOOSER 2 追加白屏页；CHOOSER 0 仍是
   M703 的 `whiteout_pages()`。`Step::End(Lost)` 的对战分支顺手把
   `win_slide` 打开（`trainerslidein BS_ATTACKER`，M695 的立绘滑回）。
3. **文本占位符**：`pending_defeat_text` / `pending_victory_text` 现在过
   `expand_text`（`{PLAYER}` / `{RIVAL}` / `{STR_VAR_n}`）。原作在**打印时**
   展开（`StringExpandPlaceholders`），端口在交棒时展开——此前战斗页会把
   `{RIVAL}` 原样画出来（真机帧上是 `: Yeah!`，缺了名字）。
4. `victory_steps` 的页切分抽成共用的 `text_pages()`（`GameText` 已按 `\p` /
   `\n` / `\l` 断行，直接两行一组），胜负两条路径同一套。
5. 队伍为空时 `start_trainer_battle` 的早退**清掉**两个待用台词，避免泄漏到
   下一场战斗。

## 三、单测

- `battle::tests::a_loss_prints_the_roms_whiteout_pages` 增补：对手战 CHOOSER 1
  的页 = `BLUE: SQUIRTLE, come back!` + `BLUE: Yeah!` / `Am I great or what?`；
  赢家自己倒下时**不**念召回；CHOOSER 2 = 上面两页 + 五页白屏。
- `game::tests::early_rival_battles_skip_the_intro_and_answer_a_boolean` 增补：
  两句台词都进战斗、`{RIVAL}` 展开成存档的对手名、`trainer_name_only` = `BLUE`、
  `loss_multistring` = 1，并在真实帧循环里看到召回页（把对手血量垫高，
  否则它的 STRUGGLE 反伤会把自己打倒、正好走 `jumpifhasnohp` 的跳过分支）。

## 五、电池

- `cargo test -p firered-app --lib`：**1159 通过**、0 失败、5 ignored。
- content regression：**23/23**（报告 `content_report.json`）。
- playthrough：**11/11 pass**，553 战、10 次白屏、491.5 s（报告
  `playthrough_report.json`，`engine_commit` 记运行时 HEAD `c8373dc`，树上有
  本轮未提交改动）。早期对手战在 m02 打过，两条路径（赢/输）都跑到。

## 六、还没做的

- 双打与 Trainer Tower 的收尾台词（`BattleScript_BattleTowerLost` 同样印
  `STRINGID_TRAINER1WINTEXT`，双打还多一串 `TRAINER2WINTEXT`）。
- 普通训练家失败**没有**胜利台词（原作 `BattleScript_LocalBattleLostEnd`
  确实不印），这条不用补。
- `assets/text/lines.json` 里仍有 178 条**日文**条目（`CeruleanCity_Text_RivalVictory`
  等；参考仓库那几行本身就是日文原文 + 英文注释），端口照抄。等哪天要清账，
  该以 (U) 版 ROM 的英文字节为准。
