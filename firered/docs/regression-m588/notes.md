# M588：连续新游戏回归往前推（m06–m08）与它逼出来的引擎 bug

审阅者的原话是"连续新游戏回归仍只到领取图鉴"，覆盖面应当优先补"正常成长的
八徽章连续流程"。这一轮把 `scripts/playthrough_frlg.py` 从 m05（图鉴）续到
**m08**，途中被道馆徽章卡住，挖出并修掉一个真 bug。

## 一、结果（一次 run，真实输入）

| 里程碑 | 说明 | 时间 |
|---|---|---|
| m01–m05 | 不变（开场 → 大木研究所 → 常磐 → 包裹 → 图鉴） | 12.0s |
| **m06_forest** | 常磐市 → 2 号路 → **常磐森林** → 尼比市（含向导带路场面） | 49.3s |
| **m07_boulder** | 尼比道馆：练到 CHARMELEON L16 → **BROCK → 灰色徽章 + TM39** | 83.0s |
| **m08_route3** | 回程 → 3 号路 → 4 号路 → **月见山 1F** | 101.3s |

`status: pass`，8/8 里程碑，wall **101.3s**，途中打掉 **113** 场战斗
（`battles` 计数进报告：`Game.battle_loop` 真开打过才 +1）。报告仍是
`first-clear-report.json` + `first-clear-progress.json` + `protocol.jsonl`。

## 二、里程碑做了什么（都走真入口，不 teleport）

- **m06**：出研究所 → Pallet → `cross_route1` 北上 → **常磐宝可梦中心回血**
  （它的 `OnTransition` `setrespawn`（M587）就是白屏落点——重试梯子因此落在路线
  旁而不是家里）→ 2 号路南段草地练到 L10 → 南入口 → 森林迷宫（BFS 走 155 格，
  `tries=200`）→ 北入口 → 2 号路北段 → 尼比。断言：地图、
  `FLAG_WORLD_MAP_PEWTER_CITY`（M587 的 `setworldmapflag`）、道馆向导自己的
  带路场面跑完（`removeobject`，`wait_for` 轮询"他不在了"）。
- **m07**：尼比中心回血 → 2 号路北段草地**练到 L16**（L13 `METAL_CLAW`、
  L16 进化——游戏自己的对策）→ 道馆**中列直上**找 Brock。**选了"绕开馆内小弟
  CAMPER LIAM"这条线**：他的 sight 线只看西侧列，中列（x 5..7）从入口直通
  Brock，跳过他就是满血进 leader。断言：`defeated_trainers` 有 `LEADER_BROCK`、
  `FLAG_BADGE01_GET`、`FLAG_DEFEATED_BROCK`、`TM39` 只发一份、`VAR_MAP_SCENE_
  PEWTER_CITY == 1`、队伍没被改写（同一只 CHARMELEON、等级不降）。打 leader
  用 `fight(move="METAL_CLAW")`（每回合把光标走回那招——`battle_loop` 的
  "第一个招"默认会一直 SCRATCH 岩石系）。
- **m08**：道馆出来先在 2 号路北段草地练到 L18（3 号路五个训练家 L9-14 会磨死
  单只），再走 3 号路的之字形（北口在 x 68..75、rows 0..2，Route 4 连接 offset
  60）→ 4 号路 → 月见山 1F。**洞里那程（B1F → 华蓝侧）不在这一轮**：一只
  CHARMELEON 过洞要更多等级，而"练级 → 过洞 → 白屏重试"的梯子还要再收一收；
  notes 与 FIDELITY_AUDIT §1.4/§5 都写明它是下一刀。

## 三、白屏/回血/重试（要求 2）

- 每一次"被送回某处"都能重新规划：`to_route2_south` / `to_route2_north` /
  `to_pewter` / `recover_pewter` / `to_mt_moon` 都是幂等的"从当前地图把玩家带到
  路线上的某个点"，重试梯子（`cross_forest`、`grind_lead` 的 `recover`、
  `m07` 的 leader 重试、`m08` 的 `to_mt_moon`）只调用它们，不看是哪一次失败。
