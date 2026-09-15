# M548：敌方 AI 使用道具（AI 线的最后一块）

M513/M514 做出了出招与换人；`battle_ai_switch_items.c` 里剩下 **道具**：
`ShouldUseItem`（:562-674）/ `GetAI_ItemType`（:546-560）这一族，以及本端口
原先那条"残血喝药、中毒解毒"的简化实现（M513 临时版）。本轮把它接到原作
规则上，并复用玩家侧刚做完（M545/M546）的道具效果表。

代码：`firered/crates/firered-app/src/battle.rs`（`TrainerItems` / `ai_item_type` /
`AiItemType` / `ai_should_use_item` / `ai_cure_flags` / `ai_x_stat_flags` /
`ai_cure_message_line` / `ai_apply_item` / `try_enemy_item`），
共用表在 `firered/crates/firered-app/src/bag_use.rs`。

---

## 1. 测量：原作什么时候、用什么、按什么判据用道具

**时机**：`OpponentHandleChooseAction`（`battle_controller_opponent.c:1339-1343`
→ `CONTROLLER_CHOOSEACTION`）第一件事就是 `AI_TrySwitchOrUseItem()`
（`battle_ai_switch_items.c:358-400`）——即**每回合的行动选择阶段**，在
`OpponentHandleChooseMove`（:1347，`BattleAI_ChooseMoveOrAction`）之前。
返回 `B_ACTION_USE_ITEM` 时该 battler 这回合的行动就是道具，**不再出招**
（`HandleAction_UseItem`，`battle_main.c:4150-4227`）。
顺序上先判定换人（`ShouldSwitch`）再判定道具，两者互斥。

**道具有哪些**：`gTrainers[].items[]`（最多 4，`MAX_TRAINER_ITEMS`），
战斗开始时由 `BattleAI_HandleItemUseBeforeAISetup`
（`battle_ai_script_commands.c:262-286`）抄进
`BATTLE_HISTORY->trainerItems` + `itemsNo`，且**只对普通训练家战**生效
（秘密基地 / 训练家塔 / e-reader / 对战塔 / Safari / 连线都被排除）。
本仓库实测：**742 行训练家里只有 60 行带道具**，种类只有四种 ——
FULL_RESTORE ×65、HYPER_POTION ×23、FULL_HEAL ×6、SUPER_POTION ×4
（`assets/trainers.json`）。也就是说**火红里只会走到下面三类**：
`AI_ITEM_FULL_RESTORE` / `AI_ITEM_HEAL_HP` / `AI_ITEM_CURE_CONDITION`；
X 道具与护身符（`AI_ITEM_X_STAT` / `AI_ITEM_GUARD_SPECS`）没有任何训练家携带。

**判据**（`ShouldUseItem`，逐条）：

| 行 | 规则 |
|---|---|
| :546-560 | `GetAI_ItemType`：FULL_RESTORE → `ITEM4_HEAL_HP` → `ITEM3_STATUS_ALL` → `ITEM0/1/2`（X 道具）→ `ITEM3_GUARD_SPEC` → 都不中 = `AI_ITEM_NOT_RECOGNIZABLE` |
| :568-573 | `validMons` = 队伍里活着的宝可梦数 |
| :580 | **预算规则**：`if (i && validMons > (itemsNo - i) + 1) continue;` —— 队伍还大时靠后的槽位不看 |
| :587-597 | FULL_RESTORE：`hp < maxHP/4` 且 `hp != 0` |
| :599-604 | HEAL_HP：药量为 0 或 `hp == 0` → 跳过；否则 `hp < maxHP/4` **或** `maxHP - hp > 药量` |
| :606-636 | CURE_CONDITION：按 ITEM3 位与身上异常比对（SLEEP 0x20 / POISON 0x10 / BURN 0x8 / FREEZE 0x4 / PARALYSIS 0x2 / CONFUSION 0x1），命中就记进 `AI_itemFlags` |
| :639-655 | X_STAT：**只在 `isFirstTurn`**；同样写 `AI_itemFlags` |
| :657-660 | GUARD_SPECS：`isFirstTurn` 且该侧 `mistTimer == 0` |
| :662-663 | NOT_RECOGNIZABLE：**直接 `return FALSE`**，把后面所有槽位一起废掉（原作 quirk） |
| :667-669 | 决定用：`B_ACTION_USE_ITEM` + 记 `chosenItem` + **该槽清零**（不压缩数组，预算规则要数槽位） |

