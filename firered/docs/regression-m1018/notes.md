# M1018 —— playthrough 从 m14 延到 m16：9 号路跳台 + 岩山洞（→紫堇镇）、8 号路地下通道（→彩虹市 ERIKA / 第四枚徽章）

日期：2026-09-29。任务书：用户点名的第 3 条（*后半程主要靠分段测试，剧情衔接、资源消耗
与存档状态的连续性仍需验证*）的**第二段** —— 把 `scripts/playthrough_frlg.py` 的连续游玩台
从 m14（枯叶道馆 / 橙色徽章）往后接两段：

* **m15 = 岩山洞那一段**：枯叶市道馆 → 6 号路 → 地下通道（Saffron 底下那条南北道）→
  5 号路 → 华蓝市 → **9 号路的两个南向跳台** → 10 号路北段 → **岩山洞**（1F/B1F/1F 的
  三段梯子链）→ 10 号路南段 → **紫堇镇（Lavender Town）**；
* **m16 = 彩虹市那一段**：紫堇镇 → 8 号路 → **地下通道东西道**（Saffron 底下另一条）→
  7 号路 → **彩虹市** → 道馆（砍开馆内的树篱）→ **ERIKA / 彩虹徽章 + TM19（GIGA DRAIN）**。

**一句话**：这一段的门槛不是战斗强度，而是**三件只有连起来才看得见的事**：一是
**9 号路是"断崖连接的碎片地图"** —— 城市那侧的口袋与东边的路**只有两个 MB_JUMP_SOUTH
跳台相连**（`debug_map_snapshot` 把 ledges 标成 `'l'`，驱动自己的 BFS 永远看不到这条边），
二是**临时旗标的树在每次地图加载后长回来**（枯叶市 (19,24)、华蓝市 (26,32)、彩虹市
(40,35)、道馆里的三棵）—— 出一次门/被白屏送回精灵中心，路就重新被树封死，三是**岩山洞
是个"梯子三连"的黑暗洞窟**（1F 的三个互不相通的半区靠 B1F 的两段走廊串起来），
`FLASH` 只是渲染层的半径（端口没有玩法门槛），真正的开销是**训练家密度**（1F 7 人 +
B1F 8 人）与**场地中毒链**（`M710`）。为了让这一段能过，驱动侧补的是"一个玩家会做的事"：
在最后一个有货架的城里买足**药 + 喷雾 + 解毒药**、**每场战斗挑克制招**（原作的
`assets/pokedex.json` + `typechart.json` 自己的数字）、**绕开训练家的视线锥**、
**中毒了就吃解毒药**、**打光了就回城补货**、**全灭就在白屏梯子里重来**。
断言一条没放宽；新增的断言全在 m15/m16 里。

## 1. 这一段的分支点与地形

### 1.1 m14 结束时玩家在哪、有什么（`/tmp/m1016/playthrough-2/first-clear-report.json`）

（下表是 **M1016** 那一跑的 m14 末状态，也就是本片开发期的起点。本片这一跑自己的 m14 末状态
略有不同 —— **CHARMELEON L34、9412 钱** —— 因为 playthrough 跑在隔离树那只二进制上（§4），
RNG 流换了、前面 14 段的轨迹也换了；两条腿要的资源在这两个起点下都够（见 §3/§4）。）

| | m14 结束的状态 |
|---|---|
| 位置 | `VermilionCity_Gym` (5,3)（SURGE 房间，电网已开） |
| 钱 | **10452** |
| 队伍 | CHARMELEON L33（`SCRATCH/CUT/EMBER/METAL_CLAW`，56/82）、ODDISH L20、RATICATE L23、PIDGEY L13 |
| 背包 | `POKE_BALLx2`、`HM01x1`、`TM03/TM28x2/TM34/TM39`、`SS_TICKET`、`NUGGET`、`DOME_FOSSIL`、`FAME_CHECKER`、`TEACHY_TV`、`TM_CASE` |
| 旗标 | 三枚徽章 + `FLAG_GOT_HM01`… + `FLAG_FOUND_BOTH_VERMILION_GYM_SWITCHES`、`FLAG_DEFEATED_LT_SURGE`、`FLAG_GOT_TM34_FROM_SURGE` |

从那里到"第四枚徽章"，主线是**唯一一条**：Saffron 四座城门都要茶（`FLAG_GOT_TEA` 在彩虹市
之后），所以从东边绕 —— **9 号路 → 10 号路 → 岩山洞 → 紫堇镇 → 8 号路 → 地下通道东西道 →
7 号路 → 彩虹市**。逐段的分支点：

