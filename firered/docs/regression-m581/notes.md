# M581 — 回合末表补完（实体 + ITEMS2 + 到期播报 + ENDTURN_ORDER 重掷）

M569 把两套引擎都改成原作那两张表驱动之后，链里还留着几处"只有位置和注释"的空段。
这轮把它们全部落地，**单打与双打同一套表、同一套口径**：

```
battler 链（battle_util.c:722-741，逐只跑完整条）
  INGRAIN → ABILITIES → ITEMS1 → LEECH_SEED → POISON → BAD_POISON → BURN →
  NIGHTMARES → CURSE → WRAP → UPROAR → THRASH → DISABLE → ENCORE → LOCK_ON →
  CHARGE → TAUNT → YAWN → ITEMS2
```

## 一、数字

| 指标 | 前（M580） | 后（M581） |
|---|---|---|
| 单打链空段 | UPROAR / THRASH / LOCK_ON / CHARGE / ITEMS2 + DISABLE/ENCORE 播报 | **0** |
| 双打链空段 | LOCK_ON / CHARGE / ITEMS2（+ 每回合束缚伤害） | **0** |
| 测试 | app 1038 + data 270 = 1308 | app **1050** + data 270 = **1320** |
| 回合末新增测试 | — | **12** 条（单打 8 + 双打 4） |

## 二、五个空段各自怎么落地的

### 2.1 UPROAR / THRASH（`ent_uproar` / `ent_thrash`，单打 + 双打）

- 锁的长度是 ROM 的 `2 + (Random() % 4)`（`Cmd_setuproar`，`battle_script_commands.c:2440-2454`），
  两端都是 2..5；**锁定回合照打伤害**（此前单打那一版把伤害吞掉了）。
- 每侧各自记账（原来的 `rampage_turns` 只认玩家侧），`forced_move` 分侧
  （单打 `forced_move` / `enemy_forced_move`，双打 `DoubleBattler.uproar` + 招式分支）。
- 链里的判定照 `battle_util.c:904-1000`：**失去回合**（`couldnt_move`，对 `HITMARKER_UNABLE_TO_USE_MOVE`）
  直接取消锁；UPROAR 先在**全场**叫醒睡眠者（SOUNDPROOF 除外）再倒数，归零播
  `STRINGID_PKMNCALMEDDOWN`；THRASH 归零且自身没混乱时播
  `STRINGID_PKMNFATIGUECONFUSION`（`battle_message.c:166-168 / 177`）。

### 2.2 LOCK_ON / CHARGE 改成计时（`ent_lock_on` / `ent_charge`，单打 + 双打）

- **LOCK_ON**：`Cmd_setalwayshitflag`（`battle_script_commands.c:7758-7765`）挂的是
  `STATUS3_ALWAYS_HITS_TURN(2)`——两回合的钟，**不是一次性旗标**。端口原来在命中那一刻
  就把标记清掉（`battle.rs` 的命中分支 + 双打的 `always_hit`），于是"锁了但没打出去"
  的标记会一直留着；现在标记只在 `ENDTURN_LOCK_ON`（`battle_util.c:1017-1021`）递减，
  两回合到点自然消失，**ROM 在这里不播任何东西**。
- **CHARGE**：`Cmd_setcharge`（`:8709-8714`）置 `STATUS3_CHARGED_UP` 且 `chargeTimer = 2`；
  电系伤害翻倍读的是这个位（`Cmd_damagecalc`，`:1217`），**用招本身不清它**，
  只有 `ENDTURN_CHARGE`（`battle_util.c:1022-1026`）把计时清零时清位。端口原来的
  "下一次攻击消耗掉"两边都改掉了。
- 顺带对齐 `BattleScript_EffectCharge`（`data/battle_scripts_1.s:2292-2301`）：脚本
  **没有失败分支**，重复使用只是重新武装并再播一次 `STRINGID_PKMNCHARGINGPOWER`
  （`{X} began charging power!`，`battle_message.c:220`）——原来单打会回 "But it failed!"，
  双打用的是自撰的"charged itself with power!"。

### 2.3 DISABLE / ENCORE 到期播报，TAUNT 保持静默（`ent_disable` / `ent_encore` / `ent_taunt`）

- `ENDTURN_DISABLE`（`battle_util.c:975-1007`）：先拿 `disabledMove` 去招式表里找，
  **找不到就静默清掉**；否则递减，归零播 `BattleScript_DisabledNoMore` →
  `STRINGID_PKMNMOVEDISABLEDNOMORE` = **"{X} is disabled no more!"**（`battle_message.c:188`）。
- `ENDTURN_ENCORE`（`:1008-1016`）：多一个出口——**该招 PP 为 0** 也静默结束；
  归零播 `BattleScript_EncoredNoMore` → `STRINGID_PKMNENCOREENDED` =
  **"{X}'s ENCORE ended!"**（`:190`）。
