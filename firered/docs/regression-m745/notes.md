# M745 — 捡道具/给道具的那几行，交回原作自己的脚本

M744 把"有没有地方"接回背包之后，剩下的是**话**：`giveitem`/`finditem` 是
`setorcopyvar VAR_0x8000/1` + `callstd STD_OBTAIN_ITEM` / `STD_FIND_ITEM`
（asm/macros/event.inc:1787-1799），而这些 std 脚本（data/scripts/obtain_item.inc）
就在语料里 —— 只要把它们编进调用者的表里，执行器就能直接跑原作的
"找到/得到 X"、号角、"放进 … 口袋"以及没地方时的那两行。

这一轮把这条链打通，前期 20 个道具球（常磐森林、月见山、2/4/24/25 号道路）和
教学战的奖励、果粉商人的罐子都换成原作自己的台词。

## 一、原作这条链

```
道具球脚本:  finditem ITEM_X
             = setorcopyvar VAR_0x8000, ITEM_X
               setorcopyvar VAR_0x8001, 1
               callstd STD_FIND_ITEM
Std_FindItem (obtain_item.inc:104-120):
    lock / faceplayer / waitse
    copyvar VAR_0x8004/0x8005 ← item/amount
    checkitemspace VAR_0x8000, VAR_0x8001 → VAR_0x8007
    bufferitemname STR_VAR_2, VAR_0x8000
    checkitemtype VAR_0x8000                      → 口袋号
    call EventScript_BufferPocketNameTryFanfare   → switch 口袋号：
        bufferstdstring STR_VAR_3, STDSTRING_*_POCKET + playfanfare MUS_LEVEL_UP
    if VAR_0x8007 == TRUE  → EventScript_PickUpItem
    if VAR_0x8007 == FALSE → EventScript_NoRoomToPickUpItem
    release / return
EventScript_PickUpItem (:122-133):
    removeobject VAR_LAST_TALKED
    additem VAR_0x8004, VAR_0x8005
    specialvar VAR_RESULT, BufferTMHMMoveName   → 是 TM/HM 吗
    if TRUE  → EventScript_FoundTMHM   "found a TM09! It contains …"
    if FALSE → EventScript_FoundItem   "RED found one POTION!"   (Text_FoundOneItem)
    waitfanfare / waitmessage / msgbox Text_PutItemAway
EventScript_NoRoomToPickUpItem (:142-146):
    msgbox Text_ObtainedTheX
    msgbox Text_TooBadBagFull     "Too bad! The BAG is full…"
    setvar VAR_RESULT, FALSE
```

`giveitem` 那条同源（`Std_ObtainItem` → `EventScript_ObtainItemMessage`）：成功时
`message Text_ObtainedTheX` + 号角 + `waitmessage` + `msgbox Text_PutItemAway` +
`setvar VAR_RESULT, 1`；没地方只清 `VAR_RESULT`，提示语由调用者的分支负责。

`giveitem_msg` **不是**这条路：它是 `additem` + `msgreceiveditem`
（asm/macros/event.inc:1819-1822），端口原来的处理方式保持不变。

## 二、这一轮改了什么

- 执行器补三条原作命令/回调：
  - `bufferitemnameplural STR_VAR_n, item, qty`（src/scrcmd.c:1637-1658）：道具名，
    只有 POKé BALL 两枚以上加 "S"、树果两枚以上把末字母换成 "IES"，**不印数量**。
    顺带把 `putitemaway` 用的 `fill_put_away_buffers` 也换成这条规则（原来写的是
    "3 POTIONS" 那种带数量的形式，不是 FRLG 的）。
  - `checkitemtype item`（:500-506）：`VAR_RESULT = ItemId_GetPocket(item)`，
    口袋号 1..5（include/constants/global.h:50-54），`POCKET_*` 也进了 `token_value`。
  - `specialvar VAR_RESULT, BufferTMHMMoveName`（src/field_specials.c:2056-2066）：
    TM/HM 把自己的招式名写进 `gStringVar1`（`{STR_VAR_1}`）并回 TRUE。
- 抽取器（`extract_object_scripts.py`）：`giveitem` → `Std_ObtainItem`、
  `finditem` → `Std_FindItem` 也进"控制流目标"（和 `call`/`goto` 一样），于是
  **每个调用者的表里都带着这条 std 闭包**；`bufferitemnameplural`/`checkitemtype`
  进支持集（142 条），`BufferTMHMMoveName` 进 special 表。
- 执行器：`giveitem`/`finditem` 只做宏自己的两件事 —— 写 `VAR_0x8000`/`VAR_0x8001`
  并把 std 标号压进 `run.frames`（`callstd` 的等价物）—— 之后的一切都是语料的。

## 三、测试

- 新增 `finditem_runs_the_roms_own_pickup_scene`：完整驱动一次捡取，断言出现
  `"RED found one CARBOS!"` 与 `"…put the CARBOS…"`；口袋满时断言
  `"Too bad!"`、包里没变、`VAR_RESULT` 为假。
- 三个既有用例改成"驱动完整场景"（号角的等待是 `delay`，光按键不够）：
  果粉商人的罐子、常磐教学战的奖励、以及 M744 那条 finditem 用例。
- 道具球用例（`item_ball_pickup_persists`）不动即过：捡取仍然落在包里、球仍然消失。

## 四、电池

app **1203** / data **305** / content 23/23 / playthrough 11/11；审计：
`extract_object_scripts --check` 通过、`early-game scripts: none missing`、
`story_text rows 0 problems`、`--calibrate` 4/4。

## 五、下一步（按顺序）

1. `finditem` 走的 `removeobject VAR_LAST_TALKED` 之后的球体消失路径：现在靠对象的
   旗标（`FLAG_HIDE_*`）在重进地图时结算，`removeobject` 当场把它从场上撤掉这件事
   可以对着 `std_finditem` 再核一遍。
2. 音频 ADPCM（2–4 kHz 的 8 首提到 8 kHz+）。
3. Elite Four / Champion 的 mugshot。
