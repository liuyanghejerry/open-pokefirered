# M547 — 战斗结束把 PP 写回队伍

## 1. 度量：端口的两份副本与只写 hp/status 的收尾点

原作只有一份数据：`gPlayerParty` 就是战斗读写的记录——
`Cmd_ppreduce`（`src/battle_script_commands.c:1147-1162`）扣完
`gBattleMons[attacker].pp[slot]` 立刻
`BtlController_EmitSetMonData(BUFFER_A, REQUEST_PPMOVE1_BATTLE + slot, …)`，
控制器侧落到 `SetMonData(&gPlayerParty[monId], MON_DATA_PP1 + slot, …)`
（`src/battle_controller_player.c:1933-1937`）；`PlayerHandleSetMonData` 的
`REQUEST_PP_DATA_BATTLE` 分支（`:1838-1880`）还会把整组 moves + PP + PP_BONUSES
一起写回（换人/换场用）。**PP 是队伍记录的一部分，用完即写**。

端口分成两份：单打是 `Battle::player`（live）+ `Battle::party`（战斗副本，
`origin[slot]` 记住它来自哪个游戏槽位）；双打是 `DoubleBattler`（live）+
`DoubleBattle::player_party`（行）+ `slot_party_index`。收尾点与**当时漏写的字段**：

| 收尾点 | 位置 | 原来写的 | 漏掉的 |
| --- | --- | --- | --- |
| `Battle::try_switch_with` | `battle.rs:2722-2740` | `party[0].hp` / `status`（+ NATURAL_CURE 清状态） | **`moves`（PP）**、`held_item` |
| `Battle::finish` | `battle.rs:9039-9060` | 首发 `hp`/`status`、每个战斗槽位按 `origin` 写 `hp`/`status`、濒死 -1 friendship | **`moves`（PP）**、`held_item` |
| `DoubleBattle::store_battler`（换人/倒下） | `double_battle.rs:4800-4820` | `hp`/`status` | **`moves`（PP）**、`held_item` |
| `DoubleBattle::sync_party_row_from_live`（M546 用道具前） | `double_battle.rs:4769-4798` | `hp`/`status`/`moves` | （本轮补：TRANSFORM 时不写 moves） |
| `game.rs::finish_double` | `game.rs:9808-9840` | 整份队伍行的 `hp`/`status` + 在场两只以 live 覆盖 | **`moves`（PP）**、`held_item` |

**其它可变态的盘点**（都是本轮补上的）：

- `Mon.moves[..].1`（PP）：战斗里花、道具补（M546）——**本轮写回**；
- `Mon.held_item`：TRICK/THIEF 交换、树果被吃掉（`double_battle.rs:5161` 的
  `held_item.take()`）——**本轮写回**；
- `Mon.status` / `hp`：本来就有；
- `Mon.friendship`：濒死 -1 已在 `finish` 里对游戏队伍做；
- `Mon.exp` / `level`：战后由游戏层 `grant_exp_from_foes` 发，不经战斗副本；
- `Mon.pp_ups`：**战斗里不会合法改变**（PP UP/PP MAX 的 `battleUsage=0`，
  战斗背包只有 CANCEL，见 M546），TRANSFORM 会复制对手的——**不写回**；
- `Mon.moves[..].0`（招式名/顺序）：战斗里唯一会改的是 MIMIC/SKETCH（换掉
  自己那一槽的名字）与 TRANSFORM（整套换成对手的），**都是临时的**
  （原作换下/战斗结束即还原）——**不写回**；
- `Mon.species`/`attack`…（TRANSFORM 复制）：同上，**不写回**。

## 2. 写回规则（本轮实现）

新增共用函数 `battle::sync_battle_pp(dst, live_moves)`（`battle.rs:10427-10441`）：

- **按招式名匹配**：只把战斗里那份同名的 PP 抄回队伍行——MIMIC 换掉的是槽位
  的**名字**、TRANSFORM 换的是**整套**招式，都与队伍行不同名，所以临时改动
  **天然带不回去**（原作也是丢战斗副本）；
- **夹在队伍行自己的上限内**：`max_pp_with_bonus(基础 PP, dst.pp_ups[slot])`
  （`CalculatePPWithBonus`，`src/pokemon.c:3898`）——PP UP 的加成是队伍行的
  永久数据，本轮只读不写；
