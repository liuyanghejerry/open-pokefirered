# M521 — 坐标触发器与分支台词（剧情脚本第三刀）

M520 建好了"层"（`firered-data::vars` 变量层 + 坐标触发器派发 + `story_text.rs` 台词表），
本刀继续按 M519 的差距清单消费：**触发器从 132/161 认领到 155/161**、
**台词表从 24 行到 44 行**。每一小块独立提交（见 §6 的提交列表）。

口径沿用 M519/M520（见 `docs/regression-m519/notes.md` §1）：可达图 = 从卧室按
warp/connection BFS 的 255 张图；引用 = `objects`/`coord_events`/`bg_events` 的脚本标签，
可达图内 1688 条；触发器 = 可达图内的 161 条 `coord_events`。

---

## 1. 新增/迁移的坐标触发器（23 + 3 + 17 条引用）

"认领"= 该坐标事件的脚本标签被 `run_coord_script`（或 `badge_guard_tier`）的分派规则
覆盖。统计脚本按源码里的 `script == / starts_with / contains / ends_with` 取规则集合。

| 场景 | decomp 依据 | 武装条件（原作） | 本条做了什么 |
|---|---|---|---|
| 招牌小姐的路口 | `PalletTown/scripts.inc:419-433`（场景）+ `:10-35`（OnTransition） | `VAR_TEMP_2 == 1`，由 OnTransition 在 `FLAG_OPENED_START_MENU` 置位后写 | 首见：进图把 NPC 移到 (12,2) 并武装；踩 (13,2) 走"照抄 TRAINER TIPS"过场，置 `VAR_MAP_SCENE_PALLET_TOWN_SIGN_LADY=1`；一次性 |
| 狩猎区柜台三格 | `FuchsiaCity_SafariZone_Entrance/scripts.inc:82-130` | `VAR_TEMP_1 == 0`（进图清空 = 常驻武装） | ¥500 + 30 球 + 600 步改在柜台问（原来只在传送门扣钱，且不复现问句/推回）；YES 付款、NO 与钱不够都推回一格 |
| 宝可梦塔 5F 净化区（17 格） | `PokemonTower_5F/scripts.inc:8-24` | `VAR_TEMP_1`：0=可治愈 / 1=已治愈 | 从写死矩形改成 `PurifiedZone`/`ExitPurifiedZone` 两个标签派发；删掉 `purified_zone_armed` 布尔（`VAR_TEMP_1` 进图清空即"自动武装"） |
| 四座萨芬关卡（12 格） | `Route5_SouthEntrance/scripts.inc:8-47` 等四张图的 `GuardTrigger` 家族 | 共享 `VAR_MAP_SCENE_ROUTE5_ROUTE6_ROUTE7_ROUTE8_GATES == 0` | 给茶 → 置共享变量（其余三关同时失效）；没茶 → 推回一格；删掉两段写死坐标的旧分支 |
| 宝可梦塔 6F 幽灵玛莉露 | `PokemonTower_6F/scripts.inc:4-30` | `VAR_MAP_SCENE_POKEMON_TOWER_6F == 0` | 没 Silph Scope：对话挡下 + 推回上方（`ForcePlayerUp`）；有：脚本野生战 Lv30，战后置变量 |
| 枯叶码头验票（4 格） | `VermilionCity/scripts.inc:174-216` | `VAR_VERMILION_CITY_TICKET_CHECK_TRIGGER == 0`（票检）/ `VAR_TEMP_1 == 0`（回程复位） | 票检搬到触发行；走回下面那排把计数器复位（可反复出示） |
| 深灰市两条走道（7 格） | `PewterCity/scripts.inc:256-282`（向导）/ `:662-681`（助手） | 共享 `VAR_MAP_SCENE_PEWTER_CITY`：向导行 0、助手行 1 | 向导跑完置 1 → **助手那排正好被武装**；赠鞋逻辑抽成 `running_shoes_aide_scene()` 供对象脚本与走道共用 |
| 常磐市三条街区行（4 格） | `ViridianCity/scripts.inc:39-48`（道馆门）/ `:188-196`（私人土地）/ `:202-224`（教学） | 道馆门 `VAR_MAP_SCENE_VIRIDIAN_CITY_GYM_DOOR==0`、私人土地 `..._OLD_MAN==0`、教学 `..._OLD_MAN==1` | 三条都改走派发；教学跑完置 `OLD_MAN=2`（道路打通、女人换词）；道馆门七枚徽章后自动让开（交给传送门的原有门禁） |
| 真新镇大木拦截（2 格） | `PalletTown/scripts.inc:169-183` | `VAR_MAP_SCENE_PALLET_TOWN_OAK == 0` | 标签派发：无怪兽走草丛 → 大木台词 + 领进研究所 |
| 华蓝伏击三格 | `CeruleanCity/scripts.inc:16-44` | `VAR_MAP_SCENE_CERULEAN_CITY_RIVAL == 0` | 标签派发（原来写死 `y==6`）；对手战后把变量推到 1 |
| 深灰博物馆三格 | `PewterCity_Museum_1F/scripts.inc:34-56` | `VAR_MAP_SCENE_PEWTER_CITY_MUSEUM_1F == 0` | M519 的写死矩形改成标签派发（门票变量不变） |
| 双子岛 B4F 逆行潮三格 | `SeafoamIslands_B4F/scripts.inc:143-149` | `VAR_MAP_SCENE_SEAFOAM_ISLANDS_B4F == 0` | 踩到回程格被潮水再推一格北（`Movement_WalkUp`） |
| 船 / 塔 2F / 希鲁夫 7F·11F 的对手 walk-on（9 格） | `SSAnne_2F_Corridor/scripts.inc:4-22`、`PokemonTower_2F/scripts.inc:8-20`、`SilphCo_7F/scripts.inc:20-33`、`SilphCo_11F/scripts.inc:46-60` | 各自的 `VAR_MAP_SCENE_*` | 走到伏击行即开同一场战斗（`story_rival_walk_on`），不必再按 A 对话 |

