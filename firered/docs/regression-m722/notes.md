# M722 — Daisy 的 TOWN MAP 与按摩交还语料（四个 special + 友谊事件）

Pallet Town 隔壁那家（对手家）的 Daisy 一直是手写的分阶段台词：初见、
"哥哥在 LAB"、送 TOWN MAP、通关后的按摩（连party 菜单都是端口自己的一条
`PartyPick::Grooming` 通道）。她的脚本一直 `runnable: false`，卡在四个 special。

## 一、原作是什么

`data/maps/PalletTown_RivalsHouse/scripts.inc`：

```
.equ RECEIVED_TOWN_MAP, VAR_TEMP_1
…
Daisy::
	lock / faceplayer / famechecker
	goto_if_set FLAG_SYS_GAME_CLEAR, …_GroomMon
	goto_if_eq VAR_TEMP_1, TRUE, …_PleaseGiveMonsRest
	goto_if_eq VAR_MAP_SCENE_PALLET_TOWN_RIVALS_HOUSE, 2, …_ExplainTownMap
	goto_if_eq VAR_MAP_SCENE_PALLET_TOWN_RIVALS_HOUSE, 1, …_GiveTownMap
	goto_if_ge VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB, 1, …_HeardBattledRival
	msgbox …_Text_HiBrothersAtLab / applymovement FaceOriginalDirection / release / end

…_GiveTownMap::                 @ :26-46  msgbox → checkitemspace → 转身 →
	removeobject LOCALID_TOWN_MAP → setvar …_RIVALS_HOUSE, 2 → delay 15 →
	applymovement FacePlayer → delay 12 → giveitem_msg …, ITEM_TOWN_MAP, 1

…_GroomMon::                    @ :42-70  通关后
	goto_if_questlog / QuestLog_CutRecording
	goto_if_lt VAR_MASSAGE_COOLDOWN_STEP_COUNTER, 500, …_RateMonFriendship
	msgbox …_Text_LikeMeToGroomMon MSGBOX_YESNO → msgbox …_Text_GroomWhichOne
	special ChoosePartyMon / waitstate
	goto_if_ge VAR_0x8004, PARTY_SIZE, …_DeclineGrooming
	specialvar VAR_RESULT, GetPartyMonSpecies
	goto_if_eq VAR_RESULT, SPECIES_EGG, …_CantGroomEgg
	msgbox …_LookingNiceInNoTime / fadescreen / playfanfare MUS_HEAL / waitfanfare
	special DaisyMassageServices / fadescreen / special BufferMonNickname
	msgbox …_ThereYouGoAllDone

…_RateMonFriendship::  msgbox …_MayISeeFirstMon
	specialvar VAR_RESULT, GetLeadMonFriendship
	switch VAR_RESULT → 七档台词
```

另外这张地图的 `OnTransition` 在 `VAR_MAP_SCENE_…_RIVALS_HOUSE >= 2` 时
`setvar VAR_TEMP_1, TRUE`（"已经拿到地图了"），于是下次进图她说的是"让宝可梦
休息"那句。

## 二、这一轮做了什么

1. **四个 special**（`game.rs`）：
   - `specialvar GetPartyMonSpecies`（field_specials.c:524-527）：`gPlayerParty[
     VAR_0x8004]` 的种族；蛋回 `SPECIES_EGG` 这个哨兵值 —— 端口给
     `SPECIES_EGG` 定的号是"种族表长度"，`token_value` 同一处解析，所以
     `goto_if_eq VAR_RESULT, SPECIES_EGG` 对蛋成立、对真宝可梦永不成立；
   - `special BufferMonNickname`（:1671-1675）：`gPlayerParty[VAR_0x8004]` 的名字
     写进 `STR_VAR_1`（没昵称就是种族名）；
   - `specialvar GetLeadMonFriendship`（:163-178）：第一只非濒死队员的友谊**档位**
     （0-6），就是她 `switch` 的那个阶梯；
   - `special DaisyMassageServices`（:2075-2079）：`AdjustFriendship(…,
     FRIENDSHIP_EVENT_MASSAGE)` + 冷却清零。
2. **友谊事件**（新 `FriendshipEvent` + `adjust_friendship`，照
   `AdjustFriendship` src/pokemon.c:5440-5505）：按档位取
   `sFriendshipEventDeltas`（按摩是 +3/+3/+3）、SOOTHE BELL 的 ×1.5（向下取整）、
   在"当前区域图区"相遇的 +1。LUXURY BALL 的 +1 需要端口没有的"捕获球种"字段
   （记为缺口）。
3. **冷却改回原作的变量**：删掉端口自己的 `massage_steps`，每一步写
   `VAR_MASSAGE_COOLDOWN_STEP_COUNTER`（`RunMassageCooldownStepCounter`，
   field_specials.c:2067-2072）—— 它是存档变量，所以冷却现在跟着存档走。
4. **删手写**：`run_coord_script`… 之外，玩家交互里的 Daisy 分阶段台词分支、
   `ChoiceAction::GroomAsk`、`daisy_friendship_line`、`grooming_done`、
   `PartyPick::Grooming`（含 battle.rs 的变体）整段删掉；她的
   `special ChoosePartyMon` + `waitstate` 走端口早就有的通用 party-pick 通道。
5. 抽取器 `SPECIALS` 加这四个名字；重生成后 `…_Daisy` 变 runnable
   （对象脚本 1220 → 1221）。

顺带修正一处**旧手写映射的错**：端口原来把友谊 50-99 说成 "It's warming up to
you."，而原作那一档是 "It's not quite familiar with you yet."（warming up 是
100-149，tier 3）。现在按 `GetLeadMonFriendship` 的档位走，测试也断言这一点。

## 三、测试

- `daisy_gives_town_map_after_parcel`：初见 →（研究院那场戏留下的变量 1）→
  整场送礼戏（她转身、`giveitem_msg` 号角）→ 变量 2 → 重进地图后
  `OnTransition` 把她切到"让宝可梦休息"那句；
- `daisy_grooms_a_party_member`：`FLAG_SYS_GAME_CLEAR` + 冷却 500 → YES →
  `ChoosePartyMon` 的 party 页（多按几次 A，页面的载入/淡入会吃掉一次）→
  +3 友谊、冷却归零、`ThereYouGoAllDone` 带昵称 → 冷却内改走评级分支，73 是
  tier 2；
- special 审计表补四个名字。

## 四、电池

- `cargo test -p firered-app --lib`：**1172 通过**、0 失败、5 ignored。
- `cargo test -p firered-data --lib`：**287 通过**。
- content regression：**23/23**。
- playthrough：**11/11 pass**，469 战、8 次白屏
  （`/tmp/pt-m722/first-clear-progress.json`）。
- 抽取器 `--check`：object scripts / local ids 一致。

## 五、还没做的（下一轮候选）

- 同一批"被拒"的脚本还剩三个：华蓝市民宅的徽章讲解员（`ListMenu`/
  `ReturnToListMenu`）、华蓝 4 号的 Wonder News 树果人、华蓝 5 号的果粉商人
  （`DisplayBerryPowderVendorMenu` 一族 special）；
- 战斗**开场**过渡（`GetWildBattleTransition` / `GetTrainerBattleTransition`）；
- 双打的 `trainerslidein` 训练家立绘。
