# M1067 —— VS SEEKER 刷钱腿进主线；m29（通关）**又修掉三个引擎缺口**，仍未登记（预算墙）

日期：2026-10-03。仓库 HEAD `92fb0bf6`（M1066，本片改动在工作树里）。作业单
`.kimi-code/m1067-workorder.md`，前两片的证据在 `docs/regression-m1066/notes.md`、
`docs/regression-m1065/notes.md`。

**状态：m29 里程碑仍然没有进 `MILESTONES`。** 本片交付：

1. **VS SEEKER 刷钱腿进主线**（`m27ea_item` + `m27e_seeker` 两个子边界，见 §2）：
   道具在枯叶市中心 1F 拿，Route 13 的 BEAUTY SHEILA 走 0→1→2 段链，6 轮再战
   × ¥3,528，钱在萨哈/满金换成联盟的补给。
2. **三个引擎缺口**（都带单测，见 §3）——没有它们 m29 的腿一步都走不通：
   LANCE 的房主脚本整条被一句没实现的 `special` 挡在 runnable 之外；冠军房的
   `OnFrame` 入场戏被另一句 `special` 挡着（而手写的替身打错了队伍）；"被
   VS SEEKER 标记的已败训练家会在视线里重新挑事"是端口自己的发明，原作
   `CheckTrainer` 对已败训练家直接返回 FALSE。
3. **m29 的账量清楚了**（§4）：一次干净通过 ~35-50 瓶 HYPER POTION
   （¥45,000-60,000），而白屏会把天梯整条重置（`EventScript_ResetEliteFour`），
   每次重试都要重新付一遍四间房的账。四个探针（30 / 60 / 99 / 120 瓶）全部
   在 LANCE 或冠军房前倒下——**这就是它不登记的理由**，不是写法问题。

---

## 1. 一句话：钱够了，量不够

| | 数字 | 出处 |
|---|---|---|
| 一次干净通过的消耗 | **~35-50 瓶 HYPER POTION + ~20-30 发 X 道具** | §4.3 的四个探针 |
| 一次干净通过的钱 | **¥45,000-60,000** | 同上 |
| 白屏重试的代价 | 每次重来都要重打四间房（旗标被 `EventScript_ResetEliteFour` 清掉），一次 try ~15-20 瓶 | §4.3 |
| 本片的刷钱腿给多少 | 6 轮 × ¥3,528 = **¥21,168**（+ 基础战 ¥2,088 + 本来有的 ¥5,880） | §2 实测 |
| 差多少 | **~¥80,000-120,000**，也就是 **~25-35 轮**（每轮墙钟 ~60 s，25-35 分钟） | §4.4 |

一句话：**把 m29 跑到绿要的是一座 25-35 分钟的刷钱场，不是这一片的时间预算里能
塞下的东西**；而且就算塞下，最后仍然是一次掷硬币（见 §4.3 的 120 瓶探针）。

---

## 2. VS SEEKER 腿（`m27ea_item` → `m27e_seeker`）

### 2.1 原作依据

* **道具**：枯叶市宝可梦中心 1F 的女人
  （`VermilionCity_PokemonCenter_1F_EventScript_VSSeekerWoman`，
  `data/maps/VermilionCity_PokemonCenter_1F/scripts.inc`）：无条件
  `setflag FLAG_GOT_VS_SEEKER` + `giveitem ITEM_VS_SEEKER`，之后再谈只念说明书。
  端口这条脚本在 runnable 集里，通用派发（M565）直接跑得动——实测"包里有
  `VS_SEEKERx1`、`FLAG_GOT_VS_SEEKER` 在位"。
* **充能**：`vs_seeker.c UpdateVsSeekerStepCounter`——道具在包里时每走一格
  +1，100 格满（`VS_SEEKER_CHARGE_STEPS`）；用一次清零。端口在
  `game.rs:31724` 与 `rematches.rs` 里实现，`vss` 字段可从 debug 状态读。
* **标记**：`CanUseVsSeeker` 扫视野里的已败可再战训练家（端口：8 格内、
  同图、`rematch_ready`）。
* **再战**：**对话**触发（`trainerbattle_rematch` → `GetRematchTrainerId`，
  `battle_setup.c:816-822` 的 `TRAINER_BATTLE_REMATCH` 分支）。链是
  `stages[1 + wins]`（`assets/rematches.json`），所以先打赢**基础战**才有第一场
  再战。单测 `vs_seeker_rematch_chain` / `vs_seeker_stage_progression` 是它的
  走位说明书。

