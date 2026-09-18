# M715 — 战斗自己的收尾淡出 + 回到场地的淡入

白屏系列的最后一处过渡：端口原来是"战斗最后一页 → 直接黑屏（M712 的 120 帧）
→ 醒来语"，中间少了战斗自己那段淡出；打赢时则是"战斗 → 场地"直接切。

## 一、原作是什么

`HandleEndTurn_FinishBattle`（src/battle_main.c:3861-3894）—— 战斗脚本跑完之后：

```c
        BeginFastPaletteFade(3);      // 屏幕在 ~16 帧里淡到黑
        FadeOutMapMusic(5);           // 战斗 BGM 一起淡出
        gBattleMainFunc = FreeResetData_ReturnToOvOrDoEvolutions;
```

之后回调交接：输 → `CB2_WhiteOut`（M712 的 120 帧从这里、从黑开始）；赢 →
`CB2_ReturnToFieldContinueScriptPlayMapMusic`（src/overworld.c:1670-1675）→
`gFieldCallback = FieldCB_ContinueScriptHandleMusic`
（src/field_fadetransition.c:155-161）：

```c
    Overworld_PlaySpecialMapMusic();
    FadeInFromBlack();               // 16 级淡入（BeginNormalPaletteFade(…,16,0,…)）
```

`BeginFastPaletteFade`（src/palette.c:531）是 `deltaY = 2` 的快版，16 帧上下。

## 二、这一轮做了什么

1. `battle_exit_fade`：`b.is_over()` 的第一帧起 `fade_music(5, false)` +
   16 帧把 `fade_level` 从 0 推到 1（黑），期间**不**拆战斗（画面继续画，只是
   盖上一层黑）；数满才走原来的收尾（经验、钱、结果）。
2. `field_fade_in`：非败北的收尾把 `fade_level` 置 1、16 帧降到 0
   （`FieldCB_ContinueScriptHandleMusic` 的 `FadeInFromBlack`）；败北保持黑，
   交给 M712 的黑屏与醒来语（那条自己的 16 帧 hold 就是淡入）。
3. 绘制：把原来的调色板淡出抽成 `apply_palette_fade()`，**战斗画面也走它**
   —— 此前战斗分支是早退的，`fade_level` 对它无效（战斗里的淡出因此一直没画
   出来）。
4. 单测辅助 `finish_turn()`：预算 24 → 80 帧，并且"已经出结果"的战斗不再被
   "菜单相位"提前放行（要等它退场）。

## 三、单测

新 `a_battle_fades_out_before_handing_the_field_back`：一场野生战打完 ——
过程中必须看到 `battle_exit_fade`，然后战斗退场、`field_fade_in = Some(0)`、
`fade_level ≈ 1`（从黑开始），再 16 帧后归零。

## 四、电池

- `cargo test -p firered-app --lib`：**1169 通过**、0 失败、5 ignored。
- content regression：**23/23**（报告 `content_report.json`）。
- playthrough：**11/11 pass**，553 战、10 次白屏、473.8 s
  （报告 `playthrough_report.json`）。

## 五、还没做的

- 战斗**开场**的过渡（`GetWildBattleTransition` / `GetTrainerBattleTransition`
  那些 wipe/swirl 效果）：端口只有野生的两次灰闪（M-早），训练家战直接切。
- `lines.json` 里 178 条日文条目（上游同源，需以 (U) 版 ROM 为源）。
