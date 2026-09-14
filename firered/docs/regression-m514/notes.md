# M514：战斗 AI 第二刀（分数模型对齐 + CV 补齐 + 换人 AI）

M513 留下了三条差距：①分数模型是本仓库的伤害启发式而非原作的"100 基线 + 脚本 nudge"；
②`AI_CheckViability` 只落了 3/55 条；③换人 AI 仍是简化启发式。本轮把三块都做了一刀。

代码全在 `firered/crates/firered-app/src/battle.rs`（行号为提交时的值）。

---

## 1. 分数模型对齐原作（块 1）

原作的评分是"每条招 100 分起步 + 各脚本加减 + 负数压回 0 + 最高分里随机抽一个"：

| 环节 | decomp | 实现 |
|---|---|---|
| 每槽 100 分 | `battle_ai_script_commands.c:298-300` | `ai_score_moves`（:3718） |
| `simulatedRNG[i] = 100 - Random()%16` | `:305-311` | `ai_damage_rolls`（:2513） |
| `CheckMoveLimitations` 掩掉的槽置 0 | `:302-311`（`CheckMoveLimitations` 本体在 `battle_util.c:361-400`） | `ai_move_limited`（:2522） |
| 旗标位循环 0/1/2 → CheckBadMove / CheckViability / TryToFaint | `:371-381`、`data/battle_ai_scripts.s:19-21` | `ai_score_moves` 里三段 `if *pp != 0 { … }` |
| `Cmd_score` 累加后负数压 0 | `:525-533` | 每段之后 `.max(0)` |
| 最高分集合里 `Random() % count` | `:389-408` | `pick_enemy_move`（:3686） |

- **CHECK_BAD_MOVE 改成逐条惩罚分**：`ai_check_bad_move_penalty`（:2647）现在返回脚本里
  逐字抄下来的 `Score_Minus5/8/10/12`（不是 M513 的"有替代就丢弃"），覆盖 `AI_CBM_*`
  51 个标签：相性 0/奇妙守护/隔音、能力升降触底顶格、睡眠/毒/麻痹/鬼火/混乱的免疫与重复、
  自爆的 -10/-1 两档、噩梦、腹鼓、黑雾/自我暗示、吼叫、反射盾/光墙、一击必杀、雾气、
  集气、替身（-8/-10）、寄生种子、定身/鼓掌、黑眼/心眼、灭亡歌、迷人、临别礼物、接棒、
  蓄力/喷出/吞下、折磨、扎根/回收、禁止通行/刷新、泥巴/水之运动、四个天气、佯动、
  未来预知、撒菱/神秘守护、戏法/拍落、双段招式（-10/-8）、瞬间移动。
  原作 109 条 `if_effect` 分派里，本仓库落到 51 个 `AI_CBM_*` 判据上（其余是
  `HighRiskForDamage` 家族——它们的体只判属性免疫，已由最上面的相性/奇妙守护两条覆盖）。
- **TRY_TO_FAINT 的加分语义**（`ai_try_to_faint`，:3773）:可 KO → +4（先制招 +2+4=+6）；
  自爆类不吃加分（`data/battle_ai_scripts.s:2781`）；不可 KO 且不是最强招 → -1
  （`:2769-2770`，由 `ai_most_powerful`(:2579) 实现 `Cmd_get_how_powerful_move_is`
  `battle_ai_script_commands.c:966-1010`，`sDiscouragedPowerfulMoveEffects`:245-260
  在两侧都排除）。
- **KO 判定**（`ai_can_faint`，:3761）走 `Cmd_if_can_faint`(:1475-1507)：power ≥ 2 且
  估算伤害（含 85..100% 抖动）≥ 目标 HP，免疫招落在"至少 1 点"的钳位上。

**行为后果（这就是要证明的"决策变了"）**：657 个只带 CHECK_BAD_MOVE 的训练家现在和原作
一样——没被判坏的招**同分 100**，选招是随机的；M513 之前本仓库会固定挑伤害最高的招。
旧行为下 `GROWL` 与 `TACKLE` 谁赢取决于启发式的权重，现在是同分抽签（测试
`ai_picks_randomly_among_the_unpenalised`），而规则一旦触发就是确定性的分差
（其它各测试）。

## 2. CV 补齐（块 2）

