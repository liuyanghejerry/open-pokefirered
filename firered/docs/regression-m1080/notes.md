# M1080 —— m32 开线：回关都收尾（Bill 送船 + 红莲的 ReturnFromSeviiIslands）

日期：2026-10-06。仓库 HEAD `4c4eb6ba`（M1079；本片改动留在工作树，**不提交**）。
作业单 `.kimi-code/m1080-workorder.md`。原作参考只读
`/Users/liuyanghe02/develop/pokefirered`（行号都指它）。

**状态：原作链五站全部落地；m32 新腿 + 一条 `sevii-return-to-kanto` 内容用例；
app 1650 → **1653**（+3 条新测、0 删）、data 326 不动；顺带修掉两处"进门即清旗标"
的双击火（其中一处正是本片腿的第一个拦路虎）。门控见 §5，抓档见 §6。**

---

## 1. 原作链：从一岛 PC 的门到红莲街头

逐条核过的原作链（本次要接的一段）：

| 站 | 原作 | 端口本轮动的 |
|---|---|---|
| ① 一岛 PC 的四格 | `OneIsland_PokemonCenter_1F/map.json` 的 coord events：x=12、y=6..9 四格 `trigger`，门 `VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F == 2`（**正是 m31 把 METEORITE 交给 Daddy 留下的那个值**）；每格 `lockall` + `setvar VAR_TEMP_1, 1..4` 后 `goto …_LeaveOneIslandScene`（`scripts.inc:413-437`） | 本来就跑（M1079 接进 `run_coord_script` 的四格白名单）；本片**第一次有腿走它** |
| ② 过场 | `…_LeaveOneIslandScene`（`scripts.inc:439-490`）：BILL 的"!"、`msgbox …_BillOhHeyPlayer`（"Oh, hey!"）、按 `VAR_TEMP_1` 的四支走位、`BillWeGotItDone`/`CelioJobWentQuick`/`BillYouveLearnedALot`/`CelioOhReallyEhehe`、`BillWeShouldHeadBackToKanto`、`CelioPromiseIllShowYouAroundSometime`、两人出门走位，然后 `setflag FLAG_HIDE_ONE_ISLAND_POKECENTER_BILL` + `setvar …PC…, 3` + `clearflag FLAG_HIDE_CINNABAR_BILL` + `setvar VAR_MAP_SCENE_CINNABAR_ISLAND, 3` + `VAR_0x8004 = SEAGALLOP_ONE_ISLAND`、`VAR_0x8006 = SEAGALLOP_CINNABAR_ISLAND` + `goto EventScript_SetSail` | 原样跑，腿只按键 |
| ③ 渡轮 | `EventScript_SetSail`（`data/scripts/seagallop.inc:93-100`：`fadescreen FADE_TO_BLACK` + `special DoSeagallopFerryScene` + `waitstate`）→ `sSeag[SEAGALLOP_CINNABAR_ISLAND] = { MAP_CINNABAR_ISLAND, 0x15, 0x07 }`（`src/seagallop.c:72`） | 原样跑。**落点是红莲街头 (21,7)**，不是枯叶港：这趟船的目的地就是红莲 |
| ④ 红莲街头的收尾 | `CinnabarIsland_OnFrame` 的 `VAR_MAP_SCENE_CINNABAR_ISLAND, 3` 行 → `…_ReturnFromSeviiIslands`（`data/maps/CinnabarIsland/scripts.inc:63-74`）：`CinnabarIsland_Text_IfYouHaveTriPassYouCanGoAgain`（"…you can always take a ferry there from VERMILION PORT"）→ `applymovement …_Movement_BillExit`（六步下码头）→ `removeobject LOCALID_CINNABAR_BILL` → `setvar VAR_MAP_SCENE_CINNABAR_ISLAND, 4` → `setflag FLAG_HIDE_TWO_ISLAND_GAME_CORNER_LOSTELLE` + `clearflag FLAG_HIDE_LOSTELLE_IN_HER_HOME` | 原样跑（图的 OnTransition 在 var 3 时把 BILL 摆到 (21,8)，正对落点） |
| ⑤ 菜单门 | `EventScript_ChooseDestFromOneIsland`（`data/scripts/seagallop.inc:3-13`）：`goto_if_ge VAR_MAP_SCENE_CINNABAR_ISLAND, 4, …VermilionAllowed` → `multichoice MULTICHOICE_SEAGALLOP_V23` = **VERMILION** / TWO ISLAND / THREE ISLAND / EXIT（< 4 时是 `MULTICHOICE_ISLAND_23` = TWO ISLAND / THREE ISLAND / EXIT） | 原样跑；本片把"哪张表"变成可断言的东西（§2.2） |

