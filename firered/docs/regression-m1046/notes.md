# M1046 —— "动画之前就失败"的那一族：把多余的 `Step::Attack` 拆掉（含 RECOVER/REST/SOFTBOILED）

日期：2026-10-01。仓库 HEAD `dcf514b2`（M1045 已提交，工作树干净；本片只改
`crates/firered-app/src/battle.rs`：**10 处**失败支路换成印台词（TAUNT 那处只删不印）
\+ **3 处**新开"满血不生效"出口 + 10 支单测 + 两个小工具 fn，`firered-data` 与驱动一字未动）。
入口：M1045 §3 的 15 处清单（作业单 M1046）。

**一句话**：`strike_inner` 里那些"先推 `Step::Attack`、紧跟一句失败台词"的支路里，
原作脚本在 `attackanimation` **之前**就跳走的那些，`Step::Attack` 是多余的——它除了
印 "X used MOVE!" 之外还会**打开 strike 链**（`StrikeBeat::Anim` 那道动画闸门）。
本片把 9 处按原作换成"印台词 + 收拍"（TAUNT 那处连 "used" 都不印），并给
`RECOVER`/`SOFT_BOILED`/`REST`/`MOONLIGHT` 族补上原作本来就有的"满血不生效"出口；
M1045 表里标"有"的 4 处**按作业单原样不动**，但复核发现它们与原文对不上（见 §1.2、§5）。

**状态**：`cargo test -p firered-app --lib` **1523 / 0 / 11 ignored**（基线 1513 + 本片 10）、
`-p firered-data --lib` **321**、内容回归 **37/37**、move_anim 四层 **ALL PASS**、
oracle 13 场景 **0 px**、m21 单腿 **PASS**、并行 **21/21**（见 §4）。

---

## 1. 复核：15 处清单逐条对原作

口径：一条支路算"有动画"，当且仅当**它的失败跳转落点**（`BattleScript_ButItFailed` /
`BattleScript_WasntAffected` / `BattleScript_AlreadyAtFullHp` / `BattleScript_SwallowFail` /
`BattleScript_MoveUsedIsTaunted` 或某个自带 `attackanimation` 的 label）里出现
`attackanimation`。行号均为参考仓库 `data/battle_scripts_1.s`。

### 1.1 与 M1045 表一致的 11 处（本片改的正是它们）

