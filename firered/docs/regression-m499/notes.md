# M499 — MOVE MANIAC 的教招确认链（Teach → Delete → Stop）

M482 起记的简化："换招确认流程（state 8/18/20 的 yes/no）走的是总结界面的选择页"。
这轮照 `src/learn_move.c` 的状态机把确认链补齐——顺带把**消息框与 YES/NO 画到学招界面自己的窗口里**。

## 原作（`src/learn_move.c` 顶部的状态机注释 + `MoveRelearnerMenuHandleInput`）

```
IDLE_BATTLE_MODE（列表）：A 选招 -> PRINT_TEACH_MOVE_PROMPT（印 gText_TeachMoveQues = "Teach {MOVE}?"）
TEACH_MOVE_CONFIRM：YES ->
    GiveMoveToMon 成功（招不满 4 个）-> 直接学会，印 gText_MonLearnedMove = "{MON} learned\n{MOVE}."
    失败（4 招满）-> PRINT_TRYING_TO_LEARN_PROMPT
PRINT_TRYING_TO_LEARN_PROMPT：gText_MonIsTryingToLearnMove =
    "{MON} is trying to learn\n{MOVE}.\pBut {MON} can't learn more\nthan four moves.\p
     Delete an older move to make\nroom for {MOVE}?"
CONFIRM_DELETE_OLD_MOVE：YES -> PRINT_WHICH_MOVE_PROMPT
    （gText_WhichMoveShouldBeForgotten = "Which move should be forgotten?\p"）-> SHOW_MOVE_SUMMARY_SCREEN
  NO -> PRINT_STOP_TEACHING（gText_StopLearningMove = "Stop learning {MOVE}?"）
CONFIRM_STOP_TEACHING：YES -> CHOOSE_SETUP_STATE（回列表）；NO -> 回到 PRINT_TRYING_TO_LEARN_PROMPT
列表上按 B / 选 CANCEL -> gText_GiveUpTryingToTeachNewMove（M495 已做）
```

界面上的落点：这些文案都印在**窗口 7**（学招界面自己的消息窗，(16,120) 208×32），
YES/NO 用 `sMoveRelearnerYesNoMenuTemplate` = (21,8) 6x4 = **(168,64) 48×32**
（比地上的 `DisplayYesNoMenuDefaultYes` 高一格）。

## 本端口

- `maniac_choose` 不再直接跳总结页：新增三段
  `ChoiceAction::{ManiacTeach, ManiacDelete, ManiacStop}` 与
  `maniac_teach_ask / maniac_teach / maniac_delete_ask / maniac_delete / maniac_stop /
  maniac_back_to_list / open_maniac_summary / maniac_finish`；
  招不满 4 个的怪兽当场学会（"X learned Y."）并走原有的蘑菇支付；
- **消息框与 YES/NO 画进学招界面**：`StartMenu::draw` 多收一个"覆盖消息"与"覆盖选项"，
  由 game.rs 从 `self.dialogue` 取出当前页/选项传进去；`learn_move::draw` 把它们印在窗口 7
  与 (168,64)，不再让整屏让位给地上的对话框（原作就是这样：列表留在背后）；
- 为此给 `battle::draw_yes_no_at(fb, x, y, labels, cursor)`（`draw_yes_no_window` 的同款，
  位置可给），学招界面用 (168,64)；
- 顺带：**消息框顶住开始菜单的输入**（`update` 里 start menu 那段加了
  `&& self.dialogue.is_none()`）——原来是菜单先吃输入，导致确认框的 A 被列表吞掉。

## 自测截图（`ours-maniac-*.png`，7 张）

`TwoIsland_House` 的 MOVE MANIAC，一只 Lv20、四招满的 CHARMANDER：

| 帧 | 看到什么 |
|---|---|
| `maniac-1-list` | 可复学列表（EMBER 在最上） |
| `maniac-2-teach` | "Teach EMBER?" + (168,64) 的 YES/NO，列表留在背后 |
| `maniac-3-delete` | "…Delete an older move to make room for EMBER?" 的第三页 |
| `maniac-4-stop` | NO 之后："Stop learning EMBER?" |
| `maniac-5-back-to-delete` | 再 NO：回到 "…can't learn more than four moves" 那页 |
| `maniac-6-which-move` | YES："Which move should be forgotten?" |
| `maniac-7-summary` | 该框之后的总结选择页（下一帧打开） |

## 电池

- `cargo test` **762 全绿**（app 588 + data 174；新增两条：
  `move_maniac_full_moveset_asks_before_forgetting`（走完 Teach→Delete→Stop 的 YES/NO 往返，
  最后在总结页选中槽位把招换掉）与改写过的
  `the_move_maniac_teaches_a_relearnable_move`（招不满：Teach→YES 当场学会 + 蘑菇支付））。
- 内容回归 13/13、playthrough m01–m05、visual oracle 十六场景见 report.json。

## 简化与缺口

- 学会/忘招后的 1-2-3-Poof 与双重奏（`MENU_STATE_DOUBLE_FANFARE_FORGOT_MOVE`）仍走本端口
  自己的文案（"1, 2 and... poof! …"）；音效整类缺失；
- 学招界面仍没有 ROM 侧 oracle 帧。

## 补记（M500）：收尾的两处

M499 记的缺口里还有两条，同轮补齐：

1. **学会/忘招的收尾文案**：原作是两句——先 `gText_1_2_and_Poof`
   （"1, 2, and ‥ ‥ ‥ Poof!"，带 {PAUSE}/{PLAY_SE}）再
   `gText_MonForgotOldMoveAndMonLearnedNewMove`（"{MON} forgot {OLD}.\pAnd…\p{MON}\n
   learned {NEW}."）。本端口原先把两句揉成自造的一行，现在照原作的句子与分页；
   {PAUSE}/{PLAY_SE} 的节拍没有建模（记档）。
2. **总结页的 CANCEL 行**：`MENU_STATE_TRY_OVERWRITE_MOVE` 里 `selectedMoveSlot == 4`
   时回到 "Which move should be forgotten?" 再开一次那一页——本端口原先退到
   "Which POKéMON needs tutoring?"（另一条路），现在照原作循环。

截图加了 `ours-maniac-8-forgot`、`ours-maniac-9-poof`。
