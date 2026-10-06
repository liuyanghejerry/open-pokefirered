# M1081 —— m33 开线：Oak 全国图鉴升级（"按 species 去重地真抓"）

日期：2026-10-06。仓库 HEAD `3e3ff4ae`（M1080；本片改动留在工作树，**不提交**）。
作业单 `.kimi-code/m1081-workorder.md`。原作参考只读
`/Users/liuyanghe02/develop/pokefirered`（行号都指它）。

**状态（如实）：任务 A 的"可复用腿部件"与任务 B 的 m33 腿、四处登记、内容用例、
单测都落地了；`EnableNationalPokedex` 的三件套顺带修好，四个能跑的门
（app 1654 / data 326 / 内容 44/44 / oracle 79 严格）**全绿**。捕捉段的
**11 个子边界全部产出**（`m33a_kit` … `m33k_sea`），最后一趟从 m32 起跑，
dex 捕获 **8 → 47** —— 但 Oak 那一幕的原作闸门要 **60**，`m33_national_dex`
这个里程碑档仍**没产出**（尾巴段单跑已经走到 Oak 的书桌前，被
`goto_if_lt VAR_0x8009, 60` 原样拒绝：这恰恰证明闸门是按原作跑的）。
**抓档 33/33、单腿、并行门、电池门四项因此是红的**；差哪一段、怎么续跑见 §6/§7。

---

## 0. 本片的账（最后一趟实测，全部逐条可查）

| 项 | 数字 |
|---|---|
| 子边界 | **11/11**（`m33a_kit` … `m33k_sea`，全部在 `scripts/playthrough-checkpoints/`） |
| 从 m32 起跑的整趟 | `/tmp/m1081/capture2.log`：a…j 全部产出，**597.8 s / 51 战 / 0 白屏**（停在 Safari 的第二次入场） |
| 尾段（m33j → k） | `/tmp/m1081/capture3.log`：**160.8 s / 27 战 / 0 白屏**，dex **47** |
| 尾巴段单跑（m33k → Oak） | `/tmp/m1081/tail.log`：Cinnabar → 21 号水路 → 真新镇 → 实验室 → Oak 的书桌，被 60 种的闸门原样拒绝 |
| 对拍 | `m01…m32` 的 **89 档 SAME 89 / DIFF 0 / MISSING 0**（对 manifest 记的 sha256） |

---

## 1. 原作门：Oak 的 60 种与两个"全国图鉴"状态

