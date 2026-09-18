# M748 — 动作资产不再是"手工地图清单"：全部 420 张地图的动作都在，审计也覆盖全语料

M746 把 `applymovement` 的缺口记了下来，并给**前期** 34 张地图加了一条会跑的检查。
顺着那条检查往全语料一放，缺口立刻现形：**113 个动作标签、54 张地图**查不到 ——
因为 `extract_movements.py` 的 `MAPS` 是一份手写清单（注释写着"端口今天真的会播
这些场景"），15 张图。清单外的地图上序列查不到，执行器只会 `None => {}`：**场景照
跑、动作没有**。

## 一、这一轮做了什么

- `extract_movements.py`：`MAPS` 改成**从 decomp 自己取**
  （`data/maps/*/scripts.inc` 全量，只有 5 个连线房间排除 —— 那是 Cable Club 的场
  景，单机端口不跑）。实测**全部 356 个地图动作标签都能过 `keep()`**（0 个因为不支
  持的指令族被丢）。资产：15 → **420 张地图、157 → 614 个标签**，JSON 104 KB。
- `SHARED_FILES` 补上审计点出来的 4 个共享文件：`seagallop.inc`（港口登陆那一步）、
  `route23.inc`（徽章走廊里往下走）、`cable_club.inc`（宝可梦中心二楼的连线间服务员
  与进场动作）、`field_moves.inc`（ROCK SMASH 的碎岩）。共享标签 30 → 150。
- 审计的这条检查**从"前期 34 张图"扩到全语料**，缺口表也从
  `EARLY_HAND_MOVEMENTS` 改名 `HAND_MOVEMENTS`（不再是前期专用），收两条
  "端口自己走另一条路"的决定：`Movement_CutTreeDown`（`cut_tree`）与
  `Movement_BreakRock`（`rock_smash_break`）—— 这两个动作的可见部分都是端口自己的
  场地特效（`FLDEFF_CUT_TREE` 等），序列本身只有这两条指令。

  现在报：

  ```
  early-game applymovement labels: 361 sites, 36 kept to the port's own path, 0 missing
  applymovement labels (all maps): 1977 sites, 36 kept to the port's own path, 0 missing
  ```

## 二、可见效果

那 54 张地图上的过场现在真的会走位：One Island 港口下船后 Bill 带着玩家走进中心、
火箭队仓库、华蓝道馆…（M746 只补了前期 4 张图，这一轮补齐其余的）。

## 三、测试

- `on_frame_table_rows_fire_on_the_var_match` 跟着改：One Island 那场"下船进中心"
  现在真的会走（正是这一轮的目的），所以断言从"玩家一动不动"改成"**输入**不会把玩家
  往右带，动的是脚本自己的 `applymovement`"，并断言确有动作在飞。
  其余 1200+ 条用例不动即过。

## 四、电池

app **1204** / data **305** / content 23/23 / playthrough 11/11；审计三件套
（含 `extract_movements.py --check`）与 `--calibrate` 4/4 全绿。

## 五、下一步（按顺序）

1. 音频的中间档：每样本 5–6 bit 的自适应差分 + 2.7–3.2 倍率（M747 里选了 8-bit 直读
   的一侧，这一步可以再往前一档）。
2. Elite Four / Champion 的 mugshot（十六格过渡族里最后一块）。
3. 差分验收：用两边的记录比对"第一次状态分歧"（`script_pos` / `rng_calls` 已经在
   差分里，值得接一条自动跑的用例）。
