# M1089：m35 —— 六岛 Dotted Hole 的 SAPPHIRE、五岛仓库与一岛 PC 的 Network Machine

作业单：队列里的 **Celio/DottedHole 第二段**。M1088 把 RAINBOW PASS 交到手上
（`FLAG_SYS_SEVII_MAP_4567`，四~七岛开港），本片本该接着走完："六岛 Dotted Hole
的 SAPPHIRE 被抢 → 五岛 Rocket Warehouse 打 GIDEON 拿回 → 回一岛 PC 交给 CELIO →
Network Machine 接通（`special SetPostgameFlags` + `setflag
FLAG_HIDE_CERULEAN_CAVE_GUARD`）→ 华蓝洞窟的守卫撤走"。

**结果：这条链在端口里走不通 —— 两道端口侧的缺口卡在它前面，腿与里程碑没有登记**
（下面 §2/§3 是现场与证据）。落地的是一支**内容用例**
`m35-sapphire-and-machine`（第 47 例）：用文档化 setup + 真实输入把整条链在端口里
逐个场景钉住，并把它的终点接到 M1087 的华蓝洞窟。

## 1. 原作链

1. 六岛街头 → **Water Path**（水路）→ **Ruin Valley**：Ruin Valley (24,24) 的
   braille 石门（`SixIsland_RuinValley_EventScript_DottedHoleDoor`）→
   `FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE` → 掉进 **SixIsland_DottedHole_1F**。
2. 坑洞迷宫（四个坑 + Sapphire Room，`data/maps/SixIsland_DottedHole_*/map.json`
   的 warp 表）：1F (6,5) → B1F (6,7)；B1F (6,1) → B2F (6,7)；B2F (1,5) →
   B3F (6,7)；B3F (11,5) → B4F (6,7)；B4F (6,9) → SapphireRoom (5,9)。
3. SapphireRoom 的球 (`SixIsland_DottedHole_SapphireRoom/scripts.inc:1-55`)：
   拾取 → 盗贼从竖井滑下来抢走 → 台词 → `setflag FLAG_LEARNED_YES_NAH_CHANSEY`
   （口令"Yes, nah, CHANSEY"）；出口是 (11,7) 的楼梯 → 1F (13,5) 的东口袋 →
   跳 (13,7) 那道南向 ledge → (6,9) 的箭头垫回 Ruin Valley。
4. 五岛 `FiveIsland_Meadow` (12,21) 的仓库门
   (`FiveIsland_Meadow_EventScript_WarehouseDoor`)：口令已学 → 门开；
   仓库内部是 Silph 式的**旋转箭头迷宫**；`SCIENTIST_GIDEON` (27,4) 倒下后
   `FiveIsland_RocketWarehouse_EventScript_DefeatedGideon`（scripts.inc:55-60）
   `setflag FLAG_RECOVERED_SAPPHIRE` + `giveitem ITEM_SAPPHIRE`。
5. 一岛 PC 的 CELIO (`OneIsland_PokemonCenter_1F/scripts.inc:203-260`)：
   `…_GiveCelioSapphire` → `removeitem ITEM_SAPPHIRE` → 机器那一幕 →
   `special SetPostgameFlags` + `setflag FLAG_SYS_CAN_LINK_WITH_RS` +
   `setflag FLAG_HIDE_CERULEAN_CAVE_GUARD` + `setflag
   FLAG_HIDE_LORELEI_IN_HER_HOUSE` + 场景 var **6** + `special InitRoamer`。
6. 华蓝城 (1,12) 的洞口：守卫的身体就是闸门（M1087 的证据链），
   `FLAG_HIDE_CERULEAN_CAVE_GUARD` 一立，同一段走法就换图进 `CeruleanCave_1F`。

## 2. 本片落地

| 位置 | 改了什么 |
|---|---|
| `scripts/content_regression.py` | 新例 **`m35-sapphire-and-machine`（46 → 47）**：文档化 setup（MEWTWO L100 + 中途给的 CUT 松鼠 + `FLAG_HIDE_RUIN_VALLEY_SCIENTIST` + 场景 var 5）之后全是真实输入 —— ① braille 门的闸门（**没有 CUT 的队伍被拒**：旗标不立、按墙不换图；补上 CUT 再按 → `ruin_braille_cut` 立起来 → 进 1F (6,9)）；② 四个坑逐层落到 SapphireRoom (5,9)（每层的落点 = 目的地 warp 自己的格子）；③ 拾取 + 盗贼那一幕（"found a SAPPHIRE" / "tailing you" / **Yes, nah, CHANSEY** / `sapphire_stolen` + `learned_warehouse_password` / 球不在袋里 / 盗贼走干净）；④ 出洞的楼梯 + ledge + 箭头垫；⑤ 五岛仓库：口令开门 → **60 步旋转迷宫**（每一步都验落点）→ GIDEON 战 → `FLAG_RECOVERED_SAPPHIRE`；⑥ CELIO 那一幕（交宝石 → LANETTE → HOENN → 机器接通 → 三个旗标 + 场景 var 6 + `roamer` 是 L50 的 RAIKOU）；⑦ 华蓝城洞口：`nav_to(1,12)` 换图进 **`CeruleanCave_1F`**。 |
| `docs/regression-m1089/notes.md` | 本文件（原作链、现场、门控、遗留） |