**一句话**：这五站现在全是数据自己的脚本，腿只负责走位与按键。

**作业单里那句"一岛港坐船回 VERMILION"的落点**：`LeaveOneIslandScene` 自己那趟船是
`SEAGALLOP_ONE_ISLAND → SEAGALLOP_CINNABAR_ISLAND`，按 `sSeag` 落在**红莲街头**；
VERMILION 是**下一趟**的菜单行（var 4 之后才出现），也就是 `ReturnFromSeviiIslands`
那场戏亲口念出来的那一行（"…you can always take a ferry there from VERMILION PORT"）。
本片按原作走：腿跑到红莲街头，VERMILION 行由 **content 用例**走满（`OneIsland_Harbor`
的水手菜单读行文本 → 选 VERMILION → 落 `VermilionCity (23,32)`），门本身由
**app 单测**钉住（§3）。§7 记了这条判断的出处。

---

## 2. 改前改后（逐条）

### 2.1 `revealed_on_entry`：Joyful Game Corner 的痞子出表（**本片腿的第一个拦路虎**）

`TwoIsland_JoyfulGameCorner => ["FLAG_HIDE_TWO_ISLAND_GAME_CORNER_BIKER"]` 这条是
M1079 之前的替身（那时房间的戏还是手写的，"进门即现"是替代品）。M1079 让整场戏从
数据跑之后，它成了**双击火**：戏里 `removeobject` 把旗标举起来（`RemoveObjectEventBy-
LocalIdAndMap`，`src/event_object_movement.c:1520-1528` 自己就 `FlagSet`），而
"进门即清"把它按回去 —— 痞子的模板格 (5,8) 是**房间唯一的 warp**，于是"交完月之石
再进门"的玩家会被他堵在门里出不来。

实测账（本片 take-1，`/tmp/m1080/leg.log`）：从 m31 档（(5,6)）往下走一格就是不
warp，`enter_warp` 试了上下左右四向、`Replan: plan stale: warp (5,8) expected
TwoIsland`。删掉这一行后同一条腿直接过（§4）。删的依据是 M1079 自己的做法
（§2.4"要删的手写替身（防双击火）"）与 `assets/flags.json` 的 `new_game_set`
（`EventScript_ResetAllMapFlags`，`data/event_scripts.s:1038` 已经把旗标置上，
数据侧的 `addobject` 本来就不看旗标）。

### 2.2 红莲的三个旗标出表（同一形状，本片腿落点直接踩到）

`CinnabarIsland => [FLAG_HIDE_CINNABAR_BILL, FLAG_HIDE_CINNABAR_SEAGALLOP]` 与
`CinnabarIsland_PokemonCenter_1F => [FLAG_HIDE_CINNABAR_POKECENTER_BILL]` 同样过时：

* `FLAG_HIDE_CINNABAR_BILL` 的三个清点都在数据里 —— Blaine 战
  （`CinnabarIsland_Gym/scripts.inc:62`）、PC 那场戏（`CinnabarIsland_PokemonCenter_
  1F/scripts.inc:46`）、本片这趟送船（`OneIsland_PokemonCenter_1F/scripts.inc:484`）；
* `FLAG_HIDE_CINNABAR_POKECENTER_BILL` 由码头的拒绝支清（`CinnabarIsland/scripts.inc:
  161-170`）、由 PC 那场戏置上；
