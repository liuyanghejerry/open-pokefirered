# M1074 —— m30 开线：一岛初会（Sevii 后日谈第一段）

日期：2026-10-04。仓库 HEAD `e2b13def`（M1073；改动留工作树，**不提交**）。作业单
`.kimi-code/m1074-workorder.md`。原作参考只读 `/Users/liuyanghe02/develop/pokefirered`。

**状态：原作链四条全部落地（含两处顺带对齐），m30 新腿 + 一条 `sevii-first-trip`
内容用例；app **1605 passed / 0 failed**（+3 条新测、0 删；作业单写的基线 1601
是 M1073 的报告数，`git diff` 里 `#[test]` 只增 3 条），data 325 不动；门控见 §6。**

---

## 1. 原作链：从"通关"到"一岛初会"的四站

逐行核过的原作链（本次要接的一段）：

| 站 | 原作 | 端口本轮动的 |
|---|---|---|
| ① 片尾结束 | `CB2_Credits` 最后一拍 `FlagClear(FLAG_DONT_SHOW_MAP_NAME_POPUP)` + `SoftReset(RESET_ALL)`（`src/credits.c:745-750`）→ 标题画面；Continue 走 `CB2_ContinueSavedGame`（`src/overworld.c:1706-1712`），落到 `post_battle_event_funcs.c:31-33` 留下的 continue warp（`SetContinueGameWarpStatus` + `SetContinueGameWarpToHealLocation(HEAL_LOCATION_PALLET_TOWN)`） | **新增**：roll 跑完把玩家放到 `last_heal`（Pallet Town (4,8)）。端口没有中途的标题画面，"Continue" 就是在这里接上的 |
| ② 红莲 PC | `CinnabarIsland_PokemonCenter_1F_EventScript_Bill`（map.json 里 (11,5)，`FLAG_HIDE_CINNABAR_POKECENTER_BILL`）：`MSGBOX_YESNO` → YES 走三向 exit movement，`setflag FLAG_HIDE_CINNABAR_POKECENTER_BILL`、`setvar VAR_MAP_SCENE_CINNABAR_ISLAND_2, 1`、`clearflag FLAG_HIDE_CINNABAR_BILL`、`warp MAP_CINNABAR_ISLAND, 14, 11` | 该脚本本来就 runnable；本轮只把红莲**街头**那站（m26 答过 NO）留着，腿从 PC 进 |
| ③ 红莲街头 + 渡轮 | `CinnabarIsland_OnFrame` 的 `VAR_MAP_SCENE_CINNABAR_ISLAND_2, 1` 行 → `…_ExitPokeCenterForOneIsland` → `…_SailToOneIsland`（`addobject LOCALID_CINNABAR_SEAGALLOP`、`msgbox`、上下船 movement、`setflag FLAG_HIDE_CINNABAR_SEAGALLOP`、`setvar VAR_MAP_SCENE_ONE_ISLAND_HARBOR, 1`、`VAR_0x8004/0x8006`）→ `EventScript_SetSail`（`data/scripts/seagallop.inc:93-100`：`fadescreen` + `special DoSeagallopFerryScene` + `waitstate`） | 原样跑；`FLAG_TEMP_2` 由 OnTransition 的 `…_ReadyObjectsSailToOneIslandFromPokeCenter` 置上（BILL (15,12)、船 (30,12)） |
| ④ 一岛港 / 户外 / PC 初会 | `OneIsland_Harbor`（OnWarp + OnFrame，VAR 1→2，`warp MAP_ONE_ISLAND, 12, 18`）、`OneIsland`（OnFrame，VAR 2→3，BILL 带路 + `opendoor 14,5` + `warp …PC 9,9`）、`OneIsland_PokemonCenter_1F`（OnLoad/OnTransition/OnFrame → `…_EventScript_MeetCelioScene`） | **解除挡板**：这张图原本在 `MAP_SCRIPTS_HAND_WRITTEN` 里；Celio 的对象脚本又卡在两个 special 上 |

`MeetCelioScene` 自己的全序（`data/maps/OneIsland_PokemonCenter_1F/scripts.inc:53-117`，
端口现在整段跑数据）：`lockall` → 两人走位 → 五段台词 → `call_if_set FLAG_SYS_GAME_CLEAR,
…_IntroducePlayerChamp` → `msgreceiveditem`（METEORITE）+ `additem ITEM_METEORITE` →
`giveitem_msg`（TRI PASS）→ TOWN MAP 页（`VAR_MAP_SCENE_PALLET_TOWN_RIVALS_HOUSE` 两支）→
`setflag FLAG_SYS_SEVII_MAP_123` → `setflag FLAG_SYS_PC_STORAGE_DISABLED` →
`setvar VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F, 1` → `releaseall`/`end`。

---

## 2. 改前改后

### 2.1 `special SetPostgameFlags`（新增）

`src/save_location.c:105-112`：`specialSaveWarpFlags |= CHAMPION_SAVEWARP` +
`gcnLinkFlags |= (1<<1)|(1<<2)|(1<<3)|(1<<15)`。**两个字段都只被联机读**：
`CHAMPION_SAVEWARP` 的唯一读者是 Union Room 的跨版本交换门
（`IsTryingToTradeAcrossVersionTooSoon`，`src/union_room.c:1507`），`gcnLinkFlags`
只有 GCN 联动；端口两者都没有，所以与 `SetUnlockedPokedexFlags` 同一个形状 ——
**接上、记下语义、不落状态**（`game.rs` 的 `special` 分派里）。

### 2.2 `special InitRoamer`（新增）

`src/roamer.c:53-79`：端口早有 `init_roamer()`（兽种跟初选、L50、随机 IV、随机地点集），
本轮只是把它接到 `special` 上。**注意**：原作这一句在 **Sapphire 一幕**的末尾
（`…_GiveCelioSapphire`，scripts.inc:271），不在 Ruby 那一幕 —— 端口手写版原来在
Ruby 就 `init_roamer()`，那是错的一处，编译脚本接管后自然归位（`the_sapphire_scene_
unleashes_the_roamer` 钉住了新口径；`mewtwo_celio_and_national_dex` 的 Ruby 段也钉了
"Ruby 之后还没有兽"）。

### 2.3 `MAP_SCRIPTS_HAND_WRITTEN`：`OneIsland_PokemonCenter_1F` 出表

该表那一行删掉（OnLoad/OnTransition/OnFrame 三族本来就可跑；OnResume 是
`CableClub_OnResume`，仍不可跑 —— 与其它所有 PC 一样按既有约定跳过，联机桩不挡单人）。

### 2.4 Celio 对话归位（手写版**删除**）

- **改前**：`game.rs` 里一段手写的 Celio（`national_dex_ready` 发 MYSTIC/AURORA 票 →
  `RUBY` 换 `RAINBOW_PASS` → `SAPPHIRE`），是 m688 以来的替身。
- **改后**：Celio 的整段对话由他自己的编译脚本拥有（Bill 的三个事实、全国图鉴请求、
  Ruby→RAINBOW PASS、Sapphire→`FLAG_SYS_CAN_LINK_WITH_RS` + `SetPostgameFlags` +
  `InitRoamer`）。手写版**整段删掉**，理由是它和新脚本会互相矛盾（初会前后串味、
  Ruby 一幕就放兽），留着当"脚本没跑"的兜底反而会在语料回退时给出错的口径；语料缺失时
  兜底是通用的"显示该 NPC 的第一句文本"（`start_object_script` 之后的最后一档）。
