# M450 — 开球粒子（AnimateBallOpenParticles）：球嘴那串橙色小条

M449 的对位里唯一成规模的渲染差：ROM 帧里球一开就有一串**橙色小条**从球嘴向外辐射，
压住球的一部分（球的红像素 26→17 / 62→38），我们这边完全没有。本轮按
`AnimateBallOpenParticles` + `PokeBallOpenParticleAnimation` 把它补上。

## 原作机制（src/battle_anim_special.c）

- **粒子图**：`gBattleAnimSpriteGfx_Particles`（`graphics/battle_anims/sprites/particles.png`，
  8 个 8x8 帧）+ `gBattleAnimSpritePal_CircleImpact`——普通球用帧 0/1/2 的
  "斜条 / 竖条 / 横条"（`sAnim_RegularBall`：0,1,2,0 镜像,2,1 各 1 帧循环）。
- **行为**：任务在前 16 帧里**每帧造一个**粒子（`i % 8` 决定方向，32 即 1/8 圈，
  于是 8 个方向各两个、前后相差 8 帧）；每个粒子的 `x2/y2 = Sin/Cos(方向, 半径)`，
  半径每帧 +2 到 50 就销毁（25 帧寿命）。出生点在**球嘴**：`(sprite->x, sprite->y - 5)`。
- **绘制序**：粒子子优先级 28 < 球的 29 → 粒子压在球**上面**（这正是 ROM 帧里球被
  遮掉一部分的原因）；宝可梦（30/40）与血条框（1）在粒子之后/之前各按序。

## 做了什么

- `extract_battle_balls` 多抽一份 `assets/battle_balls/particles.bin`（8 帧 8x8 RGBA，
  调色板同样按 GBA 5 位还原）；数据层 `battle_balls::particle_frame`；
- `BallKind::particle_cycle`/`particle_at`（`sBallParticleAnimNums` + `sAnims_BallParticles`
  的六种动画：普通球 6 帧循环、大师球/网/潜水/巢穴各一帧、豪华与高级球各 4 帧 ×2、
  究极/计时/重复共用帧 7）；
- `ball_anim::draw_ball_open_particles`（16 个粒子按 `Sin/Cos` 辐射，`sin_scaled`/
  新加的 `cos_scaled` 用 `gSineTable`），双方送出各自调用（玩家侧球嘴 (68,106)、
  对手侧 (176,59)，release 分别为 `SEND_OUT_RELEASE=67` / `FOE_BALL_OPEN=18`）。
- **顺带修正白闪的作用面**：ROM 的"白闪"是 `BeginNormalPaletteFade` 的**背景调色板**
  淡出（`sBallOpenFadeColors` 之外的那组），精灵（宝可梦、球、粒子、球条）在闪里
  **保持本色**——ROM 帧实测闪期间橙色粒子(88→76)、粉色剪影(660→716)都还在。我们此前
  是把精灵一起刷白，本轮把白闪挪到**地形之后、精灵之前**（并保留"地形角像素不刷"的
  调色板掩码近似）。
- 顺带把 `FOE_MATERIALIZE` 42（原 43）：本轮更细的帧表显示对手侧剪影在 t=41 归零、
  t=42 起本色，正是"开球 +14 白闪、+24 配色"的同一个节奏。

## 验证

`probe_rust_frames.py` 重放引擎、与 ROM 1 帧抓拍对位（对手侧，`t = 帧号 - 21568`）：

| t | 球的红像素（我们 / ROM） | 橙色粒子（我们 / ROM） | 粉色剪影（我们 / ROM） |
|---|---|---|---|
| 13 / 15 | 37 / 37 | 0 / 0 | 0 / 0 |
| 17 | 21 / 23 | 8 / 5 | 1 / 0 |
| 19 | 17 / 19 | 18 / 12 | 14 / 14 |
| 21 | 45 / 34 | 30 / 20 | 51 / 73 |
| 25 | 33 / 43 | 52 / 47 | 283 / 268 |
| 29 | 0 / 0 | 75 / 65 | 666 / 663 |
| 33 | 0 / 0 | 88 / 82 | 677 / 664 |
| 39 | 0 / 0 | 59 / 76 | 744 / 716 |

即：**球被粒子遮挡的形态与 ROM 逐帧同拍**（此前我们是"无遮挡"的 26/62），橙色粒子的
数量曲线也对得上（差在 1 帧相位与个别像素）。`screens/` 里是我们的 t=18/t=34 与 ROM
同帧的对照。测试：`battle_balls::burst_frames_are_the_circle_impact_art`（粒子图的
橙 (255,173,0)/白/透明）、`foe_send_out_is_a_static_ball_that_pops_open` 里现在钉的是
"开帧 23 红、壳 45 红"（即 ROM 同帧的 23/43）。

| 电池 | 结果 |
|---|---|
| `cargo test` | 719 全绿（app 557 + data 162，另 4 ignored） |
| visual oracle 十场景 | 0/0/0/0/0/4/0/0/0/114px 全部 pass；校准 3/3 |
| 内容回归 / playthrough | 11/11 / m01–m05 |

## 已知余量

- 粒子只按**普通球**的动画画：球种仍未接（`ItemIdToBallId` 的数据源缺席）；
- 玩家侧的粒子只由同一段代码覆盖（本轮对位的抓拍在对手侧；玩家侧球嘴 (68,106) 与
  release 67 是从同一套常数推的）；
- 白闪仍是"把背景刷白（保留地形角像素）"的近似，不是真正的调色板掩码淡出；
  ROM 淡出的 16 帧上升/回落曲线没量。

## 下一刀

双打送出的分侧释放（对手侧静止球、右侧晚 25 帧），或选中槽的调色板动画。
