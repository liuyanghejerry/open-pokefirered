# M1054 —— 狩猎地带的出园戏（`ExitWarpIn`/`ExitEarly`/`ExitWalkIn`）+ `TimesUp`

日期：2026-10-01。仓库 HEAD `b6bd189b`（M1053 之后）。作业单：M1054；依据是 M1053 的
`docs/regression-m1053/notes.md` **§6.1 与 §6.2**（那两节把缺口查清了，本片落地）。

**状态：绿（并行 23/23）** —— 原作依据见 §1，改动见 §2，单测见 §3，实机数字见 §4，
门控见 §5，遗留见 §6。

## 1. 原作依据（逐条，行号自己核过）

### 1.1 进园：var 从哪来

`data/maps/FuchsiaCity_SafariZone_Entrance/scripts.inc:112-134`
（`…_EventScript_TryEnterSafariZone`）：`removemoney 500` + 30 SAFARI BALLs 的台词之后

```
	special EnterSafariMode
	setvar VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE, 2      @ :131
	warp MAP_SAFARI_ZONE_CENTER, 255, 26, 30
```

—— **var 是在 warp 之前一行置 2 的**，整趟访问期间一直是 2（没有任何脚本把它清零）。

### 1.2 出园：`Exit` 的三段与入口屋的 OnFrame

`data/scripts/safari_zone.inc`：

| 行 | 脚本 | 做什么 |
|---|---|---|
| :1-5 | `SafariZone_EventScript_OutOfBallsMidBattle` | `setvar …, 3` + `ExitSafariMode` + `setwarp` 回入口屋 |
| :7-12 | `SafariZone_EventScript_Exit` | `setvar …, 1` + `special ExitSafariMode` + `warp MAP_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE, 4, 1` + `waitstate` |
| :24-29 | `SafariZone_EventScript_TimesUp` | `lockall` + `playse SE_DING_DONG` + `msgbox SafariZone_Text_TimesUp` + `goto Exit` |

`data/maps/FuchsiaCity_SafariZone_Entrance/scripts.inc:5-9`（`_OnFrame` 表，键都是同一个 var）：

```
	map_script_2 VAR_…_SAFARI_ZONE_ENTRANCE, 1, …_EventScript_ExitWarpIn
	map_script_2 VAR_…_SAFARI_ZONE_ENTRANCE, 2, …_EventScript_ExitEarly
	map_script_2 VAR_…_SAFARI_ZONE_ENTRANCE, 3, …_EventScript_ExitWalkIn
```

- **var 1（`ExitWarpIn`，:27-37）**：步数/球用完的离场（`TimesUp` 走 `Exit` 就是这条）。
  `lockall` + 台词 `…_Text_CatchFairShareComeAgain`（"Did you catch your fair
  share? Come again!"）+ `applymovement LOCALID_PLAYER, …_Movement_Exit`（`walk_down`
  ×2，:63-66）+ `special ExitSafariMode` + `setvar …, 0`。
- **var 2（`ExitEarly`，:40-52）**：**带着步数走回入口屋**时问一句
  `…_Text_GoingToLeaveSafariZoneEarly`（"Are you going to leave the SAFARI ZONE
  early?"，`MSGBOX_YESNO`）。答 **YES** → `…_Text_PleaseReturnSafariBalls` +
  同样的 `Movement_Exit` + `ExitSafariMode` + `setvar …, 0`；答 **NO** →
  `…_ReturnToSafariZone`（:54-61）：`…_Text_GoodLuck` + `Movement_ReEnter`
  （`walk_up`）+ `warp MAP_SAFARI_ZONE_CENTER, 26, 30`（回到 CENTER 的出口垫，
  访问照旧开着、var 照旧是 2）。
- **var 3（`ExitWalkIn`，:12-24）**：球在中途用光（`CB2_EndSafariBattle` →
  `SafariZone_EventScript_OutOfBalls{,MidBattle}`，src/safari_zone.c:57-78）。
  本片把这条也接上了表，但**触发它的那两条路径端口还没有**（见 §6）。

