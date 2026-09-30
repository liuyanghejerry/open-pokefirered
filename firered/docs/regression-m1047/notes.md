# M1047 —— 收尾"动画之前就失败"那一族：4 处纠错 + 宽扫出来的 35 处

日期：2026-10-01。仓库 HEAD `b17cc4ff`（M1046 已提交，工作树干净；本片只改
`crates/firered-app/src/battle.rs`：**39 处**失败支路从 `Step::Attack` 换成
"印台词 + 收拍"，**5 支新单测**，`firered-data` 与驱动一字未动）。
入口：M1046 §1.2（4 处被纠的判定）、§5（漏扫清单）、§6（坑）；作业单 M1047。

**一句话**：M1046 立好的判据（去参考仓库读该招的 `BattleScript_*`，看**失败跳转相对
`attackanimation` 的先后**）在本片用 20 行窗口重扫了一遍 `strike_inner`：
先是 4 处被纠的判定照同一手法拆掉，再把 M1046 §5 里"同形状但漏扫"的候选**逐条对原文**
清完——**39 处**换了写法；**10 个分支**经原文复核**不该动**（STOCKPILE /
MIST / SAFEGUARD / REFLECT / LIGHT_SCREEN / TRANSFORM 是靠**字符串表**选句子、
原作的 `attackanimation` 照跑；RAGE / DESTINY_BOND / ENDURE / PROTECT 原作**根本没有**
失败出口），另有 1 处（LOCK_ON）是端口自己的缺口。理由逐条见 §5。

**状态**：`cargo test -p firered-app --lib` **1528 / 0 / 11 ignored**（基线 1523 +
本片 5 支）、`-p firered-data --lib` **321**、内容回归 **37/37**、move_anim 四层
**ALL PASS**、oracle 13 场景 **0 px**、m21 单腿 **PASS**、并行 **21/21**（见 §4）。

---

## 1. 宽扫：口径、清单、结论

### 1.1 口径

`strike_inner` 的正文是 `battle.rs:9781-14089`（改前）。扫描脚本 `/tmp/m1047/scan.py`：

* **A（本片用的）**：正文里每个 `Step::Attack`，看它**后 20 行**内有没有失败台词
  （`But it failed!` / `It failed to make …` / `… blocked it!` / `… anchors itself …` /
  `But nothing happened` 等）→ 改前 **95 个 `Step::Attack`，43 个命中**，其中
  `:10144` 是**假阳**（那是 snatch 回放里 `position(|st| matches!(st, Step::Attack …))`
  的模式匹配，不是 push），有效候选 **42 个**。
* **B（更宽的兜底）**：`Step::Attack` 后 20 行内出现**任何** `return` → 79 个命中；
  多出来的那些是充电 / 混乱自伤 / 命中失败之类，**不是**失败出口，逐条看过没有漏网的
  失败台词（`Roar` 的 SUCTION_CUPS 行、`Memento` 的 guard 行、DAMP/STURDY/SOUNDPROOF
  三个能力挡板的行都是 B 扫出来、A 扫不到的，已一并复核）。

判据仍是 M1046 §1 的那条：**该支路的失败跳转落点里有没有 `attackanimation`**，
跳转在前 = 无动画 = 端口不该推 `Step::Attack`。

### 1.2 改掉的 39 处（改后行号 = `used_line` 那一行）