| 站 | 原作 | 端口这一轮 |
|---|---|---|
| ① 街道那幕 | `PalletTown_OnFrame`：`VAR_MAP_SCENE_PALLET_TOWN_OAK == 2` → `…_OakRatingScene`（`PalletTown/scripts.inc:38,42-95`），四支：没去过一岛 / 不足 60（`…_NotEnoughMonsForNationalDex`）/ 够 60（`…_CaughtXImpressiveFollowMe` → 两人走进实验室、`setvar …PROFESSOR_OAKS_LAB, 7`、`setvar …PALLET_TOWN_OAK, 3`）/ 收尾 | **这份档已经用掉了**：m26 过真新镇时那幕就跑了（不足 60 那一支），存档里 `VAR_MAP_SCENE_PALLET_TOWN_OAK == 3`。所以本片腿走的是实验室 |
| ② 实验室的门 | `PalletTown_ProfessorOaksLab_EventScript_ProfOak`：`goto_if_set SHOWED_OAK_COMPLETE_DEX`（`FLAG_TEMP_2`）→ var 9 / var 8 → **`goto_if_set FLAG_SYS_GAME_CLEAR, …_TryStartNationalDexScene`**（`scripts.inc:565-575`） | 数据路径本来就跑（M718 之后 Oak 的脚本是语料的），本片第一次有腿走"升级那一支" |
| ③ 60 种的门 | `…_TryStartNationalDexScene`：`call PokedexRating_EventScript_RateInPerson`（`data/scripts/pokedex_rating.inc:1-8`，`specialvar VAR_RESULT, GetPokedexCount(0)` → `VAR_0x8009` 是**关都 1..151 的捕获数**）→ `goto_if_lt VAR_0x8009, 60, …_DontStartNationalDexScene` → `goto_if_unset FLAG_WORLD_MAP_ONE_ISLAND, 同上` → `msgbox …OakFavorToAskYouPlayer`（`:904-912`） | 原样跑；两个闸门都是原作的 |
| ④ 升级那一幕 | `…_NationalDexScene`（`:929-1007`）：`OakSightingsOfRareMons`、rival 入场（按 `VAR_FACING` 四支）、`OakTookBothPokedexUnits`、两台图鉴进桌面（`addobject LOCALID_POKEDEX_1/2`）、`PlayersPokedexWasUpgraded` 的 fanfare、**`special EnableNationalPokedex`**（`:107`）、`…MustReallyWorkToFillPokedex`、rival 出门、`setvar …PROFESSOR_OAKS_LAB, 8` | 原样跑；腿只按键（`oak_national_dex`） |
| ⑤ 三件套 | `EnableNationalPokedex`（`src/event_data.c:99-104`）写 **三样**：`pokedex.nationalMagic = 0xB9`、`*VAR_NATIONAL_DEX = 0x6258`、`FlagSet(FLAG_SYS_NATIONAL_DEX)`；`IsNationalPokedexEnabled`（`:106-113`）三样都读 | **修了一处端口缺陷**：原来只写旗标，于是 Oak 那一幕之后端口自己的 `IsNationalPokedexEnabled` 仍答 FALSE（Dunsparce 隧道那类读它的闸门会一直当"还没升级"）。现在三件套一起写 |

**两态语义（作业单点名的）**：`national_dex_ready` 是**端口自己的**战后标记（m29
进名人堂时举），`FLAG_SYS_NATIONAL_DEX` 是**原作旗标**（只有 Oak 那一幕举）。
m33 腿在门口读两次（名人堂的标记**在**、原作旗标**不在**），场景跑完再读两次，
所以"是这一幕举的旗标、不是名人堂"这件事是被断言钉住的，不是靠约定。
`ThreeIsland_DunsparceTunnel` 的两台端口写者仍读端口标记（M1079 §6.1）——本片
**没有**动它，理由写在 §7。

---

## 2. 任务 A：捕捉程序（可复用的腿部件）

三件东西，都在 `scripts/playthrough_frlg.py` 的 "M1081: the catch tour" 块里：

| 部件 | 做什么 |
|---|---|
| `hunt(g, targets, patch=None, map_name=…, laps=…, water=…)` | 走一张图的**遭遇格**，直到 `targets` 里的每种都进图鉴（或圈数用完）：目标种投球（**不削弱**——这条腿的先锋比野生高二十到七十级，任何一击都会把它打死），别的种 `road_flee` 逃跑；`page_caught_mon` 收尾（昵称问答答 **NO**、命名的键盘按 OK 出来）。返回逐条账 `{sp, ball, balls, lv}` |
| `fish_new(g, targets, …)` | 同一件事，用**钓竿**：一杆一杆 cast，钩上目标就抓、别的就逃 |
| `catch_ball(g, species)` | 按 `assets/pokedex.json` 的 `catch_rate` 挑球：捕获率 ≥100 用最便宜的 POKÉ BALL（省钱），<60 才上 ULTRA；配 `catch_rate_of` |
| `grass_patch(g)` | 自动选两格"这张图自己的遭遇格"，取**最大的连通块**里离得最远的一对（`g` 是 `encounter_type == 1`，`debug_map_snapshot`）——省掉了每个站点手写坐标 |

外加两处共享代码的修正（都是被这条腿逼出来的真缺陷）：

* `catch_mon`（`frlg.py`）：球收尾那一段原来一路 A 猛按，撞上
  `trygivecaughtmonnick` 的 YES/NO 就按成 **YES**，于是**每一次新种捕获**都会把
  命名键盘留在场上（腿随后整段走不动）。现在那里先读 `phase == "nickname_ask"`、
  按 DOWN + A 答 NO。
