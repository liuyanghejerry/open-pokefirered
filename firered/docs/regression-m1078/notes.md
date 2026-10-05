# M1078 —— Safari 机制审计与对齐

日期：2026-10-06。仓库 HEAD `618f4dcc`（M1077；本片改动留在工作树，**不提交**）。
作业单 `.kimi-code/m1078-workorder.md`，范围来自 `.kimi-code/m1060-audit.md` 结尾
"这一轮没查的"点名的 **SAFARI**（当时只写了一句"SAFARI 未查"）。方法照 m1075：
先只读审计（逐条给原作 `路径:行号` 与端口位置），再把**真偏差**修掉（每条带正/负例
单测），改完跑门控。原作参考只读 `/Users/liuyanghe02/develop/pokefirered`。

**状态：四条审计面（Safari 战斗 / 入场与步数 / 遇敌表 / CatchRate 抽样口径）全部走完；
4 条真偏差落地（3 条机制 + 1 条状态清理），app 1638 → **1642**（+4 支单测、0 删）、
data 326 不动；门控见 §4。**

---

## 1. 审计表

行号：原作 `/Users/liuyanghe02/develop/pokefirered`（只读）、端口当前工作树。
"一致"= 逐条对过语义与数值；"偏差"= 有真差异（§2 逐条修法与依据）；
"未实现/未查"= 端口没做或本轮没下结论（列在 §5）。

### 1.1 Safari 战斗（喂食/掷石、SAFARI BALL、每回合逃跑、文案）

