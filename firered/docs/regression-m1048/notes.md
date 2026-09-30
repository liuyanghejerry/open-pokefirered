# M1048 —— FUTURE_SIGHT / DOOM_DESIRE 落到实处（预算伤害 + 计数 3 + 落地那一拍）

日期：2026-10-01。仓库 HEAD `b9682b6e`（工作树干净；本片只改
`crates/firered-app/src/battle.rs` 与 `crates/firered-data/src/battle.rs`，**没动驱动、没动存档、
没动 move_anim**）。作业单：M1045 §6 第 1 条 —— "FUTURE_SIGHT 的落点比原作早一回合且伤害固定
100（端口自己的单测钉着现状）"。

**一句话**：端口的延迟命中从"用招时存 `(attacker, 2, 100)`、下一次 `plan_turn` 的末尾固定扣
100"改成原作那条链 —— 用招时把 **`CalculateBaseDamage` 当场算出的伤害**存起来（Helping Hand
×1.5）、计数 **3**、每个**回合末**减一、减到 0 的那一拍按
`BattleScript_MonTookFutureAttack` 落：`printstring` → **`accuracycheck`**（Miss 走
`BattleScript_FutureAttackMiss`）→ **`adjustnormaldamage2`**（85..100% 抽 + 扣血）→ M1045 的
`tryfaintmon` 尾巴；目标已经有 pending 时按 `Cmd_trysetfutureattack` 的跳转**失败**（不覆盖已存
的伤害，也不开动画门）。**命中动画 `B_ANIM_FUTURE_SIGHT_HIT` 在端口里是"有数据、没有播放入口"
（§5），本片点名记录，没做。**

---

## 1. 现状（改前）：逐帧量到的"早一回合 + 固定 100"

量法：临时探针（`battle.rs` 的 `mod tests`，跑完**已删**）在端口的战斗里把 FUTURE_SIGHT 铺开，
记 `future_shot` 的每个回合、每拍的 HP 变化、落地回合的逐帧消息与脚本步号。原始输出
`/tmp/m1048/probe-before.txt`。

### 1.1 计数与落点

同一只 ALAKAZAM（30 级）对睡着的 SNORLAX（40 级，HP 3000）连续三回合：

```
[ALAKAZAM30/SNORLAX40] t1{shot=Some((true, 1, 100)) dmg=0  line=Some("The future sight shot into view!")}
                       t2{shot=None                 dmg=100 line=Some("The future sight struck!")}
                       t3{shot=None                 dmg=100 line=None}
```

* 用招的那一回合末，端口里已经是 `turns = 1`（存的是 2，**用招这一拍自己就减了一次**）
  ⇒ 下一回合末（t2）就落——**早一回合**；
* 落地扣的是 **100**，与当时的攻防无关。

### 1.2 "固定 100" vs 同一刻的普通招

同一只 ALAKAZAM（同种子、同目标、同回合）用 PSYCHIC（同为超能、特殊）的伤害：

| 对战 | FUTURE_SIGHT 落地 | PSYCHIC（同刻普通招） |
|---|---:|---:|
| ALAKAZAM 30 → SNORLAX 40 | **100** | 36 |
| ALAKAZAM 50 → SNORLAX 40 | **100** | 90 |
| ALAKAZAM 30 → ODDISH 20 | **100** | 210 |

攻方等级、守方特防、属性克制、STAB 全都不进那个 100 —— 就是作业单说的"固定 100"。

### 1.3 落地那一拍（改前，逐帧）

```
[use-turn] menu after Some(497) frames; shot=Some((true, 1, 100))
[landing plan] foe 3000->2900 (the plan already wrote it)      ← 伤害写在 plan_turn 里
  f0: step#0 phase="resolving" beat=(1, 64)  foe=2900 msg=["ALAKAZAM used", "GROWL!"]
  f171: step#1 … foe=2900 msg=["Wild SNORLAX", "ATTACK fell!"]
  f236: step#2 … foe=2900 msg=["Wild SNORLAX", "is fast asleep!"]
  f301: step#3 … foe=2900 msg=["The future sight struck!", ""]   ← 只有一句台词
  f366: step#4 phase="menu" … (foe hp 2900)
```

