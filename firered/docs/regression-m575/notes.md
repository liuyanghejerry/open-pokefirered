# M575 — 脚本 `multichoice` 与 Pokémon Center 护士族

M574 之后非 runnable 的对象脚本剩 **178** 条，挡路榜第一名是 `multichoice`（**44** 条
脚本，含整个 Pokémon Center 护士族）。这轮把它做真：列表资产、窗口几何、光标与
取消语义、脚本停住/恢复，再到护士链端到端（含四个 `special` 与
`dofieldeffect FLDEFF_POKECENTER_HEAL`）。

## 一、数字（`scripts/verify_script_coverage.py` 实跑）

| 指标 | 前（M574） | 后（M575） |
|---|---|---|
| runnable 对象脚本 | 1080 | **1104**（+24） |
| 支持的命令 | 85 | **86**（+1） |
| runnable 脚本能引到的台词 | 1034 | **1056**（+22） |
| 编译标签 / 对象事件 | 3281 / 1250 | 3281 / 1250（不变） |
| 非 runnable | 178 | **146** |
| 测试 | app 1001 + data 264 = 1265 | app **1004** + data **265** = **1269** |

轮后剩 146 条非 runnable，最挡路的命令（按**脚本条数**计）：`goto_if_lt` 13、
`givemon` 10、`getpartysize` 9、`removeitem` 9、`additem` 8、`setmetatile` 8、
`checkcoins` 7、`hidemonpic` 6、`showmonpic` 6、`checkitem` 5、`msgreceiveditem` 5、
`warp` 5。**只差 `special`/`specialvar` 名字**的有 **76 条**（128 个未实现名字）。

## 二、列表资产与抽取（提交 ①）

- **`scripts/extract_multichoice.py` → `assets/multichoice.json`**：
  decomp `src/script_menu.c:505-570` 的 `sMultichoiceLists` 逐条解出
  **65 张表 / 217 行**（id 0..64，`MULTICHOICE_YES_NO` = 0 → `["YES", "NO"]`），
  行文本是 `src/strings.c` 的 `gText_*` 实体字节；带 `--check`（不写文件、只报
  up to date / stale）。
- **`crates/firered-data/src/multichoice.rs`**：`items_of_id` / `id_of` /
  `items_of_name` / `count`（65），常量 `SCR_MENU_CANCEL = 127`、
  `SCR_MENU_UNSET = 255`（`include/constants/menu.h:4-5`）；一条表自检测试。
- **`scripts/extract_object_scripts.py`**：
  - `SUPPORTED` 加 `multichoice`；
  - `SPECIALS` 加护士链要的四个（`HealPlayerParty`、
    `SetUsedPkmnCenterQuestLogEvent`、`IsPlayerNotInTrainerTowerLobby`、
    `BufferUnionRoomPlayerName`）；
  - 新增 `split_arity()`（:142）——宏参数按**逗号与空白**两种分隔切：decomp 的
    `data/scripts/pkmn_center_nurse.inc:8` 是 `case 1 EventScript_PkmnCenterNurse_Goodbye`
    （少一个逗号），而汇编器本来就按空白切参，端口照它办；
  - `case_macro()`（:131）只把**≥2 参**的 `case` 展开成
    `goto_if_eq VAR_0x8000, COND, DEST`；1 参的（`case 2:` 之类）留成宏调用不展开，
    那条脚本照旧不进 runnable 集——宏名不许当命令活下来。
- 重抽 `assets/scripts/objects.json`（0 条脚本因表外 call/goto 被拒）。
- **`verify_script_coverage.py --calibrate` 的第 1 个注入故障从 `multichoice`
  换成 `givemon`**（前者本轮支持掉了，它自己那条"必须是未支持命令"的保护断言先炸
  ——正是它该有的行为）；data 侧
  `an_unsupported_command_removes_the_script_from_the_runnable_set` 的例子同理换
  `givemon`。

## 三、菜单本体与执行器接线（提交 ②）

### 窗口几何（照原作，不另造画法）

端口**早就有这个构造**：奖金柜台 / 自动贩卖机 / 代币台的 `MultichoiceMenu`
（`game.rs:3024-3094`）就是手写版的同一个窗口。这轮脚本路径**直接复用**它，
只新写一层 `ScriptMultichoice`（`game.rs:3116`）。几何全在窗口里：