`ai_check_viability_penalty`（:2897）按 `data/battle_ai_scripts.s:653-776` 的分派表
逐条抄了 **38 个 `AI_CV_*` 入口**（M513 是 3 条），RNG 抽取顺序与脚本的
`if_random_less_than N` 一一对应（含短路：脚本不抽的地方也不抽）：

| 脚本 | 行号 | 判据 |
|---|---|---|
| AI_CV_Sleep | 778-788 | 目标用过食梦/噩梦 → 50% +1 |
| AI_CV_Absorb | 790-800 | ×0.5/×0.25 时 19% -3 |
| AI_CV_DreamEater | 833-842 | ×0.5/×0.25 → -1 |
| AI_CV_SelfKO | 802-831 | 目标闪避等级分档 + 自身 HP 分档（-3…+1） |
| AI_CV_AttackUp / SpAtkUp | 905-925 / 985-1005 | 未满级且非满血 → 50% +2；满级 → 39% -1；HP<40% → -2 |
| AI_CV_DefenseUp / SpDefUp | 927-959 / 1007-1039 | 同上 + 按目标最近一招的物理/特殊属性再判一次 |
| AI_CV_SpeedUp | 973-983 | 目标更快 → -3；否则 27% +3 |
| AI_CV_AccuracyUp | 1053-1063 | 未满级或 19% → HP>70% 则 0 否则 -2 |
| AI_CV_EvasionUp | 1065-1110 | 六段（HP>90 +3、满级 -1、中毒/寄生/扎根/诅咒各 +3/+2、末段 -2） |
| AI_CV_AttackDown | 1129-1153 | 目标未触底 -1、自身>90% 再 -1、19% -2、目标≤70% -2、属性再判 -2 |
| AI_CV_DefenseDown / SpDefDown / EvasionDown | 1165-1178 / 1235-1248 / 1296-1309 | 目标未触底或自身<70% → 19% -2；目标≤70% → -2 |
| AI_CV_SpeedDown | 1186-1196 | 目标更快 → -3；否则 27% +2 |
| AI_CV_SpAtkDown | 1198-1222 | 同 AttackDown，**保留了原作读 `STAT_ATK` 的 bug**（:1199） |
| AI_CV_AccuracyDown | 1250-1294 | 五段（HP/命中等级/中毒/寄生/扎根/诅咒 +2/+1/-2） |
| AI_CV_Toxic | 1428-1448 | 有无攻击招 / 双方 HP / 自身带冥想或保护 → -3 或 +2 |
| AI_CV_Poison | 1612-1620 | 自身<50% 或目标≤50% → -1 |
| AI_CV_Paralyze | 1622-1633 | 目标更快 → 8% 0 否则 +3；否则目标>70% 0 不然 -1 |
| AI_CV_Confuse / Flatter | 1557-1569 / 1553-1555 | 按目标 HP 分档 -1/-2（Flatter 先 50% +1） |
| AI_CV_Heal / HealWeather | 1395-1426 / 1385-1393 | 满血 -3；自身更快 → -8；HP<70% → 8% 0 否则 +2（含 snatch 判定） |
| AI_CV_Rest | 1476-1510 | 满血 -8、低速 -3、低血 +3（含 snatch） |
| AI_CV_LightScreen / Reflect | 1451-1463 / 1586-1598 | 低血或目标是对应侧属性 → -2，否则 19% -2 |
| AI_CV_OneHitKO | 1511-1512 | **空脚本**（不加不减，测试钉住这条） |
| AI_CV_SuperFang | 1514-1519 | 目标≤50% → -1 |
| AI_CV_Trap | 1521-1533 | 目标带剧毒/诅咒/灭亡歌/着迷 → 50% +1 |
| AI_CV_HighCrit | 1535-1547 | ×2/×4 → 50% +1；×0.5/×0.25 → 0 |
| AI_CV_HealBell | 1956-1962 | 己方无人有异常 → -5 |
| AI_CV_Snore | 1894-1896 | 睡着时 +2 |
| AI_CV_Disable | 1710-1723 | 目标上一招有威力 → +1，否则 39% -1 |
| AI_CV_Recharge | 1694-1708 | ×0.25/×0.5 → -1；按速度与 HP -1/0 |
| AI_CV_PainSplit | 1876-1892 | 按双方 HP 与速度 ±1 |
| AI_CV_Substitute | 1648-1692 | HP 分档 -1 ×3 + 目标最近一招的状态判定（+1） |

