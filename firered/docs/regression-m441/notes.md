# M441 — 换人屏（四）：球 / 持有物 / 状态 / 性别 与 CANCEL 高亮

把换人屏上还缺的几处**标记**补齐，并用 ROM 真机帧核对了一次整屏。

## 做了什么

- **素材**（`convert.py::extract_party_menu` 追加，都按"帧表"存 RGBA，索引 0 透明）：
  - `pokeball.bin`：`pokeball.png` 的 2 帧 32x32（`sSpriteAnimTable_MenuPokeball`：
    closed / open）；
  - `hold_icons.bin`：`hold_icons.png` 的 2 帧 8x8（道具 / 邮件，`sSpriteAnim_HeldItem`
    与 `sSpriteAnim_HeldMail`）；
  - `status_icons.bin`：`graphics/interface/status_icons.png` 的 8 帧 32x8
    （`sSpriteTemplate_StatusCondition` 的顺序：毒/麻/眠/冻/烧/病毒/濒死/空）。
- **数据**：三个帧表访问器 + `gender_colours()`（`sGenderPalOffsets {11,12}` 取
  `sGenderMalePalIds {59,60}` / `sGenderFemalePalIds {75,76}`）。
- **渲染**：
  - 球标记画在 `spriteCoords[6],[7]`（**精灵坐标是中心**，32x32 帧按中心对齐）；
    光标所在槽用**开**帧（`AnimatePartySlot` → `PartyMenuStartSpriteAnim(.., animNum)`），
    其余用闭帧；
  - 持有物标记画在 `[2],[3]`（有道具才画；邮件用第 1 帧）；
  - 状态图标画在 `[4],[5]`，帧号照 `UpdatePartyMonAilmentGfx`（status − 1）；
  - 性别符号（♂/♀）印在信息矩形的第 3 格（`sFontColorTable[2]` + 上面那组颜色）；
  - **CANCEL 高亮**：光标在按钮上时按钮 tilemap 的调色板位从 bank 1 换成 bank 2
    （`AnimatePartySlot` 的 `SetBgTilemapPalette(1, 23, 17, 7, 2, 1|2)`）。

## 验证

- 新增 `the_boxes_carry_their_marks`：光标槽的球是开帧、替补槽是闭帧（逐像素比对两帧
  素材）、毒图标按素材像素命中、♂ 按性别色命中、CANCEL 按钮在光标移上去后 bank 1
  像素归零、bank 2 出现；
- **ROM 真机帧**（`screens/rom_battle_party.png`）：用 `tools/mgba` 的无头驱动跑
  `visual.lua`——从 `battle_oaks_lab_rival` savestate 走完教程战的路，落到行动菜单后
  下移两格按 A，就是**原作的战斗列表屏**（单列布局）。对照结论：
  - 左框内：球标记在框左上（约 20x20，就是我们画的那颗）、图标在其下、名字在右上、
    Lv 与其后的**蓝色 ♂**、48px 血条与 "20/20" —— 与我们的单列渲染逐项吻合；
  - 右侧五个空槽就是空框（我们画的空槽 tilemap 一致）；
  - 这一帧也把 M438 记的"球的尺寸/位置存疑"消掉了：`pokeball.png` 的每帧 32x32 里
    球体本身只占左上约 20x20，中心对齐后正好落在框左上。
- `capture_party_screen` 现在出四张（单列含标记、双列、拒绝话术、CANCEL 高亮）。

| 电池 | 结果 |
|---|---|
| `cargo test` | 709 全绿（app 551 + data 158，另 4 ignored） |
| visual oracle 九场景 | 0/0/0/0/0/4/0/0/0（校准 3/3） |
| 内容回归 / playthrough | 11/11（含 twins）/ m01–m05 |

## 已知余量

- 选中槽仍是**静态**换 bank（原作是 `AnimateSelectedPartyIcon` 的图标弹跳 +
  调色板动画）；
- 未画：病毒/濒死帧（本引擎无病毒状态；濒死由 HP 显示体现）、球的"空槽"态；
- 这帧 ROM 截图来自**教程战**（底部被 Oak 的对白框占着），还不是常规战斗的列表屏；
  要把它做成正式 oracle 场景，需要一份能同时对齐双方队伍状态的 savestate。

## 下一刀

给列表屏做一个正式的 oracle 场景（ROM 侧用同一份 savestate 对齐队伍：需要在开局
流程里拿到 starter 后的稳定点），或者回到双打的分页开场（Intro 相位）。
