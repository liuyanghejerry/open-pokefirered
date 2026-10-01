# M1053 —— m23 跑绿：狩猎地带原路出园 + 紫堇道馆的隐形墙迷宫 + KOGA（粉红徽章）

日期：2026-10-01。仓库 HEAD `d2a8cece`（M1052 之后）。规格：M1051 的调查
（隐形墙机制、端口现状、m23 路线草图与 KOGA 队伍/奖励）；作业单：M1053 —— 把连续游玩从
m22 推到 m23。

**状态：绿（23/23）** —— 机制与路线见 §1，改动见 §2，实机数字见 §3，抓档对拍见 §4，
门控见 §5，端口缺口与遗留见 §6。

## 1. 机制与路线

### 1.1 隐形墙 = 碰撞位（没有"显形"这回事，驱动无需特殊处理）

紫堇道馆的"隐形墙"是一批**外观与地板几乎相同、但 `map.bin` 里 collision 位 = 1 的
metatile**：secondary tileset 的 **642**（secondary index 2，`NUM_METATILES_IN_PRIMARY`
= 640），属性 `0x00000000`（behavior `MB_NORMAL`、layer type 0），房间 15×23 的 `map.bin`
里共 **50 格 `0x0682`**。它与地板 641 的差别只有 8 个像素（同色板 12 的 8→9 号色）。

原作侧**不存在**"撞上去显形/换 metatile/靠近才画"的机制：`data/tilesets/secondary/fuchsia_gym/`
没有 `anim/`、`gTileset_FuchsiaGym.callback = NULL`、`FuchsiaCity_Gym/map.json` 的
`coord_events` 是空的、`scripts.inc` 里只有 KOGA / TM06 / 六名馆员 / 雕像 / GymGuy，
全仓库的 `MapGridSetMetatileIdAt` 调用点与道馆无关；玩家撞上去发生的唯一事情是通用的
`PlayerNotOnBikeCollide`（转身 + 碰撞音）。

端口的 `assets/maps/FuchsiaCity_Gym/map.bin` 与 `attributes_secondary.bin` 与原作
**逐字节相同**，`Collide::is_blocked` 读的也是 bit10-11 ⇒ **按碰撞走即可**。本片因此
**没有为隐形墙写任何代码**：maze 只是一次普通的 `walk(g, 7, 14, avoid=False)`
（`fuchsia_gym_maze`），BFS 走 53 步；馆员视线把每个"绕开"的方案都封死（KIRK 在 (11,11)
朝右看住 x=13 那条唯一的北向走廊），所以 `walk` 的避让一趟必然失败、直接穿过去开打 ——
迷宫**至少一战**是构造出来的，不是巧合。

### 1.2 出园这一腿

- 神秘小屋 (4,8) 的门 → WEST (12,7)/(12,8) → 走到 (31,6) 按上 → NORTH（落 11,34）→
  走到 (47,32) 按右 → EAST（落 8,10）→ 走到 (9,27) 按左 → CENTER（落 43,16）→
  走到 (26,29) 按下 → 入口屋 (4,1) → 走到 (4,6) 按下 → FuchsiaCity (24,5)。
- 四个口就是 m22 进园时走的四个（逆向），**全区 `elev_aware=True`**：WEST 区的两半只在
  高差悬崖上相接（M1050 的账），不读高差层规划器会规划穿崖线。
- 出园那一步（CENTER (26,30) 的出口垫 → 入口屋）就是端口跑 `exit_safari` 的 warp：
  实测进门前 `safari [1, 4]`、出门后 `[0, 0]`，票在该 warp 上结清。
- 步数预算：m22 交班时 **306 步**，这一趟走到出口垫前剩 **4 步**（`playthrough` 的 leg3
  协议：`SafariZone_Center (26,29)` 处 `safari [1,4]`）。**本片没有把步数走光**。

### 1.3 道馆与 KOGA

- 门 (9,32) 唯一接近格 (9,33)（面北）；落地 (7,21) 是出口垫行，先 `step_off_warp`。
- 迷宫 53 步（含绕开六名馆员站位；纯碰撞最短路 51 步会穿过 KAYDEN 的 (12,16)）：
  `UUUURRRRRRUUUUUUUUUUUULUUULLDDDDDLDDDLLLLLLLDDRRDDRRR`，终点 (7,14)；KOGA 在 (7,13)，
  面北按 A。
- KOGA 队伍（`assets/trainers.json` 的 `KOGA`，与原作 `trainer_parties.h` 一致）：
  Koffing 37 / Muk 39 / Koffing 37 / Weezing 43，自带 2 HYPER POTION + FULL HEAL。
  这一仗是**骰子关**：两次单腿都在 8/151 HP 收尾，抓档那趟 attempt 1 直接白屏
  （§3.2），靠腿自己的重试梯级（4 次）过。
