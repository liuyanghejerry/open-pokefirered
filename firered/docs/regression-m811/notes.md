# M811 — 队伍菜单里其余「不需要眼前对象」的秘传技

## 缺口

M809 把 CUT / ROCK SMASH / STRENGTH 三行接上了原作脚本，其余八行还是"按下 A 没
反应"。这一轮把其中四行按原作的 `SetUpFieldMove_*` 接好：**FLASH / TELEPORT /
DIG / SWEET SCENT**。剩下四行仍是不动（理由见文末）。

## 原作形状（本次照抄的对象）

| 招式 | 原作的门 | 原作的提示 |
|---|---|---|
| FLASH | `SetUpFieldMove_Flash`（src/fldeff_flash.c:164-176）：`gMapHeader.cave` 且 `!FLAG_SYS_FLASH_ACTIVE` | 已点灯 → `PARTY_MSG_ALREADY_IN_USE`（`gText_InUseAlready_PM`＝"This is in use already."）；否则 `PARTY_MSG_CANT_USE_HERE` |
| TELEPORT | `SetUpFieldMove_Teleport`（src/fldeff_teleport.c:11-21）：`Overworld_MapTypeAllowsTeleportAndFly`（ROUTE / TOWN / OCEAN_ROUTE / CITY 四种，src/overworld.c:1240-1249）+ 存档里有回复点 | 先问 `gText_ReturnToHealingSpot`＝"Want to return to the healing spot used last in {地名}?"，YES 才 `Overworld_ResetStateAfterTeleport` + `SetWarpDestinationToLastHealLocation` |
| DIG | `SetUpFieldMove_Dig`（src/fldeff_dig.c:12-21）：`CanUseEscapeRopeOnCurrMap`（`gMapHeader.allowEscaping`） | 先问 `gText_EscapeFromHereAndReturnTo`＝"Want to escape from here and return to {地名}?"，YES 才 `Overworld_ResetStateAfterDigEscRope` + 脱出点 |
| SWEET SCENT | `SetUpFieldMove_SweetScent`（src/fldeff_sweetscent.c:26-32）**永不拒绝** | 没有拒绝语；`FldEff_SweetScent` 响 `SE_M_SWEET_SCENT` 后掷当前格的遭遇表 |

`{地名}` 是原作的 `GetMapNameGeneric(gStringVar1, mapHeader->regionMapSectionId)`
（src/party_menu.c:3943-3947）：**分区名**（"CERULEAN CITY"），端口的
`region_map::section_of_map(map).name` 就是它。

## 落地

- `firered-data`：`ALREADY_IN_USE`、`teleport_question(place)`、
  `dig_question(place)` 三条文案（都在 `party_menu.rs`，注释里带原作的 strings.c
  行号）；`SE_M_REFLECT`(=200) / `SE_M_SWEET_SCENT`(=229) 两个音效常量。
- `game.rs`：`field_move_from_party` 先处理这四行（徽章门照旧在最前，FLASH 要
  `FLAG_BADGE01_GET`）；TELEPORT / DIG 用端口的 `pending_choice` +
  `Dialogue::with_choice` 打开原作那句问句，新增两个 `ChoiceAction`
  （`FieldMoveTeleport` / `FieldMoveDig`）在 `resolve_choice` 里应 YES
  （B ＝ NO，站着不动）。SWEET SCENT 的掷表逻辑从 `use_bag_item_on_mon` 抽成
  `sweet_scent_encounter()`，两条入口共用。TELEPORT 的地图类型门是新的
  `map_allows_teleport_and_fly`；DIG 沿用端口既有的 `escape_warp`（即
  `allowEscaping` 的端口读法）。

## 测试

- `game.rs::the_party_page_runs_the_other_field_moves`（新）：
  - FLASH：暗洞里用一次 → 页面关掉、`flash_active` 抬起、画面不再暗；再开一次 →
    "This is in use already."；非洞窟 → "Can't use that here."（都带徽章）。
  - TELEPORT：路线图 + 有回复点 → 原作问句（含 "CERULEAN CITY"）→ YES → 落在
    华蓝中心；洞窟里（`MAP_TYPE_UNDERGROUND`）→ "Can't use that here."。
  - DIG：没有脱出点 → "Can't use that here."；给了脱出点 → 问句（含 "ROUTE 3"）→
    YES → 落在 3 号路。
  - SWEET SCENT：`SetUpFieldMove_SweetScent` 永不拒绝，草地格上反复用到掷出遭遇。
- 内容回归新增 `party-menu-teleport-goes-back-to-the-heal-spot`（真按键 START →
  POKéMON → TELEPORT → 问句里读到 "PALLET TOWN" → YES → 落回玩家的家）。

## 还没做的（下一轮候选）

- **SOFTBOILED / MILK_DRINK**：原作 `SetUpFieldMove_SoftBoiled` 先看使用者自己的
  HP（`curHp > maxHp / 5`），成了再选**给谁**用（`ChooseMonForSoftboiled` →
  `PARTY_MSG_USE_ON_WHICH_MON`）。端口有选人机制（`PartyPick`），但要把
  "用者是选中的那只、回复量按用者的最大 HP 半"这条做对。
- **FLY / SURF / WATERFALL**：FLY 要城都地图那套页面（端口有 `FlyTo` 与
  `region_map`，但队伍页这条入口还没接）、SURF/WATERFALL 要端口的冲浪与瀑布
  路径（目前只在按键路上有）。
- 还有 M808 起一直挂着的**「放出宝可梦」那一拍**：`dofieldeffect FLDEFF_USE_*`
  在原作里是 `Task_ShowMon_Outdoors`（窗口擦开 → 宝可梦滑入 → 叫声 → 滑出）。

## 电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1229 passed / 0 failed / 5 ignored**（本轮 +1） |
| `cargo test -p firered-data --lib` | **307 passed** |
| `scripts/content_regression.py` | **35/35**（新增传送那条） |
| `scripts/playthrough_frlg.py` | **13/13**（485.9 s，439 场战斗 / 12 次全灭重来） |
| `scripts/verify_script_coverage.py` | 0 problems |
