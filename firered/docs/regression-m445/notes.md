# M445 — 列表屏：ROM 野外列表屏对帧 + 两处修正

M444 之后开始把列表屏做成正式 oracle 场景的第一步：**先把 ROM 侧的野外列表屏帧取到**，
拿它和我们的渲染逐项对。取帧过程本身也暴露了两处差异，本轮一并修掉。

## 做了什么

- **ROM 侧取帧**（`tools/mgba` 无头驱动 + `visual.lua`，脚本见下）：
  1. 从 `battle_oaks_lab_rival` savestate 走完教程战的路（M441 那串 drive）到行动菜单；
  2. 90 次 A 把教程战打完（打完之后回到大木研究所）；
  3. `START` → 光标本来就在 **POKéMON** 上 → A → 野外列表屏；
  4. 截图 + `save`，得到 `/tmp/rom_field_party.ss1`（可复用）。
- 取到的帧（`screens/rom_field_party.png`）显示：单列布局、左框里球标记/图标/CHARMANDER
  Lv8/♂/血条 "22/ 22"、右侧五个空行、**CANCEL 按钮左侧一颗球**、消息窗
  "**Choose POKéMON or CANCEL.**"（用 FONT_NORMAL 印在窗内 (0,2)）。
- 对照出两处差异并修正：
  1. **消息文案**：原作 `PARTY_MSG_CHOOSE_MON` 会被 `ShouldUseChooseMonText` 换掉——
     可用的（未倒下或蛋）宝可梦 **>1** 或 `PARTY_ACTION_SEND_OUT` 时是
     "Choose a POKéMON."，否则 "Choose POKéMON or CANCEL."。新增
     `party_menu::choose_mon_message(alive_or_egg, send_out)` 并接到三处调用
     （单打换人、双打换人、野外页）；
  2. **CANCEL 的球**：`CreatePokeballButtonSprite(198, 148)` 那颗球此前没画——按
     `spriteCoords` 的规则用中心对齐画（光标在按钮上时是**开**帧），坐标常量
     `CANCEL_BALL`；
  3. 顺带：消息窗那行改用 **FONT_NORMAL**、画在窗内 (0, 2)（原来用 FONT_SMALL 画在
     (8,8)，字号和位置都不对）——对照图里字号现在与原作一致。

## 验证

- 数据层新增 `the_choose_mon_message_follows_should_use_choose_mon_text`（四条分支）；
- 对照图 `screens/rom_vs_ours.png`（上 ROM、下我们的捕获）：布局、球标记、图标、名字/
  Lv/性别、血条与数字、空行、CANCEL（含球）、消息窗字体与位置逐项一致；差异只剩
  **队伍本身**（ROM 那只 CHARMANDER Lv8 22/22 vs 我们捕获里 6 只）与随之而来的文案
  （1 只 → "or CANCEL"，规则已实现）。

| 电池 | 结果 |
|---|---|
| `cargo test` | 712 全绿（app 553 + data 159，另 4 ignored） |
| visual oracle 九场景 | 0/0/0/0/0/4/0/0/0（校准 3/3） |
| 内容回归 / playthrough | 11/11（含 twins）/ m01–m05 |

## 已知余量

- 场景还没接进 `visual_oracle.py`：ROM 侧 savestate 有了（`/tmp/rom_field_party.ss1`），
  但"我们的"一侧要落在**同一队伍**上（ROM 那只 CHARMANDER Lv8/22HP），需要在引擎侧
  用调试命令把队伍调成一致再按 START→POKéMON——下一刀把它做成第 10 个场景；
- 选中槽的图标弹跳/调色板动画、SWITCH/ITEM/CANCEL 子菜单窗口仍未做。

## 下一刀

把野外列表屏接成第 10 个 oracle 场景（引擎侧对齐队伍），或选中槽动画。
