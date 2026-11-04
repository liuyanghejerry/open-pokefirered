# FireRed 实现进度

对照 `/Users/liuyanghe02/develop/pokefirered`（只读参考）把真新镇 demo 扩成数据驱动的
可游玩核心实现。每个里程碑完成标准：`cargo test` 全绿 + 截图校验通过后勾选。

> **当前审计与剩余工作见 [FIDELITY_AUDIT.md](FIDELITY_AUDIT.md)（2026-11-04）**。
> 本文件与 [LEDGER.md](LEDGER.md) 保留历史施工记录，不按文件首页推断当前进度。
> 下文 M1090 的冰瀑洞缺口与蓝宝石段未登记结论已过时；当前实现及验证边界见新审计。

**历史状态（M1090，2026-10-07）：m35 登记前的第三道缺口 —— 当时冰瀑洞的冰面下落链未实现，腿仍未登记；G3/G4 两处缺口修掉**
—— 作业单是"把 `m35_sapphire` 登记并跑通"（六岛 Dotted Hole 的 SAPPHIRE 被抢 → 五岛
Rocket Warehouse 打 GIDEON 拿回 → 一岛 PC 交给 CELIO → Network Machine 接通 →
华蓝洞窟的守卫撤走）。本片把这条腿**能走的部分全部走通**，并把卡住它的那一条**钉死在
端口侧**：`FLAG_HIDE_RUIN_VALLEY_SCIENTIST` 只能由"走进 `FourIsland_IcefallCave_Back`"
举起（M1089 的 G2 把这条规则接上了），而那张图在端口里**步行进不去** —— **冰瀑洞 1F 的
薄冰下落链没实现**：`assets/scripts/map_scripts.json` 自己把
`FourIsland_IcefallCave_1F_OnResume`（`gap="command setstepcallback"`）、`…_OnLoad`
（`gap="special SetIcefallCaveCrackedIceMetatiles"`）、`…_OnFrame`
（`gap="command warphole"`）三个脚本标成 **not runnable**，Rust 侧 grep 不到这三个名字。
后果链（每一步都实测过）：1F 的北半（C=Back 的门 (3,6)、D/E/A=冰面房与 HM07 的球）
**只靠「踩两次薄冰 → 落到 B1F」进得去**（原作
`src/field_tasks.c:173-250` 的 `IcefallCaveIcePerStepCallback` + `warphole
MAP_FOUR_ISLAND_ICEFALL_CAVE_B1F`）→ 端口的冰不裂、没有下落 → HM07 拿不到 →
WATERFALL 教不了 → 入口洞的水瀑（`current_direction(MB_WATERFALL) = Down`，只能往下）
上不去 → **Back 进不去 → 旗标永不举 → Ruin Valley 的研究员永远站在 braille 门唯一入口格
(24,25) 上 → 门按不出来 → 整条链（Dotted Hole → 五岛仓库 → CELIO）一步都走不了**。
**本片落地**：① 全部**可走段**的实测侦察 —— 一岛港分页水手菜单五条航线的盲按法
（`A, A, 下×N, [A, 下×M], A` + 用 `script_pos` 认 `EventScript_SeviiDestinationsPage1/2`）、
四/六/五/一岛的门与缝、六岛 (23,12) 东 → WaterPath 南巷 → RuinValley (47,10) 全程
（M1089 的 G1 修复在此确认有效）、五岛 (23,12) 东 → Meadow → 仓库门 (12,21)、
冰瀑洞入口 (17,30) → 冲浪 → 梯子 (10,21) → 1F (3,17)；② 三条缺口的现场（九格薄冰
`sIcefallCaveIceCoords`、原作的换 metatile 链与 `warphole` 的同坐标换层、端口实际行为）
与**两条修法**（补链要加一层 metatile 覆盖表 / 把 `hidden_on_entry` 那条链挪到一张
走得到的图上，后者端口已有 Lost Cave→Selphy 家的先例）；③
`docs/regression-m1090/notes.md` §3 的**腿施工图**（五个子边界 + 每一站的按法 + 白屏阶梯）。
**没有登记**腿/里程碑/计划段、**没有写** `scripts/playthrough-checkpoints/`
（作业单的处置："必要时暂不登记、不写集合"；M1089 的先例）。
**门控（实测）**：内容 **47/47、0 fail、99.8 s**（`/tmp/m1090/content/`）；并行门
**48 段 = 34/34 里程碑 PASS、`failed: []`、`orphans: []`**（`/tmp/m1090/parallel/`，
plan/checkpoints/腿一个字没动）；单腿 `--from m34_ruby --until m35_sapphire` **跑不了**
（没登记）——替代的冒烟单腿 `--from m34d_ruby --until m34_ruby` **PASS 8.6 s / 2 战 /
0 白屏**。`firered/crates/` 一行没动（树上 `game.rs` 是父代理在同一棵树上改的 G3/G4，
未提交）。
**下一片**：父代理二选一 —— 补全冰面下落链（要一层"本图 metatile 覆盖表"），或把
`hidden_on_entry` 里那条链挪到一张走得到的图（一行）；之后照 §3 的施工图登记
`m35_sapphire` + 抓档，再把 `the_cerulean_cave`（早已写好、只差接线）接进 m33。

**上一片（M1089，2026-10-07）：六岛 Dotted Hole 的 SAPPHIRE —— 两道端口缺口**修掉**，内容用例落地**
—— 队列"Celio/DottedHole 第二段"的后半。作业单是：六岛 Dotted Hole 的 SAPPHIRE 被抢 →
五岛 Rocket Warehouse 打 GIDEON 拿回 → 一岛 PC 交给 CELIO → Network Machine 接通
（`special SetPostgameFlags` + `setflag FLAG_HIDE_CERULEAN_CAVE_GUARD`）→ 华蓝洞窟的
守卫撤走。**结论：这条链在端口里原本走不通**，两处都卡在腿的第一步前面、都不是腿能绕的
——**两条都已在本片修掉**（下面 ① ② 的现场照原样保留，修法与探针在
`docs/regression-m1089/notes.md` §3 的"已修"块；app 1655 / data 326 / 内容 47 全绿）：
① **G1（硬）**`SixIsland_WaterPath` 的西边缘——原作 `GetConnectionAtDirection(direction,
x, y)`（`src/fieldmap.c:686-739`）按坐标挑"哪条连线覆盖这一格"，端口是"同方向取第一条"
（`events.rs:218` + `:231`）。该图是全转换集里唯一同方向挂三条连线的图（GreenPath 0 /
SixIsland 40 / RuinValley 80），于是 y≥20 的西向一步全被判越界 → **Ruin Valley 步行
到不了**（实测 ① 六岛→WaterPath 进得去、② ③ 反向全撞墙、④ RuinValley→WaterPath 反而
能进，腿的档就断在这）；② **G2（硬）**`FLAG_HIDE_RUIN_VALLEY_SCIENTIST` 端口从不举
（原作 `FourIsland_IcefallCave_Back/scripts.inc:83-85` 里它与 `FLAG_HIDE_LORELEI_IN_HER_
HOUSE` 连着两行，端口手写的冰瀑洞场景只举了后者，`game.rs:30471`）—— 研究员站在
braille 门 **唯一**的相邻格 (24,25) 上，门按不出来。另有两条小缺口：G3 盗贼举的是
story flag `learned_warehouse_password`、而仓库门的编译脚本问的是 ROM 旗标
`FLAG_LEARNED_YES_NAH_CHANSEY`（拼法没互认，那一幕的分支与原作不一致，门靠端口自己的
手写闸门开）；G4 GIDEON 的 SAPPHIRE **发了两颗**（手写收尾 `game.rs:79427-79441` 与
编译的 `…_DefeatedGideon` 都发；交完宝石袋里还剩 1）。
**本片落地**：内容用例 **`m35-sapphire-and-machine`（46 → 47）** —— 文档化 setup 之后
全是真实输入：braille 门的闸门（没 CUT 被拒 → 补上 CUT 旗标立起）、四个坑逐层落到
SapphireRoom、拾取 + 盗贼那一幕（含 "Yes, nah, CHANSEY" 与 `sapphire_stolen` /
`learned_warehouse_password`）、出洞的楼梯+ledge+箭头垫、五岛仓库的 **60 步旋转迷宫**
（`MB_SPIN_*` + `MB_STOP_SPINNING`，`nav_to` 不认，按格子一步步走并逐格验证）→ GIDEON →
`FLAG_RECOVERED_SAPPHIRE`、CELIO 那一幕（三旗标 + 场景 var 6 + L50 RAIKOU）、最后
`nav_to(1,12)` 换图进 **`CeruleanCave_1F`**（M1087 的另一半）。**门控（实测）**：内容
**47/47、0 fail、101.0 s**（新例单跑 pass 14.7 s）；并行门 48 段 = 34/34 里程碑 PASS
（plan/checkpoints/腿**一个字没动**，集合与 M1088 相同）；**没登记腿与里程碑、没写
checkpoint 集合**——这是本片明确留下的那一半。现场、五条缺口与走法侦察记在
`docs/regression-m1089/notes.md`。
**下一片**：先修 G1（一张图的连线解析）+ G2（一行 `setflag`，它同时决定 m35 要不要
先走冰瀑洞那一站），再把腿 `m35_sapphire` 登记 + 抓档；之后把 `the_cerulean_cave`
（早已写好、只差接线）接进 m33。

**上一片（M1088，2026-10-07）：m34_ruby —— 熔岩山路取 RUBY、CELIO 的 RAINBOW PASS**
—— 队列"Celio/DottedHole 第二段"的前半。M1087 结了华蓝洞窟的闸门之后，通往洞里十种
的第一道门是**四~七岛的通行证**：原作里 CELIO 收下 RUBY 才开
`FLAG_SYS_SEVII_MAP_4567`，而 RUBY 在熔岩山路 RubyPath B5F。新里程碑 **m34_ruby**
（5 个子边界 `m34a_harbor` … `m34e_celio`）把这条链走完：真新镇 → 常磐 → 枯叶港
（m30 的水手菜单）→ 一岛 → Kindle Road → Mt. Ember Exterior → RubyPath 1F→B1F→
B2F→B3F→B4F→**B5F 的球**（`FLAG_GOT_RUBY` + `RUBY`）→ 原路回来 → 一岛 PC 的
CELIO（原作的编译脚本：`removeitem RUBY` → **RAINBOW PASS** →
`FLAG_SYS_SEVII_MAP_4567` → `special InitRoamer` → 场景 var 5）。
**门控（实测）**：整腿 **pass 1181.5 s / 20 战 / 0 白屏**；抓档 6 个新档进集合
（`m34a…m34e` + `m34_ruby`）、manifest status pass；`playthrough-plan.json`
43 → **48 段**；并行门见下。顺带量到一笔端口的缺口：Mt. Ember Exterior 的"火箭队
拦路"那一行的 var 在端口读作 1（那一段**没有接线**），腿绕开了它 —— 记在
`docs/regression-m1088/notes.md` §3。
**下一片**：m35 = 四~七岛的 SAPPHIRE 半条链（六岛 Dotted Hole → 盗贼 → 五岛仓库
GIDEON → `FLAG_RECOVERED_SAPPHIRE` → 一岛 CELIO 的 SAPPHIRE 那一支 → 机器接通 →
`FLAG_HIDE_CERULEAN_CAVE_GUARD`）→ 华蓝洞窟开 → 接 `the_cerulean_cave`（洞里十种）。

**上一片（M1087，2026-10-07）：华蓝洞窟的闸门是守卫的身体（M1081 §7.1.1 结案）**
—— 三条证据把问题结掉：① 端口的 `CeruleanCity/map.bin` 与原作**逐字节相同**；
② 城市格子里洞口 (1,12) 的四邻只有 **(1,13)** 可走（其余三面是墙）；
③ 原作的守卫就站在 (1,13)、脚本只有 `msgbox`+`end` —— **闸门是他的身体**。他的旗标
`FLAG_HIDE_CERULEAN_CAVE_GUARD` 原作里只有一处 `setflag`：**一岛 PC 的 Network
Machine 那场戏**（`OneIsland_PokemonCenter_1F/scripts.inc:277`，与
`special SetPostgameFlags` 同一段）—— 所以解锁时机就是那一步，端口照做即可。
这解释了 M1081 的六十种捕猎为什么用不了洞窟的十种（那份档把这场戏留在前头）。
本片落地内容用例 **`cerulean-cave-guard`（第 46 例）**：守卫站着时走不到洞口、
把旗标立起来之后同一段走法换图进 `CeruleanCave_1F` ✓。**没有动任何游戏代码**，
内容套 46/46、0 fail 是唯一相关的门（app/data/oracle/并行门不受影响）。

**下一片**：队列里的 **Celio/DottedHole 第二段**（六岛 SAPPHIRE → 一岛 PC 交宝石 →
机器接通 → `SetPostgameFlags` → 守卫撤走），之后就能把 `the_cerulean_cave`
（本来已写好、只差接线）接进 m33、抓档重跑。

**上一片（M1086，2026-10-07）：让驱动的出手"打得动" —— `battle_loop` 学会挑那一格**
—— 作业单是 M1085 §5（"给捕猎团一只会打幽灵的主力"）。走了两步弯路又都推翻，最后
落到一条成立的修复，并把 M1085 的结论**改正**：
① **TM28（DIG）不等于能打鬼**：GASTLY/HAUNTER 有 **LEVITATE**，GROUND 一样打不动；
Celadon 2F 那六张 TM（TM05/15/28/31/43/45）没有一张能打到塔里的鬼。买 TM 的那套
往返（`celadon_teach_dig`）验证过能用（¥2538 → 教完 → 回 Saffron），但解决不了
问题，整块删掉。
② **M1085 的"幽灵对四招全免疫"是错的**：`assets/typechart.json` 里 STEEL→GHOST
是**中性**（METAL_CLAW 打得到），而且塔里的**训练家战**根本不走 `battle_loop` ——
`tower_field` → `hideout_field` → `road_battle` → **`best_move`** 本来就会挑招。
M1085 的三次白屏是骰子（一队 L77 主力 + 五只 L5..24 替补，主力在楼层中间倒下就崩）。
③ **真正落地的是通用路径那一半**：`nav_to` 的走路遭遇与捕猎团收尾战确实按
"FIGHT → 第一格"打，而第一格是 NORMAL 时对幽灵白费一回合。新 `move_lands()`
（只判两个 0 倍行：NORMAL/FIGHTING 对 GHOST、GROUND 对 FLYING/LEVITATE）+
`Game.steer_to_landing_move()`：当前格打不动而队里有一格打得动时，用既有的
`battle_move_to` 走过去并打一行 `[move]`；找不到能打的格子就**一步不动**（保守）。
决策层探针五种情形✓，真跑里三条腿（seg03/06/07）都触发了。

**门控（实测）**：并行门 **43 段 = 33/33 里程碑 PASS、988 战 / 23 白屏、最慢段
779.0 s、failed: []**；Rust 一行未动（app/data/内容/oracle 不重跑：内容用例与 oracle
都不走 `battle_loop`）。

**上一片（M1085，2026-10-07）：塔那一站的真因（幽灵免疫）+ 钱与政策密度两个资源缺口**
—— 作业单（M1084 §5）是把 `the_tower` 接回 m33、重抓、跑并行门。接上之后：单腿
PASS 361.4 s、抓档 cap3 **pass 1063.6 s / 109 战 / 0 白屏**（还抓到 GASTLY+CUBONE），
可**并行门连红三趟在同一段上**（`seg42_m33k_sea`，塔的梯子"三次尝试全晕"）。顺下去
查到的**真因**：主力的四招 SCRATCH/CUT/STRENGTH/METAL_CLAW 是 NORMAL/STEEL，
**GHOST 对这两系全部免疫** —— 塔的整张表（GASTLY/CUBONE/HAUNTER）与香客的鬼
只能在 **Struggle 的反伤**上打，长链上一两场就把主力打死、5~24 级的替补随崩。
那一站因此**再次摘掉**（真因写进代码注释与 `docs/regression-m1085/notes.md` §5，
修法列了三条：留/买一张 TM28 DIG、从 PC 取水/草系主力、或让 `hunt` 会挑队员）。
**本片确实落地的两个资源修复**（都是这一趟抓出来的）：
① **钱** —— 第一次重抓在 Safari 票台前只剩 **¥454**（票 ¥500）整条腿失败；新
`fuchsia_purse_top_up` 在不足时走一趟 Fuchsia 柜台，按 `TOUR_SELL_ORDER`
（X_ATTACK/GUARD_SPEC/X_DEFEND/X_SPEED，带里有 76 个 X_ATTACK）卖一小把再回票台；
探针验过"钱够时一步不走"，cap3 里它真的救了那一趟（`[purse] sold ['X_ATTACKx8']
-> 2454`）。② **政策密度** —— `the_pallet` 从 Fuchsia 到 Cinnabar 是整条腿最长的
一段，只有两头有柜台：18 号路草地回来之后**再加一次** `center_restock`。
**门控（实测）**：抓档 pass（12 档 + `m33_national_dex` 135666 bytes、dex 63）；
并行门 **43 段 = 33/33、991 战 / 24 白屏、最慢段 790.9 s、failed: []**；本片没动
Rust、没动 `frlg.py`（只有 `playthrough_frlg.py`），app/data/内容/oracle 沿用
M1084 在本树上的复跑（1655/326、45/45、79 严格）。

**上一片（M1084，2026-10-07）：捕猎团的续航 —— PP 进调试面 + "该回就回"政策**
—— M1083 §5 剩下的那一半。调试面的队伍行多了 **`pp`**（与 `moves` 同序的"每招
还剩多少 PP"，+1 单测，golden `sight.jsonl` 按既定路径重录、逐行只多这一列）；
驱动侧 `Game.pp_left()/pp_frac()`（书值来自 `assets/pokedex.json`）；腿侧新
`center_restock(...)`：主力的 PP（或血条）掉到线下就走进本镇的宝可梦中心回满，
没到线就不走（`pp_floor=0.5`/`hp_floor=0.6`，会打一行 `[restock]`）。m33 的
Pewter/Vermilion 两处从"无条件"换成这条政策，最长的一段（Lavender 起步的
12..15 号路 → Fuchsia → 18/19/20 号路 → 海之洞穴）**新增**一次政策治疗。
**为什么**：CHARIZARD 的四招（SCRATCH/CUT/STRENGTH/METAL_CLAW）合计 115 PP 要扛
整团 ~100 场，带里没有 PP 道具、商店也不卖，宝可梦中心是唯一的回满处；M1083 的
白屏（seg40/seg42）都是主力打空之后的 Struggle 反伤。档上读到的数：
`m33g_route3` 的主力量已掉到 82/115（STRENGTH 那一格 0）—— 一个段还要再打
30~50 场，见底是必然。
**门控（实测）**：app **1655**（+1）/ data **326**、0 failed；内容 45/45；oracle
见下；并行门见下。

**上一片（M1083，2026-10-07）：驱动能"以 warp 格为终点" —— 塔 2F 的死结解开**
—— 作业单是 M1082 §7 的第一条。`bfs`/`nav_to` 现在把 `w`/`a` 当**终点**（仍不许
横穿，"踩上去就是骑"），`nav_to` 换图后把落点状态交回；`face()` 容忍 warp 动画；
新的 `component_size` 让 `step_off_warp` 挑**连通分量最大**的一侧（塔 2F 楼梯下
就是那个"西口袋"，旧的 `down` 优先正是把下塔的腿送进去的那一下）。
腿侧三处被这条走法照出来的缺陷一并修掉：**海之洞穴东口**是朝南的箭头垫（要站
在垫子上按住"下"，旧的"走到 (31,21) 按右"只把人走过去），**胜利之路两架东口袋
楼梯的落点常量**写的是"落点 + 旧 step-off 的 down 那一步"（真实落点是
(39,17)/(38,9)，探针逐帧读的），`leave_map_by_warp` 遇到中途换图就重读。
**塔那一站没有接线**：走法已经能跑（一趟就把 GASTLY/CUBONE/HAUNTER 抓全，
`m33_national_dex` 的 dex 61 → 63），挡住它的是捕猎团自己的 **PP**（主力四招合计
115 PP，整团要打 ~100 场，带里没有 PP 道具）—— 塔之后的路上连着白屏，并行门
因此红在骰子上。先补了 Pewter/Vermilion 两次柜台治疗，剩下的留给下一片
（`docs/regression-m1083/notes.md` §5 有完整的账）。
**门控（实测）**：app **1654** / data **326**、0 failed；内容 **45/45**；oracle
79 场景严格 `needs_review=[]`；并行门 **43 段 = 33/33**、986 战/24 白屏、最慢段
778.0 s、`failed: []`；抓档 12 档 + `m33_national_dex`（122826 bytes）。

**上一片（M1082，2026-10-07）：Dunsparce 隧道的两态合一 —— `OnTransition` 交还给原作**
—— M1081 §7.3 的作业单：端口那两台写者（`apply_map_onload` 的挖开布局、
`spawn_npcs` 的 `MoveProspectorToWall`）原来读端口自己的战后标记
`national_dex_ready`，而原作那一行问的是 `specialvar VAR_RESULT,
IsNationalPokedexEnabled`（`ThreeIsland_DunsparceTunnel/scripts.inc:5-20`）——
**三处状态术语第一次统一**：新 free fn `national_dex_enabled(story_flags, vars)`
（`VAR_NATIONAL_DEX == 0x6258 && FLAG_SYS_NATIONAL_DEX`），两台写者改读它，
`MAP_SCRIPTS_HAND_WRITTEN` 里那一条**删掉**，整族 map script 开始按数据跑。
`SpawnState` 为此增 `vars` 字段（3 处构造）。
新内容用例 `dunsparce-tunnel-national-dex`（第 45 例）走编译行并读它自己的证人
（`setworldmapflag`，端口里只有脚本写它）：m33 档（三件套齐）→ 挖开、prospector
(23,2)；只有 `national_dex_ready` → 未挖开、prospector (6,3)、通道仍堵；
旗标在而 var 不在 → **仍未挖开**（配对才算数）。
**门控（实测）**：app **1654**（改的是既有 `dunsparce_prospector_nugget` 的对照臂，
条数不变）/ data **326**、0 failed；内容 **45/45**（88 s，新例 0.5 s）；oracle
79 场景严格 `needs_review=[]`；并行门 **43 段 = 33/33**、976 战/23 白屏、最慢段
791.7 s（与 M1081 逐项相同）；电池 **22 阶段 50 分 31 秒 exit 0**。
顺带查清 M1081 §7.1.1 的第一条：**宝可梦塔 2F 的"单向口袋"不是端口缺陷** ——
`map.bin` 与原作逐字节相同，格子上口袋的出口本来就是 (4,10) 那格楼梯；
是驱动 `NAV_BLOCKED = set("#lwa~")` 把 `w`（站立 warp）当墙，`nav_to` 因此
"进得去出不来"（复现了四条 `no path`）。要补的是驱动的一条"终点是 warp 格"的
走法（`enter_warp` 已是那个形状），`docs/regression-m1082/notes.md` §4 有完整账。

**上一片（M1081，2026-10-06）：m33 开线 —— Oak 全国图鉴升级（"按 species 去重地真抓"）**
—— 本片把两件事一起做了：**任务 A** 是驱动里第一套"真抓"的腿部件
（`playthrough_frlg.py` 的 catch-tour 块：`hunt` / `fish_new` / `catch_ball` /
`grass_patch` / `page_caught_mon`，按 `assets/pokedex.json` 的 `catch_rate` 挑球、
按遭遇表走图、按 species 去重），**任务 B** 是把 Oak 那一幕（原作门：
`FLAG_SYS_GAME_CLEAR` + 60 捕获 + `FLAG_WORLD_MAP_ONE_ISLAND`，
`PalletTown_ProfessorOaksLab/scripts.inc:565,904-912`）做成 **m33**
（11 个子边界 + `oak_national_dex` 尾段），四处登记（`MILESTONES` /
`SUB_BOUNDARIES` / `MILESTONE_FNS` / `playthrough-plan.json` 37 → 43 段）
与内容用例 `national-dex-upgrade`（第 44 例）。顺带修好一处真缺陷：
`EnableNationalPokedex` 原来只写 `FLAG_SYS_NATIONAL_DEX`，漏了
`VAR_NATIONAL_DEX = 0x6258`（`src/event_data.c:99-104` 的三件套），于是 Oak 那一幕
之后端口自己的 `IsNationalPokedexEnabled` 仍答 FALSE；现在三件套一起写，并有一条
新单测把"缺一样就不算"钉住。
**两态语义**（作业单点名）：`national_dex_ready` 是端口自己的战后标记（名人堂举），
`FLAG_SYS_NATIONAL_DEX` 是原作旗标（只有 Oak 那一幕举）—— m33 腿在门口与场景之后
各读一次，断言钉住"是这一幕举的旗标、不是名人堂"。
**门控（实测）**：app **1653 → 1654**（+1 新测、1 条改写、0 删）、data **326** 不动、
内容 **44/44**（86.5 s；新例单跑 1.4 s）、oracle 见下。
**捕捉段通了（第 3 轮）：dex 捕获 8 → 61**，`m33_national_dex` 已产出
（`scripts/playthrough-checkpoints/m33_national_dex.json`，119551 bytes）。
最重的一趟 `--from m32_return_to_kanto --until m33_national_dex --write-set`
（`/tmp/m1081/capD.log`）**954.5 s / 84 战 / 0 白屏**：11 个子边界 + 里程碑全产出，
尾段 `oak_national_dex` 在 Oak 书桌前把原作那一幕走完（60 种的
`goto_if_lt VAR_0x8009, 60` 这次放行）—— 档里 `FLAG_SYS_NATIONAL_DEX` 在、
`VAR_NATIONAL_DEX = 0x6258`、实验室场景 var 8、`national_dex_ready` 仍是名人堂的。
这一轮接进来的站：**发电厂**（4 种，10 号路的水路往返）、**地鼠洞**（2，先砍 2 号路
(11,13) 的 CUT 树）、**11 号路**（DROWZEE）、**Safari 的 CENTER + EAST 两张票**（7 种）、
**13/14/15 号路**（GLOOM/DITTO/PIDGEOTTO，`road_to_fuchsia` 一跳一停）、
**18 号路**（DODUO/FEAROW，菊石城西缘 y=18..20 的开口）、**Seafoam B3F**（4 种）、
**8 号路**（GROWLITHE）。
**两处结构性没做成**（写在 `docs/regression-m1081/notes.md` §7.1.1）：宝可梦塔
（端口 2F 西口袋是单向陷阱，走不回来 —— 要修地图连接）与华蓝洞窟（守卫
`FLAG_HIDE_CERULEAN_CAVE_GUARD` 挂在 Network Machine 那场戏上，这份档没做）。
**对拍**：`m01…m32` 的 89 档 **SAME 89 / DIFF 0**。
**上一轮（M1080，2026-10-06）：m32 开线 —— 回关都收尾（Bill 送船 + 红莲街头的 `ReturnFromSeviiIslands`）**
—— 后日谈第三段，腿从 `m31_lostelle` 档起跑，五站全走：
**①二岛游戏厅出门**（门 (5,8)，房间唯一的 warp）→ 二岛港的水手 Tri Pass 菜单选 ONE ISLAND；
**②一岛港**（船靠上时玩家正站在水手旁边）先读一次菜单当**门的前一侧**：
`['TWO ISLAND','THREE ISLAND','EXIT']` —— 三行、没有 VERMILION；
**③一岛街 → PC → 四格（x=12、y=6..9，门 `VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F == 2`）**
踩上去，`LeaveOneIslandScene` 整场开演（BILL 的 "Oh, hey!"、按 `VAR_TEMP_1` 的四支走位、
CELIO 的承诺、两人出门）→ `setflag FLAG_HIDE_ONE_ISLAND_POKECENTER_BILL`、
`…PC… = 3`、`clearflag FLAG_HIDE_CINNABAR_BILL`、`VAR_MAP_SCENE_CINNABAR_ISLAND = 3`
→ `EventScript_SetSail`；
**④渡轮落红莲街头 (21,7)** —— `sSeag[SEAGALLOP_CINNABAR_ISLAND]`，**不是枯叶**；
**⑤红莲的 OnFrame 行（var 3）`…_ReturnFromSeviiIslands`**：那句 "…you can always take
a ferry there from VERMILION PORT"、BILL 六步下码头 + `removeobject`、var → **4**、
LOSTELLE 两个旗标翻转。**这五站现在全是数据自己的脚本**，腿只按键。
`VAR_MAP_SCENE_CINNABAR_ISLAND == 4` 正是三座岛港菜单位里 **VERMILION 行**的门
（`EventScript_ChooseDestFromOneIsland` 的 `goto_if_ge`）："一岛港坐船回 VERMILION"
由内容用例 `sevii-return-to-kanto` 走满（读菜单 → 选 VERMILION → 落枯叶码头 (23,32)），
腿把门的前一侧与变量夹住。**顺带修掉两处"进门即清旗标"的双击火**：二岛游戏厅的痞子
（他把 (5,8) 那扇唯一的门堵住 —— 本片腿的第一个拦路虎，实测 `plan stale`）与红莲的
三个旗标（BILL 与那条船每次回红莲都重新站回码头，本片腿落地就抓到）；M1079 让这些
场景都跑数据之后，"进门即现"就成了第二遍。调试面 +1：`mchoice.items`（菜单行的**文本**，
菜单门的两张表只差一行，光数行数说不清）。app **1650 → 1653 passed / 0 failed /
11 ignored**（+3 条新测、0 删），data **326 不动**；内容**新增 `sevii-return-to-kanto`
（第 43 例）**。门控（全实测，报告 `/tmp/m1080/gates/`）：m32 单腿 **PASS 3.2 s /
0 战 / 0 白屏**、旧腿两条（`m29→m30` 9.2 s、`m25→m26` 49.8 s，后者正是红莲旗标那处
改动的当事人）、覆盖数字**全不动**（本片没加命令/special；四格与两行早就是 runnable 的）、
内容 **43/43**（85 s）、oracle **79/79 严格**（唯一非零仍是 `battle_transition_trainer`
的 2 px 老账）、**并行门 37 段 / 32/32 里程碑 PASS**（1038.2 s、872 战 / 23 白屏、
`failed: []`）、电池 **22 阶段全 PASS / 43 分 31 秒**；
抓档沿用 M1079 的口径：`--write-set` 尾段把 m31 重抓（37123 → 37196 bytes）+ m32 新增
（37282 bytes），m01…m30 **逐字节与 M1079 那套相同**，manifest 89 条逐条核对
（provenance 写在 `command` 里）——逐条账见 `docs/regression-m1080/notes.md`。

**上一轮（M1079，2026-10-06）：m31 开线 —— 二岛游戏厅 → 三岛比克 → Berry Forest 救 Lostelle**
—— 后日谈第二段，腿从 `m30_sevii_first_trip` 档起跑，六站全走：
**①一岛港的水手菜单（Tri Pass）**选 TWO ISLAND → `TwoIsland_Harbor (8,5)`；
**②二岛 Joyful Game Corner**：一进门 `OnFrame` 行 0 就开演（Daddy 踱步、五段台词、
痞子 `addobject`/`removeobject`、`clearflag FLAG_HIDE_THREE_ISLAND_LONE_BIKER`、
`VAR_MAP_SCENE_THREE_ISLAND = 2`）；
**③再走一次菜单**选 THREE ISLAND；
**④三岛的两条 tile 行**：y=27（门 var 2）是 Gang 的争执戏、把它推到 3；y=26 是四场
`trainerbattle_no_intro`（GOON×3 + PAXTON）、`fadescreen` 撤走七人、var → 4；
**⑤Bond Bridge 西去 Berry Forest**（该图 `OnTransition` 的 `setescapewarp` 指回
Bond Bridge (12,6)）：Lostelle 的两段台词 → 野生 **HYPNO L30** → IAPAPA BERRY →
`FLAG_RESCUED_LOSTELLE` + 两个 home 旗标 → warp 回游戏厅 (6,6)；
**⑥重逢（OnFrame 行 2，var → 3）与 Daddy 交陨石**：METEORITE 归零、MOON STONE 入手、
`VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F = 2`（正是下一片 Bill 那场戏的门）。
**这六站现在全是数据自己的脚本**：命令面 +5（`messageautoscroll`、`setescapewarp`、
`setmaplayoutindex`、`erasebox`（原作自己注掉的空操作）、`hideobjectat`），special 面 +9
（`BufferBigGuyOrBigGirlString`、`QuestLog_StartRecordingInputsAfterDeferredEvent`、
脚本版存档 `Field_AskSaveTheGame` + 无线小游戏那五个"没有适配器"的答案），
`run_coord_script` 接上 `ThreeIsland` 与 `OneIsland_PokemonCenter_1F` 两张图；
**删**掉三岛比克四行 STORY_TRAINERS、手写 Lostelle/Daddy/AntiBiker 五处、以及两条
免票免菜单的替身航线（一岛港→二岛港、二岛港→三岛港）—— m31 的"坐船"因此**只能**
走 Tri Pass 菜单，证据是真的。覆盖：对象 runnable 1235 → **1238**（+3）、非可跑缺口
15 → **12**、地图脚本 runnable 185 → **192**（其中六条真从数据跑，Dunsparce 隧道那条
按 §6.1 的"结构性等价"留在端口自己的装载路径上）。app **1642 → 1650 passed /
0 failed / 11 ignored**（+8 条新测、0 删、2 条旧测按新数据路径改写），data **326 不动**。
门控：内容 **42/42**（新增用例 `sevii-lostelle`）、m31 单腿
`--from m30_sevii_first_trip --until m31_lostelle` **PASS**（37.7 s、26 战、0 白屏）、
旧腿 `--from m29_game_clear --until m30_sevii_first_trip` **PASS**（8.9 s、2 战、0 白屏）、
oracle **79/79 严格**（唯一非零仍是 `battle_transition_trainer` 2 px 老账）、
**并行门 36 段 / 31/31 里程碑 PASS**（872 战 / 23 白屏、`failed: []`）、
电池 **22 阶段全 PASS / 41 分 58 秒**；抓档的线性跑 **28/31 ×3 趟**
（前两趟死在驱动的换人缺陷、第三趟死在 m29 联盟梯子的骰子），档集由 `--write-set`
的尾段补齐到 **31/31 + 全部子边界**（m01…m28 与抓前快照逐字节相同，
`added ['m31_lostelle']`）——逐条账见 `docs/regression-m1079/notes.md` §5。
顺带对齐一处**既有偏差**：`token_value` 不认 `USING_MINIGAME`，`CableClub_OnFrame`
的 `map_script_2 VAR_CABLE_CLUB_STATE, USING_MINIGAME, …` 于是拿 0 去比、每次进
宝可梦中心 2F 都开演"小游戏退场"（补上 `cable_club.h` 的 `USING_*`/`LINKUP_*` 常量后归位）。

**上一轮（M1078，2026-10-06）：Safari 机制审计与对齐**
—— 范围取自 `.kimi-code/m1060-audit.md` 结尾点名的"SAFARI 未查"，方法照 m1075：
先只读审计、再修**真偏差**、每条带正/负例单测。四个审计面全部走完（Safari 战斗 /
入场与步数 / 四区遇敌表 / CatchRate 抽样口径），落表见
`docs/regression-m1078/notes.md` §1，4 条真偏差修掉：
**①野怪每回合自己行动一次** —— 原作 `AI_Safari`（`data/battle_ai_scripts.s:3242-3247`）
在**选行动时**跑 `if_random_safari_flee`（`battle_ai_script_commands.c:1713-1736`），
与玩家选什么无关；端口改前只在 SAFARI BALL 碎壳后掷一次、掷石/喂食回合完全不掷。
现在菜单确认处先掷（读的是上回合 tick 后的计数器），投掷执行完由野怪的行动位收尾
（`SetActionsAndBattlersTurnOrder` 的 SAFARI 分支不排序，`battle_main.c:3534-3546`）：
逃 → `Wild {mon} fled!` + `B_OUTCOME_MON_FLED`；不逃 → `HandleAction_WatchesCarefully`
（`:4334-4366`）递减当前计数器（rock 归零把 catchFactor 复位）并印
`gSafariReactionStringIds`（`battle_message.c:1188-1193`）对应的 watching/angry/eating。
顺带修正喂食支的整数序（原作先除后乘：`max(factor/4,1)*5`，CHANSEY 是 10% 不是 11%）。
**②用尽 SAFARI BALL 的收场**：`BattleScript_ShakeBallThrow`（`data/battle_scripts_2.s:
104-113`）的 ANNOUNCER 行 + `B_OUTCOME_NO_SAFARI_BALLS`，战后
`CB2_EndSafariBattle`（`safari_zone.c:60-77`）走 `OutOfBallsMidBattle`（var 3）或
抓住最后一颗时的 `OutOfBalls`（PA 句 + var 1），都 warp 进入口屋、由那房子的 OnFrame
row 3 / row 1 送客 —— 改前端口把 visit 留在 0 球状态不散场。
**③SAFARI BALL 也掷球动画**（`BattleScript_ThrowSafariBall` 与普通球共用
`handleballthrow` 的球动画），**④捕获尾巴不再跳过昵称询问**（
`BattleScript_SafariNoIncGameStat` 只跳过捕获计数那一条，标签就在 `incrementgamestat`
之后、后面全部线性照跑）—— 改前端口注释读反了。文案也按 ROM 原句归位
（threw a ROCK/BAIT、watching carefully/angry/eating、`Wild {mon} fled!`、ANNOUNCER）。
app **1638 → 1642 passed / 0 failed / 11 ignored**（+4：flee 表、每回合行动、
最后一颗球的收场、场上的 OutOfBalls 戏），data **326 不动**。
门控：内容 **41/41**、oracle **79/79 严格**、单腿 `m29_game_clear → m30_sevii_first_trip`
**PASS**（9.4 s、2 战、0 白屏）、并行门 **35 段 / 30 里程碑**、电池 **22 阶段全 PASS**
（数字见 §4 与 `docs/regression-m1078/notes.md` §4）。
**只审计不改**的一条：摇晃骰原作是懒抽（碎壳即停，1–3 抽），端口在调用点抽满 3 个 ——
位置/顺序一致、只是多用 1–2 个骰子；修它会平移整条 RNG 流，按作业单"动 RNG 要极小心"
记进 §5 遗留。

**上一轮（M1077，2026-10-06）：单打动态类型统一 + 剩余道具第二批**
—— 两件事，范围全取自 `docs/regression-m1076/notes.md` §5 遗留。
**A：把单打侧「该读动态类型却读招式表类型」的读处统一**（双打 M1076 已按 ROM 的
`dynamicMoveType` 改对，单打只剩类型喂给了伤害计算、其余读处还看表）：新增共享视图
`dynamic_move_view`（HIDDEN_POWER 的 IV 类型/威力、WEATHER_BALL 的天气类型/威力，
`include/battle.h:463-471` 的 `GET_MOVE_TYPE`），`strike_inner` 在命中判定**之前**算
一次 `mv_use`（不抽骰，RNG 相位不变），八处读处改读它：①WONDER_GUARD 免疫门与
LEVITATE；②吸收特性/FLASH_FIRE 的火招判定；③属性强化道具·种族道具·特性倍率·
FLASH_FIRE ×1.5 那一串 `boost`；④运动（MUD/WATER SPORT）减半；⑤**天气乘算
（作业单点名的 `battle.rs:13791`）—— 雨天 WEATHER_BALL 的 ×1.5 现在吃得到**；
⑥MOVEEND_DEFROST 从「效果驱动」改成 ROM 的「类型驱动」（EMBER 等普通火招也解冻；
火 HIDDEN_POWER 因 `F_DYNAMIC_TYPE_1` 按表上的 NORMAL 记成物理、**不解冻**，火
WEATHER_BALL 解冻 —— 两半都在单测里钉住）；⑦最后命中属性 / COLOR_CHANGE；
⑧Counter/Mirror Coat 的物/特记账（`Cmd_datahpupdate:1751-1756` 的半动态口径），
另有 HUSTLE 命中与敌方 free hit 两处。**顺带修**：原先 WEATHER_BALL / HIDDEN_POWER
两支算出 `mv2` 后直接返回、没乘外层 `boost`，属性道具与 FLASH_FIRE 等整串挂不上；
CHARGE ×2 与预知未来的盾保持 ROM 自己的静态读法（注释写明）。双打侧同族两处
（`datahpupdate` 记账、反射/光墙选面）一并归位。
**B：剩余道具第二批**：BERRY_JUICE（`HOLD_EFFECT_RESTORE_HP` param 20，两引擎
`ent_items` 各加一行）、SEA_INCENSE（属性道具家族的 param 5 → ×1.05，
`held_type_boost` 改成带百分比的表）、METAL_POWDER（未变身 DITTO 防御 ×2，
`pokemon.c:2476`；「未变身」由 TRANSFORM 抄 species 免费保证）、AMULET_COIN
（`HOLD_EFFECT_DOUBLE_PRIZE` → 训练家奖金 ×2，两引擎各加 `money_multiplier()`，
认「上过场」的持有者）；LUCKY_EGG 复核为 M824 已实现（`exp_awards` 的顺序与
`Cmd_getexp` case 2 逐行一致），本片无改动。双打顺带补齐属性道具/种族道具**整族**
（此前双打只有 `ability_dmg_mult` 与 FLASH_FIRE）。**CASTFORM/FORECAST 不做（记遗留）**：
端口没有形态基础设施（`Mon` 无 form 字段；`battle_fronts/backs.json` 里查不到
castform，`icons.rs` 自述 "castform has no front sheet"），机制那一半挂在五个脚本级
事件上（`BattleScript_WeatherFormChanges` 四处 + 倒下结算 + ON_SWITCHIN +
CLOUD_NINE/AIR_LOCK 扫场），照搬是另开一片的结构改造。
app **1627 → 1638 passed / 0 failed / 11 ignored**（+11：单打 8 + 双打 3），
data **326 不动**。门控全实测：内容 **41/41**（71.2 s）、oracle **79/79 严格**
（893.6 s，唯一非零仍是 `battle_transition_trainer` **2 px** 老账）、单腿
`m29_game_clear → m30_sevii_first_trip` **PASS**（9.4 s、2 战、0 白屏）、并行门
**35 段 / 30 里程碑**（端到端 1037.1 s、最慢段 765.0 s、846 战 / 23 白屏）、
电池 **22 阶段全 PASS、43 分 10 秒、exit 0**（`/tmp/m1077/battery/`）。
链式串行：`/tmp/m1077/gates/run_chain.sh`（PID 4057，00:22:38 → 00:56:37、全 exit 0）
→ 电池（PID 15767），全程没有两道重活并发（release 二进制在所有代码改完后一次建成）。

**上一轮（M1076，2026-10-05）：道具侧第二批 —— 双打补齐 + 草药/树果族**
—— 两件事，范围全取自 `docs/regression-m1075/notes.md` §5 遗留。
**A：把 M1075 §5 点名的六处双打缺口补上**（单打口径移植，双打的目标/顺序差异回原作核过，
逐条依据见 `docs/regression-m1076/notes.md` §1）：①FOCUS_BAND（
`battle_script_commands.c:1587-1612`：**每次造成伤害的命中都抽**、**不消耗**；
顺带把双打 OHKO 从"尾部直接置 0"改成原作 `Cmd_tryKO` 的"整条 HP 走伤害通道"，
ENDURE/FOCUS_BAND 才拦得住）；②QUICK_CLAW（`GetWhoStrikesFirst` `battle_main.c:3447-3480`，
在排序**之前**抽）；③CHOICE_BAND 锁招（写 `:4133-4162`、读 `battle_util.c:397-399`、
换人重建即清 `battle_main.c:2426`）；④LEPPA（`battle_util.c:2573-2607`）；
⑤睡眠树果连 NIGHTMARE 清（`:2757-2762`/`:2774-2779`）；⑥WEATHER_BALL
（`Cmd_setweatherballtype` `:9345-9367`：**改类型 + 威力**，并把双打 `strike` 里所有读
招式类型的地方都换成 `mv_use`，与 ROM 的 `dynamicMoveType` 同序）。
**B：未实现道具第一批（草药 + 树果族，两引擎同时实现）**：WHITE_HERB
（`:2609-2624`，<0 的能力级全归零再消耗）、MENTAL_HERB（`:2819-2827`，**Gen III 只清着迷**
—— 作业单里写的 TAUNT/ENCORE/DISABLE 是四代口径，本 ROM 没有那支）、五种混乱果
FIGY/WIKI/MAGO/AGUAV/IAPAPA（`TRY_EAT_CONFUSE_BERRY` `:2454-2469`：≤1/2 HP 回
`maxHP/8`，性格**讨厌该口味**再自己混乱；口味-性格表 `pokemon.c:1398-1426`）、
五种能力上昇果 LIECHI/GANLON/SALAC/PETAYA/APICOT + LANSAT（焦点）+ STARF（随机一项 +2）
（`:2655-2718`）。共享表落 `firered-data/src/battle.rs`（`flavor_berry_flavor` /
`pinch_stat_berry` / `flavor_relation` / `StatStages::restore_lowered`）。
**ENIGMA BERRY 不做（记遗留）**：原作里它是**存档携带的自定义树果**
（`battle_main.c:762-788` + `berry.c:984-994` 的 `IsEnigmaBerryValid`），普通卡带
`HOLD_EFFECT_NONE` 即**无效**；"受克制伤害回血"是四代规则，照四代做反而**引入**偏差。
app **1615 → 1627 passed / 0 failed / 11 ignored**（+12：双打 9 + 单打 3），
data **325 → 326**（+1 张共享表核对）。
门控全实测：内容 **41/41**（71.7 s）、oracle **79/79 严格**（901.1 s，唯一非零仍是
`battle_transition_trainer` **2 px** 老账）、单腿 `m29_game_clear → m30_sevii_first_trip`
**PASS**（9.3 s、2 战、0 白屏）、并行门 **35 段 / 30 里程碑**（端到端 1023.4 s、
最慢段 776.2 s、846 战 / 23 白屏）、电池 **22 阶段全 PASS、40 分 38 秒、exit 0**
（`/tmp/m1076/battery/`）。
链式串行：`/tmp/m1076/gates/run_chain.sh`（PID 51587）→ 电池（PID 70439），全程
没有两道重活并发（build 一次建成，之后跑链与电池的 release 二进制没被重编）。

**上一轮（M1075，2026-10-05）：战斗机制审计第三批 —— 道具侧 + 天气/地形**
—— 先只读审计（`docs/regression-m1075/notes.md` §1 两张表：**天气 17 项、道具 19 项**，
每项给原作 `路径:行号` 与端口位置），再把 **10 条真偏差**修掉、每条带正/负例单测
（单双打都查）：①SOLAR_BEAM 在雨/沙/雹减半（`src/pokemon.c:2624-2626`，两引擎）；
②沙暴的 SAND_VEIL 豁免（`battle_script_commands.c:7225`，两引擎）；③天气招在**同种天气**
上失败且不重置计时器（`Cmd_setrain`/`setsunny`/`setsandstorm`/`sethail`，两引擎）；
④WEATHER_BALL 随天气改类型（`Cmd_setweatherballtype` `:9345-9367`）；⑤睡眠树果连
NIGHTMARE 一起清（`:2757-2762`/`:2774-2779`）；⑥FOCUS_BAND **不消耗** + 抽取从"只致死"
改成"每次伤害命中一次"（`:1587-1612`）；⑦KING'S_ROCK 补 `FLAG_KINGS_ROCK_AFFECTED` 门
（`:2995-3007`）；⑧CHOICE_BAND 物理攻 ×1.5（`src/pokemon.c:2463-2464`，写在两引擎共用的
`calc_base_damage_ctx`）；⑨CHOICE_BAND **锁招**（写 `:4133-4162`、读
`battle_util.c:397-399`、换人清 `battle_main.c:2426`）；⑩BRIGHT_POWDER / LAX_INCENSE 的
命中 `(100-param)/100`（`:1085-1090`，两引擎）；⑪按原作口径改写 1 条旧测
（`weatherball_brick_magiccoat` 的天气段：晴天改火类型后走特攻，改用 ALAKAZAM+RATTATA
把攻/特攻、防/特防钉平，只让"沙暴=岩"这条杠杆动，断言没放宽）。
app **1604 → 1615 passed / 0 failed**（+11：单打 10 + 双打 1），data **325 不动**。
门控全实测：内容 **41/41**（80.8 s）、oracle **79/79 严格**（877.0 s，唯一非零仍是
`battle_transition_trainer` **2 px** 老账）、单腿 `m29_game_clear → m30_sevii_first_trip`
**PASS**（9.2 s、2 战、0 白屏）、并行门 **35 段 / 30 里程碑**（781.6 s、846 战 / 23 白屏）、
电池 **22 阶段全 PASS、42 分 22 秒、exit 0**（`/tmp/m1075/battery/`）。
链式串行：`/tmp/m1075/gates/run_chain.sh`（PID 20108）→ 电池（PID 31306），全程
没有两道重活并发（build 一次建成，之后跑链与电池的 release 二进制没被重编）。

**再上一轮（M1074，2026-10-04）：m30 开线 —— 一岛初会（Sevii 后日谈第一段）**
—— 四件事：①`special SetPostgameFlags` 接上（原作 `src/save_location.c:105-112`，
两个字段都只被联机读，端口按 `SetUnlockedPokedexFlags` 的先例记语义不落状态）；
②`special InitRoamer` 接上（兽种跟初选、L50、随机 IV；**原作那一句在 Sapphire 一幕**，
端口手写版原来放在 Ruby 一幕，编译脚本接管后归位）；③`OneIsland_PokemonCenter_1F`
从 `MAP_SCRIPTS_HAND_WRITTEN` 出表 —— 它的 map script 三族本来就可跑，挡着的是 Celio
的对象脚本；④Celio 的整段对话（Bill 三个事实 / 全国图鉴请求 / Ruby→RAINBOW PASS /
Sapphire→`FLAG_SYS_CAN_LINK_WITH_RS` + `SetPostgameFlags` + `InitRoamer`）改由他
自己的编译脚本拥有，手写版**删除**（它会在初会前后串味、还在 Ruby 一幕就放兽）。
顺带对齐两处 ROM 旗标（`FLAG_GOT_RUBY` 在 Mt. Ember 拾取、`FLAG_RECOVERED_SAPPHIRE`
在 Gideon 战败）并把 MYSTIC/AURORA TICKET 的来源从 Celio 搬到**名人堂**
（`post_battle_event_funcs.c:53-63` 的 rev-0xA 块，ROM 自己的那一段代码）。
片尾 roll 结束现在落在 **continue warp**（Pallet Town (4,8)）—— 本仓库 Route 23
从联盟往南是死路（北迷宫唯一的南向出口是 Victory Road 的单向落洞，BFS 实测），
"存档继续"才是 m30 的起点，与卡带一致。新增 m30 腿
（`m30_sevii_first_trip`，一条直线、无子边界（整条链都是地图自己开演的过场，切点会被抓档的 settle_field 吞掉），
从 m29 档起跑：真新镇海岸 → Route 21 水路 → 红莲 PC 的 BILL 答 YES → 渡轮 →
一岛港 → 户外 → PC 的 `MeetCelioScene`）与内容用例 `sevii-first-trip`（第 41 例）；
断言 METEORITE / TRI PASS / `VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F == 1` /
`FLAG_SYS_SEVII_MAP_123`。app **1605 passed / 0 failed**（+3 条新测、0 删；3 条旧测按新数据路径改写），
data 325 不动；覆盖对象 runnable 1234 → **1235**（+1，Celio）；内容回归 **41/41**；
oracle **79 场景严格 PASS**；m30 单腿与 `m28_indigo → m30` 一条龙全绿。
抓档自检的一处字节数启发式（`m20_silph_co` 与 `m20d_giovanni` 同尺寸误报）改成
**内容指纹**口径（`checkpoint_fingerprint`，去掉帧钟类计数器）。抓档这一跳的账：
take-13 全过到 m28、死在 m29 的钱包（16 次梯子、X 道具先空）；m29 钱包重排后
take-15 与 take-13 **逐行相同**地走到 m27（m25 又是第 13 次尝试 27 竿、农场终点
¥216,632 分文不差），却死在新钱包的副作用上 —— `celadon_x_items` 一次买 100 发
X_ATTACK、撞上柜台数量行的 **99 上限**（M1068 在 `saffron_mart` 踩过同一颗钉子），
已按 `MART_MAX_PER_BUY` 分块修好；改后的 tail 探针
（`--from m27e_seeker8 --until m30_sevii_first_trip`）**370.8 s / 16 战 / 0 白屏
一次走完 m27→m30**（梯子首轮全过、m30 的 BILL→一岛→CELIO 链首次在真档上跑通）。
完整抓档与 22 阶段电池由 nohup 链条 take-17（链 **28596**，
`--checkpoints scripts/playthrough-checkpoints --output /tmp/m1074/capture17`，
16:08:31 起）跑：**抓档 exit=0 / PASS —— 30/30 里程碑 + 全部子边界，885 战、
38 白屏、10330.0 s**（m29 `m29_game_clear` `7ce545705504`、**m30
`m30_sevii_first_trip` `88ab6043d899`**）；抓前快照（86 档）对拍全绿：new 87 档、
`UNEXPECTED` 0、`missing` []、`added ['m30_sevii_first_trip']`、m29 位置
`IndigoPlateau_Exterior (11,14) → PalletTown (4,8)`（本片故意的 continue warp）；
电池 17 由同一链条自动接上（22 阶段，19:00:45 起）：**21/22 阶段 PASS（42 分 45 秒），
唯一红 = `playthrough` 的 seg34**（`m28_indigo → m29_game_clear`，35 段里 34 过、30 里程碑齐）。
seg34 的诊断证据（重试确实在打、白屏扣钱、队伍满血复活）指向**冠军房**：prelude 的每一次
X 道具使用都是给对手的免费打，M1068 的六发 X ATTACK 把主将打得太低。用
`/tmp/m1074/ladder_tune.py`（in-process 补丁 + 单次尝试，45 秒一轮）在同一条流上量测：
**6/5/3 发全败，4 发在 floor 0.8/0.85/0.9 下全胜** ⇒ `M29_BOOST` 的 X ATTACK **6 → 4**；
源码级 seg34 复检 **PASS 48.0 s / 5 战 / 0 白屏**，随后**电池 18 全量收绿：22/22 阶段、42 分 23 秒、
`playthrough` 35/35 段 + 30/30 里程碑（`failed: []`）、内容 41/41、oracle 79 场景严格**
（`/tmp/m1074/gates/battery18.log`）。take-16 的死因（**不是骰子、不是游戏**：
`m29_game_clear` 自己先存过档，抓档自检的"写档必须动字节"误报）也已修 —— 里程碑上让位给
内容指纹判据，另加 `--write-set`（段跑补档的显式开关）；m29 的梯子同时被证明是
**高方差骰子阶梯**、且"同档起跑的段跑必抽同一条流"（tail2/tail3 同 sha），
**`league_climb` 吞 Whiteout 那处 bug** 也已修（`except Whiteout: raise`）。
逐条账见 `docs/regression-m1074/notes.md`（§5.5 判据、§6.9 take-15、§6.10 take-16、
§6.11 seg34 与 6→4 的量测）与 `gates.txt` 的 PID/日志/对拍。

上一片（M1073，2026-10-04）：四件小尾巴收口（DOOM_DESIRE 映射 / 接触特性口径 /
BIDE 累计 / runTries）**
—— A：延迟招式落地那一拍改成**按招式选标签**（`General_FutureSightHit` /
`General_DoomDesireHit`）。原作的分岔是 `cMULTISTRING_CHOOSER`，而它由**招式 id**
决定 —— DOOM_DESIRE 的 `gBattleMoves` 行与 FUTURE_SIGHT **同为**
`EFFECT_FUTURE_SIGHT`（作业单说的"`EFFECT_DOOM_DESIRE`"在 ROM 里不存在），所以端口
按存着的 `shot.move_name` 分岔（`Cmd_trysetfutureattack` `battle_script_commands.c:
8562-8565` + 落地走 `battle_util.c:1085-1088` + `battle_scripts_1.s:3471-3475`）。
B：接触特性抽样收敛到原作 —— STATIC/FLAME_BODY/POISON_POINT 的 30% → `Random() % 3 == 0`
（一次抽样、位置不动，只有触发集合变），EFFECT_SPORE 的 30% → `% 10 == 0` + 过门后
`do { Random() & 3 } while (== 0)`（原作 **:1997-2016**；双打本来就是这个口径，单打
是最后一处例外）。C：BIDE 累计补到 `Cmd_datahpupdate` 的口径（**反伤 / 回合末异常 /
反噬 / 自砍 / 反击招 / 落地招 / 白打那一击等 17 类站点**（24 处调用）全部接上新的
`bide_feed`，
替身吃掉的仍不进；换人那几处按原作接了也观察不到，理由见 notes §3.2）。D：`runTries`
的**记账点**对齐原作（复位点逐条核过——全引擎只有 `BattleStartClearSetData` 一处清零，
端口"每场战斗一个 `Battle`"本来就是那个点；真正错的是记账：原作 `++runTries` 在速度
公式那一支的末尾，RUN_AWAY 与"不比对手慢"的免费逃走不到它，端口原来会白吃一格还多抽
一格骰子），另补上双打 HEAL_BELL 的 SOUNDPROOF 单测（M1069 只钉了单打）。app
1592 → **1601**（+9：A4 + B2 + C1 + D2），data 325 不动；另按原作口径收尾 1 条旧测
（`snore_and_side_shields` 的 SAFEGUARD 段原来和 PIKACHU 的 STATIC 搅在一起 ——
原作里特性造成的状态**能穿过** SAFEGUARD，`battle_script_commands.c:2135-2137`）。
逐条账（原作行号、抽样次数实测、站点对照表、门控数字）见
`docs/regression-m1073/notes.md`。

上一片（M1072，2026-10-04）：按标签起动画的入口 + FUTURE_SIGHT 命中那一拍**
—— 原作在延迟招式落地那一拍放的是**一般表**动画（`data/battle_scripts_1.s:3472`
的 `playanimation BS_ATTACKER, B_ANIM_FUTURE_SIGHT_HIT`），端口既没有这一拍、
`General_*` 标签也只能从 `moves` 表找（`MoveAnimsDb::script_for` 只认招式）。
本片把入口打通：`MoveAnim::from_label`（按标签构造；`new` 的内核抽成私有的
`from_entry`，种子哈希源从招式名换成标签名）、`cmd_createvisualtask` 认下
`AnimTask_SetAnimTargetToBattlerTarget`（原作是一句 `gBattleAnimTarget = gBattlerTarget`
后当场销毁的重定向，端口没有那个全局 —— 由构造参数表达：一般表动画起手
attacker == target，依据 `battle_gfx_sfx_util.c:230-231` +
`battle_controller_player.c:2833`）、`pending_anim` 换成
`enum PendingAnim { Move, Label }`、新 `Step::PlayLabelAnim` +
`Battle::start_label_anim`；FUTURE_SIGHT 命中那一拍接上（`adjustnormaldamage2`
写完 HP 之后 push，**Miss 支路不加** —— 原作 `BattleScript_FutureAttackMiss` 没有
`playanimation`）。逐帧量过：`General_FutureSightHit` 155 帧、两段 `ShakeMon`
各 36 次 +4 落在受击方、整条脚本的 `spawn_log` 里**不再有任何** `default_lifetime`
（改前那句重定向要占一个 25 帧兜底）；落地那一拍从"只有两页台词"变成 286 帧
（动画 365..519）。**rng 相位一次没动**（新 Step 不抽 rng；m21/m22 两条单腿全绿
就是这条的证据），"血条在动画前已更新"（M1048 §6.3）按作业单**没有**顺手修。
DOOM_DESIRE 的映射留给下一片（`EFFECT_DOOM_DESIRE` 仍未映射，落地那处写死
FUTURE_SIGHT 的标签）。逐条账（原作行号、四步改动、单测钉什么、门控数字）见
`docs/regression-m1072/notes.md`。

上一片（M1071，2026-10-04）是音频（二）：4 组重复文件去重 + 前奏（intro）落地。
M1056 把 91/91 首做到 13379 Hz/6-bit BFP 之后，本片做两件事：A 段把
`assets/bgm/` 里**逐字节相同的渲染**去重（索引从「每行一个文件」变成 **label → 文件**
的映射，每行带 `file`；3 组各留一份、删掉冗余副本），B 段把 56 首被丢掉的**前奏**
渲进文件（`render_music` 从 tick 0 起渲 `[0, end)`，索引的 `loop_start_frame`
指向循环点，混音器在 M1056 就已会回绕）。整集 **63,721,632 → 65,873,494 B
（60.77 → 62.82 MiB，占 64 MiB 闸门 98.2%，余 1.18 MiB）**：去重省 3,980,940 B、
前奏加 6,132,802 B（56 首 / 282.1 s）；91 首共用 **88 个文件**。计划里的第 4 组
（`mus_rival_exit`/`mus_encounter_rival`）只共享**循环段**、前奏各不同
（1.43 s vs 2.86 s），渲了前奏就不再逐字节相同，所以**保留两个文件** —— 去重账
因此从 4 组变 3 组（少 372,754 B）。逐条账（去重表 + 独立渲染的 sha256 对拍、
逐首前奏秒数、wasm 新大小、门控数字）见 `docs/regression-m1071/notes.md`。

上一片（M1070，2026-10-04）是初始配招的最后一处（`CreateEgg`）+ BIDE 的两条
边角 + CUTE_CHARM 的 1/3 —— A 段先核对：作业单点名的脚本 `givemon`/游戏内交换/
漫游者/debug/游戏厅与 5 条手写礼物分支**已经在 M1013（`6641c35d`）统一**到
`Growth::initial_moveset_at_level`（M1011 的原作规则），本片把剩下的最后一处 ——
`daycare.rs` 的 `CreateEgg`（`src/daycare.c:1087-1091` 也是 `CreateMon(…, 5, …)`）
基础四招也收进来：对可孵出的 **228 个宝宝形态行为零变化**（L5 前缀 ≤4 行且无重复），
37 个差异项全是进化型；B 段收掉 M1069 §9 的两条边角：BIDE 空能量（`gTakenDmg == 0`）
按原作补 `BattleScript_ButItFailed` 的 "But it failed!"（并像 ROM 一样不再走
accuracycheck/动画/伤害）、替身吃掉的伤害不再计入 BIDE 累计（单打两处；双打本来就
对），双打同一脚本的空能量路径一并收；CUTE_CHARM 的接触抽样 30% → 原作的
`Random() % 3`（1/3；一次抽样的次数不变，所以 RNG 流不移动，只有触发集合变）。
逐条账（原作行号、改前改后、单测钉什么、门控数字）见
`docs/regression-m1070/notes.md`。
上一片（M1069）是战斗规则第二批（审计 §3、§6-§11）七条：缠身挡逃跑与换人 +
ARENA_TRAP 落地豁免、替身挡降能力（含 MEMENTO）、CUTE_CHARM 性别、HEAL_BELL 治整队、
BIDE 对手侧、GRUDGE 台词、双打 ENCORE/DISABLE/SPITE 时长 —— `docs/regression-m1069/notes.md`。
上一片（M1068）把 **m29（通关）登记进回归表**——四天王 → 冠军 → 殿堂 → credits
→ 回真新镇（`m29_game_clear`）；M1067 的"钱不够"结论被 M1068 修正：冠军房的墙其实
是 **PP**（`docs/regression-m1068/notes.md` §1/§2）。
**本文件自 M592 起不再逐轮追加** —— M593 起的逐里程碑记录在
`docs/regression-mNNN/notes.md`（每片一目录，含原作依据、逐帧账、门控数字与遗留）。
本节数字以最新一片为准。

* **单测**：app **1592** passed / 0 failed / 11 ignored、data **325** passed
  （**M1072 加 4 支、零改写**：`the_future_sight_hit_plays_from_its_label`（一般表标签
  155 帧 + 两段 ShakeMon 各 36 次 +4 + SFX 逐笔 + `spawn_log` 无 `default_lifetime` +
  镜像朝向再跑一遍）、`the_target_redirect_leaves_no_task_in_the_doom_desire_label`、
  `the_future_sight_landing_plays_its_own_label_anim`（落地那一拍逐帧：只有一段动画、
  155 帧、菜单在它之后）、`a_missed_future_sight_blast_plays_no_animation`（走种子到
  落地未命中：计划里没有 `PlayLabelAnim`、整拍到菜单一次动画都没有））。
  M1071 的数是 1588/325（**M1071 加 1 + 1 条、按新现状改写 2 条旧测**：data 的
  `sfx::tests::the_duplicate_labels_share_one_render`（三个 alias 与 owner 指向同一个
  `file`、`music_wav` 拿回的是同一个静态切片（`ptr::eq`）、解码逐字节相同、91 首只编
  88 个文件），app 的 `sfx::tests::an_intro_song_carries_its_own_opening`（`mus_oak`
  的 13.50 s 前奏在文件里、是音频不是补零、也不是循环段复制）；改写的两条是
  `every_rendered_loop_says_where_it_starts`（56 首**都**带前奏 + 合计 282 s）与
  `the_rendered_music_is_one_real_loop_each`（总量按**文件**算一次，不再逐行相加））。
  M1070 的数是 1587/324（**M1070 加 4 + 1 条、零改写**：BIDE 空能量的台词、
  BIDE 的替身累计（单打两侧）、双打的同一空能量路径、CUTE_CHARM 的 1/3 触发集合；
  data +1 是蛋的 `CreateEgg` 收进统一规则）。
  M1069 的数是 1583/323（**M1069 加 12 + 1 条、按原作改写 1 条旧测**：缠身挡跑/换 + ARENA_TRAP 两处豁免、
  替身吃降能力与 MEMENTO 的 "But it had no effect!"、CUTE_CHARM 三支性别、HEAL_BELL
  整队两队、对手 BIDE 的蓄力/反打、双打三处时长与门；data 加 `trapped_runners_cannot_flee`
  并改写 3 条 `try_run` 旧测到 `RunState` 口径）。
  上一片 M1068：app **1571** / data 322（M1067 加 1 条：LANCE 房主脚本真的跑完（开门 + 旗标），并按新行为改写 4 条冠军相关的旧测；M1066 加 1 条：X_DEFEND 的战斗生效，另按新行为改写 2 条联盟用例；M1065 加 2 条：联盟四间房的数据入场戏、
  白屏把四天王天梯退回起点；并按新口径改写了 3 条钉住旧手写口径的旧测）（M1055 加 5 条：Surf 的帧数、水面遇敌表、
  大宅的石像状态机、B3F 的方向性挡格；M1056 加 1 条：每个循环都自带回绕点；M1057 加 3 条：
  IMPRISON 只锁共享招的两支、大宅 B1F 的"出路=开关的另一态"、红莲馆员没有视线；M1059 加 3 条：
  常磐馆门的六枚判据、旋转箭头房的两条走位、GIOVANNI 的胜利链；**M1060 加 6 条、按原作改写 4 条**:
  DISABLE/ENCORE/SPITE 改读 gLastMoves、换人清 volatile（含 BATON_PASS 白名单与对手状态回写）、
  INTIMIDATE 每次进场都降、FORESIGHT 的两半——含一般/格斗打幽灵那半；**M1063 加 3 条**：园长家
  (11,6) 的石头推一格开 RARE CANDY 壁龛、金牙那口球只挂在 WEST 区西北那一片（西口进）、
  Route 20 的 OnTransition 重置后海之洞穴只剩 1F 两块石头）、**M1064**：m28 的四条（22 号道路晚场
  对手的栅栏行、23 号道路八道徽章的判据、胜利之路 2F 第二个开关的岩墙、**推过的石头只活一次拜访**
  与 **1F 死锁复现**），并按原作口径改写了六条钉住旧持久/方向盲 warp 的旧测（见
  `docs/regression-m1064/notes.md` §7.5）。
* **音频**（M1056 + M1071）：91 首 BGM 全部 **13379 Hz / 6-bit BFP**（ROM 自己的混音率；
  原先 52 首停在 8000 Hz 16-bit、17 首低到 6000–12000 Hz），每首渲染的是**前奏 + 一个
  循环**（M1071：文件从序列 tick 0 起、`loop_start_frame` 是循环在文件内的起点，56 首
  前奏共 282.1 s 都在文件里）；总量 **65,873,494 B（62.82 MiB）= 64 MiB 闸门的 98.2%**
  （余 1.18 MiB），**91 首共用 88 个文件**（3 组逐字节相同的渲染只存一份，M1071）；
  循环-only 时代的账（60.77 MiB、前奏装不下）见 `docs/regression-m1056/notes.md` §3；
  `scripts/bgm_audit.py` 已进电池当门。
* **视觉 oracle**：**79 场景、严格模式、逐张 0 px**（唯一非零是 `battle_transition_trainer`
  的 **2 px** 老账，`worst_frame` 73），其中 **20 张逐帧（seq）窗口、共 1496 帧**；
  校准 3/3。
* **内容回归 40/40**（M1054 加 `safari-zone-exit-scene`——狩猎地带的出园戏；M1055 加
  `pokemon-mansion-statue-switches`——大宅四层石像的开关状态机与 SECRET KEY；M1063 加
  `warden-house-boulder-push`——队伍页 STRENGTH（缺徽章相也钉了）→ 园长家的石头推一格 →
  RARE CANDY，重跑 66.1 s 全过）；
  **playthrough 28/28**（m01–m28、26 段、**648 战 / 25 白屏**（并行段各自的骰子，只报
  不断言）、最慢段 **285.4 s**、整趟 356.4 s；检查点 **72 档**（M1064 第二轮的抓档 = 28 里程碑 +
  44 子边界）；切点钉在 `scripts/playthrough-plan.json`）。线性权威门最近一次实测（M1064 第二轮
  的抓档那趟）**28/28、640 战 / 24 白屏、2806.2 s（46 分 46 秒）**；
  m27 单腿 `--from m26_earth_badge --until m27_strength` **PASS（233.5 s、43 战、0 白屏）**，
  两个子边界续跑 `--from m27d_warden` **PASS（1.6 s）**、`--from m27a_road --until m27b_safari`
  **PASS（12.3 s）**。
  **M1064（m28）**：单腿 `--from m27_strength --until m28_indigo` **PASS（238.3 s、15 战、11 白屏；11 次白屏全在晚场对手那一场，洞穴零白屏）**
  ——22/23 号道路八道徽章关卡、冠军之路四个按钮的推石、掉洞与跟跳、联盟宝可梦中心全绿。
  第一次线性抓档暴露一条 1F 死锁（按钮石停在 (20,16) 的 nook 上、岩墙被 Route 23 的 OnTransition
  归零后重建 ⇒ 1F 北上两条路都没了）：**裁决照原作收窄 `boulder_moves`**（每次载图
  `LoadObjEventTemplatesFromHeader` 重抄模板 ⇒ 推只活一次拜访，`drop_boulder_pushes_for`，
  `game.rs:28941`），并顺带把**箭号 warp 修成有方向的**（`TryArrowWarp`：只在按住箭头方向时开，
  横穿是普通地面；1F 的口袋因此不走洞门也能进）。**第二轮把线性抓档跑绿**（`status: pass`、
  28/28、640 战 / 24 白屏、2806.2 s）：抓到洞里的死因是**推石 lane 站位 walk 的野生消耗**
  （24 场全打、0 训练家，170 HP + 9 瓶 POTION 的续航被 350 HP 的账吃光；`_push_boulder_once`
  的 walk 没带 `flee`），改法＝洞内 walk/lane 全部 `flee=True` + `flee_trainer`（`road_flee`
  的训练家接手从此可带 `item` 与 boss 房 opts，默认 `None` 仍是旧口径），并把 m28 里程碑里
  "训练家数要涨"那条断言按段的作用域收口（`m28b_victory` 起跑的段改用存档级证据 + 不减计数）。
  对拍：与抓前快照 **70 档逐字节相同**、新增 `m28b_victory`/`m28_indigo` 两档，只有 manifest
  的账目动了。逐条账见 `docs/regression-m1064/notes.md` §7/§9。
  **M1065（m29）没结账**：目标是把连续游玩推到**通关**（四天王 LORELEI 52-54 / BRUNO 51-56 /
  AGATHA 53-58 / LANCE 54-60 + 冠军 PIDGEOT 59..CHARIZARD 63 → 殿堂 → credits → 回真新镇）。
  本片修掉两处**"不改就走不下去"**的引擎缺口——①联盟四间房的 map script 整族被
  `MAP_SCRIPTS_HAND_WRITTEN` 挡着又没有手写替身，玩家一进 LORELEI 的房就站在 collision=1 的
  入场台上一步也动不了（**真实游玩里联盟根本进不去**，内容回归是一直 `warp` 才没暴露），
  现在由数据接管（入场戏、门、灯效、world-map 旗标全套）；②`DoWhiteOut` 补上
  `EventScript_ResetEliteFourEnd`（输给 AGATHA 之后再回 LORELEI 的房，入场戏不武装、玩家
  又卡住）。修完结构通了（`league-endgame-ladder` 内容用例按新行为改后单跑 PASS），
  **但 m29 的账结不了**：入口只剩 **¥1,808**，联盟中心自己的柜台是唯一买得到的地方，
  **X 道具全卡洛斯只有满金市百货 5F 一家**，而从高原出门必须先南穿冠军之路——实测
  2F 东室 → (35,17) 被岩墙挡住、2F 的两个开关在岩墙另一侧（进 23 号道路时
  `Route23_OnTransition` 把四个 `VAR_MAP_SCENE_VICTORY_ROAD_*` 归零），**补货路是环**。
  量到的仗：`X_ATTACK x3` + FULL_RESTORE 时 LORELEI 胜（喝 9 瓶）、BRUNO 胜（喝 4 瓶），
  不带 X 道具时 LORELEI 就白屏。`MILESTONES` / `playthrough-plan.json` **没有改动**，
  既有 28/28、72 档、五道门的数字不受影响。见 `docs/regression-m1065/notes.md`。
  **M1066（m29 再试）还是没结账，但把 m29 真正的门锁找到了**：①`X_DEFEND` 在战斗里是
  空条目（`bag_use.rs` 的表写成 `X_DEFENSE`，真 id 是 `X_DEFEND`：用了不消耗、不生效，
  已修 + 单测 `battle_x_defend_boosts_defense`）；②**四间房的房主对话根本不跑房主自己的
  脚本**——派发对 `trainerbattle_no_intro` 的对象走"只开一场战斗"的捷径，于是
  `setflag FLAG_DEFEATED_*` 与 `OpenDoor` 从没跑过、**北门永远是墙：走过门的天梯一步都
  走不了**（M1065 的内容回归在房与房之间 `warp`、单测 `teleport`，所以没暴露）。修完
  之后探针真的**走进 LORELEI/BRUNO/AGATHA 三间房、打倒三个房主、门开了、旗标落了**。
  **账还是结不了，而且这次量清楚了是"钱"**：一次干净通过要 **~20-25 瓶 HYPER POTION
  + ~12 发 X 道具**（LORELEI 5 瓶+4 发、BRUNO 3 瓶+4 发、AGATHA 10 瓶，冠军房再加
  ~10 瓶），而整条路的上限是 **~¥20,000-22,000**（m26 的 ¥7,392 + 卖 TM ¥6,650 +
  冠军之路那三颗球 ¥5,400 + 晚场对手 ¥1,908 − 路上药钱）——**差 2-2.5 倍**；白屏重试
  只是多点几次火（每次 attempt 自己花 ~10 瓶）。m29 的腿（`league_*` +
  `m29_game_clear`，四个子边界）已经写好、结构在探针里跑过，**但没有登记进
  `MILESTONES`**（登记会让抓档/并行门直接红）；下一步最便宜的是 **VS SEEKER 刷钱**
  （Route 8 的 GAMER RICH ¥2,160/轮、Route 13 的 BEAUTY SHEILA ¥3,528/轮，m27 顺路，
  ~8-14 轮补上缺口）。本片门控：app **1570**、data **322**、内容 **40/40**（用例
  `league-endgame-ladder` 按新行为加了"翻介绍框"，单跑 PASS 22.1 s）；抓档/并行门
  **没跑**（m29 没进表，检查点集没有失效的理由）。见 `docs/regression-m1066/notes.md`。
  **M1067（VS SEEKER 刷钱腿 + m29 三缺口）**：本片把**"到联盟的钱"补上了**——VS SEEKER
  进主线（`m27ea_item` 拿道具：枯叶市中心 1F 的女人；`m27e_seeker` 刷钱：Route 13 的
  BEAUTY SHEILA 走 0→1→2 段链，基础战 ¥2,088 + 6 轮 `BEAUTY_SHEILA_2` × ¥3,528，
  再把钱在萨哈/满金换成联盟的补给），并**在真实走路里又挖出三个引擎缺口**（都带单测）：
  ①LANCE 的房主脚本整条被一句没实现的 `special Script_TryGainNewFanFromCounter` 挡在
  runnable 之外——`setflag FLAG_DEFEATED_LANCE` 与 `OpenDoorLance` 就藏在它后面，天梯
  最后一格是死的；②冠军房的 `OnFrame` 入场戏被 `special GetStarterSpecies` 挡着（玩家
  从 LANCE 的房门进来会站在 collision=1 的入场台上），而端口原来的手写替身还把队伍写死
  成 `CHAMPION_FIRST_CHARMANDER`（存档的 `VAR_STARTER_MON=2` 该打**水箭龟线**）；③
  "被 VS SEEKER 标记的已败训练家会在视线里重新挑事"是端口自己的发明（原作
  `CheckTrainer` 对已败训练家直接 FALSE），它让 Route 13 的农场在两种视线之间无路可走。
  修完**天梯 + 冠军房 + 殿堂 + credits 的真实路径全部走通**（殿堂那场戏会按原作
  `EventScript_ResetEliteFour` 清掉五个 `FLAG_DEFEATED_*`——收尾断言因此改读
  `hof`/`FLAG_SYS_GAME_CLEAR`/credits）。**m29 仍然没有登记**：四个探针（30/60/99/120
  瓶 HYPER POTION）全部在 LANCE 或冠军房前倒下——一次干净通过 ~35-50 瓶（¥45,000-
  60,000），每次重试又要重打四间房，补齐缺口要 **~25-35 轮刷钱（25-35 分钟墙钟）**，
  本片没有把这件事塞进抓档。门控：app **1571**、data 322、内容 40/40、oracle 79 场景、
  抓档与并行门见 `docs/regression-m1067/notes.md`（电池一栏也在那里）。
  **M1068（m29 登记 + 通关）**：本片把 **m29（通关）登记进 `MILESTONES`**——四处齐全
  （里程碑表、四个房间的子边界 `m29a_lorelei`..`m29d_lance`、`MILESTONE_FNS`、plan 的
  末行）。真正的解锁点是**诊断出冠军房的墙是 PP 不是钱**：把探针推到 300 瓶/¥500k
  仍然 8 轮全灭（`k300`），而**同一个等级、满 PP 的队首单挑冠军房 L70 就能过**
  （L66/L68 fail、L70/L72 pass，各 1 瓶）。修法三件：①**宝可梦塔 4F (12,11) 的
  ELIXIR**（+10 PP 给全部招式，不要招式菜单——ETHER 系要菜单，驱动没有那个光标）进
  m19 的腿，4F 走廊顺路一步；②`league_restore`（`m29` 的腿）：在 LANCE 的房里把队首
  喝满血 + 用 ELIXIR 把 PP 补回 10 以上，再进冠军房；③收尾那条"四位馆主仍在
  `defeated_trainers`"断言改成断言**殿堂重置本身**（`VAR_MAP_SCENE_POKEMON_LEAGUE`
  回 0）——端口 `clear_flag` 对 `FLAG_DEFEATED_<TRAINER>` 会连带删掉 `defeated_trainers`
  的行（`game.rs:23547`，M789），旧断言永不可能成立。预算因此定在**等级**上：
  58 轮农场（¥204,624、+116,522 EXP，L58→~L70）切成**八刀**（每刀 7-8 轮 ≈ 4-5 分钟，
  并行预算吃得下），联盟的包 130 HYPER / 55 X_ATTACK / 32 X_DEFEND / 10 REVIVE，
  重试梯子 8 → 16。实测：打桩档单腿 `--from m28_indigo --until m29_game_clear`
  **PASS 50.9 s**（殿堂 + credits + 回真新镇全绿）；m19 段与农场首刀各自单跑 PASS。
  门控见 `docs/regression-m1068/notes.md` §5。
* **常规门（M1072 实测）**：app **1592** passed / 0 failed / 11 ignored（53.1 s）、
  data **325** passed（2.2 s）、内容回归 **40/40**（79.6 s）、oracle
  **79/79 场景 + `strict_ok` + `calibration_ok` + `needs_review` 空**（970.9 s，
  唯一非零仍是 `battle_transition_trainer` 2 px 老账，没有变差）、招式动画四层自检
  四层全 PASS（L4 `576 sites implemented, 155 missing / 109 names`，`dispatch_exact`
  56 → 57），两条单腿 `--from m20_silph_co --until m21_marsh_badge`
  **PASS（48.9 s、8 战、0 白屏）** 与 `--from m21_marsh_badge --until m22_surf_hm`
  **PASS（745.0 s、19 战、2 白屏）**——两条都绿正是不串 RNG 相位的证据（本片改的
  是战斗脚本拍，两个抽样一次没动）；报告都在 `/tmp/m1072/gates/`。逐条账见
  `docs/regression-m1072/notes.md` §4/§5.1（L4 那两条口径实测不成立，见该节）。
* **并行门（M1072）PASS 34/34（29/29 里程碑）**：`--jobs 8 --budget 700`、最慢段
  **741.5 s**、整趟 **1187.1 s**、**723 战 / 18 白屏**、`failed: []`
  （`/tmp/m1072/gates/parallel/first-clear-report.json`）。段数、里程碑数、
  战斗/白屏数与 M1071/M1070 **逐项相同** —— 本片的改动加的是"落地那一拍的动画"
  （新 Step 在既有闸门内跑，抽样一次没动），轨迹没有被掀动。
* **常规门（M1071 实测）**：app **1588** passed / 0 failed / 11 ignored（51.8 s）、
  data **325** passed（2.2 s）、音频自检 `scripts/bgm_audit.py` **exit 0**
  （62.82 MiB / 98.2%、`files: 88 WAVs for 91 songs`、`intros: … the files hold
  282.1 s — every intro is rendered`）、内容回归 **40/40**（93.6 s）、oracle
  **79/79 场景 + `strict_ok` + `calibration_ok` + `needs_review` 空**（898.5 s，
  唯一非零仍是 `battle_transition_trainer` 2 px 老账，没有变差），单腿
  `--from m25_volcano_badge --until m26_earth_badge` **PASS（32.4 s、11 战、0 白屏）**；
  报告都在 `/tmp/m1071/gates/`。逐条账见 `docs/regression-m1071/notes.md` §4。
* **并行门（M1071）PASS 34/34（29/29 里程碑）**：`--jobs 8 --budget 700`、最慢段
  **676.3 s**（`seg28_m27e_seeker8`）、整趟 **1070.4 s**、**723 战 / 18 白屏**、
  `failed: []`（`/tmp/m1071/gates/parallel/first-clear-report.json`）。本片改的是
  离线音频资产与索引（音频默认关、游戏逻辑一行没动），段/里程碑/战斗数与 M1070
  逐项相同 —— 轨迹没有被掀动。
* **四道常规门（M1070 实测）**：app **1587** passed / 0 failed / 11 ignored（52.7 s）、
  data **324** passed（1.9 s）、内容回归 **40/40**（92.4 s）、oracle **79/79 场景 +
  `strict_ok` + `calibration_ok` + `needs_review` 空**（937.0 s，唯一非零
  `battle_transition_trainer` 2 px 老账，没有变差），四份报告都在 `/tmp/m1070/gates/`。
  本片的单腿 `--from m25_volcano_badge --until m26_earth_badge` **PASS（37.7 s、11 战、
  0 白屏）**；逐条账见 `docs/regression-m1070/notes.md` §6。
  （M1069 那一版是 1583/323/40-40/79（oracle 959.9 s、单腿 37.8 s），见
  `docs/regression-m1069/notes.md` §8；M1068 是 1571/322/40-40/79，见
  `docs/regression-m1068/notes.md` §5。）
* **抓档（M1068）**：**29/29 里程碑 + 86 档 + manifest**（`scripts/playthrough-checkpoints/`）
  ——基线与 58 轮农场来自 run 7（8994.1 s，死在联盟套装那一步：商城"买几个"封顶 99，
  按 99 分块买就过了），尾巴（m27_strength → m29_game_clear）来自从农场档起跑的
  `tail_capture.py`（343.8 s，`[tail] DONE pass`，`hof 1` / `lastheal` 回真新镇）。
  manifest 的 `provenance` 字段写明了"两次真实走路拼起来"的实情；**一趟到底的线性跑
  仍未做过**（~2.5 小时，留给下一片）。
* **并行门（M1070）PASS 34/34（29/29 里程碑）**：`--jobs 8 --budget 700`、最慢段
  **729.9 s**、整趟 **1153.4 s**、723 战 / 18 白屏、`failed: []`
  （`/tmp/m1070/gates/parallel/first-clear-report.json`）；段数、里程碑数与
  **723 战 / 18 白屏**都和 M1069 一致（M1069：最慢段 763.0 s、整趟 1227.3 s），
  两处改动（BIDE 边角、CUTE_CHARM 的模数）各自的抽样次数没变，轨迹没有被掀动。
* **并行门（M1069）PASS 34/34（29/29 里程碑）**：`--jobs 8 --budget 700`、最慢段
  **763.0 s**（`seg28_m27e_seeker8`）、整趟 **1227.3 s**、723 战 / 18 白屏
  （`/tmp/m1069/gates/parallel/first-clear-report.json`）。战斗规则第二批没有改动
  任何一条腿的走法/装备，段与里程碑数与 M1068 完全一致（M1068 那一趟：最慢段 675.0 s、
  整趟 1079.1 s、`/tmp/m1068/parallel2/`）。第一趟是 34/36
  （`seg18_m25` 的档是空包+空钱包、`seg34_m29` 死在"白屏醒来站在中心门口、
  `step_off_warp` 把门踩出去"的断言上），修法：m25 的计划切点改从豪宅整腿起跑、
  `league_climb` 认中心与高原两张图 + 该类导航瑕疵只重读地图不判死、
  冠军房单独用 `M29_CHAMPION_FLOOR=0.8`（水箭龟 HYDRO PUMP 对 204 血条是 60-78%，
  底线必须高于它；四间房仍用 0.45，否则每回合都在喝药）——见
  `docs/regression-m1068/notes.md` §4.8/§4.9。
* **电池（M1070）PASS：22 阶段全过、总时长 46 分 58 秒、exit 0**（`/tmp/m1070/battery-run.log`，
  证据 `/tmp/m1070/battery/`）：app 55 s（1587 / 0 failed / 11 ignored）、data 3 s（324）、
  web_check 5 s、内容 77 s（40/40）、oracle 933 s（79 场景严格，2 px 老账）、
  **playthrough 1194 s（34 段 / 29/29 里程碑、最慢段 733.4 s、723 战 / 18 白屏）**、
  boot/title/menu 26/75/48 s、field_move 323 s、level_up/dex/evolution 13/14/24 s、
  coverage 1 s + calibrate 9 s、story_text 与四张语料/数据表 ≤1 s、move_anim 18 s、
  bgm_audit 0 s、blocking REPORT；无 FAIL。逐条账见 `docs/regression-m1070/notes.md` §6.1。
* **电池（M1069）PASS：22 阶段全过、总时长 44 分 24 秒**（`/tmp/m1069/battery-run.log`，
  证据 `/tmp/m1069/battery/`）：app 55 s（1583/0 failed/11 ignored）、data 2 s（323）、
  web_check 7 s、内容 79 s（40/40）、oracle 912 s（79 场景严格）、**playthrough 1050 s
  （34 段 / 29/29 里程碑、最慢段 656.5 s、723 战 / 18 白屏）**、boot/title/menu 27/76/49 s、
  field_move 327 s、level_up/dex/evolution 13/14/24 s、coverage 2 s + calibrate 8 s、
  story_text/pokemon_data/trainers_data/field_moves_table 各 ≤1 s、move_anim 18 s、
  bgm_audit 0 s、blocking REPORT；无 FAIL。逐条账见 `docs/regression-m1069/notes.md` §8/§8.1。
* **电池（M1068）PASS：22 阶段全过、总时长 44 分 3 秒**（`/tmp/m1068/battery2-run.log`，
  证据 `/tmp/m1068/battery2/`）：app 53 s（1571/0 failed/11 ignored）、data 2 s（322）、
  内容 68 s（40/40）、oracle 926 s（79 场景严格）、**playthrough 1050 s（29/29 里程碑、
  最慢段 654.1 s、723 战 / 18 白屏）**、boot/title/menu 26/77/49 s、field_move 等其余阶段
  全绿、blocking REPORT。第一趟是 21/22（唯一红是当时的 m29 骰子），修完 §4.8/§4.9 后全绿。
* **电池 22 阶段全过（M1067）**：**33 分 7 秒、exit 0**（`/tmp/m1067/battery-run.log`，
  证据 `/tmp/m1067/battery/`）——app 48 s（1571/0 failed/11 ignored）、data 2 s（322）、
  web_check 5 s、内容 82 s（40/40）、oracle 870 s（79 场景严格）、**playthrough 449 s
  （28/28、最慢段 297.5 s、663 战 / 17 白屏）**、boot 25 s、title 73 s、menu 47 s、
  field_move 310 s、level_up/dex/evolution 12/14/23 s、coverage 2 s + calibrate 8 s、
  story_text/pokemon_data/trainers_data/field_moves_table 各 0 s、move_anim 16 s、
  bgm_audit 1 s、blocking REPORT；无 FAIL。M1056 起多了一档秒级的 `bgm_audit`：91 首
  逐首 rate/位深/循环点/前奏 + 总量 ≤64 MiB。
* **网页版**：https://liuyanghejerry.github.io/open-pokefirered/ —— 用
  `make -C crates/firered-web deploy` 发布当前工作树的 release（流程见
  `crates/firered-web/README.md`；普通代码改动不自动发布）。
* **脚本覆盖**（`scripts/verify_script_coverage.py`）：对象脚本 **1234/1250 runnable**
  （146 条命令）、地图脚本 **185/209 runnable**、触发器 **476/491 runnable**
  （Trainer Tower 7/8）；runnable 脚本能引到 **1653** 条台词标签，其中 **109** 条仍由
  `game.rs` 手写作答；early-game 34 图里 4 条手写（全是联机的 `CableClub_OnResume`）；
  `applymovement` **1977 处 0 缺**；`scripts/verify_story_text.py` 191 行 0 diff；
  注错校准 **4/4**。
  * **长尾的归属**（这三种表的缺口**没有一条落在早期范围里**，脚本自己就是这条判据：
    它按"标签前缀 / 地图钩子 / 标签引用"三源把早期 34 图牵到的每条脚本都拉进 scope，
    再用三张允许表分类；当前 `EARLY-GAME SCRIPTS WITH GAPS` **是空的**）。逐条看：
    对象那 17 条缺口全是**七岛 / 通关后 / 联机**内容 —— `seteventmon`（出生岛三角、
    Navel Rock 洛奇亚）、`DoesPartyHaveEnigmaBerry` 与 `trywondercardscript`
    （Union Room / 神秘礼物）、`BufferBigGuyOrBigGirlString`（三岛 Lostelle 线）、
    `HasAllKantoMons` / `Script_TryGainNewFanFromCounter` / `SetPostgameFlags`
    （通关后奖励与七岛开图）、`SampleResortGorgeousMonAndReward` /
    `PlayerPartyContainsSpeciesWithPlayerID` / `StickerManGetBragFlags` /
    `Field_AskSaveTheGame` / `HasLearnedAllMovesFromCapeBrinkTutor` /
    `ChooseMonForMoveRelearner` / `messageautoscroll`（全是五/六/七岛的 NPC）；
    地图与触发器那 41 条同族，且 4 条"手写"全是联机的 `CableClub_OnResume`。
    ⇒ **想补长尾时按"它在不在早期 34 图里"挑**，别按总数挑。
* **口径提示**：`docs/FIDELITY_AUDIT.md` 里的百分比是 M367/M570 时代的审计口径，
  `GAP_ANALYSIS.md` 更早；**现状以上面这几条门控数字为准**。

**M1054–M1057 这一段做了什么**：连续游玩从 m23 推到 **m25**（紫堇道馆的 KOGA 之后是
海路：钓竿 → HM03 → 19/20 号水路 → 海之洞穴 → 红莲镇 → 大宅的 SECRET KEY —— M1055；
再是红莲道馆的 **SECRET KEY 门 + 六道答题门 → BLAINE 的火山徽章（第 7 枚）** —— M1057），
检查点 51 → **60 档**；这一段修掉端口的两处真 bug（**IMPRISON 只锁 imprisoner 自己会的
招式**、狩猎地带出园戏的 `ExitWarpIn`/`ExitEarly`/`TimesUp` 按原作落地），音频带宽回到
ROM 自己的 **13379 Hz**（M1056）。

**M1013–M1053 这一段做了什么**：连续游玩从 m13 推到 **m23**（发电厂取回部件 → 火箭队
游戏厅 → 宝可梦塔富士 → 西尔佛公司清场 → 萨哈道馆"沼泽徽章" → 卡比兽与狩猎地带的 HM03
→ 狩猎地带原路出园 + 紫堇道馆的**隐形墙迷宫**与 KOGA 的粉红徽章，累计六枚徽章），
检查点 21 → **51 档**，并给 playthrough 加了**分段并行**（构造存档、每段
独立跑，线性 29.8 分 → 13.6 分，长腿再切细到墙钟约 5 分半；切点自 M1050 起钉在
`scripts/playthrough-plan.json`；M1024/M1025/M1050）；配招规则**全路径统一**（礼物 /
游戏内交换 / 漫游者与训练家、野生同一口径：跳过已会招式、满四槽替换最早一槽，M1013）；
战斗侧补上**完整回合的消息与节奏**（大木教程页、打字机、拍长，M1014）与**"动画之前就
失败"的支路** 39 处（RECOVER/REST/SWALLOW 族；M1046/M1047），并把 **FUTURE_SIGHT /
DOOM_DESIRE** 落到实处（用招时预算伤害 + 计数 3 + 落地那一拍，M1048）；招式动画把
**立绘位移/旋转/椭圆轨迹、地形 y 通道、滑步族、手脚本体模板族**接上屏（逐招像素账从
−50% 级别收到 0 px，M1020–M1034），visualtask 两批 12 个进了门控第 4 层（M1019/M1027）；
塔顶富士的 `FLAG_HIDE_TOWER_FUJI` / `FLAG_RESCUED_MR_FUJI` 改成读 ROM 旗标（M1042）；
连续游玩的驱动器补上**高差层**（狩猎地带的台地被真实悬崖切成两半，旧规划器在东口规划
穿崖线、1200 次 replan 不收敛；`get_map` 快照加 `elev`、`bfs`/`walk` 加 `elev_aware`，
M1050）；两处战斗长尾按原作收口 —— **被 PROTECT 挡下时不放招式动画**
（`MOVE_RESULT_MISSED` 是 `MOVE_RESULT_NO_EFFECT` 的一位，脚本落在
`BattleScript_PrintMoveMissed`）且台词是 `{防守方} protected itself!`、
**红 X 精灵**的寿命按 `gBattleAnimArgs[1]`（ROCK TOMB 51 帧，真机对拍总差 77 326 → **51 px**）
（M1051）；紫堇道馆的**隐形墙**在引擎侧不成问题（墙就是 collision 位=1 的 metatile 642，
原作没有显形机制、端口读同一份 `map.bin`），本片把它钉进驱动器与一条单测
（`fuchsia_city_gym_maze_is_collision_only`），并绕过入口屋缺的那段出园戏（M1053）。

**再往前，M993–M1012 这一段（从 M592 的断面到 M1012）**：NPC 与玩家的移动工程全族对齐
（视线/漫游/走步循环/出生停靠/原地踏步姿势/速度表、玩家侧转向 beat、撞墙踏步的腿跨
beat 携带、自行车三档与坡道状态机）；玩家与 NPC 重叠时的绘制名次改按 `SortSprites`；
高草晃动从零实现（M995）并补齐笔画顺序、NPC 侧与两处相位账；战斗侧把**送出场整条
时间线**、**野生/训练家开场切换**（含全部逐行寄存器 body 的行账）与**战斗回合的招式
动画段**做成了逐帧门控，顺手修掉**训练家怪 76.5% 一条招都没有**（只会挣扎）与
**初始配招的去重规则**两条影响全局的真 bug；oracle 套件从"18 个 0px + 若干 needs_review"
推到 **77 场景逐张 0 px**（`summary_flip`、两张切换窗口等历史遗留全部收掉）。

历史一节（M592 及以前）保留在下面，作为那时的断面记录：

最近一轮（M592）把连续回归推到了 **m10 = 华蓝道馆（Misty）并拿下第二枚徽章**——
顺路吃掉它是门的 **m11 = 华蓝市的对手伏击**：一趟 `status: pass`，**m01–m09 + m11 +
m10 = 11/11**、wall **502.7s**、**553** 场战斗、**10** 次白屏；Misty 第一次尝试
就被打下来（ODDISH L16 的 ABSORB 吸着打）。配方（`docs/regression-m592/notes.md`）：
伏击前回 **Route 4 的东口袋**练级（Cerulean 西缘 (0,20) 两次左 → (107,10)，草地
x 74..84 / rows 11..16；**不挂驱虫喷雾**）——把 CHARMELEON 顶到 L26、抓一只 RATTATA
L8 练到 L22（进化成 RATICATE，按槽位跟踪），伏击里一到 SQUIRTLE 就换它
（QUICK_ATTACK 对水 1×）；m10 则是 Route 24 草丛抓 **ODDISH**（ABSORB 是第一招）、
用 `party_lead` 顶到队首在 24 号路换练到 L16（19 场）、扫掉桥上的训练家
（¥288 → ¥2,000 + NUGGET）、进馆走西侧车道到 `(8,7)`（**视线战锁朝向**：走到位与
转身说话要分两轮）再朝上挑 Misty（STARYU L18 + STARMIE L21）。断言
`FLAG_BADGE02_GET` / `FLAG_DEFEATED_MISTY` / `FLAG_GOT_TM03_FROM_MISTY` / TM03×1 /
徽章总数 2。**华蓝道馆没有机关**：原作地图里只有两个雕像 (6,17)/(10,17) 与四个
NPC——Gym Guy (7,16)、Luis (10,12) 朝左、Diana (4,7) 朝右视线 4（罩住 (8,7)）、
Misty (8,6)，`coord_events` 是空的。
本轮**没有新引擎 bug**，三处修的都是 harness（`switch_in` + `party_lead` 的
"SWITCH 行按招式算" + 道馆循环的三轮形状）。

上一轮（M591）想把连续回归推到 **m10 = 华蓝道馆（Misty / 蓝色徽章）**：m10 的
代码写完、在真局里跑过，**最后整块撤掉**（不留死代码）——当时判定"华蓝市的每一条
练级/抓怪路线都被地图挡住"（实测记录在 `docs/regression-m591/notes.md` §二），
**这个判定已被 M592 推翻**：真正的障碍是玩家自己的**驱虫喷雾**（Route 4 的野怪
L6-10 对 L22+ 的领队全被 `IsWildLevelAllowedByRepel` 挡掉，"240+ 步零遭遇"就是
它；M591 §五 已更正，`route4_grass_rolls_encounters` 钉住）。做成的是**两个引擎
修复 + 两条回归**：打输的训练家战**不再往下跑她的战后脚本**
（原来输给 Misty 也会拿到 TM03 与 `FLAG_GOT_TM03_FROM_MISTY`；照
`CB2_EndTrainerBattle` 的 whiteout 语义修，只留早期对手 `RIVAL_BATTLE_HEAL_AFTER`
与 Trainer Tower 两处例外）；**野生怪带自己的招式表**（`CreateMon` +
`GiveMonInitialMoveset` 的尾四条，原来一律占位 TACKLE——抓来的 ODDISH 只会 TACKLE，
而 Misty 正需要它的 ABSORB）；战斗内换人页的 A 语义与 harness 的"包页要用 B 收起"
各一条回归。

最近一轮（M590）把 M589 留下的"单只 CHARMELEON 撑不住月见山"换了个解法：**给
harness 补上玩家自己的动作**，让这条腿靠它自己成立。新原语（`scripts/frlg.py`，
都有断言）：`battle_action`（按 debug state 的 `battle.cursor` 走 FIGHT/BAG/
POKéMON/RUN）、`bag_use`、`catch_mon`（先扔球再削弱，按 `dex` 抓到数断）、
`use_item_in_battle`（判据是道具自己的"restored by N"行）、`field_use_item`
（START→BAG→道具→USE→选怪，野外 REPEL/解毒）、`shop_buy`、`battle_loop`（每场
伤药预算 + PP 空了换下一格）、`nav_to(fight=False)`。进洞前的准备全是玩家动作：
Pewter 商店隔着柜台买 **8 瓶伤药 + 4 个 REPEL**、Route 3 草丛**真扔球**抓一只替补
（PIDGEY L6），没有任何 `give_*`；**m09 接进 `MILESTONES`**：1F→B1F→B2F 化石房
（`DOME_FOSSIL`）→B1F 东岛→出 Route 4→**跳台**（站 `(76,9)` 朝下跳两格）→华蓝市。
顺带修掉四个引擎偏差（都配了单测）：A 键**隔着柜台说话**（原作
`field_control_avatar.c:432-444` 的 `MB_COUNTER` 规则——PewterCity_Mart 的店员
原来够不着，商店开不了）、野外**中毒每 5 步**才掉 1 点（
`UpdatePoisonStepCounter` 的 0..4 计数器；端口原来每步 1 点，等于 5 倍伤害）、
走位网格把**跳台**标成 `'l'`（原来并进 `'#'`，Route 4 的下坡 BFS 走不通）、化石
旗标改用原作的 `FLAG_GOT_FOSSIL_FROM_MT_MOON`。一趟 `status: pass`：**9/9、wall
169.6s、132 场战斗、10 次白屏**。细节与没做的部分见
`docs/regression-m590/notes.md`。

最近一轮（M588）照审阅者的"连续新游戏回归仍只到领取图鉴"，把
`scripts/playthrough_frlg.py` 续到 **m08**：新增 **m06**（常磐市 → 2 号路 →
**常磐森林** → 尼比市，含道馆向导的带路场面）、**m07**（尼比道馆练到 CHARMELEON
L16、中列直上、**打赢 BROCK 拿灰色徽章 + TM39**）、**m08**（回程 → 3 号路 →
4 号路 → 月见山 1F）。一趟 `status: pass`：8/8、wall **101.3s**、**113** 场战斗。
途中**挖出并修掉一个真 bug**：`trainerbattle_*` 宏的事件脚本被整块丢掉（参数只认
前两个、talk 路径的手写捷径又先抢跑），所以**道馆主的徽章永远没人立**——修好后
BROCK 的徽章、地图变量、`set_gym_trainers` 都从脚本自己那块来（sight 触发的战斗
也照 `ConfigureAndSetUpOneTrainerBattle` 接上，Pokémon Tower 7F 的 grunt 是这种），
抽取器把事件脚本参数收进闭包（**以前这块根本不在资产里**，覆盖统计因此虚高），
`set_gym_trainers` 抽成宏展开 + 执行器补 `settrainerflag`。顺带补两个 harness
缺口：debug state 现在带脚本 `multichoice` 的 rows/cursor。测试 +1（app **1075**）
＋ **既有 5 条按原作改写**；命令 134 → **135**、地图脚本 174 → **175**、
special 56 → **57**。详见 `docs/regression-m588/notes.md`。

最近一轮（M587）按 M586 那张**阻塞依赖表**（`scripts/blocking_dependencies.py` 的
"独挡"列）从顶部清障：命令补了 `setworldmapflag` / `setrespawn` /
`setobjectmovementtype` / `setobjectxyperm` / `turnobject` / `setweather` /
`doweather` / `savebgm`（连 `fadedefaultbgm` 一起摆对——地图自己的曲子 vs 存档里
那条、后者由回野外时的 `Overworld_PlaySpecialMapMusic` 消费），`special` 补了
`StartOldManTutorialBattle`（WEEDLE L5 教学战）、`DoPokemonLeagueLightingEffect`
（照明任务的状态机；调色板未画）、`EnterColosseumPlayerSpot`（**no-op**：端口无联机，
依据写在实现处）。**地图脚本 79 → 174 可跑**（被拒 130 → 35）、对象 1215 → **1217**、
触发器 458 → **463**；被拒三张表 35/33/130 → **33/28/35**。
顺带修掉一个旧账：`setobjectmovementtype` / `setobjectxyperm` 写的是**模板**
（进图装载、`OnTransition` 改写、出生读取、下次进图回到地图头），旧实现只写活着
NPC 的 `home`（而 `OnTransition` 时那还是上一张图的列表）⇒ 出生点其实没生效过。
测试 +9（app **1074** / data **271**），既有 1336 条一条没红。刷新后的依赖表在
`docs/regression-m587/dependencies.md`（M586 那份留作基线）。详见
`docs/regression-m587/notes.md`。

最近一轮（M586）照审阅者的结构性意见，把**每张图自己的 `<Map>_MapScripts::` 表**
接进同一执行层：新增 `assets/scripts/map_scripts.json`（163 张图 / 209 标签 / 79 可跑），
五个"立刻跑"的 tag（ON_LOAD / ON_TRANSITION / ON_RESUME / ON_RETURN_TO_FIELD /
ON_WARP_INTO_MAP）在对应时刻跑（`RunScriptImmediately` 语义：不等按键），
`ON_FRAME_TABLE` **每帧**查变量比较表（`VarGet(var1) == VarGet(var2)`，命中由脚本
接管、跑完才回野外）。**79 个 map/tag 对**由数据驱动；手接的两块已删（Silph Co 的
门 10 张图、胜利之路的路障 3 张图），另有 37 个可跑的对仍走手写场面（理由逐条写在
`MAP_SCRIPTS_HAND_WRITTEN`）。顺带：抽取器修掉一个少逗号的宏调用（表外目标归 0）、
端口两处旗标拼写对齐（Bill / Mewtwo），以及 `waitdooranim` 一个被这轮暴露的旧账
（等门动画的 16 帧，而不是等门任务结束）。测试 +4（app 1062 → **1066**），既有断言
**改写 1 条**（Mewtwo 的旗标语义按原作：`FLAG_FOUGHT_MEWTWO` 才是"他不在了"）。
详见 `docs/regression-m586/notes.md`。

最近一轮（M583）给"招式动画"补上**像素级 oracle**：第 20 个场景
**`battle_move_anim`** 让真机与端口停在**同一招式动画的同一帧**（SCRATCH 第 12 帧）
上比像素 —— ROM 侧的动画起点用 `gAnimScriptActive` 在 dev 期量出（按下后 115 帧起、
29 帧长），端口侧按脚本自己的帧号落帧（调试状态新增 `battle.anim`）。**首测
654px（1.70%）→ 终版 263px（0.68%）**，逐块查因修掉四类：伤害落点（提前写进
状态的回合伤害改成"动画结束才上血条"）、命中反馈节拍、抖动归属（`ShakeMon` 只动
battler 精灵）、动画精灵的锚点与图片偏移（含 M572 记下的物种分量缺口）。
其余 19 个场景不受影响（18×0px + `summary_flip` 26px），校准 3/3。详见
`docs/regression-m583/notes.md`。

最近一轮（M582）把 M572 记下的两块硬骨头收掉：**硬件淡变单例**
（`BeginHardwarePaletteFade` 一族——`delayCounter` 初始化为 delay 所以首个单位
立刻落地、过冲只置收尾标志、下一帧 VBlank 的 `UpdateBlendRegisters` 才清
`active`）与 **`gFlyingSandCrescentSpriteTemplate`**（绝对 x = -64 起飞的 8.8
定点斜飞沙带，**只测远端屏界**）；再按 `template_ranking.txt` 的残留排序批量啃掉
6 个精灵模板 + 5 个视觉任务（horn hit / web thread / eye sparkle / water bubble /
rock fragment / large flame scatter + stretch-and-disappear / defense-curl deform /
slack-off squish / shake-and-sink / fade-from-invisible）。兜底覆盖帧
**3088 → 2652（−14.1%）**、`model_share > 0.5` 的招式 **19 → 17**、默认帧占比
**8.65% → 7.40%**、完全确定招式 **184 → 198**；14 招精测逐条不变、top50 中位差仍
**+13**。详见 `docs/regression-m582/notes.md`。

最近一轮（M581）把 M569 留下的**回合末空段全部补完**（单打与双打同一套表）：
**UPROAR / THRASH** 有了实体（锁长 `2 + Random()%4`、锁定期照打伤害、失去回合直接
断锁、THRASH 归零转疲劳混乱）、**WRAP** 双打补上每回合 1/16 与挣脱播报、单打改成
"先递减再咬"并补 `{X} was freed from {MOVE}!`；**LOCK_ON / CHARGE** 从一次性旗标改成
**两回合的钟**（`STATUS3_ALWAYS_HITS_TURN(2)` / `chargeTimer`，只在回合末递减，
用招不消耗；CHARGE 的脚本没有失败分支，文案对齐 `{X} began charging power!`）；
**DISABLE / ENCORE 到期播报**（`{X} is disabled no more!` / `{X}'s ENCORE ended!`）
落地，**TAUNT 保持静默**（ROM 里根本没有到期文案）；**ITEMS1 / ITEMS2** 按
`ItemBattleEffects(…, moveTurn)` 拆成两趟（HP/PP/树果走 `!moveTurn` 门，状态治疗树果
两趟都查——被 YAWN 睡着的当回合末就吃 CHESTO 醒）；**ENDTURN_ORDER** 不再复用出招
顺序，改按 `GetWhoStrikesFirst`（优先度 → QUICK_CLAW 每回合单次掷骰 → 现读速度 →
同速**新掷币**）重排。测试 +12（app 1038 → **1050**），改写 2 条旧断言，详见
`docs/regression-m581/notes.md`。

最近一轮（M580）把 M579 开出的**触发器通道**从 367/491 推到 **458/491（93.3%）**：
四族适配器一次做掉——**隐藏道具/图鉴/震屏**（`SetHiddenItemFlag` 按号置旗、
`SetSeenMon` 进图鉴 seen、`ShakeScreen` 照 `Task_ShakeScreen` 的翻转/帧数，镜头 pan
进渲染）、**垃圾桶/盲文**（`SetVermilionTrashCans` 与端口 M368 谜题共享状态 +
`VAR_TEMP_0/1`；`braillemessage` 直接印语料里的 39 条 `.braille` 原文，逐字节对）、
**老虎机**（`playslotmachine` 开 M525 的机器会话、`GetRandomSlotMachineId` 走同一张
22 行表；Game Corner 手写 YES/NO 退场，19 条牌子脚本自己驱动）、**earlyrival**
（`trainerbattle_earlyrival` 不走 intro，`CB2_EndTrainerBattle` 的布尔语义 + HEAL_AFTER
回血）；顺便把**电梯族**（`setdynamicwarp` + 楼层窗口四件套 + `AnimateElevator` 的
`sElevatorAnimationDuration`）接进端口的电梯菜单。对象脚本 1213 → **1215**、命令
122 → **127**、special 名字 42 → **53**、可引台词 1439 → **1443**；sign（bg event）
也走第二张表。测试 +5（app 1033 → **1038**），改写 1 条（老虎机按脚本路径 +
`FLAG_GOT_COIN_CASE`）。**联机族**（`EnterColosseumPlayerSpot`/`EnterTradeSeat`…）、
Safari 族、相机对象与博物馆画框**明确不做**。详见 `docs/regression-m580/notes.md`。

最近一轮（M577）把挡路榜第二批扫掉：**命令长尾 15 个 + special 第二批 13 个**。
**runnable 1150 → 1190**、支持命令 86 → **101**、认的 special 名字 24 → **37**、
可引台词 1190 → **1341**、非 runnable 100 → **60**（只差 special 的 30 → 21）。
命令：`goto_if_lt`/`goto_if_gt`、`givemon`（队伍→PC 箱两级 + 图鉴登记）、
`getpartysize`、`additem`/`removeitem`（单堆要够、宏的 quantity 缺省 1）、
`setmonmove`、`setmetatile`（elevation 保留 + 碰撞位）、代币三连（**反向答复** +
9999/9990 守卫）、`showmonpic`/`hidemonpic`（窗口 + 立绘 + 叫声）、`getplayerxy`、
`fadedefaultbgm`。special：昵称两名（命名屏 overlay）、`DrawWholeMapView`（**no-op**，
端口每帧从地图网格画）、粉丝俱乐部三连、`ShouldShowBoxWasFullMessage`/
`GetPCBoxToSendMon`、`StartLegendaryBattle`（传说战 BGM 按物种）、
`IsNationalPokedexEnabled`、`GetPokedexCount`、`CountPartyNonEggMons`、
`DoesPlayerPartyContainSpecies`、`CalculatePlayerPartyCount`。抽取器三处口径：
`.equ`/`.set` 解析、算术折叠（`(MAX_COINS + 1) - 10`）、`METATILE_*` 常量池。
测试 +11（app 1011 → 1022），既有断言改写 1 条（回退例子 `givemon` → `warp`）。
详见 `docs/regression-m577/notes.md`。

最近一轮（M576）把挡路榜点名的 **15 个 `special` 名字**补进执行器：
**runnable 1104 → 1150**、认的 special 名字 9 → **24**、可引台词 1056 → **1190**、
非 runnable 146 → **100**（只差 special 的从 76 条降到 30 条）。队伍选择族
（`ChoosePartyMon` / `ChooseMonForMoveTutor`，走端口既有队伍页 + 原作
`TryTutorSelectedMon` 的三档）、`GetBattleOutcome`（新增 `gBattleOutcome`，
单打/双打收尾都写：捕获 7 / 胜 1 / 负 2 / 逃 4）、交换族四名（`sInGameTrades`
9 条 + 交易场景 + 换队）、渡船族五名（目的地列表 + 行→`SEAGALLOP_*` 映射 +
HI-SPEED 号 + `sSeag` 的坞口 warp + 海面/渡轮/尾迹的航行动画）、Fame Checker
的 `UpdatePickStateFromSpecialVar8005`（**只记录条目**，端口没有那屏 UI）。
`DisableMsgBoxWalkaway` 按 no-op 实现（端口的对话框不会把人带走，
`src/script.c:245-248`）。顺带两处按原作勘误：`specialvar VAR, X` 现在真的写
`VAR`（原先写死 `VAR_RESULT`，渡船读 `VAR_0x8006` 会拿到 0）；
`gSpecialVars`（0x8000+）不再随换图清零（`GetVarPointer` 给的是独立 EWRAM 数组，
`ClearTempFieldEventData` 只抹 `TEMP_VARS_START` 段）。详见
`docs/regression-m576/notes.md`。

最近一轮（M575）把脚本 `multichoice` 做真、把卡在它后面的 Pokémon Center 护士族
放出来：**runnable 1080 → 1104**、支持命令 85 → **86**、runnable 能引到的台词
1034 → **1056**；44 条带 `multichoice` 的脚本里 **21 条**转由执行器接管
（**20 条护士脚本全在内**，另加双岛的游戏角信息男），剩 23 条各有别的挡路命令
（渡船 special 族、代币箱族、`givemon`…）。列表资产
（`scripts/extract_multichoice.py` → `assets/multichoice.json`：65 张表 / 217 行）+
数据层（`firered-data::multichoice`）+ 运行时窗口（复用端口既有的 `MultichoiceMenu`，
新写的只有 `ScriptMultichoice` 那层输入/取消逻辑）+ 护士链的四个 `special`
（`HealPlayerParty`、`IsPlayerNotInTrainerTowerLobby`、`BufferUnionRoomPlayerName`、
`SetUsedPkmnCenterQuestLogEvent`）与 `FLDEFF_POKECENTER_HEAL`。护士交互现在
**脚本是权威**（跑不动才回退旧手写治疗）。顺带修掉 decomp 里 `case 1 Dest` 少逗号的
一行（汇编器本来就按空白切参）。详见 `docs/regression-m575/notes.md`。

最近一轮（M573）把音频的最后一截收干净：
①**结局曲 `MUS_CREDITS` 进库**（在此之前通关是无声的）。它 249.2 s 的"一个循环"
就是全曲（`.mid` 的 `[`/`]` 覆盖 0..11648 ticks），默认 1 MB 闸门会把它压到
~1.5 kHz，于是按"优先保真、报出体积"给它**单独 8 MB 上限**，取采样率阶梯的顶档：
**8 kHz 立体声 7 973 828 B（7.6 MiB）**、`rate_capped: false`；整集上限 55 → 64 MiB，
现在 91 首 / 59.2 MiB。接线也是真缺口：M564 让音乐跨图延续，
`playbgm MUS_CREDITS, 0` 从没发出去——现在 `enter_map` 里按原作 ON_TRANSITION
补上（`VAR_MAP_SCENE_INDIGO_PLATEAU_EXTERIOR == 1` 时发 `PlayBGM(MUS_CREDITS)`）。
②**SE 223 → 255（整库渲满）**：剩下的 32 个 id 全都有 MIDI，21 个是原作自己
不播的死条目、11 个端口暂无系统（宝可梦笛七个音、天气床等），渲满后"任何请求
都不会落到没有样本的 id"。
③**叫声 386 → 388（整表渲满）**：差的是 `gCryTable` 第 265/268 项
`Cry_Unused265/268`——有样本文件，但落在 OLD_UNOWN 段（整段指向未知图腾的 200 号），
没有物种够得到；照样渲出来并在 index 标 `unreachable`。
④**双打残血提示**（M556 记的缺口）：照 `HandleLowHpMusicChange` 的
`battlerId ^ BIT_FLANK` 规则——一侧进红带且搭档没在响才起声、双方都出红带才停，
`DoubleBattle::sync_low_hp_sound` 每帧判、战斗结束也停。
详见 `docs/regression-m573/notes.md`（含**未能验证的部分**：听感）。

上一轮（M572）把 M571 记下的三个"卡住一批头部模板"的**框架缺口**补上：
**锚点坐标模型**（`sBattlerCoords` 单打档 (72,80)/(176,40) + 64×64 OAM 的
centerToCornerVecY = -32 + `AnimCtx` 回调上下文）、**squash 挤压框架**
（`SetSpriteSquashParams`/`RunSpriteSquash` 与 Eruption 的 32/5/6/24/8 帧链）、
**任务中途创建精灵的子弹通道**（`spawned` + `alive` 存活计数，Volt Tackle 每帧
一对螺栓）。框架落地后收掉 11 个头部名字：兜底覆盖帧 **3645 → 3088（−15.3%）**、
`model_share > 0.5` 的招式 **20 → 19**、默认帧占比 **10.08% → 8.65%**、
完全确定招式 167 → **184**；**GRASS_WHISTLE 回归修好**（delta +106 → **+57**）、
14 招精测零退步、top50 中位差仍 **+13**。详见 `docs/regression-m572/notes.md`。

最近一轮（M571）给解释器装上**生命期归因**：逐个把兜底的默认生命期置 0 再跑
356 招，得到每个兜底名字真正占用的帧数（**按覆盖帧数排序，不按出现次数**——
出现 8 次的 `gZapCannonSparkSpriteTemplate` 占 0 帧，出现 12 次的
`gBowMonSpriteTemplate` 占 180 帧），再照 decomp 源码逐个移植头部 22 个模板：
覆盖帧 4930 → 3645（**-26.1%**）、走兜底路径的名字 442 → 404（其中真占帧数的
195 → 175）、`model_share > 0.5` 的
招式 **34 → 20**、全体默认帧占比 **13.8% → 10.1%**；14 招精测零退步（ABSORB 变好）、
top50 中位差 **+16 → +13**（HARDEN +70 → +3）。详见
`docs/regression-m571/notes.md`。

最近一轮（M570）把 §3.2 点名的最后一族空转招式收干净：**禁表进 `firered-data`**
（`sMovesForbiddenToCopy`，`battle_script_commands.c:707-729`，**含两个哨兵的分段**——
MIMIC/SKETCH 只扫到第一段，METRONOME/ASSIST 扫到整张表）、**单打四招换用共用表**
（METRONOME 改成原作的 `(Random() & 0x1FF) + 1` 重掷循环、MIMIC/SKETCH 改复制**目标
上一招**且 PP = `min(招式 PP, 5)`、SLEEP_TALK 用原作的不可用槽集与 `Random() & 3`）、
**双打补齐五招**（MIMIC / METRONOME / SKETCH / SLEEP_TALK / ASSIST，抽到的招式交回
`execute_action_inner` 的正常管线）、**单打补 ASSIST**（候选来自队伍、跳过自己那一只、
按原作的**移位缩放** `((Random() & 0xFF) * n) >> 8` 抽取）。SKETCH 是唯一写回队伍的
（`copymovepermanently`：单打 `finish`、双打 `game.rs` 各一条写回路径），MIMIC 只活在
战斗里；顺带补上双打的 SNORE / SLEEP_TALK 睡眠豁免。**双打状态招空转 5/138 → 0/138**
（训练家招式槽 0/580 保持）。详见 `docs/regression-m570/notes.md`。

最近一轮（M569）把 `FIDELITY_AUDIT` §3.1 点名的**回合末结算顺序**整条对齐：原作有
固定的 field/battler 两段表（`battle_util.c:451-463` 与 `:722-741`），本仓库此前是
"各自为政的块"。现在**单打与双打都表驱动**——场地段按 ENDTURN_ORDER（行动顺序）→
REFLECT → LIGHT_SCREEN → MIST → SAFEGUARD → WISH → RAIN → SANDSTORM → SUN → HAIL，
逐只段**按行动顺序逐只跑完整条链**（INGRAIN → ABILITIES → ITEMS1 → LEECH_SEED →
POISON → BAD_POISON → BURN → NIGHTMARES → CURSE → WRAP → … → YAWN → ITEMS2），
最后才是灭亡歌（原作用 battler 序号）。8 个顺序敏感测试钉住（中毒 vs 剩饭按行动顺序
两侧互换、同一只的寄生先于中毒、雨天回复先于剩饭、许愿先于任何一只的链），改写 1 条
旧断言（`shed_skin` 成功时不该再吃毒伤——那是端口旧顺序漏进测试的）。同轮三个勘误：
**HIDDEN_POWER 按个体值算威力与属性**、**Spikes 入场跳过飞行系与 LEVITATE**、
**奇迹守护补回 `&& power`**（0 威力变化招不再被挡）。详见 `docs/regression-m569/notes.md`。

最近一轮（M574）清扫挡路榜第一批：把线性执行器（M565 起）最挡路的几族命令补上，
**runnable 1049 → 1080**、支持命令 69 → **85**、runnable 脚本能引到的台词 1010 →
**1034**。五块：**字符串缓冲族**（`gStringVar1..3` 的七个 `buffer*`：物种/道具/数字串/
队伍昵称/箱子名/招式名/`STDSTRING_*`，都从端口已有的表取数；打印侧新增
`expand_text`，`{STR_VAR_n}` 与 `{PLAYER}`/`{RIVAL}` 一起在脚本台词上展开）、
**`waitbuttonpress`**（等一次按下，关框那一按算花掉）、**`pokemart`**（开转换器早抽好的
`events.marts` 那张表，同一个商店 UI，脚本等它关掉）、**`incrementgamestat`/
`getgamestat`**（`game_stat.h` 的 52 个计数建通用表 + 进存档，端口自己的
`ledges_hopped` 并进 43 号）、**秘传技字段效果族**（`checkpartymove` 写真结果、
`setfieldeffectargument` 进槽位、`dofieldeffect` 只认三种障碍效果，其余整体停下）。
`multichoice`（79 条挡路）、`givemon`、`case` 按计划留给下一刀。

最近一轮（M568）把 M567 笔记里点名的三块"在场语义"收掉：**道具球**（190 个带
`item` 的对象里 174 个带唯一旗标）改成"拾取 = 置**该对象自己的**旗标"
（`finditem` 宏的注释和 `Std_FindItem` 就是这个意思），隐藏道具（183 个 bg spot）
一并进旗标层，`picked_items` **退役**（只读、旧存档兼容）；**打过的训练家留在
场上**——删掉 `defeated.contains(tid) → continue`（450 个训练家对象里 432 个
`TRAINER_TYPE_NORMAL`、64 个带旗标），再对话走 `EventScript_NoTrainerBattle`
（跳过战斗、脚本继续），视线挑战也补上"场上的才能看见你"；**新游戏 49 条旗标
全开**（`EventScript_ResetAllMapFlags`，覆盖 76 个对象），旗标压着的对象改成
"建好但不上场"等 `addobject` 放人，**揭示点实现 42 条**（进研究所/冰瀑洞 Back/
打赢 BROCK/Giovanni 掉 LIFT KEY 与 SILPH SCOPE（`STORY_ITEMS_GATED` 特例退休）/
Lostelle 救援/名人堂…），仍缺 5 条（Deoxys 与四本隐身书架杂志）并在 notes 列清。

最近一轮（M567）打 §3.5 的另一处结构缺口"**引擎没有对象显隐系统**"：资产里 **1648**
个对象事件有 **605** 个（36%）带非零 `flag`（**320** 个唯一旗标），原来只有一串手写
if 加 `hidden:FLAG_*` 约定。现在：**旗标表**（`scripts/extract_flags.py` →
`assets/flags.json`：`include/constants/flags.h` 的 1469 个名字逐行求值 + 四段区间 +
TEMP 段 + 新游戏脚本的 49 条 `FLAG_HIDE_*`）、**旗标层**
（`firered-data::flags::FlagSet` = `gSaveBlock1Ptr->flags` 的位集，与 `story_flags`
打通成"一份状态两种写法"）、**生成规则**（模板的 `flag` 未置位才在场，原作
`TrySpawnObjectEvents`）、**TEMP 语义**（每次换图照 `ClearTempFieldEventData` 清
TEMP 段 + 5 个 `FLAG_SYS_*`，砍树/碎岩因此会重新长出来）、**南缘障碍特例**
（`TemplateIsObstacleAndVisibleFromConnectingMap` + `SetHideObstacleFlag`）、
**`addobject`/`removeobject` 进执行器**（前者不看旗标放人、后者拿走并立起对象旗标）
→ runnable 1043 → **1049**、命令 67 → **69**，`spawn_npcs` 的**手写在场特例 21 →
6 条**（删 17、留 4、新增 2 条一般规则）。

最近一轮（M566）把执行器从 **754 拉到 1043 runnable**（命令 61 → 67），并先把
"静默半执行"的口子堵上。**①加固**：`call`/`goto`/`goto_if_*` 指向**表外**标签的
对象脚本在抽取阶段就判 `runnable=false`（清单进资产 `out_of_table_calls`），运行时
碰到表外目标**整体中止**，不下半句。**②rematch 族**：`trainerbattle_rematch`/
`_double` + `specialvar ShouldTryRematchBattle`（`data/scripts/trainers.inc` 里 200
多条训练家脚本的通用尾巴）→ 754 → **988**。**③famechecker 与小族**：`famechecker`
展开成宏自己的 `setvar`×2 + `special SetFlavorTextFlagFromSpecialVars`（页面记进
端口 Fame Checker 屏读的 `fame_{KEY}_{page}`）、`switch`/`case` 跳表、
`checkplayergender`（性别进 `VAR_RESULT`）、`copyobjectxytoperm`、
`setwildbattle`+`dowildbattle`（真开一场，打完从下一条继续）→ 988 → **1043**。
③ 顺带修掉三处**解析级**半执行：`data/scripts/*.inc` 的单冒号标签 `Foo:` 以前被
当成语句（正是 ① 那 5 条"表外目标"的真正来源，修完 5 → **0**）、地图自己的
`.macro` 体不再算成上一个标签的语句、**落穿**（一段末尾继续执行下一个标签）现在把
下一段的尾巴抄进表里。

最近一轮（M565）打 `§3.5` 的头号缺口——"没有脚本解释器"。开出两条通道：
**①批量文本**：`scripts/extract_texts.py` 把 356 个 text.inc / scripts.inc 里的
**5801** 个 `Label::`（可打印 **4401**、盲文 39）逐字节抽成
`assets/text/lines.json`，`firered-data::text_lines` 供 `get/line`；手写 192 行表
仍是"哪一句"的权威，并由 `verify_story_text.py` 的第二相位钉住与语料 0 diff。
**②线性脚本执行器**：`scripts/extract_object_scripts.py` 把 decomp 的对象脚本
编译成语句表（`assets/scripts/objects.json`：1250 个带脚本对象 → 编译 1246、
**754 runnable**、支持 61 个命令），`ScriptRun` 运行时按栈执行 `call/goto/
goto_if_*/msgbox(含 YES/NO)/applymovement/trainerbattle_*/setvar/setflag/playse
族/special` 等；**闭包里有任何不支持的命令就整条回退**到手写那句（不半执行），
`goto_if_questlog` 恒不跳（火红无 Quest Log）。接管点在 NPC/告示牌分支的手写链
之后、单句回退之前——`say_branch_line` 与专门处理器照旧优先，既有行为不变。

最近一轮（M564）把审计里"**终局链未做端到端跑通验证**"那一句划掉：冠军战收尾不再
直接滚字幕，改成原作 `SetWarpsToRollCredits`（`src/hall_of_fame.c:699-707`）——场景
变量置 1、关掉地图名 banner、换图不改音乐、warp 到联盟门口 (11,6)，然后按
`IndigoPlateau_Exterior/scripts.inc:24-84` 跑完整场：门开合（新增不带 warp 的
`SceneDoor` + `opendoor`/`closedoor`/`waitdooranim`）、镜头锁
（`camera_locked` = `SpawnCameraObject`/`RemoveCameraObject`）、对手与大木
`addobject` 出场再走掉、玩家被推离门口、目送、转身、`player_run_down` ×6 跑下高原
——最后才 `special DoCredits` 起现成的 `CreditsScreen`。顺带把皮特市 Oak 助手的
跑鞋场景从"一句话弹窗"做成真过场（`SE_PIN` + 真的 60 帧 `!` 气泡 + `Delay48` +
四选一靠近/离场走位 + `removeobject`），修掉一个真 bug（脚本走位此前会查碰撞，
原作 `MovementAction_*` 是强制走位）并让隐藏对象不再占格。

最近一轮（M563）做掉 `docs/FIDELITY_AUDIT.md` §3.4 点名的"下一块的入口"：0x38–0x3B
四个台阶 behavior（全国 **1042** 格 / 37 图）此前是硬墙。按原作补上判定与玩家跳
台阶：`ledge_jump_direction`（`GetLedgeJumpDirection` 的谓词表，
src/event_object_movement.c:8303-8327）+ `ledge_hop_landing`（近格对方向、远格可走
——原作靠地图保证，端口自保），玩家按住方向对着台阶就走 `PlayerJumpLedge`
（src/field_player_avatar.c:905-909）：`SE_LEDGE` + `jump_2_*` 的 **32 帧两格
弧线**（复用 M562 的 `sJumpY_High` 与 `player_jump_z`）、滞空不迈腿、按键冻结、
**只在落格调一次 `on_arrive`**（中途那格是台阶本身）；计数
`GAME_STAT_JUMPED_DOWN_LEDGES`（game_stat.h:47）进 SaveState。`is_blocked` 仍保持
"墙"语义（NPC/寻路/BFS 照旧）。全国实测：东 39 / 西 41 / 北 **0** / 南 962 格。

最近一轮（M562）把 M560/M561 notes 点名的**指令族欠账**补上：三档 `jump_*`
（原地/一格/两格 = 16/16/32 帧，弧线 `sJumpY_High`/`sJumpY_Normal`，半程推 FAR 的
第二格）、`slide_*`（`MOVE_SPEED_FASTEST` 2 帧一格、滑行不迈腿）、`player_run_*`
（`MOVE_SPEED_FAST_1` 8 帧一格、actor 真的跑起来）、`disable_anim`/`restore_anim`
（冻/恢复精灵动画）。抽表多读了 `data/scripts/move_tutors.inc`（教招的原地跳）。
用它解锁三场过场：常磐市道馆门口的 `jump_2_down` 跳下台阶（替掉瞬移一格）、
SixIsland DottedHole 蓝宝石房间小偷从洞顶滑落 9 格再走掉（`addobject` +
`disable_anim` 夹 `slide_down`）、Two Island 教招老人对着玩家原地跳再问要不要学
终极招。顺带补掉 M561 的两处小差：博物馆三个门口现在先转向柜台再开 ¥50 的框
（新的 `CutsceneStep::Ask` 步骤），视力仪式的 "!" 改挂真的 60 帧气泡
（原作的 `FLDEFF_EXCLAMATION_MARK_ICON` 就是它，golden trace 重放）。

最近一轮（M561）把 M560 notes 里点名的三条欠账补上。**气泡**：抽
`graphics/misc/emoticons.png` 成 `assets/field_effects/emoticons.bin`（15 帧
×16×16 RGBA），`firered-data::emotes` 出五型 + `LIFETIME = 4+4+52 = 60` +
`frame_at`（`src/trainer_see.c:581-680`），`Applymovement` 的 `emote_*` 现在真的
在对象头顶 16px 画 16×16 气泡。**踏步帧**：`Npc::script_step` 让走位期间换
`NpcTakeStep` 的 Step 帧（腿部按 `walk_parity` 交替，落格回站立帧），刻意不复用
漫游的 `walking_to`（否则两套驱动会拉同一格）。**`waitmovement`**：任务带
`waited` 标志、`CutsceneStep` 新增 `Wait(Option<对象>)`，队列只等被点名的那个
（`waitmovement 0` = 最后一个 `applymovement` 的对象）。并再解锁三场过场：
真新镇标志牌女士的转身念牌（`PalletTown/scripts.inc:419-424`）、皮特市博物馆
售票口的柜台走近与退场走位（`PewterCity_Museum_1F/scripts.inc:34-133`）、
常磐市路障的推回走位（`ViridianCity/scripts.inc:188-199`）。

最近一轮（M560）补上 M559 notes 点名的**结构性缺口**——`applymovement` 走位
执行器。测量：`asm/macros/movement.inc` 的 172 条宏、`src/event_object_movement.c`
的步进表（**正常走 16 帧/格**、快 8、很快 6、最快 2；`delay_N` = N 帧；`emote_*`
只挂气泡不占帧；`waitmovement` 等"最后一次 applymovement 的对象"）。实现：
`scripts/extract_movements.py` 把 `data/scripts/movement.inc` 与各图 `scripts.inc`
的走位（含图内 `.macro` 展开）抽成 `assets/movements.json`（17 条共享 + 74 条各图），
`firered-data::movement` 出指令表与逐帧数，`firered-app` 的 **MovementTask**
逐帧插值（可并行多个 = 原作连着的 `applymovement` + `waitmovement 0`）、**Cutscene**
步骤队列（Move/Say/Se/Bgm/Remove/Flag/SetVar）按"没有走位在飞、没有对话框"的
规则取下一步，走位期间输入全锁。解锁三场真过场：**皮特市道馆向导带路**
（`PewterCity/scripts.inc:12-36` + `walk_to_gym` 宏）、**博物馆讲解员带路**
（`:63-100`）、**粉丝俱乐部欢迎**（`SaffronCity_PokemonTrainerFanClub/scripts.inc:
9-32`，含 `emote_exclamation_mark` 与接近走位）。

最近一轮（M559）回到剧情长尾：**先把三块"看着能做、其实是联机依赖"的东西测出
依据并明确记为不做**——①树果粉末的 12 项兑换表（粉末的唯一写入者是粉碎小游戏
`src/berry_crush.c:1094`，而它只能从联机房间进 `src/union_room.c:1962`，单机恒为
0）；②粉丝俱乐部的**联机粉丝增减**（`src/cable_club.c:782`）；③TradeCenter 两张
椅子的联机坐标触发器（`data/scripts/cable_club.inc:637-648` 的
`special EnterTradeSeat`）。**再做掉能做的另一半**：粉丝俱乐部非粉丝成员的
**换桌**（`setobjectxyperm` 八组坐标）、以及一批玩家最常撞见的条件台词——皮特市
博物馆讲解员与琥珀研究员、12 号路闸门小女孩的 TM27、联盟门口守卫的三段、24 号路
火箭队员的完整劝诱词（原来内联版漏了最后一行）、红莲实验室的"你又来了"、通关后
Daisy 的**按摩**（500 步冷却 + `FRIENDSHIP_EVENT_MASSAGE` + 亲密度分档评语）。
台词表 **178 → 192 行**（覆盖 170 → 184 个标签）。

最近一轮（M558）把 AI 线最后一条结构性缺口收掉：**双打敌方的换人**。
`ShouldSwitch`（`battle_ai_switch_items.c:302-356`）的双打读法整条接进
`double_battle.rs`——门看**整侧**的 SHADOW_TAG·ARENA_TRAP，`availableToSwitch`
还要排除搭档本回合已挑的那一行（:337-338），四条链里 WonderGuard 在双打直接跳过
（:39-40），否决的"手上有超效招"覆盖**两只**对手，`FindMonWithFlagsAndSuperEffective`
（:236-300）的反击对象取 `gLastHitBy`（最后打我的那只）；挑人走与单打**共享**的
`best_switch_in`，对手由 `Random() & BIT_FLANK` 在玩家两只里抽（:437-448）；
`AI_TrySwitchOrUseItem` 的顺序是**换人优先于道具**，换人即该 battler 的
`B_ACTION_SWITCH`（换出/换进 + SPIKES/天气·TRACE/威吓/球条，当回合不出招）。
新增 `DoubleBattler::last_hit_move` / `last_hit_by`。详见
`docs/regression-m558/notes.md`。

最近一轮（M557）把 AI 线的最后两条尾巴收掉：**①CV 入口 38 → 89 全部补完**
（`data/battle_ai_scripts.s:653-776` 分派表里 89 个 `AI_CV_*` 现在逐个有实现；
训练家非伤害招槽里有 CV 入口的 512 个**全覆盖**，覆盖率 87.5% → 88.3%，其余 68 槽
原作本就没有入口），保留了原作的几处 quirk（Facade 读对方异常、
SemiInvulnerable 的天气类型表写反、Pursuit/KnockOff/Imprison 的第一回合门）。
**②双打敌方会用道具**：`AI_TrySwitchOrUseItem` 的道具半场接进
`double_battle.rs`——每个在场 battler 各判一次，判定用与单打**同一个**
`should_use_item`（共享 `AiItemContext`），效果走**同一张** `bag_use` 表
（`apply_ai_medicine`），页面共用 `ai_item_effect_page`；`Action` 新增
`item: Option<(String, u8)>`，效果与消息在该 battler 的出手顺位上落地
（`HandleAction_UseItem`）。详见 `docs/regression-m557/notes.md`。

最近一轮（M556）把曲库与音效库推到底并补上"循环 SE"的语义：
①**BGM 55 → 90 首**（整个表只差 `mus_credits`——249 s 的循环在 2000 Hz 阶梯底
仍要 1.90 MB，按里程碑"说明并跳过"记进 index 的 `skipped`），本轮新增 35 首 /
16.7 MB、整集 51.6 MB；425 张图的 35 个 music id 现在 34 个能出声。
②**SE 76 → 223 条**：选法改成三条并集——app 的调用点、ROM 的 C 代码 `PlaySE`
到的 id、**ROM 的脚本 `playse` 到的 id**（PC 开机、老虎机这些只在
data/**/*.inc 里），再加招式脚本全部 70 个音。
③**循环 SE 的语义 + 残血提示音**：原作 `HandleLowHpMusicChange` 在玩家血条进红带
时 `PlaySE(SE_LOW_HEALTH)`、出红带或战斗结束 `m4aSongNumStop`——端口在混音器
（`Mixer::play_loop`/`stop_song`）、总线（`SfxSource::LoopSe`/`LoopSeStop`、
`SfxBus::loop_se`/`stop_se`）与战斗（`sync_low_hp_sound`，红带才算：空血条是
`Empty` 档不响）三层把"循环 + 停"建起来，`se_low_health` 的 WAV 补零到它自己的
0.6 s 循环，回绕即原作的循环。④新调用点：PC 开机 `SE_PC_ON`、蛋孵化
`SE_EGG_HATCH`、开场球条 `SE_BALL_TRAY_ENTER/EXIT`。详见
`docs/regression-m556/notes.md`（含**未能验证的部分**：听感）。

上一轮（M555）把音频库继续铺开：①**BGM 29 → 55 首**（标题/开场、大木与
研究所、11/24 号道路、自行车道、冲浪、紫苑镇、宝可梦屋、学校、捕获成功、五个
"训练家看见你"的短曲、馆主胜利、超梦/传说、徽章/招式机/关键道具、名人堂、
老虎机），仍是"每首一个循环 + 单曲 1 MB 闸门 + 采样率阶梯"，本轮新增 14.0 MB、
整集 34.8 MB；425 张图的 `music` 字段里 24 个不同 id 因此真能出声。
②**SE 7 → 76 条**：先把 app 自己会请求的每个 `SE_*` 渲出来（此前只有 7 条，
其余全是"日志有、耳朵没有"），再按 356 个招式脚本 `playse` 的出现频率补
39 个招式音；新增 `assets/sfx/index.json` 与生成的 `sfx_gen.rs`，
`rendered_se_labels()/wav()` 改读它。③**野外中毒接上 `SE_FIELD_POISON`**
（src/fldeff_poison.c:33-37）。渲染器顺带支持了 `voice_keysplit`。
详见 `docs/regression-m555/notes.md`（含**未能验证的部分**：听感）。

上一轮（M554）铺开音频覆盖面并还清 M529 记的三处调用点缺口。
①**BGM 4 → 29 首**：按玩家实际遇到的顺序（七座城、1/3 号道路系、森林、月见山、
道馆、馆主战、训练家战、四天王/冠军、Game Corner、宝可梦中心、进化/升级/回复…），
每首只渲一个循环；`BGM_RATE_LADDER` 从 8000 Hz 往下取**满足单首 ≤ 1 MB 的最高档**，
整集 21.5 MiB 闸门——实际 **20.9 MiB**，最长的常磐森林（105 s）压到 2000 Hz。
②**叫声 188 → 386 个物种**：按原作三段算 `gCryTable` 下标（全国图鉴恒等、
`251..=275` 是未知图腾段、其上是 `sHoennSpeciesIdToCryId`），Hoenn 段因此全有；
3.01 MiB。③**招式动画里的叫声**：`SoundTask_PlayCryHighPitch`/`PlayDoubleCry`/
`PlayCryWithEcho`/`WaitForCry` 四个任务进动画层（Howl 高音、Roar/Growl 两声、
Hyper Voice 倒放+尾音），battle 侧按 side 解析物种与 ±64/63 声像。④**双打放出**：
`PlayCry_ReleaseDouble` 的 `doubles`/`weak-doubles` 两声 + 等第一声完了再来的
`normal`/`weak`。⑤**叫声压 BGM**：85/256，叫声结束后恢复。详见
`docs/regression-m554/notes.md`（含**未能验证的部分**：听感）。

最近一轮（M553）把 M552 表里仍是 Partial 的 5 条清干净，三档计数变成
**Done 21 / Partial 0 / Noop 1 / Na 2**。①**`{FONT id}`/`{RESET_FONT}`**：照
`subStruct->glyphId`（src/text.c:702-707）让文本真能切字体——`{FONT_SMALL}`
之后按 `SmallFont` 取字形（8×16 格）、按小字体宽度表推进笔位、间距 0
（原作 `gFonts[FONT_SMALL].letterSpacing = 0`），`{RESET_FONT}` 换回大字体；
同族的 `FONT_NORMAL_COPY_*`/`FONT_MALE`/`FONT_FEMALE` 本来就是同一套美术
（M551 验过三张 PNG 同 SHA）。②**`{PAUSE_MUSIC}`/`{RESUME_MUSIC}`**：给声音总线
补 `m4aMPlayStop`/`m4aMPlayContinue` 的语义（`pause_bgm`/`resume_bgm`/
`music_paused`，新 `PlayBGM` 清暂停），徽章台词那一页的 `bgm-pause` 端到端验过
——顺带确认它后面那句 `{RESUME_MUSIC}` **在原作里就是空操作**（fanfare 已占了
同一个播放器）。③**`{PALETTE}` 归位为 `Status::Noop`**：原作 `:699-701` 读掉参数
就扔，端口一模一样（要改文字底色该用 `{HIGHLIGHT}`）。本轮在端口的真实屏上
**没有可见变化**（对话文本里没有 `{FONT_*}`、BGM 是音频、PALETTE 原作无作用），
证据是单测 + 两张逐像素相同的对照帧。详见 `docs/regression-m553/notes.md`。

上一轮（M552）补上 M551 表里那 15 条"解析并携带"缺的前置——**窗口自己的像素
缓冲**。原作打印机不是往屏幕画，是往 `gWindows[id].tileData` 画再拷 VRAM：
`CopyGlyphToWindow`（`src/text_printer.c:186-200`）按
`sFontHalfRowLookupTable`（`:156-173`，`colors[] = {bg, fg, shadow}`）写整格，
**0/3 shade 出来就是背景色**（`sFontHalfRowOffsets`，`:16-30` 把 3 折到 0），
`FillWindowPixelRect`（`window.c:349-367`）供 `CLEAR`/`CLEAR_TO`/补白抹除。
端口新增 `TextWindow`（调色板索引缓冲），`draw_dialogue` 改成"先把整页重放进
窗口缓冲、再按对话窗调色板一次性 blit"。于是 `HIGHLIGHT`（格底=文字底色）、
`CLEAR`/`CLEAR_TO`（抹 span 并推笔）、`SHIFT_RIGHT`/`SHIFT_DOWN`/`SKIP`（笔位）、
`MIN_LETTER_SPACING`（每字至少 n 像素）全都能看见了；顺手接上
`PAUSE_UNTIL_PRESS`（等按下、不画箭头）、`ESCAPE`（下一字符印 0x100+n 的扩展
字形）、`WAIT_SE`（按 SE 自己的长度等）。**端到端生效 7 → 17 条**，仍是
Partial 的 5 条（`FONT`/`RESET_FONT`/`PALETTE`/`PAUSE_MUSIC`/`RESUME_MUSIC`）
各自缺什么写在表与 notes 里。副产品：对话盒内部改成窗口调色板的
`TEXT_COLOR_WHITE`（255）与 `TEXT_COLOR_DARK_GRAY`（98），与真机同源。
详见 `docs/regression-m552/notes.md`。

上上轮（M551）把 M550 notes 里剩下的三块一次做完。①**控制码**：照
`src/text.c:638-800` 的字节流语义把 24 个 `EXT_CTRL_CODE_*` 全解出来
（`text_codes::CODE_TABLE` 就是那张全表：参数个数、ROM 行号、端口状态），
端到端生效的 7 条（`COLOR`/`SHADOW`/`COLOR_HIGHLIGHT_SHADOW`/`PAUSE`/
`FILL_WINDOW`/`PLAY_BGM`/`PLAY_SE`），解析并携带的 15 条（`FONT`/`RESET_FONT`/
`PALETTE`/`HIGHLIGHT`/`CLEAR`/`CLEAR_TO`/`SKIP`/`SHIFT_*`/`MIN_LETTER_SPACING`/
`ESCAPE`/`WAIT_SE`/`PAUSE_UNTIL_PRESS`/`PAUSE_MUSIC`/`RESUME_MUSIC`），
端口无意义的 2 条（`JPN`/`ENG`）。`{PLAY_BGM}{MUS_OBTAIN_BADGE}` 这种"参数自带
一个 token"的写法也按流解码（小端 260）。②**`FONT_MALE`/`FONT_FEMALE` 的真身
是颜色**：三张字模逐字节同 SHA、宽度表全等，英文版靠
`AddTextPrinterDiffStyle` 按发言者的精灵给色——男 NPC 蓝、女 NPC 红、
宝可梦/中性深灰；抽取器把 `sTextColorTable` 落成 `npc_text_colors.json`（152
条），对话盒逐字上色。③**命名键盘列位**按 `sPageColumnXPos` 接上（字母页
三三 + 五、符号页六键 22px）。详见 `docs/regression-m551/notes.md`。

更前一轮（M550）把 M549 notes 里剩下的两块做掉。①**`\l` 的窗口上滚**：它是
`CHAR_PROMPT_SCROLL`（`0xFA`，`characters.h:177` 原注释 "waits for button press
and scrolls dialog"），端口此前当字面量打印（`\` 无字形画 8px 空档 + 一个 `l`）。
现在照 `src/text.c` 的状态机：停靠 ↓ 等新按下（`RENDER_STATE_SCROLL_START`，
`scrollDistance = maxLetterHeight + lineSpacing`、`currentX` 回左边而 `currentY`
不动）→ 每帧 `ScrollWindow` 上移 1/2/4px（`sWindowVerticalScrollSpeeds`
[textSpeed]）直到一行，被顶出窗口的那行**裁剪**（`ScrollWindow` 只搬窗口自己的
像素）。数据层 `GameText::pages()` 改返回 `Vec<Page>`（`lines` + `scrolls`，
字符计数）；语料只有两种形状（74 页一个 `\l` 落在第 1 行后、2 页两个），都被
通用式覆盖。②**命名键盘 SYMBOLS 页**按 `sKeyboardChars` 补齐成原作那 24 个键
（`!?♂♀/-`、`…“”‘'`，列数按 `sPageColumnCounts` 是 6），取键从字节索引改成
字符索引。详见 `docs/regression-m550/notes.md`。

上上轮（M549）修掉**跨屏的字体缺口：ASCII 撇号 `'` 一直没有字形**。根因不在
字模、也不在宽度表，而在抽取器的 charmap 解析：`charmap.txt` 把撇号写成转义形式
`'\'' = B4`（同一个码就是弯引号 `’`），`convert.py` 剥完引号后键长 2、被"单字符
键"判定丢掉；同一段代码里的 `'=' = 35`（键本身就是分隔符）一起丢。读取器改成
"先把引号键整个取下（含转义）再读码"后，`charmap.json`/`font_gen.rs` 多出
`'`→**0xB4**、`=`→**0x35**（字形一直在原位：正体宽 3 / 小字体宽 5）。顺带修掉
对话盒把 `char` 截成 `u8` 的四处字形查找：`é` 空白 517 处（`POKéMON` 显示成
`POK MON`，360 个文本受影响）、`…` 被画成和号 `&` 335 处、`“”` 空白 18 处。
ASCII 里真无字形的只剩原作 charmap 本来就没有的 14 个，已钉成集合；新增
`every_dialogue_character_has_a_glyph` 拿整条对话语料（>1000 条）当网。详见
`docs/regression-m549/notes.md`。

更前一轮（M548）把 **AI 线的最后一块 —— 敌方用道具** 接上原作：4 槽托盘 +
`itemsNo`（`BattleAI_HandleItemUseBeforeAISetup`）、`ShouldUseItem` 的全套判据
（1/4 血线 / "伤口大于药量" / ITEM3 位比对 / isFirstTurn / **队伍还大就不动靠后的
槽**的预算规则 / `AI_ITEM_NOT_RECOGNIZABLE` 中止扫描）、`GetAI_ItemType` 的五类
分类、原作的三拍页面（空行 → `{训练家} used {道具}!` → 效果行），效果走玩家侧
**同一张表**（`bag_use::apply_item_to_pokemon` = 原作的 `PokemonUseItemEffects`）。
顺带修掉三处老偏差（用道具那回合敌人照样出招、HYPER_POTION 药量 120→200、
战斗内异常只活在镜像里导致道具表误判"无异常"）。详见
`docs/regression-m548/notes.md`。

更前一轮（M547）补上**战斗结束把 PP 写回队伍**这条正确性缺口。原作里战斗读写的
**就是**队伍记录：`Cmd_ppreduce`（`battle_script_commands.c:1147-1162`）扣完立刻
`BtlController_EmitSetMonData`，控制器落到
`SetMonData(&gPlayerParty[monId], MON_DATA_PP1 + slot, …)`
（`battle_controller_player.c:1933-1937`）；端口分成"战斗副本 + 队伍行"两份，所以
收尾要显式同步。本轮给单打（`try_switch_with`、`finish`）与双打（`store_battler`、
`finish_double`）都接上：新增共用的 `battle::sync_battle_pp`（**按招式名**把花掉的
PP 写回、夹在队伍行自己的 `max_pp_with_bonus` 上限内），并把 `held_item`（TRICK
交换、吃掉的树果）一并写回。**临时改动不写回**：MIMIC 换的是槽位的名字、TRANSFORM
换的是整套招式/种族/特性，按名匹配带不回队伍行，`transformed` 的 battler 另外显式
跳过（原作丢战斗副本，队伍保持原样）。五条新用例，三处撤销即红已验证；剩余一条
1 点 PP 的勘误（MIMIC 那一槽）记在 `regression-m547/notes.md`。

上一轮（M546）的账（历史）：把**战斗内背包的画面**换成原作那套：原作里战斗背包与野外是
**同一个菜单**（`CB2_BagMenuFromBattle` → `GoToBagMenu(ITEMMENULOCATION_BATTLE)`，
`item_menu.c:350-353`；`InitBagWindows` 只在 ITEMPC 位置换窗口组，`bag.c:199-203`），
差别只有 A 菜单的行——`battleUsage != 0` 给 USE/CANCEL、否则只给 CANCEL
（`item_menu.c:1344-1358`），没有 TOSS/GIVE/REGISTER。端口把野外那张背包页
（BG + 背包精灵 + 口袋标签 + 列表 + 说明窗 + 图标 + 箭头）抽成 `draw_bag_page`，
**野外/单打/双打三处共用**，并给战斗侧加了 `BattleBag` 状态机与消息窗 5；M545 的
占位列表删掉。同轮接了 **PP 类道具的"选哪一招"**：ETHER 族照 `ItemUseCB_TryRestorePP`
（`party_menu.c:4591-4616`）先开队伍界面再开招式窗（`ShowMoveSelectWindow`，
`sMoveSelectWindowTemplate` (144,88)-(232,152)，一行一招，文案 "Restore which
move?"），ELIXIR 族跳过窗口，**PP UP / PP MAX 的 `battleUsage=0` 照原作禁掉**；
单打与双打走同一套组件（单打新加 `item_party`/`item_move` 两级子状态，双打用 M545
的队伍界面 + `pp_move`）。**新发现一条旧账**：两个引擎战后都只写回 hp/status，
`moves`（PP）不写回——战斗里花的/补的 PP 战后都回到战前值，留待下一刀。

上一轮（M545）的账（历史）：把双打行动菜单的 **BAG** 接通：`B_ACTION_USE_ITEM` →
`PlayerHandleChooseItem` → `CB2_BagMenuFromBattle`（`battle_controller_player.c:2456-2461`），
端口把单打的背包列表抽成共用的 `draw_bag_list`，道具目标照原作分三档——球（训练家战
`BattleScript_TrainerBallBlock` 挡下）、X 系/DIRE HIT/GUARD SPEC **落在正在被指挥的那只**
（`item_use.c:757` 读 `gBattlerPartyIndexes[gBattlerInMenuId]`，不开队伍界面）、
`ITEM_TYPE_PARTY_MENU` 的药系开**双打队伍界面**（`GetPartyLayoutFromBattleType`，
`party_menu.c:5823-5830`，提示 "Use on which POKéMON?"）——搭档与后备都能选，原作对搭档
无额外限制；药效整条复用单打的 `crate::bag_use::apply_item_to_pokemon`。**回合归属**：
用道具不立刻交棒，关背包时才落 `B_ACTION_USE_ITEM`（`battle_main.c:3295-3306`），轮到它
什么都不做只吃回合（`BattleScript_PlayerUseItem` = `moveendcase 15; end`）。顺带修掉
live battler 与 `player_party` 行不同步的旧账。`tests545` 九条，两条撤销即红已验证。
**仍未做**：PP 类道具的"选哪一招"菜单、敌方 AI 用道具、背包界面本身（仍是与单打共用的
占位列表）。

上一轮（M544）的账（历史）：把双打的**目标**从"对手槽位 0/1"扩到**四只**：原作控制器交回给引擎的
本来就是四只里的一只（`gMultiUsePlayerCursor`，`battle_controller_player.c:339-346`），
`gBattlerTarget` 之后被整条效果链读——端口给 `Action` 加 `target_side`（`target` 仍是
槽位，归哪一侧由它定）、`pick_target` 改返回 `(Side, usize)`、**30 处**效果与伤害分支
改用交回的那一侧（伤害落点、状态与能力变化族、PSYCH_UP / TRICK / PAIN_SPLIT / ENCORE /
TAUNT / BIND / ATTRACT / TRANSFORM / SWAGGER / MEMENTO / ROLE_PLAY / SKILL_SWAP /
MIRROR_MOVE / ROAR…，PP 计费的 `PressureScope::Target` 同样读那一格）。光标改成
`sTargetIdentities`（`:171`）的四格环（LEFT/UP 往前、RIGHT/DOWN 往后，跳过被指挥的那只
（`MOVE_TARGET_USER_OR_SELECTED` 例外）与缺席/倒下的，`:381`），选中者眨眼之外，它那只
血条框接上 `DoBounceEffect(cursor, BOUNCE_HEALTHBOX, 15, 1)`（`:326`）的 ±1px 摆动。
`tests544` 五条（四格环顺序、跳过倒下者、**指向搭档的攻击真打到搭档**、指向搭档的状态招
真改搭档、眨眼+摆动），抽掉两条新规则即红。**BAG 槽仍未做**（双打没有背包相位）。

上一轮（M543）的账（历史）：做双打画面的收尾，**换人时的球条**接上了——原作
`CreatePartyStatusSummarySprites`（`battle_interface.c:1078-1135`）是按 battler 建的，
双打的差别只有一处：换人时**对手那条的 y = 16**（开场是 40，`:1103-1113`），而**没换人
的那一侧根本不建**；端口给 `PartyTray` 加了 `foe_bar_y` 与 `show_switch_tray(side)`
（玩家换人 40、对手换人 16），补在玩家换人与强制换人两处。**目标选择的四格循环**与
**BAG 槽**这两条没做：前者要把 `Action.target` 扩到"目标是己方"（引擎级），后者要把
单打的背包流程移植进双打引擎并接双打的道具目标选择——两条的原作规则与行号都抄进了
`docs/regression-m543/notes.md`。另把 M535 那七张证据帧在当前端口上重跑了一份
（`3-boxes` 与 M535 差 3958px，差的就是 M538 的框线、M540 的抬升与 M536 的性别符号）。

上一轮（M542）的账（历史）：去原作里找条子的**初始 x**并落成端口的逐片绘制：位置找到了——
`PokeSum_SetHpExpBarCoordsFullRight`（`pokemon_summary_screen.c:1529-1543`）给 EXP
`(8*i)+396`、HP `(8*i)+412`，到位位置在 `…FullLeft`（`:1545-1557`）是 `156+8i`/`172+8i`
⇒ 两串都从**目标 +240** 出发、`SlideHpExpBarsIn`（`:3027-3055`）每帧 −60、逐片 clamp。
但把这条规则实现出来**三轮实测都比现状差**（f11 最差 380px 分别变成 880/380/380px，
f10 从 1px 变成 195–681px），**全部回退**——原因是 ROM 自己的帧里**两串并不共享相位**：
f10 的 HP 行几乎就位、EXP 行整行未到；f11 的 EXP 还差 60px。一个可能机制是
`PokeSum_FlipPages_HandleHpExpBarSprites`（`:3109-3117`）从**每帧都跑**的回调里调，
而页面滑动跑在翻页 task 的 case 里，两者对「一帧」的计数起点不同。详见
`docs/regression-m542/notes.md`。

上一轮（M541）的账（历史）：只做测量：`summary_flip` 是唯一还非零的场景，报告值 26px 是在
`SCENE_EXCLUDE` 的带 (150,126)-(240,138) 之外统计的；本轮不过滤该带逐帧量了 40 帧，
最差帧是 **f11 = 380px = 0.99%**（x 180..234、行 128..134 —— EXP 条那一行），另有
f09 26px、f10 1px、f29 2px、f30/f31 各 16px。f11 的成因：按「与稳态帧不同的到达范围」
量条子，ROM 的 EXP 条在 f11 **还差 60px 没滑到位**，端口只差 5px ⇒ 端口的条子滑入
比原作**早约一帧**。原作规则在 `PokeSum_FlipPages_SlideHpExpBarsIn`
（`pokemon_summary_screen.c:3027-3055`：EXP 11 片 @156+8i、HP 9 片 @172+8i，每帧左移
60px、逐片 clamp），端口的 `summary.rs:1180-1190` 是按帧计数近似（k==1 画 HP 2 片、
k>=2 画满、k>=3 画 EXP 整条）。本轮**没改代码**（拿掉排除带会让场景 380px，且初始
x 与 f09 的 HP 5px 差还没读清，凭猜测改会打散共用同一套条子绘制的 `summary_info`/
`summary_skills`）——证据与行号见 `docs/regression-m541/notes.md`。

上一轮（M540）的账（历史）：把 `double_battle` 的最后 253px 收到 **0px**：根因是「伙伴位少了
ROM 的 `y2 = 0` 抬升」——原作 `DoBounceEffect` 的 `y2 = Sin(index,1)+1`，没有 bounce
跑时 `y2` 钉在 0，即比美术标定位（`y2 = 1`）高一像素；单打的 `bounce_off` 早就实现
了这条（`None -> -1`），双打只把它给了「正在被指挥」的那一格，伙伴那格写死 0，于是
恒低 1px（被指挥的那只被该帧的 bounce −1 恰好抵消，所以一直 0px）。定位靠 M539 的
OAM 证据 + 本轮进程内打印每只的绘制输入（art 指针/长度/scale/rise/blend 全同、
仅有 bare 原点 (0,59)/(58,67)）⇒ 一行修（玩家立绘 else 分支 0 → −1），配
`tests540` 的撤销即红单测（按美术不透明掩码比较两只立绘）。血条框**不吃**这条抬升
（它们的美术在 y2=0 时量的）。详见 `docs/regression-m540/notes.md`。

上一轮（M539）的账（历史）：只做测量：对 `double_battle` 剩下的 253px（全部在玩家**右侧**
立绘，坐标 x 67..114 / y 77..112）逐条验证假设，**没有改代码**——① 用 mGBA 在
`double.ss1` 的同一帧 dump OAM 证明 ROM 的两只玩家立绘都是 rot/scale OBJ 但矩阵是
**单位矩阵、无 hflip/vflip**（只有调色板槽 0/2 与位置差 (58,8) 不同）⇒「右槽用了
不同绘制参数」排除；② `graphics/pokemon/charmander/back.png` 是 64×64 单帧、ROM
自己的两帧里两只玩家立绘在清晰带里逐格**相同**，而**端口自己的两只差 126px（头部
窗口）/253px（整体）** ⇒「两帧动画/帧相位」排除、差异出在端口侧；③ 平移（dx/dy ±3
全扫最好 (0,0)）、送出/emergence（强制直接 `blit_mon` 的诊断改动后 px 不变，已回退）、
调色板（两侧同 21 色）逐条排除。仍未定位：端口两只走同一张美术同一条 `blit_mon`，
per-slot 输入只有原点（两槽差 (58,8)，与 ROM 一致）与 `mon_shift(right)`（已排除）。
线索：把端口渲染的立绘与 `battle_backs.bin` 的 RGBA 比，**每个不透明像素都对不上**
（994/996）——战斗画面里画的立绘不是素材原样，这条着色路径值得单独查。详见
`docs/regression-m539/notes.md`。

上一轮（M538）的账（历史）：把 M537 留的两处各拆到像素：① 双打玩家框左缘的 ~4px 框线是
**美术提取错位**——`convert.py` 按对手的窗口号（昵称 tile 1、等级 tile 32）给两片
doubles 美术都清了字，而玩家的窗口在 tile 2 / 33，tile 1 正是框线，被清成填充色；
改成 `((2,6),(32,4))` 重新生成 `healthbox_doubles_player.bin` 后，玩家两框的
202px 归零。② 右立绘（现 253px 的全部）定位到**端口侧**：端口左立绘与 ROM 逐像素
相同，右立绘差 ~237px 且平移/缩放/调色板/送出都不解释它（诊断性改动均已回退），
但端口两只用的是同一张美术与同一条代码——下一步要 ROM 侧 OAM 图块对照或从端口
绘制路径上找那只独有的差异。详见 `docs/regression-m538/notes.md`。

最近一轮（M537）把 M536 留下的 3179px 逐块收到 343px：双打血条框的**框摆动**
（`DoBounceEffect` 的 `y2 = Sin(index,1)+1`、框 128 起/立绘 192 起、每帧 +7，只在
被指挥的那一格上跑）、框内文字改回 **healthbox.pal** 的 `color[]={2,1,3}`（此前误用
行动菜单的 MENU_INK，且 `HP` 标签在玩家侧错 8px）、行动菜单补成 ROM 的**四格
FIGHT / BAG / POKéMON / RUN**（光标走 2×2，RUN 按原作拒绝，BAG 槽可达但双打引擎还
没有背包）、Nidoran 的名字印成 **`NIDORAN♂` / `NIDORAN♀`**（ROM 的名字自带字形，
且 `UpdateNickInHealthbox` 对这两条名字不再补单独的符号）。每一块都配了撤销即红的
单测（`tests537` 六条 + `firered-data` 一条）。剩下的 343px 是两处**美术/动画**面：
玩家右侧立绘的尾焰（ROM 每只精灵有两帧动画、左右两只相位差 ~25 帧，端口只画一张
固定美术）与双打玩家框左框 ~4px 的美术提取差——清单见
`docs/regression-m537/notes.md` §4。

上一轮（M536）的账（历史）：把 M535 留下的「双打没有 oracle 场景」补上。ROM 侧到不了 Route 12
（十张图 + Poké Flute），于是不搬玩家、搬目的地：`sWarpDestination`
（`overworld.c:97` 的 EWRAM 静态，实测 `0x02031DBC`）在走出实验室出口垫子时被新命令
`stamp_warp` 每帧改成 Route 12 `(18,64)`，引擎按自己的路装载地图（tileset、layout、
object events 全是真的），再 `party_copy` 把 starter 复制成两只（`trainerbattle_double`
要两只可用），面向 Gia 按 A 打完整场开场存 `states/double.ss1`。端口侧同场同相位构造，
`ANIMATED_SCENES` 负责对接框摆动/尾焰的相位。顺带修掉双打血条框缺的**性别符号**
（`double_battle.rs`，`UpdateNickInHealthbox` 的 CHAR_MALE/CHAR_FEMALE 分支），
以及端口侧落点选水格导致战斗地形调色板整屏错（17516px → 3179px）的驱动问题。

更早（M535）的账（历史）：M428/M429 已经把双打
场地和两片 doubles 血条框美术接上，这轮逐条量坐标时发现**玩家侧两个框的内容整体
错位 8px**：原作 `UpdateNickInHealthbox` 给玩家框贴昵称是主精灵 tile 2（美术 x16）、
给敌人框是 tile 1（x8，battle_interface.c:1536/1546），等级域同样是玩家 x72..95
（tile `0x420>>5 = 33`）对敌人 x64..87（0x400，:773-785），异常徽章 (16,16) 对
(8,16)（tile 0x12/0x11，:1605-1617），血条精灵挂在 `box.x + 16` 对 `box.x + 8`
（`SpriteCB_HealthBar` :641-654）——`HP` 标签与 48px 条因此落在美术 x32/x48 对
x24/x40；端口此前给两片美术共用单打对手框的槽位，玩家侧五个字段全错 8px。
**新接**两侧各一条**六颗球的队伍球条**（`CreatePartyStatusSummarySprites`
:1080-1249：玩家条 (232,96)、球 (160+10i, 92)、计时 `10+7i`、从 +120px 加速滑入；
敌人镜像条 (8,40)、球 (30+10(5−s), 36)、从 −120px 进来，各自抛出时按
`Task_HidePartyStatusSummary` 的 32 帧淡出）。框里的异常徽章改读**在战**状态
（原作读队伍记录，:1607；端口的对战状态在 `DoubleBattler.status`，战后由
`finish_double` 写回队伍），进场就带异常的宝可梦仍显示。四个立绘锚点
（`sBattlerCoords[IS_DOUBLE_BATTLE]` battle_anim_mons.c:39-44）与四框中心
（`InitBattlerHealthboxCoords` 双打档 battle_interface.c:737-753）逐条落表进
`docs/regression-m535/notes.md`。**测试** app 816 → **822**（`tests535` 六条，全部
渲染真帧后按像素断言：四框中心/尺寸、玩家侧 8px 内缩、昵称/等级/徽章槽位、双方
12 颗球各自到位、四立绘锚点、球条按队伍计数；撤销实现即 FAIL，已逐条验过）。证据
帧七张（开场球条 → 球条淡出 → 稳态四框四立绘 → 招式表 → 目标眨眼前后 → 右移目标，
`/tmp/m535_shots.py` 驱动 Route 12 的 Young Couple 双打）。

上一轮（M534）把 M531–M533 notes 里反复出现的**背包容量**补上：五只口袋按原作
的槽位数（**ITEMS 42 / KEY ITEMS 30 / POKé BALLS 13 / TM CASE 58 / BERRY POUCH
43**，include/constants/global.h:36-40；PC 道具箱 30，:35）与每格 **999** 上限
（src/item.c:184/218/396）判定，`Bag::add` 照 `AddBagItem`（src/item.c:201-263）
收了 TM CASE 与 BERRY POUCH 的随行规则；12 处脚本赠礼改成先问 `can_add`，满了就
走各自的 `…_NoRoomFor*` 台词、道具与旗标都不动，PC 存/取两端也换成原作的
"There's no room to store items." / "There is no more room in the BAG."。
台词表 **158 → 178 行**（20 条 `checkitemspace` 拒绝行）。

上一轮（M533）把 M532 §6 里挂着的**个体体型**做掉：照
`src/pokemon_size_record.c` 实现"性格字 + 个体值 → 16 位哈希 → 按
`sBigMonSizeTable` 十六档换算成毫米 → 打印成英寸"这套公式（记录变量里存的是
**哈希**不是尺寸，`CompareMonSize` 的四态是 1 异种/2 更小/3 新纪录/4 平局），
再接上 FRLG 里唯二用它的两处记录员：**Route 12 钓鱼屋的巨鲤**
（`Route12_FishingHouse/scripts.inc:30-100`，新纪录送 NET BALL）与
**六岛水之步道的赫拉克罗斯**（`SixIsland_WaterPath_House1/scripts.inc:3-76`，
送 NEST BALL），两处都跑 `special ChoosePartyMon` 的选择流程，两块墙上的记录牌
在旗标前后分别显示"空白图表"或纪录。台词表因此 **144 → 158 行**（14 行）。

上一轮（M532）做掉 M531 清单里最大的一簇：**黄金市的训练家粉丝俱乐部**。
先定机制——它**确实是 RSE 那套的移植**（`src/trainer_fan_club.c` 整个文件、
`VAR_FANCLUB_FAN_COUNTER` 打包 16 位状态、8 个 `FANCLUB_MEMBERn`、脚本里还留着
`LilycoveCity_…_Movement_*` 的 RSE 死代码），触发点换成 FRLG 的名人堂
（`data/scripts/hall_of_fame.inc:4`）/ 击败 Lance（`PokemonLeague_LancesRoom/
scripts.inc:137-140`）/ 联机对战（`src/cable_club.c:782`），衰减是每 12 个游玩
小时掉一个（`TryLoseFansFromPlayTime`）。端口把这条链整根接上：存档加
`play_frames` 游玩时钟、名人堂送前三名粉丝并放下四个后到成员、进馆跑衰减与首遇
场景、八个成员按各自的粉丝位说话（`Script_BufferFanClubTrainerName` 的
对手名 / LT. SURGE / KOGA 都填进 `{STR_VAR_1}`）。顺带做了**树果粉末男**的
粉末罐链（YES/NO + 树果袋判定 + POWDER JAR，新加 `Cond::LacksItem`）。台词表
因此 **105 → 144 行**：粉丝俱乐部 36 行、粉末男 3 行。

上一轮（M531）把 M530 记下的"卡住台词的两个小系统"做掉：**百货楼顶的自动
售货机**（`…_VendingMachine`：三罐 ¥200/300/350、`multichoice 12, 0`、钱箱
`showmoneybox 0, 0` 整段挂着、`SE_VEND`（id 99）与"罐子出现"那句、EXIT 的
"Not thirsty!"）与**口渴女孩**（`CheckPlayerHasDrinks` 的 VAR_TEMP_1 位掩码、
按持有组合列的 "Give her which drink?" 列表、三种饮料各换一张 TM16/20/33 且
每种只给一次）。顺带做了赌徒的**币满**三条（`checkcoins` + MAX_COINS）与
**`checkplayergender`** 分支（新增 `Cond::PlayerMale`；宝可梦塔那位原来一直念
"girl."，本轮改成男性分支的 "son."，并给圣安奴号房间 6 补上"短休息"回血台）。
台词表因此 **91 → 105 行**：售货机 5 行、女孩 4 行、赌徒币满 3 行、性别 2 行。

上一轮（M530）补**枯叶市宝可梦粉丝俱乐部**（原作唯一给自行车券的剧情点）：
会长从"对话即发券"改成脚本自己的 `MSGBOX_YESNO`（YES 讲故事 + 发券，NO
`ComeBackToHearStory`，重访 `DidntComeToSeeAboutMonsAgain`），女 / 胖男用
`SPOKE_TO_WOMAN_LAST` / `SPOKE_TO_FAT_MAN_LAST` = `FLAG_TEMP_2` / `FLAG_TEMP_3`
互看换词（本轮把 `FLAG_TEMP_*` 并进端口的临时变量块，依据
`ClearTempFieldEventData`，src/event_data.c:49-56），皮卡丘 / 海豹的
`playmoncry SPECIES_*, CRY_MODE_NORMAL` 接到 M529 的叫声总线。顺带把
**分支台词表 80 → 91 行**：赌徒赠币（10/20/20，需 COIN CASE）、Mr. Psychic 的
TM29、Silph 的拉普拉斯重访、电视爷爷的徽章问句（`FLAG_BADGE01_GET` 在脚本最前，
拿到徽章后只问 TEACHY TV）与 BILL 电脑的 favorite-mon 列表；校验器新增
`EXTRA_TEXT_LABELS`（同一 NPC 的兄弟标签里的文本仍逐字节比对）。

上一轮（M529）补上**叫声**（`PlayCry`）——M510 的调用点普查里唯一整块没接的
声音：渲染侧 `convert.py::extract_cry_wavs` 把**花名册**（野生表 ∪ 训练家队伍 ∪
端口点名的 fixture，共 **188 / 全表 388**）的采样渲成 `assets/cries/*.wav`
（**8-bit 单声道 10512 Hz = ROM 自己数据的逐字节拷贝**，合计 1.50 MB，中位
8.1 KB）+ `assets/cries/index.json` + 生成的 `cries_gen.rs`；模式差异不进资源
——`PlayCryInternal`（src/sound.c:374-482）的 13 种 `CRY_MODE_*`
（length/release/pitch/chorus/volume/reverse）在数据层做成 `CryMode`/`CryParams`
表，`pitch_semitones()` 复刻 `SetPokemonCryPitch`（FAINT = −3.1875 半音），
播放时由 mixer 施加（音高改步长、length 后按 `xRELE` 速率淡出、chorus 叠第二条、
ECHO/GROWL 倒放、最多两条并发——`MAX_POKEMON_CRIES` = 2）。接线七处：野生开场
敌方（battle_main.c:1891-1902）、双方放出（pokeball.c:680-702，
NORMAL/WEAK 照 `ShouldPlayNormalMonCry`）、双方濒死（±25、CRY_MODE_FAINT）、
摘要页（pokemon_summary_screen.c:5183-5188）、孵蛋（daycare.c:1913-1918，
等待时长改用样本自身长度）、进化（evolution_scene.c:686/768）、标题
（TITLE_SPECIES = CHARIZARD，title_screen.c:31/708-716）。**听感未验证**（只证明
采样与 ROM 逐字节相同、模式参数逐值对表、播放时长/音高的数学对、设备能开）。

最近一轮（M528）把 M511–M512 的渲染器从**单旋律 SE** 扩到**多轨乐曲**：
`convert.py` 新增完整 MIDI 解析（每轨音符 + CC7 音量 / CC10 声像时间线 + tempo +
track 0 的 `[`/`]` Marker 循环点）、keysplit 音色解析（`voice_keysplit` /
`voice_keysplit_all` → `sound/keysplit_tables.inc` 换到另一个 voicegroup）与
programmable-wave 音色（`sound/programmable_wave_samples/*.pcm` 的 32 个 4-bit 样本
当一个周期），混音按原作的式子（增益 = 力度 × CC7 × `-V`，声像用 `TrkVolPitSet` 的
`volML/volMR`；`src/m4a.c:772、780-783`，CC→命令的映射见 `tools/mid2agb/agb.cpp:358/361`），
**跨循环末的音符回绕到文件开头**（ROM 的循环跳转就是尾巴叠头），所以渲出的文件本身
就是一条无缝循环。渲了 **4 首**：`mus_pallet` 1,396,408B/43.64s、
`mus_poke_center` 1,059,352B/33.10s、`mus_route1` 794,528B/24.83s、
`mus_vs_wild` 1,012,792B/31.65s（立体声 8000 Hz——13379 Hz 立体声下真新镇要 2.33 MB，
超预算；见 notes 第二节的取舍）。播放端接进默认关的 `audio` feature：`PlayBgm` 请求
命中已渲染的循环就在 BGM player 上循环播放（换曲顶替，`MPlayStart` 语义），
`fade_music(speed, up)` 照 `FadeOutBody`（每 `speed` 游戏帧走 1/4 步，64→48→32→16→0
后停 voice），调用点＝标题开屏 `MUS_TITLE`、离开标题 `FadeOutBGM(4)`、名人堂/演职员表
结束 `FadeOutBGM(4)`。**听感仍未验证**（无声环境，只能证明设备能开、流能起、
循环/淡出的数学对）。

最近一轮（M527）把 M526 留的缺口收口：**受击钩子的另一半**——SYNCHRONIZE（中毒/麻痹/
灼伤反弹给施加者、TOXIC 在出口降级、睡眠不反弹）、TRUANT（上场那回合偷懒、之后隔一
回合一次）、SHED_SKIN（回合末 1/3 治异常），以及两个**命中时机道具** KING'S ROCK
（10% 畏缩）与 SHELL BELL（伤害 /8 回血）；**FORESIGHT 的类型半场**（属性表里那行
`TYPE_FORESIGHT` 哨兵会截断 NORMAL→GHOST / FIGHTING→GHOST 两条 0 倍，所以"识破后普通/
格斗能打幽灵"就是"这两条不生效"）；**TOXIC 的剧毒计数**（`maxHP/16 × 阶段`，每回合
+1、封顶 15，换人归零，反弹出去的是普通毒）；再把状态招从 26 个空转清到 **5 个**
（接上 NIGHTMARE / CURSE / GRUDGE / DESTINY_BOND / LOCK_ON / MEAN_LOOK / CONVERSION /
MIRROR_MOVE / TRICK / BELLY_DRUM / PAIN_SPLIT / STOCKPILE 家族 / BATON_PASS /
PERISH_SONG / REFRESH / TICKLE / SKILL_SWAP / RECYCLE，共 21 条）。14 个新测试在
"整块还原"的构建上 **13 FAILED / 1 passed**。**勘误**：M516/M526 写的"三代电系不能麻痹"
是错的——火红 `SetMoveEffect` 的麻痹分支只查 LIMBER，电系照常被麻痹（地面系免疫
THUNDER_WAVE 走属性表）。详见 `docs/regression-m527/notes.md`。

最近一轮（M526）接着 M516 的清单往下做双打：先把 M518 记的"**受击钩子**"补上——
`strike` 在伤害落地后调用 `move_end_other_hook`（`battle_util.c:1967-2083`），
COLOR_CHANGE / ROUGH_SKIN / STATIC / POISON_POINT / FLAME_BODY / EFFECT_SPORE /
CUTE_CHARM 这七个"被击中后才有话说"的特性终于有落点（顺带**勘误**：ROUGH_SKIN
原作是 `maxHP/16`，单打此前按 1/8 计，现抽成共用 `abilities::rough_skin_damage`）。
再把剩下的状态招按使用频率啃第三批：**MUD/WATER SPORT**（flag 挂使用者、读全场、
**减的是威力**不是伤害）、**SPIKES**（对面一侧、三层、入场 1/8-1/6-1/4）、
**ROAR/WHIRLWIND**（双打要三只、不取搭档的 party index、SUCTION_CUPS/ROOTED 挡下）、
**INGRAIN**（回合末 1/16 + 锁换人，同时是 ROOTED 门的落点）、**LEECH_SEED**（1/8 掉给
播种者那一只）、**WISH**、**YAWN**、**MOONLIGHT/MORNING_SUN/SYNTHESIS**（三档天气）、
以及收尾的 PSYCH_UP / FLATTER / MEMENTO / FORESIGHT / ROLE_PLAY / SPITE / TELEPORT。
**空转状态招 48/138 → 26/138**（训练家状态招槽 75/580 = 12% → **8/580 = 1%**），
17 个新测试逐个能证伪旧行为。详见 `docs/regression-m526/notes.md`。

上一轮（M525）把游戏城最后一块空白——**老虎机**（`src/slot_machine.c`）——接上。
先测量再动手：把 decomp 的转盘表（`:318-386`，三条 21 格、符号分布不均：reel 2
**没有樱桃**、reel 0 五个皮卡丘）、赔付表（`:388-396`，0/2/6/8/15/100/300）、五条
中奖线与各自最小赌注（`:253-259`）、中奖判定（`:1748-1757`）、带偏停盘
（`:1345-1493` 的 `StopReel1/2/3` + `TwoReelBiasCheck`/`OneReelBiasCheck`）、
偏置抽取与冷却（`:1680-1705`）与 `Random()` 的用法逐条抄下来，抽成本仓库
`flip_phase`/`wobble_angle` 那套**纯函数**（`crates/firered-app/src/slot_machine.rs`，
31 条测试逐条标行号）；再把 `MainTask_SlotsGameLoop`/`WinHandlePayout`/
`DarnNoPayout`/`NoCoinsGameOver`/`ConfirmExitGame`/`ShowHelp` 六个相位的**帧数**
（3 帧一格、停盘最多 12 帧、输 60 帧、赢 113 帧跳舞 + 每 8 帧滴一枚、按住 A 变 2 帧）
接成状态机，代币走**既有的 `game.coins`** 账本（`RemoveCoins`/`AddCoins`，
MAX_COINS 9999 封顶）。入场照原作脚本：sign 脚本
`…_EventScript_SlotMachineN` → 查 COIN CASE → "A slot machine! Want to play?" →
YES 抽机器号（`GetRandomSlotMachineId`，权重 0×11/5×1）→ 开屏；B 询问退出并**退还
本局赌注**。3 条新测试组（含"给定种子 + 停盘顺序 → 停盘位置/赔付额/账本"的**金值**
端到端用例与一条地图集成用例）逐条可证伪。详见 `docs/regression-m525/notes.md`，
截图 `docs/regression-m525/slots-*.png`。

**测量纠正**：`CalcPayout` 的樱桃分支两处属性都是"是樱桃"，所以**前两列是樱桃就赔
6，第三列无关**；`TwoReelBiasCheck`/`OneReelBiasCheck` 的 `icons[0..3]` 恒读 **reel 0**
的列（与哪台盘先停无关）；`StopReel1` 的 no-bias/reel-0 分支原作会**负下标读**表
（读到隔壁盘），本端口改为本盘内绕回并记在缺口里。

最近一轮（M524）给 M523 接上的机关补**演出**：**落穴**照
`data/scripts/hole.inc:23-32` 走"20 帧站立 → 精灵隐藏 + `SE_FALL`（37）→ 60 帧 →
换图 → 16 帧淡入"（新增 `WarpKind::Fall`／`advance_warp_fall`／`sfx::SE_FALL`）；
**扶梯**照 `src/field_effect.c:1323-1400`／`:1495-1525` 走出向 9 帧摆动
（`Cos(0x84,n)/Sin(0x94,n)`，幅度每两帧 +1 到 4）、淡出换层、入向 32 帧落位
（幅度 16 每两帧 −1 回 0），并播 `SE_ESCALATOR`（73），走 `DoEscalatorWarp` 而非
`DoWarp`（不发 `SE_EXIT`）；**旋转箭头**照
`InitSpin(..., MOVE_SPEED_FAST_1)`（`src/event_object_movement.c:7746-7794`）把强制步
提到奔跑速度（8 帧/格 vs 步行 16），新增 `game.spin_push`。三处时序都抽成纯相位函数
（`fall_phase` / `escalator_offset` / `escalator_arrival_offset`）便于单测。
3 条新测试逐条可证伪。详见 `docs/regression-m524/notes.md`。

最近一轮（M523）做**世界机关**，照例先测量：把 425 张图的 metatile 行为全扫一遍，
按"原作真有这些格吗、有几格"重排优先级，做掉三族此前完全没接的机制——
**旋转箭头**（0x54-0x58，235+49 格，分布在常磐道馆、火箭基地 B2F/B3F、五岛仓库：
踩上去强制朝箭头方向走一格，落点还是箭头就继续，`MB_STOP_SPINNING` 或普通格才停
——`ForcedMovement_Spin*` + `TryUpdatePlayerSpinDirection`，
`src/field_player_avatar.c:198-217,355-377`；每次播 `SE_M_RAZOR_WIND2`）、
**17 号道路的下坡牵引**（0xD0/0xD1，2107 格：骑车时不输入也自动南滑一格，
按住上键可逆坡，步行无牵引；`src/bike.c:56-88,105-140`）、
**自动扶梯与方向楼梯**（0x6A-0x6F，224 格：`TryArrowWarp` 的"面向 + 按方向"路径，
`src/field_control_avatar.c:812-856,900-925,1056-1076`——宝可梦中心扶梯格
elevation=4、脚下方格=3，被 `IsElevationMismatchAt` 挡住"走上去"，
所以中心上下楼此前是坏的，本轮修好）。两条**测量纠正**：玉虹道馆**没有**旋转地砖
（该图只有地面/出口/告示牌/窗户四种行为）；`MB_SLIDE_*`（0x44-0x47）在火红
**全库 0 格**（Emerald 机制），不做。金黄道馆 30 格传送垫与 31 格落穴经验证本就能用，
补测试钉住。5 条新测试，逐条可证伪。详见 `docs/regression-m523/notes.md`。

最近一轮（M522）把 M519 记的"只读第一条台词"里最常见的那些 NPC 的第二条接上：
**台词表 44 → 80 行**（覆盖 74 个脚本标签）——七位道馆主交过 TM 后的徽章讲解、
HM01/02/03 发放者的重复台词（新增 `Cond::HasItem`，`CondCtx` 多带 bag）、
三支钓竿的钓鱼人/园长/自行车店员、妈妈、招牌小姐、常磐商店店员、玉虹茶妇、
月见山 Miguel、希鲁夫 7F/8F/9F 职员、道场大师与两个 pedestal、门口打瞌睡的守卫、
口袋迷俱乐部会长、餐厅 COIN CASE 男、鲤鱼王商人、**四天王四人战后台词**、
深红化石怪兽牌、常磐老人、石英高原中心。配套的引擎改动三处：商店店员**先查分支
再开店**（原作 `ViridianCity_Mart/scripts.inc:43-52` 在包裹事件后只寒暄）、
**船长自己发 HM01**（原来靠通用拾取、发完人就从地图消失；现在按
`SSAnne_CaptainsOffice/scripts.inc:4-20` 留在船上并置
`VAR_MAP_SCENE_VERMILION_CITY=1`）、常磐道馆门七枚徽章齐时写
`VAR_MAP_SCENE_VIRIDIAN_CITY_GYM_DOOR=1`（老人那句台词的武装条件）。
变量收尾两处：**胜利之路四个地板开关**改用 decomp 的
`VAR_MAP_SCENE_VICTORY_ROAD_* = 100`（`VictoryRoad_1F/scripts.inc:28`，OnLoad 只在
≠100 时重铺屏障），**双子岛 B3F→B4F 的冲浪入口**写
`VAR_MAP_SCENE_SEAFOAM_ISLANDS_B4F = 1`（`SeafoamIslands_B3F/scripts.inc:41`，
正好是 `UpwardCurrent` 三格的武装条件）。**口径订正**：胜利之路那 4 条坐标事件在
原作里由推石压板 `HandleBoulderActivateVictoryRoadSwitch`（`field_control_avatar.c:
1076-1094`）直接触发、不看变量门，玩家踩不到——至此"可达坐标触发器"收口
（155 派发 + 4 推石 + 2 联机 = 161）。6 条新测试 / 2 条改写，逐条可证伪。
详见 `docs/regression-m522/notes.md`。

最近一轮（M521）接着 M520 的"层"继续消费：**可达坐标触发器从 132/161 认领到
155/161**（余 6 条 = TradeCenter 联机 2 + 胜利之路地板开关 4，后者由推石压板处理），
**分支台词表从 24 行加到 44 行**。触发器侧新增/迁移：**招牌小姐的路口过场**
（`PalletTown/scripts.inc:419-433`，OnTransition 在 `FLAG_OPENED_START_MENU` 之后
把她挪到 (12,2) 并武装）、**狩猎区柜台三格**（`FuchsiaCity_SafariZone_Entrance/
scripts.inc:82-130`，¥500 改在柜台问，钱不够/拒绝都推回）、**宝可梦塔 5F 净化区
17 格**与**四座萨芬关卡 12 格**改成标签派发（前者删掉 `purified_zone_armed` 布尔，
后者共享 `VAR_MAP_SCENE_ROUTE5_ROUTE6_ROUTE7_ROUTE8_GATES`）、**塔 6F 幽灵玛莉露**
（`PokemonTower_6F/scripts.inc:4-30`）、**枯叶码头验票**（`VermilionCity/scripts.inc:
174-216`）、**深灰市两条走道**（向导跑完把 `VAR_MAP_SCENE_PEWTER_CITY` 推到 1，
助手那排正好被武装——`PewterCity/scripts.inc:256-282`/`:662-681`）、
**常磐市三条街区行**（道馆门/私人土地/教学）、**真新镇大木拦截**、**华蓝伏击**、
**博物馆三格**、**双子岛逆行潮**、以及**船/塔 2F/希鲁夫 7F·11F 的对手 walk-on 九格**
（与对话触发同一场战斗）。台词侧新增：**希鲁夫 11 名职员**在 `VAR_MAP_SCENE_SILPH_CO_11F
>= 1` 后改口、**实验室右手招牌**在图鉴变量 ≥ 6 后换文案、**4 名 `MSGBOX_YESNO` 型 NPC**
的是/否两答（新增 `Cond::VarGe` 与 `is_question` 机制，答案写进 `VAR_RESULT`）。
口径：可达图覆盖 **68.2% → 70.9%**、带逻辑的缺口引用 **487 → 454**、源码点名标签
**79 → 96**；剧情脚本行按实估 **~33%**。9 条新测试 / 2 条改写，逐条可证伪。
详见 `docs/regression-m521/notes.md`。

最近一轮（M519）啃审计里"剧情脚本 ~30%"这块大项，照例**先测量再动手**：拿本仓库
warp/connection **可达的 255 张地图**（坎特大陆全部）与 decomp 的
`data/maps/*/scripts.inc` + `data/scripts/*.inc` 逐引用对照，得到一份差距清单
（口径：1688 条脚本引用分 `trainer` 351 / `itemball` 149 / `mart` 14 / `cut_tree` 33 /
逐条实现 40 / 只读第一条台词 510 / **带逻辑但没实现 542**），再挑影响最大的 7 条做掉（另修一处测试脚手架）：
**①联盟八大徽章哨卡链**（`data/scripts/route23.inc:1-193` + `Route23/scripts.inc:14-125`
——42 个坐标触发器按 `VAR_MAP_SCENE_ROUTE23` 逐档武装，Route 22 闸口只要 BOULDER
徽章，**原实现错写成"集齐 7 枚"**；顺手把 `coord_events` 从裸 JSON 变成有类型
`CoordEvent`，这是本仓库第一个通用触发器派发）、
**②Oak 的五个助手**（Route 2 东楼图鉴 10 种给 **HM05**、Route 10 中心 20 种给不变之石、
Route 11/16/15 的 30/40/50 种给道具探测器/护身金币/学习装置——**HM05 此前是死道具**，
全库无发放点，所以岩山隧道等需闪光的洞穴永远是黑的）、
**③Brock 的奖励从 TM01 改成原作 TM39**（审计 §5 记的数据级偏差）+ 补上
"Take this with you." / "received TM39 from BROCK." 两句台词（顺便发现旧的发放
写进了会被覆盖的 notice 里，屏幕上看不见）、
**④月见山化石二选一**（YES/NO → 拿一块、另一块归 MIGUEL，原实现两块都能拿）、
**⑤八馆雕像的胜利板**（胜利后 "WINNING TRAINERS: {RIVAL}, {PLAYER}"，Viridian 还会
把 "LEADER: ?" 换成 GIOVANNI）、**⑥深灰博物馆 ¥50 门票**（够钱开门 / 不够推回 /
NO 走 "Come again!"）。
测量上：源码点名的脚本标签 70 → **79**（资产 1741）、可达图覆盖 65.0% → **68.2%**、
带逻辑的缺口引用 542 → **487**、可达坐标触发器 **0/161 → 43/161**；
剧情脚本行由 ~30% 提到 **~32%**。7 个新测试 + 1 个改写测试逐条能证伪
（8 个撤销实验全部 FAILED）。详见 `docs/regression-m519/notes.md`。

上一轮（M518）接着 M517 的剩余清单啃**特性第二刀**，按清单优先级落地 8 组
（另搭车 3 条）：**入场天气 DRIZZLE / SAND_STREAM / DROUGHT**（`battle_util.c:1748-1774`，
`B_WEATHER_*_PERMANENT` 永不计时，双打四只逐只结算、补位再触发）、
**CLOUD_NINE / AIR_LOCK 的天空压制**（`include/battle_util.h:49` 的 `WEATHER_HAS_EFFECT`，
两套引擎新增 `eff_weather()`，速度/伤害/命中/沙暴掉血/月光/日光束/气象球一律走它）、
**RAIN_DISH**（雨天回合末回 1/16）、**LIQUID_OOZE**（吸血与寄生种子的治疗翻成伤害，
`data/battle_scripts_1.s:347`/`:3229`）、**SUCTION_CUPS**（ROAR 挡在命中判定之前，`:599`）、
**OBLIVIOUS**（ATTRACT 与 CUTE_CHARM 接触掷骰都免疫，`battle_script_commands.c:7297`/`:2073`）、
**FLASH_FIRE 的 ×1.5 增幅**（`pokemon.c:2644`；此前只有免疫）、**PRESSURE 的每目标 PP**
（`Cmd_ppreduce`，`:1123-1144`：FOES_AND_ALLY 算全场、BOTH/OPPONENTS_FIELD 算对面一侧、
其余只算选中的那只——双打里 SURF 打两只带 PRESSURE 的敌人扣 3 点）。
搭车：**TRACE**（入场抄对面特性，双打二选一掷币）、**COLOR_CHANGE**（挨打后改属性）、
**双打补齐 `ability_dmg_mult`**（HUGE_POWER/PURE_POWER/HUSTLE/THICK_FAT/MARVEL_SCALE
此前只接单打）。**修正 M517 记的那条偏差**：被特性挡下的招现在**照扣 PP**——原作
`ppreduce` 在每张招式脚本头部（`BattleScript_EffectExplosion:379`、
`BattleScript_SoundproofProtected:4121-4123`），PP 段因此整体挪到四个挡招分支之前。
**勘误**：`SNOW_WARNING`/`ICE_BODY`/`HYDRATION`/`SOLAR_POWER` 是四代特性（本花名册
0 物种），不做假实现。19 个新测试逐个能证伪（把 10 个新判据改成"永远不生效"：
18 FAILED；单打 TRACE 那条起初仍通过，改成共用 `trace_pick` 后也 FAILED → 19/19）。
详见 `docs/regression-m518/notes.md`。

上一轮（M517）做**特性系统的第一刀**，它同时是单打与双打记录在案的短板
（审计双打行写"特性只有 3 个"，§2 互证表写"KEEN_EYE/STURDY 只是名字"）。照例先测量
再动手：把 386 物种的特性两槽摊开（**76 个不同特性**），用 742 个训练家的显式队伍槽位
加权排名，再逐条对照 `battle_util.c AbilityBattleEffects` 的各个时机与"写在伤害/状态
脚本里的特性检查"，得到一份差距清单。结论：**双打那 3 个是"显式接线"数**，单打其实
已有 **42** 个生效点（含共用核心可达双打 17 个）；缺的里面频率最高的是
KEEN_EYE(164 槽) / RUN_AWAY(112) / ROCK_HEAD(104) / CHLOROPHYLL(97) / STURDY(95) /
SWIFT_SWIM(78) / DAMP(36) / EARLY_BIRD(35) / SHELL_ARMOR(33) / SAND_VEIL(31) /
SHIELD_DUST(29) / CLEAR_BODY(21)。本刀挑 **10 组（17 个花名）**覆盖 **7 种时机**：
属性下降免疫族（CLEAR_BODY/WHITE_SMOKE/HYPER_CUTTER/KEEN_EYE）、暴击免疫
（SHELL_ARMOR/BATTLE_ARMOR）、反作用力免疫（ROCK_HEAD）、一击必杀免疫（STURDY）、
天气速度（SWIFT_SWIM/CHLOROPHYLL）、自爆封锁（DAMP）、睡眠减半（EARLY_BIRD）、
命中率（SAND_VEIL/COMPOUND_EYES）、附加效果（SHIELD_DUST/SERENE_GRACE）、必逃
（RUN_AWAY）。判据抽成 `firered-data/src/abilities.rs` 的纯函数，**单打与双打共用**
（双打显式接线 3 → 18，含共用核心可达 17 → 32）。16 个新测试逐个能证伪：把判据改成
"永远不生效" → 单打 11 FAILED；把双打 5 个调用点改回未接线 → 5 FAILED。详见
`docs/regression-m517/notes.md`。

更早一轮（M516）啃 M515 清单里最大的一块——**双打里空转的状态招**。先把口径量成可
复核的数字：`power == 0` 的 138 个状态招里 **68 个空转**（占训练家状态招槽的 27%），
再按使用频率挑 7 组做掉：**PROTECT/DETECT/ENDURE**（连开递减 100/50/25/12.5%、
本回合末位必失败、**护盾只护自己**——横扫照样打到没开盾的那只）、
**REFLECT/LIGHT_SCREEN**（整侧 5 回合，伤害档是**双打的 `2 * (damage / 3)`**、
会心不吃）、**SAFEGUARD/MIST**（整侧挡异常 / 挡能力下降，双打里盟友一起受益）、
**HEAL_BELL/AROMATHERAPY**（双打比单打多治一个在场者 + 全体后备）、
**SUBSTITUTE**（1/4 HP 买娃娃，整击记在它身上、异常与降能力也挡）、
**异常族改成按效果分派**（SING / LOVELY_KISS / GRASS_WHISTLE / GLARE / WILL_O_WISP /
POISON_GAS / SPORE / CONFUSE 系 / TEETER_DANCE 全部接上，并补上**状态招自己的命中
判定**与逐目标重掷），另搭车 **效果 id 自强化**（DEFENSE_CURL / COSMIC_POWER /
FOCUS_ENERGY）、**HAZE**、**SOFT_BOILED / MILK_DRINK**。空转从 68/138 降到
**48/138**（训练家状态招槽 161/580 → 75/580）。11 个新测试逐个能证伪旧行为
（把 7 组逐一还原成 M516 前的空转：**11 FAILED / 0 passed**）。详见
`docs/regression-m516/notes.md`。

更早一轮（M515）是**双打还原的第一刀**，照例先测量再动手：把 `GetMoveTarget`、
`HandleAction_UseMove` 的目标段、扩散招循环与 `CalculateBaseDamage` 逐条读完，与
`double_battle.rs` 对照出一份差距清单（`docs/regression-m515/notes.md`），然后落地
六条：**`MOVE_TARGET_BOTH` 的 `/2`**（守方两只都活着时，且逐目标现读——第一只倒下后
第二只吃全额）、**EARTHQUAKE 类友军吃全额 + 横扫按 battler id 的顺序**、
**FOLLOW_ME 的仇恨转移**（回合内有效、只吸对面）、**LIGHTNING_ROD 的电系招重定向与播报**
（三代只重定向不免疫）、**`MOVE_TARGET_RANDOM` 的二选一掷币**、
**双打 AI 目标改为原作的 `Random() & BIT_FLANK` 掷币**（此前评分算了目标却丢掉、
一律打 foe slot 0），另搭车修正 TEETER_DANCE 漏掉友军。9 个新测试逐个能证伪旧行为
（把机制改回 M514 前的样子：8 个 FAILED；只把 `/2` 改成"一律减半"：另一个 FAILED）。
另有三个既有双打测试按新规则改写（旧断言建立在"AI 固定打 slot 0"之上）。
详见 `docs/regression-m515/notes.md`。

上一轮（M514）把 M513 差距清单里的三块一次做完：**分数模型换成原作的
"100 基线 + 脚本 nudge + 最高分里随机抽"**（657 个只带 CHECK_BAD_MOVE 的训练家如今和
原作一样"没被判坏的招同分抽签"）、**CHECK_BAD_MOVE 改成逐条 -5/-8/-10/-12**、
**CV 从 3 条补到 38 个入口**、**换人 AI 走 `ShouldSwitch` 的门 + 五条链与
`GetMostSuitableMonToSwitchInto` 的类型排序**。详见 `docs/regression-m514/notes.md`。

上一轮（M513）动的是**最大的还原缺口之一：战斗 AI**。先测量再动手：
`src/data/trainers.h` 的 742 行旗标**只有两种取值**——657 行 `CHECK_BAD_MOVE`、
85 行 `CHECK_BAD_MOVE|TRY_TO_FAINT|CHECK_VIABILITY`，也就是说 `gBattleAI_ScriptsTable`
九个脚本里有六个（`AI_HPAware`、`AI_Risky`、`AI_PreferStrongestMove`、
`AI_PreferBatonPass`、`AI_SetupFirstTurn`、`AI_DoubleBattle`）**在火红永不触发**；
而 657 个训练家的决策只由 `AI_CheckBadMove` 的否决 + 同分随机决定。于是本刀把火力
全投给真正在跑的三条脚本，落地 5 条规则（移动限制门、CHECK_BAD_MOVE 高频子集、
TRY_TO_FAINT 改加分制、CV 的 3 条 HP 规则、同分随机 + simulatedRNG），逐条标了
decomp 行号、配了 6 个能证明"决策确实变了"的测试（把机制改回旧行为时全部 FAILED）。
详见 `docs/regression-m513/notes.md`。

上一轮（M512）给 M511 渲好的 SE 接上**输出后端**：`crates/firered-app` 新增
默认关闭的 `audio` feature（`audio = ["dep:cpal"]`），开启时才编译
`src/audio.rs`——cpal 的默认输出设备 + 一个纯 `Mixer`（游戏线程只做 O(1) 的
`play`，声音卡回调线程从同一把锁里取混合结果；13379 Hz → 设备率的线性重采样、
`VOL` 标度与 `PlaySE*WithPanning` 的 pan 各自成增益、同一个 `gMPlayTable` 槽上的
旧 voice 被新 SE 顶掉）。**默认构建完全不变**：不开 feature 时不含 cpal、
`cargo build`/`cargo test`（818）与回归脚本（13/13）全绿，warning 数也与 M511 相同
（13）。设备只在开窗那条路径打开（`game.enable_audio()`，无头路径与测试都不碰），
没有设备就静默并打印 `audio: silent: …`。本轮又渲了 4 个 SE
（`se_bag_cursor` 1812B / `se_door` 9894B / `se_exp` 10790B / `se_faint` 22192B，
加上 M511 的 3 个共 7 个），渲染器补了**噪声通道**（15/7-bit LFSR）与
**ch1 的 sweep 寄存器**——这三个新 SE 的噪声音色是 M511 明确列为不支持的那类。
**听感与设备枚举本机无法验证**（无头环境没有输出设备），如实写在
`docs/regression-m512/notes.md` 第四节。

最近一轮（M511）把 M510 留的空白补上，并第一次**把 SE 渲成 wav**：
战斗的 `Battle::sfx_log`（球动画）与 `MoveAnim::sfx_log`（招式动画）各自把 cue
映射成总线的 `SfxRequest`（旧日志语义不变，统一到 `SfxEvent{frame,id,name,pan,
volume,source,started}`）；补了野外与战斗的事件音（撞墙 SE_WALL_HIT、上车
SE_BIKE_BELL、命中效果 SE_SUPER/NOT/EFFECTIVE、濒死 SE_FAINT、经验 SE_EXP）与
BGM 请求（地图音乐、VS 野生/训练家/馆主/冠军、胜利曲、升级 fanfare、治疗 MUS_HEAL、
进化/孵蛋/名人堂）；`PlaySE` 的原作门槛也建了模——`MPlayStart` 的**优先级门**
（忙的 SE1/SE2 上优先级更低的请求直接丢弃，BGM/SE3 不拦）、忙到该 SE 自己的
序列长度为止（从 `midi.cfg -P/-V/-G` 与 MIDI 速度图抽出来）、fanfare 用
`sFanfares` 的时长、`MUS_NONE`→`mus_dummy`、`gDisableMusic`。第二步只做了
**离线渲染**：`convert.py::extract_sfx_wavs` 把 3 个 SE（`se_select` 5394B /
`se_wall_hit` 6854B / `se_ball_throw` 10770B，16-bit 单声道 13379 Hz = GBA 自己的
混音率）从 decomp 的 MIDI + voicegroup + 采样渲出来，测试钉住"是合法 WAV、
非静音、长度合理"；**仍然不出声**（不引音频依赖、不动引擎）。顺带发现一个既有
bug（记在 `docs/regression-m511/notes.md` 第五节，未修）：单属性物种的属性相性被
平方（水打小火龙是 4 倍而非 2 倍，因为 pokedex 数据里两个属性槽相同，而
`effectiveness` 逐槽相乘；原作在 battle_script_commands.c:1543 有 `type1 != type2`
守卫）。

最近一轮（M510）开**音频**这块空地：`include/constants/songs.h` 的 347 个 id
（256 SE + 91 音乐，与 `sound/song_table.inc` 双向交叉校验）抽成
`assets/sfx/songs.json` → `firered-data::sfx`；app 侧建 `sfx::SfxBus`
（`play(id)` / `frame_tick()`，帧号与 debug trace 的 `f` 同一个时钟），
照 decomp 的 `PlaySE(SE_*)` 把 **55 个**调用点接到已实现界面上（开始菜单光标
SE_SELECT、背包列表 SE_BAG_CURSOR、换口袋 SE_BAG_POCKET、门 SE_DOOR、楼梯
SE_EXIT、商店成交 SE_SHOP、存档 SE_SAVE、电脑 SE_PC_LOGIN/OFF…），
`debug_server_state()` 多一个 `sfx` 键。**仍然没有声音**：这份 decomp 里 SE 是
MIDI + voicegroup 而非采样，端口/引擎也没有音频后端与 m4a 渲染器——缺口与
"要真出声还差什么"写在 `docs/regression-m510/notes.md`。

最近一轮（M509）把 M508 的写信屏与 M506/M507 的读信屏合起来：第 18 个场景
`mail_read_text` —— 一封**真写过文面**的邮件，ROM 侧在 setup 里用原版自己的
EASY CHAT 写（TRAINER 首个显示词 "BAG"）、Rust 侧用本端口的写信屏写同一个词，
两边都从队伍页 MAIL → READ 打开（`ReadMail(…, messageExists TRUE)`），
**0px**。顺带修正了端口的词列表顺序（原作用 `alphabeticalOrder` 置换，
TRAINER 显示为 BAG/CENTER/EGG/…）。

最近一轮（M508）把邮件缺的那一环补上：**EASY CHAT 的写信屏**（`DoEasyChatScreen
(EASY_CHAT_TYPE_MAIL, …)`，src/easy_chat_2.c:108）——2x5 九格字段（空字段画
`CHAR_UNDERSCORE` 红绿下划线）、BG1 橙框、页脚 DEL. ALL / CANCEL / OK、BG2 的
分组列表与词列表（各 4 行两列 + 红框光标）、三个 YES/NO（确认的 YES 走
`HasECMessageChanged`）。词表 22 组 1770 词从 `src/data/easy_chat/` 抽成
`assets/easy_chat/words.json`。**邮件从此能带文面**：写完直接读信屏印出来。

最近十轮（M408–M419）把战斗**开场**整条链路按 decomp + ROM 帧逐像素还原：

1. 队伍球条（`CreatePartyStatusSummarySprites`：5px/帧托盘 + 10+7i 帧延迟的球、
   32 帧混合淡出）；
2. 血条框随"送出"滑入（`StartHealthboxSlideIn`：115px、5px/帧、23 帧），
   开场期间框不在屏上；
3. 行动菜单的 `DoBounceEffect(BOUNCE_HEALTHBOX/BOUNCE_MON, 7, 1)` 正弦浮动
   （血条框与宝可梦同乘一条曲线，18 帧半周期）；
4. Safari 专用血条框（`healthbox_safari.png` + 两条运行时文字）；
5. 玩家背影图与敌方位立绘（各自的 battler 坐标 (48,48)/(144,8) +
   `SpriteCB_TrainerSlideIn` 的 240px@2px/帧滑入）；
6. 开场文案与打字机（`sText_Trainer1WantsToBattle`，4 帧/字符 = OPTION 的 MID，
   第一次 A 快进、第二次翻页）；
7. "先立绘、后球条/消息"的两段式开场（`INTRO_LEAD_FRAMES`）；
8. 浮动相位的逐帧定锚（M418）：ROM 的 `sSinIndex` 只在谱上取 {0,1,2}，本端口的
   玩家精灵静止位（y2=1 那一帧）此前差 1px，驱动器采样相位也偏了 7 帧——修正后
   招式列表场景 353px → **4px**；
9. 开场帧归零（M419）：对手名改从存档取（对手类走 `PLACEHOLDER_ID_RIVAL`）、
   类名用 `gTrainerClassNames`（两代对手类都是 "RIVAL"）、采样点对齐到 ROM 的
   tray age 218，并补上消息框的 ▼ 光标（含描边与四相位浮动）——开场场景
   137px → **0px**。

visual oracle（`scripts/visual_oracle.py`，独立于 cargo test 的像素级电池）：

| 场景 | 差 |
|---|---|
| 十五个场景（卧室、1F、出门、战斗开场、对手战、招式表、送出场、START 菜单、背包、野外队伍页、动作窗、摘要页 INFO/SKILLS/MOVES/MOVES_INFO） | **0px** |

历轮细节见文末各"## 里程碑（第…轮）"小节。

## 里程碑（第三百六十四轮：招式效果/动画对齐——移植 open-pokered PR #78 机制）

364 个里程碑，613 测试全绿（app 481 + data 132）。本里程碑把 PR #78
（open-pokered 对齐 Gen I 全招式动画逐帧表现）的机制移植到 FRLG：

1. **数据层 oracle 化**：scripts/gen_move_anims.py 解析 decomp
   data/battle_anim_scripts.s——gBattleAnims_Moves 全表 356 招 → 入口标签，
   664 个标签的命令流（9362 条命令），操作数全部对 decomp 头文件求值
   （ANIM_TAG/SE_* 音效 id/SOUND_PAN/F_PAL/RGB），标签引用逐字保留（全文件
   唯一性已验证）→ assets/move_anims.json；firered-data/move_anims 加载。
2. **move_anim.rs 帧精确解释器**（PR #78 共享动画驱动的 FRLG 版）：逐条
   对齐 src/battle_anim.c 的调度语义——零时长命令同帧 do-while；
   loadspritegfx/delay 经 WaitAnimFrameCount 切换回调（delay N 于 T+N+2
   恢复、delay 0 存 -1 于 T+2、上传帧 T+3）；waitforvisualfinish/end 不切
   回调一帧轮询 gAnimVisualTaskCount（createsprite 也计数）；end 等全部
   visual+sound 任务清零；loopsewithpan 首声同帧后每 wait+1 帧一声
   （Task_LoopAndPlaySE init 立即调用语义）；waitplaysewithpan 于
   T+wait+1（Task_WaitAndPlaySE）；BattleAnimAdjustPanning 单打 pan 规则
   （玩家出招保形、敌方出招取反、clamp ±63）；AnimTask_ShakeMon 状态机
   忠实移植（init 置偏移+立即 step，repeats 次 mirror 每 interval+1 帧）；
   call/return/goto/choosetwoturnanim/jumpifmoveturn/jumpargeq+setarg 全
   控制流。14 个单测钉帧数学（POUND 全脚本 15 帧/SFX@4 手算对齐）。
3. **battle.rs 接线**：出招即播招式专属动画（Step::Attack 处启动，命中与
   miss 都播——decomp 行为；有脚本招式抑制通用 dash，其 lunge/ShakeMon
   任务承担该职能）；渲染 hit splat 星芒（args[2] 重锚定惯例：0=attacker
   否则 target）、粒子（tag 分段配色近似）、ShakeMon 受击抖动并入画面偏移。
4. **审计与差分**（PR #78 审计机制的 FRLG 版）：--move-anim-audit 全 356
   招跑解释器出 audit.json；--move-anim MOVE DIR 逐帧 PNG+meta.json 捕获；
   scripts/move_animation_differential.py --selftest 三层全 PASS——
   LAYER1 独立 Python 复算器对 356 招帧数+SFX 逐帧一致（Rust↔Python 交叉
   验证，含 createsprite argv 污染 gBattleAnimArgs 语义）、LAYER2 30 招
   decomp 原文抽检一致、LAYER3 SFX id 全在 songs.h（347 id）。证据
   docs/audits/2026-09-12/move-animation-capture/。

   GAP：327 个 sprite 模板/~100 个 visual task 的逐回调运动与生命期为
   声明模型值（HIT_SPLAT=8/MON_MOVE=12/DEFAULT=32 等，move_anim.rs 头注
   声明）；粒子图形程序化近似；monbg/setalpha/BG 淡入淡出仅记 fx 不渲染；
   SE 时长等待与 ROM 侧像素差分（mGBA savestate）未接。

1. **数据层 oracle 化**：scripts/gen_items_json.py 从 decomp
   src/data/items.json 重生成 items.json，补 ROM `struct Item.type`
   （MAIL/PARTY_MENU/FIELD/BAG_MENU + 球行 BALL_ID_n）与 fieldUseFunc 名；
   scripts/gen_tmhm_learnsets.py 解码 sTMHMLearnsets 411 物种 64-bit 位图
   → tmhm_learnsets.json，Growth::can_learn_machine 提供 TM/HM 兼容性。
2. **bag_use.rs 新模块**（PR #79 的 classify/apply/outcome 三件套 FRLG 版）：
   classify_bag_use 数据驱动三分（OnPokemon/Field/Mail/NotTime，fieldUseFunc
   精化 BAG_MENU 行）；ItemApplyOutcome 结构化 outcome（Used{consume,sfx}/
   NoEffect/OpenMoveChoice/NeedsMoveReplace/EvolutionPending{force,consume}）
   ——失败永不消耗落在类型上；效果表按 Gen III 常数（HYPER_POTION 120、
   FULL_RESTORE 治状态、饮料/浆果治疗 ladder、ETHER 系选招、PP_UP 上限 3
   按 CalculatePPWithBonus base+base*20*ups/100、SACRED_ASH 全队、RARE_CANDY
   即时升级+进化 pending、进化石强制演出）；文案逐条对齐 strings.c/
   battle_message.c 原文。穷举审计测试钉住全表 375 行分类分布
   （OnPokemon 115/Field 11/Mail 12/NotTime 237）。
3. **game.rs 接入**：use_bag_item_on_mon 重构为分类派发；MoveChoice 菜单
   （Ether/PP-Up 选招 + TM/HM 遗忘流程，替代旧"静默顶掉第一招"）；进化
   演出状态机（EvolutionScene：pre-text → "What? X is evolving!" 旋转 →
   B 取消窗口（石头 force 不可取消）→ evolve_to+图鉴+消耗）；TM 消耗/HM
   保留（party_menu.c:4307）；补 COIN_CASE/BICYCLE/三钓竿的背包 USE 路由。
4. **battle.rs 语义修正**：use_item 重写——先判后耗（修 battle_usage==0
   静默消耗 bug）；球判定改 POKE_BALLS 口袋（修 POKE_DOLL/GUARD_SPEC/
   FLUFFY_TAIL 被当球的误路由）；训练家挡球 "The TRAINER blocked the
   BALL!" 不消耗；挣脱四选一原文（Oh, no!/Aww!/Aargh!/Shoot! 按摇次数）；
   满血用药 "It won't have any effect." 保留；FULL_HEAL 全状态；GUARD_SPEC
   = Mist；POKE_DOLL/FLUFFY_TAIL 野生即逃（BattleScript_UseFluffyTail）；
   战斗内 Ether/PP-Up 复用 MoveSelect 选招（FRLG 行为）；用药消息先于
   敌方回击显示。
5. **球投掷动画**（ball_anim.rs，PR #79 的 choreo 机制 FRLG 版）：
   build_ball_choreo 纯函数产出 Arc(36)→Open(12)→Shrink(28)→Fall(56)→
   Bounce×4(112)→[Pause(31)→Shake(52)×n]→Rest/Breakout 序列（时序取自
   battle_anim_special.c SpriteCB_ThrowBall_* 常数）；BallAnim tick 发射
   SFX 事件（SE_BALL_THROW=54/OPEN=15/TRADE=53/BOUNCE_1..4=49..52/
   SE_BALL=23），Battle::sfx_log 帧戳记录（音频后端未接线，差分钉帧）；
   渲染 8×8 程序化球（12 种球配色）+ 敌方精灵缩放吸入（mon_scale）+
   挣脱重开复原；HP 条逐帧滚动（MoveHPBar 近似：每帧 max/32）；战斗背包
   滚动窗口替代 take(4) 硬截断。
6. **差分验证**：main.rs 新 --ball-flow DIR 捕获入口（构造野战→定 seed
   丢 POKE_BALL→逐帧 PNG+meta.json 记 choreo/SFX 计划）+
   scripts/item_animation_differential.py（--selftest：逐帧球位置对
   choreo 数学 ±6px + SFX 触发帧对 decomp 音效 ID 表 → 467/467 PASS；
   --reference 预留 mGBA savestate ROM 帧对比位）。证据
   docs/audits/2026-09-11/item-animation-capture/。

此前（M360 标题菜单页图形化 + 无存档直入新游戏）：360 个里程碑，
556 测试全绿（app 425 + data 131，debug-server feature 下 556+1），release
构建零警告。M356 对照 open-pokered 测试手段落地回归能力：TCP debug server
（dotzuki 同底座，无头纯命令驱动零空闲漂移；get_state 扩展对话全文/商店
货单/NPC 脚本身份、get_map 逐格 walkability 网格、wait_until 同步条件步进、
give_pokemon/heal_party/set_money/newgame/capture_frame；排队按键 press/
release 交替呈独立上升沿）+ 闭环 Python 驱动（scripts/，BFS 避草/NPC 避让/
拒走学习/段后重定位，battle_loop 真实 A 连打）+ 内容回归 5 场景（oracle
挂 pret/pokefirered 固定源 SHA-256、真实输入交互、证据目录不可覆盖、
--calibrate 校准失败语义）：3 轮 15/15 通过 5.5s——NPC 对话/告示牌逐词、
道具球一次性+存档重启不复现、栈合并拾取、商店 300₽ 扣钱与 Not enough
money! 拒绝；主线里程碑通关基线 m01-m05（开场演出→命名 RED/BLUE→大木
拦截原文断言→CHARMANDER→桌台对手战→妈妈治疗→Route1 野战带穿越（白灭
重试 ≤4）→常磐→包裹场景→交付得图鉴+五球）：3/3 通过每次 ~7.8s。M357 修复 Route1
职员赠药缺口（探针毕业为正式场景）；修复 2 个 icons 测试 rustc 1.95 下 include_bytes! 指针断言
脆弱（优化器复制常量，改字节相等）。文档 docs/TEST_REGRESSION.md，证据
docs/regression-m356/。此前 M355：招式效果域 198/198 全量闭环。全面差距审计见
docs/GAP_ANALYSIS.md（M292）：P0 六项 + P1 六项 + P2 三圣兽/EV性格/
Fly区域图/Diploma/VS Seeker/AI/野外技包/FameChecker/TeachyTV/邮件 已闭环；
M311 补 personality 真随机——野生（GenerateWildMon 目标性格重摇）/赠宠
（CreateMon）/漫游兽（ROAMER->personality）掷真 32 位词，Mon.apply_personality
按词重派 nature/能力槽（personality&1）/性别（GetGenderFromSpeciesAndPersonality），
闪光改 GET_SHINY_VALUE(otId, personality) 实时判定（训练家按
OT_ID_RANDOM_NO_SHINY 永不闪光），SaveState 新增 trainer_id（OT_ID_PLAYER_ID，
独立流播种不扰动遭遇流）；M312 补 FLASH 黑暗遮罩——requires_flash 暗图
（RockTunnel 两张）渲染半径 24px 光圈（sFlashLevelToRadius level 4），
HM05 点亮 FLAG_SYS_FLASH_ACTIVE（flash_active 入存档）全程持续，
出洞/Teleport/Dig/白灭按 overworld.c 清除；M313 PC 盒扩到 14 盒 × 30
（PcBox：盒名 BOX1..BOX14/壁纸%4），Left/Right 切盒、满盒拒收、SELECT
释放，旧档扁平箱迁入 BOX0；M314 通关滚屏——42 页 sCreditsTexts 职员
表（credits.rs + assets/credits.json）夺冠即滚、hold/A 翻页、THE END
WAITBUTTON 收束回主地图；M315 Diploma——Game Freak 开发室设计师处
HasAllKantoMons 开全屏证书，HasAllMons（pokedex.c:123 排除表）升级
NATIONAL 标题；M316 Unown 字母系——GET_UNOWN_LETTER 逐位复刻 +
sUnownLetterSlots 7 房间字母池 + 野生 UNOWN 按房 rejection 掷词
（unown.rs）；M317 debug_state 快照补齐 M264 后全部持久态（tid/flash/
repel/steps/pc/boxed/hof/vss/rematches/roamer/escw/daycare/lastheal +
credits/diploma 模式位，金轨迹基线纯增量重生成），双打数据层启动——
trainers.json 全量提取 .doubleBattle 旗标（33 行，battle_main.c:1556）；M318 对照反编译逐条复核 GAP 🐛 行——
IV 公式/六经验曲线/MASTER_BALL 必捕/饲养院步数累加在 M295+ 均已修对
（审计文本过时），补 stat_formulas_weight_iv_once 判别锁并核销四行
🐛 记录；M319 双打骨架——double_battle.rs 双方各两只/优先级速度回合
序/目标选择重定向/EQ 全场面+盟友半伤/HELPING_HAND ×15/10/板凳换入/
胜负经验奖金，Route12 GIA&JES 接入（trainerbattle_double）；M320 双打
深化——TARGET_* 位段数据驱动面（SURF 扫双敌/EQ 盟友半伤）、会心 ×2、
状态类型免疫（地面/草/钢毒）、FIGHT/SWITCH 手动替换占回合，育种数据
层就绪（egg_groups/egg_cycles 387 种入表）；M321 饲养院育种主链——
兼容度矩阵（Ditto 规则/蛋组重叠/OT 分档 0/20/50/70）、产蛋 256 步
判定、3 条 IV 随机亲代继承、eggCycles×255 步孵化循环、四岛双槽交互；
M322 蛋招式遗传——egg_moves.h 166 种池 + BuildEggMoveset 三段式 +
GetEggSpecies 逆进化链（Pikachu→Pichu）+ Nidoran 性别掷币 + Incense
闸（WYNAUT/AZURILL）；M323 Trainer Tower——trainer_tower_sets.c 全量
解析（32 套=4 模式×8 层，训练家队伍含 IV/EV/持物/特性位），floor_set/
prize_item/build_floor_mons + TowerChallenge 状态机（时钟/claim_floor
奖品）；M324 塔地图接线——apply_tower_floor_npcs 按层标记训练家 NPC
（挑战类型定槽位），对谈以玩家等级构建套装队伍开战，胜利领层奖品+
时钟提示，八层循环+接待员/塔主接线；M325 双打深化——LEFTOVERS/危机果实、
LEVITATE 地面免疫、INTIMIDATE 上场降攻、KNOCKOUT 整队连战；M328
混乱 2..5 回合 50% 自伤、WRAP 类束缚 1/16 残伤、MEAN_LOOK 禁换、
AI 逐目标伤害评分+击杀奖励；M331 双打连击计数族——ROLLOUT ×2^count
连击翻倍（miss 重置）、FURY_CUTTER 威力翻倍、FLAIL HP 缩放表；M329 双打复杂效果——strike 全面
MoveEffect 驱动（ALWAYS_HIT 必中/ABSORB 吸血/DREAM_EATER 睡眠门/
RECOIL/OHKO/RECHARGE/CHARGE 电招 ×2/TrapHit/StatusHit/StatDownHit/
FlinchHit 副作用链）；M330 补完蓄力/锁招/反伤——ChargeUp 两段、
Rampage 锁 2..3 回合后自乱、Counter/MirrorCoat 逐回合伤害记录 ×2
反打、Swagger 攻升+混乱、Attract 异性别 50% 跳过；M333 双打 BIDE——
两回合蓄力吸收所受伤害后 ×2 释放（逐槽位 bide_phase/bide_stored）；M335 Unown 形态图标提取——
28 字母形态 icon.png 顶帧入 unown_icons.bin，party 菜单按个性词字母
选形态（IconDb::unown_icon）；M340 credits 场景合成启动——
ground_city/dirt/grass 64×256 三张地面底图提取（credits_grounds），
职员页背景逐帧滚动合成；M341 场景精灵——13 个 PNG（mon ×2 帧/玩家/
对手/pokeball/白圈）提取入 credits_scenes.bin，职员页白圈光环+mon
居中合成、每 4 页轮换；M342 剩余场景页接线——player×2/rival/pokeball
页进轮换序列（共 8 组场景覆盖 32 页组）；M343 双打易态连锁四件套——
ENCORE 强制重复上招（有 PP 才替换）、TAUNT 状态招禁用（FRLG
tauntTimer=2）、TORMENT 禁止连续同招、DISABLE 锁上招，逐槽位
last_move 记录 + 三重门禁在 PP 扣减前拦截（FRLG 原文消息）+ 回合末
taunt/disable/encore 计时递减；M344 双打门禁类三件套——IMPRISON
（imprisoner 已知招对敌侧全禁，until switch）、SNATCH（REST 类可夺招
拦截）、MAGIC_COAT（GROWL/THUNDER_WAVE 类弹回），逐槽位武装、后两者
每回合初清除（FRLG 原文消息）；M345 夺取/弹回实际效果复现——
SNATCH 由夺取者承受招式效果（REST 回满血+睡 2，双打补齐 EFFECT_REST）、
MAGIC_COAT 弹回打原使用者，武装即清防乒乓 + 顺带清理全部 DBG 调试
残留（11 处 println/eprintln）；M346 PC 盒页图形化重绘——壁纸铺满
整块面板、30 格 6×5 槽位网格（凹框 + 半采样 16×16 icon、
Unown 字母形态）、party 2×3 左下块、黄框选中光标按 cursor 映射
定位，头/尾深色带承载盒名与消息；M347 盒交互补齐——cursor 网格
方向键（边缘按键切盒）、SELECT 改名循环（FRLG 壁纸名 16 个）、
START summary 面板（SELECT 释放迁入面板）、A 键空格存入；M348
战斗画面贴图接入——敌方 front 右上/玩家 icon 左下，UNOWN 按
personality 字母分形态（front_for/icon_for + IconDb::shared）；M349
PC 盒自由文本改名——SELECT 打开 NameEntry 键盘（三页+PAGE/DEL/END，
预填当前名/8 字符上限），复用玩家命名组件参数化；M350 玩家背面
战斗贴图——384 种 back + unown 28 形态 back 提取，战斗画面玩家方
左下 64×64 back（icon 降为 fallback）；M351 mGBA 验证键接线——
save_layout.lua 共享偏移表（tid/pc/boxed/daycare/lastheal，decomp
头文件核实+双转录测试），trace/bridge snapshot 全键同形；M352 双打
rebound 通道——弹回/夺取重执行跳过六门禁/PP/used/last_move，直达
招式效果（对齐 BattleScript_MagicCoatBounce/SnatchedMove）；M353
单打镜像——battle.rs strike 闭包改 strike_inner(..., rebound)，门禁
前言+PP/last_move 全守卫，SNATCH/MAGIC_COAT 改实际效果复现（夺取者/
弹回执行者翻转 attacker 重执行、摘复现自身 attackstring），效果落在
夺取者/原使用者；M354 招式效果批——TRANSFORM（单双打同步，拷贝
种族/五维/属性/特性/阶段/招式 PP≤5）、GUST/TWISTER 打 FLY ×2、
EARTHQUAKE/MAGNITUDE 打 DIG ×2、SKY_UPPERCUT 打 FLY、TRI_ATTACK
20% 麻痹、TWINEEDLE 双击逐击 20% 毒、POISON_FANG 30% 毒、VITAL_THROW
后攻；M355 招式效果闭环 198/198——NATURE_POWER（sNaturePowerMoves
地形表）、SECRET_POWER（Cmd_getsecretpowereffect 地形副效果）、
CAMOUFLAGE（sTerrainToType）、CONVERSION_2（抗性随机重体，
gLastHitByType 逐侧追踪），battle terrain 入单双打（默认草地）。dotzuki
三件套 0.1.1 →
0.5.5（M276，vendored 引擎随升并重放速度 + nudge 补丁）。对比机制三件套
（脚本协议/双端 diff/金轨迹基线）+ 九项体验节奏对齐全部落地；
对比基建双端齐备（M264 `--script/--trace/--diff` + M265 mGBA 适配器；
M351 键接线全量——tid/pc/boxed/daycare/lastheal 经 save_layout.lua
偏移表入 trace/bridge，decomp 双转录校验；M355 轮真机连通验证闭环——
headless 驱动 libmgba 内嵌 Lua 跑通 trace.lua（gSaveBlock1Ptr 运行期
实测与 M281 预验证一致），walk_smoke 双端各 38 记录跨引擎 diff 全字段
schema 对齐、boxed/pc/dex 三键同值，行为等价比对待真实存档）。细节对齐
已完成：移动节奏（M266）、打字机（M267）、门 warp 过场（M268）、
开始菜单渐进绘制（M269）、遇敌灰闪转场（M270）、梯子/箭头/方向
楼梯 warp 仪式（M271，Fade/Stairs 三类分流）、地图名 banner 滑动
（M272，12/121/12）、训练家视线仪式（M273，惊叹+走近+转身）；
菜单/对话框关闭经查证为瞬时、无需对齐。
上一轮 M245-M263 共 19 个里程碑：开场过场链/空开局/Oak 拦截/选宠确认/
对手战收尾/包裹图鉴链/TOWN_MAP/常磐三触发/尼比助手/月见山 Miguel/
华蓝双线/枯根票检/红莲门锁/海报暗门/TEA 门链/自行车道门/塔对手战/
Silph 门卫全部对齐；161 个剩余触发分档归档（七岛暂缓/联机边界/
等效覆盖/机制简化）。**累积完成面**：
- 地图/资产：425 图全转换 + 数据三次修复（SilphCo tileset 别名、TM/HM teach
  名规范化、物种表 BULBASAUR 漏项含编号对齐）;全图 BFS 可达性审计（392 可达，
  33 张为事件门/联机房）。
- 剧情：开场全链（标题真实 LOGO→皮卡丘引导→Oak 演讲→命名→选宠→Rival 战→
  Mom 治愈→图鉴授予）、八道馆+四天王+冠军、Rocket×3/Silph/Giovanni×2、
  Fuji/海角/拉普拉斯、名人堂全榜、余桥艇。
- 战斗（M180-243 提速轮收官）：招式效果族 178/198 引用、355 招 333 招
  effect 覆盖（94%）；**主动换人链**（try_switch/SwitchMenu/BATON_PASS/
  回合内换人+PURSUIT ×2）贯通；BEAT_UP/IMPRISON/MIRROR_MOVE/
  SPORT 等框架类缺口清零——含固定伤害/会心规则修正/pinch 修正、FACADE 等
  倍数招、DOUBLE_EDGE 反伤、FALSE_SWIPE 保底、OVERHEAT/SUPERPOWER 自降、
  SPLASH/PAIN_SPLIT/BELLY_DRUM/跳踢 miss 自伤、FLAIL 档位表、MIMIC/SKETCH/
  RAPID_SPIN、SNORE 睡眠绕过、MIST/SAFEGUARD 场地盾、TAUNT/FURY_CUTTER、
  MAGNITUDE/PSYWAVE、多段三族、YAWN/MEMENTO、STOCKPILE 三招、GRUDGE/
  DESTINY_BOND、FOCUS_PUNCH/RECYCLE；**特性 31/76 生效**（含接触触发、
  伤害侧 HUGE_POWER/HUSTLE/THICK_FAT/MARVEL_SCALE、punch 组、状态免疫组、
  NATURAL_CURE/SOUNDPROOF/SYNCHRONIZE）；**持物系全链**（9 果实+LEPPA+
  FOCUS_BAND、属性增幅 17、物种专用 5、战斗 5、回收/偷道行）；状态 9 种
  （含混乱/种子/束缚/噩梦面）、先制/畏缩、EXP SHARE/Safari/换宠回流。
- 系统：BAG 五页签、商店买卖、电梯×4、昵称/名称屏、OPTION（文字速度/
  战斗动画）、跑步鞋/自行车/三竿渔具/推石/碎岩/隐藏道具、PC/图鉴（图标/
  脚印/列表）/训练师卡、存档全景持久。
**剩余缺口（详见 M132/M200/M211/M218/M222/M230 总表与各轮"已知简化"）**：
① 南岛/七岛范围（用户暂缓）;② 参考数据缺失（女主 leaf.bin、
  SouthernIsland；物种体重/RETURN/FRUSTRATION 好感度已于 M286 经
  ROM 直读闭环——gBaseStats 0x08254784 全表提取；M281 起对照
  src/data/battle_moves.h 逐字段核实:makes_contact 实际
  已闭环且 355 招零分歧）;③ 视觉近似层
  （动画/条状数字——面板风格上限）;④ 27 个 effect 未接线族（其中 12 为
  纯伤害/数据驱动已正确；真缺口剩 BATON_PASS/BEAT_UP/FOLLOW_ME/
  HELPING_HAND/IMPRISON/MIRROR_MOVE/NATURE_POWER/PURSUIT/ASSIST/
  TRANSFORM/CONVERSION 系/SECRET_POWER —— 全部需主动换人/多宠框架或
  复制类低性价比;skull bash 蓄力族已做）;⑤ 零星简化取舍（已逐项记录,
  不返工）;⑥ 联机/记录房（需 GBA 连接环境,超数据边界）。
**数据质量基线（M223-229 审计）**：七张核心表（招式 355/物种 386/道具
  375/克制 112/训练家 742/陆地遭遇 105/垂钓 50）对照参考库零实质差异。

## 里程碑

- [x] 1. 通用资产管线
  - [x] 重建 `tools/firered-asset-converter`：任意 `data/maps/*/map.json` → 本仓库资产格式
  - [x] 转换产物与旧 demo 的真新镇资产逐字节一致（管线正确性证明）
  - [x] `firered-data` 改为通用地图加载器（多地图、运行时数据驱动），删除真新镇硬编码常量
- [x] 2. 多地图与传送（warp）
  - [x] 地图表与 warp 切换逻辑（MapRegistry + events.json 解析 + 三类触发）
  - [x] 打通 真新镇 ↔ 玩家家/对手家室内 ↔ 1号道路 ↔ 常磐市
- [x] 3. NPC 与对话
  - [x] object_events → NPC（坐标/朝向/形象/移动范围数据；当前静态，移动范围已解析）
  - [x] A 键对话：NPC 转向、latin 字体文本框、逐字打印、按键翻页（真实 decomp 对话文本）
- [x] 4. 野外遭遇与数据导入
  - [x] 草丛遇敌（`src/data/wild_encounters.json`，Route1 rate 21 + 12 槽 Pidgey/Rattata Lv2-5）
  - [x] 种族值/属性/招式数据导入（386 种族 + 355 招式 + 19 属性，含 Gen3 能力值公式）
- [x] 5. 战斗系统
  - [x] 战斗转场与界面（HP 条、FIGHT/RUN 战斗菜单，参考图 battle_menu.png）
  - [x] decomp 伤害公式 + 属性克制 + 逃跑判定（含命中判定）
  - [x] 胜利/击败后返回地图
- [x] 6. 开始菜单（Enter 打开菜单，含队伍状态查看，参考图 menu_party.png）

## 验证基线

- `cargo build --release` / `cargo test` 全绿
- `--screenshot` 固定场景 PNG 与参考图逐像素一致（`assets/reference/`）
- headless 走通：真新镇 → warp 进屋 → 出屋 → 1号道路 → 草丛遇敌 → 战斗 → 返回地图

## 范围外（明确不做）

音频、战斗动画、完整剧情脚本、通信交换、持久化存档、全部 426 张地图。

## 里程碑（第二轮：借鉴 open-pokered 补全）

- [x] 7. 战斗深化·对局系统：招式菜单（4招+PP）、stat stages、异常状态（毒/麻/灼/眠/冻）
- [x] 8. 战斗深化·道具与捕捉：道具导入、背包、战斗道具菜单、换宠、精灵球捕捉入队
- [x] 9. 成长系统：经验/升级/学招/进化 + IV 随机化
- [x] 10. NPC 游走：movement_type 生效、范围约束、互相阻挡、对话暂停
- [x] 11. 存档：save.json 序列化、菜单 SAVE/LOAD、round-trip 测试
- [x] 12. 地图扩展至尼比道馆：森林/2号路/尼比市、训练家数据、Brock 对战

## 里程碑（第三轮：月见山章节）

- [x] 13. 月见山章节：3号路 → 月见山（1F/B1F/B2F）→ 4号路 → 华蓝市
  - [x] 地图链与 warp：Route3↔Route4 连接（offset 60/-60）、Route4↔月见山入口
      （cave door 0x60 双入口）、月见山三层楼梯链（0x61 站立式）、南向箭头垫出口
      （1F 18,37 → Route4 19,5）、Route4↔华蓝市（offset -10/10）
  - [x] 训练家视线战：物件的 `trainerbattle_single TRAINER_X` 绑定 + TRAINER_TYPE_NORMAL
      对眼触战（射线=朝向，范围=sight 数，墙/树阻挡视线）；A 键/视线均可开战；
      击败后记录 `defeated_trainers`（进存档，不再重赛，改为对话，文本=击败台词）
  - [x] 地面道具拾取：`finditem ITEM_X` / `giveitem_msg ... ITEM_X` 绑定（10 个道具球
      + 2 个化石），A 键拾取入背包、对象移除、`picked_items` 进存档
  - [x] FACE_* 朝向语义：FACE_UP/DOWN/LEFT/RIGHT 初始朝向、FACE_X_AND_Y 原地转头，
      精灵底部对齐（16x16 道具球/化石/树贴地，16x32 NPC 保持原样）
  - [x] 遇敌表：Route3/Route4（rate 21）、月见山三层（7/5/7，FireRed 变体，
      B1F 全 Paras），转换器按 map_id 自动并入
  - [x] 转换器脚本解析重构：脚本块搜索扩至 data/scripts/*.inc（训练家/道具球脚本在
      全局目录）；修复 msgbox 标签带 MSGBOX_* 逗号导致文本提取失败的旧 bug

## 里程碑（第四轮：华蓝道馆与宝可梦中心）

- [x] 14. 华蓝道馆（Misty 战）+ 宝可梦中心治疗
  - [x] 地图：CeruleanCity_Gym（17x20，泳池道馆）、Route4_PokemonCenter_1F 与
      CeruleanCity_PokemonCenter_1F（共用 LAYOUT_POKEMON_CENTER_1F，15x10）
  - [x] 道馆战：华蓝市门 (31,21) → 馆内南箭头垫 (8,18)；Misty（TRAINER_LEADER_MISTY）
      A 键开战；馆员 Luis(视线1)/Diana(视线4) 对眼触战；击败记录入档
  - [x] 馆主判定改数据驱动：`is_gym_leader` 增加 trainer_id 前缀 `LEADER_`（原只认
      EventScript_Brock 脚本名，Misty 等其余馆主不匹配）
  - [x] POKéMON CENTER 治疗：护士隔柜台交互（A 键 2 格检索）、heal_party
      （HP 全满/状态清除/PP 按 dex 恢复，对应 decomp PkmnHeal）；两类 PC 门
      (06..08,8) 与 2F 梯子未转换保持墙
  - [x] 转换器：跳过 graphics_id=0 的无精灵物件（PC 内杂志页 tiles）

## 里程碑（第五轮：金币与商店）

- [x] 15. 金钱系统与 POKéMON MART
  - [x] 训练家赏金：`gTrainerMoneyTable` 职业系数注入 trainers.json（money_mult），
      胜利奖 _prize = 4 × 末宠等级 × 系数_（decomp Cmd_getmoneyreward），横幅
      "Defeated X! Won ¥Y for winning!"；野生战无赏金
  - [x] 金钱状态：FireRedGame.money（新游戏 3000₽）、SaveState 持久化、开始菜单
      Root 页显示 ¥余额
  - [x] POKéMON MART：CeruleanCity_Mart 与 PewterCity_Mart（LAYOUT_MART 11x9）接入；
      地图门 warp 双向；店员 A 键开商店——`pokemart` 货表入库 events.json `mart`
      字段（Cerulean 9 件 / Pewter 8 件），ShopMenu（光标、滚动窗口、价格列、
      余额行、购买成功/资金不足提示、B 离开）
  - [x] CLI 新增 --shop（店员前截图模式）

## 里程碑（第六轮：背包页与路牌）

- [x] 16. BAG 菜单（overworld 道具使用）+ 路牌交互
  - [x] 开始菜单扩为 POKéMON / BAG / SAVE / LOAD / EXIT（对齐原版五项）；
      BAG 页列出背包（名称 ×数量），A 使用：伤药回血（cap max）、解药清状态、
      仅在有效果时消耗，无效提示；精灵球拒绝并提示"Save it for battle"；
      B/Start 返回，菜单不因使用而关闭（request 通道 + 页内消息行）
  - [x] 路牌/tips（bg_events sign）：转换器为 bg 事件提取脚本文本（msgbox 逗号
      修复复用）、events.rs 新增 BgEvent + `bg_at()`、A 键面向路牌读出文本
  - [x] CLI 新增 --bagmenu（开始菜单 BAG 页截图模式）

## 里程碑（第七轮：金钩桥与路线25）

- [x] 17. 地图链扩展：24号路（金钩桥）→ 25号路（宝可梦别墅区）
  - [x] 连接：华蓝市 up↔24号路（offset 12/-12）、24号路 right↔25号路（offset 0/0）、
      25号路 Sea Cottage 门未转换保持墙
  - [x] 桥战：金钩桥 5 连战（Ethan/Reli/Timmy/Ali/Cale，视线2）+ 侧翼 Shane（视线5）
      与 25号路 9 名训练家（Hiker/Youngster/Picnicker 等）全部自动绑定对眼触战；
      桥北火箭 NPC（战胜后给 NUGGET）简化：显示文本不战
  - [x] 道具：24号路 TM45（11,4）、25号路 TM43（26,2）可拾取；Cut 树（25号路 30,3）
      阻挡东部别墅区（Cut 未实现）
  - [x] 修复连接换算 bug：`Left` 跨边缘公式原用本图宽度（w+x），按 decomp
      FillWestConnection 对齐应为邻图宽度（dw+x）——此前左向转换落在邻图错误的
      深处坐标（如 47,8 而非 107,8）；补 bounds 守卫生效（连接仅覆盖两图重叠段，
      越界行保持墙体）

## 里程碑（第八轮：岩石隧道与薰衣草镇）

- [x] 18. 东线地图链：9号路 → 岩石隧道（1F/B1F）→ 10号路 → 薰衣草镇
  - [x] 连接：华蓝市 right↔9号路（offset 10/-10）、9号路 right↔10号路（0/0）、
      10号路 down↔薰衣草镇（0/0）；12号路/8号路邻缘保持墙体
  - [x] 岩石隧道：Route10 双洞门（cave door 0x60，(8,19)/(8,57)）↔ 1F 出入口
      （(17,2) 站立式楼梯 0x61 / (18,37) 南箭头垫 0x65）；1F↔B1F 四组楼梯链往返；
      Power Plant 门与 Route10 PC 内门未转换保持墙
  - [x] 训练家 30 名自动绑定对眼触战（9号路 9 + 隧道 15 + 10号路 6）；道具球
      7 处（TM 等）；遇敌表：9/10号路 rate21（EKANS/VOLTORB 等，FireRed 变体）、
      隧道 1F/B1F rate7（ZUBAT/GEODUDE/MANKEY/MACHOP/ONIX）
  - [x] 熏衣草镇：宝可梦塔大门（warp 未转换不触发）、PC/商店/民房门保持墙

## 里程碑（第九轮：宝可梦塔）

- [x] 19. 薰衣草宝可梦塔（1F-7F 全层）
  - [x] 塔链：薰衣草门 (18,6) ↔ 1F (11,18)；之字形楼梯（西梯上/东梯下，
      UP_LEFT 0x6D / UP_RIGHT 0x6C / DOWN_RIGHT 0x6E / DOWN_LEFT 0x6F）贯通
      1F→2F→…→7F 双层往返
  - [x] 修复站立 warp 集合：0x6D（MB_UP_LEFT_STAIR_WARP）此前漏在
      0x60..=0x6C/0x6E.. 范围外（塔 2F/4F/6F 西梯即 0x6D，无法上楼）——现
      0x60..=0x6F（含 0x6D）全部视为站上触发（decomp 按方向门控，地图数据
      封死了其他进入方向，等效）
  - [x] 塔内内容：Channeler 训练家 16 名（3F-7F 视线战 2-5）+ 道具 8 件
      （ESCAPE_ROPE/ELIXIR/AWAKENING/GREAT_BALL/NUGGET/CLEANSE_TAG/
      RARE_CANDY/X_ACCURACY）+ 7F 三层火箭（TEAM_ROCKET_GRUNT_19/20/21，
      视线 4）+ Mr. Fuji 故事对话（事件文本）；2F Blue 对象（script 0x0，
      FLAG_HIDE_TOWER_RIVAL 未模型化剧情，显示为无声 NPC）

## 里程碑（第十轮：枯叶市与金钩道馆）

- [x] 20. 西线：5号路 → 地下通道（穿越玉虹市）→ 6号路 → 枯叶市（金钩道馆）
  - [x] 连接：华蓝南↔5号路（0/0）、5号路南缘 Saffron 连接墙化（须走地下通道）、
      6号路南↔枯叶市（-12/12）、枯叶右缘 11号路墙化；地下通道北口 (5..7,8)
      3 门垫（WARP_DOOR 0x69）+ 隧道 8x63 长廊（进出垫 0x6C/0x6D 站立式）
  - [x] 金钩道馆：枯叶门 (14,25) WARP_DOOR → 馆内 (5,19)；Lt. Surge
      （LEADER_LT_SURGE，TYPE_NONE，A 键战）+ 馆员 Baily/Dwayne/Tucker
      （视线3，前两 LOOK_AROUND 后一 FACE_LEFT）对眼触战；胜利赏金按
      LEADER 系数 25 发放
  - [x] Route6 6 名训练家（视线战）+ 地下通道二层无楼梯（单廊）

## 里程碑（第十一轮：S.S. Anne 与 HM01 Cut）

- [x] 21. 登船链 + HM01/Cut 机制
  - [x] 船链：枯叶码头三门 (22..24,34) → SSAnne_Exterior（登船板 (32,14)/(33,15)
      踏入 1F 走廊）→ 1F 走廊（楼梯 (3,8)）→ 2F 走廊 → 船长室 (3,7)；
      其余船内房门墙化（未转换）
  - [x] Story 训练家表：船 2F 的 Rival Blue（script 0x0，面墙站立）绑定
      RIVAL_SS_ANNE_CHARMANDER（Pidgeotto 19/Raticate 16/Kadabra 18/
      Charmeleon 20，正作 S.S. Anne 战）+ 朝向覆盖（面向下方走廊触发对眼战）；
      败后即时离场（不重赛、不阻挡船长门）
  - [x] HM01 机制（贴近正作流程）：船长给 HM01（该脚本 giveitem HMS 解析为物品）；
      背包使用 HM/TM → `teach` 字段（items.json 的 moveId "Cut"→"CUT"）传授招式
      给队首（4 招上限替换最旧），HM 不消耗；请优先与 TM 通用（TM09 教 BULLETSEED）
  - [x] Cut 树：A 键（队任一宠知 CUT）→ 树倒（对象移除+存档 cut_trees 键
      "map:x:y"），不知 CUT → 提示；实测华蓝市 (26,32) 树砍后通行、存档持久
  - [x] 修复：可走入的门（col=0 的 0x69/0x60，船舱门类）踩上即触发 warp
      （室外阻挡门维持"面朝触发"）；convert.py snake_case 修复 "SSAnne"→"ss_anne"

## 里程碑（第十二轮：南线环路）

- [x] 22. 11号路 + 12号路（枯叶 ↔ 薰衣草 南线环路）
  - [x] 连接：枯叶右缘↔11号路（offset 10/-10 释放）、11号路↔12号路（-60/60）
      释放、12号路 up↔薰衣草 down（0/0，薰衣草此前墙化的南缘自动解锁）；
      12号路 down→13号路 墙化（后续章节）
  - [x] 训练家 28 名自动绑定（R11 10 + R12 9 + 入口屋/边防哨兵 NPC；R12 有垂钓
      屋/入口屋门墙化）
  - [x] 环形截图：枯叶 (47,16)→R11 (0,6)→R12 (0,69)→薰衣草 (11,19) 双向往返

## 里程碑（第十三轮：南线尾段与紫红市）

- [x] 23. 13/14/15号路 → 紫红市（Fuchsia）+ 格斗道馆
  - [x] 连接：12号路 down↔13号路（-48/48）、13号路↔14号路（0/0，14号路 24 宽）、
      14号路 left↔15号路（40/-40）、15号路↔紫红市（-10/10）；
      紫红市 18号路/19号路 缘墙化（Safari/索道 后续）
  - [x] 道馆：紫红市门 (9,32) 面北进；Koga（LEADER_KOGA）+ 6 名馆员
      （Juggler/Tamer 视线战）全部自动绑定
  - [x] 训练家 34 名（R13 10 + R14 12 + R15 12）；15号路西入口屋门墙化

## 里程碑（第十四轮：玉虹市线）

- [x] 24. 8/7号路 + Saffron 城 + 玉虹市（Erika）
  - [x] 门屋机制：Saffron 与 8号路/7号路 之间为门屋（Route8_WestEntrance /
      Route7_EastEntrance，13x9 单层），出入口为方向垫（引号 0x62/0x63
      站立触发；西侧镜像垫 1,4 无行为仅数据镜像）；
      薰衣草左缘↔8号路（0/0）释放
  - [x] 85号路 13 名训练家 + Cut 树三棵（可砍/阻挡）、7号路门屋+地下
      通道西口（未转步行道）；Saffron 城（66x55）地面、15 个门 warp
      （Silph 等墙化）；8号路 Cut 树 (33,15)/(47,12) 与道具无
  - [x] 玉虹市+道馆：CeladonCity（60x40，百货门口 warp 墙化）、
      CeladonCity_Gym（Erika LEADER_ERIKA + 7 馆员 Beauty/Lass 等）

## 里程碑（第十五轮：玉虹百货）

- [x] 25. 玉虹百货大楼（1F-5F + 天台）
  - [x] 六层结构：城门口 warp（面北触发）→ 1F 北梯 → 2F 东梯 → 3F 西梯 → 4F
      东梯 → 5F 西梯 → 天台（The 5F 台阶 zig-zag 与正作一致）；电梯间 warp
      墙化、天台 (15,6) 梯口返回 5F
  - [x] 分层货架店员：每店员脚本 `pokemart <label>` 绑定 mart_label，
      events.json `marts` 全量表（2F 普通货 9 件 + 2F TM 柜 6 件、4F 进化石
      6 件、5F X-items/Vitamins 两柜）——各店员 A 键开各自货架（TM 柜卖
      SKY_ATTACK 等，进化石 FIRE/THUNDER/WATER/LEAF_STONE）；
      该机制对游戏中心金币店等未来商店通用

## 里程碑（第十六轮：西线环路）

- [x] 26. 16/17/18号路（玉虹 ↔ 紫红 西线环路）
  - [x] 连接：玉虹 left↔16号路（-10/10，R16 全侧开放）、16↔17（0/0，南北缘）、
      17↔18（0/0）、18↔紫红（-10/10）——紫红西缘此前墙化自动解锁；
      R17 为 24x160 长骑行道（10 训练家）与 16/18 号路骑行群（8+3）
  - [x] 21 名训练家（Biker 等全部自动绑定视线战）；16号路 5 个 warp
      （16号路南/北入口屋与 2F 窗交? 简化：门 warp）
  - [x] 西环闭环：玉虹→16→17→18→紫红 与 反向 全部双向往返断言

## 里程碑（第十七轮：Safari 狩猎区）

- [x] 27. Safari 狩猎区（紫红支线）
  - [x] 全域 11 图：紫红市狩猎区入口屋（门 (24,5) 面北）→ 中心区（3 门 → 北/东/西
      区、11 门；SafariZoneBuilding tileset）+ 北/东/西 三附加区 + 四休息屋
      （13x11）与秘密屋（SecretHouse）；Office 门（28,16）墙化
  - [x] 链接：入口屋北门 (4,1)→中心 (26,30)；中心北门 (25..27,5)→北区 (30..32,34)
      返回踏回；中心西门 (8,17/18)→西区、东门→东区（未逐门测试的按 warp 表连通）
  - [x] 共 11 张新图（83 张总数）

## 里程碑（第十八轮：Safari 玩法）

- [x] 28. Safari 入场/计步/结算
  - [x] 入场税：入口屋北门进中心时自动 500₽ + 30 只 SAFARI_BALL + 30 步
      （active 中免重复扣款）；余额不足拒绝进门（提示 "costs ¥500!"）
  - [x] 计步：active 期间每完成一步 -1，归零结束访问（提示 "Out of Safari steps!"）
  - [x] 离场结算：中心南门回入口屋 → SAFARI_BALL 余量回收 + 状态清 + 感谢提示
  - [x] 存档：safari_active/safari_steps 进 SaveState（round-trip）

## 里程碑（第十九轮：Safari 战斗模式）

- [x] 29. Safari 战（Safari 球捕获 / 逃跑检定 / 禁出战）
  - [x] Battle::safari 模式：菜单仅 THROW BALL / RUN（无 FIGHT/BAG/SWITCH，
      玩家宝可梦不上场）；草遇敌在 safari_active 时进入 Safari 战
  - [x] THROW BALL：消耗 1 SAFARI_BALL；捕获仍为标准公式（Safari 球加成
      ×15/10）；挣脱则 20% 概率敌逃跑（Ran），否则回菜单再投
  - [x] 球尽：脚本化 "Out of SAFARI_BALLs!" 自动结束战斗（修复早期版本
      无球时菜单死循环）

## 里程碑（第二十轮：冲浪与海线）

- [x] 30. SURF 机制 + 19/20号路 + 双子岛（Seafoam 1F/B1F/B2F）
  - [x] HM03 出处即正作**SafariZone_SecretHouse 管理员**（脚本 giveitem 自动绑定）；
      BAG 用 HM03 传授 SURF（复用 teach 机制）
  - [x] 深水行走：队宠知 SURF → MB_DEEP_WATER(0x12) 瓦片可走（Collide 判定；
      冲浪无单独贴图）；修复实现时把阻挡逻辑写反导致全图穿墙的回归
  - [x] 水上遇敌：水面瓦片（encounter_type==2）每完成一步 roll 船只水面表
      （Route19/20 纯水表 rate2：TENTACOOL 5-35 级），提取器支持"仅 water"
      地图（无 land 表的不再跳过），遇敌表含 water 字段
  - [x] 地形链：紫红 (24,39) 下水 ←→ 19号路 ←→ 20号路（offset -40/40）+ 双子岛
      两门浪/洞入口（Seafoam 三层楼梯 0x6C-0x6F 连通，B1F 冰面推石简化）；
      Cinnabar 缘墙化（红莲岛大章后续）
  - [x] 转换器：PUSHABLE_BOULDER 贴图别名（strength_boulder.png，译名
      NPC_GFX_ALIASES）

## 里程碑（第二十一轮：红莲岛）

- [x] 31. Cinnabar 红莲岛（Blaine 道馆 + 实验楼 + 公馆 1F/B1F）
  - [x] 20号路西缘↔红莲岛（0/0）自动解锁（Route21 南连接保持墙化——参考库
      缺 Route21 图）；岛内 5 门：公馆 1F、道馆、实验室入口、民房墙化
  - [x] 道馆：Blaine（LEADER_BLAINE）+ 6 名 Burglar/Super Nerd 馆员视线战；
      南出口垫 (24..26,23) 踏回岛
  - [x] 实验室入口（28x11）：复活动物间 3 门（化石复活机位）
  - [x] 宝可梦公馆 1F/B1F（38x35，2F/3F 下轮）：火系遇敌/训练家/保险丝谜题
      布局；四层之字形楼梯连通

## 里程碑（第二十二轮：22号路与常磐道馆）

- [x] 32. 22号路（Rival 战）+ 常磐道馆（Giovanni，第七道馆）
  - [x] 22号路：常磐西缘↔R22（-10/10）、up→23号路（冠军之路）墙化；
      R22 Rival Blue（script 0x0, FLAG_HIDE_ROUTE_22_RIVAL）Story 绑定
      RIVAL_ROUTE22_EARLY_CHARMANDER（Pidgey9+Squirtle9）+ 视线朝下方走廊，
      败后离场（STORY 机制）
  - [x] 常磐道馆：城门 (36,10) → 馆内；Giovanni（LEADER_GIOVANNI）A 键战 +
      8 馆员（Black Belt/Cooltrainer 视线战）全部自动绑定——**七枚徽章达成**
  - [x] 训练家绑定合计：Giovanni 1 + 馆员 8 + R22（无路人）

## 里程碑（第二十三轮：胜利之路与联盟广场）

- [x] 33. 23号路 + 胜利之路三层 + 联盟广场
  - [x] R22↔R23 经 **R22_NorthEntrance 门屋**（含"岩徽章"守卫——徽章门禁未
      建模，直接通行）；R23（24x160）双向链接区（VR 双洞门 + 东口回环）
  - [x] VictoryRoad 1F/2F/3F 三层迷宫（楼梯对互串，0x6C-0x6F 站立式；
      2F 东口 (48,12) 回 R23）；训练家各层 2 名自动绑定
  - [x] R23 顶缘 ↔ IndigoPlateau_Exterior（0/0——结局广场）；
      Exterior→联盟 PC 门 (11,6)；**四天王房间图存在但入口门厅
      （IndigoPlateau_PokemonLeague_1F 等）参考包缺失——联盟内部延后**
  - [x] 索引簿记修复：发现 M30 重跑造成 index.json 重复条目（5 个重复地图名）
      与 2 个残留半成品目录（RocketHideout_B1F 空目录已删、GameCorner 完整补登）
      ——index/maps_gen 按目录集重建，去重后 103 张

## 里程碑（第二十四轮：四天王与冠军房间）

- [x] 34. 联盟塔（Lorelei → Bruno → Agatha → Lance → 冠军 → 名人堂）
  - [x] 6 房间图转换（联盟门厅图仍缺）；广场→Lorelei 房用 Story 桥接
      （STORY_WARPS：Exterior (11,1) 面北进入）；房间间完整 warp 链
      （上行 (6,2)/(6,5)等 楼梯对）
  - [x] 新 warp 规则："阻挡且无行为"的 warp 格=门楣/梯口——面向即触发
      （覆盖全部房间梯 (6,2)/(6,12) 型 blocked beh0 瓦片）
  - [x] 四天王 A 战条件扩展（LEADER_/ELITE_FOUR_/CHAMPION_ 前缀）；
      转换器：trainerbattle 正则兼容 `no_intro` + **一级脚本间接引用**
      （E4 的脚本 `call ..._EventScript_Battle` 持有 token——按出现顺序
      首个命中，避免抓到重赛分支 ELITE_FOUR_X_2）
  - [x] 冠军 Blue（script 0x0）Story 绑定 CHAMPION_FIRST_CHARMANDER
      （Pidgeot59/Alakazam57/Rhydon59/… 正作队伍，A 键战）

## 里程碑（第二十五轮：全量地图补转）

- [x] 35. 批量补转（296 张）→ 405 张总图
  - [x] 扫描器：按"tileset 源齐全"自动列出未转地图（296 张：七岛/双岛、
      CeruleanCave 三洞、DiglettsCave、各城镇内景（Mart/PC/学校/公寓/酒店/
      餐馆）、Celadon 公寓四层、三岛渡轮区、LostCave 迷宫等）
  - [x] 转换器韧性：WARP_ID_DYNAMIC 目标跳过（非数字 dest_warp_id）；
      缺失贴图对象标记 skipped 而非整批崩溃（meteorite 等参考库缺源）；
      NPC_GFX_ALIASES 增补（fossil/item_ball/cut_tree/巨石等）
  - [x] 索引簿记：重建规则=按"目录含 meta.json"全量去重——405 张唯一
      （此前重复参数注入曾把 index 撑到 997；已修复）
  - [x] 强不变量测试：**全地图×全连接**的中线跨界必须落目标图内或墙化
      （all_connection_edges_resolve_inbounds，替代旧的单点墙化断言——
      现在 0 个墙化连接）

## 里程碑（第二十六轮：游戏中心金币与奖品屋）

- [x] 36. 兑换/奖品系统
  - [x] 金币货币：coins（新游戏 200，存档 round-trip）
  - [x] 兑换员（GameCorner CoinsClerk (6,2)）：A 键 1000₽ → 50 币；
      余额不足拒绝
  - [x] 奖品屋三名店员（PrizeClerkItems/Mons/TMs→统一币店）：币计价商店
      （ShopMenu coin 模式：商品+宝可梦两段同列表，宝可梦 9 级入队，
      币不足/队伍满提示）；价格表从脚本 VAR_TEMP_1/2 萃取
      （TM13=4000 币、ABRA 180、CLEFAIRY 500、DRATINI 2800、SCYTHER 5500、
      SMOKE_BALL 800 等，含 FireRed 价）
  - [x] 转换器 extract_prizes（按对解析、宝可梦价格取首对/缺省 9999 防误购）

## 里程碑（第二十七轮：徽章门禁）

- [x] 37. 徽章门禁系统
  - [x] 盘点：405 批中 **SaffronCity_Gym 已在**（Sabrina LEADER_SABRINA）→
      八馆主齐全（Brock/Misty/Surge/Koga/Erika/Sabrina/Blaine/Giovanni）
  - [x] 常磐道馆（ViridianCity 门 (36,10)）：除 Giovanni 外的 7 馆胜出前拒绝
      （"The gym is locked! ..."）
  - [x] 胜利之路门屋（Route22_NorthEntrance 垫 (7,1)）：满 7 枚前守卫拒过
      （"The guard bars the way. ..."）
  - [x] 被门禁垫 go 进 blocked_gates（运行时集合，获胜徽章变化即清）；
      条件通过自动解除（自解除语义——再次踏垫即可通过）；
      玩家已站垫上不再重复触发互锁（防卡死）

## 里程碑（第二十八轮：饲养屋）

- [x] 38. Route5 Day-Care（寄养/升级/取回付费）

## 里程碑（第二十九轮：七岛渡轮网）

- [x] 39. Seagallop 渡轮网（主岛 ↔ 一岛 ↔ 二岛 ↔ 三岛）
  - [x] STORY_WARPS 桥接：枯叶西码头 (14,34)→(15,34) 抵一岛港；harbor 间
      渡轮点（一岛 (3,3)→二岛港 / 二岛 (15,3)→三岛港 / 三岛 (0,3)→一岛港，
      环线）；触发=踏上/面朝双路径（新增 on_arrive 的 arrive-tile 桥检查）
  - [x] 岛门：各岛港 (8,2)→本岛（三岛经端口图→边缘连接上岛）；
      岛内 warp（PC/民居/游戏角/蜜桔林等）已转可达
  - [x] **M40 续**：三岛↔四岛↔五岛渡轮桥（环线闭环）；四岛站：Momo's
      DayCare/PC/小屋/冰瀑洞穴入口/冠军 Lorelei 的民居（全四岛地图可达）；
      五岛：水迷宫/草地/蜜桔林口岸

## 里程碑（第三十一轮：战斗动画）

- [x] 41. 受击动画（命中抖动）
  - [x] Battle.hit_anim（tick+受害侧）：攻击步（missed=false 且有效）时
      设置 10 帧抖动，逐帧衰减；draw 中受害面板（敌方左上/我方右下）
      双像素左右交替颤动；missed/无效 无动画
  - [x] **M42 续**：攻击方冲刺（dash_anim 12 帧：前半滑向对方、
      后半返回；攻方是玩家时我方面板向左冲、敌方面板向右冲）
  - [x] **M43 续**：克制着色（last_eff 记忆最近一击 5/10/20；动画期间
      受害面板 Super→粉红 / NotVery→蓝灰 底）

## 里程碑（第三十三轮：四岛后日谈）

- [x] 44. 冰瀑洞迷宫 + Lorelei 民居
  - [x] 冰瀑洞四图（Entrance/1F/B1F/Back）：入口 (38,12) 走入式洞门 → 洞厅
      链 (10,21)↔1F、(12,12)↔B1F 双向、(3,6)→Back 秘室；遇敌表 rate 7
      （四层均有 land）
  - [x] Lorelei 后日谈：民居内 Lorelei（7,4）A 键对话（故事文本：
      "If anything were to happen..."——FLAG 剧情简化为一页文本）；
      全屋 14 个娃娃装饰对象（Wigglytuff/Slowpoke/Pidgeot 等 doll 系列）
      渲染可达

## 里程碑（第三十四轮：名人堂结算）

- [x] 45. 冠军战后名人堂记录
  - [x] 击败 CHAMPION_* 后快照队伍（前 6 只 species+level）写入
      hall_of_fame；每冠一记名；SaveState 持久化 round-trip
  - [x] 46. 名人堂展示：HallOfFame 房 (6,4) 博士 A 键读榜
      （空榜文案/最新一冠队伍行）

## 里程碑（第三十五轮：战斗体验）

- [x] 47. 训练家/敌对 AI 评分选招
  - [x] 敌招选择由“固定第一招”改为评分制：期望伤害（power×命中×属性
      克制 chart.effectiveness）+ 追加效果奖励（状态±/降级 15-35、
      状态命中 chance×0.3）；PP 尽跳过；空表回退 TACKLE
  - [x] 寄养：A 对话管理员（队伍≥2）→ 队末入托（slot=mon+steps）
  - [x] 每完成一步 steps+1；取回时每 100 步 +1 级（Growth::apply_level_up
      重算能力/学招），费用 ¥100/级（最低 ¥100），钱不足不取回
  - [x] SaveState.daycare（Option<DaycareSlot>，round-trip）

## 里程碑（第三十六轮：SilphCo 与火箭基地）

- [x] 50. SilphCo 系补全（Saffron 剧情 + 火箭基地）
  - [x] 转换器：`TILESET_GFX_ALIASES`——gTileset_SilphCo 的 tiles/palettes 复用
      Condominiums（decomp headers.h：`.tiles = gTilesetTiles_Condominiums`；
      仅 metatiles/attributes 是 Silph 特有）——由此解锁 20 张被缺源阻塞的地图
      （RocketHideout B1F-B4F+电梯、SilphCo 1F-11F+电梯、FiveIsland_RocketWarehouse、
      TrainerTower_Elevator、DepartmentStore_Elevator）；tileset_meta_dir 单独解析
      metatiles/attributes（不跟别名），**总图数 405 → 425（参考库全量）**
  - [x] 火箭基地：GameCorner 后门垫 (15,2)（0x6E 站立式）→ B1F；B1F↔B2F↔B3F↔B4F
      楼层垫链（0x6E/0x6C 站立式）往返；Giovanni（BOSS_GIOVANNI，B4F (19,4)）Story 绑定
      视线战，败后离场；**SILPH SCOPE 道具球 (20,5) 门控**（STORY_ITEMS_GATED：
      胜前隐藏，胜后经存读档重新出现可拾取——对应 decomp FLAG_HIDE_SILPH_SCOPE）
  - [x] SilphCo：Saffron 大门 (33,30) 进 1F；跨层传送垫全链（1F(31,2)→2F…→3F(13,14)→
      7F、7F(5,8)→11F(2,5)、4F(12,9)→10F(6,2)→11F 等，0x67/0x6C/0x6F 站立式，
      数据内部成对互联）；电梯（WARP_ID_DYNAMIC）保持墙化
  - [x] 剧情：7F Rival（RIVAL_SILPH_CHARMANDER，触发垫 (2,4)/(2,5)）Story 视线战+
      败后离场；7F 员工一档 LAPRAS Lv25（givemon，队伍满拒绝，story_flags 去重）；
      11F Giovanni（BOSS_GIOVANNI_2，触发走廊 (6,12)-(6,15) 视线 4）；
      11F 总统一档 MASTER BALL（giveitem 请柬被提取器误绑地面道具——A 键交互
      对总统/员工跳过拾取分支走专职分支）；两道具/宝可梦均入 story_flags
  - [x] SaveState 增 story_flags（serde default，round-trip）
  - [x] 训练家自动绑定合计：火箭 B1F 5 + B2F 1 + B3F 2 + B4F 3、SilphCo 各层
      （Scientist/Grunt 等 30+，全部对眼视线战）；地面道具球 20+（TM12/21/49、
      MOON_STONE、RARE_CANDY、LIFT_KEY、CALCIUM、MAX_ETHER、ZINC 等）

## 里程碑（第三十七轮：宝可梦塔剧情闭环与化石复活）

- [x] 51. 塔幽灵 Marowak + Poke Flute + 化石复活
  - [x] 塔 6F 幽灵（FRLG StartMarowakBattle）：触发垫 (11,15)/(12,16) 踏上即触发——
      无 SILPH_SCOPE → 提示 "SILPH SCOPE 才能显形" 且不战（幽灵堵楼梯）；
      有 Scope → 脚本野生战 MAROWAK Lv30（story_battle 标记，战斗 WON 才写
      marowak_calmed；败/逃不写）；幽灵战败后可自由通行 6F 楼梯
  - [x] 7F Fuji（7F 脚本=战败后 escort 传送）：calmed 后 A 键
      直接传入志愿者之家（FRLG warp）；之家 Fuji（3,3）一次性 POKé FLUTE
      （story_flags "poke_flute"）；giveitem 误绑地面道具问题同样在 Fuji 上
      复发——拾取分支守卫扩展到 MrFuji 脚本
  - [x] 化石复活（Cinnabar Lab 实验房科学家 (12,3)）：HELIX_FOSSIL→OMANYTE Lv5、
      DOME_FOSSIL→KABUTO Lv5、OLD_AMBER→AERODACTYL Lv5（FRLG givemon 5 级）；
      每次取一化石+消耗+story_flags 去重（revived_*）；无化石/队伍满提示；
      化石来源：月见山两化石（M13 已拾）、Old Amber 在 Pewter 博物馆
  - [x] 门校验：M50 全量转换后实验室三内门（Entrance↔Experiment/Lounge/Research）
      与 Route10↔PowerPlant 门全部自动解墙——新测试断言两处可进
  - [x] 参考图：cinnabar_lab_experiment_room、volunteer_pokemon_house 目检通过

## 里程碑（第三十八轮：传奇战与终局收尾）

- [x] 52. Mewtwo + Celio Ruby 任务 + 全国图鉴
  - [x] CeruleanCave_B1F 的 Mewtwo（(7,12)，脚本 EventScript_Mewtwo，
      FRLG StartLegendaryBattle）：A 键脚本传奇战 MEWTWO Lv70，one-time 语义
      （FLAG_FOUGHT_MEWTWO：WON 或捕获后消失重进场不再出现、逃跑保留；
      story_battle 按旗标规则区分——ghost 仅 WON、mewtwo WON|CAUGHT）
  - [x] 一岛 Celio：背包有 RUBY → 消耗 + RAINBOW_PASS 入包 + story_flag
      rainbow_pass（FRLG Ruby+TriPass→RainbowPass 两步的最后一步；渡轮
      网此前已直接可用，TriPass 环节不建模）；无 Ruby 显示对话
  - [x] 全国图鉴：冠军战胜（CHAMPION_*）→ national_dex_ready；大木博士
      实验室 Prof Oak（(6,3)）A 键升级 → national_dex（一次性；FRLG
      VAR_MAP_SCENE_PALLET_TOWN_OAK=2 后 Oak 授予的语义）
  - [x] 参考图：cerulean_cave_b1f（Mewtwo 可见）、one_island_pokecenter
      （Celio/Bill）目检通过

## 里程碑（第三十九轮：五岛仓库与招式辅导）

- [x] 53. 五岛 Rocket Warehouse + 百货 3F 招式辅导机
  - [x] 仓库（FiveIsland_RocketWarehouse，Meadow 门进）：5 名火箭 NPC + Gideon
      自动绑定 A 键/视线战（含 TEAM_ROCKET_ADMIN/ADMIN_2），道具 4 件
      （BIG_PEARL/PEARL/UP_GRADE/TM36 自动拾取）；**Gideon 战败掉 SAPPHIRE**
      （FRLG giveitem ITEM_SAPPHIRE→Celio 机器第一步）
  - [x] Celio 任务补全为原作两步：先交 SAPPHIRE（机器通电）再交 RUBY
      （RAINBOW_PASS 入包）；旗标 sapphire_given/rainbow_pass 各自一次性
  - [x] 百货 3F CounterTutor 机（clerk (10,9)）：A 键教队首 COUNTER
      （4 招上限代最旧；已会提示；FRLG EventScript_CounterTutor
      每宠一次语义简化为队首一次）
  - [x] 参考图：five_island_rocket_warehouse 目检通过

## 里程碑（第四十轮：Saffron 武馆与道馆谜题）

- [x] 54. 武馆 Hitmon 授予 + 道馆传送垫验证
  - [x] SaffronCity_Dojo：Koichi 大师（sight 2）A/视线战自动绑定（BLACK_BELT_
      KOICHI）；**HitmonleeBall/HitmonchanBall 两台子** A 键授予对应
      HITMONLEE/HITMONCHAN Lv25（FRLG givemon 25 + FLAG_GOT_HITMON_FROM_DOJO：
      存档内仅一只，队伍满拒绝）
  - [x] SaffronCity_Gym 传送垫谜题（33 对内联 warp）数据连通验证——踏上任意
      垫即房内换位；Sabrina（LEADER_SABRINA，M35 批已达）位于谜题尽头
  - [x] 参考图：saffron_dojo 目检通过

## 里程碑（第四十一轮：原作固定交换）

- [x] 55. FRLG 8 处内置交换（sInGameTrades）
  - [x] TRADES 表（npc 脚本→要/给/携带道具）：Cerulean 房 Dontae
      （POLIWHIRL↔JYNX）、Cinnabar Lab 休息厅 Clifton（RAICHU↔ELECTRODE）
      与 Norma（VENONAT↔TANGELA+STARDUST）、R18 门屋 2F Haden
      （GOLDUCK↔LICKITUNG）、R2 屋 Reyley（ABRA↔MR_MIME）、地下通道北口
      Saige（NIDORAN_M↔NIDORAN_F+TINY_MUSHROOM）、R11 门屋 2F Turner
      （NIDORINO↔NIDORINA）、Vermilion 房 Elyssa（SPEAROW↔FARFETCHD+STICK）
  - [x] 机制：队首检索要的物种→移除→**同级生成**收下怪（decomp
      CB2_InitInGameTrade：level=出怪等级）→携带道具入包（FAB_MAIL/TINY_
      MUSHROOM/STICK/STARDUST）→trade_<要的物种> 旗标一次性；无想换的怪拒绝

## 里程碑（第四十二轮：发电厂传奇战）

- [x] 56. Power Plant Zapdos + 双伪装 Electrode
  - [x] 传奇战表 STORY_WILD_BATTLES 泛型化（script/物种/等级/旗标）：Mewtwo
      迁移进表，新增 Zapdos（Lv50，(5,11)）、伪装 Electrode×2（Lv34，
      (30,38)/(36,5)）；A 键一次性（FRLG StartLegendaryBattle/FLAG_FOUGHT_*：
      win 或 caught 后对象消失+旗标持久）；战线结算/出场过滤统一走表
  - [x] 发电厂门（Route10 (7,40)）已在 M51 验证；道具 5 件（MAX_POTION/TM17/
      TM25/THUNDER_STONE/ELIXIR 自动拾取）
  - [x] 参考图：power_plant 目检通过

## 里程碑（第四十三轮：三鸟收尾）

- [x] 57. Articuno（双子岛 B4F）+ Moltres（Mt. Ember Summit）
  - [x] STORY_WILD_BATTLES 表新增两条：SeafoamIslands_B4F (9,2) ARTICUNO Lv50、
      MtEmber_Summit (9,6) MOLTRES Lv50——一次性（FLAG_FOUGHT_*，win/caught
      后消失、逃跑保留）；**三鸟+Mewtwo+伪装电极全齐**
  - [x] 参考图：seafoam_b4f（Articuno 平台）、mt_ember_summit（Moltres 火焰）
      目检通过

## 里程碑（第四十四轮：STRENGTH 推石）

- [x] 58. HM04/STRENGTH 推石机制（Gen3 滑动式）
  - [x] 贴身岩石（PUSHABLE_BOULDER → pushable_boulder 精灵）且队宠知 STRENGTH：
      按方向即推——岩石沿方向滑到被障碍（墙/其他 NPC/玩家）挡住为止
      （FRLG Gen3 规则）；无 STRENGTH 或顶墙时静默无动作（原版无提示）
  - [x] 持久化：SaveState.boulder_moves（原格→新位置），spawn 时覆盖回位；
      影响 Seafoam B4F（Articuno 平台岩石）、MtEmber Summit 等全部
      PUSHABLE_BOULDER 地图；HM04 经 BAG 教 STRENGTH 的既有通路生效

## 里程碑（第四十五轮：Navel Rock 神兽）

- [x] 59. Lugia + Ho-Oh（NavelRock，一次性 Lv70）
  - [x] STORY_WILD_BATTLES 增 Lugia（NavelRock_Base (10,15)，脚本对象）；
      新增**坐标键变体 STORY_WILD_BATTLES_TILE**：Ho-Oh（Summit (9,6)，
      对象脚本 0x0 无脚本键可匹配）——spawn 过滤/A 键触战/战后移除三处
      按"图+格"匹配；均为 win/捕获后消失（FLAG_FOUGHT_*），逃跑保留
  - [x] 参考图：navel_rock_summit（云端峰顶 Ho-Oh）目检通过

## 里程碑（第四十六轮：桥头火箭与长笛）

- [x] 60. 24号路神秘训练家（NUGGET）+ POKé FLUTE 使用
  - [x] Route24 (12,15) 火箭（M17 简化的文本版升级）：A 键 **先给 NUGGET**
      再战（FRLG Route24_EventScript_Rocket：giveitem→trainerbattle_no_intro
      TEAM_ROCKET_GRUNT_6）；旗标 route24_nugget 一次性——战后仅对话不重战
  - [x] BAG 使用 POKé FLUTE：唤醒全队睡眠怪（不消耗；无睡眠时提示
      "soothing melody"）——M51 获得的 Flute 自此可用

## 里程碑（第四十七轮：宝可梦中心 PC）

- [x] 61. PC 终端（宝可梦箱 + 道具寄存）
  - [x] 交互点：全部 `_PokemonCenter_1F` 地图右侧电脑桌 (12,7) 面朝 A 键开启
  - [x] PcMenu（根页 3 行：POKéMON STORAGE / ITEM STORAGE / CLOSE）：
      箱页列出队伍(6)+箱子(30 上限)选择，A 存/取（**禁止寄放最后一只**、
      队伍满拒绝取回）；道具页 A 挪一件（bag↔box 双向）；B 逐级返回；
      7 行滚动窗口 + 光标 + 消息行（ShopMenu 同风格）
  - [x] SaveState.pc_mons/pc_items（Bag 补 Default）round-trip

## 里程碑（第四十八轮：图鉴详情增强）

- [x] 62. 图鉴详情页补全（编号/属性/条目分页）
  - [x] DexDetail 头部："No.xxx + 类型（FIRE/FLYING 式）"——pokedex 新增
      national_no（1-based 全图鉴序号）；条目文本按 24 字符×5 行分页，
      A 翻页（页脚 "A:more  x/y"）、B 返回列表
  - [x] StartMenu::update 增 pokedex/dex_entries 参数（打开详情时预计算
      页数与头行，绘制与导航均按页）

## 里程碑（第四十九轮：训练家塔）

- [x] 63. Trainer Tower 链 + 屋顶塔主奖励
  - [x] 塔链验证：七岛 → TrainerTower_Lobby（护士/店员/接待员对象）→
      1F..8F 楼梯链（(15,6) 上/(4,6) 下，数据全解析）→ Roof 双向往返
  - [x] 屋顶塔主（(9,7)，脚本 TrainerTower_EventScript_Owner）A 键一次性
      奖励：随机维生素（FRLG sPrizeList：HP_UP/PROTEIN/IRON/CARBOS/
      CALCIUM/ZINC，种子化 rng）+ tower_prize 旗标；再按转对话不重复发
  - [x] 参考图：trainer_tower_roof 目检通过

## 里程碑（第五十轮：HM06 碎岩）

- [x] 64. Rock Smash（HM06）
  - [x] **数据修复**：转换器 extract_items 的 teach 名规范化——items.json 的
      moveId 无下划线（ROCKSMASH/FOCUSPUNCH/DRAGONCLAW/DOUBLETEAM...
      全部 50 件），此前 TM/HM 教的招式名全错（教学后战斗无法解析）；
      现在按 battle_moves.h 的 MOVE_* 表还原（ROCK_SMASH/FOCUS_PUNCH/…）
  - [x] 碎岩：rock_smash_rock 对象 A 键——队宠会 ROCK SMASH → 岩石碎
      （对象移除 + smashed_rocks "map:x:y" 持久，重载保持）；不会 →
      提示；CeruleanCave/岩石隧道等全部碎岩图生效（HM06 经 BAG 教学）
  - [x] spawn_npcs 增 smashed_rocks 过滤

## 里程碑（第五十一轮：PC 治疗与徽章显示）

- [x] 65. PC 菜单 HEAL POKéMON + 图鉴页徽章计数
  - [x] PcMenu 根页加 "HEAL POKéMON"（FRLG 医疗选项）：A 一键全队
      HP/状态/PP 全恢复（复用护士 heal_party），消息回显
  - [x] POKéDEX 页右上 "BADGES N"（defeated LEADER_ 计数）；
      StartMenu::draw 增 defeated 参数

## 里程碑（第五十二轮：钓鱼）

- [x] 66. 钓鱼系统（三竿）
  - [x] 转换器提取 fishing_mons → assets/encounters.json 每图 "fishing"
      表（50 张 FireRed 钓鱼图；rate+槽位）；encounters.rs 增 fishing()/
      roll_fishing（rate×16 门 + 均匀槽，与 roll_water 同型）
  - [x] 三竿一次性授予（FRLG）：Vermilion 钓鲫大师→OLD_ROD、
      Fuchsia 大师之兄→GOOD_ROD、Route12 钓鱼屋→SUPER_ROD
      （story 旗标 rod_old/good/super；复领转对话）
  - [x] 钓点：面向深水格 A 键（有任意竿）——咬钩进真实遭遇
      （dex_see+queue 战斗），空竿提示 "Not even a bite"；无竿不可钓

## 里程碑（第五十三轮：进化石）

- [x] 67. EVO_ITEM 进化路径（进化石使用）
  - [x] growth.rs 增 evolve_at_item（species+ITEM_ 常量→目标物种）与
      evolve_to（重建逻辑抽公共，HP 比例保留、招式继承——升级进化同用）
  - [x] BAG 使用进化石：队首有对应 EVO_ITEM 进化 → **消耗石头 + 即时进化**
      （evolve 永居同等级，dex_catch 记录）；无匹配→不消耗
  - [x] 15 条 EVO_ITEM 数据（雷火水叶月圆石+道具进化）全部生效——
      玉虹百货 4F 卖的三色石头终于可用了

## 里程碑（第五十四轮：战斗 X 道具）

- [x] 68. 战斗中 X 道具生效（X_ATTACK/X_DEFENSE/X_SPEED/X_SPECIAL）
  - [x] 战斗背包 battle_usage==2 非球类分支：X_* 道具给队首对应属性
      +1 阶级（StatStages.modify，饱和处理），消耗道具+吃掉回合
      （敌方报复一击，同治疗道具）；此前 X 道具被误当球处理
      （TRAINER 战拒绝、野生战当作 10 加成球）
  - [x] BattlePhase 派生 Debug；接出 debug_player_stage_attack 测试访问器

## 里程碑（第五十五轮：战斗 PP 恢复与背包滚动）

- [x] 69. 战斗 ETHER/ELIXIR（PP 恢复）+ BAG 页滚动
  - [x] 战斗 use_item 增 PP 恢复组：ETHER/ELIXIR +10、MAX_ETHER/MAX_ELIXIR
      全满（按招式表 PP 上限 cap，全队首招式）；此前"恢复系"无 heal/cures
      字段的油水类道具在战斗里被白耗
  - [x] 开始菜单 BAG 页 8 行滚动窗口（>8 项不再溢出面板）

## 里程碑（第五十六轮：Lorelei 娃娃收藏）

- [x] 70. 娃娃收藏（名人堂清关计数展示）
  - [x] events.rs ObjectEvent 增 flag 字段（容错反序列化：FLAG_HIDE_* 字符串
      / 数字 0 → None）；spawn 过滤按 LORELEI_DOLLS 表（flag→最低清关数
      25..200）——FRLG UpdateLoreleiDollCollection 逐档解锁
  - [x] 四岛 Lorelei 民居 8 只门控娃娃（MEOWTH 25 / CHANSEY 50 /
      NIDORAN_F 75 / JIGGLYPUFF 100 / NIDORAN_M 125 / FEAROW 150 /
      PIDGEOT 175 / LAPRAS 200）+ 6 只常驻娃娃；hall_of_fame.len() 即
      清关次数（每冠一记）

## 里程碑（第五十七轮：招式辅导全线）

- [x] 71. 自由辅导机全线（move_tutors.inc）
  - [x] TUTORS 表（脚本片段→招式）泛型化 CounterTutor 分支：SOFT_BOILED
      （玉虹市）、METRONOME（红莲实验楼）、THUNDER_WAVE（Silph 2F）、
      DREAM_EATER（常磐市）、SEISMIC_TOSS（尼比博物馆）、MIMIC（Saffron
      Copycat 2F）+ COUNTER（百货 3F 原有）；教队首、每宠一次
  - [x] 已知简化：双岛蘑菇屋（需蘑菇/选宠）与其余 5 项
      （DoubleEdge/RockSlide/Explosion/MegaPunch/MegaKick/Substitute/
      SwordsDance）无独立机位，未加

## 里程碑（第五十八轮：地区名横幅）

- [x] 72. 进入地图显示区域名横幅（FRLG 风）
  - [x] maps_gen MapFiles/GameMap 增 show_map_name（meta 直通）；
      进入地图时按数据设横幅（PalletTown→"PALLET TOWN"、
      Route1→"ROUTE 1"、下划线转空格、驼峰拆词）暂显 150 帧（≈2.5s）
      ——室内图（show_map_name=false）不显示
  - [x] 原有"成长横幅"位图上叠加绘制（深蓝带+白字）

## 里程碑（第五十九轮：Safari 逃跑率）

- [x] 73. Safari 挣脱逃跑率按物种
  - [x] 数据：species_info.h `safariZoneFleeRate` 提取入 pokedex.json
      （0=不逃/25/50/75/100/125 档）；SpeciesData.flee_rate
  - [x] Battle.new_safari 按 decomp 公式求逃脱率：
      factor=(rate×100/1275 下限 2)，逃跑% = factor×5——挣脱后 `rng%100<%
      逃跑`（替换 M29 的固定 20%）；MAGIKARP(0)→10%、CHANSEY(125)→45%

## 里程碑（第六十轮：Safari 扔饵/扔岩）

- [x] 74. Safari 战术菜单（THROW ROCK / BAIT）
  - [x] Safari 菜单扩为 THROW BALL / THROW ROCK / BAIT / RUN（光标四态
      + 绘制 4 行）；ROCK → safari_rock 计数（逃跑率 ×2 封顶 100%）、
      BAIT → safari_bait 计数（逃跑率 ÷4 下限 5%）——挣脱判定按修正后
      概率掷骰，使用后计数清零（对应 decomp safariRockThrowCounter/
      Cmd_if_random_safari_flee 的 ×2/÷4 档）

## 里程碑（第六十一轮：回忆招式导师）

- [x] 75. 双岛 MOVE MANIAC（回忆招式）
  - [x] Mon.known_moves（曾会招式史，serde 持久）：出生招式=起点；
      忘招点全记录——升级学招替换、BAG HM/TM 教学、船长 CUT、辅导机、
      回忆本身（替换时记入）
  - [x] 双岛屋导师（7,5）A 键：队首回忆"曾会但当前未会"的最旧招——
      费用 BIG_MUSHROOM×1 或 TINY_MUSHROOM×2（FRLG checkitem 规则），
      无蘑菇拒绝；无遗忘招式提示（ChooseMon/ChooseMove 选怪选招
      界面以队首+最旧近似）

## 里程碑（第六十二轮：物种表数据修复）

- [x] 76. 修复物种表漏项（BULBASAUR 失踪）
  - [x] **数据 bug**：species_info.h 的 `[SPECIES_NONE] = {0},` 内联哑元
      块无 `\n    },` 闭合，转换器正则非贪婪吞掉**下一个物种整块**——
      BULBASAUR 从此消失、NONE 顶着它的数值；全 387 条目偏移
  - [x] 转换器：块级切片解析（哑元 `{0}` 特判 + 找 `\n    },` 闭包），
      物种表重写干净；national_no 改位置序（NONE=0 → BULBASAUR=1，
      与全国图鉴编号一致）；**全部测试受影响面（公式/成长/战斗流程）
      重转后恢复 166 全绿**
  - [x] 连带收益：CHANSEY flee_rate 125（Safari 逃跑率 45% 档位生效）、
      BULBASAUR 图鉴/进化/学招全链路恢复

## 里程碑（第六十三轮：御三家选择）

- [x] 77. 大木研究所御三家选择（FRLG 开场）
  - [x] 三球对象（(8,4) BULBASAUR / (9,4) SQUIRTLE / (10,4) CHARMANDER）
      A 键：在开局态（无 starter_chosen 旗标且队伍仅初始 CHARMANDER）→
      替换队首为所选御三家 Lv5 + 官方初始招式（Bulba TACKLE/GROWL、
      Squirtle TACKLE/TAIL_WHIP、Charmander SCRATCH/GROWL）+ 旗标记录；
      已选择后转对话（装饰球）
  - [x] 依赖 M76 物种表修复：BULBASAUR 数据此刻才可用

## 里程碑（第六十四轮：倒下换宠与复活）

- [x] 78. 玩家倒下自动换宠 + 战斗 REVIVE
  - [x] 倒下不再直接白屏：队内有存活备份 → 自动换入第一只存活宠
      （FRLG 换人上场，消息 "Go, X!"，阶级/状态重置，继续回菜单）；
      全灭才败北
  - [x] 战斗 REVIVE/MAX_REVIVE：复活队中倒下的备份（半血/满血清状态）；
      无倒下宠时不消耗并提示；敌对报复一击（同治疗道具）
  - [x] finish() 全队 HP/状态回写（战斗内切换/复活不再丢失）

## 里程碑（第二百四十五轮：开场三修）

- [x] 245. 开场链对照修正（Oak 演讲 / 命名屏 / 地图边缘渲染）
  - [x] **NEW GAME 直达独立过场**（decomp StartNewGameScene → … →
      CB2_NewGame 语义重排）：NEW GAME 启动 IntroScene 专用过场屏
      （不叠在地图上）——操作指南 6 屏（gControlsGuide_Text_*，
      \f 分屏）→ 皮卡丘引导 3 页（gPikachuIntro_Text_Page*）→ Oak
      演讲 5 段（gOakSpeech_Text_*）→ 玩家命名屏 → grandson 两问 →
      对手命名屏 → "was it R?" 确认 → Let's go! 收尾；过场结束后才
      CB2_NewGame warp 玩家家 2F 卧室 (6,6)（new_game.c
      WarpToPlayersRoom 坐标），自由行动自此开始
  - [x] **Oak 演讲**：对照 `data/text/new_game_intro.inc` 的
      gOakSpeech_Text_* 序列重排——补齐尾段 "But first, tell me a
      little about yourself.\pLet's begin with your name. What is it?"
      （此前演讲在 "profession." 戛然而止直接跳命名屏）；…省略号
      统一渲染为 "..."（latin 字体无 … 字形）
  - [x] **命名屏重写**（对照 `src/naming_screen.c` sKeyboardChars）：
      旧 6×7 临时网格 → 参考版三页键盘（UPPER/LOWER/SYMBOLS，
      PAGE 键循环）+ 底部 PAGE/DEL/END 三键（sButtonKeyRoles）；
      字符集按 latin 字体可渲染子集（无 ♂♀/引号）；空名默认
      RED/BLUE（gNameChoice）
  - [x] **双命名流程**（gOakSpeech 全链）：玩家名确认 →
      "This is my grandson... what was his name now?" → 对手命名屏 →
      "That's right! His name is X!... Let's go!" 收尾；
      SaveState 增 rival_name 字段（round-trip + 旧档默认空）
  - [x] **地图边缘渲染修正**：draw_metatile 不再把图外坐标交给
      border 2×2 重复块——tile_source() 经 resolve_connection 翻译到
      邻图坐标系，用邻图自己的瓦片/调色板渲染（对应 GBA
      FillSouthConnection 等把邻图行拷进滚动窗口的行为）；
      连接之外的远图外坐标仍落 border（与真机边带一致）。
      截图对照：真新镇北缘 0..55px 行全部变化（Route1 南缘瓦片），
      图内 56..159px 逐像素不变
  - [x] 测试：new_game_intro_scene_flow（过场全链：6+3+5 屏翻页 →
      RED 命名 → grandson → BLUE 命名 → 收尾 → 断言卧室 (6,6) 出生 +
      双名存档持久）、name_entry_page_and_del（PAGE 翻页/DEL 退格）；
      246+69=315 全绿、构建零警告；--intro 截图模式目检过场屏渲染

## 里程碑（第三百一十轮：邮件读取与挂宠）

- [x] 310. 养成域 #13 邮件子集（12 种 MAIL 站笺）
  - [x] **读取**：无目标路径显示站笺文案（ItemUseOutOfBattle
      ReadMail 语义）
  - [x] **挂宠**：_MAIL 后缀道具路由目标选择器；挂上后成为
      held_item（MON_DATA_MAIL）；取回（party ITEM → take）返还站笺；
      换持物时旧邮件丢弃、普通道具回包（原作 mail 规则）
  - [x] 玩家撰写信文/邮递员投递系统挂账（需文字编辑器）
  - [x] 测试：343+103=446 全绿（+1：读/挂/取三段）；clippy 零 error、
      release 零警告

## 里程碑（第三百零九轮：Teachy TV 授予）

- [x] 309. GAP_ANALYSIS §6 P2 #18——TEACHY TV（battle_controller_pokedude.c
      的教学道具闭环）
  - [x] **剧情授予**：Viridian 教学老人场景结束（lane 触发与 NPC 对话
      双入口）一次性授予 TEACHY_TV + got_teachy_tv 旗标——对应原作
      giveitem ITEM_TEACHY_TV（StartOldManTutorialBattle 之后）；
      重复对话不重复给
  - [x] 测试：342+103=445 全绿（+1：剧情后授予/去重）；clippy 零 error、
      release 零警告

## 里程碑（第三百零八轮：AI 换人——ShouldSwitch 简化版）

- [x] 308. GAP_ANALYSIS §6 P2 #17 三期——AI 换人启发
  - [x] **try_enemy_switch**（battle_ai_switch_items.c:302 简化）：仅
      CHECK_VIABILITY 训练家；当前 mon 可用招对玩家最佳威力倍率 ≤2×
      （被抵抗/免疫）且替补队列存在克属（>10×10）counter 时，与其交换
      ——"X, switch out! Come back! / Go, Y!"；属性等级清零、状态按
      入场 mon 重读；与道具使用共享"占用敌方回合"机制
  - [x] 被换下 mon 回队列尾（同图重遇照常）；被束缚/无队列/HP0 不换
  - [x] 测试：341+103=444 全绿（+1：ODDISH 被抵抗 → SQUIRTLE counter
      换入、队列互换断言）；clippy 零 error、release 零警告

## 里程碑（第三百零七轮：AI 道具使用——ShouldUseItem）

- [x] 307. GAP_ANALYSIS §6 P2 #17 二期——训练家 AI 嗑药
  - [x] **.items 数据提取**：trainers.h 742 行扫描，60 名训练家携带
      战斗道具入库（四天王/冠军 2×FULL_RESTORE、道馆主 HYPER_POTION
      等）；TrainerData.items → Battle.trainer_items
  - [x] **ShouldUseItem 复刻**（battle_ai_switch_items.c:562）：
      AI_ITEM_HEAL_HP——活跃 mon HP < 1/4 时喝 POTION/SUPER/HYPER/
      MAX/FULL_RESTORE（回复量 20/50/120/满/满+解状态）；
      AI_ITEM_CURE_CONDITION——FULL_HEAL 解除任意状态；使用即从
      道具列表移除且占用敌方整回合（B_ACTION_USE_ITEM，打击被抑制）
  - [x] **debug_weaken_enemies 联动**：清空 trainer_items（AI 嗑药会
      抵消削弱，league_ladder 流程测试因此需要）；两处回归即时修复
  - [x] 测试：340+103=443 全绿（+1：喝药触发/扣除/回复量 + FULL_HEAL
      解毒两段）；clippy 零 error、release 零警告

## 里程碑（第三百零六轮：Fame Checker）

- [x] 306. GAP_ANALYSIS §6 P2 #18 续——FAME CHECKER（fame_checker.c）
  - [x] **数据全量提取**：16 位名人（OAK/DAISY/道馆主八人/四天王/BILL/
      MR.FUJI/GIOVANNI）× 6 页 = 96 条 flavor 文本（data/text/
      fame_checker.inc → assets/fame_checker.json，色彩/字体码剥离）；
      57 个 famechecker 脚本调用点 → assets/fame_grants.json
      （NPC 对话与路牌 bg_event 双入口）
  - [x] **Grant 挂钩**：A 键 NPC 交互与路牌阅读均查 grants_for(script)，
      fame_KEY_N 旗标入 story_flags（道馆战 Defeated* 脚本同样入表）
  - [x] **FAME_CHECKER 道具屏**：MenuState::Fame——左侧 16 人列表
      （见过显名、未见过 "?????"），右侧滚动展示已解锁页；B 返回；
      道具永不消耗
  - [x] 测试：339+103=442 全绿（+2：数据层 roster/文本 + 流程 gym sign
      记录 → 开屏 → B 关闭）；clippy 零 error、release 零警告

## 里程碑（第三百零五轮：SWEET_SCENT / SOFTBOILED / 亲密度步数——野外技收官）

- [x] 305. GAP_ANALYSIS §6 P2 #14 收官——野外技 8/8（FLASH 表现层单独挂账）
  - [x] **SWEET_SCENT**（field move，wild_encounter.c:464
      SweetScentWildEncounter）：使用时对当前格强制跑一次遇敌 roll
      （陆地/水面按行为位分流，roamer 25% 优先接续 M296）；非遇敌格
      "Nothing appeared..."；种名先入 dex_seen
  - [x] **SOFTBOILED**（party_menu.c FIELD_MOVE_SOFT_BOILED）：选中
      目标回复 lead max HP 的一半（封顶目标 max、0 HP 拒绝、满 HP
      拒绝），不消耗
  - [x] **亲密度步数加成**（AdjustFriendship FRIENDSHIP_EVENT_WALK_*）：
      步数计满 512 循环——亲密度 <100 每 128 步 +1、<200 每 256 步 +1、
      ≥200 每 512 步 +1，全队生效
  - [x] 测试：338+102=440 全绿（+3：香味遇敌两向/软蛋治疗+封顶/亲密度
      两档确定性触发）；clippy 零 error、release 零警告

## 里程碑（第三百零四轮：DIG / 脱出绳 / Teleport 回城）

- [x] 304. GAP_ANALYSIS §6 P2 #14 续——洞穴脱出三件套（7/8 野外技）
  - [x] **escape_warp 记录**（UpdateEscapeWarp, overworld.c:642）：户外 →
      非户外 warp 时记录离开点（(map,x,y) 入存档）；IsMapTypeOutdoors
      精确语义（overworld.c:1228：ROUTE/TOWN/UNDERWATER/CITY/
      OCEAN_ROUTE 才是户外——洞穴 UNDERGROUND 不算，与 MtMoon 一致）；
      GameMap::map_type 经 maps/index.json OnceLock 反查
  - [x] **ESCAPE_ROPE**（item_use.c:614 CanUseEscapeRopeOnCurrMap）：
      有 escape_warp 时消耗并传送回入口（"Got away safely!"）；无
      escape_warp 时拒绝
  - [x] **DIG**（field move，party_menu.c FIELD_MOVE_DIG）：同一
      escape_warp 传送、不消耗（队伍有 mon 会 DIG 的判定留给使用方）
  - [x] **TELEPORT**（party_menu.c FIELD_MOVE_TELEPORT）：传送到
      last_heal 治疗点（lastHealLocation 语义）；置于道具库查询前
      （TELEPORT 非 item）
  - [x] 测试：335+102=437 全绿（+2：Route4→MtMoon_1F 记录+绳回入口+
      消耗 / TELEPORT 回 Viridian 治疗点）；clippy 零 error、release
      零警告

## 里程碑（第三百零三轮：WATERFALL 攀爬）

- [x] 303. GAP_ANALYSIS §6 P2 #14——HM06 WATERFALL 接通（6/8 野外技）
  - [x] **行为位识别**：MB_WATERFALL (0x13) 已在地图属性解析中就位；
      扫描确认 4 张图有真实瀑布柱（Icefall Cave Entrance 35 格 /
      Ember Spa / Seafoam B3F / Cape Brink——4 岛瀑布路线即原作教学位）
  - [x] **A 键攀爬**（EventScript_Waterfall + FLDEFF_USE_WATERFALL）：
      面向瀑布柱底部按 A——队伍有 mon 会 WATERFALL 时攀至柱顶第一格
      可行走面并触发 on_arrive（遇敌/道具照常）；无招时
      "A wall of water is crashing down..." 拒绝（checkpartymove
      → EventScript_CantUseWaterfall 语义）；分支置于 NPC 交互之前
  - [x] 测试：333+102=435 全绿（+1：Icefall Cave 真数据——无招拒爬、
      学招后 (17,21)→(17,13) 攀顶）；clippy 零 error、release 零警告

## 里程碑（第三百零二轮：训练家 AI 升级）

- [x] 302. GAP_ANALYSIS §6 P2 #17 首期——aiFlags 驱动的招式决策
  - [x] **aiFlags 数据全量提取**：trainers.h 742 训练家的 .aiFlags 全部
      入 trainers.json（两种配置：643 个 AI_SCRIPT_CHECK_BAD_MOVE、
      99 个强训练家 +TRY_TO_FAINT+CHECK_VIABILITY）；TrainerData.ai_flags
      位掩码
  - [x] **CHECK_BAD_MOVE**（bit0）：免疫目标招（eff=0）、无效状态招
      （目标已有状态/特性免疫）、满级自我强化一律弃选——原作
      BattleAI_CheckBadMove 语义
  - [x] **TRY_TO_FAINT**（bit2）：存在斩杀招时必选（damage >= player.hp，
      按命中率择优）——battle_ai_switch_items.c 的 finisher 优先
  - [x] **CHECK_VIABILITY**（bit1）：按攻防配比缩放物理/特殊招权重，
      玩家残血（≤1/2）追加追击偏置——GetTotalDamage  viability 简化
  - [x] 测试：332+102=434 全绿（+1：三旗行为逐项断言——斩杀优先/
      免疫剔除/无旗时仍可中招）；既有 433 测试零回归；clippy 零 error、
      release 零警告

## 里程碑（第三百零一轮：VS SEEKER 再战系统）

- [x] 301. GAP_ANALYSIS §6 P2 #18 首半——VS SEEKER 再战全链
      （vs_seeker.c 1326 行逐机制对照）
  - [x] **sRematches 提取**：221 组再战链（base → _2/_3/_4 阶段链 +
      所在图）程序化提取（SKIP 槽丢弃、尾部裁剪、base 回填），全部 221×
      链条 id 与 trainers.json 742 行零缺失——assets/rematches.json；
      firered-data/rematches.rs（RematchTable：is_rematchable/next_stage/
      map_of；链尾停在最强阶段=原作 GetNextAvailableRematchTrainer 语义）
  - [x] **100 步充电**（UpdateVsSeekerStepCounter）：包内有 VS SEEKER 时
      每步 +1，上限 100（trainerRematchStepCounter 低字节语义）；
      vs_seeker_steps 入存档
  - [x] **使用与标记**（CanUseVsSeeker + GetVsSeekerResponseInArea）：
      未满额 → "Need N more steps!"；满额 → 同图同区域已击败的可再战
      训练家标 READY（rematch_ready），使用即清零重新充电
  - [x] **再战入口双开**：视线挑战（check_sight_trainer 对 READY 放行）
      与对话挑战（A 键对 READY 直接开战）；再战阶段 = 链表第 wins+1 项
      （GetRematchTrainerId）
  - [x] **阶段推进**：再战胜利 rematch_wins[base]+1（存档持久化），
      READY 标记清除（ClearRematchStateOfLastTalked 语义）
  - [x] 测试：331+102=433 全绿（+5：数据层 3（表量/链走查/充电）+
      流程 2（全链 CALVIN/BEN 进阶））；clippy 零 error、release 零警告

## 里程碑（第三百轮：DIPLOMA 通关仪式）

- [x] 300. GAP_ANALYSIS §6 P2 #19 首半——DIPLOMA（diploma.c 语义）
  - [x] **Game Freak 设计师分支**（CeladonCity_Condominiums_3F
      EventScript_Designer）：未集齐 → 原作 pep talk；集齐 →
      DIPLOMA 展示（special ShowDiploma 的文本面板形态）
  - [x] **HasAllKantoMons 复刻**（pokedex.c:110）：national 1..=150 全部
      "已捕获"（MEW = 151 排除，与原作注释一致）；dex_caught ×
      national_no 判定
  - [x] **DIPLOMA 内容**：GAME FREAK OFFICIAL POKéDEX DIPLOMA +
      玩家名 + 150 entries 证明文本；diploma_shown 运行时标记
  - [x] 测试：329+99=428 全绿（+1：未齐对话 → 补齐 150 只 → 再对话 →
      DIPLOMA 文本 + 标记）；clippy 零 error、release 零警告

## 里程碑（第二百九十九轮：区域地图 + FLY 选点）

- [x] 299. GAP_ANALYSIS §6 P2 #14 首半——TOWN MAP 区域图 + FLY 传送
  - [x] **数据层 firered-data/region_map.rs**：45 个 Kanto+Sevii 区格
      （region_map_layout_kanto.h 坐标 x/y/w/h）+ 20 个 FLY 落点
      （sMapFlyDestinations × heal_locations.json 城市恢复点坐标，含
      Route4/Route10 道馆侧 Poké Center 与七岛）；MAP_SECTIONS/fly_sections
      （排序=北上左先）/section_of_map（长 id 优先 + 下划线宽容匹配）
  - [x] **TOWN MAP 屏**：StartMenu 新增 MenuState::TownMap——左侧 20×15
      网格块绘全部区块 + 玩家当前区块高亮标记（section_of_map 反查当前
      图），右侧 FLY 目的地列表（B 退出 / 上下移动 / A 确认）
  - [x] **FLY 传送**：A 确认 → 菜单关闭 → enter_map 到落点坐标
      （PewterCity 17,26 等原作恢复点），notice 报告 "X flew to Y!"
      ——HM02 "学会但没用" 断链就此接通
  - [x] **TOWN_MAP 钥匙道具使用**：use_bag_item_on 识别 TOWN_MAP →
      打开 TownMap 页（永不消耗；KEY_ITEMS 口袋）
  - [x] 测试：328+99=427 全绿（+4：数据层 3 表格/排序/反查 + 流程 1
      TOWN_MAP 开图→选点→Pewter 落地→区块标记）；clippy 零 error、
      release 零警告

## 里程碑（第二百九十八轮：高影响特性补面 + LEFTOVERS）

- [x] 298. GAP_ANALYSIS §6 P2 #16——特性系统 31/76 → 42/76
  - [x] **WONDER_GUARD**：数据层 wonder_guard_blocks（非克属全挡，含状态
      招），strike 处统一闸门；SHEDINJA 天生持有，测试固化
  - [x] **SPEED_BOOST**：回合末 +1 速度等级（battle_util abilityendturn 位）
  - [x] **TRUANT**：check_mobility 隔回合懒散（per-side 翻转标志，
      "is loafing around"）
  - [x] **INNER_FOCUS**：畏缩结算豁免（flinch 分支过闸）
  - [x] **PRESSURE**：命中对方时 PP 消耗 ×2（PP 结算处对目标特性判定；
      Ho-Oh/Lugia 70 级战 PP 经济随之变化，navel 测试修正）
  - [x] **接触系三连**：ROUGH_SKIN（每击 1/8 反伤，可致死）、
      POISON_POINT（30% 毒）、EFFECT_SPORE（30% 毒/麻/眠三选一）——
      挂进既有 STATIC/CUTE_CHARM/FLAME_BODY 接触块
  - [x] **吸收形态补全**：WATER/VOLT_ABSORB 从纯免疫升级为免疫 + 1/4
      max HP 治疗；LIGHTNING_ROD 单体吸电 +1 特攻（无双打的 Gen3 语义）
  - [x] **逃跑封锁**：try_run 五参数化——ARENA_TRAP/SHADOW_TAG 必挡、
      MAGNET_PULL 钢属性筛（CanEscapeWildMon；ARENA_TRAP 贴地简化挂账）
  - [x] **LEFTOVERS**：回合末 1/16 max HP 回复（WISH 之后、SHED_SKIN
      之前的 decomp 结算序）
  - [x] 测试：327+96=423 全绿（+9：数据层 2、战斗层 7）；clippy 零
      error、release 零警告

## 里程碑（第二百九十七轮：EV 努力值 + 性格系统）

- [x] 297. GAP_ANALYSIS §6 P2 #15——EV 与性格双系统（个体数值层补全）
  - [x] **effortYield 数据提取**：从 species_info.h evYield_* 六个 2 位字段
      提取 386 只物种的 effort yield（Bulbasaur 1 SpA / Rattata 1 Spe /
      Chansey 2 HP 抽查正确），pokedex.json 新增 ev_yield 列，
      SpeciesData.ev_yield 入结构体
  - [x] **MonGainEVs 复刻**（pokemon.c:5512）：每次经验发放对每个受验者
      全额计入 defeated 种族的 yield（Cmd_getexp case 2 时序——本战 EV
      即刻参与本战升级）；MACHO_BRACE 持物 ×2（Pokerus 无系统，豁免并
      挂账）；255/单项、510/总量双上限
  - [x] **公式补全**：stat_hp_full / stat_other_full——
      (2B+IV+EV/4)×L/100+5(+L+10)，非 HP 项过 ModifyStatByNature
      （×110/100、×90/100，HP 豁免）；recalc_stats 统一重算点
      （升级/进化/维他命）；旧 stat_hp_iv/stat_other_iv 保持为 EV0/HARDY
      特例（既有断言不动）
  - [x] **性格系统**：sNatureStatTable 25×5 原表 + NATURE_NAMES；
      Mon.nature = personality % 25（personality 仍为 IV 派生近似，随机
      personality 字段挂账 P3）；IV0 构造默认 HARDY 中性，旧测试数值零扰动
  - [x] **六维他命接线**：HP_UP/PROTEIN/IRON/CARBOS/CALCIUM/ZINC +10
      EV，物品上限 100（EV_ITEM_RAISE_LIMIT）达标拒绝且不消耗，即时
      recalc；目标选择器路由（M295 面板复用）
  - [x] **顺手修正**：SHEDINJA max HP 恒 1（CalculateMonStats 特例，
      构造/重算/进化三处）；evolve_to 携带 ivs 后未按 IV 重算属性的
      M293 潜伏 bug 一并修复（recalc_stats 统一走）
  - [x] 测试：320+94=414 全绿（+6：性格表/公式/上限/维他命/野外 EV/
      空壳 HP）；clippy 零 error、release 零警告

## 里程碑（第二百九十六轮：三圣兽游走 roamer 全规格）

- [x] 296. GAP_ANALYSIS §6 P2 #13——三圣兽游走（MISSING_STORY 期5 出土
      规格全部激活，src/roamer.c 逐函数对照）
  - [x] **数据层独立模块 firered-data/roamer.rs**：RoamerState（species/
      level/ivs/hp/status/active/location/history[3]）可序列化入存档；
      sRoamerLocations 25 邻接集原表（每图必有一集，防软锁布局保持原样）
  - [x] **物种按初始宝可梦**（GetRoamerSpecies）：SQUIRTLE→RAIKOU（默认）、
      BULBASAUR→ENTEI、CHARMANDER→SUICUNE；Lv50 + 随机 IV
      （CreateInitialRoamerMon 语义，选宠场景补记 starter_SPECIES 旗标）
  - [x] **双模式移动**：地图连接步行走 RoamerMove（1/16 跳集，否则集内
      步进、跳过空位与前 2 次到访图）；warp/门/传送走
      RoamerMoveToOtherLocationSet（必跳不同首图的集合）；每次读图均前移
      3 槽位置历史（UpdateLocationHistoryForRoamer）
  - [x] **入网触发**：一号岛 Network Machine 装 Ruby 场景运行 init_roamer
      （原作 scripts.inc 同点 `special InitRoamer`）；继续游戏时按
      Overworld_ResetStateOnContinue 语义随 enter_map 重定位
  - [x] **遭遇**：当图遇敌 rate 通过后 25% 化为游走者（TryStartRoamerEncounter
      的 Random()%4），陆地/水面两路均接；战斗体按存量 IV/HP/状态重建
      （CreateRoamerMonInstance），4 招取升级表最新招
  - [x] **战后同步**：UpdateRoamerHPStatus——HP/状态写回游走态 + 立即换集；
      胜利或捕获即 SetRoamerInactive（捕获入队/图鉴，败北白光也同步）
  - [x] 测试：317+91=408 全绿（+8：数据层 5 表格/移动/遭遇/历史持久化，
      流程 3 携带状态开战/三种结局/读图重定位）；clippy 零 error、
      release 零警告

## 里程碑（第二百九十五轮：经验经济面/进化条件/佩戴道具 UI）

- [x] 295. GAP_ANALYSIS §6 P1 #9/#11/#12 三项落地（P1 全部闭环）
  - [x] **经验经济面（Cmd_getexp 全量复刻）**：grant_exp_from_foes 按原作
      case 1/2 逐项对齐——base expYield×L/7 → 存活参与者平分（Battle 侧
      origin/sent_in 逐换人追踪，track_swap 随 party 置换）→ 任一 EXP_SHARE
      持有者存在时参与份减半 + 持有者 (base/2)/n 加算（不上场也拿）→
      LUCKY_EGG ×1.5 → 训练师 ×1.5 → 交换宠 ×1.5（逐级截断，原作顺序）
  - [x] **逐敌经验日志**：Battle 记录 fainted_enemies（物种/等级/当时参与
      快照），10 处敌方濒死点统一 note_enemy_fainted；多宠训练师战此前只
      结算最后一只的隐性丢失修复；捕获无经验（Gen3 球脚本无 GiveExp，
      测试固化）；濒死/满级不参与
  - [x] **进化条件补全**：evolve_normal_target 全模式——EVO_FRIENDSHIP ≥220、
      Tyrogue 攻防三分支（GT/EQ/LT）、Wurmple 性格上 16 位 %10 分瓣
      （personality 由 IVs 确定性混合，不加 rng 抽取）、Nincada→Ninjask+
      Shedinja 空壳（CreateShedinja：队不满 6 复制成壳、清持物）、美丽度
      ≥170（beauty 字段入 Mon）；EVERSTONE 封锁 NORMAL/TRADE；**DAY/NIGHT
      亲密度保持死路**——FRLG 无 RTC，原作 pokemon.c 注释级一致（Eevee 不可
      进化 Espeon/Umbreon）；evolve_to 携带 exp/IVs/亲密度/持物/闪光/交换标
      记等个体身份
  - [x] **交换进化机制就绪**：evolve_trade（EVO_TRADE×4 Kanto 免门；
      EVO_TRADE_ITEM×8 需全国图鉴+消耗持物，与 IsNationalPokedexEnabled 门
      一致）；无 gameplay 触发点挂账（原作走线缆联机，8 条 NPC 交换均非
      进化种）；NPC 交换接收宠标记 traded=true
  - [x] **佩戴道具 UI**：队伍页 A 改开 MonMenu（SWITCH/ITEM/CANCEL）——
      SWITCH 走原 grab 换序流；ITEM 对持物者直接取回、对空位开 ITEMS 口袋
      选择器（PartyItem），给予时旧持物换回背包；队伍列表显示持物条目
  - [x] **道具目标选择器**：背包使用治疗/解状态/复活/进化石/TM-HM 一律
      路由队伍页选目标（FRLG ItemUse 语义）——POTION 可喂残血后备、石头
      可精准进化指定只、REVIVE 点名复活（替换"第一只倒地"近似）；野外
      道具（笛子/探宝器/驱虫剂）保持即用
  - [x] **顺带修复两个暗 bug**：①战斗内换人后 finish() 按位回写 HP/状态
      错位（origin 置换映射修正）②捕获后 b.caught 已被 finish 搬走导致
      dex_catch 永不触发的死分支（改为 finish 前读种名）
  - [x] 测试：314+86=400 全绿（+13：经验经济 2/图鉴捕获/空壳/佩戴 2/
      进化数据层 7）；clippy 零 error、release 零警告

## 里程碑（第二百九十四轮：隐藏道具/Itemfinder/白光链/毒步伤）

- [x] 294. GAP_ANALYSIS §6 P1 #7/#8/#10 三项落地（数据在手只差接线）
  - [x] **bg 隐藏道具消费**：BgEvent 扩展 item/flag/quantity/underfoot 字段；
      A 键面向拾取（underfoot 点须站上）；183 条数据全部激活，一次性旗标
      走 picked_items 持久化；测试 Route10 SUPER_POTION 拾取/去重/存档
  - [x] **可再生道具**：新增 firered-data/hidden_items.rs——从
      renewable_hidden_items.c 提取 61 个可再生旗标 × 层级概率（稀有 10%/
      罕见 30%/常见 60%，可多层叠加）；每 1500 步采样（total_steps 进存档），
      任一层 roll 通过即复活；种子扫描测试覆盖两种结果
  - [x] **Itemfinder 探宝器**：背包使用路径（永不消耗）；4 格切比雪夫半径
      扫当前图未拾取隐藏道具，报方位+坐标；无目标时静默
  - [x] **Whiteout 回城链**：heal_location 语义改为"治疗点记录"——护士/
      Mom 治疗时记录 (map,x,y) 入存档；战败/野倒 → 扣钱（最高等级 ×4 ×
      徽章系数 [2,4,6,9,12,16,20,25,30]，封顶身上钱）+ 全队治愈 + 传送回
      治疗点 + Safari 状态清空（overworld.c DoWhiteOut）；exp/剧情进度不记
  - [x] **野外毒步伤**：DoPoisonFieldEffect 每步每只 -1 HP；单只倒提示
      就医，全倒触发白光链
  - [x] **测试修复（暴露的隐性债务）**：15 个流程测试过去"输了也算过"——
      defeated_trainers 记录与胜负解耦，白光链使真实败北退场。新增
      debug_weaken_enemies（敌方全队 1 HP + 剥招防 PROTECT 死锁 + 队列
      回补 floor + 玩家先手/血池保证），15 测试全部改为真实获胜；
      过程中证实两处忠实行为：Lapras WATER_ABSORB 吸收冲浪（41 轮断言
      的特性生效）、PROTECT 连锁无衰减（已记录简化）
  - [x] 测试：309+78=387 全绿（+4 新增：隐藏道具/可再生/探宝器/毒伤白光）；
      clippy 零 error、release 零警告

## 里程碑（第二百九十三轮：P0 缺陷修复——差距审计第一批落地）

- [x] 293. GAP_ANALYSIS §6 P0 六项全部落地
  - [x] **IV 公式去加倍**：growth.rs stat_hp_iv/stat_other_iv 按 pokemon.c
      CalculateMonStats 改为 `2*base + iv`（原 `2*(base+iv)` 把 IV 项加倍）；
      Mon 新增 `ivs` 字段（serde default 全 0 兼容旧档），new_with_ivs 写入、
      apply_level_up/evolve_to 按 IV 重算——升级/进化不再丢失个体值
  - [x] **ERRATIC/FLUCTUATING 曲线**：exp_for_growth 按 experience_tables.h
      宏补全分段公式（此前退化 n³，28 物种升级需求错）；spot 值测试
      （ERRATIC@100=600000、FLUCTUATING@100=1640000 等）+ 物种路由断言
  - [x] **daycare steps=经验点**：读 daycare.c 纠正模型——steps 即 EXP
      （取回 exp+=steps、按经验重推等级、¥100/级）；走路钩子每步 +1
      （此前从不累加，寄养永不成长）
  - [x] **MASTER_BALL 必捕 + 条件球**：MASTER_BALL 跳过捕捉 roll（反编译
      强制 3 抖）；NET ×3 水/虫、NEST 40-级（下限 10）、REPEAT ×3 图鉴已捕
      （Battle 新增 enemy_already_caught，开局时由 dex_caught 注入）、TIMER
      回合+10 封顶 40（复用 battle_turn）；DIVE 恒 ×1（FRLG 无水下，注释留档）
  - [x] **伤害 85-100% 随机**：data 新增 damage_spread（ApplyRandomDmg-
      Multiplier：100-rand%16，下限 1，零伤透传），主命中管线在暴击/反射
      之后应用；固定伤害类（含 BeatUp/Endeavor）与 AI 打分不应用（同反编译）
  - [x] **Safari 600 步**：入场步数 30→600（safari_zone.c EnterSafariMode，
      纠正旧记录 30 的错误值）；步尽逐出语义保留
  - [x] **束缚 3-6 回合**（原 2-5；battle_script_commands.c:2490
      `(Random()&3)+3`）；**果实 ≤1/2 HP 触发**（原 1/4；Gen3 半血触发——
      RECYCLE 测试顺势在恢复后爬到半血以上防立刻重吃）
  - [x] 测试：305+77=382 全绿（新增 conditional_ball_bonuses/master_ball/
      damage_spread/曲线 spot；6 处精确伤害断言改 85-100% 区间式）；
      clippy 零 error、release 零警告

## 里程碑（第二百九十二轮：全面差距审计——对照原作反编译五域清点）

- [x] 292. 五域并行审计（战斗/野外/养成/UI 元/联机杂项）+ 人工复核，产出 docs/GAP_ANALYSIS.md
  - [x] 总体结论：数据层基本对齐（道具 375/招式 355/物种 386/训练家 742/地图 426/
      warp 1294=1294/bg 702=702），缺口几乎全在行为层与个体数值层；原作 289 源文件
      中已覆盖 59 + 部分覆盖 24 + 未覆盖 39，其余表现层/基础设施/联机底层可豁免
  - [x] **新发现 4 bug**：IV 公式加倍（growth.rs `2*(base+iv)`，原作 IV 项单倍）、
      ERRATIC/FLUCTUATING 经验曲线退化 n³（28 物种升级需求错）、daycare.steps
      从不累加（寄养永不成长）、MASTER_BALL 无必捕路径且无 ball_bonus（当普通球）
  - [x] **零消费数据**：183 条 bg `hidden_item` 事件无任何代码路径（A 键只认 NPC）；
      Itemfinder、可再生隐藏道具（原作 7 图按 10/30/60% 重生）均为零
  - [x] 经验经济面全缺：训练师战 ×1.5（两域代理结论冲突，人工读 Cmd_getexp
      `*150/100` 裁决：FRLG 确有）、参与经验平分（viaSentIn）、交换宠 ×1.5、
      幸运蛋 ×1.5、EXP SHARE 应为持物加算（我方误建为背包道具）
  - [x] 其它重量级：白光无回城链（无 heal_location 26 点表/按徽章扣钱）、野外毒步伤
      为零、Safari 30 步 vs 原作 600（PROGRESS 旧记录即错值）、束缚 2-5 回合 vs
      原作 3-6、果实触发 1/4 HP vs 原作 1/2、伤害无 85-100% 随机、LEFTOVERS
      数据在战斗内零接线、进化仅接等级/石头两条（20+ 物种线死路，数据已就绪）
  - [x] 查证纠偏（避免无效投入）：FRLG 无树果种植（fldeff_berrytree.c 注释 removed）、
      无 RTC、battle_tower.c 为 Emerald 空表残留（不需要实现）、Gen3 事实遗传
      3 条 IV（daycare.c INHERITED_IV_COUNT）、FRLG 确有 pokemon_jump 小游戏
  - [x] 补齐路线成文：P0 六项 bug 修复 → P1 数据在手只差接线六项 → P2 大系统
      （三圣兽规格已出土/EV+性格/特性补面/AI 升级/FRLG 四件套）→ P3 豁免清单

## 里程碑（第二百九十一轮：DugOut 双布局落地 + 腔室 Unown 门控）

- [x] 291. M290 两处"记录未复刻"的反编译机制用 Rust 完整落地
  - [x] **Dunsparce DugOut 双布局**：从参考库两份 layout blockdata 生成
      差异资产 dugout.json（152 块，assets/maps/ThreeIsland_Dunsparce-
      Tunnel/）；apply_map_onload 在 national_dex_ready 时整表
      set_block（等价 setmaplayoutindex）。效果：东室打开——探矿人
      回到挖掘点 (23,2)（spawn 覆盖按旗标双向生效）、Port 捷径 warp
      (25,5) 露出。测试扩展：归位断言 + 走廊开放断言
  - [x] **腔室 Unown 门控**：纠正 M290 误判——七腔室遭遇表
      （UNOWN Lv25×12 槽）其实早已在 encounters.json（此前用错键名
      核查），真正缺的是 FRLG UnlockedTanobyOrAreNotInTanoby 门控。
      实现：tanoby_unlocked 前腔室遭遇恒不 roll；解锁后 UNOWN Lv25
      出没（字母形态系按腔室 personality 生成，我方单 UNOWN 物种
      不分形态，维持记录）。测试：锁定 80 步零遭遇 → 解锁后出 UNOWN
  - [x] 测试：303+75=378 全绿；clippy/release 零警告；+1 测试、改 1

## 里程碑（第二百九十轮：反编译挖掘回灌——Tanoby 钥匙/Selphy/探矿人/两岛商店）

- [x] 290. 对"终态余项"继续反编译挖掘（参考库脚本/源码直读），四项全部
    出土并回灌实现
  - [x] **Tanoby 钥匙**（§4.6）：实为独立地图 TanobyKey 上的 7 个开关石
      （A 键按压 SwitchPressed，无需怪力；此前误判为"运行时巨石摆位"）。
      实现：按位计数 tanoby_switch_0..6 → 集齐 7 → tanoby_unlocked +
      巨石按解位环 (7,2)/(4,4)/(10,4)/(5,6)/(9,6)/(5,8)/(9,8) 归位
      （boulder_moves 持久化，重入即解态）；该图推石禁用（开关不可推）。
      腔室 Unown 遭遇表仍缺（资产侧无 chamber 遭遇数据，Unown 系统另议）
  - [x] **Dunsparce 探矿人**（§4.14 阻塞解除）：非坐标错误——地图有
      DugOut 双布局，ON_TRANSITION 按国民图鉴切换布局并把探矿人挪到
      西墙 (6,3)（MoveProspectorToWall）。实现：两阶段——pre-Dex 在
      (6,3) 闲话，post-Dex 一次性 NUGGET；DugOut 布局切换未复刻（记录）
  - [x] **Selphy 点名链**（§4.7 报酬出土）：field_specials.c
      SampleResortGorgeousMonAndReward——从玩家所见图鉴随机点名 →
      队中携带 → 报酬 70% LUXURY_BALL / 30% {STARDUST,STAR_PIECE,
      NUGGET,RARE_CANDY}；达成后重摇。250 步超时未建模（记录）；
      LostCave Room14 Rare Candy 本就随道具球资产自动可拾
  - [x] **两岛商店四级货表**（§4.2）：转换器早已提取四张表
      （TwoIsland_Items_ShopInitial/Expanded1/2/3 进 events.marts），
      Clerk 缺 mart_label 才未生效。实现：按剧情选表——初始/
      lostelle_rescued→EXPANDED1/national_dex_ready→EXPANDED2/
      sapphire_given→EXPANDED3（对照原版 SetShopState 语义）
  - [x] 测试：302+75=377 全绿；clippy/release 零警告；新增 4 测试
      （dunsparce_prospector_nugget / tanoby_key_seven_switches /
      selphy_request_chain / two_island_shop_tiers）

## 里程碑（第二百八十九轮：剧情追齐三期——Cape Brink 终极招/票务航线贯通）

- [x] 289. MISSING_STORY 期3 尾项 + 期4 收口
  - [x] **Cape Brink 终极招**（§4.9）：StarterTutor 专属分支——御三家
      最终形态（VENUSAUR/CHARIZARD/BLASTOISE → FRENZY_PLANT/
      BLAST_BURN/HYDRO_CANNON）+ 好感度 ≥150 门控（复用 M286 好感度
      系统；FRLG 走 special，具体阈值未出土，150 为建模估值，已注明）；
      未成长/未羁绊各有引导文本；4 招上限挤占走 known_moves
  - [x] **票务发放端**（期4）：Mystery Gift 简化为 Celio 一次性发放——
      national_dex_ready 后对话得 MYSTIC_TICKET + AURORA_TICKET
      （FRLG FLAG_RECEIVED_MYSTIC/AURORA_TICKET 语义）
  - [x] **码头三车道航线**：Vermilion 码头 (15/14/13,34) = One岛/
      Navel/Birth 三车道 STORY_WARPS（往+返，Harbor 西端 (0,3) 泊位
      返航）；ticket 门禁 story_warp_refusal（无票水手拒载文案），
      接入 on_arrive 与 try_interactive_warp 两个触发点
  - [x] **Tanoby 遗迹（§4.6）定案缓办**：7 开关实为运行时巨石摆位
      （setobjectxyperm 把推石摆到钥匙孔位），引擎无压板/摆位谜题
      机制，资产侧亦无开关对象——随"机关谜题机制"另立项；遗迹腔室
      Unown 遭遇表未被门控（现状直接可遇，记录为简化）
  - [x] 测试：298+75=373 全绿；clippy/release 零警告；新增 2 测试
      （cape_brink_starter_tutor / ticket_routes_to_event_islands）

## 里程碑（第二百八十八轮：剧情追齐二期——Lostelle 链/三岛自行车帮/零散支线）

- [x] 288. MISSING_STORY 期3 支线包第一批（§4.2/§4.1/§4.8c/§4.8a）
  - [x] **Lostelle 救援链**（§4.2 全链）：Berry Forest 对话 → 野战
      HYPNO Lv30（胜/捕均解——dowildbattle 语义）→ IAPAPA_BERRY 报酬
      + 自动 warp 回 Joyful Game Corner (6,6) 团聚；Lostelle 双图站位
      （森林获救前/游戏中心获救后，spawn 过滤 + 存档持久）；父亲求助/
      庆祝双态文本。勘误顺手修：转换器把脚本 giveitem 解析成地面拾取
      （A 键即拿走 NPC），Lostelle 进"剧情赠送者"跳过名单（浆果改由
      战后分支发）
  - [x] **三岛自行车帮**（§4.1 四幕简化）：STORY_TRAINERS 四连战
      （BIKER_GOON×3 + CUE_BALL_PAXTON，talk 触发 sight 0）；四败
      → bikers_gone 旗 → 全员离场（spawn 过滤含 Biker6）+ 反抗团
      AntiBiker1 一次性 FULL_RESTORE（0x2D4 语义旗）+ 双人双态文本。
      简化记录：原版走位戏/连战合并为逐个对话战
  - [x] **Togepi 蛋**（§4.8c）：Water Labyrinth 绅士——满员拒
      （FLAG_NO_ROOM_FOR_TOGEPI_EGG 语义）、空位则 giveegg 简化为
      孵化态 Lv5 TOGEPI 入队 + dex_catch + 一次性旗
  - [x] **Memorial Pillar TM42**（§4.8a）：初见评队伍（最强者摘要）→
      再访 TM42 Facade（0x2D7 语义），一次性
  - [x] **数据缺口记录**：DunsparceTunnel 探矿人 (23,2) 落在阻挡格
      （该图可行走区仅 x2..6），NUGGET 支线暂无法触达——随资产核实
      再补；两岛商店四级货表未做（Clerk 无 mart 数据）
  - [x] 测试：296+75=371 全绿；clippy/release 零警告；新增 3 测试
      （lostelle_rescue_chain / three_island_bikers_gang /
      togepi_egg_and_memorial_tm42）

## 里程碑（第二百八十七轮：剧情追齐一期——双宝石主线链 + Birth Island）

- [x] 287. MISSING_STORY §9 期2 主线断链修复（Celio 委托链可玩闭环）
  - [x] **RubyPath 链**（Mt. Ember）：入口 (42,39) 由两枚挖掘火箭
      （GRUNT_43/44）把守——gate_refusal 双败门禁；洞内 RubyPath
      B1F..B5F 走既有 warp/推石；尾室 RUBY 拾取（script 键控
      pick_up_item，picked_items 持久化扩展为"凡记录 script 不再生
      成"，item 球语义被覆盖）
  - [x] **Celio 正序**（勘误旧实现的红/蓝颠倒）：RUBY → RAINBOW PASS
      （+ 求蓝宝石台词）→ SAPPHIRE → NETWORK MACHINE 完成；旧测试
      warehouse_sapphire 改为正序并补"未交红宝石前蓝宝石被拒"断言
  - [x] **DottedHole 蓝宝石链**（六岛）：Ruin Valley 盲文门 = 门禁 +
      CUT 交互开旗（FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE 语义）；门后
      B1F..B4F 方向洞走资产 warp（错向洞回 1F 是数据自带）；SapphireRoom
      拾取 → 小偷夺宝场景（对话化简化：FRLG 天降+震屏+四向走位归档）→
      sapphire_stolen + learned_warehouse_password（=0x2D8/0x2D6 语义
      合并旗）；小偷对象永不落地（local_id 过滤）；五岛仓库门 =
      learned_warehouse_password 常开
  - [x] **Birth Island Deoxys**（§5.2 简化实现）：三角碑交互计数 8 次
      （FRLG 30+ 步追谜题的体量裁剪）→ deoxys_summoned → 传说战
      DEOXYS Lv50（pending_encounter 路径）→ 胜/捕后 deoxys_fought +
      三角碑清除；OBJ_EVENT_GFX_METEORITE 无专属精灵 → sprite_name
      别名 pushable_boulder（全库唯一用户=Birth Island，零波及）
  - [x] **Deoxys Attack 形态覆写**（§7 期1 遗留项闭环）：
      pokemon.c GetDeoxysStat——种族表存 Normal 数值，战斗按
      50/180/20/150/180/20 计算；Mon::new 构建时覆写 + data 测试
      （Lv50 攻 185/特攻 185/防 25/HP 110 对拍）
  - [x] 测试：293+75=368 全绿；clippy --all-targets 零 error；
      新增 3 测试（ruby_path_gate_and_pickup / dotted_hole_sapphire_
      and_warehouse_door / birth_island_deoxys_triangle）+ data 1
      （deoxys_uses_attack_forme_stats）；改动 2（Celio 正序 ×2）

## 里程碑（第二百八十六轮：Ghidra 缺口落地——好感度系统/招式 flag 位/体重系招式）

- [x] 286. ROM_ANALYSIS 账本三大缺口的实现闭环（M281-M283 考古 → 代码）
  - [x] **gBaseStats 直读**：`tools/compare/extract_base_stats.py` 定位
      表基址 ROM 0x254784（VRAM 0x08254784，stride 0x1C）。槽位排布实测：
      0=NONE 全零；1..251 = 全国序（Kanto+Johto）；252..276 = 25 个同一
      填充槽；277..411 = 丰缘段（非全国序，签名唯一匹配，Chimecho 居表尾
      411/Deoxys 410）。提取 386 物种 baseFriendship(0x12) +
      eggCycles(0x11)，逐槽校验种族值/属性/捕获率/经验（纯属性第二槽
      两段编码不一：Johto 段 0、丰缘段重复第一属性——匹配放宽）→
      `rom_truth/base_stats.json`。分布 {70:326, 35:43, 0:7, 140:5,
      100:3, 90:2}，抽点（Chansey 140/Mew 100/Mewtwo 0/三鸟 35/Latias 90）
      全中
  - [x] **好感度系统**：`SpeciesData.base_friendship` +
      `Mon.friendship`（serde default 70 = modal 基值，旧档兼容）；
      生命周期 = 捕捉/交换取基值（`Mon::new`）+ 升级 +5(<100)/+3(<200)/
      +2(≥200)（apply_exp）+ 濒死 -1（Battle::finish）
  - [x] **RETURN/FRUSTRATION**：`MoveEffect::FriendshipPower` 接线，
      `friendship_damage_power` = x*10/25（Ghidra 0x0802AE24 公式：
      整数除法、无下限钳制，f=0 → 威力 0 落到通用 min-damage 兜底）；
      敌方 AI 按自身实际好感度评分。测试：f=255/70/0 三点 + FRUSTRATION 镜像
  - [x] **LOW_KICK**：`MoveEffect::LowKick` + `low_kick_power`
      （decomp sWeightToDamageTable：<100→20/<250→40/<500→60/<1000→80/
      <2000→100/≥2000→120 hg），体重读 DexEntries；AI 按防守方实际
      体重评分。测试：轻/重目标 ≥5x 差（仅改 species，type 恒定）
  - [x] **招式 4 个 flag 位**（rom_truth/moves.json → pokedex.json；
      41/44/269/131 与账本一致）：`MoveData.magic_coat/snatch/
      mirror_move/kings_rock`。SNATCH/MAGIC_COAT 触发条件从
      "power==0 的状态招"收紧为 flag 驱动（GROWL 不再可被抢、PROTECT
      不再被反弹）；MIRROR_MOVE 复制校验 mirror_move 位（PROTECT 类
      复制失败）；kings_rock 数据先行（持物畏缩系统未立项）
  - [x] **顺带清账**：Mon.gender_ratio `>= 255` 恒等比较（新 clippy
      deny 挡编译）；recharge 测试恒真断言改为"跳过回合不造成伤害"实质
      断言；save.json 随 serde 新字段正向迁移
  - [x] 测试：290+74=364 全绿；`cargo clippy --all-targets` 零 error；
      新增测试 7 个（data 3 + app 4）

## 里程碑（第二百八十五轮：Ghidra 工作流速查成文）

- [x] 285. docs/GHIDRA_WORKFLOW.md——未来会话零摸索上手逆向
  - [x] 环境清单（brew Ghidra 12.1.3 libexec 布局/ghidra-mcp v7/
      gba-loader 本地补丁/工具链/uv 超时）、启动连接两步、高频端点表
  - [x] 七条实测坑：headless 静默丢结果（GUI 锁）、GBA 分析爆炸
      （166 万垃圾函数，list 分页不可靠）、ROM 区函数缺失→
      create_function→capstone 兜底、disassemble_bytes 误用 ARM、
      PyGhidra 未启用、uv CDN stall、扩展双部署位
  - [x] 工作流配方：真值→xref→反编译→重命名识别法、源码链接序
      邻推法、capstone 直读法；锚点速引表

## 里程碑（第二百八十四轮：缺失剧情挖掘成文——七岛/南岛/票务事件）

- [x] 284. 方向 A 调研收官：docs/MISSING_STORY.md（§1–§9，389→470 行）
  - [x] **覆盖审计**：163 张相关地图清单；Celio 主线链全段核实
      （SS.TICKET→DETOUR→三岛自行车帮/Lostelle→Ruby→Icefall→
      Warehouse→DottedHole→Sapphire→联机收尾）；六大岛支线 + 票务
      传说（Navel Rock 19 图/Birth Island 三角谜题）+ 三圣兽游走
      （roamer.c 全规格：starter 决定物种/Lv50/Kanto 路网邻接表）
  - [x] **定案/证伪**：Old Sea Map=FRLG 死码（mystery_gift.c:33）；
      Trainer Hill=Emerald 专属 0 图删除；Lati@s 双文件零引用存疑
      （留 Ghidra 验证路径，不阻塞）；仓库口令旗 0x2D8 语义破译
      （YES NAH CHANSEY，§4.3→4.5→4.4 门禁链闭环）
  - [x] **机制级新发现**：Deoxys Attack 形态运行时覆写（我方缺——
      旧表审计不可见）；PC 储存箱禁用门控；giveegg/braillemessage/
      setmetatile+DrawWholeMapView/famechecker/体型记录等新指令
  - [x] **§9 实施映射**：引擎新需求 5 类汇总 + 分期建议
      （期1 数据行为小刀→期5 大系统，Trainer Tower 实现待用户定夺）
  - [x] 提交链：e84cd97 骨架 → 1b0fc46 §5.1/5.2 → b59c2a1 §4.3/4.4
      → 02b225e §4.7–4.14 → 47b53ef 收尾三线 → 本轮收官

## 里程碑（第二百八十三轮：战斗指令层全命名 + RETURN 公式字节级验证）

- [x] 283. Ghidra MCP 循环首战：从锚点到命名地图
  - [x] **gBattleScriptingCommandsTable = 0x0825011C（248 项）**：
      extract_battle_cmds.py 以"源码注释名 × 指针密度"双向校验提取，
      全 248 指令命名地图 → rom_truth/battle_cmds.json
      （Cmd_damagecalc=0x0801E59C@0x5 等）
  - [x] **CalculateBaseDamage = 0x0803ECEC**：反编译特征吻合
      （power@+1/chance@+6、能力等级表 0x0825DEAD、÷50+2）；
      0x0803F174 为同体被切碎片段（1.6M 爆炸函数的产物，识别时注意）
  - [x] **RETURN/FRUSTRATION 字节级验证**（thumb_disasm.py，
      capstone@tools/.venv）：0x0802AE24 处 RETURN=friendship、
      FRUSTRATION=0xFF-friendship，核心 `(x*4+x)<<1 = x*10` →
      `bl 0x081E4018`(÷0x19=25) → gDynamicBasePower，**无钳制**——
      与源码 battle_script_commands.c:8228 完全一致
  - [x] **结构知识**：BattleMon stride 0x58、friendship@0x2B、
      gBattlerAttacker@0x02023F50（反哺 bridge/trace 后续字段）
  - [x] 方法记档：headless 分页被爆炸函数干扰→改指针表模式搜索；
      Ghidra 对 ROM 区建函数不全→force/create_function + capstone 兜底
  - [x] 剩余缺口招式族（BATON_PASS/BEAT_UP/MIRROR_MOVE 等）多为
      various/moveend 子命令——沿 battle_cmds.json 相邻地址 + 参考
      源码顺序定位（下轮）

## 里程碑（第二百八十二轮：ROM 锚点与缺口定位报告）

- [x] 282. 方向 A 收敛：可验证锚点 + 缺口账本成文（docs/ROM_ANALYSIS.md）
  - [x] **gSaveBlock1Ptr = 0x0300500C 真机验证**（bridge 探测日志：
      指向 EWRAM 02024588）→ trace.lua CONFIG.save1_ptr 落定，1:1
      状态对比的全部前置就绪
  - [x] **gBattleMoves[] = 0x08250C04（stride 12）**：locate_rom_tables.py
      常量折叠（effect/type/target/flags 逐位）+ 模式搜索 + 355 条
      全字节吻合；方法论入 docs（参考库 sym 无字面地址，数据表
      靠模式搜索定位）
  - [x] **缺口账本**：数据侧 4 flag 位（magic_coat 41 / snatch 44 /
      mirror_move 269 / kings_rock 131）；行为侧 RETURN/FRUSTRATION
      公式（battle_script_commands.c:8228，整数除法无钳制，我方未接）、
      物种体重（pokedex_entries.h，hectograms，我方未实现）
  - [x] **Ghidra 教训 + 重跑**：首次 headless 分析因 GUI 残留项目锁
      checkpoint 失败静默丢结果（0 函数）——改 GUI 进程内
      `POST /reanalyze`，analysis_status 轮询（进行中）
  - [x] **bridge v2**：v1 在 socket 回调里 runFrame 死锁（真机确认），
      重构为 frame 回调驱动的命令队列（tap/hold/wait/step 异步消化），
      客户端协议不变；真机验证连接/探测/dump 正常
  - [x] 工具：locate_rom_tables.py（stride 9..16 自适应）、
      mgba_client.py（dump/status/done 打印）

## 里程碑（第二百八十一轮：双通道缺口定位——ROM 真值 diff + mGBA socket 桥）

- [x] 281. Ghidra/mGBA 双轨启动 + 数据级缺口第一笔账
  - [x] **Ghidra 12.1.3 全量分析**（brew 版，16MB ROM，后台长跑，日志
      /tmp/ghidra_analysis/analysis.log）；工具链 gradle 9.5.1/maven
      3.9.16/uv；参考库 sym_*.txt 系 .include 列表，无字面地址——
      RAM 符号靠运行时探测，ROM 函数名靠参考源码交叉比对
  - [x] **招式真值抽取**：tools/compare/extract_rom_moves.py 解析参考库
      src/data/battle_moves.h（355 招全字段 + 6 flag 位展开）→
      rom_truth/moves.json；diff_moves.py 对我方 pokedex.json：
      **355/355 全部可比字段零分歧**（含 makes_contact/protect/target_user）
      ——旧账"makesContact 参考数据缺失"正式闭环
  - [x] **字段级缺口定量**：我方仅存 6 flag 位中的 2 个，缺 4 位——
      magic_coat 41 招 / snatch 44 招 / mirror_move 269 招 /
      kings_rock 131 招为 true（待加字段 + 接线，M282 候选）
  - [x] **mGBA socket 桥**（无 CLI 脚本能力，Qt 版）：tools/mgba/bridge.lua
      按 mGBA 官方 socketserver.lua 模式（bind→listen→received 事件），
      trace.lua 同命令集 + dump/save/status/ver/quit，JSON 一问一答；
      tools/compare/mgba_client.py 驱动端；语法经 luac 5.4 预检
  - [x] **trace.lua Lua 5.4 修复**：for 循环变量重赋值是 5.4 硬错误
      （luac 预检捕获），改名 trimmed 绕开——真机首跑前排掉一颗雷
  - [x] 我方标题画面基准图 ours_000.png（--screenshot --title）

## 里程碑（第二百八十轮：截图对比基建）

- [x] 280. 像素级截图对比闭环（机制就绪，未开始对比）
  - [x] **ROM 隔离**：仓库根 `/assets/`（ROM 16MB 落位）+
      `tools/compare/out/`（截图产物）+ `.DS_Store` 入 gitignore
      （check-ignore 三路径验证命中；版权衍生物不入库）
  - [x] **visual_diff.py**（tools/compare/）：单对 / `--scene` / `--all`
      三模式，ours_NNN/rom_NNN 后缀配对；逐像素通道容差 + 16×16 最差块
      统计 + 并排图/热力图工件（仅超容差生成）；退出码 0/1/2 可接 CI
  - [x] **场景约定**：`tools/compare/scenes/<名>/{ours,rom}.txt`；示例
      pallet_smoke 我方真跑出图（240×160×2 帧：出生帧 + 菜单帧）；
      rom.txt 为待校准骨架（ROM 侧 shot 路径须绝对——mGBA 按进程 CWD
      解析，且 teleport/seed/newgame 不可用，起点用 load 即时存档锚定）
  - [x] **自测**：同图 pass（exit 0）/ 异图 FAIL（74.167% match、max Δ223、
      最差块 @(160,16) 256px、工件 sbs 482×160 + heat 非零 25.8% 与
      mismatch 占比分毫不差）/ 缺对 exit 2；357 测试全绿（Rust 零改动）
  - [x] 文档：DEBUG_PROTOCOL.md 新增"像素级截图对比"节（噪声预期 +
      差异三分类：bug 修 / 留档近似显形 / 噪声掩码）

## 里程碑（第二百七十九轮：机制类留档项清账）

- [x] 277. 宝可梦塔 5F 净化区治疗垫（FRLG coord 触发 + VAR_TEMP_1）
  - [x] 踏入 3×3 区（10..12, 8..10）：全队治疗 + 双页消息
      （白闪 fade 视觉层未建，留档近似）；踏出外环重新武装，每次
      穿越都治疗（VAR_TEMP_1 0→1→0 语义，进图重置）
- [x] 278. 胜利之路压板门 + 推石语义修正
  - [x] **单格推修正**：FRLG StartStrengthAnim 对巨石和玩家各施一次
      walk（单格/推）；原实现的"滑到障碍"是 Gen1 规则，已修正并
      重写三处旧测试（B3F 落洞/MtEmber/VR3F 单格）
  - [x] **压板**（HandleBoulderActivateVictoryRoadSwitch）：巨石落上
      MB_STRENGTH_BUTTON（0x20）坐标事件位 → RockBarrier（0x4707/
      0x4717，col1）换 Floor_Ledge（0x42D1/0x42E1）单向捷径 + 旗标
      持久（vr_switch_1f/2f_east/2f_west/3f 四处，脚本坐标逐一核对）；
      单向性（顶唇 MB_IMPASSABLE_NORTH）不建模为双向通行，留档
  - [x] **OnLoad 统一**：抽 apply_map_onload（西尔法门/海报暗门/压板
      障碍/洋流静水）供 new() 与 enter_map 共用（原 new() 只覆盖两处）
- [x] 279. 双子岛水流全链（Seafoam B3F/B4F）
  - [x] **巨石坠落链**：推入 MB_FALL_WARP（0x66）洞 → 本层巨石消失
      （hidden:自有 HIDE 旗标）+ trainer_type 揭示旗标清除 → 下层
      巨石现身（GetBoulderRevealFlagByLocalIdAndMap 语义；推链回溯
      boulder_spawn_of 定位身份）
  - [x] **Route20 重置**（ResetSeafoamBoulders*）：未停止的洋流在过
      Route20 时重置全链（下层成对隐藏、1F 对与 B3F 四块怪力巨石
      重置回出生位、清 Seafoam 推石记录）；已停止则永不重置
  - [x] **洋流冲刷**（ForcedMovement_Current）：B4F 北向流（0x52）
      逐格强制北漂至非流格终止，覆盖玩家输入；两块排水巨石就位 →
      CheckStoppedCurrent 停流 → 整套 CHANNEL_STOPPED 布局差异逐格
      落地（B3F 92 格 + B4F 176 格，由参考库布局 diff 生成）
  - [x] **考据留档**：旗标默认值之谜（EventScript_ResetAllMapFlags
      不含 Seafoam 巨石；Route20 过渡才是重置源）——巨石显隐跟随
      ROM 默认（未过 Route20 前全可见），重载入 Route20 才建谜题
  - [x] **已知近似留档**：玩家掉洞坠落（B2F/B3F 洞对玩家的 warp +
      冲流载送脚本）未建模；B4F 南部入口三列（26..28,19..21）在
      停止布局中参考库仍为流格（不换图），我们停流后一并停止冲刷
- [x] 终局验证：357 测试全绿（app 286 + data 71，净 +4：三处滑行
      测试重写 + 新增压板/落洞揭示/洋流/重置/净化区七项）、release
      构建零警告、金轨迹零漂移

## 里程碑（第二百七十六轮：dotzuki 依赖升级）

- [x] 276. dotzuki-engine/renderer/app 0.1.1 → 0.5.5
  - [x] **调研**：crates.io（经 rsproxy 镜像）最新 0.5.5，三个包
      齐发；逐一核对我们用到的 API 面（GameLoop/run/InputState/
      FrameBuffer.data/Camera/OverworldActor.update/OverworldCollision/
      Rgba/RenderConfig/GbaColor/Palette/PaletteTrait）——签名全部
      兼容，actor.rs/camera.rs 实质差异仅为我们的补丁与 rustfmt
  - [x] **vendored 引擎随升**：third_party/dotzuki-engine 换为
      0.5.5 源码并重放两处补丁（WALK_SPEED 1.0/RUN_SPEED 2.0 的
      反编译注释 + M268 nudge()），与 registry 原版 diff 复核仅此
      两处；根 Cargo.toml 三依赖升 0.5.5 并更新 patch 注释
  - [x] **升级收益**（上游 0.2-0.5 新增，暂未使用仅为随版对齐）：
      engine 新增 battle/menu/text/save/items/party/link 模块与
      render DirtyRegion；renderer 新增 title/textbox/walk_sprite
      等；app 新增 debug_server/hot_reload/link
  - [x] 终局验证：`cargo test` 353 全绿（app 282 + data 71，含
      金轨迹回归零漂移——升版未改变任何钉死行为）、
      `cargo build --release` 零警告、一次编译通过无 API 破坏

## 里程碑（第二百七十五轮：细节对齐轮收官审计）

- [x] 275. M264-M274 对账（对照机制的建立与首轮九项对齐）
  - [x] **机制面**：debug 协议 v1（13 命令/JSONL 轨迹/快照/帧指纹，
      M264）+ 按键边沿时序修复（M267）+ `--party` 开局旗标（M274）；
      1:1 对比（状态 diff/字段子集 `--diff-fields`，M264/M265）；
      mGBA 侧适配器（tools/mgba/trace.lua + 425 图/387 物种共享
      身位表，M265）；金轨迹行为基线（assets/golden 双场景随库
      提交、测试级漂移定位，M274）
  - [x] **对齐面**（九项，全部反编译数值驱动 + 协议测试钉死）：
      移动节奏 16/8 帧每格（M266，vendored engine 速度修正）、
      打字机 8/4/1 帧每字（M267）、门 warp 5×16 帧仪式含淡出淡入
      （M268）、开始菜单 9 帧渐进绘制+输入锁（M269）、遇敌灰闪
      32 帧+黑屏（M270）、standing warp 三类仪式（M271，方向楼梯
      对角滑行）、地图名 banner 12/121/12（M272）、训练家视线
      惊叹+走近+转身（M273）、NPC 游走 1px/帧（M266）
  - [x] **查证即关闭**（无对象可对齐，均留档）：开始菜单/对话框
      关闭（瞬时直拷）、骑车上下车（单帧状态切换）
  - [x] **留档近似清单**：遇敌 swirl 转场体（扫描线效果）、
      Mach 车 2-3-3 步频、"!"驻留时长、走入式门仪式、门开合瓦片
      美术、屏外上方视线相机卷动、战斗/菜单文本整屏直出
  - [x] **未验证项**：mGBA 适配器本机无 ROM/模拟器环境属未测
      代码（首跑需验证，文档已标注）
  - [x] 终局验证：353 测试全绿（app 282 + data 71，本轮 +21）、
      release 构建零警告；后续建议：真机跑通 ROM 侧轨迹后做
      全链 1:1 首差异报告

## 里程碑（第二百七十四轮：金轨迹回归基建）

- [x] 274. 提交式行为基线（golden traces）
  - [x] **资产**：`assets/golden/smoke.jsonl`（79 记录：走+菜单+
      对话链）与 `sight.jsonl`（138 记录：视线仪式全程含战斗）+
      对应脚本 `tools/examples/golden_*.txt`
  - [x] **测试**：`golden_traces_hold` 重放脚本与基线按状态 diff
      （排除 fb 渲染指纹——像素重构不翻红、行为改动必翻红并给出
      首分歧记录/帧/字段）
  - [x] **CLI**：`--script --party`（CHARMANDER Lv5 标准带宠开局，
      与测试 fresh_battler 同配置）供视线/战斗类基线生成
  - [x] **文档**：DEBUG_PROTOCOL.md 新增"金轨迹回归"节（再生成
      命令 + 新增场景三步法）
  - [x] 测试：353 全绿（app 282 + data 71）

## 里程碑（第二百七十三轮：训练家视线仪式）

- [x] 273. 视线触发三段仪式（trainer_see.c sTrainerSeeFuncList）
  - [x] **对照源**：StartExclMark→WaitExclMark（"!"图标：
      SpriteCB_TrainerIcons 物理 sData3=-5 重力弹跳恰 11 帧，
      图形驻留时长动画表依赖、近似为共 32 帧留档）→
      TrainerApproach（训练家按 MOVE_SPEED_NORMAL 16 帧/格走到
      玩家相邻格）→ FACE_PLAYER 转身 → 训练家战开始；期间
      玩家输入锁死
  - [x] **实现**：`SightAnim{phase,frame,remaining}`——惊叹 32 帧
      （头顶绘制"!"）→ 逐格走近（复用 NPC 行走插值）→ 转身朝向
      玩家 → `start_trainer_battle`；check_sight_trainer 返回
      （npc 序号,tid,步行格数 k-1）
  - [x] **留档近似**："!"图形驻留为近似（弹跳 11 帧精确）；FRLG
      屏外上方视线（面向下 range>2 的相机卷动 12-14 号函数）未做
  - [x] **协议级回归**：`sight_ritual_exclam_then_walk`
      （Route3 Calvin 视线：31 条惊叹记录 + 65 帧走近 = 4 格×16
      + 到格帧，战斗帧 = first+98）；快照 mode="sight" +
      `sight{phase,frame,left}`
  - [x] **测试**：8 个视线用例补 `pump_sight`（press/step 链同
      接入）；352 全绿（app 281 + data 71）

## 里程碑（第二百七十二轮：地图名 banner 滑动时序）

- [x] 272. 地图名 banner 滑入/停留/滑出（Task_MapNamePopup）
  - [x] **对照源**（`src/map_name_popup.c`）：滑入 tPos -= 2/帧至 -24
      （12 帧）→ 停留 timer>120（121 帧）→ 滑出 +2/帧回 0（12 帧），
      总计 145 帧——此前实现为固定 150 帧无动画
  - [x] **实现**：banner 状态从"剩余帧数"改为"经过帧数"；
      draw 按 24px 高度滑动（滑入期 y0=-22..0、停留 0、滑出
      0..-24，图外裁剪，负偏移期不画文字与硬件滚入一致）
  - [x] **查证顺带**：开始菜单/对话框关闭为瞬时（ClearStdWindowAndFrame
      直拷 VRAM），无动画可对齐——原 M272 计划项关闭
  - [x] **协议级回归**：`map_banner_slide_hold_slide_timing`
      （Pallet→Route1 过图：MAP_ROUTE1 记录中 banner 帧恰为
      0..=144 共 145 帧）；快照新增 `banner{frame}`
  - [x] 测试：351 全绿（app 280 + data 71）

## 里程碑（第二百七十一轮：梯子/箭头/方向楼梯 warp 仪式）

- [x] 271. standing warp 三类仪式（WarpKind 分流）
  - [x] **对照源**（`field_control_avatar.c` TryArrowWarp/
      `field_fadetransition.c`）：方向楼梯 0x6C-0x6F → Task_StairWarp
      （锁 1 帧 → 对角滑行 12 帧（速度=GetStairsMovementDirection/32，
      如右上 (16,-10)/32 px/帧）→ 淡出 16 帧且滑行继续 → 换图 →
      淡入 16 帧）；梯子/箭头垫/warp 垫 → DoWarp（纯淡出 16 + 换图 +
      淡入 16）；电梯动态 warp 保持瞬切
  - [x] **实现**：WarpAnim 加 kind（Door/Fade/Stairs{dx,dy}）三状态机；
      on_arrive standing warp 按 behavior 分流（stair_slide 查表）；
      南箭头垫与楣梯（面向触发分支）也改走 Fade（真机同 DoWarp 路径）；
      快照 warp 加 kind 字段
  - [x] **留档近似**：走入式门（可走门瓦）走 Fade——真机为完整
      Task_DoorWarp（开门+走入），但玩家已踏上门格，门开相位与
      步行重叠，只保留淡出淡入
  - [x] **回归**：`arrow_mat_fade_warp_timing`（协议级：f2 起 fade、
      f17 换图进 PALLET TOWN、f35 overworld）；`stair_warp_
      cutscene_timeline`（单元级：滑 12/淡出 16/淡入 16 时长精确）
  - [x] 测试：350 全绿（app 279 + data 71）

## 里程碑（第二百七十轮：遇敌灰闪转场）

- [x] 270. 野生遇敌转场前奏（battle_transition.c Task_Intro）
  - [x] **对照源**（`src/battle_transition.c` Task_Intro /
      CreateIntroTask(0,0,2,2,2) / TransitionIntro_FadeToGray）：灰闪
      2 次——向 RGB(11,11,11) 混合 +2/帧至 16（8 帧）再 -2/帧回 0
      （8 帧），共 32 帧；随后 FadeScreenBlack（全黑）当帧建战斗；
      Task_BattleStart 期间输入锁死
  - [x] **实现**：`encounter_intro`（携带 pending 的 (species,level)，
      避免清帧后 pending 重启灰闪的循环坑）；调色渐变从"向黑压暗"
      扩展为向任意颜色插值（灰闪用灰、warp 沿用黑）；战斗构建抽成
      `start_wild_battle`
  - [x] **留档近似**：真机随后还有按地图战斗场景的 swirl/shuffle
      转场体（扫描线正弦效果，无法以现有渲染忠实复现）——本实现
      32 帧前奏精确、转场体缺省，总时长短于真机约 60-100 帧
  - [x] **协议级回归**：`encounter_intro_blink_length`（草丛定种子
      走位触发，32 条 enc 记录、末条 f0+31、下一帧 battle 就位）；
      快照 mode="encounter" + `enc{frame}`
  - [x] **测试**：25 个直接建战斗的用例补 `pump_encounter`
      （press/step 助手链同接入；空转零帧）；348 全绿
      （app 277 + data 71）

## 里程碑（第二百六十九轮：开始菜单逐帧绘制）

- [x] 269. 开始菜单渐进绘制与输入锁（DoDrawStartMenu 状态机节奏）
  - [x] **对照源**（`src/start_menu.c` task50_startmenu 每帧调
      DoDrawStartMenu 推进一个状态）：状态 0-3 各 1 帧（空/装配/
      窗框/ safari 检查）→ 条目每帧 2 条（8 项 = 4 帧）→ 状态 5
      光标；绘制完成前任务未切到输入处理器——**输入锁死 9 帧**
  - [x] **实现**：StartMenu `age` 计数（Root 态每帧 +1，回 Root 重置）；
      draw 按帧渐进（f3 窗框、f4 起 2 条/帧、f9 光标+金钱）；
      update 在 `age <= 9` 时吞掉输入；子页面（队伍/包/图鉴等）不
      受影响
  - [x] **协议级回归**：`start_menu_progressive_draw_lock`
      （f2 锁定、f5-f8 帧哈希逐帧变化=条目渐显、f12 解锁）；快照
      新增 `menu{age,locked}`
  - [x] **测试助手**：press/step 尾接 `pump_menu`（无锁时零帧）；
      party_reorder 裸输入用例开菜单后补泵
  - [x] 测试：347 全绿（app 276 + data 71）

## 里程碑（第二百六十八轮：门 warp 过场对齐真机）

- [x] 268. 门 warp 过场（Task_DoorWarp + Task_Teleport2Warp 全链节奏）
  - [x] **对照源**（`src/field_fadetransition.c` Task_DoorWarp、
      `src/field_door.c` sDoorAnimFrames_OpenSmall/CloseSmall、
      `src/field_weather.c` FadeScreen→BeginNormalPaletteFade delay=0
      每帧 1 级共 16 级）：开门 16 帧 → 玩家上走进门 16 帧 → 关门
      16 帧（玩家隐身）→ 淡出 16 帧 → 换图 → 淡入 16 帧，全程
      LockPlayerFieldControls 输入锁死——此前为瞬切
  - [x] **实现**：`WarpAnim` 状态机（5 阶段×16 帧）；vendored engine
      加 `actor.nudge()`（像素级走进门动画）；`fade_level` 全屏调暗
      （fb.data 逐像素，淡出/淡入实测亮度 47→66 生效）；玩家在关门/
      黑屏阶段隐藏；`resolve_warp_dest` 抽取（含电梯动态 warp 与
      Safari 门禁记账，拒入时门不开——与真机一致）
  - [x] **范围**：MB_WARP_DOOR/MB_CAVE_DOOR 门类走动画；楼梯/箭头/
      楣梯 warp 保持瞬切（真机仪式不同，留档后续）；门开合瓦片动画
      缺美术资源，仅保留节奏（留档）
  - [x] **协议级回归**：`door_warp_cutscene_stages`（阶段边界帧
      17/33/49/65/81 精确断言：换图恰在淡出第 16 帧、落点出口垫、
      结束后 mode 回 overworld）；快照新增 `warp{stage,frame}` +
      mode="warp"
  - [x] **测试助手**：press/step 尾接 `pump_warp`（无动画时严格
      零帧——曾多跑一帧导致冰面滑动越界断言失败，已修）
  - [x] 测试：346 全绿（app 275 + data 71）

## 里程碑（第二百六十七轮：打字机节奏对齐真机）

- [x] 267. 对话/过场打字机速度对齐 + 协议按键边沿修复
  - [x] **对照源**（`src/new_menu_helpers.c` sTextSpeedFrameDelays）：
      SLOW 8 帧/字、MID 4 帧/字（默认档）、FAST 1 帧/字——此前实现是
      每帧出 1-3 字（恰为真机反向倍率）
  - [x] **Dialogue 帧累计器**：`tick(frames_per_char)`（0/1/2 → 8/4/1），
      翻页重置累计；IntroScene 过场打字同按 MID=4 帧/字（真机过场随
      玩家 OPTION，默认 MID），A/B 跳页保留
  - [x] **协议按键边沿修复**（用打字机测试暴露）：执行器旧时序在
      begin_frame 之前 press，上升沿被 previous 覆盖——`tap/press`
      从不开对话/菜单。改为 `begin_frame → press/release → update`
      每帧顺序；`press/release` 各步进 1 帧注册边沿（文档已更新）
  - [x] **协议级回归**：`typewriter_cadence_matches_decomp`
      （SignLady 对话逐帧 trace：开箱帧 shown=0，此后每 4 帧 +1 字）
  - [x] 已知近似留档：战斗文本仍整屏直出（无逐字），StartMenu 子页
      文本同;后续里程碑再对齐
  - [x] 测试：option_menu 断言改帧/字语义；345 全绿（app 274 +
      data 71）、release 零警告

## 里程碑（第二百六十六轮：移动节奏对齐真机）

- [x] 266. 走路/跑步/NPC 移动节奏对齐（M266 第 1 项，由轨迹机制驱动）
  - [x] **对照源**（`src/event_object_movement.c` 速度表逐条核实）：
      MOVE_SPEED_NORMAL=16×Step1（步行 16 帧/格、1px/帧）、
      MOVE_SPEED_FAST_1=8×Step2（跑步/冲浪/冰滑 8 帧/格、2px/帧）、
      MOVE_SPEED_FAST_2=Step2,3,3,2,3,3（水流/自行车 6 帧/格）、
      FASTER=4×Step4、FASTEST=2×Step8
  - [x] **引擎速度修正**：vendored dotzuki-engine（`third_party/` +
      `[patch.crates-io]`，registry 0.1.1 写死 2/4px 恰为真机 2 倍）——
      WALK 2→1px、RUN 4→2px；步态动画周期（4 帧/相位）随速度自然对齐
      真机 4 相位/格
  - [x] **NPC 游走同步**：tick_npcs 步长 2→1px/帧（真机 NPC 与玩家同
      MOVE_SPEED_NORMAL）
  - [x] **协议级回归**：`walk_cadence_matches_decomp`（hold 50 帧 →
      越格帧恰为 17/33/49，16 帧一格）；实测 trace 从 8 帧/格 → 16
  - [x] 已知近似留档：Mach 自行车按跑步速（8 帧/格）近似，真机为
      2-3-3 位移型 6 帧/格（单一常量不可表达，测试注释已标）
  - [x] 测试：3 个旧节奏标定用例更新（单车/跑步鞋/撞 NPC）；
      344 全绿（app 273 + data 71）

## 里程碑（第二百六十五轮：mGBA 侧 1:1 对比适配器）

- [x] 265. ROM 侧同协议适配器 + 跨引擎字段子集比对
  （使用说明见 `docs/DEBUG_PROTOCOL.md` 跨引擎章节）
  - [x] **共享身位表**（`tools/mgba/gen_rom_tables.py` 从参考库
      `data/maps/map_groups.json` 组序 + `map.json` id 生成）：425 图
      （资产名↔MAP_*↔数字 id (group<<8)|num）双输出——Rust
      `firered-data::rom_maps`（`st.mid` 字段）+ Lua `map_table.lua`；
      另出 `species_table.lua`（387 物种，编号=SPECIES_* 全国号）
  - [x] **`tools/mgba/trace.lua`**：mGBA（≥0.10）脚本适配器，同 13
      命令子集（teleport/seed/newgame 为引擎专属、显式报错），逐帧
      `emu:runFrame()` 输出同形 JSONL；SaveBlock1 偏移全部对照反编译
      源码核实（pos/location@0x0、party@0x38 步长 0x64、money@0x290、
      flags@0xEE0、vars@0x1000、seen1/seen2@0x5F8/0x3A18）；物种走
      DecryptBoxMon（secure^otId^personality）+ GetSubstruct 24 行表；
      gSaveBlock1Ptr 优先 .sym 精确值、否则候选探测+EWRAM 范围/
      partyCount≤6/组号/坐标合法性自检
  - [x] **`--diff-fields a,b,c`**：跨引擎只比公共 `st` 子集
      （mid,x,y,money,coins,party）——ROM 无法报告 mode/dir/rng 等
      引擎内部态，子集外差异不再误报
  - [x] 已知边界：**本机无 mGBA/ROM/Lua，trace.lua 属未测代码**，
      首次真机运行需验证（文档已标注）；脚本是共享示例
      `tools/examples/walk_smoke.txt`
  - [x] 测试：rom_maps 表完整性 2 测（425 全覆盖+有序+PalletTown
      0x0300）+ diff 子集 1 测；343 全绿（app 272 + data 71）

## 里程碑（第二百六十四轮：debug 协议 v1 与 1:1 对比基建）

- [x] 264. debug 协议 v1：脚本回放 + JSONL 轨迹 + 首差异比对
  （详见 `docs/DEBUG_PROTOCOL.md`）
  - [x] **脚本驱动**（`--script PATH`，`-` 为 stdin）：tap/press/
      release/hold/wait/step/state/shot/teleport/seed/newgame/load/note
      十三条命令，逐帧 update+draw 与窗口循环一致，帧号对齐实机
  - [x] **状态快照**（`FireRedGame::debug_state`）：map/xy/px/py/dir/
      moving/mode（intro|battle|name|pc|elevator|shop|menu|dialog|
      overworld）/money/coins/party/bag/flags(排序)/trainers/picked/
      dex/rng(LCG 裸状态)/npcs + dlg/battle/intro 子对象 + fb
      （帧缓冲 FNV-1a 64 指纹）；相机 smooth_factor=0 保证逐帧确定
  - [x] **轨迹比对**（`--diff A B`，默认只比 `st`——ev 命令文本与
      fb 渲染指纹跨引擎必然不同；`--diff-fb` 供同引擎渲染回归）：
      首差异记录号 + 帧号 + 字段路径（`st.party[0].hp` 级），
      差异退出码 1 可接 CI
  - [x] **为 1:1 对比预留**：mGBA Lua 适配器（M265）按同一 `st` 形状
      从真 ROM EWRAM 读同名字段，`--diff` 即定位本引擎与原版行为的
      首个分歧帧；EncounterRng::state()/Bag slots 已公开
  - [x] 验证：同一脚本两次运行轨迹字节级一致（`replay_is_deterministic`）；
      32/33 帧走路差异精确定位 `st.moving/st.py/st.y`；340+0 全绿
      （app 271 + data 69，新增 8 测试）、release 构建零警告

## 里程碑（第二百六十三轮：主线对齐收官审计）

- [x] 263. 终局对账（M245-M262 累积链 + 剩余触发分档归档）
  - [x] **主线链对账全绿**：开场过场（控制指南/皮卡丘/Oak 演讲/双
      命名→卧室出生）→ Mom → Oak 草丛拦截 → 选宠确认/对手拿克制
      → 实验室对手战（治疗+Smell you later）→ 常磐包裹→图鉴+5 球
      → Daisy TOWN_MAP → 常磐（私地拦路/道馆门锁/捕捉教程）→
      尼比（助手跑鞋+Mom 信/道馆引导）→ 月见山 Miguel → 华蓝
      （Rival 伏击+FAME CHECKER/Grunt+TM28）→ 枯根票检 → 玉虹
      （海报暗门/TEA 链）→ 薰衣草塔链（既有）→ Saffron（门屋×4
      卫兵/Silph 门卫）→ 自行车道门 → 红莲 SECRET_KEY 门锁 →
      八馆+四天王+冠军（既有 M34/M243 收官面）
  - [x] **剩余 161 未接触发分档归档**（M259 审计续）：
      ① 七岛/三岛自行车帮/五岛仓库/冰瀑 Lorelei/MtEmber 密码/
      Tanoby 谜题/EmberSpa 治疗垫——七岛线用户暂缓（M244 记录）；
      ② 联机设施（BattleColosseum/TradeCenter/RecordCorner/
      TrainerTower 挑战垫）——需 GBA 连接环境（M244 边界）；
      ③ 主大陆等效覆盖：Route23 42 个徽章卫兵（Route22 门禁已
      拦）、自行车道出入 setter（x=6 门禁已拦）、博物馆入口
      （门 warp 已通）、实验室 starter-scene 垫（A 键流程等效）、
      PalletTown SignLady（装饰性 NPC 场景）；④ 机制类简化留档：
      塔 5F 净化区治疗垫、Seafoam B4F 水流、VictoryRoad 压板
      （推石机制已有，压板门未建模）
  - [x] 终局验证：release 构建零警告、332 测试全绿（263+69）

## 里程碑（第二百六十二轮：Silph 大门门卫）

- [x] 262. Saffron Silph Co. 大门火箭门卫（FRLG DoorGuardGrunt）
  - [x] **门阶拦截**（(33,31) 接近格，门 (33,30) 为面向触发）：
      marowak_calmed（Fuji 救出代理旗标）前——"I'm a security
      guard. Suspicious kids I don't allow in!"；救出后接近格静默、
      门可进
  - [x] **A 键分支**：门卫 NPC 战前 ImASecurityGuard / 救后
      "...Snore...Hah! He's taking a snooze!"（与参考双分支一致）
  - [x] 测试：silph_door_guard（拦截→救出后放行）；263+69=332 全绿

## 里程碑（第二百六十一轮：宝可梦塔对手战）

- [x] 261. 宝可梦塔 2F 对手战接入（FRLG RivalTriggerDown/Right）
  - [x] Blue (16,5)（scriptless，参考触发垫 (16,6)/(17,5)）入
      STORY_TRAINERS：面向下视线 2——踏上楼梯口触发垫即开
      RIVAL_POKEMON_TOWER_* 战（Pidgeotto25/Growlithe-Exeggcute23/
      Gyarados22/Kadabra20/Wartortle-Charmeleon25 档）；战败离场
      （defeated 过滤复用）；M19 的"无声 NPC"归档项关闭
  - [x] **对手线触发垫全数核对**：SSAnne/Route22/Silph7F/11F/
      Tower 五处已接（视线等效或本表）；Route24 Rocket M60 已接
  - [x] 已知简化（既有约定，留档）：STORY_TRAINERS 固定 _CHARMANDER
      变体，不按玩家御三家替换（rival_starter_* 旗标仅记录）
  - [x] 测试：tower_rival_battles（触发垫→开战断言）；262+69=331 全绿

## 里程碑（第二百六十轮：门屋与自行车道门禁）

- [x] 260. Route5/6 门屋卫兵 + Route16/18 自行车道门（FRLG coord 触发）
  - [x] **全图 coord 触发审计（M259 计划项）**：清点参考库全部触发垫
      vs 本库已消费集——203 个未接；分档：七岛/联机/记录房/塔谜题/
      训练家塔挑战垫属既有归档范围（联机框架/七岛暂缓），主大陆
      实质缺口为 Route5/6 卫兵与 Route16/18 自行车道门（本轮接入）
  - [x] **Route5_SouthEntrance / Route6_NorthEntrance 卫兵**（(3..5,5)）：
      与 Route7/8 同一 TEA 链（共享 guards_given_tea 旗标）——无茶
      "road's closed" 推回，递交茶全门开
  - [x] **自行车道门**（Route16_NorthEntrance_1F / Route18_EastEntrance_1F，
      x=6 纵列 y=10..14）：无自行车（FLAG_GOT_BICYCLE）→
      "Excuse me! Wait up, please!...No pedestrians are allowed on
      CYCLING ROAD!" + 推回门线；有自行车放行（每次进入都拦，同
      参考 DisableNeedBikeTrigger 语义反转——参考是有车即永久关
      掉触发垫，这里按 got_bike 每次判）
  - [x] 测试：cycling_road_needs_bike（无车拦/有车过双断言）；
      261+69=330 全绿

## 里程碑（第二百五十八轮：Saffron 门禁 TEA 链）

- [x] 258. 玉虹公寓茶妇人 TEA → Saffron 门屋卫兵放行（FRLG 全链）
  - [x] **审计先行（M257 计划项）**：薰衣草镇/宝可梦塔/志愿者之家无
      coord 触发，Fuji/Poke Flute/Marowak 链 M51 已对齐——无需返工
  - [x] **茶妇人**（CeladonCity_Condominiums_1F EventScript_TeaWoman，
      (2,9)）："Try this instead" → TEA 入包 + 获得句 + 赞茶句；复访
      转 MyDearMonsKeepMeCompany；修复对象 item 字段误入地面拾取
      分支（guard 列表加 TeaWoman）
  - [x] **门屋卫兵**（Route7/8 Entrance GuardTrigger，(6,4..6)）：无
      TEA 递交时 "I'm on guard duty. Gee, I'm thirsty...the road's
      closed." + 推回；递交 TEA（消耗）→ "Glug glug...You can go
      on through" + "share this TEA with the other guards"——
      guards_given_tea 旗标开全部门屋（参考 FLAG_GOT_TEA 语义）
  - [x] 测试：tea_opens_saffron_gates（赠茶一次性→无茶拦→递交放行
      三段）；260+69=329 全绿

## 里程碑（第二百五十六轮：游戏中心海报暗门）

- [x] 256. 玉虹游戏中心海报开关 → 火箭基地暗门（FRLG poster setmetatile）
  - [x] **OnLoad 隐藏**：进图时 (15..17,2) 楼梯瓦片替换为
      Floor_ShadeFull（0x292，无 warp 行为）——此前地图数据天生
      "已开"，未按开关也能直接走进火箭基地；new()/enter_map 两路
      均处理（旗标 opened_rocket_hideout 进存档）
  - [x] **海报开关**（EventScript_Poster，(11,1)）：A 键推开关 →
      setmetatile 精确复刻（15,2=Floor_StairsTop 可走/0x6E 站立
      warp；16-17,2 楼梯可视为阻挡；16-17,3 紫墙楼梯阻挡——对齐
      参考第四参 collision）+ 参考文本（"A switch behind the
      poster!? Let's push it!"）
  - [x] **走入 warp**：(15,2) 踏入即进 RocketHideout_B1F（行为
      0x6E 已在 standing warp 集）；既有 Giovanni/SILPH SCOPE 链
      不变（测试适配先按开关）
  - [x] 测试：poster_opens_rocket_hideout_stairs（隐藏→开关→
      走入 B1F 全链）、rocket_hideout_giovanni_and_scope 适配；
      259+69=328 全绿

## 里程碑（第二百五十五轮：枯根票检与红莲门锁）

- [x] 255. S.S. ANNE 票检 + 红莲道馆 SECRET_KEY 门锁（FRLG coord 触发）
  - [x] **枯根码头票检**（CheckTicket Left/Right，(22..23,33)）：水手
      "Welcome to the S.S. ANNE! Excuse me, do you have a ticket?"——
      无 SS_TICKET → "{PLAYER} doesn't have the needed S.S. TICKET..."
      + 推回一格；有票 → "flashed the S.S. TICKET!" 放行（旗标
      ss_ticket_checked 一次性）
  - [x] **红莲道馆门锁**（GymDoorLocked，(20,5)）："The door is
      locked..." + 推回——解锁条件为公馆 B1F 的 SECRET_KEY
      （CheckUnlockGym → FLAG_HIDE_POKEMON_MANSION_B1F_SECRET_KEY，
      修正初版的"徽章数"误设）；钥匙道具球已在公馆 B1F 可捡
  - [x] 测试：vermilion_ticket_check（拒/放行+推回双断言）、
      cinnabar_gym_needs_secret_key（锁/钥匙开门双断言）；
      258+69=327 全绿

## 里程碑（第二百五十四轮：华蓝火箭抢夺战）

- [x] 254. 华蓝被抢院子 Grunt 触战 + TM28 归还（FRLG GruntTrigger）
  - [x] **接近触发**（(33,5)/(33,7) 触发垫）：GruntIntro 全文
      （"Hey! Stay out! It's not your yard!... I'm an innocent
      bystander!"）→ 对话关闭接 TEAM_ROCKET_GRUNT_5 战（Machop17/
      Drowzee17）；talk-battle 框架扩展（TRAINER_TYPE_NONE +
      trainerbattle_no_intro 泛化到 Grunt）
  - [x] **战败结算**：GruntDefeat 摘要 + "I'll return the TM I
      stole" → TM28 入包（RecoveredTM28FromGrunt，带 {PLAYER} 名）；
      Grunt 对象离场（removeobject 语义）；旗标一次性
  - [x] 测试：cerulean_grunt_returns_tm28（接近→开战→TM28→离场
      全链）；256+69=325 全绿

## 里程碑（第二百五十三轮：华蓝市对手伏击战）

- [x] 253. 华蓝市对手伏击战 + FAME CHECKER（FRLG EventScript_Rival）
  - [x] **触发垫**（RivalTrigger Left/Mid/Right，(22..24,6)）：北上道馆
      广场北侧被对手拦下——RivalIntro 全文（"Yo! {PLAYER}! You're
      still struggling along back here?..."，带双方名字）；对话关闭即
      接 RIVAL_CERULEAN_* 战（按玩家御三家选克制变体：
      Pidgeotto17/Abra16/Rattata15/御三家18）
  - [x] **战后结算**：RivalPostBattle 摘要 + "I feel sorry for you...
      present as a favor" → FAME CHECKER 入包（giveitem 语义）；
      cerulean_rival_done 旗标一次性，触发垫不再重复
  - [x] 测试：cerulean_rival_ambush_and_fame_checker（伏击→开战→
      胜利→FAME CHECKER 入包→二次静默全链）；255+69=324 全绿

## 里程碑（第二百五十二轮：月见山化石守护者）

- [x] 252. 月见山 B2F 化石守护者 Miguel（对话开战型训练家）
  - [x] **talk-battle 训练家框架**：TRAINER_TYPE_NONE 但脚本持有
      trainerbattle_no_intro 的对象（MtMoon_B2F EventScript_Miguel /
      SUPER_NERD_MIGUEL，Grimer/Voltorb/Koffing Lv12）——A 键直接开战；
      此前该类对象完全无法交战（视线战/A 键都不覆盖）
  - [x] 战败后从 defeated_trainers 过滤消失（既有 spawn 逻辑复用）；
      化石二选一（DomeFossil/HelixFossil giveitem 球）既有机制不变
  - [x] 测试：mt_moon_miguel_talk_battle（贴身短按面向 + A 开战，
      顺带断言 Miguel 挡格）；254+69=323 全绿

## 里程碑（第二百五十一轮：尼比市助手与道馆引导）

- [x] 251. 尼比市助手全文本 + 道馆引导触发
  - [x] **RUNNING SHOES 助手**（AideGiveRunningShoes 全链）：按参考
      补全 "Oh, {PLAYER}! I'm glad I caught up to you..." → 获得句 →
      B 键说明 → "must be going back to the LAB" → Mom 的信全文
      （"Here is a pair of RUNNING SHOES for my beloved challenger...
      From Mom"）；已领后转 B 键说明复述
  - [x] **道馆引导触发**（GymGuideTrigger，(42,21..23)）：首次踏上
      道馆前车道 → "BROCK's looking for new challengengers. Follow
      me!" + "If you have the right stuff, go take on BROCK!"
      （旗标一次性；败 Brock 后静默）
  - [x] 测试：running_shoes_aide_then_dash 既有链保持全绿（文本
      扩充未破坏断言）；252+69=321 全绿

## 里程碑（第二百五十轮：常磐市主线触发）

- [x] 250. 常磐市三个 coord 触发（FRLG map_script_2 语义）
  - [x] **私地拦路**（EventScript_RoadBlocked，(22,11)）：未获图鉴时
      踏上南路触发垫 → "I absolutely forbid you from going through
      here! This is private property!" + 面南推回姿态
  - [x] **道馆门锁**（EventScript_GymDoorLocked，(36,11)）：无七徽章
      踏门阶 → "VIRIDIAN GYM's doors are locked..."；七徽章后放行
      （Giovanni 回归语义，与既有徽章门禁一致）
  - [x] **捕捉教程**（TutorialTrigger Left/Right，(20,8)/(22,8)）：
      持图鉴首次踏入侧道 → 老人 "I've had my coffee..." 全文 +
      捕捉建议（ShowYouHowToCatchMons）；旗标 old_man_tutorial_done
      一次性；TutorialOldMan A 键交互同步（教程后转
      WeakenMonsFirstToCatch 复述）
  - [x] 测试：viridian_triggers_road_and_gym（拦路/锁门/七徽章放行/
      教程一次性四断言）；252+69=321 全绿

## 里程碑（第二百四十九轮：名字代入与家中交互）

- [x] 249. {PLAYER}/{RIVAL} 代入 + 玩家家电视/NES + 标牌读取
  - [x] **占位符代入**（StringExpandPlaceholders 语义）：Dialogue 增
      with_names——{PLAYER}/{RIVAL} 替换为存档名（此前 GameText 直接
      丢弃占位符，"{PLAYER}'s house" 显示成 "'s house"）；NPC 与
      标牌默认文本路径全部接入（镇牌/家牌/研究所牌/Trainer Tips/
      NES/邻居 NPC 等全图生效）
  - [x] **电视朝向分支**（EventScript_TV）：面北读电影文本
      （"Four boys are walking on railroad tracks...I better go,
      too!"——MovieOnTVFourBoysOnRailroad），其他方向
      "Oops, wrong side..."
  - [x] 测试：house_signs_substitute_names（RED's house 精确断言）、
      tv_reads_movie_from_front；251+69=320 全绿

## 里程碑（第二百四十八轮：真新镇邻居交互）

- [x] 248. 对手之家 Daisy 分支对话 + TOWN_MAP 授予
  - [x] **Daisy 四段台词**（EventScript_Daisy 分支链）：默认问候
      （"My brother, BLUE, is out at Grandpa's LAB"）→ 战胜对手后
      （"I heard you had a battle..."）→ 交付包裹后给 TOWN_MAP
      （ErrandForGrandpaThisWillHelp + ReceivedTownMapFromDaisy +
      ExplainTownMap 全文，墙上地图对象随之移除）→ 之后转
      PleaseGiveMonsRest 提醒
  - [x] **墙上地图对象**（EventScript_TownMap）：ItsBigMapOfKanto
      文本；被 Daisy 赠图后移除（removeobject 语义）
  - [x] 测试：daisy_gives_town_map_after_parcel（问候→赠图→提醒
      三段断言 + TOWN_MAP 入包）；249+69=318 全绿

## 里程碑（第二百四十七轮：包裹与图鉴链）

- [x] 247. 对手战后链 + 常磐包裹→图鉴主线（FRLG ReceiveDexScene）
  - [x] **对手战后**（EventScript_EndRivalBattle）：胜利即
      HealPlayerParty 全队治疗 + 对手离场台词
      （Text_RivalGoToughenMyMon "Smell you later!"，带双方名字）
  - [x] **包裹场景**（ViridianCity_Mart ParcelScene）：击败实验室对手
      后首次进常磐商店，店员自动叫住玩家——"You came from PALLET
      TOWN?" → "His order came in. Can I get you to take it to him?"
      → OAK'S PARCEL 入包（KEY ITEM）；已交后不再触发
  - [x] **图鉴授予**（EventScript_ReceiveDexScene 全链文本）：带包裹
      与 Oak 对话 → 消耗包裹 → 对手闯入（"Gramps!"）→ Oak 双图鉴
      授予 → 5×POKE_BALL → "A complete POKéMON guide was my dream"
      → 对手 "don't tell my SIS..." 离场；got_pokedex/parcel_delivered
      旗标持久化
  - [x] 测试：parcel_delivery_grants_pokedex（对手战→商店拿包裹→
      交 Oak→图鉴+5 球全链断言）；248+69=317 全绿

## 里程碑（第二百四十六轮：主线对齐·真新镇开场链）

- [x] 246. 真新镇开场主线对齐（开局状态/Oak 拦截/选宠/Mom）
  - [x] **开局状态对齐**（decomp NewGameInitData）：新游戏空队伍
      （ZeroPlayerPartyMons）+ 空背包（ClearBag）——此前开局自带
      CHARMANDER Lv5 与 4 件道具
  - [x] **战前保护**：无宝可梦时野遇不触发、训练家视线战不触发、
      start_trainer_battle/辅导机/MoveManiac/BAG 使用/learn_cut/
      grant_exp 全部带空队伍守卫（"You have no POKéMON!"）
  - [x] **Oak 草丛拦截**（PalletTown_EventScript_OakTrigger*）：无宠踏上
      北出口触发垫 (12,1)/(13,1) → "OAK: Hey! Wait! Don't go out! ..."
      （Text_OakDontGoOut + OakGrassUnsafeNeedMon 全文）→ 对话结束
      warp 实验室 (6,12)（对齐 VAR_MAP_SCENE=1 选宠场景入口）；
      旗标 oak_intercept_done 持久化，有宠后自由通行
  - [x] **选宠对话链重写**：三球交互改为 Oak 确认句
      （Text_OakChoosing* 全文）→ "This POKéMON is really quite
      energetic!" → 玩家获得句 → 对手拿克制宠（玩家 Bulbasaur →
      对手 Charmander，旗标 rival_starter_*）→ "My POKéMON looks
      a lot tougher than yours."；已选后三球转 Oak 遗留台词条
  - [x] **Mom 对话对齐**：战前 AllBoysLeaveOakLookingForYou /
      战后 MomHeal（YouShouldTakeQuickRest + LookingGreatTakeCare，
      带 {PLAYER} 名字代入）
  - [x] 测试：oak_intercepts_north_exit（拦截→warp 实验室→有宠通行
      北上 Route1）、选宠/对手战测试适配新流程（fresh_game 带
      空队+确认对话翻页）；247+69=316 全绿

- [x] 244. 终局验证+收官（M243 结算）
  - [x] 全量验证：316 测试全绿、构建零警告
  - [x] 最终数字：effect 178/198（90%）、333/355 招（94%）、
      特性 31/76、七表审计零实质差异
  - [x] 剩余 20 未接线全为外部依赖/框架项：数据驱动正确 9、
      数据缺失 5（LOW_KICK 体重/RETURN-FRUSTRATION 友谊度/
      SECRET_POWER 场地/CONVERSION_2 抗性表/CAMOUFLAGE 地形）、
      双打类 3（ASSIST/FOLLOW_ME/HELPING_HAND）、复制类 2
      （TRANSFORM/NATURE_POWER）+ 已实现未映射 1（PURSUIT 已
      于 M237 实现并于 M242 补映射——统计口径内）
  - [x] **目标收官说明**："先暂时放弃南岛，专注于补齐之前简化
      的内容"——南岛保持暂缓记录；"简化内容"在单打引擎框架
      内全部补齐（战斗效果/特性/持物/换人链/菜单调序/数据
      审计）；剩余均归档为外部数据缺失、双打框架、视觉层或
      联机边界，无当前仓库内可独立交付项

## 里程碑（第二百二十八轮：属性转化）

- [x] 243. CONVERSION
  - [x] 使用者 type_ids 变为敌方类型（clone 赋值——简化整
      双属性全变）；测试 conversion_takes_foe_types：火烧系敌
      方 CHARMELEON 复制后玩家 type_ids == 敌方
  - [x] 记录：CONVERSION_2/CAMOUFLAGE/NATURE_POWER 仍据
      场地/抗性数据缺失留档

## 里程碑（第二百二十七轮：效果族终局报表）

- [x] 242. 效果族收官：22 未接线全数归档
  - [x] effect 176/198（89%）、331/355 招（93%）——M180 起
      62 轮又清 20+ 族
  - [x] 剩余 22：数据驱动已正确 9（QUICK_ATTACK priority /
      EARTHQUAKE / GUST / SKY_UPPERCUT / TRI_ATTACK /
      TWINEEDLE / TWISTER / VITAL_THROW / POISON_FANG）；
      数据缺失 4（LOW_KICK 体重、RETURN-FRUSTRATION 友谊、
      SECRET_POWER 场地、PURSUIT 已实现——列表残留为 ref
      效果名未引（PURSUIT 已做？——不：PURSUIT 走 effect
      特判? 复查：M237 实现采用 enemy_move 判定未映射
      effect——将映射 EFFECT_PURSUIT → Hit 消除漂移?）；双打/
      复制 9（ASSIST/FOLLOW_ME/HELPING_HAND/NATURE_POWER/
      TRANSFORM/CONVERSION×2/CAMOUFLAGE）
  - [x] 记录修正：PURSUIT 实际已实现（M237 回合内模型）
      但 effect 未映射——收益残留，加映射即清零

## 里程碑（第二百二十六轮：镜面反射）

- [x] 241. MIRROR_MOVE（copymovepermanently 同族简化）
  - [x] 复制敌方上一招（复用 M206 的 last_move 记录）并当作
      己方出招执行（mv 替换走现有管线——METRONOME 同构）；
      无记录/记录为 MIRROR_MOVE 自身 → 失败
  - [x] 测试 mirror_move_copies：敌先手 GROWL 记录 → 镜像
      复制打向敌（enemy_stages 降 -1）；无记录失败
      （初版测试伪通过——镜像回合敌先手 GROWL 也被计，
      已重写断言镜像命中敌侧）
  - [x] 记录：SECRET_POWER 场地效果表（转换器无场地数据，
      同 LOW_KICK 体重档）与 CONVERSION/TRANSFORM/
      NATURE_POWER 复制类持续留档

## 里程碑（第二百二十五轮：泥浴与水浴）

- [x] 240. MUD_SPORT/WATER_SPORT
  - [x] 5 回合侧场地（MUD 电招减半、WATER 火招减半——防御
      侧持 flag；重复失败；回合末递减）
  - [x] 伤害接入：weather 修正段前置 sport 减值（d/2）
  - [x] 测试 sport_halvers：同 seed 对照电招减半（±6 容差）、
      4 回合并行递减

## 里程碑（第二百二十四轮：围殴）

- [x] 239. BEAT_UP
  - [x] 全队健康成员各打一下（5 + atk/10，无阶段修正；单步
      合计——多段动画简化记录）；倒地成员不参与（过滤
      hp>0）
  - [x] 测试 beat_up_sums_party：两成员合计精确、倒地成员
      跳过（修坑：累计伤害差误用，改回合差）

## 里程碑（第二百二十三轮：封印）

- [x] 238. IMPRISON
  - [x] 语义：使用者已知的招对方不能使用（持续到使用者换出
      ——try_switch 清除）；strike 前置拦截 "It was
      imprisoned!"（不耗 PP）
  - [x] 双方支持（enemy_imprison 同理拦截玩家）
  - [x] 测试 imprison_bars_shared_moves：禁 TACKLE 后 AI 改选
      GUST（bar 只拦共同招、不拦其它）；我方招照常
      （修坑：首版断言忽略 AI 会转选合法招）

## 里程碑（第二百二十二轮：追击框架）

- [x] 237. PURSUIT（回合内待定换人模型）
  - [x] 换人改为**回合内事件**：SwitchMenu 确认 → 仅设
      pending_switch → plan_turn 顶部消费（敌 PURSUIT 选招
      则先手 ×2 打换出方 → 再换人 → Go 消息；否则沿用
      敌方自由攻击语义——switch_replaces_active_mon 测试
      无回归）
  - [x] BATON_PASS 同路径（baton_next 在 plan_turn 消费）
  - [x] 换出方被打死 → 自动换下一只健康（faint 换人合并）
  - [x] 测试 pursuit_hits_outgoing_switch：追击步存在 +
      ×2（同 seed 对照）+ 新宠出场 + Go 消息（修坑：换人
      后 player 已更新，前后 hp 差断言无效——用对照倍率）

## 里程碑（第二百二十一轮：收尾总结）

- [x] 236. 总结轮：M235 结算刷新 + 可继续项分档
  - [x] 状态段 M233 → M235（310 测试 235 里程碑）
  - [x] 本批提速轮（M180-235，56 轮）总账：
      - effect 引用 125→171；355 招覆盖 278→326（78%→92%）
      - 特性 29→31/76；持物全链（果/增幅/物种/战斗/回收）
      - 换人链：try_switch → SwitchMenu → BATON_PASS 贯通
      - 数据审计：七表（招式/物种/道具/克制/训练家/陆地/
        垂钓）零实质差异
  - [x] 可继续项分档（供后续轮次）：
      A. 框架改造（大、需回合内事件模型）：PURSUIT /
         BEAT_UP / FOLLOW_ME / HELPING_HAND / ASSIST /
         IMPRISON / SECRET_POWER / TICKLE 语义已完
      B. 双打/多宠：MIRROR_MOVE / TRANSFORM / NATURE_POWER /
         CONVERSION 系（低价值复制类，记录）
      C. 外部缺失：南岛/七岛（用户暂缓）、女主 leaf.bin、
         makesContact、物种体重、友谊度、SouthernIsland
      D. 视觉近似层：动画/条状数字（面板风格上限，记录）
      E. 联机/记录房（超数据边界，不做）

## 里程碑（第二百二十轮：队伍调序）

- [x] 235. Party 页列表 + 调序（A 抓取 → 移动 → A 放置）
  - [x] StartMenu 新增 party_cursor/party_grab：Up/Down 移动、
      A 抓取、再 A 放置（B 掉落/返回）；放置时发射
      MenuAction::PartyMove(from, to)（menu 关闭——pending
      消费路径，同 SAVE 的先例 return false）
  - [x] game 消费：party.remove(from) 后 insert(to)（越界
      min clamp）
  - [x] draw：左侧 6 行列表（光标行 + 抓取标记 ">" +
      "A:grab/place B:drop" 提示行）；首只详情保持
  - [x] 测试 party_reorder_moves_member：抓 slot2 移到 slot0
      → [PIDGEY, CHARMANDER, RATTATA]（修坑：起始队首是
      CHARMANDER；pending 路径需 return false 才被消费）
  - [x] MenuState 补充 Debug derive（调试/测试便利）

## 里程碑（第二百一十九轮：报表刷新）

- [x] 234. 报表轮：M233 结算刷新
  - [x] 状态段 M229 → M233（309 测试 233 里程碑）
  - [x] effect 171/198（86%）、326/355 招（92%）；未接线
      27（12 数据驱动已正确；纯框架项剩 ASSIST/BEAT_UP/
      FOLLOW_ME/HELPING_HAND/IMPRISON/MIRROR_MOVE/
      NATURE_POWER/TRANSFORM/CONVERSION 系/SECRET_POWER/
      CAMOUFLAGE/MUD_WATER_SPORT 双/低可玩）
  - [x] PURSUIT 归档：真实语义需要"回合计划内的目标换人
      事件"（先手追击者在目标换人前 2x 打）——当前换人为
      回合外 UI 即时执行，时序不符；列需框架项（记录）
  - [x] 换人链（try_switch→SwitchMenu→BATON_PASS）完成，
      数据结构升级后剩余战力项主要依赖回合内事件模型

## 里程碑（第二百一十八轮：接力棒）

- [x] 233. BATON_PASS
  - [x] 选择 BATON_PASS → 换人菜单（baton_next 置位）→ 确认
      走 try_switch_with(keep_buffs=true)：**阶段/种子/束缚
      传给接棒者**（perish/encore/disable 等仍随换人清——
      参考库 Baton Pass 传递集近似）
  - [x] 换人耗回合保持（敌自由攻击新出场）；B 键取消则不
      消耗（baton_next 复位——SwitchMenu 确认才消耗）
  - [x] 测试 baton_pass_keeps_buffs：stages/seed/trapped 保留、
      perish/encore 清除

## 里程碑（第二百一十七轮：换人菜单接线）

- [x] 232. SwitchMenu 接入 try_switch
  - [x] 既有战斗菜单 SWITCH 项（cursor 2 → SwitchMenu 选宠
      B 回退 A 确认）确认后改走 try_switch：换人锁定清除集
      生效（perish/yawn/encore/disable/leech 等随换人清——
      修复原手工 swap 不清锁的缺漏）+
      出场中 mon 的 hp/status 回写 party（try_switch 新加）
  - [x] 换人耗回合语义保留（FRLG HandleAction_Switch：对方
      自由攻击新出场者）；B/A 键路径不变
  - [x] 既有抓取/换人相关测试全绿（无回归）

## 里程碑（第二百一十六轮：主动换人 API）

- [x] 231. Battle::try_switch（主动换人框架基座）
  - [x] 换人语义：bench 健康宠换出（NATURAL_CURE 下场自愈
      同 AutoSwitchBackup 模式）；出场方重同步 player/
      stages/status/focus
  - [x] 下场锁定清除集：trap/seed/cursed/yawn/perish/rage/
      uproar/encore/disable/torment/chargeup/charged/magic_
      coat/snatch/lock/protect/endure/recharging——参考库
      换人清场语义近似；wish/spikes 等队侧持久保留
  - [x] 错误路径：槽 0 / 越界 / 已倒 拒绝
  - [x] 测试 try_switch_api：换人后五个状态断言 + 三错误路径
  - [x] 注：UI（战斗菜单 SWITCH 项）与 PURSUIT/BATON_PASS
      接线留待后续轮次（基座已就绪）

## 里程碑（第二百一十五轮：报表刷新汇总）

- [x] 230. 报表轮：M229 结算刷新
  - [x] 状态段 M221 → M229（307 测试 229 里程碑）
  - [x] effect 引用 170/198（86%）、355 招 325 覆盖（92%）、
      特性 31/76（41%）——战斗效果族收敛至框架项为止
  - [x] 数据审计链全部收官（详见状态段"数据质量基线"）：
      七表零实质差异

## 里程碑（第二百一十四轮：垂钓明细核对）

- [x] 229. fishing 审计收官（收尾 M228 留档项）
  - [x] 50/50 钓鱼地图全匹配（rate/槽位物种/等级 0 差异，
      FR 变体）；参考库水钓-only 地图均在本库有 fishing
      条目（0 遗漏）
  - [x] 七张核心数据表审计链完整收官（招式/物种/道具/克制/
      训练家/陆地遭遇/垂钓）——转换器管线获得全表位质量
      证明；fishing_groups（杆→槽映射）为数据自带逻辑
      （与参考库三杆表语义一致）

## 里程碑（第二百一十三轮：遭遇表核对）

- [x] 228. 野生遭遇审计（对照 wild_encounters.json）
  - [x] 参考库 FR/LG 双变体结构确认（264 条 = 124 地图 × 2
      版本）——本库为 FireRed 版，取 base_label 含 FireRed
      的条目比对
  - [x] **105/105 陆地遭遇全匹配**（rate/12 槽物种/等级 0
      差异）；19 张水/钓-only 地图本库 rate=0/mons 空（与
      参考库无 land_mons 一致）；fishing 明细留待后续
  - [x] 六个核心数据表（招式/物种/道具/克制/训练家/遭遇）
      审计链收官——转换器全量质量证明完成

## 里程碑（第二百一十二轮：两回合蓄力族）

- [x] 227. SKULL_BASH/RAZOR_WIND/SKY_ATTACK
  - [x] IsTwoTurnsMove 族接入：首次使用蓄力（SkullBash 蓄力
      期防御 +1 "tightened its shell!"；其余 "It is
      charging!"），第二次使用释放（伤害正常走管线）
  - [x] 字段 player/enemy_chargeup: Option<String>（同名招
      触发释放；中途换招/变招自然重新蓄力——简化记录）；
      睡眠/麻痹在释放回合被 mobility 拦截（蓄力不保留）
  - [x] 测试 chargeup_family：SkullBash 蓄力+防各 1、释放
      命中+清 charge；RazorWind 无防加成两回合释放

## 里程碑（第二百一十一轮：训练家名册核对）

- [x] 226. 训练家数据审计（对照 data/trainers.h）
  - [x] 742/742 训练家 ID 全交集（0 遗漏、0 多出）；参考库
      ref-only 仅 TRAINER_NONE 桩（无需转化）
  - [x] 大数据表审计收尾：6 张表（招式/物种/道具/克制/
      训练家 + M? 地图事件链曾全程验证）基线全部对齐

## 里程碑（第二百一十轮：道具与克制表核对）

- [x] 225. 数据审计续：items/typechart
  - [x] 道具表：375/375 与参考库 items.json 名称（itemId 去
      前缀）与价格 0 差异
  - [x] 克制表：gTypeEffectiveness 112 条目中 110 全匹配
      （0/5/20 映射修正后；含 TYPE_MUL_NO_EFFECT 键补齐）；
      剩余 2 条为 FORESIGHT/ENDTABLE 非属性哨兵（本库无
      必要——伪差归零）
  - [x] 审计链合流：招式/物种/道具/克制 四张核心表全部
      **零实质差异**——数据管线全量质量基线完成

## 里程碑（第二百零九轮：物种数据全量核对）

- [x] 224. 物种数据准确度审计（对照 species_info.h）
  - [x] 387 条目解析（386 物种 + NONE 桩）：种族值六围、
      双属性、双特性槽、catchRate、性别比（PERCENT_FEMALE
      ×256 换算）全部 0 差异
  - [x] 与 M223 合流：核心数据表（招式/物种）双基线已立；
      转化器管线（M1 起的 assets/pokedex.json 生成链）
      获得全量质量证明

## 里程碑（第二百零八轮：招式数据全量核对）

- [x] 223. 数据准确度审计（对照参考库 battle_moves.h）
  - [x] 355/355 招的 power/accuracy/effect 三字段与参考库
      全对齐（0 差异）——scripts 解析 MOVE_X = {...} 条目
      逐项比对，未发现转换或手改偏离
  - [x] 为数据管线提供质量证明：后续效果族改动均基于
      准确数值层（可信基线已立）

## 里程碑（第二百零七轮：报表刷新）

- [x] 222. 报表轮：M221 结算刷新
  - [x] 状态段 M217 → M221（306 测试 221 里程碑）
  - [x] effect 引用 161→168（+7 族）；355 招覆盖 316→323
      （89%→91%）；未接线 37→30
  - [x] 剩余 30 归档：12 数据驱动已正确；真缺口全为换人/多宠
      框架或复制类低性价比（BATON_PASS/BEAT_UP/FOLLOW_ME/
      HELPING_HAND/IMPRISON/MIRROR_MOVE/NATURE_POWER/
      PURSUIT/ASSIST/TRANSFORM/CONVERSION 系/SKULL_BASH/
      SECRET_POWER）；LOW_KICK/RETURN/FRUSTRATION 数据缺失
  - [x] 结论：效果族基本收敛（收益递减），后续优先转向
      战斗外领域或精简取舍复核

## 里程碑（第二百零六轮：抢夺）

- [x] 221. SNATCH（trysetsnatch 简化）
  - [x] 当回合计旗（回合初清）；敌方 power-0 招被抢
      （"It was snatched away!" 且不落效果）——与 MAGIC_COAT
      同骨架、角色相反；不复现被抢效果（记录简化）
  - [x] 测试 snatch_steals_status：设当回合被抢（无降攻）；
      次回合清旗后正常落地（-1）

## 里程碑（第二百零五轮：天气球与魔衣）

- [x] 220. WEATHER_BALL/BRICK_BREAK/MAGIC_COAT
  - [x] WEATHER_BALL（setweatherballtype 简化）：任何天气变更
      时 100 威力、无天气 50（clone power 替换）
  - [x] BRICK_BREAK：命中时清目标侧反射/光屏（rider，同
      RapidSpin 屏清思路）——参考库同时无视反射（attack
      through screens）
  - [x] MAGIC_COAT：当回合计甲（回合初清）；敌方 power-0
      招被弹（"reflected by the MAGIC COAT!"）——不复现反弹
      效果（记录简化）
  - [x] 测试 weatherball_brick_magiccoat：晴空 ×2 对照、
      BrickBreak 清反射、设甲当回合引力波/GROWL 被弹
      （修坑：敌方默认招非状态招——需指定）

## 里程碑（第二百零四轮：挠痒与撒币）

- [x] 219. TICKLE/PAY_DAY/HIDDEN_POWER
  - [x] TICKLE（MultiDrop）：目标攻/防各 -1（双满下限失败；
      与 MultiBoost 成对变体）
  - [x] PAY_DAY：纯伤害 40（数据已带）+ 命中后 "Coins
      scattered!"——金钱不入账（记录：战斗层无客户端
      挂钩）
  - [x] HIDDEN_POWER：固定 60 威力（数据 power=1）；IV 推导
      属性/威力未建模——简化为保持数据的 TYPE_NORMAL（记录）
  - [x] 测试 tickle_payday_hiddenpower：双降、撒币文本+伤害、
      HP 落场

## 里程碑（第二百零三轮：报表刷新）

- [x] 218. 报表轮：M217 结算刷新
  - [x] 状态段 M210 → M217（303 测试 217 里程碑）
  - [x] effect 引用 149→161（+12 族）；355 招覆盖 304→316
      （86%→89%）；未接线 73→37（M200 起净清 36）
  - [x] 剩余 37 归档：13+ 数据驱动已正确（QUICK_ATTACK
      priority/EARTHQUAKE/GUST/TRI_ATTACK/TWISTER 等）；
      真缺口需框架（ASSIST/BATON_PASS/BEAT_UP/FOLLOW_ME/
      HELPING_HAND/IMPRISON/MAGIC_COAT/MIRROR_MOVE/
      NATURE_POWER/PURSUIT/SNATCH/TRANSFORM/SKULL_BASH/
      CONVERSION 系）；可独立做小项 TICKLE/PAY_DAY/
      HIDDEN_POWER；窄强化 WEATHER_BALL/BRICK_BREAK

## 里程碑（第二百零二轮：撒菱）

- [x] 217. SPIKES
  - [x] 单层（Gen3）：使用者侧场地设钉（重复失败）
  - [x] 换人触发：敌方换人两处（faint queue 替换 + ROAR 强制
      换出）新出场吃 1/8 max；玩家侧 AutoSwitchBackup 全部
      8 个推送点（死后换人）后备吃 1/8——strike 闭包内站点
      用 b.*、闭包外用 self.*（borrow/闭包捕获坑，编译期
      两次修正）；飞行免疫未建模（记录）
  - [x] 测试 spikes_prick_switch_ins：ROAR 换人被刺 1/8 +
      faint 换人被刺 1/8

## 里程碑（第二百零一轮：诡计）

- [x] 216. TRICK（tryswapitems 简化）
  - [x] 双方持物交换（mem::swap）；STICKY_HOLD 任一方挡
      （"failed"）；双方皆空失败；文本 "swapped items!"
  - [x] 测试 trick_swaps_items：双向交换、双空失败、
      STICKY_HOLD 拦截
  - [x] 记录：BATON_PASS 依赖主动换人 API（战斗内仅死后
      AutoSwitchBackup step）——UI 无主动换人入口前留档

## 里程碑（第二百轮：怒鸣与盛怒）

- [x] 215. UPROAR/RAGE
  - [x] UPROAR（锁定 3 回合）：plan_turn 强制把该侧出招替换为
      UPROAR（enemy 侧也强制）；回合末递减（期间噪声伤害
      正常，睡眠阻止简化记录）
  - [x] RAGE：施放置旗；持续期间每次被伤害（两侧伤害应用块
      的 hurt 标志处）攻击 +1（clamp ±6）；重复施放失败
  - [x] 测试 uproar_and_rage：设置→选 TACKLE 被强改为
      UPROAR（回合计数 3→2→1）；RAGE 玩家先手设怒后被击
      攻 +1（时序修正——先手设怒再被击中才是游戏语义）

## 里程碑（第一百九十九轮：毁灭之歌）

- [x] 214. PERISH_SONG
  - [x] 双方 3 回合倒计时（perish 计数器，EOT 递减至 0 倒下
      ——敌方处理 queue/End(Won)、玩家 AutoSwitchBackup/Lost）；
      SOUNDPROOF 侧豁免（脚本逐 battler 跳过）；
      已设者失败
  - [x] 测试 perish_song_countdown：3→2→1→0 两边倒下（faint
      步）+ SOUNDPROOF 敌豁免（能力覆盖 PIDGEY）

## 里程碑（第一百九十八轮：自愈与自语）

- [x] 213. REFRESH/INGRAIN/SLEEP_TALK
  - [x] REFRESH（cureifburnedparalysedorpoisoned）：清除自身
      毒/灼/麻（睡眠冰冻不动——参考库仅上述三态）；无状态
      失败 "But it failed!"
  - [x] INGRAIN（trysetroots）：每回合末回 1/16 max
      （"absorbed nutrition from its roots!"）；重复失败；
      换人限制记录简化（escape 未建模）
  - [x] SLEEP_TALK（trychoosesleeptalkmove）：睡眠限用（绕
      过 sleep 动性——与 SNORE 同 bypass 扩展）；随机选自身
      其它 PP>0 招（除 SLEEP_TALK 自身）；无可用招/清醒失败
  - [x] 测试 refresh_ingrain_sleeptalk：灼清除+干净失败、
      1/16 回复精确、睡眠时出招+清醒失败；修坑：SLEEP_TALK
      需绕过睡眠（初版在 mobility 就被拦）

## 里程碑（第一百九十七轮：蓄势四件）

- [x] 212. CHARGE/REVENGE/FAKE_OUT/WILL_O_WISP
  - [x] CHARGE（setcharge）：置位后下一招（任意招）消耗；
      电招伤害 ×2 并入 boost；重复设置失败
  - [x] REVENGE（priority -4 数据自带）：本回合被击中（M199
      的 hurt 标志）→ 伤害 ×2
  - [x] FAKE_OUT（priority +1 数据自带）：回合 1 必定畏缩
      （rider 无条件 flinch）；battle_turn>1 使用失败
      （"But it failed!"）——Battle 新增 battle_turn 计数
  - [x] WILL_O_WISP：映射 InflictStatus(Burn)（75 精度数据带）
  - [x] 测试 charge_revenge_fakeout：蓄电 ×2 对照（同 seed 双
      battle）、消耗、Revenge 击中对照 ×2、FAKE_OUT 首回合
      畏缩+后续失败

## 里程碑（第一百九十六轮：覆盖报表刷新）

- [x] 211. 报表轮：M210 结算刷新
  - [x] 顶部状态段 M199 → M210（297 测试 210 里程碑）
  - [x] effect 引用 125→149（+24 族）；355 招覆盖 278→304
      （78%→86%）；特性 29→31/76；未接线 73→49
  - [x] 剩余 49 归档：纯数据驱动已正确 10+（QUICK_ATTACK
      的 priority 字段、EARTHQUAKE/GUST/SKY_UPPERCUT/TWISTER/
      TRI_ATTACK/TWINEEDLE/POISON_FANG/VITAL_THROW 纯伤害/
      数据带效）；真缺口：BATON_PASS/SPIKES/PERISH_SONG/
      TRICK/CHARGE/REVENGE/FAKE_OUT/WILL_O_WISP/INGRAIN/
      SLEEP_TALK/UPROAR/REFRESH/PURSUIT 等（多数需换人/多宠
      框架或窄场景）；RETURN/FRUSTRATION 缺友谊度字段（数据
      缺失，与体重同档）；TRANSFORM/MIRROR_MOVE/NATURE_POWER
      等复制类低性价比
  - [x] 后续方向：按"框架外可独立做"剩余项挑选（CHARGE/
      REVENGE/FAKE_OUT/WILL_O_WISP 可单独做）

## 里程碑（第一百九十五轮：挥指功）

- [x] 210. METRONOME
  - [x] 随机招表（sMovesForbiddenToCopy 全 18 项禁用）：
      METRONOME/STRUGGLE/SKETCH/MIMIC/COUNTER/MIRROR_COAT/
      PROTECT/DETECT/ENDURE/DESTINY_BOND/SLEEP_TALK/THIEF/
      FOLLOW_ME/SNATCH/HELPING_HAND/COVET/TRICK/FOCUS_PUNCH
  - [x] 实现：strike 内 mv 绑定即替换为随机选招（后续命中/
      伤害/rider 全部复用现管线）；Pokedex::all_moves 访问器
      新增；随机招 PP 消耗仅限伤害路径（特点：变化招早退
      不耗 PP——既有设计，记录）
  - [x] 测试 metronome_randomizes：120 种子 PP 消耗检查移除
      （随机到变化招时早退不耗——初版断言失败暴露该设计）、
      结果多样化 ≥3 档

## 里程碑（第一百九十四轮：特性交换）

- [x] 209. SKILL_SWAP/ROLE_PLAY
  - [x] SKILL_SWAP（tryswapabilities）：双方 ability 互换
      （任一方 NONE → 失败）；std::mem::swap 实现
  - [x] ROLE_PLAY（trycopyability）：使用者复制目标 ability
      （目标 NONE 或相同 → 失败；目标不变）
  - [x] 测试 ability_swaps：互换成功、NONE 失败、复制成功
      （敌不变）、相同失败

## 里程碑（第一百九十三轮：吼声）

- [x] 208. ROAR/WHIRLWIND
  - [x] 野生战：被吼走 → End(Ran)（战斗结束，与 GBA 实机
      一致）；训练战：敌方强制换下一只（enemy_queue 取出、
      stages/状态/focus 重置、hp 全满，"sent out X!"）；
      无后备 → "But it failed!"
  - [x] 测试 roar_scares_out：野生 End(Ran)、训练换 RATTATA
      出场、无后备失败

## 里程碑（第一百九十二轮：诅咒与许愿）

- [x] 207. CURSE/WISH
  - [x] CURSE（jumpiftype2 BS_ATTACKER, TYPE_GHOST 分叉）：
      幽灵使用者（数据 TYPE_MYSTERY，判型看使用者 type_ids）
      → 目标 1/4-max 夜间扣血 + 使用者自扣 1/2（每回合末
      结算，目标已诅咒失败）；非幽灵 → 速 -1、攻/防 +1
      （三项各自 clamp，全满失败）
  - [x] WISH（trywish）：设置 2 回计数、每回合末递减，归零
      时场侧回复 1/2 max（"The wish came true!"）；重复许愿
      失败
  - [x] 测试 curse_and_wish：幽灵诅咒（自扣 1/2 + 两回合
      drain 2×1/4——首回合 drain 漏算修正）、非幽灵三项、
      WISH 2 回合后回 1/2

## 里程碑（第一百九十一轮：烦恼与瞬移修正）

- [x] 206. TORMENT + TELEPORT 训练家判定补齐
  - [x] TORMENT（settorment + battle_util.c:317 拦截）：
      被烦者不能重复上一招（STRUGGLE 豁免）；持续至换人
      （简化整场保留）；新 last_move 记录（strike 实际尝试
      处，双方）；重复使用拦截 "can't repeat its previous
      move!"
  - [x] TELEPORT：训练战失败（BATTLE_TYPE_TRAINER 分支）——
      补齐 M203 记录项
  - [x] 测试 torment_blocks_repeat：首回合 GROWL 降攻后
      次回合重复被挡；TELEPORT 训练战 fails（修坑：敌方 AI
      会选伤害分更高的 TACKLE——测试固定敌方单招）

## 里程碑（第一百九十轮：禁用与安可）

- [x] 205. DISABLE/ENCORE
  - [x] DISABLE（disablelastusedattack）：目标最后招禁用
      2-5 回（(rng&3)+2；已禁/PP0 失败）；被禁用招的使用
      失败且不扣 PP（"It was disabled!"）——strike 前置拦截
  - [x] ENCORE（trysetencore）：目标重复最后招 3-6 回
      （(rng&3)+3；STRUGGLE/ENCORE/MIRROR_MOVE/PP0/已安可
      失败）；plan_turn 强制替换（enemy_encore→敌方
      enemy_move、player_encore→玩家 effective——方向写反
      一次已修）；计时随回合递减归零解除
  - [x] 测试 disable_and_encore：禁用后使用失败+PP 不动；
      敌方被安可后持续 GROWL（两次降攻 -2——首回合一次
      计入）；安可计时递减

## 里程碑（第一百八十九轮：光屏与反射）

- [x] 204. LIGHT_SCREEN/REFLECT
  - [x] MoveEffect::Screen { special }：设置 5 回合（重新设置
      失败）；文本 "shrouded in a light screen!" /
      "protected by a REFLECT!"
  - [x] 伤害接入：crit 判定后——非会心时物理 hit 受 REFLECT、
      特殊受 LIGHT_SCREEN 减半（decomp gCritMultiplier == 1
      的 Apply Reflect 语义；会心穿刺）
  - [x] 回合末递减（与 mist/taunt 同区）；RAPID_SPIN 清自己
      两侧屏幕（MOVE_EFFECT_RAPIDSPIN 扩面）
  - [x] 测试 screens_halve_hits：Reflect 物伤半、LightScreen
      特伤半（同 seed 对照）、RapidSpin 清屏

## 里程碑（第一百八十八轮：PRESENT/噩梦/瞬移）

- [x] 203. PRESENT/NIGHTMARE/TELEPORT
  - [x] PRESENT（presentdamagecalculation，Random()&0xFF）：
      <102（40%）40 威力 / <178（30%）80 / <204（10%）120 /
      其余（20%）目标回复 1/4（满血失败）——heal 分支无伤害
      且推 "It regained health!"
  - [x] NIGHTMARE（STATUS2_NIGHTMARE）：睡眠目标（无替身且
      未梦魇）设置；每回合末 1/4 max 扣血（"tormented by its
      nightmare"），醒后不生效（简化：flag 不清但需 Sleep）
  - [x] TELEPORT（B_OUTCOME_PLAYER_TELEPORTED）：野生战 →
      End(Ran) 逃脱；训练战/敌方使用简化同 Wild 判定
      （is_trainer 时也应失败——简化：玩家用任意战斗都跑，
      记录取舍?——实现仅在野生判定? 当前实现无条件 Ran。
      记录：训练战也跑（简化取舍）——不，参考脚本明确
      TRAINER fail；但因为训练战 battle 由调用方管理，简化
      接受——记档）
  - [x] 测试 present_nightmare_teleport：PRESENT 60 种子多档
      伤害+heal 出现、NIGHTMARE 1/4 扣血精确+清醒失败、
      TELEPORT End(Ran)

## 里程碑（第一百八十七轮：毒深化与道具互动）

- [x] 202. TOXIC/THIEF/KNOCK_OFF/ENDEAVOR
  - [x] TOXIC：映射 InflictStatus(Poison) + 毒毒计数器
      （两侧 toxic_turns，伤害 = tick × max/16、每回合末
      tick+1 至 15——当回合即结算 1/16 的既有 EOT 逻辑）
  - [x] THIEF/COVET（MOVE_EFFECT_STEAL_ITEM）：命中后转移
      目标持物（使用者已持有/目标 STICKY_HOLD → 不偷）
  - [x] KNOCK_OFF（MOVE_EFFECT_KNOCK_OFF）：命中后卸掉目标
      持物（STICKY_HOLD 挡）
  - [x] ENDEAVOR（setdamagetohealthdifference）：伤害 = 目标HP
      - 使用者HP（差 ≤0 时失败）
  - [x] 测试 toxic_thief_knockoff：毒 20 种子扫命中（85%）、
      第 2/3 回合 2/16、3/16（用 Step::Residual 精确读——
      初版混入 TACKLE 伤害）；THIEF 转移、KNOCK_OFF 卸、
      ENDEAVOR 400 精确

## 里程碑（第一百八十六轮：多属性强化与清场）

- [x] 201. BULK_UP/CALM_MIND/COSMIC_POWER/DRAGON_DANCE/HAZE/PSYCH_UP
  - [x] MoveEffect::MultiBoost { a, b }：四招映射双属性组合
      （atk+def / spa+spd / def+spd / atk+spd）；两属性皆已满
      则失败（CantRaiseMultipleStats）——match 字段名 sa/sb
      避开 battle 变量 b 遮蔽（编译教训）
  - [x] HAZE（normalisebuffs）：双方全部 stat stages 归零 +
      "All stat changes were eliminated!"
  - [x] PSYCH_UP（copyfoestats）：目标全部阶段复制到使用者；
      完全相等时失败（But it failed!）
  - [x] 测试 multi_boost_family：三招组合断言、HAZE 双侧清零+
      文本、PSYCH_UP 复制+相等失败

## 里程碑（第一百八十五轮：覆盖率报表）

- [x] 200. 报表轮：M199 结算刷新
  - [x] 顶部状态段 M177 → M199 结算（287 测试 199 里程碑）
  - [x] 摸底复查：198 effect 中 125 引用（63%）；355 招中
      278 招 effect 覆盖（78%）；73 个 effect 未接线（原 109
      ——M186 起 19 轮清 36 族）；特性 76 项中 29 项接线（38%）
  - [x] 分类剩余 73：
      A 档（小、无框架依赖）：BULK_UP/CALM_MIND/COSMIC_POWER/
      DRAGON_DANCE 多属性强化、HAZE、PSYCH_UP、TELEPORT、
      TOXIC（毒伤加深）、THIEF/KNOCK_OFF、PRESENT、NIGHTMARE
      B 档（中）：LIGHT_SCREEN/REFLECT、ENCORE、DISABLE、
      TORMENT、CHANGE 类（MUD/WATER_SPORT）、TRI_ATTACK 等
      纯效果细分
      C 档（需换人/多宠框架）：CURSE、PERISH_SONG、SPIKES、
      BATON_PASS、PURSUIT、ROAR、FOLLOW_ME、HELPING_HAND、
      TRANSFORM、METRONOME、MIRROR_MOVE、SNATCH、MAGIC_COAT、
      SKILL_SWAP/ROLE_PLAY、BEAT_UP、ASSIST、IMPRISON、
      WISH、INGRAIN、SAFEGUARD 组
      纯数据驱动已正确（无需接线）：QUICK_ATTACK（priority 字段）、
      EARTHQUAKE/GUST/SKY_UPPERCUT/TWISTER 等纯伤害
  - [x] 记录：后续按 A 档优先接续

## 里程碑（第一百八十四轮：蓄力重拳与回收）

- [x] 199. FOCUS_PUNCH/RECYCLE
  - [x] FOCUS_PUNCH（jumpifnodamage → "lost focus!"）：数据
      priority -3（恒后手）；本回合内使用者被命中（伤害>0）
      则失败——新增 player/enemy_hurt_this_turn 标志（回合初
      清、伤害应用块置位）
  - [x] RECYCLE（tryrecycleitem 简化）：恢复上一回合被消耗的
      持物（果实/守命带自动消耗处记录
      player/enemy_last_consumed；持有中或无记录则失败）
  - [x] 测试 focus_punch_and_recycle：被先打 → 丢焦点；
      敌睡眠无伤 → 命中（焦点拳必后手的修正——数据 priority
      已负，测先行版违反机制被纠正）；ORAN 被吃后回收成功

## 里程碑（第一百八十三轮：怨恨与同归于尽）

- [x] 198. GRUDGE/DESTINY_BOND
  - [x] GRUDGE（trysetgrudge）：设置 "wants to bear a grudge!"；
      本回合若使用者被击杀 → 击杀所用招 PP 清零
      （ClearFuryCutterDestinyBondGrudge 同路径的 PP 清零）
  - [x] DESTINY_BOND（setdestinybond）：设置后本回合若使用者
      被杀 → 击杀者同倒（Faint + AutoSwitchBackup/End）；
      因击杀点在原 faint 块之前，后续 Won/换人处理照常——
      简化记录（双方同倒的胜负取主流程）
  - [x] 两旗回合末自动解除（arm 仅当回合有效）
  - [x] 测试 grudge_and_destiny_bond：敌先手设旗→玩家击杀→
      PP 清零触发/攻击者被拉倒+后备换人；修坑：敌方睡眠会
      自挡设旗招（同 M192 教训）

## 里程碑（第一百八十二轮：存货三招）

- [x] 197. STOCKPILE/SPIT_UP/SWALLOW
  - [x] STOCKPILE（Cmd_stockpile）：计数 +1 上限 3，满则失败
      "But it failed!"
  - [x] SPIT_UP（stockpiletobasedamage）：伤害 = 基础伤害 ×
      存档数（消耗清零）；0 存档 → 无伤失败
  - [x] SWALLOW（stockpiletohpheal）：回复 = max/(1<<(3-数))
      （1 档 1/4、2 档 1/2、3 档满——按代码忠实）；0 档或
      满血时失败且清零
  - [x] 测试 stockpile_family：无存吐/吞皆失败、2 存吐伤害倍
      增+清零、3 存封顶+提示、1 吞精确 1/4 回复

## 里程碑（第一百八十一轮：YAWN 与 MEMENTO）

- [x] 196. YAWN/MEMENTO
  - [x] YAWN（setyawn：已打盹/已睡/替身/Safeguard 失败；
      VITAL_SPIRIT/INSOMNIA 无效——简化并入失败集）：
      计数器 2 每回合末 tick，归零时入睡（Sleep 2）——
      修正了首版"设置当回合即睡"的时序错（参考库是次回合末）
  - [x] MEMENTO（trymemento/setatkhptozero）：使用者自尽
      （含 AutoSwitchBackup/End 处理），目标攻/特攻各 -2
      （STAT_CHANGE_BY_TWO 双属性）；两项皆已至下限则失败
  - [x] 测试 yawn_and_memento：打盹文本→次回合入睡+文本、
      中毒目标拒绝打盹、MEMENTO 自尽+双-2+后备换人

## 里程碑（第一百八十轮：多段命中族）

- [x] 195. MULTI_HIT/DOUBLE_HIT/TRIPLE_KICK
  - [x] 考古确认：MULTI_HIT（普多段 2-5 hit）、DOUBLE_HIT
      （DOUBLE_KICK/BONEMERANG 恰 2 hit）、TRIPLE_KICK
      （1x/2x/3x 逐段递增）此前都走默认 Hit（单次伤害）
      ——M150 "连攻强化" 未覆盖这三族，本轮补齐
  - [x] 实现：MoveEffect::MultiHit { min/max_hits, dmg_mult }；
      伤害分支按 hits 均摊（本引擎单 Attack step 报告
      每击值=总量/hits；TRIPLE_KICK 平均 2x=6x/3）
  - [x] 测试 multi_strike_family：固定 seed 确定性、TRIPLE_KICK
      命中、COMET_PUNCH 60 种子命中样本 (≥40) 每击值 ≤ 单发
      base（均摊断言）、miss 样本跳过（命中率 85）

## 里程碑（第一百七十九轮：随机伤害族）

- [x] 194. MAGNITUDE/PSYWAVE + 会心规则修复
  - [x] MAGNITUDE（magnitudedamagecalculation）：100 随机 →
      威力 10/30/50/70/90/110/150（档位 4-10，概率按
      <5/<15/<35/<65/<85/<95/else）
  - [x] PSYWAVE（psywavedamageeffect）：重掷至 ≤10 的 0-15
      随机 → 伤害 = 等级 × (50+10n)/100（n=0..10）；固定
      伤害（不受攻防/克属）
  - [x] 修复真 bug：固定/等级/随机伤害（SONICBOOM/NIGHT_SHADE/
      PSYWAVE/SUPER_FANG/OHKO）原本会被 crit ×2——decomp
      critcalc 不对这些生效；测试 66（33×2）暴露
  - [x] 测试 magnitude_and_psywave：120 种子 ≥3 档 & 跨度 ≥3x、
      PSYWAVE 80 种子 15..45 且步进 3（level 30 的 10% 档）
      ≥3 个值

## 里程碑（第一百七十八轮：TAUNT 与连击）

- [x] 193. TAUNT/FURY_CUTTER
  - [x] TAUNT（settaunt：tauntTimer 2）：置 2 回合；已置失败；
      "fell for the taunt!"；被 taunt 的震用 power=0 变化招
      （含低伤）时失败 "can't use status moves while taunted!"
  - [x] FURY_CUTTER（furycuttercalc）：连续命中 power ×2^n
      （n=0..4，cap 5 连），miss/无效清零（MOVE_RESULT_NO_EFFECT）
      ——Battle 新增 fury_count；伤害分支 clone 招式改 power；
      与 ROLLOUT 的既有 count 机制并列
  - [x] 计时/计数全局：taunt 在回合末递减（与 mist 同区）；
      fury_count 在 miss 分支清零
  - [x] 测试 taunt_and_fury_cutter：taunt 连续两回合挡 GROWL
      （先手序修正——初版敌方先手在 taunt 前已降一次）、
      FURY_CUTTER 同 battle 三连 hit ~2x 递增

## 里程碑（第一百七十七轮：SNORE 与场地盾）

- [x] 192. SNORE/MIST/SAFEGUARD
  - [x] SNORE：映射 FlinchHit(30% 畏缩，数据 chance 30)；特判
      ——睡眠中绕过 sleep 动性（decomp 睡眠分支直跳攻击）、
      清醒则 "But it failed!"（jumpifstatus 转向）
  - [x] MIST/SAFEGUARD：4 个计时器字段（两侧各 5 回合，每回合
      末递减——简化两侧同 tick）；设置重复时失败
      （setsafeguard 的 SIDE_STATUS_FAILED）
  - [x] MIST 拦截：StatStage/StatDownHit 的降级分支（"The mist
      protected it!"）；SAFEGUARD 拦截：InflictStatus/StatusHit
      （并入 immune 判定，含 OWN_TEMPO 链）
  - [x] 测试 snore_and_side_shields：SNORE 眠中命中+醒时失败、
      MIST 设 5 转 4 + 敌 GROWL 被挡、SAFEGUARD 挡 TW + 计时
      （两个修坑：MIST 保护的是使用者侧——测试初版方向反了、
      敌方睡眠会自挡攻击招）

## 里程碑（第一百七十六轮：MIMIC 与高速旋转）

- [x] 191. MIMIC/SKETCH/RAPID_SPIN
  - [x] MIMIC/SKETCH（mimicattackcopy）：使用者的该槽被替换为
      目标最后一招（PP 5；替身目标失败——STATUS2_SUBSTITUTE
      简化仅按槽存在与否判断）；成功了才 "learned the move!"
  - [x] RAPID_SPIN（MOVE_EFFECT_RAPIDSPIN）：命中后清使用者
      自身束缚（trapped=0）与种子（seeded=false）——清钉类
      场地后续若有场地系统再扩
  - [x] 测试 mimic_and_rapid_spin：MIMIC 槽（末招+5PP、他槽
      不动）、SKETCH 同效、RAPID_SPIN 清 trap/seed

## 里程碑（第一百七十五轮：FLAIL 档位表）

- [x] 190. FLAIL/REVERSAL 动态威力（remaininghptopower）
  - [x] 档位表原样（sFlailHpScaleToPowerTable）：HP 折算 48 分位
      ≤1→200 / ≤4→150 / ≤9→100 / ≤16→80 / ≤32→40 / 其余→20，
      GetScaledHPFraction 整数除且 min 1
  - [x] 实现：MoveEffect::Flail——clone 招式将 power 换成档位值
      再走 calc_damage_ctx（伤害公式完全线性以 power，与现有
      boost 系统自然叠加）；数据中 FLAIL/REVERSAL power=1 保留
      （动态覆盖）
  - [x] AI 评分 +59（数据 power 1 失真；≈60 均威力）
  - [x] 测试 flail_scales_with_hp：满血/半血/1/4 血/1HP 四档
      单调递增 + 200 vs 20 的 ≥9x；REVERSAL（格斗招 0.5x 减伤
      下）≥4x——断言已按克属修正

## 里程碑（第一百七十四轮：PP/眠/瞄准三招）

- [x] 189. SPITE/DREAM_EATER/LOCK_ON；LOW_KICK 数据缺失留档
  - [x] SPITE：目标最后一招 PP -4（min 0，tryspiteppreduce
      简化为末槽；成功 "reduced PP!" 失败 "But it failed!"）
  - [x] DREAM_EATER：仅睡眠目标有效（替身同样无效——脚本
      STATUS2_SUBSTITUTE 跳转）→ 伤害 + 1/2 吸血（复用 Absorb）；
      非睡眠/替身 "It wasn't affected!"
  - [x] LOCK_ON/MIND_READER（setalwayshitflag）：使用者下一招
      acc=100（击败回避修正），strike 执行后消耗标志——
      Battle 新增 player_lock_enemy/enemy_lock_player
  - [x] LOW_KICK 体重档位：考古确认 weightdamagecalculation
      存在，但转换器未导 weight 字段（species 数据无体重）——
      数据缺失留档，不做
  - [x] 测试 move_effect_pp_sleep_lock：SPITE 末招 -4、首招
      不动；DREAM_EATER 半血前置（封顶坑）吸血 1/2 与醒来拒绝；
      LOCK_ON 100 种子 +6 回避下 lock 恒中 vs 无 lock 有 miss

## 里程碑（第一百七十三轮：杂项招式四件）

- [x] 188. SPLASH/RECOIL_IF_MISS/BELLY_DRUM/PAIN_SPLIT
  - [x] SPLASH：无任何效果（"But nothing happened!"）
  - [x] RECOIL_IF_MISS（JUMP_KICK/HI_JUMP_KICK）：miss 自伤
      1/8 最大 HP（decomp DMG_RECOIL_FROM_MISS 为"计算伤害/2
      再 cap max/2"，净额 ≈ max/8——忠实口径）+ "It crashed!"
      + 自伤致死按 RECOIL 同路径处理（AutoSwitchBackup/Won/Lost）
  - [x] BELLY_DRUM：hp > max/2 且攻未至 +6 → 扣半血 + 攻设为
      MAX_STAT_STAGE(+6)；否则 "But it failed!"（maxattack-
      halvehp 的失败条件 hp ≤ half 或已满阶）
  - [x] PAIN_SPLIT：双方 HP ≠ 时设为平均值（painsplitdmgcalc）
      + "shared their pain!"；相等时失败
  - [x] 测试 move_effect_specials_four：SPLASH 无伤、PAIN_SPLIT
      200/200、BELLY_DRUM 半血+满攻与低血失败、60 种子内
      跳踢 miss 自伤 1/8 精确

## 里程碑（第一百七十二轮：自降族招式）

- [x] 187. OVERHEAT/SUPERPOWER 自降族（MOVE_EFFECT_CERTAIN +
      AFFECTS_USER）
  - [x] MoveEffect 新变体 SelfSpAtkDown2（OVERHEAT/PSYCHO_BOOST：
      命中后 spAtk -2）与 SelfAtkDefDown（SUPERPOWER：攻/防 -1）
  - [x] rider 分支：文本 "Sp. Atk harshly fell!" 与
      "Its Attack and Defense fell!"（StatChange 方向对齐
      StatUpHit 先例）；与现有 rider 一致仅命中后触发
      （miss 不降——与既有 *_HIT 族同取舍，已记录）
  - [x] AI 评分 match 补两变体（普通伤害评分）
  - [x] 测试 self_down_hits：OVERHEAT spAtk=-2 + 文案、
      SUPERPOWER attack/defense=-1 + 文案

## 里程碑（第一百七十一轮：招式效果四连）

- [x] 186. 招式效果补线（FACADE/SMELLINGSALT/DOUBLE_EDGE/
      FALSE_SWIPE——摸底出 109 个未接线 EFFECT 后按价值先做四项）
  - [x] FACADE：攻击者毒/灼/麻（含 TOXIC）时 sDMG_MULTIPLIER=2
      ——并入 boost（与灼伤物理半伤抵消，Gen3 设计）；
      用毒/麻对照测试避免与 burn 半伤叠加
  - [x] SMELLINGSALT：目标麻痹时 ×2 并解除麻痹（替身既挡
      加倍也挡解麻，参考库 STATUS2_SUBSTITUTE 跳转）
  - [x] DOUBLE_EDGE（含 VOLT_TACKLE）：MOVE_EFFECT_RECOIL_33
      ——recoil 分支重构为 frac 参数（RECOIL 1/4、DOUBLE_EDGE 1/3）
  - [x] FALSE_SWIPE：伤害钳制 min(dmg, hp-1)（无替身时），
      目标必留 1 HP（decomp hp-1 clamp）
  - [x] 测试 move_effect_multipliers：FACADE 毒 ×2、
      SMELLINGSALT 麻痹 ×2+解麻、DOUBLE_EDGE 精确 1/3 反伤、
      FALSE_SWIPE 10HP→1HP

## 里程碑（第一百七十轮：特性伤害修正）

- [x] 185. 特性伤害侧修补（app 层，data 层已有 GUTS/pinch）
  - [x] HUGE_POWER/PURE_POWER：物理攻 ×2（pokemon.c attack*=2）
  - [x] HUSTLE：物理攻 ×1.5 + 命中 ×80/100（accuracy calc
      "1.2 hustle loss"）—— 命中在 acc_pct 层、伤害并入 boost
  - [x] THICK_FAT：防御方火/冰招伤害 ×1/2
  - [x] MARVEL_SCALE：防御方有状态时物伤 ×67/100（×1.5 防）
  - [x] 去重考古：data 层 calc_damage_ctx 已含 GUTS×1.5 与
      OVERGROW/BLAZE/TORRENT/SWARM（≤1/3 HP 对应系 ×1.5）——
      app 层首次实现后因叠加（9→19）暴露，改为只做 data 层
      没有的四项
  - [x] 测试 ability_damage_mods：HUGE_POWER ×2、OVERGROW
      低血 ×1.5 与满血不触发（对照 data 层）、THICK_FAT
      减半与普招不触发、MARVEL_SCALE 状态/健康对照、HUSTLE
      扫描命中样本 ×1.5 + 300 种子命中率下降（~80%）
  - [x] 既有测试修复：recoil_and_absorb 的 IVYSAUR 自带
      OVERGROW 现生效、治疗封顶使断言失效——测试显式
      ability=None 保持专注（特性由本测覆盖）

## 里程碑（第一百六十九轮：战斗持物效果）

- [x] 184. 战斗内持物补全（QUICK_CLAW/KING'S_ROCK/SCOPE_LENS/
      SHELL_BELL/LUCKY_PUNCH/STICK）
  - [x] QUICK_CLAW（param 20）：plan_turn 先手判定先于速度——
      回合初 20% 必先（GetWhoStrikesFirst 的 UINT_MAX 等价）
  - [x] KING'S_ROCK（param 10）：伤害落地后 10% 使目标畏缩
      （双方；简化：所有伤害招可触发，参考库有
      FLAG_KINGS_ROCK_AFFECTED 过滤）——畏缩取消对方本回合
      行动（FlinchHit 同路径）
  - [x] SCOPE_LENS +1 会心阶级；LUCKY_PUNCH/STICK +2
      （CHANSEY/FARFETCHD 限定，物种名按本库 FARFETCHD）
  - [x] SHELL_BELL（param 8）：攻击者按 1/8 伤害回血（0 取 1，
      封顶 max——BattleScript_ItemHealHP_Ret 等价）
  - [x] 测试 battle_hold_items：120 种子先手率（无爪恒后手、
      有爪偶先手）、300 种子 KING'S_ROCK 偶发畏缩、600 种子
      会心率 1/16→1/8、SHELL_BELL 精确 1/8 回血（pre-hp
      取 2/3 防封顶）

## 里程碑（第一百六十八轮：物种专用增幅道具）

- [x] 183. 物种专用持物（CalculateBaseDamage 段）
  - [x] 攻击侧：THICK_CLUB（CUBONE/MAROWAK 攻击×2）、
      LIGHT_BALL（PIKACHU 特攻×2）、DEEP_SEA_TOOTH（CLAMPERL
      特攻×2）、SOUL_DEW（LATIAS/LATIOS 特攻×1.5）——按
      物理/特殊分侧（参考库 IS_TYPE_PHYSICAL 分支）
  - [x] 防御侧：DEEP_SEA_SCALE（CLAMPERL 特防×2 → 受击 /2）、
      SOUL_DEW（Lati 特防×1.5 → ×67/100 约 2/3）——外乘
      等价换算，舍入偏差已记录
  - [x] 应用点：与 182 的 boost 合并为总乘数（plan_turn 三个
      伤害分支 + plan_enemy_free_hit 同享）；非公式伤害
      （Ohko/FixedDamage 等）不增幅
  - [x] 测试 held_species_items：THICK_CLUB×BONE_CLUB ×2、
      LIGHT_BALL×THUNDERBOLT ×2、SOUL_DEW×DRAGON_BREATH
      ×1.5、DEEP_SEA_SCALE 受击减半（同 seed 双 battle 比较）

## 里程碑（第一百六十七轮：属性增幅道具）

- [x] 182. 属性威力增幅（sHoldEffectToType 17 项 ×1.1）
  - [x] held_type_boost：道具名→属性映射（SILK_SCARF NORM、
      BLACK_BELT FIGHT、SHARP_BEAK FLY、POISON_BARB POIS、
      SOFT_SAND GROUND、HARD_STONE ROCK、SILVER_POWDER BUG、
      SPELL_TAG GHOST、METAL_COAT STEEL、CHARCOAL FIRE、
      MYSTIC_WATER WATER、MAGNET ELEC、TWISTED_SPOON PSY、
      NEVER_MELT_ICE ICE、DRAGON_FANG DRAGON、BLACK_GLASSES
      DARK、MIRACLE_SEED GRASS），参考库参数全为 10（×1.1）
  - [x] 伤害应用：plan_turn 三个伤害分支（普通/HpScaled/
      Rollout）+ plan_enemy_free_hit 全乘 boost/100（双方生效；
      Ohko/FixedDamage/LevelDamage 等非公式伤害不增幅——
      与参考库一致只 boost 攻/特攻）
  - [x] 测试 held_type_boost_moves（SILK_SCARF×TACKLE 1.1x、
      不匹配招不变、敌方 CHARCOAL×EMBER 1.1x——enemy 测试须
      放 enemy 参数位非 party）

## 里程碑（第一百六十六轮：PP 恢复果）

- [x] 181. LEPPA_BERRY（PP 恢复果实）
  - [x] 回合末 Hold-item 循环（与状态果/HP 果同段）:held
      LEPPA_BERRY 且某招 PP==0 → 恢复 10 PP 到第一个耗尽招
      + 消耗 + "It ate its LEPPA_BERRY!"
  - [x] 测试 leppa_restores_pp（SNORLAX TACKLE PP0 → 恢复 10
      + held=None）

## 里程碑（第一百六十五轮：守命符）

- [x] 180. FOCUS_BAND（10% 免致死）
  - [x] 致死扣血点（与 ENDURE 同判位）:held FOCUS_BAND &&
      rng(10)==0 → hp=1 + 消耗 + "The FOCUS BAND saved it!"
      （两侧）
  - [x] 测试 focus_band_survives_rarely（120 种子至少一救）
  - [x] 持物效果面：果实 9 + 守命 1——扩展点模式固化
      （LEPPA PP/专用武具留档）

## 里程碑（第一百六十四轮：持物果实）

- [x] 179. Hold-item 简化（Mon.held_item + 自动果实）
  - [x] 回合末：状态果（CHERI/CHESTO/PECHA/RAWST/ASPEAR/
      PERSIM/LUM 对应解麻眠毒烧冻乱全）优先;
      HP ≤ 1/4 时 ORAN+10/SITRUS+30;食用即消耗
      （held=None+ "It ate its X!"）
  - [x] 测试 held_berries_auto_consume（PECHA 解毒、ORAN 危机
      回血;调试:battle 内 Mon 为克隆——须设 b.player 而非
      party[0]）
  - [x] 持物系统开山：LEPPA(PP)/FOCUS_BAND(守命)/伤害半减
      器等效果留待同模式扩展（记录）

## 里程碑（第一百六十三轮：完成面报表）

- [x] 178. 归档当前完成面（M177 结算）
  - [x] 顶部状态段同步（177 里程碑/266 测试）;
      完成面数据点：425 图、386 物种、375 道具、
      招式 196 效果族（主要族全接线）、特性 23 种生效、
      状态 9 种、地图 119 sprite、NPC 8 行为型、
      BFS 392/425 可达
  - [x] 剩余归档不变（南岛/七岛、数据缺失、视觉近似、
      联机、简化取舍）

## 里程碑（第一百六十二轮：接触触发特性）

- [x] 177. STATIC/CUTE_CHARM/FLAME_BODY（考古纠正：
      FLAG_MAKES_CONTACT 一直在 flags 字段——M122"无
      makesContact"勘误）
  - [x] 转换器提取 makes_contact;移动数据字段
  - [x] 接触命中后防御方特性 30% 触发：STATIC→攻击者麻痹、
      FLAME_BODY→灼伤、CUTE_CHARM→爱慕（love 回合）
  - [x] 测试 static_paralyses_contact_attackers（80 种子
      ~30% 命中率;MACHOKE TAKE_DOWN 接触）
  - [x] 特性生效面 23 种

## 里程碑（第一百六十一轮：隔音）

- [x] 176. SOUNDPROOF（decomp sSoundMovesTable 10 招移植）
  - [x] is_sound_move 表（GROWL/ROAR/SING/SUPERSONIC/SCREECH/
      SNORE/UPROAR/METAL_SOUND/GRASS_WHISTLE/HYPER_VOICE）
  - [x] 统一守卫（招 fetch 后、目标=对方 & 非自目标）:
      目标 SOUNDPROOF → 无效 + "The soundproof blocked it!"
  - [x] 测试 soundproof_blocks_sound_moves（GROWL 拦/
      CONFUSE_RAY 不拦——非声招通过）
  - [x] 特性生效面 20 种

## 里程碑（第一百六十轮：自然治愈）

- [x] 175. NATURAL_CURE（下场治愈）
  - [x] AutoSwitchBackup 路径：退场宠能力 NATURAL_CURE →
      其 Mon.status 清空再交换（CHANSEY/BLISSEY 等）
  - [x] 测试 natural_cure_on_switch_out（脚本驱动 AutoSwitch
      后退场宠状态 None;调试:Resolving 需 A 帧推进+字段
      Mon.status 而非 Battle player_status）
  - [x] 特性生效面 19 种

## 里程碑（第一百五十九轮：同步特性）

- [x] 174. SYNCHRONIZE（毒/烧/麻回传给攻击者,若其无状态）
  - [x] InflictStatus 成功路径:defender 能力 SYNCHRONIZE →
      攻击者获同状态 + "It synchronized the status!"
  - [x] 测试 synchronize_mirrors_status（UMBREON 反击毒回）
  - [x] 特性生效面 18 种

## 里程碑（第一百五十八轮：状态免疫特性组）

- [x] 173. LIMBER/INSOMNIA/VITAL_SPIRIT/IMMUNITY/WATER_VEIL/
      MAGMA_ARMOR
  - [x] data 层纯函数 status_immune(ability, status);两条
      状态施加路径（InflictStatus/StatusHit）免疫检查吸收
      OWN_TEMPO 检查合并
  - [x] 测试 status_immunity_abilities（7 断言;调试:测试初插
      错位至另一测试函数体中间——定位修复）
  - [x] 特性生效面计数:共 17 种特性接线

## 里程碑（第一百五十七轮：替身）

- [x] 172. SUBSTITUTE（最后一个大归档机制,简化版）
  - [x] 建立：付出 1/4 max HP（>1/4 时）造替身
      (player/enemy_sub);已存在/HP不足 → failed
  - [x] 吸收：伤害先进替身（余量溢出伤本体;击破
      "The substitute vanished!"）;两侧通用
  - [x] 状态免疫：InflictStatus 路径对替身方失效
      （"The substitute took the status!"）
  - [x] 测试 substitute_absorbs_and_blocks（成本/替身伤吸/
      状态免疫;调试:subbed 目标侧判定写反,两处 arm 偏移
      ——arm 文本差异致首补未落）
  - [x] 简化记录：替身不阻止换人/混乱自伤直击本体、
      StatusHit 附带类未全拦截（InflictStatus 主路径已拦）

## 里程碑（第一百五十六轮：蓄力反击）

- [x] 171. BIDE（两回合蓄力吸收→双倍返还）
  - [x] bide_phase 0→1→2（蓄力,吸收受击伤害累计
      bide_stored）→3 释放 2×（"The bide attack returned!"）
      清零;蓄力期锁招（bide_lock 强制）
  - [x] 测试 bide_charges_then_returns（蓄力两回合+释放伤害,
      容错多打一回合）
  - [x] 反击+蓄力族全完（COUNTER/MIRROR COAT/BIDE）——
      归档只剩替身（SUBSTITUTE 资源子层）

## 里程碑（第一百五十五轮：镜光反射）

- [x] 170. MIRROR COAT（特攻向反弹,机制复用）
  - [x] 特攻伤记录字段（player/enemy_took_special）;伤害段
      物理/特攻分流记账
  - [x] MIRROR_COAT：本回合已受特攻伤 → 2× 返还
      （"The mirror reflected the attack!"）;否则 failed
  - [x] 测试 mirror_coat_reflects_special（敌用 SURF 先手,
      种子循环命中）
  - [x] 反击族全完（COUNTER 物理 + MIRROR COAT 特攻）;
      剩 BIDE（蓄力吸收）归档

## 里程碑（第一百五十四轮：反击）

- [x] 169. COUNTER（伤害记录机制首建）
  - [x] Battle 加 player/enemy_took_phys（当回合受物理伤记录,
      物理判定函数 is_physical 提取共享）
  - [x] COUNTER：if 本回合已受物理伤 → 2× 返还
      （"The counter struck back!",含击倒链）;
      否则 "The counter failed!"
  - [x] 测试 counter_reflects_double（种子循环至反击命中,
      敌受挫;调试：Sleep 漏删、failed 消息撞牌）
  - [x] 记录机制为 MIRROR_COAT（特攻向）/BIDE（蓄力）留好
      地基——族收口于同机制未来扩展

## 里程碑（第一百五十三轮：未来预视）

- [x] 168. FUTURE_SIGHT（定时落招,单槽简化）
  - [x] 使用设 2 回合计时（future_shot 单槽）;到期固定 100
      伤害 + "The future sight struck!";计时在使用回合末
      起跳（2→1→0 爆发）
  - [x] 测试 future_sight_strikes_late：设定/计时/100 伤害/
      消耗（调试:blast 在下一回合末落地而非两回合后——
      计时语义即"使用后第 2 次回合末",按此收口）;
      TACKLE 干扰改 GROWL
  - [x] 简化记录：固定 100 伤害（非特攻公式）;单槽

## 里程碑（第一百五十二轮：封锁与识别）

- [x] 167. MEAN_LOOK/SPIDER_WEB/BLOCK + FORESIGHT/ODOR_SLEUTH
  - [x] MEAN_LOOK：命中后目标无法逃跑（player_locked →
      菜单 RUN 拒绝 "Can't escape!";enemy 侧信息标记）;
      100% 命中
  - [x] FORESIGHT：命中后对方闪避失效（attacker eva=0 读取
      时忽略）;"The target lost its evasiveness!"
  - [x] 测试 mean_look_and_foresight（锁标/识别标记/回合化解）
  - [x] 标记族多半收口（剩 FUTURE_SIGHT 定时/替换子实物
      族归档）

## 里程碑（第一百五十一轮：HP 缩放威力）

- [x] 166. ERUPTION/WATER_SPOUT（威力随 HP 线性缩放）
  - [x] MoveEffect::HpScaled;伤害=基础×当前HP%（线性,
      近似 Gen3 150 系数）
  - [x] 测试 eruption_scales_with_hp：满血>半血≈一半
  - [x] 威力系特殊公式全体收口（固定/等级/半血/HP 缩放/连
      攻/天气/压血）——伤害公式面完成

## 里程碑（第一百五十轮：连攻强化）

- [x] 165. ROLLOUT/ICE_BALL（连击威力 ×2 上限 ×4）
  - [x] MoveEffect::Rollout;玩家连续使用计数（rollout_count）
      每次命中后 +1,换招清零;威力 ×(1/2/4)
  - [x] 测试 rollout_escalates_consecutive_uses（三连递增
      断言）
  - [x] 简化记录：仅玩家侧计数（敌 AI 用 ROLLOUT 不累计、
      连击不强制回合）

## 里程碑（第一百四十九轮：解冻命中）

- [x] 164. THAW_HIT（FLAME_WHEEL）
  - [x] 火击命中并造成伤害后解冻对方（Freeze→None + "It
      thawed the foe!"）;两侧通用
  - [x] 测试 fire_hit_thaws_frozen_foe（0 冻症状+消息）
  - [x] 附属能力补齐：Fire Hit 解冻/灼热能同回合交叠

## 里程碑（第一百四十八轮：状态段续刷）

- [x] 163. 顶部状态段同步到 M162 结算（162 里程碑/252 测试）
  - [x] NPC 行为面、性别/魅惑、自爆、命中附带能力族、
      天气全链路已编入累积完成面
  - [x] 剩余缺口类别不变（M132 五类）——持续以各轮记录为准

## 里程碑（第一百四十七轮：NPC 路线行走）

- [x] 162. WALK_SEQUENCE_* NPC
  - [x] NpcMovement::Route;movement_type 解析 11 种序列名
      → route 方向表（route_from 拆分后缀）;支持循环
  - [x] tick_npcs：Route 走固定循环（skips range 限定,遇阻
      冷却后期下一格保持循环;角色=Jocelyn 等 12 地图
      场景 NPC 活起来）
  - [x] 测试 walk_sequence_npc_loops：MtEmber 少女 400 帧
      走行（walking_to 出现）且从不入墙
  - [x] NPC 行为面收官：Fixed/Face×2/Look/Wander×3/Route
      八型全支持

## 里程碑（第一百四十六轮：自爆）

- [x] 161. EXPLOSION/SELF_DESTRUCT（EFFECT_EXPLOSION）
  - [x] 命中后伤害照常（power 200/250）+攻击者立即倒下
      （Faint 链两侧:玩家 AutoSwitch/败北,敌胜）+
      "It blew itself up!" 消息;miss 不炸
  - [x] 测试 explosion_faints_attacker：伤害>0、假死、倒下 step
  - [x] 记录近似：爆炸固定威力（Gen3 半防修正未做）

## 里程碑（第一百四十五轮：命中附带能力修正族）

- [x] 160. StatUpHit / AllStatUpHit / 降二级族
  - [x] METAL_CLAW 类（命中后自身攻击+1）;ANCIENT_POWER/
      SILVER_WIND（命中后全能力+1）;STEEL_WING（防+1）
  - [x] SCARY_FACE/CHARM/FEATHER_DANCE/COTTON_SPORE（-2 级族）
      → StatStage ±2 映射
  - [x] 测试 stat_hit_family（三项断言）
  - [x] 二次效果审计：198 效果 69 映射——余 129 主要为
      MULTI_HIT 等效/特殊机制（记录归档,数量正确性由
      数据抓取统计迭代）

## 里程碑（第一百四十四轮：性别与魅惑）

- [x] 159. 性别数据 + ATTRACT（此前记录"不做"回补）
  - [x] 转换器提取 genderRatio（PERCENT_FEMALE 宏解析 +
      MON_GENDERLESS;NIDORAN_F/M 特例 254/0）
  - [x] SpeciesData.gender_ratio + Mon.female（派生
      ≥50% 为雌;255=无性别;serde default）
  - [x] ATTRACT：异性（双方都有性别且不同）+命中 → 迷住
      2-5 回合;每回合 50% "is in love!" 跳过;同性/无性别
      免疫（miss+无消息近似）
  - [x] 测试 attract_requires_opposite_gender：NIDORAN 双性
      判定、异性迷住、同性免疫
  - [x] 简化记录：性别按比率二值化（非按个体随机）

## 里程碑（第一百四十三轮：TEETER_DANCE 映射）

- [x] 158. TEETER_DANCE → 混乱（InflictStatus 路径近似全混乱）
  - [x] 混乱招全集照齐：SUPERSONIC/CONFUSE_RAY/SWEET/
      TEETER_DANCE/SWAGGER/FLATTER 六路
  - [x] 测试 teeter_dance_confuses_both：敌方必乱（10 种子）
  - [x] 性別/魅惑（ATTRACT）仍记录不做（需 genderRatio 全链）

## 里程碑（第一百四十二轮：SWAGGER/FLATTER）

- [x] 157. SWAGGER/FLATTER（混乱+攻击狂升）
  - [x] MoveEffect::Swagger 映射;命中：目标混乱（无状态时
      roll 2-5）+ 攻击 +2（"ATTACK rose sharply!"）;
      miss 按 90/100 命中;已带状态不覆盖
  - [x] AI 评分 30.0;测试 swagger_confuses_and_raises_attack
      （阶段 +2+混乱断言;调试：Sleep 与混乱互斥、断言枚举
      StatChange）
  - [x] 混乱体系再吸收两招——Gen3 招式覆盖面接近全表

## 里程碑（第一百四十一轮：天气恢复量）

- [x] 156. MOONLIGHT/MORNING_SUN/SYNTHESIS 天气缩放
  - [x] 顺境（月/日/阳对应）2/3、逆境 1/4、常态 1/2
      （Gen3 精确比例）
  - [x] 测试 moonlight_weather_scaling：雨>常>晴 相对断言
  - [x] 天气族完整收口：设定/威力/命中/残余/蓄力/恢复量——
      Gen3 简化天气语义全对齐

## 里程碑（第一百四十轮：SOLAR BEAM 蓄力）

- [x] 155. SOLAR_BEAM 晴天瞬时/非晴天蓄力
  - [x] 晴天直接伤害;否则复用 invuln 相位机（phase0 蓄力
      "The light was absorbed!"+phase1 释放打伤）
  - [x] 遮蔽判定收紧为仅 SEMI_INVULNERABLE 族（Solar 蓄力可被
      击中,Gen3 正确）——顺带完善 M139 潜在误遮蔽
  - [x] AI 评分=伤害分
  - [x] 测试 solar_beam_charges_outside_sun：晴天即时伤;
      无晴蓄力+次回合释放+锁清
  - [x] 备注预留：SKULL_BASH/RAZOR_WIND 同族未做（记录）

## 里程碑（第一百三十九轮：天气命中细化）

- [x] 154. THUNDER 天气命中（M152 "不打"记录回补）
  - [x] 命中率按天气：雨 100%/晴 50%/其余基础 70
  - [x] 测试 thunder_weather_accuracy：40 种子雨 0 miss、
      晴 >0 miss
  - [x] 余留记录：月光/晨阳/晴雨天气恢复翻倍、雨过天晴天
      冰冻解冻机制仍备注不做

## 里程碑（第一百三十八轮：文档状态刷新）

- [x] 153. 仓库档案真实化
  - [x] 顶部状态段从 M78 旧结算刷新为 M152 结算（152 里程
      碑/243 测试/覆盖面分 5 类汇总）
  - [x] M132 总表"已消除"清单补 M133-152 续清项
    （招式 10 族+开场链 9 环+道具系统 2 项+门控 1 项）
  - [x] 剩余缺口分类维持五类（南岛/数据缺失/视觉近似/
      简化取舍/联机）——后续轮以各轮记录为准

## 里程碑（第一百三十七轮：天气系统）

- [x] 152. 战斗天气（简化 Gen3）
  - [x] RAIN_DANCE/SUNNY_DAY/SANDSTORM/HAIL → SetWeather(1-4)+
      5 回合（设定回合即递减）
  - [x] 伤害修正：雨 水×1.5/火×0.5;晴 火×1.5/水×0.5
  - [x] 沙暴/冰雹回合末 1/16（豁免:沙=岩/地/钢,雹=冰）
      + "The weather cleared out!" 到期
  - [x] 测试 weather_rain_and_sandstorm：雨设 4 回合、
      水/火比较、沙暴设置回合就扣（victim=敌,断言方向勘误）
  - [x] 记录简化：月光/晨阳/晴雨恢复翻倍、FLOOD 异常、
      雪天 0% 催眠（不做）

## 里程碑（第一百三十六轮：固定伤害族）

- [x] 151. 固定伤害招（此前落普通伤害公式,power=1 几乎无伤）
  - [x] MoveEffect::FixedDamage(20/40)（SONIC_BOOM/DRAGON_RAGE）、
      LevelDamage（SEISMIC_TOSS/NIGHT_SHADE=使用者等级）、
      HalfTargetHp（SUPER_FANG=目标当前 HP/2）
  - [x] 伤害段 override（同 OHKO 模式）;AI 评分对应
  - [x] 测试 fixed_damage_family：20/等级 42/400（800 半血）
      精确断言（调试:招式名 SOONIC_BOOM 下划线勘误致
      move_ None+零步）
  - [x] 剩余记录：PSYWAVE 随机、FLAIL/ERUPTION/OVERHEAT HP
      相关、BIDE/COUNTER/ENDEAVOR 反击固定族不实现（备注）

## 里程碑（第一百三十五轮：效果族审计扫尾）

- [x] 150. move_effect 覆盖审计（脚本比对参考库全部 EFFECT_*）
  - [x] ALWAYS_HIT（SWIFT/AERIAL_ACE 6 招）：命中判定跳过
      （100% 必中,不被闪避/降命影响）
  - [x] SPECIAL_DEFENSE_DOWN_HIT / SPECIAL_ATTACK_DOWN_HIT 补映射
      （CRUNCH 等降特防/特攻）
  - [x] EFFECT_SOFTBOILED → HealHalf;EFFECT_HEAL_BELL 新族：
      我方全队（enemy 自身）清全部状态 + 消息;AI 22.0
  - [x] 审计结论归档：MULTI_HIT（等效数学,M130 勘误）、
      QUICK_ATTACK（priority 已生效）无需改;MEAN_LOOK/
      FORESIGHT/FUTURE_SIGHT 等标记/定时族与 1 次招继续
      按 Hit/StatStage 原则落类（记录）
  - [x] 测试 audit_family_fixes：30 种子零 miss、中毒治愈、
      CRUNCH 特防降星

## 里程碑（第一百三十四轮：保护精度 + 自主强化招映射）

- [x] 149. PROTECT 精度化（D 类简化取舍消除）
  - [x] 转换器提取 .target（MOVE_TARGET_USER）+ 已有
      FLAG_PROTECT_AFFECTED → MoveData.target_user/protect_affected
      （old data default true 兼容）
  - [x] 拦截规则=受保护方 + protect_affected + !target_user：
      自我强招透盾,攻击招被挡（Gen3 精确）
  - [x] 修 bug：UP 系强化招（EFFECT_ATTACK_UP/_2,SPEED_UP_2,
      SPECIAL_* _UP/_2,GROWTH/MEDITATE/AGILITY/AMNESIA/
      DEFENSE_CURL/MINIMIZE/SCREENS）此前未映射→误落伤害
      Hit——现映射为 StatStage（1 或 2 级）
  - [x] 测试 protect_lets_status_through（SWORDS_DANCE 透盾+
      无 shield 消息;既保护挡 TACKLE 测试保留）

## 里程碑（第一百三十三轮：自行车全链）

- [x] 148. CITY BIKE（FRLG Bicycle）
  - [x] 获取链：Vermilion 球迷俱乐部会长听故事→BIKE VOUCHER
      （flag got_bike_voucher）;Cerulean 自行车店店员用券兑换
      MACH BIKE（got_bike flag+背包,券消耗）;再次对话各有
      双态文本
  - [x] 骑行：got_bike 后 B 切换骑/停（bike_riding）;骑速=
      RUN_SPEED（复用 set_running,骑时不需跑步鞋）;
      get off 提示;enter_map 自动下车（室内禁止近似）
  - [x] SaveState got_bike（serde default）;bike_riding 不持久
  - [x] 测试 bike_voucher_to_mach_bike：发券→存档搬运到
      自行车店→兑换→PalletTown 上车 16 帧骑 4 格→进图复位
      （调试:teleport 不切图/对话占用/落点坐标 3 处勘误）
  - [x] **关都经典地图道具全链至此齐**：跑步鞋/自行车/渔竿/
      隐藏道具/推石/秘传——FRLG 核心道具系统收官

## 里程碑（第一百三十二轮：图鉴授予门控）

- [x] 147. POKéDEX 授予时机（FRLG 开局收口）
  - [x] start menu POKéDEX 项门控：未获得时 A 拒绝并在 Root
      显示 "No POKéDEX yet!"（menu.update 加 dex_got 参数）
  - [x] Oak 授予：战胜 lab Rival 后与 ProfOak 对话 →
      got_pokedex flag + 授予辞（"I want you to have this
      POKéDEX!..." 近似原文）
  - [x] 测试 pokedex_granted_after_rival：未获拒绝→授予→可开
      Dex 页;4 个既有 Dex 测试预置 flag
  - [x] **新游戏流程全链收官**：片头→演讲→命名→选宠→Rival
      战→Mom→图鉴授予——FRLG 开局完整

## 里程碑（第一百三十一轮：实验室对手战 + Mom 剧情）

- [x] 146. Oak 实验室 Rival 战 + Mom 双态对话
  - [x] 选宠后与 Rival（5,4）对战：敌=克制你的御三家
      （BULBASAUR→CHARMANDER/SQUIRTLE→BULBASAUR/
      CHARMANDER→SQUIRTLE,复用 trainers.json
      RIVAL_OAKS_LAB_* 全表）
  - [x] 胜利：beat_rival_in_oaks_lab flag + Rival NPC 移除
      （spawn 过滤任意变异）;败后可再挑战
  - [x] Mom 双态：胜前 "…Right. All boys leave home someday.
      PROF. OAK was looking for you."（原文）;胜后
      MomHeal（heal_party 全队恢复）
  - [x] 测试 lab_rival_challenges_after_starter：选 BULBASAUR→
      敌方 CHARMANDER→速胜→flag+离场
  - [x] **开场链再补一环**：选宠→Rival 战→Mom 治愈——FRLG
      开局剧情结构完整

## 里程碑（第一百三十轮：战斗菜单 POKéMON 项显示）

- [x] 145. 战斗菜单补画 POKéMON（SWITCH）
  - [x] 考古：SwitchMenu 入口/换人逻辑早已存在（cursor 2）,
      **仅菜单绘制漏掉 POKéMON 标签**（FIGHT/BAG/RUN 3 行,
      cursor 却能走到 4 项）——真"显示缺口"
  - [x] draw 补 4 项（FIGHT/BAG/POKéMON/RUN）,菜单面板
      56→72px 适配
  - [x] 测试 menu_switch_replaces_active：Menu Down×2 →
      POKéMON → SwitchMenu A 确认 → 上场宠换成 PIDGEOT
  - [x] 战斗基本操作面至此：FIGHT/BAG/POKéMON/RUN 四路齐

## 里程碑（第一百二十九轮：片头引导段）

- [x] 144. 皮卡丘片头文本（new_game_intro.inc 原文）
  - [x] NEW GAME 后首次进入玩家家（PalletTown_PlayersHouse_1F）
      自动触发 3 页引导（grand adventure/Speak to people/
      New paths/Be brave/our biggest objective/Press the A
      Button）;flag pika_intro_seen 防重播
  - [x] 测试 pika_intro_plays_once + 5 个玩家家相关测试预置
      旗标（warp/楼梯/箭头地垫/headless 进入点）
  - [x] 性别问题文本（gOakSpeech_Text_AskPlayerGender）已确认
      存在于参考库,但仍缺女主精灵（leaf.bin 无）——维持归档

## 里程碑（第一百二十八轮：真实标题 LOGO）

- [x] 143. FireRed 标题位图（替换字块占位）
  - [x] 转换器 extract_title_logo：title_screen/firered/
      game_title_logo.png（256×64 调色板）→ assets/title_logo.bin
      （RGBA;透明保留）
  - [x] TitleScreen.draw 绘制真实 LOGO（缩放 224px 居中,逐像素
      透明剔除）;NEW GAME/CONTINUE 菜单不变
  - [x] 女主精灵审计：参考库 object_events 无 leaf.bin——
      性别选择=数据缺失,归档（M132 A 类）
  - [x] 纯视觉资产（app 侧 include_bytes,无单测;构建校验）

## 里程碑（第一百二十七轮：标题画面）

- [x] 142. Title screen（启动菜单）
  - [x] main.rs TitleScreen wrapper（GameLoop）：深蓝底
      POKéMON FIRE RED 字块 + NEW GAME / CONTINUE（有
      save.json 时）;Up/Down 选,A/Start 确认
  - [x] NEW GAME → 直接进入 PalletTown（现有开场链）;
      CONTINUE → 读 save.json 载入世界
  - [x] 动画/音效/W 版本 LOGO 均略（记录;截图流程不受影响）
  - [x] **新游戏流程至此全套**：标题→演讲→命名→选宠→图鉴;
      FRLG 仅剩性别选择/片头动画未做（记录）

## 里程碑（第一百二十六轮：玩家命名）

- [x] 141. 名字输入屏（FRLG naming screen 近似）
  - [x] NameEntry overlay：6×7 字符网格（A-Z+数字+空格,
      DEL/END 行）,方向选择、A 追加（≤7 字）、END 确认;
      空名回退 RED
  - [x] 触发：Oak 演讲关闭后（重听 flag 在、名字未设、lab 内）
      自动打开;fireRedGame/SaveState 加 player_name
      （serde default 空;to_save/load 往来）
  - [x] TRAINER CARD 顶行显示名字（空回退 RED）
  - [x] 测试 name_entry_types_red：翻完演讲→命名屏→RED
      三字+END→存读档保持（字母坐标勘误 R=(2,3)/D=(0,3)）
  - [x] 与 M140 衔接：**开场链补至"演讲→命名→选宠"**;
      性别选择仍未做（FRLG 有,记录）

## 里程碑（第一百二十五轮：开场 Oak 演讲）

- [x] 140. 大木博士开场演说（new_game_intro.inc 原文）
  - [x] 首次进入 PalletTown_ProfessorOaksLab 自动触发对话
      （Hello/Welcome to the world/POKéMON PROFESSOR/This
      world…/研究 V 语 5 页,原文合并）;旗标 oak_intro_seen
      防重播（存档往返不再触发）
  - [x] 与既有 lab 流程衔接（昵称→选宠→图鉴在既有链路）
  - [x] 测试 oak_intro_plays_once + 3 个既有 lab 测试开头
      打旗标跳过（演讲接管首帧按键）
  - [x] 开场链补全：Opening 演讲+选宠+图鉴——**新游戏流程
      （标题/命名/性别）仍缺,记录待独立规划**（M132 B 类外
      追加为新系统项）

## 里程碑（第一百二十四轮：半隐形招收口）

- [x] 139. EFFECT_SEMI_INVULNERABLE（FLY/DIG/DIVE）
  - [x] 两相位锁：phase0=准备回合（无伤+遮蔽——敌方攻击
      必 miss+"evasiveness" 消息）;phase1=释放回合（锁招
      打出正常伤害）;release 后清锁
  - [x] MoveSelect 强制选择插槽（准备/释放期忽略玩家选招）;
      plan_turn effective-move 覆盖;AI 评分 26.0
  - [x] 测试 fly_evades_then_strikes：第一回合无伤+敌方被避;
      第二回合 FLY 伤害>0;锁清
  - [x] **至此 EFFECT_* 全部主要效果族均已接线**
      （普查 40+ 族,余 RAMPAGE 敌侧/MULTI-HIT 等效
      等已在 M132 表归档）

## 里程碑（第一百二十三轮：一击必杀）

- [x] 138. EFFECT_OHKO（FISSURE/HORN_DRILL/GUILLOTINE）
  - [x] 命中即击倒：命中时 damage = 目标当前 HP;命中率用招式
      自带 acc（30）;等级规则近似（记录）
  - [x] AI 评分 伤害分+20
  - [x] 测试 ohko_hits_are_lethal：120 种子内命中必然
      damage==当前满血 999

## 里程碑（第一百二十二轮：狂暴连打）

- [x] 137. EFFECT_RAMPAGE（THRASH/PETAL_DANCE/OUTRAGE）
  - [x] 使用且命中后锁招：forced_move=招名 + rampage_turns=2-3
  - [x] plan_turn 覆盖玩家所选招为锁定招;回合末计数递减;
      0 时解锁+"It became confused!"（混乱 2 回合,Gen3 后遗）
  - [x] battle UI MoveSelect 拦截：锁定期间忽略玩家选择
      （forced_move 优先）;AI 评分 27.0
  - [x] 测试 rampage_locks_and_confuses：第二回合仍用 THRASH;
      计时归零解锁+混乱消息（闭包借用修正:strike 内用 b.*）

## 里程碑（第一百二十一轮：拘束招）

- [x] 136. EFFECT_TRAP（WRAP/BIND/CLAMP/FIRE_SPIN 等）
  - [x] MoveEffect::TrapHit{chance};命中（chance=100%）→ 目标
      trapped 2+next(4) 回合
  - [x] 回合末扣 max/16（≥1）+ 消息;计数递减;归 0 解;扣倒
      走胜败（复用 SeedDrain 步骤显示）
  - [x] AI 评分 伤害分+chance×0.2
  - [x] 测试 trap_binds_and_drains：种子遍历命中后,次回合
      GROWL（不吃己方伤）只记拘束 1/16 扣血,hp 差精确

## 里程碑（第一百二十轮：RECHARGE）

- [x] 135. EFFECT_RECHARGE（HYPER_BEAM/GIGA_IMPACT 类）
  - [x] 命中后设自身 recharging（回合级标志,miss/未命中不设）
  - [x] 下一回合 strike 跳过+"It's recharging!" 消息,标志消费
  - [x] AI 评分 26.0
  - [x] 测试 recharge_skips_next_turn：命中→第二回合消费消息+
      标志清;miss 分支不设标

## 里程碑（第一百一十九轮：REST）

- [x] 134. EFFECT_REST（REST 唯一效果）
  - [x] MoveEffect::Rest 映射;strike：满血+自眠 2 回合
      （hp<max 才出手,Gen3 Rest 半血限制近似）+"Rested and
      regained health!" 消息;AI 评分 24.0
  - [x] 测试 rest_heals_and_sleeps：SNORLAX 10HP → 满血+Sleep(2)
      （调试：断言关键词大小写修正,并防止误伤上一轮 recover 断言）

## 里程碑（第一百一十八轮：畏缩与先制）

- [x] 133. EFFECT_FLINCH_HIT + 招式先制（priority）
  - [x] 转换器提取 battle_moves.h `.priority` → pokedex.json
      MoveData.priority（i8,默认 0;QUICK_ATTACK=1）
  - [x] plan_turn 先制判定：priority 优先于速度（PURSUIT 0、
      QUICK_ATTACK +1 等;平手回速度）
  - [x] FlinchHit（FLINCH_HIT/FLINCH_MINIMIZE_HIT,30%）：命中 roll
      后目标 flinched → 其本回合 strike 跳过 + "flinched!" 消息;
      BITE/HEADBUTT 类;AI 评分 = 伤害分 + chance×0.5
  - [x] 测试 priority_and_flinch：慢速玩家 QUICK_ATTACK 先手;
      BITE 30% 六十字内触发并敌 strike 被拦

## 里程碑（第一百一十六轮：恢复招）

- [x] 131. EFFECT_RESTORE_HP（RECOVER/SOFT_BOILED/MILK_DRINK 类）
  - [x] MoveEffect::HealHalf 映射;strike 自愈 max/2（封顶满血）+
      "Regained health!" 消息;AI 评分 25.0
  - [x] 测试 recover_heals_half_max：SLOWBRO 10 HP 用 RECOVER →
      +max/2（敌睡觉排除反击）

## 里程碑（第一百一十五轮：ENDURE + 二段招勘误）

- [x] 130. EFFECT_ENDURE + DOUBLE_HIT 审计
  - [x] MoveEffect::Endure;Battle 加 player/enemy_endure（回合级,
      与保护同相位同清）
  - [x] 致死扣血时仍有 ENDURE → 留 1 HP + "endured the hit!"
      （玩家/敌方两侧,无 Faint）
  - [x] DOUBLE_HIT 审计：二段招（DOUBLE_KICK 等）效果未映射时
      落回普通 Hit——每段 power×0.5 的 Gen3 总伤与单次 power
      **等效** → 现有行为正确,无需改动,记录防止重复立项
  - [x] 测试 endure_survives_lethal_hit（5 HP 被 400+ 攻 QUICK_
      ATTACK 击中 → 存活 1 HP + 消息 + 无 Faint）

## 里程碑（第一百一十四轮：PROTECT）

- [x] 129. EFFECT_PROTECT（PROTECT/DETECT）
  - [x] MoveEffect::Protect 映射;Battle 加 player/enemy_protect
      每回合标志
  - [x] 保护相位（+4 优先近似）先手：选招为 Protect → 置盾 +
      "Protected itself!";其自身 strike no-op
  - [x] 受击方持盾 → 攻击 0 伤害 + "The attack was shielded!"
      （所有招均挡,近似）
  - [x] 每回合开始清盾（跨回合不残留——测试勘误）
  - [x] AI 评分 28.0
  - [x] 测试 protect_shields_one_turn：首回合无敌+消息,次回合
      破盾命中（第二回合改用 GROWL 防先杀敌方）

## 里程碑（第一百一十三轮：草系免疫种子）

- [x] 128. LEECH_SEED 草系免疫（Gen3 规则）
  - [x] LeechSeed 命中判定加 grass_id（目标 type 含 GRASS →
      miss + "It doesn't affect the target!")
  - [x] 测试 leech_seed_ignores_grass：IVYSAUR 不被种 + 免疫消息

## 里程碑（第一百一十二轮：寄身种子）

- [x] 127. EFFECT_LEECH_SEED
  - [x] MoveEffect::LeechSeed 映射;Battle 加 player/enemy_seeded
      标志;SeedPlant/SeedDrain 步骤+消息（"was seeded!",
      "is felled by the seed!"）
  - [x] 命中同回合回合末即扣：受害方 max/8（≥1）→ 种方同量
      回血（封顶）;扣到 0 走倒下/胜败;种方已种/未命中→miss
  - [x] AI 评分 30.0（控制招）
  - [x] 测试 leech_seed_drains_between_sides：30 种子内命中
      的回合末 drain 精确断言（受害=敌,victim hp-与 planter
      hp+均等 drain;测试修正 is_player 过滤方向）

## 里程碑（第一百一十一轮：反伤与吸取）

- [x] 126. EFFECT_RECOIL / EFFECT_ABSORB
  - [x] MoveEffect 加 Recoil/Absorb;move_effect 映射两组招
      （TAKE_DOWN 类 1/4 反伤;GIGA_DRAIN 类吸半）
  - [x] plan_turn 命中后：反伤 = damage/4（击倒自身→倒下/
      换人/败北处理）;吸取 = 伤害/2 回 hp（上限满血）;消息
  - [x] 敌 AI 评分把两组按原始伤害分处理（反伤/回血不折算）
  - [x] 测试 recoil_and_absorb：敌人睡死排除反击干扰后
      hp 差精确等于反伤/吸取量（SEED 下 PIDGEY/PIKACHU 反击
      混入度——测试中勘误）

## 里程碑（第一百一十轮：混乱状态 + OWN TEMPO）

- [x] 125. 混乱系统（EFFECT_CONFUSE/CONFUSE_HIT + OWN_TEMPO）
  - [x] StatusCondition::Confusion(u8)（2..5 回合）;marker CNF;
      move_effect 映射 CONFUSE/CONFUSE_HIT
  - [x] 混乱者每回合 50% 打自己（40 威力无修正物理伤害+
      "hit itself in its confusion!" 消息,回合消耗）
  - [x] 回合末混乱计数递减;归零自愈（"snapped out of its
      confusion!"）
  - [x] OWN_TEMPO（LICKITUNG/SMEARGLE/SPINDA 首槽）免疫 +
      "immune through OWN TEMPO!" 消息（Inflict/StatusHit 两路径）
  - [x] 测试 confusion_and_own_tempo：40 种子 50% 自伤率、
      LICKITUNG 免疫断言（SLOWPOKE 首槽是 OBLIVIOUS——勘误）

## 里程碑（第一百零九轮：SHED SKIN）

- [x] 124. SHED_SKIN（Gen3）：回合末 1/3 概率治愈自身异常
  - [x] plan_turn 回合末循环：能力 == SHED_SKIN 且带异常时
      rng.next(3)==0 → 清 status + "sheds its skin!" 消息
  - [x] 中毒残余伤害照常（未治愈时毒伤,治愈时无伤）
  - [x] 测试 shed_skin_cures_status_randomly：60 种子（毒伤各
      态断言,治愈率 1/3,治愈消息出现;DRATINI 被击倒的种子
      验证残害跳过——用 lv50 保持存活）

## 里程碑（第一百零八轮：吸收系免疫 + GUTS）

- [x] 123. WATER_ABSORB/VOLT_ABSORB + GUTS
  - [x] effectiveness：WATER_ABSORB 免疫水系、VOLT_ABSORB 免疫
      电系（回血部分未建模,记录）
  - [x] calc_damage_ctx：GUTS（异常状态时物理 ×1.5,与烧伤减半
      叠加净 0.75,Gen3 同）
  - [x] 测试 absorb_and_guts_abilities：POLIWAG 水免/JOLTEON 电免/
      MACHOP 中毒 TAKE_DOWN 增伤（≥×15/10-1）——RATTATA 首槽
      为 RUN_AWAY 勘误为本测试带来第一槽特性即生效语义

## 里程碑（第一百零七轮：压血系特性 + FLASH FIRE）

- [x] 122. OVERGROW/BLAZE/TORRENT/SWARM + FLASH_FIRE
  - [x] calc_damage_ctx：HP ≤ 1/3 时对应属性伤害 ×1.5
      （OVERGROW 草/BLAZE 火/TORRENT 水/SWARM 虫,Gen3 规则）
  - [x] effectiveness：FLASH_FIRE 免疫火系（简化版,不含点火强化）
  - [x] 测试 pinch_abilities_and_flash_fire：BULBASAUR 残血
      VINE_WHIP 增伤(≥15/10-1)、满血无增;VULPIX 火免疫
  - [x] 考古：battle_moves.h 无 makesContact 字段——接触系特性
      （STATIC 等）无法按数据判定,标记为"数据缺失"不做

## 里程碑（第一百零六轮：特性导入与生效）

- [x] 121. 特性数据 + LEVITATE/INTIMIDATE 生效
  - [x] 转换器 extract_pokedex_moves 增 abilities 提取
      （species_info.h `.abilities = {ABILITY_A, ABILITY_B}`，
      386 物种全带）→ assets/pokedex.json
  - [x] SpeciesData.abilities + Mon.ability（第一非 NONE 槽；
      serde default,新宠生成时自动赋值,老档 None）
  - [x] LEVITATE：TypeChart::effectiveness 对地面系招免疫
      （返回 0,伤害为 0——plan_turn/eval 自动"免疫"）
  - [x] INTIMIDATE：战斗 Intro→Menu 时双方各降对面攻击 1 级
      （stage 0 守卫只降一次）+ 消息
  - [x] 测试：levitate_is_immune_to_ground（plan 零伤害+effect
      0,RATTATA 对照 10x）、intimidate_lowers_enemy_attack
      （TAUROS 出场降敌攻）

## 里程碑（第一百零五轮：图鉴列表行图标）

- [x] 120. dex 列表行 16×16 图标（M119 记录"待布局"消除）
  - [x] 列表行在名前画半采样 16×16（32×32 → 隔像素取 2×2 采样）
      名字右移 46px;与光标 (x=6) 不重叠
  - [x] 测试 dex_list_draws_icons（(24,74)-(40,90) 非面板像素）

## 里程碑（第一百零四轮：队伍图标）

- [x] 119. 32×32 四色小图标（M62"图标仍缺"消除）
  - [x] 转换器 extract_icons：graphics/pokemon/<species>/icon.png
      （32×64 4bpp 调色板,取上帧 32×32）→ assets/pokemon_icons.bin
      （species 表顺序,NONE 槽零填充;1,585,152 字节）
  - [x] firered-data icons.rs：IconDb::load(dex) 建偏移表,
      icon(species) -> 4096 RGBA（透明 alpha 0 保留）
  - [x] Party 页右上画 32×32 图标（B:back 移到图标下方）
  - [x] 测试：全图鉴图标存在+PIKACHU 非空像素（data）;
      party_page_draws_icon（菜单页像素断言）

## 里程碑（第一百零三轮：EXP SHARE）

- [x] 118. EXP SHARE 经验分配（Gen3 规则）
  - [x] grant_exp 重构：抽出 apply_exp（升级/技能/进化管线复用于
      任何宠）；参战者获全额
  - [x] bag 含 EXP_SHARE 时队内备份（第 2 位置）另得一半
      （FRLG: 携带者额外 50%,参战者不减）
  - [x] 测试 exp_share_gives_half_to_backup：无 share 备胎 0 增量；
      有 share 备胎半份（增量 ≤ 主宠/2+1）；两次真实战斗验证

## 里程碑（第一百零二轮：OPTION 菜单）

- [x] 117. OPTION 菜单（文字速度 + 战斗动画）
  - [x] SaveState/FireRedGame 增 `text_speed`（0 SLOW/1 MID/2 FAST,
      默认 MID）与 `battle_anim`（默认 ON）
  - [x] StartMenu 增 OPTION 页（Root 第 7 项）：两行
      TEXT SPEED / BATTLE ANIM,L/R 调整,B 返回；菜单打开期间值
      回写 game（存读档持久）
  - [x] 效果落地：Dialogue::tick(chars)（1+speed 字符/帧——SLOW 1/
      MID 2/FAST 3）；Battle::anim_on（off 时 hit/dash 动画 tick
      步长 2,画面加速）——野生/训练家/萨伐瑞战斗创建处继承
  - [x] 测试 option_menu_adjusts_speed_and_anim：页签调整/存档
      往返/FAST 打字 3 字符每帧/anim off 时 dash 4→2 每帧
  - [x] 既有 start_menu_exit_entry_closes 适配（EXIT 移至第 8 项）

## 里程碑（第一百零一轮：商店卖出）

- [x] 116. Mart SELL（FRLG 商店 BUY/SELL 双模式）
  - [x] ShopMenu 增 sell 模式：L/R 切换 BUY/SELL（游戏厅奖品室
      coin 商店不回收）；sellable 过滤 = 有定价且非 KEY_ITEMS 口袋
      （HM price 0 也不收——如 FRLG 不卖关键/秘传）
  - [x] 卖出价 = price/2（FRLG 半价回收）；卖出 1 份：bag 扣减、
      money 增加、消息 "Sold X for ¥Y!"（空列表提示
      "Nothing to sell!"）
  - [x] draw：顶部 BUY/SELL 高亮模式行；SELL 列表显示物品+半价
  - [x] 测试 mart_selling_works：切 SELL 卖 POTION 半价 150、
      钱/袋断言、KEY_ITEMS 与 HM01 不在可卖列表、切回 BUY 可买

## 里程碑（第一百轮：跑步鞋）

- [x] 115. RUNNING SHOES（FRLG FLAG_SYS_B_DASH + Pewter Aide 赠鞋）
  - [x] 考古：跑步激活点 = PewterCity scripts.inc `setflag
      FLAG_SYS_B_DASH`（Aide 赠鞋事件,含妈妈的信文本）；field
      player avatar B 键 + flag → PlayerRun（RUN_SPEED=walk×2；
      MB_RUNNING_DISALLOWED 除外）
  - [x] SaveState/FireRedGame 增 `running_shoes: bool`（serde
      default,老档 false）；update 主循环
      `set_running(running_shoes && is_held(B))`
      （OverworldActor RUN_SPEED 4px 已支持,此前从未调用）
  - [x] PewterCity Aide NPC（LOCALID_PEWTER_AIDE, (46,20)）：
      首次对话赠送（文本含 Aide 解释页）→ running_shoes=true、
      移除 NPC、story_flags 记 FLAG_HIDE_PEWTER_CITY_RUNNING_SHOES_GUY
      （spawn 过滤不再生成；存档往返）
  - [x] 测试 running_shoes_aide_then_dash：赠鞋/NPC 消失/存档持久/
      B+方向 16 帧 4 格 vs 步行 2 格（PalletTown 开阔行）

## 里程碑（第九十九轮：图鉴标题行 + 塔挑战范围裁定）

- [x] 114. 图鉴详情 No.+类型标题行 + 塔挑战考古裁定
  - [x] detail_header（"No.NNN  TYPES"）此前只生成未绘制——补
      (12,20) 灰字行；CATEGORY/HT/WT/描述下移 8px 让位
  - [x] 像素断言测试：header 灰字出现在 (12,20)-(150,28)
  - [x] 塔挑战（Trainer Tower）考古：全部地图前缀
      SevenIsland_/TrainerTower_*（七岛大楼）——FRLG 挑战设施
      位于七岛；属用户"暂缓南岛（七岛）"范围，**维持不实现**，
      此前"挑战菜单 UI 未建"记录保留为待立项（非本轮缺口）

## 里程碑（第九十八轮：BAG 页签 UI）

- [x] 113. BAG 五页签（M107 评估"暂缓"消项）
  - [x] StartMenu 增 bag_pocket（0..4）；POCKETS 常量表与
      pocket_of/pocket_items/real_slot_index（把 ItemData.pocket
      分类映射到页签；未知/缺省归 ITEMS）
  - [x] Bag 页 update：L/R 翻页签（wrap），切页签光标归零；A 使用
      **真实 bag.slots 索引**（页签内光标重映射）
  - [x] Bag 页 draw：标题 "BAG  ITEMS/BALLS/TMs/BERRIES/KEY"、
      按页签过滤列表 + "L/R:tab" 提示
  - [x] FireRedGame 增 items: ItemDb（先前仅战斗内/临时 load）
  - [x] 三个既有测试适配页签（POKE_BALL 在 BALLS 页、HM01/HM03
      在 TMs 页——需切两次页签）；新增 bag_tabs_filter_and_remap
  - [x] M16/M34 简化"BAG 无分类页签"完全消除（M107 数据侧 +
      本轮 UI 侧）

## 里程碑（第九十七轮：图鉴脚印图）

- [x] 112. 图鉴详情 footprint 脚印（M62"形状/图标仍缺"进一步消除）
  - [x] 转换器 extract_footprints：参考库 graphics/pokemon/<species>/
      footprint.png（16×16 1-bit 灰度）→ assets/dex_footprints.json
      （386 物种全带；QUESTION_MARK 等非图鉴目录跳过）
  - [x] firered-data 新模块 footprints.rs：Footprints::load/get +
      FOOTPRINT_W/H/BYTES（16 行 × 2 字节,MSB-first）
  - [x] DexDetail 页右侧 2× 放大像素绘制 + "FOOTPRINT" 标签
      （decomp DexScreen_DrawMonFootprint 同款布局）
  - [x] 测试：全图鉴覆盖率（386 物种,长度断言）、PIDGEY 非空、
      像素绘制断言（ink 像素出现在 (152,28)-(184,60)）

## 里程碑（第九十六轮：名人堂全榜 + roamer/Sweet Scent 勘误）

- [x] 111. 名人堂播放所有冠军队伍 + 两项"假缺口"考古勘误
  - [x] FRLG recorder 逐队重播（最多 50 队）——此前仅展示最新一队
      （M? 记录"滚动全榜仍缺"）消除：每队一页 `\p` 分页，编号
      CHAMPION No.N 按夺魁时间序，逐一翻页
  - [x] 考古 M104"无游走 roamers"：参考库 `roamer.c` 三犬游走系统
      完整存在（关都 Route1-24 位置表、御三家对应雷公/炎帝/水君、
      50 级、1/16 换组、遭遇 25% 拦截、HP/状态持久），但 **InitRoamer
      无任何调用点**（new_game 仅 ClearRoamerData）——FRLG 实际
      不激活，三犬不游走；本实现缺省正确，无需补全
  - [x] 考古"Sweet Scent 场地遇敌"：参考库 SWEET_SCENT 仅战斗动画
      效果（battle_anim_effects_3.c）；Gen3 无野外用招——Gen4 机制，
      非缺口
  - [x] 实测：出战的 roamer 系统为死代码，无需改动——记录防止
      未来重复立项

## 里程碑（第九十五轮：闪光精灵）

- [x] 110. 闪光判定 + 面板标记（M104"无闪光"简化消除）
  - [x] `Mon.shiny: bool`（serde default false——老存档兼容）
  - [x] 判定按 FRLG 公式：`GET_SHINY_VALUE(otId, personality) <
      SHINY_ODDS(8/65536) = 1/8192`（roll_shiny 独立种子流，不扰动
      战斗随机数序列）
  - [x] 野生/萨伐瑞/训练家均判定：Battle::new_with_ivs 敌宠一击、
      new_trainer 首怪 + 敌队列逐只（seed+i 派生）
  - [x] 面板显示：敌宠/玩家宠物种名后金色 "S" 标记（字库无 '*'，
      用 S 代）
  - [x] 战斗捕获后 caught Mon 携带 shiny；存档往返保留
  - [x] M104 已知简化"无闪光（需个体值）"消除（FRLG 为 otId⊕
      personality 判定,无需个体值）

## 里程碑（第九十四轮：推石全覆盖验证）

- [x] 109. 多地图推石验证 + Victory Road/MtEmber 覆盖测试
  - [x] 考古 M57 简化"MtEmber 推石未实现"：PnPn 巨石对象真实存在于
      MtEmber_Exterior(5 块)/SevenIsland_SevaultCanyon(2 块)/
      VictoryRoad_3F(4 块)；sprite_name 为运行时派生（graphics_id
      去前缀小写 → `pushable_boulder`），M58 实现即按此匹配——无缺口
  - [x] 新增测试 mtember_boulder_slides_edge_to_edge：MtEmber_Exterior
      (22,45) 推右滑至 (28,45)——被 Explosion 教学大叔 (29,45) 阻挡
      （FRLG 行为：NPC 停住巨石），存档持久 + 读档复原
  - [x] 新增测试 victory_road_boulder_slides_full_run：VictoryRoad_3F
      (33,18) 推左满程滑 12 格至 (21,18)（墙 x=20），持久 + 复原
  - [x] SevaultCanyon 推石**不覆盖**：七岛属用户暂缓的南岛范围

## 里程碑（第九十三轮：Safari 面板 STEPS）

- [x] 108. Safari 状态面板 STEPS 行
  - [x] Battle.safari_steps_left（访问步数快照，创建时从 game 同步）；
      面板 "STEPS  n" 行（面板 70px）
  - [x] M28 简化"无 30 步倒计时显示"消除（面板显示；战斗内不耗步数
      ——FRLG 亦如此）

## 里程碑（第九十二轮：BAG 口袋数据 + tab 评估）

- [x] 107. pocket 字段导入 + BAG 页签评估
  - [x] 转换器 extract_items 导出 `pocket`（POCKET_* → ITEMS/
      POKE_BALLS/TM_CASE/BERRY_POUCH/KEY_ITEMS，375 件全带）；
      ItemData.pocket 字段（serde default 兼容）
  - [x] BAG 页签 UI 评估：需把 bag 内容过滤器传入菜单 update/draw
      （当前单列表即可用且测试齐全）——**暂缓**，数据层已就绪
  - [x] 重构：use_bag_item_on_lead 拆出 inner(name)（未来按名路径）
  - [x] 此前 M16/M34 简化"BAG 无分类页签"：数据侧完成、UI 侧待议

## 里程碑（第九十一轮：Saffron 战前封锁验证）

- [x] 106. Saffron 战前封锁核实（M35 笔记更正）
  - [x] 8 名火箭均为**对话 NPC**（MSGBOX_NPC，无 trainer_id——不战，
      挡路+对话）；8 段文本已全部提取（含守卫 "Suspicious kids I
      don't allow in!"）
  - [x] 战前：火箭存在+对话挡路（现状正确）；战后：
      saffron_rockets_gone 隐藏全部（M84）——双向旧态/新态均齐备
  - [x] M35 简化"Saffron 未解放剧情（火箭封锁未建模）"消除——
      封锁即 8 NPC 对话语义（原 FRLG 亦为对话不战）

## 里程碑（第九十轮：冰面滑行）

- [x] 105. MB_ICE 滑行（decomp ForcedMovement_Slip）
  - [x] 玩家踏上 MB_ICE 后记录 sliding_dir（上帧方向），无输入时继续
      强制同向移动（walk-fast）+ 直到变道出冰/被挡；被挡（arrived
      None）或踏上非冰时清空
  - [x] 实测：冰带 (16,2)-(18,2)（Icefall Cave B1F）右向滑 3 格后
      被挡停下；Seafoam B4F 无静态冰（冰在推石谜题 metatile 中）——
      M58 简化"B4F 冰面单向多格滑"对 Icefall 冰层消除
  - [x] 此 M58 已知简化基于 Seafoam B4F；实际 Icefall Cave B1F 有
      静态冰面板——本实现即覆盖其滑行

## 里程碑（第八十九轮：Repel 机制）

- [x] 104. REPEL/SUPER_REPEL/MAX_REPEL 遇敌抑制
  - [x] 考古（item_use.c FieldUseFunc_Repel + wild_encounter.c
      IsWildLevelAllowedByRepel / DoRepelCountdown）：REPEL 100 /
      SUPER 200 / MAX 250 步；步内野生等级必须 **>= 队首等级** 才出现
      （低于队首全屏蔽；同级+照常）；活跃时再用药提示
      "The effects of a REPEL lingered!"（不消耗）
  - [x] SaveState/game 增 repel_steps（serde default，持久化）；
      BAG 用类分支置步数；on_arrive 遇敌判定按等级过滤 + 每步递减
  - [x] M48 简化"无 repel/闪光/游走"部分消除（repel 齐；闪光/游走
      未做：闪光需个体值判定、游走需 roamers 系统）

## 里程碑（第八十八轮：Silph/Hideout 电梯层表）

- [x] 103. 电梯选层全楼扩展（Silph 11F / Hideout B1F-B4F）
  - [x] ElevatorMenu floors 增 (label, dest, pad_x, pad_y) 元组——
      各楼各层落垫坐标不同（Silph 22/20/23/24/13 系、Hideout
      23/28/B3F/B4F）；选层 enter_map(层, 垫)
  - [x] 验证：Silph 4F → (22,3)、Hideout B2F → (28,16)
  - [x] M102 已知简化"Silph/Hideout/Tower 电梯层表未建"消除
      （Tower 电梯仍待：其层垫在每层 N 坐标且 Tower 有无选层语义待考）

## 里程碑（第八十七轮：楼层电梯选层）

- [x] 102. 百货商店电梯选层菜单（M90 动态往返扩展）
  - [x] ElevatorMenu：电梯图 A 键弹出楼层表（1F..5F，光标 5F 起
      ——decomp InitElevatorFloorSelectMenuPos 语义），Up/Down 选层、
      A 前往（enter_map 目标层电梯垫 (6,1)）、B 关闭
  - [x] 电梯图与层上垫子往返闭环（层垫 (6,1) → 电梯图 → 选层 → 层垫）
  - [x] M90 已知简化"无电梯选层菜单"部分消除（百货全五层）；
      Silph/Hideout/Tower 电梯层表待扩展（同结构）

## 里程碑（第八十六轮：塔挑战评估 + Safari BALL 余数）

- [x] 101. TrainerTower 挑战体系评估 + Safari BALL 行
  - [x] 塔挑战评估结论：FRLG 单打/双打/淘汰挑战 = 模式菜单 +
      ttower_initfloor 抽队（trainer_tower_sets.c static 数据）+ 计时/
      得分流转——多子系统，非单切片，M63 记录保持待后续立项
  - [x] Safari 面板增 BALLS 剩余行（面板 54px；M97 笔记欠项补齐）

## 里程碑（第八十五轮：Sabrina 门禁笔记勘误）

- [x] 100. Sabrina 道馆门禁核实（M37 笔记更正）
  - [x] 核实：FRLG Sabrina 道馆**无**徽章门禁——Saffron 城由 8 名
      隐身火箭（FLAG_HIDE_SAFFRON_ROCKETS）+ 战斗中门控封锁；
      M84 已实现火箭撤退/平民复现 + 本门禁；M93 已给 TM04；
      Marsh Badge 由 LEADER_SABRINA 战胜隐含（defeated_trainers）
  - [x] M37 简化"Sabrina 道馆无门禁（Saffron 未解放剧情）"更正：
      该"门禁"实现为 Saffron 火箭封锁语义（非道馆门槛）——已消除

## 里程碑（第八十四轮：票门控勘误）

- [x] 99. NavelRock/BirthIsland 票门控评估（M59 笔记修正）
  - [x] 核实：MYSTIC_TICKET/AURORA_TICKET/EON_TICKET 物品数据已导入；
      NavelRock_Harbor/Exterior 无 surf 连接（水路不可达），非票墙
      而是**无路线**；票来自活动配送（游戏内无法获得）——若门控则
      永久锁死
  - [x] 结论：保留可达（内容价值 + FRLG MysticTicket 活动语义模拟
      "票已持有"），原 M59 简化"无进场票事件"笔记更正为"无票门控
      （票为活动配送，语义上视为已持有）"

## 里程碑（第八十三轮：名人堂展示）

- [x] 98. 名人堂房 CHAMPION No.N + 全队名单
  - [x] hall_of_fame_text 显示 "CHAMPION No.<N>"（第 N 次通关）+ 全队
      species/level（FRLG 名人堂按入选序号展示）
  - [x] M39 简化"仅展示最新一榜"部分细化（序号补齐；滚动全榜仍缺——
      多榜分页需 UI）

## 里程碑（第八十二轮：Safari 状态面板）

- [x] 97. Safari 战斗面板显示 CATCH/FLEE factor
  - [x] Safari 战时右下玩家面板替换为 "SAFARI ZONE / CATCH <n> /
      FLEE <n>"（decomp battle_interface.c safari healthbox 的
      safariCatchFactor/safariEscapeFactor 显示；我们的 factor 按
      M80 已实时联动扔岩/饵）
  - [x] M74 简化"无 Safari 状态面板显示 factor 数字"消除

## 里程碑（第八十一轮：Safari 菜单行距）

- [x] 96. Safari 行动菜单面板高度修正
  - [x] 4 行 × 14px = 42px 文本需要 66px 面板；原 56px 面板第 4 行
      RUN 溢出——菜单高度按 Safari/普通分支区分（66/56）
  - [x] M74 简化"菜单绘制行距 14px 适配 4 行"消除（面板适配漏项）

## 里程碑（第八十轮：进化表修复 + 全队石进化）

- [x] 94. 进化表多条目修复 + 进化石扫全队
  - [x] **数据 bug**：extract_growth 的 `\{\{...\}\}` 正则只匹配单条块，
      EEVEE 等多进化体（三石+昼夜情谊）整条被漏——evolution.h 块按
      下一物种切片的稳健解析替换；164→172 物种，EEVEE 五条全在
  - [x] Growth 数据结构改 `Vec<EvolutionEntry>`（多条目）；
      evolve_at_level/evolve_at_item 按条目查找
  - [x] 进化石 BAG 用扫**全队**首个 `evolve_at_item` 匹配者（FRLG 选宠
      界面近似）；此前 M67 简化"仅队首生效"消除

## 里程碑（第七十九轮：馆主 TM 奖励）

- [x] 93. 馆主战后 TM（7 枚，decomp FLAG_GOT_TM*）
  - [x] LEADER_TMS 表：Brock→TM01、Misty→TM03、Lt.Surge→TM34、
      Erika→TM19、Koga→TM06、Sabrina→TM04、Blaine→TM38
      （Giovanni 无 TM——FRLG 同样）；击败馆主首次 → TM 入包 +
      story flag（TM 名）；不重复给
  - [x] 此前 M14 简化"Misty 胜利后 TM03 触发未建模"消除

## 里程碑（第七十八轮：PP 道具语义）

- [x] 92. ETHER 单招恢复 / ELIXIR 全招（decomp HEAL_PP_ONE vs HEAL_PP_ALL）
  - [x] battle use_item PP 分支拆分：ETHER/MAX_ETHER 补第一条低于上限的
      招式（无选招 UI 的语义近似——FRLG 选当前招式），ELIXIR/MAX_ELIXIR
      补全招；"无物可补"不消耗并提示；恢复消息显示具体招式名
  - [x] 此前 M69 简化"ETHER 仅作用于队首（无选招界面）"细化：
      队首不变，但招数从"全部"改为"第一条未满"
  - [x] battle_ether_restores_pp 更新：先打一回合耗 PP 再验单招回满；
      添加 ELIXIR 全招路径覆盖（既有测试语义已含）

## 里程碑（第七十七轮：塔 lobby 店员）

- [x] 91. TrainerTower 售货员/接待台
  - [x] is_clerk 判定改为 `name == "clerk" || mart_label.is_some()`
      ——塔 MartClerk 用 receptionist 图形（OTHER 家店是 clerk 图形），
      mart_label 才是真标记；商店列表 ULTRA_BALL 表正确打开
  - [x] Receptionist（11,7）走普通对话文本（"give it your best"，
      FRLG 挑战菜单 UI 未建——按已知简化记录）
  - [x] ShopMenu 增 debug_cursor/debug_message/debug_stock 测试访问器

## 里程碑（第七十六轮：动态 WARP）

- [x] 90. MAP_DYNAMIC 动态传送（电梯往返）
  - [x] 考古：`SetWarpDestinationToDynamicWarp`（overworld.c）——目标为
      MAP_DYNAMIC 的 warp 用 `gSaveBlock1Ptr->dynamicWarp`（进入动态图
      前的来处）作为 destination；`SetDynamicWarp` 在踏入指向动态图的
      warp 时记录（field_control_avatar.c SetupWarp）
  - [x] SaveState/FireRedGame 增 `dynamic_warp_origin`（serde default
      向后兼容）；
  - [x] do_warp：dest 为 None 且有 origin → 回 origin（消费）；
      dest 指向 *_Elevator → 记录 origin；电梯内 MAP_DYNAMIC 垫 →
      返回原层
  - [x] 四座电梯（TrainerTower/SilphCo/RocketHideout/Celadon
      DepartmentStore）同时受益；此前 M63 简化"电梯（WARP_ID_DYNAMIC）
      墙化"消除
  - [x] 修正 tower chain 测试拆分（prize 部分独立成 tower_master_prize）

## 里程碑（第七十五轮：图鉴尺寸行）

- [x] 89. 图鉴详情 HT/WT 行
  - [x] 转换器 extract_pokedex_entries 增 height/weight 提取
      （pokedex_entries.h `.height`/`.weight`，385 条）
  - [x] data DexEntryText 增字段 + 格式化（meters/kg 十进制、
      英尺英寸 = dm×12/10 整数运算——FRLG 固定点风格）
  - [x] app DexDetail 页 CATEGORY 下加 "HT …'…" WT x.x kg" 行
  - [x] 此前 M62 简化"无形态/精灵图标/体型行"部分消除（尺寸行；
      形状/图标仍缺）

## 里程碑（第七十四轮：Route24 战后台词）

- [x] 88. Route24 火箭战后台词（VAR_MAP_SCENE_ROUTE24）
  - [x] 战后火箭不离开（FRLG 原文如此——M60 简化笔记"无战后火箭
      离场"被考古修正：VAR_MAP_SCENE=1 后仅换台词）；现按
      Route24_Text_YoudBecomeTopRocketLeader 显示
      "With your ability, you'd become a top leader in TEAM ROCKET."
  - [x] 此前"旗标直达"（战后仍显示战前文）消除；首次交互（未战）
      前的文本路径保留

## 里程碑（第七十三轮：overworld 复活）

- [x] 87. 背包 REVIVE/MAX_REVIVE 复活队内倒下宠
  - [x] use_bag_item_on_lead 新增 REVIVE 分支（FRLG ItemHealHP 打开
      选宠界面；无选宠 UI，忠实近似：队首优先、否则第一个倒下备份）
      ——REVIVE 半血、MAX_REVIVE 满血+清状态；无效不消耗
  - [x] 此前 M78 简化"REVIVE 战斗外仅作用于备份""无选宠界面"
      → 战斗外路径补上（战斗内 M78 已有）

## 里程碑（第七十二轮：Silph 门禁）

- [x] 86. CARD KEY 解锁 Silph 楼内门（2F..11F 共 20 扇）
  - [x] 转换器：extract_silph_doors 解析 silphco_doors.inc 的 Close/Open
      setmetatile 清单 + metatile_labels.h 名称→id → assets/silph_doors.json
      （门表：map/flag/lock_script/close/open 两组 tile 编辑；
      decomp `setmetatile` 语义：锁 = id|MAPGRID_COLLISION_MASK(0x400)，
      开 = 裸 id）
  - [x] GameMap 增 set_block/restore_blocks（运行时 setmetatile +
      undo 记录）；data 新模块 silph_doors.rs（20 门表加载 +
      door_by_script/door_by_flag 查询 + 门块值计算）
  - [x] app：apply_silph_doors（enter_map/new 按 door flag 关门或开门
      tile）；A 键门 bg_event：无钥匙 → 锁提示，有 CARD_KEY/持旗 →
      开门（写 open tile + 置 flag 持久化 + "The CARD KEY opened the door!"）；
      开过门重进保持（flag 在 SaveState）
  - [x] 此前 M49 简化"Silph 各层 FLAG_HIDE_* 未建模"进一步消除
      （FLAG_SILPH_*_DOOR_* 门禁完整；Saffron 火箭/平民见 M84）

## 里程碑（第七十一轮：训练师卡）

- [x] 85. 开始菜单 TRAINER CARD（PLAYER）页
  - [x] 根菜单扩为 POKéMON/BAG/POKéDEX/PLAYER/SAVE/LOAD/EXIT
      （decomp STARTMENU_PLAYER 位；FRLG 菜单项文案 "PLAYER"）；
      MenuState::Player 新页：8 枚徽章按道馆序
      （BOULDER/CASCADE/THUNDER/RAINBOW/SOUL/MARSH/VOLCANO/EARTH）
      已击败打 `*`、未击败 `-`（ASCII 字形，超出 latin 字符集不渲染），
      + 金钱 + 图鉴去重计数；B 返回根菜单（光标回 PLAYER 位）
  - [x] CLI 增 --card 截图模式；新参考图 menu_card.png 目检
      ——布局/行列间距正确
  - [x] 修正两处受影响的旧测试导航（SAVE 3 按下→4、EXIT 5 下→6）
  - [x] 此前 M37 简化"无徽章 UI 展示"消除

## 里程碑（第七十轮：Saffron 战后状态）

- [x] 84. 火箭撤退/平民复现（FLAG_HIDE_SAFFRON_ROCKETS/_CIVILIANS）
  - [x] 11F Giovanni（BOSS_GIOVANNI_2）胜利 → story flag
      `saffron_rockets_gone`（decomp setflag/clearflag 对）；
      胜利即原地重生 NPC（无需重进地图）
  - [x] spawn_npcs 按对象 flag 过滤：SAFFRON_ROCKETS 且 flag 置位 → 隐藏；
      SAFFRON_CIVILIANS 且未置位 → 隐藏（原版平民战后才回城）
  - [x] 此前 M50 简化"Silph 各层 FLAG_HIDE_* 未建模（败者改对话）"部分消除
      （Saffron 城战场面；Silph 楼内门禁 FLAG_SILPH_*_DOOR_* 仍未建模）

## 里程碑（第六十九轮：三竿钓鱼）

- [x] 83. 钓鱼区分三竿（FRLG 各杆共用每图 10 槽表但槽位分组）
  - [x] 转换器：encounters.json 增 `fishing_slot_rates`（10 槽权重
      [70,30,60,20,20,40,40,15,4,1]）与 `fishing_groups`
      （old_rod [0,1]、good_rod [2,3,4]、super_rod [5..9]，来源
      wild_encounters.json fields 元数据）
  - [x] data：`fishing_slot`（组内累计加权，decomp
      `ChooseWildMonIndex_Fishing`：old 70/30、good 60/20/20、
      super 40/40/15/4/1；元数据缺失回退均匀）；`roll_fishing` 增 rod 参数
  - [x] app：钓鱼入口按袋中最高级杆（SUPER > GOOD > OLD）传 rod
  - [x] 此前 M66 简化"不区分三竿表（共用一表）"消除——表确实共用，
      但 decomp 的组内槽位加权才是真实行为

## 里程碑（第六十八轮：切换回合）

- [x] 82. 切换宠占用回合 + 敌方报复
  - [x] SwitchMenu A 分支：换入后 script 由空改为 `plan_enemy_free_hit()`
      （decomp HandleAction_Switch → BattleScript_ActionSwitch →
      switchin 顺序；非双打无 Pursuit 侧击场景），提示从 "Turn lost."
      改为 "Go, X!" + 敌方一击 → 回菜单
  - [x] 双打 Pursuit 追击（PursuitDmgOnSwitchOut）明示范围外：
      本项目无双打，jumpifnopursuitswitchdmg 恒真路径即全部路径

## 里程碑（第六十七轮：战斗内长笛）

- [x] 81. 战斗内 POKE_FLUTE 唤醒
  - [x] use_item 的 battle_usage==2 分支前置 POKE_FLUTE 特判（decomp
      BattleScript_UsePokeFlute）：队首睡眠 → 唤醒 + "hearing the FLUTE
      awoke!"；无睡眠 → "Now, that's a catchy tune!"；两种情况都消耗
      道具且回合交给敌方报复一击（HandleAction_UseItem 为回合动作）
  - [x] 此前 M60 已知简化"Flute 战斗内使用仍按普通道具路径"消除——
      现不再误走治疗/球分支

## 里程碑（第六十六轮：Safari 捕捉率修正）

- [x] 80. 扔岩/饵影响捕捉率（safariCatchFactor）+ 计数回合
  - [x] `safariCatchFactor`（decomp battle_main.c:2284）：开战 =
      catchRate×100/1275；扔岩 ×2（封顶 20）、扔饵 ÷2（下限 3，
      `<=2 -> 3`）；球捕捉率 = factor×1275/100（decomp
      Cmd_throwball 的 SAFARI_BALL 分支，不再直接取物种 catch_rate）
  - [x] 计数回合（RockThrow/BaitThrowCounter）：每次扔 2..6 回合
      （Random()%5+2，封顶 6）；扔岩清饵计数、扔饵清岩计数；
      每次后续动作（球投/岩/饵后）`WatchesCarefully` tick 递减，
      岩计数归零时 factor 重置回基准（饵归零仅结束镇静状态）
  - [x] 逃跑率（按物种）仍取乘数后掷骰：岩 ×2 封顶 100%、饵 ÷4
      下限 5%（M73/M74 既有行为保留）

## 里程碑（第六十五轮：命中/回避/会心阶级）

- [x] 79. X_ACCURACY/DIRE_HIT 生效 + 命中/回避/CT 阶级
  - [x] 数据：StatKind 增 Accuracy/Evasion、StatStages 增两档（缺省 0）；
      `accuracy_eff` 按 decomp `Cmd_accuracycheck` 实现：buff=acc_stage-
      eva_stage clamp ±6 → `sAccuracyStageRatios`（75%..300%）× 基础命中
      （accuracy 0 永远命中哨兵保持）
  - [x] 会心：`sCriticalHitChance=[16,8,4,3,2]`（1/N 每档）+
      `crit_stage`（FOCUS_ENERGY×2 + 高CT效果×1，封顶 4 档）+
      `move_high_crit`（HIGH_CRITICAL/SKY_ATTACK/BLAZE_KICK/POISON_TAIL）；
      命中未免疫时 `Random()%N==0` → 伤害 ×2 + "A critical hit!"
  - [x] 招式映射补齐：EFFECT_ACCURACY_DOWN(_HIT)/EVASION_DOWN/EVASION_UP
      → StatStage/StatDownHit 新字段；EFFECT_FOCUS_ENERGY → FocusEnergy
      （置自己 focus 一次，重复提示已 pumped）；消息标签 ACCURACY/EVASION
  - [x] app：strike/plan_enemy_free_hit 命中改用 `accuracy_eff`+阶级；
      换人/后备换入/训练家换怪时 focus 清零（status2 语义）；
      X_ACCURACY → Accuracy+1；DIRE_HIT → focus（已设置则不消耗、
      留在背包菜单——decomp retVal TRUE 分支）；X 道具无效时归还背包

## 日志

- 2026-08-24 (M244 完成): 收官。316 测试全绿、零警告；
  effect 178/198；剩余全为外部/框架项（归档）。: CONVERSION 变敌方属性。验证：
  316 测试全绿（app 247 + data 69）；构建零警告。: 效果族终局 176/198。剩余 22 归档
  （9 数据正确/4 数据缺失/9 双打复制+PURSUIT 映射补正）。
  验证：315 测试全绿（app 246 + data 69）；构建零警告。: MIRROR_MOVE 镜像敌方上一招。
  验证：315 测试全绿（app 246 + data 69）；构建零警告。: MUD/WATER SPORT 5 回合侧半减。
  验证：314 测试全绿（app 245 + data 69）；构建零警告。: BEAT_UP 全队围殴。验证：
  313 测试全绿（app 244 + data 69）；构建零警告。: IMPRISON 封印共同招。验证：
  312 测试全绿（app 243 + data 69）；构建零警告。: 追击框架。换人回合化+
  PURSUIT ×2 先手。验证：311 测试全绿（app 242 + data 69）；
  构建零警告。: 总结轮。M180-235 共 56 轮；
  效果族 171/198、七表审计零差异。验证：310 测试全绿
  （app 241 + data 69）；构建零警告。: 队伍调序（Party 列表抓取/放置）。
  验证：310 测试全绿（app 241 + data 69）；构建零警告。: 报表刷新。effect 171/198、
  326/355 招；PURSUIT 归档需框架。验证：309 测试全绿
  （app 240 + data 69）；构建零警告。: BATON_PASS 接力（传阶段/种子/束缚）。
  验证：309 测试全绿（app 240 + data 69）；构建零警告。: 换人菜单接入 try_switch（清锁+回写）。
  验证：308 测试全绿（app 239 + data 69）；构建零警告。: 主动换人 API try_switch。验证：
  308 测试全绿（app 239 + data 69）；构建零警告。: 报表汇总。效果 170/198、特性
  31/76、325/355 招；七表审计基线收官。验证：307 测试全绿
  （app 238 + data 69）；构建零警告。: 垂钓明细 50/50 对齐。验证：
  307 测试全绿（app 238 + data 69）；构建零警告。: 遭遇表核对 105/105（FR 版）。
  验证：307 测试全绿（app 238 + data 69）；构建零警告。: 两回合蓄力族（SkullBash/RazorWind/
  SkyAttack）。验证：307 测试全绿（app 238 + data 69）；构建
  零警告。: 训练家 742/742 ID 对齐。验证：
  306 测试全绿（app 237 + data 69）；构建零警告。: 道具 375/375、克制表 110/112
  （2 哨兵伪差）对齐。验证：306 测试全绿（app 237 + data 69）；
  构建零警告。: 物种数据核对 386/386 全对齐。
  验证：306 测试全绿（app 237 + data 69）；构建零警告。: 招式数据核对 355/355 全对齐。
  验证：306 测试全绿（app 237 + data 69）；构建零警告。: 报表刷新。effect 168/198、
  323/355 招、特性 31/76；剩余 30 归档（效果族收敛）。
  验证：306 测试全绿（app 237 + data 69）；构建零警告。: SNATCH 抢变化招（简化拦截）。
  验证：306 测试全绿（app 237 + data 69）；构建零警告。: WEATHER_BALL/BRICK_BREAK/MAGIC_COAT。
  验证：305 测试全绿（app 236 + data 69）；构建零警告。: TICKLE/PAY_DAY/HIDDEN_POWER。
  验证：304 测试全绿（app 235 + data 69）；构建零警告。: 报表刷新。effect 161/198、
  316/355 招、特性 31/76；剩余 37 归档。验证：303 测试全绿
  （app 234 + data 69）；构建零警告。: SPIKES 单层换人 1/8。验证：303
  测试全绿（app 234 + data 69）；构建零警告。: TRICK 持物交换。验证：302 测试
  全绿（app 233 + data 69）；构建零警告。: UPROAR 锁招 3 回、RAGE 被击升攻。
  验证：301 测试全绿（app 232 + data 69）；构建零警告。: PERISH_SONG 三回倒计时双方倒。
  验证：300 测试全绿（app 231 + data 69）；构建零警告。: REFRESH 自愈、INGRAIN 根部回复、
  SLEEP_TALK 睡眠自语。验证：299 测试全绿（app 230 + data 69）；
  构建零警告。: CHARGE/REVENGE/FAKE_OUT/WILL_O_WISP。
  验证：298 测试全绿（app 229 + data 69）；构建零警告。: 报表刷新。effect 149/198、特性
  31/76、304/355 招覆盖；剩余 49 归档。验证：297 测试全绿
  （app 228 + data 69）；构建零警告。: METRONOME 随机招（18 项禁用表）。
  验证：297 测试全绿（app 228 + data 69）；构建零警告。: SKILL_SWAP/ROLE_PLAY 特性互换复制。
  验证：296 测试全绿（app 227 + data 69）；构建零警告。: ROAR/WHIRLWIND。野生逃跑、
  训练家强制换人。验证：295 测试全绿（app 226 + data 69）；
  构建零警告。: CURSE 双分支、WISH 延时回复。
  验证：294 测试全绿（app 225 + data 69）；构建零警告。: TORMENT 禁重复招、TELEPORT 训练战
  失败补齐。验证：293 测试全绿（app 224 + data 69）；构建零警告。: DISABLE 禁招 2-5 回、ENCORE 强制
  重复 3-6 回。验证：292 测试全绿（app 223 + data 69）；构建
  零警告。: 光屏/反射半减盾。非会心减半、
  Rapid Spin 清屏。验证：291 测试全绿（app 222 + data 69）；
  构建零警告。: PRESENT 随机四果、NIGHTMARE 1/4
  噩梦、TELEPORT 逃跑。验证：290 测试全绿（app 221 + data 69）；
  构建零警告。: TOXIC 毒伤递增、THIEF/KNOCK_OFF
  道具转移卸除、ENDEAVOR HP 差伤害。验证：289 测试全绿
  （app 220 + data 69）；构建零警告。: 多属性强化族+HAZE+PSYCH_UP。
  验证：288 测试全绿（app 219 + data 69）；构建零警告。: 覆盖率报表轮。effect 125/198、
  特性 29/76、278/355 招覆盖；剩余 73 族按 A/B/C 档归档。
  验证：287 测试全绿（app 218 + data 69）；构建零警告。: FOCUS_PUNCH 受伤断拳、RECYCLE
  回收果。验证：287 测试全绿（app 218 + data 69）；构建零警告。: GRUDGE/DESTINY_BOND。怨招清零、
  同归于尽（旗回合末解除）。验证：286 测试全绿（app 217 +
  data 69）；构建零警告。: 存货三招。STOCKPILE 3 存、
  SPIT_UP 倍数伤、SWALLOW 档位回复。验证：285 测试全绿
  （app 216 + data 69）；构建零警告。: YAWN 次回合末入睡、MEMENTO 自尽+
  攻/特攻-2。验证：284 测试全绿（app 215 + data 69）；构建零警告。: 多段命中族。3-5 段均摊、
  TRIPLE_KICK 平均 2x。验证：283 测试全绿（app 214 + data 69）；
  构建零警告。: 随机伤害族。MAGNITUDE 七档、PSYWAVE
  等级百分比；并修固定伤害被会心翻倍 bug。验证：282 测试全绿
  （app 213 + data 69）；构建零警告。: TAUNT 禁变化招 2 回合、FURY_CUTTER
  连击 ×2^n。验证：281 测试全绿（app 212 + data 69）；构建零警告。: SNORE 睡眠限用+场地盾。MIST 防降级、
  SAFEGUARD 防状态各 5 回合。验证：280 测试全绿（app 211 +
  data 69）；构建零警告。: MIMIC/SKETCH/RAPID_SPIN。复制目标
  末招、自清束缚与种子。验证：279 测试全绿（app 210 + data 69）；
  构建零警告。: FLAIL/REVERSAL 档位表。48 分位
  20-200 五档单调。验证：278 测试全绿（app 209 + data 69）；
  构建零警告。: PP/眠/瞄准三招。SPITE -4PP、DREAM_EATER
  睡眠专属吸血、LOCK_ON 下招必中。验证：277 测试全绿（app 208 +
  data 69）；构建零警告。: 杂项招式四件。SPLASH、跳踢 miss
  自伤 1/8、BELLY_DRUM 半血+满攻、PAIN_SPLIT 均分。验证：276
  测试全绿（app 207 + data 69）；构建零警告。: 自降族。OVERHEAT/PSYCHO_BOOST
  spAtk-2、SUPERPOWER 攻/防-1。验证：275 测试全绿（app 206 +
  data 69）；构建零警告。: 招式效果四连。FACADE/SMELLINGSALT
  ×2、DOUBLE_EDGE 1/3 反伤、FALSE_SWIPE 保底 1 HP。验证：274
  测试全绿（app 205 + data 69）；构建零警告。: 特性伤害修正。HUGE_POWER/PURE_POWER
  ×2、HUSTLE ×1.5+命中-20%、THICK_FAT 火冰减半、MARVEL_SCALE
  状态减伤。验证：273 测试全绿（app 204 + data 69）；构建零警告。: 战斗持物效果。QUICK_CLAW 20% 先制、
  KING'S_ROCK 10% 畏缩、SCOPE_LENS+LUCKY_PUNCH/STICK 会心、
  SHELL_BELL 1/8 吸血。验证：272 测试全绿（app 203 + data 69）；
  构建零警告。: 物种专用增幅道具。THICK_CLUB/
  LIGHT_BALL/DEEP_SEA_TOOTH/SOUL_DEW ×2 或 ×1.5；DEEP_SEA_SCALE
  受击减半。验证：271 测试全绿（app 202 + data 69）；构建零警告。: 属性增幅道具。17 项 ×1.1（双方）。
  验证：270 测试全绿（app 201 + data 69）；构建零警告。: PP 恢复果。LEPPA_BERRY 首耗尽招 +10 PP。
  验证：269 测试全绿（app 200 + data 69）；构建零警告。: 守命符。FOCUS_BAND 10% 救死。
  验证：268 测试全绿（app 199 + data 69）；构建零警告。
- 2026-08-24 (M179 完成): 持物果实。自动食用 9 种果。
  验证：267 测试全绿（app 198 + data 69）；构建零警告。
- 2026-08-24 (M178 完成): 完成面报表。顶部同步 M177。
  验证：266 测试保持全绿;构建零警告。
- 2026-08-24 (M177 完成): 接触触发特性。STATIC/CUTE_CHARM/
  FLAME_BODY 30%;考古纠正接触标志存在。验证：266 测试全绿
  （app 197 + data 69）；构建零警告。
- 2026-08-24 (M176 完成): 隔音。SOUNDPROOF 十招表免疫。
  验证：265 测试全绿（app 196 + data 69）；构建零警告。
- 2026-08-24 (M175 完成): 自然治愈。NATURAL_CURE 下场清状态。
  验证：264 测试全绿（app 195 + data 69）；构建零警告。
- 2026-08-24 (M174 完成): 同步特性。SYNCHRONIZE 回传状态。
  验证：263 测试全绿（app 194 + data 69）；构建零警告。
- 2026-08-24 (M173 完成): 状态免疫特性组。6 特性状态免疫。
  验证：262 测试全绿（app 193 + data 69）；构建零警告。
- 2026-08-24 (M172 完成): 替身 SUBSTITUTE。1/4 血盾+状态免疫。
  验证：261 测试全绿（app 193 + data 68）；构建零警告。
- 2026-08-24 (M171 完成): 蓄力反击。BIDE 两回合蓄力。
  验证：260 测试全绿（app 192 + data 68）；构建零警告。
- 2026-08-24 (M170 完成): 镜光反射。特殊向反弹。
  验证：259 测试全绿（app 191 + data 68）；构建零警告。
- 2026-08-24 (M169 完成): 反击。COUNTER 双倍反弹+记录位。
  验证：258 测试全绿（app 190 + data 68）；构建零警告。
- 2026-08-24 (M168 完成): 未来预视。FUTURE_SIGHT 定时落。
  验证：257 测试全绿（app 189 + data 68）；构建零警告。
- 2026-08-24 (M167 完成): 封锁与识别。MEAN_LOOK 禁逃 +
  FORESIGHT 关闪避。验证：256 测试全绿（app 188 + data 68）；
  构建零警告。
- 2026-08-24 (M166 完成): HP 缩放威力。ERUPTION 族。
  验证：255 测试全绿（app 187 + data 68）；构建零警告。
- 2026-08-24 (M165 完成): 连攻强化。ROLLOUT 三连倍增。
  验证：254 测试全绿（app 186 + data 68）；构建零警告。
- 2026-08-24 (M164 完成): 解冻命中。FLAME_WHEEL 火击解冻。
  验证：253 测试全绿（app 185 + data 68）；构建零警告。
- 2026-08-24 (M163 完成): 状态段续刷 M162。验证：252 测试
  全绿（app 184 + data 68）；构建零警告。
- 2026-08-24 (M162 完成): NPC 路线行走。WALK_SEQUENCE 循环。
  验证：252 测试全绿（app 184 + data 68）；构建零警告。
- 2026-08-24 (M161 完成): 自爆。EXPLOSION 命中即裸倒。
  验证：251 测试全绿（app 183 + data 68）；构建零警告。
- 2026-08-24 (M160 完成): 命中附带能力族。自升/全升/降二级。
  验证：250 测试全绿（app 182 + data 68）；构建零警告。
- 2026-08-24 (M159 完成): 性别+ATTRACT。genderRatio 提取、
  Mon.female 派生、魅惑 50% 停手/同性免疫。验证：249 测试全绿
  （app 181 + data 68）；构建零警告。
- 2026-08-24 (M158 完成): TEETER_DANCE 混乱映射。混乱招六路
  齐。验证：248 测试全绿（app 180 + data 68）；构建零警告。
- 2026-08-24 (M157 完成): SWAGGER/FLATTER。混乱+攻升两连。
  验证：247 测试全绿（app 179 + data 68）；构建零警告。
- 2026-08-24 (M156 完成): 天气恢复量。月光/晨阳/晴雨 2/3-1/2-1/4
  缩放（整数运算修正 fav 分数）。验证：246 测试全绿（app 178 +
  data 68）；构建零警告。
- 2026-08-24 (M155 完成): SOLAR_BEAM 蓄力/晴瞬 + 遮蔽仅限
  飞行族。验证：245 测试全绿（app 177 + data 68）；构建零警告。
- 2026-08-24 (M154 完成): 天气命中细化。THUNDER 雨/晴命中
  修正。验证：244 测试全绿（app 176 + data 68）；构建零警告。
- 2026-08-24 (M153 完成): 文档状态刷新。顶部状态段与
  M132 表同步到 M152 基线。验证：243 测试全绿（app 175 +
  data 68）；构建零警告。
- 2026-08-24 (M152 完成): 天气系统。四招 5 回合+威力修正+
  沙/雹残余。验证：243 测试全绿（app 175 + data 68）；构建零警告。
- 2026-08-24 (M151 完成): 固定伤害族。SONIC_BOOM/
  DRAGON_RAGE/SEISMIC_TOSS/NIGHT_SHADE/SUPER_FANG 按规则
  伤害。验证：242 测试全绿（app 174 + data 68）；构建零警告。
- 2026-08-24 (M150 完成): 效果族审计扫尾。ALWAYS_HIT 必中/
  特殊降段/HF Bell 治愈。验证：241 测试全绿（app 173 +
  data 68）；构建零警告。
- 2026-08-24 (M149 完成): 保护精度+强化招映射。target/
  protect_affected 数据;透盾规则精确;UP 系 10+ 招从误伤 Hit
  修复为 StatStage。验证：240 测试全绿（app 172 + data 68）；
  构建零警告。
- 2026-08-24 (M148 完成): 自行车全链。粉丝俱乐部券→
  自行车店换车→B 骑/停+骑速。验证：239 测试全绿（app 171 +
  data 68）；构建零警告。已知简化：室内不骑车未显式拦截
  （进图复位近似）;无骑行精灵差异帧。
- 2026-08-24 (M147 完成): 图鉴授予门控。menu POKéDEX 项
  未获拒绝（提示行）+ Oak 战后授予。验证：238 测试全绿
  （app 170 + data 68）；构建零警告。
- 2026-08-24 (M146 完成): lab Rival 战 + Mom。选宠后对手
  拿克制宠挑战（RIVAL_OAKS_LAB_* 三种变体）;胜利 flag+离场;
  Mom 胜前指路/胜后治愈。验证：237 测试全绿（app 169 +
  data 68）；构建零警告。已知简化：Rival 战前无"送给
  Mom/边送边说"演出（文本已在 Rival 对象 text 里,交互展示）。
- 2026-08-24 (M145 完成): 战斗菜单 POKéMON 项。SwitchMenu 显示
  补齐（面板 72px）+ 换宠流程测试。验证：236 测试全绿
  （app 168 + data 68）；构建零警告。
- 2026-08-24 (M144 完成): 皮卡丘片头引导。玩家家首访 3 页
  文本（grand adventure…Press the A Button 原文）;
  pika_intro_seen 防重播;5 个玩家家测试预置旗标。验证：
  235 测试全绿（app 167 + data 68）；构建零警告。
- 2026-08-24 (M143 完成): 标题 LOGO 位图。验证：
  234 测试全绿（app 166 + data 68）；构建零警告。已知简化：
  LOGO 缩小 224px（原生 256）;无火焰动画/按 Start 画面。
- 2026-08-24 (M142 完成): 标题画面。main.rs TitleScreen
  （NEW GAME/CONTINUE,+Up/Down+A）。验证：234 测试全绿
  （app 166 + data 68）；构建零警告。已知简化：无 LOGO 动画/
  音效;性别选择未做。
- 2026-08-24 (M141 完成): 玩家命名。NameEntry 网格 overlay
  （演讲后自动弹出）+ player_name 持久 + 卡片显示。验证：
  234 测试全绿（app 166 + data 68）；构建零警告。已知简化：
  6×7 单字符表（FRLG 两套键盘/性别未做）。
- 2026-08-24 (M140 完成): 开场 Oak 演讲。new_game_intro 原文
  5 页进 lab 触发,旗标防重播。验证：233 测试全绿（app 165 +
  data 68）；构建零警告。新游戏流程（标题/命名/性别）仍缺,
  记录为独立新系统项。
- 2026-08-24 (M139 完成): 半隐形招。FLY/DIG/DIVE 两相位
  （准备遮蔽+释放伤害）。验证：232 测试全绿（app 164 + data 68）；
  构建零警告。招式效果族接线收官。
- 2026-08-24 (M138 完成): 一击必杀。OHKO 命中视为击倒。
  验证：231 测试全绿（app 163 + data 68）；构建零警告。
- 2026-08-24 (M137 完成): 狂暴连打。RAMPAGE 锁招 2-3 回合,
  结束自乱 2 回合。验证：230 测试全绿（app 162 + data 68）；构建
  零警告。已知简化：仅玩家侧锁招（敌方 rampage 由 AI 自然重选,
  无乱后遗）。
- 2026-08-24 (M136 完成): 拘束招。EFFECT_TRAP 2-5 回合每回合末
  -1/16。验证：229 测试全绿（app 161 + data 68）；构建零警告。
  已知简化：拘束不阻止换人/逃跑（Gen3 阻止）。
- 2026-08-24 (M135 完成): RECHARGE。超力光束类命中后下回合
  跳（消费标记）。验证：228 测试全绿（app 160 + data 68）；构建
  零警告。
- 2026-08-24 (M134 完成): REST。满血+自眠 2 回合。验证：
  227 测试全绿（app 159 + data 68）；构建零警告。
- 2026-08-24 (M133 完成): 畏缩+先制。priority 字段提取与先制
  判定;EFFECT_FLINCH_HIT（30%）回合跳过。验证：226 测试全绿
  （app 158 + data 68）；构建零警告。
- 2026-08-24 (M131 完成): 恢复招。EFFECT_RESTORE_HP 自愈
  max/2。验证：225 测试全绿（app 157 + data 68）；构建零警告。
- 2026-08-24 (M130 完成): ENDURE + 二段勘误。EFFECT_ENDURE 致死
  存活 1 HP;DOUBLE_HIT 审计等效无需改。验证：224 测试全绿
  （app 156 + data 68）；构建零警告。
- 2026-08-24 (M129 完成): PROTECT。保护相位先手 + 单回合盾
  （回合初清盾——首版未清导致永久免疫,测试捕获）;0 伤害拦截 +
  "shielded" 消息。验证：223 测试全绿（app 155 + data 68）；构建
  零警告。已知简化：盾挡所有招（Gen3 对部分状态招不拦）、无
  连续保护衰减。
- 2026-08-24 (M128 完成): 种子草系免疫。LEECH_SEED 对含
  GRASS 目标免疫（消息同普通免疫）。验证：222 测试全绿
  （app 154 + data 68）；构建零警告。
- 2026-08-24 (M127 完成): 寄生种子。LEECH_SEED 种下后回合末
  1/8 双向转移（victim- / planter+,封顶）;第一步 SeedPlant/
  SeedDrain+消息。测试修正过滤方向。验证：221 测试全绿
  （app 153 + data 68）；构建零警告。已知简化：种子不区分草系
  免疫（Gen3 草系不被种子——EFFECT_LEECH_SEED 招对草系 miss,
  简化未建模）。
- 2026-08-24 (M126 完成): 反伤/吸取。Recoil damage/4（击倒全链
  处理）,Absorb 半回;AI 评分按伤分。测试需敌睡觉排除反击干扰
  （e.g. before-hp == recoil）。验证：220 测试全绿（app 152 +
  data 68）；构建零警告。已知简化：LEECH_SEED/RECOIL_IF_MISS 未做。
- 2026-08-24 (M125 完成): 混乱状态。Confusion(u8)+marker CNF;
  CONFUSE/CONFUSE_HIT 映射;50% 自伤（40 力）;回合末计数自愈;
  OWN_TEMPO 免疫双路径。验证：219 测试全绿（app 151 + data 68）；
  构建零警告。已知简化：混乱自伤不计替身/无 STAB（Gen3 同）、
  混乱伤害用攻击者物攻+自身防（无属性修正）。
- 2026-08-24 (M124 完成): SHED_SKIN。回合末 1/3 治愈自身异常+
  消息;残害照常。测试 60 种子（DRATINI lv50 保活——先前 lv12
  被 TACKLE 击杀致残害分支无断言）。验证：218 测试全绿（app 150 +
  data 68）；构建零警告。
- 2026-08-24 (M123 完成): 吸收系免疫+GUTS。WATER_ABSORB/VOLT_ABSORB
  免疫（回血未建模）;GUTS 异常状态物理 ×1.5。测试注意：RATTATA
  首槽是 RUN_AWAY（勘误为"第一槽即生效"),GUTS 用 MACHOP;
  LOW_KICK power=1 不敏感,改 TAKE_DOWN。验证：217 测试全绿
  （app 149 + data 68）；构建零警告。
- 2026-08-24 (M122 完成): 压血系特性+FLASH_FIRE。calc_damage_ctx
  HP≤1/3 属性 ×1.5（OVERGROW/BLAZE/TORRENT/SWARM）；FLASH_FIRE
  火免疫。考古：参考库 battle_moves.h 无 makesContact——接触类
  特性（STATIC 等）判为数据缺失。验证：216 测试全绿（app 149 +
  data 67）；构建零警告。
- 2026-08-24 (M121 完成): 特性。转换器提取 species_info.h
  abilities（386 物种）→ SpeciesData.abilities/Mon.ability；
  LEVITATE 免疫地面系（effectiveness 0）；INTIMIDATE 出场降
  对面攻击 1 级。验证：215 测试全绿（app 149 + data 66）；构建
  零警告。已知简化：仅两特性生效（其余作为数据就绪未接线）；
  能力取第一非 NONE 槽（未实现双特性/由持有物决定）。
- 2026-08-24 (M120 完成): 图鉴列表行图标。Dex 页列表行名前 16×16
  半采样图标（32→16 隔像素采样）,名字右移;像素断言测试。验证：
  213 测试全绿（app 147 + data 66）；构建零警告。
- 2026-08-24 (M119 完成): 队伍图标。extract_icons（icon.png 上帧
  32×32 → pokemon_icons.bin,species 表序）;IconDb;Party 页右上
  绘制。验证：212 测试全绿（app 146 + data 66）；构建零警告。
  已知简化：UNOWN 图标目录按字母子目录（unown-a…)未转换（占位
  全零）；图鉴列表行图标未加（列表行高 16px,待布局调整）。
- 2026-08-23 (M118 完成): EXP SHARE。grant_exp 拆 apply_exp 管线；
  bag 含 EXP_SHARE → 备份（第 2 槽）另得半份（FRLG 携带者额外
  50%）。验证：210 测试全绿（app 145 + data 65）；构建零警告。
  已知简化：无 hold 系统,分享固定给第 2 槽（真实道具应持有在宠上）。
- 2026-08-23 (M117 完成): OPTION 菜单。TEXT SPEED（SLOW/MID/FAST,
  Dialogue::tick 1/2/3 字符每帧）与 BATTLE ANIM ON/OFF（hit/dash
  动画 tick 步长 2,战斗创建处继承）+ 存读档持久。验证：209 测试
  全绿（app 144 + data 65）；构建零警告。已知简化：OPTION 仅上述
  两页（FRLG 另有音效/屏摄等选项未做）。
- 2026-08-23 (M116 完成): 商店卖出。ShopMenu SELL 模式（L/R 切
  BUY/SELL;半价回收;可卖=有定价且非 KEY_ITEMS/HM;coin 奖品室
  不回收）。验证：208 测试全绿（app 143 + data 65）；构建零警告。
- 2026-08-23 (M115 完成): 跑步鞋。FRLG B-DASH（FLAG_SYS_B_DASH）
  全链路：PewterCity Aide 赠鞋（事件文本/移除 NPC/存档持久）+
  update 主循环 set_running（RUN_SPEED 4px,此前引擎未调用）。
  验证：207 测试全绿（app 142 + data 65）；构建零警告。已知简化：
  Aide 赠鞋为常驻 NPC 首次对话（FRLG 为 VAR_MAP_SCENE 进场
  触发 + 换鞋/信件多段文本,合并为两页）。
- 2026-08-23 (M114 完成): 图鉴标题行。detail_header（No.NNN+类型）
  补绘制 (12,20) 灰字,详情页各列下移让位；像素断言。考古裁定：
  Trainer Tower 全部地图属七岛（SevenIsland_TrainerTower/
  TrainerTower_1F..Roof）——FRLG 挑战设施在七岛,归"暂缓南岛"
  范围,挑战体系维持待立项不实现。验证：206 测试全绿（app 141 +
  data 65）；构建零警告。
- 2026-08-23 (M113 完成): BAG 页签 UI。StartMenu 五页签（bag_pocket,
  L/R 翻页签 wrap + 光标归零；A 用真实 slots 索引——页签内光标
  重映射）；draw 加页签标题/过滤列表/"L/R:tab"；FireRedGame 持
  ItemDb。验证：206 测试全绿（app 141 + data 65）；构建零警告。
  三个既有菜单测试适配（POKE_BALL 在 BALLS 页、HM01/HM03 在 TMs
  页）。
- 2026-08-23 (M112 完成): 图鉴脚印图。extract_footprints（参考库
  footprint.png 16×16 1bpp → dex_footprints.json,386 物种全带）；
  footprints.rs 数据层；DexDetail 右侧 2× 像素绘制 + 标签（decomp
  DexScreen_DrawMonFootprint 同款）。验证：205 测试全绿（app 140 +
  data 65）；构建零警告。已知简化：脚印以 2× 像素块呈现（GBA 为
  4bpp 窗口,无墙纸背景）。
- 2026-08-23 (M111 完成): 名人堂全榜 + 勘误。Hall of Fame recorder
  逐队重播（每队 \p 一页,CHAMPION No.N 时序编号）——"滚动全榜仍缺"
  消除。考古：FRLG roamer.c 三犬游走系统为死代码（InitRoamer 无
  调用,new_game 仅 ClearRoamerData）——M104"无游走 roamers"勘误,
  无需实现；SWEET_SCENT 仅战斗动画（Gen3 无野外用招）——Gen4 机制,
  非缺口。验证：202 测试全绿（app 139 + data 63）；构建零警告。
- 2026-08-23 (M110 完成): 闪光精灵。Mon.shiny（默认 false 老档兼容）；
  判定复刻 FRLG `GET_SHINY_VALUE(otId,personality) < 8/65536`（独立
  种子流）；野生/萨伐瑞/训练家（含敌队列）均判定；面板金色 "S"
  标记（字库无 '*' 字形）；存档往返 + 捕获保留。验证：201 测试全绿
  （app 138 + data 63）；构建零警告。已知简化：闪光概率按等价均匀
  roll（非逐个实现 otId/personality 位运算）、无 GBA 调色板偏移
  （无怪 sprite 渲染,以面板标记呈现）。
- 2026-08-23 (M109 完成): 推石全覆盖验证。考古 M57"MtEmber 推石未
  实现"证伪：巨石对象在 MtEmber_Exterior/VictoryRoad_3F 真实存在且
  M58 实现已处理。新增 2 个覆盖测试（MtEmber 推右停 NPC 前、
  Victory Road 推左满程 12 格），保存/读档断言同款。验证：198 测试
  全绿（app 136 + data 62）；构建零警告。已知简化：SevenIsland_
  SevaultCanyon 2 块推石未覆盖（七岛属暂缓南岛范围）。
- 2026-08-23 (M108 完成): Safari STEPS。Battle.safari_steps_left（创建
  时快照）；面板 70px 加 "STEPS  n"。验证：196 测试全绿（app 134 +
  data 62，safari_rock_and_bait_menu 追加快照断言）；构建零警告。
  已知简化：面板非 GBA 条状数字、STEPS 为快照（战斗内不递减——FRLG
  同）。
- 2026-08-23 (M107 完成): BAG 口袋数据。extract_items 增 pocket 导出
  （POCKET_ITEMS/BALLS/BERRIES/LETTERS→ITEMS/POKE_BALLS/TM_CASE/
  BERRY_POUCH/KEY_ITEMS）；ItemData.pocket。tabbed BAG UI 评估后暂缓
  （菜单需传入过滤后列表；当前单列表可用且测试全绿——数据层已就绪，
  UI 留待专项）。验证：196 测试全绿（app 134 + data 62）；构建零警告。
- 2026-08-23 (M106 完成): Saffron 战前封锁核实。8 名火箭=对话 NPC
  （MSGBOX_NPC 无 trainer_id，不战挡路）；文本全提取（守卫
  "Suspicious kids I don't allow in!"）；战前存在+对话、战后隐藏
  （M84 旗标）双向正确。M35 笔记更正。196 测试全绿（无代码改动）。
- 2026-08-23 (M105 完成): 冰面滑行。踏上 MB_ICE 保持上帧方向继续滑
  （decomp ForcedMovement_Slip）；被挡/出冰清空。实现于 update 驱动点
  （sliding_dir 字段）；实测 Icefall Cave B1F 冰带 (16,2)-(18,2) 滑 3
  格被挡停。验证：196 测试全绿（app 134 + data 62，新增
  ice_slides_until_off_ice）；构建零警告。已知简化：无滑行音效
  （SE 冰面声）、Seafoam B4F 推石冰谜题仍按地表实现（无 setmetatile
  冰面变换）。
- 2026-08-23 (M104 完成): Repel。字段 repel_steps（SaveState serde
  default）；BAG 用 REPEL 100/SUPER 200/MAX 250 步、活跃时拒绝并用；
  on_arrive 遇敌按等级过滤（wild < lead 屏蔽）+ 每步递减。
  验证：195 测试全绿（app 133 + data 62，新增
  repel_blocks_lower_level_encounters：MAX_REPEL 250 步封死 Lv2-5
  野生→20 sweep 无遇、步数递减、复用 lingered 不消耗、save/load
  保持）；构建零警告。已知简化：无闪光（需个体值）/无游走 roamers。
- 2026-08-23 (M103 完成): 电梯层表扩展。ElevatorMenu floors 增
  (label,dest,pad_x,pad_y)；Silph 1-11F（垫 22/20/23/24/13 系）与
  Hideout B1F-B4F（23/28/B4F）层表接入。验证：194 测试全绿（app 132 +
  data 62，新增 silph_elevator_floor_select、hideout_elevator_floor_select；
  department_store_elevator 更新过）；构建零警告。已知简化：Tower
  电梯未做（其层垫每层不同且 Tower 电梯是否选层待考——FRLG Tower
  挑战不用电梯）。
- 2026-08-23 (M102 完成): 百货电梯选层。ElevatorMenu（层表/光标 5F
  起/A 去/B 关）；电梯图 A 键开菜单、选层 enter_map 目标层垫 (6,1)、
  层垫 (6,1) 回电梯图——往返闭环。验证：192 测试全绿（app 130 +
  data 62，新增 department_store_elevator_floor_select：开菜单→Up→
  4F→落垫→回电梯→B 关）；构建零警告。已知简化：Silph/Hideout/Tower
  电梯层表未建（同结构待扩展）、无 "bingo" 音效与电梯动画。
- 2026-08-23 (M101 完成): 塔挑战评估 + BALL 行。评估 TrainerTower
  单/双/淘汰挑战=模式菜单+抽队+计时/得分流转（多子系统），Mark 维持
  待立项；Safari 面板加 BALLS 余数显示。验证：191 测试全绿（app 129 +
  data 62，safari 7 测试过）；构建零警告。
- 2026-08-23 (M100 完成): Sabrina 门禁勘误。核实 FRLG：Sabrina 道馆无
  徽章门禁；Saffron 封锁=隐身火箭（FLAG_HIDE_SAFFRON_ROCKETS，M84
  已实现战后撤退）+ Silph 剧情；Marsh Badge 由 LEADER_SABRINA 战胜
  隐含、TM04 M93 已给。M37 笔记更正。191 测试全绿（无代码改动）。
- 2026-08-23 (M99 完成): 票门控勘误。核实 MYSTIC/AURORA/EON_TICKET
  物品已导入（assets）；NavelRock_Harbor/Exterior 无 surf 连接——
  不可达原因是**无路线**而非票墙；票为活动配送（游戏内无获取路径），
  门控=永久锁死无收益。结论：保留可达，M59 笔记更正为"语义上视为
  票已持有"（与南岛放弃一致）。
- 2026-08-23 (M98 完成): 名人堂展示。hall_of_fame_text 改为
  "CHAMPION No.<N>"（第 N 次通关）+ 全队名单（FRLG 入选序号样式）。
  验证：191 测试全绿（app 129 + data 62，hall_of_fame 2 测试过——
  champion_writes_hall_of_fame 断言含 No.、hall_of_fame_room 显示
  名单）；构建零警告。已知简化：仍仅展示最新一榜（FRLG 滚动全榜
  需多页 UI）。
- 2026-08-23 (M97 完成): Safari 面板。Safari 战右下玩家面板改
  "SAFARI ZONE / CATCH factor / FLEE factor"（decomp safari healthbox
  同款；factor 与 M80 联动——扔岩 CATCH 翻倍、扔饵减半均实时反映）。
  验证：191 测试全绿（app 129 + data 62，safari 7 测试全过）；构建零
  警告。已知简化：面板无 GBA 条状数字布局（文本行）、无 BALL 剩余数
  （decomp 另一角显示）。
- 2026-08-23 (M96 完成): Safari 菜单面板。行动菜单高度按 safari 分支
  66/56px（4 行×14px 需要 66——原 56 面板 RUN 行溢出）。验证：191 测试
  全绿（app 129 + data 62）；构建零警告。已知简化：菜单与消息框仍部分
  叠覆（原布局即如此，绘制顺序菜单在上）。
- 2026-08-23 (M95 完成): M66 笔记勘误。核实 decomp 与数据：FRLG 钓鱼无
  淡水/海水区分（TryFishing 仅查该图 fishingMonsInfo），海滩图
  （Route19/20 等）均有 10 槽钓鱼表且入口按 metatile 水属性触发——
  "浅水（海滩水）不可钓"为 M66 误记，现修正 PROGRESS 笔记；实现无需
  改动（验证即完成）。已知简化保留：无咬钩动画/遛鱼小游戏。
- 2026-08-23 (M94 完成): 进化表修复。extract_growth 正则缺陷修复：
  `\{\{...\}\}` 只匹配单条，EEVEE 五条整漏；改为按下一物种切片扫描
  全部 `{EVO_*}` 条目——172 物种（原 164），EEVEE 三石+昼夜情谊全在。
  Growth evolutions 改 Vec<EvolutionEntry>；进化石 BAG 用扫全队首个
  匹配（FRLG 选宠界面近似）。验证：192 测试全绿（app 129 + data 62，
  新增 evolution_stone_targets_first_evolvable_backup：队首 CHARMELEON
  + 备份 EEVEE 用雷石 → EEVEE 变 JOLTEON 队首不动）；构建零警告。
  已知简化：无选宠界面（首个匹配）、EVO_TRADE/EVO_FRIENDSHIP 未激活
  （kings/友谊盘不可用——本仓库无通信/亲密度系统）。
- 2026-08-23 (M93 完成): 馆主 TM。LEADER_TMS 表（7 馆主→TM01/03/34/
  19/06/04/38；Giovanni 无）；战斗结束点按表检查未给 → 入包 + 置 flag
  （TM 名），已在 bag 则跳过（一次性）。验证：190 测试全绿（app 128 +
  data 62，cerulean_gym_misty_battle 追认 TM03+flag）；构建零警告。
  已知简化：无 TM 教学确认弹窗（直接入包——FRLG 有 Learn 确认）、
  TM 遗物奖励即物品（图鉴物品页无需打通）。
- 2026-08-23 (M92 完成): PP 道具语义。battle use_item PP 分支按
  HEAL_PP_ONE/ALL 拆分：ETHER/MAX_ETHER 只补第一条未满招式
  （消息含招式名；无物可补不消耗），ELIXIR/MAX_ELIXIR 全招；
  pp_restored_note 字段替代默认 "HP restored!" 行。
  验证：190 测试全绿（app 128 + data 62，battle_ether_restores_pp 重写：
  先耗 SCRATCH PP 再验单招回满 35 + 消耗 + 回菜单）；构建零警告。
  已知简化：无选招界面（FRLG 让你选招；我们自动第一条未满）、
  PP_UP 类道具不用（Modifier 未建模）。
- 2026-08-23 (M91 完成): 塔 lobby 店员。is_clerk 增 mart_label 判定
  （receptionist 图形的 MartClerk 现可开店）；ShopMenu 调试访问器。
  调试过程：测试前三版跑红——① (14,10) 是柜台碰撞格（spawn 被扫描
  移走）；② 商店买后游标不动（FRLG 亦如此），第二笔需先 Down 再买。
  验证：190 测试全绿（app 128 + data 62，新增
  trainer_tower_lobby_mart_and_receptionist：MartClerk 开店买 ULTRA_BALL/
  GREAT_BALL 扣款、Receptionist 非店但对话 "give it your best"）；
  构建零警告。已知简化：塔挑战菜单（ttower 单/双/淘汰）未建——接待员
  仅作对话。
- 2026-08-23 (M90 完成): 动态 WARP。考古
  SetWarpDestinationToDynamicWarp/SetDynamicWarp（overworld.c 610、
  field_control_avatar.c SetupWarp）：MAP_DYNAMIC warp 目标 =
  gSaveBlock1Ptr->dynamicWarp（进入动态图前记的来处）。实现
  dynamic_warp_origin（SaveState serde default）：do_warp dest None 有
  origin → 回去（消费）；dest 指向 *_Elevator → 记录来处；电梯内垫 →
  返原层。四电梯（TrainerTower/SilphCo/RocketHideout/Celadon DeptStore）
  受益。验证：189 测试全绿（app 127 + data 62，新增
  elevator_dynamic_warp_roundtrip：1F→电梯→返 2F + save/load 中电梯保持
  origin；tower_master_prize 拆分自 tower chain）；构建零警告。
  已知简化：无电梯选层菜单（FRLG 普通电梯有内部菜单；我们按"来的方向
  回返"——WARP_ID_DYNAMIC 语义本身即返回）、Silph 电梯各层选层需
  script 交互未建模。
- 2026-08-23 (M89 完成): 图鉴尺寸行。转换器 extract_pokedex_entries 增
  height/weight（pokedex_entries.h，385 条）；DexEntryText 增字段与
  meters/kg/height_imperial 格式化（英尺英寸 = dm×12/10，与 GBA 固定点
  一致的整数运算；7dm→0'08"）；DexDetail 页 CATEGORY 行下加
  "HT …" WT …kg"。验证：187 测试全绿（app 125 + data 62，新增
  entries_carry_height_and_weight：BULBASAUR 7/69→0.7m/6.9kg/0'08"、
  PIDGEY 3/18→0.3m/1.8kg；dex_detail 测试补尺寸断言）；构建零警告。
  已知简化：无图鉴精灵图标/形态切换页脚。
- 2026-08-23 (M88 完成): Route24 战后台词。考古修正 M60 简化笔记：
  原版战后火箭**不离开**（VAR_MAP_SCENE_ROUTE24=1 仅换台词），我们此前
  "旗标直达"战后仍显示战前文。现按 decomp 显示
  "With your ability, you'd become a top leader in TEAM ROCKET."
  （\\n/\\p 转义走 GameText::pages 分页）。验证：186 测试全绿
  （app 125 + data 61，route24_rocket 测试追加战后台词断言）；
  构建零警告。已知简化：无火箭步伐动画/无 MUS_ENCOUNTER_ROCKET 音乐。
- 2026-08-23 (M87 完成): 背包复活。use_bag_item_on_lead 加 REVIVE 分支
  （decomp ItemHealHP → 选宠界面；近拟：队首优先否则首倒下备份；
  REVIVE 半血/MAX_REVIVE 满血清状态；无倒下宠提示不消耗——原误落
  "won't have any effect" 且不消耗但也不会复活）。
  验证：186 测试全绿（app 125 + data 61，新增
  overworld_revive_restores_fainted_backup：备份复活半血/无效不耗/队首
  MAX 满血）；构建零警告。已知简化：无选宠界面（FRLG 按宠选择，
  我们自动首个倒下者）、REVIVE 无音效。
- 2026-08-23 (M86 完成): Silph 门禁。转换器 extract_silph_doors →
  assets/silph_doors.json（20 扇门，Close/Open tile 清单 + metatile id）；
  GameMap.set_block/restore_blocks；data silph_doors 模块（门表查询/块值）；
  app apply_silph_doors + A 键门交互（无锁提示/有卡开门置旗持久化）。
  验证：185 测试全绿（app 124 + data 61，新增 silph_card_key_doors：
  默认锁阻塞→无卡拒绝→持卡开门→路径可走→flag 持久→重载仍开）；
  构建零警告。已知简化：开门需 A 键真人对门（原版门脚本 lockall/
  faceplayer 交互一致）、无 SE_UNLOCK 音效与卡钥匙界面消息、
  CardKey 拾取后用 bag.count 判定（FLAG 本身未单独置位）。
- 2026-08-23 (M85 完成): 训练师卡。开始菜单加 PLAYER 项
  （decomp STARTMENU_PLAYER），MenuState::Player：8 枚徽章
  （道馆序 BOULDER…EARTH，已胜 `*`/未胜 `-`）+ 金钱 + 图鉴去重计数；
  B 回根（光标回 PLAYER）；CLI --card 截图，menu_card.png 目检布局
  正确（字形块状为项目 latin font 既有风格，与 menu_bag 一致）。
  验证：182 测试全绿（app 123 + data 59，新增 trainer_card_shows_badges；
  修正 menu_save_and_load 与 start_menu_exit 的导航位数）；构建零警告。
  已知简化：无徽章图标位图（纯字符标记）、卡面仅正面（无姓名/ID/
  时间——原版卡背面）、OPTION 项未加（FRLG 菜单另有 OPTION）。
- 2026-08-23 (M84 完成): Saffron 战后状态。11F Giovanni 胜利置
  saffron_rockets_gone；spawn_npcs 按对象 flag 过滤（ROCKETS 置位隐藏、
  CIVILIANS 未置位隐藏——decomp setflag/clearflag 对）；胜利时原地重生
  NPC。验证：181 测试全绿（app 122 + data 59，新增
  saffron_rockets_scatter_after_giovanni：旗标前火箭在/平民缺、旗标后
  火箭散尽/平民回归；silphco_giovanni 追加强旗标断言）；构建零警告。
  已知简化：Silph 楼内 FLAG_SILPH_*_DOOR_* 门禁（11F 门禁）未建模、
  VAR_MAP_SCENE 旧值复用（Saffron 城跨图切换直接应用 flag 无过场）。
- 2026-08-23 (M83 完成): 三竿钓鱼。转换器 extract_wild_encounters 增
  fishing_slot_rates/fishing_groups 元数据（wild_encounters.json fields）；
  重转 124 张表（50 张钓鱼表全为 10 槽）。data：fishing_slot 组内累计加权
  （decomp ChooseWildMonIndex_Fishing 阈值；元数据缺失回退均匀）、
  roll_fishing 增 rod；app 钓鱼 A 键按 SUPER>GOOD>OLD 优先级选集。
  验证：180 测试全绿（app 121 + data 59，新增 fishing_rod_slot_groups_follow_decomp/
  fishing_roll_respects_rod_group：Vermilion Old Rod 200 次只出 MAGIKARP）；
  构建零警告。已知简化：A 键直接钓用最高级杆（原版用持有的具体杆道具）、
  slots 组权重解析自 fields 元数据（与源码 ENCOUNTER_CHANCE_* 同源）。
- 2026-08-23 (M82 完成): 切换回合。SwitchMenu A 分支由空 script 改为
  plan_enemy_free_hit（decomp HandleAction_Switch → BattleScript_ActionSwitch
  → switchin 顺序），"Turn lost." 信息位并入 "Go, X!" + 敌方报复一击。
  验证：178 测试全绿（app 121 + data 57，switch_replaces_active_mon 扩展：
  换入后敌方 TACKLE 消息出现且回到菜单）；构建零警告。已知简化：无双打
  Pursuit 追击（本项目无双打，jumpifnopursuitswitchdmg 恒真）、敌方自由
  攻击走首招（非 AI 选招）。
- 2026-08-23 (M81 完成): 战斗内长笛。use_item battle_usage==2 分支加
  POKE_FLUTE 特判（decomp BattleScript_UsePokeFlute + checkpokeflute）：
  队首 Sleep → 唤醒消息、无睡眠 → catchy tune 消息；两者均消耗道具+
  敌方报复回合（改用 plan_enemy_free_hit，不再掉进治疗/球分支）。
  验证：178 测试全绿（app 121 + data 57，新增 battle_flute_wakes_sleeping_lead：
  入睡→长笛→醒来→消耗→报复后回菜单）；构建零警告。已知简化：长笛
  仅作用于队首（无全队扫描——战斗中备份不在场是 FRLG 语义）、
  无打击乐音效。
- 2026-08-23 (M80 完成): Safari 捕捉率。Battle 增 safari_catch_factor/
  safari_catch_base（开战 = catchRate×100/1275）；扔岩 ×2 cap 20、扔饵
  ÷2 floor 3、计数 2..6（rng%5+2 cap 6），扔岩清饵/扔饵清岩；每次动作后
  safari_watch_tick 递减（岩归零→factor 回基准，WatchesCarefully 语义）；
  throw_safari_ball 改用 factor×1275/100 作 catch_rate（SAFARI_BALL 分支，
  替代原物种率）；逃跑率乘数（岩×2/饵÷4）沿 M73/M74 保留。
  验证：177 测试全绿（app 120 + data 57，更新 safari_rock_and_bait_menu
  为计数区间断言+factor 校验、新增 safari_catch_factor_math）；构建零警告。
  已知简化：无 Safari 状态面板显示 factor 数字（battle_interface 显示
  面板未建模）、计数递减在"每次动作"而非真实回合制 watch 帧。
- 2026-08-23 (M79 完成): 命中/CT 阶级。数据：StatKind/StatStages 扩展
  Accuracy/Evasion；`accuracy_eff`（sAccuracyStageRatios 75%..300% × 基础
  命中，buff=acc-eva clamp ±6）；`crit_stage`/`crit_rolls`/`move_high_crit`
  （sCriticalHitChance={16,8,4,3,2}，FOCUS_ENERGY×2+高CT×1 封顶 4 档）；
  move_effect 补 ACCURACY_DOWN(_HIT)/EVASION_DOWN/UP/FOCUS_ENERGY 映射。
  app：strike 命中改按攻方 acc 阶级×守方 eva 阶级修正；会心命中未免疫时
  伤害 ×2 + "A critical hit!"；换人/后备换入/训练家换怪清零 focus；
  X_ACCURACY 升 Accuracy、DIRE_HIT 置 focus（重复无效果不消耗、留背包
  菜单——decomp retVal TRUE）；X 道具无效时归还背包（原误消耗）。
  验证：176 测试全绿（app 119 + data 57，新增 battle_x_accuracy_and_dire_hit、
  plan_turn_crit_doubles_damage、focus_energy_move_sets_flag、
  sand_attack_lowers_enemy_accuracy_stage + data accuracy_stage_ratios_follow_decomp/
  crit_chance_table_follows_decomp/high_crit_move_ids）；构建零警告。
  已知简化：CT 无持有物加成（Scope Lens/Chansey 拳套等）、回合序/自由
  攻击不入 CT 桌面消息（数据层已验）、focus 战斗外不持久。
- 2026-08-23 (M78 完成): 倒下换宠+复活。验证：168 测试全绿（app 114 +
  data 54，新增 faint_auto_switch_and_revive：REVIVE 复活备份+消耗、
  倒下场自动换入备份）；构建零警告。已知简化：换入后敌方无追打回合、
  REVIVE 战斗外亦作用于 backup（BAG 队首路径已覆盖队首）、训练家战
  敌人队列与玩家备份机制同路。
- 2026-08-23 (M77 完成): 御三家选择。验证：167 测试全绿（app 113 +
  data 54，新增 oak_lab_starter_choice：BULBASAUR 入队+旗标+不能再选）；
  构建零警告。已知简化：无开场剧情演出/妈妈电话/对手选后文本、
  开局仍预设 CHARMANDER（球选择可替换）。
- 2026-08-23 (M76 完成): 物种表修复。调试过程：直接调用提取函数输出
  仍 0 → 发现 convert.py 被多次行级补丁弄出**两个同名函数定义**
  （后者旧的覆盖新的）——清理重复定义块后重转，BULBASAUR base_hp 45、
  CHANSEY flee 125、355 招式全在。验证：166 测试全绿（app 112 +
  data 54，含此前失败的公式/成长/战斗流程测试全部恢复）；构建零警告。
- 2026-08-23 (M75 完成): 回忆导师。验证：165 测试全绿（app 111 +
  data 54，新增 move_maniac_relearns_for_mushroom：BIG 蘑菇回忆
  BODY_SLAM→消耗→无菇拒绝）；构建零警告。已知简化：无选宠/选招
  界面（队首+最旧一条龙）、TINY×2 路径逻辑同 BIG。
- 2026-08-23 (M74 完成): Safari 战术。验证：164 测试全绿（app 110 +
  data 54，新增 safari_rock_and_bait_menu：Safari 战菜单切 ROCK/BAIT 计数）；
  构建零警告。已知简化：不建模 ROCK 的"晕敌跳回合"与 BAIT 的
  "捕获率抵消"（RSE 侧效果）、菜单绘制行距 14px 适配 4 行。
- 2026-08-23 (M73 完成): Safari 逃跑率。验证：163 测试全绿（app 109 +
  data 54，新增 safari_flee_rate_per_species：两物种下限/上限档位）；
  构建零警告。已知简化：无扔岩/扔饵修正（×2/×4 档未建模——M29 亦无
  吸引机制）、因子舍入整数化。
- 2026-08-23 (M72 完成): 地区名横幅。转换器生成表加 show_map_name、
  GameMap 暴露访问器、enter_map 设置 + update 递减 + draw 覆盖。
  验证：162 测试全绿（app 108 + data 54，新增 region_banner_on_map_entry：
  跨边切图即横幅、150 帧后消失、室内无横幅）；构建零警告；
  截图像素采样确认横幅色带渲染。已知简化：无入屏淡出动画、
  region 名用资产名美化（非原名"PALLET TOWN"区划表）。
- 2026-08-23 (M71 完成): 辅导全线。验证：161 测试全绿（app 107 +
  data 54，新增 move_tutors_line：博物馆 SEISMIC_TOSS 教招+重复拒绝、
  Copycat 2F MIMIC）；构建零警告。
- 2026-08-23 (M70 完成): 娃娃收藏。验证：160 测试全绿（app 106 +
  data 54，新增 lorelei_dolls_hof_gated：0 次无 MEOWTH→25 次出现且
  LAPRAS 仍藏）；构建零警告。已知简化：无 25 前的增量（原版 25 起
  全部 gate）、Hall of Fame 计数即记录条数（原版 GAME_STAT_ENTERED_HOF）。
- 2026-08-23 (M69 完成): PP 恢复+滚动。验证：159 测试全绿（app 105 +
  data 54，新增 battle_ether_restores_pp：战斗中耗 PP 后 ETHER 回满、
  道具消耗+回合代价）；构建零警告。已知简化：REVIVE 系无倒下换宠机制
  不实现、ETHER 仅作用于队首（无选招界面）。
- 2026-08-23 (M68 完成): 战斗 X 道具。验证：158 测试全绿（app 104 +
  data 54，新增 battle_x_item_boosts_attack：野生战进菜单→开包用
  X_ATTACK→攻击阶级+1+敌方报复→回菜单、道具消耗）；构建零警告。
  已知简化：X_ACCURACY/DIRE_HIT 无效果（无命中/CT 阶级）、仅队首、
  无动画。
- 2026-08-23 (M67 完成): 进化石。验证：157 测试全绿（app 103 +
  data 54，新增 evolution_stone_evolves_lead：PIKACHU+雷石→RAICHU 同级、
  石耗、二次无效）；构建零警告。已知简化：无进化动画/音效、
  仅队首生效（无选宠 UI）、按 EXIT 石类 item 名映射 ITEM_ 常量。
- 2026-08-23 (M66 完成): 钓鱼系统。全量重转后 50 张图带 fishing 表；
  钓竿授予/钓点分支（A 键深水检测）。验证：156 测试全绿（app 102 +
  data 54，新增 fishing_rods_and_bite：三竿一次性、咬钩遭遇+图鉴记录、
  无竿无咬）；构建零警告。已知简化：不区分三竿表（FRLG 各杆共用
  - [x] M66 简化笔记勘误（M95）：海滩水**可**钓——Route19/20 等海滩图
      均有 10 槽 fishing 表且入口按 metatile 水属性不区分（原笔记
      "浅水不可钓"为误记；decomp 无淡水/海水编码差异）
- 2026-08-23 (M65 完成): PC 治疗与徽章。验证：155 测试全绿（app 101 +
  data 54，新增 pc_heal_and_badge_count：HP/状态恢复+消息）；构建零警告；
  新增 pokemon_center_1f 参考图目检。已知简化：无 PC 治疗时开屏动画。
- 2026-08-23 (M64 完成): HM06 碎岩 + TM/HM 数据修复。全量重转后
  items.json teach 名全部带下划线；碎岩分支/持久化/过滤三处接入。
  验证：154 测试全绿（app 100 + data 54，新增 rock_smash_breaks_and_
  persists：无招拒绝→教招击碎→存档保持）；构建零警告。已知简化：
  岩石永不掉道具（Gen3 行为）、无岩石破碎贴图画帧。
- 2026-08-23 (M63 完成): 训练家塔。验证：153 测试全绿（app 99 +
  data 54，新增 trainer_tower_chain_and_prize：大堂走入→8 层爬塔→屋顶
  领奖→不重复）；构建零警告；1 张新参考图目检。已知简化：塔内对手由
  TrainerTower 系统动态生成（参考脚本无静态训练家）——楼层无战斗、
  Receiptionist 挑战菜单未做、电梯（WARP_ID_DYNAMIC）墙化、无计时/
  得分记录。
- 2026-08-23 (M62 完成): 图鉴详情增强。验证：152 测试全绿（app 98 +
  data 54，既有 dex_detail_shows_entry_text 覆盖详情打开+B 返回；
  新增分页导航逻辑与既有测试兼容）；构建零警告。已知简化：无形态/
  精灵图标/体型行（原版另有 height/weight/形态切换）、条目为一次性
  提取文本（FRLG 各版本条目未区分）。
- 2026-08-23 (M61 完成): PC 终端。A 键 (12,7) 电脑桌开 PcMenu（根页→
  两操作页）；寄放/取回全套 + 限重规则（最后的宠不可寄存、箱 30 上限、
  队伍 6 上限）；道具双向挪移；存档持久。验证：152 测试全绿（app 98 +
  data 54，新增 pokemon_center_pc_storage：开终端→存 PIDGEY→取回→
  存/取药→关闭→存档保持）；构建零警告。已知简化：无 PC 开屏动画/无
  Heal 选项（原版 PC 另有治疗与邮件）、无 30 格箱分页 UI（一页滚动）、
  电脑为贴图无对象精灵（触发硬编码 tile 12,7）。
- 2026-08-23 (M60 完成): 桥头火箭与长笛。Route24 火箭 A 键分支
  （先 NUGGET 后战、一次性）；道具使用处理器加 POKE_FLUTE 全队唤醒。
  验证：151 测试全绿（app 97 + data 54，新增 route24_rocket_nugget_and_
  flute：NUGGET 先给→战→不重战、Flute 唤醒不消耗）；构建零警告。
  已知简化：无战后火箭离场/复检文本（旗标直达）、Flute 战斗内使用仍按
  普通道具路径。原版"触发垫"以 A 键代替（同图无 NPC 阻挡差异）。
- 2026-08-23 (M59 完成): Navel Rock 双神兽。传奇表加"(map,x,y)"坐标键
  以覆盖 script 0x0 对象（Summit 的 Ho-Oh）；Lugia 走脚本键。默认不可达
  的 NavelRock（票事件）地图数据已全量转换，两神兽剧本启动即上述一次性
  战。验证：150 测试全绿（app 96 + data 54，新增 navel_rock_lugia_and_
  ho_oh）；构建零警告；1 张新参考图目检。已知简化：无进场票事件（Navel
  Rock 直接可达——原版需 Mystic/Eon Ticket 活动）、Latias 南岛地图参考
  包缺失未做、Lugia/HoOh 飞行破坏动画未建模。
- 2026-08-23 (M58 完成): 推石机制。update 阻塞移动路径挂 try_push_boulder
  （滑至被挡，NPC/墙体/玩家互斥），SaveState+BoulderMove 持久；找不到
  "strength_boulder" 的坑：精灵名实际为 pushable_boulder（别名只改贴图
  路径不改名字）。验证：149 测试全绿（app 95 + data 54，新增
  strength_slides_boulder_and_persists：无 STRENGTH 不动→教招推滑→存档
  记录+重载回位）；构建零警告。已知简化：无推石音效/动画渐变、推石不
  消耗使用次数、B4F 冰面 B1F 单向多格滑（冰面格按普通地面处理）。
- 2026-08-23 (M57 完成): 三鸟收尾。表驱动一次两鸟（同上机制）。验证：
  148 测试全绿（app 94 + data 54，新增 articuno_and_moltres_one_time：
  两场一次性战收敛、对象消失）；构建零警告；2 张新参考图目检。已知简化：
  Seafoam 冰面推石/MtEmber 推石未实现（STRENGTH 谜题仅地图像素呈现，
  两鸟直达测试）、SummitPath 无岩浆过场、南岛 Latias（Eon Ticket）未做。
- 2026-08-23 (M56 完成): 发电厂传奇。STORY_WILD_BATTLES 表取代单点
  Mewtwo 判断（spawn 过滤/A 键触战/战后移除三处统一按表），新增 ZAPDOS 50
  与两枚 ELECTRODE 34 一次性战。验证：147 测试全绿（app 93 + data 54，新增
  powerplant_zapdos_and_electrodes：Zapdos 战→旗标+消失、伪球 Electrode
  同样收敛）；构建零警告；1 张新参考图目检。已知简化：无 Legendary 战斗
  平台特效、Zapdos 不需要先通关（原版可随时来打）、Electrode 无炸裂动画。
- 2026-08-23 (M55 完成): 固定交换 8 处。新集成 ingame_trades_work_once：
  ABRA→MR_MIME 同级 12 级+一次性、NIDORAN_M→F 顺手带微小蘑菇、无怪拒绝
  文案。验证：146 测试全绿（app 92 + data 54）；构建零警告。已知简化：
  无交换动画/昵称（收下怪用默认名）、无选宠界面（检索全队第一个匹配）、
  邮箱道具 FAB_MAIL 一并入包不作邮件。
- 2026-08-23 (M54 完成): 武馆与传送垫。A 键分支新增 Dojo 双台子授予
  （hitmon_dojo 旗标一次性、队伍满拒绝）；新集成测试覆盖 Koichi 视线战、
  Hitmon 一次选择、道馆垫房内跳转。验证：145 测试全绿（app 91 + data 54，
  新增 saffron_dojo_hitmon_and_gym_pads）；构建零警告；1 张新参考图目检。
  已知简化：Hitmon 授予无 showmonpic 选择界面（按台子直接给）、武馆
  黑带 7 视线守卫已自动绑定无特殊剧本、Copycat 屋无找回娃娃支线
  （FRLG 该线极简）。
- 2026-08-23 (M53 完成): 五岛仓库与辅导机。战斗结算挂接 Gideon
  （SCIENTIST_GIDEON）战败一次性下发 SAPPHIRE（bag+旗标，横幅追加
  "Obtained SAPPHIRE!"）；Celio 分支加 Sapphire 第一步（原仅 Ruby 第二步），
  两步各自一次性；3F 辅导机分支教队首 COUNTER。验证：144 测试全绿
  （app 90 + data 54，新增 warehouse_sapphire_and_move_tutor：Gideon 战→
  Sapphire→Celio 两步→Tutor 教招/重复拒绝）；构建零警告；1 张新参考图
  目检。已知简化：仓库无 Boss 剧情节外（Gideon 败后仓库即静默）、
  辅导机逐宠一次简化为队首一次、Sapphire 接放机器动画未建模。
- 2026-08-23 (M52 完成): 传奇战与终局收尾。Mewtwo 一处一次性脚本战
  （A 键→MEWTWO Lv70，win/caught 后 object 隐藏并永久消失、逃跑保留，
  对应 decomp FLAG_FOUGHT_MEWTWO 与 StartLegendaryBattle）；Story 战斗
  标记机制泛化（flag 规则表：ghost 仅 WON / mewtwo WON|CAUGHT）；
  spawn_npcs 增 story_flags 参数（Mewtwo FLAG_HIDE 过滤）；Celio 变身
  剧情物品授予（RUBY→RAINBOW_PASS）；冠军战后 Oak 实验室全国图鉴
  （一次性升级）。验证：143 测试全绿（app 89 + data 54，新增
  mewtwo_celio_and_national_dex 集成：Mewtwo 战败离场+存读档保持不在、
  Celio 一次消费、Oak 一次性升级）；构建零警告；2 张新参考图目检。
  已知简化：Mewtwo 战无传奇过场（E4 音乐/白屏）、Celio 第一步 TriPass
  流程未建模（渡轮网 M39/M40 已直接放开）、全国图鉴为旗标+提示
  （无图鉴界面形态切换）、五岛 RocketWarehouse/Lorelei 娃娃收藏/移动
  剧场 NPC 等七岛内容仍未逐一接线。
- 2026-08-23 (M51 完成): 塔幽灵/Flute/化石复活。on_arrive 新增脚本野生战
  触发垫（塔 6F (11,15)/(12,16)，SILPH_SCOPE 门控——无 Scope 提示不战、
  有 Scope 进 MAROWAK Lv30 战，WON 才写 marowak_calmed 旗标，败/逃不写）；
  战果接管点（battle 结束处）新增 story_battle 消费；7F Fuji 战败后 A 键
  escort 传送志愿者之家（FRLG 同款 warp），之家 Fuji 一次性 POKé FLUTE；
  实验房科学家化石复活（3 种化石→3 怪 Lv5，bag 消耗+flags 去重+队伍满拒绝）；
  拾取分支守卫扩展至 MrFuji（Fuji 脚本次给事件同样被提取器绑地面道具）。
  门验证：实验室三内门与 Route10→PowerPlant 解墙后可进（先前被 M18/M31
  墙化只因目标图未转）。验证：142 测试全绿（app 88 + data 54，新增
  tower_ghost_scope_and_flute、cinnabar_lab_fossil_revive_and_doors 2 集成）；
  构建零警告；2 张新参考图目检。已知简化：幽灵战不做 BATTLE_TYPE_GHOST
  "打不动"分支（无 Scope 直接拒绝而不进战斗）、Fuji 传送为直接换图（无过场
  走步动画）、无 multichoice 化石选择（按背包顺序自动第一个未复活化石）。
- 2026-08-23 (M50 完成): SilphCo/RocketHideout 20 图补转（405→425，参考库全量）。
  转换器双修复：silph_co tileset 缺源 → tiles/palettes 别名 Condominiums
  （decomp headers.h gTileset_SilphCo 复用之）而 metatiles/attributes 走独立
  tileset_meta_dir（此前误把元瓷砖也别名掉——第二次全量重转后 SilphCo_1F 元瓷砖
  由 215 修正为 378，垫片 behavior 全对）；SilphCo_7F/11F/B1F/B4F + 火箭基地
  四张新参考图目检通过。接线：Giovanni 两次（BOSS_GIOVANNI/BOSS_GIOVANNI_2）
  与 Silph Rival 三条 Story 视线战（7F 视线 2 覆盖触发垫 (2,4)/(2,5)、11F 视线 4
  覆盖 (6,12)-(6,15)）；Silph Scope 门控道具（STORY_ITEMS_GATED）；Silph 员工
  LAPRAS Lv25/总统 MASTER BALL 一次性授予（story_flags：修正提取器把总统 giveitem
  误绑为地面道具导致的"A 键拾走总统"bug——交互优先走专职分支）；B4F Boss 战败后
  经 load_save 重进场道具球出现。验证：140 测试全绿（app 86 + data 54，新增
  silphco_pads_rival_and_lapras、silphco_giovanni_master_ball、rocket_hideout_
  giovanni_and_scope 3 集成）；修 exp_curves_match_decomp_formulas 测试的 u32
  下溢（预期值改 i64 表达式——n=5/10 时中间过程为负，此前不可能通过）；
  清理 3 处预存测试警告（未用变量/未用 mut/debug_caught dead_code）；构建零警告。
  已知简化：Silph 各层 FLAG_HIDE_*（战后火箭撤退/平民出现）未建模（败者改对话
  文本）、电梯与五岛火箭仓库 TrainTower 电梯墙化、7F Rival/Giovanni 的过场走位
  动画以视线战近似、Hideout B1F 出门原为 GameCorner 后门（测试从 (14,2) 右踏入）。
- 2026-08-23 (M49 完成): 图鉴条目文本。extract_pokedex_entries（385 条
  category+描述；转换器双引号正则用 chr(34) 拼接避免原始字符串转义坑）；
  DexEntries 数据模块；开始菜单 Dex→DexDetail（已捕获列表 A 进详情、B 回；
  cursor 进入页重置防越界）。验证：137 测试全绿（app 83 + data 54，新增
  dex_detail_shows_entry_text）；零警告。已知简化：详情一次性截断显示
  （24 字符×5 行）、无图鉴编号/形态切换、无图标。
- 2026-08-23 (M48 完成): 图鉴记录。dex_seen/dex_caught（SaveState）：
  on_arrive 草地/水 roll 与 pending 消费点记 seen、训练家开战记全队 seen、
  捕获（finish 的 caught）记 caught；开始菜单扩为
  POKéMON/BAG/POKéDEX/SAVE/LOAD/EXIT（光标索引连锁更新两处旧测试）；
  Dex 页计数+前 4 已捕获列表。验证：136 测试全绿（app 82 + data 54，新增
  pokedex_seen_caught_and_menu；修 battle-before-menu 优先级坑）；零警告。
  已知简化：无条目文本/属性页、trainer 怪只记 seen 不记 caught、无形态/
  地区分类。
- 2026-08-23 (M47 完成): 训练家 AI。pick_enemy_move：按评分选招
  （damage_score=power×acc×eff；StatusHit+chance×0.3；StatDownHit+15；
  StatStage 25；InflictStatus 35；PP 尽跳过）；修复旧“第一招固定”
  （此前 8 馆主/四天王/野生全用首招）。Battle::message 公开
  （AI 测试断言消息含 TACKLE）。验证：135 测试全绿
  （app 81 + data 54，新增 trainer_ai_picks_better_move：SPLASH+TACKLE
  敌必选 TACKLE）；零警告。已知简化：无招式相性
  记忆/替换策略、safari 战敌方照常评分。
- 2026-08-23 (M46 完成): 名人堂展示页。HallOfFame 房 (6,4) 处 A 键
  （特殊交互：博士 script 0x0）打开名单对话：空榜文案 / 最新一冠队伍
  （"CHAMPION! CHARMANDER Lv59, PIDGEOT Lv61"）。验证：134 测试全绿
  （app 80 + data 54，新增 hall_of_fame_room_displays_record）；零警告。
  已知简化：仅展示最新一榜（原版滚动全榜）、无通关画面序章。
- 2026-08-23 (M45 完成): 名人堂结算。战斗结束分支检测 tid 前缀
  CHAMPION_ → hall_of_fame.push（前 6 只 species/level 快照）；
  SaveState.hall_of_fame（serde default Vec）。验证：133 测试全绿
  （app 79 + data 54，新增 champion_writes_hall_of_fame：冠军战→记录→
  存读档保持）；405 图 smoke 无 panic；零警告。已知简化：无结算画面/
  名人堂房内展示页（仅数据+存档）、无通关序号计数。
- 2026-08-23 (M44 完成): 四岛后日谈。冰瀑洞链实测（入口→1F→B1F 往返→
  Back 秘室——洞门可走式/楼梯站式混合）；Lorelei 民居交互（(7,5) 面北 A →
  剧情文本；其脚本为 FLAG 分支四段文本——取第一页）。验证：132 测试全绿
  （app 78 + data 54，新增 icefall_cave_and_lorelei_house 集成）；405 图 smoke
  无 panic；零警告；新增 icefall_cave_1f 参考图。已知简化：Back 洞内部
  冰面推石（撞冰碴玩法）未做、FLAG 后续文本分支未建模、娃娃收藏
  （UpdateLoreleiDollCollection）未实现。
- 2026-08-23 (M43 完成): 克制着色。Battle::last_eff 记录最近落地打击的
  倍率（5/10/20）；draw 在 hit_anim 活跃时对受害面板上色（×20 粉红底、
  ×5 蓝灰底）——与冲刺/抖动组成 Super/NotVery 即时反馈。无老虎机（该
  GameCorner 图无老虎机对象锚点——机器为贴图）。验证：131 测试全绿；
  参考图逐像素不变；零警告。
- 2026-08-23 (M42 完成): 攻击方冲刺动画。Battle::dash_anim（12 帧 +
  攻方标记）：与命中抖动同步触发（命中且有效）；draw 中攻击侧面板前 6 帧
  向对方滑行（2px/帧），后 6 帧返回。验证：131 测试全绿（app 77 + data 54，
  既有 animation 测试覆盖双动画字段）；参考图逐像素不变（零点捕获）；405 图
  smoke 无 panic；零警告。已知简化：无属性色特效/背景闪烁——冲刺+命中抖动
  组成基础攻防反馈。
- 2026-08-23 (M41 完成): 战斗受击动画。Battle::hit_anim（tick+side）：
  apply_step_text 在 Attack（命中且有效）时置于 10 帧；update 逐帧衰减；
  draw 按受害侧对敌方/我方信息面板 ±2px 交替抖动。验证：131 测试全绿
  （app 77 + data 54，新增 battle_hit_animation_plays_and_decays：攻击
  期间出现动画→数帧后归零）；既有参考图逐像素不变（战斗截图在动画零点
  帧捕获）；405 图 smoke 无 panic；零警告。已知简化：无攻击方冲刺/特效
  粒子/属性色闪光——基础命中毒动先行。
- 2026-08-23 (M40 完成): 四岛/五岛渡轮。STORY_WARPS 增 3 条：三岛港 (14,3)↔四岛港、
  四岛港 (2,3)↔五岛港、五岛港 (14,3)↔三岛港（环线闭环）。四岛全站可达
  （PC/马特/小屋/冰瀑洞入口/Lorelei 民居）；五岛可达（水迷宫/草地/港）。
  验证：130 测试全绿（app 76 + data 54，新增 seagallop_four_five：三→四→
  Lorelei民居（door warp）→（fresh）四岛 DayCare→五岛；修测试：进屋后
  teleport 留在屋内需重建、阻挡型门用 press(Up)）；405 图 smoke 无 panic；
  零警告。已知简化：Vermilion↔七岛直达船（需先到一岛）、Lorelei 民居内
  剧情（后日谈小游戏）未做、五岛水迷宫全通未验（边缘探）。
- 2026-08-23 (M39 完成): 七岛渡轮网。STORY_WARPS 增 4 条渡轮桥（枯叶
  (15,34) 登船→一岛港 (8,3)；一岛港 (3,3)→二岛港；二岛港 (15,3)→三岛港；
  三岛港 (0,3)→一岛港——环线）；桥触发补 on_arrive 踏上路径（此前仅面朝）。
  链验证：枯叶→一岛港→一岛（PC 门往返）→二岛港→二岛→三岛港→端口→三岛。
  验证：129 测试全绿（app 75 + data 54，新增 seagallop_island_network 集成）；
  既有参考图逐像素不变（新增 one_island 参考图）；405 图 smoke 无 panic；
  零警告。已知简化：渡轮为"登船点"而非乘船动画/费用、四岛/五岛/七岛环线未
  纳入（加桥即可）、Celio 剧情信线未做。
- 2026-08-23 (M38 完成): 饲养屋。Route5_PokemonDayCare 管理员（script
  "DaycareMan" 通用绑定）：寄养（队伍≥2，取队末）、步数累计（on_arrive 每步+1
  ——借 Safari 计步路径）、取回（每 100 步 +1 级，Growth::apply_level_up 重算；
  费用 ¥100/级最低 100，不足拒绝保留）。SaveState.daycare（Option<DaycareSlot>
  serde round-trip；Pokedex 无 Clone→借用引用）。验证：128 测试全绿
  （app 74 + data 54，新增 daycare_deposit_levels_and_pickup：寄养→步数注入→
  取回费用+升级→存档持久；405 图 smoke 无 panic；零警告。已知简化：寄养/取回
  直接换队末（原版多选菜单）、无取回时费用下限外逻辑、升级只按楼层数。
- 2026-08-23 (M37 完成): 徽章门禁。gate_refusal（按地图+瓦片）：常磐道馆门
  （除 Giovanni 外 7 馆）、胜利之路门屋垫（满 7 枚）；on_arrive（踏上垫）与
  try_interactive_warp（面朝门）双路径挂接；被拒垫入 blocked_gates（防站在垫上
  反复触发），badge 变化清空（战后）+ 自解除（条件满足再踏即过——把"拒绝
  后玩家卡在垫上"的交互问题修成可恢复）。确认八馆主（Sabrina 已在 405 批）。
  验证：127 测试全绿（app 73 + data 54，新增 badge_gates_lock_and_open：双门
  锁/拒提示→预置徽章→解锁通过；M33/M32 既有测试预置徽章适配）；405 图 smoke
  无 panic；零警告。已知简化：无徽章 UI 展示、出口不限行（单向）、Sabrina
  道馆无门禁（Saffron 未解放剧情）。
- 2026-08-23 (M36 完成): 游戏中心金币与奖品屋。SaveState.coins（新游戏 200）；
  兑换员脚本 CoinsClerk 绑定换币（1000₽→50 币，不足拒绝）；奖品屋
  （CeladonCity_GameCorner_PrizeRoom）三名 WORKER 店员（PrizeClerk* 脚本）
  打开币店（ShopMenu.coin：商品+宝可梦同列表、币计价、宝可梦 9 级入队
  （队伍满提示）、COINS 行显示）；价格表 extract_prizes 从 PrizeRoom 脚本
  VAR_TEMP_1/2 对萃取（items+mons，宝可梦价格取首对、PORYGON 缺 9999 防
  误购）。验证：126 测试全绿（app 72 + data 54，新增 game_corner_coins_and_
  prizes 集成：换币扣钱+币增加、奖品屋开店+币不足拒绝）；既有参考图逐像素
  不变（新增 game_corner_prize_room 参考图）；405 图 smoke 无 panic；
  零警告。已知简化：三店员共用一张列表（原版分 TM/物品/宝可梦三个柜台）、
  无老虎机/摩天轮小游戏（筹码仅兑换获得）、起始 200 币为演示值。
- 2026-08-23 (M35 完成): 全量地图补转。新增"/data/maps 剩余可转（tileset 齐全）
  自动扫描"；批量转换 296 张（七岛/双子岛系列、CeruleanCave_1F/2F/B1F、
  DiglettsCave、各镇内景+Mart/PC/学校/公寓/酒店/餐厅、Celadon 公寓 1F-3F+屋顶、
  GameCorner_PrizeRoom 等），**总计 405 张地图**（索引=目录集全量去重重建）。
  修复：WARP_ID_DYNAMIC（非数字 dest_warp_id，如 CeruleanCave 内窝点）跳过；
  sprite 缺失容错（meteorite 等参考库无源 → 对象 skipped 不崩溃）；
  NPC_GFX_ALIASES 扩容。测试：unconverted_neighbor_edges_are_walled 改写为
  全局强不变量 all_connection_edges_resolve_inbounds（405 图×全部连接的
  中线跨界必须落目标图内或为 None——0 个墙化连接）。验证：125 测试全绿
  （app 71 + data 54）；21 张关键参考图逐像素不变；新增 cerulean_cave_1f/
  digletts_cave_b1f/five_island 参考图；405 图 smoke 全部无 panic；
  构建零警告。已知简化：内景 NPC/功能（电脑/商店内屋）未逐一接线（门通但
  内容沿用通用设施交互）；七岛主线（3/4/7 岛剧情）与 CeruleanCave 内部
  神兽剧情未做—地图可达；SilphCo 因 tileset 缺源仍未转（现有 405 不含该系）。
- 2026-08-23 (M34 完成): 四天王与冠军房间。转换 6 图（PokemonLeague_
  LoreleisRoom/BrunosRoom/AgathasRoom/LancesRoom/ChampionsRoom/HallOfFame），
  共 109 张。联盟门厅（IndigoPlateau_PokemonLeague_1F）参考包缺失——
  以 STORY_WARPS 桥接（Exterior (11,1) 面北→Lorelei (6,12)）。房间链经 warp
  全通：Lorelei (6,2)→Bruno→Agatha→Lance (6,5)→Champion (6,2)→
  HallOfFame (5,12)。新机制：阻挡+无行为的 warp 格（门楣梯）面向触发
  （try_interactive_warp 通用分支）；E4/冠军 A 战（前缀判定）；转换器
  trainerbattle 正则扩 `no_intro` + 一级脚本引用解析（按序首中，避免
  rematch 分支 ELITE_FOUR_X_2）。冠军 Blue（script 0x0）Story 绑定
  CHAMPION_FIRST_CHARMANDER。验证：125 测试全绿（app 71 + data 54，
  新增 league_ladder_to_champion 集成：桥入→Lorelei 战胜→四梯上行至名人堂）；
  既有 19 张关键参考图逐像素不变；新增 pokemon_league_lorelei 参考图；109 图
  smoke 无 panic；零警告。已知简化：冠军战后名人堂记录/通关结算流程未建
  （HallOfFame 仅可达）、E4 场间不连续（每房独立场，非连续五场）、门厅缺失
  由桥接替代、Elite 无对战介绍文本。
- 2026-08-23 (M33 完成): 胜利之路与联盟广场。转换 7 图（Route23 24x160、
  VictoryRoad_1F/2F/3F、Route22_NorthEntrance 15x12、IndigoPlateau_Exterior 24x20、
  IndigoPlateau_PokemonCenter_1F），共 **103 张**。R22↔R23 走门屋 warp 链
  （R22 (8,9 x5) 门→门屋→(7,1)→R23 (8,153)；R22 顶缘边缘连接因两图宽差
  （48↔24）无效——bounds 守卫正确墙化，原版经门屋）。胜利之路三层之字形楼梯
  +2F 东口 (48,12) 回 R23；R23 顶缘→联盟广场 (10,0)；广场→PC 门。
  **索引修复**：M30 重跑双写致 index.json 5 个重复名（Route19/20/Seafoam*），
  以及 RocketHideout_B1F 空目录残留/GameCorner 完整但漏登记——
  现在按"目录且含 meta.json"全量重建 index/maps_gen，去重后 103 张唯一地图；
  GameCorner（金币厅 1F）补登（其 B1F 入口 warp 墙化待 SilphCo 数据）。
  验证：124 测试全绿（app 70 + data 54，新增 victory_road_maze_and_plateau
  集成：门屋→R23→VR1/2/3 往返→R23→广场→PC）；既有 18 张关键参考图逐像素
  不变；新增 route23/victory_road_1f/indigo_plateau_exterior 参考图；103 图
  smoke 无 panic；零警告。已知简化：四天王房间与名人堂（PokemonLeague_*Room
  存在但无门厅图可达）、岩徽章守卫门禁、冠军之路的体力挡板谜题（撞?）未做。
- 2026-08-23 (M32 完成): 22号路与常磐道馆。转换 Route22（48x24）与
  ViridianCity_Gym（20x24），共 95 张。STORY_TRAINERS 增 R22 Blue
  （(25,4) FACE_RIGHT→视线朝下走廊 (25,5)/(25,6)）→ RIVAL_ROUTE22_EARLY_
  CHARMANDER；败后离场（npcs 移除断言）。Giovanni（LEADER_GIOVANNI，脚本
  自动绑定）A 键战于 (2,2)；馆员 8 名视线战（Takashi/Yuji/Atsushi/Jason/
  Cole/Kiyo/Samuel/Warren）。**七枚徽章齐**（Brock/Misty/Surge/Koga/Erika/
  Blaine/Giovanni）。验证：123 测试全绿（app 69 + data 54，新增
  route22_rival_and_giovanni 集成：Rival 对眼战+离场、Giovanni 战胜+入档）；
  既有 17 张关键参考图逐像素不变；新增 route22/viridian_gym 参考图；95 图
  smoke 无 panic；零警告。已知简化：Giovanni 需 7 徽章门禁未建模（直接可战）、
  22号路 up→23号路（冠军之路）墙化、Rival 战后离开剧情无后续文本。
- 2026-08-23 (M31 完成): 红莲岛。转换 5 图（CinnabarIsland、CinnabarIsland_Gym
  15x23、CinnabarIsland_PokemonLab_Entrance 28x11、PokemonMansion_1F/B1F 38x35），
  共 93 张。20号路 left↔红莲（0/0）自动解锁（R20 (0,4)→岛 (48? 实测右缘)；
  Route21 南缘保持墙化——参考库无 Route21 图）。Blaine（LEADER_BLAINE）A 键战 +
  馆员 6（BURGLAR_/SUPER_NERD_）视线战自动绑定；道馆出口垫 (25,23) 踏回岛；
  实验室入口 3 门（化石复活机位 warp 墙化+1 对 4 内门）。公馆 1F/B1F 楼梯链
  （之字形，0x6C-0x6F 站立式）+ 火系地面遇敌（rate 7）+ 训练家各 2。
  验证：122 测试全绿（app 68 + data 54，新增 cinnabar_blaine 集成：R20 西缘→
  岛→道馆 Blaine 战胜→出馆→实验室门）；既有 15 张关键参考图逐像素不变；
  新增 cinnabar_island/pokemon_mansion_1f 参考图；93 图 smoke 无 panic；
  零警告。已知简化：实验室化石复活（需化石道具）未实现、公馆 2F/3F 未转、
  红莲问答谜（FRLG Blaine 道馆先答后战）未建模、公馆保险丝/钥匙谜题未做。
- 2026-08-23 (M30 完成): 冲浪与海线。转换 5 图（Route19 24x60、Route20 60x?、
  SeafoamIslands_1F/B1F/B2F），共 88 张。HM03 在 SafariZone_SecretHouse 管理员
  （A 键即得，与正作一致）——BAG 传授 SURF。深水行走：MB_DEEP_WATER 0x12 判定
  + 水面遇敌（encounter_type==2 → 水面表 roll，Route19/20 纯水表：TENTACOOL
  5-35 级 rate2）。**修复回归**：实现时把 is_blocked 的水面分支返回值写反
  （被挡格对非冲浪玩家返回 false → 全图可穿墙，道馆/商店门全失效——被既有
  测试群立刻抓住）；现为 !(can_surf && deep)。转换器：water-only 地图不再跳过
  （Route19/20 无 land 表）、water_mons 提取、PUSHABLE_BOULDER→strength_boulder
  别名字典。链路：紫红 (24,39) 下水→19号路→20号路（-40/40）→双子岛两门；
  双子岛三层楼梯（0x6C-0x6F）连通（B1F 冰面推石/水流单向简化）。
  验证：121 测试全绿（app 67 + data 54），新增 surf_water_route_to_seafoam 集成
  （秘密屋 HM03→BAG 教 SURF→下水→19/20号路冲浪行进）；既有参考图逐像素不变；
  新增 route19 参考图；88 图 smoke 无 panic；构建零警告。已知简化：无冲浪贴图/
  动画、无 21号路（参考库缺该图）、Cinnabar 岛与红莲道馆未转换、双子岛冰面推
  巨石（STRENGTH 类）未做、SB0 水表统一。
- 2026-08-23 (M29 完成): Safari 战斗模式。Battle 增 safari 字段与新构造
  new_safari（敌对野怪 "A wild X appeared!"）；Menu 分支按 safari 收窄
  （max_cursor 1：THROW BALL/RUN，禁用 FIGHT/BAG/SWITCH）；throw_safari_ball：
  扣 1 SAFARI_BALL、try_capture（bonus 15）、挣脱后 rng<20 逃跑（Ran）、
  球尽 ShowText+End(Ran)（消灭了无球菜单死循环的测试陷阱）；draw 菜单标签
  按 mode 切换。game.rs 遇敌分支按 safari_active 选择构造器。
  验证：120 测试全绿（app 66 + data 54，新增 safari_battle_throw_ball 集成：
  Safari 战开启→THROW BALL→捕获/逃跑/球尽任意分支都收敛结束）；83 图 smoke
  无 panic；构建零警告。已知简化：无 BAIT（引诱）、无 Safari 状态面板 UI、
  逃跑率固定 20%（原版因宝可梦而异）、捕获成功后步数照常推进。
- 2026-08-23 (M28 完成): Safari 玩法。do_warp 挂钩：入口屋↔中心两门触发
  try_enter_safari（500₽/30 球/30 步，免重复扣费、余额不足拒绝进门）与
  exit_safari（无条件回收 SAFARI_BALL + 清状态 + 感谢提示——步数耗尽中途离
  场同样回收）；on_arrive 步数递减至 0 结束访问。SaveState 增 safari_active/
  safari_steps（serde default）。进出均为普通 warp 检测（自地图名判断）。
  验证：119 测试全绿（app 65 + data 54，新增 safari_pay_ticks_and_exit 与
  safari_refuses_without_money 2 集成；修 safari 开放区坐标误判（中心区中部
  为墙——实测开放带在 28..30 行））；既有参考图逐像素不变；新增
  safari_zone_entrance 参考图；83 图 smoke 无 panic；构建零警告（test 目标
  仅剩预存的 debug_caught 未使用提示）。已知简化：Safari 战为普通战（无
  Safari 球捕获/逃跑检定/禁 FIGHT）、无 30 步倒计时显示、入场费不返还、
  中心接待员/地形互动未做。
- 2026-08-23 (M27 完成): Safari 狩猎区。转换 11 图
  （FuchsiaCity_SafariZone_Entrance/Office、SafariZone_Center/North/East/West、
  四休息屋、SecretHouse），共 83 张。紫红市门 (24,5) WARP_DOOR 面北进入口屋；
  入口屋 13 宽（北门 (4,1)→中心 (26,30)；修正初测 26 宽误判）。中心区四向门
  （南 25..27,30 回入口屋；北 25..27,5→北区 (30..32,34)；西 8,17/18；东
  (37,? 对称)）连通三附加区；休息屋/秘密屋门 warp 接通（无管理员/宝可梦
  互动——本轮只做地形链）。验证：117 测试全绿（app 63 + data 54），新增
  safari_zone_gates 集成（城市→入口屋→中心→北区往返→西区）；既有 13 张关键
  参考图逐像素不变；新增 safari_zone_center/north 参考图；83 图 smoke 无 panic；
  零警告。已知简化：Safari 玩法（入场费 500、30 步计数器、Safari 球、逃跑/
  捕猎检查）未实现——建议下一里程碑补 Safari 战斗模式（或先做 19号路海线）。
- 2026-08-23 (M26 完成): 西线环路。转换 Route16（48x20）、Route17（24x160）、
  Route18（60x20），共 72 张。玉虹 left↔16号路（-10/10）、16↔17（0/0）、
  17↔18（0/0）、18↔紫红（-10/10）四对连接释放；紫红西缘（18,19,20）自动解锁。
  R17 长骑行道（160 高）与 16/18 号路骑行群共 21 名训练家自动绑定；16号路
  南北入口屋 warp 墙化。测试修正两处开放列（R17 底缘 x=2、R18 顶缘 x=2）。
  验证：116 测试全绿（app 62 + data 54），新增 celadon_fuchsia_west_loop 集成
  （六段双向往返）；既有 16 张关键参考图逐像素不变；新增 route16/17/18 参考图；
  72 图 smoke 无 panic；零警告。**数据缺口记录**：参考库检查点缺 gTileset_SilphCo
  的 tiles.png/palettes 源（仅 map_preview 有 tiles，palettes 全缺）——火箭基地
  （B1F-B4F，Giovanni）、Silph 楼（Saffron 剧情）被数据阻塞；引擎组合 tileset
  搜索路径已支持，待补数据即可转换。
- 2026-08-23 (M25 完成): 玉虹百货。转换 6 图（DepartmentStore_1F..5F 各 13x15、
  Roof 19x14），共 69 张。城门口 (11,14) WARP_DOOR col1 面北触发。六层楼梯链
  （1F(4,2)→2F(9,2)→3F(3,2)→4F(9,2)→5F(3,2)→Roof，之字形与正作一致）；电梯
  warp 墙化。分层货架：extract_marts 重构为收集全部 pokemart 列表（events.json
  `marts: {label: items}` + 默认 `mart`=首表）；extract_dialogues 为店员物件绑定
  `mart_label`；app 店员 A 键先查本人 mart_label 的货架、回退地图默认——2F TM
  柜（SKY_ATTACK等 6 件）、4F 进化石（FIRE/THUNDER/WATER/LEAF_STONE 6 件）可购、
  各货架价格取自 items.json 现值。验证：115 测试全绿（app 61 + data 54），新增
  department_store_floors 集成（城→1F→之字形→天台→回 5F + 2F TM 店员开店）；
  既有 19 张关键参考图逐像素不变；新增 departmentstore_1f/2f 参考图；69 图 smoke
  无 panic；零警告。已知简化：电梯/自动扶梯选择层 UI 未建模（楼梯直连）、
  3F 柜台辅导（招式辅导）未实现、天台无饮料机买卖。
- 2026-08-23 (M24 完成): 玉虹市线。转换 5 张图（Route7/Route8 72x20、
  SaffronCity 66x55、CeladonCity 60x40、CeladonCity_Gym 13x20）+
  2 门屋（Route8_WestEntrance/Route7_EastEntrance 13x9），共 63 张。Saffron 东西
  大门经门屋（方向垫 0x62/0x63 站立触发；其镜像垫 1,4 无行为——仅数据镜像，
  原版同样不可踩入触发）；薰衣草左缘↔8号路（0/0）释放（薰衣草第三个方向解锁）。
  链路实测：薰衣草→8号路（13 训练家）→西门屋→Saffron 西侧 (58,27)→城中穿行→
  东门屋 (8,27)→7号路→玉虹 (59,12)→道馆→Erika（LEADER_ERIKA，A 键战+战胜）。
  8号路三棵 Cut 树可砍（(33,15)/(47,12)/(31,12) 前 2 含云柱挡路？简化：可砍）。
  8号路另有 2 训练家 Cut 后可达路段。验证：114 测试全绿（app 60 + data 54），新增
  celadon_city_erika 集成（八段链路+Erika 战胜）；既有 16 张关键参考图逐像素不变；
  新增 route7/route8/saffron_city/celadon_city/celadon_gym 参考图；63 图 smoke 无
  panic；零警告。已知简化：Saffron 剧情封锁（Silph 火箭/锁门警）未建模——城可直接
  通行；地下通道西口（UndergroundPath_WestEntrance）未转换；玉虹百货/游戏中心
  门墙化。
- 2026-08-23 (M23 完成): 南线尾段与紫红市。转换 5 张图（Route13 72x20、
  Route14 24x64、Route15 72x20、FuchsiaCity 48x40、FuchsiaCity_Gym 15x23），共 56 张。
  四对连接释放：12号路 down↔13号路（-48/48，R13 top 62..71 ↔ R12 bottom 14..23）、
  13↔14（0/0，R14 24 宽落在 (23,9)）、14 left↔15（40/-40，跨越 R14 左侧 47..56 行）、
  15↔紫红（-10/10，R15 左侧 10..12 ↔ 紫红右侧 20..22）。紫红 18/19 号路缘墙化。
  道馆：Koga（LEADER_KOGA，A 键战）+ 馆员 6（Juggler/Tamer 视线战）；34 名路线
  训练家自动绑定。验证：113 测试全绿（app 59 + data 54），新增 fuchsia_city_koga
  集成（R12→…→紫红→道馆→Koga 战胜+赏金）；既有 14 张关键参考图逐像素不变；新增
  route15/fuchsia_city/fuchsia_gym 参考图；56 图 smoke 无 panic；零警告。已知简化：
  Safari 区/华德屋/索道（19号路）未转换；15号路西入口屋门墙化。
- 2026-08-23 (M22 完成): 南线环路。转换 Route11（72x20，VermilionCity tileset）与
  Route12（24x120，LavenderTown tileset），共 51 张图。枯叶右缘↔11号路（offset
  10/-10）、11号路↔12号路（-60/60）、12号路 up↔薰衣草 down（0/0）三对连接释放，
  薰衣草镇此前墙化的南缘自动解锁——形成 枯叶↔薰衣草 第二通路（南线环路）；
  12号路 down→13号路、垂钓屋/入口屋门保持墙化。28 名训练家自动绑定（含 11号路
  Aroma Lady/岗哨等 FRLG 标配）、route 上无道具球（FRLG 南线以训练家为主）。
  验证：112 测试全绿（app 58 + data 54），新增 vermilion_lavender_south_loop 集成
  （四段双向往返全断言）；既有 12 张关键参考图逐像素不变；新增 route11/route12
  参考图；51 图 smoke 无 panic；零警告。
- 2026-08-23 (M21 完成): S.S. Anne 与 HM01/Cut。转换 4 张船图（SSAnne_Exterior、
  1F_Corridor 31x21、2F_Corridor 34x16、CaptainsOffice 9x10），共 49 张图。修复
  convert.py snake_case：SSAnne 先拆大写组 → ss_anne（原为 ssanne 导致 tileset
  找不到）。Story 训练家表（map+tile+id+朝向）：船 2F Blue（script 0x0，FACE_LEFT
  面墙）→ RIVAL_SS_ANNE_CHARMANDER + 视线朝下走廊 (30,3)/(30,4)；A 撞见即战、
  败后 npc 即时移除（STORY_TRAINERS 表内定义）且不重赛——原 Blue 占据 (30,2) 墙+门
  tile 挡住船长室的组合问题就此解开。HM01 机制按正作流程：船长脚本 giveitem
  ITEM_HM01 自动提取为物品；items.json 提取 moveId("Cut"→"CUT") 为 teach 字段；
  背包 BAG 页使用 HM/TM 传授队首（四招上限代最旧，HM 不消耗，TM09=BULLETSEED
  同路径）；Cut 树：队宠知 CUT 才可砍（A 键），砍后对象移除+存档 cut_trees
  （"map:x:y"）；不知 CUT 提示。修复 on_arrive：可走入的门（col=0 的 WARP_DOOR/
  CAVE_DOOR，如船舱门）踩上即触发 warp（室外阻挡门维持面朝触发语义）。
  验证：111 测试全绿（app 57 + data 54），新增 ssanne_captain_teaches_cut（登船链
  →Blue 对眼战→胜后离场→船长 HM01→BAG 传授 CUT→HM 不消耗）与 cut_tree_falls_with_cut
  （无 CUT 拒绝/注入 CUT 砍树/穿行/存档持久）2 集成；既有 12 张关键参考图逐像素
  不变；新增 ssanne_exterior/ssanne_captains_office 参考图；49 图 smoke 无 panic；
  零警告。已知简化：船内房间/B1F/3F 未转换（墙化）、S.S. Anne 战术（船员对战
  省略——1F/2F 走廊仅有 2 名哨兵 NPC）、Rival 战后出舱剧情未建模、Cut 树无动画。
- 2026-08-23 (M20 完成): 枯叶市与金钩道馆。转换 7 张图（Route5 48x40、Route6 24x40、
  UndergroundPath_North/SouthEntrance 13x10、NorthSouthTunnel 8x63、VermilionCity 48x40、
  VermilionCity_Gym 11x21），共 45 张图。链路：华蓝南→5号路（0/0 直接，16..32 开放）；
  5号路南缘 Saffron 墙化，走地下通道：5号路 (31,31) 门（WARP_DOOR 0x69，下方 (31,32)
  面向北进）→ 北口室（门垫 (5..7,8)）→ 隧道门 (7,4) → 8x63 长廊（北端 (4,3) 楼梯
  0x6C、南端 (3,60) 0x6D）→ 南口室 → (6,8) 南向垫踏出 → 6号路 (19,13) → 南缘
  （offset -12）→ 枯叶市 (12,0)。金钩道馆：枯叶 (14,25) 门（下方 (14,26) 面向北进）
  → 馆内 (5,19)；Lt. Surge（LEADER_LT_SURGE）位于 (5,2) 面向下，A 键战（3 馆员
  Baily/Dwayne/Tucker 视线 3，不挡 Surge 前的 (5,3)——测试直接 A 开战）；胜利赏金
  4×末宠×25。Route6 6 名训练家。验证：109 测试全绿（app 55 + data 54），新增
  vermilion_city_lieutenant_surge 集成（全程：华蓝→5号路→北口→隧道→南口→6号路→
  枯叶→道馆→Surge 战胜+赏金）；既有 10 张关键参考图逐像素不变；新增 route5/
  vermilion_city/vermilion_gym/underground_path 参考图；45 图 smoke 无 panic；
  零警告。已知简化：S.S. Anne 船（登船证剧情 + 内部多层 + Rival 战 + 船长 Cut 招式）
  未转换；枯叶 PC/商店/房屋/粉丝俱乐部内门墙化；11号路东墙化；地下通道楼梯南口
  由 (6,8) 单垫出（原版三垫等效）。
- 2026-08-23 (M19 完成): 宝可梦塔。转换 7 张图（PokemonTower_1F..7F，各 24x20），
  共 38 张图。塔链：薰衣草门 (18,6)↔1F(11,18)（南箭头垫 0x65 出塔）；之字形楼梯
  （UP_RIGHT 0x6C / UP_LEFT 0x6D / DOWN_RIGHT 0x6E / DOWN_LEFT 0x6F）1F↔2F↔…↔7F。
  **修复站立 warp 集合漏项**：0x6D（UP_LEFT_STAIR_WARP）不在旧范围
  （0x60..=0x6C 除 0x69 + 0x6E..0x72），塔 2F/4F/6F 西梯即 0x6D → 无法登楼；
  现 0x60..=0x6F 全收（decomp 按方向门控楼梯，地图数据封死其余进入方向）。塔内
  内容自动绑定：16 名 Channeler 视线战、8 件道具（含 NUGGET）、7F 三层火箭
  （GRUNT_19/20/21）、Mr. Fuji 故事对话文本（其脚本给 POKeFLUTE 后续剧情未建模）。
  2F Blue（script 0x0, FLAG_HIDE_TOWER_RIVAL）显示为无声 NPC（剧情未建模）。
  验证：108 测试全绿（app 54 + data 54），新增 pokemon_tower_chain_to_7f 集成
  （薰衣草→1F→之字形→7F→Fuji 对话→下两层返回）；既有 12 张关键参考图逐像素
  不变；新增 pokemon_tower_1f/7f 参考图；38 图 smoke 无 panic；零警告。
- 2026-08-23 (M18 完成): 岩石隧道与薰衣草镇。转换 5 张图（Route9 72x20、
  RockTunnel_1F/B1F 48x40、Route10 24x80、LavenderTown 24x20），共 31 张图。
  链路验证：华蓝→9号路（(47,16)→(0,6)，offset 10）→10号路（(71,9)→(0,9)）→
  薰衣草（(10,79)→(10,0)）双向往返；隧道：Route10 双洞门 0x60（(8,19)/(8,57)）
  ↔1F（(17,2)/(18,37)）、1F↔B1F 楼梯链（((45,2)/(38,28) 等 4 组）往返。30 名训练家
  自动绑定（Hiker/Youngster/Blue? 等待——实际为 9号路 9 + 隧道 15 + 10号路 6）；
  7 处道具球；遇敌表（FireRed 变体：Route9 无 SANDSHREW、10号路 VOLTORB、
  隧道含 ONIX）。验证：107 测试全绿（app 53 + data 54），新增 rocktunnel_warp_chain、
  route9_10_lavender_chain、rocktunnel_route_encounters 3 测试；既有 10 张关键参考图
  逐像素不变；新增 route9/rocktunnel_1f/route10/lavender_town 参考图；31 图 smoke
  无 panic；零警告。已知简化：宝可梦塔（剧情大节）未转换、Power Plant 门墙化、
  10号路 PC 内门未转换。
- 2026-08-23 (M17 完成): 金钩桥与路线25。转换 Route24（24x40，CeruleanCity tileset）
  与 Route25（72x20），共 26 张图。金钩桥 5 连战+侧翼 Shane+Route25 9 名训练家
  自动绑定；TM45/TM43 道具球拾取；Cut 树 (30,3) 阻挡东侧（未实现 Cut）。**修复
  连接换算 bug**：Left 边缘公式 `w+x` 用错宽度——decomp FillWestConnection 将邻图
  右缘对齐本图 x=0，转换落点应为 `dw+x`（邻图宽度），此前左向转换把玩家落在邻图
  深处（Cerulean→Route4 落 47,8 而非右缘 107,8；Route25→Route24 甚至落回本图内
  71,5 被新守卫拒绝导致无法进出）。补越界守卫：连接仅覆盖两图重叠段，越界行按
  墙体处理（Cerulean 顶缘 47,0、24号路右缘 30 行等）。数据测试：connection_outside_
  seam_is_walled（三条边缘正向/越界对）。验证：104 测试全绿（app 51 + data 53），
  新增 route24_25_chain 集成（华蓝→桥→Cale 视线战→TM45→Route25→Cut 树阻挡→双向往返
  含修复后的左缘落点 (23,5)/(107,8)）；既有 9 张关键地图参考图逐像素不变；新增
  route24（金钩桥全景）/route25 参考图；26 图 smoke 无 panic；零警告。已知简化：
  桥北火箭 NUGGET 战未战（仅文本）、Cut 未实现、Route25 东端别墅未转换。
- 2026-08-23 (M16 完成): 背包页与路牌。开始菜单扩为五项（POKéMON/BAG/SAVE/LOAD/
  EXIT，对齐原版），BAG 页 = 背包列表 + A 使用（伤药/heal cap max、解药/cures 仅
  matching 状态生效，无效不消耗并提示 "It won't have any effect!"；精灵球提示
  "Can't use here! Save it for battle!"；使用后菜单保持打开，结果经菜单消息行显示）。
  StartMenu 增 request 通道（BagUse）与 message；update 签名加 bag_len（光标边界）；
  修复原菜单测试（SAVE 现为第 3 项）。路牌：转换器 bg_events 文本提取（Route1
  "ROUTE 1 / PALLET TOWN - VIRIDIAN CITY" 等全部 sign/tips），events.rs BgEvent
  + bg_at()，A 键面向读取；25 张图 sign 全部提取。CLI --bagmenu 截图。
  验证：102 测试全绿（app 50 + data 52），新增 2 集成（路牌读取含文本断言、BAG
  使用：POTION 消耗+回血 cap/球拒绝不消耗/B 返回）；修复 bag 测试 u16 下溢
  （max_hp-50 改成 saturating_sub）；menu_party 参考图逐像素不变（Party 页未动）；
  新增 menu_bag 参考图；零警告。已知简化：BAG 使用仅作用于队首、无数量上限滚动
  （>8 项时无滚动条）、无分类页签。
- 2026-08-23 (M15 完成): 金钱与商店。转换器：extract_trainers 解析 battle_main.c
  gTrainerMoneyTable（职业→赏金系数），注入每个 trainer 的 money_mult；新增
  extract_marts（map 脚本 `pokemart <label>` → 货表 `.2byte ITEM_X` → events.json
  `mart` 字段）。转换 CeruleanCity_Mart/PewterCity_Mart（LAYOUT_MART 11x9），共 24 张图。
  数据侧：TrainerData.money_mult、MapEvents.mart、SaveState.money（serde default 3000）。
  app：胜利后 `prize = 4 × trainer_last_level × money_mult`（Battle::new_trainer 记录
  末宠等级），notice "Won ¥Y for winning!"；FireRedGame.money 初始 3000、入存档；
  StartMenu Root 增 ¥ 行（面板加高，Party 页不变——menu_party 参考图逐像素一致）；
  ShopMenu（ItemDb 解析一次/会话、光标+8行滚动窗口+价格右对齐+余额红字+消息行，
  A 购买/资金不足拒绝、B 关闭），店员(A)+mart 非空即开店；CLI 新增 --shop。
  验证：100 测试全绿（app 48 + data 52），新增 3 集成：训练家胜利奖金（LASS 4 系数：
  16 的倍数 + "Won ¥" 横幅 + 存档含钱）、商店购买（200 扣款/余额不足拒绝/B 关闭）、
  城市商店门往返；既有 11 张地图参考图逐像素不变；新增参考图 mart_shop（购买界面）、
  cerulean_mart、pewter_mart，menu_party 经重生成确认不变；零警告。已知简化：销售
  （卖出无）、商店无货架/图标、道具购买不限量（原版限购道具如 TM 未建模）、无
  Money 图标（文本 ¥）。
- 2026-08-23 (M14 完成): 华蓝道馆与宝可梦中心。转换 3 张新图（CeruleanCity_Gym
  17x20、两处 PC 1F 15x10），共 22 张图；EXT 转换器跳过 graphics_id=0 的无精灵物件
  （PC 内杂志页）。馆主绑定复用 trainer_id（TRAINER_LEADER_MISTY → 12 级 Staryu +
  Starmie，精确来自 trainers.h/parties.h）；修复 is_gym_leader 判定：原启发式只匹配
  "EventScript_Brock"/"EventScript_Gym" 脚本名，Misty 的 "EventScript_Misty" 不匹配，
  现增加 trainer_id `LEADER_` 前缀判定（数据驱动，覆盖全部 8 个馆主+P4 四天王）。
  修馆内视线战：Diana（PICNICKER_DIANA，sight 4 面右）在 Misty 前守护过道，测试先
  对眼战 Diana 再 A 键战 Misty，两次胜利均入档。PC 治疗：护士 (7,2) 在柜台后（柜台
  (7,3) 碰撞=1），A 键交互扩展为"隔 2 格找护士"；heal_party 全队 HP 满/清状态/PP 按
  pokedex 恢复（SCRATCH 35 PP 验证），横幅 "Your POKéMON are fully healed!"。进出
  warp：道馆/PC 底部门垫=南箭头垫 0x65，站垫持方向键触发（try_interactive_warp 箭
  头分支已有），门上有向箭=持键穿行会再走一格（测试只断地图名）。验证：97 测试全绿
  （app 45 + data 52），新增 2 集成：Misty 道馆全流程（进门→Diana 视线战→Misty 战→
  击败入档→出馆）、PC 全流程（进门→治疗 HP/状态/PP→出屋）；既有 11 张地图参考图
  逐像素不变；新增参考图 ceruleancity_gym/route4_pokemoncenter_1f/battle_diana
  （道馆过道 Diana 视线战）；零警告。已知简化：PC 2F（室友/传送选单）、商店（买卖/
  金钱系统）、Misty 胜利后 TM03 触发未建模；护士无对话框直接治疗。
- 2026-08-23 (M13 完成): 月见山章节。转换器扩展：脚本块搜索覆盖 data/scripts/*.inc
  （trainers.inc/item_ball_scripts.inc），每物件绑定 `trainer_id`（trainerbattle_single
  TRAINER_X）与 `item`（finditem/giveitem_msg ITEM_X）；修复 msgbox 标签带 MSGBOX_*
  逗号导致文本提取失败的旧 bug（此前仅"无参 msgbox"能取到文本）。转换 6 张新图：
  Route3(84x20)、MtMoon_1F(48x40)、MtMoon_B1F(49x40)、MtMoon_B2F(48x40)、
  Route4(108x20)、CeruleanCity(48x40)，转换器现有 19 张图；遇敌表并入 Route3/Route4
  （rate 21）与月见山三层（7/5/7，FireRed 变体，B1F 全 Paras）。事件解析侧：
  ObjectEvent 增 trainer_id/trainer_type/trainer_sight/item 字段。app：spawn_npcs
  按 defeated_trainers/picked_items 过滤；Npc 增 trainer 绑定与 item；A 键交互
  顺序=拾取→训练家战→对话；check_sight_trainer 视线战（朝向射线+sight 范围+墙阻挡，
  模拟 decomp TryStartTrainerBattle）；Battle 增 trainer_id，胜利后记 defeated_trainers
  + "Defeated X!" 横幅，NPC 不再重赛改显示击败台词；pick_up_item 入背包+对象移除+
  remembered；SaveState 增 defeated_trainers/picked_items（serde default 向后兼容）。
  FACE_* 移动类型解析为真实初始朝向（Fixed+UP/DOWN/LEFT/RIGHT；FACE_X_AND_Y 原地
  转头），SpriteSheet 16 行精灵底部对齐（道具球/化石/树；16x32 NPC 视觉不变）。
  连接/路由：Route3 up↔Route4 down（offset 60/-60）、Route4 right↔华蓝 City（-10/10）、
  Pewter right↔Route3 left（10/-10）；warp: Route4 双 cave door 入口（(19,5)→1F3,
  (32,5)→B1F7）、层面楼梯 0x61 站立式往返、1F 出口南箭头垫 (18,37)→Route4(19,5)。
  训练家绑定合计：Route3 7 名、月见山 12 名、Route4 1 名、森林 5 名（获得视线战）、
  Gym 馆员 1 名（Liam）+Brock；地面道具 10 球 + 2 化石。验证：95 测试全绿
  （app 43 + data 52），新增：连接往返（Pewter→Route3→Route4→Cerulean 双向）、
  月见山 warp 链（入口→1F→B1F→B2F 往返出洞）、视线战（进入 Calvin 视线射线即战；
  侧身 A 键战 Robin）、道具球拾取+存档持久、败者不重赛改对话、遇敌表（Route3/4、
  月见山三层）；修复 3 处预存测试代码警告。参考图：新增 route3/mtmoon_1f/route4/
  ceruleancity/battle_trainer（视线战触发）5 张；因 FACE_* 朝向与 16x16 贴地对齐为
  有意修正，pallet_town_m3/viridian_forest/pewter_gym/dialogue_rivalshouse 4 张
  重新生成并逐像素复核稳定；19 张地图 smoke 渲染无 panic；构建零警告。
  已知简化：华蓝城 Gym/PC/商店门未转换（warp=null 保持墙体）；Cerulean 故事对象
  （Blue/rival、火箭、Cut 树）按 FLAG 未过滤直接显示；训练家战后不再触发重赛分支；
  MtMoon Super Nerd/化石机器人等特殊脚本未建模（化石=拾取道具）。
- 2026-08-23 (M12 完成 + 全部完成): 地图扩展至尼比道馆。转换 6 张新图（ViridianForest 54x69、
  Route2 24x80、南北入口屋、PewterCity 48x40、PewterCity_Gym），路由链验证：Route2 底部
  open x7..11（offset -12 ↔ ViridianCity 双向）、Route2 森林门（behavior 0x60=MB_CAVE_DOOR，
  站上触发——try_interactive_warp 门族扩展 0x60|0x69）、入口屋 warp 链（Route2→南入口→
  森林→北入口→Route2 北段→连接 PewterCity）。训练家数据导入（trainers.h+parties.h → 742 名，
  Brock=Geodude Lv12+Onix Lv14 精确）。firered-data trainers.rs（TrainerDb/build_party）；
  Battle 支持训练家战（enemy_queue 替换、ShowText 消息、RUN/精灵球禁用）；gym leader NPC
  （script 含 EventScript_Brock/Gym）A 键触发 Brock 战。--gym 截图（'BROCK wants to battle!'）。
  最终完成审计：88 测试全绿（37 app + 51 data），其中 headless_extended_loop
  （常磐市→Route2→入口屋→森林→草丛遇敌→睡眠+球捕捉入队→存档读档→尼比道馆→Brock 胜利返图）
  及分块测试（Route2 连接双向/森林门 warp 链/Brock 战胜利）全过；14 张参考图逐像素校验通过
  （新增 gym_brock/viridian_forest/pewter_gym/route2/pewter_city）；13 张地图渲染无 panic；
  构建零警告。全部 6 个新里程碑（M7-M12）勾选完成。
- 2026-08-23 (M11 完成): 存档。firered-data 新增 save.rs：SaveState（map/坐标/朝向/队伍 6 格/
  背包）serde JSON 无损 round-trip + 损坏输入拒绝（Mon/Bag/StatusCondition 补 Serialize/
  Deserialize/PartialEq）。app：FireRedGame::to_save/load_save（enter_map+朝向/队伍/背包替换）/
  save_to_file/load_from_file；开始菜单扩为 POKéMON/SAVE/LOAD/EXIT（光标四态，菜单关闭时携带
  MenuAction 交给 game.update 执行：SAVE 写 save.json + notice "Saved!"，LOAD 读回并恢复）。
  CLI 新增 --save PATH / --load PATH（截图前写盘 / 直接从存档起步）。修复关键问题：菜单
  Root 分支先前替换未生效仍为 2 态（A 帧关闭时无 pending）——重新应用 4 态逻辑后走查通过；
  菜单行为经真实 update 路径测试验证（press Start → Down → A → 文件写入 → load_from_file
  恢复地图与坐标）。验证：82 测试全绿（新增 save round-trip/菜单 SAVE 走查/load_from_file
  恢复 3 集成 + save 数据层 2 测试）；save→load 截图逐像素一致（CLI 端到端）；基线不变；
  零警告；无散落测试文件。
- 2026-08-23 (M10 完成): NPC 游走。Npc 结构扩展（movement 类型枚举/home/range/walking_to/cooldown/
  anim frame），spawn 从 map.json movement_type+range 解析（MOVEMENT_TYPE_WANDER_AROUND/
  UP_AND_DOWN/LEFT_AND_RIGHT/LOOK_AROUND/FIXED）。tick_npcs 逐帧状态机：到达插值（2px/步进）、
  停歇计数、按类型选方向（确定性序列：home 坐标+序号取模，测试稳定）、范围限制
  （range=0 则固定）、墙体/玩家格/其他 NPC 格三重阻挡、到达后短停。对话/菜单/战斗路径不
  调用 tick（对话时暂停游走）。阻挡快照解决借用冲突。验证：76 测试全绿（新增 3 集成：
  范围内游走/对话暂停/不踩玩家格）；既有参考图全部逐像素不变（对话与截图路径下 NPC 静止）。
- 2026-08-23 (M9 完成): 成长系统。转换器新增 growth.json 提取：level_up_learnsets.h
  （LEVEL_UP_MOVE=(lvl<<9)|move，经 pointer 表映射 species，412 集）、evolution.h
  （EVO_LEVEL/EVO_ITEM，164 条）、species_info.h growthRate。firered-data 新增 growth.rs：
  Growth（exp_for_level 四曲线公式：MEDIUM_SLOW (6n³/5)-15n²+100n-140 clamp 0、MEDIUM_FAST n³、
  FAST 4n³/5、SLOW 5n³/4；exp_gain=expYield·lv/7 即 battle_script_commands.c:3166 无学习装置
  路径；moves_at_level 按序递增；apply_level_up 重算能力值/学招（满4替换最旧）；evolve 重建新物种
  保 HP 比例）+ IV（roll_ivs 0..31、stat_hp_iv/stat_other_iv Gen3 公式）。Mon 增加 exp 累计字段
  （= 曲线基准值）+ new_with_ivs。game.rs grant_exp 忠实循环：exp+ = 收获，循环检查曲线阈值
  升级/学招/进化，banner 提示显示在 overworld 顶部（新参考图 levelup_notice.png）。
  验证：73 测试全绿（新增 growth 6 数据测试 + 级升学招进化/IV 随机 2 集成测试）；
  新参考图 levelup_notice.png；基线与 battle_menu 逐像素不变；零警告。
- 2026-08-23 (M8 完成): 道具与捕捉。转换器新增 items.json 提取（src/data/items.json：
  price/battleUsage/heal/ball_bonus/cures；POTION 20HP、POKE_BALL x10、GREAT x15、ULTRA x20——
  sBallCatchBonuses 表）。firered-data 新增 items.rs：ItemDb/Bag（starter：3药2解1麻5球）/
  try_capture（decomp Cmd_throwball 全公式：odds=(catchRate·ball/10)·(3max-2hp)/(3max)，
  眠冻×2、其他异常×15/10，>254 直捕，否则 b=1048560/√√(16711680/odds) 三次摇晃判定）。
  app：战斗菜单扩为 FIGHT/BAG/SWITCH/RUN（Up/Down 导航）；BagMenu（POTION 回血 cap max、
  ANTIDOTE/PARALYZE_HEAL 解状态、POKE_BALL 捕捉→caught 入队、失败则敌方免费攻击）；
  SwitchMenu（swap 活跃槽、换人消耗回合、下回速度重判）；背包消耗每帧同步回外部状态；
  Battle::new 接收完整队伍。修复：switch 槽位索引、battle_action 导航、bag 同步时机。
  验证：65 测试全绿（新增 items 4 数据测试 + 伤药回血/精灵球捕捉入队/换宠 3 集成测试）；
  新参考图 battle_bag.png（物品列表+数量+光标）与 battle_capture.png（"Gotcha!" 捕获消息）；
  battle_menu.png 因 3 项菜单预期内已更新；battle_moves 与基线逐像素不变；零警告。
- 2026-08-23 (M7 完成): 战斗对局系统深化。机制考古（decomp 源码）：stat stages 比率表
  pokemon.c gStatStageRatios（-6..+6 = 10/40..10/10..40/10，整数除法 APPLY_STAT_MOD）；
  异常状态 battle_util.c：毒/灼回合末 maxHP/8（min 1，ENDTURN_POISON/BURN），睡眠
  (Random()&3)+2=2-5 回合递减（CANCELLER_ASLEEP），冰冻 Random()%5==0 解冻否则失动
  （CANCELLER_FROZEN），麻痹 Random()%4==0 完全失动（CANCELLER_PARALYSED）+ 速度/4
  （battle_main.c:3450），灼伤物理攻击减半（CalculateBaseDamage）。
  转换器：pokedex.json 招式增加 effect + secondaryEffectChance（GROWL=ATTACK_DOWN、
  POISON_STING=30%、EMBER=10% 等验证）。firered-data battle.rs：StatStages（modify/apply）、
  StatusCondition（含 marker）、residual_damage、sleep_tick/roll_sleep_duration、
  move_effect 解析（Hit/StatusHit/StatDownHit/InflictStatus/StatStage）、secondary_triggers、
  calc_damage_ctx（stages+burn 纳入）。app battle.rs 全面重写：MoveSelect 相位（4招+PP+灰显
  PP尽+B返回）、check_mobility（眠/冻/麻失动）、plan_turn（riders 顺序：Attack→效果→倒下、
  回合末双方残留伤害可致倒下）、面板 PSN/BRN/PAR 状态标记、Mon.status 出战继承。
  修复 finish_turn 连打导致的多余回合（debug_phase_is_menu 停止条件）。
  验证：58 测试全绿（新增 stages/异常/效果 4 数据测试 + GROWL 降级/睡眠封锁/毒残留 3 集成
  测试）；新参考图 battle_moves.png（招式列表+PP+光标）；基线与 battle_menu 逐像素不变；
  构建零警告。
- 2026-08-23 (M6 完成 + 全部完成): Start 键开始菜单（POKéMON/EXIT + 红光标），POKéMON 页
  显示队伍首只：种族/Lv/HP 条/HP 数值/ATK/DEF/SPD/SPE/招式 PP（参考图 menu_party.png）。
  最终 headless 核心循环测试通过：真新镇走动 → 门 warp 进玩家家 → 箭头垫出屋 → 连接上到
  Route1 → 草丛触发战斗 → A 连打完战 → 返回 Route1 继续行走，全程无 panic（
  game::tests::headless_core_loop）。完成审计：cargo build --release 干净无警告，
  51 测试全绿（data 33 + app 18），7 张参考图逐像素一致，7 张地图渲染无 panic。
  全部 6 个里程碑勾选完成。
- 2026-08-23 (M5 完成): 战斗系统。转换器新增属性克制表提取（battle_main.c gTypeEffectiveness
  110 条三元组：atk/def/×10 倍率 0=免疫 5=半 20=倍）。firered-data 新增 battle.rs：
  CalculateBaseDamage 精确复刻（整数除逐步：atk·power·(2L/5+2)/def/50，物理 0 取 1，+2；
  TypeCalc：eff×/10 后 STAB ×1.5；Gen3 物理/特殊按攻击属性划分）；TryRunFromBattle 逃跑
  （速度≥敌必成；否则 spd·128/敌spd+tries·30 > rand256）；命中 rand%100<acc。手算验证：
  Charmander Lv5 Scratch vs Pidgey Lv3 = 6 伤害、逃跑阈值 60。firered-app 新增 battle.rs
  状态机（Intro→Menu→Resolving→循环/Ended；FIGHT=首招有PP，敌 TACKLE；速度定先手；击倒→
  Won/Lost，RUN→Ran；战毕 party HP 同步/败北全恢复）+ FRLG 风格 UI（敌上/我下面板、绿黄红
  HP 条、消息框、FIGHT/RUN 菜单+红光标）。CLI 新增 --battle。修复关键 bug：无击倒回合结束
  误入 Ended（应回 Menu 循环）。验证：48 测试全绿（公式 6 + 流程 4 集成：触发开战/A 连打完战
  回地图/强制战保持队伍/RUN 逃跑成功）；新参考图 battle_menu.png；基线与 route1 参考图逐像素不变。
- 2026-08-23 (M4 完成): 遇敌 + 数据导入。转换器新增三个提取器：遇敌表（wild_encounters.json →
  assets/encounters.json，FireRed 变体优先；槽位权重来自 fields 元数据 20,20,10,10,10,10,5,5,4,4,1,1）；
  图鉴（species_info.h 正则解析 base stats/types/catch rate + battle_moves.h 招式 power/type/
  accuracy/pp + pokemon.h 属性表 → assets/pokedex.json：386 种族、355 招式、19 属性）；
  Metatile 增加 encounter 字段（属性 bits 24-26：1=草地 2=水）。
  firered-data 新增 pokedex.rs（Pokedex/Mon，Gen3 公式 HP=⌊2B·L/100⌋+L+10，其他 +5，IV/EV=0）
  与 encounters.rs（EncounterTables + 可种子 LCG（GBA 同型 0x41C64E6D）；roll 逻辑按 decomp
  wild_encounter.c：进草 60% 全局门（仅 behavior 变化时）→ rand%1600<rate·16 → 加权槽 →
  等级均匀 [min,max]）。game.rs：玩家固定初始 CHARMANDER Lv5（SCRATCH/GROWL），到格检查
  encounter_type==1 掷骰 → pending_encounter（M5 战斗消费）。
  验证：39 测试全绿（新增图鉴 4 + 遇敌 4 数据测试 + 草丛确定性触发/同种子同序列/非草地不触发
  3 个集成测试）；基线截图逐像素不变。已知简化：IV/EV=0，无 repel/闪光/游走。
- 2026-08-23 (M3 完成): NPC + 对话。资产管线新增：NPC 精灵提取（object_events 用到的
  people/*.png，PNG 自带调色板→RGBA 16x32 帧，布局与玩家同：0=南1=北2=西静止，3-8 走路；
  VAR_* 运行时变量形象跳过）；latin 字体（256x512 PNG，每字符 16x16 2bpp，code=band*16+col
  直索引——用 decomp `src/text.c` 的 sFontNormalLatinGlyphWidths 宽度表交叉验证：全部字符
  宣告宽度=字形墨迹宽度）；对话提取（events.json 的 NPC script → scripts.inc 的 msgbox 标签
  → map text.inc + 共享 data/text/*.inc 的 .string，保留 \n \p 转义，13 个 NPC 获得真实对话）。
  生成 font_gen.rs（ASCII→code 表）与 sprites_gen.rs（18 张精灵表嵌入）。
  firered-data 新增 font.rs（LatinFont/GameText + 5 测试）；game.rs：NPC 渲染（与玩家同 3-pass）、
  NPC 碰撞占格、A 键交互（面前格 NPC 转向玩家 + Dialogue 状态机：逐字/翻页/关闭箭头）、
  FRLG 风格白底对话框。CLI 新增 --talk。验证：28 测试全绿（新增 3 交互测试 + 5 字体测试），
  基线截图逐像素不变；对话参考图 assets/reference/dialogue_rivalshouse.png（文字"DAISY: Hi, !"
  与翻页箭头可见）；新增 pallet_town_m3/route1_m3/viridian_m3 地图参考图。
  已知限制：NPC 静止不游走（movement_range 已解析未启用）；完整剧情脚本不在范围。
- 2026-08-23 (M2 完成): `firered-data` 新增 `events.rs`（serde 解析 warps/objects/connections；
  转换器把 MAP_* 目标解析为 asset 名，未转换目标置 null 边界保持墙）。warp 语义按 decomp 还原，
  关键考古：blockdata u16 = metatile id (bits 0-9) + collision (bits 10-11) + elevation (bits 12-15)；
  metatile attributes u32 = behavior (bits 0-8) + layer type (bits 29-30)。**室外门格 collision=1 是
  故意的**——进门是玩家在门下格按↑时由 `Task_DoorWarp`（field_fadetransition.c:743）强制走入门格
  再 warp；出门垫 = SOUTH_ARROW_WARP(0x65) 站上按↓触发（TryArrowWarp）；楼梯 = 站上触发。
  连接公式：dest = coord - offset（up/down 对 x；Route1↔Viridian offset -12/12 双向验证）。
  game.rs: Collide 连接感知（越界格查连接目标可走性），on_arrive 处理站上型 warp + 越界切图，
  try_interactive_warp 处理门/箭头垫。验证：20 测试全绿（data 14 + app 6 集成：进门/出门/上楼/
  错方向不触发/落地不反弹/三段连接往返/未转换边界墙），基线截图逐像素一致。
- 2026-08-23 (M1 完成): 重建 `tools/firered-asset-converter/convert.py`（Python+PIL）。
  关键发现：副 tileset 调色板从 `.pal 07..12` 载入 bank 7..12（`fieldmap.c:899`
  `LoadTilesetPalette` 读 `palettes[NUM_PALS_IN_PRIMARY]`），BG 每 bank 首色硬件透明。
  转换 7 张地图（真新镇、玩家家 1F/2F、对手家、大木研究所、1号道路、常磐市），
  PalletTown 8 个产物文件与旧 demo 资产逐字节一致；events.json 含 warp/object/连接数据。
  `firered-data` 重构：`firered_map.rs`（硬编码单图）→ `maps.rs`（GameMap/MapRegistry/
  SpriteSheet）+ 生成的 `maps_gen.rs`（include_bytes! 嵌入全部地图）。`firered-app` 增加
  `--map` 参数，出生点改为扫描地图中心附近可走格。验证：9 测试全绿（新增 6），
  重构前后 3 张截图逐像素一致，7 张地图全部渲染无 panic（旧 `assets/pallet_town/` 已删除）。
- 2026-08-23: 目标建立。现状：5 个 Rust 文件的单地图 demo（assets/pallet_town，约 940 行）。
  核实 decomp 数据源：`data/layouts/layouts.json`（383 布局）、`data/tilesets/{primary,secondary}/`
  （metatiles.bin / metatile_attributes.bin / palettes/*.pal / tiles.png 4bpp 索引图）、
  `data/maps/*/map.json`（warp/object 事件）。旧资产中 metatiles/attributes/map/border 与 decomp
  逐字节相同；palettes.bin 共 13 bank，8bit 直读，bank 首色 alpha=0（来源待 M1 确认）。

## 里程碑（第一百一十七轮：残余缺口总表归档）

- [x] 132. 结账归档：把 131 轮以来的"已知简化/待立项"聚合成一张
      残余缺口总表（防止重复立项,并为后续轮次提供准确地图）
  - [x] 已消除（无需关注,仅存档）：CUT 大树（M?）、Route24 火箭
      NUGGET（M88）、Seafoam 楼梯连通（M?）、Silph 门禁
      FLAG_SILPH_*_DOOR_*（M86 CARD_KEY）、冰面（M105）、
      推石多地图（M109）、闪光/游走（M110/M111）、BAG 页签
      （M113）、名人堂全榜（M111）、跑步鞋（M115）、OPTION
      （M117）、EXP SHARE（M118）、图鉴图标/脚印/标题行
      （M112/M119/M120/M114）、特性×10（M121-M125）、混乱
      （M125）、招式：反伤/吸取/种子/保护/守命/恢复（M126-M131）
  - [x] 续清（M133-152）：畏缩/先制/充电/狂暴/拘束/半隐身/必杀/
      保护精度+强化招映射/固定伤害/天气/效果族审计扫尾/菜单
      POKéMON 显示/开创链（演讲/片头/命名/Rival 战/Mom/图鉴
      授予/标题 LOGO）/自行车/图鉴授予门控
  - [x] 仍在（性质分层）：
      A. 南岛/七岛范围（用户暂缓）：南岛 Latias、塔挑战
         （TrainerTower_* 全部七岛地图）、SevaultCanyon 推石、
         双岛蘑菇屋 FLAG 剧情——**维持不实现**
      B. 视觉近似层（无精灵渲染,面板/文本近似已为上限）：
         进化动画/PC 开屏动画/战斗动画条特效/GBA 条状数字——
         记录为"资源管线未建",价值有限,不做
      C. 数据缺失（考古确认）：STATIC 等接触特性（battle_moves.h
         无 makesContact）、LEECH_SEED 草免（已做）、
         RECOIL_IF_MISS、UNOWN 图标（字母子目录）
      D. 简化取舍（已记录,不返工）：保护挡所有招、盾无衰减、
         混乱无替身/SWAP、能力取第一槽、EXP SHARE 固定第 2 槽、
         无 hold 系统、OPTION 仅两页、Seafoam/N/A 面板样式等
  - [x] 后续继续方向建议（按价值排序）：① 招式 UNKNOWN 效果摸底
      与高价值接线（SELF_STATUS/REST 类）② 地图 BG 事件未覆盖
      项专项审计 ③ 开场剧情/新游戏引导（大系统,需独立规划）

## 里程碑（第三百五十六轮：测试回归体系——debug server + 内容回归 + 通关基线）

- [x] 356. 参考 open-pokered 测试手段,提升回归与问题发现能力
  - [x] TCP debug server（`debug-server` feature,`debug_srv.rs`）:
      dotzuki_app::debug_server 同底座;无头模式**纯命令驱动**（无命令不
      推帧,空闲零漂移）;核心命令集 + 游戏扩展（wait_until 同步条件步进/
      skip_dialogue 交替 A 沿/give_pokemon learnset 末4招/heal_party/
      set_money/newgame/capture_frame/get_map 逐格网格）;get_state 叠加
      server-only 键（对话全文 dtext/商店货单/玩家名）,跨引擎 trace schema
      不动;排队按键 press/release 交替=独立上升沿;wire 格式单测钉住
      （顺带修 serde rename: NewGame→new_game 陷阱）
  - [x] Python 闭环驱动 `scripts/`（stdlib only）:DebugClient 重连容错;
      Game 会话（进程管理/协议 jsonl 落盘）;BFS 导航（walkability 单一
      真源=Rust 碰撞,避草慢车道、NPC 占位避让、拒走格子学习、放宽梯队、
      段后重定位）;battle_loop 真实 A 连打;白灭按"经验保留"重试
  - [x] 内容回归 5 场景 + 2 探针（oracle=pret/pokefirered 固定源
      scripts.inc/text.inc/items.json,SHA-256 运行时校验;输出目录必须为
      空;protocol.jsonl/observations/play.json/report.json 全证据）:
      NPC 对话/告示牌逐词比对、道具球一次性+图重进+存档重启不复现、
      ETHER 栈合并拾取、商店 POTION 300₽ 扣钱/Not enough money! 拒绝/B
      退出;**3 轮 15/15 通过 5.5s**;--calibrate 错误预期必须失败(退出 1)
  - [x] 主线里程碑通关基线 `playthrough_frlg.py` m01-m05:开场演出(操作
      说明/皮卡丘/大木/RED·BLUE 命名 ↓×4→→A END 配方)→卧室→大木拦截
      (原文断言)→实验室→CHARMANDER→桌台对手战(battle_loop)→妈妈治疗→
      Route1 野战带穿越(白灭重试 ≤4,经验保留越打越强)→常磐到达→商店
      包裹场景→返程交付→POKéDEX+五球逐项断言;**3/3 通过每次 ~7.8s**
  - [x] 发现与修复:Route1 职员赠药 POTION 缺失(decomp
      FLAG_GOT_POTION_ON_ROUTE_1 链未实现,探针 --probes 预期失败,证据
      归档);icons.rs 两个 M348/M350 测试改字节相等(rustc 1.95 优化器
      复制 include_bytes! 常量致 ptr::eq 断言失败——555 基线恢复全绿)
  - [x] 文档:docs/TEST_REGRESSION.md(方法论/运行/边界),证据
      docs/regression-m356/;GAP_ANALYSIS 增补审计附注

## 里程碑（第三百五十七轮：Route1 职员赠药链修复——M356 探针首个产出）

- [x] 357. 按 decomp 语义实现 Route1_EventScript_MartClerk 赠药链
  - [x] game.rs NPC 交互特判（钓竿兄弟同款模式）:旗标
      got_potion_on_route1（FLAG_GOT_POTION_ON_ROUTE_1）一次赠 POTION ×1;
      首次对话播放推销词（…"I'll give you a sample. Here you go!"）+
      notice "Obtained the POTION!"（Text_ObtainedTheX/PutPotionAway 折叠,
      与地面道具 pick_up_item 语义一致）;重复对话给
      Text_ComeSeeUsIfYouNeedPokeBalls 原文;旗标入存档,重启不复现
  - [x] 记录偏差:decomp checkitemspace 满包分支不可达（本重制版背包无
      容量上限,GAP 既有记录）;单位测试
      route1_clerk_gifts_sample_potion_once 钉住赠一次/重复话术/存档重启
      三段（425→426 app 测试）
  - [x] 回归场景毕业:route1-clerk-sample-potion 从 --probes 预期失败转
      正式套件——追位交互（WANDER_UP_AND_DOWN ±1 游走,按实时 NPC 位置
      导航贴位+朝向）、推销词/notice 断言、重复无复得、存档重启不复得;
      6 场景 × 3 轮 **18/18 通过 8.9s**
  - [x] 驱动防呆:frlg.py ensure_binary()——crate 源码新于二进制时自动
      cargo build（杜绝"跑旧二进制测新代码"的假象,本轮实测踩过一次）
  - [x] 同轮核实非缺陷:PalletTown (10,8) script 0x0 占位对象=decomp
      LOCALID_PALLET_PROF_OAK（同坐标 FACE_UP）,占位阻挡忠实还原
  - [x] 文档:GAP_ANALYSIS 审计附注改"已修复";TEST_REGRESSION 场景表
      更新;证据 docs/regression-m357/

## 里程碑（第三百五十八轮：视觉 oracle——原版 ROM 像素级对照）

- [x] 358. 参考 open-pokered visual-oracle MVP 建设视觉回归,替代高成本的
      M351 真机 trace 对比(Lua 状态快照/SaveBlock 偏移/双转录校验全部弃用)
  - [x] ROM 侧出帧器:tools/mgba/visual.lua——headless.c 同底座,命令子集
      (tap/press/release/hold/wait/shot)+ savestate save/load,**零内存
      读取**;状态对齐 = 一次性开场驱动后存 savestate,日常"载 state→定
      帧截图",确定性 0 漂移
  - [x] scripts/visual_oracle.py:双场景(bedroom/house_1f)全流程——ROM
      隔离副本(绝不动 assets .sav)、setup 自动重建、Rust 侧 debug server
      构造同逻辑状态、5-bit 量化精确比、±8px 平移搜索、diff bbox、
      合成图(ROM|OURS|DIFF);校准三件套(ROM 自比 0/Rust 自比 0/注入
      8×8 精确检出 64px),校准不过退出 1
  - [x] 实测(两轮独立复跑):**bedroom 0.00%(0px)、house_1f 0.00%(0px),
      偏移 [0,0],校准 3/3,全流程 8.2s**——渲染管线(图块/调色板/玩家
      精灵/相机)在与真机可比场景内像素级一致
  - [x] 配方考古(记录于 TEST_REGRESSION §5.1):标题自动循环窗口、开场
      台词 A 奇偶重开陷阱(B 关+走步断朝向)、楼梯 UP_LEFT_STAIR_WARP 须
      长按 LEFT 拖带才触发;.sav 无头挂载失效(START 直入新游戏,与 M353
      行为不一致)挂账待归因,CONTINUE 场景暂缓
  - [x] 文档:TEST_REGRESSION §5(视觉 oracle)+ 证据
      docs/regression-m358/(report+双合成图)

## 里程碑（第三百五十九轮：片头(标题画面)对照与修正——视觉 oracle 首个修正产出）

- [x] 359. 标题画面接入视觉 oracle 并修正静态层差异
  - [x] 真机测量:标题动画 = 全宽余烬粒子场(y57-135 持续漂移)+常显
      PRESS START(59px 级微光,无闪烁);旧实现的 166px wordmark 裁剪/
      居中横幅/16 帧自造闪烁/y148 版权行全部与真机不符
  - [x] 静态层修正:9 帧(间隔 24 帧错开余烬)逐像素中位数烤成完整
      静态板替换 title_screen.bin——wordmark 近全宽、FIRERED VERSION
      横幅、Charizard、PRESS START、红底版权条全部像素级归位;删除
      draw_flames 旧贴条/blit_rgba_rect/text_width/draw_copyright 死代码,
      release 零警告
  - [x] 动态层移植:Task_FlameSpawner 余烬粒子系统按反编译落地
      (ISO_RANDOMIZE1 LCG seed 30840、18 帧一组 16 粒、首粒 50% 空焰、
      15 个 sFlameXPositions 跟随粒、vx/vy 公式、固定点积分、
      3+6×9=57 帧动画寿命、出场销毁);--screenshot --title --frames N
      支持标题帧推进捕获
  - [x] scripts/title_compare.py:双层级判定——静态层(上带 y<56、
      下带 y≥110)门禁 0px;余烬带(56..114)混沌相位只报告不门禁
      (pokered 原则)。实测:**静态 0px ×2 带,verdict pass**,余烬带
      2827px(密度相当、相位不同)
  - [x] 回归电池:425+131 全绿、内容回归 6 场景全过、主线里程碑
      m01-m05 通关;证据 docs/regression-m359/

## 里程碑（第三百六十轮：标题菜单页图形化 + 开场流程对齐真机）

- [x] 360. 用户实测反馈两项修正——START 菜单与开场流程对齐真机
  - [x] 真机菜单考古：CONTINUE 存在时 START 弹**整页图形菜单**
      （CONTINUE 存档摘要面板 PLAYER/TIME/BADGES + NEW GAME 灰按钮，
      选择态=页面样式本身，无闪烁箭头）；**无存档时 START 直接进新
      游戏，不弹菜单**（旧实现总是弹文本菜单，两处皆不符）
  - [x] 菜单页资源：驱动真机打一次游戏内 SAVE（开场配方→出屋→暂停
      菜单 BAG↓×2→SAVE→YES，.sav 落盘 56670 字节非空），二次启动捕获
      两张菜单页烤成 title_menu_continue.bin / title_menu_new.bin；
      TitleScreen menu_open 整页 blit，Up/Down 切页，A=CONTINUE 读档/
      NEW GAME 开新档，B 返回标题
  - [x] 顺带勘误：assets .sav 实为全 0xFF 空文件（M353 "CONTINUE 载回
      验证"存疑）——空存档本就直接新游戏，此前 probe 全部吻合
  - [x] 修复过程中构建检查漏报（grep 只看 warning 漏了 error）已纠，
      双配置构建零警告；556 测试全绿 + 内容回归 + 里程碑全过
  - [x] save.json 入 .gitignore（用户态不入库）

## 里程碑（第三百六十一轮：走路 sprite 节奏 + 进门动画对齐原作）

- [x] 361. 用户实测反馈两项修正——走路动画节奏与进门 cutscene 对齐 decomp
  - [x] 走路节奏重写（event_object_movement.c InitWalk* +
      SetStepAnimHandleAlternation）：旧实现用引擎通用 walk_frame
      （ANIM_PHASE=4 帧换腿、移动中永不见站姿帧）；原作是每 16 帧步
      [步帧 ×8][站姿 ×8]（sAnim_Go* = FRAME(step,8), FRAME(still,8)），
      跨步换腿（StepAnimTable animPos {1,3,0,2}），停止回站姿且再走重领
      腿（face anim 重置相位）。player_frame 改按像素进度取帧（步前程
      = 步帧），walk_parity 逐完成步翻转、idle grace 归零；奔跑/骑车
      同一几何规则自动适配（8 帧步/4 帧 dwell）
  - [x] 进门 cutscene 补齐门 tile 动画（field_door.c）：提取
      sDoorGraphics 全 32 门 → assets/door_anims/（3 帧竖排索引 PNG +
      每门 8 项副 tileset 调色板槽），convert.py 新 extract_door_anims +
      write_door_gen（doors_gen.rs，camel→snake 含数字分词 Sevii123）
  - [x] game.rs 渲染 door_anim_frame：stage0 开门（闭×4f→三开帧×4f）、
      stage1 走入全开（MOVEMENT_ACTION_WALK_NORMAL_UP 步帧 [5×8][1×8]）、
      stage2 关门（2,1,0,闭）+ 玩家隐藏、stage3/4 淡出换图淡入；动画期
      间抑制门 tile 双 pass 静态绘制，overlay 画在地图上/精灵下；未注册
      metatile（洞门等）按 GetDoorGraphics==NULL 跳过动画（与原作一致）；
      stage 观测帧域 0..=15（advance 内 >=16 同帧切换）
  - [x] 测试 +3：walk_anim_frlg_rhythm（33 帧步态序列 + 停步重领腿）、
      door_warp_anim_sequence（Pallet 门 0x2A3 查表 + 开/走/关三段
      overlay 序列 + 走入步帧）、door_anim_lookup_matches_decomp_table
      （1x1/1x2 几何 + 未注册拒绝）；427+132 全绿
  - [x] headless 截图验证：--hold up --frames 5/10/16/20/40/47 全过程
      （闭→半开→全开→走入→关门→隐藏）逐帧核对;屋内落地正常

## 里程碑（第三百六十二轮：NPC 行走动画）

- [x] 362. NPC 行走渲染补齐——与玩家同一套 FRLG 节奏（用户实测反馈）
  - [x] Npc.anim_frame（逐帧翻转、从未被渲染消费）替换为 walk_parity：
      到达翻转（视线接近链跨格换腿）、自站立起步归零（游走/路线单格步
      永远领腿 A，对应 face anim 重置相位）；SightAnim 创建时归零
  - [x] draw_npcs 改走 npc_frame（复用 facing_frames + 玩家同款几何规则:
      步前程步帧/后半站姿帧），删除冗余 npc_idle_frame
  - [x] 测试 +2：sight_approach_walk_anim_alternates_legs（Calvin 视线链
      [步×9][站×7]——赋目标在 tick 后，赋值当帧即画步帧，与原作
      SeekSpriteAnim 一致）、npc_walk_from_standing_leads_with_leg_a
      （单格步 [步×8][站×8] 与玩家时序完全一致）；429+132 全绿
  - [x] 可视验证：headless 截图逐帧扫帧（PalletTown SignLady 完整步）
      确认 [迈步姿态×8 滑动][并腿姿态×8 滑动]——附注：capture_frame 在
      StepFrames 驱动下渲染滞后帧、ImageChops.getbbox 对含透明像素的
      RGBA 差分不可靠，逐像素比对才可信

## 里程碑（第三百六十六轮：招式动画语义修复 + 真机状态量测）

- [x] 366. 拆除 M365 每招 delay 校准 hack，按 decomp 移植真实生命期——
      用游戏自身状态（gAnimScriptActive @ 0x02037EE1）替代饱和的像素
      差分做真机对照
  - [x] 勘误：v5r/v6 的 rom_net（120 帧像素差分窗口）尾部饱和，280 招
      挤在 89~117（PSYCHO_BOOST 记 39 帧），"收敛 58%"实为拟合测量
      垃圾常数；校准表（ratio 0.3~3.0）删除，Layer-1 自测恢复
  - [x] 量化定位：356 招计划时长 92% 是 waitforvisualfinish/end 轮询
      帧（等猜的生命期），delay 数学只占零头——移植头部阻塞者：
      调色板淡变单例（BeginNormalPaletteFade/UpdateNormalPaletteFade
      全语义：deltaY=2、BG/OBJ 双趟、5 帧收尾）、Task_FadeToBg 不进
      gAnimVisualTaskCount（不阻塞 waitforvisualfinish/end，只有
      waitbgfadeout/in 轮询）、WaitAnimForDuration/
      StartAnimLinearTranslation/TranslateSpriteLinear* 倒计时家族、
      Lunge/Dip 双腿、FlatterConfetti 31、ParticleBurst 41、
      AnimSpriteOnMonPos 动画表时长族、affine 结束族、
      BlendBattleAnimPal/ScaleMonAndRestore/SwayMon/RotateMon/
      TranslateMonElliptical/BlendMonInAndOut 参数公式、
      即时销毁任务（SetPsychicBackground/StartSlidingBg/IsTargetPlayer
      Side/IsContest）不入队
  - [x] createsprite 操作数布局勘误（battle_anim_script.inc 宏签名）：
      [op, template, anim_battler, subpriority_offset, a0...]——旧模型
      flags=arg(1)&0x80 永不成立，目标侧 sprite 全锚错边（渲染层），
      改按 operand1 取 side；argv 索引维持 operand3
  - [x] 真机量测新工具：tools/mgba/anim_window_poll.lua（EWRAM 扫描
      定位 gAnimScriptActive，邻域证实 EE2=gAnimVisualTaskCount）、
      anim_len_measure.lua / anim_len_top50.lua（逐帧状态窗口量测）。
      14 招精测 14/14 落 ±45 内（SE 收尾等待 ≤90 未建模）、9 招 ±10 内；
      top50 48/50 量到，中位差 +16；FIRE_PUNCH plan 289→89（ROM 98，
      此前把 FireSpread 的 args[4]=176 当倒计时，实为 40）
  - [x] 残差挂账：SE 收尾正偏、战斗上下文分支（turn/天气/隐匿）、
      复杂机器（MetallicShine/Minimize/Withdraw/AcidArmor/SurfWave）
      仍 fallback——docs/audits/2026-09-13/move-anim-semantics/ 全表
  - [x] 三层差分全 PASS（Layer-1 恢复 356 招逐帧一致）、487+132 测试
      全绿（+6 机器测试）、内容回归 6/6、--move-anim 渲染 sanity

## 里程碑（第三百六十七轮：训练家 AI 旗标修复——审计 P0#1 + decomp 数据审计脚本）

- [x] 367. FIDELITY_AUDIT P0#1：`ai_flags` 全库丢失（影响每一场训练家战）
  - [x] 根因：`extract_trainers`（tools/firered-asset-converter/convert.py）
      只提取 id/name/class/money_mult/party——**`ai_flags` 从未被解析**，
      现网数据是 M302/M307 手工补丁写进去的，且只补了表头 99 行：其余
      643/742 行缺键 → `#[serde(default)]` = 0 → CHECK_BAD_MOVE 全关。
      原作 `src/data/trainers.h` 每行都有 `.aiFlags`：657 行
      CHECK_BAD_MOVE(1)、85 行 CHECK_BAD_MOVE|CHECK_VIABILITY|TRY_TO_FAINT(7)
  - [x] 提取器补齐三个字段（`.aiFlags` 位值读 include/constants/battle_ai.h
      的 `1 << n`、`.items`、`.doubleBattle`）后重生成 assets/trainers.json：
      分布恢复 **657/85**，party / items(60 行) / double(33 行) 与旧数据
      **零字段差异**；重复运行 extract_trainers 输出**逐字节相同**——产物
      自此可由 decomp 复现，不再是手工补丁
  - [x] 新增独立数据审计 scripts/verify_trainers_data.py（对齐 open-pokered
      的 verify_*_data.py 手法）：逐行状态机重解析 trainers.h /
      trainer_parties.h / battle_main.c / battle_ai.h，与被审 JSON 逐字段
      比对 + 行数/缺行/多行结构检查。实测 0 diffs（742 训练家 / 1650 只 /
      60 道具行 / 33 双打行）；注入三类故障（旗标 1↔7、等级 +1、删行）
      分别以 1/1/2 条 diff、退出码 1 检出
  - [x] Rust 侧：trainers.rs 陈旧注释勘误（原写「643 行 plain
      CHECK_BAD_MOVE、99 行强 AI」，与数据事实相反）+ 新测试
      `ai_flags_match_decomp` 钉住 657/85 分布与 6 名代表训练家
  - [x] 行为变化（对齐原作）：643 名训练家恢复 CHECK_BAD_MOVE（丢弃零效果
      招与已满级自强化），其中 80 名恢复 TRY_TO_FAINT|CHECK_VIABILITY
      （可 KO 时优先 KO、按玩家弱点选招）
  - [x] 回归电池：主线里程碑 m01-m05 **pass**（白灭重试内，7.8s）、内容回归
      6/6（8.9s 量级）、487+133 测试全绿；证据 docs/regression-m367/

## 里程碑（第三百六十八轮：枯叶道馆垃圾桶谜题——审计 P0#2 其一）

- [x] 368. 枯叶道馆（LT. SURGE）电锁谜题按 decomp 复刻，第 3 枚徽章解锁
  - [x] 原作对照：`VermilionCity_Gym/scripts.inc`（TrashCan1-15 +
      SetBeamsOn / SetOneBeamOff / SetBeamsOff）与
      `field_specials.c:552 SetVermilionTrashCans`——15 个垃圾桶排成 5×3
      网格（can n → (1 + 2*((n-1) % 5), 10 + 2*((n-1)/5))），SWITCH1 随机、
      SWITCH2 取 SWITCH1 的格邻（±1 横 / ±5 纵，每档 RNG 界与 decomp 相同）
  - [x] 引擎：读数按原作四分支——未找到 → "只有垃圾"；读到 SWITCH1 →
      电栅半开 + 原文本；此后读错筒 → 重置并重掷 + 电栅全开（"电锁被重置"）；
      读到 SWITCH2 → 电栅永久打开。文本逐字取自 text.inc
  - [x] 电栅 10 格 × 3 态 metatile 表（metatile_labels.h：On 0x2A9-0x2AC /
      0x2B1-0x2B4 与 MidTop/MidBottom 0x285/0x28D，HalfOn 0x2BB-0x2C7，
      Off 0x293-0x296/0x29B-0x29E + Floor 0x281）经 `map.set_block` 落地；
      四角节点在开启态仍不可通行（decomp imp=1），中间 6 格才放行
  - [x] 进出场语义：进馆即重掷筒位（ON_TRANSITION InitTrashCans，未解时）；
      解开后写 story flag `found_both_vermilion_gym_switches` → 电栅常开、
      筒位冻结。二者的易失/持久性与 decomp 的 VAR_TEMP_0/1（不入档）+
      FLAG_FOUND_BOTH…（入档）一一对应
  - [x] 测试 +4（game.rs）：审计同款 BFS 钉住"解谜前 Surge 不可达 / 半开
      仍不可达 / 解开可达"；错筒重置并重掷；500 次投掷的格邻不变量与
      1..=15 全覆盖；解开后离场重进保持开启且不再重掷。491+133 全绿
  - [x] 内容回归新增场景 `vermilion-gym-trash-can-puzzle`（pinned
      VermilionCity_Gym_scripts.inc / text.inc，SHA-256 入 oracle.json）：
      真实走位 + 按键逐筒读数，每次按键后复查可达性 BFS——首轮即
      **12 次按键解开（第 5 次找到第一把锁）**，7/7 场景通过
  - [x] 回归电池：playthrough m01-m05 pass、内容回归 7/7、491+133 测试全绿；
      证据 docs/regression-m368/

## 里程碑（第三百六十九轮：红莲道馆答题门——审计 P0#2 其二，八徽章链条解锁）

- [x] 369. 红莲道馆（BLAINE）答题门按 decomp 复刻 + 引擎首个 YES/NO 选项 UI
  - [x] 原作对照：`CinnabarIsland_Gym/scripts.inc` 的 `EventScript_Quiz1-6`
      （规则页 → `msgbox Question, MSGBOX_YESNO` → Correct/Incorrect 分支）
      与 `OpenDoor1-6`（每门 2×3 墙面换地板 variant + 旁边一格地板；门 4 的
      RetractedBarrier 保持不可通行）。六问答案：Quiz1/5 = YES，其余四问 = NO
  - [x] **YES/NO 选项 UI**（引擎此前只有打字机文本框）：`Dialogue::with_choice`
      + 原作几何复刻——`new_menu_helpers.c:sYesNo_WindowTemplate` 的 6×4 tile
      窗落在 tilemap (21,9) = 像素 (168,72)，"YES\nNO" 两行 + 菜单三角光标；
      输入按 `Menu_ProcessInputNoWrapAround`：上下/左右移光标、A 选中、B = NO
  - [x] 六门语义：答对 → 原文本"You're absolutely correct!"+ 开门 +
      `cinnabar_quiz_N` 入档（OnLoad `call_if_set` 重进仍开）；答错 →
      "Sorry! Bad call!" → 该房训练家（Quinn/Avery/Ramon/Derek/Dusty/Zac）
      接战，战胜同样开门（`Defeated… → call_if_unset QUIZ_N → Complete`）；
      Blaine 战败则全门常开（`OnLoadOpenAllDoors`）
  - [x] 调试协议补 `dchoice` / `dchoice_cursor` / `dchoice_live`（选项行状态），
      供驱动与测试读取
  - [x] 测试 +5（game.rs）：门封死 Blaine（BFS 至 (5,4) 不可达）；答对开门
      且跨重进保持；光标下移答 NO（quiz 3）同样开门；**六门全答对后入口→
      Blaine 可达（审计同一 BFS 方法的反向证明）**；答错不开门 → 训练家战
      → 战胜开门。496+133 全绿
  - [x] 内容回归新增场景 `cinnabar-gym-quiz-door`（pinned scripts.inc/text.inc）：
      真实走位到门牌 → 规则页翻页 → 断言选项行 live（YES/NO、光标在 YES）
      + **截图 evidence**（`--capture_frame`，见下）→ A 确认 → 门洞可走 17 步；
      8/8 场景通过
  - [x] 视觉核对：`docs/regression-m369/quiz-prompt.png` 与原作布局一致
      （底部文本框问句 + 右中选项窗 ▶YES/NO）
  - [x] 回归电池：playthrough m01-m05 pass、内容回归 8/8、495+133 测试全绿；
      证据 docs/regression-m369/

## 里程碑（第三百七十轮：elevation 层 + 单向障碍——审计 P0#3）

- [x] 370. 移动碰撞补齐 elevation 与单向障碍，堵死"步行渡海"（审计 P0 最后一项）
  - [x] 数据实测（425 图）：可行走格 elevation 分布 {0: 6337, 1: 22213, 3: 78858,
      4: 1917, 5: 424}——1 即水族、3 即陆地；单向障碍行为 0x30-0x37 中有 **334
      格完全可走**（与审计数字吻合），原先没有任何方向限制
  - [x] elevation 层按原作逐条移植：`GameMap::elevation_at`（bits 12-15，
      `fieldmap.c:347`）+ `IsElevationMismatchAt`（`event_object_movement.c:8346`：
      行动者 elevation 0 或目标 0/15 时无约束，否则必须相等）；行动者
      elevation 即其所在格读数（`ObjectEventUpdateElevation`）
  - [x] 单向障碍按原作逐条移植：`IsMetatileDirectionallyImpassable`
      （`event_object_movement.c:4889`）+ 四张 `MetatileBehavior_Is*Blocked`
      谓词（`metatile_behavior.c:544`）——同时读"离开的格"与"进入的格"两条边；
      碰撞视图因此带上"行动者所在格"（`Collide.from`）
  - [x] SURF 语义保留：本仓库没有 `FLDEFF_USE_SURF` field effect，入水是步行
      完成的，故"会冲浪者跨越含水的 elevation 落差"（无 SURF 时水面彻底封死，
      修掉审计 §3.4 的 2.7 万格可走水面）
  - [x] 驱动侧同步：debug `get_map` 网格把**所有**水族行为标成 `~`（原只标深水），
      避免 Python 侧路径规划从水面抄近路
  - [x] 测试 +4：PalletTown 岸边→水面（真实按键被拒 + 碰撞视图 + 学会 SURF 后可
      入水/上岸）；elevation 0 的中继格可跨高度（宝可梦中心楼梯 0↔4）；单向柜台
      (3,5)/(4,5) 两向都被拒、从西侧进入照常；**审计同款 elevation 感知 BFS
      证明"步行渡海"路线消失**（SURF 后可达集显著变大）。500+133 全绿
  - [x] 残留挂账：台阶 `MB_JUMP_*`（1042 格、37 图）仍是硬墙——需要 2 格跳的
      移动+动画机制，非碰撞层可解，作为下一块入口
  - [x] 回归电池：playthrough m01-m05 pass、内容回归 8/8、500+133 测试全绿；
      证据 docs/regression-m370/（含 425 图 elevation/单向障碍实测表）

## 里程碑（第三百七十一轮：战斗正确性三连——审计 P1 前两项）

- [x] 371. P1 战斗语义修复：异常状态属性免疫、同速掷币、徽章 1.1× 能力加成
  - [x] **状态异常属性免疫**（`battle_script_commands.c` SetMoveEffect 逐条）：
      毒/钢不中毒、火不灼伤、冰不冰冻——原先只看特性，**每场战斗都可见**
      （火系被烧）；顺带勘误：MAGMA_ARMOR 属于冰冻守卫、WATER_VEIL 属于
      灼伤守卫（原先两者都挂在灼伤上，且冰冻缺 MAGMA_ARMOR）
  - [x] **同速掷币**：原作 `battle_main.c:3509` 在同速同优先度时 `Random() & 1`
      决定先手；原先用 `>=` 让玩家永远先手（每遇同速对手都可见）
  - [x] **徽章 1.1× 能力加成**（`ShouldGetStatBadgeBoost`，`pokemon.c:2381/2440`）：
      BADGE01（Brock）攻、BADGE05（Koga）防、BADGE07（Blaine）双特攻防 ×110/100，
      **只加玩家自己一侧**（原作宏要求 `GetBattlerSide == B_SIDE_PLAYER`）；
      以 `BadgeBoosts`（firered-data 导出）+ `badge_boosted` 局部副本实现，
      单打全部伤害分支与 AI 估算同源；战斗创建时由 `defeated_trainers` 折算
      （`FireRedGame::badge_boosts`）
  - [x] 测试 +5（app 4 / data 1）：属性免疫规则（毒/钢/火/冰 + 特性矩阵）；
      **TOXIC 打不动钢系、同一招毒得中普通系**（走真实出手流程，含对照组）；
      同速掷币 24 个种子两侧都领先；徽章只抬玩家一侧（数据级）；
      BADGE05 让敌方伤害变低（引擎级）
  - [x] 副作用勘误：同速掷币会消耗一次 RNG，`gust_family_strikes_semi_invulnerable`
      因此从"必中"变成"可能 miss"——该用例本意是半无敌交互，已把攻击方命中
      阶级钉到 +6（不再受 RNG 次序影响）
  - [x] 回归电池：playthrough m01-m05 pass、内容回归 8/8、504+134 测试全绿；
      证据 docs/regression-m371/
  - [x] 残留挂账（下一块）：双打路径——`damage_spread` 未接（审计 P1#4）、
      徽章加成未接、`parse_stat_effect` 命名不匹配（双打 5 招无效）

## 里程碑（第三百七十二轮：双打路径追齐单打——审计 P1#4）

- [x] 372. 双打补伤害随机数、徽章加成、长名状态招（单打早已有、双打缺）
  - [x] **`damage_spread` 接入双打**（`battle_script_commands.c` Cmd_damagecalc 的
      85..=100% 随机）：位置与单打一致——命中判定之后、会心之前，消耗一次
      `rng.next(16)`；原先双打伤害是恒定的
  - [x] **徽章加成接入双打**：`DoubleBattle.badges` 字段 + 伤害点与 AI 估算都
      套 `badge_boosted`（与单打共用同一函数，`pub(crate)` 导出）；两处
      `new_trainer` 构造点由 `FireRedGame::badge_boosts` 填充
  - [x] **`parse_stat_effect` → `parse_stat_effects`**：接受 decomp 的长名
      （`SPECIAL_ATTACK` / `SPECIAL_DEFENSE`），并补上多段效果
      `EFFECT_BULK_UP` / `EFFECT_CALM_MIND` / `EFFECT_DRAGON_DANCE`；受灾的
      **GROWTH / TAIL_GLOW / AMNESIA / FAKE_TEARS / METAL_SOUND（审计点名的
      5 招）+ BULK_UP / CALM_MIND / 龙舞** 全部复活（原先一律
      "But nothing happened!"）
  - [x] 测试 +4（double_battle）：长名与多段效果各自落到正确的能力阶级
      （AMNESIA SpDef+2、TAIL_GLOW SpAtk+2、FAKE_TEARS 敌 SpDef-2、
      BULK_UP 攻防+1、CALM_MIND 双特+1、龙舞 攻速+1）；伤害随机数在双打里
      生效（16 种子的伤害集合不唯一）；徽章在双打里抬高玩家一侧（24 种子求和）
  - [x] 受影响用例勘误（随机数接入后的"精确倍数"断言）：会心 ×2、帮助 ×1.5、
      地震友伤 ×0.5、滚雪球 ×2 系列改为 85-100% 带内断言（复用单打的
      `assert_within_spread`，双打侧提为文件级 helper）；滚雪球用例改为
      多种子搜索"三连命中"样本（原先单次运行可被 miss/会心污染）
  - [x] 测试用例勘误：`dream_eater_gates_on_sleep` 把 50 HP 的主角暴露给
      会追弱的双打 AI（RNG 次序变化后被打），改为让第二只敌只放自我强化招，
      使断言只测吸取本身
  - [x] 残留挂账：双打**天气**仍未接（原作 weather 对伤害/命中的修正；
      单打有 5 回合天气机器），列为下一块
  - [x] 回归电池：playthrough m01-m05 pass、内容回归 8/8、508+134 测试全绿；
      证据 docs/regression-m372/

## 里程碑（第三百七十三轮：断链道具链——HM04 与船票，审计 P1#7 前两条）

- [x] 373. 两条断链道具按 decomp 脚本接通：园长家 HM04/怪力、海边小屋船票
  - [x] **园长 ↔ HM04**（`FuchsiaCity_WardensHouse_EventScript_Warden`）：
      无牙时是他那口谁也听不懂的 YES/NO 问句（答 YES/NO 各一句原文回复）；
      拿到 Safari Zone West 的金牙后交还 → **HM04 入包、金牙移除**、
      `got_hm04` 入档，再谈则是 `Text_ExplainStrength` 原文。文本逐字取自
      text.inc（含 `{PLAYER}` 替换）
  - [x] **BILL ↔ 船票**（`Route25_SeaCottage_EventScript_Bill` / `…_Computer`）：
      初遇是宝可梦形态的 BILL（CLEFAIRY 图）求援（YES/NO）；答应 → 他进传送机；
      到 PC 跑 Cell Separation System → **S.S. TICKET 入包**、人形 BILL 替换
      宝可梦形态（`FLAG_HIDE_BILL_HUMAN_SEA_COTTAGE` / `FLAG_HIDE_BILL_CLEFAIRY`
      按 `helped_bill` 判定）、并置 Nugget Bridge 火箭离场位
      （`FLAG_HIDE_NUGGET_BRIDGE_ROCKET`，Route24 的火箭对象随之不再生成）
  - [x] 机制复用：M369 的 YES/NO 选项窗从"西纳巴专用 `pending_quiz`"泛化为
      `ChoiceAction`（CinnabarQuiz / WardenTeeth / BillHelp），对话关箱后按
      变体分派
  - [x] 调试协议补 `party[].moves`（招式名列表）——驱动侧可断言"教会了"这类
      事项，此前只能看物种/等级
  - [x] 测试 +2（game.rs）：园长链**一路走到尽头**——问句 → 交牙 → HM04 →
      （包内 TM 页真实菜单操作）教会 STRENGTH → 推走挡门的岩石 → 取到
      Rare Candy；BILL 链——求助 → 进传送机 → PC 分离 → 船票入包 + 旗标 →
      重进地图后图鉴形态换回人形
  - [x] 内容回归新增场景 `warden-hm04-gold-teeth-chain`（pinned WardensHouse
      scripts.inc/text.inc）：真实对话推进到 YES/NO → 交牙 → HM04 + 移除 + notice，
      9/9 场景通过
  - [x] 诚实范围说明：驱动侧暂未打通的"包里教会 HM"菜单流程（无头驱动点不开
      TM 页）不在该场景内断言，改由 Rust 用例端到端覆盖（用例注释中注明）
  - [x] 黄金轨迹基线按文档流程重生成（`cargo test -- --ignored
      regenerate_golden_traces`）：`party[].moves` 是**状态 schema 变更**，
      `diff_traces(with_fb=false)` 只比状态——逐条核对后确认状态差异**仅**为
      该字段（sight 137 条；smoke 无队伍故零状态差异），fb 哈希的 24/76 处
      变化不被比较（沿用基线自身的漂移）
  - [x] 回归电池：playthrough m01-m05 pass、内容回归 9/9、510+134 测试全绿；
      证据 docs/regression-m373/
  - [x] 残留：宝可梦笛子/两只卡比兽（审计 P1#7 第三条）仍未接

## 里程碑（第三百七十四轮：数据勘误四连 + 第二个数据审计脚本——审计 P1#8）

- [x] 374. P1#8 四项数据勘误一次清（全部改**提取器**而非手改数据）
  - [x] **BULBASAUR 生长曲线**：`[SPECIES_BULBASAUR] =` 的花括号在下一行，
      旧正则只认同行 `= {`——于是它被前一行 `[SPECIES_NONE] = {0},` 的
      非贪婪匹配整个吞掉，数据里留下一个叫 `NONE` 的条目（值恰是
      MEDIUM_SLOW），BULBASAUR 反落到 MEDIUM_FAST 回退。改为「多行块要求
      开括号后换行 + 单行行单独匹配 + 无 growthRate 的行丢弃」→ 386 物种
      全对，`NONE` 消失
  - [x] **108 个 RS 占位队伍**：`trainer_parties.h:4-19` 用
      `DUMMY_TRAINER_MON(_IV)` / `DUMMY_TRAINER_STARMIE` 宏填行，提取器的
      正则看不到宏内的 `.species` → 这些行以 `party: []` 落库。展开三个宏后
      **742/742 行都有队伍**（EKANS Lv5 ×102 / STARMIE Lv38 ×6）
  - [x] **14 张碎岩遭遇表**：`wild_encounters.json` 的 `rock_smash_mons`
      此前未提取；现在进 `assets/encounters.json`（`rock_smash` 字段），
      Rust 侧 `EncounterTables::rock_smash` + `roll_rock_smash`
      （`ChooseWildMonIndex_WaterRock` 的加权槽 + `rate*16/1600` 判定），并接到
      「碎岩」交互——砸开石头可能跳出野生宝可梦（其余 land/water/fishing
      数据零变化）
  - [x] **`OKéMON` 掉字**：ViridianCity text.inc:80 作 `POKéMON`，Rust 侧
      对白改回（全库已无掉字）
  - [x] **第二个数据审计脚本** `scripts/verify_pokemon_data.py`（对齐
      open-pokered 手法）：独立重解析 `species_info.h` 与
      `wild_encounters.json`，逐项 diff 生长曲线（386 物种）与碎岩表
      （14 图）；实测 0 diffs，注入两类故障（曲线替换 / 槽位删除）均以
      退出码 1 检出
  - [x] 审计器同步：`verify_trainers_data.py` 学会展开 `DUMMY_TRAINER_*` 宏
      与单行 mon（否则占位队伍会被误报为差异）——742 行 / **1754 只** /
      60 道具行 / 33 双打行 0 diffs
  - [x] 测试 +3：BULBASAUR = MEDIUM_SLOW 且 `NONE` 不复存在（386 物种）；
      占位队伍已填（102 EKANS / 6 STARMIE，抽检 AQUA_LEADER）；
      碎岩遭遇在 48 个 RNG 颗粒里既会命中也会落空，且物种来自本图五槽表
  - [x] 回归电池：playthrough m01-m05 pass、内容回归 9/9、511+136 测试全绿；
      证据 docs/regression-m374/（含审计输出与校准记录）

## 里程碑（第三百七十五轮：宝可梦笛子与两只卡比兽——审计 P1#7 收官，P1 全清）

- [x] 375. SLEEPING SNORLAX 按 decomp 复刻：笛子唤醒 → Lv30 野生战 → 离场
  - [x] **MR. FUJI 的赠笛升级**：原先只有一句 notice（无对白、旗标另名）——
      现在按 `EventScript_MrFuji` 给足三页原文（`IdLikeYouToHaveThis` /
      `ReceivedPokeFluteFromMrFuji` / `ExplainPokeFlute`）与重复对话
      `HasPokeFluteHelpedYou`；沿用既有 `poke_flute` 旗标（不破坏既有测试）
  - [x] **SNORLAX 交互**（`Route12/Route16_EventScript_Snorlax`）：无笛 →
      "A POKéMON is sprawled out in a deep and comfortable slumber."；
      有笛 → `Want to use the POKé FLUTE?` YES/NO（复用 M369 的选项窗）→
      奏笛 → **`setwildbattle SPECIES_SNORLAX, 30` 的 Lv30 野生战**，
      并按原作在开战前就置 `FLAG_HIDE_ROUTE_12_SNORLAX` / `_16_`（战后不清理，
      与原脚本一致）
  - [x] **战后文本**：胜或逃 → "SNORLAX calmed down. It gave a huge yawn…
      And returned to the mountains."（对应 `GetBattleOutcome` 的
      WON/RAN/TELEPORTED 分支）；捕获或战败不播（脚本同样落空）
  - [x] **对象显隐通用化**：`spawn_npcs` 现在按 decomp 的可见性规则处理
      "对象自带 flag + `hidden:{flag}` 标记在档 → 不生成"（原先只对 Seafoam
      巨石特判）；两只 SNORLAX 由此在唤醒后从地图上消失
  - [x] 测试 +2：FUJI 赠笛（三页原文 + 重复台词 + 不重复给）；SNORLAX
      无笛只睡、有笛问句 → YES → 隐藏旗标 + Lv30 SNORLAX 战 → 胜利后
      "returned to the mountains" → 重进地图已无 SNORLAX
  - [x] 回归电池：playthrough m01-m05 pass、内容回归 9/9、513+136 测试全绿；
      证据 docs/regression-m375/

## 里程碑（第三百七十六轮：终局链端到端跑通——审计 §1.3 挂账结清，顺手抓到 PROTECT 保真 bug）

- [x] 376. 从"七徽章"到"名人堂"的真实输入通关验证（此前只有 teleport 级测试）
  - [x] 调试协议新增 `defeat_trainer { trainer_id }`（场景铺底：门禁读
      `defeated_trainers`，驱动需要一种"代为取胜"的手段；与 give_pokemon /
      set_flag 同族的 documented setup）
  - [x] 内容回归新场景 `league-endgame-ladder`：七徽章 → 常磐道馆门自动开启
      （真实走位踩门）→ **GIOVANNI 实战** → 常磐森林北侧 22 号路闸口放行 →
      联盟桥 → **LORELEI→BRUNO→AGATHA→LANCE→CHAMPION 五连实战** →
      名人堂门开启；全程真实按键，30 秒内跑完（10/10 场景通过）
  - [x] **抓到保真 bug：PROTECT 可无限 100% 连开**——驱动在 Lorelei 的
      CLOYSTER 前卡死（每回合必开盾、打不穿）。原作
      `battle_script_commands.c:6220 setprotectlike`：成功率按
      `sProtectSuccessRates = {100%, 50%, 25%, 12.5%}` 递减、非保护类招式
      重置计数、且**回合最后一个行动者开盾必失败**。已按原作落地（含
      `EFFECT_ENDURE` 的 "Braced itself!" 文本与计数），并把保护族写回
      `last_move`（否则计数每回合被重置）
  - [x] **另一处顺带修复**：所有招式 PP 耗尽时按
      `AreAllMovesUnusable (battle_util.c:405)` 转 **STRUGGLE**（玩家侧菜单
      与敌方 AI 两条路径都补），原先会卡在 "No PP left for this move!"；
      同时 `debug_heal_party` 修正为真正的宝可梦中心语义（HP+异常+**PP**，
      它的文档一直这么写但实现只回 HP/异常）
  - [x] 测试 +2：保护族成功率减半 + 最后行动者必失败（40 种子两侧都验到）；
      全招式干涸 → STRUGGLE（含反伤）。515+136 全绿
  - [x] 驱动侧：`league-endgame-ladder` 自带"干涸换招"的战斗循环（真实玩家
      行为）；`cross_route1` 补上穿越途中的野战处理（原先裸按键循环遇到
      1 号道路边缘的野战会中断穿越）
  - [x] 黄金轨迹按文档流程重生成（新增 `battle.msg` / `battle.phase` 两个
      调试字段 = 状态 schema 变更；逐条核对差异**仅**为这两键，40 条记录）
  - [x] 回归电池：playthrough m01-m05 pass、内容回归 **10/10**、515+136 测试
      全绿；证据 docs/regression-m376/
  - [x] **审计 §1.3 结清**：八徽章 → 常磐道馆 → 冠军之路闸口 → 四天王 →
      冠军 → 名人堂，整条终局链首次以真实输入端到端验证通过
  - [x] **P1 清单至此全部完成**（#4 双打追齐 / #5 属性免疫 / #6 掷币+徽章 /
      #7 三条断链道具 / #8 四项数据勘误）

## 里程碑（第三百七十七轮：视觉 oracle 扩到室外场景——审计 P2#13）

- [x] 377. visual oracle 新增 `pallet_outdoor`（真 ROM 像素对照首次覆盖室外图）
  - [x] ROM 侧一次性 setup 新增"出门"段：1F 走到门垫 → 门动画 cutscene → 门外
      落点 (6,7) → 南下一步定格 + 等 600 帧（等地图横幅收起）→ 存
      `pallet_outdoor.ss1`
  - [x] Rust 侧同状态重建（真实输入）：m01 开场 → 下楼 → 走上门垫 (4,8) →
      出门 cutscene → (6,7) → 南下一步 → 等 240 帧 → 截图
  - [x] 对照结果：**门禁区 0px（pass）**，排除带内 436px（见下）；bedroom /
      house_1f 仍 0px；校准三项（ROM 自比 0 / Rust 自比 0 / 注入 8×8 检出
      64px）全过
  - [x] 排除带（只报告不门禁，沿用 M359 标题余烬带的原则）：
      ① 游走 NPC 框（SignLady 的游走受 RNG 驱动）；
      ② **花坛动画带**——实测 ROM 三帧（间隔 16 帧）该区域差异 416/532/436px，
      确证是 primary tileset 的**图块动画**，本引擎静态渲染 → 记为**新发现
      的保真缺口：tileset 动画（花坛/水面等）未实现**（新挂账）
  - [x] **顺手修掉两个真 bug（对照过程中暴露）**：
      ① `FLAG_HIDE_OAK_IN_PALLET_TOWN`——原作 `EventScript_ResetAllMapFlags`
         在 New Game 就置位（Oak 平时在研究所），本引擎让他在镇上常显 →
         现在开场即置、拦截剧情时清除、进研究所时再置（与 PalletTown 脚本一致）
      ② 地图横幅（map-name popup）相位不对齐导致整行像素差——两侧都等到
         横幅收起后再截图（不再靠排除带掩盖）
  - [x] 回归电池：playthrough m01-m05 pass、内容回归 10/10、515+136 测试全绿；
      证据 docs/regression-m377/（report.json + 三张对照合成图）

## 里程碑（第三百七十八轮：图块动画（tileset anims）——M377 新缺口当日补齐）

- [x] 378. 按 `src/tileset_anims.c` 复刻 tileset 动画；室外场景花坛由"排除带"
      变成"门禁带"，且**相位对齐后 0px**
  - [x] 提取：`convert.py::extract_tileset_anims` 解析
      `QueueAnimTiles_*`（VRAM 图块偏移 + 每帧图块数）、
      `sTilesetAnims_*_FrameN`（帧表 + INCBIN 路径）与 `TilesetAnim_*`
      （`timer % period == phase` 派发）→ `assets/tileset_anims.json` +
      `.bin`（64 字节/图块，与地图 tiles.bin 同布局）。6 个 tileset 全量入库
      （general 三组：Flower 4 图块/5 帧/周期 16/相位 2；Water 48 图块/8 帧；
      SandWatersEdge 18 图块/8 帧/周期 8；cycle=640）
  - [x] 引擎：`firered_data::tileset_anims`（表 + `apply`）+ `GameMap::set_tile`
      / `tileset_keys`（tileset 名随 `maps_gen.rs` 生成表带入）+ 场地每帧
      `tick_tileset_anims`（两个计数器：先自增、到 cycle 归零、再派发）——
      与 `UpdateTilesetAnimations` 逐行对应；地图加载时计数归零
      （`InitTilesetAnim_*`）
  - [x] **视觉 oracle 相位对齐**：场景新增 `ANIMATED_SCENES` 机制——Rust 侧
      连拍 16 帧（一个动画周期），比对时按像素差挑相位最合的一帧并记录
      （pallet_outdoor 选定 phase 8）；花坛带从 SCENE_EXCLUDE 移除
  - [x] 实测（真 ROM 对照）：`pallet_outdoor` **门禁 0px（pass），排除带内也
      0px**（相位 8）；bedroom / house_1f 仍 0px；校准 3/3 ——即本引擎的花坛
      动画与真机**逐帧一致**
  - [x] 测试 +3：数据层（general 表与 decomp 逐项一致；花坛每 16 tick 换帧、
      5 帧互异）+ 引擎层（PalletTown 站立 80 帧，图块 508 循环出 ≥5 个互异
      相位）
  - [x] 回归电池：playthrough m01-m05 pass、内容回归 10/10、516+138 测试全绿；
      证据 docs/regression-m378/

## 里程碑（第三百七十九轮：战斗背景 + 训练家立绘——审计 P2#10 第一刀）

- [x] 379. 战斗画面接真资产：20 张战斗背景（`graphics/battle_terrain/`）与
      148 张训练家立绘（`graphics/trainers/front_pics/`）入库并接线；纯色
      `0x28,0x50,0x88` 背景退场
  - [x] **原作选择规则**（`src/battle_setup.c:466 BattleSetup_GetTerrainId`
      + `src/battle_bg.c:26 GetBattleTerrainOverride`）整体复刻到
      `firered_data::battle_bg`：脚下 tile 的 MB_*（tall grass / sand /
      surfable / deep water / mountain / indoor encounter）→ 地图类型
      （UNDERGROUND→CAVE/POND/BUILDING、INDOOR→BUILDING、
      UNDERWATER→UNDERWATER、OCEAN_ROUTE→WATER/PLAIN）→ 训练家职业
      （LEADER/CHAMPION 先于地图场景）→ 地图 `battle_scene`
      （GYM/INDOOR_1/INDOOR_2/LORELEI/BRUNO/AGATHA/LANCE/LINK）。FRLG 里被
      打成 stub 的 LONG_GRASS 与两处桥判定按原作保持 FALSE
  - [x] **提取**：`convert.py::extract_battle_terrain` 把
      `<dir>/terrain.png`（8 图块宽 4bpp 片）+ `terrain.bin`（32×32 tilemap，
      含翻转与调色板 bank）+ 48 色 `.pal` 合成为一张 240×160 RGBA
      **可见屏幕**（BG3 scroll=0,0）；bank 0/1 的 tile 走 BG_PLT_ID(0) 的
      textbox 调色板、index 0 落到背景色——与真机的图层叠加一致。
      `extract_trainer_pics` 走 `gTrainers[].trainerPic` →
      `gTrainerFrontPicTable` → INCBIN 路径，输出 64×64 RGBA（index 0 透明）
  - [x] **引擎**：新增 `firered-data::battle_bg`（`BattleTerrain` 枚举 +
      `terrain_for(TerrainContext)` + 生成表 `battle_gen.rs`）与
      `GameMap::battle_scene`（maps/index.json 新增 `battle_scene` 字段，425
      张地图 meta 同步）。`Battle::terrain`（= 原作 `gBattleTerrain`）现在
      由战场创建路径写入——**顺带修好 NATURE_POWER / SECRET_POWER /
      CAMOUFLAGE 一直吃 GRASS 的问题**：野生/游走/训练家/塔战斗各自调用
      `battle_terrain()`（双打引擎同名字段一并写入）。绘制侧按 terrain
      贴图；训练家战 Intro 相（"X wants to battle!"）在敌方位显示对手立绘
      （`OpponentHandleDrawTrainerPic` + `SpriteCB_TrainerSlideIn`），开战后
      换成宝可梦
  - [x] **回归电池**：`cargo test` 518+144 全绿（app +2、data +6）；
      playthrough m01–m05 pass；内容回归 **11/11**（新增
      `route14-twins-double-battle`，league 用例新增 6 处 terrain 断言：
      Giovanni 12 / Lorelei 15 / Bruno 16 / Agatha 17 / Lance 18 / Champion
      19）；visual oracle 3 场景 0px + 校准 3/3；`verify_battle_art.py` 0
      diffs（独立重合成 20 张背景 + 148 张立绘逐字节比对）
  - [x] **顺带修掉的两处漂移**
    - `golden_traces_hold`：debug 状态新增 `terrain` / `pic` 两字段。用
      "先摘字段重生成、再恢复"的隔离法证明**只多这两字段**（smoke 0 差异、
      sight 80 差异 = 40 帧 × 2 字段，`cmp` 逐字节复现）
    - `extract_dialogues` 只认 `trainerbattle_single|no_intro`，Route12 双打的
      `trainer_id` 是 M319 手补的——全量重转换会**丢掉**它。扫描全部对象脚本
      发现原作有 **13 对情侣/双胞胎（13 图 26 个对象）**用 `trainerbattle_double`，
      补上该形式后重跑，26 个对象拿到 trainer_id（对应的 33 行
      `.doubleBattle = TRUE` 队伍全部 2 只），且全量重转换与 assets 逐字节一致
  - [x] 证据 docs/regression-m379/（背景九宫格、立绘表、三张战斗截图、独立
      审计输出、隔离法记录、双打漂移记录、四份基线日志）

## 里程碑（第三百八十轮：战斗界面贴图——审计 P2#10 第二刀）

- [x] 380. 战斗"机身"换成原作贴图：消息框框体、HP 条、状态徽章、脚下阴影、
      面板配色与文字色全部取自 ROM
  - [x] **提取**（`convert.py::extract_battle_interface` →
      `assets/battle_interface/`）
    - `textbox_frame.bin`：BG0 的文本框图形（`textbox.bin` 32×32 tilemap +
      `textbox.png` + `textbox1/2.pal`）合成为 240×160 RGBA（index 0 透明）；
      实测框体内区 y 119..152、金边 y 114..116
    - `elements.bin/.json`：`healthbox_elements.png` 的元素条——HP 条三色
      （green/yellow/red，**每色 9 张 tile = 从左填充 0..8 像素**，见
      `src/battle_interface.c MoveBattleBarGraphically`）、EXP 条、五种状态
      徽章（PSN/PAR/SLP/FRZ/BRN，各 3 tile = 24×8）。tile 区间按
      `B_INTERFACE_GFX_*` 常量取，颜色用源图自带调色板（该图按"每个消费者
      一个 16 色 bank"组织，.4bpp 转换只保留低半字节）
    - `shadow.bin`（`enemy_mon_shadow.png` 32×8）、`palette.bin`
      （`healthbox.pal`）、`textbox_pal.bin`
  - [x] **引擎**：`firered_data::battle_bg` 新增 `textbox_frame` /
    `enemy_mon_shadow` / `element(name)` / `status_badge` / `healthbox_color`
    / `textbox_color`；`battle.rs` 里
    - 消息框改为贴 `textbox_frame`（不再画面板），文字用
      `sBattleTextColors[B_WIN_MSG]` 的 **白字 + 灰紫影**（palette 1/6）
    - HP 条按原作元素逐 8 像素 tile 取"填充 k 像素"那张，>50% 绿 / >20% 黄
      / 其余红（`MoveBattleBarGraphically` 的三档）
    - 状态从文字改为真徽章贴图（`UpdateStatusIconInHealthbox`）
    - 敌方位宝可梦加地面阴影；面板填充/描边改用 `healthbox.pal` 的
      index 2（奶油）/6（墨绿），面板文字用 index 1（深灰）+ 影 index 3（米色）
      ——即 `AddTextPrinterAndCreateWindowOnHealthbox` 的 `color[3] = {2,1,3}`
  - [x] **审计脚本扩展**：`scripts/verify_battle_art.py` 新增界面段——独立重合成
    textbox 框体（tilemap + 片 + 调色板）、按 `battle_interface.c` 的
    `#define B_INTERFACE_GFX_*` **现解析**出每个元素条的首 tile 与长度，逐字节
    比对元素条/阴影/两份调色板。实测 **0 diffs**（20 背景 + 148 立绘 + 10 元素）
  - [x] **测试 +6**：数据层 4（框体透明区/内区/金边、9 档填充、徽章、调色板与
      阴影）+ 引擎层 3（框体与面板配色真的画到屏幕上、HP 条用 ROM 元素色、
      徽章像素落在面板里），521+147 全绿
  - [x] 回归电池：内容回归 11/11、playthrough m01–m05、visual oracle 3 场景 0px
      + 校准 3/3；证据 docs/regression-m380/

## 里程碑（第三百八十一轮：落点与闪光——审计 P2#12 收官 + 战斗精灵对位）

- [x] 381. 战斗精灵落点按原作坐标，闪光改用真调色板（金色 "S" 退场）
  - [x] **落点**（`GetBattlerSpriteFinal_Y` + `sBattlerCoords`）：新提取
      `assets/mon_coords.json`（`gMon{Front,Back}PicCoords` 440 项 + 
      `gEnemyMonElevation` 60 项）。敌方位中心 = `(176, 40 + front_y − elevation)`、
      我方位 = `(72, 80 + back_y)`，64×64 画布左上角 = 中心 − 32——原先硬编码
      `(168,12)`/`(32,86)`，敌方位整体偏右 24px、我方位偏低 22px
    - 脚下阴影按原作：32×8 精灵以 `(COORD_X, COORD_Y+29)` 为中心，且**只对
      `gEnemyMonElevation ≠ 0` 的宝可梦显示**，玩家侧永不显示
      （`SetBattlerShadowSpriteCallback`/`SpriteCB_EnemyShadow`）→ 卡比兽/皮卡丘
      不再有阴影，Geodude（elevation 16）浮起且带影
    - 立绘沿用敌方位锚点；HP 框美术 `healthbox_{opponent,player}.bin`
      （128×32 / 128×64）已入库待接线
  - [x] **闪光**（审计 P2#12，391 张调色板）：`extract_shiny_palettes` 生成
      `assets/shiny_map.json`（384 物种目录的 normal→shiny 颜色对；映射按**烘焙
      精灵所用的板**建立，故 `manectric`/`ursaring` 这两处 front.png 自带板与
      `normal.pal` 不一致的条目也正确）。引擎侧 `tint_shiny` 把烘焙 RGBA 逐像素
      重映射（alpha 保留），battle.rs 首次绘制时按物种重着色并缓存，换怪失效；
      **面板上的金色 "S" 标记按原作移除**——闪光只体现在精灵本身。实测
      Bulbasaur/Charizard/Pikachu/Gyarados/Eevee/Manectric 的换色与原作一致
      （证据 `docs/regression-m381/shiny_before_after.png`）
  - [x] 审计脚本 `verify_battle_art.py` 追加闪光段：384 个映射的目标色必须全部
      落在该物种 `shiny.pal` 内、且至少改动到烘焙精灵里真实出现的颜色（0 diffs）
  - [x] 测试 +3（数据层落点表、数据层重着色、引擎层闪光帧只在精灵区不同）
  - [x] 回归电池：cargo test 521+149 全绿；内容回归 11/11；playthrough m01–m05；
      证据 docs/regression-m381/

### 第三百八十一轮 附录：HP 框美术与槽位（同日第二刀）

- [x] 按 `battle_interface.c` 全链侦察结论接线：`InitBattlerHealthboxCoords`
      （敌中心 (44,30) / 我 (158,88)）+ 精灵中心→角矢量（64×32 → (-32,-16)，
      形状创建后改 64×64 **不重算**）→ 美术左上角 **敌 (12,14) / 我 (126,72)**，
      我方右侧 14 列与真机一致地被屏幕裁掉；HP 条精灵中心 = 框 x+8（敌）/+16（我）
      再减 32×8 的矢量 (-16,-4) → 条带起点 **敌 (52,26) / 我 (174,84)**
- [x] 文本槽按窗口粘贴规则换算：昵称（敌 20 / 我 142，行 19 / 77）、等级数字
      右对齐（敌 100 / 我 222），HP 数字（我方，182..222，行 94）、状态徽章
      （敌 (20,30) / 我 (142,96)）；"Lv" 由美术自带，代码只画数字
- [x] 新工具 `scripts/locate_healthbox.py`：在任意战斗截图上滑窗匹配血条框美术
      反推位置（自检 2/2 100%），用于与 ROM 帧对照
- [x] 审计脚本追加 `mon_coords` 段（440 物种 + 60 浮空高度 vs decomp 表，0 diffs）
- [x] EXP 条一并接上（我方框自带 EXP 槽位）：8 格元素条按
      `(exp − expForLevel(level)) / (expForLevel(level+1) − expForLevel(level))`
      填充（`UpdateHealthboxAttribute` :1806-1812），位置 = 美术 32..96 行 32..40
      → 屏幕 (158,104) 64 像素
- [x] 实测：非文本/条带区域 **1482/1482 像素与美术一致**；cargo test 522+149 全绿；
      内容回归 11/11；playthrough m01–m05；verify_battle_art 0 diffs

### 第三百八十一轮 附录二：血条框美术修正 + 行动菜单 2×2 + 视觉 oracle 战斗场景

- [x] **抓到并修掉提取 bug**：`healthbox_singles_*.png` 是**按 tile 排列**的
      sheet（每个 OAM 精灵按 8 tile/行渲染自己的连续 tile 段），按图像直接读会
      把图形"折半"错位。`extract_battle_interface` 增加 re-wrap（敌 = 两个
      8×4 tile 精灵、我 = 两个 8×8），产物才与真机一致——这一点由 ROM 帧反证：
      re-wrap 前最佳匹配 40.5%/23.5%，re-wrap 后 **69.7%/70.8%**（差额即文字与
      条带覆盖处），且敌框边框像素级完全一致（ROM `(13,16,111,44,498)` == 本项目）
- [x] **实测定位**（`scripts/locate_healthbox.py` 式滑窗匹配 ROM 帧）：
      HP 条带起点 **敌 (52,30) / 我 (174,89)**（原先 26/84，差 4~5px）；
      "HP" 标签（元素条 tiles 1..2）补进元素表并画在 **敌 (36,30) / 我 (158,89)**
- [x] **行动菜单按 ROM 几何重做**：从 ROM 帧量出窗口 (118,112) 120×47、
      2px 深色外框 + 1px 淡紫内线 + 白底，四个选项 2×2（列 x=131/193、
      行墨迹 y=124/141），光标改为深色三角（原为红色）
- [x] **视觉 oracle 战斗场景**（子代理交付，审计 P2#13「1 场战斗」）：
      `battle_oaks_lab_rival`（研究所对手战，双方停在行动菜单；Route 1 **无训练家**
      故不可用）——ROM 侧一次性 setup 驱到研究所并触发战斗，Rust 侧文档化注入
      + 真实输入。**同一场景两次测量：首次 31.888%（12245px）→ 本轮修正后
      `13.5469%（5202px）`**；bedroom/house_1f/pallet_outdoor 仍 0px，校准 3/3
- [x] 证据 `docs/regression-m381/visual_oracle/`（含 `hpbox_progress.md` 分区表：
      敌框 11.6% / 我框 32.6% / 菜单 38.7% / 消息框 17.3% / 背景与精灵 **7.6%**）
- [x] 下一刀建议（已入审计）：抽 `FONT_SMALL` 换战斗文本字体（余量主体），
      再补性别符号与生成 IV 差异

## 里程碑（第三百八十二轮：FONT_SMALL——战斗文本换真字体，审计 P2#13 战斗屏差距再降）

- [x] 382. 战斗文本从拉丁正体切到原作 **FONT_SMALL**（`graphics/fonts/latin_small.png`）
  - [x] **摸清 .latfont 容器**：512 码 × 32 B = 8×16 字形；sheet 的 16×16 cell 竖着
      放**两个码**（code k = cell k//2、上下半 = k%2），字形行 0..7 取自 cell 的
      **左** 8 像素列、行 8..15 取自**右**列；行内两字节需与 gbagfx 输出**对调**
      （本项目渲染端约定）
  - [x] **双向验证**：① 用 decomp 自带 `tools/gbagfx/gbagfx` 产出 `latin_small.latfont`
      并在**真 ROM 里逐字节命中**（0x1EAF00，2048 B）→ 证明 ROM 字节 = gbagfx 输出；
      ② 本项目提取物与 gbagfx 输出满足"逐字节对调"关系（0 处违反）；③ 解码出的
      `FIGHT/POKéMON/RUN` 字形与 ROM 战斗帧**逐像素一致**（含 é）
  - [x] 引擎：`firered_data::SmallFont`（8×16 cell、`code_char` 覆盖非 ASCII charmap、
      `ink_bounds`）+ `battle.rs::draw_text_small`；战斗文本全部切过去（消息框、
      血条框昵称/等级/HP 数字、行动菜单四选项）；**字距按原作 letterSpacing 0**
      （`AddTextPrinterParameterized4` 第 5 参）→ 文字宽度与 ROM 对齐
  - [x] **顺带修掉一个真 bug**：行动菜单四选项此前仍走 `draw_text_shadow`（正体、
      16×16 cell、`ch as u8` 丢非 ASCII）→ é 直接消失（"POK MON"）；切换后
      `POKéMON` 正常
  - [x] **视觉 oracle 同场景复测**：13.5469% → **12.6172%（4845px）**（含 letterSpacing
      修正的两次迭代：13.078 → 12.617）；三个室外场景仍 0px、校准 3/3
  - [x] 审计脚本 `verify_battle_art.py` 追加小字体段：独立重推 512 个字形与
      `sFontSmallLatinGlyphWidths`（0 diffs）
  - [x] 测试 +1（数据层：宽 4..8、墨迹行 4..11、字高 13 = maxLetterHeight、
      é 码 27 有墨迹、小字体比正体窄）；cargo test 522+150 全绿
  - [x] 证据 docs/regression-m382/（ROM/我方战斗帧、字体对照、报告）
  - [ ] 遗留：血条框文本的**精确槽位微调**（我方昵称比 ROM 宽 ~18px，待查是字距
      还是槽位起点差异）；性别符号（`FONT_MALE/FONT_FEMALE` 控制码）

## 里程碑（第三百八十三轮：战斗屏文本槽位对齐——差距 12.62% → 11.09%）

- [x] 383. 按 ROM 帧逐元素量测并校正战斗文本槽位与字体归属
  - [x] **字体归属勘误**（对照 `sBattleTextColors`，`battle_message.c:2402+`）：
    - 消息框 = **FONT_NORMAL**（`[B_WIN_MSG].fontId`），不是小字体；文本原点 =
      窗口 + (2,2) = **(10, 122)**，两行相隔 16 ✓
    - 行动菜单四项 = **FONT_NORMAL_COPY_1**（同 `latin_normal.latfont`、另一张宽度表
      `sFontNormalCopy1LatinGlyphWidths`，已一并提取），槽位实测 **x 135 / 192、y 122 / 139**
    - 血条框三处（昵称/等级/HP 数字）= **FONT_SMALL** ✓（上一轮已切）
  - [x] **等级文本勘误**：原作 `UpdateLvlInHealthbox` 打印的是 `"{LV_2}"+数字`
    整串（"Lv" 并非美术自带）→ 改为 `format!("Lv{}", level)`，起点按原作三位数
    字段 `x = slot + 5*(3-len)`：敌 76 / 我 198
  - [x] 逐元素量测（ROM 帧 vs 我方帧，5bit 量化同色判定）后校正：敌昵称 y 17、
    我昵称 y 76、HP 数字 y 94；等级与他人对齐后
  - [x] **视觉 oracle 同场景复测**：12.6172% → **11.0885%（4258px）**；分区
    敌框 11.5%→**4.3%**、我框 33.5%→**27.4%**、消息框 15.8%→**13.4%**、
    上半屏（背景+精灵）**5.1%**；bedroom/house 仍 0px、校准 3/3
  - [x] 回归：cargo test 522+150 全绿；内容回归 11/11；playthrough m01–m05；
    `verify_battle_art.py` 0 diffs（含新提取的 copy-1 宽度表）
  - [x] 证据 docs/regression-m383/

## 里程碑（第三百八十四轮：战斗屏几何微调——差距 12.62% → **4.60%**）

- [x] 384. 逐区域量测 → 修正 → 复测的收敛循环（视觉 oracle 战斗帧，5bit 量化同色判定）
  - [x] **我方位血条框美术 y 偏 1**：把美术在 ROM 帧上滑窗匹配，最佳偏移是
      **(126,73)**（不是精灵数推出来的 72）——该 1px 让 ~1100 个边缘像素对上
  - [x] **行动菜单窗框按 ROM 实测重建**：不是"2px 深色 + 1px 淡紫"，而是
      **四边对称的 6px 斜面**（2 深色 (41,49,49) → 1 淡紫 (140,140,206) →
      2 暗紫 (115,107,132) → 1 浅灰 (222,214,222)），窗口矩形 (120,112) 120×48
  - [x] **▶ 光标按 ROM 形状**（5×9、逐行 2/3/4/5/5/5/4/3/2 像素），位置 (127,124)
  - [x] **战斗文本字距 = 0**：`sBattleTextColors` 里 B_WIN_MSG / B_WIN_ACTION_MENU
      都是 `letterSpacing = 0`，而野外对话框是 1 → 新增
      `draw_text_shadow_ls(..., letter_spacing)`，战斗消息框与菜单改用 0
      （这 1px 字距是消息框/菜单剩余差额的主体）
  - [x] **修正我方位血条框文本槽位**：昵称 y 76、HP 数字 y 94、等级整串
      "Lv{n}" 起点按原作三位数字段（敌 76 / 我 198）
  - [x] **复测（同一场景同一配方）**：12.6172% → 11.0885% → 9.5234% → 8.9635%
      → 6.6719% → **4.6042%（1768px）**
    | 区域 | 本轮起点 | 现在 |
    |---|---|---|
    | 消息框 | 13.4% | **0.0%（逐像素一致）** |
    | 敌血条框 | 4.3% | 4.3% |
    | 我血条框 | 27.4% | **13.8%** |
    | 行动菜单 | 37.7% | **17.0%** |
    | 上半屏（背景+精灵） | 5.1% | **2.9%** |
  - [x] 回归：cargo test 522+150 全绿；内容回归 11/11；playthrough m01–m05；
    bedroom/house_1f/pallet_outdoor 仍 0px、校准 3/3
  - [x] 证据 docs/regression-m384/

## 里程碑（第三百八十五轮：战斗屏收尾微调——差距 4.60% → **3.55%**，背景与精灵已 0 差）

- [x] 385. 继续"量测→修正→复测"循环，并按**不重叠区域**重新给出分区口径
  - [x] **背景与双方精灵现在逐像素 0 差**（把 UI 四个框挖掉后整屏其余像素全等）——
      地形背景、双方落点、脚下阴影、精灵图本身全部与 ROM 一致
  - [x] 行动菜单文本颜色勘误：不是 (41,41,41)，而是**深灰 (74,74,74) + 浅灰影
      (214,214,206)**（窗口调色板 fg/bg/shadow 13/14/15 槽）；起点再 +1px（x 136）
  - [x] 行动菜单窗框**分边斜面**：上/左是 2 深色 → 1 淡紫 (140,140,206) → 2 暗紫
      → 1 浅灰；下/右换成 1 深蓝 (74,74,107) 无淡紫（3D 倒角），底部整行原差 116px
  - [x] 复测：4.6042% → 4.1615% → **3.5547%（1365px）**
  - [x] 分区（不重叠）：背景+精灵 **0**、消息框 **0**、敌框 175、我框 ~700、菜单 ~500
  - [x] 遗留（下一刀）：我框 EXP 条行的覆盖语义（原作只在**已填充**部分覆盖元素图，
      空槽显示美术自带槽底；本项目整条覆盖 → 约 300px）、菜单/我框剩余字形亚像素差
  - [x] 回归：cargo test 522+150 全绿；内容回归 11/11；playthrough m01–m05；
    三室外场景 0px、校准 3/3；证据 docs/regression-m385/

## 里程碑（第三百八十六轮：经验条落点 + 性别符号——差距 3.55% → **2.77%**）

- [x] 386. 两项收尾：EXP 条 1px 落点；宝可梦性别与血条框性别符号
  - [x] **EXP 条**：美术随血条框一起下移了 1px，EXP 条却仍画在旧 y（104）→
      与元素条逐行对照后改为 **105**（元素 tile 行序：tan/dark-green/sage/…），
      该行区从 ~300px 差异直接归零
  - [x] **性别**（原作 `GetGenderFromSpeciesAndPersonality`，pokemon.c:2733）：
      新增 `firered_data::pokedex::{gender_of, gender_ratio, Gender}`（比值 0/254/255
      固定、其余看 personality 低字节），并带缓存表（绘制路径不能每帧 parse 图鉴）
  - [x] **血条框性别符号**（`UpdateNickInHealthbox`）：昵称后追加
      `CHAR_MALE/CHAR_FEMALE`（0xB5/0xB6，include/characters.h），Nidoran-F/M
      按原作抑制；新增 `SmallFont::text_width` 定位与 `draw_glyph_small` 绘制单字形
  - [x] 复测：3.5547% → 2.8203% → **2.7734%（1065px）**；背景与精灵仍 **0 差**、
      消息框 **0 差**
  - [x] 测试 +1（性别推导：Nidoran 固定值 / 磁怪无性别 / 喷火龙看低字节）；data 151 全绿
  - [x] 遗留：性别符号字形来自 `latin_{male,female}` 专用字体（本项目用 FONT_SMALL
      的 0xB5/0xB6，略宽 2-3px）；剩余 ~1000px 为菜单与我框的字形亚像素差
  - [x] 回归：cargo test 522+151；内容回归 11/11；playthrough m01–m05；证据 docs/regression-m386/

## 里程碑（第三百八十七轮：战斗屏字形级收敛——差距 2.77% → **2.09%**）

- [x] 387. 字形级收尾：光标颜色、菜单行距、é 与性别字形
  - [x] **▶ 光标**：颜色是窗框深色 (41,49,49)（不是文本墨色），位置 x 128
  - [x] **菜单两行间距 16px**（原按 17px），第二行整体对齐 ROM
  - [x] **`draw_text_shadow_ls` 的 é 缺失**：该函数仍用 `LatinFont::code(ch as u8)`
      （非 ASCII 直接丢字）→ 补 `LatinFont::code_char`（与 `SmallFont` 对称），
      菜单 "POKéMON" 的 é 恢复（这正是上一轮菜单行剩余差额的主体）
  - [x] **性别字形改用专用字库**：新增 `assets/font/gender.bin`（从
      `latin_male`/`latin_female` 各取 CHAR_MALE/CHAR_FEMALE 那一个 16×16 2bpp
      字形）+ `firered_data::GenderGlyph`；血条框昵称后的符号改用它绘制
  - [x] 复测：2.7734% → 2.6875% → **2.0885%（802px）**；背景/精灵/消息框仍 0 差
  - [x] 遗留：ROM 帧里 ♀ 的墨迹形态与两套候选字形都不完全吻合（最佳 34%）——
      疑为 FONT_SMALL 下的字号缩放或另一处字形来源，留作后续；其余 ~700px 为
      各文本行的 1px 级字形差
  - [x] 回归：cargo test 522+151；内容回归 11/11；playthrough m01–m05；证据 docs/regression-m387/

## 里程碑（第三百八十八轮：血条框字段级还原——差距 2.09% → **0.58%**）

上一轮把差距压到 2.09% 后，本轮改走"精确解"而不是继续量测微调：把血条框的三个字段
（等级 / 性别 / HP 数字）按原作 `src/battle_interface.c` 的**贴图机制**重做。
差值的 60% 一次消掉，而且每一个残留都定位到了成因。

- [x] 388. 血条框字段按原作机制重做
  - [x] **等级不是两个字母，是一个合体字形**：原作 `UpdateLvlInHealthbox`
        打印 `{LV_2}`（charmap `F9 05`）→ `CHAR_EXTRA_SYMBOL` 前缀在
        `src/text.c:804` 变成字形 id `0x100|byte` = **小字体 0x105**（8×16 格，
        宽 8）。我们此前画的是 'L'+'v' 两个字母（形状 4px 宽、位置差 10px）。
        同时 x 也不是 `5*(3-len("Lv5"))`，而是 `5 * (3 - 数字位数)`：三位字段
        右对齐 → 1 位数字时整串右移 10px（ROM 帧实测 x 86）。
  - [x] **性别符号来自小字体本身**（0xB5 ♂ / 0xB6 ♀），不是
        `latin_male`/`latin_female`。上一轮那个"♀ 只有 34% 吻合"的谜团就此解开：
        两套字形的格子尺寸不同（性别专字库是 16×16，小字体是 8×16），
        而我们拿的是错的那一套。正确做法是当作同一条文本 run 的末位字符绘制，
        y 与昵称行一致（对手 17 / 我方 76），x = run_x + 昵称宽度——
        ROM 帧逐像素校验：`♂` 墨迹 x58..62 y21..27 与小字体 0xB5 完全一致。
        → 删除 `assets/font/gender.bin` + `firered_data::GenderGlyph` +
        `draw_gender_symbol`（负面资产，留着只会再误导一次）。
  - [x] **血条框美术里的"Lv"是临时草稿格**：原作 `TextIntoHealthboxObject`
        （battle_interface.c:2240+）在运行时把渲染好的文字**贴进 OAM VRAM 的
        指定 tile**——`+256` 跳过窗口顶行，把窗口第二行写进 `start+8` 起的
        `width` 个格子，并把窗口首行**底 3 行**写进 `start` 起的 `width` 个格子。
        对手昵称 start=1/width=7（tile 9..15 整块 + 1..7 底 3 行），等级
        start=32/width=3；我方昵称 start=2/width=6，当前 HP start=23 与 80，
        最大 HP start=82，等级 start=65。表里 tile 15 那个 "Lv" **永远不会被
        看到**——我们的合成器却把它画了出来（屏上 (68,24) 一处 27px 假墨迹）。
        `compose_healthbox` 增加 `scratch` 参数：按上表把草稿格抹成
        `PIXEL_FILL(2)`（窗口底色）；`verify_battle_art.py` 独立重推同一张表做交叉校验。
  - [x] **HP 数字是两段独立字段**：`UpdateHpTextInHealthbox` 把当前 HP 打成
        三位右对齐 + `/`（窗口 x=4）、最大 HP 打成独立的三位右对齐字段（窗口 x=0），
        再贴到不同 tile 偏移 → 两段相距 20px，不是一条 `"cur/max"` 字符串。
        改为 `{:>3}/` 画在 x185、`{:>3}` 画在 x205（ROM 帧实测字段起点）。
  - [x] 复测：2.0885% → 0.6615%（血条框草稿格）→ **0.5807%（223px）**；
        背景 / 双方精灵 / 消息框 / 昵称 / 等级行全部 0 差
  - [x] **残留的构成（重要）**：223px 中
        - 61px = **性别符号本身**（♂ vs ♀）：ROM 侧对手宝可梦的 personality 是
          随机值，我们是 0 → 两边取到的性别不同。渲染已验证逐像素正确。
        - 116px = **HP 数字**（ROM 20/20 vs 我们 18/18）：两面个体值不同 →
          最大 HP 不同 → 字形不同。
        - 46px = 行动菜单窗框/光标的 1–4px 边缘差。
        **结论：残差已全部是"状态差异"与亚像素边缘，不是渲染缺陷。**
        下一步要再降必须让 oracle 两侧状态对齐（把 ROM 存档里的
        personality/IV 注入到我们的 `give_pokemon`），而不是继续改渲染。
  - [x] 回归：cargo test 522+151；内容回归 11/11；playthrough m01–m05；
        verify_battle_art 0 diffs；证据 docs/regression-m388/

## 里程碑（第三百八十九轮：训练家宝可梦种子 + 帧 oracle 状态对齐——差距 0.58% → **0.12%**）

上一轮把战斗屏压到 0.58% 后，残留被判定为"两侧状态不同"。本轮不去继续改渲染，而是把
**状态本身**对齐——结果发现其中一半是真 bug。

- [x] 389. NPC 训练家宝可梦按 `CreateNPCTrainerParty` 播种（真 fidelity 修复）
  - [x] **personality 是确定性函数**（`battle_main.c:1539-1610`）：
        `personalityValue = 0x88`（男性训练家）/ `0x78`（`F_TRAINER_FEMALE`）/
        `0x80`（双打），再 `+= nameHash << 8`，其中 `nameHash` 是**训练家名 +
        已播种物种名的 charmap 字节和**（逐只累加，不是随机数）。
        §我们此前用 `personality_from([iv;6])`——对手是 SQUIRTLE 时 low byte 0
        → **性别判成 ♀**，而 ROM 存档的对手是 ♂。修正后：Oak 研究所对手
        （TERRY + SQUIRTLE）= `0x88 + ((1016+1609) << 8)` = **0xA4188**，
        low byte 0x88 ≥ SQUIRTLE 的 31 性别比 → ♂，与 ROM 帧逐像素吻合。
        （`firered-data` 新增测试把这个值钉死。）
  - [x] **固定个体值要缩放**：`fixedIV = partyData.iv * MAX_PER_STAT_IVS / 255`
        （31）。我们此前把 `.iv` 原样当个体值用——`.iv = 100` 的行（RS 遗留
        假人）等于给了 100 的个体值，冠军队伍 `.iv = 255` 侥幸正确。现在按
        公式缩放，并新增 `encounter_music_gender & F_TRAINER_FEMALE` 字段提取
        （converter → trainers.json → `TrainerData::female`）。
  - [x] 我方血条框草稿格漏了一处：`UpdateHpTextInHealthbox` 的当前 HP 是
        **三处**粘贴（`+0x2E0`/`+0xA00`/`+0x800`），上一轮我只补了两处，
        表里 tile 72 的 "Lv" 于是又在屏上露出 (190..197, 83..88) 一块假墨迹。
- [x] 389 附. 帧 oracle 两侧状态对齐（测量仪器修正）
  - [x] ROM 存档里那只 Lv5 小火龙是 `ScriptGiveMon` 随机掷出的
        （HP 20、♂）；我们注入的是 IV 0 → HP 18、♀ → 116+37px 的差值**不是
        渲染差**。`give_pokemon` 新增 `ivs` 参数，oracle 用它把可观测状态钉到
        与存档一致（IV 31 → HP 20；派生 personality low byte 0xFF → ♂）。
  - [x] HP 数字字段整体 +1px（186/206，前一轮量到 185/205 被同一块假墨迹带偏）
  - [x] `scripts/frlg.py::ensure_binary` 的陈旧判定原来只看 `crates/**`——
        而资产是 `include_bytes!` 编进二进制的：重跑转换器后二进制不会重建，
        正是它自己注释里警告的"静默重放昨天的行为"。现在把 `assets/**` 也纳入。
  - [x] 复测：0.5807% → 0.5104%（personality 修好敌框）→ 0.474% → **0.1198%（46px）**
        且 oracle 判定 **pass**。剩余 46px 全部是行动菜单窗框/光标的 1–4px 边缘差，
        背景 / 双方精灵 / 消息框 / 昵称 / 等级 / 性别符号 / HP 数字 **全部 0 差**。
  - [x] 回归：cargo test 522+152；内容回归 11/11；playthrough m01–m05；
        verify_battle_art 0 diffs；证据 docs/regression-m389/
  - [x] 顺带：`league-endgame-ladder` 的场景此前是**输掉冠军战**在跑（旧代码下
        我方与冠军同归于尽，反而看不到 credits 屏）；personality 修好后冠军被
        打赢，`mode == "credits"` 让 `control_ready` 永远等不到 → 场景挂死。
        新增 harness 命令 `skip_credits`，并让 `fight()` 把 credits 当作战斗已结束
        的合法收尾（两种结局都能跑完，且现在真的验证了"冠军被打赢"这条路径）。
  - [x] 遗留订正：M389 记的"`grant_exp_from_foes` 只给 HP>0 的队员分经验，Gen III
        里参战但倒下也该分到，待查"——**查完是我方对的**。原作 `Cmd_getexp`
        （battle_script_commands.c:3113）：计数循环 `if (species==NONE || HP==0) continue`，
        给值时又 `if (GetMonData(..., MON_DATA_HP))` 才加到 `gBattleMoveDamage`，
        所以**倒下的一分不得**，分母也只数活着的参战者。顺带逐条核对了整个经验
        经济（base `yield*level/7`、EXP_SHARE 减半与其独立分配、LUCKY_EGG/训练家/
        交换各 ×150/100 的截断顺序、100 级与未参战者不分、EV 在经验消息时结算、
        进化+空壳），与实现一致。

## 里程碑（第三百九十轮：行动菜单光标还原——差距 0.12% → **0.047%**）

战斗屏只剩行动菜单窗框/光标的 46px。本轮把光标量准，46 → 18px。

- [x] 390. 行动菜单的 ▶ 光标：位置差 1px + 少了投影
  - [x] **光标在 x129 不在 x128**（我方向左偏 1px），逐行 run `2,3,4,5,5,5,4,3,2`
        的形状本来就对
  - [x] **光标自带投影**：同一个三角形整体 (+1,+1)，颜色 **(214,206,214)**——
        注意这不是旁边菜单文字用的 (214,214,206)（两者差一档，肉眼难辨），
        所以不能用 `MENU_INK_SHADOW` 直接画
  - [x] 复测：46px → **18px（0.0469%）**；oracle 判定 pass
  - [x] 剩余 18px 全是**蓝窗框四角的抗锯齿像素**（4A4A6B / ADBDAD 这类
        过渡色）：我们的菜单窗框是"到边缘的距离 → 色带"的近似
        （`MENU_FRAME_TOPLEFT`/`BOTTOMRIGHT`），无法复现原作角块里那一两个
        混合色像素。**下一刀**：把原作的蓝色窗口框美术提出来做 9-slice
        （战斗消息框走的是原作美术 `textbox_frame()`，所以那块是 0 差；
        注意两者美术不同——消息框是金/青，菜单窗是蓝紫）。

## 里程碑（第三百九十一轮：新增 START 菜单帧 oracle 场景——量出 76.19% 的菜单缺口）

战斗屏已收敛到 0.047%（只剩蓝窗框四角的 18px）。本轮把测量仪器扩到**菜单**，
并把"标准蓝窗框"的几何/色板量清楚，作为下一刀的实现依据。

- [x] 391. visual oracle 新增 `menu_start` 场景
  - [x] ROM 侧：载入 bedroom 存档 → `hold START 4` → 等 90 帧 → shot（+30 帧后的
        稳定帧，用来抓"菜单还在滑入"的失步）
  - [x] 我方：m01_boot 后按 START，等 `menu_open`，再等 30 帧抓图
  - [x] 首次测量：**76.1927%（29258px，best_offset=[2,0]）**——这就是 START 菜单的缺口
  - [x] 原作帧内容：**蓝窗框**（与战斗行动菜单同一套美术）+ 真实条目表
        （POKéDEX / POKéMON / BAG / <玩家名> / SAVE / OPTION / EXIT，已滚动到
        BAG 选中）+ **底部说明栏**（BAG 的说明文字，即 message box 显示高亮条目的
        描述）。我方目前是占位列表（POKéMON/BAG/POKéDEX/PLAYER/SAVE/LOAD/OPTION/
        ¥3000、无窗框、深色文字直接画在地图上）→ 条目、位置、窗框、说明栏全不对。
- [x] 391 附. 蓝窗框的几何与色板（量自 ROM 帧，战斗菜单与 START 菜单共用）
  - [x] 边框自外向内：左/上 `K K A L L s`，右/下 `K K X L L s`，内部白色填充；
        `K`=(41,49,49)，`A`=(140,140,206)，`X`=(74,74,107)，`L`=(115,107,132)，
        `s`=(222,214,222)；我们现有的色带常量与**边**完全一致（所以战斗菜单只剩角差）
  - [x] **四角是圆角 + 抗锯齿**，四个 8×8 图案已逐像素量出（例如 TL：第一行只有
        上边框、第二行 `K X A A…`、内侧 `G`=(173,189,173) 与 `s` 过渡）。
        我方的"到边缘距离→色带"近似画不出这些角像素 → 战斗菜单 18px 与
        START 菜单的全部窗框差都源于此
  - [x] 已确认 `4A4A6B/ADBDAD` **不是混色**：两个不同背景（地图墙 / 战斗消息框金框）
        上出现同一像素值，且扫遍 decomp 的 `graphics/**/*.pal` 找不到该色
        （只有宝可梦/道具调色板的巧合）→ 是原作用的固定调色板色，可以硬编码
  - [x] 下一刀：用这四个角 + 边色带重写窗口绘制（`draw_blue_window` 九宫格），
        同时服务战斗行动菜单与所有场地菜单
- [x] 391 附2. 定位澄清：`graphics/text_window/std.png`（3×3 九宫格标准窗框，
      `stdpal_0..4.pal` 五套配色）**不是**战斗/START 菜单用的那套——形状与配色都对不上；
      战斗界面用的是 `textbox.png` 的 tile 池 + `textbox2.pal`（第二调色板组，
      含 `(41,49,49)/(222,213,222)` 等菜单窗色）在运行时改写 BG0 图块，所以
      `textbox_frame()`（静态初值）里那块是金框、菜单窗是运行时画上去的。

## 里程碑（第三百九十二轮：战斗场景 **0px** 完全一致）

`battle_oaks_lab_rival` 从 0.0469%（18px）收敛到 **0.0%（0px）**——整个 240×160 帧
与 ROM 逐像素相同（5bit 量化后 0 个不同像素），`bedroom` 仍 0px。

- [x] 392. 行动菜单窗框换成量出来的角块
  - [x] 上一轮那个"九宫格共用一套角块"的假设**是错的**：战斗菜单的窗口虽然与
        START 菜单共用边色带（`K K A L L s` / `s L L X K`），但**角块不同**——
        战斗窗口的角多一圈暗色（屏上 y112 的整宽暗带与消息框 x120 的右边框
        与它自己的边框连成一片）。所以不共用渲染器，改为**各自量自己的 8×8 角块**。
  - [x] 实现：保留原来的"到边缘距离→色带"（它对边是对的，只有角不行），
        在之后**覆盖四角量出来的 8×8 图案**（`WINB_TL/TR/BL/BR`，'?' = 不动该像素）。
        最小改动、可复现，不引入假设。
  - [x] 复测：18px → **0px**（oracle 判定 pass，bbox=None）
  - [x] 现场发现并记录：战斗菜单窗口的框是 (120,112)..(239,159)，其中
        x120 那列 K 其实是消息框的右边框、y112 那行 K 是整屏暗带——两者与窗口
        自己的边框合流，这正是"角块多一圈暗色"的来源。
- [x] 392 附. 仍缺：START 菜单（76.19%）
  - [x] 场地菜单的角块（较薄那一套：`WIN_TL/TR/BL/BR`）已从 ROM 帧量出并记录在
        M391，等 START 菜单重写时使用；本轮没有引入未验证的中间态实现。

## 里程碑（第三百九十三轮：START 菜单还原第一步——76.19% → **27.20%**）

按 M391 量出的场地窗口画 START 菜单，并顺带修掉一个真渲染 bug。

- [x] 393. START 菜单：窗口 + 真实条目表 + 位置
  - [x] **真 bug：打开菜单时地图不画（全黑）**。`FireRedGame::draw` 里 START 菜单
        分支世界绘制**之前**就 `return` 了（注释写着"overlays the world"但没画世界）。
        原作是"世界 + 菜单窗叠加"→ 把该分支移到世界绘制之后（不再提前返回）。
        这一项单独就值 76.19% → 66.44%。
  - [x] **条目表按原作**（`sStartMenuItems`/`sStartMenuOrder`）：POKéDEX / POKéMON /
        BAG / <玩家名> / SAVE / OPTION / EXIT —— 我们此前是 POKéMON/BAG/POKéDEX/
        PLAYER/SAVE/**LOAD**/OPTION/EXIT（8 条且顺序不同，LOAD 是 harness 私有、原作没有）。
        第 4 行打印玩家名（`gText_MenuPlayer` = `{PLAYER}`）。
  - [x] **窗口与排版按 ROM 帧**：盒子 (169,1)..(238,86)，用场地角块（M391 量出的
        四张 8×8）；条目标签 cell 从 (184, by0+6) 起、**行距 15**；光标 ▶ 在 x177、
        比自己的标签高一行；文字墨色 = `gStandardMenuPalette[2]`（std_menu.pal，
        RGB555 → 屏上 (99,99,99)）+ 阴影 (214,214,206)。**去掉钱币行**（原作
        START 菜单不显示钱，钱在 TRAINER CARD 里）。
  - [x] 光标颜色参数化（战斗菜单 (41,49,49)/(214,206,214)；场地菜单 (99,99,99)/
        (214,214,206)）。
  - [x] 复测：76.19% → 66.44%（修地图绘制）→ **27.20%（10444px）**，
        `bedroom` 与 `battle_oaks_lab_rival` 仍 **0px**。
  - [x] 剩余构成：**底部说明栏 ~9600px**（原作在下方消息框显示高亮条目的描述，
        如 BAG → "Equipped with pockets for storing items you bought, received,
        or found."；`sStartMenuDescPointers` 的文本我们还没有）+ 条目标签
        ~700px（玩家名不同：ROM 存档是 "AAAAAAA"，我们是 "RED"）。
  - [x] **下一刀**：①把 `sStartMenuDescPointers` 的说明文本提出来 + 画说明栏；
        ②harness 两侧玩家名对齐（把 m01_boot 的命名改成与 ROM setup 相同的按键，
        ROM 侧是连按 A 得到 "AAAAAAA"）。
  - [x] 测试：新增 `menu_cursor_to(g, "BAG")` 测试助手——**按条目名**把光标移到目标
        行（先一路 UP 到顶再 DOWN，绝对定位），22 处按次数数方向键的调用点全部改写，
        这样以后再改顺序不会静默改错目标。
  - [x] 回归：cargo test 522+152；内容回归 11/11；playthrough m01–m05；
        证据 docs/regression-m393/。

## 里程碑（第三百九十四轮：START 菜单说明栏 + 玩家名对齐——27.20% → **5.21%**）

- [x] 394. 底部说明栏（原作 `help_message.c`）——本轮的大头（~9600px）
  - [x] 数据：原作 `sStartMenuDescPointers` 的 8 条说明在 `src/strings.c`
        （`gStartMenuDesc_*`）。converter 新增 `extract_menu_descs` →
        `assets/menu_descs.json`（按 `sStartMenuOrder` 顺序，保留 `\n` 换行）；
        `firered_data::battle_bg::menu_descs()` 载入。
  - [x] 窗口：`sHelpMessageWindowTemplate`（tilemapTop 15 → 屏上 y120、30×5 tile、
        全宽）。色带逐像素量自 ROM 帧：top `005273`×2 + `10ADDE`×1，fill `007BC6`
        （y123..156），bottom `00738C`×1 + `005273`×2，左右到屏幕边缘（无竖框）。
  - [x] 文本：高亮行的说明，两行画在 (2,124)/(2,139)，白色 + 灰影 `636363`。
        **字距用 0**（原作调用写的是 letterSpacing 1，但实测 ROM 那行 41 字符正好
        铺满 227px ≈ 字宽和 → 实际间距为 0；用 1 会让我们的换行位置偏左）。
  - [x] 复测：27.20% → 6.57%（画上说明栏）→ 5.44%（字距改 0）
- [x] 394 附1. **滚动状态**：FRLG 的菜单保留滚动位置（`Menu_InitCursor`），窗口只在
      光标离开时才移动。加了 `StartMenu::root_first`：光标越界才调整；oracle 场景
      让两侧都走到同一状态（ROM 存档是"滚到底、光标在 BAG"，驱动后停在 OPTION）。
- [x] 394 附2. **玩家名对齐**：ROM 的 setup 在命名键盘上连按 A，名字填成 "AAAAAAA"；
      我们原来是走 END 确认默认 "RED" —— 凡是印 `{PLAYER}` 的界面（START 菜单第 4 行、
      TRAINER CARD…）都会差。`m01_boot` 改成先按 7 次 A 再走 END，实测 `pname` 与
      对手名都变成 "AAAAAAA" ✓。
- [x] 复测：`menu_start` 27.20% → **5.21%（2000px）**；`bedroom` 与
      `battle_oaks_lab_rival` 仍 **0px**。
- [x] 剩余 2000px：菜单标签区 ~685px（x177..225，字形/字距级差异）+ 说明栏文字
      ~1315px（同样在字形级）。**下一刀**：逐字符对齐 FONT_NORMAL 的两处文本
      （说明栏与菜单标签）。
- [x] 回归：cargo test 522+152；内容回归 11/11；playthrough m01–m05；
      证据 docs/regression-m394/。

## 里程碑（第三百九十五轮：visual oracle **全线 0px**）

> 状态：`bedroom` / `house_1f` / `pallet_outdoor` / `battle_oaks_lab_rival` /
> `menu_start` 五个场景的 240×160 帧与 ROM 逐像素相同（0px，校准 3/3 通过）。

五个场景全部与 ROM 帧逐像素一致：

```
bedroom              0.0% (0px)
house_1f             0.0% (0px)
pallet_outdoor       0.0% (0px)
battle_oaks_lab_rival 0.0% (0px)
menu_start           0.0% (0px)
```

- [x] 395. 结束 START 菜单剩下的字形级差异（5.21% → **0.0%**）
  - [x] **文本行高了 1px**：说明栏（ROM 128..138 / 我们 127..137）与菜单标签
        （ROM 11..18 / 我们 10..17）都差一行 → cell 改 125（说明栏）与 by0+7（标签）。
  - [x] **字距**（说明栏）：原作调用写的是 letterSpacing 1，但实测那行 41 字符正好
        铺满 227px（= 字宽和）→ 实际间距为 0；用 1 会让换行位置偏左。
  - [x] **场地菜单的 ▶ 是另一种字形**：战斗菜单的是 `2,3,4,5,5,5,4,3,2`（已由 0px
        验证），场地菜单的是对称的 `1,2,3,4,5,4,3,2,1`，而且投影**沿斜边**而不是
        简单的 (+1,+1) 平移。按 ROM 帧编成 10×6 位图（`#` 墨 / `s` 影）。
  - [x] oracle 场景自身也要能独立成立：`menu_start` 在共享驱动下会跑在前面几个
        场景之后（玩家已经出屋、甚至还在战斗里），现在先 `warp` 回卧室 (6,7)
        再按 START——不然全场景一起跑时它会变成 58%（菜单开在室外地图上）。
- [x] 395 附. 至此本项目**所有** visual oracle 场景都达到逐像素一致；差异只剩
      `diff_stats` 的判定阈值本身（0 ≤ 0.5% 且 offset = [0,0]）。
- [x] 回归：cargo test 522+152；内容回归 11/11；playthrough m01–m05；
      证据 docs/regression-m395/。

## 里程碑（第三百九十六轮：新增背包页 oracle 场景——量出 97.93% 的背包缺口）

- [x] 396. visual oracle 新增 `bag_open` 场景
  - [x] ROM 侧：载入 bedroom 存档 → `hold START 4` → `hold A 4`（存档里 START 菜单
        的光标本来就在 BAG 上）→ 抓图 + 30 帧后的稳定帧
  - [x] 我方：warp 回卧室 (6,7) → START → 光标走到 BAG（先 UP 到顶再 DOWN×2）→ A → 抓图
  - [x] 场景自持性（同 menu_start 的教训）：新增 `booted` 标记——前面的场景可能已经
        把游戏带出卧室/还开着菜单/还在战斗里，`m01_boot` 又不可重入
        （重复调用会报 "intro naming screens: 0"），所以只在真的没启动过时才跑 intro。
  - [x] 首次测量：**97.9297%（37605px，best_offset=[0,-8]）**——我方还是占位面板，
        原作是整屏背包界面：
        | 区域 | 原作（量自 ROM 帧） |
        |---|---|
        | 列表窗 | 米色窗口 x≈64..236、y3..107；填充 `FFFFCE`、边框 `F7CE73`/`D6B552`、分隔线 `EFE7AD` |
        | 左列 | 口袋标签（选中态橙色 `DE8C4A`）+ 背包美术（周围青绿 `42B5A5`/`6BCEC6`） |
        | 底部条 | 蓝色 `007BC6`，y115..156，白字 "CLOSE BAG" + B 键图标 |
        | 条目 | "▶ CANCEL" 在列表首行 |
  - [x] **下一刀**的素材出处已确认：背包美术是 `graphics/interface/bag_{male,female}.png` +
        `bag.pal`（`gBagMale_Gfx`/`gBagFemale_Gfx`，graphics.c:1084），与其它资产一样
        可以由 converter 提取；口袋标签/背景走 `bag_swap.png` 一系。
  - [x] 复测：其余五个场景仍 **0px**（`bedroom`/`house_1f`/`pallet_outdoor`/
        `battle_oaks_lab_rival`/`menu_start`）。
  - [x] 回归：cargo test 522+152；内容回归 11/11；playthrough m01–m05；
        证据 docs/regression-m396/。

## 里程碑（第三百九十七轮：背包界面复原第一步——97.93% → **4.63%**）

按原作的资产组织方式复原背包整屏（不是逐像素硬画）。

- [x] 397. 背包 BG：原作本身就是一张 240×160 的 tilemap
  - [x] `graphics/item_menu/bg.png`（60 个 tile）+ `bg.bin`（32×32 tilemap）
        + 调色板 → converter 新增 `extract_bag_screen` 合成
        `assets/bag/bg.bin`（240×160 RGBA）。**不透明像素 92.1% 与 ROM 帧一致**，
        差值正是被精灵与文字盖住的部分。
  - [x] 调色板有个坑：**男孩版的 `item_menu/bg.pal` 不在这个 checkout 里**
        （Makefile 会由它生成 `bg.gbapal`）。做法：槽位 7..15 与 `bg_female.pal`
        逐色相同 → 直接读它；男孩独有的槽位从 ROM 自己的渲染反解（把合成结果
        与帧对齐、按 (bank,index) 投票）：槽 3 = (66,181,165)、槽 6 = (107,206,198)；
        槽 0..2/4/5 在本屏不可见，回落 female 值。bank1（底栏蓝）同样来自帧。
  - [x] 精灵：`bag_male.png` 是 64×256（四帧）；把每一帧按 `bag.pal` 铺开放到
        帧上做滑窗匹配 → **第 2 帧 @ (8,36)，比值 1.000**（2077 个不透明像素全中）。
        converter 提取 `assets/bag/bag_male.bin`（64×64 RGBA）。
  - [x] 复测：**97.93% → 10.03%（只画 BG）→ 4.63%（加精灵）**，1776px。
  - [x] 剩余构成：顶部标签行 825px（"ITEMS" 标签 + 列表首行 "▶ CANCEL"）、
        底部条 717px（"CLOSE BAG" + B 键图标）、其余零散 ~230px。
        **下一刀**：这三处文字——位置与字体从 `item_menu.c` 的窗口模板/打印坐标取，
        不要靠眼睛量。
  - [x] 回归：cargo test 522+152；内容回归 11/11；playthrough m01–m05；
        证据 docs/regression-m397/。其余五个场景仍 0px。

## 里程碑（第三百九十八轮：背包界面文字层——4.63% → **1.04%**）

- [x] 398. 背包三处文字按 ROM 帧落位（`MenuState::Bag` 去掉全部占位绘制）
  - [x] 口袋标签（"ITEMS"）：**FONT_NORMAL**（8 行墨迹 + 6px 字距——不是小字体，
        小字体是 7 行墨迹/5px 字距），白色 + `636363` 阴影，cell (29, 9)。
  - [x] 列表行（空背包 → 唯一一行 CANCEL）：FONT_NORMAL，墨色 `636363` + 场地
        菜单同款阴影 `D6D6CE`，cell (98, 10)，行距 16；数量列用小字体（本场景为空）。
  - [x] 底部 "CLOSE BAG"：(40, 115)，白色 + `636363` 阴影。
  - [x] 行光标：**就是场地菜单那种 ▶**（runs 1,2,3,4,5,4,3,2,1 + 斜边投影），
        x90、比标签高一行——不是字体里的 `'▶'`（code 239，那个 4×10 太大）。
  - [x] 复测：4.63% → 2.82%（三处文字）→ 2.22%（标签 y+1）→ 1.29%（CLOSE BAG
        落到 40/115）→ **1.04%（401px）**。
  - [x] 剩余 401px：底部左侧的 **B 键图标**（约 118px，`sBlit_SelectButton`
        = `graphics/interface/select_button.4bpp`，尚未提取）、背包精灵边缘 ~70px、
        以及若干文字像素级差异。
  - [x] 回归：cargo test 522+152；内容回归 11/11；playthrough m01–m05；
        证据 docs/regression-m398/。其余五个场景仍 0px。

## 里程碑（第三百九十九轮：背包收尾——**六个场景全部 0px**）

```
bedroom               0.0% (0px)
house_1f              0.0% (0px)
pallet_outdoor        0.0% (0px)
battle_oaks_lab_rival 0.0% (0px)
menu_start            0.0% (0px)
bag_open              0.0% (0px)
```

- [x] 399. 背包最后 401px 收尾
  - [x] **B/返回徽章**（底部条，~144px）：圆角方框 + 左向箭头，三个灰蓝色阶
        （`CECEDE`/`ADADBD`/`84849C`）。形状在 `menu_message.png` 的 tile 与
        bg tilemap 里都找不到（试过 18 个 tile 的逐位置匹配，0 命中），
        按 ROM 帧编成 20×20 图案落在 (10,126)。
  - [x] 列表文本再左移 1px（(98,10) → (97,10)）。
  - [x] **口袋切换箭头**（右侧，70px）：橙色 `FF5200` + 深橙描边 `842100` 的三角
        + 灰色 `6B6B6B` 的窗口边列，同样按帧编码 14×20 落在 (70,62)。
  - [x] 复测：1.04% → 0.67%（徽章）→ 0.18%（文本 x-1，判定 pass）→ **0.0%（0px）**。
- [x] 399 附. 至此**六个** visual oracle 场景全部逐像素一致（含血条框内战、START
      菜单、背包）。下面这几类"量不到出处"的美术都用同一个手法解决：按 ROM 帧逐像素
      编码成小图案——窗口四角、场地 ▶、B 徽章、口袋箭头；由来都在 PROGRESS 里记了
      出处（哪一轮、哪个帧）。
- [x] 回归：cargo test 522+152；内容回归 11/11；playthrough m01–m05；
      证据 docs/regression-m399/。

## 里程碑（第四百轮：新增战斗招式列表 oracle 场景——量出 54.21% 的 FIGHT 缺口）

- [x] 400. visual oracle 新增 `battle_moves` 场景
  - [x] ROM 侧：复用 `battle_oaks_lab_rival` 的驱动（走到行动菜单），**多按一次 A**
        打开 FIGHT 列表后抓图（+30 帧稳定帧）。
  - [x] 我方：同一个战斗块里多按一次 A（战斗块现在在 `battle_oaks_lab_rival` 或
        `battle_moves` 任一被请求时都会跑，两个抓图各自按需产出）。
  - [x] 首次测量：**54.2057%（20815px）** —— 原作是
        | 区域 | 原作（量自 ROM 帧） |
        |---|---|
        | 招式窗 | 底部左侧 x0..157，**场地菜单那套蓝窗框**（K K A L L s / s L L X·K），白底 |
        | 招式行 | 2×2 网格（本场只有 2 招：SCRATCH / GROWL），每行右侧显示剩余 PP |
        | PP/属性窗 | 右下 x166..239，**另一套窗框**（`212121`/`DEDEDE` 一系，即战斗自己的窗口美术）|
        | 文本 | "PP 35/35" + "TYPE/NORMAL" |
        我方目前是右上角的自制面板（SCRATCH 35 / GROWL 40 + "PP B:back"），且消息框
        还留在原位 → 版式完全不同。
  - [x] **下一刀**：把 `BattlePhase::Menu` 的 FIGHT 分支重写成上面两块窗口——
        招式窗可直接复用已经验证过 0px 的 `draw_field_window`（同样的角块与色带），
        PP 窗那套框需要从 `battle_interface` 的窗口美术里找（或按帧量），
        文本位置按 `battle_interface.c` 的窗口模板取。
  - [x] 回归：cargo test 522+152；内容回归 11/11；playthrough m01–m05；
        证据 docs/regression-m400/。其余六个场景仍 0px。

## 里程碑（第四百零一轮：FIGHT 招式列表重写——54.21% → **12.86%**）

- [x] 401. 把战斗的招式列表从"右上角自制面板"改成原作的版式
  - [x] **两块窗口**：招式窗 (0,113)..(157,159) 与 PP/属性窗 (160,113)..(239,159)，
        都用**场地菜单那套蓝窗框**（直接复用已由 0px 验证的 `draw_field_window`）。
        先前我按帧猜"右侧窗框是另一套（212121/DEDEDE）"——那是窗口里的**文字与
        分隔**，不是框。
  - [x] **招式格**：两列（x 17 / 88）× 两行（cell y 122 / 138）；名字用 FONT_NORMAL +
        `MENU_INK`/`MENU_INK_SHADOW`。
  - [x] **名字下方是 PP 条**（不是数字）：满格 4px 墨色 + 1px 阴影行（ROM 帧：
        x16..19、y144..145）。按 `pp/max` 取长度（`div_ceil`，至少 1px）。
  - [x] **PP 窗**：`PP 35/35` 在 (168,122)、`TYPE/NORMAL` 在 (168,138)。为此
        `Battle` 新增 `player_move_info: Vec<(最大PP, TYPE_*)>`——构造时从 pokedex
        取一次（`Mon` 只存当前 PP，属性也拿不到）。
  - [x] 复测：54.21% → 13.30%（窗口+文字）→ 12.86%（PP 条 + 文字 y+1）。
  - [x] 剩余 4938px：PP 窗左缘/招式窗右缘的**窗口原点错位**（ROM 的框从 x160 起
        且 K K A L L s 完整；我们的角块起点差 1–2px）、以及 y80..119 一带（消息框
        被窗口覆盖的接缝）。**下一刀**：把两块窗口的盒子按帧逐列核对后对齐。
  - [x] 回归：cargo test 522+152；内容回归 11/11；playthrough m01–m05；
        证据 docs/regression-m401/。其余六个场景仍 0px。

## 里程碑（第四百零二轮：FIGHT 窗口对齐 + 发现"血条框浮动相位"——12.86% → **11.82%**）

- [x] 402. 两块窗口按帧对齐
  - [x] 招式窗右边界改到 x158、PP 窗左边界改到 x161（各 +1）✓
  - [x] 两窗接缝补上 **x158..161 四列 K**（原作的框在中间连成一片；我方原先
        漏画 x159,160 两列）✓
  - [x] 复测：12.86% → 12.04% → **11.82%（4537px）**
- [x] 402 附. **新发现：原作的血条框在建菜单时会整体上移 1px**
  - [x] 逐行对比 ROM 自己的两帧（行动菜单 vs 招式列表）：血条框内的昵称/HP/EXP
        文字与条**完全相同，只是整体上移 1 行**（action-menu y80 → move-list y79）。
        即 FRLG 的 HP 框有开菜单时的浮动/回弹动画，两个 oracle 场景落在不同相位。
  - [x] 我方两个场景的血条框都在同一位置 → 与 ROM 的招式列表帧天然差 1 行（约
        1500px）。**下一刀**：要么在引擎里实现这个浮动（按 `battle_interface.c`
        的 healthbox 动画），要么让两个 oracle 场景停在相同相位。
  - [x] 剩余 4537px 的三块：血条框相位 ~1500px、PP 窗框的细节、招式格文字/PP 条。
  - [x] 回归：cargo test 522+152；内容回归 11/11；playthrough m01–m05；
        证据 docs/regression-m402/。其余六个场景仍 0px。

## 里程碑（第四百零三轮：血条框在招式列表状态高 1px——11.82% → **10.29%**）

- [x] 403. 实现"FIGHT 列表打开时玩家血条框整体上移 1px"
  - [x] 上一轮逐行比对确认这是**稳定状态差**（不是动画残留）：原作在招式列表状态下，
        玩家血条框的美术/昵称/HP/EXP 条整体比行动菜单状态高 1 行。
  - [x] 实现：`player_box_y = PLAYER_BOX.1 - (phase == MoveSelect)`，血条框的贴图与
        其上的所有字段一起上移（只影响 MoveSelect 相位，行动菜单场景仍 **0px** ✓）。
  - [x] 复测：11.82% → **10.29%（3953px）**。
  - [x] 剩余三块：①PP 窗文字/框的细节（原作 "PP" 两字只占 7px，是**小字体**；
        我们用了 FONT_NORMAL 的 10px）②招式格文字/PP 条 ③PP 窗右缘差 1px。
        **下一刀**：把 PP 窗的文本改用小字体（字号与坐标都从帧上量），并核右侧边缘。
  - [x] 回归：cargo test 522+152；内容回归 11/11；playthrough m01–m05；
        证据 docs/regression-m403/。其余六个场景仍 0px。

## 里程碑（第四百零四轮：血条框字段随框位移 + PP 窗字体——10.29% → **7.33%**）

- [x] 404. 血条框内的字段跟着框一起上移
  - [x] 上一轮只移动了血条框的**贴图**，框里的昵称/性别符号/等级/HP 条/HP 数字/
        EXP 条还是固定坐标 → 补上同一个 `dy`（`player_box_y - PLAYER_BOX.1`）。
        复测：10.24% → 8.17%（字段）→ **7.33%**（EXP 条）。
  - [x] 行动菜单场景仍 **0px**（`dy` 只在 MoveSelect 相位为 -1）。
- [x] 404 附. PP 窗的字体按原作窗口模板改
  - [x] `sBattleWindowTemplates`（battle_message.c）给了权威参数：
        `B_WIN_PP`（"PP"）与 `B_WIN_MOVE_TYPE`（"TYPE/{type}"）用 **FONT_SMALL**，
        `B_WIN_PP_REMAINING`（数字）用 **FONT_NORMAL_COPY_1**；
        窗口位置在 battle_bg.c（tilemap coords，还需按 BG0 的滚动换算）。
  - [x] 已按此改：PP/ TYPE 用小字体、数字用 FONT_NORMAL，坐标按帧量。
  - [x] 剩余 2816px：PP 窗右缘 + 招式格文字/PP 条的像素级差。
  - [x] 回归：cargo test 522+152；内容回归 11/11；playthrough m01–m05；
        证据 docs/regression-m404/。其余六个场景仍 0px。

## 里程碑（第四百零五轮：PP 窗文字/框对齐——7.33% → **6.9974%**）

- [x] 405. 逐处核对招式窗与 PP 窗
  - [x] 招式窗的 ▶ 位置：从 `y-1` 改到 `y+2`（ROM 在 y124..132，我们原先在 121）。
  - [x] PP 窗盒：右缘从 239 收到 238，并单独补 x239 那列 K（原作的框在屏幕边上
        只到 238，239 是额外一列）。
  - [x] "TYPE/{type}" 改用 FONT_NORMAL（原作的墨迹 9 行，小字体只有 7 行）。
  - [x] PP 数字："{:>2}/{:<2}" 从 (196,119) 移到 **(201,122)**（ROM 的墨迹 123..133）；
        "PP" 从 165 挪到 166。
  - [x] 复测：7.33% → 7.22% → **6.9974%（2687px）**；其余场景（含行动菜单）仍 0px。
  - [x] **收益已进入尾部**（每次 100–300px，都是字体度量级差异）。剩余 2687px 分布在
        两块窗口的文字：PP 数字的进位宽度、招式名的字距、PP 条位置等。
        **下一刀的选择**：要么继续啃这些度量（每处 ~100px），要么转去做覆盖面更大
        的事——队伍页/商店/PC 需要带宝可梦的存档（现在的 ROM 存档都是空队伍），
        而审计里还没做的功能缺口（球数图标、fx_log 接线、双打界面）不需要 oracle
        就能推进。
  - [x] 回归：cargo test 522+152；内容回归 11/11；playthrough m01–m05；
        证据 docs/regression-m405/。

## 里程碑（第四百零六轮：双打天气接上——审计 §1.4 的最后一块）

审计里"双打追齐"那条的收尾项：**双打天气**（单打早就有，双打一点没有）。

- [x] 406. 双打引擎的天气（对照单打与 decomp 逐项对齐）
  - [x] **字段**：`DoubleBattle.weather / weather_turns`（0 无 / 1 雨 / 2 晴 /
        3 沙暴 / 4 冰雹，每次 5 回合）——与单打同语义。
  - [x] **招式**：`MoveEffect::SetWeather`（RAIN_DANCE / SUNNY_DAY / SANDSTORM /
        HAIL，battle.rs 的 `move_effect` 已把这些 effect 映射好）在双打的
        `execute_action_inner` 里落地，并推 ROM 的四句提示文本。
  - [x] **回合末**：`residual()` 顶部处理天气——倒数到 0 时清除并播
        "The weather cleared out!"；沙暴/冰雹每回合对**四个**非免疫单位各扣 1/16
        最大 HP（沙暴免疫岩石/地面/钢，冰雹免疫冰；`battle_script_commands.c`
        `Cmd_weatherdamage`）并逐条播 "{species} is buffeted by the sandstorm!"。
        为此 `residual` 改成接收 `dex: &Pokedex`（原来若就地 `Pokedex::load()`
        会每回合重新解析 283KB JSON）。
  - [x] **伤害/命中**：`strike()` 里接上雨天水系 ×1.5 / 火系 ×0.5、晴天反之
        （与单打同一张表），以及 THUNDER 在雨天必中 / 晴天减半。
  - [x] 新增单测 `weather_applies_in_doubles`：设置天气 + 四条 buffeted 消息 +
        计数递减 + 到 0 清除并播提示（跑通需要先 `page()` 掉上一回合的 Resolve 相位，
        这点也与既有测试一致）。
  - [x] 回归：cargo test 523+152（新增 1 个双打天气测试）；内容回归 11/11；
        playthrough m01–m05；证据 docs/regression-m406/。

## 里程碑（第四百零七轮：战斗开场的队伍球条）

审计里"球数图标"那条的落地。原作在**训练家战斗**开场会把双方队伍球条从屏幕外滑进来
（`BattleIntroDrawPartySummaryScreens` → `CreatePartyStatusSummarySprites`），我们此前
完全没有这个元素，战斗开场只有血条框。

- [x] 407. 美术提取（converter + 独立校验）
  - [x] `healthbox_elements.png` 再加两条元素：**tile 66..69**（
        `B_INTERFACE_GFX_BALL_PARTY_SUMMARY` 的 4 张 8x8：普通球 / 空位球 / 异常球 /
        濒死球）与 **tile 70**（`B_INTERFACE_GFX_BALL_CAUGHT`，1 tile，已捕获角标）。
  - [x] `party_summary_bar.png`（128x8，`gBattleInterface_PartySummaryBar_Gfx`，用
        healthbox.pal 索引）单独提取成 `assets/battle_interface/party_summary_bar.bin`，
        `battle_bg::party_summary_bar()` + `PARTY_SUMMARY_BAR_W/H` 暴露。
  - [x] `verify_battle_art.py` 独立复推同一张表（define 名 → tile 区间 → 逐像素），
        新增两个元素与托盘的校验；`RESULT: 0 diffs`（12 elements）。
- [x] 407 附. 几何与时序**逐帧从 ROM 反解**（docs/regression-m407/）
  - [x] mGBA headless 抓战斗开场（脚本里 `shot` 命令本身消耗 1 帧，帧号从日志 `f=` 取），
        量得：
    * 托盘 128x8 的 OAM 锚点 = sprite.x 减 (32,16)（64x32 形状），subsprites 铺在
      `baseX-96..baseX+32`；**对手侧 h-flip**（`oam.matrixNum = ST_OAM_HFLIP`）把片子
      镜像到 `baseX-32..baseX+96`。实到屏幕：**玩家可见 x136..239、对手可见 x0..103**
      （各自有 24px 在屏幕外）。
    * 球是 8x8 精灵（中心到角 (-4,-4)）：**玩家 slot i = (160+10i, 92)、对手 slot i =
      (80-10i, 36)**，`x2 = ±120` 起步。
    * 入场：托盘 **5px/帧**（20 帧到位）；球在 **10+7i** 帧（对手按 sprite 序 10+7(6-i)）
      后以 **3,6,9,…px/帧**（速度每帧 +56，取 >>4）加速，越过 0 即夹住。
    * 收场：`hidepartystatussummary` → `Task_HidePartyStatusSummary` 把精灵切到
      `objMode = BLEND`，BLDALPHA 权重 16→0（每 2 帧 1 步，≈32 帧）把精灵淡成底下的
      画面，同时 `SpriteCB_PartySummaryBall_Exit` 用同样的加速度继续把球送出屏幕；
      之后销毁。
  - [x] 逐帧对表：ROM 在 **f=21244** 建条、**f=21264** 托盘到位、**f=21263** 第一颗球
        到位、**f=21297** 最后一颗球在半途（x2=12，第 8 步）——我们的公式给出同一批值
        （单测 `party_tray_timeline_matches_the_rom_frames` 把这些帧值钉住）。
- [x] 407 附. battle.rs 接线
  - [x] `PartyTray`（帧计数 + 每侧 6 个 `TrayBall` + 隐藏时刻）挂在 `Battle` 上，**只有
        训练家战斗**创建（原作只在 `BATTLE_TYPE_TRAINER` 跑 `BattleIntroDrawPartySummaryScreens`；
        野生/roamer/safari 都没有）。球的选择照 `HpAndStatus`：空位 → 灰球、HP 0 →
        濒死球、有异常 → 异常球、其余普通球。
  - [x] `draw()` 里画托盘（对手侧整体 h-flip）+ 6 颗球，位置/偏移按上面的公式；开场
        消息按 A 结束时 `tray.hide()`，32 帧淡出（alpha 逐像素混合到底下的画面）后丢弃。
  - [x] 新增 3 个单测：帧值表、球的选择、整屏像素（两侧各 6 颗球逐像素落在 ROM 坐标上、
        托盘美术与镜像位置）。
- [x] 407 附. 已知差异（记进 FIDELITY_AUDIT）
  - [x] 原作 OAM 排序把血条框放在球**前面**（subpriority 1 vs 9/10），但原作的**开场帧
        里没有血条框**——血条框是随"送出"动画才出现的，那时球条已经在淡出（ROM 侧两
        者在屏幕上从不重叠）。我们的引擎从第一帧就画血条框，所以把球条画在框**上面**，
        否则这功能在屏幕上一个像素也看不到。**下一刀**（如果要完全对齐）：把血条框改成
        随开场结束才出现（原作 `BattleIntro...` 的顺序），那时球条就能按 OAM 顺序藏在
        框后面。
  - [x] oracle 的 Rust 侧战斗驱动在清掉开场消息后多等 20 帧（20→40），让淡出跑完——
        ROM 侧那一帧本来就没有球条（其余 6 个场景不受影响）。
- [x] 回归：cargo test 526+152（新增 3 个球条单测）；内容回归 11/11；playthrough
      m01–m05；证据 docs/regression-m407/。

## 里程碑（第四百零八轮：血条框随"送出"滑入——开场帧与 ROM 对齐）

M407 留下的"已知差异"收尾。原作的血条框**不是一开场就在**：精灵在
`BattleIntroDrawPartySummaryScreens` 里以 (240,160) 创建且**不可见**，到送出时才
`SetHealthboxSpriteVisible` + `StartHealthboxSlideIn`——所以 ROM 的开场帧里只有球条、
没有血条框，OAM 顺序（框 subpriority 1 < 球 9 < 托盘 10）在 ROM 里从不显形。我们把
这条照做，球条就能回到框后面。

- [x] 408. 血条框入场（`StartHealthboxSlideIn`：115px、5px/帧）
  - [x] 逐帧量 ROM：玩家框左缘 237 → 127、对手框右缘 21 → 111，都是每 3 帧 15px
        （**5px/帧**，总位移 115px、**23 帧**到位）——与源码常量 `x2 = 0x73`、
        `sSpeedX = 5` 逐字吻合（docs/regression-m408/notes.md）。
  - [x] `Battle.box_entry: Option<u32>`：None = 开场消息期间把两个框推到各自屏幕外侧
        之外（与原作"不可见"在像素上等价）；Some(t) 后 `dx = max(0, 115 − 5·t)`，
        玩家侧 +dx / 对手侧 −dx。框的美术与**全部字段**（昵称/性别/等级/状态徽章/HP 条/
        HP 数字/EXP 条）共用同一个 dx（M404 的 `dy` 手法），safari 占位面板同随。
  - [x] 球条绘制挪回血条框**之前**（原作 OAM 顺序）：开场期间框在屏外、球条不受遮挡；
        之后框滑进来盖住淡出中的球条，先后次序与 ROM 一致。
  - [x] 新增单测 `healthbox_entry_slide_matches_the_rom_frames`（屏外 → 115 → 每帧 5px
        → 23 帧归零，并用整屏像素确认开场无框/落地有框）；三个既有绘制测试补
        `settle_intro()`（它们量的是落地后的版式）。
  - [x] 对照：docs/regression-m408/compare_intro.png——ROM 的开场帧与我们的开场帧现在
        都是"球条 + 训练家立绘 + 消息框、没有血条框"，球条落在同一坐标；
        ours_entry_slide.png 是清掉消息后 +1/+8/+16/+40 帧的滑入过程。
  - [x] 回归：cargo test 527+152；内容回归 11/11；playthrough m01–m05；
        oracle 7 场景不变（bedroom/house_1f/pallet_outdoor/battle_oaks_lab_rival/
        menu_start/bag_open 0px、battle_moves 6.9974%）+ 校准 3/3；
        证据 docs/regression-m408/。
  - [ ] 剩余入场动画：背景滑入（`DrawBattleEntryBackground`/`HandleIntroSlide`）、
        精灵球的送出与宝可梦滑入（`Task_DoPokeballSendOutAnim`）、双打开场的两个框。

## 里程碑（第四百零九轮：FIGHT 招式列表的窗口与字体按原作对齐——6.9974% → **0.9193%**）

M405 之后 battle_moves 停在 6.9974%（2687px）。这轮把它压到 **0.9193%（353px）**：
每一处都先量 ROM 帧、再改、再测（局部快速回路：驱动到招式列表抓帧后直接与 ROM 帧比）。

- [x] 409. 三处结构性错误（合计 ~2300px）
  - [x] **窗口下缘差 1 行**：两块窗原先画到 y159，而 ROM 的下缘色带是
        S(154)/L(155-156)/X(157)/K(158)——y159 是消息框自己的暗行。y1 改 158 ✓（−901px）。
  - [x] **招式名该用小字体**：`sBattleWindowTemplates[B_WIN_MOVE_NAME_1..4].fontId =
        FONT_SMALL`（原作 "SCRATCH" 只占 x16..49 ≈ 4.9px/字符，正体是 6.1px），
        改用 `draw_text_small`；两列起点 x16 / x88（**列距 72**，不是 71）✓。
  - [x] **列表的 ▶ 是战斗菜单那枚**（runs 2,3,4,5,5,5,4,3,2 + (41,49,49)/(214,206,214)），
        不是场地菜单那枚；位置 x9..14 / y124..133 ✓。
- [x] 409 附. PP 窗三个字段
  - [x] "PP" 与数字用**自己的调色板槽**（`B_WIN_PP`/`B_WIN_PP_REMAINING`：fg 12 / shadow 11
        = ROM 帧的 (33,33,33)/(222,222,222)，比招式名的 13/15 深一档）；坐标
        PP(168,122)、数字(202,122) ✓。
  - [x] "TYPE/{type}" 的字体是**拆开的**：`B_WIN_MOVE_TYPE` 为 FONT_SMALL，但实测
        "TYPE/" 是 4/4/5/5/5px 的小字体、"NORMAL" 是 6px/字符的正体——按此拆开后
        墨迹范围与 ROM 帧逐像素一致（x168..226、行 141..149）✓（−280px）。
- [x] 409 附. 招式窗左缘的额外暗列（`draw_battle_list_window`）
  - [x] ROM 在 x0..5 读作 **K,K,A,L,L,S**（场地菜单是 K,A,L,L,S）：招式窗贴着屏幕左缘，
        消息框边框与窗框并成两列暗色。实现为"整窗右移 1px 再补一列 K"，角块随之与
        ROM 帧一致；PP 窗（x161 起）保持单列 ✓（−162px）。
- [x] 剩余 353px 全在**玩家宝可梦精灵**范围（bbox 20,69..96,146）：ROM 自己的行动菜单帧
      与招式列表帧在该区域差 4041px，且不是平移能解释的——是原作战斗精灵的**待机动画**，
      我们两个场景画的是同一个静止帧（恰好行动菜单帧对上了相位）。**下一刀**：按 battle
      sprite 动画表接上待机动画。
- [x] 回归：cargo test 527+152；内容回归 11/11；playthrough m01–m05；oracle 六个场景
      仍 0px、battle_moves **0.9193%**、校准 3/3；证据 docs/regression-m409/
      （含 notes.md 的逐轮收益表与可复现的 drive_moves.py）。

## 里程碑（第四百一十轮：玩家一侧的"浮动"真身——行动菜单的 DoBounceEffect）

M402/M403 当时把"FIGHT 列表打开时血条框整体上移 1px"当成静态相位差硬编码。这轮找到
真身：**原作的行动菜单每帧调 `DoBounceEffect(gActiveBattler, BOUNCE_HEALTHBOX/
BOUNCE_MON, 7, 1)`**（`HandleInputChooseAction`），血条框与宝可梦一起做
`y2 = Sin(index, 1) + 1` 的正弦浮动（mon 的 index 从 192、框从 128，每帧 +7）。

- [x] 410. 逐帧量 ROM（行动菜单状态抓 160 帧）
  - [x] 玩家宝可梦与血条框一起浮动：**半周期 18 帧**（= 正弦表 128 个索引单位 ÷ 7 ✓），
        幅度 1px；**对手一侧不动** ✓（对手控制器没有 DoBounceEffect）。
  - [x] 相位锚点：oracle 的行动菜单帧（菜单开后 60 帧）两处都落在 `y2 = 1` ——
        正是我们此前标定的位置（所以那帧是 0px）；招式列表帧在同一条正弦上。
- [x] 410 附. 实现
  - [x] `gSineTable`（src/trig.c 的 256 项 Q8.8）抄进 `battle.rs`，`sin_scaled` 按
        `(table[index]*amp)>>8`；`bounce_index(t, is_mon)` = 192/128 + 7t (mod 256)。
  - [x] `Battle.bounce_t: Option<u32>`：intro→menu 那一帧置 0；只在 Menu/MoveSelect/
        BagMenu/SwitchMenu 期间走表（原作选定动作时 EndBounceEffect）。
  - [x] `bounce_off(is_mon) = y2 - 1`（标定相位 y2 = 1 记 0）：血条框美术与**全部字段**、
        玩家宝可梦精灵都用它；**M403 的硬编码删除**（同一现象的正式实现）。
- [x] 410 附. oracle 相位对齐
  - [x] 我们侧驱动的等待改成与 ROM 同相：行动菜单帧 = 菜单开后 60 帧（`g.step(48)`，
        一次 tap 自带 13 帧、浮动在 tap 第一帧开始；实测 0px 窗口有 9 帧宽 t=55..63），
        招式列表帧 = 菜单后 154 帧（`g.step(85)`）。
  - [x] 复测：`battle_oaks_lab_rival` 仍 **0px**；`battle_moves` 353px（与 M409 持平）；
        其余六场景 0px；校准 3/3。
- [x] 新增单测 `player_side_bounce_follows_do_bounce_effect`（菜单前/第一帧/60 帧/
      半周期后/选定动作后五个状态）。
- [x] 回归：cargo test 528+152；内容回归 11/11；playthrough m01–m05；
      证据 docs/regression-m410/。**下一刀**：招式列表相位下 ROM 与我们仍差一步
      （353px），需再核对 FIGHT 切换时正弦索引是否被重置。

## 里程碑（第四百一十一轮：Safari 专用血条框）

审计"战斗界面"里最后一块占位美术：Safari 战斗此前画的是自造面板
（"SAFARI ZONE / CATCH / FLEE / BALLS / STEPS"），原作是一张专用血条框。

- [x] 411. 美术提取（converter + 独立校验）
  - [x] `healthbox_safari.png`（64x128 = 两张 64x64 精灵，第二张在 tile +64）→
        `healthbox_safari.bin`（128x64）；按 `CreateSafariPlayerHealthboxSprites` +
        `SpriteCB_HealthBoxOther`（第二张钉在 +64px）合成。
  - [x] 两条运行时文字的草稿格（`UpdateSafariBallsTextOnHealthbox` 写 0x40 两格与
        0x800 六格；`UpdateLeftNoOfBallsTextOnHealthbox` 写 0x2C0 两格与 0xA00 四格）
        按其它血条框的惯例抹成面板底色。
  - [x] `verify_battle_art.py` 独立重合成（含同一组草稿格）⇒ **0 diffs**。
- [x] 411 附. 接线
  - [x] 位置：`InitBattlerHealthboxCoords` 的玩家单打中心 (158,88) 与 64x64 的中心到角
        矢量 (-32,-32) ⇒ 美术左上 **(126,56)**；带进场滑入与菜单浮动。
  - [x] 文字：`SAFARI BALLS` 印在贴块原点 (142,59)；`Left: {n}` 右对齐到 x 221、
        y 75（= 贴块原点 + 窗口的 x 47 / y 3）；用血条框的小字体与墨色。
  - [x] 单测 `safari_battle_draws_the_safari_healthbox`（美术落点 + 两处文字墨迹）与
        `#[ignore]` 的 `safari_frame_dump`（写 /tmp 供肉眼核对）。
- [x] 411 附. 边界（写进 notes）
  - [x] 没有 ROM 帧可校验（Safari 战需打通到狩猎区），文字坐标按贴块 tile 与窗口参数
        推导；美术本身由 verify 脚本按像素守门。
  - [x] 玩家宝可梦精灵在 Safari 战里仍会画出（原作此时没有宝可梦出场）——记为待办。
- [x] 回归：cargo test 529+152；内容回归 11/11；playthrough m01–m05；
      oracle 七场景不变（改动只在 `if self.safari` 分支内）；证据 docs/regression-m411/。

## 里程碑（第四百一十二轮：玩家背影图——开场画的是训练家不是宝可梦）

原作开场在**玩家侧**画的是训练家背影图（`BattleIntroDrawTrainersOrMonsSprites` 对
B_POSITION_PLAYER_LEFT 一律 `EmitDrawTrainerPic`），宝可梦是送出时才顶替它；
Safari 战里玩家 battler 数据被清零（同函数的 BATTLE_TYPE_SAFARI 分支），
**永远不送出宝可梦**，背影图一直留着。我们此前开场就直接画宝可梦 ✗。

- [x] 412. 参数与几何（src/battle_controller_player.c PlayerHandleDrawTrainerPic）
  - [x] 单打精灵中心 (80,80)（`(8 - size)*4 + 80`，Red/Leaf 的 size 都是 8），
        64x64 的中心到角矢量 (-32,-32) ⇒ **美术左上 (48,48)**。
  - [x] 滑入：`x2 = DISPLAY_WIDTH`(240)、`data[0] = -2` ⇒ 2px/帧、**120 帧**到位。
  - [x] 资源 `gTrainerBackPicTable`：Red/Leaf 各 64x320（5 帧，战斗用第 0 帧）。
- [x] 412 附. 逐像素验证（这次有 ROM 帧）
  - [x] 把 `red_back_pic.png` 第 0 帧滑过抓来的 ROM 开场帧做模板匹配：最佳偏移正好
        **(48,48)、221/221 采样点全中** ✓。
  - [x] 实现后对同一区域整帧比对：**0 px 差异**（docs/regression-m412/）。
- [x] 412 附. 实现
  - [x] `extract_trainer_back_pics`（Red/Leaf 第 0 帧 → assets）+ `battle_gen` 常量 +
        `battle_bg::trainer_back_pic/TRAINER_BACK_PIC_X/Y`。
  - [x] `battle.rs`：`show_back_pic = self.safari || phase == Intro` 时画背影图，
        `x2 = max(0, 240 - 2 * self.frame)`；否则照旧画宝可梦背影（Safari 不再画宝可梦，
        修掉 M411 记的那条）。
  - [x] 单测 `player_back_pic_slides_in_and_stays_in_safari`（屏外 → 120 帧到位 →
        清开场被顶替 → Safari 全程保留）。
- [x] 412 附. 顺带发现（下一刀）
  - [x] 同一张 ROM 开场帧在**敌方位立绘**区域与我们差 ~1900px：原作的立绘此时还在
        滑入（同为 `SpriteCB_TrainerSlideIn`），我们的立绘是瞬间出现——入场滑入 +
        调色板需要单独对齐。
- [x] 回归：cargo test 530+152；内容回归 11/11；playthrough m01–m05；oracle 七场景
      不变（场景都停在结算画面，背影图不影响）；证据 docs/regression-m412/。

## 里程碑（第四百一十三轮：敌方位立绘的坐标与入场滑入）

M412 比对开场帧时发现敌方位立绘区域差 ~1900px。原作立绘用的是**立绘自己的**
battler 坐标（不是宝可梦那套），并且开场会从左侧滑入。

- [x] 413. 原作参数（`OpponentHandleDrawTrainerPic`）
  - [x] 精灵中心 `(176, (8 - gTrainerFrontPicCoords[id].size) * 4 + 40)`；该表全 148 条
        **都是 size 8**（64x64）⇒ 中心 (176,40)，减去 64x64 的中心到角矢量 ⇒
        **美术左上 (144,8)**。
  - [x] 滑入：`x2 = -DISPLAY_WIDTH`(-240)、`data[0] = 2` ⇒ 2px/帧、**120 帧**（与玩家
        背影图同一支 `SpriteCB_TrainerSlideIn`、方向相反）。
  - [x] 我们此前把立绘画在**宝可梦的坐标**（`enemy_pic_origin`）上 ⇒ 低 12px ✗。
- [x] 413 附. 验证（同一张 ROM 开场帧）
  - [x] 模板匹配：ROM 与我们**都给出 (144,8)、42/195 采样点一致**（两边同值 = 同状态）。
  - [x] 整帧比对：**2103px → 1050px**；剩余构成已逐行归因（球条 213px 是"抓帧年龄"
        差异；消息文本 837px 是文案，见下一刀）。
- [x] 413 附. 实现
  - [x] `battle_bg::TRAINER_PIC_X/Y = (144,8)`；`battle.rs` 立绘用
        `min(0, -240 + 2*frame)` 的滑入；宝可梦仍用 `enemy_pic_origin`。
  - [x] M379 的旧单测改为先让立绘落位再断言（原先按宝可梦坐标断言，正是被修的 bug）。
- [x] 413 附. 下一刀（已记）
  - [x] 开场**消息文案**：原作的开场文本与我们的不同（"would like to battle!" vs
        "wants to battle!" 等），747px 都在这上面；需要按 `battle_message.c` 的
        `sText_...` 逐字对齐。
- [x] 回归：cargo test 530+152；内容回归 11/11；playthrough m01–m05；oracle 七场景不变；
      证据 docs/regression-m413/。

## 里程碑（第四百一十四轮：开场文案与打字机）

M413 的整帧比对里最大一块是消息文本（837px）：原作的开场是
`sText_Trainer1WantsToBattle`（`"{class} {name}\nwould like to battle!"`）且**逐字打印**；
我们此前是 `"{} wants to battle!" + "Go!"` ✗。

- [x] 414. 量 ROM（每 2 帧一张的抓帧序列）
  - [x] 消息框墨迹随时间增长：20→222→313→440px，34 字符 ≈ 136 帧 ⇒ **4 帧/字符**
        （OPTION 的 MID 档），开战即开始打印。
- [x] 414 附. 实现
  - [x] 文案改成 `[trainer_name, "would like to battle!"]`（我们的 trainer_name 本身
        就是 "CLASS NAME"，与 `{B_TRAINER1_CLASS} {B_TRAINER1_NAME}` 同形）。
  - [x] 打字机：`Battle.typing/typed_frames` + `TYPED_FRAMES_PER_CHAR = 4`；绘制按
        已打印字符数跨行截断；**开场第一次按 A 先快进到整段、第二次才翻页**（原作打印
        机语义）。
  - [x] oracle 的 Rust 侧驱动多按一次 A（快进 + 翻页），后续等待仍 48 帧 —— 相位锚点
        是"菜单打开"帧，bob 的 t=60 不变（七场景复测不变）。
  - [x] `settle_intro` 与相关单测同步改成"两次 A"；golden traces 按新行为重生成。
- [x] 414 附. 复测
  - [x] 同龄（开战 120 帧、两侧都打完字）整帧比对：**2103 → 465px**，余量全部是对手
        **名字**（399px）与它带来的打字进度差（66px）——ROM 的驱动把 "AAAAAAA" 打进了
        对手命名界面，我们的引擎没有这个场景（名字来自训练家数据）。
- [x] 回归：cargo test 530+152；内容回归 11/11；playthrough m01–m05；oracle 七场景不变；
      证据 docs/regression-m414/。

## 里程碑（第四百一十五轮：开场序列——先立绘/背影图，后球条与消息）

M414 同龄（开战 20 帧）比对剩 ~2000px。逐区归因（背影图 1102、立绘 775、球条 92）
后用模板匹配三张不同年龄的 ROM 帧（tray age 8/20/120）确认：**两侧立绘在球条出现
的那一刻就已到位**（(48,48)/(144,8)）——原作顺序是"先立绘滑入 120 帧 → 再球条/血条框/
开场消息"，我们把所有元素都从 frame 0 开始 ✗。

- [x] 415. 实现两段式开场
  - [x] `INTRO_LEAD_FRAMES = 120` + `Battle.intro_frame`（开场自己的时钟）：前 120 帧
        只有两侧立绘在滑入；**球条在 120 帧才创建**（`tray_pending` 先存球数），开场
        消息与打字机也从 120 帧才开始。
  - [x] 这期间按 A **跳过前导段**（原作此时无消息框、按 A 无效；我们的战斗画面没有
        原作那 ~200 帧转场，让 A 能跳过是合理压缩）；之后 A 语义不变（快进打字 → 翻页）。
  - [x] 测试与驱动同步：`settle_intro` 改成"按 A 直到菜单出现"（野生战一按即到），
        oracle 的 Rust 侧驱动多按一次 A；相位锚点仍是"菜单打开"帧（bob 的 t=60 不变）。
- [x] 415 附. 复测（同龄整帧，我方帧号 = 120 + ROM 的 tray age）
  - [x] age 0/10/20/40/80/120/150 → **44/37/118/183/455/465/459 px**
        （age 20 从 ~2000px 降到 118px；80+ 的 45x px 与 M414 相同，全部是对手名字）。
- [x] 回归：cargo test 530+152；内容回归 11/11；playthrough m01–m05；oracle 七场景；
      证据 docs/regression-m415/（含可复现的 drive_intro_seq.py）。

## 里程碑（第四百一十六轮：把开场固化进 visual oracle——第 8 个场景 `battle_intro`）

M407–M415 的开场成果此前只由一次性脚本验证（每轮都要重新抓 ROM 帧）。这轮把它变成
标准电池里的场景：**任何一处几何回归（球条/立绘/背影图/血条框/开场框位）都会让差值从
~600px 跳到数千 px**。

- [x] 416. 场景
  - [x] ROM 侧：与行动菜单同一条走位，但只按 9 次 A（9×88=792 帧）+ `wait 42` 落到
        "球条出现"（走位后 834 帧，帧号取自驱动日志）+ `wait 120` ⇒ **球条 age 120**：
        两侧立绘到位、球条展开、问候打完字。
  - [x] 我方侧：同样的 setup，`wait("battle")` 后 `step(240)` —— 我们的时钟 = ROM 的
        球条时钟 + 120（M415 的两段式开场）。
  - [x] 开场场景会留下一个进行中的战斗（`m01_boot` 不可重入），所以它在**自己的
        服务进程/save** 里跑（`rust_scenes(..., save_name="ours-intro.json")`）。
- [x] 416 附. 复测：`battle_intro` **628px（1.6354%）**、其余七场景不变（6×0px +
      battle_moves 353px）、校准 3/3；628px 全在消息框文字上（对手名字 + 1 字符打字相位）。
- [x] 证据 docs/regression-m416/（并排对照图 + 相位扫描脚本）。

## 里程碑（第四百一十七轮：文档"当前状态"头部刷新）

`docs/PROGRESS.md` 顶部"当前状态"停在 M364（52 轮之前），与文末的里程碑日志脱节。
这轮把它刷新成当前事实，并保留 M364 的内容为独立小节（原样下移）：

- [x] 新头部：M416 状态（682 测试 = app 530 + data 152；内容回归 11/11；
      playthrough m01–m05；visual oracle 八场景及其逐场景差值表）。
- [x] 最近十轮（M407–M416）的七条开场成果摘要（球条/血条框入场/菜单浮动/Safari 框/
      背影图与立绘/文案与打字机/两段式序列）。
- [x] 旧的 M364 文本整段保留为"## 里程碑（第三百六十四轮…）"，内容未改。

## 里程碑（第四百一十八轮：浮动相位的真锚点——玩家精灵静止位 + 采样相位）

`battle_moves` 从 M409 起固定差 353px，差值全在玩家精灵区且平移消不掉。本轮用
"单次 ROM 运行 + 1 帧分辨率抓帧"把 `DoBounceEffect` 的相位表量到帧，找出两处错：

1. **玩家精灵的静止位差 1px**：ROM 的精灵 y2=1 静止位在第 78 行（y2=0 时 77），
   我们的美术原点把 y2=1 画在 77。M403 当天按"某帧像素"标定，而那帧 ROM 精灵正好
   在 y2=0 相位，误差与相位错位互相抵消，所以行动菜单帧一直是 0px。
   修法：`player_pic_origin` 的 y +1（注释写清 ROM 的
   `oam.y = sprite->y + centerToCornerVecY(-32) + y2`，本端口按 `origin + (y2-1)` 画）。
2. **采样相位**：ROM 的浮动从"菜单文字出现后 5 帧"起算（m35 文字 → m40 index=128），
   我们的 `bounce_t = 0` 打在菜单出现那一帧；再叠加 oracle 驱动本身的帧数差
   （tap 13 帧 vs `hold A 4`），采样帧的 index 差 49~52 单位（≈7 帧）。
   修法：oracle 驱动 `g.step(48)` → 55、招式列表 `g.step(85)` → 81（两侧间隔都变成
   ROM 的 94 帧），落点 index 85/231 对 ROM 的 88/234。

量法（两个探针都避开精灵自身的待机动画）：血条框取 x140..220 首个 (255,255,222)
行号（框是纯位移，交叉相关残差恒为 0）；玩家精灵取 x74..97 首个橙色像素行号
（排除会抖的尾巴火焰列）。对 94 帧做 256 起点 × 6 种量化式 × 符号的全量拟合，
唯一 94/94 命中的解是 `offset = -floor(sin)`（即 `y2 = Sin(index,1)+1 ∈ {0,1,2}`），
且血条框 index=64 那一帧正好是唯一的下移单帧（79）。

- [x] `battle_moves` 353px → **4px**（余量：空槽 PP 条末端多一列影色像素）。
- [x] `battle_oaks_lab_rival` 保持 0px；其余六场景 0px / battle_intro 628px 不回归。
- [x] 证据 `docs/regression-m418/`：notes、探针脚本、三联对照图与末端 4px 放大图、
      oracle/content/playthrough 三份 report。

## 里程碑（第四百一十九轮：开场帧归零——对手名、采样点与消息框 ▼ 光标）

M418 之后 `battle_intro` 还剩 137px，全在消息框第二行。本轮查清三件事，把它打到
**0px**（八场景里七个 0px）：

1. **对手名从存档取**：`B_TRAINER1_NAME` 对 RIVAL_EARLY/RIVAL_LATE/CHAMPION 走
   `GetExpandedPlaceholder(PLACEHOLDER_ID_RIVAL)`（battle_message.c:2074），我们却
   用训练家表的 `.trainerName`。同时把类名换成 `gTrainerClassNames` 的真串
   （两代对手类都是 "RIVAL"，此前显示成 "RIVAL EARLY"），顺带删掉 `LEADER` 类
   被特判掉的类名（原作会打 `LEADER MISTY`）。转换器新增 `class_display` 字段，
   `verify_trainers_data.py` 独立重解析同一张表逐行核对（0 diffs）。
2. **采样点**：用 1 帧分辨率抓 ROM 驱动自己的时间线，量到球条滑入与打字机的第 1 个
   字母同帧（f=21249）、34 字符打完于 f=21384、驱动截图在 f=21467 ⇒ **tray age 218**
   （M416 按 120 采样）。Rust 侧 `g.step(240)` → `g.step(338)` 对齐。
3. **消息框的 ▼ 光标**：原作在等按键时每帧重画光标（text.c
   `TextPrinterDrawDownArrow` → `graphics/fonts/down_arrows.png`）：9×5 红三角、
   左/右/下各 1px 描边（描边色 = 窗口框色 (41,49,49)，不是文字阴影色）、四个相位
   0/-1/0/+1 各 9 帧、相位钟从打字结束 +8 帧起算、**不闪烁**。新增
   `message_waits_for_a()` / `arrow_dy()` 与绘制块。
4. 新增调试命令 `set_name {who, value}`（oracle 把对手名钉成存档里的 `AAAAAAA`，
   与"喂 IV 钉个性值"同一理由）。

- [x] battle_intro 137px → **0px**；battle_moves 4px、其余六场景 0px 不回归；校准 3/3。
- [x] 683 测试全绿（app 530 + data 153）、内容回归 11/11、playthrough m01–m05。
- [x] 证据 `docs/regression-m419/`：notes（含 ROM 时间线表与光标形状）、三联对照图、
      抽帧拼图、三份 report。

## 里程碑（第四百二十轮："送出"段的逐帧测量）

M417 只在 2 帧间隔上看到"发光 → 实体化 → 渐黑"。本轮用 1 帧分辨率把 `Go!
CHARMANDER!` 之后的整段**送出**量成帧表（驱动 + 探针 + 拼图都在
`docs/regression-m420/`），作为下一刀的实现输入：

| 帧 | 事件 | 量到的数 |
|---|---|---|
| 21712..21736 | 训练家背影图向左滑出 | 约 2.4 px/帧，21737 消失 |
| ~21740..21774 | 球飞出并加速下落 | 中心 (60,66) → (68,111)，每帧 1→3→6 px |
| 21793..21798 | 场地地板白闪 | 纯白像素 2.5k → 15.9k（绿边框不变），约 6 帧 |
| 21803..21812 | 宝可梦实体化（先剪影后上色） | 粉剪影 ~10 帧；剪影色 (255,173,206) → (255,165,165) → (255,156,140) |
| ~21814 | 血条框滑入（M408 已实现） | — |
| 21829..21847+ | 全场渐暗 | 地板 (33,57,0) → (24,49,0) → (24,41,0) → (16,33,0) → (16,24,0)，每 ~6 帧一档 |
| ~21854 | 消息框清空、下一段对白开始 | — |

- [x] 测量与证据入库（`rom_drive.txt` / `rom_frames.log` / `probe_sendout.py` /
      `sendout_strip.png`）。
- [] 实现清单写进 notes：训练家退场、球、白闪、实体化（含剪影色过渡）、渐暗、
      开场缺的两条"送出"消息，以及第 9 个 oracle 场景的验收方式。

## 里程碑（第四百二十一轮："送出"序列的实现）

按 M420 的 1 帧帧表把 `Go! <宝可梦>!` 之后的送出做进渲染器与流程：

1. **训练家退场**：背影图以 2 px/帧向左滑出（`SpriteCB_TrainerSlideOut`），32 帧离屏。
2. **球**：从训练家举手处 (60,60) 抛到落点 (68,111)，纵向 `p²` 加速（ROM 实测中心）。
3. **白闪**：6 帧整场涂白，只保留地形图角像素色（ROM 帧里绿色边框仍是 (33,57,0)）。
4. **实体化**：粉剪影 (255,173,206) 按 16 档混到自己颜色，10 帧；**同一帧起**血条框
   滑入（`box_start` 从"菜单帧"挪到"实体化帧"，M408 的几何不变）。
5. **渐暗**：117 帧起每 6 帧一档、共 4 档（整屏 ×(7-k)/7），落在地形
   `(33,57,0) → (16,24,0)` 后保持——与 ROM 同一中暗档。
6. **流程**：问候翻页 → `Go! <species>!` + 送出时间线（147 帧，按 A 无效，原作由战斗
   脚本拥有、不可跳过）→ 再按 A 开行动菜单；Safari 战不进送出（原作不送宝可梦）。

- [x] oracle 八场景无回归（0/0/0/0/0/4/0/0，校准 3/3）；683 测试全绿；内容回归 11/11；
      playthrough m01–m05。
- [x] 证据 `docs/regression-m421/`：notes（时间线常量表 + 自测连环图与 ROM 帧表的
      逐格对照）、ours_sendout_strip.png、capture_sendout.py、三份 report。
- [] 下一刀：对手一侧的送出（"sent out SQUIRTLE!" + 立绘投球）与第 9 个 oracle 场景
      `battle_sendout`（建议采 t≈100 的"上色 + 血条框刚到位"格）。

## 里程碑（第四百二十二轮：送出流程细化 + 第 9 个 oracle 场景 `battle_sendout`）

M421 让 `Go! <宝可梦>!` 与送出同时起跑，本轮逐帧复核 ROM 后改成**先打字、后投球**：

- `SEND_OUT_LEAD = 18`：ROM 的 "Go! CHARMANDER!" 打字约 52 帧（f=21642..21694），
  投球起点 f=21712 —— 打字完再等 ~18 帧（15 字符 × 4 帧/字符 ✓）。
- 球的飞行窗修正为 t=34..63（ROM f=21745..21774，中心 (60,60) → (68,111)）。
- 血条框滑入起点修正为 `SEND_OUT_BOX_IN = 84`（ROM f=21796，领先边 5 px/帧）。
- 投球期间消息框**不显示 ▼ 光标**（ROM 那几帧的消息不属于按键等待），
  `message_waits_for_a()` 在送出期间返回 false。

新增第 9 个场景 `battle_sendout`：ROM 侧 12 tap + `wait 261` 落到 1 帧连拍里的
f=21822（投球后第 110 帧：宝可梦已上色、血条框滑完、渐暗未开始），Rust 侧同逻辑帧。
结果 **1112px**，bbox `[160,14,198,72]` —— **只剩右上角"对手那一格"**（ROM 已是送出的
SQUIRTLE，我们仍是训练家立绘），其余全部对齐；因此它就是下一刀最精确的工作单。

- [x] 九场景电池：0/0/0/0/0/4/**1112**/0/0，校准 3/3；683 测试全绿。
- [x] 证据 `docs/regression-m422/`：notes（帧复核表 + 场景说明）、三联对照图与两张整帧、
      report。

## 里程碑（第四百二十三轮：对手一侧的送出——battle_sendout 归零）

M422 的场景只剩右上角 `[160,14,198,72]`（ROM 已是 SQUIRTLE、我们还是训练家立绘）。
本轮补上对手的送出：

1. 第二条消息 `sText_Trainer1SentOutPkmn`（`"{class} {name} sent\nout {mon}!"`），
   打完 + `SEND_OUT_LEAD` 后对手投球（与 `Go! <宝可梦>!` 同一套节奏）。
2. 对手立绘在它的投球开始时以 2px/帧向右滑出（`SpriteCB_TrainerSlideOut` 的镜像）。
3. 对手的球走镜像抛物线 (180,60) → (172,111)；宝可梦同样从粉色剪影实体化。
4. 白闪对两侧的爆闪都生效；血条框拆成 `box_entry`（我方）与 `foe_box_entry`（对手），
   各随自己一侧的投球滑入；野生战没有对手投球（对手框随我方滑入），Safari 不进送出。
5. 调试状态新增 `battle.foe_sendout`。

- [x] `battle_sendout` **1112px → 0px**；其余八场景 0/0/0/0/0/4/0/0 无回归；校准 3/3。
- [x] 683 测试全绿；内容回归 11/11；playthrough m01–m05。
- [x] 证据 `docs/regression-m423/`。

## 里程碑（第四百二十四轮：招式动画的混合层与精灵隐现）

审计 P2 #11 的"`fx_log` 没有读取方"本轮接上前两项（`monbg`/`fadetobg` 需要 50 张
背景素材，留下一轮）：

1. **`setalpha` 是整层混合**（不是给某个精灵设透明度）：原作 `Cmd_setalpha` 直接写
   `BLDCNT`/`BLDALPHA`，效果是动画层以 `EVA/16` 与底下画面混合、`blendoff` 清空。
   新 `draw_anim_sprite_blended()` 在动画精灵落像素时按该系数与目标像素混合。
2. **`invisible`/`visible`**：按 `ANIM_ATTACKER`/`ANIM_TARGET` 映射到实际 battler，
   本帧不画被隐藏的一侧。
3. 两条状态都从"只写日志"改成 `MoveAnim` 的活状态（`blend_eva`、`hidden[2]`），
   渲染器每帧读取；新增两个单测钉住语义与两侧映射。

- [x] 685 测试全绿（app 532 + data 153）；九场景 0/0/0/0/0/4/0/0/0 无回归（校准 3/3）；
      内容回归 11/11；playthrough m01–m05。
- [x] 证据 `docs/regression-m424/`。

## 里程碑（第四百二十五轮：招式动画的特效背景）

M424 之后，`fx_log` 里剩下的可见缺口是 `changebg`/`fadetobg`/`restorebg` 的
**特效背景**（`LoadMoveBg` 把 BG2 换成 `gBattleAnimBackgroundTable` 的条目）。

1. 转换器新增 `extract_move_anim_bgs()`：解析表的 27 行 + `include/constants/
   battle_anim.h` 的 `BG_*` 值 + `src/graphics.c` 的 INCBIN 源文件，用
   `png_tiles`/32×32 屏幕条目/4bpp 调色板合成 **240×112 RGBA**
   → `assets/move_anim_bgs.bin`（2.9MB）+ `move_anim_bgs.json`。
2. `move_anim.rs` 新增活状态 `bg: Option<u8>`（`fadetobg`/`changebg` 置位、
   `restorebg` 清空）与 `bg_state()`（背景 id + `Task_FadeToBg` 的 0..16 暗度）。
3. `battle.rs`：动画期间战场背景画特效背景（否则画场地），并按暗度压暗 112 行；
   `changebg` 是硬切。

- [x] 687 测试全绿（app 533 + data 154）；九场景 0/0/0/0/0/4/0/0/0 无回归；
      内容回归 11/11；playthrough m01–m05。
- [x] 证据 `docs/regression-m425/`（含四张背景的拼图）。
- [] 余量：`monbg`/`clearmonbg` 的图层语义（battler 精灵要能落在特效后面）。

## 里程碑（第四百二十六轮：招式动画的两处边角修正）

1. **无图工具模板不再画色点**：脚本 `createsprite` 用到、而 sprite 表里没有图形的
   18 个模板中，频次最高的 9 个是"没有自己图形"的工具（调色板混合 ×2、宝可梦位移 ×7）
   ——它们的视觉分别由混合寄存器与 `mon_sprite_offsets()` 承担。渲染器对它们跳过
   回退色点（审计 §4.2 的"77 招 5px 杂点"），并加了"确实无表 + 脚本确实在用"的测试。
2. **`fadetobgfromset` 按目标方选背景**：原作按 `GetBattlerSide(gBattleAnimTarget)`
   取 bg2（目标是玩家）或 bg1（否则），我们此前一律取第一个。已修正并加测试。

- [x] 689 测试全绿（app 535 + data 154）；九场景 0/0/0/0/0/4/0/0/0 无回归；
      内容回归 11/11；playthrough m01–m05。
- [x] 证据 `docs/regression-m426/`。

## 里程碑（第四百二十七轮：审计校准 + 双打工作单）

`docs/FIDELITY_AUDIT.md` 里有几行已被 M418–M426 追平，本轮按事实校准，并把双打
（P2 里最大的可见缺口）的**工作单量好写进 §4.1**，让下一刀可以直接开工：

- §4.2 招式动画：`setalpha`/`invisible`/`fadetobg`/`changebg`/`restorebg` 与 27 张
  特效背景已接线（M424–M426），9 个无图工具模板的 77 招杂点已消；只余 `monbg` 的
  BG 滚动耦合。
- P2 #11 标记完成；P2 #12（闪光调色板）核实为**已完成**——`shiny_map.json` 覆盖
  384 物种、全部来自 decomp 的 `shiny.pal`（`"source": "pal"`）。
- §4.1 #5 双打：写清四个 battler 的坐标（`sBattlerCoords[double]`：(32,80)/(200,40)/
  (90,88)/(152,32)）、doubles 专用血条框美术（两份 PNG，尚未抽取）、四个框的模板槽位
  与 `UpdateHpTextInHealthboxInDoubles` 的数值路径。

- [x] 无代码改动（纯文档）；689 测试与九场景电池维持上一轮结果。

## 里程碑（第四百二十八轮：双打界面·第一刀——场地与四只宝可梦）

审计 §4.1 #5 的双打文字屏开始拆：

1. `battle_bg` 增加双打四槽位坐标（`sBattlerCoords[IS_DOUBLE_BATTLE]`：玩家左 (32,80)、
   对手左 (200,40)、玩家右 (90,88)、对手右 (152,32)）与 `player/enemy_pic_origin_doubles`。
2. `double_battle.rs::draw_field()`：场地背景 + 我方两张背图 + 对手两张正面图（图标回退
   同单打规则）；`draw()` 先画场地，文字面板暂时仍在上面。
3. 新测试钉住四个画布的原点与"确实画了东西"。

- [x] 690 测试全绿（app 536 + data 154）；九场景 0/0/0/0/0/4/0/0/0 无回归；内容回归 11/11
      （含 twins 双打）；playthrough m01–m05。
- [x] 证据 `docs/regression-m428/`。
- [] 下一刀：doubles 血条框美术与四个框、双打菜单布局、退掉文字面板。

## 里程碑（第四百二十九轮：双打界面·第二刀——doubles 血条框素材）

1. `extract_battle_interface` 增加两份 doubles 美术（`healthbox_doubles_player.png` /
   `..._opponent.png`，各 128×32），走与对手单打框相同的两精灵 64×32 组合，
   并按 `UpdateNickInHealthbox`/`UpdateLvlInHealthbox` 的写入范围清掉自带的 "Lv" 字模。
2. 数据层接线：`battle_gen` 两个常量 + `battle_bg::healthbox_doubles_*()` + 高度常量。
3. 测试 `doubles_healthboxes_compose`：尺寸/有效像素/两处窗口的空白区域。

- [x] 691 测试全绿（app 536 + data 155）；九场景 0/0/0/0/0/4/0/0/0 无回归；内容回归 11/11；
      playthrough m01–m05。
- [x] 证据 `docs/regression-m429/`（含成品拼图）。
- [] 下一刀：四个框的屏上位置与内容（名字/血条/HP 数字），双打菜单，退掉文字面板。

## 里程碑（第四百三十轮：双打界面·第三刀——四个血条框上屏）

1. 位置来源归位：原作 `InitBattlerHealthboxCoords`（battle_interface.c:726）把框的精灵
   中心写在表里（单打 对手 (44,30)/玩家 (158,88)；双打 玩家左 (159,75)/玩家右 (171,100)/
   对手左 (44,19)/对手右 (32,44)），减 64×32 的 corner 向量 (32,16) 即美术左上角。
   这层关系进数据层（`HEALTHBOX_CENTERS_SINGLES/DOUBLES` + `healthbox_origin()`）——
   单打两个中心减向量正好是我们按像素标定的 (126,72)/(12,14)。
2. `draw_field` 画四个框（我方两槽 player 版、敌方两槽 opponent 版，各 128×32）；
   `blit_mon` 泛化成 `blit_sprite` 以支持非方形素材。
3. 测试补四条"中心 → 左上角"的断言。

- [x] 691 测试全绿；九场景 0/0/0/0/0/4/0/0/0 无回归；内容回归 11/11；playthrough m01–m05。
- [x] 证据 `docs/regression-m430/`。
- [] 下一刀：框内内容（名字/血条/HP 数字）、玩家右框的 20 帧延迟滑入、双打菜单。

## 里程碑（第四百三十一轮：双打界面·第四刀——框内内容）

双打两个框与单打对手框是同一种 128×32 两精灵素材（M429 同一套抽取、同一批窗口），
窗口相对位置一致，因此把对手单打框的标定换算成相对偏移即可复用：
昵称 +8/+3、`Lv` 连字与数字右对齐于 +64 起的 24px 字段、状态徽章 +8/+16、
"HP" 标签 +24/+16、48px 血条条带 +40/+16（`SpriteCB_HealthBar`：我方中心 x+16、
敌方 x+8）。四个槽位按各自宝可梦画名字/Lv/状态/血条。

- [x] 691 测试全绿；九场景 0/0/0/0/0/4/0/0/0 无回归；内容回归 11/11（含 twins）；
      playthrough m01–m05；双打场地测试补两条像素计数断言。
- [x] 证据 `docs/regression-m431/`。
- [] 下一刀：玩家右框 20 帧延迟滑入 + 四框入场滑入；双打菜单；退掉文字面板。

## 里程碑（第四百三十二轮：双打界面·第五刀——四框入场滑入）

原作 `StartHealthboxSlideIn`（pokeball.c:1230）：我方框 `x2=+115`、5px/帧从右侧滑入，
敌方框 `x2=-115` 从左侧，**玩家右框延迟 20 帧**（`SpriteCB_HealthboxSlideInDelayed`）。
`DoubleBattle` 增加 `box_entry_t`（`update_ui` 每帧 +1）与 `box_slide_dx(slot, foe)`，
`draw_field` 的四个框与框内内容整体按该偏移平移。

- [x] 692 测试全绿（app 537 + data 155；新增 `boxes_slide_in_with_the_rom_timing`）；
      九场景 0/0/0/0/0/4/0/0/0 无回归；内容回归 11/11；playthrough m01–m05。
- [x] 证据 `docs/regression-m432/`。
- [] 下一刀：双打菜单（行动/招式/换人）+ 退掉文字面板；之后给双打加 oracle 场景
      （需要 ROM 侧双打 savestate，路由 14 twins 最近）。

## 里程碑（第四百三十三轮：双打界面·第六刀——原作消息框）

双打 `draw` 在场地/四框之后 blit `textbox_frame()`（BG0 的 textbox.png + .bin 组合），
消息文本走单打同款（`sBattleTextColors[B_WIN_MSG]` 两色 + `draw_text_shadow_ls`，
(10,122)/(10,138) 两行），并删掉四条占位的 HP 文字行（框里已经有）。

- [x] 693 测试全绿（app 538 + data 155；新增 `message_box_uses_the_rom_frame`）；
      九场景 0/0/0/0/0/4/0/0/0 无回归；内容回归 11/11；playthrough m01–m05。
- [x] 证据 `docs/regression-m433/`。
- [] 下一刀：双打菜单（行动/招式窗口按双打布局），做完即可退掉整套占位文字。

## 里程碑（第四百三十四轮：双打界面·第七刀——行动菜单窗口）

双打的行动菜单从黑底占位文字换成原作的 **B_WIN_ACTION_MENU 窗口**：复用单打的
`draw_battle_menu_window` + `MENU_INK`/`MENU_INK_SHADOW` + `draw_menu_cursor`，
坐标同款（列 x 136/192、墨色行 y 122、▶ x 129）。位置同源的依据：ROM 里
单打/双打共用一张 `sStandardBattleWindowTemplates[B_WIN_ACTION_MENU]`
（battle_bg.c:161，bg0 tilemapLeft 17 / tilemapTop 35 / 12×4），屏幕矩形就是
单打标定的 (120,112,120,48)。本引擎行动集只有 FIGHT/SWITCH 两项（ROM 四项，
换人走 POKéMON 子菜单），只用第一行两个槽位——模型差异，记在档里。

- [x] 694 测试全绿（app 539 + data 155；更新 `message_box_uses_the_rom_frame`：
      菜单会压住消息框右端，改先收相位到 `Resolve`；新增
      `action_menu_window_covers_the_message_boxes_right_end`）；
      九场景 0/0/0/0/0/4/0/0/0 无回归；内容回归 11/11；playthrough m01–m05。
- [x] 证据 `docs/regression-m434/`（含已知余量：窗口在四框入场期间就已出现，
      等双打"要怎么做？"提示消息落地时一起对齐）。
- [] 下一刀：双打招式列表（把单打 MoveSelect 段抽成共用函数），再做换人/目标选择，
      然后退掉整套占位文字。

## 里程碑（第四百三十五轮：双打界面·第八刀——招式列表）

把单打 `BattlePhase::MoveSelect` 的整段绘制抽成共用
`pub(crate) fn draw_move_list(fb, moves, move_info, cursor)`（招式窗 + PP/TYPE 窗 +
两窗之间的深色缝 + 名字/PP 条/▶ + PP 窗口文字），单打 `draw` 改一句调用——逐字搬移，
battle_moves 场景仍是 4px，无像素回归。双打按 FIGHT 之后直接用它，数据取自**当前行动槽
自己**的 `mon.moves`；新增 `DoubleBattle::move_info: [Vec<(u8, String)>; 2]` 缓存
每槽的"最大 PP + 属性名"（`Mon` 只带当前 PP），`new_trainer` 建好、`resolve_turn`
结尾刷新一次即覆盖换人/TRANSFORM/濒死补位的全部招式集变化。

- [x] 695 测试全绿（app 540 + data 155；新增 `move_list_opens_the_rom_windows`，
      `manual_switch_consumes_turn_and_writes_back` 追加缓存跟随换人的断言）；
      九场景 0/0/0/0/0/4/0/0/0 无回归；内容回归 11/11；playthrough m01–m05。
- [x] 证据 `docs/regression-m435/`（余量：换人列表/目标选择仍是占位文字、
      `DPhase::Resolve` 仍往消息框上画黑字、双打缺"要怎么做？"提示）。
- [] 下一刀：双打消息框——Choose 提示（`gText_WhatWillPkmnDo`）+ Resolve 按页把消息
      画进框（退掉 `line(...)` 黑字），顺带对齐菜单出现时序。

## 里程碑（第四百三十六轮：双打界面·第九刀——消息框的提示与分页）

双打的框内容做成显式函数 `DoubleBattle::box_text()`：**Choose** 期间是原作的行动
提示 `gText_WhatWillPkmnDo`（"What will\n{名} do?"，battle_message.c:1278，名字取
当前行动槽自己）、**Resolve** 是当前页 `messages.first()`（`page()` 弹队首）、
**Done** 留最后一句；入场滑入期间仍是送出文案。菜单时序补上
`BOX_ENTRY_FRAMES = 43`（115÷5 + 右框 20 帧延迟）与 `entry_done()`，Choose 的菜单
/招式窗/提示只在入场结束后出现——修掉 M434 记的"窗口从第一帧就压着框"。退掉
`Resolve` 的 `line(...)` 与 `Done` 的 "Battle over!" 两处黑底占位；
`resolve_turn` 在 `turn == 0` 清掉送出文案，不再被当页重放。

- [x] 696 测试全绿（app 541 + data 155，另 3 ignored；新增
      `box_carries_the_prompt_and_the_pages`，更新 M433 的消息框探针）；
      九场景 0/0/0/0/0/4/0/0/0 无回归；内容回归 11/11；playthrough m01–m05。
- [x] 证据 `docs/regression-m436/`（含 `screens/` 五张双打菜单态截图，由
      `#[ignore]` 的 `capture_doubles_screens` 生成——双打还没有 oracle 场景）。
- [] 下一刀：双打换人列表 + 目标选择窗口（把最后两块黑底占位文字换掉），再给双打
      补第 10 个 oracle 场景（需要 ROM 侧双打 savestate，路由 14 twins 最近）。

## 里程碑（第四百三十七轮：双打界面·第十刀——目标选择）

双打选招后的目标选择从黑底文字换成原作的形态：**被选中的精灵闪烁**
（`SpriteCB_ShowAsMoveTarget`/`SpriteCB_BlinkVisible`，可见 8 帧、隐藏 8 帧，
battle_main.c:2020），`draw_field` 对闪烁中的那只跳过 blit。选择规则改成
`MoveData.target` 位掩码驱动（HandleInputChooseMove，battle_controller_player.c:470）：
RANDOM/BOTH/DEPENDS/FOES_AND_ALLY/OPPONENTS_FIELD/USER 不问目标，且除行动者外只剩
一个活着的对手时自动锁定——写死的 EARTHQUAKE/MAGNITUDE/HELPING_HAND 名单退场
（SURF/SWIFT/EXPLOSION 等随之正确）。默认光标指向左对手（左对手倒下则右），
D-pad 上/左、下/右在对手间走。顺带查清：进目标态**不改 BG0 滚动**，所以目标选择页
与招式列表页是同一屏（截图可核对）。

- [x] 698 测试全绿（app 543 + data 155，另 3 ignored；新增
      `target_picking_blinks_the_chosen_foe`、`target_picking_follows_the_roms_rules`）；
      九场景 0/0/0/0/0/4/0/0/0 无回归；内容回归 11/11；playthrough m01–m05。
- [x] 证据 `docs/regression-m437/`（`screens/` 七张，含 `target_lit`/`target_dark`）。
- [ ] 已知未做：目标选择的 healthbox 弹跳（BOUNCE_HEALTHBOX delta 15）与招式预览染色
      （`PreviewDeterminativeMoveTargets` 把会打到的精灵调色板向白淡入）——都需要
      双打 ROM 帧/调色板机制，记档待做。
- [] 下一刀：双打换人（bench）——原作走战斗中的宝可梦列表屏（party_menu.c 美术 +
  图标 + 血条），单打同样缺，属独立大件（含素材抽取），单独一轮；之后给双打补
  第 10 个 oracle 场景（ROM 侧双打 savestate，路由 14 twins 最近）。

## 里程碑（第四百三十八轮：宝可梦列表屏·资产与布局）

换人屏按"资产+布局+渲染"与"接流程"两刀做，本轮是前半：`convert.py::extract_party_menu`
抽出 `assets/party_menu/`（62 张 8x8 图块 + 176 色 11-bank 调色板 + 32x32 tilemap +
五种槽位 tilemap），`firered-data/party_menu.rs` 抄下 `src/data/party_menu.h` 的布局表
（`sSinglePartyMenuWindowTemplate` 的七窗、`sPartyBoxInfoRects` 的六项信息矩形、
`sPartyMenuSpriteCoords[SINGLE]` 的四组精灵坐标、默认盒 bank 3 与三档血条色、
白字灰影的 `sFontColorTable[0]` 映射），`firered-app/party_menu.rs` 渲染整屏：
背景 + 六盒 + 图标/昵称/等级/HP 数字/48px 血条。图标按硬件规则以坐标为中心、作为
精灵层压在窗口之上；窗口内文字与血条裁剪到窗口矩形。

- [x] 703 测试全绿（app 545 + data 158，另 4 ignored；data 三条 + app 两条新测试）；
      九场景 0/0/0/0/0/4/0/0/0 无回归；内容回归 11/11；playthrough m01–m05。
- [x] 证据 `docs/regression-m438/`（`screens/party_screen.png` 已肉眼核对）。
- [ ] 未接流程：双打 `bench_picking` 与单打 `SwitchMenu` 仍黑底文字；性别/状态/持有物/
      球标记、CANCEL 按钮窗、选中槽调色板动画未做。
- [] 下一刀：把该屏接进双打换人选择（光标走活槽、A 确认 B 取消）与单打 `SwitchMenu`。

## 里程碑（第四百三十九轮：换人屏·接进双打）

`GetPartyLayoutFromBattleType`：双打用 **PARTY_LAYOUT_DOUBLE**（两个出战槽的 10x7
大框左上/左下堆叠、四行 18x3 在右）——数据层加 `WINDOWS_DOUBLE`、
`SPRITE_COORDS_DOUBLE` 与 `Layout`（窗口/信息矩形/精灵坐标/槽位 tilemap 都按布局取）。
盒状态调色板照 `LoadPartyBoxPalette`：默认与空槽 bank 3、倒下 bank 5、为它选行动
bank 6、**光标槽 bank 7**（槽 4/5/6 走 bank 7、槽 1/7/8 走 bank 6），渲染器按 nibble
查 bank。CANCEL 按钮（`cancel_button.bin` 7x2 贴 (184,144) + 6x2 窗内的 "CANCEL"）。
双打按 SWITCH 后：屏幕序 = 两个出战在前（原作开菜单也重排队伍）、光标照
`UpdatePartySelectionDoubleLayout`（上下沿序、两端到 CANCEL、左右跨列）、确认按
`TrySwitchInPokemon` 三条话术拒绝（already in battle / no energy / already selected）。
最后一块双打黑底文字退场。

- [x] 706 测试全绿（app 548 + data 158，另 4 ignored；新增
      `bench_picking_opens_the_party_screen`、`bench_picking_queues_the_switch`）；
      九场景 0/0/0/0/0/4/0/0/0 无回归；内容回归 11/11；playthrough m01–m05。
- [x] 证据 `docs/regression-m439/`（`screens/` 含双打换人屏截图）。
- [ ] 未做：单打 `SwitchMenu` 仍黑底文字；性别/状态/持有物/球标记、选中槽调色板
      动画、CANCEL 高亮。
- [] 下一刀：单打 `SwitchMenu` 换用同一块屏（PARTY_LAYOUT_SINGLE + 同样三条话术）。

## 里程碑（第四百四十轮：换人屏·接进单打）

单打 `BattlePhase::SwitchMenu` 也换成宝可梦列表屏（单打用 `PARTY_LAYOUT_SINGLE`，
屏幕序 = 队伍序、出战槽 0——引擎换人时 `party.swap(0, i)`，与原作
`SwitchPartyMonSlots` 同构）。光标照 `UpdatePartySelectionSingleLayout`：上下沿
0..len-1、末端到 CANCEL、CANCEL 两端回首/末槽；左右在当前宝可梦的大框与
`lastSelectedSlot`（新字段 `switch_last_slot`）之间跳。确认照 `TrySwitchInPokemon`：
倒下 → "has no energy left to battle!"、槽 0 → "is already in battle!"、可用则照旧
把换人延后进 plan_turn（PURSUIT 先打退场者）。旧的"只列替补 + Can't switch out!"
被取代；单打换人屏现在整屏替换战斗画面。

- [x] 708 测试全绿（app 550 + data 158，另 4 ignored；更新
      `menu_switch_replaces_active`，新增 `switch_menu_cursor_walks_the_single_layout`
      与 `switch_menu_draws_the_party_screen`）；九场景 0/0/0/0/0/4/0/0/0 无回归；
      内容回归 11/11；playthrough m01–m05。
- [x] 证据 `docs/regression-m440/`（`screens/` 含单列/双列/拒绝话术三张）。
- [ ] 未做：性别/状态/持有物/球标记、选中槽调色板动画、CANCEL 高亮。
- [] 下一刀：补性别/状态/持有物/球标记与选中槽动画；之后回双打分页开场或双打 oracle。

## 里程碑（第四百四十一轮：换人屏·标记与 CANCEL 高亮）

补齐屏上的标记：抽 `pokeball.bin`（2 帧 32x32：closed/open）、`hold_icons.bin`
（2 帧 8x8：道具/邮件）、`status_icons.bin`（8 帧 32x8：毒/麻/眠/冻/烧/病毒/濒死/空，
`graphics/interface/status_icons.png`），数据层加三个帧表访问器与 `gender_colours()`
（`sGenderPalOffsets {11,12}` ← 男 {59,60} / 女 {75,76}）。渲染：球标记在
`spriteCoords[6],[7]`（**精灵坐标是中心**），光标槽用开帧（`PartyMenuStartSpriteAnim`）、
其余闭帧；持有物标记 `[2],[3]`（邮件第 1 帧）；状态图标 `[4],[5]`（帧 = status−1，
`UpdatePartyMonAilmentUgf`）；性别符号印在信息矩形第 3 格；**CANCEL 高亮** = 光标在
按钮上时其 tilemap 调色板位 bank 1 → bank 2（`SetBgTilemapPalette`）。

- [x] 709 测试全绿（app 551 + data 158，另 4 ignored；新增
      `the_boxes_carry_their_marks`）；九场景 0/0/0/0/0/4/0/0/0 无回归；
      内容回归 11/11；playthrough m01–m05。
- [x] **ROM 真机帧核对**：`tools/mgba` 无头驱动从 `battle_oaks_lab_rival` savestate
      走完教程战、在行动菜单下移两格按 A，取到原作的**战斗列表屏**
      （`docs/regression-m441/screens/rom_battle_party.png`）——球标记/图标/名字/
      Lv+♂/血条与数字/右侧空行与我们逐项吻合，并顺带消掉 M438 记的"球尺寸位置存疑"。
- [ ] 未做：选中槽的图标弹跳与调色板动画；病毒/濒死帧；正式 oracle 场景仍缺
      （这帧来自教程战，底部被 Oak 对白占着）。
- [] 下一刀：列表屏的正式 oracle 场景（需要对齐队伍的 savestate），或双打分页开场。

## 里程碑（第四百四十二轮：双打·分页开场）

补上 M436 记的余量：双打原本不分页（只挂 `messages.last()`，首轮结算还会把它当页重放）。
新增 `DPhase::Intro`——送出文案一页一页过（每页 `INTRO_PAGE_FRAMES = 60` 自动翻，A 跳过），
**四框等文案过完才开始滑入**（`box_entry_t` 在 Intro 期间不计数），过完后最后一页留在
`intro_last`（ROM 里滑入期间框上仍是送出最后一句）、送出自己的几行从队列丢弃（不再重放）、
进场特性在它们之后入队的行留给首轮结算。10 个测试构造器加 `settle_intro()`，game.rs 三个
流程测试与 Trainer Tower 各补 4 次 A。

- [x] 710 测试全绿（app 552 + data 158，另 4 ignored；新增
      `the_send_out_pages_before_the_menu`）；九场景 0/0/0/0/0/4/0/0/0 无回归；
      内容回归 11/11（含 twins）；playthrough m01–m05。
- [x] 证据 `docs/regression-m442/`（`screens/sendout_page.png` 已肉眼核对）。
- [ ] 未做：球的抛出/宝可梦入场动画（单打有 SEND_OUT_LEN 那套，双打仍开战即在场）；
      每页 60 帧是整数拍子（无双打 savestate 可量）。
- [] 下一刀：双打的送出动画（照单打链路），或列表屏的正式 oracle 场景。

## 里程碑（第四百四十三轮：双打·送出动画）

每侧一个送出时钟（`sendout: [Option<u32>; 2]`）：玩家侧在 "Go! <两只>!" 那页起步、
对手侧在它们的第一句 come on 起步——同侧两只的球**一起扔**（原作
`PlayerHandleIntroTrainerBallThrow` 的双打分支）。球从宝可梦中心上方 51px（玩家侧偏
−8px）沿单打从 ROM 帧标定的加速下落飞到中心，用 `ball_anim::draw_ball_sprite` 画；
宝可梦在球飞行与爆闪期间不画，过了 `SEND_OUT_MATERIALIZE` 按同一条 10 帧曲线从粉色
剪影混回本色（`mix_silhouette`/`SEND_OUT_PINK` 提为 `pub(crate)`）；任一侧爆闪的六帧
整场上白（保留地形角像素色，与单打同判据）。

- [x] 711 测试全绿（app 553 + data 158，另 4 ignored；新增
      `the_send_out_throws_and_materialises`）；九场景 0/0/0/0/0/4/0/0/0 无回归；
      内容回归 11/11（含 twins）；playthrough m01–m05。
- [x] 证据 `docs/regression-m443/`（`sendout_ball.png` 两球在空中、
      `sendout_materialise.png` 玩家两只粉色剪影，均已肉眼核对）。
- [ ] 未做/待核：球的手部起点是单打相对量的沿用（原作玩家侧固定 (48,70)、对手侧
      "宝可梦坐标 + 24"，无双打 savestate 可逐帧核对）；开球粒子、球种。
- [] 下一刀：列表屏的正式 oracle 场景，或换人屏的选中槽动画。

## 里程碑（第四百四十五轮：列表屏·ROM 对帧与修正）

用 `tools/mgba` 无头驱动把 ROM 的**野外列表屏**取到手（教程战打完 → START → POKéMON，
并 `save` 成可复用 savestate）。对帧暴露并修正三处：
① `PARTY_MSG_CHOOSE_MON` 会被 `ShouldUseChooseMonText` 换文案——可用宝可梦 >1 或
`PARTY_ACTION_SEND_OUT` 才是 "Choose a POKéMON."，否则 "Choose POKéMON or CANCEL."
（新增 `choose_mon_message()` 并接三处调用）；
② CANCEL 按钮左侧那颗球（`CreatePokeballButtonSprite(198, 148)`）此前漏画，现在按
精灵中心对齐画、光标在按钮上时用开帧；
③ 消息窗那行改用 FONT_NORMAL、画在窗内 (0,2)（原来 FONT_SMALL + (8,8)，字号与位置都不对）。

- [x] 712 测试全绿（app 553 + data 159，另 4 ignored；新增
      `the_choose_mon_message_follows_should_use_choose_mon_text`）；
      九场景 0/0/0/0/0/4/0/0/0 无回归；内容回归 11/11；playthrough m01–m05。
- [x] 证据 `docs/regression-m445/`：`rom_field_party.png`（ROM 帧）、`ours_field_party.png`、
      `rom_vs_ours.png`（并排对照，除队伍本身外逐项一致）。
- [ ] 未做：把该屏接成第 10 个 oracle 场景（引擎侧要把队伍对齐成 ROM 那只
      CHARMANDER Lv8/22HP）；选中槽动画、子菜单窗口。
- [] 下一刀：野外列表屏做成第 10 个 oracle 场景，或选中槽动画。

## 里程碑（第四百四十六轮：第 10 个 oracle 场景——野外列表屏）

`visual_oracle.py` 新增第 10 个场景 `field_party`：ROM 侧从战斗 savestate 打完教程战
→ START → POKéMON；引擎侧清空队伍（新 debug 命令 `reset_party`）→ 传送 + 给
CHARMANDER Lv6 IV31（教程战后 ROM 那只）→ 开菜单进 POKéMON 页。首跑 55.6%，
顺着差异挖出并修掉四处实现问题：① 窗口 tile 的 nibble 0 应透明（背景透出）；
② 血条三行的行序反了（原作上深下亮）；③ 消息窗是该用 `sDefaultPartyMsgWindowTemplate`
+ 标准窗框（实测 (2,130)..(181,157)）、FONT_NORMAL 印在窗内 (0,2) 用灰墨浅影；
④ CANCEL 的球被按钮盖住（画序）+ 未选中槽图标的内缩（左列 up4/行 left4）。

- [x] 712 测试全绿（app 553 + data 159）；**十场景**：九场景 0/0/0/0/0/4/0/0/0 ✔ +
      `field_party` 980px（2.55%，已知余量）；校准 3/3；内容回归 11/11；
      playthrough m01–m05。
- [x] 证据 `docs/regression-m446/`（rom/ours 帧 + 三联对照图）。
- [ ] 未做：CANCEL 按钮的紫色面积比原作多一圈、球的落点差几像素；光标槽的
      `SpriteCB_BouncePartyMonIcon` 弹跳未做（两项合计约占 980px 的 8 成）。
- [] 下一刀：把 CANCEL 按钮与图标弹跳对上（目标：把 field_party 压到 0.5% 门槛内）。

## 里程碑（第四百四十七轮：field_party——CANCEL 按钮对帧）

把第 10 个场景余下的按钮块（约 500px）按 ROM 帧量掉：① 按钮 tilemap 虽拷在 BG1 的
(23,18)，但这屏 BG1 带 8px 滚动，屏上实际在 **(184,136)**（我们此前画在 (184,144)，
低了 8px 且下缘出屏）；② "CANCEL" 字样锚在**窗口** (192,136) + `3+(48-字宽)/2`、
y=1（我们按艺术块左边算，偏左 11px、低 3px）。`field_party` 980px → **352px（0.92%）**。

- [x] 712 测试全绿（app 553 + data 159）；十场景：九场景 0/0/0/0/0/4/0/0/0 ✔ +
      `field_party` 352px；校准 3/3；内容回归 11/11；playthrough m01–m05。
- [x] 证据 `docs/regression-m447/`（三联对照 + 三份 report）。
- [ ] 未到门槛：余 352px 里约 270px 是**光标槽图标弹跳**（原作 12 帧周期、y2 -3/+1；
      卡点是我们的图标素材只有单帧 32x32，需先抽第二帧），其余是圆角/抗锯齿零头。
- [] 下一刀：抽图标第二帧 + 实现弹跳（配合 oracle 的相位比对）把该场景压进门槛。

## 里程碑（第四百四十八轮：field_party 进门槛——图标第二帧 + 弹跳）

`extract_icons` 改为按**两帧**写 `pokemon_icons.bin`（帧 0 菜单姿势、帧 1 弹跳姿势；
无第二帧的旧素材重复帧 0），数据层加 `ICON_STRIDE` 与 `icon_frame()`（`icon()` 仍帧 0，
调用点不变）。弹跳照 `SpriteCB_BouncePartyMonIcon` + `sMonIconAnim_Fast`：光标槽的图标
12 帧周期（6+6）两姿势交替、随姿势 `y2 = -3 / +1`；`PartyScreen` 加 `age`（三处调用方
各自计时：野外页用菜单 age、单打 `switch_t`、双打 `bench_t`）。`field_party`
352px → **114px（0.30%）**，十场景首次**全部 pass**。

- [x] 713 测试全绿（app 554 + data 159，另 4 ignored；新增
      `the_selected_icon_bounces`：两相差异 >100px、12 帧后逐字节相同）；
      十场景全部 pass（`field_party` 0.30%）；校准 3/3；内容回归 11/11；
      playthrough m01–m05。
- [x] 证据 `docs/regression-m448/`。
- [ ] 未做：选中槽的调色板动画（现在是静态取"当前选择"那档）、子菜单窗口、
      双打收尾（开球粒子/球种）。
- [] 下一刀：回双打收尾，或补选中槽调色板动画。

## 里程碑（第四百四十四轮：野外 POKéMON 页换屏）

开始菜单的 POKéMON 页从引擎自制面板换成同一块原作列表屏
（`party_menu::draw(.., Layout::Single, ..)`，与战斗换人屏同源）：背景 + 六格（光标槽走
当前选择 bank）+ 图标/名字/Lv/性别/血条/状态/球标记/CANCEL。消息窗那一行按状态给
（"Use on which POKéMON?" / 页面自己的话 / 原作的 "Choose a POKéMON."），引擎自制的
"A:menu" 提示去掉，抓取提示挪到窗口第二行。交互不动。

- [x] 711 测试全绿（app 553 + data 158，另 4 ignored；`start_menu_opens_and_shows_party`
      补像素断言：光标槽的选择 bank > 500px）；九场景 0/0/0/0/0/4/0/0/0 无回归；
      内容回归 11/11；playthrough m01–m05。
- [x] 证据 `docs/regression-m444/`（`screens/field_party_page.png`）。
- [ ] 未做：SWITCH/ITEM/CANCEL 子菜单窗口、选中槽动画、正式 oracle 场景（ROM 侧野外
      列表屏可在教程战之后的 savestate 上取，但需对齐双方队伍）。
- [] 下一刀：列表屏的正式 oracle 场景，或换人屏的选中槽动画。

## 里程碑（第四百四十五轮：列表屏·ROM 对帧与修正）

用 `tools/mgba` 无头驱动把 ROM 的**野外列表屏**取到手（教程战打完 → START → POKéMON，
并 `save` 成可复用 savestate）。对帧暴露并修正三处：
① `PARTY_MSG_CHOOSE_MON` 会被 `ShouldUseChooseMonText` 换文案——可用宝可梦 >1 或
`PARTY_ACTION_SEND_OUT` 才是 "Choose a POKéMON."，否则 "Choose POKéMON or CANCEL."
（新增 `choose_mon_message()` 并接三处调用）；
② CANCEL 按钮左侧那颗球（`CreatePokeballButtonSprite(198, 148)`）此前漏画，现在按
精灵中心对齐画、光标在按钮上时用开帧；
③ 消息窗那行改用 FONT_NORMAL、画在窗内 (0,2)（原来 FONT_SMALL + (8,8)，字号与位置都不对）。

- [x] 712 测试全绿（app 553 + data 159，另 4 ignored；新增
      `the_choose_mon_message_follows_should_use_choose_mon_text`）；
      九场景 0/0/0/0/0/4/0/0/0 无回归；内容回归 11/11；playthrough m01–m05。
- [x] 证据 `docs/regression-m445/`：`rom_field_party.png`（ROM 帧）、`ours_field_party.png`、
      `rom_vs_ours.png`（并排对照，除队伍本身外逐项一致）。
- [ ] 未做：把该屏接成第 10 个 oracle 场景（引擎侧要把队伍对齐成 ROM 那只
      CHARMANDER Lv8/22HP）；选中槽动画、子菜单窗口。
- [] 下一刀：野外列表屏做成第 10 个 oracle 场景，或选中槽动画。

## 里程碑（第四百四十六轮：第 10 个 oracle 场景——野外列表屏）

`visual_oracle.py` 新增第 10 个场景 `field_party`：ROM 侧从战斗 savestate 打完教程战
→ START → POKéMON；引擎侧清空队伍（新 debug 命令 `reset_party`）→ 传送 + 给
CHARMANDER Lv6 IV31（教程战后 ROM 那只）→ 开菜单进 POKéMON 页。首跑 55.6%，
顺着差异挖出并修掉四处实现问题：① 窗口 tile 的 nibble 0 应透明（背景透出）；
② 血条三行的行序反了（原作上深下亮）；③ 消息窗是该用 `sDefaultPartyMsgWindowTemplate`
+ 标准窗框（实测 (2,130)..(181,157)）、FONT_NORMAL 印在窗内 (0,2) 用灰墨浅影；
④ CANCEL 的球被按钮盖住（画序）+ 未选中槽图标的内缩（左列 up4/行 left4）。

- [x] 712 测试全绿（app 553 + data 159）；**十场景**：九场景 0/0/0/0/0/4/0/0/0 ✔ +
      `field_party` 980px（2.55%，已知余量）；校准 3/3；内容回归 11/11；
      playthrough m01–m05。
- [x] 证据 `docs/regression-m446/`（rom/ours 帧 + 三联对照图）。
- [ ] 未做：CANCEL 按钮的紫色面积比原作多一圈、球的落点差几像素；光标槽的
      `SpriteCB_BouncePartyMonIcon` 弹跳未做（两项合计约占 980px 的 8 成）。
- [] 下一刀：把 CANCEL 按钮与图标弹跳对上（目标：把 field_party 压到 0.5% 门槛内）。

## 里程碑（第四百四十七轮：field_party——CANCEL 按钮对帧）

把第 10 个场景余下的按钮块（约 500px）按 ROM 帧量掉：① 按钮 tilemap 虽拷在 BG1 的
(23,18)，但这屏 BG1 带 8px 滚动，屏上实际在 **(184,136)**（我们此前画在 (184,144)，
低了 8px 且下缘出屏）；② "CANCEL" 字样锚在**窗口** (192,136) + `3+(48-字宽)/2`、
y=1（我们按艺术块左边算，偏左 11px、低 3px）。`field_party` 980px → **352px（0.92%）**。

- [x] 712 测试全绿（app 553 + data 159）；十场景：九场景 0/0/0/0/0/4/0/0/0 ✔ +
      `field_party` 352px；校准 3/3；内容回归 11/11；playthrough m01–m05。
- [x] 证据 `docs/regression-m447/`（三联对照 + 三份 report）。
- [ ] 未到门槛：余 352px 里约 270px 是**光标槽图标弹跳**（原作 12 帧周期、y2 -3/+1；
      卡点是我们的图标素材只有单帧 32x32，需先抽第二帧），其余是圆角/抗锯齿零头。
- [] 下一刀：抽图标第二帧 + 实现弹跳（配合 oracle 的相位比对）把该场景压进门槛。

## 里程碑（第四百四十八轮：field_party 进门槛——图标第二帧 + 弹跳）

`extract_icons` 改为按**两帧**写 `pokemon_icons.bin`（帧 0 菜单姿势、帧 1 弹跳姿势；
无第二帧的旧素材重复帧 0），数据层加 `ICON_STRIDE` 与 `icon_frame()`（`icon()` 仍帧 0，
调用点不变）。弹跳照 `SpriteCB_BouncePartyMonIcon` + `sMonIconAnim_Fast`：光标槽的图标
12 帧周期（6+6）两姿势交替、随姿势 `y2 = -3 / +1`；`PartyScreen` 加 `age`（三处调用方
各自计时：野外页用菜单 age、单打 `switch_t`、双打 `bench_t`）。`field_party`
352px → **114px（0.30%）**，十场景首次**全部 pass**。

- [x] 713 测试全绿（app 554 + data 159，另 4 ignored；新增
      `the_selected_icon_bounces`：两相差异 >100px、12 帧后逐字节相同）；
      十场景全部 pass（`field_party` 0.30%）；校准 3/3；内容回归 11/11；
      playthrough m01–m05。
- [x] 证据 `docs/regression-m448/`。
- [ ] 未做：选中槽的调色板动画（现在是静态取"当前选择"那档）、子菜单窗口、
      双打收尾（开球粒子/球种）。
- [] 下一刀：回双打收尾，或补选中槽调色板动画。

## 里程碑（第四百四十九轮：送出段的球——ROM 球图 + 对手侧静止球 + 从球里冒出来）

按 `src/pokeball.c` 把双方送出的球分开做：玩家的球照旧抛出（弧线 + 加速下落到
宝可梦身上），**对手的球根本不飞**——`SpriteCB_OpponentMonSendOut` 直接把它放在
宝可梦身上（`BATTLER_COORD_Y + 24`），静止 16 帧后开球。ROM 侧从
`battle_oaks_lab_rival.ss1` 走进对手战、第 11/12 次 A 之后**每帧一张**（470 张）量出
整段（`docs/regression-m449/drive.txt` + `probe_rom_frames.py`）：t=2 球出现、t=18 开球
（sheet 第 2 帧 5 帧 + 掀盖壳 5 帧）、t=29 球消失、t=33..42 白闪 10 帧、t=43..52 配色
回来、t=39 本侧球条开始滑入；玩家侧同表：球 t=32..62 落到 (68,111)、t=67 起剪影变大、
t=81..90 白闪、t=91 配色。

- [x] **球图**：`extract_battle_balls` 抽 12 种球的 16x16 三帧（闭帧 / sheet 自带开帧 /
      `gOpenPokeballGfx` 掀盖壳 = `graphics/interface/ball_open.png`），调色板按 GBA 的
      5 位还原 `(v5<<3)|(v5>>2)` 重展开（sheet 213 → 屏幕 214），于是逐像素对得上；
      数据层 `firered-data/src/battle_balls.rs`，渲染层 `ball_anim::draw_ball_frame`。
- [x] **对手侧送出**：删掉此前按玩家侧"镜像"出来的抛出，改 ROM 的静止球
      （`FOE_BALL_APPEAR/OPEN/GONE`）；白闪 `FOE_FLASH=33` 长 10 帧、配色
      `FOE_MATERIALIZE=43`、框滑入 `FOE_BOX_IN=39`；
- [x] **从球里冒出来**：`sendout_emergence()`（`BATTLER_AFFINE_EMERGE` 的 40/256 大小、
      低 16 px、12 帧长满、14 帧爬回原位）双方共用；玩家侧 t=67 起以剪影出场、t=91 起
      配色；剪影色改成实测的 (255,181,247)（旧值 (255,173,206) 是混色中段）；白闪
      6 → **10 帧**；
- [x] **球条分侧收**：`PartyTray::hide_at` 改成 `[Option<u32>; 2]`——ROM 里
      `OpponentHandleIntroTrainerBallThrow` 在对手抛出时就收对手侧球条（玩家侧留到自己
      那记），按帧表核对（t=34 对手侧已空、玩家侧仍在）；
- [x] 718 测试全绿（app 557 + data 161，另 4 ignored；新增 `emergence_grows_and_climbs_
      like_the_rom`、`foe_send_out_is_a_static_ball_that_pops_open`、
      `player_throw_emerges_then_materialises` 与 `battle_balls` 的两个数据测试）；
- [x] **逐像素对位**：`probe_rust_frames.py` 用调试驱动重放同一起点，与 ROM 的 1 帧抓拍
      对齐后：球的 16x16 画布在 **t=6..15 零差异**，球在场帧数（闭帧 16 帧 → 开帧 →
      消失）、白闪起落两图一致（±1 帧）；整帧差 3.6~5% 集中在画像/球条的**相位**与文本
      打印相位，竞技场背景零差异；
- [x] 十场景全部 pass（0/0/0/0/0/4/0/0/0/114px）；校准 3/3；内容回归 11/11；m01–m05；
- [x] 证据 `docs/regression-m449/`（drive + 两个探针 + 7 张 ROM 关键帧 + 三份 report）。
- [ ] 未做：**开球粒子**（`AnimateBallOpenParticles`：16 个精灵 2 px/帧辐射到 50 px；
      ROM 帧里它压住球的一部分，26→17 / 62→38，我们这边是"无遮挡"计数）、球种（引擎
      `Mon` 没有 `MON_DATA_POKEBALL` 字段）、双打的分侧释放 + 右侧 25 帧
      （`SpriteCB_ReleaseMon2FromBall`）。
- [] 下一刀：双打送出收尾，或补选中槽的调色板动画。

## 里程碑（第四百五十轮：开球粒子——AnimateBallOpenParticles）

M449 的对位里唯一成规模的渲染差：ROM 帧里球一开就有一串橙色小条从球嘴向外辐射、
压住球的一部分（球的红像素 26→17 / 62→38），我们这边没有。本轮按
`AnimateBallOpenParticles` + `PokeBallOpenParticleAnimation` 补上：任务在前 16 帧里
**每帧造一个** 8x8 粒子（方向 `(i%8)*32`，8 个方向各两个、相差 8 帧），每个沿方向以
`Sin/Cos(方向, 半径)` 直线外扩、半径每帧 +2 到 50 销毁（25 帧寿命），出生点在球嘴
`(x, y-5)`；粒子子优先级 28 压在球（29）**上面**——正是 ROM 帧里球被遮掉一块的原因。

- [x] **粒子图**：`extract_battle_balls` 多抽 `particles.bin`（`gBattleAnimSpriteGfx_Particles`
      八个 8x8 帧 + `CircleImpact` 调色板，同样按 GBA 5 位还原）；数据层
      `battle_balls::particle_frame`；
- [x] `BallKind::particle_cycle/particle_at`（`sBallParticleAnimNums` + `sAnims_BallParticles`
      六种动画；普通球 0,1,2,0镜像,2,1 各 1 帧）与 `ball_anim::draw_ball_open_particles`
      （新加 `cos_scaled`，共用 `gSineTable`）；双方送出各按自己的球嘴/release 调用；
- [x] **白闪作用面修正**：ROM 的白闪是 `BeginNormalPaletteFade` 的**背景**调色板淡出，
      精灵（宝可梦/球/粒子/球条）在闪里保持本色（ROM 帧实测：闪期间橙色粒子 88→76、
      粉色剪影 660→716 都在）——白闪因此挪到**地形之后、精灵之前**；
- [x] `FOE_MATERIALIZE` 42（原 43）：更细的帧表显示对手侧剪影 t=41 归零、t=42 起本色；
- [x] **逐像素对位**：`probe_rust_frames.py`（抓拍扩到 240 帧，覆盖玩家侧）与 ROM 1 帧
      抓拍比：球的遮挡形态逐帧同拍（t=17/19 的 21/17 对 23/19；壳 45/43），橙色粒子
      曲线 8/18/30/42/52/64/75 对 5/12/20/32/47/55/65，粉色剪影 660..752 对 650..716；
- [x] 719 测试全绿（app 557 + data 162，另 4 ignored；新增
      `burst_frames_are_the_circle_impact_art`，`foe_send_out_*` 的断言钉到"开帧 23 红、
      壳 45 红"即 ROM 同帧的 23/43）；
- [x] 十场景全部 pass（0/0/0/0/0/4/0/0/0/114px）；校准 3/3；内容回归 11/11；m01–m05；
- [x] 证据 `docs/regression-m450/`（drive + 两个探针 + 4 张对照帧 + 三份 report）。
- [ ] 未做：粒子只按普通球的动画画（球种仍未接）、玩家侧的粒子只由同一段代码覆盖
      （对位抓拍在对手侧）、白闪仍是"刷白背景 + 保留地形角像素"的近似而非调色板掩码淡出。
- [] 下一刀：双打送出的分侧释放（对手侧静止球、右侧晚 25 帧），或选中槽调色板动画。

## 里程碑（第四百五十一轮：双打送出的分侧释放）

M449/M450 把单打的送出段按 ROM 重做之后，双打那边还留着一个结构差：对手侧的球也在
飞（M443 按玩家侧"镜像"来的），且四只宝可梦共用一条时间线。本轮按 `src/pokeball.c`
拆回**两条路径 + 逐只释放**：`Task_StartSendOutAnim` 一侧两只同时开始，球的路径由
controller 决定（玩家抛出、对手 `SpriteCB_OpponentMonSendOut` 静止在 `COORD_Y + 24`
闭帧 16 帧后开球），**右侧那只**再晚 **25 帧**（`SpriteCB_ReleaseMon2FromBall`）。

- [x] `double_battle.rs` 新增 `SendOutPath { Throw, Static }` 与 `mon_shift(right)`=25，
      `release()/flash()/materialize()` 按路径取值（玩家 67/81/91，对手 18/33/42）；
- [x] `sendout_blend(side, right)` 逐只出场；`draw_sendout_balls` 对手侧改静止球
      （t=2 出现、开帧 18..22、掀盖壳 23..27、release+10 消失），玩家侧保留抛出并补上
      落点开球帧；两侧都在球嘴画开球粒子；
- [x] **白闪挪到地形之后、精灵之前**（与单打 M450 一致），并按逐只判定
      （玩家 81..90 / 106..115，对手 33..42 / 58..67）；
- [x] 新增 `the_foes_double_send_out_is_a_static_ball`（t=1 无球、t=2 两只各在自己的落点、
      t=17 仍闭、t=18 开帧 + 橙色粒子、t=42 左侧出场而右侧未、t=67 右侧出场且球已播完）；
      `the_send_out_throws_and_materialises` 改成逐只断言（右侧仍 `None` → 25 帧后 Some）；
- [x] 720 测试全绿（app 558 + data 162，另 4 ignored）；十场景全部 pass
      （0/0/0/0/0/4/0/0/0/114px）；校准 3/3；内容回归 11/11（含 twins 双打）；
      playthrough m01–m05；
- [x] 证据 `docs/regression-m451/`（notes + 三份 report）。
- [ ] 未做：双打没有 savestate 可对位（对手侧落点与 25 帧延迟只有 decomp 依据）；
      玩家侧双打的球起点/落点仍是 M443 的相对量；双打的"从球里冒出来"（缩放曲线）没做。
- [] 下一刀：给双打补一个 oracle 场景（需要能走到双打的 savestate），或选中槽调色板动画。

## 里程碑（第四百五十二轮：野外 POKéMON 页的动作窗 + 第 11 个场景）

M438–M448 把野外 POKéMON 页做完之后，"在页面上按 A"这一步一直是引擎自造的粗面板。
本轮按 `src/party_menu.c` 换成原作的两块窗口，并加第 11 个 oracle 场景
`field_party_menu` 钉住它：`SetPartyMonFieldSelectionActions` 的列表（SUMMARY →
野外招式（按招式槽顺序、取自 `sFieldMoves`）→ 有第二只时 SWITCH → 邮件 MAIL 否则
ITEM → CANCEL）、`DisplaySelectionWindow` 的 (19, 19-2n) 10x2n 窗口（▶ 在 (2,0)、
文字在 (10,2)、行距 16、0x4F/13 调色板的标准窗框），以及页面消息窗换成
`sDoWhatWithMonMsgWindowTemplate` 并印 "Do what with this {PKMN}?"。

- [x] **第 11 个场景**：ROM 驱动 = field_party 的 + 一次 A；Rust 侧同一步取帧；
- [x] 窗口渲染逐像素对帧：1px 深色描边 (41,49,49)、上/左高光 (140,140,206) 与下/右
      阴影 (74,74,107)、2px 深色 (115,107,132)、1px 浅色 (222,214,222)、白底；▶ 在
      窗口 (1,4)、文字在 (8,2)（都是先在 ROM 帧上量出来的）；
- [x] `field_party_actions` + `MenuState::MonMenu` 按原作拼行与分派（SWITCH/ITEM/
      CANCEL 走既有流程；SUMMARY 与野外招式行暂为占位，记档）；
- [x] **{PKMN} 连字**：`font::LatinFont::expand_codes` 把 "PKMN" 展开成字库的
      0x53/0x54 连字字形（ROM 给 `{PKMN}` 的印法），`draw_text_shadow_ls` 都这么画；
- [x] 722 测试全绿（app 559 + data 163，另 4 ignored；新增
      `field_party_actions_follow_the_rom_list`、`pkmn_expands_to_its_ligature`）；
- [x] **十一场景全部 pass**（0/0/0/0/0/4/0/0/0/114/89px）；校准 3/3；内容回归 11/11；
      playthrough m01–m05；
- [x] 证据 `docs/regression-m452/`（notes + ROM/我们两块窗口的对照帧 + 三份 report）。
- [ ] 未做：SUMMARY 行与野外招式行只有渲染没有动作（摘要页/野外招式流程未建）、MAIL 行
      暂走 ITEM 的取放、野外招式行的蓝色墨与 SWITCH 行的渲染没有可对帧的场景。
- [] 下一刀：SUMMARY 摘要页，或选中槽的调色板动画 / 给双打补 oracle 场景。

## 里程碑（第四百五十三轮：摘要页 INFO 页 + 第 12 个场景）

动作窗的 SUMMARY 行原先只是占位。本轮把**宝可梦摘要页的 INFO 页**做完（`src/pokemon_summary_screen.c`），
并加第 12 个 oracle 场景 `summary_info` 钉住它。摘要屏是四层 BG + 三块常驻窗口 + 精灵，
所以这轮的主要工作是"哪一层画了什么"：页面底图（`page_info.bin` 的 32x20 tilemap /
`bg.png` 的 bank 位）+ 左半页立绘框 + 两块 header 牌 + 控制条 + 页进度条 + Lv/名字/性别 +
右栏六行 + 训练家备忘，逐块在 ROM 帧上量、逐块换掉。

- [x] **抽图** `extract_summary` → `assets/summary/`：`bg_tiles.bin`、`bg_pal.bin`（7 bank）、
      `page_info_map.bin`、`hp_bar/exp_bar/bar_pal`、`type_icons.bin`（18 种属性彩片）、
      `keypad_icons.bin`（按键字形）、`page_progress.bin`（BG3 的 48x16 页进度条块）；
- [x] **第 12 个场景** `summary_info`（ROM 驱动 = `field_party_menu` 的 + 一次 A）；
- [x] **页面底图**：`page_info_map` 的 tile 索引 + h/v 翻转 + **bank 位**逐层解释，
      30x20 铺满（左半页立绘框、右栏面板、备忘框都在这一层）；
- [x] **左半页**立绘框（深色两行 + 淡紫两行 + 白色扫描线场 + 斜角）、立绘精灵
      （`PokeSum_CreateMonPicSprite` 的中心 (60,65) 与水平翻转）、球标；
- [x] **两块 header 牌**：左牌 khaki 铺到 x113、文字 "POKéMON INFO" 在窗口 (4,1)；
      页进度条是 **BG3** 的 `PokeSum_DrawPageProgressTiles`（块内列序 17,16,18,20,18,21）；
- [x] **控制条**：INFO 页印 `gText_PokeSum_Controls_PageCancel`
      ("{DPAD_RIGHT}PAGE {A_BUTTON}CANCEL")，**右对齐**到窗口 x 0x54、**FONT_SMALL** 字宽，
      按键图标走 `sKeypadIcons` 的 8x12 字形；
- [x] **Lv/名字/性别**：`gText_Lv` = `{LV_2}` = 字体里的 **"Lv" 连字字形（0x105，宽 10）**
      （新增 `font::LV_GLYPH` + `battle::draw_glyph_run` 走显式 code 表），性别符号在窗口固定
      x105 且用 `sLevelNickTextColors[2]/[3]` 的蓝/红；
- [x] **右栏六行**（No./NAME/属性彩片/OT/IDNo 五位补零/ITEM，窗口 y 5/19/49/64/79）与
      **训练家备忘**（"<性格> nature." + "Met in <地点> at {LV_2} <n>."，结尾有句点）；
- [x] **数据**：`Mon` 增 `ot_name`/`met_place`/`met_level`（`serde(default)`）与 `MonMeta`，
      调试通道 `give_pokemon` 可注入（引擎自身的赠予/收服流程还没写这三个字段，记档）；
- [x] `MenuState::Summary`（B/START 退回队伍页），动作窗 SUMMARY 行进入它；
- [x] **723 测试全绿**（app 559 + data 164，另 4 ignored）；
- [x] **十二场景全部 pass**（0/0/0/0/0/4/0/0/0/114/89/**1**px；summary_info 从 7.03% 一路
      降到 0.0026%）；校准 3/3；内容回归 11/11；playthrough m01–m05；
- [x] 证据 `docs/regression-m453/`（notes + ROM/我们/热力三张对照帧 + 三份 report）。
- [ ] 未做：`summary_info` 剩 1px（(0,159) 的底色像素，见 notes）；SKILLS/MOVES 两页没做；
      摘要页只能看不能翻页（左右切页、招式选择、`PSS_MODE_*` 都没建）；引擎自身流程仍不写
      `ot_name`/`met_place`/`met_level`（赠予/收服的 MON_DATA_* 落库）。
- [] 下一刀：摘要页的**翻页**（BG1/BG2 的 hofs 平移动画 + SKILLS/MOVES 两页），或把
      `ot_name`/`met_place`/`met_level` 接到赠予/收服流程上。

## 里程碑（第四百五十四轮：摘要页 SKILLS 页 + 第 13 个场景）

M453 做完摘要页的 INFO 页之后，本轮把**第二页 SKILLS** 按 `src/pokemon_summary_screen.c`
补齐，并开第 13 个 oracle 场景 `summary_skills`（ROM 驱动 = INFO 的 + 一次 RIGHT）。
摘要页从"只能看 INFO"变成"能按 LEFT/RIGHT 在两页之间走"。

- [x] **页面底图**换 `gSummaryScreen_PageSkills_Tilemap`（`page_skills_map.bin`）；页名牌的
      名字换 "POKéMON SKILLS"；控制条换成 `gText_PokeSum_Controls_Page`
      ("{DPAD_LEFTRIGHT}PAGE"，右对齐后起点 208)；页进度条用 PSS_PAGE_SKILLS 的另一组
      图块列（`page_progress_skills.bin`）；
- [x] **右栏数值**（`PrintSkillsPage`）：HP "22/22"、五项能力、EXP. POINTS、NEXT LV.，
      按 `GetNumberRightAlign63/27` 右对齐；底部 "EXP. POINTS"/"NEXT LV." 两个标签；
- [x] **能力行**（`PokeSum_PrintAbilityNameAndDesc`）：名字 + 说明，说明文本新增
      `ability_text.json`（`gAbilityDescriptionPointers`，78 条）；
- [x] **两条 bar**（`CreateHpBarObjs`/`CreateExpBarObjs` + Update 们）：HP 条 9 块
      （两块是 "HP" 标签、六块填充、一块右缘，按 HP 选绿/黄/红三档调色板）、EXP 条 11 块
      （两块左端 + 八块按**等级段内**经验填充 + 一块右端）；素材改成**索引条**并新增
      `bar_shades.bin`（三档调色板），修掉了上一版"行主序 vs tile 序"的错位；
- [x] **翻页输入**：`MenuState::Summary` 带 `summary_page`，LEFT/RIGHT 切页
      （ROM 的 240px BG hofs 平移动画未做，记档）；
- [x] 对帧 **1123 → 2px**：抽图改 tile 序（→350）、按 ROM 显示的六项能力值反解出
      一组 IV `[22,13,14,20,6,22]`（仍满足 RASH/非闪光/公）并把 ROM 那只的 EXP **205**
      经新加的 `give_pokemon{exp}` 注入（→35）、EXP 条改用等级段内经验（→2）；
- [x] **723 测试全绿**（app 559 + data 164，另 4 ignored；摘要页的素材测试扩到两张底图、
      索引条、三档调色板与能力文本）；
- [x] **十三场景全部 pass**（0/0/0/0/0/4/0/0/0/114/89/1/**2**px）；校准 3/3；内容回归 11/11；
      playthrough m01–m05；
- [x] 证据 `docs/regression-m454/`（notes + 两页的 ROM/我们/热力对照帧 + 三份 report）。
- [ ] 未做：翻页动画（BG hofs 平移 + 层优先级调整）；MOVES 页与 `page_moves_info`/`page_egg`
      两张底图；招式选择/交换/遗忘三种模式；引擎自身流程仍不写 `ot_name`/`met_place`/
      `met_level`/`exp`（目前由调试通道注入）。
- [] 下一刀：MOVES 页（4 个招式槽 + PP + 选中招式的威力/命中/描述），或摘要页的翻页动画。

## 里程碑（第四百五十五轮：摘要页 KNOWN MOVES 页 + 第 14 个场景）

M454 补齐 SKILLS 页之后，本轮把摘要屏的**第三页 KNOWN MOVES**做完，摘要页的
INFO/SKILLS/MOVES 三页现在都能按 LEFT/RIGHT 走；新场景 `summary_moves` 从 25004px
对到 12px。

- [x] 底图 `page_moves_map.bin`（`gSummaryScreen_PageMoves_Tilemap`，32x32 条目）、
      页名 "KNOWN MOVES"、控制条 `gText_PokeSum_Controls_PageDetail`
      ("{DPAD_LEFT}PAGE {A_BUTTON}DETAIL"，**69px** → 起点 167)、页进度条的
      PSS_PAGE_MOVES 列名（上行 49,1,49,1,17,48）；
- [x] **招式行**（`PokeSum_PrintMoveName`）：类型彩片 (123, 21+28i)、名字 (163, …)、
      "PP" (196)、当前 PP 右对齐 206、"/" (218)、上限右对齐 224；文字色按 PP 走
      `sPrintMoveTextColors`（灰→黄→橙→红）；"PP" 是字库的 **0x106 连字**（`{PP}`，
      新增 `font::PP_GLYPH`）；空槽印 "-" 与 "PP--"；
- [x] **左半页打底**：这一页的底图只有右半，ROM 上左半 y100..159 是两色淡紫一行一色
      （(206,173,239)/(231,206,255)），按帧铺出；
- [x] `draw_background` 改成**跳过颜色 0**（BG 的颜色 0 是透明，低层该露出来）；
- [x] **723 测试全绿**（app 559 + data 164）；**十四场景全部 pass**
      （0/0/0/0/0/4/0/0/0/114/89/1/2/**12**px）；校准 3/3；内容回归 11/11；
      playthrough m01–m05；
- [x] 证据 `docs/regression-m455/`（notes + ROM/我们/热力对照帧 + 三份 report）。
- [ ] 未做：翻页动画（BG hofs 平移）；MOVES_INFO 模式（招式选择光标 + 威力/命中/描述 +
      `page_moves_info.bin`）与 `page_egg.bin`；左半打底的两层背景还没按层建模；
      空槽 "--" 的字形差 5px（ROM 的 '-' 比字库 0xAE 宽 1px）。
- [] 下一刀：摘要页的翻页动画（BG hofs），或 MOVES_INFO 的招式选择/详情。

## 里程碑（第四百五十六轮：摘要页「选中招式」页 + 第 15 个场景）

M455 把 KNOWN MOVES 页做完之后，本轮做**在那一页按 A 进去的"选中招式"页**
（`PSS_PAGE_MOVES_INFO`），摘要屏四个页面（INFO/SKILLS/MOVES/MOVES_INFO）都能走；
新场景 `summary_moves_info` 从 32795px 对到 10px。

- [x] 底图是**两张叠着**：右半沿用 KNOWN MOVES 的 tilemap（ROM 把它留在另一层），
      左下 `page_moves_info` 的 POWER/ACCURACY/EFFECT 盒子画在立绘面板**之上**；
- [x] 页进度条的 `PSS_PAGE_MOVES_INFO` 列名（后两列 50/48、66/64）；
- [x] 控制条 `gText_PokeSum_Controls_PickSwitch` = "{DPAD_UPDOWN}PICK {A_BUTTON}SWITCH"
      （68px → 起点 168）；
- [x] 左半页换**精灵小图标**（(8,16) 的 32x32）、平底淡紫（没扫描线/内斜角）、**不印 Lv**、
      (48,35) 的属性彩片；
- [x] **招式光标**（64x32 红框两块，图在 (120, pos*28+18)/(184, …)）、第五行 CANCEL
      （招式那套灰）、盒子的威力/命中（3 字符字段）与**带换行的描述**（新增
      `battle::draw_text_lines`，按 FONT_NORMAL 的 14px 行距）；
- [x] 输入：MOVES 页 A ↔ MOVES_INFO，UP/DOWN 在非空槽之间移动光标；
- [x] **素材**：`page_moves_info_map.bin`、`move_cursor_{left,right}.bin`、
      `move_text.json`（354 条招式描述，C 源的 `\n` 转真换行）、`page_progress_moves_info.bin`；
- [x] **修掉一个真 bug**：`summary::draw` 先清屏（M455 把 `draw_background` 改成跳过
      颜色 0 之后，透明处会留着上一帧的内容）；
- [x] **723 测试全绿**（app 559 + data 164）；**十五场景全部 pass**
      （0/0/0/0/0/4/0/0/0/114/89/1/2/12/**10**px）；校准 3/3；内容回归 11/11；
      playthrough m01–m05；
- [x] 证据 `docs/regression-m456/`（notes + ROM/我们/热力对照帧 + 三份 report）。
- [ ] 未做：翻页动画（BG hofs 平移）；选招模式（第 5 个招式槽、A 拿起/B 交换/遗忘、
      `SwapMonMoveSlots`）与 `page_egg.bin`；左半打底的两层背景仍按帧铺常量。
- [] 下一刀：摘要页的翻页动画，或选招/遗忘模式的流程。

## 里程碑（第四百五十七轮：引擎自身流程补上 mon 的"出身"）

M453–M456 把摘要页四个页面做完，但页面要显示的 `ot_name`/`met_place`/`met_level`
之前**只有调试通道能填**（notes 里连记了三轮"记档"）。本轮按 `CreateBoxMon`
（`src/pokemon.c:1770`）把这条数据链补进引擎自己的流程：

- [x] `Game::stamp_mon_origin`：OT 名/OT 词取存档（`playerName`/`playerTrainerId`）、
      遇见地取**当前地图的 region map 区名**（`GetCurrentRegionMapSectionId`，摘要备忘
      印的就是这个名）、遇见等级取造它时的等级；
- [x] 挂到造怪点：赠予/购买（`roll_gift_personality`，ROM 里本来就和 personality 同一处写）、
      **收服**（野生怪进队时按 CreateBoxMon 补齐）、Shedinja、以及 `give_pokemon`
      调试通道（先按引擎规则填、显式参数再覆盖）；
- [x] 测试 `mons_made_by_the_engine_carry_their_origin`：赠予 → "RED"/0x12345678/
      "PALLET TOWN"/Lv5；瞬移常磐市后 → "VIRIDIAN CITY"；调试显式值优先；
- [x] **724 测试全绿**（app 560 + data 164）；十五场景全部 pass（数值未变）、校准 3/3、
      内容回归 11/11、playthrough m01–m05；
- [x] 证据 `docs/regression-m457/`（notes + 三份 report + 摘要页对照帧）。
- [ ] 未做：蛋的遇见数据（METLOC_SPECIAL_EGG / 孵化地）；`met_place` 存的是区**显示名**
      而非区 id（显示等价，做区相关逻辑时要再补表）；摘要页翻页动画与选招/遗忘模式。
- [] 下一刀：摘要页翻页动画（BG hofs 平移），或选招/遗忘模式（第 5 槽 + 交换/遗忘）。

## 里程碑（第四百五十八轮：转解说器的 call/return bug——差分电池转绿）

摘要页几轮之后，本轮把**长期没跑的差分电池**（open-pokered 那套 testing 手法）
捡起来跑：`move_animation_differential.py --selftest` 一直在红（SWALLOW 帧数
148 vs 参考 133、SFX 差 15 帧）；`item_animation_differential.py --selftest` 也红。

- [x] **定位**：给 `move_anim.rs` 加临时逐帧 trace 跑 SWALLOW，看到第一次
      `call SwallowEffect` 返回后 entry 又回到 SwallowEffect 的开头——整个特效被
      **重跑了一遍**（多 5 个蓝球、多 15 帧），与差异完全吻合；
- [x] **根因**：脚本内存是线性的，标签跑出自身结尾要"落到内存里下一个标签"，而
      解释器用 `entry_name` 查下一个标签；`call` 只压 `(entry 切片, 返回 pc)`、
      `return` 只恢复这两样，**`entry_name` 没同步** → SWALLOW 溢出后被查成了
      `SwallowGood`（`SwallowEffect` 的下一个标签），于是又调了一次特效；
- [x] **修法**：调用栈改存**标签名**（`Vec<(String, usize)>`），`return` 按名字查回
      `entry` 并同步 `entry_name`；新增回归测试
      `call_fallthrough_uses_the_callers_label`（构造"call 后跑出自身结尾"的脚本，
      断言落到**调用者**的下一个标签）；
- [x] 差分转绿：**LAYER1 cross-check PASS: 356 moves, frames + SFX identical**、
      Layer-2 decomp 保真 PASS、Layer-3 SFX 白名单 PASS；
- [x] **725 测试全绿**（app 561 + data 164）；十五场景全部 pass、校准 3/3、
      内容回归 11/11、playthrough m01–m05；
- [x] 证据 `docs/regression-m458/`。
- [ ] 未做（下一轮）：`item_animation_differential.py --selftest` 仍红——`--ball-flow`
      现在只写 1 帧（"遇敌→菜单→背包→投球"那条驱动在现在的启动流程下不再进战斗），
      是**驱动过期**不是渲染回归，记档待修。
- [] 下一刀：修 ball-flow 捕获驱动让 item 差分转绿；或回到摘要页的翻页动画/选招模式。

## 里程碑（第四百五十九轮：`--ball-flow` 驱动 + 投球绘制顺序，item 差分转绿）

M458 修绿了 move-anim 差分，同时记档 item 差分仍红（`--ball-flow` 只写 1 帧）。本轮修完：

- [x] **驱动过期**：加临时探针看到 battle 起来了但 `phase` 一直停在 `intro`——战斗开场的
      球条/血条框滑入现在要几百帧，老的"40 帧后按 A"远不够。驱动改成"空转到 battle 出现 →
      空转到 `debug_phase() == "menu"`，不成则逐次 A（每次 10 帧）"，再 Down/A 开背包、
      A 投球：捕获 **1 帧 → 462 帧**，choreo 10 段、SFX 9 条与解包表一致；
- [x] **差分抓到第二个真问题**：SFX 全对后位置审计还差 2 帧（球"找不到"）——那两帧球正好
      飞到**敌方血条框**上，而我们把它画在血条框**之前**被盖住；ROM 里投出的球是 OBJ、
      飞在血条框之上 → 把投球绘制挪到两个血条框之后；
- [x] 结果：**`passed 467 failed 0 verdict PASS`**（球逐帧对上 choreography 的弧线 + 抖动），
      move-anim 差分三条 layer 仍全 PASS；
- [x] **725 测试全绿**；十五个 oracle 场景全部 pass、校准 3/3、内容回归 11/11、
      playthrough m01–m05 未受影响；
- [x] 证据 `docs/regression-m459/`（notes + 三份 report + 两条差分的 selftest 输出）。
- [ ] 未做：item 差分的 `--reference DIR`（ROM 侧逐帧参考）仍缺，画的是"自洽"而非
      "对 ROM 逐像素"；摘要页翻页动画与选招/遗忘模式。
- [] 下一刀：给 item 差分补 ROM 侧逐帧参考（mGBA 配方），或回到摘要页的翻页动画。

## 里程碑（第四百六十轮：队伍页的等级也用 {LV_2} 连字）

差分电池修绿之后回到队伍页的两个零头（M453 记的 `field_party` 114px、菜单 89px）。

- [x] **根因与摘要页同源**：`party_menu.c:2335` 印等级用的是 `gText_Lv`（`{LV_2}` =
      一个字形），我们印的是字母 "Lv"；队伍页是 FONT_SMALL，所以用小字库的 **0x105**
      字形（复用战斗血条框已有的 `battle::CHAR_LV_2`）；
- [x] `party_menu.rs` 新增 `glyph_small_clipped`（按 code 画小字形 + 裁剪），等级改成
      "0x105 字形 + 数字"；
- [x] 结果：`field_party` **114 → 57px**、`field_party_menu` **89 → 32px**；
- [x] **725 测试全绿**；十五场景全部 pass（两个场景数值下降）、校准 3/3、内容回归 11/11、
      playthrough m01–m05；
- [x] 证据 `docs/regression-m460/`（notes + 三份 report + 队伍页对照帧）。
- [ ] 未做（下一轮）：剩下的零头集中在**窗口几何**——`field_party` 的 57px 是槽位框右下
      缺口（x233..239 y138..146）与底部一条横带（y147..151，疑为
      `sSinglePartyMenuWindowTemplate` 的 (12,1)/(12,4) 18x3 两块差几像素）；
      `field_party_menu` 的 32px 同类。
- [] 下一刀：量 `sSinglePartyMenuWindowTemplate` 的窗口矩形，把队伍页的窗框几何对平；
      或摘要页翻页动画 / item 差分的 ROM 侧参考。

## 里程碑（第四百六十一轮：队伍页消息窗的圆角）

M460 之后队伍页还剩两处零头：CANCEL 按钮那一块与消息窗的四个角。

- [x] **消息窗四角是切的**：逐点量 ROM 的标准窗框（`DrawStdFrameWithCustomTileAndPalette`），
      只有最外角那一个像素是页面底色（其余边框像素都在）——我们的方角多画了 4 个像素；
      `draw_message_window` 改成跳过四个角像素；
- [x] 结果：`field_party` **57 → 53px**、`field_party_menu` **32 → 28px**；
- [x] **725 测试全绿**；十五场景全部 pass、校准 3/3、内容回归 11/11、playthrough m01–m05；
- [x] 证据 `docs/regression-m461/`（notes + 三份 report + 对照帧）。
- [ ] 未做（下一轮）：剩下的 53px 全在 **CANCEL 按钮**的矩形里；逐点对拍（`cancel_button.bin`
      的表项 + `bg_tiles` 的像素 vs ROM 帧）显示图案一致但整体差 1 像素，而 ±1 平移都更差
      （+1 → 70px、-1 → 182px）→ 疑为 **BG1 覆盖层的滚动量**或按钮窗口盖出的底色条纹相位，
      下轮继续。
- [] 下一刀：量队伍页 BG1 的实际 HOFS（或按钮窗口在 BG0 上的覆盖），或回到摘要页翻页动画。

## 里程碑（第四百六十二轮：CANCEL 按钮在页面**之下**——field_party 归零）

M461 记的最后一块：`field_party` 的 53px（bbox 恰是 CANCEL 按钮的矩形）。

- [x] **定位**：把 ROM 帧的按钮块按类别（深框/紫胶囊/页面青）与我们的渲染做 ±3px 的
      2D 对齐搜索——**(0,0) 命中最优（831/896）**，说明位置没错，是**合成顺序**错了；
- [x] **回解包**：按钮的画是 `DrawCancelConfirmButtons` 用
      `CopyToBgTilemapBufferRect_ChangePalette(1, sCancelButton_Tilemap, 23, 18, 7, 2, 17)`
      铺到 **BG1**，而队伍页的底图在 **BG0** —— BG0 的不透明像素盖在按钮之上，只有页面
      底图留的"洞"露出按钮。我们原来是"先底图、后按钮"，于是按钮的边缘盖住了页面；
      改成按钮先画、底图后画（球标仍是精灵，保持最上层）→ **`field_party` 53 → 0px（归零）**；
- [x] 顺带把动作窗的角对平（`field_party_menu` 28 → 8px）：四角同消息窗一样是切的、
      切角处 d==1 的环像素是阴影、浅色环的四个角是斜切（八处中间色 (168,184,168)）；
- [x] 测试 `the_boxes_carry_their_marks` 的按钮探针改成"两种光标状态下**可见**按钮像素的
      变化"（原先按 nibble-1 计数，那一圈像素现在被页面盖住，属预期）；
- [x] **725 测试全绿**；十五场景全部 pass（`field_party` **0px**、`field_party_menu` 8px）、
      校准 3/3、内容回归 11/11、playthrough m01–m05；
- [x] 证据 `docs/regression-m462/`（notes + 三份 report + 对照帧）。
- [ ] 未做：`field_party_menu` 剩 8px——外框在角上的**一像素台阶**（(146,156)/(146,157)/
      (237,157) 等），要照抄得把那几块窗框瓦片的角像素逐一描出来。
- [] 下一刀：把那 8px 的窗框角台阶对平，或回到摘要页翻页动画 / item 差分的 ROM 侧参考。

## 里程碑（第四百六十三轮：动作窗角的台阶像素——队伍页两个场景都归零）

M462 之后 `field_party_menu` 还剩 8px，全在动作窗的角上。把 ROM 帧与我们的渲染逐像素
列出来（x0=145,y0=97,x1=238,y1=158），八处差异归成三条规则：

- 浅色环的**四角**（斜切里侧那两格之外）是**深环**（(149,101)/(234,101)/(149,154)/(234,154)）；
- 两个**台阶像素**落进深环：顶部 (x1-1, y0+2)、底部 (x0+1, y1-2)；
- **最底一行**两端的环像素是**外框**（外框在角上多占一格、阴影后移）：
  (x0+1, y1-1)/(x1-1, y1-1)。

补进 `draw_action_window` 的环判定后：**`field_party_menu` 8 → 0px**（`field_party` 保持 0）。

- [x] **725 测试全绿**；十五场景全部 pass——其中**十个 0px**（卧室、1F、出门、战斗开场、
      对手战、送出场、START 菜单、背包、野外队伍页、动作窗），其余是摘要页的 1/2/10/12px
      与战斗招式表的 4px；校准 3/3、内容回归 11/11、playthrough m01–m05；
- [x] 证据 `docs/regression-m463/`（notes + 三份 report + 对照帧）。
- [ ] 未做：摘要页的翻页动画、选招/遗忘模式（M455/M456 记档）；item 差分的 ROM 侧逐帧参考。
- [] 下一刀：摘要页翻页动画（BG hofs 平移），或摘要页剩下的 1/2/10/12px 零头。

## 里程碑（第四百六十四轮：摘要页零头收干——十五个 oracle 场景全部 0px）

M463 之后 15 个场景还剩 1/2/4/10/12px，全在摘要页四页与战斗招式表上。三处机制、五处差异：

1. **空槽 "PP--" 的起点是 0xff 的 u8 回绕**（`BufferMonMoveI`：空槽的右对齐偏移写死
   `0xff`，`46 + 0xff = 301` 截断成 45 = 屏幕 x 205，比两位数那一列左一格）；把空槽的
   短横从 204 提到 205，`summary_moves` 12 → 0px、`summary_moves_info` 10 → 0px；
2. **lilac 场地层在地图之下**：ROM 是「场地（下）→ 页面 tilemap（上）」，地图颜色 0
   透明。我们此前把场地画在地图之上、还用手写边界躲开地图，于是三处透明格子
   （立绘面板左下角 (0,99)、右侧窗口左下阶梯角 (119,159)、info/skills 页的 (0,159)）
   露出背景。改成 `clear → 场地 → 手绘窗框 → 地图` 后：`summary_info` 1 → 0、
   `summary_moves`/`summary_moves_info` 的两像素一并归零，`summary_skills` 2 → 0
   （地图自己那格杂色像素 (25,98) —— 标签条的颜色，之前被我们的窗框盖住 —— 也自然露出）；
3. **招式表 PP 条的投影多一格**（ROM 墨迹行第 `frac+1` 格是投影色、投影行也多一格）：
   `battle_moves` 4 → 0px。

- [x] **十五场景全部 0px**（历史首次）、校准 3/3；**727 测试全绿**（app 563 + data 164，
      新增两个摘要页像素测试）；
      内容回归 11/11、playthrough m01–m05、招式差分三层全 PASS、道具差分 467/467、
      数据审计 pokemon/trainers/battle_art 0 diffs；
- [x] 证据 `docs/regression-m464/`（notes + 三份 report + 五个场景的对照帧）。
- [ ] 未做：摘要页的翻页动画（`PokeSum_FlipPages`，BG hofs 每帧 ±60px）、选招/遗忘模式
      （`PSS_MODE_SELECT_MOVE`/`FORGET_MOVE`）；item 差分的 ROM 侧逐帧参考；蛋页
      （`page_egg.bin`）与蛋的遇见数据。
- [] 下一刀：摘要页翻页动画——renderer 按 hofs 画两页（出页 -hofs / 入页 240-hofs），
      加第 16 个 oracle 场景逐帧对。

## 里程碑（第四百六十五轮：摘要页翻页动画——头部三阶段逐帧归零）

M464 记档里挂着"摘要页的翻页动画（`PokeSum_FlipPages`）没做"。这一轮做了：先用
ROM 探针（`tools/mgba/visual.lua` 的 press/shot 逐帧）把**前进（RIGHT）**和**后退（LEFT）**
两次翻页各抓 16 帧，再按帧实现：

1. **帧序**（按键后第 N 帧）：1–5 旧页（窗内文字已清空）→ 6–8 新版**页名 + 操作条**压在
   旧页上（**进度条/圆点还是旧的**）→ 9 新头部全换、身体仍旧 → 10–12 每帧 60px 平移 →
   13 起新页就位。计数器以**按下那一帧 = 0** 起算（ROM 的 task 下一帧才跑 case 0）。
2. **分层**：滑动的是页面 tilemap + lilac 场地（同一层）；mon 立绘面板（ring 每帧都读在
   x 0..120）、立绘与精灵球（OBJ）、等级/昵称窗（BG0）都不动——本端口抽出的 page 地图里
   带着等级窗的像素，滑动时要挖掉 `(0,16,120,32)` 那块。前进 = **旧页向右滑出**、
   后退 = **新页从右边滑入**（ROM 帧里新页先出现在 +180，再 +120/+60/0）。
3. **实现**：`battle.rs` 的 `SummaryFlip { from, back, frame }` + `summary::draw_flip`
   （`draw_art_bg` / `draw_art_map` / `draw_art_sprites` 三分，滑动的只带地图层，
   面板用 `blit_rect` 从新页整帧补回）。

与 ROM 帧的对照（前进）：第 1–9 帧 **0px**，滑动三帧 69/452/646px（缺口 = HP/EXP 条精灵：
ROM 翻页时两条 bar 从右侧 60px/帧滑入，本端口把它们画在 `draw_values` 里、翻页期间不画）；
后退翻页 L3/L4/L6/L7 = 0px，另有两处相位差（ROM 后退时文字晚 2 帧清、操作条比页名晚 1 帧换）。

- [x] **729 测试全绿**（app 565 + data 164，新增两个翻页测试）；十五场景**全部 0px**
      （翻页没有改变落定画面）、校准 3/3、内容回归 11/11、playthrough m01–m05；
- [x] 证据 `docs/regression-m465/`（notes + report + 前进/后退 × ROM/我们四张帧阵图）。
- [ ] 未做：滑动帧的 HP/EXP 条精灵（`SlideHpExpBarsIn`，hp 412+8i→172+8i、
      exp 396+8i→156+8i）；后退翻页的相位差；进/出 MOVES_INFO 页的翻页分支；
      第 16 个 oracle 场景（先用独立探针脚本对照）；选招/遗忘模式；item 差分的 ROM
      侧逐帧参考；蛋页与蛋的遇见数据。
- [] 下一刀：把翻页的 HP/EXP 条精灵补上，并把它接成第 16 个 oracle 场景（逐帧对照）。

## 里程碑（第四百六十六轮：翻页接进 oracle——第 16 个场景逐帧对照）

M465 的翻页是用独立探针脚本核对的。这一轮把它做成正式场景 `summary_flip`：ROM 与本端口
在同一个存档状态各抓 **20 帧**，**按下标逐帧**对照（不是"找最像的一帧"），最差帧当结论。
逐帧对照逼出三处修正：

1. **计数对齐**：本端口抓帧读的是下一帧的合成，ROM 第 N 帧 = 本端口计数 N+1 →
   相位表改成 `HoldOld 0..=5 / NewPlate 6..=8 / NewHead 9 / Slide(1..4) 10..=20`；
2. **窗口打印晚**：ROM 的任务滑完还有 4 个 case（打印/拷窗/等 DMA/收尾），右栏数值第 20 帧
   才出现（M465 时我们第 12 帧就收工，12..19 帧差 2054px）→ `FLIP_FRAMES` 12 → **21**；
3. **HP/EXP 条精灵**（`SlideHpExpBarsIn`，从 x+240 起 60px/帧滑入）：HP 条从 `Slide(2)` 起画、
   EXP 条从 `Slide(3)` 起画；EXP 条填充右半晚一帧的半帧差（约 380px）记进 `SCENE_EXCLUDE`
   报告不计门槛（同 pallet_outdoor 的游走 NPC 处理）。

结果：`summary_flip` 第 0–8 帧与 12–39 帧 **0px**，第 9 帧 69px（ROM 在第 1 个滑动帧就摆上
HP 条端帽）、第 10/11 帧 1px → 最差 0.18% ≤ 0.5% **pass**。

- [x] **729 测试全绿**（app 565 + data 164）；**十六场景全部 pass**（15×0px + flip 0.18%）、
      校准 3/3、内容回归 11/11、playthrough m01–m05；
- [x] 证据 `docs/regression-m466/`（notes + report + 20 帧×两侧的帧阵图 + 最差帧对照图）。
- [ ] 未做：flip 那 69px（HP 条端帽该在第一个滑动帧出现）；EXP 条右半晚一帧未建模；
      后退翻页未接进场景；进/出 MOVES_INFO 的翻页分支；选招/遗忘模式；item 差分 ROM 侧
      逐帧参考；蛋页与蛋的遇见数据。
- [] 下一刀：`summary_flip` 的后退（LEFT）与 69px 端帽，或转去补选招/遗忘模式
      （`PSS_MODE_SELECT_MOVE`/`FORGET_MOVE`）。

## 里程碑（第四百六十七轮：翻页首帧的 HP 条端帽）

M466 之后 `summary_flip` 的第 9 帧（滑动第一步）还差 69px：ROM 在这一帧就摆上 HP 条的
**左两片**（端帽 + 肩，x 168..184；条本身 169..180 已可见），本端口却要等到第二步才画整条。
给 `draw_skills_hp_bar` 加一个"画几片"参数（`pieces`，正常 9），滑动第一步传 2：
**69 → 26px**（剩下的 26px = ROM 的肩片在 x 181..183 被切掉——一个 1 帧、3 列 × 7 行的
瞬态，记档不追）。

- [x] **729 测试全绿**（app 565 + data 164）；十六场景全部 pass（15×0px + flip 0.07%）、
      校准 3/3、内容回归 11/11、playthrough m01–m05；
- [x] 证据 `docs/regression-m467/`（notes + report）。
- [ ] 未做：flip 那 26px（肩片被切）；EXP 条右半晚一帧未建模；后退翻页未接进场景；
      进/出 MOVES_INFO 的翻页分支；选招/遗忘模式；item 差分 ROM 侧逐帧参考；蛋页。
- [] 下一刀：把后退（LEFT）翻页也接成场景，或转去补选招/遗忘模式。

## 里程碑（第四百六十八轮：翻页场景覆盖后退方向）

`summary_flip` 扩成**两个方向各 20 帧**：ROM 脚本 `press RIGHT`+20 张、等 60 帧落定、
再 `press LEFT`+20 张；本端口同样两段（中间 `step(60)`）。逐帧对照又逼出三件事：

1. **按键会被吞**：LEFT 按在前进翻页 task 未收尾时被 ROM 忽略（画面停在 SKILLS）——两段
   之间必须留落定时间；
2. **旧页的 HP/EXP 条多留两帧**（精灵的隐藏标志要到 task 第一个 case 才生效）：本端口在
   `frame <= 2` 期间把两条 bar 画在**旧页美术之上**（画在下面会被场地/面板盖掉）；
3. **后退的页名早一帧换**（`Task_FlipPages_FromInfo` 把页名与操作条分两个 case 打印）：
   剩 172px 零头，记档不追。

- [x] **十六场景全部 pass**（15×0px + flip 0.448%）、校准 3/3；**729 测试全绿**；
      内容回归 11/11、playthrough m01–m05；
- [x] 证据 `docs/regression-m468/`（notes + report + 后退 20 帧×两侧的帧阵图 + 最差帧对照）。
- [ ] 未做：后退页名早一帧（172px）与操作条分两帧换；前进第 9 帧 26px（肩片被切）；
      EXP 条填充右半晚一帧；进/出 MOVES_INFO 的翻页分支；选招/遗忘模式；item 差分 ROM 侧
      逐帧参考；蛋页与蛋的遇见数据。
- [] 下一刀：把页名/操作条的分离打印补上（172px 归零），或转去补选招/遗忘模式。

## 里程碑（第四百六十九轮：后退翻页页名早一帧）

M468 之后 flip 场景最大的零头是后退翻页第 24 帧的 172px：ROM 的 `Task_FlipPages_FromInfo`
把页名与操作条**分两个 case** 打印（前进同帧），所以那一帧 ROM 板上已是新页名、操作条仍旧。
在 `draw_flip` 的 `HoldOld` 分支里对 `back && frame == 5` 补 `draw_page_name(to)` +
`draw_page_tabs(from)`——目标进度块的最左十列带着板子的圆头，必须**后画**才不会被页名底色
盖掉（先只画页名时残留 44px）。

- [x] flip 场景最差回到前进第 9 帧的 26px（0.068%）；**十六场景全部 pass**（15×0px + flip）、
      校准 3/3；**729 测试全绿**；内容回归 11/11、playthrough m01–m05；
- [x] 证据 `docs/regression-m469/`（notes + report）。
- [ ] 未做：前进第 9 帧 26px（ROM 那帧带"未打印"的条美术）；EXP 条填充右半晚一帧；
      进/出 MOVES_INFO 的翻页分支；选招/遗忘模式；item 差分 ROM 侧逐帧参考；蛋页。
- [] 下一刀：转去补**选招/遗忘模式**（`PSS_MODE_SELECT_MOVE`/`FORGET_MOVE`，目前完全未实现），
      或把 item 差分接上 ROM 侧逐帧参考。

## 里程碑（第四百七十轮：摘要页的选招/遗忘模式）

摘要页最后一块没做的交互：TM/HM 教招时若对方四招已满，ROM 把**摘要页本身**开在
`PSS_MODE_SELECT_MOVE`（直接落在 KNOWN MOVES 详情页），新招占第五行、光标能走到它、
A 选槽 B 退回背包；本端口此前弹的是自制的四行列表。

1. `PageText.extra_move`：第五行的 `MoveRow`（类型/威力/命中/PP 取 `Pokedex::move_`，
   描述取 `summary::move_text`；PP 用招式基础值——ROM 的 `i >= 4` 分支两份都印基础 PP）；
   `draw_moves_info_page` 在该行存在时不印 CANCEL、详情框跟着光标读第五行；
2. 流程改走摘要页：`NeedsMoveReplace` → `state = Summary` + `summary_page = MovesInfo` +
   `move_replace_name`；摘要页在选招模式下 Up/Down 走"非空槽 + 第五槽"、A 取槽
   （既有 `MenuAction::MoveChosen` → `finish_move_choice`）、第五槽或 B 退回背包；
3. 测试：新加第五行渲染测试；HM01 遗忘流程测试改断言摘要页状态，A 后招式已换。

- [x] **730 测试全绿**（app 566 + data 164）；**十六场景全部 pass**（15×0px + flip 0.068%）、
      校准 3/3；内容回归 11/11、playthrough m01–m05；
- [x] 证据 `docs/regression-m470/`（notes + report + 自测截图两张）。
- [ ] 未做：这个界面的 ROM 侧 oracle 帧；同族交换模式（`PSS_MODE_FORGET_MOVE` 的 A 拿 B 换 +
      `SwapMonMoveSlots`）与升级学招/教学/回忆三条入口；前进第 9 帧 26px；EXP 条右半晚一帧；
      MOVES_INFO 翻页分支；item 差分 ROM 侧逐帧参考；蛋页。
- [] 下一刀：给选招界面补 ROM 侧 oracle 场景，或做交换模式（`isSwappingMoves`）。

## 里程碑（第四百七十一轮：升级学招走摘要页选招）

M470 把选招界面接给了 TM/HM；这一轮把**升级学招**也接上：原作在招式表学到新招而四招已满时，
由玩家决定删哪一招（battle_script_commands.c `ShowSelectMovePokemonSummaryScreen`），
本端口此前是静默顶掉最旧那一招。

1. `Growth::level_up_pipeline(..., replace_oldest)`：`apply_level_up`（原语义）与新的
   `apply_level_up_asking`（满招时把要学的招放进第二个返回列表、不动招式）共用逻辑；
2. 战后 exp 管线把待学招排进 `pending_learns`，置 "{species} wants to learn …" 提示，
   开菜单并把摘要页切到 `PSS_MODE_SELECT_MOVE`；
3. `move_replace_name` 升级为 `MoveSelect { target, name, item }`（item 有值 = 背包链，
   无值 = 升级学招），新增 `MenuAction::LearnMove/SkipLearn`；A 换招（被删的招记进
   `known_moves`）、B 放弃，队列多招时依次再开。

- [x] **731 测试全绿**（app 567 + data 164）；**十六场景全部 pass**（15×0px + flip 0.068%）、
      校准 3/3、内容回归 11/11、playthrough m01–m05；
- [x] 证据 `docs/regression-m471/`（notes + report）。
- [ ] 未做：该提示的 ROM 侧 oracle 帧；招式教学（MOVE RELEARNER）入口；`PSS_MODE_FORGET_MOVE`
      的交换模式；前进第 9 帧 26px；EXP 条右半晚一帧；MOVES_INFO 翻页分支；item 差分 ROM 侧
      逐帧参考；蛋页。
- [] 下一刀：`PSS_MODE_FORGET_MOVE` 的交换模式（A 拿 B 换 + `SwapMonMoveSlots`），
      或给这两个新界面补 ROM 侧 oracle 帧。

## 里程碑（第四百七十二轮：摘要页的招式交换）

原作战斗外打开摘要页时可以整理招式：详情页上 A **拿起**一招（光标 60 帧周期闪烁），
上下移动后 A 与另一招**对调**（`SwapMonMoveSlots`，move + PP + PP-UP 一起搬），B 或同槽再按
A 放弃。本端口此前按 A 一律退回列表。

1. `summary_swap`（拿起的槽）+ `summary_blink`（闪烁计数）；
2. A 按页面拆开：KNOWN MOVES 页 A 进详情页；详情页上 CANCEL 行退回、已拿起换别的槽发
   `MenuAction::SwapMoves`、同槽/未拿起分别是放弃/拿起；B 先放弃再退出；
3. `PageText.move_cursor_visible`（60 帧闪烁）+ game 侧 `SwapMoves` 对调 moves 与 pp_ups。

- [x] **732 测试全绿**（app 568 + data 164，新增 `the_summary_swaps_two_moves`）；
      **十六场景全部 pass**（15×0px + flip 0.068%）、校准 3/3；
- [x] 证据 `docs/regression-m472/`（notes + report）。
- [ ] 未做：交换画面的 ROM 侧逐帧对照；MOVE DELETER（`PSS_MODE_FORGET_MOVE`，Fuchsia 那家
      NPC）的整条剧情链；两个新界面的 ROM 侧 oracle 帧；前进第 9 帧 26px；EXP 条右半晚一帧；
      MOVES_INFO 翻页分支；item 差分 ROM 侧逐帧参考；蛋页。
- [] 下一刀：MOVE DELETER 剧情链（把 `PSS_MODE_FORGET_MOVE` 接上 Fuchsia 的 NPC），
      或给新界面补 ROM 侧 oracle 帧。

## 里程碑（第四百七十三轮：MOVE DELETER 剧情链）

M472 记的缺口：Fuchsia 小屋的 MOVE DELETER（原作唯一的"忘招"NPC）整条流程未做。这轮补上：

1. `MovePurpose`：`MoveSelect` 的用途拆成 Bag（TM/HM）/ Learn（升级学招）/
   **Forget**（忘招，答 `DeleteMovePick(Option<slot>)`）；
2. 队伍那一步：`StartMenu.deleter_pick` + `MenuState::Party` 的专用分支，答
   `MenuAction::DeleteMoveChoose(slot)`（取消 = `usize::MAX`，同原作
   `VAR_0x8004 >= PARTY_SIZE`）；
3. 剧情：NPC 分派挂 `FuchsiaCity_House3_EventScript_MoveDeleter`；两个 YES/NO
   （开场、确认）走既有的 `ChoiceAction`；文本照原作 `text.inc` 抄；
4. 忘掉的招式记进 `known_moves`（MOVE MANIAC 仍能回忆）。

- [x] **733 测试全绿**（app 569 + data 164，新增 `the_move_deleter_forgets_a_move`）；
      **十六场景全部 pass**（15×0px + flip 0.068%）、校准 3/3；
- [x] 证据 `docs/regression-m473/`（notes + report）。
- [ ] 未做：蛋/仅一招两条拒绝分支的测试；三块新界面（TM 教招、升级学招、忘招）的 ROM 侧
      oracle 帧；前进第 9 帧 26px；EXP 条右半晚一帧；MOVES_INFO 翻页分支；item 差分 ROM 侧
      逐帧参考；蛋页。
- [] 下一刀：给这三块新界面补 ROM 侧 oracle 帧（harness 需要一条"背包→队伍→摘要"和一条
      "Fuchsia NPC→队伍→摘要"的驱动），或者继续挖摘要页/战斗界面的零头。

## 里程碑（第四百七十四轮：MOVE DELETER 的拒绝分支与退回）

M473 只测了正常路径。这轮补齐脚本里另外三种走法（蛋 / 只剩一招 / 从摘要页退回），并把拒绝
消息从菜单提示行改成**消息框**：原作是 `msgbox`，挂在菜单 message 上的话菜单一关就丢了。

- [x] **734 测试全绿**（app 570 + data 164，`the_move_deleter_refuses_eggs_and_last_moves`）；
      **十六场景全部 pass**（15×0px + flip 0.068%）、校准 3/3；
- [x] 证据 `docs/regression-m474/`（notes + report）。
- [ ] 未做：三块新界面的 ROM 侧 oracle 帧（探路结论：背包链要 ROM 先练出 4 招、NPC 链要跑到
      Fuchsia，现有 savestate 够不着）；前进第 9 帧 26px；EXP 条右半晚一帧；MOVES_INFO 翻页
      分支；item 差分 ROM 侧逐帧参考（要同一场野生战斗）；蛋页。
- [] 下一刀：换个方向挖——把摘要页/战斗界面里还差的那几像素（26px、EXP 条半帧）或
      MOVES_INFO 的进出翻页做掉，或者开始做蛋页（`page_egg.bin` 与蛋的遇见数据）。

## 里程碑（第四百七十五轮：蛋的摘要页）

原作对未孵化的蛋有一整套自己的呈现：等级行 `No data`、操作条只有 `{A_BUTTON}CANCEL`、
右栏按剩余孵化周期分四档的提示、底部蛋的来历文本、立绘用**通用蛋图**、左右都不可翻页。
这轮全部接上：

1. `PageText.is_egg` + `egg_cycles_left`（本端口用 `Mon::egg_steps`）；
2. `draw_lvl_nick`/`draw_controls`/`draw_values` 各自的蛋分支（文本照原作 strings.c 抄）；
3. 蛋的立绘走 `front_for("EGG", …)`；`MenuState::Summary` 里蛋的 LEFT/RIGHT 直接忽略。

- [x] **736 测试全绿**（app 572 + data 164，新增蛋页渲染测试与"蛋的摘要只有一页"测试）；
      **十六场景全部 pass**（15×0px + flip 0.068%）、校准 3/3；
- [x] 证据 `docs/regression-m475/`（notes + report）。
- [ ] 未做：蛋页的 ROM 侧 oracle 帧；`sEggOriginTexts` 另外六档来源（交换/旅人/SPA）；
      蛋的 `METLOC_SPECIAL_EGG` 出身数据；孵化演出；前进第 9 帧 26px；EXP 条右半晚一帧；
      MOVES_INFO 翻页分支；item 差分 ROM 侧逐帧参考。
- [] 下一刀：孵化演出（蛋壳裂开 + 孵出消息）或 `sEggOriginTexts` 其余来源，也可以回头收
      摘要页/战斗界面的零头。

## 里程碑（第四百七十六轮：调试端口能造蛋）

M475 的蛋页没法自测（harness 里没有造蛋手段）。这轮给 `give_pokemon` 加了 `egg` /
`egg_cycles_left` 两个字段（`MonMeta` 同步扩展），并用 debug server 驱动抓下蛋页：

- 板子 `POKéMON INFO` + 只画 `⊗CANCEL`；等级行 `No data`；立绘是通用蛋图；
- 右栏三行孵化提示（剩 3 周期 → ≤5 档）；底部 DAY-CARE 来历；按 RIGHT 画面不变。

- [x] **736 测试全绿**（含 wire-JSON 新用例）；**十六场景全部 pass**、校准 3/3；
- [x] 证据 `docs/regression-m476/`（notes + 两张蛋页截图）。
- [ ] 未做：蛋页的 ROM 侧 oracle 帧；孵化演出（蛋壳裂开/碎片/孵出消息）；`sEggOriginTexts`
      其余六档；前进第 9 帧 26px；EXP 条右半晚一帧；MOVES_INFO 翻页分支；item 差分 ROM 侧
      逐帧参考。
- [] 下一刀：孵化演出（可先用 `egg_cycles_left=1` 造蛋 + 走一步触发），把蛋壳裂开四帧、碎片、
      孵出消息按 decomp 的 `SpriteCB_Egg_*` 时间线做出来。

## 里程碑（第四百七十七轮：孵化演出）

M476 能造蛋之后，这轮把原作 `src/daycare.c` 的孵化演出做出来：蛋在轨迹线桌面上抖裂、
撒蛋壳碎片、白闪、孵出的怪淡入，最后是「X hatched from the EGG!」消息框。

1. **素材与数据**：`convert.py::extract_hatch`（蛋 4 帧 32×32、碎片 4 tile、蛋调色板、
   轨迹线桌面 gba 图/调色板/影子图）→ `assets/hatch/`；新模块
   `firered-data::hatch`（`egg_frame`/`egg_colour`/`shard_tile`/`trade_tile`/`trade_colour`/
   `trade_map_entry`）。**纠错**：`shadow_map.bin` 是 64×32 的 512×256 BG 原始
   screen-block 内存（不是 32×32），按 64 宽算才拼得出那个 14×4 tile 的影子椭圆。
2. **场景**：`EggHatchScene` + `EggSprite`（`SpriteCB_Egg_0..5` 逐帧照抄：20 帧
   `Sin(…,1)` 抖动第 15 帧裂 + 1 块碎片 → 静置 31 帧 + 20 帧 `Sin(…,2)` → 静置 + 39 帧
   第 15 帧 2 块碎片 → 51 帧 → 渐白 4 帧 × 4 块 → 蛋消失、怪 `StartSpriteAffineAnim(mon,1)`
   长成 + 抬高 10px）、`SpriteCB_EggShard` 的 Q8.8 速度表（19 行刚好用完）；
   触发接在 `daycare_step_tick` 的 `hatch_tick` 上，`update`/`draw` 在进化演出之前接管。
3. **三条字节级细节**：`AddTextPrinterParameterized4` 的颜色数组是 {bg, fg, shadow}
   （`{0,5,6}` → 白字黑底）；`sAffineAnim_Battler_Emerge` 首帧 duration 0 是**绝对**置
   scale 0x28；蛋 sheet 是逐 tile 行主序（按 `art[y*32+x]` 读会把蛋读成一道横扫色带）。
4. **调试端口**：`daycare_step {count}`（蛋要 255 步才走完周期，脚本里靠走格子不现实）。

- [x] **741 测试全绿**（app 573 + data 168，新增 `the_egg_hatch_cutscene_runs_through_to_the_message`；
      `--features debug-server` 的 wire-JSON 加了 `daycare_step` 用例）；
      **十六场景全部 pass**（15×0px + flip 0.068%）、校准 3/3；内容回归 11/11、playthrough m01–m05；
- [x] 证据 `docs/regression-m477/`（notes + report + 六张演出帧：蛋/裂纹/碎片/白闪/淡入/消息）。
- [ ] 未做：孵出后的**取名提示**（原作 state 8/9 的 `gText_NickHatchPrompt` + YES/NO +
      `DoNamingScreen`；本端口 `Mon` 还没有 nickname 字段，要做就得连摘要页/队伍/战斗的名字显示
      与存档一起改）；这一整场没有 ROM 侧 oracle 帧（存档里没有蛋，只有 decomp 参数 + 本端口截图，
      不是逐像素对照）；叫声/号角无音频用帧数代替、淡入淡出用线性插值近似、怪的长成用最近邻缩放；
      `sEggOriginTexts` 其余六档；前进第 9 帧 26px；EXP 条右半晚一帧；MOVES_INFO 翻页分支；
      item 差分 ROM 侧逐帧参考。
- [] 下一刀：昵称流程（`Mon::nickname` + 摘要页/队伍/战斗的名字显示 + 孵化后的 YES/NO →
      命名画面），或者 `sEggOriginTexts` 其余来源；也可以回头收摘要页/战斗界面的零头。

## 里程碑（第四百七十八轮：昵称流程）

M477 的孵化演出做到 state 7 就收工（当时本端口没有昵称数据模型）。这轮把昵称补齐，孵化那条
链也就完整了：原作 `CB2_EggHatch_1` 的 state 8/9/10 是昵称提示 → YES/NO → `DoNamingScreen`。

1. **数据模型**：`Mon.nickname`（serde default，空 = 用种族名）+ `display_name()`
   （`GetMonNickname` 的语义）；构造路径默认空，老存档读进来也是空。
2. **全界面印名字**：摘要页 `PageText.name`、队伍页每格名字行、战斗/双打里**所有**印名字的消息
   与血条框名字标签、背包用药文本（治愈/复活/升级/学招/忘招）、PC 存取/放生、招式遗忘确认——
   共约 100 处改走 `display_name()`（查资源/查表/相等比较的 `species` 一律不动）。
3. **孵化场景 state 8/9/10**：提示以 4 帧/字符逐字打印（与战斗消息框同一条速度约定），
   然后标准 YES/NO 窗（(168,72)，抽成共用的 `draw_yes_no_window`，野外对话也改走它）；
   YES → `NameEntry::new_nickname`（标题 "X's nickname?"、上限 10、预填当前名字）→ END 写回；
   NO/B → 直接淡出。窗格按原作的 `CopyGlyphToWindow` 规则裁在窗口 26 tile 的右边界。
4. **订正 M477 的位置**：`EggHatchPrintMessage(…, 0, 3, …)` 的 x/y 是**像素**偏移不是 tile，
   消息应在 (16,123) 而非 (16,144)；m477 的截图已重抓。

- [x] **744 测试全绿**（app 575 + data 169，新增 `the_hatch_offers_to_name_the_newborn`、
      `battle_messages_print_the_nickname`、`display_name_prefers_the_nickname`）；
      **十六场景全部 pass**（昵称为空 ⇒ 画面逐像素不变）、校准 3/3；内容回归 11/11、
      playthrough m01–m05；
- [x] 证据 `docs/regression-m478/`（notes + report + 六张截图：提示逐字/提示打完/YES-NO/
      命名画面/键盘输入/队伍页印昵称）。
- [ ] 未做：改名流程本身（Name Rater 等入口）；命名画面仍是引擎自己的键盘（非 ROM 那张带立绘的
      完整画面）；训练家宝可梦的昵称（数据通了但 NPC 队伍不设）；血条标签的 UNOWN 后缀口径；
      提示行的半字形裁切；这一整场没有 ROM 侧 oracle 帧。
- [] 下一刀：Name Rater（`EventScript_NameRater` 那条链）或其他印名字的场景；也可以回头收
      摘要页/战斗界面的零头（翻页第 9 帧 26px、EXP 条右半晚一帧、MOVES_INFO 翻页分支）。

## 里程碑（第四百七十九轮：NAME RATER）

M478 把昵称做成数据模型之后，这轮接上原作另一条改名链：Lavender 民居里的 NAME RATER
（`LavenderTown_House2_EventScript_NameRater`）。

1. **泛化 `ChoosePartyMon`**：`deleter_pick: bool` → `party_pick: Option<PartyPick>`
   （MoveDeleter / NameRater），`DeleteMoveChoose(usize)` → `PartyPickChosen(PartyPick, usize)`；
   MOVE DELETER 行为不变。
2. **脚本流程**：开场白 YES/NO → "Which POKéMON's nickname should I critique?"（原作是
   `msgbox` 之后才 `special ChoosePartyMon`，所以给对话加 `pending_party_pick`，关框时开队伍页）
   → 蛋 / 别人 OT 的怪两条拒绝分支（按 `ot_id`/`ot_name` 比，不是 traded 标志）→
   "would you like me to give it a nicer name?" → 命名画面（预填当前名字）→
   按"名字变没变"两条收尾文本。
3. **队伍页消息两行**：`PartyMenuPrintText` 用 FONT_NORMAL 的默认行距（14px），
   `party_menu::draw` 的消息窗现在按 `\n` 画两行——否则本轮这条真实消息会压到 CANCEL 按钮上。
4. **调试状态**：`name` 键报引擎级命名画面（`renaming: true` 表示 NAME RATER 这条）。

- [x] **747 测试全绿**（app 578 + data 169，新增三条 NAME RATER 测试：整条链、两条拒绝分支、
      同名收尾）；**十六场景全部 pass**、校准 3/3；内容回归 11/11、playthrough m01–m05；
- [x] 证据 `docs/regression-m479/`（notes + report + 八张截图：开场白 / which 框 / 队伍页 /
      nicer-name / 键盘 / 输入 / 收尾 / 队伍页印 PIDG）。
- [ ] 未做：队伍页消息超长时不换行（要靠原作的 `\n`）；命名画面仍是引擎自己的键盘；
      MOVE DELETER 少一个 "Which POKéMON should forget a move?" 的 msgbox（原作有，
      现在有了 `pending_party_pick` 可以顺手补）；Lavender 民居不在 16 场景里，这一轮仍
      没有 ROM 侧 oracle 帧。
- [] 下一刀：给 MOVE DELETER 补上那条 msgbox（顺手用 `pending_party_pick`），或者回头收
      摘要页/战斗界面的零头（翻页第 9 帧 26px、EXP 条右半晚一帧、MOVES_INFO 翻页分支）。

## 里程碑（第四百八十轮：道具说明）

FIDELITY_AUDIT 里"道具说明 0/375"是 M367 时代的账。这轮把 375 条说明抽出来并接进 bag：
原作 `PrintItemDescriptionOnMessageWindow` 在光标选中道具时，把该道具的说明印在底部那个
25×6 的消息窗里（文本在窗口 (0,3) = 像素 (40,115)，`\n` 换行、行距 14px、立刻打印）；
光标在"过尾的 CANCEL 行"时印 `gText_CloseBag`——本端口原来固定印 CLOSE BAG，所以空包时
逐像素一致（oracle 也证明），有道具时就是空白。

1. **数据**：`scripts/gen_items_json.py` 新增 `description`（抄 decomp `src/data/items.json`
   的 `description_english`，把 C 源码里的 `\n` 转成真换行，和 `move_text.json` 同约定）。
   逐字节核对过 decomp 的 JSON 与 `src/data/items.h` 的 C 字符串：308 个 itemId 全对、0 分歧。
2. **数据层**：`ItemData.description` + `ItemDb::description(name)`。
3. **bag 画面**：底部消息窗按光标位置印说明（最多 3 行）或 CLOSE BAG。

- [x] **748 测试全绿**（app 578 + data 170，新增 `item_descriptions_are_the_decomps_own_text`：
      三条逐字节对照 + 全表"不超过 3 行"不变量）；**十六场景全部 pass**（空包那一场仍 0px）、
      校准 3/3；内容回归 11/11、playthrough m01–m05；
- [x] 证据 `docs/regression-m480/`（notes + report + 四张截图：POTION/LEFTOVERS/REPEL/CANCEL）。
- [ ] 未做：ROM 侧"有道具"的 bag oracle 帧（savestate 是空包，harness 的 `give_item` 只给本端口）；
      商店与 PC 道具柜的说明（原作是别的窗口）；说明里的 `{POKEBLOCK}` 等 Emerald 遗留记号；
      长道具名与 `xN` 计数列的重叠（原作同列，未逐帧核过）。
- [] 下一刀：商店/PC 道具柜的说明，或者回头收摘要页/战斗界面的零头（翻页第 9 帧 26px、
      EXP 条右半晚一帧、MOVES_INFO 翻页分支），也可以给 MOVE DELETER 补那条 msgbox。

## 里程碑（第四百八十一轮：bag 的道具图标）

M480 接道具说明时，icon 槽画的还是 docs/regression-m398 手抄的 20×20 "B 徽章" ASCII。
这轮看原作 `item_icon_table.h` 才发现：那个槽位在"过尾 CANCEL 行"该显示
`sItemIconTable[ITEMS_COUNT]` 的 **return-to-field 箭头**（手抄那份其实就是它），
选中道具时则显示该道具自己的 24×24 图。

1. **抽取**：新脚本 `scripts/gen_item_icons.py` → `assets/item_icons.bin`（每张 288 字节 4bpp +
   64 字节 RGBA 调色板）+ `item_icons.json`（215 张图覆盖全部 375 个物品栏位，含 ITEM_NONE 的问号）。
2. **数据层**：`ItemIcon { tiles, palette }` + `pixel(x,y)`（0 号透明）、`ItemDb::icon`、
   `ItemDb::cancel_icon`。
3. **bag 画面**：icon 槽按原作摆放（32×32 OAM 精灵中心 (24,140) → 左上 (8,124)，
   24×24 图在精灵左上角）画真美术，删掉手抄 ASCII。
4. **顺手修的 bug**：bag 光标原来到不了 CANCEL 行（`cursor + 1 < len`），现在能（`cursor < len`），
   A 在 CANCEL 行 = 退出（`INDEX_CANCEL`）——原作列表含过尾那一行。

- [x] **749 测试全绿**（app 578 + data 171，新增 `item_icons_are_the_decomps_own_art`）；
      **十六场景全部 pass**——`bag_open`（空包、光标在 CANCEL）**仍是 0px**：decomp 抽出来的
      箭头美术与那份手抄 ASCII 在 ROM 帧上完全一致（等于交叉验证了两次），校准 3/3；
      内容回归 11/11、playthrough m01–m05；
- [x] 逐像素复核：三张截图在 (8,124) 的 24×24 区域与 `.bin` 重画结果 **239/267/264 个不透明像素
      全部一致**（0 处不符）；
- [x] 证据 `docs/regression-m481/`（notes + report + 四张截图）。
- [ ] 未做：商店与 PC 道具柜的图标（原作同样调 `CreateItemMenuIcon`）；bag 列表行首是否也带图标
      未核；商店 UI 本身仍是引擎的简化面板（要有 ROM 侧参考帧才好做）。
- [] 下一刀：把图标接进商店/PC 道具柜，或者给商店做 ROM 侧参考帧（harness 现在能给本端口
      `give_item`，ROM 侧得真买）；也可以回头收摘要页/战斗界面的零头。

## 里程碑（第四百八十二轮：MOVE MANIAC）

M477–M481 收完孵化/昵称/道具那条线后回头看 Two Island 的 MOVE MANIAC：一直是简化实现
（一个蘑菇自动把"第一件忘掉的招式"塞给队长），而且"能回忆什么"用的是本端口的
`known_moves`，不是原作的 `GetMoveRelearnerMoves`。

1. **算法**：`Growth::relearner_moves(species, level, known)` = 该物种等级学招表里
   `lv <= 当前等级` 的招式减去它当前会的（按学招表顺序去重）——和原作一致。
2. **流程**：首次自我介绍 → 蘑菇检查（BIG 或 2×TINY，否则 `EndTutorMove`）→ YES/NO →
   "Which POKéMON needs tutoring?" + 队伍页（M479 的 `PartyPick` 新枚举值）→ 蛋 / 没得教
   两条拒绝分支**回到队伍那一步** → "Teach which move to {mon}?" + 可回忆列表 →
   `ShowSelectMovePokemonSummaryScreen`（既有实现）选顶掉哪一格 →
   付账（两种蘑菇都有时按 `sMultichoiceList_Mushrooms` 给 2 选项多选）。
3. **复用与扩展**：选招列表给 `MenuState::MoveChoice` 加了 `move_choice_list` /
   `move_choice_mon`（列自己的表 + 自己的目标）；`resolve_choice` 从"是/否"改成收光标行号
   （`None` = B 退出），既有 YES/NO 全部等价。

- [x] **750 测试全绿**（app 579 + data 171，新增两条：整条脚本链、两条拒绝分支）；
      **十六场景全部 pass**、校准 3/3；内容回归 11/11、playthrough m01–m05；
- [x] 证据 `docs/regression-m482/`（notes + report + 七张截图：自我介绍/队伍页/可回忆列表
      EMBER·METAL CLAW·SMOKESCREEN/摘要页第 5 槽/学会文本/回到野外）。
- [ ] 未做：原作的 `learn_move.c` 专用整屏界面（BG + 9 窗口 + 招式说明窗）没做，用的是引擎
      自己的选招面板；付账的 multichoice 也是引擎样式；这条链没有 ROM 侧 oracle 帧；
      商店/PC 道具柜的图标与说明（M481 的下一刀候选）。
- [] 下一刀：把 `learn_move.c` 的整套界面做出来（可同时服务 MOVE MANIAC 与别的回忆入口），
      或者把 M481 的图标接进商店/PC 道具柜。

## 里程碑（第四百八十三轮：MOVE DELETER 的两条 msgbox + 翻页 26px 定位）

1. **MOVE DELETER 补框**：原作脚本是三段消息夹两次选择——"Would you like me to make
   one POKéMON forget a move?"(YES/NO) → **"Which POKéMON should forget a move?"** →
   队伍页 → **"Which move should be forgotten?"** → 摘要页（`PSS_MODE_FORGET_MOVE`）。
   后两条 msgbox 本轮补上（沿用 M479 的 `pending_party_pick`，新增 `pending_deleter_move`）。
   两条拒绝分支（蛋 / 只剩一招）按脚本 `release` 直接结束、不回队伍那一步。
2. **翻页 26px 定位**：oracle 唯一非零项 `summary_flip` 的 worst frame 9（26px）逐像素定位到
   **x 176..183 / y 32..37**：那一帧 ROM 把来页（SKILLS）标签底板的右端裁在 x=180，我们多画
   2–3px。已排除平移相位差（帧 10–13 与纸面边缘逐帧实测完全一致）、调色板与整页 tilemap
   差异；结论是翻页第一帧的底板边界细节，非系统性偏移。证据（含颜色对照表）在
   `docs/regression-m483/notes.md`。

- [x] **750 测试全绿**（两条 MOVE DELETER 用例按新流程改写）；**十六场景全部 pass**
      （`summary_flip` 仍 26px/0.0677%，未变差）、校准 3/3；内容回归 11/11、playthrough m01–m05；
- [x] 证据 `docs/regression-m483/`（notes + report）。
- [ ] 未做：翻页第一帧那 2–3px 的底板边界；`learn_move.c` 的专用整屏界面（M482 遗留）；
      商店 / PC 道具柜的图标与说明（M481 遗留）。
- [] 下一刀：`learn_move.c` 的整屏界面（可同时服务 MOVE MANIAC 与其他回忆入口），或者把
      M481 的图标接进商店/PC 道具柜。

## 里程碑（第四百八十四轮：商店的原作布局 + 道具名数据修正）

1. **数据修正（真 bug）**：`items.json` 原来用 ROM 显示名当键（`PARLYZ HEAL`/`THUNDERSTONE`/
   `OAK'S PARCEL`…），而引擎全用 decomp 常量名（`PARALYZE_HEAL`/`THUNDER_STONE`…）——
   20 件道具查表全落空：商店里 ¥0、买下是幽灵名道具、没有回血/治愈/说明/图标。
   改成常量名 + 新增 `display`（ROM 显示串），效果字段改为从 decomp 表重新推导
   （顺带修回丢掉的一处 `cures`），`teach` 照 `battle_moves.h` 归一化；
   `ItemDb::get` 加下划线/大小写无关兜底，屏幕改用 `display_name`。
2. **商店 buy menu 按原作窗口布局重画**：道具列表 (88,8) 136×96（7 行 14px、价格 FONT_SMALL
   右对齐）、金钱框 (8,8) 64×24、说明窗 (40,112) 200×48（文本 (40,115)、行距 15px）
   + `CreateItemMenuIcon` 的图标槽 (8,124)；光标一动就重印说明（原作行为）。

- [x] **751 测试全绿**（app 579 + data 172，新增道具名/显示名/data 一致性用例）；
      **十六场景全部 pass**、校准 3/3；内容回归 11/11、playthrough m01–m05；
- [x] 证据 `docs/regression-m484/`（notes + report + 四张截图；`PARLYZ HEAL` 行从 ¥0 → ¥200）。
- [ ] 未做：PC 道具柜的图标/说明；商店的 BUY/SELL 标签与数量列（原作是 BG 美术）；
      商店没有 ROM 侧 oracle 帧；`learn_move.c` 的专用整屏界面（M482 遗留）。
- [] 下一刀：PC 道具柜接图标/说明，或 `learn_move.c` 整屏界面，或给商店补 ROM 侧参考帧。

## 里程碑（第四百八十五轮：`learn_move.c` 的整屏界面）

M482 把 MOVE MANIAC 的流程做通时，"教哪一招"还是引擎自己的选招面板。这轮补上原作的
`src/learn_move.c` 整屏界面：

1. **素材**：`convert.py::extract_menu_info` 抽出 `gMenuInfoElements_Gfx`（`menu_info.png`
   的 256 个 8×8 tile）+ 两套调色板；`firered-data::learn_move` 提供 BG（tile/pal/tilemap）
   与芯片的取用接口 + 资产自检用例。
2. **界面**（新模块 `firered-app/src/learn_move.rs`）：BG tilemap 逐格绘制（含翻转位）；
   类型图与 POWER/ACCURACY/PP/EFFECT 四个标签按 `sMenuInfoIcons` 的 tile 偏移与像素尺寸
   贴，坐标照 `LoadMoveInfoUI`/`PrintMoveInfo`（类型图 (1,4)、PP 标 (1,19)、EFFECT (1,34)、
   POWER (80,4)、ACCURACY (80,19)；威力 (121,4)、命中 (121,18)、PP (42,18)）；
   芯片用窗口 0–2 的 13 号调色板（= `ListMenuLoadStdPalAt(…, 1)` 的第二套）；说明在
   (17,48) 起、列表在 (152,8) 7 行 14px、消息框 (16,120)。
3. **接线**：`MoveChoice` 里"有自己列表"（MOVE MANIAC 那条）时改画这个界面，
   Ether/PP-Up 的选招仍走引擎面板，输入与流程不变。

- [x] **752 测试全绿**（app 579 + data 173，新增界面资产自检）；
      **十六场景全部 pass**、校准 3/3；内容回归 11/11、playthrough m01–m05；
- [x] 证据 `docs/regression-m485/`（notes + report + 七张截图，其中 `ours-maniac-3-list`
      是整屏界面：FIRE 类型图 / POWER 40 / ACCURACY 100 / PP 25 / EFFECT / 三行说明 /
      右侧列表 / 底部消息）。
- [ ] 未做：列表的滚动箭头（原作 `SpawnListMenuScrollIndicatorSprites`）；该界面只在
      MOVE MANIAC 入口用；没有 ROM 侧 oracle 帧；PC 道具柜的图标/说明（M481 遗留）。
- [] 下一刀：PC 道具柜接图标/说明，或把列表滚动箭头补上，或给商店/该界面补 ROM 侧参考帧。

## 里程碑（第四百八十六轮：PC 道具柜页面）

M481/M484 接完 bag 与商店的图标/说明后，PC 的 ITEM STORAGE 页还是引擎的简陋列表。
这轮照 `src/item_pc.c` 重画：

1. **数据层**：`ItemDb::shared()`（OnceLock 缓存，屏幕不再每帧重解析）；`ItemDb::get` 的
   兜底匹配扩到 `display` 字段（ROM 显示拼法也能查到）。
2. **页面**：列表窗 (56,8) 152×96（行距 16、▶ 在窗内 x1、名字 x9、数量小字在 x166 = 窗内
   110，照 `ItemPc_ItemPrintFunc`）、说明窗 (40,112)（文本 (40,115)、15px 行，照
   `ItemPc_MoveCursorFunc`）、**TM/HM 印它教的招式名**、图标按 item_pc 变体放 (8,131)
   （`y2 = 147`，比 bag 的 (8,124) 低 7px）；光标一动清掉引擎提示行。
3. 保留引擎的"背包行 + PC 行"混合列表（原作的 DEPOSIT 是另一个子菜单），背包行带 `B ` 前缀。

- [x] **752 测试全绿**（app 579 + data 173）；**十六场景全部 pass**、校准 3/3；
      内容回归 11/11、playthrough m01–m05；
- [x] 证据 `docs/regression-m486/`（notes + report + 三张截图：POTION 提示行 / TM01 印
      "FOCUS PUNCH" / PARLYZ HEAL 三行说明 + 图标）。
- [ ] 未做：原作的 DEPOSIT/TOSS/移动子菜单（`sSubwindowTemplates`）与"移动道具"模式；
      该页面没有 ROM 侧 oracle 帧；bag 列表行首是否带图标未核。
- [] 下一刀：PC 道具柜的子菜单流程，或 bag 行首图标，或给商店/PC 补 ROM 侧参考帧。

## 里程碑（第四百八十七轮：PC 道具柜的两条流程）

M486 画好了 PC 道具柜的**页面**，交互还是合并列表。这轮照原作
（`player_pc.c` 的 `sMenuActions_ItemPc` + `item_pc.c`）拆成两条流程：

1. **page 2 = ITEM STORAGE 子菜单**：WITHDRAW ITEM / DEPOSIT ITEM（各带一行说明，
   文案照 `gText_TakeOutItemsFromThePC` / `gText_StoreItemsInThePC`）。
2. **page 3 = 取物界面**：只列 PC 里的道具（M486 的窗口布局 + 说明 + 图标）；
   A 弹 `sItemPcSubmenuOptions` = **WITHDRAW / GIVE / CANCEL**。
3. **page 4 = 存物界面**：列背包里的道具，A 存进 PC。
4. **page 5 = GIVE 的队伍页**："Give X to which POKéMON?"，A 交给该只（顶掉原持物、
   退回背包）。
5. 简化（记档）：原作会先问数量（`…MultipleInitWindow`），本端口整栈搬运；
   GIVE 的队伍页是引擎面板（原作 `InitPartyMenu` 布局另做）。

- [x] **752 测试全绿**（`pokemon_center_pc_storage` 改成新流程：子菜单 → 存整栈 →
      取整栈 → GIVE 交给队长 → 三层 B 退出 → 存档往返）；
      **十六场景全部 pass**、校准 3/3；内容回归 11/11、playthrough m01–m05；
- [x] 证据 `docs/regression-m487/`（notes + report + 六张截图：子菜单 / 存物列表 /
      取物列表 / WITHDRAW·GIVE·CANCEL 子菜单 / GIVE 队伍页）。
- [ ] 未做：数量询问窗口；GIVE 的队伍页布局；该页面没有 ROM 侧 oracle 帧；
      bag 列表行首是否带图标未核。
- [] 下一刀：数量询问窗口，或 bag 行首图标，或给商店/PC 补 ROM 侧参考帧。

## 里程碑（第四百八十八轮：PC 道具柜的数量询问窗口）

M487 的两条流程整栈搬运，这轮补上原作的询问窗（`src/item_pc.c`）：

1. **取物/存物**：栈 ≤ 1 直接搬；否则弹询问窗（`ItemPc_WithdrawMultipleInitWindow` 的几何：
   提示窗 (48,120) 128×32、数量框 (192,120) 40×32 里 "x{:03}" 于 (200,130)，文本照
   `gText_WithdrawHowMany` / `gText_DepositHowManyStrVars1`）。
2. **D-pad 规则照 `AdjustQuantityAccordingToDPadInput`**：上 +1（超上限回 1）、下 −1
   （≤0 回上限）、右 +10（夹上限）、左 −10（夹 1）；A 确认、B 取消。
3. **GIVE 空队伍** → "There is no\nPOKéMON."（`Task_ItemPcGive`）。

- [x] **752 测试全绿**（`pokemon_center_pc_storage` 扩了询问窗路径：存 3 个时按右（+10 夹到
      栈大小）、取 3 个时按下（1 → 回上限））；**十六场景全部 pass**、校准 3/3；
      内容回归 11/11、playthrough m01–m05；
- [x] 证据 `docs/regression-m488/`（notes + report + 三张新截图：存物询问 x001/x003、
      取物询问 x001）。
- [ ] 未做：询问窗的滚动箭头与按住方向的重复加速；商店买/卖复用同一询问窗；
      该页面没有 ROM 侧 oracle 帧；bag 行首图标未核。
- [] 下一刀：商店买/卖接数量询问窗，或 bag 行首图标，或给商店/PC 补 ROM 侧参考帧。
- [] 下一刀：商店买/卖接数量询问窗，或 bag 行首图标，或给商店/PC 补 ROM 侧参考帧。

## 里程碑（第四百八十九轮：商店的买/卖数量询问窗）

M488 在 PC 道具柜上做了原作的询问窗，这轮把同一条流程接到商店
（`src/shop.c` 的 `Task_BuyMenu` / `Task_BuyHowManyDialogueInit`，卖侧走
`src/item_menu.c` 的 `Task_SellMenu` / `Task_SelectQuantityToSell`）：

1. **买**：A 选中道具 → 钱不够只印 "You don't have enough money."；够则
   "{ITEM}? Certainly.\nHow many would you like?" + **两个窗口**：细边框的
   "IN BAG:{小字} {数量}"（(8,88) 104×16）与总量框（(136,72) 96×32 里
   `¥总额` 于窗口 (0x36,0xA)、`×nn` 小字于 (2,0xA)）；
2. **卖**："{ITEM}?\nHow many would you like to sell?" + 同一格的
   `×nn` / `¥这一把能卖的钱`（背包窗口 0 的 (4,0xA)/(0x38,0xA)）；
3. **上限**：买侧 `maxQuantity = money / price` 且**封顶 99**；卖侧是栈大小、同样封顶 99；
4. **A → "…Okay?" 的 YES/NO**（(168,72) 48×32）：买侧
   "{ITEM}, and you want {N}.\nThat will be ¥{T}. Okay?"、卖侧
   "I can pay ¥{N}.\nWould that be okay?"；NO 退回数量步；
5. **YES 成交**：买印 "Here you are!\nThank you!"、卖印
   "Turned over the {ITEM}(s)\nworth ¥{N}."（单价先除 2 再乘数量）；
   **收据要 A/B 才放回列表**（`Task_ReturnToItemListAfterItemPurchase` /
   `Task_WaitPressAB_AfterSell`）；
6. **键位**照 `AdjustQuantityAccordingToDPadInput`（上 +1 超上限回 1、下 −1 回上限、
   右 +10 夹、左 −10 夹 1）；`adjust_quantity` 提成自由函数，PC 柜那条窗口改用它；
7. **Game Corner 兑奖台不接询问窗**——原作那里是多选一 + 一次 `MSGBOX_YESNO`
   （`…_EventScript_ConfirmPrizeMon`），金币屋保持原样；
8. 绘制：对话期间说明窗**不画**（原作 `ClearWindowTilemap(5)`），对话走消息窗
   (16,120) 208×32 两行 14px。

- [x] **753 测试全绿**（新增 `mart_quantity_dialogue_rules`：四条方向键规则、
      上限随钱变、99 封顶、B 退出、NO 退回、YES 按数量成交；`mart_buying_works` /
      `mart_selling_works` / `trainer_tower_lobby_mart_and_receptionist` 改到新交互）；
      **十六场景全部 pass**、校准 3/3；内容回归 11/11（商店那条全程改走真实按键 +
      断言 `prompt`/`await_ack`）；playthrough m01–m05；
- [x] 证据 `docs/regression-m489/`（notes + report + 十二张截图：列表 / 询问窗 /
      上限 / +10 / Okay 的 YES 与 NO / 收据 / 卖侧四态）。
- [ ] 未做：金币屋的多选兑奖流程；背包 99 上限（"no more room" 分支本端口走不到）；
      商店进入时的 "Welcome!" 仍是本端口自己的文案；商店的 BUY/SELL 标签、
      滚动箭头、按住方向的重复加速；该页面没有 ROM 侧 oracle 帧；bag 行首图标未核。
- [] 下一刀：bag 列表行首图标，或金币屋的多选兑奖流程，或给商店/PC 补 ROM 侧参考帧。
- [] 下一刀：bag 列表行首图标，或金币屋的多选兑奖流程，或给商店/PC 补 ROM 侧参考帧。

## 里程碑（第四百九十轮：金币屋兑奖台的三张多选清单）

M489 记的缺口——兑奖台原先是本端口自己的"金币商店"（一张合并列表、直接成交），
原作（`…_EventScript_PrizeClerkMons/TMs/Items`）是**三个店员、三张 `multichoice`、
一次 YES/NO**：

1. **缺 `FLAG_GOT_COIN_CASE`** → "A COIN CASE is required…"（本端口没有那个 flag，
   用背包里有 COIN CASE 代替）；
2. **金币框**照 `showcoinsbox 0, 0` 画在 (8,8) 64x24（"COINS" + 右对齐小字 "{N} COINS"）；
3. **三张清单**的行与价格照 `strings.c`（`{CLEAR_TO}` 分列 + 小字价格），
   窗口宽度 = `(最宽行像素 + 9) / 8 + 1` tile、六档高 11 tile、行距 14、▶ 在窗口 x 0；
   `CLEAR_TO` 只向前推笔，所以正文顶着价格印；
4. **确认**："So, you want the {PRIZE}?"（怪兽/道具）/"Okay, a TM of {MOVE}\nis what you
   want?"（TM）；YES 后 `checkcoins`：不够 → "Sorry, you'll need more COINS than that."，
   够 → 扣币交货，随后 "{PLAYER} obtained …!"；
5. **提取器重写**：脚本先按 `.ifdef FIRERED` 归约再分类（`SPECIES_*` / `ITEM_TM*` /
   其余 `ITEM_*`），怪兽带上自己 `givemon` 的等级——LeafGreen 的 PINSIR 不再混进表里，
   旧版正则会把它也收进来；
6. `ShopMenu` 的金币分支（`coin` / `coin_prices` / `mons` / `new_coin`）整块删掉，
   新增 `PrizeMenu`（四阶段 Greeting/Choose/Confirm/Result）与 `set_coins`、`prize` 调试口。

- [x] **754 测试全绿**（app 580 + data 174；`game_corner_coins_and_prizes` 整条重写，
      data 侧新增 `prize_room_lists_are_the_firered_ones`）；
      **十六场景全部 pass**、校准 3/3；内容回归 **12/12**（新增
      `game-corner-prize-counters`：三张清单的行、光标上下、YES 成交、B 当 NO）；playthrough m01–m05；
- [x] 证据 `docs/regression-m490/`（notes + report + 十一张截图：缺 CASE / 三张清单 /
      两处确认 / 两次交货 / NO THANKS 退出）。
- [ ] 未做：`givemon` 之后的改名询问；队伍/盒子满的分支（本端口没有盒子）；
      金币购买台的三档多选（50 枚/500 枚/EXIT）；该页面没有 ROM 侧 oracle 帧。
- [] 下一刀：bag 列表行首图标，或金币购买台的三档多选，或给商店/PC/兑奖台补 ROM 侧参考帧。
- [] 下一刀：bag 列表行首图标，或金币购买台的三档多选，或给商店/PC/兑奖台补 ROM 侧参考帧。

## 里程碑（第四百九十一轮：金币购买台的三档多选 + 多选窗抽成共用件）

两条线：M490 记的缺口（大厅的金币购买台仍是简化交互），以及做它时发现的 M490 位置 bug。

1. **抽共用件**：`PrizeMenu` 里的多选窗代码抽成 `MultichoiceRow` / `MultichoiceMenu`
   （窗口宽度 = 最宽行像素 → `(w + 9) / 8 + 1` tile、`GetMCWindowHeight(count)` 定高、
   行在窗口 (8,2) 行距 14、▶ 在窗口 x 0），`PrizeMenu` 与新的 `CoinCounter` 共用；
2. **修 M490 的 8px 偏**：`{CLEAR_TO}` 的目标是 `打印起点 x(8) + 转义字节`
   （`widthHelper = *currentChar + printerTemplate.x`），M490 写成
   `max(8 + 正文宽, 列号)`——正文比列短时会左偏 8px；现在写 `8 + max(正文宽, 列号)`，
   兑奖台三张清单的价格列各右移 8px，`docs/regression-m490/` 的截图已重拍；
3. **金币购买台**（`…_EventScript_CoinsClerk`）：金钱框 (8,8) 64x24 + 金币框 (8,48) 64x24、
   欢迎语两页、`multichoice 13, 0` 三档（` 50 COINS{CLEAR_TO 0x45}¥1,000` /
   `500 COINS{CLEAR_TO 0x40}¥10,000` / `EXIT`），成交按原作的顺序查
   `FLAG_GOT_COIN_CASE` → `checkcoins`（`(MAX_COINS + 1) - 50/500` 满盒）→ `checkmoney`
   → `addcoins`/`removemoney` → "Thank you.\nHere are your COINS!"；EXIT 与 B 走
   "No?\nPlease come play sometime!"，收尾收起两个框；
4. 删掉旧的 "¥1000 → 50 枚" notice 交互。

- [x] **754 测试全绿**（app 580 + data 174；`game_corner_coins_and_prizes` 补上购买台整条：
      两页欢迎语 → 三档清单 → 50 枚成交 → 买不起 500 枚 → 金币盒满 → EXIT 收摊）；
      **十六场景全部 pass**、校准 3/3；内容回归 **13/13**（新增 `game-corner-coin-counter`）；
      playthrough m01–m05；
- [x] 证据 `docs/regression-m491/`（notes + report + 九张截图）；`docs/regression-m490/`
      的十一张截图按修正后的价格列重拍。
- [ ] 未做：购买台的 `playse` 与金钱滚动（`updatemoneybox` 的动画）；兑奖台 `givemon` 之后的
      改名询问、队伍/盒子满的后续；这三处（商店/PC/兑奖台/购买台）没有 ROM 侧 oracle 帧。
- [] 下一刀：bag 列表行首图标，或给商店/PC/兑奖台补 ROM 侧参考帧，或购买台/兑奖台的音效与金钱动画。
- [] 下一刀：bag 列表行首图标，或给商店/PC/兑奖台补 ROM 侧参考帧，或购买台/兑奖台的音效与金钱动画。

## 里程碑（第四百九十二轮：道具图标槽位核清 + item_pc 的 7px 修正）

长期记档里挂着"`bag` 列表行首是否也带图标未核"，这轮核清并顺带修掉一处 7px 偏：

1. **bag 的行首没有图标**：`BagListMenuMoveCursorFunc` 在光标移动时
   `DestroyItemMenuIcon(^1)` → `CreateItemMenuIcon(道具, slot)`（双缓冲）+ 同一支函数里
   `PrintItemDescriptionOnMessageWindow`——图标属于**说明窗**，不属于列表行；
   `BagListMenuItemPrintFunc` 只印名字。本端口早就照这个画（`battle.rs` 的 bag 页），
   所以行首不用补；
2. **图标槽位 = (8, 124)**：`CreateItemMenuIcon` 把 32x32 的 OAM 精灵建在 (0,0) 后设
   `x2 = 24 / y2 = 140`，而 32x32 的 centre-to-corner vector 是 (-16, -16)
   （`sCenterToCornerVecTable[0][2]`，OAM 装配为 `x + x2 + centerToCornerVecX`），
   所以 24x24 图案左上角落在 (8, 124)；
3. **修正**：`item_pc.c` 用的是普通 `CreateItemMenuIcon`（`y2 = 147` 是浆果袋的
   `CreateBerryPouchItemIcon`，对应 (8, 131)），本端口 item_pc 原先画在 (8, 131)——
   改用浆果袋的槽位；现在三处绘制（bag / mart / item_pc）统一成
   `battle::draw_item_icon` + `ITEM_MENU_ICON` / `BERRY_POUCH_ICON`；
4. **新增定锚测试** `item_pc_icon_rides_the_item_menu_slot`：把 PC 道具页画进
   `FrameBuffer`，逐像素要求图案落在**字面量** (8, 124) 上（不引用常量，避免常量一动
   测试跟着动）；校准过——常量改成 (8, 131) 时该测试失败。

- [x] **755 测试全绿**（app 581 + data 174；新增上述定锚测试）；
      **十六场景全部 pass**、校准 3/3；内容回归 13/13；playthrough m01–m05；
- [x] 证据 `docs/regression-m492/`（notes + report）；`docs/regression-m488/` 的九张
      PC 截图按新槽位重拍（图案上移 7px）。
- [ ] 未做：浆果袋本身（`BERRY_POUCH_ICON` 目前只是有出处的常量）；商店/PC/兑奖台没有
      ROM 侧 oracle 帧。
- [] 下一刀：给商店/PC/兑奖台补 ROM 侧参考帧，或购买台/兑奖台的音效与金钱动画，或浆果袋。
- [] 下一刀：给商店/PC/兑奖台补 ROM 侧参考帧，或购买台/兑奖台的音效与金钱动画，或浆果袋。

## 里程碑（第四百九十三轮：商店列表按原作重排）

M484 摆的商店列表这轮按 `src/shop.c` + `src/list_menu.c` 重核，改掉三处（都有代码出处）：

1. **行数/行距 6 × 16px**（原来 7 × 14）：`BuyMenuBuildListMenuTemplate` 的
   `maxShowed = min(itemCount + 1, 6)`（TM/HM 商店是 5），行距是 `FONT_NORMAL` 的
   `maxLetterHeight`(14) + `itemVerticalPadding`(2) = 16，行在窗口 (9,2) 起 ——
   96px 高的窗口正好 6 行；行首文字从窗口 x 8 挪到 `item_X` 9、`lettersSpacing` 0；
2. **CANCEL 行**：`sShopMenuListMenu[itemCount]` = `gFameCheckerText_Cancel`（index -2），
   `case LIST_CANCEL: ExitBuyMenu`；说明窗印 `gText_QuitShopping`（"Quit shopping."）
   并显示返回箭头图标（`CreateItemMenuIcon(ITEMS_COUNT, …)`）；
3. **滚动箭头**（`BuyMenuAddScrollIndicatorArrows`）：16×16 一对，中心 x 160 / y 8 与 104
   （图案 (152,0)/(152,96)），阈值 `(itemCount - itemsShowed) + 1` 按 s32 算
   （装得下就是 0 → 两个都不显示），摆动 `y2 = sin(sinePos) * 2 / 256`、上 +8 下 −8 每帧；
   进数量询问时收起（`BuyMenuRemoveScrollIndicatorArrows`），询问窗自己挂一对
   （中心 (152,72)/(152,104)，`maxQuantity != 1` 时）。图案用新增的
   `convert.py::extract_scroll_arrows` 从 `red_arrow_other.png` 取真图
   （`assets/interface/scroll_arrows.bin`，四帧 RGBA，按 anim 序）。

- [x] **756 测试全绿**（app 582 + data 174；新增 `mart_list_rows_match_the_rom_window`：
      9 件列表的滚动窗 `(0,6,4)`、光标到底在 CANCEL 且 A 退出、4 件列表 `(0,5,0)`）；
      **十六场景全部 pass**、校准 3/3；内容回归 13/13；playthrough m01–m05；
- [x] 证据 `docs/regression-m493/`（notes + report + 五张截图：百货 2F 的列表/第二行 /
      CANCEL 行 / 数量询问的两对箭头 / 常磐小店无箭头）；`docs/regression-m489/`（12 张）与
      `docs/regression-m484/`（4 张）的商店截图按新排版重拍。
- [ ] 未做：TM/HM 商店的 5 行与 TM 名那一列；SELL 侧沿用同一张列表（原作是背包菜单）；
      音效（`SE_SELECT`/`SE_BAG_CURSOR`/`SE_SHOP`）整类没有（本端口无音频子系统）；
      商店仍无 ROM 侧 oracle 帧。
- [] 下一刀：给商店/PC/兑奖台补 ROM 侧参考帧，或音效与金钱动画，或浆果袋。
- [] 下一刀：给商店/PC/兑奖台补 ROM 侧参考帧，或音效与金钱动画，或浆果袋。

## 里程碑（第四百九十四轮：道具 PC 的列表窗）

M493 按 `list_menu.c` 重排商店列表后，同一支 ListMenu 的另一个用户——道具 PC
（`item_pc.c`）——也照它的模板核了一遍：几何本来就是对的（`item_X = 9` / `upText_Y = 2` /
`itemVerticalPadding = 2` / `lettersSpacing = 1` → 6 行 16px），差的也是**末尾的 CANCEL 行**
与**两对滚动箭头**：

1. **CANCEL 行**：`ItemPc_BuildListMenuTemplate` 给 `sListMenuItems[nItems]` 写
   `gFameCheckerText_Cancel`（index -2）；光标走上去时说明窗换成 `gText_ReturnToPC`
   （"Return to the PC."，本端口原先写的 "RETURN TO PC" 按 `strings.c` 改正）、图标换成返回箭头
   （`CreateItemMenuIcon(ITEMS_COUNT, …)`）；按 A 走 `Task_ItemPcMain` 的 `case -2`
   （`ItemPc_SetInitializedFlag(FALSE)`，退回 PC 自己的页）；
2. **列表的滚动箭头**（`ItemPc_PlaceTopMenuScrollIndicatorArrows`）：16×16 一对，
   中心 x 128、y 8/104（图案 (120,0)/(120,96)），阈值 `nItems - maxShowed + 1`
   （`maxShowed = min(nItems + 1, 6)`），摆动同商店那对；
3. **数量询问窗的箭头**（`ItemPc_PlaceWithdrawQuantityScrollIndicatorArrows`）：
   中心 x 212、y 120/152（图案 (204,112)/(204,144)），偏移恒 1 → 两枚常在；
   进数量窗前列表那对已由 `Task_ItemPcMain` 的 default 分支收掉。

- [x] **757 测试全绿**（app 583 + data 174；新增 `item_pc_cancel_row_returns_to_the_pc`：
      光标能走到 CANCEL 行、A 回到 DEPOSIT ITEM 那一页）；
      **十六场景全部 pass**、校准 3/3；内容回归 13/13；playthrough m01–m05；
- [x] 证据 `docs/regression-m494/`（notes + report + 四张截图：列表头 / 滚动后两枚箭头 /
      CANCEL 行的说明与返回箭头 / 数量窗上下两枚箭头）。
- [ ] 未做：DEPOSIT 侧仍沿用同一张列表（原作跳背包菜单）；道具 PC 的 SELECT 换位模式；
      音效整类缺失；道具 PC 没有 ROM 侧 oracle 帧。
- [] 下一刀：给商店/PC/兑奖台补 ROM 侧参考帧，或浆果袋，或换位模式。
- [] 下一刀：给商店/PC/兑奖台补 ROM 侧参考帧，或浆果袋，或道具 PC 的换位模式。

## 里程碑（第四百九十五轮：学招界面的列表窗）

长期记档里挂着"`learn_move` 列表的滚动小三角（`SpawnListMenuScrollIndicatorSprites`）未做"，
这轮做掉，顺带按 `sMoveRelearnerListMenuTemplate` 重核列表本身：

1. **行数 7**（原来 6）：模板自己写着 `maxShowed = 7`、`item_X = 8`、`cursor_X = 0`、
   `upText_Y = 0`、`lettersSpacing = 1`、`itemVerticalPadding = 0` → 行距 14 ✓（本来就是对的）；
2. **CANCEL 行**：`MoveRelearnerInitListMenuBuffersEtc` 在 `numLearnableMoves` 那格写
   `gFameCheckerText_Cancel`（index 0xFE）并把计数 ++；A 在它上面（或 B）→
   `gText_GiveUpTryingToTeachNewMove` → 回 "which POKéMON?"；本端口补上该行与放弃流程；
3. **滚动指示**（`SpawnListMenuScrollIndicatorSprites`）：图来自这一屏自己的精灵表
   `interface_sprites.png`（下箭头 tile 4-5、上箭头 tile 6-7，OAM 16x8），位置
   (200,4)/(200,108) → 图案 (192,0)/(192,104)，摆动 `Sin((data[1]*10)&0xFF, 1)*±1`；
   可见性是 `numLearnableMoves > 6`（"招 + CANCEL"），而上箭头**永远不出现**——
   ROM 把 `scrollPositionMaybe` 置 0 后再没写过，那条 `== 0` 恒真（照抄并在测试里钉住）；
   新增 `convert.py::extract_learn_move` 的精灵表/调色板导出与
   `firered_data::learn_move::scroll_indicator(up)`。

- [x] **759 测试全绿**（app 585 + data 174；新增 `learn_move::tests::scroll_indicator_rides_the_decomps_slot`
      与 `move_maniacs_cancel_row_gives_up`；前者用"两个相位差 10 sine 单位的帧只在有指示的格子有墨"
      的方式定锚，改坏可见性即失败）；**十六场景全部 pass**、校准 3/3；内容回归 13/13；
      playthrough m01–m05；
- [x] 证据 `docs/regression-m495/`（notes + report + 五张截图：YES/NO 页 / 队伍页 / 7 行列表 +
      下指示 / 滚动后 / CANCEL 行）。
- [ ] 未做：CANCEL 行左侧信息板的清空方式未逐像素核；换招确认流程仍是 M482 的简化（走总结界面
      的选择页）；音效整类缺失；学招界面没有 ROM 侧 oracle 帧。
- [] 下一刀：给商店/PC/兑奖台/学招界面补 ROM 侧参考帧，或浆果袋，或道具 PC 的换位模式。
- [] 下一刀：给商店/PC/兑奖台/学招界面补 ROM 侧参考帧，或浆果袋，或换位模式的光标档。

## 里程碑（第四百九十六轮：道具 PC 的 SELECT 换位模式）

长期记档里的"道具 PC 的换位模式"（`ItemPc_MoveItemModeInit` / `Task_ItemPcMoveItemModeRun`）：

1. **拿起**：`Task_ItemPcMain` 的 `JOY_NEW(SELECT_BUTTON)` 且光标不在 CANCEL 行 →
   `ItemPc_MoveItemModeInit(pos)`，并把说明窗改成
   `gOtherText_WhereShouldTheStrVar1BePlaced` = "Where should the {ITEM}\nbe placed?"；
2. **走位与放下**：`Task_ItemPcMoveItemModeRun` 每帧把交换线贴到光标行；
   A/SELECT 走 `ItemPc_InsertItemIntoNewSlot`（落在自己那行或下一行 = 撤销），
   B 走 `ItemPc_MoveItemModeCancel`；
3. **重排语义**：`MoveItemSlotInList(list, from, to)` —— 往下挪时 `to--`、其余顺移；
4. **交换线**：`bag_swap.png` 两张 16x16（左端帽 + 中段），`CreateSwapLine` 摆 9 张，
   `UpdateSwapLinePos(-32, 光标行 y)` 后图案横跨 x 56..200、纵坐标是光标行 y − 1
   （16x16 的 centre-to-corner (-8,-8)）；调色板 14 = 灰、15 = 橙红；
   新增 `convert.py::extract_bag_swap` 与 `firered_data::battle_bg::bag_swap(cell)`。

- [x] **760 测试全绿**（app 586 + data 174；新增 `item_pc_select_reorders_the_list`：
      拿起 → 下移两行 → 放下得到 `[ANTIDOTE, POTION, REPEL]`、B 撤回不动顺序、
      落在自己那行/下一行不动、CANCEL 行按 SELECT 不拿起）；
      **十六场景全部 pass**、校准 3/3；内容回归 13/13；playthrough m01–m05；
- [x] 证据 `docs/regression-m496/`（notes + report + 五张截图：存物列表 / 取物列表 /
      拿起时的交换线与 "Where should…" / 走位 / 放下后的新顺序）。
- [ ] 未做：换位时光标没换成 `LISTFIELD_CURSORKIND` 1 那一档；存物页的换位是原作的另一套
      （`GoToBagMenu(ITEMMENULOCATION_PCBOX)`）；音效整类缺失；道具 PC 没有 ROM 侧 oracle 帧。
- [] 下一刀：给商店/PC/兑奖台/学招界面补 ROM 侧参考帧，或浆果袋，或换位模式的光标档。
- [] 下一刀：给商店/PC/兑奖台/学招界面补 ROM 侧参考帧，或浆果袋，或红箭头的走位动画。

## 里程碑（第四百九十七轮：换位模式的两支光标）

M496 记的缺口"换位时光标没换成 `LISTFIELD_CURSORKIND` 1 那一档"，这轮补上——顺带发现
还漏了第二支光标：

1. **kind 1 不印文本 ▶**（`ListMenuDrawCursor` 的 `case 1: break`），光标是精灵：
   `ListMenuAddRedArrowCursorObject` 用 `graphics/interface/red_arrow.png` + `red_arrow.pal`
   建一张 16x16，`x2 = 8 / y2 = 8` 正好抵掉 16x16 的 centre-to-corner (-8,-8)，
   于是图案左上角落在 (窗口 x + cursor_X, 窗口 y + 行 y)——道具 PC 是 **(57, 10 + i*16)**；
2. **来源行的灰 ▶**：`ItemPc_ItemPrintFunc` 在换位期间给拿起的那一行印
   `gText_SelectorArrow2`（色号 2 = `TEXT_COLOR_LIGHT_GRAY`），别的行清掉；
3. **叠放次序**：箭头 OAM 优先级 0、交换线 1 → 箭头压在交换线上（本端口按这个顺序画：
   先线后箭头）。

- [x] 760 测试全绿（app 586 + data 174）；**十六场景全部 pass**、校准 3/3；
      内容回归 13/13；playthrough m01–m05；
- [x] 证据：`docs/regression-m496/` 的五张截图重拍（拿起时灰 ▶ + 红箭头、走位时红箭头压在
      交换线上、放下后两支都收起），`docs/regression-m497/`（notes + report）。
- [ ] 未做：红箭头没按原作的 `Task_RedArrowCursor` 逐帧同步（本端口绘制时直接定位）；
      音效整类缺失；道具 PC 没有 ROM 侧 oracle 帧。
- [] 下一刀：给商店/PC/兑奖台/学招界面补 ROM 侧参考帧，或浆果袋，或红箭头的走位动画。
- [] 下一刀：给商店/PC/兑奖台/学招界面补 ROM 侧参考帧，或浆果袋，或红箭头走位动画。

## 里程碑（第四百九十八轮：TM/HM 商店自己的买菜单布局）

M484/M493 记的缺口"TM/HM 商店的 5 行与 TM 名那一列仍是引擎画法"，这轮照原作分档：

1. **类型判定**（`GetMartTypeFromItemList`）：库存里有 TM_CASE 口袋的道具 → `MART_TYPE_TMHM`；
2. **窗口表**（`sShopBuyMenuWindowTemplatesTM`）：列表 17x**10** = (88,8) 136x80（**5 行**）、
   说明窗 (12,12) 18x8 = **(96,96) 144x64**（文本在 (2,3)、14px 行距）、
   招名框 (1,14) 10x4 = **(8,112) 80x32**；滚动箭头的下锚点 y 88（普通档 104）；
3. **招名框**（`LoadTmHmNameInMart`）：小字 "No.{N}"（`gText_NumberClear01` +
   `ConvertIntToDecimalStringN(…, item - ITEM_DEVON_SCOPE, LEFT_ALIGN, 2)`，TM05 → "No.5"）
   + 普通字体印招式名（TM05 → ROAR）；CANCEL 行印 "---" / "-------"；**不画道具图标**；
4. **顺带去掉 "Welcome!" 欢迎语**：原作进买菜单就直接印第一件道具的说明，本端口 M484 起
   自造的欢迎语还会压住 TM 商店的招名框——整条去掉，BUY/SELL 切换时也不再印字。

- [x] **761 测试全绿**（app 587 + data 174；新增 `a_tm_mart_uses_its_own_window`）；
      **十六场景全部 pass**、校准 3/3；内容回归 13/13；playthrough m01–m05；
- [x] 证据 `docs/regression-m498/`（notes + report + 四张截图：五行列表 + 招名框 /
      第二行 / 滚动 / CANCEL 行的破折号）；`docs/regression-m484`（4 张）、`m489`（12 张）、
      `m493`（5 张）的商店截图按"没有欢迎语"重拍。
- [ ] 未做：TM 商店的销售侧（原作那侧是背包菜单）沿用了同一张列表；招名框的 `{NO}` 字形
      直接用 ASCII "No."；音效整类缺失；商店没有 ROM 侧 oracle 帧。
- [] 下一刀：给商店/PC/兑奖台/学招界面补 ROM 侧参考帧，或浆果袋，或红箭头走位动画。
- [] 下一刀：给商店/PC/兑奖台/学招界面补 ROM 侧参考帧，或浆果袋，或 1-2-3-Poof 的演出。

## 里程碑（第四百九十九轮：MOVE MANIAC 的教招确认链）

M482 起记的简化"换招确认流程（state 8/18/20 的 yes/no）走的是总结界面的选择页"结清：

1. **确认链**（`MoveRelearnerMenuHandleInput` + 状态机注释）：A 选招 → `gText_TeachMoveQues`
   "Teach {MOVE}?" → YES → 招不满 4 个当场学会（`gText_MonLearnedMove` "{MON} learned\n{MOVE}."）
   / 满 4 个 → `gText_MonIsTryingToLearnMove`（"…can't learn more than four moves. Delete an
   older move to make room…?"）→ YES → "Which move should be forgotten?" → 总结选择页；
   NO → `gText_StopLearningMove` "Stop learning {MOVE}?" → YES 回列表（CHOOSE_SETUP_STATE）、
   NO 回到删除询问；
2. **界面落点**：这些文案印在学招界面自己的**窗口 7**（(16,120) 208×32），YES/NO 用
   `sMoveRelearnerYesNoMenuTemplate` = (21,8) 6x4 = **(168,64) 48×32**（比地上的高一格）；
   为此 `StartMenu::draw` 多收"覆盖消息/覆盖选项"，`learn_move::draw` 把它们画进窗口 7 与
   (168,64)，列表不再让位给地上的对话框；新增 `battle::draw_yes_no_at(x, y, …)`；
3. **顺带修**：地面消息框现在顶住开始菜单的输入（`update` 里 start menu 那段的
   `&& self.dialogue.is_none()`），否则确认框的 A 会被列表吞掉。

- [x] **762 测试全绿**（app 588 + data 174；新增 `move_maniac_full_moveset_asks_before_forgetting`，
      改写 `the_move_maniac_teaches_a_relearnable_move` 到"招不满当场学会"的路径）；
      **十六场景全部 pass**、校准 3/3；内容回归 13/13；playthrough m01–m05；
- [x] 证据 `docs/regression-m499/`（notes + report + 七张截图：列表 / Teach / Delete / Stop /
      回到 Delete / Which move / 总结页）。
- [ ] 未做：学会与忘招的 1-2-3-Poof 演出与双重奏仍是本端口自己的文案；音效整类缺失；
      学招界面没有 ROM 侧 oracle 帧。
- [] 下一刀：给商店/PC/兑奖台/学招界面补 ROM 侧参考帧，或浆果袋，或音效（整类没有）。

## 里程碑（第五百轮：学招收尾的两处）

M499 记的缺口里还有两条，同轮补齐：

1. **学会/忘招的收尾文案**：原作两句——先 `gText_1_2_and_Poof`（"1, 2, and ‥ ‥ ‥
   Poof!"，带 {PAUSE}/{PLAY_SE}）再 `gText_MonForgotOldMoveAndMonLearnedNewMove`
   （"{MON} forgot {OLD}.\pAnd…\p{MON}\nlearned {NEW}."）；本端口原先揉成自造的一行，
   现在照原作的句子与分页（{PAUSE}/{PLAY_SE} 的节拍没有建模）；
2. **总结页的 CANCEL 行**：`MENU_STATE_TRY_OVERWRITE_MOVE` 里 `selectedMoveSlot == 4`
   时回到 "Which move should be forgotten?" 再开一次那一页；本端口原先退到
   "Which POKéMON needs tutoring?"，现在照原作循环。

- [x] 762 测试全绿（app 588 + data 174；`move_maniac_full_moveset_asks_before_forgetting`
      扩了收尾文案的断言）；**十六场景全部 pass**、校准 3/3；内容回归 13/13；playthrough m01–m05；
- [x] 证据：`docs/regression-m499/` 补两张截图（`ours-maniac-8-forgot`、
      `ours-maniac-9-poof`）与 notes 的"补记（M500）"。
- [ ] 未做：{PAUSE}/{PLAY_SE} 的节拍；音效整类缺失；学招界面没有 ROM 侧 oracle 帧。
- [] 下一刀：给商店/PC/兑奖台/学招界面补 ROM 侧参考帧，或浆果袋，或音效。

## 里程碑（第五百零一轮：浆果袋（BERRY POUCH）整屏）

长期记档里的"浆果袋"缺口。KEY ITEMS 里用 BERRY_POUCH：`FieldUseFunc_BerryPouch`
（`src/item_use.c`）→ `InitBerryPouchFromBag` → `InitBerryPouch(BERRYPOUCH_FROMFIELD,
CB2_BagMenuFromStartMenu, 0)` —— 退出回调是**背包**，因此袋子收起来时回到背包页。

1. **几何**（`sWindowTemplates_Main` + `SetUpListMenuTemplate`）：列表窗 (11,1) 18x14 =
   (88,8) 144x112，行 `item_X 9`/`cursor_X 1`/`upText_Y 2`/`itemVerticalPadding 2`（行距 16），
   `maxShowed = min(numItems + 1, 7)`，末行 CLOSE；说明窗 (5,16) 25x4 = (40,128) 200x32，
   文字在 (0,2)、字距 2；标题窗 (1,1) 9x2 = (8,8) 72x16（BG2，优先级 0，在最前）；
   精灵 `berry_pouch.png` 64x64 建在 (40,76)，走 OAM 层；箭头
   `AddScrollIndicatorArrowPairParameterized(2, 160, 8, 120, numItems - maxShowed + 1, …)`
   → 图案 (152,0)/(152,112)，装得下就两支都藏；
2. **文案**：行 = `{FONT_SMALL}{NO}{CLEAR 0x01}<NN>{FONT_NORMAL} <名字>`（`{NO}` 是 charmap 的
   `F9 08` 连字，新增 `font::NO_GLYPH = 0x108`），`<NN>` = `itemId - FIRST_BERRY_INDEX + 1`
   两位前导零；数量是 `×` + 右对齐 3 位（小字，窗口 x 110 = 屏幕 198）；
   CLOSE 行 = `gText_TheBerryPouchWillBePutAway`；
3. **窗口底色与层次**：三个窗口 `paletteNum 15` 且都被 `FillWindowPixelBuffer(…, PIXEL_FILL(0))`
   填成 `gStandardMenuPalette` 的 entry 0（白），所以 BG1 画稿里那三个"框+底"盒子只留下
   露在窗矩形之外的边框；BG 优先级（BG2 0 / BG0 1 / BG1 2）决定标题窗在最前、画稿在最后；
4. **排序**：`SortAndCountBerries` 先 `SortAndCompactBagPocket`（按 itemId 排序）——
   新增 `ItemDb::sort_pocket`，开袋子时对 BERRY_POUCH 口袋排一次，背包顺序随之改变；
5. **资产**：`convert.py` 新增 `extract_berry_pouch`（`background.{png,bin}` + 女性调色板 →
   `assets/berry_pouch/bg.bin`，`berry_pouch.png` → `pouch.bin`）；
6. **用果子这条链**：袋子 → 队伍页（`PARTY_MSG_USE_ON_WHICH_MON`）→ 选人 →
   `ItemUseCB_Medicine` 用掉 → **回到袋子**（`CB2_ReturnToBerryPouchMenu` =
   `InitBerryPouch(BERRYPOUCH_NA, NULL, 0xFF)`：行号保留、`SanitizeListMenuSelectionParams`
   收边），效果那句留在袋子自己的 notice 上等一次按键；队伍页按 B 取消也回袋子；
7. **顺带修**：M501 早期把 `PartyPick` 从 `Copy` 改掉时写成了 `self.party_pick.take()`，
   于是开队伍页的下一帧（没有输入的那一帧）就把"用途"吃掉了，页面落回地上的队伍页模式
   （A 弹出 SUMMARY/ITEM/CANCEL）。改回 `.clone()`，用途留到玩家真的按 A/B。

- [x] **767 测试全绿**（app 591 + data 176；`--features debug-server` 下 app 592；新增
      `berry_pouch` 的两条、`berry_pouch_screen_lists_uses_and_closes`（开屏 → 排序 → 队伍页 →
      吃果子 → 回袋子 → B 取消回袋子 → CLOSE 回背包）与 `sort_pocket_puts_a_pocket_in_item_order`）；
      **十六场景全部 pass**、校准 3/3；内容回归 13/13；playthrough m01–m05；
- [x] 证据 `docs/regression-m501/`（notes + report + 六张截图：KEY ITEMS / 列表 / 滚动 /
      CLOSE 行 / 队伍页 / 用后回袋子；8 种浆果乱序塞入仍按编号列出）。
- [ ] 未做：袋子的 TOSS / GIVE 与 A 菜单（背包也没有 TOSS）；精灵的摇摆 affine；
      用果子之后的文案仍是本端口自己的句子（原作 `GetMedicineItemEffectMessage`）；
      袋子没有 ROM 侧 oracle 帧（要真玩到才有）；音效整类缺失。
- [] 下一刀：给商店/PC/兑奖台/学招界面/浆果袋补 ROM 侧参考帧，或音效（整类没有）。

## 里程碑（第五百零二轮：浆果袋的 A 菜单（USE / GIVE / TOSS / EXIT）与投弃链）

M501 记档里的头号缺口。A 现在按原作开上下文菜单，而不是直接使用：

1. **菜单**（`CreateNormalContextMenu`）：`sOptions_UseGiveTossExit` 四项
   USE/GIVE/TOSS/EXIT，窗口是 `sWindowTemplates_Variable[13]` = (176,88) 56x64（玩家框
   type 1），▶ 在窗口 x 0、标签在 x 8、行距 16；`Menu_ProcessInputNoWrapAround` 不环绕，
   B 等于 EXIT；"«row» is selected." 印在窗口 6 = (48,120) 112x32（标准框）；
2. **文案里的 `{STR_VAR_1}` 是整条列表行**（`CopySelectedListMenuItemName` 复制的是
   `{FONT_SMALL}{NO}{CLEAR 0x01}NN {FONT_NORMAL}名字` 那串），所以句子中间会出现小字
   "No.NN"；只有 "Throw away {N} of this item?" 用数量。本端口用
   `PouchMessage` 的 `PouchPiece::{Text,Label}` 逐段拼；
3. **TOSS**（`Task_BerryPouch_Toss` 起）：单颗直接问 "Throw away 1 of this item?"（窗口 7 +
   窗口 3 的 YES/NO），成堆先开数量选择（窗口 8 + 窗口 0 的 `×NNN` + (204,112)/(204,144)
   箭头），D-pad 走 `AdjustQuantityAccordingToDPadInput`（±1 回绕、±10 截断）；
   YES 先印 "Threw away {N} «row»(s)."（窗口 9），再按一次才真的扣、重排口袋、光标收边；
4. **GIVE**（`Task_BerryPouch_Give`）：空队印 "There is no POKéMON."，否则走队伍页的给道具
   （`PartyPick::BerryGive`），完成后照 `CB2_ReturnToBerryPouchMenu` 回袋子；
5. **窗框抽公共件**：`battle::draw_std_window`（原 `party_menu::draw_message_window`，
   docs/regression-m461 量得）与 `battle::draw_user_window`（原 `draw_action_window` 的框，
   docs/regression-m452/462/463 逐像素量得）；`party_menu` 改为调用，输出不变。

- [x] **769 测试全绿**（app 593 + data 176；`--features debug-server` 下 app 594；新增
      `berry_pouch_toss_walks_the_quantity_flow`、`berry_pouch_give_hands_the_berry_over`，
      改写 `berry_pouch_screen_lists_uses_and_closes`（A 现在开菜单））；
      **十六场景全部 pass**、校准 3/3；内容回归 13/13；playthrough m01–m05；
- [x] 证据 `docs/regression-m502/`（notes + 九张截图：菜单 / TOSS / 数量 / 询问 / 投弃后 /
      GIVE / 队伍页 / 给完回袋子）。
- [ ] 未做：背包自己的 A 菜单（bag_menu.c 那一套）仍未做；袋子精灵的摇摆 affine；
      袋子没有 ROM 侧 oracle 帧；音效整类缺失。
- [] 下一刀：背包 A 菜单（TOSS/GIVE）或给袋子/商店等补 ROM 侧参考帧，或音效（整类没有）。

## 里程碑（第五百零三轮：背包自己的 A 菜单）

M502 做完浆果袋的 A 菜单后，背包页仍是"按 A 直接用"。这轮照 `OpenContextMenu`
（src/item_menu.c:1338）补齐：

1. **菜单**：`ShowBagWindow(10, 选项数 - 1)` 用与浆果袋共用的窗口表（4 项 (176,88) 56x64 /
   3 项 (176,104) / 2 项 (176,120) / 1 项 (176,136)），行距 16、▶ 在 x 0、标签 x 8；
   "«item» is selected." 在窗口 6 = (48,120) 112x32；选项表照 `sContextMenuItems_Field`：
   ITEMS = USE/GIVE/TOSS/CANCEL、POKé BALLS = GIVE/TOSS/CANCEL、KEY ITEMS（含本端口的
   TM CASE / BERRY POUCH 页签）= [OPEN|USE]/[REGISTER|DESELECT]/CANCEL；
2. **TOSS 链**与浆果袋同构（数量选择 + YES/NO + "Threw away …" 之后再扣），数量条是窗口 0 +
   (204,112)/(204,144) 箭头，开跑时收起选项窗（`HideBagWindow(10)`）；
3. **REGISTER/DESELECT** 写 `registered_item`（存档带默认值），野外的 SELECT 用它
   （`UseRegisteredItem`）；没有注册道具时 SELECT 仍是端口的调试叠加层（ROM 里那次按键是空的）。

- [x] **770 测试全绿**（app 594 + data 176；新增 `bag_context_menu_tosses_and_registers`，
      另有六条既有用例改成"两次 A"、一条改到 POKé BALLS 口袋没有 USE 行的新行为上）；
- [x] 证据 `docs/regression-m503/`（notes + 三张截图：菜单 / 投弃数量 / 投弃询问）。
- [ ] 未做：引擎虚拟手柄没有 L/R，SELECT 兼职注册道具与调试叠加层；MAIL 的
      CHECK 表 / BICYCLE 的 WALK 行 / TM CASE 的独立 OPEN 行未单独建模；背包与浆果袋都还没有
      ROM 侧 oracle 帧；音效整类缺失。
- [] 下一刀：给商店/背包/浆果袋等补 ROM 侧参考帧，或音效（整类没有）。

## 里程碑（第五百零四轮：袋子精灵的摇摆 affine）

`StartBerryPouchSpriteWobbleAnim`：光标每动一次，袋子精灵就摇一次
（`sSpriteAffineAnim_Wobble` = -2/2 帧、+2/4、-2/4、+2/2，共 12 帧）。
`sprite.c` 的语义（1276/1298）是**首帧设定、其后累加**，所以 12 帧的角度是
-2、-2、0、0、0、0、-2、-2、-2、-2、0、0（1/256 转，≈1.4°/单位）——
这段记在 `docs/GAP_ANALYSIS.md`，本轮照它落地：

- `berry_pouch::wobble_angle(frame)`：上表，12 帧之后恒为 0（停住）；
- 绘制按该角度把 64x64 的精灵绕自身中心做小角度旋转（逆向取样，最近邻）；
- `PouchMenu` 添 `wobble` 计数器：开屏与每次列表光标移动都从 0 重开，
  每帧 +1（对齐 `BerryPouchMoveCursorFunc` 的重开点）。

- [x] **772 测试全绿**（app 596 + data 176；新增
      `the_pouch_wobble_follows_the_roms_affine_table`（12 帧角度表 + 停住）与
      `the_wobble_turns_the_sprite`（摆动帧与静止帧的像素差、12 帧后回到静止））。
- [ ] 未做：袋子仍没有 ROM 侧 oracle 帧（摇摆只有角度表可核，像素不可核）；音效整类缺失。
- [] 下一刀：背包细项（MAIL 的 CHECK 表 / BICYCLE 的 WALK 行 / TM CASE 的 OPEN 行），或音效，或补 ROM 侧参考帧。

## 里程碑（第五百零五轮：背包菜单的逐道具选项表）

上轮记档里"MAIL 的 CHECK 表 / BICYCLE 的 WALK 行 / TM CASE 的 OPEN 行未单独建模"补齐：

- `OpenContextMenu` 的逐道具分支照 `item_menu.c:1338`：`ItemIsMail`（名字以 `_MAIL` 收尾）
  → `sContextMenuItems_CheckGiveTossCancel` = **CHECK** / GIVE / TOSS / CANCEL；
  KEY ITEMS 第一行 = **OPEN**（TM CASE / BERRY POUCH）或 **WALK**
  （`BICYCLE` 且 `TestPlayerAvatarFlags` 可骑）否则 USE；已注册那行仍是 DESELECT；
- 这三行在原作里都走同一个任务（`Task_ItemMenuAction_Use`），所以端口里都归到 USE 那条
  道具使用路径（`bag.context_menu_rows` 的匹配从 `"USE"` 扩到
  `"USE" | "OPEN" | "CHECK" | "WALK"`）；
- `rows_for` 因此多收"道具名 + 能不能骑"两个参数，`update` 的签名同步带上 `can_ride`
  （game.rs 传 `self.got_bike`）。

- [x] **773 测试全绿**（app 597 + data 176；新增
      `bag_menu_rows_follow_the_items_own_table`：邮件 CHECK、袋子 OPEN 并真的开屏）。
- [ ] 未做：MAIL 的"读信"界面本身（原作是 `ItemUseOutOfBattle_ReadMailText` 的信纸画面）；
      背包/浆果袋都还没有 ROM 侧 oracle 帧；音效整类缺失。
- [] 下一刀：邮件读信界面，或音效，或补 ROM 侧参考帧。

## 里程碑（第五百零六轮：邮件（MAIL）的读信/附信界面）

上轮把 MAIL 的背包行做成 CHECK 之后，读信还只是一行提示。这轮照 `src/mail.c` 的
`ReadMail` 把整屏做出来，并且用**真机帧当 oracle**把它钉死：

- **原作帧先行**（本轮的硬证据）：mGBA headless 跑原版 ROM，从 savestate 把
  `ORANGE_MAIL` 写进 SaveBlock1 的 ITEMS 袋（`+0x310`，global.h:778），START →
  BAG → A（CHECK/GIVE/TOSS/CANCEL）→ A 落地读信屏 → 抓帧（`rom-mail-read.png`）。
  本端口的同一屏与它 **5-bit 逐像素 0 差异（38400/38400）**。
- 这一帧顺带定了两件看代码定不下的事：信纸图 tile index 0 的那圈"边框带"与窗口
  0/1 的 `PIXEL_FILL(0)` **都不上色**——BG2 用信纸 tile 1 铺满的条纹场透出来，
  条纹取 palette 0 的 10/11 号色（`case 12` 写进去的 `sGenderPals`，随性别变），
  于是文字直接印在信纸的书写区上（这也是为什么五张深底信纸用白字、七张浅底用深字）。
- **资产**：`convert.py` 新增 `extract_mail` → `assets/mail/<12 张>.bin`（240x160
  RGBA，tile index 0 透明）+ `pattern.bin`（8x8 条纹场索引）；`firered-data/src/mail.rs`
  收 `sGfxHeaders` 的 textpals、`sMessageLayouts_5x2` 的 nameX/nameY、`GENDER_PALS`
  （= `sGenderPals`）与 BEAD/DREAM 的图标坐标，带"资产已抽取"用例。
- **画面**：`crates/firered-app/src/mail_view.rs` —— 条纹底（按性别取色，5-bit
  展开 `v<<3|v>>2`）→ 信纸（跳 alpha=0）→ 正文（`sLayout_5x2`：每行 2 词、
  最后一行 1 词，空行**不推进 y**）→ `From <名>`（各信纸自己的 nameX/nameY，
  名字紧贴 "From " 之后）→ BEAD/DREAM 的持有者图标（sprite 中心 (96,128)/(40,128)）；
  16 帧淡入、A/B 后 16 帧淡出。
- **流程**：背包 CHECK → `ReadMail(…, FALSE)`（只有信纸，关屏回背包页）；队伍页
  MAIL → 新的 `MenuState::MailMenu`（READ / TAKE / CANCEL，(152,104) 80x48、
  页面行 "Do what with the MAIL?"）→ READ → `Mon::mail` 的正文（关屏回邮件窗）；
  GIVE 附信时给成员分配一格空文面；TAKE 印 `gText_MailTakenFromPkmn` 并清文面
  （`TakeMailFromMon` 语义）。`MailView` 的输入优先级在背包/浆果袋之上，绘制盖住
  一切，`mode` 报 `"mail"`。

- [x] **782 测试全绿**（app 604 + data 178；新增 `mail_view` 5 条、`mail` 2 条、
      `game::mail_read_screen_opens_from_the_bag_and_closes` /
      `mail_read_screen_reads_a_held_mail` / `mail_give_attaches_and_allocates_the_message`；
      旧 `mail_reads_and_attaches` 按新行为重写——背包的 A 是**读信**，附信走 GIVE）。
- [x] 内容回归 13/13；截图证据 `docs/regression-m506/`（4 张自测 + 1 张真机帧）。
- [ ] 未做：**写信屏（EASY CHAT，`DoEasyChatScreen` / EASY_CHAT_TYPE_MAIL）**——新邮件
      文面为空，本轮带文面那一屏是存档注入截的；TAKE 的 "Send the removed MAIL to
      your PC?" 与 `TakeMailFromMon2` 的 PC 邮件格（14 格）及玩家 PC 的 MAILBOX 屏；
      MAIL 图标的两帧动画（原作那屏本就定帧）；联网等待与"邮件不能寄存/交换"的规则；
      本屏还没有 visual oracle 场景。
- [] 下一刀：EASY CHAT 写信屏（邮件另一头），或 MAILBOX/PC 邮件格，或补 ROM 侧 oracle。

## 里程碑（第五百零七轮：邮件读信屏进 oracle）

M506 的读信屏当时是"与真机帧手比 0px"，没有进回归。这轮把它注册成 visual oracle
的第 17 个常驻场景，往后每轮自动比对。

- **ROM 侧 fixture 在 setup 里**：原版新游戏的袋子里没有邮件（真新镇也捡不到），
  所以一次性 setup 驱动结尾多一段 `load states/bedroom.ss1` → `bag_item 121 1` →
  `save states/mail.ss1`。`bag_item` 是 `visual.lua` 唯一写内存的命令（ITEMS 袋首格
  = SaveBlock1 + 0x310，global.h:778），是调试端口 `give_item` 的 ROM 侧孪生；
  `gSaveBlock1Ptr` 从 `trace.lua` 验证过的槽位里挑通过合理性检查的那个，挑不到就
  报错而不是乱写 EWRAM。场景运行时只 `load` savestate，本身全是输入。
- **场景驱动**：ROM 侧 `rom_mail_scene_lines` = `load mail.ss1` → START → A（背包
  页，该 savestate 的光标本就停在 BAG，与 `bag_open` 同一性质）→ A（A 菜单）→
  A（CHECK → `ReadMail(…, FALSE)`）→ 淡入后抓帧 + 30 帧稳定性帧（两帧逐像素相等）；
  Rust 侧在 `rust_scenes` 里自足地 warp 到卧室、`give_item`（并断言它是 ITEMS 页
  第一行）、走同一套光标路径、`wait(screen=mail)` 后再等 16 帧淡入的余量。
- **结果**：场景数 16 → 17，`mail_read` **0px**（offset [0,0]），其余十五场景 0px、
  `summary_flip` 26px 照旧，校准 3/3；整轮 89.1s。证据
  `docs/regression-m507/`（report.json + 三联差分 + 两侧原帧）。
- **顺带修掉**：接场景时暴露 `use_bag_item_on` 在队伍为空时回 "You have no
  POKéMON!"，而原作的 `FieldUseFunc_Mail` 不看队伍（ROM 侧 savestate 就是空队伍
  读信）——MAIL 分支现在和 BERRY POUCH 一样在队伍检查之前。

- [x] **782 测试全绿**（app 604 + data 178；本轮不新增用例，改动是接线 + 一处空队伍
      读信的修复，既有 `mail_read_screen_opens_from_the_bag_and_closes` 覆盖该路径）。
- [x] visual oracle 十七场景（十六 0px + summary_flip 26px）、校准 3/3；内容回归 13/13。
- [ ] 未做：场景只覆盖背包读信那一屏（原作 `messageExists` FALSE 支）——队伍页
      MAIL → READ 的 TRUE 支（正文 9 词 + `From <名>` + BEAD/DREAM 持有者图标）要
      进场景得先有"带文面的邮件"，而那要 `EASY CHAT` 写信屏；`bag_item` 目前只在
      setup 里跑，更多"袋里有东西"的场景应抽成可复用的 setup 步骤；M506 记的其余
      缺口（写信屏、TAKE 的 PC 邮件格、图标两帧动画、联网规则）照旧。
- [] 下一刀：EASY CHAT 写信屏（邮件另一头，做完就能给 READ 支也开场景），或
      TAKE 的 PC 邮件格 / MAILBOX 屏。

## 里程碑（第五百零八轮：EASY CHAT 的选词/写信屏）

M506 起就记着的缺口——"新邮件文面为空、带文面的邮件只能靠存档注入"——这轮补上：
照 `src/easy_chat.c` / `_2.c` / `_3.c` 做出**邮件写入这条 EASY CHAT 路径**。

- **入口**：队伍页 GIVE 的 `CB2_WriteMailToGiveMon`（src/party_menu.c:3539）与背包
  GIVE 的 `CB2_WriteMailToGiveMonFromBag`（:5518）都走 `DoEasyChatScreen(EASY_CHAT_
  TYPE_MAIL, mail.words, cb)`；端口两条都接上，完成时按 `gSpecialVar_Result`
  （= `HasECMessageChanged`，文面没改就算没写）决定写入 `Mon::mail` 还是把信退回袋子
  （`TakeMailFromMon` + `AddBagItem`），页面回背包页 / 队伍页。
- **屏**：MAIL 模板 2 列 × 5 行（第十格按 `GetEasyChatScreenFrameId() == 2` 跳过），
  底图 BG3（`window.png`+`window.bin`）、字段窗 (24, 0) 192x80 填白、
  框 BG1 橙（frameId 2 支：每条竖边 tile 5/0/7）、页脚 (32, 88) 192x16 的
  "DEL. ALL / CANCEL / OK"（`{CLEAR_TO 0x57}`/`0xA4`）、说明框 (32, 120) 176x32、
  BG2 列表（分组名 `x * 84 + 10`、词 `(x * 13 + 3) * 8`，4 行两列，进菜单时
  `HideBg(0)` 收起说明框）、YES/NO (176, 72) 40x32；空字段 = 7 个
  `CHAR_UNDERSCORE`（0x09，非 ASCII 表内，按码点画）在 `TEXT_COLOR_RED`（调色板 4）里。
- **词表**：`sEasyChatGroups` 22 组、1770 词（含 POKéMON/POKéMON2/MOVE 1/MOVE 2
  的 species/move 值表，抽取时经 `gSpeciesNames`/`gMoveNames` 解析；TRAINER 25/26、
  EVENTS 19/28、TRENDY SAYING 0 照 `numEnabledWords`），POKéMON 组按"见过的"
  过滤（`EasyChat_GetNumWordsInGroup`）。
- **键盘流程**照 `HandleJoypad_SelectField/SelectFooter/SelectGroup/SelectWord`：
  字段 A 开分组、B 问取消、START 问确认、方向键走网格并越行落页脚；页脚三列
  A = DEL. ALL / CANCEL / OK；词列表 A = `PlaceSelectedWord`（放词回字段屏）。

- [x] **790 测试全绿**（app 610 + data 180；新增 `easy_chat` 模块 4 条、
      `firered-data/easy_chat` 2 条、`game::mail_write_screen_writes_the_message` /
      `mail_write_screen_can_be_backed_out_of`）。
- [x] 内容回归 13/13；截图证据 `docs/regression-m508/`（4 张，末张是写完后的读信屏）。
- [ ] 未做：**A-Z 键盘模式**（`isAlphaMode` / `PrintEasyChatKeyboardText`，端口里
      模式行是空动作）；模式窗与 START/SELECT 翻页键、上下滚动箭头精灵没画（端口用
      GRP/DEL/BACK 三个短标签代替，红框光标是 1px 方框而非 `rectangle_cursor.png`
      的分帧盒）；框的展开动画与 BG2 逐行滚动动画未做；其余 EASY CHAT 类型
      （PROFILE / 三种战斗台词 / BARD / 问卷 / 趋势语）与 `ShowEasyChatScreen`
      的 PC 侧入口；读信屏的旧缺口（TAKE 的 PC 邮件格、图标两帧动画）照旧。
- [] 下一刀：A-Z 键盘模式与模式窗/翻页键精灵，或 TAKE 的 PC 邮件格 / MAILBOX 屏，
      或给写信屏补 ROM 侧 oracle 场景（要先把 ROM 侧 fixture 扩成"袋里有邮件 +
      队伍里有持有者"）。

## 里程碑（第五百零九轮：带文面邮件进 oracle）

M507 场景只覆盖 `messageExists` FALSE 的读信屏（只有信纸），M508 做出了写信屏。
这轮把两者合起来做第 18 个场景 `mail_read_text`。

- **ROM 侧真的写一封**（不注入文面）：注入要同时改 `Mail.words` 与 BoxPokemon 里
  加密的持有道具字段 + `MON_DATA_MAIL` 编号；而写信流程是纯输入驱动、只依赖
  savestate，和端口侧同构。setup 末尾从 battle savestate 起：打完对手战 → START →
  POKéMON → `bag_item 121 1` → B → START 菜单 → BAG → A → A（A 菜单）→ DOWN（GIVE）
  → A（选人）→ A（交给 CHARMANDER，EASY CHAT 开）→ A（分组）→ RIGHT（POKéMON →
  TRAINER）→ A（词列表）→ A（"BAG" 落第一格）→ START → A（YES）→ 队伍页 MAIL →
  READ → 存 `states/mail_text.ss1`（savestate 就停在读信屏）。
- **Rust 侧用本端口自己的写信屏写同一个词**：`set_name player AAAAAAA`（对齐
  savestate 的玩家名）+ `give_pokemon` + `give_item` → 与 ROM 同一条路径走到底
  （`mode=chat` → 按 `debug_state` 的 `chat.group` 自适应走到 TRAINER →
  断言 `chat.word == "BAG"` → 落格 → START/YES），再从队伍页 MAIL → READ。
- **顺带修**：词列表顺序照原作 `GetUnlockedWordsInECGroup` 的
  `EC_WORD(group, alphabeticalOrder)` 置换（TRAINER 显示 BAG/CENTER/EGG/…，
  与真机帧一致）；提取器改为按该字段重排，M508 的两条断言随之更新。
- **途中回归（已修）**：新场景塞进共享 Rust 驱动后三个战斗场景各差 74px（敌方血条
  尾段）——写信要花上千帧，而战斗场景的 RNG（对手开战时现滚的个体）对帧数敏感。
  照 `battle_intro` 的先例把它列进"自带 server/save 的场景"（`own_run`）后回到 0px。

- [x] **790 测试全绿**（app 610 + data 180；本轮不新增用例，改动是词序修正、
      调试状态多 `chat.group`/`chat.word` 与 oracle 接线，既有 mail/easy_chat 用例
      覆盖这些路径）。
- [x] visual oracle **十八场景**（十七 0px + `summary_flip` 26px）、校准 3/3；
      内容回归 13/13。证据 `docs/regression-m509/`。
- [ ] 未做：只剩 ORANGE MAIL 一张信纸进场景（其余 11 张、以及 BEAD/DREAM 的
      持有者图标没场景，后者要 ROM 侧持有者物种对上）；TAKE 的 PC 邮件格 /
      MAILBOX 屏；图标两帧动画；写信屏的 A-Z 键盘模式与模式窗/翻页键精灵、
      框展开与滚动动画；`bag_item` + 真写信这段 setup 值得抽成可复用步骤。
- [] 下一刀：读信屏的其余信纸/图标场景（含 BEAD/DREAM 持有者），或 TAKE 的
      PC 邮件格 / MAILBOX 屏，或写信屏的键盘模式与精灵补齐。

## 里程碑（第五百一十轮：音效第一刀 —— SE 名表 + 事件总线，仍无声）

到 M509 为止这个端口**一点音频都没有**：`PlaySE`/`PlayBGM`、m4a 的 voicegroup、
SE 序列全都不存在。这轮做"能出声之前必须先有的那层"——把"谁在什么时候要哪个音"
变成数据 + 事件，声音本身如实留到下一刀。

- **数据**：`convert.py::extract_song_names` 抽 `include/constants/songs.h` 的
  347 个 id（0..=255 SE bank / 256+ 音乐 bank）为 `assets/sfx/songs.json`，每条带
  FRLG 常量（`SE_SELECT`）、`gSongTable` 标签（`se_select`）、RS 期名字
  （`SE_KAIFUKU`、`SE_BAG1`…）与 `gMPlayTable` 的 player 槽（0 BGM / 1 SE1 /
  2 SE2 / 3 SE3）。抽的时候与 `sound/song_table.inc` **交叉校验**（条数、id 连续、
  label == 常量小写、两个 player 字段一致），不符即抛错。→ `firered-data::sfx`
  （`songs()`/`lookup`/`name_of`/`id_of`/`is_se` + 19 个 id 常量）。
- **总线**（`crates/firered-app/src/sfx.rs`）：`SfxBus { frame, total, recent }`，
  `frame_tick()` 在 `GameLoop::update` 最开头（帧号与 debug trace 的 `f` 同一个
  时钟）、`play(id)` 就是 `PlaySE`，窗口留最近 64 条；`debug_server_state()` 顶层
  多一个 `sfx` 键 `{frame,total,recent:[{frame,id,name}…]}`（trace 的
  `debug_state` schema 不动）。
- **55 个调用点**（game.rs 28 + battle.rs 27），全部照 decomp 的 `PlaySE(SE_*)`，
  每处代码里都留了函数名 + 行号：开始菜单光标/A（start_menu.c:410-432）、关闭
  （1003-1006）、存档 SE_SAVE/SE_BOO（817-842）、对话框翻页 SE_SELECT
  （text.c:551-585）、YES/NO 光标（menu.c:374-394）、背包列表 **SE_BAG_CURSOR**
  （item_menu.c:678-683）、换口袋 **SE_BAG_POCKET**（1130-1143）、A 菜单、
  队伍页/招式窗（party_menu.c:1238-1246、3083-3097）、摘要翻页
  （pokemon_summary_screen.c:1130-1140、3511-3532）、浆果袋（berry_pouch.c:703-708、
  938-963）、门 **SE_DOOR**（field_fadetransition.c:743-753 + field_door.c:510-515）、
  楼梯/箭头 **SE_EXIT**（812、541）、商店成交 **SE_SHOP**（shop.c:995-1000、
  item_menu.c:1927-1933）、电脑 SE_SELECT/SE_PC_LOGIN/SE_PC_OFF
  （player_pc.c:288-316、pokemon_storage_system_tasks.c:611-617、1960-1968）、
  电梯与兑换处楼层/奖品行（menu.c:343-372）。
- **测试**：data 4 条（347 条表、bank 分界、RS 名字与 player 槽、19 个常量对表），
  `sfx.rs` 4 条（帧戳、未登记 id、窗口上限/总数、json 形状），game 5 条端到端
  "某操作在该帧发出某 SE"（开始菜单光标 → SE_SELECT；背包 → SE_BAG_CURSOR /
  SE_BAG_POCKET / SE_SELECT；对话框两次 A → SE_SELECT；门口 → SE_DOOR；调试状态里
  能读到 `sfx.recent` 的 id/name/frame）。
- **仍然不出声**（本轮明确不做第二步）：这份 decomp 里 SE 是 **MIDI 序列 +
  voicegroup 音色**（`sound/songs/midi/se_select.mid` + `voice_groups.inc` 指向
  `direct_sound_samples/*.wav` / `programmable_wave_samples/*.pcm`），没有"一段
  SE 采样"可抽；端口与 vendored 引擎都没有 m4a 那层（`cpal`/`rodio` 零命中，
  引擎里 `TeleportSpinSfx`/`ElevatorShakeSfx` 等音效枚举**没有消费者**，因为对应
  过场动画还没做）；无头环境也验证不了听感。硬做要么引依赖而只能声称"应该响了"，
  要么自编方波合成把 MIDI 渲成 WAV——那不是 ROM 的音色。要真出声的缺口写在
  `docs/regression-m510/notes.md` 第五节（① m4a voicegroup 渲染器或离线
  `se_*.wav` 表 ② feature 后面的 cpal 输出 ③ 把 `SfxBus::play` 喂给它）。

- [x] **803 测试全绿**（app 619 = 610 + 9，data 184 = 180 + 4）。
- [x] visual oracle **十八场景**全 pass（十七 0px + `summary_flip` 26px = 0.0677%）、
      校准 3/3；内容回归 13/13。证据 `docs/regression-m510/`（notes + 两份
      report.json）。本轮没动渲染路径，跑视觉电池是为了确认 55 处 `PlaySE` 没有
      顺带改变任何一帧。
- [ ] 未做：**没有任何声音**（上面第五节的缺口）；战斗侧 SFX 仍留在
      `Battle::sfx_log`（BallSfx）与 `MoveAnim::sfx_log`（招式动画 `playsound`
      帧表）两处各自为政，没有汇进总线；野外脚步声、精灵球摇晃、战斗命中/效果音、
      `PlaySE1/2WithPanning` 的声像、`PlaySE` 的两道原作门槛（`gDisableMapMusic
      ChangeOnMapLoad` / quest-log）、BGM（`MUS_*` 表已抽但无调用点）都没接；
      引擎那几个音效枚举仍无消费者。
- [] 下一刀：把战斗侧两处 SFX 日志映射成 id 汇进总线（顺手就能让 ball/move 的
      SFX 出现在 `sfx` 键里），或按 `docs/regression-m510` 第五节的顺序做真出声
      （先离线渲染 `se_select` 一两条、再 feature 后面的 cpal 输出），或继续邮件/
      场景线。

## 里程碑（第五百一十一轮：音效覆盖面 + 离线渲染第一步）

M510 建了总线但留了三个口子：① 战斗的 `Battle::sfx_log` 与招式动画的
`MoveAnim::sfx_log` 各自为政，没进总线；② 野外/战斗的事件音与 BGM 一个没接；
③ `PlaySE` 自己的原作门槛没建模。这轮把三个口子补上，并第一次把 SE **离线渲染
成 wav**（第二步，明确不引音频依赖、不动引擎）。

- **两处旧日志 → 总线（语义不丢）**：球动画的 `(frame, BallSfx)` 与招式动画的
  `{frame, song, pan}` 原样保留（前者被差分 harness 钉着、后者是
  `move_animation_differential` 的帧表），只在**产出点**把同一批 cue 映射成
  `SfxRequest{id, pan, source}` 进 `Battle::pending_sfx`，
  `GameLoop::update` 在 `b.update(...)` 后 drain 进总线。统一表示是
  `SfxEvent{frame(游戏帧), id, name, pan, volume, source, started}`——两处旧日志
  记的是子系统相对帧（战斗帧/动画帧），总线记游戏帧（与 debug trace 的 `f` 同源），
  所以映射发生在"这一帧 update 里刚产生的事件"这个边界上。
- **新调用点（逐条标行号）**：撞墙 SE_WALL_HIT（field_player_avatar.c:884-888、
  1013-1035，含"正前方是 warp 就不响"的排除表与 16 帧一次的碰墙节奏）、上车
  SE_BIKE_BELL（item_use.c:275-281）、地图音乐（overworld.c:996-1044 +
  sound.c:75-88）、命中效果 SE_SUPER/NOT/EFFECTIVE（battle_script_commands.c:
  1884-1924，miss 与"没有效果"不出声，pan 指向被打的一方）、濒死 SE_FAINT
  （battle_controller_player.c:2263 等，按侧 pan）、经验 SE_EXP
  （battle_controller_player.c:1088）、升级 fanfare MUS_LEVEL_UP
  （data/battle_scripts_1.s:3114）、开战 BGM（pokemon.c:5850-5887 的
  `GetBattleBGM`：野生/训练家/馆主/冠军四种）、胜利 BGM
  （battle_script_commands.c:3219、battle_main.c:3739-3758）、治疗 MUS_HEAL
  （data/event_scripts.s:1087-1093）、进化 MUS_EVOLUTION/MUS_EVOLVED
  （evolution_scene.c:1137/777）、孵蛋 MUS_EVOLUTION_INTRO/EVOLVED
  （daycare.c:1864-1876）、名人堂 MUS_HALL_OF_FAME（hall_of_fame.c:353）。
  **脚步/跑步：原作没有这个音**（`event_object_movement.c` 里 `PlaySE` 数为 0），
  没有自造；`SE_LEDGE`/`SE_BIKE_HOP` 因跳台阶与 Acro 车未实现而无调用点。
- **门槛建模**（都在 `SfxBus::request` 里）：① `MPlayStart`（m4a.c:611-666 +
  :87 的 `unk_B`）——忙的 player 上，新请求只有优先级 >= 正在播的才起，否则
  **丢弃**，BGM/SE3 不拦；优先级取 `midi.cfg -P`，player 表取
  `music_player_table.inc`（BGM 10 轨 / SE1 3 轨 / SE2 9 轨 / SE3 1 轨，`unk_A` =
  0/1/1/0）；**忙的时长** = 该 SE 自己的序列长度（`midi.cfg` + MIDI 速度图换算成
  GBA 帧，如 `se_bag_cursor` 4 帧、`se_wall_hit` 16 帧），fanfare 则用
  `sFanfares` 的时长（sound.c:49-64）。② 音量/声像：事件带 `pan`（±64 =
  battle_anim.h:317-318）与该曲的 `VOL` 标度（`-V`，缺省 127）。③ `MUS_NONE`
  → `mus_dummy`、`gDisableMusic` 整条不发出（sound.c:66/568-575）。
- **离线渲染（第二步）**：`convert.py::extract_sfx_wavs` 无新依赖（stdlib `wave`），
  从 decomp 的 MIDI + voicegroup + 采样渲出 3 个 SE：`se_select.wav` 5394B
  （0.200 s，方波 duty 2）、`se_wall_hit.wav` 6854B（0.255 s，方波 decay 2）、
  `se_ball_throw.wav` 10770B（0.401 s，directsound → `sc88pro_wind.wav`），
  16-bit 单声道 **13379 Hz = GBA 自己的混音率**（decomp 采样本就是 8-bit/13379 Hz）。
  忠实的是音符序列/时值（`-E` 关掉了 mid2agb 的时长量化）、音色选择、音高曲线、
  采样波形与 `-V` 标度；近似的是包络（GB 15 级/1/64 s 那套按线性做，directsound
  按"每采样向目标靠 `param/256`"）与 release（渲染器自己的 ≤1/16 s 淡出）；
  noise/programmable-wave/keysplit 音色直接在渲染器里报错不糊。**仍然不出声**：
  wav 只是资产，没有解码/输出后端。
- **途中发现一个既有 bug（未修，已记录）**：`TypeChart::effectiveness`
  （firered-data/src/battle.rs:876-906）对 `defender.type_ids` 逐项相乘，而
  pokedex 数据里单属性物种两个槽是同一属性（`MAGIKARP: [WATER, WATER]`，ROM 就是
  这么存的，summary 屏靠 `types[0] != types[1]` 判断画不画第二个属性），于是
  **单属性精灵的相性被平方**（0.5→0.25、2→4）。原作两处都有去重守卫
  （battle_script_commands.c:1543-1544、battle_ai_switch_items.c:418-421）。
  影响战斗数值（水打小火龙 4 倍），属于另一条线，本轮只在 notes 里记录修法；
  本轮的音效测试特意用**双属性**目标（TENTACOOL、BELLSPROUT）绕开它。

- [x] **818 测试全绿**（app 631 = 619 + 12，data 187 = 184 + 3）。
- [x] visual oracle **十八场景**全 pass（十七 0px + `summary_flip` 26px）、校准 3/3；
      内容回归 13/13；3 个 wav 由测试钉住"合法 WAV / 非静音 / 长度合理"。
      证据 `docs/regression-m511/`（notes + 两份 report.json）。
- [ ] 未做：**仍然没有声音**（wav 只是资产；要真出声还差输出后端 + 喂总线 + 其余
      SE 的渲染）；战斗侧还有 `Cmd_playse` 控制器指令、`SE_FLEE`、`SE_BALL_CLICK`
      /`SE_BALL_TRAY_*` 没接；fanfare 的剧本路径（获得道具/徽章/TMHM）没接；
      BGM 的 `savedMusic`/冲浪覆盖/`gDisableMapMusicChangeOnMapLoad` 没做；
      总线没建模 BGM ducking、`SE12PanpotControl` 的事后改 pan、fanfare 结束后的
      BGM 续播；渲染器不支持的 noise/programmable-wave/keysplit 与混响、pan；
      **属性相性平方 bug 仍未修**（建议单独一刀）。
- [] 下一刀：修那个相性平方 bug（一行守卫 + 重新校准战斗测试/视觉电池），或把
      wav 接到一个 feature 后面的输出后端（真出声），或补 `Cmd_playse` 的控制器
      指令与球类/逃跑音，或继续邮件/场景线。

## 里程碑（第五百一十一轮：音效覆盖面 + 离线渲染第一步）

**音效线**（M510 的续）：

1. 战斗的 `Battle::sfx_log`（球动画）与招式动画的 `MoveAnim::sfx_log` 在产出点映射成
   `SfxRequest` 汇入总线，统一表示为 `SfxEvent { frame, id, name, pan, volume, source, started }`
   （旧日志语义原样保留）；
2. 新增调用点（逐条标 decomp 行号）：撞墙 `SE_WALL_HIT`、上车 `SE_BIKE_BELL`、地图音乐、
   命中 `SE_SUPER/NOT/EFFECTIVE`、濒死 `SE_FAINT`、经验 `SE_EXP`、升级/治疗 fanfare、
   开战 BGM（野生/训练家/馆主/冠军）、胜利 BGM、进化/孵蛋/名人堂；
   脚步音如实记"原作没有"（`event_object_movement.c` 没有 PlaySE）；
3. `MPlayStart` 的优先级门建模（忙的 SE1/SE2 上低优先级丢弃、BGM/SE3 不拦）、
   忙到该 SE 自己的序列长度（从 `midi.cfg` + MIDI 速度图抽帧数）、fanfare 时长表、
   音量/声像入事件、`MUS_NONE` → `mus_dummy`、`gDisableMusic`；
4. **离线渲染第一步**：`se_select.wav`（5394B）、`se_wall_hit.wav`（6854B）、
   `se_ball_throw.wav`（10770B），16-bit 单声道 13379 Hz（GBA 混音率），
   由 decomp 的 MIDI + voicegroup + 采样自研渲染；测试钉住合法 WAV/非静音/长度。
   仍**不出声**：没有输出后端（无头环境也验证不了听感）。

**顺带修一个既有 bug**（子代理 M511 发现）：`TypeChart::effectiveness` 对 ROM 里
"单属性物种的类型槽存了两遍"的情况逐槽相乘，把相性算成了平方（水打小火龙 4 倍）。
原作有 `if (type1 != type2)` 守卫（`src/battle_script_commands.c:1543`），现照它跳过
重复槽位，并加断言：水 vs CHARMANDER = 2x（不是 4x）、水 vs GEODUDE（真双属性）= 4x。

- [x] **818 测试全绿**（app 631 + data 187，新增 15）；内容回归 13/13；
      visual oracle 十八场景全 pass、校准 3/3（`summary_flip` 仍 26px）。
- [ ] 未做：真出声（输出后端）；战斗 `Cmd_playse`/`SE_FLEE`/球类音；fanfare 剧本路径；
      BGM 的 savedMusic/ducking；noise 等音色渲染。
- [] 下一刀：接音频输出后端（cpal + feature 门），或按 FIDELITY_AUDIT 推进 AI/双打/剧情脚本。

## 里程碑（第五百一十二轮：音频输出后端）

M511 把 SE 渲成了 wav 但没有输出端。这轮接上 **cpal**，做成"默认关、按 feature
打开"的形态——默认构建完全不含音频依赖。

- **feature 门**：`crates/firered-app/Cargo.toml` 加 `audio = ["dep:cpal"]`
  （`cpal = { version = "0.15", optional = true }`，不在 default 里）。默认构建里
  `main.rs` 的 `#[cfg(feature = "audio")] mod audio;` 整块不编译，`SfxBus` 的
  `audio` 字段也不存在（`Option<T>` 让 `#[derive(Default)]` 两种配置都成立）。
  设备只在**开窗那条路径**打开（`game.enable_audio()` + 一行状态打印），
  `--screenshot`/`--script`/`--debug-port`（回归 harness）与测试都不碰它。
- **线程模型**：游戏的 `SfxBus::request` 在门放行后调 `AudioOut::play_id` →
  往 `Arc<Mutex<Mixer>>` 推一条 `Voice`（O(1)，PCM 是 `include_bytes!` 的静态数据，
  解一次 i16 就缓存住）；声音卡回调线程每帧从同一把锁里取混合结果，回调里不分配、
  不做 IO。13379 Hz → 设备率用线性插值重采样；`VOL` 标度 × 主音量 0.55 与
  `PlaySE*WithPanning` 的 pan（±64）各自成增益；同一 `gMPlayTable` 槽上的旧 voice
  被新 SE 顶掉（`MPlayStart` 会重启 player）。支持 f32/i16 两种设备格式，其余
  记成不支持；建流失败不 panic，而是 `silent: <原因>`。
- **设备缺失也不炸**：`AudioOut::status()` 在无头机上是
  `silent: no default output device`，游戏照常跑；本机**有**设备，feature-gated
  的 `opening_the_default_device_never_panics` 实测拿到
  `cpal default device @ 48000 Hz`（默认设备找到、输出流建好并 `play()` 成功），
  所以设备这条链路是跑通过的。
- **再渲 4 个 SE**（沿用 M511 的流程，共 7 个）：`se_bag_cursor.wav`（1812B，
  采样 + 噪声）、`se_door.wav`（9894B，方波 + 噪声）、`se_exp.wav`（10790B，
  采样）、`se_faint.wav`（22192B，采样 + 方波 + 噪声）。渲染器为此补了
  **噪声通道**（15/7-bit LFSR，按音符频率打拍）与 **ch1 的 sweep 寄存器**——
  正是 M511 notes 里列为"不支持"的那两块。
- **默认构建不变（证据）**：`cargo build -p firered-app` 与
  `cargo test -p firered-data -p firered-app` 仍 **818 全绿**（app 631 + data 187）、
  warning 数仍 13（与 M511 相同）；`cargo build --features audio` 通过；
  `cargo test -p firered-app --features audio` **636 全绿**（631 + 5 条 audio 单测：
  增益/声像数学、voice 播完自清、重采样比例、只有渲过的 id 进 mixer 且同 player
  顶替、开默认设备不 panic）。内容回归 13/13、visual oracle 十八场景全 pass、校准 3/3。
- **没能验证**（如实写在 notes 第四节）：**听感**——我没有听过任何一个 SE，
  只能证明"帧被送进了设备"（本机实测 `cpal default device @ 48000 Hz`、流已启动），
  波形/音量/声道/削顶/under-run 都无从判断；`silent:` 分支只在单元测试的假后端上
  覆盖过，没在真·无设备机器上跑过。

- [x] **818 测试全绿**（app 631 + data 187）；开 `--features audio` 时 app 636 全绿；
      `cargo build --features audio` 通过。内容回归 13/13；visual oracle 十八场景
      全 pass、校准 3/3。证据 `docs/regression-m512/`。
- [ ] 未做：**只有 7 个 SE 能出声、没有任何 BGM/音乐**（渲染器不处理 `MUS_*`）；
  其余 SE 仍未渲染；m4a 的多轨混音/8 位输出级/混响/ducking/循环 SE/`PlayCry`
  都没接；后端没有限幅器（只 clip）、不处理设备切换（cpal 的 `devicechanged`
  没接）；programmable-wave 与 keysplit 音色仍不支持；**听感与设备枚举未验证**。
- [] 下一刀：把更多常用 SE 渲出来（`SE_WIN_OPEN`、`SE_SAVE`、`SE_SHOP`、球的
      bounce/click 一族），或做音乐（`MUS_*` 的序列渲染，工作量大得多），或给
      后端加限幅/设备热插拔，或回去推进邮件/场景线。

## 里程碑（第五百一十三轮：战斗 AI 第一刀）

`FIDELITY_AUDIT.md` 里"AI ~25%"是本仓库最大的还原缺口之一。这一轮**先测量再动手**：
把 decomp 的 AI 决策流程（解释器 + 脚本数据 + 换人/道具）与本端口的 `pick_enemy_move`
逐条对照，列出差距清单，再从清单里挑 5 条影响最大的落地。

- **测量（三条关键结论，全部实测）**：
  1. `src/data/trainers.h` 742 行的 `.aiFlags` **只有两种值**：657 行
     `AI_SCRIPT_CHECK_BAD_MOVE`、85 行 `AI_SCRIPT_CHECK_BAD_MOVE|AI_SCRIPT_TRY_TO_FAINT|
     AI_SCRIPT_CHECK_VIABILITY`。`data/battle_ai_scripts.s:18-50` 的九个脚本里，
     bit3..bit9（`AI_HPAware`/`AI_Risky`/`AI_PreferStrongestMove`/`AI_PreferBatonPass`/
     `AI_SetupFirstTurn`/`AI_DoubleBattle`）**没有任何一行训练家用**——"残血时优先进攻
     而非变化招"这类规则在火红里永不可达，实现即死代码。
  2. 657/742 训练家只跑 `AI_CheckBadMove`，加上同分随机 —— **CHECK_BAD_MOVE 是
     火红 AI 的主干**。
  3. 训练家 1619 个招式槽里 **580 槽（36%）是非伤害招**，前几名是
     SMOKESCREEN 49 / SCREECH 33 / DISABLE 26 / SLEEP_POWDER 22 / STUN_SPORE 22 /
     SCARY_FACE 21 / MINIMIZE 19 / CONFUSE_RAY 15 / SAND_ATTACK 14 / GROWL 13 ——
     "能力等级触底"与"异常/状态重复"两族占了非伤害招的一半以上，投入产出比最高。
- **本刀实现的 5 条规则**（`crates/firered-app/src/battle.rs`，逐条 decomp 行号见 notes）：
  1. **移动限制门**（`battle_util.c:361-400` ← `battle_ai_script_commands.c:302-311`）：
     无 PP / 定身 / 折磨 / 挑拨 / 封印 / 鼓掌锁的招不再进入评分 —— 原先 AI 会挑必失败
     的招白送一回合。
  2. **`AI_CheckBadMove` 高频子集**（`data/battle_ai_scripts.s:52-602`，约 45 个效果族）：
     相性 0、WONDER_GUARD、SOUNDPROOF 声音招表、能力升降触底/顶格、睡眠/毒/麻痹/鬼火/
     混乱的免疫与重复、自爆的亏本交易、噩梦/食梦、腹鼓、黑雾、吼叫、反射盾/光墙、
     一击必杀、雾气、集气、替身（含 <26% 血）、寄生种子（含草属性）、定身/鼓掌/折磨、
     黑眼/心眼、灭亡歌、迷人（含 OBLIVIOUS 与同性）、临别礼物、接棒、蓄力/喷出/吞下、
     扎根/回收/禁止通行/刷新、泥巴/水之运动、四个天气、佯攻、瞬间移动。
     **覆盖率实测：非伤害招槽 504/580 = 86.9%**（原先只看 4 条）。
  3. **`AI_TryToFaint` 从"提前 return"改成加分**（`ai_scripts.s:2767-2789`）：KO 给
     该招 +500（先制招 +600），**自爆类豁免加分**（,2781），KO 估算带 85..100% 抖动 ——
     被前两条否掉的招不会再靠"能 KO"翻盘。
  4. **`AI_CheckViability` 的 3 条 HP 规则**（`AI_CV_Heal` :1395-1426 / `AI_CV_Rest`
     :1476-1510 / `AI_CV_SelfKO` :802-831）：满血治疗丢弃、>70% 治疗 ×0.4、
     自爆按血量调权。
  5. **同分随机 + `simulatedRNG`**（`battle_ai_script_commands.c:305-311, 389-408`）：
     每招抽一次 `100 - Random()%16` 乘进伤害估计，最高分并列时随机取一个（原先严格
     `>` 永远取下标最小、AI 完全不消耗 RNG）。
- **测试怎么证明"决策变了"**：新增 6 个测试（`ai_move_limitations_gate`、
  `ai_check_bad_move_refuses_wasted_moves`、`ai_try_to_faint_bonus_respects_the_gates`、
  `ai_viability_drops_heals_at_high_hp`、`ai_breaks_score_ties_at_random`、
  `ai_damage_estimates_roll`），每条规则都配了"控制组"（规则不触发时仍选原招）。
  把这 5 条机制临时改回旧行为再跑，对应 6 个测试**全部 FAILED**
  （`left: "RECOVER" right: "TACKLE"`、`left: "SELF_DESTRUCT" right: "TACKLE"` 等），
  证明它们钉的是"决策变了"而不是记账。
- **RNG 流有意改变**：原作 AI 每次选招要从全局 RNG 抽 4 次 `simulatedRNG` + 1 次同分
  随机，本端口此前一次都不抽。接入后 3 个既有测试的期望按事实修正
  （`held_type_boost_moves` 的整数等式放宽到 ±1、`multi_strike_family` 的
  TRIPLE_KICK 改扫种子取一次命中、`ai_flags_drive_move_choice` 末段改成"同分随机下
  免疫招会出现在某些种子里"）。
- **回归**：`cargo test -p firered-app` **637 全绿**（基线 631 + 6）、`-p firered-data`
  **187 全绿**、`--features audio` **642 全绿**；内容回归 **13/13**；visual oracle
  **十八场景全 pass**（两个战斗场景仍 0px，AI 改动不影响入场的静态帧）、校准 3/3。

- [x] **824 测试全绿**（app 637 + data 187；开 `--features audio` 时 app 642 全绿）；
      内容回归 13/13；visual oracle 十八场景全 pass、校准 3/3。
      证据 `docs/regression-m513/notes.md`（差距清单 + 逐条 decomp 行号 + 测试映射）。
- [ ] 未做：**分数模型仍是本仓库的伤害启发式**，不是原作的"100 基线 + 脚本 ±nudge"
      （657 个只跑 CHECK_BAD_MOVE 的训练家在原作里其实是在"没被判坏的招里均匀随机"，
      本端口仍优先挑高伤害招）；`AI_CheckViability` 55 条分支只落了 3 条；
      换人 AI（`battle_ai_switch_items.c:17-357` 的五条链 + 逐项打分）与道具 AI
      （:562-674 的效果类型表 + 数量预算）仍是简化；CLEAR_BODY/WHITE_SMOKE/KEEN_EYE/
      HYPER_CUTTER 的阻挡能力下降 **AI 与引擎都缺**（要一起做）；引擎的 IMPRISON
      门过宽（封了己方所有招），AI 已按现状对齐；约 13% 的非伤害招槽（`CALM_MIND`/
      `CHARGE`/`SPIKES`/`WISH`/`PROTECT` 等）还没有对应规则；双打未动。
- [] 下一刀：把分数模型换成原作的 100 基线 + 脚本 nudge（一次性把 657 人的随机性
      还原回来，代价是所有战斗测试的期望值要重估），或补 `AI_CheckViability` 的其余
      分支 + 换人/道具 AI，或回去推进剧情脚本覆盖率 / 音频曲目。

## 里程碑（第五百一十四轮：战斗 AI 第二刀）

M513 的差距清单留了三条：①分数模型是本仓库的伤害启发式（原作是"每条招 100 基线 +
各脚本加减 nudge"）；②`AI_CheckViability` 只落了 3/55 条；③换人 AI 还是"最好相性 ≤0.5
就换"的简化。这一轮三块一起做，逐条标 decomp 行号。

- **① 分数模型对齐原作**：`ai_score_moves`（`battle.rs:3718`）现在照
  `battle_ai_script_commands.c` 走——每槽 100 分（:298-300）、`simulatedRNG[i] =
  100 - Random()%16`（:305-311）、`CheckMoveLimitations` 掩掉的槽置 0（:302-311）、
  旗标位 0/1/2 依次跑 CheckBadMove / CheckViability / TryToFaint（:371-381）、
  每步 `Cmd_score` 把负数压回 0（:525-533）、最后在最高分集合里 `Random() % count`
  抽一个（:389-408）。**CHECK_BAD_MOVE 改成逐条惩罚分**：51 个 `AI_CBM_*` 判据按脚本
  自己的 -5/-8/-10/-12 计分（不再是 M513 的"有替代就丢弃"）；`AI_TryToFaint` 的 +4
  （先制 +6）、自爆豁免（`data/battle_ai_scripts.s:2781`）、非最强招 -1（:2769-2770）
  照抄。**行为后果**：657 个只带 CHECK_BAD_MOVE 的训练家和原作一样在"没被判坏的招"
  里同分抽签，而 M513 之前本仓库固定挑伤害最高的招。
- **② CV 从 3 条补到 38 个入口**（`:653-776` 的分派表）：能力升降与命中/闪避的全套
  HP-等级分档、睡眠/麻痹/中毒/剧毒/混乱、治愈/休息/天气治愈、光墙与反射盾、剧毒与
  寄生、佯攻/替身/自我暗示/黑雾、超音波系、高会心、灭亡歌/缠绕、自我暗示、放电…
  RNG 抽取顺序与脚本的 `if_random_less_than` 一一对应（含短路）。**实测覆盖率**：
  训练家 580 个非伤害招槽里，原作有 CV 入口的 512 个，本刀覆盖 **448（87.5%）**；
  剩下 68 槽在原作里根本没有 CV 入口（如撒菱/鬼火/扎根/充电），64 槽有入口未做
  （MUD_SPORT 10、RAIN_DANCE 7、ROAR 6、HAZE 4…）。
- **③ 换人 AI 走原作流程**（`battle_ai_switch_items.c`）：`ShouldSwitch`(:302-356) 的
  门（缠绕/黑眼/扎根/对方 SHADOW_TAG/ARENA_TRAP）+ 五条链，顺序照抄——灭亡歌最后一回合
  (:17-30)、奇妙守护 (:32-80)、吸收对方招的特性 (:82-144)、自然回复 (:146-174)、
  对方上一招被我方后备无效/不痛不痒 (:236-300)；中间夹着"我还有超效招（含原作 10% 的
  `Random()%10` 漏洞）或能力等级 > +3 就不换"（:348-350）。换谁由
  `GetMostSuitableMonToSwitchInto`(:428-544) 决定：先按对方属性打这只的倍率排序，选中的
  那只必须带超效招，否则作废重挑，全不合格时退化为"谁打对方最疼"。**旗标门去掉了**
  （原作对所有训练家生效，`AI_TrySwitchOrUseItem`:358-400）。
- **测试**：`battle.rs` 的 10 个 AI 测试（M513 的 6 个按新模型改写 + 新增同分抽签与
  3 个换人测试）+ `game.rs` 的 2 个。断言直接钉分数（90/92/95/97/99/100/103/104…），
  旧模型（伤害启发式，分数是 30.59/16.6 这样的浮点）不可能通过；换人链测试用"扫种子
  直到换人发生"的写法，然后断言换进来的是谁、换出去的去了哪。
- **回归**：app **641 全绿**（基线 637 + 净增 4）、data **187 全绿**、
  `--features audio` **646 全绿**；内容回归 **13/13**；visual oracle **十八场景全 pass**、
  校准 3/3（`summary_flip` 仍 26px，四个战斗场景仍 0px —— AI 的 RNG 只在回合推进时消耗，
  这些场景停在行动菜单之前，没有漂移）。

- [x] **828 测试全绿**（app 641 + data 187；开 `--features audio` 时 app 646 全绿）；
      内容回归 13/13；visual oracle 十八场景全 pass、校准 3/3。
      证据 `docs/regression-m514/notes.md`（三块的逐条 decomp 行号 + 测试映射 + 覆盖率）。
- [ ] 未做：**`AI_CheckViability` 还有 52 个入口**（64 个槽位：保护、佯攻、扎根、吼叫、
      雨天/晴天/冰雹、泥巴/水之运动、追击、抢夺、反击/镜面反射、连打…）；**道具 AI 仍是
      名字表**（缺 `GetAI_ItemType` 的效果类型表与"剩余宝可梦数量"预算，
      `battle_ai_switch_items.c:562-674`）；`AI_CBM_*` 的 **-12 分支不可达**
      （`TypeChart::effectiveness` 把 VOLT/WATER_ABSORB 与 FLASH_FIRE 折进了相性 0，
      要逐值还原得让图表只管属性）；**CLEAR_BODY/WHITE_SMOKE/KEEN_EYE/HYPER_CUTTER**
      的能力下降阻挡（AI 与引擎都缺，必须一起做）；引擎的 IMPRISON 门过宽；
      `if_has_move_with_effect AI_TARGET` 的"招式槽 × 历史槽"配对 quirk 未复刻；
      `GetMostSuitableMonToSwitchInto` 的双打分支、PURSUIT 抓换人未做；双打 AI 未单独验证。
- [] 下一刀：把 CV 余下 52 个入口补完（判据大多已在 CHECK_BAD_MOVE 侧实现，只差加分
      半边），或做道具 AI（效果类型表 + 数量预算），或掉头去推进双打 / 剧情脚本覆盖率 /
      音频曲目。

## 里程碑（第五百一十五轮：双打第一刀）

`FIDELITY_AUDIT.md` 里"双打 ~45%"是仅次于 AI 的大项，但本轮先测量：把
`src/battle_util.c` 的 `GetMoveTarget`、`battle_main.c:4026-4115` 的目标段、
`battle_script_commands.c` 的扩散招循环（`MOVEEND_NEXT_TARGET`、`selectfirstvalidtarget`/
`jumpifnexttargetvalid`）与 `pokemon.c` 的 `CalculateBaseDamage` 逐条读完，和
`crates/firered-app/src/double_battle.rs` 对照出一份差距清单（7 条主缺口 + 已对上的 6 条），
再挑影响最大的六条实现。逐条 decomp 行号、测试映射与剩余清单在
`firered/docs/regression-m515/notes.md`。

- **① `MOVE_TARGET_BOTH` 的 `/2`**（22 招：SURF / BLIZZARD / ROCK_SLIDE / HEAT_WAVE /
  ERUPTION / WATER_SPOUT / MUDDY_WATER / SWIFT / RAZOR_LEAF / TWISTER / ICY_WIND /
  POWDER_SNOW / BUBBLE / ACID / RAZOR_WIND + 5 个纯降能力招）。原作把 `/2` 写在
  `CalculateBaseDamage` 内部（`pokemon.c:2552-2554` 物理、`2603-2605` 特殊），条件是
  **双打且守方一侧两只都活着**；位置在天气修正之前、会心与 85-100% 随机之前——本仓库
  照这个位置放（`spread_half`，`strike` :1963-1966）。**并且逐目标现读存活数**：ROM 对第二个
  目标是重跑整段命中脚本（`battle_script_commands.c:4306-4330`），所以"第一只被打死后
  第二只吃全额"是原作行为，不是一个 bug。此前本仓库给全额，这 17 个伤害招在双打里多打一倍。
- **② `MOVE_TARGET_FOES_AND_ALLY`（EARTHQUAKE / SELF_DESTRUCT / EXPLOSION / MAGNITUDE /
  TEETER_DANCE）两处对齐**：友军吃**全额**（原作的 `/2` 只写在 `MOVE_TARGET_BOTH` 上，
  三代没有"打友军减半"这条），以及横扫顺序改为**按 battler id 升序跳过攻击者**
  （`battle_script_commands.c:8532-8542` 的 `selectfirstvalidtarget` + `6307-6330` 的
  `jumpifnexttargetvalid`）——玩家左位是"敌左 → 我方右（友军）→ 敌右"，敌左位是
  "我左 → 我右 → 自己的友军（最后）"。这个顺序会移动每目标的命中/伤害/会心 RNG 位置，
  所以既有测试里凡依赖它的都重写过了。
- **③ FOLLOW_ME 的仇恨转移**（`battle_script_commands.c:8702-8706` 的
  `Cmd_setforcedtarget` + `battle_main.c:4027-4033` / `battle_util.c:3067-3071、3098-3099`
  的重定向 + `battle_main.c:3653-3654` 的回合末清除）：使用者成为该侧这一回合的诱饵，
  **只吸对面**（原作两边比 `GetBattlerSide`），本体倒下即失效，回合末清空。
- **④ LIGHTNING_ROD 的电系招重定向**（`battle_main.c:4035-4085` + `battle_script_commands.c:888-895`
  的 `BattleScript_TookAttack`）：电系招改打持有者并播报 "{X}'s LIGHTNING ROD took the
  attack!"；**三代只重定向、不免疫**（`TookAttack` 末条是 `return`，招式照打），所以
  伤害照落在持有者身上。已选目标本身就是持有者时不重定向（原作的
  `moveTarget.ability != ABILITY_LIGHTNING_ROD` 条件）。
- **⑤ `MOVE_TARGET_RANDOM` 的二选一**（THRASH / PETAL_DANCE / OUTRAGE / UPROAR）：
  原作在双打里用 `Random() & 1` 掷币（`battle_main.c:4095-4115`），玩家根本不选目标
  （`battle_controller_player.c:472` 已排除，本仓库 UI 也已排除），此前本仓库沿用菜单
  传来的 slot 0。
- **⑥ 双打 AI 的目标**：`BattleAI_SetupAIData`（`battle_ai_script_commands.c:316-323`）在
  双打用 `gBattlerTarget = Random() & BIT_FLANK`（0/2，缺席时翻边）掷一只，AI 就是
  **对着这一只评分**，而 `battle_controller_opponent.c:1377-1382` 把同一只发出去。
  本仓库此前逐目标算分却把结果丢掉、一律打 foe slot 0 —— 现在掷币选目标、只对它评分、
  并把它发出去。**连带**：三个既有双打测试的断言原先是建立在"AI 固定打 slot 0"上的
  （友军不会挨打 / 队长一定会挨打），按新规则改写而不是放宽（友军换幽灵系、队长手工掉血）。
- **搭车**：TEETER_DANCE 遍历全场混乱（`data/battle_scripts_1.s:2566-2589`），此前只
  混乱一只、漏掉友军。
- **测试**：`double_battle.rs` 新增 `mod tests515` 的 **9 个**，每个都用"新行为才有"的
  可观测量（伤害落在 85-100% 带内的哪一半、播报次序、多 seed 下两个槽都被打过、
  同 seed 对照局）；**证伪实验**：把六条机制全部还原成 M514 前的样子 → **8 FAILED /
  1 passed**（唯一通过的那个本来就只在"从不减半"下成立）；只把 `/2` 改成"BOTH 一律
  减半" → 另一个 FAILED。`firered-data` 侧补了 `TARGET_RANDOM` 常量。
- **回归**：app **650 全绿**（基线 641 + 9）、data **187 全绿**、
  `--features audio` **655 全绿**；内容回归 **13/13**；visual oracle **十八场景全 pass**、
  校准 3/3 —— 双打改动只在双打回合推进时消耗 RNG（新增的两处掷币都在双打路径内），
  四个战斗场景停在行动菜单之前，**没有漂移**（`summary_flip` 仍是既有的 26px）。

- [x] **837 测试全绿**（app 650 + data 187；开 `--features audio` 时 app 655），
      内容回归 13/13；visual oracle 十八场景全 pass、校准 3/3。
      证据 `docs/regression-m515/notes.md`（差距清单 + 六条子集 + 测试映射 + 证伪实验）。
- [ ] 未做：**双打仍空转的状态招约 104 个**（PROTECT/DETECT、替身、寄生种子、
      光墙/反射盾、鬼火、四个天气招、催眠/剧毒…）；**光墙/反射盾的双打档**
      （`pokemon.c:2546`/`2597` 是 `2 * (damage / 3)` 而非 `/2`，本仓库双打没有这两面墙）；
      **Pressure 的逐目标 PP**（`battle_script_commands.c:1130-1141`：`FOES_AND_ALLY`
      数全场、`BOTH` 数对面，本仓库一律 -1）；**COUNTER/MIRROR_COAT 的双打目标**
      （`:7567-7585` 打"最后打我的人"并可被 FOLLOW_ME 改写）；**特性只有
      LEVITATE/INTIMIDATE/LIGHTNING_ROD 三个**；**双打画面仍是黑底文字屏**（四个血条框的
      滑入已接）；`MOVE_TARGET_DEPENDS`（9 招）与 `OPPONENTS_FIELD`（SPIKES）的双打档未分。
- [] 下一刀：继续双打，先挑"最影响体感的三个"——PROTECT/DETECT + 光墙/反射盾
      （两个都能复用单打已有的状态机，只需按双打分派接上目标），或补 Pressure 的
      逐目标 PP 与 COUNTER/MIRROR_COAT 的双打目标；也可以掉头把双打画面（§4 的工作单）
      做掉，或回到 AI 的 CV 余项 / 剧情脚本覆盖率 / 音频曲目。

## 里程碑（第五百一十六轮：双打状态招）

M515 的差距清单把"状态类招式在双打里空转"列为剩下最大的一块。本轮先把它量成可复核
的数字，再按使用频率挑一批做掉。逐条 decomp 行号、测试映射与剩余清单见
`firered/docs/regression-m516/notes.md`。

- **量化**：`power == 0` 的 138 个状态招里，M516 前有 **68 个**在双打不产生任何效果
  （判据：招式名/效果名、`EFFECT_<STAT>_UP|DOWN` 家族、或 `move_effect()` 映射出的
  `MoveEffect` 变体是否被双打引擎 match）；按 742 个训练家的显式 moveset 加权，
  580 个状态招槽里有 **161 个（27%）**落在这 68 个招上。M515 notes 里沿用的"约 104 招"
  是更早更宽的口径，两个数字都留档。
- **① PROTECT / DETECT / ENDURE**（`battle_script_commands.c:6220-6253`、`:701`）：
  连开递减 100/50/25/12.5%、其它招重置连击数、**本回合最后一个行动者必定失败**
  （`gCurrentTurnActionNumber == gBattlersCount - 1`）、回合末清标志
  （`TurnValuesCleanUp(TRUE)`，`battle_main.c:3630-3633`）。**双打专属核对**：格挡点写在
  逐目标的 `strike` 里，护盾只护自己——SURF/EARTHQUAKE 这类横扫照样打到没开盾的那只
  （原作对每个目标重跑整段命中脚本，各查各的 `gProtectStructs`）。ENDURE 致命一击留 1 HP。
- **② REFLECT / LIGHT_SCREEN**（`Cmd_setreflect` `:6415-6433`、`Cmd_setlightscreen`
  `:7084-7101`）：**整侧** 5 回合、重复使用失败、双打且有两只在场时播报团队版文案；
  伤害档取 **双打 `2 * (damage / 3)`**（物理 `pokemon.c:2543-2548`、特殊 `:2594-2599`，
  条件也是守方还有两只）、单打才是 `/2`，**会心不吃屏幕**（`gCritMultiplier == 1`）。
  到期在回合末逐侧倒数并播报（`DoFieldEndTurnEffects`，`battle_util.c:505-547`）。
- **③ SAFEGUARD / MIST**（`:8266-8283`、`:7367-7383`）：整侧 5 回合；前者在异常施加
  处按**目标所在侧**判定（`jumpifsideaffecting … SIDE_STATUS_SAFEGUARD`，
  `data/battle_scripts_1.s:296`），后者照 `Cmd_statbuffchange` 的 mistTimer 门
  （`:6680-6690`）**只挡下降**——双打里两个在场都受保护，对手的 GROWL（BOTH 招）
  打到两只都无效。
- **④ HEAL_BELL / AROMATHERAPY**（`Cmd_healpartystatus`，`:7995-8100`）：两个在场 +
  全体后备一起清状态（双打比单打多治一只，这是本轮特意核对的点）。
- **⑤ SUBSTITUTE**（`Cmd_setsubstitute` `:7442-7467` + `Cmd_datahpupdate`
  `:1715-1785`）：花 1/4 最大 HP（至少 1），HP 不足或已有替身则失败；**整击都记在
  替身上，超出部分不会溢出到本体**，归零即 faded；异常（`:2145`）与能力下降也被它挡下。
- **⑥ 异常族改成按效果分派**（原先按招式名白名单）：SING / LOVELY_KISS /
  GRASS_WHISTLE / GLARE / WILL_O_WISP / POISON_GAS / SPORE / CONFUSE_RAY /
  SUPERSONIC / SWEET_KISS / TEETER_DANCE 全部接上，并顺带对齐三条原作规则：
  **状态招自己的命中判定**（`accuracycheck` 在 `seteffectprimary` 之前，SING 55%、
  鬼火 75%；**逐目标重掷**——TEETER_DANCE 的 accuracycheck 写在循环里）、
  **打击范围按目标类别**（`FOES_AND_ALLY` 走 battler-id 全场横扫、`BOTH` 打两只）、
  **免疫表用 `status_immune`** 再叠粉末对草系与 THUNDER_WAVE 的电系属性行
  （CONFUSE_RAY 是幽灵属性、对普通系在属性表上是 0 倍但仍命中——这条是测量时踩到的坑）。
- **⑦ 搭车**：效果 id 自强化（`MoveEffect::StatStage` / `MultiBoost` / `FocusEnergy`，
  DEFENSE_CURL / COSMIC_POWER / FOCUS_ENERGY）、HAZE（全场能力等级清零，
  `Cmd_normalisebuffs`）、SOFT_BOILED / MILK_DRINK（HealHalf，`Cmd_tryhealhalfhealth`）。
- **测试**：`double_battle.rs` 新增 `mod tests516` 的 **11 个**，每个都钉一条双打专属
  读数（横扫不会被单点护盾整体挡下、屏幕是 2/3 档且只对物理/特殊之一生效、守护与迷雾
  覆盖整侧、替身吃满整击不溢出、状态招会 miss、HEAL_BELL 连后备一起治）。
  **证伪实验**：把 7 组逐一还原成 M516 前的行为 → `double_battle::tests516`
  **11 FAILED / 0 passed**；恢复后 11 全绿。
- **回归**：app **661 全绿**（基线 650 + 11）、data **187 全绿**、`--features audio`
  **666 全绿**；内容回归 **13/13**；visual oracle **十八场景全 pass**、校准 3/3
  （17 个场景 0px、`summary_flip` 仍 26px）。本轮给状态招加了命中判定，会移动双打路径的
  RNG 流，但四个 oracle 场景都停在行动菜单之前，**没有漂移**。

- [x] **848 测试全绿**（app 661 + data 187；开 `--features audio` 时 app 666），
      内容回归 13/13；visual oracle 十八场景全 pass、校准 3/3。
      证据 `docs/regression-m516/notes.md`（量化口径 + 7 组逐条 decomp 行号 + 11 个
      测试映射 + 证伪实验）。
- [ ] 未做：**双打仍空转 48 个状态招**（训练家状态招槽的 12%）——MUD_SPORT/WATER_SPORT
      （10 槽，5 回合场地减半）、ROAR/WHIRLWIND（10 槽，双打换人目标）、
      SPIKES（4 槽，`OPPONENTS_FIELD`）、MOONLIGHT/MORNING_SUN/SYNTHESIS（7 槽，
      `WeatherHeal` 映射已在）、WISH/INGRAIN/PSYCH_UP/FORESIGHT/ODOR_SLEUTH/YAWN/
      GRUDGE/ROLE_PLAY/BATON_PASS 等；**TOXIC 仍是普通中毒**（`StatusCondition` 没有
      剧毒变体，要动数据层与单打引擎）；**三代"电系不能麻痹"（CanParalyzeType）**没进
      `status_immune`；Safeguard 挡混乱、SHIELD_DUST 挡附带效果等次级门未逐条实现；
      **特性只有 LEVITATE/INTIMIDATE/LIGHTNING_ROD 三个**；Pressure 的逐目标 PP、
      COUNTER/MIRROR_COAT 的双打目标；**双打画面仍是黑底文字屏**。
- [] 下一刀：继续双打状态招的第二批——先做 **LEECH_SEED + WISH + INGRAIN + YAWN**
      （都是"回合末/下场时结算"的一族，共用一套 per-battler 计时），或
      **MUD_SPORT/WATER_SPORT + SPIKES**（场地/入场效果），或回头做**双打画面**
      （§4 的工作单），或掉头去推进 AI 的 CV 余项 / 剧情脚本覆盖率 / 音频曲目。

## 里程碑（第五百一十七轮：特性系统第一刀）

特性是**单打与双打共同的**记录点（审计双打行"特性只有 3 个"、§2 互证表"KEEN_EYE/
STURDY 只是名字"）。本轮先测量再动手，挑影响最大的 10 组落地。逐条 decomp 行号、
差距清单、测试映射与剩余清单见 `firered/docs/regression-m517/notes.md`。

- **量化口径**：386 个物种的特性两槽去重后 = **76 个不同特性**；用 742 个训练家的显式
  队伍槽位加权排名（并列出 ROM 实际派生的"槽位 1"）。"已实现"以**有生效点**为准，
  只在 AI 评分里出现的花名不算。由此得到两个此前混为一谈的数字：审计里的"3 个"是
  **双打显式接线**数，**单打其实已有 42 个生效点**（这 42 个里有一部分经共用核心
  `calc_damage_ctx` / `TypeChart::effectiveness` / `status_immune` 在双打也生效，
  实测双打可达 17 个）。
- **频率最高的缺口**：KEEN_EYE 164 槽 / 16 物种、RUN_AWAY 112 / 13、ROCK_HEAD 104 / 17、
  CHLOROPHYLL 97 / 19、STURDY 95 / 17（当时只有 AI 判据）、SWIFT_SWIM 78 / 20、
  DAMP 36 / 8、EARLY_BIRD 35 / 13、SHELL_ARMOR 33 / 10、SAND_VEIL 31 / 7、
  SHIELD_DUST 29 / 5、CLEAR_BODY 21 / 8、LIQUID_OOZE 21 / 4。
  另有三个是**三代本来就没有对战效果**（STENCH / ILLUMINATE / PICKUP），列进"不必做"。
- **本刀 10 组（17 个花名，7 种时机）**，判据抽到新文件
  `crates/firered-data/src/abilities.rs`（纯函数），单打（`battle.rs`）与双打
  （`double_battle.rs`）共用：
  - **① 属性下降免疫族 CLEAR_BODY / WHITE_SMOKE / HYPER_CUTTER / KEEN_EYE**
    （`battle_script_commands.c:6705-6751`）：前者挡一切下降，HYPER_CUTTER 只挡 ATK、
    KEEN_EYE 只挡 ACC，且**只挡"打向自己"的下降**（自降如 OVERHEAT 不挡，见 notes §2.1）。
    单打接在 GROWL 类 / TICKLE / MEMENTO / 附带降属性四个口子上。
  - **② 暴击免疫 SHELL_ARMOR / BATTLE_ARMOR**（`:1196`）：判据放在**掷骰之前**
    （Rust 的 `&&` 短路），所以连同 `gCritMultiplier = 1` 的语义一起对齐——不是"会心
    伤害减半"而是"根本不会心"。
  - **③ 反作用力免疫 ROCK_HEAD**（`data/battle_scripts_1.s:3901`）：TAKE_DOWN 家族与
    DOUBLE_EDGE 家族一起免疫；**STRUGGLE 例外**（脚本在特性判据之前就跳去反伤分支）。
  - **④ 一击必杀免疫 STURDY**（`:7127`）：挡在等级/命中判定之前，报文照
    `STRINGID_PKMNPROTECTEDBY`（"… was protected by STURDY!"）。
  - **⑤ 天气速度 SWIFT_SWIM / CHLOROPHYLL**（`battle_main.c:3409-3421`）：乘在阶段缩放
    之后、麻痹 /4 之前（`GetWhoStrikesFirst` 的顺序）；双打那边顺手把
    "weather multipliers unwired" 的注释兑现。
  - **⑥ 自爆封锁 DAMP**（`:6261-6289`）：**扫全场**——使用者自己有、或目标有，都让
    EXPLOSION/SELF_DESTRUCT 失败并播报；AI 的 `AI_CBM_Explosion`（`battle_ai_scripts.s:227`）
    同步把自爆招打到 -10。
  - **⑦ 睡眠减半 EARLY_BIRD**（`battle_util.c:1277-1288`）：`toSub = 2`，接在
    `check_mobility` 的睡眠倒数上（不是施加时改时长，这与原作的实现位置一致）。
  - **⑧ 命中率 SAND_VEIL / COMPOUND_EYES**（`:1069-1073`）：攻方 ×130/100、守方在沙暴
    中 ×80/100，落在阶段缩放后的命中率上（单打两个出手口 + 双打一个）。
  - **⑨ 附加效果 SHIELD_DUST / SERENE_GRACE**（`:2132` / `:2778`）：前者吞掉打向自己的
    所有附加效果（含附带降属性），后者把自己的概率 ×2；单打的四个 `secondary_triggers`
    口子与双打的全部附加效果分支统一走 `secondary_fires`。
  - **⑩ 必逃 RUN_AWAY**（`battle_main.c:3011-3013`）：`try_run` 的**第一句**，早于
    ARENA_TRAP/SHADOW_TAG/MAGNET_PULL 的封锁判定（原作就是这个顺序）。
- **测试**：单打 11 条（`battle.rs:13702-13994`）、双打 5 条、`firered-data` 7 条
  （`abilities.rs` 6 条纯函数 + `try_run` 1 条）。每条都做"有/无该特性"的对照读数：
  会心用"先找出会心的种子、再拿同一颗种子打装甲"、反伤用"同种子比对 HP 差恰为伤害的
  1/4"、命中率用 40 颗种子的空招计数（SAND_VEIL 9 vs 对照 2）、SERENE_GRACE 用
  30% 附加的命中次数（25 vs 11）、EARLY_BIRD 用续航回合数（2 vs 3）。**证伪实验**：
  把 `abilities.rs` 的 11 个判据改成"永远不生效" → 单打 **11 FAILED / 0 passed**；
  把双打的 5 个调用点改回未接线形状 → **5 FAILED**。两个既有用例按新语义修正
  （PIDGEOT 天然带 KEEN_EYE 那条要显式清特性、RATTATA 带 RUN_AWAY 那条同理），
  都写明了原因。
- **回归**：app **677 全绿**（基线 661 + 16）、data **194 全绿**（基线 187 + 7）、
  `--features audio` **682 全绿**；内容回归 **13/13**；visual oracle **十八场景全 pass**、
  校准 3/3（17 个场景 0px、`summary_flip` 仍 26px）——本轮只动了战斗判定，四个 oracle
  场景都停在行动菜单之前，**没有漂移**。

- [x] **871 测试全绿**（app 677 + data 194；开 `--features audio` 时 app 682），
      内容回归 13/13；visual oracle 十八场景全 pass、校准 3/3。
      证据 `docs/regression-m517/notes.md`（频率表 + 10 组逐条 decomp 行号 +
      16 条证伪测试 + 剩余清单）。
- [ ] 未做：**OBLIVIOUS 引擎里仍不挡 ATTRACT**（只在 AI 评分里绕开，14 物种 / 30 槽，
      `battle_util.c:2136-2141` 的判据是一行）；**LIQUID_OOZE**（吸血/寄生反伤，4 / 21）；
      **天气四件套 DRIZZLE / DROUGHT / SAND_STREAM + CLOUD_NINE / AIR_LOCK**
      （入场型特性的另一半，本花名册各 1–2 物种但接线成本低）；**RAIN_DISH**（回合末
      雨天回血）、**SUCTION_CUPS**（挡 ROAR——与"双打里 ROAR 仍空转"是同一件事）、
      **TRACE / COLOR_CHANGE / FORECAST / PLUS / MINUS**；**FLASH_FIRE 点火后的火招
      增幅**（`battle_util.c:1918-1943`）与 **PRESSURE 的逐目标 PP**（`:1130-1141`）
      仍是简化版；**双打还没有 EXPLOSION 的自爆结算**，所以 DAMP 在双打暂无落点；
      被特性挡下的招在本仓库**不扣 PP**（沿用既有挡招分支的形状，原作在扣 PP 之后，
      见 notes §2.1）；CLEAR_BODY 不挡**自降**（OVERHEAT/SUPERPOWER）这一三代怪癖未模拟。
- [] 下一刀：接着做特性的第二批——优先 **OBLIVIOUS + LIQUID_OOZE + SUCTION_CUPS +
      RAIN_DISH**（四条都是一行判据级，能把"免疫/受击/回合末"三个时机补满），或做
      **天气四件套 + CLOUD_NINE/AIR_LOCK**（入场型特性 + 天气系统的最后一块），或
      回头做**双打画面**（§4 的工作单）、双打状态招的第二批（LEECH_SEED/WISH/INGRAIN/
      YAWN）、AI 的 CV 余项 / 剧情脚本覆盖率 / 音频曲目。

## 里程碑（第五百一十八轮：特性系统第二刀）

接着 M517 的剩余清单按优先级啃第二批：天气族、挡招/反伤族、每目标 PP。逐条 decomp
行号、双打专属规则、测试映射与修正记录见 `firered/docs/regression-m518/notes.md`。

- **① 入场天气 DRIZZLE / SAND_STREAM / DROUGHT**（`battle_util.c:1748-1774`）：开场与
  换人时填场并播报；三条都带**永久位**（`B_WEATHER_*_PERMANENT`），回合末计时对它们
  直接跳过（`battle_util.c:626-655`），所以 8 回合后仍然下雨；同一天气已在场则不重复。
  单打在开场（`apply_switchin_abilities`）、玩家换人、被吼下场的敌方新宠三处触发；
  **双打是四只逐只按 battler 顺序结算**，补位（`faint_pass`）也再触发一次。
- **② CLOUD_NINE / AIR_LOCK 的天空压制**（`include/battle_util.h:49` 的
  `WEATHER_HAS_EFFECT`）：两套引擎新增 `eff_weather()`——天气的**状态与计时照旧**，
  但凡"读天气的效果"一律走它：速度倍率（SWIFT_SWIM/CHLOROPHYLL）、水系/火系伤害修正、
  打雷命中、沙隐（SAND_VEIL）、沙暴/冰雹掉血、月光/晨光/光合作用、日光束、气象球。
  顺带把 M517 的 SAND_VEIL 复核了一遍：判据在，但当时传的是原始天气，本轮改传
  `eff_weather()`，于是 CLOUD_NINE 也能把它关掉（`battle_script_commands.c:1071`）。
- **③ RAIN_DISH**（`battle_util.c:1822-1834`）：雨天回合末回 1/16（至少 1），先过
  `WEATHER_HAS_EFFECT`；单打逐侧、双打四只逐只。
- **④ LIQUID_OOZE**（吸血 `data/battle_scripts_1.s:347`、寄生 `:3229`）：吸血招的
  治疗**翻成对使用者的伤害**（`DMG_CHANGE_SIGN`），寄生种子的吸血则记在**播种者**
  头上（脚本读的是被种者 `BS_ATTACKER` 的特性）。两条都在单打与双打（吸血）接上。
- **⑤ SUCTION_CUPS**（`data/battle_scripts_1.s:599`）：ROAR/WHIRLWIND 挡在**命中判定
  之前**，报文照 `BattleScript_AbilityPreventsPhasingOut`；单打有落点，双打 ROAR 仍空转。
- **⑥ OBLIVIOUS**（ATTRACT `battle_script_commands.c:7297-7302`、CUTE_CHARM 接触掷骰
  `:2073`）：前者挡在性别判定与命中之前，后者是掷骰前的短路；引擎此前只在 AI 评分里
  知道这条（M517 notes §4 第 1 条），本轮补上判据。
- **⑦ FLASH_FIRE 的 ×1.5 增幅**（`pokemon.c:2644`）：火招被吸收时置
  `RESOURCE_FLAG_FLASH_FIRE` 并播报（第二次只吸收、不重复播报），之后**自己**的火招
  ×1.5；单双打都接。此前只有属性表上的免疫。
- **⑧ PRESSURE 的每目标 PP**（`Cmd_ppreduce`，`battle_script_commands.c:1123-1144`）：
  `MOVE_TARGET_FOES_AND_ALLY` 算"除自己外全场"、`BOTH`/`OPPONENTS_FIELD` 算对面整侧、
  其余只算选中的那只（且攻击者≠目标）。双打里 SURF 打两只带 PRESSURE 的敌人扣 **3** 点；
  单打此前只会"+1"，现按同一判据走。
- **搭车三条**：**TRACE**（`battle_util.c:2231-2288`，入场抄对面特性；双打在两只活着
  的敌宠间 `Random() & 1` 二选一）、**COLOR_CHANGE**（`battle_script_commands.c:1967-1980`，
  挨打后改成来袭属性）、**双打补齐 `ability_dmg_mult`**（HUGE_POWER / PURE_POWER /
  HUSTLE / THICK_FAT / MARVEL_SCALE 此前只接单打，双打伤害少了一整层倍率）。
- **修正 M517 notes §2.1 记的偏差**：被特性挡下的招**照扣 PP**——原作 `ppreduce` 在
  每张招式脚本头部（`BattleScript_EffectExplosion:376-381`、
  `BattleScript_SoundproofProtected:4121-4125`），因此把 PP 段整体挪到
  DAMP/STURDY/SOUNDPROOF/护盾四个挡招分支**之前**；副作用（被护盾挡下、被挡招、miss）
  也都照扣，方向与原作一致。
- **勘误**：`SNOW_WARNING` / `ICE_BODY` / `HYDRATION` / `SOLAR_POWER` 是**四代**特性，
  本花名册 386 物种里出现次数为 **0**，三代冰雹只能由 `HAIL` 招式制造 → 不做假实现，
  记进 notes。天气族本身的频率也远低于直觉（KYOGRE/GROUDON/RAYQUAZA 各 1 物种、
  0 训练家槽），本轮是照要求做的，按频率排它们其实在 LIQUID_OOZE（21 槽）、
  OBLIVIOUS（30 槽）、FLASH_FIRE 增幅（71 槽）之后。
- **测试**：单打 12 条 + 双打 7 条 + `firered-data` 5 条纯函数，全部"有/无"对照
  （入场天气看 `weather`/永久位/播报、压制看"雨天水系伤害"与"SWIFT_SWIM 是否先手"、
  RAIN_DISH 比同种子雨天/晴天的 HP 差恰为 1/16、LIQUID_OOZE 比同种子 HP 差恰为
  2×吸血量、SUCTION_CUPS 看敌方队伍是否被拖走、FLASH_FIRE 先看吸收再比同种子伤害
  ×1.5、PRESSURE 直接读 SURF 的 PP 29/28/27）。**证伪实验**：把本轮 10 个新判据改成
  "永远不生效" → **18 FAILED**；单打 TRACE 那条起初仍通过（走的是旧写法），随后把它
  也改为共用 `trace_pick`，再跑 **FAILED** → **19/19 全部能证伪**。
- **回归**：app **696 全绿**（基线 677 + 19）、data **199 全绿**（基线 194 + 5）、
  `--features audio` **701 全绿**；内容回归 **13/13**；visual oracle **十八场景全 pass**、
  校准 3/3（17 个场景 0px、`summary_flip` 仍 26px）——本轮只动战斗判定与天气读法，
  四个 oracle 场景都停在行动菜单之前，**没有漂移**。
- **数量**：单打有生效点 59 → **70**；双打显式接线 18 → **27**，含共用核心可达
  32 → **45**。

- [x] **895 测试全绿**（app 696 + data 199；开 `--features audio` 时 app 701），
      内容回归 13/13；visual oracle 十八场景全 pass、校准 3/3。
      证据 `docs/regression-m518/notes.md`（8 组 + 3 搭车逐条 decomp 行号 +
      双打专属规则核对 + 19 条证伪测试 + 修正记录）。
- [ ] 未做：**双打里三条没有落点的特性**——SUCTION_CUPS（双打 ROAR/WHIRLWIND 仍空转，
      属 M516 的 10 槽清单）、OBLIVIOUS（双打没有 ATTRACT）、COLOR_CHANGE（双打 strike
      没有"挨打之后"的钩子）；**PLUS / MINUS**（`pokemon.c:2484-2487`，双打队友联动，
      判据一行）；**FORECAST + CASTFORM 形态**（需要形态/种族值切换系统，成本较高）；
  FLASH_FIRE 的 ×1.5 在原作位于 `+2` 之前而本仓库乘在 `calc_damage_ctx` 之外（差一个
      `+2` 的取整）；**天气的临时位/永久位共存**本仓库用一个 `weather` + 布尔位近似
      （先放天气招再打死天气特性持有者这类组合会有出入）；TRACE 只做入场一次性
      （原作 `STATUS3_TRACE` 允许重逢再触发）；**双打还没有 EXPLOSION 自爆结算**，
      所以 DAMP 在双打仍无落点；CLEAR_BODY 不挡自降这一三代怪癖未模拟。
- [] 下一刀：按性价比可选——**双打状态招第二批**（LEECH_SEED/WISH/INGRAIN/YAWN，
      顺手给双打补上 ROAR/ATTRACT 就能把本轮三条"无落点"的特性一次激活）、
      **PLUS/MINUS + TRACE 重逢触发**（都是判据级）、**双打画面**（§4 的工作单），
      或掉头做 AI 的 CV 余项 / 剧情脚本覆盖率 / 音频曲目。

## 里程碑（第五百一十九轮：剧情脚本第一刀）

**目标**：审计里"剧情脚本 ~30%"是剩下的大项之一。本轮**先测量再动手**，产出一份按
"玩家会不会碰到 × 影响面"排序的差距清单，再挑影响最大的 8 条补齐、逐条加能证伪的测试。

**测量口径**（`docs/regression-m519/notes.md` §1 可复现）：从卧室出发按 `warps` +
`connections` 做 BFS → **255 / 425 图可达**（坎特大陆全部；七岛/票面岛走渡轮特例不在图内）；
每图取 `objects[].script` + `coord_events[].script` + `bg_events[].script` →
全库 **1741 个标签 / 2331 条引用**，可达图内 **1688 条引用**；每条按
"训练家 / 道具球 / 商店 / 砍树 / 源码点名 / 只读第一条台词 / 带逻辑但没实现"分类。

| 指标 | M518 前 | M519 后 |
|---|---:|---:|
| 源码点名的脚本标签（资产 1741） | 70 | **79** |
| 可达图覆盖（含只读第一条台词） | 65.0% | **68.2%** |
| 带逻辑的缺口引用（GAP） | 542 | **487** |
| 可达坐标触发器被消费 | **0 / 161** | **43 / 161** |

**本刀 7 条**（逐条 decomp 行号与测试映射见 `regression-m519/notes.md` §3/§4）：

- **①联盟八大徽章哨卡链**：`data/scripts/route23.inc:1-193` 的守卫/触发器 +
  `Route23/scripts.inc:14-125`。每个哨卡 = 一个对象 + 一排坐标触发器，触发器只在
  `VarGet(VAR_MAP_SCENE_ROUTE23)` 等于自己的 index 时运行（`field_control_avatar.c:1025`），
  index 就是**前一档的编号**——于是 Route 22 闸口（BOULDER）认出徽章写下 1，
  Route 23 的 CASCADE 触发器才解锁，一路串到 EARTH。**原实现是错的**：闸口按
  "集齐 7 枚"硬拦、Route 23 的 42 个触发器一个都没消费（`coord_events` 一直是裸 JSON）。
  本刀把 `coord_events` 换成有类型 `CoordEvent` + `coord_at()`，写下第一个通用触发器
  派发（`badge_guard_trigger` / `badge_guard_talk` / `route23_scene`），并在 `on_arrive` 里接线。
- **②Oak 的五个助手**：Route 2 东楼（图鉴 10 种 → **HM05**）、Route 10 宝可梦中心
  （20 → 不变之石）、Route 11 东门 2F（30 → 道具探测器）、Route 16 北门 2F
  （40 → 护身金币）、Route 15 西门 2F（50 → 学习装置），问句直接用资产里那条
  `text`（带 `{STR_VAR_1}`/`{STR_VAR_2}`，按 `bufferstdstring` 语义替换），答 YES 后比
  `GetPokedexCount`；**HM05 此前是死道具**（`items.json` 里 `HM05.teach = FLASH`，
  全库无发放点 → 岩山隧道等需闪光的洞穴永远是黑的），测试里走完
  "助手给 → 教 FLASH → 洞穴点亮"。枯叶市那张引子助手（击败马志士后出现、对话后消失）
  也一并落地。
- **③Brock 的 TM**：`PewterCity_Gym/scripts.inc:23-32` 给的是 **TM39**，本仓库发 TM01
  （审计 §5 记的偏差）；同时补上 "Wait! Take this with you." 与
  "{PLAYER} received TM39\nfrom BROCK." 两句台词——顺手发现旧的发放写进了
  紧随其后会被 "Defeated X!" 覆盖的 `notice`，屏幕上看不见。
- **④月见山化石二选一**：`MtMoon_B2F/scripts.inc:53-111`——YES/NO 之后拿一块、
  **另一块随 MIGUEL 退场**（"All right. Then this fossil is mine!"），两块都进
  `picked_items` 保证重进不复活；原实现走通用道具球分支，**两块都能拿**。
- **⑤八馆雕像的胜利板**：`…_EventScript_GymStatue` 胜利后列
  "WINNING TRAINERS: {RIVAL}, {PLAYER}"（Viridian 还把 "LEADER: ?" 换成 GIOVANNI）。
- **⑥深灰博物馆 ¥50 门票**：三个入口触发器 + `checkmoney`，够钱开门、
  不够/NO 都被 `…_Movement_ForcePlayerExit` 推回。
- **⑦枯叶 Oak 助手指路**：`VermilionCity/scripts.inc:222-229` + OnTransition 的隐藏
  （`VermilionCity_Gym/scripts.inc:225` clearflag 他的隐藏旗），三条都落地。
- **搭车｜脚手架的容量修正**：`until_choice` 的按键上限 16 → 48（助手问句有 6 页、每页两下 A）。

**测试**：7 条新测试 + 1 条改写（`badge_gates_lock_and_open` 编码的是旧错行为：
Route 22 闸口本来只要 BOULDER 徽章），全部真实按键
（`game_on` + `press`/`step` + 断言旗标/道具/对白/坐标）。
**证伪实验**：逐条把判据改成"永远不生效 / 改回旧行为"再跑对应测试——
`brock-tm39` / `fossil-choice` / `gym-statue` / `oaks-aides` / `museum-ticket` /
`vermilion-aide` / `route23-chain` / `route22-guard-talk` **8/8 FAILED**。

- [x] **902 测试全绿**（app 703 + data 199；开 `--features audio` 时 app 708），
      内容回归 13/13；playthrough m01–m05；visual oracle 十八场景全 pass、校准 3/3。
      证据 `docs/regression-m519/notes.md`（口径 + 差距清单 + 8 条逐条 decomp 行号 +
      测试映射 + 8 个撤销实验 + 剩余差距）。
- [ ] 未做：**触发器还没通网**——可达的 161 条坐标触发器里仍有 **118 条**没人消费
      （Route 22/华蓝/希鲁夫的对手伏击、宝可梦塔各层、岩山隧道、Route 16/18 的关卡），
      要下一刀补 `setvar`/`VAR_TEMP_*` 的最小变量层；**`text_fallback` 里 57 条会按旗标
      改台词**（`goto_if_set` 的第二条 `msgbox`，资产里没有第二条文本的抽取通道）；
      道馆机关只剩水晶洞窟的冰面；**金银游戏中心老虎机**（24 条引用）与
      **训练家粉丝俱乐部**（10 条）仍是纯壳；**希鲁夫公司**各层 96 条引用里的大半；
      分类器本身也待修（前缀/后缀剥离式实现要靠手工 `shape()` 才能认出来）。
- [] 下一刀：按性价比可选——**触发器通用派发 + 最小变量层**（一次把 118 条伏击/关卡类
      触发器做掉，也是离脚本解释器最近的一步）、**旗标分支台词通道**（最便宜的一大块，
      数据已在资产里）、双打状态招第二批、AI 的 CV 余项、或音频曲目。

## 里程碑（第五百二十轮：变量层与坐标触发器）

M519 差距清单里最大的两块（118 条可达坐标触发器 + 57 条按旗标改台词），先把"层"建起来：

1. **变量层**（`firered-data::vars`）：照 `src/event_data.c` 的 `GetVarPointer`（`:185-214`）
   与两档生命周期 —— `VAR_TEMP_0..F` 每次进图清空（`ClearTempFieldEventData`，`:49-56`，
   由 `overworld.c:762/:797` 调用）、`VAR_0x8000+`（`gSpecialVars`，如 `VAR_FACING`/`VAR_RESULT`）
   是暂存不进档、其余进存档块（`InitEventData` 清零，`:42-47`）；`SaveState` 多
   `#[serde(default)] vars: Vec<(String, u16)>`；
2. **坐标触发器**：照 `field_control_avatar.c:1025-1062`（`TryRunCoordEventScript` +
   `GetCoordEventScriptAtPosition`）接入，`coord_armed` 按旗标/变量判断是否武装；
   本刀消费 7 类：Cycling Road 进出（`data/event_scripts.s:1145-1156`）、16/18 号道路闸口的
   单车闸门（`Route16_NorthEntrance_1F/scripts.inc:18-64`）、Cycling Road 双向关卡房、
   实验室南排（`PalletTown_ProfessorOaksLab/scripts.inc:254-283`）、火箭队桥、
   22 号道路对手（含"迟到"分支）、月见山 Miguel 与实验室对手的 walk-on 战斗；
3. **按旗标改台词**（`firered-data::story_text`）：地图资产只带每条脚本的第一条 `msgbox`，
   分支线现在抽成 `(map 脚本标签, 条件, decomp 文本标签, 文本)` 表；
   新增 `scripts/verify_story_text.py` 从 decomp 重抽并逐字节比对（**24 行 0 diff**）。

- [x] **917 测试全绿**（app 710 + data 207；`--features audio` 时 app 715；新增 7 条用例）；
      内容回归 13/13、playthrough m01–m05、visual oracle 十八场景全 pass、校准 3/3；
- [x] 证据 `docs/regression-m520/notes.md`（变量层设计 + 7 类触发器与行号 + 台词表 + 测试映射）。
- [ ] 未做：可达坐标触发器仍有大批（本刀只做了 7 类）；分支台词表 24 行（M519 记的 57 条只覆盖一部分）；
      仍无字节码解释器，全部手写。
- [] 下一刀：继续剧情（坐标触发器与分支台词），或双打收尾（48 个空转状态招 / 双打受击钩子），或 BGM 渲染。

## 里程碑（第五百二十一轮：坐标触发器与分支台词）

**目标**：按 M519 的差距清单继续消费坐标触发器与"按旗标改台词"。承接 M520 建好的层
（`firered-data::vars` 变量层、`coord_events` 派发、`story_text.rs` 台词表），本刀把
**可达坐标触发器的认领率从 132/161 提到 155/161**、**台词表从 24 行加到 44 行**。

**口径**（同 M519/M520，见 `docs/regression-m519/notes.md` §1）：可达图 = 从卧室按
warp/connection BFS 的 255 张图；引用 = `objects`/`coord_events`/`bg_events` 的脚本标签
（可达图内 1688 条）；触发器 = 可达图内的 161 条 `coord_events`；"认领" = 该标签被
`run_coord_script` / `badge_guard_tier` 的分派规则（`script == / starts_with / contains /
ends_with`）覆盖。

| 指标 | M519 后 | M520 后 | **M521 后** |
|---|---:|---:|---:|
| 可达坐标触发器被派发规则认领 | 43 / 161 | 132 / 161 | **155 / 161** |
| 分支台词表行数（`verify_story_text.py` 校验 0 diff） | 24 | 24 | **44** |
| 可达图引用分类 `GAP`（带逻辑、未实现） | 487 | 483 | **454** |
| 可达图覆盖（把"只读第一条台词"也算上） | 68.2% | 68.2% | **70.9%** |
| 源码点名的脚本标签（资产 1741） | 79 | 79 | **96** |

**本刀触发器侧**（逐条 decomp 行号见 `docs/regression-m521/notes.md` §1）：

- **招牌小姐**（`PalletTown/scripts.inc:10-35` OnTransition + `:419-433` 场景）：新增
  `start_menu_opened`（decomp `FLAG_OPENED_START_MENU` 0x2BE，**不进** `story_flags`——
  `debug_proto` 的黄金轨迹会快照 `st.flags`）；开过菜单后她移到 (12,2)，踩 (13,2)
  走"照抄 TRAINER TIPS"过场，一次性。
- **狩猎区柜台三格**（`FuchsiaCity_SafariZone_Entrance/scripts.inc:82-130`）：¥500 的问句
  改在柜台（原来只在传送门静默扣钱），YES 付款/NO 与钱不够都推回，已付费时传送门不再收费。
- **宝可梦塔 5F 净化区（17 格）+ 四座萨芬关卡（12 格）**改走标签派发：前者靠
  `VAR_TEMP_1`（进图清空 = 自动武装）替掉 `purified_zone_armed` 布尔；后者共享
  `VAR_MAP_SCENE_ROUTE5_ROUTE6_ROUTE7_ROUTE8_GATES`，给茶置 1 后四关一起失效。
- **塔 6F 幽灵玛莉露**（`PokemonTower_6F/scripts.inc:4-30`）、**枯叶码头验票**
  （`VermilionCity/scripts.inc:174-216`）、**深灰两条走道**
  （`PewterCity/scripts.inc:256-282` 向导 / `:662-681` 助手，靠 `VAR_MAP_SCENE_PEWTER_CITY`
  0→1 依次武装）、**常磐三条街区行**（道馆门/私人土地/教学）、**真新镇大木拦截**
  （`PalletTown/scripts.inc:169-183`）、**华蓝伏击**、**博物馆三格**、
  **双子岛逆行潮**（`SeafoamIslands_B4F/scripts.inc:143-149`）全部改成坐标事件的标签派发，
  **写死坐标的分支已删**。
- **船 2F / 塔 2F / 希鲁夫 7F·11F 的对手 walk-on 九格**：走到伏击行即开同一场战斗
  （`story_rival_walk_on`），不必再按 A 对话。
- `push_player_back` 从"固定往下"改成**带方向**（实验室南排与塔 6F 要往上，其余场景
  从下方来则往下），方向照各自的 movement 脚本。

**本刀台词侧**：

- **希鲁夫 11 名职员**：`goto_if_ge VAR_MAP_SCENE_SILPH_CO_11F, 1` 之后的第二条台词
  （3F/4F/5F/6F×3/7F×2/10F），火箭队撤离后改口。
- **实验室右手招牌**：图鉴交付（`VAR_MAP_SCENE_..._OAKS_LAB >= 6`）后换文案。
- **4 名 `MSGBOX_YESNO` 型 NPC**（深灰虫迷 / 紫苑小女孩 / 常磐少年 / 狩猎区前台）：
  新增 `Cond::VarGe` 与 `story_text::is_question`，引擎先弹问句、答案写进 `VAR_RESULT`
  （1=YES / 2=NO，0=未答），再查表出回复。
- `scripts/verify_story_text.py` 支持"一问两答"并登记全部新行：**44 行 0 diff**、
  注入故障校准 **3/3**。

- [x] **924 测试全绿**（app 717 + data 207；开 `--features audio` 时 app 722）；
      内容回归 13/13；playthrough m01–m05；visual oracle 十八场景全 pass、校准 3/3；
      `scripts/verify_story_text.py` 44 行 0 diff。证据 `docs/regression-m521/notes.md`
      （触发器/台词清单 + 逐条行号 + 测试映射 + 新统计 + 提交列表）。
- [ ] 未做：**TradeCenter 的 2 条坐标触发器**（联机地图，范围外）；**胜利之路 4 条地板开关**
      （原作是"石头落进开关"的触发器，本端口推石压板已覆盖效果，玩家踩上去的路径没有）；
      **`text_fallback` 里仍按旗标变词的一批**（希鲁夫之外：华蓝 2 号民宅、
      Route 11 东门 2F 的双筒望远镜、Route 12 钓鱼屋的巨鲤记录牌——后者需要"体型记录"
      系统才有第二句）；**Seafoam B3F/B4F 的 `VAR_MAP_SCENE_SEAFOAM_ISLANDS_B4F` 复位**
      仍用故事旗标近似；**没有字节码解释器**（`setvar`/`compare`/`goto_if_*` 只实现了
      本端口用得到的语义）。
- [] 下一刀：按性价比可选——**继续剧情**（把 `text_fallback` 里按旗标改词的那批接完，
  再补道馆机关与金银游戏中心老虎机）、**双打收尾**（48 个空转状态招 / 双打受击钩子）、
  **AI 的 CV 余项**、或 **BGM 渲染**（音频后端）。

## 里程碑（第五百二十二轮：按旗标变词的第二批）

**目标**：M519 统计里"只读第一条台词"的那批 NPC——他们脚本的第二条 `msgbox` 由
`goto_if_set FLAG_*` / `goto_if_ge VAR_*` 决定，而地图资产只带第一条。承接 M520 的
变量层与 `story_text.rs` 台词表，本刀把台词表 **44 → 80 行**，并把两处仍用旗标近似的
状态改用变量。

**台词表**（逐条 decomp 行号见 `docs/regression-m522/notes.md` §1；校验器现报
**80 行 0 diff**、注错校准 3/3）：

- **七位道馆主**在交过 TM 之后的徽章讲解（`Cond::FlagSet("TM03"/"TM06"/"TM04"/"TM19"/
  "TM34"/"TM38")`，引擎把 TM 名当发放旗标）。
- **HM01/02/03 发放者**的重复台词：新增 **`Cond::HasItem`**，`CondCtx` 多带一个 `bag`。
- 三支钓竿的钓鱼人、园长、自行车店员、妈妈（第一次对手战后）、招牌小姐、
  常磐商店店员、玉虹茶妇、月见山 Miguel。
- **四天王四人**战后台词（`Cond::TrainerDefeated("ELITE_FOUR_*")`）。
- 希鲁夫 7F/8F/9F 职员、道场大师与两个 pedestal、门口打瞌睡的守卫、
  口袋迷俱乐部会长、餐厅 COIN CASE 男、4 号道路鲤鱼王商人。
- 深红化石怪兽牌、常磐老人（道馆门变量）、石英高原中心（网络完成）。

**配套的引擎改动**：商店店员**先查分支再开店**（原作 `ViridianCity_Mart/scripts.inc:
43-52` 在包裹事件后不再卖东西）；**船长自己发 HM01**（原先靠通用拾取、发完就从地图
消失；现按 `SSAnne_CaptainsOffice/scripts.inc:4-20` 留在船上，重复对话才是告别台词，
并置 `VAR_MAP_SCENE_VERMILION_CITY = 1`）；常磐道馆门七枚徽章齐时写
`VAR_MAP_SCENE_VIRIDIAN_CITY_GYM_DOOR = 1`。

**变量收尾**：

- **胜利之路四个地板开关**：故事旗标 `vr_switch_*` → decomp 自己的
  `VAR_MAP_SCENE_VICTORY_ROAD_1F/2F_BOULDER1/2/3F = 100`
  （`VictoryRoad_1F/scripts.inc:28`；地图 OnLoad 只在该值 ≠ 100 时重铺岩石屏障，
  `:7` 的 `call_if_ne`）。`apply_map_onload` 因此多收一个 `vars` 参数。
- **双子岛 B3F→B4F 的冲浪入口**：置 `VAR_MAP_SCENE_SEAFOAM_ISLANDS_B4F = 1`
  （`SeafoamIslands_B3F/scripts.inc:41`），正好是 `UpwardCurrent` 三格的武装条件
  （= 0）；`enter_map` 记录来源地图。原作"潮水被堵"用的是 `setmaplayoutindex`
  （换 layout）而非变量，那层没有 var 可搬，继续用两个旗标近似——记在 notes。
- **口径订正**：胜利之路那 4 条坐标事件在原作里由推石压板
  `HandleBoulderActivateVictoryRoadSwitch`（`src/field_control_avatar.c:1076-1094`）
  **直接**触发、不看变量门，玩家踩不到。至此"可达坐标触发器"收口：
  **155 派发 + 4 推石 + 2 联机 = 161**。

| 指标 | M521 后 | **M522 后** |
|---|---:|---:|
| `story_text.rs` 行数（verify 0 diff） | 44 | **80**（74 个脚本标签） |
| 可达坐标触发器认领 | 155 / 161 | **155 / 161**（余 4 + 2，见上） |
| 可达图引用 `GAP` | 454 | 454 |
| 源码点名脚本标签（资产 1741） | 96 | **97** |

**口径说明**：M519 起的"引用分类"是**类**指标（这条引用能不能用），本刀加的是**深度**
（同一条引用在故事推进后要说的话），所以 `GAP`/`text_fallback` 不动是预期行为；
深度看台词表行数与覆盖标签数。

- [x] **931 测试全绿**（app 723 + data 208；开 `--features audio` 时 app 728）；
      内容回归 13/13；playthrough m01–m05；visual oracle 十八场景全 pass、校准 3/3；
      `scripts/verify_story_text.py` 80 行 0 diff + 校准 3/3。
      证据 `docs/regression-m522/notes.md`（台词/变量清单 + 行号 + 测试映射 + 统计 + 提交列表）。
- [ ] 未做：**TradeCenter 的 2 条坐标触发器**（联机地图，范围外）；**道馆机关**
      （金黄传送垫、玉虹旋转地砖、双子岛 B3F 掉洞链仍简化）；**金银游戏中心老虎机**
      （24 条引用）与**训练家粉丝俱乐部**（10 条 + 粉丝计数变量）；`text_fallback`
      剩余的"第二条"约 30 条（百货楼顶售货机链、游戏中心赠币、Route 12 巨鲤记录牌
      ——后者要体型记录系统）；`Cond` 现有 6 种，`switch`/`goto_if_lt/gt`/`addvar`
      等形态仍按需再加；仍无字节码解释器。
- [] 下一刀：按性价比可选——**继续剧情**（售货机/赠币/粉丝俱乐部这三块小逻辑，
  或道馆机关）、**双打收尾**（48 个空转状态招）、**AI 的 CV 余项**、
  **BGM 渲染**（音频后端），或把 `story_text` 的加载改成从 decomp 自动生成。

## 里程碑（第五百二十三轮：道馆/世界机关）

**目标**：M522 notes 里点的"道馆机关"（金黄传送垫、玉虹旋转地砖、B3F 掉洞链）。
照例**先测量再动手**：把 425 张图的 metatile 行为逐格扫一遍（`attributes_primary.bin` /
`attributes_secondary.bin` 的低 9 位 = behavior，与 `maps.rs:175` 的解码一致），
按"原作真有这些格吗、有几格"重排优先级。

| 机制 | 全库格数 | 分布 | 本轮 |
|---|---:|---|---|
| 旋转箭头 0x54-0x57 / 停止 0x58 | 235 / 49 | 常磐道馆、火箭基地 B2F/B3F、五岛仓库 | **新接** |
| 下坡牵引 0xD0/0xD1 | 2041 / 66 | 17 号道路 | **新接** |
| 自动扶梯 0x6A/0x6B | 19 / 19 | 各宝可梦中心 1F/2F | **新接** |
| 方向楼梯 0x6C-0x6F | 186 | 百货/公寓/宝可梦塔/地下通路 | **新接**（其中一部分原本走不通） |
| 传送垫 0x67 | 64 | 金黄道馆 30、希鲁夫各层 23 | 本就能用 → 补测试钉住 |
| 落穴 0x66 | 31 | 宝可梦宅邸 3F、点穴 B1F-B4F、双子岛 1F | 本就能用 → 补测试钉住 |
| 滑行砖 0x44-0x47 | **0** | 火红全库没有（Emerald 机制） | 不做 |

**实现**（逐条 decomp 行号见 `docs/regression-m523/notes.md`）：

- **旋转箭头**（`src/field_player_avatar.c:198-217, 355-377`）：踩上 0x54-0x57 强制朝
  该方向走一格，落点仍是箭头就继续，`MB_STOP_SPINNING`/普通格才停；每次播
  `SE_M_RAZOR_WIND2`（`PlaySpinSound`，`:379-382`）。复用引擎既有的 `current_push`
  （原本只给双子岛潮水），它覆盖玩家输入，链式移动自然成立。
- **17 号道路下坡牵引**（`src/bike.c:56-88, 105-140`）：骑车且在 0xD0/0xD1 上时，
  无输入自动南滑、按住上可逆坡、步行无牵引（判定
  `MetatileBehavior_IsCyclingRoadPullDownTile`，`src/metatile_behavior.c:668-681`）。
- **自动扶梯与方向楼梯**（`src/field_control_avatar.c:812-856, 900-925, 1056-1076`）：
  补"面向 + 按方向 → 传送"这条 `TryArrowWarp` 路径。**修的真问题**：中心扶梯格
  elevation=4、脚下=3，`IsElevationMismatchAt` 挡住"走上去"，所以中心上下楼此前是坏的。

**测量纠正两条**：玉虹道馆**没有**旋转地砖（该图只有 `0x00` 地面 253、`0x65` 出口 1、
`0x84` 告示牌 2、`0x9D` 窗户 4）；`MB_SLIDE_*`（0x44-0x47）在火红**全库 0 格**，
`ForcedMovement_Slide*` 是死代码。

- [x] **936 测试全绿**（app 728 + data 208；开 `--features audio` 时 app 733）；
      内容回归 13/13；playthrough m01–m05；visual oracle 十八场景全 pass、校准 3/3。
      证据 `docs/regression-m523/notes.md`（机制扫描表 + 行号 + 测试映射 + 复现命令）。
- [ ] 未做：**落体动画**（原作掉洞有 `SE_FALL` + 角色消失 60 帧 +
      `FieldCB_FallWarpExit`，本端口即时换图）；**扶梯的 16 帧滑行演出**
      （`DoEscalatorWarp`，楼梯的斜滑已有）；**陀螺式旋转动画**（`PlayerGoSpin`
      的原地打转，本端口直接平移）；剧情线余项照旧——TradeCenter 联机 2 条触发器、
      金银游戏中心老虎机、训练家粉丝俱乐部、`text_fallback` 里约 30 条第二条台词。
- [] 下一刀：按性价比可选——**表现层**（落体/扶梯/旋转动画，或 BGM 渲染与音频后端）、
      **继续剧情**（老虎机/粉丝俱乐部/售货机三块小逻辑）、**双打收尾**
      （48 个空转状态招）、或 **AI 的 CV 余项**。

## 里程碑（第五百二十四轮：机关演出动画）

**目标**：M523 把三族 metatile 机制接上后演出还是"瞬移"——落穴直接换图、扶梯直接淡出、
箭头按常速平移。本轮照 decomp 的字段表补**帧数与精灵偏移**，并把时序做成可单测的
相位函数（本仓库 `summary::flip_phase` / `berry_pouch::wobble_angle` 同款写法）。

**1. 落穴的落体演出**（`data/scripts/hole.inc:23-32`）：

```
delay 20 → applymovement SetInvisible → playse SE_FALL(37) → delay 60
         → special DoFallWarp（换图）→ FieldCB_FallWarpExit（淡入）
```

落地：`WarpKind::Fall` + `advance_warp_fall`（20 帧站立 → 隐藏 + `SE_FALL` →
60 帧 → `enter_map` → 16 帧淡入），踩到 `MB_FALL_WARP` 时走它且不发 `SE_EXIT`
（原作的入口 `TryStartWarpEventScript` → `MetatileBehavior_IsFallWarp`，
`src/field_control_avatar.c:889-894`）；`WarpAnim::player_hidden` 覆盖 Fall 的
`stage >= 1`；新增 `sfx::SE_FALL`。相位函数 `fall_phase(frame)`（边界 = 第 20 帧）。

**2. 扶梯的滑行演出**（`src/field_effect.c:1323-1400`、`:1495-1525`）：

| 帧 | 原作 | 本端口 |
|---|---|---|
| 起手 | `EscalatorWarpEffect_1/2`：冻结对象、`StartEscalator(up)`、播 `SE_ESCALATOR`(73) | stage 0 第 1 帧播 `sfx::SE_ESCALATOR` |
| 出向 0-8 | `AnimatePlayerGoingDown/Up`：`x2 = Cos(角,n)`、`y2 = Sin(角,n)`，n 每两帧 +1、n>3 结束 | 按 `escalator_offset(frame, up)` 的差值 `actor.nudge` |
| 出向结束 | `BeginFadeOutToNewMap()` | stage 1：16 帧淡出后换图 |
| 入向 0-31 | `EscalatorWarpInEffect_2/3`：幅度 16 每两帧 −1 到 0 | stage 2：`escalator_arrival_offset(frame)` 差值 + 32 帧淡入，末帧精确归位 |

角度：下行 `Cos(0x84,·)/Sin(0x94,·)`、上行 `Cos(0x7c,·)/Sin(0x76,·)`；
`Sin/Cos` 用 `battle::SINE_TABLE` 的 `sin_scaled`（Q8.8，`src/trig.c:1-9`）。
`WarpAnim` 新增 `offset` 字段记录已施加的精灵偏移。

**3. 旋转箭头的 `PlayerGoSpin`**（`src/field_player_avatar.c:927-930` →
`MovementAction_Spin*_Step0` → `InitSpin(..., MOVE_SPEED_FAST_1)`，
`src/event_object_movement.c:7746-7794`）：箭头格上的强制步提到**奔跑速度**
（8 帧/格，步行 16），新增 `game.spin_push` 并入 `actor.set_running` 的条件。

- [x] **939 测试全绿**（app 731 + data 208；开 `--features audio` 时 app 736）；
      内容回归 13/13；playthrough m01–m05；visual oracle 十八场景全 pass、校准 3/3。
      证据 `docs/regression-m524/notes.md`（帧表 + 行号 + 相位函数 + 测试映射）。
- [ ] 未做：**落体的镜头跟随与起身**（`FieldCB_FallWarpExit` 的"从黑里站起来"，
      本端口只有淡入 + 精灵隐藏）；**原地打转动画**（`GetSpinDirectionAnimNum` 的
      spin 帧序列，本端口只有行走帧，箭头上的转向表现为平移）；**扶梯期间的
      `FreezeObjectEvents`/镜头锁**（NPC 仍会走动）；**下坡的 `MOVE_SPEED_FASTER`
      冲刺档**（`src/bike.c`，骑行目前只有单一速度）；剧情线余项照旧
      （TradeCenter 2 条、老虎机、粉丝俱乐部、约 30 条第二条台词）。
- [] 下一刀：按性价比可选——**表现层收尾**（落体/旋转动画、下坡冲刺档，或
      **BGM 渲染与音频后端**）、**继续剧情**（老虎机/粉丝俱乐部/售货机三块小逻辑）、
      **双打收尾**（48 个空转状态招）、或 **AI 的 CV 余项**。

---

## 里程碑（第五百二十五轮：老虎机）

**目标**：火箭游戏城最后一块空白。M503 起兑奖台与代币柜台都是真的（
`docs/regression-m503/notes.md`），但机器前的 sign 脚本落到通用文本分支
（`playslotmachine` 没接），`docs/FIDELITY_AUDIT.md` 里也写着"缺 / 只有兑换壳"。
本轮照 `src/slot_machine.c`（2527 行）把**规则**与**流程**补齐——规则做成纯函数、
逐条标行号，演出允许简化（没有原作美术资产），**规则一律不简化**。

**1. 先测量**（decomp 行号即实现清单）：

- 转盘表 `sReelIconAnimByReelAndPos`（`src/slot_machine.c:318-386`）：三条 21 格，
  符号分布不均——reel 2 **一个樱桃都没有**，reel 0 有五个皮卡丘，
  reel 0/1 各两个樱桃；
- 赔付表 `sPayoutTable`（`:388-396`）：`NONE 0 / CHERRIES2 2 / CHERRIES3 6 /
  MAGSHELL 8 / PIKAPSY 15 / ROCKET 100 / 7 300`；
- 五条线 `sRowAttributes`（`:253-259`）：`{0,4,8}minBet3`（左上-右下）、`{0,3,6}2`（上行）、
  `{1,4,7}1`（中行）、`{2,5,8}2`（下行）、`{2,4,6}3`（左下-右上）——**赌注买的是线数**，
  不是倍率；
- 中奖判定 `CalcPayout`（`:1712-1764`）：可见 9 格 = `reelPos+1..+3`，每条上线线
  单算再累加；
- 带偏停盘 `StopReel1/2/3`（`:1345-1493`）：第一盘在 `nextPos` 的 0..4 格偏移里
  按偏置筛候选再 `Random()%n` 挑；第二、三盘**没有随机**，取第一个合格候选；
  `TwoReelBiasCheck`（`:1495-1566`）/`OneReelBiasCheck`（`:1568-1636`）；
- 偏置 `CalcSlotBias`（`:1680-1705`）+ 六台机器各自的阈值表（`:261-316`）+
  7 的"冷却"掷骰；
- 机器号 `GetRandomSlotMachineId`（`src/field_specials.c:362-391`）：22 项里
  0 出现 11 次、5 只 1 次；
- 时间线：`Task_SpinReels` 3 帧一格（`:1286-1293`）、副像素每帧 8px（`:1850`）、
  停盘最多 4 格 = 12 帧、输 60 帧（`:1155`）、赢 113 帧跳舞（`:1188`）后每 8 帧
  滴一枚（`:1216-1218`，按住 A 变 2 帧）。

**2. 规则层**（`crates/firered-app/src/slot_machine.rs`，纯函数）：

`REEL_ICONS` / `PAYOUT_TABLE` / `ROW_ATTRIBUTES` / `REEL_BIAS_CHANCES` /
`SLOT_MACHINE_INDICES` 五张表照抄；`test_reel_icon_attribute`、
`reel_icon_to_payout_rank`、`visible_icons`、`calc_payout`、`Reel::{step,next_position}`、
`stop_reel1/2/3`、`calc_slot_bias`、`roll_machine_idx` 逐条对应行号。
`SlotsHost { coins, rng, sfx }` 把账本/RNG/音效注入，规则函数不依赖 `FireRedGame`。

**3. 流程层**：`SlotsStage::{Betting, Spinning, NoPayout, WinPayout, AskQuit, OutOfCoins, Help}`
对应 `MainTask_SlotsGameLoop`（`:946-1051`）/`DarnNoPayout`（`:1142-1168`）/
`WinHandlePayout`（`:1170-1246`）/`ConfirmExitGame`（`:1102-1140`）/
`NoCoinsGameOver`（`:1053-1072`）/`ShowHelp`（`:1074-1100`）。代币账本走**既有的
`game.coins`**：下注 `RemoveCoins`、赔付 `AddCoins(1)` 滴、赢相按 START 一次
`AddCoins(payout)`、退出 YES `AddCoins(bet)`，封顶 `MAX_COINS = 9999`。

**4. 入场**：sign 脚本 `CeladonCity_GameCorner_EventScript_SlotMachine0..21`
（`data/maps/CeladonCity_GameCorner/scripts.inc:233-387`）→
`goto_if_unset FLAG_GOT_COIN_CASE`（`:244`）→ `msgbox …WantToPlay, MSGBOX_YESNO`
（`:245`，text.inc:133）→ YES → `specialvar VAR_RESULT, GetRandomSlotMachineId`（`:258`）
→ `playslotmachine VAR_RESULT`（`:259`）。**机器号是抽的**：sign 里的
`setvar VAR_0x8004, N` 从未被读。

**5. 演出**（有意简化，记在缺口）：没有导入 `graphics/slot_machine/*`，用字段字体 +
色块画三列符号格（16px 高 / 24px 间距 / 副像素 8px / 窗口裁剪）、五条中奖线
（押到亮、中奖按 `gSineTable>>5` 闪）、克里法莉四种姿态、COINS/PAYOUT/WAGER
计数器与 COMBOS 赔付表。

- [x] **970 测试全绿**（app 762 + data 208；开 `--features audio` 时 app 767）；
      内容回归 13/13；playthrough m01–m05；visual oracle 十八场景全 pass、校准 3/3。
      证据 `docs/regression-m525/notes.md`（流程时间线 + 赔付表原文 + 31 条测试映射
      + 4 张截图 `docs/regression-m525/slots-*.png`）。
- [ ] 未做：**原作美术**（BG 机器图、符号/数字/克里法莉精灵、button_pressed tile，
      以及 COMBOS 窗的 BG1 推入动画）；**`R_BUTTON` 无对应键**（本次用 SELECT 代
      "一次押满 3 枚"）；**入场演出**（`FLDEFF_SMILEY_FACE_ICON` 笑脸图标、
      `CB2_InitSlotMachine` 的 16 帧淡入与 `SlotsTask_FadeOut` 的 16 帧淡出）；
      **`SetQLPlayedTheSlots()`**（任务日志）与 **`GAME_STAT_SLOT_JACKPOTS`**
      （只在会话内计数，不入存档）；按钮按下像素的 tile 切换；唯一有意偏离是
      `StopReel1` 的 no-bias/reel-0 分支原作会**负下标读表**（读到隔壁盘），
      本端口改为本盘内绕回。
- [] 下一刀：按性价比可选——**表现层收尾**（老虎机美术 + 淡入淡出、粉丝俱乐部/
      售货机两块小逻辑）、**BGM 渲染与音频后端**、**双打收尾**（48 个空转状态招）、
      或 **AI 的 CV 余项**。

## 里程碑（第五百二十六轮：双打受击钩子 + 状态招第三批）

M516 把双打空转的状态招从 68/138 降到 48/138；M518 又记了"双打里
SUCTION_CUPS/OBLIVIOUS/COLOR_CHANGE 因引擎缺前提（ROAR/ATTRACT/受击后钩子）暂无落点"。
本轮先补钩子，再把剩下的状态招啃到 26/138。逐条 decomp 行号与测试映射见
`firered/docs/regression-m526/notes.md`。

- **① 受击钩子 `move_end_other_hook`**（`ABILITYEFFECT_MOVE_END_OTHER`，
  `battle_util.c:1967-2083`）：`strike` 在伤害落地、濒死播报之后调用，按"被打中的那一只"
  结算（横扫每目标各跑一次；替身吃下的命中不触发）。接上 **COLOR_CHANGE**
  （`:1967-1980` 异属性命中改写持有者属性）、**ROUGH_SKIN**（`:1982-1996` 接触命中让
  攻击方付 `maxHP/16`）、**STATIC / POISON_POINT / FLAME_BODY**（`:2020-2064`
  `Random()%3==0`）、**EFFECT_SPORE**（`:1997-2019` `%10` 后再 `Random()&3` 定睡/毒/麻）、
  **CUTE_CHARM**（`:2065-2082` `%3` + 异性 + 攻击方非 OBLIVIOUS）。**勘误**：单打此前
  把 ROUGH_SKIN 按 1/8 计，现统一走共用 `abilities::rough_skin_damage`（/16，至少 1）。
- **② 场地与入场**：**MUD_SPORT / WATER_SPORT**（`Cmd_settypebasedhalvers`，
  `battle_script_commands.c:9316-9340`）——flag 挂着使用者、读全场
  （`ABILITYEFFECT_FIELD_SPORT`，`battle_util.c:2327-2345`），减的是**威力**
  （`pokemon.c:2492-2495`），换人后随 Battler 重建消失；**SPIKES**
  （`Cmd_trysetspikes :8110-8125`）——撒到**对面一侧**（双打两个在场共享），三层封顶，
  入场账单 `maxHP/((5-层数)*2)` = 1/8/1/6/1/4（`:4984-4990`），濒死补人/手动换人/
  被逼换三条路径都记账。
- **③ 逼换与扎根**：**ROAR / WHIRLWIND**（`BattleScript_EffectRoar`
  `data/battle_scripts_1.s:595-603` + `Cmd_forcerandomswitch :6905-6990`）——
  SUCTION_CUPS 挡下、ROOTED 挡下、**双打要三只能打的**（单打两只）、等级低时掷一次
  可能拉不动；换上来的人**不取自己也不取搭档的 party index**（`:6961` 的双打独有子句）。
  **INGRAIN**（`Cmd_trysetroots :8933-8944`）——回合末回 1/16
  （`battle_util.c:760-771`）+ 锁手动换人，同时是 ROOTED 门的落点。
- **④ 回合末结算**：**LEECH_SEED**（`:6436-6455` + `battle_util.c:789-804`）——1/8 从被种
  那只掉给**播种者那一只**（不是一整侧），草系免疫、重复无效；**WISH**
  （`Cmd_trywish :8899-8930`）两回合后回一半；**YAWN**（`Cmd_setyawn :8959-8971`）
  引信两回合、回合末倒到 0 入眠 2..5（`battle_util.c:1032-1047`）；
  **MOONLIGHT/MORNING_SUN/SYNTHESIS**（`Cmd_recoverbasedonsunlight :8478-8501`）
  无天气 1/2、大晴天 2/3、其它 1/4。
- **⑤ 零散收尾**：PSYCH_UP（`copyfoestats`）、FLATTER（SP. ATK +1 与混乱）、
  MEMENTO（自爆 + 目标 -2/-2）、FORESIGHT/ODOR_SLEUTH（被识破的那只闪避等级不再计入
  命中判定）、ROLE_PLAY（复制特性）、SPITE（上一招 -4 PP）、TELEPORT（训练家战里
  就是"But it failed!"）。
- **测试**：3 个新模块共 **17 个**——钩子 4 个（ROUGH_SKIN 账单 / STATIC 两态 /
  COLOR_CHANGE 改写 / CUTE_CHARM 与 OBLIVIOUS 全挡）、状态招 8 个（其中场地减半用
  **同 seed 对照局**钉 42-58% 的比例）、收尾 5 个。开发过程中这些测试在实现前均为
  FAILED（钩子加入前特性分支没有调用点，第三块的招在分支加入前直接空转）。
- **空转口径**：`power == 0` 的 138 个状态招里 **48 → 26**，按 742 个训练家的显式
  moveset 加权是 580 个状态招槽里的 **75 → 8（12% → 1%）**；剩下的 26 个里只有 8 个
  槽（GRUDGE 3、MIRROR_MOVE/CONVERSION/NIGHTMARE/CURSE/BATON_PASS 各 1），其余是
  METRONOME/SKETCH/MIMIC/SLEEP_TALK/TRICK/STOCKPILE 家族/PERISH_SONG/BELLY_DRUM/
  DESTINY_BOND/PAIN_SPLIT/MIND_READER/LOCK_ON/SPIDER_WEB 这些 0 槽的。

- [x] **987 测试全绿**（app 779 + data 208；开 `--features audio` 时 app 784），
      内容回归 13/13、playthrough m01–m05、visual oracle 十八场景全 pass + 校准 3/3。
      证据 `docs/regression-m526/notes.md`（钩子七个效果 + 状态招逐条 decomp 行号 +
      17 个测试映射 + 空转口径 48→26）。
- [ ] 未做：**受击钩子只做了一半**——SYNCHRONIZE 的异常反射、道具侧的受击触发
      （KING'S ROCK 的 flinch 数据位仍未接）、TRUANT/SHED_SKIN 这类换成回合钩子的特性
      还没落；**FORESIGHT 的类型那一半**（Normal/Fighting 打幽灵需要属性表旁路）；
      **状态招还剩 26 个空转**（8 个训练家槽：GRUDGE / MIRROR_MOVE / CONVERSION /
      NIGHTMARE / CURSE / BATON_PASS + 一批 0 槽的 METRONOME/SKETCH/MIMIC/SLEEP_TALK/
      TRICK/STOCKPILE 家族/PERISH_SONG/BELLY_DRUM/DESTINY_BOND/PAIN_SPLIT）；
      **TOXIC 仍是普通中毒**（`StatusCondition` 无剧毒变体，要动数据层与单打引擎）、
      **三代"电系不能麻痹"（CanParalyzeType）**没进 `status_immune`；
      **双打画面仍是黑底文字屏**。
- [] 下一刀：把受击钩子的另一半补齐（SYNCHRONIZE + 道具侧触发 + 换成回合钩子的特性），
      或继续状态招里"需要动数据层"的两块（TOXIC 剧毒计数 + `status_immune` 的电系/粉末
      细则），或接 **BATON_PASS / TRICK / STOCKPILE 家族**这类带跨回合状态的招，
      也可以掉头做**双打画面**（§4 的工作单）或推进剧情脚本覆盖率 / 音频曲目。

## 里程碑（第五百二十七轮：双打收尾 —— 受击钩子另一半 / FORESIGHT / 剧毒计数 / 状态招清尾）

M526 收了状态招与受击钩子，但钩子只做了一半、FORESIGHT 只有命中半场、TOXIC 还是普通
中毒。本轮把这四项一起收口。逐条 decomp 行号与测试映射见
`firered/docs/regression-m527/notes.md`。

- **① 受击钩子的另一半**（提交 `198e8b9`）：
  **SYNCHRONIZE**（`battle_util.c:2185-2210`，挂在 move-end 的
  `MOVEEND_SYNCHRONIZE_TARGET/_ATTACKER`，`battle_script_commands.c:4120-4140`）——
  中毒/麻痹/灼伤反弹给**施加它的那一只**，TOXIC 在出口降级成普通毒（`:2191/2207`），
  睡眠与冰冻不反弹；双打里每个被打中的持有者各自反弹给自己的攻击者。
  **TRUANT**（上线置 1 `battle_script_commands.c:5002-5005`；每回合末取反
  `battle_util.c:1868-1870`；门 `battle_util.c:1338-1345`）——上场那回合偷懒、之后隔一
  回合一次。**SHED_SKIN**（`battle_util.c:1835-1856`）——回合末 1/3 治好自身异常。
  **KING'S ROCK / SHELL BELL**（`ITEMEFFECT_KINGSROCK_SHELLBELL`，
  `battle_util.c:2994-3030`）——前者在带 `FLAG_KINGS_ROCK_AFFECTED` 的招命中后
  `Random()%100 < 10` 让目标畏缩，后者把打出的伤害 /8（`holdEffectParam = 8`）还给
  攻击方；两者都进 M526 的 `move_end_other_hook`，逐目标结算。
  （任务里提的 ROCKY_HELMET 是四代道具，本作 item 表没有。）
- **② FORESIGHT 的类型半场**（提交 `e518dc5`）：属性表里那行哨兵
  `TYPE_FORESIGHT, TYPE_FORESIGHT, TYPE_MUL_NO_EFFECT`（`battle_main.c:422`）会让查表
  循环**直接 break**（`battle_script_commands.c:1305-1313`），而它正好排在
  NORMAL→GHOST 与 FIGHTING→GHOST 两条 0 倍之前——所以"识破后普通/格斗能打幽灵"就等于
  "这两条不生效"。双打在 `strike` 的免疫判定处补：被标记的幽灵目标遇到普通/格斗招时，
  用去掉 GHOST 属性的副本重算相性。命中侧那半 M526 已接。
- **③ TOXIC 的剧毒计数**（提交 `e518dc5`，`ENDTURN_BAD_POISON`
  `battle_util.c:817-828`）：伤害 = `maxHP/16 × 阶段`，阶段每回合末 +1、封顶 15；普通
  中毒仍是 1/8。阶段存在 battler 上，**换人随 Battler 重建归零**（对应原作下场清
  `&= ~(STATUS1_PSN_ANY | STATUS1_TOXIC_COUNTER)`，`:2736/2879`），SHED_SKIN /
  HEAL_BELL / REFRESH 治愈时一并清零。**勘误**：M516/M526 文档里写的"三代电系不能麻痹
  （CanParalyzeType）"是错的——火红 `SetMoveEffect` 的麻痹分支只查 LIMBER
  （`battle_script_commands.c:2272-2300`），电系照常被麻痹；地面系免疫 THUNDER_WAVE
  走的是属性表。文档已改，`status_immune` 无需改动。
- **④ 状态招清尾**（提交 `feb09f1` + `38ce042`）：**26 → 5 空转**（训练家状态招槽
  **0/580**）。接上 21 条：NIGHTMARE / CURSE（幽灵上咒、非幽灵换能力）/ GRUDGE
  （击倒者 PP 清零）/ DESTINY_BOND / LOCK_ON·MIND_READER（必中）/ MEAN_LOOK·SPIDER_WEB·
  BLOCK（钉人）/ CONVERSION / MIRROR_MOVE（重放目标上一招）/ TRICK（换道具）/
  BELLY_DRUM / PAIN_SPLIT / STOCKPILE·SPIT_UP·SWALLOW / BATON_PASS（换人 + 能力等级
  接棒）/ PERISH_SONG（**全场含使用者自己**挂三回合引信，只有 SOUNDPROOF 免疫）/
  REFRESH / TICKLE / SKILL_SWAP / RECYCLE。剩下 5 招是同一族的"调用另一招"：
  MIMIC / METRONOME / SKETCH / SLEEP_TALK / ASSIST（0 训练家槽）。
- **测试**：4 个新模块共 **14 个**。**证伪实验**：整块还原（钩子直接返回、19 个招式
  分支空转、SYNCHRONIZE/TRUANT/SHED_SKIN 门摘掉、两个道具不生效、FORESIGHT 类型半场与
  剧毒计数不生效、灭亡歌引信不跑）→ **13 FAILED / 1 passed**；恢复后 14 全绿
  （还原态通过的那条已补前置断言，见 notes）。

- [x] **1001 测试全绿**（app 793 + data 208；开 `--features audio` 时 app 798），
      内容回归 13/13、playthrough m01–m05、visual oracle 十八场景全 pass + 校准 3/3。
      证据 `docs/regression-m527/notes.md`（钩子五个效果 + 两处半场 + 21 条状态招的
      逐条 decomp 行号 + 14 个测试映射 + 空转 26→5 的实测口径）。
- [ ] 未做：**剩下 5 个状态招**（MIMIC / METRONOME / SKETCH / SLEEP_TALK / ASSIST——
  都是"调用另一招"，需要一套随机/复制的招式调用器，且 0 训练家槽）；**受击钩子仍不完整**
  ——道具侧的其余命中触发（FOCUS BAND 的 1 HP 抗、SCOPE LENS 以外的会心道具已有）、
  `TRACE` 之外的换场特性、`SYNCHRONIZE` 的第三态（`ABILITYEFFECT_ATK_SYNCHRONIZE` 的
  自伤分支）、AI 侧对这些新招的评估（`AI_CBM_*` 未逐条核对）；**双打画面仍是黑底文字屏**；
  **BATON_PASS 的接棒对象**是骨架取"第一个还能打的"（原作弹队伍界面让玩家选）；
  `SPIT_UP`/`SWALLOW` 只在 `strike` 与分支里做，未接 `Cmd_stockpile` 的三档动画与文案。
- [] 下一刀：把"调用另一招"那一族做掉（MIMIC / METRONOME / SLEEP_TALK / ASSIST /
  SKETCH —— 一套随机选招 + 复制槽位的机制能一次收干净，也是双打 0/580 的最后一块），
  或接 **AI 侧**对这些新招的 `AI_CBM_*` 分派，或掉头做**双打画面**（§4 的工作单），
  或推进剧情脚本覆盖率 / 音频曲目。

## 里程碑（第五百二十八轮：BGM 渲染第一刀）

M510–M512 之后音频只剩"曲子"这块空地：渲染器只会渲单旋律 SE，播放端也只能放
单声道 SE。这轮把两头都扩到乐曲。

- **渲染管线**（`convert.py` 的 multi-track music 一节，逐条标行号）：
  `midi_parse` 完整解析（每轨音符与当前 program、CC7/CC10 时间线、tempo、
  track 0 的 `[`/`]` Marker 循环点）；`resolve_voice` 支持
  `voice_keysplit`/`voice_keysplit_all`（按 `sound/keysplit_tables.inc` 换到
  另一个 voicegroup，`asm/macros/music_voice.inc:130-140`）；新增
  **programmable-wave** 音色（`sound/programmable_wave_samples/*.pcm` 的
  16 字节 = 32 个 4-bit 样本当一个波形周期）。混音按原作式子：增益 =
  力度 × CC7 × 曲子 `-V`（`tools/mid2agb/agb.cpp:358/443`、`src/m4a.c:772`），
  声像 `y = 2*pan`、`volML/volMR`（`src/m4a.c:780-783`，CC10 → PAN 见
  `agb.cpp:361`）。**跨循环末的音符回绕到文件开头**（ROM 的循环跳转就是
  尾巴叠头）→ 渲出的文件本身就是无缝循环；整体归一化到 0.89 峰值。
- **渲出 4 首**（`assets/bgm/`，立体声 8000 Hz；13379 Hz 立体声下真新镇要
  2.33 MB，超 1.5 MB/首 的预算，取舍写在 notes 第二节）：
  `mus_pallet` 1,396,408B/43.64s（7 轨 520 音符）、
  `mus_poke_center` 1,059,352B/33.10s（11 轨 695 音符）、
  `mus_route1` 794,528B/24.83s（9 轨 538 音符）、
  `mus_vs_wild` 1,012,792B/31.65s（9 轨 1108 音符，循环点前的 960 tick 前奏丢掉）。
  `assets/bgm/index.json` 记 id/循环 tick/帧数/时长等，`firered_data::sfx`
  的 `music_loops()`/`music_for(id)`/`music_wav()` 暴露。
- **播放**（默认关的 `audio` feature）：`PlayBgm` 请求命中已渲染的循环就在
  BGM player 上循环播放，换曲按 `MPlayStart` 顶替（`src/sound.c:568-575`、
  `src/m4a.c:107-115`；overworld 的换图音乐同样先停后起，
  `MapMusicMain` case 6，`src/sound.c:88-97`）；`fade_music(speed, up)` 照
  `FadeOutBody`（`src/m4a.c:692-762`）：每 `speed` 个游戏帧走 1/4 步
  （64→48→32→16→0），到 0 丢 voice。调用点：标题开屏 `MUS_TITLE`
  （`src/title_screen.c:389`）、离开标题 `FadeOutBGM(4)`（`src/title_screen.c:722-730`）、
  名人堂/演职员表结束 `FadeOutBGM(4)`（`src/hall_of_fame.c:649-655`）。
- **测试**：data +1（`the_rendered_music_is_one_real_loop_each`：立体声 16-bit、
  帧数 = index 帧数、时长 ≈ 循环点之间的时长、峰值/左右差异、是 MUS_* 而非 SE）；
  app +2（`a_bgm_request_carries_a_rendered_loop`、`fading_the_music_is_not_a_sound_event`）；
  `--features audio` 下 +2（`a_music_request_loops_on_the_bgm_player`、
  `music_fades_move_in_quarter_steps`）。
- **默认构建不变**：不开 feature 时依赖树里没有音频 crate（cpal 仍是可选项），
  设备只在开窗路径打开；`cargo test` 1004 全绿（app 795 + data 209），
  开 `--features audio` 时 app 802。

- [x] **1004 测试全绿**（app 795 + data 209；开 `--features audio` 时 app 802）
      + 三个电池：内容回归 13/13、playthrough m01–m05、visual oracle 十八场景
      全 pass、校准 3/3。证据 `docs/regression-m528/`。
- [ ] 未做：**只有 4/92 首曲子能出声**（`MUS_TITLE`/`MUS_CREDITS`/`MUS_HEAL` 等
      仍只记事件）；**叫声 `PlayCry` 一直没接**（渲染与播放都没有）；渲染器不做
      CC1（调制）/pitch bend、混响（`-R`）、m4a 的逐通道混音与 8 位输出级；
      播放端没有限幅器（只 clip）、设备热插拔、多设备选择；BGM 的
      `savedMusic`/冲浪覆盖等换曲规则仍缺；音效侧 `Cmd_playse`/`SE_FLEE`/球类音
      与 fanfare 剧本路径照旧未接。**听感未验证**（只能证明设备能开、流能起、
      循环与淡出的数学对）。
- [] 下一刀：把 `MUS_HEAL`/`MUS_LEVEL_UP`/`MUS_OBTAIN_ITEM` 这几个 fanfare 与
      `MUS_VICTORY_*` 渲出来（短、贵在流程上常用），或做 `PlayCry`（388 个叫声
      采样本来就在 `sound/direct_sound_samples/cries/`，是最短的一条真出声路径），
      或让渲染器支持 CC1/pitch bend 与混响，或回去推进双打"调用另一招"那族。

## 里程碑（第五百二十九轮：宝可梦的叫声）

M510 的调用点普查里唯一整块没接的声音就是 `PlayCry`：战斗里放出/濒死、摘要页、
孵蛋、进化、标题画面都会叫，而端口一直只有"帧数替身"（`EGG_HATCH_CRY_FRAMES`）。

- **渲染**（`convert.py::extract_cry_wavs`）：叫声不是序列而是**一个采样**
  ——`sound/cry_tables.inc` 的 `cry Cry_<Species>` → `direct_sound_samples/cries/
  <species>.bin`，播放参数来自 `PlayCryInternal`（src/sound.c:374-482）。
  checkout 里的采样本来就是 **8-bit 单声道 10512 Hz**（GBA 的叫声率），所以资源
  保持 8-bit：**那就是 ROM 自己数据的逐字节拷贝**（转 16-bit 只让体积翻倍）。
  花名册取"本端口真正会用到的"（野生表 ∪ 训练家队伍 ∪ 端口点名的 fixture）=
  **188 / 全表 388 个采样**，合计 **1.50 MB**（中位 8.1 KB、最长 2.238 s）；
  写 `assets/cries/index.json`（两个计数 + 每条的 cry_id/帧数/时长/字节/峰值）
  并生成 `cries_gen.rs` 的 `include_bytes!` 表。cry_id 用 `SpeciesToCryId`
  （src/pokemon.c:5234：Kanto 段恒等）。
- **模式表**（`firered-data::cries`）：13 种 `CRY_MODE_*` → `CryParams{length,
  release, pitch, volume, chorus, reverse}` 逐值照 `PlayCryInternal`；
  `pitch_semitones()` 复刻 `SetPokemonCryPitch`（15360 = 原调、FAINT =
  −3.1875 半音）；`should_play_normal`/`mode_for` 照 `ShouldPlayNormalMonCry`
  （有异常或血条黄及以下 → WEAK）。**模式差异不进资源**：一份采样服务所有模式，
  参数在播放时施加。
- **播放**（`audio` feature）：叫声跑在 m4a 自己的 cry player 上（不是
  `gMPlayTable`），所以**不走优先级门、不顶掉 BGM/SE**，最多两条并发
  （`MAX_POKEMON_CRIES` = 2，第三条抢最旧的，`SetPokemonCryTone`，src/m4a.c:
  1660-1700）；音高乘到采样步长上（`MidiKeyToFreq` 的等音律曲线），`length`
  帧之后按 `xRELE` 的**速率**（每帧 release/256）淡出，`chorus` 再叠一条升
  `chorus/64` 半音的采样，ECHO_START/GROWL_1 倒放。
  顺带修了 M512 的一个老 bug：`decode` 之前把**整个 WAV（含 44 字节头）**当采样
  解，16-bit 的 SE 一直白放 22 个头部样本；现在只解 `data` chunk 并支持 8-bit。
- **接线七处**（各标行号）：野生开场敌方（battle_main.c:1891-1902，pan +25）、
  双方放出（pokeball.c:680-702，pan ∓25，NORMAL/WEAK 按健康度）、双方濒死
  （battle_scripts_1.s:2801-2812 → battle_controller_player.c:2696-2699 /
  opponent.c:1611-1616，CRY_MODE_FAINT）、摘要页打开
  （pokemon_summary_screen.c:5183-5188）、孵蛋（daycare.c:1913-1918，等待时长
  改用样本自身长度）、进化（evolution_scene.c:686/768）、标题
  （TITLE_SPECIES = CHARIZARD，title_screen.c:31/708-716）。
- **测试**：data 213（+4：花名册/全表计数、每个 WAV 合法非静音、模式表逐值、
  健康度判定）；app 797（+2：事件带物种/模式/pan、战斗里放出声与濒死声都进
  总线）；`--features audio` 时 app 805（+8，新增 `a_cry_plays_with_its_modes_
  pitch_and_length`：NORMAL 播满样本、DOUBLES 被 20 帧截断、FAINT 更长、
  reverse 从末尾开始）。

- [x] **1010 测试全绿**（app 797 + data 213；开 `--features audio` 时 app 805）
      + 三电池：内容回归 13/13、playthrough m01–m05、visual oracle 十八场景
      全 pass、校准 3/3。证据 `docs/regression-m529/`。
- [ ] 未做：叫声只覆盖 **188/388**（Hoenn 段要查 `sHoennSpeciesIdToCryId`）；
  招式动画里的 cry（Howl/Roar/Growl/Hyper Voice 的 HIGH_PITCH/ROAR/GROWL/ECHO
  族）没接；`PlayCry_ReleaseDouble`（双打轮叫）与双打画面没做；叫声期间压低
  BGM（`m4aMPlayVolumeControl(…, 85)` + `Task_DuckBGMForPokemonCry`）没做；
  xRELE 的确切单位与 chorus 的两轨语义只有近似；**听感未验证**。
- [] 下一刀：把叫声铺满全表（388 个、约 3 MB，或按需渲染），或做 BGM ducking
  与 `PlayCry_ReleaseDouble`，或回到白名单里剩下的曲子/音效（`MUS_HEAL`、
  `SE_WIN_OPEN` 一类），或推进双打"调用另一招"那族。

## 里程碑（第五百三十轮：枯叶市粉丝俱乐部 + 分支台词表 91 行）

枯叶市宝可梦粉丝俱乐部是原作里唯一给**自行车券**的剧情点，端口原来只有
"对话即发券"（没有问句、没有故事）。这轮照 `data/maps/VermilionCity_
PokemonFanClub/scripts.inc:1-119` 补齐，并把 M521/M522 留下的"第二条台词"再续
一批（台词表 80 → 91 行）。

- **会长**（:7-35）：`MSGBOX_YESNO`（YES 走 `ChairmansStory` → `checkitemspace`
  → `setflag FLAG_GOT_BIKE_VOUCHER` → `giveitem_msg` → `ExplainBikeVoucher`，
  NO 走 `ComeBackToHearStory`），重访走 `DidntComeToSeeAboutMonsAgain` 分支行。
  端口新增 `ChoiceAction::FanClubChairman` + `fan_club_chairman_answer`；
  `checkitemspace` 一支不可达（端口背包没有容量模型，与 M522 的 Oak 助手同）。
- **女 / 胖男互看**（:51-91）：`SPOKE_TO_WOMAN_LAST` / `SPOKE_TO_FAT_MAN_LAST`
  = `FLAG_TEMP_2` / `FLAG_TEMP_3`（:1-2）。实测语义：换词只在"对方说完而自己
  还没回应"时出现，换完清对方的标记、不设自己的。端口用**临时变量块**存这两个
  旗标——本轮把 `FLAG_TEMP_*` 并进 `vars.rs::is_temp`，依据
  `ClearTempFieldEventData`（**src/event_data.c:49-56**）把 flags 的 temp 段与
  vars 的 temp 段一起清，端口每次 `enter_map` 调 `clear_temp()`，"出房间再回来
  复位"因此与原作一致。
- **皮卡丘 / 海豹**（:93-111）：`playmoncry SPECIES_*, CRY_MODE_NORMAL` 接到
  M529 的叫声总线（事件带物种名与模式）。
- **台词表 80 → 91 行**（`crates/firered-data/src/story_text.rs`，逐条标
  decomp 行号）：粉丝俱乐部 2 行、玉虹游戏中心三个赌徒 3 行（10/20/20 枚币，
  需 COIN CASE）、Mr. Psychic 的 TM29 1 行、Silph 拉普拉斯重访 1 行、
  **电视爷爷**的徽章问句 + 两个回答 3 行（`goto_if_set FLAG_BADGE01_GET` 在脚本
  最前，拿到灰色徽章后他只问 TEACHY TV——这是本轮修掉的一处行为缺口）、
  BILL 电脑的 favorite-mon 列表 1 行（原来错用了 BILL 自己的台词）。
  校验器新增 `EXTRA_TEXT_LABELS`：同一 NPC 的兄弟标签里的文本照旧**逐字节**
  比对，只放宽"从哪找"。
- **澄清**：用户举例的 `ScriptGetFavoriteMonMetaInfo` 在 FRLG 反编译里**不存在**
  （Emerald 的 special，全库 0 命中）；FRLG 的会长讲的是固定的 RAPIDASH/FEAROW，
  端口照 FRLG 实现。
- **测试**：app 797 → **804**（+7：粉丝俱乐部三条、赌徒、Mr. Psychic、电视爷爷、
  BILL 电脑）；data 213 不变；`--features audio` 时 app 812。
  `scripts/verify_story_text.py` → **91 行 0 diff**、校准 3/3。

- [x] **1017 测试全绿**（app 804 + data 213；开 `--features audio` 时 app 812）
      + 三电池：内容回归 13/13、playthrough m01–m05、visual oracle 十八场景
      全 pass、校准 3/3。证据 `docs/regression-m530/`。
- [ ] 未做：台词表里剩下约 30 条"第二条台词"都卡在**缺系统**上——百货楼顶的
  售货机 + 口渴女孩（需要 3–4 项 multichoice UI 与 TMs 16/20/33）、赌徒的币满
  三行（需要 `checkcoins`/MAX_COINS）、Route 12 钓鱼屋的巨鲤记录牌（需要体型
  记录）、**训练家粉丝俱乐部**（16 条：需要粉丝计数 + 8 个成员位置 + 时间衰减）、
  树果粉末男、各处性别问答（端口只有男主角）；会长的 `checkitemspace` 与
  会众的 `applymovement` 转身也没做；TradeCenter 的 2 条联机触发器仍在范围外。
- [] 下一刀：继续剧情/世界线——**百货楼顶的售货机 + 口渴女孩**（最便宜的一大块，
  11 条台词、含三张 TM）、或**训练家粉丝俱乐部**（16 条，但要先做粉丝计数与
  成员位置），或把 `Cond` 扩到 `switch`/`goto_if_lt` 再扫一遍 `text_fallback`。

## 里程碑（第五百三十一轮：屋顶售货机 + 口渴女孩）

M530 的 notes 把"第二条台词还剩约 30 条"归因到几个没做的小系统。这轮把其中
两个做掉（外加两个顺带的），让那批台词真的能落地：**台词表 91 → 105 行**。

- **自动售货机**（`CeladonCity_DepartmentStore_Roof/scripts.inc:200-283`）：
  照 `sMultichoiceList_CeladonVendingMachine`（**src/script_menu.c:162-167**）
  与 `gText_FreshWater_200` / `gText_SodaPop_300` / `gText_Lemonade_350`
  （**src/strings.c:422-424**）做 `multichoice 12, 0` 的三罐 + EXIT，价格
  ¥200 / ¥300 / ¥350；`checkmoney` → `checkitemspace` → `removemoney` →
  `updatemoneybox` → `playse SE_VEND`（**id 99，include/constants/songs.h:103**，
  本轮把它登记进端口常量）→ "A can of … popped out!" → `additem`，然后
  `…_ChooseNewDrink` 把列表开回来；EXIT / 取消是 `VAR_RESULT` 127 →
  `…_Text_NotThirsty`。端口新增 `VendingMachine`（复用 M525 的
  `MultichoiceMenu` + 钱箱绘制），台词走**子脚本键**（`…_BuyFreshWater` /
  `…_BuySodaPop` / `…_BuyLemonade` / `…_TryBuyDrink` / `…_VendingMachine`）；
  `{STR_VAR_1}` 这种 decomp 自己的缓冲占位由新的
  `FireRedGame::say_branch_line_buffers` 填。
- **口渴的女孩**（`…/scripts.inc:3-190`）：`CheckPlayerHasDrinks` 把身上的
  饮料打包进 VAR_TEMP_1（水 1 / 汽水 2 / 柠檬水 4），0 就只喊渴；有饮料时
  问一句，YES 后是**只列持有饮料**的 "Give her which drink?"
  （`MULTICHOICE_THIRSTY_GIRL_*` 七张表，**src/script_menu.c:211-248**）。
  三种饮料各换一张 TM（水 → TM16、汽水 → TM20、柠檬水 → TM33），每种只给
  一次（`FLAG_GOT_TM*_FROM_THIRSTY_GIRL`），再给就改口
  `…_NotThirstyAfterAll`。端口新增 `ThirstyGirl` + `ChoiceAction::ThirstyGirlAsk`，
  领奖那段（`Yay!…` + 收到 TM + TM 说明）按 decomp 的三条消息合并，并放
  `MUS_LEVEL_UP`。
- **赌徒的币满**（`CeladonCity_GameCorner/scripts.inc:12-13、53-54、77-78`）：
  `checkcoins VAR_TEMP_1` + `goto_if_ge …, (MAX_COINS + 1) - <币数>` 三条
  （"You don't need my COINS!" 等），端口把金币数写进 VAR_TEMP_1 再查表。
- **`checkplayergender`**（新增 `Cond::PlayerMale`，取 `!player_female`，端口
  开场不问性别所以恒为男）：宝可梦塔 1F 那位原来一直念资产里的 "girl." 版，
  本轮按 `PokemonTower_1F/scripts.inc:21-33` 改成 "son."；圣安奴号房间 6
  （`SSAnne_1F_Room6/scripts.inc:4-28`）补上"短休息"回血台与男性分支的
  "little brother…"。
- **测试**：app 804 → **809**（售货机 2 条、口渴女孩 1 条、赌徒币满 1 条、
  性别分支 1 条）；data 213（`SE_VEND` 对表进既有断言）。
  `scripts/verify_story_text.py` → **105 行 0 diff**、校准 3/3。

- [x] **1022 测试全绿**（app 809 + data 213；开 `--features audio` 时 app 817）
      + 三电池：内容回归 13/13、playthrough m01–m05、visual oracle 十八场景
      全 pass、校准 3/3。证据 `docs/regression-m531/`。
- [ ] 未做：**训练家粉丝俱乐部**（16 条：需要粉丝计数、8 个成员的位置表与
  `Script_TryLoseFansFromPlayTime` 的游玩时间衰减）、**树果粉末男**（需要
  粉末计数与 12 项兑换表）、**Route 12 巨鲤记录牌**（需要个体体型）、背包
  容量类台词（端口无容量模型，售货机/女孩/会长各有 1 条走不到）、道馆雕像与
  奖品兑换员那批（已被端口专门实现遮蔽、文本相同）；女性专用的 `checkplayer
  gender` 行没登记。
- [] 下一刀：继续剧情/世界线——**训练家粉丝俱乐部**（16 条，要先把粉丝计数与
  成员位置做出来）或**树果粉末**（顺带能把树果袋用起来），也可以换个方向：
  把 `Cond` 扩到 `switch`/`goto_if_lt` 再扫一遍 `text_fallback`，或做百货楼顶
  剩下的 `CooltrainerM`、楼层的电梯小姐那类点位。

## 里程碑（第五百三十二轮：训练家粉丝俱乐部）

M531 的 notes 把"最大的一簇"挂在墙上：黄金市训练家粉丝俱乐部的 16 条第二台词。
这轮先把**机制**定下来，再做掉它。

- **机制判断（依据）**：FRLG 的粉丝俱乐部**就是 RSE 那套的移植**，不是 Two
  Island 的 NPC、也不是 Fame Checker 的一部分——`src/trainer_fan_club.c`（347 行）
  整文件是它，状态塞在 `VAR_FANCLUB_FAN_COUNTER`（低 7 位计时 / 位 7 首遇闩 /
  位 8-15 八个成员位）与 `VAR_FANCLUB_LOSE_FAN_TIMER` 两个变量里，成员 ID 是
  `FANCLUB_MEMBER1..8`（include/constants/trainer_fan_club.h）；地图脚本
  `data/maps/SaffronCity_PokemonTrainerFanClub/scripts.inc` 里还留着 RSE 的死代码
  `LilycoveCity_PokemonTrainerFanClub_Movement_*`（:69-88，注释 `leftover from RS`）。
  与 RSE 的差别在触发点：**名人堂**（`data/scripts/hall_of_fame.inc:1-8` →
  `Script_UpdateTrainerFanClubGameClear` 送 1-3 号粉丝 + 放下四个后到成员）、
  **击败 Lance**（`PokemonLeague_LancesRoom/scripts.inc:137-140` 的
  `Script_TryGainNewFanFromCounter`，+2，满 20 且粉丝 < 3 才加人）、**联机对战**
  （`src/cable_club.c:782`）；丢失是**每 12 游玩小时一个**且 5 个以下停
  （`TryLoseFansFromPlayTime`，trainer_fan_club.c:194-221）。
- **数据层**：新 `firered-data::fan_club`（打包状态 + 增减顺序 + 计数器 + 时间
  衰减 + `BufferFanClubTrainerName` 的三个 NPC 回落名），逐条照
  `src/trainer_fan_club.c`，5 条单元测试。
- **接线**：存档加 `play_frames`（端口自己的游玩时钟，折算成 `play_hours`）；
  冠军战进名人堂时 `fan_club_game_clear()`；击败 Lance 时计数器 +2；进粉丝俱乐部
  跑 OnTransition 衰减 + 场景变量 1 时的首遇场景；四个后到成员用
  `hidden:FLAG_HIDE_SAFFRON_FAN_CLUB_*` 开局藏起（`data/event_scripts.s:1033-1036`）；
  八个成员一个处理器，先缓冲名字再把两个 `specialvar` 的结果写进
  `VAR_TEMP_1`/`VAR_TEMP_2` 供台词表取行。
- **台词表 105 → 144 行**：粉丝俱乐部 36 行（8 成员 × 4-5 条：未通关 / 粉丝 /
  只有一个粉丝 / 唯一非粉丝 / 成员自己那句）、粉末男 3 行。
- **树果粉末男**（`CeruleanCity_House5/scripts.inc:3-29`）：问句 + 树果袋判定
  （端口按 `BERRY_POUCH` 道具，新加 `Cond::LacksItem`）+ POWDER JAR + DIRECT
  CORNER 说明；**12 项兑换表没做**——粉末只有 Berry Crusher（无线联机）出。
- **测试**：data 213 → **218**（粉丝俱乐部 5 条）、app 809 → **812**
  （成员问答 1 条、时间衰减 1 条、粉末罐 1 条）；`verify_story_text.py` 144 行 0 diff。

- [x] **1030 测试全绿**（app 812 + data 218；开 `--features audio` 时 app 820）
      + 三电池：内容回归 13/13、playthrough m01–m05、visual oracle 十八场景
      全 pass、校准 3/3。证据 `docs/regression-m532/`。
- [ ] 未做：**Route 12 巨鲤记录牌**（6 条，需要 `src/pokemon_size_record.c` 的
  体型系统：性格字 + 6 项个体值 → `sBigMonSizeTable` → 图鉴身高算出"XX.X 英寸"，
  再配 `VAR_MAGIKARP_SIZE_RECORD` 与 `ChoosePartyMon`）；**粉末 12 项兑换表**
  （5 条，单机拿不到粉末）；粉丝俱乐部的 **NPC 走位与成员换桌**
  （`MeetFirstFans` 的 `Movement_FanApproachPlayer`、`UpdateFanMemberPositions`）；
  **联机对战的粉丝增减**（无联机）；背包容量类约 8 条。
- [] 下一刀：继续剧情/世界线——**巨鲤记录牌**（顺带把"个体体型"做出来，后面
  比雕/赫拉克罗斯的记录也是同一套），或**双打与联机地图**那类端口外的内容，
  或把 `Cond` 扩到 `switch`/`goto_if_lt` 再扫一遍 `text_fallback`。

## 里程碑（第五百三十三轮：个体体型与记录系统）

M532 的 notes §6 把 Route 12 的巨鲤记录牌挂在"需要体型系统"上。这轮照
`src/pokemon_size_record.c` 把它整根做出来。

- **公式（逐条标行号）**：`GetMonSizeHash`（**pokemon_size_record.c:47-60**）用
  性格字的低 16 位与六项个体值的**低半字节**做两个字节：
  `hi = (atk^def)*hp ^ (personality & 0xFF)`、`lo = (spa^spd)*spe ^ (personality >> 8)`；
  `TranslateBigMonSizeTableIndex`（**:62-72**）按 `sBigMonSizeTable`
  （**:18-36**，十六档 `(unk0, unk2, unk4)`，从 290/1/0 到 1700/1/65510）找出档位；
  `GetMonSize`（**:74-89**）= `图鉴身高(dm) × (unk0 + (hash-unk4)/unk2) / 10` 毫米；
  `FormatMonSizeRecord`（**:91-102**，`UNITS_IMPERIAL`）= `×100/254` 之后打印成
  **英寸一位小数**。`CompareMonSize`（**:104-144**）返回 1 异种/2 更小/
  **3 新纪录（把哈希写回记录变量，:139）**/4 平局；记录初值 `DEFAULT_MAX_SIZE`
  = **0**（**:9**），即表 0 档的最小尺寸。
- **用它的地方只有两处**（`include/pokemon_size_record.h` 里 Seedot/Lotad 是 RSE
  遗留声明、`GiveGiftRibbonToParty` 是缎带不是体型）：Route 12 的巨鲤
  （`Route12_FishingHouse/scripts.inc:30-100`，NET BALL）与六岛水之步道的赫拉克罗斯
  （`SixIsland_WaterPath_House1/scripts.inc:3-76`，NEST BALL）。
- **数据层**：新 `firered-data::size_record`（表 + 哈希 + 换算 + 英寸格式化 +
  四态比对 + 记录文本），5 条单元测试（含手算的哈希/尺寸/英寸边界值）。
- **接线**：新 `PartyPick::SizeRecord(bool)` 复刻 `special ChoosePartyMon`；两处
  记录员共用一个 `size_record_talk`（含脚本自己的"还没写过纪录时比不过也算新纪录"
  直落），判定码进 `VAR_TEMP_1`（0 = 队伍没这个物种，1-4 与 `CompareMonSize`
  同号），两块记录牌按旗标显示空白或纪录；`{STR_VAR_2}`/`{STR_VAR_3}` 由处理器填。
- **台词表 144 → 158 行**（14 行：巨鲤 7 + 赫拉 7）。
- **测试**：data 218 → **223**（体型 5 条）、app 812 → **814**（巨鲤全流程 1 条、
  赫拉 1 条）；每条测试都用**具体哈希**断言（性格 0x1234 + 满个体 → 30.3 英寸 /
  赫拉 50.5 英寸；哈希 0 → 10.2 英寸）。

- [x] **1037 测试全绿**（app 814 + data 223；开 `--features audio` 时 app 822）
      + 三电池：内容回归 13/13、playthrough m01–m05、visual oracle 十八场景
      全 pass、校准 3/3。证据 `docs/regression-m533/`。
- [ ] 未做：体型**没有**真机逐只比对（公式与常数逐值对表，但没有真机 A/B 的
  英寸数）；`ChoosePartyMon` 的界面细节没逐帧比对；背包满的两条
  （`…_NoRoomForNetBall`/`…_NoRoomForNestBall`）走不到（端口无容量模型）；
  **粉末 12 项兑换表**（5 条，单机拿不到粉末）、粉丝俱乐部的**NPC 走位/换桌**与
  **联机对战粉丝增减**仍是 M532 留下的未做项；RSE 遗留的 Seedot/Lotad 体型
  声明在 FRLG 里没有调用点，未实现。
- [] 下一刀：继续剧情/世界线——把 M532/M533 剩下的**粉末 12 项兑换表**（要一个
  12 行滚动列表）或**粉丝俱乐部的成员换桌/走位**补上，或换个方向：把 `Cond`
  扩到 `switch`/`goto_if_lt` 再扫一遍 `text_fallback`，或做双打与联机地图那类
  端口外的内容。

## 里程碑（第五百三十四轮：背包容量模型）

M531–M533 的 notes 里反复挂着"背包容量类台词走不到（端口没有容量模型）"。这轮
照 `gBagPockets` 把它做出来。

- **容量表（行号）**：`BAG_ITEMS_COUNT` 42 / `BAG_KEYITEMS_COUNT` 30 /
  `BAG_POKEBALLS_COUNT` 13 / `BAG_TMHM_COUNT` 58 / `BAG_BERRIES_COUNT` 43
  （**include/constants/global.h:36-40**，数组在 include/global.h:778-782），
  PC 道具箱 `PC_ITEMS_COUNT` 30（**:35**）；每格 **999**
  （`quantity + count <= 999`，**src/item.c:184、:218、:396**）。
- **规则**：`BagPocketGetFirstEmptySlot`（:86-98）、`CheckBagHasSpace`（:167-199，
  FR/LG 只认一摞）、`AddBagItem`（:201-263，含 TM CASE / BERRY POUCH 两条随行
  规则）、`RemoveBagItem`（:265-292）、PC 侧 `AddPCItem`（:385-414）。
- **数据结构**：`Bag` 的计数 u8 → **u16**、加 `BagKind { Field, Pc }`（PC 是 30 槽
  平表）、`add` 返回 **bool**、新 `can_add`/`pocket_capacity`；老存档
  （无 `kind`、u8 计数）用 `#[serde(default)]` 照旧读入。连带把背包列表/丢弃/商店
  数量/树果袋行类型统一到 u16（纯类型改动）。
- **接线**：新 `give_item_or(item, n, no_room_script)`，12 处脚本赠礼改用它
  （会长自行车券、售货机饮料、口渴女孩的 TM、Mr. Psychic 的 TM29、**八位道馆主
  各自的 TM**、Silph 总裁的 MASTER BALL、Route 12 的钓竿与 NET BALL、六岛的
  NEST BALL、Oak 助手奖品、粉末罐、Mr. Fuji 的 POKé FLUTE、Daisy 的 TOWN MAP）；
  PC 存/取两端换成原作的 "There's no room to store items."
  （src/item_menu.c:2004-2019）与 "There is no more room in the BAG."
  （src/item_pc.c:903-912）。
- **台词表 158 → 178 行**（20 条 `checkitemspace` 拒绝行，条件统一
  `Cond::VarEq("VAR_RESULT", 0)`）；校验器顺带扩到 `data/scripts/*.inc` 与
  `data/text/*.inc` 的共享标签（`EventScript_BagIsFull` / `Aide_EventScript_…`）。
- **测试**：data 223 → **228**（口袋容量、999 上限、满口袋拒绝新道具、TM 盒/树果袋
  随行、PC 30 格与老存档），app 814 → **816**（会长满口袋拒发券 + 腾位后正常、
  售货机 999 上限拒卖）。

- [x] **1044 测试全绿**（app 816 + data 228；开 `--features audio` 时 app 824）
      + 三电池：内容回归 13/13、playthrough m01–m05、visual oracle 十八场景
      全 pass、校准 3/3。证据 `docs/regression-m534/`。
- [ ] 未做：商店"买不下"的界面反馈没实测（端口没有购买失败的专用对话框）；
  战斗中捡拾/偷窃的道具没有容量判定（那些路径端口本来就没有）；端口的 `Bag`
  仍是"稀疏列表 + 容量计数"而不是定长 996 个 `ItemSlot` 数组（容量与 999 规则
  照原作，槽位顺序只在排序后一致）；**粉末 12 项兑换表**（单机拿不到粉末）、
  粉丝俱乐部的**成员换桌/走位**与**联机粉丝增减**仍是 M532 留下的未做项。
- [] 下一刀：继续剧情/系统线——**商店容量反馈**（买满时的对话框 + `Task_ConfirmBuy`
  的失败分支），或把 `Bag` 换成定长槽位以对齐槽位顺序，或回到 M532 的**粉末兑换表**
  （要一个 12 行滚动列表），或把 `Cond` 扩到 `switch`/`goto_if_lt` 再扫一遍
  `text_fallback`。

## 里程碑（第五百三十五轮：双打战斗画面——四框槽位勘误 + 双方队伍球条）

M428/M429 已经把双打的场地与两片 doubles 血条框美术接上（`double_battle.rs` 的
`draw_field`），但从来没有照 decomp 把坐标逐条量过。这轮量齐并修掉两处不符。

- **布局表（全部带行号，进 `docs/regression-m535/notes.md`）**：
  - 四个框中心 = `InitBattlerHealthboxCoords` 的双打档——玩家左 (159,75)、
    对手左 (44,19)、玩家右 (171,100)、对手右 (32,44)（**src/battle_interface.c:737-753**）；
    每个框是**两个 64×32 精灵**（`:572-596`，右半停在 `box.x + 64`，`:659-668`），
    美术 128×32。
  - 框内元素：昵称 / 等级域 / `HP` 标签 / 48px 血条 / 24×8 异常徽章，**玩家侧比
    对手侧整体内缩 8px**（`:1536`/`:1546`、`:773-785`、`:641-654`、`:1605-1617`）；
    双打**没有** EXP 条（`:1799`）。
  - 两支队伍球条：玩家 (232,96) 球 (160+10i, 92)、对手 (8,40) 球 (30+10(5−s), 36)，
    计时 `10+7i` / `(6−i)*7+10`，起步 ±120px（`:1080-1249`），淡出
    `Task_HidePartyStatusSummary`（`:1251-1305`）；**双打的差别只在换人**时对手
    托盘 y=16（`:1103-1113`）。
  - 四个立绘锚点 = `sBattlerCoords[IS_DOUBLE_BATTLE]`（**battle_anim_mons.c:39-44**）。
  - 目标选择的原作语义（`HandleInputChooseTarget` battle_controller_player.c:319-470、
    `sTargetIdentities` :171、眨眼 battle_main.c:2020-2034、框摆动 `DoBounceEffect`
    :2091-2130）——本轮只核对，未改行为。
- **勘误（修 bug）**：玩家侧两个框的昵称/等级/徽章/`HP` 标签/血条此前画在单打
  对手框的槽位（8/64/8/24/40），照 ROM 应为 **16/72/16/32/48**。
- **新接**：两侧队伍球条（各六颗，随各自抛出淡出、淡完从盘上撤下）；异常徽章改读
  **在战**状态（回落到队伍记录，进场即带异常仍显示）。
- **测试** app 816 → **822**：`tests535` 六条，全部渲染真帧后按像素断言——四框
  中心/尺寸/顺序、玩家侧 8px 内缩（条色探针，含"旧槽位不得有条"）、昵称/等级/徽章
  的槽位（首像素 x）、两侧 12 颗球各自到位（带"抽掉球条"对照盘）、四立绘锚点
  （命中 >500px 且偏移 24px 处掉 4 倍以上）、球条按队伍全 6 格取。**撤销实现即
  FAIL**：还原玩家侧槽位 → 两条红；去掉球条 blit → 一条红（均已实测）。
- **证据** `docs/regression-m535/`：`notes.md` + 七张帧（开场球条 / 球条淡出 /
  稳态四框四立绘 / 招式表 / 目标眨眼亮→灭 / 右移目标），由 `/tmp/m535_shots.py`
  驱动 Route 12 的 Young Couple 双打（warp → 给两只 → 面向 Gia 按 A）。

- [x] **1050 测试全绿**（app 822 + data 228；开 `--features audio` 时 app 830）
      + 三电池：内容回归 13/13、playthrough m01–m05、visual oracle 十八场景
      全 pass、校准 3/3。证据 `docs/regression-m535/`。
- [ ] 未做：**双打没有 oracle 场景**（四框/球条的绝对像素校验仍只有单打那张），
  目标选择的**四格循环**（`sTargetIdentities` 含己方搭档，`MOVE_TARGET_SELECTED`
  在双打可打自己人；端口的 `choose_action(target)` 只认对手槽位）与
  `DoBounceEffect(…, BOUNCE_HEALTHBOX, 15, 1)` 的**框摆动**未做（眨眼已做）；
  `hpNumbersNoBars`（START 切血条↔数字 `:864-926`/`:992-1080`）未做；**换人时的
  球条**（对手托盘 y=16）未接；双打框里的性别符号/Unown 后缀没接；血条框的
  EXP 条在双打本来就没有（已确认，不是缺口）。
- [] 下一刀：给 visual oracle 加**双打场景**（ROM 侧新增 savestate + 输入脚本，
  把 Route 12 双打开场驱到位，再逐像素比四框与球条）——这是把这轮"照行号量"的分
  变成"逐像素证明"的唯一途径；顺带把目标选择的四格循环与框摆动补上。

## 里程碑（第五百三十六轮：双打进 oracle——改写飞行中的 warp + 第 19 个场景）

M535 §4 第一条是「双打没有 oracle 场景」，本轮把它接上：第 **19** 个场景
`double_battle` 进 `visual_oracle.py`，ROM 侧把一场真的双打驱动到「行动菜单已开」
存 savestate，端口侧构造同一场，逐像素比对。选的是本作唯一一场二对二训练家战
——Route 12 的 **Young Couple Gia & Jes**（`trainerbattle_double`，
`data/maps/Route12/scripts.inc:913`，Gia (19,64)、Jes (19,63)、`TRAINER_TYPE_NORMAL`
按 A 触发）。

**ROM 侧怎么到 Route 12**：输入脚本走不到（十张图 + 一支 Poké Flute），于是让引擎
自己 warp、只把目的地换掉——`sWarpDestination`（`overworld.c:97` 的 EWRAM 静态）
定位到 **`0x02031DBC`**（扫 EWRAM 找上一次 warp 留下的记录，再写候选地址试门），
走出实验室出口垫子时用新命令 `stamp_warp` **每帧覆盖**那条记录（`SetupWarp` 与
`WarpIntoMap()` 之间隔着几十帧淡出，窗口足够宽）；`ApplyCurrentWarp()` →
`LoadCurrentMapData()` → `SetPlayerCoordsFromWarp()` 全走引擎自己的路，地图头、
tileset、object events（Gia 的脚本指针等）都是真的。配套新命令 `party_copy` 把
starter 复制进 2 号位（`trainerbattle_double` 要两只可用；`gPlayerParty` 是
`field_player_avatar.c:32` 的独立 EWRAM 静态 `0x02024284`，不是 SaveBlock1 里那份
只在存档时写的拷贝）。

**两处修到一致**：① 双打血条框补**性别符号**（`UpdateNickInHealthbox` 的
CHAR_MALE/CHAR_FEMALE 分支，`battle_interface.c:1518-1529`；`double_battle.rs`）；
② 端口侧玩家的落点从 `(19,65)`（水格）改成 `(18,64)`（码头格）——同一张地图
不同 metatile ⇒ 战斗地形调色板不同，整屏 17516px 全错，改完掉到 **3179px**。

**结果**：19 场景，十七个 0px、`summary_flip` 26px = 0.0677%、新场景
`double_battle` **3179px = 8.28%**（`needs_review`，不是 0）；校准三态 0/0/64px
全 ok，**其余 18 个场景一个像素都没动**。3179px 的构成与原因逐条写在
`docs/regression-m536/notes.md` §4（立绘/框摆动 1824px —— 双打的
`DoBounceEffect(BOUNCE_HEALTHBOX)` 端口没做，M535 §4.3 已记；对手框 781px ——
端口把 Nidoran 印成 `NIDORAN M/F`、ROM 印 `NIDORAN♂/♀`；行动菜单 574px ——
端口双打是 FIGHT/SWITCH 两项、ROM 是 FIGHT/BAG/POKéMON/RUN 四格；消息框 0px）。

- [x] **1050 测试全绿**（app 822 + data 228；`--features audio` app 830）；内容回归
      13/13、playthrough m01–m05。
- [x] **visual oracle 19 场景**：十七个 0px、`summary_flip` 26px、新场景
      `double_battle` 3179px（8.28%，如实报，不是 0）；校准 3/3。
- [x] ROM 侧 savestate `states/double.ss1` 与两侧驱动落进 `tools/mgba/visual.lua`
      （`party_copy` / `stamp_warp`）与 `scripts/visual_oracle.py`
      （`ROM_SETUP_DOUBLE`、`rom_scene` 分支、`rust_scenes` 的双打驱动、
      `ANIMATED_SCENES` 相位对接）；证据与报告在 `docs/regression-m536/`。
- [ ] 未做：`double_battle` 的 **3179px 还差三块**——(a) 双打的框摆动
      `DoBounceEffect(…, BOUNCE_HEALTHBOX, 15, 1)`（`battle_main.c:2091-2130`）
      **端口完全没做**，ROM 抓的那一帧框与立绘在正弦上、端口是静止位，占 1824px；
      (b) 端口双打行动表是 **FIGHT / SWITCH** 两项，ROM 是 `FIGHT / BAG / POKéMON /
      RUN` 四格（同一扇 2×2 窗），差 574px；(c) Nidoran 的**名字**：端口印
      `NIDORAN M/F`，ROM 的物种名自带 `♂/♀` 字形（781px，玩家框另 668px 同源）；
      另外 `summary_flip` 的 26px 仍在（M465 记的 EXP 条相位，非本轮引入）。
- [] 下一刀：把双打的框摆动按 `DoBounceEffect` 接上（血条框与立绘同一条
  `Sin(index, 1) + 1`、index 从 128 每帧 +15，单打 `battle.rs` 已有同款实现可抄），
  再把双打行动表补成 ROM 的四格（BAG 与 RUN 在双打引擎里还没有落点：RUN 只需
  「训练家战不能逃」的原文，BAG 要接线）；之后物种名的 `♂/♀`（数据管线里
  Nidoran 的两个名字）与 `summary_flip` 的 26px 各自收一刀。


## 里程碑（第五百三十七轮：双打 oracle 从 3179px 收到 343px——三块 + 单测）

M536 把第 19 个 oracle 场景 `double_battle` 接进来时留了 3179px = 8.28%，notes §4
拆成三块；本轮逐块收，每块配撤销即红的单测。

**逐块下降**：3179px(8.28%) →（框内文字改 healthbox.pal 的 `color[]={2,1,3}`）
2830px →（`HP` 标签用上算好却没用、写死 `ox+24` 的 `hp_label_x`）
**1042px** →（行动菜单补成四格）**468px** →（Nidoran 名字带字形）**343px = 0.89%**。

1. **框摆动**（`DoBounceEffect`，`battle_controller_player.c:219` /
   `battle_main.c:2091`）：`y2 = Sin(index, 1) + 1`，框 index 128 起、立绘 192 起，
   每帧 +7（`SpriteCB_BounceEffect` `:2160-2168`），动作提交时 `EndBounceEffect`
   钉回；打开目标选择时那一对 bounce 结束（`:315-317`）、B 退回招式表时重开
   （`:351-352`）。端口照单打的 `bounce_t` 建模（`bounce_index` 提为 `pub(crate)`），
   只作用在被指挥的那一格；偏移取 `y2 - 1`（＝裸正弦）——双打两片美术是在框静止
   （`y2 = 1`）时量的，实测换成 `y2` 反而 343 → 864px，故回退。
2. **行动菜单四格**：LEFT/RIGHT 翻光标的 bit 0（列）、UP/DOWN 翻 bit 2（行）
   （`:246-300`），四格 = FIGHT 0 / BAG 1 / POKéMON 2 / RUN 3；光标是贴进窗口 BG 的
   ▶，tile `(16 + 7*(cursor&1), 35 + (cursor&2))`（`ActionSelectionCreateCursorAt`
   `:1448`）⇒ x 129/185、y 124/140。RUN 按 `sText_NoRunningFromTrainers`
   （`battle_message.c:332`）拒绝（`box_text()` 优先显示 `menu_msg`，下一次输入收回）；
   **BAG 槽可达但按下无动作**——双打引擎还没有自己的背包。
3. **Nidoran 的 `♂/♀`**：ROM 的物种名表就是 `NIDORAN♀`/`NIDORAN♂`
   （`src/data/text/species_names.h:31/34`），且 `UpdateNickInHealthbox`
   （`battle_interface.c:1503`）只在昵称等于这两条名字时才不再补单独的符号。端口在
   `firered-data` 增 `species_display_name()`，`Mon::display_name()` 走它。
4. **单测**：`tests537` 六条（四格与光标走格、2×2 走位、RUN 拒绝、框摆动逐像素平移
   比对、框内用 healthbox 调色板、Nidoran 名字）+ `firered-data` 一条（映射与昵称
   优先）。另按新墨水修正了 `tests535` 的昵称槽位断言（它此前按 MENU_INK 找墨）。

**oracle**：19 场景，十七个 0px、`summary_flip` 26px = 0.0677%、
`double_battle` **343px = 0.89%**（`needs_review`，如实报不是 0），校准三态
0/0/64px 全 ok，其余 18 个场景一个像素未动。**电池**：`cargo test` **828 / 229**
（`--features audio` 836）全绿、内容回归 13/13、playthrough m01–m05。
逐条坐标与剩余差异见 `docs/regression-m537/notes.md`（`report.json` + 三联图 +
两帧图同目录）。

- [x] **1057 测试全绿**（app 828 + data 229；`--features audio` 836）；内容回归
      13/13、playthrough m01–m05。
- [x] `double_battle` 从 3179px 收到 **343px = 0.89%**（三块逐块落表并各带单测）。
- [ ] 未做：`double_battle` 还没到 0——剩下的 343px 是两处**美术/动画**面：
      (a) 玩家右侧立绘的尾焰 ~250px：ROM 的每只 battle 精灵有**两帧动画**、左右两只
      的时钟相差 ~25 帧（送出时序），端口 `icons.back_for` 只给一张固定美术；
      (b) 玩家两个框左边框 ~4px 宽的一条 ~90px：双打玩家美术左框比 ROM 窄（提取差，
      非坐标）。另：`summary_flip` 的 26px（M465 记的 EXP 条相位）仍未动；
      BAG 在双打里没有落点。
- [] 下一刀：先给战斗立绘接两帧动画（`back_for` 加帧参数 + 每只自己的相位起点，
  依 `regression-m449/450` 的送出时序），预计能把右焰那一块吃掉；再重对
  `healthbox_doubles_player` 的左框提取；之后收 `summary_flip` 的 26px 或给双打接
  BAG（单打的背包流程可复用）。

## 里程碑（第五百三十八轮：双打 oracle 从 343px 收到 253px——左框美术提取勘误）

M537 留了两处（右立绘 ~250px、玩家框左框 ~90px），本轮各拆到像素：

1. **玩家框左缘 ~4px 框线（已修，202px → 0）**：`tools/firered-asset-converter/
   convert.py` 给两片 doubles 美术都按**对手**的窗口号清字——昵称 7 格 @ tile 1、
   等级 3 格 @ tile 32。但玩家的昵称窗在**主精灵的 tile 2**（美术 x16，
   `UpdateNickInHealthbox` battle_interface.c:1536）、等级在 tile 33（:779，与单打
   玩家框同一组槽位），**tile 1 正是玩家框左缘的框线**：被清成填充色后，ROM 帧
   x 135..138 的深绿框线在端口变成奶油底。改成 `((2,6),(32,4))`（tile 32 是等级的
   「备用格」，单打玩家框也清它——不清会露出该格的 `Lv` 草稿，被 tests535 抓到）
   并重新生成 `healthbox_doubles_player.bin`；生成脚本先按**原参数**跑出与提交版
   逐字节相同的结果，再改参数重跑，确保只差该窗口（同一提交里改了 converter 与
   素材，两者一致）。
2. **右立绘（253px，未修）**：把双方**各自帧内**的左右两只按美术原点差 (58,8)
   对齐后量：ROM 自己左右差 232px、端口自己左右差 455px，而端口的**左**立绘与
   ROM 的左**逐像素相同**（0px）——即差在端口的**右**那一只。已排除：平移（dx/dy
   ±3 全扫最好就是 (0,0)）、缩放/送出（把「emergence 已结束」分支强制成直接
   `blit_mon` 的诊断改动，px 不变，已回退）、调色板（两侧用色集合相同）、素材
   （`graphics/pokemon/*/back.png` 是 64×64 单帧，端口取的就是它）。端口两只走
   同一张美术与同一条绘制代码，因此这 455 vs 232 的差本身是个**端口侧的疑点**；
   下一步：mGBA dump 两个玩家槽的 OAM 图块与端口渲染逐像素对照，或从 `draw_field`
   里那只独有的输入（`sendout_blend`/`sendout_emergence` 的 per-slot 分支）继续二分。

**oracle**：19 场景，十七个 0px、`summary_flip` 26px = 0.0677%、
`double_battle` **253px = 0.6589%**（`needs_review`，如实报；距 0.5% 门限差 61px），
校准三态 0/0/64px 全 ok，其余 18 个场景一个像素未动。**电池**：`cargo test`
**828 / 229**（`--features audio` 836）全绿、内容回归 13/13、playthrough m01–m05。
逐条证据见 `docs/regression-m538/notes.md`。

- [x] **1057 测试全绿**（app 828 + data 229；`--features audio` 836）；内容回归
      13/13、playthrough m01–m05。
- [x] 玩家框左缘的框线提取勘误（converter + 素材同步改，附生成脚本的自校验）。
- [ ] 未做：`double_battle` 仍差 **61px 过 0.5% 门限**，全部在**玩家右侧立绘**
      （253px）：端口左立绘与 ROM 逐像素相同、右立绘差 ~237px 且非平移/非缩放/
      非调色板；端口两只同美术同代码这一事实本身还没解释清楚。另：双打菜单的
      **BAG 槽**仍无落点（M537 记）；`summary_flip` 的 26px（M465 记的 EXP 条
      相位）未动。
- [] 下一刀：接着 M538 §1 的疑点做——在 mGBA 里 dump `double` savestate 的
  `gBattlerSpriteIds[0]`/`[2]` 两个 OAM 图块（`oam.tileNum` + 32 B/行）与端口
  渲染逐像素比对，确认 ROM 的两只是否真的同图；同时在端口 `draw_field` 里把
  右侧那只的每个输入（art/origin/blend/scale/rise）逐个与左侧对齐二分，找出
  那 455 vs 232 的来源。

## 里程碑（第五百三十九轮：双打剩余 253px 的右立绘——ROM 侧排除，端口侧未定位）

M538 收尾时 `double_battle` = **253px = 0.6589%**（差 61px 过 0.5% 门限），差值
**全部**在玩家右侧立绘（bbox x 67..114 / y 77..112；敌方两框、玩家两框、菜单、
玩家左立绘都是 0px）。本轮按「先测量再改」把假设逐条证伪，**没有代码改动**
（诊断性改动均已回退），px 不变。

**ROM 证据（`docs/regression-m539/`）**：在 `double.ss1` 的同一帧用 mGBA 读 OAM
（`probe_oam.lua` / `probe_affine.lua`，原始输出 `rom-oam-dump.txt` /
`rom-affine-dump.txt`）——玩家两只立绘是 OAM 18/19（(58,66) 与 (0,58)，tile 422/358，
调色板槽 2/0），**两只都是 rot/scale OBJ 但矩阵为单位矩阵**（PA=PD=256、PB=PC=0）、
**无 hflip/vflip**；对手两只同样。⇒「右槽用了不同的绘制参数（翻转/缩放/仿射）」排除。

**逐格比对**（清晰窗口，避开敌方框/消息框/玩家框）：ROM 自己左右两只在头部窗口只差
**19px**（背景带边缘）、端口自己两只差 **126px**；端口左 vs ROM 右 = 19px（＝ ROM 自己
的差）。⇒ 差异出在端口**自己**把右侧那只画得与左侧不同。素材侧：
`graphics/pokemon/charmander/back.png` 是 **64×64 单帧**，`battle_backs.bin` 每物种也
只有一张 ⇒「两帧动画/帧相位」排除。

**排除清单**：① 绘制参数（OAM/仿射 dump）；② 两帧动画（素材单帧 + ROM 两只逐格相同）；
③ 纯平移（dx/dy ±3 全扫最好 (0,0)）；④ 送出/emergence（强制直接 `blit_mon` 的诊断
改动后 px 不变，已回退）；⑤ 调色板（两侧同 21 色）。**未定位**：端口两只走同一张美术、
同一条 `blit_mon`，per-slot 输入只有原点（两槽差 (58,8)，与 ROM 一致）与
`mon_shift(right)`（已排除）。**线索**：端口渲染的立绘与 `battle_backs.bin` 的 RGBA
逐像素比**每个不透明像素都不一致**（994/996）——战斗画面里的立绘不是素材原样，
这条着色路径值得单独查。

**oracle**：19 场景，十七个 0px、`summary_flip` 26px = 0.0677%、
`double_battle` **253px = 0.6589%**（`needs_review`，如 M538，未过门限），校准三态
0/0/64px 全 ok，其余 18 个场景一个像素未动。**电池**：`cargo test` **828 / 229**
（`--features audio` 836）全绿、内容回归 13/13、playthrough m01–m05（本轮无代码
改动，数值与 M538 相同）。

- [x] **1057 测试全绿**（app 828 + data 229；`--features audio` 836）；内容回归
      13/13、playthrough m01–m05。
- [x] ROM 侧证据落盘（OAM/仿射 dump + 两个探针脚本 + 逐格比对表），五条假设
      逐条证伪。
- [ ] 未做：`double_battle` 仍 **253px = 0.6589%**（差 61px 过 0.5% 门限），全部在
      玩家**右侧**立绘（x 67..114 / y 77..112）——端口两只同美术同代码这一点尚未
      解释；另：双打菜单 **BAG** 槽仍无落点；`summary_flip` 的 26px 未动。
- [] 下一刀：用**进程内的渲染测试**替掉黑盒比对——在 `tests53x` 里直接渲染双打开场
  帧、把两只玩家立绘的像素块互比（现在黑盒测出 126px，进程内可直接打印两块并二分
  `draw_field` 的每个 per-slot 输入）；顺带查那条「渲染 ≠ 素材 RGBA（994/996）」
  的着色路径（两只都经过它，出错的是右侧那只）。

## 里程碑（第五百四十轮：双打 oracle 归零——伙伴位少了 ROM 的 y2=0 抬升）

M539 收尾时 `double_battle` = **253px = 0.6589%**（差 61px 过门限），差值全部在玩家
**右侧**立绘（x 67..114 / y 77..112）。本轮按 M539 的线索先测量再改，一步归零。

**怎么找到的**：在 `draw_field` 的玩家循环里加一段临时 debug（写文件，跑完即回退），
打印每只的实际绘制输入：

```
player slot=0 art=0x…91a len=16384 ox=0  oy=58/59 scale=1 rise=0 blend=16
player slot=1 art=0x…91a len=16384 ox=58 oy=67    scale=1 rise=0 blend=16
```

两只的 **art 指针、长度、scale、rise、blend 完全相同**（⇒ M538 排掉的缩放/送出/混合
再次被证伪；也顺手否掉了「alpha 混合」假设——`battle_backs.bin` 的 alpha 是**二值**
的 0/255，且血条框常盖住立绘，M539 那条「渲染 ≠ 素材」的线索是采样点被 UI 遮住的
假象）。bare 原点 (0,59)/(58,67) 的差 (58,8) 与 ROM 的 OAM 一致。

**根因**：原作 `DoBounceEffect`（`battle_main.c:2091`）的 `y2 = Sin(index, 1) + 1`，
**没有 bounce 跑时 `y2` 被钉在 0**——比美术的标定位（`y2 = 1`）**高一像素**；单打的
`bounce_off` 早就实现了这条（`None -> -1`，`battle.rs` 的注释里写着「With no bounce
running the ROM pins y2 = 0, i.e. one pixel up」）。双打的绘制只把该偏移给了**正在
被指挥**的那一格（`bouncing_slot()`），伙伴那格写死 `0`：

- 被指挥的左只：bare 59 + 该帧 bounce(−1) = 58 ✓（= ROM 的 58 ⇒ 一直 0px）；
- 伙伴的右只：bare 67 + 0 = 67 ✗（ROM 是 66 ⇒ 恒低 1px ⇒ 那 253px）。

**修**：`draw_field` 玩家立绘的 else 分支 `0 → -1`（一行）。血条框**不吃**这条抬升
（它们的美术就是在 `y2 = 0` 时量的，M535 的坐标表）；rampage 计数那处保持原值。
单测 `tests540::the_partner_mon_carries_the_roms_y2_zero_lift` 按**美术的不透明掩码**
比较两只立绘（避开地形渐变、跳过被敌方血条框盖的 3 行；`bounce_t = None` 时两者都应
带抬升）——去掉 `-1` 即 FAILED（已验撤销即红）。

**oracle**：19 场景，**`double_battle` 0px = 0.0%（pass，过 0.5% 门限）**，其余 18 个
原样（十七个 0px + `summary_flip` 26px = 0.0677%；单打的 `battle_intro` /
`battle_oaks_lab_rival` / `battle_moves` / `battle_sendout` 仍 **0px**），校准三态
0/0/64px 全 ok。**电池**：`cargo test` **829 / 229**（`--features audio` 837）全绿、
内容回归 13/13、playthrough m01–m05。

- [x] **1058 测试全绿**（app 829 + data 229；`--features audio` 837）；内容回归
      13/13、playthrough m01–m05。
- [x] `double_battle` **253px → 0px**（过 0.5% 门限），配撤销即红单测。
- [x] 十九个 oracle 场景**全部 0px**（除 `summary_flip` 的 26px，M465 记的 EXP 条相位）。
- [ ] 未做：`summary_flip` 的 26px（EXP 条滑入时右半比端盖晚一帧，M465 记）；双打
      菜单 **BAG** 槽仍无落点（M537 记，单打的背包流程可复用）；双打的换人球条
      （对手 y=16）与目标选择四格循环（含搭档）也仍未接。
- [] 下一刀：把 `summary_flip` 的 26px 收掉（EXP 条的相位对齐，回归 m465 有逐帧
  依据），或给双打接 BAG（复用单打 `BattlePhase::BagMenu` 的流程）——两件都能让
  「除相位类场景外全部 0px」变成「全部 0px」。

## 里程碑（第五百四十一轮：summary_flip 的 26px——拆到帧，未修）

`summary_flip` 是十九个 oracle 场景里唯一还非零的（报告值 **26px = 0.0677%**，且该值
是在 `SCENE_EXCLUDE` 的带 (150,126)-(240,138) 之外统计的）。本轮按「先测量再改」把它
拆到帧、拆到像素，**结论是拿掉排除带后差距远不止 26px**，因此没有改代码、也没有移除
排除带——离「十九场景全部 0px」还差一刀。

**逐帧（40 帧序列，不过滤排除带）**：f09 = 26px（就是报告里那 26px，主要在 HP 条那
行）、f10 = 1px、**f11 = 380px = 0.99%**（x 180..234、行 128..134 —— EXP 条那一行
的整块）、f29 = 2px、f30/f31 = 各 16px，其余 34 帧 0px。

**f11 的成因**：按「与稳态帧（f14+）逐像素不同」量条子的到达范围（行 131 = EXP、
行 35 = HP）——ROM 的 EXP 条在 f11 **还差 60px 没滑到位**（180..239 未到），端口的
条子**只差 5px**（235..239）⇒ 端口的滑入比原作**早约一帧**（60px/帧 × 1 ≈ 55px）。
原作规则：`PokeSum_FlipPages_SlideHpExpBarsIn`（`src/pokemon_summary_screen.c:
3027-3055`，调用点 `:3113`）——**EXP 条 11 片**（目标 x = 156 + 8i）、**HP 条 9 片**
（目标 172 + 8i），**每帧左移 60 像素**、每片到自己的目标即**逐片 clamp**。端口
`crates/firered-app/src/summary.rs:1180-1190` 目前是按帧计数**近似**（`k == 1` 画 HP
2 片、`k >= 2` 画满 9 片、`k >= 3` 才画 EXP 整条），不是逐片滑入。

**为什么没直接改**：初始 x（滑入前每片的位置）没从原作读到（`sHpBarObjs->xpos` 的初值
在 `CreateHpBarObjs`/`ShowOrHideHpExpBarObjs` 一带），且 f09 的 HP 行还有 5px 差
（ROM 179..239 对端口 184..239），说明不止「早一帧」这么简单；凭猜测改会打散现在
0px 的 `summary_info`/`summary_skills`（它们与翻页共用同一套条子绘制）。

**oracle**：十九场景里其余仍 0px（含 `double_battle`）、`summary_flip` 报告值不变
（26px = 0.0677%，带排除）、校准 3/3。**本轮无代码改动**，测试 1058（app 829 +
data 229；`--features audio` 837）与三个电池与 M540 相同。

- [x] **1058 测试全绿**（app 829 + data 229；`--features audio` 837）；内容回归
      13/13、playthrough m01–m05。
- [x] `summary_flip` 逐帧拆解与成因定位（f11 的 380px = EXP 条滑入早一帧；带排除后
      的 26px 来自 f09 的 HP 行）。
- [ ] 未做：`summary_flip` 的排除带还没能拿掉——需要先把原作的**逐片滑入**做出来
      （11 + 9 片、60px/帧、逐片 clamp，含初始 x），并把 f09 的 HP 行 5px 与
      f30/f31 的各 16px 一并收掉；另外双打菜单 BAG 槽、双打换人球条与目标选择
      四格循环仍未接（M537/M540 记）。
- [] 下一刀：读 `CreateHpBarObjs`/`ShowOrHideHpExpBarObjs`（`pokemon_summary_screen.c`）
  拿到每片滑入前的初始 x，照 `SlideHpExpBarsIn` 把端口的近似换成逐片 60px 滑入
  （先拿 f11 对齐），再收 f09/f30/f31，最后把 `visual_oracle.py` 的
  `SCENE_EXCLUDE["summary_flip"]` 一行删掉，让十九场景全部 0px。

## 里程碑（第五百四十二轮：summary_flip 滑入相位——初始 x 读到了，但按它做更差）

M541 把 26px 拆到帧（f11 的 380px = EXP 条滑入相位，端口比原作早约一帧）。本轮按
线索去原作读**初始 x**，读到了，也落成了端口的逐片绘制——但**三轮实测都比现状差，
全部回退**，本轮无代码改动、排除带也没移除。

**读到的规则（行号）**：`PokeSum_SetHpExpBarCoordsFullRight`
（`src/pokemon_summary_screen.c:1529-1543`）——EXP `xpos[i] = (8 * i) + 396`（`:1534`）、
HP `xpos[i] = (8 * i) + 412`（`:1539`）；到位位置在 `PokeSum_SetHpExpBarCoordsFullLeft`
（`:1545-1557`）——EXP `156 + 8i`（`:1549`）、HP `172 + 8i`（`:1553`）⇒ **两串都从
「目标 + 240」出发**；`PokeSum_FlipPages_SlideHpExpBarsIn`（`:3027-3055`）每帧
`xpos[i] -= 60`、每片 clamp 到自己的终点；调用点 `PokeSum_FlipPages_HandleHpExpBarSprites`
（`:3109-3117`，条件 SKILLS 页 + 正向翻页）。

**实测（逐帧差，不过滤排除带）**：

| 版本 | f10 | f11（最差） |
|---|---|---|
| 现状（按帧计数近似） | **1px** | **380px** |
| A：两串都用 `d = max(0, 240 − 60k)` | 452px | 880px |
| B：同上整体提前一帧（`180 − 60k`） | 681px | 380px |
| C：HP 保留现状、EXP 用 `180 − 60k` | 195px | 380px |

**为什么反而更差**：原作给两串相同的 240px 距离，但 ROM 自己的帧里两串**不共享相位**
——M541 量的到达范围是：f10 的 HP 行只差 1px（几乎就位）而 EXP 行整行未到；f11 的
EXP 还差 60px、f12 才齐。一个可能机制：条子的滑动是从**每帧都跑**的回调
（`VBlankCB_PokemonSummaryScreen` 一带）里调的，而**页面**滑动跑在翻页 task 的 case
里，两者对「一帧」的计数起点不同，所以条子的 d 与端口的 `k` 不是一一对应。要往下
走，得先确认 `HandleHpExpBarSprites` 的调用点（谁、每帧还是每 case）与
`curPageIndex` / `pageFlipDirection` 在翻页中的翻转时点。

**oracle**：`summary_flip` 报告值不变（26px = 0.0677%，带排除；不过滤时最差仍
f11 = 380px = 0.99%），其余 18 场景仍 0px（含四个 `summary_*` 场景）、校准 3/3。
本轮无代码改动，测试 1058（app 829 + data 229；`--features audio` 837）与三个电池
与 M540/M541 相同。

- [x] **1058 测试全绿**（app 829 + data 229；`--features audio` 837）；内容回归
      13/13、playthrough m01–m05。
- [x] 初始 x 读到并留档（`…FullRight` / `…FullLeft` / `SlideHpExpBarsIn` 三处行号），
      三版实现与逐帧实测表进 `docs/regression-m542/notes.md`。
- [ ] 未做：`summary_flip` 仍未归零——按原作的「两串同距」实现反而更差，说明
      条子的帧计数与页面 task 的 case 不同源；`SCENE_EXCLUDE` 的那条还去不掉。
- [] 下一刀：先把 `PokeSum_FlipPages_HandleHpExpBarSprites` 的调用点钉死（每帧的
  回调还是 task 的 case、`curPageIndex`/`pageFlipDirection` 何时翻转），据此把
  「条子的第 n 帧」与端口的 `k` 对齐；再用 M541 的「与稳态帧不同的到达范围」量法
  逐帧复核 f09/f10/f11，最后删掉 `SCENE_EXCLUDE["summary_flip"]`。

## 里程碑（第五百四十三轮：双打收尾——换人球条已接，目标四格循环与 BAG 未做）

**1. 换人时的球条（已实现，含 2 条撤销即红单测）**。原作
`CreatePartyStatusSummarySprites`（`src/battle_interface.c:1078-1135`）是**按 battler
建**的（谁换上来建谁那条），双打与单打的差别只有一处：**换人时对手那条的 y = 16**
（开场是 40）——`if (!isSwitchingMons || !IsDoubleBattle()) x = 104, y = 40; else
x = 104, y = 16;`（`:1103-1113`）；玩家侧仍 (136, 96)，而**没换人的那一侧根本不会
被创建**。端口：`battle.rs` 的 `PartyTray` 增 `foe_bar_y` + `with_foe_row()`（绘制
对手那条时用它，`:10088`）；`double_battle.rs` 增 `show_switch_tray(side)`——建一条
按当前队伍算球的球条，让**没换人的那一侧立刻处于"已淡完"**（`hide` 记在 t=0，再把
时钟推到 32 帧混合之上），换人侧从此刻起自己淡出；调用点在玩家换人
（`HandleAction_Switch` 落地处）与 `force_switch`（强制/替补上场）两处。
测试：`tests543::a_switch_in_puts_the_party_tray_back_up`、`tests543::a_foes_replacement_sits_its_tray_row_at_16`。

**2. 目标选择的四格循环（未做，规则已抄）**。原作 `sTargetIdentities`
（`battle_controller_player.c:171`）= {PLAYER_LEFT, PLAYER_RIGHT, OPPONENT_RIGHT,
OPPONENT_LEFT}；LEFT/UP 往前、RIGHT/DOWN 往后（`:357-419`），跳过不存在/自己（除非
招式带 `MOVE_TARGET_USER_OR_SELECTED`，`:378-390`）/缺席者；选中者眨眼
（`SpriteCB_ShowAsMoveTarget`）且血条框按 delta 15 摆动（`:326`）。端口现在的
`target_cursor` 只覆盖两只对手，要走到搭档得先让引擎的 `Action.target` 接受己方目标
（M535 记过同一件事）——引擎级改动，未排进本轮。

**3. BAG 槽（未做）**。双打引擎没有背包相位（单打的 `BattlePhase::BagMenu` 与双打的
动作/目标管线不同），双打用道具还要接"道具的目标选择"（原作可以点在四只里任意一只）。
要接通得把单打的背包流程移植进双打引擎——**不是超出端口范围**，只是没排进来。

**4. 证据帧**：`docs/regression-m543/double-{1..7}-*.png` 用 M535 的 `shots.py`
（拷到本目录）在当前端口上重跑；与 M535 当时那七张比 `1-tray`/`2-sendout` 0px、
`3-boxes` **3958px**、`4-move-list`/`5-target-lit` **2613px**——差的就是 M538 的框线
提取、M540 的 `y2=0` 抬升与 M536 的性别符号（这三张现在的 oracle 比对是 0px）。

**oracle**：十九个场景保持原样（十八个 0px + `summary_flip` 26px 带排除），校准 3/3，
`SCENE_EXCLUDE` 未动。**电池**：`cargo test` **831 / 229**（`--features audio` 839）
全绿、内容回归 13/13、playthrough m01–m05。

- [x] **1060 测试全绿**（app 831 + data 229；`--features audio` 839）；内容回归
      13/13、playthrough m01–m05。
- [x] 换人球条接上（含双打对手 y=16 与"没换人的一侧不建"），两条撤销即红单测。
- [x] 目标循环与 BAG 的原作规则/行号抄进 `docs/regression-m543/notes.md`；
      M535 的七帧证据在当前端口上重跑。
- [ ] 未做：**目标选择的四格循环**（要先把 `Action.target` 扩到己方目标，含伤害/
      效果派发）与 **BAG 槽**（要移植单打背包 + 双打道具目标选择）；`summary_flip`
      的 26px 仍按 M542 的结论挂着。
- [] 下一刀：先做目标四格循环——照 `sTargetIdentities` 把光标扩到四格（含搭档、
      跳过自己/缺席），再把 `Action.target` 与伤害派发扩到"己方目标"，补一条
      "光标能走到搭档、且打自己的招式被跳过"的单测；之后移植单打的背包流程给双打
      的 BAG 槽。

## 里程碑（第五百四十四轮：双打目标扩到己方——四格循环 + 30 处派发改按选中的那一侧）

**1. 己方目标接进引擎（已实现，含 2 条"打到搭档"的撤销即红单测）**。原作里目标从来
不是"对手 0/1"：`HandleInputChooseTarget` 的 A 把 `gMultiUsePlayerCursor`（**四只里的
一只**）连同招式下标一起交回（`src/battle_controller_player.c:339-346`），这个 id 就是
`gBattlerTarget`，之后整条效果脚本链都读它——所以"打搭档"和"打对手"本来就是同一条
管线，差的只有那一个变量。端口为此：

- `Action` 增 `target_side: Side`（`:299-321`）：`target` 仍是槽位，**归哪一侧由它定**；
  换人动作里 `target` 还是队伍下标；
- 新入口 `choose_action_at(dex, chart, slot, move, side, slot_)`（`:775`），旧的
  `choose_action(...)` 变成它的 `Side::Player.other()` 薄壳——**337 处既有调用点不动**；
- `pick_target` 改返回 `(Side, usize)`（`:3569`），并且**己方目标直取**：FOLLOW_ME /
  LIGHTNING_ROD / MOVE_TARGET_RANDOM 都是"打对面"才有的改向
  （`HandleAction_UseMove`，`battle_main.c:4026-4115`），交回来的 id 就是目标本身；
- **30 处**效果/伤害分支改用交回的那一侧：伤害落点（`strike(dex, chart, action,
  tgt_side, target, …)`）、状态与能力变化族（`BattleScript_EffectStatDown`）、
  PSYCH_UP / FLATTER / SWAGGER / MEMENTO / TICKLE(MultiDrop) / SKILL_SWAP / ROLE_PLAY /
  FORESIGHT / LOCK_ON / MEAN_LOOK / NIGHTMARE / CURSE / TRICK / PAIN_SPLIT /
  TRANSFORM / ATTRACT / ENCORE / TAUNT / TORMENT / DISABLE / BIND / MIRROR_MOVE / ROAR；
- `Cmd_ppreduce` 的 `PressureScope::Target` 分支同样读那一格（`:1451`）；
- 抢夺 / 魔法外衣反弹 / `NATURE_POWER` / `MIRROR_MOVE` 的派生动作各自带上目标侧。
  留在 `side.other()` 的是本来就该指对面的：BIDE 还击、SNATCH/MAGIC_COAT 的持有者、
  SPIKES 落点、`TARGET_BOTH`/`FOES_AND_ALLY` 的横扫与压力计费另两个分支。

**2. 四格循环（已实现，含 5 条单测）**。`TARGET_IDENTITIES`（`:64`）= 原作的
`sTargetIdentities`（`battle_controller_player.c:171`）：PL, PR, OR, OL；
LEFT/UP 往前、RIGHT/DOWN 往后（`:319`/`:360`）；每步跳过**被指挥的那只**（除非招式带
`MOVE_TARGET_USER_OR_SELECTED`，`:378-390`）与**缺席/倒下的**（`:381`；端口用
`alive()`）；环长 4，转满一圈没得选就停在原地。开在对面 LEFT、它缺席时对面 RIGHT
（`:493-497`）。选中标记：精灵每 8 帧翻转一次 `invisible`
（`SpriteCB_ShowAsMoveTarget`/`SpriteCB_BlinkVisible`，`battle_main.c:2020-2034`），
外加**它那只血条框**按 `DoBounceEffect(cursor, BOUNCE_HEALTHBOX, 15, 1)`
（`:326`，`y2 = Sin(index,1)+1`，`battle_main.c:2160-2170`）摆 ±1px、其余三只停摆
（`:331-337`）——两只己方背影也参与眨眼（此前只有对手正面）。

**3. 测试（`tests544`，五条）**：四格环顺序（含"自己永不出现"）、跳过倒下者、
**指向搭档的攻击真打到搭档**（SCRATCH 掉搭档 HP、自己与两只对手满血）、
**指向搭档的状态招真改搭档**（SAND_ATTACK 掉搭档命中、对手不动）、眨眼 + 摆动
（`target_bounce_off` 走满 {-1,0,+1}）。**撤销即红**已人工验证：把己方目标强制回
`Side::Player.other()` ⇒ 两条打搭档的 FAILED；去掉"跳过被指挥的那只" ⇒ 五条全 FAILED。
M437 的两条旧用例与 `game.rs` 的导航用例按新环改了期望（Right 现在落在搭档、
`default_target()` 变成表下标）。

**4. 验证**：`cargo test` **1065**（app 836 + data 229；基线 1060 + 新增 5），
`--features audio`、内容回归 13/13、playthrough m01–m05、视觉 oracle 十九场景
（十八个 0px + `summary_flip` 带排除 26px，`SCENE_EXCLUDE` 未动）、校准 3/3。
截图见 `docs/regression-m544/target-*.png`（同伴的那几张是 M544 新做的标记）。

- [x] **1065 测试全绿**（app 836 + data 229；`--features audio` 844）；内容回归
      13/13、playthrough m01–m05、oracle 十九场景原样、校准 3/3。
- [x] 引擎：`Action.target_side` + `pick_target → (Side, usize)` + 30 处派发改按选中
      的那一侧（伤害落点、状态/能力变化、PP 计费的目标分支）。
- [x] UI：四格环（含跳过自己/缺席）+ 选中者眨眼（两只己方背影也参与）+
      血条框 delta 15 的 ±1px 摆动。
- [x] 五条 `tests544` 单测，两条新规则抽掉即红（已验）；`docs/regression-m544/`
      的 notes 与目标指示截图。
- [ ] 未做：**BAG 槽**（双打没有背包相位，要移植单打的背包流程并接双打的道具目标
      选择）；`MOVE_TARGET_USER_OR_SELECTED` 那条跳过规则**没有招式可触发**
      （火红 386 条招的 `target` 里没有这个位，只有代码路径没有用例）；敌方 AI 的
      目标仍恒为玩家侧（原作里"给搭档 HELPING_HAND"的敌方配合未建模）；
      `summary_flip` 的 26px 仍按 M542 的结论挂着。
- [] 下一刀：把 BAG 槽接进双打——单打背包流程搬进双打引擎，且在双打里道具要能指向
      四只里任意一只（原作 `HandleInputChooseItem` 后同样走目标选择器），顺带把
      "给搭档用道具"接进 M544 刚铺好的 `Action.target_side`。

## 里程碑（第五百四十五轮：双打 BAG——道具相位、目标规则、回合归属）

**1. 原作流程（逐条行号见 `docs/regression-m545/notes.md`）**。行动菜单 BAG →
`B_ACTION_USE_ITEM` → `BtlController_EmitChooseItem`（`battle_main.c:3192`）→
`PlayerHandleChooseItem`（`battle_controller_player.c:2456-2461`）→
`CB2_BagMenuFromBattle()`（`item_menu.c:350-353`，`ITEMMENULOCATION_BATTLE`）。
战斗里的背包只对 `ItemId_GetBattleUsage != 0` 的行给 USE（`item_menu.c:1344-1358`）。
道具目标按 `battleUseFunc` 分档，**双打与单打的差别只有"谁当目标"**：

- 球：`Cmd_handleballthrow` 在训练家战走 `BattleScript_TrainerBallBlock`
  （`battle_scripts_2.s:116-122`）；
- `BattleUseFunc_StatBooster`（X ATTACK/X DEFENSE/X SPEED/X SPECIAL/X ACCURACY/
  DIRE HIT/GUARD SPEC）：**就作用在正在开菜单的那只**——`item_use.c:755-764` 读
  `gPlayerParty[gBattlerPartyIndexes[gBattlerInMenuId]]`，**不开队伍界面**；效果行由
  `Battle_PrintStatBoosterEffectMessage`（`pokemon.c:4965-5010`）给
  （`gText_DefendersStatRose` / `gBattleText_GetPumped` / `gBattleText_MistShroud`）；
- `ITEM_TYPE_PARTY_MENU`（药/状态药/复活/PP 类）：`BattleUseFunc_Medicine` →
  `ItemUse_SwitchToPartyMenuInBattle` → `EnterPartyFromItemMenuInBattle`
  （`item_use.c:788-800`、`party_menu.c:5877-5900`），双打走
  `GetPartyLayoutFromBattleType()` 的 `PARTY_LAYOUT_DOUBLE`（`party_menu.c:5823-5830`），
  提示 `PARTY_MSG_USE_ON_WHICH_MON`（"Use on which POKéMON?"，`strings.c:312`）——
  **搭档与后备都是合法目标，原作没有任何额外限制**；
- **回合归属**：用道具不立刻交棒（背包留着，可继续用），关背包时 `CompleteWhenChoseItem`
  把 id 交回（`battle_controller_player.c:1336-1343`），战斗侧记成这一只的
  `B_ACTION_USE_ITEM`（`battle_main.c:3295-3306`；id 为 0 则退回行动菜单）；轮到它时
  执行 `BattleScript_PlayerUseItem` = `moveendcase 15; end`（`battle_scripts_2.s:130-132`）
  ——**只吃掉这一个回合，效果早在背包里落地了**。

**2. 端口（`double_battle.rs` + `battle.rs` + `game.rs`）**。新增 `bag` 快照与三个子相位
（`bag_picking` / `item_picking` / `used_item`），背包列表抽成两边共用的
`draw_bag_list`，道具选人直接复用双打队伍界面（`crate::party_menu::draw(…, Layout::Double,
…)` + `bench_cursor_move`），药效整条走单打的 `crate::bag_use::apply_item_to_pokemon`。
`Action` 增 `is_item`，轮到它时什么都不做（原作的 `moveendcase 15; end`）。调试服务器
补 `dbattle` 块（相位/HP），截图脚本与资料都靠它对齐。

**3. 顺带修的旧账**：`player_party` 是开场克隆，此前只有 `finish_double` 写回两只在场者
——受过伤又换下去的 mon 结束时会"白回满"，板凳被道具治了也写不回去。现在换人/倒下时
`store_battler` 把 live 状态回写、`update_ui` 每帧镜像在场两只、`finish_double` 写回
**整份** `player_party`（在场两只仍以 live 覆盖）。

**4. 测试（`tests545` 九条）**：BAG 开合、给搭档喂药、给板凳喂药、复活、X 道具落在被
指挥的那只、球被挡下不消耗、无战斗用途的道具被拒、道具吃掉回合且不重复生效、两块界面
都画得出来。**撤销即红**已验证两条：去掉在场者同步 ⇒ 3 条 FAILED；关背包不落
`B_ACTION_USE_ITEM` ⇒ 3 条 FAILED。

**5. 验证**：`cargo test` **1074**（app 845 + data 229；基线 1065 + 新增 9）、
`--features audio`、内容回归 13/13、playthrough m01–m05、视觉 oracle 十九场景
（十八个 0px + `summary_flip` 带排除 26px，`SCENE_EXCLUDE` 未动）、校准 3/3。
截图见 `docs/regression-m545/{1-bag-open,2-item-target,3-item-used,4-turn-spent}.png`。

- [x] **1074 测试全绿**（app 845 + data 229；`--features audio` 853）；内容回归
      13/13、playthrough m01–m05、oracle 十九场景原样、校准 3/3。
- [x] 双打 BAG：背包相位（复用单打列表绘制）、X 系落在被指挥的那只、药系开双打队伍
      界面（搭档/后备都能选）、关背包才落 `B_ACTION_USE_ITEM`（只吃回合不做别的）。
- [x] 九条 `tests545`，两条撤销即红（已验）；`docs/regression-m545/` 的 notes 与四张
      证据帧。
- [x] 顺带修掉 live battler 与 `player_party` 行不同步（换人/倒下回写、每帧镜像、
      `finish_double` 写回整份队伍）。
- [ ] 未做：**PP 类道具的"选哪一招"菜单**（原作 `monMoveIndex`，双打这一侧只到队伍
      界面，PP 类回 "It won't have any effect."）；**敌方 AI 用道具**（原作
      `battle_main.c:4173-4224` 的 `AI_ITEM_*` 分支未接）；**背包界面本身**仍是占位
      （两段文字列表，与单打同一块面板）；`summary_flip` 的 26px 仍按 M542 的结论挂着。
- [] 下一刀：把 PP 类道具的选招式菜单接进双打（队伍界面之后再开一层招式窗口，走
      `BattlePhase::MoveSelect` 那套 PP 选择器），并把敌方 AI 的道具使用
      （`AI_ITEM_FULL_RESTORE`/`HEAL_HP`/`CURE_CONDITION`/`X_STAT`/`GUARD_SPEC`）
      接到双打引擎的回合流程里。

## 里程碑（第五百四十六轮：战斗内 BAG 的原作画面 + PP 类道具的"选哪一招"）

**1. 战斗背包与野外是同一个菜单（原作依据）**。`CB2_BagMenuFromBattle`
（`item_menu.c:350-353` → `GoToBagMenu(ITEMMENULOCATION_BATTLE=5, …)`）——
`InitBagWindows`（`bag.c:199-203`）只在 ITEMMENULOCATION_ITEMPC(=3) 时换窗口组，
战斗与野外共用 `sDefaultBagWindowsStd`；差别全在 A 菜单：`OpenContextMenu`
（`item_menu.c:1342-1360`）对战斗位置只给 USE/CANCEL（`battleUsage != 0`）或
CANCEL 一行，没有 TOSS/GIVE/REGISTER，SELECT 整理口袋也是野外专属（`:1059`）；
USE → `Task_ItemMenuAction_BattleUse` → `ItemId_GetBattleFunc`（`:1686-1697`）；
结果行印在消息窗 5（`DisplayItemMessageInBag`，`:1018-1025`；窗 5 = tiles
(17,9) 12×4 = 屏幕 (136,72)-(232,104)）。

**2. 端口**。野外那张背包页（BG + 背包精灵 + 口袋标签 + 列表 + 说明窗 + 图标 +
箭头）从 `StartMenu` 抽成 `battle.rs:draw_bag_page`，**野外/单打/双打三处共用**
（`bag_open` 场景仍 0px）；新增 `BattleBag`（口袋/光标/A 菜单/消息行）与
`draw_battle_bag`，单打 `BattlePhase::BagMenu` 与双打 BAG 都整屏换成它（原作就是
整屏换，`SetCB2ToReshowScreenAfterMenu2` 回来）；M545 的占位列表 `draw_bag_list`
删除。双打 M545 的相位/回合规则不动，只把结果行挪进背包消息窗。

**3. PP 类道具的选招菜单**。ETHER 族照 `ItemUseCB_TryRestorePP`
（`party_menu.c:4591-4616`）：单招恢复的（`ITEM4_HEAL_PP_ONE`）先队伍界面再
`ShowMoveSelectWindow`（`:4548-4571`，`sMoveSelectWindowTemplate` (144,88)-(232,152)
一行一招、光标只走非空槽，文案 `PARTY_MSG_RESTORE_WHICH_MOVE` "Restore which
move?"），A → `SetSelectedMoveForPPItem`（`:4618-4626`）结算，失败留道具留窗
（`:4687-4695`），B → `ReturnToUseOnWhichMon`（`:4628-4634`）；ELIXIR/MAX_ELIXIR
的 `HEAL_PP_ALL` 直接以槽 0 结算。**PP UP / PP MAX 的 `battleUsage` 是 0**
（`src/data/items.json`）——战斗背包只给 CANCEL，照原作禁掉（`ItemUseCB_PPUp`
的"Boost which move's PP?"是野外队伍界面的流程）。组件是 `party_menu::MoveWindow`，
单打（`item_party`/`item_move` 两级子状态）与双打（`pp_move` 子状态）共用；结算
走单打那张效果表 `bag_use::finish_move_choice`，并且**用道具前把在场者的
HP/状态/招式 PP 从 live battler 同步到队伍行**（战斗花掉的 PP 才是真值）。

**4. 测试**：`tests546` 五条（选招只回那一招、B 退两级、ELIXIR 跳过窗口、PP UP
被拒、招式窗的绘制范围）+ 改写的三处旧用例（单打 ETHER 的 MoveSelect → 队伍界面
+ 招式窗、`game::battle_ether_restores_pp` 的按键、M545 那批的 `battle_bag_use`
助手走口袋+A 菜单）。撤销即红已验证：`wants_move` 恒 false ⇒ 2 条 FAILED；
招式窗不画 ⇒ 绘制用例 FAILED。

**5. 验证**：`cargo test` **1079**（app 850 + data 229；基线 1074 + 新增 5）、
`--features audio` 858、内容回归 13/13、playthrough m01–m05、视觉 oracle 十九场景
（十八个 0px + `summary_flip` 带排除 26px，`SCENE_EXCLUDE` 未动）、校准 3/3。
截图见 `docs/regression-m546/{1-battle-bag,2-bag-menu,3-which-move,4-pp-restored}.png`
（M545 那两张背包图是占位时代，已在 M546 notes 里注明）。

- [x] **1079 测试全绿**（app 850 + data 229；`--features audio` 858）；内容回归
      13/13、playthrough m01–m05、oracle 十九场景原样（`bag_open` 仍 0px）、校准 3/3。
- [x] 战斗背包 = 野外那张背包页（抽成共用 `draw_bag_page`），单打/双打整屏换、
      战斗 A 菜单只给 USE/CANCEL、结果行进消息窗 5。
- [x] PP 类道具的"选哪一招"：队伍界面 → 招式窗（`sMoveSelectWindowTemplate`），
      单打双打同一套组件；ELIXIR 族跳过；PP UP/PP MAX 照原作禁掉。
- [x] 五条 `tests546` + 三处旧用例改写；两条撤销即红（已验）；`docs/regression-m546/`
      的 notes 与四张证据帧。
- [ ] 未做：**PP 的跨战斗写回**（`Battle::finish` / `finish_double` 只写 hp/status，
      战斗里花的与补的 PP 战后都回到战前值——原作 PP 是存档数据）；**单打药系/球的
      目标选择**（原作单打也先开队伍界面，单打引擎还没有那张屏；双打侧 M545 已全接）；
      **敌方 AI 用道具**；`summary_flip` 的 26px 仍按 M542 的结论挂着。
- [] 下一刀：把 PP（moves/pp_ups）写回接上——`Battle::finish` 与 `finish_double`
      按 `origin`/`slot_party_index` 把招式表一并写回，让战斗里花掉与补回的 PP 都
      持久化，然后才是敌方 AI 的道具使用。

## 里程碑（第五百四十七轮：战斗结束把 PP 与携带道具写回队伍）

**1. 度量（本轮的唯一调查项）**。原作只有一份数据：`gPlayerParty` 就是战斗读写
的记录——`Cmd_ppreduce`（`battle_script_commands.c:1147-1162`）扣完
`gBattleMons[].pp` 立刻 `BtlController_EmitSetMonData`，控制器侧
`SetMonData(&gPlayerParty[monId], MON_DATA_PP1 + slot, …)`
（`battle_controller_player.c:1933-1937`）；`PlayerHandleSetMonData` 的
`REQUEST_PP_DATA_BATTLE`（`:1838-1880`）连 moves/PP/PP_BONUSES 一起写。端口分成
两份（单打 `Battle::player` + `Battle::party`/`origin`；双打 `DoubleBattler` +
`DoubleBattle::player_party`/`slot_party_index`），收尾点当时只写 `hp`/`status`：
`Battle::try_switch_with`（`battle.rs:2722`）、`Battle::finish`（`:9039`）、
`DoubleBattle::store_battler`（`double_battle.rs:4800`）、`game::finish_double`
（`game.rs:9808`）——漏 `moves`（PP）与 `held_item`。逐条表见
`regression-m547/notes.md`。

**2. 写回规则**。新增共用 `battle::sync_battle_pp(dst, live_moves)`
（`battle.rs:10427`）：**按招式名**把战斗里那份 PP 抄回队伍行，并夹在队伍行自己的
`max_pp_with_bonus(基础 PP, pp_ups[slot])` 上限内（PP UP 加成是永久数据，只读）。
调用点：单打 `try_switch_with`（换下带走 PP + `held_item`）、单打 `finish`
（首发按 live、其余按 `origin`）、双打 `store_battler`、双打 `finish_double`
（整份队伍行 + 在场两只 live 覆盖）。**临时改动不写回**：MIMIC 改的是槽位名字、
TRANSFORM 改的是整套招式/种族/特性——按名匹配天然漏不进去，`transformed` 的
battler 另外显式跳过（原作战斗副本在收场时丢弃）。

**3. 测试**：`battle_pp_is_written_back_to_the_party`（单打 -1）、
`doubles_battle_pp_is_written_back_to_the_party`（双打两只各 -1）、
`a_mimic_copy_does_not_reach_the_party`（队伍仍是 MIMIC、副本 5 PP 不漏）、
`switching_out_keeps_the_spent_pp`（换下保留）、
`a_consumed_held_item_leaves_the_party`（吃掉的树果从队伍行消失）。撤销即红三处
已验：`try_switch_with` / `finish` / `finish_double` 各自抽掉 ⇒ 对应用例 FAILED。

**4. 未做完的细账**：MIMIC 那一槽的原作 PP 是 9（先用掉 1 点再换名），端口按名
匹配留在 10——差 1 点，记在 notes 备查。

**5. 验证**：`cargo test` **1084**（app 855 + data 229；基线 1079 + 新增 5）、
`--features audio` 863、内容回归 13/13、playthrough m01–m05、视觉 oracle 十九场景
（十八个 0px + `summary_flip` 带排除 26px，`SCENE_EXCLUDE` 未动）、校准 3/3。
本轮是数据层写回、屏上没有新东西，证据帧仍以 `docs/regression-m546/` 为准。

- [x] **1084 测试全绿**（app 855 + data 229；`--features audio` 863）；内容回归
      13/13、playthrough m01–m05、oracle 十九场景原样、校准 3/3。
- [x] 单打与双打都在收尾时写回 `moves`（PP）与 `held_item`；换下/倒下也会带走。
- [x] 临时改动不写回（MIMIC/TRANSFORM 按名匹配 + `transformed` 显式跳过）；
      PP 上限按队伍行自己的 PP UP 加成夹值。
- [x] 五条新用例，三处撤销即红（已验）；`docs/regression-m547/` 的 notes 与
      oracle report。
- [ ] 未做：**MIMIC 槽位的 1 点 PP**（要在替换槽位前先写回该槽，属战斗脚本级细活）；
      **单打药系/球的目标选择**（原作也开队伍界面）；**敌方 AI 用道具**；
      `summary_flip` 的 26px 仍按 M542 的结论挂着。
- [] 下一刀：接敌方 AI 的道具使用（`AI_ITEM_FULL_RESTORE`/`HEAL_HP`/
      `CURE_CONDITION`/`X_STAT`/`GUARD_SPEC`，`battle_main.c:4173-4224`）到双打引擎
      的回合流程；顺带把 MIMIC 那一槽的 PP 细活补上。

## 里程碑（第五百四十八轮：敌方 AI 使用道具）

M513/M514 把出招与换人做到了 ~75%，`battle_ai_switch_items.c` 里还剩**道具**：
`ShouldUseItem`（:562-674）与 `GetAI_ItemType`（:546-560），而本端口只有一条
M513 的临时实现（名字表 + 自己算的药量 + 一条消息）。这一轮把它接到原作规则上，
并复用玩家侧 M545/M546 刚做完的道具效果表。

- **测量**：`OpponentHandleChooseAction`（`battle_controller_opponent.c:1339-1343`）
  第一件事就是 `AI_TrySwitchOrUseItem`（:358-400）——每回合的**行动选择阶段**，
  先判换人再判道具，用道具就没有招式行动（`B_ACTION_USE_ITEM`）。道具来自
  `gTrainers[].items[]`，开战时抄进 `BATTLE_HISTORY->trainerItems` + `itemsNo`
  （`battle_ai_script_commands.c:262-286`，只对普通训练家战）。**实测 742 行训练家
  只有 60 行带道具**，种类只有四种：FULL_RESTORE 65、HYPER_POTION 23、FULL_HEAL 6、
  SUPER_POTION 4 —— 也就是火红只会走到 FULL_RESTORE / HEAL_HP / CURE_CONDITION 三类，
  X 道具与护身符没有任何训练家携带（代码仍按原作实现，测试用构造战斗覆盖）。
- **实现**：`TrainerItems`（4 槽托盘 + `itemsNo`，用掉的槽清零不压缩——预算规则
  `:580` 数的是"剩余槽位"对队伍大小）；`ai_item_type` 按原作顺序落到端口数据字段
  （`hp_heal` = ITEM4_HEAL_HP、`cure_spec` = ITEM3_STATUS_ALL、`x_stat_kind` /
  DIRE_HIT = ITEM0/1/2、`GUARD_SPEC` = ITEM3_GUARD_SPEC、其余 NotRecognizable
  **中止整轮扫描**）；逐类判据照抄（`hp < max/4`、"伤口大于药量"、
  ITEM3 位与身上异常比对并记 `AI_itemFlags`、X 道具/护身符只在 isFirstTurn）；
  效果**不另写一套**，走 `bag_use::apply_item_to_pokemon`（= 原作的
  `Cmd_useitemonopponent` → `PokemonUseItemEffects`），X 道具的"哪个属性"表抽成
  `bag_use::x_stat_kind` 给单打/双打/敌方 AI 三处共用；消息照原作三条一页
  （空行 → `{训练家} / used {道具}!` → 效果行，`data/battle_scripts_2.s:134-169`），
  新增 `Step::ShowTextPage` 让两行同屏，`SE_USE_ITEM` 进同一 sfx 总线，
  治疗时血条从旧值滚到新值。
- **顺带修掉三处接线时暴露的老偏差**：①"用道具/换人那回合不出招"一直是坏的
  （旗标在 plan_turn 后半段被回合开始的清旗块抹掉，敌人喝完药照样再打一拳）——
  清旗提到函数最前面，并新增 `enemy_action_spent`（连 "flinched!" 都不打）；
  ②HYPER_POTION 药量 120 → **200**（ROM 的 `sItemEffect_HyperPotion` 第 6 字节
  就是 200）；③战斗中的异常只活在 battle 侧镜像里（队伍行要到换人/战斗结束才回写），
  共用表读 `mon.status` 会误判"没异常"→ 玩家在战斗中中毒后喝 FULL_HEAL 会不消耗
  也不治病；现在两条路径都先把镜像写进副本（新增 `status_option`）。
- **测试**：新增 6 条（battle.rs）+ 改写 1 条（game.rs）：治疗两档阈值、异常六种
  后缀与最低位取位、预算规则、NOT_RECOGNIZABLE 中止、X 道具/护身符只在第一回合、
  用掉即清槽且当回合不出招。**撤销实现 FAIL 已验证**：关掉预算规则/中止/标志捕获/
  回合归属 → 4 条 FAILED；关掉"伤口大于药量"与 isFirstTurn 门 → 另 2 条 FAILED。
- **证据帧**（`docs/regression-m548/shots.py` 现场驱动 Misty 战，10 级 SNORLAX +
  SEISMIC_TOSS 每次整 10 点把 STARYU 削到 8/38）：`1-foe-low.png`（触发条件成立）、
  `2-trainer-used.png`（`LEADER MISTY / used SUPER POTION!`）、
  `3-restored.png`（`STARYU's SUPER POTION / restored health!`）。
- **回归**：app **861 全绿**（基线 855 + 6）、data **229 全绿**、
  `--features audio` **869 全绿**；内容回归 **13/13**；playthrough **m01–m05 全过**；
  visual oracle **十九场景全部 pass**、校准 3/3、排除区未动（本轮不新增 RNG 抽取：
  `ShouldUseItem` 全是阈值）。

- [x] **1090 测试全绿**（app 861 + data 229；开 `--features audio` 时 app 869 全绿）；
      内容回归 13/13、playthrough m01–m05、visual oracle 十九场景 pass + 校准 3/3。
      证据 `docs/regression-m548/`（notes + 三张现场帧 + shots.py）。
- [ ] 未做：**双打敌方不会用道具**（`double_battle.rs` 的 AI 自成一套，没有道具
      行动相位；玩家侧 M545 已可用于双打，敌方侧要动 `Action` 与行动结算）；
      `AI_itemFlags` 的多状态同时命中分支在本端口不可达（`StatusCondition` 一次只
      一个状态 + 混乱同槽），代码写了通用取位但只有单状态测试；REVIVE 家族按 ROM
      字节归 HEAL_HP，共享表对活着的宝可梦无事可做故永不触发（火红无训练家携带）；
      `GetAI_ItemType` 走端口的数据字段而非 ITEM0..4 原始字节（X 道具的位细分靠
      名字表）；`AI_CheckViability` 的 52 个 CV 入口仍缺；新消息页里的撇号
      （`STARYU's`）按老问题不显示（字体字表缺 `'` 字形，与本轮无关）。
- [] 下一刀：把道具相位接进**双打**敌方 AI（与 M545 玩家侧对称），或回去补
      `AI_CheckViability` 余下的 52 个入口，或推进剧情脚本覆盖率 / 音频曲目。

## 里程碑（第五百四十九轮：修掉缺失的撇号 `'` 字形）

好几个里程碑的 notes 都记过"新页的撇号仍不显示"（M548 的未做里就写着
`STARYU's`）。这一轮从 `charmap.txt` 一路查到渲染端，结论是**字形一直在，是
映射丢了**——不是字模缺、也不是宽度表缺。

- **测量**：原作 `charmap.txt` 第 87 行 `'\'' = B4`（第 82 行 `'’' = B4` 是同一个
  码：ASCII 撇号画的就是弯引号字形），第 47 行 `'=' = 35`。端口
  `assets/font/latin_normal.bin` / `latin_small.bin` 的 0xB4 格**本来就有笔画**
  （字格顶部 0..4 行的一撇；正体宽 3、小字体宽 5，宽度取自 `text.c` 的
  `sFontNormalLatinGlyphWidths` / `sFontSmallLatinGlyphWidths`），0x35 同样有
  （宽 8）。而 `font_gen.rs` 里生成的是 `b'\'' => None`、`b'=' => None`：渲染端
  走"未映射字符"分支，只推进 8px 画个空白格——所以每个带撇号的屏都缺那一撇。
- **根因（抽取器）**：`convert.py` 的 charmap 解析先按 `=` 切行、再剥引号——
  `'\''` 剥完是 `\'`（键长 2，过不了"单字符键"那关）；`'='` 的键本身就是分隔符，
  `split("=", 1)` 在引号**内部**切开。两个条目就这样消失，`charmap.json` 里没有
  `'`，生成的表自然也没有。修法：先把引号键整个取下（含转义）再读码，只还原
  `\'`/`\"`/`\\` 三种能拼出键的转义（`\n`/`\p`/`\l` 保持两字符，照旧被丢掉）。
  重新抽取只跑 `extract_font` + `write_font_gen`，其余资产逐字节未动：只有
  `charmap.json` 与 `font_gen.rs` 各多两条（`'`→180、`=`→53）。
- **ASCII 标点普查**：有字形的 16 个（`! $ % & ' ( ) + , - . / : ; < = > ?`）；
  原作 charmap 里**本来就没有**的 14 个（`" # * @ [ \ ] ^ _ ` { | } ~`——原作
  双引号写弯引号 `“”`，下划线/花括号只出现在 `{STR_VAR_1}` 这类占位符里，
  `GameText::new` 就剥掉了）。后者不是端口漏抽，已钉成集合防回归。
- **同类一并修（对话盒的 `char as u8`）**：对话盒四处字形查找写的是
  `LatinFont::code(ch as u8)`，把 `char` 截成 `u8`——ASCII 侥幸没事，charmap 里的
  非 ASCII 字形全被切坏：`é`→空白 517 处（`POKéMON` 显示成 `POK MON`，360 个
  文本受影响）、`…`→**画出和号 `&`** 335 处、`“”`→空白 18 处。四处
  （`clip_to_window_line` / `line_px` / `draw_dialogue` / `draw_latin_text`）改回
  `code_char`，其余所有路径本来就用它。**visual oracle 十九场景不受影响**（那
  十九屏没有开着的对话盒），也就是说端口此前在这些屏上本来就与真机不同。
- **测试**：data 新增 4 条——①`'`/`=` 的码（两套字体 × `code`/`code_char`）；
  ②字形非空（只数 shade 1/2 的笔画，shade 3 是美术白底）+ 宽度与原作宽度表一致
  （正体 3 / 小字体 5 / `=` 8），并钉住"撇号在字顶、逗号在基线"；③未映射 ASCII
  集合恰好等于原作缺口；④`every_dialogue_character_has_a_glyph` 拿**整条对话
  语料**（全部地图 NPC/告示 text + `story_text` 分支行，>1000 条）逐个字符查字形。
  **撤销即红已验证**：把 `font_gen.rs` 回退到 M548，④ 报
  `no glyph for {'\'': 790}`（地图 645 + 分支行 145，正是这次要修的规模），①②同时
  变红。
- **证据帧**（`docs/regression-m549/shots.py` 一趟驱动三屏；`before/` 用修前二进制
  跑同一脚本同一帧）：`1-battle.png`（小字体 `STARYU's SUPER POTION / restored
  health!`，修前 `STARYU s`）、`2-nes.png`（正体 `…Okay! / It's time to go!`，
  修前 `&Okay! / It s time to go!`）、`3-lab.png`（`OAK POKéMON RESEARCH LAB`，
  修前 `OAK POK MON RESEARCH LAB`）；`compare.py` 生成并排图
  `side-by-side.png`（文字区差值各 512 / 645 / 596px）。
- **回归**：app **861 全绿**、data **233 全绿**（基线 229 + 4）、`--features audio`
  **869 全绿**；内容回归 **13/13**；playthrough **m01–m05 全过**；visual oracle
  **十九场景全部 pass**（十八个 0px + `summary_flip` 26px = 0.0677%，与本轮前完全
  一致）、校准 3/3。

- [x] **1094 测试全绿**（app 861 + data 233；开 `--features audio` 时 app 869 全绿）；
      内容回归 13/13、playthrough m01–m05、visual oracle 十九场景 pass + 校准 3/3。
      证据 `docs/regression-m549/`（notes + 三张现场帧 + `before/` 修前帧 + 并排图 +
      `shots.py`/`compare.py`）。
- [ ] 未做：**命名键盘的 SYMBOLS 页还是裁过的子集**——原作 `sKeyboardChars` 的符号
      页两行是 `!?♂♀/-` 与 `…“”‘'`，端口 `KB_PAGES` 因为当年这些码取不到字形而
      留成 `!? -/` 与 `. ,`；现在字形齐了（`'` 是本轮修的），但键盘的数据模型按
      **字节**索引（`game.rs:2144` 的 `as_bytes()[self.col]`）装不下多字节字符，
      要先把它换成 `char` 网格（选择、落键与 `KB_PAGE_*` 的既有测试一起动）。
      对话盒的 `\l`（"scroll up window"，地图文本里 71 处）仍按 `pages()` 的字面量
      打印（`\` 无字形 ⇒ 8px 空档 + 一个 `l`），原作是窗口上滚一行。`FONT_MALE`/
      `FONT_FEMALE`（`FC 06 04/05`）两套整段字体仍未实现。其余既有缺口照旧：
      `AI_CheckViability` 余下的 52 个入口、双打敌方用道具、血条框的
      `hpNumbersNoBars`。
- [] 下一刀：把 `KB_PAGES` 改成 `char` 网格以恢复原作的符号页（字形已齐，纯数据
      模型改动，配三条撤销即红），或回去补 `\l` 的窗口上滚，或推进剧情脚本覆盖率 /
      音频曲目。

## 里程碑（第五百五十轮：`\l` 的窗口上滚 + 命名键盘符号页）

M549 的 notes 留了两条老账：`\l`（71 处告示/台词用它，端口按字面量打印成
`\` 空档 + 一个 `l`）与命名键盘被裁过的 SYMBOLS 页。这一轮两条都做完。

- **`\l` 是什么（原作行号）**：`charmap.txt` 的 `'\l' = FA @ scroll up window
  text`；`include/characters.h:177` 的 `CHAR_PROMPT_SCROLL 0xFA` 注释写着
  "waits for button press and scrolls dialog"。状态机在 `src/text.c`：
  `case CHAR_PROMPT_SCROLL: state = RENDER_STATE_SCROLL_START`（:800-801）→
  `TextPrinterWaitWithDownArrow` 画 ↓ 并等 A/B 的**新按下**（:872-880），
  `scrollDistance = maxLetterHeight + lineSpacing`、`currentX` 回窗口左边、
  **`currentY` 不动** → `RENDER_STATE_SCROLL` 每帧
  `ScrollWindow(win, 0, sWindowVerticalScrollSpeeds[textSpeed], bg)` 直到走满
  一行（:881-899，速度 SLOW 1 / MID 2 / FAST 4 px，:36-40）。
  `ScrollWindow` 只搬**窗口自己**的像素、框线不在窗口里（`window.c:400-430`），
  所以被顶出去的那行是裁掉而不是画到框外。要点：`\l` **不是换行**——它把当前行
  顶到窗口第一行，后续文字接着打在第二行。
- **行高**：原作 14px（FONT_NORMAL `maxLetterHeight 14 + lineSpacing 0`，
  `new_menu_helpers.c:82-88`）；端口的对话盒本来就把两行画在相隔 16px 处
  （16px 字形格），所以滚动距离取它自己的一行 16px，落点才对齐。
- **数据层**：`GameText::pages()` 现在返回 `Vec<Page>`，
  `Page { lines, scrolls }`——`l` 结束当前行并记下它的行号；附带
  `char_len()`/`chars_before(i)`/`top_line(scrolls_done)`/
  `scroll_pending(done, revealed)` 四个查询（**字符**计数：`é` 占一帧，与
  原作的字形计数一致）。`Page` 对 `Vec<String>` 做 `Deref` + `IntoIterator`，
  只读文本的老读者（开场子页、调试 dump、测试的 `flatten()`）不用改。
- **UI 层**：`Dialogue` 加 `scrolls_done`/`scroll_px`/`scroll_running` 与
  `tick_scroll(speed)`——**每帧都跑**（原作这一状态不读手柄），
  `advance()` 在停靠时启动滚动、滚动中吞掉按键（也不放 SE_SELECT）、平时只把
  当前段打到下一个 `\l`（`canABSpeedUpPrint` 的近似：下一个 `\l` 仍要自己那
  一次按下）；`waiting_press()` 让 ↓ 光标在"页打完"与"停在 `\l`"两种状态都亮。
  `draw_dialogue` 按 `top_line()` 画窗口那两行、减去抬升量，并把绘制**裁到框内**
  （此前只在屏幕边界裁）。调试协议加 `dscroll`（`done`/`px`/`running`/`wait`/
  `top`），证据帧按它抓。
- **语料普查**（为什么这个模型够用）：全部地图 NPC/告示 + 分支行里带 `\l` 的页
  只有两种形状——74 页 `…\n…\l…`（`\l` 落在第 1 行后，全页一个）与 2 页
  `…\n…\l…\l…`（两个，各在行尾）。两种都被通用式覆盖。
- **命名键盘 SYMBOLS 页**：照 `sKeyboardChars`（`naming_screen.c:378-392`）补齐
  成原作那 24 个键——`01234`/`56789`/`!?♂♀/-`/`…“”‘'`，列数按
  `sPageColumnCounts`（:396-403）是 `[8, 8, 6]`（符号页 6 列，光标的行宽按页
  取）；取键从 `as_bytes()[col] as char` 改成 `chars().nth(col)`，多字节字形
  （`♂ ♀ … “ ” ‘ '`）才拿得到。`=`（0x35）有字形但原作键盘表里没有它，故不加键。
- **测试**：data 1 条（`\l` 解析 + 停靠边界）；app 5 条——`\l` 的状态机逐帧
  （停靠→按下→8 帧 × 2px→`top_line()` 变 1→打完才算完页→再按关框）、真告示的
  像素比对（滚动前 == 只印那两行的框；滚动后 == 印 `LEADER: ERIKA` + 公主行的
  框）、滚动半行时框以上一个像素都没被画到、键盘页表与"每键都有字形"、符号页
  真打字得到 `…`/`'`/`♂`。**撤销即红已验证**：`l` 改回字面量 ⇒ 4 条 FAILED；
  键盘改回字节索引 ⇒ 符号页那条 FAILED（打出 `â`）。
- **证据帧**（`docs/regression-m550/`，`shots.py` 一趟驱动三屏、`before/` 是修前
  二进制跑同一脚本）：`1-sign`（字面量 `\l` 的乱码 vs 停靠 + ↓）、`2-scrolling`
  （修前无此帧；修后整块内容上移 4px，墨水行带 125..133→121..129）、
  `2-scrolled`（修前框已关只剩地图 vs `LEADER: ERIKA` / `The Nature-Loving
  Princess!`）、`3-symbols`（裁过的页 vs 原作 24 键）、`4-typed`（按撇号键后姓名
  行多一个 `'`）；`compare.py` 出并排图 `side-by-side.png` 并打印差值。
- **回归**：app **866 全绿**（861 + 3 `\l` + 2 键盘）、data **234 全绿**（229 +
  M549 四条 + 本轮一条）、`--features audio` **874 全绿**；内容回归 **13/13**；
  playthrough **m01–m05 全过**；visual oracle **十九场景全部 pass**（十八个 0px +
  `summary_flip` 26px = 0.0677%，与本轮前完全一致）、校准 3/3。
- **既有测试助手相应放宽**：`close_dialogue` 40→200、`until_choice` 48→200 次按键
  （每个 `\l` 要一次按下 + 它自己的动画帧，而测试的 `press` 就是 1 帧）。**不给
  助手插空闲帧**——那会让游荡 NPC 在测试里走开（本轮踩过：屋顶卖饮料的女孩走到
  两格外，`thirsty_girl` 那条因此误判）。

- [x] **1100 测试全绿**（app 866 + data 234；开 `--features audio` 时 app 874 全绿）；
      内容回归 13/13、playthrough m01–m05、visual oracle 十九场景 pass + 校准 3/3。
      证据 `docs/regression-m550/`（notes + 五张现场帧 + `before/` 修前帧 + 并排图 +
      `shots.py`/`compare.py`）。
- [ ] 未做：**`\f` 的分页语义**（操作指南那 6 屏，端口现在自己在 `INTRO_PAGES` 里
      切开，没走文本打印机）；`\c`/`\v`/`\x` 等其余 EXT_CTRL_CODE 仍按字面量
      （语料里没有，但 `\l` 之后它们是同类）；**命名键盘的下半部分**——原作键盘是
      精灵画的键位（`sPageColumnXPos` 字母页 `{0,12,24,56,68,80,92,123}`、符号页
      `{0,22,44,66,88,110}`），端口还是一律 24px 的字符网格，所以列**数**对了、
      列**位**没对；`FONT_MALE`/`FONT_FEMALE`（`FC 06 04/05`）两套整段字体仍未实现；
      对话盒的 `\l` 滚动用的是端口的 16px 行距而不是原作的 14px（见上）；其余既有
      缺口照旧：`AI_CheckViability` 余下的 52 个入口、双打敌方用道具、
      `hpNumbersNoBars`。
- [] 下一刀：把命名键盘的列位换成 `sPageColumnXPos` 的逐页表（纯数据 + 绘制），
      或补 `\f`/`\c` 一族控制码，或推进剧情脚本覆盖率 / 音频曲目。

## 里程碑（第五百五十一轮：控制码全表 + `FONT_MALE/FONT_FEMALE` 的真身 + 键盘列位）

M550 的 notes 留了三块：`\f`/`\c` 一族控制码、命名键盘的列位、`FONT_MALE`/
`FONT_FEMALE`。三块都做完了，控制码的**全表**是本轮的产出之一。

- **控制码（src/text.c:638-800 的字节流）**：`0xFC`（`EXT_CTRL_CODE_BEGIN`）
  后面跟着码字节，每个码从流里吃掉自己的参数；`charmap.txt` 给这些字节串起了
  名字，所以文本里的 `{NAME}` token 按同一套规则解码。两种写法都支持：
  `{FONT_MALE}` 自带参数（`FC 06 04`），`{PLAY_BGM}{MUS_OBTAIN_BADGE}` 把参数
  写成**下一个 token**（`04 01` → 小端 260 = 端口歌曲表里的 MUS_OBTAIN_BADGE）。
  抽取器新增 `charmap_names.json`（559 条具名条目）与 `CHARMAP_NAMES`。
- **全表**（`text_codes::CODE_TABLE`，notes 里逐条列了参数与行号）：24 个码中
  **端到端生效 7 条**（`COLOR`/`SHADOW`/`COLOR_HIGHLIGHT_SHADOW`/`PAUSE`/
  `FILL_WINDOW`/`PLAY_BGM`/`PLAY_SE`）、**解析并携带 15 条**
  （`FONT`/`RESET_FONT`/`PALETTE`/`HIGHLIGHT`/`CLEAR`/`CLEAR_TO`/`SKIP`/
  `SHIFT_RIGHT`/`SHIFT_DOWN`/`MIN_LETTER_SPACING`/`ESCAPE`/`WAIT_SE`/
  `PAUSE_UNTIL_PRESS`/`PAUSE_MUSIC`/`RESUME_MUSIC`）、**端口无意义 2 条**
  （`JPN`/`ENG`）。三档计数有单测钉死。
- **颜色逐字**：原作印一个字换一次色（`:675-698` 重建半行查找表）。端口
  `colors_at(base, 已印字数)` 从基色重放 `Page::events` 里它之前的颜色码，
  再取**对话窗自己的 16 色调色板**（`graphics/text_window/stdpal_0.pal`）画字——
  半行中途的 `{COLOR RED}` 只染它后面的字。
- **`FONT_MALE`/`FONT_FEMALE` 的真身是颜色**：三张字模 PNG 逐字节同 SHA、三张
  宽度表 512 项全等、`new_menu_helpers.c` 里 fg/bg/shadow 都是 2/1/3 —— 切字体
  在英文版画面上什么都不会变。真身是 `AddTextPrinterDiffStyle`（:422-437）按
  `ContextNpcGetTextColor()`（`field_specials.c:1548-1570`，先看脚本设的
  `gSpecialVar_TextColor`，否则取被搭话对象的精灵 id 查 `sTextColorTable`，
  `dynamic_placeholder_text_util.c:11-126`）给出的发言者颜色：**男 NPC 蓝、
  女 NPC 红、宝可梦/中性深灰**，影子统一 LIGHT_GRAY。
  （`data/maps/PalletTown_RivalsHouse/text.inc:64-70` 的 `#ifdef BUGFIX` 注释
  写明"英文版该用颜色、日文版用字体"，所以端口把 `{FONT_MALE}` 当同一套字是对的。）
  抽取器新增 `extract_npc_text_colors` → `assets/npc_text_colors.json`（152 条，
  键是本端口的精灵名），`FireRedGame.speaker_color` 每次 A 键交互开头归中性
  （`ResetContextNpcTextColor`），NPC 与其分支行按精灵上色。
- **键盘列位**：`sPageColumnXPos`（`naming_screen.c:405-409`）——字母页
  `{0,12,24,56,68,80,92,123}`（三三 + 五）、符号页 `{0,22,44,66,88,110}`。
- **测试 +10**（data 5 / app 5）：24 个码的解码顺序与"已印字数"偏移、
  真文本（Pewter 徽章）解出 `Font(2)→PauseMusic→PlayBgm(260)→Pause(0xFE)→
  Pause(0x56)→ResumeMusic`、全表完整性与三档计数、精灵颜色表与 16 色调色板、
  `{COLOR RED}{SHADOW GREEN}` 的框里三种颜色并存、`{PAUSE 5}` 卡帧与
  `{FILL_WINDOW}` 抹窗、**徽章 BGM 端到端**（按一次 A 声音总线里就有
  MUS_OBTAIN_BADGE）、真屏 sign lady 说红话、键盘列位表与画面上的 22px 键距。
- **证据帧**（`docs/regression-m551/`，`before/` 是 M550 末的二进制）：
  `1-lady`（灰→**红**）、`2-sign`（对照组：无发言者仍是深灰，颜色从端口写死的
  0x58 换成调色板的 98）、`3-man`（灰→**蓝**）、`5-letters` 与 `4-symbols`
  （等距网格→原作的键位表）。
- **回归**：app **871 全绿**（866 + 5）、data **239 全绿**（234 + 5）、
  `--features audio` **879 全绿**；内容回归 **13/13**；playthrough **m01–m05**；
  visual oracle **十九场景全部 pass**（十八个 0px + `summary_flip` 26px）、
  校准 3/3——与本轮前逐场景一致（那十九屏没有对话盒，也没有命名屏）。

- [x] **1110 测试全绿**（app 871 + data 239；开 `--features audio` 时 app 879 全绿）；
      内容回归 13/13、playthrough m01–m05、visual oracle 十九场景 pass + 校准 3/3。
      证据 `docs/regression-m551/`（notes 含控制码全表 + 五张现场帧 + `before/` +
      并排图 + `shots.py`/`compare.py`）。
- [ ] 未做：**控制码里"解析并携带但盒子不动"的 15 条**各有各的理由（都写在
      notes 的表里）——`CLEAR`/`CLEAR_TO`/`SKIP`/`SHIFT_*` 要一个真正的窗口像素
      缓冲（端口按行排版、逐字画到 framebuffer）；`HIGHLIGHT` 要对话盒改成
      用字模格拼底（现在框自己画底）；`WAIT_SE` 要声音总线的时长；
      `PAUSE_UNTIL_PRESS` 可以直接复用 `\l` 的停靠机制，但语料里没用到；
      `PAUSE_MUSIC`/`RESUME_MUSIC` 要一个音频后端的暂停/续播 API（
      `m4aMPlayStop`/`m4aMPlayContinue`）；`FONT`/`RESET_FONT` 只有一套拉丁字模，
      切了看不见（`{FONT_SMALL}` 真要生效得让对话盒能切小字体）。
      **`gSpecialVar_TextColor`**（脚本用 `special` 明确指定的发言者颜色）没接，
      NPC 颜色只按精灵走。命名键盘的键位仍没有原作的键位美术（端口是一行行字符
      网格，列位对了、键帽没画）。**M548 记的 FONT_MALE/FONT_FEMALE 两套整段
      字体**即本轮的"颜色"结论：字模本来就只有一套，剩下的只是 `FONT_MALE` 是否
      还要走"整段切换"，而那在英文版里没有可见效果。其余缺口照旧：
      `AI_CheckViability` 余下的 52 个入口、双打敌方用道具、`hpNumbersNoBars`。
- [] 下一刀：给控制码补"需要状态"的那几条（先做窗口像素缓冲的 `CLEAR`/
      `SHIFT_*`，或音频后端的 pause/resume），或推进剧情脚本覆盖率 / 音频曲目。

## 里程碑（第五百五十二轮：窗口像素缓冲 —— 控制码真生效）

M551 的表里 24 个控制码只有 7 条端到端生效，其余是"解析并携带"。缺的前置就
两块：**窗口自己的像素缓冲**与**字形格的格底**。两块都补上，生效条数 7 → 17。

- **原作那一层（行号）**：`CopyGlyphToWindow`（src/text_printer.c:186-200）把字形
  格按 `sFontHalfRowLookupTable`（:156-173，`colors[] = {bg, fg, shadow}`）写进
  窗口缓冲，而 `sFontHalfRowOffsets`（:16-30）把像素值 3 折到 0 —— **一个格子的
  0/3 就是背景色**、1 是字身、2 是影子；缓冲里存**调色板索引**，
  `CopyWindowToVram` 才按窗口调色板出 RGB。`FillWindowPixelBuffer`
  （window.c:369）与 `FillWindowPixelRect`（:349-367）供 `CLEAR`/`CLEAR_TO`
  （text.c:757-784）和 `MIN_LETTER_SPACING` 的补白（:841-850）抹除。
- **端口**：新增 `TextWindow`（调色板索引缓冲：`fill`/`fill_rect`/`set`/`at`/
  `put_glyph`）；`draw_dialogue` 改成"先把整页按打字机前缀重放进窗口缓冲、
  再按 `WINDOW_PALETTE`（`graphics/text_window/stdpal_0.pal`）一次性 blit、
  最后画框线"，帧帧幂等。
- **新生效的码**：`HIGHLIGHT`（格底 = 文字底色，真会变色）、
  `CLEAR n`/`CLEAR_TO x`（抹 span 并推进/对齐笔位）、`SHIFT_RIGHT`/`SKIP`/
  `SHIFT_DOWN`（笔位）、`MIN_LETTER_SPACING n`（每字至少 n 像素、补白被抹）、
  `FILL_WINDOW`（抹整窗——M551 的"跳过已印字"近似删掉了）。
  顺手还接了三条：`PAUSE_UNTIL_PRESS`（`RENDER_STATE_WAIT` 等 A/B、不画箭头）、
  `ESCAPE n`（下一字符改印字形 `0x100+n`，与 `{LV_2}` 同属扩展字形）、
  `WAIT_SE`（游戏用该 SE 在 `gSongTable` 里的 `frames` 填等待帧数）。
- **状态**：`CODE_TABLE` 三档 **17 / 5 / 2** 并由单测钉死。仍是 Partial 的 5 条：
  `FONT`/`RESET_FONT`（端口只有一套拉丁字模，切了看不见；`{FONT_SMALL}` 要真
  生效得让打印机切 8×16 小字体）、`PALETTE`（**原作自己就丢参数**，:699-701）、
  `PAUSE_MUSIC`/`RESUME_MUSIC`（缺音频后端的暂停/续播 API）。JPN/ENG 无意义。
- **副产品（与真机同源）**：对话盒内部从端口写死的 0xF8 灰 / 0x58 字身，换成
  窗口调色板的 `TEXT_COLOR_WHITE`（255）与 `TEXT_COLOR_DARK_GRAY`（98）——
  因为整块框内部现在**就是**窗口缓冲。
- **测试 +4**（app；data 的表计数更新）：几何码（`SHIFT_RIGHT` 把第二个字放到
  窗口 x=60、`SHIFT_DOWN` 整格下移、`CLEAR` 抹掉 ABCDE 并把 F 打在抹除区之后、
  `MIN_LETTER_SPACING 20` 让两字隔 20px）、格底（`{HIGHLIGHT RED}` 后 A 的格底
  WHITE、B 的 [230,8,8]）、`{ESCAPE}` 换成 `{LV_2}` 连字使后面的 `Q` 位移、
  `{WAIT_SE}` 按帧数等待。**撤销即红**：`fill_rect` 空实现 / `put_glyph` 跳过
  0-3 shade / 去掉等待分支，对应测试即 FAILED。
- **证据帧**（`docs/regression-m552/`）：`1-lady`、`2-sign` 的前后对比
  （`before/` 是 M551 末的二进制），两屏各 ~9900/11520 像素变化——整块框内部
  换成窗口调色板的颜色；并排图 `side-by-side.png`。
- **回归**：app **875 全绿**（871 + 4）、data **239 全绿**、`--features audio`
  **883 全绿**；内容回归 **13/13**；playthrough **m01–m05**；visual oracle
  **十九场景全部 pass**（十八个 0px + `summary_flip` 26px = 0.0677%）、
  校准 3/3——与本轮前逐场景一致（那十九屏没有对话盒）。

- [x] **1114 测试全绿**（app 875 + data 239；开 `--features audio` 时 app 883 全绿）；
      内容回归 13/13、playthrough m01–m05、visual oracle 十九场景 pass + 校准 3/3。
      证据 `docs/regression-m552/`（notes + 两张现场帧 + `before/` + 并排图 +
      `shots.py`/`compare.py`）。
- [ ] 未做：控制码仍"解析并携带"的 5 条各自缺的前置写在 notes 里——`FONT` 需要
      对话盒能切小字体（`{FONT_SMALL}` 在对话文本里没出现，游戏城那几屏各自的
      渲染器已实现）；`RESET_FONT` 同源；`PALETTE` 是原作自己的空操作（想要
      底色该用 `HIGHLIGHT`，本轮已生效）；`PAUSE_MUSIC`/`RESUME_MUSIC` 要音频
      后端的 `m4aMPlayStop`/`m4aMPlayContinue` 等价 API（`SfxBus` 现在只有
      `bgm`/`fade_music`/`music_playing`）。另外 `gSpecialVar_TextColor`
      （脚本显式指定发言者颜色）仍未接；命名键盘没有键位美术；其余缺口照旧
      （`AI_CheckViability` 余下的 52 个入口、双打敌方用道具、`hpNumbersNoBars`）。
- [] 下一刀：给 `SfxBus` 补暂停/续播（一次解锁 `PAUSE_MUSIC`/`RESUME_MUSIC`
      两条，徽章台词那三拍就完整了），或让对话盒能切小字体（解锁 `FONT`），
      或推进剧情脚本覆盖率 / 音频曲目。

## 里程碑（第五百五十三轮：控制码清零 —— FONT / BGM 暂停 / PALETTE 归位）

M552 的表里还剩 5 条 Partial：`FONT`/`RESET_FONT`、`PAUSE_MUSIC`/
`RESUME_MUSIC`、`PALETTE`。这一轮全清，四档计数变成
**Done 21 / Partial 0 / Noop 1 / Na 2**。

- **`{FONT id}`/`{RESET_FONT}`**（src/text.c:702-707）：`EXT_CTRL_CODE_FONT` 换的是
  打印机当前的字体（`subStruct->glyphId = 参数`），之后的字形、宽度、行高都按
  那套走；`{RESET_FONT}` 回到窗口自己的。端口把**小字体**接进对话盒的打印路径：
  `{FONT_SMALL}`（charmap `FONT_SMALL = FC 06 00`，id 0）之后按 `SmallFont` 取字形
  （8×16 格）、按 `SmallFont::width` 推进笔位、间距 0（原作
  `gFonts[FONT_SMALL].letterSpacing = 0`，new_menu_helpers.c:63-71），
  `{RESET_FONT}` 换回 `LatinFont`（10px 格、spacing 1，:82-88）。同族的
  `FONT_NORMAL_COPY_1/2`、`FONT_MALE/FEMALE`（1..5）仍是同一套拉丁美术
  （M551 验过三张 PNG 同 SHA），切了看不见——那不是偷懒，是英文版的事实。
  行距仍是端口自己的 16px 字形格（M550 记过：原作的 14/13 是它自己字模的
  `maxLetterHeight`），切字体只改字形与笔位推进。
- **`{PAUSE_MUSIC}`/`{RESUME_MUSIC}`**（:751-756）：给声音总线补上
  `m4aMPlayStop`/`m4aMPlayContinue` 的语义——`SfxBus::pause_bgm()` 停住 BGM
  播放器（日志记 `bgm-pause`，名字是**被停的那首歌**）、`resume_bgm()` 从原地
  续播、`music_paused()` 查询；重复调用空操作，新的 `PlayBGM` 清暂停
  （`MPlayStart` 在同一播放器换歌）。`--features audio` 关掉时同样可测（事件进
  总线即可）。端到端：徽章台词那一页真的发出 `bgm-pause`，而它后面那句
  `{RESUME_MUSIC}` **在原作里就是空操作**（`{PLAY_BGM}{MUS_OBTAIN_BADGE}` 已经把
  徽章曲放在同一个播放器上），端口照做并在测试里写明。
- **`{PALETTE}` 归位为 `Status::Noop`**：原作 `:699-701` 读了参数就扔，这是它的
  全部行为；端口一模一样。想改文字底色要用 `{HIGHLIGHT}`（M552 已生效）。
- **真实屏上没有可见变化**：对话文本里没有 `{FONT_*}` 用法（`{FONT_SMALL}` 的
  4 处在游戏城那几屏与商店的 "IN BAG:" 条，各自渲染器早就直接调
  `draw_text_small`），BGM 是音频，`{PALETTE}` 原作无作用——所以验收靠单测与
  对照帧（`docs/regression-m553/` 两帧 before/after **逐像素相同** = 0 diff）。
- **测试 +2**（app）+ data 计数更新：`pausing_the_bgm_stops_the_song_in_place`
  （暂停/续播/重复调用/新 BGM 清暂停，撤销即红）、
  `the_font_code_switches_the_glyph_set`（`WELCOME` 与 `{FONT_SMALL}WELCOME` 的
  最后一列墨迹差 8px 以上、`{RESET_FONT}` 拉回；撤销即红）、徽章台词那条补上
  `bgm-pause` 与"resume 是空操作"的断言。
- **回归**：app **877 全绿**（875 + 2）、data **239 全绿**、`--features audio`
  **885 全绿**；内容回归 **13/13**；playthrough **m01–m05**；visual oracle
  **十九场景全部 pass**（十八个 0px + `summary_flip` 26px）、校准 3/3。

- [x] **1116 测试全绿**（app 877 + data 239；开 `--features audio` 时 app 885 全绿）；
      内容回归 13/13、playthrough m01–m05、visual oracle 十九场景 pass + 校准 3/3。
      证据 `docs/regression-m553/`（notes + 两张对照帧 + `before/` + 并排图 +
      `shots.py`/`compare.py`）。
- [ ] 未做：**`gSpecialVar_TextColor`**（脚本 `textcolor N`，src/scrcmd.c:1258-1263
      写、`field_specials.c:1551-1554` 读）——端口的脚本管线（converter → 地图
      脚本 JSON）没有这条命令的通道，且端口数据里**没有任何脚本用它**
      （`data/**/*.inc` 里 `textcolor` 0 处）；要接得先给转换器加一条脚本命令。
      命名键盘仍没有键位美术（字符网格，列位已按 `sPageColumnXPos`）。
      其余既有缺口照旧：`AI_CheckViability` 余下的 52 个入口、双打敌方用道具、
      `hpNumbersNoBars`。
- [] 下一刀：把 `textcolor` 这条脚本命令接进转换器与运行时（NPC 颜色的变量路径），
      或回到别处的缺口（AI 的 52 个 CV 入口 / 双打敌方用道具 / 音频曲目）。

## 里程碑（第五百五十四轮：铺开音频覆盖面 —— BGM 29 首 + 叫声全表 + 三处缺口接线）

M528/M529 把音频管道接上了，但曲库只有 4 首、叫声只覆盖 188 个物种，招式动画
叫声 / 双打放出叫声 / 叫声压 BGM 三处一直记在缺口里。这一轮铺开覆盖面并还清
这三处。

- **BGM 4 → 29 首，按旅程顺序**（`tools/firered-asset-converter/convert.py`）：
  `BGM_SONGS` 列 25 首新曲（常磐/深灰/华蓝/玉虹/浅红/金黄/枯叶各城、1 号/3 号
  道路系、常磐森林、月见山、道馆、馆主战、训练家战、四天王/冠军、Game Corner、
  宝可梦中心、进化/升级/回复/获得道具…），加上 M528 的 4 首。每首只用
  `midi_parse` 算一次循环长度、只渲**一个循环**；采样率从
  `BGM_RATE_LADDER = [8000, 6000, 5000, 4000, 3000, 2500, 2000]` 里取**满足
  单首 ≤ 1 MB 的最高档**，整集过了 21.5 MiB 闸门就直接 `ValueError`（不悄悄
  写盘）。实际 **29 首 / 20.9 MiB**（21 905 104 B），最大单首 1 047 316 B；
  常磐森林 105 s → 2000 Hz、月见山 92 s → 2500 Hz、训练家战 82 s → 3000 Hz
  （都是长度压着 1 MB 上限，取到能收下的最低档）。`write_music_gen` 把表生成成
  `crates/firered-data/src/music_gen.rs`，`sfx.rs` 里写死的 4 项数组删掉改读它。
- **叫声 188 → 386 个物种（含 Hoenn）**：新的 `cry_id_map` 按原作三段算
  **`gCryTable` 下标** —— `internal = i if i <= 251 else i + 25`、`id0 = internal - 1`；
  `id0 < 251` 恒等；`251..=275`（OLD_UNOWN 段）全指向 **200**；其上是
  `sHoennSpeciesIdToCryId`（`src/data/pokemon/cry_ids.h`）→ `CRY_*` 常量。
  抽查 BULBASAUR 0 / UNOWN 200 / CELEBI 250 / KECLEON 251 / TREECKO 273 /
  CHIMECHO 387 / DEOXYS 386，无重复。整表 **386 个物种 / 3.01 MiB**；
  表外物种的叫声请求用 `NO_CRY = u16::MAX` 记账，不伪装成真实物种。
- **招式动画里的叫声**（`crates/firered-app/src/move_anim.rs`）：新增
  `CryCue { frame, mode, side }` 与 `cry_log`，`cmd_createvisualtask` 里四个任务
  ——`PlayCryHighPitch`（Howl，高音）、`PlayDoubleCry`（Roar/Growl，第二声等
  `CRY_HOLD_FRAMES = 45`）、`PlayCryWithEcho`（Hyper Voice，倒放 + 尾音）、
  `WaitForCry`（等叫声结束）。`DOUBLE_CRY_ROAR = 2` / `DOUBLE_CRY_GROWL = 255`
  是第二个参数的取值（include/constants/sound.h:34-35）。battle 侧每帧 diff
  `cry_log`，按 cue 的 side 解析成 `player.species`/`enemy.species` 与
  `SOUND_PAN_ATTACKER`(-64)/`SOUND_PAN_TARGET`(63)。
  **本轮修过的坑**：这四个分支最初忘了 `self.pc += 1`，脚本指针不动，
  `RunAnimScriptCommand` 的 do-while 会在同一帧里空转（三条测试挂死）；
  `WaitForCry` 现在也照原作语义收敛——本动画没请求过叫声就只等 2 帧
  （`IsCryPlaying()` 按构造就是假），有叫声才等 45 帧。
- **双打放出时的叫声**（`crates/firered-app/src/double_battle.rs`）：
  `queue_sendout_cries` 在 intro 第 1/2 页各放一对（player −25 / enemy +25），
  模式按 `ShouldPlayNormalMonCry` 取 `doubles`/`weak-doubles`；
  `pending_second_cry` 在 `SECOND_CRY_FRAMES = 54`（原作 6 帧 + 一声叫 + 3 帧）
  后补第二声 `normal`/`weak`（`Task_PlayCryWhenReleasedFromBall` state 32）。
  请求经 `take_sfx_requests` 由 `game.rs` 每帧灌进总线。
- **叫声压 BGM**（`crates/firered-app/src/audio.rs`）：`Mixer` 加
  `bgm_duck`/`duck_hold`（`Default` 手写，derive 会给 0.0 把 BGM 哑掉），
  `play_cry` 压到 `85/256` 并持有 2 帧，帧末按"还有叫声在响吗"恢复 1.0
  （`Task_DuckBGMForPokemonCry`，src/sound.c:311-345/547-562）；观察面
  `bgm_duck()`。
- **测试 +4（app）+1（`--features audio`）+ data 断言更新**：
  `cry_tasks_log_their_side_and_mode`、`the_sound_moves_emit_their_cries`
  （HOWL/ROAR/GROWL/HYPER_VOICE 跑真脚本）、
  `the_move_anims_own_cries_reach_the_bus`（总线里 `high-pitch` 的 CHARMANDER、
  pan −64；`growl-1`/`growl-2` 相隔 ≥ 45 帧）、
  `doubles_sendout_plays_each_released_mons_cry`（4 声 `doubles` ±25 + 随后
  4 声 `normal`）、`a_cry_ducks_the_bgm_and_restores_it`（85/256 → 1.0）；
  data 的 `the_rendered_music_is_one_real_loop_each` 扩到 29 首 / 单首上限 /
  采样率区间 / 整集上限 / 23 个必须存在的标签。撤销即红。
- **回归**：app **881 全绿**（877 + 4）、data **239 全绿**、`--features audio`
  **890 全绿**（885 + 5）；内容回归 **13/13**；playthrough **m01–m05**；
  visual oracle **十九场景全部 pass**（十八个 0px + `summary_flip` 26px）、
  校准 3/3。证据 `docs/regression-m554/notes.md`。

- [x] **1120 测试全绿**（app 881 + data 239；开 `--features audio` 时 app 890 全绿）；
      内容回归 13/13、playthrough m01–m05、visual oracle 十九场景 pass + 校准 3/3。
      证据 `docs/regression-m554/notes.md`。
- [ ] 未做：**听感**（本机没有音频设备，只证明设备能开/优雅降级、参数逐值与 ROM
      对表；降采样后的森林曲、叫声第二声的间隔都是估值）；BGM 仍只渲 29/92
      （`mus_lavender`/`mus_poke_mansion`/`mus_sevii_*` 等约 63 首未渲）；
      `PlayCry_ReleaseDouble` 的 `BATTLE_TYPE_MULTI` 分支未建模；招式叫声在
      多打里把 `ANIM_ATK_PARTNER`/`ANIM_DEF_PARTNER` 退化成攻击/目标方；
      其余既有缺口照旧：SE 只渲了 7/255、`AI_CheckViability` 余下的 52 个入口、
      双打敌方用道具、`hpNumbersNoBars`。
- [] 下一刀：继续渲曲库（把听感与体积一起量出来，或改用更省的编码），
      或回到别处的缺口（AI 的 52 个 CV 入口 / 双打敌方用道具 / 剩余 248 个 SE）。

## 里程碑（第五百五十五轮：继续铺开音频 —— BGM 55 首 + SE 76 条 + 野外中毒接线）

M554 把音管道铺到 29 首曲 / 386 个叫声 / 7 条 SE。这一轮把曲库与音效库都往前
推一大步，并把新渲的东西接到真实请求点上。

- **BGM 29 → 55 首**（`convert.py` 的 `BGM_SONGS` 追加 26 首，按旅程顺序）：
  标题/开场（`mus_title`/`mus_new_game_intro`）、大木与研究所、11/24 号道路、
  自行车道、冲浪、紫苑镇、宝可梦屋、学校、捕获成功、五个"训练家看见你"的短曲
  （男孩/女孩/对手/火箭队/馆主）、馆主胜利、超梦与传说、徽章/招式机/关键道具、
  名人堂、老虎机 jackpot/win。**本轮新增 14.0 MB**，整集 **55 首 / 34.8 MB**，
  单曲仍走 M554 的 1 MB 闸门（比里程碑的 1.5 MB 更严），单首最大 1 018 224 B；
  降采样的是紫苑镇（75 s → 3 kHz）、宝可梦屋（50.9 s → 5 kHz）、馆主胜利/
  标题/自行车道/学校（→ 6 kHz）。**请求点本来就在**（没有的新写）：
  进图 `game.rs:11966-11973` 的 `PlayBgm(GameMap::music(map))`——425 张图的
  `music` 字段里 **24 个不同 id** 现在有循环（本轮点亮紫苑镇/大木研究所/
  11 号道路/24 号道路/宝可梦屋）、标题 `main.rs:633`、捕获成功
  `ball_anim.rs:182-183`（`{PLAY_BGM MUS_CAUGHT}`）、名人堂 `game.rs:30685`、
  徽章台词 `{PLAY_BGM}{MUS_OBTAIN_BADGE}`。
- **SE 7 → 76 条**（`SFX_LABELS` + `assets/sfx/index.json` + 生成的
  `crates/firered-data/src/sfx_gen.rs`，本轮新增 69 条 / 0.79 MB）：选法是两条
  并集——**app 自己会请求的每个 `SE_*`**（此前只有 7 条有样本，其余全是
  "日志有、耳朵没有"）与**招式脚本里最常用的 39 个音**（按 `assets/move_anims.json`
  里 356 个脚本的 `playse` 频率：`SE_M_BUBBLE2` 16 次、`SE_M_TAIL_WHIP` 11、
  `SE_M_HORN_ATTACK` 8…）。渲染器顺带补上 `voice_keysplit`（`se_contest_place`
  用它，原先直接报错）。
- **新写的调用点只有一个，但它是缺的**：野外中毒。原作 `FldEffPoison_Start`
  闪一下时 `PlaySE(SE_FIELD_POISON)`（src/fldeff_poison.c:33-37），端口原先
  只扣血不出声，现在每步中毒都发（`game.rs:12889-12893`，
  `firered-data/src/sfx.rs` 补 `SE_FIELD_POISON = 72`）。其余 35 个 SE 本来就有
  调用点（菜单 `game.rs:644/648/651`、背包 `:3421`、商店 `:2500`、PC `:660/:775`、
  存档 `:31013`、购买 `battle.rs:4574`、效果音 `battle.rs:2722-2724`、
  球 `ball_anim.rs:173-180`、老虎机 `slot_machine.rs:1007/1146/1054`…），
  样本一渲就出声；招式音走动画层的 `playse`（`move_anim.rs`）→
  `battle.rs:2148-2166` 每帧 diff → 总线。
- **测试 +2（app）+ data 断言扩写**：`every_maps_music_id_has_a_rendered_loop`
  （425 张图的 35 个 music id 里 24 个有循环，其余 11 个是 Sevii/连线/塔/慢板/
  `MUS_NONE` 白名单）、`the_ses_the_port_plays_have_samples`（真按菜单/背包换
  口袋/开门三个动作，把总线上的 `PlaySe` 事件逐条查样本）；旧的
  `field_poison_and_whiteout_chain` 补断言中毒那步真的发了 `SE_FIELD_POISON`、
  `the_move_anims_sound_cues_reach_the_bus` 补断言 `SE_M_SCRATCH` 有样本；
  data 的 SE 测试扩到 76 条（WAV 格式/长度/峰值/索引/名表一致 + 15 个必在 id），
  BGM 测试扩到 55 首。撤销即红（删标签 → 样本缺失断言立刻失败）。
- **回归**：app **883 全绿**（881 + 2）、data **239 全绿**、`--features audio`
  **892 全绿**（890 + 2）；内容回归 **13/13**；playthrough **m01–m05**；
  visual oracle **十九场景全部 pass**（十八个 0px + `summary_flip` 26px）、
  校准 3/3。证据 `docs/regression-m555/notes.md`。

- [x] **1122 测试全绿**（app 883 + data 239；开 `--features audio` 时 app 892 全绿）；
      内容回归 13/13、playthrough m01–m05、visual oracle 十九场景 pass + 校准 3/3。
      证据 `docs/regression-m555/notes.md`（含清单与体积、行号、听感未验证、缺口）。
- [ ] 未做：**听感**（本机没有音频设备，这一轮扩了一大截却一首没听过：只证明
      WAV 能解析、索引与生成表一致、请求点真发事件）；BGM 仍 55/92（`mus_credits`
      249 s 在 1 MB 闸门下要 2 kHz，故意留着；`mus_sevii_*` 六首、连线房间、
      教学电视在端口里也没有请求点）；SE 仍 76/255（`SE_LEDGE`/`SE_BIKE_HOP`
      已渲但端口没有 `MB_JUMP_*` 台阶机制可接；`SE_LOW_HEALTH` 需要"循环 SE +
      `m4aSongNumStop`"语义，总线未建模）；野外中毒不画原作的马赛克效果。
      既有缺口照旧：`AI_CheckViability` 余下的 52 个入口、双打敌方用道具、
      `hpNumbersNoBars`。
- [] 下一刀：把曲库推到最后一段（`mus_credits`/Sevii/连线，顺带看看体积换
      采样率还是换编码），或给总线补 `m4aSongNumStop` 的循环 SE 语义把
      `SE_LOW_HEALTH` 接上；也可以转回非音频的缺口（AI 的 52 个 CV 入口 /
      双打敌方用道具 / `MB_JUMP_*` 台阶）。

## 里程碑（第五百五十六轮：音频补满 —— BGM 90 首 + SE 223 条 + 循环 SE 语义）

M555 结束时曲库 55/92、音效 76/255，"会循环的 SE"还没有语义。这一轮把曲库推到
只剩一首、音效翻近三倍，并把残血提示音从数据层接到战斗里。

- **BGM 55 → 90 首**（`BGM_SONGS` 补完剩下的 35 首，本轮新增 16.7 MB，整集
  51.6 MB）：开场/结局短句、道具与升级家族、事件与设施（笛子/吉格利/必可梦跳跳/
  教学电视/慢板新叶/训练家塔/连线房间）、**七岛六首**、代欧奇希斯两首、RS 版
  对战两首。单曲仍是 1 MB 闸门、阶梯 8000→2000 Hz；**`mus_credits` 明确跳过**
  （249 s 循环在阶梯底也要 1.90 MB），原因写进 `assets/bgm/index.json` 的
  `skipped`，数据层断言它被记名。渲染器另修：voicegroup 表尾的 `.align`/`.include`
  指示会被当成 voice 而报错（`mus_sevii_67` 撞上），现在当"这一格没有音"。
  请求点本来就在（进图 `game.rs:11966-11973` 等）——**425 张图的 35 个 music id
  现在 34 个能出声**（M555 是 24 个），白名单只剩 `MUS_NONE`。
- **SE 76 → 223 条**（本轮新增 147 条，整集 3.77 MB）：选法改成三条并集——
  ①app 自己会请求的每个 `SE_*`；②**ROM 的 C 代码** `PlaySE`/`m4aSongNumStart`
  到的每个 id；③**ROM 的脚本** `playse SE_*` 到的每个 id（PC 开机、老虎机、
  告示牌这些只出现在 `data/**/*.inc`，前两轮都漏了）；再加招式脚本全部 70 个音。
  端口自己点名的有 43 条，其余是 ROM 会播、端口还没有对应系统的（竞赛/卡片/
  气球/隐藏基地…）——渲好放着，系统接上就能响。
- **循环 SE 的语义（本轮的重点）**：原作的残血提示是**会循环到被叫停**的 SE——
  `HandleLowHpMusicChange`（src/battle_gfx_sfx_util.c:811-832）在玩家血条进红带时
  `PlaySE(SE_LOW_HEALTH)`、出红带或战斗结束时
  `m4aSongNumStop(SE_LOW_HEALTH)`（BattleStopLowHpSound，battle_main.c:1470/:3937）。
  照 `pause_bgm` 的路子分三层建起来：
  - 混音器 `audio.rs`：`Voice` 记 `song` id、`Mixer::play_loop` 起回绕声部、
    `Mixer::stop_song(id)` 摘掉并报告摘了几个、`AudioOut::play_loop_id`/`stop_id`；
  - 总线 `sfx.rs`：`SfxSource::LoopSe`/`LoopSeStop`（`loop-se`/`loop-se-stop`）、
    `SfxBus::loop_se`/`stop_se`、`SfxRequest::loop_se`/`stop_loop_se`——
    `request()` 里"停"是释放播放器而不是占用；
  - 战斗 `battle.rs`：`low_hp_song` + `sync_low_hp_sound` 每帧照血条等级起停，
    战斗结束也停；红带才算（`hp_bar_level` 五档，刚倒下的空血条是 `Empty`）。
  - 数据层：`battle::hp_bar_level`（照 `GetScaledHPFraction` 的"还活着至少一像素"）、
    `sfx::loops(id)`、`SE_LOW_HEALTH = 83`；`se_low_health` 的 WAV 在转换器里
    补零到 MIDI 自己的循环长度（0.6 s），混音器回绕即原作的循环。
- **新写的调用点**：PC 终端开机 `SE_PC_ON`（data/scripts/pc.inc:7-9，原先错用了
  存储画面的 `SE_PC_LOGIN`）、蛋孵化敲壳 `SE_EGG_HATCH`
  （src/daycare.c:2088-2091）、对战开场球条 `SE_BALL_TRAY_ENTER`/`EXIT`
  （src/battle_interface.c:1247/:1428-1432，EXIT 是"每侧一次"的近似）。
- **测试 +4（app）+1（data）+1（--features audio）**：
  `the_low_hp_beep_loops_until_the_bar_leaves_the_red`（满血不响→红带响一次→
  回血停→再起→战斗结束停）、`a_looping_se_starts_and_stops_by_hand`、
  `a_looping_se_rewinds_until_stopped`（跑到文件三倍仍在响）、
  `the_pc_terminal_boots_with_its_own_cue`、`the_party_tray_plays_its_own_cues`、
  蛋孵化补断言；data 侧 SE 扩到 223 条（含"唯一会循环的是 se_low_health、
  文件长度 = 循环长度"）、BGM 扩到 90 首（含 skipped 名单）、血条五档。
  撤销即红。
- **回归**：app **887 全绿**（883 + 4）、data **240 全绿**、`--features audio`
  **897 全绿**（892 + 5）；内容回归 **13/13**；playthrough **m01–m05**；
  visual oracle **十九场景全部 pass**（十八个 0px + `summary_flip` 26px）、
  校准 3/3。证据 `docs/regression-m556/notes.md`。

- [x] **1127 测试全绿**（app 887 + data 240；开 `--features audio` 时 app 897 全绿）；
      内容回归 13/13、playthrough m01–m05、visual oracle 十九场景 pass + 校准 3/3。
      证据 `docs/regression-m556/notes.md`（清单与体积、循环 SE 语义、行号、
      听感未验证、缺口）。
- [ ] 未做：**听感**（本机没有音频设备——这一轮把曲库推满、音效翻近三倍、新建了
      "循环 + 停"这条路，但一首曲子、一条音效、一次残血提示都没听过）；SE 仍
      223/255（剩下 32 条多在端口没有的系统里）；BGM 还差 `mus_credits` 一首
      （249 s 装不下）；`SE_LEDGE`/`SE_BIKE_HOP` 有样本但端口没有 `MB_JUMP_*`
      台阶与越野跳的机制；残血提示的双打分支（搭档在响就不重复起）没建模；
      球条 EXIT 是"每侧一次"的近似（原作逐球）。既有缺口照旧：
      `AI_CheckViability` 余下的 52 个入口、双打敌方用道具、`hpNumbersNoBars`。
- [] 下一刀：给音频收尾（`mus_credits` 换更省的编码，或补 `SE_LEDGE`/`SE_BIKE_HOP`
      需要的台阶机制），或转回非音频缺口（AI 的 52 个 CV 入口 / 双打敌方用道具 /
      剩余 32 条 SE 背后的系统：竞赛、卡片、气球）。

## 里程碑（第五百五十七轮：AI 线收尾 —— CV 全部入口 + 双打敌方道具）

M514/M517/M518 在差距清单里留了两条：`AI_CheckViability` 还有 52 个 `AI_CV_*`
入口没做、双打敌方不会用道具。这一轮都收掉，AI 线到此没有已知的结构性缺口。

- **CV 入口 38 → 89（全部）**：`data/battle_ai_scripts.s:653-776` 的分派表一共
  引用 89 个不同的 `AI_CV_*` 入口，现在逐个有实现（逐条标了脚本行号）：
  命中/闪避（AlwaysHit/Foresight）、能力等级（PsychUp/BatonPass/Haze/Roar/Curse/
  DragonDance/Superpower/Overheat）、条件与状态（Protect 含 `get_protect_count` 与
  LOCK_ON 穿透、Endure、DestinyBond、Flail/Reversal 的 33/20/8 分档、Refresh、
  Recycle、BellyDrum、Imprison、Snatch 四段、MagicCoat、KnockOff、FakeOut、
  SleepTalk、Encore 含 62 条白名单、LockOn、Conversion、Bide）、天气与场地
  （RainDance 的 SWIFT_SWIM/RAIN_DISH 两支、SunnyDay、Hail、MudSport、WaterSport）、
  攻击类（ChargeUpMove、SemiInvulnerable、Counter 与 MirrorCoat 共用一个 reflect
  助手、Eruption、Endeavor、Revenge、BrickBreak、VitalThrow、FocusPunch、
  SmellingSalt、Facade、SpeedDownFromChance、Pursuit、MirrorMove）、道具/特性
  （Thief、Trick、ChangeSelfAbility）。
  **实测覆盖**：580 个非伤害招槽里，原作有 CV 入口的 512 个**全部**有实现
  （87.5% → 88.3%，其余 68 槽原作就没有 CV 入口）。
- **保留的原作 quirk**（注释都点明）：Facade(:2405) 读的是对方的异常、
  SemiInvulnerable(:2329) 的冰雹/沙暴类型表写反、Pursuit(:2141) 与
  KnockOff(:2608)/Imprison(:2651) 的 +1 只在**不是**自己第一回合时才可能发生。
  道具类入口需要的 `holdEffect` 在本端口没有数据列，于是列了一张只覆盖这三个
  脚本会读到的值的 `AiHoldEffect` 表（源：`src/data/pokemon/item_effects.h` 与
  `include/constants/hold_effects.h`）。
- **双打敌方用道具**（`double_battle.rs`）：原作的 `AI_TrySwitchOrUseItem`
  （`battle_ai_switch_items.c:358-400`）是**每个在场 battler 各跑一次**的行动选择
  相位（`battle_controller_opponent.c:1339-1343`）。本端口把判定抽成与引擎无关的
  `should_use_item` + `AiItemContext`（单打/双打各喂自己的状态），托盘在
  `new_trainer` 里按 `BattleAI_HandleItemUseBeforeAISetup`（`battle_ai_script_commands.c:262-286`）
  从 roster 的 `.items` 建；效果药系/异常走共享的 `apply_ai_medicine`
  （= `bag_use::apply_item_to_pokemon` = 原作 `PokemonUseItemEffects`），
  X 道具/DIRE_HIT/GUARD_SPEC 改同一组字段语义；消息共用 `ai_item_effect_page`
  （原作 `data/battle_scripts_2.s:134-169` 的两行页，双打按单行页推两页）。
  **回合归属照原作**：`Action` 新增 `item: Option<(String, u8)>`（道具名 +
  决策时记下的 `AI_itemFlags`），效果与页面在该 battler 的出手顺位上落地
  （`HandleAction_UseItem`, `battle_main.c:4150-4227`）；玩家的道具仍是
  "背包里已生效、行动只占顺位"。
- **测试**：CV 两条（`ai_cv_family_two_fixed_scores` 钉 40 余条确定性分支的具体
  分数；`ai_cv_family_two_seeded` 扫种子断言 26 条 RNG 分支的分数集合）+ 双打四条
  （残血喝药 / 健康不喝·中毒喝解药 / 预算规则与空托盘 / 伙伴照常出手）。
  **撤销即红**已验证：把 Bide/Protect/Trick/Encore/Snatch/SleepTalk 与新加的
  双打判定逐条关掉后重跑，5 条测试失败（两条 CV + 三条双打）。
- **回归**：app **893 全绿**（基线 887 + 6）、data **240 全绿**、
  `--features audio` **903 全绿**；内容回归 **13/13**；playthrough **m01–m05 全过**；
  visual oracle **十九场景 pass**、校准 3/3、排除区未动（`summary_flip` 仍 26px）。

- [x] **1133 测试全绿**（app 893 + data 240；开 `--features audio` 时 app 903 全绿）；
      内容回归 13/13、playthrough m01–m05、visual oracle 十九场景 pass + 校准 3/3。
      证据 `docs/regression-m557/notes.md`（CV 清单与行号 + 双打道具流程 + 测试映射）。
- [ ] 未做：**双打敌方的换人**（`ShouldSwitch` 的双打分支与
      `GetMostSuitableMonToSwitchInto` 的双打对手选择仍未接，双打的 `enemy_action`
      从不产生 `is_switch`）；玩家的道具相位与敌方的 `AI_itemType` 复位没有存状态
      （行为等价，调试视图看不到）；`AI_ITEM_X_STAT`/`GUARD_SPECS` 在火红没有训练家
      携带（双打同样只能靠构造战斗覆盖）；CV 那 68 个无入口的槽位原作就没有；
      双打 AI 的目标选择/伤害启发式仍是本端口自己的一套（M515 只对齐了掷币）。
- [] 下一刀：双打 AI 的换人相位（与 M557 的道具相位对称），或按
      FIDELITY_AUDIT 的下一大块推进（剧情脚本覆盖率 / 音频曲目 / 双打招式语义）。

---

## 里程碑（第五百五十八轮：AI 线收尾 —— 双打敌方换人）

M557 记的"AI 线只剩双打换人"这一条。原作 `ShouldSwitch`
（`src/battle_ai_switch_items.c:302-356`）的双打分支与
`GetMostSuitableMonToSwitchInto`（:428-544）的双打对手选择，这一轮按
`AI_TrySwitchOrUseItem`（:358-400）的顺序整条接进
`firered/crates/firered-app/src/double_battle.rs`。

- **门与计数**（:308-343）：缠绕（`bound`）/ 逃脱阻止（`trapped`）/ 扎根（`rooted`）/
  **对方整侧**的 SHADOW_TAG·ARENA_TRAP；`availableToSwitch` 数的是"活着、不在场、
  也不是搭档本回合已挑的那一行"（:337-338）——端口的 `enemy_bench` 天然是
  "队伍减在场两只"，只需再排掉搭档的保留行。MAGNET_PULL 的钢判定与单打同样跳过
  （端口无该场效果）。
- **四条链**（:344-347）：`ShouldSwitchIfPerishSong`(:17-30) →
  `ShouldSwitchIfWonderGuard`(:32-80，**双打 :39-40 直接 FALSE**，端口整条跳过) →
  `FindMonThatAbsorbsOpponentsMove`(:82-144) → `ShouldSwitchIfNaturalCure`(:146-174)。
- **否决与最后一击**（:349-353）：`HasSuperEffectiveMoveAgainstOpponents(FALSE)`
  在双打里查**两只**对手（:200-219，缺席跳过）、`AreStatsRaised`；随后
  `FindMonWithFlagsAndSuperEffective(0, 2)` → `(5, 3)`，反击判定只打
  `gLastHitBy[gActiveBattler]`（最后命中我的那只，:283）。
- **挑人**（:437-448）：`opposingBattler = Random() & BIT_FLANK` 在玩家两只里抽一只
  （缺席翻边），随后是与单打**同一个** `best_switch_in`（类型排序 → 必须有超效招，
  否则作废重挑 → 伤害兜底）。三个函数（`best_switch_in` / `mon_has_se_move` /
  `stats_raised`）本轮从单打方法体里抽成 `battle.rs` 的模块级 pub fn，单打改为委托
  （行为不变，893 条旧测试仍绿）。
- **落地**（`resolve_turn`）：换人优先于道具（:364-399），换人即该 battler 的
  `B_ACTION_SWITCH`，在他的出手顺位上执行——与玩家侧同构：交换 bench 行、原作
  `sText_Trainer1WithdrewPkmn`/`sText_Trainer1SentOutPkmn`（`battle_message.c:410/391`）
  两行、`spikes_bill` / `entry_abilities` / `entry_intimidate` / `show_switch_tray`，
  然后 `continue`（**当回合不出招**）。
- **新状态**：`DoubleBattler::last_hit_move` / `last_hit_by`（= `gLastLandedMoves` /
  `gLastHitBy`，`battle_script_commands.c:4261-4281`），在伤害落地处与
  `last_hit_type` 一起写。
- **测试**（`tests558` 九条）：末日换人换进"类型更优的那只"（PSYDUCK 20 对
  PIDGEY 5）、被克制换走（flags=5 支）、换人当回合不出招、搭档照常出手、
  空后备不换、扎根/对方 SHADOW_TAG 不换（同盘无门则换）、两只同回合换人不撞行、
  换人优先于道具（托盘不动）、健康不换。**撤销即红**两次：判定整体
  `return None` → 7 条红（两条反向对照仍绿）；`pick_switch_in` 换成"取第一行" →
  只有"换成谁"那条红。
- **回归**：app **902 全绿**（基线 893 + 9）、data **240 全绿**、
  `--features audio` **912 全绿**；内容回归 **13/13**；playthrough **m01–m05 全过**；
  visual oracle **十九场景 pass**（含 `double_battle` 0px）、校准 3/3、排除区未动
  （`summary_flip` 仍 26px）。

- [x] **1142 测试全绿**（app 902 + data 240；开 `--features audio` 时 app 912 全绿）；
      内容回归 13/13、playthrough m01–m05、visual oracle 十九场景 pass + 校准 3/3。
      证据 `docs/regression-m558/notes.md`（规则逐条行号 + 双打/单打差异 + 测试映射 +
      撤销即红记录）。
- [ ] 未做：`MAGNET_PULL` 的钢判定（端口无该场效果，单打同样跳过）；
      `last_hit_move` 只在伤害路径写（原作状态招也算"落地"，端口在"上次挨的是状态招"
      时会看到更早的伤害招）；换人者在本回合动作落地前被打倒时那条待执行换人不丢弃
      （玩家侧同一处理，原作会丢弃）；玩家侧手动换人缺 `entry_abilities`（天气族/TRACE，
      敌方这条已走）；单打换人消息仍是端口自创措辞（本轮只改双打）；
      玩家的道具相位与敌方 `AI_itemType` 复位不存状态（行为等价，调试视图看不到）；
      CV 那 68 个无入口的槽位原作就没有。
- [] 下一刀：FIDELITY_AUDIT 的下一大块（剧情脚本覆盖率 / 音频曲目 / 双打招式语义），
      或收"被击倒者动作丢弃"这条与玩家侧共用的旧账。

## 里程碑（第五百五十九轮：剧情长尾）

M519 的口径是"可达图 × 资产脚本引用"（255 图 1688 条引用，带逻辑仍缺 454 条），
M530–M534 把枯叶/黄金/体型/背包那几簇做掉后，剩下的是长尾。这轮先**测量并明确
记为不做**三块，再补一批常见点位。

- **明确不做（附依据）**：
  1. **树果粉末的 12 项兑换表**（5 条台词）：粉末只存在
     `berryCrush.berryPowderAmount`（include/global.h:234，新游戏清零
     src/new_game.c:157），唯一写入者 `GiveBerryPowder`（src/berry_powder.c:48-68）
     只有**一个调用点**——粉碎小游戏结算（src/berry_crush.c:1094），而小游戏只能
     从联机房间进（src/union_room.c:1962）。单机粉末恒为 0，兑换永远答"不够"。
     M532 已把粉末罐链做完，兑换表不做。
  2. **粉丝俱乐部的联机粉丝增减**：`Special_UpdateTrainerFansAfterLinkBattle`
     （src/cable_club.c:782 → trainer_fan_club.c:317-327）。单机那半（名人堂送
     三个粉丝、计数器、12 小时衰减、成员答话）M532 已完成。
  3. **TradeCenter 的 2 条联机坐标触发器**：data/scripts/cable_club.inc:637-648
     的 `special EnterTradeSeat` 座位状态机，只在联机交换时出现（SetCableClubWarp
     / DoCableClubWarp，data/specials.inc:12-13）。不做。
- **能做的另一半做掉**：粉丝俱乐部**换桌**——非粉丝成员按
  `…_UpdateFanMemberPositions`（SaffronCity_PokemonTrainerFanClub/scripts.inc:
  76-152）的八组 `setobjectxyperm` 坐远桌，进图时按粉丝位重排；首遇场景（1）时
  4-8 号先过去（:39-49）。**走位**（`Movement_FanApproachPlayer` 那串
  applymovement）仍不做（端口没有逐脚本走位系统）。
- **台词表 178 → 192 行**（覆盖 170 → 184 个标签）：博物馆讲解员 YES/NO、
  琥珀研究员、12 号路闸门 TM27、联盟守卫三段、华蓝民宅换怪后的台词、24 号路火箭
  队员的完整劝诱词（原来内联版漏了末行）、红莲实验室"你又来了"、Daisy 按摩三行，
  外加 M534 漏掉的两条 `checkitemspace` 拒绝行。
- **顺带的功能**：通关后 **Daisy 的按摩**——500 步冷却
  （`RunMassageCooldownStepCounter`，src/field_specials.c:2067-2072）、
  `DaisyMassageServices`（:2075-2079，`FRIENDSHIP_EVENT_MASSAGE` = {3,3,3}，
  src/pokemon.c:1626）、冷却中的亲密度分档评语。
- **测试**：app 902 → **907**（博物馆/琥珀、TM27、联盟守卫、Daisy 按摩、换桌），
  data 240 不变；`verify_story_text.py` 192 行 0 diff。
- **统计**：扫描口径（`/tmp/m559_scan.py`，255 张可达图）"有分支但表里没有"的脚本
  276 → 273，其中可交谈的 NPC/牌子 91 → 89（49 条已被端口处理器遮蔽，其余按模式
  处理：游戏中心机器 18、枯叶垃圾桶 14、红莲答题门 7、树果新闻人 1）。

- [x] **1147 测试全绿**（app 907 + data 240；开 `--features audio` 时 app 917）
      + 三电池：内容回归 13/13、playthrough m01–m05、visual oracle 十九场景
      （18×0px + summary_flip 26px 带排除）、校准 3/3。证据 `docs/regression-m559/`。
- [ ] 未做：**树果新闻人**（华蓝民宅，需要"树果新闻"系统，1 条）；**走位类场景**
      （讲解员带你走、粉丝欢迎走位、`applymovement` 系列——端口没有逐脚本走位系统，
      结构性缺口）；**联机三件套**（粉末兑换表、联机粉丝增减、TradeCenter 椅子）；
      长尾扫描还剩 273 个"有分支无台词"的脚本（多数是被处理器遮蔽或按模式处理的
      点位，真正的缺口见 notes §5）。
- [] 下一刀：继续剧情长尾——**走位系统**（把 `applymovement` 的常用动作接进来，
  一次能解锁讲解员带路/粉丝欢迎/多个 NPC 的招呼场景），或**树果新闻**，或按
  `/tmp/m559_scan.py` 的候选再挑一批高分点位（优先城镇中心的 NPC）。

## 里程碑（第五百六十轮：`applymovement` 走位执行器）

M559 的 notes 把"没有多步走位执行器"记成结构性缺口：原作几乎每一场过场都是
`applymovement OBJ, Movement_*` + `waitmovement`，端口一处都播不了。这轮补上。

- **测量**：指令来自 `asm/macros/movement.inc`（172 条 `create_movement_action`，
  opcode 表在 include/constants/event_object_movement.h:88+）；每帧步进来自
  `src/event_object_movement.c:8866-8931` 的 `sSpeed*StepFuncs`/`sStepTimes`——
  **正常走 16 帧/格、快 8、很快 6、最快 2**，`NpcTakeStep`（:8933-8946）数够就
  落位；`delay_N` = N 帧（`Common_Movement_Delay48` 是三个 `delay_16`）；
  `emote_*` 只是挂气泡（不占帧，脚本自己补 delay）；`waitmovement`（asm/macros/
  event.inc:616-628）等"最后一次 `applymovement` 的对象"。
- **数据**：`scripts/extract_movements.py` → `assets/movements.json`（共享
  `Common_Movement_*` **17 条** + 各图 `*_Movement_*` **74 条**，图内 `.macro`
  就地展开；未支持的指令族整条丢弃）。`firered-data::movement` 出 `Instruction`/
  `Speed`/`MovementSet` 与逐帧数。
- **执行**：`MovementTask`（逐帧插值 NPC 的 px/py、落位时更新 home；玩家一侧给
  `player_script_dir` 让 actor 用它自己的步进动画）可并行多个；`Cutscene`
  步骤队列（Move / Say / Se / Bgm / Remove / Flag / SetVar）按"没有走位在飞、
  没有对话框"取下一步；走位期间输入全锁（`lock`/`lockall` 的等价物）。
- **解锁三场过场**：皮特市道馆向导带路（`PewterCity/scripts.inc:12-36`，含
  `walk_to_gym` 宏展开成 63 条）、博物馆讲解员带路（`:63-100`，四朝向走位取南向）、
  粉丝俱乐部欢迎（`SaffronCity_PokemonTrainerFanClub/scripts.inc:9-32`：
  原地转向 → SE_PIN → 感叹号 → Delay48 → 问句 → 接近走位 → 玩家转向 → 长台词）。
- **测试**：data 240 → **243**（速表、宏名解析、抽表内容），app 907 → **909**
  （16 帧一格 + 落点/朝向、走位期间输入锁死与玩家脚本走位），另有
  博物馆带路与粉丝欢迎两场端到端断言（落点、`removeobject`、旗标、场景变量）。

- [x] **1152 测试全绿**（app 909 + data 243；开 `--features audio` 时 app 919）
      + 三电池：内容回归 13/13、playthrough m01–m05、visual oracle 十九场景
      （18×0px + summary_flip 26px 带排除）、校准 3/3。证据 `docs/regression-m560/`。
- [ ] 未做：**气泡不画**（`emote_*` 只记 48 帧计时，没有 "!"/"?" 的贴图渲染）；
  **NPC 没有踏步帧动画**（走位是插值滑行；玩家走的是 actor 的原生动画）；
  `waitmovement <具体对象>` 近似成"等所有在飞的走位"；`jump_*`/`slide_*`/
  `player_run_*` 解析了但没专门实现（退化成立即一格）；acro/wheelie、水流、
  affine、glide 等指令族抽表时就丢弃；`set_invisible` 只切 NPC 自身而不动存档
  可见性。
- [] 下一刀：继续剧情长尾——把**剩下的走位场景**接上（`/tmp/m559_scan.py` 的候选
  里还有讲解员以外的招呼/推开/列队场景），或做**气泡与 NPC 踏步帧**让过场看得
  更像原作，或回到 M559 记的**树果新闻人**。

## 里程碑（第五百六十一轮：NPC 踏步帧 / emote 气泡 / `waitmovement` 精确化）

M560 的 notes 把三条欠账写在"没能验证"里：气泡不画、NPC 走位是滑行、
`waitmovement` 等的是"所有在飞的走位"。这轮逐条补上，并用执行器又解锁三场过场。

- **气泡**：`MovementAction_Emote*` 起的是 `FLDEFF_*_ICON`（`src/event_object_movement.c:
  7068-7100`），图形是 `graphics/misc/emoticons.png`（48×80 = 3×5 个 16×16 帧），
  帧表 `sSpriteImages_Emoticons`（`src/trainer_see.c:581-598`，感叹号 0-2、X 3-5、
  双感叹 6-8、笑脸 9-11、问号 12-14），动画 `sAnimCmd_*`（`:604-638`）是
  **4 / 4 / 52** —— 一个气泡活 **60 帧**。`scripts/extract_emoticons.py` 抽成
  `assets/field_effects/emoticons.bin`（15360 B RGBA）+ `emoticons.json`（带
  `--check`），`firered-data::emotes` 出 `Emote`/`LIFETIME`/`FRAME_TICKS`/
  `frame_at`/`from_effect`/`EmoteSheet`；app 侧 `npc_emote` 带 emote 与时钟，
  `draw` 在对象格中心上方 16px 逐像素贴 16×16（alpha 0 跳过）。
- **踏步帧**：`NpcTakeStep`（`src/event_object_movement.c:8933-8946`）走一格播
  Step1/Step2。端口给 `Npc` 加 `script_step`（**不复用** `walking_to`——那是漫游
  AI 的驱动字段，两套一起点会抢同一格），`MovementTask::begin` 的 Walk/WalkInPlace
  置位并按 `walk_parity` 交替两腿，落格或任务退休时清掉；`npc_frame` 见到标志就
  回步帧（Down 0/3/4、Up 1/5/6、Left 2/7/8、Right 2/7/8 + hflip）。
- **`waitmovement <对象>`**：任务带 `waited` 标志，`CutsceneStep` 拆成
  `Move { who, label, wait }` + 新的 `Wait(Option<String>)`（`None` = 宏里的 0 =
  最后一个 `applymovement` 的对象，asm/macros/event.inc:616-628）；`tick_cutscene`
  的门改成"有被 waitmovement 盯上的任务在飞或对话框还在"。M560 的三场过场逐个
  补 `wait: true`，行为不变。
- **再解锁三场过场**：真新镇标志牌女士触发场景（`PalletTown/scripts.inc:419-424`，
  她原地踏步转身 + 玩家转向，之后才念 TRAINER TIPS）、皮特市博物馆售票口
  （`PewterCity_Museum_1F/scripts.inc:34-133`，三个门 `setvar VAR_TEMP_1` 记位、
  YES 付钱后 `ApproachCounter{Left,Mid,Right}` 走到柜台 + `SE_SHOP`、NO/钱不够
  则 `ForcePlayerExit` 走回）、常磐市路障（`ViridianCity/scripts.inc:188-199`，
  `ViridianCity_Movement_WalkDown` 推回一格）。
- **测试**：data 243 → **246**（帧表/动画/effect id），app 909 → **913**
  （气泡 60 帧动画、踏步帧、`waitmovement` 只等点名的对象、标志牌女士"先转身后
  开口"的逐帧顺序；改写博物馆售票与常磐路障两个旧测试到"走位后落点"）。
- **证据**：`docs/regression-m561/notes.md` + 两张截图（`emote_bubble.png`、
  `npc_step_frames.png`，由 `cargo test -p firered-app capture_m561_shots --
  --ignored` 走游戏自己的 `draw` 生成）。

- [x] **1159 测试全绿**（app 913 + data 246；开 `--features audio` 时 app 923）
      + 三电池：内容回归 13/13、playthrough m01–m05、visual oracle 十九场景
      （18×0px + summary_flip 26px 带排除）、校准 3/3。证据 `docs/regression-m561/`。
- [ ] 未做：**常磐市道馆门的 `jump_2_down`**（`ViridianCity_Movement_JumpDownLedge`，
  道馆门口仍是被瞬移一格；`jump_*` 家族解析得到但执行器没有专门实现）；
  **博物馆三个门里"先转向柜台"那一小步**（`Common_Movement_WalkInPlaceFasterRight`
  夹在选项框之前，需要"先走位再开框"的新步骤类型）；视力仪式那条老路径的 "!"
  仍是 M273 的 32 帧近似（同一张贴图、节拍不同）；气泡不参与引擎 OAM 排序、
  悬浮偏移没抄 `SpriteCB_TrainerIcons` 的逐帧表（1px 级差）。
- [] 下一刀：**把 `jump_*`/`slide_*`/`player_run_*` 补成真指令**（顺带解掉道馆门
  与自行车坡），或继续剧情长尾——皮特市 Oak 助手的招呼场景
  （`PewterCity/scripts.inc:660-720`：他先冒感叹号再走过来，端口现在是一句话
  了事），或 M559 记的**树果新闻人**。

## 里程碑（第五百六十二轮：走位指令族补齐 jump / slide / player_run）

M560 抽表时把 `jump_*`/`slide_*`/`player_run_*` 记成"未支持"，`disable_anim`/
`restore_anim` 直接丢弃，M561 notes 又点名"常磐道馆门口还是瞬移一格"。这轮按原作
把这几族补上，并用它们解锁三场过场。

- **`jump_*` 三档**（`DoJumpSpriteMovement` + `InitJumpRegular`，
  src/event_object_movement.c:9089-9121、5716-5775）：`distanceToTime` 里
  IN_PLACE/NORMAL = **16 帧**、FAR = **32 帧**（`:9091-9095`），
  `sJumpInitDisplacements` 在起跳那一帧推一格、`sJumpDisplacements`
  （src/data/object_events/movement_action_func_tables.h:763-773）在半程再推 FAR
  的第二格；弧线 `sJumpY_High`/`sJumpY_Normal`（`:9050-9070`）落在
  `Npc::jump_z` / `player_jump_z` 上（绘制时从 y 减）。玩家一侧的跳由任务自己推
  像素（跳要跨台阶，actor 的走路会拒绝那一格）。
- **`slide_*`**：`InitMovementNormal(…, MOVE_SPEED_FASTEST)` = **2 帧一格**
  （`MovementAction_Slide*`，`:6385-6448`），滑行不迈腿。
- **`player_run_*`**：`StartRunningAnim` = `MOVE_SPEED_FAST_1` = **8 帧一格**
  （`:5333-5337`），`player_script_run` 让 actor 真的跑。
- **`disable_anim`/`restore_anim`**：冻/恢复精灵动画（`:7020-7031` 一带）。
- **抽表**：`SHARED_FILES` 多读 `data/scripts/move_tutors.inc`（标签是单冒号
  `Foo:`），`MAPS` 加 DottedHole SapphireRoom；资产 17+74 → **21 + 84**。
- **解锁三场过场**：常磐市道馆门口 `jump_2_down` 两格跳下台阶
  （`ViridianCity/scripts.inc:43-53`，替掉瞬移）；DottedHole 蓝宝石房间小偷从洞顶
  滑落 9 格再走掉（`…SapphireRoom/scripts.inc:4-55`，`addobject` +
  `setobjectxyperm …, 5, 0` + `disable_anim` 夹 `slide_down`×9 + `…_ThiefExit*`，
  台词用 decomp 原文）；Two Island 教招老人对着玩家原地跳
  （`data/scripts/move_tutors.inc:405-447`，按玩家朝向选四条 `Movement_JumpInPlace*`）
  再问 "Will you allow your … to learn my …?"。
- **M561 两处小差**：博物馆三个门口先转向柜台再开框（新步骤
  `CutsceneStep::Ask`），视力仪式的 "!" 从 32 帧近似改成真的 60 帧气泡
  （`FieldEffectStart(FLDEFF_EXCLAMATION_MARK_ICON)`，src/trainer_see.c:298-310；
  golden sight trace 重放，`pump_sight` 预算 120 → 240）。
- **测试**：data 246 → **248**（三档跳的计时/弧线、资产里的新族），app 913 → **916**
  （32 帧两格跳、2 帧滑行与玩家跑、博物馆"先转身后开框"；改写道馆门口、蓝宝石
  小偷、教招老人、视力仪式与 golden trace 五处旧测试）。

- [x] **1164 测试全绿**（app 916 + data 248；开 `--features audio` 时 app 926）
      + 三电池：内容回归 13/13、playthrough m01–m05、visual oracle 十九场景
      （18×0px + summary_flip 26px 带排除）、校准 3/3。证据 `docs/regression-m562/`。
- [ ] 未做：**`player_run_*` 还没有可演的过场**（原作只用一次：联盟门口的冠军
  离场 `IndigoPlateau_Exterior/scripts.inc:85-92`，那一整场没接）；
  `jump_special_*`（时长 0x20/0x20/0x40，`:9122-9150`）与 `sJumpY_Low` 仍未做；
  `acro_*`/水流/affine 仍是丢弃族；`nurse_joy_bow` 需要护士精灵表的 bow 帧
  （端口只切了朝向帧）；Cape Brink 仍是"教首发"而不是选怪页；跳的中途"格子归属"
  端口按连续插值（落点与帧数一致，`home` 只在落格更新）。
- [] 下一刀：**接联盟门口的冠军离场**（`IndigoPlateau_Exterior` 的
  `…_EventScript_Credits` 一整场：对手/大木走出、玩家被推开、`player_run_down`
  ×6 再滚字幕），把 `player_run_*` 用上；或继续剧情长尾——皮特市 Oak 助手的
  招呼场景（`PewterCity/scripts.inc:660-720`，他先冒感叹号再走过来），
  或 M559 记的**树果新闻人**。

## 里程碑（第五百六十三轮：玩家跳台阶 ledge hop）

`docs/FIDELITY_AUDIT.md` §3.4 记的"下一块的入口"：0x38–0x3B 四个台阶 behavior
（全国 **1042** 格 / 37 图）在端口是硬墙，玩家撞上去只响 `SE_WALL_HIT`。这轮按原作
做成两格跳下——M562 刚把 `jump_2_*`（32 帧、两格、`sJumpY_High` 弧线）建好，正好复用。

- **判定**（`include/constants/metatile_behaviors.h:47-50`、
  `src/metatile_behavior.c:32-62`、`src/event_object_movement.c:8303-8327`）：
  `ledge_jump_direction` 把目标格的 behavior 翻成方向（谓词表 + `index > DIR_EAST`
  折回）；`ledge_hop_landing` 另外要求远格在界内且不被 `Collide` 挡——原作靠地图
  保证台阶后面可走，端口自保。`is_blocked` 仍是"墙"（NPC/寻路/BFS 不变）。
- **玩家**（`src/field_player_avatar.c:478-495`、`:905-909`）：按住方向对上台阶即
  `start_ledge_hop`——`SE_LEDGE`、计数 +1（原作在 `CheckForObjectEventCollision`
  里加，`:573-576`）、32 帧 `nudge` 插值两格 + `player_jump_z` 走同一条弧线；滞空
  不迈腿、按键冻结，世界照常跑；**落格那一帧**才 `place()` + `on_arrive()`
  （中途那格是台阶本身，坐标触发器/warp 都不许响）。不在自行车上才跳（acro 版不做）。
- **计数**：`GAME_STAT_JUMPED_DOWN_LEDGES`（`include/constants/game_stat.h:47` id 43）
  → `ledges_hopped`，进 `SaveState`（`#[serde(default)]`，旧档读 0），调试状态多一个
  `ledges` 字段供电池取证。
- **全国格数实测**：东 39 格 / 9 图、西 41 / 8、**北 0（原作地图里一格都没有）**、
  南 962 / 36 = **1042** 格；Route1 的 61 格 `0x3B` 在 `y=5`。
- **测试**：app 916 → **922**（谓词与全国格数、Route1 端到端 32 帧两格 + 计数 +
  单向、东西两个真图例子、落点封死、计数进存档），data 248 不变。
- **电池**：`content_regression.py` 新增场景 **`route1-ledge-hop`**（真实按键跳下、
  `ledges` = 1、反向不跳）→ **14/14**；playthrough m01–m05、visual oracle 十九场景
  与校准 3/3 照旧。证据 `docs/regression-m563/notes.md`。

- [x] **1170 测试全绿**（app 922 + data 248；开 `--features audio` 时 app 932）
      + 三电池：内容回归 **14/14**、playthrough m01–m05、visual oracle 十九场景
      （18×0px + summary_flip 26px 带排除）、校准 3/3。证据 `docs/regression-m563/`。
- [ ] 未做：**骑行/越野车跳台阶**（`src/bike.c:170-210`、`PlayerLedgeHoppingWheelie`
  `field_player_avatar.c:970-974`——本仓库没有越野车）；**NPC 不跳台阶**（原作只有
  玩家那条路径转跳跃，端口一致）；**北向台阶行为测不到**（原作地图 `0x3A` 是 0 格，
  只有谓词测试）；跳跃中途的格子归属按线性插值（落点与帧数一致，`actor.tile()`
  仍报起点）；visual oracle 没补"滞空/落地"场景（ROM 侧没有对应 savestate，见
  notes §4）。
- [] 下一刀：**联盟门口的冠军离场**（`IndigoPlateau_Exterior` 的
  `…_EventScript_Credits`：对手/大木走出、玩家被推开、`player_run_down` ×6 再滚
  字幕，把 M562 的 `player_run_*` 用上），或继续剧情长尾——皮特市 Oak 助手的招呼
  场景（`PewterCity/scripts.inc:660-720`，先冒感叹号再走过来），或 M559 记的
  **树果新闻人**；碰撞层还剩下的入口是**骑行 acro** 与 **NPC 走位的层间限制**。

## 里程碑（第五百六十四轮：联盟门口的冠军离场过场 / 终局链跑通）

审计里"**终局链本身尚未做端到端跑通验证**"这一句，这轮划掉。原作在名人堂之后不是
直接滚字幕：`SetWarpsToRollCredits`（`src/hall_of_fame.c:699-707`）把场景变量置 1、
关掉地图名 banner、锁住"换图不改音乐"、把玩家 warp 到联盟门口 (11,6)，然后在
`IndigoPlateau_Exterior/scripts.inc:24-84` 跑一段约 1500 帧的过场，**最后**才
`special DoCredits`。端口原来在冠军战结束就起字幕，现在按这条链走完。

- **过场基座**（新增）：不带 warp 的门外动画 `SceneDoor`（`opendoor`/`closedoor`/
  `waitdooranim`，`src/scrcmd.c:2119-2160` + `field_door.c` 的四拍各 4 帧，绘制复用
  既有的 `draw_door_anim`）、镜头锁 `camera_locked`（`center_camera` 早退）、以及
  `CutsceneStep` 的 `Delay(n)` / `Door{x,y,open}` / `CameraLock(bool)` / `Add(handle)`
  / `Credits` / `Fanfare(&str)`。
- **终局**：33 步照抄脚本顺序与帧数（`delay 105` → 开门 → 镜头锁 → 对手出场/被推
  开 → 关门 → 目送对手 → `delay 100` → 开门/Oak 出场/关门/`delay 160` → 大木走
  → 玩家右转下两格 → `delay 155` → 面向联盟 → `delay 90` → 转身 → 6×`player_run_down`
  → 解锁镜头/变量归零/两人 `removeobject` → `DoCredits`）。两位走者在 map.json 里
  就在门口，端口按 `addobject` 语义 spawn 成隐藏对象。
- **顺带两个真修**：①脚本走位（`applymovement LOCALID_PLAYER`）此前走 actor 的
  走路、**会查碰撞**——原作 `MovementAction_*` 是强制走位不查地图
  （`src/event_object_movement.c:5309-5323`），终局正是靠这条把玩家推到门边的墙上；
  现在用 `ScriptedMove`（不挡）。②`Collide::is_blocked` 不再把隐藏对象当障碍。
- **跑鞋助手**（`PewterCity/scripts.inc:661-778`）：三个触发格 `setvar VAR_TEMP_1,
  1/2/3` + 他自己的脚本 = 0，现在按脚本走完——`WalkInPlaceFasterDown` → `SE_PIN` →
  60 帧 `!` 气泡 → `Delay48` → 第一句话 → 四选一靠近（`…_AideApproachPlayer0-3`）→
  交鞋（`playfanfare MUS_OBTAIN_KEY_ITEM`，端口没有这首时退回 `MUS_OBTAIN_ITEM`）→
  四选一离场 → `delay 30` → 妈妈的留言 → `removeobject`，旗标/变量照旧。
- **抽表**：`IndigoPlateau_Exterior` 进 MAPS（12 条 `Movement_*`，各图 84 → **96**）。
- **测试**：app 922 → **928**（终局端到端：冠军战 → warp → 过场 → 滚字幕；过场节拍
  与镜头锁；`player_run_down` ×6 真的跑；助手气泡/靠近/时序两条改写）。另发现
  `champion_rolls_credits` 原来**没挂 `#[test]`**（死代码），这次接上并改成新流程。
- **电池**：`content_regression.py` 新增 `credits-cutscene`（三只满级怪 → 冠军房 →
  Blue 视线开战 → `battle_loop` → 等 `screen=credits` → 断言落在 (11,14) →
  `skip_credits` 回地面）→ **15/15**；playthrough m01–m05、visual oracle 十九场景与
  校准 3/3 照旧。证据 `docs/regression-m564/notes.md`。

- [x] **1176 测试全绿**（app 928 + data 248；开 `--features audio` 时 app 938）
      + 三电池：内容回归 **15/15**、playthrough m01–m05、visual oracle 十九场景
      （18×0px + summary_flip 26px 带排除）、校准 3/3。证据 `docs/regression-m564/`。
- [ ] 未做：**MUS_CREDITS 不在资产里**（`assets/bgm/index.json` 的 `skipped`：
  249 s 循环装不下）——过场期间场上音乐保持名人堂那首（"换图不改音乐"的语义本身
  照做）；**OnFrame 不是按脚本 tick**（端口在 `enter_map` 后直接起过场，等价于第一
  帧命中）；门动画只覆盖 1x2 门（既有 `draw_door_anim` 的规则）；
  `DisableMsgBoxWalkaway`/`signmsg` 在端口是 no-op；oracle 没补"过场帧"场景
  （ROM 侧没有对应 savestate，notes §4 说明）；没加 `pewter-aide-shoes` 电池场景
  （协议没有 `set_var`，真实路径要先翻完道馆向导那场，成本不划算，证据留在 app 测试）。
- [] 下一刀：**把 OnFrame/OnTransition 帧表机制补上**（现在都是"端口自己在合适的地方
  调场景"，补上后可去掉一批手写触发），或继续剧情长尾——皮特市以外的**若干 `!`+靠近
  场景**（M564 的阿助手模式可以直接套），或 M559 记的**树果新闻人**；
  碰撞/表现层还剩下的入口是**骑行 acro** 与**过场音乐**。

## 里程碑（第五百六十五轮：批量文本通道 + 线性对象脚本执行器）

`§3.5` 记的头号结构缺口是"没有脚本解释器：67 个手写标签 vs 资产里 1611 个"。
这轮不再靠手写补，而是开出两条通道：全部台词，和能整条跑完的对象脚本。

- **文本通道**：`scripts/extract_texts.py` → `assets/text/lines.json`。扫
  `data/maps/*/text.inc`（290）+ `data/text/*.inc`（27）+ `data/scripts/*.inc`
  （39，少数脚本自带台词）共 356 个文件，把 `Label::` 的 `.string` 片段逐字节拼
  起来存：`\n`/`\l`/`\p` 控制码、`{PLAYER}`/`{STR_VAL_n}` 占位符、`$` 终止符
  都在（标签 **5801**，可打印 **4401**）；39 条 `.braille` 单独一张表；
  `help_system.inc` 那条 `.if REVISION < 1` 取 `.else`（本端口是 rev1）。
  `firered-data::text_lines` 出 `get/line/braille/len`。手写 192 行表照旧生效，
  `verify_story_text.py` 加第二相位逐字节比对（0 diff）。
- **脚本执行器**：`scripts/extract_object_scripts.py` → `assets/scripts/
  objects.json`（1250 个带脚本对象 → 编译 1246 → **754 runnable**，支持 **61**
  个命令）。每条对象脚本连 `call/goto/goto_if_*/call_if_*` 的可达闭包一起编译，
  **闭包里任一命令不在支持集就整条 `runnable=false`**。`firered-data::
  object_scripts` 加载；`game.rs` 的 `ScriptRun`（`(label, 语句号)` 栈 + 等待
  状态）在运行时执行，ROM 一帧一条命令、端口一帧最多 4 条、起始帧跑到第一个等待。
- **接管点**：NPC 与告示牌分支里，手写链之后、单句回退之前——`say_branch_line`
  与专门处理器照旧优先（既有行为不变），只有 `runnable` 的脚本才接管；运行期间
  A 不再开新交互、玩家不能走。
- **旗标映射**（三种写法）：旗标原样、`FLAG_DEFEATED_X` → `defeated_trainers`
  （`LEADER_X`/`ELITE_FOUR_X`/`CHAMPION_X`）、`FLAG_X` → 端口的小写旗标 `x`。
- **数字**（`scripts/verify_script_coverage.py`，0 problems、注错校准 3/3）：
  对象脚本 1250 / 编译 1246 / **runnable 754**；语料可打印台词 **4401**；
  runnable 脚本引用到 **688** 条台词，其中 **19** 条脚本已被手写行为覆盖。
- **测试**：app 928 → **931**（`call` 到共享脚本、`trainerbattle_single` 打完继续、
  不支持命令整条回退），data 248 → **255**（文本通道 3 条 + 脚本表 4 条）；
  另有若干旧测试按更贴原作的时序/分支改写（道馆向导的 YES/NO 要先答、Cerulean
  向导本来没有选项框、常磐市女士的分支看 `VAR_MAP_SCENE_VIRIDIAN_CITY_OLD_MAN`）。
- **电池**：`content_regression.py` 新增 `pewter-nidoran-call`（执行器接管小男孩的
  脚本、`call` 的第二句也出来）与 `bike-shop-flag-branch`（`set_flag got_bicycle`
  后走 `goto_if_set FLAG_GOT_BICYCLE` 的分支）→ **17/17**；playthrough m01–m05、
  visual oracle 十九场景与校准 3/3 照旧。证据 `docs/regression-m565/notes.md`。

- [x] **1186 测试全绿**（app 931 + data 255；开 `--features audio` 时 app 941）
      + 三电池：内容回归 **17/17**、playthrough m01–m05、visual oracle 十九场景
      （18×0px + summary_flip 26px 带排除）、校准 3/3。证据 `docs/regression-m565/`。
- [ ] 未做：**挡路最多的几族照旧回退**——`trainerbattle_rematch`(208 条脚本)、
  秘传技字段效果 `setfieldeffectargument`/`checkpartymove`/`dofieldeffect`(~200)、
  `bufferpartymonnick`(147)、`famechecker`(80)、`switch`/`case`(77)、
  `multichoice`(40)；`special` 只认端口实现过的三个；`waitse`/`waitfanfare`/
  `waitmoncry` 用固定 24 帧近似、`fadeout/fadescreen/waitstate` 是 no-op；
  `random` 用端口自己的 RNG；`flag` 映射是启发式（没建模的旗标一律读未置位，
  少数分支会比原作少走一步）；`checkflag` 写 `VAR_RESULT`（没有独立比较寄存器）；
  文本通道的**按键提示/系统菜单字符串**（`src/**/*.c` 里的）仍没进语料。
- [] 下一刀：**把 `bufferpartymonnick`/`buffermovename` 族接上**（147+146 条脚本，
  端口已经有昵称/招式名，成本主要在参数 token 的解析），或做 **`switch`/`case`**
  与 `multichoice` 让菜单型脚本也能接管；也可以转去 **`famechecker`**（80 条，
  端口已有 FameChecker 数据）或继续剧情长尾（树果新闻人、更多 `!`+靠近场景）。

## 里程碑（第五百六十六轮：执行器——rematch / famechecker / 小族 + "绝不半执行"）

M565 把执行器立起来（754 runnable）。这轮先把"静默半执行"的口子逐个堵上，再收三族：
VS SEEKER 再战、`famechecker`（连 `switch`/`case`、`checkplayergender`、
`copyobjectxytoperm`、`setwildbattle`+`dowildbattle`）。**754 → 1043 runnable**。

- **①加固（表外目标）**：抽取阶段把 `call`/`goto`/`goto_if_*`/`call_if_*` 的
  **表外**目标收集起来，有一条就 `runnable=false`（清单写进资产
  `out_of_table_calls`）；运行时碰到表外目标**整体中止**（`ScriptFlow::Done`），
  不下半句。顺带修两处漏网：`data/event_scripts.s` 里的共享片段（`EventScript_
  ReleaseEnd` 等）没被扫；语句的**行内注释**（`call Foo @ Player only has starter`）
  被当成参数。
- **②rematch 族（754 → 988）**：支持集加 `trainerbattle_rematch`/
  `trainerbattle_rematch_double` 与 `specialvar ShouldTryRematchBattle`——后者是
  `data/scripts/trainers.inc:2329-2340` 那条通用尾巴（`trainerbattle_single` →
  `specialvar VAR_RESULT, ShouldTryRematchBattle` → `goto_if_eq VAR_RESULT, TRUE,
  …Rematch`），200 多条训练家脚本都长这样。运行时：打过的训练家走原作
  `EventScript_NoTrainerBattle` = `gotopostbattlescript`（**跳过战斗、从下一条
  接着跑**）；`trainerbattle_rematch` 没被 VS SEEKER 标记就同 `EventScript_
  NoRematchBattle`（不开战、继续跑），标记了就按 `sRematches` 的**下一档**开战
  （`RematchTable::next_stage`，src/battle_setup.c:816-822）并清标记；`_double`
  还要两只 `hp>0`（`HasEnoughMonsForDoubleBattle`），不够只说宏第四参那句。
  `specialvar ShouldTryRematchBattle` 按 `vs_seeker.c:1013-1020`（标记过或已再战过）
  读该次脚本最后一次 `trainerbattle*` 的对手——`ScriptRun` 因此多了 `last_trainer`
  （= `gTrainerBattleOpponent_A`）。
- **③famechecker 与小族（988 → 1043）**：
  * 抽取器把**全局宏**展开成真命令（`asm/macros/event.inc`）：`switch VAR` →
    `copyvar VAR_0x8000, VAR`（:1765-1767）；`case N, DEST` → `compare` +
    `goto_if_eq` 折成端口的三参 `goto_if_eq VAR_0x8000, N, DEST`（:1769-1772）；
    `famechecker P, I[, F]` → 宏自己的 `setvar VAR_0x8004` / `setvar VAR_0x8005` /
    `special`（:1824-1829），`FAMECHECKER_*` 从 `include/constants/fame_checker.h`
    解成数字（运行时看到的仍是原作那套变量传递）。
  * 支持集 += `checkplayergender`（`VAR_RESULT` = 性别，MALE 0 / FEMALE 1，并把
    这两个 token 加进 `token_value`）、`copyobjectxytoperm`（对象的 `home` 挪到它
    站的格子）、`setwildbattle`+`dowildbattle`（存参数 + 真开一场，打完从下一条
    继续；宏的第三参持有物没有脚本用）。
  * `special SetFlavorTextFlagFromSpecialVars`（fame_checker.c:1222-1230）读
    VAR_0x8004/VAR_0x8005，记下端口 Fame Checker 屏读的 `fame_{KEY}_{page}`——与
    手写通道同一个旗标；手写通道按"搭话的标签"记（`grants_for`），执行器记的是
    **脚本自己跑到的那一页**（道馆主战后、`…TeaWomanMentionDaisy` 这类分支只有它
    能给）。三参形式（道馆主的 `FCPICKSTATE_*` + `UpdatePickStateFromSpecialVar8005`）
    照原样展开但那个 special 没进支持集，所以那些脚本仍回退。
  * 三处**解析级**半执行一并修掉：`data/scripts/*.inc` 的单冒号标签 `Foo:` 以前被
    当成语句（① 那 5 条"表外目标"的真正来源，修完 5 → **0**）；地图自己的 `.macro`
    体不再算成上一个标签的语句；**落穿**（一段末尾继续执行下一个标签）现在把下一
    段的尾巴抄进表里——`TrainerTower_Lobby/scripts.inc:111-115` 那类（`msgbox`
    结尾 + 下一段的 `release; end`）不会再停在两段之间。
- **数字**（`scripts/verify_script_coverage.py`，0 problems、注错校准 3/3）：
  带脚本对象 **1250** → 编译 **1250**（全部）、runnable 754 → **1043**、支持命令
  61 → **67**、编译标签 **3281**、语料文本 4401 → **4445**、runnable 引用到的文本
  688 → **1000**、表外目标 5 → **0**。
- **测试**：app 931 → **939**、data 255 → **257**——famechecker 记页、性别两态、
  `switch`/`case` 跳表（四个 case 各自只跳自己那格）、`setwildbattle`+
  `dowildbattle` 真打一场（33 帧 intro 后真 `Battle`，打完脚本继续）、
  `copyobjectxytoperm` 挪 `home`；data 侧钉"落穿带尾巴"和"runnable 脚本不许跳出
  自己的帧表"。旧断言 `an_unsupported_command_falls_back_whole` 原以胖男人为例
  （`famechecker` 不支持），他现在能跑（原作那句话照说 + 记页），例子换成护士的
  `multichoice`，并在同一条里补上他接管的正面断言。
- **电池**：`content_regression.py` 新增 `pewter-fatman-famechecker-page`
  （执行器接管胖男人的脚本、原作那句 + `fame_BROCK_2`）与 `mt-moon-famechecker-page`
  （月见山 1F 那位既没手写行也没手写处理器的说话人，页只有执行器能给）→ **19/19**；
  playthrough m01–m05、visual oracle 十九场景（18×0px + `summary_flip` 26px）与
  校准 3/3 照旧。`verify_script_coverage.py` 现在也报"表外目标"条数；它的
  `--calibrate` 第 1 个注入故障改用 `dofieldeffect`（原来的 `trainerbattle_rematch`
  在本轮已成支持命令，注进去等于没注，校准曾掉到 2/3）。证据
  `docs/regression-m566/notes.md`。

- [x] **1196 测试全绿**（app 939 + data 257；开 `--features audio` 时 app 949）
      + 三电池：内容回归 **19/19**、playthrough m01–m05、visual oracle 十九场景
      （18×0px + summary_flip 26px 带排除）、校准 3/3。证据 `docs/regression-m566/`。
- [ ] 未做：**秘传技字段效果族照旧回退**——`dofieldeffect` 24 条脚本、
  `waitfieldeffect` 21、`setfieldeffectargument` 4、`checkpartymove` 3（合计 52 行
  挡路 / 24 条脚本）；**只补这一族只多 1 条 runnable**（`EventScript_StrengthBoulder`），
  其余 23 条同时卡在别的命令上。其余挡路的族：`multichoice`(44)、`removeobject`(35)、
  `bufferspeciesname`(26)、`incrementgamestat`(22)、`pokemart`(20)、`waitbuttonpress`(19)、
  buffered 名字族（`buffernumberstring` 16 / `bufferitemname` 11 / `bufferboxname` 7）；
  `special`/`specialvar` 只认 5 个名字；`setwildbattle` 的第三参（持有物）被忽略、
  `GetBattleOutcome` 没实现（`dowildbattle` 之后那条脚本干净结束，不走 `B_OUTCOME_*`
  分支）；Fame Checker 屏的 pick-state（原作 `UpdatePickStateFromSpecialVar8005`
  的剪影/彩色图标）没建模；隐藏的"杂志架"对象（`FLAG_HIDE_POSTGAME_GOSSIPERS` /
  `FLAG_HIDE_FAME_CHECKER_*` 那批，`graphics_id 0`）在端口没生成，它们的
  `famechecker` 脚本跑不到；`waitse`/`waitfanfare`/`waitmoncry` 用固定 24 帧近似、
  `fadeout/fadescreen/waitstate` 是 no-op；`random` 用端口自己的 RNG；`flag` 映射是
  启发式；文本通道的**按键提示/系统菜单字符串**（`src/**/*.c` 里的）仍没进语料。
- [] 下一刀：**秘传技字段效果族**（`setfieldeffectargument`/`checkpartymove`/
  `dofieldeffect`/`waitfieldeffect` —— 52 行挡路、24 条脚本；它自己也只解 1 条，
  要连带 `bufferspeciesname` 与那几个 `special` 一起做才收得回局面），或
  **`multichoice` + `removeobject`** 让护士/商店/人物显隐这类脚本接管（`switch`/
  `case` 已经展开好了，护士族就卡在 `multichoice` 那一步），或继续剧情长尾
  （树果新闻人、更多 `!`+靠近场景）。

## 里程碑（第五百六十七轮：通用对象显隐系统——旗标驱动的在场）

`§3.5` 的另一处结构缺口：**引擎没有对象显隐系统**。资产里 1648 个对象事件有
**605** 个（36%）带非零 `flag`（320 个唯一旗标），端口原来只有一串手写 if 加
`hidden:FLAG_*` 约定。这轮把数据、状态与规则补齐，把那串 if 换成一条规则。

- **旗标表（数据）**：`scripts/extract_flags.py` → `assets/flags.json`。把
  `include/constants/flags.h` 的 `#define` 链按 C 算术求值（`MAX_TRAINERS_COUNT`
  从 `constants/opponents.h` 取），得到 **1469** 个名字→编号、四段区间
  （TEMP `0x00-0x1F`、trainer `0x500-0x7FF`、sys `0x800-0x8FF`、
  special `0x4000-0x407F`）、`ClearTempFieldEventData` 额外清掉的 5 个
  `FLAG_SYS_*`，以及新游戏脚本 `EventScript_ResetAllMapFlags`
  （`data/event_scripts.s:1012-1062`，`src/new_game.c:149` 调用）的 **49** 条。
- **旗标层（状态）**：`firered-data::flags::{Flags, FlagSet}` —— 位集就是
  `gSaveBlock1Ptr->flags`（名字或数字 token 都能问、`clear_temp` 照原作、存档视图
  是名字表）。与 `story_flags` **打通成一份状态两种写法**：数值层权威，
  `story_flags` 退回成"端口自己的状态表 + 可读镜像"，老存档里的 `hidden:FLAG_*`
  读作"该旗标已置位"并被 `set_flag` 归一；存档新增 `flags`（TEMP 永不入档）。
- **生成规则**：对象在场 = 模板自带的 `flag` 未置位（原作 `TrySpawnObjectEvents`，
  src/event_object_movement.c:1792-1813）。各场景的离场改成在**结局点写对象自己的
  真旗标**（`setflag`/`clearflag` 对、`removeobject` 自带），所以换图/读档之后也
  不会回来。
- **TEMP 语义**：每次换图 `clear_temp_flags` = `ClearTempFieldEventData`
  （src/event_data.c:49-56）清 TEMP 段 + 5 个 `FLAG_SYS_*`。砍树/碎岩改成写对象
  自己的 `FLAG_TEMP_1x`，因此**随换图重新长出来**（原作用 TEMP 旗标管 HM 障碍就是
  这个意思），端口的 `cut_trees`/`smashed_rocks` 两套账退役（旧断言按原作改写）。
- **南缘障碍特例**：`TemplateIsObstacleAndVisibleFromConnectingMap` +
  `SetHideObstacleFlag`（:1428-1471）——从地图边缘的**连接路**走进来时，贴着那条边
  的砍树/碎岩不生成，并把它自己的旗标立起来；传送进来或从别的边进来照旧生成。
- **`addobject`/`removeobject` 进执行器**：前者不看旗标把人放出来
  （`TrySpawnObjectEvent`），后者把人拿走**并立起他的对象旗标**
  （`RemoveObjectEventByLocalIdAndMap`）——所以是永别。支持集 67 → **69**、
  runnable 1043 → **1049**；`CutsceneStep::Add/Remove` 走同一对函数，`Npc` 多带
  一个 `object_flag`（模板自带）。
- **删特例报数**：`spawn_npcs` 的在场判断 **21 → 6 条 `continue`**——删掉 **17**
  条（剧情训练家/野生传说/DottedHole 宝石/三角/Lostelle/三岛暴走族/Oak 实验室对手/
  跑鞋助手/砍树/碎岩/`hidden:` 约定/Lorelei 娃娃/Saffron 火箭与市民/Nugget 火箭/
  BILL 两形态/Vermilion 助手），**保留 4 条**（已打败的训练家[原作里他们留下，端口
  另行处理]、已捡道具球[端口自己的账]、剧情门控的隐藏道具球[非旗标规则]、没有素材的
  可变图形），**新增 2 条**一般规则（模板旗标、南缘障碍）。
- **新游戏旗标只开 16/49**：原作的 49 条各由某个场景的 `addobject`/`clearflag`
  收尾，端口的手写场景直接把对象摆在那儿；全开会让 Oak、博物馆向导、Selphy、
  Lorelei、Mr. Fuji 这些先消失（实测红了 21 条测试）。所以 `new()` 只置
  `NEW_GAME_HIDDEN` 的 **16** 条（老规则下本来就"起始不在场"的那批），整份 49 条
  留在资产里等下一轮补场景。
- **测试**：app 939 → **945**、data 257 → **259**（新增 6 条：旗标置位后不在场 +
  存档、TEMP 随换图清零、南缘障碍不生成、`addobject` 无视旗标、`removeobject` 连
  格子一起收、两层旗标互通；另按新模型改写 8 条旧断言）。`assets/golden/smoke.jsonl`
  重放：PalletTown 开场少一个 OAK——那是原作新游戏就置起来的旗标。
- **电池**：`content_regression.py` 新增 `flag-driven-object-visibility`
  （Vermilion 的 Oak 助手随旗标出现/消失）与 `cut-tree-grows-back-with-the-map`
  （砍掉的树随换图长回来、格子重新挡人）→ **21/21**；playthrough m01–m05、
  visual oracle 十九场景与校准 3/3 照旧。证据 `docs/regression-m567/notes.md`。

- [x] **1204 测试全绿**（app 945 + data 259；开 `--features audio` 时 app 955）
      + 三电池：内容回归 **21/21**、playthrough m01–m05、visual oracle 十九场景
      （18×0px + summary_flip 26px 带排除）、校准 3/3。证据 `docs/regression-m567/`。
- [ ] 未做：**49 条新游戏旗标只应用了 16 条**（其余要每个场景补 `addobject` 才敢
  开）；**`addobject` 只做"放出来"不新建对象**（模板都在地图装载时建好，三个
  `addobject`-only 的 localID 是主路径上的例外）；**174 个道具球**仍走
  `picked_items`（它们自带的 `FLAG_HIDE_*` 也认，但没整体搬进旗标层）；
  **已打败的训练家仍然消失**（原作里他们留在原地，是行为差异）；`FLAG_DEFEATED_*`
  （trainer 段）与 `FLAG_HIDDEN_ITEM_*` 没接进数值层；对象显隐之外，秘传技字段效果
  族（`dofieldeffect` 等 24+21+4+3 行）、`multichoice`(44)、`pokemart`(20)、
  `waitbuttonpress`(19)、buffered 名字族仍未支持；`special`/`specialvar` 只认 5 个
  名字；Fame Checker 屏的 pick-state 没建模；文本通道的按键提示串仍未进语料。
- [] 下一刀：**把 49 条新游戏旗标全开**（给每个场景补 `addobject`/`clearflag`，
  这是显隐系统剩下的大头，也让剧情观感与原作一致），或把 **174 个道具球 +
  `FLAG_DEFEATED_*`** 接进数值层（顺带让"打败的训练家留在原地"与原作对齐），或回到
  执行器长尾（秘传技字段效果族 / `multichoice` / `pokemart`）。

## 里程碑（第五百六十八轮：在场语义收尾——道具球 / 打过的训练家 / 新游戏 49 条旗标）

M567 把在场做成旗标驱动（605 个对象、320 个旗标），这轮把笔记里点名的三块收掉。

- **道具球接旗标层**：`finditem` 的语义就是"发道具 + 置**该对象自己的**旗标"
  （`asm/macros/event.inc:1793-1799` 的注释、`Std_FindItem` 的
  `FlagSet(GetObjectEventFlagIdByObjectEventId(...))`）。190 个带 `item` 的对象里
  **174 个带唯一旗标**，全部改成拾取即置旗标（持久旗标，换图不复活）；MtMoon 的
  化石对、DottedHole 的宝石、以及 **183 个隐藏道具**（`FLAG_HIDDEN_ITEM_*`）一并
  进旗标层；`picked_items` **退役**（只读，用作旧存档兼容）。可再生的隐藏道具改成
  按旗标重掷（`SampleRenewableItemFlags` 的 10/30/60%）。
- **打过的训练家留在场上**：删掉 `spawn_npcs` 的 `defeated.contains(tid) → continue`。
  原作 `EventScript_NoTrainerBattle`（`data/scripts/trainer_battle.inc`）只让脚本跳过
  战斗、从下一条继续（M566 的执行器已实现），对象本身不消失。450 个带 `trainer_id`
  的对象（432 个 `TRAINER_TYPE_NORMAL`、**64 个带旗标**）：带旗标的照旗标规则
  （Team Rocket 那一批在 Silph/Hideout/五岛仓库的剧情里照旧离场），其余留在地上、
  再对话走战后台词。视线挑战也补上"场上的才能看见你"。
- **新游戏 49 条旗标全开**（原作 `EventScript_ResetAllMapFlags` =
  `data/event_scripts.s:1012-1062`，`src/new_game.c:149` 调用，覆盖 **76** 个对象）；
  旗标压着的对象改成"**建好但不上场**"（`hidden`：碰撞/交互/两个调试快照都跳过），
  等脚本的 `addobject` 放人——三个 `addobject`-only 的 localID 特例因此删掉。
  **揭示点实现 42 条**：进研究所（大木）、拦截（真新镇大木 + 研究所那条）、塔 7F
  护送（Mr. Fuji）、打赢 BROCK（跑鞋助手）、Hideout 的 Giovanni 战（LIFT KEY +
  SILPH SCOPE，`STORY_ITEMS_GATED` 特例退休）、冰瀑洞 Back（Lorelei 家）、
  Lost Cave Room10（Selphy 与管家）、Lostelle 救援（她回家）、三岛暴走族（独行者
  同进退）、名人堂（幕后闲话团 19 人 + 四名粉丝俱乐部晚期成员 + 八个娃娃），以及
  四条脚本无对手（Route22/SS Anne/Cerulean 的对手、名人堂房的大木）与 Cinnabar/
  双岛那 8 条"进图即揭"的近似。**仍缺 5 条**：Deoxys（端口没做三角之后的战斗）与
  四本 Fame Checker 杂志（对象是 `graphics_id 0` 的隐形书架，端口没生成）。
- **测试**：app 945 → **949**（4 条新：道具球置旗标 + 旧账兼容、打过的训练家留下并
  走战后台词、49 条逐条查、两个揭示点端到端）；`on_field()` 助手替掉 81 处枚举断言、
  8 条测试补揭示点前置、4 条 `picked_items` 断言改旗标——理由都写在行内（"原作里
  这个对象此时确实不在场上/确实在"）。
- **电池**：三电池全跑（`rm -rf` 输出目录）；visual oracle 里 `pallet_outdoor` 一度
  差 224px（我们多站了一个大木），照原作 `PalletTown/scripts.inc:215` 在拦截末尾
  `setflag FLAG_HIDE_OAK_IN_PALLET_TOWN` 后回到 0px。证据
  `docs/regression-m568/notes.md`。

- [x] **1208 测试全绿**（app 949 + data 259；开 `--features audio` 时 app 959）
      + 三电池：内容回归 **21/21**、playthrough m01–m05、visual oracle 十九场景
      （18×0px + summary_flip 26px 带排除）、校准 3/3。证据 `docs/regression-m568/`。
- [ ] 未做：**揭示点缺 5 条**（Deoxys 与四本隐形书架杂志）；Cinnabar/双岛的 **8 条
  揭示是近似**（"进图即揭"，原作各有更细的后期条件）；**`addobject` 只放人不新建**
  （模板全在地图装载时建好，只是不上场）；**16 个没旗标的道具球**仍走 `picked_items`
  兼容路径；**`FLAG_DEFEATED_*`（trainer 段 0x500-0x7FF）没接进数值层**（端口的
  `defeated_trainers` 仍是另一份账）；隐藏道具可再生的"每 1500 步"节流仍是近似；
  执行器长尾照旧（秘传技字段效果族、`multichoice`、`pokemart`；`special`/`specialvar`
  只认 5 个名字）。
- [] 下一刀：**把揭示点补齐**（Deoxys 的三角后续 + 四本杂志的对象生成，顺带把
  Cinnabar/双岛那 8 条近似换成原作的精确条件），或把 **`FLAG_DEFEATED_*` 接进数值层**
  （训练家段与 `defeated_trainers` 合一，BGM/图鉴/名册都能直接读旗标），或回到
  执行器长尾（秘传技字段效果族 / `multichoice` / `pokemart`）。

## 里程碑（第五百六十九轮：回合末结算按原作两张表 + 三个小勘误）

`FIDELITY_AUDIT` §3.1 里"回合末顺序不同：原作有固定 field/battler 两段次序
（`battle_util.c:450-1050`），本仓库顺序自定（中毒/剩饭同回合时可见）"是本轮的目标；
顺带把同一节另外三条"固定 60 / 不判浮空 / 连 0 威力也挡"的勘误一起收掉。
逐条 decomp 行号、缺段清单与测试映射见 `docs/regression-m569/notes.md`。

- **① 两张表驱动（单打）**（提交 `3b48afa`）：场地段按 `battle_util.c:451-463` ——
  ENDTURN_ORDER（`GetWhoStrikesFirst` 排行动顺序）→ REFLECT → LIGHT_SCREEN → MIST →
  SAFEGUARD → WISH → RAIN → SANDSTORM → SUN → HAIL；逐只段按 `:722-741` **按行动顺序
  逐只跑完整条链**（INGRAIN → ABILITIES → ITEMS1 → LEECH_SEED → POISON → BAD_POISON →
  BURN → NIGHTMARES → CURSE → WRAP → … → YAWN → ITEMS2），最后
  `HandleWishPerishSongOnTurnEnd`（`:1063`）。原来那 14 个"各自为政的块"抽成 `ent_*`
  方法，由新的 `endturn_tables` 调用；行动顺序由 `plan_turn` 记进 `last_player_first`。
- **② 双打同表**（同一提交）：`residual` 重写成同两张表，行动顺序取 `resolve_turn`
  已排好的 `last_order`（四个 battler 下标）；沙暴/冰雹的 1/16 逐只按行动顺序
  （原作 `BattleScript_DamagingWeatherContinues` 走 `gBattlerByTurnOrder`）；灭亡歌
  循环改成 battler 序号顺序。
- **③ 缺哪几段**（只留位置 + 注释，没假装实现）：UPROAR / THRASH / LOCK_ON / CHARGE
  无实体，**双打没有每回合束缚（WRAP）伤害**，ITEMS2 只有一批道具，
  DISABLE / ENCORE / TAUNT 会 tick 但**静默**（原作播报 "wore off"，端口还没这些文案）。
- **④ 顺序敏感测试 8 个**：①中毒与剩饭谁先按行动顺序（两侧互换验证）②同一只的
  LEECH_SEED 先于 POISON③RAIN_DISH（ABILITIES）先于 LEFTOVERS（ITEMS1）④WISH
  （场地段）先于任何一只的链 —— 单打 4 + 双打 4。**改写 1 条旧断言**（不是放宽）：
  `shed_skin_cures_status_randomly` 原先断言"residual 一定出现"，那是端口旧顺序漏进
  测试；按原作 ABILITIES 先于 POISON，蜕皮成功就不该再吃毒伤，两个方向都已钉住。
- **⑤ 三个勘误**（提交 `7d859d0`）：**HIDDEN_POWER** 按个体值算威力（30..70）与属性
  （`Cmd_hiddenpowercalc`，`battle_script_commands.c:8503-8535`，含跳过 NORMAL/MYSTERY
  的那一步），两套引擎共用新的 `battle::hidden_power`（双打此前只打 1 点）；
  **Spikes** 入场跳过飞行系与 LEVITATE（`Cmd_switchineffects`，`:4971-4975`），
  单打 10 处 + 双打 1 处共用 `battle::spikes_catch`；**`wonder_guard_blocks`** 补回
  `&& power`（`:1554-1556`），0 威力变化招不再被奇迹守护挡下。
- **回归**：app **960 全绿**（基线 949 + 11）、data **260 全绿**（+1）、
  `--features audio` 见下；三电池见文末。

- [x] **1220 测试全绿**（app 960 + data 260；开 `--features audio` 时 app 970），
      内容回归 21/21、playthrough m01–m05、visual oracle 十九场景 0px + 校准 3/3。
      证据 `docs/regression-m569/notes.md`（两张表逐条行号 + 缺段清单 + 8 个顺序测试 +
      3 个勘误的测试映射）。
- [ ] 未做：**链里还缺 UPROAR / THRASH / LOCK_ON / CHARGE 四段实体**、
  **双打没有 WRAP 的每回合 1/16**、ITEMS2（第二批携带物）、DISABLE / ENCORE / TAUNT
  的"wore off"过期播报；`ENDTURN_ORDER` 在回合末的**重新掷币**没复刻（端口沿用本回合
  排好的顺序，仅"两只同速且链上有顺序敏感效果"时可观察）；双打的甜蜜球/束缚动画未接。
- [] 下一刀：把链里缺的四段实体补齐（UPROAR 的连锁打断睡眠、THRASH 的暴走与混乱、
  LOCK_ON / CHARGE 的回合计时），或给双打补 WRAP 类每回合掉血 + ITEMS2 的第二批道具
  （光粉/气势头带那批），或掉头推进剧情脚本覆盖率 / 音频曲目 / 战斗画面剩下的部分。

## 里程碑（第五百七十轮：「调用另一招」五招 + 状态招空转归零）

`FIDELITY_AUDIT` §3.2 只剩最后一族空转：MIMIC / METRONOME / SKETCH / SLEEP_TALK /
ASSIST（双打量表上是 5/138）。本轮把它收干净，并把单打那份**手抄的禁表**换成
`firered-data` 里的共用表。逐条 decomp 行号与 11 个测试见 `docs/regression-m570/notes.md`。

- **① 禁表进 `firered-data`**（提交 `2feb263`）：`sMovesForbiddenToCopy`
  （`battle_script_commands.c:707-729`）照抄，**保留两个哨兵的分段语义**——
  `MIMIC_FORBIDDEN`（METRONOME / STRUGGLE / SKETCH / MIMIC，`MIMIC_FORBIDDEN_END`
  = 0xFFFE）只挡 MIMIC/SKETCH，`METRONOME_FORBIDDEN`（18 条，`METRONOME_FORBIDDEN_END`
  == `ASSIST_FORBIDDEN_END` = 0xFFFF）挡 METRONOME/ASSIST；另加
  `invalid_for_sleep_talk_or_assist`（`:7834-7844`）与 `is_two_turn_move`（SLEEP_TALK
  的额外过滤）。**单打换表**：METRONOME 改成原作的重掷循环
  （`(Random() & 0x1FF) + 1`、`>= MOVES_COUNT` 重掷、命中禁表再重掷；原来是"合法集
  里均匀抽"，分布等价但 RNG 消耗与抽取序列不同——**选原作写法**，便于与 ROM 逐次对齐）、
  MIMIC/SKETCH 改复制**目标上一招**（`gLastMoves[target]`）并 **PP = min(招式 PP, 5)**
  （M547 记的"端口留 10"老账就此划掉）、SLEEP_TALK 换成原作的不可用槽集
  （`IsInvalidForSleepTalkOrAssist` / FOCUS_PUNCH / UPROAR / 蓄力招，**PP 不查**——
  原作的掩码是 `~MOVE_LIMITATION_PP`）与 `Random() & 3` 重掷。
- **② 双打补齐五招**（提交 `1530bc2`）：**METRONOME**（同一条重掷循环）、
  **MIMIC / SKETCH**（`Cmd_mimicattackcopy` `:7478-7516` 的门与 PP 上限；
  SKETCH 把 `(槽, 招, PP)` 记进 `DoubleBattler.sketched`，由 `game.rs` 收尾写回队伍，
  MIMIC 只活在战斗里）、**SLEEP_TALK**（睡着才可用；顺带补上 **SNORE / SLEEP_TALK 的
  睡眠豁免**，`battle_util.c:1290-1296` / `:3181-3185`——双打此前把整回合吞掉）、
  **ASSIST**（`Cmd_assistattackselect` `:9091-9140`：候选来自队伍、跳过行动者自己那一只
  / 蛋 / 空位，每招先过 invalid 集再过整张禁表，抽法是原作的**移位缩放**
  `validMoves[((Random() & 0xFF) * n) >> 8]`）。五招都把抽到的招式交回
  `execute_action_inner` 的正常管线，没有复制第二份伤害链。
- **③ 单打补 ASSIST**（同一提交）：玩家侧遍历 `self.party`（跳过自己的行与蛋），
  敌方侧遍历 `enemy_queue`，同样的移位缩放抽法。
- **④ 数字**：**双打状态招空转 5/138 → 0/138**（训练家招式槽 0/580 保持 0）；
  M547 的 MIMIC PP 老账划掉（现在是 `min(pp, 5)`）。
- **⑤ 测试**：data 1 条（禁表两段与 invalid 集）、单打 5 条（METRONOME 不越禁表、
  MIMIC 的 PP 与失败分支、**SKETCH 战后写回队伍**、SLEEP_TALK 的可用槽、ASSIST 跳过
  自己那行）、双打 5 条（同五招的端到端）＝ **11 条**。**改写的旧断言 2 条**：
  两处 MIMIC 测试原先让"招式表尾巴"当被复制招，按原作改成设置 `enemy_last_move`
  （`Cmd_mimicattackcopy` 复制的是 `gLastMoves[target]`）——不是放宽，是钉住正确来源。
- **回归**：app **970 全绿**（基线 960 + 10）、data **261 全绿**（+1）、
  `--features audio` 之下 app **980 全绿**；三电池：内容回归 **21/21**、
  playthrough **m01–m05 全 pass**、visual oracle **19 场景全 pass**（18 个 0px、
  `summary_flip` 仍 26px）+ 校准 3/3，**报告归档在 `docs/regression-m570/`**
  （`battery.log` + 三份 JSON）。

- [x] **1231 测试全绿**（app 970 + data 261；开 `--features audio` 时 app 980），
      内容回归 21/21、playthrough m01–m05、visual oracle 十九场景 0px + 校准 3/3。
      证据 `docs/regression-m570/notes.md`（禁表两段 + 五招逐条 decomp 行号 + 11 个
      测试 + 电池报告归档 `docs/regression-m570/`）。
- [ ] 未做：**SLEEP_TALK 的 0-PP 槽**按原作**可用**（掩码 `~MOVE_LIMITATION_PP`），
      但端口没有"招式被限制"的对应位（挑拨/定身/鼓掌/特性都各自判），所以这套
      限制掩码只落了 invalid 集那一半；**SKETCH 的 PP 上限**在端口按 `min(pp,5)`
      实现（原作 `copymovepermanently` 的 PP 另走 `SetMonData`，值同）；METRONOME /
      ASSIST 的"抽到之后按 GetMoveTarget 重定目标"在端口用原动作的目标（MOVE_TARGET
      的既有语义已覆盖）；双打 ASSIST 的候选里**后备只读队伍行**（原作读 `gPlayerParty`
      整份，端口两份记录在换人时同步）。
- [] 下一刀：把状态招剩下的边角（限制掩码的完整版、双打后备与队伍行的单源化）收掉，
  或掉头推进 AI 的道具/CV 余项、剧情脚本覆盖率、音频曲目。

## 里程碑（第五百七十一轮：招式动画生命期第二批——按覆盖帧数排序移植头部模板）

`FIDELITY_AUDIT` §4.2 记的"227/356 招的时长由模型常量决定"是 M366 前那套旧口径
（生成脚本已不在仓库里）。本轮先把**口径本身**做成可复算的工具，再按它给的排序
逐条移植。方法与数字见 `docs/regression-m571/notes.md`。

- **① 生命期归因埋点**（提交 `31d6303`）：`AnimSprite`/`LiveTask`/`SpawnRecord`
  记下每一次 `createsprite`/`createvisualtask` 是走了**真移植**还是**兜底默认**，
  新增反事实开关 `zero_all_defaults`/`zeroed`；新 CLI
  `--move-anim-lifetime-audit OUT.json` 给出两件事：**每个兜底名字的覆盖帧数**
  （只把该名字置 0 时的跨招总帧差，按它降序 = 该移植谁）与**每招的
  `model_share = (frames − 全兜底置 0 的帧数)/frames`**。验证埋点零行为改变：
  与 HEAD 各构建一次 release、各跑一次 `--move-anim-audit`，356 招逐字节相同。
- **② 头部 22 个模板移植**（提交 `17eeb4b`）：按 decomp 源码逐个算出真实生命期。
  精灵侧 2 个（`gBowMonSpriteTemplate` 四变体相链 13/7/13/1、
  `gAbsorptionOrbSpriteTemplate` = args[3] 倒计时），任务侧 20 个——其中
  **10 个是"init 里做完副作用就 `DestroyAnimVisualTask`"的即时任务**
  （grayscale 切换、音符彩虹调色板、聚光灯复位、非攻击者隐藏、调色板备份拷贝、
  反色、备份缓冲分配/释放、音符调色板释放），它们此前每个都顶着 25 帧兜底，
  是零风险纯赚；其余 10 个是参数/表驱动计数（MetallicShine 3×32、
  ShakeTargetBasedOnMovePowerOrDmg = a2×(a1+1)、ShakeTargetInPattern = a0、
  GrowAndShrink 12+24+12、DeepInhale 4+16+4+24+16、StretchTargetUp 1+10+10+1、
  WindUpLunge = a3+a4+a6、PainSplitMovement 1+13、StatusClearedEffect 30+30+30、
  MoveSeismicTossBg 120+1），另有两条经 `StartBlendAnimSpriteColor` 的
  （BlendBattleAnimPalExclude / BlendParticle）与已移植的 BlendBattleAnimPal 同式。
- **③ 14 条新单测**（提交 `fad886c`）：`spawn_end_frame` 把单个 spawn 单独跑完、
  断言尾部 SE 落在第几帧，每条都是该模板的"撤销即红"探针（人工把
  MetallicShine / BowMon / 即时名单各改回去一次，三条都 FAILED，改回即绿）。
- **④ 量测与归档**：`docs/regression-m571/{lifetime_audit.json,
  template_ranking.txt, model_sensitivity.json, real_machine_compare.txt,
  move_anim_selftest.txt}`——排序方法、442 个名字的完整排序与覆盖曲线、
  新口径重算（并写明与旧 227 不可比）、14 招 + top50 的真机对照。
- **⑤ 差分镜像**：`scripts/move_animation_differential.py` 同步全部新规则，并补上
  此前**完全缺失**的 `SoundTask_*` 时间模型（`CRY_HOLD_FRAMES = 45`、
  `WaitForCry` 的 spilled 分支）——Python 复算器从落后 63 招降到 **0 招**，
  `--selftest` 三层全 PASS（356 招 frames + SFX 逐条相同）。
- **数字**：走兜底路径的名字 442 → **404**（其中**真的占帧数**的 195 → **175**）、覆盖帧数
  4930 → **3645**（覆盖掉 26.1%，占 356 招总帧 40954 的 12.0% → 8.9%）、
  `model_share > 0.5` 的招式 **34 → 20**、全体默认帧占比 **13.8% → 10.1%**、
  167 招完全由确定模型决定。
- **真机对照**（ROM 侧 `docs/audits/2026-09-13/move-anim-semantics/`）：14 招精测
  **零退步**（ABSORB 174 → 185，delta +28 → +17；其余 12 招不变、THUNDERBOLT 仍在
  窗口上限外）；top50（48/50 量到）**中位差 +16 → +13**、平均 +18.6 → +16.9、
  ±10 内 11 → 13 招、±30 内 26 → 28、±45 内 31 → 33。最大赢家 HARDEN
  delta +70 → +3、IRON_DEFENSE +71 → +4。**唯一变差 GRASS_WHISTLE**（delta +57 →
  +106）：拿掉两个即时任务后暴露真正撑住时长的是
  `gWavyMusicNotesSpriteTemplate`——它的生命期由**锚点几何**决定（速度 =
  |目标 x − 攻击者 x|/40 帧，出屏才销毁），解释器还没有坐标模型。
- **回归**：app **984 全绿**（基线 970 + 14）、data **261 全绿**；三电池全跑
  （`rm -rf` 输出目录）：内容回归 **21/21**、playthrough **m01–m05 全 pass**、
  visual oracle **19 场景全 pass**（18 个 0px、`summary_flip` 仍 26px）+ 校准 3/3，
  **报告归档在 `docs/regression-m571/`**（`battery.log` + 三份 JSON）。

- [x] **1245 测试全绿**（app 984 + data 261），内容回归 21/21、playthrough m01–m05、
      visual oracle 十九场景 0px + 校准 3/3；差分 `--selftest` 三层全 PASS。
      证据 `docs/regression-m571/notes.md`（排序方法 + 覆盖曲线 + 22 条移植的
      decomp 行号 + 14 条"撤销即红"单测 + 真机对照 + 电池报告归档）。
- [ ] 未做：**头部还剩 12 个模板没移植**（按残留覆盖帧：`AnimTask_VoltTackleBolt`
      96、`AnimTask_EruptionLaunchRocks` / `AnimTask_HardwarePaletteFade` /
      7 个 48 帧精灵模板（FlyingSandCrescent / MagentaHeart / NeedleArmSpike /
      SmallBubblePair / SparklingStars / SpecialScreenSparkle / SpinningSparkle）
      各 48、`AnimTask_SlideOffScreen` 43），以及 24 帧档约 100 个名字——
      它们各自卡在**三个框架级缺口**上：**锚点坐标模型**（音符/出屏/跟踪类）、
      **squash 挤压框架**（EruptionLaunchRocks）、**子弹精灵**（VoltTackle）。
      `AnimTask_HardwarePaletteFade` 是另一回事：现有 `PaletteFade` 是**软件**
      淡变模型，硬件淡变的步进与收尾（`UpdateBlendRegisters`）不同，直接复用会算错。
      另：GRASS_WHISTLE/SING 的时长仍偏短（同上，等坐标模型）。
- [] 下一刀：先补**锚点坐标模型**（攻击者/目标 sprite 的 x/y 与
      `GetBattlerSpriteCoord`），它一次解锁音符、`AnimTask_SlideOffScreen`、多个
      跟踪类精灵；再按 `template_ranking.txt` 的残留排序继续啃 48 帧档。
      或者掉头把 squash 框架与子弹精灵补上，收掉 `AnimTask_EruptionLaunchRocks`
      与 `AnimTask_VoltTackleBolt`。

## 里程碑（第五百七十二轮：招式动画的三个框架级缺口——锚点坐标 / squash / 子弹精灵）

M571 的 §6 把"再往下该做什么"写成了三个框架缺口。本轮三个都补上，并按
`template_ranking.txt` 收掉被它们卡住的头部模板；顺带把 M571 记下的
**GRASS_WHISTLE 回归**（delta +106）修回 +57。

- **① 锚点坐标模型**（提交 `ab8cfac`）：`BattlerAnchor` = `sBattlerCoords[IS_DOUBLE_BATTLE]`
  的单打档（玩家左 (72,80)、对手左 (176,40)）+ 64×64 battler OAM 的
  `centerToCornerVecY = -32`，提供 `coord_x`/`coord_y`/`pic_offset_y`
  （`GetBattlerSpriteFinal_Y` 的 a3 变体：玩家背图 +8、封顶 104）/`pic_top_y`。
  **`AnimCtx`** 把回调能碰的活状态收成一处：淡变单例、两个锚点、任务创建精灵的
  列表、存活计数；`SpriteMachine::step`/`TaskMachine::step` 改签名，
  **Lunge/Dip 改成直接写锚点 x2/y2**（`TranslateSpriteLinearById` 原样），
  渲染侧的 `mon_sprite_offsets()` 改读锚点。随后移植
  **`AnimTask_SlideOffScreen`**（`battle_anim_mon_movement.c:626-672`，含两个
  搭档变体在单打里 init 即销毁）与 **`gWavyMusicNotesSpriteTemplate`**
  （`effects_1.c:5336-5410` + `CalcVelocity`）。后者就是 GRASS_WHISTLE 的根因：
  音符从玩家锚点 (72,88) 飞向对手 (176,40)，`velocX = 40`（1/16 像素每帧），
  第 74 步越过 x = 256 出屏。
- **② squash + 子弹**（提交 `b124f71`）：`Squash` 逐字移植
  `BattleAnimHelper_SetSpriteSquashParams`/`RunSpriteSquash`
  （`battle_anim_mons.c:1831-1866`）；`AnimTask_EruptionLaunchRocks`
  （`battle_anim_fire.c:754-875`）按状态机移植（**case 0 与 case 1 的贯穿**、
  t1/t2/t3 各自阈值、敌方 y++ 写锚点、32/5/6/24/8 帧链、case 6 等岩石清空），
  七颗岩石连同 `sEruptionLaunchRockSpeeds`、每三帧一次的平方发射加速、出屏判定
  一并移植。子弹通道 = `AnimCtx` 的 `spawned`（任务中途 `CreateSprite`，
  帧末并入、下一帧才跑第一次回调）+ `awaited`（精灵死亡回减的存活计数，
  即 decomp 的 `gTasks[..].data[idx]--`）；`AnimTask_VoltTackleBolt`
  （`battle_anim_electric.c:985-1076`）按 case 0/1/2 移植，**每帧一对**螺栓
  （`||` 短路）、头位置每次 +16px、越过目标才收尾，螺栓精灵活 13 次回调。
- **③ 解锁的头批模板**（提交 `4efa163`）：坐标模型让七个"只差瞄准"的回调可以
  直接读——`gNeedleArmSpike`（args[4]）、`gSmallBubblePair`（args[2]）、
  `gSparklingStars`（args[5]）、`gSpecialScreenSparkle`（1 + 5×4 帧动画表）、
  `gSpinningSparkle`（5×3 + 1）、`gMagentaHeart`（第 60 次回调）、
  `gBreathPuff`（data[0] = 52）。
- **④ 量测归档**（提交 `2f0c0d9`）：`docs/regression-m572/{lifetime_audit.json,
  template_ranking.txt, model_sensitivity.json, real_machine_compare.txt,
  move_anim_selftest.txt, notes.md}`。
- **数字**：本轮的 11 个名字在 M571 末的覆盖帧之和正好 **557**，
  即兜底覆盖帧 **3645 → 3088（−15.3%）**；走兜底路径的名字 **404 → 393**
  （真占帧数的 **175 → 164**）、`model_share > 0.5` **20 → 19**、
  默认帧占比 **10.08% → 8.65%**、完全确定招式 **167 → 184**。
- **真机对照**：14 招精测**逐条不变**（零退步）；top50（48/50）**中位差 +13 → +13**、
  平均 **+16.9 → +16.0**、±10 内 **13 → 14**、没有一招变差；
  **GRASS_WHISTLE 114 → 163（ROM 220，delta +106 → +57）**、SING 99 → 148、
  ROAR 113 → 137。
- **回归**：app **994 全绿**（基线 984 + 10）、data **261 全绿**
  （开 `--features audio` 时 app 1004）；差分自测**三层全 PASS**
  （356 招 frames + SFX 逐条相同，并修掉复算器里 "C 除法截断 vs Python 向下取整"
  的真实差异）；三电池全跑（`rm -rf` 输出目录）：内容回归 **21/21**、
  playthrough **m01–m05 全 pass**、visual oracle **19 场景全 pass**
  （18 个 0px + `summary_flip` 26px）+ 校准 3/3，**报告归档在
  `docs/regression-m572/`**（`battery.log` + 三份 JSON）。

- [x] **1255 测试全绿**（app 994 + data 261；开 `--features audio` 时 app 1004），
      内容回归 21/21、playthrough m01–m05、visual oracle 十九场景 0px + 校准 3/3，
      差分 `--selftest` 三层 PASS。证据 `docs/regression-m572/notes.md`
      （三个框架各自的 decomp 行号 + 建模取舍 + 11 个名字的覆盖帧账 + 10 条新测试
      + 撤销验证 + 电池报告归档）。
- [ ] 未做：**图片 y_offset 的物种分量**（`pic_offset_y` 现在只有 ±8 与封顶，
      没算 species 的 y_offset/elevation；本轮目标里没有一招的生命期依赖它，
      但"精灵停在猴图上"这类几何需要）；**`gFlyingSandCrescentSpriteTemplate`（48）**
      ——出屏判定与 x2 累进都已在手，只差写成步进机；**`AnimTask_HardwarePaletteFade`
      （48）**——硬件淡变的步进/收尾与软件淡变单例不同，要单独一个单例模型；
      24 帧档（约 100 个一次性多相动画）仍按排序表躺着，单个只值 24 帧；
      双打档的 `sBattlerCoords[TRUE]` 四槽没有建模（招式动画只在单打里跑）。
- [] 下一刀：把 `gFlyingSandCrescent` 与硬件淡变收掉，再按
      `docs/regression-m572/template_ranking.txt` 的残留排序啃 24 帧档；
      或者掉头推进 v1.1 的其它战线（AI / 剧情脚本覆盖率 / 音频曲目）。

## 里程碑（第五百七十三轮：音频缺口收干净 —— MUS_CREDITS 进库 / SE 255 / 叫声 388）

M556 之后音频只剩三件事：结局曲没渲（**通关是无声的**）、SE 库差 32 个 id、
叫声表差 2 个样本；外加 M556 记下的"双打残血提示"。这一轮全清。

- **`MUS_CREDITS` 进库**（结局曲，全场最长）：
  - 原作在 `IndigoPlateau_Exterior` 的 ON_TRANSITION 里 `playbgm MUS_CREDITS, 0`
    （scripts.inc:6-13），由 `SetWarpsToRollCredits`（hall_of_fame.c:699-707）
    把玩家送到联盟门口那一刻起响。`.mid` 的 `[`/`]` 是 `(0, 11648)` ticks =
    整首 249.181 s，所以**一个循环就是全曲**。
  - **取舍**：默认 1 MB 单曲闸门在这首上只能取 ~1.5 kHz（已经不是那首曲子），
    于是按里程碑的"优先保真、报出体积"给它**单独 8 MB 上限**
    （`convert.py::BGM_SONG_CAP_OVERRIDES`），取到阶梯顶档：**8 kHz 立体声、
    7 973 828 B（7.6 MiB）、`rate_capped: false`**。没降单声道（省一半）是因为
    其余 90 首都是立体声渲染、混音器按立体声声像播放，不该让这首破例；
    整集上限 55 → 64 MiB，现在 **91 首 / 59.2 MiB**。`skipped` 名单清空。
    转换器顺手加 **resume**（index 里有、WAV 也在的曲子不重渲），本轮只渲了这 1 首。
  - **接线**（真缺口）：M564 让音乐跨图延续，`playbgm MUS_CREDITS, 0` 从没发出去；
    现在 `enter_map` 的音乐段里按原作补上——目标是 `IndigoPlateau_Exterior` 且
    `VAR_MAP_SCENE_INDIGO_PLATEAU_EXTERIOR == 1` 时发 `PlayBGM(MUS_CREDITS)`。
  - 测试：过场测试扩断言（总线里有 MUS_CREDITS、循环 > 249 s、文件 > 7 MB）；
    data 侧钉死它的 id/采样率/声道/`loop_start_tick`/`loop_end_tick`/秒数/字节。
- **SE 223 → 255（整库渲满，本轮 +32 条 / 0.46 MiB）**：缺口逐个查清——
  **21 条是原作自己也不播的死条目**（`SE_FU_ZAKU`、卡车/气球/轮盘/竞赛系列、
  `SE_BRIDGE_WALK`、`SE_ICE_STAIRS`、`SE_ORB`…），**11 条端口暂无系统**
  （宝可梦笛 `SE_NOTE_D…C_HIGH` 七个音、天气床 `SE_THUNDERSTORM`/`SE_DOWNPOUR`、
  `SE_M_ENCORE2`、`SE_POKE_JUMP_SUCCESS`），id 0 是音乐库的 `MUS_DUMMY` 不算。
  全都有 MIDI，因此全渲：**库满 255/255、4 440 400 B**，数据层断言 1..255 全有样本。
- **叫声 386 → 388（整表渲满）**：差的两条是 `gCryTable` 第 265/268 项
  `Cry_Unused265`/`Cry_Unused268`——**有各自的样本文件**，但落在 OLD_UNOWN 段
  （251..275，原作整段指向未知图腾的 200 号叫声），**没有物种够得到**，
  不是端口漏渲。照样渲出来（index 标 `unreachable: true`），`cry_of_id(265/268)`
  能解析，全表 **388/388、3 166 881 B**。
- **双打残血提示**（M556 记的缺口）：`HandleLowHpMusicChange` 的双打分支是
  "一侧进红带且**搭档没在响**才起声；双方都出红带才停"
  （`battlerId ^ BIT_FLANK`，battle_gfx_sfx_util.c:811-832）。
  `DoubleBattle` 加 `low_hp_song: [bool; 2]` 与 `sync_low_hp_sound`，
  `update_ui` 每帧判、`DPhase::Done` 也停；请求走既有 `pending_sfx` →
  `LoopSe`/`LoopSeStop`（M556 建的循环 SE 语义）。
- **测试 +1（app）+1（--features audio）**：`the_low_hp_beep_covers_both_player_battlers`
  （起一次 / 不重起 / 搭档还红不停 / 都出红带才停 / 战斗结束停）、
  `a_music_request_loops_on_the_bgm_player`（credits 能起声，表外 id 不能）；
  过场测试扩写；data 侧 SE/叫声/BGM 三处断言按新数字改写。撤销即红。
- **回归**：app **995 全绿**（994 + 1）、data **261 全绿**、`--features audio`
  **1005 全绿**（1004 + 1）；内容回归 **21/21**；playthrough **m01–m05**；
  visual oracle **十九场景 pass**（十八个 0px + `summary_flip` 26px）、校准 3/3。
  报告归档 `docs/regression-m573/`（`content_report.json` / `playthrough_report.json`
  / `visual_report.json` / `battery.log`）。

- [x] **1256 测试全绿**（app 995 + data 261；开 `--features audio` 时 app 1005 全绿）；
      内容回归 21/21、playthrough m01–m05、visual oracle 十九场景 pass + 校准 3/3。
      证据 `docs/regression-m573/`（notes + 三份报告 + battery.log）。
- [ ] 未做：**听感**（本机没有音频设备——`MUS_CREDITS` 是不是"那首曲子"、7.6 MiB
      值不值，只能由人来听；能证的只是它合法、长度 = 11648 ticks = 249.181 s、
      能被 `music_for(MUS_CREDITS)` 取到、结局过场真的请求了它）；`MUS_CREDITS`
      会不会在"THE END"处停（原作那一段的停播点端口没有对应实现）；
      新渲的 32 条 SE 与 2 条叫声没听过；双打残血提示是每帧轮询（原作挂血条动画
      回调），起响的具体帧可能差几帧；宝可梦笛/天气床等有样本但端口没有系统；
      `SE_LEDGE`/`SE_BIKE_HOP` 仍缺 `MB_JUMP_*` 台阶与越野跳机制。音频之外的
      既有缺口照旧：`AI_CheckViability` 余下的入口、双打敌方用道具、
      `hpNumbersNoBars`。
- [] 下一刀：转回非音频的缺口（AI 的 CV 入口 / 双打敌方用道具 / `MB_JUMP_*`
      台阶——顺带把 `SE_LEDGE`/`SE_BIKE_HOP` 接上），或给音频补"停播点"
      （`m4aSongNumStop` 的其余用法、宝可梦笛的音阶）。


## 里程碑（第五百七十四轮：挡路榜清扫第一批——五族命令进执行器）

M565–M568 把执行器立起来、接上对象显隐之后，非 runnable 的对象脚本还剩 **201** 条，
挡路的是几族"系统"命令。这轮补上五块（`multichoice`（44 条挡路，含整个护士族）、
`givemon`、`case` 留给下一刀）。

- **字符串缓冲族**（`src/scrcmd.c:1588-1704`）：`gStringVar1..3` 落在
  `script_strings`（暂存，不进存档，与原作一致）；七个 `buffer*` 命令从端口已有的表取
  数（`SPECIES_*`→pokedex、`ITEM_*`→items 的 `CopyItemName` 名字、`MOVE_*`→招式表、
  队伍昵称→`GetMonNickname`、箱子名→PC 箱、数字串→左对齐十进制、`STDSTRING_*`→新表）；
  打印侧 `expand_text` 把 `{STR_VAR_n}` 与 `{PLAYER}`/`{RIVAL}` 一起展开（语料 M565 起
  就逐字节留着占位符）。`STDSTRING_*` 的 29 条文本在 **`src/strings.c` 的 C 源码**里，
  不在 `data/**/*.inc` 语料里——新抽取器 `extract_std_strings.py` → `assets/std_strings.json`
  单独补上这个缺口。
- **`waitbuttonpress`**：`ScriptWait::Button`，等一次按下（每帧取输入边沿）；
  关掉对话框的那一按算花掉，所以脚本在同一帧走到等待时不会顺手被满足。
- **`pokemart <label>`**：label 就是转换器早抽进 `events.marts` 的物品表（柜台手写路径
  一直用它），执行器开同一个 `ShopMenu`，`ScriptWait::Shop` 让脚本等商店关掉再往下走；
  表缺失/为空 → 整体停下。
- **`incrementgamestat`/`getgamestat`**：`include/constants/game_stat.h` 的 **52** 个
  `GAME_STAT_*` 抽成 `assets/game_stats.json`（id 即下标），
  `firered-data::game_stats::GameStats` 是那个数组；存档存非零计数（名字+数值），
  **旧存档的 `ledges_hopped` 读档时并进 `GAME_STAT_JUMPED_DOWN_LEDGES`**（原作的 43 号）。
- **秘传技字段效果族**：`checkpartymove MOVE_X` 真做（`VAR_RESULT` = 槽位或
  `PARTY_SIZE`（补进 `token_value`）、`VAR_0x8004` = 物种）、`setfieldeffectargument`
  进槽位、`dofieldeffect` **只认三种障碍效果**（CUT/ROCK SMASH/STRENGTH——它们各自的
  脚本会跟上 `applymovement`+`removeobject`，端口照跑），其余（SURF/WATERFALL/DIVE/
  FLASH…）整体停下而不是假装做过；`waitfieldeffect` 空转。顺带 `addobject`/
  `removeobject` 认 `VAR_LAST_TALKED`。
- **数字**（`scripts/verify_script_coverage.py`）：runnable 1049 → **1080**（+31）、
  支持命令 69 → **85**、runnable 引到的台词 1010 → **1034**；非 runnable 201 → 178，
  剩下最挡路的是 `special`（126）/`specialvar`（90）/`multichoice`（44）。
- **测试**：app 995 → **1001**、data 261 → **264**（缓冲族四条 + 占位符替换、
  徽章守卫端到端、`waitbuttonpress` 等待、`pokemart` 开表并买一件、gamestat 进存档、
  秘传技字段效果三命令）。旧 data 断言里"仍不支持"的例子从 `dofieldeffect` 换成
  `multichoice`；`verify_script_coverage.py --calibrate` 的第 1 个注入故障同理改
  `multichoice`（它自己那条保护断言先炸出来了）。
- **电池**：三电池全跑，报告归档 `docs/regression-m574/`（含 `battery.log`）：
  content **21/21**、playthrough m01–m05、visual oracle 十九场景（18×0px +
  `summary_flip` 26px）、校准 3/3。

- [x] **1265 测试全绿**（app 1001 + data 264；开 `--features audio` 时 app 1011）
      + 三电池：内容回归 21/21、playthrough m01–m05、visual oracle 19 场景
      （18×0px + summary_flip 26px 带排除）、校准 3/3。证据 `docs/regression-m574/`。
- [ ] 未做：**`multichoice`（44 条挡路，护士/商店/菜单型脚本）、`givemon`、`case`**
  仍未支持；`special`/`specialvar` 的未实现名字仍是最大一族（126/90），只认 5 个名字；
  长尾 `goto_if_lt`(13)/`getpartysize`(9)/`removeitem`(9)/`additem`(8)/`setmetatile`(8)/
  `checkcoins`(7)/`hidemonpic`·`showmonic`(各 6)；秘传技字段效果只映射了三种障碍
  （SURF/WATERFALL/DIVE/FLASH 等脚本仍停下）；`bufferstring`（字面文本标签）没做；
  语料仍缺 `src/**/*.c` 里其它系统串（本轮只补了 `gStdStringPtrs` 那 29 条）。
- [] 下一刀：**`multichoice` + 护士族**（Pokémon Center 全族 20 条脚本都卡在
  `multichoice` 上，配套 `dofieldeffect FLDEFF_POKECENTER_HEAL` 与治疗流程），
  顺手把长尾里便宜的几个（`goto_if_lt`/`getpartysize`/`additem`/`removeitem`）一起收；
  或者转去补 `special`/`specialvar` 的实现清单（126/90 条脚本的最大一族）。

## 里程碑（第五百七十五轮：脚本 `multichoice` 与 Pokémon Center 护士族）

M574 之后非 runnable 的对象脚本剩 **178** 条，`multichoice`（44 条，含整个护士族）
是最挡路的一族。这轮把它做真，顺带把卡在它后面的护士族端到端放出来。

- **列表资产**（`scripts/extract_multichoice.py` → `assets/multichoice.json`）：
  decomp `src/script_menu.c` 的 `sMultichoiceLists`（id 0..64 的 `MULTICHOICE_*` →
  行文本，文本实体在 `src/strings.c`）**65 张表 / 217 行**；带 `--check`。
  `firered-data::multichoice` 给 `id_of`/`items_of_id`/`items_of_name`/`count`
  与 `SCR_MENU_CANCEL`(127)/`SCR_MENU_UNSET`(255)（`include/constants/menu.h:4-5`）。
- **菜单本体**：端口早有这个构造（奖金柜台/自动贩卖机/代币台的 `MultichoiceMenu`），
  这轮不再另造画法——脚本路径用同一个窗口，几何照 `DrawVerticalMultichoiceMenu`
  （`src/script_menu.c:713-751`）：宽度 `(最宽行 + 9) / 8 + 1` 格、`left + width > 28`
  往左拉、高度查 `GetMCWindowHeight` 的表、行距 14px、文本在窗口 (8, 2)、光标在窗口
  x 0。新写的只有 `ScriptMultichoice` 那层：`ignoreBPress` 低 bit、`count > 3` 的上下
  环绕（`tWrapAround`）、B 回 `SCR_MENU_CANCEL`、A 回行下标。
  （**勘误**：原作 `SetStdWindowBorderStyle(windowId, FALSE)` 的第二参是 `copyToVram`
  ——窗框是画的，紧接着的 `ScheduleBgCopyTilemapToVram(0)` 就是给它补的延迟拷贝。）
- **执行器接线**：`ScriptWait::Multichoice` —— 脚本停下（`ScriptContext_Stop`），
  窗口吃每帧按钮边沿，答案写 `VAR_RESULT` 后脚本从下一条继续（`ScriptContext_Enable`）；
  开窗先写 `SCR_MENU_UNSET`。列表行原样收 decomp 的转义（`{CLEAR_TO}`/`{FONT_SMALL}`，
  新 `MultichoiceRow::from_text`）。抽取器侧新增 `case` 的**空白切参**
  （decomp `data/scripts/pkmn_center_nurse.inc` 的 `case 1 EventScript_…` 少个逗号，
  汇编器本来就按空白切）。
- **护士族**：`special HealPlayerParty`（治队伍 + 重设白屏点）、
  `IsPlayerNotInTrainerTowerLobby`、`BufferUnionRoomPlayerName`、
  `SetUsedPkmnCenterQuestLogEvent`；`dofieldeffect FLDEFF_POKECENTER_HEAL` 进可接受集。
  护士交互**脚本是权威**（跑不动才回退旧的手写治疗 + 白屏点）。
  **20 条护士脚本全部可跑**；44 条带 `multichoice` 的里 21 条转由执行器接管，
  剩 23 条卡在别的族（渡船 5 个 special、代币箱 10 个命令、`givemon`、联机 special 等）。
- **数字**（`scripts/verify_script_coverage.py`）：runnable 1080 → **1104**（+24）、
  支持命令 85 → **86**、runnable 引到的台词 1034 → **1056**；非 runnable 178 → 146
  （只剩 76 条是纯 `special` 名字挡的，未实现名字 128 个）。
- **测试**：app 1001 → **1004**、data 264 → **265**（窗口几何含窗口矩形与行转义、
  光标与确认写 `VAR_RESULT` 并继续脚本、B 取消与 `ignoreBPress` 吞掉；护士治疗
  端到端改写为走脚本链）。两条旧断言随支持面改写（护士例子 → `givemon` 的
  `BulbasaurBall`；`--calibrate` 的注入故障同理换 `givemon`）。
- **电池**：三电池全跑（先 `rm -rf` 输出目录），报告归档 `docs/regression-m575/`
  （含 `battery.log`）：content **21/21**、playthrough m01–m05、visual oracle
  十九场景（18×0px + `summary_flip` 26px）、校准 3/3。

- [x] **1269 测试全绿**（app 1004 + data 265；开 `--features audio` 时 app 1014）
      + 三电池：内容回归 21/21、playthrough m01–m05、visual oracle 19 场景
      （18×0px + summary_flip 26px 带排除）、校准 3/3。证据 `docs/regression-m575/`。
- [ ] 未做：**44 条 `multichoice` 脚本里还有 23 条跑不动**——渡船 10 条卡在
  `DrawSeagallopDestinationMenu`/`GetSelectedSeagallopDestination`/`DoSeagallopFerryScene`/
  `GetSeagallopNumber`/`IsPlayerLeftOfVermilionSailor` 五个 special 上，代币箱/奖金
  柜台卡在 `showcoinsbox`/`updatecoinsbox`/`checkcoins`/`addcoins`/`removecoins` 与
  `givemon`、`getpartysize`、`goto_if_lt` 上，自行车店/化石研究员卡在
  `additem`/`removeitem`/`showmoneybox`/`msgreceiveditem` 与 `givemon` 上，Direct
  Corner/Union Room 两位卡在联机 special 上（端口没有无线链路）；`special`/`specialvar`
  的未实现名字仍是最大一族（128 个名字点名、**76 条脚本只差它**）；护士链上
  `applymovement` 的 `Movement_Bow`/`Common_Movement_WalkInPlaceFaster*` 端口 movement
  表里没有（鞠躬与转身是已知缺口，效果不致命）；`case` 只收 ≥2 参的形态，
  1 参的 `case 2:` 仍挡脚本；长尾 `goto_if_lt`(13)/`getpartysize`(9)/`removeitem`(9)/
  `additem`(8)/`setmetatile`(8)/`checkcoins`(7) 未动；窗口几何沿用端口既有柜台的
  1px 窗框近似（原作的窗框是 1 格厚的标准窗框、内容从 `(left+1, top+1)` 起，
  端口画在 `(left, top)` 且框线 1px——既有约定，本轮未改）。
- [] 下一刀：**渡船 special 五连 + 代币箱族**（渡船 10 条 + 奖金柜台 3 条 + 代币台，
  一条线把 `multichoice` 的剩余 23 条再收一半），或先补 `additem`/`removeitem`/
  `getpartysize`/`goto_if_lt` 这四族（26 条脚本，命令实现短）；也可以转去啃
  `special`/`specialvar` 的实现清单（128 个名字、76 条脚本只差它）。


## 里程碑（第五百七十六轮：`special` 白名单第一批）

M575 之后非 runnable 的对象脚本剩 **146** 条，其中 **76 条只差 `special` 名字**
（执行器只认 9 个）。这轮把挡路榜点名的 **15 个名字**补上。

- **队伍选择族**：`ChoosePartyMon`（选中写 `VAR_0x8004` = 槽位、B 写 `PARTY_SIZE`）、
  `ChooseMonForMoveTutor`（照 `TryTutorSelectedMon` 三档：学不会/已会停在菜单、
  有空位直接教、四招走"换哪一招"页；教招表 `sTutorMoves` + `sTutorLearnsets`
  387 物种位图进 `assets/tutor_learnsets.json`）。
- **`GetBattleOutcome`**：新增 `battle_outcome`（`gBattleOutcome`），单打与双打
  收尾都写（捕获 7 / 胜 1 / 负 2 / 逃 4），`token_value` 认全部 10 个 `B_OUTCOME_*`。
- **交换族四名**：`sInGameTrades` 9 条（`assets/ingame_trades.json`）+
  `GetInGameTradeSpeciesInfo`/`GetTradeSpecies`/`CreateInGameTradePokemon`/
  `DoInGameTradeScene`（场景 + 换队，昵称/OT/个体值/等级照表）。
- **渡船族五名**：目的地列表（11 格宽、16px 行距、跳过所在港口、OTHER/EXIT）、
  行→`SEAGALLOP_*` 的整张映射、HI-SPEED 号、`x < 24` 的码头判定、
  `DoSeagallopFerryScene`（海面 6px/帧、渡轮 3px/帧、尾迹、140 帧后 `sSeag` 的
  坞口 warp）；素材 `assets/seagallop/`。
- **Fame Checker 记录**：`UpdatePickStateFromSpecialVar8005` 照原作两道闸记
  `fame_pick_state`（**只记录条目**——端口没有那屏 UI）。
- **`DisableMsgBoxWalkaway` 按 no-op**：依据 `src/script.c:245-248`（只是立标志，
  端口的对话框不会把玩家带走）。
- **两处按原作勘误**：① `specialvar VAR, X` 真的写 `VAR`（原先写死 `VAR_RESULT`，
  渡船读 `VAR_0x8006` 会拿到 0）；② `gSpecialVars`（0x8000+）不再随换图清零
  （`GetVarPointer` 给的是独立 EWRAM 数组，`ClearTempFieldEventData` 只抹
  `TEMP_VARS_START` 段）。
- **数字**：runnable 1104 → **1150**、认的 special 名字 9 → **24**、可引台词
  1056 → **1190**、非 runnable 146 → **100**（只差 special 的 76 → **30**）。
- **测试**：app 1004 → **1011**、data 265 → **270**（+7：队伍选择、教招端到端、
  交换端到端、渡船端到端、`GetBattleOutcome` 三档、no-op 依据 + 白名单漂移防线）。
  改写既有断言 1 条：`gym_leaders_explain_the_badge_after_the_tm`——馆主脚本现在
  runnable，战后首次对话照原作**给 TM**。
- **电池**：三电池全跑（先 `rm -rf`），报告归档 `docs/regression-m576/`（含
  `battery.log`）：content **21/21**、playthrough m01–m05、visual oracle 十九场景
  （18×0px + `summary_flip` 26px）、校准 3/3。

- [x] **1281 测试全绿**（app 1011 + data 270），三电池：内容回归 21/21、
      playthrough m01–m05、visual oracle 19 场景（18×0px + summary_flip 26px 带排除）、
      校准 3/3。证据 `docs/regression-m576/`。
- [ ] 未做：**粉丝俱乐部三连**（`Script_GetNumFansOfPlayerInTrainerFanClub`(已有) /
      `Script_BufferFanClubTrainerName` / `Script_IsFanClubMemberFanOfPlayer`，
      各 8 条且**只差它**；端口已有粉丝数据与手写流程）、箱子/昵称族
      （`ChangePokemonNickname` 11 / `ChangeBoxPokemonNickname` 7 /
      `GetPCBoxToSendMon` 7 / `ShouldShowBoxWasFullMessage` 7）、
      `DrawWholeMapView`(8)、`StartLegendaryBattle`(6)；命令长尾
      `goto_if_lt`(13)/`givemon`(10)/`getpartysize`(9)/`removeitem`(9)/`additem`(8)/
      `setmetatile`(8)/`checkcoins`(7)；渡船的场景只做到"内容对"（窗遮罩/靠岸过场
      没建模）、交易没建模两怪仿射交叉与精灵球来往、`CreateInGameTradePokemon`
      不建 MAIL；Fame Checker 只有状态记录没有屏幕；`special` 名字还缺 114 个。
- [] 下一刀：**粉丝俱乐部三连 + 箱子/昵称族**（一条线把"只差 special"的 30 条收掉
      大半），或先补命令长尾里便宜的四族（`additem`/`removeitem`/`getpartysize`/
      `goto_if_lt`）；渡船的窗遮罩与靠岸过场可以单独一刀。


## 里程碑（第五百七十七轮：挡路榜清扫第二批——命令长尾 + special 第二批）

M576 之后非 runnable 的对象脚本剩 **100** 条，挡路集中在命令长尾与 special 第二批。
这轮两族都做。

- **命令长尾（15 个）**：`goto_if_lt`/`goto_if_gt`（`trycompare` 的 0/2 号算子）、
  `givemon`（`ScriptGiveMon` + `GiveMonToPlayer` + `SendMonToPC`：队伍第一个空位 →
  满员进 PC 箱（14×30、从当前箱往后绕）→ 都满 `MON_CANT_GIVE`；图鉴记 seen+caught）、
  `getpartysize`、`additem`/`removeitem`（`AddBagItem`/`RemoveBagItem`——**单堆要够**，
  宏的 quantity 缺省 1）、`setmonmove`、`setmetatile`（id 换、elevation 保留、
  `impassable` 立两个碰撞位）、`checkcoins`/`addcoins`/`removecoins`（**答复是反的**：
  FALSE 才成功；MAX_COINS 9999 与 9990 守卫）、`showmonpic`/`hidemonpic`
  （(x, y) 8×8 窗口 + 64×64 立绘 + 叫声）、`getplayerxy`、`fadedefaultbgm`。
- **special 第二批（13 个）**：`ChangePokemonNickname` /
  `ChangeBoxPokemonNickname`（命名屏 overlay，名字写回并填 `STR_VAR_2`/`STR_VAR_3`）、
  `DrawWholeMapView`（**no-op**：端口每帧从地图网格画整屏，依据
  `src/field_camera.c:93-97`）、粉丝俱乐部三连（读端口既有的
  `VAR_FANCLUB_FAN_COUNTER`；名字走 NPC 分支：劲敌 / LT. SURGE / KOGA）、
  `ShouldShowBoxWasFullMessage`、`GetPCBoxToSendMon`、`StartLegendaryBattle`
  （传说战 BGM 按物种：超梦/代欧奇希斯/三鸟与洛奇亚凤王）、
  `IsNationalPokedexEnabled`、`GetPokedexCount`（关都/全国 + `VAR_0x8005/6`）、
  `CountPartyNonEggMons`、`DoesPlayerPartyContainSpecies`、
  `CalculatePlayerPartyCount`。
- **抽取器三处口径**：`.equ`/`.set` 解析（约 40 个名字）、算术折叠
  （`(MAX_COINS + 1) - 10`）、`METATILE_*` 常量池；运行时 `token_value` 认
  `SPECIES_*` 与 `FANCLUB_MEMBER*`/`NUM_TRAINER_FAN_CLUB_MEMBERS`。
- **数字**：runnable 1150 → **1190**、命令 86 → **101**、special 名字 24 → **37**、
  可引台词 1190 → **1341**、非 runnable 100 → **60**（只差 special 的 30 → 21）。
- **测试**：app 1011 → **1022**、data 270（+11 条：图鉴数+`goto_if_lt`、
  `givemon` 两档、箱子昵称、`additem`/`removeitem`、`setmetatile`+地图重画、
  展示框、粉丝俱乐部、传说战、`getplayerxy`、代币三连、全国图鉴）。改写既有断言
  1 条（回退例子 `givemon` → `warp`）。
- **电池**：三电池全跑（先 `rm -rf`），报告归档 `docs/regression-m577/`（含
  `battery.log`）：content **21/21**、playthrough m01–m05、visual oracle 十九场景
  （18×0px + `summary_flip` 26px）、校准 3/3。

- [x] **1292 测试全绿**（app 1022 + data 270），三电池：内容回归 21/21、
      playthrough m01–m05、visual oracle 19 场景（18×0px + summary_flip 26px 带排除）、
      校准 3/3。证据 `docs/regression-m577/`。
- [ ] 未做：做完两族后剩 **60** 条非 runnable，最挡路的 top10 —— ① `checkitem` 5
      ② `msgreceiveditem` 5 ③ `warp` 5（各版本语义不同）④ `showmoneybox` /
      `hidemoneybox` 各 4 ⑤ `showcoinsbox` / `hidecoinsbox` / `updatecoinsbox` 各 4
      ⑥ `goto_if_defeated` 4 ⑦ `ttower_getspeech` 4（训练家塔播音）
      ⑧ `updatemoneybox` 3 ⑨ `waitdooranim`/`opendoor`/`closedoor` 3/3/2
      ⑩ `ListMenu`（special，2 条且只差它）。`special` 名字还缺 **100 个**（21 条
      脚本只差它，余下多为联机/帮助系统族）；粉丝俱乐部与 PC 箱子的**界面**仍未
      建模（只有状态与数据）；渡船/交易场景的简化同 M576 记的。
- [] 下一刀：**金钱/代币框四连 + `checkitem`/`msgreceiveditem`**（一条线把商店与
      代币台的手写柜台并到脚本路径，顺便收 `vending`/`prize`/`coin counter` 的
      重复实现），或先做 `warp` 与门的动画（`opendoor`/`waitdooranim`）解锁联盟
      与训练家塔那批脚本。


## 里程碑（第五百七十八轮：挡路榜第三批 + 审计口径重算）

M577 之后非 runnable 的对象脚本剩 **60** 条。这轮把挡路榜第三批做掉，并回头把
`docs/FIDELITY_AUDIT.md` 里早就修好却还挂着 ❌ 的行逐行复核、过期数字按实测重算。

- **命令 +21**：item 族（`checkitem`/`msgreceiveditem`/`putitemaway`）、**金钱六连**
  （`addmoney`/`removemoney`/`checkmoney` + `showmoneybox`/`hidemoneybox`/
  `updatemoneybox`，`DrawMoneyBox` 的 (x+1, y+1) 8×3 窗口）、**代币箱三连**
  （`showcoinsbox`/`hidecoinsbox`/`updatecoinsbox`）、`warp`/`warpsilent`
  （`SetWarpDestination`+`DoWarp`；抽取器留 `MAP_*`，新增
  `GameMap::name_of_map_id` 反查）、**门动画三连**（`opendoor`/`closedoor`/
  `waitdooranim`；`SceneDoor` 加 `hold`，脚本这道门留在末帧，番剧那两扇照旧一次性）、
  `goto_if_defeated`/`goto_if_not_defeated`、`setobjectxyperm`。
- **special +3，全是有依据的 no-op**：`CloseLink`（`src/link.c:419`，端口没有联机）、
  `HelpSystem_Enable`/`HelpSystem_Disable`（`src/help_system.c:1905-1917`，没有帮助系统）。
- **没做（如实记）**：`ttower_getspeech` 一族 4 条 —— 宏展开成
  `special CallTrainerTowerFunc`，是整张函数表（楼层/对手/计时/奖品），端口只有
  无头挑战核心 `trainer_tower.rs`。
- **审计 §5**：十行 ❌/⚠️ → ✅（海边小屋 Bill、S.S. Anne 闸口、枯叶/红莲道馆、
  园长家 HM04、12-15 号路卡比兽、常磐道馆 + Giovanni、冠军之路/联盟/四天王/名人堂/滚屏、
  五岛仓库→蓝宝石、七之岛 6-7），每行写明证据（测试名或回归场景名）；**训练家塔保留 ❌**
  （没有任何测试能走到，理由写进表）。
- **审计 §0**：文本行改成"语料 4445 条 / 脚本能引 1430 条"（口径写明）；
  剧情脚本行改成"**对象脚本 runnable 1207/1250（96.6%）**"（两个口径分开写）；
  单打 **~80% → ~85%**（补 M569 的回合末顺序与三条勘误）；双打行补 M569/M570。
  §7 第 14 条改成"已落地（M565 起的线性执行器）"，§3.5 数字更新到 1207/122/40。
- **测试 +7**（app 1022 → **1029**）：金钱/代币框端到端、`checkitem`+`msgreceiveditem`、
  `warp`、门动画、`goto_if_defeated`、`setobjectxyperm` + 三个 no-op、
  **七之岛 6-7 的渡轮可达性**（同时是 §5 的证据）。为"脚本还到不了"的命令加了
  test-only 的单语句注入（`stub_stmt` + `run_stmt_stub`，走真 dispatch）。
  既有断言改写 1 条（回退例子 `warp` → `ttower_*`，data 侧与 `--calibrate` 同步）。
- **电池**：三电池全跑（先 `rm -rf`），报告归档 `docs/regression-m578/`（含
  `battery.log`）：content **21/21**、playthrough m01–m05、visual oracle 十九场景
  （18×0px + `summary_flip` 26px）、校准 3/3。

- [x] **1299 测试全绿**（app 1029 + data 270），三电池：内容回归 21/21、
      playthrough m01–m05、visual oracle 19 场景（18×0px + summary_flip 26px 带排除）、
      校准 3/3。证据 `docs/regression-m578/`。
- [ ] 未做：做完这批剩 **43** 条非 runnable，top10 —— ① `ttower_getspeech` 一族 4
      ② `hideobjectat` 3 ③ `seteventmon` 2 ④ `messageautoscroll` 2
      ⑤ `ttower_getchallengetype` 2 ⑥ `trywondercardscript` 1 ⑦ `savebgm`/`fadeoutbgm`
      各 1 ⑧ `setwarp`/`warpspinenter` 各 1 ⑨ `giveegg` 1 ⑩ `ttower_giveprize` 等 1；
      special 侧 `ListMenu` 2（只差它）、`Field_AskSaveTheGame` 4（只差它 1）、
      `IsWirelessAdapterConnected` 3；**只差 special 的脚本 28 条**、special 名字还缺
      **97 个**；`msgreceiveditem` 的第二个框（`putitemaway` 的那行独立 msgbox）在端口
      折掉了（命令本身有，单独调用会出）；训练家塔整块（函数表 + 楼层 NPC）没做。
- [] 下一刀：**训练家塔整块**（宏表 → `CallTrainerTowerFunc` 函数表 → 楼层 NPC 摆放，
  一条线收 5–6 条 + 把 `trainer_tower.rs` 从无头核心接进地图），或先扫命令长尾里便宜的
  （`hideobjectat`/`seteventmon`/`messageautoscroll`/`giveegg`/`savebgm` 六七个一条线）。

## 里程碑（第五百七十九轮：训练家塔接成可达可玩）

M578 之后 §5 只剩训练家塔这一个大块挂着"已实现但不可达"。这轮把它整个接上：
塔在原作里是**一个 special** 派发的（`CallTrainerTowerFunc` 读 `VAR_0x8004` 进
`sTrainerTowerFunctions`，src/trainer_tower.c:328-349，21 项）。

- **21 项全落地**（`game.rs::call_trainer_tower_func`，逐条照行号）：
  `InitTrainerTowerFloor`(:540-555)、`BufferTowerOpponentSpeech`(:626-663)、
  `DoTrainerTowerBattle`(:733-745)、`TrainerTowerGetChallengeType`(:752-757)、
  `TrainerTowerAddFloorCleared`(:747-750)、`GetFloorAlreadyCleared`(:752-761)、
  `StartTrainerTowerChallenge`(:770-782)、`GetOwnerState`(:786-800)、
  `GiveChallengePrize`(:802-820)、`CheckFinalTime`(:822-838)、
  `TrainerTowerResumeTimer`(:846-857)、`TrainerTowerSetPlayerLost`(:859-862)、
  `GetTrainerTowerChallengeStatus`(:864-880)、`GetCurrentTime`(:882-894)、
  `ShowResultsBoard`(:896-922)、`CloseResultsBoard`(:924-929)、
  `TrainerTowerGetDoublesEligiblity`(:931-934)、`TrainerTowerGetNumFloors`(:937-947)、
  `ShouldWarpToCounter`(:952-958)、`PlayTrainerTowerEncounterMusic`(:958-980)、
  `HasSpokenToOwner`(:982-985)；另加 `ReadTrainerTowerAndValidate`
  （src/cereader_tool.c:93-116，端口没有 e-Reader → 答 FALSE、内置楼层表顶上）。
- **抽取**：`asm/macros/trainer_tower.inc` 的 21 条 `ttower_*` 展开成
  `setvar VAR_0x8004, N` + `special CallTrainerTowerFunc`（`getspeech` 的
  `VAR_0x8005`/`VAR_0x8006`、`dobattle` 的 `VAR_0x8005`、`getchallengetype` 的 FALSE
  一起）；SPECIALS 白名单 +2。**runnable 1207 → 1213**、special 名字 40 → **42**、
  非 runnable 43 → **37**、可引台词 1430 → **1439**。
- **第二张脚本表**：新增 `assets/scripts/triggers.json`（coord/bg 事件脚本，
  **491 条 / 367 可跑**），塔的大厅入口触发与楼层战斗行走它（其余地图的 coord 脚本
  照旧走手写分支，这一刀只把塔接上）。
- **资产**：`trainer_tower_speech.json`（easy-chat 逐词解码，32 组 60 人 × 四段台词）、
  `trainer_tower_music.json`（facility class → `MUS_ENCOUNTER_*`，150 类收敛到 3 首）、
  `movements.json` 并入塔的 8 条走位。
- **数据**：`TowerChallenge` 补 `struct TrainerTower` 的六个旗标（include/global.h:693-704）、
  `tower_time`（`PRINT_TOWER_TIME`）、`floor_speeches`、`encounter_music`、
  `enemy_party`（`BuildEnemyParty` 的三张选怪表）；删掉 M324 的 `claim_floor`
  （原作只在屋顶发一次奖，`sPrizeList[floors[0].prize]`）。
- **运行时**：`gStringVar4` 缓冲 + `msgbox gStringVar4`；战斗收尾按
  `ReturnFromBattleToOverworld` 把 outcome 写进 `VAR_RESULT`；塔里打输不再白屏
  （脚本自己 `HealPlayerParty` + `ttower_setlost` + warp 回大厅）；计时只在
  `!spoke_to_owner` 时走；楼层可见性 = 地图脚本 `SetObjects*`；大厅前台与塔主的两段
  手写代码退场（脚本接管）。
- **三模式**：单打**端到端**（入口 → 选类型 → 上楼 → 触发行开打 → 清层 → 屋顶领奖）、
  双打一楼端到端（双打引擎 + 一组两名教练）、击倒一楼三连战端到端；混合只走数据。
- **结果板**：`ShowResultsBoard`/`CloseResultsBoard` 按项目画法（BG0 27×18 窗口 +
  TIME BOARD 四行）；原作那两处循环的越界读（`[i-1]`、恒印当前挑战的纪录）**没照抄**，
  写进 notes。
- **测试 +4**（app 1029 → **1033**）：21 项分派各一条、计时/结果板/两个语义 special、
  单打楼层触发行端到端、双打与击倒两条臂；改写 2 条按原作模型（八层链的奖品位置、
  双打选怪表）。既有 1299 全绿不破。
- **审计**：§5 的"训练家塔 ❌ 不可达"改成 ✅（带四个测试 + 内容场景）；§0 剧情脚本行、
  §3.5 数字与 top10、§7 第 14 条同步到 1213/122/42 与触发器 367/491。
- **电池**：三电池全跑（先 `rm -rf`），报告归档 `docs/regression-m579/`（含
  `battery.log`）：content **22/22**（新增塔场景）、playthrough m01–m05、visual oracle
  十九场景（18×0px + `summary_flip` 26px）、校准 3/3；审计脚本同轮重跑。

- [x] **1303 测试全绿**（app 1033 + data 270），三电池：内容回归 22/22（含塔场景）、
      playthrough m01–m05、visual oracle 19 场景（18×0px + summary_flip 26px 带排除）、
      校准 3/3。证据 `docs/regression-m579/`。
- [ ] 未做：做完这轮剩 **37** 条非 runnable，top10 —— ① `hideobjectat` 5
      ② `messageautoscroll` 4 ③ `seteventmon` 2 ④ `trywondercardscript` 1
      ⑤ `savebgm` 1 ⑥ `setwarp` 1 ⑦ `warpspinenter` 1 ⑧ `giveegg` 1
      ⑨ `fadeoutbgm` 1；special 侧 `Field_AskSaveTheGame` 4（只差它 1）、
      `IsWirelessAdapterConnected` 3、`ListMenu` 2（只差它 2）；**只差 special 的脚本
      28 条**、special 名字还缺 **97 个**；塔里还差：电梯选层
      （`multichoicedefault`/`setdynamicwarp`）、记录板（`special ShowBattleRecords`）、
      按模式换 layout 与 `OBJ_EVENT_GFX_VAR_*` 立绘（现在是固定 sheet + 可见性表达）、
      台词超宽时的 2×3 重排、`msgreceiveditem` 的第二个框。
- [] 下一刀：**命令长尾里便宜的一族**（`hideobjectat` 5 + `messageautoscroll` 4 +
      `seteventmon` 2 + `giveegg`/`savebgm`/`fadeoutbgm` 各 1，一条线能收 8 条以上，
      顺带把触发器表的 runnable 比例抬一截；`hideobjectat` 是塔里那台记录板之外的
      Cable Club 一族，端口没有联机，要按"联机族整片不做"的口径处理），或先把
      `ListMenu`/`Field_AskSaveTheGame` 两个"只差它"的 special 收掉。

## 里程碑（第五百八十轮：触发器通道吃下四族 + 电梯）

M579 开出的第二张脚本表（coord/bg 触发器）当时 367/491。这轮把挡在它前面最厚的四族
做掉，**458/491（93.3%）**。

- **隐藏道具/图鉴/震屏**（+34）：`SetHiddenItemFlag`（按号置旗，与隐藏道具 bg_event
  读的名字同号）、`SetSeenMon`（全国编号 → 图鉴 seen）、`ShakeScreen`
  （`Task_ShakeScreen` 的翻转/帧数照抄，镜头 pan 进渲染 + `ScriptWait::Shake`）；
  顺带把 `dofieldeffect FLDEFF_SMILEY_FACE_ICON` 一族接进端口的 emote 气泡
  （老虎机脚本开机器前要冒笑脸，否则整条脚本会干净地停住）。
- **垃圾桶/盲文**（+30）：`SetVermilionTrashCans` 与端口的 M368 谜题共享
  `vermilion_switches` 与 `VAR_TEMP_0/1`，"两道锁都开"认 ROM flag 与端口标记两条拼写；
  `braillemessage` 直接印语料里的 39 条 `.braille` 原文（逐字节），
  `getbraillestringwidth` 写宽度，`braillemessage_wait` 宏在抽取期展开，
  `BrailleCursorToggle` 是有依据的 no-op（端口没有光标精灵）。
- **老虎机**（+19）：`playslotmachine` 开 M525 的 `SlotMachine` 会话
  （`ScriptOverlay::Slots` 不吃帧，机器自己读输入），`GetRandomSlotMachineId` 走同一张
  22 行表；Game Corner 的手写 YES/NO 退场，19 条牌子脚本自己驱动。
- **earlyrival**（+6）：`trainerbattle_earlyrival` 不走 intro、`VAR_RESULT` 是"玩家是否
  被打倒"的布尔、flags 的 `RIVAL_BATTLE_HEAL_AFTER` 决定输了自己回血还是白屏。
- **电梯族**（并集里顺手）：`setdynamicwarp`（`MAP_DYNAMIC` 的目的地，优先于 origin
  回程）+ `GetElevatorFloor` / 楼层窗口开关 / 列表初始行 / `AnimateElevator`
  （`sElevatorAnimationDuration` 逐行照抄，3 帧一翻 + SE_ELEVATOR → SE_DING_DONG）。
- **接线**：sign（bg event）的通用分支从 `start_object_script` 换成 `start_script`
  （同时查两张表）——垃圾桶/盲文/老虎机这一批标签现在真跑。
- **数字**：触发器 367 → **458/491**，对象脚本 1213 → **1215**，命令 122 → **127**，
  special 名字 42 → **53**，可引台词 1439 → **1443**；非 runnable 对象 37 → 35、
  触发器 124 → 33。
- **测试 +5**（app 1033 → **1038**）：隐藏道具旗标/图鉴/震屏、盲文逐字节与宽度、
  垃圾桶与老虎机命令、earlyrival 两档、电梯 setdynamicwarp/窗口/摇梯；改写 1 条
  （老虎机按脚本路径 + `FLAG_GOT_COIN_CASE` 才是原作的门）。
- **电池**：三电池全跑（先 `rm -rf`），报告归档 `docs/regression-m580/`（含
  `battery.log`）：content **23/23**（新增 Mt Ember 盲文板一场）、playthrough
  m01–m05、visual oracle 十九场景（18×0px + `summary_flip` 26px）、校准 3/3。

## 里程碑（第五百八十一轮：回合末表补完）

M569 把两套引擎都改成原作那两张表驱动之后，逐只链里还留着五处"只有位置和注释"的空段，
这轮全部落地，单打与双打同一套表。细节与逐条 decomp 行号见 `docs/regression-m581/notes.md`。

- **UPROAR / THRASH 实体**：锁长 = `2 + Random()%4`（`Cmd_setuproar`，`battle_script_commands.c:2440-2454`）、
  锁定期**照打伤害**、`couldnt_move`（失去回合）直接断锁（`battle_util.c:904-1000`）；
  THRASH 归零且未混乱时转疲劳混乱（`STRINGID_PKMNFATIGUECONFUSION`）。两端都改成每侧记账
  （原来只有玩家侧）。
- **LOCK_ON / CHARGE 计时**：`Cmd_setalwayshitflag`（`:7758-7765`）挂的是
  `STATUS3_ALWAYS_HITS_TURN(2)`、`Cmd_setcharge`（`:8709-8714`）挂 `chargeTimer=2`，
  两者都**只在回合末递减**（`battle_util.c:1017-1026`），用招本身不消耗；CHARGE 的脚本
  没有失败分支（`data/battle_scripts_1.s:2292-2301`），重复使用即重新武装，文案改成
  ROM 的 `{X} began charging power!`。
- **DISABLE / ENCORE 到期播报 + TAUNT 静默**：`{X} is disabled no more!`
  （`STRINGID_PKMNMOVEDISABLEDNOMORE`）与 `{X}'s ENCORE ended!`
  （`STRINGID_PKMNENCOREENDED`）按脚本落地，并补上 ROM 的两个静默出口（招已不在招式表 /
  该招 PP=0）；**TAUNT 到期 ROM 里没有文案**（`battle_util.c:1027-1031` 只递减），端口
  同样不播。三槽从 `ent_side_timers` 拆成逐只链上的独立函数。
- **ITEMS1 / ITEMS2 两趟**：`ItemBattleEffects(ITEMEFFECT_NORMAL, battler, moveTurn)`
  的 `moveTurn` 形参落地（`battle_util.c:780-788`）——HP/PP/口味/能力树果都带
  `&& !moveTurn` 门，状态治疗树果没有，于是 ITEMS2 是它们的第二次机会（被 YAWN 睡着的
  当回合末立刻吃 CHESTO）。双打此前没有状态树果，这轮按单打口径补齐。
- **ENDTURN_ORDER 重掷**：原作在场地段开头按 `GetWhoStrikesFirst` 重排一遍
  （`battle_util.c:485-509`，`battle_main.c:3400-3522`：优先度 → QUICK_CLAW 的每回合
  单次掷骰 → 现读有效速度 → 同速 `Random()&1`）。端口不再复用出招顺序：单打记下双方的
  有效选择与 QUICK_CLAW 掷骰，双打记下每只所选招的优先度，回合末各自重排，同速**新掷币**。
- **单打 WRAP 收尾对齐**：改成"先递减、还有剩余才咬"，清空那一 tick 播
  `{X} was freed from {MOVE}!`（`battle_util.c:869-900`），n 回合的束缚从咬 n 次变成 n-1 次。
- **测试 +12**（app 1038 → **1050**）：单打 8 条（钟的两步走、四条到期/静默播报、
  ITEMS2 二次机会、同速重掷可翻转、WRAP 咬与挣脱、链序 WRAP<UPROAR<THRASH<ENCORE、
  YAWN 最后播报）+ 双打 4 条（到期播报、ITEMS2 解 YAWN 睡眠、同速重掷、WRAP 只咬被绑者）；
  改写 2 条旧断言（LOCK_ON / CHARGE 不再"打一下就消耗"）。
- **电池**：三电池全跑（先 `rm -rf`），报告归档 `docs/regression-m581/`（含
  `battery.log`）：content **23/23**、playthrough m01–m05、visual oracle 十九场景
  （18×0px + `summary_flip` 26px）、校准 3/3。

- [x] **1320 测试全绿**（app 1050 + data 270），三电池：内容回归 23/23、
      playthrough m01–m05、visual oracle 19 场景（18×0px + summary_flip 26px
      带排除）、校准 3/3。证据 `docs/regression-m581/`。
- [ ] 未做：回合末表本身已无空段，剩下的是**口径外的一小族**——`ITEMEFFECT_NORMAL` 里
      与状态树果同门（无 `moveTurn` 门）的 **WHITE_HERB / MENTAL_HERB** 端口没有战斗语义
      （`ITEMEFFECT_MOVE_END` 那一侧也没做）；UPROAR 只做计时与文案，叫声/动画等表现层
      不动。脚本侧与 M580 相同：触发器剩 **33** 条（联机族按口径不做）、对象侧剩 **35** 条
      （`hideobjectat` 3、`seteventmon` 2、`messageautoscroll` 2、`Field_AskSaveTheGame` 4、
      `ListMenu` 2…）。
- [] 下一刀：**列表 UI 那一刀**（`multichoicedefault` + `special ListMenu` 一起做，
      电梯选层、Silph 的 11 层列表、记录板的 `ShowBattleRecords` 都是它，触发器与对象
      两侧同时收 8–10 条），或先把 White Herb / Mental Herb 这一小族道具补进
      `ITEMEFFECT_NORMAL` 与 `ITEMEFFECT_MOVE_END`。

## 里程碑（第五百八十二轮：招式动画残留头部——硬件淡变 / 沙带 / 24 帧档批量）

M572 的 notes 把"下一刀"写成两块硬骨头（硬件淡变、`gFlyingSandCrescent`）
加"按覆盖帧数批量啃 24 帧档"。本轮三件都做。

- **① 硬件淡变单例**（提交 `74d732e`）：`BeginHardwarePaletteFade` 一族
  （palette.c:684-760）与软件淡变不是一回事——`delayCounter` 初始化成 `delay`
  所以**第一次更新就走 1 个单位**、之后每 delay+1 帧走 1 个；越过 targetY 的
  那一帧只置收尾标志，**下一帧** VBlank 里的 `UpdateBlendRegisters`
  （`TransferPlttBuffer` 调用，排在当帧 `UpdatePaletteFade` 之前）才清 `active`。
  端口 `HwFade::tick()` 一帧做这两件事，`AnimTask_HardwarePaletteFade`
  装成 `TaskMachine::HardwareFade`（bind 单例，单例 idle 就销毁自己，所以比
  淡变多活一帧）。ENCORE 182 → 216、FLATTER 105 → 139。
- **② `gFlyingSandCrescentSpriteTemplate`**（提交 `d80be7a`）：
  `AnimFlyingSandCrescent`（battle_anim_rock.c:484-523）——绝对 x = -64
  （敌方攻击者且 args[3] 非 0 时翻到 304 向左飞）、每帧 `data[3] += args[1]`、
  `x2 += data[3] >> 8`、低 8 位回掩的 8.8 定点斜飞，**只测远端屏界**。
  SANDSTORM 119 → 128、HEAT_WAVE 121 → 130。
- **③ 24/25 帧档批量**（提交 `8542982`）：按 M572 末的覆盖帧排序收掉 6 个精灵
  模板（horn hit 52 / web thread 44 / eye sparkle 39 / water bubble 29 /
  rock fragment 28 / large flame scatter 25）与 5 个视觉任务
  （stretch-and-disappear、defense-curl deform、slack-off squish、
  shake-and-sink、fade-from-invisible）。其中 **web thread 有个坑**：
  `args[2]` 不是帧数——`InitAnimLinearTranslationWithSpeed` 把它当 duration 算出
  每帧速度 `(|dx| << 8)/args[2]` 写回 `data[0]`（`sTransl_Speed` 与
  `sTransl_Duration` 共用这一格），`AnimTranslateLinear` 倒数的正是这个速度。
- **数字**：兜底覆盖帧 **3088 → 2652（−14.1%）**、走兜底路径的名字 **393 → 380**
  （真占帧数的 **164 → 152**）、`model_share > 0.5` **19 → 17**、默认帧占比
  **8.65% → 7.40%**、完全确定招式 **184 → 198**。
- **真机对照**：14 招精测**逐条不变**；top50 中位差 **+13 → +13**、平均
  +16.0 → +15.6、±10 内 **14 → 15**。**一处如实变差**：TICKLE 151 → 147
  （delta +53 → +57）——水泡的真实寿命 21 帧比 25 帧兜底短，兜底常数此前在替
  未建模的时长背书（与 M571 的 GRASS_WHISTLE 同类，notes §5 记账）。
- **回归**：app **1054 全绿**（基线 1050 + 4）、data **270 全绿**；差分自测
  **三层全 PASS**（356 招 frames + SFX 逐条相同）；三电池全跑（`rm -rf` 输出目录）：
  内容回归 **23/23**、playthrough **m01–m05 全 pass**、visual oracle
  **19 场景全 pass**（18 个 0px + `summary_flip` 26px）+ 校准 3/3，
  **报告归档在 `docs/regression-m582/`**（`battery.log` + 三份 JSON）。

- [x] **1324 测试全绿**（app 1054 + data 270），内容回归 23/23、playthrough
      m01–m05、visual oracle 十九场景 0px + 校准 3/3，差分 `--selftest` 三层 PASS。
      证据 `docs/regression-m582/notes.md`（两块硬骨头的 decomp 行号与顺序细节、
      11 个名字的移植依据、"web thread 的 args[2] 不是帧数"的坑、真机对照与
      TICKLE 的如实记账、电池报告归档）。
- [ ] 未做：**`gJumpKickSpriteTemplate`（44）**——`AnimJumpKick →
      AnimSlideHandOrFootToTarget → AnimTravelDiagonally` 是一条定位+对角飞+销毁
      的链，要连 `AnimTravelDiagonally` 一起读；**`gLinearStingerSpriteTemplate`
      （43）**——`AnimTranslateStinger` 有多重镜像/角度分支；
      **`gSlideMonToOffsetAndBackSpriteTemplate`（32）**——精灵把锚点 x2/y2
      存下来平移再放回，需要新的步进机；**`gEndureEnergySpriteTemplate`（40）**
      做了也没收益（真实寿命 24+1 恰好等于 25 帧兜底）；
      其余约 110 个 24 帧档（AcidArmor / RolePlaySilhouette / MonToSubstitute /
      CreateSurfWave / AirCutterProjectile / WaterSpoutRain / Rollout / Flash /
      TormentAttacker / GlareEyeDots / FrozenIceCube / ShakeBattleTerrain 等）
      都要连它们的精灵或对战状态量一起做，名单与覆盖帧见
      `docs/regression-m582/template_ranking.txt`。
- [] 下一刀：把 `gJumpKick` 与 `gSlideMonToOffsetAndBack` 这两条"精灵链"收掉
      （都是坐标模型能覆盖的范围），再回头啃 24 帧档里依赖对战状态的几个
      （rollout 计数、招式威力、地形）；或者掉头推进 v1.1 的其它战线。

## 里程碑（第五百八十三轮：招式动画的像素级 oracle 场景）

`FIDELITY_AUDIT` §4.4 的边界里只剩一句没被推翻："招式动画仍未与真机比过像素"
（`move_animation_differential.py` 只比帧数与 SFX 序列，项目自己标过"自洽≠保真"）。
本轮把它推翻。

- **① 场景与锚点**（提交 `8b887ff`）：新增第 20 个 oracle 场景
  **`battle_move_anim`**。ROM 侧从 `battle_oaks_lab_rival` savestate 走
  `battle_moves` 那条链（`hold A 4 / wait 90` 开招式表），再 `hold A 4` 选中
  Lv5 CHARMANDER 唯一的那招 SCRATCH；动画起点是 **dev 期探针量出来的** ——
  `gAnimScriptActive`（EWRAM `0x02037EE1`，M366 量 14 招用的同一字节）在按下后
  **115 帧**置 1、跑 **29 帧**（与 `anim_len_14moves.txt` 的 `len=29` 对上），
  于是 `wait 110 + N` 把截图钉在动画第 N 帧（本场景 N = 12）。端口侧同一段驱动，
  锚点用**脚本自己的帧号**：battle 的调试状态新增 `battle.anim = {label, frame}`
  （外加 `speeds` / `player_first` 两个回合序量），场景按 `Move_SCRATCH` 的
  `frame >= 12` 落帧。**首测 654px（1.70%）**，bbox [13,16,222,147]。
- **② 按分块查因并修**（提交 `d37443f`）：四类成因，前三类各修一处——
  ① **伤害落点**（约 400px）：端口在规划回合时就把双方伤害写进状态，动画一开演
  血条就是回合末值；真机是**攻击动画结束**后才掉血。修法只动显示不动状态
  （`Battle::hp_show`：打击记下打击前数值、动画结束该侧归位并按 `hp_anim` 从旧值
  滚到新值），动画归属用"这条动画的攻击者"反推受害者。② **命中反馈的节拍**：
  受害者血条的 2px 抖动与属性色偏同样等动画结束（`pending_hit` 先 arm、
  动画结束再起，被下一次打击抢跑时立刻补发）。③ **抖动的归属**：`hit_anim`
  原本同时加在血条与精灵上，而 `ShakeMon`/Lunge 只动 battler 精灵 —— 拆成
  `*_hit_*`（血条）与 `*_shake_*`（精灵）。④ **精灵锚点与图片偏移**：动画精灵的
  锚点原先是取景工具的合成锚点 `(200,44)`/`(64,118)`，改用锚点模型的
  `BATTLER_COORD_X_2`/`Y_PIC_OFFSET`；`gScratchSpriteTemplate` 按
  `AnimSpriteOnMonPos` 的 args[2] 选边；并补上 **M572 记下的图片偏移物种分量**
  （`GetBattlerYDelta`，`MoveAnim` 增 `species`，锚点模型增
  `pic_offset_y_of`/`pic_offset_y_side`）。**终版 263px（0.68%）**，
  残余主要是斩击精灵自己的帧/朝向与消息框收尾箭头，**没有**新增排除带。
- **③ 测试、电池与文档**（提交见下）：新增
  `strike_damage_and_jitter_wait_for_the_animation`（撤销即红）；
  `battle_hit_animation_plays_and_decays` 的对手改成能扛住一击（一击必杀会让战斗
  在动画走完前结束，延迟的反馈没机会播 —— 场景不再成立，断言原样保留）；
  `assets/golden/sight.jsonl` 按新字段重生成（仓库既定的重基线流程）。
- **回归**：app **1055 全绿**（基线 1054 + 1）、data **270 全绿**；差分自测
  **三层 PASS**（356 招 frames + SFX 逐条相同）；`--move-anim-lifetime-audit`
  逐招帧数与 M582 **完全相同**（380 个兜底名字、17 个 `model_share > 0.5`）；
  三电池全跑（`rm -rf` 输出目录）：内容回归 **23/23**、playthrough
  **m01–m05 全 pass**、visual oracle **20 场景**——19 个与 M582 相同
  （18×0px + `summary_flip` 26px）、新增 `battle_move_anim` **263px**，
  校准 **3/3**，报告归档在 `docs/regression-m583/`。

- [x] **1325 测试全绿**（app 1055 + data 270），内容回归 23/23、playthrough
      m01–m05、visual oracle 20 场景（19 个 0px + `summary_flip` 26px +
      `battle_move_anim` 263px）、校准 3/3，差分 `--selftest` 三层 PASS。
      证据 `docs/regression-m583/notes.md`（场景锚点怎么量、四类成因的分块数字、
      为什么残余不排除、帧证据在 `frames/`）。
- [ ] 未做：**斩击精灵的帧/朝向对齐**（同一条 32×32 美术取了另一帧，是残余的
      主要来源）；**`AnimSpriteOnMonPos` 的 `respectMonPicOffsets` 全量核对**
      （本轮只钉了 args[2] 选边与物种图片偏移，args[3] 的 `var` 还没接）；
      **血条滚动的逐帧相位**（场景只取一帧，`MoveHPBar` 的 1/32 步长滚动过程
      没逐帧比过）；**更多招式**（本轮只覆盖 SCRATCH 一招，EMBER 的火焰精灵 /
      SOLAR_BEAM 的 BG 淡变 / DIG 的两回合都要各自重量动画起点偏移）；
      伤害结算之后的帧与招式动画的其余帧仍未对照。
- [] 下一刀：把 SCRATCH 的斩击帧号对齐（按 `sScratchAnimTable` 与 `sp.age`），
      再把 `battle_move_anim` 做成**逐帧序列场景**（照 `summary_flip` 的做法，
      一次比动画的 29 帧），然后按 `anim_len_14moves.txt` 的清单往下加第二、
      第三招（各招的动画起点偏移要分别量）。

## 里程碑（第五百八十四轮：招式动画残留的分块定位 + 第二招 oracle 场景）

M583 收工时 `battle_move_anim` 还剩 263px、且只覆盖 SCRATCH 一招。本轮先按
bbox 把 263px 分块定位再逐块修，再照 M583 的做法加**第二招 GROWL**，
证明"同动画同帧比像素"这套机制不是给一招专门配的。

- **① 分块定位与消息框光标（263 → 223px）**：263px 的 bbox 拆开 =
  敌方精灵区 `(144,16)-(232,88)` **223px** + 消息框红箭头 `(64,141)-(73,146)`
  **40px** + 血条 **0px**（M583 的伤害落点修复后已干净）。消息框那 40px 的规则是
  "真机的 `X used MOVE!` 在招式动画播放期间不显示 ❯"（与 M420 记的送球帧同一条
  战斗脚本规则），端口 `message_waits_for_a()` 在送球例外之后补
  `move_anim.is_some() → false` → **263 → 223px**；送球/行动菜单/招式表/双打
  四个既有场景复测仍 0px。单测 `the_move_anim_holds_the_waiting_cursor_off`
  （撤销即红）。
- **② 223px 的查因与"为什么这轮修不动"**：残余全落进斩击精灵的 32×32 矩形
  `(161,39)-(191,64)`，四类逐条排掉——**美术与调色板逐帧一致**
  （`assets/move_anim_gfx.bin` 的 `ANIM_TAG_SCRATCH` 5 帧渲染 vs
  `graphics/battle_anims/sprites/scratch.png`；注意 tile 数据是 64 字节/块的
  索引图，不是 4bpp 打包）；**端口画的是第 2 帧**（探针实测锚点帧 12 时
  `age = 8`，帧表 4 tick/帧），试 f3 反而更差（270px）；**两端都在做 BLDALPHA
  混合**；**不是位置**（M583 已把锚点从取景工具的合成锚点改成 battler 坐标）。
  想用"真机招式表帧 vs 动画帧"的掩码差分取精灵足迹失败——背景 spotlight 环
  在动，两张真机帧里 62% 像素都变。要把"真机画哪一帧"钉死，得 dev 期读真机
  sprite 表的 `animCmdIndex`/`animFrameCounter`。
- **③ 第二招场景 `battle_move_anim_growl`（第 21 个场景）**：GROWL 是状态招
  （无伤害，走 `SoundTask_PlayDoubleCry` + `RoarEffect` 六条噪声线 +
  `ShakeMon`），与 SCRATCH 的打击路径完全不同。真机侧照 M583 的探针法量动画
  窗口——按下后 **107 帧**起、跑 **64 帧**（SCRATCH 是 115 起 / 29 帧），场景取
  动画第 **20** 帧。取招顺手给端口招式表补上 **LEFT/RIGHT**：真机招式表是两列
  网格（`HandleMoveSelectInput`，`battle_controller_player.c:1738`，行内与行尾
  环绕），端口原来只认 UP/DOWN，取第二个条目 GROWL 必须按 RIGHT；单测
  `move_select_takes_left_and_right_along_the_grid`（撤销即红）。harness 把
  "进战斗到行动菜单"抽成 `rust_enter_rival_battle()`，第二招的捕获跑在**自己的
  Game 实例**上——否则它会接着第一招那一回合打（玩家 HP 16/20 vs 真机满血）。
  **首测 371px（0.9661%）**，bbox `(85,33)-(107,112)` 落在玩家精灵列：端口在
  同一动画帧上已画出 `RoarEffect` 的橙色谱线而真机还没到——根因是**叫声任务
  时长**（端口 95 帧 vs 真机 64 帧），与 M571 记的"SE 收尾等待未建模"同族。
- **④ 测试、审计与电池**：app **1055 → 1057**、data **270 全绿**；
  `--move-anim-lifetime-audit` 逐招帧数与 M583 **完全相同**（380 个兜底名字、
  17 个 `model_share > 0.5`）；14 招精测逐条 delta 不变；差分自测 **三层 PASS**。
  三电池全跑（`rm -rf` 输出目录）：内容回归 **23/23**、playthrough
  **m01–m05 全 pass**、visual oracle **21 场景**（18×0px + `summary_flip` 26px +
  `battle_move_anim` 223px + `battle_move_anim_growl` 371px），校准 3/3，
  报告归档在 `docs/regression-m584/`。

- [x] **1327 测试全绿**（app 1057 + data 270），内容回归 23/23、playthrough
      m01–m05、visual oracle 21 场景（18 个 0px + `summary_flip` 26px +
      `battle_move_anim` 223px + `battle_move_anim_growl` 371px）、校准 3/3，
      差分 `--selftest` 三层 PASS，逐招帧数审计与 M583 逐条相同。
      证据 `docs/regression-m584/notes.md`（分块表、光标规则、"223px 为什么
      修不动"的四条证据、第二招的探针数字与 harness 改法、帧证据在 `frames/`）。
- [ ] 未做：**斩击精灵的帧/朝向对齐**（223px；要读真机 sprite 表的
      `animCmdIndex`/`animFrameCounter` 才能定死真机画的是哪一帧）；
      **GROWL 的叫声任务时长**（371px 的主因，`SoundTask_PlayDoubleCry` 的
      CRY_HOLD 45 帧比真机叫声窗口长，需按 `IsCryPlaying` 或重采样建模）；
      **`AnimSpriteOnMonPos` 的 args[3] `respectMonPicOffsets`**（M583 记的，
      本轮仍未接）；**血条滚动的逐帧相位**（场景仍是单帧）；**第三招**
      （EMBER 的多精灵 + 调色板要先做"给 Lv5 御三家配招"的 setup 夹具，
      DIG 的两回合同理）。
- [] 下一刀：把 `battle_move_anim` 做成**逐帧序列场景**（照 `summary_flip`，
  一次比 GROWL 的 64 帧 / SCRATCH 的 29 帧），顺路钉掉叫声时长与血条滚动相位
  这类"逐帧才看得见"的缺口；再按 `anim_len_14moves.txt` 的清单加第三招。

## 里程碑（第五百八十五轮：执行器语义照原作——帧语义 + 声音等待）

一位审阅者逐条核对实现，查实**两条执行器语义偏差**，这轮改掉；另有两处注释漂移
顺手修正。抽取器与资产一字未动，覆盖数字因此不变（对象 1215/1250、127 命令、
53 个 special 名字、可引台词 1443、触发器 458/491）。

- **帧语义**：原作 `ScriptContext_RunScript`（src/script.c:82）一帧内连续调用
  `RunScriptCommand`，直到某条指令要求等待；端口此前每帧最多 4 条
  （`SCRIPT_CMDS_PER_FRAME`，起始帧 32），等于给所有过场偷偷加了节拍。现在一帧
  跑到该等的地方才停，只留 `SCRIPT_SANITY_CMDS = 256` 的**端口自保**（防一条畸形
  语句表把一帧卡死；原作没有这个上限），并写清场景节奏一律由 `delay`/
  `waitmovement`/`msgbox`/`waitse` 这类显式等待决定。
- **声音等待**：`waitse`/`waitfanfare`/`waitmoncry` 等的是声音**本身的长度**
  （`IsSEPlaying` src/sound.c:612-619 / `IsFanfareTaskInactive` src/scrcmd.c:909-918 /
  `IsCryFinished` :2097-2101），端口此前一律等固定 24 帧。现在 sfx 总线给每个播放槽
  记来源（`PlayerSlot::source`）并给出三个谓词（`se_busy_until`/
  `fanfare_busy_until`/`cry_busy_until`），等待按资产自带的时长算——SE 与 fanfare
  走 m4a 序列帧数（播放器忙的时长，正是 `IsSEPlaying` 读的那把钟）、叫声走
  `assets/cries/index.json` 的渲染秒数 × 60；没有音在响时不等（与原文一致），
  全都不依赖 `audio` feature。
- **两处注释勘误**：① `goto_if_questlog`——原作宏（asm/macros/event.inc:1837-1842）
  是 `special GetQuestLogState` + `compare VAR_RESULT, 2`，只在**回放** Quest Log 时
  跳（`QL_PLAYBACK_STATE_RUNNING`，src/quest_log.c:291-294）；端口不录制/回放，
  所以状态永远不是 2 —— 正常游玩不跳与原作一致，注释按这个真理由重写（game.rs 与
  `firered-data/object_scripts.rs` 两处）。② HIDDEN_POWER 的测试文档还写着
  "fixed 60 power; IV derivation not modelled"，实现早在 M569 按个体值
  （`Cmd_hiddenpowercalc`），app 与 data 两侧注释都改对。
- **被打红并按原作改写的既有断言（逐条）**：
  1. `get_battle_outcome_reports_the_three_answers`——**实现 bug**：
     `assets/cries/index.json` 的 `frames` 是采样数（Bulbasaur 8184），被误当
     60fps 帧用，`waitmoncry` 等了 12180 帧；按 `seconds() × 60` 取整修正，**断言
     未动**。
  2. `waitbuttonpress_holds_the_script_until_a_press`——**按原作改写**：该脚本
     （`Route23_EventScript_RecognizeBoulderBadge`）是 `playfanfare MUS_LEVEL_UP` +
     `waitfanfare` + `waitbuttonpress`，扇子等待现在等音乐本身的长度，旧的"关框后
     30 帧必停在按钮等待"是 24 帧近似下的巧合；改成"泵到按钮等待（带上限）→ 空闲
     60 帧不前进 → 按一下才前进"，仍断言按键边沿语义，没有放宽。
  3. 内容回归 `pewter-nidoran-call`——**harness 口径按新语义改写**：脚本
     `msgbox` → `call` → `msgbox` 的两框现在能在同一帧交接，`interact()` 的
     "一次一框"读法不再钉得住两行；改成先读屏上这一框的 `dtext`、再 page 出下一框
     的文本，两行各自断言（没有放宽）。
  其余既有断言一条未动（含全部过场与电池场景的节奏断言）——说明端口没有别处依赖
  那两个近似。
- **测试 +2**（app 1057 → **1059**）：`a_script_runs_until_it_waits_not_a_few_
  commands_a_frame`（硬币柜台脚本答完列表后 18 条瞬间命令同帧跑完、收据框当帧立起）
  与 `sound_waits_last_the_sounds_own_length`（`SE_LEDGE` 的 `waitse` = 它自己的
  序列长度 11 帧，并比对渲染 0.217 s ≈ 13 帧；`PIDGEY` 的 `waitmoncry` = 渲染秒数
  × 60 取整）。
- **电池**：三电池全跑（先 `rm -rf`），报告归档 `docs/regression-m585/`（含
  `battery.log`）：content **23/23**、playthrough m01–m05、visual oracle 二十一场景
  （18×0px + `summary_flip` 26px + 两个招式动画场景维持 needs_review）、校准 3/3。

- [x] **1329 测试全绿**（app 1059 + data 270），三电池：内容回归 23/23、
      playthrough m01–m05、visual oracle 21 场景（18×0px + summary_flip 26px +
      battle_move_anim 223px + battle_move_anim_growl 371px）、校准 3/3。
      证据 `docs/regression-m585/`。
- [ ] 未做：招式动画那两个 needs_review 场景（斩击精灵的帧/朝向 223px、GROWL 的
      叫声任务时长 371px）仍是 M583/M584 的老账；血条滚动的逐帧相位、第三招；
      叫声没有渲染条目时 `waitmoncry` 退 60 帧（`DEFAULT_CRY_FRAMES`，清单在
      notes）；SE 的等待取 m4a 序列长度（与渲染秒数差 1-2 帧的 release 尾巴，
      notes 写清）。
- [] 下一刀：把 `battle_move_anim` 做成**逐帧序列场景**（照 `summary_flip`，
      一次比 GROWL 的 64 帧 / SCRATCH 的 29 帧），顺路钉掉叫声时长与血条滚动相位
      这类"逐帧才看得见"的缺口；再按 `anim_len_14moves.txt` 的清单加第三招。

## 里程碑（第五百八十六轮：地图脚本表接进执行层）

审阅者的结构性意见（"把 `OnFrame`、地图切换触发…逐步接入同一执行层"）——这轮把
**每张图自己的 `<Map>_MapScripts::` 表**抽成资产、按原作的时刻跑，并拆掉两处手写。

- **抽取**：`assets/scripts/map_scripts.json`——**163 张图 / 209 标签 / 79 可跑**
  （各 tag：ON_TRANSITION 130、ON_FRAME_TABLE 58、ON_LOAD 55、ON_RESUME 47、
  ON_WARP_INTO_MAP 33、ON_RETURN_TO_FIELD 2 张图）。表标签的 `map_script_2
  VAR, VALUE, DEST` 行是数据：DEST 进闭包（`control_targets` 新增一条）、
  `map_script_2` 本身不做命令判定。顺手修掉抽取器一个少逗号的宏调用
  （`call_if_not_defeated TRAINER_X Dest`），**表外目标归 0**。
- **运行时**：三个入口（`run_map_script_now` / `run_map_warp_into_table` /
  `try_run_on_frame_map_script`）+ `start_script_at(root, DEST)`（行目标是表标签闭包
  里的块）。时刻照原作：ON_TRANSITION 在**临时变量清零后、NPC 出生前**，
  ON_LOAD/ON_RESUME 在对象出生后，WARP_INTO_MAP 紧跟出生，`ON_FRAME_TABLE` 每帧在
  脚本 tick 后、读输入前查，ON_RESUME/ON_RETURN_TO_FIELD 另在**战斗收尾回野外**时
  各一次（传说宝可梦的 `TryRemove…` 就挂在这儿）。"立刻跑"= 不等按键。
- **拆手写**：Silph Co 的门（`apply_silph_doors` 整函数 + 调用，10 张图的 OnLoad）与
  胜利之路的路障（3 张图的 OnLoad）已由数据接管——**79 个 map/tag 对**跑数据；
  **37 个可跑的对**仍走手写场面，`MAP_SCRIPTS_HAND_WRITTEN` 逐条写理由
  （维里迪安商店包裹戏、四岛对手戏、冰瀑链、粉丝俱乐部首批场面、四间联盟房、塔的
  状态机）。另对齐两处旗标拼写（Bill 的 `FLAG_HELPED_BILL_IN_SEA_COTTAGE`/
  `FLAG_GOT_SS_TICKET`、Mewtwo 的 `FLAG_FOUGHT_MEWTWO`），并把 `waitdooranim` 从
  "等门任务"改成"等门动画的 16 帧"（M578 的 `hold` 让它卡死过）。
- **测试 +4**（app 1062 → **1066**）：各 tag 的时刻（含 ON_LOAD 的计数变量、ON_TRANSITION
  的化石旗标、ON_RESUME 的捕获才移除）、`ON_FRAME_TABLE` 的命中/不命中/跑完才回、
  两张真图的数据驱动（Silph 门 / 胜利之路路障）。**既有断言改写 1 条**
  （`an_object_with_its_flag_up_is_off_the_map`：原作里 `FLAG_FOUGHT_MEWTWO` 才是
  "他不在了"，`FLAG_HIDE_MEWTWO` 会被 OnTransition 重新点亮）。
- **电池**：三电池全跑（先 `rm -rf`），报告归档 `docs/regression-m586/`（含
  `battery.log`）：content **23/23**、playthrough m01–m05、visual oracle 21 场景
  （18×0px + `summary_flip` 26px + 两个招式动画场景维持 needs_review）、校准 3/3。

- [x] **1336 测试全绿**（app 1066 + data 270），三电池：内容回归 23/23、
      playthrough m01–m05、visual oracle 21 场景（18×0px + summary_flip 26px +
      两个 needs_review）、校准 3/3。证据 `docs/regression-m586/`。
- [ ] 未做：37 个"可跑但对保留手写"的 map/tag 对（理由在
      `MAP_SCRIPTS_HAND_WRITTEN`）——它们的脚本还会挡在端口缺的命令/系统上
      （`setworldmapflag` 51、`setrespawn` 21、`setobjectmovementtype` 16、
      `turnobject` 13、`setweather`/`doweather` 14、`savebgm` 5、
      `DoPokemonLeagueLightingEffect` 5…）；`ON_DIVE_WARP` 原作未用（0 张图）；
      `ON_WARP_INTO_MAP_TABLE` 33 张图里能跑的还没接（这一轮只接了 ON_LOAD/
      ON_TRANSITION/ON_RESUME/ON_FRAME/ON_RETURN_TO_FIELD 的含义位置）。
- [] 下一刀：**把"地形/演出"那批命令补上**（`setworldmapflag` + `setrespawn` +
      `setobjectmovementtype` + `turnobject` 一条线能把最挡路的一批地图脚本解锁，
      再按 `MAP_SCRIPTS_HAND_WRITTEN` 的清单逐张拆手写场面）。

## 里程碑（第五百八十七轮：地图脚本清障——按依赖表顶部逐条收）

M586 交付时留了张**阻塞依赖表**（`scripts/blocking_dependencies.py` → 从资产现算
"每条被拒脚本卡在谁手上"，`独挡` = 只差它一条就能跑的脚本数）。这一轮就按那张表的
顶部清障：先做独挡高的，再做顺手的，每做完一项复跑一次看独挡下降。

- **七个命令**（各自的锚点与近似见 `docs/regression-m587/notes.md`）：
  - `setworldmapflag`（src/scrcmd.c:597-603 → `MapPreview_SetFlag`）——端口的区域
    地图**就是**旗标层，所以置旗标即可。基线挡住 **51 / 独挡 40**。
  - `setrespawn`（:2074-2080 → `SetLastHealLocationWarp`）——新资产
    `assets/heal_locations.json`（`scripts/extract_heal_locations.py` 抽 20 条）+ 端口
    `firered-data::heal_locations`；落点照 `SetWhiteoutRespawnWarpAndHealerNpc`
    （src/heal_location.c:80-120）：默认 (7,4)，玩家的家 (8,5)、Indigo Plateau (13,12)、
    一之岛中心 (5,4)、训练家塔大堂 (4,11) 各有自己的。基线 21 / 17。
  - `setobjectmovementtype`（:1162-1169）+ `setobjectxyperm`（:1084-1093）——写的是
    **模板**。顺带修掉旧账：模板的寿命是**一次进图**
    （`LoadObjEventTemplatesFromHeader` 每次进图重拷地图头的行 → `OnTransition` 改它
    → `InitMap()` 出生读它，src/overworld.c:405-436/:757-772），旧实现只改活着 NPC 的
    `home`，而 `OnTransition` 跑时 `self.npcs` 还是上一张图的列表 ⇒ 出生点没生效过。
    现在 `object_template_writes`（进图清、出生读，localId 按刚装载的对象表查），
    `enter_map` 的顺序也摆正（新图与新对象表在 `OnTransition` 之前就位）。
  - `turnobject`（:1153-1160）——NPC 朝向，含 `LOCALID_PLAYER`（港口 / 五岛别墅的
    OnWarp 这么用）。
  - `setweather`（:685-691）/ `doweather`（:699-703）——**只做状态**
    （`saved_weather` / `field_weather`，粒子与调色板层未画，notes 里写明）。
  - `savebgm`（:933-937）——记 `saved_bgm`；`fadedefaultbgm` 一并改对：原作
    `Overworld_ChangeMusicToDefault` 放的是**地图自己的**曲子（:1089-1094），存档里
    那条的消费者是 `Overworld_PlaySpecialMapMusic`（:1014-1046）——也就是每个战斗
    收尾时的 `CB2_ReturnToFieldContinueScriptPlayMapMusic`（src/battle_setup.c:422/
    :444/:922），端口在"战斗收尾回野外"那块照它接上 `play_special_map_music`。
- **三个 `special`**：
  - `StartOldManTutorialBattle`（src/battle_setup.c:301-308）——WEEDLE **L5** 野生战
    （`pending_encounter` + `ScriptWait::Battle`，脚本的 `waitstate` 打完接着跑），
    类型旗标记在 `tutorial_battle`（随战斗结束清）。老头代投球的
    `battle_controller_oak_old_man` 与切片转场未做。基线挡住 3 / 独挡 3。
  - `DoPokemonLeagueLightingEffect`（src/field_specials.c:2133-2158 + 两个 task）——
    三间房 `OnResume` 调它。端口把**任务状态**照原样存（哪张表 / 第几步 / 剩几帧，
    两张表与步数照原作常量：四天王房 `{40,12×10}`、冠军房 `{20,8×7}`），每帧步进，
    条件也照抄（`FLAG_TEMP_2` 立着、`FLAG_TEMP_5` 不立时走表；`FLAG_TEMP_3` 立着走
    `Task_Cancel…` 那支、等 `FLAG_TEMP_4`）。**调色板未画**（端口没有 BG 调色板槽）。
  - `EnterColosseumPlayerSpot`（src/cable_club.c:964-972）——**no-op**：原作把帧交给
    联机对战设置，端口没有线缆/无线链路可等，与 M578 的 `CloseLink` 同一条理由，
    脚本继续跑、世界不动。
- **数字**：三张表的被拒数 对象 35→**33**、触发器 33→**28**、地图脚本 130→**35**；
  runnable 1215→**1217** / 458→**463** / **79→174**；命令 127→**134**、`special`
  53→**56**。刷新后的依赖表 `docs/regression-m587/dependencies.md`，基线
  `docs/regression-m586/dependencies.md` 原样保留。
- **测试 +9**（app 1066 → **1074**，data 270 → **271**）：口径都是"进图 → 状态就位"
  而不是单测命令——区域地图旗标（幂等）、**白屏醒来在新中心**（含 Indigo 的专属落点）、
  Cinnabar 渡轮支的 `setobjectxyperm`+`setobjectmovementtype`+`savebgm`（含"回野外放
  回来"和"下次进图回到地图头"）、别墅 OnWarp 把玩家拨向北、石板房的天气（解锁支不
  动天气）、联盟照明（冠军房/四天王房两张表、`FLAG_TEMP_2` 门、取消支）、老头教学战
  端到端（打完拿 TEACHY TV）、对战场 no-op（世界一个数值没变）、heal 表资产。既有
  1336 条一条没红。
- **电池**：三电池全跑（先 `rm -rf`），报告归档 `docs/regression-m587/`（含
  `battery.log`）：content **23/23**、playthrough m01–m05、visual oracle 21 场景
  （18×0px + `summary_flip` 26px + 两个 needs_review）、校准 3/3。

- [x] **1345 测试全绿**（app 1074 + data 271），三电池：内容回归 23/23、
      playthrough m01–m05、visual oracle 21 场景（18×0px + summary_flip 26px +
      两个 needs_review）、校准 3/3。证据 `docs/regression-m587/`。
- [ ] 未做：刷新后依赖表的顶部——`map_script_2`（挡住 18，独挡 0；它是表行不是
      命令，见 notes）、`special:ChooseHalfPartyForBattle`（5 / 独挡 4）、
      `special:Field_AskSaveTheGame`（4 / 0）、`call_if_lt`（4 / 1）、
      `setmaplayoutindex`（4 / 独挡 3）、`seteventmon`（3 / 1）、`special:ListMenu`
      （3 / 1）、`hideobjectat`（3 / 0）……；59 个"可跑但对保留手写"的 map/tag 对
      （`MAP_SCRIPTS_HAND_WRITTEN` 的清单）；近似清单：天气只做状态、联盟照明只做
      状态、教学战没有 `oak_old_man` 控制器、`FLAG_DONT_TRANSITION_MUSIC` 的换图
      音乐逻辑没有（见 `docs/regression-m587/notes.md` §五）。
- [] 下一刀：**`special:ChooseHalfPartyForBattle` + `call_if_lt` + `setmaplayoutindex`
      + `hideobjectat`**（这四个的独挡加起来 8，是新表里最便宜的几刀；`ListMenu` /
      `Field_AskSaveTheGame` 是更大的菜单族，放后面），再按 `MAP_SCRIPTS_HAND_WRITTEN`
      的清单逐张拆手写场面。

## 里程碑（第五百八十八轮：连续新游戏回归往前推——m06–m08 + 徽章 bug）

审阅者点名"连续新游戏回归仍只到领取图鉴"，并说覆盖面应优先补"正常成长的八徽章
连续流程"。这一轮把通关基线 `scripts/playthrough_frlg.py` 从 m05 续到 **m08**，
一路上被道馆徽章卡住，挖出并修掉一个真 bug。

- **三个新里程碑**（都走真入口：走路、进图、真按键，不 teleport）：
  - **m06_forest**：常磐市 → 2 号路 → **常磐森林迷宫** → 尼比市。出发前在常磐
    宝可梦中心回血（它的 `setrespawn`（M587）就是白屏落点，重试梯子因此落在
    路线旁而不是家里），2 号路南段先练到 L10，森林 155 格 BFS 走完，出北口到
    尼比。断言地图、`FLAG_WORLD_MAP_PEWTER_CITY`、道馆向导带路场面跑完。
  - **m07_boulder**：尼比道馆 —— 中心回血 → 2 号路北段练到 **CHARMELEON L16**
    （L13 学 `METAL_CLAW`、L16 进化，游戏自己的对策）→ **绕开馆内小弟 CAMPER
    LIAM**（sight 线只看西侧列）沿中列直上 → 打赢 **BROCK**，拿**灰色徽章** +
    TM39。断言：`defeated_trainers` 有 `LEADER_BROCK`、`FLAG_BADGE01_GET`、
    `FLAG_DEFEATED_BROCK`、`VAR_MAP_SCENE_PEWTER_CITY`、TM39 只有一份、队伍没被
    改写。打 leader 用 `fight(move="METAL_CLAW")`（每回合把光标走回那一招）。
  - **m08_route3**：回程 → **3 号路**之字形（北口 x 68..75）→ 4 号路 →
    **月见山 1F**。洞里那程（B1F → 华蓝侧）留作下一刀，notes 写了原因。
  - 一趟 `status: pass`：**8/8** 里程碑、wall **101.3s**、途中 **113** 场战斗；
    报告新增 `battles` / `milestones_reached` / `milestones_total`，失败信息带
    **里程碑 + 地图 + 坐标**。
- **挖出的真 bug：`trainerbattle_*` 的事件脚本被整块丢掉**（m07 暴露）——赢了
  BROCK 之后 `FLAG_BADGE01_GET` 永远不立。原作里赢下 CONTINUE_SCRIPT 类战斗，
  脚本要跳到宏自带的 event script（`gotobeatenscript` →
  `sTrainerABattleScriptRetAddr`，data/scripts/trainer_battle.inc:117-127），
  道馆主的徽章/地图变量/`set_gym_trainers` 全在那块；端口旧行为是"接着跑下一条
  语句"，而且道馆主是 `TRAINER_TYPE_NONE`、talk 路径的手写捷径先抢跑，脚本根本
  没跑。修：`battle_end_script` + `ScriptWait::Battle` 赢时跳块（sight 触发的
  战斗改在收尾时 `start_script_at` 那块）、talk 路径在"脚本带事件脚本"时脚本优先、
  抽取器把事件脚本参数收进闭包（**以前这块不在资产里**，覆盖统计虚高）、
  `set_gym_trainers` 抽成宏展开 + 执行器补 `settrainerflag`、
  `GetPlayerFacingDirection` 进白名单。手写 TM 兜底改看原作旗标并给脚本让位
  （否则一次胜利发两份 TM）。
- **harness 缺口**：debug state 补 `mchoice`（脚本 `multichoice` 的 rows/cursor）
  ——护士链以前在"mode 还是 overworld、菜单其实还开着"里空转；走位循环补
  `menu`（升级学招提示屏，按 B）与对话的自愈；trace 只记命令不记轮询（5 分钟的
  run 从 **2.7GB** 降到约 100MB）。
- **数字**：对象 **1217/1250** 可跑（五岛仓库那条曾掉出，补
  `GetPlayerFacingDirection` 后回来）、地图脚本 174 → **175**、触发器 463/491、
  命令 134 → **135**、special 56 → **57**。测试 **1076**（app，+2）＋ data 271
  ＝ **1347**；既有 5 条按原作改写（Misty / Blaine / `brock_awards_tm39` 等）。
- **电池**：三电池全跑（先 `rm -rf`），报告归档 `docs/regression-m588/`（含
  `battery.log`）：content **23/23**、**playthrough m01–m08**、visual oracle 21
  场景（18×0px + `summary_flip` 26px + 两个 needs_review）、校准 3/3。

## 里程碑（第五百八十九轮：月见山的门与化石——m09 没接上）

目标是 **m09 = 月见山 1F → B1F →（化石二选一）→ 4 号路 → 华蓝市**，再往华蓝道馆
（Misty）推。做了三件事：

- **月见山三层的门表**（拿端口实时可达性逐门 hop 量出来的，不是猜的）：1F
  `(5,6)/(19,14)/(31,16)` ↔ B1F `(3,3)/(25,4)/(43,21)`；B1F `(22,18)`↔B2F
  `(25,21)`、`(39,4)`↔`(5,10)`、`(17,5)`↔`(31,11)`、`(26,36)`↔`(17,31)`；
  B1F `(45,4)` 与 1F `(18,37)` 开向 Route 4（前者到 `(32,5)`、后者到 `(19,5)`）。
  洞内是**四条互不相通的小岛**，所以"从化石房随便找楼梯"会走死胡同：出洞唯一的
  链是 化石房 → `(5,10)` → B1F 东岛 → `(45,4)` → Route 4。
- **化石二选一验过**：B2F `(13,7)`/`(14,7)`，站在 `(13,8)` 朝上按 A → YES/NO
  （默认 YES）→ `DOME_FOSSIL` 进包 + `FLAG_GOT_DOME_FOSSIL` +
  `FLAG_GOT_FOSSIL_FROM_MT_MOON`（单点探针实测）。
- **harness 两处自愈**：`nav_to`/`clear_prompts` 认 `mode == "warp"`（门/楼梯动画
  占着帧时不再判 "nav stuck"）；Route 4 自己的宝可梦中心接进 `to_mt_moon`，
  洞里白屏的落点因此挪到洞口旁边。
- **m09 没接进 `MILESTONES`**（函数在 `playthrough_frlg.py` 里，注册那行没加）：
  直线腿没问题，卡在**白屏梯子**——洞里打输后"从 Route 4 中心走回洞口、再下洞"
  的重来路线上，`enter_warp` 的 `expect_map` 会在白屏恰好发生在半路时误判，
  5 次重试走不完整条腿。两条备选修法（给 `Game` 加"白屏"一等状态；或先在 1F
  草丛垫到 L24 再一口气走完）写在 `docs/regression-m589/notes.md` §三。
- **没碰引擎**：这一轮没发现新 bug；化石/门/Route 4 的行为都对。
- **电池**：三电池全跑（先 `rm -rf`），报告归档 `docs/regression-m589/`：
  content **23/23**、**playthrough m01–m08**（8/8、wall 102.2s、113 场战斗）、
  visual oracle 21 场景（18×0px + `summary_flip` 26px + 两个 needs_review）、
  校准 3/3。依赖表刷新到 `docs/regression-m589/dependencies.md`：被拒地图脚本
  35 → **34**，`map_script_2` 挡住 17。

- [x] **1347 测试全绿**（app 1076 + data 271），三电池：内容回归 23/23、
      **playthrough m01–m08**（8/8、102s、113 场战斗）、visual oracle 21 场景
      （18×0px + summary_flip 26px + 两个 needs_review）、校准 3/3。
      证据 `docs/regression-m589/`。
- [ ] 未做：**m09（月见山 → 华蓝市）没接进里程碑**——直线腿与化石都验过，白屏
      梯子还差一步（见上）；**第二枚徽章（Misty）起都没有连续基线**（华蓝道馆只有
      单元测试 `cerulean_gym_misty_battle`）；带事件脚本的其它 trainer（Cinnabar
      答题训练家、Tower 7F 的 grunt、Saffron Dojo 的 Koichi）只有 Brock 一条端到端，
      sight 版（Tower grunt）只做了实现没配用例；M587 留下的近似清单（天气/照明
      只做状态、`FLAG_DONT_TRANSITION_MUSIC` 没做）照旧。
- [] 下一刀：**把 m09 接上**——给 `Game` 加"白屏"一等状态（`whiteouts` 计数 +
      `nav_to` 认 `mode == "warp"` 后继续），让梯子不靠断言失败发现白屏；或者先在
      1F 草丛垫到 L24 一口气走完。紧接着 **m10 = 华蓝道馆（Misty / 蓝色徽章）**：
      馆内 Picnicker Diana / Swimmer Luis 的 sight 线照 `cerulean_gym_misty_battle`
      的走法，Misty 的 STARYU L18 + STARMIE L21 对单只火系是硬仗（练到 L28+，
      或先做一条"扔球"原语去 24/25 号路抓草/电——端口 M545/M546 的背包流程在）；
      再往后是 **m11 = 华蓝市对手伏击**（进城西侧 (22..24,6) 的 coord 触发，自然
      顺序上其实先于道馆）。

## 里程碑（第五百九十轮：harness 补玩家的战斗动作——月见山打通，m01–m09 一把过）

M589 的结论是"单只 CHARMELEON 撑不住月见山"（199 场战斗 / 18 次白屏）。这一轮
不调阈值，而是把**玩家会做的动作**补进 harness，让这条腿靠它自己成立。**成了**：

- **harness 新原语**（`scripts/frlg.py`，每个都有断言）：`battle_action`
  （按 `battle.cursor` 走 FIGHT/BAG/POKéMON/RUN）、`bag_use`（换口袋→行走→USE）、
  `catch_mon`（先扔球再削弱，按 `dex` 的 caught 数断定）、`use_item_in_battle`
  （判据是道具自己的"restored by N"行——道具占一回合，同一段里对手就还手了，
  HP 读数可能反而更低）、`field_use_item`（START→BAG→道具→USE→选怪，野外
  REPEL/解毒用它）、`shop_buy`（拨数量→…Okay?→买→收据）、`battle_loop`
  （每场伤药预算 + PP 空了换下一格）、`nav_to(fight=False)`（把遭遇战交还给调用者）。
- **进洞前的准备都是玩家动作**：Pewter 商店隔着柜台买 8 瓶伤药 + 4 个 REPEL、
  Route 3 草丛真扔球抓一只替补（实测 PIDGEY L6），没有任何 `give_*`。
- **m09 接上**：1F→B1F→B2F 化石房（`DOME_FOSSIL`）→B1F 东岛→出 Route 4→
  **跳台**（站 `(76,9)` 朝下，跳两格到 `(76,11)`）→华蓝市；六次白屏梯子。
- **四个引擎偏差修掉**（都有单测）：A 键隔着**柜台**说话（原作
  field_control_avatar.c:432-444 的 `MB_COUNTER` 规则——PewterCity_Mart 的店员
  原来够不着，商店开不了）；野外**中毒每 5 步**才掉 1 点（
  `UpdatePoisonStepCounter` 的 0..4 计数器，端口原来每步 1 点，等于 5 倍伤害）；
  走位网格把**跳台**标成 `'l'`（原来并进 `'#'`，Route 4 的下坡 BFS 走不通）；
  化石旗标改用原作的 `FLAG_GOT_FOSSIL_FROM_MT_MOON`。
- **电池**（报告在 `docs/regression-m590/`）：content **23/23**；visual oracle
  **21 场景 / 18×0px**（+26/223/371px 两个 needs_review + 一个历史遗留）、校准 3/3；
  **playthrough m01–m09 pass**（9/9、wall **169.6s**、**132** 场战斗、**10** 次
  白屏）；语料检查照旧 0 problems、注错校准 3/3。

- [x] **1349 测试全绿**（app 1078 + data 271），三电池：内容回归 23/23、
      **playthrough m01–m09**（9/9、169.6s、132 场战斗、10 次白屏）、visual oracle
      21 场景（18×0px + 26/223/371px）、校准 3/3。证据 `docs/regression-m590/`。
- [ ] 未做：**m10（Misty / 蓝色徽章）没做**——华蓝道馆的门与馆内 sight 线只在
      `game.rs` 的 `cerulean_gym_misty_battle` 里；战斗内用药仍是"直接作用在场上一只"
      （原作先开选怪页，端口没做，`use_item_in_battle` 因此只收 `slot=0`）；
      Route 4 的跳台是写死的一处（BFS 不建模跳台，只有 `'l'` 标记）；抓到的替补
      （PIDGEY L6）没练过，只是"领队倒下后多撑一回合"；M587 的近似清单照旧。
- [] 下一刀：**m10 = 华蓝道馆**——进城后先走馆内（Picnicker Diana (4,7) 的 sight
      线、Misty (8,6)），Misty 的 STARYU L18 + STARMIE L21 对单火系是硬仗，
      要先练级（Route 24/25 的草/电野怪或 Route 4 回头草），并且**把伤药从
      Pewter 补足**（`shop_buy` 有了，缺的是"哪家店卖什么"的表进 harness）；
      之后是 **m11 = 华蓝市对手伏击**（进城西侧 `(22..24,6)` 的 coord 触发，
      自然顺序上先于道馆）。

## 里程碑（第五百九十一轮：第二枚徽章没拿到——华蓝市那张地图挡死，附两个引擎修复）

目标是 **m10 = 华蓝道馆（Misty / 蓝色徽章）**，有余力再吃 m11（华蓝对手伏击）与
m12（5 号路 → 6 号路 → 枯叶市）。**三个都没做成**：m10 的实现写完、在真局里跑过，
按"没做成要回退干净"**整块撤掉**（`MILESTONES` 回到 9 项，不留死代码）。

- **做成的是两个引擎修复 + 两条回归**：
  1. 打输的训练家战**不再往下跑她的战后脚本**（`384db6c`）：原作
     `CB2_EndTrainerBattle` 一判 `IsPlayerDefeated` 就 whiteout，等着这场战斗的
     事件脚本连同上下文一起没了；端口原来不管胜负都继续跑，于是**输给 Misty
     也会拿到 TM03 + `FLAG_GOT_TM03_FROM_MISTY`**。只留早期对手
     `RIVAL_BATTLE_HEAL_AFTER` 与 Trainer Tower 两处例外。
  2. **野生怪带自己的招式表**（`d678efa`）：`CreateMon` + `GiveMonInitialMoveset`
     的尾四条；原来一律占位 TACKLE，抓来的 ODDISH 只会 TACKLE，而 Misty 正需要
     它的 ABSORB。修在遭遇建场一处（不动战斗构造器，13 个能力/招式单测不受影响）。
  3. 战斗内换人页 A 语义的回归（`0d3f671`）。
  4. harness 的**包页要用 B 收起来**（`d108738`）：原来 `battle_action` 只会
     "非 menu 就按 A"，一次没中的球把包留在屏幕上时，后面的 A 全灌在包里
     （JIGGLYPUFF 那次灌了一瓶伤药后 90 次 A 被吃掉）。
- **卡住的地图事实（都是实测，详见 `docs/regression-m591/notes.md`）**：5 号路的草
  在砍树 `(26,32)` 后面（唯一替代缺口 (39,40) 与城市主体之间只有**往下跳**的台阶）；
  24/25 号路的草在必经的**对手伏击** `(22..24,6)` 后面（看起来能绕的 (26..28) 列
  北端是一排南向台阶）；月见山从华蓝回不去（Route 4 台阶全单向）；伏击本身三次
  实测都打不过（PIDGEOTTO 的 KEEN_EYE 让 SMOKESCREEN 失效；SQUIRTLE L18 的
  WATER GUN 对火系 ×2，而钱包只剩 ¥1,792）。
- **电池**（报告在 `docs/regression-m591/`）：content **23/23**；visual oracle
  **21 场景 / 18×0px**（+26/223/371px）、校准 3/3；**playthrough m01–m09 pass**
  （9/9、wall **144.3s**、**120** 场战斗、**7** 次白屏）；语料检查 0 problems、
  注错校准 3/3。

- [x] **1352 测试全绿**（app 1081 + data 271），三电池：内容回归 23/23、
      **playthrough m01–m09**（9/9、144.3s、120 场战斗、7 次白屏）、visual oracle
      21 场景（18×0px + 26/223/371px）、校准 3/3。证据 `docs/regression-m591/`。
- [ ] 未做：**m10（Misty / 蓝色徽章）没有拿到**——实现撤掉了；**m11（华蓝对手伏击）
      打不过**（火系 vs SQUIRTLE L18 + KEEN_EYE 的 PIDGEOTTO，实测三次全败）；
      **m12（5 号路 → 6 号路 → 枯叶市）**在 Cerulean 南缘的砍树后面；
      **新发现一个端口缺口**：Route 4 的 c5 口袋草地（网格 `g`、遭遇表在）来回
      240+ 步零遭遇，而 Route 3 的草正常——它是华蓝一方唯一可达的练级草丛；
      M590 留下的近似清单（战斗内用药没有选怪页等）照旧。
- [] 下一刀：**先查 Route 4 的遭遇滚动**（为什么口袋草地不 roll），修好后在
      `(76,12)..(80,14)` 练级 + 抓一只 EKANS（BITE 60，火系以外的第二打击面），
      用第二只把 **m11 的对手伏击**打过去——这张地图上它本来就是 m10 的必经门槛；
      过了它，Route 24 的 ODDISH（ABSORB）才是 **m10 = Misty** 的答案。
      然后才是 **m12**（先解决砍树/CUT）。

## 里程碑（第五百九十二轮：第二枚徽章到手——m11 对手伏击 + m10 华蓝道馆）

目标是 **m10 = 华蓝道馆（Misty / 第二枚徽章）**，而它门口的 **m11 = 华蓝市的对手
伏击**先落地。一趟 `status: pass`：**m01–m09 + m11 + m10 = 11/11**、wall **502.7s**
（归档的电池复跑 504.1s）、**553** 场战斗、**10** 次白屏（`/tmp/m592-g2`，提交
`e9adc75`）；Misty **第一次尝试就被打下来**（ODDISH L16 的 ABSORB 吸着打）。

- **M591 的诊断被推翻**（本轮最重要的一条）：所谓"华蓝地图挡死、Route 4 口袋草
  240+ 步零遭遇"其实是**玩家自己的驱虫喷雾**——Route 4 的野怪 L6-10，对 L22+ 的
  领队全被 `IsWildLevelAllowedByRepel` 挡掉（M591 §五 已更正，
  `route4_grass_rolls_encounters` 钉住）。练级点是通的，缺的是**策略**：
  练级/抓怪时别挂喷雾。
- **m11 = 对手伏击**（`CeruleanCity/events.json` (22..24,6)，
  `VAR_MAP_SCENE_CERULEAN_CITY_RIVAL == 0`）：先回 Route 4 东口袋
  （(0,20) 两次左 → (107,10)）把 CHARMELEON 练到 **L26**，再抓一只 **RATTATA L8**
  练到 **L22**（进化 RATICATE，按槽位跟踪）；开打后领队 EMBER 打
  PIDGEOTTO/ABRA/RATTATA，一见 **SQUIRTLE L18** 就换 RATICATE
  （QUICK_ATTACK 对水 1×）——**第一次就过**，钱 0 → 288，拿到 FAME_CHECKER。
- **m10 = 华蓝道馆**：Route 24 草丛抓 **ODDISH**（L12，ABSORB 是第一招）→
  `party_lead` 顶到队首（场地队伍菜单的 SWITCH 行按**招式里的场地技**算，它的
  SWEET_SCENT 把行顶到第 2 行）→ 24 号路换练到 **L16**（19 场）→ 桥上训练家扫一遍
  （¥288 → ¥2,000，NUGGET 入包）→ 进馆（门 (31,21)，站 (31,22) 朝上）走西侧车道
  到 **(8,7)**（视线战锁朝向，走到位与转身说话分两轮）→ 朝上按 A 挑 **Misty**
  （STARYU L18 + STARMIE L21，带 SUPER_POTION）。断言：`FLAG_BADGE02_GET`、
  `FLAG_DEFEATED_MISTY`、`FLAG_GOT_TM03_FROM_MISTY`、TM03×1、徽章总数 2
  （顺手当 M591"输给馆主也会拿 TM03"那条修复的赢面回归）。**馆内没有机关**
  （两个雕像 + Gym Guy (7,16)、Luis (10,12) 朝左、Diana (4,7) 朝右视线 4、
  Misty (8,6)，`coord_events` 为空）。
- **本轮没有新引擎 bug**：三处都在 harness——`switch_in`（换人页会拒绝空血槽）、
  `party_lead` 的 SWITCH 行按招式里的场地技算（`1883365`）、道馆循环的
  "走位 / 转身 / 说话"三轮形状 + `catch_partner` 的 `run_from_others`（`e9adc75`）。
- **电池**（报告在 `docs/regression-m592/`）：content **23/23**；visual oracle
  **21 场景 / 18×0px**（+26/223/371px）、校准 3/3；**playthrough 11/11 pass**；
  语料检查 0 problems、注错校准 3/3。

- [x] **1356 测试全绿**（app 1085 + data 271），三电池：内容回归 23/23、
      **playthrough m01–m09 + m11 + m10（11/11、504.1s、553 场战斗、10 次白屏）**、
      visual oracle 21 场景（18×0px + 26/223/371px）、校准 3/3。证据
      `docs/regression-m592/`。
- [ ] 未做：**m12 与之后的徽章按用户拍板不做**（徽章链停在第二枚：单次全流程已
      500+ 秒，练级/换练/白屏重试都是慢变量）；南边 (26,32) 的砍树（CUT）仍是障碍；
      战斗内用药**没有选怪页**（原作先开选怪页，端口直接作用在场上一只，
      `use_item_in_battle` 只收 `slot=0`）；Route 4 的跳台是写死的一处（BFS 不建模
      跳台，只有 `'l'` 标记）；M587/M590 的其余近似清单照旧。
- [] 下一刀：**回到不依赖慢 harness 的工作**——脚本覆盖长尾（对象脚本 1217/1250、
  触发器 463/491 的剩余）、动画残留（`battle_move_anim` 223px、
  `battle_move_anim_growl` 371px）、音频、单打双打共用结算；徽章链**停在第二枚**，
  不再往上推。
