# M867 — 按原作修战斗消息流（`attackstring` / `waitanimation` / `resultmessage`），Water Gun 进 oracle 门控

日期：2026-09-21。范围：`crates/firered-app/src/battle.rs`（消息链 + 单测）、
`crates/firered-app/src/game.rs`（受影响的既有测试的帧预算）、
`scripts/visual_oracle.py`（Water Gun 进 `SCENES`）、
`scripts/{frlg,playthrough_frlg,content_regression}.py`（驱动脚本的战斗帧预算）、
`scripts/battery.sh` + `docs/TEST_REGRESSION.md`（场景数 44 → 45）、
`docs/regression-m867/`（证据）。**没有**动 `move_anim.rs` / 招式动画数据。

## 0. 缺口（M866 §8 记下的）

Water Gun 场景画面 **0 px**、但消息框 549 px 红：端口把招式名和效果文字塞在同一行，
而且没有 `waitanimation`——战斗流程按消息时钟推进，把动画提前杀掉（端口实机的
`Move_WATER_GUN` 只走到第 61 帧）。两条都影响每一场战斗。

## 1. 原作那条链（逐条读出来）

`data/battle_scripts_1.s:248-272`（`BattleScript_HitFromAtkString` 起的整段）：

```
BattleScript_HitFromAtkString::
	attackstring            ← 印 "{攻方} used\n{招式}!"，随即 gBattlescriptCurrInstr++（不等）
	ppreduce
BattleScript_HitFromCritCalc::
	critcalc / damagecalc / typecalc / adjustnormaldamage
BattleScript_HitFromAtkAnimation::
	attackanimation         ← 把动画请求丢给攻方的 controller（异步），随即 ++
	waitanimation           ← 阻塞到 gBattleControllerExecFlags == 0（= 动画脚本跑完）
	effectivenesssound      ← 效果音（20→SUPER、5→NOT_VERY、其它→EFFECTIVE）
	hitanimation BS_TARGET  ← 挨打方的抖动
	waitstate               ← 等它抖完
	healthbarupdate BS_TARGET ← 发出血条任务
	datahpupdate BS_TARGET  ← 阻塞到 controller 的 exec 标志清掉（= 血条走完）
	critmessage             ← "A critical hit!"（会心时）
	waitmessage B_WAIT_TIME_LONG
	resultmessage           ← 效果文字（见下）
	waitmessage B_WAIT_TIME_LONG
	seteffectwithchance / tryfaintmon BS_TARGET
```

命令实现：

| 命令 | 行 | 语义 |
|---|---|---|
| `Cmd_attackstring` | src/battle_script_commands.c:1108-1120 | `PrepareStringBattle(STRINGID_USEDMOVE, …)` 之后**立刻**推进（消息由 controller 自己印） |
| `Cmd_attackanimation` | :1662-1700 | 把 `BtlController_EmitMoveAnimation` 发给攻方并 `MarkBattlerForControllerExec`，立刻 ++；`MOVE_RESULT_NO_EFFECT` 时不发动画而是 `BattleScript_Pausex20` |
| `Cmd_waitanimation` | :1702-1706 | `if (gBattleControllerExecFlags == 0) gBattlescriptCurrInstr++;` |
| `Cmd_healthbarupdate` | :1730-1743 | 发血条任务、`gBattlescriptCurrInstr += 2` |
| `Cmd_datahpupdate` | :1745-1800+ | 先把 `gBattleControllerExecFlags` 等空（血条走完），再落 HP |
| `Cmd_resultmessage` | :1930-2017 | 按 `gMoveResultFlags` 选字符串：命中/保护/闪避走 `gMissStringIds`、`MOVE_RESULT_SUPER_EFFECTIVE` → `sText_SuperEffective`、`NOT_VERY` → `sText_NotVeryEffective`、`DOESNT_AFFECT` → `sText_ItDoesntAffect`…；**普通命中什么都不印**（`MSG_DISPLAY = 0`），"used MOVE!" 那行留在屏幕上 |

字符串（src/battle_message.c）：

| 字符串 | 行 | 文本 |
|---|---|---|
| `sText_AttackerUsedX` | 421 | `"{B_ATK_NAME_WITH_PREFIX} used\n{B_BUFF2}"`（`{B_BUFF2}` = 招式名 + "!"） |
| `sText_AttackMissed` | 65 | `"{B_ATK_NAME_WITH_PREFIX}'s\nattack missed!"` |
| `sText_ItDoesntAffect` | 70 | `"It doesn't affect\n{B_DEF_NAME_WITH_PREFIX}…"`（**防守方**名字 + 省略号） |
| `sText_NotVeryEffective` | 318 | `"It's not very effective…"`（一行，**没有** "!"） |
| `sText_SuperEffective` | 319 | `"It's super effective!"` |

