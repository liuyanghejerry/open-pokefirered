# M981 — 被拒时的**原地踏步姿势**（十六帧：迈步 8 + 站立 8，下一拍换腿）

日期：2026-09-26。M976 §5 / M980 §6 都挂着同一条：NPC 被拒时会原地踏步十六帧，
端口的时序与"腿不变"都已对，只差**精灵不迈腿**。本片把姿势补上。

## 1. ROM 那十六帧长什么样（读清了）

* **拒绝时**：`movementActionId = GetWalkInPlaceNormalMovementAction(objectEvent->facingDirection)`
  （`src/event_object_movement.c:3884` 往返对、`:3928` 路线族）。朝向经
  `sWalkInPlaceNormalMovementActions`（`:1083-1089`）挑动作：南/无 → `…_DOWN`（0x25）、
  北 → `…_UP`（0x26）、西 → `…_LEFT`（0x27）、东 → `…_RIGHT`（0x28）—— **朝向决定"行"**。
* **动作本体**：`MovementAction_WalkInPlaceNormalDown_Step0`（`:6185-6190`）→
  `InitMoveInPlace(…, DIR_SOUTH, GetMoveDirectionAnimNum(DIR_SOUTH), 16)`（`:6133-6140`）：
  设朝向 → `SetStepAnimHandleAlternation`（`:4747-4764`）把动画设成
  **`ANIM_STD_GO_<dir>` —— 与普通走路同一个动画**（`sMoveDirectionAnimNums`，`:697-703`），
  并把播放位置 seek 到"轮换下一步该用的那条腿"（`sAnimTable_Standard` 的 `animPos = {1,3,0,2}`，
  `object_event_anims.h:1270-1277`：index 1 → 2、3 → 0）；然后 `animPaused = FALSE`、
  `data[2] = 1`、`data[3] = 16`。
* **帧序**：`Go` 动画是四条 8 帧命令 —— 南 `FRAME(3,8) FRAME(0,8) FRAME(4,8) FRAME(0,8)`
  （`sAnim_GoSouth`，`:177-183`）、北 5,1,6,1（`:185-190`）、西 7,2,8,2（`:192-197`）、
  东 = 西 + `hFlip`。所以这十六帧 = **该朝向那行的"迈步"帧 8 帧 + 它的"站立"帧 8 帧**；
  `MovementAction_WalkInPlace_Step1`（`:6142-6151`）每帧减 `data[3]`，到 0 时 `animPaused = TRUE`，
  精灵**定格在站立帧**。
* **与普通走路的差别**：`InitMovementNormal`（`:5325-5331`）用同一个动画与同一条轮换规则，
  区别只在计数与位移 —— 走路由 `NpcTakeStep` 每次挪 1px、一格 16 次；原地踏步不挪格、由 `data[3]` 数完。
* 玩家侧同款：撞墙时 `PlayerNotOnBikeCollide`（`src/field_player_avatar.c:881`）用的是**同一个**
  `GetWalkInPlaceNormalMovementAction`。

## 2. 端口改动（`game.rs`，+58/−3）

* `Npc::walk_in_place: bool`（`:2449`）：拒绝那一刻置位（`:31793`）、AI 起步时清掉（`:31748`），
  只在走步循环族里被读（`!rom_movement_delay()` 兜住"脚本中途改类型"的残留）。
* `npc_frame`（`:32497`）新增一支，**照着玩家自己的 `step_frame` 原地分支写**：还剩半拍以上
  （`cooldown >= 16/2`）画那条腿的迈步帧，之后画该朝向的站立帧 —— 即端口步态的 `[迈步 9][站立 8]`
  （赋值帧算在迈步半拍里），与它自己普通一步同形。
* 拍子结束时（`cooldown` 减到 0，`:31585`）翻转 `walk_parity`：那十六帧本就是"一步份"的走路动画，
  轮换随之前进（`SetStepAnimHandleAlternation`），所以**下一次踏步换另一条腿**。
