# M985 — 撞击那一拍的"锁"：徒步**可被另一个方向打断**，骑车不行

日期：2026-09-27。M984 §6 说"walk-in-place 会锁住玩家、端口松手即停"，并把这件事留成一片。
本片做了，并且**更正了 M984 那句判断的一半**：准确的分界不是"walk-in-place 一律锁"，
而是**动作 id 落在 `0x21..0x24` 这一族里才可被另一个方向取消**。

## 1. ROM 的门精确是什么

* `PlayerIsAnimActive()`（`src/field_player_avatar.c:786-789`）= `ObjectEventIsMovementOverridden()`
  （`:5033-5039`）= **`singleMovementActive || heldMovementActive`** —— 即"玩家对象身上有一个动作在跑"，
  不是模糊的"动画在播"。它**只被 `PlayerSetAnimId`（`:811-819`）使用**，而**所有输入驱动的玩家动作都走它**：
  走（`:849-875`）、跑（`:864`）、撞墙（`:878-888`）、转向（`:890-893`、`:899-902`）、跳崖（`:904-907`）
  ⇒ 走路与**转身一起被挡**。
* 真正决定"挡多久、能不能打断"的是 `TryInterruptObjectEventSpecialAnim`（`:147-172`）：

  ```c
  if (ObjectEventIsMovementOverridden(oE) && !ObjectEventClearHeldMovementIfFinished(oE)) {
      u8 id = ObjectEventGetHeldMovementActionId(oE);
      if (id > MOVEMENT_ACTION_WALK_FAST_RIGHT && id < MOVEMENT_ACTION_WALK_IN_PLACE_NORMAL_DOWN) {
          if (direction != DIR_NONE && oE->movementDirection != direction) {
              ObjectEventClearHeldMovement(oE); return FALSE;   // 取消，输入立刻生效
          }
      }
      return TRUE;                                             // 吞掉
  }
  ```

* **`0x20 < id < 0x25` ⇒ `0x21..0x24` = `WALK_IN_PLACE_SLOW_*` 这一族**
  （`include/constants/event_object_movement.h:126-133`）—— 正好是**徒步撞墙**用的那支
  （`PlayerNotOnBikeCollide` `:884-888` → `GetWalkInPlaceSlowMovementAction` → `InitMoveInPlace(…, 32)`）。
  于是：**徒步**按**另一个方向** ⇒ 当场取消那一拍、立刻转身/迈步；按**同一方向**或**松手**（`DIR_NONE`）⇒ 被吞、这一拍播完。
* **骑车**：`PlayerOnBikeCollide`（`:878-882`）用 `WALK_IN_PLACE_NORMAL_*`（`0x25-0x28`）⇒ **在乐队之外**
  ⇒ 任何输入都等到这一拍结束（16 帧）。
* **普通走路步**：走动作 id 是 `0x08-0x1F`，也在乐队之外 ⇒ **同样吞输入**（连换方向也不给）——
  端口引擎本来就是"迈步中忽略新方向"，无需改。
* **推石头**：它的玩家原地是 `WALK_IN_PLACE_NORMAL_*`（`:1432`）⇒ 乐队外、全程吞掉，
  另有 `gPlayerAvatar.preventStep`（`:1420`/`:1454`）锁住整幕。
* **不被这道门管的东西**：场地输入层读**原始方向键**的那些 —— 箭头板/门 warp、木牌"走进就念"
  （`field_control_avatar.c:235`/`:262`/`:745`）、走开关框（`:301-330`），以及**旋转地板**
  （`TryUpdatePlayerSpinDirection` `:140-146`，在门之前就跑了）。

> **更正**：M984 §6 说"walk-in-place 在可打断范围之外"是**错的** —— 当时只看了范围两端的名字、
> 没换算成常数。按 `event_object_movement.h:95-140` 逐个对过之后：**徒步那支在乐队内（可被另一方向打断）、
> 骑车那支在乐队外（不可）**。

## 2. 端口实现（`game.rs`）

* `buttons_off` 纳入"这一拍还在跑"（`bump_locks` = `bump_frames > 0 && < cycle`）：迈步/转身的输入被吞。
* **徒步可打断**：拍子跑着时，若方向键是**另一个方向**且不在骑车 ⇒ `bump_frames = 0`（取消该拍、输入当场生效）。
* **拍子自成一钟**：`bump_frames` 改成"这一拍**已播**的帧数（1..=cycle，0=无拍）"；松手时照样 `+= 1`
  （播完 ✓），拍尾若键还按着则起新的一拍 + 新的提示音。
* **分层**：warp 与木牌读**原始方向键**（否则 `warp_into_players_house_and_back`、
  `walking_away_closes_a_board_reading` 之类会红）。
* **换图/传送清拍**（`teleport`/`enter_map` 各置 0；原作换图会重建 object event）。
* 对话框占帧时把拍清零（端口那几帧不走场地输入；原作会继续走完 —— 这是**有意选择**，注释已写明）。
* 推石头那支照旧（`COLLISION_PUSHED_BOULDER` 不起拍、不补提示音）。

## 3. 测试

* `pushing_into_an_obstacle_bumps_the_walk_in_place_pose` 扩写：**松手**后这一拍照播
  （从半拍起算还要 16 帧 + 落回 0 那一帧 = 17 ✓）且玩家原地不动；**另一个方向**半拍时按下 ⇒
  当帧 `bump_frames == 0`、朝向即改、随后走开 ✓；**骑车**那半段是**负例**：另一个方向要等这一拍走完
  （还剩 8 帧 ⇒ `bike_locked == 8`）才转 ✓ —— 正对应"slow 在乐队内 / normal 在乐队外"。
* 新增测试助手 `settle_bump(&mut g)`（把撞击那拍等完，最多 32 帧、无输入），用在 5 个原先"按一下就指望
  立刻走"的导航用例上（**只插入等待，期望值一律没改**）：`elevation_mismatch_keeps_land_out_of_water`、
  `removeobject_takes_the_object_and_its_tile_out`、`strength_pushes_one_tile_and_drops_through_holes`、
  `mtember_boulder_pushes_one_tile`、`victory_road_boulder_pushes_one_tile`。这 5 处正好说明锁是真的。

## 4. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1429 passed / 0 failed / 10 ignored**（与基线同；无增删测试，只扩写与插入等待） |
| golden | **未动**（`golden_traces_hold` 通过；`git status` 只有 `game.rs`） |
| 视觉 oracle（全量 70 场景） | **70/70 pass**、`strict_ok: true`、`needs_review: []`、`calibration_ok: true`，727.1 s；**与 M984 逐场景完全相同（0 个场景有差异）** |
| 内容回归 | **37/37 pass**，48.3 s |
| playthrough | **pass，13/13**，`{"battles": 468, "whiteouts": 6, "wall_seconds": 861.7}`（战斗/白屏数与上次一致；导航 +128 s 属撞击等待与遭遇波动）；`Replan` 吸收了一次 plan-stale |
| 电池 21 阶段 | **全部 PASS**，36 分 07 秒（证据 `/tmp/m985/battery/`）—— content 37/37、oracle 70/70 严格、playthrough 13/13（864 s） |

## 5. 备注 / 没动

* **推石头的锁只到它自己的 16 帧**（原作的 `preventStep` 一直锁到 `DoBoulderFinish`，约 40 帧）——
  M984 之前就有的差距，本次没动。
* **对话框期间那一拍被清零**而非继续走完（见 §2 末条）。
