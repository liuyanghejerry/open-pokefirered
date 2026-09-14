# M522 — "按旗标变词"的第二批与变量收尾（剧情脚本第四刀）

M521 之后剩的大块是 M519 统计里"只读第一条台词"的那批 NPC：他们脚本的**第二条**
`msgbox` 由 `goto_if_set FLAG_*` / `goto_if_ge VAR_*` 决定，而地图资产只带第一条。
本刀把 `story_text.rs` 从 **44 行做到 80 行**（覆盖 74 个不同的脚本标签），
并把两处仍用故事旗标近似的状态改用 M520 的变量层。

口径同前（`docs/regression-m519/notes.md` §1）；每块独立提交，见 §6。

---

## 1. 台词表 44 → 80 行

`crates/firered-data/src/story_text.rs` 每行 = `(脚本标签, 条件, decomp 文本标签, 文本)`，
`scripts/verify_story_text.py` 从 decomp 重抽并逐字节比对（现报 **80 行 0 diff**、
注入故障校准 **3/3**）。

| 组 | 行数 | decomp 依据 | 条件 |
|---|---:|---|---|
| **七位道馆主**交过 TM 后的徽章讲解 | 7 | `CeruleanCity_Gym/scripts.inc:7-10` 式的 `goto_if_unset FLAG_GOT_TM*` → 讲解段 | `Cond::FlagSet("TM03"/"TM06"/"TM04"/"TM19"/"TM34"/"TM38")`（引擎的发放旗标就是 TM 名） |
| **HM 发放者**的重复台词（HM01/02/03） | 3 | `SSAnne_CaptainsOffice/scripts.inc:4-24`、`SafariZone_SecretHouse`、`Route16_House` | **新增 `Cond::HasItem`**（`CondCtx` 多带一个 `bag`） |
| 三支钓竿的钓鱼人 + 园长 + 自行车店员 | 5 | `VermilionCity_House1/scripts.inc:4-20`、`FuchsiaCity_House2`、`Route12_FishingHouse`、`FuchsiaCity_WardensHouse`、`CeruleanCity_BikeShop` | `Cond::FlagSet("rod_old"/"rod_good"/"rod_super"/"got_hm04"/"got_bicycle")` |
| 妈妈 / 招牌小姐 / 常磐商店店员 / 玉虹茶妇 / 月见山 Miguel | 5 | `PalletTown_PlayersHouse_1F`、`PalletTown`、`ViridianCity_Mart/scripts.inc:43-52`、`CeladonCity_Condominiums_1F`、`MtMoon_B2F` | 旗标 + `VarEq("VAR_MAP_SCENE_PALLET_TOWN_SIGN_LADY", 2)` |
| 希鲁夫公司职员（7F/8F/9F 补三处） | 3 | 各层 `goto_if_ge VAR_MAP_SCENE_SILPH_CO_11F, 1` | `Cond::VarGe(..., 1)` |
| 道场大师与两个 pedestal | 3 | `SaffronCity_Dojo/scripts.inc:4-30` 等 | `Cond::FlagSet("hitmon_dojo")` |
| 希鲁夫门口打瞌睡的守卫 / 口袋迷俱乐部会长 / 餐厅 COIN CASE 男 / 4 号道路鲤鱼王商人 | 4 | `SaffronCity`、`VermilionCity_PokemonFanClub`、`CeladonCity_Restaurant`、`Route4_PokemonCenter_1F` | 旗标 + `Cond::HasItem("COIN_CASE"/"MAGIKARP")` |
| **四天王**战后台词（四间房） | 4 | `PokemonLeague_LoreleisRoom/scripts.inc:53` 等（`FLAG_DEFEATED_*`） | `Cond::TrainerDefeated("ELITE_FOUR_*")` |
| 深红化石怪兽牌 / 常磐老人 / 石英高原中心 | 3 | `FuchsiaCity/scripts.inc:121-124`、`ViridianCity/scripts.inc:168-175`、`IndigoPlateau_PokemonCenter_1F/scripts.inc:26-30` | `FlagSet("FLAG_GOT_DOME_FOSSIL")` / `VarEq("VAR_MAP_SCENE_VIRIDIAN_CITY_GYM_DOOR", 1)` / `FlagSet("sapphire_given")` |

