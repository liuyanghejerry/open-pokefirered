# M513：战斗 AI 的原作还原（第一刀）

工作目录 `/Users/liuyanghe02/develop/open-pokefirered`；参考实现只读在
`/Users/liuyanghe02/develop/pokefirered`（decomp）。本文件记录：测量 → 差距清单 →
本刀实现的子集（带 decomp 行号）→ 测试映射 → 剩余差距。

---

## 1. 测量：原作 AI 长什么样

| 部分 | 位置 | 规模 |
|---|---|---|
| AI 脚本解释器 | `src/battle_ai_script_commands.c` | 1970 行，约 140 条 AI 命令 |
| AI 脚本数据 | `data/battle_ai_scripts.s` | 3259 行，`gBattleAI_ScriptsTable` 9 个脚本 |
| 换人 / 道具 AI | `src/battle_ai_switch_items.c` | 674 行 |
| 相性 / 伤害复用 | `src/battle_script_commands.c`（`TypeCalc:1455`、`AI_CalcDmg`）、`src/battle_util.c`（`CheckMoveLimitations:361`） | — |

流程（`battle_ai_script_commands.c`）：

1. `GetAiScriptPointer`（:300-360）：给 4 个招式槽各打 `simulatedRNG[i] = 100 - (Random() % 16)`
   （:310），随后 `CheckMoveLimitations(gActiveBattler, 0, 0xFF)`（:302）把"用不了"的招
   直接置 0 分（:305-311）；
2. `BattleAI_ChooseMoveOrAction`（:363-409）：对旗标的每一位跑对应脚本
   （j:373-381；`aiFlags >>= 1`, `aiLogicId++` 与 `gBattleAI_ScriptsTable` 的下标对应），
   最后把分数最高的**全部**收进 `consideredMoveArray`，`Random() % numOfBestMoves` 随机取
   一个（:389-408）；
3. 每招分数起点 100（:298-300），脚本只做 ±：`Cmd_score`（:525-533）累加并把负数压回 0。

`gBattleAI_ScriptsTable`（`data/battle_ai_scripts.s:18-50`）的 9 个位：

| bit | 脚本 | 火红训练家是否使用 |
|---|---|---|
| 0 | `AI_CheckBadMove`（:52-602） | **657 行** |
| 1 | `AI_CheckViability`（:653-776） | **85 行**（与 0、2 同用） |
| 2 | `AI_TryToFaint`（:2767-2789） | **85 行** |
| 3 | `AI_SetupFirstTurn`（:2791-2858) | **0 行** |
| 4 | `AI_Risky`（:2869-2898） | **0 行** |
| 5 | `AI_PreferStrongestMove`（:2860-2867） | **0 行** |
| 6 | `AI_PreferBatonPass`（:2900+） | **0 行** |
| 7 | `AI_DoubleBattle`（:2950-2951，空脚本） | **0 行** |
| 8 | `AI_HPAware`（:2953-3150） | **0 行** |
| 9 | `AI_Unknown`（:3216） | **0 行** |

旗标可达性是**实测**的：`grep '.aiFlags = ' src/data/trainers.h | sort | uniq -c`
只出两种值 —— `AI_SCRIPT_CHECK_BAD_MOVE` × 657、`AI_SCRIPT_CHECK_BAD_MOVE |
AI_SCRIPT_TRY_TO_FAINT | AI_SCRIPT_CHECK_VIABILITY` × 85（742 行，与本仓库
`assets/trainers.json` 的 657/85 分布一致，`ai_flags_match_decomp` 守门）。

> **结论 1**：bit3..bit9 的六个脚本在火红里**永远不会触发**。想要"残血时优先进攻而非
> 变化招"（`AI_HPAware`）、"`AI_Risky` 鼓励赌命招"这类规则，只应作为可选项，落地即死代码。
> 本刀因此把火力全部投给 0/1/2 三个真正在跑的脚本。

> **结论 2**：657 行训练家只有 `AI_CheckBadMove` 一个脚本 —— 他们的决策**只**由
> "哪些招被判坏" + 同分随机决定（其余全部同分 100）。CHECK_BAD_MOVE 是火红 AI 的主干。

**训练家招式频率实测**（`assets/trainers.json`，742 行 roster / 1619 个招式槽 / 225 种招式）：
非伤害招占 **580 槽（36%）**；前 20 名：

