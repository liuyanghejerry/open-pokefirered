# M916 — 送出时钟的 **6 帧压缩**：证据齐了，但整片回退（牵动双打状态机，未查清）

日期：2026-09-24。M915 量出「真机：立绘走位起点 → 球的第一帧 = **27 帧**；端口是 21」，
本片就去做这条压缩。改动做完、单测立刻红了两条双打测试，**按纪律整片回退**，
把证据与踩到的坑留在这里。

## 1. 这条压缩的来源与证据

同一个 `sendout_t` 时钟上：

| | 立绘走位起点 | 球的第一帧 | 间距 |
|---|---|---|---|
| 真机（`/tmp/m912` 逐帧） | t=0（`PlayerHandleIntroTrainerBallThrow`） | **27** | 27 |
| 端口 | t=0 | 21（旧 `SEND_OUT_BALL_START`） | 21 |

真机这 27 帧是两个机制叠出来的：`PlayerHandleIntroTrainerBallThrow` 起立绘的走位与
抛球姿势、`CreateTask(Task_StartSendOutAnim, 5)` 再到球出现在手上。

## 2. 改了什么（这版被回退）

`battle.rs` 的玩家侧整条 +6：

```
SEND_OUT_BALL_START 21→27   SEND_OUT_BALL_END 64→70
SEND_OUT_RELEASE    67→73   SEND_OUT_FLASH    81→87
SEND_OUT_BOX_IN     84→90   SEND_OUT_MATERIALIZE 91→97
SEND_OUT_DARK_START 117→123 SEND_OUT_LEN      147→153
```

（相对间距全不变：43 帧飞行、落点后 3 帧释放、释放后 14 帧白闪、24 帧配色 ✓）

`visual_oracle.py` 的驱动数字同步：`g.step(147)` → 153、`66 + 110` → `66 + 116`、
`147 - 110` → `153 - 116`、`66 + 147` → `66 + 153`。

## 3. 为什么回退：两条双打单测红了

```
double_battle::tests325::target_picking_blinks_the_chosen_foe
    → the chosen foe's sprite blinks off (0 px)
double_battle::tests535::the_four_battlers_stand_on_the_doubles_anchors
    → SQUIRTLE's picture is at its doubles anchor (0 px)
```

两处都在**对手侧（`SendOutPath::Static`）**，而那条路用的是 `FOE_*` 常量（2/18/33/42），
本片没动。已核对/试过：

* `path.materialize()` / `path.flash()` 分派是对的（7598-7606：Static → `FOE_*`）；
* 把双打里 8 处 `for _ in 0..45` 的沉降循环一起 +6（→51）没用，仍红；
* **在未改动的树上这两组测试是绿的**（`git stash` 后 `tests325` 17 passed、
  `tests535` 6 passed）——所以确实是本片引起的，只是链条还没查清。

下一步的怀疑点（没有验证，留给下一片）：

1. `SEND_OUT_MATERIALIZE` 在**两条路**上都被用到了（`materialize()` 之外还有渲染里的
   `SEND_OUT_MATERIALIZE_LEN` 与测试里 `SEND_OUT_MATERIALIZE + …` 的算式）——
   `tests325` 里那条 `for _ in 0..SEND_OUT_MATERIALIZE + SEND_OUT_MATERIALIZE_LEN`
   的驱动循环会跟着移 6 帧，正好把断言落在"染色中"的那几帧上（`sprite_diff` 只数
   原画颜色，染色中 → 0 px 就是它报的 0）。
2. 双打的 `sendout[side]` 时钟是**两侧各自**从各自那台起算的；玩家侧整体 +6 之后，
   "两侧都 ≥ N" 这类等待条件与对手侧的相对相位也变了。

## 4. 下次重做的建议顺序

1. 先把 `tests325`/`tests535` 的断言从"数帧"改成**等状态**（例如等两侧的
   `materialize` 都过完再断言），这样这类时钟平移不会再误伤它们 —— 这一步单独提交、
   单独跑电池。
2. 再做上面的 +6（常量 + 驱动数字），用 `docs/regression-m914` §1 的配方把
   `battle_throw` 场景接回来量：它那时应当从"早期帧差一条血条带 + 球 ±2–4 px"
   收敛到只剩球那点。
3. 立绘的抛球姿势帧（`StartSpriteAnim(sprite, 1)`；端口的
   `assets/trainer_back_pics/red_back_pic.bin` 只有 1 帧，原作应是 64x128）与
   血条带一起收，场景才可能真绿。

## 5. 状态

* 代码**整片回退**（`git checkout --`：`battle.rs` / `double_battle.rs` /
  `visual_oracle.py`）：树保持全绿，`cargo test -p firered-app --lib`
  **1389 passed / 0 failed / 10 ignored**。
* 本片没有落地任何行为改动；证据与配方在上文，`/tmp/m915` 留着上一片的场景输出。