- `ENDTURN_TAUNT`（`:1027-1031`）：**只递减，ROM 里根本没有 taunt 到期的文案**
  （任务书假设有播报，实测没有——这一条按代码为准）。端口同样不播。
- 这三个槽原来挤在 `ent_side_timers` 里对两侧无条件递减（在场地段就跑了），现在各自
  是逐只链上的独立函数，按行动顺序执行。

### 2.4 ITEMS1 / ITEMS2 两趟（`ent_items(is_player, move_turn)`，单打 + 双打）

- ROM 的两次调用是 `ItemBattleEffects(ITEMEFFECT_NORMAL, battler, FALSE)` /
  `(…, TRUE)`（`battle_util.c:780-788`），区别就在 `moveTurn` 这个形参：
  **HP / PP / 口味 / 能力树果的大分支全带 `&& !moveTurn`**
  （宏 `:2455-2483`，分支 `:2563` RESTORE_HP、`:2574` RESTORE_PP、`:2627` LEFTOVERS、
  `:2657` ATTACK_UP、`:2682` CRITICAL_UP、`:2691` RANDOM_STAT_UP），
  而**状态治疗族（CHERI/PECHA/RAWST/ASPEAR/CHESTO/PERSIM/LUM）与 WHITE_HERB 没有这道门**
  （`:2725-2846`）。所以：ITEMS1 = 全部，ITEMS2 = 只有状态治疗这一条通路。
- 端口此前只有一批（`ent_berries`），现在带 `move_turn` 参数、链上跑两趟。
  可观测的差别：**被 YAWN 睡着的当回合末，CHESTO/LUM 在 ITEMS2 立刻解掉**
  （UPROAR 的叫醒在更早的槽，所以那条路径也一致）。
- 双打此前**根本没有状态治疗树果**（只有 ORAN/SITRUS 的危机回复），这轮按单打口径补齐，
  于是双打的 ITEMS2 也不再是空转。
- 未建模：WHITE_HERB / MENTAL_HERB（端口没有这两件道具的战斗语义，`ITEMEFFECT_NORMAL`
  的无门分支里只留了状态树果）。

### 2.5 ENDTURN_ORDER 回合末重新掷币（单打 + 双打）

- 原作在场地段开头**重排一次行动顺序**：`battle_util.c:485-509` 以 battler 序号为初始
  序列，对所有对子跑 `GetWhoStrikesFirst(a, b, FALSE)` 的选择排序。这个函数
  （`battle_main.c:3400-3522`）= **招式优先度 → QUICK_CLAW（`gRandomTurnNumber`，每回合
  一次掷骰）→ 有效速度 → 同速 `Random() & 1` 新掷一币**。
- 端口的旧实现是"直接复用本回合的出招顺序"（单打 `last_player_first`、双打 `last_order`），
  于是同速对子永远不会在回合末换序。现在：
  - 单打记下本回合双方的**有效选择**（`turn_player_move` / `turn_enemy_move`）与
    QUICK_CLAW 的**每回合单次掷骰**（`player_quick_claw` / `enemy_quick_claw`），
    回合末按同一条判定链重算，同速**新掷一枚币**；拿不到选择时（理论上不会发生，
    `endturn_tables` 只有 `plan_turn` 一个调用方）退回 `last_player_first`。
  - 双打记下每只本回合所选招的优先度（`turn_priority[4]`），`endturn_order` 改成对
    0..3 号位做一遍 `GetWhoStrikesFirst` 选择排序，同速对子同样新掷币。
- 速度是**回合末现读**的 `eff_speed`（原作的 `GetWhoStrikesFirst` 也是现算），
  所以本回合被降速/麻痹的一方在残留顺序里也真的往后排。

### 2.6 顺带：单打 ENDTURN_WRAP 的收尾口径（+ freed 播报）

双打那版在第一块就落地了，单打这版此前是"最后一回合照扣血、且不播挣脱"。
照 `battle_util.c:869-900` 改成**先递减、还有剩余才咬**，清空的那一 tick 播
`BattleScript_WrapEnds` → `STRINGID_PKMNFREEDFROM` = **"{X} was freed from {MOVE}!"**
（`battle_message.c:149`）。为此单打也按 `wrappedMove` 记下束缚招名
（`player_wrap_move` / `enemy_wrap_move`，换人 / RAPID_SPIN 时一并清）。
副作用：n 回合的束缚从"咬 n 次"变成"咬 n-1 次"（与原作一致）。

## 三、测试（app 1038 → **1050**，12 条新）

单打（`battle.rs::tests581`）：

1. `lock_on_and_charge_run_down_on_the_clock`：两回合的钟各走一格、到点归零；
   两条都不播任何文案（`took aim` / `charging power` / `no more` / `ENCORE ended` 皆无）。
2. `disable_and_encore_announce_their_expiry`：倒数第二 tick 静默，归零播
   "{X} is disabled no more!" 与 "{X}'s ENCORE ended!"，且 **DISABLE 在 ENCORE 之前**。
