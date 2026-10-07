# M1085：塔那一站的**真因**（幽灵免疫）与两个资源缺口（钱、政策密度）

作业单：M1084 §5（"把 `the_tower` 接回 `the_pallet`、重抓一遍 m33、跑并行门"）。
本片把那一站接上、重抓、跑门，**门红在同一个段上**；顺着它查下去，发现挡住塔的
既不是走法（M1083）也不是 PP（M1084），而是**主力的四个招对幽灵全部免疫**
（SCRATCH/CUT/STRENGTH/METAL_CLAW 是 NORMAL/STEEL）—— 塔的整张表
（GASTLY/CUBONE/HAUNTER）与它的香客只能在 **Struggle 的反伤**上打。本片因此把
那一站**再次摘掉**（真因写进代码注释与 §5），同时落地了两个确实被这一趟抓出来的
**资源**修复：**钱**（Safari 票台前只剩 ¥454）与**政策密度**（"只在段落开头问
一次"的 Center 够不着整条长路）。

## 1. 改了哪些

| 位置 | 改了什么 |
|---|---|
| `the_pallet`（m33 的腿） | `the_tower(g, tour, ...)` 接过一次、跑通三趟（单腿 361.4 s、0 白屏；抓档 cap3 也把它走完并抓到 GASTLY+CUBONE），但**并行门连红三趟**在同一段上（见 §2 的账）。真因是幽灵免疫（§5），那一站**摘回**、注释里写明等"会打幽灵的主力"。 |
| `the_pallet`：Fuchsia 的两处 | 原来的"进 18 号路之前无条件治疗"换成 `center_restock` 政策；**18 号路草地回来之后再加一次** —— 从 Fuchsia 到 Cinnabar（18 号路＋19/20 号水路＋海之洞穴）是整条腿最长的一段，`the_pallet` 只在两头有柜台。 |
| 新 `fuchsia_purse_top_up` | **钱**：M1085 第一次重抓在 Safari 票台前只剩 **¥454**（票要 ¥500），整条腿因此失败。原作的玩家这时会卖掉背包里的余量（这一趟带里有 **X_ATTACK x76**）。政策：只在 `money < 500` 时走一趟 Fuchsia 的柜台，按 `TOUR_SELL_ORDER`（X_ATTACK / GUARD_SPEC / X_DEFEND / X_SPEED）一次卖一小把，出门回街上；付得起时一步都不走。 |
| `safari_enter` | 票台前若钱不够就先叫那次卖（`need=600`），然后**走回它自己那间房子**再买票 —— 这一步是必须的：政策会把玩家带到街上/柜台上。 |
| `_move_pp_book()` 之外的新知识 | 卖东西要先把柜台收起来（`mode == "shop"`；M1085 第一次尝试把方向键喂给了店里）—— 照 `saffron_mart` 的收尾（dialog→A、其余 B）做，出口再加一条 `leave_map_by_warp` 兜底。 |

## 2. 证据（`/tmp/m1085/`）

```
$ probe_purse.py        # 街上的两种情形
before: 400 | X_ATTACK 76 | at (11, 16)
  [purse] sold ['X_ATTACKx8'] -> 2400
after: 2400 | X_ATTACK 68 | map FuchsiaCity (11, 15)
rich purse: trip? False | pos ('FuchsiaCity', 11, 16) -> ('FuchsiaCity', 11, 16)
        # 富的时候一步都不走 ✓

$ probe_purse3.py       # 真实形状：钱不够 + 人已经在 Safari 屋里
start: FuchsiaCity_SafariZone_Entrance (4, 6) money 400 safari 0
  [purse] sold ['X_ATTACKx8'] -> 2400
after safari_enter: SafariZone_Center (26, 29) money 1900 safari 1
        # 2400 → 1900 就是那 ¥500；票在手上、访问开着 ✓

$ 单腿复跑（塔接上之后）
--from m33j_tunnel --until m33k_sea       PASS 361.4 s / 32 战 / 0 白屏

$ 整段重抓（--write-set，cap3）
{"status": "pass", "reached": ["m33"], "battles": 109, "whiteouts": 0,
 "wall_seconds": 1063.6}
  [purse] sold ['X_ATTACKx8'] -> 2454          # 政策真的救了这一趟
m33_national_dex.json 122826 -> 135666 bytes；dex_caught 61 -> 63
（塔那一趟抓到 GASTLY + CUBONE；HAUNTER 的权重 10 那一格这一趟没落）
```

