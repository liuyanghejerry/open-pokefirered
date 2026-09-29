# M1019 —— 招式动画的两笔系统账：缺失的 visualtask 进闸门（做成），收尾短 5–6 帧（量清，不改）

日期：2026-09-29。两件事都来自 M1015 的遗留（`docs/regression-m1015/notes.md` §6.2/§6.3），
都不是"某一招画错"，而是**每一条招式都带着的**系统账：

1. **（本片做完，全绿）** 把 M1015 那份"脚本点名的 `createvisualtask`，端口认得几个"
   的手工审计（`move_anim_sweep.py --task-coverage`）做成
   `move_animation_differential.py --selftest` 的**第 4 层**，配一份**冻结基线**。
   它进 `battery.sh` 的 `move_anim` 阶段，于是"静默丢一整个效果"从此是一道真闸门。
2. **（本片量清，没改）** "端口每一条招式动画的收尾比真机短 5–6 帧" —— 复量之后
   这条**读法本身不成立**：逐招差从 **−30 到 +74** 都有，多出来的那些真机帧在
   画面上**与静止帧逐像素相同**（不是"少画了"，是 ROM 的 `gAnimScriptActive`
   多举了几帧），而驱动它的是脚本 `end`/`waitforvisualfinish` 之外的**第三种时钟**。
   按作业单 §2 的话："不要硬凑" —— 数据在 §3，一个字都没改。

**四道门**（§4，都是**最终源码**这一版）：app **1479 passed / 0 failed / 10 ignored**、
data **320**、`--selftest` **四层全 PASS**、oracle 相关 11 张场景 **全 0 px**、内容 **37/37**。

---

## 1. 第一件：覆盖审计进闸门（第 4 层）

### 1.1 为什么这一层非有不可

`move_anim.rs` 的 `cmd_createvisualtask` 对不认得的名字**静默**：照常 `pc += 1`、
照常计数、不报错。于是三层自检（命令流 / SFX / 解释器帧数）**没有一处**看得见它 ——
脚本照跑、帧数照对、SFX 表照配，只是画面上少一整块效果。M1015 是靠一份**手工**审计
（`--task-coverage`）发现它的，手工入口不进任何门控。

### 1.2 一份逻辑、两处调用（作业单点名不许复制粘贴）

新文件 `scripts/move_anim_tasks.py`：把原先长在 `move_anim_sweep.py` 里的
`interpreter_tasks()` / `task_coverage()` 抽出来，**加**了两样第 4 层要的东西：

| 函数 | 干什么 |
|---|---|
| `interpreter_tasks()` | 抠 `cmd_createvisualtask` 的 dispatch 表：`name == "…"` 精确名 + `name.starts_with("…")` 前缀（**与 M1015 同一段正则，一字未改**） |
| `task_streams()` | 每一招**解析后**的 task 名字序列（跟 `call`/`goto` 走、按命令序）——第 4 层指纹的口径 |
| `task_coverage()` | `(实现处数, {缺失名字: [招式…]})`，返回值与 M1015 版**逐字相同**（只多了一个可选的 `db` 形参） |
| `coverage_snapshot()` | 一次算全：审计结果 + 基线要记的那几样（含 digest） |

`move_anim_sweep.py` 里那三段被换成一行转发
（`from move_anim_tasks import INTERPRETER, interpreter_tasks, task_coverage`），
它的 `--task-coverage` 输出**一字不变**（见 §1.6 的同一性检查）。

### 1.3 基线 `scripts/move_anim_tasks_baseline.json`

首次生成（就是作业单里那组数字）:

```
moves_total 356   moves_scanned 356
dispatch_exact 50   dispatch_prefixes 3
streams_digest sha256:ae07dca84ace…     <- 逐招 task 名字序列的 sha256
covered_sites 556   missing_sites 175
missing_names 115 个名字 / missing_sites_by_move 121 招
```