| # | 支路 | 端口（改后） | 原作（`data/battle_scripts_1.s`） | 失败跳转 < `attackanimation` |
|---|---|---|---:|---|
| 1 | CURSE 幽灵半（已中招） | `10365` | `BattleScript_GhostCurse` 1507-1526 | `cursetarget` **1516** < **1523** |
| 2 | CURSE 非幽灵半 | `10411` | `BattleScript_EffectCurse` 1478-1489 | `jumpifstat` **1485** < `CurseTrySpeed` **1489** |
| 3 | WISH | `10430` | `BattleScript_EffectWish` 2356-2361 | `trywish` **2357** < **2358** |
| 4 | SKILL_SWAP | `10446` | `BattleScript_EffectSkillSwap` 2495-2502 | `tryswapabilities` **2497** < **2498** |
| 5 | ROLE_PLAY | `10471` | `BattleScript_EffectRolePlay` 2344-2351 | `trycopyability` **2346** < **2347** |
| 6 | ROAR / SUCTION_CUPS | `10490` | `BattleScript_AbilityPreventsPhasingOut` 4073-4077 | 整段只有 `printstring`，无动画 |
| 7 | ROAR / 训练家队列空 | `10507` | `BattleScript_EffectRoar` 596-603 | `forcerandomswitch` **603**，脚本无动画 |
| 8 | PERISH_SONG | `10606` | `BattleScript_EffectPerishSong` 1566-1572 | `trysetperishsong` **1567** < **1568** |
| 9 | CONVERSION | `10662` | `BattleScript_EffectConversion` 661-666 | `tryconversiontypechange` **662** < **663** |
| 10 | MUD/WATER SPORT | `10723` | `BattleScript_EffectWaterSport` 2621-2630 | `settypebasedhalvers` **2625** < **2626** |
| 11 | IMPRISON | `10740` | `BattleScript_EffectImprison` 2507-2515 | `tryimprison` **2508** < **2509** |
| 12 | SNATCH | `10758` | `BattleScript_EffectSnatch` 2539-2546 | `trysetsnatch` **2540** < **2543** |
| 13 | MAGIC_COAT | `10776` | `BattleScript_EffectMagicCoat` 2388-2396 | `trysetmagiccoat` **2389** < **2392** |
| 14 | TRICK | `10823` | `BattleScript_EffectTrick` 2329-2337 | 三条跳转 **2330-2332** < **2333** |
| 15 | REFRESH | `10890` | `BattleScript_EffectRefresh` 2518-2523 | `cureifburnedparalysedorpoisoned` **2519** < **2520** |
| 16 | INGRAIN | `10907` | `BattleScript_EffectIngrain` 2375-2380 | `trysetroots` **2376** < **2377** |
| 17 | TORMENT | `11015` | `BattleScript_EffectTorment` 2138-2145 | `settorment` **2140** < **2141** |
| 18 | DISABLE | `11039` | `BattleScript_EffectDisable` 1182-1189 | `disablelastusedattack` **1184** < **1185** |
| 19 | ENCORE | `11066` | `BattleScript_EffectEncore` 1224-1233 | `trysetencore` **1228** < **1229** |
| 20 | NIGHTMARE | `11125` | `BattleScript_EffectNightmare` 1456-1462 | 三条跳转 **1459-1462** < `NightmareWorked` **1464** |
| 21 | PSYCH_UP | `11181` | `BattleScript_EffectPsychUp` 1789-1794 | `copyfoestats` **1790** < **1791** |
| 22 | RECYCLE | `11214` | `BattleScript_EffectRecycle` 2401-2406 | `tryrecycleitem` **2402** < **2403** |
| 23 | GRUDGE | `11231` | `BattleScript_EffectGrudge` 2530-2535 | `trysetgrudge` **2531** < **2532** |
| 24 | YAWN | `11328` | `BattleScript_EffectYawn` 2451-2458 | 四条跳转 **2452-2456** < **2457** |
| 25 | MEMENTO / 能力挡掉落 | `11349` | `BattleScript_AbilityNoStatLoss` 4079-4084 | 整段只有 `printstring` |
| 26 | MEMENTO / 判定失败 | `11361` | `BattleScript_EffectMemento` 2203-2209 | `trymemento` **2204** < **2206** |
| 27 | TAUNT | `11456` | `BattleScript_EffectTaunt` 2306-2312 | `settaunt` **2308** < **2309** |
| 28 | SPITE | `11507` | `BattleScript_EffectSpite` 1345-1355 | `tryspiteppreduce` **1350** < **1351** |
| 29 | MIMIC / 没得抄 | `11551` | `BattleScript_EffectMimic` 1130-1141 | `mimicattackcopy` **1136** < **1137** |
| 30 | MIMIC / 已经会了 | `11568` | 同上（`Cmd_mimicattackcopy` 的第二条 `T1_READ_PTR`，`battle_script_commands.c:7530-7546`） | 同上游 |
| 31 | MIMIC / 招式槽里没有 | `11586` | 同上（端口的槽位兜底，同样落 `ButItFailed`） | 同上游 |
| 32 | PAIN_SPLIT | `11605` | `BattleScript_EffectPainSplit` 1235-1251 | `painsplitdmgcalc` **1240** < **1241** |
| 33 | BELLY_DRUM | `11634` | `BattleScript_EffectBellyDrum` 1775-1781 | `maxattackhalvehp` **1776** < **1778** |
| 34 | CAMOUFLAGE | `11729` | `BattleScript_EffectCamouflage` 2793-2799 | `settypetoterrain` **2794** < **2795** |
| 35 | CONVERSION2 | `11768` | `BattleScript_EffectConversion2` 1274-1281 | `settypetorandomresistance` **1275** < **1276** |
| 36 | SOUNDPROOF 挡声音招 | `11876` | `BattleScript_SoundproofProtected` 4121-4127 | 整段只有 `printstring` |
| 37 | DAMP 挡自爆 | `11905` | `BattleScript_DampStopsExplosion` 4035-4039 | 整段只有 `printstring` |
| 38 | STURDY 挡一击必杀 | `11923` | `BattleScript_SturdyPreventsOHKO` 4029-4033 | 整段只有 `printstring` |
| 39 | SUBSTITUTE 失败 rider | `12559` | `BattleScript_EffectSubstitute` 1082-1094 | 失败值跳过 `SubstituteAnim` **1089**，`attackanimation` 在 **1092-1094** |

