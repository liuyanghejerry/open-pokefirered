# M503 — 背包自己的 A 菜单（USE / GIVE / TOSS / CANCEL）

M502 做完浆果袋的 A 菜单后，背包页（bag_menu.c / item_menu.c）还是"按 A 直接用"。
这轮照 `OpenContextMenu`（src/item_menu.c:1338）补齐。

## 原作

- A 打开上下文菜单：`ShowBagWindow(10, 选项数 - 1)` —— 窗口表（`sWindowTemplates`，与
  浆果袋共用同一张）：4 项 = (176,88) 56x64、3 项 = (176,104) 56x48、
  2 项 = (176,120) 56x32、1 项 = (176,136) 56x16，行距 16、▶ 在窗口 x 0、标签 x 8；
  "«item» is selected." 印在窗口 6 = (48,120) 112x32（标准框）；
- 选项表：ITEMS 口袋 `sContextMenuItems_Field[0]` = USE / GIVE / TOSS / CANCEL；
  POKé BALLS = GIVE / TOSS / CANCEL；KEY ITEMS（本端口把 TM CASE / BERRY POUCH 也拆成了
  自己的页签）= [OPEN|USE] / [REGISTER|DESELECT] / CANCEL；
- TOSS 链与浆果袋同构：数量选择（D-pad ±1/±10、回绕）、"Throw away {N} of this item?"、
  YES/NO、"Threw away {N} {name}(s)." 之后才真的扣；数量条是窗口 0（(192,120) 40x32）+
  (204,112)/(204,144) 箭头，开跑时把选项窗收起来（`HideBagWindow(10)`）；
- REGISTER 写 `gSaveBlock1Ptr->registeredItem`，选中项的那一行改成 DESELECT；
- 完成/取消后回到背包页（`Task_ItemContext_FieldGive` 等的退出回调）。

## 本端口

- `battle.rs`：`BagMenu`（选项表 + 游标 + `TossStep` 三步）挂在 `StartMenu` 上；
  `MenuState::Bag` 多一条带菜单的输入分支；绘制用 M502 抽出的
  `draw_user_window` / `draw_std_window`；`adjust_quantity` 从 game.rs 搬到 battle.rs 共用；
- `game.rs`：新 `MenuAction::{BagToss(slot, qty), BagGive(slot), BagRegister(slot, deselect)}`
  与 `PartyPick::{BagGive, RegisteredUse}`；`registered_item` 字段（存档 `#[serde(default)]`）；
  野外的 SELECT 用注册道具（`UseRegisteredItem`）——没有注册道具时仍按调试叠加层（端口自己
  的设施，ROM 里那次按键是空的）；
- 口袋到选项表的映射照本端口自己的页签序（0 ITEMS / 1 BALLS / 2 TM CASE / 3 BERRY POUCH /
  4 KEY ITEMS，后三者都是 ROM 的 KEY ITEMS 口袋）。

## 自测截图（`bag-menu-*.png`，3 张）

| 帧 | 看到什么 |
|---|---|
| `bag-menu-1-menu` | ITEMS 页的 A 菜单（USE/GIVE/TOSS/CANCEL）+ "«POTION» is selected." |
| `bag-menu-2-toss-how-many` | "Toss out how many POTION?" + (192,120) 的 `×001` 与箭头，选项窗已收起 |
| `bag-menu-3-toss-confirm` | 右移一次后 "Throw away 5 of this item?" + (184,120) 的 YES/NO |

## 电池

- `cargo test` **770 全绿**（app 594 + data 176）；内容回归 13/13、playthrough m01–m05、
  visual oracle 十六场景（十五 0px + `summary_flip` 26px）、校准 3/3；新增
  `game::bag_context_menu_tosses_and_registers`（开菜单 → TOSS 全流程 → REGISTER/DESELECT →
  CANCEL），另有六条既有用例改成"两次 A"（背包行 → USE），一条改到 POKé BALLS 口袋没有 USE 行
  的新行为上。

## 简化与缺口

- 键位：引擎的虚拟手柄只有 8 个键（没有 L/R），SELECT 于是同时承担注册道具与调试叠加层；
- MAIL 的 CHECK/GIVE/TOSS/CANCEL 表、BICYCLE 的 WALK 行、TM CASE 的独立 OPEN 行没有单独建模
  （端口里都走 USE）；背包的 TOSS 文案用的是本端口自己的句子；
- 背包/浆果袋都还没有 ROM 侧 oracle 帧；音效整类缺失。
