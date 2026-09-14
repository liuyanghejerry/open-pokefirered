# M519：剧情脚本的原作还原第一刀（坎特大陆早期区）

审计里"剧情脚本 ~30%"是剩下的大项之一，本轮**先测量再动手**：把"本仓库能走到的地图"
与 decomp 的 `data/maps/<Map>/scripts.inc` + `data/scripts/*.inc` 逐引用对完，得到一份
差距清单，再挑影响最大的 7 条补齐（另修一处测试脚手架）并逐条加能证伪的测试。行号为本轮提交时的值。

---

## 1. 统计口径（可复现）

**地图集合**：从卧室 `PalletTown_PlayersHouse_2F` 出发，按 `events.json` 的
`warps` + `connections` 做 BFS（不带剧情门控）——**255 / 425 图可达**（坎特大陆 +
所有道馆/建筑/洞穴；七岛、Navel/Birth、Trainer Tower 走渡轮特例，不在图内）。
停用时也不看剧情旗标，所以这是"走得到就算"的上界口径。

**引用集合**：每图 `objects[].script` + `coord_events[].script` + `bg_events[].script`
（跳过 `0x0`）——**全库 2331 条引用 / 1741 个不同的脚本标签；可达图内 1688 条引用**。

**每条引用落到哪一类**（判定顺序）：

| 类别 | 判据 |
|---|---|
| `trainer` | 对象带 `trainer_id`（引擎有训练家战；`text` 是战后台词） |
| `itemball` | 对象带 `item`（道具球/化石的通用拾取） |
| `mart` | 对象带 `mart_label` |
| `cut_tree` | 图像是 `OBJ_EVENT_GFX_CUT_TREE` |
| `hand` | 标签字面出现在 `crates/firered-app/src/*.rs` |
| `text_fallback` | 该标签的脚本体只有 `msgbox`/`release` 这类表现指令（或只 `goto`），且对象自带 `text` |
| `undefined_label` | 资产里有引用、decomp 里找不到定义（`data/scripts/*.inc` 也找过） |
| `GAP` | 剩下的：有 `setflag`/`giveitem`/`branch`/`special`/`warp` 等逻辑，但没有实现 |

**已知盲区**（写下来免得当结论用）：分类器看不穿两类"按形状匹配"的实现——
前缀剥离（`VermilionCity_Gym_EventScript_TrashCan<n>`、`CinnabarIsland_Gym_EventScript_Quz<n>`）
与后缀剥离（`…_EventScript_GymStatue`、`…BadgeGuard`）。所以本轮的 69 条"形状覆盖"是
**手工加进分类器**的（`shape()` 函数），不是自动识别出来的。同理，`text_fallback`
≠ 完全覆盖：**其中 57 条会按旗标改台词**（`goto_if_set FLAG_…`），我们只会读第一条。

**统计结果（可达图 1688 条引用）**：

| 类别 | M518 前 | M519 后 |
|---|---:|---:|
| `hand`（逐条实现） | 40 | **111**（42 字面 + 69 形状） |
| `text_fallback` | 510 | 494 |
| `GAP` | **542** | **487** |
| `trainer` / `itemball` / `mart` / `cut_tree` | 351 / 149 / 14 / 33 | 同左 |
| `undefined_label` | 49 | 49 |

覆盖口径（把 `text_fallback` 也算"玩家看得到台词"）：**65.0% → 68.2%**。
更硬的三个子指标：

| 子指标 | 前 | 后 |
|---|---:|---:|
| 源码里点名的脚本标签（对照资产 1741 个） | 70 | **79** |
| 可达图的**坐标触发器**（`coord_events`，全部未被消费） | **0 / 161** | **43 / 161** |
| 可达图里带逻辑的脚本引用（`GAP`，编译器口径） | 542 | 487 |

---

## 2. 差距清单（按"玩家会不会碰到 × 影响面"排序）

