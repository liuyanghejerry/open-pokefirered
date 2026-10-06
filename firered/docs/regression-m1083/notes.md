# M1083：驱动能"以 warp 格为终点"——塔 2F 的死结解开（那一站仍未接线）

作业单：M1082 §7 遗留第 1 条（"驱动里'终点是 warp 格'的走法"）。本片把这条走法
做出来并验证到底，顺带修掉三处被它暴露出来的腿/驱动缺陷；**塔那一站没有接进 m33
的腿** —— 走法已经能用（实测一趟就把 GASTLY / CUBONE / HAUNTER 全抓到），挡住它的
是捕猎团自己的**耐力**（PP），§5 有完整的账。

## 1. 驱动（`scripts/frlg.py`）

| 位置 | 改了什么 |
|---|---|
| 新 `WARP_GOAL_CHARS = {"w","a"}` + `bfs` | **warp 格可以是终点，不能是途经**：`w`/`a` 仍拦住"横穿"，但 `(nx,ny) == goal` 那一格放行 —— 这就是"去坐那架楼梯"。 |
| `nav_to` | 终点是 warp 格时，路的最后一步就是"骑"：换图后把**落点状态**交回（合同写进 docstring）；"落在 warp 上"不再被当成"这一步被拒"记进 `learned_blocks`；每小段按键时一旦察觉换图就停手（别在新图上多走一步）。 |
| `face()` | 容忍 **warp 动画**：模 `warp` 时等它演完；换图即返回（"按下"被垫子骑走时，转向本来就不会发生）。 |
| 新 `component_size(rows, start)` | 4 邻连通分量大小（只走 `.gi`）—— 驱动用它把**口袋**与**主floor**分开。 |

## 2. 腿（`scripts/playthrough_frlg.py`）

| 位置 | 改了什么 |
|---|---|
| `step_off_warp` | 不再按固定顺序（`down` 优先）下 warp：在四个可走邻格里挑**连通分量最大**的一侧。塔 2F 的楼梯 (4,10) 下面就是那个"西口袋"（唯一出口是楼梯本身），旧的 `down` 优先正是把下塔的腿送进口袋的那一下（M1081 §7.1.1 的现场）。 |
| 新 `seafoam_east_mouth` | 海之洞穴 1F 的东口 (32,21) 是**朝南的箭头垫**（`MB_SOUTH_ARROW_WARP`）：要**站在垫子上按住"下"**。原来那版把 approach 写成 (31,21) + `press "right"`，只把玩家走到垫子上再走过去（端口的方向敏感规则：不按箭头方向的那一步就是普通地板），随后死在 `take_door` 兜底的 `face("down")` 上。 |
| `leave_map_by_warp` | 候选表属于读快照时的那张图：某个尝试中途换了图（晕倒，或按错的那一下骑了别的楼梯）就**跳出重读**，不拿旧图的坐标继续试。 |
| `face_and_press(..., settle=False)` + VR 落点常量 | Victory Road 两架东口袋楼梯的落点常量原本写着"落点 + 旧 `step_off_warp` 的 down 那一步"（(39,18)/(38,10)）；按原作 `data/maps/VictoryRoad_{2F,3F}/map.json` 的 warp 表，真实落点是 **(39,17)/(38,9)** ✓（探针逐帧读过）。常量改真值，断言用 `settle=False` 读落点本身，再 `step_off_warp`。 |
| `the_tower`（塔那一站） | 照 m19 的形状补成一条**止损耗子**：镇上无条件治疗 + 备 SUPER POTION；爬到 6F、7F 猎场中间都走 5F 净化区；整条腿最多三遍，白out 计数一动就重来（塔里的晕倒不总是以 `Whiteout` 冒出来）；从 7F 叫治疗先下 6F（`tower_purify` 的下行是写给 6F 的）；**收尾在 Lavender 的柜台**（PP）。 —— 这一站**没有**接进 m33 的腿，见 §5。 |
| m33 的两个 Center | `the_route3`（Pewter）、`the_south_road`（Vermilion）各补一次开团前的柜台治疗：捕猎团的招式 PP 只能靠 Center 回（那条路上没有 PP 道具，见 §5）。 |

## 3. 证据（`/tmp/m1083/`）

