# M546 — 战斗内 BAG 的原作画面 + PP 类道具的"选哪一招"

## 1. 原作：战斗里的背包就是野外那一个菜单

`CB2_BagMenuFromBattle`（`src/item_menu.c:350-353`）→ `GoToBagMenu
(ITEMMENULOCATION_BATTLE=5, …)`。战斗位置与野外的**唯一**差别在窗口组与 A 菜单：

- **窗口组一样**：`InitBagWindows`（`src/bag.c:199-203`）只在
  `gBagMenuState.location == 3`（`ITEMMENULOCATION_ITEMPC`）时换成
  `sDefaultBagWindowsDeposit`，战斗与野外共用 `sDefaultBagWindowsStd` ——
  同一个 BG、同一个 64×64 背包精灵、同一批窗口（说明窗 1 在 tiles (5,14) 25×6、
  消息窗 5 在 (17,9) 12×4、A 菜单窗在 `sWindowTemplates[10+n-1]`，`bag.c:76-160`）；
- **A 菜单不同**：`OpenContextMenu`（`item_menu.c:1342-1360`）对
  `ITEMMENULOCATION_BATTLE` 只给两行——`ItemId_GetBattleUsage(item) != 0` 时
  `sContextMenuItems_BattleUse` = USE/CANCEL（`:253-256`），否则
  `sContextMenuItems_Cancel` = CANCEL（`:258-261`）。**没有 TOSS / GIVE /
  REGISTER**；SELECT 的"整理口袋"也是野外专属（`item_menu.c:1059`）；
- USE 走 `Task_ItemMenuAction_BattleUse` → `ItemId_GetBattleFunc(item)`
  （`:1686-1697`）；结果行由 `DisplayItemMessageInBag` 印在**消息窗 5**
  （`:1018-1025`，窗 5 = tiles (17,9) 12×4 = 屏幕 (136,72)-(232,104)）；
- `BagIsTutorial`（`:2048-2058`）只认 OLD_MAN/TTVSCR，不含 BATTLE。

## 2. 原作：PP 类道具的"选哪一招"

- `BattleUseFunc_Ether` → `ItemUseCB_TryRestorePP`（`src/party_menu.c:4591-4616`）：
  效果位带 `ITEM4_HEAL_PP_ONE` 的（ETHER / MAX_ETHER）→
  `DisplayPartyMenuStdMessage(PARTY_MSG_RESTORE_WHICH_MOVE)` +
  `ShowMoveSelectWindow(slot)` + `Task_HandleRestoreWhichMoveInput`；
  否则（ELIXIR / MAX_ELIXIR 的 `HEAL_PP_ALL`）→ `ppMoveSlot = 0` 直接
  `TryUsePPItemInBattle`；
- `ShowMoveSelectWindow`（`:4548-4571`）：`sMoveSelectWindowTemplate`
  （`src/data/party_menu.h:497`：bg 2、tiles (18,11)、11×8 = 屏幕
  (144,88)-(232,152)）里一行一招（16px 一行、招名从 `gMoveNames` 取），
  光标只走**非空**的 `moveCount` 行；
- A → `SetSelectedMoveForPPItem`（`:4618-4626`）→ `TryUsePPItemInBattle`
  （`:4680-4706`）：失败留道具并印 `gText_WontHaveEffect`（`:4687-4695`，
  窗口不关），成功 → `RemoveBagItem` + `GetMedicineItemEffectMessage`
  （PP 类是 `gText_PPWasRestored` = "PP was restored."，`src/strings.c:293`）
  → `Task_ClosePartyMenuAfterText` → `CB2_BagMenuFromBattle` 回背包；
- B → `ReturnToUseOnWhichMon`（`:4628-4634`）：退回"Use on which POKéMON?"；
- **PP UP / PP MAX 在战斗里用不了**：原作物品表里它们的 `battleUsage` 是
  **0**（`src/data/items.json`），战斗背包只给 CANCEL。`ItemUseCB_PPUp`
  的 `PARTY_MSG_BOOST_PP_WHICH_MOVE`（"Boost which move's PP?"，
  `:4718-4724`）是**野外**队伍界面的流程——战斗里照原作禁掉。

