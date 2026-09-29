# M1016 —— playthrough 从 m13 延到 m14：枯叶道馆（LT. SURGE / 第三枚徽章）

日期：2026-09-29。任务书：用户点名的第 3 条（*后半程主要靠分段测试，剧情衔接、资源
消耗与存档状态的连续性仍需验证*）的**第一段** —— 把 `scripts/playthrough_frlg.py`
的连续游玩台从 m13（圣安奴号船长 / 拿到 HM01）往后接一个里程碑：**m14 = 枯叶道馆
（LT. SURGE / 雷之徽章 / TM34）**。

**一句话**：这条腿的主线本身不长（下船 → 补血补药 → 道馆垃圾桶机关 → SURGE），
但连续性上有一处**分段测试测不出**的硬依赖：枯叶市被那道**砍树（CUT）**从中间切开
—— 道馆所在的那半座城（x 8..19、y 25..28 那块"口袋"）除 (19,24) 那棵树外没有任何
入口，所以 m13 的 HM01 必须在 m14 里**真的学掉、真的砍掉**（本片是整条 playthrough
里 CUT 的第一次实地使用）；再加上树的旗标是 `FLAG_TEMP_12`（临时旗标），**每次地图
重载都会长回来** —— 于是"砍树"不是一次性动作，而是**每次进道馆前都要重做的一步**。
断言（14 个里程碑）一条没放宽；驱动侧新增的只有"一个玩家会做的事"（买当地货架上的
药、学秘传机、砍树）。

## 1. 这条腿的分支点与地形

### 1.1 m13 结束时玩家在哪、有什么（`/tmp/m1014/playthrough/first-clear-report.json`）

| | m13 结束的状态 |
|---|---|
| 位置 | `SSAnne_CaptainsOffice` (5,5)（船长室，刚拿到 HM01） |
| 钱 | **8188** |
| 队伍 | CHARMELEON L32（**hp 0** —— 船舱里那场对手战打空了）、ODDISH L20、RATICATE L23、PIDGEY L13 |
| 背包 | `POKE_BALLx2`、`TEACHY_TVx1`、`TM_CASEx1`、`TM39x1`、`DOME_FOSSILx1`、`FAME_CHECKERx1`、`NUGGETx1`、`TM03x1`、`SS_TICKETx1`、`TM28x2`、**`HM01x1`** |
| 旗标 | `FLAG_BADGE01_GET`、`FLAG_BADGE02_GET`、`FLAG_GOT_HM01`、`FLAG_GOT_TM03_FROM_MISTY`、`FLAG_GOT_TM28_FROM_ROCKET`、`FLAG_GOT_TM39_FROM_BROCK`、`FLAG_GOT_SS_TICKET`、`FLAG_HIDE_SS_ANNE_RIVAL`… |
| 图鉴 | 见 40 / 收 6 |

从那里到"枯叶道馆可打"，中间的分支点有四处：

### 1.2 分支点 A：下船（含圣安奴号的离港场景）

船里只有一条路：船长室 (3,7) → 2F 走廊（落点 (30,2)）→ 2F 的楼梯 (2,2) → 1F 走廊
（落点 (3,8)）→ 1F 的舱门 (19,1) → 甲板 `SSAnne_Exterior`（落点 (32,14)）。

关键在**甲板上那一步**：`SSAnne_Exterior_OnFrame`（`data/maps/SSAnne_Exterior/scripts.inc:11-30`）
在 `VAR_MAP_SCENE_VERMILION_CITY == 1` 时锁场、走位、`fadenewbgm MUS_SURF`、
`special DoSSAnneDepartureCutscene`（船体滑出港口）→ `removeobject LOCALID_SS_ANNE`
→ 把玩家 warp 到码头 (23,34)，并把两个变量落成"船已经走了"（`VAR_MAP_SCENE_VERMILION_CITY`
1 → 2、`VAR_VERMILION_CITY_TICKET_CHECK_TRIGGER` → 0）。

**这个场景是 m13 自己"上膛"的**：船长把 HM01 递过来时那句脚本里同时
`setvar VAR_MAP_SCENE_VERMILION_CITY, 1`（`game.rs:77195-77197`），也就是说
**分段测试（只测船舱那段）看不到它，连着跑才看得到**。本片 m14 的第一步就是它。

### 1.3 分支点 B：补给（精灵中心 + 商店）

- **精灵中心 (15,6)**：队伍里 CHARMELEON 是 0 HP（m13 船上那场对手战留下的），
  道馆前必须先治疗 —— 复用了 m13 已有的 `heal_at_center("VermilionCity_PokemonCenter_1F")`。
