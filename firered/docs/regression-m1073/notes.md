# M1073 —— 四件小尾巴：DOOM_DESIRE 映射 + 接触特性口径 + BIDE 累计 + runTries

日期：2026-10-04。仓库 HEAD `e7dd8318`（M1072；改动留工作树，**不提交**）。作业单
`.kimi-code/m1073-workorder.md`，出处笔记 `docs/regression-m1072/notes.md`、
`docs/regression-m1070/notes.md` §7、`docs/regression-m1069/notes.md` §9。原作参考
只读 `/Users/liuyanghe02/develop/pokefirered`。

**状态：四条全部落地并带单测（app 1592 → 1601，data 325 不动）；门控见 §6。**

---

## 1. A —— 延迟招式的落地那一拍按效果选标签

### 1.1 原作：分岔的判据是**招式 id**，不是招式表上的 effect

作业单写"`EFFECT_DOOM_DESIRE` → `General_DoomDesireHit`"，逐行核过之后要更正一句：
**ROM 里没有 `EFFECT_DOOM_DESIRE` 这个效果**。FUTURE_SIGHT 与 DOOM_DESIRE 的
`gBattleMoves` 行**都是** `EFFECT_FUTURE_SIGHT`（`tools/compare/rom_truth/moves.json`
两条都写 `EFFECT_FUTURE_SIGHT`；`include/constants/battle.h` 里也只有后者），分岔
靠的是**招式 id**：

| 行 | 内容 |
|---|---|
| `src/battle_script_commands.c:8562-8565` | 使用那一拍 `Cmd_trysetfutureattack`：`gCurrentMove == MOVE_DOOM_DESIRE` → `MULTISTRING_CHOOSER = B_MSG_DOOM_DESIRE`，否则 `B_MSG_FUTURE_SIGHT` |
| `src/battle_util.c:1085-1088` | 落地那一走 `HandleWishPerishSongOnTurnEnd`：`futureSightMove == MOVE_FUTURE_SIGHT` → `B_MSG_FUTURE_SIGHT`，否则 `B_MSG_DOOM_DESIRE` |
| `data/battle_scripts_1.s:3461-3476` | `BattleScript_MonTookFutureAttack`（:3461）：`accuracycheck` 也按 id 两支（:3464-3468，`MOVE_FUTURE_SIGHT` / `MOVE_DOOM_DESIRE`）→ `adjustnormaldamage2`（:3470）→ **:3471 按 `cMULTISTRING_CHOOSER` 分岔** → **:3472 `playanimation BS_ATTACKER, B_ANIM_FUTURE_SIGHT_HIT`** / **:3474-3475 `BattleScript_FutureHitAnimDoomDesire::` + `playanimation …, B_ANIM_DOOM_DESIRE_HIT`** |
| `data/battle_scripts_1.s:3476-3485` | 两条合流回 `BattleScript_DoFutureAttackHit`（动画**之后**才 `effectivenesssound` / `hitanimation` / `datahpupdate` / `tryfaintmon`） |
| `data/battle_scripts_1.s:3492-3499` | Miss 支路 `BattleScript_FutureAttackMiss`：`pause` + miss 文案，**没有** `playanimation` |
| `include/constants/battle_anim.h:368-369` | `B_ANIM_FUTURE_SIGHT_HIT 18` / `B_ANIM_DOOM_DESIRE_HIT 19` |
| `data/battle_anim_scripts.s:10824-10856` | `General_DoomDesireHit`（孪生标签；首句仍是 `AnimTask_SetAnimTargetToBattlerTarget`） |

**⇒ 端口改法**：落地那一拍的标签按**存着的招式名**选，形状与 ROM 的
"FUTURE_SIGHT 否则 DOOM_DESIRE" 逐字对应（`battle.rs` 的落地 push：

```rust
label: if shot.move_name == "FUTURE_SIGHT" {
    "General_FutureSightHit"
} else {
    "General_DoomDesireHit"
},
```

