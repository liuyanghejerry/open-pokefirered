# M961 — 整队被撒菱走空时，最后那只也有它那一拍（这类缺口的收口）

日期：2026-09-25。M960 笔记 §5 记的是这一族的**最后一处**缺口：撒菱级联把**整队**走空时，
`backup_spikes_chain` 的游走把最后那只死掉的留在"幸存者"格里
（`chain.split_at(len-1)` 按长度切，不看 `died`），而各站点在队里没人时直接跳
`Step::End(BattleOutcome::Lost)` —— 于是那最后一只**既没有它那句踩菱、也没有倒下宣告**。
原作对它是照跑同一趟 `BattleScript_SpikesOnFaintedBattler` 的
（`data/battle_scripts_1.s:3371-3378`：踩菱句 → `tryfaintmon` → `tryfaintmon_spikes` → getexp →
`HandleFaintedMon`）。对手侧这半边在 M957（补踩菱句）与 M959（补倒下）已经补齐，
玩家侧于是成了唯一的例外。

## 1. 改法（`battle.rs`，10 处玩家侧站点）

每处 `backup_spikes_chain` 调用的 `else`（也就是收场那一支）按 `died` 分开：

```rust
} else {
    // 游走把整队走干了：那一只也死了，同一趟脚本照样给它两拍
    // （BattleScript_SpikesOnFaintedBattler, data/battle_scripts_1.s:3371-3390）
    if let Some((name, species, _i, dmg, true)) = survivor.first() {
        if *dmg > 0 { steps.push(Step::ShowText("… is hurt by SPIKES!")); }
        steps.push(Step::FaintNamed { is_player: true, name: name.clone(), species: species.clone() });
    }
    steps.push(Step::End(BattleOutcome::Lost));
}
```

`survivor` 为 `None`（队里压根没有后备）时**仍然只推 `Step::End(Lost)`** ——
空队的判定逐字节不变；不加经验、不加出场句、不改任何别的行为。

站点与新增块的行号：`8745→8778`、`10319→10353`、`11228→11264`、`11329→11365`、
`11617→11653`、`12496→12532`、`12758→12794`、`12859→12895`、`12970→13006`、`13406→13439`。
`backup_spikes_chain` 的文档注释（`3713`）也改成"最后一条要么是幸存者、要么是游走把队伍走干时
最后被账单带走的那只"。

## 2. 对手侧：**已经是好的**（逐处读过，没有改动）

三处对手侧站点（ROAR/WHIRLWIND `9594-9635`、训练家补位 `12591-12635`、PERISH `13491-13532`）
的"队列走空"分支早已在 `End(Won)` 之前把 `survivor` 逐只按 踩菱句 → `FaintNamed` → 经验
推完 —— M959 那次接线是完整的。

## 3. 测试

`spikes_bill_wiping_the_party_announces_its_last_walker`（`battle.rs:32157`），走 **MEMENTO 站点**
（用现有 harness 就能造出来）：队 `[SNORLAX, RATTATA, GEODUDE]`、`enemy_spikes = 3`、
两只站着的都恰好 `max_hp / 4`、对手睡眠，`plan_turn(…, "MEMENTO")` 把整队走干。
断言：两句账按行走顺序、没有 `AutoSwitchBackup`、
`assert_walker_faints_where_it_drops(GEODUDE, …, End(Lost))`（踩菱 < 倒下 < 收场）、
倒下那一步正好在 `lost - 1`、玩家侧 `FaintNamed` 恰好两个。

**非空验证**：注释掉 MEMENTO 站点那个新推入 → 红在
`battle.rs:31586: GEODUDE's own faint is announced`；恢复后 `grep -c 'TEMP(verify)'` = 0。

## 4. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1418 passed / 0 failed / 10 ignored**（M960 的 1417 + 本片一条） |
| 电池 21 阶段 | **全部 PASS**，37 分 31 秒（证据 `/tmp/m961/battery/`） |
| oracle 严格模式 | 70/70 场景 pass（与 M920 起逐项一致） |
| playthrough | 13/13 里程碑，767s |

## 5. 还剩下的

* 10 处里只有 MEMENTO 那处被测试驱动；其余 9 块逐字相同（每次 `replace_all` 前都核过各站点出现次数、
  改完逐处重读），仍属间接覆盖 —— 与 M960 记的同一条说明。
* 走死者仍然只有消息 + 倒下音效 + 叫声：**没有倒下动画/血条拍**（M959 §5 的残项，
  它挂在"在场那只"的显示处理上）。
* 这一族（撒菱 × 换人 × 级联 × 记账 × 宣告）到此收口。下一件大活仍是
  **脚本驱动送出台词 + 驱动时钟重标**（`battle_throw` 整段 53848 px，其中 `f000..f078` 14396、
  `f079..f093` 14224；耦合点见 M935/M936 笔记）。
