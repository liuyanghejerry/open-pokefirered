# M566 — 执行器：rematch / famechecker / 小族，以及"绝不半执行"的加固

M565 把线性执行器立起来（754 runnable，61 条命令）。这轮先把**静默半执行**的已知
口子逐个堵上，再把三族脚本收进来：VS SEEKER 再战、`famechecker`（连同
`switch`/`case`、`checkplayergender`、`copyobjectxytoperm`、
`setwildbattle`+`dowildbattle`），并在过程中修掉三处**解析级**的半执行。

## 一、数字（`scripts/verify_script_coverage.py` 实跑）

| 指标 | M565 | M566 |
|---|---|---|
| 带脚本的对象事件 | 1250 | **1250** |
| 编译进表的对象脚本 | 1246 | **1250**（全部对象都在表里） |
| **runnable**（闭包内命令全支持） | 754 | **1043**（+289） |
| 支持的命令 | 61 | **67** |
| 编译的标签（各脚本帧合计） | — | **3281** |
| 语料里的文本标签 | 4401 | **4445** |
| runnable 脚本引用到的文本标签 | 688 | **1000** |
| 表外目标（`out_of_table_calls`） | 5 | **0** |
| `verify_script_coverage.py` | 0 problems / 校准 3/3 | 0 problems / 校准 **3/3** |

三刀各自的增量：**① 加固**（表外目标 → 不可跑）runnable 不变但表外脚本 5 → 0 条
可接管；**② rematch 族** 754 → **988**（+234，`data/scripts/trainers.inc` 里 200 多条
训练家脚本的通用尾巴）；**③ famechecker + 小族** 988 → **1043**（+55）。

挡路最多的几族（非 runnable 207 条）：`special` 未实现的名字 126、`specialvar`
90、`multichoice` 44、`removeobject` 35、`bufferspeciesname` 26、`dofieldeffect`
24、`incrementgamestat` 22、`waitfieldeffect` 21、`pokemart` 20、`case` 20（全是
Pokémon Center 护士，被 `multichoice` 挡着）。

## 二、①：堵住静默半执行

- **抽取阶段**：`closed()` 收集 `call`/`goto`/`goto_if_*`/`call_if_*` 的**表外**
  目标，只要有一条就把这条对象脚本判成 `runnable=false`，清单写进资产
  （`out_of_table_calls`）。顺带修两处漏网：`data/event_scripts.s` 的共享片段
  （`EventScript_ReleaseEnd` 等）没被扫；语句里的**行内注释**
  （`call Foo @ Player only has starter`）被当成参数。
- **运行时**：`call`/`goto`/`goto_if_*`/`call_if_*` 的目标不在该脚本的帧表里时
  **整体中止**（`ScriptFlow::Done`），不下半句。
- **测试**：app `a_stray_jump_target_ends_the_run`（把运行中的脚本指到不存在的
  label，下一帧干净结束且不留半句）；data `no_runnable_script_jumps_outside_the_table`
  （凡是 runnable 的脚本，它每一个控制流目标都必须在自己的帧表里）。

## 三、②：rematch 族（754 → 988）

- 支持集加 `trainerbattle_rematch` / `trainerbattle_rematch_double` 与
  `specialvar ShouldTryRematchBattle`（后者是 `data/scripts/trainers.inc:2329-2340`
  那 200 多条脚本的通用尾巴：`trainerbattle_single` → `specialvar VAR_RESULT,
  ShouldTryRematchBattle` → `goto_if_eq VAR_RESULT, TRUE, …Rematch`）。
- 运行时：
  * `trainerbattle_single|double|no_intro` 先查 `defeated_trainers`——打过的走
    原作 `EventScript_NoTrainerBattle` = `gotopostbattlescript`：**跳过战斗、从下
    一条语句接着跑**。
  * `trainerbattle_rematch`：`rematch_ready` 里没有它就同 `EventScript_
    NoRematchBattle` → 跳过战斗继续跑；有它则按 `sRematches` 的下一档开战
    （`RematchTable::next_stage`，src/battle_setup.c:816-822），并清掉标记。
  * `_double` 还要两个能打的（`HasEnoughMonsForDoubleBattle`），不够就只显示宏的
    第四参那句。
  * `specialvar VAR_RESULT, ShouldTryRematchBattle`：`vs_seeker.c:1013-1020` 的
    语义（标记过 或 已经再战过），读该次脚本最后一次 `trainerbattle*` 的对手
    （`ScriptRun::last_trainer` = `gTrainerBattleOpponent_A`）。
- 测试：`rematch_battles_need_the_vs_seeker_mark`（没标记 → 不开战且脚本继续、
  有标记 → 按 `sRematches` 开战并吃掉标记）、`a_rematch_double_needs_two_healthy_mons`。

## 四、③：famechecker 与小族（988 → 1043）

### 抽取器