```
SMOKESCREEN 49  SCREECH 33  DISABLE 26  SLEEP_POWDER 22  STUN_SPORE 22
SCARY_FACE 21   MINIMIZE 19 DEFENSE_CURL 17 SUPERSONIC 17  POISON_POWDER 16
CONFUSE_RAY 15  SAND_ATTACK 14 GROWL 13  THUNDER_WAVE 13   LEER 13
REFLECT 12      MUD_SPORT 10 LIGHT_SCREEN 10 RECOVER 10    TAIL_WHIP 10
```

即：`ACCURACY_DOWN`（SMOKESCREEN/SAND_ATTACK）63 槽、`DEFENSE_DOWN` 系 60 槽、
`SPEED_DOWN` 系 21 槽、异常（睡眠/麻痹/剧毒）60 槽、`CONFUSE` 32 槽、屏幕 22 槽 ——
"能力等级触底"与"异常重复"这两族占了非伤害招的一半以上，是投入产出比最高的两条。

## 2. 本端口原状（改动前）

`firered/crates/firered-app/src/battle.rs::pick_enemy_move`（改动前 2446-2701）：

- 分数模型是本仓库自己的**伤害启发式**（`power × accuracy × 相性 + 固定加成`），
  与"100 基线 + 脚本 ±nudge"完全不同；
- 只读 `ai_flags` 低 3 位；
- **TRY_TO_FAINT 是提前 `return`**：一旦有招能 KO 就直接返回，**绕过**了移动限制与
  CHECK_BAD_MOVE（原作里是给这一招 +4 分，其它脚本照样跑）；
- CHECK_BAD_MOVE 只有 4 条：相性 0、自升已满、异常免疫/已有异常、`Hit` 相性 0；
- 选招用严格 `>`，**同分永远取下标最小**（原作是随机）；
- AI **完全不消耗 RNG**（原作每次调用要抽 4 次 `simulatedRNG` + 1 次同分随机）；
- 换人：`try_enemy_switch` 是"当前最好相性 ≤ 0.5 且后备有 >1.0 才换"的简化
  （原作 `ShouldSwitch` 是 PerishSong/WonderGuard/吸招/自然回复/超效招 5 条链 +
  `GetMostSuitableMonToSwitchInto` 的逐项打分）；道具：只认名字（POTION 系 + FULL_HEAL），
  原作按道具效果类型表 `GetAI_ItemType` 分 5 类并有"剩余宝可梦数量"预算。

## 3. 差距清单

