# M998 — 撞墙原地踏步（`PlayerNotOnBikeCollide` 的 `WALK_IN_PLACE_SLOW`）的腿与节奏

日期：2026-09-27。M993 §4 登记的那条遗留（"连续两次 in-place 的腿"）这一片收掉：
先把原作那边**实测**出来，再把"腿跨 beat / 跨站立携带"落进端口。

## 1. 原作依据与实测

### 1.1 源码（只读参考 `/Users/liuyanghe02/develop/pokefirered`）

* 撞墙：`PlayerNotOnBikeCollide`（`src/field_player_avatar.c:884-888`）= 响
  `SE_WALL_HIT` + `PlayerSetAnimId(GetWalkInPlaceSlowMovementAction(dir), 2)` ——
  **SLOW 族**；骑车 `PlayerOnBikeCollide`（`:879-883`）= NORMAL 族。
* 四族时长 32/16/8/4：`InitMoveInPlace(objectEvent, sprite, dir, animNum, duration)`
  （`src/event_object_movement.c:6133-6140`）设 `sprite->data[3] = duration`；
  `MovementAction_WalkInPlace_Step1`（`:6142-6151`）每帧递减、到 0 时
  `animPaused = TRUE`；`MovementAction_WalkInPlaceSlow_Step1`（`:6153-6158`）在
  `data[3] & 1` 的帧给 `animDelayCounter` 加一（这个计数器在 `ContinueAnim`
  里是每帧减一的，`src/sprite.c:944-960`，所以那一帧动画不前进）= 动画半速，
  于是 slow 的 32 帧 = `[步 ×16][still ×16]`。
* 腿：`SetStepAnimHandleAlternation`（`:4747-4764`）读 `sprite->animCmdIndex`，
  按 step 表的 `animPos = {1, 3, 0, 2}` 映射（表在 `:1270-1290`）：
  **停在 1 → 下一次从 2 起；停在 3 → 下一次从 0 起；停在 0 或 2 不重映射**。
  动画 `sAnim_Go*` = `FRAME(腿A), FRAME(still), FRAME(腿B), FRAME(still), JUMP(0)`
  （`src/data/object_events/object_event_anims.h:177-215`），所以"停在 still（1 或 3）"
  = 下一次换另一条腿，而索引 0/2 是"同一条腿续着"。

**源码推出的两条**（下面实测都证实了）：beat 之间腿交替；走得停在哪一半决定下一次
从哪条腿起。**源码没写死、必须实测的是**：站立停顿到底把索引重置成什么。
M993 当时按"站立 = face 动画 = 索引 0 ⇒ 下次 A 腿"填的端口；实测**不是这样**。

### 1.2 实测（无头 mGBA，探针与日志在 `/tmp/m998/probe/`）

探针读 `gSprites`（`0x0202063C`，槽 0 = 玩家）与 `gObjectEvents`
（`0x02036E38`，取 `spriteId` 的那一条）：

| 量 | 偏移 |
|---|---|
| `animNum` / `animCmdIndex` | `sprite+0x2A` / `+0x2B` |
| `animDelayCounter` / `animPaused` | `+0x2C` 的低 6 位 / 第 6 位 |
| `data[2]` / `data[3]`（beat 的钟） | `+0x2E+4` / `+0x2E+6` |
| 当前动画命令的 `imageValue`（**画出来的那一帧**） | `*(u32*)(*(u32*)(sprite+0x08) + animNum*4) + cmd*4` 的低 16 位 |
| `movementActionId` / 面向 | `oe+0x1C` / `oe+0x18` 低 4 位 |

**注意**：`gObjectEvents` 的 `currentCoords`（`oe+0x10`）是**地图坐标 + `MAP_OFFSET` 7**
（卧室 (13,14) 就是地图 (6,7)，保存块的 `pos` 与精灵像素都印证）—— 探针的坐标一律减 7
才是端口的地图坐标。

walk 用的 `imageValue`：南 `0=still, 3=腿A步, 4=腿B步`；北 `1/5/6`；西 `2/7/8`
（`sAnim_Go*` 的 `FRAME` 参数 = `sprite->images` 的下标，与端口 `facing_frames`
的 `(idle, walk_a, walk_b)` 一一对应）。

