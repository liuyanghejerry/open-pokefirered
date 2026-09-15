# M565 — 批量文本通道 + 线性脚本执行器（对象脚本）

`docs/FIDELITY_AUDIT.md` §3.5 记的头号结构缺口是"没有脚本解释器：67 个手写标签
vs 资产里 1611 个"。这轮开出两条新通道：**全部台词**（逐字节）和**能整条跑完的
对象脚本**（只有闭包里每条命令都支持才接管，绝不半执行）。

## 一、数字（`scripts/verify_script_coverage.py` 实跑）

| 指标 | 数字 |
|---|---|
| 带脚本的对象事件 | **1250**（decomp `data/maps/*/map.json` 里 script 非空非 `0x0`） |
| 编译进表的对象脚本 | **1246**（这些 label 在 `scripts.inc` 里找得到） |
| **runnable**（闭包内命令全支持） | **754** |
| 支持的命令 | **61** 个 |
| 语料里的文本标签 | 抽出 **5801** 条（其中可打印 **4401**、盲文 39） |
| runnable 脚本引用到的文本标签 | **688** |
| runnable 且已被端口手写行为覆盖 | **19** |
| `story_text` 192 行能被语料逐字节重现 | **192**（0 diff） |
| `verify_script_coverage.py --calibrate` | **3/3** |

挡路最多的是 `trainerbattle_rematch`（208 条脚本）、秘传技字段效果
（`setfieldeffectargument`/`checkpartymove`/`dofieldeffect` 各 ~200）、
`bufferpartymonnick`（147）、`famechecker`（80）、`switch`/`case`（77）、
`multichoice`（40）——这些族**都还没支持**，所以那些对象照旧走手写那一句。

## 二、A：批量文本通道

- `scripts/extract_texts.py` → `assets/text/lines.json`：扫
  `data/maps/*/text.inc`（290）+ `data/text/*.inc`（27）+ `data/scripts/*.inc`
  （39，少数脚本文件自带台词，如 `Text_TakeSeatStartBattle`）共 **356** 个文件，
  把 `Label::` 后面的 `.string` 片段**逐字节**拼接存下：`\n`/`\l`/`\p` 控制码、
  `{PLAYER}`/`{RIVAL}`/`{STR_VAR_n}`/`{PKMN}` 占位符、`$` 终止符都在；39 条
  `.braille` 单独一张表（它们是盲文码，不是可打印文本）；`help_system.inc:980-986`
  的 `.if REVISION < 1 / .else` 取 `.else`（本端口对着的是 rev1 ROM）。有命令没有
  文本的 label 被丢掉（扫 `data/scripts/*.inc` 时会有很多这种）。
- `firered-data::text_lines`：`get(label)`（逐字节、带 `$`）、`line(label)`
  （去掉 `$`，与 `story_text::Branch::line` 同一约定）、`braille(label)`、
  `len()`/`braille_len()`；`include_str!` 进二进制，`OnceLock` 建索引。
- **手写表继续生效**：`verify_story_text.py` 加第二相位——192 行逐条去语料取回并
  逐字节比对（0 diff，注入故障仍 3/3）；`text_lines` 里也有一条同样的测试。

## 三、B：线性脚本执行器

### 抽取（`scripts/extract_object_scripts.py` → `assets/scripts/objects.json`）

- 把每个 `Label::` 拆成语句「命令 + 参数 token」：`msgbox X, MSGBOX_YESNO`、
  `goto_if_eq VAR, VAL, Label`、`applymovement LOCALID_X, Movement_Y` …参数原样
  保留（label / `VAR_*` / `FLAG_*` / 文本 label / `LOCALID_*`），图内 `.macro`
  就地展开。
- **可达闭包**：从对象自己的 label 出发跟着 `call`/`goto`/`goto_if_*`/`call_if_*`
  收集；闭包里**每条命令**都在支持集里才标 `runnable`。`special`/`specialvar`
  只认端口真实现过的三个（`Script_FacePlayer`、`Script_ClearHeldMovement`、
  `QuestLog_CutRecording`）。