读法：落地**没有任何自己的拍**——`plan_turn` 一进门就把 HP 写掉（`foe 3000->2900` 在 f0 之前），
脚本里只多一句 `ShowText`；**没有 `accuracycheck`、没有 `adjustnormaldamage2`、没有命中动画、
没有 `healthbarupdate`**（M1045 修掉的是它尾部的 `tryfaintmon`）。

### 1.4 pending 时再用一次（改前）

```
== (C) a second FUTURE_SIGHT while one is pending ==
  turn1 shot=Some((true, 1, 100))
    #0 Attack FUTURE_SIGHT dmg=0 missed=false
    #1 Attack FUTURE_SIGHT dmg=0 missed=false      ← 用招那一拍本来就发两条一样的 Attack
    #2 Immobile p=false is fast asleep
    #3 ShowText "The future sight struck!"
```

第二回合再用一次：**既没有"但失败了"的台词、也没有覆盖已存的伤害**——只是照旧推了一条
`Step::Attack`（`MoveEffect::FutureSight` 分支自己推一条、公共尾巴再推一条），原作那条
`trysetfutureattack` 的失败跳转在端口里没有对应物。

---

## 2. 原文（逐条对着做）

### 2.1 用招那一拍：`Cmd_trysetfutureattack`（`src/battle_script_commands.c:8544-8574`）

```c
static void Cmd_trysetfutureattack(void)
{
    if (gWishFutureKnock.futureSightCounter[gBattlerTarget] != 0)
        gBattlescriptCurrInstr = T1_READ_PTR(gBattlescriptCurrInstr + 1);   // → ButItFailed
    else
    {
        gWishFutureKnock.futureSightMove[gBattlerTarget] = gCurrentMove;
        gWishFutureKnock.futureSightAttacker[gBattlerTarget] = gBattlerAttacker;
        gWishFutureKnock.futureSightCounter[gBattlerTarget] = 3;
        gWishFutureKnock.futureSightDmg[gBattlerTarget] = CalculateBaseDamage(
            &gBattleMons[gBattlerAttacker], &gBattleMons[gBattlerTarget], gCurrentMove,
            gSideStatuses[GET_BATTLER_SIDE(gBattlerTarget)], 0, 0, gBattlerAttacker, gBattlerTarget);
        if (gProtectStructs[gBattlerAttacker].helpingHand)
            gWishFutureKnock.futureSightDmg[gBattlerTarget] = … * 15 / 10;
        …
    }
}
```

用招的脚本 `BattleScript_EffectFutureSight`（`data/battle_scripts_1.s:1877-1886`）：

```
	attackcanceler / attackstring / ppreduce
	trysetfutureattack BattleScript_ButItFailed     ← 失败跳转在 attackanimation **之前**
	attackanimation / waitanimation
	printfromtable gFutureMoveUsedStringIds          ← "{攻方} foresaw an attack!"
	goto BattleScript_MoveEnd
```

⇒ **用招这一拍没有任何 accuracycheck**（命中判定是落地那一拍的事），而
`CalculateBaseDamage`（`src/pokemon.c:2385-2634`）里**没有 `typecalc`**：STAB 与属性表是它
*后面*那一步（`Cmd_typecalc`，`battle_script_commands.c:1274`）的事，而
`BattleScript_MonTookFutureAttack` 不跑 `typecalc`。

### 2.2 回合末递减 + 落地（`src/battle_util.c:1081-1095`）

```c
if (gWishFutureKnock.futureSightCounter[gActiveBattler] != 0
 && --gWishFutureKnock.futureSightCounter[gActiveBattler] == 0
 && gBattleMons[gActiveBattler].hp != 0)
{
    … MULTISTRING_CHOOSER = FUTURE_SIGHT / DOOM_DESIRE
    PREPARE_MOVE_BUFFER(gBattleTextBuff1, gWishFutureKnock.futureSightMove[…] );
    gBattlerTarget = gActiveBattler;
    gBattlerAttacker = gWishFutureKnock.futureSightAttacker[gActiveBattler];
    gBattleMoveDamage = gWishFutureKnock.futureSightDmg[gActiveBattler];
    BattleScriptExecute(BattleScript_MonTookFutureAttack);
}
```

`BattleScript_MonTookFutureAttack`（`data/battle_scripts_1.s:3461-3488`）：