* 船（`FLAG_HIDE_CINNABAR_SEAGALLOP`）是场景自己的 `addobject LOCALID_CINNABAR_
  SEAGALLOP`（`CinnabarIsland/scripts.inc:193`）拿出来、`setflag`（:203）收回去。

"进门即清"于是把两场戏收尾的 `removeobject` 又抹掉：BILL 与那条船会在**每次**回红莲
时重新站在码头上。本片腿落地正好踩在这条码头上，`cinnabar_return_scene` 的断言
（"BILL 的 removeobject 之后码头与船都不在"）第一次就把它抓出来了
（`/tmp/m1080/tail6.log`：`left somebody on the pier: [… 'sprite': 'seagallop', x: 23, y: 7]`）。
删除后：m26（Blaine 之后 Bill 在街头那场戏）、m30（从 PC 出海）与 m32 三条腿全过
（§5）。**保留在表里的**仍是那几处端口确实没有数据场景的：OAK 的实验室/冠军房、
四个脚本型对手、二岛街上那三位、四岛 rival、Lorelai 的娃娃、Selphy 一家的住处。

### 2.3 调试面：`mchoice.items`（`Multichoice::row_labels`）

`mchoice` 原来只有 `rows`（行数）与 `cursor`。菜单门的两张表**只差一行**
（`ISLAND_23` 三行 vs `SEAGALLOP_V23` 四行，前者没有 VERMILION），行数能数、
"哪张表"说不清 —— 于是给调试面补上行的**文本**（`MultichoiceRow::label`，
`assets/multichoice.json` 的原字符串）。只加调试面、不动任何游戏行为；两条 golden
轨迹（`assets/golden/sight.jsonl` / `smoke.jsonl`）里没有 `mchoice` 帧，无需重生成。
一条新单测直接读它（§3 的菜单门测试），腿与内容用例也都用它。

### 2.4 腿与登记

* `scripts/playthrough_frlg.py`：`m32_return_to_kanto`（+ `leave_game_corner`、
  `sailor_menu`、`one_island_center_exit`、`cinnabar_return_scene` 四个 helper 与
  一组常量），登记四处：`MILESTONES` / `MILESTONE_FNS` / `playthrough-plan.json`
  （plan 36 → **37** 段、31 → **32** 个里程碑）；`SUB_BOUNDARIES` 无新增（理由见 §4）。
* `scripts/content_regression.py`：`sevii-return-to-kanto`（第 43 例）。

### 2.5 单测三条（§3）

---

## 3. 单测钉什么（app **1653 passed / 0 failed / 11 ignored**；+3 新测、0 删）

| 测试 | 钉什么 |
|---|---|
| `the_game_corners_punk_stays_off_the_door_between_visits` | §2.1：月之石之后的存档再进游戏厅，痞子**不在** (5,8)（旗标仍是新游戏那 49 条之一），(5,8) 那一格仍然能走出去（`TwoIsland`）|
| `the_island_harbours_menu_gains_vermilion_at_cinnabar_4` | §1 ⑤ 的菜单门：`VAR_MAP_SCENE_CINNABAR_ISLAND = 3` 时水手开的是 `['TWO ISLAND','THREE ISLAND','EXIT']`、B 能退出；= 4 时是 `['VERMILION','TWO ISLAND','THREE ISLAND','EXIT']`，选第 0 行 → `VAR_0x8006 = SEAGALLOP_VERMILION_CITY`、落 `VermilionCity (23,32)`；同时断言调试面 `mchoice.items` 与窗口行一致 |
| `the_centers_send_off_hands_the_player_to_cinnabar` | §1 的③④端到端：(12,9) 那一格 → 整场送船 → 落红莲 (21,7)、`…PC… = 3`、`VAR_MAP_SCENE_CINNABAR_ISLAND = 3`、`FLAG_HIDE_ONE_ISLAND_POKECENTER_BILL` 置上；接着街头的行把 var 推到 4、Bill 的 `removeobject` 举旗标、Lostelle 两个旗标翻转、码头清空 |

`data` 侧 **326 passed / 0 failed**（不动）。

