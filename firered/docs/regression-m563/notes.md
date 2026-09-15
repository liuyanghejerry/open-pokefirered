# M563 — 玩家跳台阶（ledge hop）

`docs/FIDELITY_AUDIT.md` §3.4 点名的"下一块的入口"：0x38–0x3B 四个台阶 behavior
（全国 **1042** 格 / 37 图）在端口一直是**硬墙**——玩家撞上去只响 `SE_WALL_HIT`。
这一轮按原作做成"两格跳下"，复用 M562 刚建好的 `jump_2_*` 机制。

## 一、测量（逐条行号）

- **常量**（`include/constants/metatile_behaviors.h:47-50`）：
  `MB_JUMP_EAST 0x38` / `MB_JUMP_WEST 0x39` / `MB_JUMP_NORTH 0x3A` /
  `MB_JUMP_SOUTH 0x3B`。
- **四个谓词**（`src/metatile_behavior.c:32-62`）：`MetatileBehavior_IsJumpEast`
  一族全是单值相等比较，没有附加条件。
- **方向判定**（`GetLedgeJumpDirection`，`src/event_object_movement.c:8303-8327`）：
  `ledgeBehaviorFuncs[]` 按 `DIR_SOUTH/DIR_NORTH/DIR_WEST/DIR_EAST - 1` 排；
  `index > DIR_EAST` 时 `index -= DIR_EAST`（斜向四值折回四正方向）；用来读的是
  **目标格**（`ShouldJumpLedge(x, y, direction)` 里的 `x, y` 是 `MoveCoords`
  之后的坐标——`src/field_player_avatar.c:568-576`）。不匹配返回 `DIR_NONE`。
- **碰撞顺序**（`CheckForObjectEventCollision`，`src/field_player_avatar.c:
  557-584`）：① `GetCollisionAtCoords` ② `COLLISION_ELEVATION_MISMATCH` 且能停冲浪
  → `STOP_SURFING` ③ **`ShouldJumpLedge` 命中 →
  `IncrementGameStat(GAME_STAT_JUMPED_DOWN_LEDGES)` 并返回
  `COLLISION_LEDGE_JUMP`**（`:573-576`）④ 推石 → `PUSHED_BOULDER`
  ⑤ `COLLISION_NONE` 时才查 AcroBike。
- **玩家入口**：`PlayerNotOnBikeMoving`（`:478-495`）拿到 `COLLISION_LEDGE_JUMP` 就
  `PlayerJumpLedge(direction)` 并 return（**不走**普通走路）；强制走位那一支
  （`:295-315`）同样处理。
- **动作**：`PlayerJumpLedge`（`:905-909`）= `PlaySE(SE_LEDGE)` +
  `PlayerSetAnimId(GetJump2MovementAction(direction), 8)` —— **玩家用的就是对象事件
  的 `jump_2_*`**（`MovementAction_Jump2Down_Step0` = `InitJumpRegular(…,
  JUMP_DISTANCE_FAR, JUMP_TYPE_HIGH)`，`src/event_object_movement.c:5816-5832`），
  即 M562 已实现的 **32 帧两格 + `sJumpY_High` 弧线**（`:9091-9095`、`:9050-9070`）。
  动作本身**不检查落点**（ROM 靠地图保证台阶后面可走）——端口自保：落点不可走就
  当普通碰撞（台阶照旧是墙）。
- **计数**：`GAME_STAT_JUMPED_DOWN_LEDGES = 43`
  （`include/constants/game_stat.h:47`）。
- **明确不做**（依据）：骑行/越野车版跳台阶 `src/bike.c:170-210`、
  `PlayerLedgeHoppingWheelie`（`src/field_player_avatar.c:970-974`，SE_BIKE_HOP +
  acro 动作）——本仓库没有越野车。NPC 自己不跳：原作的对象事件走同一条
  `GetCollisionAtCoords`，只有玩家这条 `PlayerNotOnBikeMoving` 会转成跳跃。

**全国格数实测**（`ledge_tiles_worldwide_match_the_audit`）：东 39 格 / 9 图、
西 41 / 8、**北 0（原作地图里一格都没有）**、南 962 / 36，合计 **1042** 格——
与 §3.4 记的数字一致；Route1 的 61 格 `0x3B` 在 `y=5` 那一行。

## 二、实现

- `ledge_jump_direction(behavior) -> Option<Direction>`：谓词表的端口版本
  （behavior 的名字就是"可以往哪边跳"）。
- `FireRedGame::ledge_hop_landing(from, dir) -> Option<(i32, i32)>`：近格必须
  是对应 behavior、远格必须在界内且不被 `Collide::is_blocked` 挡（NPC / 水 /
  elevation / 单向障碍都算）——原作把这件事交给地图数据，端口多做一步自保。
- **`is_blocked` 保持"墙"语义**（NPC、寻路、审计 BFS、调试网格照旧把台阶当墙），
  跳跃是玩家这一条路独享的查询。
- `LedgeHop { dir, from, to, land, frame }` + `start_ledge_hop` /
  `advance_ledge_hop`：
  - 起步帧 `PlaySE(SE_LEDGE)` + `ledges_hopped += 1`（原作在碰撞判定处加；
    `CheckForObjectEventCollision` 也是判定成跳的那一帧就加）并转向；
  - 之后 32 帧按 `JumpDistance::Far.arc_y` 走 `player_jump_z`（与对象事件的
    `Npc::jump_z` 同一条 `sJumpY_High`），像素用 `OverworldActor::nudge`
    插值两格（走路会拒绝台阶那一格）；
  - **落格那一帧**才 `place()` 到远格 + 翻 `walk_parity` + `on_arrive()`
    ——中途跨过的正是台阶那一格，坐标触发器 / warp / 地图边都不许响。
  - 滞空期间（含起步帧）`held = None`：按键无效，但世界照常跑（NPC、tileset
    动画、sight 都在同一帧里继续）。
  - 只有**不在自行车上**才会跳（acro 版不做）。
