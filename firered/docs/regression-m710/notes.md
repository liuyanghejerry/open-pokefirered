# M710 — 场地毒的白屏链：`EventScript_FieldPoison` 整段跑原作

M708 笔记里记的那条（队伍在野外被毒死时玩家看不到钱数）这一轮补上：端口不再
"静默扣钱直接白屏"，而是跑原作自己的那四段脚本。

## 一、原作是什么

`field_control_avatar.c:665-668`：一个毒点让某只倒下时
（`UpdatePoisonStepCounter` TRUE）→ `ScriptContext_SetupScript(EventScript_FieldPoison)`。

```
EventScript_FieldPoison::                 (data/scripts/white_out.inc:34-41)
	lockall
	textcolor NPC_TEXT_COLOR_NEUTRAL
	special TryFieldPoisonWhiteOut
	waitstate
	goto_if_eq VAR_RESULT, TRUE, EventScript_FieldWhiteOut
	releaseall
	end

EventScript_FieldWhiteOut::
	checkmoney 1
	goto_if_eq VAR_RESULT, FALSE, EventScript_FieldWhiteOutNoMoney
	goto_if_eq VAR_RESULT, TRUE, EventScript_FieldWhiteOutHasMoney
EventScript_FieldWhiteOutNoMoney::  msgbox Text_WhitedOut            → fade
EventScript_FieldWhiteOutHasMoney:: special OverworldWhiteOutGetMoneyLoss
                                    msgbox Text_WhitedOutLostMoney   → fade
EventScript_FieldWhiteOutFade::     special Script_FadeOutMapMusic
                                    waitstate
                                    fadescreen FADE_TO_BLACK
                                    special SetCB2WhiteOut
                                    waitstate
                                    end
```

- `TryFieldPoisonWhiteOut`（src/field_poison.c:53-84）：逐只查"中毒且被打空"的
  mon → `FaintFromFieldPoison`（:32-40：**清掉中毒状态**、友情 -1）+
  `ShowFieldMessage(gText_PkmnFainted3)`（`"{STR_VAR_1} fainted…"`）→
  最后 `AllMonsFainted()` 写 `VAR_RESULT`。
- `OverworldWhiteOutGetMoneyLoss`（src/overworld.c:271-276）：
  `ComputeWhiteOutMoneyLoss()` 写进 `gStringVar1`，也就是文本里的 `{STR_VAR_1}`。
- `Text_WhitedOutLostMoney` = `"{PLAYER} is out of usable\nPOKéMON!\p{PLAYER}
  panicked and lost ¥{STR_VAR_1}…\p… … … …\p{PLAYER} whited out!$"`，
  没钱版 `Text_WhitedOut` 少掉"钱"那两页。
- `Script_FadeOutMapMusic`（src/field_screen_effect.c:214-227）：
  `Overworld_FadeOutMapMusic` 之后脚本等 `BGMusicStopped()`。
- `SetCB2WhiteOut`：交棒给 `CB2_WhiteOut`，那条回调会 `ScriptContext_Init()`
  （src/overworld.c:1545-1568）——脚本上下文到这儿结束。

## 二、这一轮做了什么

1. **抽取器**：引擎表加种子 `EventScript_FieldPoison`（连同它 goto 的四段），
   `SPECIALS` 加四个名字（下条）。`objects.json` 重生成，engine 三条、
   runnable 3。
2. **四个 special**（`game.rs` 的 `special` 分支）：
   - `TryFieldPoisonWhiteOut`：清中毒 + 友情 -1 + "… fainted…"（这条原作是
     `ShowFieldMessage`，端口仍走它的 notice 横幅，见"还没做的"）+
     `VAR_RESULT = 全员倒下`；
   - `OverworldWhiteOutGetMoneyLoss`：`whiteout_money_loss()` 写
     `script_strings[0]`（就是 `{STR_VAR_1}`）；
   - `SetCB2WhiteOut`：立一个 `pending_cb2_whiteout`，下一帧丢掉脚本上下文
     再白屏（对应 `CB2_WhiteOut` 的 `ScriptContext_Init`）；
   - `Script_FadeOutMapMusic`：`fade_music(8)` + 阻塞 128 帧。
3. **毒点路径**：毒倒下一只就 `start_script_at("EventScript_FieldPoison", …)`，
   不再自己判断白屏/贴自造横幅。
4. **驱动侧**：debug 状态加 `whiteout_pending`（毒链的对话框在**传送之前**，
   白屏计数还没涨），`frlg.py` 的 `st()` 见到 `whiteout` 或 `whiteout_pending`
   都去 `settle_whiteout()` 把框按完。

## 三、单测

- `field_poison_and_whiteout_chain` 重写后半段：毒倒全队后脚本接手
  （`script_run.label == EventScript_FieldPoison`）、`… fainted…` 出现、
  中毒被清、白屏框是原作那两页（`is out of usable` + `panicked and lost ¥N…`）、
  按完才传送、钱按档位扣。
- 新 `a_poison_faint_that_is_not_a_wipe_only_warns`：只倒一只时
  `VAR_RESULT FALSE` → 无白屏、无对话框（脚本同帧跑完）、那只的中毒已清、
  另一只无损。
- `every_whitelisted_special_has_an_implementation` 的 INLINE 表补四个名字。

## 四、电池

- `cargo test -p firered-app --lib`：**1165 通过**、0 失败、5 ignored。
- `extract_object_scripts.py --check`：一致。
- content regression：**23/23**（报告 `content_report.json`）。
- playthrough：**11/11 pass**，553 战、10 次白屏、535.5 s
  （报告 `playthrough_report.json`；m06 的毒白屏会走完整条链）。
- harness 一处：`settle_whiteout` 的循环改用裸 `get_state` —— `st()` 现在既看
  `whiteout` 也看 `whiteout_pending`，在钩子里再调 `st()` 会无限递归
  （第一次跑 playthrough 就是这么炸的：`RecursionError`）。

## 五、还没做的

- `ShowFieldMessage(gText_PkmnFainted3)` 在端口是 notice 横幅，原作是场地对话框
  （要按下才走）。横幅是无输入版，harness 与玩家都不用按键——记在这里。
- `CB2_WhiteOut` 的 120 帧黑屏、`FadeInFromBlack` 的真时长。
- 冠军战在 L100 MEWTWO 手下仍会败那条（M708 记的），本轮没动。