### 1.3 步数用尽：`SafariZoneTakeStep`

`src/safari_zone.c:42-53`：

```c
bool8 SafariZoneTakeStep(void)
{
    if (GetSafariZoneFlag() == FALSE) return FALSE;
    gSafariZoneStepCounter--;
    if (gSafariZoneStepCounter == 0) { ScriptContext_SetupScript(SafariZone_EventScript_TimesUp); return TRUE; }
    return FALSE;
}
```

调用点在 `src/field_control_avatar.c:677`（`TryStartStepCountScript` 的尾巴），而那个函数
是 `ProcessPlayerFieldInput` 的一部分 —— **只在玩家自己走了一步时跑**
（`input->tookStep`），而且 `DoCB1_Overworld` 在 `ArePlayerFieldControlsLocked()` 为真时
整个调用都跳过（`src/overworld.c:1403`）。`ExitSafariMode` 本身
（`src/safari_zone.c:34-39`）= `ResetSafariZoneFlag` + `gNumSafariBalls = 0` +
`gSafariZoneStepCounter = 0`。

### 1.4 白屏也会收掉访问

`Overworld_ResetStateAfterWhitingOut`（`src/overworld.c:328-340`）除了
`FlagClear(FLAG_SYS_SAFARI_MODE)`，还有
**`VarSet(VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE, 0)`**（同一行也在
Fly / Teleport / Dig-EscapeRope 的 Reset 里，:288-324）。端口原来只清了 flag；
var 一旦承载语义，这一行就必须跟（否则白屏后走进入口屋会误放"提前出园"的戏）。

### 1.5 门里那一格：`Task_ExitDoor`

`FieldCB_WarpExitFadeFromBlack` → `SetUpWarpExitTask`（src/field_fadetransition.c:242-300）对
门形 warp（`MetatileBehavior_IsWarpDoor_2`）选 `Task_ExitDoor`，它在淡入结束后给玩家一条
`MOVEMENT_ACTION_WALK_NORMAL_DOWN`（:317-370，case 7）：**原作从门里出来会自己往前走一格**，
所以上面那些 `Movement_Exit`（walk_down ×2）在图上是 (4,2) → (4,4)，`Movement_ReEnter`
的 `walk_up` 是 (4,2) → (4,1)（踩回门垫）。端口没有这个"出门口一步"（M268 的落地就是
warp 数据那一格），所以端口里玩家停在 **(4,1)**、戏里的两步走到 **(4,3)**。见 §6。

## 2. 改动

