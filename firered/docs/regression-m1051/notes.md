# M1051 —— 两处战斗长尾：PROTECT 的挡招通道与台词 + 红 X 精灵的寿命与位置

日期：2026-10-01。仓库 HEAD `2c400d5d`（M1049 + M1050 之后，父代理未提交的工作树）。
作业单：`.kimi-code/m1051-workorder.md`（条目 A/B 与门控），规格
`.kimi-code/m1051-spec.md` §3/§4（其中 §3 的"是否放动画"与 §4 的"寿命口径"都按作业单修正）。
原作仓库：`/Users/liuyanghe02/develop/pokefirered`（只读）。

**状态：A、B 两条都做完。** 改动三个文件：`crates/firered-app/src/battle.rs`、
`crates/firered-app/src/move_anim.rs`，以及 `scripts/move_animation_differential.py`
（Python 侧的招式动画模型要跟着 B 的红 X 一起改，否则四层自检的**第 1 层**会红，
见 §2.7）。单测 app 1533 → **1535**（+2 新，2 支既有重写）、data 322 不动。
红 X 的 sweep 总差 **77 326 → 51 px**（`--align 1`），端口 ROCK TOMB 总帧数 162 → **173**
（= 真机 173）。

---

## 1. 条目 A：PROTECT 挡招

### 1.1 原作依据（逐行）

| 行 | 内容 |
|---|---|
| `src/battle_script_commands.c:42` | `DEFENDER_IS_PROTECTED = gProtectStructs[gBattlerTarget].protected && (flags & FLAG_PROTECT_AFFECTED)` |
| `:896-906` | `Cmd_attackcanceler` 的盾分支：`CancelMultiTurnMoves` → `gMoveResultFlags |= MOVE_RESULT_MISSED` → `gBattleCommunication[MISS_TYPE] = B_MSG_PROTECTED` → **`gBattlescriptCurrInstr++`**（只跳过这一条） |
| `:943-956` | `JumpIfMoveAffectedByProtect`：同样设 MISSED + `JumpIfMoveFailed(7, move)` + MISS_TYPE |
| `:913-928` | `JumpIfMoveFailed`：`MOVE_RESULT_NO_EFFECT`（`include/constants/battle.h:203` = `MISSED｜DOESNT_AFFECT_FOE｜FAILED`）时跳到 `gBattlescriptCurrInstr + 1` 指的**失败地址**；否则走 `curr+7` |
| `:1031` | `Cmd_accuracycheck` 在算命中**之前** `if (JumpIfMoveAffectedByProtect(move)) return;`（不掷 RNG） |
| `:1937-1939` | `Cmd_resultmessage`：`MOVE_RESULT_MISSED` 时 `stringId = gMissStringIds[MISS_TYPE]` |
| `src/battle_message.c:66` | `sText_PkmnProtectedItself = "{B_DEF_NAME_WITH_PREFIX}\nprotected itself!"`（`:65` 才是 `sText_AttackMissed`） |
| `src/battle_message.c:894-901` | `gMissStringIds[]`（`B_MSG_PROTECTED` → `STRINGID_PKMNPROTECTEDITSELF`） |
| `data/battle_scripts_1.s:248-272` | `BattleScript_HitFromAtkString`：`attackstring` → `ppreduce` → critcalc…adjustnormaldamage → `attackanimation` … → `resultmessage` |

⇒ 结论（与作业单一致的部分）：**PP 照扣**、**不掷命中**、结果文字走
`sText_PkmnProtectedItself`（不是 "attack missed!"）、名字是 `{B_DEF_NAME_WITH_PREFIX}`
（对手侧带 "Wild "/"Foe "，己方不带）。

**与作业单不一致的一处（见 §4.1）**：盾把招式挡下时**招式动画到底放不放**。
`JumpIfMoveAffectedByProtect` 先设 `MOVE_RESULT_MISSED`，而 MISSED 是
`MOVE_RESULT_NO_EFFECT` 的一位（`include/constants/battle.h:203`），所以 `JumpIfMoveFailed`
取的是**失败地址**（标准伤害招 = `BattleScript_PrintMoveMissed`，`data/battle_scripts_1.s:276-285`：
`attackstring` → `ppreduce` → `pause 32` → `effectivenesssound` → `resultmessage`，
**没有 `attackanimation`**）。作业单 §1 的"动画照放"来自 `Cmd_attackanimation` 的
`!MOVE_RESULT_NO_EFFECT` 判断，但那句只在**走到**它时才生效，而盾的这条路走不到它。
**父代理裁决：按原作 —— 不放动画**：本片初版按作业单保留了动画，父代理复核后把
`battle.rs` 的挡招分支改成 `used_line` + 一页 `protected itself!`（§4.1 末段给的就是这条），
三支单测同步翻面（`turn_pages` 另加了"动画标签"输出，用来钉住"这一回合唯一的动画是
使用方自己的 PROTECT"）。

