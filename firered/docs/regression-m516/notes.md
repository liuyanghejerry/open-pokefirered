# M516：双打状态招（PROTECT / 屏幕 / SAFEGUARD / MIST / 替身 / 异常族）

M515 的剩余清单里最大的一块是"约 104 个状态类招式在双打里空转"。本轮先把它量化成
可复核的数字，再按使用频率挑一批做掉。行号为本轮提交时的值。

---

## 1. 量化：双打空转到底有多少

口径（脚本可复现）：`firered/assets/pokedex.json` 里 `power == 0` 且非 `NONE` 的招式
= **138 个状态招**；逐个判定 `double_battle.rs` 是否认它——命中任一条件即算已接：
招式名/效果名出现在该文件的字符串里、效果属于 `EFFECT_<STAT>[_2]_UP|DOWN` 家族、
或它经 `move_effect()` 映射到的 `MoveEffect` 变体被该文件 match 过。

| | 状态招数 | 训练家招式槽（742 个训练家的显式 moveset） |
|---|---|---|
| M516 前 | **68 / 138 空转** | 161 / 580（**27%**） |
| M516 后 | **48 / 138 空转** | 75 / 580（**12%**） |

（M515 notes 里沿用 M372 的"约 104 招"是更早、更宽的口径；本次按上面这条可复核的
定义重测，两个数字都在 notes 里留档。）剩余 48 个里使用最多的：MUD_SPORT 10、
ROAR/WHIRLWIND 10、SPIKES 4、MOONLIGHT/SYNTHESIS 7、PSYCH_UP 4、WISH 4、INGRAIN 4、
FORESIGHT/ODOR_SLEUTH 6、LEECH_SEED 3、YAWN 3。

---

## 2. 本轮做的招（7 组 + 3 条搭车）

所有分支都在 `firered/crates/firered-app/src/double_battle.rs`。**每个招式都先核对
双打专属规则**（谁会被打中、效果覆盖哪一侧、回合数在双打是否不同），不是把单打逻辑
搬过来。

### 2.1 PROTECT / DETECT / ENDURE（护盾）

- 状态：`DoubleBattler.protected` / `.endured` / `.protect_uses`（:124-134），
  开局时清（`resolve_turn`，:788-795 —— 对应 `TurnValuesCleanUp(TRUE)`，
  `battle_main.c:3630-3633`）。
- 招式分支 :1252-1294 照 `Cmd_setprotectlike`（`battle_script_commands.c:6220-6253`）：
  上一次招不是 PROTECT/DETECT/ENDURE 就把连击数清零；成功率 `sProtectSuccessRates`
  = 100/50/25/12.5%（`:701`）；**本回合最后一个行动者必定失败**
  （`gCurrentTurnActionNumber == gBattlersCount - 1`，`:6228-6229`，由
  `turn_last` 承载）。
- 格挡点：`strike` 开头 :2248-2262 —— 只挡**自己**。双打的关键差异在这里：
  护盾是按 battler 计的，SURF/EARTHQUAKE 这类横扫照样打到没开盾的那只（原作对每个
  目标重跑整段命中脚本，各查各的 `gProtectStructs`）。
- ENDURE：致命一击留 1 HP（:2476-2485）。

### 2.2 REFLECT / LIGHT_SCREEN（屏幕）

- 侧状态 `reflect[2]` / `light_screen[2]`（:302-304），招式分支 :1295-1321 照
  `Cmd_setreflect`（`:6415-6433`）/ `Cmd_setlightscreen`（`:7084-7101`）：**5 回合**、
  已开则失败；**双打且有两只在场时播报团队版**（`B_MSG_SET_REFLECT_DOUBLE` /
  `B_MSG_SET_LIGHTSCREEN_DOUBLE`，`:6427-6430`）。
- 伤害档：`strike` :2412-2436。**双打档是 `2 * (damage / 3)`、单打档才是 `/2`**
  （物理 `pokemon.c:2543-2548`、特殊 `:2594-2599`，条件同样是守方一侧还有两只），
  且**会心不吃屏幕**（原作 `gCritMultiplier == 1`）——档位与条件逐条对齐，
  位置按本仓库单打引擎的既有位置（会心之后）放，两边引擎保持一致。
- 覆盖范围：屏幕是**整侧**的（`GET_BATTLER_SIDE`），所以双打里盟友一起受益。
- 到期：`residual` :2666-2703 逐侧倒数并在归零时播报
  （`DoFieldEndTurnEffects` 的 ENDTURN_REFLECT/LIGHT_SCREEN，
  `battle_util.c:505-547`）。

### 2.3 SAFEGUARD（异常护盾，整侧）

- `safeguard[2]`（:305），分支 :1322-1336（`Cmd_setsafeguard`，`:8266-8283`，5 回合、
  重复使用失败）。
