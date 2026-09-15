# M564 — 联盟门口的冠军离场过场（终局）+ 皮特市跑鞋助手真过场

`docs/FIDELITY_AUDIT.md` 里"**终局链本身尚未做端到端跑通验证**"这一句，这轮把它
跑通了：赢下冠军不再直接滚字幕——原作先 `SetWarpsToRollCredits` 把玩家丢到联盟
门口，跑一段过场，**最后**才 `DoCredits`。顺带把皮特市 Oak 助手的跑鞋场景从
"一句话弹窗"做成真过场（`!` 气泡 + 走近/离场走位）。

## 一、原作依据（逐条行号）

### A. 终局

- **触发**：`SetWarpsToRollCredits`（`src/hall_of_fame.c:699-707`）——
  `VarSet(VAR_MAP_SCENE_INDIGO_PLATEAU_EXTERIOR, 1)` +
  `FlagSet(FLAG_DONT_SHOW_MAP_NAME_POPUP)` +
  `gDisableMapMusicChangeOnMapLoad = 2`（换图不改音乐）+
  `SetWarpDestination(…, 11, 6)` + `DoWarp()`；调用点 `:695`（名人堂流程尾部）。
- **脚本**（`data/maps/IndigoPlateau_Exterior/scripts.inc`）：
  - `:6-13` OnTransition：变量 == 1 时 `playbgm MUS_CREDITS, 0`
  - `:14-18` OnFrame：同一变量 == 1 时跑 `…_EventScript_Credits`
  - `:24-84` 过场本体（帧数是配乐的）：`delay 105` → `opendoor 11,6` +
    `waitdooranim` → `special SpawnCameraObject` → `addobject LOCALID_CREDITS_RIVAL`
    → `applymovement RIVAL …_Movement_RivalExitBuilding` + 玩家
    `…_Movement_PushPlayerOutOfWay` + `waitmovement 0` → `closedoor` + `waitdooranim`
    → 玩家 `…_PlayerWatchRivalLeave` + 对手 `…_RivalLeave` + `waitmovement 0`
    → `delay 100` → `opendoor` + `addobject LOCALID_CREDITS_PROF_OAK` +
    `…_OakExitBuilding` + `waitmovement 0` + `closedoor` + `waitdooranim` +
    `delay 160` → 玩家 `…_PlayerWatchOakLeave` + `…_OakLeave` + `waitmovement 0`
    + `delay 100` → `…_PlayerBeginLeave` + `waitmovement 0` + `delay 155` →
    `…_PlayerFaceLeague` + `delay 90` → `…_PlayerTurnAround` → `…_PlayerLeave`
    （**`player_run_down` ×6**）→ `special RemoveCameraObject` +
    `setvar …, 0` + 两次 `removeobject` + `special DoCredits` + `waitstate`
  - `:85-200` 全部走位表（`PlayerWatchOakLeave` 是 11 个 `delay_16`；
    `RivalLeave` 7 个 `walk_fast_down`；`OakLeave` 左看 10×`delay_16` 再
    `walk_down` ×7；`PushPlayerOutOfWay` = `face_right` /
    `lock_facing_direction` / `walk_left` / `unlock_facing_direction`）
- **门**：`src/scrcmd.c:2119-2160`（`opendoor`/`closedoor`/`waitdooranim`），
  帧表照 `src/field_door.c` 四拍各 4 帧；**不 warp**。
- **镜头**：`special SpawnCameraObject` / `RemoveCameraObject`（`src/overworld.c`）
  ——原作让镜头跟着一个假对象，本端口镜头跟玩家，过场里玩家被推走时不能跟着滚。
- **两位走者**：`map.json` 里 `LOCALID_CREDITS_RIVAL` / `LOCALID_CREDITS_PROF_OAK`
  都在 (11,6)（门口），由 `addobject` 在过场里放出来——端口把它们 spawn 成隐藏对象
  （和 M562 的蓝宝石小偷同一套）。
- **MUS_CREDITS 不在资产里**：`assets/bgm/index.json` 的 `skipped` 记着
  `{"label": "mus_credits", "reason": "249 s loop: 1.90 MB at the 2000 Hz floor"}`
  ——终局的音乐这一轮没得放，如实记（`gDisableMapMusicChangeOnMapLoad`
  的语义照做：换图时不清音乐）。

### B. 跑鞋助手（`data/maps/PewterCity/scripts.inc:661-778`）

- 三个触发格 `(46,21)/(46,22)/(46,23)` = `…TriggerTop/Mid/Bottom`，各
  `setvar VAR_TEMP_1, 1/2/3`（`:661-675`）；他自己的对象脚本走 VAR_TEMP_1 = 0。