```
	printstring STRINGID_PKMNTOOKATTACK        @ "{防守方} took the\n{BUFF1} attack!"
	waitmessage B_WAIT_TIME_LONG
	accuracycheck BattleScript_FutureAttackMiss, MOVE_FUTURE_SIGHT   @ DOOM_DESIRE 用 MOVE_DOOM_DESIRE
	adjustnormaldamage2                        @ ApplyRandomDmgMultiplier + datahpupdate
	playanimation BS_ATTACKER, B_ANIM_FUTURE_SIGHT_HIT
	effectivenesssound / hitanimation BS_TARGET / waitstate
	healthbarupdate BS_TARGET / datahpupdate / resultmessage / waitmessage
	tryfaintmon BS_TARGET
	checkteamslost BattleScript_FutureAttackEnd
BattleScript_FutureAttackMiss::
	pause B_WAIT_TIME_SHORT / setbyte gMoveResultFlags MOVE_RESULT_FAILED
	resultmessage ("{攻方}'s\nattack missed!") / waitmessage / end2
```

`STRINGID_PKMNTOOKATTACK` 的原文是 `sText_PkmnTookAttack` = `"{B_DEF_NAME_WITH_PREFIX} took the\n
{B_BUFF1} attack!"`（`src/battle_message.c:216`）。

---

## 3. 改法（每处对应原文行号）

### 3.1 `firered-data/src/battle.rs`：把 `CalculateBaseDamage` 切出来

`calc_damage_ctx`（`crates/firered-data/src/battle.rs:1013` 起）原来把
`CalculateBaseDamage` 与 `typecalc` 揉在一起；现在拆成两半：

* 新增 **`calc_base_damage_ctx`**（`:938` 起，返回 `(u32, u16)`）——属性/等级/能力等级/灼伤/
  GUTS/`+2`（`CalculateBaseDamage`，`src/pokemon.c:2385-2634`），**不含** STAB 与属性倍率；
* `calc_damage_ctx` = 它 + `typecalc`（属性倍率 → STAB）+ 收窄/压顶（**逐位不变**，见 §4 的
  `the_typecalc_split_leaves_the_whole_hit_alone`：`whole == base * eff/10 * 15/10`）。

为什么要这一刀：`Cmd_trysetfutureattack` 存的就是 `CalculateBaseDamage` 的返回值，而
`BattleScript_MonTookFutureAttack` 不跑 `typecalc` —— 端口的存储值也必须停在那一半上。

### 3.2 `firered-app/src/battle.rs`：状态

* `future_shot: Option<(bool, u8, u16)>` → `Option<FutureShot>`（`battle.rs:3217`；
  `FutureShot` 定义在 `Battle` 上方）：`attacker_is_player` / `turns`（**3** 起） / `damage`
  （`futureSightDmg`） / `move_name`（`futureSightMove`）。
  端口单打只有"一个目标位"，正好对应 `gWishFutureKnock` 的那组按**目标**开的数组。

### 3.3 用招：`MoveEffect::FutureSight` 分支（`battle.rs:12377` 起）

* **已经有 pending ⇒ 失败**（`battle_script_commands.c:8546-8549`）：推 `used_line` +
  `Step::ShowText("But it failed!")` 后**直接 return** —— 跳转在 `attackanimation`
  （`data/battle_scripts_1.s:1881-1882`）之前，所以**不推 `Step::Attack`**（那条步就是动画门，
  M1045 §2 的同类教训）。既有伤害**不动**。
* **否则预算伤害**（`:8556-8563`）：新函数 `future_attack_damage`（`battle.rs:210`，放在
  `ability_dmg_mult` 前）——
  * `calc_base_damage_ctx` 打底（含能力等级、灼伤、GUTS、`+2`）；
  * 端口把 `CalculateBaseDamage` 里那几样放在核心之外的东西补齐：**badge 加成**
    （`ShouldGetStatBadgeBoost`，`pokemon.c:2440-2446`，调用点先 `badge_boosted`）、
    **克制/防御减半**（Reflect / Light Screen，`pokemon.c:2540-2548 / :2590-2598`，读**目标一侧**
    的 `SIDE_STATUS_*`）、**能力乘区**（`ability_dmg_mult`：HUGE_POWER / PURE_POWER / HUSTLE /
    THICK_FAT / MARVEL_SCALE）；
  * **паinch 家族按"功率"算**（`pokemon.c:2500-2514` 改的是 `gBattleMovePower`，不是结果）；
  * **Helping Hand ×1.5**（`:8562-8563`）—— 参数在，单打侧无来源（`gProtectStructs[…]
    .helpingHand` 是双打字段），调用点传 `false`；
  * 天气与 MUD/WATER SPORT 不需要单独的分支：它们只动 WATER/FIRE/ELECTRIC，而这两招是
    PSYCHIC/STEEL（写进函数注释）。
  * 计数 **3**、`move_name` 记下；`riders` 里照旧那句 "The future sight shot into view!"。
    原先分支自己多推的那条 `Step::Attack` 删掉（一次使用就一条"… used FUTURE_SIGHT!"）。
