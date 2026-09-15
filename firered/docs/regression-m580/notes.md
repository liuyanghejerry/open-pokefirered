# M580 — 触发器通道吃下四族（隐藏道具/图鉴/震屏、垃圾桶/盲文、老虎机、earlyrival）+ 电梯

M579 开出的第二条脚本通道（`assets/scripts/triggers.json`，coord/bg 事件脚本）当时是
**367/491**，其余 124 条挡在几张命令与 special 上。这轮把其中四族的适配器做掉，
触发器通道 **458/491（93.3%）**；对象脚本顺带 **1213 → 1215**。

## 一、数字（`scripts/verify_script_coverage.py` 实跑）

| 指标 | 前（M579） | 后（M580） |
|---|---|---|
| **触发器脚本 runnable** | 367/491 | **458/491**（+91） |
| 对象脚本 runnable | 1213/1250 | **1215/1250** |
| 支持的命令 | 122 | **127**（+5） |
| 认的 special 名字 | 42 | **53**（+11） |
| runnable 脚本能引到的台词 | 1439 | **1443** |
| 非 runnable（对象） | 37 | **35** |
| 非 runnable（触发器） | 124 | **33** |
| 测试 | app 1033 + data 270 = 1303 | app **1038** + data 270 = **1308** |

## 二、四族各自落地（全部"适配端口已有系统"，没有新写一套）

### 2.1 隐藏道具 / 图鉴 / 震屏（+34 条）

- **`SetHiddenItemFlag`**（`src/field_specials.c:158-161`）：`FlagSet(gSpecialVar_0x8004)`。
  端口按**号**写（`FlagSet::set_num`），而隐藏道具的 bg_event 读的是**同号的名字**
  （`FLAG_HIDDEN_ITEM_*`），所以脚本拾取与端口的手写拾取是同一份状态。
- **`SetSeenMon`**（`:1537-1540`）：`VAR_0x8004` 是图鉴**全国编号**，端口对照自己的
  物种表印进 `dex_seen`（火红的关都编号与全国编号在 1..151 上一致）。
- **`ShakeScreen`**（`:461-500`）：`VAR_0x8004` 纵向位移、`VAR_0x8005` 横向、
  `VAR_0x8006` 摇几次、`VAR_0x8007` 每翻间隔；`Task_ShakeScreen` 每 `duration` 帧翻转
  一次 pan（`SetCameraPanning`），最后一次归零并 `ScriptContext_Enable`。端口新增
  `ScreenShake` 任务，pan 直接进渲染的镜头偏移；脚本的 `waitstate` 由
  `ScriptWait::Shake` 承担。**帧数照常量**（例：Navel Rock 的 (0,3,4,2) = 8 帧 4 翻）。
- **顺带**：`dofieldeffect FLDEFF_SMILEY_FACE_ICON` 一族（`FldEff_SmileyFaceIcon`，
  `src/trainer_see.c:687-693`）接进端口的 emote 气泡 —— 老虎机脚本在开机器前要冒一个
  笑脸，否则整条脚本会在那儿干净地停住（"不半执行"的规则）。

### 2.2 垃圾桶 / 盲文（+30 条）

- **`SetVermilionTrashCans`**（`:552-605`）：掷出 SWITCH1（`VAR_0x8004`）与它的网格
  邻居 SWITCH2（`VAR_0x8005`），并**同步**端口的谜题状态 `vermilion_switches` 与
  `VAR_TEMP_0/1`（原作 `InitTrashCans` 的 `copyvar`）。"两道锁都开"这个状态端口认**两条
  拼写**：脚本写的 `FLAG_FOUND_BOTH_VERMILION_GYM_SWITCHES` 与端口自己手写分支用的
  `found_both_vermilion_gym_switches`（`vermilion_solved()`），所以两条路径的梁状态一致。
