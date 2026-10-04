# M1072 —— 按标签起动画的入口 + FUTURE_SIGHT 命中那一拍

日期：2026-10-04。仓库 HEAD `6bb10d55`（M1071 之后；改动留工作树，**不提交**）。
作业单 `.kimi-code/m1072-workorder.md`，规格 `.kimi-code/m1051-spec.md` **§1**
（它给的 `battle_scripts_1.s` 行号是旧值，本片逐行核过，见 §1；它的
"第 4 层 `missing_names` 少 1 个 / `covered_sites` +1" 那条验收口径**实测不成立**，
见 §5.1）。原作参考只读 `/Users/liuyanghe02/develop/pokefirered`。

**状态：四步（播放入口）+ FUTURE_SIGHT 的落地那一拍都落地；门控见 §4。**
`EFFECT_DOOM_DESIRE` 的映射按作业单留给下一片。

## 1. 原作依据（逐行，本片自己核过的行号）

| 行 | 内容 |
|---|---|
| `data/battle_scripts_1.s:3469-3476` | `BattleScript_FutureAttackAnimate::`（:3469）→ `adjustnormaldamage2`（:3470）→ :3471 按 `cMULTISTRING_CHOOSER` 分岔 → **`:3472 playanimation BS_ATTACKER, B_ANIM_FUTURE_SIGHT_HIT`** → `goto BattleScript_DoFutureAttackHit`（:3473）→ :3474 `BattleScript_FutureHitAnimDoomDesire::` + **`:3475 playanimation BS_ATTACKER, B_ANIM_DOOM_DESIRE_HIT`** |
| `data/battle_scripts_1.s:3477-3484` | 动画**之后**才走 `effectivenesssound` / `hitanimation BS_TARGET` / `waitstate` / `healthbarupdate` / `datahpupdate` / `resultmessage` / `waitmessage` / `tryfaintmon BS_TARGET` |
| `data/battle_scripts_1.s:3492-3499` | Miss 支路 `BattleScript_FutureAttackMiss`：`pause` + miss 文案，**没有** `playanimation`（本片不接动画的那一支） |
| `data/battle_anim_scripts.s:10804-10822` | `General_FutureSightHit`：首句 `createvisualtask AnimTask_SetAnimTargetToBattlerTarget, 2`；之后 `monbg 3` / `playsewithpan 182` / psychic 背景 / `setalpha` / `AnimTask_ShakeMon 4,0,15` + `AnimTask_ScaleMonAndRestore` / `AnimTask_ShakeMon 4,0,24` / 收尾 |
| `data/battle_anim_scripts.s:10824-…` | `General_DoomDesireHit`（孪生标签，下一片的映射） |
| `data/battle_anim_scripts.s:412-413` | `gBattleAnims_General` 的 id 表：`B_ANIM_FUTURE_SIGHT_HIT → General_FutureSightHit`、`B_ANIM_DOOM_DESIRE_HIT → General_DoomDesireHit` |
| `src/battle_script_commands.c:3849-3889` | `Cmd_playanimation`：`gActiveBattler = GetBattlerForBattleScript(操作数)`，`BtlController_EmitBattleAnimation` |
| `src/battle_controller_player.c:2833` | `TryHandleLaunchBattleTableAnimation(gActiveBattler, gActiveBattler, gActiveBattler, animationId, argument)` —— 三个 battler 参数**是同一个** |
| `src/battle_gfx_sfx_util.c:230-231` | `gBattleAnimAttacker = atkBattler; gBattleAnimTarget = defBattler;` —— 结合上一行的调用点（三个参数是同一个 battler）可知：一般表动画起手 **attacker == target == `playanimation` 的那个 battler** |
| `src/battle_anim_utility_funcs.c:935-939` | `AnimTask_SetAnimTargetToBattlerTarget`：`gBattleAnimTarget = gBattlerTarget;` + `DestroyAnimVisualTask(taskId);`（同一回调里销毁） |
| `src/battle_anim.c:162-198` | `ClearBattleAnimationVars` 把 `gAnimMovePower = 0`；`playanimation` 走的 `EmitBattleAnimation` 不带威力 ⇒ 一般表脚本里的 `gAnimMovePower` 是 0 |

