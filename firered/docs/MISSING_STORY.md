# 缺失剧情挖掘：七岛 / 南岛 / 票务事件（方向 A 调研文档）

目标：把 ROM 中全部未实现剧情（七岛主线与支线、票务传说事件、联机边界）
从参考反编译库挖成可实现规格。本文档随调研推进逐节充实；每节最终形态
= 触发链 / 旗标 / 地图 / NPC / 战斗 / 道具 / 文本 / 引擎需求 / 工作量档。

源材料（参考库只读）：
- `data/maps/<Map>/{map.json,scripts.inc,text.inc}` — 每图事件对象、
  地图脚本字节码、文本
- `include/constants/flags.h` — 剧情旗标（下表）
- `src/data/trainers.h`、`data/battle_scripts_1.s` — 训练家与战斗脚本
- ROM 侧验证：`docs/ROM_ANALYSIS.md` 工具链（GhidraMCP + thumb_disasm）

我方现状基线（PROGRESS.md）：M29 已转换七岛**地图/渡轮网**资产；
剧情触发层 161 项归档暂缓（M244：三岛自行车帮/五岛仓库/冰瀑
Lorelei/MtEmber 密码/Tanoby 谜题/EmberSpa 治疗垫等）。

## 1. 地图总量清单

以 `data/maps/map_groups.json` 全组关键词扫描（ISLAND/NAVEL/BIRTH/
TANOBY/TOWER/VAULT/EMBER/HARBOR/CAPE/…）：**163 张相关地图**
—— 户外/事件层：TownsAndRoutes 25 + SpecialArea 49 + Dungeons 32 = 106；
室内：57（Indoor{One..Seven}Island + IndoorXxxIslandRoute）。
代表：MtEmber_RubyPath 系 8 图、RocketWarehouse、DottedHole 6 图
（含 SapphireRoom）、IcefallCave 4 图、BerryForest、LostCave 14 图、
TanobyChambers 7 图、SevaultCanyon_TanobyKey、NavelRock 19 图
（含 Summit/Harbor）、BirthIsland_Exterior/Harbor、TrainerTower、
PatternBush、AlteringCave、DunsparceTunnel、EmberSpa。

**注意**：FRLG 没有独立 Southern Island / Faraway Island 地图目录
（grep 全库仅文本提及）。Lati@s 为 HOF 后**游走战**；`FLAG_RECEIVED_
OLD_SEA_MAP`(0x2A9) 在 FRLG 疑似死码——是否消费待 Ghidra 证实（§6.3）。

## 2. 剧情旗标簇（flags.h 实测编号）

### 主线（Celio 委托链）
| 旗标 | 值 | 语义 |
|---|---|---|
| `FLAG_SEVII_DETOUR_FINISHED` | 0x2A1 | 一岛始发委托链完成（送 Meteorite 前奏） |
| `FLAG_VISITED_TWO_ISLAND` | 0x2A2 | 两岛初访（Lostelle 剧情前置） |
| `FLAG_RESCUED_LOSTELLE` | 0x2A3 | Berry Forest 救回 Lostelle |
| `FLAG_TWO_ISLAND_SHOP_INTRODUCED/_EXPANDED_1..3` | 0x29D–0x2A0 | 两岛商店解锁/三次扩建 |
| `FLAG_GOT_RUBY` | 0x2DD | 红宝石到手（MtEmber RubyPath） |
| `FLAG_UNLOCKED_ROCKET_WAREHOUSE` | 0x2D6 | 五岛火箭仓库开门 |
| `FLAG_DEFEATED_ROCKETS_IN_WAREHOUSE` | 0x2D5 | 仓库火箭团清场 |
| `FLAG_TALKED_TO_LORELEI_AFTER_WAREHOUSE` | 0x2D4 | 冰瀑洞 Lorelei 仓库后对话 |
| `FLAG_RECOVERED_SAPPHIRE` | 0x2DC | 蓝宝石回收（DottedHole→仓库→Gideon） |
| `FLAG_SYS_SEVII_MAP_123 / _4567` | SYS+0x45/46 | 地图App 分区解锁 |
| `FLAG_SYS_UNLOCKED_TANOBY_RUINS` | SYS+0x49 | Tanoby 遗迹解锁（TanobyKey） |