| # | 分支 | 端口（改前） | 原作脚本 | 失败支路 |
|---|---|---|---|---|
| 1 | SNORE（醒着） | `battle.rs:9808` | `BattleScript_EffectSnore` **1253-1258**：`attackcanceler` / `jumpifstatus SLEEP` → 否则 `attackstring`、`ppreduce`、`goto BattleScript_ButItFailed` | **无**（`ButItFailed` = 2054-2059，只有 `pause/resultmessage/waitmessage/goto MoveEnd`） |
| 2 | METRONOME/ASSIST 池子空（端口里就是 ASSIST 的 pool 空） | `9975` | `BattleScript_EffectAssist` **2362-2365**：`attackstring` 已印，`assistattackselect BattleScript_ButItFailedPpReduce` | **无** |
| 3 | TAUNT 下的非伤害招 | `10128` | `BattleScript_MoveUsedIsTaunted` **3528-3531**（由 `atkCanceller_UnableToUseMove` 的 CANCELLER_TAUNTED 跳入，src/battle_util.c:**1385-1393**）——**只有一句 `printstring`** | **无**，且**连 `attackstring` 都没有** |
| 5/6 | MIRROR_MOVE 无可复制 | `10585` / `10593` | `BattleScript_EffectMirrorMove` **466-475**：`attackstring`、`pause`、`trymirrormove`、失败直接 `printstring STRINGID_MIRRORMOVEFAILED`、`MoveEnd` | **无**（整个脚本没有 `attackanimation`） |
| 8 | SLEEP_TALK（醒着） | `10787` | `BattleScript_EffectSleepTalk` **1307-1312** | **无** |
| 9 | SLEEP_TALK 抽到不可用槽 | `10818` | 同脚本 **1313-1322**（`attackstring` 已在睡着的分支印过，`trychoosesleeptalkmove` 落空后 `pause; goto BattleScript_ButItFailed`） | **无** |
| 10 | FAKE_OUT（不是第一回合） | `10858` | `BattleScript_EffectFakeOut` **2044-2053**：`jumpifnotfirstturn BattleScript_ButItFailedAtkStringPpReduce`（`attackstring`+`ppreduce`+`ButItFailed`） | **无**（动画在 `goto BattleScript_EffectHit` 那条路上） |
| 11 | TELEPORT（训练家战） | `10974` | `BattleScript_EffectTeleport` **1921-1934**：`jumpifbattletype BATTLE_TYPE_TRAINER, BattleScript_ButItFailed`（:1925），`attackanimation` 在 :1929 | **无** |
| 12 | SWALLOW（没蓄力 / 满血） | `11095` | `BattleScript_EffectSwallow` **2115-2126**：`stockpiletohpheal BattleScript_SwallowFail`，成功才 `goto BattleScript_PresentHealTarget`（动画在 :2129） | **无**（`SwallowFail` = 2122-2126，`printfromtable gSwallowFailStringIds`） |
| ⑦ | **表里"第 7 行"行号实际落到的那一支：SPIKES（三层已满）** | `10675` | `BattleScript_EffectSpikes` **1540-1549**：`trysetspikes BattleScript_ButItFailedAtkStringPpReduce`（:1542），`attackanimation` 在 :1545 —— 只有真的撒下那一层才走 | **无** |

（表里**第 7 行**（"ASSIST 类（见该处注释）"，~10675）在端口里落到的**不是 ASSIST**，
而是 SPIKES"三层已满"的失败支路（`if *l >= 3`）；ASSIST 的池子空是第 2 行那一处。
两者本片都改了。第 4 行 CURSE 见 §1.2。于是"表里 15 行"折成 **14 个不同的失败支路**，
本片改了其中 **10 个**（清单里除 DREAM_EATER 已由 M1045 结清、CURSE 属"标有"、
以及第 7 行的行号其实指的是 SPIKES 而不是 ASSIST 之外，全部）。）

### 1.2 **与 M1045 表不一致的 4 处**（都标着"有"，原文其实是"无"）

| # | 分支 | 端口 | 原作脚本 | 复核结论 |
|---|---|---|---|---|
| 4 | CURSE 的"非幽灵"半 `But it failed!` | `battle.rs:10300` 起（`speed_ok\|\|atk_ok\|\|def_ok` 全否的那个 `else`） | `BattleScript_EffectCurse` **1478-1489**：`attackcanceler`/`attackstring`/`ppreduce`（1480-1482）→ 三条 `jumpifstat`，其中 **1485 `jumpifstat … BattleScript_ButItFailed`** → `BattleScript_CurseTrySpeed`（**1486**）才 `attackanimation`（**1489**） | **无**。表的"有（该半走的是普通 `attackanimation`）"与原文不符：失败跳转在 `CurseTrySpeed` 之前 |
| 13 | SPITE（PP 已空/没有可削的"最后一个招"） | `11288` | `BattleScript_EffectSpite` **1345-1353**：`accuracycheck BattleScript_ButItFailed`（:1348）、**`tryspiteppreduce BattleScript_ButItFailed`（:1349）** → `attackanimation`（**1351**） | **无**。"命中后才判定"是真的，但原作的这个判定**在动画之前** |
| 14 | PAIN_SPLIT（两边同血） | `11375` | `BattleScript_EffectPainSplit` **1235-1244**：`accuracycheck BattleScript_ButItFailed`（:1238）、**`painsplitdmgcalc BattleScript_ButItFailed`（:1239）** → `attackanimation`（**1240**） | **无**。同上 |
| 15 | （表的"反弹（snatch/magic coat 通道）的兜底"，行 `12299`） | `12299` | 行 12299 实际是 **SUBSTITUTE 的失败 rider**（`It failed to make a substitute!`）；`BattleScript_EffectSubstitute` **1082-1094**：`setsubstitute` → `jumpifbyte CMP_NOT_EQUAL, cMULTISTRING_CHOOSER, B_MSG_SUBSTITUTE_FAILED, BattleScript_SubstituteAnim`（:1089）——失败值直接 `goto BattleScript_SubstituteString`，跳过 **1092-1094 的 `attackanimation`** | **无**，而且这一行的"分支"标注也不对（不是 snatch/magic-coat 通道；`strike_inner` 里没有那样的兜底） |

