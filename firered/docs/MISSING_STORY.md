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
（grep 全库仅文本提及）。HOF 后的游走传说实为**三圣兽**（roamer.c，
见 §5.3）；Lati@s 未见任何遭遇/游走引用（存疑，§5.3）；
`FLAG_RECEIVED_OLD_SEA_MAP`(0x2A9) 定案死码（§5.3）。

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
| `FLAG_RECEIVED_OLD_SEA_MAP` | 0x2A9 | 旧海图（**定案死码**，§5.3） |
| `FLAG_SHOWN_MYSTIC/AURORA_TICKET` | 0x2F0/0x2F1 | 向水手出示（开航） |
| `FLAG_ENABLE_SHIP_NAVEL_ROCK / _BIRTH_ISLAND` | SYS+0x4A/4B | 渡轮常驻航线 |
| `FLAG_FOUGHT_LUGIA / HO_OH` | 0x2F2/0x2F3 | 战斗触发记录 |
| `FLAG_LUGIA/HO_OH/DEOXYS_FLEW_AWAY` | 0x2F5/2F6/2F7 | 击败/逃走收尾 |
| `FLAG_FOUGHT_DEOXYS` | 0x2E4 | 同上 |
| `FLAG_HIDDEN_ITEM_NAVEL_ROCK_SUMMIT_SACRED_ASH` | 隐藏道具+160 | 山顶圣灰 |

### 支线旗标（部分）
`FLAG_GOT_TEA`0x2A6（主大陆）之外：`FLAG_GOT_TOGEPI_EGG`0x2DA /
`FLAG_NO_ROOM_FOR_TOGEPI_EGG`0x2DB（五岛 Water Labyrinth 徒步客，§4.8c）、
`FLAG_GOT_NEST_BALL_FROM_WATER_PATH_HOUSE_1`0x2D9、
`FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE`0x2E3（DottedHole 前置）、
`FLAG_GOT_NUGGET_FROM_DUNSPARCE_TUNNEL`0x2E2（三岛洞）、
`FLAG_NO_ROOM_FOR_TM42_AT_MEMORIAL_PILLAR`0x2D7（五岛 Memorial
Pillar，§4.8a）、
`FLAG_LEARNED_ALL_MOVES_AT_CAPE_BRINK`0x2E1 + 终极招
`FLAG_TUTOR_FRENZY_PLANT/BLAST_BURN/HYDRO_CANNON`0x2DE–0x2E0、
教学招 0x2C0–0x2CE（外面前辈）、`FLAG_GOT_POWDER_JAR`0x2BB
（华蓝市 5 号民宅，§4.2 勘误）、`FLAG_GOT_MOON_STONE_FROM_JOYFUL_GAME_
CORNER`0x2FB、`FLAG_GOT_EVERSTONE_FROM_OAKS_AIDE`0x2FA +
`FLAG_TALKED_TO_OAKS_AIDE_IN_VERMILION`0x2F9、
`FLAG_LEARNED_YES_NAH_CHANSEY`0x2D8（=仓库口令 YES NAH CHANSEY
知情旗，§4.5 破译）、
化石复活 `FLAG_REVIVED_DOME/HELIX/AMBER`0x2EC–0x2EE。
隐藏道具簇：`FLAG_HIDDEN_ITEM_SEVEN_ISLAND_TANOBY_RUINS_HEART_SCALE*`
（+64..67）、TRAINER_TOWER 珍珠/树果（+185..187）等。

## 3. 主线旗标链（§4/§5 各节已逐段核实）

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
细节待挖：MtEmber RubyPath 逐图、Celio 交付对白分页、渡轮 NPC
状态机与 badge/count 门控（这些属实现期抄录级，链路本身已闭环）。

## 4. 支线章节目录（逐节挖掘队列）

### §4.1 三岛：自行车帮占领 + 反抗团（四幕状态机出土）

- **对象体系**：BIKER1..n（占领者）vs ANTIBIKER1/2（本岛居民"反抗团"，
  Kanto Rider Federation 口吻的港口女也是状态叙事位）。
