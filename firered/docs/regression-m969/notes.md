# M969 — LOOK_AROUND 换成原作的两次随机抽取（并把随机带来的场景差记成排除带）

日期：2026-09-26。M968 §4 把 `starter_yesno` 那 20 px 定性成"原作随机挑朝向"，
并留下两条出路：**建模机制** / **给 oracle 加排除带**。本片两条都做 —— 它们回答的是两半：
机制是端口的行为，排除带是门控的诚实。

## 1. 原作那一"转身"到底是什么（全部核过）

`MovementType_LookAround`（`src/event_object_movement.c:3017-3066`）一次转身花**两次**
`Random() & 3`：

* **朝向** —— Step4（`:3054-3066`）：`direction = directions[Random() & 3]`，
  表是 `gStandardDirections` = `{DIR_SOUTH, DIR_NORTH, DIR_WEST, DIR_EAST}`
  （`src/data/object_events/movement_type_func_tables.h:183`），然后 `SetObjectEventDirection`。
* **停靠** —— Step2（`:3033-3042`）：`SetMovementDelay(sprite, gMovementDelaysMedium[Random() & 3])`
  = `{32,64,96,128}` 帧（`:679`），存在 `sprite->tDelay` 里，由 `WaitForMovementDelay`
  （`:9159-9167`）在 Step3（`:3044-3052`）数完。

**转身本身在像素上是瞬时的**：Step1（`:3027-3031`）跑
`GetFaceDirectionMovementAction(facing)` → `MOVEMENT_ACTION_FACE_DOWN/UP/LEFT/RIGHT`
（`include/constants/event_object_movement.h:88-91`），动作步是
`{FaceX_Step0, PauseSpriteAnim}`（`src/data/object_events/movement_action_func_tables.h:638-656`、`:7907-7911`），
而 `FaceDirection`（`:5276-5283`）只设朝向与静止帧。唯一的时钟就是那个停靠。

## 2. 端口改了什么（`game.rs`）

* `NpcMovement::LookAround` 的文档重写（`:2478-2485`），原来那个固定轮转
  `[Down,Up,Left,Right][i % 4]` 取消。
* 新增一条**专用随机流** `npc_rng: EncounterRng`（`:12811`，种子 `:13636`）—— 与 `trainer_id`
  同一手法，这样共享的遭遇/战斗流**逐字节不变**（对战场景对帧数敏感，见 `regression-m509`）。
* 常量 `LOOK_AROUND_DIRECTIONS` / `LOOK_AROUND_DELAYS`（`:30942-30949`）；tick 里改成
  从 `gStandardDirections` 抽朝向、转身、再从 `gMovementDelaysMedium` 抽停靠并设 `cooldown`
  （`:31042-31061`，注释带全部 file:line）。既有的出生冷却顶上原作那第一次停靠
  （原作初始朝向也是南，与端口一致）。
* 新测试 `look_around_objects_turn_on_their_own_stream`（`:66506-66541`）：复现 LCG、断言抽到的
  朝向**与停靠**，并断言共享流 `rng.calls()` 没动。

## 3. 门控那一半（`scripts/visual_oracle.py`）

* **`starter_yesno`**（要的那张）：Aide2 自己那个 16×32 盒 `(128,136,144,160)`（在屏幕底边被裁）。
  核对：原始 31 px、被带遮掉后 **0**，31 个像素**全部**落在带内，场景其余部分逐像素一致。
* **必要的连带**（端口其它**可见**的 LOOK_AROUND 对象也跟着重新摆姿势了）：
  `pokecenter` 第二条带 `(64,104,80,136)`（大堂少年，在 (4,7)；原始 442 → 0）与
  `PC_BOOT_SCENE`/`PC_SELECT_SCENE`/`PC_MENU_SCENE`/`PC_MENU_DEPOSIT_SCENE` 的带
  `(0,136,16,160)`（同一个少年在屏幕左下角；每张原始 66 → 0）。实验室 Aide1 在 (3,11) 不需要 ——
  那台摄影机下它的精灵整只都在屏幕外。
* pc_* 驱动里那条 `require(... d == "left")` 是钉住旧规则的，改成
  `require(any(n["y"] == 112 ...))`；`PC_MENU_PRE_WAIT` 与三处场景文档同步改成"冻结的姿势是
  ROM 的钟走到的那一次抽取"。

## 4. 顺带必须做的一件事：重生成 golden trace

`assets/golden/sight.jsonl` 得重新生成 —— `golden_traces_hold` 断在 `st.npcs[0].d`
（3 号道路那只 LOOK_AROUND 的少年）。用的是项目自己记的
`cargo test -p firered-app --lib -- --ignored regenerate_golden_traces`；
**只有 `npcs` 字段变了**（第 76 帧起 down→up），没有任何 `fb` 哈希移动，`smoke.jsonl` 未动。
不做这一步，套件会是 1418/1。

## 5. 数字与门控

* `cargo test -p firered-app --lib` = **1419 passed / 0 failed / 10 ignored**（1418 + 新测试）。
* 全量 oracle（70 场景，720.5 秒，退出码 0）：**`strict_ok: true`、`calibration_ok: true`、
  `needs_review: []`、70/70 pass**。**受门控的非零只剩**既有的 `battle_move_anim` 182 px 与
  `summary_flip` 26 px；`starter_yesno` 0（原始 31）、`pokecenter` 0（原始 442）、四张 pc_* 各 0（原始 66）；
  其余对战/菜单/野外场景原始也是 0。
* 子代理另外跑了 `playthrough_frlg.py`：**13/13 里程碑、468 战、864.6 秒**
  （LOOK_AROUND 对象里包含 47 个视线训练家，所以视线射线会动 —— 这是这次改动的爆炸半径）。
* 电池 21 阶段：**全部 PASS**，36 分 26 秒（证据 `/tmp/m969/battery/`）—— oracle 70/70 严格通过、playthrough 13/13、内容回归 37/37。

## 6. 还剩下的

* **Step4 里那条没建模的分支**：`TryGetTrainerEncounterDirection(objectEvent, RUNFOLLOW_ANY)`
  （`:3059-3061`）—— 一个 LOOK_AROUND 的**视线训练家**在视线框内看到**冲刺**的玩家时会转向他
  而不是抽签。端口没有这条分支（它的视线检查是自己那套射线测试）。这次改动没有让它更糟，
  但它现在是这个 step 里剩下的唯一差异。
* 跨片登记不变：送出场景残留 45 px（OBJ/BG 分层）与 226 px（t=95 压帧）；
  `battle_move_anim` 182 / `summary_flip` 26。