## 3. 端口

### 3.1 战斗背包 = 野外那张背包页

| 改动 | 位置 | 说明 |
| --- | --- | --- |
| `draw_bag_page` | `battle.rs:10392-10505` | 野外那张背包页（BG + 背包精灵 + 口袋标签 + 列表 + 说明窗 + 图标 + 箭头）从 `StartMenu` 的 `MenuState::Bag` 里抽出来，野外/单打/双打三处共用 |
| `draw_bag_option_window` / `draw_bag_selected_line` | `battle.rs:10507-10545` | A 菜单窗（`sWindowTemplates[10+n-1]`）与 "«item» is selected." 行 |
| `battle_bag_rows` | `battle.rs:10589-10600` | 战斗的 A 菜单行：`battle_usage != 0` → USE/CANCEL，否则 CANCEL |
| `BattleBag` + `update` | `battle.rs:10602-10715` | 口袋标签翻页（L/R）、列表光标（含尾行 CANCEL）、A 开菜单、B 关 |
| `draw_battle_bag` / `draw_bag_message` | `battle.rs:10547-10587` | 整页 + A 菜单 + 消息窗 5（`DisplayItemMessageInBag`） |
| 单打接入 | `battle.rs:9092-9096`、`:2366-2376` | `BattlePhase::BagMenu` 整屏换成背包页；结果行进消息窗 |
| 双打接入 | `double_battle.rs:6773-6790`（画面）、`:6046-6070`（输入） | M545 的背包相位改用 `BattleBag`，结果行进消息窗 |

**删掉**了 M545 的占位列表（`draw_bag_list`）——战斗与野外现在是同一块屏。
`docs/regression-m545/1-bag-open.png`、`3-item-used.png` 是**占位时代**的图，
以本目录的四张为准。

### 3.2 PP 选招菜单