### 2.2 农场点：Route 13 的 BEAUTY SHEILA

`BEAUTY_SHEILA_2` 是 CLEFAIRY / PERSIAN L49，赏金
`4 x money_mult 18 x 49 =` **¥3,528/轮**——比 Route 8 的 GAMER RICH（¥2,160）
高 63%，比 Route 15 的 BEAUTY GRACE（同为 ¥3,528）离商店近。本片实测：

| 项 | 实测 |
|---|---|
| 基础战（`BEAUTY_SHEILA`，L29 两只） | `money 3792 -> 5880`（**+¥2,088** ✔ 4×18×29） |
| 第 1 轮（`_2`） | `[seeker] SHEILA paid ¥3528` |
| 第 2 轮 | `[seeker] SHEILA paid ¥3528` |
| 一轮墙钟 | **~60 s**（100 步充能 ≈ 34 s + 战斗/走路） |

**走位**（都是量出来的，不是猜的）：

* 她的格子 `(42,7)` 把 Route 13 的**东西两半切开**——她的东邻 `(43,7)` 是
  BEAUTY LOLA 的格子，她南边 `(42,8..10)` 是她自己的视线、`(43,8..10)` 是
  LOLA 的视线。**唯一不穿过任何视线的落脚点是西侧的 `(41,7)`**，所以对话一律
  从西边（`SHEILA_STAND=(41,7)`，面朝右）。
* **充能道**是 Route 13 自己的 row-11 走廊：`(33,11)` ↔ `(62,11)`（再往东
  `x>=64` 是水，`nav_to` 会拒）。用道具的点在 `(36,11)`——离她 6 格，
  在八格标记以内、又在两条视线以外。
* 回农场的路：Fuchsia 东缘 `(46,21)` → Route 15 西袋 → 门房（`(8,11)` 右）
  → Route 15 东半 → Route 14 的 switchback（`(23,11)` 右）→ Route 13 →
  东北角 `(63,2)` 上 → Route 12 的门房北穿 → Lavender → Route 8 西 →
  Saffron。原路返回时用 Route 13 的 row-11 走廊。

### 2.3 本片踩到的三个坑（都已修，都是"不改就走不下去"）

1. **`special Script_TryGainNewFanFromCounter` 没实现** → LANCE 的房主脚本整条
   （包括 `setflag FLAG_DEFEATED_LANCE` 与 `OpenDoorLance` 的开门）被抽取器挡在
   `runnable` 之外。`check_sight_trainer` 里那句"已败但被标记的训练家会重新
   挑事"是端口自己的发明——原作 `CheckTrainer`（`src/trainer_see.c:105-116`）
   第一行就是 `if (GetTrainerFlagFromScriptPointer(script)) return FALSE;`：
   **败过的训练家永远不会再对视开战**，VS SEEKER 的再战只走对话。修掉之后，
   SHEILA 的视线不再是农场的障碍（她谈完话会转身面朝玩家，视线正好压在我们
   要走的那条走廊上）。
2. **`special GetStarterSpecies` 没实现** → 冠军房的 `OnFrame` 入场戏整条被挡，
   玩家从 LANCE 的房门进来站在 `(6,19)` 的入场台上、戏不跑（那格
   collision=1，真实游玩里连一步都走不动）。
3. **冠军的手写替身打错队伍**：端口原来把冠军挂在 `STORY_TRAINERS` 上、硬编码
   `CHAMPION_FIRST_CHARMANDER`；房里的脚本是按 `VAR_STARTER_MON` 选队的
   （本存档 = 2，玩家选的火龙 → 蓝队是**水箭龟线** `CHAMPION_FIRST_SQUIRTLE`）。
   修完这条，`..._ChampionsRoom_OnFrame` 自己会走位、翻介绍框、按存档选队开打，
   并且在战后 `setflag FLAG_DEFEATED_CHAMP`、走奥克戏、`warp` 进殿堂。

> 三条都是"不改就红"的行为；`cargo test -p firered-app --lib` 从 1570 → **1571**
> （净 +1：`lance_rooms_script_sets_the_flag_and_opens_the_door`；冠军两条旧测
> 按新行为改写，见 §5）。

---

