# M472 — 摘要页的招式交换（`isSwappingMoves` / `SwapMonMoveSlots`）

原作在**战斗外**打开摘要页时可以整理招式：在 KNOWN MOVES 的详情页上按 A **拿起**某一招
（`isSwappingMoves = TRUE`，光标开始 60 帧周期闪烁），上下移动后按 A 与另一招**对调**
（`SwapMonMoveSlots`：move 与各自的 PP、PP-UP 加成一起换位），B 或在同一槽再按 A 放弃拿起的招。
本端口此前在详情页上按 A 一律退回招式列表，没有这个交互。

## 做了什么

1. `StartMenu` 新增 `summary_swap: Option<usize>`（拿起的槽）与 `summary_blink: u8`（闪烁计数）；
2. A 的处理按页面拆开：KNOWN MOVES 页 A 进详情页（并清掉拿起状态）；详情页上——
   光标在第四行（CANCEL）→ 退回列表；已拿起且**换到别的槽** → 发 `MenuAction::SwapMoves`；
   同一槽 → 放弃；未拿起 → 拿起；B 先放弃拿起、再退出列表；
3. `PageText.move_cursor_visible`：拿起期间光标按 ROM 的 60 帧周期闪烁（`summary_blink/60 % 2`）；
4. game 侧 `SwapMoves(target, a, b)`：对调 `moves[a]/moves[b]` 与 `pp_ups[a]/pp_ups[b]`
   （对应 `SwapMonMoveSlots` 里 move + PP + PP-UP 掩码的搬运）。

## 测试

新增 `the_summary_swaps_two_moves`：START → POKéMON → 行动窗 → 摘要页，RIGHT 两次（等翻页
落定）到 KNOWN MOVES，A 进详情页，A 拿起 0 号槽，空闲 60 帧确认闪烁计数，Down 到 1 号槽，
A 之后 `moves[0]` 与 `moves[1]` 互换、`pp_ups` 也跟着换、拿起状态清空。

## 电池

- `cargo test` **732 全绿**（app 568 + data 164，4 ignored）；
- visual oracle **十六场景全部 pass**（15×0px + flip 0.068%）、校准 3/3。

## 已知缺口（下一刀）

- [ ] 交换的**画面**还没有 ROM 侧 oracle 帧（闪烁时序取自 `SpriteCB_MoveSelectionCursor` 的
      60 帧常量与可见/不可见交替，但没有逐帧对照）。
- [ ] MOVE DELETER（`PSS_MODE_FORGET_MOVE`，Fuchsia 那间屋子的 NPC）整条剧情链未做：
      目前只做了 TM/升级学招用的 `PSS_MODE_SELECT_MOVE`。
- [ ] 这两个新界面的 ROM 侧 oracle 帧；前进第 9 帧 26px；EXP 条右半晚一帧；MOVES_INFO 翻页
      分支；item 差分 ROM 侧逐帧参考；蛋页。
