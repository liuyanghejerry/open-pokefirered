# M484 — 商店改成原作布局（列表 + 金钱框 + 说明窗 + 图标），并修掉一个道具名数据 bug

两条线：M481 记的"商店/PC 道具柜的图标与说明"；以及在改商店时撞出来的一个真数据 bug。

## 1. 数据 bug：20 件道具在两张表里名字不一致

`assets/items.json`（道具表）原来用 **ROM 显示名**当键（`gen_items_json.py` 的
`rom_name(english)`：`PARLYZ HEAL`、`THUNDERSTONE`、`OAK'S PARCEL`、`{POKEBLOCK} CASE`…），
而引擎自己的道具名来自 **decomp 常量**（`ITEM_PARALYZE_HEAL` → `PARALYZE_HEAL`，
地图道具球/商店库存/初始背包/全部测试都用这套）。于是这 20 件道具查表全部落空：

- 商店里显示成价格 **¥0**、买下来入包的是一个"幽灵名"道具；
- 没有回血量/治愈状态/招式/说明/图标（`heal`/`cures`/`teach`/`description`/`icon` 全空）。

修法：

1. `gen_items_json.py` 的 `name` 改用常量拼法，ROM 自己的显示串新增 `display` 字段；
   效果字段（`heal`/`cures`/`ball_bonus`/`teach`）**不再靠上一版继承**，直接从 decomp 表
   重新推导（顺带修回在改名过程中丢掉的 `PARALYZE_HEAL.cures`），`teach` 照
   `battle_moves.h` 归一化（`FOCUSPUNCH` → `FOCUS_PUNCH`）。
2. `ItemDb::get` 增加下划线/大小写无关的兜底匹配（引擎里两种拼法都有人用），
   `ItemDb::display_name` 返回 ROM 的显示串。
3. 屏幕改用显示名：bag 列表行、商店列表行、商店的 "Bought X!"。

## 2. 商店改成原作的 buy menu 布局

原作的窗口几何（`sShopBuyMenuWindowTemplatesNormal`）与绘制：

| 窗口 | 位置 | 内容 |
|---|---|---|
| 0 | (1,1) 8×3 = (8,8) 64×24 | 金钱框（`PrintMoneyAmountInMoneyBoxWithBorder`） |
| 4 | (11,1) 17×12 = (88,8) 136×96 | 道具列表，7 行 14px，价格用 FONT_SMALL 右对齐在窗口 x 0x69（`BuyMenuPrintPriceInList`） |
| 5 | (5,14) 25×6 = (40,112) 200×48 | 说明窗：文本在窗口 (0,3) = (40,115)，行距 15px（letterSpacing 2 / lineSpacing 1） |

加上 `CreateItemMenuIcon` 的图标槽 (8,124)（M481 那套），以及"光标一动就重印说明"
（`BuyMenuPrintItemDescriptionAndShowItemIcon` 每次移动光标都跑）——所以欢迎语/提示语
在移动光标时清掉、改印说明；有提示语时说明窗让位给提示（原作那是窗口 2）。

BUY/SELL 标记挪到金钱框下面（原作的标签是引擎还没抽的 BG 美术，如实记缺口）。

## 自测截图（`ours-shop-*.png`）

debug server：`warp ViridianCity_Mart 2,4` → `set_money 5000` → 面对店员按 A：

| 帧 | 看到什么 |
|---|---|
| `ours-shop-1-browse` | 金钱框 ¥5000、BUY/SELL、列表（POKé BALL/POTION/ANTIDOTE/PARLYZ HEAL，价格 200/300/100/**200**）、说明窗里是欢迎语 |
| `ours-shop-2-second` | 光标到 POTION，说明窗改印 POTION 的说明 |
| `ours-shop-3-third` | 光标到 ANTIDOTE：说明 + 左侧**道具图标**（(8,124)） |
| `ours-shop-4-prompt` | 买下后提示语占据说明窗（"BOUGHT ANTIDOTE!"） |

修前修后对照：`PARLYZ HEAL` 那一行从 `¥ 0` 变成 `¥ 200`。

## 电池

- `cargo test` **751 全绿**（app 579 + data 172；新增
  `item_names_are_the_constants_and_display_is_the_roms`）。
- visual oracle **十六场景全部 pass**、校准 3/3；内容回归 11/11；playthrough m01–m05。

## 已知缺口（下一刀）

- [ ] PC 道具柜（`item_pc.c`）还没接图标/说明。
- [ ] 商店的 BUY/SELL 标签、道具数量、滚动箭头仍是引擎画法（原作是 BG 美术 + 窗口）。
- [ ] 商店没有 ROM 侧 oracle 帧（16 场景里没有商店；harness 能给本端口 `give_item`，
      ROM 侧要真买）。
- [ ] `learn_move.c` 的专用整屏界面（M482 遗留）：本轮先把它的 BG 抽了出来
      （`convert.py::extract_learn_move` → `assets/learn_move/`：32 个 8×8 tile + 调色板
      + 32×32 tilemap），界面本身留到下一刀。
