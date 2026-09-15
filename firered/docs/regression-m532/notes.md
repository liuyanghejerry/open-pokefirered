# M532 — 训练家粉丝俱乐部（FRLG 版的系统）+ 树果粉末男的粉末罐链

M531 的 notes §7 把最大的一簇挂在墙上：黄金市的**训练家粉丝俱乐部** 16 条。
这轮把它的系统做出来，台词表 **105 → 144 行**（`scripts/verify_story_text.py`
逐字节校验 **0 diff**、注错校准 **3/3**）。

## 一、先判断机制：FRLG 的粉丝俱乐部到底是不是 RSE 那套？

**是**，而且证据在树里躺着：

- **`src/trainer_fan_club.c`（347 行）整个文件就是它**：结构体
  `struct TrainerFanClub { u8 timer:7; u8 gotInitialFans:1; u8 fanFlags; }`
  被塞进**一个 16 位变量** `VAR_FANCLUB_FAN_COUNTER`（:16 `GetVarPointer`），
  高位 8 位一个成员一位（:18-20 的 `GET/SET/FLIP_TRAINER_FAN_CLUB_FLAG`），
  另有 `VAR_FANCLUB_LOSE_FAN_TIMER`（:16-17、`include/constants/vars.h`）。
- **8 个成员**：`include/constants/trainer_fan_club.h` 的 `FANCLUB_MEMBER1..8`
  = 地图里 8 个 NPC（CrushGirl / Youngster / Gentleman / LittleGirl / Rocker /
  Woman / Beauty / BlackBelt）。
- **地图脚本**（`data/maps/SaffronCity_PokemonTrainerFanClub/scripts.inc`）：
  OnTransition `Script_TryLoseFansFromPlayTime`（:83）、OnFrame 首遇场景
  （:4-7 `map_script_2 VAR_MAP_SCENE_…, 1, …MeetFirstFans`，:63-66 结束时把
  场景变量设成 2）、8 个成员各自的五段分支（:96-330）。
- **它确实是 RSE 移植**：同一个 scripts.inc 里还留着 RSE 的死代码
  `LilycoveCity_PokemonTrainerFanClub_Movement_*`（:69-88，注释写着
  `@ Unused, leftover from RS`）——只是把水静市换成了黄金市。
- **与 RSE 不同的地方（也是这轮要照 FRLG 实现的部分）**：
  - 粉丝来源：**名人堂**（`data/scripts/hall_of_fame.inc:1-8` 的
    `EventScript_SetDefeatedEliteFourFlagsVars` → `Script_UpdateTrainerFanClubGameClear`，
    送 **1-3 号三名粉丝** + `FlagClear` 四个后到的成员 + 场景变量设 1）、
    **击败 Lance**（`PokemonLeague_LancesRoom/scripts.inc:137-140`：
    `setvar VAR_0x8004, 0` + `Script_TryGainNewFanFromCounter`，计数器 +2，
    满 20 且粉丝数 < 3 才加人）、**联机对战**（`src/cable_club.c:782`
    `Special_UpdateTrainerFansAfterLinkBattle`，赢加一个/输掉一个）。
  - 粉丝丢失：**每 12 个游玩小时掉一个**（`TryLoseFansFromPlayTime`，:194-221），
    而且"掉到 5 个以下就不再掉"；联机输掉也会掉。
  - 名字缓冲：`Script_BufferFanClubTrainerName`（:240-310）在没有联机记录时回落成
    **对手名**（多数成员）、**LT. SURGE**（Rocker）、**KOGA**（Beauty）。

**结论**：不是 Two Island 的 NPC、也不是 Fame Checker 的一部分，就是 RSE 那套
粉丝俱乐部（同一份 C 逻辑 + 同一套成员 ID），触发点换成名人堂/四天王/联机对战。

## 二、做掉的系统

### 1. 数据层（新 `crates/firered-data/src/fan_club.rs`）

逐条照 `src/trainer_fan_club.c`：

| 函数 | decomp |
|---|---|
| `is_fan` / `set_fan` / `flip_fan` / `num_fans` | :18-20、:175-187 |
| `timer` / `got_initial_fans` / `set_initial_fans` | :175-238 |
| `gain_random_fan` / `lose_random_fan` | :98-168（各自的成员顺序表 `sFanClubMemberIds`，`Random() % 2` 用 `EncounterRng`） |
| `try_gain_from_counter` | :76-95（`sCounterIncrements = {2,1,2,1}`，:74） |
| `try_lose_from_play_time` | :194-221（12 小时一个、5 个以下停） |
| `update_game_clear` | :59-72 |
| `member_name` | :272-310（NPC 回落名） |