- **场景**（`ThreeIsland/scripts.inc`，386 行）：玩家/居民撞见 Biker
  争吵 → `ThreeIsland_EventScript_BikerArgumentScene`（走位+左右
  对话，`VAR_TEMP_1` 分支站位）→ 战斗驱离阶段（`VAR_MAP_SCENE_
  THREE_ISLAND` 分 0..4 幕推进，4=自行车帮离岛）→ 抗 Bike 派居民
  赠 **FULL_RESTORE**（`FLAG_GOT_FULL_RESTORE_FROM_THREE_ISLAND_
  DEFENDER`，重复领取有独立分支）。
- **状态残留**：`ThreeIsland_OnTransition`：RESCUED_LOSTELLE 已置 →
  隐藏反抗团；scene=4 → 反抗团 movementtype 改 LOOK_AROUND。
- **港口叙事位**（Port/scripts.inc）：女市民按两级状态分对白
  （scene≥4 自行车帮走了 / GAME_CORNER≥2 Lostelle 找到了 / 初始
  "我要报警"）；Port ON_TRANSITION 还 **setflag SEVII_DETOUR_FINISHED
  + clearflag FLAG_SYS_PC_STORAGE_DISABLED**。
- **状态机**（378 行主链读毕）：四幕由 `VAR_MAP_SCENE_THREE_ISLAND`
  推进——0 初始对峙 →（对话触发 `BikerArgumentScene`，Paxton 挺身
  对线）→ 3=Paxton 争吵幕 → **战斗触发器组**
  （`BattleBikersTriggerLeft/MidLeft/...` 踩点行 → BattleBikersScene
  连战 BIKER3..6）→ 全灭 removeobject×4 → `scene=4`（自行车帮离岛，
  反抗团改 LOOK_AROUND，港口女换词）。
- **新发现｜PC 储存箱禁用**：初访七岛期间 `FLAG_SYS_PC_STORAGE_
  DISABLED` 是置位状态（原版防止渡假期存取箱），Port 过渡时解除——
  我方引擎需同款门控。
- 待细挖：BondBridge 追战细节、Biker 对象旗位、与 Lostelle 链的
  先后咬合。

### §4.2 两岛：Lostelle 救援链（全链出土）

- **链路**：Celio 委托到达两岛（`TwoIsland_OnTransition` →
  `FLAG_VISITED_TWO_ISLAND` 0x2A2）→ Joyful Game Corner 父亲求助
  （ON_FRAME scene=0 触发 HelpFindLostelleScene）→ 三岛 Berry Forest
  找 Lostelle → 回游戏中心团聚。
- **BerryForest 核心脚本**（62 行全译）：
  Lostelle 求助 → 惊叹/张望走位 → "它又来了" → HYPNO 啸声 →
  **`setwildbattle SPECIES_HYPNO, 30` + `dowildbattle`**（普通野战，
  可捕捉！）→ 致谢 → **IAPAPA_BERRY** 报酬（满包分支：改为提示
  Berry Pouch 满——背包满不阻断剧情）→ 性别称谓
  （`special BufferBigGuyOrBigGirlString`）→ 双 setflag（RESCUED +
  HIDE_IN_FOREST）→ **直接 `warp MAP_TWO_ISLAND_JOYFUL_GAME_CORNER,
  6,6` 自动送回家**。
- **团聚**（JoyfulGameCorner）：scene=2 → ON_FRAME FoundLostelleScene
  （父女对白）；月石事件后（0x2FB）→ ON_TRANSITION `setobjectxyperm`
  重排父女站位 + scene=4。
- **两岛商店**（`TwoIsland_EventScript_SetShopState`）：四级
  （默认 → INTRODUCED → EXPANDED_1/2/3）按 RESCUED_LOSTELLE /
  SYS_GAME_CLEAR / SYS_CAN_LINK_WITH_RS 分层解锁——商店进货表
  随级变化（进货表在 mart 数据，实现期抄）。
- **勘误**：`FLAG_GOT_POWDER_JAR` 0x2BB 的发放点在**华蓝市 5 号民宅**
  （CeruleanCity_House5），不在 Berry Forest——旧记录订正。
- **引擎需求**：Hypno 野战复用现有遇敌；跨图自动传送收尾；商店
  多级货表；ON_FRAME 场景分派（我方已有 intro 链类似机制）。

### §4.3 四岛：Icefall Cave（Lorelei 被围）——主流程出土

