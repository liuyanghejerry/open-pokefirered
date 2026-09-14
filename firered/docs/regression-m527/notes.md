# M527：受击钩子的另一半 + FORESIGHT 类型半场 + 剧毒计数 + 状态招收尾

接着 M526 的剩余清单收口：先把 M526 只做了一半的**受击钩子**补完，再做 FORESIGHT 的
类型那一半与 TOXIC 的计数，最后把状态招从 26 个空转清到 10 个。行号为本轮提交时的值。

---

## 1. 受击钩子的另一半（提交 `198e8b9`）

| 效果 | decomp | 说明 |
|---|---|---|
| SYNCHRONIZE | `battle_util.c:2185-2210`，挂钩在 `MOVEEND_SYNCHRONIZE_TARGET/_ATTACKER`（`battle_script_commands.c:4120-4140`） | 中毒/麻痹/灼伤**反弹给施加它的那一只**；TOXIC 在出口降级成普通毒（`:2191/2207`），睡眠与冰冻不反弹 |
| TRUANT | 上线置 1：`battle_script_commands.c:5002-5005`；每回合末取反：`battle_util.c:1868-1870`；门：`battle_util.c:1338-1345` | 上场那回合"is loafing around!"，之后隔一回合一次 |
| SHED_SKIN | `battle_util.c:1835-1856` | 回合末 1/3 治好自身异常 |
| KING'S ROCK | `battle_util.c:2994-3011`（`ITEMEFFECT_KINGSROCK_SHELLBELL`） | 带 `FLAG_KINGS_ROCK_AFFECTED` 的招命中后 `Random() % 100 < 10` 让目标畏缩 |
| SHELL BELL | `battle_util.c:3013-3030` | 打出的伤害 /8（`holdEffectParam = 8`）还给攻击方 |

**双打读法**：五个效果都按"谁挨打谁结算"——SYNCHRONIZE 是每个被打中的持有者各自反弹
给自己的攻击者（盟友不参与），KING'S ROCK / SHELL BELL 走 `move_end_other_hook` 的逐目标
路径（横扫时每个目标各判一次）。TRUANT/SHED_SKIN 是 per-battler 的回合钩子。

**勘误**：任务里提的 `ROCKY_HELMET` 是**四代**道具，本作 item 表里没有（375 项里既无
`ROCKY_HELMET` 也无 `SHELL_BELL` 的四代语义）；`SHELL_BELL` 本身是三代道具 ✓，
已按上面实现。

---

## 2. FORESIGHT 的类型半场（提交 `e518dc5`）

原作的属性表里有一行哨兵 `TYPE_FORESIGHT, TYPE_FORESIGHT, TYPE_MUL_NO_EFFECT`
（`battle_main.c:422`），查表循环遇到它**直接 break**（
`battle_script_commands.c:1305-1313`）——而它正好排在 `NORMAL→GHOST` 与
`FIGHTING→GHOST` 两条 0 倍之前。所以"识破后普通/格斗能打幽灵"= "这两条不生效、
其余不变"：双打在 `strike` 的免疫判定处补一段——被标记的幽灵目标遇到普通/格斗招时，
用去掉 GHOST 属性的副本重算一次相性。

命中侧那一半（闪避等级不再计入，`:1045-1054`）M526 已接。

---

## 3. TOXIC 的剧毒计数（提交 `e518dc5`）

`ENDTURN_BAD_POISON`（`battle_util.c:817-828`）：伤害 = `maxHP/16 × 阶段`，阶段每回合末
+1、封顶 15；普通中毒仍是 1/8。阶段存在 `DoubleBattler.toxic` 上，**换人时随 Battler
重建归零**（对应原作下场清 `&= ~(STATUS1_PSN_ANY | STATUS1_TOXIC_COUNTER)`，
`battle_util.c:2736/2879`），SHED_SKIN / HEAL_BELL / REFRESH 治愈时一并清零；
SYNCHRONIZE 反弹出去的是**普通毒**（测试钉住）。

