# M991 — 自行车三档速度 + 滑地板（ice / 特技屋）

日期：2026-09-27。M990 §5 登记的两条同源遗留（都属速度工程）本片一起做。

## 1. ROM 读出的路径

**自行车**（`src/bike.c`）：`MovePlayerOnBike`（`:44-47`）→
`sBikeTransitions[GetBikeTransitionId(&dir, newKeys, heldKeys)](dir)`，状态机三态
`BIKE_STATE_NORMAL / TURNING / SLOPE`（handlers `:56-88`、`:103-110`、`:112-147`），
每个 transition 各自发一个 movement action：

| 情形 | ROM 路径 | 速度 |
|---|---|---|
| 平地/一般前进 | `BikeTransition_MoveDirection`（`:163-197`）→ `PlayerRideWaterCurrent`（`:194`） | **FAST_2 = 6 帧/格** |
| 裂冰 / 岩阶 | 同上但走 `PlayerWalkFast`（`:190`/`:192`） | FAST_1 = 8 |
| 下坡 | `BikeTransition_Downhill`（`:199-207`）→ `PlayerWalkFaster(DIR_SOUTH)`（`:204`） | **FASTER = 4 帧/格（4px/帧）** |
| 顶坡 | `BikeTransition_Uphill`（`:209-213`）→ `PlayerWalkNormal(direction)`（`:212`） | **NORMAL = 16 帧/格** |

选哪条：pull-down 地块上比 `*direction_p < DIR_NORTH`（`:65`、`:129`；DIR 序见
`include/constants/global.h:109-113`：NONE=0/SOUTH=1/NORTH=2/WEST=3/EAST=4）——
**无方向或按 Down ⇒ 下坡；按 Up/West/East ⇒ 顶坡（朝按键方向）**；`JOY_HELD(B_BUTTON)` 时
**从 NORMAL 态**不滚（`:61`）。速度表：`event_object_movement.c:158-163` 枚举注释 + `:8866-8917`
步表（FAST_2 = `{2,3,3,2,3,3}`）。

端口原来：`self.actor.set_running(bike_riding)` + 引擎 actor 的 `step_toward`，
它只认 WALK_SPEED=1 / RUN_SPEED=2 px/帧 ⇒ **三种情形全是 8 帧/格**。

**滑地板**：`ForcedMovement_Slip`（`field_player_avatar.c:330-333`）→
`DoForcedMovementInCurrentDirection`（`:323-329`，方向取 `playerObjEvent->movementDirection`
= 刚走完那一步的方向）→ `DoForcedMovement`（`:284-315`，**先 `CheckForPlayerAvatarCollision`**：
撞上就 `ForcedMovement_None()` 清 FORCED 并返回 0，**键盘当帧恢复**）→ `PlayerWalkFast`
= FAST_1 = **8 帧/格**。地块判定 `IsIce_2`（`:278-284`，只有 MB_ICE 0x23）与
`IsTrickHouseSlipperyFloor`（`:286-292`，0x48）。

## 2. 改动

* `third_party/dotzuki-engine/src/overworld/actor.rs`：`OverworldActor` 新增
  `step_speed: Option<f32>` + `set_step_speed`/`step_speed()`，`update` 用它覆盖 walk/run；
  约定写在 setter 注释里：**只在 idle 时改**（ROM 一条 movement action 一格内速度固定）。
* `game.rs`：
  * `current_push: Option<(Direction, Speed)>` —— 强制步自带速度；`sliding_dir` 整个删掉
    （滑板改走强制步后已无用途）。`on_arrive` 把三类地块都武装上：旋转板 → Fast、
    MB_ICE → (落地那一步的方向, Fast)、海流 → Fast2。
  * `start_forced_step` 改为 `-> bool`、速度取自 push，并**先问地图**
    （`Collide::is_blocked`，对应 `DoForcedMovement` 的 `CheckForPlayerAvatarCollision`）：
    撞住就不起步、丢掉 push 并返回 false，让调用臂把这一帧还给键盘。
  * 坡道：`on_slope` + `slope_climb`（按住 Up/Left/Right 即顶坡、Down 与空手滚坡）→ `slope_roll`，
    然后按状态锁存速度：滚坡 `Faster`、顶坡 `Normal`、平地 `Fast2`，换算 `MT / frames()` px 每帧。
    `slope_roll` 仍是场地自己的 step（M990 的拆分保持不变）。
  * 顺手扫掉两处过时注释（bike 挂载测试的"at run speed"、`bike_voucher_to_the_bicycle`
    的"8 帧近似缺口"）。

