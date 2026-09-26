# M975 — 漫游族也照原作：方向从表里抽、停靠用 `gMovementDelaysMedium`

日期：2026-09-26。M974 笔记 §5 把"漫游族的冷却值是端口自造的"留成了一条待评项，
当时的判断是"重新定相换不来原作一致"。本片把这条判断**用证据推翻了**：漫游族与视线族
**形状相同**（同一个七步循环、`Random()` 抽方向与停靠），只是端口当年填了自造的数；
而 `WalkBackAndForth` / `WALK_SEQUENCE` / `Route` 才是**另一种形状**（ROM 那边根本没有停靠）。

## 1. 原作那六种漫游（端到端）

`include/constants/event_object_movement.h:7-11, 85` 的六种：`WANDER_AROUND`（0x2，
`event_object_movement.c:2693`）、`…_AROUND_SLOWER`（0x50，`:2694`）、`…_UP_AND_DOWN`（0x3，`:3068`）、
`…_DOWN_AND_UP`（0x4，同函数）、`…_LEFT_AND_RIGHT`（0x5，`:3137`）、`…_RIGHT_AND_LEFT`（0x6，同函数）。
每种都是七步循环：

* Step0 清 → Step1 面向（`GetFaceDirectionMovementAction`，一帧）→
* **Step2 瞬时面向并抽停靠**：`SetMovementDelay(sprite, gMovementDelaysMedium[Random() & 3])`
  = `{32,64,96,128}`（`:2716`、`:3090`、`:3159`），**返回 TRUE**（与 LOOK_AROUND 的 Step2 不同，
  所以 Step3 的第一次减法与它同帧）；
* Step3 `WaitForMovementDelay`（`:2721-2729`）—— **没有框判定**：漫游者从不被玩家打断；
* Step4 **从本类型的表里抽方向**：`gStandardDirections[Random() & 3]`（`:2740`）、
  `gUpAndDownDirections[Random() & 1]`（`:3113`）、`gLeftAndRightDirections[Random() & 1]`（`:3182`），
  面向它；若 `GetCollisionInDirection` 拒绝（`:2741`、`:3114`、`:3183`；`:4820-4844` 查地图/范围/
  其它对象/高度），就直接回 Step1 —— 而 Step1 **在同一帧里再抽一次新停靠**；
* Step5/6 设并执行走路（`GetWalkNormalMovementAction` 16 帧；`…_SLOWER` 用
  `GetWalkSlowerMovementAction`，`:2754`），然后回 Step1。

**端口此前**：形状一样但数值自造 —— 方向来自 `(clock + cooldown + i*37) % 4`（轴对靠对象下标交替），
停靠是"走一步后 `24 + (i*11)%48`、被拒时 `16 + (i*29)%32`"，**被拒的那一步也不会面向抽到的方向**
（ROM 会），`…_DOWN_AND_UP`/`…_RIGHT_AND_LEFT` 掉进 `Fixed`，初始朝向一律朝下
（而 `gInitialMovementTypeFacingDirections`，`:362-366`，说的是北/西等）。

## 2. 改了什么（`game.rs`，+278/−69）

* 三张方向表各定义一次（`STANDARD_DIRECTIONS`、`UP_AND_DOWN_DIRECTIONS`、`LEFT_AND_RIGHT_DIRECTIONS`），
  M973 的 `FaceSpec` 改成指向它们；M969 那份重复的 `LOOK_AROUND_DIRECTIONS` 退役。
* 漫游分支用 `npc_rng.next(4|2)` 从那些表里抽；到达后的停靠变成 `DELAYS_MEDIUM[draw]`；
  被拒的那一步**会面向抽到的方向**、并在同一帧抽新停靠（存的时候少一帧 —— 那一帧的倒计时块已经跑过，
  而 ROM 的 Step3 与它同帧）。
* `rom_movement_delay()` 覆盖漫游三型，于是 M974 那条"还欠的最后一帧就是转身帧"对它们同样生效。
* 解析：补上四个轴对别名、六型的 ROM 初始朝向、`…_AROUND_SLOWER` 映射到漫游循环
  （它的半速步伐没建模 —— 端口的 NPC 只有一个步速）。
* 共用尾巴里三处"被挡"检查收成一个 `blocked` 布尔（顺序与副作用不变），好让漫游分支照 ROM 的形状走；
  按对象的下标式 `clock` 助手删掉。

## 3. 测试

