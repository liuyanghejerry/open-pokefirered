# M1065 —— 连续游玩延伸到 m29（四天王 + 冠军 → 殿堂 → 通关）：**未完成**，两处引擎缺口已修

日期：2026-10-03。仓库 HEAD `771d8ff7`（M1064 之后，本片的改动在工作树里，
**未提交**）。作业单 `.kimi-code/m1065-workorder.md`。

**状态：m29 里程碑没做成。** 本片交付的是**把联盟从"进不去"修到"进得去、打得了"**
的两处引擎改动（含单测与内容回归用例），以及**为什么"通关"这一片今天结不了账**的
量化结论。`scripts/playthrough_frlg.py` / `playthrough-plan.json` **没有改动**
（m29 没进 `MILESTONES`），所以既有五道门（app/data/内容/oracle/单腿/并行）的数字
与 M1064 一致、仍然是绿的。

---

## 1. 结论先说：卡在哪两条

1. **联盟四间房的 map script 整族被 `MAP_SCRIPTS_HAND_WRITTEN` 挡着，又没有手写
   替身** —— 玩家被 warp 到入场台 `(6,12)`（地图数据里那是 collision=1 的一格），
   唯一能走出去的是 `..._OnFrame` 的 `EnterRoom` 戏（`WalkUp5` + 关入场门）。
   这条戏不跑，玩家一进门就一步也动不了。**真实游玩里联盟根本进不去**（内容回归
   是直接 `warp` 进房、从不走路，所以这个缺口一直没暴露）。**本片已修**（§3.1）。
2. **`DoWhiteOut` 没有跑 `EventScript_ResetEliteFourEnd`** —— 四间房的入场戏各自认
   `VAR_MAP_SCENE_POKEMON_LEAGUE` 的**下一个**值（0→1→2→3→4）。输给 AGATHA 之后
   再回 LORELEI 的房，var 还是 3、入场戏不武装，玩家又卡在关着的入场台上。
   原作 `DoWhiteOut` 的第一件事就是这个重置（`src/overworld.c:251-252`）。
   **本片已修**（§3.2）。

修完这两条，联盟的**结构**通了：进门、四连战、冠军、殿堂、credits 全部可以走
（内容回归 `league-endgame-ladder` 的 7 徽章 → 道馆 → 走廊 → 四天王 → 冠军 →
殿堂整条链现在是**真的**在跑，见 §5）。

## 2. 为什么 m29 还是结不了账：一段没法补给的终局

m29 的入口状态是 `m28_indigo`（联盟宝可梦中心 1F）。要先看清**这一刻队伍能拿到
什么**：

* 队伍（`scripts/playthrough-checkpoints/m28_indigo.json`）：`CHARIZARD` L60、
  170 HP、招式 SCRATCH/CUT/STRENGTH/METAL_CLAW（**全是物理**，0 IV）；`ODDISH`
  L20、`RATICATE` L22、`PIDGEY` L13、`HORSEA` L12。袋子：`POTION x9` +
  `ANTIDOTE x1`。**钱 ¥1,808**。
* 联盟中心 1F 自己的货架（`IndigoPlateau_PokemonCenter_1F_Items`）：
  ULTRA_BALL / GREAT_BALL / **FULL_RESTORE ¥3000** / **MAX_POTION ¥2500** /
  REVIVE ¥1500 / FULL_HEAL ¥600 / MAX_REPEL。**没有 X 道具**。

**量到的仗（探针，非正式腿）**：

| 配置 | 结果 |
|---|---|
| 硬打（不喝水，`road_battle` 带 POTION） | 全灭。STRENGTH 对 DEWGONG 打 **48**，对面 SURF 打 **88~110**（170 HP ⇒ 两下倒） |
| `X_ATTACK x3` + `FULL_RESTORE` + revive（`/tmp/m1065/probe9.py`） | **LORELEI 胜**（喝 9 瓶、无白屏），**BRUNO 胜**（喝 4 瓶），AGATHA 的 GENGAR 前倒下 |
| 同上 + TM02/TM50（DRAGON_CLAW / OVERHEAT）但不带 X 道具 | 依旧 LORELEI 白屏 |

即：**X 道具是这条腿的胜负手**（+3 阶把 STRENGTH 从 48 抬到 ~120）。而 **X 道具全
卡洛斯只有一处卖**——满金市百货 5F（`CeladonCity_DepartmentStore_5F_XItems`）。