### 票务与传说（Wonder Card 簇）
| 旗标 | 值 | 语义 |
|---|---|---|
| `FLAG_RECEIVED_AURORA_TICKET` | 0x2A7 | 极光票（→Birth Island Deoxys） |
| `FLAG_RECEIVED_MYSTIC_TICKET` | 0x2A8 | 神秘票（→Navel Rock Lugia/Ho-Oh） |
| `FLAG_RECEIVED_OLD_SEA_MAP` | 0x2A9 | 旧海图（远岛梦幻——FRLG 存疑，见 §1） |
| `FLAG_SHOWN_MYSTIC/AURORA_TICKET` | 0x2F0/0x2F1 | 向水手出示（开航） |
| `FLAG_ENABLE_SHIP_NAVEL_ROCK / _BIRTH_ISLAND` | SYS+0x4A/4B | 渡轮常驻航线 |
| `FLAG_FOUGHT_LUGIA / HO_OH` | 0x2F2/0x2F3 | 战斗触发记录 |
| `FLAG_LUGIA/HO_OH/DEOXYS_FLEW_AWAY` | 0x2F5/2F6/2F7 | 击败/逃走收尾 |
| `FLAG_FOUGHT_DEOXYS` | 0x2E4 | 同上 |
| `FLAG_HIDDEN_ITEM_NAVEL_ROCK_SUMMIT_SACRED_ASH` | 隐藏道具+160 | 山顶圣灰 |

### 支线旗标（部分）
`FLAG_GOT_TEA`0x2A6（主大陆）之外：`FLAG_GOT_TOGEPI_EGG`0x2DA /
`FLAG_NO_ROOM_FOR_TOGEPI_EGG`0x2DB（Water Path 民家）、
`FLAG_GOT_NEST_BALL_FROM_WATER_PATH_HOUSE_1`0x2D9、
`FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE`0x2E3（DottedHole 前置）、
`FLAG_GOT_NUGGET_FROM_DUNSPARCE_TUNNEL`0x2E2（三岛洞）、
`FLAG_NO_ROOM_FOR_TM42_AT_MEMORIAL_PILLAR`0x2D7（Resolution Pillar）、
`FLAG_LEARNED_ALL_MOVES_AT_CAPE_BRINK`0x2E1 + 终极招
`FLAG_TUTOR_FRENZY_PLANT/BLAST_BURN/HYDRO_CANNON`0x2DE–0x2E0、
教学招 0x2C0–0x2CE（外面前辈）、`FLAG_GOT_POWDER_JAR`0x2BB
（Berry Forest 粉末罐）、`FLAG_GOT_MOON_STONE_FROM_JOYFUL_GAME_
CORNER`0x2FB、`FLAG_GOT_EVERSTONE_FROM_OAKS_AIDE`0x2FA +
`FLAG_TALKED_TO_OAKS_AIDE_IN_VERMILION`0x2F9、
`FLAG_LEARNED_YES_NAH_CHANSEY`0x2D8（五岛 Channel? 待核）、
化石复活 `FLAG_REVIVED_DOME/HELIX/AMBER`0x2EC–0x2EE。
隐藏道具簇：`FLAG_HIDDEN_ITEM_SEVEN_ISLAND_TANOBY_RUINS_HEART_SCALE*`
（+64..67）、TRAINER_TOWER 珍珠/树果（+185..187）等。

## 3. 主线旗标链（初排，待 scripts.inc 逐图核实）

```
乘船到一岛（FLAG_GOT_SS_TICKET 0x234）
→ Celio 委托（Meteorite）→ SEVII_DETOUR_FINISHED 0x2A1
→ 三岛支线：自行车帮闹事 → DunsparceTunnel/ BerriForest 救 Lostelle
   （VISITED_TWO_ISLAND 0x2A2 → RESCUED_LOSTELLE 0x2A3）
→ 主大陆推进剧情（GYM 徽章数门控）
→ MtEmber RubyPath（需 Strength）→ GOT_RUBY 0x2DD → 交 Celio
→ 四岛支线：IcefallCave 助 Lorelei
→ 五岛：RocketWarehouse（UNLOCKED 0x2D6 → DEFEATED 0x2D5
   → LORELEI_AFTER_WAREHOUSE 0x2D4）
→ 六岛：DottedHole（RUIN_VALLEY_BRAILLE 0x2E3 用居合斩）→ Sapphire
   被 Gideon 抢走 → 五岛仓库二次战 → RECOVERED_SAPPHIRE 0x2DC
→ 双宝石交 Celio → Network Machine 完成 → 可与 Hoenn 通联（收尾）
```
细节待挖：每步的地图脚本入口、门控变量（badge/count/vars）、
Celio 对白分页、渡轮 NPC 状态机。

