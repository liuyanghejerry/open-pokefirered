# M1059 —— m26 跑绿：常磐道馆（开门条件 + 旋转箭头机关）→ GIOVANNI → 大地徽章（第 8 枚）

日期：2026-10-02。仓库 HEAD `e58e0a27`（M1057 之后）。作业单：M1059 —— 把连续游玩
从 m25 推到 m26（常磐道馆 → GIOVANNI → 第 8 枚徽章），顺手量清"馆门条件 + 旋转箭头 +
八枚徽章后的世界状态 + 23 号道路徽章关卡判据"。

**状态：绿（26/26）** —— 路线与机制见 §1，改动见 §2，量到的机制见 §3，端口 vs 原作见 §4，
实机数字见 §5，抓档对拍见 §6，门控见 §7，遗留见 §8。

## 1. 路线与机制

### 1.1 回常磐：陆路（Route 21 北）是唯一的路，红莲**没有**到常磐的船

* **红莲没有船**：`CinnabarIsland` 的港口对象 `LOCALID_CINNABAR_SEAGALLOP`（(23,7)）
  只被 BILL 的一岛船戏用（`CinnabarIsland_EventScript_SailToOneIsland` 里
  `setvar VAR_0x8006, SEAGALLOP_ONE_ISLAND`）——**这艘船唯一的目的地是一岛**，没有
  去常磐/枯叶的航线（作业单里"原作在红莲镇有船到常磐？"的答案是**没有**）。
* **陆路就是 Route 21**：红莲的 `map.json` 只连 `Route21_South`（up，offset 0）和
  `Route20`（right）。北边的水道（Cinnabar 的 (2..4, 0..4) 与 Route21_South 的
  (2..4, 49) 对齐）骑上去之后 Route 21 South 50 行 → North 50 行 → Pallet Town 的
  南湾 (7..10,17..19)，再 Pallet 的草地 (12,2) → Route 1 → 常磐 (23,39)。
* **BILL 的过场躲不掉**：BLAINE 的胜利脚本留下 `VAR_MAP_SCENE_CINNABAR_ISLAND = 1`
  且清掉 `FLAG_HIDE_CINNABAR_BILL`，岛的 `MAP_SCRIPT_ON_FRAME_TABLE` 行
  (`CinnabarIsland_OnFrame` 的 `VAR_MAP_SCENE_CINNABAR_ISLAND == 1` →
  `…_BillScene`) 在玩家**回到岛上那一帧**就 lockall 接管（scripts.inc:15-16, :44-51）。
  腿走的是 **NO** 分支（"What, are you too busy?" → BILL 走进宝可梦中心 →
  `VAR_MAP_SCENE_CINNABAR_ISLAND = 2` + `FLAG_HIDE_CINNABAR_POKECENTER_BILL` 清掉），
  因为船只有一个目的地（见上），而大地徽章才是这一步的事。
* **驱动器的一个坑**（本片踩到的，已修）：`step_off_warp()` 会用 `interact()` 把挡在
  路上的对话框点掉 —— 道馆门那一格 (20,4) 正好是场戏的起点，于是它把 BILL 的整段
  过场**按着 A 点完**，而那页 `MSGBOX_YESNO` 的光标默认在 **YES**，整段戏就"自己"
  答应了去一岛（那一趟真的开了船、落在 `OneIsland_PokemonCenter_1F`）。
  `cinnabar_gym_leave` 因此加了 `unseen=True`（出馆后**不**替玩家踩瓦片、直接把状态
  交回调用者），m26 用它、m25 的旧调用一个字没动。

### 1.2 常磐道馆的开门条件：**徽章 2..7**（不查徽章 1）

原作判据（`data/maps/ViridianCity/scripts.inc`）：

* 门在 **`ViridianCity` 的 (36,10)**（metatile 347，behavior `MB_WARP_DOOR`），
  门前一格 **(36,11)** 是 coord 事件、`var: VAR_MAP_SCENE_VIRIDIAN_CITY_GYM_DOOR == 0`
  → `ViridianCity_EventScript_GymDoorLocked`（台词 + 把玩家赶下台阶）。
