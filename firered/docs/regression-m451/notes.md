# M451 — 双打送出的分侧释放：对手侧静止球 + 右侧晚 25 帧

M449/M450 把单打的送出段按 ROM 重做完，双打那边还留着一个结构差：**对手侧的球也在飞**
（M443 当时按玩家侧的路径"镜像"过来），而且两侧的四只宝可梦共用一条时间线
（`sendout: [Option<u32>; 2]` 一侧一个时钟，四只同时在 `SEND_OUT_MATERIALIZE` 出场）。

本轮按 `src/pokeball.c` 把双打拆回**两条路径 + 逐只释放**：

## 原作依据

- `Task_StartSendOutAnim`：一侧的两只**同时**开始（玩家侧晚 31 帧的延迟照旧），球的
  路径由 controller 决定——玩家 `SpriteCB_PlayerMonSendOut_*`（抛出），对手
  `SpriteCB_OpponentMonSendOut`（**静止在 `BATTLER_COORD_Y + 24`，闭帧 16 帧后开球**）；
- `SpriteCB_ReleaseMon2FromBall`：**右侧那只**多等 **25 帧**再交给
  `SpriteCB_ReleaseMonFromBall`（双打且 introAnimActive 时才走这条）；
- 单打已量过的两套相位照用：玩家侧 开球 67 / 白闪 81..90 / 本色 91，对手侧
  开球 18 / 白闪 33..42 / 本色 42。

## 做了什么

- `double_battle.rs` 新增 `SendOutPath { Throw, Static }`（按侧选路）与 `mon_shift(right)`
  = 25：`release()/flash()/materialize()` 三者按路径取值，右侧再加 25；
- `sendout_blend(side, right)`：逐只出场（原来的单一时钟只分侧）；
- `draw_sendout_balls`：对手侧改成**静止球**（t=2 出现、闭帧到 17、开帧 5 帧、掀盖壳 5 帧、
  t=release+10 消失），玩家侧保留抛出并在落点补上开球帧；两侧都在球嘴调用
  `draw_ball_open_particles`；
- **白闪挪到地形之后、精灵之前**（与单打 M450 的修正一致）：双打的白闪此前会把宝可梦
  一起刷白，现在按 ROM 只刷背景；
- 白闪按**逐只**判定（左侧 81..90，右侧 106..115；对手侧 33..42 / 58..67）。

## 验证

- 新增 `the_foes_double_send_out_is_a_static_ball`：t=1 两个球位都没有红像素；t=2 两只
  球各自出现在**自己**的落点（不是"从手上飞来"）；t=17 仍闭；t=18 换成开帧且橙色粒子
  出现；t=41 未出场、t=42 左侧出场、t=42 右侧仍未；t=67 右侧出场、且它的球已经播完；
- `the_send_out_throws_and_materialises` 改成逐只断言：玩家左侧出场时右侧仍 `None`，
  再过 25 帧才 Some（含混色值 ≥16）；
- 719 → **720 测试全绿**；十场景全部 pass（双打不在十场景内，本轮没有 ROM 帧可对位——
  对手侧静止球与单打**同一个函数**、已在 M449 逐像素核过，25 帧延迟是 decomp 独有的
  双打分支，记档待有双打 savestate 时再核）。

| 电池 | 结果 |
|---|---|
| `cargo test` | 720 全绿（app 558 + data 162，另 4 ignored） |
| visual oracle 十场景 | 0/0/0/0/0/4/0/0/0/114px 全部 pass；校准 3/3 |
| 内容回归 / playthrough | 11/11 / m01–m05 |

## 已知余量

- 双打没有 savestate 可对位：对手侧静止球的**落点**（`BATTLER_COORD_Y + 24` 在我们的
  坐标里取"画布中心 + 24"）与 25 帧延迟都只有 decomp 依据；
- 玩家侧双打的球起点/落点仍是 M443 的相对量（起点 = 画布中心上方 51 px、侧偏 8 px，
  落点 = 画布中心），未按单打标定的 (60,60) → 落点重推；
- 双打的"从球里冒出来"（`BATTLER_AFFINE_EMERGE` 的缩放曲线）没做——双打的 blit 不带
  缩放，宝可梦仍是在自己的 materialize 帧直接出现（单打已做）。

## 下一刀

给双打补一个 oracle 场景（需要能走到双打的 savestate），或补选中槽的调色板动画。