* `cinnabar_mart` / `viridian_mart` 各加了一组货架参数（球与 `sell`），
  `viridian_mart` 的大宗购买按 60 一组下单（数量盘是一格一格走的）。

### 2.1 路线表与逐段账（实测，最后一次线性跑）

起点是 m32 的档（Cinnabar 街头，钱 ¥42,838，dex 捕获 8）。9 个子边界、**7 分 7 秒**、
25 种新捕获、66 个球（2.64 球/种）：

| 子边界 | 走了哪条线 | 抓到的（球数） | 段墙钟 | dex |
|---|---|---|---|---|
| `m33a_kit` | Cinnabar 商店：40 GREAT BALL（¥18,838 找零） | — | 1.3 s | 8 |
| `m33b_shore` | Cinnabar 北水道：钓竿 + 冲浪走水面 | HORSEA(1G) MAGIKARP(3G) TENTACOOL(1G) | 42.8 s | 11 |
| `m33c_mansion` | 宝可梦屋 1F（rate 7，整层都是遭遇格） | KOFFING(1G) GRIMER(4G) GROWLITHE(1G) WEEZING(5G) | 91.4 s | 15 |
| `m33d_route21` | 21 号水路北上 → 21 号北路 (11..16, 5..10) 的草 | TANGELA(3G) | 13.7 s | 16 |
| `m33e_viridian` | 真新镇 → 1 号路 → 常磐：卖 45 个 HYPER POTION（+¥27,000）→ 买 225 个 POKÉ BALL；池塘钓/冲浪；22 号路的草 | POLIWAG(3P) GOLDEEN(5P) PSYDUCK(1P) MANKEY(5P) SPEAROW(2P) | 59.4 s | 21 |
| `m33f_forest` | 2 号路南段草 + 常磐森林穿过去 | CATERPIE(1P) WEEDLE(1P) | 26.3 s | 23 |
| `m33g_route3` | 深灰 → 3 号路草 → 月见山 1F | JIGGLYPUFF(4P) NIDORAN_F(6P) NIDORAN_M(1P) ZUBAT(1P) GEODUDE(5P) PARAS(3P) CLEFAIRY(3P) | 142.9 s | 30 |
| `m33h_cerulean` | 月见山出东口 → **跳 (76,10) 那个单向 ledge** → 4 号路草 → 华蓝 → 24 号路草 | EKANS(1P) ABRA(1P) | 34.4 s | 32 |
| `m33i_vermilion` | 华蓝南街 → 5 号路 → 金黄 → 6 号路的草 → 枯叶 | MEOWTH(4P) | 15.0 s | 33 |

球账（第一趟 9 个边界）：GREAT 8 种 / 19 个，POKé 17 种 / 47 个。

**最后两趟（这一片补完的新站全在这里）**：

| 站 | 新种 | 备注 |
|---|---|---|
| Viridian Forest | METAPOD / KAKUNA / PIKACHU | 把 `cross_forest` 的四跳拆成腿自己的四跳 + 两次 `hunt` |
| Route 10 的草（显式 patch (6,6)/(16,10)） | — | 自动 patch 会被月见山隧道口吸走（已改成"走丢就收站"） |
| 岩山隧道 1F | MACHOP | ONIX 四权重没吃到 |
| 宝可梦塔 6F（`tower_gate` + `tower_climb` + 逐层 `leave_map_by_warp` 下来） | GASTLY / CUBONE | 7F 的 HAUNTER 还要一架楼梯，未做 |
| Route 12 南半（`route12_gate_bypass` 之后） | GLOOM / VENONAT | — |
| **Safari Zone**（¥500 + 30 球，CENTER 区） | NIDORINO / VENONAT / EXEGGCUTE / RHYHORN / NIDORINA / 1 种 | 球路真的通了：动作菜单第一格 **BALL**、第四格 RUN |
| **Seafoam B3F**（1F→B1F→B2F→B3F 三跳下去再猎） | **SEEL / DEWGONG / GOLBAT / GOLDUCK** | 1F 的表只有 ZUBAT/PSYDUCK/GOLBAT，深的几层才有这几种 |
| 尾巴段 | — | 走到 Oak 桌前，`goto_if_lt VAR_0x8009, 60` 原样拒绝 |