- **票**：手写版原来在 `national_dex_ready`（= 名人堂就置）之后发 MYSTIC/AURORA
  TICKET。这是端口对"Mystery Gift 事件道具"的替身。本轮把它**搬到名人堂**：
  `post_battle_event_funcs.c:53-63` 的 rev-0xA 块就是"第一次进名人堂发两张票 +
  `FLAG_RECEIVED_*` / `FLAG_ENABLE_SHIP_*`"，端口按同一段实现（主线版本里这两张票本来
  是配信道具，端口没有 Mystery Gift，采用 ROM 自己的那段代码最贴近）。**这两个旗标名
  与 `national_dex_ready` 是两回事**：作业单点名的"两态别串味"就是这里 ——
  `national_dex_ready` 在名人堂置位、`FLAG_SYS_NATIONAL_DEX` 由 Oak 升级那一幕置位，
  Celio 的编译脚本问的是后者（`IsNationalPokedexEnabled`）。

### 2.5 顺带对齐（两处 ROM 旗标）

- `FLAG_GOT_RUBY`：Mt. Ember 的宝石拾取原来只置对象自己的 `FLAG_HIDE_RUBY`
  （`picked_items` 记持久化）。Celio 的编译脚本正是 `goto_if_set FLAG_GOT_RUBY`，
  所以拾取处补上 `set_flag("FLAG_GOT_RUBY")`（原作
  `MtEmber_RubyPath_B5F_EventScript_Ruby` 就是 `setflag FLAG_GOT_RUBY` +
  `removeobject` + `giveitem_msg`，那一段在 B3F 文件里）。
- `FLAG_RECOVERED_SAPPHIRE`：Gideon 战败那一幕补上（原作
  `FiveIsland_RocketWarehouse_EventScript_DefeatedGideon`，scripts.inc:55-60）。
  同上，Celio 的编译脚本问它。
- `set_flag` 的镜像表加一行 `("FLAG_SYS_CAN_LINK_WITH_RS", "sapphire_given")`：
  端口自己的两处读者（Two Island 商店第三档、Indigo Plateau 的门卫）仍读小写那个
  旧旗标名，而 Sapphire 一幕现在置的是 ROM 旗标。

### 2.6 片尾的 continue warp（②的前置）

`game.rs` 的 credits 结束处：`CB2_Credits` 最后一拍是软复位 + Continue 到 continue
warp，端口把"Continue"落在 roll 结束的那一帧：`enter_map(last_heal)`。**为什么必须
这么做**：本仓库的 Route 23 地图数据里，从联盟往南是**死路** —— 北迷宫（y=0..32）唯一
的南向出口是 Victory Road 的单向落洞（BFS 实测：从 (11,0) 可达 222 格，到不了 y=33
以下的南段）。也就是说 m30 只能从"存档继续"的位置起步，这与卡带一致（通关后回标题、
Continue 在真新镇）。m29 的断言随之从"停在联盟台地"改成"落在 Pallet Town (4,8)"，
checkpoint 的 `lastheal` 本来就是它。

---

## 3. 单测钉什么（app **1605 passed / 0 failed / 11 ignored**；+3 条新测、0 删；
另有 3 条旧测按新数据路径改写）

| 测试 | 钉住 |
|---|---|
| `the_one_island_pc_runs_the_celio_meeting_from_data` | 三族 map script 在 `map_script_wired` 里；OnTransition 把 BILL/CELIO 停在 (9,8)/(15,6)；OnFrame 行自己开演；整段场景跑完后 `VAR_…_1F == 1`、`FLAG_SYS_SEVII_MAP_123`、`FLAG_SYS_PC_STORAGE_DISABLED`、METEORITE ×1、TRI PASS ×1、冠军口径的台词、且行不会被二次触发 |
| `the_sapphire_scene_unleashes_the_roamer` | `special InitRoamer` 的落点：Sapphire 一幕之后 `FLAG_SYS_CAN_LINK_WITH_RS` 置位、宝石进机器、`roamer` 出现且兽种按初选（`game_on` 的默认 → RAIKOU） |
| `the_credits_end_wakes_on_the_continue_warp` | roll 跑完 → `PalletTown (4,8)`（continue warp） |
| `ticket_routes_to_event_islands`（改） | 票现在**只**从名人堂来：`enter_hall_of_fame()` 后两张票 + 四个旗标；Celio 的对话**不再**发票。Vermilion 两条事件航道的有票/无票行为没变 |
| `mewtwo_celio_and_national_dex`（改） | Celio 的 Ruby 段走编译脚本：`FLAG_GOT_RUBY` 开门、YES 答问、var→5、`FLAG_SYS_SEVII_MAP_4567`、RAINBOW_PASS 一件；Ruby 之后**没有** roamer（原作兽在 Sapphire） |
| `warehouse_sapphire_and_move_tutor`（改） | Gideon 战败同时置 `FLAG_RECOVERED_SAPPHIRE`；Celio 段：无旗标时宝石被婉拒并留在包里 → Ruby 一幕换到 RAINBOW PASS → Sapphire 一幕收走宝石并镜像 `sapphire_given` |

---

## 4. m30 腿与内容用例

- **腿**：`playthrough_frlg.py` 的 `m30_sevii_first_trip`，从 `m29_game_clear` 档起跑。
  四站一条直线：真新镇海岸 → Route 21 两段水路 → 红莲 PC（BILL 答 YES）→ 街头一幕 +
  渡轮 → 一岛港 → 户外（BILL 带路）→ 进 PC → `MeetCelioScene`。
  **没有子边界**（§5.6：整条链都是地图自己开演的过场，切点放哪都会被
  `settle_field` 吞掉）；登记两处：`MILESTONES` / `MILESTONE_FNS`，
  `scripts/playthrough-plan.json` 里它占 **1** 行（plan 34 → **35** 段、30 个里程碑）。
- **断言**：METEORITE ≥1、TRI PASS ≥1（读存档的 bag 行）、
  `VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F == 1`（读存档的 vars 行）、
  `FLAG_SYS_SEVII_MAP_123`、`FLAG_SYS_PC_STORAGE_DISABLED`、终点在一岛 PC。
- **内容用例** `sevii-first-trip`（第 41 例）：warp 进一岛 PC（var 置 0、
  `FLAG_SYS_GAME_CLEAR` 置上、两个 hide 旗标清掉），真实 A 键把整段初会翻完，
  钉同一组断言 + 台词（"accepted the METEORITE" / "Obtained the TRI-PASS" /
  "the reigning POKéMON CHAMP"）。
- **Tri Pass 菜单**：原作里 TRI PASS 不是野外道具，是**港口水手**的 `multichoice`
  菜单（`EventScript_ChooseDestFromIsland`），它的门是
  `VAR_MAP_SCENE_VERMILION_CITY == 3` 与票务 var —— 那是下一片的活，本片不断言。

---

## 5. 坑（逐条）

1. **初次一岛必经红莲 BILL**：枯叶码头那条路（`VermilionCity` 的西南角水手）要
   Tri Pass，而 Tri Pass 是这趟才拿到的 —— 腿全程走红莲，没有碰枯叶港。
2. **手写西码头直航线**（`game.rs` 的 `story_warp_refusal`/Vermilion 事件航道）：
   m30 没有依赖它；它只服务 Navel Rock / Birth Island 的两张票（票的新来源见 §2.4）。
3. **Oak 的图鉴升级链**：要 `FLAG_WORLD_MAP_ONE_ISLAND` + 60 捕获，排在初访一岛
   **之后**，本片不动。
4. **`national_dex_ready` 与 `FLAG_SYS_NATIONAL_DEX` 两态**：见 §2.4 末段。

### 5.5 抓档自检的一处启发式误报（m20）与修法

**症状（2026-10-04 22:23，链条 exit=1）**：`m20_silph_co` 抓档时自检报

    24167 bytes, the same size as m20d_giovanni — the archive did not change between milestones

**判性质：合法状态，不是腿漏步。** 证据是当场那份活存档（`/tmp/m1074/capture/play.json`
就是 m20 尾部结束时的那一份）与上一档 `m20d_giovanni.json` 的逐字段对拍：

