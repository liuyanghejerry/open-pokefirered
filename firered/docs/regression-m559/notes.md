# M559 — 剧情长尾：明确不做的三类 + 一批常见点位

M519 起用的口径是"可达图 × 资产脚本引用"（255 图 1688 条引用，**带逻辑仍缺 454
条**），M530–M534 把枯叶/黄金/体型/背包那几簇做掉之后，剩下的大头是**长尾**。
这轮先把三块"看起来能做、其实是联机依赖"的东西**测量并明确记为不做**，再补一批
玩家最常撞见的条件台词。台词表 **178 → 192 行**（覆盖 **170 → 184** 个标签），
`scripts/verify_story_text.py` 逐字节校验 **0 diff**、注错校准 **3/3**。

## 一、明确不做的三类（附依据）

### 1. 树果粉末的 12 项兑换表（5 条台词）

**单机拿不到粉末**——证据链：

- 粉末只存在 `gSaveBlock2Ptr->berryCrush.berryPowderAmount`
  （**include/global.h:234**），新游戏时清零（**src/new_game.c:157**
  `SetBerryPowder(…, 0)`）。
- 唯一的**写入者**是 `GiveBerryPowder`（**src/berry_powder.c:48-68**），而它
  在整个树里只有**一个调用点**：`src/berry_crush.c:1094`（粉碎小游戏结算）。
- 那个小游戏只能从**联机房间**进：`src/union_room.c:1962`
  `StartBerryCrush(CB2_LoadMap)`；单机没有任何 NPC / special 会加粉末。
- 兑换侧：`CeruleanCity_House5/scripts.inc:31-39` 的
  `DisplayBerryPowderVendorMenu` + 12 项 `ListMenu`（:41-166），每项都走
  `Script_HasEnoughBerryPowder`（**src/berry_powder.c:40-46**）——粉末恒为 0，
  永远答"没有足够的粉末"。
- **处置**：M532 已经把**粉末罐链**做完（问句 + 树果袋判定 + POWDER JAR +
  DIRECT CORNER 说明，3 行台词），**兑换表本身不做**（需要 Berry Crusher 联机）。
  5 条被挡的台词：`YoullExchangeBerryPowderForItem`、`DontHaveEnoughBerryPowder`、
  `TradeMoreBerryPowder`、`SeeMeIfYoudLikeToTradePowder`、`HopeToSeeYouAgain`。

### 2. 粉丝俱乐部的"联机粉丝增减"（Part of trainers_fan_club）

- `Special_UpdateTrainerFansAfterLinkBattle`（**src/cable_club.c:782**）→
  `UpdateTrainerFansAfterLinkBattle`（**src/trainer_fan_club.c:317-327**）：赢一
  场联机加一个粉丝、输一场掉一个，并在比赛前跑一次游玩时间衰减。
- 端口没有联机对战，这条**整条不做**（M532 已把单机的另一条路做完：名人堂送前三
  个粉丝、计数器、每 12 游玩小时衰减、八个成员的答话与换桌）。
- **本轮顺带做掉的那一半**：`setobjectxyperm` 的**换桌**——非粉丝的成员坐远桌
  （`…_UpdateFanMemberPositions`，**SaffronCity_PokemonTrainerFanClub/scripts.inc:
  76-152**，八组坐标），首遇场景（场景变量 1）时 4-8 号先坐过去
  （:39-49 `SetMemberPosForFirstMeeting`）。端口在进图时按粉丝位重排
  （`FAN_CLUB_FAR_TABLE`），并补了测试。
- **仍然不做**：`MeetFirstFans` 里 Battle Girl 走过来那一串走位
  （`:13-32` 的 `applymovement` + `Movement_FanApproachPlayer`）——端口的 NPC
  没有逐脚本走位系统；首遇仍只出两条消息并推进场景变量。

### 3. TradeCenter 的 2 条联机坐标触发器

