# M534 — 背包容量模型（`gBagPockets` / `AddBagItem`）

M531–M533 的 notes 里反复出现的"背包容量类台词卡住（端口没有容量模型）"这轮做掉：
五只口袋按原作的槽位数与 999 上限判定，取道具时按 `checkitemspace` / `AddBagItem`
的规则放行或拒绝，并接上那批 `…_NoRoomFor*` 台词。台词表 **158 → 178 行**
（`scripts/verify_story_text.py` 逐字节校验 **0 diff**、注错校准 **3/3**）。

## 一、容量表与行号

| 口袋 | 槽位数 | 依据 |
|---|---|---|
| ITEMS | **42** | `BAG_ITEMS_COUNT`，**include/constants/global.h:36**（数组在 include/global.h:778 `bagPocket_Items[BAG_ITEMS_COUNT]`） |
| KEY ITEMS | **30** | `BAG_KEYITEMS_COUNT`，**global.h:37** |
| POKé BALLS | **13** | `BAG_POKEBALLS_COUNT`，**global.h:38** |
| TM/HM（TM CASE） | **58** | `BAG_TMHM_COUNT`，**global.h:39** |
| BERRIES（BERRY POUCH） | **43** | `BAG_BERRIES_COUNT`，**global.h:40** |
| PC 道具箱 | **30** | `PC_ITEMS_COUNT`，**global.h:35**（`pcItems[PC_ITEMS_COUNT]`，include/global.h:777） |

每格数量上限 **999**：`quantity + count <= 999`（**src/item.c:184**、**:218**，
PC 侧 **:396**）。

规则（逐条）：

- `BagPocketGetFirstEmptySlot`（**src/item.c:86-98**）：口袋按槽位找第一个空位。
- `CheckBagHasSpace`（**:167-199**）：已有这一格 → `quantity + count <= 999` 才收；
  否则要有一个空槽。FR/LG **只认一摞**（**:186-189** 的注释写明 RS/Emerald 会在
  多摞之间凑数，FRLG 不会）。
- `AddBagItem`（**:201-263**）：同上；另外两条**随行规则**——往 TM/HM 口袋放东西
  时若没有 TM CASE 就先把 TM CASE 塞进 KEY ITEMS（**:233-240**，KEY ITEMS 没空位
  则整个 add 失败），往树果口袋放东西时同理带上 BERRY POUCH 并
  `FlagSet(FLAG_SYS_GOT_BERRY_POUCH)`（**:241-251**，端口的树果袋就是这件道具）。
- `RemoveBagItem`（**:265-292**）：数量归零时清空该槽。
- PC：`AddPCItem`（**:385-414**）同样的 999 规则 + 30 槽；`RemovePCItem`
  （**:416**）、`CountItemsInPC`（**:353-365**）。
- 脚本侧的判定是 `checkitemspace ITEM_x` → `VAR_RESULT` FALSE 时跳到自己的
  `…_NoRoomFor<Item>`；共享的那条是 `EventScript_BagIsFull`
  （**data/scripts/bag_full.inc:1-5**）→ `Text_TooBadBagFull`
  （**data/text/obtain_item.inc:14-16**，"Too bad!\nThe BAG is full…"）。

## 二、数据结构改动（`crates/firered-data/src/items.rs`）

原来是"名字 → u8 数量"的裸列表，没有口袋概念；现在：

- 计数从 `u8` 变 **`u16`**（原作允许到 999）。
- 新增 `BagKind { Field, Pc }`（PC 道具箱是**一张 30 槽的平表**，不按口袋分），
  `#[serde(default)]` → 老存档（没有 `kind`、计数是 u8）照旧读得进来，见
  `the_pc_box_has_thirty_slots_and_old_saves_still_load` 里的老 JSON 用例。
- 常量 `BAG_ITEMS_COUNT` / `BAG_KEYITEMS_COUNT` / `BAG_POKEBALLS_COUNT` /
  `BAG_TMHM_COUNT` / `BAG_BERRIES_COUNT` / `PC_ITEMS_COUNT` / `MAX_ITEM_QUANTITY`。