**引擎侧的配套改动**（没有这些，行就是死数据）：

- **商店店员先查分支台词再开店**：原作 `ViridianCity_Mart_EventScript_Clerk`
  在包裹事件后（`VAR_MAP_SCENE_VIRIDIAN_CITY_MART == 1`）**不再卖东西**，
  只说"替我向大木博士问好"（`ViridianCity_Mart/scripts.inc:43-52`）。
- **船长改成自己发 HM01**：原先他靠通用拾取分支（发完人就从地图上消失），
  现在按 `SSAnne_CaptainsOffice/scripts.inc:4-20` 自己给 HM01、置
  `VAR_MAP_SCENE_VERMILION_CITY = 1`，人留在船上（重复对话才是告别台词）。
- **常磐道馆门七枚徽章齐时写 `VAR_MAP_SCENE_VIRIDIAN_CITY_GYM_DOOR = 1`**
  ——常磐老人那句"LEADER 回来了"的武装条件。

---

## 2. 变量收尾

1. **胜利之路四个地板开关**：从故事旗标 `vr_switch_*` 换成 decomp 自己那套变量
   ——按下写 `VAR_MAP_SCENE_VICTORY_ROAD_1F/2F_BOULDER1/2/3F = 100`
   （`VictoryRoad_1F/scripts.inc:28`），地图 OnLoad 只在该值 ≠ 100 时重铺岩石屏障
   （`:7` `call_if_ne`）。`apply_map_onload` 因此多收一个 `vars` 参数。
   **顺带一条口径订正**：这 4 条坐标事件在原作里由推石压板**直接**触发
   （`HandleBoulderActivateVictoryRoadSwitch`，`src/field_control_avatar.c:1076-1094`
   ——它按坐标找脚本，**不看变量门**），玩家踩不到；所以"派发规则认领"数不该把它们
   算进去，真正的执行者是推石机制。
2. **双子岛 B3F→B4F 的冲浪入口**：置 `VAR_MAP_SCENE_SEAFOAM_ISLANDS_B4F = 1`
   （`SeafoamIslands_B3F/scripts.inc:41`），B4F 的 OnFrame 骑完潮水再清零（`:68-82`）
   ——正好是 `UpwardCurrent` 三格的武装条件（= 0）。`enter_map` 记录来源地图。
   **说明**：原作"潮水被石头堵住"用的是 `setmaplayoutindex`（换整张 layout），
   不是变量；本端口继续用两个故事旗标（`seafoam_b3f/b4f_current_stopped`）近似布局，
   这层**没有**对应的 var 可搬——所以只搬了上面那个真正的状态变量。

---

## 3. 剩余坐标触发器（口径收口）

可达图 161 条坐标事件的去向：

| 去向 | 条数 |
|---|---:|
| `run_coord_script` / `badge_guard_tier` 的分派规则认领 | **155** |
| 推石压板直接触发（胜利之路 4 条地板开关，见 §2.1） | 4 |
| TradeCenter 联机（本端口范围外，留"未做"） | 2 |

即"可达坐标触发器"这一项在本刀**收口**：能做的都做了，剩下 2 条是联机地图。

---

## 4. 测试映射（6 条新增 / 1 条改写）

| 测试 | 观测 | 撤销实现后 |
|---|---|---|
| `gym_leaders_explain_the_badge_after_the_tm` | 未发 TM 时道馆主无第二条（对话框空）；置 `TM03` 后同一 NPC 出徽章讲解（含 "Lv. 30"） | FAILED |
| `item_givers_and_clerks_change_their_line_after_the_gift` | 钓竿→钓鱼人换词、包裹→常磐店员换词（且不再开店）、HM01→船长换词 | FAILED |
| `story_reactive_npcs_switch_their_lines` | 第一次对手战→妈妈换词；`VAR_MAP_SCENE_SILPH_CO_11F=1`→9F 护士换词 | FAILED |
| `league_and_plateau_lines_follow_the_story_flags` | 四天王战后有台词；未战则开战 | FAILED |
| `victory_road_barrier_reads_the_map_scene_var` | 变量 0/99 时屏障挡路、100 时通路打开（OnLoad 读变量） | FAILED |
| `seafoam_wash_in_sets_and_clears_its_var` | 从 B3F 进 B4F 时变量为 1；从别处进为 0 | FAILED |
| `victory_road_floor_switch_opens_barrier`（改写） | 旧的 `story_flags` 断言改成 `vars.get(...) == 100` | FAILED |
| `ssanne_captain_teaches_cut`（改写） | 船长现在弹 decomp 的对话框；断言补一句"先关框再开背包" | FAILED |

