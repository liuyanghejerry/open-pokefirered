# M773 — 碎岩（`EventScript_RockSmash`）回语料：98 块石头一条脚本

碎岩此前是手写分支：只查队伍里有没有 ROCK SMASH，**不查徽章**，砸开就无条件掷表。原作的
共用脚本 `EventScript_RockSmash`（data/scripts/field_moves.inc）挂在**全图 98 块石头**上，
前置是六徽章 + `checkpartymove`，砸完再 `special RockSmashWildEncounter` 掷遭遇。这一轮把
那个 special 补上，整条脚本接进执行器。

## 一、原作执行层（照抄用）

- 脚本：`lockall` → `goto_if_unset FLAG_BADGE06_GET, CantSmashRock` → `checkpartymove
  MOVE_ROCK_SMASH` → `setfieldeffectargument 0` + `bufferpartymonnick` + `buffermovename` →
  `msgbox Text_UseRockSmash, MSGBOX_YESNO` → `msgbox Text_MonUsedMove` →
  `dofieldeffect FLDEFF_USE_ROCK_SMASH` + `waitstate` → `UseRockSmash`：`applymovement
  VAR_LAST_TALKED, Movement_BreakRock` + `waitmovement` + `removeobject` →
  `special RockSmashWildEncounter` → FALSE 就收场，TRUE 再 `waitstate` 等战斗。
- `RockSmashWildEncounter`（src/wild_encounter.c:446-462）：没有碎岩表 → FALSE；**遭遇率检验
  不过** → FALSE；`TryGenerateWildMon(…, WILD_AREA_ROCKS, WILD_CHECK_REPEL)` 的等级被喷剂
  挡下 → FALSE；成功才 `StartWildBattle()` + TRUE。
- 掷点顺序 = 率 → 槽位 → 等级（槽位用 `ChooseWildMonIndex_WaterRock` 的均匀五种）✓ 端口的
  `roll_rock_smash` 本来就是这个顺序 ✓；**不查游走兽**（只有 `DoWildEncounter` 查）。

## 二、端口改了什么

| 位置 | 之前 | 现在 |
|---|---|---|
| A 键分支 | 手写：有招就砸、无招弹 notice | 先 `start_object_script`（语料），不成就回手写 |
| `special RockSmashWildEncounter` | 无 | 落地：写 VAR_RESULT（率/无表/喷剂三种 FALSE，成功 TRUE）、`pending_encounter`、`ScriptWait::Battle` 停在战斗上（与 `StartOldManTutorialBattle` 同一形状） |
| 前置条件 | 只看队伍招式 | 语料的六徽章闸 + `checkpartymove` + YES/NO + `{mon} used {move}!` 都在脚本里 |
| 抽取器 | — | `SPECIALS` +1，重生成：`EventScript_RockSmash` 从 `runnable: false` 变 true（object scripts 1230 → **1231**，gap 列表 20 → **19** 条） |

**98 块石头**（`assets/maps/*/events.json` 里挂着这个脚本的 object）一并接进来——这是
"一条共用脚本接上就解锁一大片"的那类收益。

## 三、留着的差距

1. **率检验的修饰项**：原作 `DoWildEncounterRateTest` 会算自行车 ×0.8、`encounterRateBuff`、
   黑白笛、清净符（`ignoreAbility=TRUE` 只跳过特性那一档）；端口的陆/水/岩三条路都只做
   `rate * 16` 的裸检验——同一处既有近似，本轮没扩散也没收紧。
2. **手写分支保留**为兜底（与 M768-M772 同一政策）。
3. 队列里 Route20 的另一半——`FLAG_STOPPED_SEAFOAM_B3F/B4F_CURRENT` 的读写同步与
   `boulder_moves` 的持久化归属——本轮没做（那是**推石**那套，不是碎岩）。

## 四、电池

- `cargo test -p firered-app --lib`：**1219 passed / 0 failed / 5 ignored**（两条既有用例改成
  真按键跑语料；新增"有招无六徽章照样砸不动"的一段）
- `cargo test -p firered-data --lib`：**306 passed**
- 内容回归：**29/29**
- 通流程回归：**11/11**
- 审计三件套：`extract_object_scripts --check` up to date、object scripts 1231 runnable、
  gap 列表 20 → **19** 条、校准 4/4
