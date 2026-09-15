# M576 — `special` 白名单第一批（队伍选择 / 战斗结果 / 交换 / 渡船 / Fame Checker 记录）

M575 之后非 runnable 的对象脚本剩 **146** 条，其中 **76 条只差 `special` 名字**
（执行器只认 9 个）。这轮把挡路榜点名的 **15 个名字**补上——能真做的真做，只能
no-op 的写清依据（`DisableMsgBoxWalkaway`）。

## 一、数字（`scripts/verify_script_coverage.py` 实跑）

| 指标 | 前（M575） | 后（M576） |
|---|---|---|
| runnable 对象脚本 | 1104 | **1150**（+46） |
| 支持的命令 | 86 | 86（不变——`special` 是名字不是命令） |
| 认的 special 名字 | 9 | **24**（+15） |
| runnable 脚本能引到的台词 | 1056 | **1190**（+134） |
| 非 runnable | 146 | **100** |
| 只差 `special` 名字的脚本 | 76 | **30** |
| 未实现的 special 名字 | 128 | **114** |
| 测试 | app 1004 + data 265 = 1269 | app **1011** + data **270** = **1281** |

轮后剩 100 条非 runnable，最挡路的**命令**：`goto_if_lt`(13)、`givemon`(10)、
`getpartysize`(9)、`removeitem`(9)、`additem`(8)、`setmetatile`(8)、`checkcoins`(7)、
`hidemonpic`/`showmonpic`(各 6)、`checkitem`(5)；最挡路的 **special 名字**：
`ChangePokemonNickname`(11)、`DrawWholeMapView`(8)、**训练家粉丝俱乐部三连**
（`Script_GetNumFansOfPlayerInTrainerFanClub` / `Script_BufferFanClubTrainerName` /
`Script_IsFanClubMemberFanOfPlayer`，各 8 条且都"只差它"）、
`ChangeBoxPokemonNickname`(7)、`ShouldShowBoxWasFullMessage`(7)、
`GetPCBoxToSendMon`(7)、`StartLegendaryBattle`(6)。

## 二、队伍选择族

- **`DisableMsgBoxWalkaway` — no-op**。依据：`src/script.c:245-248` 只是把
  `sMsgBoxWalkawayDisabled` 立起来，效果是"玩家按方向键时消息框不把角色带走"；
  端口的消息框从来没有这个行为（M564 notes 已记），所以标志本身没有可翻的开关。
  测试跑 `EventScript_CanOnlyBeLearnedOnce` 这条真实脚本，断言"脚本继续跑、世界没变"。
- **`ChoosePartyMon`**（`src/party_menu_specials.c:14-22`）：开端口既有的队伍页
  （`PartyPick::ScriptChooseMon`），答完写 `VAR_0x8004` —— 选中是槽位，B 退出是
  `PARTY_SIZE`（`SLOT_CANCEL`，`src/party_menu.c:1193-1213` / `:1229-1257`）；
  面板关掉 = overlay 收摊，`waitstate` 放行。
- **`ChooseMonForMoveTutor`**（`src/party_menu.c:5793-5812`）：教招 id 在
  `VAR_0x8005`，开同一个队伍页（`PartyPick::ScriptTutor`），选中的处理照
  `TryTutorSelectedMon`（`:5391-5423`）：学不会/已学会 → 停在菜单里出提示；
  有空位 → `GiveMoveToMon` 直接教（`VAR_RESULT = TRUE`）；四招 → 走端口既有的
  "换掉哪一招"页（`ShowSelectMovePokemonSummaryScreen`，也就是 ROM 的
  "要替换吗"那一步的对应物），换成功 `VAR_RESULT = TRUE`、中途退出 `FALSE`。
  B 退出 → `VAR_0x8004 = PARTY_SIZE`、`VAR_RESULT = FALSE`。
  教招表：`scripts/extract_tutor_learnsets.py` → `assets/tutor_learnsets.json`
  （15 个常规教招 + 3 个御三家专属，387 物种位图；`CanLearnTutorMove`
  `src/party_menu.c:1907-1930`）。

## 三、战斗结果与交换族

- **`GetBattleOutcome`**（`src/field_specials.c:153-156`）：`VAR_RESULT` =
  `gBattleOutcome`。端口新增 `battle_outcome` 字段，单打收尾（捕获 7 / 胜 1 /
  负 2 / 逃 4）与双打收尾都写；`token_value` 认全部 10 个 `B_OUTCOME_*`
  （`include/constants/battle.h:76-86`）。
