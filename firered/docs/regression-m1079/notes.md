# M1079 —— m31 开线：二岛 → 三岛 Lostelle 线（后日谈第二段）

日期：2026-10-06。仓库 HEAD `ebd13036`（M1078；本片改动留在工作树，**不提交**）。
作业单 `.kimi-code/m1079-workorder.md`。原作参考只读
`/Users/liuyanghe02/develop/pokefirered`（行号都指它）。

**状态：原作链六站全部落地（含三处顺带对齐），m31 新腿 + 一条 `sevii-lostelle`
内容用例；app 1642 → **1650**（+8 条新测、0 删；2 条旧测按新数据路径改写）、
data 326 不动；门控见 §5。**

---

## 1. 原作链：从"初会"到"月之石"的六站

逐条核过的原作链（本次要接的一段）：

| 站 | 原作 | 端口本轮动的 |
|---|---|---|
| ① 一岛港渡轮 | `OneIsland_Harbor_EventScript_Sailor`（`setvar VAR_0x8004, SEAGALLOP_ONE_ISLAND` + `goto EventScript_ChooseDestFromOneIsland`）→ `data/scripts/seagallop.inc:64-74` 的 `multichoice MULTICHOICE_ISLAND_23`（TWO ISLAND 第一行）→ `EventScript_SailToTwoIsland2` → `EventScript_SetSail`（`fadescreen` + `special DoSeagallopFerryScene`） | 本来就跑；腿**两次都走菜单**（日志两行 `[sail]`），免票替身航线的口径见 §2.5 |
| ② 二岛 Joyful Game Corner | `TwoIsland_JoyfulGameCorner_OnFrame` 行 0 → `…_HelpFindLostelleScene`（`data/maps/TwoIsland_JoyfulGameCorner/scripts.inc:46-91`）：Daddy 踱步 → 五段台词 → `addobject LOCALID_…_BIKER` + 走位 + 三句 → `removeobject` + `clearflag FLAG_HIDE_THREE_ISLAND_LONE_BIKER` + `setvar VAR_MAP_SCENE_THREE_ISLAND, 2` + `setvar VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER, 1` | **新增**：`special QuestLog_StartRecordingInputsAfterDeferredEvent` 让它可跑；`erasebox`/`hideobjectat` 让它的整条闭包可跑 |
| ③ 二岛港 → 三岛 | `TwoIsland_Harbor_EventScript_Sailor` → `EventScript_ChooseDestFromTwoIsland`（`MULTICHOICE_ISLAND_13`，THREE ISLAND 第二行） | 同上（同一份菜单，原位可跑） |
| ④ 三岛两条 tile 行 | `ThreeIsland` 的 coord events：y=27 五格（`…_BikerBossIntroTrigger`，门 `VAR_MAP_SCENE_THREE_ISLAND == 2`，收尾 `setvar …, 3`）、y=26 五格（`…_BattleBikersTrigger*`，门 3，四场 `trainerbattle_no_intro` + `fadescreen` 撤走七人 + `setvar …, 4`）——`data/maps/ThreeIsland/scripts.inc:150-258` | **新增**：`run_coord_script` 的白名单接上 `ThreeIsland`；手写四行 STORY_TRAINERS 与手写的"打完撤人"块删掉 |
| ⑤ Berry Forest | `ThreeIsland_BerryForest_OnTransition` 的 `setescapewarp MAP_THREE_ISLAND_BOND_BRIDGE, 12, 6`；`…_EventScript_Lostelle`（`scripts.inc:14-40`）：两段台词 → `setwildbattle SPECIES_HYPNO, 30` + `dowildbattle` → IAPAPA BERRY（`giveitem`）→ `special BufferBigGuyOrBigGirlString` → 最后一段 → `setflag FLAG_RESCUED_LOSTELLE` + `setflag FLAG_HIDE_LOSTELLE_IN_BERRY_FOREST` + `setvar VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER, 2` + `clearflag FLAG_HIDE_TWO_ISLAND_GAME_CORNER_LOSTELLE` + `warp MAP_TWO_ISLAND_JOYFUL_GAME_CORNER, 6, 6` | **新增**：`setescapewarp` 命令 + `special BufferBigGuyOrBigGirlString`；手写的 Lostelle 一幕删掉 |
| ⑥ 回店交陨石 | `TwoIsland_JoyfulGameCorner_OnFrame` 行 2（`…_FoundLostelleScene`，var 2→3）；Daddy 的 `…_GiveDaddyMeteorite`（`scripts.inc:129-165`）：`msgbox ThisIsForMe` → `setvar VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F, 2` → `playfanfare` + `message` + `removeitem ITEM_METEORITE` → `…_ReceiveMoonStone`（`checkitemspace`/`additem ITEM_MOON_STONE`/`setflag FLAG_GOT_MOON_STONE_FROM_JOYFUL_GAME_CORNER`/`msgreceiveditem`） | **新增**：`command messageautoscroll` 让 Daddy 的整条闭包可跑；手写的 Daddy 两态删掉 |

一句话：**这六站现在全是数据自己的脚本**，腿只负责走位与按键。

---

## 2. 改前改后（逐条）

### 2.1 命令面：五个新命令（`extract_object_scripts.py` 的 `SUPPORTED`）

