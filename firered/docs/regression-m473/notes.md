# M473 — MOVE DELETER 剧情链（`PSS_MODE_FORGET_MOVE`）

M472 末尾记的缺口：Fuchsia 那间小屋的 MOVE DELETER（原作里唯一的"让宝可梦忘掉招式"NPC）
整条流程没做。原作脚本 `FuchsiaCity_House3_EventScript_MoveDeleter`：

```
问要不要 → YES：问哪只 → 队伍菜单（不是蛋、不能只剩一招）
        → 问哪一招 → 摘要页 PSS_MODE_FORGET_MOVE 选招
        → 确认"真的要忘掉吗" → YES：忘掉（+ 效果音）／NO：送客
```

本端口此前只做了 TM/升级学招用的 `PSS_MODE_SELECT_MOVE`。

## 做了什么

1. **`MovePurpose`**：`MoveSelect` 的用途拆成 `Bag`（TM/HM，答 `MoveChosen`）、`Learn`
   （升级学招，答 `LearnMove`/`SkipLearn`）、`Forget`（MOVE DELETER，答
   `DeleteMovePick(Option<slot>)`——`None` 表示从摘要页退回队伍那一步）；
2. **队伍那一步**：`StartMenu.deleter_pick` 标记"正在等一只宝可梦"，`MenuState::Party` 用它走
   自己的上下/确认分支，答 `MenuAction::DeleteMoveChoose(slot)`（取消用 `usize::MAX`，
   对应原作 `VAR_0x8004 >= PARTY_SIZE` 的 cancel 分支）；
3. **剧情**：`FuchsiaCity_House3_EventScript_MoveDeleter` 挂进 NPC 分派；
   `ChoiceAction::MoveDeleter`（开场 YES/NO）与 `MoveDeleterConfirm`（确认）两个 YES/NO；
   文本照 `FuchsiaCity_House3_Text_*` 抄（开场三段、`seems to know only one move…`、
   `No EGG should know any moves.`、`That move should be forgotten?`、
   `It worked to perfection! … has forgotten … completely.`、送客语）；
4. **忘掉之后**：招式从槽里删掉并记进 `known_moves`（这样 Two Island 的 MOVE MANIAC 还能回忆
   起来），与原作一致。

## 测试

新增 `the_move_deleter_forgets_a_move`：站到 (3,4) 面向他按 A → 开场对话推进到 YES/NO →
YES → 队伍页（`deleter_pick`）→ A 选首发 → 摘要页开在 `MovesInfo`、
`move_select.purpose == Forget`、`item == None` → A 选 0 号槽（SCRATCH）→ 菜单关闭、
确认对话 YES → SCRATCH 消失、只剩 2 招、`known_moves` 里留着 SCRATCH。

## 电池

- `cargo test` **733 全绿**（app 569 + data 164，4 ignored）；
- visual oracle **十六场景全部 pass**（15×0px + flip 0.068%）、校准 3/3。

## 已知缺口（下一刀）

- [ ] 这一屏（`PSS_MODE_FORGET_MOVE` 的摘要页）与 M470/M471 两屏一样，还没有 ROM 侧 oracle 帧。
- [ ] MOVE DELETER 的蛋/仅一招两条拒绝分支有测试外的边界没覆盖（蛋的 `is_egg` 检查写进了
      `deleter_picked`，但测试只走了正常路径）。
- [ ] 前进第 9 帧 26px；EXP 条右半晚一帧；MOVES_INFO 翻页分支；item 差分 ROM 侧逐帧参考；蛋页。
