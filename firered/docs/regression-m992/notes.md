# M992 — 强制移动表**通表闭环**：实现三向海流与瀑布下冲，并拆掉一个硬编码特例

日期：2026-09-27。M990/M991 之后还剩几条未建模的 `sForcedMovementFuncs` 行。本片**先做数据普查**
再决定做什么 —— 结果比预想干净：FRLG 里**只有** ice、三向 current、瀑布、旋转板这几种行为真的存在。

## 1. 数据普查（427 张地图 / 383 个 layout）

统计方式：解 `assets/maps/*/` 的 `map.bin` + `attributes_{primary,secondary}.bin`（行为 = 属性 u32 的
bit0-8，metatile id 640 为 primary/secondary 分界，与 `crates/firered-data/src/maps.rs:402-421` 一致）；
同时扫 ROM 侧 `data/layouts/layouts.json` 的 383 个 layout 作对照。

| 行为 | ROM 表行 | 端口地图里的块数 | ROM layout 里的块数 | 结论 |
|---|---|---|---|---|
| `MB_WALK_{E,W,N,S}` 0x40-0x43 | `ForcedMovement_Walk*`（`:335-353`，NORMAL 16） | **0** | **0** | 跳过：FRLG 没有任何地图用 |
| `MB_SLIDE_{E,W,N,S}` 0x44-0x47 | `ForcedMovement_Slide*`（`:408-431`，FAST_1 8） | **0** | **0** | 跳过：同上 |
| `MB_TRICK_HOUSE_PUZZLE_8_FLOOR` 0x48 | 表第 1 行（Slip 族） | **0** | **0** | 跳过：FRLG 无特技屋 |
| Secret Base 跳/旋垫 | `ForcedMovement_MatJump/MatSpin`（`:433-442`） | 0 | — | 跳过，而且 **ROM 自己就是死行**：`MetatileBehavior_IsSecretBaseJumpMat`/`IsSecretBaseSpinMat` 在 FRLG 里直接 `return FALSE`（`metatile_behavior.c:620-621`） |
| `MB_WATERFALL` 0x13 | 表 `:246` → 南向海流（FAST_2 6） | **80**（IcefallCave_Entrance 35、Seafoam B3F 20、KindleRoad_EmberSpa 16、CapeBrink 9） | 92 | **实现** |
| `MB_EASTWARD_CURRENT` 0x50 | `PushedEastByCurrent`（`:394-397`） | **42**（B4F 31、B3F 11） | 53 | **实现** |
| `MB_SOUTHWARD_CURRENT` 0x53 | `PushedSouthByCurrent`（`:384-387`） | **45**（B3F） | 61 | **实现** |
| `MB_NORTHWARD_CURRENT` 0x52 | 同族（M990 已做） | 142 | 157 | 保留，改为**地块自决** |
| `MB_WESTWARD_CURRENT` 0x51 | `PushedWestByCurrent`（`:399-402`） | **0** | 5（全在 `RS_SAFARI_ZONE_*`，FRLG 不可达） | 跳过：唯一不接的方向，注释写明 |
| （旁证）`MB_CRACKED_ICE` 0x27 | 不在本表（自行车分支） | 0 | **0** | M991 §5 那条"自行车裂冰走 FAST_1"在任何数据里都不可能触发 |
| （旁证）`MB_ICE` 0x23 | Slip（M991 已做） | 189（HallOfFame 119、Icefall B1F 70） | — | 已做 |

## 2. 落地（复用 M990/M991 的 `start_forced_step` + `current_push: (Direction, Speed)`，无分叉）

* 新增 `MB_EASTWARD_CURRENT`/`MB_SOUTHWARD_CURRENT` 常量；`MB_NORTHWARD_CURRENT` 的注释改成三向共用。
* 新增 `current_direction(behavior)`（紧挨 `spin_direction`）：east→Right、north→Up、south→Down、
  **waterfall→Down**（表 `:246` 用的就是南向那行），west 不接。