其余（`BS_ATTACKER` = 用招方、动画 target = 受击方、Miss 支路不加）逐字沿用 M1072
的接线，一行没动。`Step::PlayLabelAnim` / `start_label_anim` 的文档改成"两条标签"。

### 1.2 单测（+4）

| 测试 | 位置 | 钉住什么 |
|---|---|---|
| `move_anim::tests::the_doom_desire_hit_plays_from_its_label` | `move_anim.rs` | `from_label("General_DoomDesireHit", …)` 跑完 **224 帧**；`ShakeMonInPlace` 在受击腿上走 37 帧、唯一取值 ±10；`sfx_log` 逐笔 `(74,189,-64) (85,189,0) (96,189,63)` + 五笔 `(…,170,63)`；首条 spawn 是 `gSimplePaletteBlendSpriteTemplate`；`AnimTask_SetAnimTargetToBattlerTarget` **不落成 task**；**只有** `AnimTask_DoomDesireLightBeam` 是 declared default（M1048 §5 的旧账，本片不动）；镜像朝向 `(false, true)` 同样 224 帧、37 次抖动落在**玩家**腿、两侧 pan 反过来 |
| `battle::tests::the_doom_desire_landing_plays_its_label_anim` | `battle.rs` | 玩家 ALAKAZAM 的 DOOM_DESIRE 第三回合末落地（seed 1）：落地页的下一步就是 `Step::PlayLabelAnim { "General_DoomDesireHit", true, false }`；逐帧只跑**一段**动画、224 帧、抖动落在对手腿上，菜单在动画之后 |
| `battle::tests::the_foes_doom_desire_landing_carries_the_mirrored_cast` | `battle.rs` | 对手用 DOOM_DESIRE：同一标签，两个朝向 flag 翻成 `(false, true)`，逐帧 224 帧、37 次抖动落在**玩家**腿上（对手侧 + 镜像朝向） |
| `battle::tests::a_missed_doom_desire_blast_plays_no_animation` | `battle.rs` | seed 4 落地未命中（命中率 85）：计划里**没有** `PlayLabelAnim`、落地页之后是 "attack missed!" 页，逐帧到菜单**一次动画都没起** |

---

## 2. B —— 接触特性的抽样口径

### 2.1 原作（行号本片逐条核过）

| 特性 | 原作 | 形状 |
|---|---|---|
| EFFECT_SPORE | `src/battle_util.c:1997-2016` | 门是 `(Random() % 10) == 0`（**:2003**，1/10）；过了门再 `do { gBattleCommunication[MOVE_EFFECT_BYTE] = Random() & 3; } while (== 0)`（**:2005-2008**，**抽 1 次起、撞 0 就重抽**）；映射 1 = `MOVE_EFFECT_SLEEP`、2 = `MOVE_EFFECT_POISON`、3 = `MOVE_EFFECT_BURN` **+2** → `MOVE_EFFECT_PARALYSIS`（:2010-2013，`+ MOVE_EFFECT_AFFECTS_USER`） |
| POISON_POINT | `:2020-2032` | `(Random() % 3) == 0`（**:2026**），一次抽样 |
| STATIC | `:2035-2048` | `(Random() % 3) == 0`（**:2041**），一次抽样 |
| FLAME_BODY | `:2050-2063` | `(Random() % 3) == 0`（**:2056**），一次抽样 |

四条都把抽样排在 `&&` 链**最后**（前面是"没被免疫 / 打到了 / 接触"），所以只有真的
接触命中才耗骰子 —— 端口的位置本来就对。四条的 `effect++` 之前都置
`gHitMarker |= HITMARKER_STATUS_ABILITY_EFFECT`（:2012 / :2028 / :2043 / :2058）。

### 2.2 端口改前 / 改后（`battle.rs` 的接触特性段）

* 改前：四条全是 `b.rng.next(10) < 3`（30%）；EFFECT_SPORE 过门后是**一次**
  `next(3)`（0/1/2 → 毒/麻/睡）。
