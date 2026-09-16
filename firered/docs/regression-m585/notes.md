# M585 — 执行器语义照原作（帧语义 + 声音等待）+ 两处注释勘误

审阅者逐条核对实现后查实两条**执行器语义偏差**，这轮改掉；另有两处注释漂移顺手修正。
抽取器与资产一个字没动，所以**覆盖数字不变**：对象脚本 1215/1250 runnable、
127 命令 / 53 个 special 名字、可引台词 1443、触发器表 458/491。

## 一、帧语义：一帧跑到"该等的地方"才停

**偏差**：端口每帧最多执行 4 条语句（`SCRIPT_CMDS_PER_FRAME`，起始帧另有
`SCRIPT_START_CMDS = 32`）。原作不是这样——`ScriptContext_RunScript`
（`src/script.c:82`）一帧内不停调用 `RunScriptCommand`，直到某条指令报告"我要等"
（`msgbox`/`waitmovement`/`delay`/`waitse`…）才交还。

**改法**：删掉两个配额，换成唯一的 `SCRIPT_SANITY_CMDS = 256`——**这是端口自保，
不是游戏规则**：它只防止一条畸形语句表把一帧卡死（真出现说明抽取器有 bug，
运行下一帧继续）；注释里写清这一点。`start_object_script` 与每帧的
`tick_script_run` 都走同一个"跑到 waiting 为止"的循环。

**为什么这重要**：以前 4 条/帧等于给**所有**过场偷偷加了节拍——一条
`setvar`+`setflag`+`goto_if_*` 的链条会被摊成好几帧。现在节奏一律由脚本自己的
显式等待决定，和原作一致。

**顺带检查**：改完既有测试只红 2 条（见 §四），没有出现"过场变快/变慢"的其他
迹象——即没有暴露出"端口缺某个等待"的情况（这是审阅者提醒要按原作核对的那类）。

## 二、声音等待：等实际时长，不是固定 24 帧

**偏差**：`waitse`/`waitfanfare`/`waitmoncry` 一律等 `SCRIPT_CUE_FRAMES = 24` 帧。

**原作**：
- `waitse` → `WaitForSoundEffectFinish` = `IsSEPlaying()`（`src/scrcmd.c:889-901`，
  `IsSEPlaying` 在 `src/sound.c:612-619`：SE1/SE2 上还有 track 就继续等）；
- `waitfanfare` → `IsFanfareTaskInactive()`（`src/scrcmd.c:909-918`）；
- `waitmoncry` → `IsCryFinished()`（`src/scrcmd.c:2097-2101`）。

**改法**：`crates/firered-app/src/sfx.rs` 的每个播放槽记住它是被什么占的
（`PlayerSlot::source`，M585 新增），并给三个谓词：
`se_busy_until()`（SE 类来源的槽还在响）、`fanfare_busy_until()`、
`cry_busy_until()`（叫声自己的 `cry_free_at`）。没有音在响时返回 `None`——
与原文一样，`wait*` 就不等。

**时长来源**（都是资产自带，**不依赖 `audio` feature**）：
| 声音 | 来源 | 例子 |
|---|---|---|
| SE | gSongTable 条目的 `frames`（m4a 序列长度 = 播放器忙的时长，正是 `IsSEPlaying` 读的那把钟） | `SE_LEDGE` = 11 帧 |
| fanfare | `sFanfares` 自己的帧数（`assets/sfx/fanfares`） | `MUS_LEVEL_UP` 用它 |
| 叫声 | `assets/cries/index.json` 的渲染**秒数** × 60（该文件的 `frames` 是采样数，不是 60fps 帧） | `PIDGEY` 按它自己的秒数 |

**近似点（清单）**：SE 的"序列长度"与渲染 WAV 的秒数会差一两个帧（`SE_LEDGE`：
11 帧 vs 0.217 s ≈ 13 帧，差在渲染的 release 尾巴上）。端口取**序列长度**，因为
那是播放器（= `IsSEPlaying`）自己的时钟；测试同时比对了渲染秒数，差 ≤3 帧。
**没有时长数据的只剩**：没有渲染条目的叫声（`cry_of_id` 落空）→ 退 60 帧
（`DEFAULT_CRY_FRAMES`，注释写明）。

## 三、两处注释勘误

1. **`goto_if_questlog` 的理由写错了**。原注释说"火红没有 Quest Log，所以恒不跳"。
   原作宏（`asm/macros/event.inc:1837-1842`）是
   `special GetQuestLogState` + `compare VAR_RESULT, 2` + `goto_if_eq DEST`——
   它跳的条件是**正在回放 Quest Log**（`QL_PLAYBACK_STATE_RUNNING`，
   `src/quest_log.c:291-294` 回的 `gQuestLogState`）。端口不录制/回放 Quest Log，
   所以那个状态永远不是 2 —— **正常游玩下不跳与原作一致**。game.rs 与
   `firered-data/src/object_scripts.rs` 的模块文档都按这个真理由重写。
