# M939 — 回合末那条链上的五处跨引擎偏差（两套引擎对齐到原作）

日期：2026-09-25。M938 末尾那轮审计列了七条有据可查的偏差，本片取其中五条 —— 它们
全部落在**回合末结算链**上，互相不冲突，也都能单测钉住（剩下两条 3、7 留给下一片）。

原则：拿原作 `src/battle_util.c` / `src/battle_script_commands.c` 的同一个 case 及其
`BattleScript_*` 为准，**两套引擎都改成一样**，不再让单打与双打各有一套规则。

## 1. 双打：沙暴/冰雹无视属性免疫（`double_battle.rs` 的 `ent_weather`）

原代码把免疫算出来了，然后 `let _ = immune;` 丢掉 —— 岩石/地面/钢照吃沙暴、冰系照吃
冰雹，还多打一条 "is buffeted by the sandstorm!"。原作的门在 `Cmd_weatherdamage`
（`src/battle_script_commands.c:7227-7262`）：沙暴跳过 ROCK/STEEL/GROUND（外带
SAND_VEIL），冰雹跳过 ICE。单打早就做对了（`battle.rs` 的 `ent_weather_chip`），
双打漏了。

改成 `if immune { continue; }`，并把冰雹那一句按 `STRINGID_PKMNPELTEDBYHAIL` 改成
"is pelted by HAIL!"（原来是 "buffeted by the hail!"）。沙暴那句本来就对。

> 未建模的边角：原作的 SAND_VEIL 与「地下的宝可梦不吃沙暴」两条两套引擎都没有，
> 本片不动。

## 2. 双打：完全没有 SPEED_BOOST 的回合末分支

原作 `ABILITYEFFECT_ENDTURN` 的 `case ABILITY_SPEED_BOOST`（`src/battle_util.c:1857-1867`）
每回合给速度加一档（未到上限时），脚本 `BattleScript_SpeedBoostActivates` 打一条。
单打有（`battle.rs` 的 `ent_speed_boost`），双打的 `ent_battler_chain` 只挂了
`ent_rain_dish` 与 `ent_shed_skin` —— 同一只 NINJASK 在双打里永远比单打慢一档。

补了 `ent_speed_boost(side, slot)` 并挂在 `ent_battler_chain` 的 `ENTTURN_ABILITIES`
那一段（`ent_shed_skin` 之后），文案沿用双打既有的 `"{name}'s {STAT} rose!"` 句式。

> 原作还要求 `gDisableStructs[battler].isFirstTurn != 2`（换上来的那一回合不加）。
> 这条两套引擎都没建模，本片不动，记在这里。

## 3. 双打的 LEECH_SEED：施加者倒下后还在吸血

原作 `case ENDTURN_LEECH_SEED`（`src/battle_util.c:789-793`）的门是三条与：
种子在身上、**接收方（也就是播种子那一方）`hp != 0`**、自己 `hp != 0`。端口的双打
只查了后两条，接收方用 `alive()` 在**扣血与打消息之后**才找 —— 所以播种子的一方倒下
之后，被种的那只还会掉 1/8 并且打一句 "health was sapped by LEECH SEED!"，而血没人接。

改成先找接收方（`leech_target` 指回来且还活着），找不到就整条 `return`（不扣血、不打
消息），再做吸血与回血。单打同理：单打是"另一侧收"，加了"接收方 `hp == 0` 就返回"
（这一条在单打里是可达的：链按出手顺序走，先被自己的毒打倒的一侧不该再被吸血）。

## 4. 单打：REFLECT / LIGHT SCREEN / MIST / SAFEGUARD 消失时一声不吭

原作的 `ENDTURN_REFLECT` / `LIGHT_SCREEN` / `MIST` / `SAFEGUARD`（`src/battle_util.c:505-590`）
在计时归零那一格会 `BattleScriptExecute(BattleScript_SideStatusWoreOff)`（SAFEGUARD 走
`BattleScript_SafeguardEnds`），文案分别来自 `STRINGID_PKMNSXWOREOFF`
（"{B_ATK_PREFIX1}'s {B_BUFF1} wore off!"，`src/battle_message.c:158`）与
`STRINGID_PKMNSAFEGUARDEXPIRED`（"{B_ATK_PREFIX3}'s party is no longer protected by
SAFEGUARD!"，:132）。`{B_ATK_PREFIX1}`/`{B_ATK_PREFIX3}` 展开出来是 `Ally` / `Foe`
（:2156-2170 与 :415-420 的 `sText_FoePkmnPrefix2` / `sText_AllyPkmnPrefix3`），端口 idiom
里对应的说法是 "Your" / "The foe's"。

