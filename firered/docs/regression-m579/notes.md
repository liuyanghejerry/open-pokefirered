# M579 — 训练家塔接成可达可玩

这一刀的目标是把 `docs/FIDELITY_AUDIT.md` §5 里唯一还挂着的"已实现但**不可达**"大块
做掉：训练家塔。整座塔在原作里由**一个 special** 派发——`CallTrainerTowerFunc`
（`data/specials.inc:415`）读 `VAR_0x8004` 进 `sTrainerTowerFunctions`
（`src/trainer_tower.c:328-349`，21 项），塔的全部脚本（大厅入口、八层、屋顶）都是
`asm/macros/trainer_tower.inc` 里那 21 条 `ttower_*` 宏展开的 `setvar` + 这个 special。

**runnable 1207 → 1213**（对象脚本 12 条塔脚本全进），支持命令仍 **122**，
special 名字 **40 → 42**，非 runnable **43 → 37**，可引台词 1430 → **1439**；
另加**第二张脚本表**（coord/bg 触发器，新增 `assets/scripts/triggers.json`）：
**367/491 runnable**，塔的大厅入口触发与楼层战斗行是它的第一批用户。

## 一、数字（`scripts/verify_script_coverage.py` 实跑）

| 指标 | 前（M578） | 后（M579） |
|---|---|---|
| runnable 对象脚本 | 1207 | **1213**（+6） |
| 支持的命令 | 122 | 122（不变） |
| 认的 special 名字 | 40 | **42**（+2） |
| runnable 脚本能引到的台词 | 1430 | **1439** |
| 非 runnable | 43 | **37** |
| 只差 `special` 名字的脚本 | 28 | **28** |
| 未实现的 special 名字 | 97 | **97** |
| 触发器脚本（新表） | — | **367/491 runnable** |
| 塔相关脚本 | 对象 6/12 | 对象 **12/12**、触发器 **6/8** |

## 二、21 个函数逐个落地（行号照 `src/trainer_tower.c`）

`game.rs::call_trainer_tower_func` 就是那张表；`SetUpTrainerTowerDataStruct` /
`FreeTrainerTowerDataStruct` 在端口里没有对应物（挑战状态就是 `self.tower`，
楼层表是端口自己的资产），所以函数体逐条照抄：

