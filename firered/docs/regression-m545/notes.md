# M545 — 双打行动菜单的 BAG：道具相位、目标规则、回合归属

## 1. 原作：双打里的 BAG 就是单打那一套，目标由道具自己定

从行动菜单按 BAG 起的整条链（`src/battle_controller_player.c` /
`src/battle_main.c` / `src/item_use.c` / `src/party_menu.c`）：

1. **进背包**：`B_ACTION_USE_ITEM` → `BtlController_EmitChooseItem`
   （`battle_main.c:3192-3193`）→ `PlayerHandleChooseItem`
   （`battle_controller_player.c:2456-2461`）→ `OpenBagAndChooseItem` →
   `CB2_BagMenuFromBattle()`（`item_menu.c:350-353`，`ITEMMENULOCATION_BATTLE`）。
2. **选道具**：战斗里的背包只对 `ItemId_GetBattleUsage != 0` 的行给 USE 项
   （`item_menu.c:1344-1358` 的 `OpenContextMenu`），其余只有 CANCEL。
3. **道具的目标**按 `battleUseFunc` 分档（`item_use.c`）：
   - `BattleUseFunc_PokeBallEtc`（球）→ 交给战斗脚本扔球；训练家战里
     `Cmd_handleballthrow` 走 `BattleScript_TrainerBallBlock`
     （`battle_scripts_2.s:116-122`，`battle_script_commands.c:9477-9483`）；
   - `BattleUseFunc_StatBooster`（X ATTACK/X DEFENSE/X SPEED/X SPECIAL/
     X ACCURACY/DIRE HIT/GUARD SPEC）→ **直接作用在"正在开菜单的那只"**：
     `ExecuteTableBasedItemEffect(&gPlayerParty[gBattlerPartyIndexes[gBattlerInMenuId]], …)`
     （`item_use.c:755-764`），**不开队伍界面**。效果行由
     `Battle_PrintStatBoosterEffectMessage`（`pokemon.c:4965-5010`）给：
     `BufferStatRoseMessage` 的 `gText_DefendersStatRose`（"{mon}'s {STAT}\nrose!"，
     `battle_message.c:307`）、DIRE HIT 的 `gBattleText_GetPumped`（`:153`）、
     GUARD SPEC 的 `gBattleText_MistShroud`（`:151`）；
   - `BattleUseFunc_Medicine`（药/状态药/复活/PP 类，`ITEM_TYPE_PARTY_MENU`）→
     `ItemUse_SwitchToPartyMenuInBattle` → `EnterPartyFromItemMenuInBattle`
     （`item_use.c:788-800`、`party_menu.c:5877-5900`）→ **双打队伍界面**：
     `GetPartyLayoutFromBattleType()` 双打返回 `PARTY_LAYOUT_DOUBLE`
     （`party_menu.c:5823-5830`），提示 `PARTY_MSG_USE_ON_WHICH_MON` =
     `gText_UseOnWhichPokemon`（"Use on which POKéMON?"，`strings.c:312`）；
     药效在队伍界面里就地落地（`ItemUseCB_MedicineStep`，`party_menu.c:4464-4530`），
     成功且不是 HM 时 `RemoveBagItem`（`party_menu.c:4499-4503`）；
   - 其它 `battleUseFunc`：POKE FLUTE 全场唤醒（`VARIOUS_CHECK_POKEFLUTE`，
     `battle_script_commands.c:6157-6200`）、POKE DOLL/FLUFFY TAIL 训练家战里
     `PrintNotTheTimeToUseThat`（`item_use.c:821-831`）。
4. **用完的回合归属**：用道具**不立刻交棒**——背包留在原地（`CANCEL` 才退出），
   退出时 `CompleteWhenChoseItem` 把道具 id 交回（`battle_controller_player.c:
   1336-1343`），战斗侧在 `STATE_WAIT_ACTION_CASE_CHOSEN` 里把它记成这一只的
   `B_ACTION_USE_ITEM`（`battle_main.c:3295-3306`）；**id 为 0（空手出包）则退回
   行动菜单**（`:3297-3300`）。轮到这只行动时执行 `BattleScript_PlayerUseItem`
   = `moveendcase 15; end`（`battle_scripts_2.s:130-132`）——**什么都不做，只吃掉
   这个回合**，因为效果早在背包里就落地了。

**双打特有的地方**：只有"谁当目标"这一条——X 系跟着**被指挥的那只**走（不是整队），
药系开的是**双打布局**的队伍界面（四只在场的 + 后备都能选，搭档是合法目标）。
原作对搭档**没有任何额外限制**。

## 2. 端口：相位与目标规则

`crates/firered-app/src/double_battle.rs`