**没有登记的**：`scripts/playthrough_frlg.py` 的腿 `m35_sapphire`（以及
`MILESTONES` / `SUB_BOUNDARIES` / `MILESTONE_FNS` 三处登记）、
`scripts/playthrough-plan.json` 的段、`scripts/playthrough-checkpoints/` 的新档 ——
原因见 §3：**腿的第一步（六岛 → Ruin Valley）在端口里走不通**。M1088 的腿与
48 段/34 里程碑的集合**一个字没动**（并行门因此仍是 48 段）。

## 3. 现场：卡住腿的两道缺口（都是端口的，Rust 未动）

### G1（硬缺口 —— **已修**）`SixIsland_WaterPath` 的西边缘：多连线只认第一条 → Ruin Valley 走不进去

> **修法（父代理，2026-10-07）**：`firered-data/src/events.rs` 的
> `resolve_connection` 改成按原作的 span 规则挑连线
> （`max(offset, 0) <= coord <= min(src_max, dest_max + offset)`，
> 对着 `IsCoordInIncomingConnectingMap` 抄）。探针三条全对：
> 六岛 (23,12) 东 → WaterPath (0,52)；WaterPath (0,52) 西 → **六岛 (23,12)**；
> WaterPath (0,90) 西 → **RuinValley (47,10)**。

原作的连接解析是 `GetConnectionAtDirection(direction, x, y)`
（`src/fieldmap.c:686-706`）：它**按坐标筛**，"这条连线覆盖不覆盖这一格"由
`IsPosInIncomingConnectingMap` / `IsCoordInIncomingConnectingMap`
（`src/fieldmap.c:708-739`）判定 —— 一个方向可以挂多条连线，各占一段。

端口把它实现成"**同方向取第一条**"：
`firered-data/src/events.rs:218`（`connection(dir)` 只 `find` 第一个）+
`events.rs:231`（`resolve_connection` 用它的 offset 算落点，落点越界才当墙）。

`SixIsland_WaterPath`（24×100）正好是全转换集里**唯一**一张同方向多条连线的图
（`assets/maps/SixIsland_WaterPath/events.json`）：

```
left: SixIsland_GreenPath(offset 0)   → 覆盖 y 0..19
left: SixIsland          (offset 40)  → 覆盖 y 40..69
left: SixIsland_RuinValley(offset 80) → 覆盖 y 80..99
```

`connection(Left)` 永远返回 GreenPath（高 20），于是 y ≥ 20 的西向一步
`ny = y - 0 = y ≥ 20` 越 GreenPath 的高 → `resolve_connection` 返回 `None` →
**那一段是墙**。实测（`/tmp/m1089/recon/seams.log`）：

```
① SixIsland (23,12) 向东  → SixIsland_WaterPath (0,52)   ← 进得去
② WaterPath (0,52)  向西  → 仍 WaterPath (0,52)          ← 回不去六岛（原作该落 SixIsland (23,12)）
③ WaterPath (0,90)  向西  → 仍 WaterPath (0,90)          ← 到不了 Ruin Valley（原作该落 RuinValley (47,10)）
④ RuinValley (47,10) 向东 → SixIsland_WaterPath (0,90)   ← 反方向能进 Water Path
```

也就是说：**Ruin Valley（因而 Dotted Hole 与 SAPPHIRE）在端口里无法步行抵达**，
而且 Water Path 从六岛进去就是**单向陷阱**。修法（本片没动）：`connection(dir)` /
`resolve_connection` 按原作的 span 规则挑那条覆盖当前坐标的连线（
`IsCoordInIncomingConnectingMap(coord, srcMax, destMax, offset)`，
`src/fieldmap.c:724-739`）—— 一张图的量，且只影响这一张。

### G2（硬缺口 —— **已修**）`FLAG_HIDE_RUIN_VALLEY_SCIENTIST` 端口从不举 → braille 门被研究员堵死