* 改后：三兄弟 `next(3) == 0`（一次抽样，位置不动 ⇒ **骰子流一格不挪**，只有"哪些
  抽样值算命中"变）；EFFECT_SPORE 门改 `next(10) == 0`（1/10），过门后照原作写
  `let mut pick = b.rng.next(4); while pick == 0 { pick = b.rng.next(4); }`，映射
  1 = 睡眠、2 = 毒、3 = 麻痹。**双打本来就是对的**（`double_battle.rs:5162-5265`，
  注释里就写着原作的 `% 3` / `% 10` + `& 3` 循环），本片把**单打**这条从 30% 的
  近似收敛到同一口径。

**抽样次数**（作业单要求量出来）：三兄弟新旧都是一次抽样、位置相同；EFFECT_SPORE
**次数必变** —— 旧规则是"门 1 次 + 状态 1 次"共 2 次，新规则是"门 1 次 + 循环 1 次起
（每次撞 0 再加一次）"，而且**门没开时只花 1 次**（旧规则门没开也花 2 次）。实测这
块板上开门的 8 个种子里：15 / 34 各重抽 1 次、31 重抽 2 次，其余（19/23/27/30/38）
一次就定。受影响的就是"过门之后那一帧起的骰子流"和"未过门时少花的一格"，单测按
**种子集合 + 逐种子结果**钉住（数量的说法在这块板上不可靠：`(state>>16)%10` 在连续
种子上的取值只落在 {0,1,3,4,7,8}，8/40 与 1/10 差得远，只有集合是可复现的断言）。

### 2.3 单测（+2）与一处旧测的收尾

* `the_contact_status_abilities_roll_one_in_three`：40 个种子（NIDORAN_M 攻
  NIDORAN_F，对面挂着特性），三兄弟各自的触发集合都是
  `[3, 4, 7, 8, 11, 12, 16, 25, 29, 30, 34, 38, 39]`（13 个），且状态分别是
  麻痹 / 烧伤 / 中毒；再把**只在旧 30% 下触发**的 `[15, 19, 23, 27, 31]` 与**只在
  `% 3` 下触发**的 `[3, 7, 11, 25, 29, 39]` 逐个断言一遍（旧规则实测集合是
  `[4, 8, 12, 15, 16, 19, 23, 27, 30, 31, 34, 38]`，与 M1070 的 CUTE_CHARM 同板同集）。
* `effect_spore_rolls_one_in_ten_then_the_and_three_loop`：触发集合
  `[15, 19, 23, 27, 30, 31, 34, 38]`，逐种子结果按 `& 3` 循环的取数钉住
  （15 重抽 2 → 毒、19 = 3 → 麻痹、23 = 2 → 毒、27 = 1 → 睡(3)、30 = 1 → 睡(5)、
  31 连抽 0/0/2 → 毒、34 重抽 3 → 麻痹、38 = 3 → 麻痹）；旧 30% 门多出来的
  `[4, 8, 12, 16]` 断言必须干净。
* **旧测 `snore_and_side_shields` 收尾**：它的 SAFEGUARD 那一段原来靠 30% 骰子
  "恰好不触发 PIKACHU 的 STATIC"；模数一改，SNORLAX 的 TACKLE 触发 STATIC、把它
  自己麻了 —— 而**原作里特性造成的状态是能穿过 SAFEGUARD 的**
  （`Cmd_moveeffect` 只在 `HITMARKER_STATUS_ABILITY_EFFECT` 干净时才查
  `SIDE_STATUS_SAFEGUARD`，`battle_script_commands.c:2135-2137`；接触特性那四支正是
  置了这个 marker）。所以这不是端口错，是那条旧测把自己的题目和接触特性搅在一起了：
  该段改成把玩家的特性摘掉（`b.player.ability = None;`）再验 SAFEGUARD 自己的门，
  断言一条没放宽。

---

## 3. C —— BIDE 累计补到 `Cmd_datahpupdate` 的口径

### 3.1 原作

`Cmd_datahpupdate`（`src/battle_script_commands.c:1744`）两支：

* 目标有替身（`:1763-1785`）：只扣 `substituteHP`，**在加法之前 return**，`gTakenDmg`
  一格不动（哪怕这一下把替身打碎）；
