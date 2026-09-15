# M568 — 在场语义收尾：道具球 / 打过的训练家 / 新游戏 49 条旗标

M567 把对象显隐做成旗标驱动（605 个对象、320 个旗标），这轮补上笔记里点名的三块
"在场语义"：**道具球接旗标层**、**打过的训练家留在场上**、**新游戏 49 条旗标全开
（并逐条核对揭示点）**。

## 一、数字

| 块 | 数字 |
|---|---|
| 道具球 | **190** 个带 `item` 的对象，其中 **174** 个带唯一旗标（`FLAG_HIDE_<地图>_<道具>`）——**全部接上**（拾取 = `Std_FindItem` 置该对象自己的旗标） |
| 隐藏道具 | **183** 个 bg spot（各带 `FLAG_HIDDEN_ITEM_*`）也换成旗标层（拾取 `set_flag`、可再生抽样 `clear_flag`、ITEMFINDER/脚下判定读 `has_flag`） |
| `picked_items` | **退役**（只读：M568 之前的存档按脚本 label 记的记录照旧生效；不再写入） |
| 已打败训练家 | **450** 个带 `trainer_id` 的对象（**432** `TRAINER_TYPE_NORMAL`，**64** 带旗标）：`defeated.contains(tid) → continue` 删掉，**人留在场上**；带旗标的照旗标规则离场 |
| 新游戏旗标 | `EventScript_ResetAllMapFlags` 的 **49/49 全开**（覆盖 **76** 个对象）；**揭示点已实现 42 条**（按名字查：40 条在代码里 + 名人堂两人由过场的 `addobject` 放），**仍缺 7 条**（4 本隐形书架杂志 + Deoxys + 名人堂两人的名字没在代码里出现——见 §五） |
| 测试 | app 945 → **949**、data 259（合计 **1208**） |

## 二、道具球（`Std_FindItem`）

`asm/macros/event.inc:1793-1799` 的 `finditem` 宏注释就写着 "sets the flag of the
last-talked to object (the item the player picked up)"，`data/event_scripts.s:79`
的 `STD_FIND_ITEM` → `Std_FindItem` 正是
`FlagSet(GetObjectEventFlagIdByObjectEventId(...))`。端口照办：

- `pick_up_item` 置**该对象自己的** `FLAG_HIDE_*`（持久旗标，换图不复活），在场
  从此由 M567 的规则决定；
- MtMoon 的化石对（Dome/Helix）与 DottedHole 的宝石同样改成两个对象各自的旗标；
- 隐藏道具（bg spot）本来就是按 `FLAG_HIDDEN_ITEM_*` 记的，现在真的写进旗标层；
- `spawn_npcs` 里 `picked_items` 的读取保留为**旧存档兼容**（M568 之前存下的记录
  照样不复活），字段与存档位保留并注明。

## 三、打过的训练家留在场上

原作的 `EventScript_NoTrainerBattle`（`data/scripts/trainer_battle.inc`）只让脚本
**跳过战斗、从 `trainerbattle_*` 的下一条继续**（M566 的执行器已经实现这条），对象
本身不消失；只有脚本/剧情调 `removeobject` 或置它的 `FLAG_HIDE_*` 才走。端口删掉
`defeated.contains(tid) → continue` 之后：

- 450 个训练家对象里，**386 个没旗标**的照旧站着（再对话走战后台词、不再开战）；
- **64 个带旗标**的（Team Rocket 那一批在 Silph / Hideout / 五岛仓库）照旗标规则，
  剧情让人走的照旧走；
- 视线挑战也补上 `hidden` 过滤（场上的才能"看见"你）。

## 四、新游戏 49 条旗标与揭示点

`new()` 把 `assets/flags.json` 的 `new_game_set`（49 条，原作
`data/event_scripts.s:1012-1062`、`src/new_game.c:149`）全置位；旗标压着的对象
**照样建出来但不上场**（`hidden`），因为脚本要用 `addobject` 放人
（`TrySpawnObjectEvent` 不看旗标）——三个 `addobject`-only 的 localID 特例因此删掉。

揭示点逐条核对（原作是 `clearflag`/`addobject`，端口接在对应位置）：

