# M489 — 商店的买/卖数量询问窗（`Task_BuyMenu` / `Task_SellMenu`）

M488 把数量询问窗做在 PC 道具柜上，这轮把同一套原作流程接到商店：买、卖都要先问
"要几个"，再走一句 "…Okay?" 的 YES/NO，最后才动货和钱。

## 原作流程与文案（`src/shop.c`、`src/item_menu.c`、`src/strings.c`）

**买**（`Task_BuyMenu` → `Task_BuyHowManyDialogueInit`）：

1. A 选中道具：钱不够 → `gText_YouDontHaveMoney` = **"You don't have enough money."**，
   够 → 清掉说明窗（`ClearWindowTilemap(5)`）、光标改成第 2 档颜色、
   `gText_Var1CertainlyHowMany` = **"{ITEM}? Certainly.\nHow many would you like?"**；
2. 询问窗（两个窗口）：窗口 1 细边框 (1,11) 13×2 = **(8,88) 104×16**，
   `gText_InBagVar1` = **"IN BAG:{FONT_SMALL} {STR_VAR_1}"**（数量按
   `STR_CONV_MODE_RIGHT_ALIGN` 右对齐三位，小字印在窗口 (0,2)）；窗口 3 常规边框
   (17,9) 12×4 = **(136,72) 96×32**，`Task_BuyHowManyDialogueInit` 把这一把的
   **总额** `¥` 印在窗口 (0x36,0xA) = (190,82)、`×nn`（`gText_TimesStrVar1`，小字、
   两位前导零）印在窗口 (2,0xA) = (138,82)；
3. 上限 `maxQuantity = GetMoney() / ItemId_GetPrice(itemId)`，**封顶 99**；上限为 1
   时不挂滚动箭头；
4. A → `gText_Var1AndYouWantedVar2` = **"{ITEM}, and you want {N}.\nThat will be ¥{T}. Okay?"**
   + YES/NO（`sShopBuyMenuYesNoWindowTemplate` = (21,9) 6×4 = **(168,72) 48×32**，正好压在原
   数量框那格）；NO → 退回数量步；YES → `BuyMenuTryMakePurchase` → `AddBagItem` 成功
   → `gText_HereYouGoThankYou` = **"Here you are!\nThank you!"**、失败
   → `gText_NoMoreRoomForThis` = **"You have no more room for this\nitem."**；
   收到 `Task_ReturnToItemListAfterItemPurchase`：**A/B 才回到列表**。

**卖**（FRLG 走的是背包菜单：`Task_ItemContext_Sell` → `Task_SelectQuantityToSell`
→ `Task_PrintSaleConfirmationText` → `Task_SellItem_Yes` → `Task_WaitPressAB_AfterSell`）：

1. `gText_HowManyWouldYouLikeToSell` = **"{ITEM}?\nHow many would you like to sell?"**，
   数量框是背包窗口 0（`sWindowTemplates[1]` = (17,9) 12×4，与买同一格），
   "×01"（`STR_CONV_MODE_LEADING_ZEROS`，两位）印在窗口 (4,0xA)、这一把**能卖的钱**
   印在 (0x38,0xA)；数量上限是栈大小、`if (data[2] > 99) data[2] = 99`；
2. A → `gText_ICanPayThisMuch_WouldThatBeOkay` = **"I can pay ¥{N}.\nWould that be okay?"**
   + YES/NO（`sWindowTemplates[4]` = (21,9) 6×4）；
3. YES → `gText_TurnedOverItemsWorthYen` = **"Turned over the {ITEM}(s)\nworth ¥{N}."**
   （单价先除 2 再乘数量），再等 A/B；
4. 价格 0 的道具（HM）在背包侧就有 `gText_OhNoICantBuyThat` = "{ITEM}? Oh, no.\nI can't buy that."

**数量键**（`src/menu_helpers.c:169` `AdjustQuantityAccordingToDPadInput`）：上 +1
（超上限回 1）、下 −1（≤0 回上限）、右 +10（夹上限）、左 −10（夹 1）。
**Game Corner 兑奖台不走这条**（`CeladonCity_GameCorner_PrizeRoom_EventScript_ConfirmPrizeMon`
是多选一 + 一次 `MSGBOX_YESNO`），所以金币屋保持原样。

## 本端口的实现

- `ShopMenu` 新增 `prompt: Option<ShopPrompt>`（道具 / 数量 / 上限 / 单价 / 买卖侧 /
  是否在 "…Okay?" 步 / YES 游标）与 `await_ack`（收据挂起：A/B 才回列表）。
