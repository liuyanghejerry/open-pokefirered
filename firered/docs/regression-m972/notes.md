# M972 — 冲刺中的玩家可以把 LOOK_AROUND 的停靠**截短**（Step3 的那个同框判定）

日期：2026-09-26。M971 笔记 §5.1 留的那条：`MovementType_LookAround_Step3`
（`src/event_object_movement.c:3044-3052`）用**同一个**方框判定允许冲刺玩家把停靠截短，
所以 ROM 在玩家进框后约 1 帧内就转身，而端口只在停靠到期时转。本片补上。

## 1. 原作在那一步做什么（读清楚再动手）

```c
// MovementType_LookAround_Step3
if (WaitForMovementDelay(sprite) || ObjectEventIsTrainerAndCloseToPlayer(objectEvent))
    { sprite->data[1] = 4; return TRUE; }
```

* **判定**：与 Step4 完全同一个 `ObjectEventIsTrainerAndCloseToPlayer`（`:2772-2799`）——
  `PLAYER_AVATAR_FLAG_DASH`（`:2783`）、`TRAINER_TYPE_NORMAL`/`BURIED`（`:2785`）、
  `trainerRange_berryTreeId` 方框（`:2786-2795`）。**没有新谓词要建模。**
* **对延迟做什么**：`WaitForMovementDelay` 是 `sprite->tDelay--; return sprite->tDelay == 0;`
  （`:9159-9167`）—— **先减再判**；`||` 是短路，所以只要延迟还在跑，就会去问方框判定。
  它触发时**并不清 `tDelay`**：中断只是推进到 Step4，而下一个 Step2 会用新抽的值覆盖 `tDelay`
  （`:9154-9157`，用在 `:3036`）。所以"截短停靠"⇔**放弃还欠的那些帧、重新抽一次停靠** ——
  端口 `cooldown` 正是该改的地方，不需要额外的 `tDelay` 状态。
* **节拍**：`UpdateObjectEventCurrentMovement`（`:5110-5125`）用 `while (callback(...))` 循环跑，
  而 FACE_* 动作是瞬时的，所以 Step3→Step4→Step1→Step2 **一帧内走完**：跑者停在框里时，
  每帧都会转一次身（并重抽一次停靠）。这就是实现的节拍。
* 同一个中断也在每个 `FACE_*_AND_*` 与 `Rotate*` 的 Step3 里（`:3261, :3313, …`）。

## 2. 改了什么（`game.rs` 单文件，+135/−40）

* `tick_npcs` 对每个静止的 LookAround 对象**只问一次** Step4 那个视线问题
  （`encounter`，`game.rs:31082-31089`），共享的停靠倒计时变成
  （`game.rs:31090-31106`）：`if npc.cooldown > 0 { if encounter.is_none() { npc.cooldown -= 1; continue; } }` ——
  框里站着冲刺玩家的对象**跳过剩余停靠**直接落进转身那一支，用同一个 `encounter` 设朝向、
  并重抽一次 `LOOK_AROUND_DELAYS` 重新停靠。
* 锁住的对象仍然先 `continue`（原作的 `objectEvent->frozen` 压掉整个回调）；
  非 LookAround 的类型照旧只减计数（它们的 `encounter` 是 `None` —— `MovementType_WanderAround_Step3`，`:2721-2729`，没有这个框判定）。
* 后果：跑者停在框里的期间，对象**每帧**重新朝向 + 重抽一次停靠（原作的节拍）；
  这每帧花一次 `npc_rng` 抽取，走的是端口自己的流（共享 `rng` 不动，兄弟测试断言了这点）。

## 3. 测试（两条都会咬）

* **改**了 `look_around_dock_is_cut_short_by_the_running_player`：Carol（7,60）框 x5-9/y58-62、
  停靠 17。跑者从框**内** (5,59) 起、按 B+右 → **第 1 帧**就转身，**17/17 帧都还欠着**
  （停靠自己到期会是在第 18 帧），朝向 `Left`（几何答案），对象流只抽一次（Step2 的新停靠）。
  同场景不按 B → 走路者（第 2 帧进框）在**第 18 帧**才转，`owed == 0`（是延迟走完、不是框判定），
  两次抽取都有。
* **新**增 `look_around_dock_ends_as_the_runner_enters_the_box`：跑者从框**外** (3,59) 向东冲，
  框第一次框住他是**第 10 帧**（瓦片 (5,59)），转身**正好落在那一帧**、还欠 8/17，朝向 `Left`，一次抽取。
* 两条都咬人：把中断关掉，它们分别红在"第 18 帧 / (18,(6,59))"而不是"第 1 帧 / (10,(5,59))"；
  之后已恢复。共用助手 `route10_carol` 记录了场景。

## 4. 验证

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1421 passed / 0 failed / 10 ignored**（1420 + 新测试） |
| 内容回归 | **37/37 pass**，48.8 s，退出码 0（第一次跑与 playthrough 争抢时撞了一次**传输**失败：
  `route2-itemball-ether-stack-merge-reload` 的 `ConnectionRefusedError`、案例目录是空的 ——
  游戏根本没起来、没有断言参与；单独跑 1.35 s 过，清静的整轮 37/37） |
| playthrough | **pass**，13 个里程碑、468 战、6 白屏、863.6 s |
| 电池 21 阶段 | **全部 PASS**，36 分 16 秒（证据 `/tmp/m972/battery/`）—— content 37/37、oracle 70/70 严格、playthrough 13/13 |

## 5. 还剩下的

* `FACE_*_AND_*`（端口的 `FaceCycle`）与 `Rotate*` 的 Step3 在 ROM 里**共享**这个中断，
  本片与 M971 同范围：只做 LOOK_AROUND（那些还需要 `RUNFOLLOW_*` 的有限方向 mask，
  而 FaceCycle 本身已经因为"确定性轮转"而与 ROM 有偏差）。
* 端口的停靠计数比 ROM 长一帧：`WaitForMovementDelay` 在**减到 0 的那一帧**动，端口在**最后一次减法的下一帧**动。
  这是 M969 的既有行为、被既有测试钉住，本片没动 —— 改它会重新给每次 LOOK_AROUND 转身定时（含 oracle）。
* M971 的 `player_dashing()` 近似仍在（按着 B 站着/被挡也算冲刺；ROM 在没跑起来的一步里会清 DASH）。