- `pocket_capacity(name)`（经 `ItemDb` 的口袋字段）、`can_add` ≈
  `CheckBagHasSpace`、`add` ≈ `AddBagItem`（返回 **bool**，含两条随行规则）。
- 计数变宽带来的类型改动：`battle.rs` 的背包列表/丢弃数量、`berry_pouch.rs` 的
  行类型、商店的 `ShopPrompt.qty/max`、PC 的存取数量都跟着走 u16（纯类型，无行为
  变化）。

## 三、端口接线（`crates/firered-app/src/game.rs`）

- 新 `give_item_or(item, n, no_room_script)`：满则把 `VAR_RESULT` 置 0（就是
  `checkitemspace` 的 FALSE）并打印那条拒绝台词，**道具不入包**。
- 接上的 12 处 `giveitem`：

| 场景 | 拒绝标签（台词） |
|---|---|
| 粉丝俱乐部会长发自行车券 | `VermilionCity_PokemonFanClub_EventScript_NoRoomForBikeVoucher`（Make room for this!） |
| 屋顶售货机的饮料 | `CeladonCity_DepartmentStore_Roof_EventScript_NoRoomForDrink`（There's no more room for stuff!） |
| 口渴女孩的 TM | `…_EventScript_NoRoomForReward`（You don't have space for this!） |
| Mr. Psychic 的 TM29 | `SaffronCity_MrPsychicsHouse_EventScript_NoRoomForTM29`（Where do you plan to put this? You've no room.） |
| 八位道馆主的 TM | 每馆自己的 `…_Gym_EventScript_NoRoomForTM<N>`（Brock "You don't have room for this."、Misty "You better make room for this!"、Surge "Make room in your BAG."、Erika "You should make room for this."、Koga/Blaine "Make space for this, child!"、Sabrina "Your BAG's full of other items."、Giovanni "You do not have space…"） |
| Silph 总裁的 MASTER BALL | `SilphCo_11F_EventScript_NoRoomForMasterBall` |
| Route 12 的 SUPER ROD / NET BALL | `…_NoRoomForSuperRod` / `…_NoRoomForNetBall`（Oh, no! I had a gift…） |
| 六岛的 NEST BALL | `SixIsland_WaterPath_House1_EventScript_NoRoomForNestBall`（Your BAG is full. My reward won't fit.） |
| Oak 助手的奖品 | `Aide_EventScript_NoRoomForItem` |
| 粉末男的 POWDER JAR | `EventScript_BagIsFull` |
| Mr. Fuji 的 POKé FLUTE | `LavenderTown_VolunteerPokemonHouse_EventScript_NoRoomForPokeFlute` |
| Daisy 的 TOWN MAP | `PalletTown_RivalsHouse_EventScript_NoRoomForTownMap` |

- **PC 两侧**：存入时 `AddPCItem` 失败 → `gText_NoRoomToStoreItems`
  "There's no room to store items."（**src/item_menu.c:2004-2019**，
  **src/strings.c:184**）；取出时 `AddBagItem` 失败 → `gText_NoMoreRoomInBag`
  "There is no more room in the BAG."（**src/item_pc.c:903-912**，
  **src/strings.c:382**）。两条都是引擎串、不进台词表。
- 台词表新增 **20 行**（18 条地图内拒绝行 + `Aide_EventScript_NoRoomForItem` 与
  `EventScript_BagIsFull` 两条共享行），条件统一是 `Cond::VarEq("VAR_RESULT", 0)`
  ——正是 `checkitemspace` 的返回值。
- 校验器顺带扩建：`data/scripts/*.inc` 与 `data/text/*.inc` 里的**共享标签**
  现在也能查（`parse_shared_script` / `parse_shared_texts`），否则
  `EventScript_BagIsFull` 这种"没有自己的地图"的脚本会被判"找不到"。

## 四、测试（app 816、data 228）