- `TradeCenter_EventScript_Chair0/1`（**data/scripts/cable_club.inc:637-648**）挂
  在 TradeCenter 的两张椅子上（`data/maps/TradeCenter/map.json:49-69` 的
  `coord_events`，条件 `VAR_TEMP_0 == 0`），脚本体是
  `special EnterTradeSeat` + `waitstate`——**交换座位的联机状态机**。
- 这张地图只在**联机交换**时出现（`SetCableClubWarp` / `DoCableClubWarp`，
  **data/specials.inc:12-13**；M519 起就登记为"联机地图、范围外"）。
- **处置**：不做。端口没有联机，`EnterTradeSeat` 背后的 `src/trade.c` 状态机
  也不在本端口范围内。

## 二、本轮补的长尾（14 行，逐条标行号）

| 脚本 | 条件 | 行号 / 备注 |
|---|---|---|
| `PewterCity_EventScript_MuseumGuide` | `VarEq("VAR_RESULT", 2)` | `PewterCity/scripts.inc:63-100`：讲解员的 YES/NO，NO 是 "You absolutely have to go!"（原作的"带你走去博物馆"走位仍不做） |
| `PewterCity_EventScript_CheckedOutMuseum` | `VarEq("VAR_RESULT", 1)` | 同上，YES 的化石台词 |
| `PewterCity_Museum_1F_EventScript_AlreadyGotOldAmber` | `FlagSet("got_old_amber")` | `PewterCity_Museum_1F/scripts.inc:139-157`：拿过琥珀后改口 "Ssh! Get the OLD AMBER checked!"；首次给 OLD AMBER 并撤掉展品（背包满走 M534 的 `…_NoRoomForOldAmber`） |
| `Route12_NorthEntrance_2F_EventScript_ExplainTM27` | `FlagSet("got_tm27")` | `Route12_NorthEntrance_2F/scripts.inc:3-23`：小女孩给 TM27（RETURN）一次，之后只剩说明词 |
| `IndigoPlateau_PokemonCenter_1F_EventScript_DoorGuard` | `FlagSet("national_dex_ready")` | `IndigoPlateau_PokemonCenter_1F/scripts.inc:40-58`：通关前祝你好运、国图鉴但不通联机时"LORELEI 不在"、通联机后放行（第三段复用 M519 的 `…_CheckSeviiIslandComplete` 行） |
| `VermilionCity_House2_EventScript_AlreadyTraded` | `FlagSet("elyssa_traded")` | `VermilionCity_House2/scripts.inc:4-20`：换过怪之后的 "How is my old …?"（`{STR_VAR_1}`/`{STR_VAR_2}` 由换怪表填） |
| `Route24_EventScript_RocketPostBattle` | `VarEq("VAR_MAP_SCENE_ROUTE24", 1)` | `Route24/scripts.inc:7`、`:20-22`：火箭队员的劝诱词——端口原来的内联版本**漏了最后一行**，改走台词表 |
| `CinnabarIsland_PokemonLab_ExperimentRoom_EventScript_RevivedAllFossils` | `VarEq("VAR_TEMP_1", 1)` | 同图 `scripts.inc:4-8`：三只化石都复活后只剩 "Aiyah! You come again!" |
| `PalletTown_RivalsHouse_EventScript_GroomMon` | `FlagSet("national_dex_ready")` | `PalletTown_RivalsHouse/scripts.inc:25`、`:42-70`：通关后 Daisy 改问要不要按摩 |
| `PalletTown_RivalsHouse_EventScript_DeclineGrooming` | `VarEq("VAR_RESULT", 2)` | 同上 `:71-74` |
| `PalletTown_RivalsHouse_EventScript_CantGroomEgg` | `VarEq("VAR_TEMP_1", 3)` | 同上 `:58-61`：蛋不能按摩 |
| `Route12_NorthEntrance_2F_EventScript_NoRoomForTM27` | `VarEq("VAR_RESULT", 0)` | 补 M534 漏掉的那条 `checkitemspace` 拒绝行 |
| `PewterCity_Museum_1F_EventScript_NoRoomForOldAmber` | `VarEq("VAR_RESULT", 0)` | 同上 |

**顺带做掉的功能**：

