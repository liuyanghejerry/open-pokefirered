# M586 — 地图脚本表接进执行层（OnLoad / OnTransition / OnResume / OnFrame / WarpIntoMap）

审阅者的一条结构性意见："把 `OnFrame`、地图切换触发…逐步接入同一执行层"。这一轮把
**每张图自己的 `<Map>_MapScripts::` 表**抽成资产、按原作的五个时刻跑，并把端口手接的
对应物拆掉一批。

## 一、原作机制（照行号）

- `include/constants/map_scripts.h:4-10`：`ON_LOAD 1` / `ON_FRAME_TABLE 2` /
  `ON_TRANSITION 3` / `ON_WARP_INTO_MAP_TABLE 4` / `ON_RESUME 5` / `ON_DIVE_WARP 6` /
  `ON_RETURN_TO_FIELD 7`。
- `MapHeaderGetScriptTable(tag)`（`src/script.c:381-398`）按 tag 找入口；
  `MapHeaderRunScriptType(tag)`（`:400-405`）= `RunScriptImmediately(ptr)`——**不等按键**、
  一帧内跑完（`RunScriptImmediately`，`:375-379` 的 while 循环）。
- `MapHeaderCheckScriptTable(tag)`（`:407-432`）：变量比较表，逐条读
  `(var1, var2, script)`；`VarGet(var1) == VarGet(var2)` 命中就返回该脚本，`var1 == 0`
  是表尾。**注意**：`VarGet(idx)` 在 `idx` 不是变量时**返回 idx 本身**
  （`src/event_data.c:235-241`），所以第二格写的是字面量。
- `TryRunOnFrameMapScript()`（`:463-475`）每帧查 `ON_FRAME_TABLE`，命中就
  `ScriptContext_SetupScript`（**脚本跑完才回野外**）；`TryRunOnWarpIntoMapScript()`
  （`:479-490`）在对象出生后查 `ON_WARP_INTO_MAP_TABLE`。
- 调用点：`src/fieldmap.c:93`/`:100`（ON_LOAD）、`src/overworld.c:770`/`:807`
  （ON_TRANSITION）、`:783`/`:2122`/`:2447`（ON_RESUME）、`:2154`
  （ON_RETURN_TO_FIELD）、`:2131`/`:2148`（WARP_INTO_MAP）、
  `src/field_control_avatar.c:212`（每帧的 ON_FRAME）。

## 二、抽取（`scripts/extract_object_scripts.py`）

`<Map>_MapScripts::` 块（`map_script TAG, LABEL` 行 + `.byte 0` 收尾）抽成
**`assets/scripts/map_scripts.json`**：

```json
{ "maps": { "PalletTown": { "on_transition": "PalletTown_OnTransition",
                            "on_frame": "PalletTown_OnFrame" }, … },
  "maps_seen": 163, "compiled": 209, "runnable": 79,
  "scripts": { "<label>": { "runnable": …, "stmts": { … } } } }
```

- 表标签（`*_OnFrame` / `*_OnWarp`）的 `map_script_2 VAR, VALUE, DEST` 行是**数据**：
  抽取器把 DEST 当控制流目标收进闭包（`control_targets` 新增一条），但不对
  `map_script_2` 本身做"支持命令"判定——这样"表里每一行都跑得动"才叫 runnable。
- 顺手修掉一个抽取缺陷：`call_if_not_defeated TRAINER_X Dest`（**少一个逗号**，
  `RocketHideout_B1F/scripts.inc:7`）——汇编器按空白也切参数，目标取最后一个 token。
  修完 `out_of_table_calls` 归 **0**。
- 运行时的表查找与触发器通道**共用一张表**：`object_scripts::get_trigger` 先查
  coord/bg 表、再查地图脚本表；`is_map_label_runnable` 判地图脚本自己的 runnable。

**各 tag 的图数**（163 张带表的图里）：`on_transition` **130**、`on_frame` **58**、
`on_load` **55**、`on_resume` **47**、`on_warp_into_map` **33**、
`on_return_to_field` **2**（`on_dive_warp` 全作未用）。

## 三、运行时（`crates/firered-app/src/game.rs`）

- 三个"立刻跑"的入口：`run_map_script_now(map, tag)`（ON_LOAD / ON_TRANSITION /
  ON_RESUME / ON_RETURN_TO_FIELD）、`run_map_warp_into_table(map)`、
  `try_run_on_frame_map_script()`（每帧）。
