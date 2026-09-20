# M824 — 战斗中逐只结算经验（`Cmd_getexp` 在倒下那一刻跑）

## 缺口

原作的经验是**在战斗里**发的：`Cmd_getexp` 挂在对面的 `faint` 脚本上
（`src/battle_script_commands.c:3113-3230`），一只倒下就把 `expYield*level/7` 按
"活着且上过场的"分掉，一条一条印 "X gained N EXP. Points!"、升级线
"X grew to level N!"，再往下走。端口此前把整场战斗的对手都记进
`fainted_enemies`，等**回到地面**才一次性补算，于是：

- 战败**不退还**已得经验这条不成立（端口是输了就一点都不给）；
- 升级发生在战后，下一只对手面对的数值是旧的（原作里升级立刻刷新在场那只的
  等级/HP/能力，`gBattleMons[0]` 那段 :3319-3337）；
- 经验消息在地面横幅上，而不是战斗自己的框里；
- 升级涨的那点 HP 也丢了：`CalculateMonStats` 里 `currentHP += newMaxHP - oldMaxHP`
  （`src/pokemon.c:2167-2178`）——端口只把超上限的 HP 夹回来，从没加过。

## 落地

- **共用数学**（两台引擎一份）：
  - `firered_data::battle::exp_awards(party, base, participants, is_trainer)`
    —— `Cmd_getexp` case 1/2 的分账（参与者/EXP_SHARE/LUCKY_EGG/训练家/交换 ×1.5，
    逐步截断），单打开在战斗里用、双打仍在地面用；
  - `Growth::grant_exp(mon, gained, dex) -> ExpResult`
    —— case 3/4 的落账（经验、升级、能力重算、每级友谊、当级要学的招、升级开出来的
    进化目标），`FireRedApp::apply_exp` 现在是它的一层薄包装。
- **单打引擎**：`Battle::grant_faint_exp(dex)` 在十处 `note_enemy_fainted` 的
  `Step::Faint` 之后接上——经验落到 `gPlayerParty` 那本账（战斗自己的 `party` 记录），
  每只一条 `ShowText`，升级再补一条，`PlaySE(SE_EXP)` 与 `MUS_LEVEL_UP` 走战斗的
  sfx 队列；在场那只见 `gBattleMons[0]` 那段：**等级/经验/当前 HP/上限**跟上来
  （HP 用"上限涨多少、当前 HP 就涨多少"）。学习问句（满四招）与升级开出来的进化
  记在 `exp_learns` / `exp_evolutions` / `exp_shell`，由地面在战斗收尾时接手
  （`take_battle_exp`：赢才把进化排进队列，正是 `TryEvolvePokemon` 的
  `gBattleOutcome != B_OUTCOME_WON` 门槛；土居忍士的壳也在这里发）。
- **`Battle::finish`** 现在把 `exp/level/max_hp/五个能力/evs/friendship/moves/
  known_moves` 一起写回地面（TRANSFORM 的招式照旧不写）。
- **`CalculateMonStats` 的 HP 规则**进了 `recalc_stats`：升级/糖果/营养剂都按"上限涨
  多少、当前 HP 涨多少"来，倒下的一只不会因此站起来。
- **驱动器**：`frlg.py` 的 `st()` 在白化等待后重新同步白化计数（返回的状态与计数
  自洽）；`playthrough_frlg.py` 的 `heal_at_center` / `nurse_heal` 容忍"走到一半倒下"
  ——白化醒来正好在宝可梦中心、队伍已回满，本来就是这趟差事的目的地。

## 测试

- `game.rs::battle_exp_lands_at_the_faint`（新）：虫系训练家两连战，第一只倒下后
  战斗还在打，而经验已经记在账上，框里是 ROM 那句 `X gained N EXP. Points!`。
- `game.rs::a_lost_battle_keeps_the_exp_it_earned`（新）：第一只的账保住，随后输掉
  整场（`gBattleOutcome == 2`），经验一分没退。
- `game.rs::battle_level_ups_bank_the_evolution_and_the_learn_ask`（新）：战斗里跨过
  16 级→进化排队、过场照播；跨过 19 级且四招满→`SMOKESCREEN` 进队列、summary 页起来。
- `growth.rs::a_level_up_adds_the_hp_the_level_bought`（新）：升级 HP 随上限涨、
  倒下的不涨、满血仍满血。

## 电池

| 套件 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1240 passed / 0 failed / 5 ignored**（+3） |
| `cargo test -p firered-data --lib` | **309 passed**（+1） |
| `scripts/content_regression.py` | **35/35** |
| `scripts/playthrough_frlg.py` | **13/13**（444.9 s，467 场战斗 / 6 次全灭重来） |
| `scripts/verify_script_coverage.py` | 0 problems |

## 取舍与已知差异

- **双打仍在地面结算**：`DoubleBattle` 那边还是战后一次性
  `grant_exp_from_foes`（分账数学已经共用，只是时机没搬）。下一轮。
- **在场那只的五个能力值不刷新**：`gBattleMons[0]` 那段在 ROM 里把能力也抄回来，
  但端口的"战斗那只"是副本，测试/调试会直接改它（一刷新就抹掉），所以只抄
  等级/经验/HP/上限，能力等战斗收尾 `finish` 写回时生效（注释里写明了）。
- **不给"胜利BGM提前"**：原作野战胜负揭晓时就 `PlayBGM(MUS_VICTORY_WILD)`（在
  `Cmd_getexp` 里），端口仍等战斗收尾播。
- **经验条动画**没做：现在只有消息与数字，条还是静态的。
- **学习问句**仍在战斗收尾由地面开 summary 页（原作是在战斗里问的）。