| # | 项 | 原作 | 端口 | 结论 |
|---|---|---|---|---|
| S1 | 入场初始化：`safariRockThrowCounter = 0`、`safariBaitThrowCounter = 0`、`safariCatchFactor = catchRate * 100 / 1275`、`safariEscapeFactor = safariZoneFleeRate * 100 / 1275`（≤1 抬到 2） | `src/battle_main.c:2282-2287` | `battle.rs:3615-3625`（`new_safari`：`escape_factor = max(rate*100/1275, 2)`、`catch_factor = catchRate*100/1275`）| 一致 |
| S2 | 掷石：`rockCounter += Random()%5+2`（封顶 6）、清 bait、`catchFactor <<= 1`（封顶 20） | `src/battle_main.c:4399-4411` `HandleAction_ThrowRock` | `battle.rs:5322-5337`（菜单 slot 2）| 一致 |
| S3 | 喂食：`baitCounter += Random()%5+2`（封顶 6）、清 rock、`catchFactor >>= 1`（≤2 → 3） | `src/battle_main.c:4383-4395` `HandleAction_ThrowBait` | `battle.rs:5303-5321`（菜单 slot 1）| 一致 |
| S4 | 每回合的"看着/生气/吃"节拍：`HandleAction_WatchesCarefully` 递减**当前那一支**计数器；rock 归零时把 `catchFactor` 复位成种族的 base；rock 未归零 → `B_MSG_MON_ANGRY`，bait 未归零 → `B_MSG_MON_EATING`，任一支刚归零或两支都空 → `B_MSG_MON_WATCHING` | `src/battle_main.c:4334-4366`；文案表 `src/battle_message.c:1188-1193` | 改前只在掷石/喂食那一下 tick、恒定印 "got angered/calmed"，球破壳那一回合**不印** → §2.1 修（`safari_watch_tick` 现在返回对应的三句之一）| **偏差** |
| S5 | **逃跑判定每回合都有**：`AI_Safari`（`if_random_safari_flee` → `flee` / `watch`）是 AI 脚本，在**选行动时**跑（回合开始前），与玩家选什么无关；它读的是**上回合 tick 之后**的两支计数器 | `data/battle_ai_scripts.s:3242-3247`；`src/battle_ai_script_commands.c:1713-1736`；`src/battle_controller_opponent.c:1355-1363`（`AI_CHOICE_FLEE` → `B_ACTION_RUN`）| 改前只在 SAFARI BALL 破壳后掷一次，掷石/喂食回合**完全不掷** → §2.1 修 | **偏差** |
| S6 | 逃跑率表：`rate = rock ? min(factor*2, 20) : (bait ? max(factor/4, 1) : factor)`，再 `* 5` 成百分比；`(u8)(Random()%100) < rate` | `src/battle_ai_script_commands.c:1717-1732` | 改前 `(pct/4).max(5)` 用的是**先乘后除**（pct 已是 factor*5）——factor≥5 起偏大；rock 支 `min(pct*2,100)` 与 `min(factor*2,20)*5` 同值 | **偏差**（除数在前）→ §2.1 |
| S7 | 回合顺序：SAFARI 分支下 `gActionsByTurnOrder` 就是**按 battler 序**（玩家 0 先、野怪 1 后），不做速度排序 | `src/battle_main.c:3534-3546` `SetActionsAndBattlersTurnOrder` | 端口的 "投掷 → 野怪行动" 与之一致 → §2.1 按此实现（`safari_mon_action` 排在投掷之后）| 一致（新实现按此对齐）|
| S8 | 球破壳 + 最后一颗：`jumpifbyte CMP_NOT_EQUAL, gNumSafariBalls, 0, BattleScript_CatchFailEnd` → 0 颗时印 `STRINGID_OUTOFSAFARIBALLS`（"ANNOUNCER: You're out of SAFARI BALLS! Game over!"）并置 `B_OUTCOME_NO_SAFARI_BALLS` | `data/battle_scripts_2.s:104-113`；文案 `src/battle_message.c:379`、`include/constants/battle_string_id.h:291` | 改前只印 "Out of SAFARI_BALLs!" 然后当普通逃跑收场（visit 仍开着、0 球）→ §2.2 修 | **偏差** |
| S9 | SAFARI BALL 的捕获：`catchRate = safariCatchFactor * 1275 / 100`（**取代**种族 catchRate），`ballMultiplier = sBallCatchBonuses[SAFARI_BALL] = 15`，之后走通用 `odds` / 摇晃循环 | `src/battle_script_commands.c:9493-9497`、`:808-814`、`:9549-9604` | `battle.rs:17198-17199`（`SAFARI_BALL` 走 `start_ball_anim(..., safari=true)`）与 `:17221`（`factor*1275/100`，乘子 15）| 一致 |
| S10 | SAFARI BALL 也要掷球动画：`BattleScript_ThrowSafariBall: printstring PLAYERUSEDITEM; updatestatusicon; handleballthrow` —— `handleballthrow` 里就是同一段 `BtlController_EmitBallThrowAnim` | `data/battle_scripts_2.s:68-70`、`src/battle_script_commands.c:9477-9604` | 改前 SAFARI BALL 没有球动画（直接出结果）→ §2.3 修（走 `start_ball_anim`，球种 `BallKind::Safari` 本来就在）| **偏差** |
| S11 | 捕获脚本尾巴：`BattleScript_SuccessBallThrow` 的 `jumpifhalfword …, SAFARI_BALL, BattleScript_SafariNoIncGameStat` 只**跳过 `incrementgamestat GAME_STAT_POKEMON_CAPTURES`**，后面的 dex 行 / `displaydexinfo` / 昵称询问 / `givecaughtmon` 全部照跑（标签就在 `incrementgamestat` 之后，线性下落） | `data/battle_scripts_2.s:72-95` | 改前端口注释自认"SAFARI 跳过昵称询问"，且实走路径只印一句 "Gotcha!" → §2.3 修 | **偏差** |
| S12 | 掷石/喂食文案：`STRINGID_THREWROCK` = "{PLAYER} threw a ROCK at the {MON}!"、`STRINGID_THREWBAIT` = "{PLAYER} threw some BAIT at the {MON}!"；野怪反应 = "{MON} is watching carefully!" / "is angry!" / "is eating!"；逃跑 = `Wild {MON} fled!` | `src/battle_message.c:374-378`、`:323`、`:1188-1193` | 改前是自造句（"You threw a ROCK!" / "The target got angered!" / "The wild POKéMON fled!"）→ §2.4 修（改为 ROM 原句）| **偏差**（文案）|
| S13 | SAFARI_BALL 之外的球在 Safari 战里不可达（菜单只有 BALL/BAIT/ROCK/RUN），逃跑走 `HandleAction_SafariZoneRun`（`gBattleOutcome = B_OUTCOME_RAN`，SE_FLEE）| `src/battle_main.c:4414-4428`；`battle_controller_safari.c:168-182` | `battle.rs:5297-5345`（菜单 4 格）与 `:5343-5349`（RUN → `plan_run`）| 一致 |
| S14 | BGM：Safari 战用 `MUS_VS_WILD`（`DoSafariBattle` 的 `CreateBattleStartTask(GetWildBattleTransition(), **0**)` —— 传 0 即不播开战号） | `src/battle_setup.c:266-276` | 端口走通用野生路径（`start_wild_battle` → `MUS_VS_WILD`）| 一致（开场号这一支是否差异未逐帧查，见 §5）|

