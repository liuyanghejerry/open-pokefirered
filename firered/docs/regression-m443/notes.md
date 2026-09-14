# M443 — 双打：送出动画（球抛出 + 宝可梦入场）

M442 之后，双打的开场还是"分页文书 + 四只直接在场"；本轮把**送出**本身做出来：
每侧两只的球一起飞出、宝可梦藏在球里直到爆闪、再从粉色剪影 materialise 出来。

## 做了什么

- **两侧各自的送出时钟**：`sendout: [Option<u32>; 2]`（0 = 玩家侧、1 = 对手侧）。
  玩家侧在 "Go! <两只>!" 那一页起步、对手侧在它们的第一句 "…, come on!" 起步——
  与原作 `PlayerHandleIntroTrainerBallThrow` 的双打分支一致（**同侧两只的球一起扔**）；
- **球**：从手上（宝可梦中心上方 51px、玩家侧再偏 −8px）沿着单打从 ROM 帧标定出来的
  加速下落（`p²`）飞到宝可梦的中心，飞行窗口沿用单打的
  `SEND_OUT_BALL_START..=SEND_OUT_BALL_END`；球用 `ball_anim::draw_ball_sprite` 画；
- **宝可梦**：`sendout_blend(side)` —— 球飞行期间与爆闪前**不画**（还在球里），
  过了 `SEND_OUT_MATERIALIZE` 按单打同一条 10 帧曲线从粉色剪影混回本色
  （复用 `mix_silhouette` 与 `SEND_OUT_PINK`，均已提为 `pub(crate)`）；
- **爆闪**：任一侧处在 `SEND_OUT_FLASH..+6` 时，整片场地上白，保留地形自己的角像素色
  （与单打同一条判据）。

## 验证

- 新增 `the_send_out_throws_and_materialises`：开场一句时无人出球（两处宝可梦区域都
  接近地形）、按 A 到 "Go!" 后只有玩家侧时钟起步、球在弧线位置上画出来（>20px 非地形）、
  此时玩家宝可梦仍未出球、过了 materialise 后玩家两只出现而**对手侧仍等自己那句**；
- `capture_doubles_screens` 增加 `sendout_ball.png`（两球在空中、框里 "Go! CHARMANDER
  SQUIRTLE!"、四只都没出）与 `sendout_materialise.png`（玩家两只粉色剪影、对手未出），
  都已肉眼核对并归档。

| 电池 | 结果 |
|---|---|
| `cargo test` | 711 全绿（app 553 + data 158，另 4 ignored） |
| visual oracle 九场景 | 0/0/0/0/0/4/0/0/0（校准 3/3） |
| 内容回归 / playthrough | 11/11（含 twins）/ m01–m05 |

## 已知余量

- 球的手部起点沿用单打标定的相对量（宝可梦中心上方 51px、偏 8px）：原作玩家侧是**固定
  手点 (48,70)**、对手侧是"宝可梦坐标 + 24"，双打没有 savestate 可逐帧核对这两点，
  记档待核；
- 未做：球的开启帧（开球粒子）、宝可梦落地/入场的小跳、球的种类（现在恒用普通球）。

## 下一刀

列表屏的正式 oracle 场景（需要对齐队伍的 savestate），或双打换人屏的选中槽动画。