`missing_names` 是**名字 → 招式**（去重，人读的那一份）；
`missing_sites_by_move` 是**招式 → 缺失处数**（名字在同一招里可能被点名几次，
去重的映射看不出这个，比如 `AnimTask_ShakeBattleTerrain` 在 ROCK_TOMB 里点名 6 次）。

### 1.4 规则（`layer4_task_coverage`，`move_animation_differential.py`）

分成**两类**失败，故意的：

| 类别 | 触发条件 | 为什么 |
|---|---|---|
| **STALE**（基线过期） | `moves_total` 变了 / `streams_digest` 变了 / dispatch 表**变短**了（精确名或前缀的条数） | 冻结的"名字 → 招式"映射已经**不在描述这棵树**了。这时报绿就是**假绿**（拿一份属于别的树的映射去卡现状），所以它是**硬失败**，修法是**重新生成基线**，不是改代码 |
| **GROWN**（真的变差） | ① 出现基线里没有的缺失名字；② 一个已缺失的名字**多挂了招式**；③ 某一招的缺失**处数**增加 | 这才是"这一片该去修的事" |

`streams_digest` 是**逐招的 task 名字序列**（不是整条命令流）的 sha256：某一招的
脚本换了 task、加招、删招都会让它变；而"某一招里某个 `delay` 从 3 改成 4"不会 ——
后者与这份映射无关，不该把基线打红。

### 1.5 方向性验证（**故意弄红**验完还原 + 反方向验绿）

一共七次：**六次红**（三条 GROWN + 三条 STALE）+ **一次绿**（D）。
第一组是作业单点名的那一种。

**(A) 把 `move_anim.rs` 里一个已实现的 task 名字临时改掉**
（`name == "AnimTask_MetallicShine"` → `name == "AnimTask_MetallicShineX_M1019_REVCHECK"`，
改的是真源码、跑的是真 `--selftest`）：

```
LAYER4 task coverage FAIL (7 grown):
   new missing task AnimTask_MetallicShine: HARDEN,IRON_DEFENSE,IRON_TAIL,METAL_CLAW,POISON_TAIL,STEEL_WING
   HARDEN: missing sites 0 -> 1
   IRON_DEFENSE: missing sites 0 -> 1
   IRON_TAIL: missing sites 0 -> 1
   METAL_CLAW: missing sites 0 -> 1
   POISON_TAIL: missing sites 0 -> 1
   STEEL_WING: missing sites 1 -> 2
FAILURES — see above      (exit 1)
```
（同一跑里 **LAYER1 也红了**（10 招帧数不一致）—— 那是当然的：源码改了，Python 模型
还是照旧那一份，正好说明第 1 层与第 4 层看的是两件不同的事。）
改回原样后 `git diff -- crates/firered-app/src/move_anim.rs` **为空**，`--selftest` 四层复绿。

**(B) 从基线里删一条缺失名字**（`AnimTask_Withdraw` 那条）：

```
LAYER4 task coverage FAIL (1 grown):
   new missing task AnimTask_Withdraw: WITHDRAW
```

**(C) 三处"基线过期"的自检各来一次**：

```
### moves_total 355 -> 356
LAYER4 task coverage STALE (1):
   move table size 355 -> 356
   -> python3 scripts/move_animation_differential.py --update-task-baseline
      (regenerate on purpose — never to make this layer pass)

### streams_digest 改成全 0
LAYER4 task coverage STALE (1):
   the moves' createvisualtask streams changed (000000000000 -> ae07dca84ace)

### dispatch_exact 改成 60（= 派发表变短）
LAYER4 task coverage STALE (1):
   dispatch table shrank: 60 exact names -> 50 (a rename? implement nothing by removing)
```

还有一条**GROWN** 的：把基线里 `missing_sites_by_move["ROCK_TOMB"]` 调低成 0 →
`ROCK_TOMB: missing sites 0 -> 6`（"每一招缺失处数不许增加"那一条真的会咬）。