- **商店 (29,17)**：本片量到一处**原作的货架差**（驱动侧发现）：枯叶商店**不卖
  POTION**，它的货架是 `POKE_BALL / SUPER_POTION / ANTIDOTE / PARALYZE_HEAL /
  AWAKENING / ICE_HEAL / REPEL`（`shop_buy` 的原话：`POTION is not sold here`）。
  所以这条腿带的是 **SUPER_POTION**（700 一颗）而不是前面几条腿的 POTION。
  这是"商店货架按地区推进"的真实行为，不是端口缺口。

### 1.4 分支点 C（本片的关键）：**枯叶市被一棵砍树切开**

驱动第一版（不带 CUT）在城里走道馆时死在
`nav_to(14,26) failed after 400 replans at ('VermilionCity', 19, 23)`。

把它查清（探针 `/tmp/m1016/probe/city_grid.py`，格来自 `get_map` 的实时碰撞）：
枯叶市的地图被墙带（y 22..24）和池塘（y 26..27、x 20..34）切成两半，
**道馆所在的那半座城**是 x 8..19、y 25..28 的一只"口袋"（道馆门 (14,25)、草地、和
外圈的水），它与北边（精灵中心 / 商店 / Route 6 来的那条路）之间**只有一个格子宽
的通道：(19,24)** —— 左边 (18,24) 是墙、右边 (20,24) 是水，而 (19,24) 上站着的
正是 `VermilionCity/map.json` 自己的对象事件 `OBJ_EVENT_GFX_CUT_TREE`
（旗标 `FLAG_TEMP_12`）。

也就是说：**要打 SURGE 必须先砍那棵树**，而砍树要两样东西，恰好都是前面腿攒下的：

| 砍树要什么 | 来自哪一段 |
|---|---|
| HM01（教给一只怪，招式 CUT） | **m13**（圣安奴号船长） |
| 能砍的徽章门槛（CUT 是第 2 枚徽章解禁） | **m10**（华蓝 Misty 的 Cascade Badge） |
| 一只学得会 CUT 的怪 | m14 自己选队伍里的 CHARMELEON / RATICATE（ODDISH、PIDGEY 学不会，见 `assets/tmhm_learnsets.json` 的 51 = HM01） |

这棵树还有一层：它的旗标是 `FLAG_TEMP_12`（**临时**旗标），而
`ClearTempFieldEventData` 在每次地图加载时清掉临时块 —— 所以**离开枯叶市再回来
（比如全灭被送回精灵中心）树就长回来了**。驱动因此把"砍树"放在**每一次 attempt 的
走位里**，不是补给里的一次性动作。

**判据（不是推断）**：探针 `/tmp/m1016/probe/tree_is_the_only_way.py`（输出
`/tmp/m1016/tree_is_the_only_way.txt`）用 `get_map` 的实时格子跑 BFS ——
(29,18) → (14,26)（道馆门口）：

```
树站着（格子把 (19,24) 当可走）：23 步，路径经过 (19,24)
把 (19,24) 加进 blocked：       NO PATH（48x40 的图，只挡了这 1 格）
```

也就是说道馆那半城**只有这一个入口**；而 (19,24) 上站的对象是
`sprite: cut_tree` / `script: EventScript_CutTree`（同一探针的 `npc_at`）。

### 1.5 分支点 D：道馆内部

| 位置 | 是什么 |
|---|---|
| (14,25)（城市） | 道馆门，落在馆内 (5,19) |
| (4,17) | GYM GUY，只有建议台词（`TRAINER_TYPE_NONE`），不用打 |
| (2,11) / (8,13) | ENGINEER BAILY（VOLTORB L21 + MAGNEMITE L21）/ SAILOR DWAYNE（PIKACHU L21 ×2），都是 `sight 3` + `LOOK_AROUND`（朝向会自己转，所以拦不拦得到取决于走位时机） |
| (7,8) | GENTLEMAN TUCKER（PIKACHU L23），`sight 3` + `FACE_LEFT`（盯着 y = 8 那条横排） |
| y 6..7 的 10 格 | **电网**（`METATILE_VermilionGym_Beam_*`）：两把锁都开之前**整排不可走**；开了以后只有 x = 5 两格变成地板（`…_SetBeamsOff` 把 (5,6)/(5,7) 写成 `METATILE_VermilionGym_Floor`），其余照旧不可走 |
| 15 个垃圾桶 | 5×3 网格：第 n 个在 (1 + 2*((n-1) % 5), 10 + 2*((n-1)/5))，是地图自己的 `sign` bg_event（`VermilionCity_Gym_EventScript_TrashCan1..15`） |
| (5,2) | LT. SURGE（`FACE_DOWN`，`TRAINER_TYPE_NONE`），Voltorb L21 / Pikachu L18 / Raichu L24，带 SUPER_POTION + FULL HEAL |

