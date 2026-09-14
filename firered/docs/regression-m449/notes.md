# M449 — 送出段的球：ROM 的球图 + 对手侧"静止球"路径 + 宝可梦从球里冒出来

M443 留下的两条已知余量（开球帧、球种）在这一轮查清并落了一条：**球本身**。
按 `src/pokeball.c`，双方的球走的是**两条不同的路径**，本轮按 ROM 逐帧表把两条都
做对了：玩家的球是"抛出（弧线 + 加速下落）→ 落地 → 开球"；对手的球**根本不飞**——
`sSpriteCB_OpponentMonSendOut` 把它直接放在宝可梦身上，静止 16 帧后开球。

## ROM 逐帧表（M449 的输入）

`drive.txt` + `probe_rom_frames.py`：从 `battle_oaks_lab_rival.ss1` 走进对手战，第 11、12
次 A 之后**每帧一张**（470 张）拍到整段送出。记 `t = 帧号 - 21568`（21568 是对手训练家
画像开始左滑的那帧 —— `Task_StartSendOutAnim` 在对手侧**没有**玩家侧那 31 帧延迟，
所以它同时是这记送出的 t=0）。

| t | 对手侧（ROM 实测） |
|---|---|
| 2..17 | 球**静止**在宝可梦身上（176, 64）= `BATTLER_COORD_Y + 24`，闭帧 16 帧 |
| 18 | 开球：sheet 第 2 帧（开帧）5 帧，23 起第 3 帧（掀盖壳）5 帧 |
| 18.. | 开球粒子（粉色，16 个精灵向外辐射）；宝可梦同时**从球里冒出来** |
| 29 | 球 sprite 结束（动画播完 → invisible） |
| 33..42 | 白闪 10 帧（`LaunchBallFadeMonTask` 的白档） |
| 43..52 | 配色回来（10 帧从剪影混到本色；剪影色实测 (255,181,247)） |
| 39 | 血条框开始滑入（`Task_HidePartyStatusSummary` 同理：本侧送出时收本侧的球条） |

玩家侧同一份capture 也量到（`probe_rom_frames.py` 的注释）：球 t=32..62 从手 (60,66)
落到 (68,111)（加速），t=67 起剪影 (255,181,247) 变大（= `BATTLER_AFFINE_EMERGE`：
40/256 大小、低 16 px，12 帧长到满、14 帧爬到原位），t=81..90 白闪，t=91 起配色回来。
两者**同一个"开球 → +14 白闪 → +24 配色"节奏**。

## 做了什么

- **抽 ROM 球图**：`extract_battle_balls` → `assets/battle_balls/<kind>.bin`，12 种球各
  三帧 16x16 RGBA（闭帧 / sheet 自带开帧 / `gOpenPokeballGfx` 的掀盖壳，第三帧在
  `graphics/interface/ball_open.png` 里）。调色板按 GBA 的 5 位还原
  `(v5 << 3) | (v5 >> 2)` 重展开（sheet 的 213 → ROM 屏幕上的 214），这样逐像素对得上。
  数据层 `firered-data/src/battle_balls.rs`（`art`/`frame`），渲染层
  `ball_anim::draw_ball_frame`（`draw_ball_sprite` 保留，open = 第 2 帧）。
- **对手侧送出**（单打）：`draw_sendout_balls` 的"镜像抛出"删掉，改成 ROM 的静止球：
  t=2 出现在 `(OPPONENT_LEFT_CENTER.0, .1 + 24)`，闭帧到 17、开帧 18..22、掀盖壳 23..27、
  t=28 起消失（`FOE_BALL_*`）；白闪窗口 `FOE_FLASH=33` 长 10 帧；配色 `FOE_MATERIALIZE=43`；
  框滑入 `FOE_BOX_IN=39`。
- **玩家里抽出场**：`sendout_emergence(t, release)`（ROM 的效仿曲线），玩家侧 t=67 起
  宝可梦以剪影、40/256 大小、低 16 px 从球里长出来，t=91 起才配色；剪影色改为实测的
  (255,181,247)（原来 (255,173,206) 是混色中段的值）。
- **白闪 10 帧**（原来 6）：玩家侧 t=81..90。
- **球条分侧收**：`PartyTray::hide_at` 从单个改成 `[Option<u32>; 2]`——ROM 里
  `OpponentHandleIntroTrainerBallThrow` 在对手抛出时就收**对手侧**的球条（玩家侧留到
  自己那记送出），本轮按帧表核对后照做（t=34 对手球条已空、玩家侧仍在）。
- 双打两支队伍共用同一套球图（`draw_ball_frame`）。

## 验证

- **逐像素**：`probe_rust_frames.py` 用调试驱动重放同一起点，把引擎自己的对手侧送出帧
  与 ROM 的 1 帧抓拍对齐后对位：球的 16x16 画布在 **t=6..15 全 0 差异**（位置、形状、
  颜色全对），球的"在场上帧数"两图一致（闭帧 37 红像素 × 16 帧、t=18 换开帧、t=28/29
  消失），白闪同一帧起、同一帧落（±1 帧）；整帧差 3.6~5% 集中在画像/球条的**相位**与
  文本打印相位，竞技场背景 0 差异。
- **单元测试**：`emergence_grows_and_climbs_like_the_rom`（曲线）、
  `foe_send_out_is_a_static_ball_that_pops_open`（静止 16 帧 → 开帧 26 红 → 壳 62 红 →
  消失、白闪、框滑入、球条分侧）、`player_throw_emerges_then_materialises`（剪影从
  t=67 长大、白闪、t=101 本色）；`battle_balls` 两个数据测试（Poke 闭帧的红/白/透明、
  12 种共壳帧、未知名字回落 Poke）。

| 电池 | 结果 |
|---|---|
| `cargo test` | 718 全绿（app 557 + data 161，另 4 ignored） |
| visual oracle 十场景 | 0/0/0/0/0/4/0/0/0/114px 全部 pass；校准 3/3 |
| 内容回归 / playthrough | 11/11 / m01–m05 |

证据 `docs/regression-m449/`：`drive.txt`（ROM 驱动）、`probe_rom_frames.py`（帧表）、
`probe_rust_frames.py`（引擎侧重放 + 对位）、`screens/`（7 张 ROM 关键帧）、三份 report。

## 已知余量

- **开球粒子**（`AnimateBallOpenParticles`：16 个精灵、2 px/帧向外辐射到 50 px、8 个角度）
  未做——ROM 帧里它正好压在球上（t=19..28 球的红像素被它遮掉一部分：26→17 / 62→38），
  我们这边的计数是"无遮挡"的 26/62；这是本轮对位里唯一成规模的渲染差。
- 球种仍恒普通球：引擎的 `Mon` 没有 `MON_DATA_POKEBALL` 对应字段，无从取用；
  ROM 侧在 `Task_DoPokeballSendOutAnim` 里读 `GetMonData(..., MON_DATA_POKEBALL)`。
- 双打的**分侧释放**（对手侧静止球、右侧那只晚 25 帧 `SpriteCB_ReleaseMon2FromBall`）
  与双打的冒泡曲线还没接（双打本轮只换了球图）；双打仍无 savestate 可核对。
- 玩家侧球落点区被消息框盖住（ROM 和我们都是），落点后的开帧在屏上不可见；
  t=63..66 的"静置闭球"是按 ROM 路径补的，逐像素上无从验证。

## 下一刀

双打的送出收尾（分侧释放 + 右侧 25 帧 + 冒泡曲线），或选中槽的调色板动画。