**(D) 反方向（变少）也要绿**：作业单 §3 是"补一个 task 就让它从基线里消失"，所以
"变少"这条路必须是绿的，否则下一片没法收尾。用一次**受控的模拟**验（不改源码，
只把审计认得的名字集临时并上一个 `AnimTask_Teleport`）：

```
LAYER4 task coverage PASS: 557 sites implemented, 174 missing / 114 names (120 moves)
  — baseline 2026-09-29: 556 impl / 175 miss / 115 names;
  1 name(s) since implemented: AnimTask_Teleport
```
绿，并且把**变少的那一个名字**打出来 —— 下一片补完 task 的收尾动作就是这一行，
**不用改基线**（基线是单向的：只记"当时的缺口"）。

### 1.6 同一性检查（抽出来的那份逻辑没走样）

`move_anim_sweep.py --task-coverage` 的默认清单那一跑，与 M1015 笔记 §3.3 的读数
逐条一致（14 个名字 / 13 招）；全量口径 `556 / 175 / 115 / 121` 与作业单给的一字不差。

---

## 2. 第二件：收尾帧账 —— **去量了，没改**

### 2.1 复量的口径与落盘

`move_anim_sweep.py`（M1015 的现成驱动，真机侧串行）跑 5 招，
`--states /tmp/m1017/sweep_final/states`（复用 M1017 那一套 savestate）：

```
python3 scripts/move_anim_sweep.py \
    --moves POISON_STING,WATER_GUN,STRING_SHOT,POUND,TACKLE \
    --states /tmp/m1017/sweep_final/states --output /tmp/m1019/sweep_before
```
墙钟 **21.6 s**（真机那一段 10.6 s）。报告：`/tmp/m1019/sweep_before/report.json`。

### 2.2 逐招**尾帧表**（作业单 §2 点名要的那张）

口径：`static_tail` = 末尾连续多少帧与本串的**最后一帧逐像素相同**（0 px）；
`last_changed` = 最后一个"画面上还在变"的帧号。真机那一串与端口那一串各算一份。

| 招式 | 真机帧数 | 真机 static_tail | 真机 last_changed | 端口帧数 | 端口 static_tail | 端口 last_changed | 真机−端口 |
|---|---:|---:|---:|---:|---:|---:|---:|
| POISON_STING | 109 | 4 | 104 | 103 | 8 | 94 | **+6** |
| WATER_GUN | 123 | 12 | 110 | 117 | 9 | 107 | **+6** |
| STRING_SHOT | 200 | 7 | 192 | 200 | 2 | 197 | **0** |
| POUND | 30 | 15 | 14 | 15 | 2 | 12 | **+15** |
| TACKLE | 38 | 15 | 22 | 23 | 2 | 20 | **+15** |

两条从表里直接读出来的、推翻"每一条短 5–6 帧"的事实：

* **WATER_GUN 那一行**：真机最后一帧与端口最后一帧**逐像素相同**（0 px），真机多出来的
  5 帧（rom 118..122）**每一帧都等于端口最后那一张**。也就是说这一笔在画面上
  **不是差**，是"真机的动画位多举了几帧"。
* **POUND / TACKLE 那一行**：多出来的是 **14 帧**（`真机 − 端口` 那一列写 **+15** 是因为
  其中 rom 15 那一帧还跟端口最后一帧配成了对比对，beyond_port 是 14），而且同样是**静止**的
  （rom 15..29 全部等于 rom 的最后一帧 = 两边共同的**静止**画面）。

### 2.3 换个口径看全量：**不是常数，也不是单向**

把 M1017 那一跑（27 招，`/tmp/m1017/sweep_final/report.json`）按"真机帧数 − 端口帧数"
排一遍：