* 那个 var 由地图的 `OnTransition` 行武装（`:10`）：`VAR_MAP_SCENE_VIRIDIAN_CITY_GYM_DOOR == 0`
  → `ViridianCity_EventScript_TryUnlockGym`，它逐个查
  **`FLAG_BADGE02_GET`..`FLAG_BADGE07_GET`**（`:29-37`），六枚齐 → `setvar …, 1`。
  **`FLAG_BADGE01_GET` 不在名单里** —— 关东唯一一处"不查 Boulder 徽章"的徽章门
  （正常流程里徽章 1 是去 3 号路的必经，所以两种读法在可达存档上等价）。

m26 进馆时七枚齐（1..7），门是开的：腿只把"六枚（不查 1）"这条数据事实钉进单测，
真腿上不战而进。

### 1.3 馆内：ArrowPad（旋转箭头）+ 八位馆员 + 一个"必须打"的门卫

旋转箭头就是火箭队地下室那族 metatile（`MB_SPIN_RIGHT/LEFT/UP/DOWN` 0x54..0x57 与
`MB_STOP_SPINNING` 0x58），`data/layouts/ViridianCity_Gym/map.bin` 里逐格量出的分布
（坐标 × 行为，x=0..19 / y=0..23）：

| 行为 | 格 |
|---|---|
| `MB_SPIN_LEFT` (0x55) | (19,2)、(13,21)、(13,22) |
| `MB_SPIN_RIGHT` (0x54) | (11,3)、(5,17)、(4,18) |
| `MB_SPIN_UP` (0x56) | (0,20)、(1,20)、(19,14) |
| `MB_SPIN_DOWN` (0x57) | (18,3)、(4,10)、(16,13) |
| `MB_STOP_SPINNING` (0x58) | (11,2)、(17,3)、(19,3)、(0,11)、(1,13)、(18,14)、(16,15)、(4,17)、(13,17)、(13,18)、(5,21)、(1,22) |
| `MB_SOUTH_ARROW_WARP` (0x65) | (17,22)（出口那一格：站在上面按南 = 出馆） |
| `MB_SIGNPOST` (0x84) | (15,20)、(19,20)（两块馆主雕像牌） |

（逐格表以 `assets/maps/ViridianCity_Gym/map.bin` + `attributes_{primary,secondary}.bin`
为准，这两份文件与只读原作 `pokefirered/data/layouts/ViridianCity_Gym/`、
`data/tilesets/secondary/viridian_gym/` **逐字节相同**（`cmp` 过）；`cmp` 也确认了
这张图不是解包偏差。）

**房间的连接**（碰撞来自 map.bin 的 0x0C00 位，端口读的是同一条规则）：

* 入口行 y=21/22 → 右侧墙内线 x=17 上行到 y=15 → 右中房 → 中房 (13,10)…
* 上到 y=7 行只有 **x=15/16** 这条缝（`(15,7)/(16,7)` 在 WARREN 的视线里，他
  面右、视野 3，(14..16,7) 都是他的眼睛）→ 西行到 **x=10 竖井**的脚 (10,7)。
* **x=10 竖井 (10,2)..(10,7) 是通往馆主那一半的唯一路**，而 **(10,2) 站着
  BLACK BELT TAKASHI**（面下、视野 3 ⇒ (10,3)..(10,5) 是他的眼睛）。
  触发他的视线他会**走到玩家旁边**（`TrainerApproachPlayer(approachDistance-1)`，
  src/trainer_see.c:246-253；`TrainerSeeFunc_PrepareToEngage` 的
  `OverrideTemplateCoordsForObjectEvent` 把他钉在原地，:2628-2638）——
  他在 (10,4) 把竖井堵死，**但他原来那格 (10,2) 空出来了**。
* 于是"绕"的走法是：退回入口 → 右侧的 (19,14) `MB_SPIN_UP` 上到 (19,3)
  （它的 stop 格是 (19,3)，说明设计者就是让这趟滑到那里）→ 走 (19,2) 的
  `MB_SPIN_LEFT`（stop 格 (11,2)）→ **沿 row 2 往西穿过已经空掉的 (10,2)** →
  x=7 竖井下行 (7,3)..(7,6) → row 6 西行 → (1,6) 北上 (1,3) → 站上 (2,3)
  面北 = GIOVANNI 的门口。
