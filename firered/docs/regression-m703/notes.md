# M703 — 败北的白屏台词（野生 + 训练家两条分支）落地；地面恢复语按原作

这一轮把 M696/M698/M700/M702 反复回退的那份「白屏页」方案重新落地，并且**改正
了 M694 的一个误判**：训练家战失败**不是**一页不印，原作印两串（见下）。

## 一、原作是什么

`gBattleOutcome = B_OUTCOME_LOST` 之后，`HandleEndTurn_BattleLost`
（src/battle_main.c:3777-3796）把脚本设为 `BattleScript_LocalBattleLost`：

```
BattleScript_LocalBattleLost::                                (data/battle_scripts_1.s:2925)
	jumpifbattletype BATTLE_TYPE_TRAINER_TOWER, …
	jumpifbattletype BATTLE_TYPE_EREADER_TRAINER, …
	jumpifhalfword CMP_EQUAL, gTrainerBattleOpponent_A, TRAINER_SECRET_BASE, …
	jumpifbyte CMP_NOT_EQUAL, cMULTISTRING_CHOOSER, 0, BattleScript_RivalBattleLost
BattleScript_LocalBattleLostPrintWhiteOut::
	jumpifbattletype BATTLE_TYPE_TRAINER, BattleScript_LocalBattleLostEnd   ← 训练家走这里
	printstring STRINGID_PLAYERWHITEOUT          ; sText_PlayerWhiteout      (:74)
	waitmessage
	getmoneyreward BattleScript_LocalBattleLostPrintTrainersWinText
	printstring STRINGID_PLAYERWHITEOUT2         ; sText_PlayerPanicked      (:75)
	waitmessage
	goto BattleScript_EReaderOrSecretBaseTrainerEnd      ; end2
BattleScript_LocalBattleLostEnd::
	printstring STRINGID_PLAYERLOSTAGAINSTENEMYTRAINER   ; sText_PlayerWhiteoutAgainstTrainer (:76)
	waitmessage
	getmoneyreward BattleScript_LocalBattleLostPrintTrainersWinText
	printstring STRINGID_PLAYERPAIDPRIZEMONEY     ; sText_PlayerPaidAsPrizeMoney (:77)
	waitmessage
BattleScript_EReaderOrSecretBaseTrainerEnd:: end2
BattleScript_LocalBattleLostPrintTrainersWinText::
	printstring STRINGID_PLAYERWHITEDOUT         ; sText_PlayerWhiteout2     (:78)
	waitmessage
	end2
```

字符串（src/battle_message.c:74-78）：

| id | 文本 |
|---|---|
| `PLAYERWHITEOUT` | `{P} is out of\nusable POKéMON!\p` |
| `PLAYERWHITEOUT2` | `{P} panicked and lost ¥{N}…\p… … … …\p{P} whited out!` |
| `PLAYERLOSTAGAINSTENEMYTRAINER` | `{P} is out of\nusable POKéMON!\pPlayer lost against\n{CLASS} {NAME}!` |
| `PLAYERPAIDPRIZEMONEY` | `{P} paid ¥{N} as the prize\nmoney…\p… … … …\p{P} whited out!` |
| `PLAYERWHITEDOUT` | `{P} whited out!` |

**钱**：`getmoneyreward` 的战败分支只把 `ComputeWhiteOutMoneyLoss()` 写进文本
缓冲（src/battle_script_commands.c:5403），**不扣款**；真正的扣款在地面
`DoWhiteOut` 的 `RemoveMoney(ComputeWhiteOutMoneyLoss())`（src/overworld.c:250-258）。
金额为 0 时 `getmoneyreward` 跳过"钱"那串（:5415-5418），只印 `whited out!`。

**地面**：`CB2_WhiteOut` 淡出 120 帧 → `DoWhiteOut`（扣钱、回复、重置、
`SetWhiteoutRespawnPoint`、`WarpIntoMap`）→ `gFieldCallback =
FieldCB_RushInjuredPokemonToCenter`（:1558）→
`Task_RushInjuredPokemonToCenter`（src/field_screen_effect.c:387-449）：

1. 底部窗口打印 `gText_PlayerScurriedToCenter`（src/strings.c:961）
   `"{P} scurried to a POKéMON CENTER,\nprotecting the exhausted and fainted\nPOKéMON from further harm‥"`
   —— 若白屏点就是**自己家**那张床（与 `HEAL_LOCATION_PALLET_TOWN` 的行逐字段
   相等）则改用 `gText_PlayerScurriedBackHome`（:962）；
2. 转身朝北、淡入；
3. `ScriptContext_SetupScript(EventScript_AfterWhiteOutHeal)`（data/scripts/
   white_out.inc:1-12）：护士的 `Text_FirstShouldRestoreMonsHealth` + 治疗台动画
   + `Text_MonsHealedShouldBuyPotions`（未过 Brock）/`Text_MonsHealed`（过了）+
   `applymovement … Movement_Bow` + `fadedefaultbgm`。