| 测试 | 断言 |
|---|---|
| `items::tests::pockets_hold_the_roms_own_slot_counts`（data） | 五口袋 42/30/13/58/43、PC 30；TM39→TM_CASE、ORAN_BERRY→BERRY_POUCH、BICYCLE→KEY_ITEMS |
| `a_stack_tops_out_at_999`（data） | 990+9=999 通过、再 +1 被拒且不变、`can_add(…,0)` 通过 |
| `a_full_pocket_refuses_new_items`（data） | 塞满 42 格 ITEMS 后第 43 件新道具进不来、已有那摞仍能加、其他口袋不受影响 |
| `tms_and_berries_drag_their_case_along`（data） | 第一张 TM 带上 TM CASE、第一颗树果带上 BERRY POUCH；KEY ITEMS 满时整个 add 失败（TM 也没进去） |
| `the_pc_box_has_thirty_slots_and_old_saves_still_load`（data） | PC 30 格上限、老 JSON（无 `kind`、u8 计数）读成 Field |
| `the_chairman_needs_room_for_the_voucher`（app） | 30 件 KEY ITEMS 塞满 → 会长说 "Make room for this!"、券与旗标都不动；腾出一格后 YES 正常发券 |
| `the_vending_machine_needs_room_for_the_can`（app） | FRESH WATER 已 999 → 机器说 "There's no more room for stuff!"、钱与瓶子都不动 |

## 五、证据

```text
cargo test -p firered-data -p firered-app
  → app 816 passed（M533 814 + 2）/ data 228 passed（M533 223 + 5）
cargo test -p firered-app --features audio → app 824 passed（816 + 8）
python3 scripts/verify_story_text.py              → 178 行 0 diff
python3 scripts/verify_story_text.py --calibrate  → 3/3 injected faults detected
python3 scripts/content_regression.py --output /tmp/m534-content → 13/13
python3 scripts/playthrough_frlg.py --output /tmp/m534-play      → m01–m05 pass
python3 scripts/visual_oracle.py --output /tmp/m534-vo           → 18 场景 pass、校准 3/3
```

## 六、电池里的一处“回归”与它的处置（如实说明）

`content_regression.py` 的 `league-endgame-ladder` 一开始报 12/13，失败点是
"condition 'control_ready' not reached in 600 frames"——**不是端口坏了，而是端口
变对了**：M534 把 `LEADER_TMS` 补上了 Giovanni 那一行（`TM26`），而原作的
`ViridianCity_Gym_EventScript_DefeatedGiovanni → GiveTM26`
（**ViridianCity_Gym/scripts.inc:16-30**）胜利后确实会弹一条
"收到 TM26"的消息框；用例里的 `fight()` 打完就等 `control_ready`，对话框没读掉
自然等不到。处置：把 `fight()` 补成"如果有消息框就先按 A 读掉"（一个玩家会这么
做），用例随即 13/13。**没有改任何断言**——`Giovanni 后弹框`是原作行为。

## 七、没能验证的部分（如实说明）

- **商店**：`ItemMenu`/mart 的"买下时口袋满"分支（**src/item_menu.c:2004-2019**
  是 PC 侧；商店侧走的是 `AddBagItem` + `Task_ConfirmBuy`）在端口里只做了
  `bag.add` 的返回值判定，**没有实测**买满口袋时的界面表现（端口没有"购买失败"
  的专用对话框；本轮只在 PC 与脚本赠礼上做了可见文案）。
- **对战里捡道具 / 用道具**：`AddBagItem` 在战斗中的调用（捡拾、偷窃）没做容量
  判定——那些路径端口本来就没有。
- **`GetSetPokedexFlag` 那类与容量无关**：无关项，不列。
- 端口的 `Bag` 仍然是"稀疏列表 + 容量计数"，**没有**照原作改成定长 42/30/13/58/43
  的 `ItemSlot` 数组；槽位顺序因此只在 `sort_pocket` 之后才与原作一致（M519 起
  的既有口径），容量与 999 规则则完全照原作。

## 八、仍卡住的（下一刀候选）

- **粉末 12 项兑换表**（M532 留下）：粉末只有 Berry Crusher（无线联机）产出，
  单机恒为 0——容量做完也不解锁。
- **粉丝俱乐部的成员换桌/走位**与**联机对战粉丝增减**（M532 留下）。
- 商店"买不下"的界面反馈（见上）。
- 体型相关的真机逐只比对（M533 留下）。
