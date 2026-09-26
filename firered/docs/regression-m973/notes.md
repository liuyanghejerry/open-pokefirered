# M973 — `FACE_*_AND_*` 整族与 `Rotate*`：原作是**抽签**，端口此前是确定性轮转

日期：2026-09-26。M971/M972 把 LOOK_AROUND 那三个分支（Step4 的遭遇方向、Step2 的停靠抽取、
Step3 的停靠截短）做齐之后，同一族里还剩十种 `FACE_*_AND_*`（本数据集 49 个视线训练家）
与 `Rotate*`（1 个）。本片把它们一起建上。

## 1. 原作读出来的事实（逐行）

**`FACE_*_AND_*` 家族是抽签、不是轮转** —— 所以端口的 `FaceCycle` 是**真偏差**，不只是缺分支。
每个类型是 `src/event_object_movement.c:3232-3750` 里的一套 5 步函数，关键是 Step4
（以 `FACE_DOWN_AND_UP` 为例，`:3268-3281`）：

```c
memcpy(directions, gUpAndDownDirections, sizeof ...);
direction = TryGetTrainerEncounterDirection(objectEvent, RUNFOLLOW_NORTH_SOUTH);  // :3274
if (direction == DIR_NONE) direction = directions[Random() & 1];                  // :3278
SetObjectEventDirection(objectEvent, direction); sprite->data[1] = 1;
```

| 类型 | Step4 的 mask | 表（`movement_type_func_tables.h`） | 抽签 | Step2 停靠 |
|---|---|---|---|---|
| FACE_DOWN_AND_UP | NORTH_SOUTH（`:3274`） | `{S,N}` `:217` | `& 1` | Medium（`:3252`） |
| FACE_LEFT_AND_RIGHT | EAST_WEST（`:3326`） | `{W,E}` `:229` | `& 1` | Medium（`:3304`） |
| FACE_UP_AND_LEFT | NORTH_WEST（`:3378`） | `{N,W}` `:261` | `& 1` | Short（`:3356`） |
| FACE_UP_AND_RIGHT | NORTH_EAST（`:3430`） | `{N,E}` `:271` | `& 1` | Short（`:3408`） |
| FACE_DOWN_AND_LEFT | SOUTH_WEST（`:3482`） | `{S,W}` `:281` | `& 1` | Short（`:3460`） |
| FACE_DOWN_AND_RIGHT | SOUTH_EAST（`:3534`） | `{S,E}` `:291` | `& 1` | Short（`:3512`） |
| FACE_DOWN_UP_AND_LEFT | NORTH_SOUTH_WEST（`:3586`） | `{N,S,W,S}` `:301` | `& 3` | Short（`:3564`） |
| FACE_DOWN_UP_AND_RIGHT | NORTH_SOUTH_EAST（`:3638`） | `{S,N,E,S}` `:311` | `& 3` | Short（`:3616`） |
| FACE_UP_LEFT_AND_RIGHT | NORTH_EAST_WEST（`:3690`） | `{N,W,E,N}` `:326` | `& 3` | Short（`:3668`） |
| FACE_DOWN_LEFT_AND_RIGHT | SOUTH_EAST_WEST（`:3742`） | `{W,E,S,S}` `:331` | `& 3` | Short（`:3720`） |

两点值得记住：三种"三向表"里**有重复项**（`{N,S,W,S}` 在四个下标里两次是南），
而且**对角/三向用 `gMovementDelaysShort {32,48,64,80}`（`:681`）、两种轴对用
`gMovementDelaysMedium {32,64,96,128}`（`:679`）**。十种都带 Step3 的框中断
（`:3259, :3311, …`）。`gMovementDelaysLong`（`:680`）声明了但**从未使用**。

**`Rotate*` 确实是轮转**：`MovementType_RotateCounterclockwise_Step3`（`:3781-3790`）是
`direction = TryGetTrainerEncounterDirection(obj, RUNFOLLOW_ANY); if (DIR_NONE) direction = directions[facingDirection];`，
表是 `gCounterclockwiseDirections {S,E,W,S,N}`（`:340`，按当前朝向索引 → 南→东→北→西→南），
停靠固定 `SetMovementDelay(sprite, 48)`（`:3766`/`:3810`）——**一次抽签都没有**。
（它的 Step2 返回 FALSE，`:3772-3780`，所以转身比唤醒晚一帧；FACE 家族的 Step3 返回 TRUE、同帧串完。）

**端口此前的真偏差**：(a) `FaceCycle` 是确定性轮转**而且除出生那一次外根本不设冷却** ——
那些对象在 ROM 会保持一个朝向 32–128（或 32–80）帧，端口每帧翻一次；
(b) 没有 Step3 唤醒、也没有带类型 mask 的 Step4 遭遇分支；(c) `MOVEMENT_TYPE_ROTATE_*`
在解析里掉进 `Fixed`，**从不转身**。

## 2. 改了什么（`game.rs` 单文件，+624/−74）