**统计**：可达坐标触发器 **155 / 161 已被派发规则认领**（M519 结束 43、M520 结束 132）。
余下 6 条 = TradeCenter 联机 2 条（不在本端口范围）+ 胜利之路 1F/2F/3F 的地板开关 4 条
（由推石压板机制处理，玩家踩不到）。

---

## 2. 分支台词表（24 → 44 行）

`crates/firered-data/src/story_text.rs` 每行 = `(脚本标签, 条件, decomp 文本标签, 文本)`，
`scripts/verify_story_text.py` 从 decomp 重新抽取并逐字节比对。本刀新增 20 行：

| 组 | 行数 | decomp 依据 | 条件 |
|---|---:|---|---|
| 希鲁夫公司职员改口（3F/4F/5F/6F×3/7F×2/10F） | 11 | 各层 `scripts.inc` 的 `goto_if_ge VAR_MAP_SCENE_SILPH_CO_11F, 1` | `Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1)` |
| 实验室右手招牌 | 1 | `PalletTown_ProfessorOaksLab/scripts.inc:1291-1296` | `Cond::VarGe("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB", 6)` |
| `MSGBOX_YESNO` 型 NPC（是/否两条回复）×4 | 8 | `PewterCity/scripts.inc:617-623`、`LavenderTown/scripts.inc:11-17`、`ViridianCity/scripts.inc:150-157`、`FuchsiaCity_SafariZone_Entrance/scripts.inc:194-201` | `Cond::VarEq("VAR_RESULT", 1/2)` |

- `Cond` 新增 **VarGe**（`goto_if_ge VAR_x, n` 的语义）。
- 新增 `story_text::is_question(script)`：以 `VAR_RESULT` 为条件的脚本 = 一句问句 + 两个
  分支回复；引擎先弹资产里那条问句（YES/NO 选项窗），答案写进 `VAR_RESULT`
  （**1 = YES / 2 = NO，0 表示本次尚未回答**——本端口的编码，原作这里只有 0/1），
  再查表出回复。新增 `ChoiceAction::StoryQuestion(标签)`。