排序依据 = **必经性**（主线/联盟路上会不会踩到）× **影响面**（一次碰到改多少东西）。
本轮做掉前 7 条（★；另修一处测试脚手架）。

| # | 缺口 | 玩家会不会碰到 | 影响面 | 依据 |
|---|---|---|---|---|
| ★1 | **联盟八大徽章检查站全缺**：Route 22 闸口的守卫 + Route 23 的 7 个哨卡，42 个坐标触发器一个都没消费 | 必经（去联盟的路） | 51 条引用；且原逻辑被写错（见 §3.1） | `data/scripts/route23.inc:1-143`、`Route23/scripts.inc:14-125`、`Route22_NorthEntrance/scripts.inc:4-19` |
| ★2 | **Oak 的 5 个助手（HM05/不变之石/道具探测器/护身金币/学习装置）全缺**，其中 **HM05 是死道具**（全库无发放点 → 所有洞穴永远黑着） | 必经（Route 2 东楼就在主线路上） | 6 条引用 + 一个 HM | `Route2_EastBuilding/scripts.inc:6-26`、`Route10_PokemonCenter_1F/scripts.inc:32-52`、`Route11/16/15` 各自 `:1,22-42,56-76` |
| ★3 | **Brock 的徽章奖励发错**：发 TM01（原作 TM39） | 必经（第一个道馆） | 1 个道具 + 数据忠实度 | `PewterCity_Gym/scripts.inc:23-32` |
| ★4 | **月见山两块化石都能拿**（原作二选一，另一块归 MIGUEL） | 必经（穿越月见山） | 2 条引用 + 一次抉择 | `MtMoon_B2F/scripts.inc:53-111` |
| ★5 | **八座道馆的雕像只读第一条台词**（胜利后应列"WINNING TRAINERS: {RIVAL}, {PLAYER}"） | 必经（每个道馆进门就是） | 16 条引用（8 馆 × 2 座） | `PewterCity_Gym/scripts.inc:72-83` 等八对 |
| ★6 | 深灰博物馆不收门票（¥50 的 YES/NO + 钱不够 + 被推回） | 会碰到（可选但有名的点） | 3 个触发器 | `PewterCity_Museum_1F/scripts.inc:34-111` |
| ★7 | 枯叶市的 Oak 助手（击败马志士后出现，指路 Route 2） | 会碰到（宝可梦中心门口） | 1 条引用 + 对象显隐 | `VermilionCity/scripts.inc:23-31,222-229`、`VermilionCity_Gym/scripts.inc:216,225` |
| 8 | 训练家视觉线（`trainer_type` 的 sight 范围）已实现，但**触发式对手伏击**（Route 22/华蓝/希鲁夫/宝可梦塔）走的是"站到相邻格按 A"的替代 | 必经 | 12 条触发器 | `Route22/scripts.inc` 等 |
| 9 | 电气/答题道馆以外的**馆内机关**：宝可梦塔 5F 净化区（已做）、水晶洞窟（未做） | 会碰到 | 17 条引用 | `PokemonTower_5F` |
| 10 | **金银游戏中心老虎机**（24 条引用） | 会碰到（可选） | 24 条引用（独立小游戏） | `CeladonCity_GameCorner/scripts.inc` |
| 11 | 希鲁夫公司各层的职员/传送线（`SilphCo_2F..11F` 共 96 条引用里的一多半） | 会碰到（可选） | 大 | `SilphCo_*/scripts.inc` |
| 12 | 岩山隧道/无人发电厂/海鸥洞窟的**地面触发式场内事件**（非道具） | 会碰到 | 各 3~16 条 | `RockTunnel_*`、`CeruleanCave_*` |
| 13 | 训练家粉丝俱乐部、百货楼顶自动售货机链等 | 可选 | 小 | `SaffronCity_PokemonTrainerFanClub` 10 条 |
| 14 | Route 23 的 7 个守卫之外，**联盟大厅的关卡**（`data/scripts/pokemon_league.inc`） | 必经 | 6 条 | `IndigoPlateau_PokemonCenter_1F` |

