# M526：双打受击钩子 + 状态招第三批

M516 把双打空转的状态招从 68/138 降到 48/138；M518 又记了"双打里
SUCTION_CUPS/OBLIVIOUS/COLOR_CHANGE 因引擎缺前提（ROAR/ATTRACT/受击后钩子）暂无落点"。
本轮先把那个**钩子**补上，再按使用频率把剩下的状态招啃到 26/138。

---

## 1. 受击钩子（ABILITYEFFECT_MOVE_END_OTHER）

`strike` 在伤害落地、濒死播报之后调用新的 `move_end_other_hook`
（`battle_util.c:1967-2083`）。双打读法：特性属于**被打中的那一只**，横扫时每个目标
各跑一次；替身吃下的命中不触发（目标 HP 未掉）。

| 效果 | decomp | 说明 |
|---|---|---|
| COLOR_CHANGE | `:1967-1980` | 有威力的异属性命中把持有者改成该属性（`sText_PkmnChangedTypeWith`） |
| ROUGH_SKIN | `:1982-1996` | 接触命中让攻击方付 `maxHP/16`（`sText_PkmnHurtsWith`），无掷骰 |
| STATIC / POISON_POINT / FLAME_BODY | `:2020-2064` | 接触命中 `Random() % 3 == 0` → 麻痹 / 中毒 / 灼伤 |
| EFFECT_SPORE | `:1997-2019` | `Random() % 10 == 0`，再 `Random() & 3` 重掷到非零决定 睡/毒/麻 |
| CUTE_CHARM | `:2065-2082` | `% 3` + 异性 + 攻击方非 OBLIVIOUS + 未着迷 → 着迷 |

**勘误**：单打引擎此前把 ROUGH_SKIN 按 `1/8` 计，原作是 `maxHP / 16`
（`battle_util.c:1982-1996`）。本轮抽出共用 `abilities::rough_skin_damage`
（`firered/crates/firered-data/src/abilities.rs`），两套引擎统一按 /16，单打那条测试的
注释同步改掉（断言本来就是"掉了血"，不涉及放宽）。

---

## 2. 状态招第三批（48 → 26 空转）

口径同 M516：`power == 0` 的 138 个招式里，双打引擎认不认它（招式名/效果名、
`EFFECT_<STAT>_UP|DOWN` 家族、或 `move_effect()` 映射出的 `MoveEffect` 变体被 match）。

| | 空转招数 | 训练家招式槽 |
|---|---|---|
| M516 后 | 48 / 138 | 75 / 580（12%） |
| **M526 后** | **26 / 138** | **8 / 580（1%）** |

### 2.1 场地与入场（第二块）

- **MUD_SPORT / WATER_SPORT**（`Cmd_settypebasedhalvers`，
  `battle_script_commands.c:9316-9340`）：flag 挂在**使用者**身上，但读的是全场
  （`ABILITYEFFECT_FIELD_SPORT` 遍历四只，`battle_util.c:2327-2345`），效果是
  **威力减半**——原作除的是 `gBattleMovePower`（`pokemon.c:2492-2495`），不是最终伤害，
  所以实现放在 `mv_use.power` 上。换人后 flag 随 Battler 重建消失（原作 status3 随下场清）。
- **SPIKES**（`Cmd_trysetspikes :8110-8125`）：撒在**对面一侧**（双打两个在场共享同一份），
  最多三层；入场账单 `maxHP / ((5 - 层数) * 2)` = 1/8 / 1/6 / 1/4
  （`:4984-4990`）。三条入场路径都记账：濒死补人、手动换人、被逼换。

### 2.2 逼换与扎根（第二块）

- **ROAR / WHIRLWIND**（`BattleScript_EffectRoar`，`data/battle_scripts_1.s:595-603` +
  `Cmd_forcerandomswitch`，`:6905-6990`）：SUCTION_CUPS 挡下（`:599`）、**ROOTED 挡下**
  （`:600`）、**双打要三只能打的**（单打两只，`:6935-6946`）、等级低时按
  `Random() & 0xFF` 掷一次可能拉不动（`:6884-6897`）；换上来的人**不取自己也不取搭档的
  party index**（`gBattlerPartyIndexes[gBattlerTarget ^ 2]`，`:6961`）——这是双打独有的
  一条，单打只排除自己。被拉下去的那只回到替补席（原作回队伍，可以再上）。