| 旗标 | 原作的揭示 | 端口 |
|---|---|---|
| `OAK_IN_HIS_LAB` | `PalletTown_ProfessorOaksLab/scripts.inc:63,207` | 进研究所（`revealed_on_entry`） |
| `OAK_IN_PALLET_TOWN` | `PalletTown/scripts.inc:213` | 拦截场景（两处） |
| `POKEHOUSE_FUJI` | `PokemonTower_7F/scripts.inc:9` | 塔 7F 护送 |
| `PEWTER_CITY_RUNNING_SHOES_GUY` | `PewterCity_Gym/scripts.inc:18` | 打赢 BROCK |
| `LIFT_KEY` / `SILPH_SCOPE` | `RocketHideout_B4F/scripts.inc:31,56` | Hideout 的 Giovanni 战（`STORY_ITEMS_GATED` 特例退休） |
| `LORELEI_IN_HER_HOUSE` | `FourIsland_IcefallCave_Back/scripts.inc:84` | 进冰瀑洞 Back |
| `RESORT_GORGEOUS_SELPHY` / `INSIDE_SELPHY` / `SELPHYS_BUTLER` | `FiveIsland_LostCave_Room10/scripts.inc:36-41` | 进 Lost Cave Room10（端口没有那条链，进她家也算） |
| `TWO_ISLAND_GAME_CORNER_LOSTELLE` / `LOSTELLE_IN_HER_HOME` / `LOSTELLE_IN_BERRY_FOREST` | `CinnabarIsland/scripts.inc:75` 等 | Lostelle 救援 |
| `THREE_ISLAND_LONE_BIKER` | `TwoIsland_JoyfulGameCorner/scripts.inc:89` | 跟帮派同进退（帮派走了他也走） |
| `POSTGAME_GOSSIPERS` | `data/scripts/hall_of_fame.inc:2` | 进名人堂（`fan_club_game_clear`） |
| 四名粉丝俱乐部晚期成员 | `trainer_fan_club.c:66-69` | `fan_club_game_clear` |
| 八个 Lorelei 娃娃 | `UpdateLoreleiDollCollection` | `update_lorelei_dolls`（按名人堂次数清） |
| `ROUTE_22_RIVAL` / `SS_ANNE_RIVAL` / `CERULEAN_RIVAL` / `OAK_IN_CHAMP_ROOM` | 各自 `scripts.inc` 的 `addobject` | 进对应地图（端口的对手是手写摆位，站在那儿就是那段） |
| `CINNABAR_BILL` / `CINNABAR_SEAGALLOP` / `CINNABAR_POKECENTER_BILL` / `TWO_ISLAND_WOMAN`·`BEAUTY`·`POKE_MANIAC` / `TWO_ISLAND_GAME_CORNER_BIKER` / `FOUR_ISLAND_RIVAL` | 各自地图的后期脚本 | 进对应地图（端口没有那几段后期剧情，**近似**，见 §五） |

## 五、仍未做 / 有差的地方（如实说明）

- **揭示点仍缺 5 条**（这些对象现在不会出现，直到补上它们那段剧情）：
  `FLAG_HIDE_DEOXYS`（原作的 BirthIsland 三角碎裂后 `addobject`；端口的三角场景
  没做 Deoxys 战）与四本 Fame Checker 杂志（`CeladonCity_Gym/scripts.inc:15` 等，
  由各道馆主战后清；对象本身是 `graphics_id 0` 的隐形书架，端口**没有生成**它们，
  所以永远看不到——一并说明）。名人堂房的 Oak 与结局过场的两人**不在**这一档：
  他们由过场的 `addobject`（`CutsceneStep::Add`，按 localID）放出来，只是名字没有
  出现在 `game.rs` 里。
- **近似揭示 8 条**：`CINNABAR_BILL`、`CINNABAR_SEAGALLOP`、`CINNABAR_POKECENTER_BILL`、
  `TWO_ISLAND_WOMAN`、`TWO_ISLAND_BEAUTY`、`TWO_ISLAND_POKE_MANIAC`、
  `TWO_ISLAND_GAME_CORNER_BIKER`、`FOUR_ISLAND_RIVAL`——端口只做"走进那张图"，
  原作各有更细的条件（Bill 的 Cinnabar 巡游、双岛的人群、四岛对手）。
- **`addobject` 只放人不新建**：模板全部在地图装载时建好（不上场），所以内存里
  每张图都有 hidden 对象；这是 M567 留下的形状，不是本轮的改动。
- **道具球 16 个没旗标**的仍靠脚本 label 记（`picked_items` 兼容路径）。
- **`FLAG_DEFEATED_*`（trainer 段 0x500-0x7FF）没接进数值层**：端口的
  `defeated_trainers` 仍是另一份账。
