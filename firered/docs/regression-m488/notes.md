# M488 — PC 道具柜的数量询问窗口

M487 把 PC 道具柜拆成 WITHDRAW / DEPOSIT 两条流程时整栈搬运（原作会问数量）。
这轮补上原作的询问窗口。

## 原作

`src/item_pc.c`：

- **单个**道具（`ItemPc_GetItemQuantityBySlotId(data[1]) == 1`）→ 直接搬运（`ItemPc_DoWithdraw`）；
- **一叠**→ `ItemPc_WithdrawMultipleInitWindow`：子窗口 (6,15) 16×4 = **(48,120) 128×32**
  印 `gText_WithdrawHowMany`（"Withdraw how many\n{STR_VAR_1}(s)?"，文本在窗口 (0,2) = (48,122)）；
  数量框是窗口 3 (24,15) 5×4 = **(192,120) 40×32**，把小字放它的 (8,10) = **(200,130)**，
  内容是 `gText_TimesStrVar1` 的 **3 位前导零** 形式（"x001"）。
- 输入 `AdjustQuantityAccordingToDPadInput(&qty, max)`（`src/menu_helpers.c:169`）：
  **上 +1**（超过上限回 1）、**下 −1**（≤0 回上限）、**右 +10**（夹到上限）、**左 −10**（夹到 1）；
  A 确认（`ItemPc_DoWithdraw`，`AddBagItem`），B 取消回列表。
- 存物侧同理，文本是 `gText_DepositHowManyStrVars1`（"Deposit how many\n{STR_VAR_1}(s)?"）。
- 顺带：`Task_ItemPcGive` 在**队伍为空**时印 `gText_ThereIsNoPokemon`（"There is no\nPOKéMON."）。

## 本端口

1. `PcMenu.quantity: Option<(String, u8, u8)>`（道具、栈大小、已选数量）。
2. 取物/存物页：A 选中时**栈 ≤ 1 直接搬**，否则弹询问窗；询问窗吃 D-pad
   （上/下/左/右按上面的规则）与 A/B。
3. 绘制照原作的窗口几何：提示窗 (48,120) 128×32（两行："Withdraw/Deposit how many"、
   "{ITEM}(s)?"）、数量框 (192,120) 40×32（"x{:03}" 于 (200,130)）。
4. GIVE 空队伍 → "There is no\nPOKéMON."（不再进队伍页）。

测试 `pokemon_center_pc_storage` 扩了询问窗路径：存 3 个时按 **右**（+10 夹到栈大小 3）
再 A；取 3 个时按 **下**（1 → 回上限 3）再 A。

## 自测截图（`ours-pc-*.png`）

debug server：`warp ViridianCity_PokemonCenter_1F 12,8` → 柜台 PC → ITEM STORAGE：

| 帧 | 看到什么 |
|---|---|
| `ours-pc-3b-deposit-prompt` | "Deposit how many / POTION(s)?" + x001 |
| `ours-pc-3c-deposit-quantity` | 按右之后：x003（+10 夹到栈大小） |
| `ours-pc-5b-withdraw-prompt` | "Withdraw how many / POTION(s)?" + x001（背后是 PC 的 POTION x3） |

## 电池

- `cargo test` **752 全绿**（app 579 + data 173）。
- visual oracle **十六场景全部 pass**、校准 3/3；内容回归 11/11；playthrough m01–m05。

## 已知缺口（下一刀）

- [ ] 询问窗的滚动小箭头（`ItemPc_PlaceWithdrawQuantityScrollIndicatorArrows`）没画；
      按住方向键的重复加速（`JOY_REPT`）本端口是逐帧单次。
- [ ] 商店的买/卖也可以接同一个询问窗（原作 `ItemMenu_GetItemQuantity`）；
      该页面仍没有 ROM 侧 oracle 帧。
- [ ] bag 列表行首是否带图标未核（M481 遗留）。
