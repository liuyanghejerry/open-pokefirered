# M542 — `summary_flip` 滑入相位：初始 x 已从原作读出，但按它实现反而更差（已回退）

M541 把 26px 拆到帧（f11 的 380px = EXP 条滑入相位），本轮去原作里找**初始 x**，
找到并逐条落成端口的逐片绘制——**三轮实测都比现状差，故全部回退**：本轮**无代码
改动**，`SCENE_EXCLUDE` 也**没有**移除。下面把「读到的规则」「实测三版」「为什么
按规则做反而更差」全部留档。

## 1. 初始 x 的出处（原作行号）

| | 滑入前（右） | 到位（左） | 距离 |
|---|---|---|---|
| EXP 11 片 | `xpos[i] = (8 * i) + 396` — `PokeSum_SetHpExpBarCoordsFullRight`，`src/pokemon_summary_screen.c:1534` | `(8 * i) + 156` — `PokeSum_SetHpExpBarCoordsFullLeft` `:1549` | 240 px |
| HP 9 片 | `xpos[i] = (8 * i) + 412` — 同函数 `:1539` | `(8 * i) + 172` — `:1553` | 240 px |

滑入本身：`PokeSum_FlipPages_SlideHpExpBarsIn`（`:3027-3055`）——每帧 `xpos[i] -= 60`、
每片 clamp 到自己的终点；调用点是 `PokeSum_FlipPages_HandleHpExpBarSprites`
（`:3109-3117`，条件 `curPageIndex == PSS_PAGE_SKILLS && pageFlipDirection == 0`）。
按这三处，**两串都以「目标 + 240、每帧 −60、逐片 clamp」滑入**，即第 k 帧的偏移
`d(k) = max(0, 240 − 60k)`（两串共享同一个 d）。

## 2. 实测（`visual_oracle.py` 的逐帧差，不过滤排除带）

| 版本 | f10 | f11（最差） |
|---|---|---|
| 现状（M541 的按帧计数近似：`k==1` 画 HP 2 片、`k>=2` 画满 9 片、`k>=3` 画 EXP 整条） | **1px** | **380px** |
| A：两串都用 `d = max(0, 240 − 60k)` | 452px | 880px |
| B：同上但整体提前一帧（`180 − 60k`） | 681px | 380px |
| C：HP 保留现状的逐片揭示，EXP 用 `d = max(0, 180 − 60k)` | 195px | 380px |

三版都不如现状（f10 从 1px 变成 195–681px，f11 最多到 880px），故**回退**。

## 3. 为什么按原作规则做反而更差（下一步要查的）

原作给两串**相同的 240px 距离**，但 ROM 自己的帧读出来不是这样：

- M541 量的到达范围（行 131 = EXP、行 35 = HP，与稳态帧逐像素比）：
  **f10 的 HP 行只差 1px**（几乎就位）而 **EXP 行整行未到**；f11 的 EXP 行**还差 60px**、
  f12 才齐。⇒ 两串**不共享相位**：HP 明显比 EXP 早到位约一帧，而按 §1 的规则它们
  应当同步。
- 一个可能的机制：`PokeSum_FlipPages_HandleHpExpBarSprites` 是从**每帧都跑的
  回调**（`VBlankCB_PokemonSummaryScreen` 一带）里调的，而**页面**的滑动跑在翻页
  **task 的 case** 里（`PokeSum_FlipPages`，一 case 一帧）——两者对「一帧」的计数
  起点不同，所以条子的 d 与端口的 `k` 之间不是简单的一一对应。要把这层对齐，
  下一步得先确认 HandleHpExpBarSprites 的**调用点**（谁、每帧还是每 case）与
  `curPageIndex`/`pageFlipDirection` 在翻页过程中的**翻转时点**。

## 4. 结果

`summary_flip` 报告值不变（**26px = 0.0677%**，带排除；不过滤该带时最差帧仍是
f11 = 380px = 0.99%），其余 18 场景仍 0px（含 `summary_info`/`summary_skills`/
`summary_moves`/`summary_moves_info`）、校准 3/3。本轮无代码改动，测试与电池与
M540/M541 相同。