---

## 4. m32 腿与内容用例

* **腿**：`playthrough_frlg.py` 的 `m32_return_to_kanto`，从 `m31_lostelle` 档起跑
  （二岛游戏厅 (5,6)，月之石已换、`VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F == 2`）。
  五站一条线：**没有子边界**，理由与 m30/m31 同（从踩上四格那一刻起，每一步都是地图
  自己开演的过场：Center 的戏 → `EventScript_SetSail` 的渡轮 → 红莲街头的 OnFrame 行，
  切点只会落在"下一场戏已经开演"的瞬间）。
* **走法**（三处几何，写进代码注释）：① 游戏厅的门在 (5,8)、(5,6) 往下走两格才踩上；
  ② 二岛港的门在 (10,8)（朝北），要从 (10,7) 往下走；③ 一岛 PC 的落地格是 (9,9)，
  四格里最先走到的是最南那格 (12,9)（`VAR_TEMP_1 = 4` → `…_PlayerWalkToBillBottom`）。
* **断言**（三条作业单要求 + 场景自己的收获）：
  `VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F == 3`、
  `VAR_MAP_SCENE_CINNABAR_ISLAND == 4`、
  `FLAG_HIDE_ONE_ISLAND_POKECENTER_BILL` 置上 / `FLAG_HIDE_CINNABAR_BILL` 置上
  （Bill 的 `removeobject`）/ `FLAG_HIDE_TWO_ISLAND_GAME_CORNER_LOSTELLE` 置上 /
  `FLAG_HIDE_LOSTELLE_IN_HER_HOME` 清零、落点 `CinnabarIsland (21,7)`、码头无人，
  还有**菜单门的"前一侧"**：在一岛港（船刚靠、玩家就站在水手旁边）开一次菜单，
  读到的必须是 `['TWO ISLAND','THREE ISLAND','EXIT']` —— 三行、没有 VERMILION。
* **菜单门的"后一侧"**（VERMILION 行 + 真的坐回关都）：放在**内容用例**
  `sevii-return-to-kanto`（第 43 例）里走完整：因果链同一套脚本，`--warp` 到一岛港是
  用例自己的"站点切法"（与 `sevii-lostelle` 同一条约定）。它走：四格 → 送船过场
  （台词 + var 3 + 落红莲）→ 红莲街头的 `ReturnFromSeviiIslands`（var 4 + 两个 Lostelle
  旗标 + 码头清空）→ 一岛港水手菜单读出 `['VERMILION','TWO ISLAND','THREE ISLAND','EXIT']`
  → 选 VERMILION → 落 `VermilionCity (23,32)`。
* **为什么腿里不硬走"回程"**：从红莲码头回一岛要**先把大半张关都走一遍**
  （红莲 → Route 21 → 真新镇 → Route 1 → 常磐 → Route 2 → 地鼠洞 → Route 11 → 枯叶港），
  本存档没有 FLY（m28 的注释就记着"ferry/FLY 都不在这份档里"），而 VERMILION 行的门
  是**一个变量比较**（`goto_if_ge`），腿已经用 var + 菜单"前一侧"两处把门夹住了。
  这条判断与它的代价写在 §7。

---

## 5. 门控（全实测；报告 `/tmp/m1080/gates/`）

跑法：release 一次建成（`cargo build --release --features debug-server -p firered-app`，
19.5 s）之后一条 nohup 链跑（**链 PID 78349 / 内层 78352**，`/tmp/m1080/gates/chain.log`，
15:27 起 → 16:27:50 收）= 并行门 → 电池，**全程串行**，没有两道重活并发。
（15:25 起的那条链在开跑两分钟后被我按 PID 停掉：当时我给 `game.rs` 补了一条注释，
`ensure_binary` 的 mtime 检查会让后续分段重建二进制 —— 一条门槛应该只跑一棵树、
一个二进制，所以重来；停掉的进程按 PID 逐个清干净了，见 §9。）