- **图**：Entrance / 1F / B1F / Back（Back 需 **HM07 瀑布** 上瀑进入）。
- **新机制 A｜碎冰层**：1F 薄冰按步碎裂/踏破——`src/field_tasks.c:51`
  `sIcefallCaveIceCoords[]` 坐标表 + `IcefallCaveIcePerStepCallback`
  （STEP_CB_ICE 注册于 field_tasks）+ `SetIcefallCaveCrackedIceMetatiles`
  进图重铺。我方无此 per-step 场效机制。
- **场景**（`IcefallCave_Back/scripts.inc` 全出土）：三枚火箭对象
  （map.json 常态旗 `FLAG_HIDE_ICEFALL_CAVE_ROCKETS`=0x08D）各自挂
  同一场景脚本（对话即触发）：Lorelei 对峙对白 → 惊叹号+逼近走位 →
  `trainerbattle_no_intro TRAINER_TEAM_ROCKET_GRUNT_45` → Lorelei
  放 Lapras 威慑（cry） → 火箭供出"五岛仓库" → 三人退场
  （removeobject）→ Lorelei 致谢。
  - **连锁旗**：`setflag FLAG_HIDE_RUIN_VALLEY_SCIENTIST`（六岛
    Ruin Valley 科学家退场——仓库密码链待核）、
    `clearflag FLAG_HIDE_LORELEI_IN_HER_HOUSE`（Lorelei 回四岛家）、
    `VAR_MAP_SCENE_ICEFALL_CAVE_BACK=1`（ON_TRANSITION 据此隐藏
    Lorelei；此后她的对象脚本只剩致谢一句）。
  - **待考**：0x08D 全库无 setflag——火箭战后重入的持久隐藏在原版
    如何达成存疑（removeobject 非持久）。我方实现用持久旗即可。
- Lorelei 前置对话（她家/一岛）与进入 Back 的瀑布使用点待细挖。

### §4.4 五岛：Rocket Warehouse——主流程出土

- **脚本**（173 行全读）：
  - ON_LOAD：若 `TRAINER_TEAM_ROCKET_ADMIN` 已败 → `setmetatile`
    (26,20)/(27,20) 换 Arrow_Up 图块（**重入捷径**）——需要 metatile
    运行时覆写 + 持久化。
  - **Gideon**（ Scientists）：`trainerbattle_single
    TRAINER_SCIENTIST_GIDEON` → 败后 `setflag FLAG_RECOVERED_SAPPHIRE`
    + `giveitem ITEM_SAPPHIRE`；若 `FLAG_SYS_CAN_LINK_WITH_RS` 已置
    → 追加"红发少年"对话 + `famechecker FAMECHECKER_GIOVANNI, 5`
    （**名士卡系统钩子**——我方无 FameChecker）。
  - **Admin1**：战败后按玩家 X 坐标分支走位到开关 → SE_PIN →
    SetArrowsForReEntry → `special DrawWholeMapView` 全图重绘 →
    "以后可以从这边回来"。
  - **Admin2**：战败 → removeobject×4（两 Grunt+双 Admin）→
    `setflag FLAG_HIDE_FIVE_ISLAND_ROCKETS`（持久清场）→
    scene=1 + `FLAG_DEFEATED_ROCKETS_IN_WAREHOUSE`。
  - 笼子（未解=宝可梦被关/解后=逃逸）、电脑（告示文本）。
- **训练家 id**：TEAM_ROCKET_GRUNT_42/47/48、TEAM_ROCKET_ADMIN、
  TEAM_ROCKET_ADMIN_2、SCIENTIST_GIDEON（→ src/data/trainers.h 抄队）。
- **门禁全链闭环**：仓库门在 **FiveIsland_Meadow**（非仓库图）——
  door 脚本三分支：UNLOCKED 已开 / LEARNED_YES_NAH_CHANSEY →
  `setflag FLAG_UNLOCKED_ROCKET_WAREHOUSE` + metatile 开门 +
  `DrawWholeMapView` / 否则"口令不对"。ON_LOAD 持久重铺开门态。
  完整链：§4.3 冰瀑（科学家旗）→ §4.5 DottedHole 小偷（口令旗
  0x2D8）→ Meadow 开门（0x2D6）→ §4.4 仓库内。

### §4.5 六岛：DottedHole（蓝宝石争夺）——主流程出土

- **链路**：Ruin Valley 盲文门（对门用居合斩 → `FLAG_USED_CUT_ON_
  RUIN_VALLEY_BRAILLE` 0x2E3，门开）→ DottedHole B1F..B4F 四层
  同构洞窟：每层一个盲文提示（上/下/右/左——`braillemessage` 指令，
  `Braille_Text_*`）+ 对应方向传送洞 → 最底层 **SapphireRoom**。