### 2. 端口接线（`crates/firered-app/src/game.rs`）

- **游玩时钟**：存档新增 `play_frames`（`SaveState`），每帧 +1，`play_hours()`
  按 60fps 折算成整小时——对应 ROM 的 `gSaveBlock2Ptr->playTimeHours`
  （play_time.c），衰减就按它走。
- **名人堂**：冠军战胜利写名人堂记录时调 `fan_club_game_clear()`
  （`EventScript_SetDefeatedEliteFourFlagsVars`）。
- **Lance**：`tid == "ELITE_FOUR_LANCE"` 时 `try_gain_from_counter(…, 0, …)`。
- **地图脚本**：进黄金市粉丝俱乐部时跑 OnTransition 的衰减；场景变量 == 1 时出
  首遇对话（`MeetFirstFans` 的两条 msgbox），对话关掉后把场景变量设成 2。
  原作里 Battle Girl 还会走过来做 `!`/`Delay48` 那一串动作，端口没有这段走位
  （见"没能验证"）。
- **四个后到成员**：`FLAG_HIDE_SAFFRON_FAN_CLUB_{BLACK_BELT,ROCKER,WOMAN,BEAUTY}`
  按 `data/event_scripts.s:1033-1036` 开局设位，名人堂时清掉（端口的
  `hidden:` 约定）。
- **八个成员**：一个 `fan_club_member(member)` 处理器；它先缓冲名字，再把
  `Script_IsFanClubMemberFanOfPlayer` / `Script_GetNumFansOfPlayerInTrainerFanClub`
  的结果写进 `VAR_TEMP_1` / `VAR_TEMP_2`，然后按脚本自己的顺序取台词。
- **台词表**：每个成员 4-5 行（`…PlayerNotChampion` / `…PlayersFan` /
  `…OnlyFan` / `…OnlyNonFan` / 成员自己的"我以前是你的粉丝"那句），共 **36 行**。
  其中 `PlayersFan` / `OnlyFan` / `OnlyNonFan` / 成员那句都用 `{STR_VAR_1}`，
  由 `say_branch_line_buffers` 填（对手名 / LT. SURGE / KOGA）。

### 3. 树果粉末男（`data/maps/CeruleanCity_House5/scripts.inc:3-29`）

- **粉末罐链**：问"对树果有兴趣吗"（YES/NO）→ NO 走
  `…_NoInterestInBerries`（"年轻人，什么都该有点兴趣"）；YES 但**没有树果袋**
  （decomp `goto_if_unset FLAG_SYS_GOT_BERRY_POUCH`，端口按 `BERRY_POUCH` 道具判）
  走 `…_NoBerries`（"你撒谎！"）；否则给 **POWDER JAR** + 那段"去宝可梦中心二楼
  DIRECT CORNER 用无线适配器粉碎树果"的说明。之后每次对话都是
  `…_HaveYouBroughtBerryPowder`（3 行台词）。
- **兑换表没做**：`DisplayBerryPowderVendorMenu` 的 12 项列表要求**粉末数**，
  而粉末只有 Berry Crusher 出（`src/berry_crush.c`，**无线联机**才有）。
  单机端口的粉末恒为 0，兑换必然失败——所以只做罐子与问候，兑换表留在"未做"。
- 新加的 `Cond::LacksItem` 是 `HasItem` 的反面（"袋里没有这件道具"），
  因为 `FLAG_SYS_GOT_BERRY_POUCH` 在端口里就是那只袋子。

## 三、测试（app 812、data 218）

