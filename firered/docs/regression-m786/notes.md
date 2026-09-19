# M786 — 自行车道两道闸回语料（Route 16 / 18 的骑车道门房）

继续 M784/M785 的"整图坐标行可入闸"路线：自行车道的两座门房。

## 一、原作执行层（照抄用）

- `Route16_NorthEntrance_1F` 与 `Route18_EastEntrance_1F` 各有**五格**柜台行
  （`…_NeedBikeTriggerTop/MidTop/Mid/MidBottom/Bottom`）：每格先
  `setvar VAR_0x8008, 0..4`，再 `goto …_NeedBikeTrigger`。
- `…_NeedBikeTrigger`（`Route16_NorthEntrance_1F/scripts.inc:18-64`）：
  `msgbox ExcuseMeWaitUp` → `closemessage` → 玩家原地转上 → `delay 20` →
  `call_if_eq VAR_0x8008, 1/2/3/4` 四选一的"走到柜台"走位（0 号那格不走近）→
  `msgbox NoPedestriansOnCyclingRoad`（Route 16）/ `YouNeedABicycle`
  （Route 18，**两座门房文案不同**）→ `Movement_WalkRight` → `releaseall`。
- 行的武装是 `VAR_TEMP_1 == 0`，由门房自己的 OnTransition 在**有自行车时**置 1
  （`call_if_set FLAG_GOT_BICYCLE, …_DisableNeedBikeTrigger`）。

## 二、端口改了什么

| 位置 | 之前 | 现在 |
|---|---|---|
| `run_coord_script` | 手写：`got_bike` 为真就放行，否则拼一句"Excuse me! Wait up, please!\pNo pedestrians are allowed on CYCLING ROAD!"并推回一格 | 两张图各加一条闸走编译触发表（五格 + 进出车道那几条 `SetEntering/ExitingCyclingRoad` 一起接管）；手写分支留作兜底 |
| 测试 | `cycling_road_needs_bike` / `cycling_road_vars_and_both_gate_houses` 断言"被推回一格"与合并的那句文案 | 改成原作语义：两段文案分开（"Excuse me!" 与后续那句）、走完柜台再被送到右边、有车时由 OnTransition 把 `VAR_TEMP_1` 置 1 |

## 三、抓出来的偏差

1. **两座门房的文案不同**：Route 16 是 "No pedestrians are allowed on CYCLING ROAD!"，
   Route 18 是 "You need a BICYCLE to go out on CYCLING ROAD!"——端口原来的手写分支把
   Route 16 的那句套给了两座房子。
2. **"推回一格"其实是"走到柜台再送到右边"**：原作让玩家先走到对应那一格的柜台前，
   说完再 `walk_right` 出去（底格 (6,14) 走完落在 (7,10)），不是原地弹回。
3. **放行的判据**：端口旧分支看 `self.got_bike`（Rust 字段），原作看 `VAR_TEMP_1`
   ——由门房 OnTransition 依 `FLAG_GOT_BICYCLE` 设定。

## 四、留着的差距

1. 手写兜底保留（与 M768-M785 同一政策）。
2. Victory Road 三张图、Cinnabar、MtEmber、Four/Five Island、Three Island、RecordCorner、
   BattleColosseum 等"整图可入闸"的坐标行仍未接（多为中后盘内容）。

## 五、电池

- `cargo test -p firered-app --lib`：**1220 passed / 0 failed / 5 ignored**
- `cargo test -p firered-data --lib`：**306 passed**
- 内容回归：**29/29**
- 通流程回归：**11/11**
- 审计三件套：`extract_object_scripts --check` up to date、object scripts **1233 runnable**、
  gap 列表 **17** 条、校准 4/4