* 否则：`gTakenDmg[gActiveBattler] += gBattleMoveDamage`（**:1804**），只要
  `HITMARKER_SKIP_DMG_TRACK` 不在（该 marker 只有回合末两条 walk 会临时置，
  且被第一次 datahpupdate 就清掉）。

`gTakenDmg` 只有两处读写：`Cmd_setbide`（:6839-6846）起手清零 + 反打读双倍
（`CANCELLER_BIDE`，`src/battle_util.c:1483-1508`）。

### 3.2 端口：新增 `Battle::bide_feed(is_player, dmg)`，按 `datahpupdate` 调用点补齐

M1070 只把**出手伤害**那一半收了（替身吃掉的除外）。本片把"一切走
`datahpupdate` 的扣血"都接上同一支（`battle.rs::bide_feed`，只在 BIDE 相位非 0 时加）：

| 端口站点 | 对应的原作 `datahpupdate` |
|---|---|
| 出手伤害（两侧） | `BattleScript_HitFromAtkAnimation` :263（原本就有，改用 `bide_feed`） |
| 招式反伤 / STRUGGLE | `BattleScript_DoRecoil` :3903-3905（带 `HITMARKER_IGNORE_SUBSTITUTE`） |
| JUMP_KICK 落空自伤 | `BattleScript_MoveMissedDoDamage` :868 |
| COUNTER / MIRROR_COAT | `BattleScript_EffectCounter` :1213-1221 / `EffectMirrorCoat` :1797-1805 → `BattleScript_HitFromAtkAnimation` :263 |
| ROUGH_SKIN | `BattleScript_RoughSkinActivates` :4149-4150 |
| 诅咒自砍半血 | `BattleScript_DoGhostCurse` :1521-1522 |
| 替身的 HP 代价 | `BattleScript_SubstituteAnim` :1095-1096 |
| 延迟招落地 | `BattleScript_DoFutureAttackHit` :3481 |
| 中毒/烧伤回合末 | `BattleScript_PoisonTurnDmg` / `BurnTurnDmg` → `BattleScript_DoTurnDmg` :3681-3685 |
| 噩梦 / 诅咒 / 绑紧（wrap）回合末 | `NightmareTurnDmg` / `CurseTurnDmg` / `WrapTurnDmg` → `BattleScript_DoTurnDmg` :3681-3685 |
| 沙暴/冰雹 | `BattleScript_DamagingWeatherLoop` :3172-3173 |
| 寄生种子 | `BattleScript_LeechSeedTurnDrain` :3227-3228（被吸方）；LIQUID_OOZE 那一支 :3239 把同一笔打在种植方身上，也接 |
| 自我混乱 | `BattleScript_DoSelfConfusionDmg` :3750-3751 |
| 腹鼓自砍 | `BattleScript_EffectBellyDrum` :1780-1781 |
| 分担痛楚的**下降**一侧 | `BattleScript_EffectPainSplit` :1245/:1248（涨的一侧是负 `gBattleMoveDamage`，原作不累计） |
| 吸取招被 LIQUID_OOZE 反噬 | `BattleScript_AbsorbUpdateHp` :355 |
| 消耗道具后对手白打的一击 | 也是 `BattleScript_HitFromAtkAnimation` :263 |

**没接的三处（都是"换了人/不在场上"的形状，接了也观察不到）**：换人吃钉
（`SpikesOnAttacker`/`SpikesOnTarget`/`SpikesOnFaintedBattler` :3344/:3359/:3374）、
追打换下场的怪（`PursuitDmgOnSwitchOut` :3095）——端口在换人时**清相位与计数**
（`switch_in_clear`，`battle.rs:7028`；玩家支 :7064-7067 / 对手支 :7122-7125），吃到钉的是"刚上场的那只"，
换下场的怪也不再持有 BIDE；后备怪不是 battler，原作的数组下标对不上端口的"场上那只"
语义。

**双打引擎仍是老样子**：`double_battle.rs:5664-5666` 只在出手伤害通道累计 —— 本片
按作业单的范围只收单打（见 §5 遗留）。

