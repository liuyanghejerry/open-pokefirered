# M1084：捕猎团的续航 —— PP 进调试面，捕猎团学会"该回就回"

作业单：M1083 §5 剩下的那一半（"给捕猎团一条 PP 预算"）。M1083 把塔那一站的
**走法**修好、却没敢接线，因为长路的白屏都出在**主力的 PP**上：CHARIZARD 的四招
（SCRATCH 35 / CUT 30 / STRENGTH 15 / METAL_CLAW 35 = **115 PP**）要扛整条捕猎团
（~100 场），带里没有 PP 道具、商店也不卖 —— 宝可梦中心是唯一的回满处。本片把
"看得到 PP"和"该回就回"这两件事建起来。

## 1. 改了哪些

| 位置 | 改了什么 |
|---|---|
| `crates/firered-app/src/game.rs`（`debug_server_state` 的队伍行） | 新字段 **`pp`**：与 `moves` 同序的"每招还剩多少 PP"（`Mon.moves` 的第二个元素本来就是剩余 PP）。+1 单测 `the_debug_state_carries_the_pp_of_each_move`（形状、与 `assets/pokedex.json` 的书值一致、把第一格改成 3 再读回来 —— 证明是"剩余"不是"上限"）。 |
| `assets/golden/sight.jsonl` | 按 `regenerate_golden_traces` 的既定路径重录（st schema 变更）：逐行对比**只有** `st.party[].pp` 是新增的，其余字段逐字节不变。 |
| `scripts/frlg.py` | 新 `Game.pp_left(mon=0)` / `Game.pp_frac(mon=0)`，外加 `_move_pp_book()`（读 `assets/pokedex.json` 的 moves 表拿书值，用来算"还剩几成"）。 |
| `scripts/playthrough_frlg.py`：新 `center_restock(...)` | **该回就回**的政策：当主力的 PP（或血条）掉到线下时，走进本镇的宝可梦中心、回满再出来；没到线就不走（`pp_floor=0.5`、`hp_floor=0.6`）。返回"这一趟有没有走"，并打一行 `[restock]`。 |
| m33 的三处接线 | `the_route3`（Pewter）、`the_south_road`（Vermilion）把 M1083 的**无条件**治疗换成这条政策；`the_pallet`（Lavender 起步，最长的一段：12..15 号路 → Fuchsia → 18/19/20 号路 → 海之洞穴）**新增**一次政策治疗。 |

## 2. 证据（`/tmp/m1084/`）

```
$ python3 probe_pp.py     # 三个 m33 档的主力，直接从调试面读
m33g_route3: lead CHARIZARD L76 moves ['SCRATCH','CUT','STRENGTH','METAL_CLAW']
             pp [27, 30, 0, 25] | sum 82 frac 0.71
m33j_tunnel: ... pp [33, 30, 4, 28]  | sum 95 frac 0.83
m33k_sea:    ... pp [34, 30, 1, 35]  | sum 100 frac 0.87
        # 档上看着还有八成，可每个 **段** 都要从这样的档再打 30~50 场：
        # m33g 那档只剩 82，Route 3 + 月见山两个猎场打完就见底 ——
        # 这正是 seg40/seg42 白屏的位置（M1083 §5）。
```

`_move_pp_book()` 抽查：SCRATCH 35 / CUT 30 / METAL_CLAW 35 —— 与 §1 的 115 合计一致。

## 3. 门控（本片实测）

| 门 | 结果 |
|---|---|
| app 单测 | **1655 passed / 0 failed / 11 ignored**（+1 新测；golden 重录后 `golden_traces_hold` 恢复绿） |
| data 单测 | **326**、0 failed |
| 内容回归 | **45/45**、exit 0（`gates/content/`） |
| oracle | 79 场景、`strict_ok`、`calibration_ok`、`needs_review=[]`、exit 0（`gates/oracle/`） |
| 并行门 | **43 段 = 33/33 里程碑 PASS**、992 战 / 24 白屏、最慢段 **779.3 s**、`failed: []`（`gates/parallel/`） |
| 政策的现场证据 | 某个 m33 段里真的打出了这一行：`[restock] CHARIZARD at 74% PP / 53% HP -> 115 PP (85 before)` —— 血条先过线（53% < 60%），进去回满，出来是 115 ✓ |

## 4. 收尾

`pgrep -fl "playthrough|firered-app|visual_oracle|content_regression|battery"` 复查为空
（见提交信息）；证据目录 `/tmp/m1084/` 提交后删掉。

## 5. 下一片

塔那一站（M1083 §5 的后半）：走法已经能跑、续航政策已经就位，接下来
① 把 `the_tower(g, tour, ...)` 接回 `the_pallet`；② `--from m32_return_to_kanto
--until m33_national_dex --write-set` 重抓一遍；③ 并行门。若抓档的骰子仍然白屏，
按 M1083 的办法先落地已确定的部分并把现场写进 notes。
