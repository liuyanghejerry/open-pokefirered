# M523 — 道馆/世界机关的 metatile 机制（剧情脚本第五刀）

M522 notes 里点的"道馆机关"（金黄传送垫、玉虹旋转地砖、B3F 掉洞链）本轮按
**先测量再动手**做：先把 425 张图的 metatile 行为全扫一遍，看这些机制在 FRLG 里
到底在哪、有几格，再决定做哪几条。结论先写在这里，细节见 §1。

| 机制 | 全库格数 | 分布 | 本轮 |
|---|---:|---|---|
| 旋转箭头 0x54-0x57 / 停止 0x58 | 235 / 49 | 常磐道馆、火箭基地 B2F/B3F、五岛仓库 | **新接**（§2.1） |
| 下坡牵引 0xD0/0xD1 | 2041 / 66 | 17 号道路 | **新接**（§2.2） |
| 自动扶梯 0x6A/0x6B | 19 / 19 | 各宝可梦中心 1F/2F | **新接**（§2.3） |
| 方向楼梯 0x6C-0x6F | 186 | 百货/公寓/宝可梦塔/地下通路等 | **新接**（§2.3，一部分原本走不通） |
| 传送垫 0x67 | 64 | **金黄道馆 30**、希鲁夫各层 23 | 本就能用 → 补测试钉住 |
| 落穴 0x66 | 31 | 宝可梦宅邸 3F、点穴 B1F-B4F、双子岛 1F | 本就能用 → 补测试钉住 |
| **滑行砖 0x44-0x47** | **0** | **FRLG 全库没有** | 不做（见 §3.1） |

---

## 1. 测量口径

对每张图读 `attributes_primary.bin` / `attributes_secondary.bin`（4 字节/metatile，
`behavior = 低 9 位`，与 `crates/firered-data/src/maps.rs:175` 的解码一致）与
`map.bin`（每格 10 位 metatile id），逐格汇总行为分布。复现命令见 §5。

`MB_SPIN_*` 属于 **FRLG 自己的机关**：常磐道馆的箭头迷宫、火箭基地 B2F/B3F 的箭头走廊、
五岛火箭仓库的输送带，都是同一套 `ForcedMovement_Spin*`。

---

## 2. 本轮实现

### 2.1 旋转箭头（`src/field_player_avatar.c:198-217, 355-377`）

- 踩上 0x54-0x57 会被强制朝该方向走一格；**只要落点仍是箭头就继续**，落在
  0x58 `MB_STOP_SPINNING` 或普通格才停（`TryUpdatePlayerSpinDirection` 用
  `gPlayerAvatar.lastSpinTile` 记住上一次的箭头行为，`sForcedMovementFuncs`
  （`:230-250`）按行为分派 `ForcedMovement_SpinRight/Left/Up/Down`）。
- 每次强制移动播 `SE_M_RAZOR_WIND2`（`PlaySpinSound`，`:379-382`；
  `include/constants/songs.h:158` 的 153 号）。
- 本端口复用既有的 `current_push`（原本只给双子岛北向潮水用）：
  `on_arrive` 里若落点是箭头就设 `current_push = 该方向`，`current_push` 在
  方向选择处**覆盖玩家输入**，因此强制移动成立；落点是 `MB_STOP_SPINNING`
  或普通格时 `spin_direction` 返回 `None`，链自然终止。
- 每次强制移动前播 `SE_M_RAZOR_WIND2`（新增到 `firered-data/src/sfx.rs`）。

### 2.2 17 号道路的下坡牵引（`src/bike.c:56-88, 105-140`）

- 骑车（`acroBikeState`）且所在格是 0xD0/0xD1 时：
  - 没有输入 → `BIKE_TRANS_DOWNHILL`（自动向南一格）；
  - 按住上（或 B 键的"上坡"档）→ `BIKE_TRANS_UPHILL`，可以逆坡骑；
  - 步行（`MovePlayerNotOnBike`）不受影响。
- 判定函数 `MetatileBehavior_IsCyclingRoadPullDownTile(_Grass)`，
  `src/metatile_behavior.c:668-681`。
- 本端口按帧在方向选择前判定：骑车 + 所在格是 0xD0/0xD1 时
  `current_push = Some(Down)`，除非玩家正按住上键（那就交还控制）。

### 2.3 自动扶梯与方向楼梯（`src/field_control_avatar.c:812-856, 900-925, 1056-1076`）

