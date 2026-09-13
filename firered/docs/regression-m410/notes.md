# M410 — 玩家一侧的"浮动"：行动菜单的 DoBounceEffect

M402/M403 当时把"FIGHT 列表打开时血条框整体上移 1px"当成静态相位差，用
`player_box_y - (phase == MoveSelect)` 硬编码掉了。真身是**原作的行动菜单每帧调**
`DoBounceEffect(gActiveBattler, BOUNCE_HEALTHBOX/BOUNCE_MON, 7, 1)`
（src/battle_controller_player.c:223-224 HandleInputChooseAction），血条框与宝可梦
一起做正弦浮动。

## 原作的参数（src/battle_main.c DoBounceEffect + SpriteCB_BounceEffect）

```c
sSinIndex = (BOUNCE_HEALTHBOX) ? 128 : 192;   // 0 / -1（正弦表的起点）
sDelta = 7;  sAmplitude = 1;
// 每帧：y2 = Sin(sSinIndex, 1) + 1;  sSinIndex = (sSinIndex + 7) & 0xFF;
```
`Sin(index, amp) = (gSineTable[index] * amp) >> 8`（src/trig.c:514，Q8.8 正弦表）
⇒ `y2 ∈ {0, 1, 2}`，半周期 = 128/7 ≈ **18 帧**（全周期 ≈ 36 帧）。

## ROM 逐帧量到的东西（action menu 状态，shots 每 2 帧、共 160 帧）

- 玩家宝可梦的橙色包围盒 y 在 69 ↔ 70 之间跳（半周期 18 帧 ✓ 与 128/7 吻合）；
- 玩家血条框的米色上缘同样 78 ↔ 77 ✓（同一个正弦，相位与精灵不同——框从 128 起、
  精灵从 192 起）；
- 对手一侧（SQUIRTLE / 敌血条框）**不动** ✓（对手控制器没有 DoBounceEffect）。

## 相位锚点（oracle）

- 行动菜单帧：菜单开后 **60 帧**（ROM 的 `wait 60`）。此时精灵 index = 100、
  框 index = 36，`y2` 都 = **1** —— 正是我们此前标定的位置（所以那一帧是 0px）。
- 招式列表帧：菜单后 **154 帧**（+`hold A 4` + `wait 90`）。
- 实测的 0px 窗口（我们侧驱动、逐帧扫）：t = 55..63（9 帧宽，稳健）；把 Rust 侧驱动
  的等待改成 `g.step(48)`（tap 自带 13 帧、浮动在 tap 第一帧开始）后落在 t = 60 ✓。

## 实现

- `SINE_TABLE`（256 项，从 src/trig.c 抄表）+ `sin_scaled`；
- `bounce_index(t, is_mon)` = 192/128 + 7t（mod 256）；
- `Battle.bounce_t: Option<u32>`：intro→menu 那一帧置 0；只在
  Menu/MoveSelect/BagMenu/SwitchMenu 期间走表（原作选定动作时 EndBounceEffect）；
- `bounce_off(is_mon) = y2 - 1`（标定相位 y2 = 1 为 0），血条框的美术+**全部字段**与
  玩家精灵都用它；**M403 的硬编码随之删除**。

## 复测

| 场景 | 结果 |
|---|---|
| battle_oaks_lab_rival | **0px**（t = 60 与 ROM 同相） |
| battle_moves | 353px（与 M409 持平；剩余是招式列表相位下 ROM 与我们模型仍差一步） |
| 其余六场景 | 0px |
| 校准 | 3/3 |

`rom_bob_phases.png`：ROM 自己两帧的玩家宝可梦区域并排——行动菜单帧 y69、招式列表帧
y70，一眼可见浮动。