* 这一路上只有两场必打的战斗：**WARREN**（(13,7) 面右，视野盖住 row 7 的 x=14..16，
  是唯一那条缝）和 **TAKASHI**（x=10 竖井）；其余六位（JASON (10,10) 面下、
  YUJI (12,10) 面下、ATSUSHI (11,14) 面上、SAMUEL (6,8) 面下、KIYO (3,11) 面左、
  COLE (2,21) 面右）的视线都不在腿上（腿走 x=13 的竖线上中房，绕开 x=10/x=12 两条）。

### 1.4 两笔资源账

* **补给在红莲买**：常磐的货架是**开局那排**（POKé BALL / POTION / ANTIDOTE /
  PARALYZE HEAL，`ViridianCity_Mart_Items` scripts.inc:65-70），POTION 只回 20 HP；
  第八枚徽章那五只地面系（RHYHORN 45/50 的 ROCK BLAST 对 CHARIZARD 是 4 倍）要的是
  **HYPER POTION**（回 200，¥1200）——所以腿在离开红莲前把岛上货架的 HYPER POTION
  买到 5 瓶（¥6000），到常磐只补 3 瓶 POTION + 1 瓶 ANTIDOTE（"采买"那一半）。
* **Giovanni 的队伍**（`data/trainers`）：RHYHORN 45 / DUGTRIO 42 / NIDOQUEEN 44 /
  NIDOKING 45 / RHYHORN 50，道具 HYPER POTION ×2 + FULL HEAL ×1；CHARIZARD 55 的
  答案是 METAL CLAW（钢 2 倍打岩石），钻地用 CUT/SCRATCH，两只 NIDO 用 CUT。
  腿的战法就是 `road_battle(lead_only=True, floor=0.65)` + 包里那 5 瓶 HYPER POTION。

## 2. 改动

| # | 文件:位置 | 改动 | 理由 |
|---|---|---|---|
| 1 | `scripts/playthrough_frlg.py`（`cinnabar_gym_leave` 新参数 `unseen=False`） | 出馆后**不** `step_off_warp`，把落点原样交给调用者 | §1.1 的坑：旧调用默认值不变（m25 的腿码一字未动） |
| 2 | 同上（新常量 `VIRIDIAN_*` / `ROUTE21_*` / `PALLET_*` / `ROUTE1_NORTH` / `GIOVANNI*`） | 本片路线与地标 | 表是单一真源 |
| 3 | 同上（新 helper `bill_island_scene`） | BILL 的一岛戏：按 NO（`dchoice_cursor` 行 1），并断言断在 decline 分支（`too busy`）+ 岛还在这张图上 + `FLAG_HIDE_CINNABAR_POKECENTER_BILL` 已清 | §1.1；把 YES 分支走错变成**当场报错**而不是开船出去 |
| 4 | 同上（`route21_cross` / `pallet_to_viridian`） | 海路（红莲北水道 → Route 21 两段 → Pallet 南湾）+ 陆路（Pallet 草地 → Route 1 → 常磐），都走 `water=True, elev_aware=True` 的闭环节拍 | 本片的路 |
| 5 | 同上（`viridian_center` / `viridian_mart`） | 常磐中心治疗 + 商店购买（POTION/ANTIDOTE），柜台 (2,5) 面北按 A、出门走 (4,6) 垫子 | 子边界 m26a 的"治疗/采买" |
| 6 | 同上（`viridian_gym_enter` / `viridian_lane` / `viridian_takashi` / `viridian_pads` / `viridian_gym_to_giovanni`） | 馆内：敲门 → 中房 → x=10 竖井 → TAKASHI 的视线战 → 退回入口 → 两个 ArrowPad → row 2 穿过空掉的 (10,2) → (2,3)；`beaten` 分支走"他已倒、竖井直接穿过去" | §1.3；两形状都由**当前状态**（`get_flags` 里有没有 TAKASHI）择一 |
| 7 | 同上（`giovanni_battle` / `m26_earth_badge` + `MILESTONES`/`SUB_BOUNDARIES`/`MILESTONE_FNS` + 模块 docstring） | 本片的目标腿与两个子边界 `m26a_viridian` / `m26b_gym` | 表是单一真源 |
| 8 | `crates/firered-app/src/game.rs`（tests） | 新单测 3 条：`viridian_gyms_door_arms_on_the_six_badges_it_asks_for`（门的数据判据 + 真门槛）、`viridian_gyms_black_belt_leaves_his_row_2_seat`（视线把他从 (10,2) 走到 (10,4)）、`viridian_gyms_giovanni_hands_over_the_earth_badge_and_the_tm26`（胜利链：旗标 + TM26 + `VAR_MAP_SCENE_ROUTE22 == 3` + 火箭队隐藏旗标） | 本片量到的三条地图/脚本事实 |
| 9 | `scripts/playthrough-plan.json` | 加一行 `m25_volcano_badge → m26_earth_badge`（15 → 16 段） | 新段自成一刀 |
| 10 | `scripts/playthrough-checkpoints/` | 重抓（**62 档** = 26 里程碑 + 36 子边界，manifest `status: pass`） | 新腿 + 新子边界 |
| 11 | `docs/TEST_REGRESSION.md` / `docs/PROGRESS.md` | m26 行、口径数字、§3 实测段 | 文档跟上表 |

