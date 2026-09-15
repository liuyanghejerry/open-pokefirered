# M543 — 双打画面收尾：换人球条（做）+ 目标四格循环 / BAG（未做，附原作规则）

## 1. 换人时的球条 —— 已实现

**原作**：`CreatePartyStatusSummarySprites`（`src/battle_interface.c:1078-1135`）是**按
battler 建**的（谁换上来就给谁建一条），双打与单打的差别只有一处：

```c
if (!isSwitchingMons || GetBattlerPosition(battlerId) != B_POSITION_OPPONENT_RIGHT) {
    ...
    else {                       // 对手侧
        if (!isSwitchingMons || !IsDoubleBattle()) x = 104, y = 40;
        else                                       x = 104, y = 16;   // :1103-1113
    }
}
```

即**双打里换人时，对手那条球条比开场高 24px（y = 16 对 40）**；玩家侧仍是
(136, 96)，而**没换人的那一侧根本不会被创建**（不是"建了再藏"）。

**端口**：
- `battle.rs` 的 `PartyTray` 增 `foe_bar_y`（默认 40）+ `with_foe_row()`，`draw_party_tray`
  用它当对手那条的 y（`:10088`）；
- `double_battle.rs` 增 `show_switch_tray(side)`：建一条新球条（球的状态照当前队伍），
  **让没换人的那一侧立刻"已经淡完"**（`hide` 记在 t=0，再把时钟推到 32 帧的混合之上），
  换人那一侧从此刻开始自己的 32 帧淡出；对手换人时 `foe_bar_y = 16`，玩家换人时 40；
- 调用点：玩家换人（`HandleAction_Switch` 的落地处）与强制换人/替补上场
  （`force_switch`）。

**测试（撤销即红）**：`tests543::a_switch_in_puts_the_party_tray_back_up`
（玩家换人后：本侧 alpha = 1.0、对手侧 alpha = 0.0、`foe_bar_y = 40`、PIDGEY 已上场）、
`tests543::a_foes_replacement_sits_its_tray_row_at_16`（对手换人：`foe_bar_y = 16`、
对手侧 alpha = 1.0、玩家侧 alpha = 0.0）。去掉调用点后第一条即 FAILED（已验）。

## 2. 目标选择的四格循环 —— 未做（规则已抄好）

**原作**：`sTargetIdentities`（`src/battle_controller_player.c:171`）
= `{PLAYER_LEFT, PLAYER_RIGHT, OPPONENT_RIGHT, OPPONENT_LEFT}`；`HandleInputChooseTarget`
（`:319-470`）里 LEFT/UP 在表里**往前**走、RIGHT/DOWN **往后**走（`:357-419`），
每一步跳过：不存在的 battler（`gBattlersCount`）、**自己**（除非当前招式的 target 带
`MOVE_TARGET_USER_OR_SELECTED`，`:378-390`）、以及 `gAbsentBattlerFlags` 标记缺席的格子；
选中者由 `SpriteCB_ShowAsMoveTarget` 每 8 帧眨眼、它的血条框同时按
`DoBounceEffect(…, BOUNCE_HEALTHBOX, 15, 1)` 摆动（`:326`）。

**为什么没做**：端口现在的 `target_cursor` 只在**两只对手**之间切换，引擎的
`Action.target` 语义就是"对手槽位"——要让循环走到**搭档**（原作循环包含己方两只），
伤害/效果派发得先接受"目标是己方"（M535 记过同一件事）。这是引擎级的改动，本轮
时间不够，先留规则与行号。

## 3. BAG 槽 —— 未做（原因）

双打引擎没有背包相位（单打的 `BattlePhase::BagMenu` 与双打的动作/目标管线不同），
双打里用道具还要走"道具的目标选择"（原作双打可以用在四只中的任意一只上）。要接通
得把单打的背包流程移植进双打引擎并接上目标选择——本轮未做，**不是"原端口范围之外"**，
只是没排进来。

## 4. 证据帧更新（第 4 条）

`docs/regression-m543/double-{1..7}-*.png` 是用 M535 那个 `shots.py`（拷到本目录）在
**当前**端口上重跑的七帧。与 M535 当时那七张比：`1-tray`/`2-sendout` 0px，
`3-boxes` **3958px**、`4-move-list`/`5-target-lit` **2613px** —— 差的就是 M538 的框线
提取与 M540 的 `y2=0` 抬升（以及 M536 的性别符号）：现在这三张与 ROM 的 oracle 比对是
**0px**（见 `regression-m540/report.json` 的 `double_battle`），M535 那批是修之前拍的。