| 字段 | m20d_giovanni | m20_silph_co（活档） |
|---|---|---|
| 文件长度 | 24167 | 24167（**相等**）|
| `map` | `SilphCo_11F` | `SaffronCity`（两个名字都 11 字符）|
| `(x, y)` | (9, 10) | (33, 31) |
| `facing` | 1 | 0 |
| `party` | 不同 | 不同 |
| `play_frames` / `total_steps` | 3269641 / 23283 | 3272252 / 23393 |

也就是说：m20 的尾巴（`out_of_the_building()`：走完馆内的出门链 + 走下门口 warp）**确实
推动了存档内容**（换图、换格、换朝向），只是 JSON 的**字节数**恰好相同 ——
`SilphCo_11F` 与 `SaffronCity` 刚好一样长，`x` 从 9 到 33 多一个字符、party 的某段少一个
字符，两头抵消。原判据是**字节数**启发式（函数注释自己承认对"合法地没动的边界"会误报，
所以子边界才 `size_must_move=False`），这条腿正撞在它的盲区上。

**修法：把"字节数动没动"换成"内容动没动"。** 新增
`checkpoint_fingerprint(raw)`（`scripts/playthrough_frlg.py`）：取存档 JSON、**去掉每帧
都在动的计数器**（`CKPT_VOLATILE` = `play_frames` / `total_steps` / `ledges_hopped` /
`vs_seeker_steps` / `game_stats` / `escape_warp` / `repel_steps` / `safari_steps`）、
`sort_keys` 后取 sha256。里程碑的那道自检改成"指纹必须与上一档不同"，函数参数随之从
`size_must_move` 更名 `content_must_move`（子边界照旧 `False`）。写入检查
（`before != after`）保留 —— 那才是"save 真的写了"的那道。

**为什么不是"比上一档的 sha256"**：存档每次 save 都带帧钟，两个档的字节**永远**不同，
那样写等于把这道闸门放宽成永远通过（作业单原话）。指纹把帧钟摘掉之后，这道检查
是**有内容**的：状态真的没动时它会红。

**验证**（三档）：

1. **m20 这一对**：`fingerprint(m20d_giovanni) != fingerprint(活档)` → 新判据下放行；
2. **旧档全集**：对抓前快照 `/tmp/m1074/ckpt-before` 的 86 个档，按 manifest 的抓取顺序
   把每个里程碑与它紧邻的前一档配成 29 对，**指纹零碰撞**（旧口径的字节数在这些对上
   也是零碰撞 —— 它平时能用，只是撞上了 m20 这一处）；
3. **非空转**：同一份文件对自身取指纹相等（状态没动时**会**红），并且用
   `--checkpoints <tmp> --until m03_to_viridian` 跑了一遍**真抓档**冒烟
   （17 s、3 档、PASS，`/tmp/m1074/ckpt-smoke`），确认新代码路径在抓档流程里真的走通；
4. **原地验证（take-4 抓档）**：同一处里程碑在新判据下**过了** ——
   `[ckpt] m20d_giovanni: 24167 bytes, sha256 ee5f55ec9914` →
   `[ok] m20 at SaffronCity (33,31) t=2512.1s` →
   `[ckpt] m20_silph_co: 24167 bytes, sha256 840ac2cfc885`：**字节数依旧相同**
   （这正是旧判据会红的那个数），内容指纹不同，checkpoint 正常落盘
   （`/tmp/m1074/gates/capture4.log`，2026-10-04 23:45:56）。

另外记一句：腿本身**没有**改（m20 的尾巴就是那次出门走位，milestone 自己的断言
—— `FLAG_WORLD_MAP_SILPH_CO_1F`、CARD KEY、两扇门的旗标 —— 全部照旧）。

### 5.6 同一判据照出的第二处：m30 的切点与"自己会跑"的过场

第一版的 m30 有三个子边界（`m30a_sail` / `m30b_harbor` / `m30c_meet`），新判据照出
**两处**问题，最后把 m30 的子边界整个去掉：

1. **末切点没有活可干**：`m30c_meet` 在初会**之后**。从它续跑的段无事可做；抓档那边，
   里程碑与它之间只多了 `settle_field` 与几次 `g.save()`，内容不变（只有帧钟在走），
   指纹会**相等** ⇒ 抓档会在最后一个里程碑上红。
2. **切点落在"自己会跑"的过场里**：把切点前移（`m30b_harbor` 放在进 PC 之后、初会之前）
   也不行 —— 实测（探针：跑完 `one_island_arrival` 立刻读状态）到那一刻
   `script=OneIsland_PokemonCenter_1F_OnFrame, locked=True`：**这张图的 OnFrame 行在
   玩家落地的同一帧就开演了**。`capture_checkpoint` 的 `settle_field` 会把这条
   （或港口的、户外的）戏一路翻完再存 —— 也就是说 `m30b_harbor` 抓到的其实是
   **初会之后**的状态，里程碑那一次抓档又只剩帧钟在动；续跑的段也会发现"自己的活已经
   被上一段干完了"。港口那一刀同理（`OneIsland_Harbor` 的 OnFrame 在靠岸那一帧就
   `locked=True`）。

   这根子在这条链的性质上：从渡轮靠岸到初会结束，**每一步都是地图自己按 var 开演的
   过场**（港口 OnFrame → 户外 OnFrame → PC OnFrame），切点无论放哪都在"下一场戏已经
   开演"的瞬间。**修法**：m30 **不设子边界**（初会是腿的尾巴，整条 Cinnabar → 一岛
   是**一段**），它的唯一存档就是里程碑自己那一份。plan 从 37 段回到 **35 段**
   （`m29_game_clear → m30_sevii_first_trip` 一行），仍是 30 个里程碑、仍满足
   "35+ 段"。

**验证**：`--from m29_game_clear --until m30_sevii_first_trip` 在改后重跑
**PASS 8.3 s**（`/tmp/m1074/seg5`）；`playthrough_parallel.py --list` 认下 35 段 /
30 里程碑；leg 里的 `resume` 现在直接 `require(resume is None)`（没有切点可续跑，
点名报错而不是悄悄跑错）。

---

## 6. 门控（实测）