### 1.2 入场与步数

| # | 项 | 原作 | 端口 | 结论 |
|---|---|---|---|---|
| T1 | `EnterSafariMode`：`SetSafariZoneFlag` + `gNumSafariBalls = 30` + `gSafariZoneStepCounter = 600`；进门前脚本 `checkmoney 500` / `removemoney 500` | `src/safari_zone.c:27-32`；`data/maps/FuchsiaCity_SafariZone_Entrance/scripts.inc:82-134` | `game.rs:15882-15896`（`try_enter_safari`：¥500 + 30 球 + 600 步）；内容回归 `safari` 用例钉住 | 一致 |
| T2 | `ExitSafariMode`：清旗标 + `gNumSafariBalls = 0` + 步数 0 | `src/safari_zone.c:34-39` | `game.rs:15905-15911`（`exit_safari`：清袋里的 SAFARI_BALL、`safari_active=false`、步数 0）| 一致 |
| T3 | 扣步时机：`TryStartStepCountScript`（`src/field_control_avatar.c:649-679`）里 vs-seeker → **毒步** → 蛋 → `SafariZoneTakeStep`，所以"这一步被毒脚本拿走时不计 Safari 步"；只在地面走路时扣，战斗/菜单不扣 | `src/field_control_avatar.c:655-679`、`src/safari_zone.c:42-53` | `game.rs:31929-31938`（`!poison_fainted && safari_active && steps > 0` → `-= 1`）；`safari_step_counter_skips_the_field_poison_step` 钉住 | 一致 |
| T4 | 步数耗尽那一场戏：`SafariZoneTakeStep` 置 `SafariZone_EventScript_TimesUp`（PA 钟声 + 台词）→ `Exit`（`setvar …, 1` + `ExitSafariMode` + warp 入口屋 4,1）→ 房子 OnFrame row 1/3 送客 | `src/safari_zone.c:42-53`、`data/scripts/safari_zone.inc:7-12, 24-29`、`…Entrance/scripts.inc:6-38` | `game.rs:31929-31938` + 内容回归 `safari` 用例 + `safari_times_up_walks_the_visitor_out_through_the_scene` | 一致（**未重做**）|
| T5 | 球数用尽（战斗内）：`CB2_EndSafariBattle` 的 `gNumSafariBalls == 0 && B_OUTCOME_NO_SAFARI_BALLS` → `RunScriptImmediately(SafariZone_EventScript_OutOfBallsMidBattle)` + `WarpIntoMap` + `FieldCB_SafariZoneRanOutOfBalls`（`Task_SafariZoneRanOutOfBalls`）| `src/safari_zone.c:60-77`、`src/field_fadetransition.c:504-520`、`data/scripts/safari_zone.inc:1-5` | 改前完全没接 → §2.2 修 | **偏差** |
| T6 | 用最后一颗球**抓住**：`CB2_EndSafariBattle` 的 `B_OUTCOME_CAUGHT` 支 → `SafariZone_EventScript_OutOfBalls`（PA 钟声 + "You are out of SAFARI BALLS!"）→ `Exit`（var 1）| `src/safari_zone.c:73-77`、`data/scripts/safari_zone.inc:31-36` | 同上 → §2.2 修（PA 句走端口的 notice 横幅，理由见 §5）| **偏差** |
| T7 | 提前退场（走回入口屋）：OnFrame var 2 → `ExitEarly` 先问 YES/NO，NO 送回 CENTER，YES 收球 + `ExitSafariMode` | `…Entrance/scripts.inc:40-61` | 内容回归 `safari` 用例两个方向都钉住 | 一致（**未重做**）|
| T8 | 进出的状态清理：`FLAG_SYS_SAFARI_MODE`、`gNumSafariBalls`、`gSafariZoneStepCounter` 三件套；球是"入场给、退场收"（不是真道具）| `src/safari_zone.c:17-39` | 端口把 30 球放进袋里（M363 的口径），`exit_safari` 整袋收走；`FLAG_SYS_SAFARI_MODE` 由 `safari_active` 代替 | 一致（结构不同、语义等价；已在 m1054/m1078 两轮复核）|