**覆盖率（实测，`assets/trainers.json` × `assets/pokedex.json`）**：
训练家 580 个非伤害招槽里，原作**有** CV 入口的 512 个，本刀覆盖 **448 个（87.5%）**；
另有 68 槽在原作里根本没有 CV 入口（如 DEFENSE_CURL、撒菱、鬼火、扎根、充电），
64 槽有入口但本轮没做（MUD_SPORT 10、RAIN_DANCE 7、ROAR 6、HAZE 4、ODOR_SLEUTH 4、
PSYCH_UP 4、DRAGON_DANCE 4 …）。

## 3. 换人 AI（块 3）

`try_enemy_switch`（:3850）现在照 `src/battle_ai_switch_items.c` 走：

- **`ShouldSwitch`（:302-356）** = 门 + 五条链，顺序照抄：
  1. 门（:307-318）：缠绕/黑眼/扎根/对方 SHADOW_TAG / ARENA_TRAP → 不换
     （MAGNET_PULL 的钢属性判定跳过——本仓库没有该 field effect）；
  2. `ShouldSwitchIfPerishSong`（:17-30）：灭亡歌倒数最后一回合 → 换（**在原作的
     "我还有超效招"否决之前**）；
  3. `ShouldSwitchIfWonderGuard`（:32-80）：对方是奇妙守护且我方没有超效招 → 在后备里找
     一个（每只 2/3）→ 换；
  4. `FindMonThatAbsorbsOpponentsMove`（:82-144）：对方最后命中的招是火/水/电且后备有
     对应吸收特性（50%）→ 换；
  5. `ShouldSwitchIfNaturalCure`（:146-174）：我方睡着 + 自然回复 + 半血以上 → 一组随机
     判定或找超效招 → 换；
  6. 否决（:348-350）：我方有超效招（`Random()%10` 的 10% 漏洞照抄）或能力等级总和 > +3
     → 不换；
  7. `FindMonWithFlagsAndSuperEffective`（:236-300）：对方最后命中的招对我方后备某只无效
     （`%2`）或不痛不痒（`%3`），而那只打回去超效 → 换。
- **`GetMostSuitableMonToSwitchInto`（:428-544）** = 先按"对方属性打这只的倍率"排序
  （`ModulateByTypeEffectiveness`，:404-427），选中的那只必须带超效招，否则作废重挑；
  全都不合格时退化为"谁打对方最疼"（AI_CalcDmg 那一支）。
- 换人消耗整个回合（`B_ACTION_SWITCH`）：`plan_turn` 仍然把敌人的攻击用 flinch 标记跳过。

旧实现是"当前最好相性 ≤0.5 且后备有 >1.0 就换"，且要求 CHECK_VIABILITY 旗标；
**原作没有旗标门**（`AI_TrySwitchOrUseItem`:358-400 对所有训练家生效），本刀把这个门去掉了。

## 4. 测试映射（哪条规则由哪个测试覆盖）

新增/改写 10 个测试（`battle.rs` tests 模块 + `game.rs` 一个）。**验证方式**：把对应机制
改回旧行为后重跑，这些测试会 FAIL——M513 已用该方法逐一验证过 6 个测试（见
`docs/regression-m513/notes.md` 第 7 节）；本轮新增的测试同样对着"分数必须是 90/92/97/
99/104"这类具体数字断言，旧模型（伤害启发式，分数是 30.59、16.6 这样的浮点）不可能通过。

| 测试 | 覆盖 |
|---|---|
| `ai_move_limitations_gate` | 定身/折磨/挑拨/鼓掌锁把分数压到 0（断言 `score == 0` 与选项） |
| `ai_check_bad_move_refuses_wasted_moves` | CBM 的逐条惩罚值：90（-10：触底/寄生/折磨/自爆亏本/OWN_TEMPO）、95（-5：已混乱）、92（-8：光墙/天气/定身/鼓掌/替身）、99（-1：自爆平局） |
| `ai_try_to_faint_bonus_respects_the_gates` | +4/+6、自爆豁免、-1（非最强招）、门在旗标之前 |
| `ai_viability_drops_heals_at_high_hp` | AI_CV_Heal：满血 97、半血 ≥100、自身更慢 92 |
| `ai_viability_nudges_follow_the_scripts` | 12 条 CV：SuperFang 99、Paralyze {100,103}、SpeedUp 97、SpeedDown 97、Recharge 100/99、Snore 102、HealBell 95、Toxic ≤100、HighCrit ≥100、OneHitKO 100、EvasionDown 100/98 |
| `ai_picks_randomly_among_the_unpenalised` | 平铺 100 基线的同分抽签（旧模型固定选高伤害招） |
| `ai_damage_estimates_roll` | 85..100% 抖动落在 KO 边界上时选招会翻面 |
| `ai_switch_chains_fire` | 灭亡歌 / 奇妙守护 / 吸吸收特性 / 被resist的上一招四条链 |
| `ai_switch_gates_hold` | 扎根/缠绕/SHADOW_TAG 挡住；超效招在手的否决（含 10% 漏洞的统计断言）；能力等级 +4 挡住 |
| `ai_switch_picks_the_counter` | `GetMostSuitableMonToSwitchInto` 的类型排序 + "没有超效招就作废重挑" |
| `game.rs::ai_switches_on_bad_matchup` | 游戏层同一条链（整场 plan_turn） |
| `game.rs::ai_flags_drive_move_choice` | 免疫招否决 + TRY_TO_FAINT + 无旗标时同分抽签（旧行为是确定性的） |