3. `taunt_lapses_in_silence`：taunt 归零且全程没有带 "taunt" 的文案。
4. `items2_is_the_status_berrys_second_chance`：YAWN 睡着的当回合末 CHESTO 被吃掉、
   状态回到 None、last_consumed 记上，且 **YAWN 的行在 ITEMS2 的树果行之前**。
5. `endturn_order_rerolls_a_speed_tie`：同速 40 个种子，残留顺序两侧都出现过，
   且有种子**与出招顺序相反**（证明币是新掷的）。
6. `wrap_bites_then_announces_the_escape`：2 回合束缚 → 第一 tick 咬 1/16、无 freed；
   第二 tick 不咬、播 "CHARMELEON was freed from WRAP!"、计数归零。
7. `wrap_uproar_and_thrash_keep_their_chain_order`：
   WRAP < UPROAR < THRASH < ENCORE 四条播报的位置断言。
8. `yawn_is_the_last_announcing_slot`：ENCORE 到期行在 "It fell asleep!" 之前。

双打（`double_battle.rs::tests581` + `tests343`）：

9. `volatile_timers_announce_their_expiry`：DISABLE / ENCORE 到期行都在、taunt 无行。
10. `items2_cures_the_yawn_sleep`：同单打第 4 条（双打版）。
11. `endturn_order_rerolls_a_speed_tie`：同速两只 LEFTOVERS，30 个种子两种先后都出现。
12. `wrap_chips_the_bound_battler_only`：被绑的那只掉 1/16 + "is hurt by WRAP!"，
    **没被绑的搭档一滴不掉**；清空那一 tick 不咬、播 "was freed from WRAP!"。

改写的旧断言 2 处（`battle.rs::tests::charge_revenge_fakeout` 与 `tests::dream_eater…`）：
原来断言"标记被打一下就消耗掉"，现在按两回合的钟改（`armed at 2 → 1 → 0`）。

## 四、电池（M581，报告在本目录）

三电池都先 `rm -rf` 输出目录再跑（`HEAD = ad64739` 的工作树，含本轮全部改动），
明细见 `battery.log`：

| 电池 | 结果 |
|---|---|
| `content_regression.py` | **23/23 pass** |
| `playthrough_frlg.py` | **pass**，reached `m01`–`m05` |
| `visual_oracle.py` | **19 场景**：18 个 0px + `summary_flip` 26px、ROM 侧 setup 稳定 diff 0px、**校准 3/3** |
| `verify_script_coverage.py` | object scripts **1250/1250/1215（127 commands）**；trigger scripts **491/491/458（塔 6/8）**；可引台词 1443；0 problems |
| `verify_script_coverage.py --calibrate` | **3/3** |
| `verify_story_text.py` | 192 行 0 diff（两层） |
| `extract_*.py --check` | 三张资产表都 up to date |
| `verify_pokemon_data.py` / `verify_trainers_data.py` | 0 diffs / 0 diffs |
| `cargo test -p firered-app` / `-p firered-data` | **1050 通过** / **270 通过** |

归档文件：`battery.log`、`content_report.json`、`playthrough_report.json`、
`visual_report.json`、本 `notes.md`。

三份报告里的 `engine_commit` 记的是跑电池时的 `HEAD = ad64739`（本轮第三块，第四块只动
测试与文档，**引擎源码与该提交的工作树逐字节相同**）。

## 五、刻意不做的（写清楚）

- **WHITE_HERB / MENTAL_HERB**：`ITEMEFFECT_NORMAL` 里与状态树果同属"无 moveTurn 门"的
  一族，但端口没有这两件道具的战斗语义（`ITEMEFFECT_MOVE_END` 那一侧也没做），
  这轮不新开道具族。
- **UPROAR 的 `STATUS2_UPROAR_TURN` 与叫声/动画**：只做计时与文案，表现层不动。
- **`gRandomTurnNumber` 的其它读取方**（如 `Cmd_various` 里的部分判定）：只对齐了
  ENDTURN_ORDER 与出招顺序共用的这一处。
- 单打把"混乱"存进 `player_status`（`StatusCondition::Confusion`），所以同一回合里
  THRASH 的疲劳混乱会让随后的 YAWN 不生效（`ent_yawn` 只在状态为 None 时入睡）——
  这是端口既有的状态模型，不是本轮引入的，测试因此把两条拆开断言。

## 主代理复跑（推送前）

三份报告由主代理在**推送前 HEAD `6d32e0c`** 上重跑并覆盖（`engine_commit` 现即该
提交）：content **23/23**、playthrough **m01–m05**、visual **19 场景**（18×0px +
`summary_flip` 26px）+ **校准 3/3**；另跑 `cargo test -p firered-app` **1050 通过 /
0 失败**、`-p firered-data` **270 通过**；并抽验 notes 里"TAUNT 到期原作没有文案"
一条——`data/battle_scripts_1.s` 只有 `STRINGID_PKMNFELLFORTAUNT` /
`STRINGID_PKMNCANTUSEMOVETAUNT`，确无到期播报，该说法成立。