- `IsWarpMetatileBehavior` 把 0x6A/0x6B（扶梯）与 0x6C-0x6F（方向楼梯）都算作
  "走上去就传送"的格子；`TryArrowWarp` 里扶梯走 `DoEscalatorWarp`、
  方向楼梯走 `DoStairWarp`。
- 方向楼梯**只认名字里的那对侧向**：`IsDirectionalStairWarpMetatileBehavior`
  （`:1056-1076`）在 `DIR_WEST` 放行 up-left / down-left，在 `DIR_EAST` 放行
  up-right / down-right。
- **本轮修的真问题**：本端口 `is_standing_warp` 虽然覆盖 0x60-0x6F，但
  宝可梦中心扶梯格的 `elevation = 4`、脚下方格 `= 3`，
  `IsElevationMismatchAt` 会挡住"走上去"，于是中心上下楼是坏的；
  现在在 `try_interactive_warp` 里补了"**面向**扶梯/方向楼梯并按住方向 → 传送"
  这条路径（正是原作 `TryArrowWarp` 的入口）。

---

## 3. 测量纠正的两条（M522 notes 记错的）

### 3.1 玉虹道馆"旋转地砖"——**不存在**

`CeladonCity_Gym` 全图只有四种行为：`0x00` 地面（253 格）、`0x65` 南向箭头出口（1 格）、
`0x84` 告示牌（2 格，两座雕像）、`0x9D` 窗户（4 格）。**没有任何旋转/滑行格**。
旋转型机关在 FRLG 属于常磐道馆、火箭基地与五岛仓库（见 §2.1）。
M522 notes 里"M522 之后的下一刀：玉虹旋转地砖"是凭印象写的，本轮按全库扫描作废。

### 3.2 "滑行砖"（0x44-0x47）——FRLG 全库 0 格

`MB_SLIDE_*` 是 Emerald 的 Trick House 之类用的，火红里一格都没有，
`ForcedMovement_Slide*` 因此在本作是死代码，不做。

### 3.3 落穴链的范围

"B3F 掉洞链"在 FRLG 里指 `MB_FALL_WARP`（0x66）的 31 格：宝可梦宅邸 3F（5 格）、
点穴 B1F-B4F（16 格）、双子岛 1F（2 格）等。玩家踩上去会掉到下一层
（`EventScript_DoFallWarp`：`data/scripts/hole.inc:23-32` 的落体音效+角色消失 →
`DoFallWarp`，`src/field_fadetransition.c:585-589`）。本端口走
`is_standing_warp` + 普通 warp 路径，**本来就能用**，本轮补测试钉住
（三层各一例）。原作那 60 帧的落体动画与 `SE_FALL` 没接，记在"未做"。

---

## 4. 测试映射（5 条新增）

| 测试 | 观测 | 撤销实现后 |
|---|---|---|
| `spin_arrows_push_the_player_along_the_chain` | 常磐道馆 (14,21) 向左走一格到箭头 (13,21)，松手后被继续推西到 (12,21)，再推一格停在普通地面 | FAILED |
| `spin_chain_ends_on_the_stop_tile` | (11,2) 是 `MB_STOP_SPINNING`：从西侧走上去后不再被推；其南侧 (11,3) 的箭头仍会推 | FAILED |
| `cycling_road_pulls_the_bike_downhill` | 骑车在 17 号道路静止输入仍南移（≥3 格/40 帧且 x 不变）、按住上可逆坡、步行不牵引、非坡面不牵引 | FAILED |
| `pokemon_center_escalators_ride_between_floors` | 玉虹中心 1F↔2F 扶梯（elevation 4/3 的落差）上下都能走；百货 1F (4,2) 的 0x6D 与 2F (3,2) 的 0x6F 方向楼梯各走一次 | FAILED |
| `saffron_gym_teleport_pads_pair_up` | 金黄道馆 (0,4) 的传送垫落到 (20,7)，第二块垫仍然生效，出口垫 (14,23) 回城 | FAILED |
| `fall_warps_drop_the_player_down_a_floor` | 宝可梦宅邸 3F→1F、双子岛 1F→B1F、点穴 B1F→B2F 各掉一层 | FAILED |

（后两条测的是"本来就能用"的机制——它们同样能证伪：把 `is_standing_warp` 的范围
改窄就会 FAIL。）

---

## 5. 复现命令