- 宽度 `(strWidth + 9) / 8 + 1`，`strWidth = GetStringWidth(FONT_NORMAL, 最宽一行)`
  （`DrawVerticalMultichoiceMenu`，`src/script_menu.c:736`）；`left + width > 28` 时
  `left = 28 - width`（:737-738）。
- 高度查 `GetMCWindowHeight`（:755-780）：0→1、1→2、2→4、3→6、4→7、5→9、6→11、
  7→13、8→14、其余 1 格。
- 行打印 `MultichoiceList_PrintItems(windowId, FONT_NORMAL, 8, 2, 14, …)`
  （`src/menu.c:463`）：文本在窗口 **(8, 2)**、行距 **14px**、letterSpacing 0；
  光标 `Menu_InitCursor(…, left 0, top 2, 14, …)`：▶ 在窗口自身 **x 0**、
  y = 2 + 14i。
- 行文本原样收 decomp 的转义：`ABRA{CLEAR_TO 0x55}{FONT_SMALL} 180 COINS`、代币台的
  `{FONT_SMALL} 50 COINS{CLEAR_TO 0x45}¥1,000`——新增 `MultichoiceRow::from_text`
  （`game.rs:2972`）把 `{CLEAR_TO}`/`{FONT_SMALL}` 归位（标签/清到列/小字尾巴）。

**勘误（交接里写的"无边框窗口"不准确）**：原作 `DrawVerticalMultichoiceMenu` 在
`CreateWindowFromRect` 之后调的是 `SetStdWindowBorderStyle(windowId, FALSE)`
（`src/script_menu.c:741`），而这个函数的第二参名是 **`copyToVram`**
（`src/new_menu_helpers.c:599` → `DrawStdFrameWithCustomTileAndPalette`）——**窗框
是画了的**，FALSE 只是"先别拷进 VRAM"；紧接着的 `ScheduleBgCopyTilemapToVram(0)`
（:751）就是给它补的延迟拷贝。所以队列窗口是有框的标准窗（YES/NO 那种样子），
端口用既有的 1px 窗框近似画它。

### 输入、答案与脚本停/启

`Task_MultichoiceMenu_HandleInput`（`src/script_menu.c:808-840`）三件事：
`tIgnoreBPress` 为真时 B 被**吞掉**（继续等）；`count > 3` 时上下**环绕**
（`tWrapAround`，:798-799）；B → `gSpecialVar_Result = SCR_MENU_CANCEL`，A → 行下标，
随后 `DestroyScriptMenuWindow` + `ScriptContext_Enable()`。
`ScrCmd_multichoice`（`src/scrcmd.c:1427-1443`）开窗成功后
`ScriptContext_Stop()`；`ScriptMenu_Multichoice` 开窗前把 `gSpecialVar_Result`
清成 `SCR_MENU_UNSET`。

端口对应：

- `ScriptMultichoice::update(&[GbButton]) -> Option<u16>`（`game.rs:3148`）：
  `None` = 窗口还开着；`Some(行下标 / 127)` = 收摊。
- `ScriptWait::Multichoice`（`game.rs:9193`）：`tick_script_run_budget` 里用
  `frame_buttons`（每帧 just-pressed 的边沿，`game.rs:5622`）驱动窗口；
  答案写 `VAR_RESULT`、清窗口、`run.wait = None` → 脚本从下一条继续。
- 开窗先写 `VAR_RESULT = SCR_MENU_UNSET`；`token_value` 认 `SCR_MENU_CANCEL`/
  `SCR_MENU_UNSET`（脚本的 `case SCR_MENU_CANCEL, …` 就在用）。
- 第四参 `FALSE | (TRUE << 1)` 只取 `|` 前一段判 TRUE/1（低 bit 才是 ignore-B，
  `:724-726`）。
- 列表 id 收 `MULTICHOICE_*` 名或数字；名字/id 查不到（空表）→ **整体停下**，
  不半开一个空窗口。

## 四、护士族端到端（提交 ②）

`EventScript_PkmnCenterNurse`（`data/scripts/pkmn_center_nurse.inc:1-10`）：
`message` + `waitmessage` → `multichoice 19, 8, MULTICHOICE_YES_NO,
FALSE | (TRUE << 1)` → `switch VAR_RESULT`（0 → 治疗、1 与 `SCR_MENU_CANCEL` → 告别）
→ `incrementgamestat GAME_STAT_USED_POKECENTER` → `dofieldeffect FLDEFF_POKECENTER_HEAL`
→ `special HealPlayerParty` → `IsPlayerNotInTrainerTowerLobby` / `BufferUnionRoomPlayerName`
→ 收尾台词。