### 3.3 单测（+1）

`bide_banks_recoil_and_residual_damage`：三段。① 活着的 BIDE（直接置
`bide_phase = 1`，因为锁本身会强制蓄力招）下用 TAKE_DOWN，对手只 SPLASH ⇒ 这一回合
唯一掉的血就是 1/4 反伤，断言 `bide_stored == 反伤`（**反伤也进累计**）；② 中毒的
蓄力者第一回合就吃到回合末的毒（1/8 = 250），断言 `bide_stored == 250` 且相位到 2
（**异常也进**）；③ 对照：同一块板不挂 BIDE 时同样挨那口毒，`bide_stored` 恒 0。
替身那半由既有的 `bide_ignores_damage_eaten_by_a_substitute`（M1070）承担 ——
**替身吃掉的仍不进**。

---

## 4. D —— `runTries` 的复位/记账 + 双打 HEAL_BELL 单测

### 4.1 原作核对（结论：**复位点本来就是对的，错的是记账点**）

| 行 | 内容 |
|---|---|
| `src/battle_main.c:2196-2199` | `BeginBattleIntro` → `BattleStartClearSetData()`（每场战斗开头一次） |
| `src/battle_main.c:2281` | `gBattleStruct->runTries = 0;` —— **全引擎唯一一处清零** |
| `src/battle_main.c:2329` / `:2433` | `SwitchInClearSetData` / `FaintClearSetData` —— 换人与濒死都**不碰** `runTries` |
| `src/battle_main.c:4240-4249` | `TryRunFromBattle` 的免检支：`HOLD_EFFECT_CAN_ALWAYS_RUN`（烟雾球）→ `ABILITY_RUN_AWAY` |
| `src/battle_main.c:4263-4270` | 只有"比对手慢"才抽速度公式（`Random() & 0xFF`）；不快的那支直接 `effect++` |
| `src/battle_main.c:4273` | `++gBattleStruct->runTries;` —— 在**速度支的末尾**，前面那三支都走不到它 |

⇒ 两条结论：① 复位点是**战斗开始**（构造期），端口的"每场战斗一个 `Battle`"本来
就是那个点，**无需改**；② 记账点是**只有真抽了速度公式**的那一次尝试才 `+1` ——
端口原来在调 `try_run` **之前**无条件 `self.run_tries += 1` 并抽 `next(256)`，
于是 RUN_AWAY 的免费逃（以及"不比对手慢"的免费逃）也会吃一格、并多抽一格骰子。

### 4.2 端口改动

* `firered-data/src/battle.rs` 新增 `run_is_free(player, enemy)`：RUN_AWAY 或
  `player.speed >= enemy.speed` ⇒ 不抽、不记账（ROM 三支免检的端口化；端口没有
  CAN_ALWAYS_RUN 道具，注释里写明）。
* `battle.rs::plan_run` 改成两支：免费支直接算逃掉；只有**慢过对手**那支才
  `let tries = self.run_tries; self.run_tries += 1; let roll = self.rng.next(256);`。
  复位点不动（构造 = `BattleStartClearSetData`），换人不清（`switch_in_clear` 里
  没有这一项，测试钉住）。

### 4.3 单测（+1）

`run_tries_are_battle_scoped_and_only_the_roll_spends_one`：① 新战斗 `run_tries == 0`；
② 慢过对手的尝试失败后 `== 1` 且**抽了**骰子；③ 再来一次 `== 2`（同场战斗内累计）；
④ `switch_in_clear(true, false)` 之后仍是 2（换人不复位）；⑤ RUN_AWAY 逃掉后
`== 0` 且 `rng.calls()` 一格没动；⑥ 不比对手慢的逃跑同样 `== 0`、没抽骰子；
⑦ 重新构造的下一场又是 0。

### 4.4 双打 HEAL_BELL 的 SOUNDPROOF 单测（+1）

