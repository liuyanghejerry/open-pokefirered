# M959 — 走死的补位终于有"倒下"这一拍（`Step::FaintNamed`）

日期：2026-09-25。M955/M957 两片都记着同一条尾巴：被撒菱账单走死的那只补位**没有倒下宣告、
也没有倒下音效/叫声** —— 而原作对它是跑完整那一拍的（`tryfaintmon` / `tryfaintmon_spikes`，
`data/battle_scripts_1.s:3365-3390`）。之所以一直没做，是因为端口的 `Step::Faint` 处理器
**从场上读名字与种族**（`who(...)` 取当前在场那只的名字、`self.enemy.species` 取叫声），
用它去报一只刚上场就死的补位会报错对象。

## 1. 改法

新增一个**能带名字**的步（不动 `Step::Faint` 本身——它有几十处构造点）：

```rust
/// 引擎必须替一只**不在场上**的宝可梦宣告倒下时用：被 `tryfaintmon_spikes`
/// 在入场路上打死的那只补位。`Step::Faint` 是从场上读名字/种族的，会报错对象
/// （`data/battle_scripts_1.s:3365-3390`）。
FaintNamed { is_player: bool, name: String, species: String },
```

处理器（`battle.rs:5527`，紧挨 `Step::Faint` 那个）完全复用既有助手，不复制它们的身体：
`message = [name, "fainted!"]`、`queue_faint_se(is_player)`（对手侧因此走 `SOUND_PAN_TARGET`）、
`queue_cry(species, CryMode::Faint, ±25)`。它**不碰场上状态**。

三处调用点（ROAR/WHIRLWIND `battle.rs:9530`、训练家补位 `:12378`、PERISH_SONG `:13165`）
的两个循环（`doomed` 那段，以及队列走空那个 `else`——它最后一条也是死的）都改成按原作顺序推：
**踩菱句 → `FaintNamed` → 经验节拍**（`BattleScript_SpikesOnFaintedBattler`：
`PrintHurtBySpikes` → `tryfaintmon` → `getexp`）。幸存者那一支未动。
`enemy_spikes_chain` 的返回类型随之变成 `(名字, 种族, 账单, 是否倒下, 经验节拍)` ——
多出来的种族只为让站点能报名字/放叫声；`note_enemy_fainted` / `grant_faint_exp`
与经验节拍的顺序一字未动。

## 2. 双打：不用改（查过）

`spikes_bill_chain`（`double_battle.rs:4759`）本来就在 `:4778` 用
`b.mon.display_name()` 拼出 `"{name} fainted!"` 再移除那只，之后是
`fainted_foes` + `grant_faint_exp`（`:4781-4784`）—— 那边每句都按宝可梦自己拼，没有"从场上读"
这个陷阱。`double_battle.rs` 未动。

## 3. 测试

没有新增测试函数，而是**扩了既有的三条**并加了一个共用助手
`assert_walker_faints_where_it_drops`（`battle.rs:31240`）。它对被走死的那只断言：
踩菱句在、`FaintNamed` 带的 `name` 是 `"Foe RATTATA"`、`species` 与它一致、
且 `踩菱句 < 倒下 < 它自己那拍 243 EXP`（三个测试都钉到它自己那一拍，队列走空那种也算）。
另外加强：第二个测试的"没有任何句子点名它"清单改成**恰好**
`["Foe RATTATA is hurt by SPIKES!", "Foe RATTATA fainted!"]`，并加了一条**处理器**检查
（`message == ["Foe RATTATA", "fainted!"]`、`SE_FAINT` 走 `SOUND_PAN_TARGET`、
RATTATA 的叫声 id 且 `CryMode::Faint`、pan `+25`）；ROAR 那条从"不宣告"改成
"没有任何 `Step::Faint`、恰好一个 `FaintNamed`"。

**非空验证**：把 PERISH 站点 doomed 循环里的那行推入注释掉 →
`perish_walks_a_doomed_switch_in_onto_the_next_queued_mon` 红在
`battle.rs:31254: RATTATA's own faint is announced`；恢复后 grep 确认没有留下 `TEMP(verify)`。

## 4. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1417 passed / 0 failed / 10 ignored**（与 M955/M957 同数：本片只加强既有断言） |
| 电池 21 阶段 | **全部 PASS**，34 分 20 秒（证据 `/tmp/m959/battery/`） |
| oracle 严格模式 | 70/70 场景 pass |
| playthrough | 13/13 里程碑，744s |

## 5. 还剩下的

* **玩家侧的补位走死者仍未宣告**（`backup_spikes_chain` 的 7 处站点）——
  `FaintNamed` 已经带了 `is_player`，字段就是为它准备的，本片按范围只做了对手队列。
* 步里带的只有消息 + 倒下音效 + 叫声：仍然**没有倒下动画/血条拍**（那些挂在"在场那只"的
  显示处理上，与端口 `Step::Faint` 的现状一致）。
* 下一件大活照旧：脚本驱动送出台词 + 驱动时钟重标（`battle_throw` 整段 53848 px）。