- **INGRAIN**（`Cmd_trysetroots :8933-8944`）：回合末回 `1/16`
  （ENDTURN_INGRAIN，`battle_util.c:760-771`），并**挡住手动换人**；它同时是上面 ROAR
  那条 ROOTED 门的落点。

### 2.3 回合末结算（第二块）

- **LEECH_SEED**（`Cmd_setseeded :6436-6455`）：种给任意相邻单位（含友军，因为是
  `MOVE_TARGET_SELECTED`），草系免疫、重复无效；回合末 1/8 从**被种的那一只**掉到
  **播种者那一只**身上（ENDTURN_LEECH_SEED，`battle_util.c:789-804`）——双打里播种者是
  具体某一只，不是一整侧。
- **WISH**（`Cmd_trywish :8899-8930`）：两回合后给该槽当前在场者回一半最大 HP
  （ENDTURN_WISH），挂着时再许愿失败。
- **YAWN**（`Cmd_setyawn :8959-8971`）：两回合引信，回合末倒到 0 就睡 2..5 回合
  （ENDTURN_YAWN，`battle_util.c:1032-1047`）；已有异常或已在打哈欠则失败。
- **MOONLIGHT / MORNING_SUN / SYNTHESIS**（`Cmd_recoverbasedonsunlight :8478-8501`）：
  无天气 1/2、大晴天 2/3、其它天气 1/4，满血失败。

### 2.4 零散收尾（第三块）

- **PSYCH_UP**（`copyfoestats`，`data/battle_scripts_1.s:1786-1795`）：整套复制目标的能力等级。
- **FLATTER**（`:2147-2165`）：SP. ATK +1 与混乱（替身挡下、已混乱且顶格失败）。
  此前双打里 SWAGGER 走名字分支，FLATTER 两头不靠 → 空转。
- **MEMENTO**（`:2199-2220`）：自己倒下，目标 Atk/SpAtk 各 -2。
- **FORESIGHT / ODOR_SLEUTH**（`Cmd_setforesight :8127-8130`）：目标被识破，命中判定不再
  计入它的闪避等级（Normal/Fighting 打幽灵那一半要改属性表，仍开着）。
- **ROLE_PLAY**（`Cmd_trycopyability`，`:2341-2351`）：复制目标特性（TRACE/WONDER_GUARD 失败）。
- **SPITE**（`Cmd_tryspiteppreduce :7655-7690`）：目标上一招 -4 PP。
- **TELEPORT**（`:1921-1930`）：训练家战里就是"But it failed!"，而双打引擎只跑训练家战。

---

## 3. 测试映射（3 个新模块，17 个测试）

| 测试 | 钉的规则 |
|---|---|
| `rough_skin_bills_the_contact_attacker` | ROUGH_SKIN 账单落在**攻击方**身上（钩子的第一个落点） |
| `static_paralyses_contact_attackers_sometimes` | STATIC 24 seed 里有中/不中两态 |
| `color_change_retypes_the_struck_battler` | COLOR_CHANGE 改写被打中那一只的属性 |
| `cute_charm_infatuates_and_oblivious_blocks` | CUTE_CHARM 着迷 + OBLIVIOUS 24/24 全挡 |
| `mud_sport_halves_electric_power_field_wide` | **同 seed 对照局**：只有 sport 有无之差，比例 42-58% |
| `water_sport_halves_fire_power` | 火系孪生项 + 招式播报文案 |
| `spikes_stack_and_bill_switch_ins` | 三层封顶（第四层失败）+ 入场 1/4 账单 |
| `roar_force_switches_with_the_doubles_gate` | 双打要三只（两只失败）、换人成功、ROOTED 挡下 |
| `ingrain_heals_and_roots_the_user` | 回合末 1/16 + 手动换人被挡 |
| `leech_seed_drains_into_the_seeder` | 1/8 从被种者转到**播种者**（不是一整侧） |
| `wish_pays_out_two_turns_later` | 第二回合末回一半 |
| `yawn_sleeps_later_and_weather_heals_scale` | 引信一回合后入眠 + 三档天气回复（1/2、2/3、1/4） |
| `psych_up_copies_the_targets_stages` | 整套等级复制 |
| `flatter_boosts_special_attack_and_confuses` | SP. ATK +1 与混乱 |
| `memento_lowers_and_sacrifices_the_user` | 自爆 + 目标 -2/-2 |
| `foresight_ignores_the_marked_evasion` | 识破后闪避等级不再计（前一回合打不中，后一回合打中） |
| `role_play_spite_and_teleport` | 三条零散招各验一次 |