其中 **1/2/28/32/39** 是作业单点名的 **4 处纠错**（第 1 处是本片顺手补的
"幽灵半"同族：`GhostCurse` 的 `cursetarget` 同样在动画之前，作业单的 4 处里
只算了非幽灵半）；**6/7/25/36/37/38** 是宽扫 B 才捞到的（A 扫的台词表里没有它们的句子）。

### 1.3 列表口径的说明

* M1046 §5.2 点的名字一共 **28 个**（WISH / SKILL_SWAP / ROLE_PLAY / TRANSFORM /
  SPORT / IMPRISON / SNATCH / MAGIC_COAT / TRICK / RAGE / REFRESH / INGRAIN /
  TORMENT / DISABLE / ENCORE / SCREENS / PSYCH_UP / RECYCLE / GRUDGE / DESTINY_BOND /
  STOCKPILE / YAWN / BELLY_DRUM / CAMOUFLAGE / MIST / SAFEGUARD / TAUNT / CMD_*），
  本片改掉其中 **20 个**（WISH / SKILL_SWAP / ROLE_PLAY / SPORT / IMPRISON / SNATCH /
  MAGIC_COAT / TRICK / REFRESH / INGRAIN / TORMENT / DISABLE / ENCORE / PSYCH_UP /
  RECYCLE / GRUDGE / YAWN / BELLY_DRUM / CAMOUFLAGE / TAUNT），`CMD_*` 那类落成本片的
  36-38（能力挡板）；余下 7 个（TRANSFORM / RAGE / SCREENS / DESTINY_BOND / STOCKPILE /
  MIST / SAFEGUARD）经原文复核**不该动**，理由见 §5.1/§5.2。
* "SCREENS"（REFLECT/LIGHT_SCREEN）与 SAFEGUARD、MIST、STOCKPILE、TRANSFORM 是
  **字符串表**选句子，不是跳转——原作的 `attackanimation` 照跑（§5.1）。

---

## 2. 改法

统一手法与 M1046 §2 完全一致：把失败支路的 `Step::Attack { … }` 换成新增的
`used_line(b, attacker_is_player, &mv_name)`（`battle.rs:9799`，印
"X used MOVE!"），**成功支路保留 `Step::Attack`** —— 于是字面输出不变、动画闸门
（`StrikeBeat::Anim`）在失败支路上结构性地不再存在。

两类写法上的差别：

