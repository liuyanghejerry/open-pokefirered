# M491 — 金币购买台的三档多选，与多选窗抽成共用件

两条线：M490 记的缺口（Game Corner 大厅的 `CoinsClerk` 仍是本端口的简化交互），
以及做它时发现的一个 **M490 的位置 bug**。

## 1. 抽出的共用件 `MultichoiceMenu`

M490 的多选窗代码原来长在 `PrizeMenu` 里，这轮抽成 `MultichoiceRow` / `MultichoiceMenu`：
窗口宽度 = 最宽一行的像素（`{CLEAR_TO}` 只向前推笔）→ `(width_px + 9) / 8 + 1` tile、
`GetMCWindowHeight(count)` 定高（3 档 6 tile、6 档 11 tile）、行在窗口 (8,2) 行距 14、
▶ 在窗口 x 0。`PrizeMenu` 与新的 `CoinCounter` 共用它。

**顺带修掉 M490 的一个 8px 偏**：`EXT_CTRL_CODE_CLEAR_TO` 的目标是
`打印起点 x (8) + 转义字节`（`widthHelper = *currentChar + printerTemplate.x`），
M490 写成 `max(8 + 正文宽, 列号)`，于是正文比列短时尾串会左偏 8px。
现在写的是 `8 + max(正文宽, 列号)`——兑奖台三张清单的价格列因此各右移 8px，
`docs/regression-m490/` 的截图已按新位置重拍。

## 2. 金币购买台（`…_EventScript_CoinsClerk`）

原作（`data/maps/CeladonCity_GameCorner/scripts.inc`）：

```
showmoneybox 0, 0        -> 金钱框 (1,1) 8x3 = (8,8) 64x24
showcoinsbox 0, 5        -> 金币框 (1,6) 8x3 = (8,48) 64x24
message …_Text_WelcomeBuySomeCoins / waitmessage
multichoice 13, 0, MULTICHOICE_GAME_CORNER_COIN_PURCHASE_COUNTER, FALSE
  0/1 -> BuyCoins:  goto_if_unset FLAG_GOT_COIN_CASE -> "Oh, I'm sorry.\nYou don't have a COIN CASE."
       checkcoins:  >= (MAX_COINS + 1) - 50/500 -> "Whoops!\nYour COIN CASE is full."
       checkmoney 1000/10000 -> FALSE -> "You can't afford the COINS."
       addcoins / removemoney / updatemoneybox / updatecoinsbox / playse SE_SHOP
       -> "Thank you.\nHere are your COINS!"
  2/127 -> ClerkDeclineBuy -> "No?\nPlease come play sometime!"
hidemoneybox / hidecoinsbox 0, 5
```

文案与档位：`gText_50Coins_1000` = "{FONT_SMALL} 50 COINS{CLEAR_TO 0x45}¥1,000"、
`gText_500Coins_10000` = "{FONT_SMALL}500 COINS{CLEAR_TO 0x40}¥10,000"、第三档 `gOtherText_Exit`
= "EXIT"；欢迎语分两页（`Welcome to ROCKET GAME CORNER!\p Do you need some game COINS?\n
Would you like to buy some?`），第二页留在窗上给多选当背景（`message` + `waitmessage`）。

本端口：新增 `CoinCounter`（`MultichoiceMenu` + 三阶段），删掉旧的
"¥1000 → 50 枚" 的 notice 交互；`update` 里 `Choose` 阶段先吃输入，其余走通常的对话机制，
收尾的 "Thank you."/"No?" 由既有的对话框印。

## 自测截图（`ours-coin-*.png`，9 张）

`set_money 12000` + `set_coins 200` + `give_item COIN_CASE`：

| 帧 | 看到什么 |
|---|---|
| `coin-1-welcome` | 第一页欢迎语（金钱框 ¥12000、金币框 200） |
| `coin-2-list` | 三档清单 (104,0) 112x48：" 50 COINS ¥1,000 / 500 COINS ¥10,000 / EXIT" |
| `coin-3-500-row` | 光标到第二档 |
| `coin-4-bought-500` | "Thank you.\nHere are your COINS!"，金钱 ¥2000、金币 700 |
| `coin-5-bought-50` | 同一台再买 50 枚 |
| `coin-6-list-full-case` | 金币 9990 时的清单 |
| `coin-7-case-full` | "Whoops!\nYour COIN CASE is full."（钱没动） |
| `coin-8-exit` | 光标到 EXIT |
| `coin-9-after-exit` | "No?\nPlease come play sometime!" 之后回到地图（两个框收起） |

## 电池

- `cargo test` **754 全绿**（app 580 + data 174）；`game_corner_coins_and_prizes` 前面补了
  金币购买台的整条驱动（欢迎语两页 → 三档清单 → 50 枚成交 → 买不起 500 枚 → 金币盒满 →
  EXIT 收摊）。
- 内容回归 **13/13**（新增 `game-corner-coin-counter`）。
- playthrough m01–m05、visual oracle 十六场景见 report.json。

## 简化与缺口

- 金币购买台的欢迎语在本端口是"两页对话 + 第二页留在屏上"，原作是 `message` +
  `waitmessage`（第一页印完按 A 续，第二页停在屏上）；观感一致，机制略简；
- 金币购买台/兑奖台的 `playse`、钱框的 `updatemoneybox` 渐变（金钱滚动）没做；
- 兑奖台遗留：`givemon` 之后的改名询问、队伍/盒子满的后续处理；
- 这三处（商店/PC/兑奖台/购买台）都**没有 ROM 侧 oracle 帧**。