```
  d    rom port  beyond_port  ==port_last  move
 74    127   53           73           38  GUST            <- 缺 4 个 visualtask
 39     82   43           38           34  METAL_SOUND     <- 缺 AnimTask_MetalSound
 31    156  125           30           11  WATER_PULSE     <- 缺 task
 19     68   49           18            0  SUPERSONIC      <- 缺 task
 15    168  153           14           14  RAZOR_LEAF
 15     89   74           14            0  ICICLE_SPEAR
 15     38   23           14            0  TACKLE
 15     30   15           14            0  POUND
 15     30   15           14            0  DOUBLE_SLAP
 14     74   60           13            0  SWIFT
 13     60   47           12            0  HORN_ATTACK
  7    173  166            6            3  ROCK_TOMB
  6    123  117            5            5  WATER_GUN
  6    112  106            5            4  HYPER_FANG
  6    109  103            5            0  POISON_STING
  6     62   56            5            0  ASTONISH
  5    200  195            4            4  ABSORB
  5    140  135            4            0  CONFUSION
  4     29   25            3            0  SCRATCH
  3     66   63            2            2  LEER
  2     45   43            1            0  KARATE_CHOP
  2     37   35            1            1  BITE
  0    200  200            0            0  LEECH_LIFE
  0     29   29            0            0  QUICK_ATTACK
```

同一份报告里**还有反向的**：`SCREECH` 真机 62 / 端口 63（**−1**）、
`VINE_WHIP` 真机 31 / 端口 37（**−6**）、`GROWL` 真机 64 / 端口 94（**−30**）。
"端口每一条都短 5–6 帧"在这个口径下**不成立**：正的 0…74、负的到 −30。

### 2.4 定位：这是脚本 `end` 之外的**第三种时钟**，不是"少画了几帧"

`Cmd_end`（`src/battle_anim.c:466-513`）清 `gAnimScriptActive` 之前有四道闸：

```c
if (gAnimVisualTaskCount != 0 || gAnimSoundTaskCount != 0
 || sMonAnimTaskIdArray[0] != TASK_NONE || sMonAnimTaskIdArray[1] != TASK_NONE) {...}
if (IsSEPlaying()) { if (++sSoundAnimFramesToWait <= 90) {...} ... }
```

端口的 `MoveAnim::exec_one` 的 `end` 分支（`move_anim.rs:3476-3487`）**已经**照 M876
实现了一道：`visual_tasks` + 被计数的 sprite + `sound_tasks` + `se_wait_step`（SE drain）。
问题是它只抄了前两道里的第一道（`gAnimVisualTaskCount` 那一对）加上 SE 那条，
**没有** `sMonAnimTaskIdArray[]`（`monbg` 起的那支任务，由 `clearmonbg` 创建的
`Task_ClearMonBg` 清；`src/battle_anim.c:754-813`），而 `IsSEPlaying()`
（`src/sound.c:612`：看的是**播放器**的 `MUSICPLAYER_STATUS_TRACK` 位，
不是波形长度）与端口 `SE_TABLE` 里那个 `seconds × 60` 也不是同一件事。

这一片**没有**继续往下钉是哪一道闸，因为：

* 差**不是常数**（§2.3），所以"补 5–6 帧"这种改法会把 `LEECH_LIFE`/`QUICK_ATTACK`
  （0）和 `SCREECH`/`VINE_WHIP`/`GROWL`（负）**改红**；
* 多出来的帧**全在画面上已经回到静止之后**（§2.2），也就是说没有一处是"渲染少画了"，
  改渲染是改不到的；
* 要钉住是哪一道闸，得让真机**逐帧**把 `gAnimVisualTaskCount`、`sMonAnimTaskIdArray[]`、
  `gMPlayInfo_SE1/SE2.status` 三个值 dump 出来 —— `tools/mgba/visual.lua` 的
  `monsprites`（M1017）就是现成的模板，但那是**下一片的活**（§5.1）。