| 改动 | 位置 | 说明 |
| --- | --- | --- |
| `bag` / `bag_picking` / `bag_cursor` / `bag_msg` / `item_picking` / `item_t` / `used_item` | `:415-437` | 背包快照（同单打的 `Battle::bag`）+ 背包列表与"道具选人"两个子相位 |
| 行动菜单 BAG | `:6108-6118` | 原来只有光标能走到、按下无反应；现在开背包列表 |
| 背包列表输入 | `:6014-6042` | 上下走、A = 用、B = 关；**关背包时**若这次用过道具，就把这一只的动作落成 `B_ACTION_USE_ITEM`（`commit_item_action`，`:874-887`） |
| 道具选人界面 | `:5992-6012` | 复用换人那套队伍行走（`bench_cursor_move`）+ `bench_order()`，A 把道具给选中那只 |
| `use_battle_item` | `:1107-1215` | 按上面 §1.3 的三档分派（球 / X 系落在被指挥的那只 / 药系开队伍界面 / 其余 no effect） |
| `give_item_to_party` | `:1251-1330` | 药效走**单打同一张效果表** `crate::bag_use::apply_item_to_pokemon`；在场者同步回 live battler，板凳只改队伍行 |
| `play_poke_flute` | `:1216-1250` | `VARIOUS_CHECK_POKEFLUTE`：全场（除 SOUNDPROOF）+ 己方全体解睡眠/NIGHTMARE |
| `Action.is_item` + 结算分支 | `:312-317`、`:1412-1418` | 轮到道具动作时**什么都不做**（原作的 `moveendcase 15; end`） |
| `after_action` | `:855-866` | 三种行动（招式/换人/道具）共用的"交棒"尾巴 |
| 界面 | `:6765-6785`（背包列表）、`:6725-6760`（道具选人 = 双打队伍界面） | 背包列表抽成 `battle.rs` 的 `draw_bag_list`，单打双打**同一块面板同一批行**；道具选人界面直接复用 `crate::party_menu::draw(…, Layout::Double, …)` |
| `box_text` 的背包行 | `:6330-6337` | 背包开着时框里显示 `bag_msg`（原作的 `DisplayItemMessageInBag`） |
| `debug_phase()` + `game.rs` 的 `dbattle` | `:889-908`、`game.rs:5252-5262` | 调试服务器暴露双打相位/HP，截图脚本与内容回归都靠它对齐 |

**复用了多少单打代码**：效果表整条复用（`crate::bag_use::apply_item_to_pokemon` /
`hp_heal` / `ItemApplyOutcome`，单打 `Battle::use_item` 走的也是它）、X 系的
`StatStages::modify` 与 `firered_data::battle::StatKind` 是同一份、背包列表绘制抽成
两边共用的 `draw_bag_list`、队伍界面（布局/贴图/行走）是 `crate::party_menu` 与
`bench_cursor_move` 的既有实现。**没有**复用到的只有单打的 `Battle::use_item`
控制流本身（它写死了"目标是首发"，且单打没有目标选择），所以双打这一侧是薄薄一层分派。

## 3. 顺带修的旧账：队伍行与 live battler 不同步

`player_party` 是 `Mon` 的克隆（战斗开始时拷的），在场者真正的状态在
`player[slot]`。此前只有 `finish_double` 会写回**两只在场者**，于是：

- 受过伤又换下去的 mon，它的队伍行还是开场满血 → 战斗结束写回时**白回满**；
- 板凳成员被道具治了/复活了，也写不回去（`finish_double` 只写两只在场者）。

现在：`store_battler`（`:4683-4697`）在**换人、倒下**时把 live 状态写回队伍行，
`update_ui` 每帧再镜像两只在场者（`:5879-5883`），`finish_double` 把**整份
`player_party`** 写回、在场两只仍以 live 覆盖（`game.rs:9794-9826`）。

## 4. 测试（`tests545`，九条；撤销即红两条）

