# M574 — 挡路榜清扫第一批（缓冲族 / waitbuttonpress / pokemart / gamestat / 秘传技字段效果）

M565–M568 把线性执行器立起来并接上对象显隐之后，非 runnable 的对象脚本还剩 **201**
条，挡路的是几族"系统"命令。这轮把其中五块补上（`multichoice`（79 条）、`givemon`、
`case` 按计划留给下一刀）。

## 一、数字（`scripts/verify_script_coverage.py` 实跑）

| 指标 | 前 | 后 |
|---|---|---|
| runnable 对象脚本 | 1049 | **1080**（+31） |
| 支持的命令 | 69 | **85**（+16） |
| runnable 脚本能引到的台词 | 1010 | **1034**（+24） |
| 编译标签 / 对象事件 | 3281 / 1250 | 3281 / 1250（不变） |
| 测试 | app 995 + data 261 = 1256 | app **1001** + data **264** = **1265** |

本轮之前，非 runnable 的 201 条里最挡路的命令（按**脚本条数**计，我的口径）：
`multichoice` 44、`bufferspeciesname` 26、`dofieldeffect` 24、`incrementgamestat` 22、
`waitfieldeffect` 21、`pokemart` 20、`case` 20、`waitbuttonpress` 19、
`buffernumberstring` 16、`bufferitemname` 11、`bufferstdstring` 9、`bufferboxname` 7。
（交接里给的是更高的一版计数，`verify_script_coverage.py` 的口径以本表为准。）

轮后剩 **178** 条非 runnable，最挡路的是 `special`（126，未实现的 special 名字）、
`specialvar`（90）、`multichoice`（44）、`case`（20）、`goto_if_lt`（13）、
`givemon`（10）。

## 二、字符串缓冲族（`gStringVar1..3`）

原作：`src/scrcmd.c:1588-1596` 的 `sScriptStringVars[]`（`STR_VAR_1..3` → 槽位
0/1/2，宏 `stringvar` 在 `asm/macros/event.inc:1024-1036` 做的就是这个换算），
七个 `buffer*` 命令各自取数：`bufferspeciesname`（`gSpeciesNames`）、
`buffernumberstring`（`ConvertIntToDecimalStringN(..., STR_CONV_MODE_LEFT_ALIGN,
CountDigits(v))`）、`bufferitemname`（`CopyItemName`）、`bufferpartymonnick`
（`MON_DATA_NICKNAME` + `StringGet_Nickname`）、`bufferleadmonspeciesname`、
`bufferboxname`、`bufferstdstring`（`gStdStringPtrs[index]`）。
打印侧在 `src/text.c` 展开 `{STR_VAR_n}`。

端口的接法：

- `script_strings: [String; 3]`（**不进存档**：原作里它们是 EWRAM 暂存）。
- 七个命令各自从端口已有的表取：`SPECIES_*` → `pokedex.species_names()` 的下标、
  `ITEM_*` → `items`（`display_name` = `CopyItemName` 的那个名字）、`MOVE_*` → 招式表、
  队伍昵称 → `Mon::display_name()`、箱子名 → PC 箱、数字串 → 十进制、
  `STDSTRING_*` → 新表（下条）。第二个参数常量与 var 都收。
- **`assets/std_strings.json`**（`scripts/extract_std_strings.py`）：`gStdStringPtrs`
  的 **29** 条（`src/script_menu.c:574-605`），id 取 `include/constants/menu.h`；
  文本在 **`src/strings.c` 的 C 源码里**（"BOULDERBADGE"、"BERRY POUCH"…），
  不在 `data/**/*.inc` 语料里——这是语料通道至今的缺口，本表单独补上。
- **`expand_text`**：脚本 `msgbox`/`message`/`giveitem_msg` 的文本统一过一遍
  `{STR_VAR_n}` + `{PLAYER}`/`{RIVAL}` 替换（语料 M565 起就逐字节留着占位符）。

## 三、`waitbuttonpress`

`ScriptWait::Button`：等**一次按下**。端口每帧从输入取一个边沿
（`frame_button_pressed`，A/B/START）；**关掉对话框的那一按算花掉**——脚本在同一帧
走到 `waitbuttonpress` 时不会顺手被它满足（原作的按键等待同样是边沿驱动的）。

## 四、`pokemart`

`pokemart <label>` 的 label 就是物品表的标签（`…_Items::` 后面一串
`.2byte ITEM_*`，转换器早就抽进 `events.marts` 了——柜台手写路径一直用它）。
执行器开同一个 `ShopMenu`，`ScriptWait::Shop` 让脚本等商店关掉再往下走；
表缺失或为空时**整体停下**（不半开一个空商店）。买、卖、找零、收据全部沿用既有 UI。

## 五、`incrementgamestat` / `getgamestat`

- `scripts/extract_game_stats.py` → `assets/game_stats.json`：
  `include/constants/game_stat.h` 的 **52** 个 `GAME_STAT_*`，id 即下标
  （`GetGameStat`/`SetGameStat` 就是按它索引 `gSaveBlock2Ptr->gameStats`）。
- `firered-data::game_stats::GameStats`：计数数组 + 名字查询 + 存档视图；
  `increment` 照原作的 999999 封顶。
- 存档 `SaveState.game_stats` 存非零计数（名字+数值）；**旧存档的
  `ledges_hopped` 在读档时并进 `GAME_STAT_JUMPED_DOWN_LEDGES`**（那正是原作的
  id 43），字段保留只读兼容。