| 命令 | 原作 | 端口实现 |
|---|---|---|
| `messageautoscroll` | `ScrCmd_messageautoscroll`（src/scrcmd.c:1291-1299）→ `ShowFieldAutoScrollMessage`（src/field_message_box.c:74-81）：同一个字段框，标 **AUTO_SCROLL** | 与 `message` 同一条臂：开框、不等按键（自动翻页只影响阅读，不影响脚本流；五处用途全在连线房、且都自己 `closemessage`，见 `game.rs` 的注释） |
| `setescapewarp` | `ScrCmd_setescapewarp`（:855-865）→ `SetEscapeWarp`（src/overworld.c:651-654）：`gSaveBlock1Ptr->escapeWarp`，DIG/挖洞绳/瞬间移动的落点 | 写端口的 `escape_warp`（M580 就有这个字段；此前唯一写者是室外→室内的 `UpdateEscapeWarp` 记录）。`formatwarp` 的三种参数形态都以 x/y 收尾，所以取末两个 token |
| `setmaplayoutindex` | `ScrCmd_setmaplayoutindex`（:711-717）→ `SetCurrentMapLayout` | `FireRedGame::apply_map_layout_index`：端口每图一份布局 + **换过去的布局的差值**——`LAYOUT_THREE_ISLAND_DUNSPARCE_TUNNEL_DUG_OUT`（`dugout.json`，152 块）、`LAYOUT_SEAFOAM_ISLANDS_{B3F,B4F}_CURRENT_STOPPED`（`SEAFOAM_*_CALM`）。端口没有的布局（七岛屋那扇门）原样不动 |
| `erasebox` | `ScrCmd_erasebox`（:1494-1503）：函数体是 `// Menu_EraseWindowRect(...)` —— **原作自己注掉的空操作** | 空臂 + 引用（不是"假装实现"） |
| `hideobjectat` | `ScrCmd_hideobjectat`（:1112-1120）→ `SetObjectInvisibility(…, TRUE)`：对象**不带旗标**下台，下次读图回来 | `FireRedGame::hide_object_at`：按 localId 找当前图的对象藏起来；`LOCALID_PLAYER` 在本端口不是对象事件（五处用途全是连线房进门的玩家自身、且都在无线网闸后面），如实记下 |

### 2.2 special 面：九个新 special（`extract_object_scripts.py` 的 `SPECIALS`）

* `BufferBigGuyOrBigGirlString`（src/field_specials.c:137-143）：男玩家 "Big guy"、女玩家
  "Big girl" 进 `gStringVar1`（src/strings.c:553-554）。两处 Lostelle 都用它。
* `QuestLog_StartRecordingInputsAfterDeferredEvent`（src/quest_log.c:732-742）：起录制器。
  端口不录也不回放 Quest Log（`goto_if_questlog` 那一行的口径），**记语义、不落状态** ——
  与既有的 `QuestLog_CutRecording` 同一形状。
* `Field_AskSaveTheGame`（src/start_menu.c:620-627）：START 菜单那条存档对话的脚本入口
  （`EventScript_AskSaveGame` = `special` + `waitstate`）。端口的 `SaveDialog` 整套复用，
  新增 `ChoiceAction::SaveField{Ask,Overwrite}` 两支：答案写 `VAR_RESULT`（TRUE = 存了，
  FALSE = 玩家退出，`task50_save_game` 的两个 case），脚本停在框上直到对话收场。
* 连线房那五个（`IsWirelessAdapterConnected` / `IsDodrioInParty` /
  `IsPokemonJumpSpeciesInParty` / `ChooseMonForWirelessMinigame` /
  `TryBecomeLinkLeader` / `TryJoinLinkGroup`）：Daddy 的第四档分支
  （`VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER == 4`）通向
  `JoyfulGameCorner_EventScript_MinigameAttendant`，整棵无线小游戏树因此进了闭包。
  端口没有无线网，于是每条都答**原作的"没有适配器"那一支**：
  `IsWirelessAdapterConnected` = FALSE（→ `…_AdapterNotConnectedMinigame`
  "You need a Wireless Adapter…"，这是可跑到的真实答案）、`IsDodrioInParty` 真查队伍、
  `IsPokemonJumpSpeciesInParty` = FALSE（`sPokeJumpMons` 六十来种表端口没有，
  记在 §6）、`ChooseMonForWirelessMinigame` 把 `VAR_0x8004` 写成 `PARTY_SIZE`（取消）、
  `TryBecomeLinkLeader`/`TryJoinLinkGroup` = `LINKUP_FAILED`(5)。
  **这五个值都藏在 `IsWirelessAdapterConnected` 的 FALSE 之后**，端口到达不了。

### 2.3 派发表：`run_coord_script` 接上两张图

`ThreeIsland` 与 `OneIsland_PokemonCenter_1F` 进编译表分支（与 PalletTown / Route22 /
PewterCity 等同一段写法）。两张图的 coord event 全部 `runnable`：

* 三岛 y=27/y=26 两行（见 §1 站④）；
* 一岛 PC 的 `…_LeaveOneIslandTrigger{Top,MidTop,MidBottom,Bottom}`（(12,6..9)，
  门 `VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F == 2`）——Bill 的"我们搞定了"一幕，
  正是交陨石留下的那个 var。**这一条是下一片的边**（见 §7）：它的尾巴是
  `EventScript_SetSail`，把玩家送回红莲。

### 2.4 要删的手写替身（防双击火）

| 删掉 | 理由 |
|---|---|
| `STORY_TRAINERS` 的三岛比克四行（(8,24) 等） | 与 y=27/y=26 两行是同一场戏；留着会在场景走位必经的格子上再起一次对话 |
| `game.rs` 手写的 Berry Forest Lostelle（含 `story_battle = "lostelle_rescued"`） | 编译脚本自己 `setwildbattle`/`dowildbattle`；手写版同时起了第二场战斗 |
| `story_battle` 的 `lostelle_rescued` 收尾块（IAPAPA BERRY / 两个旗标 / warp 回店） | 编译脚本的尾巴自己做完（`giveitem` + 四个写 + `warp`） |
| 手写的 Daddy 两态、店里的 Lostelle、三岛 AntiBiker1/2 | 都是可跑脚本，手写版读的是端口自造旗标（`lostelle_rescued` / `bikers_gone`），与编译脚本的 ROM 旗标（`FLAG_RESCUED_LOSTELLE` / `VAR_MAP_SCENE_THREE_ISLAND`）会串味 |
| 三岛"打完四场撤人"的战后块（`bikers_gone` + 两个旗标） | 编译场景自己 `removeobject` 七人（每人自己的旗标）+ `setvar VAR_MAP_SCENE_THREE_ISLAND, 4` |

顺带改的两处读点：二岛商店的档位改读 ROM 的 `FLAG_RESCUED_LOSTELLE`
（`TwoIsland_EventScript_SetShopStateAfterLostelleRescue`, TwoIsland/scripts.inc:32-35），
`story_flag` 的 `lostelle_rescued` 拼法就此消失。