**本片没有动引擎的行为**（§4 的三条偏差都只是记录，腿不改也能走通）。

## 3. 量到了什么

### 3.1 馆门条件（§1.2）

* 判据是**六枚：BADGE02..BADGE07**（`FLAG_BADGE01_GET` 不在名单里）。
* 端口是**两层**：地图脚本自己的 `ViridianCity_EventScript_TryUnlockGym`（数据驱动、
  `assets/scripts/map_scripts.json` 里 `runnable: true`）在 OnTransition 上把
  `VAR_MAP_SCENE_VIRIDIAN_CITY_GYM_DOOR` 推成 1；另有一层**手写的 `gate_refusal`**
  （`game.rs:27668` 附近）数 `LEADER_*`（除 GIOVANNI）并要求 **7** 位。
  两者在可达存档上一致（徽章 1 是去 3 号路的必经），差在"只有徽章 2..7"的不可达相位：
  数据层说开、手写层说锁（单测把**数据层**的判据钉住，手写层的差异见 §4.3）。
* 门槛本身：七枚齐时 (36,11) 的 coord 行不被武装（var 已是 1），玩家从 (36,11)
  面北按上 → `MB_WARP_DOOR` 的进门规则直接把人送进馆。

### 3.2 旋转箭头的逐格行为

* **数据**：`MB_SPIN_*` 0x54..0x57 + `MB_STOP_SPINNING` 0x58（§1.3 的表），
  与 `pokefirered/data/tilesets/secondary/viridian_gym/metatile_attributes.bin`
  逐字节相同；出口那格 (17,22) 是 `MB_SOUTH_ARROW_WARP` 0x65。
* **原作规则**（`src/field_player_avatar.c`）：
  * 站上箭头格 → `TryDoMetatileBehaviorForcedMovement` (:250-273) 把
    `gPlayerAvatar.lastSpinTile = behavior` 并跑 `ForcedMovement_Spin*`；
  * 之后每一步**走完**时 `TryUpdatePlayerSpinDirection` (:201-222) 看
    `lastSpinTile`：落在 `MB_STOP_SPINNING` 上才停，落在别的格上就**继续推**，
    落在箭头格上就换成那格的方向 —— 也就是说原作的滑行**跨过普通地板**，
    一路到 stop 格或被挡住为止；
  * 速度是 `MOVE_SPEED_FAST_1`（8 帧一格，`InitSpin` event_object_movement.c:7748）。