## 5. 仍剩的差距

- **CV 还差 52 个入口**（64 个槽位；见 §2 列表尾部）：保护/替身/反击/镜面反射/抢夺/
  追击/雷电拳系…其中 `AI_CV_Protect`、`AI_CV_FakeOut`、`AI_CV_Endure`、`AI_CV_Roar`、
  `AI_CV_RainDance/SunnyDay/Hail`、`AI_CV_MudSport/WaterSport` 的判据都已经在
  CHECK_BAD_MOVE 侧实现，缺的只是 CV 那半边加分。
- **`AI_CBM_*` 的 -12 分支不可达**：原作的 VOLT_ABSORB / WATER_ABSORB / FLASH_FIRE
  走 -12，但本仓库的 `TypeChart::effectiveness` 已经把这三种免疫折进"相性 0"，
  于是落到 -10。想逐值还原需要让图表只做属性、特性免疫单独判。
- **AI_CBM 的 Soundproof/HelpingHand/Trick 等边角**：隔音表已实现；`AI_CBM_HelpingHand`
  （非双打 -10）本仓库没有双打 AI 路径，未做。
- **`GetMostSuitableMonToSwitchInto` 的双打分支**（:437-448）、`Pursuit` 抓换人、
  `AI_TypeCalc` 的 WONDER_GUARD/隔音交叉判定没做。
- **道具 AI**（`battle_ai_switch_items.c:562-674`）仍是"名字表"：没有 `GetAI_ItemType`
  的效果类型表（X 攻击/防御/速度/要害/命中），也没有"剩余宝可梦数量"预算
  （`if (i && validMons > itemsNo - i + 1) continue`）。
- **敌人 IMPRISON 门过宽**（引擎侧，M513 已记）、`Suction Cups`/`Damp`/`Magnet Pull`
  仍未实现（AI 侧也因此跳过对应判据）。
- **`player_used_moves` 的配对 quirk 未复刻**：原作 `if_has_move_with_effect AI_TARGET`
  用"使用者第 i 个招式槽 + 目标历史第 i 条"配对（`battle_ai_script_commands.c:1617-1621`），
  本仓库只判历史里有没有该效果（见 §2 的 AI_CV_Sleep / AI_CV_Heal5 两处）。

## 6. 回归结果

- `cargo test -p firered-app`：**641 通过 / 0 失败**（基线 637 + 净增 4：M513 的 6 个 AI
  测试里 4 个按新模型改写、新增 3 个换人测试、1 个同分抽签测试）
- `cargo test -p firered-data`：**187 通过 / 0 失败**
- `cargo test -p firered-app --features audio`：**646 通过 / 0 失败**
- `python3 firered/scripts/content_regression.py`：**13/13 pass**（`/tmp/m514-content`）
- `python3 firered/scripts/visual_oracle.py`：**18/18 pass**、校准 3/3（`/tmp/m514-vo`）；
  十七个场景 0px，`summary_flip` 仍是既有的 26px（0.0677%）。AI 消耗的 RNG 只在战斗
  回合推进时发生，四个战斗场景都停在行动菜单之前，所以没有漂移。
- **一句话 RNG 说明**：本轮又加了 CV 的 `if_random_less_than` 抽取与换人链的抽签，
  这些都在 AI 自己那一拍里，跟 M513 一样会移动共享流的位置；测试凡是需要确定性的都
  用"扫种子"或"钉具体分数"两种写法，没有依赖流位置的脆弱断言。