垃圾桶机关的规则（`src/field_specials.c:552-605` 的 `SetVermilionTrashCans`）：
两把锁**同一趟**随机落在两个**网格相邻**的桶里（±1 同行、±5 上下行，**没有绕行**：
5 → 6 那种不出现）；先读到第一把锁的桶会**半开电网**；此后**任何**不是第二把锁的桶
都会把机关**整组重置 + 重新掷点**（`…_EventScript_TrySwitchTwo` → `special
SetVermilionTrashCans`）。所以"猜错一次 = 重扫一遍"是这条腿最贵的一段。

## 2. 驱动改动（每一处 + 理由）

改动只在两个文件：`scripts/playthrough_frlg.py`（腿本身）与 `scripts/frlg.py`
（三个通用件：`item_teaches`、`Game.teach_machine`、以及 §2.2 那条 `use_item_in_battle`
的按键时机）。**m01–m13 一条断言没动**；新增的断言都在 m14 里。

| # | 文件 / 位置 | 改动 | 为什么这是"一个玩家会做的事"（不是放宽断言） |
|---|---|---|---|
| 1 | `scripts/frlg.py:1452` | 新增 `item_teaches(item)`：从 `assets/items.json` 的 `teach` 字段读"这台机器教什么招"（HM01 → CUT、TM34 → SHOCK_WAVE） | 纯数据读，和已有的 `item_price` / `pocket_of` 同一个形状 |
| 2 | `scripts/frlg.py:935` `Game.teach_machine()` | 新增：**从场地背包**教一台 TM/HM —— START → BAG → 机器所在口袋（`TM_CASE`）→ 那一行 → USE → 队伍选择页 → 成员 → 四个招满时的 `PSS_MODE_SELECT_MOVE` 页（`forget` 指定覆盖哪一格，A 确认）。因为**机器不会被消耗**，它的判据是"那一招进了这只怪的招式表"（`field_use_item` 那套判据是药少了，对秘传机不成立） | 这就是玩家学秘传机的按键路径（与端口自己的单测 `captains_office_hm01`/`bag_use.rs` 的流程同一条）。**没有**用 `set_flag`/`warp` 之类的后门去"直接给 CUT" |
| 3 | `scripts/playthrough_frlg.py:2434` `read_gym_can()` | 读一个垃圾桶：站到它正下方那一格（y+1 是过道，全部可走）、朝上、按 A，把消息页翻完取文本；空文本（按键被场地吃掉）重试一次 | 原文（`VermilionCity_Gym_EventScript_TrashCan1..15`）就是 `sign` bg_event，玩家就是这么读的 |
| 4 | `scripts/playthrough_frlg.py:2452` `solve_gym_puzzle()` | 机关的解法：按 1..15 扫桶找第一把锁 → 按 `SetVermilionTrashCans` 自己那张邻接表（`CAN_STEPS`）试各个**网格相邻**的桶 → 撞上"locks were reset"就整轮重来（机关会重新掷点）。返回 (第一把桶, 第二把桶, 用了几轮) | 原作机关就是"先找到第一把 → 再在它邻居里试"；猜错被重置是游戏自己的规则。**没有**去读 `VAR_TEMP_0/1`（调试面根本不发布变量），也没有用 `setvar` 把答案钉死 |
| 5 | `scripts/playthrough_frlg.py:2486` `leave_ss_anne()` | 出船：船长室 (3,7) → 2F (2,2) → 1F (19,1) → 甲板；甲板上**只等**（`SSAnne_Exterior_OnFrame` 的离港场景自己走位、滑船、warp 到码头 (23,34)） | 玩家下船就是这个路径；离港场景是原作脚本，不是驱动伪造的 |
| 6 | `scripts/playthrough_frlg.py:2520` `vermilion_mart()` | 枯叶商店（(29,17)）：进门 → 柜台 → 买 **SUPER_POTION ×4**（本片量到该店**不卖 POTION**）→ 出门；钱按货架价（700）扣 | 玩家在店铺里买得到什么就买什么；买的是"这一带药店里有的那种药" |
| 7 | `scripts/playthrough_frlg.py:2564` `pick_field_move()` | 从**队伍页**用一个场地招式：START → POKéMON → 成员 → 动作窗 → 那行（ROM 自己的行序：SUMMARY 在前，然后是它的场地招式）→ A。与 content 回归里 `party-menu-cut-tree` 用例同一个走法 | 秘传技在场地上的"使用"就是这条路（背包只负责"教"） |
| 8 | `scripts/playthrough_frlg.py:2621` `cut_tree()` | 砍树：站到树所在格"玩家这一侧"、朝树、`pick_field_move("CUT")`、把 `EventScript_FldEffCut` 的倒树场景等完，然后**走进那一格**证明路真的开了（并 `require` 树的对象已经不在） | 玩家砍树就是这个动作链；"走进去"是对"树倒了"的行为证明，不是状态查询 |
| 9 | `scripts/playthrough_frlg.py:2647` `vermilion_gym_enter()` | 道馆门 (14,25)：站 (14,26)、朝上按 → 馆内 (5,19)；与华蓝的 `gym_enter` 同形 | —— |
| 10 | `scripts/playthrough_frlg.py:2667` `m14_thunder_badge()` | 腿：下船 →（第一次）补给 + **教 HM01（覆盖 CHARMELEON 的 GROWL 那格）** → 每次 attempt **砍树** → 进馆 →（两把锁没开就）解机关 → 走到 (5,3) 和 SURGE 说话 → 打 → 翻完徽章/TM34 的页面 → 断言 | 结构照现有里程碑（导航 → 资源 → 战斗 → 断言）；白屏梯子 reuse 已有的"回精灵中心重来"形状 |
| 11 | `scripts/frlg.py:729` `use_item_in_battle()` | **跨腿共用件**：药已经消耗、那一行还没读到时**只等不按**（§2.2 有完整的复现与根因） | "别在自己喝药的动画上乱按 A"本来就是玩家做法；判据（读到那行）一个字没放宽 |