- **`braillemessage`**（`ScrCmd_braillemessage`，`src/scrcmd.c:1558-1568`）：直接把语料里的
  `.braille "…"` 原文（39 条，`assets/text/lines.json` 的 `braille` 表）印进一个
  braille 标记的对话框；**内容逐字节就是原作的**，只是没有点字字体（端口印 ASCII，
  见 §六的近似点）。`getbraillestringwidth` 写 `VAR_0x8004`。
- **`braillemessage_wait`**（宏，`asm/macros/event.inc:1845-1848`）在抽取期展开成
  `setvar VAR_0x8006, 0` + `braillemessage` + `getbraillestringwidth` +
  `call EventScript_BrailleCursorWaitButton`；后者要的 **`BrailleCursorToggle`**
  （`:2478-2492`，在盲文框上放一个闪烁光标精灵）**是有依据的 no-op**——端口的框没有光标
  精灵，这两个标志没有别的驱动对象。

### 2.3 老虎机（+19 条）

- **`GetRandomSlotMachineId`**（`:387-391`）：`sSlotMachineIndices`（22 行）里随机取一个，
  端口走 M525 已有的 `slot_machine::roll_machine_idx`（同一张表）。
- **`playslotmachine`**（`ScrCmd_playslotmachine`，`src/scrcmd.c:1980-1987`）：开 M525 的
  `SlotMachine` 会话并把屏幕交出去（`CB2_RunSlotMachine`）。端口用新的
  `ScriptOverlay::Slots` 表示"脚本在等机器"，但它**不吃帧**（机器自己读输入），机器结束时
  overlay 自己清掉，脚本的 `waitstate` 接着跑。
- **Game Corner 的手写 YES/NO 退场**：19 台机器的牌子脚本现在自己驱动
  （`…_SlotMachine`：`goto_if_unset FLAG_GOT_COIN_CASE` → `msgbox … MSGBOX_YESNO` →
  `specialvar GetRandomSlotMachineId` → `playslotmachine`）。既有的
  `game_corner_slot_machine` 测试按脚本路径改写（**打红原因是端口以前"持有 COIN CASE
  就算有"，而原作读 `FLAG_GOT_COIN_CASE`**——这个 flag 由 Celadon 餐厅那位先生设置，
  测试现在照原作也置它）。

### 2.4 earlyrival（+6 条）

- **`trainerbattle_earlyrival`**（宏 `asm/macros/event.inc:777-779` →
  `TRAINER_BATTLE_EARLY_RIVAL`，`src/battle_setup.c:822-824`）：**不走 intro**
  （`EventScript_DoNoIntroTrainerBattle`），收尾照 `CB2_EndTrainerBattle`（`:906-940`）——
  `VAR_RESULT` 是**布尔**（TRUE = 玩家被打倒），宏的 flags 里有
  `RIVAL_BATTLE_HEAL_AFTER`（`include/constants/battle.h:72`）时**输了自己回血**而不是白屏，
  两种结果都把教练的 flag 置上。端口用 `early_rival_battle: Option<(tid, flags)>` 记住这场
  的性质，战斗收尾时按上面这套写 VAR_RESULT。`RIVAL_BATTLE_*` 也进了 token 表。

### 2.5 电梯族（并集里顺手，+0）

- **`setdynamicwarp`**（`ScrCmd_setdynamicwarp`，`src/scrcmd.c:819-829`）：
  `MAP_DYNAMIC` 的目的地。端口的 `dynamic_warp_dest` 优先于"进来时记的 origin"
  （`do_warp`），用完即清。
- **四个函数**：
  - `GetElevatorFloor`（`:836-874`）：`VAR_ELEVATOR_FLOOR`（原作只把 Silph 1F-3F 展开成
    4/5/6，其余默认 4 = "1F"，端口照这个口径读自己的 `dynamic_warp_dest`）；
  - `DrawElevatorCurrentFloorWindow` / `CloseElevatorCurrentFloorWindow`（`:1094-1117`）：
    "Now on N F" 窗口（`sFloorNamePointers` 16 行照抄），端口按项目画法画；
  - `InitElevatorFloorSelectMenuPos`（`:931-1040`）：列表打开时停在目的地所在行，
    端口的 `ElevatorMenu` 多了 `set_cursor`；
  - `AnimateElevator`（`:1049-1091`）：`sElevatorAnimationDuration`（8..57）**逐行照抄**，
    每 3 帧翻转一次 pan（共 `duration` 次）+ `SE_ELEVATOR`，结束 `SE_DING_DONG`。