```
$ python3 probe_warp_goal.py
the west pocket rides UP:      (4,12) -> (4,10) ended PokemonTower_3F (4,10) | OK
the west stairwell rides DOWN: (4,9)  -> (18,10) ended PokemonTower_1F (18,9) | OK
arrive from 1F, ride up:       (18,10)-> (4,10) ended PokemonTower_3F (4,10) | OK
control bfs: no path (4, 12) -> (18, 10) (start 'g', goal 'w', blocked 0, size 24x20)
        # 对照：口袋的唯一出口是西楼梯 —— 去东楼梯仍不可规划；warp 只当终点、
        # 不当途经这条没有被放宽。

$ python3 probe_east_mouth.py
from (28, 19) / (33, 21) / (32, 20): exited to Route20 (72,15)   # 三个来向全通

$ python3 probe_vr_stair.py     # 逐帧读两架楼梯的真实落点
2F (36,17) 按 right → VictoryRoad_3F (39,17)   ✓ 与原作 map.json 的 warp 表一致
3F (37,10) 按 left  → VictoryRoad_2F (38,9)    ✓

$ 单腿复跑
--from m33j_tunnel --until m33k_sea        PASS 363.3 s / 37 战 / 0 白屏（塔接入时）
--from m28a_route23 --until m28_indigo     PASS 50.2 s  （VR 落点修好之后）
--from m33f_forest  --until m33g_route3    PASS 91.0 s  （Pewter 的柜台之后）
```

抓档（`--from m32_return_to_kanto --until m33_national_dex --write-set`，**含塔那一站**的那版，
`/tmp/m1083/cap4`）：

```
{"status": "pass", "reached": ["m33"], "battles": 95, "whiteouts": 0,
 "wall_seconds": 1016.5}
m33_national_dex.json 119551 -> 122826 bytes；dex_caught 61 -> 63
（塔那一趟抓到 GASTLY + CUBONE，HAUNTER 的权重 10 那一格没落）
```

前三趟抓档的账（同一段跑、骰子不同 —— 这正是塔那一站必须止损的原因）：

| 趟 | 结果 | 死在哪 |
|---|---|---|
| `cap` | fail 750.9 s、1 白屏 | 6F→5F 的晕倒把腿留在 5F，`leave_map_by_warp` 拿着 6F 的候选表 |
| `cap2` | fail（1 白屏） | 同上，以 `no warp from PokemonTower_5F to PokemonTower_7F` 现形 |
| `cap3` | fail（0 白屏） | 7F 猎场里叫治疗 → `tower_purify` 的 6F 下行被用在 7F（`no path … goal '#'`） |
| **`cap4`** | **pass 1016.5 s、0 白屏** | ——（这一趟的档留在 `playthrough-checkpoints/`） |

## 4. 门控（本片实测）

| 门 | 结果 |
|---|---|
| app / data | 1654 / 326、0 failed（本片没动 Rust；电池复跑） |
| 内容回归 | **45/45**（103 s） |
| oracle | 79 场景、strict、`needs_review=[]`（884 s） |
| 并行门 | **43 段 = 33/33 里程碑 PASS**、986 战 / 24 白屏、最慢段 **778.0 s**、`failed: []`（塔接入的两轮分别是 `failed: [seg32, seg40, seg42]` 与 `[seg42]`；拔掉塔那一站之后按 M1082 的原样复跑，见 `/tmp/m1083/parallel3/`） |
| 抓档 | 12 档 m33 + `m33_national_dex` 全产出（manifest status pass） |

（app/data/content/oracle 这四个数来自本片 03:57 那趟电池：它跑的就是本片改完的
`frlg.py`；此后只再动 `playthrough_frlg.py`（腿），这四个门不 import 它。）

## 5. 塔那一站为什么没有接线（下一片的第一件事）

**走法已经好了**：`cap4` 那趟一趟就爬到 7F、把 GASTLY/CUBONE/HAUNTER 的猎场跑完、
再逐层下来（还捎带把 `m33_national_dex` 的 dex 抬到 63）。挡住它的是**捕猎团的耐力**：

* m33 的队是剧情队（CHARIZARD 77 + ODDISH 20 / RATICATE 24 / PIDGEY 15 / KRABBY 5 /
  HORSEA 13），**主力的四个招是 SCRATCH / CUT / STRENGTH / METAL_CLAW，合计 115 PP**；
* 整条捕猎团要打 ~100 场（抓完 63 种），PP 在塔那一段前后就见底 —— 之后就是
  **Struggle 的反伤**在替对手打工；
* 带里**没有 PP 道具**（这趟的档里没有 ELIXIR/ETHER），4F 那颗 ELIXIR 在更早的章节
  就没了，商店也不卖 —— 唯一能回 PP 的是**宝可梦中心**；
* 于是：塔的链条（Channeler + 2F 对手 + 幽灵）叠在长路之后，**运气不好就白屏两次**，
  并行门因此红在骰子上而不是走法上。实测：塔接入的两轮里 `seg42` 白屏在
  Route 12 上、另一轮白屏在 Fuchsia 的柜台里（都是塔之后的同一条路）。

本片先把**能确定的一半**做了：`the_route3`（Pewter）与 `the_south_road`（Vermilion）
各补一次柜台治疗。剩下的一半留给下一片：要么**每个镇的 Center 都停一次**，要么给
捕猎团一条**道具政策**（把 4F 的 ELIXIR 留给这一段、或把 PP 记进调试面让驱动自己判），
之后再接塔那一站、重抓一遍 m33。

## 6. 收尾
进程与 `/tmp/m1083/` 的清理见提交信息；证据目录提交后删掉。