- 失败信息带**里程碑 + 地图 + 坐标**：
  `m06_forest: AssertionError: … — at ViridianCity (26,27)`；报告里还有
  `failure_state`（整份 debug state）。
- 走位自愈这一轮补了两处（都是被 m06/m07/m08 逼出来的）：
  1. **等级提升的"学这招吗？"提示屏**（debug `mode == "menu"`）——`nav_to` 遇到
     就按 B 退出，`playthrough_frlg.clear_prompts` 给各走位循环共用；m08 的
     练级正是撞上它才卡成"nav stuck in mode menu"。
  2. `walk_to_map`/`wait_for` 现在也吃**对话框**（尼比东口那个送跑步鞋的向导
     场面会把玩家按住）。

## 四、过程中发现并修掉的引擎 bug（要求 4）

### 4.1 `trainerbattle_*` 的事件脚本被整块丢掉（**真 bug，m07 暴露**）
- 现象：m07 打赢 Brock，`defeated_trainers` 里有 `LEADER_BROCK`，但
  **`FLAG_BADGE01_GET` 永远不立**，TM39 也走了手写兜底。
- 原作：`trainerbattle_single TRAINER, intro, defeat, event_script, music` 展开成
  `TRAINER_BATTLE_CONTINUE_SCRIPT*`；赢下之后脚本**跳到宏自带的 event script**
  （`EventScript_DoTrainerBattle` 收尾 → `EventScript_EndTrainerBattleContinueScript`
  → `gotobeatenscript` → `BattleSetup_GetTrainerPostBattleScript()` =
  `sTrainerABattleScriptRetAddr`）——道馆主的徽章、地图变量、`set_gym_trainers`
  全在那块里（data/scripts/trainer_battle.inc:117-127、src/battle_setup.c:82/:125、
  PewterCity_Gym/scripts.inc:11-27）。
- 端口旧行为有两层错：①执行器只认前两个参数，赢了接着跑**下一条语句**；
  ②道馆主是 `TRAINER_TYPE_NONE`，talk 路径的**手写捷径先抢跑**，脚本根本没跑。
- 修（`game.rs`）：①`battle_end_script`（每次 trainerbattle 重置，照
  `InitTrainerBattleVariables`）记下事件脚本，`ScriptWait::Battle` 在**赢**时把
  run 跳到那块（和 `goto` 同形）；②sight 触发的战斗没有 run 可续，改成在战斗
  收尾时 `start_script_at` 那块（Pokémon Tower 7F 的三个 grunt 是这种）；
  ③talk 路径只在**对象脚本里带事件脚本**时让脚本优先（其余 trainer 保持手写
  捷径，不扩大这一轮的面）。
- 抽取器：`control_targets` 认 trainerbattle 的事件脚本参数，那块进闭包
  ——**以前它根本不在资产里**（27 个这种标签），于是覆盖统计把"跑不动"算成了
  "可跑"。顺带：`set_gym_trainers` 抽成宏展开（`setvar VAR_0x8008, N` +
  `call EventScript_SetGymTrainers`），执行器补 `settrainerflag`；
  `GetPlayerFacingDirection` 进 special 白名单（五岛仓库那条脚本靠它留在
  runnable 集里）。
- 手写兜底让位：TM 兜底改看原作旗标 `FLAG_GOT_TM*_FROM_*`，且脚本要接手时跳过
  ——否则一次胜利发**两份 TM**（实测过）。
- 测试 +1：`a_won_trainer_battle_resumes_at_the_macros_event_script`。**既有 5 条
  按原作改写**：`cerulean_gym_misty_battle`、`cinnabar_blaine`、`brock_awards_tm39`
  （TM/徽章现在是脚本自己的文本框，要先翻页）、`cinnabar_blaine` 结尾（Brock 之
  后 Cinnabar 的 Bill 场面被 `VAR_MAP_SCENE_CINNABAR_ISLAND=1` 武装，原来那条
  "走进研究所"的尾巴归它了）；Miguel 与三岛机车党保持手写捷径不动。