**但是走不到。** 本片把联盟周围的可达域实测清楚了（探针 `/tmp/m1065/bfs2.py`、
`bfs3.py`、`south.py`、`south2.py`）：

* 从高原（`IndigoPlateau_Exterior` 下行 → `Route23 (11,0)`）出发，23 号道路的
  **迷宫可达域是 221 格（y 0..32）**，其中只有 `x=19..21` 那一列通到 **y=32**：
  含东侧洞门 `(18,28)`（进冠军之路 2F 的东室）。
* 23 号道路**南北两半只靠冠军之路相连**：南半（关卡的 lake、(5,29) 洞口、往下到
  Route 22 的北门）与北半（迷宫、高原、东洞门）在网格上**互不连通**。
* 进冠军之路 2F 东室后：可达只有 47 格（东室 + 走廊）；`(38,9)` 按上到 3F 东口袋
  `(37,10)`、`(39,18)`。3F 东口袋再往下/往西：**2F `(35,17)` 出不去**——
  `(13,10)/(13,11)` 的岩墙与 `(12,14)/(12,15)` 的岩墙都**关着**
  （进 23 号道路时 `Route23_OnTransition` 把四个 `VAR_MAP_SCENE_VICTORY_ROAD_*`
  归零，M1064 的实测），而解谜的起点在岩墙另一边。
* ⇒ **`m29a` 想"出门补货"必须先南穿冠军之路，而南穿要先解谜，解谜的起点又在
  出不去的那一半里。** 这不是驱动写法的漏洞，是这条路线本身的死结（原作里联盟
  也是一条"进去就得打完或打输"的链）。

**因此这一片的世界里，队伍能拿到的钱只有 ¥1,808**（沿途没有可打的训练家：11 位
冠军之路训练家都在解谜后面），连一瓶 MAX_POTION（¥2500）都买不起。

## 3. 本片落的引擎改动（两处行为，都是"不改就走不下去"）

### 3.1 联盟四间房的 map script 改由数据接管

`crates/firered-app/src/game.rs` 的 `MAP_SCRIPTS_HAND_WRITTEN` 里四条
（`PokemonLeague_LoreleisRoom` / `_BrunosRoom` / `_AgathasRoom` / `_LancesRoom`，
理由写的是"the league rooms' banners are hand-written"）**删掉**——端口根本没有
对应的手写替身。删掉之后数据接管的前后：

* `OnTransition`：`setworldmapflag FLAG_WORLD_MAP_POKEMON_LEAGUE_*`
* `OnLoad`：`call_if_set FLAG_DEFEATED_<人>, SetDoorOpen` +
  `call_if_eq VAR_MAP_SCENE_POKEMON_LEAGUE, N, CloseEntry`
* `OnResume`：`setvar VAR_0x8004, N` + `special DoPokemonLeagueLightingEffect`
  （端口的 `start_league_lighting`；这条 special 原来从没被调用过）
* `OnWarp`：`map_script_2 VAR_TEMP_1, 0, TurnPlayerNorth`
* `OnFrame`：**入场戏** `EnterRoom`（`applymovement LOCALID_PLAYER,
  Common_Movement_WalkUp5` + `setflag FLAG_TEMP_2` + `playse SE_UNLOCK` +
  `CloseEntry` + `DrawWholeMapView` + `setvar VAR_MAP_SCENE_POKEMON_LEAGUE, N+1`）

用到的语句端口全都有（`applymovement`/`waitmovement` 对玩家、`setmetatile`、
`turnobject`、`setworldmapflag`、`call_if_*`、`special`），`Common_Movement_WalkUp5`
在 `assets/movements.json` 的 common 集里。**端口的脚本化行走是纯 lerp、不查碰撞**
（`MovementTask::start_step`），所以 `WalkUp5` 能穿过 collision=1 的入场台——这正是
原作的行为。

牌桌的物理规则也对得上：入场台/房门在**原作自己的布局数据**里就是 collision=1
（`data/layouts/PokemonLeague_LoreleisRoom/map.bin` 的 `0x69a/0x693`…），
`setmetatile …, 1` 只是把它们继续画成"开门/关门"两种贴图；房间之间的传送靠
**"面朝一格撞不动的门格按住上"**——端口早就有这条"lintel warp"规则
（`try_interactive_warp` 注释：*Blocked tiles with a warp event and no behavior at
all are lintel warps (league-room ladders)*）。