**效果怎么落地**：`HandleAction_UseItem`（`battle_main.c:4150-4227`）按
`AI_itemType` 选 `gBattlescriptsForUsingItem[]`（`data/battle_scripts_2.s:36-42`）
里的脚本，其中 `useitemonopponent` = `Cmd_useitemonopponent`
（`battle_script_commands.c:6050-6056`）→ **`PokemonUseItemEffects(&gEnemyParty[...],
gLastUsedItem, …)`** —— 与玩家用道具**同一支例程**。

**消息/演出**（`data/battle_scripts_2.s:134-169`，四个脚本结构一致）：
`printstring STRINGID_EMPTYSTRING3`（空页）→ `pause B_WAIT_TIME_MED` →
`playse SE_USE_ITEM` → `printstring STRINGID_TRAINER1USEDITEM`
（`{训练家职业} {训练家名}\nused {道具}!`，`battle_message.c:465`）→
`useitemonopponent` → 效果行：

| 类型 | 效果行 | 来源 |
|---|---|---|
| FULL_RESTORE / HEAL_HP | `{在场名}'s {道具}\nrestored health!` | `sText_PkmnsItemRestoredHealth`（battle_message.c:496） |
| CURE_CONDITION | `{在场名}'s {道具}\n<后缀>` | `gTrainerItemCuredStatusStringIds`（:1195-1203），后缀由 `HandleAction_UseItem:4178-4193` 的 `MULTISTRING_CHOOSER` 取**最低置位**（混乱单独命中时报"snapped it out of confusion!"） |
| X_STAT | `Using {道具}, the {属性}\nof {在场名} rose!` / DIRE_HIT `{在场名} used\n{道具} to hustle!` | `gStatUpStringIds`（:1010-1018）+ `sText_UsingItemTheStatOfPkmnRose`（:308）/ `sText_PkmnUsedXToGetPumped` |
| GUARD_SPECS | `{在场名} became\nshrouded in MIST!` | `gMistUsedStringIds`（:1052-1056）+ `gBattleText_MistShroud`（:151） |

药量取自 ROM 自己的表 `src/data/pokemon/item_effects.h`：Potion 20（:1-4）、
Super Potion 50、**Hyper Potion 200**（:37-40）、Max Potion / FULL_RESTORE 是
`ITEM6_HEAL_HP_FULL`（0xFF）。

## 2. 本端口原状（改动前）与本轮做法

改动前只有一条 M513 临时实现：名字表（POTION 系 + FULL_HEAL）、固定
`hp < max/4` / 有异常即用、效果另写一小套（自己算药量、自己清异常）、消息
`"{trainer} used its {item}!"` 单行、**没有托盘概念**（`Vec<String>` 用完
`remove`），也没有回合归属处理（见 §5 的 bug）。

本轮：

- **`TrainerItems`**（battle.rs）：4 槽托盘 + `no`（= `itemsNo`，开战时记下、
  之后不动），`spend(slot)` 只清槽不压缩 `valid_mons`（`ai_should_use_item`
  把活着的在场 + `enemy_queue` 数出来）。
- **`ai_item_type`** 按 `GetAI_ItemType` 的顺序落到端口的数据字段上：
  `FULL_RESTORE`（名字）→ `bag_use::hp_heal`（= ITEM4_HEAL_HP，含
  REVIVE 的 `ITEM4_REVIVE|ITEM4_HEAL_HP`）→ `bag_use::cure_spec`
  （= ITEM3_STATUS_ALL）→ `bag_use::x_stat_kind` / DIRE_HIT（ITEM0/1/2）→
  `GUARD_SPEC`（ITEM3_GUARD_SPEC）→ 其余 `NotRecognizable`（**中止扫描**）。
- **判据逐条照抄**（含 `:580` 的预算规则、`:599-604` 的"伤口大于药量"、
  `:639/:657` 的 `isFirstTurn`）。`isFirstTurn` 用 `battle_turn == 1` 近似
  （与 M513 的 Fake Out 判据同一处，注释里写明）。