### 1.2 分支点 A：出枯叶道馆这件事本身（树又长回来了）

m14 结束在道馆里。道馆门 (5,19) 把玩家放回城市 —— **落在 (14,25) 那格门板上**，
而那一格在 `get_map` 的可行走网格里是 `'#'`（门 metatile 是障碍），所以驱动必须先
"从门板上走下来"（新件 `step_off_warp`）。更要紧的是：出的这一步是一次**地图加载**，
`ClearTempFieldEventData` 会把 `FLAG_TEMP_*` 清掉 —— **m14 每次 attempt 砍的那棵
(19,24) 树又长回来了**（m1016 §1.4/§2.1 的那条规则，一条腿之后咬到同一个人）。
道馆所在的那半座城（x 8..19、y 25..28）除 (19,24) 外没有出口（m1016 的 BFS 判据），
所以 `leave_vermilion_gym` 的结尾就是**第二次砍树**。

**另一处同型**：华蓝市 (26,32) 那棵树 —— 城市的**北半（精灵中心、商店、4 号路）与
南半（5 号路的院子、x39/40 的栅栏道、9 号路的东口）之间只有这一格**（m13 是从
被盗之家的洞绕过去的，所以那一段的驱动从没砍过它）。本片 m15 从 5 号路进南半，
要走到精灵中心就必须砍它（`cerulean_clear_tree`）；白屏回精灵中心再出来，
树又回来，所以这个判断跟着每次走位走。

### 1.3 分支点 B：9 号路的两个跳台（本片的主要地形关）

9 号路（`assets/maps/Route9/map.bin`，72×20）是一张**断崖碎片图**：城市那侧的口袋
（x 0..14、y 8..10，树 (2,8) 在里面）与地图东部**只靠 ledges 相连**。把 ledges
按 `MB_JUMP_SOUTH` 的方向加成有向边再做 BFS（探针 `/tmp/m1018/probe/graph.py`
的同型），西口到东口（Route 10 的接缝）的**唯一路径正好两个跳台**：

```
(11,10) → 越过 (11,11) → 落 (11,12)      离开城市那侧的口袋，落到 y12/13 的"下层路"
(64,3)  → 越过 (64,4)  → 落 (64,5)       从地图顶脊掉进东边那块（它的另一扇门是 Route 10）
```

两个跳台都**必须站到 ledge 正上方那格、按"下"**（`MB_JUMP_SOUTH` 的语义：`from+dir`
是 ledge，`ledge+dir` 是落点；端口 `ledge_hop_landing` 就是这么算的）。
驱动自己的 `nav_to` 把 `'l'` 当墙（M590），所以这一段不能交给它 —— 新件 `hop_ledge`
站上去、按下去、**用落点证明**（`require` 落点坐标），跳台本身从不走上去。

其余地形细节（都是量出来的，不是看图）：
* 城市 (47,19) 右走 → Route 9 (0,9)（M18 的接缝：Cerulean (47,16)↔Route 9 (0,6)，offset 10）；
* 下层路（y12/13）东到 x52 后**上楼梯**（x50..52，y13→y8），再走顶脊（y1..3）东到 (64,3)；
* 东块 (64,5) 沿 y8 走到 (71,9)，右走 → Route 10 (0,9)。

### 1.4 分支点 C：岩山洞是个"梯子三连"，不是一条走廊

Route 10 的北段（y 0..49）与南段（y 56..79）在地表**不相通**（y50..55 全是墙），
所以过洞是唯一的路；而洞本身不是一条走廊：

| | 地形 |
|---|---|
| Route 10 门 | (8,19) → 1F **(17,2)**；1F **(18,37)** → Route 10 (8,57) |
| 1F | **三个互不相通的半区**（(17,2)+(45,2) / (4,2)+(20,13) / (45,21)+(18,37)），靠 B1F 串 |
| 梯子 | 1F (45,2)↔B1F (38,28)、(4,2)↔B1F (33,3)、(20,13)↔B1F (27,12)、(45,21)↔B1F (2,3)，全是 `MB_LADDER`(0x61) 站立 warp（任意方向踩上去都行） |
| 过洞路线 | 1F(17,2) → (45,2) ↓ B1F(38,28) → (33,3) ↑ 1F(4,2) → (20,13) ↓ B1F(27,12) → (2,3) ↑ 1F(45,21) → (18,37) ↓ Route 10(8,57)；**四段梯子 + 约 265 格**（探针 BFS 的实测） |
| 黑暗 | 地图头 `requires_flash`：端口只把视野半径缩到 24 格（`game.rs` 的 `SetDefaultFlashLevel` 同型），**没有玩法门槛**；本片没去 Route 2 领 HM05（那要绕回常磐，且 FLASH 对驱动没有意义），这一点写进 §5 |
| 道具球 | 1F (37,5) 的 **REPEL**（`FLAG_HIDE_ROCK_TUNNEL_1F_REPEL`）、(22,22) ESCAPE_ROPE、(33,22) PEARL —— 本片顺路捡 REPEL 并用掉它 |
| 训练家 | 1F 7 人、B1F 8 人（L15-21，多数 2-3 只） |

