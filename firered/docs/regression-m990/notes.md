# M990 — 地块强制移动：海流走 **FAST_2（6 帧/格）**，旋转板走 **FAST_1（8 帧/格）**

日期：2026-09-27。M989 §5 记的相邻偏差：地块强制移动（海流/旋转板）在场地上仍是 1px/帧。
本片对齐 —— 顺带补齐了 ROM 有、端口缺的那一档速度 `FAST_2`。

## 1. ROM 的强制移动全程

* **分发点**：`TryDoMetatileBehaviorForcedMovement`（`src/field_player_avatar.c:252-275`）逐行读表
  `sForcedMovementFuncs`（`:224-250`）；它在 `player_step`（`:136-155`）里的**调用顺序**是
  `preventStep` → `TryUpdatePlayerSpinDirection`（`:201-219`，旋转链条续接）→
  `TryInterruptObjectEventSpecialAnim`（`:157-176`，持有中的 movement 吞方向键）→
  `TryDoMetatileBehaviorForcedMovement` → **最后才轮到键盘**。
* **速度表**：`sSpeed*StepFuncs` + `sStepTimes`（`event_object_movement.c:8866-8931`）：
  NORMAL 16×Step1 / FAST_1 8×Step2 / **FAST_2 `{2,3,3,2,3,3}`** / FASTER 4×Step4 / FASTEST 2×Step8。

| 地块 | ROM | 端口此前 → 现在 |
|---|---|---|
| 四向海流 | `ForcedMovement_Pushed*ByCurrent`（`:384-401`）→ `PlayerRideWaterCurrent` → **FAST_2（6）** | 只建模 Seafoam B4F 北向、1px/帧 → **改成 6** |
| 四向旋转板 | `ForcedMovement_Spin*`（`:355-377`）→ `PlayerGoSpin`（`:927-930`）→ `InitSpin(…, FAST_1)`（`event_object_movement.c:7749-7794`）→ **8** | 四向都建模、1px/帧 → **改成 8** |
| 冰/特技屋滑地板 | `ForcedMovement_Slip`（`:330-333`）→ `PlayerWalkFast` → FAST_1（8） | 仍 1px/帧（**未动**，登记） |
| `MB_WALK_{S,N,W,E}` | `ForcedMovement_Walk*`（`:335-353`）→ `PlayerWalkNormal`（16） | 未建模 |
| 四向 slide 地块 | `ForcedMovement_Slide*`（`:408-431`）→ `PlayerWalkFast`（8） | 未建模 |
| 瀑布下冲 | 表里就是 `ForcedMovement_PushedSouthByCurrent`（`:246`）→ FAST_2（6） | 只有 HM 自爬（32 帧/格），地块下冲未建模 |
| 秘密基地跳/旋垫 | `ForcedMovement_MatJump/MatSpin`（`:433-442`，自有 task） | 未建模 |

## 2. 改动

* `firered-data/src/movement.rs`：新增 `Speed::Fast2`（`:28-32`）、`frames() = 6`（`:65`）与单元断言
  （`:498`）；顺手把 `frames()` 文档里那句过时的"`Faster` = 6 / `MOVE_SPEED_FAST_2`"改正为
  **Fast2 = 6、Faster = 4**。
* `game.rs:32030-32058` 新助手 `start_forced_step`：把地块强制步交给执行器（**M989 统一的那套 lerp，复用不分支**），
  海流取 `Fast2`、旋转板取 `Fast`（= FAST_1）。`dir` 计算里 `current_push` 有值就走它并返回 `None`；
  "这一帧没有移动"分支的清标志加了 `player_script_walk().is_none()` 守卫，否则链条会在自己那一步被清掉。
* **Cycling Road 下坡拉拽**从 `current_push` 拆出成独立 `slope_roll`：它**不是**地块强制移动
  （ROM 是 `BikeInputHandler_Slope` 自己读 keypad），一旦做成 task，`update` 顶部
  `let input = if self.movements.is_empty() { input } else { &idle }` 会让整帧场地输入变 idle、
  方向键永远看不到、按住 Up 也停不下来（`cycling_road_pulls_the_bike_downhill` 曾因此红）。所以拉拽留在
  场地自己的 step 上，计时为既有偏差（登记）。

## 3. 测试（都是真跑 `update` 的 e2e）

* 海流 `seafoam_b4f_current_sweeps_then_calm`：交接帧不动像素；3 帧走 8px（正好半格）、5 帧仍在飞、
  **6 帧跨一格**，随后链条继续扫；堵排水后不再扫。
* 旋转板 `spin_arrows_step_at_running_speed`：**8 帧跨格**、4 帧半格 8px、交接帧不动像素；
  另补"离开时朝向"断言（南下进入 → 被弹后朝向 Right，`PlayerGoSpin`）。
* 既有链条/停格测试继续通过；方向键自走与 M989 逐项相同。

## 4. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1432 passed / 0 failed / 10 ignored**（基线一致） |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** |
| 视觉 oracle（全量 70 场景） | **70/70 pass**、`strict_ok: true`、`needs_review: []`、`calibration_ok: true`，与 M989 **逐场景 0 差异** |
| 内容回归 | **37/37 pass**（含 `cycling-road-gate-forces-the-bike`，它只在 16 号路门口、不上下坡地块） |
| playthrough | **pass，13/13**，447 战 / 7 白屏 / 1002.6 s（与 M989 的 1003.9s、同计数一致） |
| 电池 21 阶段 | **全部 PASS**，38 分 06 秒（证据 `/tmp/m990/battery/`）—— data_tests 313、content 37/37、oracle 70/70 严格、playthrough 13/13（1005 s） |

> **重要保留意见（写在前面）**：这 70 个 oracle 场景里**没有任何 Seafoam / 华蓝道馆 / 17 号路场景**
> （field 场景只有主角家、PalletTown、菜单），playthrough 的路线也**不含** Seafoam / 华蓝道馆 / 17 号路。
> 所以这两道门禁对本次改动是**结构性不敏感**——"没动"**不能**当作计时被验证过，
> **真正的证据是 §3 那两条 e2e**。

## 5. 遗留（未做，供排期）

* 冰/特技屋滑地板仍 1px/帧（ROM FAST_1=8）。
* **自行车本身**：平地 8 帧/格（ROM FAST_2=**6**）、Cycling Road 下坡 8（ROM **4**）、顶坡 8（ROM **16**）——
  ROM 里 `BikeTransition_MoveDirection`/`Downhill`/`Uphill`（`bike.c:194`/`:204`/`:212`）分别走
  `PlayerRideWaterCurrent`/`PlayerWalkFaster`/`PlayerWalkNormal`。
* `MB_WALK_*`、四向 slide、瀑布地块下冲、秘密基地跳/旋垫未建模；
  current 只认 `SeafoamIslands_B4F` + 北向 + 排水未堵这一个条件。（⚠ **已由 M992 取代**：current 改成
  **地块自决**并补上东/南向与瀑布下冲 —— 见 `regression-m992/notes.md`。）