### 2.5 免票/免菜单的替身航线（"坐船必须走 Tri Pass 菜单"）——**保留，理由写在这里**

作业单点名 `STORY_WARPS` 的"免票/免菜单替身"两条
（`("OneIsland_Harbor", 3, 3, "TwoIsland_Harbor", 8, 3)` 与
`("TwoIsland_Harbor", 15, 3, "ThreeIsland_Harbor", 8, 3)`，还有同一族的
`("VermilionCity", 15, 34, "OneIsland_Harbor", 8, 3)`），要求 m31 的"坐船"必须走
**水手的 Tri Pass 菜单**，"否则证据是假的"。本片的处理是**两条都走了**：

* **腿的"坐船"= 菜单本身**：`sailor_sail()` 走 `walk` → 对话 → 驱动 `g.st()["mchoice"]`
  的光标 → A，然后等 `DoSeagallopFerryScene` 靠岸；一岛→二岛、二岛→三岛**两次都是**
  这么过的（`/tmp/m1079/gates/leg` 的两行 `[sail] the Tri Pass menu took row N → …`）。
  腿**一次都没有踩**那两条 tile 行 —— 证据是菜单的，不是替身的。
* **tile 行为什么留着**：它们是端口给"渡轮网络"搭的桥（原作里岛与岛之间没有可走的
  地图数据，靠水手菜单直接换图；端口的菜单自 M576 起就能跑）。删掉它们会让**手玩的
  用户**在没拿 Tri Pass 时无法上岛，而本片的腿不依赖它们；同理，另外五条（三/四/五岛
  港的桥）服务的是后片还没写的腿。作业单对这一条给了"按同法处理**或写明保留理由**"的
  余地，这里取后者，并把口径写在 `STORY_WARPS` 的注释里（每条一行、要改成"只能走菜单"
  的话删掉对应那一行即可）。

一句话：**证据（腿）走的是菜单，替身行只为手玩的用户留着** —— 这条记进 §6 遗留，
免得下一片把它当成"已经收掉的口径"。

### 2.6 顺带对齐：`token_value` 的 `USING_*` / `LINKUP_*`

把 `CableClub_OnFrame` 变成可跑之后，`Pokémon Center 2F` 一进门就跑
`CableClub_EventScript_ExitMinigameRoom`：`map_script_2 VAR_CABLE_CLUB_STATE,
USING_MINIGAME, …` 这一行原本拿 `token_value("USING_MINIGAME")`，而这个常量端口不认，
兜底读 `vars.get("USING_MINIGAME")` = **0** —— 与 `VAR_CABLE_CLUB_STATE` 的 0 相等，
于是"小游戏退场"在每次进 2F 时都开演（既有的单测
`pokemon_center_escalators_ride_between_floors` 当场红）。补上
`include/constants/cable_club.h:5-26` 的九加十一个常量后，该行读的是它该读的值。
这是一条**既有的潜在偏差**，本片只是把它踩响了。

---

## 3. 单测钉什么（app **1650 passed / 0 failed / 11 ignored**；+8 新测、0 删、2 条改写）

| 测试 | 钉住 |
|---|---|
| `the_game_corner_opens_with_the_fathers_plea`（新） | OnFrame 行 0 整场：Daddy 踱步、五段台词、`addobject`/`removeobject` 那个痞子、`clearflag FLAG_HIDE_THREE_ISLAND_LONE_BIKER`、两个 `setvar` |
| `the_minigame_attendant_answers_without_a_wireless_adapter`（新） | 月之石之后的第四档：`…_SetLostelleReturnedPos` 把他挪到 (6,2)，`specialvar … IsWirelessAdapterConnected` = FALSE → `Text_AdapterNotConnectedMinigame` 那句是全场最后一格 |
| `one_island_centers_exit_rows_are_the_scenes_own`（新） | 一岛 PC 的四格：var 0 不响、var 2 响，且跑的是 `LeaveOneIsland*` 自己的戏 |
| `the_berry_forest_escape_warp_is_the_scenes_own`（新） | `setescapewarp MAP_THREE_ISLAND_BOND_BRIDGE, 12, 6` |
| `setmaplayoutindex_swaps_the_layouts_the_port_carries`（新） | 平静水面布局落块（0x0720）；端口没有的 token 原样不动（负例） |
| `the_link_clubs_own_commands_do_what_they_say`（新） | `hideobjectat` 只下台不举旗（负例：`removeobject` 会举）、`erasebox` 空操作、`messageautoscroll` 不等按键、`BufferBigGuyOrBigGirlString` 两性拼法 |
| `field_ask_save_the_game_answers_the_script`（新） | 脚本版存档对话：NO → `VAR_RESULT` 0、不写档；YES → 覆盖问句 → 写入 → `VAR_RESULT` 1、脚本停在 SAVING… 框上直到对话收场（`save.json` 用 M879 的守卫原样还原） |
| `the_one_island_sailor_sails_to_two_island`（新） | 一岛水手的 `multichoice`（行 = TWO ISLAND / THREE ISLAND / EXIT）→ 选第一行 → 靠上 `sSeag` 的 (8,5) |
| `lostelle_rescue_chain`（改写） | 旧版走手写替身；现在从 `ThreeIsland_BerryForest_EventScript_Lostelle` 起，两段台词 → HYPNO L30 → 尾巴：`FLAG_RESCUED_LOSTELLE` / `FLAG_HIDE_LOSTELLE_IN_BERRY_FOREST` / `clearflag FLAG_HIDE_TWO_ISLAND_GAME_CORNER_LOSTELLE` / IAPAPA BERRY / warp (6,6) / 重逢把 var 推到 3 / Daddy 交出 MOON STONE + `VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F` 2 |
| `three_island_bikers_gang`（改写） | 旧版打四行 STORY_TRAINERS；现在**走 tile**：y=26 在 var 2 时不动 → y=27 开演（var 3）→ 回 y=26 → 四场按场景自己的顺序（GOON/GOON_2/GOON_3/PAXTON）→ var 4、七人全撤（读档验证）、AntiBiker 的 FULL_RESTORE 只发一次 |
| `two_island_shop_tiers`（改一行） | 第一档改读 `FLAG_RESCUED_LOSTELLE`（ROM 的旗标） |
| `an_unsupported_command_falls_back_whole`（改写） | 回退样例跟着支持面走：`hideobjectat` 已支持，改钉 `seteventmon`（Birth Island 的三角） |
| data 侧 `object_scripts::an_unsupported_command_removes_the_script_from_the_runnable_set`（改写） | 同上（`seteventmon`），并断言 `hideobjectat` 已在支持面 |
| `verify_script_coverage.py --calibrate`（改） | 注入用故障从 `hideobjectat` 换成 `seteventmon`（仍然 4/4 检出） |