M1069 只钉了单打（`heal_bell_cures_the_whole_side`），双打的 `heal_party_status`
（`double_battle.rs:4959-4996`）一直没有单测。新增
`doubles::tests516::heal_bell_skips_soundproof_members_in_doubles`：场上同伴挂
SOUNDPROOF + 睡眠 + 噩梦、使用者中毒、替补烧伤 ⇒ 铃响后**使用者与替补治好、同伴的
状态与噩梦原位保留**、台词里有 "SOUNDPROOF blocks HEAL BELL!"；同一块板换
AROMATHERAPY ⇒ 连 SOUNDPROOF 那只一起治好、且没有 blocks 台词（负例）。

---

## 5. 单测账

| 门 | M1072 基线 | 本片 | 增量 |
|---|---|---|---|
| `cargo test -p firered-app --lib` | 1592 / 0 failed / 11 ignored | **1601 / 0 failed / 11 ignored** | **+9**（A4 + B2 + C1 + D2）；另按原作口径收尾 1 条旧测（`snore_and_side_shields`，见 §2.3） |
| `cargo test -p firered-data --lib` | 325 / 0 failed | **325 / 0 failed** | 0（新增的 `run_is_free` 由 app 侧单测覆盖） |

9 支新测：`the_doom_desire_hit_plays_from_its_label`、
`the_doom_desire_landing_plays_its_label_anim`、
`the_foes_doom_desire_landing_carries_the_mirrored_cast`、
`a_missed_doom_desire_blast_plays_no_animation`、
`the_contact_status_abilities_roll_one_in_three`、
`effect_spore_rolls_one_in_ten_then_the_and_three_loop`、
`bide_banks_recoil_and_residual_damage`、
`run_tries_are_battle_scoped_and_only_the_roll_spends_one`、
`heal_bell_skips_soundproof_members_in_doubles`。

---

## 6. 门控（全实测；报告 `/tmp/m1073/gates/`）

| 门 | 命令 | 结果 | 证据 |
|---|---|---|---|
| app 单测 | `cargo test -p firered-app --lib` | **1601 passed / 0 failed / 11 ignored**（基线 1592 + 9 支新的） | 见 §5 |
| data 单测 | `cargo test -p firered-data --lib` | **325 passed / 0 failed**（不动） | 见 §5 |
| 招式动画四层自检 | `python3 scripts/move_animation_differential.py --selftest` | **四层全 PASS**：L1 `356 moves, frames + SFX identical`；L2 30 招对 `.s`；L3 347 个 song id；L4 `576 sites implemented, 155 missing / 109 names (111 moves)` —— 与 M1072 逐项相同（A 项只动了**一般表标签**的选用，没有新增解释器名字） | `/tmp/m1073/gates/selftest.log` |
| 内容回归 | `python3 scripts/content_regression.py` | **40/40 pass**、exit 0（70.1 s） | `/tmp/m1073/gates/content/report.json` |
| 视觉 oracle | `python3 scripts/visual_oracle.py` | **79/79 pass**、`strict_ok`、`calibration_ok`、`needs_review` 空（976.5 s）；唯一非零仍是 `battle_transition_trainer` **2 px**（worst frame 73，M1007 的老账，其余 78 张 0 px） | `/tmp/m1073/gates/oracle/report.json` |
| 单腿 | `playthrough_frlg.py --checkpoints … --from m28_indigo --until m29_game_clear` | **PASS**：`reached ["m29"]`、9 战 / 2 白屏、**89.1 s** | `/tmp/m1073/gates/leg.log` |
| 并行门 | `playthrough_parallel.py --jobs 8 --budget 700 --plan scripts/playthrough-plan.json` | **34 段 / 29/29 里程碑 PASS**、`failed: []`、最慢段 **691.0 s**（`seg28_m27e_seeker8`）、整趟 **1159.5 s**、**723 战 / 19 白屏**（战数与 M1072 相同；白屏 18 → 19 是分段各自的骰子 —— RNG 不在存档里，B 把接触特性的触发集合改过，白屏那一下落在别处） | `/tmp/m1073/gates/parallel/first-clear-report.json`、`segments.json` |
| 电池 | `bash scripts/battery.sh --out /tmp/m1073/battery` | 见 §6.1 | `/tmp/m1073/battery-run.log` |