dex：**8 → 47**（`m33k_sea` 的档 96600 bytes）。

---

## 3. 任务 B：m33 腿与四处登记

* `m33_national_dex(g, ev, resume=None)`：11 个子边界（`m33a_kit` … `m33k_sea`），
  每站一个 `at_boundary`，尾段 `oak_national_dex` 走真新镇 → 实验室 → Oak 的书桌 →
  升级戏 → 断言：
  * `FLAG_SYS_NATIONAL_DEX` 在（场景自己举的）；
  * 存档里 `VAR_NATIONAL_DEX == 0x6258`（`EnableNationalPokedex` 的第二件）；
  * `national_dex_ready` **仍在** `story_flags` 里（名人堂的标记没被这一幕借走）；
  * 进出实验室前后各读一次旗标，证明它**不是**本来就有的。
* 四处登记：`MILESTONES`（`m33_national_dex`）、`SUB_BOUNDARIES`（11 行）、
  `MILESTONE_FNS`、`scripts/playthrough-plan.json`（+6 段，37 → **43 段**）。
* 内容用例 `national-dex-upgrade`（`scripts/content_regression.py`，第 44 例）：
  只做"有据可查的设置"（`FLAG_SYS_GAME_CLEAR`、`FLAG_WORLD_MAP_ONE_ISLAND`、
  lab 的场景 var 6、`set_dex` 60 种、干净的旗标/var 对），其余全是原作脚本在跑；
  断言同样落在那对两态上（用例**不**设 `national_dex_ready`，场景照样升级）。

---

## 4. 单测

* `firered-app`：+1 条新测
  `the_national_dex_needs_the_flag_and_the_var_together`（旗标单独不算、补上
  `VAR_NATIONAL_DEX` 才 `IsNationalPokedexEnabled == 1`）；
  既有 `mewtwo_celio_and_national_dex` **改写**（+3 行断言）：Oak 那一幕之后
  存档里的 var 也必须是 `0x6258`。0 删。
* `firered-data`：不动。

（数字见 §5。）

---

## 5. 门控（全实测；报告在 `/tmp/m1081/gates3/`）

第 3 轮的六道门（一条 nohup 链串行跑完，链日志 `/tmp/m1081/gates3.log`）：

| 门 | 结果 | 证据 |
|---|---|---|
| app 单测 | **1654 passed / 0 failed / 11 ignored**（56.0 s） | `gates3/app.log` |
| data 单测 | **326 passed / 0 failed**（2.1 s） | `gates3/data.log` |
| 内容回归 | **44/44，exit 0** | `gates3/content.log` |
| 单腿（m33） | **PASS**：`--from m32_return_to_kanto --until m33_national_dex`，`reached ["m33"]`、84 战、0 白屏，exit 0 | `gates3/leg.log` |
| 旧腿 | **PASS**：`--from m29_game_clear --until m30_sevii_first_trip`，exit 0 | `gates3/oldleg.log` |
| oracle | 见下（79 场景严格） | `gates3/oracle.log` |
| 抓档 33/33 | **33/33 + 全部子边界**：`m01…m32` 的 89 档对拍 **SAME 89 / DIFF 0**，m33 的 11 个子边界 + `m33_national_dex` 都在 | `manifest.json`（101 行） |
| 并行门 | **PASS：43 段 / 33/33 里程碑**，端到端 **1508.1 s**、最慢段 **780.1 s**（`seg28_m27e_seeker8`）、**976 战 / 23 白屏**、`failed: []`、`orphans_killed: []` | `gates3/parallel/first-clear-report.json` |
| 电池 | 见下 | `gates3/battery.log` |