| # | 文件:位置 | 改动 | 理由 |
|---|---|---|---|
| 1 | `scripts/extract_object_scripts.py`（`SPECIALS`） | 加 `ExitSafariMode` | §1.1/1.2 的两处脚本都要它；只有它是那一族脚本的拦路石（见 §2.1） |
| 2 | 同上（`engine` 标签表 + 产出的 `labels`） | 加 `SafariZone_EventScript_TimesUp` | 它是**引擎**起的脚本（§1.3），没有任何地图数据能走到它 —— 与 `EventScript_FieldPoison` 同一类 |
| 3 | `assets/scripts/map_scripts.json` / `objects.json`（重跑抽取） | `…_OnFrame` 由 `runnable:false`（gap `special ExitSafariMode`）变 `true`（183 → **184**）；engine 7 → **8**（runnable 6 → 7），`TimesUp` 的闭包（含 `goto` 的 `Exit` 段）进表 | 数据是编译产物，不是手写 |
| 4 | `game.rs`（`special` 分派，`AnimateTeleporterCable` 之后） | `"ExitSafariMode" => self.exit_safari()` | 执行器的入口 |
| 5 | `game.rs`（`exit_safari`） | 文档注释改成 `safari_zone.c:34-39` 的语义；行为不变（回收 SAFARI_BALL + 清 `safari_active/safari_steps`） | 它现在只由脚本调用 |
| 6 | `game.rs`（`resolve_warp_dest`） | 进园那条：付费成功后 `setvar …, 2`（原作 :131 的同一行）；出园那条：**不再 `exit_safari()`**，改成"访问还开着就补一句 var=2"，访问由入口屋的戏收 | 出园那一刻访问只是"换个地方"，收尾是 `ExitSafariMode` 的事 |
| 7 | `game.rs`（步数钩子，`on_arrive` 内） | 步数归零不再只发 notice：起 `SafariZone_EventScript_TimesUp`（`lockall` + `playse SE_DING_DONG` + 台词 + `Exit` 的 warp） | §1.3 |
| 8 | `game.rs`（`on_arrive` 的 coord 事件段） | 新增 `coord_active = script_run.is_none() && !script_lock`：**锁场地时不跑 coord 事件** | §1.3 的同一把锁：`ProcessPlayerFieldInput` 在锁场地时不跑，被脚本走过去的计数器行因此不会问第二遍钱（这是出园戏能成立的前提） |
| 9 | `game.rs`（`try_run_on_frame_map_script`） | 加 `|| self.warp_anim.is_some()` | 同上：warp 期间场地是锁的（`FieldCB_WarpExitFadeFromBlack` 锁到 `ExitWarpFadeInScreen` 的任务结束）。不修的话，进园那一下会在**淡出中的入口屋**里把 var=2 读成"提前出园"，戏就开在错误的瞬间（实测：见 §3.1 的注） |
| 10 | `game.rs`（`do_whiteout`） | 清 `VAR_…_SAFARI_ZONE_ENTRANCE` | §1.4 |
| 11 | `game.rs`（tests） | 5 条新单测（§3）+ 旧 `safari_pay_ticks_and_exit` 的出园半边换成新语义 + `every_whitelisted_special_has_an_implementation` 的白名单加 `ExitSafariMode` | 只加不减 |
| 12 | `scripts/playthrough_frlg.py`（m23 段头 + `safari_house_out`） | 驱动改成**照原作回答出口戏**，不再走 M1053 的绕法（§4.1） | 缺口已补 |
| 13 | `scripts/content_regression.py` + `scripts/oracle_fixtures/`（新增 2 个 fixture） | 新场景 `safari-zone-exit-scene`（§3.3）；fixture 钉 `FuchsiaCity_SafariZone_Entrance/scripts.inc` 与 `data/scripts/safari_zone.inc` | "预期不从重制版输出反推" |
| 14 | `docs/TEST_REGRESSION.md` / `docs/PROGRESS.md` | 口径数字与 m23 那行描述 | 文档跟上 |

**没有改动的**：`crates/firered/` 的生产代码除上表 4-10（都在 `game.rs`）外一律未动；
`scripts/playthrough-checkpoints/`（一个字节都没写，见 §4.3）；腿码本身（m23 的路线一步没变）。

### 2.1 为什么只加 `ExitSafariMode` 一个 special 名字

抽取器把"闭包里有不支持的命令/special"的脚本整个排除在 `runnable` 之外。改动前全库
**只有一条**脚本的 gap 是 `special ExitSafariMode`（`…_SafariZone_Entrance_OnFrame`）；
`objects.json` / `triggers.json` / `map_references.json` / `specials.json` 重跑后**逐字节
未变**（`python3 scripts/extract_object_scripts.py --check` 通过）：

```
=== objects.json        （空 diff）
=== triggers.json       （空 diff）
=== map_references.json （空 diff）
=== specials.json       （空 diff）
=== map_scripts.json    183 -> 184 runnable；…_OnFrame 的 gap 清空
```

进场的计数器行（`…_EventScript_EntryTrigger` → `…_AskEnterSafariZone`）**没有**跟着变
runnable：它的 gap 是 **`special IsThereRoomInAnyBoxForMorePokemon`**（`CheckSpaceForMons`
那一支，scripts.inc:151-158），与本片无关；进场的引擎路径按作业单没动（端口仍在
`safari_entry_answer` 里手写那套 ¥500/30 球的台词与扣款）。

## 3. 代码与单测

### 3.1 出园戏（`FuchsiaCity_SafariZone_Entrance` 走数据）

