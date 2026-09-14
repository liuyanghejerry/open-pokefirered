# M474 — MOVE DELETER 的拒绝分支与退回（测试补齐）

M473 只走了 MOVE DELETER 的正常路径。这一轮把脚本里的两条**拒绝分支**和**退回**补上测试，
并把拒绝消息从"菜单提示行"改成**消息框**（对话框）——原作用的是 `msgbox`，此前挂在菜单的
message 上，菜单一关消息就丢了。

## 测试补的三段

`the_move_deleter_refuses_eggs_and_last_moves`：

1. **蛋**：队伍首位是蛋 → 选它 → `What?\nNo EGG should know any moves.`，菜单不开；
2. **只剩一招**：换一只只会 SCRATCH 的 → `{species} seems to know only one move…`；
3. **退回**：换一只三招的 → 摘要页里按 B → 回到"哪一只？"那一步
   （`deleter_pick == true`、`MenuState::Party`），对应原作
   `goto_if_eq VAR_0x8005, MAX_MON_MOVES → ChooseMonForMoveDeleter`。

## 电池

- `cargo test` **734 全绿**（app 570 + data 164，4 ignored）；
- visual oracle **十六场景全部 pass**（15×0px + flip 0.068%）、校准 3/3。

## 已知缺口（下一刀）

- [ ] 三块新界面（TM 教招 / 升级学招 / 忘招）的 ROM 侧 oracle 帧仍未做：ROM 侧要造"四招的
      宝可梦 + 一颗招机"或"走到 Fuchsia 的 NPC"，现有 savestate 都够不着（本轮的探路结论：
      背包链要在 ROM 上先练出 4 招，NPC 链要跑到 Fuchsia）。
- [ ] 前进第 9 帧 26px（ROM 那一帧的 HP 条肩片只画了 5px，成因未定）；EXP 条填充右半晚一帧
      （现在记在 `SCENE_EXCLUDE` 里）；MOVES_INFO 翻页分支；item 差分 ROM 侧逐帧参考
      （结论：ROM 侧需要同一场野生战斗，现有 savestate 给不了）；蛋页。