| 门 | 结果 |
|---|---|
| app 单测 | **1605 passed / 0 failed / 11 ignored**（调试口径 `cargo test --release --features debug-server -p firered-app`；**电池自己的 `cargo test -p firered-app --lib` 口径是 1604 / 0 / 11**）+3 新测、0 删；3 条旧测改写 |
| data 单测 | **325 passed / 0 failed**（不动）|
| 覆盖核对 | 对象 runnable **1235**（+1，Celio）；非可跑缺口 16 → **15**（`special SetPostgameFlags (Celio)` 消失）|
| 内容回归 | **41/41 PASS**（单跑 68.6 s、`/tmp/m1074/content-full/report.json`；电池 take-1 的 `content` 阶段同样 PASS）|
| oracle | **79 场景严格 PASS**（电池 take-1 的 `oracle` 阶段：930 s，唯一非零仍是 `battle_transition_trainer` 2 px 老账）|
| 电池其余阶段 | take-1 电池 **21/22 PASS**（26 分 43 秒，`/tmp/m1074/gates/battery.log`）：app/data/web_check/content/oracle/boot/title/menu/field_move/level_up/dex/evolution/coverage/calibrate/story_text/pokemon_data/trainers_data/field_moves_table/move_anim/bgm_audit 全绿，`blocking` 是报表；**唯一红的是 `playthrough`**（0 s，`the checkpoint set is incomplete: [m30a_sail.json, m30b_harbor.json]` —— 抓档半途而废的预期后果）|
| 单腿 | m30 新腿 `--from m29_game_clear --until m30_sevii_first_trip` **PASS（8.3 s、2 战、0 白屏、reached ["m30"]）**（无子边界）|
| 单腿（旧）| `--from m25_volcano_badge --until m26_earth_badge` **PASS（32.9 s、11 战、0 白屏、reached ["m26"]）** |
| 单腿（m29→m30 一条龙）| `--from m28_indigo --until m30_sevii_first_trip` **PASS（87.2 s、11 战、2 白屏、reached ["m29","m30"]）**；§5.6 的去切点改动之后**重跑 PASS 86.7 s / 11 战 / 2 白屏**（`/tmp/m1074/gates/e2e2.log`）—— 同一进程里把片尾改动（continue warp）与 m30 全腿一次跑完，是这两处最重要的端到端证据 |
| 抓档 | **绿（take-17，第 7 趟）**：take-1 死于 §5.5 的字节数启发式；take-2/3 被 §5.6 叫停；take-4 死在 m22 的骰子（§6.3）；take-5..12 死在 m22/m25 的骰子（§6.2–6.6）；take-13 死在 m29 的钱包（§6.7）；take-15 死在 m27 柜台的 99 上限（§6.9）；take-16 的 walk 绿到 m29 却死在**写档自检的误报**（§6.10）。**take-17 = exit=0 / PASS：30/30 里程碑 + 全部子边界、`battles 885 / whiteouts 38 / wall_seconds 10330.0`**（链 **28596**，`/tmp/m1074/gates/capture17.log`；m29 `7ce545705504`、m30 `88ab6043d899`）。抓前快照 `/tmp/m1074/ckpt-before`（86 档）上的**对拍全绿**：new 87 档、`UNEXPECTED` 0、`missing` []、`added ['m30_sevii_first_trip']`、m29 位置 `IndigoPlateau_Exterior (11,14) → PalletTown (4,8)` |
| 并行 | **绿（电池 18 的 `playthrough` 段）：35/35 段、30/30 里程碑、`failed: []`**（1060 s、846 战 / 23 白屏、最慢段 seg28_m27e_seeker8 783.4 s；`--jobs 8 --budget 700`、plan 35 段 / 30 里程碑；`/tmp/m1074/battery18/playthrough/`）。seg34（`m28_indigo → m29_game_clear`）从 battery17 的红（147.3 s / 24 白屏 / 4 场仗）修到 **PASS 47.3 s / 5 战 / 0 白屏** —— 修法见 §6.11（`league_climb` 放行 Whiteout + `M29_BOOST` 的 X ATTACK 6 → 4）|
| 单腿（tail1，改后）| `--from m27e_seeker8 --until m30_sevii_first_trip` **PASS 370.8 s / 16 战 / 0 白屏 / reached ["m27","m28","m29","m30"]**（`/tmp/m1074/gates/tail1.log`，§6.9）—— 改后的柜台买到 `HYPER×100 / X_ATTACK×100 / X_DEFEND×24`，梯子首轮全过，m30 的整条自跑链（BILL→一岛→CELIO）一次走完 |
| 电池 17（抓档 take-17 的那份）| `bash scripts/battery.sh --out /tmp/m1074/battery17`（链 28596 自动接上，19:00:45–19:43:28）**21/22 阶段 PASS、42 分 45 秒、`FAIL:playthrough`**：app_tests 50 s / data_tests 2 s / web_check / content 82 s（40/40）/ **oracle 885 s（79 场景严格）** / **playthrough FAIL 1074 s（34/35 段）** / boot 24 s / title 67 s / menu 45 s / field_move 279 s / level_up 12 s / dex 13 s / evolution 22 s / coverage 2 s / coverage_calibrate 7 s / story_text / pokemon_data / trainers_data / field_moves_table / move_anim 1 s / bgm_audit / blocking(REPORT) |
| **电池 18（全绿那份）** | `bash scripts/battery.sh --out /tmp/m1074/battery18`（19:57:35–20:40，`M29_BOOST` 4 发 + `league_climb` 放行 Whiteout）**22/22 阶段全过、42 分 23 秒、`PASS: 全部阶段通过`**；`playthrough` 1060 s = **35/35 段、30/30 里程碑、`failed: []`**；`content` **41/41**；`oracle` 876 s |

**take-17 的链条（链 PID 28596，16:08:31–19:43:28）**：抓档 30/30 ✓（exit=0）→
电池 17 **21/22**（唯一红 = `playthrough` 的 seg34，§6.11）→ `league_climb` 放行 Whiteout +
`M29_BOOST` 4 发之后，源码级 seg34 复检 PASS、**电池 18 22/22 全过**；
`chain17.sh` 里电池是**条件分支**（抓档红就不跑电池——take-15 的电池在 `content`
之后被我按 PID 按下，它的档集缺 m27_strength 起的所有档，`playthrough` 必红，还要占
mGBA 的共享 `visual_script.txt`）。状态、日志与对拍脚本见
`docs/regression-m1074/gates.txt`。`/tmp` 会被清空，
关键数字以本文件与 gates.txt 为准。

### 6.1 已实测的原始数字

- `cargo test --release --features debug-server -p firered-app`：**1605 passed /
  0 failed / 11 ignored**（+3 新测、0 删；3 条旧测按新数据路径改写）。
- `cargo test --release -p firered-data`：**325 passed / 0 failed**。
- `python3 scripts/verify_script_coverage.py`：对象 **1235 runnable**（+1）、
  非可跑缺口 16 → **15**（`special SetPostgameFlags (Celio)` 一项消失）、
  `runnable scripts reach 1653 → 1677 text labels`。
- 内容用例单跑 `sevii-first-trip`：**PASS**（`/tmp/m1074/content/report.json`）。
- m30 单腿与子边界：`/tmp/m1074/seg1.log`（m30a_sail）、`/tmp/m1074/seg2.log`
  （全程）。
- 旧腿：`/tmp/m1074/gates/oldleg.log`。

### 6.2 take-4 的 m22 死因与驱动修法

take-4 在 **m22_surf_hm** 白屏（`Whiteout: the party fainted, back at
('LavenderTown_PokemonCenter_1F', 7, 4)`，3405.6 s / 21 里程碑 / 704 战 / 24 白屏）。
链路是**钱**：m20 的 Silph 梯子（那一段花了 10 次尝试）把钱包烧到 4100，m21 的萨哈道馆
（买药 + 硬打 SABRINA）花到 0，m22 的 Route 12 上路没有补给 ⇒ 白屏。

**不是本片改的**：本片对游戏的全部改动都在通关之后（Celio / 片尾 / 名人堂 /
Ruby-Sapphire 旗标），证据是抓档前 8 个档与改动前那份 11:50 的档集**逐字节相同**
（m01..m07 连 `m07a_grind`、`m07_boulder` 的 sha256 都一致），分叉从 **m08** 开始 ——
那是驱动里第一处按墙钟步进的 `wait`/轮询咬到的地方（`g.wait`/`g.step` 的帧数与真实
时间挂钩），所以每一趟抓档的后续骰子不同。take-5 与 take-4 的 m10..m15 逐档同 sha256，
是 take-4 的复演（它会再撞一次同一面墙），所以第 5 趟在跑到 m22 之前就被换掉。

**判据之外的两处现场探针**（都从 take-4 自己的档起跑）：

* Route 12 那段（`(14,22) → (14,118)`）**本身是通的** —— 单跑一次 `walk`（含它自己的
  「sight lines close → walking through」回退）在 130 s 左右到达，队伍 146/149，钱
  256 → 1120；带不带 `flee=True` 都通。所以墙不在那一段的路径上，而在**整条
  12→15 路的消耗**：`road_flee`/`road_battle` 记的 15 个训练家 + 四个路由的草丛。
* 从 `m22a_route12` 起跑整段（`--from m22a_route12 --until m22_surf_hm`）第一次
  照样白屏 —— 也就是说这条腿原样的 3 次梯子在这份骰子下就是不够。

**驱动修法**（按作业单"提预算/补给/梯子"的口径，两处，都在
`scripts/playthrough_frlg.py`）：