- **SapphireRoom 场景**（240 行全译）：
  拾取蓝宝石（KEY_ITEM fanfare）→ **小偷从天而降**（SE_FALL +
  `special ShakeScreen` 3/0/12/3 参数震屏）→ 按玩家朝向四分支走位
  （源码自称 redundant——同一动作×4 朝向）→ 抢走 Sapphire
  （removeobject）→ 供词"卖给火箭队，口令是…" → 退场 →
  **`setflag FLAG_LEARNED_YES_NAH_CHANSEY`（0x2D8）**——语义破译：
  这就是**五岛仓库门密码"YES NAH CHANSEY"的知情旗**，串起 §4.4 门禁。
- **引擎需求**：盲文对象（braillemessage 只读文本）、方向传送洞、
  震屏特调（ShakeScreen 参数化）、对象从天而降入场、按朝向分支
  走位（我方已有 sight 仪式同类）。

### §4.6 七岛：Tanoby 遗迹（TanobyKey + 七室 Unown）

- **TanobyKey**（SevaultCanyon，130 行全译）：7 开关谜题——每开关
  独立闩锁（VAR_TEMP_1..7 = 100）+ 计数器 `NUM_SWITCHES_PRESSED`
  （VAR_TEMP_8）；每次按下 SE_TRUCK_MOVE + ShakeScreen(1,1,8,3)；
  集齐 7 → 双重渐强震屏 + LAVARIDGE 落洞音 →
  **`setflag FLAG_SYS_UNLOCKED_TANOBY_RUINS`**。
  重入时 `setobjectxyperm` 把 7 块巨石摆到"钥匙孔"解位。
- **七室**（Monean/Liptoo/Weepth/Dilford/Scufib/Rixy/Viapois）：
  每室脚本仅 ON_TRANSITION → `setworldmapflag` + `EventScript_
  TryDarkenRuins`（暗室效果）；解锁后 Unown 按室出没（每室一种
  形态分布——遭遇表实现期抄）；心形鳞片隐藏道具 ×4（+64..67）。
- **引擎需求**：多开关闩锁谜题（复用压板/推石持久思路）、暗室
  调色效果、遗迹 Unown 遭遇表。

### §4.7–4.14 其余支线（批量核实）

- **§4.7 LostCave**（14 室）：室结构+传送谜题；底/出口奖励点
  **待细挖**（Room14/ResortGorgeous 未见 setflag/giveitem，报酬
  疑在别处或纯战斗）；Resort Gorgeous 富家女 Selphy 战斗线待挖。
- **§4.8a Memorial Pillar（五岛）**：擦碑老人——初见评队伍 →
  再次来访 `giveitem ITEM_TM42`（Facade）；满包分支 0x2D7
  （`ReturnedForTM42` 可重取）。✓出土
- **§4.8b Water Path 民家（六岛）**：House1 = 给看**大体型
  Heracross**（体型记录系统，同类还有 Kanto Magikarp 纪录 0x29C）
  → Nest Ball（0x2D9）；House2 待细挖。✓出土
- **§4.8c Togepi Egg**：**五岛 Water Labyrinth 徒步客**（勘误：非
  六岛水路民宅）——`getpartysize` 满员分支 + **`giveegg SPECIES_
  TOGEPI`**（新指令：蛋入队）→ 0x2DA/0x2DB。✓出土
- **§4.9 Cape Brink 终极招**：地点在**两岛**（TwoIsland_CapeBrink
  + House）；教学 FRENZY_PLANT/BLAST_BURN/HYDRO_CANNON
  （0x2DE–0x2E0，仅御三家最终形态+亲密度条件——教学特调待细挖，
  房屋脚本无明文常量，走 special）。