* **时钟与"腿不变"都没动**：`cooldown` 仍是 `PLAYER_WALK_IN_PLACE_FRAMES`，拒绝方向仍是同一条腿。

## 3. 测试

扩写 `walk_loops_step_without_a_dock_and_rest_in_place_when_refused`（25 号道路 Chad，数据驱动、
用玩家身体当墙）：录 **34 帧画出的帧号**并断言两整拍：

```
drawn[0..9]  = [4;9]   第一拍用 walk_b 原地迈步（他刚走完一步，到达留下这个 parity）
drawn[9..17] = [0;8]   然后站在站立帧
drawn[17..26]= [3;9]   第二拍换另一条腿
drawn[26..34]= [0;8]
```

（Down 的站立是 0、两条腿是 3/4，见 `facing_frames`。）时钟/腿/朝向的既有断言全部保留。

## 4. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1428 passed / 0 failed / 10 ignored**（与基线同；未加新测试函数，只加强断言） |
| golden | **未动**（`golden_traces_hold` 对已提交文件通过，`git status` 只有 `game.rs`） |
| 视觉 oracle（全量 70 场景） | **70/70 pass**、`strict_ok: true`、`needs_review: []`、`calibration_ok: true`，669.6 s；**与 M980 那次逐场景完全相同（0 个场景有差异）**；唯一非零门控仍是 `summary_flip` 25 px ✓ |
| 内容回归 | **37/37 pass**，48.8 s。首次跑有一个场景 `ConnectionRefusedError`（调试 server 套接字没起来，属已知偶发）：单跑该场景 `--repeat 3` 三次全过，随后全量重跑 37/37 |
| playthrough | **pass，13/13**，`{"battles": 463, "whiteouts": 9, "wall_seconds": 786.2}`；`Replan` 路径又吸收了 3 次计划过期 |
| 电池 21 阶段 | **20 PASS，content 阶段环境性失败**：`pewter-nidoran-call` 报 `ConnectionRefusedError`（端口进程没起来，15.0 s），其余 36 个 pass；**单独重跑 `--only content` 37/37 全绿（49 s，证据 `/tmp/m981/content-retry/`）**。
| ⚠ 值得单独修 | 这类偶发**已经重复出现**（M970 是 `cinnabar-gym-quiz-door`、M981 是 `pewter-nidoran-call`，M972/M978 也各撞过一次）—— 都是调试端口在 15 s 内没起来。下一片值得**加固内容回归的进程启动**（对 `ConnectionRefusedError` 做有界重试 / 拉长启动等待），否则每轮电池都有大约一次假红。 |

## 5. 观察到、**没动**的三条（登记给后续）

1. **原地踏步的拍长比 ROM 多一帧**：ROM 的 `data[3] = 16` 在**拒绝那一帧就被减到 15**（`while` 链在
   拒绝帧里跑完 Step2→Step3→动作 Step0/Step1），所以动作占十六帧；端口这一拍是 **17** 帧
   （拒绝帧 + 16 个递减帧），与它自己"到达帧 = 建场帧"的约定一致。按"时钟别动"保持原样；
   要 ROM 精确的 16 就是 `cooldown = PLAYER_WALK_IN_PLACE_FRAMES - 1`。
2. **走步循环每格的帧数**：按同一处 `while` 链，ROM 的走步循环**没有建场帧**（第一次 `Step1` 的 1px
   就在设动作那一帧），即**一格 16 帧**；端口是 **17 帧/格**（玩家侧是 16 ✓）。
   这与 M976 笔记里"每格 17 帧"的记载**冲突** —— 改它会牵动 M976/M980 的全部挑方向/到达断言，
   所以本片只报告、不擅改。
3. **玩家撞墙**在 ROM 里也是这十六帧原地踏步（`PlayerNotOnBikeCollide`，`field_player_avatar.c:881`），
   而端口的 `player_in_place` 只在推石头时置位 —— 玩家撞墙仍画站立帧；本次未碰。