### 6.1 电池

`bash scripts/battery.sh --out /tmp/m1073/battery`（nohup，PID **87637**，日志
`/tmp/m1073/battery-run.log`）：**22 阶段全 PASS、总时长 46 分 3 秒、exit 0**。

| 阶段 | 结果 | 耗时 |
|---|---|---|
| app_tests | PASS | 67 s（**1601 passed / 0 failed / 11 ignored**，59.15 s 内核）|
| data_tests | PASS | 4 s（**325 passed**，2.78 s 内核）|
| web_check | PASS | 7 s |
| content | PASS | 70 s（40/40）|
| oracle | PASS | 989 s（79 场景严格）|
| playthrough | PASS | 1060 s（**34 段 / 29/29 里程碑、723 战 / 19 白屏、最慢段 661.5 s**）|
| boot / title / menu | PASS | 26 / 75 / 49 s |
| field_move / level_up / dex / evolution | PASS | 337 / 13 / 14 / 24 s |
| coverage / coverage_calibrate / story_text | PASS | 2 / 8 / 0 s |
| pokemon_data / trainers_data / field_moves_table | PASS | 1 / 0 / 0 s |
| move_anim / bgm_audit | PASS | 17 / 0 s |
| blocking | REPORT | 0 s |

无 FAIL。app/data 两份 `test result` 行在 `/tmp/m1073/battery/app_tests.log`、
`data_tests.log`；playthrough 的 `first-clear-report.json` 与并行门那一趟逐项一致
（34 段 / 29/29 / 723 战 / 19 白屏，最慢段 661.5 s 是电池这一趟自己的骰子）。

### 6.2 构建时间线（哪道门跑在哪个二进制上）

* release（`cargo build --release --features debug-server -p firered-app`）在改完代码后
  一次建成（24.7 s），四层自检 / 内容 / oracle / 单腿 / 并行门 / 电池都跑在这份二进制
  之后的树上；跑链过程中只改过**注释**（行号与措辞）与文档，编译产物不含注释、行为
  逐字节等价 —— 链里的阶段若因 mtime 重编，编的也是同一份行为等价的源码。
* 门与门之间**串行**：一条 nohup 链（`/tmp/m1073/run_chain.sh`，PID 24432）依次跑
  自检 → 内容 → oracle → 单腿 → 并行门，日志 `/tmp/m1073/chain.log`；电池在链结束后
  单起（PID 87637），全程没有两道门同时跑（M1071 那次"release 被重建端走"的假红没有
  出现）。

---

## 7. 遗留

1. **`General_DoomDesireHit` 的 `AnimTask_DoomDesireLightBeam`** 仍是 L4 审计的
   declared default（M1048 §5 的旧账，本片没动；新单测把它显式钉成"唯一一条默认"，
   将来谁实现了它会红）。
2. **落地那一拍没有建模 `hitanimation`/`resultmessage`**（原作 :3477-3483）——M1072
   §5.4-3 的旧账，两条标签共用这一拍，本片沿用。
3. **血条在动画前已更新**（M1048 §6.3）：本片没动。
4. **双打引擎的 BIDE 累计**仍只在出手伤害通道（`double_battle.rs:5664-5666`）——
   本片按作业单范围只收单打；要收的话站点与单打一一对应（出手 / 反伤 / 回合末各
   `datahpupdate` 等价处）。
5. **`USE_RANDOM_IVS`（礼物/交换/游戏厅的个体值）**：M1013 §5.5 的老账，不在本片
   范围（本片只碰战斗口径）。
6. **一般表动画的 `monbg 3`（`ANIM_DEF_PARTNER`）在单打是空效果**（M1072 §5.4-4）。
7. **`runTries` 的 `HOLD_EFFECT_CAN_ALWAYS_RUN`（烟雾球）**：端口没有这条道具
   效果，`run_is_free` 只认 RUN_AWAY；将来做道具时补一行。
