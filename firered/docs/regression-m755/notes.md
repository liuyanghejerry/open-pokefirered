# M755 — 地砖侧的手写影子扫一遍：7 条 coord 行交回 trigger 表

M749–M754 收的是"A 键对人"那条链上的影子。这一轮把**地砖侧**（coord 事件 → `run_coord_script`）
按同一判据扫了一遍：把那个函数（`game.rs:16554-16916`）里出现过的脚本名全抽出来，逐条问
"它在 `assets/scripts/triggers.json` 里是不是 `runnable`"。答案是有 7 条**可跑却被手写挡着**：

```
EventScript_SetEnteringCyclingRoad
EventScript_SetExitingCyclingRoad
VermilionCity_EventScript_ExitedTicketCheck
PokemonTower_5F_EventScript_PurifiedZone
PokemonTower_5F_EventScript_ExitPurifiedZone
SeafoamIslands_B4F_EventScript_UpwardCurrent
MtMoon_B2F_EventScript_MiguelTrigger
```

七条一次收掉：`run_coord_script` 里换成一块 `matches!` + `is_trigger_runnable` 的门
（和 PalletTown / ViridianCity / TrainerTower 那几处同一个形状），原来五段手写分支删掉。
每条的判据：

| 行 | 原作 | 手写版与它的差 |
|---|---|---|
| `SetEntering/ExitingCyclingRoad` | `data/event_scripts.s:1143-1153`：`lockall` + 只动 `VAR_MAP_SCENE_ROUTE16` + `releaseall` | 手写版**多写了一个 `FLAG_SYS_ON_CYCLING_ROAD`**（见下） |
| `ExitedTicketCheck` | `VermilionCity/scripts.inc:184-188`：把 `VAR_VERMILION_CITY_TICKET_CHECK_TRIGGER` 归零 | 等价，但只是"顺手写一遍" |
| `PurifiedZone` | `PokemonTower_5F/scripts.inc:8-24`：`fadescreen FADE_TO_WHITE` + `special HealPlayerParty` + 自己的文本 + `setvar VAR_TEMP_1, 1` | 手写版把台词改写成了"Entered the purified and protected zone…"（原作的文本是 `PokemonTower_5F_Text_PurifiedZoneMonsFullyHealed`） |
| `ExitPurifiedZone` | `:20-24`：`setvar VAR_TEMP_1, 0` | 等价 |
| `UpwardCurrent` | `SeafoamIslands_B4F/scripts.inc:68-82`：`applymovement LOCALID_PLAYER, …_Movement_WalkUp` + `waitmovement` | 手写版用 `push_player_back` 直接挪格子，没有那一步的动画 |
| `MiguelTrigger` | `MtMoon_B2F/scripts.inc:14-22` + `…_BattleMiguel`：转身 → `message`/`playbgm MUS_ENCOUNTER_GYM_LEADER`/`waitbuttonpress` → 战斗 → `setvar VAR_MAP_SCENE_MT_MOON_B2F, 1` → "we each take a fossil" | 手写版只有一句自造台词 `"MIGUEL: Hmm? You're here for the fossils too? Well, they're mine!"`（原作是 **"Hey, stop! I found these fossils! They're both mine!"**），没有背景音乐、没有战后台词 |

## 一、顺出来的一个状态归属问题（徽章那种"两种拼写"的又一例）

`FLAG_SYS_ON_CYCLING_ROAD` 在原作里**不是**那两条地砖脚本写的：
`Route16_OnTransition` 的 `call_if_eq VAR_MAP_SCENE_ROUTE16, 1, …_OnTransitionCyclingRoad`
（`Route16/scripts.inc:19-22`）负责置位，`Route18_EastEntrance_1F` 与 `overworld.c`
的两处负责清除；地砖那两条只搬 var。端口原来在地砖上顺手也写了一遍那个旗标，
等于把"这条路线在骑车上"的状态挂在了错误的地方。

现在旗标完全由 Route16/18 自己的地图脚本写（这两张图的 OnTransition 本来就从数据跑），
端口这边只读。测试跟着改成原作的分工：踩上 entering 格断言 **var** 变成 1（并断言旗标
此时**没有**被这条行写）、`enter_map("Route16", …)` 之后断言 OnTransition 把旗标立起来、
踩上 exiting 格断言 var 归零。

顺带记一笔：`Route16_OnWarp`（`special ForcePlayerOntoBike`）在 `map_scripts.json` 里仍是
gap，所以"回到路线上就把人放回车上"这一条暂时还是端口自己的模型——它是 M586 那张
手写地图脚本名单上的事，不在这一轮。

## 二、测试改动

- `cycling_road_vars_and_both_gate_houses`：按上面的分工重写（var 归地砖、旗标归路线）。
- `walk_on_story_battles_fire_from_their_tiles` 的 Mt. Moon 那半：Miguel 现在是完整场景
  （转身 → 开场白 → 战斗），所以先 `until_dialogue` 再断言，断言的句子也换成原作那句。
- 删掉 `FireRedGame::mt_moon_miguel_walk_on`（失去调用者）。

## 三、还没收的（下一轮可以直接接着做）

同样口径扫 `game.rs`（非测试区）里其它"字面量等于可跑脚本名"的比较，只剩四条，其中三条是
后期内容：

- `Route22_NorthEntrance_EventScript_BoulderBadgeGuard` / Route 23 的七条 checkpoint：
  A 键那条路仍走手写 `badge_guard_talk`（trigger 那条已经是脚本自己的）。这是**前期**
  唯一还没收的守卫型行，值得单独一轮：先核它们的 `recognize`/`refuse` 分支与
  `VAR_MAP_SCENE_ROUTE23` 的推进。
- `TrainerTower_EventScript_Owner`、`ThreeIsland_DunsparceTunnel_EventScript_Prospector`（后期）。
- `PalletTown_EventScript_SignLady`（前期的过场，端口自己有 cutscene 与测试）。

## 四、电池

- `cargo test -p firered-app --lib`：**1204 passed / 0 failed / 5 ignored**
- `cargo test -p firered-data --lib`：**305 passed**
- 内容回归：**24/24**；通流程回归：**11/11**
- 审计：`extract_object_scripts.py --check` 三条 "up to date"；
  `verify_script_coverage.py` 仍是 `early-game scripts: none missing (34 maps in scope,
  8 hand-written)`、`applymovement labels (all maps): 1977 sites … 0 missing`、
  `story_text rows reproducible from the corpus: 191 (0 problems)`；`--calibrate` 4/4。
