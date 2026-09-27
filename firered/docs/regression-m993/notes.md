# M993 — 玩家侧 `walk_in_place_*` 姿势 + 自行车坡道状态机（B 驻车 / 转向 beat）

日期：2026-09-27。收掉两条反复登记的遗留（M989 §5 与 M991 §5）。

## 1. 玩家脚本 `walk_in_place_*` 的姿势

**ROM 读出**：`InitMoveInPlace(objectEvent, sprite, dir, animNum, duration)`
（`src/event_object_movement.c:6133-6140`）设方向、换腿（`SetStepAnimHandleAlternation`
`:4747-4764`）、`animPaused = FALSE`、`data[3] = duration`；`MovementAction_WalkInPlace_Step1`
（`:6142-6151`）每帧 `data[3]--`，到 0 时 `animPaused = TRUE`；
`MovementAction_WalkInPlaceSlow_Step1`（`:6153-6158`）在 `data[3] & 1` 的帧
`animDelayCounter++` —— 该计数器是**倒数**（`ContinueAnim`，`src/sprite.c:944-960`），
因此奇数帧把那一帧的递减抵消掉，动画**速度减半**。四族时长 **32/16/8/4**（`:6161-6255`）；
动画 `sAnim_Go*` = `FRAME(腿,8), FRAME(still,8), FRAME(另一腿,8), FRAME(still,8), JUMP(0)`
（`object_event_anims.h:177-183`；fast/faster 的 `FRAME` 是 4/2 tick，`:209-215`、`:241-247`）
⇒ 每族的 beat 恰好是它自己动画的前半：16→`[8][8]`、8→`[4][4]`、4→`[2][2]`，
slow 的 32 帧是**常速动画的减速版** = `[16][16]`。

**端口改动**：新增共享助手 `in_place_pose(left, total, step, idle)`（规则 = "beat 还剩至少一半时穿步帧"）——
玩家侧新增分支（此前会落到 `actor.is_moving() == false` 的**站立帧**，即 M989 记的缺陷），
NPC 侧那处内联的 `cooldown >= half` 改为调同一助手；`MovementTask::in_place_left()` 暴露 beat 的钟；
"站着把节奏重置为 A 腿"那条在 beat 进行中跳过（否则中途改腿）。

**测试**：`the_players_scripted_walk_in_place_wears_the_walk_anim` 逐帧钉四族
（slow 32 = `[步×16][still×16]`、normal 16 = `[8][8]`、fast 8 = `[4][4]`、faster 4 = `[2][2]`），
全部原格不动；另扩了真实场景 `the_museum_counter_turns_the_player_before_the_ask`
（`Common_Movement_WalkInPlaceFasterRight`）→ 画笔是 `[7,7,2,2]`。

## 2. 自行车坡道

**ROM 读出**：`BikeInputHandler_Normal`（`src/bike.c:56-101`）里 pull 地块分支**先于**转向分支，
且 `JOY_HELD(B_BUTTON)`（`:61`）决定：B 未按 → SLOPE + 按 `*direction_p < DIR_NORTH`（`:65`）
选下坡/顶坡；B 按住且有方向 → SLOPE + 顶坡（`:72-77`）；**B 按住且无方向 → 落到 `DIR_NONE` 臂
（`:80-85`）= 只转向、不动 = 驻车**。`BikeInputHandler_Slope`（`:112-147`）**完全不读 B**，
只有"按下的方向 ≠ 当前朝向"才进 TURNING（`:115-124`）。`BikeInputHandler_Turning`（`:103-110`）
+ `BikeTransition_TurnDirection`（`:151-161` → `PlayerFaceDirection`）合起来是**两帧**：
第 F 帧转向分支、F+1 帧 TURNING 处理器把状态放回 NORMAL 并再发一次 face、**F+2 帧才真正起步**。

**端口改动**：新增 `BikeState { Normal, Slope, Turning(u8) }`（= `gPlayerAvatar.acroBikeState`）
+ `bike_state` 字段，决策块按 ROM 的处理器顺序重写：TURNING 的计数（末日帧放回 NORMAL 并让当帧移动通过）
→ SLOPE 的转向/滚坡/顶坡分支 → NORMAL 的 pull 分支（**B 闸门在此**）→ 平地转向；
方向一律取**被场地门控后的** `held`（碰撞的 walk-in-place、脚本走位都会吞方向键，与
`TryInterruptEventSpecialAnim` 一致），**B 取原始输入**。`dir` 臂加了 `bike_turning`
（turn 帧不动），速度锁存不变；下车时状态归 NORMAL（`GetOnOffBike`）。