| id | 函数（行号） | 端口做的事 |
|---|---|---|
| 0 | `InitTrainerTowerFloor` (:540-555) | 当前楼层 → `VAR_RESULT` = 该层挑战类型（0/1/2），屋顶/无挑战 = 3；随后跑 `apply_tower_floor_npcs`（= 地图脚本 `SetObjects*` 的可见性） |
| 1 | `BufferTowerOpponentSpeech` (:626-663) | `VAR_0x8005` 选四种台词之一、`VAR_0x8006` 选人，写 `gStringVar4`（新增缓冲，见下） |
| 2 | `DoTrainerTowerBattle` (:733-745) | `start_tower_battle(idx)`，`DOUBLE` 走双打引擎；脚本的 `waitstate` 由 `ScriptWait::Battle` 承担 |
| 3 | `TrainerTowerGetChallengeType` (:752-757) | `VAR_0x8005 == 0` 才写 `VAR_RESULT` |
| 4 | `TrainerTowerAddFloorCleared` (:747-750) | `TowerChallenge::clear_floor()`（`floors_cleared += 1`，`floor` 跟着走） |
| 5 | `GetFloorAlreadyCleared` (:752-761) | 走回来的楼层答 TRUE（对照 `floors_cleared` 与集合自己的 `floor_idx`） |
| 6 | `StartTrainerTowerChallenge` (:770-782) | `VAR_0x8005`（模式，≥4 归 0）建新挑战：计时归零、`floors_cleared=0`、三个旗标清 |
| 7 | `GetOwnerState` (:786-800) | 0/1/2 三档；读的同时置 `spokeToOwner`（计时因此停，见 §四） |
| 8 | `GiveChallengePrize` (:802-820) | `sPrizeList[floors[0].prize]` = 该模式第一层的奖品；0 给出（`CopyItemName` → `gStringVar2`）、1 背包满、2 已领过 |
| 9 | `CheckFinalTime` (:822-838) | 0 新纪录（写 `tower_records`，按**帧**存）、1 不是、2 已查过 |
| 10 | `TrainerTowerResumeTimer` (:846-857) | 端口每帧 tick，`spokeToOwner` 为假才走——这一项是它自己的 no-op 臂 |
| 11 | `TrainerTowerSetPlayerLost` (:859-862) | `has_lost = true` |
| 12 | `GetTrainerTowerChallengeStatus` (:864-880) | LOST(0) 读一次即清，否则 NORMAL(2) |
| 13 | `GetCurrentTime` (:882-894) | `PRINT_TOWER_TIME` → `gStringVar1/2/3`（分/秒/百分秒，`frames*168/100`） |
| 14 | `ShowResultsBoard` (:896-922) | `tower_board` 窗口 + `ScriptOverlay::TowerBoard`，脚本 `waitstate` 等它（见 §五） |
| 15 | `CloseResultsBoard` (:924-929) | 关窗、清 overlay |
| 16 | `TrainerTowerGetDoublesEligiblity` (:931-934) | `GetMonsStateToDoubles`（src/pokemon.c:3769-3789）的三档：0 两只可用 / 1 只有一只 / 2 一只可用 |
| 17 | `TrainerTowerGetNumFloors` (:937-947) | 内置八层 → FALSE(0)（只有 e-Reader 套装会变） |
| 18 | `ShouldWarpToCounter` (:952-958) | 原作就是 dummied 恒 FALSE，端口照答 |
| 19 | `PlayTrainerTowerEncounterMusic` (:958-980) | facility class → `MUS_ENCOUNTER_BOY/GIRL/ROCKET`（整条链见 §三） |
| 20 | `HasSpokenToOwner` (:982-985) | `spokeToOwner` |

另加两个 special：`CallTrainerTowerFunc`（上表）与 `ReadTrainerTowerAndValidate`
（`src/cereader_tool.c:93-116`）——端口没有 e-Reader，扫描永远找不到套装 ⇒ 答 FALSE、
内置 `gTrainerTowerFloors` 顶上（`data/specials.inc:442`）。

## 三、数据侧（新资产与抽取）

- **`assets/scripts/triggers.json`（新）**：coord/bg 事件的脚本表，抽取器
  （`scripts/extract_object_scripts.py`）与对象表同一套 `kept/runnable` 规则。
  **491 条 / 367 可跑**。运行时的入口是 `run_coord_script` 里的一条：
  **塔的地图**（`TrainerTower_*`）的 coord 脚本走第二张表，其余地图照旧走手写分支
  （这一刀只把塔接上，别的触发器以后再说）。
- **`assets/trainer_tower_speech.json`（新）**：`scripts/extract_tower_data.py` 把
  `src/trainer_tower_sets.c` 里 32 组 60 名教练的**四个 easy-chat 台词**逐词解码
  （`EC_WORD_*` 按 group/index 查 `src/data/easy_chat/easy_chat_group_*.h` 的数组序，
  `EC_MOVE/EC_MOVE2` 查 `gMoveNames`），按 `ConvertEasyChatWordsToString(dest, w, 3, 2)`
  排成两行三词。例：`Single_1` 的 ALBERTO → `before: "LET'S GET WITH\nIT RIGHT AWAY"`。
- **`assets/trainer_tower_music.json`（新）**：同一个脚本把
  `FACILITY_CLASS_* → gFacilityClassToTrainerClass → sTrainerEncounterMusicLUT →
  sTrainerTowerEncounterMusic`（src/trainer_tower.c:204-401）整条链预解成
  `MUS_*`（150 个 facility class 收敛到 3 首）。LUT 里的"facilityClass"列实际按
  **trainer class 的数字**比（两个枚举不同名同值），脚本照原作的数字比法解析。