| 改动 | 位置 | 说明 |
| --- | --- | --- |
| `MoveWindow` + `draw_move_window` | `party_menu.rs:39-52`、`:571-600` | 招式窗：`sMoveSelectWindowTemplate` 的框 + 一行一招 + ▶ |
| `RESTORE_WHICH_MOVE` / `BOOST_PP_WHICH_MOVE` / `MOVE_SELECT_WINDOW` | `firered-data/src/party_menu.rs:348-364` | 原作文案与窗口矩形 |
| 双打：`pp_move` 子状态 | `double_battle.rs:449-455`、`:6018-6044` | 队伍界面选完人后开招式窗；A 结算、B 退回队伍界面 |
| 双打：`apply_pp_item` | `double_battle.rs:1052-1105` | 走单打那张效果表 `bag_use::finish_move_choice`；失败留道具+留窗 |
| 双打：`sync_party_row_from_live` | `double_battle.rs:4724-4745` | 用道具前把在场者的 HP/状态/**招式 PP** 同步到队伍行（战斗花掉的 PP 才是真值） |
| 单打：`item_party` + `item_move` | `battle.rs:1097-1103`、`:2405-2480` | 两级子状态，`use_item` 的 `OpenMoveChoice` 不再复用 FIGHT 招式列表 |
| 单打：`apply_pp_item` | `battle.rs:2482-2525` | 结算落在 live `player`（战斗读的那份），并同步回 `party[0]` |

**复用**：效果表整条 `crate::bag_use::finish_move_choice`（单打一直在用）、
队伍界面（布局/行走/图标）、背包页（野外那张）——三块画面都是既有件，新写的
只有"窗口本身"与两条子状态机。

## 4. 测试（`tests546` 五条 + 改写的旧用例）

| 用例 | 断言 |
| --- | --- |
| `the_pp_chooser_restores_the_picked_move` | ETHER 指向搭档 → 队伍界面 → 招式窗（光标 0）→ Down 到第二招 → A：只那一招回满、道具 -1、消息 "PP was restored."、背包回来 |
| `the_pp_chooser_backs_out_to_the_party_screen` | 招式窗 B → 队伍界面（道具未动）→ 再 B → 背包 |
| `the_heal_all_elixir_skips_the_chooser` | ELIXIR 不开招式窗（`HEAL_PP_ALL`），两招一起回满 |
| `pp_up_is_refused_in_battle` | PP UP 的 A 菜单只有 CANCEL（`battleUsage=0`），道具不动、不开队伍界面 |
| `the_move_window_draws_over_the_party_screen` | 招式窗在 (137,81)-(238,158) 内改动 >500px，窗外（除消息带）**0px** |

改写的旧用例：`battle::tests::battle_ether_targets_the_chosen_move`（旧
MoveSelect → 新的队伍界面+招式窗两级）、`game::tests::battle_ether_restores_pp`
（多按两次 A）、以及 M545 那批走背包的用例（`battle_bag_use` 助手：口袋翻页 +
A 菜单两次按键）。

**撤销即红**（人工验证）：
- 把 PP 类的 `wants_move` 恒为 false（不开招式窗）⇒ `the_pp_chooser_backs_out…`
  与 `the_move_window_draws…` FAILED；
- 招式窗不画（`draw_move_window` 注释掉）⇒ `the_move_window_draws…` FAILED。

## 5. 验证（本轮实测）

| 电池 | 结果 |
| --- | --- |
| `cargo test` | **1079 通过**（app 850 + data 229），基线 1074 + 新增 5 |
| `cargo test --features audio -p firered-app` | **858 通过** |
| visual oracle（`--output /tmp/m546-vo`，19 场景） | 十八个 **0px** + `summary_flip` **26px = 0.0677%**（带排除，未改 `SCENE_EXCLUDE`）；`bag_open` **0px**（战斗背包与野外同一张页，野外那屏不受影响）；校准 3/3 |
| `scripts/content_regression.py` | **13/13** |
| `scripts/playthrough_frlg.py` | m01–m05 |

oracle 的 report 抄在本目录 `report.json`。

## 6. 截图

`docs/regression-m546/*.png`（`shots.py`：Route 12 双打，先打一回合花掉 PP，
再对搭档用 ETHER）：

| 图 | 内容 |
| --- | --- |
| `1-battle-bag.png` | 战斗里的背包页 = 野外那张（ITEMS 标签、POTION x3 / ETHER x2 / CANCEL、背包精灵、说明窗、道具图标） |
| `2-bag-menu.png` | A 开菜单：""ETHER is selected."" + USE/CANCEL 两行（战斗专属，没有 TOSS/GIVE/REGISTER） |
| `3-which-move.png` | USE → 双打队伍界面（"Use on which POKéMON?"）→ 搭档 → 招式窗与 "Restore which move?" |
| `4-pp-restored.png` | 挑完招：背包回来、ETHER 变 x1、消息窗写 "PP was restored." |

## 7. 未做 / 欠账

- **PP 的跨战斗写回仍未接**：单打 `Battle::finish` 与双打 `finish_double` 都只写回
  hp/status（+M545 起的整份队伍行），**不动 `moves`**——所以战斗里花掉的 PP 与
  补回的 PP 都在战后回到战前值（原作 PP 是存档数据，应持久化）。这是本轮新发现
  的旧账，改动会波及所有跨战斗的 PP 断言，留给下一刀。
- **单打的药系/球的目标选择**：单打只有 PP 类走队伍界面（本轮的范围）；
  药系仍自动指向首发、球仍直接扔——原作的单打同样先开队伍界面
  （`BattleUseFunc_Medicine`），单打引擎还没有那张屏；双打侧 M545 已经全接。
- **背包的"选中即用"两段式只在 A 菜单**：原作的战斗背包还支持
  `SELECT` 之外的口袋跳跃音效/动画细节（SE_BAG_POCKET/SE_BAG_CURSOR 的接线
  在野外侧已有，战斗侧沿用同一处代码）；窗口模板的逐像素校准仍以野外
  oracle 的 `bag_open` 为准（0px）。
- 敌方 AI 仍不用道具；`summary_flip` 的 26px（M542）仍在 `SCENE_EXCLUDE`。