**勘误（M516/M526 留的错）**：那两轮的文档里写过"三代电系不能麻痹（CanParalyzeType）
没进 `status_immune`"——本轮把 decomp 读了一遍：**火红里根本没有这条**，
`SetMoveEffect` 的 `STATUS1_PARALYSIS` 分支只查 LIMBER
（`battle_script_commands.c:2272-2300`），电系照常被麻痹；地面系免疫 THUNDER_WAVE 走的是
属性表（ELECTRIC→GROUND 0 倍），那条本来就在。文档已改，无需动 `status_immune`。

---

## 4. 状态招收尾：26 → 10 空转

口径同 M516/M526：`power == 0` 的 138 个招式里，双打引擎认不认它（招式名/效果名、
`EFFECT_<STAT>_UP|DOWN` 家族、或 `move_effect()` 映射出的 `MoveEffect` 变体被 match）。

| | 空转招数 | 训练家招式槽 |
|---|---|---|
| M526 后 | 26 / 138 | 8 / 580（1%） |
| **M527 后** | **5 / 138** | **0 / 580** |

本轮接上的 21 个条目（三块提交，逐条 decomp 行号见代码注释）：

- **第三块**（`feb09f1`）：NIGHTMARE（`ENDTURN_NIGHTMARES`）、CURSE
  （`BattleScript_EffectCurse`，`data/battle_scripts_1.s:1478-1505` +
  `Cmd_cursetarget :8093-8108` + `ENDTURN_CURSE`）、GRUDGE
  （`Cmd_trysetgrudge :9061-9072` + 击倒扣光 PP `:2894-2910`）、DESTINY_BOND
  （`:2879-2889`）、LOCK_ON / MIND_READER（`STATUS3_ALWAYS_HITS`）、
  MEAN_LOOK / SPIDER_WEB / BLOCK（`EFFECT_MEAN_LOOK`）、CONVERSION
  （`Cmd_tryconversiontypechange`）、MIRROR_MOVE（`Cmd_mirrormove`）、TRICK
  （`Cmd_tryswapitems`）、BELLY_DRUM（`Cmd_maxattackhalvehp`）、PAIN_SPLIT
  （`Cmd_painsplitdmgcalc`）、STOCKPILE / SPIT_UP / SWALLOW
  （`battle_script_commands.c:6560-6645`）、BATON_PASS（`Cmd_batonpass`）。
- **第四块**（`38ce042`）：PERISH_SONG（`Cmd_trysetperishsong :8133-8159` + 回合末
  `battle_util.c:1117-1134`）、REFRESH、TICKLE（`EFFECT_TICKLE → MultiDrop`）、
  SKILL_SWAP（`Cmd_tryswapabilities :8999-9017`）、RECYCLE
  （`Cmd_tryrecycleitem :9366-9385`）。

**双打专属核对**（本轮几处值得记的）：
- **PERISH_SONG** 按原作把**使用者自己也算进去**（`Cmd_trysetperishsong` 遍历
  `gBattlersCount`，只排除已经挂着的与 SOUNDPROOF），所以双打里是自己 + 盟友 + 两只对手
  一起倒数——这条最容易被想当然地写成"只给对方挂"。
- **BATON_PASS** 要**换人**：原作弹队伍界面让玩家选接棒对象，骨架取己方第一个还能打的
  （代码注释与本节都标明这是简化）。
- **SPIT_UP** 的伤害 = 基础威力 × 蓄力层数（`Cmd_stockpiletobasedamage`），
  实现在 `strike` 的威力准备处，层数用完清空。
- **MEAN_LOOK / TRICK / SKILL_SWAP / RECYCLE** 都按 MOVE_TARGET_SELECTED 选一只，
  双打里可以从两个对手里挑。