不可达图（七岛等，643 条引用）本轮**不计入口径**；`GAP` 里的七岛部分此前已在
M287–M291 逐条做过，分类器不认形状，属已知低估。

---

## 3. 本刀子集（7 条，逐条 decomp 依据 + 实现点 + 测试）

### 3.1 Route 23 的徽章检查站链（★1）

**原作结构**（`data/scripts/route23.inc`）：

- 每个哨卡 = 一个守卫对象 + 一排坐标触发器，触发器只在
  `VarGet(VAR_MAP_SCENE_ROUTE23) == 该触发器的 index` 时运行
  （`TryRunCoordEventScript`，`field_control_avatar.c:1025-1042`）。
- index 是**前一档的编号**：Cascade 触发器 index=1、Thunder=2、…、Earth=7。
  于是链路自洽：Route 22 闸口守卫（`VAR_TEMP_1=1`，BOULDER）认出徽章后
  `copyvar VAR_MAP_SCENE_ROUTE23, VAR_TEMP_1` 写 1 → Route 23 的 Cascade 触发器解锁。
- 守卫本体（`Route23_EventScript_BadgeGuard:46-58`）先用
  `goto_if_ge VAR_MAP_SCENE_ROUTE23, VAR_TEMP_1` 走"已经认得"的短路径，
  否则按档查 `FLAG_BADGE0N_GET`（`:60-103`）；缺徽章的台词是
  `Text_OnlyPassWithBadgeDontHaveYet`（`data/text/route23.inc`），
  坐标触发器的版本还会把玩家推下一格（`Route23_Movement_WalkDown`，`:189`）。

**本仓库此前**：Route 22 北闸口按"集齐 7 枚"硬拦（`gate_refusal`），
Route 23 的 42 个触发器**一个都没消费**（`coord_events` 一直是 `serde_json::Value`）；
即"拿着 1 枚徽章"和"拿着 7 枚"走同一套判定，且文本是自己写的。

**本刀**：

- `firered-data/src/events.rs`：`coord_events` 从 `Vec<serde_json::Value>`
  变成有类型 `CoordEvent { kind, x, y, elevation, var, var_value, script }` +
  `MapEvents::coord_at(x, y)`——全库 228 条坐标事件的字段是一致的（实测）。
- `game.rs:badge_guard_tier`：按脚本名的后缀（`<X>BadgeGuard{,Trigger}`）
  解析档位；`route23_scene()` 读"已认到第几档"；`badge_guard_talk`（NPC 对话）
  与 `badge_guard_trigger`（踩格）共用同一套判定。
- `on_arrive` 里接线：`armed = 事件 index == 已认档位 == 本档 - 1`，
  认徽章或推回（`push_player_back`，与既有"水手拦船梯"同款）。
- `gate_refusal` 里 **删掉** Route 22 北闸口那条 7 枚硬拦（原作那扇门不设卡，
  卡的是 (7,2) 的触发器）；Viridian City 道馆门的条件保留。

### 3.2 Oak 的 5 个助手（★2、★7）

| 地点 | 要求 | 给 | decomp |
|---|---|---|---|
| Route 2 东楼 | 图鉴 10 种（`REQUIRED_SEEN_MONS`） | **HM05**（`FLAG_GOT_HM05`） | `Route2_EastBuilding/scripts.inc:1,6-26` |
| Route 10 宝可梦中心 | 20 种（`REQUIRED_OWNED_MONS`） | EVERSTONE | `Route10_PokemonCenter_1F/scripts.inc:1,32-52` |
| Route 11 东门 2F | 30 种（`REQUIRED_CAUGHT_MONS`） | ITEMFINDER（`FLAG_GOT_ITEMFINDER`） | `Route11_EastEntrance_2F/scripts.inc:1,56-76` |
| Route 16 北门 2F | 40 种 | AMULET COIN | `Route16_NorthEntrance_2F/scripts.inc:1,22-42` |
| Route 15 西门 2F | 50 种 | EXP. SHARE | `Route15_WestEntrance_2F/scripts.inc:1,22-42` |