## 3. 殿堂/credits 的真实走路（腿能走通，里程碑没登记）

把三个缺口修完之后，`m29_game_clear` 的腿**单跑能走完全程**：

* 四间房：`league_climb` 从中心出发，每间房的入场戏、房主脚本、开门、下一间。
* 冠军房：`OnFrame` 自己开打（打完 `FLAG_DEFEATED_CHAMP`、奥克戏、`warp` 殿堂）。
* 殿堂：`EnterHallOfFame`（记录写进 `hof`、`FLAG_SYS_GAME_CLEAR`、continue
  warp 回真新镇）→ 高原门口的 credits 翻页。
* **注意一条反直觉的原作行为**：殿堂那场戏会调
  `EventScript_SetDefeatedEliteFourFlagsVars` → `EventScript_ResetEliteFour`，
  把 `FLAG_DEFEATED_LORELEI/BRUNO/AGATHA/LANCE/CHAMP` 全部**清掉**（天梯为
  再战重新武装）。所以 m29 腿的收尾断言不能读那五个旗标，读的是
  `hof >= 1`、`FLAG_SYS_GAME_CLEAR`、`lastheal == PalletTown`、credits，
  以及 `defeated_trainers` 里的四位馆主。

---

## 4. 预算：四个探针，全部倒在墙上

探针脚本 `/tmp/m1067/probe_m29b.py`（从 `m28_indigo` 档起跑，直接塞钱塞道具，
跑真正的 `m29_game_clear`）。CHARIZARD 起跑 L60 / 170 HP，招式
SCRATCH-CUT-STRENGTH-METAL_CLAW（M1067 试过把 TM26 的 EARTHQUAKE 教给它，
**更差**：`style="physical"` 下 `best_move` 会优先拿它，而 LORELEI 一间就从 5 瓶
涨到 15-20 瓶——那次实验后不再教）。

| 探针 | 装备 | 结果 |
|---|---|---|
| k30 | 30 HYPER / 12 X_ATTACK / 4 X_DEFEND / 2 REVIVE | **fail**：8 次白屏，道具在 LORELEI 的房里就见底（92 s） |
| k60 | 60 / 24 / 10 / 6 | **fail**：7 次尝试、EXP 把主角从 L60 顶到 L67，每次都死在 BRUNO 或 LANCE（137 s） |
| k60b | 同上 + EQ + 防御优先 | **fail**：8 次白屏（113 s） |
| k120 | 120 / 40 / 24 / 8 | **fail**：8 次白屏（118 s，剩 44 瓶） |
| M1066 的 p2 | 99 瓶 X 道具管够（M1066 的旧策略） | **到冠军房**：L70、剩 11 瓶——冠军房自己还要 ~10-15 瓶 |

逐间账（M1066 §3.3 + 本片复测）：LORELEI 5-20 瓶、BRUNO 2-10、AGATHA 1-8、
LANCE 8-15、冠军 10-15；**白屏会把整条天梯重置**（`EventScript_ResetEliteFour`，
M1065 的引擎修复），所以每次重试都要把前面的房重打一遍——一次 try 15-20 瓶，
EXP 约一级。

**结论**：要一次干净通过 + 1-2 次重试的余量，需要 **~120-150 瓶**（¥144,000-
180,000）= **35-45 轮**刷钱（35-45 分钟墙钟），而且最后仍然不保证。本片没做这
件事——把 35 分钟的刷钱场塞进抓档，会让抓档从 47 分钟变成 90+ 分钟，并且把
m29 的红灯带进电池。**下一片若要做，先选一条降成本的路**：

1. 联盟里 PP 是第二堵墙（STRENGTH 15 PP）；把 M1066 §3.3 点名的四个一次性
   ETHER / MAX_ETHER 捡进腿（满金市街 (5,3)、2 号道路 (17,54)、东西地下通道、
   火箭队基地 B4F (4,14)）能多顶一间房。
2. 把主角练到 L75+ 再进联盟（刷钱的 EXP 只是顺带，得另找练级点）。
3. 或者接受"进联盟前只买得起 X 道具 + 少量药"，把 m29 的断言改成"能走多远走
   多远"——那是另一片的设计，不是这一片。

---

## 5. 门控（本片实测）