#### (a) 顶着墙按住不放（`bedroom.ss1`，地图 (6,7) 朝北顶着 (6,5)）

探针 `/tmp/m998/probe/probe3.lua`（日志 `choreo.log`）+ `bump_probe.lua`
（`bump_up.log`，200 帧）。玩家的 beat 连档表（`data[3]` 31→0，**没有空档帧**）；
`cmd` 是逐帧读到的，`img` 由 (c) 里直接量到的同一张 `sAnim_Go*` 映射给出
（`cmd 0→腿A步、1→still、2→腿B步、3→still`）：

| 帧 | `act` | 动作 | 画出的帧 | 说明 |
|---|---|---|---|---|
| 1–8 | 0x2A | `WALK_IN_PLACE_FAST_UP`（转向 beat） | `cmd 2` `img 6` ×4 → `cmd 3` `img 1` ×4 | 站立索引 1 → 映射 2 ⇒ **转向 beat 从 B 腿起** |
| 9–24 | 0x11 | `WALK_NORMAL_UP` 一步（16 帧） | `cmd 0` `img 5` ×8 → `cmd 1` `img 1` ×8 | 转向停 3 → 映射 0 ⇒ **这一步从 A 腿起** |
| 25–56 | 0x22 | `WALK_IN_PLACE_SLOW_UP` beat #1 | `cmd 2` `img 6` ×16 → `cmd 3` `img 1` ×16 | 上一步停 1 → 映射 2 ⇒ **beat 从 B 腿起**；`data[3]` 31→0 |
| 57–88 | 0x22 | beat #2 | `cmd 0` `img 5` ×16 → `cmd 1` `img 1` ×16 | 停 3 → 映射 0 ⇒ **A 腿** |
| 89–120 | 0x22 | beat #3 | `cmd 2` `img 6` ×16 → `cmd 3` `img 1` ×16 | 又回 B 腿 |
| 121–152 | 0x22 | beat #4 | `cmd 0` `img 5` ×16 → `cmd 1` `img 1` ×16 | 又回 A 腿 |

* **beat = 32 帧**（`data[3]` 从 31 数到 0，第 32 帧 `data[2] = 2`、`animPaused = 1`），
  下一帧**立刻**以 `data[3] = 31` 重新起拍 —— 连续两个 beat 之间**零空档**。
* **腿交替**：beat #1 B → #2 A → #3 B → #4 A（`img 6 / 5 / 6 / 5`），一步一个。
* 同一个探针里第二次按 DOWN（`choreo.log` s4 起）同样是 B→A→B→A，但相位由上一条
  移动决定：那里刚走完 A 腿的一步，所以 beat 从 B 起。

#### (b) 走一步撞墙（同一状态，按住 DOWN 走进墙）

`choreo.log` s2：走的那一步 `act 0x10` 是 `cmd 2`（`img 4`，**B 腿**）×8 + `cmd 3`
（`img 0` still）×8；落格停索引 3 ⇒ 第一记 beat（`act 0x21`）`cmd 0`（`img 3`，**A 腿**）
×16 + `cmd 1` ×16。也就是**上一步没用过的那条腿**。

#### (c) 草地窗口（`route1_grass.ss1`，`field_grass` oracle 场景那一套驱动）

探针 `/tmp/m998/probe/probe4.lua`（日志 `grass.log`），内容帧编号与场景一致：

| 内容帧 | 动作 | 画出的帧 | 结论 |
|---|---|---|---|
| 0–15 | `WALK_NORMAL_DOWN` 一步 | `cmd 0` `img 3` ×8 → `cmd 1` `img 0` ×8 | 从站立起步 = **A 腿**（那里的站立索引是 0：这张图是刚换过来的地图） |
| 16–24 | `WALK_IN_PLACE_FAST_LEFT`（转向 beat） | `cmd 2` `img 8` ×4 → `cmd 3` `img 2` ×4 | 上一步停 1 ⇒ **B 腿** |
| 26–41 | `WALK_NORMAL_LEFT` 一步 | `cmd 0` `img 7` ×8 → `cmd 1` `img 2` ×8 | 转向停 3 ⇒ **A 腿** |

