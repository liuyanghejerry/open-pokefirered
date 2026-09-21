# M868 — 对战中用道具（伤药）那一链：原作形状、端口的落地，以及第一次配对

日期：2026-09-21。范围：`crates/firered-app/src/battle.rs`（药类道具走聚会话屏 +
箱内血条爬行 + 原作台词）、`crates/firered-app/src/game.rs`（受影响的既有测试）、
`crates/firered-data/src/pokedex.rs` + `crates/firered-app/src/debug_srv.rs`
（`give_pokemon` 的 `hp` 固定装置）、`tools/mgba/visual.lua`（`set_hp` 固定装置）、
`scripts/visual_oracle.py`（场景接线）、`docs/regression-m868/`（证据）。

## 0. 缺口

`visual_oracle.py` 的 45 个场景里，战斗相关的只有入场/出场/招式动画/双重战斗——
**"对战中用道具"完全没有像素门控**，而这是前期每个道馆战都会用到的一屏。

## 1. 原作那条链（照源码读出来的形状）

用道具一次，原作走的是"背包 → 聚会话屏 → 箱子内血条 → 台词"三段：

| 步 | 原作 | 行 |
|---|---|---|
| 1 | 背包里选中药 → `BattleUseFunc_Medicine` → `ItemUse_SwitchToPartyMenuInBattle` → 聚会话屏 | src/item_use.c:788-810 |
| 2 | `EnterPartyFromItemMenuInBattle`：`PARTY_ACTION_USE_ITEM` + `PARTY_MSG_USE_ON_WHICH_MON`（"Use on which POKéMON?"） | src/party_menu.c:5875-5900 |
| 3 | 选中某只 → `ItemUseCB_Medicine`：能治则 `Task_DoUseItemAnim` + `ExecuteTableBasedItemEffect_`；不能治则 `DisplayPartyMenuMessage(gText_WontHaveEffect)` **留在聚会话屏**（不消耗、不走回合） | :4427-4462 |
| 4 | `PartyMenuModifyHP(slot, +1, 治好的点数, Task_DisplayHPRestoredMessage)` | :4450-4462 |
| 5 | `Task_PartyMenuModifyHP`：**每帧 1 点**移动箱子里的 HP 并**写回 party**，落地时把 `tHP - tStartHP` 转成十进制 | :1674-1690 |
| 6 | `Task_DisplayHPRestoredMessage` → `gText_PkmnHPRestoredByVar2` = `"{STR_VAR_1}'s HP was restored\nby {STR_VAR_2} point(s).{PAUSE_UNTIL_PRESS}"` | :4525-4537，strings.c:287 |
| 7 | `Task_ClosePartyMenuAfterText`：一次按键关掉聚会话屏，回合交给对手 | :4539-4548 |

**这份 savestate 是教学战**（`trainerbattle_earlyrival … RIVAL_BATTLE_TUTORIAL`，
M867 §1），它给这条链加了两条自己的东西，都实测到了：

* 聚会话屏**第一次**打开会放 Oak 的旁白（`FirstBattleEnterParty_*`，
  `FIRST_BATTLE_MSG_FLAG_PARTY_MENU` 一置位就只放一次）——`gText_OakImportantTo
  GetToKnowPokemonThroughly`（party_menu.c:2600-2608）；页掉它之后第二次进屏
  就是干净的 "Use on which POKéMON?"；
* **POTION 专属**的 Oak 提示（`CompleteWhenChoseItem` 里 `ITEM_POTION` 分支 →
  `PrintOakText_KeepAnEyeOnHP`，battle_controller_oak_old_man.c:389-395），
  所以场景用 **SUPER POTION（22）** 绕开它；
* 教学战里玩家宠**不吃伤害**（`Cmd_accuracycheck`/`Cmd_critcalc` 的
  `BATTLE_TYPE_FIRST_BATTLE` 守卫，battle_script_commands.c:1007-1014/1195-1210）——
  实测连打 22 个回合 CHARMANDER 仍是 20/20，所以"血条回满"必须靠**把 HP 打低**
  的固定装置（本轮新加的 `set_hp`）。

## 2. 端口对照表（改前 → 改后）

