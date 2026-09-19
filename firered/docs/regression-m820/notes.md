# M820 — 早期地图上还在走兜底的 NPC 移动类型

## 缺口

`NpcMovement::parse`（`crates/firered-app/src/game.rs`）默认把不认识的
`MOVEMENT_TYPE_*` 当成"站定朝下"（`_ => (Fixed, Down)`）。把**前期地图**（Pallet→
Rock Tunnel，58 张）的对象表头逐条对一遍（精确匹配，不用前缀），还剩这几类：

| 类型 | 出现处 | 原作行为 |
|---|---|---|
| `WALK_DOWN_AND_UP`（及 UP_AND_DOWN / LEFT_AND_RIGHT / RIGHT_AND_LEFT） | Route25 的 CHAD（`Route25_EventScript_Chad`，range y=3） | `MovementType_WalkBackAndForth`（src/event_object_movement.c:3842-3900）：沿初始腿走，撞到就掉头；回到老家且走的是回程腿就换回初始腿 |
| `FACE_DOWN_AND_LEFT` | MtMoon_1F、VermilionCity | `MovementType_FaceDownAndLeft`（:3415-3475）：站着在两个朝向之间转（原作随机取其一，靠近的玩家会让训练家转向他） |
| `FACE_UP_AND_LEFT` | Route9 | 同上 |
| `WALK_SEQUENCE_LEFT_DOWN_RIGHT_UP` | MtMoon_1F | 固定四向循环（端口已有一族，只是漏了这一条名字） |
| `MOVEMENT_TYPE_INVISIBLE` | 两个宝可梦中心（4 只《宝可梦 Journal》） | 见文末：这是另一件事（对象没有精灵图） |

## 落地

- `NpcMovement::FaceCycle(&'static [Direction])` 取代原来的 `FaceDownUp` /
  `FaceLeftRight` 两个变体：一对、三向都用一个列表描述；`parse` 补上八个
  `FACE_*_AND_*`，初朝向按原作的 `gInitialMovementTypeFacingDirections`
  （FACE_UP_AND_LEFT → 北、FACE_DOWN_AND_LEFT → 南 …）。端口按列表顺序转
  （原作随机取，端口取顺序，方便测试跟着看）。
- `NpcMovement::BackAndForth(Direction)`：`Npc` 加 `back_forth_leg: Option<Direction>`
  记当前腿；老家到达且走的是回程腿 → 换回初始腿；前方被挡 → 掉头并等一拍
  （对应原作 `directionSequenceIndex++` + `SetObjectMovementDirection(相反)`）。
- `parse` 补上 13 条漏掉的 `WALK_SEQUENCE_*`（其中
  `MOVEMENT_TYPE_WALK_SEQUENCE_LEFT_DOWN_RIGHT_UP` 是前期地图里真的在用的那条）。

## 测试

- `game.rs::the_walking_and_facing_movement_types_are_handled`（新）：十种类型不再
  落到 `Fixed`；`FACE_UP_AND_LEFT` 的循环与初朝向；Route25 的 CHAD 走一段时间后
  位置真的在变、且不离开老家 ±3 格（他的 movement range 是 3）。

## 电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1232 passed / 0 failed / 5 ignored**（+1） |
| `cargo test -p firered-data --lib` | **307 passed** |
| `scripts/content_regression.py` | **35/35** |
| `scripts/playthrough_frlg.py` | **13/13**（489.5 s，439 场战斗 / 12 次全灭重来） |
| `scripts/verify_script_coverage.py` | 0 problems |

## 说明与还欠的

- 原作这两个类型都有"训练家靠近时转向玩家"（`ObjectEventIsTrainerAndCloseToPlayer`
  → `TryGetTrainerEncounterDirection`）与随机延迟；端口用的是确定性循环与既有冷却，
  行为轮廓一致、细节不同（已在注释里写明）。
- **`MOVEMENT_TYPE_INVISIBLE`** 是另一件事：那四只《宝可梦 Journal》的
  `graphics_id` 是 0（没有精灵图），端口因为找不到 sheet 直接跳过对象，于是"看不见
  也点不到"。要做的是给这类对象一张全透明的占位 sheet（或允许无 sheet 的对象存在
  并可交互），下一轮单独处理。