**这 4 处本片没有改**（作业单 §"要做的 2"明确说"标'有'的 4 处不许动"，其给出的理由
"原作是先 `attackanimation` 再判失败"经复核不成立）。它们与其余 9 处的形状完全一样
（`Step::Attack` + 失败台词），要不要照原文一起拆，留给下一片裁决（见 §5 第 1 条）。

### 1.3 顺带核实的两件事

* **METRONOME 本身没有失败出口**：`BattleScript_EffectMetronome`（**1143-1150**）是
  `attackcanceler / attackstring / pause / attackanimation / waitanimation / metronome`——
  动画在 `metronome` **之前**，池子空与否都走这条；端口 `battle.rs:9936-9949` 的
  `Cmd_metronome` 重掷循环与 ROM 一致，没有失败分支。所以表第 2 行的"METRONOME"侧
  无事可做，动的只是 ASSIST 池子空那一支。
* **`ppreduce` 的位置没变**：这 9 处里除 TAUNT（ROM 在 canceler 里就跳走，不花 PP 也不印
  used）外，其余在原作里都是"先 `attackstring`+`ppreduce` 再失败"。端口本来就是
  `Step::Attack` + `ShowText`，本片没动 PP 的账（替换后的 `ShowTextPage` 只印字）。

---

## 2. 改法（逐支：原文依据 + 改前/改后）

统一手法：`Step::Attack { … }` → `Step::ShowTextPage("X used", "MOVE!")`（新增的
`strike_inner` 内嵌 `fn used_line(b, attacker_is_player, mv_name) -> Step`，`battle.rs:9799`），
TAUNT 那处连这一句都不印。`Step::Attack` 的处理器（`battle.rs:6124` 起）本来就负责
印 "X used / MOVE!" **并**建动画（`pending_anim` → `StrikeBeat::Anim`），所以换掉之后
字面输出不变、动画闸门在结构上不再存在。

| 支路 | 改后行 | 改法 |
|---|---:|---|
| SNORE（醒着） | 9835 | `Attack` → `used_line` + `"But it failed!"` |
| ASSIST 池空 | 10004 | 同上 |
| TAUNT 下非伤害招 | 10160 | **删掉 `Attack`，只留** `"It can't use status moves while taunted!"`（原作这句是 `BattleScript_MoveUsedIsTaunted` 唯一一句，没有 `attackstring`） |
| WEATHER_HEAL 满血 | 10180-10181 | 新增失败出口（原作 :1732 `recoverbasedonsunlight BattleScript_AlreadyAtFullHp`）：`used_line` + `full_hp_line`，**不建动画**；回血那半仍走 `Step::Attack` |
| RECOVER / SOFT_BOILED 满血 | 10221-10222 | 新增失败出口（原作 :2027 `tryhealhalfhealth BattleScript_AlreadyAtFullHp, BS_TARGET`）：同上 |
| MIRROR_MOVE（两条出口） | 10653 / 10659 | `Attack` → `used_line` + `"But it failed!"` |
| SPIKES（三层已满） | 10744-10747 | 失败那一支换成 `used_line` + `"But it failed!"`；撒下那一层的那一支保留 `Step::Attack` |
| SLEEP_TALK（醒着） | 10854 | 同上 |
| SLEEP_TALK（无可用槽） | 10888 | 同上 |
| FAKE_OUT（非第一回合） | 10930 | 同上 |
| TELEPORT（训练家战） | 11051 | 只把**训练家那一支**换成 `used_line` + `"But it failed!"`；野战的"逃走了"那一支**保留** `Step::Attack`（原作 :1929 的动画只在这条路上） |
| SWALLOW（失败） | 11188-11193 | 失败那一支换成 `used_line` + 台词（满血印 `full_hp_line`，没蓄力印 `"But it failed!"`）；回血那一支保留 `Step::Attack` |
| REST 满血 | 11522-11523 | 新增失败出口（原作 :741 `trysetrest BattleScript_AlreadyAtFullHp`）：`used_line` + `full_hp_line`，**不睡也不建动画**；真的能睡的那一半保留 `Step::Attack` |

