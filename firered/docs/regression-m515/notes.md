# M515：双打第一刀（目标选择 / 扩散伤害 / FOLLOW_ME + LIGHTNING_ROD）

先测量再动手：把 `src/battle_util.c` 的 `GetMoveTarget`、`battle_main.c` 的
`HandleAction_UseMove` 目标段、`battle_script_commands.c` 的扩散招机制与
`pokemon.c` 的 `CalculateBaseDamage` 逐条读了一遍，再和本仓库
`firered/crates/firered-app/src/double_battle.rs` 对照。下面是差距清单与本刀的子集
（行号为本轮提交时的值）。

---

## 1. 差距清单（测量结果）

### 1.1 已经对上的（本刀不动）

| 规则 | decomp | 本仓库 |
|---|---|---|
| 四人回合顺序：优先度 → 速度 → 同速掷币 | `battle_main.c:3400` `GetWhoStrikesFirst` | `resolve_turn`（:661） |
| 玩家双打开目标菜单、目标闪烁 | `battle_controller_player.c:470-500` | `needs_target`（:2866）/`target_blink_off`（:2897） |
| BOTH 招命中两个敌人、每目标独立命中判定 | `battle_script_commands.c:4306-4330`（`MOVEEND_NEXT_TARGET`） | 扩散分支（:1200）逐目标 `strike` |
| 目标倒下后改打另一个活着的敌人 | `battle_main.c:4068-4086`（absent → 翻边） | `pick_target` 末段 |
| HELPING_HAND ×15/10 | `battle_script_commands.c:1219` | `helping_hand` 标记 |
| 天气 5 回合 / 伤害随机 85-100% / 徽章加成 / LEVITATE / INTIMIDATE | M354/M372/M406 | 同名单测 |

### 1.2 缺的（按影响排序）

1. **`MOVE_TARGET_BOTH` 不减半**（22 招）。原作把 `/2` 写在
   `CalculateBaseDamage` 里，条件是**双打且守方一侧两只都活着**：
   `pokemon.c:2552-2554`（物理分支）、`2603-2605`（特殊分支），
   `CountAliveMonsInBattle(BATTLE_ALIVE_DEF_SIDE) == 2`（`pokemon.c:2674-2683`）。
   影响的 22 招：SURF / BLIZZARD / ROCK_SLIDE / HEAT_WAVE / ERUPTION /
   WATER_SPOUT / MUDDY_WATER / HYPER_VOICE / AIR_CUTTER / SWIFT / RAZOR_LEAF /
   TWISTER / ICY_WIND / POWDER_SNOW / BUBBLE / ACID / RAZOR_WIND（伤害）+
   GROWL / LEER / TAIL_WHIP / STRING_SHOT / SWEET_SCENT（变化招，只降能力，
   本来就不吃 `/2`）。
   **本仓库此前给全额**，即这 17 个伤害招在双打里多打一倍。
2. **`MOVE_TARGET_FOES_AND_ALLY`（EARTHQUAKE / SELF_DESTRUCT / EXPLOSION /
   MAGNITUDE / TEETER_DANCE）的两处偏差**：
   ①本仓库给友军 **1/2** 伤害——原作**没有**这条，`/2` 的条件只写
   `MOVE_TARGET_BOTH`（同一段 `pokemon.c:2553`），友军照吃全额；
   ②横扫顺序本仓库是"先两敌、后友军"，原作是
   `selectfirstvalidtarget` + `jumpifnexttargetvalid`（`battle_script_commands.c:8532-8542`、
   `6307-6330`）按 **battler id** 升序跳过攻击者——对玩家左位（id 0）来说是
   **敌左 → 我方右（友军）→ 敌右**，敌左位（id 1）则是**我左 → 我右 → 自己的友军（最后）**。
   顺序会影响每目标的命中/伤害/会心 RNG 消耗与播报次序。