* `RunFollow`（11 个 mask，`game.rs:2482`）、`FaceSpec { table, mask, short_dock }`（`:2501`）
  与十个 `FACE_*` 常量（`:2518-2580`，**逐字**照抄 ROM 的表）；`DELAYS_MEDIUM`/`DELAYS_SHORT`
  （`:31096`、`:31099`；原来的 `LOOK_AROUND_DELAYS` 就是 Medium，改名为全族共用）。
* `vector_direction`（`:31118`，`GetVectorDirection` `:2801-2822`）加十个 `limited_*`
  （`:31151-31250`，一一对应 `:2839-2991`）；`trainer_encounter_direction`（`:31257`）
  改成按 mask 分派 —— M971 那个助手就地扩展。
* `NpcMovement::FaceCycle(&[Direction])` → `FaceAnd(&FaceSpec)`（`:2594`），
  新增 `Rotate { clockwise }`（`:2603`，轮转走 `NpcMovement::rotated`，`:2738`）；
  `encounter_mask()`（`:2725`）= LookAround/Rotate 用 Any、FaceAnd 用类型自己的 mask、其余 None ——
  于是**整族直接接进 M972 那个 Step3 中断守卫**，一行没改。
* 分支（`:31441`、`:31462`）：先问遭遇方向，否则按表抽 `next(table.len())`（= `Random() & 1|3`）
  或走轮转一步；停靠来自类型自己的表（Medium/Short）或固定 48。
  M820 那条测试的载荷断言跟着更新（table/mask/short_dock 取代旧的轮转列表）。

## 3. 测试（3 条新的，都会咬）

* `face_and_trainers_turn_to_the_runner_through_their_mask`（`:67130`）：11 号道路的 BRAXTON（东西对）
  —— 玩家正北被答成**东**（`WestEast`，`:2852-2863`）；唤醒落在第 1 帧、18 帧停靠全欠着、只抽一次
  （新的 Medium 停靠）；再走三帧又买来三次停靠抽取（原作的"一帧一次转身"节拍）。
  11 号道路的 EDDIE（西南对）—— 正北被答成**南**；五之岛的 MILO（三向 NORTH_EAST_WEST）——
  正南被答成**东**。
* `face_and_trainers_draw_the_facing_and_hold_their_dock`（`:67214`）：11 号道路的 DILLON 走路 ——
  转身等停靠自己到期（第 14 帧），朝向 = `table[Random() & 1]`、停靠 = `DELAYS_SHORT[Random() & 3]`、
  恰好两次抽取；然后朝向**保持 20 帧**（旧端口每帧都翻）。五之岛 MILO 走路 ——
  三向表四项 `[Up, Left, Right, Up]` 配 `& 3`。
* `rotate_trainer_cycles_its_facing_and_draws_nothing`（`:67291`）：七之岛的 MASON，
  跑者（第 1 帧、`RUNFOLLOW_ANY` → 上、停靠 48、**零抽取**）与走路者（第 15 帧、轮转 南→东、停靠 48、零抽取）。
* 三条都验过咬人：把 `encounter_mask()` 对 FaceAnd 返回 `None` → 第一条红在"Step3 应立刻唤醒"；
  换回旧轮转 → 第二条红在抽到的朝向；把 `ROTATE_COUNTERCLOCKWISE` 改回 `Fixed` → 第三条红在"对象从不转身"。

## 4. 验证

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1424 passed / 0 failed / 10 ignored**（1421 + 3 条新测试） |
| 内容回归 | **37/37 pass**，65.1 s，退出码 0（单独跑，未与 playthrough 争抢） |
| playthrough | **pass**，13 个里程碑、**592 战** / 5 白屏、1268.8 s |
| 电池 21 阶段 | **全部 PASS**，43 分 05 秒（证据 `/tmp/m973/battery/`）—— content 37/37、oracle 70/70 严格、playthrough 13/13（1271 s，比往常长约 7 分钟，与战斗数涨到 592 一致） |

**值得单独记一笔**：前两次（M971/M972）的 playthrough 都是 **468 战**，这一次 **592 战**——
说明这处改动在**真实游玩里是活的**（`FACE_*_AND_*` 的视线训练家现在保持抽到的朝向、不再每帧翻，
例如常磐森林的 Anthony），而 13 个里程碑照样全过。

oracle 应当不受影响：把每个场景 warp 进的地图都扫了一遍（PalletTown 1F/2F、PalletTown、Oak 实验室、
常磐宝可梦中心/商店…），里面只有 LOOK_AROUND 对象，而 LOOK_AROUND 本片没动；
没有任何 oracle 场景的地图带 `FACE_*_AND_*` 或 `Rotate*`。

## 5. 还剩下的（既有、已知）

* 端口停靠计数比 ROM 长一帧（`WaitForMovementDelay` 是先减再判，`:9159-9167`）—— M969 起就如此，
  所有测试都是**故意**按这个断言的。
* `Rotate*` 的转身比 ROM 早一帧（它的 Step2 返回 FALSE，ROM 是下一帧才转）；端口全族共用
  "一个 tick 内转身 + 重新停靠"的粒度（M969/M971 起）。
* `player_dashing()` 仍是 M971 记的那个近似。