**明确没改的**：

* m01–m13 的任何断言、等级目标、白屏梯子次数、`--output` 判定口径都没动；
* 没有把"树必须砍"写成"绕过去"：驱动第一版就是死在 `nav_to(14,26) failed … at
  ('VermilionCity', 19, 23)` 上，本片的做法是**补上玩家会做的那一步（学 CUT、砍树）**，
  而不是去找别的入口（城里确实没有别的入口，§1.4）。
* 没有用任何调试后门（`warp` / `set_flag` / `setvar`）去推进这条腿；`warp` 只出现在本片的
  开发探针里，正式腿全程真按键。

### 2.1 一处驱动之外的观察（不算改动，记在这里）

城里那棵树是 `FLAG_TEMP_12`，**每次地图加载都会长回来**（端口 M567 已按原作的
`ClearTempFieldEventData` 实现）。这条腿因此把砍树放进**每次 attempt**里 —— 全灭被送回
精灵中心（另一个地图）再回来时，树又站在那里了。分段测试（warp 进道馆）看不到这一层。

### 2.2 一处**跨腿共用件**的修复：战斗里喝药的那条循环（本片的第二处改动）

**症状**（本片跑 1，m14 的垃圾桶扫描途中）：驱动和枯叶道馆的 ENGINEER BAILY
（VOLTORB L21 + MAGNEMITE L21）打起来，`nav_to` 的 `battle_loop(item="SUPER_POTION")`
决定喝药，然后死在

```
AssertionError: SUPER_POTION gained nothing: What will | CHARMELEON do?
```

`use_item_in_battle` 的两条判据里，**物品确实被消耗了**（`bag_count` 掉了），但
"…'s HP was restored by N point(s)." 那一行一次也没被轮询到 —— 也就是说不清了。

**复现**（`/tmp/m1016/probe/gym_potion_probe.py` 的同型探针，逐帧状态）：
把 CHARMELEON 摆在 **40/79**（而不是满血）再进 BAILY 的视线，
`battle_loop(item="SUPER_POTION")` **每次都死在同一条断言**；把 HP 换成 79/79 或
25/79 就过。逐帧看下去（探针输出）：

```
heal 0: phase=bag hp=40/79 potions=4
heal 1: phase=bag hp=52/79 potions=3   ← 药已消耗，血条在爬
heal 2: phase=bag hp=65/79 potions=3
heal 3: phase=bag hp=78/79 potions=3   ← 差 1 点落地
heal 4: phase=resolving hp=71/79       ← 已经进到"敌方白打一下"，那行字没了
```

**根因（两侧各一半，量在端口代码上）**：
* 端口的战斗血条爬升是 `BattlePhase::BagMenu` 里的 `tick_item_party_hp()`（1 点/帧），
  而 `update()` 的次序是**先 tick、后收输入**（`crates/firered-app/src/battle.rs:5077-5081`）；
