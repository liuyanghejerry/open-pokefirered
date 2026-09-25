# M945 — 补位那一步的"挑哪一只"由计划定死，显示照用

日期：2026-09-25。M940/M941/M944 三片笔记里都登记着同一条尾巴：`Step::AutoSwitchBackup`
**不带字段**，于是**计划**（`plan_turn` 里挑第一只还站着的、并按撒菱账单扣它血）与**显示**
（`apply_step_text` 里再按同一条规则挑一次）各自挑一次；平时两边挑到同一只，但只要账单正好
把那一只打到 0，两边就可能对不上——踩菱那句会报到另一只头上，而真正上场的那只顶着 0 HP 出现。

## 1. 改法

`Step::AutoSwitchBackup` 带上计划选中的队伍下标：`AutoSwitchBackup { slot: usize }`
（`battle.rs:1839` 的枚举与文档注释）。于是：

* **计划**：10 处 push 全部改成把该处**已经算出来的**那个下标带进去（原先各自
  `let backup = b.party.iter().skip(1).position(|m| m.hp > 0).map(|k| k + 1);`，
  现在连 push 一起挪进 `if let Some(i) = backup {}`；`pending_switch` 那一处原先写的是
  `any(...)`，改成同样规则的 `position(...)`）。emit 的条件没变——外层那个
  `b.party.iter().skip(1).any(|m| m.hp > 0)` 与内层 `position(...)` 是同一区间上的同一个判断。
* **显示**（`battle.rs:5440` 起）：直接照 `*slot` 换人，不再自己重新挑；仍留一条兜底——
  下标越界、或那一只已经倒下时，退回旧规则（第一只 `hp > 0` 的）。处理器其余部分一字未动：
  NATURAL_CURE 的清除、`party[0].hp = 0`、`swap(0, i)`、`track_swap(i)`、段位/状态复位、
  光标、`Go, X!`，以及 M944 加的 `claimed` 闸门都原样。

## 2. 测试

新增 `auto_switch_backup_carries_the_planned_slot`（`battle.rs:30731`），四段：

| 断言 | 钉住什么 |
|---|---|
| MEMENTO 献祭 + 队里 `[SNORLAX, RATTATA(1 HP), GEODUDE]` + `enemy_spikes = 1`：step 带 `slot: 1`、踩菱那句报的是 `party[1]`、`party[1].hp == 0` | **账单与下标是同一只**（原先的隐患点） |
| 把这一步交给显示：0 HP 的那只不会被放上场，兜底挑 GEODUDE | 未建模的级联被钉成"现状" |
| 手写 `{ slot: 2 }` 且 1 号健康：上场的是 GEODUDE | 显示**照用**带过来的下标，不回到旧规则 |
| 手写 `{ slot: 9 }`（过期步）：兜底挑 RATTATA，不 panic | 兜底那条路 |

另外三处测试里的手写脚本跟着改成 `vec![Step::AutoSwitchBackup { slot: 1 }]`
（两处 `matches!` 改成 `{ .. }`）。

**非空验证**：把处理器临时改回"自己重新挑"，新测试立刻变红
（`assertion left == right failed … left: "RATTATA" / right: "GEODUDE"`）；改回来即绿。

## 3. 这一片**有意留下**的部分（⚠ 其中的级联已由 M949 修掉，见 `regression-m949/notes.md`）

* **`tryfaintmon_spikes` 的级联没有建模**（原作的 `BattleScript_SpikesOnTargetFainted`
  → `getexp` → `HandleFaintedMon`：被账单打死的那只应当**当场倒下**，再挑下一只）。
  现在账单与下标既然一致，那条兜底路径就变成"跳过被打死的那只、直接换下一只"：
  被打死的那只留在队伍里、没有倒下那一句，也不会再吃第二次账。`pending_switch` 那条路
  本来就有"先倒下再补位"一层的建模（`Faint` + `AutoSwitchBackup`），补位那十条路径没有。
* `ItemBattleEffects(ITEMEFFECT_ON_SWITCH_IN)`（原作 `else` 分支的第二半）仍未建模 ——
  它只有 AMULET_COIN 与 WHITE_HERB/MENTAL_HERB 两个分支，属于"先有道具才有它"。
* `docs/PROGRESS.md` 与 M941/M942/M944 三份笔记里"该步无字段"的说法已过期，本片笔记为准。

## 4. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1409 passed / 0 failed / 10 ignored**（M944 的 1408 + 本片一条） |
| oracle 严格模式 | **70/70 场景 pass**，`strict_ok`/`calibration_ok` 均 true，`needs_review` 空；非零仍是那六张（battle_move_anim 182、summary_flip 26、starter_yesno 20、naming_screen 19、intro_gender 6、save_prompt 2）—— 与 M920～M944 逐项相同 |
| playthrough | **13/13 里程碑**，467 战 / 6 白屏，866.2s |
| 内容回归 | 37/37 |
| 电池 21 阶段 | **全部 PASS**，36 分 00 秒（证据 `/tmp/m945/battery/`） |