- **隐藏道具的可再生抽样**改成按旗标重掷（`SampleRenewableItemFlags` 的
  10/30/60%），但"每 1500 步"的调用点与 1500 步节流仍是端口自己的近似。
- 执行器长尾照旧：秘传技字段效果族、`multichoice`、`pokemart` 等未支持；
  `special`/`specialvar` 只认 5 个名字。

## 六、测试（app 949、data 259）

| 测试 | 断言 |
|---|---|
| `an_item_ball_raises_its_own_flag`（新） | 捡球 → 该对象的旗标立起来、存档带走、换图不复活；旧存档的 `picked_items` 记录照旧认 |
| `a_beaten_trainer_stays_and_talks_past_the_battle`（新） | 打过的 Game Corner 火箭队员还在原地；再对话不重开战、走战后台词 |
| `a_fresh_save_sets_every_new_game_flag`（新） | 49 条逐个查，一条不少 |
| `walking_into_the_room_reveals_its_objects`（新） | 两个揭示点端到端：研究所大木、冰瀑洞 Back 后的 Lorelei 在家 |
| `hidden_item_picked_once_and_persists` / `renewable_hidden_item_respawns` / `item_ball_pickup_persists` / `route24_25_chain`（改写） | `picked_items` 断言 → 旗标断言 |
| `cut_tree_falls_with_cut` / `rock_smash_breaks_and_persists`（M567 改写，沿用） | 障碍的 `FLAG_TEMP_1x` 随换图清零 = 会重新长出来 |
| `lorelei_dolls_hof_gated` / `fan_club_members_answer_by_their_own_fan_flag` / `lostelle_rescue_chain` / `three_island_bikers_gang` / `selphy_request_chain` / `icefall_cave_and_lorelei_house` / `running_shoes_aide_then_dash` / `fuji_gives_the_poke_flute`（补前置/改断言） | 这些对象现在起始不在场：测试按原作补上"揭示点"（打赢 BROCK、进研究所/Back、救援之后…），断言改成"在场"口径 `on_field` |

**改了多少条旧断言**：`on_field` 替掉 **81 处**枚举断言（46 处 `any/all` + 35 处否定
式），**8 条测试**补了揭示点前置，**2 条**自测（M567 写的 addobject/南缘）按新语义
改成"建好但不上场"，**4 条** `picked_items` 断言改旗标。理由都写在行内注释里：
"原作里这个对象此时确实不在场上（或确实在）"。

## 七、电池

```text
python3 scripts/content_regression.py --output /tmp/m568-content → 21/21
python3 scripts/playthrough_frlg.py --output /tmp/m568-play      → m01–m05
python3 scripts/visual_oracle.py --output /tmp/m568-vo           → 19 场景 + 校准 3/3
python3 scripts/verify_script_coverage.py                        → 0 problems
python3 scripts/verify_script_coverage.py --calibrate            → 3/3
python3 scripts/verify_story_text.py                             → 192 行两层都 0 diff
```

实跑结果（最终提交 `41ac978`）：content **21/21**、playthrough `m01–m05`、
visual 十九场景（18 × 0px + `summary_flip` 26px = 0.0677%）、校准 3/3、
`verify_script_coverage.py` 0 problems + 3/3、`verify_story_text.py` 两相位 0 diff。
报告抄在 `docs/regression-m568/{content,playthrough,visual}_report.json`。
主代理随后在**推送前提交 `ada53cf` 上又复跑一遍**（`engine_commit` 现即该提交）：
content **21/21**、playthrough m01–m05、visual 19 场景（18×0px + `summary_flip`
26px，含 `pallet_outdoor` 0px）+ 校准 3/3、`verify_script_coverage.py` **1049
runnable / 69 命令 / 0 problems** + 注错 3/3、`verify_story_text.py` 192 行两相位
0 diff、data 259 全绿——逐项一致。

**电池抓到的一个真 bug**（记在这儿）：visual oracle 的 `pallet_outdoor` 一开始差
224px——我们多画了一个大木。根因是 M568 让"旗标压着的对象"照样建出 `Npc`
（`hidden`），而 `draw_npcs` 没跳过 `hidden`（M567 里这些对象根本不在 `npcs` 里，
所以没暴露）。渲染器补上过滤后该场景回到 0px；顺带按原作
`PalletTown/scripts.inc:215` 在拦截末尾重新置起 `FLAG_HIDE_OAK_IN_PALLET_TOWN`
（他把玩家带进研究所后就该从街上消失）。