问句直接用**资产里那条 `text`**（原作第一条 `msgbox`，带
`{STR_VAR_1}`/`{STR_VAR_2}` 占位符，按 decomp 的 `bufferstdstring` 语义替换），
答 YES 后按 `GetPokedexCount` 比 `dex_caught.len()`：够了给道具 + 置旗，
不够走 `Aide_EventScript_HaventCaughtEnough`（`data/scripts/aide.inc:1-4`，
文本 `data/text/aide.inc:1-6`）；重访读 EXPLAIN 文本。

**HM05 是死道具**：全库（`crates/**`）此前没有 `HM05` 字样，而 `items.json` 里
`HM05.teach = FLASH`——所以**所有需要闪光的洞穴（岩山隧道 1F/B1F）此前永远是黑的**。
本刀把它接上，并在测试里走完"助手给 → `apply_item_to_pokemon` 教 FLASH → 岩山隧道点亮"。

枯叶市的助手（★7）是链条的引子：原作 `VermilionCity_OnTransition:23-27`
在 `FLAG_TALKED_TO_OAKS_AIDE_IN_VERMILION` 置位后隐藏他，
`VermilionCity_Gym/scripts.inc:216,225` 在击败马志士后 `clearflag FLAG_HIDE_VERMILION_CITY_OAKS_AIDE`
（即他**只在大徽章之后出现**）。三条都落地。

### 3.3 Brock 的奖励 TM（★3）

`PewterCity_Gym_EventScript_GiveTM39:23-32` 给的是 **TM39**（`giveitem_msg … ITEM_TM39`），
本仓库此前发 **TM01**（`LEADER_TMS` 表写错，审计 §5 已记）。
同时补上原作的两句台词（`…_Text_TakeThisWithYou:34` 的
"Wait! Take this with you." 与 `…_Text_ReceivedTM39FromBrock:40` 的
"{PLAYER} received TM39\nfrom BROCK."），并把发放从"浮动 notice"改成**对话框**——
原本 notice 会被紧随其后的"Defeated X!"覆盖（所以旧写法在屏幕上根本看不见）。
其余七馆的 TM 编号本来就对（TM03/34/19/06/04/38），本轮只补了领取台词的位置。

### 3.4 月见山化石二选一（★4）

`MtMoon_B2F_EventScript_DomeFossil:53-76` / `…HelixFossil:84-107`：先
`msgbox … MSGBOX_YESNO`，YES 后 `removeobject` 自己、
`giveitem_msg`（KEY ITEM 音）、**MIGUEL 走到另一块化石前
`removeobject LOCALID_<另一块>`** + "All right. Then this fossil is mine!"，
再 `setflag FLAG_GOT_DOME_FOSSIL` / `FLAG_GOT_HELIX_FOSSIL` + `FLAG_GOT_FOSSIL_FROM_MT_MOON`；
NO 走 `…_DontTakeFossil:108-110`（`release; end`，两块都留在原地）。

**本仓库此前**：两块化石带 `item` 字段 → 走通用道具球分支，**两块都能拿**。
本刀在通用拾取之前插专项分支（YES/NO → 拿一块、另一块随 MIGUEL 退场、
两块都记进 `picked_items` 保证重进不复活）。

### 3.5 八座道馆的雕像（★5）