- 电梯**脚本**本身仍差 `special ListMenu`（列表 UI），所以这四条函数的调用点在脚本里还
  进不了 runnable 集；端口既有的 `ElevatorMenu`（A 键开列表）继续可用，两者共用同一个
  目的地模型。

## 三、接线（谁能跑到这些脚本）

- **sign（bg event）也走第二张表**：`CeladonCity_GameCorner` 的 19 台机器、
  Mt Ember/Dotted Hole/Tanoby 的盲文与开关、垃圾桶一族等标签都在这张表里；A 键读牌子的
  通用分支从 `start_object_script` 换成 `start_script`（**同时查两张表**）。
- **仍走手写分支的**（如实记）：隐藏道具拾取、Game Corner 海报后的暗道、Ruin Valley 的
  CUT 盲文门（端口对"点字门"的自有交互）、BILL 的 PC、垃圾桶牌子（三条既有测试钉住了
  那几行原文；`SetVermilionTrashCans` 与 VAR_TEMP_0/1 已对齐，下一步切脚本时状态是同一份）。

## 四、不做（写清楚）

- **联机族**：`EnterColosseumPlayerSpot`(6)、`ChooseHalfPartyForBattle`(4)、
  `TryBecomeLinkLeader` / `TryJoinLinkGroup`、`SavePlayerParty`、
  `IsWirelessAdapterConnected` 一族 —— 端口没有线缆/无线传输层，明确不做（挡住 20+ 条）。
- **Safari 族**：`EnterSafariMode`(3) 等；**相机对象族**：`SpawnCameraObject`/`RemoveCameraObject`；
  **博物馆化石图**：`OpenMuseumFossilPic`/`CloseMuseumFossilPic`（这是画框，不是脚本能力）。
- **`multichoicedefault`**(3)：带默认行的 `multichoice`——列表 UI 的变体，留给列表那一刀。
- 其余单条：`setobjectmovementtype`、`seteventmon`、`setweather`/`doweather`、
  `fadeinbgm`/`fadeoutbgm`、`multichoicegrid`。

## 五、剩余挡路 top10（M580 后实测）

**触发器侧**（33 条）：`EnterColosseumPlayerSpot` 6、`ChooseHalfPartyForBattle` 4、
`EnterSafariMode` 3、`IsThereRoomInAnyBoxForMorePokemon` 3、`RemoveCameraObject` 2、
`SpawnCameraObject` 2、`OpenMuseumFossilPic` 2、`CloseMuseumFossilPic` 2、
`multichoicedefault` 3（命令侧最大）、`ListMenu` 2。
**对象侧**（35 条）：`hideobjectat` 3、`seteventmon` 2、`messageautoscroll` 2、
`Field_AskSaveTheGame` 4、`IsWirelessAdapterConnected` 3、`ListMenu` 2、
`trywondercardscript`/`savebgm`/`setwarp`/`warpspinenter`/`giveegg` 各 1。

## 六、近似点（写清楚）

- **盲文没有点字字体**：`braillemessage` 印的是 slab 的 ASCII 原文（内容逐字节对），
  原作是 FWJPN 点字字形；`getbraillestringwidth` 因此用端口的拉丁字宽
  （三个字母 18px，原作 8px 点字格是 24px）——调用方只用它摆光标精灵，脚本逻辑不受影响。
- **`BrailleCursorToggle` 是 no-op**（依据：光标精灵不存在）。
- **垃圾桶牌子仍走手写分支**（见 §三）。
- **电梯的列表 UI** 仍由端口的 `ElevatorMenu` 提供（原作是 `special ListMenu`）。