驱动侧的读法：`reachable(g, goal)`（自己 BFS 一次）判断"现在的半区能不能走到目标梯子"，
于是 `rock_tunnel_cross` 是一台**状态机**：能到 (45,3) 就走第一段，否则能到 (20,14) 走第二段，
否则走出口；B1F 同理（(33,4) / (2,4)）。白屏回 10 号路精灵中心后重进洞，状态机自己接着走。

### 1.5 分支点 D：8 号路 / 地下通道东西道 / 7 号路 / 彩虹市道馆

| 位置 | 是什么 |
|---|---|
| 紫堇镇西缘 | (0,9..11) → Route 8 (71,9..11)（左接缝，offset 0） |
| Route 8 | 东到西 78 格；草地 6 格；训练家 9 人（L15-23）；两棵自己的砍树 (33,15)/(47,12)（本片的路不需要） |
| 地下通道东西道 | Route 8 (13,4) 门 → EastEntrance (7,4) 口 → 隧道 (76,3)…(3,4) → WestEntrance (6,8) 门 → Route 7 (7,14) |
| Route 7 | (7,14) → 西侧草地带的 x4..9 竖井 → y2..5 → (0,3) → 左走 → Celadon (59,13) |
| 彩虹市 | (59,13) → 沿 y12/13 西行 → x4..8 的栅栏道南行 → y31 → 道馆门 (11,30)（从 (11,31) 向上进） |
| 道馆内 | 树篱三棵：**(6,8) 是上 ERIKA 那条唯一通路的门**，(3,5)/(9,6) 封两翼；(6,4) ERIKA，LASS/BEAUTY 视线在 x3/x5/x7/x8/x9/x10 六条线上 |
| 道馆外的树 | 彩虹市自己的两棵砍树 **(40,35)**（(40,34) 那个口袋的**唯一地板**）与 (52,22) |
| ERIKA | VICTREEBEL L29 / TANGELA L24 / VILEPLUME L29，带 HYPER POTION + FULL HEAL，招里 GIGA DRAIN + 两种粉 |

**旗标链**：`FLAG_DEFEATED_ERIKA`、`FLAG_BADGE04_GET`、`FLAG_GOT_TM19_FROM_ERIKA`
（`CeladonCity_Gym_EventScript_DefeatedErika` → `GiveTM19`），外加它**清掉**的
`FLAG_HIDE_FAME_CHECKER_ERIKA_JOURNALS`（m14 的快照里这条还是置位的 —— 跨腿的一条连续性）。
紫堇镇/岩山洞/彩虹市各自的 `FLAG_WORLD_MAP_*` 是"到过"的原作旗标（本片用来断言"真的走过去
而不是传送过去的"）。

## 2. 驱动改动（每一处 + 理由）

改动只在 `scripts/playthrough_frlg.py` 与 `scripts/frlg.py`（后者一处）。
**m01–m14 一条断言没动**（`git diff` 里那 14 段的 `require(` 旧行一条没删）；
新增的断言全在 m15/m16 里。

### 2.1 `scripts/frlg.py`（跨腿共用件，1 处）

| # | 位置 | 改动 | 为什么 |
|---|---|---|---|
| 1 | `frlg.py:866` `Game.field_use_item` | 循环开头加一条：**物品数量已经掉了就 `break`**（"这瓶已经用掉了"） | 第二次 A 落下之后，页面比按键晚一拍：行已经不在列表里，而下面那句 `require(item in rows)` 会拿"已经用掉的行"报错。m15 的 REPEL 撞上它（bag 里那条 REPEL 其实**刚刚喷上**，`repel` 计数是 100）——就是 M1009 §5.3 记的那个瞬时；判据（数量必须掉）一个字没放宽，改的是"别把成功读成失败" |

### 2.2 `scripts/playthrough_frlg.py`（腿本身 + 本片新件）