失手的路（`BattleScript_PrintMoveMissed`，:276-282）同一条：`attackstring` → `pause`
→ `resultmessage`（印 miss 串）→ `waitmessage`；**没有** `attackanimation`。

**一个重要的实测发现**：oracle 用的那份 savestate 里这场战斗是**教学战**
（`trainerbattle_earlyrival … RIVAL_BATTLE_TUTORIAL`，
data/maps/PalletTown_ProfessorOaksLab/scripts.inc:333 → `BATTLE_TYPE_FIRST_BATTLE`），
它在玩家第一次命中之后就被 Oak 的教学台词接管：探针的 340 帧 dump 里，消息框从
index 293 起打的是 `gText_InflictingDamageIsKey`（"OAK: Inflicting damage on the foe
is the key to any battle."，src/battle_message.c:510，由
battle_controller_oak_old_man.c:721 的 `PrintOakText_*` 印出）——也就是说**这场
战斗里 `resultmessage` 永远不会出现**（§6 会说这对门控意味着什么）。

## 2. 端口对照表（改前 → 改后）

| 原作 | 端口改前 | 端口改后 |
|---|---|---|
| `attackstring`：`"{攻方} used\n{招式}!"` | 一行塞两件事：`["{攻方} used", "{招式}! It's not very effective!"]` | **只印招式名**：`["{攻方} used", "{招式}!"]` |
| `attackanimation` + `waitanimation` | 动画只是"被顺手换掉"：下一个 `Step::Attack` 的 `start_move_anim` 直接盖掉，消息时钟（A 键或 60 帧）一到就推进 | 新增打击链：动画脚本没跑完就**卡在这一步**（按键也不推进，照 `waitanimation` 不等 `gMain.newKeys`） |
| `hitanimation` + `waitstate` + `healthbarupdate`/`datahpupdate` | 动画结束时血条/抖动开始，但**脚本不等它们** | 链的第二拍：等 `hit_anim` 与 `hp_anim` 都落定 |
| `critmessage` | 计划里是独立的 `Step::ShowText("A critical hit!")`，位置在攻击步**之前** | 没动（见 §8） |
| `resultmessage` | 和招式名挤在一行、且立刻出现 | 链的第三拍：**动画和血条都落定之后**才换成效果行；普通命中不换（保持 "used MOVE!"） |
| 无效果/失手 | `["It doesn't affect", "{攻方}..."]`（用错名字、三个句点） | `["It doesn't affect", "{防守方}…"]`（照 `sText_ItDoesntAffect`） |

## 3. 落地（代码）

`crates/firered-app/src/battle.rs`：

* 新枚举 `StrikeBeat { Anim, Bar, Printed }` 与两个字段：
  `strike: Option<StrikeBeat>`（打击链走到哪一拍）与
  `strike_result: Option<Vec<String>>`（`resultmessage` 那行，普通命中为 `None`）；
* `apply_step_text` 的 `Step::Attack` 分支：消息改成
  `vec![format!("{name} used"), format!("{}!", move_label(move_name))]`，
  并按 `missed` / `eff_x10` 填 `strike_result`（5 → `"It's not very effective…"`、
  20 → `"It's super effective!"`、0 → `["It doesn't affect", "{防守方}…"]`、
  失手 → `["{攻方}'s", "attack missed!"]`、其它 → `None`），
  最后把 `self.strike = Some(StrikeBeat::Anim)`；
* `apply_step_text` 开头把 `strike` / `strike_result` 清空（每一步都重新开始，
  攻击步是唯一会设它们的）；
* `BattlePhase::Resolving` 的通用推进**之前**加了这一帧的打击链处理：
  `Anim` 等 `move_anim`，`Bar` 等 `hp_anim`/`hit_anim`，落定后换消息
  （`typed_frames = 0`，让打字机从头走）并把 `t` 归零，之后才轮到原来的
  "按键或 60 帧"推进。

效果：

* 招式行的第二行不再有别的字（§6 的 549 px 消失）；
* 动画不再被下一步顶掉——端口实机的 `Move_WATER_GUN` 现在跑到脚本自己的
  117 帧（`a_second_strike_waits_for_the_first_animation` 把这条钉住）；
* 效果文字是它自己的消息，且在动画 + 血条之后。

## 4. 单测（3 条新的）

`crates/firered-app/src/battle.rs`：