### 1.3 遇敌表（四区 + 东北小岛）

四张 FR 表逐项与端口 `assets/encounters.json` 对拍（陆 12 槽 / 水 5 槽 / 钓 10 槽，
species + min/max 等级 + `encounter_rate` 全字段），脚本一次跑完：

| 区 | 陆 | 水 | 钓 | 结论 |
|---|---|---|---|---|
| `MAP_SAFARI_ZONE_CENTER` ↔ `SafariZone_Center` | rate 21、12 槽全同（RHYHORN 25 / NIDORAN_M 22 / EXEGGCUTE 24-25 / VENONAT 22×3 / NIDORINO 31 / NIDORINA 31 / PARASECT 30 / SCYTHER 23 / CHANSEY 23）| rate 2、PSYDUCK 20-40 五档 | rate 20、MAGIKARP/GOLDEEN/POLIWAG/SEAKING/DRATINI/DRAGONAIR/PSYDUCK | 一致 |
| `MAP_SAFARI_ZONE_EAST` ↔ `SafariZone_East` | rate 21、12 槽全同 | rate 2、5 槽 | rate 20、10 槽 | 一致 |
| `MAP_SAFARI_ZONE_NORTH` ↔ `SafariZone_North` | rate 21、12 槽全同 | rate 2、5 槽 | rate 20、10 槽 | 一致 |
| `MAP_SAFARI_ZONE_WEST` ↔ `SafariZone_West` | rate 21、12 槽全同 | rate 2、5 槽 | rate 20、10 槽 | 一致 |

* **东北小岛**：原作 `wild_encounters.json` 里 Safari 只有这四张表（无第五张），小岛在
  `MAP_SAFARI_ZONE_NORTH` 这张图内，共用 NORTH 那 12/5/10 槽 —— 端口同样只有四张表，
  等级区间一致 ⇒ **一致**。
* 抽样机制（哪一步进哪张表、`encounter_rate` 怎么判、水/钓怎么选）走的是通用引擎路径，
  在 m356+ 的野外里程碑里已逐条对齐过，本片**没有**重走，只对了数据（见 §5）。

### 1.4 CatchRate 在 Safari 下的抽样口径（只审计，记表）

| 项 | 原作位置/次数 | 端口（本片复核） |
|---|---|---|
| Safari 球的 `catchRate` | `safariCatchFactor * 1275 / 100`（`src/battle_script_commands.c:9497`），只换**率**，后面通用 | `battle.rs:17221`，同式；`try_capture`（`firered-data/src/items.rs:418`）里 `odds` 的乘除顺序与摇晃循环同原作 |
| 摇晃骰 | `odds = Sqrt(Sqrt(16711680/odds)); odds = 1048560/odds; for (shakes = 0; shakes < 3 && Random() < odds; shakes++);` —— **懒抽**：保住就继续抽，第一颗碎就停，最多 3 抽 | `try_capture` 收到的 `rands: [u32; 3]` 在**调用点**一次性抽满 3 个（`battle.rs:16741`、`:17219`），碎壳时比原作多抽 1–2 个 ⇒ **次数偏差**（位置对：都在投掷判定那一拍）。**本片只记录、不改**：它会平移整条 RNG 流（所有球、所有腿），收益只是"骰子计数一致"，见 §5 |
| 逃跑骰 | `if_random_safari_flee` 每回合 1 次，位置在**玩家行动之前**（选行动时）| §2.1 后一致（`safari_flee_roll` 在菜单确认处先抽，再执行本回合行动）|
| 掷石/喂食计数器骰 | `Random()%5+2`，位置在本回合行动执行时 | 一致（`self.rng.next(5)+2`）|
| 其余（孵化/遇敌/伤害）| — | 本片未动，相位不变 |

---

## 2. 修法与依据（4 条，+4 支单测）

### 2.1 野怪每回合自己行动一次：先行掷逃跑，投掷后再"看着/生气/吃"（单打）