### 1.2 探针（改前，一次性，已删）

临时 `#[test] fn m1051_probe_protect_steps()`（CHARMELEON L25 PROTECT vs PIDGEY L24
QUICK_ATTACK，seed 6），`cargo test … -- --nocapture`，改前输出：

```
=== plan: 4 steps ===
  0: ShowText "Protected itself!"
  1: Attack by player PROTECT damage=0 eff=10 missed=false
  2: Attack by enemy QUICK_ATTACK damage=0 eff=10 missed=true
  3: ShowText "The attack was shielded!"
enemy PP 30 -> 29 ; player hp 64 -> 64
f   0: box=["Protected itself!", ""] strike_result=None
f 132: box=["CHARMELEON used", "PROTECT!"] strike_result=None
f 375: box=["Wild PIDGEY used", "QUICK ATTACK!"] strike_result=Some(["Wild PIDGEY's", "attack missed!"])
f 524: box=["Wild PIDGEY's", "attack missed!"] strike_result=None
f 700: box=["The attack was shielded!", ""] strike_result=None
f 861: box=["What will", "CHARMELEON do?"] strike_result=None
animation frames in the beat: 110
```

即改前：**三句**（"used QUICK ATTACK!" → "attack missed!" → "The attack was shielded!"）、
PP 已扣（30 → 29）✓、HP 不动 ✓、动画 110 帧。

### 1.3 改动（逐条）

`crates/firered-app/src/battle.rs`：

| 处 | 行 | 改动 |
|---|---|---|
| 新字段 | `:3027` | `strike_miss_type_protected: bool` —— 端口的 `gBattleCommunication[MISS_TYPE] == B_MSG_PROTECTED`，注释里写明它是"在哪设、在哪读一次" |
| 初始化 | `:3633` | `strike_miss_type_protected: false` |
| 回合清旗 | `:9387` | `clear_turn_flags` 里一起清（与 `player_protect`/`enemy_protect` 同组） |
| 挡招分支 | `:12068` | **父代理裁决后**：`used_line`（"X used MOVE!"）+ `ShowTextPage(防守方, "protected itself!")`，**没有** `Step::Attack` —— 原作的盾这条路落在 `BattleScript_PrintMoveMissed`，不放招式动画（§4.1）；删掉自造的 `ShowText("The attack was shielded!")` |
| 结果文字 | `:6351-6375` | `Step::Attack` 臂里 `missed` 且该旗为真时，`strike_result = [防守方, "protected itself!"]`（防守方 = `foe_name()`／`display_name()`，与同臂 `eff_x10 == 0` 的 `sText_ItDoesntAffect` 写法对齐）；用完即清 |

改后（同一探针，改后输出）：

```
=== plan: 3 steps ===
  0: ShowText "Protected itself!"
  1: Attack by player PROTECT damage=0 eff=10 missed=false
  2: Attack by enemy QUICK_ATTACK damage=0 eff=10 missed=true
enemy PP 30 -> 29 ; player hp 64 -> 64
f   0: box=["Protected itself!", ""] strike_result=None
f 132: box=["CHARMELEON used", "PROTECT!"] strike_result=None
f 375: box=["Wild PIDGEY used", "QUICK ATTACK!"] strike_result=Some(["CHARMELEON", "protected itself!"])
f 524: box=["CHARMELEON", "protected itself!"] strike_result=None
f 700: box=["What will", "CHARMELEON do?"] strike_result=None
animation frames in the beat: 110
```

**两句**、`"attack missed!"` 消失、PP 照扣、HP 不动、动画仍在（110 帧，按作业单保留）。

### 1.4 单测

