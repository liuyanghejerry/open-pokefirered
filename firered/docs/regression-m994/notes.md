# M994 —— 步行侧的转向 beat（`PlayerTurnInPlace` 的 8 帧 `WALK_IN_PLACE_FAST`）

日期：2026-09-27。收掉 M993 §4 登记的第一条遗留（"步行侧还没有转向 beat"）。

## 1. 原作依据

**派发**：`CheckMovementInputNotOnBike`（`src/field_player_avatar.c:456-473`）分三臂——
空 pad = `NOT_MOVING`；**方向与当前朝向不同、且 `runningState != MOVING`** = `TURN_DIRECTION`；
其余 = `MOVING`（走路臂）。TURN_DIRECTION 走 `PlayerNotOnBikeTurningInPlace`（`:480-483`）→
`PlayerTurnInPlace`（`:900-903`）= `PlayerSetAnimId(GetWalkInPlaceFastMovementAction(dir), 1)`
（第二个实参 `1` 是 `copyableMovement`，不是帧数；`PlayerSetAnimId`，`:811-819`）。

**时长与姿势**：FAST 族的 Step0 是 `InitMoveInPlace(objectEvent, sprite, dir, anim, 8)`
（`src/event_object_movement.c:6209-6231`）→ `data[3] = 8`；同帧就调 `MovementAction_WalkInPlace_Step1`
（`:6142-6151`）递减，第 8 帧减到 0 → `animPaused = TRUE`、行动结束。动画 `sAnim_GoFast*` =
`FRAME(step, 4), FRAME(still, 4)`（`src/data/object_events/object_event_anims.h:209-215`）
⇒ beat = 8 帧 `[步 ×4][still ×4]`，第 1 帧 `SetObjectEventDirection` 就翻朝向，一个像素都不走。
`InitMoveInPlace` 的 `SetStepAnimHandleAlternation`（`:4747-4764`）从站立（face anim 的
`animCmdIndex == 0`，两个 `animPos` 都不匹配）起 ⇒ **A 腿**。

**整段吞 pad**：in-place 是 held movement；`TryInterruptObjectEventSpecialAnim`（`:146-171`）里
只有 action id 落在 `> MOVEMENT_ACTION_WALK_FAST_RIGHT`(0x20) 且
`< MOVEMENT_ACTION_WALK_IN_PLACE_NORMAL_DOWN`(0x25) 那条带**才允许"方向不同就清掉"**，
那条带只含 `WALK_IN_PLACE_SLOW`（0x21-0x24，撞墙族）；`WALK_IN_PLACE_FAST`（0x29-0x2C）不在带里
⇒ beat 期间松手、换向都不打断、不缩短。beat 结束的**下一帧**才重新读 pad
（`ObjectEventClearHeldMovementIfFinished`，`:122-140`）。

**旁证**（端口已有、本片未动）：撞墙 `PlayerNotOnBikeCollide`（`:884-888`）= `WALK_IN_PLACE_SLOW`
（32 帧族）、骑车撞墙 `PlayerOnBikeCollide`（`:879-883`）= `WALK_IN_PLACE_NORMAL`（16 帧族）；
端口 `bump_cycle()` 的 32/16 就是这两条。

**实测（无头 mGBA + `tools/mgba/visual.lua`，savestate `/tmp/vo-states/states/bedroom.ss1`）**：
玩家在卧室站立朝 DOWN，逐帧截图差分。用户先测的三条在 `/tmp/m994/shots/`（脚本
`/tmp/m994/{left,tap,down}_script.txt`，日志同名 `.log`）：

| 情形 | 逐帧结果 |
|---|---|
| 朝 DOWN 按 DOWN（同向基线） | t00 整屏 0 变化；**t01 起位移**（相机滚动） |
| 朝 DOWN 按住 LEFT | t00 无变化；**t01-t04** 精灵原地变姿势（171px，bbox x=[112,126] y=[68,86]，四帧一致）；**t05-t08** 另一种姿势（141px，同 bbox）；**t09 才位移** |
| 朝 DOWN 按 LEFT 仅 1 帧（tap） | t01-t08 与上完全一样，**一步不走**，之后站着面向 LEFT |