| 用例 | 断言 |
| --- | --- |
| `the_bag_slot_opens_the_item_list` | 光标走到 BAG 后 A 开列表；B 关掉后回行动菜单、什么都没提交 |
| `a_potion_heals_the_partner_off_the_item_screen` | 队伍界面 Down 到搭档 → A：搭档 40→60（live 与队伍行同时）、道具 -1、消息是 `%s's HP was restored…`、回到背包 |
| `a_potion_can_heal_a_bench_mon` | Down×2 到板凳 → A：板凳 30→50，两只在场者不动，回合过后仍是 50 |
| `a_revive_wakes_a_fainted_mon` | 复活的倒下搭档回到半血（live + 队伍行），道具清零 |
| `an_x_item_goes_to_the_acting_battler` | X ATTACK 落在被指挥的 slot 0（+1），搭档不变；B 出去后仍占这一回合 |
| `a_ball_is_blocked_in_a_trainer_battle` | "blocked" 消息、球数不变、没排队任何动作、相不变 |
| `an_unusable_item_is_refused` | TOWN_MAP → "It won't have any effect."，道具留着 |
| `an_item_spends_the_battlers_turn` | 关背包后 `pending[0].is_item` 且 phase = `Choose{slot:1}`；回合结算时道具**不再印一遍**也不重复生效 |
| `the_bag_and_item_screens_draw` | 背包面板画在战斗画面之上（面板外 0px 变化）；道具选人整屏换掉战斗画面 |

**撤销即红**（人工验证）：
- 去掉在场者同步（`if let Some(active) = …` 恒不成立）⇒ 3 条 FAILED
  （搭档喂药、回合归属、复活）；
- 关背包时不落 `B_ACTION_USE_ITEM`（只 `after_action`）⇒ 3 条 FAILED
  （X 道具、板凳喂药、回合归属）。

原有用例改动只有一处：`manual_switch_consumes_turn_and_writes_back` 原来把
"血少的首发"写在队伍行上（`player_party[0].hp = 1`），现在改写在 live 那只
（`player[0].mon.hp = 1`）——这正是本轮的修法：**live 才是真值**。

## 5. 验证（本轮实测）

| 电池 | 结果 |
| --- | --- |
| `cargo test` | **1074 通过**（app 845 + data 229），基线 1065 + 新增 9 条 |
| `cargo test --features audio -p firered-app` | **853 通过**（基线 844 + 9） |
| visual oracle（`--output /tmp/m545-vo`，19 场景） | 十八个 **0px** + `summary_flip` **26px = 0.0677%**（带排除，未改 `SCENE_EXCLUDE`）；`double_battle` **0px**；校准 3/3（`rom_self_zero` / `ours_self_zero` = 0px，`injection_detected` = 64px） |
| `scripts/content_regression.py`（`/tmp/m545-content`） | **13/13** pass |
| `scripts/playthrough_frlg.py`（`/tmp/m545-play`） | m01–m05 全到（`{"status": "pass", "reached": ["m01"…"m05"]}`） |

oracle 的 report 抄在本目录 `report.json`。

## 6. 截图

`docs/regression-m545/*.png`（本目录 `shots.py` 重跑同一场 Route 12 年轻夫妇双打：
两个 Lv20 首发先打两回合，让搭档挨到伤）：

| 图 | 内容 |
| --- | --- |
| `1-bag-open.png` | 行动菜单 BAG → 背包列表盖在战斗画面上（POTION x3、B:back） |
| `2-item-target.png` | 用药后的队伍界面：双打布局 + "Use on which POKéMON?"，光标在搭档（SQUIRTLE 41/47） |
| `3-item-used.png` | 回到背包：POTION x2、框里是原作的 `SQUIRTLE's HP was restored by 6 point(s).`，搭档血条补满 |
| `4-turn-spent.png` | B 关背包：道具成了 slot 0 的行动，slot 1 的菜单打开（"What will SQUIRTLE do?"） |

## 7. 未做 / 欠账

- **球只到"训练家挡下"**：本端口的双打（Route 12 与 Trainer Tower）全是训练家战，
  没有野生双打，所以球的双打分派（`Cmd_handleballthrow` 的投球链）没有可跑的路径。
  另外**消耗口径与单打保持一致**（挡下不消耗），而原作是在背包流程里
  `BattleUseFunc_PokeBallEtc` → `RemoveBagItem` 就先扣掉了（`item_use.c:737-747`）——
  这是 M320 单打就定下的口径，本轮沿用，记在这里备查。
- **Ether/PP-UP 的选招式菜单**：队伍界面之后原作还要选"哪一招"（`monMoveIndex`），
  双打这一侧只有队伍界面，PP 类道具会回 "It won't have any effect."；单打那边有
  `BattlePhase::MoveSelect` 的 PP 选择器，接过来是下一刀。
- **背包界面本身仍是占位实现**（两段文字列表 + "B:back"），与单打同一块面板——
  原作的背包（口袋标签/图标/说明窗）整块未复刻，见 `FIDELITY_AUDIT` 的 §4。
- 敌方 AI 不会用道具背包（原作 AI 有 `AI_ITEM_*` / `BattleUseFunc_*` 的敌方分支，
  `battle_main.c:4173-4224`）——未接。
- `summary_flip` 的 26px（M542 结论）仍在 `SCENE_EXCLUDE`，未动。
