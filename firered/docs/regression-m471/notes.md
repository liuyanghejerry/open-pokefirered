# M471 — 升级学招走摘要页选招（`gText_PkmnNeedsToReplaceMove`）

原作的升级学招：招式表里到等级学招时，如果对方四招已满，**由玩家决定删哪一招**
（battle_script_commands.c:5194 / evolution_scene.c:1372 / learn_move.c 都调
`ShowSelectMovePokemonSummaryScreen`）。本端口此前是**静默顶掉最旧那一招**
（`Growth::apply_level_up` 的 "replace the oldest" 分支）。

## 做了什么

1. **数据层**：`Growth::level_up_pipeline(..., replace_oldest)`——
   `apply_level_up`（原有语义，给 AI/测试/简化流程用）与新的
   `apply_level_up_asking`（满四招时**不改招式**，把要学的招放进第二个返回列表）共用一套
   逻辑；
2. **exp 管线**：`apply_exp` 改用 asking 版并把待学的招收集起来，`grant_exp_from_foes`
   在战后把它们排进 `pending_learns: Vec<(party index, 招式名)>`，置提示语
   "{species} wants to learn {move}!\nBut {species} already knows\nfour moves."，开
   START 菜单并把摘要页切到 `PSS_MODE_SELECT_MOVE`；
3. **选招状态的通用化**：M470 的 `move_replace_name: Option<String>` 升级成
   `move_select: Option<MoveSelect { target, name, item }>`——`item` 有值 = 背包那条链
   （确认走既有的 `MenuAction::MoveChosen` → `finish_move_choice`），无值 = 升级学招
   （新增 `MenuAction::LearnMove(target, slot)` / `SkipLearn(target)`）。等级学招的
    A 换招并把被删的招记进 `known_moves`（供回忆招式用），B 放弃该招；队列里还有下一招
    （一次升级学两招）就再开一次摘要页，队列空则关掉菜单。

## 测试

- 新增 `level_up_learns_ask_through_the_summary`：四招的 CHARMANDER 升级到会 EMBER 的等级
  → 菜单开在摘要页、`move_select` = EMBER、队列 1 条 → A 之后 0 号槽变成 EMBER、队列清空、
  菜单关闭；
- 既有的四个脚本化长流程（Blaine、四天王、Silph 对手、Nincada→Ninjask）此前会被这个提示
  "卡住"，现在在战斗收尾后调 `dismiss_learn_prompt`（模拟玩家按 B 放弃）——这也让
  Nincada 的测试顺带断言了"队列里有 FURY_SWIPES、按 B 之后没了"。

## 电池

- `cargo test` **731 全绿**（app 567 + data 164，4 ignored）；
- visual oracle **十六场景全部 pass**（15×0px + flip 0.068%）、校准 3/3、内容回归 11/11、
  playthrough m01–m05 未受影响（本轮的改动全在菜单/成长逻辑）。

## 已知缺口（下一刀）

- [ ] 这个提示也**还没有 ROM 侧 oracle 帧**（ROM 要在战斗里把怪练到学招，代价高）；
- [ ] 招式教学（`learn_move.c` 的 MOVE RELEARNER）、升级学招的**多招队列**只在一次升级内
      排序（跨升级不排队，同原作）；
- [ ] `PSS_MODE_FORGET_MOVE` 的交换模式（A 拿 B 换 + `SwapMonMoveSlots`）未做；
- [ ] 前进第 9 帧 26px、EXP 条右半晚一帧、MOVES_INFO 翻页分支、item 差分 ROM 侧参考、蛋页。