⇒ 结论：**落地那一拍放的是"一般表"的标签动画**（不是招式动画）。它的 anim attacker
是 `BS_ATTACKER`（用招方）；anim target 起手被填成**同一个** battler，靠脚本第一句
`AnimTask_SetAnimTargetToBattlerTarget` 掰到 `gBattlerTarget`（这一拍的受击方）。
端口没有 `playanimation` 这一拍、也没有那个全局，于是把"掰 target"表达成
`MoveAnim::from_label` 的构造参数。

## 2. 逐条改动

### 2.1 `MoveAnim::from_label`（`crates/firered-app/src/move_anim.rs:3924-4058`）

* `MoveAnim::new` 的内核抽成私有 `from_entry(db, entry, entry_name, seed_src, attacker_is_player, target_is_player, turn)`
  —— `seed_src` 就是 rng 种子的哈希源（招式名 / 标签名），其余逐字不变；
  `new` 变成一层薄封装（`entry_name` 仍取 `moves[name].entry`）。
* 新增 `pub fn from_label(db, label, attacker_is_player, target_is_player, turn) -> Option<MoveAnim<'a>>`：
  `db.label(label)?` 取脚本、`entry_name = label`、种子哈希标签名。
  `target_is_player` 的含义在 doc 里写明是"脚本第一句重定向**之后**的
  `gBattleAnimTarget`"（依据 `battle_gfx_sfx_util.c:230-231` +
  `battle_anim_utility_funcs.c:935-939`）。

### 2.2 `cmd_createvisualtask` 的即时查询臂（`move_anim.rs:6954-6969`）

新增一支 `else if name == "AnimTask_SetAnimTargetToBattlerTarget"`：**不写 args、
不 push task、`pc += 1` 就 return**（原作这一句在同一回调里就销毁，没有任何等待量）。
注释写清"端口没有全局 anim target，重定向由构造参数表达"。
改前这一句落进 `other =>` 兜底：`last_task_default = true` + `Fixed{total: 25}`
（`DEFAULT_SPRITE_LIFETIME`），既凭空多一个 25 帧 task、又被 L4 审计记成"未实现"。

### 2.3 `pending_anim` 改枚举（`battle.rs:1335-1357`、`:2947`、`:5714-5747`、`:6373-6377`）

* 新 `enum PendingAnim { Move { name, attacker_is_player, power }, Label { label, attacker_is_player, target_is_player } }`。
* 字段 `pending_anim: Option<(String, bool, Option<u16>)>` → `Option<PendingAnim>`。
* `StrikeBeat::Anim` 闸门臂 `match &pending` 分派：`Move` → `start_move_anim`，
  `Label` → `start_label_anim(label, …, None)`；消息打印机闸（`message_typed` + 按键
  加速）那段逐字不动。
* `Step::Attack` 臂改成构造 `PendingAnim::Move`（语义不变）。

### 2.4 `Step::PlayLabelAnim` + `Battle::start_label_anim`（`battle.rs:2339-2349`、`:6477-6499`、`:16410-16435`）

* 新 `Step::PlayLabelAnim { label: &'static str, attacker_is_player: bool, target_is_player: bool }`
  （`Step` 没有 `Debug`，断言按字段匹配，m1045 §4.3）。
* 处理臂放在 `Step::Attack` 臂旁边：消息已打完就直接
  `start_label_anim(label, attacker, target, None)`、然后 `self.strike = Some(StrikeBeat::Anim)`；
  **不设** `strike_show_side` / `pending_hit`，也不改盒子里的字（"took the … attack!"
  那页继续挂着，原作这里也没有新台词）。`else` 分支（消息还没打完）才落
  `PendingAnim::Label` —— 与 `Step::Attack` 同样的打印机闸；落地这一拍实际永远走
  直接起那支（见 §5.2）。