- 格挡点在异常施加处 :1687-1790：**按目标所在侧判定**，所以双打里两个在场都受保护
  （原作 `jumpifsideaffecting BS_TARGET, SIDE_STATUS_SAFEGUARD`，如
  `data/battle_scripts_1.s:296`，以及 `SetMoveEffect` 的同一条，
  `battle_script_commands.c:2136`）。
- 到期播报同 `residual`。

### 2.4 MIST（能力下降护盾，整侧）

- `mist[2]`（:304），分支 :1337-1350（`Cmd_setmist`，`:7367-7383`）。
- 格挡点：新 `lower_stage`（:2117-2142），照 `Cmd_statbuffchange` 的 mistTimer 门
  （`battle_script_commands.c:6680-6690`）——**只挡下降**、整侧生效，所以双打里
  对手的 GROWL（`MOVE_TARGET_BOTH`）打到两只都无效。

### 2.5 HEAL_BELL / AROMATHERAPY（整队治疗）

- 分支 :1351-1366 + `heal_party_status`（:2094-2115）照 `Cmd_healpartystatus`
  （`battle_script_commands.c:7995-8100`）：**两个在场 + 全部后备**一起清状态
  （双打比单打多治一只，这是本轮特意核对的点）。SOUNDPROOF 门未接，只在文案上区分
  铃铛与香气。

### 2.6 SUBSTITUTE（替身）

- `sub_hp`（:135），分支 :1367-1390 照 `Cmd_setsubstitute`
  （`battle_script_commands.c:7442-7467`）：花 1/4 最大 HP（至少 1），HP 不足或已有
  替身则失败。
- 吸收点：`strike` :2437-2460 照 `Cmd_datahpupdate`（`:1715-1785`）——**整击都记在
  替身上，超出的部分不会被本体吃掉**，替身归零即"faded"。
- 格挡：异常（:1700-1706）与能力下降（`lower_stage`）都被替身拦下，见
  `SetMoveEffect` 的 `STATUS2_SUBSTITUTE` 门（`:2145`）。

### 2.7 异常族改成"按效果分派"

- 分支 :1687-1790，从按招式名的白名单（原来只有 THUNDER_WAVE/STUN_SPORE/
  SLEEP_POWDER/HYPNOSIS/POISONPOWDER/TOXIC）改成按 `MoveEffect::InflictStatus`：
  **SING / LOVELY_KISS / GRASS_WHISTLE / GLARE / WILL_O_WISP / POISON_GAS / SPORE /
  CONFUSE_RAY / SUPERSONIC / SWEET_KISS / TEETER_DANCE 全部接上**。
- 顺带对齐三条双打/原作规则：
  1. **每招自己的命中判定**（原来状态招一律必中）：`accuracycheck` 在
     `seteffectprimary` 之前（SING 55%、HYPNOSIS 60、WILL_O_WISP 75、TOXIC 85），
     且**逐目标**重掷（TEETER_DANCE 的 `accuracycheck` 写在循环里，
     `data/battle_scripts_1.s:2578`）。
  2. **打击范围按目标类别**：`MOVE_TARGET_FOES_AND_ALLY`（TEETER_DANCE）走
     `sweep_targets`，`MOVE_TARGET_BOTH` 打两只，其余是单选——`TEETER_DANCE`
     因此连友军一起混乱（`:2570-2589`）。
  3. **免疫表用 `status_immune`**（类型 + 特性，M371 的表），再叠粉末对草系、
     以及 THUNDER_WAVE 独有的 ELECTRIC/GROUND 属性行；**CONFUSE_RAY 是幽灵属性、
     对普通系在属性表上是 0 倍但它照样命中**——这条是本次测量时踩到的坑，已按
     原作只对电系招保留属性行判定。
- 混乱写进本引擎的volatile 计数（`confusion`），不再塞进 `StatusCondition`。

### 2.8 搭车三条

- **效果 id 的自强化**（:1517-1560）：`MoveEffect::StatStage` / `MultiBoost` /
  `FocusEnergy`（`Cmd_setfocusenergy`，`:7385`）——DEFENSE_CURL、COSMIC_POWER、
  FOCUS_ENERGY 这类"有自己的效果 id、不走 `EFFECT_<STAT>_UP` 命名"的招之前会掉进
  "什么都没发生"。
- **HAZE**（:1525-1541，`Cmd_normalisebuffs`）：全场四只的能力等级一起清。
- **HealHalf**（:1426）：RECOVER 之外把 SOFT_BOILED / MILK_DRINK 一并接上
  （`Cmd_tryhealhalfhealth`）。

---

## 3. 测试映射（`mod tests516`，11 个）