| # | 位置 | 改动 | 为什么这是"一个玩家会做的事" |
|---|---|---|---|
| 1 | `ROUTE9_HOPS`、`hop_ledge` | 两个南向跳台：站上 ledge 正上方那格 → 面向下按下去 → **用落点坐标证明**（撞上野怪就先打完再读位置） | 跳台是 9 号路唯一的通路（§1.3 的 BFS）；`nav_to` 看不到这条边，玩家看得见 |
| 2 | `step_off_warp` | 门/站立 warp 把玩家放在**门板那一格**（`'#'`）；新件等动画走完、再把玩家"从门板上走下来"（先读网格，四向试第一个能走的方向） | 玩家出了门就是往下走一步；不离门的话，任何 `nav_to` 都从一格"墙"上起步 |
| 3 | `leave_vermilion_gym` | 出馆 + **重砍 (19,24)**（临时旗标，出门这一次地图加载就长回来了） | 见 §1.2；不砍就困在道馆那半座城里 |
| 4 | `cerulean_clear_tree` / `route5_to_cerulean` / `cerulean_to_route9` | 华蓝市 (26,32) 树是南北两半**唯一**的陆路，走位前判断+砍（`npc_at` 在就砍） | m13 是从被盗之家的洞绕的；这一趟要穿城，砍树是玩家的选择 |
| 5 | `sight_tiles` / `walk` | 从 `npcs()` 的 `facing`+`sight` 算**训练家视线锥**，走位时 `extra_blocked` 绕开；绕不开（唯一走廊）就照原路走（打印一行"the sight lines close …"） | 一整条路过的路上，玩家是**看着视线绕**的；绕不开才会打 |
| 6 | `walk` 里的**战斗接管** | `nav_to(..., fight=False)` 停在战斗上，战斗交给 `road_battle` 打完再重新规划 | 让下面第 7 条（挑招）能作用在**每一场**路上战斗上 |
| 7 | `dex_tables` / `best_move` / `road_battle` | 每回合从 `assets/pokedex.json`（招式的 power/type/accuracy + 物种的 types）和 `typechart.json` 里**挑克制招**（含 STAB），血低于 `floor` 就喝药 | 玩家就是这么打的；驱动原来的"连按 A = 第 0 格 SCRATCH"是 9 号路四人小队一场吃 ~60 HP 的根因 |
| 8 | `road_battle` 的白屏记号 | 战斗**里面**全灭也要抛 `Whiteout`（照 `nav_to` 的 `mark` 写法） | 全灭的那次 warp 落点是精灵中心；不抛出来，调用者会"在精灵中心里接着规划 (33,4)" |
| 9 | `fight` 的白屏记号 | 同上（`fight` 是 m10/m12/m14 的老件，m16 的 ERIKA 也用它） | 同上；m16 的跑 4 里 ERIKA 战全灭后梯子拿不到信号，直接死在 `nav_to` 上 |
| 10 | `cure_poison` + `walk` 里的中毒检测 | 走位前后同一队的 HP 掉了**且中间没有战斗** ⇒ 场地中毒链（M710）；对每个成员试一次 ANTIDOTE（健康的那位端口回 "It won't have any effect!" 且不消耗） | 端口/`debug_state` 不发布状态条件，玩家是**看得见 HP 在掉**然后吃药；不处理的话，中毒的队长会把整队带死在洞里 |
| 11 | `spray_repel`（重试版） | 有 REPEL 且没有生效中的就喷；**失败重试 3 次**，三次都失败就打印一行继续走 | 见 §2.1；喷雾是路上的开销，不是腿的判据 |
| 12 | `road_item` | 每次跳前重新挑"包里最好的那瓶药"（HYPER→SUPER→POTION） | `battle_loop` 只认一个名字；玩家是"有什么喝什么" |
| 13 | `road_restock`（+ m15/m16 梯子里的调用） | 白屏醒来在城市里、包里药不够了就**回货架补货**（钱是训练家的奖金） | m1010 的 `restock`，一条腿之后的同一件事 |
| 14 | `cut_if_blocking` / `celadon_to_gym` | 彩虹市 (40,35) 树是 (40,34) 那个口袋**唯一**的地板（走位的视线绕行会把玩家放进那个口袋）：BFS 到不了道馆门就砍它 | 玩家进错了口袋也会砍树出来；(52,22) 那个北东角的树同理 |
| 15 | `cerulean_mart(repels=, antidotes=)` / `vermilion_mart(repels=, antidotes=)` | 两条货架各加两个参数：**REPEL** 与 **ANTIDOTE**（枯叶货架本来就有这两样：`POKE_BALL/SUPER_POTION/ANTIDOTE/…/REPEL`） | 玩家在山洞前买喷雾、在草丛前买解毒药；默认 0 不影响 m10–m14 的老调用 |
| 16 | `reachable(npcs=True)` | `reachable` 加一个"也算 NPC 占位"的开关（树是对象、不在网格里） | 第 14 条的判据 |
| 17 | 路的通用件 | `take_door` / `take_item_ball` / `route9_cross` / `road_underground_north` / `route5_to_cerulean` / `cerulean_to_route9` / `route10_north_to_tunnel` / `route10_south_to_lavender` / `rock_tunnel_cross` / `road_to_cerulean` / `road_to_lavender` / `lavender_to_route8` / `route8_to_east_tunnel` / `east_west_tunnel` / `route7_to_celadon` / `celadon_to_gym` / `road_to_celadon_gym` / `lavender_mart` | 两段腿的全部走位；每一跳都是**幂等**的（白屏梯子从任何地方再叫一次都对） | 结构照 m09/m13 的"每跳看一眼地图"的形状 |
| 18 | `m15_rock_tunnel` / `m16_rainbow_badge` + `MILESTONES` + dispatch | 两段腿本身（含白屏梯子/补给/断言） | —— |