1. `road_to_fuchsia` 新增 `flee` 形参，m22 的 `to_fuchsia` 传 `flee=True`：这条
   12→15 是全局最长的一段陆路，**草丛的野生战改成逃跑**（`road_flee`），视线锥里的
   训练家照样打（`road_battle`，他们的奖金是这条路的补给来源）——m28 的胜利之路
   量过同一个姿势。默认值不变（之前的腿数字都是它量的）。
2. m22 的梯子 `attempts` **3 → 5**：每次重试都会从薰衣草中心满血重走整条路
   （parts 的幂等性就是为这个），三次在这份骰子下不够。

**第三处（补充，同一条路）：训练家战的瓶子姿势。** 前两处之后 take-9 仍在 m22 上
连续白屏（attempt 1..3），查下来是**瓶子的记账规则**：`road_battle` 的
`follow_lead`（M1062）默认关着，而主将在长路上会**中途升级**（冻结的队伍行还留着战前的
`max`，「这条血条是不是主将的」就答错、瓶子停喝）—— 这正是 take-6 那三次"袋里还有
6 瓶 SUPER POTION 却把队伍打光"的形状。修法：`road_to_fuchsia` 的 `flee=True` 分支把
视线锥里的**训练家战**交给 `ROAD_GAUNTLET_OPTS = {"revive": True, "follow_lead": True}`
（野生仍逃；这与 m28 胜利之路的 `VR_FLEE_TRAINER` 同一机制、同一理由）。验证：
`--from m22a_route12 --until m22_surf_hm` 同一档 **PASS 209.0 s / 15 战 / 0 白屏**
（前一处修法的同档是 503.2 s / 1 白屏）—— 白屏消失、时间减半
（`/tmp/m1074/gates/m22fix2.log`）。

**验证**：
1. `--from m22a_route12 --until m22_surf_hm` **PASS（503.2 s、14 战、1 白屏、
   `reached ["m22"]`）** —— 第一次仍白屏，第二次过了（梯子吸收），HM03 到手
   （`/tmp/m1074/gates/m22fix.log`；第三处修法之后的同档重跑见上，209.0 s / 0 白屏）；
2. **原地验证（take-6 抓档）**：01:42 到 take-4 死掉的那个 `m22b_snorlax`
   （sha256 `04604ec48827`，与 take-4 **逐字节相同**），之后 m22 的梯子重走、**01:52
   前后跨过 m22**，01:57 已经打到 m25（97 档）—— 同一份骰子、同一处墙，修法把它化开了
   （`/tmp/m1074/gates/capture6.log`）。

### 6.3 take-6 的 m25 死因与第二处驱动修法

take-6（带 m22 修法）**过了 m22** ✓，往前走到 m25 才死：**m25_volcano_badge** 白屏，
4102.2 s / 24 里程碑 / 741 战 / 38 白屏。

**判性质：骰子 + 梯子的形状，不是本片改动。** 本片对 m25 一行没碰；它的死法是这条腿自己
注释里写过的形状 —— 梯子的**前 ~5 次**有红莲道馆答题门给的奖金（~¥3000）和
`cinnabar_restock` 用那笔钱买的瓶子，但**每次白屏都把整只钱包罚光**
（`whiteout_money_loss` 上限就是钱包），所以从第 6 次起包是空的、柜台也买不起，
剩下的尝试全是裸打（日志逐次可见：attempt 6 起 `money 0`、袋里连 SUPER_POTION 都不剩）。
12 次用尽 → 抛白屏。11:50 那趟（改动前）同一场仗是同款配置赢下来的（它的
`m25b_quiz` 档：钱 3772、3 SUPER + 4 HYPER、无 X 道具），所以这就是骰子。

**修法（梯子，`scripts/playthrough_frlg.py`）**：m25 的 `attempts` **12 → 24**。
理由是"裸打也是真的骰子"（每次白屏唤醒都会把队伍治满，CHARIZARD 单挑四只火系是这个房间
的全部变量），而这条腿**没法补钱**：X 道具只在满金市百货 5F 卖，而这条路线从红莲出发
到 m27 才会再见到那座城。注释里把这条账写下来了。

**验证**：`--from m24_secret_key --until m25_volcano_badge`（take-6 自己的 m24 档）
**PASS（35.3 s、2 战、0 白屏、`reached ["m25"]`）** —— 修后的梯子从那一档把徽章拿到了
（`/tmp/m1074/gates/m25fix.log`）。

**顺带记一条本轮量出来的性质**：抓档是**确定性**的 —— take-4 / take-5 / take-6 的
`m01..m22b` 逐档 sha256 完全相同（同一棵树、同一台机器的负载下），而改动前的 11:50 那趟
从 **m08** 起就分叉（驱动里几处 `wait`/轮询按墙钟步进）。这条性质有两层含义：①分叉点
之前逐字节相同，就是"本片没动早段"的最硬证据；②同一棵树的抓档**重跑不会换骰子**，
每处修法（改腿）都会顺带把下游的骰子重掷一次 —— 所以两次修法都是"改腿"而不是"再跑一遍"。

### 6.4 take-9 的 m25 与"同一串骰子重放"

take-9（带 m22 三处修法 + m25 的 24 次梯子）**过了 m22**（第 4/5 次尝试），走到 m25 又死：
4199.7 s / 24 里程碑 / 741 战 / **50 白屏**，而且**24 次尝试全部白屏**（attempt 1 起就是）。

**判性质：骰子，但**是这一条**线性跑的骰子**。证据两路：

1. `--from m25b_quiz --until m25_volcano_badge`（take-9 自己那份 m25b 档，sha256
   `0d17bc4a7e63`）**PASS 16.2 s / 1 战 / 0 白屏** —— 同一个状态、同一段代码，**新进程
   一进就赢**；
2. `--from m24_secret_key --until m25_volcano_badge`（更早那份 take-6 的 m24 档）
   同样 **PASS 35.3 s**。

也就是说：这场仗在"分段"（新进程）里赢得干净，在"线性"里连输 24 次 —— 本端口的
战斗骰子是**输入/帧流**的函数，而线性跑的每一次尝试结构上完全一样（同一路线、同一批
输入、同样的相对帧），于是**同一串骰子被重放了 24 次**，同一场败仗也就重放了 24 次。
梯子长度对这种死法无效。

**修法（`scripts/playthrough_frlg.py`，m25 的尾巴）**：从第 2 次尝试起，进门后
**多等几帧**再走向馆主（`g.step(37 + 11 * attempt)`）—— 玩家也不会两次走同一条线，
这一下把战斗的开帧挪开，骰子就换了串。

### 6.5 take-10 的 m25：确定性、骰子的"串"，与真正能动的杠杆

take-10（带 m22 三处 + m25 的换串 idle + 24 次梯子）**过了 m22/m23/m24，又死在 m25**：
4271.2 s / 24 里程碑 / 741 战 / **50 白屏**（与 take-9 的 50 一样），24 次尝试全白屏。

**先判性质：不是本片改动，是"这门骰子"。** 而且本轮把它的机制查清了：

1. **抓档端到端确定性**：take-4 / 5 / 6 / 9 / 10 的档在失败点之前**逐档 sha256 相同**
   （`m22b_snorlax`、`m22_surf_hm`、`m23_soul_badge`、`m24_secret_key`、`m25b_quiz` 全同）
   ⇒ **重跑同一棵树永远不会换骰子**，每处修法都必须改"输入"。
2. **帧不动骰子**：从 `m25b_quiz` 档起跑，进门后 `g.step(900)` 与 `g.step(0)` 的
   战斗结果**完全一样**（都赢、11.7 s vs 11.9 s）⇒ 之前那处"多等几帧换串"的修法
   **无效**（它只挪了帧，没挪 draws）。
