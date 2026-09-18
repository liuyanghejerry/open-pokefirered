# M689 — `multichoicedefault`（电梯选层）与两张地图表的补全

M688 的依赖表把命令按「解锁多少场景」排了一遍，第一位是
`multichoicedefault`（10 处）：**百货大楼 / 火箭队基地 / 训练家塔的电梯**。
火箭队基地是主线（拿 SILPH SCOPE 才过得去紫苑镇的宝可梦塔），所以这条命令值
得先做。

## 一、`multichoicedefault` = `multichoice` + 起始行

原作（`ScrCmd_multichoicedefault`，src/scrcmd.c:1445-1462）与 `multichoice` 走
同一个窗口，只多一个字节：`ScriptMenu_MultichoiceWithDefault(left, top, mcId,
ignoreBPress, defaultChoice)` → `DrawVerticalMultichoiceMenu(…, initPos)`
（src/script_menu.c:704-711）。端口接在既有的 `ScriptMultichoice` 上，加一个
`set_cursor`（参数顺序是 `left, top, list, default, ignoreB` —— ignoreB 在第 5 个，
不是 `multichoice` 的第 4 个）。

补进 `SUPPORTED` 后重生成：trigger 463 → **466** runnable（三张电梯的
FloorSelect 都是 bg event），object 1218 / map 178 不变。

## 二、顺手补全的两张表

- `GetElevatorFloor`（src/field_specials.c:836-927）：端口原来只认 Silph Co 的
  1F/2F/3F，其余一律 4。现在按原作补全 **Silph 1F..11F → 4..14、
  RocketHideout B1F/B2F/B4F → 3/2/0、百货 1F..5F → 4..8、
  训练家塔九层 → 15、塔大厅 → 3**，默认仍为 4（1F）。
- `elevator_cursor_for`（`InitElevatorFloorSelectMenuPos` 的 `sElevatorCursorPos`，
  :931-1046）：补上百货（5F→0、4F→1、3F→2、2F→3、1F→4）与塔大厅（→1）。

两处都让既有测试的**旧期望**翻红，按原作改回来：
`GetElevatorFloor(百货4F)` 4 → **7**、`InitElevatorFloorSelectMenuPos(百货4F)`
0 → **1**（4F 是「5F/4F/3F/2F/1F/EXIT」的第二行）。

## 三、电梯的脚本路径已经能跑通（测试为证）

新增 `game::tests::elevator_floor_select_runs_the_roms_script`：直接起
`RocketHideout_Elevator_EventScript_FloorSelect`，驱动到选层窗口，断言

- `multichoicedefault` 的列表是 `B1F / B2F / B4F / EXIT` 四行，**光标停在当前
  楼层**（B2F 那一行）；
- `special GetElevatorFloor` 把 `VAR_ELEVATOR_FLOOR` 填成 2；
- `EXIT` 行只关窗、不动窝；
- 选 B1F 后 `setdynamicwarp` 指向 `RocketHideout_B1F (24,25)`、`VAR_0x8006` = 3，
  抖动结束后 `VAR_ELEVATOR_FLOOR` 变成 3。

## 四、还差的半步：踏板触发（下一轮）

端口现在**只在按 A 时**开手写的 `ElevatorMenu`（地图上任意位置，见
`game.rs` 的 A 分支），而原作是**走上踏板那格**触发 bg event
（`TrySetUpWalkIntoSignpostScript`，src/field_control_avatar.c:745-785；
`BG_EVENT_PLAYER_FACING_ANY`）。所以：

1. 电梯地图的 bg event 还没进端口的 `events.json`（那张地图的 bg 列表是空的），
2. 走上踏板 → 跑 bg event 脚本的派发也只有 metatile 招牌那一半。

这两件做完，`ElevatorMenu`（手写的白面板 + 楼层表）就能整个退掉，电梯改由原作
脚本驱动。测试里因此只用「对话框在时才按 A」来推进脚本 —— 免得 A 撞上手写菜单
把两条路都驱动起来。

覆盖率审计：`verify_script_coverage.py` → object 1218 / map 178 / trigger **466**，
支持命令 **140**。

电池：`firered-app --lib` **1153 通过**（+1）、`firered-data` 285、视觉 oracle
41/41（strict）、content regression 23/23、playthrough 11/11。
