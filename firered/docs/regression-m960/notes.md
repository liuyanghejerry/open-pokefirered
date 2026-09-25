# M960 — 玩家侧的走死者也宣告了（`backup_spikes_chain` 的 10 处站点）

日期：2026-09-25。M959 给**对手侧**的走死者加了完整那一拍（新步 `Step::FaintNamed`），
笔记 §5 记着"玩家侧那 7 处还没做"。本片把它补上——顺手把站点数点清，其实是 **10 处**。

## 1. 先验原作：玩家侧到底宣告不宣告？（结论：宣告）

- `Cmd_switchineffects` 的撒菱分支里，不是 `BS_TARGET`/`BS_ATTACKER` 的一律走
  `BattleScript_SpikesOnFaintedBattler`（`src/battle_script_commands.c:4992-4997`）；
  玩家那边从 `HandleFaintedMon` 派出的脚本同样跑 `switchineffects BS_FAINTED`
  （`data/battle_scripts_1.s:2884`）。
- 那个脚本（`:3371-3378`）是：踩菱句 → `tryfaintmon BS_FAINTED` → `tryfaintmon_spikes`。
  普通的 `tryfaintmon` 跑 `BattleScript_FaintTarget`（`:2810-2817`）——
  `playfaintcry` + `dofaintanimation` + `printstring STRINGID_TARGETFAINTED`
  （`{B_DEF_NAME_WITH_PREFIX}\nfainted!`）——**两侧都跑**；撒菱那个形态的第二个字节只决定
  "死了之后跳哪"，从不跳过宣告。
- 换人提示脚本排在**之后**而不是替代它：`…FaintedFainted` → `getexp` →
  `goto BattleScript_HandleFaintedMon`（`:3380-3384`）→ `openpartyscreen BS_FAINTED` →
  `BattleScript_FaintedMonSendOutNew`（`:2824-2888`）；`HandleFaintedMonActions` 把
  `gBattlerTarget = gBattlerFainted`（`src/battle_util.c:1173,1190`），所以宣告的就是
  刚派上来那只自己的名字 —— 正是 `Step::FaintNamed` 带的东西。

## 2. 改法（`battle.rs`）

`backup_spikes_chain`（`battle.rs:3725`）的返回从 `Vec<(槽位, 伤害, 是否倒下)>` 变宽成
`Vec<(名字, 种族, 槽位, 伤害, 是否倒下)>`（对齐 `enemy_spikes_chain` 的形状，少掉经验节拍 ——
玩家侧走死的是败方，不发经验）；名字与种族在游走还握着那只的时候取（`AutoSwitchBackup` 应用之后
那个槽位就换成倒下过的首发了）。旧文档注释里"不宣告"的那十来行一并改掉。

**10 处调用点**：每个 `doomed` 循环在该走死者自己的踩菱句之后、站点原有的续接之前推
`Step::FaintNamed { is_player: true, name, species }`。别的一律没动（队伍行 HP、
幸存者的 `AutoSwitchBackup { slot }`、队里没人时的 `Step::End(BattleOutcome::Lost)` 逐字节不变）：

| 站点 | 推入行 | 站点 | 推入行 |
|---|---|---|---|
| 菜单换人（`Go, X!`） | 8757 | DESTINY_BOND | 12412 |
| MEMENTO | 10313 | 我方被一击打倒 | 12654 |
| MIRROR_COAT | 11204 | EXPLOSION / SELF_DESTRUCT | 12735 |
| COUNTER | 11285 | 反伤（STRUGGLE / DOUBLE_EDGE） | 12826 |
| JUMP_KICK 撞伤 | 11553 | ENT_PERISH（玩家侧） | 13241 |

声像不用管：`Step::FaintNamed` 的处理器（`battle.rs:5527`）本来就 `queue_faint_se(is_player)`
并把叫声按玩家侧 pan `-25`。

## 3. 测试

`assert_walker_faints_where_it_drops`（`battle.rs:31374`）改成**通用**（参数从
`(walker, exp_beat)` 变成 `(steps, display, species, next_beat)`），因为旧的签名表达不了
玩家侧的裸名字或"下一个节拍是出场句"；6 处对手侧调用传 `("Foe RATTATA", "RATTATA", rat_beat)`。
新增断言两处：`auto_switch_backup_carries_the_planned_slot`（`:31333`）与
`spikes_bill_walks_a_doomed_backup_onto_the_next_standing_mon`（`:31913`，并钉住那一步的
`is_player: true` —— 玩家侧的倒下音效走另一个 pan）。

**非空验证**：注释掉 MEMENTO 站点那行推入 → **两个**扩展测试同时变红
（`RATTATA's own faint is announced`）；恢复后 grep 确认没有 `TEMP(verify)`。

## 4. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1417 passed / 0 failed / 10 ignored**（与 M959 同数：本片只加强既有断言） |
| 电池 21 阶段 | **全部 PASS**，38 分 08 秒（证据 `/tmp/m960/battery/`） |
| oracle 严格模式 | 70/70 场景 pass（与 M920 起逐项一致） |
| playthrough | 13/13 里程碑，863s |

## 5. 还剩下的

* **整队被走空那一支**：`chain.split_at(len-1)` 会把最后那只**死掉的**留着当"幸存者"，
  而各站点在队里没人时直接跳 `Step::End(Lost)` —— 于是它既没有踩菱句、也没有倒下宣告
  （原作那一趟是照跑 `BattleScript_SpikesOnFaintedBattler` 的；对手侧这半边 M957 补了踩菱句、
  M959 补了倒下）。本片按范围没动它，10 处都没有测试驱动这条分支 —— 这是**最后一处**
  "走死者不被宣告"的缺口，登记为下一片。
* 10 处里只有 MEMENTO 那处的推入被红/绿钉住；其余 9 处是逐字相同，只有间接覆盖。
* 走死者仍只有消息 + 倒下音效 + 叫声：**没有倒下动画/血条拍**（M959 §5 的残项）。
