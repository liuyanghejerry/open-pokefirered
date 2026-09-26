# M971 — LOOK_AROUND 的视线训练家会转向**冲刺**中的玩家（M969 记的那条分支）

日期：2026-09-26。M969 把 `LookAround` 换成原作的两次随机抽取时，笔记 §6 留了一条：
Step4 在抽签**之前**会先问 `TryGetTrainerEncounterDirection(objectEvent, RUNFOLLOW_ANY)`
（`src/event_object_movement.c:3059-3061`）—— 视线训练家的框里若有**冲刺中**的玩家，就转向他
而不是抽签；端口没有这条分支。本片补上。前期路线上视线训练家满地都是，所以这是**行为**上的缺口，
不是像素。

## 1. 原作那条分支到底要求什么（逐行核过）

`MovementType_LookAround_Step4`（`:3054-3066`）只有在
`TryGetTrainerEncounterDirection` 返回 `DIR_NONE` 时才走 `directions[Random() & 3]`
（`:3061-3062`），然后 `SetObjectEventDirection`（`:3064`，`:2497-2507` 同时设朝向与移动方向）。
判定是 `ObjectEventIsTrainerAndCloseToPlayer`（`:2772-2799`）+ `TryGetTrainerEncounterDirection`
（`:2992-3014`）：

* **谁算**：`TestPlayerAvatarFlags(PLAYER_AVATAR_FLAG_DASH)`（`:2783`）。这个旗标**只在**
  `PlayerNotOnBikeMoving` 的冲刺分支里升起（`src/field_player_avatar.c:517-524`，`PlayerRun`/`PlayerRunSlow` 之后），
  并由 `npc_clear_strange_bits`（`:178-184`；`player_step` 每帧调，`:145`）清掉。所以是**跑鞋冲刺**
  专属：**自行车**（`MovePlayerOnBike`）从不设它，冲浪（`PlayerWalkFast`）与脚本跑也不设；
  任何没跑起来的那一帧（没按方向、被挡）都会把它清掉。
* **谁触发**：`TRAINER_TYPE_NORMAL` 或 `TRAINER_TYPE_BURIED`（`:2785`），**不查**"是否已被击败"。
* **多远**：**正方框** `objX ± trainerRange_berryTreeId`、Y 同理（`:2786-2795`）—— 不看朝向、
  不走路径/碰撞检查。注意它**不是**视线对战的射线（那是 `GetTrainerApproachDistance`，
  `src/trainer_see.c:123-147`，带方向与 `CheckPathBetweenTrainerAndPlayer`）。
* **朝哪**：`gGetVectorDirectionFuncs[RUNFOLLOW_ANY=0]` = `GetVectorDirection`
  （`data/object_events/movement_type_func_tables.h:185-187`）：`|dx| > |dy|` 走东西、否则南北
  （平手走竖向）。Step4 接着回到 Step1 → 重新走一次 Step2 的停靠。

同一个调用还出现在 `FACE_*_AND_*` 家族与两个 `Rotate*` 类型里（带不同的 mask，`:3274`…`:3830`）。

## 2. 端口改了什么（`game.rs`，+172/−20）

* `FireRedGame::player_dashing()`（`game.rs:30960`）：把演员的 run 旗标减去自行车 / 脚本
  `player_run_*` / 旋转推挤这三种同样走 `MOVE_SPEED_FAST_1` 但**从不**升 DASH 的移动
  （`GetPlayerSpeed` 的分支，`src/bike.c:363-371`）。
* `FireRedGame::trainer_encounter_direction()`（`game.rs:30974`）：原作的 NORMAL 判定 +
  `sight`（= `trainerRange_berryTreeId`）上的**切比雪夫框** + `GetVectorDirection`；
  `None` 即原作的 `DIR_NONE`。
* `tick_npcs` 里算一次 `dashing`（`game.rs:31007`）；`NpcMovement::LookAround` 那一支先问这条分支、
  只有 `None` 才抽签（`game.rs:31114`）；Step2 的停靠抽取**照旧无条件**。