* **用招不再掷命中**（原作这条脚本没有 `accuracycheck`）：顺带的后果是 RNG 消耗点从"用招"挪到
  "落地"（§6.1 说过的"改它会动到每回合 RNG 的消耗"——本片确实动了，四条腿重验，见 §7）。

### 3.4 落地：`plan_turn` 末尾的计时块（`battle.rs:14400` 起）

按 `battle_util.c:1081-1095` 的顺序：

1. `--counter`（**含用招那一拍的回合末**）；到 0 就清槽（无论是否命中）；
2. 目标还站着（`hp != 0`）才落；
3. **`printstring`**：`Step::ShowTextPage("{防守方} took the", "{MOVE} attack!")`
   （原文两行，正好对上 `sText_PkmnTookAttack` 的换行）；
4. **`accuracycheck`**：`accuracy_eff(招式的 accuracy, 攻方命中等级, 守方回避等级)` +
   `move_hits(…, rng.next(100))`；
   * **Miss ⇒ `BattleScript_FutureAttackMiss`**：`Step::ShowTextPage("{攻方}'s",
     "attack missed!")`，伤害不落，存的账照样清空；
5. **`adjustnormaldamage2`**：`damage_spread(存的伤害, rng.next(16))` 之后扣血
   （`Cmd_adjustnormaldamage2` 的 `ApplyRandomDmgMultiplier`，`battle_script_commands.c:1620`）；
6. **M1045 的 `tryfaintmon` 尾巴**：0 血 ⇒ `faint_followup`（`battle.rs:4462`），一字未动。

### 3.5 没有动的

`strike_inner` 里其它分支、`faint_followup`、`Step`、驱动（`game.rs` git diff 为空）、
`move_anim.rs`、任何存档。

---

## 4. 单测（5 支：4 新 + 1 重写）

| # | 测试（`battle.rs` `mod tests`） | 钉住什么 |
|---|---|---|
| 1 | **`future_sight_strikes_late`**（重写，`battle.rs:35400`） | 计数 3 → 用招回合末 2 → 下一回合末 1 → **第三回合末**落地；存的值是 `CalculateBaseDamage`（本例 **22**，不是 100）；落地值落在 `damage_spread(22, 15)..=22`；落地后槽清空 |
| 2 | **`the_future_sight_blast_is_the_use_time_damage`**（新） | **伤害 = 用招那一刻算出来的数**：同种子下 ALAKAZAM 50 级 > 30 级、打 ODDISH 20 > 打 SNORLAX 40、且都不是 100 —— 老的"固定 100"语义被这条反过来钉住 |
| 3 | **`the_future_sight_lands_on_its_third_turn_end`**（新） | **逐帧**：第一/第二回合末只减计数（HP 不动），第三回合末这一拍才掉血；落地那句台词是它自己的步（`script_pos >= landing_step`），且消息上屏在回到菜单之前（没有等不到的门） |
| 4 | **`the_future_attack_damage_stops_before_typecalc`**（新） | 数值函数：`future_attack_damage() == calc_base_damage_ctx().0`；`calc_damage_ctx` 更大（STAB/属性是 `typecalc` 的）；Helping Hand ×1.5；Reflect/Light Screen 减半 |
| 5 | **`a_second_future_sight_while_one_is_pending_fails`**（新） | pending 再用一次：有 "ALAKAZAM used"+"FUTURE SIGHT!"、"But it failed!"，**没有** `Step::Attack`（不开动画门）；存的伤害**不变**、计数照减；这一拍在 1200 帧内回到菜单；之后那次存储照旧在第三回合末落地 |

外加 `firered-data` 一支 **`the_typecalc_split_leaves_the_whole_hit_alone`**（`battle.rs:1462`）：
整段伤害仍是 `base × 属性 /10 × STAB`，那一刀没有动到任何既有数值。