---

## 4. m31 腿与内容用例

* **腿**：`playthrough_frlg.py` 的 `m31_lostelle`，从 `m30_sevii_first_trip` 档起跑
  （一岛 PC，陨石 + 票在包里）。六站一条线，**没有子边界**（与 m30 同一理由：从踏上
  二岛那一刻起每一步都是地图自己开演的过场，切点会落在"下一场戏已经开演"的瞬间）。
  登记四处：`MILESTONES` / `MILESTONE_FNS` / `playthrough-plan.json`
  （plan 35 → **36** 段、30 → **31** 个里程碑）。`SUB_BOUNDARIES` 无新增。
* **断言**：`METEORITE` 归零、`MOON_STONE` ≥1（读存档 bag）、
  `FLAG_RESCUED_LOSTELLE` / `FLAG_GOT_MOON_STONE_FROM_JOYFUL_GAME_CORNER` /
  `FLAG_HIDE_LOSTELLE_IN_BERRY_FOREST`、
  `VAR_MAP_SCENE_THREE_ISLAND == 4`、
  `VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER == 3`、
  `VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F == 2`、终点在二岛游戏厅；
  实测里 `dex_seen` 121 → 121（HYPNO 只"见过"，`dex_caught` 8 不动）。
* **走法上踩到的三处几何**（都写进代码注释，免得下一个人重踩）：
  1. 二岛港那扇门**朝北**（tile (10,8)，下面 y=9 是墙），要从 (10,7) 往下走；
  2. 三岛西边去 Bond Bridge 的**连接**只有 y=7..11 那几行开着，而 y=13 的 x=0..5 是
     被 (6,13) 那堵墙隔出来的死口袋 —— 从比克口袋出来往上走到 y=16、再往西；
  3. 游戏厅的门在 (5,8)，玩家落地就在门上，先往北走一格再往南踩回去。
* **内容用例 `sevii-lostelle`**（第 42 例）：四站——游戏厅的 OnFrame 场景（台词 + var 1
  + 三岛 var 2 + 痞子撤走）、三岛 y=27 那一行（var 2 → 3）、Berry Forest 的营救
  （HYPNO L30 + `FLAG_RESCUED_LOSTELLE` + 两个旗标 + IAPAPA BERRY + warp (6,6) → var 3）、
  陨石换月之石（METEORITE 0、MOON_STONE +1、`VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F` 2）。

---

## 5. 门控（全实测；报告 `/tmp/m1079/gates/`）

跑法：release 一次建成（`cargo build --release -p firered-app`，20.6 s）之后，一条
nohup 链跑，**全程串行、没有两道重活并发**：

* 链 1（**PID 73436**，`chain.log`，03:42 起）= 抓档 take-1（`capture.log`）→ 并行门
  （`parallel.log`）→ 电池（`battery.log`）——抓档红在 m29，后面两段读的是**半套档**，
  结论作废，只留诊断价值；
* 链 2（**PID 38078**，`chain2.log`，07:00 起）= 抓档 take-2（`capture2.log`）——
  同样红在 m29，被我按 PID 停下（并行/电池没跑）；
* 链 3（**PID 97572**，`chain3.log`，10:17 起）= 抓档 take-3（`capture3.log`，
  28/31）→ 并行门（`parallel3.log`，**36 段里 seg36 红**）→ 电池（`battery3.log`，
  按 PID 停下，它的 `playthrough` 段注定红）；
* 链 4（**PID 6937**，`chain4.log`，13:32 起）= 并行门（`parallel4.log`，**PASS 36/36**）
  → 电池（`battery4.log`，**22 阶段全 PASS / 41:58**）——**这一条是最终证据**，
  跑的是最终这棵树。

补档段（`--from m28_indigo --until m31_lostelle --write-set`，`tail.log`）、
m29 单段（`leg2.log`）、m31 单腿（`leg/leg6.log`）与旧腿（`oldleg.log`）都在链外单独跑过。