- **`goto_if_questlog` 算支持但恒不跳**：它是 Quest Log 的守卫，而 Quest Log 是
  GBA 蓝宝石那套（`src/quest_log.c`），火红没有——抽取器与运行时注释都写了。

### 运行时（`game.rs`）

- `ScriptRun { label, owner, frames: Vec<(label, 语句号)>, wait, delay }` +
  `ScriptWait { None, Box, Battle(tid), Movement, Cue }`；ROM 一帧一条命令
  （`RunScriptCommand`），端口一帧最多 4 条，**起始帧一直跑到第一个等待**（这样
  一次 A 按键当帧就出框，和端口其它对话者手感一致）。
- 语句语义：`lock/release`（运行期间锁输入，见下）、`faceplayer`、
  `msgbox`/`message`（`MSGBOX_YESNO` 走真实选项框，答案落 `VAR_RESULT`）、
  `goto/call/return/end`、`goto_if_*、call_if_*`、`setvar/addvar/subvar/copyvar`、
  `setflag/clearflag/checkflag`、`applymovement`（`LOCALID_*`、`VAR_LAST_TALKED`
  与 `LOCALID_PLAYER` 都认）`/waitmovement`、`delay(/delayvar)`、
  `playse/waitse/playfanfare/waitfanfare/playmoncry/waitmoncry/playbgm`、
  `giveitem(_msg)/finditem/checkitemspace`、`random`、
  `trainerbattle_single/double/no_intro`（真的开战，战斗结束脚本继续）、
  `special/specialvar`（那三个）、`fadeout/fadescreen/waitstate`（近似）。
- 常量解析：`TRUE/FALSE/YES/NO`、`DIR_SOUTH/NORTH/WEST/EAST` = 1/2/3/4
  （与端口的 `VAR_FACING` 一致）。
- `has_flag` 认三种写法：旗标原样、`FLAG_DEFEATED_X` → `defeated_trainers`
  （`LEADER_X` / `ELITE_FOUR_X` / `CHAMPION_X` 后缀匹配）、`FLAG_X` → 端口的小写
  旗标 `x`（`FLAG_GOT_BICYCLE` → `got_bicycle`）。
- **接管点**：NPC 与告示牌分支里，手写链之后、单句回退之前——`say_branch_line`
  与所有专门处理器照旧优先（所以既有 1176 条测试的行为不变），只有 `runnable`
  的脚本才接管。运行期间 A 不再开新交互、玩家不能走完（`lock`/`lockall`）。
- 调试状态多一个 `script` 字段（正在跑的 label）；`assets/golden/*.jsonl` 按新
  状态重放。

## 四、测试（app 931、data 255）

| 测试 | 断言 |
|---|---|
| `an_object_script_runs_its_calls`（app） | 小男孩的脚本 `call …DoNidoranCry`（里面又 `call EventScript_RestorePrevTextColor`）整条跑完 |
| `a_trainerbattle_statement_fights_then_walks_on`（app） | `trainerbattle_single` 开战（BEAUTY_BRIDGET）→ 打完继续跑下一句 |
| `an_unsupported_command_falls_back_whole`（app） | 胖男人的脚本里有 `famechecker`：`script_run` 仍是 None、手写那句照旧（**整条回退**） |
| `gym_guides_switch_lines_after_the_badge`（app，改写） | 向导的 YES/NO 先答；`FLAG_DEFEATED_BROCK` → 端口的 `defeated_trainers`，两段话都出自剧本；Cerulean 向导本来没有选项框 |
| `flag_and_var_driven_npcs_change_their_lines`（app，改写） | 常磐市女士的分支原作看 `VAR_MAP_SCENE_VIRIDIAN_CITY_OLD_MAN`（补上这个 var）；自行车店少年两态 |
| `icefall_cave_and_lorelei_house` / `var_facing_selects_the_counter_line`（app，沿用） | 长脚本与 `VAR_FACING` 分支照旧出话 |
| `text_lines::*`（data，3 条） | 逐字节（控制码/占位符/`$`）、盲文分表、**192 行手写表与语料一致** |
| `object_scripts::*`（data，4 条） | 表规模与 runnable 占比、plain talker 编译结果、`trainerbattle_rematch` 让整条出局、`call` 目标被收进同一条脚本 |

