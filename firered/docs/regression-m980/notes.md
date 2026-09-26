# M980 — 24 条回位捷径其实**一条规则**；顺带修掉解析表里被顶掉的 4 个真类型

日期：2026-09-26。M976 §5 把"`WALK_SEQUENCE_*` 的每类型回位捷径（约 24 条）"留成一片。
本片把它做完 —— 结论是那 24 条**不是 24 个特例，而是一条规则**；过程中还捡到一个真缺口。

## 1. 制表（24 个 wrapper，逐行核过）

`src/event_object_movement.c:3949-4261` 里 24 个 `MovementType_WalkSequence*_Step1`，每型先
`memcpy` 自己的 `g*Directions`，再应用**恰好一条**主位快捷键，然后交给
`MoveNextDirectionInSequence`。四种形状：

| 条件 | 个数 |
|---|---|
| `idx == 1 && initialCoords.x == currentCoords.x → 2` | 4 |
| `idx == 1 && initialCoords.y == currentCoords.y → 2` | 4 |
| `idx == 2 && initialCoords.x == currentCoords.x → 3` | 8 |
| `idx == 2 && initialCoords.y == currentCoords.y → 3` | 8 |

脚本核对结论：24 个条件**全部**等于"**第一条反向于更早某腿的腿（k∈{1,2}），轴取那条腿自身的轴**"，
**24/24 相符**；路线表顺序与类型名也逐字相符。

## 2. 实现（`game.rs`，+226/−20）

* `enum Axis`（`:2641`）+ `NpcMovement::route_shortcut(&[Direction]) -> Option<(usize, Axis)>`
  （`:2861-2874`）：**6 行推导**取代 24 个特例。
* `NpcMovement::Route` 分支（`:31683-31694`）：在既有的 `route_idx == 3 && tile == home → 0` 之后、
  读路线条目之前，`route_idx == k && home(axis)` 则 `k + 1` —— 与 ROM 的次序一致
  （`MoveNextDirectionInSequence` 的内部复位在 `:3914-3915`，wrapper 的检查在调用它之前）。
  没有新增 `Npc` 字段。

## 3. 顺带捡到的真缺口：解析表里丢了 4 个真类型

解析表此前只列了 24 个 ROM 名中的 **20** 个，另有 **5 个 ROM 里并不存在**的截断名
（`…_DOWN_RIGHT_UP` / `…_LEFT_UP_RIGHT` / `…_RIGHT_DOWN_LEFT` / `…_DOWN_LEFT` / `…_LEFT_RIGHT`，
只在这一处出现，任何资产与测试都不用）。被顶掉的 4 个**真** ROM 类型
（`DOWN_UP_RIGHT_LEFT`、`LEFT_DOWN_UP_RIGHT`、`LEFT_RIGHT_DOWN_UP`、`RIGHT_DOWN_UP_LEFT`）
此前会 spawn 成 `Fixed` —— **定住不走**。现在解析表就是 ROM 的那 24 个（`:2738-2772`）。
数据侧零可见变化：`assets/maps/*/events.json` 只用 10 个序列类型，新旧两集都含。

## 4. 测试（3 处）

1. `walk_sequence_step1_home_shortcut_matrix_matches_the_rom`（`:67999`）：把上面那张 24 行表按
   ROM 字面写进测试，逐行断言 `route_from` = ROM 路线、`route_shortcut` = ROM 条件（**附行号**）、
   `parse` = `Route`；再加一条"没有反向腿 → `None`"。
2. 扩写 Miriam 的 `walk_loops_step_without_a_dock_and_rest_in_place_when_refused`（`:67804`，
   续录 137..=816）：RLE 断言 `R5 U3 L5 D3 R5 U3 L5 D3 R5 U3`、末尾瓦片 (33,4)。
   **东腿在 x28 起步（非主位 → 条件不成立、腿照走，这是负例）**，走到**主位列 x33** 就停
   （不是范围东沿 x38）；北腿到主位瓦片被 `index == 3` 复位收边 —— 于是每圈正好是她 range 的 5×3 矩形。
   注意她此刻 y=7 ≠ 主位 y=4：**x 单轴生效**。
3. `walk_sequence_home_shortcut_compares_its_own_axis_only`（`:67957`）：三之岛港 (13,10) 的
   `…_UP_RIGHT_DOWN_LEFT`（k=2、Y 轴）。南腿停在**主位行 y10**，而他此刻在 x15 列（≠ 主位 x13）——
   **x 不参与比较**；三圈 `U2 R2 D2 L2`，17 帧时钟不变（快捷键属于 Step1 那一行，不是停靠）。

两个动作场景的步长/落点都是**先按 ROM 手推、再跑端口比对**（不是"记录现状"）。`runs_of` 助手在 `:67935`。

## 5. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1428 passed / 0 failed / 10 ignored**（1426 + 2 个新测试）。`golden_traces_hold` 通过 ⇒ `assets/golden/{smoke,sight}.jsonl` **一行未动**（两条 trace 的地图本就没有 WALK_SEQUENCE 对象），故未重生成 ✓ |
| 视觉 oracle（全量 70 场景） | **70/70 pass**、`strict_ok: true`、`needs_review: []`、`calibration_ok: true`，694.4 s；**逐场景记录与 M979 那次完全一致（0 个场景有差异）**；唯一非零门控值仍是文档化的 `summary_flip` 25 px ✓ |
| 内容回归 | **37/37 pass**，64.9 s ✓ |
| playthrough | **pass，13/13**，`{"battles": 463, "whiteouts": 9, "wall_seconds": 787.8}`（M979 为 463/9/786.1）；日志里 M979 的 `Replan` 路径出现 3 次（`[forest] … plan stale … replanning`、`[bill] … ×2`）且**都被吸收** ✓ |
| 电池 21 阶段 | **全部 PASS**，34 分 46 秒（证据 `/tmp/m980/battery/`）—— content 37/37、oracle 70/70 严格、playthrough 13/13（788 s） |

## 6. 观察到但没动

* **ROM 的越界角落**：`MoveNextDirectionInSequence` 在**最后一腿**（idx 3）被范围拒绝时会把
  `directionSequenceIndex` 加到 4，再读 `route[4]` —— 越过那 4 字节的局部拷贝（UB / 栈垃圾）。
  端口是取模回绕（M976 既有行为，本次未改）。数据里那 10 个对象走不到那里：Step1 的主位快捷键
  加 `index == 3` 的主位复位让每圈都在主位收边。
* M976 §5 的另一半（拒绝时**原地踏步的 16 帧腿部动画**）仍未做 —— 时序与腿都对，只是精灵不迈腿。
* 参考：ROM 的 81 个 `MOVEMENT_TYPE_*` 里端口解析 53 个；未列的 30 个是原地踏步/变身/野外树一类，
  数据未使用；`FACE_UP_AND_DOWN`/`FACE_RIGHT_AND_LEFT` 是端口侧别名。