- **交换族四名**（`src/trade_scene.c`）：
  - `GetInGameTradeSpeciesInfo`（`:2434-2441`）：`VAR_0x8004` 是 `INGAME_TRADE_*`，
    返回被问的物种（端口用物种表的编号，和 `bufferspeciesname` 同一套编码），
    两个名字进 `STR_VAR_1/2`；
  - `GetTradeSpecies`（`:2514-2520`）：`VAR_0x8005` 槽位的物种，蛋给
    `SPECIES_NONE`；
  - `CreateInGameTradePokemon`（`:2456-2512`）：照 `sInGameTrades` 建怪——
    **等级跟随送出的那一只**，个体值/特性槽/OT 名与 id/个性化/昵称/携带物/
    亲密度词条全来自表，`METLOC_IN_GAME_TRADE` + `traded`（×1.5 经验）；
  - `DoInGameTradeScene`（`:2774-2790`）：交易场景 + 收尾换队（送出的走、
    换来的进队伍、图鉴登记）。
- **交换表**：`scripts/extract_ingame_trades.py` → `assets/ingame_trades.json`
  （9 条，FireRed 分支）。

## 四、渡船族五名

- **`DrawSeagallopDestinationMenu`**（`src/script_menu.c:1234-1288`）：窗口
  `CreateWindowFromRect(17, top, 11, numItems*2)`（11 格宽、每行 2 格 = 16px），
  行表按页跳过"船正停着的港口"，末尾 `OTHER`（第 1 页 → 第 2 页）与 `EXIT`；
  行文本是 `sSeagallopDestStrings` + `gText_Other`/`gOtherText_Exit`
  （`assets/seagallop/destinations.json`）。输入用与 `multichoice` 同一个
  `CreateMCMenuInputHandlerTask` 语义（上下 + 环绕、A 给行号、B 给
  `SCR_MENU_CANCEL`）。
- **`GetSelectedSeagallopDestination`**（`:1291-1330`）：行号 → `SEAGALLOP_*`，
  两页各自的 MORE/EXIT 位移与"跳过所在港口"的编号修正，逐条照抄。
- **`GetSeagallopNumber`**（`src/seagallop.c:454-491`）：HI-SPEED 号（1/7/10/12/
  2/3/5/6 那套阶梯）。
- **`IsPlayerLeftOfVermilionSailor`**（`:496-504`）：`map == VermilionCity &&
  x < 24`。
- **`DoSeagallopFerryScene`**（`:174-247` + 两个 sprite 回调 `:403-441`）：
  海面按 `ChangeBgX(3, 0x600, …)` 即 6px/帧滚动（东西向由
  `sTravelDirectionMatrix` 决定）、64×64 渡轮 3px/帧横渡、每 5 帧一个尾迹
  （尾迹的 20/20/15 帧动画照 `sSpriteAnims_Wake_WB`），140 帧后淡出，
  `sSeag` 的坞口 warp（`:62-73`）。素材
  `scripts/extract_seagallop.py` → `assets/seagallop/`。

## 五、Fame Checker 记录

- **`UpdatePickStateFromSpecialVar8005`**（`src/fame_checker.c:1232-1246`）：
  照原作的两道闸——`NO_DRAW`(0) 什么都不画、`SILHOUETTE`(1) 不覆盖已经 `COLORED`(2)
  的页——把 `VAR_0x8004` 那位（`PEOPLE` 下标）的状态记进 `fame_pick_state`。
  **端口没有 Fame Checker 屏幕**，所以只做到"记录条目"级别：状态进去了、能读回来，
  但没有那屏 UI 去画它（notes 与 §3.5 都写清）。8 条只用这个名字的馆主脚本因此
  转由执行器接管（徽章解释 = 战后首次对话给 TM 的那条链，见测试一节）。
- 表里没有 `UpdatePickStateFromSpecialVars` 这个名字（`data/specials.inc` 只有
  `UpdatePickStateFromSpecialVar8005`；`…SpecialVars` 是
  `SetFlavorTextFlagFromSpecialVars`），所以**只实现了 15 个中的实际存在者**。

## 六、两处勘误（按原作改）

1. **`specialvar VAR, X` 要写 `VAR`**：端口原先写死 `VAR_RESULT`。多数脚本确实用
   `VAR_RESULT`，但渡船用 `specialvar VAR_0x8006, GetSelectedSeagallopDestination`
   ——不写目标变量的话整条航线会读到一个 0。现在按 `ScrCmd_specialvar` 写 `arg(0)`。
2. **`gSpecialVars` 不随换图清零**（`firered-data/src/vars.rs`）：
   `GetVarPointer` 把 0x8000+ 交给独立的 EWRAM 数组 `gSpecialVars`
   （`src/event_data.c:185-214`），`ClearTempFieldEventData` 只抹
   `gSaveBlock1Ptr->vars` 的 `TEMP_VARS_START` 段。端口原先把 `VAR_0x8*` 当 temp
   一起抹了——渡船正是"warp 之后还要读 `VAR_0x8006`"，一测就露。现在三种寿命：
   saved / temp（换图清）/ scratch（不存盘、不清）。旧断言按原作改写并注明。

## 七、测试（+6 条，其中 1 条既有断言按原作改写）