* `start_label_anim(label, anim_attacker_is_player, anim_target_is_player, power)` 紧挨
  `start_move_anim`：`MoveAnim::from_label` + 同样的 `anim.species`；
  `power` 为 `None` 时 `move_power = 0`（原作一般表动画的 `gAnimMovePower` 就是 0，
  `battle_anim.c:162-198`），不像 `start_move_anim` 那样回落到招式表。

### 2.5 落地那一拍 push（`battle.rs:14902-14916`）

`adjustnormaldamage2` 写完 `struck_side.hp` 之后（`tryfaintmon` 之前，与原作
`:3472` 的位置一致）push：

```rust
steps.push(Step::PlayLabelAnim {
    label: "General_FutureSightHit",
    attacker_is_player: shot.attacker_is_player,
    target_is_player: !shot.attacker_is_player,
});
```

即 anim attacker = `BS_ATTACKER`（用招方）、anim target = 受击方（脚本第一句掰过去的
那个 battler）。**Miss 支路（`:3492`）不加** —— 原作那条路没有 `playanimation`。
`move_anim` 的 `rng` 是那个"字符串哈希 + turn"的固定种子（与战斗 rng 无关），
新 Step 一次 `rng.next` 都不抽（§4 的单腿就是钉这个）。

## 3. 单测（4 支新的，app 1588 → **1592**；data 325 不动）

| 测试 | 位置 | 钉住什么 |
|---|---|---|
| `move_anim::tests::the_future_sight_hit_plays_from_its_label` | `move_anim.rs:11211` | `from_label("General_FutureSightHit", true, false, 0)` 命中、`script_label()` 是标签；跑完 **155 帧**（末帧 `end`）、`ShakeMon` 两段各在 `ANIM_TARGET` 上走 36 次 +4、`sfx_log` 逐笔 `(1,182,-64) (37,177,63) (46,177,63)`、**整条脚本没有任何 `default_lifetime` 的 spawn**、结束时 0 sprite / 0 task；再按镜像朝向 `(false, true)` 跑一遍：同样 155 帧、36 次抖动落在**玩家**腿上（钉住 target 由构造参数决定） |
| `move_anim::tests::the_target_redirect_leaves_no_task_in_the_doom_desire_label` | `move_anim.rs:11274` | `General_DoomDesireHit` 同样不把 `AnimTask_SetAnimTargetToBattlerTarget` 记成 task；它的第一条 spawn 是 `gSimplePaletteBlendSpriteTemplate`（改前那个 25 帧兜底占的就是这一格）。注：该脚本里的 `AnimTask_DoomDesireLightBeam` **仍是** declared default，那是 M1048 §5 的旧账 |
| `battle::tests::the_future_sight_landing_plays_its_own_label_anim` | `battle.rs:36989` | 三回合末那一拍：落地页的**下一步**就是 `Step::PlayLabelAnim { "General_FutureSightHit", true, false }`；逐帧跑完这一拍，`move_anim` 只出现**一段**（首帧的标签是 `General_FutureSightHit`，155 帧，帧 365..519），菜单在动画结束之后才回来（实测这一拍 301 → 587，共 286 帧；动画之外的时间是落地页自己的节拍 + 收尾的 64 帧） |
| `battle::tests::a_missed_future_sight_blast_plays_no_animation` | `battle.rs:37087` | Miss 支路：走种子直到落地那次 `accuracycheck` 未命中（FUTURE_SIGHT 命中率 90%，`move_hits` 的 `rng.next(100)`），此时计划里**没有** `PlayLabelAnim`、落地页之后是 "attack missed!" 页，逐帧直到回菜单**一次动画都没起** |

（`script_label()` 会跟着 `call` 走进被调用的标签里 —— 例如 `SetPsychicBackground`
那一小段 —— 所以逐帧断言取的是**动画首帧**的标签，而不是每一帧。）

## 4. 门控（全部本片实测；日志 `/tmp/m1072/gates/`）