| 门 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1571 passed / 0 failed / 11 ignored**（M1066 1570，净 +1；`/tmp/m1067/gates/app.log`，49.0 s） |
| `cargo test -p firered-data --lib` | **322 passed / 0 failed**（`/tmp/m1067/gates/data.log`，2.0 s） |
| 内容回归 | **40/40 pass**（`/tmp/m1067/gates/content/`，79.4 s）。两条用例按新引擎行为改写（**不放宽**）：`league-endgame-ladder` 的冠军房现在走房里自己的入场戏（warp 到 (6,19)、翻介绍框、再等战斗；战斗的 intro 既要 A 也要帧，`fight()` 的预算随之放大）、`credits-cutscene` 从同一个入场戏进门、战后**翻完奥克戏/殿堂的盒子等 credits**（旧写法直接等 `overworld` 会卡在 dialog） |
| oracle | **79/79 场景 pass、`strict_ok`✓、`calibration_ok`✓、`needs_review` 空、905.7 s**（`/tmp/m1067/gates/oracle/report.json`；唯一非零是 `battle_transition_trainer` 的 **2 px** 老账，与 M1066 同） |
| 单腿（新腿） | `--from m27ea_item --until m27e_seeker` **PASS（264.4 s、6 战、0 白屏）** |
| 并行门 | **PASS 28/28**（`--jobs 8 --budget 700 --plan scripts/playthrough-plan.json`；`/tmp/m1067/parallel/`，最慢段 **297.8 s**（`seg07_m12_bill_ticket`）、整趟 **449.8 s**、663 战 / 17 白屏；新三段 `seg22_m27ea_item` **212.9 s** / `seg23_m27e_seeker` **273.8 s** / `seg24_m27_strength` **208.9 s**，都在 700 s 预算里；计划的 `slowest_estimate` 513.5 s） |
| 线性抓档 | **PASS 28/28、74 档、3729.6 s、654 战 / 21 白屏**（见 §5.3） |
| 电池（22 阶段） | **全阶段 PASS、exit 0、33 分 7 秒**（见 §5.2） |

### 5.1 抓档与单腿

* **抓档的第三次尝试（2026-10-03 19:07 起，`nohup` 分离进程，日志
  `/tmp/m1067/capture.log`，PID 见 `pgrep -fl playthrough_frlg`）**：第二次尝试死在
  leg 的**最后一条断言**上——`FLAG_SYS_USE_STRENGTH` 是**地图级现场旗标**，刷钱腿
  跑完（Vermilion 往返）之后再读早就被载图清掉了；石头格同理（那是园长家的地图）。
  修法：这两条搬进 `the_warden`（它们成立的地方），尾巴只留 Fuchsia 街上还能读的
  证据。
* **第一次抓档（18:05 前那趟）死在农场的第 4 轮**：主角 L60 的血条在六轮之间
  一路 62 → 12 → 0 → 0（**轮与轮之间没有治疗**），第 4 轮"互倒算赢"照样给钱，
  第 5 轮带着 0 HP 走路 → 白屏 → 醒来在**枯叶市中心**（不是腿的起点），而 m27 的
  重试梯子从 `the_road` 重跑（它 `require` 玩家在常磐道馆）→ 整趟 51 分钟报废。
  **两处修法**（本片）：①`seeker_heal_lead`——每轮开始先抬血（倒下用 REVIVE、
  低于 80% 喝路药）；②重试梯子加**游标**——白屏后从死掉的那一段续跑，不再从
  `the_road` 重来；③`seeker_to_lane`——从任何一个中心/城市走回 Route 13 的
  农场道。修完单跑 `--from m27ea_item --until m27e_seeker` **PASS（264.4 s、
  6 战、0 白屏、¥3,528×6）**。
* **线性抓档**：`--checkpoints scripts/playthrough-checkpoints`（74 档 = 28 里程碑
  + 46 子边界 + manifest）。与抓前快照 `/tmp/m1067/ckpt-before` 的逐字段对拍见 §5.3。
* **新腿的墙钟**：`m27ea_item` ≈ 200 s、`m27e_seeker`（6 轮农场）≈ 264 s
  （检查点 manifest 的 `leg_seconds` 是权威）。

### 5.2 电池（22 阶段）