**新** `wander_around_draws_its_direction_and_dock`：真新镇 SIGN_LADY —— 第一次抽取的朝向 =
`STANDARD_DIRECTIONS[Random() & 3]`，自由那一步到达后的停靠 = `DELAYS_MEDIUM[Random() & 3]`
（断言成 `cooldown + 1`，即 ROM 那个 Step2/Step3 同帧）、走到的瓦片就是抽到方向的邻居；
随后跑 1200 帧监视器，断言之后每一次抽取都按表抽方向、每一次被拒都在**同一帧**抽新停靠
（`refused >= 1` 保证这条路径被走到；她在该地图对象表里排第一，所以一帧内不会先有别人的抽取）；
另外用实验室的 AIDE3 覆盖两项表与 ROM 的初始朝向（朝北）。**验过咬人**：把到达停靠改回旧的
就红在"到达时自己那次抽取"（24 + 1 vs 抽到的 32）。

跟着更新的：`trainer_win_pays_money`（3 号道路的 Robin 现在按 `:363` 朝**北**，所以玩家站在他上方）、
M969 那条（大堂漫游者同流抽取 → 逐帧快照）、M971 走路那一半（逐帧快照；等值断言改成两条取值断言）、
M973 的"恰好两次抽取"断言取消（同一帧里可能有漫游者抽取；真正钉住 Step4/Step2 的是快照推出的值）。

## 4. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1425 passed / 0 failed / 10 ignored**（1424 + 新测试）。golden 用项目自己的工具重生成：`sight.jsonl`（3 号道路）**138 行里 107 行**变、只动 `npcs`（朝向 `d` 91 次、位置 `y` 16 次，**没有任何 `fb` 哈希移动**）；`smoke.jsonl`（真新镇）**79 行里 75 行**变、全是 `npcs`，另有 **14 行**的帧缓冲哈希变（第 21–34 帧：某个漫游者站到了不同瓦片上 —— 像素闸门是 oracle，而它是绿的）。 |
| 视觉 oracle（全量） | **70/70 pass**、`strict_ok: true`、`needs_review: []`、`calibration_ok: true`，687.2 s。**受门控的非零**仍只有 `summary_flip` 那 25 px（自 M974 未变）；其余差异全落在已登记的 NPC 排除带里：`pokecenter` 498（原 442）、四张 PC 56（原 66）、`starter_yesno` 20（原 31，实验室 Aide2 的流被 Aide3 的新抽取挪了一格），`intro_pause`/`battle_typing`/`field_page` 未变 —— 全部可归因于本片，没有一张进闸门。 |
| 内容回归 | 第一次**失败一例**：`every-ingame-trade-swaps-the-requested-mon`（"NIDORINA never arrived"）。手动对着调试服务器诊断：11 号道路检查站里的交换者 **Turner** 是 `MOVEMENT_TYPE_WANDER_LEFT_AND_RIGHT`（范围 x2 y1），而那条用例把"站在他家下方"写死成固定瓦片；按 ROM 抽到的方向，他在不同帧会站在 (8,3)/(7,3)，于是 A 键按空了。**端口交互本身是对的**（站在他**当下**瓦片下方朝上就能开交换）—— 修在 harness：新增第 6 个 `trades` 字段点名这位漫游者，`stand_below_the_trader()` 先用 `get_npcs` 把他当前瓦片读出来再重定位/重朝向（`scripts/content_regression.py`，+30/−10，**端口代码没改**）。重跑 **37/37 pass**，49.0 s，退出码 0。 |
| playthrough | **pass**，13 个里程碑、**448 战** / 7 白屏、988.4 s |
| 电池 21 阶段 | **全部 PASS**，38 分 07 秒（证据 `/tmp/m975/battery/`）—— content 37/37、oracle 70/70 严格、playthrough 13/13（990 s） |

## 5. 还剩下的（既有近似，未动）

* `WalkBackAndForth` / `WALK_SEQUENCE` / `Route` 仍是端口自己的停顿（ROM 那边**完全没有停靠**）——
  形状不同，属于另一片（oracle 把开场向导那几帧钉在 0 px，所以改它得单独评）。
* `…_AROUND_SLOWER` 的半速步伐没建模（端口的 NPC 只有一个步速）；它的循环与 Medium 停靠已建。
* 端口的**出生停靠**（`(x*7 + y*13) % 24 + 4`）仍在顶替 ROM 那第一次抽出的 Medium ——
  未动，而且这正是上面那条交换用例"写死瓦片会脆"的根源（端口的第一次抽取落在 ≤28 帧，
  ROM 的 ≥33 帧）。