* **原作**：
  * 选行动阶段跑 AI 脚本 `AI_Safari`（`data/battle_ai_scripts.s:3242-3247`）——
    `if_random_safari_flee` / `watch`；`Cmd_if_random_safari_flee`
    （`src/battle_ai_script_commands.c:1713-1736`）按 `safariRockThrowCounter` /
    `safariBaitThrowCounter` 选表（rock ×2 封顶 20、bait ÷4 下限 1、否则原值），
    再 `* 5` 成百分比，`(u8)(Random()%100) < rate` 就逃。**这一步与玩家选什么无关**，
    读的是上回合 tick 后的计数器。
  * 逃跑实现：`AI_CHOICE_FLEE` → `B_ACTION_RUN`（`battle_controller_opponent.c:1355-1363`）
    → `HandleAction_Run`（`src/battle_main.c:4310-4332`）置
    `B_OUTCOME_MON_FLED`，文案 `sText_WildPkmnFled`（`src/battle_message.c:323`）。
  * 没逃就 `HandleAction_WatchesCarefully`（`src/battle_main.c:4334-4366`）：递减当前
    计数器（rock 归零 ⇒ `catchFactor` 回 base）并挑 `gSafariReactionStringIds`
    （`src/battle_message.c:1188-1193`）那句。
  * 回合顺序：`SetActionsAndBattlersTurnOrder` 的 SAFARI 分支不排序
    （`src/battle_main.c:3534-3546`）⇒ 玩家先、野怪后。
* **端口（改前）**：`safari_watch_tick` 只在掷石/喂食那一下被调；逃跑只在 SAFARI BALL
  碎壳后掷一次；bait 支 `(pct/4).max(5)` 先乘后除。
* **端口（改后）**：`battle.rs:5297-5345`（菜单确认处先 `safari_flee_roll()` 再执行本回合
  行动）+ `battle.rs:17239-17296`（`safari_flee_pct_now` / `safari_flee_roll` /
  `safari_mon_action` / `safari_watch_tick`）：三支行动都走
  「投掷行 → 野怪行动（逃 → `Wild X fled!` + End(Ran)；不逃 → tick + 反应行）」。
