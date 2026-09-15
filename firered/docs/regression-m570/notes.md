# M570：「调用另一招」五招 + 状态招空转归零

`FIDELITY_AUDIT` §3.2 到 M527 为止只剩一族空转招式：MIMIC / METRONOME / SKETCH /
SLEEP_TALK / ASSIST（双打量表 5/138）。本轮把它收干净，并把单打那份**手抄的禁表**
换成 `firered-data` 的共用表。

---

## 1. 禁表：`sMovesForbiddenToCopy` 的两个哨兵

原作（`src/battle_script_commands.c:707-729`）是一张表带两个哨兵：

```c
#define MIMIC_FORBIDDEN_END      0xFFFE
#define METRONOME_FORBIDDEN_END  0xFFFF   // == ASSIST_FORBIDDEN_END
static const u16 sMovesForbiddenToCopy[] = {
    MOVE_METRONOME, MOVE_STRUGGLE, MOVE_SKETCH, MOVE_MIMIC,
    MIMIC_FORBIDDEN_END,                     // ← 第一段到此为止
    MOVE_COUNTER, MOVE_MIRROR_COAT, MOVE_PROTECT, MOVE_DETECT, MOVE_ENDURE,
    MOVE_DESTINY_BOND, MOVE_SLEEP_TALK, MOVE_THIEF, MOVE_FOLLOW_ME, MOVE_SNATCH,
    MOVE_HELPING_HAND, MOVE_COVET, MOVE_TRICK, MOVE_FOCUS_PUNCH,
    METRONOME_FORBIDDEN_END,
};
```

- **MIMIC / SKETCH** 走 `IsMoveUncopyableByMimic`（`:7469-7476`），扫到 `MIMIC_FORBIDDEN_END`
  就停 ⇒ 只挡那 4 条。
- **METRONOME / ASSIST** 扫到 `METRONOME_FORBIDDEN_END` ⇒ 挡全部 18 条。

落地（`firered-data/src/battle.rs`）：

| 名称 | 作用 |
|---|---|
| `MIMIC_FORBIDDEN`（4 条） | `mimic_forbidden(name)` —— MIMIC / SKETCH |
| `METRONOME_FORBIDDEN`（18 条） | `metronome_forbidden(name)` —— METRONOME / ASSIST |
| `invalid_for_sleep_talk_or_assist(name)` | `IsInvalidForSleepTalkOrAssist`（`:7834-7844`）：NONE / SLEEP_TALK / ASSIST / MIRROR_MOVE / METRONOME |
| `is_two_turn_move(effect)` | SLEEP_TALK 额外排除的蓄力招（SOLAR_BEAM / SEMI_INVULNERABLE / SKULL_BASH / RAZOR_WIND / SKY_ATTACK） |
| `Pokedex::moves_count` / `move_by_id` | METRONOME 按 id 掷（`MOVES_COUNT` 与表下标） |

单打原来那份手写 `FORBIDDEN` 数组（`battle.rs` 旧 `METRONOME` 分支）已删除。

---

## 2. 五招的落地

### 2.1 METRONOME（`Cmd_metronome`，`:7519-7548`）

原作是**重掷循环**：`gCurrentMove = (Random() & 0x1FF) + 1`；`>= MOVES_COUNT` 就
`continue`；命中禁表再 `continue`；合法才清 `HITMARKER_ATTACKSTRING_PRINTED`、跳到那招
自己的效果脚本、`gBattlerTarget = GetMoveTarget(...)`。

**选择**：端口照原作重掷（不再是"合法集里均匀抽"）。分布等价，但 RNG 的**消耗次数与
取值序列**和原作一致——这是本轮明确选原作的唯一动机（既然要对齐逐次行为，就不该在这里
留一个"更省 RNG"的分支）。单打与双打都这么写。

调用后的执行：把招名交回各自的正常管线（单打 `mv = called` 后继续原流程；双打构造一个
`Action` 交回 `execute_action_inner`），没有第二份伤害链。

### 2.2 MIMIC / SKETCH（`Cmd_mimicattackcopy`，`:7478-7516`）

门（逐条照抄）：

1. 被复制的是 **`gLastMoves[gBattlerTarget]`**——目标**上一招**（端口此前用"目标招式表
   的尾巴"，已改）；
2. 那一招不在 MIMIC 段（`mimic_forbidden`）；
3. 使用者不是 TRANSFORM 状态；
4. 自己招式表里**还没有**这一招。