| 测试 | 行 | 钉住什么 |
|---|---|---|
| `protect_shields_one_turn`（重写） | `:29331` | 计划里有 `Attack{QUICK_ATTACK, missed, damage 0}`（走 miss 通道、动画还在）、**没有**任何带 "shielded" 的 `ShowText`、HP 不动、**PP 扣 1**；逐帧跑完整个回合：盒子出现过两行的 `["CHARMELEON", "protected itself!"]`（己方不带前缀）、全程没有 "attack missed"；下一回合不保护时照旧命中 |
| `the_shielded_foe_names_itself_with_its_prefix`（新） | `:29384` | 对手侧：敌人 PROTECT（+4 先手）挡下我方 SLASH，逐帧盒子 = `["Wild PIDGEY", "protected itself!"]`（前缀口径），我方 PP 照扣 |
| `protect_lets_status_through`（改断言） | `:29683` | 自己对自己的招（SWORDS_DANCE）不吃 miss 通道、逐帧**没有** "protected itself" 页 |
| 新助手 `turn_pages` | `:29290` | 把一个回合跑到回菜单，收下每一份盒子内容与动画帧数（盾的那句是 `resultmessage` 的，不在 `Step` 列表里） |

---

## 2. 条目 B：红 X（`gRedXSpriteTemplate`）

### 2.1 原作依据

* `src/battle_anim_psychic.c:292-302`：`gRedXSpriteTemplate` 的 `.callback = AnimRedX`
  （**不是** M1039 §7.2 猜的 `DestroyAnimSpriteAfterTimer`，那是
  `src/battle_anim_flying.c:533` 的另一个回调）。
* `:790-799`（init）：`args[0] == 0` 时把 x/y 设成**攻击方**的 `X_2`/`Y_PIC_OFFSET`，
  否则不动（用模板自己的 x/y）；`data[0] = args[1]`；callback 换成 `AnimRedX_Step`。
* `:781-787`（step）：`data[1] > data[0] - 10` 时 `invisible = data[1] & 1`；
  `data[1] == data[0]` 时销毁；每帧 `++data[1]`。
* `src/battle_anim.c:397-400`：`Cmd_createsprite` 把精灵放在**动画目标**的
  `X_2`/`Y_PIC_OFFSET` 上，`gBattleAnimArgs` 只喂回调、**不进坐标**。
* `asm/macros/battle_anim_script.inc:13-25`：`createsprite template, anim_battler,
  subpriority_offset, argv…` —— 即 `["createsprite",T,1,5,1,50]` 的 `1,5` 是
  anim_battler/subpriority，**后面两个才是 argv**。
* 两个调用点（端口 `assets/move_anims.json` 里的同一串）：
  `Move_IMPRISON` 第 9 条 `createsprite gRedXSpriteTemplate, 0, 5, 0, 40`、
  `Move_ROCK_TOMB` 第 25 条 `createsprite gRedXSpriteTemplate, 1, 5, 1, 50`
  （原作 `data/battle_anim_scripts.s:3924` / `:9312`；`ANIM_ATTACKER = 0`、
  `ANIM_TARGET = 1`）。
* `src/sprite.c:583-608`：`CreateSpriteAndAnimate` 只跑一次 callback（init）+ `AnimateSprite`
  （动画表/仿射），**不**再跑一次 callback。

### 2.2 端口现状与两个同族 `other =>`

* 改前 `gRedXSpriteTemplate` 不在 `sprite_machine` 的 match 里 ⇒ 落 `other =>`
  （`move_anim.rs:6288` 附近）⇒ `SpriteMachine::Fixed{ total: 25 }`
  （`DEFAULT_SPRITE_LIFETIME`，`move_anim.rs:145`）。位置则把 `argv[0],argv[1]` 当偏移
  ⇒ ROCK TOMB 的红 X 被画在锚点 **+(1, 50)**。
* 同族两处 `other =>`（作业单点名的 `:5119`/`:6934`，现 `:5072`/`:6969` 区段）**都核过**：
  * `:5072` 是**指令助记符**的兜底（"Unknown mnemonic: skip"）：把
    `assets/move_anims.json` 里全部 46 个助记符抽出来逐一比对，**没有**落在兜底里的
    （`fadetobg`/`restorebg`/`monbg_static`/`panse`/`splitbgprio` 等都在正文的 match 里，
    只是与别的名字写在同一支）⇒ 该兜底确实是死代码。
  * `:6958` 区段的 `sprite_lifetime` 兜底（25 帧）仍是 M571 登记的"未移植回调长尾"。
    本片跑完 ROCK TOMB 后，那条脚本里**已经没有任何** sprite/task 落在兜底上；
    IMPRISON 还剩**一个** visualtask（`AnimTask_ImprisonOrbs`）在兜底上，与本条无关，
    留在 §5。

