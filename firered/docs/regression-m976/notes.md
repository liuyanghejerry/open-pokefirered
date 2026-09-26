# M976 — 走步循环族（`WalkBackAndForth` / `WALK_SEQUENCE` / `Route`）：原作**没有停靠**

日期：2026-09-26。M975 笔记 §5 把这一族留成"形状不同、需单独评"。本片评完并落地：
它们与漫游族**确实不同**——ROM 在这三族里**一次 `SetMovementDelay` 都没有**。

## 1. 原作那三条路（端到端）

**`MovementType_WalkBackAndForth`（`src/event_object_movement.c:3842-3885`）**：

* Step1（`:3848-3860`）挑方向：本类型的初始朝向；若 `directionSequenceIndex != 0` 则取它的
  `GetOppositeDirection`。
* Step2（`:3862-3885`）先做**回位**（`index != 0 && initialCoords == currentCoords → index = 0`
  并转向反面，`:3868-3872`），再 `GetCollisionInDirection`：
  **`COLLISION_OUTSIDE_RANGE`** ⇒ 序号前进、转身、**并在同一帧**重试新方向（`:3874-3881`）；
  **任何其它拒绝** ⇒ 播 `GetWalkInPlaceNormalMovementAction(facingDirection)`（`:3882-3884`），
  也就是**原地踏步十六帧**（与玩家侧 `walk_in_place_*_normal` 同样十六帧，
  `src/field_player_avatar.c:1434`），**腿不变**。
* Step3（`:3886-3895`）执行动作后直接回 Step1 —— 这一族里根本没有 `SetMovementDelay`。

**`MoveNextDirectionInSequence`（`:3887-3933`）** 形状相同，只是方向来自路线表
`route[directionSequenceIndex]`（`:3917`），回位落在序号 3（`:3914-3915`），
range 分支同样"序号前进 + 同帧走下一项"（`:3919-3926`），其它拒绝同样原地踏步（`:3928`）。
每个 `WALK_SEQUENCE_*` 类型各有自己的包装：拷一份 `g*Directions`（如
`gLeftDownRightUpDirections = {W,S,E,N}`，`movement_type_func_tables.h:506`）并加一条
**回位捷径**（如 `index == 2 && initialCoords.x == currentCoords.x → 3`，`:4187-4190`）；
它们的初始朝向（`:389-407`）就是各自路线的**第一条腿**。
`GetCollisionInDirection` → `GetCollisionAtCoords`（`:4830-4844`）是范围（`:4861-4883`）、
地图、高度与**其它对象**（所以玩家的身体也算，`:4841`）变成"拒绝"的地方。

**端口此前**：每走一步都停靠 `24 + (i*11)%48`、被拒时 `16 + (i*29)%32`（ROM 两者都没有）；
**任何**被挡的瓦片都翻腿（所以往返对会在范围边界卡住 —— 范围拒绝本该只是停一下、腿不变）；
路线序号**每次挑方向都前进**（于是每条腿只有一步，而不是"走到范围把它结束"），而 `Route` 连
范围检查都没有；每个 sequence 类型的初始朝向都是朝下。

## 2. 改了什么（`game.rs`，+213/−67）

* **到达**：走步循环**不停靠**，到达那一帧到此为止（这是端口对 ROM Step1/2 建场帧的替身），
  于是一步接一步恰好隔一帧（每格 17 帧）。漫游三型保留 M975 抽出的停靠。
* **共用尾巴改成 ROM 的拒绝级联**：范围内且空 → 走；**范围**拒绝（一次）→ 往返对转身 /
  路线读下一项，并**在同一帧**试新方向；**其它**拒绝 → `cooldown = 16`（原地踏步那一拍），
  **腿原地不动**。漫游三型保留 M975 的"重抽停靠"。
* **状态**：往返对保持腿直到范围把它结束（既有的回位保留）；路线序号只在范围拒绝时前进，
  外加序号 3 的回位；范围检查现在对 `Route` 也生效；`WALK_SEQUENCE_*` 的初始朝向是它自己路线的第一条腿。

## 3. 测试

`walk_loops_step_without_a_dock_and_rest_in_place_when_refused`（另加 `record_steps` 助手，
`game.rs:67099`、`:67619`）：

* **Chad**（25 号道路，`WALK_DOWN_AND_UP`，范围 x1 y3）：挑方向落在第 21、38、55（朝下 —— 范围允许时腿不变）、
  **72**（朝上 —— 在 y+4 的范围拒绝让他在**同一帧**转身）、89、106（朝上）、
  **123**（朝下 —— 回程到家的序号复位）；到达在第 37、54、71、88、105、122、139 ——
  **相隔正好 17 帧、没有停靠**。随后把玩家身体放到下一格：他**保持腿**原地停十六帧，
  格子空了就继续同一条腿（Chad 是视线训练家，所以测试清空队伍以避开"！"那套仪式）。
* **Miriam**（月见山 1F，`WALK_SEQUENCE_LEFT_DOWN_RIGHT_UP`，范围 x5 y3）：她第一条腿就是初始朝向（西），
  按同一条 17 帧钟挑方向（24、41、…、143），五条西腿走到 x28（范围边界）**之后**才是路线的下一项 ——
  三条南腿到 y7，又是它自己的边界。
* **验过咬人**：把到达停靠改回旧的，Chad 的挑方向滑成 `(21, 91, …)`、断言失败。

## 4. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1426 passed / 0 failed / 10 ignored**（1425 + 新测试） |
| golden | **未动、无需重生成**：trace 场景是真新镇与 3 号道路，两者都没有走步循环对象（`golden_traces_hold` 对已提交的文件通过，`git status` 只有 `game.rs`） |
| 视觉 oracle（全量 70 场景） | **70/70 pass**、`strict_ok: true`、`needs_review: []`、`calibration_ok: true`，690.3 s —— 而且与 M975 那份报告**逐项相同**（受门控非零仍只有 `summary_flip` 25 px；各排除带数字未变：pokecenter 498、starter_yesno 20、四张 PC 56、intro_pause 29、battle_typing 48、field_page 29）。**没有任何 oracle 场景的地图带这类对象**（开场"向导"是脚本叠层，不是这些类型），所以什么都没动。 |
| 内容回归 | **37/37 pass**，65.1 s，退出码 0 —— 这次**不需要**改 harness |
| playthrough | **pass**，13 个里程碑、447 战 / 7 白屏、986.3 s |
| 电池 21 阶段 | **全部 PASS**，37 分 33 秒（证据 `/tmp/m976/battery/`）—— content 37/37、oracle 70/70 严格、playthrough 13/13（988 s） |

## 5. 还剩下的（既有、已知）

* **每种 `WALK_SEQUENCE_*` 的 Step1 回位捷径**（每个类型一条，如 Miriam 的
  `index == 2 && initialCoords.x == currentCoords.x → 3`，`:4187-4190`）：约 24 条小规则，
  需要一张按类型的规格表。没有它们，sequence 对象可能在范围把它拦住之前多走一条腿离家；
  节拍、"腿保持到范围结束"与两种拒绝都已建模。
* **原地踏步的姿势**：ROM 在那十六帧里是**原地迈腿**；端口精灵不动（时序与腿对、姿势不对 ——
  AI 自己没有原地动画）。
* 端口的 `Route` 序号在 4 处回绕，而 ROM 在范围拒绝后可能读过表尾（一个不值得抄的 ROM 怪癖）；
  以及这些族的**第一步**仍等端口那个通行的出生停靠（`(x*7 + y*13) % 24 + 4`），
  而 ROM 在对象的第一个移动帧就开始走 —— 这是每个 NPC 共有的既有偏差。