| 原作 | 端口改前 | 端口改后 |
|---|---|---|
| 药类道具 → 聚会话屏选人 | 直接对**出战的那只**生效，印 `"{玩家} used\n{道具}!"` + 效果行 | `use_item` 把药类交给 `item_party`（聚会话屏），台词是原作那条 |
| 聚会话屏的 "Use on which POKéMON?" | 只有 PP 类道具（ETHER/PP-UP）会开 | 药类也开（同一条 `party_menu::draw` 路径） |
| 箱子里的 HP 逐帧爬 | 没有（装箱子直接跳变；爬的是**战斗血条** `hp_anim`） | `item_party_hp` 每帧 1 点、边爬边写回 party（和原作一样） |
| `"{mon}'s HP was restored\nby {n} point(s)."` | 无（用 `bag_use` 表里的字段式文案） | 落地时印在聚会话屏的台词带里 |
| 治不了：留在屏上、不走回合 | 直接印一行、道具不消耗 | 台词带里印 `It won't have any effect.`，**屏不关、回合不走**；再按键只清台词（可以换一只） |
| 用掉了：一次按键关屏、回合交出去 | 立刻 `item_turn_to_enemy()` | 台词带那条按一次键才关屏并把回合交给对手 |

固定装置（两侧各一个，都是为了"有东西可治"）：

* ROM 侧 `tools/mgba/visual.lua` 新增 **`set_hp <slot> <hp>`**（写 party 的
  +0x56，非加密区，2 字节；就是 `gPlayerParty` = 0x02024284）+0x56）；
* 端口侧 `give_pokemon` 新增 **`hp`** 字段（`MonMeta.hp`，落在
  `debug_give_pokemon` 里，`min(max_hp)` 夹一下）。

## 3. 落地的代码

`crates/firered-app/src/battle.rs`：

* 新字段 `item_party_hp: Option<(slot, shown, target, recovered)>`（箱子血条爬行）、
  `item_party_line: Option<String>`（台词带那行）、`item_party_used: bool`
  （这行是"用掉了"还是"治不了"——决定按一次键是关屏走回合还是只清行）；
* `ItemUseCB_Medicine` 的端口版 `apply_medicine()`：按槽位 clone（槽 0 用战斗的
  活体拷贝，并把战斗侧的状态镜像写进去，保住 M 系的 FULL_HEAL 语义）→ 共享效果表
  `bag_use::apply_item_to_pokemon` → 消耗/爬行/台词；
* `tick_item_party_hp()`：每帧 1 点（`Task_PartyMenuModifyHP` 的 `tHP += tHPIncrement`），
  写回 `party[slot].hp`（槽 0 同时写 `player.hp`），落地时拼
  `"{mon}'s HP was restored\nby {n} point(s)."`；
* `BattlePhase::BagMenu` 每帧先跑这个爬行（原作里它是个 task，不看输入）；
* `item_screen_input`：台词带在场时接管输入——"用掉了"→ 关屏 + `item_turn_to_enemy()`；
  "治不了"→ 只清台词（原作 `DisplayPartyMenuMessage(…, TRUE)` 之后仍在选人）；
* `use_item` 的药类分支从"立即生效"改成"开聚会话屏"；
* 调试状态把聚会话屏的台词带也算成"盒子里的字"（`battle.message` / `battle.msg`
  在话屏在场时给 `item_party_line`）——playthrough 的 `use_battle_item` 就是靠
  `msg` 里的 "…restored by {n} point(s)." 认出治疗点数的（这一步被照出来两次：
  第一次话屏的字没进 `msg`，第二次爬行期间还吃按键、于是不断重启爬行、
  点数永远看不到）。


## 4. 单测

* 既有四条跟着改（**断言没放松**，只跟着新流程走）：
  `battle::tests::potion_on_full_hp_is_kept`（先开屏再 `apply_medicine`，治不了的那行
  进 `item_party_line`）、`battle::tests::full_heal_cures_any_battle_status`（同上，
  另证状态被治好）、`game::tests::potion_heals_in_battle`（多了"选人"的一次 A + 爬行帧）、
  `game::tests::roamer_outcomes_track_decomp`（这条是被**治不了的语义**照出来的：
  第一版把"治不了"也当成了用掉，于是收服后的回合被多推一次、玩家宠被打死、
  收服结果被覆写成 Lost——修成原作那样"治不了不走回合"之后恢复）；
* 新增一条钉住节拍（见 §7）。

## 5. ROM 侧的实测（探针，`/tmp/m868/`）

用 `tools/mgba/visual.lua` + 自写的临时 Lua 探针（`recon6.lua`）把这条链拍成
连续帧（`shot` 每条恰好推进 1 帧，所以 90 条 `shot` = 90 连续帧）：