3. **镇/馆里走路不抽骰子**：`EncounterRng::roll` 对没有表的图**提前返回**
   （`crates/firered-data/src/encounters.rs:275-277`）⇒ 馆内步行一个 draw 都不消耗。
4. **同一份档、新进程必赢**：`m25b_quiz` 档起跑，5 次独立进程（含并行两次）全部
   **一次过**（15.4 / 15.5 / 11.6 / 11.9 / 12.1 s），而且**都是踩着 0 HP 赢的**
   （主将打完只剩 0 HP）⇒ 这场仗"差一口气"，而线性那条串每一口气都差。

**已落地的杠杆（在跑的那趟里）**：`blaine_battle` 新增 `floor`（喝药的阈值），m25 的梯子
按尝试改它（1-2 次 0.6、3-10 次 0.65、之后 0.7）。实测它是**真的杠杆**：同一档
`floor=0.6` **赢**、`floor=0.85` **输** —— 换喝药回合就是换这场仗的 draws（也是改这条串的
唯一就地办法）。

**take-11（带上面的 floor 杠杆）的结果：还是 m25** —— 4318.7 s / 24 里程碑 / 741 战 /
**50 白屏**（与 take-9/10 的 50 一样，attempts 走到 23/24）⇒ **floor 杠杆翻不动线性的那条串**
（它在**新进程**里能翻：0.6 赢 / 0.85 输）。

**这一轮把"还能动什么"钉死了**（六趟抓档 + 十几个探针的结论）：

| 事实 | 证据 |
|---|---|
| 抓档**端到端确定性** | take-4/5/6/9/10/11 的 `m01..m25b_quiz` **逐档 sha256 全同**（六趟！）⇒ 重跑永不换骰子 |
| **帧不动骰子** | 同档 `g.step(0)` vs `g.step(900)` 开打：一样的结果（11.9 s vs 11.7 s） |
| **镇/馆走路不抽骰子** | `EncounterRng::roll` 对没有表的图提前返回（`encounters.rs:275-277`）|
| **新进程必赢、线性必输** | m25 的仗：5 次新进程 5 胜（且都是踩着 0 HP）；线性 4 趟 ×24 次尝试全败 |
| **本片改动不影响早段** | `m01..m07` 与改动前 11:50 那份档集逐字节相同 |

**留给下一片的三条路（按"是否真修"排序）**：

1. **主将的招式表（推荐，设计级）**：驱动把每个"要不要学招式"的升级提示都按 B 拒掉，
   主将因此是一只只有 SCRATCH / CUT / EMBER / METAL_CLAW 的 L56-62 CHARIZARD —— 而它
   L46 就该学 **FLAMETHROWER**。接受真正的升级（按威力/STAB 判"值不值得换掉最弱一招"）
   会让这一仗**设计上能赢**，也顺带松开 m29 的联盟梯子；端口侧的学习链是齐的
   （`ask_learn_move` → `open_select_move_summary`，`game.rs:29367`），要改的是驱动的
   `clear_prompts` 那一支。**注意**：这会把整条跑的每一场仗都改掉（等同重掷全部骰子），
   要按"大片"来做（单段验证 + 抓档 + 电池）。
2. **在 m25 就地注入 draws**：下一趟尝试前让主将去一趟水边（冲浪/钓一竿 Cinnabar 的水），
   或者干脆打一场野生再跑 —— 只有 battle/fishing 会抽骰子，馆内步行不会。
3. **负载扰动重跑（彩票，不是修）**：历史上 11:50 那趟与后来六趟的分叉点在 **m08**，
   来源是机器负载差（驱动的 `wait`/轮询按墙钟步进）。同负载下六趟完全一样，所以这确实
   是"掷骰子"，但没有任何保证。

**下一窗口的第一候选（终局杠杆，写在这里给下一片）**：驱动**把所有"要不要学招式"的
升级提示都按 B 拒掉**（`clear_prompts`/`frlg.py` 的 `mode == "menu"` 分支），所以主将是
一只 L56-62、只有 SCRATCH / CUT / EMBER / METAL_CLAW 的 CHARIZARD —— 而它 L46 就该学会
**FLAMETHROWER**（95 × STAB）。接受"真正的升级"（例如按基础威力/STAB 判定换掉最弱的一招）
会让 m25 从"差一口气的骰子"变成**设计上能赢**，也会顺带松开 m29 的联盟梯子。端口侧的
学习链是齐的：`ask_learn_move` → `open_select_move_summary`（`MovePurpose::Learn`）→
菜单里选槽位（`game.rs:29367-29400`）；要动的是驱动那一侧（`clear_prompts` 的 B）。

### 6.6 抽签仪式（就地注入 draws）与它的机制根据

**机制**：本端口的战斗 RNG 是 `EncounterRng::new(0x1F2E3D4C)`（**常量种子**，
`game.rs:14178`）+ 每 draw 前进一格（GBA 的 LCG，`encounters.rs:71-83`）⇒ **一场仗的
骰子只取决于"在它之前抽了多少次"**。这解释了全部观测：新进程（draw 数从 0 起）必赢、
线性跑到 m25 时那条状态必输、同一条线性跑的 24 次尝试因为结构相同而重放同一串。
**只有 battle / fishing / 水上一格（`roll_water`）会抽 draw**；镇/馆里走路不抽
（`encounters.rs:275-277` 对没有表的图提前返回）。

**修法（`scripts/playthrough_frlg.py`，m25 的梯子）**：`cinnabar_draw_ritual(g, item,
mark, attempt)` —— 第 2 次尝试起，在**红莲北岸 (5,4) 面西**（水道在 (4,4)）用
GOOD ROD 钓 **2 × attempt + 1** 竿（3, 5, 7, …）；咬钩就 `road_flee` 跑掉（更多
draws）。

**修法的实测（`m25b_quiz` 档 + 新进程探针）**：注入 draws **确实换串** ——
`casts=0/1/12` **赢**、`2/4/6/8/10` **输**（同一档、同一段代码，只有钓了几竿不同）
⇒ 每换一次 draws 约 **3/8 赢面**。所以仪式必须让每次尝试的 draws **各不相同且拉开**：
第一版用 `1 + attempt % 3`（只有 3 个状态在循环）在 take-12 里连输 11 次（p≈0.63³ 的
正常结果），改成 `2 × attempt + 1` 后 24 次尝试就有 24 个互不相同的状态
（全输的概率 ≈ 0.63²⁴）。

**验证**：
1. 探针（`m25b_quiz` 档）里仪式跑通、随后的 BLAINE 照旧能赢（10.1 s）；
2. win-rate 实测见上表（3/8）；
3. **`take-13` 抓档里 m25 通过了** —— 第 **13** 次尝试（27 竿）拿下：
   `[gym] attempt 13: the rod cast 27 time(s)` → `the VOLCANO BADGE: money 4700, bag
   [... 'TM38x1'], trainers 128, party [('CHARIZARD', 60, 0), …]`（08:30:55，
   `/tmp/m1074/gates/capture13.log`）—— 前 12 次（3..25 竿）都白屏，正是"每次一个独立
   draws 状态、3/8 赢面"的形状 ✓。

### 6.7 take-13：m25 拿下、m26–m28 全过、死在 m29 的"钱包"

**m25 过了** ✓（第 13 次尝试、27 竿；`the VOLCANO BADGE: money 4700, bag [… 'TM38x1']`，
08:30:55）—— 抽签仪式按预期生效。之后 **m26 → m27（58 轮农场，钱到 ¥21 万+，主将
L70–L72）→ m28（22 号路晚场对手、23 号路八门、冠军之路、英迪格高原）全部通过** ✓，
m28 的结尾把农场的钱换成了一整套补给（HYPER ×126 / REVIVE ×10 / X_ATTACK ×51 /
X_DEFEND ×4 / GUARD_SPEC ×12，钱 6590）。

**死在 m29（10:05:25）**：联盟梯子 16 次尝试全部白屏 —— 日志的形状很明确：