| 门 | 期望 | 实测 |
|---|---|---|
| app/data 单测 | ≥1650 / ≥326，只加不减 | **1653 passed / 0 failed / 11 ignored**（cargo 自报 56.7 s，电池 `app_tests` 阶段墙钟 70 s）、**data 326 / 0 failed**（2.1 s）；+3 新测、0 删 |
| 覆盖核对 | 数字按实现结果如实更新 | 对象 runnable **1238**、非可跑缺口 **12**、地图脚本 **192/209**、命令面 **151**、可达文本 **1698**、trigger **476 runnable** —— **全部不动**（本片没加命令/special，四格与两行早就是 runnable 的；`verify_script_coverage.py` 退出码 0、`--calibrate` **4/4**）|
| 内容回归 | 43/43（新增 `sevii-return-to-kanto`） | **43/43 pass**、exit 0、85.0 s（`/tmp/m1080/battery/content/report.json`；新用例单跑 1.7 s）|
| oracle | 79 场景严格（唯一非零只许 `battle_transition_trainer` 2 px 老账） | **79/79 场景、`strict_ok: true`、`needs_review: []`、校准三支全过**（899 s，`/tmp/m1080/battery/oracle/report.json`）；唯一非零正是 `battle_transition_trainer` 的 **2 px**（bbox [129,100,207,148]）老账 |
| 单腿（新） | m32 新腿从 m31 档起跑 PASS | **PASS 3.2 s、0 战、0 白屏**（`/tmp/m1080/gates/parallel.log` 的 `seg37_m32_return_to_kanto`；单独跑 3.3 s，重抓那趟 `--from m30 --until m32` 整段 **47.7 s / 26 战 / 0 白屏**）|
| 单腿（旧） | 一条旧腿 PASS | **PASS**：`--from m29_game_clear --until m30_sevii_first_trip` **9.2 s / 2 战 / 0 白屏**；`--from m25_volcano_badge --until m26_earth_badge`（Blaine 之后 Bill 街头那场戏，§2.2 的直接当事人）**49.8 s / 11 战 / 1 白屏** |
| 抓档 | 32/32 + 全部子边界（线性或 `--write-set` 尾段 + provenance） | **89 档**（32 里程碑 + 57 子边界）；m31/m32 由 `--write-set` 尾段重抓/新增，m01…m30 **逐字节与 M1079 那套相同**（`git status` 只报 `m31_lostelle.json` / `m32_return_to_kanto.json` / `manifest.json` 三个）——账见 §6 |
| 并行门 | `--jobs 8 --budget 700` → 37 段 / 32 里程碑 | **PASS：37/37 段 = 32/32 里程碑**、`failed: []`、`orphans_killed: []`、端到端 **1038.2 s**、最慢段 **753.0 s**（`seg28_m27e_seeker8`）、**872 战 / 23 白屏**（`/tmp/m1080/gates/parallel/first-clear-report.json`）；新腿 `seg37_m32_return_to_kanto` **3.2 s / 0 战 / 0 白屏**、`seg36_m31_lostelle` **41.3 s / 26 战 / 0 白屏**、`seg34_m29_game_clear` **45.1 s / 5 战 / 0 白屏** |
| 电池 | `bash scripts/battery.sh --out /tmp/m1080/battery`（22 阶段全 PASS，nohup） | **22 阶段全 PASS、总时长 43 分 31 秒、exit 0**（`/tmp/m1080/gates/battery.log`，链 PID **78349** / 内层 **78352**，15:27 起 → 16:27:50 收）；`app_tests` 70 s（**1653 passed / 0 failed / 11 ignored**）、`data_tests` 2 s（**326**）、`web_check` 2 s、`content` **43/43**（85 s）、`oracle` **79/79 严格**（899 s）、`playthrough` **37 段 / 32/32 里程碑**（1043 s，端到端 1043.0 s、最慢段 755.5 s、872 战 / 23 白屏、`failed: []`、`orphans_killed: []`）、boot/title/menu 25/70/48 s、field_move 291 s、level_up 12 s、dex 13 s、evolution 22 s、coverage 2 s、coverage_calibrate 8 s、story_text/pokemon_data/trainers_data/field_moves_table/move_anim/bgm_audit 1/0/0/0/16/0 s、blocking（REPORT，只产出）|