#### (d) 站立停顿**不重置**（本轮的关键实测）

* `choreo.log` s1（进探针前先站 40 帧）与 s3（撞墙 beat 跑完后又站 32 帧）：站立时
  **`animNum` 仍是 Go 动画（4/5），`animCmdIndex` 留在 1（still），`animPaused = 1`**
  —— 不是 face 动画、索引也不是 0。下一次移动由这个 1 映射到 2 ⇒ **换腿**。
* `bedroom.ss1` 本身的来历也印证：oracle 的 setup 驱动在存档前按过 18 帧 DOWN
  （`ROM_SETUP_TAIL`），那一步停在索引 1 上，300 帧的 `wait` 也没把它变回 0。
* 只有**换图/加载地图**（精灵被重新放到单帧 face 动画上、索引 0）才是"下次从 A 腿起"
  的那个重置。（`grass.log` 内容帧 0 = A 腿，就是这种情形。）

**与源码推导不一致处**：M993 的"站立 = face 动画 = 索引 0 ⇒ 站立后第一次移动必是 A 腿"
在**停顿**的场合不成立 —— 实测站立保持 Go 动画与索引（1 或 3），只有地图加载才是
索引 0。以实测为准（`SetStepAnimHandleAlternation` 读的就是那个被保留的索引）。

## 2. 端口改动（`crates/firered-app/src/game.rs`）

`walk_parity` 的语义统一成"**下一次移动（走一步 / in-place beat / 撞墙 beat）用哪条腿**"，
每条完成的移动把它翻一次；**只有地图加载**把它收回 A 腿。

* `step_frame`（`:32598`）：撞墙分支（`:32631`）与推石头的 `player_in_place` 分支
  （`:32614`）从写死 `walk_a` 改为读 `walk_parity`；函数文档重写。
* `tick_turn_beat`（`:32525`）：8 帧走完的那一臂把 parity 翻一次（`:32541`）——被打断的
  beat 不会走到这里（几处打断点自己把 `turn_beat` 清零，节奏留在原处）。
* `update` 里撞墙 beat 的收尾（`:78160`）：`bump_frames >= bump_cycle()` 那一处除了清零
  再翻 parity —— 正好是"一个 beat 跑完、下一拍开始前"。
* `update` 里推石头 in-place 的收尾（`:77727`）：`player_in_place` 归零时翻 parity。
* **删掉**原来"站着就把 parity 重置成 A 腿"那条（旧 `:77842-77852`）：实测站定不移，
  ROM 的索引留在 still 上，下一次移动换腿。
* `enter_map`（`:30082-30087`）与 `teleport`（`:14465`）：都加 `walk_parity = false`
  （地图加载把精灵放到 face 动画上 ⇒ 索引 0 ⇒ A 腿），与 ROM 的 `InitObjectEventStates`
  一致。
* `MovementTask`：`begin` 里 `WalkInPlace` 不再翻 NPC 的 parity（`:11969-11983`）——
  翻在这里会让 beat 画成"下一条移动要用"的那条腿；改成 beat 的钟走完时翻
  （`advance`，`:12207-12227`），玩家与 NPC 用同一处。
* `MovementTask::start_step` 的 NPC 走路（`:11820-11830`）同一个毛病：起点不翻，
  改为落格时翻（`advance` 的落格分支，`:12234-12245`），NPC 从站定起步的第一步因此
  也走"节奏当前那条腿"。
* NPC 走路循环决定一步的地方（`:32234`）：删掉 `npc.walk_parity = false`
  （"从站定起步永远是 A 腿"是同一个错的假设）；sight ritual 起步处（`:77957` 一带）的
  同类重置也删掉，让 NPC 与玩家同规则。
* 文档：`walk_parity` 字段注释（`:13859`）、`step_frame` 与转向 beat 的注释全部改成
  实测口径。