### 2.3 改动（逐条，全部在 `crates/firered-app/src/move_anim.rs`）

| 处 | 行 | 改动 |
|---|---|---|
| 新机器 | `:1715` | `SpriteMachine::RedX { timer, age, hidden }` |
| 回调本体 | `:6969` | 新自由函数 `red_x_step(timer, age, hidden) -> bool`，逐句照 `AnimRedX_Step` |
| step 分派 | `:2103` | `SpriteMachine::RedX { .. } => red_x_step(...)` |
| 位置 | `:2308` | `init_offsets` 加 `RedX { .. } => Some((0, 0))` —— 两个 argv 都不是偏移量 |
| 锚 | `:5205` | `anchor_override`：`argv[0] == 0` → `ANIM_ATTACKER`，否则 `ANIM_TARGET`（与 `gEndureEnergySpriteTemplate` 同形状） |
| 可见性 | `:4256` | `sprite_hidden()` 的 `matches!` 收 `RedX { hidden: true, .. }` |
| 造机 | `:6040` | `sprite_machine` 加一支，**并把状态种子播到"第一次回调之后"**：见 §2.4 |

### 2.4 为什么要把状态播一帧（这条是量出来的，不是推的）

`sweep` 的第一版（只加了机器、状态从 0 起）显示：红 X 的**闪烁相位与真机正好反相**，
而且比真机多活一帧 —— rom 164..172 每帧 **1 905 px**（X 自己的面积），其余帧 0 px。
把状态播一帧（`sprite_machine` 里对 `RedX` 先跑一次 `red_x_step`）之后，
`sweep` 的 ROCK TOMB 总差从 **17 196 px 掉到 51 px**、端口总帧数 174 → **173**（= 真机 173）。
物理上说得通：`createsprite` 的执行与那一帧的精灵回调在屏幕上算**同一帧**
（端口把新精灵在建立这一帧就画出来），所以第一次回调必须落在这一帧。

### 2.5 数字（真机 vs 端口）

**真机 `--monprobe`（`/tmp/m1051/probe/rom/ROCK_TOMB.sprites.tsv`）**：红 X 的行
（`data[0] == 50`）覆盖 rom 122..171 共 **50 帧**，`data[1]` = 1..50，x/y = (176, 52)
（= 目标的 `X_2`/`Y_PIC_OFFSET`）、x2/y2 = (0, 0)；`invisible` 从头到尾与
`(data[1] - 1) & 1` 一致（真机逐帧 PNG 复核：rom 163 可见、164 隐蔽、165 可见…）。
IMPRISON 的 `--monprobe` 在**这一份 fixture 里读不到红 X**（这场动画真机只跑 76 帧、
端口 121 帧，红 X 建起来之前脚本就收了，差异是端口的 psychic 背景那一笔旧账，
见 §5），所以 IMPRISON 的红 X 寿命靠 ROCK TOMB 的同一台机器 + 单测钉。

**`move_anim_sweep.py --moves ROCK_TOMB --frames 240 --states /tmp/vo-states/states
--align 1`**（真机串行，三次）：

| 版本 | 端口总帧 | 比较帧数 | 总差 px | 最差帧 |
|---|---|---|---|---|
| 改前（25 帧兜底） | 162 | 162 | **77 326** | 1 965 @ rom 123 |
| 加机器但状态从 0 起 | 174 | 172 | 17 196 | 1 905 @ rom 164 |
| **本片最终** | **173** | 172 | **51** | 34 @ rom 95 |

（51 px 全是 M1039 §7.1 登记的"石头 3 与对手立绘的前后关系"，与红 X 无关；
红 X 的 50 帧现在逐帧 0 px。）

**端口自己的帧数**（一次性探针，已删）：红 X 出现帧 / 在屏帧数
ROCK TOMB 122 / 50、IMPRISON 75 / 40。改前同口径是 122 / 25、75 / 25。

### 2.6 Python 模型也要跟着改（`scripts/move_animation_differential.py`）

四层自检的第 1 层是"Rust 解释器的逐招帧数/SFX"对"Python 自己那份解释器"
（`PyInterpreter`），红 X 一改它立刻红：