- 时刻：
  - **ON_TRANSITION**：进图、**临时变量块清零之后、NPC 出生之前**（它的
    `setobjectxyperm` 决定对象站哪），`enter_map` 里与 `new()` 的初始图各一次；
  - **ON_LOAD / ON_RESUME**：NPC 出生之后（地图与对象都在位时）——与 `InitMap()`
    的顺序一致；
  - **WARP_INTO_MAP**：对象出生后立刻查一次（同 `TryRunOnWarpIntoMapScript`）；
  - **ON_FRAME_TABLE**：每帧在 `update` 的脚本 tick 之后、读输入之前查一次，命中就
    由 `start_script_at(root, DEST, None)` 起跑——行目标是**表标签闭包里的一个块**，
    所以 run 的 root 是表标签、入口是那一块；
  - **ON_RESUME / ON_RETURN_TO_FIELD**：战斗收尾（回到野外）时各一次——传说宝可梦那
    批 `call_if_set FLAG_SYS_SPECIAL_WILD_BATTLE, …TryRemove…` 就挂在这个时刻。
- **"立刻跑"的语义**：`RunScriptImmediately` 不等按键、不走 `lockall` 那套；端口的
  run 只做数据搬运（`setvar`/`setflag`/`call`/`setmetatile`/`setobjectxyperm`…），一帧
  跑完（M585 的"跑到该等的地方"语义正好）。
- 顺手修一个被这轮暴露的旧账：`waitdooranim` 以前等的是"门任务还在不在"，而 M578
  给脚本的门加了 `hold`（末帧停住）⇒ 任务永不结束、`waitdooranim` 卡死；改成照
  `IsDoorAnimationStopped` 等**动画的 16 帧**跑完（门画面仍留着）。

## 四、拆手写（数据覆盖的改成数据驱动）

**已经由数据接管**：**79** 个 map/tag 对（`on_load` 47、`on_transition` 17、
`on_resume` 10、`on_frame` 5）。删掉的手写代码两块：

1. **Silph Co 的门**：`fn apply_silph_doors`（整函数 + 调用）——10 张图的 `OnLoad`
   自己 `call_if_unset FLAG_SILPH_*_DOOR_*, EventScript_Close*Door*` → `setmetatile`，
   旗标与 metatile 与端口原来那张表**同源**。
2. **胜利之路的岩石路障**：`apply_map_onload` 里的 VR 段——3 张图的 `OnLoad` 自己
   `call_if_ne VAR_MAP_SCENE_VICTORY_ROAD_*, 100, …SetRockBarrier`。

**留着的手写**（37 个可跑的 map/tag 对，见 `MAP_SCRIPTS_HAND_WRITTEN` 的逐条理由）：
`ViridianCity_Mart`（OAK'S PARCEL 场面的手写重建）、`FourIsland`（对手码头戏）、
`FourIsland_IcefallCave_Back`（Lorelei/冰瀑链）、`SaffronCity_PokemonTrainerFanClub`
（首批粉丝场面：粉丝计数与逐人摆位）、四间联盟房（横幅）、`TrainerTower*`（塔自己的
状态机）。**留下的理由**统一是"端口侧的场面还是重建版，数据搬不动它"；等这些场面
按数据改写时逐一删。

另：**两个旗标拼写对齐**——数据脚本读的是原作的旗标，端口的手写场面必须写同一批：
Bill 的 `FLAG_HELPED_BILL_IN_SEA_COTTAGE` / `FLAG_GOT_SS_TICKET`（Route25_SeaCottage
的 OnTransition 会照它决定是否重摆 POKéMON 形的 BILL）、Mewtwo 的
`FLAG_FOUGHT_MEWTWO`（CeruleanCave_B1F 的 OnTransition 照它决定要不要 `clearflag
FLAG_HIDE_MEWTWO`）。这两处一对齐，`bill_hands_over_the_ss_ticket` 与
`mewtwo_celio_and_national_dex` 就自己回了绿。

## 五、测试（+4；app 1062 → **1066**，data 270，合计 **1336**）

1. `map_script_tags_run_at_their_own_moments`：表是数据（tag→label、runnable、
   163/209/79 的规模）；ON_LOAD（SeafoamIslands_B4F 的 `NUM_BOULDERS_PRESENT`
   = VAR_TEMP_2 计数：2 → 1 → 0）；ON_TRANSITION（MtMoon_B2F 的化石：拿走旗标在时
   藏、清掉旗标后又出现——`call_if_unset` 的 `clearflag`）。
2. `on_frame_table_rows_fire_on_the_var_match`（OneIsland 的 `OnFrame`：
   `VAR_MAP_SCENE_ONE_ISLAND_HARBOR == 2` 命中 → Bill 领玩家进 PC 中心的整段场面，
   期间输入不生效、不会重复命中；场面自己把变量推到 3，跑完才把野外交回来）。