```bash
# 机制格统计（按 metatile 行为扫全库）
python3 - <<'PY'
import json, struct, glob, os, collections
INTEREST = {0x54:'SPIN_RIGHT',0x55:'SPIN_LEFT',0x56:'SPIN_UP',0x57:'SPIN_DOWN',
            0x58:'STOP_SPINNING',0x66:'FALL_WARP',0x67:'REGULAR_WARP',
            0x6A:'UP_ESCALATOR',0x6B:'DOWN_ESCALATOR',0x6C:'UP_RIGHT_STAIR',
            0x6D:'UP_LEFT_STAIR',0x6E:'DOWN_RIGHT_STAIR',0x6F:'DOWN_LEFT_STAIR',
            0xD0:'CYCLING_PULL_DOWN',0xD1:'CYCLING_PULL_DOWN_GRASS'}
tot = collections.Counter()
for d in sorted(glob.glob('assets/maps/*/meta.json')):
    m = os.path.basename(os.path.dirname(d)); meta = json.load(open(d))
    w, h = meta['map_width'], meta['map_height']
    load = lambda p, n: [struct.unpack_from('<I', open(p,'rb').read(), i*4)[0] for i in range(n)]
    prim = load(f'assets/maps/{m}/attributes_primary.bin', meta['primary_metatile_count'])
    sec  = load(f'assets/maps/{m}/attributes_secondary.bin', meta['secondary_metatile_count'])
    for b in (struct.unpack_from('<H', open(f'assets/maps/{m}/map.bin','rb').read(), i)[0]
              for i in range(0, w*h*2, 2)):
        mid = b & 0x3FF
        beh = (prim[mid] if mid < 640 else sec[mid-640]) & 0x1FF
        if beh in INTEREST: tot[beh] += 1
for beh, name in INTEREST.items(): print(f'0x{beh:02X} {name:24} {tot.get(beh, 0)}')
PY
```

---

## 6. 电池与数目

| | 结果 |
|---|---|
| `cargo test -p firered-app` | **728 passed / 0 failed**（723 + 5） |
| `cargo test -p firered-data` | **208 passed / 0 failed** |
| `cargo test -p firered-app --features audio` | **733 passed / 0 failed** |
| `scripts/content_regression.py --output /tmp/m523-content` | **13/13 pass** |
| `scripts/playthrough_frlg.py --output /tmp/m523-play` | **m01–m05 全到** |
| `scripts/visual_oracle.py --output /tmp/m523-vo` | **18 场景全 pass**（17 个 0px，`summary_flip` 26px = 0.0677%），校准 **3/3**；本轮只动移动/传送判定，**无漂移** |
| `scripts/verify_story_text.py` | 80 行 0 diff（本刀未动台词表） |

---

## 7. 提交列表（本刀）

| 提交 | 内容 |
|---|---|
| `cbc3a27` | 旋转箭头地砖（常磐道馆 / 火箭基地 / 五岛仓库） |
| `802b092` | 17 号道路的下坡牵引 |
| `ff165e2` | 自动扶梯/方向楼梯的面向传送 + 金黄道馆传送垫与落穴验证 |
| 最后一笔 | 文档（本文件 + FIDELITY_AUDIT 剧情行 + PROGRESS M523 小节） |

---

## 8. 仍未做

1. **落体动画**：原作掉洞有 `SE_FALL` + 角色消失 60 帧 + `FieldCB_FallWarpExit`
   （`data/scripts/hole.inc:23-32`），本端口只有即时换图。
2. **扶梯/楼梯的滑行演出**：`DoEscalatorWarp` / `DoStairWarp` 的 16 帧滑行在本端口
   是普通淡出（`WarpKind::Fade`）；楼梯的斜向滑行已有（`WarpKind::Stairs`），
   扶梯没有。
3. **箭头/传送垫的音效**：传送垫走 `DoWarp` 的 `SE_EXIT` ✓；旋转箭头已补
   `SE_M_RAZOR_WIND2` ✓；扶梯的 `SE_ESCAPE`? 未接（本端口 SFX 是逻辑账本，不出声）。
4. **陀螺式旋转动画**：`PlayerGoSpin` 是角色原地打转的特殊动画，
   本端口直接平移（视觉差异，记在表现层）。
5. 剧情线其余缺口照旧：TradeCenter 联机 2 条触发器、金银游戏中心老虎机、
   训练家粉丝俱乐部、`text_fallback` 里约 30 条第二条台词。