⇒ 相对同向基线**正好多 8 帧**，第 9 帧起步；姿势 `[步 ×4][still ×4]`；朝向在第 1 帧就翻。

本片另测两条（证据 `/tmp/m994/agent/`，脚本 `midwalk_script.txt` / `midbeat_script.txt`，
日志同名 `.log`，逐帧差分 `/tmp/m994/agent/shots/midwalk_t*.png`（`diff_frames.py` 出表））：

* **步中改向（同一次 hold）**：hold DOWN 走 5 帧后把 pad 换成 LEFT —— 每一帧的差分 bbox 都覆盖
  地图区（5000+ px、相机持续滚动），**没有任何 8 帧的原地姿势段**：DOWN 那一格走完后，LEFT 直接
  接着走（`runningState` 还是上一段走路的 `MOVING`，`:463` 的闸门进的是走路臂）。即"步中方向被锁到
  本格走完"是原作行为，**锁完之后不补 beat**。
* **beat 中改向**：按 LEFT 两帧后换成 RIGHT —— 第 1 段 beat 照跑满 8 帧（t03 出现 `[步]→[still]`
  的姿势跳变），第 9 帧（t07）朝向翻成 RIGHT 并**再开一段完整 beat**（t11 又一次姿势跳变），
  直到第 17 帧（t15）相机才开始滚动 ⇒ `runningState == TURN_DIRECTION != MOVING`，
  第三个方向照样走 TURN_DIRECTION 臂（`:462-466`）。

## 2. 端口改动

只动 app 层（`crates/firered-app/src/game.rs`），引擎（`third_party/dotzuki-engine`）未动——
转向 beat 是 ROM 的**玩家专属**规则，`OverworldActor` 仍是通用件。

* `const TURN_BEAT_FRAMES: u32 = 8;`（`:540`，挨着 `BUMP_FRAMES`/`BIKE_BUMP_FRAMES`）。
* 新字段 `turn_beat: u32`（1..=8 表示 beat 还欠的帧、0 表示没有；当前帧读到的值就是画的姿势用的值）
  与 `walk_moving: bool`（`gPlayerAvatar.runningState` 的 MOVING 位：最近一次**活**的 pad 读到了方向
  就是 TRUE，读到空就是 FALSE；pad 死的帧一律不碰它——这正是"刚走完一格的那一帧不补 beat"的来源）。
* `tick_turn_beat()`（`:32227`）：beat 的钟，**在 `update()` 的最顶上**每帧一跳（`:71826`）——
  beat 的帧是 held movement 的帧，对话框/脚本不暂停它（`AnimateSprites` 每帧都跑对象事件）。
  骑车时清零（骑手的 TURNING beat 是 `bike_state` 的）。
* `player_update` 里新增决策块（`:76519` 起）：`pad_live`（= ROM 的 `player_step` 真走到 keypad 的那些帧：
  非骑车、非跳跃/过场、无脚本走位、场地未锁、无 `preventStep`、无强制地块、actor 不在步中、bump 不在播）
  且不在 beat 帧时，按 `CheckMovementInputNotOnBike` 三臂更新：空 pad → `walk_moving = false`；
  `pad != facing && !walk_moving` → **翻朝向 + `turn_beat = 1`**（TURN_DIRECTION）；其余 → `walk_moving = true`。
  `turn_beat_frame` 加进 `buttons_off`（整段吞 pad）与 ledging/stop-surf 的闸门（步中不许起跳）。