- **Daisy 的按摩**（通关后）：500 步冷却
  （`RunMassageCooldownStepCounter`，**src/field_specials.c:2067-2072**，端口按步
  计数、上限 500）→ 问句 → 选怪（`ChoosePartyMon`）→
  `DaisyMassageServices`（**:2075-2079**：`FRIENDSHIP_EVENT_MASSAGE` 加亲密度，
  表值 `{3,3,3}`，**src/pokemon.c:1626**）+ `MUS_HEAL` 与三段消息；冷却中她按
  亲密度分档评语（`:78-90`）。
- **红莲实验室**的"你又来了"。
- **24 号路火箭队员**的完整劝诱词。

## 三、测试（app 907、data 240）

| 测试 | 断言 |
|---|---|
| `museum_guide_and_the_old_amber` | 讲解员 NO/YES 两句各自命中；琥珀研究员给一次 OLD AMBER（展品消失、旗标置位），再谈只剩 "Get the OLD AMBER checked!" |
| `route12_gate_lass_gives_tm27` | 给 TM27 一次 + RETURN 说明；再谈只剩说明词；TM27 摞满 999 时**拒发**并出 "You don't have room for this." |
| `indigo_door_guard_three_states` | 通关前/国图鉴无联机/联机完成三段 |
| `daisy_grooms_a_party_member` | 通关前是她平常的台词；通关 + 500 步冷却就绪 → 问句 → 选怪 → 亲密度 70→73、冷却归零、三段消息；冷却中改为按亲密度评语（"warming up"） |
| `fan_club_members_move_to_the_far_table` | 名人堂后前三个粉丝留在近桌，五个非粉丝坐到远桌的八个坐标；把粉丝数清零后再进图，前三个人也坐过去 |

## 四、证据

```text
cargo test -p firered-data -p firered-app
  → app 907 passed（M558 902 + 5）/ data 240 passed
cargo test -p firered-app --features audio → app 917 passed（907 + 10）
python3 scripts/verify_story_text.py              → 192 行 0 diff
python3 scripts/verify_story_text.py --calibrate  → 3/3 injected faults detected
python3 scripts/content_regression.py --output /tmp/m559-content → 13/13
python3 scripts/playthrough_frlg.py --output /tmp/m559-play      → m01–m05 pass
python3 scripts/visual_oracle.py --output /tmp/m559-vo           → 19 场景（18×0px + summary_flip 26px 带排除）、校准 3/3
```

## 五、统计口径的变化

- **台词表**：178 → **192 行**，覆盖脚本标签 170 → **184**。
- **扫描口径**（可复现：`/tmp/m559_scan.py`，从真新镇 2F 走 255 张可达图）：
  "有分支但表里没有"的脚本 **276 → 273**；其中**可交谈的 NPC/牌子 91 → 89**。
  这 89 条里 **49 条已被端口自己的处理器遮蔽**（文本相同：道馆雕像、讲解员以外的
  奖励员等），剩下 ~40 条是**按模式处理**的机器/垃圾桶/答题门（游戏中心 18、
  枯叶道馆 14、红莲道馆 7）与华蓝民宅的树果新闻人（1，需要"树果新闻"系统）。
- **M519 的"带逻辑引用仍缺 454 条"**：本刀补了 14 个带逻辑的标签，按同一口径
  ≈ **440**（该数字来自 M519 的一次性分类，本刀未重跑全量分类，只按增量记账）。

## 六、仍卡住的（下一刀候选）

1. **树果新闻人**（`CeruleanCity_House4`）：需要"树果新闻"系统
   （`src/berry.c` 的新闻状态 + `GetBerryInfo`），1 条台词。
2. **华蓝/枯叶等地的走位类场景**（讲解员带你走、粉丝欢迎走位、`applymovement`
   系列）：端口没有逐脚本走位系统，属结构性缺口。
3. **联机三件套**（见 §1）：树果粉末兑换表、联机粉丝增减、TradeCenter 椅子。
4. 对战/引擎线的缺口不在本刀范围内（M535–M558 已按各自里程碑记账）。