3. **FOLLOW_ME 在双打完全空转**。原作 `Cmd_setforcedtarget`
   （`battle_script_commands.c:8702-8706`）写 `gSideTimers[side].followmeTimer = 1` +
   `followmeTarget`，目标选择时 `battle_main.c:4027-4033`（`MOVE_TARGET_SELECTED`）
   与 `battle_util.c:3067-3071`、`3098-3099`（`MOVE_TARGET_RANDOM`）都改成打它，
   回合末 `TurnValuesCleanUp` 清掉（`battle_main.c:3653-3654`）。
4. **LIGHTNING_ROD 在双打没有效果**。原作在 `battle_main.c:4035-4085` 里找对面
   拥有者（排除已选目标），把目标改成它并置 `lightningRodRedirected`，
   由 `Cmd_attackcanceler`（`battle_script_commands.c:888-895`）播报
   `BattleScript_TookAttack`（`battle_message.c:292` "{X}'s LIGHTNING ROD took the attack!"）；
   注意三代**只管重定向，不免疫**——`TookAttack` 末条是 `return`，招式照打。
5. **`MOVE_TARGET_RANDOM`（THRASH / PETAL_DANCE / OUTRAGE / UPROAR，
   `target = 4`）沿用菜单给的目标**。原作在双打里 `Random() & 1` 二选一
   （`battle_main.c:4095-4115`，`battle_util.c:3096-3101`），玩家根本不选目标
   （`battle_controller_player.c:472` 已把 RANDOM 排除在可选之外，本仓库 UI 也已排除）。
6. **双打 AI 的目标**：`enemy_action` 逐目标算分，却把算出的目标丢掉、一律打 foe
   slot 0。原作的 AI 目标由 `BattleAI_SetupAIData`（`battle_ai_script_commands.c:316-323`）
   掷币决定：`gBattlerTarget = Random() & BIT_FLANK`（0/2，缺席时翻边），
   而且这就是 `battle_controller_opponent.c:1377-1382` 发出去的目标——
   AI 是对着掷中的那一只评分、也打那一只。
7. **TEETER_DANCE 只混乱一只**。原作 `BattleScript_EffectTeeterDance`
   （`data/battle_scripts_1.s:2566-2589`）遍历 `gBattlerTarget = 0..gBattlersCount`
   跳过攻击者——**友军也被混乱**。

### 1.3 仍然缺（本刀没做，见 §4）

状态招空转（约 104 招）、特性只有 LEVITATE/INTIMIDATE、双打画面、光墙/反射盾的双打
2/3 档、Pressure 的逐目标 PP、COUNTER/MIRROR_COAT 的双打目标等。

---

## 2. 本刀实现的子集（6 条 + 1 条搭车）

代码全在 `firered/crates/firered-app/src/double_battle.rs`。

1. **`MOVE_TARGET_BOTH` 的 `/2`**（扩散分支 :1200-1237 + `strike` 的 `spread_half` 参数
   :1963-1966）。除以 2 的位置照原作放在 `CalculateBaseDamage` 内：**先于**天气修正、
   **先于**会心与 85-100% 随机（原作的 `/2` 也在 `pokemon.c` 那两段里、weather 之前）。
   条件是 `alive_on(守方) == 2`，且**逐个目标现读**——ROM 对第二个目标是重跑整段命中
   脚本（`MOVEEND_NEXT_TARGET`），所以"第一只被打死以后，第二只不再减半"是原作行为。
2. **FOES_AND_ALLY 的友军全额 + battler-id 横扫顺序**（新 `sweep_targets` :1755-1773，
   battler id 由 `battler_index` :48-56 给出）。BOTH 类仍只扫两敌（原作的
   `MOVEEND_NEXT_TARGET` 只追加"当前目标的同伴"）。
3. **FOLLOW_ME**（新字段 `followme: [Option<usize>; 2]`，`:262-268` 声明，`:338` 初始化；
   `EFFECT_FOLLOW_ME` 分支 :1186-1194；重定向在 `pick_target` 第一段 :1815-1823；
   回合末 `self.followme = [None, None]` :875-877）。只对**对面**生效（原作的
   `GetBattlerSide(attacker) != GetBattlerSide(followmeTarget)`），本体倒下即失效。