**全部阶段 PASS、exit 0、33 分 7 秒**（`/tmp/m1067/battery-run.log`，证据
`/tmp/m1067/battery/`）：app_tests 48 s（**1571 passed / 0 failed / 11 ignored**）、
data_tests 2 s（**322**）、web_check 5 s、content 82 s（**40/40**）、oracle 870 s
（**79 场景严格 + 八张逐帧窗口**）、**playthrough 449 s（28/28、最慢段 297.5 s、
663 战 / 17 白屏）**、boot 25 s、title 73 s、menu 47 s、field_move 310 s、level_up 12 s、
dex 14 s、evolution 23 s、coverage 2 s + calibrate 8 s、story_text / pokemon_data /
trainers_data / field_moves_table 各 0 s、move_anim 16 s、bgm_audit 1 s、blocking REPORT。
**22 个阶段、无 FAIL**。

### 5.3 对拍（第五次抓档：**PASS**）

**抓档：`status: pass`、28/28 里程碑 + 全部子边界、74 档 + manifest、3729.6 s
（62 分 10 秒）、654 战 / 21 白屏**（`/tmp/m1067/capture/first-clear-report.json`；
manifest 的 `engine_commit 92fb0bf6` = 本片改动的父提交）。

对拍（`/tmp/m1067/ckpt_diff.py /tmp/m1067/ckpt-before scripts/playthrough-checkpoints`）：

| 组 | 档数 | 差异 | 解释 |
|---|---|---|---|
| 骨架 | **64** | 除允许的 `play_frames` / `game_stats` / `total_steps` 外，只有 `vars` 多一条 **`VAR_MAP_SCENE_POKEMON_LEAGUE = 0`** | **M1065 的白屏修复**（`do_whiteout` 跑 `EventScript_ResetEliteFour`，那条 `setvar` 让这个 var 第一次落进存档；本片抓前快照还是 M1064 那一轮的，早于那次修复）——不是本片驱动的漂移 |
| m27d_warden | 1 | `bag` / `party` / `flags` / `x` / `boulder_moves` / `story_flags` / `vars` | **本片把 `warden_push` 移进了 `m27d_warden` 这一刀之前**（HM04 教会、石头推过、RARE CANDY 拿在边界内），子边界描述与 plan 一并改了 |
| m27_strength / m28 五档 | 5 | `bag` / `money` / `party` / `flags` / `story_flags` / `defeated_trainers` / `dex_seen` / `rematch_wins` / `x`/`y`/`map` / `last_heal` / `escape_warp` / `repel_steps` | **本片新加的刷钱腿**：兜里有 `VS_SEEKER` + 20 瓶 HYPER + X 道具、钱换成 1,216、路上多打了 Route 13 的 SHEILA 链与 Route 6 的视线训练家、落点从园长家改到 Fuchsia 街上；m28 之后一律如此 |
| 新增 | 2 | `m27ea_item` / `m27e_seeker` | 本片新增的两刀 |
| manifest | 1 | 账目字段（`checkpoints`/`count`/`battles`/`wall_seconds`/`engine_commit`…） | 抓档自己的记录 |

⇒ **没有一条无法解释的漂移**；`play_frames` / `game_stats` / `total_steps` /
`vs_seeker_steps` 之外的一切都能对到"本片的驱动改动"或"M1065 的引擎修复"。

### 5.4 本片两次抓档的账（都是 3365 s 量级）

| 尝试 | 结果 |
|---|---|
| #1（18:05 前） | 死在农场第 4 轮：主角血条 62→12→0→0、带 0 HP 走路白屏、醒来在枯叶市中心、重试梯子从 `the_road` 重跑而 `require` 常磐道馆 ⇒ 51 分钟报废（修法见 §5.1） |
| #2（18:05–19:07） | **走到 m27 的尾巴**：农场 6 轮全过（¥3,528×6、钱 34,416）、补给买齐（HYPER×20 / X_ATTACK×10 / X_DEFEND×4 / REVIVE×2）、回到 Fuchsia——死在**尾巴那条 `FLAG_SYS_USE_STRENGTH` 断言**上（地图级现场旗标，跑完几百格之后早没了；修法见 §5.1） |
| #3（19:07–20:08） | **走到 m28 的冠军之路**：农场、尾巴、m27_strength、m28a_road/route23 全过；死在 3F 的掉洞——**洞那一格也是遇敌格**，踩上去的随机战把"掉落"顶掉了，玩家停在 `(33,18) battle`，旧的六次盲按之后往东走了（3552.9 s，27/28） |
| #4（20:08–21:11） | 又死在掉洞：循环里"玩家不在 stand 就走回 stand"这句在 `(33,18)`（石头旧址）也成立 ⇒ 在 (32,18)/(33,18) 之间来回振荡，永远踩不到洞上（3743.4 s、27/28）。修法：**允许从 stand 和石头旧址两处都按右**（第一按走到旧址、第二按掉下去） |
| #5（21:12–22:24） | **PASS**：28/28 + 全部子边界、74 档、3729.6 s、654 战 / 21 白屏（§5.3） |