* **端口现状**：`game.rs` 的 `spin_direction` + `on_arrive` 只对**落点那一格**的
  behavior 设 `current_push`（:31756-31771），所以**一格箭头只推一格**，落在普通
  地板上就断了（现有单测 `spin_arrows_push_the_player_along_the_chain` 把这条
  行为写死了："(11,21) is plain floor: the chain ends there"）。
  本片实测：站在 (19,15) 按上 → 落到 (19,14) 后被推**一格**到 (19,13) 就停
  （原作会一路到 (19,3)）；(13,21) 的 spin-left 也只推到 (12,21)。
  **这是真偏差**，见 §4.1 —— 但它不挡路：箭头少推的那几格，闭环节拍自己走过去。

### 3.3 八枚徽章后的世界状态 & 23 号道路的徽章关卡判据

* **胜利链**（`ViridianCity_Gym_EventScript_DefeatedGiovanni` → `goto …GiveTM26`）：
  `FLAG_HIDE_MISC_KANTO_ROCKETS`、`FLAG_DEFEATED_LEADER_GIOVANNI`、
  `FLAG_BADGE08_GET`、`setvar VAR_MAP_SCENE_ROUTE22, 3`、`set_gym_trainers 8`
  （`settrainerflag` 八位馆员），然后徽章讲解 + `giveitem TM26` +
  `FLAG_GOT_TM26_FROM_GIOVANNI` + TM26 说明。真腿上全部落地（§5.1）。
* **馆外 NPC 的分支**：`ViridianCity_EventScript_OldMan` 在
  `VAR_MAP_SCENE_VIRIDIAN_CITY_GYM_DOOR == 1` 时说
  "VIRIDIAN GYM's LEADER returned!"（`story_text.rs:1322` 的 `Cond::VarEq`），
  门口不再是"锁着"那幕；`Route22` 的 `VAR_MAP_SCENE_ROUTE22 = 3` 是 22 号路
  晚场对手的武装（m27 的路）。
* **23 号道路（`Route23`）的徽章关卡**（`data/maps/Route23/map.json` +
  `data/scripts/route23.inc`）：七位 POLICEMAN 站在 y=149/140/123/112/94/61/35，
  每人身后一串 coord 行 `VAR_MAP_SCENE_ROUTE23 == N-1`（N 是本关档位），
  走到行上就跑 `Route23_EventScript_<X>BadgeGuardTrigger`：先
  `applymovement` 让守卫转身，再进共享的 `Route23_EventScript_BadgeGuard` ——
  `goto_if_ge VAR_MAP_SCENE_ROUTE23, VAR_TEMP_1` 已经认过的直接放行，否则
  `switch VAR_TEMP_1` 查 **`FLAG_BADGE0N_GET`**：有 → `RecognizeBadge`
  （"Oh! That is the …BADGE!" + `copyvar VAR_MAP_SCENE_ROUTE23, VAR_TEMP_1`，
  也就是**把进度记成这一档**、下一关的 coord 行随之武装）；没有 →
  `MissingBadge`/`MissingBoulderBadge` + 把人推回去。
  档位顺序：**1 BOULDER（在 `Route22_NorthEntrance`，不在 23 号路上）、
  2 CASCADE、3 THUNDER、4 RAINBOW、5 SOUL、6 MARSH、7 VOLCANO、8 EARTH**。
  所以 m26 拿到大地徽章 = 第 8 档的 `CheckEarthBadge` 会认（`VAR_MAP_SCENE_ROUTE23`
  可以推到 8），而 m27 从 22 号路北门进去要先把 1..8 一档一档走完。

## 4. 端口 vs 原作

### 4.1 旋转箭头的滑行：原作跨地板，端口只推一格（**真偏差，本片只记录**）

* 原作：`TryUpdatePlayerSpinDirection`（field_player_avatar.c:201-222）在
  `lastSpinTile` 是箭头 behavior 时，每步走完都**重新施加**那个方向的强制移动，
  只有落点 behavior 是 `MB_STOP_SPINNING`（0x58）时 `return FALSE` 收手；
  `DoForcedMovement`（:294-315）在被挡住时 `ForcedMovement_None` 清掉强制态。
  也就是说：**滑行会跨过普通地板，直到 stop 格或障碍**。
  佐证：这张图里 (13,21)/(13,22) 的 spin-left 与 (5,21)/(1,22) 的 stop 格
  隔了 8..12 格地板、(19,2) 的 spin-left 与 (11,2) 的 stop 隔 7 格地板 ——
  如果滑行在"第一格地板"就断，这些 stop 格没有任何意义。