| 门 | 期望 | 实测 |
|---|---|---|
| app/data 单测 | ≥1642 / ≥326，只加不减 | **1650 passed / 0 failed / 11 ignored**（56.9 s）、**data 326 / 0 failed**；+8 新测、0 删、2 条旧测按新数据路径改写（§3） |
| 覆盖核对 | 对象 runnable +3（Lostelle×2、Daddy）、非可跑缺口 15→12 | **1238 runnable（+3）**、缺口 **12**、地图脚本 **192/209 runnable**、命令面 151（+5）、可达文本 1698；`verify_script_coverage.py` 退出码 0（0 problems）、`--calibrate` **4/4** |
| 内容回归 | 42/42（新增 `sevii-lostelle`） | **42/42 pass**、exit 0（`/tmp/m1079/gates/content-full/report.json`；新用例单跑 2.8 s） |
| oracle | 79 场景严格（唯一非零只许 `battle_transition_trainer` 2 px 老账） | 见 §5.6（电池的 `oracle` 阶段）|
| 单腿（新） | m31 新腿从 m30 档起跑 PASS | **PASS**：`reached ["m31"]`、**37.7 s**、**26 战**、0 白屏、`/tmp/m1079/gates/leg6`；终盘 MOON_STONE×2（含此前那颗）、METEORITE×0、vars `[THREE_ISLAND 4, GAME_CORNER 3, ONE_ISLAND_PC 2]`、`dex_caught` 8 不变（HYPNO 只见过） |
| 单腿（旧） | 一条旧腿 PASS | **PASS**：`--from m29_game_clear --until m30_sevii_first_trip`、`reached ["m30"]`、**8.9 s**、2 战、0 白屏（`/tmp/m1079/gates/oldleg`）；m29 单段 `--from m28_indigo --until m29_game_clear` **PASS 49.1 s / 5 战 / 0 白屏**（`leg2`）、`m28_indigo → m31_lostelle` **PASS 94.4 s / 25 战**（`tail`） |
| 抓档 | `--checkpoints scripts/playthrough-checkpoints` 线性 31/31 + 全部子边界 | **线性 28/31 ×3 趟**（take-1/2 死在驱动的换人缺陷、take-3 死在 m29 的骰子），**档集由 `--write-set` 的尾段补齐到 31/31 + 全部子边界**，账与理由见 §5.3/§5.4/§5.7 |
| 并行门 | `--jobs 8 --budget 700` → 36 段 / 31 里程碑 | **PASS：36/36 段 = 31/31 里程碑**、`failed: []`、`orphans_killed: []`、端到端 **714.6 s**、最慢段 **714.6 s**（`seg28_m27e_seeker8`）、**872 战 / 23 白屏**（`/tmp/m1079/gates/parallel4/first-clear-report.json`）；`seg36_m31_lostelle` **PASS 43.0 s / 26 战 / 0 白屏** |
| 电池 | `bash scripts/battery.sh --out /tmp/m1079/battery4`（22 阶段全 PASS，nohup，链 PID 6937） | **22 阶段全 PASS、总时长 41 分 58 秒、exit 0**；`app_tests` 57 s（**1650 passed / 0 failed / 11 ignored**）、`data_tests` 2 s（**326**）、`web_check` 1 s、`content` **42/42**（97 s）、`oracle` **79/79 严格**（909 s）、`playthrough` **36 段 / 31/31 里程碑**（955 s）、boot/title/menu 24/70/46 s、field_move 298 s、level_up 12 s、dex 14 s、evolution 22 s、coverage 2 s、coverage_calibrate 9 s、story_text/pokemon_data/trainers_data/field_moves_table 0 s、move_anim 0 s、bgm_audit 0 s、blocking（REPORT）|

### 5.6 电池与 oracle 的实测

`bash scripts/battery.sh --out /tmp/m1079/battery4`（链 PID **6937**，
`/tmp/m1079/gates/battery4.log`，13:49:30 → **14:31:28**）：

* **22 阶段全 PASS、总时长 41 分 58 秒、exit 0**。
* `content` 阶段自己那份报告也是 **42/42**（`/tmp/m1079/battery4/content/report.json`，
  42 例、0 失败）—— 界面上的"40/40"是脚本里那句过时的说明文字。
* `oracle`：**79/79 场景、`strict_ok: true`、`calibration_ok: true`、`needs_review: []`**
  （909 s）；唯一非零仍是 `battle_transition_trainer` 的 **2 px** 老账（worst_frame 73、
  bbox [129,100,207,148]，两条排除带 [192,99,208,121] 与 [64,115,80,137] 内 93 px），
  与 M1069–M1078 同一笔。
* `playthrough`：**36 段 / 31/31 里程碑、`failed: []`、`orphans_killed: []`、
  872 战 / 23 白屏、端到端 674.0 s**（`/tmp/m1079/battery4/playthrough/first-clear-report.json`）
  —— 与单独跑的并行门（714.6 s）是同一份 36 段表，差在墙钟。

### 5.2 抓档 take-1 的死因（**驱动侧**：换人被拒后原地打转）与修法

**现场**（2026-10-06 06:41，`/tmp/m1079/gates/capture.log` 尾部）：
抓档走到 **28/31**（m01…m28 **逐档 sha256 与抓前快照完全相同**，`manifest.json` 除外），
m29 的联盟梯子在 attempt 10 上死：

```
[road] the lead is down — RATICATE used REVIVE! | CHARIZARD is revitalized! (REVIVE x0 left)
[road] the lead never came back (the switch never resolved)
m29_game_clear: AssertionError: the road battle did not finish:
  {"phase": "switch", "switch_cursor": 2, "foe": "LAPRAS", "hp": 64, "max": 64,
   "msg": "What will | RATICATE do?", "trainer": "ELITE FOUR LORELEI"} …
```

**判性质：骰子 + 驱动的一处死锁，不是本片的游戏改动。** 三条证据：
① 死点之前 28 个档与抓前快照**逐字节相同** —— m29 的骰子流（draw 计数）与基线同一串，
本片对 m29 一行没碰（改动全在七岛/后日谈面）；
② 死法在**驱动自己的换人路径**上：`switch_in` 把光标走到目标行、按 A，然后等
`phase` 回到 `menu`；被拒的行（`TrySwitchInPokemon` 的三句"不行"）会让**画面留在原地**，
于是 120 次 A 全部落空 → "the switch never resolved"；
③ 之后的 `road_battle` 兜底分支只按 A，画面还停在换人页 → 8000 次空按 →
"the road battle did not finish"。**两个环都在驱动的循环里。**

**修法（不放宽任何断言）**：
* **端口侧（只加调试面）**：battle 的调试状态补 `switch_msg`（`debug_switch_msg_dbg`），
  驱动才看得见"这一行被拒的是什么话"——原来的 `debug_switch_msg` 是 `#[cfg(test)]`。
  `assets/golden/sight.jsonl` 随之重生成（只多这一个字段，`--ignored regenerate_golden_traces`）。
* **驱动 `switch_in`**：目标是"第一顺位"，被拒就**读那句话**、走到下一个有气力的行
  （玩家就是这么干的），并把实际生效的行作为返回值；**每一行都被拒**才失败
  （失败信息带全部被拒的行与最后那句话）。
* **驱动 `road_battle` 的兜底分支**：遇到 `phase == "switch"`（不是自己开的换人页）
  按 B 退出来，不再空按 A。