| # | 规则 | decomp | 端口原状 | 影响 | 本刀 |
|---|---|---|---|---|---|
| 1 | 移动限制门（无 PP / 定身 / 挑拨 / 折磨 / 封印 / 鼓掌锁）置 0 分 | `battle_util.c:361-400` ← `battle_ai_script_commands.c:302-311` | 只查 PP=0 | 被定身/折磨时 AI 会挑必失败的招，白送一回合 | ✅ |
| 2 | `AI_CheckBadMove`：能力等级触底/顶格 | `ai_scripts.s:250-310` | 只有"自升已满" | 157 个槽的 SMOKESCREEN/SCREECH/GROWL 系 | ✅ |
| 3 | `AI_CheckBadMove`：异常/状态重复（已在睡眠/麻痹/中毒/混乱/寄生/定身/鼓掌/折磨/噩梦/灭亡歌/心眼/黑眼/扎根/蓄力/替身/反射盾/光墙/神秘守护/雾气/天气/撒菱/泥巴/水之运动/再来一次/同命/回收/刷新/禁止通行/自爆交易…） | `ai_scripts.s:216-602` | 只判 `InflictStatus` 的免疫与"已有异常" | 656 人唯一脚本的绝大多数分支 | ✅ |
| 4 | `AI_CheckBadMove`：特性阻挡（VOLT/WATER_ABSORB、FLASH_FIRE、LEVITATE、WONDER_GUARD、SOUNDPROOF） | `ai_scripts.s:58-105` | 相性图已含 4 项吸收/浮游；WONDER_GUARD 与 SOUNDPROOF 漏 | 电/水/火被吸收、奇迹皮肤、隔音 | ✅（补 WG/SOUNDPROOF） |
| 5 | `AI_TryToFaint` 是加分而非提前返回；自爆类豁免加分；KO 估算带 `simulatedRNG` 抖动 | `ai_scripts.s:2767-2789`、`battle_ai_script_commands.c:1475-1507` | 提前 return，绕过 1/2 两道门 | KO 招即使是"亏本自爆"也照打 | ✅ |
| 6 | 同分随机打破 | `battle_ai_script_commands.c:389-408` | 严格 `>` 取第一个 | 每回合的选招多样性 | ✅ |
| 7 | `simulatedRNG` 伤害估计抖动 | `battle_ai_script_commands.c:310` | AI 不消耗 RNG | 近似平分的招跨种子会互换 | ✅ |
| 8 | `AI_CheckViability` 全量（55 条 CV 分支：睡眠/吸收/自爆/治疗/替身/陷阱/挑拨/鼓掌…） | `ai_scripts.s:653-2765` | 只有"打弱防 + 残血补刀"的近似 | 85 行训练家的细化决策 | ⚠️ 只做 `AI_CV_Heal`/`AI_CV_Rest`/`AI_CV_SelfKO` 3 条 | 
| 9 | `AI_CV_Heal`/`Rest`（满血/高血治疗降权） | `ai_scripts.s:1395-1426`、`:1476-1510` | 治疗招固定 25 分，满血也喝 | RECOVER/SYNTHESIS 系 17 槽 + REST 3 槽 | ✅ |
| 10 | `AI_CV_SelfKO`（血多时别自爆） | `ai_scripts.s:802-831` | 自爆按伤害分 | 13 槽 SELF_DESTRUCT | ✅ |
| 11 | bit3..bit9 六个脚本 | — | — | **火红不可达**（见 §1 结论 1） | ❌ 不做 |
| 12 | 换人 AI 五条链 + 逐项打分 | `battle_ai_switch_items.c:17-357` | 简化启发式 | 训练家少换人/换错人 | ❌ 下一刀 |
| 13 | 道具 AI 效果类型表 + 数量预算 | `battle_ai_switch_items.c:562-674` | 只认名字 | 训练家不会用 X 攻击类道具 | ❌ 下一刀 |
| 14 | 特性阻挡能力下降（CLEAR_BODY/WHITE_SMOKE/KEEN_EYE/HYPER_CUTTER） | `ai_scripts.s:278-315` | AI 与**引擎**都没有 | 得一起做，否则 AI 与引擎打架 | ❌ 下一刀 |
| 15 | 分数模型：100 基线 + 脚本 ±nudge + 负数压 0 | `battle_ai_script_commands.c:298-300,525-533` | 本仓库的伤害启发式 | 这是"AI 像不像原作"的最大结构性差异 | ❌ 记明（见 §5） |

## 4. 本刀实现（5 条规则）

代码全在 `firered/crates/firered-app/src/battle.rs`：

1. **移动限制门** `Battle::ai_move_limited`（新，`battle.rs:2490`）
   —— 对应 `CheckMoveLimitations`（`battle_util.c:361-400`）在 AI 侧的效果
   （`battle_ai_script_commands.c:302-311`）：无 PP / DISABLE / TORMENT（对上一招）
   / TAUNT（对变化招）/ IMPRISON / ENCORE（只留锁定招）的招直接不入评分。
   原作的 IMPRISON 只封"双方共有"的招，本端口的引擎把己方所有招都封了；AI **按引擎
   现状**处理（保持一致，不会挑必失败的招），引擎侧的过宽另记（§5）。
2. **`AI_CheckBadMove` 高频子集** `Battle::ai_check_bad_move`（新，`battle.rs:2517`）
   —— 逐条抄 `data/battle_ai_scripts.s:52-602` 的 `Score_MinusX` 分支：
   相性 0（:61-64）、WONDER_GUARD（:86-88）、SOUNDPROOF 声音招表（:94-105）、
   能力升降触底/顶格（:250-310）、睡眠/毒/麻痹/鬼火/混乱的免疫与重复（:216-222,
   344-355, 401-407, 390-395, 535-543）、自爆的亏本交易（:224-235）、噩梦/食梦
   （:237-245）、腹鼓（:247-248）、黑雾/自我暗示（:317-335）、吼叫（:337-342）、
   反射盾/光墙（:357-359, 397-399）、一击必杀（:361-366）、雾气（:382-384）、
   集气（:386-388）、替身（:409-412）、寄生种子（:414-420）、定身/鼓掌（:422-428）、
   黑眼/心眼（:434-449）、灭亡歌（:451-453）、迷人（:460-480）、临别礼物（:486-488）、
   接棒（:490-493）、蓄力/喷出/吞下（:515-524）、折磨（:531-533）、扎根/回收
   （:554-561）、禁止通行/刷新（:563-569）、泥巴/水之运动（:571-573, 590-592）、
   四个天气（:455-458, 495-503, 526-529）、佯攻（:510-513）、瞬间移动（:185）。
   **判决形式**：原作是 -8/-10/-12（100 基线）；本端口是正数尺度，等价判决是
   "有替代就绝不选"→ 直接跳过该招（`continue`）。