落地效果：把当前这一槽换成那招，**PP = `min(招式自身 PP, 5)`**（原作
`gBattleMoves[move].pp < 5 ? 它的 pp : 5`）。端口此前固定 5/10，M547 notes 记的
"MIMIC 那一槽原作 PP 是 9、端口留 10"的老账就此划掉。
（顺带记：本作数据里 PP < 5 的只有 STRUGGLE 与 SKETCH，两者都在 MIMIC 段里，
所以 `min(pp,5)` 的"小于 5"那一支在实践中走不到——与原作一致。）

**SKETCH 是永久的那一个**（`copymovepermanently` 写 `MON_DATA_MOVE1 + pos`）：

- 单打：`Battle::sketched` 记下 `(槽, 招, PP)`，`finish` 把它写进**调用方那份队伍行**
  （在 PP 同步之后，保证新槽的 PP 不被覆盖）；
- 双打：`DoubleBattler.sketched` 记录，`game.rs` 在 `finish_double` 的写回循环里应用到
  `self.party[idx]`。

MIMIC 不改这两处 ⇒ 它的复制只活在战斗里（与 M547 的结论一致）。

### 2.3 SLEEP_TALK（`Cmd_trychoosesleeptalkmove`，`:7866-7902`）

- 只在睡着时可用（醒着走 `ButItFailed`）；双打此前**睡着直接吞掉整回合**，本轮补上
  原作的豁免：**SNORE / SLEEP_TALK 是睡着时仍可用的两招**
  （`battle_util.c:1290-1296` 的 `gCurrentMove != MOVE_SNORE && != MOVE_SLEEP_TALK`，
  以及 `:3181-3185` 的 `Script_IgnoresWhileAsleep`）。单打早就有这条。
- 不可用槽 = `IsInvalidForSleepTalkOrAssist` / FOCUS_PUNCH / UPROAR / 蓄力招，
  再叠加 `CheckMoveLimitations(..., ~MOVE_LIMITATION_PP)`——**PP 不在限制里**，
  也就是说**耗尽的招也能被叫出来**（三代的一个已知怪癖，端口照抄；任务书里写的
  "还要跳过 PP 为 0 的"与原作不符，以原作为准）。
- 抽取：`do { movePosition = Random() & 3 } while (不可用)`，即四槽里重掷到可用为止。

端口的 `CheckMoveLimitations` 那一半没有对应位（挑拨/定身/鼓掌/特性各自判），所以这套
掩码只落了 invalid 集那一半——写在「仍未做」里。

### 2.4 ASSIST（`Cmd_assistattackselect`，`:9091-9140`）

- 候选来自**整份队伍**：跳过**行动者自己那一只**（`gBattlerPartyIndexes`）、空位与蛋；
  每只的四个招式槽先过 `IsInvalidForSleepTalkOrAssist`、再过**整张**禁表。
- 抽法是 **移位缩放**：`gCalledMove = validMoves[((Random() & 0xFF) * n) >> 8]`
  ——**不是取模**，逐字照抄（`n` 不超过候选数，缩放把 0..255 均匀映射到 0..n-1）。
- 单打：玩家侧遍历 `self.party`（跳过自己的行与蛋），敌方侧遍历 `enemy_queue`；
  双打：两只看**实时招表**（`self.player[slot].mon.moves` —— 战斗副本才是 ROM 的
  `gPlayerParty`），后备读队伍行。

---

## 3. 空转口径

沿用 M516/M527 的量表（`power == 0` 的 138 个状态招，逐招判定双打引擎是否认它）：

| | 空转招数 | 训练家招式槽 |
|---|---|---|
| M527 后 | 5 / 138 | 0 / 580 |
| **M570 后** | **0 / 138** | **0 / 580** |

---

## 4. 测试（11 条）