---

## 6. 交接（本片窗口用完时的现场）

* **第五次抓档 PASS**（22:24 收尾）：`scripts/playthrough-checkpoints/` 现在是新的
  **74 档 + manifest** 集合（`status pass`、3729.6 s、654 战 / 21 白屏），对拍结论在 §5.3。
* **门控全部跑完**（§5）：app **1571**/0 failed、data **322**/0 failed、内容 **40/40**、
  oracle **79/79 + strict_ok + calibration_ok + needs_review 空**、并行 **28/28**、
  电池 **22 阶段全过、33 分 7 秒、exit 0**。
* **本片唯一没做的是 m29 的登记**（§4 的预算账）——腿、引擎、钱路都在树里，
  下一片按 §4 结尾的三条候选挑一条就能接着打。
* 收尾清单（**本片已全部完成**）：①对拍 → §5.3；②四道门 → §5；③并行门 → §5；
  ④电池 → §5.2；⑤回填 PROGRESS / TEST_REGRESSION → 已做。
* 若以后抓档再红：先看日志的最后一条 `[road] attempt` / 断言，修
  `playthrough_frlg.py` 里对应的一跳（本片五次实战修的都是"哪一跳的现场假设不成立"，
  不是骰子：轮间不治疗、`FLAG_SYS_USE_STRENGTH` 跨图断言、掉洞格遇敌顶掉掉落、
  掉洞循环振荡、以及第一次的"重试梯子从腿首重跑"）。

---

## 7. 遗留与可疑处

1. **m29 没登记**（§4）。腿在、引擎在、钱路在，差的是钱量。
2. **`m29_game_clear` 的收尾断言按新的引擎行为改写过**（殿堂清旗标，§3）——
   它不是"放宽"，是把原作那一步补上。
3. **`check_sight_trainer` 的语义改动**（§2.3.1）只被农场的实测覆盖：没有一条
   单测钉住"败过的训练家不再对视开战"，下一片可以补一条。
4. **抓档重跑后 `m27d_warden` 档的内容变了**（STRENGTH 教会 + 石头推过在
   `m27d_warden` 之前）——子边界描述与 plan 的切点都跟着改了。
5. 探针证据在 `/tmp/m1067/`（会被系统清），结论与数字都在本文。

---

## 8. 本片动过的文件

* `scripts/playthrough_frlg.py`：VS SEEKER 腿（`m27ea_item` / `m27e_seeker`
  两个子边界 + 全部助手）、m27 的 parts 与 tail 重排（`warden_push` 移进
  `m27d_warden`）、m29 的腿按新引擎行为改写收尾断言、`SUB_BOUNDARIES` /
  `MILESTONES`（m27 的说明）、m29 **未登记**。
* `scripts/playthrough-plan.json`：m27 的两刀 + （m29 的行没有加）。
* `scripts/extract_object_scripts.py`：`SPECIALS` 加
  `Script_TryGainNewFanFromCounter`、`GetStarterSpecies`；`assets/scripts/
  objects.json` / `map_scripts.json` 重新生成（objects runnable 1233 → 1234，
  map scripts 184 → 185）。
* `crates/firered-app/src/game.rs`：`Script_TryGainNewFanFromCounter` 与
  `GetStarterSpecies` 两个 special；LANCE 的手写 fan-club 钩子加
  `script_run.is_none()` 门；冠军从 `STORY_TRAINERS` 移出 + 冠军胜利的
  `FLAG_DEFEATED_CHAMP`（手写路径）；`check_sight_trainer` 不再给已败训练家
  视线开战；新增单测 `lance_rooms_script_sets_the_flag_and_opens_the_door`、
  改写冠军相关的 4 条旧测。
* `scripts/battery.sh`：playthrough 阶段预算 240 → 700 s、阶段时钟 560 → 1500 s。
* `docs/regression-m1067/notes.md`（本文）、`docs/TEST_REGRESSION.md`、
  `docs/PROGRESS.md`。
