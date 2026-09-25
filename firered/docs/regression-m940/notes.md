# M940 — 撒菱改成原作的三层与真公式（单打），双打把回合末的倒下说出来

日期：2026-09-25。M938 末尾那轮审计剩下的两条（撒菱静默扣血、双打回合末倒下不宣告）
本片一起落地，另外在动手的过程中又量出撒菱本身还有两处**规则**错（不只是缺台词）。

## 1. 单打撒菱：层数、公式、台词三样都错

原作两段：

* **铺**：`Cmd_trysetspikes`（`src/battle_script_commands.c:8110-8124`）——只有
  `spikesAmount == 3` 才失败，否则 `spikesAmount++`，脚本
  `BattleScript_EffectSpikes`（`data/battle_scripts_1.s:1540-1548`）**每一层都打**
  `STRINGID_SPIKESSCATTERED`。
* **踩**：`Cmd_switchineffects`（`:4961-5000`）——伤害是
  `maxHP / ((5 - spikesAmount) * 2)`（一层 1/8、两层 1/6、三层 1/4，最低 1），
  打完由 `BattleScript_PrintHurtBySpikes` 打 `STRINGID_PKMNHURTBYSPIKES` =
  "{X} is hurt by SPIKES!"（`src/battle_message.c:203`）。**飞行系/LEVITATE 那一路
  原作不跑脚本、也就不打任何字**（游戏里根本没有 "unaffected by SPIKES" 这句）。

端口原来的样子：`player_spikes`/`enemy_spikes` 当布尔用（第二层永远 "But it failed!"），
换人处一律扣 `max_hp / 8`，**一条消息都不打** —— 九处（实际清出 **11 处**）调用点，
其中还有 `ent_perish` 这种从"没有飞行免疫"的旧状态直接接上来的。

改完：`spikes_bill(&self, mon: &Mon, layers: u8, pokedex: &Pokedex) -> u16`
（`battle.rs:3625-3638`）统一算钱，`0` = 飘过去（连消息都不打）；11 处调用点改成
"先挑替补 → 算钱 → 扣血 → 推出场消息 → 再打踩菱那句"（原作
`switchineffects` 排在 `STRINGID_SWITCHINMON` 之后，`data/battle_scripts_1.s:2872-2884`），
最后才是入场特性那几句。铺菱那一侧改成 1..=3 层、每层都打原句，第四层才
"But it failed!"。

新增三条测试：`spikes_stack_three_layers`（三层都成、第四层失败）、
`spikes_two_layers_bill_a_sixth`（两层换人扣 1/6 且有台词）、
`spikes_skip_a_floating_switch_in_without_a_line`（PIDGEY 三层不掉血不打字；
GEODUDE 加 LEVITATE 同样；不带 LEVITATE 的 GEODUDE 三层扣 1/4）。

## 2. 双打：删掉那句游戏里不存在的 "unaffected by SPIKES!"

`spikes_bill` 的免疫分支原来会打 "X is unaffected by SPIKES!" —— 原作没有这句
（`Cmd_switchineffects` 的免疫只是跳过账单脚本）。改成静默返回，并给
`spikes_stack_and_bill_switch_ins` 加了一段：三层撒菱上 PIDGEY 换进来不掉血、不打字。

## 3. 双打：回合末的倒下终于有 "fainted!"

原作的 "{X} fainted!" 在 `BattleScript_FaintTarget` 里
（`data/battle_scripts_1.s:2805-2817`），换人脚本文案排在它后面。端口的双打只在四条
**出招路径**里手写这句（`double_battle.rs` 的 MEMENTO/反射/ROUGH_SKIN/主伤害路径），
`faint_pass` 只管标记与换人 —— 于是"毒把它打倒了"这种回合末的倒地，玩家看到的是
"X is hurt by poison!" 之后直接冒出 "Go, Y!"，中间少了那句。

改法：给 `DoubleBattler` 加 `faint_announced` 旗标（四条出招路径推完自己的那句就置位），
`faint_pass` 对**还没宣告过**的倒地补一句 "X fainted!"（在标记 `fainted` 之后、任何换人
消息之前），避免与出招路径重复。新测试 `a_residual_kill_announces_the_faint`：
中毒把 1 HP 的 CHARMANDER 打倒 → 断言 "hurt by poison" 在 "CHARMANDER fainted!"
之前，且 "fainted!" 全场只出现一次。

## 4. 这一片顺手量出来的新缺口（登记，不在本片）

* **主动换人（菜单换人）完全不结撒菱**：`Battle::try_switch_with`（`battle.rs:5760`
  那一带，`plan_turn` 的 `pending_switch` 分支）没有任何撒菱代码，而原作换人脚本
  一样会 `switchineffects BS_ATTACKER`（`data/battle_scripts_1.s:1696-1708`）。
  它写的是 `self.message` 而不是步列表，形状与那 11 处不同，所以没有并进本片。
* **`tryfaintmon_spikes` 未建模**：换人时若那一脚正好把 HP 打到 0，原作会当场倒下
  （`BattleScript_SpikesOnTargetFainted` → `HandleFaintedMon`），端口只是让 HP 停在 0。
  一层 1/8 时早就存在（1 HP 的替补已经会被打没），三层 1/4 只是更容易碰到；
  另外 `Step::AutoSwitchBackup` 的显示处理器会**重新挑一个**替补，所以那句踩菱台词
  可能指向另一只。属于既有缺口，登记在此。
* `SIDE_STATUS_SPIKES_DAMAGED`（同一回合只结一次）没有建模 —— 目前每条路径只结一次，
  暂时不会重复扣。
* 顺带的行为变化：`ent_perish` 那条路径原来**没有**飞行/LEVITATE 豁免，现在走同一个
  助手，因此有了（原作本来就是有的）。

## 5. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1402 passed / 0 failed / 10 ignored**（M939 的 1398 + 单打三条 + 双打一条） |
| oracle 严格模式 | **70/70 场景 pass**，`strict_ok`/`calibration_ok` 均 true，`needs_review` 空；非零仍是那六张（battle_move_anim 182、summary_flip 26、starter_yesno 20、naming_screen 19、intro_gender 6、save_prompt 2）—— 与 M920～M939 逐项相同 |
| playthrough | **13/13 里程碑**，592 战 / 5 白屏，1280.6s |
| 内容回归 | 37/37 |
| 电池 21 阶段 | **全部 PASS**，42 分 46 秒（证据 `/tmp/m940/battery/`） |