3. `silph_doors_and_victory_road_barriers_are_data_driven`：两族真图——
   SilphCo_2F 的门（10 张图都有可跑的 OnLoad）与 VictoryRoad_1F 的路障。
4. `on_resume_removes_the_caught_static_legendary`：CeruleanCave_B1F 的 OnResume
   按 `GetBattleOutcome`——**只有捕获**才 `removeobject`（赢或逃都留着），
   与 `TryRemoveMewtwo` 的 `goto_if_ne VAR_RESULT, B_OUTCOME_CAUGHT` 一致。

**被打红并按原作改写的既有断言（1 条）**：`an_object_with_its_flag_up_is_off_the_map`
——它原本断言"给 MEWTWO 挂上 `FLAG_HIDE_MEWTWO` 再进图就看不见他"，而原作的
CeruleanCave_B1F `OnTransition` 在**没打过**时会 `clearflag FLAG_HIDE_MEWTWO` 把他
重新摆出来（`call_if_unset FLAG_FOUGHT_MEWTWO, …_ShowMewtwo`）。改写后按原作的成对
旗标断言（`FLAG_FOUGHT_MEWTWO` + `FLAG_HIDE_MEWTWO` 才是"他不在了"），并保留
"`FLAG_HIDE_MEWTWO` 单独挡不住 OnTransition"这一条。

## 六、数字

| 指标 | M585 | M586 |
|---|---|---|
| 测试 | app 1059 + data 270 = 1329 | app **1066** + data 270 = **1336** |
| 对象脚本 runnable | 1215/1250 | 1215/1250（不变） |
| 触发器表 | 458/491 | 458/491（不变） |
| **地图脚本表** | — | **163 张图 / 209 标签 / 79 可跑** |
| 表外 call/goto 目标 | 0 | **0**（顺手修掉一个少逗号的宏调用） |
| 数据驱动的 map/tag 对 | — | **79**（另 37 个可跑但对保留手写） |

## 七、电池（M586，报告在 `docs/regression-m586/`）

三电池都先 `rm -rf` 输出目录再跑，明细见 `battery.log`：

| 电池 | 结果 |
|---|---|
| `content_regression.py` | **23/23 pass** |
| `playthrough_frlg.py` | **pass**，reached `m01`–`m05` |
| `visual_oracle.py` | **21 场景**：**18 个 0px** + `summary_flip` 26px + `battle_move_anim` 223px / `battle_move_anim_growl` 371px（两者维持 needs_review）；校准 **3/3** |
| `verify_script_coverage.py` | 对象 **1250/1250/1215（127 命令）**；**地图脚本 163 张图 / 209 编译 / 79 可跑**；触发器 491/491/458；可引台词 1443；0 problems |
| `verify_script_coverage.py --calibrate` | **3/3** |
| `verify_story_text.py` | 192 行 0 diff |
| `extract_object_scripts.py --check` | up to date（三张表都在） |
| `verify_pokemon_data.py` / `verify_trainers_data.py` | 0 diffs / 0 diffs |

归档：`battery.log`、`content_report.json`、`playthrough_report.json`、
`visual_report.json`、本 `notes.md`。

## 主代理：依赖表 + 推送前复跑

- **新增 `scripts/blocking_dependencies.py`**（审阅者要的"按修一次能改善多少内容排期"的
  输入）：从**实际发布的资产**现算每个缺口挡住多少条脚本、其中多少条**只差它一条**
  （独挡），并列出动画兜底模板与音频表。报告 `dependencies.md`（同目录）。
  当前头部：`setworldmapflag` 挡 51/**独挡 40**、`map_script_2` 挡 32、
  `setrespawn` 挡 21/**独挡 17**、`setobjectmovementtype` 挡 17、`turnobject` 挡 13、
  天气两条各 8、`savebgm` 6；special 侧 `DoPokemonLeagueLightingEffect` **独挡 5**、
  `StartOldManTutorialBattle` **独挡 3**。
- **主代理复跑（推送前）**：`cargo test -p firered-app` **1066 通过 / 0 失败**、
  `-p firered-data` **270 通过**；content **23/23**、playthrough **m01–m05**、
  visual **21 场景**（`--strict`：`strict exit=1`，仅
  `battle_move_anim` 0.5807% 与 `battle_move_anim_growl` 0.9661% 两条 needs_review）
  + 校准 3/3；覆盖审计：对象 1215/1250、地图脚本表 163 图 209 标签 79 可跑
  （on_transition 130 / on_frame 58 / on_load 55 / on_resume 47 / on_warp 33 /
  on_return_to_field 2）、触发器 458/491。