| 时刻 | 画面 |
|---|---|
| 站起来选 | 聚会话屏 + "Use on which POKéMON?" + 箱子 HP `8/20` |
| +1…+2 帧 | 箱子 HP 开始爬（`11/ 20` → `19/ 20` → `20/ 20`，**1 点/帧**）|
| 同时 | 台词带清空、开始打字：`C` → `CH` → … → `CHARMANDER's HP wa…` |
| 打字完 | `"{mon}'s HP was restored\nby {N} point(s)."` 停住等按键（`{PAUSE_UNTIL_PRESS}`）|
| 台词带位置 | y ≥ 100 的弹窗带（聚会话屏自己的那条），战斗血条**不**参与 |

（原始帧：`docs/regression-m868/frames/r6b_*.png`；`recon6.lua` 的日志
`recon6.tsv` 记了 `hp=8 → 20` 的跳变点。）

## 6. 第一次配对（场景已接线、**未注册**）

`scripts/visual_oracle.py` 里已经有了完整接线（ROM 侧 `rom_use_potion_scene_lines`
+ 端口侧驱动 + 常量 `MOVE_ITEM_*`），但**没有进 `SCENES`**：第一次跑
`--scenes bedroom,battle_use_potion` 的结果是 **7354 px / 19.15%，bbox [10,36,238,158]**，
两边根本没落同一个状态：

* ROM 那张拍到了 **"Foe SQUIRTLE used TACKLE!"**（12 次 A 把旁白页完之后又
  一路页过了选人、把回合推到了对手那一半）；
* 端口那张还停在 **动作菜单**（"What will CHARMANDER do?"，光标在 BAG，
  HP 已经是固定装置给的 `8/20`——端口侧 `hp` 字段是生效的）。

两边各自的**逐帧证据**都在（`docs/regression-m868/frames/`：`rom_*`/`ours_*`
与合成图），差的只是把两边的驱动收敛到同一格：ROM 要按旁白的页数（2 页）和
`{PAUSE_UNTIL_PRESS}` 重新数 tap，端口要等聚会话屏真的打开再按键（第一次跑里
`tap("a")` 没把背包打开）。这条没有在本轮完成。

## 7. 电池（全量）

`bash scripts/battery.sh --out /tmp/m868-battery --rom-sav /private/tmp/m851b/rom.sav`：

| 阶段 | 结果 | 耗时 |
|---|---|---|
| app_tests | PASS（**1315 passed / 0 failed / 10 ignored**，含本轮新增的那条） | 48s |
| data_tests | PASS（**313 passed**） | 3s |
| web_check | PASS | 3s |
| content | PASS（37/37） | 41s |
| oracle（45 场景，严格） | PASS | 262s |
| **playthrough** | **PASS（13/13）** | 691s |
| boot / title / menu | PASS | 24s / 70s / 41s |
| field_move / level_up / dex / evolution | PASS | 294s / 10s / 14s / 21s |
| coverage / coverage_calibrate | PASS | 1s / 7s |
| story_text / pokemon_data / trainers_data / field_moves_table / move_anim | PASS | 0s / 1s / 0s / 0s / 0s |
| blocking | REPORT（不当闸门） | 0s |
| **合计** | **exit 0** | **25 分 31 秒** |

playthrough 这一条本轮修了**三次**才绿，每次都是被药类道具的新流程照出来的：

1. `POTION gained nothing`（话屏的台词带没进调试状态的 `msg`，harness 认不出治疗点数）；
2. 同一个错（爬行期间还吃按键、于是不断重启爬行、点数永远停在 0）；
3. 修完之后：`Task_PartyMenuModifyHP` 期间**不收输入**（原作的 task 把聚会话屏的
   处理函数换掉了，party_menu.c:1703）+ `msg` 在话屏在场时给台词带 → **PASS**。

## 8. 还欠的 / 不确定

* **场景没进 `SCENES`**（§6）：driving 收敛 + 血条爬行的帧对位（1 点/帧、
  起点是"箱子当时显示的旧值"）都还没验到 0 px。这是本轮最大的欠账。
* **单测里"爬行节拍"那条**：`the_party_screens_heal_crawls_a_point_a_frame`
  （§4 末尾）钉住了 `1 点/帧` + `落地才印台词`；原作语义按 §1 的行号实现。
* **`Task_DoUseItemAnim`**（用道具时聚会话屏上那道道具图标动画）端口没建模：
  §5 的帧里没稳定看到它，但源码里 `ItemUseCB_Medicine` 是先调它的
  （party_menu.c:4459），真要逐帧对齐得补。
* **双重战斗**（`double_battle.rs`）有自己的一套背包/道具流程，没跟着改。
* **`gText_WontHaveEffect` 的收尾**：端口的"治不了"只清台词，原作还会
  `ScheduleBgCopyTilemapToVram(2)`（无害），但"治不了之后光标能不能换一只"
  这条没逐帧验。
