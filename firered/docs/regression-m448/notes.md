# M448 — field_party 进门槛：图标第二帧 + 12 帧弹跳

M447 之后 `field_party` 还剩 352px，其中约 270px 是**光标槽的图标弹跳**。本轮把图标
素材的第二帧抽出来并接上弹跳，场景首次压进 0.5% 门槛。

## 做了什么

- **抽第二帧**：`extract_icons` 此前只裁每只 `icon.png`（32x64）的上半 32x32；现在按
  **两帧**写 `pokemon_icons.bin`（帧 0 菜单姿势、帧 1 弹跳姿势，背靠背；没有第二帧的
  旧素材重复帧 0）。数据层加 `ICON_STRIDE`/`icon_frame(species, frame)`，`icon()` 仍是
  帧 0，所有既有调用点不变（Unown 那些单帧素材照旧）。
- **弹跳**（`SpriteCB_BouncePartyMonIcon` + `sMonIconAnim_Fast`）：光标所在槽的图标在
  **12 帧周期**里 6 帧一个姿势，并随姿势 `y2 = -3 / +1`；未选中槽仍是固定的
  `y2 = -4`（左列）/ `x2 = -4`（行）。渲染器给 `PartyScreen` 加 `age`（屏幕已开的帧数），
  三处调用方各自计时：野外页用菜单自己的 `age`，单打换人加 `switch_t`、双打换人加
  `bench_t`（都在进入选择器时归零、每帧 +1）。

## 验证

- 新增 `the_selected_icon_bounces`：age 0 与 6 的两帧差 >100px（姿势 + 4px 位移），
  age 12 与 age 0 逐字节相同（周期 12 帧）；
- 十场景**全部 pass**：`field_party` 352px → **114px（0.30%）**，
  其余 0/0/0/0/0/4/0/0/0 ✔。

| 电池 | 结果 |
|---|---|
| `cargo test` | 713 全绿（app 554 + data 159，另 4 ignored） |
| visual oracle 十场景 | **0/0/0/0/0/4/0/0/0/114px 全部 pass**；校准 3/3 |
| 内容回归 / playthrough | 11/11（含 twins）/ m01–m05 |

证据 `docs/regression-m448/`（三联对照 + 三份 report）。

## 已知余量

- `field_party` 还剩 114px：按钮圆角/边框的几列与消息窗边缘的抗锯齿列，未再逐列追；
- 选中槽的**调色板动画**（`LoadPartyBoxPalette` 的逐帧切换）仍未做——我们现在是静态
  取"当前选择"那档；SWITCH/ITEM/CANCEL 子菜单窗口也未做。

## 下一刀

回到双打收尾（开球粒子/球种、双打 oracle 场景），或补选中槽的调色板动画。