* `step_frame()` 的新分支（`:32328` 起）：`in_place_pose(TURN_BEAT_FRAMES - turn_beat, TURN_BEAT_FRAMES, …)`
  = 前 4 帧步帧、后 4 帧 still（复用 M993 的助手与 `[4][4]` 模型），腿是 `walk_parity`（站立会把它重置成 A 腿）。
* 场地输入的**帧首朝向**：`facing_at_start`（`:76516`）——`ProcessPlayerFieldInput` 在 `player_step`
  之前读 `playerDirection = GetPlayerFacingDirection()`（`src/field_control_avatar.c:200`），
  所以**转向那一按本身读不到木牌**（walk-into-sign 的 `TrySetUpWalkIntoSignpostScript` 比较的是帧首朝向），
  读牌落在下一帧（beat 的第 2 帧）——这也是两个木牌测试要的行为。
* 传送/换图清理：`teleport()` 与 `enter_map()` 把 `turn_beat`/`walk_moving` 归零
  （`PlayerAvatar_Init` 的 `runningState = NOT_MOVING`，`src/field_player_avatar.c:1310`）。

**帧账（逐帧单测 pin 住，见下）**：同向基线 = **第 1 帧位移**（端口读输入那一帧就走，与原作 t01 同位）；
转向 = 第 1 帧翻朝向、第 1-8 帧零位移（`[步 ×4][still ×4]`）、**第 9 帧位移** ⇒ 差分正好 **+8 帧**，
与原作"基线 t01 / 转向 t09"的差分一致。tap：8 帧 beat 走完、零位移、面向新方向；之后再按同向 = 立刻起步。

**测试**：新增 4 条逐帧单测（`a_turn_from_standing_pays_the_fast_beat_before_the_step`、
`a_tapped_turn_stands_facing_the_pad_without_stepping`、
`the_turn_beat_swallows_a_direction_change_and_the_next_read_turns_again`、
`the_frame_after_a_step_takes_a_new_direction_without_the_beat`）；测试助手 `step()` 改成
"跑 `frames` 个**走路**帧，转向该付的 beat 先付"（`walk_anim_frlg_rhythm` 等 10 条测试另把
起始朝向摆正，理由写在各自的注释里）；`assets/golden/sight.jsonl` 按 `regenerate_golden_traces`
的既定流程重录（转向前 8 帧现在站着，第 9 帧才位移）。

## 3. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1441 passed / 0 failed / 10 ignored**（基线 1437 ＋ 新增 4 条逐帧单测） |
| `cargo test -p firered-data --lib` | **313 passed / 0 failed** |
| 视觉 oracle（全 70 场景，严格） | **70/70 pass**、`strict_ok: true`、`calibration_ok: true`、`needs_review: []`，**与 M993 基线逐场景 0 差异**（证据 `/tmp/m994/agent/oracle/report.json`，对照脚本 `/tmp/m994/agent/compare_oracle.py`）—— scene 驱动本来就走 `face()`（见 §3.1），所以画着走路的场景（`field_dialogue` 等）不受影响 |
| 内容回归 | **37/37 pass**（`/tmp/m994/agent/content/`）—— 6 条一开始红了，全部定位到"驱动的 press 被 beat 吞掉"这一类（见 §3.1），实现本身没有返工 |
| playthrough | **pass，13/13**（`reached` 全 13 个里程碑，`wall_seconds` 1067s ≈ M993 的 1023s）；计数与上次不同：**459 战 / 8 白屏**（M993 是 447/7）。根因：转向 beat 与驱动侧的补按改了帧数，而 NPC 的 `npc_rng`（look-around / 漫步）是**按帧**推进的——世界状态错开，遭遇与战斗按新时序掷；日志里多出来的那次白屏出现在 m06→m07 之间（队伍被野生战打空，回到常磐市宝可梦中心），是战斗结果不同、不是导航失败，13 个里程碑的路线一条不少，门控自己只断言里程碑。计数要回到 447/7 只能靠固定随机流，本片没有做 |
| golden/trace | **按既定流程重录 `assets/golden/sight.jsonl`**（见 §3.1）：`golden_traces_hold` 拿它当断言基线、只跑脚本对状态，重录是 `cargo test --ignored regenerate_golden_traces` 的正当流程，差异正是"`hold RIGHT 16` 的前 8 帧站着、第 9 帧才起步"；`smoke.jsonl` 未动 |
| 电池 21 阶段 | **全部 PASS，40 分 11 秒**（证据 `/tmp/m994/battery/`，日志 `/tmp/m994/battery-run.log`）—— app_tests 1441 passed / 0 failed / 10 ignored（48s）、data_tests 313（2s）、web_check、content 37/37（51s）、oracle 70 场景严格（708s，`strict_ok: true`、`calibration_ok: true`、`needs_review: []`）、playthrough 13/13（1063s，459 战 / 8 白屏）、field_move（323s）及其余 13 个对照阶段全过；`blocking` 只出报表不门控 |

