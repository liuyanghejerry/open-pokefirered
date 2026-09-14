# M479 — NAME RATER（Lavender 的改名 NPC）

M478 把昵称做成了数据模型 + 孵化那一条取名链。这一轮接上原作另一条改名链：
Lavender 小镇民居里的 NAME RATER（`LavenderTown_House2_EventScript_NameRater`）。

## 原作流程（data/maps/LavenderTown_House2/scripts.inc）

| 步骤 | 做什么 |
|---|---|
| 1 | `msgbox Text_WantMeToRateNicknames, MSGBOX_YESNO`（"Hello, hello! I am the official NAME RATER! … Want me to rate the nicknames of your POKéMON?"）；NO → `Text_ISeeComeVisitAgain` |
| 2 | YES → `msgbox Text_CritiqueWhichMonsNickname`（"Which POKéMON's nickname should\nI critique?"）→ `special ChoosePartyMon` |
| 3 | 选完：`GetPartyMonSpecies == SPECIES_EGG` → `Text_ThatIsMerelyAnEgg`；`IsMonOTIDNotPlayers` 或 `IsMonOTNameNotPlayers` → `Text_TrulyImpeccableName`（"{STR_VAR_1}, is it? That is a truly impeccable name! Take good care of {STR_VAR_1}!"） |
| 4 | 否则 `msgbox Text_GiveItANicerName, MSGBOX_YESNO`（"{STR_VAR_1}, is it? That is a decent nickname! … would you like me to give it a nicer name?"）；NO → `ISeeComeVisitAgain` |
| 5 | YES → `call EventScript_ChangePokemonNickname`（`fadescreen` + `special ChangePokemonNickname`） |
| 6 | `NameRaterWasNicknameChanged`：变了 → `Text_FromNowOnShallBeKnownAsName`（"It is a better name than before!"）；没变 → `Text_FromNowOnShallBeKnownAsSameName`（"It looks no different from before, and yet, this is vastly superior!"） |

关键实现点（field_specials.c）：

- `ChoosePartyMon` 是**一条通用例程**（MOVE DELETER 也用它），所以这一轮把它泛化了（见下）；
- `IsMonOTIDNotPlayers` 比的是 `GetPlayerTrainerId() == MON_DATA_OT_ID`，
  `IsMonOTNameNotPlayers` 比的是 `playerName == MON_DATA_OT_NAME`——**不是** traded 标志；
- `ChangePokemonNickname` 把 `MON_DATA_NICKNAME` 复制进 `gStringVar2` 再开命名画面
  （`NAMING_SCREEN_NICKNAME`，上限 10），回调 `ChangePokemonNickname_CB` 写回；
  `gStringVar3` 存改名前的名字，`NameRaterWasNicknameChanged` 就是拿它跟新名字比。

## 本端口

- **泛化**：`StartMenu.deleter_pick: bool` → `party_pick: Option<PartyPick>`
  （`PartyPick::MoveDeleter | NameRater`），`MenuAction::DeleteMoveChoose(usize)` →
  `MenuAction::PartyPickChosen(PartyPick, usize)`；`open_move_deleter_party` 走新的
  `open_party_pick(kind, message)`。MOVE DELETER 的行为不变（相关测试跟着改了断言）。
- **脚本流程**：`ChoiceAction::NameRater` / `NameRaterRename(mon)` +
  `name_rater_interact` / `name_rater_answer` / `rater_picked` / `name_rater_rename_answer`；
  NPC 分派里加 `LavenderTown_House2_EventScript_NameRater`。
- **"which POKéMON?" 的 msgbox**：原作是 `msgbox` 之后才 `special ChoosePartyMon`，
  所以加了 `pending_party_pick`（对话关掉时开队伍页，和既有的
  `pending_trainer_after_dialogue` 一个套路）。
- **命名画面**：复用 `NameEntry::new_nickname`，新增 `FireRedGame.nickname_target:
  Option<(usize, String)>`（改哪只 + 改之前的名字），END 时写回 `Mon.nickname` 并按
  "名字变没变"挑两条收尾文本。
- **队伍页消息**：`PartyMenuPrintText` 用 FONT_NORMAL 的默认行距（`AddTextPrinterParameterized`
  保留 `gFonts[FONT_NORMAL].lineSpacing = 0`，即 14px 一行），所以 `party_menu::draw` 的
  消息窗现在按 `\n` 画两行（原来只画一行，"Which POKéMON's nickname should I critique?"
  会糊在 CANCEL 按钮上）。
- **调试状态**：`name` 键现在也报引擎级命名画面（`renaming: true` 表示是 NAME RATER 这条）。

## 自测截图（`ours-rater-*.png`）

debug server：`warp LavenderTown_House2 3,4` → `give_pokemon PIDGEY` → 右转对话：

| 帧 | 看到什么 |
|---|---|
| `ours-rater-1-ask` | 开场白最后停在 YES/NO |
| `ours-rater-2-which-box` | "Which POKéMON's nickname should / I critique?" |
| `ours-rater-2b-party` | 队伍页（消息窗两行） |
| `ours-rater-3-nicer-name` | "PIDGEY, is it? That is a decent nickname! … would you like me to give it a nicer name?" |
| `ours-rater-4-keyboard` | 命名画面，输入框预填 PIDGEY |
| `ours-rater-5-typed` | DEL 两次后是 PIDG |
| `ours-rater-6-epilogue` | "shall be known as PIDG!" + "It is a better name than before!" |
| `ours-rater-7-party` | 队伍页那一格印的是 **PIDG** |

## 电池

- `cargo test` **747 全绿**（app 578 + data 169）：新增 `the_name_rater_renames_a_party_mon`
  （整条脚本链走真实输入：对话 → 队伍页 → 命名键盘 → 收尾文本）、
  `the_name_rater_refuses_eggs_and_other_trainers_mons`（蛋 / 别人的怪 / 退出）、
  `the_name_rater_keeps_the_same_name_too`（同名的另一条收尾文本）。
- visual oracle **十六场景全部 pass**、校准 3/3；内容回归 11/11；playthrough m01–m05。

## 已知缺口（下一刀）

- [ ] 队伍页的消息窗超出 21 tile 时没有换行（原作的 `\n` 才是换行来源）；超长文本会压到
      CANCEL 按钮上（本轮的真实消息带 `\n`，正常）。
- [ ] 命名画面仍是引擎自己的键盘（M349），不是 ROM 那张带立绘/性别图标的完整画面。
- [ ] MOVE DELETER 少一个"Which POKéMON should forget a move?"的 msgbox（原作有；M479 给
      NAME RATER 补上了这套 `pending_party_pick`，回头可以顺手补上）。
- [ ] ROM 侧 oracle 帧：Lavender 民居不在 16 场景里，这一轮仍是 decomp + 自测截图。