**验证（take-1 的补档）**：单段 `--from m28_indigo --until m31_lostelle --write-set`
**PASS 94.4 s / 25 战 / 0 白屏 / `reached ["m29","m30","m31"]`**（`/tmp/m1079/gates/tail.log`），
并把 `m31_lostelle` 写进档集（37123 bytes、`ce2c47f9709f`）。

**take-2（整趟重抓）把同一个死点复现了，而且暴露出更深的一层**：抓档是**确定性**的
（m01…m28 又逐档与 take-1 同 sha），所以同一个换人页面在同一个地方出现 —— 这次
`switch_in` 的"换一行"兜底救活了它，但落到**死循环**（`/tmp/m1079/gates/capture2.log`
末尾 2511 行）：

```
[road] the lead is back in (party row 3)
[battle] the party row 2 was refused (ODDISHAAAA has no energy)
```

**根因：驱动自己的花名册（`BattleRoster`）在这场仗里认错了行** —— 它以为队长在
第 2 行（实际是**已倒的 ODDISH** 那一行），于是每回合都试图换一个倒下的怪进来
（被拒绝 → 兜底换了另一个 → 模型又以为队长还在场下 → 再来一次）。**驱动不该猜**：
战斗跑在队伍的**克隆**上，`AutoSwitchBackup` 与每次换人都会 `party.swap(0, i)`，
而调试状态里的 `party` 是**上阵前冻结的那一份**。

**修法（take-3，仍然不放宽断言）**：
* **端口侧（只加调试面）**：battle 的调试状态再补一份**战斗自己那份队伍**
  （`battle.party = [{sp, hp, max}, …]`，按换人页的行序），由
  `Battle::debug_party_rows_dbg` 提供 —— 名字与换人页的拒绝语同源（`display_name`），
  行序就是页面上的行序。
* **驱动 `road_battle`**：换回队长时**目标行从这里读**（找到队长的行、确认它在台上/场下、
  有没有气力），模型只当兜底；`expect_switch` 仍然记"实际生效的行"。这样
  ①不会再把倒下的怪当成目标，②换人成功后 `active` 立刻等于队长，循环自然消失。
* `assets/golden/sight.jsonl` 再重生成一次（多 `switch_msg` 与 `battle.party` 两个字段）。

**验证**：单段 `--from m28_indigo --until m29_game_clear` **PASS 49.1 s / 5 战 / 0 白屏 /
`reached ["m29"]`**（`/tmp/m1079/gates/leg2.log`）；整趟 take-3 见 §5.3。

### 5.3 整趟重抓（take-1/2/3）的账

| 趟 | 链 PID | 起 | 果 |
|---|---|---|---|
| take-1 | 链 73436 | 03:42 | 抓档 **28/31**（m01…m28 逐档与抓前快照同 sha），m29 死在**驱动的换人死锁** → §5.2 的第一版修法 |
| take-2 | 链 38078 | 07:00 | **28/31**（同样逐档同 sha），m29 把死锁变成了**死循环**（2511 行「row 2 refused」）→ §5.2 的第二版修法（目标行改读战斗自己那份队伍） |
| take-3 | 链 97572 | 10:17 | **28/31**，m29 的梯子 **24 次尝试全部白屏**（`bag []`、money 0）——这一次是**骰子**，不是驱动 |
| 并行门/电池 | 链 6937 | 13:32 | **36/36 段 = 31/31 里程碑 PASS**（714.6 s）→ 电池 **22 阶段全 PASS**（41 分 58 秒）|

take-3 的证据：`capture3.log` 里**没有**一次 "the switch never resolved"、也没有循环
（`refused` 只出现 2 次，都被"换一行"接住了，"the lead is back in" 正常打印）；死在
`m29_game_clear: Whiteout` —— 联盟梯子这一条腿在**这一串骰子**下就是打不过
（M1062/M1068 的 `M29_BOOST` 调优、M1062 的补货梯子都在，24 次把 100 瓶/100 发 X 打空）。

**补档**：`--from m28_indigo --until m31_lostelle --write-set`（**该机制就是 M1074 为
"整趟在某边界死掉、用本段补齐"留的**）：**PASS 94.4 s / 25 战 / 0 白屏**，把 m29（含
四个子边界）与 m30/m31 写回档集。**注意换段即换串**：分段跑的 draws 从 0 起，
与整趟那条流不同相（M1074 §6.10 量过同一条性质），所以"整趟死在 m29、分段过"是
**同一棵树上的两个骰子流**，不是矛盾。

**这条腿的门控口径**（写清楚，免得下一片误读）：抓档的**线性** 28/31 是这一串骰子的
结果；**档集是完整的**（m01…m31 + 全部子边界，且 m01…m28 与基线逐字节相同、
m29…m31 来自同一天的分段补档，对拍见 §5.4）；并行门的 36 段与电池的 `playthrough`
阶段都是**分段**跑（各段自己的骰子流），它们才是"这条链能不能走完"的门控。

### 5.5 m31 腿自己的两处等待（并行门 seg36 抓出来的）

并行门第一次跑到 seg36（`m30_sevii_first_trip → m31_lostelle`）时 **FAIL 143.1 s**
（26 战、0 白屏）：状态显示 `mode: "menu"`、`script: …_Lostelle`、`locked: true`、
`notice: "CHARIZARD wants to learn HEAT WAVE! But CHARIZARD already knows four moves."`
—— Berry Forest 那场野生战里主将升了级，端口的**学招询问**（`ask_learn_move` →
`open_select_move_summary`，`phase: "summary"`）把脚本停住了，而**腿自己的等待循环只认
`mode == "dialog"`**，于是空转到超时（"the rescue never landed its flag"）。

**修法**：腿的五处等待循环补上"**不是框的屏幕**"的那一支 —— `mode in ("menu","name",
"evolution","warp")` 交给既有的 `clear_prompts(g)`（按 B 退出），**框仍然是单次 A**
（这里特意不用 `clear_prompts` 的 `interact()`：它会把整个交互走完，而水手那句
`message` 的同一个 A 正好会翻开它下面的 `multichoice`，一次就把船开走了 —— 修法的
中间一版正是这么死的，`leg5.log`）。修后：`--from m30_sevii_first_trip --until
m31_lostelle` **PASS 37.7 s / 26 战 / 0 白屏**（`/tmp/m1079/gates/leg6.log`）。