**证伪实验**：把本轮实现整块还原成 M526 前的行为（钩子直接返回、15 个招式分支空转、
回合末的四项结算不跑、场地的威力减半不生效）后跑
`cargo test -p firered-app double_battle::tests526` → **17 FAILED / 0 passed**；
恢复实现后 17 全绿。分组看：只摘钩子+招式分支+回合末结算时 15/17 失败（剩下两个是
FLATTER 与 MUD SPORT——前者走的是既有 SWAGGER 分支、后者直接置
`player[1].mud_sport` 验的是 `strike` 里的减半），把这两处也摘掉后 **17/17 全失败**。
即每个测试都真的在测本轮新加的行为。

---

## 4. 剩余（下一刀的候选）

- **状态招仍有 26 个空转**，但只剩 8 个训练家招式槽（1%）：GRUDGE 3、MIRROR_MOVE 1、
  CONVERSION 1、NIGHTMARE 1、CURSE 1、BATON_PASS 1，其余是
  METRONOME/SKETCH/MIMIC/SLEEP_TALK/TRICK/STOCKPILE 家族/PERISH_SONG/BELLY_DRUM/
  DESTINY_BOND/PAIN_SPLIT/MIND_READER/LOCK_ON/SPIDER_WEB 这些 0 槽的。
- **受击钩子还差一半**：`SYNCHRONIZE`（异常反射）、`SHIELD_DUST` 之外的
  `COLOR_CHANGE` 幽灵那半、`TRUANT`/`SHED_SKIN` 等回合钩子、道具侧的
  受击触发（如 KING'S ROCK 的 flinch 数据位仍未接）。
- **FORESIGHT 的类型那一半**：Normal/Fighting 打幽灵需要属性表旁路，没做。
- **TOXIC 仍是普通中毒**（`StatusCondition` 无剧毒变体，要动数据层与单打引擎）；
  **三代"电系不能麻痹"（CanParalyzeType）**没进 `status_immune`（M516 已记）。
- **特性仍只有 M517/M518 的那批 + 本轮的钩子落点**；双打画面仍是黑底文字屏。

## 5. 回归结果

- `cargo test -p firered-app`：**779 通过 / 0 失败**（基线 762 + 17 个新测试）
- `cargo test -p firered-data`：**187 → 见 PROGRESS**（新增 `rough_skin_damage` 无新测试）
- `cargo test -p firered-app --features audio`：**784 通过 / 0 失败**
- `python3 firered/scripts/content_regression.py --output /tmp/m526-content`：**12/13**，
  唯一失败的是 `league-endgame-ladder`，错误是
  `ConnectionRefusedError: [Errno 61] Connection refused`（调试服务器的连接抖动，
  15 秒即返回，不是断言失败）。**复核**：单独重跑该场景 `--repeat 2` → **2/2 pass**，
  同批的 `route14-twins-double-battle` 也 2/2 pass。判定为基础设施抖动，不是行为回归。
- `python3 firered/scripts/playthrough_frlg.py --output /tmp/m526-play`：**m01–m05 全 pass**
  （m03/m05 各出现一次 whiteout 重试后通过）
- `python3 firered/scripts/visual_oracle.py --output /tmp/m526-vo`：**18/18 pass**、
  校准 3/3（`calibration_ok: true`）；17 个场景 0px，`summary_flip` 仍是既有的
  **26px（0.0677%）**，与 M516 基线一致 → **没有漂移**
- **RNG 说明**：本轮给受击钩子加了两类掷骰（`Random()%3` / `%10` + `Random()&3`），
  会移动双打路径的 RNG 流；oracle 的四个战斗场景都停在行动菜单之前，没有漂移。