- 战后 `FLAG_DEFEATED_KOGA`、`FLAG_BADGE05_GET`（Soul Badge，编号第 5、袋里第 6 枚：
  m21 已拿 BADGE06）、`FLAG_GOT_TM06_FROM_KOGA` + `TM06×1`；
  `FLAG_HIDE_FAME_CHECKER_KOGA_JOURNAL` 被胜利脚本清掉（`fame_KOGA_1` 进档）。
- **`trainers` 计数会一次 +5**：`FuchsiaCity_Gym_EventScript_DefeatedKoga` 的
  `set_gym_trainers 5`（`data/scripts/set_gym_trainers.inc`）把馆主剩下的五名跟班一起标成
  "打过"（端口 `settrainerflag`）。实测 112 →（迷宫两战）114 →（KOGA + 5）119，不是账错。

## 2. 改动

| # | 文件:位置 | 改动 | 理由 |
|---|---|---|---|
| 1 | `scripts/playthrough_frlg.py`（`MILESTONES`） | 加 `m23_soul_badge` | 本片的目标 |
| 2 | 同上（`SUB_BOUNDARIES`） | 加 `m23a_out` / `m23b_kit` / `m23c_maze` | 长腿的三处切点（抓档 + 并行） |
| 3 | 同上（m23 段，`:8880-9310`） | 新腿：`safari_leave` / `safari_house_out` / `fuchsia_center` / `fuchsia_mart` / `fuchsia_gym_enter` / `fuchsia_gym_maze` / `koga_battle` / `m23_soul_badge` | 出园 → 城内补给 → 迷宫 → KOGA |
| 4 | 同上（`MILESTONE_FNS`、模块 docstring） | 注册 m23 | 表是单一真源 |
| 5 | `crates/firered-app/src/game.rs`（tests 模块，`fuchsia_city_koga` 之后） | 新单测 `fuchsia_city_gym_maze_is_collision_only` | 把"隐形墙只是碰撞"钉在引擎侧：53 步真输入走迷宫 → (7,14) → KOGA 战；另钉 (10,10) 的 `is_blocked`/`behavior_at()==0`/`mt==642` 与"顶上去不动" |
| 6 | `scripts/playthrough-plan.json` | 加一行 `{"from": "m22_surf_hm", "until": "m23_soul_badge"}`（12 → 13 段） | 新段自成一刀（估算 40 s） |
| 7 | `scripts/playthrough-checkpoints/` | 重抓（51 档 = 23 里程碑 + 28 子边界） | 本片动了 `game.rs`（tests-only）⇒ 二进制重编、HEAD 变了，且新腿要新档；重抓后与旧 47 档逐字段对拍（§4）证明状态**一个字段都没漂** |
| 8 | `docs/TEST_REGRESSION.md` / `docs/PROGRESS.md` | 里程碑表、口径数字、§3 的实测段 | 文档跟上表 |

**没有改动的**：m22 及以前的任何腿码、`crates/` 的非测试代码（本片唯一的引擎侧文件
改动是 `game.rs` 的 tests-only 新增）。

### 2.1 `safari_house_out`：入口屋那个端口缺口的驱动侧绕法

端口出园只做记账（`exit_safari`：`safari_active=false`、`safari_steps=0`），落点仍是地图
数据给的入口屋 (4,1)。而入口屋唯一那条过道必须穿过计数器行 (3..5,3)——那一行的 coord
事件 `…_EventScript_EntryTriggerMid` 在没人买票时**永远武装**，端口在踩上去时弹
"Welcome to the SAFARI ZONE!… Would you like to play?"。

原作的走法不弹这个框：出园是 `SafariZone_EventScript_Exit`
（`setwarp MAP_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE, 4, 1` + `ExitSafariMode`，
`data/scripts/safari_zone.inc:8-29`）配入口屋自己的 OnFrame 戏
（`FuchsiaCity_SafariZone_Entrance_OnFrame` 的 `ExitWarpIn` / `ExitEarly` / `ExitWalkIn`，
`data/maps/FuchsiaCity_SafariZone_Entrance/scripts.inc:6-46`）：玩家被脚本**走**到 (4,3)、
`ExitSafariMode`、var 归 0，那个框在脚本持有场地时不会开。

端口还没有这段戏，所以驱动自己回答：`safari_house_out` 从 (4,1) 走到 (4,2)，
按一次"下"踩上那行，把 `dchoice` 的光标移到第 2 行（**NO**，原作自己的
"Okay. Please come again!"，把人顶回 (4,4)），再走 (4,6)、(4,7) 出屋。**断言"钱包没再动"**
（`require(st["money"] == purse)`）——这道门是这笔绕法的正确性检查：如果哪天有人把 A 喂给
那个框，第二次 ¥500 立刻让腿红。