* 于是**落在爬升最后一帧的那次 A 按键**会在同一帧里先把行立起来、再被这次按键按掉
  （`item_screen_input` 的 `item_party_line.is_some()` 分支：A 清行 + `item_turn_to_enemy()`）；
* 驱动是"轮询 → 按键 → 轮询"，只要按键正好落在那一帧，行就**一个轮询窗口都活不到**；
* 原作不是这样：爬升任务的收尾走 `SwitchTaskToFollowupFunc`（src/party_menu.c:1683-1688），
  下一帧才换上后续函数（打印那行 + 重新装输入），所以同一帧的按键**不会被当成新的按下**。

**改法（驱动侧，断言没动）**：`scripts/frlg.py:729` 的 `use_item_in_battle` —— 药一旦
**已经消耗**（`bag_count(item) < n0`）而那一行还没读到，这条循环就**只等不按**
（`step(8)`），让爬升按自己的钟落地、把那行留在屏上，再按键送走它。判据仍是原来那条
"…was restored by N point(s)"（`heal > 0`），一个字没放宽 —— 改的是**驱动自己的按键
时机**（"别在自己喝药的动画上乱按 A"本来也是玩家的做法）。

**验证**：同一型探针三档 HP（40 / 79 / 25）全部通过（40 那一档改前每次必红）；
m14 的独立夹具（`/tmp/m1016/probe/m14_harness.py`）在本片跑 2 之前也过了
（`/tmp/m1016/leg6.log`）。

## 3. 连续性的资源账（m13 → m14）

下表取自**跑 2** 的 `first-clear-report.json`（跑 3 的数字见 §4；两跑同一条轨迹，
逐字段一致，只有墙钟不同）：

| 资源 | m13 结束 | m14 结束 | 这一腿发生了什么 |
|---|---|---|---|
| 钱 | **8188** | **10452** | −4×SUPER_POTION（4×700 = **2800**，枯叶商店的货架价）+ 道馆三人 + SURGE 的奖金（**5064**） |
| 徽章 | 2（Boulder + Cascade） | **3**（+Thunder） | `FLAG_BADGE03_GET`；`FLAG_BADGE01/02_GET` 仍在（断言逐条读） |
| TM/HM | TM03、TM28×2、TM39、**HM01** | 同一份 + **TM34** | HM01 **没被消耗**（秘传机用掉不消失，实测）；TM34 = SHOCK WAVE |
| 药 | SUPER_POTION×4（刚买） | **0**（全喝光） | 道馆这一趟把四瓶全用掉了 —— 三条训练家线 + SURGE 的 RAICHU（L24、带 SUPER_POTION + FULL HEAL） |
| 球 | POKE_BALL×2 | POKE_BALL×2 | 没扔（这条腿不抓怪） |
| 等级 | CHARMELEON 32 / ODDISH 20 / RATICATE 23 / PIDGEY 13 | **CHARMELEON 33** / 20 / 23 / 13 | 只涨了出战的那只（道馆的经验全给它）；`max` 80 → 82 |
| 招式 | CHARMELEON `SCRATCH/GROWL/EMBER/METAL_CLAW` | `SCRATCH/**CUT**/EMBER/METAL_CLAW` | **HM01 教进来，覆盖 GROWL 那一格**（本片第一次真的学秘传机） |
| 旗标 | 2 徽章 + `FLAG_GOT_HM01`… | +`FLAG_DEFEATED_LT_SURGE`、`FLAG_BADGE03_GET`、`FLAG_GOT_TM34_FROM_SURGE`、`FLAG_FOUND_BOTH_VERMILION_GYM_SWITCHES`、`fame_LTSURGE_1/2` | 同时**少了两个 hide 旗标**：`FLAG_HIDE_VERMILION_CITY_OAKS_AIDE`、`FLAG_HIDE_FAME_CHECKER_LT_SURGE_JOURNAL`（SURGE 的胜利脚本 `clearflag` 掉的 —— 城市里多出一个大木助手、精灵中心里多一本 Fame Checker 简报；本片只断言旗标，没去领内容） |
| 训练家数 | （快照里没有这个键） | **43** | 这套设施自己的训练家是 **4 条**（`ENGINEER_BAILY`/`SAILOR_DWYANE`/`GENTLEMAN_TUCKER` + `LEADER_LT_SURGE`）—— 夹具跑（`/tmp/m1016/save_roundtrip.py`、`leg6`）里从 0 起跑到徽章读到的正是 4；两跑结束时总数都是 43 |
| 图鉴 | 见 40 / 收 6 | 见 **43** / 收 6 | 三只新"见过"（BAILY 的 VOLTORB/MAGNEMITE、DWYANE 的 PIKACHU、SURGE 的 PIKACHU/RAICHU…） |
| 用时 | 1658.9 s | 1678.3 s | **这一腿 19.4 s**（机关 1 轮就开了；见 §4 的跑 3 对照） |