---

## 6. 抓档（89 档 = 32 里程碑 + 57 子边界）与对拍

本片**没有**重跑整趟线性抓档，用的是 M1079 §6.5 留的两条手段里的**第二条**：

```
python3 scripts/playthrough_frlg.py --checkpoints scripts/playthrough-checkpoints \
  --from m30_sevii_first_trip --until m32_return_to_kanto --write-set \
  --output /tmp/m1080/capture          # PASS 47.7 s / 26 战 / 0 白屏
```

* 为什么要从 **m30** 起而不是 m31：§2.1 那条双击火修掉之后，**旧 m31 档本身是坏的**
  （痞子站在门上，任何从他那一格往外走的段都会 Replan），所以 m31 必须重抓；
  m30 的档没动，从它跑只重放 m31 + m32 两段（44.3 s + 3.4 s）。
* **对拍**（`scripts/playthrough-checkpoints/` vs `git show HEAD:`，即 M1079 那套）：
  `m01_boot … m30_sevii_first_trip`（含 57 个子边界）**逐字节相同**（`git status` 的
  清单里只有 m31 / m32 / manifest 三条），manifest 89 条逐条 sha/bytes 复核对上，
  `m31_lostelle` 37123 → **37196** bytes（`dc01c7a01001`）
  + `m32_return_to_kanto` **37282** bytes（`40cde0757b52`）新增。
* **m31 重抓后到底差在哪**（逐字段核过，免得"重抓"两字被读成"只差那个旗标"）：
  ① 本片那条修正 —— `FLAG_HIDE_TWO_ISLAND_GAME_CORNER_BIKER` 现在**在**（`flags`
  与 `story_flags` 两处，这就是 §2.1）；② 骰子面的字段照例随新进程重掷
  （money 43874 → 42838、队首 CHARIZARD L75→76 与 EXP/PP/状态、`play_frames`、
  `defeated_trainers`/`rematch_wins` 的集合序）。② 不是漂移：分段跑本来就从 0 起掷
  （并行门报告里那句 `rng_note` 说的同一件事），M1079 的补尾段对 m29*/m30 也是这么
  落的账（§5.3 的 DIFF 7 行）。
* **provenance（manifest 的 `command` 如实写明）**：m01…m30 是 M1079 的
  "线性 take-3 到 28/31 + `--from m28_indigo --until m31_lostelle --write-set` 补尾"，
  m31/m32 是本片的尾段；`wall_seconds`/`battles`/`whiteouts` 是两趟的和
  （10750.7 s / 919 战 / 47 白屏），`engine_commit` 记 `4c4eb6ba` 并注明前半套档来自
  ebd13036 那棵树。**没有伪装成一次线性通关。**
* 线性那趟（若哪天要 32/32 一气呵成）的死点仍是 M1079 §5.7/§6.5 的 m29 梯子
  （同流 24 连败），换串手段也照旧：Route 23 水上一格 = 1 draw。

---

## 7. 遗留（本片记下、没动的）

### 7.1 两条已在 M1079 记过的，仍是下一片的边界

* **Oak 的 60 种捕获**：`national_dex_ready`（名人堂）与 `FLAG_SYS_NATIONAL_DEX`
  （Oak 那一幕）两态合一之后，`MAP_SCRIPTS_HAND_WRITTEN` 里 Dunsparce 隧道那条才能删。
* **Dunsparce 隧道**：布局闸门与探矿人的两张写者继续持有那张图（M1079 §6.1）。

### 7.2 本片新记下的

* **VERMILION 行在腿里的"后一侧"**：见 §4 末 —— 红莲回一岛要横穿半个关都、这份档
  没有 FLY。要让 *腿*（而不是内容用例）走满"一岛港坐船回 VERMILION"，要么给腿补
  一条红莲 → 枯叶的长走（Route 21 → 真新镇 → Route 1 → 常磐 → 地鼠洞 → Route 11），
  要么等到某个片把 FLY 接进驱动（`scripts/frlg.py` 的 `FIELD_MOVES` 里有 "FLY"，
  但没有会飞的怪、也没有用它走路的腿）。门本身（变量比较）已由 var 断言 + 菜单
  前一侧 + 内容用例的后一侧三处夹住。