```
LAYER1 cross-check FAIL (1 moves):
   ROCK_TOMB: frames rust=173 python=162      ← Rust 侧加了机器、Python 侧还没跟上的那一次
```

（同一趟里把 Python 侧也补上、但初值给 0 时是 `rust=173 python=174`，
正是"播种一帧"那一格的账。）

Python 侧的 `sprite_machine` 是同一个模型的镜像，本片给它加了：

* `sprite_step` 的 `"redx"` 形态（`[kind, timer, age]`）：`age == timer` 时销毁，
  否则 `age += 1`（逐句照 `AnimRedX_Step`）；
* `sprite_machine` 的 `gRedXSpriteTemplate` 分支，**初值 age = 1**（种子播一帧）：
  这一侧的 `tick_tasks()` 跑在 `exec_one()` 之前，所以它自己那第一次回调会晚一帧，
  与 Rust 侧 `sprite_machine` 的播种是同一件事的两面。

改完 `LAYER1 cross-check PASS: 356 moves, frames + SFX identical`（§3）。
**这是本片唯一一处"手工模型"改动**，diff 里要一起进。

### 2.7 单测

`move_anim::tests::the_red_x_lives_as_long_as_its_timer`（`:7917`，跑**真招**
`ROCK_TOMB`/`IMPRISON` 的脚本）+ 助手 `red_x_run`（`:7873`）：

* ROCK TOMB 红 X 在屏 **50** 帧（`args[1]`；第 51 次回调销毁它）、锚 `ANIM_TARGET`、
  `(x, y) == (0, 0)`（argv 不进坐标）、`!default_lifetime`（不再落 25 帧兜底）；
  前 41 帧不闪，之后 `[T,F,T,F,T,F,T,F,T]`（`data[1] = 41..49`）。
* IMPRISON 在屏 **40** 帧、锚 `ANIM_ATTACKER`（`argv[0] == 0` 把 X 挪到攻击方）、
  同样的相位（`data[1] = 31..39`）。
* 攻击方为敌人时锚不变、帧数不变（寿命只由 `args[1]` 决定）。

---

## 3. 门控

（下表数字全部是本片实测；日志在 `/tmp/m1051/gates/`）

| 门 | 命令 | 结果 | 证据 |
|---|---|---|---|
| app 单测 | `cargo test -p firered-app --lib` | **1535 passed / 0 failed / 11 ignored**（基线 1533 + 2 支新的） | `/tmp/m1051/gates/app_tests_final.log` |
| data 单测 | `cargo test -p firered-data --lib` | **322 passed / 0 failed** | `/tmp/m1051/gates/data_tests_final.log` |
| 招式动画四层自检 | `move_animation_differential.py --selftest` | **四层全 PASS**：第 1 层 `356 moves, frames + SFX identical`（改 Rust 前它红在 `ROCK_TOMB: frames rust=173 python=162`，见 §2.6）、第 2 层 30 招对 `.s`、第 3 层 347 个 song id、第 4 层 `576 sites implemented, 155 missing / 109 names (111 moves)`（与基线同，**不需要** `--update-task-baseline`） | `/tmp/m1051/gates/selftest2.log` |
| 内容回归 | `content_regression.py --output /tmp/m1051/gates/content` | **37/37 pass**、exit 0（wall 80.87 s） | `/tmp/m1051/gates/content/report.json` |
| 视觉 oracle（全 79 场景严格） | `visual_oracle.py` | **79/79 pass**、`strict_ok`、`calibration_ok`、`needs_review=[]`（wall 897.5 s） | `/tmp/m1051/gates/oracle/report.json` |
| 真机差分（红 X 那条） | `move_anim_sweep.py --moves ROCK_TOMB,IMPRISON --align 1` | ROCK TOMB **51 px**（改前 77 326）、端口 173 帧 = 真机 173；IMPRISON 那条被旧账盖住（§5） | `/tmp/m1051/sweep_after2/report.json`、`/tmp/m1051/sweep_before/report.json` |
| 真机 sprite 探针 | `move_anim_sweep.py --monprobe --moves ROCK_TOMB,IMPRISON` | 红 X 50 帧、`data[1] = 1..50`、x/y = 目标 `X_2`/`Y_PIC_OFFSET` | `/tmp/m1051/probe/rom/ROCK_TOMB.sprites.tsv` |
| m22 单腿 | `playthrough_frlg.py --checkpoints scripts/playthrough-checkpoints --from m21_marsh_badge --until m22_surf_hm` | **pass**：`reached ["m22"]`、battles 19 / whiteouts 2、wall 783.9 s；收尾 `SafariZone_SecretHouse (6,6)`、`FLAG_GOT_HM03`、`HM03×1`、CHARIZARD L53 | `/tmp/m1051/gates/leg-m22/first-clear-report.json` |
| playthrough 并行 | `playthrough_parallel.py --jobs 8 --budget 240 --plan scripts/playthrough-plan.json` | **status pass、22/22**、12/12 段 exit 0、battles 567 / whiteouts 14（只报）、最慢段 321.1 s、本趟 321.7 s | `/tmp/m1051/gates/parallel/first-clear-report.json`、`segments.json` |
| **完整电池（21 阶段，父代理复核跑）** | `bash scripts/battery.sh --out /tmp/m1051/battery` | **全部阶段 PASS、31 分 29 秒、exit 0** —— app 54 s、data 2 s、content 72 s（37/37）、oracle 961 s（79 场景严格）、playthrough 272 s（**22/22**，`--plan scripts/playthrough-plan.json`）、move_anim 四层自检 17 s、其余全 PASS、`blocking` REPORT | `/tmp/m1051/battery/`、`/tmp/m1051/battery-run.log` |