**明确没改的**：

* m01–m14 的断言、等级目标、白屏梯子次数、`--output` 判定口径都没动；
* 没有用任何调试后门（`warp`/`set_flag`/`setvar`）推进这两段；`warp` 只出现在开发探针里；
* **没有放宽任何断言**：m15/m16 的 `require` 里没有"允许失败"的分支，
  跳台/梯子/道具球/徽章/TM 都是**行为证明**（落点坐标、`npc_at` 为空、袋里数量、旗标）。

### 2.3 一处只在笔记里的观察（不是改动）

**枯叶市 (19,24)、华蓝市 (26,32)、彩虹市 (40,35)、道馆内 (6,8)/(3,5)/(9,6) 这些树全是
`FLAG_TEMP_*`** —— 它们不跨地图加载、不跨存档（m1016 §3.3 量过）。本片两条腿的"路"都建在
这个规则上：**砍树是每次走位里的一步，不是 setup 里的一次性动作**。

## 3. 连续性的资源账（m14 → m15 → m16）

下表取自**跑 1** 的 `first-clear-report.json`（完整 playthrough 的里程碑快照；跑 2 的数字见 §4，
两跑逐字段一致）：

| 资源 | m14 结束 | m15 结束（紫堇镇） | m16 结束（彩虹市道馆） |
|---|---|---|---|
| 钱 | **9412** | **9652**（路上训练家的奖金 − 枯叶的补货） | **13476**（+ 8 号路/道馆训练家与 ERIKA 的奖金，− 紫堇的 3 瓶 SUPER_POTION） |
| 徽章 | 3（Boulder/Cascade/Thunder） | 3（未变） | **4**（+Rainbow，`FLAG_BADGE04_GET`） |
| TM/HM | `TM03/TM28x2/TM34/TM39` + `HM01` | 同一份 | **+TM19**（GIGA DRAIN，`FLAG_GOT_TM19_FROM_ERIKA`）；HM01 仍在包里（m14 教给队长时机器不消耗） |
| 药 | 0（m14 把 4 瓶 SUPER_POTION 喝光） | **POTIONx4**（枯叶 8 瓶 SUPER 在路上喝光，华蓝补的 6 瓶 POTION 剩 4） | 同一份（POTIONx4）+ **ANTIDOTEx4**（解毒药，不是补血；枯叶 2 + 华蓝 3，路上用掉 1） |
| 球 | POKE_BALLx2 | x2 | x2 |
| 喷雾 | —（m14 没买） | 0（枯叶 3 + 华蓝 3 + 洞里捡 1，过洞时用光） | 0 |
| 等级 | CHARMELEON **34**（21/85）/ ODDISH 19 / RATICATE 22 / PIDGEY 13 | **CHARIZARD 37**（107/107）/ 19 / 22 / 13 | **CHARIZARD 39**（50/113）/ 19 / 22 / 13 |
| 招式 | `SCRATCH/CUT/EMBER/METAL_CLAW` | 同一套（CUT 在洞里没用上；37 级进化成 CHARIZARD） | 同一套 |
| 旗标 | 3 徽章 + `FLAG_DEFEATED_LT_SURGE`、`FLAG_GOT_TM34_FROM_SURGE`、`FLAG_FOUND_BOTH_VERMILION_GYM_SWITCHES`、`FLAG_HIDE_FAME_CHECKER_ERIKA_JOURNALS`（置位） | +**`FLAG_WORLD_MAP_LAVENDER_TOWN`**、**`FLAG_WORLD_MAP_ROCK_TUNNEL_1F`**、**`FLAG_HIDE_ROCK_TUNNEL_1F_REPEL`**（洞里捡的那颗球） | +**`FLAG_DEFEATED_ERIKA`**、**`FLAG_BADGE04_GET`**、**`FLAG_GOT_TM19_FROM_ERIKA`**、`FLAG_WORLD_MAP_CELADON_CITY`；**−`FLAG_HIDE_FAME_CHECKER_ERIKA_JOURNALS`**（ERIKA 的胜利脚本 `clearflag` 掉的 —— m14 的快照里它还在） |
| 图鉴 | 见 43 / 收 6 | 见 **49** / 收 7 | 见 **55** / 收 7 |
| 训练家 | 42（m14 快照的口径） | **49**（路上 7 条） | **56**（8 号路 + 道馆；视线绕行省掉了若干） |
| 用时 | 1396.6 s | **1516.0 s**（这一腿 119.4 s） | **1553.8 s**（这一腿 37.8 s；两腿合计 157.2 s） |