新增的 `fn full_hp_line`（`battle.rs:9811`）印
`STRINGID_PKMNHPFULL`（`src/battle_message.c:125`："`{mon}'s HP is full!`"）——这是原作
`BattleScript_AlreadyAtFullHp`（**2038-2042**）与 `gSwallowFailStringIds[B_MSG_SWALLOW_FULL_HP]`
（`src/battle_message.c:996-1001`）共用的那句。**文字上的取舍**：既有支路一律**沿用端口原来的
台词**（`"But it failed!"`，M1045 的 DREAM_EATER 也是这么办的），只有本片**新开**的满血
出口才用原作那句——在那之前端口在满血时根本不失败（RECOVER/SOFT_BOILED/REST/天气回复
原来会照走回血分支、印一句"Regained health!"/“Rested and regained health!”，
REST 还不睡）。SWALLOW 的满血子情形一并从 `"But it failed!"` 改成 `full_hp_line`
（原作的两个串本来就不一样）。

**单测里钉住的证据**：把 SNORE 那一处临时改回 `Step::Attack`，`a_failed_snore_…`
立刻红（"no `Step::Attack` for SNORE: the ROM runs no `attackanimation` on this exit"），
改回即绿——这些断言是真的在测这次的改动，不是空转。

---

## 3. 单测（10 支，`battle.rs` `mod tests`）

共用两个小工具：`plan_player_move`（`plan_turn` + `Resolving{t:0}` + `apply_step_text`）与
`assert_fails_without_a_strike`（断言：脚本非空、该招**没有** `Step::Attack`、
attack string **有/无**与原作一致、失败台词在、`move_anim` 为空、1500 帧内回到菜单）。

| 单测 | 覆盖 |
|---|---|
| `a_failed_snore_prints_and_ends_its_beat` | ① |
| `an_empty_assist_pool_prints_and_ends_its_beat` | ② |
| `a_taunted_move_prints_without_a_strike` | ③（并断言"没有 attack string"） |
| `a_mirror_move_with_nothing_to_copy_prints_and_ends_its_beat` | ⑤/⑥（无记录 + 记录但不可复制，两支） |
| `a_failed_spikes_prints_and_ends_its_beat` | ⑦（表第 7 行行号落到的那一支） |
| `a_failed_sleep_talk_prints_and_ends_its_beat` | ⑧/⑨（醒着 + 睡着但无可用槽，两支） |
| `a_failed_fake_out_prints_and_ends_its_beat` | ⑩ |
| `a_failed_trainer_teleport_prints_and_ends_its_beat` | ⑪ |
| `a_failed_swallow_prints_and_ends_its_beat` | ⑫（没蓄力 + 蓄了但满血，两支，台词不同） |
| `a_full_hp_heal_prints_and_ends_its_beat` | ⑫同一族：RECOVER / SOFT_BOILED / REST / MORNING_SUN 四种在满血时的出口 |

