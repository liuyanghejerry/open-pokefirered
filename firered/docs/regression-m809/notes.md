# M809 — 秘传技从队伍菜单用出来（CUT / ROCK SMASH / STRENGTH 走原作脚本）

## 缺口

队伍菜单里选一只会秘传技的宝可梦，动作窗里有那一行（`SUMMARY / CUT / … / ITEM /
CANCEL`，M452 起就按原作的 `SetPartyMonFieldSelectionActions` 排好了），但**按下 A
什么也不发生**：`battle.rs` 那一行一直写着 `// The field-move flows are still to
build.`。原作里这是玩家实际用的那条路（POKéMON → CUT），跟"对着树按 A"是两条入口、
同一段脚本。

## 原作形状（本次照抄的对象）

`CursorCB_FieldMove`（src/party_menu.c:3905-3990）三道关，顺序不能换：

1. **徽章**：`fieldMove <= FIELD_MOVE_WATERFALL` 的七个是秘传技，要
   `FlagGet(FLAG_BADGE01_GET + fieldMove)` —— 按 `sFieldMoves` 的下标算：
   FLASH→BADGE01、CUT→BADGE02、FLY→BADGE03、STRENGTH→BADGE04、SURF→BADGE05、
   ROCK SMASH→BADGE06、WATERFALL→BADGE07。没有就印
   `gText_CantUseUntilNewBadge`（"This can't be used until a new BADGE is
   obtained."）。
2. **该招式的 `SetUpFieldMove_*`**：看眼前一格有没有对应对象
   （`CheckObjectGraphicsInFrontOfPlayer` 顺便把 `gSpecialVar_LastTalked` 写成那个
   对象的 localId），成不成决定后面印哪一句
   （`sFieldMoveCursorCallbacks`，src/data/party_menu.h:1168-1182：CUT 是
   `PARTY_MSG_NOTHING_TO_CUT`＝"There's nothing to CUT."，其余是
   `PARTY_MSG_CANT_USE_HERE`＝"Can't use that here."）。
3. **成了**就关掉队伍页（`gPartyMenu.exitCallback = CB2_ReturnToField`）并跑
   `ScriptContext_SetupScript(EventScript_FldEff…)`
   （src/fldeff_cut.c:180、fldeff_rocksmash.c:120、fldeff_strength.c:31）。

那段 `EventScript_FldEffCut` 本身很短：

```
EventScript_FldEffCut::
	lockall
	dofieldeffect FLDEFF_USE_CUT_ON_TREE
	waitstate
	goto EventScript_CutTreeDown      ← 就是 M808 接好的倒下 + removeobject
	end
```

## 落地

1. **抽取器**（`scripts/extract_object_scripts.py`）：`engine` 表（引擎自己启动的
   脚本，M706 起就有了）加上四个 `EventScript_FldEff*`。它们只被 C 代码
   `ScriptContext_SetupScript` 叫到，地图数据里一个引用都没有，闭包走不到 ——
   跟当年 `EventScript_AfterWhiteOutHeal` 的情形一样。产物：CUT / ROCK SMASH /
   STRENGTH 三条 **runnable**，FLASH 仍被 `animateflash` 挡着
   （端口得先有那条命令，所以它留在缺口里，见下）。
2. **数据**（`firered-data/src/party_menu.rs`）：`field_move_index`、
   `HM_FIELD_MOVES = 7`、`field_move_badge`（`FLAG_BADGE{:02}_GET`）与三条文案
   （`CANT_USE_UNTIL_BADGE` / `NOTHING_TO_CUT` / `CANT_USE_HERE`）。
3. **菜单**（`battle.rs`）：新的 `MenuAction::FieldMove(名字, 队伍槽)`；动作窗里按下
   A 就把那一行的**招式名**（行标签就是招式名）连同当前成员发给场地。
4. **场地**（`game.rs`）：`field_move_from_party` 按上面三道关走。CUT / ROCK SMASH /
   STRENGTH 三种障碍各自起原作脚本，`owner` 就是眼前那个对象 —— 这正是原作的
   `gSpecialVar_LastTalked`，所以脚本里的 `applymovement VAR_LAST_TALKED` /
   `removeobject VAR_LAST_TALKED` 都落到对的物件上。**其余八行保持"什么也不做"**：
   端口还没建它们的流程（FLY 的地图页、SURF、TELEPORT/DIG 的确认问句…），
   按项目一贯的规矩，宁可不动也不印一句原作不会给的拒绝。