- `getgamestat VAR_X, GAME_STAT_Y` 一并接上。

## 六、秘传技字段效果族（尽力而为）

| 命令 | 端口实现 |
|---|---|
| `checkpartymove MOVE_X` | 真做：`VAR_RESULT` = 会这招的队伍槽位，没人会就是 `PARTY_SIZE`（`PARTY_SIZE` 也补进 `token_value`）；`VAR_0x8004` = 该成员的物种编号 |
| `setfieldeffectargument N, V` | 真做：进 `field_effect_args`（原作的 `gFieldEffectArguments`） |
| `dofieldeffect FLDEFF_X` | **只认三种障碍效果**：`FLDEFF_USE_CUT_ON_TREE` / `_ROCK_SMASH` / `_STRENGTH`——它们各自的脚本（`data/scripts/field_moves.inc`）跟上 `applymovement` + `removeobject`，端口照跑（砍树/碎岩/推石在端口本来就走这套）；**其余一律整体停下**（SURF / WATERFALL / DIVE / FLASH … 这些字段状态端口只有按键路径，假装做过就等于半执行） |
| `waitfieldeffect` | 空转（端口没有特效实体；只有上面三种效果会走到这里） |

这一族本身只解 2 条脚本（`EventScript_CutTree`、`EventScript_StrengthBoulder`），
但 `checkpartymove`/`setfieldeffectargument` 是它们的前置，做掉才算完整。
顺带让 `addobject`/`removeobject` 认 `VAR_LAST_TALKED`（HM 脚本用它指定对象，
`EventScript_CutTreeDown` 就是 `removeobject VAR_LAST_TALKED`）。

## 七、测试（app 1001、data 264）

| 测试 | 断言 |
|---|---|
| `the_string_buffers_fill_from_their_own_tables`（app，新） | 物种（常量与 var 两种写法）、道具、数字串、队伍昵称、`STDSTRING_*`（名字与数字两种写法）各一条；`expand_text` 把四个占位符一起替换（含 `{PLAYER}`） |
| `a_badge_guard_prints_the_badges_name`（app，新） | Route 22 北闸门的徽章守卫脚本被接管：`bufferstdstring` 的 "BOULDERBADGE" 真的上了屏 |
| `waitbuttonpress_holds_the_script_until_a_press`（app，新） | 脚本停在 `ScriptWait::Button`；干等 60 帧不动；按一下才继续（`VAR_MAP_SCENE_ROUTE23` 才落 1） |
| `a_script_pokemart_opens_its_own_list`（app，新） | 百货 2F 柜台脚本开的是它自己那张表（GREAT_BALL/SUPER_POTION…），买一件扣钱入包，关掉商店后脚本自己说"Please come again" |
| `game_stats_count_and_ride_the_save`（app，新） | 计数加三次、进存档、读回来还在；`ledges_hopped` 并进 43 号计数；无关计数不动 |
| `the_field_effect_commands_report_what_the_port_can_do`（app，新） | 用原作砍树脚本本身驱动：`checkpartymove` 给出槽位 1 与物种；没人会时报 `PARTY_SIZE`；`setfieldeffectargument` 进槽位；三种障碍效果跑，SURF/FLASH 停下 |
| `game_stats::tests::*`（data，2 条新） | 表就是 `game_stat.h` 的编号；计数/存档往返/未知名字读 0 |
| `std_strings::tests::*`（data，1 条新） | 29 条、按 id 与名字都能取 |
| `an_unsupported_command_removes_the_script_from_the_runnable_set`（data，改写） | "仍不支持"的例子从 `dofieldeffect` 换成 `multichoice`（下一刀），并逐条断言本轮新支持的命令 |

## 八、电池

见 `battery.log`（三电池 + 两个审计脚本的原始输出）与
`content_report.json` / `playthrough_report.json` / `visual_report.json`。

## 九、仍未做

- **`multichoice`（79 条挡路，含整个 Pokémon Center 护士族）、`givemon`、`case`**
  ——计划里的下一刀。
- `special`/`specialvar` 的**未实现名字**仍是最大的一族（126/90 条脚本）；
  端口只认 5 个名字，其余让整条脚本停下（不半执行）。
- 其余长尾：`goto_if_lt`（13）、`getpartysize`（9）、`removeitem`（9）、
  `additem`（8）、`setmetatile`（8）、`checkcoins`（7）、
  `hidemonpic`/`showmonic`（各 6）等。
- 秘传技字段效果只映射了三种障碍；SURF/WATERFALL/DIVE/FLASH 等脚本仍停下。
- 字符串缓冲不进存档（原作是暂存，一致）；`bufferstring`（字面文本标签）没做。
- 语料仍缺 `src/**/*.c` 里的其它系统串（本轮只补了 `gStdStringPtrs` 那 29 条）。

## 主代理复跑（推送前）

三份报告由主代理在**推送前 HEAD `75f4946`** 上重跑并覆盖（`engine_commit` 现即该
提交）：content **21/21**、playthrough **m01–m05**、visual **19 场景**（18×0px +
`summary_flip` 26px）+ **校准 3/3**；另跑 `cargo test -p firered-app` **1001 通过 /
0 失败**、`-p firered-data` **264 通过**、`verify_script_coverage.py`
**1080 runnable / 85 命令 / 0 problems + 注错 3/3**、`verify_story_text.py`
**192 行两相位 0 diff**。
