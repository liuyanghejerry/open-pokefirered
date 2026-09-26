# M989 — 玩家侧脚本走位并到 NPC 的同一条 lerp

日期：2026-09-27。M988 §3 报出的偏差：玩家 `applymovement LOCALID_PLAYER` 是**每帧 1px 由场地驱动、
任务只按 `frames()` 补足剩余帧**，慢速档表现为"16 帧走完 + 空等"。本片把它与 NPC 侧统一。

## 1. ROM 的玩家路径：**没有自己的路径**

* `applymovement` 只做一件事：`ScrCmd_applymovement`（`src/scrcmd.c:983-991`）→
  `ScriptMovement_StartObjectMovementScript`（`src/script_movement.c:20-29`）→ 一个按 `localId` 找对象
  （**玩家也是 `gObjectEvents[]` 里的一个对象**）的移动任务；任务的每一步
  `ScriptMovement_TakeStep`（`:202-226`）：

  ```c
  if (ObjectEventIsHeldMovementActive(oE) && !ObjectEventClearHeldMovementIfFinished(oE)) return;
  nextMoveActionId = *movementScript;
  ...
  ObjectEventSetHeldMovement(&gObjectEvents[objEventId], nextMoveActionId);
  ```

  —— **对玩家与 NPC 一模一样**：同一个 `movementActionId` 交给同一套 held-movement 机制，
  于是像素走运动作自己的步进函数（`WalkSlower` 每 2 帧 1px、`WalkFast` 每帧 2px …）。
* **端口此前**：`MovementTask::start_step` 的玩家分支只设 `player_script_dir`，像素由**场地**按 1px/帧 推，
  任务只数帧补足 ⇒ `Normal`（16 帧）与 `player_run_*`（`set_running` → 2px/帧 = 8 帧）**碰巧对**，
  而 `walk_fast_*` 是 16 帧（应 8）、`walk_slower_*` 16（应 32）、`walk_slow_*`/`walk_slowest_*`/`slide_*` 全错。
* 顺带确认：ROM 里 `walk_fast_*` 的**玩家**用户是 Seafoam 海流那几条
  （`SeafoamIslands_B3F/B4F_Movement_RideCurrent*`/`EnterOnCurrent`）—— 今天它们在端口里是 1px/帧。

## 2. 对齐（`game.rs`，+169/−27，**无引擎改动**）

* `start_step` 的玩家分支改成**与 NPC 同一条 lerp**：锚定 actor 当前像素、终点 +1 格、
  `total = speed.frames()`；不再设 `player_script_dir`（避免场地二次推进）。
* lerp 的每帧写像素加一条 `else if self.jump.is_none()` 分支：玩家走位由 lerp 拥有像素
  （跳跃仍走自己那条 `nudge` ✓）。
* **落地**：脚本走的落地补齐原来由场地到达做的事 —— 翻 `walk_parity`（腿部交替）、
  清 `player_script_run`、调 `on_arrive`（站立 warp / 地图边缘检查）；跳跃的落地保持原样。
* **方向键**：`buttons_off` 加上"玩家自己的脚本走位在飞"—— ROM 的 held movement 会吞方向键
  （`TryInterruptObjectEventSpecialAnim`，`src/field_player_avatar.c:147-172`，walk 类 id 不在可打断带内）。
* **姿势**：`step_frame` 加一条脚本走位分支，用 lerp 的进度复刻场地那套"半格前是迈步帧"的切分
  （`Normal` 下逐帧与旧行为**完全一致** —— 这正是 oracle 没动的原因）。
* 新助手 `MovementTask::player_walk()` 与 `FireRedGame::player_script_walk()`：两个表/两条路径共用同一份状态，**没有分叉**。

## 3. 测试

* 新增 `the_players_scripted_walk_takes_the_tables_frames`（`:63503`）：对 `Slower 32 / Slow 24 / Fast 8 /
  Normal 16` 各起一局，把 `MovementTask` 挂到**玩家**（`target: None`）上、向东走一格，断言半程像素正好 8px、
  差一帧仍没到、第 `frames()` 帧正好落到目标像素与 `(5,8)`、任务随后退休；末尾再断言
  **方向键自走仍是 16 帧/格**（`at == 16` ✓）。
* 三条既有测试因断言的是旧机制（`player_script_dir == Some(Down)`）而改：`the_leaving_player_runs`、
  `a_running_movement_owns_the_field`、`slides_glide_and_the_players_run_is_forced` —— 改成断言**行为**
  （`MOVE_SPEED_FAST_1` = 2px/帧 的速率、`Normal` = 1px/帧且第 16 帧落格、`player_script_run` 的起落），
  期望的格数/帧数**没变**。

## 4. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1432 passed / 0 failed / 10 ignored**（基线 1431 ＋ 新增那一个） |
| `cargo test -p firered-data` | 313 passed / 0 failed |
| golden | **未动、无需重生成**（`golden_traces_hold` 通过；`git status` 只有 `game.rs`） |
| 视觉 oracle（全量 70 场景） | **70/70 pass**、`strict_ok: true`、`needs_review: []`、`calibration_ok: true`，693.9 s；**与 M987 逐场景完全相同（0 个场景有差异）**——**没有任何受门控场景移动**，所以不存在"需要先判断新计时对不对"的场景 |
| 内容回归 | **37/37 pass**，48.6 s |
| playthrough | **pass，13/13**，`{"battles": 447, "whiteouts": 7, "wall_seconds": 1003.9}`（此前 468/6/864）—— 计数变了属**预期**：脚本走位帧数变了，整条时间线（含 RNG 遭遇）随之位移；13 个里程碑全过，`Replan` 照旧吸收 plan-stale |
| 电池 21 阶段 | **全部 PASS**，38 分 22 秒（证据 `/tmp/m989/battery/`）—— data_tests 313、content 37/37、oracle 70/70 严格、playthrough 13/13（1006 s） |

## 5. 备注

* **为什么 oracle 一个像素都没动**：门控场景里玩家的脚本走位要么是 `Normal`（lerp 逐帧与场地的
  1px/帧**完全相同**，含第一帧那一个像素）、要么是 `player_run_*`（场地靠 `set_running` 本来就走
  2px/帧 = `MOVE_SPEED_FAST_1`），两者姿势切分也按原样复刻；只有 `walk_fast_*` 的玩家用户
  （Seafoam 海流那几条）会变快，而那些场景不在任何门控里。
* **仍是既有差异、本次没动**：地块强制移动（海流/旋转板的 `current_push`）在场上仍是 1px/帧，
  而 ROM 的海流是 `MOVE_SPEED_FAST_2`（6 帧/格）；`walk_in_place_*` 的**玩家**脚本姿势也没有专门分支
  （NPC 有 `script_step`）。两条都与"脚本走位速度"相邻但不同源，需各自开一片。