3. **`AI_TryToFaint` 改加分制**（`Battle::pick_enemy_move`，`battle.rs:2681`；
   `ai_scripts.s:2767-2789` + `Cmd_if_can_faint`
   `battle_ai_script_commands.c:1475-1507`）：KO 不再是提前 return，而是给该招
   +500（先制招 +600，对应 :2780-2786 的 +2/+4 叠加）；自爆/自伤类（`:2781`
   `if_effect EFFECT_EXPLOSION` 直接 `end`）**不吃**这个加分；KO 估算乘以本招的
   `simulatedRNG` 抖动。于是被第 1/2 条淘汰的招不会再靠"能 KO"翻盘。
4. **`AI_CheckViability` 的 HP 门槛**（`AI_CV_Heal`/`AI_CV_Rest` `ai_scripts.s:
   1395-1426,1476-1510`；`AI_CV_SelfKO` `:802-831`）：满血治疗招丢弃（原作 -8），
   血量 >70% 治疗 ×0.4（原作 -3），自爆在 >70% 血 ×0.5、≤30% 血 ×1.3。
   原作的小 ±1..3 是加在 100 基线上的，本端口的分数量纲不同，故按**倍率**近似
   （方向忠实、幅度未逐值还原，记在 §5）。
5. **同分随机 + `simulatedRNG` 抖动**（`BattleAI_ChooseMoveOrAction:389-408`、
   `GetAiScriptPointer:305-311`）：每次选招对每个招槽抽一次 `100 - Random()%16`，
   伤害类评分与 KO 判定都乘它（对应 `Cmd_get_how_powerful_move_is:966-1010` 与
   `Cmd_if_can_faint:1500-1503`）；收齐并列最高分的招后 `Random() % n` 取一个。

保留下来的旧行为：伤害启发式的分数模型、`try_enemy_switch` / `try_enemy_item`
的简化（下一刀）、相性图已含的 LEVITATE/FLASH_FIRE/WATER_ABSORB/VOLT_ABSORB 免疫。

## 5. 仍然缺的（下一刀候选）

- **分数模型**仍是本仓库的伤害启发式，不是"100 基线 + 脚本 ±nudge"。这是与
  原作最大的结构性差异：657 人只跑 CHECK_BAD_MOVE，原作里他们其实是在"没被判坏的
  招里**均匀随机**"；本端口仍会优先挑高伤害招。改动面大（所有战斗测试的期望值），
  建议单独一刀、并且在视觉/内容回归之外补一个"回合序列差分"。
- `AI_CheckViability` 只落了 3 条（原作 55 条 CV 分支）：睡眠促伤、吸收招降权、
  替身/保护/反击/镜面反射/抢夺/电磁浮游…都还没有。它只影响 85 行训练家。
- 换人 AI（`battle_ai_switch_items.c:17-357`）与道具 AI（:562-674）保持简化：
  没有 PerishSong/WonderGuard/吸招触发换人，没有 `GetAI_ItemType` 的效果类型表与
  道具数量预算，没有`ModulateByTypeEffectiveness` 的换入打分。
- `battle_ai_scripts.s:311-315` 的 CLEAR_BODY / WHITE_SMOKE / KEEN_EYE /
  HYPER_CUTTER 阻挡能力下降：**AI 与引擎都缺**，要一起做（本刀没做，避免 AI 比引擎
  "聪明"而拒打本可以生效的招）。
- 引擎的 IMPRISON 门过宽（己方所有招被自己的 IMPRISON 封掉，见 `battle.rs:3171-3179`
  对敌人是 `b.enemy.moves.contains(mv_name)`，即恒真）；AI 已按现状对齐，等引擎修。
- 恶作剧/双打 AI（`AI_DoubleBattle` 在火红是空脚本，双打沿用同一套逻辑）未动。
- CHECK_BAD_MOVE 还有约 15% 的非伤害招槽没有对应规则（`CALM_MIND`/`DRAGON_DANCE`/
  `BULK_UP` 这类 `MultiBoost`、`CHARGE`、`SPIKES`、`WISH`、`PROTECT`、`SWAGGER` 的
  重复判定等），见 §6 的覆盖率数字。

## 6. 覆盖率（本刀后）

