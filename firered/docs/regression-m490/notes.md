# M490 — 金币屋兑奖台的三张多选清单（`CeladonCity_GameCorner_PrizeRoom`）

M489 记的缺口：兑奖台原先是本端口自己的"金币商店"（一张合并的列表、直接成交）。
原作那里是**三个店员、三张 `multichoice` 清单、一次 YES/NO**，这轮照它重做。

## 原作（`data/maps/CeladonCity_GameCorner_PrizeRoom/scripts.inc` + `src/script_menu.c`）

```
lock / faceplayer
goto_if_unset FLAG_GOT_COIN_CASE, …_NeedCoinCase      -> "A COIN CASE is required…"
showcoinsbox 0, 0                                     -> (1,1) 8x3 = (8,8) 64x24 的金币框
msgbox …_Text_WeExchangeCoinsForPrizes                -> "We exchange your COINS for prizes."
message …_Text_WhichPrize / waitmessage
multichoice 11, 0 (怪兽、TM) / 10, 0 (道具), FALSE      -> 五档 + NO THANKS
switch VAR_RESULT -> 每档 setvar VAR_TEMP_1/2
  msgbox …_Text_YouWantPrize, MSGBOX_YESNO            -> "So, you want the {PRIZE}?"
  （TM 那侧是 …_Text_YouWantTM = "Okay, a TM of {MOVE}\nis what you want?"）
  checkcoins -> 不够: …_Text_NeedMoreCoins "Sorry, you'll need more COINS\nthan that."
  removecoins VAR_TEMP_2 / updatecoinsbox / giveitem / givemon
hidecoinsbox 0, 0
```

三张清单（`sMultichoiceList_GameCorner*`，票价是脚本里的 `VAR_TEMP_2`）：

| 店员 | 左 | 行（文案照 `strings.c`，`{CLEAR_TO}` 分列 + 小字价格） |
|---|---|---|
| `…_PrizeClerkMons` (4,2) | 11 | `ABRA{CLEAR_TO 0x55} 180 COINS`、CLEFAIRY 500、`DRATINI{CLEAR_TO 0x4B} 2,800`、SCYTHER 5,500、PORYGON 9,999 |
| `…_PrizeClerkTMs` (6,2) | 11 | `TM13{CLEAR_TO 0x48}4,000 COINS`、TM23 3,500、TM24 4,000、TM30 4,500、TM35 4,000 |
| `…_PrizeClerkItems` (2,2) | 10 | `SMOKE BALL{CLEAR_TO 0x5A}800 COINS`、`MIRACLE SEED/CHARCOAL/MYSTIC WATER{CLEAR_TO 0x50}1,000`、YELLOW FLUTE 1,600 |

窗口几何（`DrawVerticalMultichoiceMenu`）：宽度 = 最宽一行的像素（`{CLEAR_TO}` 之前的
正文字宽取 max，再加小字尾宽）→ `(w + 9) / 8 + 1` 个 tile，`left + width > 28` 时左移贴边；
六档高 11 tile；行在窗口的 (8,2)、行距 14；光标 ▶ 在窗口自身的 x 0（`Menu_InitCursor` 的
left=0）。`EXT_CTRL_CODE_CLEAR_TO` 只**向前**推笔（`if (width > 0)`），所以正文比列还宽的
行会直接顶着价格印——本端口照做。

**怪兽的等级**（FireRed 分支的 `givemon VAR_TEMP_1, n`）：ABRA 9 / CLEFAIRY 8 / DRATINI 18 /
SCYTHER 25 / PORYGON 26。`givemon` 之后是 `…_Text_ReceivedMon`（"{PLAYER} obtained\nthe {MON}!"）
再问一次 `Text_GiveNicknameToThisMon`（MSGBOX_YESNO），本端口不接改名那步（记缺口）。

## 本轮改了什么

1. **抽取器**（`firered/tools/firered-asset-converter/convert.py::extract_prizes`）重写：
   先把脚本按 `.ifdef FIRERED` / `.ifdef LEAFGREEN` 归约成 FireRed 分支（`_firered_lines`），
   再按 `VAR_TEMP_1` 的名字分类 —— `SPECIES_*` 进 `mons`（等级从同名的 `…_Give<X>` 块里的
   `givemon` 取）、`ITEM_TM*` 进 `tms`、其余 `ITEM_*` 进 `items`。于是
   **LeafGreen 专有的 PINSIR 不再混进表里**（旧版正则把两版的对子都收了），
   怪兽也终于带上等级。