- **效果复用玩家侧同一张表**：`crate::bag_use::apply_item_to_pokemon`
  （对应 `Cmd_useitemonopponent` → `PokemonUseItemEffects`），药量/异常/满血
  治疗都走它；X 道具的"哪个属性"表抽成 `bag_use::x_stat_kind`，
  单打、双打、敌方 AI 三处共用（原来三处各写一个 match）；护身符骑
  `enemy_mist`（= `gSideTimers[side].mistTimer = 5`）。
- **消息照原作**：新增 `Step::ShowTextPage(第一行, 第二行)`（`printstring` 自带
  换行的两行同屏），敌方道具按"空页 → `{训练家} / used {道具}!` → 效果行"三拍
  推进；`SE_USE_ITEM`（id 1）进同一 sfx 总线；治疗时 `hp_anim` 让血条从旧值滚到
  新值（`healthbarupdate`）。

## 3. 测试映射（哪条规则由哪个测试覆盖）

`battle.rs` 新增 6 条 + 改写 `game.rs::trainer_ai_uses_items` 1 条：

| 测试 | 覆盖 |
|---|---|
| `ai_item_heal_thresholds_follow_should_use_item` | 1/4 血线（:587-593 / :599）、"伤口大于药量"（:599-604，150HP/缺 250 触发、350HP/缺 50 不触发）、FULL_RESTORE 的满血治疗与顺带清异常、两行消息原文 |
| `ai_item_cure_messages_pick_the_lowest_bit` | 六种异常后缀（毒/睡/混乱/麻/冻/烧）与"混乱单独命中报 0 号"（battle_main.c:4178-4193）、单异常道具只在对应异常上触发、无异常不触发 |
| `ai_item_budget_rule_skips_later_slots` | `:580`：1 只宝可梦时槽 1 可用，5 只时被跳过；`itemsNo` 开战即定 |
| `ai_item_unknown_item_aborts_the_scan` | `:662-663`：ETHER（ITEM4_HEAL_PP，无 AI 类别）在槽 0 会挡住槽 1 的药；REVIVE 归 HEAL_HP 不中止、但共享表对活着的宝可梦无事可做 |
| `ai_item_x_stat_and_guard_spec_only_on_the_first_turn` | `:639-660`：X ATTACK 第一回合用（+1 段、消息 "Using X ATTACK, the ATTACK / of RATTATA rose!"）、第二回合不用；DIRE_HIT 走 "to hustle!"；GUARD_SPEC 上 MIST、MIST 已在则不用 |
| `ai_item_spends_the_turn_and_the_slot` | `B_ACTION_USE_ITEM`：用掉即清槽、当回合敌人**不出招**（连"flinched!"都没有） |
| `game.rs::trainer_ai_uses_items` | 游戏层一条链（plan_turn）：HYPER_POTION 低于 1/4 触发并按 ROM 的 200 治疗、槽 1 的 FULL_HEAL 治中毒 |

**撤销实现 FAIL 的验证**（照 M513/M514 的做法，两个实验）：

1. 关掉"预算规则 / NOT_RECOGNIZABLE 中止 / AI_itemFlags 在效果前捕获 /
   enemy_action_spent"四处 → `ai_item_budget_rule_*`、`ai_item_unknown_item_*`、
   `ai_item_cure_messages_*`、`ai_item_spends_the_turn_*` **4 条 FAILED**。
2. 关掉"伤口大于药量"这一支与 `isFirstTurn` 门 → `ai_item_heal_thresholds_*`
   与 `ai_item_x_stat_and_guard_spec_*` **2 条 FAILED**。

## 4. 证据帧（`docs/regression-m548/`，由 `shots.py` 现场驱动 Misty 战）

Misty（LEADER_MISTY，`items = [SUPER_POTION]`）的水战：玩家带一只 10 级 SNORLAX
+ SEISMIC_TOSS（伤害恒等于等级 → 每次整 10 点），把 STARYU（38 上限）削到 8
（< 38/4 = 9.5），下一回合 AI 就喝药：

1. `1-foe-low.png` —— 削到 8/38（红条）时的行动菜单（触发条件成立）
2. `2-trainer-used.png` —— `LEADER MISTY / used SUPER POTION!`（`ShowTextPage` 两行）
3. `3-restored.png` —— `STARYU's SUPER POTION / restored health!`