5. **顺带把 STRENGTH 真正接上**：推石头原本只看"队伍里有没有会 STRENGTH 的"，
   原作看的是 `FLAG_SYS_USE_STRENGTH`（`TryPushBoulder`，
   src/field_player_avatar.c:623-626），而这个旗标正是 `EventScript_UseStrength`
   置的（用 STRENGTH 时；换图 / 白光时由 `ClearTempFieldEventData` 清掉，
   src/event_data.c:55）。现在两条入口（队伍菜单、对着石头按 A 走
   `EventScript_StrengthBoulder`）都会把它抬起来，推石头的门也只看它。
6. **修掉一个真 bug：同标签的多个对象分不清**。`VAR_LAST_TALKED` 原先解析成
   "owner 的脚本标签"（`script_handle`），而 `scene_object` 按标签找**第一个**匹配
   ——Route 2 有四棵 `EventScript_CutTree`，于是砍第二棵会把第一棵删掉（旗标、
   位置全错）。原作靠的是 **localId 数字**：`mapjson` 给一张图的每个对象按表内
   序号编号（1 起，tools/mapjson/mapjson.cpp:415-416），引擎把它抄到对象事件上
   （`objectEvent->localId = template->localId`，
   src/event_object_movement.c:1362），`VAR_LAST_TALKED` 存的就是这个数。端口现在
   也照这个编号给每个 `Npc` 记 `local_id_num`（对象表序号 + 1），`scene_object`
   先认数字，`script_handle` 的 `VAR_LAST_TALKED` 也改成回数字（没有编号的对象才
   回落到标签）。

## 测试

- `game.rs::the_party_page_uses_the_roms_field_moves`（新）：没有徽章 → 页面留一行
  `This can't be used until a new BADGE is obtained.`、树不动；有徽章但眼前没树 →
  `There's nothing to CUT.`；都有 → 页面关掉、脚本跑完、树没了、`FLAG_TEMP_13` 抬起。
- `game.rs::strength_from_the_party_page_arms_the_boulder_push`（新）：没用 STRENGTH
  推不动 → 队伍菜单选 STRENGTH（脚本置旗标 + 那句提示）→ 推一格 → 换图旗标清掉。
- `game.rs::the_cut_tree_in_front_is_the_one_that_falls`（新）：Route 2 的五棵树里
  砍**第二棵**，倒的是它、其余四棵都在；旗标也只看 `FLAG_TEMP_13`。同一处把机制
  本身写清楚：`scene_object("EventScript_CutTree")` 在这张图上是多义的（落到第 1 棵），
  `scene_object("2")` 才唯一。
- 既有五处"给宝可梦学 STRENGTH 再推"的单测改成按原作的旗标驱动
  （`g.set_flag("FLAG_SYS_USE_STRENGTH")`）；`warden_trades_hm04_for_the_gold_teeth`
  改成**对着石头按 A** 用一次 STRENGTH（真按键、走脚本）再推。
- 内容回归新增 `party-menu-cut-runs-the-field-move`：真按键 START → POKéMON →
  CUT 行，先验没徽章时页面不关、树不动，再置徽章重来一遍，最后走过头顶那格。
- 审计：`applymovement` 1977 处 0 缺；`extract_object_scripts.py --check` 为
  "up to date"。

## 还欠的（下一轮的候选）

- `EventScript_FldEffFlash` 被 `animateflash` 挡住；FLASH / TELEPORT / DIG /
  SWEET_SCENT / SOFTBOILED / FLY / SURF / WATERFALL 这八行仍是"按下 A 没反应"。
  端口里 FLASH/TELEPORT/SWEET_SCENT/SOFTBOILED 的**内里**其实已经有了
  （`use_bag_item_on_mon`），欠的是按原作的门与提示把它们接到队伍页上。
- `dofieldeffect FLDEFF_USE_*` 目前是空操作：原作那里是"把宝可梦放出来"的一整拍
  （`Task_ShowMon_Outdoors`：窗口擦开 → 宝可梦滑进来 → 叫声 → 滑走 →
  `SE_M_CUT`，以及 `GAME_STAT_USED_CUT` 计数）。这一拍值得单独一轮。

## 电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1227 passed / 0 failed / 5 ignored**（本轮 +3） |
| `cargo test -p firered-data --lib` | **307 passed** |
| `scripts/content_regression.py` | **34/34**（新增 `party-menu-cut-runs-the-field-move`） |
| `scripts/playthrough_frlg.py` | **13/13**（493.3 s，439 场战斗 / 12 次全灭重来） |
| `scripts/verify_script_coverage.py` | 0 problems；`--calibrate` 4/4 |

内容回归跑了两遍（localId 改动前后各一次），两遍都 34/34；第二遍才是最终代码。
