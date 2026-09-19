# M777 — 自行车店店员与玉虹茶女回语料；自行车改用 ROM 自己的 ITEM_BICYCLE

M776 把自行车兑换券交回语料之后，兑车那一步还留在手写分支里；同一批的还有玉虹公寓 1F
那位给茶的老太太（开道闸的 TEA）。这一轮两条脚本都接上，并且顺手修掉一处物品名偏差。

## 一、原作执行层（照抄用）

- 自行车店店员（`data/maps/CeruleanCity_BikeShop/scripts.inc:8-38`）：
  `goto_if_set FLAG_GOT_BICYCLE → AlreadyGotBicycle`；有券走
  `ExchangeBikeVoucher`（`msgbox OhBikeVoucherHereYouGo` → `msgreceiveditem` →
  `setflag FLAG_GOT_BICYCLE` → **`additem ITEM_BICYCLE`** → `removeitem
  ITEM_BIKE_VOUCHER` → `ThankYouComeAgain`）；没券则 `showmoneybox 0, 0` +
  `message WelcomeToBikeShop` + `waitmessage` + `multichoice 11, 0,
  MULTICHOICE_BIKE_SHOP, FALSE`，`switch VAR_RESULT` 三行（0 = 买、1/127 = 告辞）。
  价格那行**从来不看钱**——`TryPurchaseBicycle` 直接说"买不起"。
- 茶女（`data/maps/CeladonCity_Condominiums_1F/scripts.inc:3+`）：三道闸
  （`FLAG_TALKED_TO_TEA_LADY_AFTER_HOF`、`FLAG_SYS_GAME_CLEAR` 的菊花提示、
  `FLAG_GOT_TEA`）→ `msgbox TryThisDrinkInstead` → `setflag FLAG_GOT_TEA` →
  `giveitem ITEM_TEA` → FALSE 走 `EventScript_BagIsFull` →
  `msgbox NothingBeatsThirstLikeTea`。

## 二、端口改了什么

| 位置 | 之前 | 现在 |
|---|---|---|
| 自行车店店员（A 键分支） | 手写：有 `got_bike` 就念一句，有券就直接换车 | 先 `start_object_script`（语料），不成就回手写 |
| 茶女（A 键分支） | 手写：第一句 + 直接给茶 | 先走语料 |
| `set_flag` | — | `FLAG_GOT_BICYCLE` 同步 `got_bike` + 小写 `got_bicycle`；`FLAG_GOT_TEA` 同步 `got_tea` |
| **自行车物品名** | 端口自己发 `MACH_BIKE` | 改成 ROM 的 **`ITEM_BICYCLE`**（`src/data/items.h`）；手写兜底与相关测试一并改。`ITEM_MACH_BIKE`/`ITEM_ACRO_BIKE` 在 FRLG 的包里是 RS 遗留、本作从不发放，只有 `RegisteredItemHandleBikeSwap` 那个没用到的助手引用它们 |

## 三、机制笔记（测试里踩出来、值得留档）

1. **`message` + `waitmessage` 不是"等打完字"**：`ScrCmd_waitmessage` 等的是
   `IsFieldMessageBoxHidden`（src/scrcmd.c:1301-1305），而消息框自己的任务在
   `RunTextPrinters_CheckPrinter0Active()` 返回假那一帧才翻成 HIDDEN
   （src/field_message_box.c:44-48）。多页文本（`\p`）要**玩家按 A 翻页**，打印机才会
   继续、直到最后一页打完——所以自行车店的问候语要先翻过去，价格表才会出现。
   端口原来的 `ScriptWait::Printer` 语义是对的，本轮只是给它补了一条真按键用例。
2. **`multichoice` 的行是"标签 + `{CLEAR_TO}` 尾段"**：`MULTICHOICE_BIKE_SHOP` 的两行是
   `BICYCLE{CLEAR_TO 0x49}{FONT_SMALL}¥1,000,000` 与 `NO THANKS`，标签与价格分开存。
   新增测试用 `row_tails()`（`#[cfg(test)]`）读价格那一列。
3. 茶女的 `giveitem … goto_if_eq VAR_RESULT, FALSE, EventScript_BagIsFull` 走的是共用标签，
   抽取器已经把它收进语料（本轮的 `tea_opens_saffron_gates` 只验证正常分支）。

## 四、留着的差距

1. 手写兜底保留（与 M768-M776 同一政策）。
2. 茶女满包那条 `EventScript_BagIsFull` 分支没有专门用例（同一机制在 M776 的
   自行车券、M775 的钓竿上已各有一条满包用例）。
3. GAME CORNER 的代币兑换、Celadon 公寓 3F 的设计师（等 `HasAllKantoMons`）仍不在本轮。

## 五、电池

- `cargo test -p firered-app --lib`：**1220 passed / 0 failed / 5 ignored**（新增
  `the_bike_shop_shows_its_million_yen_row`）
- `cargo test -p firered-data --lib`：**306 passed**
- 内容回归：**29/29**
- 通流程回归：**11/11**
- 审计三件套：`extract_object_scripts --check` up to date、object scripts **1233 runnable**、
  gap 列表 **17** 条、校准 4/4