4. **LIGHTNING_ROD**（`pick_target` 第二段 :1825-1850）：电系招 +（对面有持有者且
   不是已选目标）→ 目标改为持有者，并压一条 "{X}'s LIGHTNING ROD took the attack!"；
   伤害照旧落在持有者身上（三代不是免疫）。
5. **`MOVE_TARGET_RANDOM` 的二选一**（`pick_target` 第三段 :1851-1856，`self.rng.next(2)`
   对应 `Random() & 1`）。
6. **双打 AI 目标掷币**（`enemy_action` :552-564 掷币选目标，:569-597 只对该目标评分，
   :620-634 把评分用的目标一起发出去）。`firered-data` 侧补了
   `TARGET_RANDOM`（`pokedex.rs:129`）。
7. **（搭车）TEETER_DANCE 全场混乱**（:1594-1605）：走同一套 `sweep_targets`。

---

## 3. 测试映射（`double_battle.rs` 的 `mod tests515`，9 个）

| 测试 | 钉的规则 | 改回旧行为时 |
|---|---|---|
| `target_both_halves_with_two_foes_up` | BOTH 在两只都活着时减半（SURF 逐目标对 `calc_damage_ctx/2` 的 85-100% 带内） | **FAIL**（全额 → 落在带外） |
| `target_both_halving_lifts_once_a_foe_falls` | `/2` 逐目标现读：第一只被打死后第二只吃全额 | **FAIL**（若改成"一律减半"） |
| `earthquake_ally_takes_the_full_roll` | FOES_AND_ALLY 的友军吃全额 | **FAIL**（若改回友军 1/2） |
| `earthquake_sweeps_the_ally_between_the_foes` | 横扫顺序 = 敌左 → 友军 → 敌右（三方 KO 的播报次序） | **FAIL**（若改回"先两敌后友军"） |
| `follow_me_lures_the_foes_off_the_partner` | FOLLOW_ME 把对面的攻击全吸到自己身上、且只持续一回合 | **FAIL**（无重定向：先跑"同一 seed 无诱饵"的对照局，确认 AI 本来会打友军，再跑诱饵局） |
| `lightning_rod_draws_electric_moves` | 电系招被持有者吸走 + 播报，选中的那只毫发无伤 | **FAIL**（无重定向：被打的是选中目标） |
| `random_target_moves_roll_between_the_foes` | RANDOM 招 12 个 seed 里两只都被打过（动作里写的始终是 slot 0） | **FAIL**（固定打 slot 0 → 右位 0 次） |
| `ai_elects_its_target_by_coin_flip` | AI 目标掷币：16 个 seed 里两个玩家槽都被打过 | **FAIL**（固定 slot 0 → 左位 0 次） |
| `teeter_dance_confuses_the_ally_too` | TEETER_DANCE 连友军一起混乱、自己不中 | **FAIL**（只混乱一只） |

**反向验证**（把实现改回旧行为后跑 `cargo test -p firered-app double_battle::tests515`）：

- **变体 A**（六条机制全部还原成 M514 前的样子：BOTH 不减半、友军吃 1/2、先敌后友、
  无 FOLLOW_ME 重定向、无 LIGHTNING_ROD、RANDOM 沿用所选目标、TEETER_DANCE 单目标、
  AI 固定打 slot 0）：**8 failed / 1 passed** —— 只有
  `target_both_halving_lifts_once_a_foe_falls` 通过（"从不减半"下它本来就该过）。
- **变体 B**（只把 `/2` 改成"BOTH 一律减半"，即不现读存活数）：**1 failed / 8 passed**
  —— 失败的正是 `target_both_halving_lifts_once_a_foe_falls`。

两条辅助断言（都为通过态）：`target_both_halving_lifts_once_a_foe_falls` 用 40 个 seed
扫掉会心局（会心 ×2 会污染 85-100% 带），`follow_me_…` 用"同 seed 对照局"证明旧行为
确实会打到友军，不依赖 AI 的掷币落点。

**其它测试的连带修改**（不是放宽断言，是同一回合里多了一个随机目标）：