单打的 `ent_side_timers` 只递减、`let _ = steps;` 一条消息都不打；双打会打，但用的是
"Your team"/"The foe's team"，SAFEGUARD 那句还是 "…SAFEGUARD wore off!"。本片把两边
都改成上面那两句原作文案（单打补齐、双打换词）。

（顺带修掉一个自己造的错：第一版重写 `ent_side_timers` 时把 MUD_SPORT/WATER_SPORT
的递减一起删了，`sport_halvers` 立刻变红 —— 已补回，见 §5 的门控表。）

## 5. 单打：天气与束缚的掉血借用 LEECH_SEED 的句子

`Step::SeedDrain` 的渲染写死成"is felled by the seed! (N dmg)"，而单打把它复用到了
两处：沙暴/冰雹的每回合掉血（应为 `STRINGID_PKMNBUFFETEDBYSANDSTORM` /
`STRINGID_PKMNPELTEDBYHAIL`，`src/battle_message.c:156-157`）与 WRAP 类束缚的每回合
掉血（应为 `STRINGID_PKMNHURTBY` = "{X} is hurt by {MOVE}!"，:148）。也就是说单打里
沙暴打在谁身上都写着"被种子撂倒"，束缚写着同一句。

加了一个只带句子与伤害的步 `Step::Chip { is_player, damage, text }`（渲染
`[名字, "{text} (N dmg)"]`），三处各自的文案分开：

| 效果 | 文案 | 原作 |
|---|---|---|
| 沙暴 | is buffeted by the sandstorm! | battle_message.c:156 |
| 冰雹 | is pelted by HAIL! | :157 |
| 束缚（WRAP 类） | is hurt by {MOVE}! | :148 |
| LEECH_SEED | is felled by the seed!（不动） | `BattleScript_LeechSeedTurnDrain` |

`Step::SeedDrain` 从此只归 LEECH_SEED。

## 6. 新增的五条测试

| 测试 | 钉住什么 |
|---|---|
| `double_battle::tests354::the_weather_spares_its_immune_types` | 沙暴放过 GRAVELER（400→400）而 SQUIRTLE/MEOWTH 落到 375；冰雹放过 LAPRAS，且那句是 "pelted by HAIL!" |
| `double_battle::tests354::speed_boost_climbs_in_doubles` | NINJASK 在双打里一回合 +1 档，只有持有者涨 |
| `double_battle::tests354::a_felled_planter_does_not_sap` | 接收方倒下时既不掉血也不打消息；复活后 400/8=50 照常 |
| `battle::tests::the_screens_announce_their_expiry` | 单打的 REFLECT / SAFEGUARD 到期各报一句，且**不会报第二次** |
| `battle::tests::a_felled_receiver_does_not_sap` | 单打的同一条门 |

另外把四条老测试从 `Step::SeedDrain`（原本被当代理信号用）改到 `Step::Chip`，其中
`weather_rain_and_sandstorm` 顺手加了两条断言：那句必须是 "is buffeted by the sandstorm!"、
岩石系的玩家侧不掉血也不打消息。

## 7. 还剩下的

* 本片没取的两条：双打回合末打倒宝可梦不打 "fainted!"（`faint_pass`）；单打换人踩撒菱
  九处静默扣血。**并且**这九处用的还是**错误的伤害公式**：原作 `Cmd_switchineffects`
  （`src/battle_script_commands.c:4980-4983`）是 `maxHP / ((5 - 层数) * 2)`（一层 1/8、
  两层 1/6、三层 1/4），单打一律按 `max_hp / 8` 扣；双打的 `spikes_bill` 已经是对的 ——
  两条一起并进 M940。
* 原作的每回合场地天气续报（"…continues to fall"，`src/battle_util.c:624-711`）两套都没有；
* SPEED_BOOST 的 `isFirstTurn != 2`；SAND_VEIL / 地下免疫；
* ENCORE 的 PP 归零解锁仍是静默的。

## 8. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1398 passed / 0 failed / 10 ignored**（M938 的 1393 + 本片五条） |
| oracle 严格模式 | **70/70 场景 pass**，`strict_ok`/`calibration_ok` 均 true，`needs_review` 空；非零仍是那六张（battle_move_anim 182、summary_flip 26、starter_yesno 20、naming_screen 19、intro_gender 6、save_prompt 2）—— 与 M920～M938 逐项相同 |
| playthrough | **13/13 里程碑**，592 战 / 5 白屏，1280.7s |
| 内容回归 | 37/37 |
| 电池 21 阶段 | **全部 PASS**，43 分 07 秒（证据 `/tmp/m939/battery/`） |