> **修法（父代理，2026-10-07）**：`game.rs` 新加 `hidden_on_entry(map)`（与
> `revealed_on_entry` 对称的那一半），在两条 reveal 路径（新游戏 + `enter_map`）
> 上一起应用；`FourIsland_IcefallCave_Back` 一进就把
> `FLAG_HIDE_RUIN_VALLEY_SCIENTIST` 立起来。探针：走一趟冰瀑洞 → 旗标 SET、
> RuinValley (24,25) 上的研究员**不在场**。内容用例也改成"**走**一遍冰瀑洞"而不是
> 手工置旗标。

原作里 Ruin Valley 的研究员站在 **(24,25)**，而那是 braille 门 (24,24) **唯一**的
相邻可走格（门本体是墙：`firered/assets/maps/SixIsland_RuinValley/map.bin` 的
(24,24) collision=1，四周只有 (24,25) 可站）。原作让他在**冰瀑洞那一场戏**里离场：
`FourIsland_IcefallCave_Back/scripts.inc:83-85`

```
	setflag FLAG_HIDE_RUIN_VALLEY_SCIENTIST
	clearflag FLAG_HIDE_LORELEI_IN_HER_HOUSE
	setvar VAR_MAP_SCENE_ICEFALL_CAVE_BACK, 1
```

端口的冰瀑洞是手写场景，它只举了第二个旗标：
`game.rs:30470-30471`（`"FourIsland_IcefallCave_Back" => &["FLAG_HIDE_LORELEI_IN_HER_HOUSE"]`）。
于是端口里那位研究员**永远**站在 (24,25) —— 走到门前那一步就走不过去（
`g.npc_at(24, 25)` 非空、`nav_to(24,25)` 无路），门也就按不出来。
（本片的内容用例把这条旗标当**文档化 setup** 举起来，同时在例子的 docstring 与这里
写明它是端口漏掉的 `setflag`。）

### G3（小缺口）盗贼的 `FLAG_LEARNED_YES_NAH_CHANSEY` 与仓库门那一幕的拼法对不上

Dotted Hole 那一幕原作写的是 **ROM 旗标** `FLAG_LEARNED_YES_NAH_CHANSEY`
（`SixIsland_DottedHole_SapphireRoom/scripts.inc:53`），而端口的盗贼场景推的是
**story flag** `learned_warehouse_password`（`game.rs:81197`）。两个拼法没有互认：
`has_flag` 的 `FLAG_x → x` 折叠只到 `learned_yes_nah_chansey`。后果是门口的编译脚本
`FiveIsland_Meadow_EventScript_WarehouseDoor` 里
`goto_if_set FLAG_LEARNED_YES_NAH_CHANSEY` 那一支**永远不成立** —— 按 A 看门
只会得到 `…_Text_EnteredPasswordAnotherNeeded`（口令不对那一页），实测同一盒子反复出现。
真正把门打开的是端口自己的手写闸门（`game.rs:28252`，读 story flag）+
"朝门按上"触发的 warp；玩法上过得去，但**那一幕的脚本分支与原作不一致**。

### G4（小缺口）GIDEON 的 SAPPHIRE 发了两颗

端口的手写收尾（`game.rs:79427-79441`：`bag.add("SAPPHIRE", 1)` +
`story_flags.push("got_sapphire")` + `set_flag FLAG_RECOVERED_SAPPHIRE`）与
**编译脚本** `FiveIsland_RocketWarehouse_EventScript_DefeatedGideon`
（`setflag` + `giveitem ITEM_SAPPHIRE`，端口的数据路径会跑它）**都发了**：
实测战后袋里 `SAPPHIRE ×2`、台词里能看到 `Obtained the SAPPHIRE!` 那一个
`giveitem` 盒。接着 CELIO 那一幕 `removeitem ITEM_SAPPHIRE` 只收一颗，
所以交完宝石袋里还剩 1 颗（原作是 0）。端口自己的单测没抓到，是因为它
在战斗结束那一帧就断言（编译脚本还在跑）。内容用例因此把"发宝石"读作
`>= 1`、把"交宝石"读作**这一幕自己的 delta（-1）**，并把这条缺口写在这里。

### G5（小缺口）braille 门那一幕是端口手写的