## 3. 实机数字

### 3.1 单腿（`--from m22_surf_hm --until m23_soul_badge`，两趟）

| 趟 | 结果 | 墙钟 | 战斗 | 白屏 | 收尾 |
|---|---|---|---|---|---|
| leg4 | PASS | 30.5 s | 11 | 0 | `FuchsiaCity_Gym (7,14)`、money 10816、`CHARIZARD 53` 8/151、`TM06×1` |
| leg5 | PASS | 31.3 s | 11 | 0 | 同上（两趟同相：从同一档起跑、同一串输入） |

### 3.2 线性抓档（权威门，`--checkpoints scripts/playthrough-checkpoints`）

- **23/23 里程碑、537 战 / 22 白屏、2148.4 s（35 分 48 秒）**、51 档、manifest `status: pass`。
- m23 这一段自己耗时 **40.1 s**（2108.3 → 2148.4）：`m23a_out` 8.4 s → `m23b_kit` 5.6 s → `m23c_maze` 11.0 s →
  `m23_soul_badge` 15.1 s。中间**发生过一次真实白屏**（attempt 1 倒在 KOGA 手上，
  `[gym] attempt 1/4: whiteout … back onto the road`），梯级第二趟从紫堇中心醒来、重走补给
  与迷宫（馆员已倒，迷宫无战）并打赢 —— 收尾 `CHARIZARD 54` 66/154、money 4316、`TM06×1`、
  `trainers 119`、`safari [0, 0]`。

### 3.3 并行门（`--jobs 8 --budget 240 --plan scripts/playthrough-plan.json`）

- **23/23**、578 战 / 14 白屏、**最慢段 271.7 s**（`seg08_m17_saffron_city`）、墙钟 272.5 s。
- 新段 `seg13_m23_soul_badge`（`m22_surf_hm → m23_soul_badge`）：**PASS 26.2 s / 11 战 / 0 白屏**。

### 3.4 子边界的续跑检查（计划表没用到的两条路）

| 段 | 结果 | 数字 |
|---|---|---|
| `--from m23c_maze --until m23_soul_badge` | PASS | 19.3 s / 1 战 / 1 白屏（KOGA 第一趟倒、梯级第二趟过）、收尾 `TM06×1`、`trainers 119` |
| `--from m23a_out --until m23b_kit` | PASS（不认里程碑，`stops_at m23b_kit`） | 6.5 s / 0 战、停在 `FuchsiaCity (11,15)` |

（第一条验的是"从馆内 (7,14) 起跑"这条路：`fuchsia_gym_maze` 的幂等 + `koga_battle` 单独成立；
第二条验的是"已在街上、只走补给"这条路：`safari_leave` 的幂等与 `fuchsia_center`/`fuchsia_mart`
的"已有就少买"。）

## 4. 抓档对拍（与抓前快照逐字段）

抓前的 47 档备在 `/tmp/m1053/ckpt-before/`（引擎 `f7a0b7f8`），抓后 51 档（引擎 `d2a8cece`）：

- **47 个老档：全部"除 `play_frames` 外逐字段完全相同"**（`map/x/y/facing/party/bag/flags/
  story_flags/vars/money/trainers/safari_*/dex_*/…` 一个字段都没动）。其中 **40 个**的
  `play_frames` 动了（另 7 个连帧数都一样），manifest 的 sha256 也随之动了这 40 个。
- 新增 4 档：`m23a_out` / `m23b_kit` / `m23c_maze` / `m23_soul_badge`。
- 结论：m23 的腿码对 m22 及以前的**状态**没有影响 —— 与"M1053 只加了腿、没动引擎行为"相符。

## 5. 门控

| 门 | 数字 | 证据 |
|---|---|---|
| app 单测 | **1536 passed / 0 failed / 11 ignored**（基线 1535 + 本片新增 1 条） | `/tmp/m1053/gates/unit-app.log` |
| data 单测 | **322 passed / 0 failed** | `/tmp/m1053/gates/unit-data.log` |
| 内容回归 | **37/37 pass**（71.7 s） | `/tmp/m1053/content/report.json` |
| oracle | **79 场景、严格（`strict_ok: true`）、逐张 pass**；全库残差合计 **2 px**（唯一非零就是 `battle_transition_trainer` 那 2 px 老账）；注错校准 **`calibration_ok: true`**、895.0 s | `/tmp/m1053/oracle/report.json`、`/tmp/m1053/gates/oracle.log` |
| 线性抓档 | **23/23**、537 战 / 22 白屏 / 2148.4 s | `/tmp/m1053/capture/first-clear-report.json` |
| 并行 | **23/23**、578 战 / 14 白屏、墙钟 272.5 s | `/tmp/m1053/gates/parallel.log` |
| **完整电池（21 阶段，父代理复核跑）** | **全部阶段 PASS、30 分 33 秒、exit 0** —— app 51 s、data 3 s、content 62 s（37/37）、oracle 903 s（79 场景严格）、playthrough 306 s（**23/23**，`--plan scripts/playthrough-plan.json`）、move_anim 四层自检 17 s、其余全 PASS、`blocking` REPORT | `/tmp/m1053/battery/`、`/tmp/m1053/battery-run.log` |