- 调用点（单打 + 双打都接）：
  - 单打 `try_switch_with`：换下时写 `party[0]` 的 PP + `held_item`
    （换来换去不再回满），`player_transformed` 时跳过 PP；
  - 单打 `finish`：首发按 live 写 PP/`held_item`，其余战斗槽位按 `origin`
    把 `moves`/`held_item` 写回游戏队伍（TRANSFORM 中的跳过 PP）；
  - 双打 `store_battler`（换人/倒下）：写 PP + `held_item`，TRANSFORM 跳过；
  - 双打 `finish_double`：整份队伍行的 PP/`held_item` 写回，两只在场者再以
    live 覆盖（TRANSFORM 跳过 PP）。

## 3. 勘误/取舍

- **MIMIC 的那一槽 PP**：原作是「先用掉 1 点（写进队伍）→ 再把战斗副本的槽位
  换成复制来的招（队伍不动）」，所以战后队伍里的 MIMIC 是 **9**；端口按名匹配
  会把这一槽留在 **10**（换名前的那 1 点没写回）。差值 1 点、且只在这一槽上，
  记在这里备查（要贴着原作做，需要在 MIMIC 替换槽位前先把该槽的 PP 写回队伍，
  属于战斗脚本级的细活）。
- **PP UP 的永久性**：本轮不动 `pp_ups`（战斗内无合法改动点），只把它当上限读。

## 4. 测试

| 用例 | 断言 |
| --- | --- |
| `game::battle_pp_is_written_back_to_the_party` | 打一场（一击结束）、花掉 1 点 SCRATCH PP → `g.party[0].moves[0].1` 恰为战前 -1 |
| `game::doubles_battle_pp_is_written_back_to_the_party` | 双打两只各出一招 → 两只队伍行的 PP 各 -1 |
| `battle::a_mimic_copy_does_not_reach_the_party` | MIMIC 后战斗内的槽位是复制来的招；`finish` 后队伍行仍是 MIMIC，且不是副本的 5 PP（≥9） |
| `battle::switching_out_keeps_the_spent_pp` | 换下后 `party[1]`（换下的那只）保留已花的 PP |
| `game::a_consumed_held_item_leaves_the_party` | 战斗里吃掉的 ORAN_BERRY 战后从队伍行消失（`held_item` 一并写回） |

**撤销即红**（人工验证三处）：抽掉 `try_switch_with` 的 PP 同步 ⇒
`switching_out_keeps_the_spent_pp` FAILED；抽掉 `finish` 的 `sync_battle_pp`
⇒ `battle_pp_is_written_back_to_the_party` FAILED；抽掉 `finish_double` 的
⇒ `doubles_battle_pp_is_written_back_to_the_party` FAILED。

## 5. 验证（本轮实测）

| 电池 | 结果 |
| --- | --- |
| `cargo test` | **1084 通过**（app 855 + data 229），基线 1079 + 新增 5 |
| `cargo test --features audio -p firered-app` | **863 通过** |
| visual oracle（`--output /tmp/m547-vo`，19 场景） | 十八个 **0px** + `summary_flip` **26px = 0.0677%**（带排除，未改 `SCENE_EXCLUDE`）；校准 3/3 |
| `scripts/content_regression.py` | **13/13** |
| `scripts/playthrough_frlg.py` | m01–m05 |

oracle 的 report 抄在本目录 `report.json`。

## 6. 截图

本轮是数据层的写回，屏上没有任何新东西——M546 的四张证据帧（战斗背包 =
野外那张页、PP 选招）仍然成立，故不另拍。若要看"PP 真的写回"，看 §4 的用例
与 `cargo test` 输出即可。

## 7. 未做 / 欠账

- **MIMIC 槽位的 1 点 PP**（§3 的勘误）：要在替换槽位前先把该槽 PP 写回队伍，
  属于战斗脚本级细活，未做。
- **`known_moves`（招式学习器的回想表）**：TMs/HMs 与升级学招走野外流程，
  战斗内没有合法改动点，未接（也不需要）。
- **敌方侧**：`gEnemyParty` 在端口里是 `enemy`/`enemy_bench` 的克隆，战后直接
  丢弃（原作的敌方队伍也是临时的），无需写回。
- 单打药系/球的目标选择、敌方 AI 用道具、`summary_flip` 的 26px 等既有欠账
  同 M546。