（电池跑的是**父代理裁决之后的树**：挡招分支按原作不放动画、三支单测已翻面；上面
`/tmp/m1051/gates/` 那批是本片自己跑的、跑在裁决之前的树上 —— 两批的 app 单测同为
1535（改的是断言内容，不改条数），其余门的数字一致。）

### 3.1 m22 单腿那两次白屏

两次白屏都在 Route 12 南段（`nav_to(14,22)` / `nav_to(14,118)` 各 500–1600 次 replan），
与 M1050 §3 记的**同一段骰子关**（"训练家连战 + 白屏罚款"，梯子的兜底），
不是本片改动带来的：本片只动了 PROTECT 的台词/拍与红 X 的精灵，两者都不改回合解算、
不进 RNG（`gProtectStructs` 那条路一笔 `Random()` 都不抽），也不改战斗胜负。

---

## 4. 判断分歧与可疑处

### 4.1 被盾挡下时**放不放招式动画**（本片按作业单保留动画，但证据指向"不放"）

作业单 §1 的结论是"动画照放"，理由是 `Cmd_attackanimation`
（`src/battle_script_commands.c:1662-1699`）只在 `MOVE_RESULT_NO_EFFECT` 时免动画、
`MOVE_RESULT_MISSED` "不禁"。本片逐行核过原作的结论是**相反**的：

1. `include/constants/battle.h:203`：`MOVE_RESULT_NO_EFFECT = MOVE_RESULT_MISSED |
   MOVE_RESULT_DOESNT_AFFECT_FOE | MOVE_RESULT_FAILED` —— **MISSED 就是 NO_EFFECT 的一位**，
   "MISSED 不禁"不成立。
2. `JumpIfMoveAffectedByProtect`（`:943-956`）**先**置 `MOVE_RESULT_MISSED`，**再**调
   `JumpIfMoveFailed(7, move)`（`:913-928`）：此时 `MOVE_RESULT_NO_EFFECT` 已非零，
   取的是**失败地址**（`T1_READ_PTR(curr+1)`），不是 `curr+7`。
3. 标准伤害招的失败地址是 `BattleScript_PrintMoveMissed`
   （`data/battle_scripts_1.s:276-285`）：`attackstring` → `ppreduce` →
   `pause B_WAIT_TIME_SHORT` → `effectivenesssound` → `resultmessage` → `waitmessage`
   → `goto BattleScript_MoveEnd`。**整条路没有 `attackanimation`**，
   所以"走不到"就没得放；`Cmd_attackanimation` 那一句在这里根本执行不到。
4. 端口自己的旧笔记也这么读：`docs/regression-m867/notes.md` §1 末段
   "失手的路（`BattleScript_PrintMoveMissed`，:276-282）同一条：…**没有** `attackanimation`"。

