# M470 — 招式的选招/遗忘模式（`PSS_MODE_SELECT_MOVE` 的呈现与流程）

摘要页最后一块没做的交互：TM/HM 教招时如果对方已有四招，ROM 不是弹一个列表，而是把
**摘要页本身**开在 `PSS_MODE_SELECT_MOVE`（`ShowSelectMovePokemonSummaryScreen`，由
party_menu/item_use 那条链路调用），页面直接落在 **KNOWN MOVES 的详情页**上：新招占第五行
（`moveIds[4]`），光标能走到它，A 选槽、B 退回背包。本端口此前弹的是自制的四行列表。

## 做了什么

1. **`PageText.extra_move`**：第五行的 `MoveRow`（TM/HM 对应的招，`Pokedex::move_` 取类型/
   威力/命中/PP，描述取 `summary::move_text`）。`draw_move_rows` 改为画 0..=4 行，
   `draw_moves_info_page` 在 `extra_move` 存在时**不再印 CANCEL**、详情框跟着光标读到第五行；
2. **流程**：`bag_use` 的 `NeedsMoveReplace` 结果不再切到 `MenuState::MoveChoice`，而是
   `state = Summary` + `summary_page = MovesInfo` + `move_replace_name = Some(招名)` +
   `move_ctx = Some((道具, 目标))`；摘要页在 `move_replace_name` 存在时进入选招模式：
   Up/Down 走"四个非空槽 + 第五槽"、A 取槽（`MenuAction::MoveChosen` → 既有的
   `finish_move_choice`）、第五槽/B 退回背包；
3. **测试**：`summary::the_select_move_page_carries_its_fifth_slot`（第五行的属性彩片 +
   光标能落到那一行）与既有的 HM01 遗忘流程测试（现在断言 `state == Summary`、
   `summary_page == MovesInfo`、`move_replace_name == Some("CUT")`，A 之后招式已换）。

## 自测

用 debug server 驱动：给一只会四招的 CHARMANDER 和 TM01（FOCUS PUNCH），在背包 TMs 页使用、
选队伍首只 → 摘要页落在 KNOWN MOVES 详情页，第五行是 **FOCUS PUNCH 20/20**（基础 PP）；
按四次 Down 光标落到第五行，左下框换成 FOCUS PUNCH 的威力 150 / 命中 100 / 说明文字
（`ours-select-move.png`、`ours-select-move-fifth.png`）。

## 电池

- `cargo test` **730 全绿**（app 566 + data 164，4 ignored）；
- visual oracle **十六场景全部 pass**（15×0px + `summary_flip` 0.068%）、校准 3/3。

## 已知缺口（下一刀）

- [ ] 这个界面**还没有 ROM 侧 oracle 帧**：ROM 的驱动要一路走背包→队伍→摘要，
      目前只有本端口自测截图；版面沿用 decomp 的打印坐标，且与 0px 的
      `summary_moves_info` 共页。
- [ ] 同族的**交换模式**（`PSS_MODE_FORGET_MOVE` / `isSwappingMoves` 的 A 拿 B 换、
      `SwapMonMoveSlots`）未做；升级学招、招式教学、回忆招式这几条入口也没接。
- [ ] 前进第 9 帧 26px、EXP 条右半晚一帧、MOVES_INFO 翻页分支、item 差分 ROM 侧参考、蛋页。