* **单测**：`the_safari_flee_table_is_the_ais_own`（表：MAGIKARP factor 2 → 10/20/5；
  CHANSEY factor 9 → 45/90/**10**，负例就是旧口径的 11；factor 15 时 rock 支封顶 100）、
  `the_wild_mon_watches_or_flees_after_the_ball`（rock 2→1 "is angry!" 且 catchFactor
  保持、rock 1→0 "watching carefully!" 且回 base、bait 2→1 "is eating!"、flee 支不改
  计数器且 `End(Ran)`）、`safari_rock_and_bait_menu`（游戏级：投掷行 → 反应行 → 菜单回来，
  计数器 1..5）。

### 2.2 用尽 SAFARI BALL 的收场（单+场）

* **原作**：球破壳时 `gNumSafariBalls == 0` → `data/battle_scripts_2.s:104-113` 印
  `STRINGID_OUTOFSAFARIBALLS` + `B_OUTCOME_NO_SAFARI_BALLS`；战后
  `CB2_EndSafariBattle`（`src/safari_zone.c:60-77`）走 `SafariZone_EventScript_
  OutOfBallsMidBattle`（`data/scripts/safari_zone.inc:1-5`：var 3 + `ExitSafariMode` +
  `setwarp 入口屋 4,1`）→ 房子 OnFrame row 3（`…Entrance/scripts.inc:15-28`，送客 + var 0）。
  **抓住**最后一颗时走 `B_OUTCOME_CAUGHT` 支（`src/safari_zone.c:73-77`）→
  `SafariZone_EventScript_OutOfBalls`（`data/scripts/safari_zone.inc:31-36`，PA 句）→
  `Exit`（var 1 → row 1）。
* **端口（改前）**：`throw_safari_ball` 只在袋里没球时印一句 "Out of SAFARI_BALLs!" 然后
  `End(Ran)`；visit 仍开着、0 球留在区里，房间的 var 3 / row 1 那两场戏永不播。
* **端口（改后）**：
  * 战斗侧 `battle.rs:17170-17190`：破壳且袋里 0 球 → ANNOUNCER 行 +
    `safari_no_balls = true` + `End(Ran)`（野怪行动与本回合逃跑掷都不再发生，同原作脚本
    顺序）；抓住的尾巴按 S11 修好后由 `caught_in_safari` 之外的常规路径收场。
  * 场地侧 `game.rs:78006`（战后钩子）+ `game.rs:15927-15957`
    （`safari_out_of_balls_scene`）：`safari_no_balls` → `battle_outcome=8` +
    `VAR_RESULT=8` + var 3 + `exit_safari()` + `enter_map(入口屋, 4, 1)`；抓住最后一颗 →
    var 1 + PA 句 + 同一 warp。
* **单测**：`the_last_ball_that_breaks_ends_the_visit`（战斗侧：ANNOUNCER 行、旗标、
  计数器不动、`End(Ran)`；负例：袋里还有一颗时走的是看着那条路）、
  `safari_out_of_balls_ends_the_visit`（游戏级：打完那场后被丢进入口屋 (4,1)、
  `safari_active=false`、步数 0、球 0、var 3 → 房子 row 3 的戏跑完把 var 清 0；
  第二部分是抓住最后一颗的 PA 句 + var 1 → row 1）。

### 2.3 SAFARI BALL 也掷球动画，且捕获尾巴与普通球同一条（单打）

* **原作**：`BattleScript_ThrowSafariBall`（`data/battle_scripts_2.s:68-70`）与普通球
  共用 `handleballthrow` 的 `BtlController_EmitBallThrowAnim`；捕获后
  `BattleScript_SafariNoIncGameStat`（`:74-76`）只跳过捕获计数那一条，昵称询问 /
  dex 行 / `displaydexinfo` / `givecaughtmon` 全跑。
* **端口（改前）**：SAFARI BALL 直接出结果、没有球动画；实走的 `throw_safari_ball`
  只印一句 "Gotcha!…"，`finish_ball_throw` 里那条 `if !pending.safari { NicknameAsk }`
  是**读错了脚本**（注释自认"SAFARI 跳过询问"）。
* **端口（改后）**：`battle.rs:17208-17237`（`throw_safari_ball` → `start_ball_anim(…,
  safari=true, fled)`，球种 `BallKind::Safari`）× `battle.rs:17124-17196`
  （`finish_ball_throw` 的 safari 支：破壳 → 出球行/ANNOUNCER/野怪行动；抓住 →
  与普通球同一段尾巴，昵称询问不再跳过）。投掷行改用 `ItemDb::display_name`
  （ROM 的 `CopyItemName`，"POKé BALL" 而不是常量拼写）。
* **单测**：`the_last_ball_that_breaks_ends_the_visit` 与
  `the_wild_mon_watches_or_flees_after_the_ball` 都走 `finish_ball_throw` 这条新路；
  既有 `safari_battle_throw_ball`（游戏级：消耗球、战斗收场）照旧。

### 2.4 Safari 战斗文案改回 ROM 原句（单打）

* **原作**：`src/battle_message.c:374-378`（threw a ROCK / threw some BAIT）、
  `:1188-1193`（watching carefully / angry / eating）、`:323`（`Wild {mon} fled!`）、
  `:379`（ANNOUNCER 那句）。
* **端口**：`battle.rs:5303-5345`（投掷行）、`:17276-17295`（反应行）、`:17264-17275`
  （逃跑行）、`:17175-17182`（ANNOUNCER 行）。
* 说明：m1075 §1.2 I19 的口径是"台词不入"，但本片作业单把 Safari 的**文案与其前后顺序**
  明确列进审计面，且这几句正是"机制在说话"（喂食/掷石的效果靠它表达），所以改了句子；
  其余 Safari 文案（`gText_SafariZoneMenu` 四格标签等）未动。

---

## 3. 单测账

| 门 | M1077 基线 | 本片 | 增量 |
|---|---|---|---|
| `cargo test -p firered-app --lib` | **1638** / 0 failed / 11 ignored | **1642** / 0 failed / 11 ignored | **+4**：`the_safari_flee_table_is_the_ais_own`、`the_wild_mon_watches_or_flees_after_the_ball`、`the_last_ball_that_breaks_ends_the_visit`（battle.rs）+ `safari_out_of_balls_ends_the_visit`（game.rs）；0 删 |
| `cargo test -p firered-data --lib` | **326** / 0 failed | **326** / 0 failed | 0（捕获公式 `try_capture` 未动）|

改写的旧测：`safari_rock_and_bait_menu`（game.rs）——原来的口径是"投掷那一下就把计数器
tick 掉、菜单立刻回来"，现在投掷与野怪反应是**两个消息盒**（原作就是两个
`printstring`），所以测试改为：先把逃跑因子钉成 0（新加的
`debug_set_safari_escape_factor`），投掷行 → 反应行（`is angry!`）→ 菜单回来，再验
bait 那一支。**断言一条没放宽**（计数器区间、catchFactor 的 ×2/÷2 数值都保留，
另**新增**了反应行的断言）。

新加的测试钩子（都 `#[cfg(test)]`）：`debug_set_safari_escape_factor`、
`debug_set_safari_counters`、`debug_safari_flee_pct_now`、`debug_script_len`。

> 收尾两笔只落在 `#[cfg(test)]` 里（删掉一个没派上用场的 `debug_script_pos`、给
> `the_wild_mon_watches_or_flees_after_the_ball` 补一条 `debug_script_len == 2` 的断言），
> 这两笔在门控跑完之后做，release 二进制不含 `cfg(test)` 代码，所以 §4 的内容/oracle/
> 并行/电池四条跑的就是最终行为；app/data 单测在收尾之后又**整跑了一遍**
> （仍是 **1642 / 0 / 11** 与 **326 / 0**，数字一致）。

---

## 4. 门控（全实测；报告 `/tmp/m1078/gates/` 与 `/tmp/m1078/battery/`）

（本节数字由链条与电池实测填：见下方"实测"。）

| 门 | 期望 | 实测 |
|---|---|---|
| app/data 单测 | ≥1638 / ≥326 | **1642 passed / 0 failed / 11 ignored**（56.4 s）、**data 326 / 0**（2.2 s）；见 §3 |
| 内容回归 | 41/41（未加 Safari 用例） | **41/41 pass**、exit 0（**81.5 s**）；`/tmp/m1078/battery/content/report.json` |
| oracle | 79 场景严格（唯一非零只许 `battle_transition_trainer` 2 px 老账） | **79/79 pass**、`strict_ok: true`、`calibration_ok: true`、`needs_review: []`（**879.0 s**）；79 张里**只有** `battle_transition_trainer` 非零 = **2 px**（worst_frame 73、bbox [129,100,207,148]，与 M1069–M1077 同一笔老账）；其余 78 张 0 px |
| 单腿 | `--from m29_game_clear --until m30_sevii_first_trip` PASS | **PASS**：`reached ["m30"]`、**9.4 s**、2 战、0 白屏、money 38190（`/tmp/m1078/gates/leg`）|
| 并行门 | 35 段 / 30 里程碑 | **PASS 35/35 段 = 30/30 里程碑**：端到端 **1035.0 s**（35 段累计 7975.4 s）、最慢段 **762.9 s**（`seg28_m27e_seeker8`）、**846 战 / 23 白屏**、`failed: []`、`orphans_killed: []` |
| 电池 | 22 阶段全 PASS | 见 §4.1 |

**跑法与串行性**：release 二进制在代码改完后一次建成（链内 0.1 s，此前已建），随后一条
nohup 链 `/tmp/m1078/gates/run_chain.sh`（PID **36769**，日志
`/tmp/m1078/gates/chain.log`）**串行**跑：build → 单腿（**9.4 s**）→ 电池
（`--out /tmp/m1078/battery`，22 阶段，02:01:18 → **02:43:59 CHAIN DONE**，全 exit 0）。
全程没有两道重活并发。（链前有一次作废启动：第一次漏了 `--checkpoints`，驱动报
"--from needs --checkpoints DIR" 后原地退出，没有读到任何档，重跑的是同一棵树。）

### 4.1 电池

`bash scripts/battery.sh --out /tmp/m1078/battery`（nohup，PID **36769**，日志
`/tmp/m1078/gates/chain.log` 与 `/tmp/m1078/battery/*.log`）：**22 阶段全 PASS、
总时长 42 分 41 秒、exit 0**（`FAIL` 一次都没有）。

| 阶段 | 结果 | 耗时 |
|---|---|---|
| app_tests | PASS | 57 s（**1642 passed / 0 failed / 11 ignored**）|
| data_tests | PASS | 2 s（**326 passed**）|
| web_check | PASS | 3 s |
| content | PASS | 82 s（**41/41**）|
| oracle | PASS | 879 s（79 场景严格）|
| playthrough | PASS | 1035 s（**35 段 / 30/30 里程碑、846 战 / 23 白屏、最慢段 762.9 s**）|
| boot / title / menu | PASS | 24 / 70 / 45 s |
| field_move / level_up / dex / evolution | PASS | 290 / 12 / 13 / 23 s |
| coverage / coverage_calibrate / story_text | PASS | 1 / 8 / 1 s |
| pokemon_data / trainers_data / field_moves_table | PASS | 0 / 0 / 0 s |
| move_anim / bgm_audit | PASS | 16 / 0 s |
| blocking | REPORT | 0 s |

战数/白屏与 M1075/M1076/M1077 逐项相同（846 / 23），说明本片动到的骰子面（Safari 战
内部的每回合逃跑掷）没有落在这趟分段跑的步伐上。

---

## 5. 遗留（未查 / 未修，如实列）

1. **摇晃骰的抽取次数**（§1.4）：原作懒抽（碎壳即停，1–3 抽），端口在调用点一次抽满 3
   个。位置（投掷那一拍）与顺序都对，只是"多用 1–2 个骰子"——修它会平移整条 RNG 流
   （所有球、所有腿、所有 oracle 之外的分段跑），收益只有"计数一致"，本片按作业单
   "动 RNG 要极小心"的口径**只记录不改**。
2. **PA 句的呈现**：用最后一颗球抓住时，原作在**区里**弹 PA 的文本框再 warp；端口把它
   放在 notice 横幅（那条 label `SafariZone_EventScript_OutOfBalls` 不在端口的编译脚本
   表里，进 `objects.json` 要跑生成器重写整份资产）。战斗内那条 ANNOUNCER 行是真文本框。
3. **`gNumSafariBalls` 与袋里 30 颗球**：端口用袋表示（M363 的口径），所以"球数"可被
   别的东西影响（本片的世界里 Safari 区内没有别的球消耗途径）。原作是独立计数器。
4. **开场号**：`DoSafariBattle` 传 `CreateBattleStartTask(..., 0)`（不播开战号），端口走
   通用野生路径；本片没逐帧对这条声音，记线索。
5. **遇敌抽样机制**：本片只对了四张表的数据（§1.3），"哪一步进哪张表 / rate 怎么判 /
   水面与钓竿怎么选"沿用 m356+ 的既有对齐，没有重走。
6. **Safari 战里的道具/BAG**：原作 Safari 菜单没有 BAG，端口同样没有；但端口的
   `Battle::use_item`（BAG 页）在 Safari 战里仍可达（如果从别的路径打开），本片没查。
7. **`GetSafariZoneFlag` / `FLAG_SYS_SAFARI_MODE`**：端口用 `safari_active` 代替真旗标，
   存档里 `safari_active`/`safari_steps` 两字段（`save.rs`）落盘；写回时是否清了真旗标
   未查（端口从来没有这个旗标）。
8. 双打引擎（`double_battle.rs`）与本片无关：SAFARI 是 `BATTLE_TYPE_SAFARI` 的单打
   类型，端口也只有单打路径。

---

## 6. 改动文件

| 文件 | 改了什么 |
|---|---|
| `crates/firered-app/src/battle.rs` | Safari 回合机制（每回合野怪的掷/看）、flee 表、SAFARI BALL 的球动画与捕获尾巴、出球收场、文案；4 个 `#[cfg(test)]` 钩子与 3 支新单测 |
| `crates/firered-app/src/game.rs` | 战后的 `safari_out_of_balls_scene` 钩子与三场戏的接线；1 支新单测；`safari_rock_and_bait_menu` 按新口径改写 |
| `docs/regression-m1078/notes.md` | 本片笔记（新增） |
| `docs/PROGRESS.md` | 当前状态块换成 M1078（M1077 降为"上一轮"） |
| `docs/TEST_REGRESSION.md` | `app_tests`/`content`/`playthrough` 三行与"M1078 的门控数字"段 |

没有提交、没有推送；`.kimi-code/*`、`save.json`、`codex-*` 一律未动。