- **`assets/movements.json`**：并入 `data/scripts/trainer_tower.inc` 的 8 条走位
  （单打/双打的走近、击倒三向、把玩家推回去），`extract_movements.py` 的
  `SHARED_FILES` 加一行。
- **`firered-data/src/trainer_tower.rs`**：`FUNC_*` 21 个 id、`TEXT_*`、
  `TowerChallenge` 补 `floors_cleared`/`spoke_to_owner`/`received_prize`/
  `checked_final_time`/`has_lost`/`validated`（= `struct TrainerTower`，
  include/global.h:693-704）、`tower_time`、`floor_speeches`、`encounter_music`、
  **`enemy_party`**（`BuildEnemyParty` 的选怪表 `sSingleBattleChallengeMonIdxs` /
  `sDoubleBattleChallengeMonIdxs` / `sKnockoutChallengeMonIdxs`，按
  `floorsCleared` 那一行挑）。`claim_floor`（M324 的"每层发奖"）**删掉**：
  原作只在屋顶由主人发奖一次，见 §六。

## 四、运行时接线（`game.rs`）

- **`gStringVar4`**：新缓冲（`string_var4`）+ `msgbox gStringVar4` 的读法。
  原作把它与 `gStringVar1..3` 分开存，端口照办（`fn msgbox` 里那张表新增一行）。
- **战斗结果回写**：`ReturnFromBattleToOverworld`（src/battle_main.c:3921-3924）把
  `gBattleOutcome` 写进 `gSpecialVar_Result`（= `VAR_RESULT`，`GetVarPointer` 对
  `0x800D` 返回的就是它）——端口现在单打与双打收尾都写 VAR_RESULT，塔脚本的
  `waitstate; switch VAR_RESULT` 才读得到。
- **失败**：塔里打输不再白屏（`whiteout`），脚本自己走
  `TrainerTower_EventScript_WarpToLobbyLost`（`HealPlayerParty` + `ttower_setlost` +
  warp 回大厅）。没有脚本在跑时（手写路径）仍白屏。
- **计时**：`self.tower` 存在且 `!spoke_to_owner` 时每帧 `tick(1)`
  （原作 `SetVBlankCounter1Ptr(&TRAINER_TOWER.timer)`，`GetOwnerState` 里停）。
- **楼层可见性**：`apply_tower_floor_npcs` 现在等于地图脚本
  `TrainerTower_OnTransition` 的 `SetObjects*` 分支——按集合的挑战类型只留该模式的
  教练在场（其余 `hidden`），"走回来的楼层"不摆对手；无挑战时全员下场。
- **手写分支退场**：大厅前台（原来在 A 键上直接开 SINGLE）与塔主（原来随机给维生素）
  两段手写代码删掉，改由脚本驱动；楼层教练的 A 键也不再直接开打（原作是踏进视线行
  触发），战斗由 `TrainerTower_EventScript_SingleBattleTrigger` 一族开。

## 五、结果板（近似点写清楚）

`ShowResultsBoard` 在端口里是 `tower_board` + `ScriptOverlay::TowerBoard`：一块
BG0 27×18 的窗口（`sTimeBoardWindowTemplate`，`src/trainer_tower.c:314-325`），
抬头 `TIME BOARD`，四行（SINGLE/DOUBLE/KNOCKOUT/MIXED）各印该模式的最好时间
（`{m}MIN. {s}.{cc}SEC.`）。**与原作不同**：原作的循环写成
`gTrainerTowerChallengeTypeTexts[i - 1]`（i=0 越界读）且每次都印
`TRAINER_TOWER.bestTime`（当前挑战的纪录，不是那一行的），端口**没有照抄这个越界**，
四行都按各自模式的时间印。`ttower_showresults` / `ttower_closeresults` 在
`asm/macros/trainer_tower.inc` 里标着 "Unused"，脚本里没有调用点，端口实现了这两个
函数并可由测试直接驱动。

