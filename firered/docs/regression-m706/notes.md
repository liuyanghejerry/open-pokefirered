# M706 — 唤醒脚本接上：`EventScript_AfterWhiteOutHeal` 从引擎起跑

M705 让白屏醒来时印出原作的恢复语，但唤醒脚本本身没接（它只被 C 代码引用，
抽取器收不到）。这一轮给抽取器加了「引擎启动的脚本」一档，把护士的治疗场景
整段跑起来。

## 一、原作是什么

`FieldCB_RushInjuredPokemonToCenter` → `Task_RushInjuredPokemonToCenter`
的最后一步（src/field_screen_effect.c:441）：

```
ScriptContext_SetupScript(EventScript_AfterWhiteOutHeal);
```

`data/scripts/white_out.inc:1-21`：

```
EventScript_AfterWhiteOutHeal::
	lockall
	textcolor NPC_TEXT_COLOR_FEMALE
	msgbox Text_FirstShouldRestoreMonsHealth        ; "First, you should restore your\nPOKéMON to full health."
	call EventScript_PkmnCenterNurse_TakeAndHealPkmn ; 转身 + 治疗动画 + "Thank you for waiting"
	call_if_unset FLAG_DEFEATED_BROCK, EventScript_AfterWhiteOutHealMsgPreBrock   ; …buy some POTIONS…
	call_if_set   FLAG_DEFEATED_BROCK, EventScript_AfterWhiteOutHealMsg           ; We hope you excel!
	applymovement VAR_LAST_TALKED, Movement_Bow
	waitmovement 0
	fadedefaultbgm
	releaseall
	end
```

`VAR_LAST_TALKED` 就是 M705 存下的值班 NPC（护士或妈妈）。

## 二、这一轮做了什么

1. **抽取器**：`extract_object_scripts.py` 多抽一档 `engine` —— 由引擎
   `ScriptContext_SetupScript` 起跑的脚本（种子标签 `EventScript_AfterWhiteOutHeal`，
   独立的一份 `{labels, compiled, runnable, scripts}`）。`assets/scripts/objects.json`
   重生成（纯新增 151 行），这条闭包 `runnable = true`（含被它 `call` 进来的
   `EventScript_PkmnCenterNurse_TakeAndHealPkmn` 与两句分支文案）。
2. **数据层**：`object_scripts` 载入时把 `engine.scripts` 并进同一张查找表
   ——运行时 `ScriptContext_SetupScript` 只认标签，不认它从哪来；对象的
   `objects/compiled/runnable` 计数保持原样。文档注释写清了这一档的来历。
3. **game.rs**：恢复语打完的那一刻起跑 `EventScript_AfterWhiteOutHeal`
   （`start_whiteout_heal_scene`），run 的 owner = 值班 NPC，于是
   `applymovement VAR_LAST_TALKED` 指向护士。
4. **驱动侧**：`frlg.py` 的白屏钩子从"等恢复语"扩成 `settle_whiteout`——
   等 `whiteout_done`，然后像一个玩家那样把护士场景的对话框按完
   （`mode == "dialog"` 时敲 A，脚本跑动画时等帧），直到 `script` 落下。

## 三、单测

- `game::tests::the_whiteout_wake_up_holds_the_field_for_its_message` 增补：
  恢复语结束后 `script_run.label == "EventScript_AfterWhiteOutHeal"`、owner 非空、
  第一个框是 "First, you should restore…"。
- 新 `game::tests::the_wake_up_scene_runs_the_nurses_heal_chain`：整段跑完
  —— 看到治疗动画（`poke_heal`）、"First, you should restore…" 、未过 Brock 的
  "buy some POTIONS"、`releaseall` 把场地还回来、队伍满血；再设
  `FLAG_DEFEATED_BROCK` 跑一遍，收尾语换成 "We hope you excel" 且不再有 POTIONS。

## 四、电池

- `cargo test -p firered-app --lib`：**1162 通过**、0 失败、5 ignored。
- `cargo test -p firered-data`：**285 通过**。
- content regression：**23/23**（报告 `content_report.json`）。
- playthrough：**11/11 pass**，553 战、10 次白屏、`playthrough_report.json`
  —— 每一轮白屏都要把这段护士场景走完（10 次都过）。

## 五、还没做的（下一轮）

- **护士的鞠躬**：`Movement_Bow` = `nurse_joy_bow` + `delay_4` + `step_end`，
  而 `nurse_joy_bow`（`MOVEMENT_ACTION_NURSE_JOY_BOW_DOWN`，
  src/event_object_movement.c:7020-7024；动画 = `sAnim_NurseBow`，
  src/data/object_events/object_event_anims.h:854-859：图 0 停 8 帧 → 图 9
  停 32 帧 → 图 0 停 8 帧，护士的 pic 9 = 端口 sheet 第 3 帧）还在移动执行器的
  不支持名单里，所以 `applymovement VAR_LAST_TALKED, Movement_Bow` 目前是空转。
  下一代补 `Instruction::NurseBow`（`data/movement.rs` 解析 + 帧表 + NPC 姿态）。
- `CB2_WhiteOut` 的 120 帧淡出与 `FadeInFromBlack`（现在折进 16 帧 hold）。
