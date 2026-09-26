# M974 — 那一帧差：端口全族的停靠计数比 ROM 晚一帧

日期：2026-09-26。M971/M972/M973 三份交接里都挂着同一条：端口的停靠计数比 ROM **晚一帧**。
本片把它修正 —— 这是会**重定时全族**的改动，所以连 oracle 一起重新验了。

## 1. ROM 那一侧的推导（端到端）

* `SetMovementDelay(sprite, d)` 就是 `sprite->tDelay = d`（`src/event_object_movement.c:9154-9157`）。
  本族的调用点：`LookAround_Step2` `:3036`、`FaceDownAndUp`/`FaceLeftAndRight` `:3252`/`:3304`
  （Medium `{32,64,96,128}`）、八个对角/三向 `:3356/:3408/:3460/:3512/:3564/:3616/:3668/:3720`
  （Short `{32,48,64,80}`）、`Rotate*` 的 Step1 `:3766`/`:3810`（固定 48）。
* `WaitForMovementDelay` 是 `sprite->tDelay--; return sprite->tDelay == 0;`（`:9159-9167`）——
  **先减、再判**。Step3 的 `WaitForMovementDelay(sprite) || ObjectEventIsTrainerAndCloseToPlayer(...)`
  因为短路，会先把这次减法做掉，所以唤醒帧上计数**仍然会 tick 一次**。
* `UpdateObjectEventCurrentMovement` 用 `while (callback(...))` 跑（`:5110-5125`），
  而转身动作一次调用就完（`MovementAction_FaceDown_Step0` → `FaceDirection`，`:5285-5289`），
  所以那一帧里 Step3→4→1→2 串完，最后写下 `tDelay = d`。
* **结论：第 N 帧设的停靠 `d`，在第 N+d 帧转身**（第 N 帧末 `tDelay = d`；N+1…N+d 减到 0）。
  Step3 的框判定只能让它**更早**。（判的是 `== 0` 而不是 `<= 0`，所以 `d = 0` 永不失效 ——
  不可达：表里每个值都 ≥ 32，端口的出生停靠也 ≥ 4。）
* 端口原先：第 N 帧设 `cooldown = d`，N+1…N+d 减，**N+d+1** 才转身 —— 每族每次都晚一帧。

## 2. 改了什么（`game.rs`，+31/−10）

* `NpcMovement::rom_movement_delay()`（`game.rs:2734`）—— 本族（LookAround | FaceAnd | Rotate）。
* 倒计时（`game.rs:31398-31410`）多一行：
  `let last_dock_frame = npc.movement.rom_movement_delay() && npc.cooldown == 1;`
  `if !last_dock_frame && encounter.is_none() { npc.cooldown -= 1; continue; }`
  —— 本族在**还欠的最后一帧**转身（也就是 ROM 减到 0 的那一帧），于是第 N 帧设的 `d`
  现在落在 N+d。其余一切照旧。
* M972 的中断行为**未变**：`encounter.is_some()` 在任何一帧都直接落到转身（欠多少都一样），
  与 ROM 的 `||` 一致；转身那一支照旧重新停靠。

## 3. 跟着移动的断言（全部恰好 −1 帧）

| 测试 | 原来 | 现在 |
|---|---|---|
| `look_around_objects_turn_on_their_own_stream`（M969） | `idle_frames(28)`「第 28 帧」 | `idle_frames(27)`「第 27 帧」 |
| `look_around_dock_is_cut_short_by_the_running_player`（M971）走路那一半 | `(18, (6,59), 0)` | `(17, (5,59), 1)` |
| …其跑者那一半（第 1 帧中断） | `(1, (5,59), 17)` | 不变 |
| `look_around_dock_ends_as_the_runner_enters_the_box`（M972） | `(10, (5,59), 8)` | 不变 |
| `face_and_trainers_turn_to_the_runner_through_their_mask`（M973，三处第 1 帧中断） | 欠 18/25/22 | 不变 |
| `face_and_trainers_draw_the_facing_and_hold_their_dock`（M973） | `(14,(33,7),0)` / `(23,(14,7),0)` | `(13,(33,7),1)` / `(22,(14,7),1)` |
| `rotate_trainer_cycles_its_facing_and_draws_nothing`（M973）走路那一半 | `(15,(12,16),0)` | `(14,(12,16),1)` |
| …其跑者那一半（第 1 帧中断） | `(1,(12,16),14)` | 不变 |

到期帧上的 `owed` 现在是 1（停靠还被欠的最后一帧）；有一个 `seen` 瓦片跟着移，是因为走路那只
少走了一帧。**抽到的值没变**（同一条流、同样的下标）。
**证据是测试在追实现、不是反过来**：在改这些断言之前，它们正是以这些数字变红的
（18 vs 17、14 vs 13、15 vs 14、23 vs 22、`owed` 0 vs 1，以及 M969 那条停靠 95 vs 96）。

## 4. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1424 passed / 0 failed / 10 ignored**（基线不变），改动前先用项目自己的工具重生成 golden：`cargo test -p firered-app --lib -- --ignored regenerate_golden_traces`（调用点 `debug_proto.rs:786`；M969 同类改动也这么做）。`assets/golden/sight.jsonl` **只有一行（第 75 帧）、一个字段**变：`st.npcs[0].d` 由 `down` 变 `up`（3 号道路那只 LOOK_AROUND 少年，早一帧）—— **没有任何 `fb` 哈希移动**，`smoke.jsonl` 未动。 |
| 视觉 oracle（全量 70 场景） | **70/70 pass**、`strict_ok: true`、`needs_review: []`、`calibration_ok: true`，708.6 s。每张场景的**受门控**差异都是 0 px，除了 `summary_flip` 那已记录的 25 px（0.0651%）；本族所在场景仍整块落在排除矩形里（pokecenter 442、starter_yesno 31、四张 PC 66 —— 都是"被排除的原始差异"、没有一张进闸门）—— 那一帧的位移对闸门**不可见**，这正是那些带存在的意义。 |
| 内容回归 | **37/37 pass**，48.9 s，退出码 0 |
| playthrough | **pass**，13 个里程碑、**468 战** / 6 白屏、864.0 s —— 战斗数回到 M973 之前的 468（M973 那次是 592），说明这处修正又动了遭遇动力学，但没有破坏任何里程碑 |
| 电池 21 阶段 | **全部 PASS**，35 分 38 秒（证据 `/tmp/m974/battery/`）—— content 37/37、oracle 70/70 严格、playthrough 13/13 |

## 5. 还剩下的（既有近似，未动）

* **漫游族**（`Wander*`、`Walk*BackAndForth`、`WALK_SEQUENCE`、`Route`）仍用旧算术：
  它们的冷却值是端口自己的（走一步后 24–71、被挡时 16–47），而 ROM 抽的是
  `gMovementDelaysMedium` 的 32–128 —— 本来就是近似，重新定相会挪动每一个漫游 NPC
  （oracle 的 `pallet_outdoor`/`pokecenter`/`mart` 场景里都有），却换不来原作一致。
* 端口的**出生停靠**仍是自造的 `(x*7 + y*13) % 24 + 4`（4–27），而 ROM 的第一次停靠同样是
  抽出来的 32–128 / 48 —— 既有、未动（改它会把每个对象的第一次转身都挪走，含 oracle 场景）。
* `player_dashing()` 仍是 M971 记的那个近似。
