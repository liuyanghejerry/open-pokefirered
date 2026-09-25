# M951 — 级联推广到对手侧与双打侧（并把"换人回满血"这个假规则拆掉）

日期：2026-09-25。M949 把 `tryfaintmon_spikes` 的级联做进了**单打的玩家侧**，笔记里登记了
两处没跟上的：对手侧（训练家的队列）与双打。本片把两处都补上，并且撞出一处**比级联更要紧的
假规则**（见 §2）。

## 1. 对手侧（单打）

新增 `enemy_spikes_chain`（`battle.rs:3745`，紧挨 M949 的 `backup_spikes_chain`）：
从 `enemy_queue` 里取下一只、按站点原有的那几行把它装成 `self.enemy`（状态/段位/变身/focus 复位）、
结账、记 `(名字, 伤害, 是否倒下)`，**在第一个活下来的停下**。两处站点改走它：

| 站点 | 位置 | 行为 |
|---|---|---|
| ROAR / WHIRLWIND 的强制换人 | `battle.rs:9484-9527`（链在 `9493`） | 每只被走死的各打一句 `Foe {name} is hurt by SPIKES!`（按行走顺序），然后是幸存者的 `{trainer} sent out {name}!` 与它自己那句踩菱；账单为 0 时改走入场特性那几句；队列走空 → `Step::End(Won)` |
| "对手的招式打倒我方首发"那条补位 | `battle.rs:12299-12343`（链在 `12311`） | 同一套输出约定，队列走空同样由该分支自己的 `Step::End(Won)` 收场 |

**被走死的那只会从队列里消失**（`remove(0)` 之后不回填），所以它不会以 0 HP 再次上场；
测试钉住了这一点（级联结束后 `enemy_queue == [ZUBAT]`，即从未被走到的那只满血留在队里）。

## 2. 顺带拆掉："换人把宝可梦治疗到满血"

两处对手侧站点原来在结账**之前**会 `b.enemy.hp = b.enemy.max_hp`。这有两层问题：

* 原作不会治疗（`switchindataupdate`，`data/battle_scripts_1.s:2874-2884`：换上来的是它自己
  此刻的 HP；双打的替补走 `DoubleBattler::new` 本来也没治），所以这是**端口自己加的假规则**；
* 而且它让级联**永远不可能发生**——账单最高只有 `maxHP / 4`，一只被治满的宝可梦不可能被它打死，
  于是"走死再换下一只"会变成死代码（只有 `max_hp == 1` 才可能触发）。

现在队列里的那只带着**它自己的 HP** 上场。实际效果：AI 先前换下去的那只，再被派上来时是**带伤**的，
而不是满血 —— 这是本片唯一会被普通回归场景察觉的改动（门控见 §5）。

## 3. 双打侧

`double_battle.rs` 新增 `spikes_bill_chain`（`double_battle.rs:4759`；原来那次单发结账
`spikes_bill` 保留为内层一步），8 处结账点全部改走它：`2165`/`2193`（主动换人，两侧）、
`4642`/`4661`（强制换人）、`4718`/`4734`（接力棒）、`5997`/`6032`（`faint_pass`，两侧）。

双打与单打有一处**不同的选择**，理由是"能不能报对名字"：双打的每一句都由宝可梦**自己的名字**
拼出来（不像单打要复用 `Step::Faint`，那个渲染的是当前在场那只），而且被走死的那只**确实已经
上场过**（它的出场句已经在消息里），所以那里**打了** `"{name} fainted!"` 并走完整的
`faint_pass` 记账（`fainted = true`、`faint_announced = true`、对手侧
`fainted_foes.push(...)` + `grant_faint_exp(...)`、玩家侧 `store_battler(slot)`）。
被走死的那只**直接丢掉**（0 HP 的行留着只会被再跳过一次），玩家侧后续补位也排除了两个在场下标
（与该文件自己的 `force_switch` / `baton_pass_switch` 规则一致）。

## 4. 测试（5 条）

| 测试 | 钉住什么 |
|---|---|
| `battle::tests::enemy_spikes_walk_bills_the_queue_until_a_survivor_steps_in` | 行走顺序 `Foe RATTATA` → 出场句 → `Foe GEODUDE`；幸存者 = 上限减它自己那份；全场只有**一个** `Step::Faint`（我方首发的）；`[ZUBAT]` 分文未动。第二段：第一只就活 → 只有一句、队列不动 |
| `battle::tests::roar_walks_a_doomed_switch_in_onto_the_next_queued_mon` | ROAR 站点同一套契约；一个 `Step::Faint` 都没有；第二段：队列走空 → `Step::End(Won)` |
| `double_battle::tests526b::doubles_spikes_walk_the_enemy_bench_until_a_survivor_steps_in` | 完整顺序 `sent out SANDSHREW! < hurt by SPIKES < fainted! < sent out GEODUDE! < hurt by SPIKES`；幸存者血量；`fainted_foes` 收录；级联在下一位行动**之前**结束 |
| `doubles_spikes_walk_the_player_bench_until_a_survivor_steps_in` | 玩家侧同上（`slot_party_index[0] == 3`、0 HP 的行保持 0、未被用到的那行不动） |
| `doubles_spikes_walk_a_dragged_battler_that_dies_on_the_way_in` | 强制换人路径（被拖上场的那只死掉、被换到替补席的那只回来挨账、场上不留 0 HP 的宝可梦） |

**非空验证**：把行走改成第一只就 `break` —— 两条单打测试变红
（`left: [] / right: ["Foe RATTATA", "Foe GEODUDE"]`），两条双打"替补"测试在**时序断言**上变红
（级联尾巴落在下一位行动之后）。被拖那只那条两种写法都绿：`faint_pass` 每次行动后都会跑并把
槽位修好，所以那条路径的可见结果被掩盖了 —— 它是回归护栏，不是行走的目击者（这句话写在该测试的
文档注释里）。

## 5. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1415 passed / 0 failed / 10 ignored**（M949 的 1410 + 本片五条） |
| oracle 严格模式 | **70/70 场景 pass**，`strict_ok`/`calibration_ok` 均 true，`needs_review` 空；非零仍是那六张（battle_move_anim 182、summary_flip 26、starter_yesno 20、naming_screen 19、intro_gender 6、save_prompt 2） |
| playthrough | **13/13 里程碑**，467 战 / 6 白屏，855.9s —— §2 那处"不再回满血"在它这里没有被察觉 |
| 内容回归 | 37/37 |
| 电池 21 阶段 | **全部 PASS**，37 分 20 秒（证据 `/tmp/m951/battery/`） |

## 6. 还剩下的

* 单打的被走死补位**没有倒下记帐**（`note_enemy_fainted()` / `grant_faint_exp()` 都没调）——
  这是 M949 那个"不报名字"取舍的连带结果；原作在那里是会 `getexp` 的，所以这是一处
  **有记录的真实缺口**；给它记帐而不报名字反而更不一致，故留到"单打也能安全报出从未上场的
  名字"那天一起做。
* `ent_perish` 的对手侧补位（`battle.rs:13057`）**本来就不结撒菱**，所以没进本片；那是一条
  独立的缺口。
* `faint_pass` 自己那次首挑仍用 `(2..player_party.len())`（`double_battle.rs:6024`），
  与新增的"续走"规则不统一，本片没动以保持改动面。
