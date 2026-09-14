# M520 — 变量层与坐标触发器（剧情脚本第二刀）

M519 的差距清单里最大的两块：**118 条可达坐标触发器**（缺一层最小变量支持）与
**57 条按旗标改台词**。这轮先把"层"建起来，再消费一批。

## 变量层（`firered-data::vars`）

照 decomp `src/event_data.c`：

- `GetVarPointer`（`:185-214`）把 `id < SPECIAL_VARS_START(0x8000)` 映射到
  `gSaveBlock1Ptr->vars[id - VARS_START(0x4000)]`，再往上映射到 `gSpecialVars`；
- 生命周期（本端口照做）：
  - `VAR_TEMP_0..F`（0x4000-0x400F）—— **每次进图清空**
    （`ClearTempFieldEventData`，`:49-56`，由 `overworld.c:762/:797` 两个载入器调用）；
  - `VAR_0x8000+`（`gSpecialVars`：`VAR_FACING`/`VAR_RESULT` 等）—— 暂存，不进存档；
  - 其余（`VAR_MAP_SCENE_*` 那族）—— 进存档块，新建时清零（`InitEventData`，`:42-47`）。
- `save.rs` 的 `SaveState` 因此多一个 `#[serde(default)] pub vars: Vec<(String, u16)>`
  （只存存档块那半）。

## 坐标触发器（`TryRunCoordEventScript`）

照 `src/field_control_avatar.c:1025-1062`（`TryRunCoordEventScript` +
`GetCoordEventScriptAtPosition`）接入：每步之后按"玩家落点 + 触发类型"找 `coord_event`，
命中就跑它的脚本；`coord_armed` 负责按旗标/变量判断"该条现在是否武装"
（`Route23` 那套 `VAR_MAP_SCENE_ROUTE23` 分档就是靠它）。

本刀消费的 7 类（均标 decomp 行号，见 `game.rs` 的 `run_coord_script` 与各 `*_walk_on`）：

1. **Cycling Road 进出**（`data/event_scripts.s:1145-1156`）：置/清
   `VAR_MAP_SCENE_ROUTE16` 与 `FLAG_SYS_ON_CYCLING_ROAD`；
2. **16/18 号道路闸口的单车闸门**（`Route16_NorthEntrance_1F/scripts.inc:18-64`）：没车就把玩家推回去；
3. **Cycling Road 的双向关卡房**与"下坡道"变量（`VAR_TEMP_1` 那一族）；
4. **实验室南排**（`PalletTown_ProfessorOaksLab/scripts.inc:254-283`）：没拿初始怪兽不让走；
5. **火箭队桥**的 walk-on 战斗（`Route24`/`CeruleanCity` 那一线）；
6. **22 号道路对手** walk-on（含"迟到"分支，按徽章数换台词/是否开战）；
7. **月见山 Miguel** 与**实验室对手** walk-on 战斗。

## 按旗标/变量改台词（`firered-data::story_text`）

地图资产里只有每条脚本的**第一条** `msgbox`；分支线（`goto_if_set`/`goto_if_eq` 之后的
那些）本端口之前是缺的。本轮把这类"第二条台词"抽成表：`(map 脚本标签, 条件, decomp 文本标签, 文本)`，
条件用本端口的旗标/变量表示；查表取第一条匹配。

`scripts/verify_story_text.py`（新）会**从 decomp 重新抽取**这些文本并逐字节比对：
现在 `rows checked: 24, diffs: 0`。

## 测试

新增 7 条（`game.rs` 的 tests 模块）：`vars_clear_by_lifetime_and_round_trip`、
`gym_guides_switch_lines_after_the_badge`、`flag_and_var_driven_npcs_change_their_lines`、
`var_facing_selects_the_counter_line`、`cycling_road_vars_and_both_gate_houses`、
`lab_south_row_guards_the_starter_and_starts_the_rival`、
`walk_on_story_battles_fire_from_their_tiles`。

- **917 全绿**（app 710 + data 207；开 `--features audio` 时 app 715）；
  另有 `scripts/verify_story_text.py` 24 行 0 diff；
- 三电池：内容回归 **13/13**、playthrough **m01–m05**、visual oracle **18 场景全 pass**、
  校准 3/3（`summary_flip` 仍 26px）。

**顺带修驱动器**：playthrough 的 `nav_to` 之前遇到"坐标触发器弹出的消息框"就报
`nav stuck in mode dialog`（本刀新增的实验室南排就会拦住它）。现在 `nav_to` 像玩家一样
把这种框翻完再重规划（框的内容由单元测试断言，不由走路流程断言）。

## 缺口

- 可达坐标触发器仍有大批未消费（M519 的 118 条里本刀只做了 7 类）；
- 分支台词表目前 24 行，M519 记的 57 条只覆盖一部分；
- 依然没有字节码解释器，全部手写；剧情脚本百分比只做了粗略估计。
