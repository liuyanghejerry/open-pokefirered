# M726 — 果粉商人交还语料（果粉窗口 + `LISTMENU_BERRY_POWDER`）

华蓝 5 号的果粉商人是早期那批"被拒脚本"里的最后一个（前面是华蓝 4 号的树果人
与 1 号的徽章讲解员）。他一直是手写分阶段台词，卡在六个 special 上。

## 一、原作是什么

`src/berry_powder.c`：

```
sBerryPowderVendorWindowId = AddWindow(...(1, 1, 8, 3)...)      @ :113-126
    DrawStdFrameWithCustomTileAndPalette + gOtherText_Powder 在左上
    PrintBerryPowderAmount(..., 39, 12)  把果粉数打在右下（FONT_SMALL）
RemoveBerryPowderVendorMenu()                                     @ :128-134
PrintPlayerBerryPowderAmount()                                    @ :108-111
Script_HasEnoughBerryPowder()  → gSpecialVar_Result = 果粉 >= VAR_0x8004   @ :40-46
Script_TakeBerryPowder()       → 够就扣，返回 TRUE                @ :77-88
GetBerryPowder()               → gSaveBlock2Ptr->berryCrush.berryPowderAmount
                                 （加密存放）                     @ :90-93
```

果粉只能从 **Berry Crush**（Direct Corner 的无线小游戏）里来 —— 端口没有这项，
所以果粉恒为 0，这是它的真实状态；窗口照画（显示 0），任何兑换都会落到
`…_NotEnoughBerryPowder`。

脚本（`data/maps/CeruleanCity_House5/scripts.inc`）：

```
BerryPowderMan::
	goto_if_set FLAG_GOT_POWDER_JAR, …_AskToExchangePowder
	msgbox …_AnyInterestInBerries, MSGBOX_YESNO
	NO  → …_NoInterestInBerries
	NO POUCH → …_NoBerries（"How many BERRIES do you have? Not a one!"）
	setflag FLAG_GOT_POWDER_JAR / giveitem ITEM_POWDER_JAR / "DIRECT CORNER" 那段

…_AskToExchangePowder:: special DisplayBerryPowderVendorMenu
	msgbox …_HaveYouBroughtBerryPowder → …_ChooseExchangeItem
…_ChooseExchangeItem:: message …_ExchangeWithWhat / setvar VAR_0x8004,
	LISTMENU_BERRY_POWDER / special ListMenu / waitstate / switch（12 项）
…_ExchangePowderForItem:: msgbox YESNO → copyvar VAR_0x8004, VAR_0x8009（价格）
	specialvar VAR_RESULT, Script_HasEnoughBerryPowder → 不够 → …_NotEnoughBerryPowder
	giveitem VAR_0x8008 → special Script_TakeBerryPowder →
	special PrintPlayerBerryPowderAmount → 继续问或收场
```

列表标签（`sListMenuLabels[LISTMENU_BERRY_POWDER]`，field_specials.c:1308-1322）
是"名字 + `{CLEAR_TO}{FONT_SMALL}` 價格"的同一串，窗口在 (16, 1)、17x12 tile、
七行一屏。

## 二、这一轮做了什么

1. **数据**：
   - `list_menu` 加 `LISTMENU_BERRY_POWDER`（12 行标签、七行一屏、窗口 (16,1)
     17x12），并把"行数/窗口"抽成 `ListSpec`（徽章表是"宽度按最长行算"，果粉表
     是固定 17）；
   - `split_row`：把 `"ENERGYPOWDER{CLEAR_TO 0x74}{FONT_SMALL}50"` 拆成名字与
     价格两半（端口的打印器没有 `CLEAR_TO`，所以由绘制侧右对齐——和原作
     `PrintBerryPowderAmount` 的落点一致）；
   - `SaveState`/`FireRedApp` 加 `berry_powder`（原作的
     `berryCrush.berryPowderAmount`；原作加密存放，端口存明文，旧存档读 0）。
2. **端口**：五个 special（`DisplayBerryPowderVendorMenu`、
   `RemoveBerryPowderVendorMenu`、`PrintPlayerBerryPowderAmount`、
   `specialvar Script_HasEnoughBerryPowder`、`Script_TakeBerryPowder`）+ 果粉
   窗口的绘制（`draw_powder_window`，8x3 tile 在 (1,1)，"POWDER" 左上、数字
   右下）。
3. **删手写**：交互里的果粉商人分支、`ChoiceAction::BerryPowderMan`、
   `story_text` 里那两条（`HaveYouBroughtBerryPowder` / 无果袋）整段删掉；
   他改跑自己的脚本。
4. **抽取器**：`SPECIALS` 加五个名字 → 对象脚本 1223 → **1224 runnable**。
5. 顺手修 `verify_story_text.py` 自己那张期望表里的一处过时条件
   （`ViridianCity_Mart_EventScript_Clerk` 是 M717 改成读地图变量的，工具表还写
   着旧的 `parcel_delivered`）。

## 三、测试

- data：`the_powder_list_sits_beside_the_amount_window`（12 行 / 七行一屏 /
  (16,1) 17x12 / 首行与 EXIT）、`a_row_splits_into_its_name_and_its_price`；
- app：`berry_powder_man_lends_his_jar_once` 改成脚本节拍（NO → YES 无果袋被
  拆穿 → 有果袋拿 POWDER JAR（他的 `giveitem` + `setflag`）→ 之后开兑换表）；
  `berry_powder_vendor_sells_nothing_without_crush`：果粉窗口在、列表在、粉是
  0、选第一项后 YES 兑换被拒；
- special 审计表补五个名字。

## 四、电池

- `cargo test -p firered-app --lib`：**1175 通过**、0 失败、5 ignored。
- `cargo test -p firered-data --lib`：**293 通过**。
- content regression：**23/23**。
- playthrough：**11/11 pass**，469 战、8 次白屏
  （`/tmp/pt-m726/first-clear-progress.json`）。
- `extract_object_scripts.py --check` / `extract_texts.py --check` /
  `verify_story_text.py`（191 行、0 差异）一致。

## 五、还没做的（下一轮候选）

- 早期那批"被拒脚本"到此清空（PalletTown→Cerulean 范围内只剩 0 条）；
- 训练家战开场过渡（表已选段，本体还没画）；
- 双打的 `trainerslidein` 训练家立绘；
- `ListMenu` 其余 id（Silph / Trainer Tower 楼层）—— 机制已在，缺各自的标签表。