（独立夹具那几十跑的数字见 `/tmp/m1018/leg25/leg-report.json`：同样的形状，
从 m14 的末状态（L33/10452）起跑，m15 195.2 s、m16 60 s —— 与上面这一跑同量级。）

### 3.1 只有"连起来"才暴露的事（本片的主要收获）

1. **跳台是地图的连接件，不是装饰**：9 号路的西口袋与东半**只靠两个 `MB_JUMP_SOUTH` 相连**
   （§1.3 的有向 BFS）。分段测（`warp` 到 Route 9）永远看不到"必须站对格子按对方向"这一层。
2. **临时旗标的树是"每次地图加载"的重置**：出枯叶道馆那一步就把 (19,24) 长回来了；
   白屏回精灵中心再出门又把华蓝 (26,32) 长回来。两条腿的砍树都写在**每次走位**里。
3. **岩山洞的门是"三个半区 + 四段梯子"**：`reachable` 那台状态机不是绕路，是**洞自己的形状**
   （1F 的三个半区互不相通）；一次白屏回 10 号路精灵中心后，重进洞必须从第一个半区重走。
4. **场地中毒链（M710）是这段路的隐形开销**：洞里的 PICNICKER 系（ODDISH/BELLSPRUTE 的粉）
   会把队长毒上，之后 265 格 × 1 HP/4 步 = ~66 HP 白掉。端口/`debug_state` 不发布状态条件 ——
   驱动只能用"HP 掉了但中间没战斗"来发现它（新件 `cure_poison`）。
5. **"连按 A = SCRATCH"在这条路上是硬伤**：9 号路的四人小队（L18-21）一场要打 8-12 回合，
   换克制招（EMBER 对草/虫、METAL_CLAW 对岩）后一场只花 ~1/3 的血。这条不是地形，
   是**驱动自己**的问题（`battle_loop` 的设计假设），但只有在"又长又密的训练家路线"上才暴露。

### 3.2 这条腿**没有**做的事（对下一段有意义）

* **没领 HM05 FLASH**（Route 2 东楼的大木助手，条件"见过 ≥10"早满足）：本片没绕回常磐；
  端口里 `requires_flash` 只影响渲染半径（§1.4），所以洞里是"摸黑走完"的。要收的话是
  另一条腿（把常磐/2 号路那一趟接进来）。
* **没进紫堇镇的宝可梦塔**（剧情大节，M18 之后一直是已知简化：塔内 1F 可进、Fuji 剧情未建模）。
* **没打 10 号路南段的四名训练家/北段的两人**（视线绕行之后只剩 ERIKA 那条链上的）。
* **没用 REPEL 之外的喷雾升级版**（SUPER_REPEL 在紫堇/彩虹有货；本片买的是 100 步的 REPEL）。

## 4. 门控（都是**最终源码**这一版）

**两棵树的事实（先说清楚）**：本片的四道门与两次 playthrough 跑在**两棵**树上，
因为并发会话（M1017）在同一棵工作树里改 `crates/firered-app/src/{battle.rs,game.rs,move_anim.rs}`
与 `scripts/{visual_oracle.py,move_anim_sweep.py,move_animation_differential.py}` /
`tools/mgba/visual.lua`（只读的那个 `scripts/frlg.py` 上唯一的改动是本片 §2.1 那一条）：