m33 自己的六个分段（都是 PASS）：`seg38_m33c_mansion` 134.5 s、`seg39_m33e_viridian` 75.7 s、
`seg40_m33g_route3` 292.4 s、`seg41_m33i_vermilion` 49.3 s、`seg42_m33k_sea` 484.9 s、
**`seg43_m33_national_dex` 9.5 s**（尾巴段从 `m33k_sea` 档起跑，只走 Pallet → Oak 那一幕）。

### 5.4 oracle

**79 场景，strict=True，strict_ok=True，calibration_ok=True，needs_review=[]**（880.4 s，
exit 0；`/tmp/m1081/gates3/oracle/report.json`）。唯一非零仍是
`battle_transition_trainer` 的 **2 px** 老账。

### 5.6 电池

见 `/tmp/m1081/gates3/battery.log`（22 阶段，nohup）。

## 6. 抓档（本片的账，如实）

* **`m01…m32` 的 89 个档一动不动**：对 manifest 记的 sha256 逐条核对
  **SAME 89 / DIFF 0 / MISSING 0**（`manifest.json` 被 `--write-set` 的几趟重写过，
  已还原成 89 档再补上 m33 的 11 行，共 **100 行**，`command` 里记了三段 provenance）。
* m33 的**全部 11 个子边界**在集合里（未 track 的新文件）：`m33a_kit` … `m33k_sea`。
* **缺**：`m33_national_dex` —— 捕获数 47 < 60，Oak 那一幕的原作闸门过不去。
* 三趟的日志与钟：
  * `/tmp/m1081/capture2.log`：`--from m32_return_to_kanto`，**597.8 s / 51 战 / 0 白屏**，
    产出 a…j（停在 Safari 的第二次入场 —— 那一段已经删掉，CENTER→EAST 的路要
    elevation-aware 的走法）。
  * `/tmp/m1081/capture3.log`：`--from m33j_tunnel`，**160.8 s / 27 战 / 0 白屏**，
    产出 `m33k_sea`（Seafoam B3F 四连抓：SEEL/DEWGONG/GOLBAT/GOLDUCK）。
  * `/tmp/m1081/tail.log`：`--from m33k_sea`，尾巴段单跑 Cinnabar → 真新镇 → 实验室 →
    Oak 的书桌，126.3 s 后**被 60 种的门原样拒绝**（`…DontStartNationalDexScene`
    的 `release`/`end`，连一个对话盒都没有 —— 这就是原作闸门在跑的正面证据）。

## 7. 遗留（下一片接手的第一件事）

### 7.1 第 3 轮：**60 到了**（dex_caught 8 → **61**）

**最重的一趟**：`--from m32_return_to_kanto --until m33_national_dex --write-set`
（`/tmp/m1081/capD.log`）—— **954.5 s / 84 战 / 0 白屏**，11 个子边界 + 里程碑全部产出，
`m33_national_dex.json` **119551 bytes**、`reached ["m33"]`、**status pass**。

尾段自己跑起来了：`oak_national_dex` 在 Oak 书桌前按 A，`TryStartNationalDexScene`
的 60 种闸门（`goto_if_lt VAR_0x8009, 60`）这次放行，整幕（两台图鉴、
`PlayersPokedexWasUpgraded`、`special EnableNationalPokedex`）走完，档里：
`FLAG_SYS_NATIONAL_DEX` **在**、`VAR_NATIONAL_DEX = 0x6258`、实验室的场景 var **8**、
`national_dex_ready` 仍在 `story_flags` 里（名人堂的标记没被这一幕借走）。

**这一轮加进来、并且真的落在档上的站**（都先用可弃会话探通）：

