# M986 — 推石头的锁是**整幕**（`sLockFieldControls`），不只是那 16 帧原地踏步

日期：2026-09-27。M985 §5 留的那条：ROM 里推石头用 `gPlayerAvatar.preventStep` 锁到
`DoBoulderFinish`，而端口只锁它自己那 16 帧原地拍。本片把整幕补齐，并**报出一处新的真偏差**（§5）。

## 1. ROM 的推石头全程（端到端）

* **判定**：`CheckForObjectEventCollision`（`src/field_player_avatar.c:568-586`）只在 `TryPushBoulder`
  **真的开演**时把碰撞改判成 `COLLISION_PUSHED_BOULDER`（`:581-582`）⇒ 撞墙动作根本不跑。
  `TryPushBoulder`（`:620-647`）的门：`FlagGet(FLAG_SYS_USE_STRENGTH)`（`:623`）、目标格是
  `OBJ_EVENT_GFX_PUSHABLE_BOULDER`（`:627-632`）、石头后面那格是 `MB_FALL_WARP` 或无碰撞（`:634-638`）
  → `StartStrengthAnim`（`:639`）。
* **任务链**（`StartStrengthAnim` `:1406-1412` 建 `Task_BumpBoulder` 并**当帧**跑一次）：
  1. **推的那一帧**：`DoBoulderInit`（`:1420-1426`）= `LockPlayerFieldControls()` + **`preventStep = TRUE`**；
  2. **下一帧**：`DoBoulderDust`（`:1428-1445`）= 玩家的原地动作（16 帧，`:1432`）+ 石头 `GetWalkSlowerMovementAction`
     + `FLDEFF_DUST` + **`PlaySE(SE_M_STRENGTH)`**；
  3. **此后每帧**：`DoBoulderFinish`（`:1447-1459`）在**两个对象都走完**时落地：掉洞/胜利之路开关记账 +
     **`preventStep = FALSE`** + `UnlockPlayerFieldControls()` + 销毁任务。
* **帧数**：玩家原地 16 帧；石头走一格 = **慢速走路 32 帧**（`UpdateWalkSlowerAnim`，
  `src/event_object_movement.c:8959-8973`：只有 `tDelay` 为偶数才 `Step1`，即 2 帧 1 像素 × 16 px
  → 第 16 像素落在 N+31）；尘土是 3 张 × 8 = 24 帧；**没有落地音效**（`SE_M_STRENGTH` 在尘土那一帧）。
  ⇒ 锁从推的帧 N 到 N+31 ≈ **32 帧**（交接里说的"约 40"量级一致）。
* **`preventStep` 挡什么**：`player_step` 的**整段**（`overworld.c:1408`/`:1431`）—— 方向键走/跑、
  **转身**、旋转地板（`TryUpdatePlayerSpinDirection` `:140-146`）、地块强制移动。
* **`LockPlayerFieldControls` 还挡什么**：置 `sLockFieldControls`（`src/script.c:197-205`），
  而 `CB1_Overworld` 用它同时门住 **`ProcessPlayerFieldInput` 和 `player_step`**（`overworld.c:1397-1403`）
  ⇒ 场地输入层也死：箭头板/门 warp、木牌、**A 键交互**；唯一在门之前的是 `FieldInput_HandleCancelSignpost`
  （走开关框，`:1397`）。
* **不挡的**：object-event 机制本身（脚本的 `applymovement LOCALID_PLAYER` 直接设动作）、NPC 走动、
  石头滑动、音画。
* **端口原来做的**：只有 `player_in_place` 那 16 帧挡方向键；石头还在滑时按键就回来了；
  场地输入层（warp/木牌/A）**从没被推石头挡过**。

## 2. 实现（`game.rs`，+138/−6）

* 新增 `field_controls_locked()`（`:32012`）= `script_lock || boulder_push.is_some()`，就是这个
  `sLockFieldControls`（注释引 `script.c:197-205` + `overworld.c:1397-1403`）。