### 3.2 `DoWhiteOut` 补上 `EventScript_ResetEliteFourEnd`

`do_whiteout()`（`game.rs`）开头加：

```rust
self.start_script_at("PokemonLeague_HallOfFame_OnFrame",
                     "EventScript_ResetEliteFour", None);
```

`EventScript_ResetEliteFour` 是 `PokemonLeague_HallOfFame_OnFrame` 这个 root 里的
子标签（`clearflag FLAG_DEFEATED_LORELEI/BRUNO/AGATHA/LANCE/CHAMP` +
`cleartrainerflag TRAINER_CHAMPION_*` + `setvar VAR_MAP_SCENE_POKEMON_LEAGUE, 0`），
不含等待语句，所以 `start_script_at` 一次调用就跑完（`RunScriptImmediately` 语义，
原作 `src/overworld.c:251-252`）。

## 4. 单测（`cargo test -p firered-app --lib`）

* 新增 `the_league_rooms_walk_the_player_in_from_data`：四间房的 `on_frame` 都接上了；
  LORELEI 房 (6,12) 是墙；空转 600 帧后玩家落在 **(6,7)**、`VAR_MAP_SCENE_POKEMON_LEAGUE == 1`。
* 新增 `a_whiteout_puts_the_league_ladder_back_to_its_head`：白屏之后
  `FLAG_DEFEATED_LORELEI/BRUNO`、`ELITE_FOUR_LORELEI` 的训练家位、以及那个 var
  全部回到起点，**再进 LORELEI 房入场戏重新武装**（玩家又被带到 (6,7)）。
* 按新口径改写 3 条既有断言（都不放宽、只改口径）：
  `league_and_plateau_lines_follow_the_story_flags`、
  `league_ladder_to_champion`、`the_league_rooms_arm_their_lighting_task`——
  它们原来假设"房间里没有入场戏"或"OnResume 还归手写"，现在要么先把
  `VAR_MAP_SCENE_POKEMON_LEAGUE` 记上（房间是一次性的），要么改走数据路径。
* **`1569 passed / 0 failed / 11 ignored`**（M1064 基线 1567，本片净 +2）。
* `cargo test -p firered-data --lib` **322 passed**。

## 5. 门控（本片实测）

| 门 | 结果 |
|---|---|
| `app_tests` | **1569 passed / 0 failed / 11 ignored**（M1064 1567，净 +2）|
| `data_tests` | **322 passed** |
| 内容回归 | **40/40 pass**（`/tmp/m1065/content-full.log`；唯一改动的用例见下）|
| 内容回归：`league-endgame-ladder` | 按新行为改写并**单跑 PASS 20.5 s**（`/tmp/m1065/content-check4/`）；改写内容：进房后先等入场戏收场、`warp` 到**首领脚下那一格**（LORELEI/BRUNO/AGATHA (6,6)、LANCE (6,9)）、并用 `set_var` 把房间标成"已进过"（和该用例既有的 `give_pokemon` 一样是**登记过的 fixture**）|
| 单腿（引擎改动后的回归） | `--from m27_strength --until m28_indigo` **PASS 222.9 s / 15 战 / 11 白屏**（`/tmp/m1065/leg.log`；11 次白屏全在 22 号道路晚场对手那一场，与 M1064 的账同形）|
| 并行门 | `playthrough_parallel.py --plan scripts/playthrough-plan.json --jobs 8 --budget 240` **PASS 28/28、648 战 / 25 白屏、最慢段 281.0 s、整趟 348.3 s**（`/tmp/m1065/parallel.log`）|
| 线性抓档 | **没跑**——本片没动 `playthrough_frlg.py` 与计划表、m29 没进 `MILESTONES`；但引擎改动之后**检查点集的时效性存疑**（见 §6）|
| oracle | **没跑**（15 分钟级；本片没碰渲染路径）|

### 5.1 父代理的完整电池（22 阶段，本片树上复核跑）