- 校验器同步支持"一问两答"：行文本只要落在该脚本的任一条 `msgbox` 文本里即算通过。
  现报 **44 行 0 diff**，注入故障校准 **3/3**。

---

## 3. 变量层的一处补强与一处收尾

- `start_menu_opened`（decomp `FLAG_OPENED_START_MENU`，0x2BE）落地：第一次打开 START
  菜单时置位并进存档；招牌小姐的武装读它。**没有**用 `story_flags`——
  `debug_proto` 的黄金轨迹会快照 `st.flags`，加一条旗标会让既有轨迹"无故"变化。
- `PushPlayerBack` 从"固定往下推一格"改成带方向（`push_player_back(Direction)`）：
  实验室南排要往上（`Movement_PlayerWalkUp`）、宝可梦塔幽灵要往上、其余往上来的场景
  往下。方向由各自的 movement 脚本决定。

---

## 4. 测试映射（9 条新增 / 1 条改写）

| 测试 | 观测 | 撤销实现后 |
|---|---|---|
| `sign_lady_arms_after_the_start_menu` | 没开过菜单：踩 (13,2) 静默且变量为 0；开菜单后进图她移到 (12,2)、踩格出"照抄 TRAINER TIPS"、变量置 1、再踩静默 | FAILED |
| `safari_counter_row_asks_for_the_fee` | 柜台上 YES → 扣 ¥500 + 30 球 + 600 步；再走传送门不二次收费；钱不够 → "Not enough money!" + 推回；NO → "Please come again!" + 推回 | FAILED |
| `pewter_guide_then_aide_arm_each_other` | 向导行把 `VAR_MAP_SCENE_PEWTER_CITY` 推到 1；助手行只在 1 时武装并发鞋、NPC 退场；0 时静默 | FAILED |
| `silph_staff_change_lines_after_the_rockets_leave` | 10F/6F 职员：变量 0 时"Waaaaa! I'm scared!"，置 1 后改口 | FAILED |
| `lab_sign_switches_on_the_lab_scene_var` | 实验室右手招牌在图鉴变量 ≥ 6 后换文案 | FAILED |
| `yes_no_npcs_answer_with_their_branch_line` | 虫迷：YES → "That's right!"（`VAR_RESULT == 1`）、NO → REPEL 台词（`== 2`）；小女孩 YES → "believers" | FAILED |
| `rival_walk_on_rows_start_the_same_battles` | 船 2F 伏击行 → `RIVAL_SS_ANNE_CHARMANDER` 战斗；塔 2F 行 → 战斗/遭遇 | FAILED |
| `tea_opens_saffron_gates`（改写） | 追加：给茶后共享变量为 1，且 Route 5 的守卫行静默 | FAILED |
| `tower_ghost_scope_and_flute`（改写） | 旧断言读 `notice`；新实现按原作弹对话框并把玩家推回上方，断言随之改 | FAILED |

`purified_zone_armed`、两段写死关卡、写死的大木拦截/华蓝伏击/博物馆/码头验票/深灰两条
走道的坐标判断**已删除**——现在都由坐标事件的标签与 `vars` 决定。

---

## 5. 统计（相对 M520）

| 指标 | M519 后 | M520 后 | **M521 后** |
|---|---:|---:|---:|
| 可达图引用分类：`GAP`（带逻辑、未实现） | 542 → 487 | 483 | **454** |
| `hand`（逐条实现，含形状匹配） | 40 + 69 | 42 + 69 | **89 + 69** |
| `text_fallback`（只读第一条台词） | 494 | 494 | **492** |
| 可达图覆盖（把只读第一条也算上） | 68.2% | — | **70.9%** |
| 源码点名的脚本标签（资产 1741） | 79 | 79 | **96** |
| 可达坐标触发器被派发规则认领 | 43 / 161 | 132 / 161 | **155 / 161** |
| 分支台词表行数（`verify_story_text.py` 校验） | 24 | 24 | **44** |