| 门 | 跑在哪 | 结果 |
|---|---|---|
| `cargo test -p firered-app --lib` | **主树**（含 M1017 的 crates） | **1479 passed / 0 failed / 10 ignored**（49.9 s） |
| `cargo test -p firered-data --lib` | 主树 | **320 passed / 0 failed / 0 ignored**（2.0 s） |
| 视觉 oracle（全 **79** 场景，严格） | 主树 | **79/79 pass**、`strict_ok: true`、`calibration_ok: true`、`needs_review: []`、**920.4 s**；唯一非零仍是 **`battle_transition_trainer` 2 px**（老账，没有变差） |
| 内容回归 | 主树 | **37/37 pass**（54.8 s） |
| playthrough **跑 1 / 跑 2** | **隔离树**（`HEAD` 的 crates + 本片脚本，二进制 `target/release/firered-app` sha256 前 16 位 **`55c1c116a3ff3ec6`** = M1014 冻住的那一只） | 见下表 |
| **电池（21 阶段，最终源码 = 本片 + M1017 两片全部改动）** | **主树** | **全部阶段 PASS**、**54 分 53 秒**；其中 `oracle` 918 s（79 场景严格、唯一非零 `battle_transition_trainer` 2 px）、`playthrough` 1745 s（**16/16、452 战 / 17 白屏**，与两跑同一组数字）、`move_anim` 三层自检 PASS、`blocking` 只报表；证据 `/tmp/m1018/battery/`，日志 `/tmp/m1018/battery-run.log` |

**为什么 playthrough 在隔离树**：主树的二进制含 M1017 在飞的改动（招式动画的帧时序），
同一版脚本在主树上跑到 m06 时 `[forest]` 的梯子在 15 分钟里连吃白屏（现场：日志停在
`[forest] attempt 1/5 ended …`，同一时刻 `protocol.jsonl` 只剩 `step_frames 8` 的空转），
我这边**主动停掉了那一跑**（没有把它留成红）；按任务书"遇到被对方影响就在隔离树跑并注明"
的口径，playthrough 回到 M1013 的做法：`/tmp/m1018/iso` 是 `HEAD` 的整棵拷贝（crates
干净、scripts 用本片的），四道门里**不依赖驱动**的三道仍在主树上跑。
（隔离树与主树在 m14 之前的行为不同：主树/隔离树的 m14 末状态是 CHARMELEON L34 / 9412 钱，
M1016 那次是 L33 / 10452 钱 —— 二进制换了、RNG 流也跟着换。）

| playthrough | 结果 | 与上一版（M1016，14 个里程碑） |
|---|---|---|
| 跑 1 | **pass，16/16**（`reached` = m01…m16 全 16 个）、**battles 452**、**whiteouts 17**、**1553.8 s**；m15 这一腿 119.4 s、m16 37.8 s | 里程碑 14 → **16**；`battles` / `whiteouts` 是新链上的数字 |
| 跑 2 | **pass，16/16**（`reached` = m01…m16 全 16 个）、**battles 452**、**whiteouts 17**、**1556.8 s**；m15 这一腿 118.4 s、m16 38.4 s；与跑 1 逐字段一致 | 与跑 1 **逐字段一致**（同一份脚本、同一只二进制） |

**battles / whiteouts 怎么读**：两跑的 `battles` 是**报告里那个计数器**（`battle_loop`
与新的 `road_battle` 都会 +1），它含两段新腿里**沿途每一场**（含视线绕行失败的、含洞里
的野怪）；`whiteouts` 是游戏自己的计数器（每一次全灭）。两跑逐字段一样 ⇒ 这条链仍是
确定性的。

**变量与失败样本（诚实记账）**：见 §6 的证据清单（`leg1..leg25`：从"出枯叶道馆被门板
卡住"一直到"m15/m16 双绿"）。

## 5. 遗留（下一段从哪接）

1. **下一段（m17）从哪接**：m16 结束时玩家在彩虹市道馆 (6,5)，第四枚徽章 + TM19 到手。
   游戏自己摆出来的下一步是 **Saffron 的四座城门**（要茶：彩虹市百货/大楼的茶）→
   Saffron 道馆（SABRINA / 沼泽徽章）→ **火箭队游戏厅地下室**（Silph Scope）→
   紫堇宝可梦塔（Fuji / POKE FLUTE）→ 自行车道/沙湖 → 卡比兽。顺手的资源：
   * 彩虹市百货 2F 的货架（SUPER_POTION/REVIVE/SUPER_REPEL）与 4F 的进化石；
   * 游戏厅兑换所（ABRA 9 / CLEFAIRY 8 / DRATINI 18 …）—— 兑换怪的配招口径 M1013 已收；
   * 彩虹市的两棵砍树 (40,35)/(52,22) 本片已经在"封路"时砍过，但**临时旗标**意味着
     下一段要用就得重砍。