`…_EventScript_GymStatue` 一律 `goto_if_set FLAG_BADGE0N_GET, …GymStatuePostVictory`，
胜利版台词是 `…_Text_GymStatuePlayerWon`。本仓库此前只读资产里的第一条 `text`
（`…_Text_GymStatue`，末尾是 `{RIVAL}`），**少了玩家自己**。八馆的
PostVictory 台词都进了 `GYM_STATUES` 表（`{RIVAL}, {PLAYER}` 按 `with_names` 展开），
Viridian 那对额外体现"LEADER: ?" → "LEADER: GIOVANNI"。行号：

```
PewterCity_Gym 72-83   CeruleanCity_Gym 60-71   VermilionCity_Gym 278-289
CeladonCity_Gym 74-85  FuchsiaCity_Gym 80-91    SaffronCity_Gym 86-97
CinnabarIsland_Gym 185-196   ViridianCity_Gym 95-106
```

### 3.6 深灰博物馆门票（★6）

`PewterCity_Museum_1F/scripts.inc`：三个入口触发器（`:34-56`，坐标 (12..14,5)）
→ `EntranceTrigger:58-70` 开钱箱问 "It's ¥50 for a child's ticket." →
`TryPayForTicket:71-87` 做 `checkmoney 50`：够则 `removemoney 50` + "Right, ¥50!\nThank you!"
+ `setvar VAR_MAP_SCENE_PEWTER_CITY_MUSEUM_1F, 1`（此后触发器不再响）；
不够走 `NotEnoughMoney:103-111`，或 NO 走 `Text_ComeAgain`——
两条都 `applymovement LOCALID_PLAYER, …Movement_ForcePlayerExit`（推下一格）。

### 3.7 顺手补的偏差

- `LEADER_TMS` 的领取文本位置（见 §3.3）。
- 华蓝道馆的既有测试因新的领取对话框改了收尾（先关框再出门）——不是放宽断言，
  而是原作本来就会弹这个框。

---

## 4. 测试映射（7 条新测试 + 1 条改写，全部"撤销实现即 FAIL"）

| 测试（`game.rs`） | 观测 | 撤销后 |
|---|---|---|
| `brock_awards_tm39` | 打倒 Brock 后 `TM39 == 1`、`TM01 == 0`、旗标 `TM39`、对话框含 "Take this with you." + "RED received TM39\nfrom BROCK." | FAILED |
| `mt_moon_fossil_is_one_of_two` | YES 给 DOME FOSSIL、**两块对象都退场**、`FLAG_GOT_DOME_FOSSIL`+`got_fossil_from_mt_moon`；存读档后仍无化石；NO 时两块都还在 | FAILED |
| `gym_statue_lists_winners_after_the_badge` | 胜利前板子无玩家名；胜利后 "WINNING TRAINERS:\nBLUE, RED"；Viridian 从 "LEADER: ?" 变 "LEADER: GIOVANNI" | FAILED |
| `oaks_aides_hand_over_dex_rewards` | 5 个助手：数量不够 → "You need N kinds"；够了 → 道具 + 旗标；重访只读 EXPLAIN；HM05 能教 FLASH 且点亮岩山隧道 | FAILED |
| `pewter_museum_ticket_gate` | YES 扣 ¥50 + 置票旗标 + "Right, ¥50!"；钱不够不扣钱且被推回 (13,6)；NO 走 "Come again!" 并被推回 | FAILED |
| `vermilion_oaks_aide_points_at_route2` | 马志士之前地图上没有该 NPC；之后出现、对话置 `FLAG_TALKED_TO_OAKS_AIDE_IN_VERMILION` 并含 "ROUTE 2"、再进图已消失 | FAILED |
| `badge_gates_lock_and_open`（改写） | 闸口 (7,2)：无徽章 → 推回 (7,3) + "BOULDER BADGE"；有 → 认徽章 + "Oh! That is the BOULDER BADGE!" + 放行到 Route 23；守卫对话同判定；Viridian 道馆门保留 7 枚门 | FAILED |
| `route23_badge_checkpoints_chain` | Cascade 触发器：无徽章 → 推回 + "CASCADE BADGE"；有 → 置 `route23_recognized_2`；**未解锁的档静默**（Thunder 触发器在只认到 1 档时不响）；守卫对话同判定 | FAILED |

