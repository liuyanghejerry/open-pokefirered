# M440 — 换人屏（三）：接进单打 SwitchMenu

双打已经在 M439 接上宝可梦列表屏；本轮把**单打战斗的 `SwitchMenu`** 也换成同一块屏。

## 做了什么

- **布局**：单打用 `PARTY_LAYOUT_SINGLE`（当前宝可梦的 10x7 大框在左上、五行 18x3 在右）
  ——渲染器早在 M438 就支持，本轮只是接线；
- **屏幕序**：单打 `party[0]` 恒为出战者（引擎在换人时 `party.swap(0, i)`，与原作
  `SwitchPartyMonSlots` 一致），所以屏幕序就是队伍序，出战槽 = 0；
- **光标**照 `UpdatePartySelectionSingleLayout`：上下沿 0..len-1 走、末端到 CANCEL、
  CANCEL 上下回到首/末槽；左右在"当前宝可梦的大框（槽 0）"与**上次停留的行**
  （`lastSelectedSlot`，新字段 `switch_last_slot`）之间跳；
- **确认**照 `TrySwitchInPokemon`：倒下 → "{名} has no energy\nleft to battle!"；
  槽 0（出战者）→ "{名} is already\nin battle!"；可用 → 照旧把换人**延后进 plan_turn**
  （对手的 PURSUIT 要先打退场者）；B 或 CANCEL 退回行动菜单。
  旧行为是"只列出 1.. 的替补、按 `Can't switch out!` 拒绝"，被原作的规则取代。
- 单打的 `SwitchMenu` 相位现在整屏画列表屏（`draw` 顶部提前返回），消息窗显示
  `Choose a POKéMON.` 或拒绝话术。

## 验证

- 更新 `menu_switch_replaces_active`：光标开局在出战槽、A 被拒（"is already"），
  下移一槽再 A 才换上替补；
- 新增 `switch_menu_cursor_walks_the_single_layout`（下/上/左右的光标规则，含 CANCEL
  两端）与 `switch_menu_draws_the_party_screen`（整屏替换 + 光标槽 bank 7 / 替补行
  bank 3 的像素计数）；
- `capture_party_screen` 现在出三张：单列布局、双列布局、双列 + 拒绝话术（本目录
  `screens/`，已肉眼核对）。

| 电池 | 结果 |
|---|---|
| `cargo test` | 708 全绿（app 550 + data 158，另 4 ignored） |
| visual oracle 九场景 | 0/0/0/0/0/4/0/0/0（校准 3/3） |
| 内容回归 / playthrough | 11/11（含 twins）/ m01–m05 |

## 已知余量

- 性别符号 / 状态徽章 / 持有物图标 / 球标记 未画（资产未抽）、选中槽是静态换 bank
  而非原作调色板动画、CANCEL 的"光标其上"高亮未做；
- 单打换人屏同样没有 ROM savestate 可对帧（同双打）。

## 下一刀

补性别/状态/持有物/球标记（抽 `pokeball.png`/`hold_icons.png` + 状态徽章），以及
选中槽的调色板动画与 CANCEL 高亮；之后回到双打的分页开场（Intro 相位）或给双打补
oracle 场景。
