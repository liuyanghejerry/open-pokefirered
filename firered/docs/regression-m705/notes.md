# M705 — 白屏醒来的恢复语（`Task_RushInjuredPokemonToCenter`）与治疗点语义

M703 把地面那句自造的横幅换成了原作的恢复语，但画法仍是端口自己的"顶部横幅"。
这一轮把它换成原作的那扇窗、配上黑屏与打字机，并补上 `SetWhiteoutRespawnWarp-
AndHealerNpc` 那两件被端口忽略的事：**醒来的位置**和**值班 NPC**。

## 一、原作是什么

`CB2_WhiteOut`（src/overworld.c:1545-1568）：淡出 120 帧 → `DoWhiteOut`
（扣钱、回复、`Overworld_ResetStateAfterWhitingOut`、
`SetWhiteoutRespawnWarpAndHealerNpc`、`WarpIntoMap`）→
`gFieldCallback = FieldCB_RushInjuredPokemonToCenter`。

`SetWhiteoutRespawnWarpAndHealerNpc`（src/heal_location.c:62-120）：

- 传送点是**中心自己那块砖**，不是"玩家治疗时站的地方"：普通中心 (7,4)、
  自己家 (8,5)、联盟 (13,12)、一岛 (5,4)、对战塔大厅 (4,11)；
- `SetWhiteoutRespawnHealerNpcAsLastTalked` 把 `sWhiteoutRespawnHealerNpcIds`
  里那一行的 localId（`LOCALID_VIRIDIAN_NURSE`、`LOCALID_MOM`…）写进
  `gSpecialVar_LastTalked`。

`FieldCB_RushInjuredPokemonToCenter`（src/field_screen_effect.c:454-462）锁住
移动，`Task_RushInjuredPokemonToCenter`（:387-449）：

1. 建一扇 **30×11 砖、位置 (0,5)** 的窗（`sWindowTemplate_WhiteoutText`，:21-30），
   填 0、`Menu_LoadStdPalAt(15)`；
2. 用 `PrintWhiteOutRecoveryMessage` 印 `gText_PlayerScurriedToCenter`
   （src/strings.c:961，三行）或自家版 `gText_PlayerScurriedBackHome`（:962）——
   判据是白屏点是否等于 `HEAL_LOCATION_PALLET_TOWN` 那一行；颜色是
   `sWhiteoutTextColors`（透明底 / 白字 / 深灰影，:32），笔位 (2,8)，
   `letterSpacing 1`，**`canABSpeedUpPrint = FALSE`**（按不掉，只能等打完）；
3. 打完 → 玩家 `ObjectEventTurn(DIR_NORTH)` → `FadeInFromBlack` →
   `ScriptContext_SetupScript(EventScript_AfterWhiteOutHeal)`（护士的
   "First, you should restore your POKéMON to full health." + 治疗动画 +
   "We hope you excel!" / 未过 Brock 时 "You should buy some POTIONS…" + 鞠躬）。

## 二、这一轮做了什么

1. **数据层**：`scripts/extract_heal_locations.py` 多抽两张表 ——
   `sWhiteoutRespawnHealerNpcIds`（`healer`）与
   `SetWhiteoutRespawnWarpAndHealerNpc` 的醒来砖（`respawn`，按中心地图取
   (7,4)/(8,5)/(13,12)/(5,4) 四条规则）。`assets/heal_locations.json` 重生成
   （纯新增：20 行各加 `healer` + `respawn`）。
   `firered_data::heal_locations::HealLocation` 加 `respawn: Option<(i32,i32)>`
   与 `healer: Option<String>`。
2. **`whiteout()`**：醒来位置用该行的 `respawn`（不再用"治疗时站的那一格"），
   并按 `SetWhiteoutRespawnHealerNpcAsLastTalked` 把 `healer` 存进新的
   `last_talked_object`。`VAR_LAST_TALKED` 在**没有 owner** 时会回落到它
   （`script_object_arg`）——原作正是靠这个让白屏后的 `applymovement
   VAR_LAST_TALKED, Movement_Bow` 找到护士；这条现在打通了，虽然唤醒脚本本身
   还没接（见下）。
3. **恢复语按原作的窗**：新的 `whiteout_text` 状态 + `draw_whiteout_text`
   在黑屏上画 30×11 砖的窗（笔位 (2,48)），4 帧/字符（`speed = 1`）打出来，
   打完再停 16 帧（代替 `FadeInFromBlack`），然后玩家转向北、锁解开。
   横幅（`notice`）不再承担这句；`FieldCB_RushInjuredPokemonToCenter` 的
   `LockPlayerFieldControls` 也照做了：打字期间玩家动不了，按键也跳不过。
4. **驱动侧**：debug 状态多一个 `whiteout`（frame + text），新增条件
   `whiteout_done`；`scripts/frlg.py` 的 `st()` 一发现白屏计数上升就等它
   ——玩家在走路中途全灭时，harness 现在会先让唤醒语打完再继续（在这之前
   它会对着锁住的方向键猛按）。

## 三、单测

- `firered-data`：`the_table_has_the_towns_and_their_centres` 增补
  respawn/healer 断言（含自家 (8,5)+`LOCALID_MOM`、联盟 (13,12)）。
- `game::tests::the_whiteout_wake_up_holds_the_field_for_its_message`：
  在白屏点治疗 → 传送到别处 → 白屏 → 断言醒来砖 = (7,4)、
  `last_talked_object` = `LOCALID_ROUTE4_NURSE`、文本是中心版、
  打字期间按方向键**不动**、按 A **不跳过**、打完自动收尾且朝向 = 北、锁解开。
- `game::tests::a_whiteout_at_home_uses_the_house_tile_and_wording`：
  自家那一行 (8,5) + `LOCALID_MOM` + "scurried back home" 措辞。

## 四、电池

- `cargo test -p firered-app --lib`：**1161 通过**、0 失败、5 ignored。
- `cargo test -p firered-data`：**285 通过**（heal 表那条测试加了 respawn/healer 断言）。
- content regression：**23/23**（报告 `content_report.json`）。
- playthrough：**11/11 pass**，553 战、10 次白屏、`playthrough_report.json`
  （每一轮白屏都要穿过这句恢复语，10 次都过）。

## 五、还没做的（下一轮）

- **唤醒脚本**：`EventScript_AfterWhiteOutHeal` 不在端口语料里（它只被 C 代码
  引用，抽取器的闭包从地图对象事件出发），要接它得给抽取器加一张"引擎启动的
  脚本"表（种子标签 + 独立表），再让脚本执行器认这张表。护士的
  `EventScript_PkmnCenterNurse_TakeAndHealPkmn` 已经在语料里（被各地图护士脚本
  call 进来），所以只差外层那三句 msgbox 与 `applymovement VAR_LAST_TALKED`。
- `CB2_WhiteOut` 的 **120 帧淡出**与 `FadeInFromBlack` 的真时长（现在折进
  16 帧 hold）。