2. **HIDDEN_POWER 的注释漂移**：`battle.rs` 的测试文档还写着"fixed 60 power;
   IV derivation not modelled"，而实现早在 M569 就按个体值算（威力 30..70 + 属性由
   IV 位决定，`Cmd_hiddenpowercalc`），并有 `hidden_power_uses_the_attackers_ivs`
   盯着。`battle.rs`（app）与 `firered-data/src/battle.rs` 的 `MoveEffect::HiddenPower`
   文档都改成按 IV 派生。

## 四、被打红并按原作改写的既有断言（关键验证清单）

改动只红 **2** 条，其中 1 条是**实现**问题、1 条是**断言**问题：

| 测试 | 现象 | 处理 |
|---|---|---|
| `get_battle_outcome_reports_the_three_answers` | `waitmoncry` 等出 **12180 帧**，`dowildbattle` 迟迟不开 | **实现 bug**：`assets/cries/index.json` 的 `frames` 是**采样数**（Bulbasaur 8184），不是 60fps 帧。按 `seconds() × 60` 取整修正；断言一个字没改 |
| `waitbuttonpress_holds_the_script_until_a_press` | 关框后 30 帧不再停在 `wait: Button` | **按原作改写**：该脚本是 `playfanfare MUS_LEVEL_UP` + `waitfanfare` + `waitbuttonpress`（`Route23_EventScript_RecognizeBoulderBadge`），扇子等待现在等**音乐本身的长度**，旧的"关框后固定 30 帧必到按钮等待"是端口 24 帧近似下的巧合。改写成"把脚本泵到按钮等待（有上限）→ 空闲 60 帧不前进 → 按一下才前进"，仍然断言 `waitbuttonpress` 的按键边沿语义，**没有放宽** |

其余 1057 条既有断言一条没动（含所有过场/电池场景的节奏断言）——说明**端口没有
别的地方依赖 4 条/帧或 24 帧这两个近似**。

## 五、新增测试（+2）

1. `a_script_runs_until_it_waits_not_a_few_commands_a_frame`：硬币柜台脚本
   （`CeladonCity_GameCorner_EventScript_CoinsClerk`）答完列表后，`copyvar`×2 +
   四条 `goto_if_eq` + 整个 `Buy50Coins`（checkcoins/goto_if_ge/checkmoney/
   goto_if_eq/addcoins/removemoney/goto）+ `BoughtCoins` 的三条瞬间命令
   （共 18 条）**在同一帧**跑完，收据框当帧立起、代币与钱当帧变（旧配额下要 5 帧以上）。
2. `sound_waits_last_the_sounds_own_length`：`SE_LEDGE` 的 `waitse` = 它自己的
   序列长度 11 帧（并比对渲染 0.217 s ≈ 13 帧，差 ≤3 帧）；`PIDGEY` 的
   `waitmoncry` = 它渲染秒数 × 60 取整。

## 六、数字

| 指标 | M584 | M585 |
|---|---|---|
| 测试 | app 1057 + data 270 = 1327 | app **1059** + data 270 = **1329** |
| 对象脚本 runnable | 1215/1250 | 1215/1250（不变，抽取器未动） |
| 命令 / special 名字 | 127 / 53 | 127 / 53（不变） |
| 触发器表 | 458/491 | 458/491（不变） |
| 内容回归 | 23/23 | **23/23** |
| visual oracle | 21 场景 | 21 场景（**18×0px** + `summary_flip` 26px + `battle_move_anim` 223px + `battle_move_anim_growl` 371px，后两者本来就是 needs_review） |

## 七、电池（M585，报告在 `docs/regression-m585/`）

三电池都先 `rm -rf` 输出目录再跑（`HEAD = 35f9ccf`），明细见 `battery.log`：

| 电池 | 结果 |
|---|---|
| `content_regression.py` | **23/23 pass** |
| `playthrough_frlg.py` | **pass**，reached `m01`–`m05` |
| `visual_oracle.py` | **21 场景**：**18 个 0px** + `summary_flip` 26px（0.0677%，带排除带）+ `battle_move_anim` **223px**（0.58%，needs_review）+ `battle_move_anim_growl` **371px**（0.97%，needs_review）；ROM 侧 setup 稳定 diff 0px、**校准 3/3** |
| `verify_script_coverage.py` | object scripts **1250/1250/1215（127 commands）**；trigger scripts **491/491/458（塔 6/8）**；可引台词 1443；0 problems（**与 M584 完全一致**：这轮没动抽取器与资产） |
| `verify_script_coverage.py --calibrate` | **3/3** |
| `verify_story_text.py` | 192 行 0 diff（两层） |
| `extract_object_scripts.py --check` | up to date |
| `verify_pokemon_data.py` / `verify_trainers_data.py` | 0 diffs / 0 diffs |

归档文件：`battery.log`、`content_report.json`、`playthrough_report.json`、
`visual_report.json`、本 `notes.md`。

## 主代理响应审阅：oracle 严格验收模式（本轮同批）

审阅者指出"视觉工具即使输出 `needs_review`，只要校准通过仍返回成功退出码"。已修
（`scripts/visual_oracle.py`）：