| 测试 | 钉住什么 |
|---|---|
| `the_attack_line_names_only_the_move` | 招式行是 `["{攻方} used", "EMBER!"]`，效果文字只进 `strike_result` |
| `the_result_line_waits_for_the_animation` | 按 A 也不推进（`waitanimation`）；效果行在动画 + 血条之后才换；换完仍在同一步，一次 A 才走到下一步 |
| `a_second_strike_waits_for_the_first_animation` | 第一步跑着时，第二步的动画（`Move_TACKLE`）**一帧都不出现**；第一步的动画也不会越过自己的步 |

另外把既有测试里"按消息时钟算"的帧预算改大（**断言一条没动**，只动预算）：
`game.rs` 的 `finish_turn` 80 → **600**（一个回合现在是两边打击链的和）、
`champion_beaten` 3000 → **12000**（冠军战全队 + 升级盒页面）、
`league_ladder_to_champion` / `silphco_pads_rival_and_lapras` /
`warehouse_sapphire_and_move_tutor` / `route22_rival_and_giovanni` 的 3000 → 12000、
`a_battle_fades_out_*` 80 → 600、`a_trainer_loss_*` 的第二场 400 → 3000、
`trainer_ai_picks_better_move` 40 → 600、`the_move_anims_*` 的 `pump_frames` 90/120 → 400、
`battle.rs::natural_cure_on_switch_out` 的 6 → 600。

**驱动脚本的预算同样要抬**：`scripts/frlg.py` 的 `battle_loop` 默认 200 → **700**、
`frlg.py` 里两条走路/诱捕路径的 `battle_loop` 1200 → **6000**
（`nav_to` 撞上野怪、`catch_mon` 的软化回合）、
`scripts/playthrough_frlg.py` 里的 400/600/900 → **900/1200/1600→5000/6000**、
`scripts/content_regression.py` 的 200/400 → 700/900。

为什么是这些数：一个回合现在是**两边打击链的和**（动画 + 血条 + 60 帧的消息拍，
实测约 200~400 帧/次出招），而 playthrough 在 m10 有一段"ODDISH 打 ODDISH"的
练级（毒粉对毒属性无效、吸取互相回血），一战能拖一百多回合。三次迭代的实测：

| 版本 | 结果 | 时长 |
|---|---|---|
| 全旧预算 | playthrough **FAIL**（`m10_cascade: battle did not finish in budget — at Route24 (4,23)`） | 595s |
| 只抬 playthrough 的调用点（1600/5000） | 仍 **FAIL**（失败的那次是 `frlg.py` 里 1200 的那条路，帧数没变，所以墙钟也没变） | 595s |
| playthrough 调用点 + `frlg.py` 的两条 1200→6000 | **PASS** | 13 分 14 秒 |

（失败时靠 playthrough 的 `protocol.jsonl` 数出"最后一次战斗连续处于 battle 模式的
状态数 = 1203"，正好是那一处 1200 的预算——这是定位到具体调用点的办法。）

## 5. Water Gun 场景的逐帧数字

**注册进 `SCENES`**（45 个场景），捕捉帧还是动画第 44 帧（`MOVE_ANIM4_FRAME = 44`）：

```
[compare] bedroom: 0.0% (0px) ... -> pass
[compare] battle_move_anim: 0.474% (182px) ... -> pass
[compare] battle_move_anim_growl: 0.0234% (9px) ... -> pass
[compare] battle_move_anim_sting: 0.0% (0px) ... -> pass
[compare] battle_move_anim_watergun: 0.0% (0px) offset=[0, 0] bbox=None -> pass
```

`python3 scripts/visual_oracle.py --scenes bedroom,battle_move_anim_watergun
--output <空目录>` **exit 0**（M866 时同一帧是 549 px / needs_review）。

后来几帧的横向扫（同一驱动，只改 `MOVE_ANIM4_FRAME`）：

| 动画帧 | diff | bbox | 那一帧台上是什么 |
|---:|---:|---|---|
| **44（门控帧）** | **0 px** | — | 水柱（`gWaterGunProjectileSpriteTemplate`，第 7 帧出生）+ 消息框 |
| 70 | 113 px | `[171,37,196,68]` | 三只水滴 |
| 99 | 28 px | `[158,63,195,74]` | 三只水滴 |
| 100 | 26 px | `[158,63,195,74]` | 三只水滴 |
| 101 | 19 px | `[158,66,194,74]` | 三只水滴 |

两个要点：

1. **消息框在所有这几帧都是 0 px**（残差 bbox 的 y 全 < 75，消息框在 y ≥ 100）——
   本轮的链（招式行 + 效果行 + 等动画）是过的；
