# M988 — 速度表的端到端覆盖（补 M987 §5 的验收缺口）+ 顺带发现"玩家侧脚本走位"的偏差

日期：2026-09-27。M987 把速度表改正后，笔记 §5 自己点出：受影响的三个 `walk_slower_*` 过场
**不在任何门控面上**，所以新计时只有源码依据 + 推石头那一幕可测。本片补上**执行器级的逐帧**覆盖
（**纯测试改动**，无引擎/表改动）。

## 1. 端到端用例：`scripted_walk_speeds_cross_a_tile_in_their_frames`

新增于 `crates/firered-app/src/game.rs`（紧邻既有的 `movement_task_walks_a_tile_in_sixteen_frames`），
走端口自己的脚本走位惯例 —— 给真实地图上的对象（PewterCity 的 GymGuide，向西一格）推一个
`MovementTask`，再用 `idle_frames` 逐帧看。**这条执行路径就是那三个 `walk_slower_*` 过场走的同一条**
（NPC 目标 → 线性插值；与 `pushing_into_an_obstacle_…`/`a_boulder_push_…` 同一种
`game_on` + `idle_frames` + 瓦片/像素断言的写法）。

六个速度各起一局新游戏，每档都断言（`wanted` 是**ROM 推出的字面值**，不是从表里读的，
所以表被改也会被抓）：

* **表本身**：`speed.frames() == wanted`（4/8/16/24/32/160 ✓）；
* **半程像素**：第 `wanted/2` 帧时 `px` 正好是起点 − 8px、`py` 仍在原行 ✓；
* **不是早一帧落地**：第 `wanted − 1` 帧 `px` 仍严格大于目标 ✓；
* **正好落在表上那一帧**：第 `wanted` 帧 `px` 等于目标像素、`tile()` 等于目标格、
  随后任务自然退休（`movements.is_empty()`）✓。

顺带用一次性探针量下的端口时序记录：**排程帧就吃掉第一个像素**（`Faster` 实测 f1=668、f2=664、
f3=660、f4=656 → 落地恰在第 4 帧 = `frames()` ✓；`Slow` 是 0.667px/帧、第 24 帧落地 ✓）——
所以"表里的帧数 = 落地帧数"是**逐帧钉死**的。
**验过咬人**：把 `Slower` 临时改回 24，用例立刻红（`Slower in the table: left 24 right 32`），改回即绿。

## 2. 邻表也钉住（防两张表互换）

* `walk_slow_right` → **24**（动画节拍）vs `walk_in_place_slow_right` → **32**（`InitMoveInPlace` 自己那档）
  ⇒ 这两张表一互换就红 ✓；
* `walk_slowest_right` → 160 ✓；`walk_fast_right` → 8 ✓；`walk_faster_right` → 4 ✓；
  `walk_in_place_faster_right` → 4 ✓。

（ROM 里 `walk_in_place_*` 只有 slow/normal/fast/faster 四族，`asm/macros/movement.inc:40-55`；
端口解析器还宽容接受 `walk_in_place_slower_*`/`…_slowest_*`，那不是 ROM 名，故没拿它当断言对象。）

## 3. 顺带报出的一处偏差（**没动**，登记）

**玩家侧的脚本走位**（`applymovement LOCALID_PLAYER`）在端口里是**每帧 1px 由场地驱动、任务只按
`frames()` 计时补足剩余帧**，所以慢速档在玩家身上是"16 帧走完 + 空等"，而 **NPC 路径才是按表插值**
的这一条。数据里那三处慢速走位**都是 NPC**，因此不受影响；要对齐得把玩家侧也改成插值 —— 单开一片。

## 4. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1431 passed / 0 failed / 10 ignored**（基线 1430 ＋ 本片新增那一个） |
| `cargo test -p firered-data` | **313 passed / 0 failed**（表本身没再动） |
| 视觉 oracle / 内容回归 / playthrough | **本片没有运行** —— 这是**纯测试**改动（`git status` 只有 `crates/firered-app/src/game.rs`，+79 行；`movement.rs` 与已提交状态逐字节一致，无引擎/表改动）。M987 那次电池（oracle 70/70、内容 37/37、playthrough 13/13）**仍然有效，但不是本次跑出来的**。 |

> 口径：现在 `Speed::frames()` 的慢三档有**两层**保护 —— 数据 crate 的单元测试（表值）
> ＋ 本用例（执行器逐帧：半程像素与落地帧）。数据里那三个过场走的就是这条被逐帧验过的路径。