**全部阶段 PASS、31 分 39 秒、exit 0**（`/tmp/m1065/battery/`、`/tmp/m1065/battery-run.log`）——
app 100 s 上下（**1569 passed / 0 failed / 11 ignored**）、data 2 s（322）、web_check 3 s、
content 65 s（**40/40**）、oracle 894 s（79 场景严格）、playthrough **PASS**（**28/28**、
648 战 / 25 白屏、墙钟 273.9 s）、boot/title/menu/field_move 与其余全 PASS、move_anim 四层 16 s、
`bgm_audit` 0 s、`blocking` REPORT。

**父代理的裁决**：本片按"**部分交付**"提交——引擎两处（联盟四间房的脚本改由数据接管、
白屏退天梯）是真 bug 修复且门控全绿；**m29 未进 `MILESTONES`**（联盟赢了 LORELEI/BRUNO 之后
倒给 AGATHA 的 GENGAR，而落点 `m28_indigo` 只有 ¥1,808、联盟柜台不卖 X 道具、出门补货是环）。
下一步（M1066）先做"**把 X 道具带进联盟**"的资源准备，再打四天王+冠军。
**检查点集未重抓**（本片没动 `scripts/`；引擎改的是联盟房与白屏路径，72 档的时效性只有推理、
没有对拍）——M1066 抓档时一并重抓、逐字段对拍。

## 6. 遗留与可疑处

1. **m29 仍然没做成**：卡点是**资源**不是写法——见 §2。要结这一片，先得解决"联盟
   出门补货"这条路，三条候选：
   * **驱动写一条南穿冠军之路的路**（从 2F 东室出发、重解 1F/2F/3F 的推石）——
     实测 2F 东室→`(35,17)` 被岩墙挡住，所以这条路**要在岩墙的另一半先把谜解了**，
     逻辑上是环，需要进一步核实原作里玩家到底怎么出门（或者确认**根本出不去**）；
   * **把 `X_ATTACK`/`X_SPECIAL` 挪到联盟中心的货架上**——那是改内容，不是修缺口；
   * **改 m28 的账**（那条腿在 22 号道路的对手上白屏 11 次、把钱赔光，最后只剩
     ¥1808）——m28 已提交，不在本片范围。
   本片只做到"把结构修通、把数字量准"，没有选任何一条硬改。
2. **检查点集的时效性**：引擎改了地图脚本族（四间房）与白屏路径。四间房只在联盟里
   出现，`do_whiteout` 的重置在任何地图上白屏都会跑一次（清的那几个旗标在联盟外
   本来就是清的、var 本来也是 0），所以既有 m01..m28 各档**预期不变**——但这只是
   推理，**没有重跑抓档对拍**（那要 ~47 分钟）。父代理若要发布，建议先跑一次
   `--checkpoints` 抓档并与 `/tmp/m1064/ckpt-before3` 对拍。
3. **`m29` 的断言口径（若后续接手）**：`FLAG_SYS_GAME_CLEAR` 由 `EnterHallOfFame`
   置起（`src/post_battle_event_funcs.c:12-72`，端口 `enter_hall_of_fame`），殿堂登记
   落在 `game.hall_of_fame`（存档里的 `hall_of_fame`），credits 由
   `start_credits_scene` → `CreditsScreen` 跑完（A 可跳页），收尾
   `last_heal = ("PalletTown", 4, 8)`（`SetContinueGameWarpToHealLocation`）。
   内容回归的 `credits-cutscene` 场景**本片单跑仍 PASS**（4.0 s），窗口与真机对得上
   （殿堂 → 高原门口 → 跑下台阶 → credits；见该用例的注释）。
4. 本片的证据目录：`/tmp/m1065/{probe*.py,ladder*.py,bfs*.py,cave*.py,south*.py,
   content-full.log,content-check4/,grind2.py}`（部分目录可能随系统清 `/tmp` 消失，
   结论与数字都在本文里）。

## 7. 本片动过的文件

* `crates/firered-app/src/game.rs`：`MAP_SCRIPTS_HAND_WRITTEN` 删四条 + `do_whiteout`
  加一次 `start_script_at` + 新增 2 条单测 + 改写 3 条既有断言的 fixture。
* `scripts/content_regression.py`：`league-endgame-ladder` 用例按新行为改写（等入场戏
  收场、站到首领脚下、`set_var` 标记已进过）。
* `docs/regression-m1065/notes.md`（本文）、`docs/TEST_REGRESSION.md`、`docs/PROGRESS.md`。