四次重抓的账（同一段跑、骰子不同）：

| 趟 | 结果 | 死在哪 |
|---|---|---|
| `cap` | fail | 无白屏 —— **钱**：票台前 ¥454 < ¥500（`the ¥500 never left the purse`） |
| `cap2` | fail | 政策接线错：卖东西时人已在 Safari 屋里，辅助只认 FuchsiaCity |
| `cap2` 的第二次现场 | fail 841.8 s、0 白屏 | `the purse top-up is Fuchsia's own errand: ('FuchsiaCity_SafariZone_Entrance', 4, 6)` —— 就是上一条的实况 |
| **`cap3`** | **pass 1063.6 s、109 战、0 白屏** | ——（这一趟的档留在 `playthrough-checkpoints/`） |

## 3. 门控（本片实测）

| 门 | 结果 |
|---|---|
| 抓档 | **pass**；12 档 m33 + `m33_national_dex`（135666 bytes、dex 63）；manifest status pass |
| 并行门 | **43 段 = 33/33 里程碑 PASS**、991 战 / 24 白屏、最慢段 **790.9 s**、`failed: []`（`/tmp/m1085/parallel2/`）—— 塔那一站接上时是 **红**（`failed: [seg42_m33k_sea]`，梯子三次尝试全晕），摘回后复跑绿 |
| app / data / 内容 / oracle | 本片**没动 Rust**、也没动 `frlg.py`（只有 `playthrough_frlg.py` 的腿），这四个门不动 —— 上一片（M1084）刚在本树上复跑过 1655/326、45/45、79 严格 |

## 4. 收尾

`pgrep -fl "playthrough|firered-app|visual_oracle|content_regression|battery"` 复查为空
（见提交信息）；证据目录 `/tmp/m1085/` 提交后删掉。

## 5. 塔那一站的真因：主力不会打幽灵（下一片的第一件事）

**证据链**（都在这三片里量过）：

1. **走法不是问题**：M1083 让 `bfs`/`nav_to` 以 warp 格为终点、`step_off_warp`
   按连通侧下楼梯，塔 2F 的"西口袋"当场解开；单腿复跑 PASS 361.4 s / 0 白屏 ✓。
2. **PP 也不是**：M1084 把 PP 读进调试面、捕猎团学会"该回就回"；单腿、抓档都
   在带塔的情况下跑通（cap3：pass 1063.6 s / 109 战 / **0 白屏**、抓到
   GASTLY+CUBONE）。
3. **挡住它的是免疫**：主力的四招是 SCRATCH（NORMAL）/ CUT（NORMAL）/
   STRENGTH（NORMAL）/ METAL_CLAW（STEEL）—— **GHOST 对这两系全部免疫**。塔的
   野怪表是 GASTLY/CUBONE/HAUNTER，香客带的也是鬼；于是"打"只剩 STRUGGLE
   （每次反伤 1/4 最大 HP）——长链上一两场就够把主力打死，5~24 级的替补随后
   崩盘，白屏落在链条中间。现场：并行门的 `seg42_m33k_sea` 连红三趟、每一趟
   的梯子都"三次尝试全晕"（`whiteouts 0 -> 1 -> 2`，`at PokemonTower_1F/5F`）。
4. **为什么抓档能过而门不能**：抓档那一趟的骰子顺（晕倒少、链短），段跑要在
   8 个并发子进程里走完整段，同样的免疫问题就现形了。

**修法（下一片挑一条，能一次解决全团与幽灵）**：

* **TM28（DIG，GROUND 打得到幽灵）**：故事腿现在把 TM19/TM03/TM28/TM34/TM39
  **当废品卖掉**（`SILPH_SELL_ORDER`/`GYM_SELL_ORDER`）—— 留一张、或在玉虹
  百货买一张回来，进塔前教给主力（`g.teach_machine("TM28", slot=0, forget=...)`
  已经能用）；或
* **从 PC 取一只水/草系的捕获物当主力**（这一趟的箱子里有 GOLDUCK/TENTACOOL/
  GEODUDE…，`pc_mons` 在状态里、驱动也有 PC 流程）；或
* 让 `hunt` 学会"挑一只打得到对手的队员上"（更大的一步，留给驱动侧）。

修完再按 M1083/M1084 的老路：接塔 → `--write-set` 重抓 → 并行门。

## 6. 队列（不变）

华蓝洞窟洞口第二条进路、CASTFORM/FORECAST、Celio/DottedHole 第二段、
红莲→枯叶的长走/FLY。