## 七、测试（+5，app 1033 → 1038；total 1308）

1. `hidden_item_flag_seen_mon_and_shake_screen`：Route 10 的超级药水点被
   `SetHiddenItemFlag` 置旗后 itemfinder 的扫描不再认它；`SetSeenMon` 把 PIDGEY 记进
   seen；`ShakeScreen` 的 (0,3,4,2) 参数、每 2 帧翻转、8 帧后结束 + `SE_M_STRENGTH`。
2. `braille_message_prints_the_slab`：`braillemessage Braille_Text_ABC` → 盒子里的文本
   **逐字节** "ABC"（语料带 `$` 终结符）、`getbraillestringwidth` 写宽度、
   `BrailleCursorToggle` 是 no-op。
3. `trash_cans_and_slot_machine_commands`：`SetVermilionTrashCans` 掷出的两筒落在 1..15
   且互为网格邻居（±1/±5），并与端口的 `vermilion_switches` 一致；
   `GetRandomSlotMachineId` 落在 22 行表内、`playslotmachine` 把屏幕交给 M525 的机器
   （`mode = "slots"`）。
4. `early_rival_battles_skip_the_intro_and_answer_a_boolean`：Oak's lab 的
   `RIVAL_BATTLE_TUTORIAL` 两档——赢 → `VAR_RESULT = 0` + 教练 flag；
   输 → `VAR_RESULT = 1` **且回血不白屏**（还在原地图）。
5. `elevator_set_dynamic_warp_and_floor_window`：`setdynamicwarp` 落进
   `dynamic_warp_dest`；`GetElevatorFloor` / 楼层窗口开关 / 列表初始行 /
   `AnimateElevator` 的 3 帧一翻与 `SE_ELEVATOR`；最后踩电闸真的到 4F 的抬升板。
6. **改写 1 条**：`game_corner_slot_machine`（脚本路径 + `FLAG_GOT_COIN_CASE`）。

## 八、电池（M580，报告在 `docs/regression-m580/`）

三电池都先 `rm -rf` 输出目录再跑（`HEAD = 8aec2f3`），明细见 `battery.log`：

| 电池 | 结果 |
|---|---|
| `content_regression.py` | **23/23 pass**（22 个既有场景 + 新增 `mt-ember-braille-slab`） |
| `playthrough_frlg.py` | **pass**，reached `m01`–`m05` |
| `visual_oracle.py` | **19 场景**：18 个 0px + `summary_flip` 26px（0.0677%，带排除带）、ROM 侧 setup 稳定 diff 0px、**校准 3/3** |
| `verify_script_coverage.py` | object scripts **1250/1250/1215（127 commands）**；trigger scripts **491/491/458（塔 6/8）**；可引台词 1443；0 problems |
| `verify_script_coverage.py --calibrate` | **3/3**（注入故障仍是 `hideobjectat`） |
| `verify_story_text.py` | 192 行 0 diff（两层） |
| `extract_*.py --check` | 三张资产表都 up to date |
| `verify_pokemon_data.py` / `verify_trainers_data.py` | 0 diffs / 0 diffs |

归档文件：`battery.log`、`content_report.json`、`playthrough_report.json`、
`visual_report.json`、本 `notes.md`。

## 主代理复跑（推送前）

三份报告由主代理在**推送前 HEAD `b9f78e1`** 上重跑并覆盖（`engine_commit` 现即该
提交）：content **23/23**（含新增的 Mt Ember 盲文板）、playthrough **m01–m05**、
visual **19 场景**（18×0px + `summary_flip` 26px）+ **校准 3/3**；另跑
`cargo test -p firered-app` **1038 通过 / 0 失败**、`-p firered-data` **270 通过**、
`verify_script_coverage.py` **对象脚本 1215 / 127 命令、触发器脚本 491 → 458、
0 problems + 注错 3/3**、`verify_story_text.py` **192 行两相位 0 diff**。