`try_run_on_frame_map_script` 每次场地空闲都会查表；`…_OnFrame` 三条行按 var 分派，
执行器走的就是编译出来的语句（`lockall` / `msgbox` / `applymovement` / `special
ExitSafariMode` / `setvar` / `warp` / `releaseall`）。

实测（`cargo test -p firered-app --lib safari_ -- --nocapture` 的开发过程）：
- 未加改动 9（`warp_anim` 守卫）时，进园那一下就会踩到 OnFrame：玩家还在**淡出中的
  入口屋**里、var 已是 2 → `ExitEarly` 起跑（`lockall` + 台词），随后 warp 落地到
  CENTER，而脚本还在跑 → `safari_zone_gates` / `safari_pay_ticks_and_exit` 两条旧单测
  立刻变红（步数不动、北门不响应）。加上守卫后全绿 —— **这就是那条守卫的原作依据**
  （§1.3 的锁）。
- 未加改动 8（coord 守卫）时，`ExitWarpIn`/`ExitEarly` 自己的 `walk_down` 落到计数器行
  (4,3) 会再弹一次"Would you like to play?"（因为玩家的"步"从 `on_arrive` 走，而
  `on_arrive` 不看锁）。

### 3.2 新增/改写的单测

| 单测 | 钉住什么 |
|---|---|
| `safari_exit_scene_is_wired_from_data` | 数据接线：`…_OnFrame` runnable、三条 `map_script_2` 行逐字（var/值/目标）、`TimesUp` 闭包 runnable 且带 `Exit` 段（`setvar …, 1` + `warp …, 4, 1`） |
| `safari_exit_early_asks_first_and_no_goes_back` | 进园那一步把 var 置 2；出口垫落 (4,1)；问句原文与光标在 YES；答 NO → 回 CENTER (26,30)、访问仍开、球仍在 |
| `safari_exit_early_yes_returns_the_balls_and_clears_the_row` | 答 YES → 走完戏后 var=0、球归零、玩家在 (4,3)、**没被再问一次钱**；随后自己走出前门也没有框 |
| `safari_times_up_walks_the_visitor_out_through_the_scene` | 步数归零 → PA 台词 + `SE_DING_DONG` 占住场地（`safari_active` 还是真）；翻完页 → 落在入口屋 (4,1) → 第 1 行 `ExitWarpIn` 收尾 → (4,3)、var=0、球归零 |
| `safari_step_counter_skips_the_field_poison_step` | 毒发那一步不扣访问的步数（原作 `TryStartStepCountScript` 的顺序）；去掉守卫这条单测立刻红（实测） |
| `safari_pay_ticks_and_exit`（改写半边） | 保留付费/计数/存读档；出园的旧断言（"步数归零=访问结束"）按新语义删掉，行为由上面三条覆盖 |
| `every_whitelisted_special_has_an_implementation` | 白名单加 `ExitSafariMode`（该测试拿 `runnable_labels()` 反查执行器，`TimesUp` 进表后立刻把它抓了出来） |

**单测计数**：app **1541 passed / 0 failed / 11 ignored**（基线 1536 → +5）。

### 3.3 内容回归新场景 `safari-zone-exit-scene`

一次连续访问（证据 `/tmp/m1054/content/safari-zone-exit-scene-1/observations.json`）：

| 观察点 | state |
|---|---|
| 计数器行提问 | house (4,3)、safari [0,0]、money 3000 |
| 票已付 | house (4,3)、safari [1,600]、money 2500、SAFARI_BALL×30 |
| 进园 | SafariZone_Center (26,30)、safari [1,599] |
| 提前出园的问句 | house (4,1)、safari [1,598] |
| 答 NO | SafariZone_Center (26,30)、safari [1,597]、球仍 30 |
| 答 YES | house (4,3)、safari [0,0]、球 0、money 2500（**没再收钱**） |
| 走出前门 | FuchsiaCity (24,5)、money 2500 |

## 4. 实机数字

### 4.1 驱动侧：`safari_house_out` 的改法（M1053 §2.1 的绕法退休）