### 3.1 门禁驱动侧的改动（都是"驱动按 1 帧 tap、beat 把它吞掉"这一类）

* `scripts/frlg.py`：新增 `TURN_BEAT_FRAMES = 8`；`face()` 转向后多等 8 帧
  （"这一按先付 beat"，调用者紧接着的那一按才听得见）；`nav_to()` 的每格循环改成
  "按到这一格换位为止"（最多 3 次 `press + step(18)`）——真人就是一直按着方向键。
  这两条一次性修好 4 条内容回归 + playthrough 的导航。
* `scripts/content_regression.py`：`party-menu-surf` 的两次 `drive(["up"/"left"], frames=…)`
  改成连点（队列每帧消耗一个按键，奇偶帧按下/松开）；`league-endgame-ladder` 的
  gatehouse 前加 `face("up")`。
* `scripts/visual_oracle.py`：`bedroom`、`battle_oaks_lab_rival`、`pallet_outdoor`、
  `map_banner` 四处字段行走前补 `face(dir)`（debug warp 保留原朝向，按一下就是转向）。
* `scripts/playthrough_frlg.py`：11 处 `nav_to`/`enter_warp` 之后的 `press(dir)` 前补
  `face(dir)`（`face` 朝向已一致时是 no-op，不多跑帧）。
* `assets/golden/sight.jsonl` 按 `regenerate_golden_traces` 的既定流程重录
  （`hold RIGHT 16` 的脚本现在前 8 帧站着、第 9 帧才起步）。

## 4. 遗留

* **连续两次 beat 的腿**：沿用 M993 的同一条——ROM 的 `SetStepAnimHandleAlternation` 读的是上一个
  beat 停在的 anim 指令索引，端口的两态 `walk_parity`（外加站立重置）跨不过中间的站立帧，
  所以连续两次转向 beat 都从 A 腿起（单次 beat 与原作一致）。
* **转向那一按的门/箭头/story warp 早 1 帧**：ROM 的 `ProcessPlayerFieldInput` 拿帧首朝向与 pad 比
  （`:200`、`:251`、`:277`），所以"转身 → 踩到门"是**按下后第 2 帧**才触发；端口
  `try_interactive_warp()` 一直是拿 pad 直接算前方格（按下那帧就触发，早 1 帧）。这是本片之前就有的
  偏差，本片**没动**（改了会牵动 12 条无关的门/剧情测试）；walk-into-sign 的**读牌**已经按帧首朝向对齐
  （见 §2）。要收的话是单独一片。
* **步中改向**：实测见 §1 —— 原作是"本格走完、下一帧直接按新方向走、不补 beat"，
  端口现在也如此（`walk_moving` 闸门）；本格内的 pad 被吞（两边一致）。
* **连接换图时的 `runningState`**：ROM 走连接过图时玩家对象不重建（`runningState` 保留），
  端口 `enter_map()` 统一清零 —— 影响面只有"正好在换图那一帧转一个和朝向不同的方向"这一格。
