# M955 — 被撒菱走死的补位也要**记在账上**（exp），只是不报名字

日期：2026-09-25。M949/M951 两片都记着同一条缺口：被撒菱账单打死的那只补位**没有倒下记录、
也没有经验**，而原作的 `BattleScript_SpikesOnFaintedBattlerFainted` / `…OnTargetFainted`
是会 `getexp` 的（`data/battle_scripts_1.s:3365-3390`）。本片把其中**不需要报名字的那一半**
补上——记账与经验，消息仍然不碰（M949 那个取舍：端口的 `Step::Faint` 渲染的是**当前在场那只**
的名字，用它去报一只刚上场就死的补位会报错名）。

## 1. 改法（`battle.rs`）

`enemy_spikes_chain`（`battle.rs:3751`）的返回类型从 `(名字, 伤害, 是否倒下)` 变成
`(名字, 伤害, 是否倒下, 经验节拍)`：在某只被账单打死的**那一刻**（`self.enemy` 还是它、
`3769-3777`）调 `note_enemy_fainted()` + `grant_faint_exp(pokedex)`，把产生的经验节拍随条目带出。

三处调用点把这些节拍按**原作顺序**接在被走死那只自己的 `Foe X is hurt by SPIKES!` 之后
（`hurt by SPIKES` → `getexp` → 下一只的出场句）：

| 站点 | 位置 |
|---|---|
| ROAR / WHIRLWIND 强制换人 | `battle.rs:9509-9553` |
| "对手招式打倒我方首发、训练家派下一只" | `battle.rs:12335-12380` |
| PERISH_SONG（M952 已接上链） | `battle.rs:13096-13133` |

**顺带补上的真缺口**：队列被撒菱走到空的那一只，原先**连经验带它自己那句踩菱都没有**
（它落在"幸存者"那一格里）；现在它的经验也会付，且排在 `Step::End(Won)` 之前。

## 2. 另外两处**查过但不用改**

* **双打早就有**：`spikes_bill_chain`（`double_battle.rs:4759`）对对手侧走死的那只已经
  `fainted_foes.push` + `grant_faint_exp`（`:4781-4784`），玩家侧走 `store_battler`
  （`:4788`）；本片没动 `double_battle.rs`。
* **单打玩家侧的走死者本来就一致**：`backup_spikes_chain` 自己写回队伍行（`battle.rs:3716`），
  `Step::AutoSwitchBackup` 的兜底只挑 `hp > 0`（`:5530`），`try_switch_with` 拒绝 0 HP 的行，
  `finish` 按 `origin` 把每一行（含 HP）写回（`:14482`/`:14510`，连倒下的友好度下降都算，`:14554`）——
  没有任何路径会把它复活。

## 3. 测试

`enemy_spikes_walk_pays_the_exp_of_the_mon_its_bill_takes`（`battle.rs:31261`），紧挨 M951 那条：
断言走死的那只（RATTATA L20）在 `fainted_enemies` 里**恰好出现一次**、队伍行拿到
`award(PIDGEY lv22) + award(RATTATA lv20)`、它的那一拍恰是 `"SNORLAX gained\n243 EXP. Points!"`
（= 57×20/7×1.5，算式写在测试里），且该拍落在 `sent out GEODUDE!` **之前**；
全场**唯一**含 "RATTATA" 的文字是那句踩菱；只有一个 `Step::Faint`。第二段覆盖"队列走空"：
经验与节拍照付、节拍在 `End(Won)` 之前。

**两次非空验证**（都临时改坏再改回）：把经验节拍置空 → 红在
`left: 34008 / right: 34251`（正好差那 243）；删掉"队列走空"分支的 `steps.extend(...)` → 红在
"它的经验也要有节拍"（计划时的记账仍然改了队伍行，所以第二段因此**加强**为断言 `ExpBar` 位置，
而不只是 `party[0].exp`）。

## 4. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1417 passed / 0 failed / 10 ignored**（M954 的 1416 + 本片一条） |
| 电池 21 阶段 | **全部 PASS**，37 分 11 秒（证据 `/tmp/m955/battery/`） |
| oracle 严格模式 | 70/70 场景 pass |
| playthrough | 13/13 里程碑，864s |

## 5. 还剩下的

* 队列走空那一只现在**有经验、没有那句踩菱**（M951 的消息形状只给"最后一只之外"的条目打那句）；
  这是本片留下的唯一可见不一致，按指示没有动消息。
* 走死者仍然**没有倒下音效/叫声**，也没有倒下动画/血条拍（它们住在我们故意不推的
  `Step::Faint` 处理器里）。
* 下一件大活仍是脚本驱动送出台词 + 驱动时钟重标（`battle_throw` 整段 53848 px）。