* 门里那一步（`Task_DoorWarp` 的 walk-in，`:32602-32606`）也改成穿 parity 的那条腿
  ——它同样是 `MOVEMENT_ACTION_WALK_NORMAL_UP` 一步；这一步之后两个阶段就换图，
  地图加载会把节奏收回 A 腿，所以端口不额外记账（不翻 parity）。

## 3. 逐帧账（新测试钉住的序列）

| 测试 | 钉住的逐帧序列 |
|---|---|
| `holding_into_a_wall_alternates_the_bumps_legs`（新） | 按住方向 96 帧：3 个 beat = `[A ×16][still ×16]`、`[B ×16][still ×16]`、`[A ×16][still ×16]`；`bump_frames` 每 beat 恰好 `1..=32`（**无空档帧**） |
| `a_step_into_a_wall_hands_the_bump_the_other_leg`（新） | 卧室 (6,7)（= ROM 实测的 (13,14)）朝北：`[A ×8][still ×8]` 走一格 → `[B ×16][still ×16]` → `[A ×16][still ×16]` |
| `consecutive_walk_in_place_beats_alternate_their_legs`（新） | 两条 slow `walk_in_place`：`[A ×16][still ×15][B ×17][still ×16]`（见 §5 的一帧边界） |
| `a_turn_beat_spends_the_leg_it_turned_with`（新） | 走一步（A 腿）→ 站 20 帧（节奏不动）→ 按另一方向：转向 beat `[B ×4][still ×4]` → 第九帧起那一步走 A 腿 |
| `a_map_load_puts_the_walk_rhythm_back_on_leg_a`（新） | 走一步 → `enter_map` → 下一次走又是 A 腿 |
| `walk_anim_frlg_rhythm`（改） | 一步 A 腿后站 40 帧，再走 ⇒ **B 腿**（旧断言是"站立重置 ⇒ 还是 A 腿"） |
| `pushing_into_an_obstacle_bumps_the_walk_in_place_pose`（改） | 撞墙 64 帧 = `[A][still][B][still]`；骑车 32 帧 = `[A ×8][still ×8][B ×8]`（NORMAL 族同样交替） |
| `a_boulder_bump_is_not_a_wall_bump`（改） | 撞墙 beat 之后推石头的 in-place 走**另一条腿**（`InitMoveInPlace` 同一条规则） |
| `a_walking_object_takes_step_frames`（改） | NPC 脚本步在"节奏当前那条腿"上（换图后 = A 腿），落格时花掉 |
| `walk_loops_step_without_a_dock_and_rest_in_place_when_refused`（改） | NPC 走路循环被拒的 in-place beat：A 腿 → 下一个 beat B 腿 |
| `door_warp_anim_sequence`（改） | 门里那一步的腿：按门那一下是转向（出生朝南），转向 beat 花掉 A 腿 ⇒ walk-in 走 **B 腿**（Up 的 6），然后是 still |

## 4. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1456 passed / 0 failed / 10 ignored**（基线 1451 + 新增 5 条） |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** |
| 视觉 oracle（全量 71 场景，严格） | **71/71 pass**、`strict_ok: true`、`calibration_ok: true`、`needs_review: []`，798.5 秒（`/tmp/m998/oracle/report.json`） |
| 内容回归 | **37/37 pass**（`/tmp/m998/content/report.json`，63 秒） |
| playthrough | **pass，13/13**、**459 战 / 8 白屏**（与 M993 基线逐项相同），897.8 秒（`/tmp/m998/playthrough/`） |

（`scripts/battery.sh` 按约定没有跑 —— 由提交前那一轮统一跑；结果见下。）

| 电池 21 阶段 | **全部 PASS，40 分 6 秒**（证据 `/tmp/m998/battery/`，日志 `/tmp/m998/battery-run.log`）—— app_tests 1456 passed / 0 failed / 10 ignored（54s）、data_tests 313（3s）、web_check、content 37/37（44s）、oracle **71 场景严格**（740s，`strict_ok: true`、`calibration_ok: true`、`needs_review: []`）、playthrough 13/13（1048s）、field_move（298s）及其余 13 个对照阶段全过；`blocking` 只出报表不门控 |