## 六、三种模式各做到哪

| 模式 | 状态 | 证据 |
|---|---|---|
| **单打 SINGLE** | **端到端**：大厅入口 → 两个列表 → 挑战开始 → 上楼 → 触发行开打 → `ttower_clearedfloor` → 屋顶领奖 | `trainer_tower_eight_floor_loop`（八层 + 屋顶奖品）、`trainer_tower_single_floor_runs_from_the_trigger_row`（触发行端到端）、内容场景 `trainer-tower-single-floor` |
| **双打 DOUBLE** | 端到端跑通**一楼**（双打引擎 + 双教练一组）；`ttower_checkdoubles` 的三档都测了 | `trainer_tower_double_and_knockout_arms`（双打臂）、`tower_double_floor_uses_doubles_engine`（选怪表） |
| **击倒 KNOCKOUT** | 端到端跑通**一楼的三连战**（一次接近连打三名教练，最后一个清层） | `trainer_tower_double_and_knockout_arms`（击倒臂） |
| 混合 MIXED | 数据有（端口 `floor_set` 能解析），**没有专门驱动**：原作里它与 MIXED 挑战用的是每层不同的集合，端口按同一张表走 | — |

## 七、测试（app 1033 + data 270 = 1303）

新增 **+4**（app 1029 → 1033）：

1. `trainer_tower_dispatcher_runs_each_function`：21 项各一条（`InitTrainerTowerFloor`
   的 `VAR_RESULT`、`GetChallengeType` 的守卫、`ClearFloor`/`GetFloorCleared`、
   `GetCurrentTime` 的三个缓冲（1:03.84）、`GetOwnerState`/`GivePrize`/`CheckFinalTime`
   的三档与 `gStringVar2`、`SetLost`/`GetChallengeStatus`、`GetNumFloors`、
   `ShouldWarpToCounter`、`CheckDoubles` 三档、`GetSpeech` 的 `gStringVar4`、
   `EncounterMusic` 走 `sfx.recent()`）。
2. `trainer_tower_clock_board_and_semantics`：`ReadTrainerTowerAndValidate` 答 0、
   `IsPlayerNotInTrainerTowerLobby` 在大厅/上楼两档、计时累加、结果板开/关。
3. `trainer_tower_single_floor_runs_from_the_trigger_row`：真脚本端到端（触发行 →
   `ttower_dobattle` → 胜利 → `ttower_clearedfloor`）。
4. `trainer_tower_double_and_knockout_arms`：双打臂（双打引擎 + 一组的两个教练）与
   击倒臂（三连战）。

改写 **2** 条（按原作的模型）：

- `trainer_tower_eight_floor_loop`：原来是"前台开 SINGLE + 每层发奖"，现在是
  **大厅入口触发 → 两个列表 → 挑战 → 八层 → 屋顶 `ttower_giveprize` 发第一层的奖品**
  （原作 `GiveChallengePrize` 读的就是 `data.floors->prize`，即第一层那件）。
- `tower_double_floor_uses_doubles_engine`：选怪改成 `BuildEnemyParty` 的表
  （两名教练各出一只），并断言胜利后 `VAR_RESULT = B_OUTCOME_WON`、楼层计数归脚本。

另外 `an_unsupported_command_falls_back_whole` 的"站着的反例"从塔换成
Cable Club 的 `hideobjectat` 一族（塔的脚本进表了），`an_unsupported_command_removes_
the_script_from_the_runnable_set`（data 侧）改成断言塔脚本**现在是 runnable 的**、
`hideobjectat` 仍不是。

## 八、仍没做（如实记）

- **电梯选层**（`TrainerTower_Elevator_EventScript_FloorSelect`）差
  `multichoicedefault` 与 `setdynamicwarp`；电梯坐进去再原路返回是通的
  （`elevator_dynamic_warp_roundtrip` 还在）。