- 全局宏展开成真命令（`asm/macros/event.inc`）：`switch VAR` →
  `copyvar VAR_0x8000, VAR`（:1765-1767）；`case N, DEST` → `compare` +
  `goto_if_eq`，折成端口的三参形式 `goto_if_eq VAR_0x8000, N, DEST`
  （:1769-1772）；`famechecker P, I[, F]` → 宏自己那三条
  （`setvar VAR_0x8004` / `setvar VAR_0x8005` / `special`，:1824-1829），
  `FAMECHECKER_*` 从 `include/constants/fame_checker.h` 解成数字——运行时看到的
  还是原作那套变量传递。
  `famechecker` 的三参形式（道馆主的 `FCPICKSTATE_*` + `UpdatePickStateFromSpecialVar8005`）
  照原样展开，但那个 special 没进支持集（端口没有 Fame Checker 图标状态），所以
  那些脚本仍回退。
- 支持集 += `checkplayergender` `copyobjectxytoperm` `setwildbattle` `dowildbattle`。

### 解析级修正（三处半执行，都是 M565 留下的）

- **单冒号标签**：`data/scripts/*.inc` 用老式的 `Foo:`；以前只认 `::`，于是标签
  行被当成语句、目标标签整段进不了表——M566 ① 报的 5 条"表外目标"（`MysteryEventClub_
  EventScript_Woman` 的无线俱乐部族 + TrainerTower 的三条）其实就是它们。两种写法
  现在都算标签，表外目标 **5 → 0**。
- **`.macro` 体**：地图自己的 `.macro`（走位数据）不再被算成上一个标签的语句。
- **落穿**：一段跑完末尾就继续执行下一个标签（汇编把两段字节挨着放），抽取阶段把
  下一段的尾巴抄进来。`TrainerTower_Lobby/scripts.inc:111-115` 那类
  （`…ThanksForCompeting` 用 `msgbox` 结尾 + `…ReceptionistEnd` 的 `release; end`）
  以前会停在两段之间，`release` 永远跑不到。

### 运行时

- `special SetFlavorTextFlagFromSpecialVars`：读 VAR_0x8004/VAR_0x8005
  （fame_checker.c:1222-1230），记下端口 Fame Checker 屏读的
  `fame_{KEY}_{page}`——与手写通道（`FameChecker::grants_for`）同一个旗标；原作
  紧跟的 pick-state 更新是屏幕图标的事，端口不画。手写通道按**搭话的标签**记，
  执行器记的是**脚本自己跑到的那一页**（道馆主战后、`…TeaWomanMentionDaisy`
  这类分支只有执行器能给）。
- `checkplayergender`：`VAR_RESULT = player_female`（MALE 0 / FEMALE 1），并把
  `MALE`/`FEMALE` 加进 `token_value`（脚本下一句就拿它们比）。
- `copyobjectxytoperm LOCALID_X`：对象的 `home` 挪到它现在站的格子（端口的游走
  半径按 `home` 算）。
- `setwildbattle SPECIES, LEVEL` 存参数、`dowildbattle` 真开一场
  （`ScrCmd_dowildbattle`, src/scrcmd.c:1945-1950：开战后脚本停下，打完从下一句
  继续）。宏的第三参（持有物）没有脚本用，端口的野生怪也不带道具。

## 五、测试（app 939、data 257）

| 测试 | 断言 |
|---|---|
| `the_famechecker_special_records_the_page_it_ran`（app） | 直接驱动 `…PokemonJournalErika` 的帧：`fame_ERIKA_5` 被记下，VAR_0x8004/5 就是宏写的 5/5 |
| `checkplayergender_picks_the_scripts_own_branch`（app） | 男号由手写行先答（`son.`，执行器不接管）；女号没行匹配 → 执行器跑脚本、`VAR_RESULT` 1、`girl.` |
| `the_switch_case_table_jumps_to_the_matching_case`（app） | `switch`/`case` 四条各自只跳自己那格（BirthIsland 三角 0/1/2/3 → 四个目标逐个核对） |
| `setwildbattle_and_dowildbattle_start_a_real_battle`（app） | 跑 PowerPlant 顽皮弹那条：`pending_encounter` → 33 帧 intro → 真 `Battle`（ELECTRODE Lv34）→ 战斗结束后脚本从下一条继续（`FLAG_SYS_SPECIAL_WILD_BATTLE` 被清） |
| `copyobjectxytoperm_moves_an_objects_home_to_where_it_stands`（app） | MIGUEL 的 `home` 从 (99,99) 挪到它站的格子 |
| `an_unsupported_command_falls_back_whole`（app，改写） | 例子从胖男人换成护士的 `multichoice`（胖男人现在能跑了）；同一条里补上他接管的正面断言（原作那句话 + `fame_BROCK_2`） |
| `a_block_that_falls_through_carries_the_next_blocks_tail`（data） | TrainerTower 接待员那段带着下一段的 `release; end`；三角的 `switch`/`case` 展开成 `copyvar`/`goto_if_eq`，命令里再没有裸标签 |
| `no_runnable_script_jumps_outside_the_table`（data） | runnable 脚本的每一个 `call`/`goto`/`goto_if_*` 目标都在自己的帧表里 |
| `a_plain_talker_is_runnable`（data，改写） | 胖男人的 `famechecker` 编译成宏那三条（`setvar`/`setvar`/`special`） |