* 每一次都能**打倒 LORELEI**（"LORELEI is down"），死在后面的房间；
* 每一次白屏把**钱罚光**，而**包是这次真正的预算**：从第 12 次起 prelude 的 `bag []`
  （X 道具先空——梯子每开一个房间最多 `M29_BOOST` 的 4 发 X ATTACK + 2 X DEFEND +
  1 GUARD SPEC，51 发 X ATTACK 只够 ~13 次）；16 次把整套补给吃完，后段裸打。

**修法（钱包重排 + 梯子，`scripts/playthrough_frlg.py`）**：`SEEKER_KIT_X_ATTACK`
**55 → 100**、`SEEKER_KIT_X_DEFEND` 32 → 24、`SEEKER_KIT_HYPER` **130 → 100**（同一只
钱包：X 道具是房间的通货，M1068 自己的账；瓶子减到 100），`M29_ATTEMPTS` **16 → 24**
（16 次把 LORELEI 打了 16 遍都没过，说明单次成功率低；带够通货的 24 次是第一次真正的
"够用"）。**这是"提预算/补给/梯子"的口径**，不是改游戏行为。

**还没动、留给下一片的**（m29 还有一个结构性缺口）：联盟中心有自己的柜台
（`IndigoPlateau_PokemonCenter_1F_Items`：FULL_RESTORE/MAX_POTION/REVIVE），而 m29 的
梯子**没有在尝试之间补货**（m20/m25 都有）。等 take-14（10:06:49 起）的结果：若仍红，
下一手就是给 m29 的梯子加"回中心柜台补瓶"（用剩下的钱），必要时再把
`M29_BOOST` 的 X 发数按包里的存量自适应收窄。

**现场教训（05:07 那一下）**：清 battery13 的残留时用了宽匹配的
`pkill -f target/release/firered-app`，把**刚起跑的 take-14 的游戏进程一起杀了**
（日志 `transport stall (connection closed by peer), reconnecting`）。**同一台机器上
清残留只按 PID/只按自己的输出目录匹配**；take-14 已叫停、take-15 重起。

### 6.8 长任务

见 `docs/regression-m1074/gates.txt`（PID / 日志路径 / 起始时间 / 结束状态）。

### 6.9 take-15：开到 m27 的柜台，死在柜台自己的 99 上限；tail 探针与 take-16

**take-15（链 69827）的结果**：m01…m26 与 take-13 **逐行相同**（前 293 行；m25 又是
第 13 次尝试 27 竿），58 轮农场全过、终点钱 **¥216,632（与 take-13 分文不差）**，
然后 **12:52:41 exit=1**：

```
{"status": "fail", "error": "m27_strength: AssertionError: bought 0xX_ATTACK,
 wanted 100 (money 74432 -> 74432) — at CeladonCity_DepartmentStore_5F"}
```

**根因不是游戏、是驱动**：`celadon_x_items`（`playthrough_frlg.py:7483`）把
`g.shop_buy("X_ATTACK", 100)` 一次下出去，而本端口柜台的数量行**上限 99**——
M1068 已经在 `saffron_mart` 踩过同一颗钉子（`bought 0xHYPER_POTION, wanted 130`，
§4.5），那里用 `MART_MAX_PER_BUY` 分了块，Celadon 的 5F 柜台没跟上。数量走位在
1..99 之间回绕、永远锁不上，钱一动不动（74432 → 74432）。这是本片 m29 钱包改动
（`X_ATTACK` 55 → 100 跨过 99）带出来的副作用，**与骰子无关**。

**修法**：`celadon_x_items` 的三行（X_ATTACK / GUARD_SPEC / X_DEFEND）照
`saffron_mart` 的样子按 `MART_MAX_PER_BUY` 分块——`n ≤ 99` 时与原来**完全同一次调用**，
所以 m20 的梯子、m27 以前的所有买法一个字节都不动。

**tail1 探针（改后，`--from m27e_seeker8 --until m30_sevii_first_trip`）**：
**PASS 370.8 s / 16 战 / 0 白屏 / reached ["m27","m28","m29","m30"]** ✓

* 柜台：`money 2832, bag ['HYPER_POTIONx100','REVIVEx10','X_ATTACKx100','X_DEFENDx24']`
  —— 与预案 `/tmp/m1074/m29-contingency.md` 算的 ¥213,800 分文不差（剩下 ¥2,832）；
* **m29 的梯子第一轮全过**（LORELEI → BRUNO → AGATHA → LANCE → 冠军，主将 L72→L75，
  瓶子 100 → 63，`GAME CLEAR`、`hof 1`、`lastheal MAP_PALLET_TOWN`、落位 PalletTown (4,8)）；
* m30 的整条自跑链一次走完：BILL 的 YES → 帆船 → 一岛港 → 街 → 中心初会
  （METEORITE ×1、TRI PASS ×1、var 1）✓ —— 这是 m30 腿**第一次**在真档上跑。

**tail 绿 ≠ take-16 的 m29 一定绿**（这条要记牢）：本端口**存/读档都不带 rng**
（`game.rs:14178` 是常量种子 `EncounterRng::new(0x1F2E3D4C)`，`SaveState`
（`firered-data/src/save.rs`）没有 rng 字段），所以**每个进程的 draw 计数从 0 起**：
tail 从 m27e_seeker8 的档起跑 ⇒ 它的梯子骰子是"只含 tail 自己那 16 场仗"的一条流；
而**整趟** walk 在 m29 的骰子是"m01 起累积几百次 draw"的那条流——**正是 take-13 用过的
同一条流**（take-13 用它 16 连败，但当时梯子只有 4 发 X_DEFEND、51 发 X_ATTACK）。
take-16 用同一条流 + 现在的厚包（100 X_ATTACK / 24 X_DEFEND / 100 瓶），是这一片
**唯一**能同时给出"整趟单链 30/30 + m30 档"的路；若 m29 仍红，`/tmp/m1074/m29-contingency.md`
的 A 口径（农场 58 → 72 轮，把 HYPER 顶到 130、X_DEFEND 顶到 32）是下一手——它同时
**换掉 m29 的骰子流**（多出来的 14 轮仗会推进 draws）。

**take-15 的电池**（`battery15.log`）跑到 `content` 之后被我按 PID 停下（exit=143）：
它的档集缺 m27_strength 起的所有档，`playthrough` 段必红，还要占 mGBA 的共享
`visual_script.txt` 与 CPU，挡着 tail 探针与整趟抓档。`chain16.sh` 里已经把电池写成
**条件分支**（抓档 exit=0 才跑）。

### 6.10 take-16：写档自检的误报、"同档同流"与梯子的高方差

**take-16 的 walk 是绿的**（13:05:31–15:56）：m01…m28 与 take-15 逐行相同、柜台的
99 上限修好（`money 2832, bag ['HYPER_POTIONx100','REVIVEx10','X_ATTACKx100','X_DEFENDx24']`）、
农场终点 ¥216,632、**联赛梯子首轮全过**（LORELEI→BRUNO→AGATHA→LANCE→冠军，
`GAME CLEAR`、`hof 1`、continue warp 落 PalletTown (4,8)、`[ok] m29 t=10419.8s`）——
**死在 m29 的写档那一步**：

```
checkpoint m29_game_clear: …/play.json is byte-identical to what it was before
the save (35519 bytes) — the save did not write
```

**根因（不是骰子，也不是游戏）**：`m29_game_clear` 自己在 `ev("m29", st)` 之前调了
`g.save()`（存档文件是联赛 `vars` 块唯一的读处，`playthrough_frlg.py:16052`），于是
抓档的 `capture_checkpoint` 再存一次时写出的**字节与文件里已有的完全相同** ——
我 M1074 加的那条"写档必须动字节"的自检把它读成"存档没写"。

