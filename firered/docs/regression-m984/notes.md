# M984 — 玩家撞墙的原地踏步：徒步是 **slow 那支 32 帧**，骑车 16 帧

日期：2026-09-27。M981 §5.3 留的那条：ROM 里玩家撞墙也走原地踏步，而端口的 `player_in_place`
只在推石头时置位。本片补上，并纠正一处**引用错误**（任务里引的 `:881` 其实是 `PlayerOnBikeCollide` 的行）。

## 1. ROM 的路径（读清了）

* **碰撞检测**：`PlayerNotOnBikeMoving`（`src/field_player_avatar.c:483-510`）→
  `CheckForPlayerAvatarCollision` = `CheckForObjectEventCollision`（`:568-586`；那里
  `TryPushBoulder` 成功会把碰撞改判成 `COLLISION_PUSHED_BOULDER`）→ **排除表**（`:495-505`：
  跳崖、停止冲浪、**被推的石头**、方向性阶梯）→ `PlayerNotOnBikeCollide(direction)`（`:884-888`）。
* **它做什么**：`PlayCollisionSoundIfNotFacingWarp`（`:1005-1035`：SE_WALL_HIT；箭头板/阶梯/门**不播**）
  + `PlayerSetAnimId(GetWalkInPlaceSlowMovementAction(direction), 2)`。
* **徒步时用的是 *slow* 那支，不是普通那支**：
  `sWalkInPlaceSlowMovementActions`（`:1075-1082` → 动作 0x21-0x24）→
  `MovementAction_WalkInPlaceSlowDown_Step0`（`:6161-6165`）：`InitMoveInPlace(…, 32)` +
  `MovementAction_WalkInPlaceSlow_Step1`（`:6153-6159`：`if (data[3] & 1) animDelayCounter++;` ——
  **奇数帧多走一格动画计数器，精灵动画半速**）⇒ **整整 32 帧、`[迈步 16][站立 16]`**。
* **骑车上撞**：`PlayerOnBikeCollide`（`:878-882`，bike.c:182 调用）→ 普通 `InitMoveInPlace(…, 16)`
  （`:6185-6190`）⇒ **`[迈步 8][站立 8]`、16 帧**。
* 与端口已有的**推石头**那支的区别：推石头**根本不进 collide**（`COLLISION_PUSHED_BOULDER` 被排除），
  它的玩家原地是 `DoBoulderDust` 里的 `GetWalkInPlaceNormalMovementAction`（`:1432`）= 普通
  **16 帧 `[8][8]`**，另有尘土与 `SE_M_STRENGTH`。

## 2. 改动（`game.rs`，+176/−28）

* `BUMP_FRAMES` 16 → **32**（徒步用 slow 那支），新增 `BIKE_BUMP_FRAMES = 16`（`:493-509`），
  配套 `bump_cycle()`（`:31991-31997`）。
* **姿势**（`step_frame`，`:32031-32043`）：被挡且按着方向、且不在推石头剧情里时，按 `bump_frames`
  的相位画 —— 前半拍迈步帧、后半拍该朝向站立帧（徒步 16/16、骑车 8/8 ✓）。
* **推石头交互**：`try_push_boulder` 改成返回 `bool`（是否真的开始推，`:28136-28150`），
  格挡分支里**先推**再决定提示音（`:75140-75164`）—— 开始推的那一帧**不播** SE_WALL_HIT
  （ROM 的排除表 ✓），且 `boulder_push` 在场期间不画撞击姿势 ✓；
  **推石头本身（16 帧 `[8][8]`、尘土、SE_M_STRENGTH）一字未动** ✓。
  推不动的石头（没有 STRENGTH）仍是普通物件碰撞 → 照常提示 + 慢速撞击姿势 ✓（与 ROM 一致）。

## 3. 测试

* 原 `…_plays_se_wall_hit` 改名并扩展为 `pushing_into_an_obstacle_bumps_the_walk_in_place_pose`
  （`:69126`）：录 **64 帧**玩家精灵帧 → `[leg×16][idle×16][leg×16][idle×16]` ✓（徒步慢速那支）；
  提示音间隔 = `BUMP_FRAMES` = 32 ✓；另加**骑车**一节 `[leg×8][idle×8][leg×8]` + 16 帧间隔 ✓。
* 新增 `a_boulder_bump_is_not_a_wall_bump`：Victory Road 3F（石头在 (33,18)）—— 没有 STRENGTH 时
  是普通撞击（姿势 + 提示 + `boulder_push`/`player_in_place` 都空）；设上 `FLAG_SYS_USE_STRENGTH`
  后由推石头接管（`SE_M_STRENGTH` ✓、**没有** SE_WALL_HIT ✓、推石头自己的 16 帧 `[8][8]` ✓）。

## 4. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1429 passed / 0 failed / 10 ignored**（基线 1428 ＋ 新增的 `a_boulder_bump_is_not_a_wall_bump`；另一条是**改名**不是新增，故净 +1） |
| golden | **未动、无需重生成**（`golden_traces_hold` 通过；`git status` 只有 `game.rs`） |
| 视觉 oracle（全量 70 场景） | **70/70 pass**、`strict_ok: true`、`needs_review: []`、`calibration_ok: true`，729.6 s；**逐场景与 M983 完全相同（0 个场景有差异）**——带玩家走路的 intro/field 场景都没动 ✓ |
| 内容回归 | **37/37 pass**，42.7 s |
| playthrough | **pass，13/13**，`{"battles": 468, "whiteouts": 6, "wall_seconds": 733.7}`（与上次同计数） |
| 电池 21 阶段 | **全部 PASS**，34 分 52 秒（证据 `/tmp/m984/battery/`）—— content 37/37、oracle 70/70 严格、playthrough 13/13（735 s） |

## 5. 附带一条好消息：M982 的启动重试**真的救了一场**

这次 oracle 里出现了 M982 笔记 §4 说的"没在真实故障现场触发过"那一幕：

```
[frlg] firered-app never answered on port 60528 (ConnectionRefusedError(61, 'Connection refused');
it had already exited (1); last output: debug server error: Address already in use (os error 48))
— starting it again, attempt 2/3
```

**正是那个 `bind-then-close` 的 TOCTOU 端口争抢**；换端口后该场景正常跑完 ✓。
（`regression-m982/notes.md` §4 那句"重试没在真实故障现场触发过"由此**已被证实**。）

## 6. 没做的

* （⚠ 已由 M985 更正：准确的分界是**动作 id 落在 `0x21..0x24` 才可被另一个方向取消** —— 徒步那支可被打断、骑车那支不可；见 `regression-m985/notes.md`。）ROM 里这 32 帧会**锁住玩家**（`PlayerSetAnimId` 被 `PlayerIsAnimActive()` 挡住，`:811-819` + `:786-789`），
  而端口一直让玩家随时转向/走开 —— 那是玩家移动语义的改动，超出"姿势"范围；后果是端口里松手就立刻
  停姿势、ROM 会把这一拍播完。要补就是在阻塞分支里加一个"拍未完"的锁，可单开一片。
* 撞**推不动的石头**（无 STRENGTH）按 `CheckForObjectEventCollision` 的判定给了普通撞击；
  改动集中在 `:75140-75164` 的 `pushed` 两个分支，若要回退很容易。