## 4. 支线章节目录（逐节挖掘队列）

- [ ] §4.1 三岛：自行车帮（Bikers）+ Bond Bridge
- [ ] §4.2 两岛：Lostelle 救援（Berry Forest 内 SmallPT? 王者证?）+ 商店扩建
- [ ] §4.3 四岛：IcefallCave Lorelei + 火箭杂兵
- [ ] §4.4 五岛：RocketWarehouse 双阶段（密码门/管理器 Athena?）
- [ ] §4.5 六岛：DottedHole + PatternBush + AlteringCave（联动 e-Reader?）
- [ ] §4.6 七岛：Tanoby 遗迹七室（Unown 按室分布）+ SevaultCanyon TanobyKey
- [ ] §4.7 LostCave 14 室（怪力后轮 + Susie?）
- [ ] §4.8 Resolution Pillar（TM42）、Water Path 民家（Togepi Egg/Nest Ball）
- [ ] §4.9 Cape Brink 终极招教学 + Move Tutor（主大陆推进后）
- [ ] §4.10 Joyful Game Corner（月石）+ Oaks Aide（Vermilion Everstone）
- [ ] §4.11 Trainer Tower（七岛，竞速挑战系统——引擎需求大）
- [ ] §4.12 Trainer Hill（Kanto? 实为 Emerald 专属——待证伪/删除）
- [ ] §4.13 Ember Spa（治疗垫——M277 已做同类）
- [ ] §4.14 DunsparceTunnel 三岛（Nugget）

## 5. 票务传说事件（MysticTicket / AuroraTicket / Old Sea Map）

- [ ] §5.1 Navel Rock：19 图迷宫 + Summit 双传说（Lugia Lv70/
      Ho-Oh Lv70 二选一路径）+ Sacred Ash；触发=出示 MYSTIC_TICKET
      （Vermilion 渡轮水手，0x2F0→SYS+0x4A）
- [ ] §5.2 Birth Island：Exterior 三角形解谜（30 步推三角）→ Deoxys Lv30
      （形态随版本：FRLG=Attack? 待核）；触发=AURORA_TICKET 0x2F1
- [ ] §5.3 Old Sea Map / 南岛：FRLG 是否存在消费逻辑——Ghidra 查
      0x2A9 与 0x2A9 相关读点；Lati@s 游走战旗标链（HOF 后）待挖

## 6. 联机边界（引擎外）

Trade Center / Record Corner / BattleColosseum_2P/4P / Union Room /
Wireless 迷你游戏——需要 GBA 连接环境（PROGRESS ⑥ 归档）。本文档
仅列地图与入口旗标，不做规格。

## 7. 调研产出的机制级新发现（实施另立项）

- **Deoxys 形态覆写**（pokemon.c:67 `GetDeoxysStat`、:1640 表）：
  FRLG 战斗内为 **Attack 形态 50/180/20/150/180/20**——ROM 的
  species_info 表存 Normal 数值，计算时按版本覆写。我方表数据与 ROM
  表一致（旧审计无误），但**缺少该覆写**：我方 Deoxys 战斗种族值错误。
  Birth Island 事件（§5.2）实现时必须同修。
- **Lati@s 游走机制**：FRLG 无南岛地图（§1），Lati@s 为 HOF 后
  在 Kanto 随机游走的战斗（全库无 LATI 地图/NPC 特判，细节待
  battle 主循环挖掘）。我方引擎完全无"游走宝可梦"概念——新机制。
- **EFFECT_RETURN = 121 = 0x79**：与 ROM `cmp r0,#0x79` 交叉吻合，
  M283 字节级验证闭环。

## 8. 挖掘状态

| 章节 | 状态 |
|---|---|
| §1–3 清单/旗标/主线链 | 初稿（本轮） |
| §7 机制级新发现 | Deoxys 覆写 / Lati@s 游走 / RETURN 交叉验证（本轮） |
| §4.1–4.14 支线 | 待挖 |
| §5.1–5.3 票务事件 | 待挖 |
| §6 联机 | 仅清单 |