- **§4.10 零散**：Joyful Game Corner 月石=scene4 小游戏奖励线
  （attendant→minigame，0x2FB）；**Oak 助手五处发放点已定案（M519）**——
  Route 2 东楼（图鉴 10 种 → **HM05**，0x…FLAG_GOT_HM05）、Route 10 宝可梦
  中心 1F（20 种 → **EVERSTONE**，0x2FA）、Route 11 东门 2F（30 种 →
  **ITEMFINDER**，0x252）、Route 16 北门 2F（40 种 → **AMULET COIN**，
  0x2FD）、Route 15 西门 2F（50 种 → **EXP. SHARE**，0x256）；引子是
  枯叶市宝可梦中心门口的助手（0x2F9，击败马志士后出现，
  `VermilionCity_Gym/scripts.inc:225` clearflag 他的隐藏旗）；
  Ember Spa（一岛 Kindle Road）=
  **HM06 Rock Smash 发放点**（0x2EF）+ 温泉治疗 + Bruno 客串文本 ✓。
- **§4.11 Trainer Tower（七岛）**：12 张图（Lobby+1F..5F+Harbor 等）
  ——竞速挑战系统（计时+随机对战塔），**引擎需求大**（独立子系统），
  挖掘放最后。隐藏道具：大珍珠/珍珠/NAANAB 果（+185..187）。
- **§4.12 Trainer Hill**：**FRLG 无此地图（0 图）——Emerald 专属，
  从清单删除**（证伪）。
- **§4.13 Ember Spa 治疗垫**：并入 §4.10（温泉=NPC 治疗点）。
- **§4.14 Dunsparce Tunnel（三岛）**：探矿人 → `giveitem ITEM_NUGGET`
  （0x2E2）+ Dunsparce 野怪层。✓出土

**新引擎指令发现**：`giveegg`（蛋入队+满员分支）、体型记录系统
（两处消费）、`braillemessage`、`setmetatile`+`DrawWholeMapView`、
`famechecker`——均已在对应章节标注。

## 5. 票务传说事件（MysticTicket / AuroraTicket / Old Sea Map）

**发放机制**：Tickets 不在地图脚本发放——经**无线 Mystery Gift** 神秘礼物
卡片发放（`src/mystery_gift.c:31` 表：AURORA/MYSTIC/OLD_SEA_MAP 三张）；
`src/post_battle_event_funcs.c:55` 另有战后补发逻辑（checkitem→AddBagItem
+setflag）。

**登船端**（`VermilionCity/scripts.inc:57-139`，全部可直译）：
- 渡轮目的地菜单由 `VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F` 门控
  （≥1=TriPass 目的地、≥5=RainbowPass 目的地）——注意场景变量挂在
  **一岛宝可梦中心图**上。
- Mystic：`FLAG_ENABLE_SHIP_NAVEL_ROCK`（SYS+0x4A）**且**背包有
  ITEM_MYSTIC_TICKET → 首次出示 setflag `FLAG_SHOWN_MYSTIC_TICKET`
  + 专用文本 → 菜单 MULTICHOICE_SEVII_NAVEL（七岛/Navel/取消）。
- Aurora：同构（SYS+0x4B / ITEM_AURORA_TICKET / 0x2F1 /
  MULTICHOICE_SEVII_BIRTH）。
- 双票齐全 → 三选菜单（七岛/Navel/Birth）。

### §5.1 Navel Rock（19 图迷宫 + 双传说）

- **结构**：Harbor→Exterior 一条路；SummitPath_2F..5F 上山 →
  **Summit = Ho-Oh（Lv70）**；BasePath_B1F..B11F 下潜 →
  **NavelRock_Base = Lugia（Lv70）**（OBJ_EVENT_GFX_LUGIA 唯一实例）；
  Fork 为岔口。NavelRock_B1F 无对象。
- **Summit 脚本**（`NavelRock_Summit/scripts.inc`，全出土）：
  - ON_TRANSITION：`FLAG_FOUGHT_HO_OH` 已置 → 隐藏；未飞走 → 显示
    （对象 map.json 常态旗 = `FLAG_HIDE_HO_OH`）。
  - 交互：lockall → 翅膀音效×3（LoopWingFlapSound, delay 35）+ 镜头
    摇镜（SpawnCameraObject/applymovement）→ `playmoncry HO_OH` →
    `seteventmon SPECIES_HO_OH, 70` → `setflag FLAG_SYS_SPECIAL_WILD_
    BATTLE` + `special StartLegendaryBattle`。
  - 结局分流（GetBattleOutcome）：WON → `FLAG_HO_OH_FLEW_AWAY` +
    MonFlewAway 通用收尾；RAN/TELEPORTED → 同 FLEW_AWAY；
    **CAUGHT → 不设 FOUGHT，ON_RESUME 里 removeobject**（本次消失、
    不置旗）。
  - 隐藏道具：Summit Sacred Ash（FLAG_HIDDEN_ITEMS_START+160）。
