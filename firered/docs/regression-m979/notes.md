# M979 — 出生停靠**落地**：先把"计划过期"做成可重试，再重放那份改动

日期：2026-09-26。M977/M978 两次都倒在 playthrough 上；本片补上最后一步 harness 修复，
那份出生停靠改动**终于全门控通过**。

## 1. harness：新增一个**可重试**的信号 `Replan`（`scripts/frlg.py` +13、`playthrough_frlg.py` +24/−6）

```python
class Replan(AssertionError):
    """The leg's plan no longer matches the field … a ladder that has one
    re-runs the leg from wherever the player actually is (M978)."""
```

* 它**继承 `AssertionError`**，所以没有为它写分支的阶梯会**照旧失败**（其它地方行为一律不变）。
* 归属是 `enter_warp` 的 `expect_map` 检查：它现在抛 `Replan` 而不是 `require` 失败；
  m12 那条腿接住它并**从玩家当前所在重新规划**：

  ```python
  except Replan as e:
      # re-running the leg costs a walk and no whiteout attempt, so it draws
      # on its own small budget. `cerulean_center` at the top re-plans …
      replans -= 1
      if replans < 0: raise
  ```

  **白屏预算仍是 3 次尝试**，计划过期另给一份有界预算（3 次）—— 重走一遍很便宜，不该消耗白屏额度。
  `while … else:` 在腿始终没落地时给出清楚的失败信息。上一轮那处 off-map 跳过（`nav_to` 对网格外目标直接返回）原样保留。

**决定性的证据**（运行日志里那两条此前杀死整轮的状态，这次被接住并恢复、两次之后落地）：

```
[bill] plan stale (… warp (51, 4) expected Route25_SeaCottage, at ('CeruleanCity_PokemonCenter_1F', 7, 4)) — re-planning
[bill] plan stale (… at ('CeruleanCity_PokemonCenter_1F', 14, 3)) — re-planning
[ok] m12 at Route25_SeaCottage (7,6)
```

## 2. harness 单独验证

在（当时的 M976 状态）树上只带这处修复跑 playthrough：**pass —— 13/13、447 战、7 白屏、984.7 s**
（`/tmp/m979-play-harness`）。

## 3. 模型改动重放（足迹与两次尝试完全相同）

`first_dock` + `seed_first_docks` + 四处调用点 + 出生 `cooldown: 0` + 测试重定相：
`game.rs` **+190/−53**；golden 用项目工具重生成：`smoke.jsonl` **75/79 行**（全 `npcs`，**57** 个 `fb` 哈希）、
`sight.jsonl` **64/138 行**（只 `npcs`，无 `fb`）。

## 4. 四道门控（模型 + harness 一起）

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1426 passed / 0 failed / 10 ignored** ✓ |
| 视觉 oracle（全量 70 场景） | **70/70 pass**、`strict_ok: true`、`needs_review: []`、`calibration_ok: true`，698.3 s。**无受门控场景移动**（非零仍只有 `summary_flip` 25 px），且每张场景的（受门控/被排除）数字与前一次同模型运行**逐项相同**：带内位移照旧（pokecenter 523、四张 PC 57、intro_pause 29、battle_typing 48、field_page 29、starter_yesno 0） ✓ |
| 内容回归 | **37/37 pass**，65.1 s，退出码 0 ✓ |
| playthrough | **pass** —— `{"reached": [m01…m13], "battles": 463, "whiteouts": 9, "wall_seconds": 786.1}`。遭遇序列如预期地移了（白屏 9 vs 之前 7），而那条腿的重试循环**把计划过期吸收了**而不是死在上面；整轮反而**更快**（786 s vs 984 s） ✓ |
| 电池 21 阶段 | **全部 PASS**，34 分 38 秒（证据 `/tmp/m979/battery/`）—— content 37/37、oracle 70/70 严格、playthrough 13/13（787 s，比此前更快） |

## 5. 最终树

`crates/firered-app/src/game.rs`（+190/−53）、`assets/golden/smoke.jsonl`、`assets/golden/sight.jsonl`、
`scripts/frlg.py`（+13）、`scripts/playthrough_frlg.py`（+24/−6）。
这条寄存器（出生停靠）到此清零；剩下的既有残项仍是 M976 记的那两条
（`WALK_SEQUENCE_*` 的每类型回位捷径、原地踏步的**姿势**）。

## 6. 一句话教训（值得留在笔记里）

两次回退都不是模型错，而是**harness 把"计划与现场不符"当成了不可恢复**。
修的时候要**一般化**：`Replan` 继承 `AssertionError`、另给一份有界预算、
不消耗白屏额度 —— 于是它既不改变其它地方的行为，又恰好覆盖"被 whiteout 丢在别处"这一整类情形。