**视觉 oracle 逐场景与 M997 的差**：唯一变动的是 `field_grass` 的三个帧 ——
内容帧 16/17/18（转向 beat 的步帧）**从 2/2/4 px 掉到 0 px**，40 帧合计 209 → 205 px，
单帧最大仍是 f33 的 36 px（M997 §3 那类晃动亚像素残留）。这正是腿携带的像素证据：
ROM 在那一格画的是**另一条腿**（§1.2c：上一步停索引 1 ⇒ 转向 beat 从索引 2 起），
端口改前画 `walk_a`、改后画 `walk_b`，三个帧的差异像素因此归零；走路本身那几帧
（f00–f08）两边都是 0 px（走路人像素完全一致，剩下的差异全在晃动那 16x16 框的边上）。

## 5. 遗留

* 脚本 `walk_in_place_*` **连档**时有一帧归属问题：executor 在 beat 的钟归零那一帧就把
  cursor 推进到下一条指令，所以那一帧画的是下一个 beat 的步帧（beat 1 的 still 只有 15 帧、
  beat 2 的步帧 17 帧）。腿的交替不受影响（新测试把这个边界钉住了），但 ROM 那边每个
  beat 都是整齐的 32 帧。单条 beat（`walk_in_place` 后接 `step_end`）没有这个问题。
* 骑车撞墙（NORMAL 族 16 帧）**没有 ROM 实测**：手上没有带自行车的 savestate。端口按
  `InitMoveInPlace` 同一条规则让它交替（`pushing_into_an_obstacle_bumps_the_walk_in_place_pose`
  里钉的是 `[A ×8][still ×8][B ×8]`），但这一条是**推**出来的，不是量出来的。
* 中途被打断的 beat：ROM 的索引在 beat 前半（0/2）被打断时下一次**不换腿**，在后半
  （1/3）被打断才换。端口现在只在 beat 跑满时翻 parity，所以半途被打断一律"不换腿"；
  两种情形差一次腿，未实测、未建模。
* NPC 侧的 `npc.walk_parity` 现在与玩家同一套规则，但 NPC 的腿只在脚本步/走路循环上被
  钉过（§3 的两条测试）；oracle 的 71 个场景是 NPC-free 的，内容回归只断里程碑，所以
  NPC 侧的像素门控仍然缺。
* 撞墙踏步还**没有逐帧 oracle 窗口**（M996 的 `field_grass` 那套骨架）。草地窗口本身覆盖
  了三个腿敏感点（走一步、转向 beat、再走一步，§1.2c），但"顶着墙连踏两个 beat"没有
  像素门控 —— 本轮它只有单测。

## 6. 证据清单（`/tmp/m998/`）

| 路径 | 内容 |
|---|---|
| `probe/bump_probe.lua`、`bump_up.log`、`probe/cfg.txt` | 卧室顶着墙按住 200 帧：`animCmdIndex` / `animNum` / `data[3]` / `movementActionId` 逐帧 |
| `probe/probe3.lua`、`probe/choreo.log` | 卧室 11 段编排（走一步 / 站 / 撞墙 / 转向 / 再撞）：坐标、动作、动画面命令（含**画出来的帧号**）逐帧 |
| `probe/probe4.lua`、`probe/grass.log` | `field_grass` oracle 窗口的原驱动重放（走一步 → 转向 beat → 再走一步） |
| `probe/analyze.py` | 把 `choreo.log` 折成"同状态连帧"表的脚本 |
| `probe/where.lua`、`probe/oedump.lua`、`probe/raw.lua` | 状态身份核对：`gSaveBlock1Ptr` 的 map group/num、`gObjectEvents` 结构偏移、`MAP_OFFSET` 7 的发现 |
| `states/bedroom.ss1`、`states/route1_grass.ss1` | 探针用的 savestate 副本（原件在 `/tmp/vo-states/states/`） |
| `oracle/report.json`、`oracle.log` | 视觉 oracle 全量 71 场景报告（含 `field_grass` 40 帧逐帧 `diff_pixels`） |
| `content/report.json` | 内容回归 37/37 |
| `playthrough.log` | playthrough 13/13（459 战 / 8 白屏） |