也就是说：**原作被盾挡下时不放招式动画**（"X used MOVE!" → 32 帧 pause → miss 音效 →
"Y protected itself!"），而端口因为 `Step::Attack{missed:true}` 会放（110 帧）。
本片初版按作业单保留了动画，把证据留在这里；**父代理随后裁决按原作**，已把
`battle.rs:12068-12072`（`b.strike_miss_type_protected = true;` 那三行）换成
`steps.push(used_line(b, attacker_is_player, &mv_name));` +
`steps.push(Step::ShowTextPage(defender, "protected itself!".to_string()));`、
删掉 `strike_miss_type_protected` 字段（声明/初始化/复位/读取四处），
并把三支单测翻面（`protect_shields_one_turn` 与
`the_shielded_foe_names_itself_with_its_prefix` 改成"没有 `Step::Attack`、
动画标签里没有那一击"）。**最终形态就是上面那条**。

### 4.2 其它可疑处

* **IMPRISON 的 sweep 是红的**（总差 1 393 056 px、最差帧 20 496 px 全屏）：那是端口的
  psychic 背景（`SetPsychicBackground`/`UnsetPsychicBackground`）那条旧账，
  rom 只跑 76 帧、端口 121 帧 —— **与红 X 无关**（红 X 在端口的第 75 帧才建起来，
  比较窗口在 rom 75 就断了）。改前/改后 IMPRISON 的总帧数都是 121。
* 红 X 的"在屏帧数"口径：本片按**屏幕**算（`args[1]` 帧，第 `args[1]+1` 次回调销毁），
  作业单/spec 写的 `args[1] + 1` 是**回调次数**口径。两者差的就是销毁那一次；
  sweep 的逐帧像素（真机 rom 122..171 共 50 帧）站在"50 帧"这边。
* `protect_lets_status_through` 原来那条 `!steps.iter().any(|s| matches!(s,
  Step::ShowText(t) if t.contains("shielded")))` 仍保留（对新口径依然成立），
  另加了两条新断言（不吃 miss 通道、逐帧没有 "protected itself" 页）。

## 5. 遗留

1. **`AnimTask_ImprisonOrbs`** 仍是 `sprite_lifetime` 的 25 帧兜底（IMPRISON 脚本里唯一
   还在兜底上的东西）。它是个 visualtask，本片没碰。
2. ~~**盾的动画口径**（§4.1）：端口会放、原作不放~~ —— **父代理已裁决按原作**（不放动画），
   代码与单测在最终树里已翻面（§4.1 末段）。
3. **M1039 §7.1** 的"石头 3 与对手立绘前后关系"（现在 ROCK TOMB 剩下的 51 px、
   最差帧 34 px）仍在，那是动画层的逐精灵 `subpriority` 账，不属于本片。
4. **IMPRISON 的 psychic 背景**（§4.2）与红 X 的 monprobe 读数缺失同源，属旧账。
5. 本片**没有**碰：`double_battle.rs`（双打侧的保护台词本来就是原作那句）、
   `crates/firered-data/*` 的数据表、存档相关文件。

## 6. 证据

| 路径 | 内容 |
|---|---|
| `/tmp/m1051/probe/rom/ROCK_TOMB.sprites.tsv`、`IMPRISON.sprites.tsv` | `--monprobe` 真机逐帧 sprite 表 |
| `/tmp/m1051/sweep_before/` | ROCK TOMB 改前（25 帧兜底）的逐帧差分（77 326 px） |
| `/tmp/m1051/sweep_after/` | 加了机器、状态从 0 起的那一版（17 196 px） |
| `/tmp/m1051/sweep_after2/` | **最终版**（51 px、173 帧） |
| `/tmp/m1051/gates/` | 各道门的日志 |

## 7. 构建时间线（哪道门跑在哪个二进制上）

* 11:30 红 X 播种那一版落盘、11:33 `sweep_after2`（release 重建）、
  11:34–11:38 `move_anim.rs` / `move_animation_differential.py` 定稿、
  11:38–11:39 四层自检（它的审计二进制也是 release 那一份）。
* 11:39–11:55 oracle（它启动时 release 已是最新，没有重建）；
  11:41 只改了 `battle.rs` 里**一句注释**（`§A.4` → `§4.1`），
  也就是说 oracle 跑的那份二进制与最终源码**只差这一句注释**（行为等价）。
* 11:56 起 m22 单腿 + 并行门重新构建 release（这一次把注释那句一起编进去），
  两道门都跑在**最终源码**的二进制上；12:0x 复核构建 0.30 s（无待编译），
  app 单测在最终树上再跑一遍仍是 **1535 passed / 0 failed / 11 ignored**。