* 端口：`on_arrive` 只读**落点那一格**的 behavior 设 `current_push`
  （`game.rs:31756-31771`），所以一格箭头 = 一格位移；`mb_spin` 的既有单测
  （`spin_arrows_push_the_player_along_the_chain`，:64183 附近）把"落在普通地板
  就断链"当成原作写了进去，注释也这么写。
* **为什么不改**：腿能走通（箭头少推的格，闭环节拍走；实机与抓档都绿），
  按作业单的边界"只有不改就走不下去的才改"，本片只记。
* **将来要改的话动哪里**：加一个 `last_spin_behavior` 字段（落在箭头格时写入），
  `on_arrive` 在 `MB_STOP_SPINNING` 之外的落点继续用 `last_spin_behavior`，
  并把那条单测的期望改成"一路到 (5,21)/(11,2)"。参考实现就是上面那两段 ROM 代码。

### 4.2 馆员"走到玩家旁边"这一步之后的落脚点：端口**不**跨地图加载保存

* 原作：`OverrideTemplateCoordsForObjectEvent`（event_object_movement.c:2628-2638）
  把对象的新坐标写回 `gSaveBlock1Ptr->objectEventTemplates` —— 这是存档的一部分，
  所以打赢 TAKASHI 之后**读档/重进地图他仍在 (10,4)**，(10,2) 永久空出来。
* 端口：NPC 的落点只在内存里，`save.json` 不带对象坐标（检查点字段清单里没有），
  重进地图按 map.json 的模板重生 ⇒ **他回到 (10,2)**（打完了不会再触发视线战）。
  本片实测：同一次会话里他停在 (10,4)（腿的 `beaten` 分支也是为此写的）；
  一旦重新载入（白屏回中心、或另一条腿从检查点起跑），他站回 (10,2)，此时
  **x=10 竖井反而通了**（他在 (10,2)、竖井 (10,3)..(10,7) 全空），
  所以两条相位都能到 GIOVANNI —— 腿的两个形状就是照这两条相位写的。
* 影响：本条不改也不挡路（两条相位都通），但"读档后馆员回原位"是**与原作不同的
  世界状态**，m27 及以后若有"打完再进馆"的相位要注意。

### 4.3 馆门：数据层与手写层各一套（都不挡路）

* 数据层（原作脚本）：`TryUnlockGym` 要 **BADGE02..07**（六枚，不查 01）。
* 手写层（`game.rs:27668` 的 `gate_refusal`）：数 `LEADER_*`（除 GIOVANNI）
  要 **7** 位，台词也是手写的一句（"The gym is locked! Defeat the other seven
  leaders first."，原作是 `ViridianCity_Text_GymDoorsAreLocked` 那一套）。
* 差异只在**不可达相位**（只有徽章 2..7、没有 1）上可见：数据层的 var 是 1（门该开），
  手写层仍拒绝。正常流程里徽章 1 是去 3/4 号路的必经，两者在所有可达存档上一致。
  单测钉的是**数据层**的判据（`viridian_gyms_door_arms_on_the_six_badges_it_asks_for`）。

### 4.4 红莲道馆门的三处小差（M1057 记的，本片沿用）

见 `docs/regression-m1057/notes.md` §4.3（锁的判据、台词、推开动作），本片没动。

## 5. 实机数字

（见 §5.1 单腿 / §5.2 线性抓档 / §5.3 并行 / §5.4 子边界续跑）

### 5.1 单腿（`--from m25_volcano_badge --until m26_earth_badge`）