### 5.4 对拍（抓前快照 `/tmp/m1079/ckpt-before`，88 档）

抓前 `cp -a` 的快照（88 档）与最终档集（89 档）逐档 sha256 比对：

| | 数 | 明细 |
|---|---|---|
| **SAME** | **81** | `m01_boot` … `m28b_victory`（m01…m28 的每个里程碑与每个子边界）**逐字节相同** —— 三次抓档都是 |
| DIFF | 7 | `m29_game_clear`、`m29a_lorelei`、`m29b_bruno`、`m29c_agatha`、`m29d_lance`、`m30_sevii_first_trip`（06:58–06:59 的 `--write-set` 补档段重写）、`manifest.json`（按 88 档重建，`command` 里写明"capture3 + 补尾"） |
| ADDED | 1 | `m31_lostelle.json`（新里程碑，37123 bytes、`ce2c47f9709f`；快照里没有） |
| MISSING | **0** | 快照里的 88 档在新档集里都在 |

四个终点的落位：`m28_indigo` `IndigoPlateau_PokemonCenter_1F (13,12)`、
`m29_game_clear` `PalletTown (4,8)`、`m30_sevii_first_trip`
`OneIsland_PokemonCenter_1F (14,7)`、**`m31_lostelle` `TwoIsland_JoyfulGameCorner (5,6)`**。

### 5.7 线性抓档为什么停在 28/31（**拼接档集的账，如实标注**）

作业单要的是"线性 31/31 + 全部子边界"。本片**三次整趟**都停在 **28/31**，而且三次
**m01…m28 逐字节相同**（说明这不是"抓歪了"）：

1. take-1：m29 死在**驱动缺陷**（换人页被拒后原地打转）；
2. take-2：同样 28/31 —— 第一版修法把死锁换成**死循环**；
3. take-3：驱动缺陷都没了（日志里零 `the switch never resolved`、零循环，2 次拒绝被
   "换一行"接住），死在 **m29 梯子 24 次全白屏**：这一串骰子（1275 s 的联盟链，从 m01
   累积的 draws）就是打不过，100 瓶 HYPER POTION / 100 发 X_ATTACK / 10 个 REVIVE
   在 24 次里打空（`bag []`、money 0）。

**判性质：这一条是 M1062/M1068 早就量过的"梯子高方差 + 同档同流"**（
`docs/regression-m1074/notes.md` §6.10/§6.11：存/读档不带 rng，抓档从 m01 起的 draws
是一条固定流；tail2/tail3 从 `m28_indigo` 起跑就是 24 连败，而 take-17 的整趟首轮全过）。
本片的 take-3 与 take-1 的**同一条流**、同样的死法，只是这次驱动不再掩盖它。

**处理**：用 `--write-set` 的**尾段**（`--from m28_indigo --until m31_lostelle`，
M1074 为"整趟在某边界死掉、用本段补齐"留的机制）把 m29（含四个子边界）+ m30 + m31
补齐 —— **PASS 94.4 s / 25 战 / 0 白屏**；m01…m28 与抓前快照逐字节相同（§5.4），
新增只有 m31。**为什么不再重抓一整趟**：①同一棵树、同一条 walk 的抓档是**确定性**的
（三次 m01…m28 同 sha 已证），重抓会得到同一条 draws 流、同一个 m29 死法；换串只能改
驱动（给 m29 加 m25 那样的"抽签仪式"），而那会让已经跑绿的**并行门/电池作废**（它们
跑的就是当前这棵树）；②档集的用途是喂并行门与电池，两者都已 **31/31 / 22 阶段全过**，
且分段跑的每一段都是**新进程**（draws 从 0 起），本来就不依赖线性那条流；③manifest
里 `command` 写明了"capture3 + `--write-set` 补尾"，口径不是"伪装成一次线性通关"。

**留给下一片的一手**（若某片必须线性 31/31）：给 m29 的梯子加换串仪式 —— 高原边上就是
Route 23 的水（**水上一格 = 1 draw**，`docs/regression-m1074/notes.md` §6.5 量过），
第 2 次尝试起"下水走 N 格"即可换流；代价是改驱动后并行门与电池都要重跑一遍。

### 5.1 覆盖核对

| | 改前 | 改后 |
|---|---|---|
| 对象 runnable | 1235 | **1238**（+3：两处 Lostelle + Daddy） |
| 非可跑缺口 | 15 | **12**（少的三条正是那两个 `BufferBigGuyOrBigGirlString` 与 Daddy 的 `messageautoscroll`） |
| 地图脚本 runnable | 185 / 209 | **192 / 209**（+7） |
| 命令支持面 | 146 | **151**（+5） |
| runnable 脚本可达文本 | 1677 | **1698** |

新增可跑的地图脚本七条：`TwoIsland_JoyfulGameCorner_OnFrame`、`CableClub_OnFrame`、
`ThreeIsland_BerryForest_OnTransition`、`SixIsland_PatternBush_OnTransition`、
`SeafoamIslands_B3F_OnTransition`、`SeafoamIslands_B4F_OnTransition`、
`ThreeIsland_DunsparceTunnel_OnTransition`。
其中**六条真的从数据跑**；**DunsparceTunnel 的那条留在端口自己的地图装载路径上**
（`MAP_SCRIPTS_HAND_WRITTEN` 新增一条，理由见 §6.1）。

---

## 6. 遗留（本片记下、没动的）

### 6.1 Dunsparce Tunnel 的布局闸门（结构性等价，不是漏做）

`ThreeIsland_DunsparceTunnel_OnTransition` 现在**可跑**，但端口不跑它：
`MAP_SCRIPTS_HAND_WRITTEN` 新增一条，理由是**闸门状态不同**——编译行问
`specialvar VAR_RESULT, IsNationalPokedexEnabled`（= `FLAG_SYS_NATIONAL_DEX`，
只有 Oak 的 60 种升级那一幕会举），端口的两个写者（`apply_map_onload` 的
dug-out 块、`start_object` 的 `MoveProspectorToWall` 规则）读的是端口的
战后标记 `national_dex_ready`（名人堂就举）。让数据路径跑会在"过了联盟、还没过 Oak"
的存档上把隧道**收回去**、并把探矿人挪到西半间 —— 两张状态对不上，所以两台写者继续
持有这张图，等 Oak 那一幕落地（那时两个旗标是同一个状态，这条表项可以删）。