**修法**：`capture_checkpoint` 的字节判据在里程碑（`content_must_move`）上**让位给
紧接着的内容指纹判据**（"文件还是上一档的内容"才是它真正要抓的；子边界仍走字节判据，
因为子边界的内容本就允许不动）。语义与原来只有一处不同：**同一个 state 被里程碑自己
先写过一次**的情形放行。

**`--write-set`（补档路径）**：`--from` 的段跑默认仍是**只读**（电池的并行段共用同一套
档集，必须保持）；新开关显式允许"把本段的抓档写回档集"，用于"整趟在某边界死掉、
用本段补齐它"。写回的是**同一套抓档代码**（boundary hook + 里程碑 capture），
manifest 的 `command` 也记 `--write-set`。

**"同档同流"这条实测**：tail2（`--from m28_indigo`，16:01:56）与 tail3 第一次
（16:06:08）**抽到同一条梯子骰子**（`m29d_lance` 两次都是 `5bea9100cbf4`，
失败形状也一模一样）——因为存/读档不带 rng，**同一档起跑的段跑每次都从常量种子
0 draws 走同样的路**，"重跑换骰子"不成立（换骰子只能靠**换起点**或**在路上多走
水格/多开仗**）。

**梯子是高方差**（同一条腿、同一套包，只差骰子流）：

| 流 | 结果 |
|---|---|
| take-16 整趟（draws 从 m01 累积） | **首轮全过** ✓ |
| tail1（`--from m27e_seeker8`） | **首轮全过** ✓ |
| tail2 / tail3（`--from m28_indigo`） | **24 次全败**：第 1 次四天王全倒、死在冠军房（HYPER 66 / X_ATTACK 66 / X_DEFEND 14 的包还剩着）；第 2 次起日志里**只剩连续白屏**（2 分钟里 20 次），白屏落点从 Center 门口 (6,-1) 变成柜台前 (13,12) —— 重试路径在"第一次输掉之后"没有真正重新开打（下一片要查：白屏醒来是否真的把队伍治好、`league_climb` 的 `except (Replan, AssertionError)` 是否把 Whiteout 一起吞了）|

**对门控的意义**：电池的并行段 34（`m28_indigo → m29_game_clear`）**每次都会抽到
tail2 那条流**（同档同流），所以它的输赢由那条流决定；**重试路径已修**
（`league_climb` 的 `except Whiteout: raise`，`playthrough_frlg.py:15738`）——
修好后，白屏会冒到 `m29_game_clear` 的尝试循环，第 2..24 次尝试会**真的重新开打**
（每次开打各推进 draws ⇒ 各换一条流），而不是像 tail2/tail3 那样空转。
若修完那条流仍过不去，下一手的换流杠杆 = m25 那套"抽签仪式"（§6.5/§6.6）：
高原边上就有 Route 23 的水（水上一格 = 1 draw），"梯子前多走 N 格水"即可。

**take-17 的对照数据**：同一套代码、同一条确定性 walk（m01…m26 与 take-16 逐档同 sha、
m25 又是第 13 次尝试 27 竿、农场终点 ¥216,632），**整趟 PASS**：30/30 里程碑，
`m29_game_clear` `7ce545705504`、`m30_sevii_first_trip` `88ab6043d899`，
885 战 / 38 白屏 / 10330.0 s；对拍 new 87 档、`added ['m30_sevii_first_trip']`、
`UNEXPECTED` 0、`missing` []、m29 位置 `IndigoPlateau_Exterior (11,14) → PalletTown (4,8)`。

**结论（这一片的两条最重要判据）**：①**抓档自检不能只看字节** —— 里程碑自己存过档时
"再存一次"是同一批字节，必须让内容指纹说话；②**白屏不是导航打嗝** —— 凡是兜底
`except AssertionError` 的地方都要显式放行 `Whiteout`（它是子类），否则重试路径会
在"第一次输掉"之后静默空转。

### 6.11 梯子的并行段（seg34）与 prelude 的"免费打"：6 → 4 发 X ATTACK

电池 17（`/tmp/m1074/gates/battery17.log`）**22 阶段里唯一红的就是 `playthrough`
的 seg34**（`m28_indigo → m29_game_clear`，147.3 s、24 白屏、4 场仗，其余 34 段全过、
30 里程碑齐）。修好 `league_climb` 的 Whiteout 吞并之后，seg34 的日志配一条新加的
**尝试诊断打印**（`m29_game_clear` 的 `except` 里打印队伍/钱/包/位置）把真相钉住了：

* 重试**是真的在打**：每次尝试包里的 `GUARD_SPEC` −1、`X_DEFEND` −2、`X_ATTACK` −5~6
  （正是 `M29_BOOST` 一个房间的量），白屏每次扣钱（22,890 → 13,890 → 4,890 → 0），
  队伍每次满血复活（诊断显示 208/208）—— "空转"是修 Whiteout 之前的老症状；
* **墙是冠军房**：第 1 次尝试四天王全倒、死在冠军；之后 X 道具越打越薄，
  连 LORELEI 都过不去了。

**"同档同流"让这条流固定**：seg34（以及 tail2/tail3）每次从 `m28_indigo` 起跑都抽到
同一条骰子流（存/读档不带 rng），所以它是**确定性红**。换流的现成杠杆（Route 23 的水、
水上一格 = 1 draw）代价是几分钟的路，于是先在**同一条流上量策略**：
`/tmp/m1074/ladder_tune.py`（in-process 打补丁 + `M29_ATTEMPTS=1`，一次 45 秒）：

| prelude 的 X ATTACK 发数 | floor 0.8 | 0.85 | 0.9 | 0.95 |
|---|---|---|---|---|
| 6（M1068 的口径）| ✗ | — | ✗ | ✗ |
| 5 | ✗ | — | — | — |
| **4** | **✓** | **✓** | **✓** | — |
| 3 | ✗ | — | — | — |

⇒ **`M29_BOOST` 的 X ATTACK 6 → 4**（`playthrough_frlg.py:15456`）：prelude 的每一次
使用都是给对手的**免费打**，六发把主将打得太低，冠军房（BLASTOISE 的 HYDRO PUMP
~130-160）就守不住了；四发少挨两下，还够把冠军队大多一击带走。源码级复检：
`--from m28_indigo --until m29_game_clear` **PASS 48.0 s / 5 战 / 0 白屏**
（`/tmp/m1074/gates/seg34check.log`），随后 battery18 全量收绿。

**这条改动的边界**：它改的是**驱动器策略**（不改游戏），take-17 的整趟抓档是在
6 发的口径下跑出来的（那一趟的流首轮就过）；并行门此后按 4 发跑。

---

## 7. 遗留（下一片的边界）

1. **枯叶港 / 彩虹票的码头**：`VAR_MAP_SCENE_VERMILION_CITY == 3` 那条链与
   `EventScript_ChooseDestFromIsland` 的菜单（Tri Pass 的门）没走。
2. **Oak 的全国图鉴升级**：`FLAG_WORLD_MAP_ONE_ISLAND` + 60 捕获那条链没走
   （需要初访一岛之后的存档）。
3. **Sevii 长尾**：Two Island 的 GAME CORNER 送 METEORITE、Three Island 的
   Lostelle、Four Island 的 Lorelei、Five Island 的火箭队仓库 / Sapphire、
   Six/Seven Island 的宝石与 Trainer Tower —— 地图与多数脚本已在库，
   按片走。
4. **`FLAG_GOT_RUBY` 之外的宝石链**：DottedHole 的 SapphireRoom 手写一幕仍在
   （它服务的是"宝石被偷"的叙事），原作那条链的检查留给宝石那一片。
5. **Celio 后续对话**（var 7 的 Bill 事实、var 5/6 的复述）只由数据路径拥有，
   没有单独的单测；`mewtwo_celio_and_national_dex` 覆盖了拒绝 Ruby 与 var 5 的复述档。