2. **`FLASH` 这条路没走**（§3.2）：下一段若要把 Route 2 的大木助手补起来
   （HM05 + 图鉴"见过 ≥10"的判定），会顺带把"常磐/2 号路"那一圈补上。
3. **视线锥只做了"矩形走廊"**：`sight_tiles` 不模拟遮挡（原作对视线做地图阻挡判定），
   所以绕行可能比真人多走几步；要收的话是"沿视线方向遇到障碍就截断"。
4. **中毒只能靠 HP 掉来发现**：`debug_state` 的 `party` 行没有状态条件字段
   （`status`）；补一个字段比"四瓶药各试一次"更干净（端口侧改动，属于下一片）。
5. **`battle_loop` 的"第 0 格招"**：本片用新的 `road_battle` 绕开了它（只在路上），
   但 `battle_loop` 本身仍是 m01–m14 的行为（它们靠这个假设过的）。要统一的话，
   是把 `best_move` 的挑招搬进 `battle_loop`，那会改到前面 14 段的历史轨迹 —— 另一片的账。
6. **队里三只杂鱼的等级没动**（ODDISH 20 / RATICATE 23 / PIDGEY 14）：它们是"全灭"的
   计时钟（队长一倒，三只各自 1-2 回合就倒，全灭计数 +1）。本片的梯子靠**重复**吃掉了
   这一点（每次全灭都保留经验、每场训练家都只算一次），没有去练级；后面的腿（Saffron
   的 SABRINA、沙湖）会更需要一张"把二线练起来"的牌。

## 6. 证据清单（都在 `/tmp/m1018/`）

| 路径 | 内容 |
|---|---|
| `logs/app-tests.log`、`logs/data-tests.log` | 两道单测门（主树：1479 / 320） |
| `oracle/`、`oracle.log` | 全 79 场景严格那一跑（79/79、非零只有 `battle_transition_trainer` 2 px，920.4 s） |
| `content/`、`content.log` | 内容回归 37/37（54.8 s） |
| `playthrough-1/`、`playthrough-2/`、`playthrough-*.log` | 两跑（隔离树）：`first-clear-report.json` / `first-clear-progress.json`；跑 1 的 `protocol.jsonl` 只在失败时保留（这个目录里的是绿色那两跑，所以没有 GB 级 trace） |
| `leg1..leg25/`、`leg*.log` | 开发期 25 跑（从"出枯叶道馆被门板卡住"到"m15/m16 双绿"）；`leg25/leg-report.json` 是 §3 那张表的来源 |
| `probe/graphs.py`、`graphs.json`、`graphs2.json`、`graphs3.json`、`grids*.txt` | 9 号路/岩山洞/彩虹市的地形探针（`get_map` 的实时网格 + npcs + warps，`grids.py` 带可读打印） |
| `probe/graph.py` | §1.3 的判据：把 ledges 按 `MB_JUMP_SOUTH` 加成有向边 → 西口到东口的两跳路径；不加边则 NO PATH |
| `probe/behgrid.py` | 离线复算 `assets/maps/*/map.bin` 的 metatile 行为/碰撞（跳台方向、梯子 0x61、门 0x60 的来源） |
| `probe/harness1516.py` | m15/m16 的独立夹具（用调试命令摆出 m14 末状态，只跑两条新腿）—— `leg*` 都是它 |
| `probe/tunnel_probe*.py`、`tunnel_probe*.log` | 洞内逐场战斗的血账（"一场训练家战 ~30-90 HP"与"换成克制招后 ~1/3"的判据） |
| `probe/road_probe*.py`、`road_probe*.log` | 6/5 号路 + 9 号路跳台的逐场血账（REPEL/中毒/喝药的判据） |
| `probe/gym_exit_probe*.py`、`bisect_exit.py` | 出枯叶道馆那一步的逐帧时间线（门板落点 (14,25)、`VAR_MAP_SCENE_VERMILION_CITY=2` 会让 `VermilionCity_OnFrame` 的 ExitSSAnne 场景把玩家走回墙里 —— 夹具因此钉 3） |
| `probe/celadon_probe.py` | 彩虹市 (40,34) 口袋的判据：(40,35) 那棵树是**唯一**地板（BFS 加 NPC 占位就 NO PATH） |
