# M444 — 开始菜单的 POKéMON 页也换成原作列表屏

换人屏（M438–M441）此前只服务战斗；**开始菜单的 POKéMON 页**仍是引擎自制的面板
（左侧大字 + 属性 + 列表）。本轮把它也换成同一块原作屏（`PARTY_LAYOUT_SINGLE`）。

## 做了什么

- `battle.rs` 的 `MenuState::Party` 绘制改成 `crate::party_menu::draw(.., Layout::Single, ..)`：
  背景 + 六格（光标槽走"当前选择"bank）+ 图标/名字/Lv/性别/血条/状态/球标记/CANCEL，
  与战斗里的换人屏**完全同源**；
- 消息窗那一行按状态给：带道具使用时是 "Use on which POKéMON?"，页面自己有话说时用
  `self.message`，否则原作的 "Choose a POKéMON."；
- 引擎自制的调试提示（"A:menu" 等）去掉，抓取/移动的提示只留 "A:place B:drop" 并挪到
  消息窗的第二行（原作的窗口本来就是两行）；
- 交互完全不动：光标、抓取/移动、A 打开 SWITCH/ITEM/CANCEL 子菜单、道具选择页都照旧
  （原作的选中槽动画与子菜单窗口仍未做，见余量）。

## 验证

- `start_menu_opens_and_shows_party` 补一条像素断言：进入 POKéMON 页后抓一帧，
  光标槽（左列大框 8..88 × 24..80）里 "当前选择" bank 的颜色像素 > 500——即页面确实是
  原作列表屏；
- 截图沿用 `capture_party_screen` 的单列布局那张（同一渲染器），归档为
  `screens/field_party_page.png`。

| 电池 | 结果 |
|---|---|
| `cargo test` | 711 全绿（app 553 + data 158，另 4 ignored） |
| visual oracle 九场景 | 0/0/0/0/0/4/0/0/0（校准 3/3） |
| 内容回归 / playthrough | 11/11（含 twins）/ m01–m05 |

## 已知余量

- 子菜单（SWITCH/ITEM/CANCEL）还是引擎自己的面板，原作的 selection window 未做；
- 原作的选中槽图标弹跳/调色板动画仍未做（同 M441 记的）；
- 还没有把这块屏做成正式 oracle 场景：ROM 侧的**野外**列表屏可以从教程战之后的
  savestate 上取（START → POKéMON），但要让两边队伍一致还得对齐存档状态——下一刀。

## 下一刀

列表屏的正式 oracle 场景（ROM 侧先在教程战后取到野外列表屏帧），或换人屏的选中槽动画。