| 门 | 命令 | 结果 | 证据 |
|---|---|---|---|
| app 单测 | `cargo test -p firered-app --lib` | **1592 passed / 0 failed / 11 ignored**（基线 1588 + 4 支新的） | `/tmp/m1072/gates/app_tests_first.log` |
| data 单测 | `cargo test -p firered-data --lib` | **325 passed / 0 failed**（不动） | `/tmp/m1072/gates/data_tests_first.log` |
| 招式动画四层自检 | `python3 scripts/move_animation_differential.py --selftest` | **四层全 PASS**：L1 `356 moves, frames + SFX identical`；L2 30 招对 `.s`；L3 347 个 song id；L4 `576 sites implemented, 155 missing / 109 names (111 moves)` —— 与 M1051 逐项相同（**没有** `--update-task-baseline`）。`dispatch_exact` **56 → 57**（多认了这一支，见 §5.1） | `/tmp/m1072/gates/selftest_first.log` |
| 内容回归 | `python3 scripts/content_regression.py` | **40/40 pass**、exit 0（79.6 s） | `/tmp/m1072/gates/content/report.json` |
| 视觉 oracle | `python3 scripts/visual_oracle.py` | **79/79 pass**、`strict_ok`、`calibration_ok`、`needs_review` 空（970.9 s）；唯一非零仍是 `battle_transition_trainer` **2 px**（worst frame 73，M1007 的老账），其余 78 张 0 px（`diff_pixels_no_exclude` 的非零都在既有排除带里） | `/tmp/m1072/gates/oracle/report.json` |
| 单腿 m21 | `playthrough_frlg.py --from m20_silph_co --until m21_marsh_badge` | **PASS**：`reached ["m21"]`、8 战 / 0 白屏、**48.9 s** | `/tmp/m1072/gates/leg-m21.log` |
| 单腿 m22 | `playthrough_frlg.py --from m21_marsh_badge --until m22_surf_hm` | **PASS**：`reached ["m22"]`、19 战 / 2 白屏、**745.0 s**（白屏与 M1051 同段同数，Route 12 南段那关骰子，M1050 §3） | `/tmp/m1072/gates/leg-m22.log` |
| 并行门 | `playthrough_parallel.py --jobs 8 --budget 700 --plan scripts/playthrough-plan.json` | **34 段 / 29/29 里程碑 PASS**、`failed: []`、最慢段 **741.5 s**、整趟 **1187.1 s**、**723 战 / 18 白屏**（与 M1071/M1070 逐项相同） | `/tmp/m1072/gates/parallel/first-clear-report.json` |
| 电池 | `bash scripts/battery.sh --out /tmp/m1072/battery` | **22 阶段全 PASS、总时长 47 分 41 秒、exit 0**（app **1592**/0 failed/11 ignored、data 325、内容 40/40、oracle 931 s、playthrough 段 29/29 里程碑、其余全绿） | `/tmp/m1072/battery-run.log` |

## 5. 判断分歧、口径与遗留

### 5.1 "第 4 层 `missing_names` 少 1 个、`covered_sites` +1" 不成立（实测）

规格 §1 的验收把 `AnimTask_SetAnimTargetToBattlerTarget` 当成"招式脚本可达"的名字，
实测不是：这个名字只出现在**一般表**的两条标签里（`General_FutureSightHit` /
`General_DoomDesireHit`），而 L4 的口径（`scripts/move_anim_tasks.py`）只从
`assets/move_anims.json` 的 **moves** 表出发跟 `call`/`goto` 走 —— 没有哪一招能走到
那两条标签。实测三组数：

| | `dispatch_exact` | `covered_sites` | `missing_sites` | `missing_names` |
|---|---:|---:|---:|---:|
| 改前（HEAD 的 interpreter） | 56 | 576 | 155 | 109 |
| 改后（本片） | **57** | 576 | 155 | 109 |

也就是说：这一支的"从兜底变成实现"只有 `dispatch_exact`（解释器认得的名字表）
看得见，L4 的招式口径看得见的数是 0 变化 —— **层仍然 PASS**（既没长、也没过期），
按作业单的要求**没有**动冻结基线。这不是放水：这一支的"不再落 25 帧兜底"由 §3 的
两支 move_anim 单测逐条钉住（`spawn_log` 里不再有 `default_lifetime`）。

### 5.2 `PendingAnim::Label` 那一支的取舍