1. **纯 prologue 支路**（38 处）：`strike_inner` 前半段的
   `if matches!(move_effect(&mv), MoveEffect::X) { … return; }`。把 `Attack` 挪进
   成功分支、失败分支印 `used_line` 即可。
2. **damage pipeline 里的支路**（SUBTITUTE，39 号）：`Step::Attack` 在
   `battle.rs:13479` 那一段是**无条件**推的（match 之后），所以光换台词不够——失败
   分支必须 `return`，否则 pipeline 那一步照样开闸门。这是本片唯一的"光换台词不行"
   的支路（§6.2）。

`MIMIC` 一处要三份（`let failed_used = used_line(...)` 先算好，因为后面
`&mut b.player.moves` 的借用要活过整个块，见 §6.3）。

---

## 3. 单测（5 支，`battle.rs` `mod tests`）

照 M1046 的样板：`plan_player_move` + `assert_fails_without_a_strike`
（断言：脚本非空、该招**没有** `Step::Attack`、attack string 在、失败台词在、
`move_anim` 为空、1500 帧内回到菜单）。

| 单测 | 覆盖的支路 |
|---|---|
| `a_failed_curse_prints_and_ends_its_beat` | ① 幽灵半（GASTLY，目标已中招）+ ② 非幽灵半（攻防 +6、速度 -6） |
| `an_already_armed_move_prints_and_ends_its_beat` | 11 / 16 / 23 / 17 / 27 / 10 —— IMPRISON / INGRAIN / GRUDGE / TORMENT / TAUNT / MUD_SPORT（SNATCH、MAGIC_COAT 见 §6.4） |
| `a_move_with_nothing_to_work_on_prints_and_ends_its_beat` | 3 / 8 / 4 / 5 / 35 / 29 / 28 / 18 / 19 / 22 / 21 / 20 / 24 / 32 / 33 / 14 / 34 / 26 / 39（19 例，含 SUBSTITUTE 的失败 rider） |
| `a_failed_conversion_prints_and_ends_its_beat` | 9（要目标 `type_ids` 为空，单独一支） |
| `an_ability_guard_prints_and_ends_its_beat` | 36 / 37 / 38 / 6 / 7（SOUNDPROOF、DAMP、STURDY、ROAR 撞 SUCTION_CUPS、ROAR 队列空） |

**反向验证**（作业单要求至多一支）：把 SPITE 的 `Step::Attack` 临时挪回分支外，
`a_move_with_nothing_to_work_on_prints_and_ends_its_beat` 立刻红
（`no Step::Attack for SPITE: the ROM runs no attackanimation on this exit`），
改回即绿——断言不是空转。

**单测里钉住的证据**（脚本形态）：CURSE 幽灵半解出
`Page "GASTLY used" "CURSE!"` → `Text "But it failed!"`，**没有** `Attack CURSE`；
SUBSTITUTE 失败解出 `Page "SNORLAX used" "SUBSTITUTE!"` → `Text "It failed to make
a substitute!"`，**没有** `Attack SUBSTITUTE`（改前这里有两个 Attack：支路一个、
pipeline 一个）。

---

## 4. 门控（本片跑到的）