M1053 的绕法（走到 (4,2)、按"下"踩计数器行、把 `dchoice` 光标挪到第 2 行答 **NO**、
再走 (4,6)/(4,7) 出屋）在出口戏落地后**不再被走到**：垫子落地那一刻 OnFrame 就开始了，
玩家根本没有自由步。新 `safari_house_out` 只做三件事：

1. **翻箱**：`dchoice_live` 时把光标挪到第 0 行（YES）并按下 —— 这是"我确实要出园"；
   `mode == "dialog"` 时按一次 A 翻页；`script || locked` 时 `step(6)` 等戏自己的走位
   （`Movement_Exit` 两步）；`safari[0]` 还是真就再等 4 帧（落地帧到 OnFrame 起跑之间）。
2. 断言戏把访问收干净（`safari[0]` 为假）—— **不是**放宽断言，而是把"访问必须结束"
   这件事从"绕过去之后自然成立"换成"戏自己必须做到"。
3. 走 `SAFARI_HOUSE_OUT_AISLE`(4,6) → 前门 → FuchsiaCity。

**理由**：出口戏是原作行为、驱动没有理由继续模拟"玩家自己走那条过道"。**没有放宽任何
断言**：`money` 那一侧原本写的是 `require(st["money"] == purse)`（绕法不许再收一次钱），
现在由引擎的 coord 守卫保证（戏自己走过那行时不问），内容回归还有一条独立断言
（§3.3 的 money 2500）。路线（m22 四区逆向、CENTER 出口垫、进城补给、道馆迷宫、KOGA）
**一步没动**。

### 4.2 单腿（`--from m22_surf_hm --until m23_soul_badge`，从 M1053 的存档起跑）

| 趟 | 结果 | 墙钟 | 战斗 | 白屏 | 收尾 |
|---|---|---|---|---|---|
| leg（改完即跑） | **PASS** | 30.8 s | 11 | 0 | `FuchsiaCity_Gym (7,14)`、money 10816、`CHARIZARD 53` 8/151、`TM06×1`、trainers 119 |
| leg（收工前在冻结源码上复跑，`/tmp/m1054/leg-m23-final/`） | **PASS** | 30.2 s | 11 | 0 | 同上 |

（对照 M1053 的两趟 30.5 / 31.3 s：同一档、同一串输入，出口戏只多了两个框。）
**这条腿是从"存档里 var=0 但访问还开着"的档起跑的**（M1053 的检查点就是这种），
正好验证 §2 改动 6 的后半截：`resolve_warp_dest` 在出口垫上补 var=2 → 戏照常开。

### 4.3 检查点集

**一个字节都没动**（`scripts/playthrough-checkpoints/` 的 mtime 与 sha256 见 §5 的证据
目录；本片是 `--from` 段跑的只读消费者）。

## 5. 门控

