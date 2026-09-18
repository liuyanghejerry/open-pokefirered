# M708 — 自家白屏醒来走妈妈那段脚本（修 M706 的漏分支）

M706 起跑唤醒脚本时无条件用了护士那条；原作在家里那条路上跑的是**另一段脚本**。
这一轮补上分支，自家白屏不再让妈妈顶着护士的台词。

## 一、原作是什么

`Task_RushInjuredPokemonToCenter`（src/field_screen_effect.c:387-449）在
`state 0` 就把"白屏点是不是自己家那张床"判掉（与 `HEAL_LOCATION_PALLET_TOWN`
那一行逐字段比较），两条路最后各起一段脚本：

```c
case 3:
    if (FieldFadeTransitionBackgroundEffectIsFinished() == TRUE) {
        DestroyTask(taskId);
        ScriptContext_SetupScript(EventScript_AfterWhiteOutHeal);       // :441 中心
    }
    break;
case 6:
    if (FieldFadeTransitionBackgroundEffectIsFinished() == TRUE) {
        DestroyTask(taskId);
        ScriptContext_SetupScript(EventScript_AfterWhiteOutMomHeal);    // :448 自家
    }
    break;
```

`EventScript_AfterWhiteOutMomHeal`（data/scripts/white_out.inc:22-32）：

```
	lockall
	textcolor NPC_TEXT_COLOR_FEMALE
	applymovement LOCALID_MOM, Common_Movement_WalkInPlaceFasterDown
	waitmovement 0
	msgbox Text_HadQuiteAnExperienceTakeRest        ; "MOM: {PLAYER}!\nWelcome home.\p…"
	call EventScript_OutOfCenterPartyHeal           ; fadescreen + MUS_HEAL + waitfanfare
	                                                ;   + special HealPlayerParty + fadescreen
	msgbox Text_MomExplainHPGetPotions              ; "MOM: Oh, good! …"（HP/伤药那段）
	fadedefaultbgm
	releaseall
	end
```

## 二、这一轮做了什么

1. **抽取器**：引擎表多种一个种子 `EventScript_AfterWhiteOutMomHeal`（连同它
   `call` 的 `EventScript_OutOfCenterPartyHeal`，来自 `data/event_scripts.s`）。
   `objects.json` 重生成：`engine.labels` 两条、`compiled/runnable` 都是 2。
2. **game.rs**：`start_whiteout_heal_scene` 按玩家醒来的地图分支 —— 自家
   (`PalletTown_PlayersHouse_1F`) 起 `EventScript_AfterWhiteOutMomHeal`，
   否则起护士那条。owner 仍是 M705 存下的值班 NPC（自家 = `LOCALID_MOM`）。

## 三、单测

`game::tests::a_whiteout_at_home_uses_the_house_tile_and_wording` 扩写：白屏
后 `script_run.label == "EventScript_AfterWhiteOutMomHeal"`，把整段按完，看到
"Welcome home"（`Text_HadQuiteAnExperienceTakeRest`）与 "POTIONS"
（`Text_MomExplainHPGetPotions`），最后 `releaseall` 交回场地。中心那条由
M706 的 `the_wake_up_scene_runs_the_nurses_heal_chain` 继续看着。

## 四、电池

- `cargo test -p firered-app --lib`：**1163 通过**、0 失败、5 ignored。
- `extract_object_scripts.py --check`：一致。
- content regression：**23/23**（报告 `content_report.json`）。
- playthrough：**11/11 pass**，553 战、10 次白屏、422.9 s
  （报告 `playthrough_report.json`）—— 前几轮的"回到自家床上"那条路现在走
  妈妈这段脚本。
- **harness 一处**：`frlg.py` 的 `settle_whiteout` 预算 80 → 300、脚本等待的
  步长 8 → 16。妈妈那段是 7 页对话框（护士那条只有 2 页），80 次"敲 A / 等帧"
  的预算在 `league-endgame-ladder` 那类用例里会被耗光，用例随即卡在
  `wait('control_ready')`——这是 harness 的账，不是端口行为。

## 五、顺手发现的（不在本轮改动里）

复现 `league-endgame-ladder` 时看到的**既有**问题，记在这里：

1. **冠军战会被打败**（L100 MEWTWO！）。真机日志：MEWTWO 一开场就
   "is fast asleep!"（`debug_heal_party` 似乎不清状态），睡着挨了 EXEGGUTOR 几轮
   GIGA_DRAIN，醒来打掉 GYARADOS/CHARIZARD 后被 CHARIZARD 的 THRASH 打倒 ——
   队伍只有一只，于是白屏回家。用例本身只要 `overworld/credits`，所以一直
   "过"；这条得单独立项（debug 治疗是否该清状态 + 冠军战是否真有引擎问题）。
2. **训练家战的对手名印成 "Wild X"**：`battle.rs` 的 `who` 闭包对所有非玩家
   一律 `format!("Wild {}", …)`，而原作按 `HANDLE_NICKNAME_STRING_CASE`
   （src/battle_message.c:1807-1813）在训练家战用 `sText_FoePkmnPrefix` =
   "Foe "、野生战才用 "Wild "。真机日志里是 "Wild GYARADOS | fainted!" /
   "Wild CHARIZARD | SP.DEF fell!"，而冠军是训练家战。

## 六、还没做的（下一轮）

- **场地毒的白屏**（`EventScript_FieldPoison` → `EventScript_FieldWhiteOut`，
  data/scripts/white_out.inc:34-70）：队伍在野外被毒死时，原作先印
  `Text_WhitedOutLostMoney`（"…panicked and lost ¥N…"，钱由
  `OverworldWhiteOutGetMoneyLoss` 格式化）或没钱版 `Text_WhitedOut`，再
  `fadescreen FADE_TO_BLACK` + `SetCB2WhiteOut`；端口现在是静默扣钱直接白屏，
  玩家看不到钱数。另外 `FaintFromFieldPoison` 会把那只的**中毒状态清掉**
  （src/field_poison.c:32-40）、并印 `gText_PkmnFainted3`，端口目前是一条
  自造的 notice（"…Hurry to a POKéMON CENTER!"）。
- `CB2_WhiteOut` 的 120 帧黑屏与 `FadeInFromBlack` 的真时长。