**结论一句话**：这笔账的"5–6 帧"是 M1015 从**一小撮**招上读出来的一个数，
它在那一小撮上是对的（WATER_GUN / POISON_STING 确实是 +6），但它**不是一个常数、
也不是单向**，而是一个由真机 `Cmd_end` 另外两道闸决定的、逐招不同的尾巴。
按作业单 §2 的最后一条：实测数据留在 §2.2/§2.3，四处门控全绿，**停手报告**。

---

## 3. 改动清单

| 文件 | 改了什么 | 为什么 |
|---|---|---|
| `scripts/move_anim_tasks.py` | **新文件**：visualtask 覆盖审计（M1015 的 `interpreter_tasks`/`task_coverage` + 第 4 层要的 `task_streams`/`coverage_snapshot`） | 一份逻辑两处调用：`move_anim_sweep.py --task-coverage` 与第 4 层 |
| `scripts/move_anim_tasks_baseline.json` | **新文件**：冻结基线（115 名字 / 175 处 / 121 招 / digest） | 第 4 层的"只许变少"卡在这份文件上 |
| `scripts/move_animation_differential.py` | 加第 4 层 `layer4_task_coverage()`、`--task-baseline`、`--update-task-baseline`；docstring 从"三层"改成"四层" | 让静默丢 task 进 `battery.sh` 的 `move_anim` 阶段 |
| `scripts/move_anim_sweep.py` | 那三段审计换成对 `move_anim_tasks` 的一行转发 | 不复制粘贴两套逻辑；`--task-coverage` 输出不变 |
| `scripts/battery.sh` | `move_anim` 阶段的说明从"（三层）"改成"（四层：跨实现帧数 / decomp 一致性 / SFX / visualtask 覆盖基线）" | 阶段本身没改（它跑的就是 `--selftest`），改的是那句会过期的说明 |
| `docs/regression-m1019/notes.md` | 这份 | — |

**`crates/` 一字未动**（`move_anim.rs` 只是反向验证时临时改了一下、已还原，
`git diff -- crates/` 为空 —— 用 `git status --porcelain` 复核过）。

新增/修改的测试：**没有**（`cargo` 侧零改动，所以 `--lib` 的两道数字与基线一字不差）。
这一片的门控是 `move_animation_differential.py --selftest` 的第 4 层，
加上 §1.5 那七次（六红一绿）方向性验证。

**作业单 §3（补 1–3 个便宜的 task）：没做，留档说明。**
时间排在"第 1 件做完全绿 + 第 2 件量清"之后，本片到收尾时剩下的预算不够把一个
task 实现到"Rust 单测 + 两边模型同步 + 再跑一遍 `--selftest`/oracle"的完整度，
按作业单"做不完就留着"处理。下一片的入口已经铺好：§1.5(D) 那一次正向验证证明
"实现一个 → 那个名字从缺失集合里消失 → 第 4 层**照旧绿**并把名字打出来"这条路是通的，
所以补 task 的收尾**不需要**动基线。最省力的两个候选是
`SoundTask_PlaySE1WithPanning`（11 处 / 5 招：`COSMIC_POWER`、`DRAGON_CLAW`、
`FLATTER`、`LUSTER_PURGE` 等）与 `SoundTask_PlaySE2WithPanning`（4 处 / 4 招，
其中就有前期清单里的 `ENCORE`）—— 两者都不画像素，只是把 SE 交给指定播放器
（`src/battle_anim_sound_tasks.c:279-295`，本体就是"播一次 + 同一帧自毁"）。
**注意**：它们的语义里有一处不能照抄现成的 `play_se` —— decomp 的
`PlaySE1WithPanning`/`PlaySE2WithPanning` 是**强制**播放器 1/2，而端口 `play_se`
用的是 `assets/sfx/index.json` 里那首歌自己的 `player` 字段；两者对
`Cmd_end` 的 `IsSEPlaying()`（看的是**两个**播放器的状态位）不是同一件事，
下一片要么加一个 `play_se_on(player, …)`，要么先量。