* 把 `set_running(...)` 挪到 `tick_npcs()` **之前**（`game.rs:73404-73422`），让对象读到**这一帧**的
  冲刺旗标 —— 原作的顺序就是玩家步进在 CB1（`DoCB1_Overworld`，`src/overworld.c:1396-1418`）、
  精灵回调在 CB2（`OverworldBasic` → `AnimateSprites`，`:1460`）。两处旧调用之间没有任何东西读这个
  旗标，所以这一步除了新分支之外是惰性的。

## 3. 测试

`look_around_sight_trainer_turns_to_the_running_player`（`game.rs:66608`），用**真实数据 + 真实输入**：
10 号道路的 PICNICKER **Carol**（(7,60)、`MOVEMENT_TYPE_LOOK_AROUND`、`TRAINER_TYPE_NORMAL`、
sight 2，见 `assets/maps/Route10/events.json`）；玩家在 (6,59)、`running_shoes = true`，
**按住 B + 右**（真正的 2 px/帧 冲刺）。

* 她的出生停靠 `(7*7 + 60*13) % 24 + 4 = 17` 在第 18 帧到期，那一刻玩家在 (9,59)
  （东 2、北 1，**不在**她的十字线上，所以不会触发视线对战）。
* 断言 `facing == Right`（朝着跑者，`|dx| > |dy|`），**并且**对象那条随机流**只前进一步** ——
  只有 Step2 的停靠抽了一次，Step4 的朝向抽取**根本没跑**。
* 第二段（同一场景、不按 B）：断言 `!is_running()`、朝向 == 抽到的
  `LOOK_AROUND_DIRECTIONS[s1]`、停靠 == `LOOK_AROUND_DELAYS[s2]`（两次抽取）。
* **测试咬人**：把 `dashing` 强制成 `false` 时它红在"turned to the running player"
  （抽签给的是 `Up`，期望 `Right`）；走路那一半本来就覆盖了不冲刺的路径。

## 4. 验证

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1420 passed / 0 failed / 10 ignored**（1419 + 新测试） |
| 内容回归 | **37/37 pass**，65.4 s |
| playthrough | `status: pass`、13 个里程碑、468 战、6 白屏、863.2 s |
| 电池 21 阶段 | **全部 PASS**，36 分 15 秒（证据 `/tmp/m971/battery/`）—— content 37/37、oracle 70/70 严格、playthrough 13/13 |

> 口径说明：两个脚本都**从不**"按住 B 同时按方向"（所有 tap 都是一帧；脚本与 oracle 的
> `hold B 4` 场景里都没有 B+方向的组合）—— 所以那两项门控是"**没有回归**"的证据，
> **不是**这条分支的覆盖。oracle 也没有任何场景能冲刺。**正面证据只有那条 Rust 测试。**

## 5. 还剩下的（都写在报告里，没有硬凑）

1. **Step3 的停靠可被打断**（`:3044-3052`）：同一个方框判定允许冲刺玩家**把停靠截短** ——
   ROM 会在玩家进框后约 1 帧内转身。端口的 `cooldown` 不建模这一条，所以端口的转身只在停靠到期时
   发生：对一个**穿过**方框的跑者，只有到期那一刻正好落在他穿越窗口里才会转身。
   改动很小（同一个助手），但它会重新给 LOOK_AROUND 的转身定时，所以本片没做。
2. **同一家族的其它移动类型**：`FACE_*_AND_*`（`:3274`…`:3742`）对应端口的 `NpcMovement::FaceCycle`，
   它已经与 ROM 有偏差（确定性轮转而不是抽签）；`Rotate*`（`:3786`/`:3830`）端口整类没建。
   本数据集 410 个视线训练家里：45 个 LOOK_AROUND（**已覆盖**）+ 49 个 `FACE_*_AND_*` +
   1 个 `ROTATE_COUNTERCLOCKWISE`（七之岛 Seavault 峡谷入口的 Mason）落在 ROM 这条分支里；
   其余 315 个用的是 ROM 从不喂给这个调用的 `FACE_*`/`WANDER_*`/`WALK_*`。
3. 一处端口级的近似（值得知道）：`player_dashing()` 复用了演员的 run 旗标，于是"按着 B 站着不动
   或被墙/NPC 挡住"也算冲刺，而 ROM 在任何没跑起来的一步尝试里都会清掉 DASH。这里沿用了端口
   唯一那套冲刺模型，没有再造第二套。