- `…_AideGiveRunningShoes`（`:676-726`）：`textcolor` → VAR_TEMP_1 ≠ 0 时
  `…_AideNoticePlayer`（`WalkInPlaceFasterDown`）→ `waitse` + `playse SE_PIN` +
  `Common_Movement_ExclamationMark` + `waitmovement 0` +
  `Common_Movement_Delay48` + `waitmovement 0` → `msgbox Text_OhPlayer` →
  四选一靠近（`…_AideApproachPlayer0-3`，`:732-758`：0 = 只 `delay 20`；
  1 = 玩家 `WalkInPlaceFasterUp`；2 = 他 `…_ApproachPlayerMid` + 玩家转上；
  3 = 他 `…_ApproachPlayerBottom` + 玩家转上）→ `msgbox Text_AskedToDeliverThis`
  → `playfanfare MUS_OBTAIN_KEY_ITEM` + 收到跑鞋的 message + `waitfanfare` →
  `msgbox Text_SwitchedShoesWithRunningShoes` → `special DisableMsgBoxWalkaway` +
  `signmsg` + `msgbox Text_ExplainRunningShoes` + `normalmsg` +
  `EventScript_RestorePrevTextColor` → `msgbox Text_MustBeGoingBackToLab` →
  四选一离场（`…_AideExit0-3`，`:760-778`）→ `delay 30` →
  `msgbox Text_RunningShoesLetterFromMom` → `removeobject` +
  `setflag FLAG_SYS_B_DASH` + `setvar VAR_MAP_SCENE_PEWTER_CITY, 2`

## 二、实现

- **过场新步骤**（`CutsceneStep`）：`Delay(n)`、`Door{x,y,open}`、
  `CameraLock(bool)`、`Add(handle)`（`addobject`）、`Credits`（`DoCredits`）、
  `Fanfare(&str)`（`playfanfare`，助手交鞋用）。
- **`SceneDoor`**：不带 warp 的门动画（16 帧，四拍），绘制复用 `draw_door_anim`；
  `waitdooranim` = 队列等这 16 帧。
- **`camera_locked`**：`center_camera` 早退，`SpawnCameraObject`/`RemoveCameraObject`
  就是置/清这个位。
- **终局**：冠军战收尾改成 `SetWarpsToRollCredits` 那一套 + `start_credits_scene()`
  （33 步，顺序/帧数照 `:24-84`）；只有最后一步 `Credits` 才起现成的
  `CreditsScreen`。`FLAG_DONT_SHOW_MAP_NAME_POPUP` 关掉 banner，
  `keep_music_on_map_load` 对应 `gDisableMapMusicChangeOnMapLoad`。
- **助手**：`running_shoes_aide_scene(row)` 是一条 20 步左右的队列，`row` 来自触发格
  （Top/Mid/Bottom → 1/2/3，他自己的脚本 → 0）；台词沿用既有逐字文本（按原作的
  message 边界拆成 6 段，`{P}` 写成端口的 `{PLAYER}` token）。旗标/变量照旧
  （`running_shoes`、`FLAG_HIDE_PEWTER_CITY_RUNNING_SHOES_GUY`、
  `FLAG_SYS_B_DASH`、`VAR_MAP_SCENE_PEWTER_CITY = 2`）。
- **顺带修的真 bug**：脚本走位（`applymovement LOCALID_PLAYER`）此前走 actor 的
  走路、**会查碰撞**；原作 `MovementAction_*` 是强制走位、不查地图
  （`InitNpcForMovement` → `ShiftObjectEventCoords`，
  `src/event_object_movement.c:5309-5323`）——终局正是靠这条把玩家推到门边的
  **墙上**（`PushPlayerOutOfWay` 从 (11,6) 走 left 到 (10,6)，那一格是墙）。
  现在脚本走位用 `ScriptedMove`（不挡任何格），一帧一格与落格回调照旧。
- **第二个小修**：`Collide::is_blocked` 不再把**隐藏对象**当障碍（`addobject`
  之前它不在场上；M562 的小偷与这轮的两位走者都是这样 spawn 的）。
- 抽表：`IndigoPlateau_Exterior` 进 MAPS（12 条 `Movement_*`，各图走位 84 → **96**）。

## 三、测试映射（app 928、data 248）