| 趟 | 结果 | 墙钟 | 战斗 | 白屏 | 收尾 |
|---|---|---|---|---|---|
| leg1 | PASS | 33.6 s | 11 | 0 | `ViridianCity_Gym (2,3)`、money 8756、`TM26×1`、trainers 139、CHARIZARD 57 |

（腿内节点：BILL 戏 11 框 / 拒绝 → 红莲中心 + 5 瓶 HYPER POTION（money 8340 → 1440）
→ 冲浪北上 → Route 21 两段 → Pallet → 1 号路 → 常磐（治疗 + 3 瓶 POTION + 1 ANTIDOTE，
money 1440）→ 进馆 → 打 WARREN、TAKASHI → 两个 ArrowPad + row 2 → (2,3) → GIOVANNI。
流程里 money 8756 = 1440 + 这几场战斗的奖金。）

### 5.2 线性抓档（权威门，`--checkpoints scripts/playthrough-checkpoints`）

- **26/26 里程碑**、**594 战 / 23 白屏**、**2379.2 s（39 分 39 秒）**、**62 档**
  （26 里程碑 + 36 子边界）、manifest `status: pass`、`reached` 列表含 m01..m26。
- m26 这一段自己耗时 **35.8 s**（2343.4 → 2379.2）：`m26a_viridian` 12.6 s →
  `m26b_gym` 8.9 s → `m26_earth_badge` 14.3 s。

### 5.3 并行门（`--jobs 8 --budget 240 --plan scripts/playthrough-plan.json`）

- **26/26**、628 战 / 16 白屏、**最慢段 267.5 s**（段合计 2059.3 s）、墙钟 268.4 s、exit 0。
- 新段 `seg16_m26_earth_badge`（`m25_volcano_badge → m26_earth_badge`）：**PASS 33.7 s /
  11 战 / 0 白屏**。
- 计划表只加了这一行（15 → 16 段）。

### 5.4 子边界的续跑检查（计划表没用到的两条路）

| 段 | 结果 | 数字 |
|---|---|---|
| `--from m26a_viridian --until m26b_gym` | PASS | 10.9 s / 3 战 / 0 白屏（从常磐街上重进馆：右线 → 中房 → 竖井 → TAKASHI → 两个垫子 → row 2） |
| `--from m26b_gym --until m26_earth_badge` | PASS | 15.2 s / 1 战 / 0 白屏（从 (2,3) 起：GIOVANNI 一场 + 胜利链） |

## 6. 抓档对拍（与抓前快照逐字段）

抓前的 61 个文件（60 档 + manifest）备在 `/tmp/m1059/ckpt-before/`
（M1057 抓的那一份，引擎 `c5ab8b3f`），抓后 62 档 + manifest：

- **60/60 档逐字节相同**（`json.loads(a) == json.loads(b)`，连 `play_frames` 都没动）；
- 新增 2 档：`m26a_viridian` / `m26b_gym` / `m26_earth_badge`（3 档）；
- 唯一"漂移"是 `manifest.json` 自己的元数据：`battles` 556 → 594、
  `captured_at`、`checkpoint_count` 60 → 62、`capture_output`/`command`/`engine_commit`。
  **没有任何状态字段差异**。

原因：本片动的都是**新代码**（m26 的腿、两个新子边界、一处默认值不变的旧 helper）
与**新单测**；引擎行为一行没改（§4 的三条偏差只是记录），所以前 25 条腿逐字节不动。

## 7. 门控