- **`special` 四连**（`game.rs:9591-9608`）：`HealPlayerParty` 治队伍并重设白屏点
  （`heal_location.c` 的 `SetHealLocation`，等同端口旧手写护士做的那两件事）、
  `IsPlayerNotInTrainerTowerLobby`（`VAR_RESULT = map != TrainerTower_Lobby`）、
  `BufferUnionRoomPlayerName`（端口没有 Union Room，写 0）、
  `SetUsedPkmnCenterQuestLogEvent`（空转）。
- **`dofieldeffect FLDEFF_POKECENTER_HEAL`** 进可接受集（`game.rs:10047`）：
  这个效果要做的活就是链上 `special HealPlayerParty` 那一下，收下它是诚实的。
- **权威归属**：护士交互（`game.rs:38766`）现在**先**跑对象自己的脚本
  （`start_object_script(script, Some(i))`，先写好 `VAR_FACING`），跑不动（脚本不在
  runnable 集、或已有别的脚本在跑）才回退到旧的手写 `heal_party()` + `last_heal`。
  也就是说：**脚本是权威，手写是回退**。
- **能跑几条**：`*_EventScript_Nurse` 标签 **20 条，20 条全可跑**。带 `multichoice`
  的 44 条脚本里 **21 条**转由执行器接管（20 条护士 + 双岛的
  `TwoIsland_JoyfulGameCorner_EventScript_InfoMan`），**剩 23 条**各有别的挡路：

| 卡在哪 | 条数 | 缺什么 |
|---|---|---|
| 渡船（各岛 Harbor + Vermilion） | 10 | `DrawSeagallopDestinationMenu` / `GetSelectedSeagallopDestination` / `DoSeagallopFerryScene` / `GetSeagallopNumber` / `IsPlayerLeftOfVermilionSailor` 五个 special |
| 代币台 + 奖金柜台三 clerk | 4 | `showcoinsbox`/`updatecoinsbox`/`hidecoinsbox`/`checkcoins`/`addcoins`/`removecoins`/`showmoneybox`… 与 `givemon`、`getpartysize`、`goto_if_lt` |
| 自行车店 clerk | 1 | `additem`/`removeitem`/`showmoneybox`/`hidemoneybox`/`msgreceiveditem` |
| 化石研究员 | 1 | `givemon` ×3、`removeitem` ×3、`getpartysize` + 昵称/箱子四个 special |
| 屋顶口渴女孩 | 1 | `checkitem`/`removeitem`/`additem`/`putitemaway` |
| 蘑菇老人（Move Maniac） | 1 | `checkitem`/`removeitem` + 教招 relearner 三个 special |
| Direct Corner / Union Room 两位 | 2 | 无线联机 special（端口没有链路） |
| 贴纸人 / 神秘事件俱乐部 | 2 | `StickerManGetBragFlags`、`ShowEasyChatScreen` 等 |
| Lostelle 的爸爸 | 1 | `messageautoscroll`/`hideobjectat`/`setmetatile` + 迷你游戏 special |

- **已知缺口（如实记）**：护士链里 `applymovement VAR_LAST_TALKED,
  Common_Movement_WalkInPlaceFasterLeft/Down` 与 `Movement_Bow` 这些 movement 标签
  端口表里没有，执行器对未知标签**什么都不做**（既有行为）——所以护士不会真的转身
  鞠躬，治疗照做；`FLDEFF_POKECENTER_HEAL` 的球台闪光动画端口没有，`waitfieldeffect`
  是空转（M574 就记着）。

## 五、测试（净增 3 条，改写 2 条）