- **Lugia 侧**（NavelRock_Base）同构（待逐行抄录时补差异——预计仅
  物种/动作差异）。
- **引擎需求**：静态传说对象（hide 旗+转场守卫+战后移除）、
  seteventmon 定级传说战、战斗结局四种回调、镜头/音效小过场。

### §5.2 Birth Island（三角谜题 → Deoxys Lv50?）

- **脚本**（`BirthIsland_Exterior/scripts.inc`，主流程全出土）：
  - ON_TRANSITION：`setworldmapflag FLAG_WORLD_MAP_BIRTH_ISLAND_
    EXTERIOR`；`VAR_OBJ_GFX_ID_0 = OBJ_EVENT_GFX_DEOXYS_N`（对象图
    运行时切换！）；交互步数清零（VAR_DEOXYS_INTERACTION_STEP_
    COUNTER / VAR_DEOXYS_INTERACTION_NUM）；FOUGHT_DEOXYS → 双隐藏
    （DEOXYS + METEORITE 陨石对象）；FLEW_AWAY → 保持隐藏。
  - **三角谜题**：交互 → `special DoDeoxysTriangleInteraction`
    （`src/field_specials.c:2360`，Task:2365）→ VAR_RESULT 四分流：
    0/1/3=未解（三种反馈），**2=解开** → addobject DEOXYS →
    `FLDEFF_DESTROY_DEOXYS_ROCK`（以岩石对象+图号为参）→
    `playbgm MUS_ENCOUNTER_DEOXYS` → Deoxys 走近 → 咩声 → 传说战
    （同 §5.1 结局机）。
  - ON_RETURN_TO_FIELD：`special SetDeoxysTrianglePalette`（调色板
    特调，:2451）。
  - 谜题本体（三角按固定序列在岛上瞬移、追着交互 30 次）实现在
    field_specials.c:2365-2451，实现期再逐行抄。
- **Deoxys 等级**：脚本内 seteventmon 处待抄（后续补）；形态=FRLG
  Attack（见 §7 覆写——**必须同修**）。
- **引擎需求**：三角谜题状态机（对象瞬移序列+步数计数）、对象图
  运行时替换、破坏岩石场效、传说战结局机（同上）。

### §5.3 Old Sea Map / 南岛 / 游走传说（定案）

- **Old Sea Map：FRLG 死码**（mystery_gift.c:33 "Not used until
  Emerald"）——不实现。
- **三圣兽游走（✅系统出土，src/roamer.c）**：
  - 物种按**初始宝可梦**决定：default Raikou / 选 Bulbasaur→Entei /
    选 Charmander→Suicune（`GetRoamerSpecies`）；**Lv50**；
  - `CreateInitialRoamerMon`：写入 `gSaveBlock1Ptr->roamer`
    （species/level/ivs/personality/hp/华丽度五维）；
  - 位置系统：**限定 Kanto 路网（map group 3）**，`sRoamerLocations`
    邻接表（每 set 最多 7 图，含防软锁注释：set 间首图须不同、
    移动时跳过近期到访图）；源注释明言单游走者（无并发二兽）。
  - 触发时机（InitRoamer 调用点=通关/National Dex 后）待最后一核。
- **Lati@s 存疑**：roamer.c 与 wild_encounter.c 均无 LATIOS/LATIAS
  引用。两假设：a) 版本特判在未扫文件（#ifdef LEAFGREEN）；b) FRLG
  原版即无野外 Lati（联机换得）。验证路径：Ghidra 搜
  `SPECIES_LATIOS(197)/LATIAS(198)` 的战斗生成点。**我方实现建议**：
  三圣兽游走按 roamer.c 规格；Lati 按存疑挂起，不阻塞。

## 6. 联机边界（引擎外）

Trade Center / Record Corner / BattleColosseum_2P/4P / Union Room /
Wireless 迷你游戏——需要 GBA 连接环境（PROGRESS ⑥ 归档）。本文档
仅列地图与入口旗标，不做规格。

## 7. 调研产出的机制级新发现（实施另立项）