| 门 | 结果 | 证据 |
|---|---|---|
| `cargo test -p firered-app --lib` | **1528 passed / 0 failed / 11 ignored**（基线 1523 + 本片 5；47.7 s，最终树再跑） | `/tmp/m1047/unit-app.log` |
| `cargo test -p firered-data --lib` | **321 passed**（1.9 s，`firered-data` 一字未动） | `/tmp/m1047/regression.log` |
| 内容回归 `scripts/content_regression.py` | **37/37 pass** | `/tmp/m1047/evidence/content/report.json` |
| move_anim 四层 `--selftest` | **ALL PASS**：L1 356 招帧+SFX 一致 / L2 30 招 decomp 一致 / L3 347 个 SFX id / L4 576 impl（基线 556 impl） | `/tmp/m1047/regression.log` |
| oracle 13 场景（`bedroom` + `battle_turn` + `battle_move_anim`×10 + `battle_use_potion`） | **13/13 pass、13 张全 0 px**；`strict_ok: true`、`calibration_ok: true`、`needs_review: []`、90.2 s | `/tmp/m1047/evidence/oracle/report.json` |
| m21 单腿（`--checkpoints scripts/playthrough-checkpoints --from m20_silph_co --until m21_marsh_badge`） | **PASS**（88.3 s、8 战 / 1 白屏、`reached: ["m21"]`） | `/tmp/m1047/evidence/leg-m21/`（日志 §`=== leg m21 ===`） |
| `playthrough_parallel.py --jobs 8 --budget 240 --plan auto` | **21/21、exit 0**（8 段全绿；最慢 `seg06_m13_captain_hm01` 324.8 s；整场墙钟 325.4 s、battles 506 / whiteouts 12（只报不断言）） | `/tmp/m1047/evidence/playthrough/`、`/tmp/m1047/regression.log` |
| **完整电池（21 阶段，父代理复核跑）** | **全部阶段 PASS、30 分 11 秒**；`oracle` 887 s（**全 79 场景严格**，唯一非零仍是 `battle_transition_trainer` 2 px）、`playthrough` **325 s / 21/21**（battles 506 / whiteouts 12，只报）、`move_anim` 四层 PASS | 证据 `/tmp/m1047/battery/`，日志 `/tmp/m1047/battery-run.log` |

内容、oracle、move_anim、单腿、并行五段由一条串行链跑完（`rc=0`，
`/tmp/m1047/evidence/regression.log`）——M1046 §6.1 的坑：都走
`frlg.py:ensure_binary` 会互抢二进制。app 单测在链跑完后于最终树重跑一次。

---

## 5. 没改的清单与理由

1. **字符串表选句子，动画照跑**——原作的失败**不是跳转**，而是命令把
   `gBattleCommunication[MULTISTRING_CHOOSER]` 设成"失败"项，`attackanimation`
   在 `printfromtable` **之前**：
   * `STOCKPILE`：`Cmd_stockpile`（`battle_script_commands.c:6568-6584`）→
     `gStockpileUsedStringIds[B_MSG_CANT_STOCKPILE]`，脚本 `:2080-2088`（动画 `:2084`）。
   * `MIST`：`Cmd_setmist`（`:7366-7381`）→ `gMistUsedStringIds[B_MSG_MIST_FAILED] =
     STRINGID_BUTITFAILED`（`battle_message.c:1052-1056`），脚本 `:873-882`（动画 `:878`）。
   * `SAFEGUARD` / `REFLECT` / `LIGHT_SCREEN`：`:1668-1673` / `:972-976` / `:724-729`
     都 `goto BattleScript_PrintReflectLightScreenSafeguardString`（`:977-982`，
     `attackanimation` 在 `:978`，`printfromtable` 在 `:980`）。
   * `TRANSFORM`：`Cmd_transformdataexecution`（`:7398-7444`）只设
     `B_MSG_TRANSFORM_FAILED`，脚本 `:945-954`（动画 `:950`）。
   **结论：端口这两个分支的 `Step::Attack` 是对的，别动。**
2. **原作根本没有失败出口**（端口那个"But it failed!"是端口自造的：
   已经发动的 `RAGE`、已经挂着的 `DESTINY_BOND`、`ENDURE`/`PROTECT` 的
   `setprotectlike` 都是无条件的）——`BattleScript_EffectRage` `:1118-1124`
   （`goto BattleScript_HitFromAtkString`）、`:1330-1339`、`:1528-1538`。
   端口保持现状（要收是另一片"端口自造失败支路"的活，改了会动到行为）。
3. **`LOCK_ON`/`MIND_READER`**：原作有两条失败跳转（`:1286` 替身、`:1287` 命中判定），
   都在 `attackanimation`（`:1289`）之前——但**端口根本没有这两条失败支路**
   （`battle.rs:11505` 起只有"设标记 + It took aim!"一条路）。这是端口的**缺口**，
   不是本片口径内的"多动画"：要补得先有替身/命中判定的模型。**登记，不动**。