| 测试 | 断言 |
|---|---|
| `fan_club::tests::the_packed_counter_holds_timer_initial_and_flags`（data） | 位布局：低 7 位计时、位 7 首遇闩、位 8-15 成员位；名人堂只闩一次 |
| `the_counter_creeps_up_and_gives_a_fan`（data） | 场景变量不是 2 时不动；10 次 ×2 才满 20 并加人；满 3 人后钉在 20 |
| `play_time_costs_a_fan_every_twelve_hours`（data） | 25 小时掉 2 个、4 个以下停、停时记录当前小时 |
| `fans_come_and_go_in_the_decomp_order`（data） | 增减各自的成员顺序、不掉最后一个 |
| `member_names_fall_back_to_the_three_npcs`（data） | 6 个回落对手名、Rocker → LT. SURGE、Beauty → KOGA |
| `fan_club_members_answer_by_their_own_fan_flag`（app） | 未通关时四个在场成员说"训练家对战最帅"；`fan_club_game_clear()` 后三名粉丝 + 四个成员上场 + 首遇场景（含 `{PLAYER}`）→ 关掉后场景变量变 2；粉丝有同伴 → "always cheering"；非粉丝 → 各自那句（对手名 / LT. SURGE）；只剩一个粉丝 → only-fan 那句 |
| `fan_club_decays_over_play_time`（app） | 进馆即按 `play_hours` 掉粉：25 h 掉 2、+11 h 不动、+12 h 再掉 1 |
| `berry_powder_man_lends_his_jar_once`（app） | NO → "take an interest"；YES 无袋子 → "Why must you lie"；YES 有袋子 → POWDER JAR + DIRECT CORNER 说明；之后问候变成 "Have you brought me some BERRY POWDER?" |

## 四、证据

```text
cargo test -p firered-data -p firered-app
  → app 812 passed（M531 809 + 3）/ data 218 passed（M531 213 + 5）
cargo test -p firered-app --features audio → app 820 passed（812 + 8）
python3 scripts/verify_story_text.py              → 144 行 0 diff
python3 scripts/verify_story_text.py --calibrate  → 3/3 injected faults detected
python3 scripts/content_regression.py --output /tmp/m532-content → 13/13
python3 scripts/playthrough_frlg.py --output /tmp/m532-play      → m01–m05 pass
python3 scripts/visual_oracle.py --output /tmp/m532-vo           → 18 场景 pass、校准 3/3
```

## 五、没能验证的部分（如实说明）

- **首遇场景的走位**：原作 `MeetFirstFans` 让 Battle Girl 转身、跳 `!`、`Delay48`
  然后走到玩家身边（`…_Movement_FanApproachPlayer`，scripts.inc:13-32）；端口只
  出那两条消息并推进场景变量，**没有 NPC 走位**。
- **成员位置表**：`UpdateFanMemberPositions`（:52-94）按"是否还是粉丝"把 8 个人
  `setobjectxyperm` 挪到远近两张桌子——端口的 NPC 位置是静态的，没做。
- **联机对战那条路**：`Special_UpdateTrainerFansAfterLinkBattle`
  （src/cable_club.c:782）赢加/输减粉丝，端口没有联机，整条没接（所以粉丝只可能
  是"名人堂三名"或"掉到 0"）。
- **粉末兑换**：见上，单机拿不到粉末。
- **`playTimeHours` 的口径**：ROM 的计时器从存档开始算整小时；端口用帧数折算，
  打开游戏但不操作时同样计时（原作的 play_time 也是这么走的）。

## 六、仍卡住的台词与原因

| 系统 | 卡在哪 | 涉及的第二台词 |
|---|---|---|
| Route 12 钓鱼屋的**巨鲤记录牌** | 需要**个体体型**系统：`src/pokemon_size_record.c` 的 `GetMonSizeHash`（性格字 + 6 项个体值）→ `sBigMonSizeTable` 16 行 → `GetMonSize`（用图鉴身高）→ `CompareMagikarpSize` 四态，再配 `VAR_MAGIKARP_SIZE_RECORD` + `ChoosePartyMon` 选怪 | 6 条（`WhoaXInchesTakeThis`、`HmmXInchesDoesntMeasureUp`、`HuhXInchesSameSizeAsLast`、`MostGiganticMagikarpXInches`、`TryFishingBringMeMagikarp`、`DoesntLookLikeMagikarp`） |
| 树果粉末的**12 项兑换表** | 粉末只有 Berry Crusher（无线联机）产出（src/berry_crush.c），单机恒为 0 | 5 条（`YoullExchangeBerryPowderForItem`、`DontHaveEnoughBerryPowder`、`TradeMoreBerryPowder`、`SeeMeIfYoudLikeToTradePowder`、`HopeToSeeYouAgain`） |
| 背包容量类 | 端口无容量模型 | 约 8 条（`DontHaveRoomForThis` 一族） |
| 道馆雕像 / 奖品兑换员的"没有硬币盒" | 已被专门实现遮蔽（文本相同） | 11 条（登记即可，无行为） |