| 测试 | 断言 |
|---|---|
| `the_champion_warps_to_the_league_door_and_the_scene_rolls` | 打赢冠军后：map = IndigoPlateau_Exterior、人已在 (11,6)、var = 1、`FLAG_DONT_SHOW_MAP_NAME_POPUP`、无 banner、过场在跑而 `credits` **还没**起、两位走者 spawn 成隐藏；跑完：`credits` 起来、玩家跑到 (11,14)、var 归 0、两人 `removeobject`、镜头解锁 |
| `the_credits_scene_beats_and_camera_lock` | `delay 105` 后开门、`SpawnCameraObject` 后镜头锁住（锁住时 teleport 玩家镜头都不动，解锁后立刻跟上）、玩家被推到门边的墙上 (10,6)、对手 `addobject` 后在场 |
| `the_leaving_player_runs` | `…_PlayerLeave` 的 6 条 `player_run_down`：actor 真的跑（`player_script_run` 每个格子都在位）、8 帧一格共 6 格到 (11,14) |
| `champion_rolls_credits` | **原来没挂 `#[test]`（死代码）**，这次接上：先跑完终局过场，再验证页数/白字/THE END 关闭/记录留在名人堂 |
| `the_running_shoes_aide_raises_the_bubble_and_walks_over` | 助手先转头向下、`SE_PIN` 后头顶是真的 60 帧 `Exclamation` 气泡、`Delay48` 走完才开口；关掉第一句后 `…_ApproachPlayerBottom` 带他下两格、玩家原地转向上 |
| `pewter_guide_then_aide_arm_each_other`（改写） | 助手的场景现在是队列：先把场景翻完（翻框 + 空转），再断言跑鞋/`FLAG_SYS_B_DASH`/`VAR_MAP_SCENE_PEWTER_CITY = 2`/`removeobject` |
| `running_shoes_aide_then_dash`（改写） | 交鞋是过场（`cutscene.is_some()`），翻完才断言助手消失；存档里跑鞋与"助手已消失"照旧持久 |

## 四、电池（三个，全部按新代码跑）

```text
python3 scripts/content_regression.py --output /tmp/m564-content → 15/15
  （新增场景 `credits-cutscene`：给三只满级怪 → warp 到冠军房 → Blue 的视线触发
   战斗 → `battle_loop` → 等 `screen=credits`（8000 帧预算）→ 断言 map/落点
   (11,14) → `skip_credits` 后回到地面）
python3 scripts/playthrough_frlg.py --output /tmp/m564-play      → m01–m05
python3 scripts/visual_oracle.py --output /tmp/m564-vo           → 19 场景 + 校准 3/3
```

三份报告抄在 `docs/regression-m564/{content,playthrough,visual}_report.json`。
落盘后再在**最终提交 `ea9099d`** 上把三个电池各复跑一遍（`engine_commit` 字段就是
该提交），数字与上表逐项一致：content 15/15、playthrough m01–m05、
visual 19 场景（18×0px + `summary_flip` 26px）+ 校准 3/3（ROM 自比 0px、我方自比
0px、注入故障 64px 被抓）。

**visual oracle 没补"过场帧"**：oracle 的每个场景要 ROM 侧与端口侧同帧对比，而 ROM
侧的 savestate 是 `rom_setup_states` 从新游戏开场一次性驱出来的（停在真新镇/大木
研究所），要一个"站在联盟门口、过场第 N 帧"的 savestate 得先在 ROM 里打通八徽章
+ 冠军战（本仓库的 oracle 驱动做不到，它只跑开场那几十步）——故不做，端口侧的证据
由上面三条测试与 `credits-cutscene` 场景给出。

**没加 `pewter-aide-shoes` 场景**：助手的行要 `VAR_MAP_SCENE_PEWTER_CITY == 1`，
而调试协议没有 `set_var`；真实路径是先把道馆向导的场景（M560 的带路，会带着玩家
走到道馆）翻完——成本比收益高，助手场景的证据留在 app 测试里。

## 五、仍未做 / 与作物的差异（如实说明）

- **MUS_CREDITS 没得放**：资产里 skipped（249 s 循环装不下）。原作的 OnTransition
  会 `playbgm MUS_CREDITS`，端口没有这首，场上音乐保持名人堂那首
  （`gDisableMapMusicChangeOnMapLoad` 的语义本身照做了）。
- **OnFrame 不是按脚本 tick 的**：端口是在 `enter_map` 之后直接起过场（等价于
  OnFrame 在第一帧命中）——落点、变量与帧数都对齐，但"帧表触发"这层机制仍未实现。
- **门动画只做 1x2 门**：`SceneDoor` 用的是既有 `draw_door_anim` 的规则（门的
  metatile 有 sheet 才画），与原作 `Task_AnimateDoor` 的其它门型（`double` 之外）
  一致；联盟门口是标准 1x2。
- **`DisableMsgBoxWalkaway` / `signmsg` 是 no-op**：端口的对话框不会把人带走，
  所以这两条在助手场景里没有对应物（台词边界照原作）。
- **`people` 计数**：终局走完没有写"全部重建"这类副作用；原作 `waitstate` 之后
  回地面，端口一样（`CreditsScreen` 关闭后回到 IndigoPlateau_Exterior）。
- **`FLAG_SYS_B_DASH` 在端口里就是 `running_shoes`**：两者一起置位（本来就如此），
  这轮没有改变语义。
- **NPC 强制走位仍不查出屏**：`ScriptedMove` 只改了玩家一侧；NPC 的脚本走位本来就
  是直接插值（M560 起如此），与原作一致。
