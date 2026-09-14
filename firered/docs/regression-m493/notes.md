# M493 — 商店列表按原作重排（6 行 16px + CANCEL 行 + 滚动箭头）

这轮把 M484 摆的商店列表按 `src/shop.c` + `src/list_menu.c` 重新核了一遍，改掉三处：

## 1. 行数/行距：6 行 × 16px（原来 7 行 × 14px）

`BuyMenuBuildListMenuTemplate`：

```
.item_X = 9, .cursor_X = 1, .upText_Y = 2, .lettersSpacing = 0,
.itemVerticalPadding = 2, .fontId = FONT_NORMAL
v = 6 (非 TM/HM 商店；TM/HM 商店是 5)
maxShowed = (itemCount + 1) > v ? v : itemCount + 1
itemsShowed = maxShowed
```

而 `list_menu.c` 的行距是
`FONT_NORMAL` 的 `maxLetterHeight`(14) + `itemVerticalPadding`(2) = **16**
（`new_menu_helpers.c` 的 `gFontInfos[FONT_NORMAL] = { maxLetterWidth 10, maxLetterHeight 14,
letterSpacing 1 }`）。窗口 4 是 (11,1) 17×12 = 96px 高，行在窗口 (9,2) 起 16px 一档 →
6 行正好铺满（y = 2,18,34,50,66,82 → 最后一行的字底 96）。

M484 当时按窗口高度反推成 7 行 14px（没有 ROM 帧可对），这轮照代码改回 6 行 16px，
行首文字也从窗口 x 8 挪到 `item_X` 9（`listsSpacing` 用 0，`ListMenuPrint` 的
`AddTextPrinterParameterized4(..., lettersSpacing, ...)`）。

## 2. 列表末尾的 CANCEL 行

`BuyMenuBuildListMenuTemplate` 给 `sShopMenuListMenu[itemCount]` 写
`gFameCheckerText_Cancel`（"CANCEL"）并把 index 设成 -2；`Task_BuyMenu` 的
`case LIST_CANCEL: ExitBuyMenu`。本端口补上这一行：光标能走到它，按 A 退出商店；
`BuyMenuPrintPriceInList` 对 `INDEX_CANCEL` 不印价格 ✓，
说明窗改印 `gText_QuitShopping`（"Quit shopping."）并显示**返回箭头图标**
（`CreateItemMenuIcon(ITEMS_COUNT, …)`，本端口复用 `ItemDb::cancel_icon()`）。

## 3. 滚动箭头（`BuyMenuAddScrollIndicatorArrows`）

```
AddScrollIndicatorArrowPairParameterized(SCROLL_ARROW_UP, 160, 8, 104,
    (itemCount - itemsShowed) + 1, 110, 110, &scrollOffset)
```

- 一对 16×16 精灵：中心 x=160、y=8（上）与 y=104（下），即图案左上角在 **(152,0)** 与
  **(152,96)**（16×16 的 centre-to-corner 是 (-8,-8)）；
- 可见性（`Task_ScrollIndicatorArrowPair`）：`scrollOffset == 0` 藏上箭头，
  `scrollOffset == fullyDownThreshold` 藏下箭头；阈值按 **s32** 算
  （`(itemCount - itemsShowed) + 1`，列表装得下时是负数 → 0 → 两个都不显示）；
- 摆动（`SpriteCallback_ScrollIndicatorArrow`）：`y2 = (gSineTable[sinePos] * 2) / 256`，
  上箭头 `frequency +8`、下箭头 `-8`（反相），每帧一步 → ±2px；
- 进入数量询问时 `BuyMenuRemoveScrollIndicatorArrows()`，退出时
  `BuyMenuReturnToItemList` 再挂上；询问窗自己也挂一对
  （`BuyQuantityAddScrollIndicatorArrows`：中心 (152,72)/(152,104) 即图案 (144,64)/(144,96)，
  `maxQuantity != 1` 时才挂）。

做法：图案从 ROM 取真图（新增 `convert.py::extract_scroll_arrows` →
`assets/interface/scroll_arrows.bin`，四帧 16×16 RGBA：左/右/上/下，按
`sSpriteAnimTable_ScrollIndicatorArrow` 的 anim 序），`battle_bg::scroll_arrow(anim)` 取用；
`ShopMenu` 加 `frame`（列表箭头的正弦钟）与 `ShopPrompt::frame`（询问窗自己的钟，
对应"重新挂一对、相位归零"）。

## 自测截图（`ours-mart-*.png`，5 张）

| 帧 | 看到什么 |
|---|---|
| `mart-1-list` | 百货 2F（9 件）：6 行 16px，底部 ▼ 箭头 |
| `mart-2-second-row` | 光标到第二行 |
| `mart-3-cancel-row` | 走到底：光标在 CANCEL，顶部 ▲，说明窗 "Quit shopping." + 返回箭头图标 |
| `mart-4-how-many-arrows` | 数量询问窗：列表的箭头已收起，询问窗自己的 ▲▼ 在 (144,64)/(144,96) |
| `mart-5-small-mart-no-arrows` | 常磐商店（4 件）：列表装得下 → 两个箭头都不显示 |

`docs/regression-m489/`（12 张）与 `docs/regression-m484/`（4 张）的商店截图按新排版重拍。

## 电池

- `cargo test` **756 全绿**（app 582 + data 174；新增
  `mart_list_rows_match_the_rom_window`：9 件的列表 → `(0,6,4)` 的滚动窗、光标到底在
  CANCEL 且 A 退出、4 件的列表 → `(0,5,0)` 即不显示箭头）。
- 内容回归 13/13、playthrough m01–m05、visual oracle 十六场景见 report.json。

## 简化与缺口

- TM/HM 商店的 `v = 5`（少一行）与 TM 名/招式名那一列（`LoadTmHmNameInMart`）按 M484 的记档
  仍是引擎画法；
- SELL 侧（原作是背包菜单）沿用同一张列表，所以也用 6 行 16px；
- `PlaySE(SE_SELECT)` / `SE_BAG_CURSOR` / `SE_SHOP` 等音效：本端口没有音频子系统，整类缺口；
- 商店没有 ROM 侧 oracle 帧（要真玩到有货的商店）。
