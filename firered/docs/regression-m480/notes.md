# M480 — 道具说明（bag 底部消息窗的 `ItemId_GetDescription`）

FIDELITY_AUDIT 里"道具说明 0/375"是 M367 时代记的账。这一轮把 375 条道具说明抽出来，
并接进 bag 底部那个消息窗——原作选中道具时它就印这条说明。

## 原作

- 数据：`src/data/items.h` 的 `gItemDescription_ITEM_*[] = _("…")`（`struct Item.description`），
  `ItemId_GetDescription` 取它；300+ 条（含 TM/HM 与 Emerald 遗留条目）。
- 显示：`src/item_menu.c:748 PrintItemDescriptionOnMessageWindow(itemIndex)` ——
  光标在道具上印该道具的说明，在"过尾的 CANCEL 行"印 `gText_CloseBag`；
  窗口是 `sDefaultBagWindowsStd[1]`（25×6 tile @ tilemap (5,14) = 像素 (40,112)），
  文本在窗口的 (0,3) = (40,115)，FONT_NORMAL，`\n` 换行、行距 14px、速度 0（立刻），
  颜色 `sTextColors[0]`（bag 的窗口调色板）。

## 本端口

1. `scripts/gen_items_json.py`（道具表的生成器）新增 `description` 字段：
   直接抄 decomp `src/data/items.json` 的 `description_english`，并把 C 源码里的 `\n`
   转成真正换行（和 `summary/move_text.json` 一个约定）。
   已核对：decomp 的 `description_english` 与 `src/data/items.h` 的 C 字符串逐字节相同
   （308 个 itemId 全对，0 处分歧）。
2. `firered-data::ItemData.description` + `ItemDb::description(name)`。
3. bag 画面：底部消息窗原来固定印 `CLOSE BAG`；现在光标在道具上时印该道具的说明
   （最多 3 行、14px 行距、同一对颜色），光标在 CANCEL 行时仍旧 `CLOSE BAG`
   ——和 `PrintItemDescriptionOnMessageWindow` 的分支一致。

## 自测截图（`ours-bag-*.png`）

debug server：`give_item POTION/LEFTOVERS/REPEL/MASTER_BALL` → START → BAG：

| 帧 | 看到什么 |
|---|---|
| `ours-bag-1-potion` | 光标在 POTION：三行 "A spray-type wound medicine. / It restores the HP of one POKéMON / by 20 points." |
| `ours-bag-2-leftovers` | 光标在 LEFTOVERS：三行 "…gradually regains HP during battle." |
| `ours-bag-3-repel` | 光标在 REPEL：两行 "Prevents weak wild POKéMON from / appearing for 100 steps." |
| `ours-bag-4-cancel` | 光标在 CANCEL：`CLOSE BAG` |

## 电池

- `cargo test` **748 全绿**（app 578 + data 170；新增 `item_descriptions_are_the_decomps_own_text`：
  三条逐字节对照 + "没有哪条说明超过 3 行"的全表不变量）。
- visual oracle **十六场景全部 pass**（`bag_open` 那一场是空包、光标在 CANCEL ⇒ 仍印
  `CLOSE BAG`，逐像素不变）、校准 3/3；内容回归 11/11；playthrough m01–m05。

## 已知缺口（下一刀）

- [ ] **ROM 侧 oracle 帧**：oracle 的 `bag_open` savestate 是空包，看不到"有道具时"的原作帧；
      要覆盖得让 ROM 侧的 savestate 先拿到道具（现在 harness 只给本端口侧 `give_item`）。
- [ ] 商店（买/卖）与 PC 道具柜的画面还没印说明（原作那两处是别的窗口）。
- [ ] 说明里的 `{POKEBLOCK}` 之类 Emerald 遗留记号按原样保留（FRLG 里那几件道具用不到）。
- [ ] 长道具名的 `xN` 计数列会压在一起（原作同一列位置，未逐帧核过）。