（M1045 的 `the_delayed_future_sight_faints_the_mon_it_drops` 按新语义更新：落地要等三个回合末、
致命血量改成"存储伤害的 85% 下限"、落地那行是新的两行文案 —— 断言仍在，语义更准。）

---

## 5. 命中动画 `B_ANIM_FUTURE_SIGHT_HIT`：**数据有、播放入口没有**（本片没做）

作业单允许"若缺就点名 + 给证据"，这里是两边的证据：

**有（数据层）**

* `firered/assets/move_anims.json` 里有 `General_FutureSightHit`（18 条命令：
  `AnimTask_SetAnimTargetToBattlerTarget` → `SetPsychicBackground` → 两次 `ShakeMon` →
  `ScaleMonAndRestore` → `UnsetPsychicBackground`）与 `General_DoomDesireHit`（28 条）；
* 脚本侧引用它们的是 `data/battle_scripts_1.s:3469` / `:3472`（`playanimation BS_ATTACKER,
  B_ANIM_FUTURE_SIGHT_HIT` / `B_ANIM_DOOM_DESIRE_HIT`）。

**缺（播放层）**

* `Battle` 起动画只有一条入口 `start_move_anim(move_name, …)`（`battle.rs:15885`），它走
  `MoveAnimsDb::script_for(move)`，而 `script_for` 要求这个名字在 `moves` 表里
  （`crates/firered-data/src/move_anims.rs:80`）——`General_*` 只在 `labels` 里，**没有任何按标签起动画的入口**；
* `MoveAnim` 的构造函数只有 `new(db, move_name, …)` 一个（`crates/firered-app/src/move_anim.rs:3901`），
  没有 `from_label` 之类的旁路；
* 即使把这条脚本塞进播放器也不对：它的第一条命令就是
  **`AnimTask_SetAnimTargetToBattlerTarget`（把动画目标改到 `gBattlerTarget`）**，而端口
  `move_anim.rs` 里没有这个 visual task 的处理（grep `SetAnimTargetToBattlerTarget` → 无命中），
  摇动会落在默认 battler 上。

所以落地这一拍本片只有：台词 → 命中判定 → 扣血（+血条在下一次绘制时跟上）→ `tryfaintmon`。
**如实记缺**：要补它得先给 `Battle` 一条"按标签起动画"的路 + 至少一个
`AnimTask_SetAnimTargetToBattlerTarget`（或等价的重定向），再把
`playanimation BS_ATTACKER` 这一拍接进 `StrikeBeat` 链 —— 单开一片。

---

## 6. 坑与遗留

1. **改"用招不掷命中"就动了 RNG 相位**：原来在 `MoveEffect::FutureSight` 分支里消费一次
   `rng.next(100)`，现在这次抽样挪到落地（`accuracycheck`），另外落地多一次 `rng.next(16)`
   （`adjustnormaldamage2`）。任何用到 FUTURE_SIGHT 的战斗，其后的随机序列都会变 ——
   四条腿（内容 / m21 / 并行 21/21）本片都重跑了，见 §7。
2. **`Step::ShowText` 里的 `\n` 不会折行**：消息框只按 `self.message[0]/[1]` 两行画
   （`battle.rs:17969`），`\n` 会当成一个没有字形的字符。原文那句本来就有换行，所以落地用
   `Step::ShowTextPage(a, b)`（探针里第一版用了 `ShowText("…\ntook…")`，是错的，已改）。
3. **落地的血条没有独立 beat**：端口把伤害写在 `plan_turn` 里（与回合末残余伤害同一约定），
   所以这一拍**没有 `hp_anim`/`hp_show` 的条**——血条在下一帧就显示新值。要补得像原作得给落地
   一条自己的 `Step`（见 §5 的同类工作量）。
4. **DOOM_DESIRE 没做**：`firered-data` 只把 `EFFECT_FUTURE_SIGHT` 映到
   `MoveEffect::FutureSight`（`crates/firered-data/src/battle.rs:610`），`EFFECT_DOOM_DESIRE` 仍走默认伤害分支
   （现在是一发普通钢系特攻）。`futureSightMove` 的字段已经记了名字、消息与命中判定都从它读，
   接 DOOM_DESIRE 只差：把效果表加上、加 `B_MSG_DOOM_DESIRE` 的文案
   （"…chose {MOVE} as its destiny!"）与 `General_DoomDesireHit`（§5）。