| 测试 | 钉的规则 | 双打专属核对点 |
|---|---|---|
| `protect_shields_only_its_bearer` | 护盾只护自己：对手的 SURF 横扫两格，开盾那只无损、另一只照吃 | 横扫**不会**被一个护盾整体取消 |
| `protect_decays_across_consecutive_uses` | 连开递减：第二次 PROTECT 24 个 seed 里既有成功也有失败 | 单打同表；末位必败同表 |
| `light_screen_softens_special_hits_only` | 屏幕对特攻招是 **2/3 档**（不是 1/2）、对物攻招无效 | 双打档 + 物特分流 + 会心不吃屏幕 |
| `safeguard_covers_the_whole_side` | 12 个 seed 里对手的 THUNDER_WAVE 一次都没穿过去 | **整侧**覆盖（两只都在保） |
| `mist_blocks_side_stat_drops` | 对手的 GROWL（BOTH 招）打到两只，两只的能力都没降 | **整侧**覆盖 + 只挡下降 |
| `substitute_soaks_hits_then_breaks` | 替身吃满整击、本体不掉血，破了才 faded | 逐 battler 的替身 |
| `status_family_is_effect_driven` | WILL_O_WISP 会烧伤；火系免疫 | 按效果分派 + 类型免疫 |
| `sing_rolls_its_own_accuracy` | SING 20 个 seed 里既睡到过、也 miss 过 | 状态招也有命中判定 |
| `haze_clears_the_whole_field` | 四只的能力等级一起归零 | 全场而非一侧 |
| `heal_bell_cures_the_whole_side` | 两只在场 + 一只后备一起治愈 | 双打多治一只 |
| `effect_id_self_boosts_apply` | DEFENSE_CURL / COSMIC_POWER 真的加等级 | — |

**证伪实验**：把上面 7 组逐一还原成 M516 前的行为（护盾不上、屏幕/迷雾/守护不启动、
治疗不调用、替身不放、异常族退回名称白名单、效果 id 自强化回落到"什么都没发生"），
跑 `cargo test -p firered-app double_battle::tests516` → **11 FAILED / 0 passed**；
恢复后 11 全绿。即每个测试都真的在测本轮新加的行为。

---

## 4. 双打剩余空转（下一刀候选）

48 个（占训练家状态招槽的 12%），按使用频率排序的前几块：

1. **MUD_SPORT / WATER_SPORT**（10 槽）：5 回合场地减半（电 / 火），双打里是两侧共享的
   场地状态，本仓库单打已有同款表。
2. **ROAR / WHIRLWIND**（10 槽）：强制换人，双打里"换谁"的目标选择（原作对目标与被
   换上来的人都有一套判定）没做。
3. **LEECH_SEED**（3 槽）：双打里可以种给任意相邻单位（含友军），回合末 1/8 转移给
   播种者一侧。单打引擎已有，双打需要 per-battler 标记。
4. **SPIKES**（4 槽，`MOVE_TARGET_OPPONENTS_FIELD`）：入场钉，双打里两层都吃。
5. **MOONLIGHT / MORNING_SUN / SYNTHESIS**（7 槽）：`MoveEffect::WeatherHeal` 已存在
   映射，接一条分支即可。
6. **WISH / INGRAIN / YAWN / PSYCH_UP / FORESIGHT / ODOR_SLEUTH / GRUDGE /
   ROLE_PLAY / BATON_PASS / MIMIC / METRONOME / SLEEP_TALK / TRICK / PAIN_SPLIT /
   STOCKPILE 家族**（各 1-4 槽）。
7. **异常族的两个已知缺口**：TOXIC 目前等同普通中毒（`StatusCondition` 没有剧毒
   变体，要动数据层与单打引擎）；三代"电系不能麻痹"（CanParalyzeType）没进
   `status_immune`；Safeguard 挡混乱、SHIELD_DUST 挡附带效果等次级门未逐条实现。
8. **AI 侧**：`AI_CBM_*` 对 PROTECT/替身/屏幕的双打分派仍未逐条核对（M515 已记）。

## 5. 回归结果

- `cargo test -p firered-app`：**661 通过 / 0 失败**（基线 650 + 11 个新测试）
- `cargo test -p firered-data`：**187 通过 / 0 失败**
- `cargo test -p firered-app --features audio`：**666 通过 / 0 失败**
- `python3 firered/scripts/content_regression.py --output /tmp/m516-content`：**13/13 pass**
- `python3 firered/scripts/visual_oracle.py --output /tmp/m516-vo`：**18/18 pass**、校准 3/3；
  17 个场景 0px，`summary_flip` 仍是既有的 26px（0.0677%）
- **RNG 说明**：本轮给状态招加了命中判定（原来必中），这会移动双打路径的 RNG 流；
  四个 oracle 场景都停在行动菜单之前，没有漂移。凡依赖确定的断言都写成"扫 seed 取
  两种结果都出现"（`sing_rolls_its_own_accuracy` 等）。