- `adjust_quantity(qty, max, dir)` 提成自由函数（PC 柜那条窗口也改用它，去掉了四处内联）。
- 买：A → 钱不够印原文 → 够则按 `money / price`（封顶 99）开询问窗；A → confirm；
  A(YES) → 扣钱、入包、印 "Here you are!"；A/B → 列表。
- 卖：A → 按栈大小（封顶 99）开询问窗；A → confirm；A(YES) → 出货、加钱（单价已是半价）、
  印 "Turned over the …"；A/B → 列表。金币屋不接询问窗（多选流程另做）。
- 绘制照窗口表：说明窗在对话期间**不画**（原作 `ClearWindowTilemap(5)`），
  对话走消息窗 (16,120) 208×32 两行 14px；数量框 (136,72) 96×32 + 买侧 "IN BAG:"
  细框 (8,88) 104×16；YES/NO 用既有的 `draw_yes_no_window`（正好就是 (168,72) 48×32）。
- 调试口暴露 `shop.prompt`（item/qty/max/confirm/yes）与 `shop.await_ack`，内容回归据此断言。

## 自测截图（`ours-shop-*.png`，12 张）

debug server：`warp ViridianCity_Mart 2,4` → `set_money 5000` → 面对店员按 A：

| 帧 | 看到什么 |
|---|---|
| `shop-0-list` | 列表 + 金钱框 ¥5000 + BUY/SELL + 消息窗里的欢迎语 |
| `shop-1-how-many` | "{ITEM}? Certainly.\nHow many would you like?" + "IN BAG:   0" + "×01 ¥200" |
| `shop-2-how-many-ceiling` | 下键把 1 绕到上限：**×25 ¥5000**（5000/200） |
| `shop-3-how-many-plus10` | 右键 +10（已在上限，夹住不变） |
| `shop-4-okay-yesno` | "{ITEM}, and you want 25.\nThat will be ¥5000. Okay?" + (168,72) 的 YES/NO |
| `shop-5-okay-no` | 下键把游标移到 NO |
| `shop-6-okay-yesno-again` | 再按 A 又摆回 YES |
| `shop-7-receipt` | 买下："Here you are!\nThank you!"（等 A/B） |
| `shop-8-sell-list` | 右键切 SELL（卖价是半价：POTION 150 / POKé BALL 100），金钱框 ¥0 |
| `shop-9-sell-how-many` | "POTION?\nHow many would you like to sell?" + "×01 ¥150" |
| `shop-10-sell-pay` | "I can pay ¥300.\nWould that be okay?"（右键把 1 → 2） |
| `shop-11-sell-receipt` | "Turned over the POTION(s)\nworth ¥300."，金钱框回 ¥300 |

## 电池

- `cargo test` **753 全绿**（app 580 + data 173，4 ignored；`--features debug-server`
  时 app 581）。新增 `mart_quantity_dialogue_rules`（四条方向键规则、上限随钱变、
  99 封顶、B 退出、NO 退回、YES 按数量成交）；改 `mart_buying_works` /
  `mart_selling_works` / `trainer_tower_lobby_mart_and_receptionist` 到新交互。
- 内容回归 **11/11**（`mart-buy-potion-and-insufficient-funds` 全程改走真实按键：
  A → 询问 → 下键绕到 10 → 上键回 1 → A → A(YES) → 收据 → A → 断钱后再 A 只出
  "You don't have enough money." 且**不开询问窗**）。
- playthrough m01–m05 全过；visual oracle 十六场景见 report.json。

## 简化与缺口

- Game Corner 兑奖台仍是本端口的占位交互（直接成交），原作是 `multichoice` + `MSGBOX_YESNO`；
- 买卖的收据都是"按 A/B 回列表"，原作买侧还多一步 `Task_ReturnToItemListAfterItemPurchase`
  的音效与 `DebugFunc_PrintPurchaseDetails`（空函数）；
- 背包没有 99 上限，所以 `gText_NoMoreRoomForThis`（"no more room"）这条分支本端口
  不会触发，记档；
- 商店进入时的 "Welcome!" 是本端口自己的欢迎语（原作买菜单一进来就印第一件道具的说明），
  M484 起就记着这条简化；
- 商店的 BUY/SELL 标签、滚动箭头、道具图标仍是引擎画法；该页面**没有 ROM 侧 oracle 帧**。