- `tests::earthquake_hits_both_foes_and_ally_half` → 更名
  `earthquake_hits_both_foes_and_ally`：友军 1/2 的旧断言按原作删掉，精确的"全额"带
  移到 `tests515::earthquake_ally_takes_the_full_roll`（那里扫会心 seed）。
- `tests320::surf_sweeps_both_foes_without_ally`：AI 目标现在是掷币，友军可能挨对面的
  TACKLE —— 该测试把友军换成幽灵系（普通招打不动），于是"友军 HP 不变"仍然只测 SURF 的
  目标类别。
- `tests325::leftovers_and_berry_hold_effects`：同理，队长改为手工掉血、友军换幽灵系，
  否则"回合末能不能回血"会取决于 AI 这一拍打谁。

---

## 4. 剩余差距（下一刀的候选）

- **状态招在双打仍空转**（M372 记的约 104 招）：PROTECT/DETECT、替身、寄生种子、
  光墙/反射盾、鬼火、四个天气招（天气机器在，招本身的分支未接）、催眠/剧毒等。
  其中 PROTECT 与光墙/反射盾是最影响双打体感的三个。
- **光墙/反射盾的双打档**：`pokemon.c:2546`（反射）、`2597`（光墙）在双打是
  `2 * (damage / 3)` 而非 `/2`；本仓库双打根本没有这两面墙。
- **Pressure 的逐目标 PP**：`battle_script_commands.c:1130-1141` ——
  `FOES_AND_ALLY` 数全场、`BOTH`/`OPPONENTS_FIELD` 数对面，本仓库一律 -1。
- **COUNTER / MIRROR_COAT 的双打目标**：`battle_script_commands.c:7567-7585` 打"最后
  打我的人"并可被 FOLLOW_ME 改写，本仓库打的是菜单选的目标。
- **特性只有 LEVITATE / INTIMIDATE** 两个（本刀加了 LIGHTNING_ROD 的**重定向**，但仍无
  其它 74 个特性；单打侧同样如此）。
- **双打画面**仍是黑底文字屏（`double_battle.rs` 的 `draw`），四个血条框的滑入已接。
- **`MOVE_TARGET_DEPENDS` 家族**（COUNTER/MIRROR_COAT/SLEEP_TALK/…，9 招）在双打没有
  自己的目标规则；`MOVE_TARGET_OPPONENTS_FIELD`（SPIKES）未按双打档区分。
- **`AI_CheckViability` 的双打分支**（`battle_ai_script_commands.c:437-448`）与
  `AI_DoubleBattle` 一样在火红不触发（M513 已记），但本仓库的 AI 仍是"对掷中的目标
  评分"，原作的 `AI_CBM_*` 双打分派未逐条核对。

## 5. 回归结果

- `cargo test -p firered-app`：**650 通过 / 0 失败**（基线 641 + 9 个新测试）
- `cargo test -p firered-data`：**187 通过 / 0 失败**
- `cargo test -p firered-app --features audio`：**655 通过 / 0 失败**
- `python3 firered/scripts/content_regression.py --output /tmp/m515-content`：**13/13 pass**
  （含 `route14-twins-double-battle` 这个双打场景）
- `python3 firered/scripts/visual_oracle.py --output /tmp/m515-vo`：**18/18 pass**、校准 3/3
  （`calibration_ok: true`）；17 个场景 0px，`summary_flip` 仍是既有的 **26px（0.0677%）**
- **RNG 说明**：本轮新增两处掷币——`MOVE_TARGET_RANDOM` 与双打 AI 目标——都只在双打
  回合推进时消耗（`enemy_action` 每只敌方各一次），四个战斗场景都停在行动菜单之前，
  所以 oracle 没有漂移（逐像素对比结果与 M514 基线一致）。双打路径的 RNG 位置确实变了：
  `enemy_action` 现在多抽一次 `Random() & BIT_FLANK` 等价物，凡依赖双打 RNG 流位置的
  测试都改用"扫种子"（`target_both_halving_lifts_once_a_foe_falls` 等 3 个新测试）
  或改写成不依赖该位置（3 个既有测试）。