| 测试 | 打什么 |
|---|---|
| `the_multichoice_window_uses_the_references_geometry` | 窗口矩形（`multichoice 19, 8` + YES/NO → `(152, 64, 32, 32)`）、超 28 格往左拉、`GetMCWindowHeight` 高度表（1/2/3/4/5/8 行）、`{CLEAR_TO}`/`{FONT_SMALL}` 行文本解析 |
| `a_multichoice_answer_lands_in_var_result` | 护士脚本的真实帧：窗口打开（行 = YES/NO、光标 0）→ Down 到 1 → A → `VAR_RESULT = 1`、窗口关闭、脚本**继续**走到 `EventScript_PkmnCenterNurse_Goodbye` 那句 |
| `multichoice_cancel_and_ignore_b` | B → `SCR_MENU_CANCEL`(127)；`ignoreBPress` 时吞掉且 A 仍能答；`ignore_b_press("FALSE \| (TRUE << 1)") == false`、`("TRUE") == true` |
| `pokecenter_nurse_heals_party`（**改写**） | 端到端走脚本链：招呼框 → `multichoice` 选 YES → 治疗 → HP/异常/PP 全恢复、`GAME_STAT_USED_POKECENTER == 1`、`last_heal` 落 Route4 |
| `an_unsupported_command_falls_back_whole`（**改写**） | 例子从护士换成 `PalletTown_ProfessorOaksLab_EventScript_BulbasaurBall`（`givemon`）——例子跟着支持面走 |

（M565 起这条测试的注释就写着"例子换过两次"，这轮是第三次，注释里已列全。）

## 六、三电池（`HEAD = 626d7e6`）

三个电池先 `rm -rf` 输出目录再全跑，原始输出进 `battery.log`（抬头记的就是这次
626d7e6 的跑），报告抄进本目录；引擎代码那三块提交的最后一个（`413db2e`）上一次
跑得同样结果，本目录里的报告是**最终 HEAD 上复跑**的那一份：

- 内容回归 **21/21** 全过（`content_report.json`，`engine_commit = 626d7e6`；
  含 `game-corner-prize-counters`、`game-corner-coin-counter` 这两个和
  `multichoice` 有关的场景——它们仍走手写柜台，未受影响）。
- playthrough **m01–m05** 全过（`playthrough_report.json`）。
- visual oracle **19 场景全过**：18 × 0px + `summary_flip` 26px（0.0677%，带排除带），
  校准 **3/3**（ROM 自重放 0px / 端口自重放 0px / 注入 8×8 灰块被检出 64px）——
  `visual_report.json`。
- 两个审计脚本同轮重跑：`verify_script_coverage.py`（1104 / 86 / 0 problems）+
  `--calibrate`（3/3，故障已换 `givemon`）、`verify_story_text.py`（192 行两层 0 diff）。
- `--features audio` 的 app 测试 **1014** 全绿（默认 build 1004）。

## 七、仍未做

- `multichoice` 剩余 23 条（上表）；`special`/`specialvar` 未实现名字 128 个
  （**76 条脚本只差它**）；`case` 只收 ≥2 参形态（1 参的 `case 2:` 仍挡脚本）。
- 长尾命令：`goto_if_lt`(13)/`givemon`(10)/`getpartysize`(9)/`removeitem`(9)/
  `additem`(8)/`setmetatile`(8)/`checkcoins`(7)。
- 护士链的动作：`Movement_Bow`、`Common_Movement_WalkInPlaceFasterLeft/Down`
  等 movement 标签端口没有（鞠躬/转身缺帧）；`FLDEFF_POKECENTER_HEAL` 的动画没有。
- 奖金柜台/自动贩卖机/代币台这些手写柜台仍走手写路径（它们各自的脚本里除了
  `multichoice` 还缺别的命令），所以同一个 `multichoice` 现在有两条驱动路径
  （窗口是同一个）——等那些命令补齐后会自然并到脚本路径。
- 窗口落位仍是端口既有的近似：原作把窗口放在 `(left+1, top+1)` 并画 1 格厚的标准
  窗框（`CreateWindowFromRect` + `DrawStdFrameWithCustomTileAndPalette`），端口画在
  `(left, top)`、框线 1px（既有约定，奖金柜台等一直如此）；本轮没动它。

## 主代理复跑（推送前）

三份报告由主代理在**推送前 HEAD `a6cb9dc`** 上重跑并覆盖（`engine_commit` 现即该
提交）：content **21/21**、playthrough **m01–m05**、visual **19 场景**（18×0px +
`summary_flip` 26px）+ **校准 3/3**；另跑 `cargo test -p firered-app` **1004 通过 /
0 失败**、`-p firered-data` **265 通过**、`verify_script_coverage.py`
**1104 runnable / 86 命令 / 0 problems + 注错 3/3**、`verify_story_text.py`
**192 行两相位 0 diff**。