## 六、电池（全部按新代码跑）

```text
python3 scripts/content_regression.py --output /tmp/m566-content → 19/19
  （新增 `pewter-fatman-famechecker-page`：执行器接管胖男人的脚本、原作那句
   + `fame_BROCK_2`；`mt-moon-famechecker-page`：月见山 1F 那位既没有手写行也
   没有手写处理器的说话人，页 `fame_BROCK_4` 只有执行器能给出来）
python3 scripts/playthrough_frlg.py --output /tmp/m566-play      → m01–m05
python3 scripts/visual_oracle.py --output /tmp/m566-vo           → 19 场景 + 校准 3/3
python3 scripts/verify_script_coverage.py                        → 覆盖数字，0 problems
python3 scripts/verify_script_coverage.py --calibrate            → 3/3
python3 scripts/verify_story_text.py                             → 192 行两层都 0 diff
```

实跑结果：content **19/19 pass**、playthrough `reached: [m01…m05]`、visual 十九场景
（`bedroom` … `double_battle` 全 0px，`summary_flip` 26px = 0.0677%，带排除带）、
校准三态 `rom_self_zero` / `ours_self_zero` / `injection_detected` **3/3**、
`verify_script_coverage.py` 0 problems + 3/3、`verify_story_text.py` 两相位 0 diff。
报告抄在 `docs/regression-m566/{content,playthrough,visual}_report.json`，且三电池与
两个审计脚本在**本轮最后一个提交**（`555af08`，文档提交）上又各复跑了一遍，数字
与上表逐项一致——`engine_commit` 字段就是那个提交。
主代理随后又在**推送前提交 `72d717d`** 上各复跑一遍（`engine_commit` 现即该提交）：
content 19/19、playthrough m01–m05、visual 19 场景（18×0px + `summary_flip` 26px）
+ 校准 3/3、`verify_script_coverage.py` 1043 runnable / 67 命令 / 0 problems + 注错
3/3、`verify_story_text.py` 192 行两相位 0 diff——与上表逐项一致。

## 七、仍未做 / 有差的地方（如实说明）

- **秘传技字段效果族照旧回退**：`dofieldeffect` 24 条脚本、`waitfieldeffect` 21、
  `setfieldeffectargument` 4、`checkpartymove` 3（合计 52 行挡路、24 条脚本，全是
  非 runnable）。**只补这一族只多 1 条 runnable**（`EventScript_StrengthBoulder`），
  其余 23 条同时卡在别的命令上（`special` 未实现的名字、`bufferspeciesname`、
  `incrementgamestat`…）——它是**下一刀**，但不是一个人能收完的。
- `special`/`specialvar` 只认端口实现过的 5 个名字；未实现的名字一律整体中止。
- `switch`/`case` 展开照旧，但**用的脚本都还被别的命令挡着**（护士族的
  `multichoice`），所以这轮 runnable 的增量不来自它；`case 1 EventScript_…`
  （`data/scripts/pkmn_center_nurse.inc:8` 少一个逗号，反汇编源自己的写法）留在表
  里当普通命令，正好继续挡着那条脚本。
- `multichoice`(44)、`removeobject`(35)、`pokemart`(20)、`waitbuttonpress`(19)、
  buffered 名字族（`bufferspeciesname` 26 / `buffernumberstring` 16 /
  `bufferitemname` 11 / `bufferboxname` 7）都还没支持。
- `setwildbattle` 的第三参（持有物）被忽略（语料里没有脚本用）；`dowildbattle`
  之后的 `specialvar VAR_RESULT, GetBattleOutcome` 没实现，所以那条脚本走完后
  干净结束（不半执行），不会走 `B_OUTCOME_*` 分支。
- **Fame Checker 屏**：旗标写进去了，但端口那屏自己的 pick-state（原作
  `UpdatePickStateFromSpecialVar8005` 画的剪影/彩色图标）没建模。
- 隐藏的"杂志架"对象（`FLAG_HIDE_POSTGAME_GOSSIPERS` / `FLAG_HIDE_FAME_CHECKER_*`
  那一批，`graphics_id 0`）在端口根本没生成，所以它们的 `famechecker` 脚本跑不到
  ——这是对象显隐系统的缺口，不是执行器的。
- 文本通道的**按键提示/系统菜单字符串**（`src/**/*.c` 里的）仍没进语料。
- `waitse`/`waitfanfare`/`waitmoncry` 用固定 24 帧近似、`fadeout/fadescreen/
  waitstate` 是 no-op；`random` 用端口自己的 RNG；`flag` 映射是启发式。