4. **PROTECT 挡招（端口 `defender_protected` → "The attack was shielded!"）**：
   原作这条走的是**命中（miss）通道**——`DEFENDER_IS_PROTECTED`
   （`battle_script_commands.c:42`，用点 `:896-957`）设 `MOVE_RESULT_MISSED` 并由
   `Cmd_jumpifaffectedbyprotect` / `JumpIfMoveAffectedByProtect` 跳到**该招自己的
   miss 脚本**，不是 `BattleScript_ButItFailed`。落点是逐招不同的，不能一律按
   "无动画"处理。**本片不动，连同它的逐招落点留给下一片。**
5. **`double_battle.rs` 的并行实现**（M1046 §5.3）：双打的 RECOVER/REST/SWALLOW 一族
   有各自的消息路径，本片仍未动；**接口只在 `battle.rs` 的 `strike_inner`**，
   `double_battle.rs` 要不要同样收，得先复核它自己的脚本模型。**登记。**
6. **PP 的账没变**（M1045 §6.2 / M1046 §5.4）：这些支路在端口里仍不花 PP，本片只碰
   动画。
7. **文字保真**（M1046 §5.5）：沿用端口原有台词，没有把
   `STRINGID_PKMNCANTSTOCKPILE` 一类逐字搬过来。

---

## 6. 坑

1. **`strike_inner` 有两条 `Step::Attack` 来源**：prologue 的 `return` 支路，
   和 **damage pipeline 尾部那个无条件 push**（`battle.rs:13479`，
   `let (damage, eff_x10, missed, crit) = match move_effect(&mv) {…};` 之后）。
   只要失败支路落在 pipeline 里（本片的 SUBSTITUTE，`battle.rs:12533` 那个 arm），
   换台词是不够的：pipeline 那一步照样开闸门，必须 `return` 出去。
   （改前 SUBSTITUTE 的失败路径上有**两个** `Step::Attack`。）
2. **`clear_turn_flags`（`battle.rs:9257`）每回合开头清 SNATCH / MAGIC_COAT /
   PROTECT / ENDURE / flinched**，所以 SNATCH（`:2540`）与 MAGIC_COAT（`:2389`）的
   "已经举起"失败支路在**单打里根本走不到**（同一回合不可能用两次）。两处代码照
   原文改了，但单测只能覆盖到其余 6 支；这条写进单测的 doc 注释里。
3. **`StatStages::modify` 的界是 [-6, 6]**（`firered-data/src/battle.rs:91-95`，
   越界是 clamp + "没变返回 false"）：
   * CURSE 非幽灵半要 `speed = -6`（不是 0——0 上减 1 会**变**，`speed_ok` 就真了）；
   * MEMENTO 的 `Cmd_trymemento` 要求 atk 与 sp_atk **都**在 -6（0 上减 2 也会变）。
4. **状态要在 `plan_player_move` 之前设，而且要看先手是谁**：`plan_turn` 把双方行动
   写进同一个脚本，默认速度下**敌方可能先动**——`CONVERSION_2` 会被敌方的
   TACKLE 先塞进 `player_last_hit_type`、`MIMIC` 会被塞进 `enemy_last_move`、
   `PAIN_SPLIT`/`BELLY_DRUM`/`SUBSTITUTE` 的 HP 会被打乱。单测里统一
   `b.enemy_status = StatusCondition::Sleep(3)`（M1046 的老办法），只有
   NIGHTMARE（要目标醒着）和 YAWN（要有异常状态）例外。
5. **`Step` 没有 `Debug`**（M1045 §4.3 / M1046 §6.4），断言只能按字段匹配；
   临时排查时用 `std::any::type_name_of_val` 打印。**招式标识符**：`CONVERSION_2`、
   `SOFT_BOILED` 这类名字写错会让 `strike_inner` 静默早退、脚本为空，
   `assert_fails_without_a_strike` 先断言脚本非空来兜住。
6. **`git show HEAD:…` 的相对路径**：仓库根是 `open-pokefirered`，而 git 命令要在
   `firered/` 下跑，`git show HEAD:crates/...` 会报
   `fatal: path … exists, but not …`——用 `git show HEAD:./crates/...`。