## 五、电池（全部按新代码跑）

```text
python3 scripts/content_regression.py --output /tmp/m565-content → 17/17
  （新增 `pewter-nidoran-call`：执行器接管小男孩的脚本、`call` 的第二句也出来、
  跑完；`bike-shop-flag-branch`：`set_flag got_bicycle` 后执行器走
  `goto_if_set FLAG_GOT_BICYCLE` 的分支）
python3 scripts/playthrough_frlg.py --output /tmp/m565-play      → m01–m05
python3 scripts/visual_oracle.py --output /tmp/m565-vo           → 19 场景 + 校准 3/3
python3 scripts/verify_script_coverage.py                        → 覆盖数字，0 problems
python3 scripts/verify_script_coverage.py --calibrate            → 3/3
python3 scripts/verify_story_text.py                             → 192 行两层都 0 diff
```

报告抄在 `docs/regression-m565/{content,playthrough,visual}_report.json`。
落盘后再在**最终提交 `a49547f`** 上把三个电池与两个审计脚本各复跑一遍
（`engine_commit` 字段就是该提交），数字与上表逐项一致：content 17/17、
playthrough m01–m05、visual 19 场景（18×0px + `summary_flip` 26px）+ 校准 3/3、
`verify_script_coverage.py` 0 problems + 注错 3/3、`verify_story_text.py` 192 行
两层 0 diff。

## 六、仍未做 / 有差的地方（如实说明）

- **不支持的族照旧回退**：`trainerbattle_rematch`(208)/秘传技字段效果
  (`setfieldeffectargument`/`checkpartymove`/`dofieldeffect` ~200)/`bufferpartymonnick`
  (147)/`famechecker`(80)/`switch`+`case`(77)/`multichoice`(40) ——这些脚本里的对象
  仍然只出手写那一条（端口宁可不接管）。
- **`special` 只认三个**：端口自己实现的 `Script_FacePlayer`、
  `Script_ClearHeldMovement`、`QuestLog_CutRecording`；其余（`ChoosePartyMon`、
  `BufferMoveDeleterNicknameAndMove`、`Script_GetNumFansOfPlayerInTrainerFanClub`
  等）会让整条出局，虽然端口内部有等价逻辑（那是手写分支的活）。
- **`waitse`/`waitfanfare`/`waitmoncry` 用固定 24 帧**近似（原作等音效真的放完）；
  `fadeout/fadescreen/waitstate` 是 no-op（端口的过场用 `Cutscene` 那套）。
- **`random` 用端口自己的 RNG**（同一颗 `EncounterRng`，取值区间照宏的
  lower/upper）——与 ROM 的 `Random()` 序列不同。
- **`flag` 映射是启发式**：`FLAG_X` → 小写 `x`；没对上的旗标一律读作未置位
  （例如 `FLAG_TALKED_TO_LORELEI_AFTER_WAREHOUSE` 这类端口没建模的），所以少数
  分支会比原作"少走一步"。
- **`checkflag` 写 `VAR_RESULT`**（原作是设置比较结果），端口没有独立的比较寄存器。
- **`goto_if_questlog` 恒不跳**（火红无 Quest Log）——写进脚本注释与本文件。
- **`msgbox …, MSGBOX_AUTOCLOSE`/`MSGBOX_SIGN` 等样式**只区分 YES/NO 与普通框，
  其余样式不改变行为。
