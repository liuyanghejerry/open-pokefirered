# M487 — PC 道具柜按原作拆成 WITHDRAW / DEPOSIT 两条流程

M486 把 PC 道具柜的**页面**画成了原作的窗口布局，但交互还是引擎的"背包行 A 存入 /
PC 行 A 取出"合并列表。这轮照原作把它拆开。

## 原作

- **PC 根菜单 → ITEM STORAGE**（`src/player_pc.c` 的 `sMenuActions_ItemPc`）：
  **WITHDRAW ITEM / DEPOSIT ITEM** 两项，各自一行说明
  （`gText_TakeOutItemsFromThePC` = "Take out items from the PC."、
  `gText_StoreItemsInThePC` = "Store items in the PC."）。
- **WITHDRAW ITEM** → `ItemPc_Init(0, …)` 的**道具界面**（`src/item_pc.c`）：
  列表只列 **PC 里的道具**（`gSaveBlock1Ptr->pcItems`，末行是返回行），
  A 弹出 `sItemPcSubmenuOptions` = **WITHDRAW / GIVE / CANCEL**；
  - WITHDRAW → `ItemPc_WithdrawMultipleInitWindow` 问数量后进背包（
    `AddBagItem`），
  - GIVE → `Task_ItemPcGive` → `InitPartyMenu` 把该道具**交给某只宝可梦**
    （`gPartyMenu.bagItem`），
  - CANCEL → 回列表。
- **DEPOSIT ITEM** → `Task_PlayerPcDepositItem`：从**背包**里挑一件存进 PC。
- 窗口几何（M486 已实现）：列表 (7,1) 19×12、说明 (5,14) 25×6、子菜单窗
  (6,15) 14×4 = (48,120) 112×32。

## 本端口

`PcMenu` 的页面重排：

| page | 内容 |
|---|---|
| 0 | 盒子网格（不变） |
| 1 | 队伍箱列表（不变） |
| 2 | **ITEM STORAGE 两项子菜单**（WITHDRAW ITEM / DEPOSIT ITEM + 说明行） |
| 3 | **取物界面**：只列 PC 里的道具（M486 的窗口布局 + 说明 + 图标）；A 弹 WITHDRAW / GIVE / CANCEL |
| 4 | **存物界面**：列背包里的道具；A 存进 PC |
| 5 | **GIVE 的队伍页**："Give X to which POKéMON?" + 队伍列表（A 交给该只，顶掉它原来的持物并退回背包） |

- 文案照原作抄（"WITHDRAW ITEM"/"DEPOSIT ITEM"/"Take out items from the PC."/
  "Store items in the PC."/"WITHDRAW"/"GIVE"/"CANCEL"）。
- **简化（已记档）**：原作 WITHDRAW/DEPOSIT 会先问数量（`…MultipleInitWindow`），
  本端口整栈搬运；GIVE 的队伍页是引擎自己的面板（原作的 `InitPartyMenu` 布局另做）。
- 测试 `pokemon_center_pc_storage` 跟着改成新流程（子菜单 → 存整栈 → 取整栈 →
  GIVE 交给队长 → 三层 B 退出 → 存档往返）。

## 自测截图（`ours-pc-*.png`）

debug server：`warp ViridianCity_PokemonCenter_1F 12,8` → 面对柜台 PC 按 A →
根菜单进 ITEM STORAGE：

| 帧 | 看到什么 |
|---|---|
| `ours-pc-1-submenu` | "▶ WITHDRAW ITEM / DEPOSIT ITEM" + "Take out items from the PC." |
| `ours-pc-3-deposit-list` | DEPOSIT ITEM 后的背包列表（POTION x3 / TM01 / PARLYZ HEAL） |
| `ours-pc-4-withdraw-list` | WITHDRAW ITEM 后的 PC 列表（POTION x3 + 说明 + 图标） |
| `ours-pc-5-submenu` | 取物界面上的 WITHDRAW / GIVE / CANCEL 子菜单 |
| `ours-pc-6-give` | "Give POTION to which POKéMON?" 队伍页（本轮驱动没有队伍，列表为空） |

## 电池

- `cargo test` **752 全绿**（app 579 + data 173）。
- visual oracle **十六场景全部 pass**、校准 3/3；内容回归 11/11；playthrough m01–m05。

## 已知缺口（下一刀）

- [ ] 数量询问（WITHDRAW/DEPOSIT 的 `…MultipleInitWindow`）；GIVE 的队伍页布局
  （原作 `InitPartyMenu`）。
- [ ] 该页面没有 ROM 侧 oracle 帧；bag 列表行首是否带图标未核（M481 遗留）。
