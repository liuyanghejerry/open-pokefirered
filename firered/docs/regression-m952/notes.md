# M952 — `ent_perish` 的对手侧补位也要结撒菱（级联的最后一处单打站点）

日期：2026-09-25。M951 笔记 §6 登记过：`ent_perish` 的对手侧补位**从来不结撒菱**——
PERISH_SONG 数到零把对手带走之后，训练家的下一只直接从 `enemy_queue` 里冒出来，
玩家铺的菱一粒都没挨（原作 `Cmd_switchineffects` 对**每一次**换人生效，
`src/battle_script_commands.c:4961-5000`）。本片把它接上，用的就是 M951 那套模板。

## 1. 改法（`battle.rs:13057-13098`）

`enemy_queue.remove(0)` 那一行换成 `self.enemy_spikes_chain(pokedex)`，输出与另两处对手侧站点
（`9484-9527`、`12298-12350`）逐字一致：

```
（每只被走死的）Foe {name} is hurt by SPIKES!        ← 按行走顺序
{trainer} sent out {survivor}!                        ← STRINGID_SWITCHINMON
（幸存者自己的）Foe {survivor} is hurt by SPIKES!     ← switchineffects 排在出场句之后
```

顺序依据：`printstring STRINGID_SWITCHINMON`（`data/battle_scripts_1.s:2879`）之后才是
`switchineffects BS_FAINTED`（`:2884`）。`note_enemy_fainted()` / `Step::Faint` /
`grant_faint_exp` 三处**保持原顺序**留在换人之前（它们说的是"刚倒下那一只"，不是新上来的那只）。

两处**与另两个站点对齐**的改动（都是为了同一套规则，不是本片新发明）：

* 删掉 `self.enemy.hp = self.enemy.max_hp`（M951 §2 已经判定那是不存在于原作的假治疗，
  而且它会让级联永远打不死人，见 `switchindataupdate`，`data/battle_scripts_1.s:2874-2884`）；
* 补上 `#[cfg(test)] weaken_to` 的钳位与 `switchin_lines(false)` 的 `else` 分支 ——
  后者是原作的行为（`Cmd_switchineffects` 的撒菱分支返回在 `ABILITYEFFECT_ON_SWITCHIN` 之前，
  `battle_script_commands.c:5014-5016`）。这也是本片**唯一**的新行为：账单为 0 时
  （没铺菱或飘过去），这条路径上场的对手现在也会触发入场特性。

## 2. 测试与一个坑

`perish_walks_a_doomed_switch_in_onto_the_next_queued_mon`（`battle.rs:31286`）：对手睡眠、
`enemy_perish = 1`、`player_spikes = 3`、队列 `[RATTATA(HP 正好等于它那一份账单), GEODUDE]`，
断言两条踩菱句**按行走顺序**、走死那句在 `sent out GEODUDE!` 之前、幸存者那句在其之后、
`self.enemy.species == "GEODUDE"` 且血量等于"上限减它自己那一份"（多扣一次数就不对）、
全场只有**一个** `Step::Faint`（那只被数走的）、队列清空。

**坑**：这条路径只有把对手**钉住**才可达 —— AI 的 `ShouldSwitchIfPerishSong`
（`battle_ai_switch_items.c:17-30`）会把数到最后一回合的对手换下去，`enemy_perish` 随之被清掉。
第一版测试因此**悄悄走到另一条站点**（靠 dump 步列表才发现：`"Youngster, switch out! Come back!\nGo, RATTATA!"`），
现在用 `b.enemy_locked = true`（MEAN_LOOK）+ 注释说明。

**非空验证**：把那一行临时改回旧的"直接装上"，测试立刻变红
（`left: [] / right: ["Foe RATTATA", "Foe GEODUDE"]`）；改回后与改动前的副本逐字节一致。

## 3. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1416 passed / 0 failed / 10 ignored**（M951 的 1415 + 本片一条） |
| oracle 严格模式 | **70/70 场景 pass**，`strict_ok`/`calibration_ok` 均 true，`needs_review` 空；非零仍是那六张（battle_move_anim 182、summary_flip 26、starter_yesno 20、naming_screen 19、intro_gender 6、save_prompt 2） |
| playthrough | **13/13 里程碑**，467 战 / 6 白屏，788.6s |
| 内容回归 | 37/37 |
| 电池 21 阶段 | **全部 PASS**，35 分 33 秒（证据 `/tmp/m952/battery/`） |

## 4. 还剩下的

* 被走死的那只**仍然没有倒下宣告、也没有 `note_enemy_fainted` / 经验**，而原作的
  `BattleScript_SpikesOnFaintedBattlerFainted` 是会 `getexp` 的（`data/battle_scripts_1.s:3380-3384`）——
  这是 M949/M951 一路继承下来的同一处取舍（端口的 `Step::Faint` 报的是当前在场那只的名字），
  本片只是让这里与另两处**一致**，没有新增缺口。
* **`regression-m951/notes.md` §6 的那条 bullet 已过期**（那里说这里不结撒菱），本片笔记为准。
* 下一个大件仍是脚本驱动送出台词 + 驱动时钟重标（`battle_throw` 整段 53848 px）。