### 6.2 `getplayerxy` 在 OnTransition 里的时序

`SixIsland_PatternBush_OnTransition`（本片顺带可跑）用 `getplayerxy` 选逃跑落点
（x ≥ 50 → 右出口），而端口把玩家落位排在 `run_map_script_now("on_transition")`
**之后**（原作 `WarpIntoMap` 是 `SetPlayerCoordsFromWarp` 先于 `LoadMapFromWarp` 的
`RunOnTransitionMapScript`）。端口没动这个顺序（它牵着门口 warp 动画的落位），
所以那条 OnTransition 读到的是**上一张图**的坐标：逃跑落点会在绿径的 45/64 两个出口里
挑错一个。记在这里，给下一次碰 warp 落位时序的片子。

### 6.3 无线小游戏的表

`IsPokemonJumpSpeciesInParty` 端口答 FALSE：`sPokeJumpMons`
（src/pokemon_jump.c:766-830）是六十来种"能跳"的种族表，端口没有这份资产。
它在 `IsWirelessAdapterConnected` 的 FALSE 之后，**到达不了**；要做无线小游戏时
连同 `IsDodrioInParty` 的真表一起补。

### 6.4 `hideobjectat LOCALID_PLAYER`

命令的对象侧是真实现，玩家侧不落状态：端口里玩家不是对象事件（`self.actor`），
而语料里这五处（`data/scripts/cable_club.inc:306/404/792/1069/1249`）**全部**是
"玩家自己走进连线房后隐藏自己"，都在无线网闸后面。真要做连线房得先有"隐藏玩家精灵"
这个状态。

### 6.5 线性抓档的 m29（本片停在这里，下一片可以收）

见 §5.7：这一串骰子下 m29 的梯子 24 连败（驱动缺陷已全修），档集是"take-3 的 m01…m28 +
`--write-set` 尾段"。要线性 31/31 就得**给 m29 的梯子加换串手段**（Route 23 的水：
水上一格 = 1 draw，第 2 次尝试起下水走 N 格），代价是并行门与电池都要重跑。

### 6.6 下一片的边界（照作业单）

* **回关都的收尾**：`OneIsland_PokemonCenter_1F_EventScript_LeaveOneIslandScene`
  （四格门在 `VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F == 2`，正是 m31 留下的那个值）
  → `FLAG_HIDE_ONE_ISLAND_POKECENTER_BILL` + `VAR_MAP_SCENE_CINNABAR_ISLAND, 3` +
  `EventScript_SetSail` 送回**红莲**。本片把四格接进了派发表（可跑、可触发），
  但**没有腿**走它 —— 这是下一段自然的开头。
* **Oak 的 60 种捕获**：`national_dex_ready`（名人堂）与 `FLAG_SYS_NATIONAL_DEX`
  （Oak 那一幕）两态合一之后，§6.1 的表项就能删，Dunsparce 隧道与 Celio 的
  全国图鉴请求才会走成同一条链。
* **二/三岛店面与人物**：`TwoIsland_House` 的招式狂人
  （`ChooseMonForMoveRelearner`）、Cape Brink 的御三家教室
  （`HasLearnedAllMovesFromCapeBrinkTutor`）、四岛的贴纸男、五岛的蛋先生等，
  仍是缺口表里的 12 条。

---

## 7. 改动文件

| 文件 | 改了什么 |
|---|---|
| `scripts/extract_object_scripts.py` | `SUPPORTED` +5 命令、`SPECIALS` +9 special |
| `assets/scripts/objects.json`、`map_scripts.json` | 重新生成的编译表（+3 对象可跑、+7 地图脚本可跑） |
| `scripts/verify_script_coverage.py` | 校准注入故障 `hideobjectat` → `seteventmon` |
| `crates/firered-app/src/game.rs` | 五个命令、九个 special、`run_coord_script` 两张图、`MAP_SCRIPTS_HAND_WRITTEN` 一条、`token_value` 的 `USING_*`/`LINKUP_*`、删五处手写戏、`STORY_WARPS` 的注释口径、battle 调试状态 +`switch_msg` +`battle.party`、8 条新单测 + 2 条改写 |
| `crates/firered-app/src/battle.rs` | `debug_switch_msg_dbg`（换人页的拒绝语）与 `debug_party_rows_dbg`（战斗自己那份队伍），都只进调试面 |
| `assets/golden/sight.jsonl` | 随调试状态重生成（多 `switch_msg` 与 `battle.party` 两个字段） |
| `crates/firered-data/src/object_scripts.rs` | 回退样例测试改钉 `seteventmon` |
| `scripts/frlg.py` | `switch_in`：被拒的行换一行（返回实际生效的行）、不再原地空按 |
| `scripts/playthrough_frlg.py` | m31 腿（六站、四个 helper）、MILESTONES/MILESTONE_FNS 登记；`road_battle` 三处（目标行改读 `battle.party`、换人页 B 退出、`expect_switch` 用实际生效的行）；m31 腿五处等待循环补「非框屏幕」支（学招/命名/进化/过门）与 `sailor_sail` 的档期 |
| `scripts/playthrough-plan.json` | 新增 `m30_sevii_first_trip → m31_lostelle` 一段 |
| `scripts/content_regression.py` | 内容用例 `sevii-lostelle`（第 42 例） |
| `scripts/playthrough-checkpoints/` | `m31_lostelle` 新增；`m29*`/`m30` 由补档段重写；`manifest.json` 按 88 档重建（`command` 记 "capture3 + `--write-set` 补尾"） |
| `docs/PROGRESS.md`、`docs/TEST_REGRESSION.md` | 同步 |

没有提交、没有推送；`.kimi-code/*`、`save.json`、`codex-*` 一律未动。