| 门 | 数字 | 证据 |
|---|---|---|
| app 单测 | **1553 passed / 0 failed / 11 ignored**（M1057 的 1550 + 本片 3 条） | `/tmp/m1059/gates/app_tests.txt` |
| data 单测 | **322 passed / 0 failed** | `/tmp/m1059/gates/data_tests.txt` |
| 内容回归 | **39/39 pass**（76.4 s） | `/tmp/m1059/content/report.json` |
| oracle | **79 场景、严格（`strict_ok: true`）、逐张 pass**；全库残差合计 **2 px**（唯一非零仍是 `battle_transition_trainer` 那 2 px 老账）；注错校准 **`calibration_ok: true`**、**906.1 s** | `/tmp/m1059/oracle/report.json` |
| playthrough 单腿 | m25_volcano_badge → m26_earth_badge **PASS**（33.6 s、11 战、0 白屏） | `/tmp/m1059/leg1/`、`leg1.log` |
| playthrough 并行（**父代理在修后的树上重跑**） | **26/26**、16 段、603 战 / 16 白屏、最慢段 274.6 s、墙钟 340.7 s、exit 0 | `/tmp/m1059/parallel/first-clear-report.json`、`/tmp/m1059/parallel.log` |
| 线性抓档（**父代理修后重抓**） | **26/26**、567 战 / 24 白屏 / 2546.6 s、**63 档**、manifest `status: pass` | `/tmp/m1059/capture2/first-clear-report.json` |
| 子边界续跑 | `m26a_viridian → m26b_gym` PASS 10.9 s；`m26b_gym → m26_earth_badge` PASS 15.2 s | `/tmp/m1059/sub-m26a.log`、`sub-m26b.log` |
| **完整电池（22 阶段，父代理复核跑）** | **全部阶段 PASS、30 分 45 秒、exit 0** —— app 58 s（**1553 passed**）、data 2 s、content 65 s（39/39）、oracle 888 s（79 场景严格）、playthrough 335 s（**26/26**）、`bgm_audit` PASS 0 s、move_anim 四层 4 s、其余全 PASS、`blocking` REPORT | `/tmp/m1059/battery/`、`/tmp/m1059/battery-run.log` |

## 7.1 父代理接手的那一段（本片施工代理在抓档途中被超时终止）

施工代理被终止时，抓档停在 m26 那一格红：`AssertionError: Viridian's own street:
('ViridianCity_PokemonCenter_1F', 7, 4)`。根因是**腿自己的梯级**：GIOVANNI 那一仗在某一次
抓档的骰子下打输了，白屏把玩家送回常磐中心；重试的 `the_road()` 看到地图名以
`ViridianCity` 开头就走了"路已走完"的分支，**但没有先走出中心**，紧跟着的
`require(map == "ViridianCity")`（街上）就红了。修法只一行：那条分支里先 `leave_center(g)`
（同文件既有助手，白屏后醒在中心是它的既有场景），其余一概不动。
修后单腿回归 PASS（34.9 s），重抓 **26/26 / 63 档**（2546.6 s、567 战 / 24 白屏），
与 git 里 M1057 的 60 档逐字段对拍：**60/60 逐字节相同、0 处差异**，只新增
`m26a_viridian` / `m26b_gym` / `m26_earth_badge` 三档。

## 8. 遗留

1. **旋转箭头的跨地板滑行**（§4.1）：端口一格箭头只推一格，原作一路滑到 stop 格。
   本片只记录（腿能走），改动点与参考实现写在那一节。
2. **馆员被"视线引走"后的落脚点不进存档**（§4.2）：读档/重进图他回 (10,2)。
   不进也不挡路（两条相位都能到 GIOVANNI），但与原作的世界状态不同。
3. **馆门的两套判据**（§4.3）：手写 `gate_refusal` 要 7 位 LEADER、数据层要徽章 2..7；
   差异只在不可达相位可见。台词也是手写的。
4. **BILL 的一岛戏只走了 NO 分支**：YES 分支（坐船去一岛、Celio 的陨石/红蓝宝石线）
   不在本片范围；岛上的 `VAR_MAP_SCENE_CINNABAR_ISLAND = 2` 与
   `FLAG_HIDE_CINNABAR_POKECENTER_BILL` 是留给以后的相位。
5. **Route 21 的水面表与馆内其余六位馆员没进内容回归**：本片把它们的判据（§3.3）与
   视线坐标量清了，但没有单独加场景（`--from/--until` 的续跑与抓档已经覆盖到）。
6. m27 的入口状态：玩家停在 `ViridianCity_Gym (2,3)`，八枚徽章 + TM26 在手、
   money 8756、`VAR_MAP_SCENE_ROUTE22 = 3`（22 号路晚场对手的武装）、
   GIOVANNI 已从馆内 `removeobject`（胜利脚本的尾巴）。