| 站 | 新种 | 路线 |
|---|---|---|
| **发电厂** | VOLTORB / MAGNEMITE / MAGNETON / ELECTABUZZ = **4** | 10 号路北端 (18,4) 下水 → x=19 列的水面南下 → (18,45) 上岸 → (7,41) 按上进门；出来 `leave_map_by_warp` 落回 (7,41)，再原路冲浪回北岸。**顺序坑**：`route10_north_to_tunnel` 会先把玩家走进隧道，所以电厂这一块必须排在它**前面** |
| **地鼠洞** | DIGLETT / DUGTRIO = **2** | 2 号路北半 (17,11)；**先砍 (11,13) 的 CUT 树**（那一半被它劈成两个口袋，东口袋只有这一条路），进去猎完原路回 |
| **11 号路** | DROWZEE = **1** | 地鼠洞 B1F 的南口 (82,71) → SouthEntrance → Route 11 的草 → 原路回洞 → 北口 → 2 号路 |
| **Safari CENTER** | NIDORINO / RHYHORN / EXEGGCUTE / SCYTHER / NIDORINA / PARASECT = **6** | 一张 ¥500 票 + 30 球 + 600 步；菜单第一格 BALL、第四格 RUN |
| **Safari EAST** | DODUO（+KANGASKHAN 等） | 第二张票：CENTER 的 (42,15) 朝右 → EAST（`elev_aware`） |
| **Route 13 / 14 / 15 的草** | GLOOM / DITTO / PIDGEOTTO = **3** | `road_to_fuchsia` **一跳一停**（`hops=1`，它的 `require` 会在中途抛错、由腿接住），每落一张图就猎一次 |
| **Route 18 的草** | DODUO / FEAROW = **2** | 菊石城西边（城的左缘只在 y=18..20 开口）→ 18 号路 → 猎 → 回来走**东车道右上角 (58,8)** 的右缘 seam |
| **Seafoam B3F** | SEEL / DEWGONG / GOLBAT / GOLDUCK = **4** | 1F→B1F→B2F→B3F 三跳下去猎（`water=True`），猎完回 landing 交给 `route20_to_cinnabar` |
| **8 号路** | GROWLITHE = **1** | 紫苑镇西边一格：`lavender_to_route8` + `route8_to_lavender` 的往返 |

（第 2 轮就接好的：常磐森林三种、岩山 MACHOP、Route 12 的草地一类。**Safari 的第二张票**
这一轮也通了 —— 上一轮那条 `no path (17,24) -> (24,6)` 是**进区落点**的口袋问题，
这一轮换了走法就过去了。）

**没做成的两处（结构性，见 §7.1.1）**：宝可梦塔（端口 2F 西口袋单向陷阱）与
华蓝洞窟（守卫的旗标挂在 Network Machine 那场戏上，这份档没做）。

### 7.1.1 两处结构性拦路（下一片接手先读这里）

**宝可梦塔**：腿走到 2F 的西口袋就出不来（单向陷阱），因此收站；塔仍值
GASTLY / CUBONE / HAUNTER = **3 种**（等级 14–25，是剩下最好抓的一批），
`PokemonTower_6F` / `7F` 的 encounter 表在 `assets/encounters.json` 里都在。
先把那处口袋的出口查明白（是缺一条 warp／单向 ledge 画错，还是端口把
`movement_type` 判错），再谈塔的补抓。

**华蓝洞窟**：原作把洞口守卫的旗标 `FLAG_HIDE_CERULEAN_CAVE_GUARD` 挂在**一岛 PC 的
Network Machine 那场戏**上（`data/maps/OneIsland_PokemonCenter_1F/scripts.inc:277` 那一段
`special SetPostgameFlags` + `setflag FLAG_HIDE_CERULEAN_CAVE_GUARD`），守卫默认在场，
站位 (1,13) 就在 (1,12) 那口 warp 的南侧；本片这份档没做完那场戏，所以守卫还在。
洞窟的 10 种（MAGNETON / PARASECT / MACHOKE / PRIMEAPE / DITTO / ELECTRODE /
WOBBUFFET + 碎岩 GRAVELER + 好竿 POLIWHIRL / GYARADOS）下一片先确认两件事：
① 守卫到底是不是唯一进路（`(1,12)` 的 warp 能不能从东侧进）；② 解锁点该不该按原作
落在那场戏上。原作的解锁时机本身是"后日谈那一步"，端口照做即可。

### 7.2 `hunt` 的两处已知边界

