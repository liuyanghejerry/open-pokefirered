# M957 — 队列被走空时，最后那一只也有它自己的那句踩菱

日期：2026-09-25。M955 笔记 §4 记下的唯一可见不一致：队列被撒菱**走到空**的那一只，
现在有经验、**却没有它自己那句 `Foe X is hurt by SPIKES!`** —— 因为 M951 的消息形状把
"最后一条"当作**幸存者**（打出场句 + 它自己那句踩菱），而队列走空时那一条其实也是**走死的**。

原作对每一只被 `switchineffects` 结账的宝可梦都打那句
（`BattleScript_SpikesOnFaintedBattler` → `BattleScript_PrintHurtBySpikes`，
`data/battle_scripts_1.s:3371-3390`），死没死都一样。

## 1. 改法（`battle.rs`，三处调用点）

队列走空的那个 `else` 里，最后一条**按"走死者"的格式打印**，顺序同原作
（踩菱句 → `getexp` → 收场）：

| 站点 | 位置 | 踩菱句 |
|---|---|---|
| ROAR / WHIRLWIND 强制换人 | `battle.rs:9542-9559` | `:9551-9556` |
| 我方首发被对手打倒后的训练家补位 | `battle.rs:12378-12397` | `:12387-12393` |
| PERISH_SONG | `battle.rs:13146-13166` | `:13154-13160` |

三处都犯同一个毛病（都写成 `split_at(len-1)` 之后只会按"幸存者"的形状打印最后一条），
所以三处一起改。**幸存者的形状一字未动**（出场句 → 它自己那句踩菱；账单为 0 时改走入场特性），
也**没有**给走死者加 `Step::Faint` 或任何点名的句子（M949 的取舍照旧）。

## 2. 双打：不用改（查过）

`spikes_bill_chain`（`double_battle.rs:4759`）对**每一次**结账都由内层 `spikes_bill`
推 `"{name} is hurt by SPIKES!"`（`:4851-4852`），**包括最后一条**；那之后才由 `:4778`
打 `"{name} fainted!"`、再 `break`。所以那边不存在"最后一条丢句子"的问题，`double_battle.rs` 未动。

## 3. 测试

扩了 `enemy_spikes_walk_pays_the_exp_of_the_mon_its_bill_takes` 的第二段
（`battle.rs:31391-31416`，队列走空）为**顺序断言**：
`*"Foe RATTATA is hurt by SPIKES!" < 它那拍 "243 EXP. Points!" < Step::End(Won)`（原来那条
`rat_beat < end` 被更强的组合断言取代）。没有新增测试函数，所以总数不变。

**非空验证**：把该站点的守卫临时改成 `if *dmg < 0` → 测试红在
`battle.rs:31398: the last walker's bill is printed even though it died`；改回即绿。

## 4. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1417 passed / 0 failed / 10 ignored**（本片不改测试数，只加强断言） |
| 电池 21 阶段 | **全部 PASS**，36 分 24 秒（证据 `/tmp/m957/battery/`） |
| oracle 严格模式 | 70/70 场景 pass（与 M920 起逐项一致） |
| playthrough | 13/13 里程碑，865s |

## 5. 还剩下的

* 走死者仍然**没有倒下音效/叫声、也没有倒下动画与血条拍**（它们住在故意不推的
  `Step::Faint` 处理器里）；
* 下一件大活：脚本驱动送出台词 + 驱动时钟重标（`battle_throw` 整段 53848 px，其中
  `f000..f078` 14396、`f079..f093` 14224）。