### 3.1 只有"连起来"才暴露的三件事（本片的主要收获）

1. **CUT 这条路是跨腿依赖**：HM01 在 m13（圣安奴号船长）拿到，**真正用它**是在 m14
   —— 而它挡的不是"可选的捷径"，是**道馆唯一的入口**（§1.4 的 BFS：把 (19,24) 那格
   一堵，从城里到 (14,26) 就**没有路**）。任何"分段测"如果各自 `warp` 进道馆，永远
   不会碰到"必须学过 CUT、必须带对徽章、必须砍那一棵树"这件事。
2. **树的旗标是临时的**：`FLAG_TEMP_12` 让树**每次地图加载都长回来**，所以"全灭 →
   精灵中心 → 再回来"这条重试路径上**必须重新砍**。驱动把它放进每次 attempt 的走位
   里；一次性砍完就走的写法会在第一次全灭之后卡死（本片没踩到，但那是设计上的雷）。
3. **战斗里喝药的那一帧次序**（§2.2）：`battle_loop` 的喝药路径是 m08–m13 一路共用的
   老件，前面几条腿**从没在同一场战斗里连着喝到"血条爬升落地那一帧"**；m14 的道馆战
   （SONIC BOOM 的固定 20 伤害 + 磁怪 0.5× 的抗性把战斗拖长）第一次把它踩出来。
   这条不是 m14 的逻辑问题，是本片撞出来的共用件 bug。

### 3.2 这条腿**没有**消耗的东西（对下一段有意义）

* `POKE_BALL`、`REPEL`、`POTION`（枯叶买不到 POTION，前面剩的那一颗还在）都没动；
* `TM03`（MISTY 给的 WATER PULSE）与 `TM28`（火箭队给的 DIG）还在包里没学 ——
  沿用了前几片的做法（TM 不用，因为"学招"会改队伍的招式表，前面几条腿的断言是按
  现有招式写的）；
* CUT 学进来之后**只用来砍了那一棵树**；Cerulean 东边那棵（(26,32)）与 Route 9 那条
  路留给下一段。

### 3.3 存档状态的连续性（一次实测）

playthrough 本身**不落盘**（它一趟只跑一个进程、不发 `save`），所以"存档连续性"这一半
用一个独立探针量（`/tmp/m1016/probe/save_roundtrip.py`，输出
`/tmp/m1016/save_roundtrip.txt`）：用与赛台同一套夹具跑到**第三枚徽章**，发一次
`save`（11870 字节的 `play.json`），再用第二个进程 `--load` 起来，逐字段对：

| 字段 | 结果 |
|---|---|
| `map` / `money` / `party` / `bag` / `dex` / `trainers` | **逐字节一致**（11124 钱、TM34 在包、CHARMELEON 招式 `SCRATCH/CUT/EMBER/METAL_CLAW`、队伍四只） |
| `flags` | 只差一条：`FLAG_TEMP_1`（垃圾桶"第一把锁"那个**临时**旗标）**读档后消失** —— 原作的临时旗标本就不该跨存档；`FLAG_BADGE03_GET`/`FLAG_DEFEATED_LT_SURGE`/`FLAG_GOT_TM34_FROM_SURGE`/`fame_LTSURGE_1/2` 全部在 |

（这条同时也说明 §1.4 的"树会长回来"是同一条规则的另一面：临时块不跨地图加载，
自然也不跨存档。）

## 4. 门控（都是**最终源码**这一版 + 冻住的二进制）

二进制：`target/release/firered-app`，sha256 前 16 位 **`55c1c116a3ff3ec6`**（与
`scripts/.debug-binary-sha` 一致 = M1014 冻住的那一只；本片只动 `scripts/`，Rust 侧
没有改动）。四道门 + 两次 playthrough 全跑在这一版上。

