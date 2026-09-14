# M502 — 浆果袋的 A 菜单（USE / GIVE / TOSS / EXIT）与投弃链

M501 把袋子屏本体的列表与说明做完了，记档里的头号缺口是"A 菜单与 TOSS / GIVE"。
这轮照 `src/berry_pouch.c` 的上下文菜单与投弃链补齐。

## 原作

```
Task_BerryPouchMain（列表）--A--> sBerryPouchContextMenuTasks[sStaticCnt.type] = Task_NormalContextMenu
CreateNormalContextMenu:
    sContextMenuOptions = sOptions_UseGiveTossExit = {USE, GIVE, TOSS, EXIT}（四项）
    菜单窗口 = GetOrCreateVariableWindow(4 + 9 = 13)，"…is selected." = GetOrCreateVariableWindow(6)
    AddItemMenuActionTextPrinters(…, FONT_NORMAL, ▲宽 8, top 2, …, 行高 16, 4, sContextMenuActions, 选项表)
    Menu_InitCursor(…, 0, 2, 16, 4, 0)
Task_NormalContextMenu_HandleInput: Menu_ProcessInputNoWrapAround（不环绕），B = EXIT 那一项
  USE  -> Task_BerryPouch_Use   （M501 已做：FieldUseFunc_Medicine -> 队伍页）
  GIVE -> Task_BerryPouch_Give  （空队印 gText_ThereIsNoPokemon，否则 CB2_ChooseMonToGiveItem）
  TOSS -> Task_BerryPouch_Toss
  EXIT -> Task_BerryPouch_Exit  （收窗口、把列表放回来）
Task_BerryPouch_Toss: 数量 == 1 -> 直接 Task_AskTossMultiple；否则
    InitTossQuantitySelectUI(gText_TossOutHowManyStrVar1s) + CreateScrollIndicatorArrows_TossQuantity
Task_Toss_SelectMultiple: AdjustQuantityAccordingToDPadInput(&data[8], data[2])
    （上 +1 越过上限回 1 / 下 -1 到 0 回上限 / 右 +10 截到上限 / 左 -10 截到 1）
    A -> Task_AskTossMultiple("Throw away {N} of this item?" + 窗口 3 的 YES/NO)
    B -> 回列表
Task_TossYes: "Threw away {N} {row}(s)." -> Task_WaitButtonThenTossBerries
Task_WaitButtonThenTossBerries: A/B -> RemoveBagItem(item, N)、重排口袋、重建列表、光标收边
```

窗口几何（`sWindowTemplates_Variable`，全部 BG2 / 优先级 0）：

| 索引 | 用途 | 内容矩形 | 边框 |
|---|---|---|---|
| 13 | 四项菜单 | (176,88) 56x64 | 玩家框（type 1，`0x001`/调色板 14） |
| 6 | "«row» is selected." | (48,120) 112x32 | 标准框（`0x00A`/12） |
| 7 | "Throw away {N} of this item?" | (48,120) 120x32 | 标准框 |
| 8 | "Toss out how many «row»(s)?" | (48,120) 128x32 | 标准框 |
| 9 | "Threw away {N} «row»(s)." | (48,120) 184x32 | 标准框 |
| 0 | `×NNN` 数量条 | (192,120) 40x32 | 玩家框 |
| 3 | TOSS 的 YES/NO | (184,120) 48x32 | 玩家框 |

文字都是 `BerryPouchPrint(…, 0, 2, 字距 1, 行距 2, …, colorIdx 1)`（`sTextColors[1]` = {0,2,3}）。
投弃数量条的箭头是 `AddScrollIndicatorArrowPairParameterized(2, 212, 120, 152, 2, …)`
→ 图案 (204,112)/(204,144)。

**文案里的 `{STR_VAR_1}` 是整条列表行**（`CopySelectedListMenuItemName` 复制的是
`sListMenuStrbuf` 里那串 `{FONT_SMALL}{NO}{CLEAR 0x01}NN {FONT_NORMAL}名字`），
所以句子中间会出现小字的 "No.NN"；只有 "Throw away {N} of this item?" 用的是数量
`{STR_VAR_2}`，不带行名。本端口照这个拼：`PouchMessage` 的每一行是一串
`PouchPiece::{Text,Label}`。