5. **双打侧**：`double_battle.rs` 完全没有 FUTURE_SIGHT（grep 无 `FutureSight`），那边的
   `B_MSG_DOOM_DESIRE` / 多目标 `gWishFutureKnock.futureSightCounter[]` / Helping Hand 都还没有；
   本片把 Helping Hand 的 ×1.5 做成了参数（有单测），双打接上时直接传 `true` 即可。
6. **失败支路不花 PP**：`strike_inner` 的 `ppreduce` 在中段（M1045 §6.2 记过的那一族），
   本片新加的"pending ⇒ 但失败"是 early return ⇒ 同样不花 PP。原作的 `ppreduce` 在
   `attackstring` 之后、`trysetfutureattack` 之前。这是**既有族**的账，没在本片一并改。
7. **AI 打分没变**：`ai_score_moves` 里 `MoveEffect::FutureSight => if future_shot.is_some()
   { -10 } else { 0 }`（`battle.rs:7381`）仍然只做"已有 pending 就别再用"的粗判；
   原作的 AI 用真实伤害估分（本片没动 AI）。

---

## 7. 门控（证据 `/tmp/m1048/evidence/`）

（本节数字在最后一条跑完时补齐；跑门控时的树：`crates/firered-app/src/battle.rs`
+ `crates/firered-data/src/battle.rs` 两处改动 + 6 支单测。）

| 门 | 结果 | 证据 |
|---|---|---|
| `cargo test -p firered-app --lib` | **1532 passed / 0 failed / 11 ignored**（47.4 s，最终树再跑；基线 1528 + 本片 4 支） | `evidence/unit-app-final.log` |
| `cargo test -p firered-data --lib` | **322 passed / 0 failed**（基线 321 +1） | `evidence/unit-data.log` |
| 内容回归 | **37/37 pass、exit 0** | `evidence/content.log`、`evidence/content/report.json` |
| m21 单腿（`--checkpoints scripts/playthrough-checkpoints --from m20_silph_co --until m21_marsh_badge`） | **PASS**（57.3 s、8 战 / 0 白屏，落点 `SaffronCity (46,14)`、包里 `TM04x1`） | `evidence/leg-m21.log` |
| `playthrough_parallel.py --jobs 8 --budget 240 --plan auto` | **21/21、exit 0**（8 段全绿；墙钟 325.8 s、`battles 506` / `whiteouts 10`（只报不断言）；最慢段 `seg06_m13_captain_hm01` 325.2 s；其中含 SABRINA 的 `seg08_m21_marsh_badge` **180.9 s PASS**） | `evidence/parallel.log`、`evidence/parallel/first-clear-report.json`、`evidence/parallel/segments.json` |
| **完整电池（21 阶段，父代理复核跑）** | **全部阶段 PASS、30 分 59 秒**；`oracle` 898 s（**全 79 场景严格**，唯一非零仍是 `battle_transition_trainer` 2 px）、`playthrough` **325 s / 21/21**（battles 506 / whiteouts 10，只报）、`move_anim` 四层 PASS | 证据 `/tmp/m1048/battery/`，日志 `/tmp/m1048/battery-run.log` |

原始现状/实现后证据：

| 路径 | 内容 |
|---|---|
| `/tmp/m1048/probe-before.txt` | 改前：计数 `(true,1,100)`、下一回合末落、固定 100（对上表 §1.2）、落地拍逐帧、pending 再用一次的现象 |
| `/tmp/m1048/probe-after.txt` | 改后同一套探针：三个回合末才落、存的伤害 22/54/64、落地台词 `"{防守方} took the\nFUTURE SIGHT attack!"`、pending 那拍是 "But it failed!" 且没有 `Step::Attack` |
| `/tmp/m1048/evidence/` | 五道门的原始日志（另见 `content/report.json`、`parallel/report.json`） |

（探针是临时代码，验证后**已删**：`battle.rs` 里没有残留（`grep shot_str\|M1048 probe` 无命中）。
`probe-after.txt` 那一版落地台词还是 `ShowText("…\ntook…")`，随后发现 `\n` 不折行改成
`ShowTextPage`（§6.2）；最终形态由 §4 的 4 支单测钉住。）