| 门 | 数字 | 证据 |
|---|---|---|
| app 单测 | **1541 passed / 0 failed / 11 ignored**（基线 1536 + 5） | `/tmp/m1054/gates/app_tests.txt` |
| data 单测 | **322 passed / 0 failed** | `/tmp/m1054/gates/data_tests.txt` |
| 内容回归 | **38/38 pass**（37 + 新 `safari-zone-exit-scene`；收工前在冻结源码上复跑，65.2 s） | `/tmp/m1054/content/report.json`、`/tmp/m1054/gates/content.log` |
| oracle | **79 场景全 pass**、`strict_ok: true`、`calibration_ok: true`；全库残差合计 **2 px**（唯一非零就是 `battle_transition_trainer` 那 2 px 老账，`worst_frame` 73）；收工前在冻结源码上复跑 902.8 s | `/tmp/m1054/oracle/report.json`、`/tmp/m1054/gates/oracle.log` |
| playthrough 单腿 | m22_surf_hm → m23_soul_badge **PASS**（30.8 s、11 战、0 白屏；收尾 money 10816、`CHARIZARD 53` 8/151、`TM06×1`、trainers 119） | `/tmp/m1054/leg-m23/` |
| playthrough 并行 | **23/23**（`status pass`、579 战 / 13 白屏、最慢段 272.9 s、墙钟 273.7 s、exit 0；收工前在冻结源码上复跑，两趟同形）；`seg13_m23_soul_badge`（含出口戏那一段）**PASS 29.3 s / 11 战 / 0 白屏** | `/tmp/m1054/gates/parallel.log`、`/tmp/m1054/parallel/` |
| 覆盖率审计 | `verify_script_coverage.py` exit 0（map scripts 184 runnable、gap 列表里已无 `…_OnFrame`） | `/tmp/m1054/gates/coverage.log` |
| 抽取器自检 | `extract_object_scripts.py --check`：up to date | `/tmp/m1054/gates/extract_check.log` |
| **完整电池（21 阶段，父代理复核跑）** | **全部阶段 PASS、30 分 42 秒、exit 0** —— app 51 s、data 3 s、content 63 s（**38/38**；电池那一行的说明文字仍写 37/37，父代理顺手改成 38/38）、oracle 918 s（79 场景严格）、playthrough 269 s（**23/23**）、move_anim 四层自检 18 s、其余全 PASS、`blocking` REPORT | `/tmp/m1054/battery/`、`/tmp/m1054/battery-run.log` |

## 6. 端口缺口与遗留（本片没做的）

1. **球用光的两个方向**（原作 `SafariZone_EventScript_OutOfBalls{,MidBattle}` 与引擎侧的
   `CB2_EndSafariBattle` 三岔口，src/safari_zone.c:57-78）：端口还没有"中途用光球/球不够"
   的收尾路径。OnFrame 第 3 行 `ExitWalkIn` 已经接在表上（数据 runnable），但没有脚本会把
   var 置 3。
2. **门里那一格**（§1.5）：`Task_ExitDoor` 的"出门走一步"端口没有，所以出口戏的两步停在
   (4,3) 而不是原作的 (4,4)，`ReturnToSafariZone` 的 `walk_up` 撞的是上墙（warp 本身
   不受影响）。这是 port 全局的落地模型（所有门都一样），不在本片范围。
3. **步数只算玩家自己的步**：原作 `SafariZoneTakeStep` 只在 `input->tookStep` 时跑，端口
   的 `on_arrive` 对**脚本走位**也记账（本片实测：NO 分支那条撞墙的 `walk_up` 也扣了 1 步，
   600 → 599）。这是端口全局的步数模型的账（`total_steps`/毒/友情/孵蛋同一个入口），
   不在本片范围。本片按原作把**毒发那一步**排除掉了（`TryStartStepCountScript` 在毒分支
   `return TRUE`，`SafariZoneTakeStep` 因此不会被调用；不排除的话，毒发那一步会起
   FieldPoison 脚本、`start_script_at` 拿不到场地 → `TimesUp` 静默丢掉、访问停在 0 步
   开着）。
4. **Continue 会清掉访问**：原作 `Overworld_ResetStateOnContinue`（src/overworld.c:343-348）
   在读档时也清 `FLAG_SYS_SAFARI_MODE` 与这个 var；端口把访问状态存进存档并原样恢复
   （m22_surf_hm 检查点就是 `safari_active=true, 306 步`）。**没改**：改了会动检查点集的
   语义（本片不许动那份档），而且"读档继续一次付费的访问"是本仓库有意的选择。
5. **Fly/Teleport/Dig/EscapeRope 的 var 清零**：原作四个 Reset（src/overworld.c:288-324）
   与本片改的白屏 Reset 是同一段拷贝，端口只在这些路径上重置了 `flash_active` 一类的
   子集；var 只跟了白屏（最可能撞到的那条）。`allow_escaping=false` 的园区地图本来也
   不许 ESCAPE ROPE/DIG。
6. **`exit_safari` 的 notice**：`special ExitSafariMode` 仍会点亮端口自己的横幅
   "Thanks for visiting the Safari Zone!"（原作没有这条 UI）。它只是顶栏的自绘提示、
   不挡输入，本片保留（m1030 起就有）。