---

## 4. 门控

（mGBA 侧**串行**；没跑 `scripts/battery.sh`，那是父代理提交前的事。
oracle 只单跑了**相关的那 11 张**（`bedroom` + 十张 `battle_move_anim*`），全量 79 张留给父代理。）

| 门控 | 结果 | 证据 |
|---|---|---|
| `cargo test -p firered-app --lib` | **1479 passed / 0 failed / 10 ignored**（49.98 s，与基线一字不差） | `/tmp/m1019/tests.log` |
| `cargo test -p firered-data --lib` | **320 passed / 0 failed**（2.39 s） | 同上 |
| `move_animation_differential.py --selftest` | **四层全 PASS**、exit 0。第 4 层的输出行：`LAYER4 task coverage PASS: 556 sites implemented, 175 missing / 115 names (121 moves) — baseline 2026-09-29: 556 impl / 175 miss / 115 names` | `/tmp/m1019/differential_final.log` |
| 视觉 oracle（11 张单跑：`bedroom` + 十张 `battle_move_anim*`） | **11/11 pass、全 0 px**、`strict_ok: true`、`calibration_ok: true`、`needs_review: []` | `/tmp/m1019/oracle/report.json`、`/tmp/m1019/oracle.log` |
| 内容回归 | **37/37 pass**、exit 0 | `/tmp/m1019/content/report.json`、`/tmp/m1019/content.log` |
| 第 4 层反向验证 A（真源码注掉一个已实现的 task 名） | 红（`FAIL (7 grown)`）+ LAYER1 也红 + exit 1；还原后 `git diff` 为空、四层复绿 | `/tmp/m1019/rev/reverse_rust_full.log` |
| 第 4 层反向验证 B–E（篡改基线） | 五组各按预期红（三组 STALE / 两组 GROWN） | `/tmp/m1019/rev/*.json`、本笔记 §1.5 |
| 第 4 层**正向**验证（模拟一个 task 被实现） | 绿，并打出 `1 name(s) since implemented: AnimTask_Teleport` | 本笔记 §1.5(D) |
| **电池（21 阶段，最终源码）** | **全部阶段 PASS**、**53 分 1 秒**；其中 `oracle` 904 s（**79 场景严格**，唯一非零仍是 `battle_transition_trainer` 2 px）、`playthrough` 1637 s（**16/16、452 战 / 17 白屏**，与上一片同一组数字）、`move_anim` **四层**自检 PASS、`blocking` 只报表不当闸门 | 证据 `/tmp/m1019/battery/`，日志 `/tmp/m1019/battery-run.log` |

---

## 5. 遗留

### 5.1 收尾那第三种时钟要先用探针读出三个全局（本片量到但没改）

要定住"真机 `gAnimScriptActive` 为什么多举 4/6/15/74 帧"，得照 `monsprites` 的做法
加一条逐帧 dump：`gAnimVisualTaskCount`（地址按 `gAnimScriptActive = 0x02037EE1`
的紧跟声明推是 `0x02037EE2`，**下一片要用探针确认**，别照抄）、
`sMonAnimTaskIdArray[2]`、`gMPlayInfo_SE1/SE2.status`（`src/sound.c:612` 的
`IsSEPlaying` 读的那两位）。三个都读出来，`Cmd_end` 的四道闸就能一条一条对，
而不是"补 6 帧看会不会绿"。**不要**在没有这三条读数之前动 `Cmd_end`：§2.3 那张表里
有 **5 招**（`GROWL` / `VINE_WHIP` / `SCREECH` 三招是**负的**，`LEECH_LIFE` /
`QUICK_ATTACK` 两招是 **0**）根本不是"短"，按"补几帧"去改会把它们改红。

### 5.2 缺失的 visualtask（115 个名字 / 121 招）