- 新增 `--strict`：**任一场景 verdict 不是 `pass` 就以非零码退出**（默认行为不变，
  只查校准）。全量严格跑一次：`strict exit=1`、`needs_review` =
  `['battle_move_anim', 'battle_move_anim_growl']`（223px / 371px，都没有排除带），
  其余 19 场景 pass。报告归档 `visual_report_strict.json`。
- 每条比较新增 `diff_pixels_no_exclude` / `diff_pct_no_exclude`（**原始差异**），与
  既有的"去带后门禁值 `diff_pixels`"、"排除带挡掉的量 `excluded_diff_pixels`"、
  相位帧 `phase_frame` 并列——三类数字分开记，谁也盖不住谁。

**顺带核了一条审阅数据**：审阅者称"去掉翻页场景的排除区域后，最差帧实际是 380px"。
本轮实测（HEAD，40 帧全放）：`summary_flip` 的**原始**最差帧是 **26px（frame 9）**，
排除带当前**一个像素都没挡**（`excluded_diff_pixels: 0`）；帧 10/11 各 1px，其余 0。
380px 那个数字来自更早的版本（M541 notes 记的 f11），此后已被修掉——这条意见的
**结论已过期**，但"分开记账 + 严格退出码"两条要求本轮照做。

## 审阅意见逐条核实（主代理，2026-09-16）

审阅者给了四条具体意见。对着**当前 HEAD** 逐条核过，结论如下（**已过期的两条也
留证据**，免得下一轮再查一遍）：

| 审阅意见 | 核实结果 |
|---|---|
| ① "标为 `runnable` 却缺调用目标（例：希鲁夫 9F 疗伤女士的 `EventScript_OutOfCenterPartyHeal` 没进表）" | **已过期**（M566 修过）。该标签现在**在表里**（作为可达帧，`stmts` 里 6 条语句完整），`SilphCo_9F_EventScript_HealWoman` 标 runnable 是**正确**的；抽取器当前 `out_of_table_calls = 0`。 |
| ② "每帧最多 4 条 / 声音固定等 24 帧" | **成立**，本轮已改（见上一节）：帧语义照 `ScriptContext_RunScript` 跑到该等的地方，声音等待等实际长度。 |
| ③ "`goto_if_questlog` 的注释说火红没有 Quest Log" | **半成立**：行为（不跳）与原作一致，但**理由写错了**，本轮改成"端口不录制/回放 Quest Log"。 |
| ④ "双打回合末先扣中毒再回剩饭、0 血也能被回" | **已过期**。M569 起两张表把 `ITEMS1`（剩饭）排在 `POISON` 之前，且 `ent_leftovers` 有 `hp >= maxHp` 守卫、`ent_battler_chain` 开头有 `alive()` 守卫——审阅者描述的那个场景（5 HP 中毒 + 剩饭 → 0 再回 10）在当前代码里**发生不了**。 |
| ⑤ "HIDDEN_POWER 仍固定 60" | **已过期**（M569 改成按个体值，测试 `hidden_power_uses_the_attackers_ivs` 在案）；只剩一处**注释漂移**，本轮修掉。 |
| ⑥ "oracle 输出 `needs_review` 仍退 0；原始/去带/相位三类数字要分开记" | **成立**，本轮已加 `--strict` 与 `diff_pixels_no_exclude`/`diff_pct_no_exclude`（见上一节）。 |
| ⑦ "去掉翻页场景排除带后最差帧是 380px" | **已过期**：当前实测原始最差帧是 `summary_flip` frame 9 的 **26px**，排除带一个像素都没挡；380px 是 M541 时代的数字。 |

**顺着 ④ 追究，反而挖出两个真 bug（本轮已修）**：原作
`HandleWishPerishSongOnTurnEnd`（`src/battle_util.c:1087-1092`）用
`gAbsentBattlerFlags` 跳过倒下的参战者，而端口的 `ent_perish`（单打与双打）
**没有这道守卫**——已经倒下的宝可梦还会继续倒数，归零时再喊一次
"fainted from the PERISH SONG!"（单打还会多吐一次 `Faint` + `AutoSwitchBackup`，
即**二次换人**）。两条撤销即红测试：
`double_battle::tests569::a_fainted_mon_does_not_tick_its_perish_counter`、
`battle::tests569errata::a_mon_that_is_already_down_does_not_faint_again`。
（同一轮里我一度给双打链加了重复的 `hp == 0` 守卫，核出 `ent_battler_chain` 本来
就有 `alive()` 守卫后撤掉，只留下测试；该测试撤掉链级守卫即红，已实测。）

## 主代理复跑（推送前，含本轮的反向核查修复）

- `cargo test -p firered-app` **1062 通过 / 0 失败**、`-p firered-data` **270 通过**。
- 三电池在**含本轮全部改动**的树上重跑：content **23/23**、playthrough **m01–m05**、
  visual **21 场景**（18×0px + `battle_move_anim` 223px + `battle_move_anim_growl`
  371px + `summary_flip` 26px）+ 校准 3/3（`visual_report.json` 是 `--strict` 那次
  的原始报告，`strict_ok: false` 即上表两条 needs_review）。
- 覆盖数不变：对象脚本 1215/1250、127 命令 / 53 special 名字、触发器 458/491。