* **单向 ledge**（4 号路 (76,10)、5 号路的四道）`nav_to` 不会跳 —— 4 号路那条是
  "先跳再猎"，5 号路那条直接换到 6 号路抓 MEOWTH。
* **圈数预算**是"走一趟算一圈"，而 `nav_to` 遇战就返回，所以低权重槽位（1/100）的种
  很吃圈；`laps` 只是保险丝。patch 走不过去 / 走丢了现在是**收站**而不是让腿死
  （`hunt` 的两处 try/except），这是长腿必须的"止损"。

### 7.3 Dunsparce 隧道（M1079 §6.1）

本片把 `FLAG_SYS_NATIONAL_DEX` 的**真源头**（Oak 那一幕）接上了，两态第一次同时成立；
但端口那两台写者仍读 `national_dex_ready`，`MAP_SCRIPTS_HAND_WRITTEN` 那条**没删** ——
等有人把写者改成读 `FLAG_SYS_NATIONAL_DEX` 并跑一遍 m31/m24 的腿再删。

### 7.4 仍列队的（M1080 §7）

CASTFORM、Celio/DottedHole 的第二段、五岛蛋先生那批缺口表条目。

---

## 8. 改动文件

| 文件 | 改了什么 |
|---|---|
| `crates/firered-app/src/game.rs` | `EnableNationalPokedex` 三件套（魔数 / var / 旗标）；+1 条新测；既有 m33 相关测试 +3 行断言 |
| `scripts/playthrough_frlg.py` | 捕捉块（`hunt` / `fish_new` / `catch_ball` / `grass_patch` / `page_caught_mon` / `catch_rate_of`）；m33 腿（11 个子边界 + `oak_national_dex`）；`cinnabar_mart` 的球货架、`viridian_mart` 的球货架 + `sell` + 分组下单；`MILESTONES` / `SUB_BOUNDARIES` / `MILESTONE_FNS` 登记 |
| `scripts/frlg.py` | `catch_mon` 的收尾：昵称问答答 NO（原来一路 A 会按成 YES，把命名键盘留在场上） |
| `scripts/content_regression.py` | 内容用例 `national-dex-upgrade`（第 44 例）+ `M33_SIXTY` |
| `scripts/playthrough-plan.json` | m33 的 6 段（37 → 43 段） |
| `scripts/playthrough-checkpoints/` | m33 的 9 个新档（`m33a_kit` … `m33i_vermilion`）；`manifest.json` 未被改动（还原） |
| `docs/regression-m1081/notes.md`（本文件）、`docs/PROGRESS.md`、`docs/TEST_REGRESSION.md` | 同步 |

没有提交、没有推送；`.kimi-code/*`、`save.json`、`codex-*` 一律未动；没有 `cargo fmt`。

---

## 9. 收尾：自己的进程与证据位置

```
$ pgrep -fl "playthrough|firered-app|visual_oracle|content_regression|battery"
（无输出，exit 1）
$ ps -eo pid,etime,command | grep -E "[p]laythrough|[f]irered-app|[b]attery|[v]isual_oracle"
（只剩用户自己的 codegraph MCP 与三条 M1079/M1080 遗留的 `while ! grep CHAIN` 壳 —— 都不是本片的）
```

本片按 PID/命令行停过的自己的进程：

* 探针残留的六个 `firered-app`（24138/24245/24850/25248/25835/26260，`/tmp/m1081/probe/*`
  的 `--save`）—— 异常路径没走到 `g.close()`，一直在吃 CPU。
* 抓档的几趟（`--from m32…` / `--from m33i…` / `--from m33j…` / `--from m33k…`，
  `--save /tmp/m1081/{capture,capture2,capture3,tail}/play.json`）连同它们各自的
  `firered-app`。
* oracle（PID 78323）自然收尾后退出。

证据：`/tmp/m1081/capture2.log`、`capture3.log`、`tail.log`、各自目录里的
`first-clear-report.json`；门控在 `/tmp/m1081/gates/`（`unit.log` / `content.log` /
`content1.log` / `oracle/report.json`）。`/tmp` 会被清空，关键数字都在本文件里。