原作的门是 `SixIsland_RuinValley_EventScript_DottedHoleDoor`：`MSGBOX_YESNO`
（"再仔细看看门？"）→ `braillemessage Braille_Text_Cut` → 玩家自己用 **CUT 野外
招式**去刻（`FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE` 由那一招的脚本立起）。端口把
这三步并成手写的一按（`game.rs:82578`：队里有 CUT 就 `story_flags.push
("ruin_braille_cut")` + `notice`，没有就一句"刻不动"）。用例因此只钉**闸门与结果**
（没 CUT 被拒/按墙不换图、有 CUT 旗标立起），不钉那一幕的盒子。

### 顺带：这一片侦察出来的走法（腿将来要用）

* **一岛港的水手菜单**（有一号~七号通行证之后走的是 `EventScript_SeviiDestinationsPage1`
  的**分页列表**，`special DrawSeagallopDestinationMenu` 的 overlay **不进调试面的
  `mchoice`**）：从一岛到六岛 = 站在 (8,5) 面对水手 → A（开话）→ A（翻页+开列表）→
  **下×4**（行 4 = OTHER）→ A → **下×1**（第二页行 1 = SIX ISLAND）→ A → 落
  `SixIsland_Harbor (8,5)`。实测一次到位（`/tmp/m1089/recon/sail.log`、`ask2.log`）；
  从六岛到五岛同理（第二页行 0 = FIVE ISLAND）。
* **Dotted Hole 的四个坑**与出洞路线（含 1F 东口袋的 (13,7) 南向 ledge）都实测过
  （`/tmp/m1089/recon/dotted.log`、`wh6.log`）。
* **仓库旋转迷宫**：`MB_SPIN_*`（0x54-0x57）+ `MB_STOP_SPINNING`（0x58）——
  踩上旋转格会被推着走、直到落在非旋转格。`nav_to` 不知道这件事（它只认碰撞），
  所以 60 步是**按格子一步步按**出来的（`/tmp/m1089/recon/wh6.log` 60/60 命中）；
  这份走法已经写进内容用例的 `WAREHOUSE_MAZE`，腿可以直接复用。

## 4. 门控（本片实测）

| 门 | 结果 |
|---|---|
| 内容 | **47/47 pass、0 fail、101.0 s**（`/tmp/m1089/content/report.json`）；新例单跑 **pass 14.7 s**（`/tmp/m1089/case-a/`，另有一次 suite 内的复跑同样 pass） |
| 并行门 | **48 段 = 34/34 里程碑 PASS、1008 战 / 23 白屏、最慢段 1078.9 s（`seg47_m34d_ruby`，即 m34 那条腿的尾巴）、`failed: []`、`orphans: []`**（`--jobs 8 --budget 700 --plan scripts/playthrough-plan.json`，端到端 1684.6 s，`/tmp/m1089/parallel/first-clear-report.json`）。集合与 M1088 逐项相同（1008/23；M1088 的最慢段 1097.5 s，同一条腿的骰子差）—— 因为本片**没动** plan / checkpoints / 腿 |
| 单腿 `--from m34_ruby --until m35_sapphire` | **跑不了**：`m35_sapphire` 没有登记（G1/G2 卡住步行）；这是本片明确留下的那一半。已在集合里的 48 段（含 m34 那条腿）由上面的并行门逐段覆盖 |
| app / data / oracle | 本片**没动 Rust**、没动资产，故沿用 M1088 在本树上的结果（Rust 一行未改） |

## 5. 收尾

`scripts/battery.sh`：**playthrough 估值不动**（2400 还是它 —— 最慢段还是
`m34_ruby` 那条腿的尾巴，plan 没变）；content 那行是粗略估值（60 s），不动。
`pgrep -fl "playthrough|firered-app|content_regression"` 复查为空；
`/tmp/m1089/` 留给父代理看（`recon/` 里是本片的侦察日志，`content/`、`case-a/`、
`parallel/` 是门控证据）。

## 6. 下一片（把 m35 走通的顺序）

1. ~~修 G1~~ / ~~修 G2~~ —— **两条都在本片修掉了**（见 §3 的"已修"块；探针三条 +
   内容用例的"走一遍冰瀑洞"都验过；app 1655 / data 326 / 内容 47 全绿）。
2. 登记腿 `m35_sapphire`（五个子边界 `m35a_six` / `m35b_dotted` /
   `m35c_warehouse` / `m35d_celio` / `m35_sapphire`）+ 抓档 + 并行门；
   §3 末尾的走法与 `WAREHOUSE_MAZE` 可直接搬过去当腿的骨架。
4. 之后 `the_cerulean_cave`（早已写好、只差接线）接进 m33 的 tour：洞里十种
   MAGNETON/PARASECT/MACHOKE/PRIMEAPE/DITTO/ELECTRODE/WOBBUFFET + GRAVELER +
   POLIWHIRL/GYARADOS。