**撤销实验**（把每条的判据改成"永远不生效 / 改回旧行为"，只跑对应测试）：

```
brock-tm39 (TM39→TM01)          -> FAILED
fossil-choice (分支恒 None)      -> FAILED
gym-statue (恒 false)            -> FAILED
oaks-aides (恒 false)            -> FAILED
museum-ticket (恒 false)         -> FAILED
vermilion-aide (恒 false)        -> FAILED
route23-chain (trigger 直接 return) -> FAILED
route22-guard-talk (tier 1 短路)    -> FAILED
```

`until_choice` 的按键上限从 16 抬到 48：Oak 助手的问句有 6 页、每页要两下 A，
16 下不够（这是测试脚手架的容量问题，不是实现问题）。

**Route 23 的哨卡是真的卡口**（顺带的碰撞复核）：把 Route23 的 43 个触发器格全部
当作墙，用本仓库同一套碰撞位做 BFS，从入口 (8,153) 到 Victory Road 门 (5,29)
与地图北缘 (10,0) **都到不了**——即每一档都必须踩到触发器行，不存在从 x 两侧绕过去的缝。

**内容回归的 `league-endgame-ladder` 也跟着改了一处**（不是放宽断言）：闸口 (7,2)
现在会走原作那套"认徽章"的消息框，驱动器必须先 `interact()` 读完才能继续走门；
顺手在那里断言框里含 "BOULDER BADGE"——即这条电池现在也顺带守住 §3.1 的行为。

---

## 5. 测试与电池

| | 数 |
|---|---:|
| `cargo test -p firered-app` | **703 passed / 0 failed**（696 + 7） |
| `cargo test -p firered-app --features audio` | **708 passed / 0 failed** |
| `cargo test -p firered-data` | **199 passed / 0 failed** |
| 内容回归 `content_regression.py --output /tmp/m519-content` | **13/13 pass**（`league-endgame-ladder` 见 §4 末的驱动器改动） |
| playthrough `playthrough_frlg.py --output /tmp/m519-play` | **m01–m05 全到**（"reached": m01..m05） |
| visual oracle `visual_oracle.py --output /tmp/m519-vo` | **18 场景全 pass**（17 个 0px；`summary_flip` 最差 26px = 0.0677%），校准 **3/3**（ROM 自比 0 / 本仓库自比 0 / 注入 8×8 检出 64px）——本轮只动剧情派发与文本，**无漂移** |

---

## 6. 剩余差距（下一刀候选）

1. **触发器还没通网**：`coord_events` 现在有类型、也接了 Route 23 一支，但
   161 条可达触发器里仍有 **118 条**没人消费（Route 22/华蓝/希鲁夫的对手伏击、
   宝可梦塔各层、岩山隧道、Route 16/18 的关卡）。下一刀可以是"触发器的通用派发 +
   `setvar`/`VAR_TEMP_*` 最小变量层"，把伏击类一次做掉。
2. **`text_fallback` 里 57 条按旗标改台词**（徽章/事件后 NPC 换词）。这是"最便宜的一大块"：
   数据已经在资产里（`goto_if_set` 的第二条 `msgbox`），需要的是"第二条文本"的抽取通道。
3. **道馆机关**只剩水晶洞窟（`SeafoamIslands` 的冰面）与金黄道馆的传送垫复检。
4. **金银游戏中心老虎机**（24 条引用）与**训练家粉丝俱乐部**（10 条）仍是纯壳。
5. **希鲁夫公司**各层共 96 条引用里的一多半（职员换位、传送垫、钥匙卡门的后续）。
6. 分类器的盲区本身也待修：把"前缀/后缀剥离式"实现自动认出来，否则每次都要手工加 `shape()`。
