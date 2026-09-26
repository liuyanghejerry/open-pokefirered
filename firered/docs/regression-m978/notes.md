# M978 — 修好 harness 那两处（跨图目标 / 堵门等待），出生停靠仍差**一步**

日期：2026-09-26。M977 的处方是"先修 harness，再重放出生停靠那份改动"。本片把 harness 修了、
**单独验过**、然后把模型改动重放了一遍 —— 结论是：**harness 那处修对了，模型改动仍差一步**，
那一步也定位清楚了（见 §4）。

## 1. harness 修了什么（`scripts/frlg.py`，+18/−5）

两条都实现了，因为两条都是**一般性地正确**的：

* **跨图目标 ⇒ 空操作**（`nav_to`，在取到网格之后）：目标点若落在**当前地图的网格之外**，
  它属于**另一张地图** —— 这一跳没有任何东西可走，于是直接返回原状态，
  交给调用方自己的地图检查（`enter_warp` 的 `expect_map`、那条腿的
  `require(... "Route 25")`）去重新规划，而不是让 BFS 对一个它从没听说过的瓦片报 `no path`。
  **这一条就是修掉失败的那条**：原来那句 `no path (7, 4) -> (51, 5) … size 15x10` 消失了。
* **对堵门 NPC 做有界等待**（BFS 的放宽阶梯）：沉降拍从 2 提到 30（每次 `self.step(20)`，
  仍受 `tries` 封顶），让一个停在唯一门口、而停靠现在最长可达 **128 帧 ROM 钟**的漫游者
  有机会走开，再决定放弃。它在这几次运行里都不是第一失败点，但补上了阶梯本来就缺的一般健壮性。

## 2. harness 修复**单独**验证

在（M976 状态的）树上只带这一处 harness 修复跑 playthrough：
**pass —— 13/13 里程碑、447 战、7 白屏、984.7 s**（`/tmp/m978-play-harness`）。
也就是说它不会扰动已经全绿的树。

## 3. 模型改动重放

`first_dock` + `seed_first_docks` + 四处调用点 + 出生 `cooldown: 0` + 测试重定相，
逐字照 M977 §2 重放（`game.rs` 又是 **+190/−53**）；golden 用项目自己的工具重生成，
**足迹与上次完全相同**：`smoke.jsonl` 75/79 行（全 `npcs`，**57** 个帧缓冲哈希）、
`sight.jsonl` 64/138（只 `npcs`，无 `fb`）。

## 4. 两道一起跑的四道门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1426 passed / 0 failed / 10 ignored** ✓ |
| 视觉 oracle（全量 70 场景） | **70/70 pass**、`strict_ok: true`、`needs_review: []`、`calibration_ok: true`，689.9 s —— **无一张受门控的场景移动**（非零仍只有 `summary_flip` 25 px），且各排除带数字与回退前那次**完全相同**（pokecenter 523、四张 PC 57、intro_pause 29、battle_typing 48、field_page 29、starter_yesno 0） ✓ |
| 内容回归 | **37/37 pass**，65.1 s，退出码 0 ✓ |
| playthrough | **FAIL** ✗ —— `m12_bill_ticket`：`warp (51, 4) expected Route25_SeaCottage, at ('CeruleanCity_PokemonCenter_1F', 7, 4)`，11/13 里程碑、450 战、**8 白屏**、753.7 s |

**失败点与诊断**：有了跨图跳过，那条腿不再死在 BFS 上，而是走到 Route 25 小屋那一跳时死在
`enter_warp` **自己的地图检查**上 —— 玩家当时正站在华蓝宝可梦中心的**治疗点 (7,4)**，
也就是在这一腿中途被 whiteout 丢回了那里（这一轮的白屏数比此前任何一次都多一个：8 vs 7，
说明模型改动确实把战斗序列挪进了那个窗口）。那条腿的 whiteout 阶梯
（`for attempt in range(1, attempts+1)` … `except Whiteout`）**只在 `attempt < attempts` 时重试**；
而"计划过期"如果表现为**地图不匹配**而不是 `Whiteout`，就不可重试 —— 而它的主体还假定
`cerulean_center(g)` 那次治疗已经把玩家留在中心**外面**。

所以：**harness 修复 = 确认有效**（它去掉了先前那个 abort）；**模型改动 = 其它三项门控全绿**，
但在那条腿能"从治疗点重新规划"之前无法落地。

## 5. 本片最终状态

按"绝不留红门控"的兜底指示，模型改动**再次回退**，只留 harness 修复：
`git status` 只有 **`scripts/frlg.py`**（+18/−5）；`crates/firered-app/src/game.rs` 与两个 golden 文件
与 M976 状态**逐字节相同**；套件 **1426 passed / 0 failed / 10 ignored**；电池 **21 阶段全 PASS**，37 分 53 秒（证据 `/tmp/m978/battery/`）—— content 37/37、oracle 70/70 严格、playthrough 13/13（987 s）。

## 6. 下一片（只剩一小步）

落地出生停靠改动所需的**最后一处**仍在 harness 侧、而且很小：
让 `m12_bill_ticket`（或 `enter_warp` 的 `expect_map` 检查）把"地图不对 / 计划过期"当作**可重试** ——
那条腿自己的 `cerulean_center(g)` 本来就会从玩家**当前所在**重新规划，
所以在这个信号上再重试一次应该就能过去。端口侧的处方与 M977 §3 一致，不需要改。