**仍未接的 5 招**（且**在 742 个训练家的显式 moveset 里一次都没出现**，即 0/580）：
`MIMIC` / `METRONOME` / `SKETCH` / `SLEEP_TALK` / `ASSIST` —— 正好是同一族的
"调用另一招"（需要一套随机/复制的招式调用器），本轮没做，留给下一刀。

---

## 5. 测试映射（4 个新模块，14 个测试）

| 测试 | 钉的规则 |
|---|---|
| `synchronize_reflects_the_right_statuses` | 麻痹反弹回施加者；睡眠不反弹 |
| `truant_loafs_every_other_turn` | 上场回合偷懒、下回合能动 |
| `shed_skin_cures_sometimes` | 24 seed 里蜕皮/不蜕皮两态 |
| `kings_rock_and_shell_bell` | 畏缩有/无两态；铃铛把伤害的 1/8 还回来 |
| `foresight_lets_normal_moves_hit_ghosts` | 标记前 0 伤害 + "doesn't affect"、标记后有伤害；火焰对照 |
| `toxic_damage_climbs_and_resets_on_switch` | 25/50/75 三档 + 普通毒 50 对照 + 换人归零 |
| `synchronize_downgrades_toxic` | 反弹回去的是普通毒且源确已中毒 |
| `nightmare_haunts_only_the_sleeping` | 醒着失败、睡着中招并掉 1/4 |
| `curse_ghost_and_mundane_paths` | 幽灵付半血上咒（回合末 1/4）；非幽灵付半血换能力 |
| `grudge_and_destiny_bond` | PP 清零 + 同归于尽 |
| `locks_swaps_and_the_baton` | 必中、钉人、换道具、能力等级接棒 |
| `belly_drum_pain_split_stockpile_and_echoes` | 腹鼓/分担痛楚/变色/鹦鹉学舌/蓄力-吞下 |
| `perish_song_fuses_the_whole_field` | 全场引信（含自己）+ SOUNDPROOF 免疫 + 归零倒地 |
| `refresh_tickle_skill_swap_and_recycle` | 焕然一新（睡眠不治）/挠痒/特性交换/道具回收 |

**证伪实验**：把本轮实现整块还原（钩子直接返回、19 个招式分支空转、SYNCHRONIZE/TRUANT/
SHED_SKIN 的门摘掉、两个道具不生效、FORESIGHT 类型半场与剧毒计数不生效、灭亡歌引信不跑）
后跑 `cargo test -p firered-app double_battle::tests527` → **13 FAILED / 1 passed**；
恢复后 14 全绿。还原态唯一还通过的是 `synchronize_downgrades_toxic`（它原先只检查"反弹
回去的那份没有剧毒标记"，没有反弹自然通过）——已补一条"源确已中毒"的前置断言，
把这条测试也钉到新行为上。

---

## 6. 回归结果

- `cargo test -p firered-app`：**793 通过 / 0 失败**（基线 779 + 14）
- `cargo test -p firered-data`：**208 通过 / 0 失败**
- `cargo test -p firered-app --features audio`：**798 通过 / 0 失败**
- `python3 firered/scripts/content_regression.py --output /tmp/m527-content`：**13/13 pass**
- `python3 firered/scripts/playthrough_frlg.py --output /tmp/m527-play`：**m01–m05 全 pass**
  （m03/m05 各出现一次 whiteout 重试后通过）
- `python3 firered/scripts/visual_oracle.py --output /tmp/m527-vo`：**18/18 pass**、
  校准 3/3（`calibration_ok: true`）；17 个场景 0px，`summary_flip` 仍 26px（0.0677%）
  ——与 M526 基线一致，**没有漂移**
- **RNG 说明**：本轮新增的掷骰（KING'S ROCK 的 `%100`、SHED_SKIN 的 `%3`、剧毒没有掷骰）
  都在双打路径内；oracle 的四个战斗场景停在行动菜单之前，没有漂移。