### 4.2 `trainer_event_script` 的兜底把文本标签当成了事件脚本（**视觉 oracle 抓到的回归**）
- （一）里的实现用"命令不是 `trainerbattle_double` 就取第 3 个参数"兜底：
  `trainerbattle_rematch_double TRAINER, intro, lose, not_enough` 的第 4 个参数是
  **文本标签**，于是 Route 12 那对年轻情侣被当成"有事件脚本"、talk 路径把脚本跑
  了起来（只弹一句 "GIA: Hey, JES…"），双打场景里战斗再也开不起来。
- 三电池里的 **visual oracle `double_battle` 场景**一眼照出来（
  `condition 'battle' not reached`）——这就是"电池抓回归"的实例。
- 修：只认 `trainerbattle_single`（第 4 个参数）/ `trainerbattle_double`（第 5 个），
  `trainerbattle_no_intro` 与 rematch / earlyrival 族一律 None；对象侧
  `object_event_script` 同步收紧。测试 +1
  （`only_the_forms_that_carry_an_event_script_report_one`）。

### 4.3 调试状态看不见两个"占着帧"的屏幕（harness 缺口，一并补）
- **`multichoice`**（M575 的脚本菜单，护士的 YES/NO 就是它）：debug state 现在
  带 `mchoice: {rows, cursor}`。以前 harness 只能"盲按 A"，护士链会在
  "mode 还是 overworld、其实菜单还开着"的状态里空转。
- 一处相关小坑：`heal_at_center` 以前用 `interact()` 翻页，它在问候语关掉那帧就
  返回，YES/NO 没人答 ⇒ 治疗永远不发生。现在按 `mchoice` 判、按到血满为止。
- `set_gym_trainers` 的配套 `settrainerflag` 也进了执行器（把
  `defeated_trainers` 当 `TRAINER_FLAGS_START + id` 的那面镜子）。

## 五、数字（`verify_script_coverage.py`）

| | M587 | M588 |
|---|---:|---:|
| 对象脚本可跑 | 1217/1250 | **1217/1250**（五岛仓库那条曾掉出，补 `GetPlayerFacingDirection` 后回来） |
| 地图脚本可跑 | 174 | **175** |
| 触发器可跑 | 463/491 | 463/491 |
| 支持命令 | 134 | **135**（+`settrainerflag`） |
| special 名字 | 56 | **57**（+`GetPlayerFacingDirection`） |
| runnable 引到的台词 | 1454 | **1456** |

（注：M588（一）的提交信息里写成"命令 134 → 136"，实际是 **135**；这里是准数。）

测试：app **1076**（M587 1074 + 2）＋ data **271** ＝ **1347** 全绿。

## 六、电池

三电池全跑（先 `rm -rf` 输出目录），归档在 `docs/regression-m588/`：
`battery.log` + `content_report.json` + `playthrough_report.json` +
`visual_report.json`。数字见 `battery.log` 末尾的小结。

## 七、仍未做 / 下一刀

- **m08 的后半**：月见山 B1F → 华蓝侧（Route 4 东口 / 华蓝市）。需要给这条线
  补"洞里练级 + 白屏从 Pewter 走回来"的梯子，或者让 harness 带上第二只宝可梦。
- 徽章链的后面七枚（Misty 起）还只有单元测试，没有连续基线。
- `trainerbattle_*` 的事件脚本修好之后，**其它带事件脚本的 trainer**（Cinnabar
  道馆的答题训练家、Pokémon Tower 7F 的 grunt、Saffron Dojo 的 Koichi）走的
  是新路径但还没有连续测试覆盖；sight 那条（Tower grunt）只做了实现，没配
  端到端用例。

## 主代理复跑（推送前）

`cargo test -p firered-app` **1076 通过 / 0 失败**、`-p firered-data` **271 通过**；
content **23/23**；playthrough **8/8 里程碑**（m01–m08，**113 场战斗**、wall 100.8s，
途中 route3 一次重试后自愈）；visual **21 场景**严格跑（`--strict`：`strict exit=1`，
仅 `battle_move_anim` 0.5807% 与 `battle_move_anim_growl` 0.9661% 两条 needs_review）
+ 校准 3/3；覆盖审计：对象 **1217**/1250、地图脚本表 **175**/209、触发器 **463**/491、
命令 **135**、special 名字 **57**。