2. **数据**：`assets/prizes.json` 变成 `{mons: {SPECIES: {coins, level}}, tms: {...}, items: {...}}`；
   `firered-data::prizes` 加 `PrizeMon`（coins + level）与三张表，并加测试
   `prize_room_lists_are_the_firered_ones`（五只怪的价格与等级、五张 TM、五件道具）。
3. **引擎**：删掉 `ShopMenu` 的金币分支（`coin` / `coin_prices` / `mons` 三个字段与
   `new_coin`），新增 `PrizeMenu`（`PrizeKind::{Mons,Tms,Items}` + 四阶段
   `Greeting/Choose/Confirm/Result`）：
   - 金币框照 `ShowCoinsWindow(coins, 0, 0)` 画在 (8,8) 64x24，第二行是右对齐的小字 "{N} COINS"；
   - `Choose` 阶段自己吃输入（上下走档、A 选定、B / NO THANKS 结束），其余阶段走通常的
     对话机制（`Dialogue` + `pending_choice = ChoiceAction::PrizeConfirm`）；
   - 消息文案照原作（"We exchange your COINS for prizes." → "Which prize would you like?" →
     "So, you want the …?" / "Okay, a TM of …is what you want?" → "Sorry, you'll need more
     COINS than that." / "{PLAYER} obtained …!"）；
   - 缺 COIN CASE 时照 `goto_if_unset FLAG_GOT_COIN_CASE` 拒绝（本端口没有那个 flag，
     用"背包里有 COIN CASE"代替，记档）。
4. **调试口**：新增 `set_coins` 命令与 `prize`（kind / rows / cursor / stage）快照。

## 自测截图（`ours-prize-*.png`，11 张）

`set_name RED` + `give_item COIN_CASE` + `set_coins 6000`，三个店员各走一遍：

| 帧 | 看到什么 |
|---|---|
| `prize-0-need-case` | 没 COIN CASE 时的 "A COIN CASE is required…" |
| `prize-1-mons-list` | 怪兽清单（(72,0) 起、六行）+ 左上角金币框 6000 |
| `prize-2-mons-dratini` | 光标到第二档（DRATINI） |
| `prize-3-mons-confirm` | "So, you want the ABRA?" + (168,72) 的 YES/NO |
| `prize-4-mons-obtained` | "RED obtained the ABRA!"，金币框 5820（-180） |
| `prize-5-tms-list` | TM 清单（TM13 4,000 COINS …） |
| `prize-6-tms-confirm` | "Okay, a TM of ICE BEAM\nis what you want?" + YES/NO |
| `prize-7-tms-obtained` | "RED obtained TM13!"，金币框 2000 |
| `prize-8-items-list` | 道具清单（SMOKE BALL 800 COINS …） |
| `prize-9-items-no-thanks` | 光标压在第 6 行 NO THANKS 上 |
| `prize-10-no-thanks-out` | NO THANKS 之后金币框收起、回到地图 |

## 电池

- `cargo test` **754 全绿**（app 580 + data 174）；`game_corner_coins_and_prizes` 整条重写
  （三张清单的行与价、缺 CASE 被拒、ABRA 的 180 金币与 9 级、NO 不花钱、TM 的提示语带招式名）。
- 内容回归 **12/12**（新增 `game-corner-prize-counters`：全程真实按键，断言三张清单的行、
  光标上下、YES 成交的金钱与队伍、B 当作 NO）。
- playthrough m01–m05、visual oracle 十六场景见 report.json。

## 简化与缺口

- `givemon` 之后的 `Text_GiveNicknameToThisMon`（要不要给怪兽起名）没接；
- 队伍满/盒子满的分支（`…_PartyFull` / `Text_NoMoreRoomForPokemon`）本端口没有盒子系统，
  照原文打印后退出；
- 金币购买台（Game Corner 大厅的 `CoinsClerk`）仍是本端口的简化交互（原作的
  `MULTICHOICE_GAME_CORNER_COIN_PURCHASE_COUNTER` 是 50 枚/500 枚/EXIT 三档）；
- 该页面**没有 ROM 侧 oracle 帧**（要真玩到 Celadon 才能到兑奖台）。
