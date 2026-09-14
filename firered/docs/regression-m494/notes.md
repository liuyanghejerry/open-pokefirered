# M494 — 道具 PC 的列表窗（CANCEL 行 + 滚动箭头）

M493 把商店列表按 `list_menu.c` 的几何重排后，同一支 `ListMenu` 的另一个用户——
道具 PC（`item_pc.c`）——也照它的模板核了一遍：几何本来就是对的
（`item_X = 9` / `upText_Y = 2` / `itemVerticalPadding = 2` / `lettersSpacing = 1`
→ 6 行 16px），差的也是**末尾的 CANCEL 行**与**两对滚动箭头**。

## 1. CANCEL 行

`ItemPc_BuildListMenuTemplate` 给 `sListMenuItems[nItems]` 写
`gFameCheckerText_Cancel`（index -2）；光标走上去时
`ItemPc_MoveCursorFunc` 会 `CreateItemMenuIcon(ITEMS_COUNT, …)`（返回箭头）并把说明窗
改成 `gText_ReturnToPC`（"Return to the PC."，注意本端口原先写的是 "RETURN TO PC"，
这轮按 `strings.c` 改成原句）；按 A 走 `Task_ItemPcMain` 的 `case -2`：
`ItemPc_SetInitializedFlag(FALSE)` → 退出道具界面（回到 PC 自己的页）。
本端口此前光标只能停在最后一件道具上，说明文字却已经写着"RETURN TO PC"——现在补齐。

## 2. 列表的滚动箭头

`ItemPc_PlaceTopMenuScrollIndicatorArrows`：

```
AddScrollIndicatorArrowPairParameterized(2 /* SCROLL_ARROW_UP */, 128, 8, 104,
    nItems - maxShowed + 1, 110, 110, &sListMenuState.scroll)
```

一对 16×16（中心 x=128，y=8 / 104 → 图案 (120,0) 与 (120,96)），阈值
`nItems - maxShowed + 1`（`maxShowed = min(nItems + 1, 6)`），摆动规则与商店那对同源
（`SpriteCallback_ScrollIndicatorArrow`）。本端口照它画，相位用 `PcMenu::frame`。

## 3. 数量询问窗自己的箭头

`ItemPc_PlaceWithdrawQuantityScrollIndicatorArrows`：

```
withdrawQuantitySubmenuCursorPos = 1;
AddScrollIndicatorArrowPairParameterized(2, 212, 120, 152, 2, 110, 110,
    &sStateDataPtr->withdrawQuantitySubmenuCursorPos)
```

中心 x=212、y 120/152 → 图案 **(204,112)** 与 **(204,144)**，偏移恒定 1（阈值 0/2）
所以两个都常在——"Withdraw how many…" 那一屏上下各一枚。进数量窗时列表那对已经在
`Task_ItemPcMain` 的 default 分支里 `ItemPc_RemoveScrollIndicatorArrowPair()` 收掉了。

## 自测截图（`ours-pc-*.png`，4 张）

`ViridianCity_PokemonCenter_1F` 的 PC → ITEM STORAGE → DEPOSIT ITEM（九种道具）：

| 帧 | 看到什么 |
|---|---|
| `pc-1-list` | 列表头：6 行 16px、行首 "B " 前缀、右列 `xN` 数量 |
| `pc-2-scrolled` | 走到第 7 行之后：上下两枚箭头都出现（(120,0)/(120,96)），说明窗里是 REPEL 的说明 + 图标 |
| `pc-3-cancel-row` | 走到底：光标在 CANCEL，说明窗 "Return to the PC." + 返回箭头图标，只剩上箭头 |
| `pc-4-quantity-arrows` | "Deposit how many / POTION(s)?" + `x001` 框，上下各一枚箭头（(204,112)/(204,144)） |

## 电池

- `cargo test` **757 全绿**（app 583 + data 174；新增
  `item_pc_cancel_row_returns_to_the_pc`：光标能走到 CANCEL 行、A 回到 DEPOSIT ITEM 那一页）。
- 内容回归 13/13、playthrough m01–m05、visual oracle 十六场景见 report.json。

## 简化与缺口

- DEPOSIT 侧沿用同一张列表（原作这里跳去背包菜单，`GoToBagMenu(ITEMMENULOCATION_PCBOX)`），
  所以 "Stored X in the PC." 这类提示也是本端口自己的文案；
- 道具 PC 的 SELECT 换位模式（`ItemPc_MoveItemModeInit` 的换位行/箭头）没做；
- 音效整类缺失；道具 PC 没有 ROM 侧 oracle 帧。