## 本端口

- `berry_pouch.rs`：`VARIABLE_WINDOWS`（`sWindowTemplates_Variable` 的 14 条）、
  `draw_variable_window`（索引 2/6/7/8/9 用标准框，其余用玩家框）、
  `draw_menu`（四项 + ▶）、`draw_message`（`PouchPiece` 逐段推进笔位）、数量条 + 箭头、YES/NO；
- `battle.rs`：把两副窗框抽成公共件 —— `draw_std_window`（原 `party_menu` 的
  `draw_message_window`，docs/regression-m461 量得）与 `draw_user_window`
  （原 `draw_action_window` 的框，docs/regression-m452/462/463 逐像素量得）；
  `party_menu` 改为调用它们（输出不变，测试仍绿）；
- `game.rs`：`PouchMenu` 添 `PouchStage`（List / Menu / TossHowMany / TossConfirm / TossDone）
  与 `menu_action`；数量按已有的 `adjust_quantity`（`AdjustQuantityAccordingToDPadInput`）走；
  投弃在 "Threw away" 那一句之后才真的 `bag.take`，然后 `sort_pocket` 重排、光标收边；
- GIVE 走既有的队伍页给道具链（`PartyPick::BerryGive` → `PartyPickChosen` →
  `give_held_item`），完成后照 `CB2_ReturnToBerryPouchMenu` 回袋子；空队印
  "There is no POKéMON."。

## 自测截图（`ours-pouch-*.png`，9 张）

ViridianCity 野外，队伍一只 Lv10 CHARMANDER，袋里 CHERI×3 / LEPPA×1 / ORAN×5
（列表按编号排：CHERI、LEPPA、ORAN）：

| 帧 | 看到什么 |
|---|---|
| `6-menu` | A 打开的菜单（USE/GIVE/TOSS/EXIT）+ "«LEPPA BERRY» is selected." |
| `7-menu-toss` | 光标移到 TOSS |
| `8-toss-how-many` | "Toss out how many «ORAN BERRY»(s)?" + (192,120) 的 `×001` 与上下箭头 |
| `9-toss-confirm` | 右移一次（+10 截到 5）后："Throw away 5 of this item?" + (184,120) 的 YES/NO |
| `10-toss-done` | YES 之后："Threw away 5 «ORAN BERRY»(s)."（果子还在包里） |
| `11-after-toss` | 再按一次：ORAN 没了，列表重排、光标收边 |
| `12-menu-give` | 回到 LEPPA，GIVE 高亮 |
| `13-give-party` | GIVE 打开队伍页（"Give to which POKéMON?"） |
| `14-after-give` | 选 CHARMANDER：提示条 "The CHARMANDER is now holding CHERI…"，袋子回来了 |

## 电池

- `cargo test` **769 全绿**（app 593 + data 176；`--features debug-server` 下 app 594）。
  新增三条：`game::berry_pouch_toss_walks_the_quantity_flow`（菜单 → 数量（含
  ±1/±10 与回绕）→ 询问 → YES → 投弃 → NO 不动包）、
  `game::berry_pouch_give_hands_the_berry_over`（给道具 + 空队文案）、
  以及改写的 `game::berry_pouch_screen_lists_uses_and_closes`（A 现在开菜单）。
  窗框抽公共件后 `party_menu` 的既有测试不动。
- 内容回归 13/13、playthrough m01–m05、visual oracle 十六场景（十五 0px + `summary_flip` 26px），
  校准 3/3。

## 简化与缺口

- 袋子的 TOSS/GIVE 已做，但**背包自己的 A 菜单**（bag_menu.c 的 USE/TOSS/... 那一套）
  仍未做，两处是各自的表；
- 窗口边框的"外圈"（`std.png`/`type1.png` 画稿最外两像素，索引 0）在 ROM 里由该屏的调色板
  决定颜色，本端口照既有约定当"框外"跳过；袋子屏没有 ROM 侧 oracle 帧可核；
- 精灵的摇摆 affine（`StartBerryPouchSpriteWobbleAnim`）仍未做；音效整类缺失。