## 3. 测试（e2e，逐帧）

* `ice_slides_until_off_ice`（重写）：走上去 16 帧（push = (Right, Fast)）→ **交接帧不动像素** →
  4 帧半格、7 帧仍在飞、**8 帧跨格** → **下一格冰同样 8 帧、无间隙**（落地帧续上）→
  撞墙时 `DoForcedMovement` 取消、push 归零、**键盘拿回这一帧** → 用键盘走回（正常 16 帧）→
  落地重新武装，往西滑一格到冰架西缘停住。
* `the_bike_steps_at_the_roms_own_speeds`（新增）：平地 **6 帧/格**；下坡 **4 帧/格**
  （并验证 4 帧节奏持续到下一格）；顶坡 **16 帧/格**（`slope_roll == false`），并断言锁存值
  `4.0` → `1.0`。
* 更新的既有测试：`bike_voucher_to_the_bicycle`（12 帧 = 2 格，原 16 帧）。M990 的三条不变并继续通过。

## 4. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1433 passed / 0 failed / 10 ignored**（基线 1432 ＋ 新增 1 条） |
| `cargo test -p firered-data --lib` | 313 passed / 0 failed |
| 视觉 oracle（全量 70 场景） | **70/70 pass**、`strict_ok: true`、`needs_review: []`、`calibration_ok: true`，**与 M990 逐场景 0 差异** |
| 内容回归 | **37/37 pass**（**没有 ice/slip 场景**；`cycling-road-gate-forces-the-bike` 只在门屋门口上车、驾驶段全在室内；`bike-shop-flag-branch` 是纯对话分支） |
| playthrough | **pass，13/13**，447 战 / 7 白屏 / 1002.5 s（**路线既没有骑车也没有滑地板** —— 自行车在蓝市才拿，路线不进冰洞/双子洞） |
| golden/trace | **未动、无需重生成**（三个门禁都只写 `/tmp`；`git status` 只有 `game.rs` 与 `actor.rs`） |
| 电池 21 阶段 | **全部 PASS**，38 分 03 秒（证据 `/tmp/m991/battery/`）—— app 1433、data 313、content 37/37、oracle 70/70 严格、playthrough 13/13（1004 s） |

> **再次明确（与 M990 同一条口径）**：70 个 oracle 场景里**没有坡道、冰面或骑车的场景**，
> 内容回归没有 ice/slip 场景，playthrough 路线既不骑车也不滑冰 —— 这三道门禁对本次改动
> **结构性不敏感**，"没动"**不代表**计时被验证过；**证据是 §3 的逐帧测试**。
> （首跑时端口撞上残留进程的 `Address already in use`，M982 的 harness 自动重启后跑完；
> 干净复跑完全一致。）

## 5. 未做（登记）

* 小车 B 键在坡上"驻车"（ROM 只在 NORMAL 态生效，需要 acro/mach 状态机）与坡上转向的
  in-place 一拍（`BikeInputHandler_Turning`）。
* 自行车在**裂冰（0x27）/岩阶**上是 `PlayerWalkFast`（FAST_1）：端口没有这两种地块，无法接线。
* 特技屋滑地板（0x48）同理 —— 端口没有该地图，`ForcedMovement_Slip` 目前只由 MB_ICE 触发。
* 强制步的第一格仍多一个"交接帧"（executor 在帧首 tick、push 在落地后下一帧被取用；M990 的约定），
  之后每格精确；滑板/海流/旋转板一样。