| 测试 | 打什么 |
|---|---|
| `choose_party_mon_hands_the_slot_to_the_script` | 真实脚本（Route 2 的 REYLEY）：队伍页选中 → `VAR_0x8004` = 槽位；B → `PARTY_SIZE` |
| `the_move_tutor_teaches_the_tutor_move` | Route 4 的 MEGA PUNCH 教学点整条：YES → 只看一次 → 选 CHARMANDER → 学会 + `VAR_RESULT = TRUE` |
| `an_in_game_trade_swaps_the_mons_the_table_asks_for` | Cinnabar 的 GARETT（`INGAME_TRADE_SEEL`）：PONYTA 换 SEELOR——物种核对、场景、换队，昵称/OT/个体值/等级全对 |
| `a_harbor_sailor_sails_to_the_port_you_pick` | Five Island 船夫：目的地列表（行表断言）→ 选 THREE ISLAND → 船名 → 渡船场景 → `sSeag` 的 (8,5) 坞口 |
| `get_battle_outcome_reports_the_three_answers` | 真正的 ELECTRODE 脚本：胜 → 脚本读到 1、逃（POKé DOLL）→ 4、捕获 → 7（+ 静态怪的旗标） |
| `the_no_op_specials_let_the_script_run_on` | `DisableMsgBoxWalkaway` 的"脚本继续、世界没变" + Fame Checker 记录的三道闸 |
| `every_whitelisted_special_has_an_implementation` | 漂移防线：逐个 runnable 脚本的 `special`/`specialvar` 名字都必须在执行器里认账 |
| `gym_leaders_explain_the_badge_after_the_tm`（**改写**） | 馆主脚本现在 runnable：战后首次对话照原作**给 TM**（`goto_if_unset FLAG_GOT_TM03_FROM_MISTY`），不再是手写的"给过 TM 才解释徽章" |

## 八、三电池

在 `af385c9`（引擎代码 + 文档那一块提交；此后再改的就是数字勘误）上先 `rm -rf`
输出目录再全跑，原始输出进 `battery.log`（抬头记的就是这次跑），报告抄进本目录
——`engine_commit` 因此都是 `af385c9`：

- 内容回归 **21/21** 全过（`content_report.json`，`engine_commit = af385c9`）。
- playthrough **m01–m05** 全过（`playthrough_report.json`）。
- visual oracle **19 场景全过**：18 × 0px + `summary_flip` 26px（0.0677%，带排除带），
  校准 **3/3**（`visual_report.json`）。
- 两个审计脚本同轮重跑：`verify_script_coverage.py`（**1150 runnable / 86 命令** /
  1190 台词 / 0 problems）+ `--calibrate` **3/3**、`verify_story_text.py`（192 行
  两层 0 diff）。

## 九、仍未做

- 剩 100 条非 runnable：命令长尾（`goto_if_lt`/`givemon`/`getpartysize`/`removeitem`/
  `additem`/`setmetatile`/`checkcoins`…），special 名字 114 个；
  **只差 special 的 30 条**里最大的是训练家粉丝俱乐部三连（8 条，端口已有数据与
  手写流程，只缺那三个名字）与 `ChangePokemonNickname`/`ChangeBoxPokemonNickname`/
  `GetPCBoxToSendMon`/`ShouldShowBoxWasFullMessage`（宝可梦箱子/昵称族）。
- 渡船的**航行动画只做到"海面 + 渡轮 + 尾迹"**：原作的窗（WIN0）遮罩、船身
  起伏与到达时的靠岸过场没有建模；`DoSeagallopFerryScene` 的淡出用端口的
  BGM 停播近似。
- 交易场景：共享背景 + 两只怪 + 原作四句台词 + 换队；原作的**仿射"两怪交叉过
  中线"与精灵球来往**没有建模（notes 记明）。
- `CreateInGameTradePokemon` 不建 MAIL（`heldItem` 是邮件时的 `mailNum` 词条
  没进端口），BEAUTY/CUTE 等亲密度词条与 SHEEN 也没进 `Mon`（端口没有选美数据）。
- Fame Checker：状态只记录，屏幕不建模；`SetFlavorTextFlagFromSpecialVars` 的
  pick-state 副作用照旧不画。
- `ChooseMonForMoveTutor` 的"学不会"提示用端口的文案常量，不是原作的
  `gText_PkmnCantLearnMove` 逐字串（原作那句在 `src/strings.c`，未进语料）。

## 主代理复跑（推送前）

三份报告由主代理在**推送前 HEAD `5090096`** 上重跑并覆盖（`engine_commit` 现即该
提交）：content **21/21**、playthrough **m01–m05**、visual **19 场景**（18×0px +
`summary_flip` 26px）+ **校准 3/3**；另跑 `cargo test -p firered-app` **1011 通过 /
0 失败**、`-p firered-data` **270 通过**、`verify_script_coverage.py`
**1150 runnable / 86 命令 / 24 个 special 名 / 0 problems + 注错 3/3**、
`verify_story_text.py` **192 行两相位 0 diff**。