- **计数持久化**：`SaveState.ledges_hopped`（`#[serde(default)]`，旧档读作 0），
  `to_save`/`load_save` 各一行。
- **调试协议**：`get_state` 多一个 `ledges` 字段（`GAME_STAT_JUMPED_DOWN_LEDGES`
  的端口读数），电池用它做证据。

## 三、测试映射（app 922、data 248）

| 测试 | 断言 |
|---|---|
| `ledge_behaviors_name_their_direction` | 四个 behavior 各对一个方向、六个别的 behavior 不跳；Route1 的 `MB_JUMP_SOUTH` 恰好 61 格且含 (2,5) |
| `ledge_tiles_worldwide_match_the_audit` | 全国 39 / 41 / **0** / 962 = **1042** 格，图数 9 / 8 / 0 / 36 |
| `a_ledge_hop_crosses_two_tiles_in_thirty_two_frames` | (2,4) 往南：按下即 `SE_LEDGE` + 计数 1；滞空 `player_jump_z < 0`、`player_frame` 仍是站立帧（不迈腿）、`actor.tile()` 不落格（中途那格不算到达）；第 32 帧落到 (2,6) 且 `jump_z` 归零；再按 Up 回不去、计数不变 |
| `east_and_west_ledges_hop_their_own_way` | FuchsiaCity (27,32) →东 2 格、IcefallCave (11,11) →西 2 格；方向不匹配时 `ledge_hop_landing` 为 None、真按键只走路；非台阶的墙照旧是墙 |
| `a_ledge_with_a_blocked_landing_stays_a_wall` | MtMoon_B2F (1,13) 的南台阶落点是墙 → 不跳、不计数 |
| `the_ledge_counter_rides_the_save` | 计数进 `SaveState`；去掉该键的旧档 `#[serde(default)]` 读作 0 |
| `ledge_behaviors_name_their_direction`（北向） | `0x3A → Direction::Up` 有谓词测试；**真图里没有北向台阶**（0 格），所以北向没有可跑的行为测试——如实记在这里 |

## 四、电池（三个，全部按新代码跑）

```text
python3 scripts/content_regression.py --output /tmp/m563-content → 14/14
  （新增场景 `route1-ledge-hop`：warp 到 (2,4) → 单次按 Down + 32 帧 → 落 (2,6)、
   `ledges` = 1 → 再按 Up 20 帧原地不动、计数不变）
python3 scripts/playthrough_frlg.py --output /tmp/m563-play      → m01–m05 pass
python3 scripts/visual_oracle.py --output /tmp/m563-vo           → 19 场景（18×0px
  + summary_flip 26px 带排除带）、校准 3/3
```

三份报告抄在 `docs/regression-m563/{content,playthrough,visual}_report.json`。
落盘后再在**最终提交 `75bf968`** 上把三个电池各复跑一遍（`engine_commit` 字段就是
该提交），数字与上表逐项一致：content 14/14、playthrough m01–m05、
visual 19 场景（18×0px + `summary_flip` 26px）+ 校准 3/3（ROM 自比 0px、我方自比
0px、注入故障 64px 被抓）。

**oracle 没有补"滞空/落地"场景**：oracle 的每个场景都要 ROM 侧与端口侧同帧对比，
ROM 侧的 savestate 由 `rom_setup_states` 从新游戏开场一次性驱到（停在真新镇/大木
研究所），要在 Route1 (2,4) 这一格得到 ROM savestate，得从城镇北口走 30+ 格
（草地上还会撞野生宝可梦，ROM 侧无法战斗），并且跳的中间帧没有 savestate 就钉不
住——成本与风险都不划算，故不做（端口侧的单帧证据已由上面两条测试与
`route1-ledge-hop` 场景给出）。

## 五、驱动侧的坑（记一笔）

调试协议的输入模型是**按下/松开交替**：`debug_frame_input`（`debug_srv.rs:135-148`）
每个排队的按键占两帧（一帧按下、一帧松开），所以 `drive(["down"] * 33, frames=33)`
并**不是**按住 33 帧——它只消费掉约一半的按键，剩下的会在后面几帧里继续生效
（本轮第一次跑 `route1-ledge-hop` 就是被这个坑到：跳完之后残留的 down 把玩家又
带下去两格）。场景改成一个 `drive(["down"], frames=1)` + `step(32)` 就把"按住
方向"表达清楚了。

## 六、仍未做（如实说明）

- **骑行/越野车跳台阶**（`src/bike.c:170-210`、`PlayerLedgeHoppingWheelie`
  `field_player_avatar.c:970-974`）：本仓库没有越野车，按约定不做。
- **NPC 不跳台阶**：原作只有玩家这条路径会转成 `COLLISION_LEDGE_JUMP`；端口的
  NPC 走位也照旧把台阶当墙（与 `is_blocked` 的语义一致）。
- **北向台阶行为测不到**：原作地图数据里 `0x3A` 是 0 格（谓词与查询都在，但没有
  真图可跑）。
- **跳跃中途的格子归属**：端口按帧线性插值两格，原作是"起跳推一格、半程再推一格"
  （`sJumpInitDisplacements` / `sJumpDisplacements`）——落点与总帧数一致，中途
  `actor.tile()` 仍报起点（M562 的同样取舍）。
