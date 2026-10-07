# M1088：m34_ruby —— 熔岩山路取 RUBY、CELIO 的 RAINBOW PASS（四~七岛开港）

作业单：队列里的 **Celio/DottedHole 第二段**。M1087 把华蓝洞窟的闸门结案（守卫的
身体、解锁点在一岛 PC 的 Network Machine 那场戏）之后，通往洞窟十种的第一道门是
**四~七岛的通行证**：原作里 CELIO 收下 RUBY 才开 `FLAG_SYS_SEVII_MAP_4567`，而
RUBY 在熔岩山路（Mt. Ember）的 RubyPath B5F。本片把这半条链做成新里程碑
**m34_ruby**（5 个子边界），后半（六岛 Dotted Hole 的 SAPPHIRE + 五岛仓库 + 机器
接通 → 守卫撤走）留在 m35。

## 1. 原作链

1. 一岛 → **Kindle Road** 的 (11,6)/(12,6) → **MtEmber_Exterior**；
2. Exterior (42,39) → **RubyPath 1F** → B1F →（B2F_Stairs 的岔道）→ B2F → B3F →
   B4F → **B5F** 的球：`MtEmber_RubyPath_B5F_EventScript_Ruby`（端口在
   `game.rs:81170` 一带自己实现：`setflag FLAG_GOT_RUBY` + `giveitem RUBY`）；
3. 回一岛 PC，CELIO 的那段**编译脚本**（M1074 起跑原作脚本）：`removeitem
   ITEM_RUBY` → 给 **RAINBOW PASS** → `setflag FLAG_SYS_SEVII_MAP_4567` →
   `special InitRoamer` → 场景 var 推到它自己的值（本档读到 **5**）
   （`OneIsland_PokemonCenter_1F/scripts.inc:203-260`）。

## 2. 本片落地

| 位置 | 改了什么 |
|---|---|
| `scripts/playthrough_frlg.py` | 新腿 `m34_ruby`（+5 个子边界 `m34a_harbor` … `m34e_celio`）：登记 `MILESTONES` / `SUB_BOUNDARIES` / `MILESTONE_FNS`，照 m33 的形状。路是"先回关都（真新镇→常磐→枯叶港）再坐船去一岛"——`m33_national_dex` 的档落在真新镇，港口线走的是 m30 的水手菜单；Mt. Ember 一侧逐层用 `leave_map_by_warp`/`take_door`（多层洞穴），白屏有阶梯（`[ruby] the cave pass N fainted … the road again`）。 |
| `scripts/playthrough-plan.json` | 37…48 段：`m33_national_dex → m34a_harbor → m34b_kindle → m34c_ember → m34d_ruby → m34_ruby`（5 段，按子边界切，正好都在 240 s 预算内）。 |
| 抓档 | `--from m33_national_dex --until m34_ruby --write-set`：**pass、20 战、0 白屏、1181.5 s**，6 个新档（`m34a…m34e` + `m34_ruby`）进集合，manifest 重建（status pass）。 |

## 3. 证据（`/tmp/m1088/`）

```
$ 整腿（--from m33_national_dex --until m34_ruby）
  [ruby] the hand-over done: RAINBOW_PASS x1, RUBY x0, TRI_PASS x0, var 5, money 5554
  [ok] m34 at OneIsland_PokemonCenter_1F (15,7) t=1177.1s
{"status": "pass", "reached": ["m34"], "battles": 20, "whiteouts": 0, "wall_seconds": 1177.1}

$ 新档的状态（m34_ruby.json）
RAINBOW_PASS 在包里；FLAG_SYS_SEVII_MAP_4567 SET；FLAG_GOT_RUBY SET。

$ 并行门 / 内容          见 §4
```

**顺带量到的一笔**（写进代码与这里）：Mt. Ember Exterior 的"火箭队拦路"那一行
`VAR` 在端口里读作 1（那一段**没有接线**），腿因此走的是绕过它的走法 ——
`[ember] the rockets' row crossed (the exterior var reads 1 — the port's row is unwired,
M1088)`。这是端口侧的一条**缺口**（不是本片要修的），留给以后对齐那一行时处理。

## 4. 门控（本片实测）

| 门 | 结果 |
|---|---|
| 抓档 | **pass**（见 §2/§3），6 个新档、manifest status pass |
| 并行门 | **48 段 = 34/34 里程碑 PASS**、1008 战 / 23 白屏、最慢段 **1097.5 s**（= 新腿自己的尾段：洞里爬回来 + 白屏阶梯）、`failed: []`（`/tmp/m1088/parallel/`） |
| 内容 / app / data / oracle | 本片**没动 Rust**；内容用例**没有新增**（CELIO 那一幕与 Ruby 的球都由 `game.rs` 的单测覆盖：`game.rs:51855` 与 `60064` 两处），所以这四个门沿用上一片在本树上的结果（46/46、1655/326、79 严格）—— 唯一变动的门是并行门（它算里程碑集合）。 |

## 5. 收尾

`scripts/battery.sh` 的 playthrough 估值随之上调（1800 → 2400 s：最慢段就是本片这条
腿的尾巴）。`pgrep -fl "playthrough|firered-app|content_regression|visual_oracle|battery"`
复查为空；`/tmp/m1088/` 提交后删掉。

## 6. 下一片

**m35**：四~七岛的 SAPPHIRE 半条链 —— 六岛 Dotted Hole 的 `SapphireRoom`（原作
`SixIsland_DottedHole_SapphireRoom/scripts.inc:1-60`：拾取 → 盗贼抢走 → 落下
WAREHOUSE 口令"Yes, nah, CHANSEY"）→ 五岛 `FiveIsland_RocketWarehouse`（笼子 →
`FLAG_DEFEATED_ROCKETS_IN_WAREHOUSE` → GIDEON 战 → `setflag FLAG_RECOVERED_SAPPHIRE`
（scripts.inc:59））→ 一岛 PC 的 SAPPHIRE 那一支 → 机器接通
（`special SetPostgameFlags` + `setflag FLAG_HIDE_CERULEAN_CAVE_GUARD`）→
**华蓝洞窟开**（M1087 的内容用例正好是它的另一半）。之后把早已写好的
`the_cerulean_cave` 接进 m33 的 tour（洞里十种：MAGNETON/PARASECT/MACHOKE/
PRIMEAPE/DITTO/ELECTRODE/WOBBUFFET + GRAVELER + POLIWHIRL/GYARADOS）。