* **`getplayerxy` 在 OnTransition 里的时序**（M1079 §6.2）：本片没碰。
* **无线小游戏的表**（`IsPokemonJumpSpeciesInParty`，M1079 §6.3）与
  **`hideobjectat LOCALID_PLAYER`**（§6.4）：仍是缺口表里的那 12 条。
* **红莲"进门即清"清掉之后可能还有第三处**：本片删的是
  `CinnabarIsland`（两个旗标）与 `CinnabarIsland_PokemonCenter_1F`（一个）。表里剩下的
  条目里，`TwoIsland` 那三位、`FourIsland` 的 rival、`PalletTown_ProfessorOaksLab`
  的 OAK 等都有各自的数据 `addobject`/场景；下一片若要动它们，先按本片 §2.1 的办法
  查一遍"这一处还有没有手写戏"再删（`the_game_corners_punk_stays_off_the_door_between_visits`
  那条测试就是模板）。

---

## 8. 改动文件
| 文件 | 改了什么 |
|---|---|
| `crates/firered-app/src/game.rs` | `revealed_on_entry` 删四条（Joyful Game Corner 的痞子 + 红莲的三个旗标，§2.1/§2.2）；`Multichoice::row_labels` + 调试状态 `mchoice.items`（§2.3）；+3 条新单测（§3）|
| `scripts/playthrough_frlg.py` | m32 腿 + 四个 helper + 常量块；`MILESTONES` / `MILESTONE_FNS` 登记 |
| `scripts/playthrough-plan.json` | 新增 `m31_lostelle → m32_return_to_kanto` 一段（36 → 37 段）|
| `scripts/content_regression.py` | 内容用例 `sevii-return-to-kanto`（第 43 例）|
| `scripts/playthrough-checkpoints/` | `m31_lostelle` 重抓、`m32_return_to_kanto` 新增、`manifest.json` 按 89 档重建（`command` 记两段 provenance）|
| `docs/regression-m1080/notes.md`（本文件）、`docs/PROGRESS.md`、`docs/TEST_REGRESSION.md` | 同步 |

没有提交、没有推送；`.kimi-code/*`、`save.json`、`codex-*` 一律未动；没有 `cargo fmt`。

---

## 9. 收尾：自己的进程与证据位置

链跑完之后连着查了三遍，确认没有本片留下的孤儿：

```
$ pgrep -fl "playthrough|firered-app|visual_oracle|content_regression|battery"
（无输出）
$ ps -eo pid,etime,command | grep -E "playthrough|firered|battery|visual_oracle|mgba"
  5251 … codegraph.js serve --mcp …        # 不是本片的进程（用户自己的 MCP 服务，久已在跑）
```

中间按 PID 停过两次，都是自己的：

* **15:26** 第一条链（**PID 76565 / 内层 76568**）开跑两分钟后停掉：当时刚给
  `game.rs` 补了一条注释，`ensure_binary` 的 mtime 规则会让后续分段重建二进制 ——
  一条门槛只能跑一棵树、一个二进制。停完 `kill 76574..76581` 逐个清掉已经起来的
  8 个分段子进程，`pgrep` 复查为空之后才重起（§5 那条链）。
* 中间的单腿/内容用例/对拍都是前台或短 nohup，跑完即退（`oldlegs.sh` 那条链
  **PID 71487** 两个段跑完自然退出）。

长任务的账都记在仓库里（`/tmp` 会被清空）：门控日志是
`/tmp/m1080/gates/{chain,parallel,battery}.log`、并行门报告
`/tmp/m1080/gates/parallel/first-clear-report.json`、电池报告
`/tmp/m1080/battery/{app_tests,content,oracle,playthrough}/…`，但**数字在 §5/§6 里都有**。