---

## 5. 统计

| 指标 | M521 后 | **M522 后** |
|---|---:|---:|
| `story_text.rs` 行数（verify 校验 0 diff） | 44 | **80**（覆盖 74 个脚本标签） |
| 可达坐标触发器：派发规则认领 | 155 / 161 | **155 / 161**（余 4 推石 + 2 联机，§3） |
| 可达图引用分类 `GAP` | 454 | **454** |
| `text_fallback`（只读第一条台词） | 492 | **492** |
| 源码点名的脚本标签（资产 1741） | 96 | **97** |
| 剧情脚本行估计 | ~33% | **~34%** |

**口径说明（重要）**：M519 起用的"引用分类"是**类**指标——它只问"这条引用能不能用"；
本刀加的是**深度**（同一条引用在故事推进后要说的话），所以 `GAP`/`text_fallback`
不会因为台词表变厚而动。深度指标就是 `story_text` 行数与"覆盖了多少个脚本标签"。
两条一起看才说明问题：类别上 155/161 触发器 + 158/1688 逐条实现 + 454 待做；
深度上 80 行第二台词（其中 74 个标签）/ 492 条只读第一条的引用。

---

## 6. 提交列表（本刀）

| 提交 | 内容 |
|---|---|
| `db1eef7` | 台词表 44 → 73 行（道馆主徽章说明 / HM 与钓竿 / 小镇 NPC）+ `Cond::HasItem` |
| `1bfbcb8` | 胜利之路开关与海鸣潮状态改用变量层 |
| `3d60ff7` | 台词表 73 → 80 行（四天王 / 化石牌 / 常磐老人 / 石英中心） |
| 最后一笔 | 文档（本文件 + FIDELITY_AUDIT 剧情行 + PROGRESS M522 小节） |

---

## 6.1 电池与数目

| | 结果 |
|---|---|
| `cargo test -p firered-app` | **723 passed / 0 failed**（717 + 6） |
| `cargo test -p firered-data` | **208 passed / 0 failed**（207 + 1） |
| `cargo test -p firered-app --features audio` | **728 passed / 0 failed** |
| `scripts/verify_story_text.py` | **80 行 0 diff**；`--calibrate` **3/3** |
| `scripts/content_regression.py --output /tmp/m522-content` | **13/13 pass** |
| `scripts/playthrough_frlg.py --output /tmp/m522-play` | **m01–m05 全到** |
| `scripts/visual_oracle.py --output /tmp/m522-vo` | **18 场景全 pass**（17 个 0px，`summary_flip` 26px = 0.0677%），校准 **3/3**；本轮只动剧情派发/变量/文本，**无漂移** |

## 7. 仍未做

1. **TradeCenter 的 2 条坐标触发器**：联机地图，本端口范围外（保持"未做"）。
2. **道馆机关**：金黄道馆的传送垫、玉虹道馆的旋转地砖（原作 `.byte` 表 + 传送脚本）、
   双子岛 B3F 的掉洞链仍按简化实现。
3. **金银游戏中心的老虎机**（24 条引用）与**训练家粉丝俱乐部**（10 条 + 需要
   `VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB` 那套粉丝计数）。
4. **`text_fallback` 剩余的 492 条里，仍有约 30 条是"第二条台词"**（其余本就是单句 NPC）：
   主要是百货楼顶的三位饮料赠送（需要售货机链）、玉虹游戏中心的赌徒赠币
   （需要赠币逻辑）、Route 12 钓鱼屋的巨鲤记录牌（需要体型记录系统）。
5. **没有字节码解释器**：`Cond` 现在有 6 种（`TrainerDefeated` / `FlagSet` / `FlagUnset` /
   `VarEq` / `VarGe` / `HasItem`），够本刀用；`setvar`/`compare`/`goto_if_*` 的其余形态
   （`switch`、`goto_if_le/lt/gt`、`addvar`）仍按需加。
