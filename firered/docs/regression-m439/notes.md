# M439 — 换人屏（二）：接进双打换人

M438 做好了宝可梦列表屏的资产/布局/渲染；本轮把它接进**双打战斗的换人选择**——
按 SWITCH 打开的整屏就是这块屏（原作 `CB2_ShowPartyMenuForItemUse` 的整屏切换）。

## 做了什么

- **布局**：`GetPartyLayoutFromBattleType`（party_menu.c:5823）——双打用
  **PARTY_LAYOUT_DOUBLE**（两个出战槽的 10x7 大框在左上下堆叠、四个 18x3 行在右），
  单打才用 SINGLE。数据层新增 `WINDOWS_DOUBLE`/`SPRITE_COORDS_DOUBLE`/`Layout`
  枚举（窗口原点、信息矩形、精灵坐标、槽位 tilemap 都按布局取）。
- **盒状态调色板**（`LoadPartyBoxPalette`）：默认/空槽 = bank 3；倒下 = bank 5；
  "为它选行动" = bank 6；**光标所在槽 = bank 7**（槽 4/5/6 取 bank 7、槽 1/7/8 取
  bank 6——`sPartyBoxCurrSelectionPalIds1/2`）。渲染器按 nibble 查 bank，因此选中槽
  一眼可辨（原作是同一套调色板的动画）。
- **CANCEL 按钮**（`DrawCancelConfirmButtons`）：7x2 的 `cancel_button.bin` 贴到
  (184,144)（条目自带的 bank），"CANCEL" 字样居中在 (192,136) 的 6x2 窗里。
- **双打流程**：
  - 屏幕顺序 = **两个出战在前、其余按队伍顺序**（`bench_order()`；原作开菜单时也是
    这么重排队伍的——`SwitchPartyMonSlots`）；
  - 光标规则照 `UpdatePartySelectionDoubleLayout`：上下沿屏幕序走、两端到 CANCEL，
    左右在"左列两框 ↔ 右侧各行"之间跳；
  - 确认：出战中的 → "{名} is already\nin battle!"；倒下 → "{名} has no energy\n
    left to battle!"；本回合另一个槽已经选了它 → "{名} has already been\nselected."
    （`TrySwitchInPokemon` 的三条原文）；可用 → 排入换人（仍按该槽的出手顺序生效）。
  - B 或 CANCEL 退出回行动菜单。
- 退掉最后一块双打黑底文字（`bench_picking` 分支的文字列表面板）。

## 验证

- 新增 `bench_picking_opens_the_party_screen`（SWITCH 开屏、屏幕序、光标槽用 bank 7
  的像素计数、出战/倒下的两条拒绝话术、CANCEL 收尾）与 `bench_picking_queues_the_switch`
  （走到替补槽确认后排入 `pending`）；
- `capture_doubles_screens` 增加 `party_screen.png`（本目录 `screens/`，已肉眼核对：
  左列两框 + PIKACHU 一行 + 空行 + CANCEL）。
- 数据层测试补：双打窗口原点/左右列判定/第二框图标坐标。

| 电池 | 结果 |
|---|---|
| `cargo test` | 706 全绿（app 548 + data 158，另 4 ignored） |
| visual oracle 九场景 | 0/0/0/0/0/4/0/0/0（校准 3/3） |
| 内容回归 / playthrough | 11/11（含 twins）/ m01–m05 |

## 已知余量

- 单打 `BattlePhase::SwitchMenu` 还没接这块屏（仍画黑底文字）——下一刀；
- 未做：性别符号/状态徽章/持有物图标/球标记（资产未抽）、选中槽的调色板**动画**
  （现在是静态换 bank）、CANCEL 按钮的"光标其上"高亮、`PARTY_LAYOUT_SINGLE` 下
  光标到 CANCEL 的入口（原作里确认/取消窗是 chooseMultiple 才出现的，单打换人也有
  CANCEL 槽，接了单打时一起做）；
- 双打换人屏没有 ROM savestate 可对帧（同前几轮），像素级校验只有自测与截图。

## 下一刀

单打 `BattlePhase::SwitchMenu` 改用同一块屏（PARTY_LAYOUT_SINGLE + 同样的三条拒绝
话术），随后补性别/状态/持有物/球标记与选中槽动画。