## 二、这一轮做了什么

1. **公式搬进 `firered_data::battle::whiteout_money_loss(top_level, badge_count,
   money)`**（+ 公开 `WHITEOUT_LOSS_MULT`）：战斗内那两串引用的数字与地面
   `DoWhiteOut` 的扣款从此同一处（`game.rs::whiteout_money_loss` 改为调用它）。
2. `Battle` 新增 `player_money` / `badge_count`（`stamp_battle_loss_context`
   在四个构造点冻结：塔单打、普通训练家、野生、游走兽）、`loss_amount()`、
   `loss_steps()`、`printed_loss_pages()`；`Step::End(Lost)` 像胜利那样把页
   `splice` 到 End 之前（野生 4 页 / 训练家 5 页 / 钱为 0 时少两页）。
3. 野生战以前**没有 `player_name`**（这四页会印出空名）——`stamp_battle_loss_context`
   一并补上。
4. 地面 `whiteout()` 的自造句 `"You whited out!\nDropped ¥N while scurrying back..."`
   换成原作的两句恢复语（按白屏点选中心/自家版本）；`draw_notice` 的横幅改成
   按行数长高，不再把三行文字画到 14px 的条里。
5. 顺带：游走兽战斗原来**没有徽章加成**（`b.badges` 没设），补上。
6. 战斗 json 增 `move_count`（出战那只自己的招式数）——M702 的 harness 修复
   （`frlg.py` / `playthrough_frlg.py` 现读 `move_count`）此前一直走
   `or len(party[0].moves)` 的后备，换人换上来的短招式表仍会踩坑。
7. **早期对手战的分支**：`HandleEndTurn_BattleLost` 给对手战设的是
   `MULTISTRING_CHOOSER`（src/battle_main.c:3786-3792），1（教学战，打完回血）
   走 `BattleScript_RivalBattleLost` —— 印完对手的胜利台词就 `end2`，**没有**
   白屏页；2 才落回白屏页。`Battle.loss_multistring` 由
   `trainerbattle_earlyrival` 的 flags 位 0（`RIVAL_BATTLE_HEAL_AFTER`）决定，
   1 时不插页（对手胜利台词端口还没有，见下）。

## 三、单测

`battle::tests::a_loss_prints_the_roms_whiteout_pages`：野生四页逐页断言
（`RED panicked and lost ¥96…`，12 级 × 4 × 2 徽章 0）、页插到 End 前只插一次、
钱为 0 时只剩「out of / whited out」两页、训练家五页含
`Player lost against / LEADER BROCK!` 与 `RED paid ¥96 as the prize / money…`。
M694 的 `the_battle_end_prints_the_roms_own_last_box` 保留（野生胜利不印、
逃跑印 `Got away safely!`），其"训练家败不印"的旧分支已删。

## 四、电池（本次全部通过）

- `cargo test -p firered-app --lib`：**1159 通过**、0 失败、5 ignored（M694 的
  收尾测试保留并改写到 M703 的口径，新增
  `a_loss_prints_the_roms_whiteout_pages`）。
- `cargo test -p firered-data`：**285 通过**。
- `assets/golden/sight.jsonl` 重生成（12 条战斗帧各多一个 `move_count`，
  内容 diff 只有这一处）；`smoke.jsonl` 无变化。
- content regression：**23/23**（报告 `content_report.json`）。
- playthrough：**11/11 pass**，553 战、10 次白屏、467.4 s（报告
  `playthrough_report.json`，`engine_commit` 记的是运行时的 HEAD
  `de3ce0e`，树上有本轮的未提交改动）——同一份代码在前一版（未含
  `loss_multistring`）连跑两次也是 11/11（491.5 s / 491.8 s）。
  **这是白屏页功能第一次通过 playthrough**（M696/M698/M700/M702 四次都断在
  harness 的寻路/资源上：先是 `no path`，后是 m10 的球用完）。

## 五、还没做的（下一轮候选）

- **对手战的胜利台词**（`STRINGID_TRAINER1WINTEXT` = `{B_TRAINER1_WIN_TEXT}`，
  `GetTrainerWonSpeech()`）：端口根本没有"训练家赢了你"的台词表，
  `BattleScript_RivalBattleLost` 的第一串因此缺席；教学战现在印空白而不是印
  错页。
- **地面的护士治疗场景**（`EventScript_AfterWhiteOutHeal`）：端口现在直接
  `heal_party()` + 横幅，没有那三行原文的对话框、没有护士治疗动画、没有
  `Text_MonsHealedShouldBuyPotions`/`Text_MonsHealed` 的分支。
- **双打的收尾台词**：`double_battle.rs` 的胜负仍是自造句
  （`You defeated X!` / `You have no more POKéMON that can fight!`），
  没有 M693 的胜利三页、也没有 M703 的败北页 —— 两个引擎该共用同一份台词表。
- **白屏的 120 帧淡出**与 `FieldCB_RushInjuredPokemonToCenter` 的
  `palette_bg_faded_fill_black` 时序。
