# M498 — TM/HM 商店自己的买菜单布局

M484/M493 记的缺口"TM/HM 商店的 5 行与 TM 名那一列仍是引擎画法"。这轮照原作分档。

## 原作（`src/shop.c`）

```
GetMartTypeFromItemList:  库存里有 POCKET_TM_CASE 的道具 -> MART_TYPE_TMHM
BuyMenuInitWindows(isSellingTM):  TM/HM 商店 用 sShopBuyMenuWindowTemplatesTM
BuyMenuBuildListMenuTemplate:     v = 5（TM/HM）/ 6（普通），maxShowed = min(itemCount+1, v)
BuyMenuAddScrollIndicatorArrows:  下箭头的第二个锚点 y = 88（TM/HM）/ 104（普通）
BuyMenuPrintItemDescriptionAndShowItemIcon 的 TM 分支:
    FillWindowPixelBuffer(6, …); LoadTmHmNameInMart(item);
    BuyMenuPrint(5, FONT_NORMAL, description, 2, 3, 1, 0, 0, 0);   // 字距 1（不是普通档的 2/1）
```

`sShopBuyMenuWindowTemplatesTM` 与普通档的差别：

| 窗口 | 普通 | TM/HM |
|---|---|---|
| 4 列表 | (11,1) 17x12 = (88,8) 136x96 | (11,1) 17x**10** = (88,8) **136x80**（5 行） |
| 5 说明 | (5,14) 25x6 = (40,112) 200x48，文本在 (0,3) 15px 行距 | (12,12) 18x8 = **(96,96) 144x64**，文本在 (2,3) 14px 行距 |
| 6 招名框 | —— | (1,14) 10x4 = **(8,112) 80x32** |

**招名框**（`LoadTmHmNameInMart`）：第一行小字 `gText_NumberClear01`（"{NO}{CLEAR 0x01}"）
+ `ConvertIntToDecimalStringN(…, item - ITEM_DEVON_SCOPE, 2 /*LEFT_ALIGN*/, 2)` ——
TM01 = 289、`ITEM_DEVON_SCOPE` = 288，所以 TM05 印 "No.5"；第二行普通字体印
`gMoveNames[ItemIdToBattleMoveId(item)]`（TM05 → ROAR）。CANCEL 行印
`gText_ThreeHyphens`("---") 与 `gText_SevenHyphens`("-------")。
**TM/HM 商店不画道具图标**（图标那段被 `martType != MART_TYPE_TMHM` 挡着）。

## 本端口

- `ShopMenu` 加 `tm_mart: bool`（构造时按 `GetMartTypeFromItemList` 的规则判定：
  库存里有 TM_CASE 口袋的道具）；
- 列表 5 行、窗口高 80；下箭头锚点 (152,80)；说明窗 (96,96) 144x64、文本 (98,99) 14px 行距、
  不画图标；招名框 (8,112) 80x32 印 "No.N" 与招名（CANCEL 行印破折号）；
- **顺带去掉"Welcome!"欢迎语**：原作进买菜单就直接印第一件道具的说明
  （`BuyMenuPrintItemDescriptionAndShowItemIcon` 在列表建立时就跑），本端口 M484 起是自造
  的欢迎语——它还会压住 TM 商店的招名框，所以整条去掉，BUY/SELL 切换时也不再印字。

## 自测截图（`ours-tm-*.png`，4 张）

`CeladonCity_DepartmentStore_2F` 的 TM 店员（库存 6 件：TM05/15/28/31/43/45）：

| 帧 | 看到什么 |
|---|---|
| `tm-1-list` | 五行列表（TM05…TM43，窗口只 80 高）、下方 (152,80) 的下箭头、说明窗 (96,96) 里 TM05 的说明、左下招名框 "No.5 / ROAR" |
| `tm-2-second-row` | 光标到 TM15：招名框变成 "No.15 / …" |
| `tm-3-scrolled` | 过第五行后两枚箭头都在 |
| `tm-4-cancel-row` | CANCEL 行：招名框 "--- / -------"、说明窗 "Quit shopping." |

`docs/regression-m484/`（4 张）、`docs/regression-m489/`（12 张）、`docs/regression-m493/`（5 张）
的商店截图按"没有欢迎语"重拍。

## 电池

- `cargo test` **761 全绿**（app 587 + data 174；新增 `a_tm_mart_uses_its_own_window`：
  百货 2F 的 TM 店员 → `tm_mart`、6 件库存、滚动窗 `(0,5,2)`，常磐商店 → 非 TM、`(0,5,0)`）。
- 内容回归 13/13、playthrough m01–m05、visual oracle 十六场景见 report.json。

## 简化与缺口

- 销售侧（SELL）在 TM 商店用不了（原作那侧是背包菜单），本端口沿用同一张列表；
- 招名框的 `{NO}` 字形本端口直接用 ASCII "No."（字形在字体里存在，未逐像素核）；
- 音效整类缺失；商店没有 ROM 侧 oracle 帧。