* `buttons_off` 改用它（`:75363`）⇒ 整幕里走动/转身都死；拍子结束后由 `finish_boulder_push`
  （`boulder_push` 变 `None`）释放 ✓ = 原作的 `DoBoulderFinish`。
* 场地输入层：warp 只在未锁时读原始方向键（`:75490`）；木牌加 `&& !self.field_controls_locked()`
  （保留 M985 的"*被撞*仍能读牌"）；A 键交互加 `&& self.boulder_push.is_none()`（`:72880`）——
  这里**只**按推石头收窄，没动脚本锁既有的语义。

## 3. 测试

新增 `a_boulder_push_holds_the_field_until_it_lands`（`:69343`）：

* **锁的跨度**：推在碰撞解决那帧（frame 1）开始，持有**长于**那 16 帧原地（端口这幕是石头
  `Speed::Slower` 滑动 = 24 帧；ROM 是 32），结束帧上 `movements` 已空 ✓。
* **释放时机**：推期间第 4 帧改按一个空方向，转向恰好发生在**释放帧的下一帧**
  （`turned_at == released_at + 1`）✓ —— 因为释放发生在同一帧的 task 段、场地输入已先读过
  （对应 ROM 里 `RunTasks` 在 `CB1_Overworld` 之后）。
* **负例（ROM 不挡的）**：推进行到第 20 帧时塞一条脚本 `applymovement LOCALID_PLAYER`，
  玩家**照走** ✓ —— 锁是方向键的，不是 object-event 机制的。
* 顺带把既有 `a_boulder_bump_is_not_a_wall_bump` 的第一段改成**整整一拍**（32 帧）再进 STRENGTH 段。

## 4. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1430 passed / 0 failed / 10 ignored**（基线 1429 ＋ 新增那一个） |
| golden | **未动、无需重生成**（`golden_traces_hold` 通过；`git status` 只有 `game.rs`） |
| 视觉 oracle（全量 70 场景） | **70/70 pass**、`strict_ok: true`、`needs_review: []`、`calibration_ok: true`，715.5 s；**与 M985 逐场景完全相同（0 个场景有差异）** |
| 内容回归 | **37/37 pass**，48.5 s（含石头/迷宫场景） |
| playthrough | **pass，13/13**，`{"battles": 468, "whiteouts": 6, "wall_seconds": 864.3}`（与上次同计数）；`Replan` 吸收了一次 plan-stale |
| 电池 21 阶段 | **全部 PASS**，35 分 49 秒（证据 `/tmp/m986/battery/`）—— content 37/37、oracle 70/70 严格、playthrough 13/13（866 s） |

## 5. ⚠ 报出一处**新的真偏差**（本片没动，登记为下一片）

**端口的速度表是错的**：`crates/firered-data/src/movement.rs:35-46` 的 `Speed::frames()` 写着
Slower 24 / Slow 20 / Slowest 32，但 ROM 是**动画驱动**而不是 `sStepTimes`（那张表只覆盖
NORMAL/FAST_1/FAST_2/FASTER/FASTEST）：

| 速度 | ROM | 端口现值 |
|---|---|---|
| Slower | **32**（2 帧 1 像素，`event_object_movement.c:8959-8973`） | 24 |
| Slow | **24**（3 帧 2 像素，`:8990-8999`） | 20 |
| Slowest | **160**（10 帧 1 像素，`:9007-9019`） | 32 |

它影响**所有按这些速度走的脚本走位**（含石头这 8 帧差）。改它会重定时大量过场（`applymovement`
系列、开场、过场），属于单独一片 —— 现在的锁跨度就是端口自己的 24 帧。

## 6. 其它备注

* A 键那条门实现了但**没有测试钉住**（测试用的推石头场景旁边没有可对话对象）。
* 释放比"锁"晚一帧，对玩家的可见效果是"石头落地那一帧按键还吞、下一帧才动" —— 这一帧差已被测试固定。
