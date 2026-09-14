# M497 — 换位模式的两支光标（红箭头 + 来源行的灰 ▶）

M496 把道具 PC 的 SELECT 换位模式做出来后，记了一条缺口"换位时光标没换成
`LISTFIELD_CURSORKIND` 1 那一档"。这轮把它补上——顺带发现原来还漏了第二支光标。

## 原作

`ItemPc_MoveItemModeInit` 里 `ListMenuSetTemplateField(data[0], LISTFIELD_CURSORKIND, 1)`：
`list_menu.c` 的 `ListMenuDrawCursor` 对 `cursorKind` 分档——

```
case 0: ListMenuPrint(list, gText_SelectorArrow2, x, y);   // 文本 ▶（普通列表用）
case 1: break;                                             // 什么都不印，光标是精灵
case 2: … ListMenuAddCursorObject(list, 0) …               // 红框（存储箱等）
```

而 kind 1 的精灵由 `ListMenuAddRedArrowCursorObject`（`src/menu_indicators.c`）建：

- 图：`sRedArrowGfx` / `sRedArrowPal` = `graphics/interface/red_arrow.png` + `red_arrow.pal`
  （0x80 字节 = 4 个 8x8 = 一张 16x16）；
- 位置：`CreateSprite(&sSpriteTemplate_RedArrowCursor, cursor->left, cursor->top, 0)` 之后
  `x2 = 8; y2 = 8`——16x16 的 centre-to-corner 是 (-8,-8)，所以**图案左上角正好落在
  (left, top)**；`left/top` 由 `ListMenuDrawCursor` 的 `GetWindowAttribute(...)*8 + x/y`
  给出，即**窗口 x + cursor_X**、**窗口 y + 行 y**。道具 PC 的窗口 0 在 (7,1) =
  (56,8)、`cursor_X = 1`，所以箭头落在 **(57, 10 + i*16)**。

另外 `ItemPc_ItemPrintFunc` 在换位期间把**拿起的那一行**印一支浅灰 ▶
（`ItemPc_PrintOrRemoveCursorAt(y, 2)`，色号 2 = `TEXT_COLOR_LIGHT_GRAY`），别的行清掉——
所以屏幕上同时有两支标记：红箭头在"要放的位置"、灰 ▶ 在"从哪拿的"。
OAM 优先级：箭头 0、交换线 1 → **箭头压在交换线上**。

## 本端口

- 新增 `convert.py::extract_red_arrow`（→ `assets/interface/red_arrow.bin`，16x16 RGBA）与
  `firered_data::battle_bg::red_arrow()`；
- `battle::draw_cursor_colored(fb, x, y, ink)`（原来那支 `draw_cursor` 就是它的 MENU_INK 版本）；
- `PcMenu` 的换位分支里：先画交换线、再画光标——**红箭头**在光标行、**浅灰 ▶** 在拿起那一行；
  换位期间光标行不再印普通的深色 ▶（kind 1 本来就不印）。

## 自测截图（`docs/regression-m496/` 重拍，5 张）

| 帧 | 看到什么 |
|---|---|
| `pc-move-2-held` | 刚拿起：ANTIDOTE 行一支**灰 ▶**，红箭头与交换线同在那一行 |
| `pc-move-3-walking` | 光标下移一行：红箭头压在交换线上、灰 ▶ 留在 ANTIDOTE 行 |
| `pc-move-4-dropped` | 放下后两支标记都收起，顺序变成 REPEL / ANTIDOTE / AWAKENING |

## 电池

- `cargo test` 760 全绿（app 586 + data 174；本轮是绘制细节，行为测试沿用 M496 的
  `item_pc_select_reorders_the_list`）。
- 内容回归 13/13、playthrough m01–m05、visual oracle 十六场景见 report.json。

## 简化与缺口

- 红箭头没有按原作的 `Task_RedArrowCursor` 走位动画（原作只是 `x = left, y = top` 的
  逐帧同步，本端口直接在绘制时定位）；
- 存储箱页（`cursorKind = 2` 的红框）早就由 M346 那套自绘框覆盖，未动；
- 音效整类缺失；道具 PC 没有 ROM 侧 oracle 帧。
