# M690 — 电梯踏板：按 A 走原作脚本，手写菜单退成后备

M689 让电梯的选层**脚本**整条跑通了，但端口还是「电梯地图上任意位置按 A → 开
手写 `ElevatorMenu`」，原作是**面朝踏板**（bg event 那一格）按 A → 跑
`…_EventScript_FloorSelect`（`GetInteractedBackgroundEventScript`，
src/field_control_avatar.c:462-512；`BG_EVENT_PLAYER_FACING_ANY` 对朝向不挑）。

## 改了什么

A 分支里那两行「电梯地图 → 开手写菜单」现在先看**面前那格**：

```rust
if let Some(menu) = ElevatorMenu::new(self.map.name()) {
    // 面前那格的 bg event 脚本能不能整条跑？
    let scripted = self.events.bg_at(fx, fy)
        .is_some_and(|b| object_scripts::is_trigger_runnable(&b.script));
    if !scripted { self.elevator_menu = Some(menu); return; }
}
// 能跑就往下走：通用的招牌分支 start_script(&script, None) 接手
```

于是：**面朝踏板按 A** → 原作的选层脚本（`lockall` → 现在在 N F 的窗口 →
多选窗口 → `setdynamicwarp` + 电梯抖动），手写菜单不开；**别处按 A** →
仍旧是手写菜单（这一条原作不会发生，留作后备，等三条手写电梯用例改写成
脚本驱动之后再退掉）。

## 测试

新增 `game::tests::elevator_pad_a_starts_the_roms_floor_select`：

- 站 (0,3) 面朝上（踏板 (0,2)）按 A：`elevator_menu` **不开**，脚本起；
- 推进到选层窗口，光标停在**当前楼层**（动态 warp 指着 B1F → 第 0 行）；
- 选 B1F → `setdynamicwarp` 指向 B1F 的踏板 (24,25)。
- 对照组：站 (2,5)（不是踏板）按 A → 手写菜单照旧出现。

既有三条手写电梯用例（Silph 11 层、基地 B1F..B4F、百货 5 层）**不动**：
它们的驱动都是「站在电梯里按 A」，面前不是踏板，走的还是后备路径。

电池：`firered-app --lib` **1154 通过**（+1）、`firered-data` 285、视觉 oracle
41/41（strict）、content regression 23/23、playthrough 11/11。

## 下一块

1. 退掉手写 `ElevatorMenu`：把三条手写用例改成「面朝踏板」驱动脚本，
   然后删掉 `ElevatorMenu` / `elevator_menu` 字段与 A 分支的后备。
2. M688/689 那张表里还没做的：`special` 一族（Daisy 的
   `GetPartyMonSpecies`/`DaisyMassageServices`/`BufferMonNickname`/
   `GetLeadMonFriendship`、`ListMenu`、`EnableNationalPokedex`、
   `ForcePlayerOntoBike`）。