- **记录板**（大厅 (8,10) 的 `TrainerTower_Lobby_EventScript_ShowRecords`）差
  `special ShowBattleRecords`（`src/battle_records.c`）——塔里那台机器看不见。
- 塔的楼层**没有按模式换过地图布局**：原作每层三份 layout（普通/双打/击倒），端口
  一层一张图，靠 NPC 可见性表达（`SetObjects*` 那套），**近似**。
- `OBJ_EVENT_GFX_VAR_*` 的教练立绘没接：原作按挑战类型把
  `VAR_OBJ_GFX_ID_*` 写进去让对象换图，端口这些对象仍用固定 sheet（youngster）。
- `ttower_getspeech` 的**移行**：原作宽度 > 196px 时改排 2 列 × 3 行（`\l` 滚屏），
  端口直接印 3 列 × 2 行的默认排法。
- `TrainerTowerResumeTimer` 的"从最后一次暂停续跑"在端口里等价于"不 spoke_to_owner
  就 tick"，没有真暂停点。

## 九、下一刀清单（挡路 top10，M579 后实测）

剩 **37** 条非 runnable：`hideobjectat` 5、`messageautoscroll` 4、`seteventmon` 2、
`trywondercardscript` 1、`savebgm` 1、`setwarp` 1、`warpspinenter` 1、`giveegg` 1、
`fadeoutbgm` 1；special 侧 `Field_AskSaveTheGame` 4（只差它 1）、
`IsWirelessAdapterConnected` 3、`ListMenu` 2（只差它 2）、`IsBadEggInParty` 2、
`SetCableClubWarp` 2、`SavePlayerParty` 2、`DoesPartyHaveEnigmaBerry` 2、
`TryJoinGroup` 2；**只差 special 的脚本 28 条**。

## 十、电池（M579，报告在 `docs/regression-m579/`）

三电池都先 `rm -rf` 输出目录再跑（`HEAD = e634cd7`），明细见 `battery.log`：

| 电池 | 结果 |
|---|---|
| `content_regression.py` | **22/22 pass**（21 个既有场景 + 新增 `trainer-tower-single-floor`） |
| `playthrough_frlg.py` | **pass**，reached `m01`–`m05` |
| `visual_oracle.py` | **19 场景**：18 个 0px + `summary_flip` 26px（0.0677%，带排除带）、ROM 侧 setup 稳定 diff 0px、**校准 3/3** |
| `verify_script_coverage.py` | **object scripts 1250 seen / 1250 compiled / 1213 runnable（122 commands）**；**trigger scripts 491/491/367（塔 6/8）**；可引台词 1439；0 problems |
| `verify_script_coverage.py --calibrate` | **3/3**（注入故障改用 `hideobjectat`——`ttower_getspeech` 已进支持面） |
| `verify_story_text.py` | 192 行 0 diff（两层） |
| `verify_pokemon_data.py` / `verify_trainers_data.py` | 0 diffs / 0 diffs |

归档文件：`battery.log`、`content_report.json`、`playthrough_report.json`、
`visual_report.json`、本 `notes.md`。

## 主代理复跑（推送前）

三份报告由主代理在**推送前 HEAD `64bc49a`** 上重跑并覆盖（`engine_commit` 现即该
提交）：content **22/22**（含新增的 `trainer-tower-single-floor`）、playthrough
**m01–m05**、visual **19 场景**（18×0px + `summary_flip` 26px）+ **校准 3/3**；
另跑 `cargo test -p firered-app` **1033 通过 / 0 失败**、`-p firered-data`
**270 通过**、`verify_script_coverage.py` **对象脚本 1213 runnable / 122 命令、
触发器脚本 491 → 367 runnable（塔 6/8）、0 problems + 注错 3/3**、
`verify_story_text.py` **192 行两相位 0 diff**。