- **Deoxys 形态覆写**（pokemon.c:67 `GetDeoxysStat`、:1640 表）：
  FRLG 战斗内为 **Attack 形态 50/180/20/150/180/20**——ROM 的
  species_info 表存 Normal 数值，计算时按版本覆写。我方表数据与 ROM
  表一致（旧审计无误），**覆写已落地（M286 期1/M287 补测试）**：Mon::new
  构建战斗体时按版本覆写，data 测试对拍。
- **游走宝可梦机制**：我方引擎完全无此概念。FRLG 原版为三圣兽
  （§5.3，roamer.c 全规格）；Lati@s 存疑不阻塞。
- **EFFECT_RETURN = 121 = 0x79**：与 ROM `cmp r0,#0x79` 交叉吻合，
  M283 字节级验证闭环。

## 8. 挖掘状态

> **实施进度（M286-M287 起）**：期1 数据刀全部落地（4 flag/RETURN/
> 体重/Deoxys 覆写）；期2 主线断链已闭合——RubyPath 火箭门禁+RUBY 拾取、
> Celio 红→蓝正序、DottedHole 盲文门 CUT+小偷夺宝场景（对话化简化）+
> 仓库门禁、Birth Island 三角计数+Deoxys 传说战（M287）。下表"状态"仍指
> **挖掘**状态；已实现章节不再改注，未实现者见 §9 分期。

| 章节 | 状态 |
|---|---|
| §1–3 清单/旗标/主线链 | 定稿（旗标簇全实测、链路经 §4/§5 逐段核实）；**主线链已可玩（M287）** |
| §5.1 Navel Rock | 主流程出土（Lugia 侧逐行待抄）；**已实现（M45 直战 + M289 票务航线贯通）** |
| §5.2 Birth Island | 主流程出土（谜题 90 行实现期抄）；**已实现（M287 交互计数 + M289 票务航线贯通）** |
| §5.3 Old Sea Map | **定案：FRLG 死码**（mystery_gift.c:33 "Not used until Emerald"）——不实现 |
| §7 机制级新发现 | Deoxys 覆写 / Lati@s 游走 / RETURN 交叉验证 |
| §4.3 Icefall Cave | 主流程出土（瀑布进入/碎冰机制/Lorelei 场景/科学家旗） |
| §4.4 Rocket Warehouse | 全本出土（Gideon/Admin×2/清场旗/重入箭头/名士卡钩子） |
| §4.5 DottedHole | 主流程出土（盲文门/四层方向洞/小偷夺蓝宝石/口令旗破译）；**已实现（M287，场景对话化简化）** |
| §4.6 Tanoby 遗迹 | 全出土；**已实现（M290 钥匙 + M291 腔室 Unown 门控——遭遇表本就在资产中，纠正 M290 误判；字母形态系不建模）** |
| §4.1 三岛自行车帮 | **四幕状态机出土**（战斗触发器组/离岛收尾）；**已实现（M288，逐个对话战简化）** |
| §4.2 Lostelle 救援链 | **全链出土**（含两岛商店四级、PC 储存箱禁用发现、粉末罐勘误）；**已实现（M288；商店四级货表 M290 补齐）** |
| §4.7–4.14 其余支线 | §4.8a/§4.8c/§4.9 已实现（M288/M289）；§4.14 探矿人**已实现（M290，DugOut 布局切换未复刻）**；§4.7 LostCave **已实现（M290：Selphy 链出土+Room14 道具球）**；§4.10 Ember Spa=HM06 已有（M50）；§4.12 Trainer Hill 证伪删除 |
| §5.3 游走传说 | 三圣兽系统出土（roamer.c 全规格）；Lati@s 存疑留验证路径 |
| §4.12 Trainer Hill | 证伪删除 |
| §6 联机 | 仅清单 |
| §9 实施映射 | 定稿 |

## 10. 坎特大陆早期区的差距复测（M519）

本文档此前只覆盖**七岛/票务传说**；M519 起把"本仓库走得到的坎特大陆"也纳入测量
（255 张 warp/connection 可达图 / 1688 条脚本引用），差距清单与口径见
`regression-m519/notes.md`。本轮出土并实现的主大陆缺口：