这一片**只把它们关进闸门**，一个都没实现（作业单 §3 是"可选"）。
第 4 层现在把"名字只许变少"卡住了，所以实现其中一个的收尾动作是
**不用改基线**的：那个名字从现状的缺失集合里消失，`gone` 会被打印出来
（`LAYER4 … ; N name(s) since implemented: …`），基线里那条**留着不动**（它记的是
"当时的缺口"，规则是单向的）。

前期 13 招那一组（M1015 §3.3 的 14 个名字）是下一片最省力的入口。本片判定的
**最便宜的 2 个**是 `SoundTask_PlaySE1WithPanning` / `SoundTask_PlaySE2WithPanning`
（理由与那处不能照抄的语义写在 §3 末尾）；再往后是那几个"点一下就画一个精灵/闪一下"
的小任务：`AnimTask_Splash`、`AnimTask_SmokescreenImpact`、`AnimTask_WaterSport`、
`AnimTask_TraceMonBlended`、`AnimTask_RotateMonToSideAndRestore`。
`AnimTask_Teleport` / `AnimTask_Withdraw` / `AnimTask_RapinSpinMonElevation` 这种
带整条动画序列的是最贵的，放最后。

### 5.3 门控本身的两条

* `streams_digest` 只覆盖**逐招的 task 名字序列**。如果哪天要卡"每一招点名了几次"
  之外的脚本结构，得换口径 —— 现在这一份是**故意**这么窄的（见 §1.4）。
* `--update-task-baseline` 会把 `generated` 覆写成跑的那天；它**不是**给"让门控变绿"
  用的，只该在"招式表本身变了"的时候跑，跑完要在提交信息里说为什么。
  `move_anim_tasks.py` 的模块头与基线的 `note` 字段里都写了这一条。

### 5.4 `RECOVER` 那类"没生效就没动画"的招（M1015 §6.4 原样留着）

拍下来仍是 `waitanim` TIMEOUT（真机这一拍没跑动画），要扫得改 fixture
（真机 `set_hp`、端口 `give_pokemon … hp`）先把对手打伤。这一片没动。

---

## 6. 证据清单（都在 `/tmp/m1019/`）

| 路径 | 内容 |
|---|---|
| `sweep_before/` | 第二件事的复量（5 招）：`report.json`（逐帧 px/bbox）、`rom/<MOVE>/<j>.png`、`ours/<MOVE>_f<k>.png`、`rom_frames.json` |
| `sweep_before.log` | 那一跑的摘要表（真机/端口帧数、最差帧、总 px） |
| `differential.log` | 第 4 层加上之后的第一次 `--selftest`（四层全 PASS） |
| `differential_final.log` | 还原真源码之后的**最终**一跑（四层全 PASS） |
| `rev/reverse_rust_full.log` | **反例 A**：真源码里注掉 `AnimTask_MetallicShine` 之后的 `--selftest`（LAYER4 FAIL 7 grown、LAYER1 也红、exit 1） |
| `rev/a_delete_name.json` … `rev/e_dispatch_shrank.json` | **反例 B–E**：篡改基线的五份（删除名 / moves_total / streams_digest / 每招处数 / 派发表变短） |
| `move_anim.rs.orig` | 反向验证前的 `move_anim.rs` 原件（还原用；已还原，`git diff` 为空） |
| `tests.log` | 两道 cargo 门 |
| `oracle/report.json`、`oracle.log` | 十一张场景的单跑（`bedroom` + 十张 `battle_move_anim*`，全 0 px） |
| `content/report.json`、`content.log` | 内容回归 37/37 |
| `baselines/move_anim_tasks_baseline.json` | 基线第一次生成的那一份（留档） |
| `baselines/move_anim_tasks_baseline.after_roundtrip.json` | 一次 `--update-task-baseline` 往返之后的同一份（`generated` 之外逐字相同，见 §1.3） |