（帧里 "STARYU's" 的撇号不显示：本端口字体的 `ascii_to_code('\'')` 无字形，
是既有的字表缺口，与本轮无关，记在这里备查。）

## 5. 接线时发现并修掉的三处偏差

1. **"用道具/换人当回合不出招"一直是坏的**：`plan_turn` 把这件事记成
   `enemy_flinched = true`，可这个旗标在同一个函数后半段的"回合开始清旗"块里
   又被清掉 —— 敌人喝完药照样再打一拳（M513 的换人同理）。现在清旗提到
   `plan_turn` 最前面的 `clear_turn_flags()`（回合开始），并新增
   `enemy_action_spent`：用了道具/换人就没有招式行动，**也不打 "flinched!"**
   （原作是 `B_ACTION_USE_ITEM`，不是硬直）。`ai_item_spends_the_turn_and_the_slot`
   钉住这条；M514 的换人链测试也顺带吃到了修复。
2. **HYPER_POTION 药量 120 → 200**：ROM 的 `sItemEffect_HyperPotion` 第 6 字节
   就是 200（`src/data/pokemon/item_effects.h:37-40`），端口手写的表写成了 120。
   敌方 AI 复用同一张表时会照着错值治疗，所以一并改正（test 改名
   `hyper_potion_heals_200_like_the_rom`）。
3. **战斗中的异常只活在 battle 侧镜像里**：队伍行要到换人/战斗结束才回写
   （`battle.rs:2878` 一带），于是共用表读 `mon.status` 时会以为"没异常"——
   玩家在战斗中被下毒再喝 FULL_HEAL 会**不消耗也不治病**。现在玩家与敌方
   两条路径都把镜像先写进副本再交给共用表（新增 `status_option` 助手），
   各有一条测试。

## 6. 仍剩的差距

- **双打敌方不会用道具**：`double_battle.rs` 的 AI 自成一套（`enemy_action`
   的伤害启发式），没有道具行动这一相位；玩家侧 M545 已能用于双打，敌方侧
   留待下一刀（要动 `Action` 结构与行动结算）。
- **`ShouldUseItem` 之外的道具 AI 分支**：原作同一个函数里没有别的入口，
  但**换人+道具的互斥顺序**已照抄；`AI_itemFlags` 的多状态同时命中（本端口
  `StatusCondition` 一次只有一个状态 + 混乱同槽）无法复现"毒+睡一起被
  FULL_HEAL 治"的取位分支（代码写了通用循环，测试只覆盖单状态）。
- **REVIVE 家族**：按 ROM 字节归 HEAL_HP，但共享表对活着的宝可梦无事可做，
  于是永不触发（火红没有训练家带复活药，测量见 §1）。
- **`GetAI_ItemType` 走的是端口的数据字段而非 `ITEM0..4` 原始字节**：
  ITEM4_HEAL_PP / ITEM4_REVIVE 之类的细分只能靠名字表补
  （ETHER 被归类为 NotRecognizable 是正确的，但 X 道具的位细分靠名字）。
- 敌方**道具动画**（原作 `useitemonopponent` 只更新血条/状态图标）没有额外
  演出可接；`SE_USE_ITEM` 已进总线，但本仓库只渲了 7 个 SE，SE_USE_ITEM
  还没渲成 wav（M511/M512 的清单里没有）。

## 7. 回归结果

- `cargo test -p firered-app`：**861 通过 / 0 失败**（基线 855 + 新增 6）
- `cargo test -p firered-data`：**229 通过 / 0 失败**
- `cargo test -p firered-app --features audio`：**869 通过 / 0 失败**（基线 863 + 6）
- `python3 firered/scripts/content_regression.py`：**13/13 pass**（`/tmp/m548-content`）
- `python3 firered/scripts/playthrough_frlg.py`：**m01–m05 全过**（`/tmp/m548-play`）
- `python3 firered/scripts/visual_oracle.py`：**十九场景保持原样**、校准 3/3
  （`/tmp/m548-vo`；`SCENE_EXCLUDE` 未动）。本轮不新增 RNG 抽取
  （`ShouldUseItem` 全是阈值，没有 `Random()`），画面侧的改动只有新的消息
  页与"敌人用道具那回合不出招"，两者都不在 oracle 的采样窗口里。