2. 残差全在**水滴自己的像素**上，而且看得出是**差一帧**：拿 ROM 的探针 dump
   （`rom_watergun_probe.tsv`，本轮的 340 帧版）对齐——

   | 事件 | ROM（dump index → 动画帧） | 端口（自己的帧号） |
   |---|---|---|
   | 动画开始 / 结束 | 119 → 241（**123 帧**） | 第 1 → **117 帧** |
   | 水柱出生 / 消失 | 第 7 / 第 46 帧 | 第 7 / 第 46 帧 ✓ |
   | 水滴 #1/#2/#3 出生 | **48 / 60 / 72** | **47 / 59 / 71** ← 差一帧 |
   | 消息框换成教学台词 | index 293（动画帧 174） | 不适用（端口是普通战斗） |

   也就是水柱段完全对齐（第 44 帧 0 px 就是这个原因），但**过 `waitforvisualfinish`
   那道边界之后水滴早一帧**（`Move_WATER_GUN` 第 6362 行的 `waitforvisualfinish`
   → 第 6365 行第一只水滴），于是三只水滴整段飞行/抖动都比 ROM 快一帧，
   在"水滴自己的像素"上留下十几到一百像素的差。这是**动画解释器过
   `waitforvisualfinish` 的边界差一帧**（M857 的脚本模型，不是本轮的链），
   见 §8。

## 6. 电池（全量）

`bash scripts/battery.sh --out /tmp/m867-battery --rom-sav /private/tmp/m851b/rom.sav`：

| 阶段 | 结果 | 耗时 |
|---|---|---|
| app_tests | PASS（**1314 passed / 0 failed / 10 ignored**） | 49s |
| data_tests | PASS（**313 passed**） | 2s |
| web_check | PASS | 0s |
| content | PASS（37/37） | 47s |
| **oracle（45 场景，严格）** | **PASS**（`battle_move_anim_watergun: 0.0% (0px) bbox=None`） | 255s |
| **playthrough** | **PASS（13/13）** | **796s**（旧预算下 520s；一个回合现在是两边的链） |
| boot / title / menu | PASS | 24s / 69s / 40s |
| field_move / level_up / dex / evolution | PASS | 289s / 10s / 13s / 21s |
| coverage / coverage_calibrate | PASS | 2s / 6s |
| story_text / pokemon_data / trainers_data / field_moves_table / move_anim | PASS | 1s / 0s / 0s / 0s / 0s |
| blocking | REPORT（不当闸门） | 0s |
| **合计** | **exit 0** | **27 分 4 秒** |

收工条件里的那条命令（空目录、exit 0，证据 `oracle_accept.json`）：

```
$ python3 scripts/visual_oracle.py --scenes bedroom,battle_move_anim_watergun \
      --output /tmp/m867-accept
[compare] bedroom: 0.0% (0px) offset=[0, 0] bbox=None -> pass
[compare] battle_move_anim_watergun: 0.0% (0px) offset=[0, 0] bbox=None -> pass
EXIT=0
```

（另一条收工条件——`SCENES` 里 45 个场景的全量严格 oracle——在电池阶段里跑的是同一份
脚本：45/45 pass。）

## 7. 还欠的 / 不确定

* **`resultmessage` 没有 oracle 证据**：那份 savestate 是教学战，玩家的第一击之后
  Oak 的台词就接管了消息框（§1），所以真机上**看不到** "It's not very effective…"。
  本轮的 `resultmessage` 是按原作字符串/位置实现 + 单测钉住的，**没有逐像素门控**；
  要门控它需要另一场战斗的 savestate（野怪或普通训练家战）。
* **水滴的差一帧**（§5）：`waitforvisualfinish` 的边界，端口比 ROM 早一帧放行；
  同一个模型还让整段脚本短 6 帧（117 vs 123）。修它要回到
  `move_anim.rs` 里 `waitforvisualfinish` / 精灵回调销毁那一帧的先后顺序
  （ROM 是 `AnimateSprites` → `RunTasks` → `RunAnimScriptCommand`，销毁发生在
  脚本回调**之后**的那一帧还是同一帧要再核）。
* **会心一击的位置**：原作的 `critmessage` 在血条之后、`resultmessage` 之前；
  端口的 `Step::ShowText("A critical hit!")` 在攻击步**之前**（消息先出）。这是
  既有实现，本轮没动（要改得给 `Step::Attack` 加字段并顺到所有 plan 构造点）。
* **失手/无效果的动画**：原作这两条路**不放**招式动画（失手直接 `resultmessage`，
  无效果走 `BattleScript_Pausex20`），端口仍然放（M583 的老行为）。
* **双重战斗**（`double_battle.rs`）有自己的一套消息代码
  （`self.messages.push("It's not very effective...".into())`），没跟着改。
* 训练师战后/替换等流程里的消息仍然按各自的步子走，本轮只动了打击链。