| 缺口 | 依据 | 状态 |
|---|---|---|
| **联盟八大徽章哨卡**：Route 22 闸口（BOULDER）+ Route 23 七档（CASCADE…EARTH），42 个坐标触发器按 `VAR_MAP_SCENE_ROUTE23` 逐档武装 | `data/scripts/route23.inc:1-193`、`Route23/scripts.inc:14-125`、`Route22_NorthEntrance/scripts.inc:4-19` | **已实现（M519）**；原实现把 Route 22 闸口错写成"集齐 7 枚" |
| **Oak 助手五处**（HM05/不变之石/道具探测器/护身金币/学习装置） | 见 §4.10 勘误行 | **已实现（M519）**；HM05 此前是死道具 |
| **Brock 的 TM** | `PewterCity_Gym/scripts.inc:23-32`（TM39） | **已修正（M519）**，原发 TM01 |
| **月见山化石二选一** | `MtMoon_B2F/scripts.inc:53-111` | **已实现（M519）**，原可两块全拿 |
| **八馆雕像的胜利板** | 八对 `…_EventScript_GymStatue{,PostVictory}` | **已实现（M519）** |
| **深灰博物馆门票 ¥50** | `PewterCity_Museum_1F/scripts.inc:34-111` | **已实现（M519）** |
| 余项：118 条可达坐标触发器（对手伏击/关卡）、57 条按旗标改台词、金银游戏中心老虎机、希鲁夫各层 | `regression-m519/notes.md` §2/§6 | 未做 |

## 9. 结论与实施映射（调研收官）

**覆盖审计**：七岛主线（Celio 三段委托+双宝石）、六大岛支线、
票务传说（Navel Rock/Birth Island）、游走传说（三圣兽）、零散支线
（§4.7–4.14）全部有一手素材（脚本/旗标/源码行号）落账；联机边界
（§6）明确不做规格；FRLG 死码（Old Sea Map/Trainer Hill）证伪留档。
剩余"待细挖"项均为实现期抄录级细节（逐行走位/遭遇表/minigame 本体），
不阻塞立项。

**引擎级新需求汇总**（按章节）：
1. 静态传说对象三件套 + seteventmon 定级传说战 + 四结局回调（§5.1/5.2）
2. 三角谜题/7 开关闩锁/碎冰 per-step/暗室调色（§5.2/4.6/4.3）
3. giveegg、braillemessage、setmetatile+DrawWholeMapView、震屏、
   对象图运行时替换、跨图自动传送（§4.8c/4.5/4.4/4.2）
4. 游走宝可梦系统（§5.3）、Deoxys 形态覆写（§7）
5. PC 储存箱禁用门控、商店四级货表、体型记录、FameChecker（§4.1/4.2/4.8b/4.4）

**建议实施分期**（工作量从小的数据/行为补丁到大子系统）：
- 期1（数据+行为小刀）：4 flag 字段、RETURN/FRUSTRATION 接线、
  物种体重、Deoxys 覆写（§7+ROM_ANALYSIS）——**全部落地（M286/M287）**
- 期2（Celio 主线链）：一~七岛主线触发链 + 渡轮状态机 + 仓库链
  （§3/§4.3/4.4/4.5）——**断链闭合（M287）**：RubyPath 门禁+RUBY、
  Celio 红→蓝正序、盲文门 CUT+小偷夺宝+仓库门禁、冰瀑 Lorelei/仓库
  清场沿用既有简化实现；渡轮状态机沿用 M29 网络简化
- 期3（支线包）：§4.1/4.2/4.6/4.7–4.14——**第一批（M288）**：§4.1
  自行车帮、§4.2 Lostelle 全链、§4.8a TM42、§4.8c Togepi；
  **第二批（M289）**：§4.9 Cape Brink 终极招。
  **终态余项已清（M290 挖掘回灌）**：§4.6 Tanoby 钥匙（7 开关实为
  A 键开关石）、§4.7 LostCave（Selphy 链）、两岛商店四级、§4.14 探矿人
  （DugOut 双布局）全部出土并实现；M291 又落地 DugOut 布局切换与
  腔室 Unown 门控（遭遇表本就在资产中——纠正 M290 误判）。
  **唯余**：Unown 字母形态系（单物种不分形态，如需按腔室字母分布
  再立项）
- 期4（票务传说）：Mystery Gift 发放简化（直接给票开关）+ §5.1/5.2
  ——**全部落地（M289）**：Celio 一次性发票 + 码头三车道票门禁航线
- 期5（大系统）：游走宝可梦（M96/M110/M111 已有）+ Trainer Tower
  （是否实现待用户定夺）