**测试**：`holding_b_parks_the_bike_and_a_turn_costs_its_beat` —— 坡上按住 B 20 帧不动；
松开即起滚；**已经滚起来的坡对 B 无感**（SLOPE 处理器）；平地按一个与朝向不同的方向：
第 1 帧只转向（facing 变、像素不动）、第 2 帧仍不动、第 3 帧起步。
`the_bike_steps_at_the_roms_own_speeds` 更新为含转向 beat；`pushing_into_an_obstacle_bumps…`
让骑手先面向被顶的方向，使被测的仍是 bump 的 8/8。

## 3. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1437 passed / 0 failed / 10 ignored**（基线 1435 ＋ 新增 2 条） |
| 视觉 oracle（全量 70 场景） | **70/70 pass**、`strict_ok: true`、`needs_review: []`、`calibration_ok: true`，**与 M992 逐场景 0 差异** —— 70 个场景里没有一帧画着玩家的脚本 `walk_in_place_*`、也没有骑车场景，**结构性不敏感**（证据是 §1/§2 的逐帧测试） |
| 内容回归 | **37/37 pass**（`cycling-road-gate-forces-the-bike` 只在门屋上车、一帧没骑，B 闸门/转向 beat 都不被它覆盖） |
| playthrough | **pass，13/13**，447 战 / 7 白屏（与 M992 同计数）。它的过场里**确实**跑到了玩家的 `walk_in_place_*`（如常磐跑步鞋助手那段 `WalkInPlaceFasterUp`）—— 姿势改动**被实际执行过**，但该门禁只断言里程碑而非像素；路线依旧无骑车 |
| golden/trace | **未动**（三个门禁只写 `/tmp`；`git status` 只有 `game.rs`，+303/−23） |
| 电池 21 阶段 | **全部 PASS，38 分 30 秒**（证据 `/tmp/m993/battery/`，日志 `/tmp/m993/battery-run.log`）—— app_tests 1437 passed / 0 failed / 10 ignored（55s）、data_tests 313、web_check、content 37/37（43s）、oracle 70 场景严格（687s，`strict_ok: true`、`calibration_ok: true`、`needs_review: []`）、playthrough 13/13（1023s）、field_move（286s）及其余 13 个对照阶段全过；`blocking` 只出报表不门控 |

## 4. 遗留（本轮新记）

* **步行侧还没有转向 beat**：ROM 的 `PlayerNotOnBikeTurningInPlace`（`CheckMovementInputNotOnBike`
  的 TURN_DIRECTION 臂）→ `PlayerTurnInPlace` → `PlayerSetAnimId(GetWalkInPlaceFastMovementAction(dir), 1)`
  （`src/field_player_avatar.c:480-483`、`:900-903`）—— **是 `WALK_IN_PLACE_FAST` 族（8 帧 beat）**，
  第二个实参 `1` 是 `copyableMovement` 不是帧数（`PlayerSetAnimId`，`:811-819`）；期间 pad 被
  `TryInterruptObjectEventSpecialAnim` 吞掉（`:146-171`，in-place 的 action id 不在
  `WALK_*_DOWN..WALK_*_RIGHT` 那条可打断带里），所以整段 beat 走完才起步。端口走路仍是"即转即走"，
  "骑车转向 2 帧、走路转向 0 帧"的不对称是相对 ROM 的偏差（属步行侧的另一笔，不在自行车条目内）。
  对账的旁证：撞墙 `PlayerNotOnBikeCollide` → `WALK_IN_PLACE_SLOW`（32 帧族，`:884-888`）、
  骑车撞墙 `PlayerOnBikeCollide` → `WALK_IN_PLACE_NORMAL`（16 帧族，`:879-883`）—— 端口
  `bump_cycle()` 的 32/16 正是这两条。
* **连续两次 in-place 的腿**：ROM 的 `SetStepAnimHandleAlternation` 读的是上一个 beat 停在的动画索引，
  端口的两态 `walk_parity`（外加站立重置）做不到跨 gap 携带，因此连续 beat 目前都从 A 腿起
  （测试文档里注明；单次 beat 与 ROM 一致）。
* `CanBikeFaceDirectionOnRail`（`TrackSwitch` 判定）：端口没有轨道，不适用。
