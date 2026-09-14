# M481 — bag 的道具图标（`CreateItemMenuIcon` 的真美术）

M480 把道具说明接进 bag 时，图标位置画的是手抄的"B 徽章"（docs/regression-m398 那 20×20
ASCII）。看了原作的图标表才发现：那其实是 `sItemIconTable[ITEMS_COUNT]` 的
**return-to-field 箭头**——也就是 bag 那格 icon 槽在"过尾 CANCEL 行"该显示的美术。
选中道具时，同一个槽位显示该道具自己的 24×24 图标。

## 原作

- `src/data/item_icon_table.h`：`sItemIconTable[ITEM_*] = {icon, palette}`，375 行，
  末行 `[ITEMS_COUNT] = {gItemIcon_ReturnToFieldArrow, …}`。
- 美术：`graphics/items/icons/<name>.png`（24×24、索引色）+ `icon_palettes/<name>.pal`。
- 摆放：`CreateItemMenuIcon` 建一个 **32×32** OAM 精灵（`sOamData_ItemIcon`），
  `x2 = 24, y2 = 140` → 中心 (24,140) → 左上 (8,124)；`CopyItemIconPicTo4x4Buffer`
  把 24×24 的 3×3 个 8×8 tile 拷进 4×4 缓冲的左上角（每行前 3 个 tile）。
  过尾行用 `CreateItemMenuIcon(ITEMS_COUNT, …)` → 就是上面那支箭头。

## 本端口

1. 新脚本 `scripts/gen_item_icons.py`：解析图标表 + 图标 PNG → `assets/item_icons.bin`
   （每张图 288 字节 4bpp = 9 个 8×8 tile，紧跟 64 字节 RGBA 调色板）+
   `assets/item_icons.json`（icon 名 → 偏移、ITEM 名 → icon 名、`__RETURN__` → 箭头）。
   **215 张图**覆盖全部 375 个物品栏位（含 `ITEM_NONE` 的问号图）。
2. `firered-data`：`ItemIcon { tiles, palette }` + `pixel(x, y)`（0 号索引透明）、
   `ItemDb::icon(name)`、`ItemDb::cancel_icon()`。
3. bag 画面：icon 槽改画真美术（(8,124)，24×24）——选中道具画道具图，CANCEL 行画箭头；
   同时**删掉**手抄的 20×20 ASCII 徽章。
4. 顺手修了一处真 bug：bag 的光标原来最多停在最后一件道具上（`cursor + 1 < len`），
   到不了 CANCEL 行；现在能走到（`cursor < len`），并且 A 在 CANCEL 行 = 退出 bag
   （`INDEX_CANCEL` 分支）——原作就是这样（列表含过尾那一行）。

## 自测截图（`ours-bag-icon-*.png`）

debug server：`give_item POTION/LEFTOVERS/REPEL/MASTER_BALL` → START → BAG：

| 帧 | 光标 | 图标 |
|---|---|---|
| `ours-bag-icon-1-potion` | POTION | 药水瓶（+ 三行说明） |
| `ours-bag-icon-2-leftovers` | LEFTOVERS | 剩饭 |
| `ours-bag-icon-3-repel` | REPEL | 喷雾罐（+ 两行说明） |
| `ours-bag-icon-4-cancel` | CANCEL | return-to-field 箭头 + CLOSE BAG |

逐像素复核：把 `assets/item_icons.bin` 的三张图按 `pixel()` 规则重画，与截图在
(8,124) 的 24×24 区域对照 —— POTION **239/239**、REPEL **267/267**、
CANCEL 箭头 **264/264** 个不透明像素全部一致（0 处不符）。

## 电池

- `cargo test` **749 全绿**（app 578 + data 171；新增 `item_icons_are_the_decomps_own_art`）。
- visual oracle **十六场景全部 pass**——`bag_open`（空包、光标在 CANCEL）那一场原来画的是
  手抄 ASCII 徽章，现在换成从 decomp 抽的同名美术，**差仍是 0px**（等于给那份手抄美术
  做了一次交叉验证）、校准 3/3；内容回归 11/11；playthrough m01–m05。

## 已知缺口（下一刀）

- [ ] 图标只用在 bag：商店（`BuyMenuPrintItemDescriptionAndShowItemIcon` 也建图标）、
      PC 道具柜（`item_pc.c`）还没接。
- [ ] bag 列表每行左侧的**小图标**（原作的 list menu 行首也带图标？本端口行首只有箭头）
      未核对。
- [ ] 训练家/球图标等 `graphics/items/icon_palettes` 里其余文件没用到（表里没引用）。
- [ ] 商店 UI 本身仍是引擎的简化面板（原作那套窗口/金钱框/图标没做），需要 ROM 侧参考帧。