剧情脚本行的估计：**~32% → ~33%**（依据同上表；`GAP` 仍以"带逻辑但没实现"计，
`text_fallback` 里还有一批按旗标改台词的第二条没接）。

---

## 5.1 电池与数目

| | 结果 |
|---|---|
| `cargo test -p firered-app` | **717 passed / 0 failed**（710 + 7） |
| `cargo test -p firered-data` | **207 passed / 0 failed** |
| `cargo test -p firered-app --features audio` | **722 passed / 0 failed** |
| `scripts/verify_story_text.py` | **44 行 0 diff**；`--calibrate` **3/3** |
| `scripts/content_regression.py --output /tmp/m521-content` | **13/13 pass** |
| `scripts/playthrough_frlg.py --output /tmp/m521-play` | **m01–m05 全到** |
| `scripts/visual_oracle.py --output /tmp/m521-vo` | **18 场景全 pass**（17 个 0px，`summary_flip` 26px = 0.0677%），校准 **3/3**；本轮只动剧情派发与文本，**无漂移** |

**踩到的坑（登记以免重演）**：`SaveState` 新增字段（`start_menu_opened`）后，
`crates/firered-data/src/save.rs` 的 `sample_state()` 测试夹具要同步补字段，
否则 `-p firered-data` 编不过——而这条只在 `cargo test -p firered-data` 的**完整输出**里
看得到，用 `grep "test result"` 过滤会把编译错误吞掉。修好后 207 全绿。

## 6. 提交列表（本刀）

| 提交 | 内容 |
|---|---|
| `3903d4c` | 招牌小姐与狩猎区柜台（+ `start_menu_opened` 字段、`SafariEntry`） |
| `8e573ec` | 宝可梦塔 5F 净化区与四座萨芬关卡改走坐标触发器 |
| `44b3a32` | 宝可梦塔 6F 幽灵、枯叶码头验票、深灰两排走道改走触发器 |
| `77b4981` | 分支台词表 24 → 36 行（希鲁夫职员 + 实验室招牌，`Cond::VarGe`） |
| `8aae122` | YES/NO 型 NPC 的两个分支回复（台词表 36 → 44 行，`is_question`） |
| `35c0ee3` | 再消费 23 条坐标触发器（街区拦截 / 伏击 / 潮水 / 对手 walk-on） |
| `bcff5dc` | 文档（本文件 + FIDELITY_AUDIT 剧情行 + PROGRESS M521 小节）+ `save.rs` 夹具补字段 |
| `033cee7` | 还原测试产物 `crates/firered-app/save.json`（跑测试会重写它，按约定不入库） |

---

## 7. 仍未做

1. **TradeCenter 的 2 条**（联机地图，本端口范围外）。
2. **胜利之路 4 条地板开关**：原作是"石头落进开关"的触发器，本端口的推石压板
   （`HandleBoulderActivateVictoryRoadSwitch`）已覆盖效果，但玩家踩上去的路径没有。
3. **`text_fallback` 里仍按旗标变词的那批**（希鲁夫之外还有：`CeruleanCity_House2`、
   `Route11_EastEntrance_2F` 的双筒望远镜、`Route12_FishingHouse` 的巨鲤记录牌等）——
   后者需要"体型记录"系统才有第二句。
4. **Seafoam B3F/B4F 的 `VAR_MAP_SCENE_SEAFOAM_ISLANDS_B4F` 复位**未接
   （原作靠 `Special_SeafoamB4F_CurrentStopped` 之类改写）；本端口用故事旗标近似。
5. **没有字节码解释器**：仍是逐条手写；`setvar`/`compare`/`goto_if_*` 只实现了本端口
   用得到的语义（`Cond` 四种 + `VarStore`）。