| 门控 | 结果 | 与基线 | 证据 |
|---|---|---|---|
| `cargo test -p firered-app --lib` | **1476 passed / 0 failed / 10 ignored**（48.4 s；本片先导跑 50.5 s） | 与任务书基线一致（本片没动 Rust） | `/tmp/m1016/logs/app-tests-final.log` |
| `cargo test -p firered-data --lib` | **320 passed / 0 failed / 0 ignored**（1.86 s） | 一致 | `/tmp/m1016/logs/data-tests-final.log` |
| 视觉 oracle（全 **78** 场景，严格） | **78/78 pass**、`strict_ok: true`、`calibration_ok: true`、`needs_review: []`、**913.7 s**（先导跑 909.1 s，同一份源码） | 唯一非零仍是 **`battle_transition_trainer` 2 px**（`worst_frame 73`，老账，没有变差） | `/tmp/m1016/oracle-final/report.json`（先导：`/tmp/m1016/oracle/`） |
| 内容回归 | **37/37 pass**（61.6 s；先导 61.2 s） | 一致 | `/tmp/m1016/content-final/report.json` |
| playthrough **跑 2** | **pass，14/14**（`reached` = m01…m14 全 14 个）、**battles 433**、**whiteouts 16**、**1678.3 s**；m14 这一腿 **19.4 s** | 里程碑 13 → **14** | `/tmp/m1016/playthrough-2/first-clear-report.json` |
| playthrough **跑 3** | **pass，14/14**、**battles 433**、**whiteouts 16**、**1721.6 s**；m14 这一腿 **19.2 s** | 与跑 2 **逐字段一致**（钱 10452、图鉴 [43,6]、队伍 CHARMELEON 33/56、ODDISH 20/51、RATICATE 23/63、PIDGEY 13/35、机关都是 can 3 → can 4 一轮开） | `/tmp/m1016/playthrough-3/first-clear-report.json` |

**battles / whiteouts 怎么读**：两次跑都是 **433 / 16**（M1014 的 13 里程碑基线是
431 / 16）—— 本片只多一条腿（道馆三人 + SURGE 的 4 场里，走位拦到几场就是几场），
其余 13 条腿的轨迹一字未动（m14 之前的里程碑墙钟也对得上：跑 2 的 m09 544.3 s、
m11 810.7 s 与 M1014 那一跑同量级）。**两跑逐字段一样**说明这条链仍是确定性的，
绿不是撞出来的。

**变量与失败样本（诚实记账）**：
* **跑 1**（同一份源码，m14 之前全绿）死在 m14 的垃圾桶扫描途中 ——
  `AssertionError: SUPER_POTION gained nothing: What will | CHARMELEON do?`，
  根因是 §2.2 那条**跨腿共用件**的按键时机（药确实被消耗了，但那行"HP restored"
  被驱动自己那一帧的 A 键按掉了）。修在驱动上之后跑 2/跑 3 都过；失败那一跑的证据
  留在 `/tmp/m1016/playthrough-1/`（含 2.4 GB 的 `protocol.jsonl`）与
  `/tmp/m1016/playthrough-1.log`。
* 跑 2/跑 3 的 m14 里 `read_gym_can(2)` 各有一次"can 2 said nothing (attempt 1)"
  （A 键被场地吃掉）—— 那次重试是正常路径的一部分（`read_gym_can` 的第二次尝试）。
* 跑 3 的墙钟比跑 2 长 43 s，全在 m13 之前（m13 起点 1702.4 s vs 1658.9 s），
  m14 只差 0.2 s —— 机器负载噪声，不是轨迹差。

**树的样子**（并发会话的改动，记在这里以免误读）：本片跑的时候工作树上有另一片的
`tools/mgba/visual.lua` 新增（M1015 的 `waitanim`/`animshots` 两条 Lua 驱动命令，纯
新增、没有任何既有场景用它们）；`crates/` 与 `scripts/visual_oracle.py` 当时是干净的。
oracle 的 78 场景与内容回归 37/37 都是在**含这份新增**的树上跑的。

## 5. 遗留（下一段从哪接）

1. **端口侧那一帧的次序**（§2.2 的另一半，本片按任务书没动 `crates/`）：血条爬升落地
   那一帧，端口先 tick 再收输入，于是"那一帧的按键"会把刚立起来的行按掉；原作是
   `SwitchTaskToFollowupFunc`（src/party_menu.c:1683-1688），下一帧才装回输入，
   所以同一帧的按下**不算新的按下**。要收的话是把这个窗口挡住（例：爬升落地那一帧
   记一个"本帧的输入不算"的记号），任何驱动就都能读到那行了。
2. **文档**：`docs/TEST_REGRESSION.md` 第 95 行还是 `playthrough_frlg.py`(13/13)，
   §3 的里程碑清单还停在 m01–m05。本片按任务书只动 `scripts/` 与自己的 notes，
   这两处留给提交前一起改。