* `on_arrive` 的强制移动统一为"**地块自决**"：`spin` → FAST_1、`MB_ICE` → 落地那一步的方向 FAST_1、
  `current_direction` → FAST_2；**删掉 M990 那个 `map == "SeafoamIslands_B4F" && !stopped && 北向` 特例**。
  依据有数据：布局切换由**方块**完成，端口的 CALM 表已精确复刻 ROM 的 stopped layout
  （B4F 余 15 个北向、B3F 余 16 南 + 6 东 + 12 瀑布 = ROM 三个 stopped layout 的计数，**逐项相等**）；
  这些余下的 current 里有 **9 个**（B4F (26..28,19..21) 水池）**碰撞为 0、可达**，旧条件把它们也压掉了 ——
  现在会照 ROM 规则扫，新测试专门钉住这一点。
* 碰撞门（`start_forced_step` 里 M991 加的 `DoForcedMovement` 前置检查）照旧：B3F 南向水道滑一格就被
  高程挡住、瀑布底部 (25,23) 是 collision=1 的墙，测试里都验到。

## 3. 测试（逐帧 e2e）

* `the_currents_use_their_own_direction`：B4F 东向水道 —— 交接帧不动像素、3 帧半格（8px）、6 帧跨格；
  随后链条保持 **6 帧/格**的完整路径（(11,5)→(16,5) 东行，再转北沿 (16,4)→(16,1)，每格差 6）并停下；
  B3F 南向一格后被地图挡住、push 归零；**stopped layout 水池里 (27,19) 仍武装 `(Up, Fast2)` 并北扫一格出池**。
* `the_waterfall_sweeps_the_surfer_down`：Icefall 瀑布柱 (17,14..20) —— 交接帧、3 帧半格、6 帧一格，
  随后**整柱 7 格连滑**（y15→y21，每格 6 帧）停在不可再滑的底格。
* 既有 M850 攀瀑、M990 海流/旋转板、M991 冰面与自行车测试全部保持通过。

## 4. 门控

| 门控 | 结果 |
|---|---|
| `cargo test -p firered-app --lib` | **1435 passed / 0 failed / 10 ignored**（基线 1433 ＋ 新增 2 条） |
| 视觉 oracle（全量 70 场景） | **70/70 pass**、`strict_ok: true`、`needs_review: []`、`calibration_ok: true`，**与 M991 逐场景 0 差异** —— 70 个场景里**没有任何** current/瀑布/冰面/walk/slide 地块，**结构性不敏感**（证据是 §3 的逐帧测试） |
| 内容回归 | **37/37 pass**。唯一的 `league-endgame-ladder` 会进名人堂（该图有 119 块 `MB_ICE`），但那里是脚本锁定的过场、不产生场地步进；没有任何用例游过 current 或冲过瀑布 |
| playthrough | **pass，13/13**，447 战 / 7 白屏 / 996.4 s（路线**不含** Seafoam/Icefall/瀑布，也不骑车 —— 完全不覆盖本次新增地块） |
| golden/trace | **未动**（三个门禁只写 `/tmp`；`git status` 只有 `game.rs`） |
| 电池 21 阶段 | **全部 PASS**，38 分 22 秒（证据 `/tmp/m992/battery/`）—— app 1435、data 313、content 37/37、oracle 70/70 严格、playthrough 13/13（1004 s） |

## 5. 结论与遗留

`sForcedMovementFuncs` 现在**通表闭环**：凡在 FRLG 任何 layout 里出现过的行为都已接线
（ice、三向 current、瀑布、旋转板）；不接的只有 4 类"**零地块**"行为（WALK_*、SLIDE_*、
特技屋地板、秘密基地垫 —— 后者在 ROM 里本身就是 `return FALSE` 死行）与 `MB_WESTWARD_CURRENT`
（只在不可达的 RS layout 里）。

仍未做、且与本体机制无关的：acro-bike 的 bumpy-slope 面向修正；裂冰/岩阶（0 地块，无法验证）。