- 火红可达的旗标脚本：**3/3**（CheckBadMove / CheckViability / TryToFaint 都落了一部分）。
- 非伤害招槽命中一条 CHECK_BAD_MOVE / 治疗降权规则的：**504 / 580 = 86.9%**
  （脚本：按 `assets/trainers.json` × `assets/pokedex.json` 的 effect 字段统计）。
- 全部招式槽（含伤害招）：**534 / 1619 = 33%**（伤害招只有"相性 0 / 奇迹皮肤 /
  隔音 / 天气重复"少数几条适用）。
- 未命中的主要是 `RECOVER` 之外的 `CALM_MIND`/`CHARGE`/`SPIKES`/`WISH`/`REST` 等。

## 7. 测试映射（哪条规则由哪个测试覆盖）

新增 6 个测试（`firered/crates/firered-app/src/battle.rs` 的 tests 模块）：

| 测试 | 覆盖规则 | 断言（改动前会失败） |
|---|---|---|
| `ai_move_limitations_gate` | 规则 1 | 定身的 TACKLE 被跳过 → 选 GROWL；折磨（上回合同招）、挑拨（变化招）、鼓掌锁各自生效 |
| `ai_check_bad_move_refuses_wasted_moves` | 规则 2 | 目标攻击已 -6 时 GROWL 被丢 → 选 TACKLE；光墙已在场、已在下雨、已被寄生、草属性、已定身/鼓掌/折磨、HP<26% 的替身、OWN_TEMPO 的催眠、最后一只自爆换对方有后备 —— 每条都有"控制组"（规则不触发时仍选原招） |
| `ai_try_to_faint_bonus_respects_the_gates` | 规则 3 | 只有自爆能 KO 时（无 CHECK_BAD_MOVE）选自爆；加 CHECK_BAD_MOVE 后自爆被否 → 选 TACKLE；两招都能 KO 时**自爆拿不到 KO 加分** → 选 TACKLE；定身的自爆也不进入 KO 竞争 |
| `ai_viability_drops_heals_at_high_hp` | 规则 4 | 满血/80% 血时 RECOVER 被丢 → TACKLE；50% 血时仍 RECOVER |
| `ai_breaks_score_ties_at_random` | 规则 5 | GROWL（攻-1）与 TAIL_WHIP（防-1）同分 25，32 个种子里两个都会被抽到 |
| `ai_damage_estimates_roll` | 规则 5 | PECK（35×1.00）与 TACKLE（35×0.95）跨种子互换 |

**验证方式**：把这 5 条机制临时改回旧行为（限制门/坏招否决不生效、同分取第一个、
无 simulatedRNG、治疗不降权）后重跑，上述 6 个测试里对应的 6 个全部 FAILED
（原始输出：`left: "RECOVER" right: "TACKLE"`、`left: "TACKLE" right: "GROWL"`、
`left: "GROWL" right: "TACKLE"`、`left: "SELF_DESTRUCT" right: "TACKLE"` 等），
即每个测试都真的钉住了"决策变了"，不是记账。

既有测试的一处行为更新与新数据：`ai_flags_drive_move_choice`（`game.rs`）最后一
段"无旗标时可能选出免疫招"原本是确定的（严格 `>` 取第一个），现在两招同分 0 →
同分随机，改成跨 24 个种子断言"免疫招**会**被抽到"。

## 8. 回归结果

- `cargo test -p firered-app`：**637 通过 / 0 失败**（基线 631 + 新增 6，4 ignored）
- `cargo test -p firered-data`：**187 通过 / 0 失败**
- `cargo test -p firered-app --features audio`：**642 通过 / 0 失败**（基线 636 + 6）
- `python3 firered/scripts/content_regression.py`：**13/13 pass**（`/tmp/m513-content`）
- `python3 firered/scripts/visual_oracle.py`：**18/18 pass**、校准 3/3
  （`/tmp/m513-vo`；17 个场景 0px，`summary_flip` 仍是既有的 26px = 0.0677%）
- **RNG 流位置变了**（这是有意为之）：原作 AI 每次选招要从全局 RNG 抽 4 次
  `simulatedRNG` + 1 次同分随机（`battle_ai_script_commands.c:310,408`），本端口此前
  一次都不抽。接入后有 3 个既有测试受影响，已按事实修正期望：
  - `held_type_boost_moves`：×1.1 的整数等式改为 ±1（基础值先乘 110/100 再乘
    85..100% 散布，两次取整会差 1）
  - `multi_strike_family`：TRIPLE_KICK 的命中骰也跟着移位，改成扫若干种子取一次命中
  - `ai_flags_drive_move_choice`：见上（同分随机）