3. **下一段（m15）从哪接**：m14 结束时玩家在枯叶道馆 (5,3)，第三枚徽章到手、
   TM34（SHOCK WAVE）在包里、`FLAG_FOUND_BOTH_VERMILION_GYM_SWITCHES` 已置位。
   下一条"游戏自己摆出来"的主线是 **CUT 的第二个用武之地 + 紫堇/彩虹方向**：
   华蓝市东边那棵树（(26,32)，content 用例 `party-menu-cut-tree` 覆盖过）→ Route 9
   → Rock Tunnel（有 FLASH 照路、没有就摸黑）→ 紫堇镇 → Route 8 → 彩虹市（ERIKA，
   第四枚）。顺手的资源有两条，都只能连着跑才看得到：
   * **Route 2 东楼的大木助手给 HM05 FLASH**，条件是"**见过 ≥ 10 种**"
     （`REQUIRED_SEEN_MONS, 10`）—— m13 结束时图鉴已经 40 见，早够；但这条腿之前
     没人回过常磐/Route 2，所以这一趟要专门绕。
   * **3 枚徽章本身**清掉了两处 hide 旗标：枯叶市多出一个大木助手
     （`FLAG_HIDE_VERMILION_CITY_OAKS_AIDE`，SURGE 的胜利脚本里 `clearflag`）和
     精灵中心里那本 Fame Checker 的 LT. SURGE 简报（`FLAG_HIDE_FAME_CHECKER_LT_SURGE_JOURNAL`）
     —— 本片在断言里读了这两个旗标，但**没有去领那两处的内容**（不是道馆的门槛）。
   * Route 11 东门 2F 的 ITEMFINDER 要收 30 种（现在 6），那是更后面的事。
4. **垃圾桶机关的余量**：`solve_gym_puzzle(rounds=10)` 的上限是防死循环，不是放宽
   （每轮 = 扫一遍 15 个桶 + 试一个邻居；本片两跑各用了几轮见 §4）。
   如果以后要压时间，可以把扫描顺序按"上一轮第一把锁的位置"做先验，但那会往
   "读游戏内部状态"的方向走，本片没做。
5. **`heal` 只从那一行读**：`use_item_in_battle` 现在会等那一行（§2.2）；若端口以后
   把本节第 1 条那个窗口修掉，这个"等"可以收回成原来的 mash（判据不变）。

## 6. 证据清单（都在 `/tmp/m1016/`）

| 路径 | 内容 |
|---|---|
| `playthrough-1.log`、`playthrough-1/` | **跑 1（红）**：m14 的 `SUPER_POTION gained nothing`（§2.2 的复现源；`protocol.jsonl` 2.4 GB 是它的逐命令协议） |
| `playthrough-2.log`、`playthrough-2/`、`playthrough-3.log`、`playthrough-3/` | **两跑 14/14**（433 战 / 16 白屏；m14 一腿 19.4 s / 19.2 s） |
| `oracle-final/`、`oracle-final.log` | 最终源码那一跑：78 场景严格、`strict_ok`/`calibration_ok`、非零只有 `battle_transition_trainer` 2 px，913.7 s |
| `oracle/`、`oracle.log` | 同一份源码的先导跑（909.1 s，同样结论） |
| `content-final/`、`content-final.log`、`content/`、`content.log` | 内容回归 37/37（61.6 s / 先导 61.2 s） |
| `logs/app-tests-final.log`、`logs/data-tests-final.log` | 两道单测门（1476 / 320） |
| `probe/tree_is_the_only_way.py`、`tree_is_the_only_way.txt` | §1.4 的判据：把 (19,24) 堵上，城里到道馆**无路**；`npc_at(19,24)` = `sprite: cut_tree`/`script: EventScript_CutTree` |
| `probe/m14_harness.py`、`leg1..leg6/`、`leg*.log` | m14 的独立夹具（用调试命令摆出 m13 末状态，只跑 m14）：开发期 6 跑，最后一次（`leg6`）在 §2.2 的修复之后 |
| `probe/potion_probe.py`、`probe/gym_potion_probe.py` | §2.2 的复现：野生战 / 道馆战里把 CHARMELEON 摆成 40/79 再喝药，逐帧看爬升与那一行 |
| `probe/gym_grid.py`、`gym_grid2.py`、`gym_rows.py`、`city_grid.py` | 道馆与城市的走位图（桶位置、电网、树那一格、四个训练家的 sight） |
| `probe/bag_probe.py`、`bag_probe2.py` | 场地背包 → TM_CASE → USE → 队伍页 → `PSS_MODE_SELECT_MOVE` 的逐步对账（§2 第 2 条） |
| `probe/save_roundtrip.py`、`save_roundtrip.txt` | §3.3 的存档往返（save → load 逐字段对，只差 `FLAG_TEMP_1`） |
| `trace_tail.jsonl`、`trace_tail2.jsonl` | 跑 1 失败现场的最后若干条协议命令（含 §2.2 分析的 `press right/down` 序列） |
