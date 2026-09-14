# M496 — 道具 PC 的 SELECT 换位模式（交换线 + 放下）

长期记档里的"道具 PC 的换位模式"（`ItemPc_MoveItemModeInit` / `Task_ItemPcMoveItemModeRun`）。

## 原作（`src/item_pc.c`）

```
Task_ItemPcMain:  JOY_NEW(SELECT_BUTTON) 且 scroll + row != nItems  ->  ItemPc_MoveItemModeInit(taskId, scroll + row)
ItemPc_MoveItemModeInit(taskId, pos):
    ListMenuSetTemplateField(data[0], LISTFIELD_CURSORKIND, 1);   // 光标换成另一档
    data[1] = pos;  sStateDataPtr->moveModeOrigPos = pos;
    印 gOtherText_WhereShouldTheStrVar1BePlaced = "Where should the {STR_VAR_1}\nbe placed?"
    UpdateSwapLinePos(-32, ListMenuGetYCoordForPrintingArrowCursor(data[0]));
    SetSwapLineInvisibility(FALSE);
Task_ItemPcMoveItemModeRun:
    每帧 UpdateSwapLinePos(-32, 光标行 y);
    A/SELECT -> ItemPc_InsertItemIntoNewSlot(taskId, scroll + row)
    B        -> ItemPc_MoveItemModeCancel
ItemPc_InsertItemIntoNewSlot:  data[1] == pos 或 pos - 1 -> 撤销；
    否则 MoveItemSlotInList(pcItems, data[1], pos)（往下挪时 to--，其余顺移），
    重建列表、隐藏交换线、回 Task_ItemPcMain。
```

**交换线**（`CreateSwapLine` / `UpdateSwapLinePos`，`src/item_menu_icons.c`）：
`graphics/interface/bag_swap.png`（`gBagSwapSpriteSheet` / `…Palette`）是两张 16x16：
左端帽（`ANIM_SWAP_LINE_START`，右端用它 hflip）与中段（`ANIM_SWAP_LINE_MID`）；
`CreateSwapLine` 把 **9 张**摆在 x = i*16+96、y = 7，`UpdateSwapLinePos(-32, 光标行 y)` 让它们
整体左移 32、贴到光标那一行 —— 16x16 的 centre-to-corner 是 (-8,-8)，所以图案实际横跨
**x 56..200**、纵坐标是**光标行 y 减 1**。调色板：14 = (156,156,156) 灰、
15 = (222,41,0) 橙红。

## 本端口

- 新增 `convert.py::extract_bag_swap`（→ `assets/interface/bag_swap.bin`，两帧 16x16 RGBA）与
  `firered_data::battle_bg::bag_swap(cell)`；
- `PcMenu` 加 `move_mode: Option<usize>`（拿起的那一行），在道具页（3/4）的输入里：
  SELECT 且不是 CANCEL 行 → 拿起；拿起期间 D-pad 走行、A/SELECT 放下（
  `PcMenu::move_slot` 复刻 `MoveItemSlotInList` 的"往下挪 to--"语义）、B 撤回；
- 绘制：拿起期间在光标那一行画 9 段交换线（两端帽、中间段），说明窗改印
  "Where should the {ITEM}\nbe placed?"（原作 `gStringVar1` 是拿起时抓的道具名）。

## 自测截图（`ours-pc-move-*.png`，5 张）

`ViridianCity_PokemonCenter_1F` 的 PC：先存进 ANTIDOTE / REPEL / AWAKENING 各 1，再进
WITHDRAW ITEM：

| 帧 | 看到什么 |
|---|---|
| `pc-move-0-deposit` | 存物列表（B 前缀 + xN） |
| `pc-move-1-list` | 取物列表：ANTIDOTE / REPEL / AWAKENING / CANCEL |
| `pc-move-2-held` | SELECT 拿起第一行：**交换线**横在 ANTIDOTE 那一行（灰杆 + 两端橙红帽），说明窗 "Where should the ANTIDOTE be placed?" |
| `pc-move-3-walking` | 下移一行：交换线跟到 REPEL 行 |
| `pc-move-4-dropped` | 放下后：顺序变成 REPEL / ANTIDOTE / AWAKENING（`MoveItemSlotInList` 的往下 to-- 语义），交换线收起、说明窗回到光标行 |

## 电池

- `cargo test` **760 全绿**（app 586 + data 174；新增
  `item_pc_select_reorders_the_list`：拿起→下移两行→放下得到
  `[ANTIDOTE, POTION, REPEL]`、B 撤回不动顺序、落在自己那行/下一行不动、
  CANCEL 行按 SELECT 不拿起）。
- 内容回归 13/13、playthrough m01–m05、visual oracle 十六场景见 report.json。

## 简化与缺口

- 原作换位时光标换成 `LISTFIELD_CURSORKIND` 1（红色箭头的"移动"光标），本端口仍用同一支 ▶；
- 交换线的 9 张在本端口是按行重画的（原作的精灵每帧跟 `UpdateSwapLinePos` 走），观感一致；
- 存物页（page 4 = 背包侧）也允许换位（原作那里跳去背包菜单，其换位是另一套）；
- 音效整类缺失；道具 PC 没有 ROM 侧 oracle 帧。