| 位置 | 测试 | 钉的规则 |
|---|---|---|
| data | `forbidden_tables_keep_their_two_segments` | 两段与哨兵语义（COUNTER 对 MIMIC 可复制、对 METRONOME 不可用）、invalid 集 |
| 单打 | `metronome_never_calls_a_forbidden_move` | 24 个种子下叫出来的招名从不在 18 条里 |
| 单打 | `mimic_copies_last_move_with_capped_pp` | SURF（自身 15 PP）复制进来是 5；目标没出过招则失败且槽不动 |
| 单打 | `sketch_writes_the_move_back_to_the_party` | `finish` 后队伍行的 SKETCH 槽真的变成 EMBER(5) |
| 单打 | `sleep_talk_picks_from_the_usable_slots` | 全不可用 → 失败；含 TACKLE 时叫出 TACKLE |
| 单打 | `assist_pulls_from_the_party_and_skips_the_user` | 后备只有被禁招 → 失败；后备有 TACKLE → 叫出 TACKLE |
| 双打 | `metronome_calls_a_legal_move` | 同上（逐条消息查禁表） |
| 双打 | `mimic_copies_the_targets_last_move` | 复制与 PP=5、无上一招则失败 |
| 双打 | `sketch_records_its_permanent_slot` | `sketched == Some((0, "EMBER", 5))` |
| 双打 | `sleep_talk_calls_an_own_move` | 睡着叫出 TACKLE；醒着失败 |
| 双打 | `assist_pulls_from_the_partner_and_skips_the_user` | 搭档只有被禁招 → 失败；搭档有 TACKLE → 叫出 TACKLE（自己那一格不参与） |

**改写的旧断言 2 条**：`battle::tests::mimic_and_rapid_spin` 与
`battle::tests::a_mimic_copy_does_not_reach_the_party` 原先让"目标招式表的尾巴"当被复制
招；按原作 `Cmd_mimicattackcopy` 复制的是 `gLastMoves[target]`，测试改成显式设
`enemy_last_move`。两条的其余断言（PP=5、队伍不回写）一字未动——不是放宽，是把来源钉对。

---

## 5. 回归与三电池

- `cargo test -p firered-app`：**970 通过 / 0 失败**（基线 960 + 10）
- `cargo test -p firered-data`：**261 通过 / 0 失败**（基线 260 + 1）
- `cargo test -p firered-app --features audio`：**980 通过 / 0 失败**
- 三电池（`rm -rf` 输出目录后重跑，原始报告归档在 `docs/regression-m570/battery.log`
  与本文件 §5.2）：

### 5.1 报告归档

| 电池 | 输出目录 | 归档 |
|---|---|---|
| `content_regression.py` | `/tmp/m570-content` | `battery.log`（stdout）+ `content_report.json` |
| `playthrough_frlg.py` | `/tmp/m570-play` | `battery.log` + `playthrough_report.json` |
| `visual_oracle.py` | `/tmp/m570-vo` | `battery.log` + `visual_report.json` |

（首跑归档时用了连字符名 `content-report.json` / `playthrough-report.json` /
`oracle-report.json`；主代理在**推送前提交 `7eac49d` 上复跑**后统一成与其它里程碑
一致的**下划线名**并以那次运行覆盖——`engine_commit` 即该提交，数字逐项一致。）

### 5.2 数字

- `content_regression.py`：**21/21 pass**（报告 `content_report.json`）
- `playthrough_frlg.py`：**m01–m05 全 pass**（报告 `playthrough_report.json`；
  m03/m05 各有一次 whiteout 重试后通过）
- `visual_oracle.py`：**19 场景全部 pass**，18 个 **0px**、`summary_flip` 26px
  （0.0677%）——四个战斗场景 `battle_intro` / `battle_oaks_lab_rival` / `battle_moves` /
  `battle_sendout` 与 `double_battle` **全部 0px**，校准 3/3（报告
  `visual_report.json`）。本轮的改动（禁表、四招的抽取、SKETCH 写回）都发生在
  行动菜单之后的回合里，oracle 场景停在菜单之前，所以没有漂移。

---

## 6. 仍未做

- **`CheckMoveLimitations` 的完整版**：SLEEP_TALK 的限制掩码在端口只有 invalid 集那一半
  （挑拨/定身/鼓掌/特性各自判，没有统一的"不可用位"）。
- **SKETCH 的 PP**：端口按 `min(pp,5)` 落，原作的 `copymovepermanently` 另走
  `SetMonData`（值相同，路径不同）。
- **METRONOME / ASSIST 抽到之后的 `GetMoveTarget` 重定目标**：端口沿用原动作的目标
  （MOVE_TARGET 的既有语义已覆盖大部分，但 ASSIST 在"目标已倒下"时原作会重算）。
- **双打 ASSIST 的后备只读队伍行**：原作读 `gPlayerParty` 整份；端口的战斗副本与队伍行
  是两份记录（换人时同步）。
- 其余双打缺口照旧：受击钩子的道具侧、`SYNCHRONIZE` 的自伤分支、COUNTER/MIRROR_COAT
  的双打目标、PLUS/MINUS、FORECAST（需形态系统）。