---

## 4. 门控（本片跑到的）

| 门 | 结果 | 证据 |
|---|---|---|
| `cargo test -p firered-app --lib` | **1523 passed / 0 failed / 11 ignored**（基线 1513 + 本片 10；47.6 s，最终树再跑） | `/tmp/m1046/evidence/unit-app-final.log` |
| `cargo test -p firered-data --lib` | **321 passed / 0 failed** | `/tmp/m1046/evidence/unit-data.log` |
| 内容回归 `scripts/content_regression.py` | **37/37 pass**、65.2 s | `/tmp/m1046/evidence/content.log`、`evidence/content/report.json` |
| move_anim 四层 `--selftest` | **ALL PASS**：L1 跨实现帧数（356 招，帧+SFX 一致）/ L2 decomp 一致性（30 招样例）/ L3 SFX（347 ids）/ L4 task 覆盖（576 impl） | `/tmp/m1046/evidence/move-anim.log` |
| oracle：`bedroom` + `battle_turn` + `battle_move_anim`(+growl/sting/pound/watergun/jumpkick/stringshot/earthquake/earthquake_terrain/fissure) + `battle_use_potion` = **13 场景** | **13/13 pass、最大 0 px**；`strict_ok: true`、标定（注入 64 px 被检出）通过、90.1 s | `/tmp/m1046/evidence/oracle.log`、`evidence/oracle/report.json` |
| m21 单腿（`--checkpoints scripts/playthrough-checkpoints --from m20_silph_co --until m21_marsh_badge`） | **PASS**（87.8 s、8 战 / 1 白屏，落点 `SaffronCity (46,14)`） | `/tmp/m1046/evidence/leg-m21.log` |
| `playthrough_parallel.py --jobs 8 --budget 240 --plan auto` | **21/21、exit 0**（8 段全绿；`seg08_m21_marsh_badge`（含 SABRINA）214.5 s PASS；整场墙钟 325.3 s、battles 506 / whiteouts 12（只报不断言）） | `/tmp/m1046/evidence/parallel.log` |
| **完整电池（21 阶段，父代理复核跑）** | **全部阶段 PASS、30 分 39 秒**；`oracle` 902 s（**全 79 场景严格**，唯一非零仍是 `battle_transition_trainer` 2 px）、`playthrough` **325 s / 21/21**（battles 506 / whiteouts 12，只报）、`move_anim` 四层 PASS | 证据 `/tmp/m1046/battery/`，日志 `/tmp/m1046/battery-run.log` |

（第一次跑内容回归时与 oracle 的 `cargo build --profile release --features debug-server`
并发，两个进程各自 rebuild `target/release/firered-app`，中途把对方的 debug-server 二进制
换掉，`warden-hm04-gold-teeth-chain` / `cinnabar-gym-quiz-door` 报
`--debug-port requires building with --features debug-server`；那次作废，本节的内容回归
是**串行重跑**的结果。教训：`content` 与 `oracle`（以及任何走 `frlg.py ensure_binary`
的驱动）都要串行。）

---

## 5. 没改的清单与理由

1. **M1045 表标"有"的 4 处**（CURSE 非幽灵半 `battle.rs:10393`、SPITE `11389`、
   PAIN_SPLIT `11476`、SUBSTITUTE 的失败 rider `12413`；行号是**本片改后**的树）：
   作业单明确"不许动"，
   但复核发现原作在这 4 处的失败跳转**也在 `attackanimation` 之前**（§1.2 有逐条行号）。
   **建议下一片照同一手法拆掉**：它们和本片这 10 处形状完全一样，只是表里被误标成"有"。
