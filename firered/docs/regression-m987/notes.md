# M987 — 速度表按原作改正：慢三档是**动画驱动**，不是 `sStepTimes`

日期：2026-09-27。M986 §5 报出的那处真偏差（`Speed::frames()` 对 Slower/Slow/Slowest 写成
24/20/32）在本片修掉。根因是端口文档**声称各档都来自 `sStepTimes`** —— 但
`sStepTimes`（`src/event_object_movement.c:8925-8931`）**只索引那五张** `sSpeed*StepFuncs`
（NORMAL/FAST_1/FAST_2/FASTER/FASTEST）；`walk_slower/slow/slowest` 三个动作**根本不调 `NpcTakeStep`**，
像素由各自的 `UpdateWalk*Anim` 按**精灵动画节拍**推进。

## 1. 整张表（逐支推导，附行号）

| 端口 `Speed` | ROM 动作族（宏 → 常量） | ROM 的步进函数 | 帧/格 | 端口原来 |
|---|---|---|---|---|
| `Slowest` | `walk_slowest_*`（`asm/macros/movement.inc:162-165`）→ 0x9B-0x9E | `UpdateWalkSlowestAnim`（`:9007-9019`：`++tDelay > 9` 才走 1px 并清零）= 10 帧/像素 | **160** | 32 ✗ |
| `Slower` | `walk_slower_*`（:15-18）→ 0x08-0x0B | `UpdateWalkSlowerAnim`（`:8959-8973`：`tDelay` 为偶数才走 1px）= 2 帧/像素 | **32** | 24 ✗ |
| `Slow` | `walk_slow_*`（:19-22）→ 0x0C-0x0F | `UpdateWalkSlowAnim`（`:8989-9001`：`++tDelay < 3` 走 1px，否则清零）= 3 帧 2 像素 | **24** | 20 ✗ |
| `Normal` | `walk_<dir>`（:23-26）→ 0x10-0x13 | `sSpeedNormalStepFuncs` 16 × `Step1`（`:8866-8883`） | **16** | 16 ✓ |
| `Fast` | `walk_fast_*`（:36-39）→ 0x1D-0x20 | `sSpeedFast1StepFuncs` 8 × `Step2`（`:8885-8895`） | **8** | 8 ✓ |
| `Faster` | `walk_faster_*`（:60-63）→ 0x35-0x38 | `MovementAction_WalkFaster*_Step0` 明写 `MOVE_SPEED_FASTER`（`:6321-6325`）= 4 × `Step4`（`:8906-8911`） | **4** | 6 ✗（**6 是 ROM 的 FAST_2**，骑车/水流那一档） |
| `Fastest` | **没有 `walk_fastest_*` 宏**（数据到不了）；端口唯一用者是 `Instruction::Slide` | `MovementAction_Slide*_Step0` 明写 `MOVE_SPEED_FASTEST`（`:6385-6389`）= 2 × `Step8`（`:8913-8917`） | **2** | 2 ✓ |

`frames()` 的消费点：`movement.rs:255/256`（`Slide`→Fastest、`PlayerRun`→Fast）、
`game.rs:11784`（移动任务的单条计时）、`:11803`（脚本走位的像素节拍）、
`:11898`/`:11908`/`:11916`（slide/run/jump）以及推石头那幕（`:28199` 的 `Speed::Slower`）；
姊妹表 `in_place_frames()` **本来就是对的**（`walk_in_place_*` 走 `InitMoveInPlace(…, 32/16/8/4)`，
`:6155-6255`），没动。

## 2. 改动 + 重定相

* `crates/firered-data/src/movement.rs`（+34/−16）：`frames()` 按上表改正，每支都引行号；
  模块头与 `in_place_frames` 里两处**过时数字**（"sStepTimes 覆盖全部"、"20 帧"）一并改掉；
  单元测试 `walk_speeds_are_the_roms_step_tables` 现在把七档与各自的来源都钉住 ✓。
* 重定相：**只有 M986 那个推石头跨度测试**需要动（`game.rs`，+11/−2）—— 推石头时长现在**正好等于**
  `Speed::Slower.frames()` = **32**（原来 24），并改成在**第一次释放时 break**（否则按住不放会在石头
  落地后接着推第二格、`movements` 永不为空）。
* **再无别的测试编码旧数字**：数据里 `walk_slower_*` 只出现 **11 次**，全在三个过场
  （`BirthIsland_Exterior` 的 `Movement_DeoxysApproach` 7 次、`CinnabarIsland_Movement_BoatArrive` 2 次、
  `FourIsland_PokemonDayCare_Movement_RetrieveMon` 2 次），**既不在 oracle 的 70 个场景里，
  也不在 golden trace 或 playthrough 的路线里**；数据里其它相关用法是 `walk_fast`（87 次，8 帧，未变）
  与 `walk_in_place_faster`（140 次，走 `in_place_frames`，未变）。

## 3. 附带修掉的偏差

* **推石头的跨度**：石头那一格从 24 帧变成 ROM 的 **32**（`Slower` ✓），M986 那把"整幕锁"随之
  变长 8 帧（测试断言现在直接引用 `Speed::Slower.frames()`，不再写数字）。
* `Faster` 6→4 只有解析器能造出来（数据无 `walk_faster_*`）；`Slowest` 的 160 帧/格目前**无任何数据用法**。

## 4. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1430 passed / 0 failed / 10 ignored**（基线） |
| `cargo test -p firered-data` | **313 passed / 0 failed** |
| golden | **未动、无需重生成**（`golden_traces_hold` 通过；`git status` 只有 `game.rs` 与 `movement.rs`） |
| 视觉 oracle（全量 70 场景） | **70/70 pass**、`strict_ok: true`、`needs_review: []`、`calibration_ok: true`，712.3 s；**与 M986 逐场景完全相同（0 个场景有差异）** —— 没有受门控场景移动，故无需追查"新计时是否对" |
| 内容回归 | **37/37 pass**，48.5 s |
| playthrough | **pass，13/13**，`{"battles": 468, "whiteouts": 6, "wall_seconds": 864.1}`（与 M986 的 468/6/864.3 基本一致）；`Replan` 吸收一次 plan-stale |
| 电池 21 阶段 | **全部 PASS**，36 分 28 秒（证据 `/tmp/m987/battery/`）—— data_tests 313、content 37/37、oracle 70/70 严格、playthrough 13/13（866 s） |

## 5. 备注（重要的口径说明）

这次能**一趟验完**，正因为受影响的数据用法只有那三个过场、而门控场景与走查路线都不覆盖它们。
**oracle 的 0 差异既是"没动坏"的证据，也说明新计时在门控面上没有被直接验过** ——
它的依据是 ROM 的 `UpdateWalk*Anim` 源码（`tDelay` 的奇偶/阈值）本身，
加上 `walk_slower_*` 那三步的端到端可测处（推石头那幕现在正好 32 帧）。
若将来有覆盖那三个过场的场景，它们才是真正的验收面。
