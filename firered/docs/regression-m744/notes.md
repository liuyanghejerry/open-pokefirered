# M744 — 背包"有没有地方"这一问，交回给背包

M743 的下一步第一条。语料里 38 条 `checkitemspace`、168 条 `finditem`、66 条
`giveitem`/`giveitem_msg` 之前都是"永远有地方"：`checkitemspace` 直接写
`VAR_RESULT = 1`，注释还写着"端口的背包没有容量模型"——可 `Bag::can_add` 从 M578 起
就一直是按原作写的（per-stack + per-pocket）。这一轮把这几条命令接上它。

## 一、原作

- `ScrCmd_checkitemspace`（src/scrcmd.c:482-489）：
  `gSpecialVar_Result = CheckBagHasSpace(VarGet(item), (u8)VarGet(quantity))`，
  两个参数都走 `VarGet`（字面 `ITEM_*` 原样透过，`VAR_*` 取值），宏的 `quantity`
  默认 1（asm/macros/event.inc:538-542）。
- `CheckBagHasSpace`（src/item.c:167-199）：同种道具的**那一摞**还有位置（`+n <= 999`）
  就算有；否则看这个口袋还有没有空槽。FR/LG 只看这一摞，不看别的摞（:186-191）。
- `finditem` = `Std_FindItem`（data/scripts/obtain_item.inc:104-120）：
  `checkitemspace` → `VAR_0x8007` → `EventScript_PickUpItem` 或
  `EventScript_NoRoomToPickUpItem`（"Too bad! The BAG is full…" 并清 `VAR_RESULT`）
  —— **没地方时球留在原地**，球自己的脚本读 `VAR_RESULT` 决定要不要给自己置旗标。
- `giveitem` = `Std_ObtainItem`（:10-25）：`additem` 的答案同时写进 `VAR_RESULT` 与
  `VAR_0x8007`；`EventScript_NoRoomForItem`（:70-72）**只清 `VAR_RESULT`**，
  提示语由调用者自己的 `…_NoRoomFor…` 分支负责。

## 二、这一轮改了什么

- `checkitemspace`：解析两个参数（`item_token` 管字面与 `VAR_*`），
  `VAR_RESULT = bag.can_add(item, qty)`。
- `finditem`：`VAR_RESULT` / `VAR_0x8007` 来自真正的 `bag.add`，没地方就不进包。
- `giveitem` / `giveitem_msg`：同样把 `additem` 的答案写进那两个变量（提示语那条路
  ——把 `EventScript_ObtainItemMessage` 整段交回语料——留在下一步，见第五节）。

前期直接用到这一问的地方：道馆 TM（`PewterCity_Gym` ITEM_TM39、`CeruleanCity`
ITEM_TM28、`CeladonCity_Gym` ITEM_TM19、`VermilionCity_Gym` ITEM_TM34）、
博物馆的琥珀、超级钓竿、SS 船票、`Route4` 的宝石…它们的 `goto_if_eq VAR_RESULT, FALSE`
分支现在才真的会走。

## 三、测试

- `checkitemspace_asks_the_bag`：998 + 1 还算有地方；到 999（`MAX_ITEM_QUANTITY`）
  就说不；再把 ITEMS 口袋的 42 个槽占满，一个新的堆就说没有，腾出一个槽又变回有。
- `finditem_leaves_a_full_pockets_item_behind`：口袋里 POTION 已经 999 时
  `finditem ITEM_POTION` 不改包、`VAR_RESULT`/`VAR_0x8007` 都是 0；腾出位置后
  `finditem ITEM_CARBOS` 进包且两个变量都是 1。

## 四、电池

app **1203** / data **305** / content 23/23 / playthrough 11/11。

## 五、下一步（按顺序）

1. **把 `giveitem`/`finditem` 的提示语交回语料**：`data/event_scripts.s` 的
   `gStdScripts` 十条闭包（38 个标签、33 条命令）只差 `bufferitemnameplural`、
   `checkitemtype`、`yesnobox` 三条命令；补上之后让执行器 `call`
   `EventScript_ObtainItemMessage`，"Obtained the X!"+号角+"put it in the … pocket"
   就是原作自己的脚本，`EventScript_NoRoomToPickUpItem` 也一样。
2. 音频 ADPCM（2–4 kHz 的 8 首提到 8 kHz+）。
3. Elite Four / Champion 的 mugshot。