**父代理复核**：抓档对拍是**真**的零漂移（逐字段比过：40 档只有 `play_frames` 动、7 档逐字节
相同、**0 处真实状态差异**、4 个新档）；`crates/` 的改动只有 `mod tests` 的 93 行（无生产代码
改动）；`scripts/playthrough-plan.json` 只加了 `m22_surf_hm → m23_soul_badge` 一行
（12 → 13 段）。

## 6. 端口缺口与遗留

### 6.1 入口屋的出园戏没实现（本片绕过去了，**建议下一片或引擎片补**）

* **缺什么**：`FuchsiaCity_SafariZone_Entrance` 的 OnFrame 三段
  （`ExitWarpIn` / `ExitEarly` / `ExitWalkIn`，`data/maps/FuchsiaCity_SafariZone_Entrance/
  scripts.inc:6-46`）与它读的 `VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE`
  （进园时置 2、出园置 0）。端口现在的出园是 `game.rs` 的 `exit_safari()`
  （`:15895-15900`，只改 `safari_active/safari_steps`），落点由 warp 数据给（4,1），
  没有"被走到 (4,3)"这一步，于是计数器行 (3..5,3) 的 coord 事件
  （`game.rs:24636-24648`）在出屋时再问一次买票。
* **原作依据**：出园 = `SafariZone_EventScript_Exit`（`setwarp … 4,1` + `ExitSafariMode`，
  同文件 `data/scripts/safari_zone.inc:8-29`）；入口屋 OnFrame 按 var 分支：
  var 1（步数/球用完）→ `ExitWarpIn`（只走人 + 道别）、var 2（提前出园）→ `ExitEarly`
  （先问"真的要提前离开吗"，NO 会 `warp MAP_SAFARI_ZONE_CENTER, 26, 30` 把人送回去）、
  var 3（球在中途用完）→ `ExitWalkIn`。
* **要动哪里**：`game.rs` 的 `exit_safari`（置 var=1）＋ 一张 OnFrame 表（首次入场后跑一次
  的脚本队列）＋ 让 `EventScript_ExitWarpIn` 那类"applymovement 玩家 + setvar + 释放"的
  组合能走执行器；`safari_entry_answer` 的 NO 分支已经和原作 `ForcePlayerBack` 一致
  （顶回一格 + "Okay. Please come again!"），不用动。
* **本片的态度**：驱动侧绕（§2.1），**没有**顺手改引擎 —— 这段要连 var、OnFrame 与
  三条脚本一起落，属于引擎片的工作量。

### 6.2 步数用尽（`TimesUp`）端口只发 notice —— **本片没有实测到**

端口的步数钩子（`game.rs:31649-31658`）在 `safari_steps` 归零时只把 `safari_active` 置假并
发一条 notice（"Out of Safari steps!"），玩家**留在园里继续走**；原作
`SafariZone_EventScript_TimesUp`（`data/scripts/safari_zone.inc:25-30`）是
`playse SE_DING_DONG` + 台词 + `SafariZone_EventScript_Exit`（setwarp 回入口屋）。

本片 m23 出园时**还剩 4 步**，所以这条没被走到；它仍是与原作不同的行为（且步数归零后
`self.safari_active == false` 会让园内遇敌退化成普通野生战 —— `game.rs:30705` 的
`safari_active` 判据）。**建议**：与 §6.1 一起做（同一台 var/剧本机制），单独做也行
（TimesUp 只差"setwarp 到入口屋 + 台词"）。

### 6.3 其它

- 单腿两趟的骰子**同相**（同一起跑档、同一串输入，`battles`/白屏都一样）——"PASS ×2"的
  独立性不如不同相位；真正的独立样本是抓档那趟（attempt 1 白屏、attempt 2 过）。
- KOGA 那一仗贴脸（8/151、66/154 两次收尾），梯级只有 4 次。如果哪条并行段在这里变红，
  先量"从 `m23b_kit` 起跑、几次能过"，再决定要不要把切点前移/加密梯级，**不要放宽断言**。
- 本片的 `trainers` 断言只要求 `> trainers0`（KOGA 至少 +1，`set_gym_trainers 5` 再 +5），
  没有写"迷宫一定打几场"——馆员的走位/视线命中数在不同相位下会变。