2. **`strike_inner` 里同形状、但 M1045 机械扫描（7 行窗口）没扫到的支路**：本片复核时
   按 12 行窗口重扫，另有约 25 处 `Step::Attack` + 条件失败台词（WISH / SKILL_SWAP /
   ROLE_PLAY / TRANSFORM / SPORT / IMPRISON / SNATCH / MAGIC_COAT / TRICK /
   RAGE / REFRESH / INGRAIN / TORMENT / DISABLE / ENCORE / SCREENS / PSYCH_UP / RECYCLE /
   GRUDGE / DESTINY_BOND / STOCKPILE / YAWN / BELLY_DRUM / CAMOUFLAGE / MIST / SAFEGUARD /
   TAUNT / CMD_* 等）。**其中一部分原作的失败出口也在动画之前**——抽验过的四例：
   `BattleScript_EffectTorment` 2135-2141 的 `settorment BattleScript_ButItFailed`、
   `BattleScript_EffectDisable` 1179-1185 的 `disablelastusedattack BattleScript_ButItFailed`、
   `BattleScript_EffectIngrain` 2372-2377 的 `trysetroots BattleScript_ButItFailed`、
   `BattleScript_EffectConversion2` 1271-1276 的 `settypetorandomresistance …`，
   它们的 `attackanimation` 都在失败跳转之后。本片没动它们——作业单的清单只到 15 处，
   余下要**一支一支复核**（每支的"成功支路还有没有动画"也要一起看），单开一片。
3. **`double_battle.rs` 的并行实现**：双打引擎里 RECOVER/REST/SWALLOW 一类有各自的
   消息路径（例如 `crates/firered-app/src/double_battle.rs:4004` 的
   `"Rested and regained health!"`）。本片没动——作业单的清单与 `strike_inner` 都只在
   `battle.rs`，双打要不要同样收，需要先复核它自己的脚本模型。
4. **PP 的账没变**（M1045 §6.2 记过的那条）：这些"early return"的支路在端口里仍不花 PP
   （原作 `ppreduce` 在 move script 头上）。本片只换动画，没碰 PP。
5. **文字保真**：既有支路沿用端口原有台词（`"But it failed!"` 等），没有把
   `STRINGID_MIRRORMOVEFAILED`（"The MIRROR MOVE failed!"）、
   `STRINGID_FAILEDTOSWALLOW`（"But it failed to SWALLOW a thing!"）这些逐字搬过来——
   那是一次独立的"战斗文案保真"改动，会动到几十处既有台词与断言；本片只保证
   **印在哪、有没有动画**与原作一致。

---

## 6. 坑

1. **`content` 与 `oracle` 不能并发**：两边都走 `frlg.py:ensure_binary()` →
   `cargo build --profile release --features debug-server -p firered-app`，而
   `scripts/.debug-binary-sha` 里存的是 32 位 sha、`_bin_sha()` 只取 16 位，
   于是**每次都会 rebuild**；两个进程一起 rebuild 时，其中一个会 exec 到
   "没有 debug-server 特性"的中间态二进制。串行跑（或先手工 build 一次把 cargo
   的 fingerprint 顶成 fresh）即可。
2. **`--from` 必须配 `--checkpoints DIR`**：单腿命令是
   `python3 scripts/playthrough_frlg.py --checkpoints scripts/playthrough-checkpoints
   --from m20_silph_co --until m21_marsh_badge --output …`；
   漏了 `--checkpoints` 会直接 `AssertionError: --from needs --checkpoints DIR`。
3. **招式标识符**：SOFTBOILED 在端口数据里叫 `SOFT_BOILED`（`assets/pokedex.json`
   `EFFECT_SOFTBOILED`）。单测里写错名字时 `strike_inner` 会**静默早退**、脚本为空，
   "没有 `Step::Attack`"的断言会**空转通过**——所以
   `assert_fails_without_a_strike` 先断言脚本非空。
4. **`Step` 没有 `Debug`**（M1045 §4.3 同）：断言里只能按字段匹配。
5. `Step::Attack` 的等宽/多行两种写法在文件里本来都有；本片新写的那几处用了多行
   （没有跑 `cargo fmt`）。
