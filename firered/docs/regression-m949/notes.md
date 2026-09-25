# M949 — 撒菱把补位打死时，下一只接着挨（`tryfaintmon_spikes` 的级联）

日期：2026-09-25。M945 笔记 §3 记着那条"有意留下"的缺口：原作 `tryfaintmon_spikes`
（`BattleScript_SpikesOnTargetFainted`，`data/battle_scripts_1.s:3365-3370`）里，
**被账单打死的补位会当场倒下**（`getexp` → `HandleFaintedMon`），下一只接着上场、接着挨同一片菱。
端口当时的做法是：只给第一只挑出来的补位结账，它被打死之后**静静地留在队伍里**，
显示层再按兜底规则换下一只上场 —— 于是"被打死的那只"既没有倒下、也没有让下一只吃到账单。

## 1. 改法：把"走几站"放到计划里

新增 `backup_spikes_chain(&mut self, pokedex: &Pokedex) -> Vec<(usize, u16, bool)>`
（`battle.rs:3708`，紧挨着 `spikes_bill`）：从 1 号槽起，对每个还站着的宝可梦按
`spikes_bill` 结账、扣血（**每只只扣一次**），**在第一个活下来的那只停下**，
返回 `(槽位, 伤害, 是否倒下)` 的行走顺序；飘过去的那只（`damage == 0`）自然是活着的，
行走就此结束。

10 处计划调用点全部改走它（`8652` 计划自身的换人收尾 / `10162` MEMENTO / `11043` MIRROR COAT /
`11114` COUNTER / `11372` JUMP KICK / `12221` DESTINY BOND / `12410` 对手击倒首发 /
`12481` EXPLOSION / `12562` 反伤 / `12968` `ent_perish`）。每个站点的输出约定一致：

```
（每一只被打死的）X is hurt by SPIKES!
Step::AutoSwitchBackup { slot: 幸存者 }
（幸存者自己的）X is hurt by SPIKES!
```

幸存者那句仍排在步**之后**，所以各站原先记录的次序规则（"该句紧跟出场句，`switchineffects`
排在 `STRINGID_SWITCHINMON` 之后"）与"没有级联"的常见情形**逐字节不变**。若整队都被走死，
则不放替换步，由各站点原有的 `Step::End(BattleOutcome::Lost)` 收场。

## 2. 有意**不**建模的部分（陷阱）

**不给被打死的那只推 `Step::Faint`**：端口的 `Step::Faint` 渲染的是**当前在场那只**的名字，
用它去报一只从未上场的补位会报错名字（这正是 M945 要修的同一类错）。所以现状是诚实的简化：
被打死的那只被结账、HP 归 0、**不上场也不宣告**，也没有它的倒下动画/叫声与 `HandleFaintedMon`
的记账。这条写在每处站点的注释里，也写在这里。

## 3. 测试

* `spikes_bill_walks_a_doomed_backup_onto_the_next_standing_mon`（`battle.rs:31031`）：
  队 `[SNORLAX, RATTATA, GEODUDE]` + 三层撒菱（账单 = 1/4 上限），RATTATA 的 HP 正好等于该账单 ——
  断言两条踩菱句**按行走顺序**出现（`doomed_line < step < survivor_line`）、
  `party[1].hp == 0`、`party[2].hp` 少了**它自己**那一份、步携带的是 2 号槽；
  第二段是"第一只满血活下来"：只有一条踩菱句、只有一个步（1 号槽）、`party[2].hp` 分文未动。
* 既有的 `auto_switch_backup_carries_the_planned_slot` 跟着校准了期望（现在步携带 2 号槽，
  最后一条踩菱句报的正是步携带的那只）。
* **非空验证**（两次都改回再跑）：行走里加一个 `break` → 变红
  （`left: [] / right: ["RATTATA", "GEODUDE"]`）；不扣血 → 变红（只报出被走死的那只）。

## 4. 还剩下的

* **对手那一侧没有并进来**：两个对手踩菱站点（`9471`、`12280`，训练家把下一只派到玩家的菱上）
  不推 `AutoSwitchBackup`（对手队列没有"槽位"这个概念），所以那边仍是单次结账；
  `double_battle.rs` 也有自己的一套（本片是单文件作业）。都登记为后续。
* `SIDE_STATUS_SPIKES_DAMAGED` 仍未建模 —— 在这里恰好是对的：原作在倒下那条路径上会清掉它
  （`battle_script_commands.c:2844`），所以每只替补确实会再挨一次，而幸存者会让它保持置位；
  端口没有"同一回合第二次换人"的路径。
* `docs/regression-m945/notes.md` §3 那条"级联未建模"已被本片取代（§2 的期望也已校准）。

## 5. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1410 passed / 0 failed / 10 ignored**（M945 的 1409 + 本片一条） |
| oracle 严格模式 | **70/70 场景 pass**，`strict_ok`/`calibration_ok` 均 true，`needs_review` 空；非零仍是那六张（battle_move_anim 182、summary_flip 26、starter_yesno 20、naming_screen 19、intro_gender 6、save_prompt 2） |
| playthrough | **13/13 里程碑**，467 战 / 6 白屏，763.5s |
| 内容回归 | 37/37 |
| 电池 21 阶段 | **20 PASS，oracle 阶段因环境偶发失败**：那一阶段 70 个场景**全部 pass**，倒在 calibration 的 `subprocess.Popen`——`target/release/firered-app` 那一刻不在（mtime 显示是 15:28 才重建，14:53 之后有过一次 relink 窗口），与本次改动无关。**单独重跑 `--only oracle`（11 分 26 秒）全绿**：70/70、`strict_ok`/`calibration_ok` 均 true、非零六张逐项不变（证据 `/tmp/m949/oracle-retry/`）。 |