作业单说处理臂"**不设** `pending_anim`"。本片落地的是：消息已打完时直接起动画
（落地这一拍**永远**走这支 —— 上一步 `Step::ShowTextPage` 的节拍要求打印机结束，
`resolving_beat_done` 的 `pass_beat` 例外只给 `Step::ExpBar`），消息没打完时才落
`PendingAnim::Label`。这么写有两个原因：① 与 `Step::Attack` 臂的打印机闸同形（真
遇到快进/边界时行为一致）；② `PendingAnim::Label` 因此是**被构造的**变体 —— 否则
`dead_code` 会报 `variant Label is never constructed`（实测 rustc 1.95 会报）。
`cargo check -p firered-app --lib` 对新增代码没有新增任何警告（`variant …` 那一族
一条都没多）。

### 5.3 血条在动画前已更新（**本片不动**）

落地那一拍的 HP 是在 `plan_turn` 里直接写掉的，动画跑的整段时间里血条**已经在新值
上**（M1048 §6.3 的既有偏差）。作业单明说不要顺手修；本片没碰。要把 HP 写推迟到
"Bar 拍"是另一片的事（会动到 `faint_followup` 的时机与多条腿）。

### 5.4 遗留

1. **`EFFECT_DOOM_DESIRE` 的映射**：`firered-data/src/battle.rs` 的效果表里仍只有
   `EFFECT_FUTURE_SIGHT`（`MoveEffect::FutureSight` 分支 + `FutureShot` 是共用的，所以
   映射一加、`General_DoomDesireHit` 这条标签就能用同一个 Step 接口接上；
   落地那处现在写死 `"General_FutureSightHit"`，下一片要按 `move_name` 分岔）。
2. **`General_DoomDesireHit` 里的 `AnimTask_DoomDesireLightBeam`** 仍是 L4 的
   declared default（`docs/regression-m1048 §5` 的旧账）。
3. **落地那一拍没有建模 `hitanimation`/`resultmessage`**（原作 :3477-3483）：本片只补了
   `playanimation` 这半拍，受击抖动/结果文案仍是 M1048 时的样子（单打没有 oracle 场景
   可比这一拍，见规格 §附 3）。
4. 端口对"一般表动画"的 `monbg`/`blend` 等命令沿用既有解释器；`monbg 3`
   （`ANIM_DEF_PARTNER`）在单打是空效果，按作业单**没有**为它加代码。

## 6. 证据

| 路径 | 内容 |
|---|---|
| `/tmp/m1072/gates/app_tests_first.log`、`data_tests_first.log` | 单测 |
| `/tmp/m1072/gates/selftest_first.log` | 四层自检 |
| `/tmp/m1072/gates/content/report.json` | 内容回归 40/40 |
| `/tmp/m1072/gates/oracle/` | oracle（79 场景严格）证据 |
| `/tmp/m1072/gates/leg-m21.log`、`leg-m22.log` | 两条单腿 |
| `/tmp/m1072/gates/parallel/` | 并行门 |
| `/tmp/m1072/battery-run.log`、`/tmp/m1072/battery/` | 电池 22 阶段 |

（`/tmp` 会被清空；本页的数字就是仓库里的那份。）

## 7. 构建时间线（哪道门跑在哪个二进制上）

* release（`cargo build --release --features debug-server -p firered-app`）在改完代码
  后一次建成（17.3 s，无待编译），内容回归、oracle、两条单腿、并行门、电池都跑在
  **这份二进制之后的树**上。
* oracle 跑完之后只改过**注释里的两处行号**（`battle_gfx_sfx_util.c` 231-232 → 230-231、
  `Cmd_playanimation` 3845-3894 → 3849-3889）—— 编译产物不含注释、行为逐字节等价；
  它之后的单腿/并行/电池各自把 release 重编了一次（mtime 变了就会重编），编的是同一份
  **行为等价**的源码。三次重编都发生在门自己的进程里、没有并发写 `target/release`
  （M1071 那次"release 被重建端走"的假红没有出现：全程只有一道门在跑）。
* 唯一一次临时探针（`M1072PROBE` 那行 `println!`）只跑过一次 debug 单测、随即删除，
  没有进 release。

