# M482 — MOVE MANIAC（Two Island 的蘑菇回忆师）

M477–M481 收完孵化/昵称/道具这条线后，回头看 One Island/Two Island 的 NPC 时发现
MOVE MANIAC 一直是**简化实现**：拿一个蘑菇，自动把"第一件被忘掉的招式"塞给队长，
既不问 YES/NO、不让选宝可梦、也不让选招式；而且"能回忆什么"用的是本端口的
`known_moves`，不是原作的算法。

## 原作（TwoIsland_House_EventScript_MoveManiac + GetMoveRelearnerMoves）

| 步骤 | 做什么 |
|---|---|
| 1 | 首次来访先念 `Text_TeachMonMoveForMushroom`（自报家门 + 蘑菇规矩），之后每次直接检查蘑菇 |
| 2 | `checkitem BIG_MUSHROOM` / `checkitem TINY_MUSHROOM, 2`：都没有 → `EndTutorMove`（"If your POKéMON need to learn a move, I need a MUSHROOM or two."） |
| 3 | `msgbox Text_WantMeToTeachMove, MSGBOX_YESNO`；NO → 同上那句 |
| 4 | `msgbox Text_TutorWhichMon`（"Which POKéMON needs tutoring?"）→ `special ChooseMonForMoveRelearner`（队伍页） |
| 5 | 取消 → EndTutorMove；蛋 → `Text_CantTeachAnEgg` 后**回到第 4 步**；没得教 → `Text_NoMoveICanTeachThatMon` 后**回到第 4 步** |
| 6 | `msgbox Text_TeachWhichMove`（"Which move should I teach?"）→ `special TeachMoveRelearnerMove`（`learn_move.c` 的整套界面）→ 里面用 `ShowSelectMovePokemonSummaryScreen` 选要顶掉哪一格 |
| 7 | 付账：两种蘑菇都有 → `message Text_IllNeedMushroomOrTwo` + `multichoice MULTICHOICE_MUSHROOMS`（行 0 = "2 TINYMUSHROOMS"、行 1 = "1 BIG MUSHROOM"）；只有一种就直接扣 |

**关键算法**（`GetMoveRelearnerMoves`，pokemon.c:5741）：可回忆列表 = 该物种**等级学招表里
等级 ≤ 当前等级**的招式，去掉它**当前会**的招式，按学招表顺序去重 —— **不是**"曾经忘掉的
招式"（本端口原来用 `known_moves`，既会漏（等级到了但从没学过）也会多（忘掉的非本等级招））。

## 本端口

1. **数据**：`Growth::relearner_moves(species, level, known)` 照 `GetMoveRelearnerMoves` 实现。
2. **流程**：`move_maniac_interact` / `move_maniac_answer` / `maniac_picked` /
   `maniac_choose` / `maniac_learn` / `move_maniac_pay`，文本照 `TwoIsland_House/text.inc` 抄。
   蛋与"没得教"两条拒绝分支按脚本回到"which POKéMON?"那一步（一个两页的框）。
3. **复用**：队伍页走 M479 的 `PartyPick::MoveManiac`（新增枚举值）；"教哪一招"用
   `MenuState::MoveChoice`（M470 的 PP 回复选招列表）扩展出 `move_choice_list` /
   `move_choice_mon`（列自己的表 + 自己的目标）；顶招走 `ShowSelectMovePokemonSummaryScreen`
   的既有实现（`MoveSelect{purpose: Learn}` + 摘要页第 5 槽）。
4. **付账**：两种蘑菇都在时按 `sMultichoiceList_Mushrooms` 的顺序给 2 选项多选
   （`ChoiceAction::MoveManiacPay`）；`resolve_choice` 从"是/否"改成收**光标行号**
   （`None` = B 退出），既有 YES/NO 全部等价（行 0 = YES）。
5. NPC 分派里那条老的简化分支整段删掉。

## 自测截图（`ours-maniac-*.png`）

debug server：`warp TwoIsland_House 7,6` → `give_pokemon CHARMANDER Lv20 moves=[SCRATCH,GROWL]`
→ `give_item BIG_MUSHROOM` → 面对 NPC 按 A：

| 帧 | 看到什么 |
|---|---|
| `ours-maniac-1-ask` | 自报家门的长文，最后停在 YES/NO |
| `ours-maniac-2-party` | 队伍页（"Which POKéMON needs tutoring?"） |
| `ours-maniac-3-list` | 可回忆列表 **EMBER / METAL CLAW / SMOKESCREEN**（Lv20 学招表减去现有两招） |
| `ours-maniac-4-summary` | 摘要页选招模式，第 5 槽是新招 EMBER（`ShowSelectMovePokemonSummaryScreen`） |
| `ours-maniac-5-taught` | "1, 2 and... poof! CHARMANDER forgot SCRATCH... and learned EMBER!" |
| `ours-maniac-6-after` | 回到野外（蘑菇已交出） |

## 电池

- `cargo test` **750 全绿**（app 579 + data 171）：新增
  `the_move_maniac_teaches_a_relearnable_move`（整条脚本链：YES/NO → 队伍页 → 列表 →
  摘要页顶招 → 付账）、`the_move_maniac_refuses_eggs_and_mons_with_nothing_to_learn`
  （蛋 / 没得教两条回到队伍页的分支）。
- visual oracle **十六场景全部 pass**、校准 3/3；内容回归 11/11；playthrough m01–m05。

## 已知缺口（下一刀）

- [ ] **`learn_move.c` 那套专用界面**没做：原作是整屏 BG（`graphics/interface/learn_move.*`）
      + 9 个窗口（宝可梦信息、招式列表、说明窗），本端口用的是引擎自己的选招面板
      （标题印脚本原文 "Teach which move to {mon}?"，其余是既有样式）。
- [ ] 列表里没有招式说明窗（原作 `learn_move.c` 右侧 10×12 窗印 `gMoveDescriptionPointers`）。
- [ ] 付账的 `multichoice` 用的是引擎的 YES/NO 样式窗口，不是原作的 multichoice 布局。
- [ ] 这一条链没有 ROM 侧 oracle 帧（Two Island 不在 16 场景里）。
- [ ] 商店/PC 道具柜的图标与说明仍然没接（M481 的下一刀候选）。
